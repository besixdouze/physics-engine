//! The handles of the C interface (`docs/phases/phase-05/PLAN.md` section 5;
//! `docs/spec/FFI.md` 2; `docs/DECISIONS.md` D-049 b).
//!
//! ```text
//! bits 63..32  generation, counted from the world's start
//! bits 31..30  kind: 0 world, 1 body, 2 shape
//! bits 29..24  the world's place in the registry
//! bits 23..0   index (0 for a world)
//! ```
//!
//! Inside the engine a handle is a generation and an index, so the first body of every world
//! is the same number. A host has only numbers: here a handle also says its kind and its
//! world, and a number of another kind or of another world is refused.
//!
//! **The identity of a world is in the generation.** A world has a start `W`: the generation
//! of its own handle. A body or a shape whose slot has the engine's generation `g` (from 1)
//! has the C generation `W + g - 1`. When the world is destroyed the next world of that place
//! starts at `W + h`, where `h` is the highest `g` the world gave out, at least 1. So the
//! generations of two worlds of one place never overlap, and no C handle is given twice in
//! the life of the process.
//!
//! Everything here is arithmetic on whole numbers, with no state: the registry keeps the two
//! starts of each place (`registry.rs`).

/// The most worlds that live at once: six bits of a handle (D-048, point 5).
pub(crate) const PLACES: usize = 64;

/// The last start that is used. A place whose next start is above it is given up
/// (PLAN.md section 5, point 5): from there on `W + g` could leave 32 bits.
pub(crate) const LAST_START: u32 = 1 << 31;

/// What a handle names. The numbers are bits 31 and 30 of the handle; 3 names nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    World = 0,
    Body = 1,
    Shape = 2,
}

const INDEX_BITS: u32 = 24;
const INDEX_MASK: u64 = (1 << INDEX_BITS) - 1;
const PLACE_SHIFT: u32 = 24;
const PLACE_MASK: u64 = 0x3F;
const KIND_SHIFT: u32 = 30;
const KIND_MASK: u64 = 0x3;
const GENERATION_SHIFT: u32 = 32;

/// The four fields of any 64-bit number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Parts {
    generation: u32,
    kind: u32,
    place: usize,
    index: u32,
}

fn parts(handle: u64) -> Parts {
    Parts {
        generation: (handle >> GENERATION_SHIFT) as u32,
        kind: ((handle >> KIND_SHIFT) & KIND_MASK) as u32,
        place: ((handle >> PLACE_SHIFT) & PLACE_MASK) as usize,
        index: (handle & INDEX_MASK) as u32,
    }
}

fn pack(generation: u32, kind: Kind, place: usize, index: u32) -> u64 {
    (u64::from(generation) << GENERATION_SHIFT)
        | ((kind as u64) << KIND_SHIFT)
        | ((place as u64 & PLACE_MASK) << PLACE_SHIFT)
        | (u64::from(index) & INDEX_MASK)
}

/// The handle of the world with the start `start` in the place `place`.
pub(crate) fn of_world(start: u32, place: usize) -> u64 {
    pack(start, Kind::World, place, 0)
}

/// The place and the start that a number names, if it can be the handle of a world: the
/// kind is 0, the index is 0 and the generation is not 0. Whether such a world lives is the
/// registry's question.
pub(crate) fn world_parts(handle: u64) -> Option<(usize, u32)> {
    let p = parts(handle);
    let is_one = p.kind == Kind::World as u32 && p.index == 0 && p.generation != 0;
    is_one.then_some((p.place, p.generation))
}

/// The C handle of a body or a shape, from the engine's handle (`generation << 32 | index`)
/// in the world with the start `start` in the place `place`. `None` if the engine's handle
/// names nothing, or if `start + g - 1` leaves 32 bits: [`has_room_for_one_more`] is asked
/// before anything is made, so that does not happen.
pub(crate) fn from_engine(start: u32, place: usize, kind: Kind, engine: u64) -> Option<u64> {
    let (generation, index) = ((engine >> 32) as u32, engine & 0xFFFF_FFFF);
    if generation == 0 || index > INDEX_MASK {
        return None;
    }
    let generation = start.checked_add(generation - 1)?;
    Some(pack(generation, kind, place, index as u32))
}

/// The engine's handle that a C handle names in the world with the start `start` in the
/// place `place`. `None` for a number of another kind, of another place, or with a
/// generation below the start: a handle of a world that lived in this place before. Whether
/// the slot lives and has that generation is the engine's check.
pub(crate) fn to_engine(start: u32, place: usize, kind: Kind, handle: u64) -> Option<u64> {
    let p = parts(handle);
    if p.kind != kind as u32 || p.place != place || p.generation < start {
        return None;
    }
    let generation = (p.generation - start).checked_add(1)?;
    Some((u64::from(generation) << 32) | u64::from(p.index))
}

/// The start of the next world of a place, after a world with the start `start` whose
/// highest generation given out was `highest` (0 if it made nothing). It stops at the top:
/// a value above [`LAST_START`] means that the place is given up.
pub(crate) fn next_start(start: u32, highest: u32) -> u32 {
    start.saturating_add(if highest == 0 { 1 } else { highest })
}

/// Whether the world can give out one more handle. The engine's generation of a new body or
/// shape is at most one more than the highest it gave out so far: a slot's generation goes
/// up by one when its body or shape is destroyed, and that one had a handle. So the next C
/// generation is at most `start + highest`, and if that leaves 32 bits the create call is
/// refused before it changes anything (PLAN.md section 5, point 5).
pub(crate) fn has_room_for_one_more(start: u32, highest: u32) -> bool {
    start.checked_add(highest).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SplitMix64 (Steele, Lea and Flood, 2014).
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        /// From `low` to `high`, both included.
        fn int(&mut self, low: u64, high: u64) -> u64 {
            low + self.next() % (high - low + 1)
        }
    }

    const KINDS: [Kind; 2] = [Kind::Body, Kind::Shape];

    #[test]
    fn the_fields_are_where_the_plan_puts_them() {
        // Written out from the table of PLAN.md section 5.
        assert_eq!(of_world(1, 0), 0x0000_0001_0000_0000);
        assert_eq!(of_world(7, 63), 0x0000_0007_3F00_0000);
        let body = from_engine(1, 0, Kind::Body, (1 << 32) | 5).expect("a handle");
        assert_eq!(body, 0x0000_0001_4000_0005);
        let shape = from_engine(10, 2, Kind::Shape, (3 << 32) | 0x00FF_FFFF).expect("a handle");
        assert_eq!(shape, 0x0000_000C_82FF_FFFF);
        // 0 is never a handle: a start is at least 1.
        assert_eq!(world_parts(0), None);
        assert_ne!(of_world(1, 0), 0);
    }

    #[test]
    fn a_handle_goes_to_the_engine_and_back() {
        let mut rng = Rng(0x0505);
        for _ in 0..20_000 {
            let start = rng.int(1, u64::from(LAST_START)) as u32;
            let place = rng.int(0, PLACES as u64 - 1) as usize;
            let kind = KINDS[rng.int(0, 1) as usize];
            let index = rng.int(0, INDEX_MASK);
            // Generations near 1, anywhere, and at the end of what fits.
            let most = u64::from(u32::MAX - start) + 1;
            let generation = [
                rng.int(1, 4),
                rng.int(1, most),
                most - rng.int(0, 3).min(most - 1),
            ][rng.int(0, 2) as usize];
            let engine = (generation << 32) | index;
            let handle = from_engine(start, place, kind, engine).expect("it fits");
            assert_eq!(to_engine(start, place, kind, handle), Some(engine));
            let p = parts(handle);
            assert_eq!(
                (p.kind, p.place, u64::from(p.index)),
                (kind as u32, place, index)
            );
            assert_eq!(u64::from(p.generation), u64::from(start) + generation - 1);
            // Another kind, another place, a world of this place that started later.
            let other = KINDS[1 - (kind as usize - 1)];
            assert_eq!(to_engine(start, place, other, handle), None);
            assert_eq!(to_engine(start, place, Kind::World, handle), None);
            assert_eq!(to_engine(start, (place + 1) % PLACES, kind, handle), None);
            if let Some(later) = p.generation.checked_add(1) {
                assert_eq!(to_engine(later, place, kind, handle), None);
            }
            // And one generation more than fits is refused, not wrapped.
            let too_far = ((most + 1) << 32) | index;
            if most < u64::from(u32::MAX) {
                assert_eq!(from_engine(start, place, kind, too_far), None);
            }
        }
        // The engine's "none", and an index of more than 24 bits.
        assert_eq!(from_engine(1, 0, Kind::Body, 0), None);
        assert_eq!(from_engine(1, 0, Kind::Body, 5), None);
        assert_eq!(from_engine(1, 0, Kind::Body, (1 << 32) | (1 << 24)), None);
    }

    #[test]
    fn only_a_whole_world_handle_names_a_world() {
        let mut rng = Rng(0x0506);
        for _ in 0..20_000 {
            let start = rng.int(1, u64::from(u32::MAX)) as u32;
            let place = rng.int(0, PLACES as u64 - 1) as usize;
            let handle = of_world(start, place);
            assert_eq!(world_parts(handle), Some((place, start)));
            // Any index, any other kind, the generation 0.
            let index = rng.int(1, INDEX_MASK);
            assert_eq!(world_parts(handle | index), None);
            for kind in 1..=3u64 {
                assert_eq!(world_parts(handle | (kind << KIND_SHIFT)), None);
            }
            assert_eq!(world_parts(handle & 0xFFFF_FFFF), None);
        }
    }

    /// Worlds follow one another in one place, each giving out generations up to a highest
    /// one. No C generation is used by two of them, the world handles included.
    #[test]
    fn the_worlds_of_one_place_never_share_a_generation() {
        let mut rng = Rng(0x0507);
        for _ in 0..200 {
            let mut start = 1u32;
            // The highest C generation any earlier world of the place used.
            let mut used_up_to = 0u64;
            for _ in 0..200 {
                if start > LAST_START {
                    break;
                }
                let highest = [0, 1, rng.int(0, 3), rng.int(0, 70_000), rng.int(0, 1 << 31)]
                    [rng.int(0, 4) as usize] as u32;
                if !has_room_for_one_more(start, highest) {
                    break;
                }
                assert!(
                    u64::from(start) > used_up_to,
                    "a world starts at {start}, and {used_up_to} was used before"
                );
                // The world's own handle has the start; its things go up to start + highest - 1.
                let last = u64::from(start) + u64::from(highest.max(1)) - 1;
                assert!(last <= u64::from(u32::MAX));
                used_up_to = last;
                start = next_start(start, highest);
            }
        }
        // At the top the start stays above the last one that is used: the place is given up.
        assert!(next_start(LAST_START, 1) > LAST_START);
        assert_eq!(next_start(u32::MAX, 5), u32::MAX);
        assert_eq!(next_start(1, 0), 2);
        assert_eq!(next_start(1, 1), 2);
        assert_eq!(next_start(5, 70_000), 70_005);
    }

    #[test]
    fn a_world_stops_giving_out_handles_before_one_would_wrap() {
        // start + highest is the largest generation the next handle can have.
        assert!(has_room_for_one_more(1, 0));
        assert!(has_room_for_one_more(LAST_START, (1 << 31) - 1));
        assert!(!has_room_for_one_more(LAST_START, 1 << 31));
        assert!(has_room_for_one_more(1, u32::MAX - 1));
        assert!(!has_room_for_one_more(2, u32::MAX - 1));
        // What is allowed does fit, at the edge.
        let last = from_engine(LAST_START, 0, Kind::Body, u64::from(1u32 << 31) << 32);
        assert_eq!(last.map(|h| h >> 32), Some(u64::from(u32::MAX)));
        let over = from_engine(LAST_START, 0, Kind::Body, ((1u64 << 31) + 1) << 32);
        assert_eq!(over, None);
    }
}
