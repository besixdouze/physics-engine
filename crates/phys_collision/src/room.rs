//! Memory that is asked for and can be refused (`docs/phases/phase-05/PLAN.md` section 7).
//!
//! A `Vec` that grows by `push`, `resize`, `with_capacity` or `vec![]` ends the process when
//! the system has no memory. A host that loads this engine as a library must get an answer
//! instead. So everything in this crate that takes memory in a call a host can reach takes
//! it through the functions here: they reserve with `try_reserve` or `try_reserve_exact`,
//! and only then write into the room they got, which takes no memory.

/// The system gave no memory for the room that was asked for. Nothing was changed, except
/// that a list may hold more room than before, which nothing can see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoMemory;

/// Room in `list` for `count` entries in all, whatever it holds now. Exactly that much is
/// asked for, so a capacity costs what it says.
pub(crate) fn make_room<T>(list: &mut Vec<T>, count: usize) -> Result<(), NoMemory> {
    list.try_reserve_exact(count.saturating_sub(list.len()))
        .map_err(|_| NoMemory)
}

/// Adds one entry. The list grows as `push` grows it, by a share of its length, so a long
/// list is not asked for one entry at a time.
pub(crate) fn push<T>(list: &mut Vec<T>, value: T) -> Result<(), NoMemory> {
    list.try_reserve(1).map_err(|_| NoMemory)?;
    // The room is there: this takes none.
    list.push(value);
    Ok(())
}

/// A list of `count` entries, each `value`.
pub(crate) fn filled<T: Clone>(value: T, count: usize) -> Result<Vec<T>, NoMemory> {
    let mut list = Vec::new();
    make_room(&mut list, count)?;
    // Within the room: this takes none.
    list.resize(count, value);
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the three give is what `Vec` gives when there is memory, and a refusal that
    /// changes nothing when the room cannot exist.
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

                assert_eq!(filled(3u8, count), Ok(vec![3u8; count]));
            }
            let mut list: Vec<u64> = (0..held as u64).collect();
            let mut same: Vec<u64> = list.clone();
            for k in 0..200 {
                assert_eq!(push(&mut list, k), Ok(()));
                same.push(k);
                assert_eq!(list, same);
            }
            // More entries of 8 bytes than an address space holds.
            let before = list.clone();
            for count in [usize::MAX, usize::MAX / 8 + 1, isize::MAX as usize / 8 + 1] {
                assert_eq!(make_room(&mut list, count), Err(NoMemory));
                assert_eq!(filled(0u64, count), Err(NoMemory));
                assert_eq!(list, before);
            }
        }
    }
}
