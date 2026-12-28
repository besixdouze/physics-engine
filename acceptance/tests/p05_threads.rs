//! AT-05-02, "two calls at once", the other half (gate item G5.2; `docs/spec/FFI.md` 5; finding
//! M1 of `docs/phases/phase-05/P05-gate-REVIEW.md` and finding m-f of `P05-gate-REVIEW-2.md`):
//! `Busy` means that another call is using **this same world**, and nothing else.
//! `at_05_02_two_calls_at_once` of `p05_errors.rs` shows that two calls on one world are told
//! apart; here a world belongs to one thread, so no call of that thread on it may ever be refused.
//!
//! Two tests, for two questions:
//! - `at_05_02_every_order_of_calls`: is the rule right? The registry of the library, the same
//!   code, runs under two or three scripted threads in every order there is
//!   (`support/p05_orders.rs`). A fault in the rule shows on every machine, every time.
//! - `at_05_02_busy_only_from_the_same_world`: does the library keep it with real threads,
//!   through its C interface? Here a fault shows or not as the threads happen to meet. A pass is
//!   weak evidence; a failure is a fault.
//!
//! Neither reads the clock, and neither passes or fails by the number of processors: every loop
//! ends after a number of calls that is written here.
//!
//! Tolerance: none. One false refusal is a failure.

#[path = "support/p05.rs"]
mod p05;
#[path = "support/p05_orders.rs"]
mod p05_orders;

use p05::abi::*;
use p05::child;
use p05_orders::{Orders, Watched, every_order};
use phys_ffi::convert::Convention;
use phys_ffi::registry::{Refused, Registry, Word};
use phys_world::{World, WorldConfig};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Barrier, Mutex, MutexGuard, PoisonError};

// ---------------------------------------------------------------- what is judged

/// A table of worlds. The library's registry is one; the others are wrong on purpose.
trait Table: Sync {
    /// A new world, as `phys_world_create` makes it. `entered` is told the place as soon as the
    /// maker has it. None: no place is free.
    fn make(&self, entered: &dyn Fn(usize)) -> Option<u64>;
    /// One call on a world. `entered` is run as soon as the call has the world.
    fn call(&self, world: u64, entered: &dyn Fn()) -> Result<(), Refused>;
    /// Ends a world, as `phys_world_destroy` does.
    fn end(&self, world: u64, entered: &dyn Fn()) -> Result<(), Refused>;
}

// SAFETY: one number behind a lock, so every thread sees the same one, each call is one step, and
// who finds a number has seen all that was done before it was written.
unsafe impl Word for Watched {
    fn swap_if(&self, from: u64, to: u64) -> Result<(), u64> {
        Watched::swap_if(self, from, to)
    }

    fn put(&self, to: u64) {
        Watched::put(self, to);
    }
}

impl Table for Registry<Watched> {
    fn make(&self, entered: &dyn Fn(usize)) -> Option<u64> {
        let mut held = self.hold_free()?;
        entered(held.index());
        let mut config = WorldConfig::default();
        config.capacities.bodies = 1;
        config.capacities.shapes = 1;
        config.capacities.assets = 0;
        config.capacities.pairs = 1;
        let world = World::new(&config).expect("a small world");
        let handle = held.open(world, Convention::Unity);
        drop(held);
        Some(handle)
    }

    fn call(&self, world: u64, entered: &dyn Fn()) -> Result<(), Refused> {
        let held = self.hold(world)?;
        entered();
        drop(held);
        Ok(())
    }

    fn end(&self, world: u64, entered: &dyn Fn()) -> Result<(), Refused> {
        let mut held = self.hold(world)?;
        entered();
        let gone = held.close();
        drop(held);
        assert!(gone.is_some(), "a living world is in its place");
        Ok(())
    }
}

/// The rule written a second time, with either half of finding M1 put back. A place's number is
/// the start of its world times two, plus 1 while somebody uses it.
///
/// Each half of the fault is the same mistake: to look at whose the place is, and to take the flag
/// afterwards, of whoever has the place by then.
struct Model {
    places: [Watched; 4],
    /// The start of the next world of each place. Only who has the place's flag touches it.
    next: [AtomicU64; 4],
    search_looks_first: bool,
    call_looks_first: bool,
}

impl Model {
    fn new(search_looks_first: bool, call_looks_first: bool) -> Model {
        Model {
            places: Default::default(),
            next: std::array::from_fn(|_| AtomicU64::new(1)),
            search_looks_first,
            call_looks_first,
        }
    }

    /// The flag of the place, if the world `start` lives there (0: none).
    fn take(&self, place: usize, start: u64, looks_first: bool) -> Result<(), Refused> {
        let number = &self.places[place];
        let refused = |is: u64| match is / 2 == start {
            true => Refused::Busy,
            false => Refused::NoSuchWorld,
        };
        if !looks_first {
            return number.swap_if(2 * start, 2 * start + 1).map_err(refused);
        }
        let first = number.look();
        if first / 2 != start {
            return Err(Refused::NoSuchWorld);
        }
        // The fault: whoever lives here by now, the flag is taken, and only then comes the look
        // that finds a stranger.
        let now = number.look() & !1;
        number.swap_if(now, now + 1).map_err(|_| Refused::Busy)?;
        if now / 2 != start {
            number.put(now);
            return Err(Refused::NoSuchWorld);
        }
        Ok(())
    }

    fn parts(world: u64) -> (usize, u64) {
        ((world % 4) as usize, world / 4)
    }
}

impl Table for Model {
    fn make(&self, entered: &dyn Fn(usize)) -> Option<u64> {
        let place = (0..self.places.len())
            .find(|&place| self.take(place, 0, self.search_looks_first).is_ok())?;
        entered(place);
        let start = self.next[place].fetch_add(1, Ordering::Relaxed);
        self.places[place].put(2 * start);
        Some(4 * start + place as u64)
    }

    fn call(&self, world: u64, entered: &dyn Fn()) -> Result<(), Refused> {
        let (place, start) = Model::parts(world);
        self.take(place, start, self.call_looks_first)?;
        entered();
        self.places[place].put(2 * start);
        Ok(())
    }

    fn end(&self, world: u64, entered: &dyn Fn()) -> Result<(), Refused> {
        let (place, start) = Model::parts(world);
        self.take(place, start, self.call_looks_first)?;
        entered();
        self.places[place].put(0);
        Ok(())
    }
}

// ---------------------------------------------------------------- the rule

/// What a world is at a moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Is {
    Free,
    /// A call has it.
    Used,
    Dead,
}

/// What the calls of one run were told, or of all runs together.
#[derive(Clone, Copy, Debug, Default)]
struct Told {
    calls: u64,
    done: u64,
    busy: u64,
    dead: u64,
    /// Of `dead`: another world lived in the place.
    dead_beside: u64,
    /// Worlds that were made in a place other than the first, because that was not free.
    elsewhere: u64,
}

#[derive(Debug, Default)]
struct Book {
    /// For each world its place and everything it was, one after the other.
    worlds: BTreeMap<u64, (usize, Vec<Is>)>,
    /// The places in which a world is being made.
    making: Vec<usize>,
    told: Told,
    wrong: Vec<String>,
}

impl Book {
    fn lives_in(&self, place: usize) -> bool {
        self.worlds
            .values()
            .any(|(at, was)| *at == place && was.last() != Some(&Is::Dead))
    }
}

/// What one run shares: the table, a world that every script knows, and the book. The book is
/// written in the same turn as the touch that made it true, so it is never behind.
struct Run<T> {
    table: T,
    known: u64,
    book: Mutex<Book>,
}

impl<T: Table> Run<T> {
    /// `lives`: the world that everybody knows is still there when the scripts begin.
    fn new(table: T, lives: bool) -> Run<T> {
        let mut run = Run {
            table,
            known: 0,
            book: Mutex::default(),
        };
        run.known = run.make().expect("the first world");
        if !lives {
            assert!(run.ask(run.known, true), "nobody uses the first world");
        }
        run.book().told = Told::default();
        run
    }

    fn book(&self) -> MutexGuard<'_, Book> {
        self.book.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A new world. Rules: there is a place for it, no other world is in that place and no other
    /// is being made there; no handle comes twice.
    fn make(&self) -> Option<u64> {
        let at = AtomicU64::new(u64::MAX);
        let world = self.table.make(&|place| {
            at.store(place as u64, Ordering::Relaxed);
            let mut book = self.book();
            if book.making.contains(&place) || book.lives_in(place) {
                book.wrong
                    .push(format!("place {place} was given to a second world"));
            }
            book.making.push(place);
        });
        let place = at.into_inner() as usize;
        let mut book = self.book();
        book.told.calls += 1;
        let Some(world) = world else {
            book.wrong.push("no place for a world".to_owned());
            return None;
        };
        book.told.elsewhere += u64::from(place > 0);
        book.making.retain(|p| *p != place);
        if book.worlds.insert(world, (place, vec![Is::Free])).is_some() {
            book.wrong.push(format!("the handle {world:#x} came twice"));
        }
        Some(world)
    }

    /// A call on a world, or its end. The rule: the answer says what the world was at some moment
    /// of the call: free, used by another call, or dead. And who gets it is alone with it.
    fn ask(&self, world: u64, ends: bool) -> bool {
        let began = self.book().worlds[&world].1.len() - 1;
        let entered = || {
            let mut book = self.book();
            let was = &mut book.worlds.get_mut(&world).expect("a world of this run").1;
            let before = was.last().copied();
            was.push(Is::Used);
            if before != Some(Is::Free) {
                book.wrong
                    .push(format!("{world:#x} was given to a call while {before:?}"));
            }
        };
        let answer = match ends {
            true => self.table.end(world, &entered),
            false => self.table.call(world, &entered),
        };
        let mut book = self.book();
        book.told.calls += 1;
        let (place, was) = book.worlds.get_mut(&world).expect("a world of this run");
        let (place, meanwhile) = (*place, was[began..].to_vec());
        match answer {
            Ok(()) => {
                was.push(if ends { Is::Dead } else { Is::Free });
                book.told.done += 1;
            }
            Err(Refused::Busy) => {
                book.told.busy += 1;
                if !meanwhile.contains(&Is::Used) {
                    book.wrong.push(format!(
                        "{world:#x} is said to be busy, and it was {meanwhile:?} all the time"
                    ));
                }
            }
            Err(Refused::NoSuchWorld) => {
                book.told.dead += 1;
                book.told.dead_beside += u64::from(book.lives_in(place));
                if !meanwhile.contains(&Is::Dead) {
                    book.wrong.push(format!(
                        "{world:#x} is said to be dead, and it was {meanwhile:?} all the time"
                    ));
                }
            }
        }
        answer.is_ok()
    }
}

// ---------------------------------------------------------------- the scripts

/// A world of the thread's own: made, used, ended.
fn own<T: Table>(run: &Run<T>) {
    if let Some(world) = run.make() {
        run.ask(world, false);
        run.ask(world, true);
    }
}

/// As `own`, without the end.
fn make_and_call<T: Table>(run: &Run<T>) {
    if let Some(world) = run.make() {
        run.ask(world, false);
    }
}

/// Ends the world that everybody knows, in three tries at most: in some orders whoever uses it
/// never gets its turn.
fn end_known<T: Table>(run: &Run<T>) -> bool {
    (0..3).any(|_| run.ask(run.known, true))
}

/// Ends the world that everybody knows. The next world, of its own, gets the same place.
fn replace<T: Table>(run: &Run<T>) {
    if end_known(run) {
        own(run);
    }
}

/// As `replace`, without the end of its own world.
fn replace_and_call<T: Table>(run: &Run<T>) {
    if end_known(run) {
        make_and_call(run);
    }
}

/// Two calls with the handle that everybody knows, dead or alive.
fn call_twice<T: Table>(run: &Run<T>) {
    run.ask(run.known, false);
    run.ask(run.known, false);
}

fn call_once<T: Table>(run: &Run<T>) {
    run.ask(run.known, false);
}

/// All that came out of one list of scripts.
#[derive(Debug, Default)]
struct Found {
    orders: Orders,
    told: Told,
    /// What was wrong in the last of these orders. Nothing comes after the first that is wrong.
    wrong: Option<String>,
}

fn go_through<T: Table>(table: impl Fn() -> T, lives: bool, scripts: &[fn(&Run<T>)]) -> Found {
    let mut found = Found::default();
    found.orders = every_order(
        scripts,
        || Run::new(table(), lives),
        |run, panicked| {
            let mut book = run.book();
            if let Some(text) = panicked {
                book.wrong.push(format!("a script panicked: {text}"));
            }
            let (all, one) = (&mut found.told, book.told);
            all.calls += one.calls;
            all.done += one.done;
            all.busy += one.busy;
            all.dead += one.dead;
            all.dead_beside += one.dead_beside;
            all.elsewhere += one.elsewhere;
            if !book.wrong.is_empty() {
                found.wrong = Some(book.wrong.join("; "));
            }
            found.wrong.is_none()
        },
    );
    found
}

/// The two shortest lists, one for each half of finding M1.
fn short_lists<T: Table>(table: impl Fn() -> T) -> [(&'static str, Found); 2] {
    [
        (
            "two makers, short",
            go_through(&table, false, &[make_and_call, make_and_call]),
        ),
        (
            "a dead handle, short",
            go_through(&table, true, &[replace_and_call, call_once]),
        ),
    ]
}

fn long_lists<T: Table>(table: impl Fn() -> T) -> [(&'static str, Found); 4] {
    [
        ("two makers", go_through(&table, false, &[own, own])),
        (
            "a dead handle",
            go_through(&table, true, &[replace, call_twice]),
        ),
        (
            "two callers",
            go_through(&table, true, &[replace, call_once, call_once]),
        ),
        ("a maker more", go_through(&table, true, &[replace, own])),
    ]
}

// Catches: a search for a free place that takes the busy flag of a place in which another thread
// has just opened a world, so that the owner of that world is told `Busy` by its own first call
// (finding M1, first half); a call with the handle of a destroyed world that does the same to the
// next world of its place (M1, second half); a place that two makers get; a `Busy` or an
// `InvalidHandle` that was true at no moment of the call; a flag that is not given back.
// Negative checks (N-oracle): the rule goes over a second registry first, the test's own. Written
// right it breaks no rule in any order; with the first half of M1 put back, and with the second, it
// does, both every time and on every machine. And the library's registry really works through the
// numbers it is given (a turn for every call at least), and the orders meet every case.
// N-mutation (P06 plan run, in a clone, on 1, 2, 3 and 12 processors, 10 runs of each in debug and in
// release): the library's registry with either half put back failed in 160 runs of 160, always with
// the same words; as it is it failed in 0 of 80.
#[test]
fn at_05_02_every_order_of_calls() {
    let show = |who: &str, lists: &[(&str, Found)]| {
        for (list, found) in lists {
            println!("AT-05-02, every order, {who}, {list}: {found:?}");
        }
    };
    let right = || Model::new(false, false);
    for lists in [&short_lists(right)[..], &long_lists(right)[..]] {
        show("the rule written again", lists);
        assert!(
            lists.iter().all(|(_, found)| found.wrong.is_none()),
            "N-oracle: a right registry breaks a rule of this test"
        );
    }
    let search = short_lists(|| Model::new(true, false));
    let call = short_lists(|| Model::new(false, true));
    show("a search that looks first", &search);
    show("a call that looks first", &call);
    for (half, found) in [("first", &search[0].1), ("second", &call[1].1)] {
        assert!(
            found.wrong.is_some(),
            "N-oracle: the {half} half of finding M1 breaks no rule of this test: {found:?}"
        );
    }

    let library = || Registry::with_words(Watched::default);
    let judge = |lists: &[(&str, Found)]| {
        show("the library", lists);
        for (list, found) in lists {
            assert!(
                found.orders.turns >= found.told.calls,
                "N-oracle, {list}: the registry does not work through the numbers it was given, so \
                 the threads were in no order of this test: {found:?}"
            );
            assert!(
                found.wrong.is_none(),
                "{list}: order {} breaks a rule: {}",
                found.orders.runs,
                found.wrong.as_deref().unwrap_or("")
            );
        }
    };
    // The short ones first: a call that takes more turns than it should is met here, and not after
    // a hundred thousand orders.
    judge(&short_lists(library));
    let library = long_lists(library);
    judge(&library);
    let told = |k: usize| library[k].1.told;
    assert!(
        told(0).elsewhere > 0
            && [1, 2]
                .iter()
                .all(|&k| told(k).busy > 0 && told(k).dead_beside > 0 && told(k).done > 0),
        "N-oracle: not every case was met: a second maker, a world in use, a dead handle beside a \
         living world"
    );
}

// ---------------------------------------------------------------- real threads

const THREADS: usize = 6;
/// The first part: the worlds that each thread makes for itself.
const WORLDS_EACH: u64 = 1_000_000;
/// The second part: the rounds, the calls of each thread in a round while the world everybody
/// knows may live and after it is dead, and the worlds that are made in its place.
const ROUNDS: u64 = 20_000;
const CALLS_BEFORE: u64 = 100;
const CALLS_AFTER: u64 = 250;
const WORLDS_AFTER: u64 = 4;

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
    /// The second part only: calls with a handle that was dead before the call began.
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
        // On one processor whoever uses the world needs it to go on.
        std::thread::yield_now();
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

fn check(seen: &Seen, part: &str, worlds: u64, dead: u64) {
    println!("AT-05-02, {part}: {seen:?}");
    let get = |n: &AtomicU64| n.load(Ordering::Relaxed);
    assert_eq!(
        [&seen.busy_step, &seen.busy_destroy, &seen.other].map(get),
        [0; 3],
        "{part}: (Busy from a step, Busy from a destroy, any other refusal) on worlds that one \
         thread alone uses: {seen:?}"
    );
    assert_eq!(
        [&seen.worlds, &seen.dead].map(get),
        [worlds, dead],
        "N-oracle, {part}: (worlds, calls with a dead handle): {seen:?}"
    );
}

/// Runs `body` on every thread; they begin together.
fn on_all_threads(body: impl Fn(usize) + Sync) {
    let start = Barrier::new(THREADS);
    std::thread::scope(|scope| {
        for thread in 0..THREADS {
            let (start, body) = (&start, &body);
            scope.spawn(move || {
                start.wait();
                body(thread);
            });
        }
    });
}

fn worlds_of_their_own() {
    let seen = Seen::default();
    on_all_threads(|_| (0..WORLDS_EACH).for_each(|_| own_world(&seen)));
    check(
        &seen,
        "worlds of their own",
        THREADS as u64 * WORLDS_EACH,
        0,
    );
}

/// In every round one thread makes a world whose handle everybody knows, and destroys it while the
/// others call with that handle. At once it makes worlds in the same place that nobody else knows
/// of, and the others go on calling. A call that began with the first handle ends while a second
/// world lives: it must find no world, and it must not be in the second one's way.
///
/// The callers stop after `CALLS_BEFORE` calls until the world is dead, so the destroying thread
/// gets its turn on any machine. After that each has `CALLS_AFTER` calls to make.
fn a_dead_handle_beside_a_living_world() {
    let seen = Seen::default();
    let known = AtomicU64::new(0);
    let dead = AtomicBool::new(false);
    let line = Barrier::new(THREADS);
    on_all_threads(|thread| {
        for _ in 0..ROUNDS {
            if thread > 0 {
                line.wait();
                let world = known.load(Ordering::Relaxed);
                for _ in 0..CALLS_BEFORE {
                    if dead.load(Ordering::Acquire) {
                        break;
                    }
                    match step(world).0 {
                        OK | BUSY | INVALID_HANDLE => {}
                        _ => count(&seen.other),
                    }
                }
                while !dead.load(Ordering::Acquire) {
                    std::thread::yield_now();
                }
                for _ in 0..CALLS_AFTER {
                    match step(world).0 {
                        INVALID_HANDLE => count(&seen.dead),
                        _ => count(&seen.other),
                    }
                }
                line.wait();
                continue;
            }
            match try_world(&small()) {
                Ok(world) => known.store(world, Ordering::Relaxed),
                Err(_) => count(&seen.other),
            }
            dead.store(false, Ordering::Release);
            line.wait();
            // Until somebody else has begun to use it, perhaps.
            for _ in 0..200 {
                std::hint::spin_loop();
            }
            // `Busy` is right here: the others do use this world.
            end(known.load(Ordering::Relaxed), || {}, || count(&seen.other));
            dead.store(true, Ordering::Release);
            (0..WORLDS_AFTER).for_each(|_| own_world(&seen));
            line.wait();
        }
    });
    check(
        &seen,
        "a dead handle beside a living world",
        ROUNDS * WORLDS_AFTER,
        ROUNDS * (THREADS as u64 - 1) * CALLS_AFTER,
    );
}

// Catches: what `at_05_02_every_order_of_calls` catches, if it is in the C interface and not in the
// registry, and if the threads happen to meet. On one processor they hardly ever do.
// Negative checks (N-oracle): the numbers of worlds and of calls with a dead handle are those that
// are written here; neither the clock nor the machine can make them smaller.
// N-mutation (as above, 5 runs of each in debug and in release): the first half of M1 put back
// failed in every run on 2, 3 and 12 processors and in none on 1; the second half in 2 runs of 10 on
// 12 and in none on 1, 2 and 3. The library as it is failed in 0 of 40. So this test alone is no
// proof, and the one above is.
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
