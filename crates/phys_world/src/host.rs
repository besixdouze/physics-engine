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
    pub fn new(tick_nanos: u64, max_ticks_per_frame: u32) -> Result<FixedStep, PhysError> {
        if tick_nanos == 0 || max_ticks_per_frame == 0 {
            return Err(PhysError::InvalidArgument);
        }
        Ok(FixedStep {
            tick_nanos,
            max_ticks_per_frame,
            accumulator: 0,
        })
    }

    /// Adds one frame's length and returns what to run.
    ///
    /// Integer arithmetic only. The accumulator holds less than one tick between calls, so
    /// the sum can pass `u64::MAX` only for a frame of more than 500 years; it then stops
    /// at `u64::MAX` and does not wrap.
    pub fn advance(&mut self, frame_nanos: u64) -> FrameTicks {
        let total = self.accumulator.saturating_add(frame_nanos);
        let owed = total / self.tick_nanos;
        // What is left of a tick is kept; every whole tick is taken off, run or dropped.
        self.accumulator = total % self.tick_nanos;
        let limit = u64::from(self.max_ticks_per_frame);
        let run = if owed < limit { owed } else { limit };
        FrameTicks {
            // `run` is at most the limit, which is a `u32`.
            run: run as u32,
            dropped: owed - run,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tick_or_a_limit_of_zero_is_refused() {
        assert_eq!(FixedStep::new(0, 4), Err(PhysError::InvalidArgument));
        assert_eq!(
            FixedStep::new(16_666_667, 0),
            Err(PhysError::InvalidArgument)
        );
        assert_eq!(FixedStep::new(0, 0), Err(PhysError::InvalidArgument));
        assert!(FixedStep::new(1, 1).is_ok());
        assert!(FixedStep::new(u64::MAX, u32::MAX).is_ok());
    }

    #[test]
    fn frames_shorter_than_a_tick_add_up_to_whole_ticks() {
        // Seven frames of 3 ns against a tick of 10 ns: 21 ns is two ticks and 1 ns over.
        let mut host = FixedStep::new(10, 4).expect("valid");
        let runs: Vec<u32> = (0..7).map(|_| host.advance(3).run).collect();
        assert_eq!(runs, [0, 0, 0, 1, 0, 0, 1]);
        assert_eq!(host.accumulator, 1);
    }

    #[test]
    fn every_nanosecond_is_run_dropped_or_kept() {
        // Over many tick lengths, limits and frame lengths: the time given equals the
        // ticks run and dropped plus what the accumulator keeps, which is below one tick;
        // a frame never runs more than the limit; and nothing is dropped below the limit.
        let frames = [
            0u64,
            1,
            7,
            999,
            1000,
            1001,
            16_666_667,
            250_000_000,
            5,
            33_333_334,
        ];
        for tick in [1u64, 10, 1000, 16_666_667, 8_333_333] {
            for limit in [1u32, 2, 4, 1000] {
                let mut host = FixedStep::new(tick, limit).expect("valid");
                let (mut given, mut ticks) = (0u64, 0u64);
                for round in 0..40usize {
                    let frame = frames[round % frames.len()];
                    let got = host.advance(frame);
                    given += frame;
                    ticks += u64::from(got.run) + got.dropped;
                    assert!(got.run <= limit);
                    assert!(got.dropped == 0 || got.run == limit);
                    assert!(host.accumulator < tick);
                    assert_eq!(
                        given,
                        ticks * tick + host.accumulator,
                        "tick {tick}, limit {limit}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_backlog_beyond_the_limit_is_dropped_and_the_rest_of_a_tick_is_kept() {
        // 250 ms against a tick of 16,666,667 ns: 14 whole ticks are owed and
        // 250,000,000 - 14 * 16,666,667 = 16,666,662 ns are left. Four run, ten are gone.
        let mut host = FixedStep::new(16_666_667, 4).expect("valid");
        assert_eq!(
            host.advance(250_000_000),
            FrameTicks {
                run: 4,
                dropped: 10
            }
        );
        assert_eq!(host.accumulator, 16_666_662);
        // Five more nanoseconds complete the next tick; the dropped ones do not come back.
        assert_eq!(host.advance(5), FrameTicks { run: 1, dropped: 0 });
        assert_eq!(host.accumulator, 0);
        // A frame so long that the sum would pass u64: no wrap, no panic.
        let mut host = FixedStep::new(3, 4).expect("valid");
        host.advance(2);
        let got = host.advance(u64::MAX);
        assert_eq!(got.run, 4);
        assert_eq!(got.dropped, u64::MAX / 3 - 4);
    }
}
