//! AT-05-02, "two calls at once", the other half (gate item G5.2; `docs/spec/FFI.md` 5; finding
//! M1 of `docs/phases/phase-05/P05-gate-REVIEW.md`): `Busy` means that another call is using
//! **this same world**, and nothing else. `at_05_02_two_calls_at_once` of `p05_errors.rs` shows
//! that two calls on one world are told apart; here a world belongs to one thread, so no call
//! of that thread on it may ever be refused.
//!
//! Tolerance: none. One false refusal is a failure.

#[path = "support/p05.rs"]
mod p05;

use p05::abi::*;
use p05::child;
use std::sync::Barrier;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const THREADS: usize = 6;
/// The length of each part. The first fault this test is for was met about 100,000 times a second
/// in a release build.
const SECONDS: f64 = 1.5;

fn small() -> WorldDesc {
    WorldDesc {
        max_bodies: 1,
        max_shapes: 1,
        max_pairs: 1,
        ..world_desc(UNITY)
    }
}

/// What the calls answered.
#[derive(Debug, Default)]
struct Seen {
    /// On worlds that one thread alone knows of.
    worlds: AtomicU64,
    busy_step: AtomicU64,
    busy_destroy: AtomicU64,
    /// Any answer that no part of this test allows.
    other: AtomicU64,
    /// The second part only: calls whose handle was dead when it was looked at.
    dead: AtomicU64,
}

fn count(what: &AtomicU64) {
    what.fetch_add(1, Ordering::Relaxed);
}

/// Destroys a world and tries again while it is `Busy`, so that a false `Busy` does not also use
/// up the places.
fn end(world: u64, busy: impl Fn(), other: impl Fn()) {
    loop {
        // SAFETY: a handle may be any number.
        match unsafe { phys_world_destroy(world) } {
            OK => return,
            BUSY => busy(),
            _ => return other(),
        }
    }
}

/// Makes a world that nobody else knows of, steps it once and destroys it.
fn own_world(seen: &Seen) {
    let Ok(world) = try_world(&small()) else {
        return count(&seen.other);
    };
    count(&seen.worlds);
    match step(world).0 {
        OK => {}
        BUSY => count(&seen.busy_step),
        _ => count(&seen.other),
    }
    end(world, || count(&seen.busy_destroy), || count(&seen.other));
}

fn check(seen: &Seen, part: &str) {
    println!("AT-05-02, {part}: {seen:?}");
    let get = |n: &AtomicU64| n.load(Ordering::Relaxed);
    assert!(
        get(&seen.worlds) > 1_000,
        "N-oracle, {part}: too few worlds to show anything: {seen:?}"
    );
    assert_eq!(
        [&seen.busy_step, &seen.busy_destroy, &seen.other].map(get),
        [0; 3],
        "{part}: (Busy from a step, Busy from a destroy, any other refusal) on worlds that one \
         thread alone uses: {seen:?}"
    );
}

/// Runs `body` on every thread, again and again until the part is over.
fn on_all_threads(body: impl Fn(usize) + Sync) {
    let start = Barrier::new(THREADS);
    std::thread::scope(|scope| {
        for thread in 0..THREADS {
            let (start, body) = (&start, &body);
            scope.spawn(move || {
                start.wait();
                let ends = Instant::now() + Duration::from_secs_f64(SECONDS);
                while Instant::now() < ends {
                    body(thread);
                }
            });
        }
    });
}

fn worlds_of_their_own() {
    let seen = Seen::default();
    on_all_threads(|_| own_world(&seen));
    check(&seen, "worlds of their own");
}

/// One thread makes a world whose handle everybody knows, and destroys it while the others call
/// with that handle. At once it makes a world in the same place that nobody else knows of. A call
/// that began with the first handle ends while the second world lives: it must find no world,
/// and it must not be in the second one's way.
fn a_dead_handle_beside_a_living_world() {
    let seen = Seen::default();
    let known = AtomicU64::new(0);
    on_all_threads(|thread| {
        if thread > 0 {
            for _ in 0..100 {
                match step(known.load(Ordering::Relaxed)).0 {
                    OK | BUSY => {}
                    INVALID_HANDLE => count(&seen.dead),
                    _ => count(&seen.other),
                }
            }
            return;
        }
        let Ok(world) = try_world(&small()) else {
            return count(&seen.other);
        };
        known.store(world, Ordering::Relaxed);
        // Until somebody else has begun to use it, but not for ever.
        for _ in 0..200 {
            std::hint::spin_loop();
        }
        // `Busy` is right here: the others do use this world.
        end(world, || {}, || count(&seen.other));
        own_world(&seen);
    });
    assert!(
        seen.dead.load(Ordering::Relaxed) > 1_000,
        "N-oracle: too few calls with a dead handle: {seen:?}"
    );
    check(&seen, "a dead handle beside a living world");
}

// Catches: a search for a free place that takes the busy flag of a place in which another thread
// has just opened a world, so that the owner of that world is told `Busy` by its own first step
// (finding M1 of the gate review: about one false `Busy` for 40 worlds); a call with the handle of
// a destroyed world that does the same to the next world in its place; a place that two makers
// get.
// Negative checks (N-oracle): thousands of worlds are made in each part, and in the second part
// thousands of calls have a dead handle. N-mutation, in the fix run: the registry of the build run
// (commit 6bf0daa) fails. Today's with the search's half of that fault put back fails too (5 runs
// of 5). With only the dead handle's half put back it failed in 2 runs of 5: that fault needs two
// threads within a few nanoseconds of each other, so a pass is weak evidence against it alone.
// It runs in a child, because the worlds belong to the process and other tests of this file would
// share the 64 places.
#[test]
fn at_05_02_busy_only_from_the_same_world() {
    const NAME: &str = "at_05_02_busy_only_from_the_same_world";
    match child::part().as_deref() {
        Some("own") => {
            worlds_of_their_own();
            child::done();
            return;
        }
        Some("dead") => {
            a_dead_handle_beside_a_living_world();
            child::done();
            return;
        }
        Some(other) => panic!("no such part: {other}"),
        None => {}
    }
    let ended = ["own", "dead"].map(|part| child::run(NAME, part));
    for (part, ended) in ["own", "dead"].iter().zip(&ended) {
        println!("part {part}: {}", ended.told);
    }
    assert!(
        ended.iter().all(|e| e.finished),
        "a part did not get to its end:\n  {}\n  {}",
        ended[0].told,
        ended[1].told
    );
}
