//! The one error type of the public API (`docs/spec/ARCHITECTURE.md` section 7).

/// Which capacity a call ran into (`ARCHITECTURE.md` section 8). Later phases add kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapacityKind {
    Bodies,
    Shapes,
    Assets,
    /// Candidate pairs of one step (`ARCHITECTURE.md` section 8). `World::step` names it.
    Pairs,
}

/// Every way a call can fail. The numbers of `ARCHITECTURE.md` section 7 are fixed and the
/// C ABI reuses them; [`PhysError::code`] gives them. Code 0 is success and has no variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysError {
    /// 1: null, stale, wrong kind, wrong world.
    InvalidHandle,
    /// 2: NaN, infinity, out of range, bad shape data.
    InvalidArgument,
    /// 3: a capacity is full. Carries the kind and the count needed.
    CapacityExceeded { kind: CapacityKind, needed: u32 },
    /// 4: an earlier `NonFinite` or panic. Restore or destroy the world.
    WorldPoisoned,
    /// 5: another call is using this world (FFI).
    Busy,
    /// 6: the caller's buffer is too small. Carries the size needed, in bytes or entries.
    BufferTooSmall { needed: u64 },
    /// 7: a portable image failed validation. Carries the byte offset where.
    BadImage { offset: u64 },
    /// 8: image format, determinism or layout version not supported.
    VersionMismatch,
    /// 9: an asset that an image, a rollback snapshot or a hull shape names is not
    /// registered.
    AssetMissing,
    /// 10: same asset ID, different content hash.
    AssetMismatch,
    /// 11: a state value became NaN or infinite. The world is poisoned.
    NonFinite,
    /// 12: a Rust panic was caught at the boundary (FFI).
    Panic,
    /// 13: the calling thread's float settings would change results (FFI).
    FpEnvironment,
    /// 14: a valid request this build cannot do. Today: a step at the last tick number; a
    /// force, a torque or an impulse on a dynamic body with no mass; an overlap query with
    /// a capsule or a hull. `ARCHITECTURE.md` section 7 has the whole list.
    Unsupported,
    /// 15: the system has no memory for the capacities or the copy that was asked for.
    /// Nothing changed. The calls that can give it are the ones that take memory:
    /// `World::new`, `World::reserve`, `World::read_image`, `register_hull` of a world and
    /// of an asset table, and `World::save_rollback` (`docs/phases/phase-05/PLAN.md`
    /// section 7; `room.rs`). `World::step` takes no memory and never gives it.
    OutOfMemory,
}

impl PhysError {
    /// The fixed number of `ARCHITECTURE.md` section 7 (1 to 15).
    pub fn code(self) -> u32 {
        match self {
            PhysError::InvalidHandle => 1,
            PhysError::InvalidArgument => 2,
            PhysError::CapacityExceeded { .. } => 3,
            PhysError::WorldPoisoned => 4,
            PhysError::Busy => 5,
            PhysError::BufferTooSmall { .. } => 6,
            PhysError::BadImage { .. } => 7,
            PhysError::VersionMismatch => 8,
            PhysError::AssetMissing => 9,
            PhysError::AssetMismatch => 10,
            PhysError::NonFinite => 11,
            PhysError::Panic => 12,
            PhysError::FpEnvironment => 13,
            PhysError::Unsupported => 14,
            PhysError::OutOfMemory => 15,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_codes_are_the_table_of_architecture_md_7() {
        // Written out from the table: number, name.
        let table = [
            (1, PhysError::InvalidHandle),
            (2, PhysError::InvalidArgument),
            (
                3,
                PhysError::CapacityExceeded {
                    kind: CapacityKind::Shapes,
                    needed: 9,
                },
            ),
            (4, PhysError::WorldPoisoned),
            (5, PhysError::Busy),
            (6, PhysError::BufferTooSmall { needed: 77 }),
            (7, PhysError::BadImage { offset: 5 }),
            (8, PhysError::VersionMismatch),
            (9, PhysError::AssetMissing),
            (10, PhysError::AssetMismatch),
            (11, PhysError::NonFinite),
            (12, PhysError::Panic),
            (13, PhysError::FpEnvironment),
            (14, PhysError::Unsupported),
            (15, PhysError::OutOfMemory),
        ];
        for (code, error) in table {
            assert_eq!(error.code(), code, "{error:?}");
        }
        // What an error carries does not change its number.
        for kind in [
            CapacityKind::Bodies,
            CapacityKind::Shapes,
            CapacityKind::Assets,
        ] {
            for needed in [0, 1, u32::MAX] {
                assert_eq!(PhysError::CapacityExceeded { kind, needed }.code(), 3);
            }
        }
        for n in [0, 1, u64::MAX] {
            assert_eq!(PhysError::BufferTooSmall { needed: n }.code(), 6);
            assert_eq!(PhysError::BadImage { offset: n }.code(), 7);
        }
    }
}
