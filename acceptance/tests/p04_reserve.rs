//! AT-04-04, the part that needs a counting allocator (gate item G4.5): "A `WorldConfig`,
//! or a `reserve`, that asks for more than 2^24 bodies or more than 2^24 shapes returns
//! `InvalidArgument`, allocates nothing and changes nothing (`ARCHITECTURE.md` 8: no
//! `reserve` can ever meet such a request)." `docs/spec/ACCEPTANCE.md`, section 3, Phase 4.
//! The same for more than 2^24 pairs: "a fixed upper limit of 2^24 like bodies, with the
//! documented status when exceeded" (the user's decision of 2026-12-14,
//! `docs/DECISIONS.md` D-042, point 5; `docs/research/BRIEF_CHANGES.md` BC-52).
//!
//! This file is a test binary of its own with one test in it: `support/p04_counting.rs`
//! replaces the global allocator and counts every thread of the process but the test
//! harness's own.
//!
//! Tolerance: none. "Reason: refused means unchanged, bit for bit."
//!
//! Not tested: a request for exactly 2^24, which is allowed. It needs the memory of 2^24
//! records, and the test computers and CI are not asked for that.

#[path = "support/p04_counting.rs"]
mod counting;
#[path = "support/p03.rs"]
mod p03;

use counting::{NOTHING, watch};
use p03::rng::{Rng, seeds};
use p03::scenes as base;
use phys_world::{BodyDesc, CapacityKind, PhysError, World};

/// The limit of the formats (`ARCHITECTURE.md` 8): an index has 24 bits. For pairs the
/// limit is a decision (D-042, point 5).
const LIMIT: u32 = 1 << 24;
const LIMITED: [CapacityKind; 3] = [
    CapacityKind::Bodies,
    CapacityKind::Shapes,
    CapacityKind::Pairs,
];
/// Cases for each seed (`ACCEPTANCE.md` section 1: "at least 100 cases per seed").
const CASES: usize = 100;

fn config_with(kind: CapacityKind, count: u32) -> phys_world::WorldConfig {
    let mut caps = base::capacities(16, 16, 1);
    caps.pairs = 16;
    match kind {
        CapacityKind::Bodies => caps.bodies = count,
        CapacityKind::Shapes => caps.shapes = count,
        CapacityKind::Pairs => caps.pairs = count,
        other => panic!("no limit is tested for {other:?}"),
    }
    base::config(base::tick_nanos(60), None, [0.0, -9.81, 0.0], caps)
}

// Catches: "an index that wraps at 24 bits"; a `reserve` that allocates first and checks
// afterwards, or that allocates and then fails; a request that is cut down to the limit
// without a word; a refusal that changes the capacity or the state.
// Negative checks (N-oracle): the counter counts an allocation, a free and a
// reallocation; making a world is counted; a `reserve` that the world can meet is counted
// and raises the capacity.
#[test]
fn at_04_04_a_request_above_the_limit_allocates_nothing() {
    counting::check_the_counter();
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x3404);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let above = [
                LIMIT + 1,
                rng.int(i64::from(LIMIT) + 1, i64::from(u32::MAX)) as u32,
                u32::MAX,
            ];
            // A `WorldConfig` above the limit.
            for kind in LIMITED {
                for count in above {
                    let config = config_with(kind, count);
                    let (refused, counts) = watch(|| World::new(&config).err());
                    assert_eq!(
                        refused,
                        Some(PhysError::InvalidArgument),
                        "{at}: World::new with room for {count} {kind:?}"
                    );
                    assert_eq!(
                        counts, NOTHING,
                        "{at}: [allocations, frees, reallocations] of World::new with room \
                         for {count} {kind:?}"
                    );
                }
            }
            let config = config_with(CapacityKind::Bodies, 16);
            let (world, counts) = watch(|| World::new(&config));
            let mut world = world.expect("World::new refused a valid configuration");
            assert!(
                counts[0] > 0,
                "N-oracle, {at}: making a world is not counted as allocating"
            );
            for _ in 0..rng.int(1, 16) {
                world
                    .create_body(&BodyDesc::default())
                    .expect("create_body refused a valid body");
            }

            // A `reserve` above the limit.
            for kind in LIMITED {
                let room = world.capacity(kind);
                assert_eq!(room, 16, "{at}: the capacity for {kind:?}");
                for count in above {
                    let (image, hash) = (base::image_of(&world), base::hash_of(&world));
                    let (result, counts) = watch(|| world.reserve(kind, count));
                    assert_eq!(
                        result,
                        Err(PhysError::InvalidArgument),
                        "{at}: reserve of {count} {kind:?}, above the limit of 2^24"
                    );
                    assert_eq!(
                        counts, NOTHING,
                        "{at}: [allocations, frees, reallocations] of the refused reserve of \
                         {count} {kind:?}"
                    );
                    assert!(
                        base::image_of(&world) == image && base::hash_of(&world) == hash,
                        "{at}: the refused reserve of {count} {kind:?} changed the state"
                    );
                    assert_eq!(
                        world.capacity(kind),
                        room,
                        "{at}: the capacity after the refused reserve of {count} {kind:?}"
                    );
                }
                let more = room + rng.int(1, 1000) as u32;
                let (result, counts) = watch(|| world.reserve(kind, more));
                result.unwrap_or_else(|why| {
                    panic!("{at}: reserve of {more} {kind:?} was refused: {why:?}")
                });
                assert!(
                    counts[0] + counts[2] > 0,
                    "N-oracle, {at}: a reserve from {room} to {more} {kind:?} is not counted \
                     as allocating"
                );
                assert!(
                    world.capacity(kind) >= more,
                    "{at}: the capacity after the reserve of {more} {kind:?}"
                );
            }
        }
    }
}
