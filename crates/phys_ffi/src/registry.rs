//! Where the worlds of the C interface live (`docs/phases/phase-05/PLAN.md` section 4.5;
//! `docs/spec/FFI.md` 2 and 5).
//!
//! 64 places, fixed, in a `static`. A world is stored in its place and not behind a `Box`:
//! `Box::new` ends the process when there is no memory, and a host must get `OutOfMemory`
//! (PLAN.md section 7). Nothing here takes memory, a lock of the standard library included.
//!
//! **One call at a time for each world.** A place has a busy flag, taken by an atomic
//! compare-and-swap. Whoever holds it is the only one that reads or writes what the place
//! holds; everybody else gets `Busy`. So two threads that use one world at the same time are
//! told, and it is never a data race.
//!
//! **`Busy` means this same world, and no other.** The flag and the start of the world that
//! lives in the place (the generation of its handle, `handle.rs`; 0 for none) are one atomic
//! number, so the swap that takes the flag also says whose flag it takes. A call takes the flag
//! of the world its handle names or none at all; a new world takes the flag of a place that is
//! free or none at all. With two atomics there is a moment between looking at the start and
//! taking the flag in which another thread opens a world in the place, and the owner of that
//! world is told `Busy` although nobody uses it (finding M1 of
//! `docs/phases/phase-05/P05-gate-REVIEW.md`).
//!
//! What different worlds do share is this table of 64 places, and the memory of the process.
//!
//! A place also keeps the start of its next world, in the entry that the flag protects.
//!
//! **The number is a [`Word`], and the library's is an [`AtomicU64`].** Which thread comes when
//! decides whether a fault in this file shows, and a test cannot order that from outside. So the
//! acceptance test of this rule (`acceptance/tests/p05_threads.rs`) runs this same code with a word
//! of its own, which stops before every swap and store and lets the test say who goes next. For
//! that test alone the module is public, and hidden from the documentation. It is no interface.

use crate::convert::Convention;
use crate::handle::{self, LAST_START, PLACES};
use crate::types::PhysErrorDetail;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU64, Ordering};
use phys_world::{CapacityKind, PhysError, World};

/// The length of the message of [`PhysErrorDetail`], its ending zero included.
pub(crate) const MESSAGE_BYTES: usize = 224;

/// The last call on a world that failed (PLAN.md section 4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ErrorRecord {
    pub(crate) status: u32,
    pub(crate) capacity_kind: u32,
    pub(crate) needed: u64,
    pub(crate) offset: u64,
    pub(crate) message: [u8; MESSAGE_BYTES],
}

impl ErrorRecord {
    /// No call has failed yet.
    pub(crate) const NONE: ErrorRecord = ErrorRecord {
        status: 0,
        capacity_kind: 0,
        needed: 0,
        offset: 0,
        message: [0; MESSAGE_BYTES],
    };

    /// The record of a call that the engine refused, with what the error carries.
    pub(crate) fn of(error: PhysError) -> ErrorRecord {
        let mut record = ErrorRecord {
            status: error.code(),
            ..ErrorRecord::NONE
        };
        match error {
            PhysError::CapacityExceeded { kind, needed } => {
                record.capacity_kind = match kind {
                    CapacityKind::Bodies => 1,
                    CapacityKind::Shapes => 2,
                    CapacityKind::Assets => 3,
                    CapacityKind::Pairs => 4,
                };
                record.needed = u64::from(needed);
            }
            PhysError::BufferTooSmall { needed } => record.needed = needed,
            PhysError::BadImage { offset } => record.offset = offset,
            _ => {}
        }
        record
    }

    /// The record of a caught panic. The message is cut at a character so that it fits with
    /// its ending zero, and stays UTF-8.
    pub(crate) fn of_panic(message: &str) -> ErrorRecord {
        let mut record = ErrorRecord {
            status: PhysError::Panic.code(),
            ..ErrorRecord::NONE
        };
        let mut end = message.len().min(MESSAGE_BYTES - 1);
        while !message.is_char_boundary(end) {
            end -= 1;
        }
        record.message[..end].copy_from_slice(&message.as_bytes()[..end]);
        record
    }

    /// What `phys_world_last_error` copies out.
    pub(crate) fn detail(&self) -> PhysErrorDetail {
        PhysErrorDetail {
            struct_size: size_of::<PhysErrorDetail>() as u32,
            status: self.status,
            capacity_kind: self.capacity_kind,
            reserved: 0,
            needed: self.needed,
            offset: self.offset,
            message: self.message,
        }
    }
}

/// What this file needs of the atomic number of a place.
///
/// # Safety
///
/// Threads are kept apart by it (`Place`), so it has to be one number that every thread sees, and
/// each of the two calls one step in which nobody else writes. A `swap_if` that succeeds sees all
/// that was done before the `put` whose number it found.
pub unsafe trait Word {
    /// Makes the number `to` if it is `from`. If it is not, nothing changes and the error is what
    /// it is instead.
    fn swap_if(&self, from: u64, to: u64) -> Result<(), u64>;
    /// Writes the number. Only the holder of the busy flag calls this.
    fn put(&self, to: u64);
}

// SAFETY: an atomic number, a compare-and-swap that acquires and a store that releases.
unsafe impl Word for AtomicU64 {
    fn swap_if(&self, from: u64, to: u64) -> Result<(), u64> {
        self.compare_exchange(from, to, Ordering::Acquire, Ordering::Relaxed)
            .map(|_| ())
    }

    fn put(&self, to: u64) {
        self.store(to, Ordering::Release);
    }
}

/// What a place holds. Only the holder of the place's busy flag reads or writes it.
pub(crate) struct Entry {
    /// The world, while one lives here.
    pub(crate) world: Option<World>,
    pub(crate) convention: Convention,
    /// A panic was caught in this world, or a step found a number that is not finite. The
    /// world then answers only the copies that need no healthy world, and destroy.
    pub(crate) poisoned: bool,
    /// The highest generation of the engine that this world gave out in a handle; 0 if it
    /// gave out none (`handle::next_start`).
    pub(crate) highest: u32,
    /// The start of the next world of this place. 1 for a place that never had a world.
    pub(crate) next_start: u32,
    pub(crate) error: ErrorRecord,
}

impl Entry {
    const EMPTY: Entry = Entry {
        world: None,
        convention: Convention::Engine,
        poisoned: false,
        highest: 0,
        next_start: 1,
        error: ErrorRecord::NONE,
    };
}

struct Place<W> {
    /// Bits 63 to 32: the start of the world that lives here; 0 while there is none. Bit 0:
    /// the busy flag. See [`idle`] and [`BUSY`]. While the flag is set only its holder writes
    /// this number.
    owner: W,
    entry: UnsafeCell<Entry>,
}

/// The busy flag in `Place::owner`.
const BUSY: u64 = 1;

/// `Place::owner` of a place with the world of the start `start` (0: no world), which nobody
/// is using.
const fn idle(start: u32) -> u64 {
    (start as u64) << 32
}

/// The start in `Place::owner`.
const fn start_of(owner: u64) -> u32 {
    (owner >> 32) as u32
}

// SAFETY: `entry` is reached only through a `Held`, and a `Held` exists only between a
// compare-and-swap of `owner` from a number without the busy flag to the same with it that
// succeeded, and the store of a number without the flag in its `Drop`. In between nobody else
// writes `owner`: every other write is such a swap, which fails while the flag is set. So at
// most one thread has a reference into `entry` at any time, and the swap and the store order the
// accesses of one thread after those of the one before (`Ordering::Acquire` and `Release`). What
// moves from thread to thread with the flag is an `Entry`, which is `Send` (the assertion below).
// What this needs of the word is the contract of `Word`.
unsafe impl<W: Word + Sync> Sync for Place<W> {}

const _: () = {
    const fn must_be_send<T: Send>() {}
    must_be_send::<Entry>();
};

impl<W> Place<W> {
    /// A place that never had a world. `owner` is 0, which is `idle(0)`.
    const fn empty(owner: W) -> Place<W> {
        Place {
            owner,
            entry: UnsafeCell::new(Entry::EMPTY),
        }
    }
}

/// All the places. The library has one, [`WORLDS`]; a unit test makes its own.
pub struct Registry<W = AtomicU64> {
    places: [Place<W>; PLACES],
}

/// The worlds of this process.
pub(crate) static WORLDS: Registry = Registry::new();

/// Why a handle did not give its world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Null, random, of another kind, or of a world that was destroyed.
    NoSuchWorld,
    /// Another call is using this world.
    Busy,
}

/// The right to use one place, until it is dropped. Dropping gives the busy flag back, also
/// when a panic unwinds through the holder.
pub struct Held<'a, W: Word = AtomicU64> {
    place: &'a Place<W>,
    index: usize,
    /// The start of the world that lives here now; 0 if there is none. [`Held::open`] and
    /// [`Held::close`] change it.
    start: u32,
}

impl<W: Word> Drop for Held<'_, W> {
    fn drop(&mut self) {
        // The start and the flag in one store: whoever sees a new world, or none, sees it free.
        self.place.owner.put(idle(self.start));
    }
}

impl Registry {
    pub(crate) const fn new() -> Registry {
        Registry {
            places: [const { Place::empty(AtomicU64::new(idle(0))) }; PLACES],
        }
    }
}

impl<W: Word> Registry<W> {
    /// A registry with words of the caller's own, each of which is 0. For the acceptance test.
    pub fn with_words(mut word: impl FnMut() -> W) -> Registry<W> {
        Registry {
            places: core::array::from_fn(|_| Place::empty(word())),
        }
    }

    /// Takes the busy flag of a place in which the world of the start `start` lives (0: no
    /// world) and which nobody is using. If that is not so, nothing changes, not even for a
    /// moment, and the error is what the place's owner is instead.
    fn take(&self, index: usize, start: u32) -> Result<Held<'_, W>, u64> {
        let place = &self.places[index];
        place.owner.swap_if(idle(start), idle(start) | BUSY)?;
        Ok(Held {
            place,
            index,
            start,
        })
    }

    /// The living world that `handle` names, for one call.
    pub fn hold(&self, handle: u64) -> Result<Held<'_, W>, Refused> {
        let Some((index, start)) = handle::world_parts(handle) else {
            return Err(Refused::NoSuchWorld);
        };
        // A place number is six bits, so it is always one of the 64. `start` is not 0, so a
        // place without a world matches none.
        self.take(index, start).map_err(|owner| {
            // A dead handle is `InvalidHandle` and not `Busy`, whatever lives in its place now.
            if start_of(owner) == start {
                Refused::Busy
            } else {
                Refused::NoSuchWorld
            }
        })
    }

    /// A place for a new world: the first that has none, that nobody is using and whose
    /// starts are not used up. `None` if 64 worlds live, or are being made at this moment.
    pub fn hold_free(&self) -> Option<Held<'_, W>> {
        for index in 0..PLACES {
            let Ok(mut held) = self.take(index, 0) else {
                continue;
            };
            if held.entry().next_start <= LAST_START {
                return Some(held);
            }
        }
        None
    }
}

impl<W: Word> Held<'_, W> {
    /// The number of the place: bits 29 to 24 of every handle into its world.
    pub fn index(&self) -> usize {
        self.index
    }

    /// The start of the world that lives here; 0 if there is none.
    pub(crate) fn start(&self) -> u32 {
        self.start
    }

    pub(crate) fn entry(&mut self) -> &mut Entry {
        // SAFETY: this `Held` has the place's busy flag, so no other reference into the
        // entry exists (see `unsafe impl Sync for Place`), and the `&mut self` keeps this
        // thread from making two.
        unsafe { &mut *self.place.entry.get() }
    }

    /// Puts a new world into the place, with the start the place kept for it, and returns
    /// the world's handle. The handle names a living world from the moment this holder is
    /// dropped; the caller drops it before it gives the handle to anybody.
    pub fn open(&mut self, world: World, convention: Convention) -> u64 {
        let entry = self.entry();
        let start = entry.next_start;
        *entry = Entry {
            world: Some(world),
            convention,
            next_start: start,
            ..Entry::EMPTY
        };
        self.start = start;
        handle::of_world(start, self.index)
    }

    /// Takes the world out of the place and sets the start of the next one above every
    /// generation this world gave out. Until this holder is dropped a call on the world is
    /// `Busy`; from then on every handle into it is dead. The caller drops the world.
    pub fn close(&mut self) -> Option<World> {
        let start = self.start;
        let entry = self.entry();
        let world = entry.world.take();
        *entry = Entry {
            next_start: handle::next_start(start, entry.highest),
            ..Entry::EMPTY
        };
        self.start = 0;
        world
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phys_world::WorldConfig;

    fn small_world() -> World {
        let mut config = WorldConfig::default();
        config.capacities.bodies = 2;
        config.capacities.shapes = 2;
        config.capacities.assets = 0;
        config.capacities.pairs = 2;
        World::new(&config).expect("a small world")
    }

    #[test]
    fn sixty_four_worlds_and_not_one_more() {
        let registry = Registry::new();
        let mut handles = Vec::new();
        for place in 0..PLACES {
            let mut held = registry.hold_free().expect("a free place");
            assert_eq!(held.index(), place, "the first free place is taken");
            handles.push(held.open(small_world(), Convention::Unity));
        }
        assert!(registry.hold_free().is_none(), "a 65th world");
        let mut sorted = handles.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), PLACES, "two worlds have one handle");
        // One goes, and its place is the one that is free.
        let gone = handles[17];
        let world = registry.hold(gone).expect("a living world").close();
        assert!(world.is_some());
        assert_eq!(registry.hold(gone).err(), Some(Refused::NoSuchWorld));
        let mut held = registry.hold_free().expect("the place that was given back");
        assert_eq!(held.index(), 17);
        let next = held.open(small_world(), Convention::Engine);
        assert_ne!(
            next, gone,
            "the handle of a destroyed world was given again"
        );
        drop(held);
        assert_eq!(registry.hold(gone).err(), Some(Refused::NoSuchWorld));
        assert!(registry.hold(next).is_ok());
    }

    #[test]
    fn one_holder_at_a_time_and_the_flag_comes_back() {
        let registry = Registry::new();
        let handle = registry
            .hold_free()
            .expect("a free place")
            .open(small_world(), Convention::Unity);
        let first = registry.hold(handle).expect("nobody holds it");
        assert_eq!(registry.hold(handle).err(), Some(Refused::Busy));
        // A handle that names nothing is told so, also while the place is in use.
        assert_eq!(
            registry.hold(handle + (1 << 32)).err(),
            Some(Refused::NoSuchWorld)
        );
        // A world that is being made is in nobody's way, and nobody takes its place.
        let making = registry.hold_free().expect("the second place");
        assert_eq!(making.index(), 1);
        assert_eq!(registry.hold_free().map(|held| held.index()), Some(2));
        drop(making);
        assert_eq!(registry.hold_free().map(|held| held.index()), Some(1));
        drop(first);
        assert!(registry.hold(handle).is_ok(), "the flag was not given back");
        // Also when a panic unwinds through the holder.
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _held = registry.hold(handle).expect("nobody holds it");
            panic!("a panic of this test, on purpose");
        }));
        assert!(caught.is_err());
        assert!(registry.hold(handle).is_ok(), "a panic kept the flag");
    }

    /// A holder that is refused leaves no trace in the place: not for a dead handle, not for a
    /// search for a free place. `take` with any start but the right one changes nothing.
    #[test]
    fn a_place_is_taken_only_as_what_it_is() {
        let registry = Registry::new();
        let handle = registry
            .hold_free()
            .expect("a free place")
            .open(small_world(), Convention::Unity);
        let (place, start) = handle::world_parts(handle).expect("a world handle");
        let owner = || registry.places[place].owner.load(Ordering::SeqCst);
        assert_eq!(owner(), idle(start));
        for wrong in [0, start + 1, LAST_START, u32::MAX] {
            assert_eq!(registry.take(place, wrong).err(), Some(idle(start)));
            assert_eq!(owner(), idle(start), "taken as {wrong}");
        }
        let held = registry.hold(handle).expect("nobody holds it");
        assert_eq!(owner(), idle(start) | BUSY);
        assert_eq!(
            registry.take(place, start).err(),
            Some(idle(start) | BUSY),
            "the right start, in use"
        );
        drop(held);
        assert_eq!(owner(), idle(start));
        // The largest start does not touch the flag.
        assert_eq!(start_of(idle(u32::MAX) | BUSY), u32::MAX);
    }

    #[test]
    fn the_next_world_of_a_place_starts_above_all_that_was_given_out() {
        let registry = Registry::new();
        let mut last = 0u32;
        for highest in [0u32, 1, 2, 70_000, 0, 5] {
            let mut held = registry.hold_free().expect("a free place");
            let handle = held.open(small_world(), Convention::Unity);
            let (place, start) = handle::world_parts(handle).expect("a world handle");
            assert_eq!(place, 0);
            assert!(start > last, "start {start} after generations up to {last}");
            held.entry().highest = highest;
            // The generations this world used: its own, and those of its bodies and shapes.
            last = start + highest.max(1) - 1;
            assert!(held.close().is_some());
        }
    }

    #[test]
    fn a_place_whose_starts_are_used_up_is_given_up() {
        let registry = Registry::new();
        // The last start that is used.
        registry
            .hold_free()
            .expect("a free place")
            .entry()
            .next_start = LAST_START;
        let mut held = registry.hold_free().expect("a free place");
        assert_eq!(held.index(), 0);
        let handle = held.open(small_world(), Convention::Unity);
        assert_eq!(
            handle::world_parts(handle),
            Some((0, LAST_START)),
            "the world of the last start"
        );
        assert!(held.close().is_some());
        drop(held);
        // Place 0 is never used again; the others are.
        for place in 1..PLACES {
            let mut held = registry.hold_free().expect("a free place");
            assert_eq!(held.index(), place);
            held.open(small_world(), Convention::Unity);
        }
        assert!(
            registry.hold_free().is_none(),
            "a place that was given up was used"
        );
        assert_eq!(registry.hold(handle).err(), Some(Refused::NoSuchWorld));
    }

    #[test]
    fn a_record_carries_what_the_error_carries() {
        let full = ErrorRecord::of(PhysError::CapacityExceeded {
            kind: CapacityKind::Pairs,
            needed: 77,
        });
        assert_eq!((full.status, full.capacity_kind, full.needed), (3, 4, 77));
        for (kind, number) in [
            (CapacityKind::Bodies, 1),
            (CapacityKind::Shapes, 2),
            (CapacityKind::Assets, 3),
        ] {
            let record = ErrorRecord::of(PhysError::CapacityExceeded { kind, needed: 1 });
            assert_eq!(record.capacity_kind, number);
        }
        let small = ErrorRecord::of(PhysError::BufferTooSmall { needed: 1 << 40 });
        assert_eq!(
            (small.status, small.capacity_kind, small.needed),
            (6, 0, 1 << 40)
        );
        let image = ErrorRecord::of(PhysError::BadImage { offset: 9 });
        assert_eq!((image.status, image.offset, image.needed), (7, 9, 0));
        let plain = ErrorRecord::of(PhysError::OutOfMemory);
        assert_eq!(
            plain,
            ErrorRecord {
                status: 15,
                ..ErrorRecord::NONE
            }
        );
        let detail = full.detail();
        assert_eq!(
            (detail.struct_size, detail.status, detail.reserved),
            (256, 3, 0)
        );
        assert_eq!((detail.capacity_kind, detail.needed), (4, 77));
    }

    #[test]
    fn a_message_is_cut_at_a_character_and_ends_with_a_zero() {
        // Characters of 1, 2, 3 and 4 bytes, and every length around the limit.
        for unit in ["a", "\u{e9}", "\u{20ac}", "\u{1f600}"] {
            for lead in 0..4 {
                for count in 0..300 {
                    let text = format!("{}{}", "x".repeat(lead), unit.repeat(count));
                    let record = ErrorRecord::of_panic(&text);
                    assert_eq!(record.status, 12);
                    let end = record
                        .message
                        .iter()
                        .position(|&byte| byte == 0)
                        .expect("an ending zero");
                    let kept = core::str::from_utf8(&record.message[..end]).expect("UTF-8");
                    assert!(text.starts_with(kept), "{kept:?} is not the start");
                    assert!(record.message[end..].iter().all(|&byte| byte == 0));
                    if text.len() < MESSAGE_BYTES {
                        assert_eq!(kept, text, "a message that fits was cut");
                    } else {
                        // No more is cut than one character that did not fit.
                        assert!(end + unit.len() > MESSAGE_BYTES - 1, "{end} of {text:?}");
                    }
                }
            }
        }
    }
}
