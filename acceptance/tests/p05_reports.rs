//! What the engine and its C interface say about a world, where a wrong answer passed every locked
//! test (finding m3 of `docs/phases/phase-05/P05-gate-REVIEW.md`): the enabled bit of a copied
//! state, the two counts of a step's report, and the masses a loader takes (AT-05-02 and
//! AT-05-04; `docs/phases/phase-05/PLAN.md` sections 4 and 6; `docs/DECISIONS.md` D-051).
//!
//! Tolerance: none.
//!
//! **What no test here can show, and why.** ABI 1.0 has no call that puts a body to sleep, so bit
//! 3 of `flags` (asleep) is 0 in every state a host can reach; and a slot is retired after more
//! than four thousand million uses, which no test makes through the C interface. Both have a unit
//! test inside `phys_ffi` that puts such a world into the registry.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p05.rs"]
mod p05;

use p03::image;
use p03::rng::{Rng, seeds};
use p03::scenes as base;
use p05::abi::{self, *};
use phys_world::{AssetTable, BodyMass, PhysError, World, image_schema};

const CASES: usize = 100;

// Catches: a copied state without the enabled bit, or with it always set; a type in another
// place; a bit that is lost by a step.
// Negative check (N-oracle): each world has bodies of both kinds.
#[test]
fn at_05_02_the_flags_of_a_copied_state() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x5502);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let w = world(&world_desc([UNITY, ENGINE][case % 2]));
            let many = rng.int(2, 16) as usize;
            let mut want = Vec::new();
            for k in 0..many {
                let body_type = [STATIC, KINEMATIC, DYNAMIC][rng.int(0, 2) as usize];
                // The first two differ, the others are drawn.
                let enabled = if k < 2 {
                    k as u32
                } else {
                    rng.int(0, 1) as u32
                };
                let b = body(
                    w,
                    &BodyDesc {
                        body_type,
                        enabled,
                        position: [4.0 * k as f32, 0.0, 0.0],
                        mass: 1.0,
                        ..body_desc()
                    },
                );
                want.push((b, body_type | if enabled == 1 { ENABLED } else { 0 }));
            }
            for tick in 0..3 {
                let got: Vec<(u64, u32)> = states(w).iter().map(|s| (s.body, s.flags)).collect();
                assert_eq!(got, want, "{at}, tick {tick}: (body, flags)");
                steps(w, 1);
            }
            destroy(w);
        }
    }
}

// Catches: a report that always says 0, or counts every body, or those that left in this tick
// only.
// Negative check (N-oracle): before the bodies leave, the same world reports 0.
#[test]
fn at_05_02_the_report_counts_the_bodies_out_of_range() {
    /// The bound of the world on each axis (`docs/DECISIONS.md` D-042; AT-04-05).
    const BOUND: f32 = 4000.0;
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x6502);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let w = world(&WorldDesc {
                gravity: [0.0; 3],
                ..world_desc([UNITY, ENGINE][case % 2])
            });
            let (leave, stay) = (rng.int(1, 8) as u32, rng.int(0, 8) as u32);
            for k in 0..leave + stay {
                // 5 m inside the bound. 120 m/s are 2 m in a tick: outside after three ticks,
                // inside after two.
                let (axis, side) = (rng.int(0, 2) as usize, rng.sign() as f32);
                let mut desc = BodyDesc {
                    mass: 1.0,
                    ..body_desc()
                };
                desc.position[(axis + 1) % 3] = 10.0 * k as f32;
                if k < leave {
                    desc.position[axis] = side * (BOUND - 5.0);
                    desc.linear_velocity[axis] = side * 120.0;
                }
                body(w, &desc);
            }
            for tick in 1..=6 {
                let (status, report) = step(w);
                let want = if tick < 3 { 0 } else { leave };
                assert_eq!(
                    (status, report.out_of_range_bodies),
                    (OK, want),
                    "{at}, tick {tick}: {leave} of {} bodies leave in tick 3",
                    leave + stay
                );
            }
            destroy(w);
        }
    }
}

/// The image of a world with one dynamic body and one shape, with a field of it written over.
fn changed(bytes: &[u8], part: &str, name: &str, value: u32) -> Vec<u8> {
    let fields = image::walk(bytes, image_schema()).expect("the image of a world");
    let field = fields
        .iter()
        .find(|f| (f.part, f.name, f.record) == (part, name, 0))
        .unwrap_or_else(|| panic!("the image has a field {part}.{name}"));
    let mut out = bytes.to_vec();
    image::write_u32(&mut out, field.at, value);
    out
}

fn one_body(shapes: u32) -> World {
    let mut world = base::new_world(&base::config(
        base::tick_nanos(60),
        None,
        [0.0; 3],
        base::capacities(4, 4, 1),
    ));
    let body = world
        .create_body(&phys_world::BodyDesc {
            mass: BodyMass::Total(1.0),
            ..Default::default()
        })
        .expect("create_body refused a valid body");
    for _ in 0..shapes {
        world
            .create_shape(body, &base::default_shape())
            .expect("create_shape refused a valid shape");
    }
    world
}

fn load(bytes: &[u8]) -> Result<World, PhysError> {
    let assets = AssetTable::new(1).expect("an asset table");
    World::read_image(bytes, &assets, &base::capacities(4, 4, 1))
}

// Catches: a report that always says 0 retired slots: a host then never learns that a world wears
// out. Thousands of millions of uses are not run here: an image says that a slot has been used
// that often, which is an image that can be, and the last use is made by the engine.
// Negative check (N-oracle): the same world, whose slots are one use younger, reports 0.
#[test]
fn at_05_02_the_report_counts_the_retired_slots() {
    for shapes in 0..=3u32 {
        let bytes = base::image_of(&one_body(shapes));
        // The last generation a slot is used with, and the one before it.
        for (generation, body_retires) in [(u32::MAX - 1, 1), (u32::MAX - 2, 0)] {
            let mut old = changed(&bytes, "bodies", "generation", generation);
            if shapes > 0 {
                old = changed(&old, "shapes", "generation", generation);
            }
            let mut world = load(&old).expect("an image of a world whose slots are nearly used up");
            let report = world.step().expect("a tick");
            assert_eq!(report.retired_slots, 0, "nothing was destroyed yet");
            let body = world.body_at(0).expect("the body").body;
            assert_eq!(body.generation(), generation, "the body of the image");
            world.destroy_body(body).expect("destroy_body");
            let want = body_retires * (1 + shapes.min(1));
            for tick in 0..2 {
                let report = world.step().expect("a tick");
                assert_eq!(
                    report.retired_slots, want,
                    "{shapes} shapes, generation {generation:#x}, tick {tick} after the destroy"
                );
            }
        }
    }
}

// Catches: a loader that takes a set mass which the call refuses, or refuses one which it takes,
// so that an image the engine wrote cannot be loaded, or an image gives a body a mass that no
// call would (D-051, point 1): a negative zero, 1e-39 kg.
// The rule is written here on the bits: a finite `f32` above 2^-128 kg, the smallest whose
// inverse is finite. The one value only an image has is the zero with no bit set: "from the
// shapes".
// Negative check (N-oracle): the table has masses on both sides of the rule, next to each other.
#[test]
fn at_05_04_the_loader_and_the_call_take_the_same_masses() {
    /// 2^-128: its inverse is 2^128, the first number beyond `f32`.
    const TOO_SMALL: u32 = 0x0020_0000;
    const INFINITE: u32 = 0x7F80_0000;
    let bytes = base::image_of(&one_body(0));
    let check = |bits: u32| {
        let mass = f32::from_bits(bits);
        let good = bits > TOO_SMALL && bits < INFINITE;
        let mut world = one_body(0);
        let body = world.body_at(0).expect("the body").body;
        let called = world.set_body_mass(body, BodyMass::Total(mass));
        let loaded = load(&changed(&bytes, "bodies", "set_mass", bits));
        assert_eq!(called.is_ok(), good, "the call, {mass:e} ({bits:#010x})");
        match loaded {
            Ok(loaded) => assert!(
                good || bits == 0,
                "the loader takes {mass:e} ({bits:#010x}), hash {:#x}",
                base::hash_of(&loaded)
            ),
            Err(why) => assert!(
                !good && bits != 0 && matches!(why, PhysError::BadImage { .. }),
                "the loader refuses {mass:e} ({bits:#010x}) with {why:?}"
            ),
        }
        good
    };
    let edges = [
        0,
        0x8000_0000, // -0
        1,
        TOO_SMALL - 1,
        TOO_SMALL,
        TOO_SMALL + 1,
        0x007F_FFFF, // the largest subnormal
        0x0080_0000, // the smallest normal number
        1.0e-39f32.to_bits(),
        (-1.0e-39f32).to_bits(),
        1.0f32.to_bits(),
        (-1.0f32).to_bits(),
        INFINITE - 1,
        INFINITE,
        f32::NAN.to_bits(),
        f32::NEG_INFINITY.to_bits(),
    ];
    let taken = edges.iter().filter(|&&bits| check(bits)).count();
    assert_eq!(taken, 5, "N-oracle: the masses of the table that are taken");
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x5504);
        for _ in 0..20 * CASES {
            check(rng.next_u64() as u32);
            // Near the smallest mass, where a rule on the value and not on its inverse is wrong.
            check((TOO_SMALL as i64 + rng.int(-1000, 1000)) as u32);
        }
    }
}

// Catches: the same through the C interface, where either zero is "from the shapes".
// Negative check (N-oracle): the smallest mass that is taken is next to one that is refused.
#[test]
fn at_05_04_the_smallest_mass_through_the_c_interface() {
    let w = abi::world(&world_desc(UNITY));
    let b = body(w, &body_desc());
    // SAFETY: a handle may be any number.
    let set = |bits: u32| unsafe { phys_body_set_mass(w, b, f32::from_bits(bits)) };
    for (bits, want) in [
        (0, OK),
        (0x8000_0000, OK),
        (1, INVALID_ARGUMENT),
        (0x0020_0000, INVALID_ARGUMENT),
        (0x0020_0001, OK),
        (0x8020_0001, INVALID_ARGUMENT),
        (0x7F7F_FFFF, OK),
    ] {
        assert_eq!(set(bits), want, "a mass with the bits {bits:#010x}");
    }
    destroy(w);
}
