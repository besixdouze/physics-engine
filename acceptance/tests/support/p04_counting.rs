//! A counting allocator for the test binaries of Phase 4 that must show "allocates
//! nothing" (gate item E6; AT-04-04).
//!
//! A binary that includes this file replaces the global allocator and counts for the whole
//! process: an allocation by any thread while the window is open is counted. So such a
//! binary holds one test, and nothing else runs in its process while the test does. The
//! file is not part of `support/p04.rs` for that reason: a test binary takes it by name.
//!
//! It is the allocator of `p03_alloc.rs`. That file is locked and keeps its own copy.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static WATCHING: AtomicBool = AtomicBool::new(false);
static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
static FREES: AtomicU64 = AtomicU64::new(0);
static REALLOCATIONS: AtomicU64 = AtomicU64::new(0);

/// `[allocations, frees, reallocations]` of a window in which nothing was counted.
pub const NOTHING: [u64; 3] = [0; 3];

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

fn counted() -> [u64; 3] {
    [
        ALLOCATIONS.load(Ordering::SeqCst),
        FREES.load(Ordering::SeqCst),
        REALLOCATIONS.load(Ordering::SeqCst),
    ]
}

/// Runs `inside` with the counters on and returns what it added to them:
/// `[allocations, frees, reallocations]`.
pub fn watch<T>(inside: impl FnOnce() -> T) -> (T, [u64; 3]) {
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

/// The counter itself, before any world exists (N-oracle): one allocation, one free and
/// one reallocation inside a window are each counted, and nothing is counted when nothing
/// allocates.
pub fn check_the_counter() {
    let (kept, counts) = watch(|| std::hint::black_box(Box::new(7u64)));
    assert_eq!(
        counts,
        [1, 0, 0],
        "N-oracle: a wrapper that allocates once is not counted as one allocation"
    );
    drop(kept);
    let ((), counts) = watch(|| drop(std::hint::black_box(vec![1u8, 2, 3])));
    assert_eq!(
        counts,
        [1, 1, 0],
        "N-oracle: an allocation and its free are not counted as one each"
    );
    let mut buffer: Vec<u64> = Vec::with_capacity(1);
    buffer.push(1);
    let ((), counts) = watch(|| std::hint::black_box(&mut buffer).push(2));
    assert_eq!(
        counts,
        [0, 0, 1],
        "N-oracle: a growing buffer is not counted as one reallocation"
    );
    let (sum, counts) = watch(|| std::hint::black_box(buffer.iter().sum::<u64>()));
    assert_eq!(
        (sum, counts),
        (3, NOTHING),
        "the counter counts when nothing allocates"
    );
}
