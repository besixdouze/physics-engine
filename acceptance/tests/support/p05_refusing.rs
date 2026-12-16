//! An allocator that says no, for AT-05-05: a system without memory, made on purpose and at a
//! chosen moment, without using up the memory of the computer.
//!
//! A binary that includes this file replaces the global allocator. It refuses only inside
//! `window`, and only for the thread that opened it, so the test harness and tests on other
//! threads are not touched. `support/p05.rs` does not include it: a test binary takes it by
//! name.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// What a window refuses.
#[derive(Clone, Copy, Debug)]
pub struct Refuse {
    /// The first request that is refused, counted from 0.
    pub from: u64,
    /// Only that one, and not the ones after it. A program that goes on after a refusal as
    /// if it had got the memory is caught by one of the two.
    pub only: bool,
    /// And every request for more bytes than this.
    pub above: usize,
}

/// What happened in a window.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seen {
    /// Requests for memory, the refused ones included.
    pub asked: u64,
    pub refused: u64,
    /// Bytes taken and not given back.
    pub kept: i64,
}

#[derive(Clone, Copy)]
struct State {
    refuse: Option<Refuse>,
    seen: Seen,
}

thread_local! {
    // A constant with nothing to drop: reading it does not allocate.
    static STATE: Cell<State> = const {
        Cell::new(State {
            refuse: None,
            seen: Seen { asked: 0, refused: 0, kept: 0 },
        })
    };
}

struct Refusing;

/// Whether this request for `bytes` is granted. Outside a window every one is.
fn granted(bytes: usize) -> bool {
    STATE
        .try_with(|cell| {
            let mut state = cell.get();
            let Some(refuse) = state.refuse else {
                return true;
            };
            let number = state.seen.asked;
            let chosen = if refuse.only {
                number == refuse.from
            } else {
                number >= refuse.from
            };
            let no = chosen || bytes > refuse.above;
            state.seen.asked += 1;
            state.seen.refused += u64::from(no);
            cell.set(state);
            !no
        })
        .unwrap_or(true)
}

fn balance(bytes: i64) {
    let _ = STATE.try_with(|cell| {
        let mut state = cell.get();
        if state.refuse.is_some() {
            state.seen.kept += bytes;
            cell.set(state);
        }
    });
}

// SAFETY: every granted call is passed on unchanged to the system allocator; a refused one
// returns null, which the contract of `GlobalAlloc` allows ("exhausted memory"). The state is
// a constant thread-local without a destructor, so nothing here allocates.
unsafe impl GlobalAlloc for Refusing {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !granted(layout.size()) {
            return std::ptr::null_mut();
        }
        // SAFETY: the caller's contract for `alloc` is the system allocator's.
        let at = unsafe { System.alloc(layout) };
        if !at.is_null() {
            balance(layout.size() as i64);
        }
        at
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if !granted(layout.size()) {
            return std::ptr::null_mut();
        }
        // SAFETY: the caller's contract for `alloc_zeroed` is the system allocator's.
        let at = unsafe { System.alloc_zeroed(layout) };
        if !at.is_null() {
            balance(layout.size() as i64);
        }
        at
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        balance(-(layout.size() as i64));
        // SAFETY: `ptr` came from this allocator, so from the system allocator, with `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if !granted(new_size) {
            return std::ptr::null_mut();
        }
        // SAFETY: `ptr` came from the system allocator with `layout`; the caller upholds the rest.
        let at = unsafe { System.realloc(ptr, layout, new_size) };
        if !at.is_null() {
            balance(new_size as i64 - layout.size() as i64);
        }
        at
    }
}

#[global_allocator]
static GLOBAL: Refusing = Refusing;

/// Runs `inside` while this thread's requests for memory are refused as `refuse` says.
pub fn window<T>(refuse: Refuse, inside: impl FnOnce() -> T) -> (T, Seen) {
    let opened = State {
        refuse: Some(refuse),
        seen: Seen::default(),
    };
    STATE.with(|cell| cell.set(opened));
    let value = inside();
    let closed = STATE.with(|cell| {
        cell.replace(State {
            refuse: None,
            ..opened
        })
    });
    (value, closed.seen)
}

/// N-oracle: the window refuses what it says, and nothing outside it.
pub fn check_the_allocator() {
    let refuse = |from, only, above| Refuse { from, only, above };
    let try_three = || {
        [10usize, 100, 1000].map(|bytes| {
            let mut v: Vec<u8> = Vec::new();
            let got = v.try_reserve_exact(bytes).is_ok();
            std::hint::black_box(&mut v);
            got
        })
    };
    for (rule, want) in [
        (refuse(0, false, usize::MAX), [false, false, false]),
        (refuse(1, false, usize::MAX), [true, false, false]),
        (refuse(1, true, usize::MAX), [true, false, true]),
        (refuse(9, false, 100), [true, true, false]),
        (refuse(9, false, usize::MAX), [true, true, true]),
    ] {
        let (got, seen) = window(rule, try_three);
        assert_eq!(got, want, "N-oracle: {rule:?}");
        let refused = want.iter().filter(|&&ok| !ok).count() as u64;
        assert_eq!(
            (seen.asked, seen.refused, seen.kept),
            (3, refused, 0),
            "N-oracle: {rule:?}"
        );
        assert_eq!(try_three(), [true; 3], "outside the window");
    }
    let (kept, seen) = window(refuse(9, false, usize::MAX), || vec![7u8; 64]);
    assert_eq!(
        seen.kept, 64,
        "N-oracle: memory that is kept is not counted"
    );
    drop(std::hint::black_box(kept));
}
