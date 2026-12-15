//! Gate item E6 in Phase 4: "AT-03-10, with each phase's scenes added" (`docs/ROADMAP.md`,
//! "Every gate"): no heap allocation in `World::step()` on the scenes of AT-04-01, where
//! a step now finds and sorts pairs and refits boxes, while the host creates, destroys,
//! moves, disables and wakes bodies between the steps.
//!
//! This file is a test binary of its own with one test in it: `support/p04_counting.rs`
//! replaces the global allocator and counts every thread of the process but the test
//! harness's own, which allocates when it prints that a test is slow.
//!
//! Tolerance: none. "Reason: the requirement is zero (BRIEF section 8)."
//!
//! As in AT-03-10 since its fix run (`docs/DECISIONS.md` D-036), every step of every world
//! is counted, from its first: a world is ready when `Scene::build` returns.
//!
//! The steps must also have done the work of Phase 4, or "no allocation" would be true of
//! a step that finds no pairs: the count a step reports is the length of the pair list,
//! and the scenes with 100 shapes or more must report pairs.

#[path = "support/p04_counting.rs"]
mod counting;
#[path = "support/p03.rs"]
mod p03;
#[path = "support/p04.rs"]
mod p04;

use counting::{NOTHING, watch};
use p03::rng::{Rng, seeds};
use p04::scene;

/// AT-03-10: "10 warm-up ticks, then 1,000 measured". Both are counted.
const WARM_UP_TICKS: u64 = 10;
const MEASURED_TICKS: u64 = 1000;
/// The pair list is read, outside the window, at the first tick and at every 50th.
const LOOK_EVERY: u64 = 50;
/// The most pairs a model step finds, and the room of its stack for a tree walk. 2,000
/// keys of 8 bytes are more than a sort may keep on the stack (measured in the plan run
/// with rustc 1.100.1: the model `StableSort` is counted on every plan).
const MODEL_PAIRS_MAX: i64 = 2_000;
const MODEL_STACK_ROOM: usize = 64;

/// Where a model of a step keeps what a broad-phase needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PairModel {
    /// The pair buffer and the stack are sized when the world is made, and the pairs are
    /// sorted in place: what the engine has to do.
    SizedAtStart,
    /// The pair buffer starts empty and grows when a step finds more pairs than before.
    GrowsWithThePairs,
    /// The pairs are sorted with a sort that keeps the order of equal keys and takes a
    /// second buffer for it.
    StableSort,
    /// The stack of the tree walk is made in every step.
    FreshStack,
}

/// How many pairs the model step of each tick finds: anything from 1 to the most, so
/// that the largest count so far is passed many times.
fn pair_plan(seed: u64, case: usize) -> Vec<usize> {
    let mut rng = Rng::new(seed, 0x0310 + case as u64);
    (0..WARM_UP_TICKS + MEASURED_TICKS)
        .map(|_| rng.log_int(1, MODEL_PAIRS_MAX) as usize)
        .collect()
}

/// What the counter sees inside the steps of a model, with no engine.
fn model_counts(plan: &[usize], model: PairModel) -> [u64; 3] {
    let mut pairs: Vec<u64> = match model {
        PairModel::GrowsWithThePairs => Vec::new(),
        _ => Vec::with_capacity(MODEL_PAIRS_MAX as usize),
    };
    let mut stack: Vec<u32> = Vec::with_capacity(MODEL_STACK_ROOM);
    let mut key = 0x9E37_79B9_7F4A_7C15u64;
    let mut totals = NOTHING;
    for &found in plan {
        let ((), counts) = watch(|| {
            if model == PairModel::FreshStack {
                let mut fresh: Vec<u32> = Vec::with_capacity(MODEL_STACK_ROOM);
                fresh.push(found as u32);
                std::hint::black_box(&fresh);
            } else {
                stack.clear();
                stack.push(found as u32);
                std::hint::black_box(&stack);
            }
            pairs.clear();
            for _ in 0..found {
                // Keys in no order (Knuth's multiplier for a 64-bit sequence).
                key = key
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                pairs.push(key >> 16);
            }
            if model == PairModel::StableSort {
                pairs.sort();
            } else {
                pairs.sort_unstable();
            }
            std::hint::black_box(&pairs);
        });
        for k in 0..3 {
            totals[k] += counts[k];
        }
    }
    totals
}

// Catches: a pair buffer, a sort buffer, a tree-walk stack or a node pool that a step
// makes or grows; a tree that allocates a node when a shape created between two steps is
// inserted inside the next step, or when a box is refitted; a `Vec` returned by a helper
// inside the step; work that a create, a destroy, a move, an enable or a wake between
// ticks leaves for the next step to allocate.
// Negative checks (N-oracle, before any world exists): an allocation, a free and a
// reallocation inside a window are each counted; a model step whose buffers are sized at
// the start is counted as nothing; one whose pair buffer grows, one that sorts with a
// second buffer and one that makes its stack anew are each counted.
#[test]
fn at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4() {
    counting::check_the_counter();
    for seed in seeds() {
        for case in 0..scene::SCENES {
            let plan = pair_plan(seed, case);
            let at = format!("seed {seed:#x}, the pair plan of scene {case}");
            assert_eq!(
                model_counts(&plan, PairModel::SizedAtStart),
                NOTHING,
                "{at}: the model whose buffers are sized when the world is made is counted \
                 as allocating in a step, so the rule cannot be met"
            );
            for model in [
                PairModel::GrowsWithThePairs,
                PairModel::StableSort,
                PairModel::FreshStack,
            ] {
                assert_ne!(
                    model_counts(&plan, model),
                    NOTHING,
                    "N-oracle, {at}: the model {model:?} is not counted"
                );
            }
        }
    }
    println!(
        "E6 in Phase 4, N-oracles: an allocation, a free and a reallocation are each \
         counted; on {} pair plans a model with buffers sized at the start is counted as \
         nothing, and one whose pair buffer grows, one that sorts with a second buffer and \
         one that makes its stack anew are each counted",
        seeds().len() * scene::SCENES
    );

    for seed in seeds() {
        for (case, made) in scene::scenes_of(seed).iter().enumerate() {
            let at = format!(
                "seed {seed:#x}, scene {case} ({} shapes at the start, {} Hz)",
                made.shape_count(),
                made.rate_hz
            );
            let (mut world, mut book) = made.build(made.pair_capacity());
            let mut totals = [NOTHING; 2];
            let mut first_tick = None;
            let mut pairs_found = 0u64;
            for tick in 1..=WARM_UP_TICKS + MEASURED_TICKS {
                // The host's commands come between two steps, outside the window.
                scene::commands(made, &mut world, &mut book, tick);
                // Only the call itself is inside the window. The result is looked at
                // after it, because a panic message allocates.
                let (result, counts) = watch(|| world.step());
                let report = result.expect("World::step failed on a valid world");
                if counts != NOTHING && first_tick.is_none() {
                    first_tick = Some(tick);
                }
                let part = usize::from(tick > WARM_UP_TICKS);
                for k in 0..3 {
                    totals[part][k] += counts[k];
                }
                pairs_found += u64::from(report.pairs);
                if tick == 1 || tick % LOOK_EVERY == 0 {
                    assert_eq!(
                        scene::pair_list(&world).len() as u32,
                        report.pairs,
                        "{at}, tick {tick}: the pairs the step reports and the pair list"
                    );
                }
            }
            assert_eq!(
                totals, [NOTHING; 2],
                "{at}: [allocations, frees, reallocations] inside step(), in the first \
                 {WARM_UP_TICKS} ticks of the world and in the {MEASURED_TICKS} after them, \
                 with bodies coming and going between steps; the first at tick {first_tick:?}"
            );
            assert!(
                pairs_found > 0 || made.shape_count() < 100,
                "{at}: no step found a pair, so the steps did not do the work of Phase 4"
            );
            println!(
                "E6 in Phase 4: {at}: {} ticks, {pairs_found} pairs found in all, nothing \
                 allocated inside step()",
                WARM_UP_TICKS + MEASURED_TICKS
            );
        }
    }
    println!(
        "E6 in Phase 4: kept apart and not counted: {:?} by threads that were there before \
         the test started: [1, 1, 0] of the counter's own check, the rest of the test harness",
        counting::of_the_harness()
    );
}
