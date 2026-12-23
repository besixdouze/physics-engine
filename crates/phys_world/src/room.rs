//! Memory that is asked for and can be refused (`docs/phases/phase-05/PLAN.md` section 7;
//! `docs/spec/ARCHITECTURE.md` section 7, code 15).
//!
//! A `Vec` that grows by `push`, `resize`, `with_capacity`, `vec![]` or `collect` ends the
//! process when the system has no memory. A game, and an editor with unsaved work, loads
//! this engine as a library: it must get `OutOfMemory` and go on. So every call of a world
//! that takes memory takes it through the functions here, which reserve with
//! `try_reserve_exact` or `try_reserve`, and writes only into room it has got. The calls
//! reserve all they need before they change anything, so a refusal leaves the world, the
//! table or the snapshot as it was.
//!
//! `phys_collision` has the same three functions for its own lists (`room.rs` there).

use crate::error::PhysError;

/// Room in `list` for `count` entries in all, whatever it holds now. Exactly that much is
/// asked for: a capacity costs what it says.
pub(crate) fn make_room<T>(list: &mut Vec<T>, count: usize) -> Result<(), PhysError> {
    list.try_reserve_exact(count.saturating_sub(list.len()))
        .map_err(|_| PhysError::OutOfMemory)
}

/// An empty list with room for `count` entries.
pub(crate) fn with_room<T>(count: usize) -> Result<Vec<T>, PhysError> {
    let mut list = Vec::new();
    make_room(&mut list, count)?;
    Ok(list)
}

/// Room for one more entry. The list grows as `push` grows it, by a share of its length.
pub(crate) fn room_for_one<T>(list: &mut Vec<T>) -> Result<(), PhysError> {
    list.try_reserve(1).map_err(|_| PhysError::OutOfMemory)
}

/// A list of `count` entries, each `value`.
pub(crate) fn filled<T: Clone>(value: T, count: usize) -> Result<Vec<T>, PhysError> {
    let mut list = with_room(count)?;
    // Within the room: this takes none.
    list.resize(count, value);
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With memory they give what `Vec` gives. Room that no machine has is refused with
    /// `OutOfMemory`, and the list is what it was.
    #[test]
    fn room_is_given_or_refused_and_nothing_else_changes() {
        for held in [0usize, 1, 5, 64] {
            for count in [0usize, 1, held, held + 1, 1000] {
                let mut list: Vec<u64> = (0..held as u64).collect();
                let before = list.clone();
                assert_eq!(make_room(&mut list, count), Ok(()));
                assert!(list.capacity() >= count);
                assert_eq!(list, before);
                let room = list.capacity();
                while list.len() < count {
                    list.push(7);
                }
                assert_eq!(list.capacity(), room, "what was reserved is enough");

                let empty: Vec<u64> = with_room(count).expect("memory");
                assert!(empty.is_empty() && empty.capacity() >= count);
                assert_eq!(filled(3u8, count), Ok(vec![3u8; count]));
            }
            let mut list: Vec<u64> = (0..held as u64).collect();
            for k in 0..200 {
                let before = list.clone();
                assert_eq!(room_for_one(&mut list), Ok(()));
                assert_eq!(list, before);
                let room = list.capacity();
                list.push(k);
                assert_eq!(list.capacity(), room);
            }
            // More entries of 8 bytes than an address space holds.
            let before = list.clone();
            for count in [usize::MAX, usize::MAX / 8 + 1, isize::MAX as usize / 8 + 1] {
                assert_eq!(make_room(&mut list, count), Err(PhysError::OutOfMemory));
                assert_eq!(with_room::<u64>(count).err(), Some(PhysError::OutOfMemory));
                assert_eq!(filled(0u64, count), Err(PhysError::OutOfMemory));
                assert_eq!(list, before);
            }
        }
    }
}
