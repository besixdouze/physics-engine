//! AT-04-05 (`docs/research/BRIEF_CHANGES.md` BC-51, for `docs/spec/ACCEPTANCE.md`): the
//! world bound. The rules are the user's decision of 2026-12-14 (`docs/DECISIONS.md` D-042,
//! point 2).
//!
//! The bound is the working range of `docs/spec/ARCHITECTURE.md` 4.2, 4 km from the origin,
//! and it is enforced from the phase that adds the broad-phase (D-034). Where, and how:
//!
//! - A position is inside if every coordinate of the body's stored position, its centre of
//!   mass, is within 4,000 m of zero, 4,000 m itself included. That is a cube, not a ball:
//!   the gap between two `f32` values, which is the reason for the bound, depends on each
//!   coordinate alone. The API speaks of the body's origin (`ARCHITECTURE.md` 6). In most
//!   tests here the two are one point: every shape is `default_shape()`, whose centre is
//!   the origin. `check_the_bound_is_on_the_centre_of_mass` holds the bodies where they
//!   are not.
//! - `create_body` and `set_body_state` refuse a position outside with `InvalidArgument`
//!   and change nothing, as they refuse a number that is not finite.
//! - A body that leaves during a step is not stopped, clamped, moved back, put to sleep or
//!   disabled (`CLAUDE.md`, never 2). The step succeeds, and `StepReport` counts the
//!   bodies in use whose position is outside, in every tick, for as long as they are.
//!   The host decides what to do with them.
//! - "Any image the engine writes, its loader must accept. The loader accepts bodies outside
//!   the bound and counts them like step does; it refuses only non-finite values and the
//!   other BadImage cases" (D-042, point 2). So the loader has no bound. The count can be
//!   read at any time with `World::out_of_range_bodies`, which is how these tests see that
//!   a loaded world counts before its first step.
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
use p04::scene::{self, EngineSubject, Scene};
use p04::stored;
use phys_world::{
    AssetTable, BodyDesc, BodyHandle, BodyType, Capacities, PhysError, RollbackSnapshot, ShapeDesc,
    WakeMode, World, image_schema,
};

/// The working range: "within 4 km of the origin" (`ARCHITECTURE.md` 4.2; D-016, D-034).
const WORLD_BOUND: f64 = 4000.0;
/// Cases for each seed (`ACCEPTANCE.md` section 1: "at least 100 cases per seed"), in the
/// tests of the commands, of the step and of the loader. The scene with bodies far outside
/// is one scene, built by hand, at two rates.
const CASES: usize = 100;
/// Ticks of the run with bodies far outside the bound.
const FAR_TICKS: u64 = 120;
/// Ticks that a loaded world runs beside the world it was written from.
const SIDE_BY_SIDE: u64 = 10;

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

/// "A body's stored position, its centre of mass" (`ARCHITECTURE.md` 4.2): a body whose one
/// shape is 1 to 10 m from its origin, put where the origin and the centre of mass are on
/// different sides of a face of the cube, by a command and by an image. The centre decides.
/// Dynamic bodies only, enabled and disabled: the stored position of a static or a
/// kinematic body is its origin, because the engine gives it no mass properties.
/// Catches a bound, or a count, on the body's origin.
fn check_the_bound_is_on_the_centre_of_mass(seed: u64, case: usize) {
    let mut rng = Rng::new(seed, 0x4405 + case as u64);
    let enabled = case.is_multiple_of(2);
    let caps = base::capacities(1, 1, 1);
    let mut world = base::new_world(&base::config(base::tick_nanos(60), None, [0.0; 3], caps));
    let mut desc = body_at(BodyType::Dynamic, [0.0; 3]);
    desc.rotation = base::quat(rng.quat());
    desc.enabled = enabled;
    let body = world.create_body(&desc).expect("create_body");
    world
        .create_shape(
            body,
            &ShapeDesc {
                local_position: base::vec3(scale(rng.unit_vec(), rng.range(1.0, 10.0))),
                ..base::default_shape()
            },
        )
        .expect("create_shape refused a valid shape");
    let centre = |world: &World| stored::read(&base::image_of(world)).bodies[0].pos;
    // With the origin at zero the stored position is the way from the origin to the centre.
    let arm = centre(&world);
    let axis = (0..3)
        .max_by(|a, b| arm[*a].abs().total_cmp(&arm[*b].abs()))
        .expect("three axes");
    assert!(
        norm(arm) > 0.99 && arm[axis].abs() > 0.5,
        "the centre of mass is {arm:?} from the origin"
    );
    let mut origin = [
        r32(rng.range(-3000.0, 3000.0)),
        r32(rng.range(-3000.0, 3000.0)),
        r32(rng.range(-3000.0, 3000.0)),
    ];
    let half = 0.5 * arm[axis].abs();
    let at = format!(
        "seed {seed:#x}, case {case}, a dynamic body, enabled {enabled}, its centre of mass \
         {arm:?} from its origin"
    );

    // The centre outside and the origin inside: refused, and nothing changes.
    origin[axis] = r32(arm[axis].signum() * (WORLD_BOUND - half));
    assert!(
        is_outside(add(origin, arm)) && !is_outside(origin),
        "N-oracle, {at}: the origin and the centre are on the same side"
    );
    let image = base::image_of(&world);
    let modes = [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto];
    for mode in modes {
        let mut state = world.body_state(body).expect("body_state");
        state.position = base::vec3(origin);
        assert_eq!(
            world.set_body_state(body, &state, mode),
            Err(PhysError::InvalidArgument),
            "{at}: set_body_state with {mode:?} to the origin {origin:?}, which puts the centre \
             of mass outside the bound"
        );
    }
    assert!(
        base::image_of(&world) == image,
        "{at}: the refused command changed the world"
    );
    // The same place in an image: the loader takes it, and it is counted.
    let mut changed = image;
    let place = field_of(&changed, "position", 0).at;
    for (i, x) in add(origin, arm).into_iter().enumerate() {
        image::write_f32(&mut changed, place + 4 * i, x as f32);
    }
    let assets = AssetTable::new(1).expect("an asset table");
    let what = format!("{at}, its origin inside the bound");
    taken_and_counted(&changed, &[body], 1, &assets, &caps, &what);

    // The centre inside and the origin outside: taken, and nobody is counted.
    origin[axis] = r32(-arm[axis].signum() * (WORLD_BOUND + half));
    assert!(
        !is_outside(add(origin, arm)) && is_outside(origin),
        "N-oracle, {at}: the origin and the centre are on the same side"
    );
    for mode in modes {
        let mut state = world.body_state(body).expect("body_state");
        state.position = base::vec3(origin);
        world
            .set_body_state(body, &state, mode)
            .unwrap_or_else(|why| {
                panic!(
                    "{at}: set_body_state with {mode:?} to the origin {origin:?}, which puts the \
                     centre of mass inside the bound: {why:?}"
                )
            });
        assert!(!is_outside(centre(&world)), "{at}: the stored position");
        assert_eq!(
            world.out_of_range_bodies(),
            0,
            "{at}: bodies counted outside the bound with {mode:?}"
        );
    }
    let what = format!("{at}, its origin outside the bound");
    taken_and_counted(&base::image_of(&world), &[body], 0, &assets, &caps, &what);
}

// AT-04-05, the commands: `create_body` and `set_body_state` refuse a position with a
// coordinate beyond 4,000 m with `InvalidArgument` and change nothing; 4,000 m itself is
// inside. For the three body types, enabled and disabled, and the three wake modes. The
// position is the centre of mass, also where the origin is on the other side of the bound.
// Catches: no bound at all (the engine of Phase 3), a bound that is a ball (the corners
// of the cube are then refused), a bound that leaves out its own edge, a bound on one
// axis or on one sign, a bound that `set_body_state` does not have, a refusal that still
// stores the position or takes a slot, a bound or a count on the body's origin.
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
    for seed in seeds() {
        for case in 0..CASES {
            check_the_bound_is_on_the_centre_of_mass(seed, case);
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

/// Loads an image and holds the loader to what it says of every image it takes: writing
/// the new world gives the bytes that were read (`SNAPSHOT.md` 1: "The loader keeps the
/// bits it reads").
fn load_and_keep(bytes: &[u8], assets: &AssetTable, caps: &Capacities, at: &str) -> World {
    let loaded = World::read_image(bytes, assets, caps)
        .unwrap_or_else(|why| panic!("{at}: the loader refused the image with {why:?}"));
    assert!(
        base::image_of(&loaded) == bytes,
        "{at}: the loader did not keep the bytes"
    );
    loaded
}

/// Six bodies inside the bound, at rest, in a world with no gravity: the three types, each
/// without a shape and with one. Nothing moves, so a position that is different after a
/// step was changed by something that should not have touched it.
fn bodies_at_rest(rng: &mut Rng, disabled: bool, caps: Capacities) -> (World, Vec<BodyHandle>) {
    let mut world = base::new_world(&base::config(base::tick_nanos(60), None, [0.0; 3], caps));
    let mut bodies = Vec::new();
    for with_shape in [false, true] {
        for kind in KINDS {
            let body = world
                .create_body(&body_at(kind, inside(rng)))
                .expect("create_body refused a body inside the bound");
            if with_shape {
                world
                    .create_shape(body, &base::default_shape())
                    .expect("create_shape refused a valid shape");
            }
            if disabled {
                world.set_enabled(body, false).expect("set_enabled");
            }
            bodies.push(body);
        }
    }
    (world, bodies)
}

/// The bytes of every position field of the bodies of an image.
fn position_bytes(bytes: &[u8], bodies: &[BodyHandle]) -> Vec<u8> {
    bodies
        .iter()
        .flat_map(|b| {
            let at = field_of(bytes, "position", b.index() as usize).at;
            bytes[at..at + 12].to_vec()
        })
        .collect()
}

/// An image with `outside` bodies beyond the bound: it is taken, counted before and after
/// a step, not touched, and what the stepped world writes is taken as well.
fn taken_and_counted(
    bytes: &[u8],
    bodies: &[BodyHandle],
    outside: u32,
    assets: &AssetTable,
    caps: &Capacities,
    at: &str,
) {
    let mut loaded = load_and_keep(bytes, assets, caps, at);
    assert_eq!(
        loaded.out_of_range_bodies(),
        outside,
        "{at}: bodies counted outside the bound right after the load"
    );
    let report = loaded
        .step()
        .unwrap_or_else(|why| panic!("{at}: the step after the load failed with {why:?}"));
    assert_eq!(
        (report.out_of_range_bodies, loaded.out_of_range_bodies()),
        (outside, outside),
        "{at}: bodies counted outside the bound by the step after the load, and after it"
    );
    let stepped = base::image_of(&loaded);
    assert!(
        position_bytes(&stepped, bodies) == position_bytes(bytes, bodies),
        "{at}: the step moved a body that is at rest"
    );
    let again = load_and_keep(
        &stepped,
        assets,
        caps,
        &format!("{at}, written after a step"),
    );
    assert_eq!(
        again.out_of_range_bodies(),
        outside,
        "{at}: bodies counted after the second load"
    );
}

// AT-04-05, the loader, with images the test has changed: a finite position outside the
// bound, from the first `f32` beyond 4,000 m to the largest `f32`, is taken, its bytes are
// kept, and it is counted as `step` counts it: before the first step, by that step, and
// after it. One to six bodies at once; the three body types, enabled and disabled, with a
// shape and without one. A position that is not finite is `BadImage` at the field.
// Catches: a loader that refuses such a body (PLAN.md's first version), moves it to the
// bound or drops it; a count that starts at 0 after a load, that says only whether there is
// such a body, or that leaves out static, disabled or shapeless ones; a step after the load
// that overflows the box of a shape at 3.4e38 m, and an engine that then writes an image
// its own loader refuses; a loader with no check of the position at all.
// Negative checks (N-oracle): the unchanged image, and the same field set to exactly 4,000
// m, must count nobody: a count that is always 1, or a bound without its own edge, fails.
// The refusals are asked in the same loop and at the same fields as the acceptances.
#[test]
fn at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it() {
    for seed in seeds() {
        for case in 0..CASES {
            let mut rng = Rng::new(seed, 0x1405 + case as u64);
            let caps = base::capacities(8, 8, 1);
            let assets = AssetTable::new(1).expect("an asset table");
            let disabled = case % 2 == 1;
            let (world, bodies) = bodies_at_rest(&mut rng, disabled, caps);
            let original = base::image_of(&world);
            let at = format!("seed {seed:#x}, case {case}, disabled {disabled}");
            taken_and_counted(
                &original,
                &bodies,
                0,
                &assets,
                &caps,
                &format!("N-oracle, {at}, the unchanged image"),
            );
            for (k, body) in bodies.iter().enumerate() {
                let field = field_of(&original, "position", body.index() as usize);
                let who = format!(
                    "{at}: the {:?} body with {}",
                    KINDS[k % 3],
                    if k < 3 { "no shape" } else { "one shape" }
                );
                for axis in 0..3 {
                    let place = field.at + 4 * axis;
                    for sign in [-1.0f32, 1.0] {
                        let mut changed = original.clone();
                        let value = sign * WORLD_BOUND as f32;
                        image::write_f32(&mut changed, place, value);
                        let what = format!("N-oracle, {who}, position[{axis}] = {value}");
                        taken_and_counted(&changed, &bodies, 0, &assets, &caps, &what);
                        for value in coordinates_outside(&mut rng) {
                            let mut changed = original.clone();
                            image::write_f32(&mut changed, place, sign * value);
                            let what = format!("{who}, position[{axis}] = {:e}", sign * value);
                            taken_and_counted(&changed, &bodies, 1, &assets, &caps, &what);
                        }
                    }
                    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                        let mut changed = original.clone();
                        image::write_f32(&mut changed, place, bad);
                        match World::read_image(&changed, &assets, &caps) {
                            Err(PhysError::BadImage { offset }) => assert!(
                                (field.at..field.at + 12).contains(&(offset as usize)),
                                "{who}, position[{axis}] = {bad}: refused at byte {offset}; the \
                                 field is at bytes {} to {}",
                                field.at,
                                field.at + 11
                            ),
                            other => panic!(
                                "{who}, position[{axis}] = {bad}: expected BadImage at the \
                                 field, got {:?}",
                                other.map(|_| "a world")
                            ),
                        }
                    }
                }
            }
            // One more body outside each time, until all six are.
            let mut changed = original.clone();
            for (k, body) in bodies.iter().enumerate() {
                let field = field_of(&original, "position", body.index() as usize);
                let value = rng.sign() as f32 * coordinates_outside(&mut rng)[k % 3];
                let axis = rng.int(0, 2) as usize;
                image::write_f32(&mut changed, field.at + 4 * axis, value);
                let outside = k as u32 + 1;
                let what = format!("{at}, {outside} bodies outside");
                taken_and_counted(&changed, &bodies, outside, &assets, &caps, &what);
            }
            // The commands keep their bound in a loaded world: a body that is outside can
            // be moved back inside, and not to a place outside, its own included.
            let mut loaded = load_and_keep(&changed, &assets, &caps, &at);
            for (k, body) in bodies.iter().enumerate() {
                let mut state = loaded.body_state(*body).expect("body_state");
                assert_eq!(
                    loaded.set_body_state(*body, &state, WakeMode::Keep),
                    Err(PhysError::InvalidArgument),
                    "{at}: set_body_state to the place outside the bound where body {k} is"
                );
                state.position = base::vec3(inside(&mut rng));
                loaded
                    .set_body_state(*body, &state, WakeMode::Keep)
                    .expect("set_body_state refused to move a body back inside the bound");
                assert_eq!(
                    loaded.out_of_range_bodies() as usize,
                    bodies.len() - 1 - k,
                    "{at}: bodies counted after body {k} was moved back inside"
                );
            }
        }
    }
}

/// A world and the world that was loaded from its image take the same step: the same
/// report and, after it, the same image.
fn same_step(world: &mut World, twin: &mut World, at: &str) -> u32 {
    let report = world.step().expect("World::step failed on a valid world");
    assert_eq!(
        twin.step(),
        Ok(report),
        "{at}: the step of the loaded world and the step of the world it was written from"
    );
    assert!(
        base::image_of(twin) == base::image_of(world),
        "{at}: the loaded world is not in the state of the world it was written from"
    );
    report.out_of_range_bodies
}

// AT-04-05, the loader, with images the engine wrote itself: "any image the engine writes,
// its loader must accept". Bodies leave the bound by flying out during steps; whenever the
// count changes, and at the end, the image of the world is loaded, must give the same bytes
// and the same count, and must then step as the world it was written from. And the scene
// with bodies at 100 km, 1,000 km and 1e28 m, with its pairs.
// Catches: a late joiner, a replay file or a desync dump that cannot be loaded because one
// body has flown off; a loader that puts that body back, or gives its shapes other boxes.
// Negative check (N-oracle): the count the image is held to comes from the stored
// positions, and every run must end with at least the three leavers of its case outside.
#[test]
fn at_04_05_the_loader_takes_every_image_the_engine_writes() {
    let assets = AssetTable::new(1).expect("an asset table");
    for seed in seeds() {
        for case in 0..CASES {
            let c = draw_case(seed, case);
            let (mut world, bodies) = build_the_case(&c);
            let caps = world.config().capacities;
            let mut twin: Option<World> = None;
            let (mut last, mut loads) = (0, 0);
            for tick in 1..=c.ticks {
                let at = format!("seed {seed:#x}, case {case}, {} Hz, tick {tick}", c.rate_hz);
                match twin.take() {
                    Some(mut loaded) => {
                        same_step(&mut world, &mut loaded, &at);
                    }
                    None => base::plain_step(&mut world),
                }
                let outside = stored_outside(&world, &bodies);
                if outside == last && tick + 1 != c.ticks {
                    continue;
                }
                last = outside;
                loads += 1;
                let loaded = load_and_keep(&base::image_of(&world), &assets, &caps, &at);
                assert_eq!(
                    (loaded.out_of_range_bodies(), world.out_of_range_bodies()),
                    (outside, outside),
                    "{at}: bodies counted outside the bound by the loaded world and by the world"
                );
                twin = Some(loaded);
            }
            assert!(
                last as usize >= LEAVERS.len() && loads >= 2,
                "N-oracle, seed {seed:#x}, case {case}: {loads} images, the last with {last} \
                 bodies outside the bound"
            );
        }
    }

    for rate in base::DEFAULT_RATES_HZ {
        let made = Scene::of_model(&far_bodies(), rate);
        let (mut world, _) = made.build(made.pair_capacity());
        for _ in 0..FAR_TICKS {
            base::plain_step(&mut world);
        }
        let at = format!("the scene with bodies far outside the bound at {rate} Hz");
        let caps = world.config().capacities;
        let mut loaded = load_and_keep(&base::image_of(&world), &made.asset_table(), &caps, &at);
        for _ in 0..SIDE_BY_SIDE {
            assert_eq!(
                loaded.out_of_range_bodies(),
                3,
                "{at}: bodies counted outside"
            );
            assert_eq!(
                same_step(&mut world, &mut loaded, &at),
                3,
                "{at}: the report"
            );
            let (got, want) = (scene::pair_list(&loaded), scene::pair_list(&world));
            assert!(
                got == want && !want.is_empty(),
                "{at}: the pairs of the loaded world are {got:?}, those of the world it was \
                 written from are {want:?}"
            );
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

/// The rule of the count on the positions a world reports for these bodies. It reports the
/// origin; every body this is used for has its centre of mass there (`default_shape()`).
fn stored_outside(world: &World, bodies: &[BodyHandle]) -> u32 {
    bodies
        .iter()
        .filter(|b| is_outside(position_of(world, **b)))
        .count() as u32
}

/// One step, with the count checked against the positions of the bodies in use: before the
/// step by `World::out_of_range_bodies`, after it by that call and by the report.
fn step_and_count(world: &mut World, bodies: &[BodyHandle], at: &str) -> u32 {
    assert_eq!(
        world.out_of_range_bodies(),
        stored_outside(world, bodies),
        "{at}: the bodies counted outside the bound before the step, and the stored positions \
         that are"
    );
    let report = world.step().expect("World::step failed on a valid world");
    assert_eq!(
        (report.out_of_range_bodies, world.out_of_range_bodies()),
        (stored_outside(world, bodies), stored_outside(world, bodies)),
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
            assert_eq!(
                world.out_of_range_bodies(),
                stored_outside(&world, &bodies),
                "{at}: the bodies counted right after the restore"
            );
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
