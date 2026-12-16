//! AT-05-05 (proposed, `docs/research/BRIEF_CHANGES.md` BC-58): a system without memory gives
//! a status, `OutOfMemory`, code 15, and not a dead process (finding m10 of the Phase 3 gate
//! review;`docs/phases/phase-05/PLAN.md` section 7; `docs/spec/FFI.md` 4).
//!
//! Every call that takes memory is made again and again while the k-th request for memory is
//! refused, for every k until the call gets all it asks for. In a Rust program a failed
//! allocation that nobody handles ends the process, so each test runs in a child of its own.
//!
//! Tolerance: none.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p05.rs"]
mod p05;
#[path = "support/p05_refusing.rs"]
mod refusing;

use p03::mass::{self, Geom};
use p03::rng::{Draw, Rng, seeds};
use p03::scenes as base;
use p05::{abi, child};
use phys_world::{
    AssetTable, BodyDesc, CapacityKind, PhysError, RollbackSnapshot, Vec3, World, WorldConfig,
};
use refusing::{Refuse, Seen, window};

/// Cases for each seed (`ACCEPTANCE.md` section 1: "at least 100 cases per seed").
const CASES: usize = 100;
/// More requests than any of these calls makes. A call that still fails then is stuck.
const MOST_REQUESTS: u64 = 10_000;
/// The largest single piece of memory the huge worlds get: 64 MiB.
const LARGEST_PIECE: usize = 64 << 20;

/// Runs `part` in a child of the test `name`, or the part itself in the child.
fn in_a_child(name: &str, part: fn()) {
    if child::part().is_some() {
        refusing::check_the_allocator();
        part();
        child::done();
        return;
    }
    let ended = child::run(name, "without memory");
    assert!(
        ended.finished,
        "the process without memory did not get to its end: {}",
        ended.told
    );
}

/// Makes the call on a new subject for every request that can be refused: that one alone,
/// and that one with all after it. Each refusal must be `OutOfMemory`, and `same` looks at
/// the subject afterwards. Returns how many requests the call makes when none is refused.
fn refuse_each<S, T>(
    what: &str,
    make: &dyn Fn() -> S,
    call: &dyn Fn(&mut S) -> Result<T, PhysError>,
    same: &dyn Fn(&S, &Seen, &str),
) -> u64 {
    let mut requests = 0;
    for only in [false, true] {
        let mut from = 0;
        loop {
            assert!(from < MOST_REQUESTS, "{what} never gets all it asks for");
            let mut subject = make();
            let rule = Refuse {
                from,
                only,
                above: usize::MAX,
            };
            let (result, seen) = window(rule, || call(&mut subject));
            if seen.refused == 0 {
                if let Err(why) = result {
                    panic!("N-oracle: {what} with all the memory it asks for gave {why:?}");
                }
                requests = seen.asked;
                break;
            }
            let at = format!("{what}, request {from} refused, only that one: {only}");
            assert_eq!(result.err(), Some(PhysError::OutOfMemory), "{at}");
            same(&subject, &seen, &at);
            from += 1;
        }
    }
    requests
}

fn config_of(rng: &mut Rng) -> WorldConfig {
    let mut caps = base::capacities(
        rng.int(1, 64) as u32,
        rng.int(1, 64) as u32,
        rng.int(1, 8) as u32,
    );
    caps.pairs = rng.int(1, 256) as u32;
    base::config(base::tick_nanos(60), None, [0.0, -9.81, 0.0], caps)
}

/// A world with some bodies and shapes in it, stepped a few times.
fn filled(config: &WorldConfig) -> World {
    let mut world = base::new_world(config);
    for k in 0..config.capacities.bodies.min(config.capacities.shapes) {
        let desc = BodyDesc {
            position: Vec3::new(3.0 * k as f32, 0.0, 0.0),
            ..BodyDesc::default()
        };
        let body = world
            .create_body(&desc)
            .expect("create_body refused a valid body");
        world
            .create_shape(body, &base::default_shape())
            .expect("create_shape refused a valid shape");
    }
    for _ in 0..3 {
        base::plain_step(&mut world);
    }
    world
}

fn worlds_and_reserves() {
    let nothing_kept = |_: &(), seen: &Seen, at: &str| {
        assert_eq!(
            seen.kept, 0,
            "{at}: bytes that nobody will ever give back ({seen:?})"
        );
    };
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0505);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let config = config_of(&mut rng);
            // The world is dropped inside the call, so a world that is made keeps nothing.
            let requests = refuse_each(
                &format!("{at}: World::new"),
                &|| (),
                &|()| World::new(&config).map(drop),
                &nothing_kept,
            );
            assert!(
                requests >= 5,
                "N-oracle, {at}: World::new asks for memory {requests} times only"
            );

            let (image, hash) = {
                let world = filled(&config);
                (base::image_of(&world), base::hash_of(&world))
            };
            for kind in [
                CapacityKind::Bodies,
                CapacityKind::Shapes,
                CapacityKind::Pairs,
            ] {
                let more = filled(&config).capacity(kind) + rng.int(1, 500) as u32;
                let requests = refuse_each(
                    &format!("{at}: reserve of {more} {kind:?}"),
                    &|| filled(&config),
                    &|world| world.reserve(kind, more),
                    &|world, _, at| {
                        assert!(
                            base::image_of(world) == image && base::hash_of(world) == hash,
                            "{at}: the refused reserve changed the state"
                        );
                        assert_eq!(
                            world.capacity(kind),
                            filled(&config).capacity(kind),
                            "{at}: the capacity says there is room that there is not"
                        );
                    },
                );
                assert!(requests > 0, "N-oracle, {at}: reserve asks for no memory");
                // After a refusal the world goes on, and the same call works later.
                let mut world = filled(&config);
                let rule = Refuse {
                    from: requests - 1,
                    only: false,
                    above: usize::MAX,
                };
                let (refused, _) = window(rule, || world.reserve(kind, more));
                assert_eq!(refused, Err(PhysError::OutOfMemory), "{at}: {kind:?}");
                base::plain_step(&mut world);
                let mut twin = filled(&config);
                base::plain_step(&mut twin);
                assert_eq!(
                    base::hash_of(&world),
                    base::hash_of(&twin),
                    "{at}: a step after a refused reserve of {kind:?}"
                );
                world
                    .reserve(kind, more)
                    .unwrap_or_else(|why| panic!("{at}: the reserve, later: {why:?}"));
                assert!(world.capacity(kind) >= more, "{at}: {kind:?}, later");
            }
        }
    }
}

// Catches: a world, or more room for one, that ends the process when the system has no memory
// (today's engine: finding m10); an error that leaves half of the arrays behind, a capacity
// raised before the room is there, so that a later step allocates or dies; a refusal that is
// ignored.
// Negative checks (N-oracle): the allocator refuses what it is told to; the calls do ask for
// memory; with all of it they succeed.
#[test]
fn at_05_05_a_world_without_memory() {
    in_a_child("at_05_05_a_world_without_memory", worlds_and_reserves);
}

fn hull_points(d: &mut Draw) -> Vec<Vec3> {
    let Geom::Hull { points } = mass::gen_hull(d, 0.0) else {
        unreachable!("gen_hull makes a hull");
    };
    points.into_iter().map(base::vec3).collect()
}

fn images_snapshots_and_hulls() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x1505);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let config = config_of(&mut rng);
            let mut d = Draw::new(&mut rng, case);
            let points = hull_points(&mut d);
            let world = filled(&config);
            let (image, hash) = (base::image_of(&world), base::hash_of(&world));

            // A hull, for a world and for a table of assets.
            let requests = refuse_each(
                &format!("{at}: World::register_hull"),
                &|| filled(&config),
                &|world| world.register_hull(7, &points),
                &|world, _, at| {
                    assert!(
                        base::image_of(world) == image && world.in_use(CapacityKind::Assets) == 0,
                        "{at}: the refused hull changed the world"
                    );
                },
            );
            assert!(
                requests > 0,
                "N-oracle, {at}: register_hull asks for no memory"
            );
            refuse_each(
                &format!("{at}: AssetTable::register_hull"),
                &|| AssetTable::new(2).expect("an asset table"),
                &|table| table.register_hull(7, &points),
                &|_, _, _| {},
            );

            // An image with a hull in it.
            let mut table = AssetTable::new(2).expect("an asset table");
            table.register_hull(7, &points).expect("a valid hull");
            let mut with_hull = filled(&config);
            with_hull.register_hull(7, &points).expect("a valid hull");
            let bytes = base::image_of(&with_hull);
            let requests = refuse_each(
                &format!("{at}: World::read_image"),
                &|| (),
                &|()| World::read_image(&bytes, &table, &config.capacities).map(drop),
                &|(), seen, at| {
                    assert_eq!(seen.kept, 0, "{at}: bytes that nobody will give back");
                },
            );
            assert!(
                requests > 0,
                "N-oracle, {at}: read_image asks for no memory"
            );

            // A snapshot that has to grow. It keeps what it held.
            let mut small = config;
            small.capacities.bodies = 1;
            let first = filled(&small);
            let first_hash = base::hash_of(&first);
            let requests = refuse_each(
                &format!("{at}: World::save_rollback"),
                &|| {
                    let mut snapshot = RollbackSnapshot::new();
                    first.save_rollback(&mut snapshot).expect("save_rollback");
                    snapshot
                },
                &|snapshot| with_hull.save_rollback(snapshot),
                &|snapshot, _, at| {
                    let mut back = filled(&config);
                    back.restore_rollback(snapshot)
                        .unwrap_or_else(|why| panic!("{at}: the snapshot is spoiled: {why:?}"));
                    assert_eq!(
                        base::hash_of(&back),
                        first_hash,
                        "{at}: the snapshot holds another state than before the refused save"
                    );
                },
            );
            assert!(
                requests > 0,
                "N-oracle, {at}: save_rollback asks for no memory"
            );
            assert_eq!(base::hash_of(&world), hash, "{at}: another world changed");
        }
    }
}

// Catches: a loader, a hull builder or a save that ends the process when the system has no
// memory; a save that fails half-way and leaves a snapshot that restores to nothing or to a
// mixture of two states; a hull of which only one of its two lists got its room.
// Negative checks (N-oracle): as above.
#[test]
fn at_05_05_images_snapshots_and_hulls_without_memory() {
    in_a_child(
        "at_05_05_images_snapshots_and_hulls_without_memory",
        images_snapshots_and_hulls,
    );
}

fn huge_worlds() {
    let huge = Refuse {
        from: u64::MAX,
        only: false,
        above: LARGEST_PIECE,
    };
    const LIMIT: u32 = 1 << 24;
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x2505);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            // The largest capacities that are allowed, and less, for one kind or for all. 2^23
            // is still more than 64 MiB in one array of each kind.
            let count = if case == 0 {
                LIMIT
            } else {
                rng.int(i64::from(LIMIT / 2), i64::from(LIMIT)) as u32
            };
            let mut config = config_of(&mut rng);
            let caps = &mut config.capacities;
            match case % 4 {
                0 => (caps.bodies, caps.shapes, caps.pairs) = (count, count, count),
                1 => caps.bodies = count,
                2 => caps.shapes = count,
                _ => caps.pairs = count,
            }
            let caps = config.capacities;
            let (result, seen) = window(huge, || World::new(&config).map(drop));
            assert_eq!(
                (result, seen.kept),
                (Err(PhysError::OutOfMemory), 0),
                "{at}: World::new with {caps:?} and no piece above 64 MiB ({seen:?})"
            );

            // The same through the C interface, where a host has only the number.
            let desc = abi::WorldDesc {
                max_bodies: caps.bodies,
                max_shapes: caps.shapes,
                max_assets: caps.assets,
                max_pairs: caps.pairs,
                ..abi::world_desc(abi::UNITY)
            };
            let mut out = 77u64;
            // SAFETY: the pointers are to living values of the declared types.
            let call = || unsafe { abi::phys_world_create(abi::VERSION, &desc, &mut out) };
            let (status, seen) = window(huge, call);
            assert_eq!(
                (status, seen.kept, out),
                (abi::OUT_OF_MEMORY, 0, 77),
                "{at}: phys_world_create with {caps:?} and no piece above 64 MiB"
            );
            // N-oracle: a small world, under the same rule.
            let (world, _) = window(huge, || abi::try_world(&abi::world_desc(abi::UNITY)));
            let world = world.unwrap_or_else(|s| panic!("N-oracle, {at}: status {s}"));
            abi::steps(world, 1);
            abi::destroy(world);
        }
    }
}

// Catches: a host that asks for 2^24 bodies, which is allowed, and loses its process, or in an
// editor its unsaved work; a world that takes less than it was asked for and says nothing; a
// world that stays half made in the C layer's registry.
// Negative check (N-oracle): a small world is made under the same rule.
#[test]
fn at_05_05_huge_worlds() {
    in_a_child("at_05_05_huge_worlds", huge_worlds);
}
