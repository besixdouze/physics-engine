//! AT-03-10: no heap allocation in `World::step()` (gate item E6).
//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 3.
//!
//! This file is a test binary of its own with one test in it, because it replaces the
//! global allocator and counts for the whole process: an allocation by any thread while a
//! step runs is counted, so a worker thread of a later phase cannot hide one. Nothing else
//! runs in this process while the test does.
//!
//! Tolerance: none. "Reason: the requirement is zero (BRIEF section 8)."
//!
//! Changed in the plan fix run 3 of 2026-12-10 (second test review, finding M1; the
//! user's decision, `docs/DECISIONS.md` D-036): "the measured scenes add and remove bodies
//! between steps, the first step is measured too, and a buffer held by the world or behind
//! a lazy static that grows inside step() must fail."
//! - Every step of every world is counted, from its first. A world is ready when
//!   `World::new` returns. ACCEPTANCE.md's "10 warm-up ticks" are still stepped first and
//!   reported on their own, and they are held to zero like the 1,000 after them.
//! - Between steps the test adds guest bodies to every scene's world and removes them
//!   (`scenes::Guests`), so the number of bodies rises to what the world has room for,
//!   falls and rises again. One more world, empty at the start with room for 300, lets
//!   the number pass many doublings.
//! - Three models of a step that keeps a buffer run on the same plan before the engine is
//!   called: one sized when the world is made (must pass), one that starts empty and one
//!   that starts with room for 16 (must fail).

#[path = "support/p03.rs"]
mod p03;

use p03::rng::seeds;
use p03::scenes::{self, Change};
use phys_world::World;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// AT-03-10: "10 warm-up ticks, then 1,000 measured". Both are counted (see the top of
/// this file).
const WARM_UP_TICKS: u64 = 10;
const MEASURED_TICKS: u64 = 1000;
/// What the lazy buffer of the review's fake had room for.
const LAZY_ROOM: usize = 16;

static WATCHING: AtomicBool = AtomicBool::new(false);
static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
static FREES: AtomicU64 = AtomicU64::new(0);
static REALLOCATIONS: AtomicU64 = AtomicU64::new(0);

/// The system allocator with three counters in front of it. It counts only while
/// `WATCHING` is set, and it never allocates itself.
struct Counting;

fn note(counter: &AtomicU64) {
    if WATCHING.load(Ordering::SeqCst) {
        counter.fetch_add(1, Ordering::SeqCst);
    }
}

// SAFETY: every call is passed on unchanged to the system allocator, which upholds the
// contract of `GlobalAlloc`; the counters are atomics and do not allocate.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note(&ALLOCATIONS);
        // SAFETY: the caller's contract for `alloc` is the system allocator's.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note(&ALLOCATIONS);
        // SAFETY: the caller's contract for `alloc_zeroed` is the system allocator's.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        note(&FREES);
        // SAFETY: `ptr` came from this allocator, so from the system allocator, with `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note(&REALLOCATIONS);
        // SAFETY: `ptr` came from the system allocator with `layout`; the caller upholds the rest.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Allocations, frees and reallocations counted so far.
fn counted() -> [u64; 3] {
    [
        ALLOCATIONS.load(Ordering::SeqCst),
        FREES.load(Ordering::SeqCst),
        REALLOCATIONS.load(Ordering::SeqCst),
    ]
}

/// Runs `inside` with the counters on and returns what it added to them.
fn watch<T>(inside: impl FnOnce() -> T) -> (T, [u64; 3]) {
    let before = counted();
    WATCHING.store(true, Ordering::SeqCst);
    let value = inside();
    WATCHING.store(false, Ordering::SeqCst);
    let after = counted();
    (
        value,
        [
            after[0] - before[0],
            after[1] - before[1],
            after[2] - before[2],
        ],
    )
}

/// Where a model of a step gets the buffer that it fills with one entry for every body
/// slot of its world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BufferModel {
    /// Sized for the world's capacity when the world is made: what the engine has to do.
    SizedAtStart,
    /// Held by the world and empty at the start; the step that needs more room makes it
    /// (the review's `fake_grow_scratch`).
    GrowsFromEmpty,
    /// Behind a lazy static with room for 16, in the case that is hardest to see: an
    /// earlier world has already made it, so no step ever makes it (the review's
    /// `fake_lazy_alloc`).
    GrowsFromLazy,
    /// A temporary buffer made and freed in every step.
    FreshEveryStep,
}

/// Follows the guest plan of one scene with a model of a step, with no engine. Returns
/// what the counter saw inside the model's steps, as `[warm-up ticks, measured ticks]`,
/// and how many times the world was full of guests.
///
/// The model world has `own` body slots in use at the start. A body that comes takes a
/// free slot if there is one and a new slot otherwise; a body that leaves frees its slot
/// (`docs/spec/ARCHITECTURE.md` 4).
fn model_counts(seed: u64, own: usize, room: usize, model: BufferModel) -> ([[u64; 3]; 2], usize) {
    let mut plan = scenes::guest_plan(seed);
    let (mut guests, mut slots, mut free, mut full) = (0usize, own, 0usize, 0usize);
    let mut buffer: Vec<u64> = match model {
        BufferModel::SizedAtStart => Vec::with_capacity(own + room),
        BufferModel::GrowsFromEmpty | BufferModel::FreshEveryStep => Vec::new(),
        BufferModel::GrowsFromLazy => Vec::with_capacity(LAZY_ROOM),
    };
    let mut totals = [[0u64; 3]; 2];
    for tick in 0..WARM_UP_TICKS + MEASURED_TICKS {
        match scenes::guest_change(&mut plan, guests, room) {
            Change::Come(count) => {
                for _ in 0..count {
                    if free > 0 {
                        free -= 1;
                    } else {
                        slots += 1;
                    }
                }
                guests += count;
            }
            Change::Leave(places) => {
                free += places.len();
                guests -= places.len();
            }
            Change::Stay => {}
        }
        if room > 0 && guests == room {
            full += 1;
        }
        let ((), counts) = watch(|| {
            if model == BufferModel::FreshEveryStep {
                let fresh: Vec<u64> = (0..slots as u64).collect();
                std::hint::black_box(&fresh);
            } else {
                buffer.clear();
                for slot in 0..slots as u64 {
                    buffer.push(slot);
                }
                std::hint::black_box(&buffer);
            }
        });
        let part = usize::from(tick >= WARM_UP_TICKS);
        for k in 0..3 {
            totals[part][k] += counts[k];
        }
    }
    (totals, full)
}

const NOTHING: [[u64; 3]; 2] = [[0; 3]; 2];

// Catches: a hidden `Vec` growth, a temporary `Vec`, `Box` or `String` made inside a step,
// scratch buffers that are freed and made again every tick, work that a create or a
// destroy between ticks leaves for the next step to allocate, a buffer that the first step
// of a world makes, and a buffer (held by the world or behind a lazy static) that a step
// makes larger when the world has more bodies than before.
// Negative checks (N-oracle): a step wrapper that allocates once must be counted; a model
// step with a buffer that starts empty, one whose buffer has room for 16, and one that
// makes its buffer anew every step must each be counted on the plan the engine is run on.
#[test]
fn at_03_10_no_heap_allocation_in_step() {
    // The counter itself, before any world exists. One allocation, kept: [1, 0, 0].
    let (kept, counts) = watch(|| std::hint::black_box(Box::new(7u64)));
    assert_eq!(
        counts,
        [1, 0, 0],
        "N-oracle: a wrapper that allocates once is not counted as one allocation"
    );
    drop(kept);
    // One allocation and its free: [1, 1, 0].
    let ((), counts) = watch(|| drop(std::hint::black_box(vec![1u8, 2, 3])));
    assert_eq!(
        counts,
        [1, 1, 0],
        "N-oracle: an allocation and its free are not counted as one each"
    );
    // A buffer that grows: one reallocation.
    let mut buffer: Vec<u64> = Vec::with_capacity(1);
    buffer.push(1);
    let ((), counts) = watch(|| std::hint::black_box(&mut buffer).push(2));
    assert_eq!(
        counts,
        [0, 0, 1],
        "N-oracle: a growing buffer is not counted as one reallocation"
    );
    // And nothing is counted when nothing allocates.
    let (sum, counts) = watch(|| std::hint::black_box(buffer.iter().sum::<u64>()));
    assert_eq!(
        (sum, counts),
        (3, [0, 0, 0]),
        "the counter counts when nothing allocates"
    );
    println!(
        "AT-03-10 N-oracle: one allocation, one free and one reallocation inside a wrapper are each counted"
    );

    // The models, on the guest plan of every scene and seed, before any world exists.
    let mut full_houses = Vec::new();
    for seed in seeds() {
        for (name, own, room) in scenes::STEPPING {
            let at = format!("{name}, seed {seed:#x}");
            let (sized, full) = model_counts(seed, own, room, BufferModel::SizedAtStart);
            assert_eq!(
                sized, NOTHING,
                "{at}: the model whose buffer is sized when the world is made is counted as allocating in a step, \
                 so the rule cannot be met"
            );
            assert!(
                full >= 2,
                "{at}: the guests fill the world {full} times in {} ticks; the number of bodies must rise to the \
                 room there is, fall and rise again",
                WARM_UP_TICKS + MEASURED_TICKS
            );
            let (grown, _) = model_counts(seed, own, room, BufferModel::GrowsFromEmpty);
            assert_ne!(
                grown, NOTHING,
                "N-oracle, {at}: a step that grows a buffer from empty is not counted"
            );
            let (fresh, _) = model_counts(seed, own, room, BufferModel::FreshEveryStep);
            assert_ne!(
                fresh, NOTHING,
                "N-oracle, {at}: a step that makes a buffer anew every time is not counted"
            );
            // A buffer with room for 16 can only be seen to grow in a world of more than
            // 16 bodies: the flight, the state world, and the world that only has guests.
            if own + room > LAZY_ROOM {
                let (lazy, _) = model_counts(seed, own, room, BufferModel::GrowsFromLazy);
                assert_ne!(
                    lazy, NOTHING,
                    "N-oracle, {at}: a step that grows a buffer made earlier with room for {LAZY_ROOM} is not counted"
                );
            }
            full_houses.push(full);
        }
        println!(
            "AT-03-10 models, seed {seed:#x}: on the guest plans of {} scenes a buffer sized at the start is \
             counted as nothing; one grown from empty, one made anew every step and (in worlds of more than \
             {LAZY_ROOM} bodies) one grown from room for {LAZY_ROOM} are each counted",
            scenes::STEPPING.len()
        );
    }

    let mut full_houses = full_houses.into_iter();
    for seed in seeds() {
        // The plan does not depend on the rate, so both rates of a seed follow one plan.
        let planned: Vec<usize> = full_houses.by_ref().take(scenes::STEPPING.len()).collect();
        for rate in scenes::DEFAULT_RATES_HZ {
            let worlds = scenes::stepping_scenes(seed, rate);
            assert_eq!(
                worlds.len(),
                scenes::STEPPING.len(),
                "stepping_scenes and STEPPING list different scenes"
            );
            for (index, ((name, mut scene), (listed, _, room))) in
                worlds.into_iter().zip(scenes::STEPPING).enumerate()
            {
                assert_eq!(
                    name, listed,
                    "stepping_scenes and STEPPING are in different orders"
                );
                let mut guests = scenes::Guests::new(seed, room);
                let mut totals = NOTHING;
                let mut first_tick = None;
                let mut tick = 0u64;
                let mut counted_step = |world: &mut World| {
                    // Guests come and go between two steps, outside the window.
                    guests.between_steps(world);
                    // Only the call itself is inside the window. The result is looked at
                    // after it, because a panic message allocates.
                    let (result, counts) = watch(|| world.step());
                    result.expect("World::step failed on a valid world");
                    tick += 1;
                    if counts != [0, 0, 0] && first_tick.is_none() {
                        first_tick = Some(tick);
                    }
                    let part = usize::from(tick > WARM_UP_TICKS);
                    for k in 0..3 {
                        totals[part][k] += counts[k];
                    }
                };
                scenes::drive(
                    scene.as_mut(),
                    WARM_UP_TICKS + MEASURED_TICKS,
                    &mut counted_step,
                );
                assert_eq!(
                    guests.full_houses, planned[index],
                    "{name} at {rate} Hz, seed {seed:#x}: the guests did not follow the plan the models ran on"
                );
                assert_eq!(
                    totals, NOTHING,
                    "{name} at {rate} Hz, seed {seed:#x}: [allocations, frees, reallocations] inside step(), in the \
                     first {WARM_UP_TICKS} ticks of the world and in the {MEASURED_TICKS} after them, with up to \
                     {room} guest bodies coming and going between steps; the first at tick {first_tick:?}"
                );
            }
        }
    }
}
