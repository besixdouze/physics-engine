//! AT-05-01, the part that runs without Unity (gate item G5.1; `docs/spec/ACCEPTANCE.md`
//! section 3, Phase 5; `docs/spec/FFI.md` 9): the conversion between Unity's axes and the
//! engine's. The part in Unity, against Unity's own `Quaternion`, is
//! `integrations/unity/com.physics-engine.unity/Tests/`.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p05.rs"]
mod p05;

use p03::num::*;
use p03::rng::{Rng, seeds};
use p03::scenes as base;
use p05::abi;
use p05::mirror::{self, Map};
use phys_ffi::convert::{self, Convention};
use phys_world::{BodyDesc, BodyHandle, BodyMass, BodyType, ShapeKind, Vec3, World};

/// AT-05-01: "1e4 random rotations, vectors and angular velocities".
const CASES: usize = 10_000;
/// AT-05-01: "Commuting rule: 4 ulp". The map only changes signs and order, so what is left is
/// the rounding of the turned vector to `f32`.
const COMMUTING_ULP: f64 = 4.0;
/// How long the spin rule lets a body turn, in seconds. Any time will do.
const SPIN_SECONDS: f64 = 0.37;
/// Of the random cases, how many a wrong map must fail. Not all: a small turn about a lucky
/// axis can hide a fault. Nine in ten is far below what each wrong map reaches and far above
/// what a rule that looks at nothing would reach.
const WRONG_MAPS_CAUGHT: f64 = 0.9;

/// Bodies, ticks and rates of the world test.
const BODIES: usize = 300;
const TICKS: u64 = 60;
const RATES_HZ: [u64; 2] = [60, 120];

fn f3(v: V3) -> [f32; 3] {
    v3_to_f32(v)
}

/// How far two vectors are apart, in gaps of `f32` at the size `scale`.
fn gaps(a: V3, b: V3, scale: f64) -> f64 {
    norm(sub(a, b)) / ulp32(scale.max(f64::from(f32::MIN_POSITIVE)))
}

/// The three rules that make a map the right one. `q`, `v`, `w` are in the engine's axes.
/// The formulas for turning, spinning and the velocity of a point are the same in both axes:
/// that is what a host uses them for.
/// 1. Turn, then convert = convert, then turn.
/// 2. Spin for a while, then convert = convert, then spin.
/// 3. The velocity `w x r` of a point of the body, converted = the one the host computes.
fn commutes(map: &Map, q: [f32; 4], v: [f32; 3], w: [f32; 3]) -> Result<(), String> {
    let (q64, v64, w64) = (q4_of(q), v3_of(v), v3_of(w));
    let (host_q, host_v, host_w) = (
        q4_of((map.rotation)(q)),
        v3_of((map.vector)(v)),
        v3_of((map.axial)(w)),
    );
    let there = v3_of((map.vector)(f3(qrot(q64, v64))));
    let off = gaps(qrot(host_q, host_v), there, norm(v64));
    if !within(off, COMMUTING_ULP) {
        return Err(format!("a turned vector is off by {off} ulp"));
    }
    let turned = qmul(qexp(scale(w64, SPIN_SECONDS)), q64);
    let there = q4_of((map.rotation)(turned.map(|x| x as f32)));
    let here = qmul(qexp(scale(host_w, SPIN_SECONDS)), host_q);
    let off = (0..4)
        .map(|i| (here[i] - there[i]).powi(2))
        .sum::<f64>()
        .sqrt()
        / ulp32(1.0);
    if !within(off, COMMUTING_ULP) {
        return Err(format!("a spun rotation is off by {off} ulp"));
    }
    let there = v3_of((map.vector)(f3(cross(w64, v64))));
    let off = gaps(cross(host_w, host_v), there, norm(v64) * norm(w64));
    if !within(off, COMMUTING_ULP) {
        return Err(format!("the velocity of a point is off by {off} ulp"));
    }
    Ok(())
}

/// Rotation, vector and angular velocity of a case. The first cases are the corners: no turn,
/// a quarter and a half turn about each axis, zeros of both signs, the ends of the ranges.
fn case(rng: &mut Rng, k: usize) -> ([f32; 4], [f32; 3], [f32; 3]) {
    let half = std::f64::consts::FRAC_1_SQRT_2 as f32;
    let q = match k {
        0 => [0.0, 0.0, 0.0, 1.0],
        1 => [1.0, 0.0, 0.0, 0.0],
        2 => [0.0, 1.0, 0.0, 0.0],
        3 => [0.0, 0.0, 1.0, 0.0],
        4 => [half, 0.0, 0.0, half],
        5 => [0.0, half, 0.0, half],
        6 => [0.0, 0.0, half, half],
        7 => [-0.0, 0.0, -0.0, -1.0],
        _ => q4_to_f32(rng.quat()),
    };
    let size = match k {
        0 => 4000.0,
        1 => 1.0e-3,
        _ => rng.log_range(1.0e-3, 4000.0),
    };
    let v = match k {
        2 => [0.0, -0.0, 0.0],
        3 => [0.0, 0.0, -1.0],
        _ => f3(scale(rng.unit_vec(), size)),
    };
    let rate = rng.log_range(1.0e-3, 100.0);
    let w = match k {
        4 => [-0.0, 0.0, -0.0],
        _ => f3(scale(rng.unit_vec(), rate)),
    };
    (q, v, w)
}

fn bits<const N: usize>(x: [f32; N]) -> [u32; N] {
    x.map(f32::to_bits)
}

// Catches: the naive rotation rule `(x, y, -z, w)`; an angular velocity or a torque treated as
// an ordinary vector; X mirrored in place of Z; a map that rounds (a matrix product in place
// of a sign); a triangle whose winding is left as it was, which turns a mesh inside out.
// Negative check (N-oracle, before the crate is called): the table of FFI.md 9 passes the
// three rules, and five maps with one fault each fail them.
#[test]
fn at_05_01_the_conversion_functions() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0501);
        let mut caught = [0usize; mirror::WRONG.len()];
        for k in 0..CASES {
            let (q, v, w) = case(&mut rng, k);
            if let Err(why) = commutes(&mirror::UNITY, q, v, w) {
                panic!("the table of FFI.md 9 fails, seed {seed:#x}, case {k}: {why}");
            }
            for (map, caught) in mirror::WRONG.iter().zip(&mut caught) {
                *caught += usize::from(commutes(map, q, v, w).is_err());
            }
        }
        for (map, caught) in mirror::WRONG.iter().zip(&caught) {
            assert!(
                *caught as f64 >= WRONG_MAPS_CAUGHT * CASES as f64,
                "N-oracle: the rules catch {} in {caught} of {CASES} cases, seed {seed:#x}",
                map.name
            );
        }
        println!(
            "AT-05-01, seed {seed:#x}: the table passes {CASES} cases; N-oracle, wrong maps \
             refused: {:?}",
            mirror::WRONG
                .iter()
                .zip(&caught)
                .map(|(map, caught)| format!("{}: {caught}", map.name))
                .collect::<Vec<_>>()
        );
    }

    let unity = Map {
        name: "phys_ffi::convert, Unity",
        vector: |v| convert::vector(Convention::Unity, v),
        axial: |w| convert::axial(Convention::Unity, w),
        rotation: |q| convert::rotation(Convention::Unity, q),
    };
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0501);
        for k in 0..CASES {
            let at = format!("seed {seed:#x}, case {k}");
            let (q, v, w) = case(&mut rng, k);
            if let Err(why) = commutes(&unity, q, v, w) {
                panic!("{at}: {why}");
            }
            // The table itself, every sign of a zero included.
            let table = &mirror::UNITY;
            assert_eq!(
                bits((unity.vector)(v)),
                bits((table.vector)(v)),
                "{at}: vector"
            );
            assert_eq!(
                bits((unity.axial)(w)),
                bits((table.axial)(w)),
                "{at}: axial"
            );
            assert_eq!(
                bits((unity.rotation)(q)),
                bits((table.rotation)(q)),
                "{at}: rotation"
            );
            // "There and back: bit for bit."
            assert_eq!(
                bits((unity.vector)((unity.vector)(v))),
                bits(v),
                "{at}: vector, back"
            );
            assert_eq!(
                bits((unity.axial)((unity.axial)(w))),
                bits(w),
                "{at}: axial, back"
            );
            assert_eq!(
                bits((unity.rotation)((unity.rotation)(q))),
                bits(q),
                "{at}: rotation, back"
            );
            // The engine's own axes: nothing changes.
            let own = Convention::Engine;
            assert_eq!(bits(convert::vector(own, v)), bits(v), "{at}: engine axes");
            assert_eq!(bits(convert::axial(own, w)), bits(w), "{at}: engine axes");
            assert_eq!(
                bits(convert::rotation(own, q)),
                bits(q),
                "{at}: engine axes"
            );
            check_triangle(&mut rng, &unity, &at);
        }
    }
}

/// A triangle of three random points, converted, has its outward side where the converted
/// normal points. Without the swap of two indices it points the other way.
fn check_triangle(rng: &mut Rng, map: &Map, at: &str) {
    let points: [V3; 3] =
        std::array::from_fn(|_| v3_of(f3([0; 3].map(|_: i32| rng.range(-10.0, 10.0)))));
    let normal = |p: &[V3; 3], t: [u32; 3]| {
        let corner = t.map(|i| p[i as usize]);
        cross(sub(corner[1], corner[0]), sub(corner[2], corner[0]))
    };
    let order = [0, 1, 2];
    let there = normal(&points, order);
    if norm(there) < 1.0e-3 {
        return;
    }
    let there = v3_of((map.vector)(f3(there)));
    let host = points.map(|p| v3_of((map.vector)(f3(p))));
    assert!(
        dot(normal(&host, order), there) < 0.0,
        "N-oracle, {at}: a mirrored triangle keeps its winding, so this check says nothing"
    );
    let turned = convert::triangle(Convention::Unity, order);
    assert!(
        dot(normal(&host, turned), there) > 0.0,
        "{at}: the triangle {order:?} became {turned:?}, whose outward side is the inner one"
    );
    assert_eq!(
        convert::triangle(Convention::Unity, turned),
        order,
        "{at}: a triangle there and back"
    );
    assert_eq!(
        convert::triangle(Convention::Engine, order),
        order,
        "{at}: a triangle in the engine's axes"
    );
}

// ---------------------------------------------------------------- through the C interface

/// One body with one shape, in the numbers one host gives.
#[derive(Clone, Copy)]
struct Given {
    body: abi::BodyDesc,
    shape: abi::ShapeDesc,
}

fn given(rng: &mut Rng, k: usize) -> Given {
    let sizes = [0; 3].map(|_: i32| rng.log_range(0.1, 2.0) as f32);
    let kind = [abi::SPHERE, abi::BOX, abi::CAPSULE][k % 3];
    let speed = rng.range(0.0, 10.0);
    let spin = rng.range(0.0, 20.0);
    Given {
        body: abi::BodyDesc {
            body_type: match k % 7 {
                0 => abi::STATIC,
                1 => abi::KINEMATIC,
                _ => abi::DYNAMIC,
            },
            user_tag: k as u64,
            position: f3(scale(rng.unit_vec(), rng.range(0.0, 100.0))),
            rotation: q4_to_f32(rng.quat()),
            linear_velocity: f3(scale(rng.unit_vec(), speed)),
            angular_velocity: f3(scale(rng.unit_vec(), spin)),
            gravity_scale: rng.range(-1.0, 2.0) as f32,
            linear_damping: rng.range(0.0, 0.5) as f32,
            angular_damping: rng.range(0.0, 0.5) as f32,
            // Every third body has a mass of its own (AT-05-04); 0 is "from the shapes".
            mass: if k.is_multiple_of(3) {
                rng.log_range(0.1, 1000.0) as f32
            } else {
                0.0
            },
            enabled: u32::from(!k.is_multiple_of(11)),
            ..abi::body_desc()
        },
        shape: abi::ShapeDesc {
            kind,
            size: match kind {
                abi::SPHERE => [sizes[0], 0.0, 0.0],
                abi::BOX => sizes,
                _ => [sizes[0], sizes[1], 0.0],
            },
            local_position: f3(scale(rng.unit_vec(), rng.range(0.0, 1.0))),
            local_rotation: q4_to_f32(rng.quat()),
            density: rng.log_range(100.0, 5000.0) as f32,
            ..abi::shape_desc()
        },
    }
}

/// The same body in the other axes, by the test's own table.
fn mapped(map: &Map, g: &Given) -> Given {
    let mut out = *g;
    out.body.position = (map.vector)(g.body.position);
    out.body.rotation = (map.rotation)(g.body.rotation);
    out.body.linear_velocity = (map.vector)(g.body.linear_velocity);
    out.body.angular_velocity = (map.axial)(g.body.angular_velocity);
    out.shape.local_position = (map.vector)(g.shape.local_position);
    out.shape.local_rotation = (map.rotation)(g.shape.local_rotation);
    out
}

fn desc_of(convention: u32, gravity: [f32; 3], rate_hz: u64) -> abi::WorldDesc {
    abi::WorldDesc {
        gravity,
        tick_nanos: (1_000_000_000 + rate_hz / 2) / rate_hz,
        max_bodies: BODIES as u32,
        max_shapes: BODIES as u32,
        max_pairs: (BODIES * BODIES) as u32,
        ..abi::world_desc(convention)
    }
}

/// The world of these bodies through the C interface, and the bodies' handles.
fn world_of(desc: &abi::WorldDesc, all: &[Given]) -> (u64, Vec<u64>) {
    let world = abi::world(desc);
    let bodies = all
        .iter()
        .map(|g| {
            let body = abi::body(world, &g.body);
            abi::shape(world, body, &g.shape);
            body
        })
        .collect();
    (world, bodies)
}

/// `as f32` of the `f64` of an `f32` is that `f32`, so nothing is rounded on the way.
fn v(x: [f32; 3]) -> Vec3 {
    base::vec3(v3_of(x))
}

/// The same world made with the Rust API, in the engine's axes and with no C interface, and
/// its bodies.
fn rust_world(desc: &abi::WorldDesc, all: &[Given]) -> (World, Vec<BodyHandle>) {
    let mut bodies = Vec::new();
    let q = |x: [f32; 4]| base::quat(x.map(f64::from));
    let mut caps = base::capacities(desc.max_bodies, desc.max_shapes, desc.max_assets);
    caps.pairs = desc.max_pairs;
    let gravity = v3_of(desc.gravity);
    let mut world = base::new_world(&base::config(
        desc.tick_nanos,
        Some(desc.substeps),
        gravity,
        caps,
    ));
    for g in all {
        let (b, s) = (&g.body, &g.shape);
        // Field by field, so that a field of a later phase keeps its default.
        let mut desc = plain_body();
        desc.body_type = match b.body_type {
            abi::STATIC => BodyType::Static,
            abi::KINEMATIC => BodyType::Kinematic,
            _ => BodyType::Dynamic,
        };
        desc.position = v(b.position);
        desc.rotation = q(b.rotation);
        desc.linear_velocity = v(b.linear_velocity);
        desc.angular_velocity = v(b.angular_velocity);
        desc.gravity_scale = b.gravity_scale;
        desc.linear_damping = b.linear_damping;
        desc.angular_damping = b.angular_damping;
        desc.enabled = b.enabled == 1;
        desc.user_tag = b.user_tag;
        if b.mass != 0.0 {
            desc.mass = BodyMass::Total(b.mass);
        }
        let body = world
            .create_body(&desc)
            .expect("create_body refused a valid body");
        let mut desc = base::default_shape();
        desc.kind = match s.kind {
            abi::SPHERE => ShapeKind::Sphere { radius: s.size[0] },
            abi::BOX => ShapeKind::Box {
                half_extents: v(s.size),
            },
            _ => ShapeKind::Capsule {
                half_height: s.size[0],
                radius: s.size[1],
            },
        };
        desc.local_position = v(s.local_position);
        desc.local_rotation = q(s.local_rotation);
        desc.density = s.density;
        desc.material = base::material(s.static_friction, s.kinetic_friction, s.restitution);
        world
            .create_shape(body, &desc)
            .expect("create_shape refused a valid shape");
        bodies.push(body);
    }
    (world, bodies)
}

/// A push and a new mass for one body each, as a host gives them between two ticks.
struct Between {
    pushed: usize,
    impulse: [f32; 3],
    point: [f32; 3],
    weighed: usize,
    mass: f32,
}

fn between(rng: &mut Rng) -> Between {
    let mut one = || rng.int(0, BODIES as i64 - 1) as usize;
    let (pushed, weighed) = (one(), one());
    let size = rng.log_range(1.0, 1000.0);
    Between {
        pushed,
        impulse: f3(scale(rng.unit_vec(), size)),
        point: f3(scale(rng.unit_vec(), rng.range(0.0, 100.0))),
        weighed,
        mass: rng.log_range(0.1, 1000.0) as f32,
    }
}

/// The same through the C interface, the push as `map` has it.
fn give(world: u64, bodies: &[u64], given: &Between, map: Option<&Map>) {
    let turned = |x: [f32; 3]| map.map_or(x, |map| (map.vector)(x));
    let (impulse, point) = (turned(given.impulse), turned(given.point));
    let status = abi::push(world, bodies[given.pushed], impulse, point);
    assert_eq!(status, abi::OK, "phys_body_apply_impulse");
    // SAFETY: a handle may be any number.
    let status = unsafe { abi::phys_body_set_mass(world, bodies[given.weighed], given.mass) };
    assert_eq!(status, abi::OK, "phys_body_set_mass");
}

fn plain_body() -> BodyDesc {
    BodyDesc::default()
}

/// The records of the Unity world are the mirror of the engine world's, bit for bit, and name
/// the bodies the create calls named, in the order of their slots.
fn mirrored(unity: &[abi::BodyState], bodies: &[u64], engine: &[abi::BodyState]) {
    let map = &mirror::UNITY;
    assert_eq!(
        (unity.len(), engine.len()),
        (bodies.len(), bodies.len()),
        "one record for each body"
    );
    for (k, ((u, e), body)) in unity.iter().zip(engine).zip(bodies).enumerate() {
        assert_eq!(u.body, *body, "record {k} names another body");
        assert_eq!(
            (u.flags, bits(u.position), bits(u.rotation)),
            (
                e.flags,
                bits((map.vector)(e.position)),
                bits((map.rotation)(e.rotation))
            ),
            "record {k}: flags, position, rotation: {u:?} against {e:?}"
        );
        assert_eq!(
            (bits(u.linear_velocity), bits(u.angular_velocity)),
            (
                bits((map.vector)(e.linear_velocity)),
                bits((map.axial)(e.angular_velocity))
            ),
            "record {k}: linear and angular velocity: {u:?} against {e:?}"
        );
    }
}

// The whole way through the C interface. Three worlds of the same 300 bodies: one gets Unity
// numbers and converts them, one gets the numbers that the test converted with its own table,
// and one is made with the Rust API and no C interface. A correct conversion changes signs
// only, so all three hold the same state, to the bit: the state hashes are equal when the
// worlds are made and after every tick, and what the Unity world reports is the mirror of
// what the engine world reports. Between ticks all three get the same push and the same new
// mass.
// Catches: a push whose impulse or point is not converted, or is converted as a spin; a field
// that is converted on the way in and not on the way out, or not at all (gravity, the pose of
// a shape in its body, an angular velocity); the naive rotation; a conversion that is done
// twice; a conversion done in the state, so that a Unity peer and another one could never
// compare hashes; a C layer that passes a field in another's place; a batch copy in another
// order than ascending slots.
// Negative check (N-oracle): for each of the five wrong maps, a world whose numbers were
// converted with it has another state hash.
#[test]
fn at_05_01_a_unity_world_is_the_mirror_of_an_engine_world() {
    for seed in seeds() {
        for rate_hz in RATES_HZ {
            let at = format!("seed {seed:#x}, {rate_hz} Hz");
            let mut rng = Rng::new(seed, 0x1501 + rate_hz);
            // Gravity that is not along an axis: along Y it would not show a missing mirror.
            let gravity = f3(scale(rng.unit_vec(), 9.81));
            let all: Vec<Given> = (0..BODIES).map(|k| given(&mut rng, k)).collect();
            let with = |map: &Map| -> (abi::WorldDesc, Vec<Given>) {
                (
                    desc_of(abi::ENGINE, (map.vector)(gravity), rate_hz),
                    all.iter().map(|g| mapped(map, g)).collect(),
                )
            };
            let (unity, bodies) = world_of(&desc_of(abi::UNITY, gravity, rate_hz), &all);
            let (engine_desc, engine_all) = with(&mirror::UNITY);
            let (engine, engine_bodies) = world_of(&engine_desc, &engine_all);
            let (mut rust, rust_bodies) = rust_world(&engine_desc, &engine_all);

            for tick in 0..=TICKS {
                let want = rust.state_hash().expect("state_hash of a healthy world");
                assert_eq!(
                    abi::hash(engine),
                    want,
                    "{at}, tick {tick}: the C interface with the engine's axes against the Rust API"
                );
                assert_eq!(
                    abi::hash(unity),
                    want,
                    "{at}, tick {tick}: the world that converts from Unity's axes"
                );
                mirrored(&abi::states(unity), &bodies, &abi::states(engine));
                let given = between(&mut rng);
                give(unity, &bodies, &given, None);
                give(engine, &engine_bodies, &given, Some(&mirror::UNITY));
                let turned = |x| v((mirror::UNITY.vector)(x));
                rust.apply_impulse(
                    rust_bodies[given.pushed],
                    turned(given.impulse),
                    turned(given.point),
                )
                .expect("apply_impulse refused a valid push");
                let mass = BodyMass::Total(given.mass);
                rust.set_body_mass(rust_bodies[given.weighed], mass)
                    .expect("set_body_mass refused a valid mass");
                abi::steps(unity, 1);
                abi::steps(engine, 1);
                rust.step().expect("World::step");
            }
            for map in &mirror::WRONG {
                let (desc, all) = with(map);
                let (wrong, _) = world_of(&desc, &all);
                let (right, _) = world_of(&engine_desc, &engine_all);
                assert_ne!(
                    abi::hash(wrong),
                    abi::hash(right),
                    "N-oracle, {at}: a world converted with {} has the same state",
                    map.name
                );
                abi::destroy(wrong);
                abi::destroy(right);
            }
            abi::destroy(unity);
            abi::destroy(engine);
        }
    }
}
