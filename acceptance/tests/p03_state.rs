//! AT-03-07, AT-03-08 and AT-03-12: the fixed step, the state hash and the first
//! snapshot, and bad numbers (gate items G3.5, G3.6, E4; BC-16).
//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 3. The byte layout these tests read is
//! `docs/spec/SNAPSHOT.md`.
//!
//! None of the three has a tolerance. AT-03-07: "Bit equality. Reason: the tick is fixed, so
//! nothing may depend on the frame length." AT-03-08: "restore must give the same bits, or
//! replay diverges." AT-03-12: "an invalid value is either refused or it is not."

#[path = "support/p03.rs"]
mod p03;

use p03::host::{self, HostLoop};
use p03::image;
use p03::num::fnv1a;
use p03::rng::{Draw, Rng, seeds};
use p03::scenes::{self, FlightScene, Scene, StateScene};
use phys_world::{
    BodyDesc, BodyState, BodyType, FixedStep, Material, PhysError, Quat, RollbackSnapshot,
    ShapeDesc, ShapeKind, Vec3, WakeMode, World, WorldConfig,
};
use std::collections::BTreeSet;

// ---- Case counts and ranges --------------------------------------------------------------

/// AT-03-08: "1 to 200 bodies; save tick T up to 300; K from 1 to 300 ticks after it".
const REPLAY_MAX_BODIES: i64 = 200;
const REPLAY_MAX_SAVE_TICK: i64 = 300;
const REPLAY_MAX_TICKS: i64 = 300;
const REPLAY_CASES_PER_SEED: usize = 100;
/// The worlds whose every field is changed in turn, by body count, and the ticks they
/// run first so that forces, changed properties and reused slots are in the image.
const COVERAGE_BODIES: [usize; 3] = [1, 12, 60];
const COVERAGE_TICKS: u64 = 20;
/// The world of AT-03-12, "a world from AT-03-08".
const REFUSAL_BODIES: usize = 20;
const REFUSAL_TICKS: u64 = 10;

// ---- AT-03-07 ----------------------------------------------------------------------------

fn step_one(scene: &mut FlightScene) {
    scenes::drive(scene, 1, &mut scenes::plain_step);
}

// Catches: `dt` taken from the frame time, substeps that depend on the frame rate, a
// catch-up loop that runs different ticks after a dropped backlog, and a host helper that
// does not follow the documented rule.
// Negative check (N-oracle): a variable-`dt` loop must give different hashes.
#[test]
fn at_03_07_fixed_step_accumulator() {
    for seed in seeds() {
        let plain = host::model_plain(seed, scenes::FLIGHT_BODIES);
        for kind in host::HOST_LOOPS {
            if let Err(why) = host::loops_agree(
                &plain,
                &host::model_fixed(seed, scenes::FLIGHT_BODIES, kind),
            ) {
                panic!(
                    "the reference model (whole fixed ticks) fails the rule, {kind:?}, seed {seed:#x}: {why}"
                );
            }
            // At 1/60 s a frame is one tick, so the wrong model is right there.
            if kind != HostLoop::Hz60 {
                let wrong = host::model_variable(seed, scenes::FLIGHT_BODIES, kind);
                assert!(
                    host::loops_agree(&plain, &wrong).is_err(),
                    "N-oracle: a variable-dt loop gives the plain run's hashes, {kind:?}, seed {seed:#x}"
                );
            }
        }
        println!(
            "AT-03-07: seed {seed:#x}: fixed ticks agree on 4 host loops; variable dt is rejected on 3"
        );
    }

    for seed in seeds() {
        let mut scene = FlightScene::new(seed, 60);
        assert_eq!(
            scene.world().config().tick_nanos,
            host::TICK_NANOS,
            "the 60 Hz tick is not 16,666,667 ns"
        );
        let mut plain = vec![scene.hash()];
        for _ in 0..host::LAST_TICK {
            step_one(&mut scene);
            plain.push(scene.hash());
        }

        for kind in host::HOST_LOOPS {
            let mut scene = FlightScene::new(seed, 60);
            assert_eq!(
                scene.hash(),
                plain[0],
                "the same seed built another world; seed {seed:#x}"
            );
            let mut fixed = FixedStep::new(host::TICK_NANOS, host::MAX_TICKS_PER_FRAME)
                .expect("FixedStep::new");
            let mut own = host::OwnAccumulator::default();
            let (mut run, mut dropped) = (Vec::new(), 0u64);
            for (index, frame) in host::frames(kind).enumerate() {
                let got = fixed.advance(frame);
                let want = own.advance(frame);
                assert_eq!(
                    (got.run, got.dropped),
                    want,
                    "{kind:?}, frame {index} of {frame} ns: FixedStep says (run, dropped) other than the rule of KT-3 part A"
                );
                dropped += got.dropped;
                for _ in 0..got.run {
                    if scene.tick() < host::LAST_TICK {
                        step_one(&mut scene);
                        run.push((scene.tick(), scene.hash()));
                    }
                }
                if scene.tick() >= host::LAST_TICK {
                    break;
                }
            }
            if let Err(why) = host::loops_agree(&plain, &run) {
                panic!("{kind:?}, seed {seed:#x}: {why}");
            }
            if kind == HostLoop::Irregular {
                assert!(dropped > 0, "the 250 ms frame dropped no backlog");
            }
        }
        assert!(
            FixedStep::new(0, host::MAX_TICKS_PER_FRAME).is_err(),
            "FixedStep::new takes a tick of 0 ns"
        );
        assert!(
            FixedStep::new(host::TICK_NANOS, 0).is_err(),
            "FixedStep::new takes a limit of 0 ticks"
        );
    }
}

// ---- AT-03-08 ----------------------------------------------------------------------------

// Catches: state left out of the in-process snapshot or of the portable image (the replay
// diverges), a hash that is not the hash of the image's state bytes, a loader that changes
// what it reads, and anything that depends on how a world was made (stepped or loaded).
#[test]
fn at_03_08_replay_after_restore_gives_the_same_hashes() {
    // The test's own FNV-1a, against the published vectors of the algorithm (64 bits).
    assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);

    for seed in seeds() {
        println!("AT-03-08 replay: seed {seed:#x}, {REPLAY_CASES_PER_SEED} cases");
        let mut rng = Rng::new(seed, 0x0308_0002);
        for case in 0..REPLAY_CASES_PER_SEED {
            let mut d = Draw::new(&mut rng, case);
            let bodies = d.log_int(1, REPLAY_MAX_BODIES) as usize;
            let save_tick = d.log_int(0, REPLAY_MAX_SAVE_TICK) as u64;
            let ticks = d.log_int(1, REPLAY_MAX_TICKS) as u64;
            let world_seed = d.rng().next_u64();
            let rate = scenes::DEFAULT_RATES_HZ[case % 2];
            let mut scene = StateScene::new(world_seed, bodies, rate);
            if let Err(why) = scene.replay_check(save_tick, ticks) {
                panic!(
                    "case {case}: {bodies} bodies at {rate} Hz, saved at tick {save_tick}, replayed for {ticks} ticks, \
                     seed {seed:#x}: {why}"
                );
            }
        }
    }
}

// Catches: a field that is saved and not hashed, or hashed and not restored; raw memory
// hashed with padding (the hash would not be the FNV-1a of the image's state bytes); a
// schema that leaves bytes of the image unnamed; a field of SNAPSHOT.md that is missing.
// A new field that the schema names and the loader or the hash forgets fails here too.
#[test]
fn at_03_08_hash_covers_every_field_of_the_schema() {
    // The two lists of this test name each field of SNAPSHOT.md section 4 once.
    let listed: BTreeSet<(&str, &str)> = image::VALUE_FIELDS
        .iter()
        .chain(&image::LINK_FIELDS)
        .copied()
        .collect();
    assert_eq!(
        listed.len(),
        image::VALUE_FIELDS.len() + image::LINK_FIELDS.len(),
        "a field is listed twice"
    );

    for seed in seeds() {
        let mut accepted: BTreeSet<(&str, &str)> = BTreeSet::new();
        let (mut changes, mut refused) = (0usize, 0usize);
        for (n, &bodies) in COVERAGE_BODIES.iter().enumerate() {
            let rate = scenes::DEFAULT_RATES_HZ[n % 2];
            let mut scene = StateScene::new(seed.wrapping_add(n as u64), bodies, rate);
            for _ in 0..COVERAGE_TICKS {
                scene.inputs();
                scenes::plain_step(&mut scene.world);
            }
            // Commands that wait for the next tick are state too.
            scene.inputs();
            let original = scenes::image_of(&scene.world);
            let hash = scenes::hash_of(&scene.world);
            assert_eq!(
                image::independent_hash(&original),
                Ok(hash),
                "state_hash() is not FNV-1a over sections 2 to 10 of the image; seed {seed:#x}"
            );

            let schema = phys_world::image_schema();
            let named: BTreeSet<(&str, &str)> = schema
                .iter()
                .flat_map(|section| section.parts.iter())
                .flat_map(|part| part.fields.iter().map(move |field| (part.name, field.name)))
                .collect();
            for field in &listed {
                assert!(
                    named.contains(field),
                    "the schema lacks {}.{} of SNAPSHOT.md section 4",
                    field.0,
                    field.1
                );
            }
            let fields = image::walk(&original, schema).unwrap_or_else(|why| {
                panic!("the schema does not describe the image, seed {seed:#x}: {why}")
            });

            for field in &fields {
                let mut changed = original.clone();
                if !image::mutate(&mut changed, field) {
                    continue;
                }
                changes += 1;
                let what = format!("{}.{} of record {}", field.part, field.name, field.record);
                match World::read_image(&changed, &scene.assets, &scene.caps) {
                    Err(_) => refused += 1,
                    Ok(world) => {
                        assert_ne!(
                            scenes::hash_of(&world),
                            hash,
                            "{what} was changed in the image and the loaded world has the old hash: the field is \
                             not restored or not hashed; seed {seed:#x}"
                        );
                        assert!(
                            scenes::image_of(&world) == changed,
                            "{what}: the loader did not keep the bytes it read; seed {seed:#x}"
                        );
                        accepted.insert((field.part, field.name));
                    }
                }
            }
        }
        println!(
            "AT-03-08 coverage: seed {seed:#x}: {changes} one-field changes, {refused} refused by the loader, {} accepted",
            changes - refused
        );
        for field in image::VALUE_FIELDS {
            assert!(
                accepted.contains(&field),
                "no change of {}.{} was accepted by the loader in any of the worlds; seed {seed:#x}",
                field.0,
                field.1
            );
        }
    }
}

// ---- AT-03-12 ----------------------------------------------------------------------------

const NON_FINITE: [(&str, f32); 3] = [
    ("NaN", f32::NAN),
    ("+infinity", f32::INFINITY),
    ("-infinity", f32::NEG_INFINITY),
];

/// One float of an argument of type `T`, by name, with the way to set it.
type Poke<T> = (String, Box<dyn Fn(&mut T, f32)>);

fn scalar<T: 'static>(name: &str, set: fn(&mut T, f32)) -> Vec<Poke<T>> {
    vec![(name.to_string(), Box::new(set))]
}

fn vector<T: 'static>(name: &str, get: fn(&mut T) -> &mut Vec3) -> Vec<Poke<T>> {
    vec![
        (
            format!("{name}.x"),
            Box::new(move |t: &mut T, v: f32| get(t).x = v),
        ),
        (
            format!("{name}.y"),
            Box::new(move |t: &mut T, v: f32| get(t).y = v),
        ),
        (
            format!("{name}.z"),
            Box::new(move |t: &mut T, v: f32| get(t).z = v),
        ),
    ]
}

fn rotation<T: 'static>(name: &str, get: fn(&mut T) -> &mut Quat) -> Vec<Poke<T>> {
    vec![
        (
            format!("{name}.x"),
            Box::new(move |t: &mut T, v: f32| get(t).x = v),
        ),
        (
            format!("{name}.y"),
            Box::new(move |t: &mut T, v: f32| get(t).y = v),
        ),
        (
            format!("{name}.z"),
            Box::new(move |t: &mut T, v: f32| get(t).z = v),
        ),
        (
            format!("{name}.w"),
            Box::new(move |t: &mut T, v: f32| get(t).w = v),
        ),
    ]
}

/// The call must fail with `InvalidArgument` and leave the hash and every byte of the
/// image as they were.
fn refused(world: &mut World, what: &str, call: &dyn Fn(&mut World) -> Result<(), PhysError>) {
    let (hash, bytes) = (scenes::hash_of(world), scenes::image_of(world));
    assert_eq!(
        call(world),
        Err(PhysError::InvalidArgument),
        "{what}: not refused as an invalid argument"
    );
    assert_eq!(
        scenes::hash_of(world),
        hash,
        "{what}: refused, and the hash changed"
    );
    assert!(
        scenes::image_of(world) == bytes,
        "{what}: refused, and the state changed"
    );
}

/// Every float of the argument in turn as NaN, +infinity and -infinity; then the values
/// that are out of range; then the valid argument, which must be taken (a call that
/// refuses everything would pass the rest). Returns the number of refusals checked.
fn check_call<T: Clone>(
    world: &mut World,
    name: &str,
    good: &T,
    pokes: &[Poke<T>],
    out_of_range: &[(&str, T)],
    call: &dyn Fn(&mut World, &T) -> Result<(), PhysError>,
) -> usize {
    let mut count = 0;
    for (field, poke) in pokes {
        for (label, bad) in NON_FINITE {
            let mut argument = good.clone();
            poke(&mut argument, bad);
            refused(world, &format!("{name} with {field} = {label}"), &|w| {
                call(w, &argument)
            });
            count += 1;
        }
    }
    for (label, argument) in out_of_range {
        refused(world, &format!("{name} with {label}"), &|w| {
            call(w, argument)
        });
        count += 1;
    }
    assert_eq!(call(world, good), Ok(()), "{name} refuses valid arguments");
    count
}

#[derive(Clone, Copy)]
struct Pair {
    a: Vec3,
    b: Vec3,
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

const ZERO_QUAT: Quat = Quat {
    x: 0.0,
    y: 0.0,
    z: 0.0,
    w: 0.0,
};
/// Twice the identity: its length is not 1 within 1e-3 (ARCHITECTURE.md section 6).
const LONG_QUAT: Quat = Quat {
    x: 0.0,
    y: 0.0,
    z: 0.0,
    w: 2.0,
};

fn good_body() -> BodyDesc {
    BodyDesc {
        body_type: BodyType::Dynamic,
        position: v(1.0, 2.0, 3.0),
        rotation: Quat {
            x: 0.5,
            y: 0.5,
            z: 0.5,
            w: 0.5,
        },
        linear_velocity: v(0.5, -1.0, 2.0),
        angular_velocity: v(1.0, 0.25, -0.5),
        gravity_scale: 0.5,
        linear_damping: 0.125,
        angular_damping: 0.25,
        ..BodyDesc::default()
    }
}

fn good_shape() -> ShapeDesc {
    // Every field that Phase 3 has is set; a later phase's fields keep their defaults.
    let mut desc = scenes::default_shape();
    desc.kind = ShapeKind::Sphere { radius: 0.5 };
    desc.local_position = v(0.125, 0.0, -0.25);
    desc.local_rotation = Quat {
        x: 0.5,
        y: -0.5,
        z: 0.5,
        w: 0.5,
    };
    desc.density = 1000.0;
    desc.material = scenes::material(0.75, 0.5, 0.25);
    desc
}

/// The sizes of every shape kind, each float in turn non-finite, negative and zero. A
/// capsule's half height may be zero (that is a sphere), so only its other values are
/// tried there.
fn bad_shape_kinds() -> Vec<(String, ShapeKind)> {
    let mut out = Vec::new();
    let mut values: Vec<(&str, f32)> = NON_FINITE.to_vec();
    values.extend([("a negative number", -1.0), ("zero", 0.0)]);
    for (label, bad) in values {
        out.push((
            format!("a sphere's radius = {label}"),
            ShapeKind::Sphere { radius: bad },
        ));
        for axis in 0..3 {
            let mut half = [0.5f32, 0.25, 0.125];
            half[axis] = bad;
            let half_extents = v(half[0], half[1], half[2]);
            out.push((
                format!("a box's half extent {axis} = {label}"),
                ShapeKind::Box { half_extents },
            ));
        }
        out.push((
            format!("a capsule's radius = {label}"),
            ShapeKind::Capsule {
                half_height: 0.5,
                radius: bad,
            },
        ));
        if bad != 0.0 {
            out.push((
                format!("a capsule's half height = {label}"),
                ShapeKind::Capsule {
                    half_height: bad,
                    radius: 0.25,
                },
            ));
        }
    }
    out
}

fn bad_materials() -> Vec<(&'static str, Material)> {
    vec![
        (
            "negative static friction",
            scenes::material(-0.25, 0.0, 0.25),
        ),
        (
            "negative kinetic friction",
            scenes::material(0.75, -0.25, 0.25),
        ),
        (
            "kinetic friction above static friction",
            scenes::material(0.5, 0.75, 0.25),
        ),
    ]
}

// Catches: a NaN or an infinity stored silently, a setter that validates after it has
// written, a zero or a long quaternion normalised into something, a mass that is not
// positive, friction that is negative or larger moving than at rest, and a call that
// refuses valid arguments too.
#[test]
fn at_03_12_bad_numbers_are_refused() {
    for seed in seeds() {
        for rate in scenes::DEFAULT_RATES_HZ {
            let mut scene = StateScene::new(seed, REFUSAL_BODIES, rate);
            for _ in 0..REFUSAL_TICKS {
                scene.inputs();
                scenes::plain_step(&mut scene.world);
            }
            let world = &mut scene.world;
            let body = world
                .create_body(&good_body())
                .expect("create_body with valid arguments");
            let shape = world
                .create_shape(body, &good_shape())
                .expect("create_shape with valid arguments");
            let mut count = 0;

            // create_body
            let mut pokes = vector::<BodyDesc>("position", |d| &mut d.position);
            pokes.extend(rotation::<BodyDesc>("rotation", |d| &mut d.rotation));
            pokes.extend(vector::<BodyDesc>("linear_velocity", |d| {
                &mut d.linear_velocity
            }));
            pokes.extend(vector::<BodyDesc>("angular_velocity", |d| {
                &mut d.angular_velocity
            }));
            pokes.extend(scalar::<BodyDesc>("gravity_scale", |d, x| {
                d.gravity_scale = x
            }));
            pokes.extend(scalar::<BodyDesc>("linear_damping", |d, x| {
                d.linear_damping = x
            }));
            pokes.extend(scalar::<BodyDesc>("angular_damping", |d, x| {
                d.angular_damping = x
            }));
            let out_of_range = [
                (
                    "a zero quaternion",
                    BodyDesc {
                        rotation: ZERO_QUAT,
                        ..good_body()
                    },
                ),
                (
                    "a quaternion of length 2",
                    BodyDesc {
                        rotation: LONG_QUAT,
                        ..good_body()
                    },
                ),
                (
                    "negative linear damping",
                    BodyDesc {
                        linear_damping: -1.0,
                        ..good_body()
                    },
                ),
                (
                    "negative angular damping",
                    BodyDesc {
                        angular_damping: -1.0,
                        ..good_body()
                    },
                ),
            ];
            count += check_call(
                world,
                "create_body",
                &good_body(),
                &pokes,
                &out_of_range,
                &|w, d| w.create_body(d).map(|_| ()),
            );

            // create_shape
            let mut pokes = vector::<ShapeDesc>("local_position", |d| &mut d.local_position);
            pokes.extend(rotation::<ShapeDesc>("local_rotation", |d| {
                &mut d.local_rotation
            }));
            pokes.extend(scalar::<ShapeDesc>("density", |d, x| d.density = x));
            pokes.extend(scalar::<ShapeDesc>("static_friction", |d, x| {
                d.material.static_friction = x
            }));
            pokes.extend(scalar::<ShapeDesc>("kinetic_friction", |d, x| {
                d.material.kinetic_friction = x
            }));
            pokes.extend(scalar::<ShapeDesc>("restitution", |d, x| {
                d.material.restitution = x
            }));
            let kinds = bad_shape_kinds();
            let mut out_of_range: Vec<(&str, ShapeDesc)> = kinds
                .iter()
                .map(|(label, kind)| {
                    (
                        label.as_str(),
                        ShapeDesc {
                            kind: *kind,
                            ..good_shape()
                        },
                    )
                })
                .collect();
            out_of_range.extend([
                (
                    "a zero quaternion",
                    ShapeDesc {
                        local_rotation: ZERO_QUAT,
                        ..good_shape()
                    },
                ),
                (
                    "a quaternion of length 2",
                    ShapeDesc {
                        local_rotation: LONG_QUAT,
                        ..good_shape()
                    },
                ),
                (
                    "negative density (negative mass)",
                    ShapeDesc {
                        density: -1000.0,
                        ..good_shape()
                    },
                ),
                (
                    "zero density (no mass)",
                    ShapeDesc {
                        density: 0.0,
                        ..good_shape()
                    },
                ),
            ]);
            for (label, material) in bad_materials() {
                out_of_range.push((
                    label,
                    ShapeDesc {
                        material,
                        ..good_shape()
                    },
                ));
            }
            count += check_call(
                world,
                "create_shape",
                &good_shape(),
                &pokes,
                &out_of_range,
                &|w, d| w.create_shape(body, d).map(|_| ()),
            );

            // set_body_state
            let state = world.body_state(body).expect("body_state");
            let mut pokes = vector::<BodyState>("position", |s| &mut s.position);
            pokes.extend(rotation::<BodyState>("rotation", |s| &mut s.rotation));
            pokes.extend(vector::<BodyState>("linear_velocity", |s| {
                &mut s.linear_velocity
            }));
            pokes.extend(vector::<BodyState>("angular_velocity", |s| {
                &mut s.angular_velocity
            }));
            let out_of_range = [
                (
                    "a zero quaternion",
                    BodyState {
                        rotation: ZERO_QUAT,
                        ..state
                    },
                ),
                (
                    "a quaternion of length 2",
                    BodyState {
                        rotation: LONG_QUAT,
                        ..state
                    },
                ),
            ];
            for mode in [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto] {
                count += check_call(
                    world,
                    "set_body_state",
                    &state,
                    &pokes,
                    &out_of_range,
                    &|w, s| w.set_body_state(body, s, mode),
                );
            }

            // apply_force, apply_impulse, apply_torque
            let push = Pair {
                a: v(1.0, 2.0, 3.0),
                b: v(0.5, 0.25, -0.5),
            };
            let mut pokes = vector::<Pair>("the vector", |p| &mut p.a);
            pokes.extend(vector::<Pair>("the point", |p| &mut p.b));
            count += check_call(world, "apply_force", &push, &pokes, &[], &|w, p| {
                w.apply_force(body, p.a, p.b)
            });
            count += check_call(world, "apply_impulse", &push, &pokes, &[], &|w, p| {
                w.apply_impulse(body, p.a, p.b)
            });
            count += check_call(world, "apply_torque", &push, &pokes[..3], &[], &|w, p| {
                w.apply_torque(body, p.a)
            });

            // set_gravity_scale, set_damping
            let numbers = Pair {
                a: v(0.5, 0.25, 0.0),
                b: v(0.0, 0.0, 0.0),
            };
            let pokes = scalar::<Pair>("the scale", |p, x| p.a.x = x);
            count += check_call(
                world,
                "set_gravity_scale",
                &numbers,
                &pokes,
                &[],
                &|w, p| w.set_gravity_scale(body, p.a.x),
            );
            let mut pokes = scalar::<Pair>("linear damping", |p, x| p.a.x = x);
            pokes.extend(scalar::<Pair>("angular damping", |p, x| p.a.y = x));
            let out_of_range = [
                (
                    "negative linear damping",
                    Pair {
                        a: v(-1.0, 0.25, 0.0),
                        ..numbers
                    },
                ),
                (
                    "negative angular damping",
                    Pair {
                        a: v(0.5, -1.0, 0.0),
                        ..numbers
                    },
                ),
            ];
            count += check_call(
                world,
                "set_damping",
                &numbers,
                &pokes,
                &out_of_range,
                &|w, p| w.set_damping(body, p.a.x, p.a.y),
            );

            // set_shape_material
            let material = scenes::material(0.75, 0.5, 0.25);
            let mut pokes = scalar::<Material>("static_friction", |m, x| m.static_friction = x);
            pokes.extend(scalar::<Material>("kinetic_friction", |m, x| {
                m.kinetic_friction = x
            }));
            pokes.extend(scalar::<Material>("restitution", |m, x| m.restitution = x));
            count += check_call(
                world,
                "set_shape_material",
                &material,
                &pokes,
                &bad_materials(),
                &|w, m| w.set_shape_material(shape, m),
            );

            // register_hull: one coordinate of one point in turn.
            let corners: Vec<Vec3> = (0..8)
                .map(|k| {
                    v(
                        (k & 1) as f32,
                        ((k >> 1) & 1) as f32,
                        ((k >> 2) & 1) as f32 * 0.5,
                    )
                })
                .collect();
            for (label, bad) in NON_FINITE {
                for axis in 0..3 {
                    let mut points = corners.clone();
                    match axis {
                        0 => points[5].x = bad,
                        1 => points[5].y = bad,
                        _ => points[5].z = bad,
                    }
                    refused(
                        world,
                        &format!("register_hull with coordinate {axis} of a point = {label}"),
                        &|w| w.register_hull(77, &points).map(|_| ()),
                    );
                    count += 1;
                }
            }
            world
                .register_hull(77, &corners)
                .expect("register_hull with valid points");

            // World::new: there is no world whose state could change.
            let config = scenes::config(
                scenes::tick_nanos(rate),
                None,
                [0.0, -9.81, 0.0],
                scene.caps,
            );
            let mut bad_configs: Vec<(String, WorldConfig)> = Vec::new();
            for (label, bad) in NON_FINITE {
                for (axis, gravity) in [v(bad, -9.81, 0.0), v(0.0, bad, 0.0), v(0.0, -9.81, bad)]
                    .into_iter()
                    .enumerate()
                {
                    bad_configs.push((
                        format!("gravity component {axis} = {label}"),
                        WorldConfig { gravity, ..config },
                    ));
                }
            }
            bad_configs.push((
                "a tick of 0 ns".into(),
                WorldConfig {
                    tick_nanos: 0,
                    ..config
                },
            ));
            bad_configs.push((
                "0 substeps".into(),
                WorldConfig {
                    substeps: 0,
                    ..config
                },
            ));
            for (label, bad) in &bad_configs {
                assert_eq!(
                    World::new(bad).err(),
                    Some(PhysError::InvalidArgument),
                    "World::new with {label}: not refused as an invalid argument"
                );
                count += 1;
            }
            assert!(
                World::new(&config).is_ok(),
                "World::new refuses a valid configuration"
            );

            println!(
                "AT-03-12: seed {seed:#x}, {rate} Hz: {count} bad calls refused, state and hash unchanged"
            );
        }
    }
}

// Catches: a loader that takes NaN or infinity; a step that carries on with a non-finite
// state; a poisoned world that still steps, takes commands or gives a hash (a NaN in the
// hash); a restore that does not bring the world back.
#[test]
fn at_03_12_non_finite_state_poisons_the_world() {
    const TAG: u64 = 0x0312_0BAD_F10A_7000;
    for seed in seeds() {
        for rate in scenes::DEFAULT_RATES_HZ {
            let mut scene = StateScene::new(seed, 8, rate);
            let desc = BodyDesc {
                body_type: BodyType::Dynamic,
                user_tag: TAG,
                ..BodyDesc::default()
            };
            let body = scene.world.create_body(&desc).expect("create_body");
            scene
                .world
                .create_shape(body, &good_shape())
                .expect("create_shape");
            for _ in 0..5 {
                scene.inputs();
                scenes::plain_step(&mut scene.world);
            }
            let sane = scenes::image_of(&scene.world);
            let fields = image::walk(&sane, phys_world::image_schema())
                .unwrap_or_else(|why| panic!("the schema does not describe the image: {why}"));
            let record = fields
                .iter()
                .find(|f| {
                    f.part == "bodies"
                        && f.name == "user_tag"
                        && image::read_u64(&sane, f.at) == TAG
                })
                .expect("the tagged body is not in the image")
                .record;
            let at = |name: &str| {
                fields
                    .iter()
                    .find(|f| f.part == "bodies" && f.record == record && f.name == name)
                    .unwrap_or_else(|| panic!("no field bodies.{name}"))
                    .at
            };

            // The loader refuses what is not finite (NETCODE.md 6, "Every float is finite").
            for (label, bad) in NON_FINITE {
                let mut bytes = sane.clone();
                image::write_f32(&mut bytes, at("linear_velocity"), bad);
                let loaded = World::read_image(&bytes, &scene.assets, &scene.caps);
                assert!(
                    matches!(loaded, Err(PhysError::BadImage { .. })),
                    "an image with a velocity of {label} was not refused as a bad image; seed {seed:#x}"
                );
            }

            // A huge and finite state is not the loader's to judge. The body is at the
            // largest f32 and moves outward at the largest f32, so the first substep's
            // position is past the largest f32 whatever the step is.
            let mut bytes = sane.clone();
            image::write_f32(&mut bytes, at("position"), f32::MAX);
            image::write_f32(&mut bytes, at("linear_velocity"), f32::MAX);
            let mut world = World::read_image(&bytes, &scene.assets, &scene.caps)
                .unwrap_or_else(|e| panic!("an image with a huge and finite velocity was refused with {e:?}; seed {seed:#x}"));
            let loaded_hash = scenes::hash_of(&world);
            let mut snapshot = RollbackSnapshot::new();
            world
                .save_rollback(&mut snapshot)
                .expect("save_rollback of a healthy world");

            assert_eq!(
                world.step().err(),
                Some(PhysError::NonFinite),
                "the step after the huge velocity; seed {seed:#x}"
            );
            assert_eq!(
                world.step().err(),
                Some(PhysError::WorldPoisoned),
                "a poisoned world stepped again"
            );
            assert_eq!(
                world.state_hash(),
                Err(PhysError::WorldPoisoned),
                "a poisoned world gave a hash"
            );
            assert_eq!(
                world.set_gravity_scale(body, 1.0),
                Err(PhysError::WorldPoisoned),
                "a poisoned world took a setter"
            );
            assert_eq!(
                world.create_body(&BodyDesc::default()).err(),
                Some(PhysError::WorldPoisoned),
                "a poisoned world took a create call"
            );

            world
                .restore_rollback(&snapshot)
                .expect("a poisoned world refuses the restore");
            assert_eq!(
                world.state_hash(),
                Ok(loaded_hash),
                "after the restore the hash is not the saved one"
            );
            // Restored means usable: the same state steps into the same wall, and the
            // error is NonFinite again, not WorldPoisoned.
            assert_eq!(
                world.step().err(),
                Some(PhysError::NonFinite),
                "after the restore the world is still poisoned"
            );
        }
    }
}
