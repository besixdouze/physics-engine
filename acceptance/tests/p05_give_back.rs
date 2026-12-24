//! AT-05-05, the calls that take no memory, and the memory of a world that is destroyed (finding
//! m3 of `docs/phases/phase-05/P05-gate-REVIEW.md`; `docs/spec/FFI.md` 4: "Allocation happens only
//! in create, register and `reserve` calls"; `docs/phases/phase-05/PLAN.md` section 7).
//!
//! In a Rust program a failed allocation that nobody handles ends the process, so each test runs
//! in a child of its own.
//!
//! Tolerance: none.
//!
//! **What no test here can show.** `phys_world_create` and `phys_world_destroy` have a guard of
//! their own against panics. No input is known that makes either of them panic, and there is no
//! call that asks for it (`phys_debug_force_panic` needs a living world and goes through the
//! guard of the other calls). So a library without those two guards passes every test
//! (`PLAN.md` section 0.4). It is a known limit, held by reading only.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p05.rs"]
mod p05;
#[path = "support/p05_refusing.rs"]
mod refusing;

use p03::rng::{Rng, seeds};
use p05::abi::*;
use p05::child;
use refusing::{Refuse, Seen, window};

const CASES: usize = 100;
/// Every request is refused.
const ALL: Refuse = Refuse {
    from: 0,
    only: false,
    above: usize::MAX,
};
/// Every request is granted, and counted.
const NONE: Refuse = Refuse {
    from: u64::MAX,
    only: false,
    above: usize::MAX,
};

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

fn drawn(rng: &mut Rng, case: usize) -> WorldDesc {
    WorldDesc {
        max_bodies: rng.int(4, 64) as u32,
        max_shapes: rng.int(4, 64) as u32,
        max_pairs: 256,
        ..world_desc([UNITY, ENGINE][case % 2])
    }
}

/// One call while the system gives no memory at all: it succeeds, because it asks for none.
fn takes_none(at: &str, name: &str, call: impl FnOnce() -> u32) {
    let (status, seen) = window(ALL, call);
    assert_eq!(
        (status, seen.asked),
        (OK, 0),
        "{at}: {name} without memory: (status, requests)"
    );
}

fn calls_that_take_no_memory() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x4505);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let w = world(&drawn(&mut rng, case));
            let b = [0; 4].map(|_: i32| body(w, &body_desc()));
            let s = b.map(|b| shape(w, b, &shape_desc()));
            for _ in 0..rng.int(0, 3) {
                steps(w, 1);
            }
            // A failed call first, so that the last error has something to copy.
            // SAFETY: a handle may be any number.
            assert_eq!(unsafe { phys_body_destroy(w, 0) }, INVALID_HANDLE);
            let (mut hash, mut count) = (0u64, 0u32);
            let (mut detail, mut report) = (error_detail(), step_report());
            let mut out = [NO_STATE; 4];
            let numbers = [0.5f32; 3];
            // SAFETY, for every call below: each pointer is to a living value of the declared
            // type, and a handle may be any number.
            takes_none(&at, "phys_world_state_hash", || unsafe {
                phys_world_state_hash(w, &mut hash)
            });
            takes_none(&at, "phys_world_last_error", || unsafe {
                phys_world_last_error(w, &mut detail)
            });
            takes_none(&at, "phys_bodies_copy_states", || unsafe {
                phys_bodies_copy_states(w, out.as_mut_ptr(), 4, 64, &mut count)
            });
            takes_none(&at, "phys_body_set_mass", || unsafe {
                phys_body_set_mass(w, b[0], 3.0)
            });
            takes_none(&at, "phys_body_apply_impulse", || unsafe {
                phys_body_apply_impulse(w, b[0], numbers.as_ptr(), numbers.as_ptr())
            });
            takes_none(&at, "phys_world_step", || unsafe {
                phys_world_step(w, &mut report)
            });
            takes_none(&at, "phys_shape_destroy", || unsafe {
                phys_shape_destroy(w, s[1])
            });
            takes_none(&at, "phys_body_destroy", || unsafe {
                phys_body_destroy(w, b[2])
            });
            assert_eq!((detail.status, count), (INVALID_HANDLE, 4), "{at}");
            // The calls did what they are for.
            assert_eq!(states(w).len(), 3, "{at}: a body was destroyed");
            // SAFETY: a handle may be any number.
            let again = unsafe { phys_shape_destroy(w, s[1]) };
            assert_eq!(again, INVALID_HANDLE, "{at}: a shape was destroyed");
            takes_none(&at, "phys_world_destroy", || unsafe {
                phys_world_destroy(w)
            });
        }
    }
}

// Catches: a small allocation, a `Box` or a `Vec` of a few bytes, in a call that is said to take
// none: with the system out of memory it ends the host's process (the gate review put one into
// four of these calls, one at a time, and every locked test passed).
// Negative checks (N-oracle): the allocator refuses what it is told to; the destroyed things are
// gone, so the calls were made.
#[test]
fn at_05_05_calls_that_take_no_memory() {
    in_a_child(
        "at_05_05_calls_that_take_no_memory",
        calls_that_take_no_memory,
    );
}

/// The life of one world, whole: made, filled, stepped, and destroyed if `end` says so.
fn a_life(desc: &WorldDesc, churn: usize, end: bool) -> u64 {
    let mut out = 0u64;
    let (mut report, mut last) = (step_report(), 0u64);
    // SAFETY: each pointer is to a living value of the declared type, and a handle may be any
    // number. Nothing here but the library asks for memory.
    unsafe {
        assert_eq!(phys_world_create(VERSION, desc, &mut out), OK);
        for k in 0..churn {
            assert_eq!(phys_body_create(out, &body_desc(), &mut last), OK);
            let mut s = 0u64;
            assert_eq!(phys_shape_create(out, last, &shape_desc(), &mut s), OK);
            assert_eq!(phys_world_step(out, &mut report), OK);
            if k % 2 == 0 {
                assert_eq!(phys_body_destroy(out, last), OK);
            }
        }
        if end {
            assert_eq!(phys_world_destroy(out), OK);
        }
    }
    out
}

fn memory_comes_back() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x5505);
        for case in 0..CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let desc = drawn(&mut rng, case);
            let churn = rng.int(0, 4) as usize;
            let (_, seen): (u64, Seen) = window(NONE, || a_life(&desc, churn, true));
            assert_eq!(
                seen.kept, 0,
                "{at}: bytes of a destroyed world that were not given back ({seen:?})"
            );
            assert!(seen.asked > 0, "N-oracle, {at}: a world takes memory");
            // N-oracle: a world that lives does keep some, and its end gives back exactly that.
            let (living, taken) = window(NONE, || a_life(&desc, churn, false));
            assert!(taken.kept > 0, "N-oracle, {at}: {taken:?}");
            let (_, given) = window(NONE, || destroy(living));
            assert_eq!(given.kept, -taken.kept, "{at}: {taken:?}, {given:?}");
        }
    }
}

// Catches: a world whose handle is dead and whose memory is not given back (the gate review's
// library that forgot the world passed every locked test): a host that makes a world for each
// level then grows until it dies.
// Negative check (N-oracle): a living world keeps memory, and the same count sees it.
#[test]
fn at_05_05_a_destroyed_world_gives_its_memory_back() {
    in_a_child(
        "at_05_05_a_destroyed_world_gives_its_memory_back",
        memory_comes_back,
    );
}
