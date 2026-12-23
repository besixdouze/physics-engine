//! AT-05-04 (proposed, `docs/research/BRIEF_CHANGES.md` BC-57): a mass that the host sets, as
//! Unity's `Rigidbody.mass` (`docs/phases/phase-05/PLAN.md` section 6; known limit K21 of
//! `docs/STATUS.md`).
//!
//! The oracle is that of AT-03-02 (`support/p03_mass.rs`, `f64`, nothing from the engine),
//! with one rule on top: the mass is the one that was set, the centre is that of the shapes,
//! and the inertia is that of the shapes times (the mass that was set / the mass of the
//! shapes). `UNITY_CASES` holds that rule to numbers measured in Unity 6000.3.9f1.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p05.rs"]
mod p05;

use p03::image;
use p03::mass::{self, Geom, Part, Principal, Props};
use p03::num::*;
use p03::push::{self, Pose, Stored};
use p03::rng::{Draw, Rng, seeds};
use p03::scenes as base;
use p05::abi;
use phys_world::{
    AssetTable, BodyDesc, BodyHandle, BodyMass, BodyType, PhysError, RollbackSnapshot, Vec3, World,
    image_schema,
};

/// AT-03-02's tolerances, for the same comparison: "f32 input vertices; about 200 terms".
const EXACT_REL: f64 = 1.0e-4;
const AXIS_TOL: f64 = 1.0e-2;
/// AT-03-11's tolerance for a push, for the same rule.
const PUSH_ULP: f64 = 8.0;
/// The numbers measured in Unity were printed with 4 decimals.
const UNITY_PRINTED: f64 = 1.0e-4;
/// Cases for each seed (`ACCEPTANCE.md` section 1: "at least 100 cases per seed").
const CASES: usize = 100;
/// The moments of a body with a set mass and no shape (PLAN.md section 6), kg m^2. Measured
/// in Unity 6000.3.9f1: a `Rigidbody` with no collider has the inertia tensor (1, 1, 1) with
/// mass 1 and with mass 4.
const SHAPELESS_MOMENT: f64 = 1.0;

/// The rule: a set mass over the mass properties of the shapes.
fn with_total(shapes: &Props, total: f64) -> Props {
    Props {
        mass: total,
        center: shapes.center,
        inertia: mat_scale(shapes.inertia, total / shapes.mass),
    }
}

fn set_mass(d: &mut Draw) -> f64 {
    f64::from(d.log_range(1.0e-2, 1.0e4) as f32)
}

/// One part or a compound; the first corner cases are one part.
fn some_parts(d: &mut Draw, case: usize) -> Vec<Part> {
    if case.is_multiple_of(3) {
        let geom = mass::gen_any_geom(d);
        let density = mass::gen_density(d);
        mass::single(geom, density)
    } else {
        mass::gen_compound(d)
    }
}

fn world_for(bodies: u32) -> World {
    base::new_world(&base::config(
        base::tick_nanos(60),
        None,
        [0.0; 3],
        base::capacities(bodies, 16, 16),
    ))
}

/// Holds what the engine reports for a body to the oracle.
fn hold(world: &World, body: BodyHandle, parts: &[Part], want: &Props, at: &str) {
    let want = mass::principal(want);
    let scale_c = norm(want.center).max(mass::body_radius(parts, want.center));
    let got = base::reported(world, body);
    if let Err(why) = mass::compare(&got, &want, EXACT_REL, scale_c, Some(AXIS_TOL)) {
        panic!("{at}: {why}");
    }
}

/// `(parts as (full sides, position), mass, centre, inertia tensor)` of a `Rigidbody` with box
/// colliders, as Unity 6000.3.9f1 gave them in the plan run of Phase 5 (a throwaway project;
/// `docs/phases/phase-05/NOTES.md`). Unity has no densities: every collider counts by its
/// volume.
type UnityCase = (&'static [(V3, V3)], f64, V3, V3);
const UNITY_CASES: [UnityCase; 3] = [
    (
        &[([1.0, 2.0, 3.0], [0.5, 0.0, 0.0])],
        4.0,
        [0.5, 0.0, 0.0],
        [4.3333, 3.3333, 1.6667],
    ),
    (
        &[([1.0, 2.0, 3.0], [0.5, 0.0, 0.0])],
        8.0,
        [0.5, 0.0, 0.0],
        [8.6667, 6.6667, 3.3333],
    ),
    (
        &[
            ([1.0, 1.0, 1.0], [-1.0, 0.0, 0.0]),
            ([2.0, 2.0, 2.0], [1.0, 0.0, 0.0]),
        ],
        9.0,
        [0.7778, 0.0, 0.0],
        [5.5, 9.0556, 9.0556],
    ),
];

/// The oracle's rule against Unity's numbers, at any one density.
fn check_the_rule_is_unitys() {
    for density in [1.0, 1000.0] {
        for (boxes, total, center, inertia) in UNITY_CASES {
            let parts: Vec<Part> = boxes
                .iter()
                .map(|(sides, pos)| Part {
                    geom: Geom::Box {
                        half: scale(*sides, 0.5),
                    },
                    pos: *pos,
                    rot: IDENTITY_Q,
                    density,
                })
                .collect();
            let got = with_total(&mass::body_props(&parts), total);
            let off = norm(sub(got.center, center));
            assert!(within(off, UNITY_PRINTED), "centre {got:?}, not Unity's");
            for (k, unitys) in inertia.iter().enumerate() {
                let off = (got.inertia[k][k] - unitys).abs();
                assert!(within(off, UNITY_PRINTED), "inertia {got:?}, not Unity's");
            }
        }
    }
}

/// What a wrong engine would report, for the negative check.
fn wrong_models(parts: &[Part], total: f64) -> [(&'static str, Props); 3] {
    let shapes = mass::body_props(parts);
    let weighed = |weigh: &dyn Fn(&Part) -> f64| -> Props {
        let parts: Vec<Part> = parts
            .iter()
            .map(|p| Part {
                density: weigh(p),
                ..p.clone()
            })
            .collect();
        with_total(&mass::body_props(&parts), total)
    };
    [
        (
            "the mass set and the inertia left",
            Props {
                mass: total,
                ..shapes
            },
        ),
        (
            "each shape given the same share",
            weighed(&|p| 1.0 / mass::volume(&mass::single(p.geom.clone(), 1.0))),
        ),
        ("the densities not used", weighed(&|_| 1.0)),
    ]
}

// Catches: an engine that stores the mass and keeps the old inertia, so that a heavy box
// spins like a light one; a centre of mass moved to the body's origin; a set mass that is
// multiplied by the number of shapes, or lost when a shape is attached or removed; a mass that
// cannot be given back to the densities; a mass that is reported and that a push does not find.
// Negative checks (N-oracle): three wrong models (`wrong_models`) are refused; the rule of the
// oracle gives the numbers Unity gave.
#[test]
fn at_05_04_a_set_mass_with_shapes() {
    check_the_rule_is_unitys();
    let mut refused = [0usize; 3];
    let mut asked = [0usize; 3];
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0504);
        for case in 0..CASES {
            let mut d = Draw::new(&mut rng, case);
            let (parts, total) = (some_parts(&mut d, case), set_mass(&mut d));
            let want = with_total(&mass::body_props(&parts), total);
            let truth = mass::principal(&want);
            let scale_c = norm(want.center).max(mass::body_radius(&parts, want.center));
            for (k, (_, wrong)) in wrong_models(&parts, total).iter().enumerate() {
                // A model says nothing where it is right by chance, or for one part.
                if k > 0 && parts.len() == 1 {
                    continue;
                }
                let wrong = mass::principal(wrong);
                asked[k] += 1;
                refused[k] += usize::from(
                    mass::compare(&wrong, &truth, EXACT_REL, scale_c, Some(AXIS_TOL)).is_err(),
                );
            }
        }
    }
    let names = wrong_models(&mass::single(Geom::Sphere { radius: 1.0 }, 1.0), 1.0).map(|w| w.0);
    for k in 0..3 {
        assert!(
            refused[k] * 10 >= asked[k] * 9 && asked[k] > 0,
            "N-oracle: \"{}\" is refused in {} of {} cases",
            names[k],
            refused[k],
            asked[k]
        );
    }
    println!("AT-05-04: wrong models refused {refused:?} of {asked:?} times: {names:?}");

    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0504);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let mut d = Draw::new(&mut rng, case);
            let (parts, total) = (some_parts(&mut d, case), set_mass(&mut d));
            let shapes = mass::body_props(&parts);
            let want = with_total(&shapes, total);

            // The mass first and the shapes after it, and the other way round.
            let mut world = world_for(2);
            let mut asset = 1;
            let early = world
                .create_body(&BodyDesc {
                    mass: BodyMass::Total(total as f32),
                    ..BodyDesc::default()
                })
                .expect("create_body refused a valid mass");
            let early_shapes = base::attach(&mut world, early, &parts, &mut asset);
            hold(&world, early, &parts, &want, &format!("{at}, mass first"));
            let late = world
                .create_body(&BodyDesc {
                    position: base::vec3([3.0, -2.0, 1.0]),
                    rotation: base::quat([0.5, -0.5, 0.5, 0.5]),
                    ..BodyDesc::default()
                })
                .expect("create_body refused a valid body");
            base::attach(&mut world, late, &parts, &mut asset);
            hold(&world, late, &parts, &shapes, &format!("{at}, no set mass"));
            let mut moving = world.body_state(late).expect("body_state");
            moving.linear_velocity = Vec3::new(1.0, 2.0, 3.0);
            moving.angular_velocity = Vec3::new(-3.0, 0.5, 0.25);
            world
                .set_body_state(late, &moving, phys_world::WakeMode::Wake)
                .expect("set_body_state refused valid velocities");
            let before = world.body_state(late).expect("body_state");
            world
                .set_body_mass(late, BodyMass::Total(total as f32))
                .expect("set_body_mass refused a valid mass");
            hold(&world, late, &parts, &want, &format!("{at}, shapes first"));
            assert_eq!(
                world.body_state(late).expect("body_state"),
                before,
                "{at}: a new mass moved the body or changed its velocity"
            );
            // A push finds the new mass and the new inertia, and not only the report does
            // (the rule of AT-03-11, with the numbers that were held to the oracle above).
            let rng = d.rng();
            let impulse = v3_of(v3_to_f32(scale(rng.unit_vec(), rng.log_range(0.01, 100.0))));
            let point = v3_of(v3_to_f32(scale(rng.unit_vec(), rng.range(0.0, 5.0))));
            let stored = push::stored_of(&base::reported(&world, late));
            let start = Pose {
                origin: base::v3(before.position),
                q: base::q4(before.rotation),
                v: base::v3(before.linear_velocity),
                w: base::v3(before.angular_velocity),
            };
            world
                .apply_impulse(late, base::vec3(impulse), base::vec3(point))
                .unwrap_or_else(|why| panic!("{at}: an impulse on a set mass: {why:?}"));
            let state = world.body_state(late).expect("body_state");
            let after = (
                base::v3(state.linear_velocity),
                base::v3(state.angular_velocity),
            );
            let rule = push::impulse_rule(&stored, &start, impulse, point, after, PUSH_ULP);
            if let Err(why) = rule {
                panic!("{at}: a push on a set mass of {total} kg: {why}");
            }

            // A shape goes: the mass stays, and the rest shares it.
            if parts.len() > 1 {
                world
                    .destroy_shape(early_shapes[0])
                    .expect("destroy_shape of a living shape");
                let rest = &parts[1..];
                let want = with_total(&mass::body_props(rest), total);
                hold(&world, early, rest, &want, &format!("{at}, a part less"));
            }
            // And back to the densities.
            world
                .set_body_mass(late, BodyMass::FromShapes)
                .expect("set_body_mass back to the shapes");
            let what = format!("{at}, the densities again");
            hold(&world, late, &parts, &shapes, &what);
        }
    }
}

/// A body with a set mass and no shape.
fn shapeless(total: f64) -> Stored {
    Stored {
        mass: total,
        center: [0.0; 3],
        moments: [SHAPELESS_MOMENT; 3],
        axes: mat_diag([1.0; 3]),
    }
}

/// The velocities after an impulse on a body at rest, in the arithmetic `docs/DECISIONS.md`
/// D-033 fixes for the engine: `f64`, every result rounded to `f32` once. The model of
/// `support/p03_push.rs` computes in `f32` throughout; its own rounding, through the rotation
/// matrix and back, can pass `PUSH_ULP` here, where the three moments are equal and the
/// rule's largest term has no room to spare.
fn pushed(stored: &Stored, start: &Pose, impulse: V3, point: V3) -> (V3, V3) {
    let r = sub(point, push::world_center(stored, start.origin, start.q));
    let turn = mat_vec(
        push::inverse_inertia_world(stored, start.q),
        cross(r, impulse),
    );
    (
        v3_of(v3_to_f32(scale(impulse, 1.0 / stored.mass))),
        v3_of(v3_to_f32(turn)),
    )
}

// Catches: a body with a mass and no shape that takes no push, as before this phase; one that
// has an infinite inertia and does not turn; one whose inertia grows with the mass; a force
// divided by the mass of the last shape; gravity that depends on the mass.
// Negative checks (N-oracle): a body without a set mass still refuses the push
// (`Unsupported`, D-039); the rule refuses a moment that equals the mass.
#[test]
fn at_05_04_a_set_mass_without_a_shape() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x1504);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let mut d = Draw::new(&mut rng, case);
            let total = set_mass(&mut d);
            let size = d.log_range(1.0e-3, 1.0e3);
            let rng = d.rng();
            let impulse = v3_of(v3_to_f32(scale(rng.unit_vec(), size)));
            let point = v3_of(v3_to_f32(scale(rng.unit_vec(), rng.range(0.0, 5.0))));
            let g = v3_of(v3_to_f32(scale(rng.unit_vec(), 9.81)));
            let rotation = q4_of(q4_to_f32(rng.quat()));
            let want = shapeless(total);
            let start = Pose {
                origin: [0.0; 3],
                q: rotation,
                v: [0.0; 3],
                w: [0.0; 3],
            };
            let rule = |after| push::impulse_rule(&want, &start, impulse, point, after, PUSH_ULP);
            rule(pushed(&want, &start, impulse, point))
                .expect("the reference model of an impulse passes its rule");
            if (total - 1.0).abs() > 0.01 && norm(cross(point, impulse)) > 1.0e-3 * size {
                let heavy = Stored {
                    moments: [total; 3],
                    ..want
                };
                let wrong = pushed(&heavy, &start, impulse, point);
                assert!(
                    rule(wrong).is_err(),
                    "N-oracle, {at}: a moment that equals the mass {total} passes the rule"
                );
            }

            let mut world = base::new_world(&base::config(
                base::tick_nanos(60),
                None,
                g,
                base::capacities(2, 2, 1),
            ));
            let desc = BodyDesc {
                rotation: base::quat(rotation),
                ..BodyDesc::default()
            };
            let plain = world
                .create_body(&desc)
                .expect("create_body refused a valid body");
            assert_eq!(
                world.apply_impulse(plain, base::vec3(impulse), base::vec3(point)),
                Err(PhysError::Unsupported),
                "N-oracle, {at}: a push on a body with no mass at all"
            );
            let body = world
                .create_body(&BodyDesc {
                    mass: BodyMass::Total(total as f32),
                    ..desc
                })
                .expect("create_body refused a valid mass");
            let got = base::reported(&world, body);
            let hold = |got: &Principal| {
                assert!(
                    within((got.mass - total).abs(), EXACT_REL * total)
                        && norm(got.center) == 0.0
                        && (got.moments.iter())
                            .all(|m| within((m - SHAPELESS_MOMENT).abs(), EXACT_REL)),
                    "{at}: {got:?}, not a mass of {total} kg at the origin with moments of 1"
                );
            };
            hold(&got);

            world
                .apply_impulse(body, base::vec3(impulse), base::vec3(point))
                .unwrap_or_else(|why| panic!("{at}: an impulse on a set mass: {why:?}"));
            let state = world.body_state(body).expect("body_state");
            let after = (
                base::v3(state.linear_velocity),
                base::v3(state.angular_velocity),
            );
            if let Err(why) = rule(after) {
                panic!("{at}, mass {total}: {why}");
            }

            // Gravity is the same for every mass: the two bodies fall side by side.
            let ticks = 3;
            let mut speeds = Vec::new();
            for _ in 0..ticks {
                base::plain_step(&mut world);
                let state = |b| world.body_state(b).expect("body_state").linear_velocity;
                speeds.push(base::v3(state(plain)));
                let fallen = sub(base::v3(state(body)), after.0);
                let off = norm(sub(fallen, base::v3(state(plain))));
                let term = norm(after.0).max(norm(g));
                assert!(
                    within(off, PUSH_ULP * f64::from(ticks) * ulp32(term)),
                    "{at}: a mass of {total} kg falls {fallen:?}, a body without one {speeds:?}"
                );
            }
            // With a shape the moments are the shape's, and without it they are back.
            let shape = world
                .create_shape(body, &base::default_shape())
                .expect("create_shape refused a valid shape");
            let ball = mass::single(Geom::Sphere { radius: 0.5 }, 1000.0);
            let scaled = with_total(&mass::body_props(&ball), total);
            self::hold(&world, body, &ball, &scaled, &format!("{at}, with a ball"));
            world
                .destroy_shape(shape)
                .expect("destroy_shape of a living shape");
            hold(&base::reported(&world, body));
        }
    }
}

// Catches: a mass of zero or below, or NaN, that is taken, or pulled to some smallest value
// without a word (Unity takes 0 for 1e-7); a refused call that changed something; a set mass
// that is lost while the body is static or kinematic; a call that wakes the body.
// Negative check (N-oracle): a good mass changes the image.
#[test]
fn at_05_04_what_is_refused_and_what_is_kept() {
    // 1e-39 is a positive `f32` whose inverse is not a finite one.
    let bad = [
        0.0,
        -0.0,
        -1.0,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        1.0e-39,
    ];
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x2504);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let mut d = Draw::new(&mut rng, case);
            let (parts, total) = (some_parts(&mut d, case), set_mass(&mut d));
            let want = with_total(&mass::body_props(&parts), total);
            let mut world = world_for(3);
            let body = world
                .create_body(&BodyDesc::default())
                .expect("create_body refused a valid body");
            if case % 2 == 1 {
                base::attach(&mut world, body, &parts, &mut 1);
            }
            world.set_asleep(body, true).expect("set_asleep");
            let before = base::image_of(&world);
            for x in bad {
                let mass = BodyMass::Total(x);
                assert_eq!(
                    world.set_body_mass(body, mass),
                    Err(PhysError::InvalidArgument),
                    "{at}: set_body_mass of {x:e}"
                );
                assert_eq!(
                    world.create_body(&BodyDesc {
                        mass,
                        ..BodyDesc::default()
                    }),
                    Err(PhysError::InvalidArgument),
                    "{at}: create_body with a mass of {x:e}"
                );
                assert!(
                    base::image_of(&world) == before,
                    "{at}: a refused mass of {x:e} changed the world"
                );
            }
            let gone = world
                .create_body(&BodyDesc::default())
                .expect("create_body refused a valid body");
            world.destroy_body(gone).expect("destroy_body");
            let mass = BodyMass::Total(total as f32);
            for dead in [gone, BodyHandle::NONE] {
                assert_eq!(
                    world.set_body_mass(dead, mass),
                    Err(PhysError::InvalidHandle),
                    "{at}: a mass for a dead handle"
                );
            }

            // Set on a body that cannot use it, and there when it can.
            let first = if case % 4 < 2 {
                BodyType::Static
            } else {
                BodyType::Kinematic
            };
            world.set_body_type(body, first).expect("set_body_type");
            if case % 2 == 0 {
                base::attach(&mut world, body, &parts, &mut 1);
            }
            world
                .set_body_mass(body, mass)
                .unwrap_or_else(|why| panic!("{at}: a mass for a {first:?} body: {why:?}"));
            assert_ne!(
                base::image_of(&world),
                before,
                "N-oracle, {at}: a good mass leaves the image as it was"
            );
            for other in [BodyType::Dynamic, BodyType::Kinematic, BodyType::Dynamic] {
                world.set_body_type(body, other).expect("set_body_type");
            }
            hold(&world, body, &parts, &want, &format!("{at}, dynamic again"));
            world.set_asleep(body, true).expect("set_asleep");
            world
                .set_body_mass(body, mass)
                .expect("set_body_mass of a sleeping body");
            assert!(
                world.body_state(body).expect("body_state").asleep,
                "{at}: a new mass woke the body"
            );
        }
    }
}

// Catches: a set mass that lives only in the inverse mass: a world loaded from an image, or
// restored, or a peer that compares hashes, then finds it gone when the next shape is
// attached; a mass left out of the state hash; a loader that takes a mass no call would take.
// Negative check (N-oracle): two worlds that differ only in where the same mass comes from
// behave differently once a shape is attached, so their hashes must differ.
#[test]
fn at_05_04_the_set_mass_is_state() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x3504);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let mut d = Draw::new(&mut rng, case);
            let total = set_mass(&mut d);
            let radius = f64::from(d.log_range(0.1, 2.0) as f32);
            let ball = mass::single(Geom::Sphere { radius }, mass::gen_density(&mut d));
            let mut extra = ball.clone();
            extra[0].pos = v3_of(v3_to_f32(scale(d.rng().unit_vec(), 3.0)));
            let both = [ball[0].clone(), extra[0].clone()];
            let ticks = d.rng().int(0, 3);

            let mut world = world_for(2);
            let body = world
                .create_body(&BodyDesc::default())
                .expect("create_body refused a valid body");
            base::attach(&mut world, body, &ball, &mut 1);
            let (own_hash, own_image) = (base::hash_of(&world), base::image_of(&world));
            // The same number of kilograms, set by the host.
            let same = base::reported(&world, body).mass as f32;
            world
                .set_body_mass(body, BodyMass::Total(same))
                .expect("set_body_mass refused a valid mass");
            assert!(
                base::hash_of(&world) != own_hash && base::image_of(&world) != own_image,
                "{at}: the state does not say that the mass of {same} kg was set"
            );

            world
                .set_body_mass(body, BodyMass::Total(total as f32))
                .expect("set_body_mass refused a valid mass");
            for _ in 0..ticks {
                base::plain_step(&mut world);
            }
            let (hash, bytes) = (base::hash_of(&world), base::image_of(&world));
            let assets = AssetTable::new(16).expect("an asset table");
            let limits = world.config().capacities;
            let mut loaded = World::read_image(&bytes, &assets, &limits)
                .unwrap_or_else(|why| panic!("{at}: the image with a set mass: {why:?}"));
            let mut snapshot = RollbackSnapshot::new();
            world.save_rollback(&mut snapshot).expect("save_rollback");
            world
                .set_body_mass(body, BodyMass::FromShapes)
                .expect("set_body_mass back to the shapes");
            base::attach(&mut world, body, &extra, &mut 1);
            world.restore_rollback(&snapshot).expect("restore_rollback");
            for (what, world) in [("loaded", &mut loaded), ("restored", &mut world)] {
                assert!(
                    base::hash_of(world) == hash && base::image_of(world) == bytes,
                    "{at}: the {what} world is not the one that was saved"
                );
                base::attach(world, body, &extra, &mut 1);
                let want = with_total(&mass::body_props(&both), total);
                let what = format!("{at}, {what}, then a shape attached");
                hold(world, body, &both, &want, &what);
            }
            assert_eq!(
                base::hash_of(&loaded),
                base::hash_of(&world),
                "{at}: the loaded and the restored world, a shape later"
            );

            // The loader is as strict as the calls: it treats its input as hostile.
            let fields = image::walk(&bytes, image_schema()).expect("the image of a world");
            let field = fields
                .iter()
                .find(|f| (f.part, f.name, f.record) == ("bodies", "set_mass", 0))
                .expect("the image has a field bodies.set_mass");
            assert_eq!(
                image::read_f32(&bytes, field.at),
                total as f32,
                "{at}: bodies.set_mass"
            );
            for x in [-1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                let mut changed = bytes.clone();
                image::write_f32(&mut changed, field.at, x);
                match World::read_image(&changed, &assets, &limits) {
                    Err(PhysError::BadImage { offset }) => assert_eq!(
                        offset as usize, field.at,
                        "{at}: a set mass of {x} in an image is refused at another place"
                    ),
                    other => panic!("{at}: a set mass of {x} in an image: {:?}", other.err()),
                }
            }
        }
    }
}

// Catches: a C layer that drops the mass, gives it in another field's place, or works out a
// mass of its own: the states of a C world and of a Rust world that get the same commands
// are equal to the bit, after every command.
// Negative check (N-oracle): each command changes the hash.
#[test]
fn at_05_04_the_c_interface_sets_the_same_mass() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x4504);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let mut d = Draw::new(&mut rng, case);
            // The corner cases of `Draw` give one value for every draw, so each gets a factor.
            let masses = [1.0, 2.0, 5.0, 3.0].map(|k| (k * set_mass(&mut d)) as f32);
            let c_world = abi::world(&abi::world_desc(abi::ENGINE));
            let mut caps = base::capacities(16, 16, 1);
            caps.pairs = 256;
            let mut world = base::new_world(&base::config(
                base::tick_nanos(60),
                Some(4),
                [0.0, f64::from(-9.81f32), 0.0],
                caps,
            ));
            let c_body = abi::body(
                c_world,
                &abi::BodyDesc {
                    mass: masses[0],
                    ..abi::body_desc()
                },
            );
            let body = world
                .create_body(&BodyDesc {
                    mass: BodyMass::Total(masses[0]),
                    ..BodyDesc::default()
                })
                .expect("create_body refused a valid mass");
            let mut seen = Vec::new();
            let mut same = |world: &World, what: &str| {
                let hash = base::hash_of(world);
                assert_eq!(abi::hash(c_world), hash, "{at}: after {what}");
                assert!(!seen.contains(&hash), "N-oracle, {at}: {what} is no change");
                seen.push(hash);
            };
            same(&world, "create_body with a mass");
            abi::shape(c_world, c_body, &abi::shape_desc());
            let a_box = phys_world::ShapeDesc {
                kind: phys_world::ShapeKind::Box {
                    half_extents: Vec3::new(0.5, 1.0, 1.5),
                },
                density: 1000.0,
                material: base::material(0.6, 0.6, 0.0),
                ..base::default_shape()
            };
            world
                .create_shape(body, &a_box)
                .expect("create_shape refused a valid shape");
            same(&world, "create_shape");
            for &mass in &masses[1..] {
                // SAFETY: a handle may be any number.
                let status = unsafe { abi::phys_body_set_mass(c_world, c_body, mass) };
                assert_eq!(status, abi::OK, "{at}: phys_body_set_mass of {mass}");
                world
                    .set_body_mass(body, BodyMass::Total(mass))
                    .expect("set_body_mass refused a valid mass");
                same(&world, "a new mass");
                let (impulse, point) = ([0.25 * mass, 0.0, -0.5 * mass], [0.5, 1.0, -0.25]);
                let status = abi::push(c_world, c_body, impulse, point);
                assert_eq!(status, abi::OK, "{at}: phys_body_apply_impulse");
                let turned = |x| base::vec3(v3_of(x));
                world
                    .apply_impulse(body, turned(impulse), turned(point))
                    .expect("apply_impulse refused a valid push");
                same(&world, "a push");
                abi::steps(c_world, 1);
                base::plain_step(&mut world);
                same(&world, "a step");
            }
            // SAFETY: a handle may be any number.
            let status = unsafe { abi::phys_body_set_mass(c_world, c_body, 0.0) };
            assert_eq!(status, abi::OK, "{at}: phys_body_set_mass of 0");
            world
                .set_body_mass(body, BodyMass::FromShapes)
                .expect("set_body_mass back to the shapes");
            same(&world, "the mass of the shapes");
            abi::destroy(c_world);
        }
    }
}
