//! The guard that every exported function with a world goes through
//! (`docs/phases/phase-05/PLAN.md` sections 4.2 to 4.4; `docs/spec/FFI.md` 3 to 5).
//!
//! [`with_world`] finds the world, takes its busy flag, refuses a poisoned world, runs the
//! call inside `catch_unwind`, records the error and gives the flag back. An export has no
//! other code of its own, so the order of the checks is the same for all of them:
//!
//! 1. the world handle: `InvalidHandle`;
//! 2. the busy flag: `Busy`;
//! 3. a poisoned world: `WorldPoisoned`;
//! 4. the float settings of the calling thread, for a call that steps or changes the world:
//!    `FpEnvironment` (`float_env.rs`);
//! 5. the call itself: its pointers and sizes, its other handle, the engine's own checks.
//!
//! **A panic never leaves the library.** A panic that reached an `extern "C"` function would
//! end the process, and in an editor that is the editor. Here it is caught, the world is
//! poisoned, the message is kept, and the call returns `Panic`. The library does not replace
//! the panic hook, which belongs to the process: Rust still prints the message to standard
//! error. What a catch cannot stop is listed in `FFI.md` 4.
//!
//! Nothing here takes memory.

use crate::convert::Convention;
use crate::float_env;
use crate::handle::{self, Kind};
use crate::registry::{ErrorRecord, Refused, Registry};
use phys_world::{BodyHandle, CapacityKind, PhysError, ShapeHandle, World};
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// The status of a call that succeeded (`docs/spec/ARCHITECTURE.md` 7).
pub(crate) const OK: u32 = 0;

/// What a call does with its world. It decides which of the checks are made for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Use {
    /// Steps or changes the world. Refused in a poisoned world.
    Change,
    /// Reads what only a healthy world can answer: the state hash. Refused in a poisoned
    /// world.
    Read,
    /// Copies out what the arrays hold, whatever it is: the states. Answers in a poisoned
    /// world.
    Copy,
    /// The last error. Answers in a poisoned world, and never changes the record: a
    /// question about the last failure is not itself the last failure.
    Report,
}

impl Use {
    fn needs_a_healthy_world(self) -> bool {
        matches!(self, Use::Change | Use::Read)
    }

    /// "At each FFI call that steps or mutates" (`DETERMINISM.md` 2, row 12). The hash and
    /// the copies change no state and are not asked (PLAN.md section 15, U6): a host with
    /// other settings is told at its next step.
    fn needs_the_default_float_settings(self) -> bool {
        matches!(self, Use::Change)
    }

    fn records_a_failure(self) -> bool {
        !matches!(self, Use::Report)
    }
}

/// What a call gets of its world, while it holds the busy flag.
pub(crate) struct Scope<'a> {
    pub(crate) world: &'a mut World,
    pub(crate) convention: Convention,
    /// The last call that failed, as it was before this call.
    pub(crate) error: &'a ErrorRecord,
    start: u32,
    place: usize,
    highest: &'a mut u32,
}

impl Scope<'_> {
    /// The engine's handle of the body that a C handle names. A number of another kind, of
    /// another world or of a world that lived in this place before is `InvalidHandle`; a
    /// slot that is empty or has another generation is the engine's to refuse.
    pub(crate) fn body(&self, handle: u64) -> Result<BodyHandle, PhysError> {
        handle::to_engine(self.start, self.place, Kind::Body, handle)
            .map(BodyHandle::from_bits)
            .ok_or(PhysError::InvalidHandle)
    }

    /// As [`Scope::body`], for a shape.
    pub(crate) fn shape(&self, handle: u64) -> Result<ShapeHandle, PhysError> {
        handle::to_engine(self.start, self.place, Kind::Shape, handle)
            .map(ShapeHandle::from_bits)
            .ok_or(PhysError::InvalidHandle)
    }

    /// Asked before a body or a shape is made: whether the handle it would get still fits
    /// (`handle::has_room_for_one_more`). If not: `CapacityExceeded` of that kind, with 0
    /// as the count needed, because no count helps: the world has used one slot two
    /// thousand million times. Destroy the world and make a new one.
    pub(crate) fn room_for_a_handle(&self, kind: CapacityKind) -> Result<(), PhysError> {
        if handle::has_room_for_one_more(self.start, *self.highest) {
            Ok(())
        } else {
            Err(PhysError::CapacityExceeded { kind, needed: 0 })
        }
    }

    /// The C handle of a body that was made a moment ago. Its generation is kept, so that
    /// the next world of this place starts above it.
    pub(crate) fn give_body(&mut self, body: BodyHandle) -> u64 {
        self.give(Kind::Body, body.to_bits(), body.generation())
    }

    /// As [`Scope::give_body`], for a shape.
    pub(crate) fn give_shape(&mut self, shape: ShapeHandle) -> u64 {
        self.give(Kind::Shape, shape.to_bits(), shape.generation())
    }

    fn give(&mut self, kind: Kind, engine: u64, generation: u32) -> u64 {
        if generation > *self.highest {
            *self.highest = generation;
        }
        self.name(kind, engine)
    }

    /// The C handle of a body that exists.
    pub(crate) fn name_body(&self, body: BodyHandle) -> u64 {
        self.name(Kind::Body, body.to_bits())
    }

    fn name(&self, kind: Kind, engine: u64) -> u64 {
        // `room_for_a_handle` was asked before the thing was made, so the handle fits. If
        // it ever does not, the thing exists and no number can name it: that is a fault of
        // this library, and the guard turns the panic into a poisoned world.
        handle::from_engine(self.start, self.place, kind, engine)
            .expect("a handle of the engine has no number in the C interface")
    }
}

/// The text of a panic: what `panic!` was given. A payload that is not text has none.
fn text_of(payload: &(dyn Any + Send)) -> &str {
    if let Some(text) = payload.downcast_ref::<&'static str>() {
        text
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text
    } else {
        "a panic whose payload is not text"
    }
}

/// Drops what a panic carried. A payload is any value, and its own `Drop` may panic: that
/// second panic must not leave the library either, so its payload is not dropped at all.
pub(crate) fn let_go(payload: Box<dyn Any + Send>) {
    if let Err(second) = catch_unwind(AssertUnwindSafe(move || drop(payload))) {
        core::mem::forget(second);
    }
}

/// Runs `call` on the living world that `handle` names and returns the status.
///
/// The last error (PLAN.md section 4.3): a failure is recorded and stays until another call
/// fails; a success does not clear it. Once the world is poisoned the record stays what it
/// was, whatever is refused after that, so the reason stays readable. `Busy` and
/// `InvalidHandle` are not recorded: the caller did not have the world.
pub(crate) fn with_world<F>(registry: &Registry, handle: u64, usage: Use, call: F) -> u32
where
    F: FnOnce(&mut Scope<'_>) -> Result<(), PhysError>,
{
    let mut held = match registry.hold(handle) {
        Ok(held) => held,
        Err(Refused::NoSuchWorld) => return PhysError::InvalidHandle.code(),
        Err(Refused::Busy) => return PhysError::Busy.code(),
    };
    let (start, place) = (held.start(), held.index());
    let entry = held.entry();
    if entry.poisoned && usage.needs_a_healthy_world() {
        return PhysError::WorldPoisoned.code();
    }
    if usage.needs_the_default_float_settings() && !float_env::is_default() {
        // Only a healthy world gets here, so the record is free to take it.
        let error = PhysError::FpEnvironment;
        entry.error = ErrorRecord::of(error);
        return error.code();
    }
    let outcome = {
        let Some(world) = entry.world.as_mut() else {
            // A place with a start has a world: `Held::open` and `close` write both.
            return PhysError::InvalidHandle.code();
        };
        let mut scope = Scope {
            world,
            convention: entry.convention,
            error: &entry.error,
            start,
            place,
            highest: &mut entry.highest,
        };
        // `AssertUnwindSafe`: after a panic the world may be half changed. It is poisoned
        // below, and a poisoned world is only copied out of and destroyed.
        catch_unwind(AssertUnwindSafe(move || call(&mut scope)))
    };
    match outcome {
        Ok(Ok(())) => OK,
        Ok(Err(error)) => {
            if !entry.poisoned && usage.records_a_failure() {
                entry.error = ErrorRecord::of(error);
            }
            // A step that found a number that is not finite (`ARCHITECTURE.md` 7).
            if error == PhysError::NonFinite {
                entry.poisoned = true;
            }
            error.code()
        }
        Err(payload) => {
            if !entry.poisoned {
                entry.error = ErrorRecord::of_panic(text_of(payload.as_ref()));
            }
            entry.poisoned = true;
            let_go(payload);
            PhysError::Panic.code()
        }
    }
    // `held` is dropped here and on every return above: the busy flag is given back.
}

#[cfg(test)]
mod tests {
    use super::*;
    use phys_world::{BodyDesc, WorldConfig};

    fn small_world() -> World {
        let mut config = WorldConfig::default();
        config.capacities.bodies = 4;
        config.capacities.shapes = 4;
        config.capacities.assets = 0;
        config.capacities.pairs = 8;
        World::new(&config).expect("a small world")
    }

    fn open(registry: &Registry) -> u64 {
        registry
            .hold_free()
            .expect("a free place")
            .open(small_world(), Convention::Unity)
    }

    /// The record of the world, read as `phys_world_last_error` reads it.
    fn record(registry: &Registry, world: u64) -> ErrorRecord {
        let mut seen = ErrorRecord::NONE;
        let status = with_world(registry, world, Use::Report, |scope| {
            seen = *scope.error;
            Ok(())
        });
        assert_eq!(status, OK);
        seen
    }

    const USES: [Use; 4] = [Use::Change, Use::Read, Use::Copy, Use::Report];

    #[test]
    fn a_failure_is_recorded_until_the_next_one() {
        let registry = Registry::new();
        let world = open(&registry);
        assert_eq!(record(&registry, world), ErrorRecord::NONE);
        let full = PhysError::CapacityExceeded {
            kind: CapacityKind::Pairs,
            needed: 9,
        };
        for usage in [Use::Change, Use::Read, Use::Copy] {
            assert_eq!(with_world(&registry, world, usage, |_| Err(full)), 3);
            assert_eq!(record(&registry, world), ErrorRecord::of(full), "{usage:?}");
            // A success does not clear it.
            assert_eq!(with_world(&registry, world, usage, |_| Ok(())), OK);
            assert_eq!(record(&registry, world), ErrorRecord::of(full), "{usage:?}");
            let small = PhysError::BufferTooSmall { needed: 3 };
            assert_eq!(with_world(&registry, world, usage, |_| Err(small)), 6);
            assert_eq!(
                record(&registry, world),
                ErrorRecord::of(small),
                "{usage:?}"
            );
        }
        // Asking for the record never changes it, also when the question itself is refused.
        let before = record(&registry, world);
        let refused = with_world(&registry, world, Use::Report, |_| {
            Err(PhysError::InvalidArgument)
        });
        assert_eq!(refused, 2);
        assert_eq!(record(&registry, world), before);
    }

    #[test]
    fn no_world_and_a_busy_world_run_nothing_and_record_nothing() {
        let registry = Registry::new();
        let world = open(&registry);
        let other = open(&registry);
        for usage in USES {
            for none in [0, 1, world ^ (1 << 30), world + 5, world + (1 << 32)] {
                let mut ran = false;
                let status = with_world(&registry, none, usage, |_| {
                    ran = true;
                    Ok(())
                });
                assert_eq!((status, ran), (1, false), "{none:#x}, {usage:?}");
            }
            // A second call on the world inside a first one: what another thread would do.
            let mut inner = (0, 0, false);
            let status = with_world(&registry, world, usage, |_| {
                let mut ran = false;
                let busy = with_world(&registry, world, Use::Change, |_| {
                    ran = true;
                    Ok(())
                });
                // Another world is not in the way.
                let beside = with_world(&registry, other, Use::Change, |_| Ok(()));
                inner = (busy, beside, ran);
                Ok(())
            });
            assert_eq!((status, inner), (OK, (5, OK, false)), "{usage:?}");
            assert_eq!(record(&registry, world), ErrorRecord::NONE, "{usage:?}");
            // The flag came back.
            assert_eq!(with_world(&registry, world, usage, |_| Ok(())), OK);
        }
    }

    #[test]
    fn a_panic_poisons_its_world_and_no_other() {
        for (case, usage) in USES.into_iter().enumerate() {
            let registry = Registry::new();
            let (world, other) = (open(&registry), open(&registry));
            let small = PhysError::BufferTooSmall { needed: 3 };
            assert_eq!(with_world(&registry, world, Use::Copy, |_| Err(small)), 6);
            let status = with_world(&registry, world, usage, |_| -> Result<(), PhysError> {
                match case {
                    0 => panic!("a panic of this test, with a number: {}", 5),
                    1 => panic!("a panic of this test"),
                    2 => std::panic::panic_any(77u32),
                    _ => std::panic::panic_any(String::from("a text that is owned")),
                }
            });
            assert_eq!(status, 12, "{usage:?}");
            let kept = record(&registry, world);
            let text = ErrorRecord::of_panic(
                [
                    "a panic of this test, with a number: 5",
                    "a panic of this test",
                    "a panic whose payload is not text",
                    "a text that is owned",
                ][case],
            );
            assert_eq!(kept, text, "{usage:?}");

            // What needs a healthy world is refused and does not run; the copies answer.
            for _ in 0..2 {
                for (usage, want) in [(Use::Change, 4), (Use::Read, 4)] {
                    let mut ran = false;
                    let status = with_world(&registry, world, usage, |_| {
                        ran = true;
                        Ok(())
                    });
                    assert_eq!((status, ran), (want, false), "{usage:?}");
                }
                for usage in [Use::Copy, Use::Report] {
                    assert_eq!(with_world(&registry, world, usage, |_| Ok(())), OK);
                    // A refusal in a poisoned world does not wipe out the reason.
                    assert_eq!(with_world(&registry, world, usage, |_| Err(small)), 6);
                }
                assert_eq!(record(&registry, world), kept, "the reason was lost");
            }
            // A second panic in it is caught as well, and the first one's message stays.
            let again = with_world(&registry, world, Use::Copy, |_| -> Result<(), PhysError> {
                panic!("a second panic of this test")
            });
            assert_eq!(again, 12);
            assert_eq!(record(&registry, world), kept);

            // The other world knows nothing of it.
            assert_eq!(record(&registry, other), ErrorRecord::NONE);
            let mut stepped = false;
            let status = with_world(&registry, other, Use::Change, |scope| {
                scope.world.step()?;
                stepped = true;
                Ok(())
            });
            assert_eq!((status, stepped), (OK, true));
        }
    }

    #[test]
    fn a_number_that_is_not_finite_poisons_the_world() {
        let registry = Registry::new();
        let world = open(&registry);
        let status = with_world(&registry, world, Use::Change, |_| Err(PhysError::NonFinite));
        assert_eq!(status, 11);
        assert_eq!(
            record(&registry, world),
            ErrorRecord::of(PhysError::NonFinite)
        );
        assert_eq!(with_world(&registry, world, Use::Change, |_| Ok(())), 4);
        assert_eq!(with_world(&registry, world, Use::Read, |_| Ok(())), 4);
        assert_eq!(with_world(&registry, world, Use::Copy, |_| Ok(())), OK);
        // Every other error leaves the world as healthy as it was.
        let other = open(&registry);
        for error in [
            PhysError::InvalidHandle,
            PhysError::InvalidArgument,
            PhysError::Unsupported,
            PhysError::OutOfMemory,
            PhysError::FpEnvironment,
        ] {
            let status = with_world(&registry, other, Use::Change, |_| Err(error));
            assert_eq!(status, error.code());
            assert_eq!(with_world(&registry, other, Use::Change, |_| Ok(())), OK);
        }
    }

    #[test]
    fn a_handle_is_of_one_kind_and_of_one_world() {
        let registry = Registry::new();
        // The first world of place 0 goes; the second one is in its place.
        let first = open(&registry);
        let mut old = (0, 0);
        with_world(&registry, first, Use::Change, |scope| {
            let body = scope.world.create_body(&BodyDesc::default())?;
            old = (scope.give_body(body), body.to_bits());
            Ok(())
        });
        assert!(
            registry
                .hold(first)
                .expect("a living world")
                .close()
                .is_some()
        );
        let (world, beside) = (open(&registry), open(&registry));
        assert_ne!(
            world, first,
            "the handle of a destroyed world was given again"
        );

        let mut made = (0, 0);
        let status = with_world(&registry, world, Use::Change, |scope| {
            let body = scope.world.create_body(&BodyDesc::default())?;
            // The engine gives the first body of every world the same handle.
            assert_eq!(body.to_bits(), old.1);
            let handle = scope.give_body(body);
            assert_ne!(handle, old.0, "a body of the world before has this handle");
            assert_eq!(scope.body(handle), Ok(body));
            assert_eq!(scope.name_body(body), handle);
            // Not a shape, not a world, not of the world before.
            assert_eq!(scope.shape(handle), Err(PhysError::InvalidHandle));
            assert_eq!(scope.body(world), Err(PhysError::InvalidHandle));
            assert_eq!(scope.body(old.0), Err(PhysError::InvalidHandle));
            assert_eq!(scope.body(0), Err(PhysError::InvalidHandle));
            made = (handle, body.to_bits());
            Ok(())
        });
        assert_eq!(status, OK);
        // Not of the world beside it, whose first body has the same engine handle.
        let status = with_world(&registry, beside, Use::Change, |scope| {
            let body = scope.world.create_body(&BodyDesc::default())?;
            assert_eq!(body.to_bits(), made.1);
            assert_ne!(scope.give_body(body), made.0);
            assert_eq!(scope.body(made.0), Err(PhysError::InvalidHandle));
            Ok(())
        });
        assert_eq!(status, OK);
    }

    #[test]
    fn a_world_refuses_a_handle_that_would_not_fit() {
        let registry = Registry::new();
        // A world of the last start that is used.
        registry
            .hold_free()
            .expect("a free place")
            .entry()
            .next_start = handle::LAST_START;
        let world = open(&registry);
        let status = with_world(&registry, world, Use::Change, |scope| {
            for kind in [CapacityKind::Bodies, CapacityKind::Shapes] {
                *scope.highest = (1 << 31) - 1;
                assert_eq!(scope.room_for_a_handle(kind), Ok(()));
                *scope.highest = 1 << 31;
                assert_eq!(
                    scope.room_for_a_handle(kind),
                    Err(PhysError::CapacityExceeded { kind, needed: 0 })
                );
            }
            // Giving out a handle keeps the highest generation, and never lowers it.
            *scope.highest = 0;
            let body = scope.world.create_body(&BodyDesc::default())?;
            scope.give_body(body);
            assert_eq!(*scope.highest, 1);
            *scope.highest = 9;
            scope.give_body(body);
            assert_eq!(*scope.highest, 9);
            Ok(())
        });
        assert_eq!(status, OK);
    }
}
