//! A counting allocator for the test binaries of Phase 4 that must show "allocates
//! nothing" (gate item E6; AT-04-04).
//!
//! A binary that includes this file replaces the global allocator and counts every thread
//! but one: an allocation by any thread of the test or of the engine while the window is
//! open is counted. So such a binary holds one test, and nothing else runs in its process
//! while the test does. The file is not part of `support/p04.rs` for that reason: a test
//! binary takes it by name.
//!
//! **The thread that is not counted is the test harness's own.** It prints "has been
//! running for over 60 seconds" when a test takes that long, and it allocates to do so,
//! whatever the test is doing at that moment. Found in the plan fix run of 2026-12-15, on
//! a slow engine: 2 allocations, 2 frees and 1 reallocation "inside" a step that allocates
//! nothing (`docs/phases/phase-04/NOTES.md`). The harness's thread is told from the others
//! by one fact: it has allocated before the test body starts. What it does inside a window
//! is kept apart and can be printed (`of_the_harness`).
//!
//! It is the allocator of `p03_alloc.rs` with that one difference. That file is locked and
//! keeps its own copy, which counts the harness too.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

static WATCHING: AtomicBool = AtomicBool::new(false);
/// Set by `check_the_counter`, the first call of a test body.
static TEST_HAS_STARTED: AtomicBool = AtomicBool::new(false);
/// Allocations, frees and reallocations inside windows: of the counted threads, and of
/// the harness's thread.
static COUNTED: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
static HARNESS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// `[allocations, frees, reallocations]` of a window in which nothing was counted.
pub const NOTHING: [u64; 3] = [0; 3];

const ALLOCATION: usize = 0;
const FREE: usize = 1;
const REALLOCATION: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Thread {
    /// It has not allocated yet.
    New,
    /// Its first allocation came before the test body started.
    Harness,
    /// The test's own thread, and every thread whose first allocation came later.
    Counted,
}

thread_local! {
    // A constant with nothing to drop: reading it does not allocate.
    static THREAD: Cell<Thread> = const { Cell::new(Thread::New) };
}

/// The system allocator with counters in front of it. It counts only while `WATCHING` is
/// set, and it never allocates itself.
struct Counting;

fn note(what: usize) {
    // A thread that is ending may have no thread-local value any more: it is counted.
    let thread = THREAD.try_with(|thread| {
        if thread.get() == Thread::New {
            thread.set(if TEST_HAS_STARTED.load(Ordering::SeqCst) {
                Thread::Counted
            } else {
                Thread::Harness
            });
        }
        thread.get()
    });
    if WATCHING.load(Ordering::SeqCst) {
        let counters = match thread {
            Ok(Thread::Harness) => &HARNESS,
            _ => &COUNTED,
        };
        counters[what].fetch_add(1, Ordering::SeqCst);
    }
}

// SAFETY: every call is passed on unchanged to the system allocator, which upholds the
// contract of `GlobalAlloc`; the counters are atomics, the thread's mark is a constant
// thread-local without a destructor, and neither allocates.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note(ALLOCATION);
        // SAFETY: the caller's contract for `alloc` is the system allocator's.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note(ALLOCATION);
        // SAFETY: the caller's contract for `alloc_zeroed` is the system allocator's.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        note(FREE);
        // SAFETY: `ptr` came from this allocator, so from the system allocator, with `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note(REALLOCATION);
        // SAFETY: `ptr` came from the system allocator with `layout`; the caller upholds the rest.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn read(counters: &[AtomicU64; 3]) -> [u64; 3] {
    [0, 1, 2].map(|k: usize| counters[k].load(Ordering::SeqCst))
}

/// What the harness's thread did inside windows so far. Not counted, and worth printing.
pub fn of_the_harness() -> [u64; 3] {
    read(&HARNESS)
}

/// Runs `inside` with the counters on and returns what it added to them:
/// `[allocations, frees, reallocations]`.
pub fn watch<T>(inside: impl FnOnce() -> T) -> (T, [u64; 3]) {
    assert!(
        TEST_HAS_STARTED.load(Ordering::SeqCst),
        "a test calls check_the_counter first: before it, its own thread is not counted"
    );
    let before = read(&COUNTED);
    WATCHING.store(true, Ordering::SeqCst);
    let value = inside();
    WATCHING.store(false, Ordering::SeqCst);
    let after = read(&COUNTED);
    (value, [0, 1, 2].map(|k: usize| after[k] - before[k]))
}

/// What a helper thread has been told, and what it has answered.
const WAIT: u32 = 0;
const READY: u32 = 1;
const ALLOCATE: u32 = 2;
const DONE: u32 = 3;

fn wait_for(state: &AtomicU32, wanted: u32) {
    while state.load(Ordering::SeqCst) != wanted {
        std::thread::yield_now();
    }
}

/// A thread that allocates once, says it is ready, and on a word allocates and frees once
/// more.
fn helper(state: &'static AtomicU32) -> std::thread::JoinHandle<()> {
    let thread = std::thread::spawn(move || {
        drop(std::hint::black_box(Box::new(1u64)));
        state.store(READY, Ordering::SeqCst);
        wait_for(state, ALLOCATE);
        drop(std::hint::black_box(Box::new(2u64)));
        state.store(DONE, Ordering::SeqCst);
        // It ends outside the window, after the word of the test.
        wait_for(state, WAIT);
    });
    wait_for(state, READY);
    thread
}

/// What the counter sees of a helper's one allocation and one free.
fn seen_of(state: &'static AtomicU32, thread: std::thread::JoinHandle<()>) -> [u64; 3] {
    let ((), counts) = watch(|| {
        state.store(ALLOCATE, Ordering::SeqCst);
        wait_for(state, DONE);
    });
    state.store(WAIT, Ordering::SeqCst);
    thread.join().expect("a helper thread ends");
    counts
}

/// The first call of a test: from here on its thread, and every thread that starts later,
/// is counted.
///
/// The counter itself, before any world exists (N-oracle): one allocation, one free and
/// one reallocation inside a window are each counted, on the test's thread and on a thread
/// that started after the test did; nothing is counted when nothing allocates; and what a
/// thread does that was there before the test started is kept apart.
pub fn check_the_counter() {
    static EARLY: AtomicU32 = AtomicU32::new(WAIT);
    static LATE: AtomicU32 = AtomicU32::new(WAIT);
    let early = helper(&EARLY);
    TEST_HAS_STARTED.store(true, Ordering::SeqCst);
    THREAD.with(|thread| thread.set(Thread::Counted));
    let late = helper(&LATE);

    let apart = of_the_harness();
    assert_eq!(
        seen_of(&EARLY, early),
        NOTHING,
        "an allocation by a thread that was there before the test started is counted"
    );
    let apart_after = of_the_harness();
    assert!(
        apart_after[ALLOCATION] > apart[ALLOCATION] && apart_after[FREE] > apart[FREE],
        "what such a thread does is lost: {apart:?}, then {apart_after:?}"
    );
    assert_eq!(
        seen_of(&LATE, late),
        [1, 1, 0],
        "N-oracle: an allocation and a free by a thread that the test or the engine \
         started are not counted"
    );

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
