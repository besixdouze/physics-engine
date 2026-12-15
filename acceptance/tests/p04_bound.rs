//! AT-04-05 (proposed: `docs/research/BRIEF_CHANGES.md` BC-51; the rules are the plan's,
//! `docs/phases/phase-04/PLAN.md` and `docs/DECISIONS.md` D-041): the world bound.
//!
//! The user's decision (`docs/DECISIONS.md` D-034): the bound is the working range of
//! `docs/spec/ARCHITECTURE.md` 4.2, 4 km from the origin, and it "is enforced from the
//! phase that adds the broad-phase". `docs/STATUS.md`: "The plan run says where else the
//! bound is enforced (`create_body`, `set_body_state`, a body that flies out during a
//! step) and what each case returns." What the plan proposes, and these tests hold:
//!
//! - A position is inside if every coordinate of the body's origin is within 4,000 m of
//!   zero, 4,000 m itself included. That is a cube, not a ball: the gap between two `f32`
//!   values, which is the reason for the bound, depends on each coordinate alone.
//! - `create_body` and `set_body_state` refuse a position outside with `InvalidArgument`
//!   and change nothing, as they refuse a number that is not finite.
//! - The loader of an image refuses it with `BadImage` at the field.
//! - A body that leaves during a step is not stopped, clamped, moved back, put to sleep or
//!   disabled (`CLAUDE.md`, never 2). The step succeeds, and `StepReport` counts the
//!   bodies in use whose position is outside, in every tick, for as long as they are.
//!   The host decides what to do with them.
//!
//! The step's check for numbers that are not finite comes first and is not changed:
//! AT-03-12 stays as it is.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p04.rs"]
mod p04;

use p03::image;
use p03::num::*;
use p03::rigid::{self, FallCase, FallRow};
use p03::rng::{Rng, seeds};
use p03::scenes as base;
use p04::bp::{self, ModelBody, ModelBroadPhase, ModelKind, ModelWorld, Observation, Subject};
use p04::scene::{EngineSubject, Scene};
use phys_world::{
    AssetTable, BodyDesc, BodyHandle, BodyType, PhysError, RollbackSnapshot, WakeMode, World,
    image_schema,
};

/// The working range: "within 4 km of the origin" (`ARCHITECTURE.md` 4.2; D-016, D-034).
const WORLD_BOUND: f64 = 4000.0;
/// Cases for each seed in the tests of the commands and of the step.
const CASES: usize = 8;
/// Cases for each seed in the test of the loader: each has 6 bodies, 3 axes and 2 sides.
const LOADER_CASES: usize = 4;
/// Ticks of the run with bodies far outside the bound.
const FAR_TICKS: u64 = 120;

const KINDS: [BodyType; 3] = [BodyType::Static, BodyType::Kinematic, BodyType::Dynamic];

/// The nearest `f32`, as an `f64`: what the engine is given.
fn r32(x: f64) -> f64 {
    f64::from(x as f32)
}

/// The next `f32` farther from zero.
fn beyond(x: f32) -> f32 {
    f32::from_bits(x.to_bits() + 1)
}

fn is_outside(x: V3) -> bool {
    x.iter().any(|c| c.abs() > WORLD_BOUND)
}

/// A position inside the bound, anywhere in the cube.
fn inside(rng: &mut Rng) -> V3 {
    [
        r32(rng.range(-WORLD_BOUND, WORLD_BOUND)),
        r32(rng.range(-WORLD_BOUND, WORLD_BOUND)),
        r32(rng.range(-WORLD_BOUND, WORLD_BOUND)),
    ]
}

/// Six positions that are inside and as far out as a position can be: one on each face
/// of the cube.
fn on_the_faces(rng: &mut Rng) -> Vec<V3> {
    let mut out = Vec::new();
    for axis in 0..3 {
        for sign in [-1.0, 1.0] {
            let mut x = inside(rng);
            x[axis] = sign * WORLD_BOUND;
            out.push(x);
        }
    }
    out
}

/// The coordinates that are outside, on the positive side: the first `f32` beyond the
/// bound, one anywhere up to the largest `f32`, and the largest `f32`.
fn coordinates_outside(rng: &mut Rng) -> [f32; 3] {
    let edge = beyond(WORLD_BOUND as f32);
    [
        edge,
        rng.log_range(f64::from(edge), f64::from(f32::MAX)) as f32,
        f32::MAX,
    ]
}

/// Eighteen positions with one coordinate outside the bound and the two others inside.
fn outside_the_faces(rng: &mut Rng) -> Vec<V3> {
    let mut out = Vec::new();
    for axis in 0..3 {
        for sign in [-1.0, 1.0] {
            for value in coordinates_outside(rng) {
                let mut x = inside(rng);
                x[axis] = sign * f64::from(value);
                out.push(x);
            }
        }
    }
    out
}

fn body_at(body_type: BodyType, position: V3) -> BodyDesc {
    BodyDesc {
        body_type,
        position: base::vec3(position),
        ..BodyDesc::default()
    }
}

fn same_bits(got: phys_world::Vec3, want: V3) -> bool {
    let want = base::vec3(want);
    got.x.to_bits() == want.x.to_bits()
        && got.y.to_bits() == want.y.to_bits()
        && got.z.to_bits() == want.z.to_bits()
}

// AT-04-05, the commands: `create_body` and `set_body_state` refuse a position with a
// coordinate beyond 4,000 m with `InvalidArgument` and change nothing; 4,000 m itself is
// inside. For the three body types, enabled and disabled, and the three wake modes.
// Catches: no bound at all (the engine of Phase 3), a bound that is a ball (the corners
// of the cube are then refused), a bound that leaves out its own edge, a bound on one
// axis or on one sign, a bound that `set_body_state` does not have, a refusal that still
// stores the position or takes a slot.
// Negative check (N-oracle): the same calls with the coordinate on the face of the cube
// must be taken and must store the position bit for bit; they run first, for every seed.
#[test]
fn at_04_05_commands_refuse_a_position_outside_the_bound() {
    // "0.24 mm at 4 km" (`ARCHITECTURE.md` 4.2): the first `f32` beyond the bound is one
    // such gap beyond it, so the test's edge is the edge.
    assert_eq!(
        f64::from(beyond(WORLD_BOUND as f32)) - WORLD_BOUND,
        ulp32(WORLD_BOUND),
        "the first f32 beyond the bound"
    );
    for refuse in [false, true] {
        for seed in seeds() {
            for case in 0..CASES {
                let mut rng = Rng::new(seed, 0x0405 + case as u64);
                let kind = KINDS[case % 3];
                let mut world = base::new_world(&base::config(
                    base::tick_nanos(60),
                    None,
                    [0.0, -9.81, 0.0],
                    base::capacities(8, 8, 1),
                ));
                // The body that `set_body_state` is tried on.
                let home = inside(&mut rng);
                let body = world
                    .create_body(&body_at(kind, home))
                    .expect("create_body refused a body inside the bound");
                world
                    .create_shape(body, &base::default_shape())
                    .expect("create_shape refused a valid shape");
                if case % 2 == 1 {
                    world.set_enabled(body, false).expect("set_enabled");
                }
                let at = format!("seed {seed:#x}, case {case}, a {kind:?} body");
                if !refuse {
                    for x in on_the_faces(&mut rng) {
                        let made = world.create_body(&body_at(kind, x)).unwrap_or_else(|why| {
                            panic!("N-oracle, {at}: create_body at {x:?} was refused: {why:?}")
                        });
                        let stored = world.body_state(made).expect("body_state").position;
                        assert!(
                            same_bits(stored, x),
                            "{at}: created at {x:?}, is at {stored:?}"
                        );
                        world.destroy_body(made).expect("destroy_body");
                        for mode in [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto] {
                            let mut state = world.body_state(body).expect("body_state");
                            state.position = base::vec3(x);
                            world
                                .set_body_state(body, &state, mode)
                                .unwrap_or_else(|why| {
                                    panic!(
                                        "N-oracle, {at}: set_body_state to {x:?} with {mode:?} \
                                         was refused: {why:?}"
                                    )
                                });
                            let stored = world.body_state(body).expect("body_state").position;
                            assert!(same_bits(stored, x), "{at}: set to {x:?}, is at {stored:?}");
                            state.position = base::vec3(home);
                            world
                                .set_body_state(body, &state, WakeMode::Keep)
                                .expect("set_body_state refused the position the body had");
                        }
                    }
                    continue;
                }
                for x in outside_the_faces(&mut rng) {
                    let image = base::image_of(&world);
                    assert_eq!(
                        world.create_body(&body_at(kind, x)),
                        Err(PhysError::InvalidArgument),
                        "{at}: create_body at {x:?}, outside the bound of {WORLD_BOUND} m"
                    );
                    for mode in [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto] {
                        let mut state = world.body_state(body).expect("body_state");
                        state.position = base::vec3(x);
                        assert_eq!(
                            world.set_body_state(body, &state, mode),
                            Err(PhysError::InvalidArgument),
                            "{at}: set_body_state to {x:?} with {mode:?}, outside the bound of \
                             {WORLD_BOUND} m"
                        );
                    }
                    assert!(
                        base::image_of(&world) == image,
                        "{at}: the refused commands for {x:?} changed the world"
                    );
                }
            }
        }
    }
}

fn field_of(bytes: &[u8], name: &str, record: usize) -> image::FieldAt {
    *image::walk(bytes, image_schema())
        .expect("the image of a healthy world")
        .iter()
        .find(|f| f.part == "bodies" && f.name == name && f.record == record)
        .unwrap_or_else(|| panic!("the image has no field bodies.{name} of record {record}"))
}

// AT-04-05, the loader: "From Phase 4 the loader of an image refuses a position outside
// it" (`docs/STATUS.md`; `docs/spec/NETCODE.md` 6, stage 3: "Positions lie within a stated
// world bound"): `BadImage` with an offset inside the position field of the body.
// For the three body types, with a shape and without one.
// Catches: a loader with no bound (Phase 3's), one that checks only bodies with shapes
// (through their boxes) or only dynamic ones, a refusal with another code or at another
// field, a bound that leaves out its own edge.
// Negative check (N-oracle): the same field set to exactly 4,000 m must be taken and the
// bytes kept; it runs first, for every seed. It is asked of the bodies with no shape:
// moving a body in an image moves its shapes too, and if the enlarged boxes become part
// of the image (PLAN.md, section 0, option B) a loader may refuse boxes that no longer
// hold their shapes. A body with no shape has no box.
#[test]
fn at_04_05_the_loader_refuses_a_position_outside_the_bound() {
    for refuse in [false, true] {
        for seed in seeds() {
            for case in 0..LOADER_CASES {
                let mut rng = Rng::new(seed, 0x1405 + case as u64);
                let caps = base::capacities(8, 8, 1);
                let mut world = base::new_world(&base::config(
                    base::tick_nanos(60),
                    None,
                    [0.0, -9.81, 0.0],
                    caps,
                ));
                let mut slots = Vec::new();
                for with_shape in [false, true] {
                    for kind in KINDS {
                        let body = world
                            .create_body(&body_at(kind, inside(&mut rng)))
                            .expect("create_body refused a body inside the bound");
                        if with_shape {
                            world
                                .create_shape(body, &base::default_shape())
                                .expect("create_shape refused a valid shape");
                        }
                        slots.push((kind, with_shape, body.index() as usize));
                    }
                }
                let original = base::image_of(&world);
                let assets = AssetTable::new(1).expect("an asset table");
                World::read_image(&original, &assets, &caps)
                    .expect("the loader refused the engine's own image");
                for (kind, with_shape, slot) in &slots {
                    let field = field_of(&original, "position", *slot);
                    for axis in 0..3 {
                        for sign in [-1.0f32, 1.0] {
                            let shape = if *with_shape { "one shape" } else { "no shape" };
                            let at = format!(
                                "seed {seed:#x}, case {case}: bodies.position[{axis}] of the \
                                 {kind:?} body with {shape}"
                            );
                            if !refuse {
                                if *with_shape {
                                    continue;
                                }
                                let mut changed = original.clone();
                                let value = sign * WORLD_BOUND as f32;
                                image::write_f32(&mut changed, field.at + 4 * axis, value);
                                let loaded = World::read_image(&changed, &assets, &caps)
                                    .unwrap_or_else(|why| {
                                        panic!(
                                            "N-oracle, {at} set to {value}: the loader refused \
                                             it with {why:?}; the bound itself is inside"
                                        )
                                    });
                                assert!(
                                    base::image_of(&loaded) == changed,
                                    "{at} set to {value}: the loader did not keep the bytes"
                                );
                                continue;
                            }
                            for value in coordinates_outside(&mut rng) {
                                let value = sign * value;
                                let mut changed = original.clone();
                                image::write_f32(&mut changed, field.at + 4 * axis, value);
                                match World::read_image(&changed, &assets, &caps) {
                                    Err(PhysError::BadImage { offset }) => assert!(
                                        (field.at..field.at + 12).contains(&(offset as usize)),
                                        "{at} set to {value}: refused at byte {offset}; the \
                                         field is at bytes {} to {}",
                                        field.at,
                                        field.at + 11
                                    ),
                                    Err(other) => panic!(
                                        "{at} set to {value}: refused with {other:?}, expected \
                                         BadImage at the field"
                                    ),
                                    Ok(_) => panic!(
                                        "{at} set to {value}: the loader took the image; the \
                                         bound is {WORLD_BOUND} m"
                                    ),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One body of the test of the step.
#[derive(Clone, Copy, Debug)]
struct Mover {
    kinematic: bool,
    /// A dynamic body with gravity scale 1. The others have gravity scale 0 or are
    /// kinematic, and move at the velocity they have.
    falls: bool,
    x0: V3,
    v0: V3,
}

/// One case of the test of the step. Every number is the exact `f64` of an `f32`.
#[derive(Clone, Debug)]
struct LeaveCase {
    rate_hz: u32,
    /// Gravity is `(0, -g, 0)`.
    g: f64,
    h: f64,
    substeps: u32,
    ticks: u32,
    movers: Vec<Mover>,
}

/// The movers whose path the case is built around, by their place in the list.
const AT_REST_ON_A_FACE: usize = 0;
const INWARD_FROM_A_FACE: usize = 1;
const LEAVERS: [usize; 3] = [2, 3, 4];
const THROWN_OUT_AND_BACK: usize = 5;
const FAR_INSIDE: usize = 6;

/// A point `depth` metres inside a face of the cube, with its two other coordinates
/// well inside, and the face: its axis and its side.
fn near_a_face(rng: &mut Rng, depth: f64) -> (V3, usize, f64) {
    let (axis, sign) = (rng.int(0, 2) as usize, rng.sign());
    let mut x = [
        r32(rng.range(-3000.0, 3000.0)),
        r32(rng.range(-3000.0, 3000.0)),
        r32(rng.range(-3000.0, 3000.0)),
    ];
    x[axis] = r32(sign * (WORLD_BOUND - depth));
    (x, axis, sign)
}

fn draw_case(seed: u64, case: usize) -> LeaveCase {
    let mut rng = Rng::new(seed, 0x2405 + case as u64);
    let rate_hz = base::DEFAULT_RATES_HZ[case % 2];
    let substeps = base::default_substeps();
    let h = f64::from(base::expected_h(base::tick_nanos(rate_hz), substeps));
    // 2.5 to 4 seconds.
    let ticks = rng.int(5, 8) as u32 * rate_hz / 2;
    let seconds = f64::from(ticks) / f64::from(rate_hz);
    let g = r32(rng.range(8.0, 20.0));
    let mut movers = Vec::new();
    let sideways = |rng: &mut Rng, axis: usize, along: f64| -> V3 {
        let mut v = [
            r32(rng.range(-5.0, 5.0)),
            r32(rng.range(-5.0, 5.0)),
            r32(rng.range(-5.0, 5.0)),
        ];
        v[axis] = r32(along);
        v
    };

    // 0: at rest on a face. It is inside, and stays: the bound includes its own edge.
    let (x0, _, _) = near_a_face(&mut rng, 0.0);
    movers.push(Mover {
        kinematic: false,
        falls: false,
        x0,
        v0: [0.0; 3],
    });
    // 1: starts on a face and moves inward. Never outside.
    let (x0, axis, sign) = near_a_face(&mut rng, 0.0);
    let speed = rng.range(1.0, 10.0);
    movers.push(Mover {
        kinematic: false,
        falls: false,
        x0,
        v0: sideways(&mut rng, axis, -sign * speed),
    });
    // 2 and 3: a kinematic and a dynamic body that leave through a face at 1 to 20 m/s,
    // from 1 mm to 5 m inside it, and in the first half of the run at the latest.
    for kinematic in [true, false] {
        let speed = rng.range(1.0, 20.0);
        let depth = rng.log_range(0.001, (speed * seconds / 2.0).min(5.0));
        let (x0, axis, sign) = near_a_face(&mut rng, depth);
        movers.push(Mover {
            kinematic,
            falls: false,
            x0,
            v0: sideways(&mut rng, axis, sign * speed),
        });
    }
    // 4: falls out through the bottom from 1 mm to 2 m above it: after 0.64 s at most.
    let depth = rng.log_range(0.001, 2.0);
    movers.push(Mover {
        kinematic: false,
        falls: true,
        x0: [
            r32(rng.range(-3000.0, 3000.0)),
            r32(-(WORLD_BOUND - depth)),
            r32(rng.range(-3000.0, 3000.0)),
        ],
        v0: sideways(&mut rng, 1, 0.0),
    });
    // 5: thrown up from 1 cm to 0.5 m under the top, to 0.5 to 1.5 m above it, and falls
    // back in: it is outside for a while and inside again, with no command. It is back
    // at the height it started from after 2 sqrt(2 (depth + rise) / g) <= 1.42 s.
    let (depth, rise) = (rng.log_range(0.01, 0.5), rng.range(0.5, 1.5));
    movers.push(Mover {
        kinematic: false,
        falls: true,
        x0: [
            r32(rng.range(-3000.0, 3000.0)),
            r32(WORLD_BOUND - depth),
            r32(rng.range(-3000.0, 3000.0)),
        ],
        v0: sideways(&mut rng, 1, (2.0 * g * (depth + rise)).sqrt()),
    });
    // 6: far inside, falling. Never outside.
    let along = rng.range(-10.0, 10.0);
    movers.push(Mover {
        kinematic: false,
        falls: true,
        x0: [
            r32(rng.range(-1000.0, 1000.0)),
            r32(rng.range(-1000.0, 1000.0)),
            r32(rng.range(-1000.0, 1000.0)),
        ],
        v0: sideways(&mut rng, 0, along),
    });
    // 7 to 11: towards a face at 1 to 50 m/s from a distance that about half of them
    // cover before the run ends.
    for k in 0..5 {
        let speed = rng.range(1.0, 50.0);
        let depth = rng.log_range(0.001, 2.0 * speed * seconds);
        let (x0, axis, sign) = near_a_face(&mut rng, depth);
        movers.push(Mover {
            kinematic: k % 2 == 1,
            falls: false,
            x0,
            v0: sideways(&mut rng, axis, sign * speed),
        });
    }
    LeaveCase {
        rate_hz,
        g,
        h,
        substeps,
        ticks,
        movers,
    }
}

/// For each mover and axis, the formula of `MATH.md` 3.1 after every tick and AT-03-01's
/// bound on how far an honest engine is from it: `fall_table` of the locked helpers,
/// with `g = 0` on every axis but the y axis of a body that falls.
fn tables(c: &LeaveCase) -> Vec<[Vec<FallRow>; 3]> {
    c.movers
        .iter()
        .map(|m| {
            std::array::from_fn(|i| {
                rigid::fall_table(&FallCase {
                    g: if i == 1 && m.falls { c.g } else { 0.0 },
                    v0: m.v0[i],
                    y0: m.x0[i],
                    h: c.h,
                    substeps: c.substeps,
                    ticks: c.ticks,
                })
            })
        })
        .collect()
}

/// Outside by the formula, whatever the rounding did.
fn surely_outside(rows: &[Vec<FallRow>; 3], tick: usize) -> bool {
    rows.iter()
        .any(|axis| axis[tick].y.abs() - axis[tick].bound > WORLD_BOUND)
}

/// Inside by the formula, whatever the rounding did.
fn surely_inside(rows: &[Vec<FallRow>; 3], tick: usize) -> bool {
    rows.iter()
        .all(|axis| axis[tick].y.abs() + axis[tick].bound <= WORLD_BOUND)
}

/// The case holds what the test is for, by the formula alone.
fn check_the_case(c: &LeaveCase, at: &str) {
    let rows = tables(c);
    let last = c.ticks as usize - 1;
    let on_face = &c.movers[AT_REST_ON_A_FACE];
    assert!(
        on_face.x0.iter().any(|x| x.abs() == WORLD_BOUND)
            && !is_outside(on_face.x0)
            && on_face.v0 == [0.0; 3],
        "{at}: mover {AT_REST_ON_A_FACE} is not at rest on a face of the bound"
    );
    for k in LEAVERS {
        assert!(
            surely_outside(&rows[k], last),
            "{at}: mover {k} does not leave the bound"
        );
    }
    for k in [INWARD_FROM_A_FACE, FAR_INSIDE] {
        assert!(
            (0..=last).all(|tick| !surely_outside(&rows[k], tick)) && surely_inside(&rows[k], last),
            "{at}: mover {k} does not stay inside the bound"
        );
    }
    let k = THROWN_OUT_AND_BACK;
    let out = (0..=last).find(|&tick| surely_outside(&rows[k], tick));
    assert!(
        out.is_some_and(|out| (out..=last).any(|tick| surely_inside(&rows[k], tick))),
        "{at}: mover {k} is not outside for a while and then inside again"
    );
}

/// What a world shows after every tick: where each mover is, and the count it reports.
#[derive(Clone, Debug, Default)]
struct Seen {
    positions: Vec<Vec<V3>>,
    counts: Vec<u32>,
}

/// The pass rule of the test of the step. The engine's run and every model's go through
/// this one function.
///
/// 1. Every mover is where the formula puts it, on every axis, within AT-03-01's bound:
///    nothing stopped it, held it at the bound or moved it back.
/// 2. The count is at least the number of movers that are outside by the formula
///    whatever the rounding did, and at most the number that can be.
/// 3. The count is the number of movers whose stored position has a coordinate beyond
///    4,000 m. No tolerance: it is a count of stored numbers.
fn leave_rule(c: &LeaveCase, seen: &Seen) -> Result<(), String> {
    let rows = tables(c);
    if seen.positions.len() != c.ticks as usize || seen.counts.len() != c.ticks as usize {
        return Err(format!("{} ticks seen of {}", seen.counts.len(), c.ticks));
    }
    for tick in 0..c.ticks as usize {
        let (mut surely, mut maybe, mut stored) = (0u32, 0u32, 0u32);
        for k in 0..c.movers.len() {
            let x = seen.positions[tick][k];
            for (i, axis) in rows[k].iter().enumerate() {
                let row = &axis[tick];
                if !within((x[i] - row.y).abs(), row.bound) {
                    return Err(format!(
                        "tick {}: mover {k} ({:?}) is at {x:?}; on axis {i} the formula gives \
                         {}, off by {:e} m, bound {:e} m",
                        tick + 1,
                        c.movers[k],
                        row.y,
                        (x[i] - row.y).abs(),
                        row.bound
                    ));
                }
            }
            surely += u32::from(surely_outside(&rows[k], tick));
            maybe += u32::from(!surely_inside(&rows[k], tick));
            stored += u32::from(is_outside(x));
        }
        let got = seen.counts[tick];
        if got < surely || got > maybe {
            return Err(format!(
                "tick {}: {got} bodies reported outside the bound; by the formula {surely} are \
                 outside for certain and {maybe} at the most",
                tick + 1
            ));
        }
        if got != stored {
            return Err(format!(
                "tick {}: {got} bodies reported outside the bound; {stored} stored positions \
                 have a coordinate beyond {WORLD_BOUND} m",
                tick + 1
            ));
        }
    }
    Ok(())
}

/// Models of a step with a world bound, for the N-oracles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LeaveModel {
    /// `MATH.md` 3.1 in `f32`; counts the positions with a coordinate beyond the bound.
    Reference,
    /// Holds every body at the bound.
    Clamped,
    /// Takes the velocity of a body that is outside.
    Stopped,
    /// Reports no body: the placeholder of the plan run.
    CountsNothing,
    /// Counts a body on the face of the cube as outside.
    CountsTheFace,
    /// Counts a body in the tick it leaves and not while it stays outside.
    CountsTheLeavingTick,
    /// Counts the dynamic bodies only.
    SkipsKinematic,
    /// Counts by the distance from the origin: a ball where the bound is a cube.
    CountsByDistance,
}

fn leave_model(c: &LeaveCase, model: LeaveModel) -> Seen {
    let (g, h) = (c.g as f32, c.h as f32);
    let edge = WORLD_BOUND as f32;
    let mut x: Vec<[f32; 3]> = c.movers.iter().map(|m| m.x0.map(|c| c as f32)).collect();
    let mut v: Vec<[f32; 3]> = c.movers.iter().map(|m| m.v0.map(|c| c as f32)).collect();
    let mut was_outside = vec![false; c.movers.len()];
    let mut seen = Seen::default();
    for _ in 0..c.ticks {
        let mut count = 0;
        for (k, m) in c.movers.iter().enumerate() {
            for _ in 0..c.substeps {
                if m.falls {
                    v[k][1] += h * -g;
                }
                for i in 0..3 {
                    x[k][i] += h * v[k][i];
                    if model == LeaveModel::Clamped {
                        x[k][i] = x[k][i].clamp(-edge, edge);
                    }
                }
            }
            let now = x[k].map(f64::from);
            let outside = is_outside(now);
            if model == LeaveModel::Stopped && outside {
                v[k] = [0.0; 3];
            }
            count += u32::from(match model {
                LeaveModel::CountsNothing => false,
                LeaveModel::CountsTheFace => now.iter().any(|c| c.abs() >= WORLD_BOUND),
                LeaveModel::CountsTheLeavingTick => outside && !was_outside[k],
                LeaveModel::SkipsKinematic => outside && !m.kinematic,
                LeaveModel::CountsByDistance => norm(now) > WORLD_BOUND,
                _ => outside,
            });
            was_outside[k] = outside;
        }
        seen.positions
            .push(x.iter().map(|p| p.map(f64::from)).collect());
        seen.counts.push(count);
    }
    seen
}

fn build_the_case(c: &LeaveCase) -> (World, Vec<BodyHandle>) {
    let room = c.movers.len() as u32;
    let mut world = base::new_world(&base::config(
        base::tick_nanos(c.rate_hz),
        Some(c.substeps),
        [0.0, -c.g, 0.0],
        base::capacities(room, room, 1),
    ));
    let bodies = c
        .movers
        .iter()
        .map(|m| {
            let body = world
                .create_body(&BodyDesc {
                    body_type: if m.kinematic {
                        BodyType::Kinematic
                    } else {
                        BodyType::Dynamic
                    },
                    position: base::vec3(m.x0),
                    linear_velocity: base::vec3(m.v0),
                    gravity_scale: if m.falls { 1.0 } else { 0.0 },
                    linear_damping: 0.0,
                    angular_damping: 0.0,
                    ..BodyDesc::default()
                })
                .expect("create_body refused a body inside the bound");
            world
                .create_shape(body, &base::default_shape())
                .expect("create_shape refused a valid shape");
            body
        })
        .collect();
    (world, bodies)
}

fn position_of(world: &World, body: BodyHandle) -> V3 {
    base::v3(world.body_state(body).expect("body_state").position)
}

/// The rule of the count on the positions a world reports for these bodies.
fn stored_outside(world: &World, bodies: &[BodyHandle]) -> u32 {
    bodies
        .iter()
        .filter(|b| is_outside(position_of(world, **b)))
        .count() as u32
}

/// One step, with the count checked against the positions of the bodies in use.
fn step_and_count(world: &mut World, bodies: &[BodyHandle], at: &str) -> u32 {
    let report = world.step().expect("World::step failed on a valid world");
    assert_eq!(
        report.out_of_range_bodies,
        stored_outside(world, bodies),
        "{at}: the bodies reported outside the bound, and the stored positions that are"
    );
    report.out_of_range_bodies
}

// AT-04-05, the step: a body that leaves the bound during a step goes on by the rules of
// `MATH.md` 3, and `StepReport::out_of_range_bodies` counts, after every tick, the bodies
// in use whose stored position has a coordinate beyond 4,000 m: kinematic and dynamic
// ones, falling and coasting ones, through every face; a body at rest on a face is not
// counted; a body that comes back in is no longer counted. Then, between ticks: a
// disabled body outside is still counted; a body the host moves back inside or destroys
// is not; after a restore the count is that of the restored state.
// Catches: "Hide bugs with damping, velocity clamps, snapping, teleports, forced sleep"
// (`CLAUDE.md`, never 2) as the way to enforce a bound; a count that stays 0 (the plan
// run's placeholder), counts the leaving tick only, leaves out kinematic bodies, takes a
// ball for the cube or counts the face; a count kept from tick to tick that a destroy, a
// move or a restore does not correct.
// Negative checks (N-oracle, in this test, for every case before the engine is called):
// the rule accepts `MATH.md` 3.1 in `f32` with the count as written and rejects each of
// the seven wrong models above.
#[test]
fn at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched() {
    use LeaveModel::*;
    let wrong = [
        Clamped,
        Stopped,
        CountsNothing,
        CountsTheFace,
        CountsTheLeavingTick,
        SkipsKinematic,
        CountsByDistance,
    ];
    for seed in seeds() {
        for case in 0..CASES {
            let c = draw_case(seed, case);
            let at = format!("seed {seed:#x}, case {case}, {} Hz", c.rate_hz);
            check_the_case(&c, &at);
            if let Err(why) = leave_rule(&c, &leave_model(&c, Reference)) {
                panic!("{at}: the rule rejects the reference model, so no engine can pass: {why}");
            }
            for model in wrong {
                assert!(
                    leave_rule(&c, &leave_model(&c, model)).is_err(),
                    "N-oracle, {at}: the rule accepts the wrong model {model:?}"
                );
            }
        }
    }
    println!(
        "AT-04-05 N-oracles: in {CASES} cases for each seed the rule accepts the reference \
         model and rejects {wrong:?}"
    );

    for seed in seeds() {
        for case in 0..CASES {
            let c = draw_case(seed, case);
            let at = format!("seed {seed:#x}, case {case}, {} Hz", c.rate_hz);
            let (mut world, bodies) = build_the_case(&c);
            assert_eq!(base::h_of(&world), c.h, "{at}: the substep");
            let mut seen = Seen::default();
            for _ in 0..c.ticks {
                let report = world.step().expect("World::step failed on a valid world");
                seen.positions
                    .push(bodies.iter().map(|b| position_of(&world, *b)).collect());
                seen.counts.push(report.out_of_range_bodies);
            }
            if let Err(why) = leave_rule(&c, &seen) {
                panic!("{at}: {why}");
            }
            for (k, (m, body)) in c.movers.iter().zip(&bodies).enumerate() {
                let state = world.body_state(*body).expect("body_state");
                assert!(!state.asleep, "{at}: mover {k} was put to sleep");
                // A body that does not fall keeps the velocity it was given, bit for bit.
                assert!(
                    m.falls || same_bits(state.linear_velocity, m.v0),
                    "{at}: mover {k} was given the velocity {:?} and has {:?}",
                    m.v0,
                    state.linear_velocity
                );
            }

            // Between ticks. The three leavers are outside now.
            let mut saved = RollbackSnapshot::new();
            world.save_rollback(&mut saved).expect("save_rollback");
            let saved_image = base::image_of(&world);
            let plain = world.step().expect("World::step failed on a valid world");
            let plain_image = base::image_of(&world);
            world.restore_rollback(&saved).expect("restore_rollback");
            assert!(base::image_of(&world) == saved_image, "{at}: the restore");

            let [disabled, returned, destroyed] = LEAVERS.map(|k| bodies[k]);
            world.set_enabled(disabled, false).expect("set_enabled");
            step_and_count(&mut world, &bodies, &format!("{at}, one body disabled"));
            assert!(
                is_outside(position_of(&world, disabled)),
                "{at}: the disabled body is no longer outside the bound"
            );
            let mut state = world.body_state(returned).expect("body_state");
            state.position = base::vec3([0.0, 0.0, 0.0]);
            state.linear_velocity = base::vec3([0.0, 0.0, 0.0]);
            world
                .set_body_state(returned, &state, WakeMode::Wake)
                .expect("set_body_state refused to move a body back inside the bound");
            let with_it = stored_outside(&world, &bodies);
            let after = step_and_count(&mut world, &bodies, &format!("{at}, one body moved back"));
            assert!(
                !is_outside(position_of(&world, returned)) && with_it >= 1 && after >= 1,
                "{at}: after the move back {with_it} bodies are outside, after the step {after}"
            );
            world.destroy_body(destroyed).expect("destroy_body");
            let live: Vec<BodyHandle> =
                bodies.iter().copied().filter(|b| *b != destroyed).collect();
            step_and_count(&mut world, &live, &format!("{at}, one body destroyed"));

            // The count belongs to the state: after a restore it is the count of that
            // state, whatever was counted since.
            world.restore_rollback(&saved).expect("restore_rollback");
            let again = world.step().expect("World::step failed on a valid world");
            assert_eq!(again, plain, "{at}: the step after the restore");
            assert!(
                base::image_of(&world) == plain_image,
                "{at}: the state after the restore and one step"
            );
        }
    }
}

fn ball(kind: ModelKind, pos: V3, vel: V3, radius: f64) -> ModelBody {
    ModelBody {
        kind,
        pos,
        vel,
        radius,
    }
}

/// A hand-built scene in which three bodies leave the bound and go on, far:
/// - 0 and 1: two dynamic balls 0.1 m apart that close at 0.1 m/s: inside the contact
///   margin of 0.04 m from 0.6 s on, at both rates;
/// - 2: a dynamic ball at 1e30 m/s that overlaps the static ball 3 at the start. After
///   one tick it is 1.7e28 m away, and it is still a finite number after 120 ticks;
/// - 4: a dynamic ball at 1e6 m/s, 17 km away after one tick at 60 Hz;
/// - 5: a kinematic ball at 1e5 m/s: its motion box of the first tick covers 1.7 km of
///   the x axis, with the balls 0, 1 and 6 in it; it is outside the bound after 3 ticks;
/// - 6 and 7: a dynamic ball at rest that overlaps a static one, far from all of that.
///   Their pair must be in the list of every tick.
fn far_bodies() -> Vec<ModelBody> {
    use ModelKind::{Dynamic, Kinematic, Static};
    vec![
        ball(Dynamic, [-0.55, 0.0, 0.0], [0.05, 0.0, 0.0], 0.5),
        ball(Dynamic, [0.55, 0.0, 0.0], [-0.05, 0.0, 0.0], 0.5),
        ball(Dynamic, [0.0, 10.0, 0.0], [1.0e30, 0.0, 0.0], 0.5),
        ball(Static, [0.5, 10.0, 0.0], [0.0; 3], 0.5),
        ball(Dynamic, [0.0, -10.0, 0.0], [0.0, -1.0e6, 0.0], 0.5),
        ball(Kinematic, [-50.0, 0.0, 0.0], [1.0e5, 0.0, 0.0], 0.25),
        ball(Dynamic, [100.0, 0.0, 0.0], [0.0; 3], 0.5),
        ball(Static, [100.5, 0.0, 0.0], [0.0; 3], 0.5),
    ]
}

/// A broad-phase that is right until a body is outside the bound and then finds nothing:
/// what a tree does whose root box has stopped being a box.
struct Blinded(ModelWorld);

impl Subject for Blinded {
    fn commands(&mut self, tick: u64) {
        self.0.commands(tick);
    }

    fn observe(&self) -> Observation {
        self.0.observe()
    }

    fn step(&mut self) -> (Vec<(u32, u32)>, u32) {
        let blind = self.0.bodies.iter().any(|b| is_outside(b.pos));
        let (pairs, count) = self.0.step();
        if blind {
            (Vec::new(), 0)
        } else {
            (pairs, count)
        }
    }
}

// AT-04-05, the broad-phase: with bodies far outside the bound (at the end of the run
// 100 km, 1,000 km and 1e30 m or more) the pair list of every tick is still the
// brute-force finder's, under all the
// rules of AT-04-01 (`support/p04_bp.rs`), and every enlarged box is still a box.
// Catches: a tree whose boxes overflow or turn into NaN when one body is far away and
// that then misses the pairs of the bodies that stayed; a body that is taken out of the
// broad-phase when it leaves, without a word; a refit that gives up on a box 1e28 m away.
// Negative check (N-oracle, before the engine is called): the rules accept the reference
// broad-phase on this scene at 60 and 120 Hz, and reject one that finds nothing once a
// body is outside the bound.
#[test]
fn at_04_05_pairs_with_bodies_far_outside_the_bound() {
    for rate in base::DEFAULT_RATES_HZ {
        let tick = f64::from(base::tick_nanos(rate) as u32) * 1.0e-9;
        let mut model = ModelWorld::new(ModelBroadPhase::Reference, tick, far_bodies());
        let stats = match bp::drive(&mut model, FAR_TICKS, &mut |_, _| {}) {
            Ok(stats) => stats,
            Err(why) => panic!(
                "the rules reject the reference model at {rate} Hz, so no engine can pass: {why}"
            ),
        };
        assert!(
            stats.must >= FAR_TICKS && stats.motion_only > 0 && stats.margin_only > 0,
            "the scene at {rate} Hz does not hold a pair in every tick, a pair that only a \
             motion box gives and a pair inside the contact margin: {stats:?}"
        );
        for k in [2, 4, 5] {
            assert!(
                max_abs(model.bodies[k].pos) > 10.0 * WORLD_BOUND,
                "body {k} of the scene is not far outside the bound at the end"
            );
        }
        let mut blinded = Blinded(ModelWorld::new(
            ModelBroadPhase::Reference,
            tick,
            far_bodies(),
        ));
        match bp::drive(&mut blinded, FAR_TICKS, &mut |_, _| {}) {
            Err(why) => assert!(
                why.contains("is missing"),
                "N-oracle, {rate} Hz: the blinded broad-phase is rejected for another fault: {why}"
            ),
            Ok(_) => panic!("N-oracle, {rate} Hz: the rules accept the blinded broad-phase"),
        }
    }
    println!(
        "AT-04-05 N-oracles: the rules accept the reference broad-phase with bodies far \
         outside the bound at 60 and 120 Hz and reject one that then finds nothing"
    );

    for rate in base::DEFAULT_RATES_HZ {
        let made = Scene::of_model(&far_bodies(), rate);
        let (world, book) = made.build(made.pair_capacity());
        let mut subject = EngineSubject {
            scene: &made,
            world,
            book,
        };
        if let Err(why) = bp::drive(&mut subject, FAR_TICKS, &mut |_, _| {}) {
            panic!("the scene with bodies far outside the bound at {rate} Hz: {why}");
        }
        // The three are counted, and the five that stayed are not.
        let report = subject.world.step().expect("World::step failed");
        assert_eq!(
            report.out_of_range_bodies, 3,
            "{rate} Hz: bodies reported outside the bound after {FAR_TICKS} ticks"
        );
    }
}
