//! AT-04-04: body, shape and pair capacity (gate item G4.5).
//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 4; `docs/spec/ARCHITECTURE.md` 8;
//! `docs/BRIEF.md` 8.1: "never skip bodies, pairs, contacts or constraints without
//! reporting it".
//!
//! Tolerance: none. "Reason: refused means unchanged, bit for bit."
//!
//! The part of AT-04-04 about requests above 2^24 says "allocates nothing". That needs a
//! counting allocator, which counts for a whole process, so it is in `p04_reserve.rs`.
//!
//! `docs/spec/ACCEPTANCE.md` section 7: "the tests read the capacity through the API and
//! fill to exactly one past it".

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p04.rs"]
mod p04;

use p03::rng::{Rng, seeds};
use p03::scenes as base;
use p04::bp::{self, Need};
use p04::scene::{self, BodySpec, Scene};
use p04::stored;
use phys_world::{
    BodyDesc, BodyHandle, CapacityKind, PhysError, ShapeDesc, ShapeHandle, ShapeKind, Vec3, World,
};

/// AT-04-04: "body capacity 16 to 4,096, shape capacity 16 to 8,192 and pair capacity 16
/// to 65,536; 3 seeds".
const BODIES: (i64, i64) = (16, 4096);
const SHAPES: (i64, i64) = (16, 8192);
const PAIRS: (i64, i64) = (16, 65536);
/// Cases for each seed and each of the three capacities (`ACCEPTANCE.md` section 1: "at
/// least 100 cases per seed"), and for pairs as many again in which the last body adds many
/// pairs at once. The first two take the two ends of the range.
const CASES: usize = 100;
/// Ticks both worlds are stepped on after the step that was refused and then allowed.
const TICKS_AFTER: u64 = 5;

/// The capacity of case `case`: the low end of the range in case 0, the high end in
/// case 1, and a number between in the others, uniform in the logarithm.
fn room_of(rng: &mut Rng, case: usize, range: (i64, i64)) -> u32 {
    let drawn = rng.log_int(range.0, range.1);
    match case {
        0 => range.0 as u32,
        1 => range.1 as u32,
        _ => drawn as u32,
    }
}

fn world_with(bodies: u32, shapes: u32, pairs: u32) -> World {
    let mut caps = base::capacities(bodies, shapes, 1);
    caps.pairs = pairs;
    base::new_world(&base::config(base::tick_nanos(60), None, [0.0; 3], caps))
}

fn body_at(rng: &mut Rng) -> BodyDesc {
    BodyDesc {
        position: Vec3::new(
            rng.range(-100.0, 100.0) as f32,
            rng.range(-100.0, 100.0) as f32,
            rng.range(-100.0, 100.0) as f32,
        ),
        ..BodyDesc::default()
    }
}

fn small_shape(rng: &mut Rng) -> ShapeDesc {
    ShapeDesc {
        kind: ShapeKind::Sphere {
            radius: rng.range(0.05, 0.5) as f32,
        },
        local_position: Vec3::new(rng.range(-1.0, 1.0) as f32, 0.0, 0.0),
        ..base::default_shape()
    }
}

// AT-04-04, bodies: "creating one body past the capacity returns `CapacityExceeded` and
// changes nothing."
// Catches: a hidden buffer larger than the capacity the API reports, a body that is made
// and not counted, a refusal that still takes a slot or bumps a generation, a `needed`
// that is not the count asked for, a `reserve` that changes the state.
// Negative check (N-oracle): the same create after `reserve` must succeed and must change
// the image, or "the image is unchanged" would hold for any call.
#[test]
fn at_04_04_body_capacity() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0404);
        for case in 0..CASES {
            let room = room_of(&mut rng, case, BODIES);
            let at = format!("seed {seed:#x}, case {case}, room for {room} bodies");
            let mut world = world_with(room, 16, 16);
            assert_eq!(world.capacity(CapacityKind::Bodies), room, "{at}: capacity");
            let mut held: Vec<BodyHandle> = Vec::new();
            for k in 0..room {
                assert_eq!(world.in_use(CapacityKind::Bodies), k, "{at}: bodies in use");
                let made = world.create_body(&body_at(&mut rng));
                held.push(made.unwrap_or_else(|why| {
                    panic!("{at}: body {k} of {room} was refused with {why:?}")
                }));
                // Some leave again, so that the world is filled through its free list too.
                if k % 7 == 3 {
                    let gone = held.swap_remove(rng.int(0, held.len() as i64 - 1) as usize);
                    world.destroy_body(gone).expect("destroy_body");
                    held.push(world.create_body(&body_at(&mut rng)).expect("create_body"));
                }
            }
            assert_eq!(
                world.in_use(CapacityKind::Bodies),
                room,
                "{at}: bodies in use"
            );
            let (image, hash) = (base::image_of(&world), base::hash_of(&world));
            let one_more = body_at(&mut rng);
            assert_eq!(
                world.create_body(&one_more),
                Err(PhysError::CapacityExceeded {
                    kind: CapacityKind::Bodies,
                    needed: room + 1
                }),
                "{at}: one body past the capacity"
            );
            assert!(
                base::image_of(&world) == image && base::hash_of(&world) == hash,
                "{at}: the refused body changed the world"
            );
            assert_eq!(
                world.in_use(CapacityKind::Bodies),
                room,
                "{at}: bodies in use"
            );

            // A reserve at or below the capacity is Ok and changes nothing.
            world.reserve(CapacityKind::Bodies, room).expect("reserve");
            world.reserve(CapacityKind::Bodies, 0).expect("reserve");
            assert_eq!(world.capacity(CapacityKind::Bodies), room, "{at}: capacity");
            world
                .reserve(CapacityKind::Bodies, room + 1)
                .expect("reserve refused one more body");
            assert!(
                world.capacity(CapacityKind::Bodies) > room,
                "{at}: the capacity after reserve"
            );
            assert!(
                base::image_of(&world) == image && base::hash_of(&world) == hash,
                "{at}: reserve changed the state: capacities are not state (DETERMINISM.md rule 17)"
            );
            for (k, body) in held.iter().enumerate() {
                assert!(
                    world.body_state(*body).is_ok(),
                    "{at}: the handle of body {k} is not valid after reserve"
                );
            }
            let last = world
                .create_body(&one_more)
                .expect("create_body refused the body there is room for after reserve");
            assert!(
                base::image_of(&world) != image,
                "N-oracle, {at}: a body that is made leaves the image as it was"
            );
            // The new body took the next unused slot: nothing was kept from the refusal.
            assert_eq!(
                (last.index(), last.generation()),
                (room, 1),
                "{at}: the slot of the body made after reserve"
            );
            assert_eq!(world.in_use(CapacityKind::Bodies), room + 1, "{at}: in use");
        }
    }
}

// AT-04-04, shapes (review finding R20): "adding one shape past the shape capacity returns
// `CapacityExceeded` with the kind and the number needed, the body it was meant for keeps
// exactly the shapes it had, and the state hash is unchanged."
// Catches: "a body left with half of its shapes"; a shape that is counted into the mass
// and not stored; a success for a shape that was not stored (AT-04-04's second
// N-mutation: the handle it returns is then used below and must be a live shape).
// Negative check (N-oracle): the same shape after `reserve` must change the body's mass
// and the image.
#[test]
fn at_04_04_shape_capacity() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x1404);
        for case in 0..CASES {
            let room = room_of(&mut rng, case, SHAPES);
            let at = format!("seed {seed:#x}, case {case}, room for {room} shapes");
            // One body for every four shapes, and the shapes dealt out at random.
            let bodies = room / 4 + 1;
            let mut world = world_with(bodies, room, 16);
            assert_eq!(world.capacity(CapacityKind::Shapes), room, "{at}: capacity");
            let held: Vec<BodyHandle> = (0..bodies)
                .map(|_| world.create_body(&body_at(&mut rng)).expect("create_body"))
                .collect();
            let mut shapes: Vec<ShapeHandle> = Vec::new();
            for k in 0..room {
                assert_eq!(world.in_use(CapacityKind::Shapes), k, "{at}: shapes in use");
                let body = held[rng.int(0, i64::from(bodies) - 1) as usize];
                let made = world.create_shape(body, &small_shape(&mut rng));
                shapes.push(made.unwrap_or_else(|why| {
                    panic!("{at}: shape {k} of {room} was refused with {why:?}")
                }));
            }
            let target = held[rng.int(0, i64::from(bodies) - 1) as usize];
            let (image, hash) = (base::image_of(&world), base::hash_of(&world));
            let mass = world.body_mass_properties(target);
            let one_more = small_shape(&mut rng);
            assert_eq!(
                world.create_shape(target, &one_more),
                Err(PhysError::CapacityExceeded {
                    kind: CapacityKind::Shapes,
                    needed: room + 1
                }),
                "{at}: one shape past the capacity"
            );
            assert!(
                base::image_of(&world) == image && base::hash_of(&world) == hash,
                "{at}: the refused shape changed the world"
            );
            assert_eq!(
                world.body_mass_properties(target),
                mass,
                "{at}: the mass of the body the refused shape was meant for"
            );
            assert_eq!(
                world.in_use(CapacityKind::Shapes),
                room,
                "{at}: shapes in use"
            );

            world
                .reserve(CapacityKind::Shapes, room + 1)
                .expect("reserve refused one more shape");
            assert!(
                base::image_of(&world) == image && base::hash_of(&world) == hash,
                "{at}: reserve changed the state"
            );
            let last = world
                .create_shape(target, &one_more)
                .expect("create_shape refused the shape there is room for after reserve");
            assert!(
                base::image_of(&world) != image && world.body_mass_properties(target) != mass,
                "N-oracle, {at}: a shape that is stored leaves the image or the mass as it was"
            );
            assert_eq!(world.in_use(CapacityKind::Shapes), room + 1, "{at}: in use");
            // Every handle is a live shape: destroying each must succeed exactly once.
            shapes.push(last);
            for shape in shapes {
                world
                    .destroy_shape(shape)
                    .unwrap_or_else(|why| panic!("{at}: {shape:?} is not a live shape: {why:?}"));
            }
            assert_eq!(world.in_use(CapacityKind::Shapes), 0, "{at}: shapes in use");
        }
    }
}

/// The largest number of balls that give no more than `pairs` pairs when they all overlap
/// each other: the largest `m` with `m (m - 1) / 2 <= pairs`.
fn clump_of(pairs: u32) -> u32 {
    let mut m = 2u32;
    while (m + 1) * m / 2 <= pairs {
        m += 1;
    }
    m
}

/// One case of the pair test.
///
/// The bodies are a clump of `m` balls that all overlap each other, `m (m - 1) / 2` pairs,
/// and a chain of balls that each overlap only the one before, one pair for each link:
/// together exactly `laid` pairs. Everything that does not overlap is at least 0.8 m
/// apart, far more than the margins of two boxes (0.24 m), so the pairs a broad-phase may
/// list are exactly the pairs it must list.
#[derive(Clone, Copy, Debug)]
struct PairCase {
    /// The pair capacity.
    room: u32,
    /// The pairs of the clump and the chain.
    laid: u32,
    /// False: the last ball of the clump and the chain arrives last, and the buffer is one
    /// short (AT-04-04). True: the clump and the chain fit, and one more ball arrives in
    /// the clump. It adds a pair with each ball there, so the buffer is several short and
    /// the number needed is not the capacity plus one.
    many_at_once: bool,
    /// How many ticks pass before the last body arrives.
    ticks_before: u64,
}

impl PairCase {
    /// The candidate pairs with every body in place.
    fn needed(&self) -> u32 {
        if self.many_at_once {
            self.laid + clump_of(self.laid)
        } else {
            self.laid
        }
    }

    /// The scene, with the last body of the list parked far away, and the place where it
    /// arrives.
    fn scene(&self) -> (Scene, Vec3) {
        let ball = |x: f64, y: f64, radius: f32| BodySpec {
            desc: BodyDesc {
                position: base::vec3([x, y, 0.0]),
                ..BodyDesc::default()
            },
            shapes: vec![ShapeDesc {
                kind: ShapeKind::Sphere { radius },
                ..base::default_shape()
            }],
            asleep: false,
            size: 2.0 * f64::from(radius),
        };
        // The clump: balls of 1 m radius within a few centimetres of each other.
        let in_clump = |k: u32| ball(0.001 * f64::from(k % 100), 0.001 * f64::from(k / 100), 1.0);
        let m = clump_of(self.laid);
        let mut bodies: Vec<BodySpec> = (0..m).map(in_clump).collect();
        // The chain: balls of 0.5 m radius, 0.9 m apart, 10 m from the clump.
        let links = self.laid - m * (m - 1) / 2;
        if links > 0 {
            bodies.extend((0..=links).map(|k| ball(10.0 + 0.9 * f64::from(k), 0.0, 0.5)));
        }
        if self.many_at_once {
            bodies.push(in_clump(m));
        }
        let last = bodies.last_mut().expect("a scene has bodies");
        let arrival = last.desc.position;
        last.desc.position = Vec3::new(0.0, 500.0, 0.0);
        (Scene::fixed(60, [0.0; 3], bodies), arrival)
    }
}

/// What the brute-force finder asks of a world, from its stored state.
fn required(world: &World) -> Vec<(u32, u32, Need)> {
    let held = stored::read(&base::image_of(world));
    bp::required_pairs(&scene::shape_views(&held, &[], Scene::tick_seconds(world)))
}

/// Moves the last body of the scene to its place, and pushes it, as a host does between
/// two ticks. The push is a force sum: it must still be there after a refused step.
fn arrive(world: &mut World, body: BodyHandle, arrival: Vec3) {
    let mut state = world.body_state(body).expect("body_state");
    state.position = arrival;
    world
        .set_body_state(body, &state, phys_world::WakeMode::Wake)
        .expect("set_body_state refused a valid state");
    world
        .apply_force(body, Vec3::new(0.0, 0.0, 3.0), arrival)
        .expect("apply_force refused a valid force");
}

/// The cases of one seed: `CASES` with the buffer one short, then `CASES` with the buffer
/// several short.
fn pair_cases(seed: u64) -> Vec<PairCase> {
    let mut rng = Rng::new(seed, 0x2404);
    let mut cases: Vec<PairCase> = (0..CASES)
        .map(|case| {
            let room = room_of(&mut rng, case, PAIRS);
            PairCase {
                room,
                laid: room + 1,
                many_at_once: false,
                ticks_before: rng.int(1, 4) as u64,
            }
        })
        .collect();
    let mut rng = Rng::new(seed, 0x3404);
    cases.extend((0..CASES).map(|case| {
        let room = room_of(&mut rng, case, PAIRS);
        // The room that is left before the last body arrives: from none to half of `m`,
        // the largest clump that `room` pairs hold. The clump that `laid` pairs hold then
        // has `m - 1` balls at the least, and the last body adds a pair with each of them:
        // the step needs `room + m / 2 - 1` pairs or more, which is two more than there is
        // room for at the smallest capacity (16 pairs: `m` is 6).
        let left = rng.int(0, i64::from(clump_of(room)) / 2) as u32;
        PairCase {
            room,
            laid: room - left,
            many_at_once: true,
            ticks_before: rng.int(1, 4) as u64,
        }
    }));
    cases
}

/// The scene holds the case. Checked with the brute-force finder alone, on a world of its
/// own and before the engine is asked anything about pairs: with the last body parked
/// the scene fits in the pair capacity, and with it in place it needs exactly `needed`.
/// Returns the pairs it needs before the last body arrives.
fn check_the_scene(case: &PairCase, at: &str) -> u32 {
    let (made, arrival) = case.scene();
    let needed = case.needed();
    let (mut world, book) = made.build(2 * needed);
    let last = book.bodies.last().expect("a scene has bodies").handle;
    let before = required(&world).len() as u32;
    assert!(
        before <= case.room && case.room < needed,
        "N-oracle, {at}: before the last body arrives the scene needs {before} pairs, and \
         {needed} after it"
    );
    arrive(&mut world, last, arrival);
    let must = required(&world);
    assert_eq!(
        must.len() as u32,
        needed,
        "N-oracle, {at}: with the last body in place the brute-force finder counts another \
         number of pairs than the scene was built for"
    );
    // Every pair is one that must be listed because the shapes' exact boxes overlap, and
    // no pair is there only for a margin: what a broad-phase may list is what it must.
    assert!(
        must.iter().all(|p| p.2 == Need::Overlap),
        "N-oracle, {at}: the scene has pairs that are there for a margin or a motion only"
    );
    before
}

// AT-04-04, pairs: "With the pair buffer one short, the step returns `CapacityExceeded`
// with the kind and the number needed; the state hash is unchanged; after `reserve` with
// that number the same step succeeds and equals a run that had the larger capacity from
// the start." And the same with the buffer several short, because the last body adds many
// pairs at once (D-043, point 1: with the buffer always one short, the number needed is
// always the capacity plus one, and an engine that never counts is right every time).
// The number needed is counted by the brute-force finder (`p04_bp.rs`) from the stored
// state, never taken from the engine: the scene is built so that the pairs a broad-phase
// may list are exactly the pairs it must list.
// Catches: "silent dropping; a partial step": a list cut off at the capacity (AT-04-04's
// first N-mutation), a step that moves the bodies or clears the force sums or counts the
// tick before it finds that the pairs do not fit, a `needed` that is the capacity plus
// one and not the count, a run that differs after `reserve`.
// Negative checks (N-oracle): the brute-force count must be the number the scene was built
// for, and within the capacity before the last body arrives: the scene holds the case. An
// answer of "the capacity plus one" must be wrong in every case with many pairs at once.
#[test]
fn at_04_04_pair_capacity() {
    // The scenes first, for every seed and case, with the brute-force finder alone.
    for seed in seeds() {
        let mut caught = 0;
        for (number, case) in pair_cases(seed).into_iter().enumerate() {
            let (room, needed) = (case.room, case.needed());
            let at = format!("seed {seed:#x}, case {number}, room for {room} pairs");
            let before = check_the_scene(&case, &at);
            assert!(
                !case.many_at_once || needed > room + 1,
                "N-oracle, {at}: the step needs {needed} pairs, so an engine that reports the \
                 capacity plus one without counting is right"
            );
            caught += usize::from(needed != room + 1);
            println!(
                "AT-04-04 N-oracle, {at}: {} bodies; the brute-force finder counts {before} \
                 pairs before the last body arrives and {needed} with it in place",
                case.scene().0.bodies.len()
            );
        }
        assert_eq!(
            caught, CASES,
            "N-oracle, seed {seed:#x}: cases in which \"the capacity plus one\" is the wrong \
             answer"
        );
    }
    for seed in seeds() {
        for (number, case) in pair_cases(seed).into_iter().enumerate() {
            let (room, needed, ticks_before) = (case.room, case.needed(), case.ticks_before);
            let at =
                format!("seed {seed:#x}, case {number}, room for {room} pairs, {needed} needed");
            let (made, arrival) = case.scene();

            // The run "that had the larger capacity from the start".
            let (mut large, book) = made.build(2 * needed);
            let last = book.bodies.last().expect("a scene has bodies").handle;
            let before = required(&large).len() as u32;
            assert!(
                before <= room,
                "N-oracle, {at}: before the last body arrives the scene needs {before} pairs"
            );
            // The same scene with the pair buffer too short for the step to come.
            let (mut small, _) = made.build(room);
            assert_eq!(small.capacity(CapacityKind::Pairs), room, "{at}: capacity");
            for tick in 1..=ticks_before {
                let report = small
                    .step()
                    .unwrap_or_else(|why| panic!("{at}: tick {tick}, {before} pairs: {why:?}"));
                assert_eq!(report.pairs, before, "{at}: tick {tick}: pairs reported");
                assert_eq!(
                    large.step().expect("step").pairs,
                    before,
                    "{at}: tick {tick}"
                );
            }
            assert_eq!(
                small.in_use(CapacityKind::Pairs),
                before,
                "{at}: pairs in use"
            );

            arrive(&mut large, last, arrival);
            arrive(&mut small, last, arrival);
            let must = required(&small);
            assert_eq!(
                must.len() as u32,
                needed,
                "N-oracle, {at}: with the last body in place the brute-force finder counts \
                 another number of pairs than the scene was built for"
            );
            let (image, hash, tick) = (base::image_of(&small), base::hash_of(&small), small.tick());
            assert_eq!(
                small.step(),
                Err(PhysError::CapacityExceeded {
                    kind: CapacityKind::Pairs,
                    needed
                }),
                "{at}: the step with the pair buffer too short"
            );
            assert!(
                base::image_of(&small) == image && base::hash_of(&small) == hash,
                "{at}: the refused step changed the state"
            );
            assert_eq!(small.tick(), tick, "{at}: the refused step counted a tick");
            // Refused again, the same way: nothing was half done.
            assert_eq!(
                small.step(),
                Err(PhysError::CapacityExceeded {
                    kind: CapacityKind::Pairs,
                    needed
                }),
                "{at}: the same step a second time"
            );
            assert!(base::image_of(&small) == image, "{at}: the second refusal");

            small
                .reserve(CapacityKind::Pairs, needed)
                .expect("reserve refused the number the step asked for");
            assert!(
                small.capacity(CapacityKind::Pairs) >= needed,
                "{at}: the capacity after reserve"
            );
            assert!(
                base::image_of(&small) == image && base::hash_of(&small) == hash,
                "{at}: reserve changed the state"
            );
            let report = small
                .step()
                .unwrap_or_else(|why| panic!("{at}: the same step after reserve: {why:?}"));
            assert_eq!(report.pairs, needed, "{at}: pairs reported after reserve");
            assert_eq!(
                large.step().expect("step").pairs,
                needed,
                "{at}: the large world"
            );
            // The list is the brute-force finder's, pair for pair.
            let listed: Vec<(u32, u32)> = scene::pair_list(&small)
                .iter()
                .map(|p| (p.a.index(), p.b.index()))
                .collect();
            let wanted: Vec<(u32, u32)> = must.iter().map(|p| (p.0, p.1)).collect();
            assert!(listed == wanted, "{at}: the pair list after reserve");
            for tick in 0..=TICKS_AFTER {
                assert!(
                    base::image_of(&small) == base::image_of(&large)
                        && scene::pair_list(&small) == scene::pair_list(&large),
                    "{at}: {tick} ticks after the step that was refused and then allowed, the \
                     world differs from the one that had the larger capacity from the start"
                );
                small.step().expect("step");
                large.step().expect("step");
            }
        }
    }
}
