//! Assets, the in-process rollback snapshot and the schema of the portable image
//! (`docs/spec/NETCODE.md` 2 to 6; `docs/spec/SNAPSHOT.md`).

use crate::error::PhysError;
use phys_math::Vec3;

/// The game's own number for an asset (`NETCODE.md` 4).
pub type AssetId = u64;

/// FNV-1a over the asset's input data and the builder's version (`NETCODE.md` 4).
pub type AssetHash = u64;

/// The assets a loader of a portable image may use: every asset an image names must be
/// registered here with the same ID and content hash (`NETCODE.md` 4).
#[derive(Debug)]
pub struct AssetTable {
    _private: (),
}

impl AssetTable {
    /// A table with room for `capacity` assets.
    pub fn new(_capacity: u32) -> Result<AssetTable, PhysError> {
        unimplemented!()
    }

    /// As `World::register_hull`.
    pub fn register_hull(
        &mut self,
        _id: AssetId,
        _points: &[Vec3],
    ) -> Result<AssetHash, PhysError> {
        unimplemented!()
    }
}

/// The in-process snapshot: copies of a world's arrays in buffers that it owns and reuses
/// (`NETCODE.md` 2). It is a Rust value, never bytes from outside.
#[derive(Debug)]
pub struct RollbackSnapshot {
    _private: (),
}

impl RollbackSnapshot {
    /// An empty snapshot. Its buffers grow on the first save.
    pub fn new() -> RollbackSnapshot {
        unimplemented!()
    }
}

impl Default for RollbackSnapshot {
    fn default() -> Self {
        unimplemented!()
    }
}

/// How a field of the portable image is stored. Everything is little-endian; a float is
/// its raw bits (`docs/spec/SNAPSHOT.md` 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    /// 4 bytes.
    U32,
    /// 8 bytes.
    U64,
    /// 4 bytes.
    F32,
    /// 12 bytes: x, y, z.
    Vec3,
    /// 16 bytes: x, y, z, w.
    Quat,
}

/// One field of a record: its name, how it is stored, and its offset in the record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldSchema {
    pub name: &'static str,
    pub kind: FieldKind,
    pub offset: u32,
}

/// One part of a section (`SNAPSHOT.md` 3). If `counted` is false the part is one record
/// of `record_len` bytes. If it is true the part is a `u32` count and then that many
/// records. The fields cover the record exactly: no gap, no overlap, no padding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartSchema {
    pub name: &'static str,
    pub counted: bool,
    pub record_len: u32,
    pub fields: &'static [FieldSchema],
}

/// One state section of the portable image: its number in `NETCODE.md` 3 (2 to 10) and its
/// parts in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SectionSchema {
    pub id: u32,
    pub name: &'static str,
    pub parts: &'static [PartSchema],
}

/// The schema of the state sections (2 to 10) of the image format this build writes, in
/// order. `write_image`, `read_image`, both snapshot kinds and the state hash are generated
/// from the same list, so a field cannot be saved and not hashed (`SNAPSHOT.md` 4;
/// AT-03-08).
pub fn image_schema() -> &'static [SectionSchema] {
    unimplemented!()
}
