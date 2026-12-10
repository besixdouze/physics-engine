//! AT-03-02: mass properties (gate item G3.2). `docs/spec/ACCEPTANCE.md`, section 3,
//! Phase 3. The oracles are in `support/p03_mass.rs`: exact integration in `f64` and, as a
//! second and cruder one, a million sampled points. Neither uses the engine.
//!
//! Every test computes its expected values, checks its oracles against each other and
//! runs its negative check **before** it calls the engine for the first time.
//!
//! Added in the plan fix run 3 of 2026-12-10 (second test review, finding m1;
//! `docs/DECISIONS.md` D-036): `at_03_02_compound_without_a_destroyed_part` calls
//! `destroy_shape`. The same call on a moving body is in `p03_motion.rs`.

#[path = "support/p03.rs"]
mod p03;

use p03::mass::{self, Geom, Part, Principal};
use p03::num::*;
use p03::rng::{Draw, Rng, seeds};
use p03::scenes;
use phys_math::mass::{MassError, closed_mesh};
use phys_world::{BodyDesc, PhysError};

// ---- Tolerances (ACCEPTANCE.md AT-03-02), each with its reason --------------------------

/// Mass, centre and principal moments against the `f64` oracle: 1e-4 relative. Reason
/// (ACCEPTANCE.md): "f32 input vertices; about 200 terms".
const EXACT_REL: f64 = 1.0e-4;
/// Against the sampling oracle: 1%. Reason (ACCEPTANCE.md): "its own noise".
const SAMPLED_REL: f64 = 0.01;
/// A principal axis whose moment differs from the other two by more than 1% must agree
/// with the oracle's within this angle, up to its sign. [PROPOSED in the Phase 3 plan:
/// ACCEPTANCE.md says when axes are compared and gives no angle.] Reason: a tensor that is
/// right to 1e-4 of a moment, with moments at least 1% apart, has its axes right to about
/// 1e-4 / 1e-2 = 1e-2 rad (first-order perturbation of an eigenvector).
const AXIS_TOL: f64 = 1.0e-2;
/// The capsule's closed form against 20,000 slices: 1e-6 relative. Reason: the midpoint
/// rule's error for 20,000 slices of a smooth outline is of order 1e-9; the Phase 1 model
/// script, section D, measured 7e-8 with the same slice count.
const CAPSULE_SLICES: usize = 20_000;
const CAPSULE_SLICE_REL: f64 = 1.0e-6;
/// A box as a 12-triangle mesh against the box formula: 1e-10 relative. Reason: both are
/// exact in exact arithmetic; the Phase 1 model script, section D, measured 9e-13.
const BOX_MESH_REL: f64 = 1.0e-10;

/// Cases per seed: 100 each of sphere, box and capsule; 50 hulls and 50 compounds, each
/// of which is also checked with one million sampled points.
const CLOSED_FORM_CASES: usize = 100;
const SAMPLED_CASES: usize = 50;

/// One body with these parts, in a world of its own; returns what the engine reports.
fn engine_body(parts: &[Part]) -> Principal {
    let caps = scenes::capacities(2, 8, 8);
    let mut world = scenes::new_world(&scenes::config(
        scenes::tick_nanos(60),
        None,
        [0.0; 3],
        caps,
    ));
    let body = world
        .create_body(&BodyDesc::default())
        .expect("create_body");
    scenes::attach(&mut world, body, parts, &mut 1);
    scenes::reported(&world, body)
}

fn center_scale(parts: &[Part], want: &Principal) -> f64 {
    norm(want.center).max(mass::body_radius(parts, want.center))
}

// Catches: scalar inertia for a box or a capsule, a capsule made of a cylinder alone or
// with its hemispheres' centres misplaced, a box formula with half sides where full sides
// belong, and moments that are not sorted (MATH.md 4.5).
#[test]
fn at_03_02_sphere_box_capsule_closed_forms() {
    let mut all = Vec::new();
    for seed in seeds() {
        println!("AT-03-02 sphere, box, capsule: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0302_0001);
        let mut cases: Vec<(Vec<Part>, Principal)> = Vec::new();
        let mut worst_slices: f64 = 0.0;
        for kind in 0..3 {
            for case in 0..CLOSED_FORM_CASES {
                let mut d = Draw::new(&mut rng, case);
                let geom = match kind {
                    0 => mass::gen_sphere(&mut d),
                    1 => mass::gen_box(&mut d),
                    _ => mass::gen_capsule(&mut d),
                };
                let density = mass::gen_density(&mut d);
                if let Geom::Capsule {
                    half_height,
                    radius,
                } = &geom
                {
                    // MATH.md 4.2's closed form against the outline integrated in slices.
                    let closed = mass::capsule_props(*half_height, *radius, density);
                    let sliced = mass::capsule_props_by_slices(
                        *half_height,
                        *radius,
                        density,
                        CAPSULE_SLICES,
                    );
                    worst_slices = worst_slices
                        .max((closed.mass / sliced.mass - 1.0).abs())
                        .max((closed.inertia[0][0] / sliced.inertia[0][0] - 1.0).abs())
                        .max((closed.inertia[1][1] / sliced.inertia[1][1] - 1.0).abs());
                }
                let parts = mass::single(geom, density);
                let want = mass::principal(&mass::body_props(&parts));
                cases.push((parts, want));
            }
        }
        println!(
            "  oracle: capsule closed form against {CAPSULE_SLICES} slices, worst relative difference {worst_slices:.1e}"
        );
        assert!(
            worst_slices <= CAPSULE_SLICE_REL,
            "the capsule formula of MATH.md 4.2 disagrees with the slice integration"
        );
        all.push((seed, cases));
    }

    for (seed, cases) in &all {
        for (parts, want) in cases {
            let got = engine_body(parts);
            if let Err(why) = mass::compare(
                &got,
                want,
                EXACT_REL,
                center_scale(parts, want),
                Some(AXIS_TOL),
            ) {
                panic!(
                    "{:?}, density {}, seed {seed:#x}: {why}",
                    parts[0].geom, parts[0].density
                );
            }
        }
    }
}

/// A box as eight corners and twelve triangles wound outward, turned and moved.
fn box_mesh(half: V3, rot: Q4, shift: V3) -> (Vec<V3>, Vec<[usize; 3]>) {
    let r = qmat(rot);
    let mut corners = Vec::new();
    for k in 0..8 {
        let sign = |bit: usize| if k >> bit & 1 == 0 { -1.0 } else { 1.0 };
        corners.push(add(
            mat_vec(r, [sign(0) * half[0], sign(1) * half[1], sign(2) * half[2]]),
            shift,
        ));
    }
    // Corner k has x from bit 0, y from bit 1, z from bit 2.
    let quads = [
        [0, 4, 6, 2],
        [1, 3, 7, 5],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 2, 3, 1],
        [4, 5, 7, 6],
    ];
    let mut triangles = Vec::new();
    for q in quads {
        triangles.push([q[0], q[1], q[2]]);
        triangles.push([q[0], q[2], q[3]]);
    }
    (corners, triangles)
}

// Catches: scalar inertia, a diagonal tensor in a frame that is not the principal one, a
// missing parallel-axis shift (hulls up to 100 m from the origin; compounds), a hull
// builder that drops or adds points, and a tensor taken from the bounding box.
// Negative check (N-oracle): the bounding-box tensor must be rejected for every hull.
#[test]
fn at_03_02_hull_and_compound_against_two_oracles() {
    struct Case {
        parts: Vec<Part>,
        exact: Principal,
        sampled: Principal,
    }
    let mut all = Vec::new();
    for seed in seeds() {
        println!("AT-03-02 hull and compound: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0302_0002);

        // The signed-tetrahedron sum against the box formula, on boxes given as meshes.
        let mut worst_box: f64 = 0.0;
        for case in 0..CLOSED_FORM_CASES {
            let mut d = Draw::new(&mut rng, case);
            let (Geom::Box { half }, density) = (mass::gen_box(&mut d), mass::gen_density(&mut d))
            else {
                unreachable!()
            };
            let (rot, shift) = (
                d.rng().quat(),
                scale(d.rng().unit_vec(), d.rng().range(0.0, 100.0)),
            );
            let (corners, triangles) = box_mesh(half, rot, shift);
            let by_mesh = mass::principal(&mass::mesh_props(&corners, &triangles, density));
            let by_formula = mass::principal(&mass::box_props(half, density));
            worst_box = worst_box.max(mass::spread(&by_mesh, &by_formula));
            let off = norm(sub(by_mesh.center, shift)) / norm(half);
            worst_box = worst_box.max(off);
        }
        println!(
            "  oracle: signed tetrahedra against the box formula, worst relative difference {worst_box:.1e}"
        );
        assert!(
            worst_box <= BOX_MESH_REL,
            "the oracle's tetrahedron sum disagrees with the box formula"
        );

        let mut cases = Vec::new();
        let mut worst_between: f64 = 0.0;
        for kind in 0..2 {
            for case in 0..SAMPLED_CASES {
                let mut d = Draw::new(&mut rng, case);
                let parts = if kind == 0 {
                    let offset = d.range(0.0, mass::HULL_OFFSET_MAX);
                    let geom = mass::gen_hull(&mut d, offset);
                    let density = mass::gen_density(&mut d);
                    mass::single(geom, density)
                } else {
                    mass::gen_compound(&mut d)
                };
                let exact = mass::principal(&mass::body_props(&parts));
                let sampled = mass::principal(&mass::sampled_props(
                    &parts,
                    seed ^ (case as u64) << 8 ^ kind,
                ));
                let scale_c = center_scale(&parts, &exact);
                // The two oracles share no formula. They must agree within the sampling
                // limit before either is used to judge the engine.
                if let Err(why) = mass::compare(&sampled, &exact, SAMPLED_REL, scale_c, None) {
                    panic!(
                        "the two oracles disagree, case {case} kind {kind} seed {seed:#x}: {why}"
                    );
                }
                worst_between = worst_between.max(mass::spread(&sampled, &exact));
                if kind == 0 {
                    // N-oracle: the pass rule must reject the bounding-box tensor.
                    let Geom::Hull { points } = &parts[0].geom else {
                        unreachable!("the generator of hulls made another shape")
                    };
                    let wrong = mass::bounding_box_model(points, parts[0].density);
                    assert!(
                        mass::compare(&wrong, &exact, EXACT_REL, scale_c, Some(AXIS_TOL)).is_err(),
                        "the pass rule accepts the bounding-box tensor for a hull, case {case} seed {seed:#x}"
                    );
                }
                cases.push(Case {
                    parts,
                    exact,
                    sampled,
                });
            }
        }
        println!(
            "  oracle: exact integration against {} sampled points, worst relative difference {:.3}% (limit {}%)",
            mass::SAMPLE_POINTS,
            100.0 * worst_between,
            100.0 * SAMPLED_REL
        );
        println!("  N-oracle: the bounding-box tensor is rejected for all {SAMPLED_CASES} hulls");
        all.push((seed, cases));
    }

    for (seed, cases) in &all {
        for (index, case) in cases.iter().enumerate() {
            let got = engine_body(&case.parts);
            let scale_c = center_scale(&case.parts, &case.exact);
            if let Err(why) = mass::compare(&got, &case.exact, EXACT_REL, scale_c, Some(AXIS_TOL)) {
                panic!(
                    "case {index} ({} parts), seed {seed:#x}, against the exact oracle: {why}",
                    case.parts.len()
                );
            }
            if let Err(why) = mass::compare(&got, &case.sampled, SAMPLED_REL, scale_c, None) {
                panic!(
                    "case {index} ({} parts), seed {seed:#x}, against the sampling oracle: {why}",
                    case.parts.len()
                );
            }
        }
    }
}

// Catches: a `destroy_shape` that does nothing, that takes away another shape than the one
// named (the first or the last of the body), or that leaves the mass, the centre or the
// inertia of the body as they were.
// Negative check (N-oracle): the pass rule must reject the mass properties of the whole
// compound for the compound without the part; the part taken holds at least 1% of the
// mass, so this holds in every case.
//
// Second test review, finding m1: no test called `destroy_shape`, and an engine in which
// it did nothing passed all of them. `SNAPSHOT.md` 6 keeps the density of a shape as
// state "because when a shape is destroyed the body's mass is recomputed".
#[test]
fn at_03_02_compound_without_a_destroyed_part() {
    struct Case {
        parts: Vec<Part>,
        /// The parts in the order they are destroyed; the last one stays.
        order: Vec<usize>,
        /// The oracle's mass properties after each part is gone.
        left: Vec<Principal>,
    }
    let without = |parts: &[Part], gone: &[usize]| -> Vec<Part> {
        (0..parts.len())
            .filter(|i| !gone.contains(i))
            .map(|i| parts[i].clone())
            .collect()
    };
    let mut all = Vec::new();
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0302_0004);
        let mut cases = Vec::new();
        let (mut removals, mut middle) = (0usize, 0usize);
        for case in 0..CLOSED_FORM_CASES {
            let mut d = Draw::new(&mut rng, case);
            let parts = mass::gen_compound(&mut d);
            let whole = mass::body_props(&parts);
            // The first part to go holds at least 1% of the mass; one always does, the
            // heaviest of at most six.
            let heavy: Vec<usize> = (0..parts.len())
                .filter(|&i| {
                    mass::body_props(std::slice::from_ref(&parts[i])).mass >= 0.01 * whole.mass
                })
                .collect();
            let first = heavy[d.rng().int(0, heavy.len() as i64 - 1) as usize];
            let mut others: Vec<usize> = (0..parts.len()).filter(|&i| i != first).collect();
            let mut order = vec![first];
            while others.len() > 1 {
                order.push(others.remove(d.rng().int(0, others.len() as i64 - 1) as usize));
            }
            let left: Vec<Principal> = (1..=order.len())
                .map(|n| mass::principal(&mass::body_props(&without(&parts, &order[..n]))))
                .collect();
            let rest = without(&parts, &order[..1]);
            assert!(
                mass::compare(
                    &mass::principal(&whole),
                    &left[0],
                    EXACT_REL,
                    center_scale(&rest, &left[0]),
                    Some(AXIS_TOL)
                )
                .is_err(),
                "N-oracle: the pass rule takes the whole compound for the compound without part {first}, case \
                 {case} seed {seed:#x}"
            );
            removals += order.len();
            middle += usize::from(first != 0 && first != parts.len() - 1);
            cases.push(Case { parts, order, left });
        }
        println!(
            "AT-03-02 destroyed part: seed {seed:#x}, {} compounds, {removals} parts destroyed, the first of them \
             neither the first nor the last shape of its body in {middle} compounds",
            cases.len()
        );
        println!(
            "  N-oracle: the whole compound is rejected for the compound without the part in all {} cases",
            cases.len()
        );
        assert!(
            middle >= 10,
            "too few compounds lose a part from their middle: {middle}"
        );
        all.push((seed, cases));
    }

    for (seed, cases) in &all {
        for (index, case) in cases.iter().enumerate() {
            let caps = scenes::capacities(2, 8, 8);
            let mut world = scenes::new_world(&scenes::config(
                scenes::tick_nanos(60),
                None,
                [0.0; 3],
                caps,
            ));
            let body = world
                .create_body(&BodyDesc::default())
                .expect("create_body");
            let shapes = scenes::attach(&mut world, body, &case.parts, &mut 1);
            for (n, &gone) in case.order.iter().enumerate() {
                let at = format!(
                    "case {index} ({} parts), seed {seed:#x}, after destroying parts {:?}",
                    case.parts.len(),
                    &case.order[..=n]
                );
                assert_eq!(
                    world.destroy_shape(shapes[gone]),
                    Ok(()),
                    "{at}: destroy_shape of a live shape"
                );
                let rest = without(&case.parts, &case.order[..=n]);
                let got = scenes::reported(&world, body);
                if let Err(why) = mass::compare(
                    &got,
                    &case.left[n],
                    EXACT_REL,
                    center_scale(&rest, &case.left[n]),
                    Some(AXIS_TOL),
                ) {
                    panic!("{at}: {why}");
                }
                assert_eq!(
                    world.destroy_shape(shapes[gone]),
                    Err(PhysError::InvalidHandle),
                    "{at}: the handle of a destroyed shape was taken again"
                );
            }
        }
    }
}

// Catches: a mesh integrator that takes the absolute value of the volume, or that returns
// a negative mass, for a mesh wound the wrong way; and one that is wrong for a mesh wound
// the right way.
// Negative check: a mesh with inward winding must be refused with an error.
#[test]
fn at_03_02_inward_winding_is_refused() {
    let mut all = Vec::new();
    for seed in seeds() {
        println!("AT-03-02 winding: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0302_0003);
        let mut cases = Vec::new();
        for case in 0..CLOSED_FORM_CASES {
            let mut d = Draw::new(&mut rng, case);
            let offset = d.range(0.0, mass::HULL_OFFSET_MAX);
            let Geom::Hull { points } = mass::gen_hull(&mut d, offset) else {
                unreachable!()
            };
            let density = mass::gen_density(&mut d);
            let outward = mass::hull_triangles(&points);
            let inward: Vec<[usize; 3]> = outward.iter().map(|t| [t[0], t[2], t[1]]).collect();
            let want = mass::mesh_props(&points, &outward, density);
            // The reason the error must exist (MATH.md 4.3; Phase 1 model script, section
            // D): the same sum over the inward mesh is exactly the negative mass.
            let negative = mass::mesh_props(&points, &inward, density);
            assert!(
                want.mass > 0.0 && negative.mass == -want.mass,
                "oracle: inward winding is not the negative mass"
            );
            cases.push((points, outward, inward, density, mass::principal(&want)));
        }
        all.push((seed, cases));
    }

    for (seed, cases) in &all {
        for (points, outward, inward, density, want) in cases {
            let vertices: Vec<phys_math::Vec3> = points.iter().map(|p| scenes::vec3(*p)).collect();
            let as_u32 = |tris: &[[usize; 3]]| -> Vec<[u32; 3]> {
                tris.iter()
                    .map(|t| [t[0] as u32, t[1] as u32, t[2] as u32])
                    .collect()
            };
            let refused = closed_mesh(&vertices, &as_u32(inward), *density as f32);
            assert_eq!(
                refused,
                Err(MassError::NotPositiveVolume),
                "a mesh wound inward was not refused; seed {seed:#x}"
            );
            let m = closed_mesh(&vertices, &as_u32(outward), *density as f32).unwrap_or_else(|e| {
                panic!("a mesh wound outward was refused with {e:?}; seed {seed:#x}")
            });
            let r = qmat(qnormalize(scenes::q4(m.principal_rotation)));
            let axis = |j: usize| [r[0][j], r[1][j], r[2][j]];
            let got = Principal {
                mass: f64::from(m.mass),
                center: scenes::v3(m.center),
                moments: scenes::v3(m.principal_moments),
                axes: [axis(0), axis(1), axis(2)],
            };
            let radius = points
                .iter()
                .map(|p| norm(sub(*p, want.center)))
                .fold(0.0, f64::max);
            if let Err(why) = mass::compare(
                &got,
                want,
                EXACT_REL,
                norm(want.center).max(radius),
                Some(AXIS_TOL),
            ) {
                panic!(
                    "closed_mesh on a hull of {} points, seed {seed:#x}: {why}",
                    points.len()
                );
            }
        }
    }
}
