//! AT-03-10: no heap allocation in `World::step()` (gate item E6).
//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 3.
//!
//! This file is a test binary of its own with one test in it, because it replaces the
//! global allocator and counts for the whole process: an allocation by any thread while a
//! step runs is counted, so a worker thread of a later phase cannot hide one. Nothing else
//! runs in this process while the test does.
//!
//! Tolerance: none. "Reason: the requirement is zero (BRIEF section 8)."

#[path = "support/p03.rs"]
mod p03;

use p03::rng::seeds;
use p03::scenes;
use phys_world::World;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// AT-03-10: "10 warm-up ticks, then 1,000 measured".
const WARM_UP_TICKS: u64 = 10;
const MEASURED_TICKS: u64 = 1000;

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

// Catches: a hidden `Vec` growth, a temporary `Vec`, `Box` or `String` made inside a step,
// scratch buffers that are freed and made again every tick, and work that a create or a
// destroy between ticks leaves for the next step to allocate.
// Negative check (N-oracle): a step wrapper that allocates once must be counted.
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

    for seed in seeds() {
        for rate in scenes::DEFAULT_RATES_HZ {
            for (name, mut scene) in scenes::stepping_scenes(seed, rate) {
                scenes::drive(scene.as_mut(), WARM_UP_TICKS, &mut scenes::plain_step);
                let mut total = [0u64; 3];
                let mut worst_tick = None;
                let mut tick = 0u64;
                let mut counted_step = |world: &mut World| {
                    // Only the call itself is inside the window. The result is looked at
                    // after it, because a panic message allocates.
                    let (result, counts) = watch(|| world.step());
                    result.expect("World::step failed on a valid world");
                    tick += 1;
                    if counts != [0, 0, 0] && worst_tick.is_none() {
                        worst_tick = Some(tick);
                    }
                    for k in 0..3 {
                        total[k] += counts[k];
                    }
                };
                scenes::drive(scene.as_mut(), MEASURED_TICKS, &mut counted_step);
                assert_eq!(
                    total,
                    [0, 0, 0],
                    "{name} at {rate} Hz, seed {seed:#x}: [allocations, frees, reallocations] inside step() over \
                     {MEASURED_TICKS} ticks after {WARM_UP_TICKS} warm-up ticks; the first at measured tick {worst_tick:?}"
                );
            }
        }
    }
}
