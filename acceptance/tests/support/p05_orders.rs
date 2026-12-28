//! Runs a few scripted threads in **every order there is**, for the part of AT-05-02 about two
//! calls at once (`docs/spec/FFI.md` 5; finding m-f of
//! `docs/phases/phase-05/P05-gate-REVIEW-2.md`).
//!
//! The threads share numbers of the type [`Watched`]. Before a thread touches one it stops, and
//! goes on when it is told to. So one thread runs at a time, from one touch to the next, and the
//! list of who was told to go on is the whole order of the run. [`every_order`] runs the scripts
//! again and again, each time with the next list, until there is none left.
//!
//! Nothing here depends on the clock, on the number of processors or on chance: a thread waits
//! until it is told, however long that takes, and the lists are the same on every machine.
//!
//! What this cannot show: an order that the processor makes by itself, when it lets one thread
//! see the writes of another late. Here every write is seen at once. (`Acquire` and `Release` in
//! `registry.rs` are right by the argument written there; no test of this project shows it.)

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

/// A script that touches more numbers than this has no end.
const MOST_TURNS: usize = 1_000;
/// The number of orders grows with the power of the number of turns. Above this one the scripts are
/// too long to go through, which is said and not waited for.
const MOST_ORDERS: u64 = 200_000;

/// Who runs, and what was decided so far.
#[derive(Debug, Default)]
struct State {
    /// For each thread: it waits to be told.
    waiting: Vec<bool>,
    ended: Vec<bool>,
    turn: Option<usize>,
    /// The decisions to make first; after them always the first thread that can go on.
    plan: Vec<usize>,
    /// Each decision that was made: which of how many.
    made: Vec<(usize, usize)>,
}

impl State {
    /// If every thread waits or has ended, one of those that wait is told to go on.
    fn decide(&mut self) {
        let ready: Vec<usize> = (0..self.waiting.len())
            .filter(|&t| self.waiting[t])
            .collect();
        let resting = (0..self.waiting.len()).all(|t| self.waiting[t] || self.ended[t]);
        if self.turn.is_some() || !resting || ready.is_empty() {
            return;
        }
        assert!(self.made.len() < MOST_TURNS, "a script has no end");
        let choice = self.plan.get(self.made.len()).copied().unwrap_or(0);
        self.made.push((choice, ready.len()));
        self.turn = Some(ready[choice]);
    }
}

#[derive(Debug, Default)]
struct Stage {
    state: Mutex<State>,
    moved: Condvar,
}

impl Stage {
    /// A script that panics is an answer of the test, not a reason to lose the lock.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait_for_turn(&self, me: usize) {
        let mut state = self.lock();
        if state.turn == Some(me) {
            state.turn = None;
        }
        state.waiting[me] = true;
        state.decide();
        self.moved.notify_all();
        while state.turn != Some(me) {
            state = self
                .moved
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
        state.waiting[me] = false;
    }

    fn end(&self, me: usize) {
        let mut state = self.lock();
        if state.turn == Some(me) {
            state.turn = None;
        }
        state.ended[me] = true;
        state.decide();
        self.moved.notify_all();
    }
}

thread_local! {
    /// The stage that this thread is on, and its number there. None outside a script.
    static PLACE: RefCell<Option<(Arc<Stage>, usize)>> = const { RefCell::new(None) };
}

/// Lets the others go first, as the order of this run wants it.
fn stop() {
    let place = PLACE.with_borrow(Clone::clone);
    if let Some((stage, me)) = place {
        stage.wait_for_turn(me);
    }
}

/// A number that threads share. Outside a script it is a number like any other.
#[derive(Debug, Default)]
pub struct Watched(Mutex<u64>);

impl Watched {
    fn number(&self) -> MutexGuard<'_, u64> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn look(&self) -> u64 {
        stop();
        *self.number()
    }

    /// Makes the number `to` if it is `from`; the error is what it is instead.
    pub fn swap_if(&self, from: u64, to: u64) -> Result<(), u64> {
        stop();
        let mut number = self.number();
        if *number != from {
            return Err(*number);
        }
        *number = to;
        Ok(())
    }

    pub fn put(&self, to: u64) {
        stop();
        *self.number() = to;
    }
}

/// The number of orders, and of turns in all of them together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Orders {
    pub runs: u64,
    pub turns: u64,
}

/// Runs the scripts in every order, or until `judge` says that it has seen enough. `fresh` makes
/// what one run needs; `judge` looks at it when all scripts have ended, with the message of one that
/// panicked, if one did, and says whether to go on.
pub fn every_order<T: Sync>(
    scripts: &[fn(&T)],
    fresh: impl Fn() -> T,
    mut judge: impl FnMut(&T, Option<String>) -> bool,
) -> Orders {
    let mut orders = Orders::default();
    let mut plan = Vec::new();
    loop {
        let stage = Arc::new(Stage {
            state: Mutex::new(State {
                waiting: vec![false; scripts.len()],
                ended: vec![false; scripts.len()],
                plan,
                ..State::default()
            }),
            moved: Condvar::new(),
        });
        let shared = fresh();
        let failed = std::thread::scope(|scope| {
            let running: Vec<_> = scripts
                .iter()
                .enumerate()
                .map(|(me, script)| {
                    let (stage, shared) = (stage.clone(), &shared);
                    scope.spawn(move || {
                        PLACE.set(Some((stage.clone(), me)));
                        let ended = catch_unwind(AssertUnwindSafe(|| script(shared)));
                        PLACE.set(None);
                        stage.end(me);
                        ended.err().map(|payload| text_of(payload.as_ref()))
                    })
                })
                .collect();
            running
                .into_iter()
                .filter_map(|thread| thread.join().expect("the script's panic was caught"))
                .next()
        });
        let go_on = judge(&shared, failed);
        let mut made = std::mem::take(&mut stage.lock().made);
        orders.runs += 1;
        orders.turns += made.len() as u64;
        if !go_on {
            return orders;
        }
        assert!(
            orders.runs < MOST_ORDERS,
            "could not test: more than {MOST_ORDERS} orders. A call on a world takes more turns than \
             these scripts were made for; they have to be shorter."
        );
        // The next list: the last decision that has another choice left takes it.
        while made.last().is_some_and(|(choice, of)| choice + 1 == *of) {
            made.pop();
        }
        let Some(last) = made.last_mut() else {
            return orders;
        };
        last.0 += 1;
        plan = made.iter().map(|(choice, _)| *choice).collect();
    }
}

fn text_of(payload: &(dyn std::any::Any + Send)) -> String {
    match (
        payload.downcast_ref::<String>(),
        payload.downcast_ref::<&str>(),
    ) {
        (Some(text), _) => text.clone(),
        (_, Some(text)) => (*text).to_owned(),
        _ => "a panic without a text".to_owned(),
    }
}
