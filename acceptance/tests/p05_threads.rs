//! AT-05-02, "two calls at once", the other half (gate item G5.2; `docs/spec/FFI.md` 5; finding
//! M1 of `docs/phases/phase-05/P05-gate-REVIEW.md`): `Busy` means that another call is using
//! **this same world**, and nothing else. `at_05_02_two_calls_at_once` of `p05_errors.rs` shows
//! that two calls on one world are told apart; here every world belongs to one thread, so no call
//! on it may ever be refused.
//!
//! Tolerance: none. One false refusal is a failure.

#[path = "support/p05.rs"]
mod p05;

use p05::abi::*;
use p05::child;
use std::sync::Barrier;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Threads that make worlds. More than the cores of a small CI machine is no harm.
const THREADS: usize = 6;
/// The length of each part. The fault this test is for was met about 100,000 times a second in a
/// release build.
const SECONDS: f64 = 1.5;

fn small() -> WorldDesc {
    WorldDesc {
        max_bodies: 1,
        max_shapes: 1,
        max_pairs: 1,
        ..world_desc(UNITY)
    }
}

/// What the calls on worlds that nobody else uses answered.
#[derive(Debug, Default)]
struct Seen {
    worlds: AtomicU64,
    busy_step: AtomicU64,
    busy_destroy: AtomicU64,
    other: AtomicU64,
    /// Calls with a dead handle (the second part only), and those not told `InvalidHandle`.
    dead: AtomicU64,
    dead_wrong: AtomicU64,
}

fn count(what: &AtomicU64) {
    what.fetch_add(1, Ordering::Relaxed);
}

/// Makes a world, steps it once and destroys it, over and over. A refusal is counted and, for the
/// destroy, tried again, so that a false `Busy` does not also use up the places.
fn own_worlds(seen: &Seen, ends: Instant, mut gone: impl FnMut(u64)) {
    let desc = small();
    while Instant::now() < ends {
        let world = match try_world(&desc) {
            Ok(world) => world,
            Err(_) => {
                count(&seen.other);
                continue;
            }
        };
        count(&seen.worlds);
        match step(world).0 {
            OK => {}
            BUSY => count(&seen.busy_step),
            _ => count(&seen.other),
        }
        loop {
            // SAFETY: a handle may be any number.
            match unsafe { phys_world_destroy(world) } {
                OK => break,
                BUSY => count(&seen.busy_destroy),
                _ => {
                    count(&seen.other);
                    break;
                }
            }
        }
        gone(world);
    }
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
    assert_eq!(
        get(&seen.dead_wrong),
        0,
        "{part}: a dead handle that was not InvalidHandle: {seen:?}"
    );
}

fn threads_with_worlds_of_their_own() {
    let seen = Seen::default();
    let start = Barrier::new(THREADS);
    std::thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| {
                start.wait();
                own_worlds(
                    &seen,
                    Instant::now() + Duration::from_secs_f64(SECONDS),
                    |_| {},
                );
            });
        }
    });
    check(&seen, "worlds of their own");
}

/// Two threads as above; the others call with the handle of the world that was destroyed last. In
/// its place the next world is made at the same moment.
fn dead_handles_beside_living_worlds() {
    let seen = Seen::default();
    let last = AtomicU64::new(0);
    let start = Barrier::new(THREADS);
    std::thread::scope(|scope| {
        for thread in 0..THREADS {
            let (seen, last, start) = (&seen, &last, &start);
            scope.spawn(move || {
                start.wait();
                let ends = Instant::now() + Duration::from_secs_f64(SECONDS);
                if thread < 2 {
                    own_worlds(seen, ends, |world| last.store(world, Ordering::Relaxed));
                    return;
                }
                while Instant::now() < ends {
                    let world = last.load(Ordering::Relaxed);
                    if world == 0 {
                        continue;
                    }
                    count(&seen.dead);
                    if step(world).0 != INVALID_HANDLE {
                        count(&seen.dead_wrong);
                    }
                }
            });
        }
    });
    assert!(
        seen.dead.load(Ordering::Relaxed) > 1_000,
        "N-oracle: too few calls with a dead handle: {seen:?}"
    );
    check(&seen, "dead handles beside living worlds");
}

// Catches: a search for a free place that takes the busy flag of a place in which another thread
// has just opened a world, so that the owner of that world is told `Busy` by its own first step
// (finding M1 of the gate review: about one false `Busy` for 40 worlds); a call with the handle of a destroyed
// world that does the same to the next world in its place; a place that two makers get.
// Negative checks (N-oracle): thousands of worlds are made in each part, and in the second part
// thousands of calls with a dead handle. N-mutation: the registry of the build run (commit
// 6bf0daa) fails both parts.
// It runs in a child, because the worlds belong to the process and other tests of this file would
// share the 64 places.
#[test]
fn at_05_02_busy_only_from_the_same_world() {
    const NAME: &str = "at_05_02_busy_only_from_the_same_world";
    match child::part().as_deref() {
        Some("own") => {
            threads_with_worlds_of_their_own();
            child::done();
            return;
        }
        Some("dead") => {
            dead_handles_beside_living_worlds();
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
