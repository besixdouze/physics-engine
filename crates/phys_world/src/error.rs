//! The one error type of the public API (`docs/spec/ARCHITECTURE.md` section 7).

/// Which capacity a call ran into (`ARCHITECTURE.md` section 8). Later phases add kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapacityKind {
    Bodies,
    Shapes,
    Assets,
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
    /// 9: an asset the image names is not registered.
    AssetMissing,
    /// 10: same asset ID, different content hash.
    AssetMismatch,
    /// 11: a state value became NaN or infinite. The world is poisoned.
    NonFinite,
    /// 12: a Rust panic was caught at the boundary (FFI).
    Panic,
    /// 13: the calling thread's float settings would change results (FFI).
    FpEnvironment,
    /// 14: a valid request this build cannot do.
    Unsupported,
}

impl PhysError {
    /// The fixed number of `ARCHITECTURE.md` section 7 (1 to 14).
    pub fn code(self) -> u32 {
        unimplemented!()
    }
}
