//! The host's fixed-step loop: a small helper next to the API, not inside `step()`
//! (`docs/spec/ARCHITECTURE.md` section 6; `docs/spec/DETERMINISM.md` rule 24).

use crate::error::PhysError;

/// How many ticks one frame runs, and how many were dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameTicks {
    /// Call `World::step()` this many times now.
    pub run: u32,
    /// Whole ticks of backlog beyond the limit, dropped in this frame.
    pub dropped: u64,
}

/// Counts frame time in whole nanoseconds and says how many whole ticks to run.
///
/// The rule (`docs/spec/ACCEPTANCE.md`, KT-3 part A): add the frame's nanoseconds to the
/// accumulator; `owed` is the accumulator divided by the tick, rounded down; run
/// `min(owed, limit)` ticks; take `owed` whole ticks off the accumulator, so a backlog
/// beyond the limit is dropped and the part of a tick that is left is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedStep {
    tick_nanos: u64,
    max_ticks_per_frame: u32,
    accumulator: u64,
}

impl FixedStep {
    /// `tick_nanos` and `max_ticks_per_frame` must not be zero (`InvalidArgument`).
    /// `ARCHITECTURE.md` proposes 4 as the limit.
    pub fn new(_tick_nanos: u64, _max_ticks_per_frame: u32) -> Result<FixedStep, PhysError> {
        unimplemented!()
    }

    /// Adds one frame's length and returns what to run.
    pub fn advance(&mut self, _frame_nanos: u64) -> FrameTicks {
        unimplemented!()
    }
}
