//! Assets, the in-process rollback snapshot and the schema of the portable image
//! (`docs/spec/NETCODE.md` 2 to 6; `docs/spec/SNAPSHOT.md`).
//!
//! **One list, four users** (`SNAPSHOT.md` 3). Each record of the image is declared once,
//! with the `record!` macro below: a list of field names and types. From that one list the
//! macro makes the row type, the schema entry (name, kind, offset), the writer and the
//! reader. `World::write_state` writes sections 2 to 10 through the rows into a [`Sink`];
//! the portable image, the state hash and the rollback snapshot are that one function with
//! three sinks. So a field that is saved is hashed, and a field that is not in the list
//! does not exist for any of them.

use crate::error::{CapacityKind, PhysError};
use crate::room::{make_room, room_for_one};
use phys_collision::{BoxTrees, HullAsset, HullError, MeshReport};
use phys_math::fnv::Fnv1a;
use phys_math::{Aabb, Quat, Vec3};

/// The game's own number for an asset (`NETCODE.md` 4).
pub type AssetId = u64;

/// FNV-1a over the asset's input data and the builder's version (`NETCODE.md` 4).
pub type AssetHash = u64;

// ---- The frame (SNAPSHOT.md 2) -------------------------------------------------------------

/// "PHYSIMG" and a zero.
pub(crate) const MAGIC: [u8; 8] = *b"PHYSIMG\0";
/// "PHYSEND" and a zero.
pub(crate) const END_MAGIC: [u8; 8] = *b"PHYSEND\0";
/// The byte layout this build writes and the only one it reads (`NETCODE.md` 5). Version 2
/// since Phase 4: a shape record holds its enlarged box (`docs/DECISIONS.md` D-042).
/// Version 3 since Phase 5: a body record holds the mass the host set (D-048).
pub(crate) const IMAGE_FORMAT_VERSION: u32 = 3;
/// `docs/spec/DETERMINISM.md` 1: "A number compiled into the engine. It changes whenever a
/// change could alter results". 2 since Phase 4: the same commands give another state hash
/// (the boxes are in it) than a build of version 1 gives. 3 since Phase 5, for the same
/// reason: the set mass is in the hash.
pub(crate) const DETERMINISM_VERSION: u32 = 3;
/// Written into the header; the loader does not judge it (`NETCODE.md` 5 names the image
/// format version and the determinism version as the two that decide). It and the
/// determinism version fix the record layouts ([`layout_signature`]); a record changed in
/// Phase 4 (2) and in Phase 5 (3).
pub(crate) const ENGINE_VERSION: u32 = 3;
/// Header, nine state sections, end marker.
pub(crate) const SECTION_COUNT: usize = 11;
/// Sections 2 to 10.
pub(crate) const STATE_SECTIONS: usize = 9;
/// The header: 40 bytes and a table of 11 entries of 24 bytes.
pub(crate) const HEADER_LEN: u64 = 40 + 24 * SECTION_COUNT as u64;
/// The end marker: its magic and the total length again.
pub(crate) const END_LEN: u64 = 16;
/// The `kind` of an asset row: a convex hull. The only kind of format versions 1 to 3.
pub(crate) const ASSET_KIND_HULL: u32 = 0;

/// The layout signature of `NETCODE.md` 2: a hash of the engine version and the
/// determinism version, which fix the record layouts. Every rollback snapshot carries the
/// one of the build that wrote it, and `restore_rollback` compares it first.
pub(crate) fn layout_signature() -> u64 {
    let mut hash = Fnv1a::new();
    hash.write_u32(ENGINE_VERSION);
    hash.write_u32(DETERMINISM_VERSION);
    hash.finish()
}

// ---- The schema types (public) -------------------------------------------------------------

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

impl FieldKind {
    /// The bytes a field of this kind takes.
    pub(crate) const fn len(self) -> u32 {
        match self {
            FieldKind::U32 | FieldKind::F32 => 4,
            FieldKind::U64 => 8,
            FieldKind::Vec3 => 12,
            FieldKind::Quat => 16,
        }
    }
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

// ---- Writing and reading one field ---------------------------------------------------------

/// Where the bytes of the state go: a buffer, a hash or a snapshot.
pub(crate) trait Sink {
    fn put(&mut self, bytes: &[u8]);
}

/// The state hash: FNV-1a over the bytes as they are written.
impl Sink for Fnv1a {
    fn put(&mut self, bytes: &[u8]) {
        self.write(bytes);
    }
}

/// A list that grows as it is written, for the unit tests only. The engine never writes
/// the state into one: a list that grows ends the process when there is no memory. A
/// rollback save takes its room first and writes into it through [`SliceSink`].
#[cfg(test)]
impl Sink for Vec<u8> {
    fn put(&mut self, bytes: &[u8]) {
        self.extend_from_slice(bytes);
    }
}

/// The caller's buffer of `write_image`. The length is checked before the first byte is
/// written; bytes that would not fit are counted and not written, and
/// [`SliceSink::written`] then says more than the buffer holds.
pub(crate) struct SliceSink<'a> {
    out: &'a mut [u8],
    at: usize,
}

impl<'a> SliceSink<'a> {
    pub(crate) fn new(out: &'a mut [u8]) -> SliceSink<'a> {
        SliceSink { out, at: 0 }
    }

    /// The bytes given to the sink so far.
    pub(crate) fn written(&self) -> usize {
        self.at
    }
}

impl Sink for SliceSink<'_> {
    fn put(&mut self, bytes: &[u8]) {
        let end = self.at.saturating_add(bytes.len());
        if let Some(room) = self.out.get_mut(self.at..end) {
            room.copy_from_slice(bytes);
        }
        self.at = end;
    }
}

/// The bytes of one record, read front to back.
///
/// A record shorter than its fields reads as zeros where the bytes are missing. That is
/// not reached: [`walk`] cuts every part into records of exactly the schema's length
/// before one is read, and the schema's fields cover that length exactly (unit test
/// `every_record_reads_exactly_its_length`). The loader may never panic on bytes from
/// outside (`NETCODE.md` 6), so there is no panic here either.
pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader { bytes }
    }

    fn take<const N: usize>(&mut self) -> [u8; N] {
        match self.bytes.split_first_chunk::<N>() {
            Some((head, rest)) => {
                self.bytes = rest;
                *head
            }
            None => {
                self.bytes = &[];
                [0; N]
            }
        }
    }
}

/// A type that can be a field of a record.
pub(crate) trait Field: Copy {
    const KIND: FieldKind;
    fn put<S: Sink>(&self, sink: &mut S);
    fn get(reader: &mut Reader<'_>) -> Self;
}

impl Field for u32 {
    const KIND: FieldKind = FieldKind::U32;
    fn put<S: Sink>(&self, sink: &mut S) {
        sink.put(&self.to_le_bytes());
    }
    fn get(reader: &mut Reader<'_>) -> u32 {
        u32::from_le_bytes(reader.take())
    }
}

impl Field for u64 {
    const KIND: FieldKind = FieldKind::U64;
    fn put<S: Sink>(&self, sink: &mut S) {
        sink.put(&self.to_le_bytes());
    }
    fn get(reader: &mut Reader<'_>) -> u64 {
        u64::from_le_bytes(reader.take())
    }
}

/// A float is its raw bits: a NaN's payload and the sign of a zero are kept both ways.
impl Field for f32 {
    const KIND: FieldKind = FieldKind::F32;
    fn put<S: Sink>(&self, sink: &mut S) {
        sink.put(&self.to_bits().to_le_bytes());
    }
    fn get(reader: &mut Reader<'_>) -> f32 {
        f32::from_bits(u32::from_le_bytes(reader.take()))
    }
}

impl Field for Vec3 {
    const KIND: FieldKind = FieldKind::Vec3;
    fn put<S: Sink>(&self, sink: &mut S) {
        self.x.put(sink);
        self.y.put(sink);
        self.z.put(sink);
    }
    fn get(reader: &mut Reader<'_>) -> Vec3 {
        let x = f32::get(reader);
        let y = f32::get(reader);
        let z = f32::get(reader);
        Vec3::new(x, y, z)
    }
}

impl Field for Quat {
    const KIND: FieldKind = FieldKind::Quat;
    fn put<S: Sink>(&self, sink: &mut S) {
        self.x.put(sink);
        self.y.put(sink);
        self.z.put(sink);
        self.w.put(sink);
    }
    fn get(reader: &mut Reader<'_>) -> Quat {
        let x = f32::get(reader);
        let y = f32::get(reader);
        let z = f32::get(reader);
        let w = f32::get(reader);
        Quat { x, y, z, w }
    }
}

/// Gives every field its offset: each begins where the one before ends.
const fn layout<const N: usize>(fields: [(&'static str, FieldKind); N]) -> [FieldSchema; N] {
    let mut out = [FieldSchema {
        name: "",
        kind: FieldKind::U32,
        offset: 0,
    }; N];
    let mut offset = 0u32;
    let mut i = 0;
    while i < N {
        out[i] = FieldSchema {
            name: fields[i].0,
            kind: fields[i].1,
            offset,
        };
        offset += fields[i].1.len();
        i += 1;
    }
    out
}

/// The length of a record: where its last field ends.
const fn record_len(fields: &[FieldSchema]) -> u32 {
    let mut len = 0u32;
    let mut i = 0;
    while i < fields.len() {
        len += fields[i].kind.len();
        i += 1;
    }
    len
}

/// Declares one record of the image. The fields are written and read in the order given,
/// which is the order of their offsets.
macro_rules! record {
    ($(#[$doc:meta])* $row:ident { $($(#[$field_doc:meta])* $field:ident : $kind:ty),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub(crate) struct $row {
            $($(#[$field_doc])* pub(crate) $field: $kind,)+
        }

        impl $row {
            /// The fields in image order: name, kind, offset.
            pub(crate) const FIELDS: &'static [FieldSchema] =
                &layout([$((stringify!($field), <$kind as Field>::KIND)),+]);
            /// The bytes of one record.
            pub(crate) const LEN: u32 = record_len(Self::FIELDS);

            pub(crate) fn write<S: Sink>(&self, sink: &mut S) {
                $(Field::put(&self.$field, sink);)+
            }

            /// Reads one record from exactly [`Self::LEN`] bytes.
            pub(crate) fn read(record: &[u8]) -> $row {
                let mut reader = Reader::new(record);
                $(let $field = <$kind as Field>::get(&mut reader);)+
                $row { $($field,)+ }
            }
        }
    };
}

record! {
    /// Section 2: the tick and the settings that affect results.
    WorldRow {
        tick: u64,
        tick_nanos: u64,
        substeps: u32,
        gravity: Vec3,
    }
}

record! {
    /// Section 3: one asset slot. The asset's data is not in the image (`NETCODE.md` 4).
    AssetRow {
        id: u64,
        content_hash: u64,
        /// [`ASSET_KIND_HULL`].
        kind: u32,
    }
}

record! {
    /// Section 4: one body slot. A slot that is not in use holds its generation and zeros.
    BodyRow {
        generation: u32,
        in_use: u32,
        flags: u32,
        first_shape: u32,
        user_tag: u64,
        position: Vec3,
        orientation: Quat,
        linear_velocity: Vec3,
        angular_velocity: Vec3,
        force: Vec3,
        torque: Vec3,
        inverse_mass: f32,
        inverse_inertia: Vec3,
        principal_rotation: Quat,
        center_of_mass: Vec3,
        gravity_scale: f32,
        linear_damping: f32,
        angular_damping: f32,
        /// Format version 3: the kilograms the host set, or 0 for "from the shapes".
        set_mass: f32,
    }
}

record! {
    /// Sections 5 and 7, and the second part of section 8: one entry of a free list.
    SlotRow {
        slot: u32,
    }
}

record! {
    /// Section 6: one shape slot. A slot that is not in use holds its generation and zeros.
    ShapeRow {
        generation: u32,
        in_use: u32,
        kind: u32,
        asset_slot: u32,
        size: Vec3,
        local_position: Vec3,
        local_rotation: Quat,
        density: f32,
        static_friction: f32,
        kinetic_friction: f32,
        restitution: f32,
        body: u32,
        next_shape: u32,
        /// The enlarged box the last refit stored (`MATH.md` 5.2).
        aabb_min: Vec3,
        aabb_max: Vec3,
    }
}

impl BodyRow {
    /// A slot that is not in use: its generation, and zero in every other field.
    pub(crate) fn free(generation: u32) -> BodyRow {
        let zero_quat = Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        };
        BodyRow {
            generation,
            in_use: 0,
            flags: 0,
            first_shape: 0,
            user_tag: 0,
            position: Vec3::ZERO,
            orientation: zero_quat,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            force: Vec3::ZERO,
            torque: Vec3::ZERO,
            inverse_mass: 0.0,
            inverse_inertia: Vec3::ZERO,
            principal_rotation: zero_quat,
            center_of_mass: Vec3::ZERO,
            gravity_scale: 0.0,
            linear_damping: 0.0,
            angular_damping: 0.0,
            set_mass: 0.0,
        }
    }
}

impl ShapeRow {
    /// A slot that is not in use: its generation, and zero in every other field.
    pub(crate) fn free(generation: u32) -> ShapeRow {
        ShapeRow {
            generation,
            in_use: 0,
            kind: 0,
            asset_slot: 0,
            size: Vec3::ZERO,
            local_position: Vec3::ZERO,
            local_rotation: Quat {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                w: 0.0,
            },
            density: 0.0,
            static_friction: 0.0,
            kinetic_friction: 0.0,
            restitution: 0.0,
            body: 0,
            next_shape: 0,
            aabb_min: Vec3::ZERO,
            aabb_max: Vec3::ZERO,
        }
    }

    pub(crate) fn aabb(&self) -> Aabb {
        Aabb {
            min: self.aabb_min,
            max: self.aabb_max,
        }
    }
}

const fn counted(
    name: &'static str,
    record_len: u32,
    fields: &'static [FieldSchema],
) -> PartSchema {
    PartSchema {
        name,
        counted: true,
        record_len,
        fields,
    }
}

/// The parts of the image in order, by their place in [`walk`]'s result.
pub(crate) const PART_WORLD: usize = 0;
pub(crate) const PART_ASSETS: usize = 1;
pub(crate) const PART_BODIES: usize = 2;
pub(crate) const PART_BODY_FREE: usize = 3;
pub(crate) const PART_SHAPES: usize = 4;
pub(crate) const PART_SHAPE_FREE: usize = 5;
/// All parts of sections 2 to 10: six with data, and four that later phases fill.
pub(crate) const PART_COUNT: usize = 10;
/// The first section whose parts hold nothing in format version 3 (`SNAPSHOT.md` 4:
/// sections 8, 9 and 10, "count 0").
const FIRST_EMPTY_SECTION: u32 = 8;

static SCHEMA: [SectionSchema; STATE_SECTIONS] = [
    SectionSchema {
        id: 2,
        name: "world",
        parts: &[PartSchema {
            name: "world",
            counted: false,
            record_len: WorldRow::LEN,
            fields: WorldRow::FIELDS,
        }],
    },
    SectionSchema {
        id: 3,
        name: "assets",
        parts: &[counted("assets", AssetRow::LEN, AssetRow::FIELDS)],
    },
    SectionSchema {
        id: 4,
        name: "bodies",
        parts: &[counted("bodies", BodyRow::LEN, BodyRow::FIELDS)],
    },
    SectionSchema {
        id: 5,
        name: "body_free",
        parts: &[counted("body_free", SlotRow::LEN, SlotRow::FIELDS)],
    },
    SectionSchema {
        id: 6,
        name: "shapes",
        parts: &[counted("shapes", ShapeRow::LEN, ShapeRow::FIELDS)],
    },
    SectionSchema {
        id: 7,
        name: "shape_free",
        parts: &[counted("shape_free", SlotRow::LEN, SlotRow::FIELDS)],
    },
    SectionSchema {
        id: 8,
        name: "joints",
        parts: &[
            counted("joints", 0, &[]),
            counted("joint_free", SlotRow::LEN, SlotRow::FIELDS),
        ],
    },
    SectionSchema {
        id: 9,
        name: "manifolds",
        parts: &[counted("manifolds", 0, &[])],
    },
    SectionSchema {
        id: 10,
        name: "events",
        parts: &[counted("events", 0, &[])],
    },
];

/// The schema of the state sections (2 to 10) of the image format this build writes, in
/// order. `write_image`, `read_image`, both snapshot kinds and the state hash are generated
/// from the same list, so a field cannot be saved and not hashed (`SNAPSHOT.md` 4;
/// AT-03-08).
pub fn image_schema() -> &'static [SectionSchema] {
    &SCHEMA
}

// ---- Writing the frame ---------------------------------------------------------------------

/// The numbers of records the state sections hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Counts {
    pub(crate) assets: u32,
    pub(crate) bodies: u32,
    pub(crate) body_free: u32,
    pub(crate) shapes: u32,
    pub(crate) shape_free: u32,
}

impl Counts {
    /// The count of each part, in the order of the schema. The parts of sections 8 to 10
    /// hold nothing in format version 3.
    fn of_part(&self, part: usize) -> u32 {
        match part {
            PART_ASSETS => self.assets,
            PART_BODIES => self.bodies,
            PART_BODY_FREE => self.body_free,
            PART_SHAPES => self.shapes,
            PART_SHAPE_FREE => self.shape_free,
            _ => 0,
        }
    }

    /// The length of each state section in bytes, from the schema: a part that is not
    /// counted is one record, a counted part is 4 bytes and its records.
    pub(crate) fn section_lengths(&self) -> [u64; STATE_SECTIONS] {
        let mut lengths = [0u64; STATE_SECTIONS];
        let mut part = 0usize;
        for (length, section) in lengths.iter_mut().zip(&SCHEMA) {
            for schema in section.parts {
                *length += if schema.counted {
                    4 + u64::from(self.of_part(part)) * u64::from(schema.record_len)
                } else {
                    u64::from(schema.record_len)
                };
                part += 1;
            }
        }
        lengths
    }

    /// The bytes of sections 2 to 10 together.
    pub(crate) fn state_len(&self) -> u64 {
        self.section_lengths().iter().sum()
    }

    /// The bytes of the whole image.
    pub(crate) fn image_len(&self) -> u64 {
        HEADER_LEN + self.state_len() + END_LEN
    }
}

/// Writes the header of an image whose state sections have these counts
/// (`SNAPSHOT.md` 2).
pub(crate) fn write_header<S: Sink>(sink: &mut S, counts: &Counts) {
    let lengths = counts.section_lengths();
    let total = counts.image_len();
    sink.put(&MAGIC);
    IMAGE_FORMAT_VERSION.put(sink);
    DETERMINISM_VERSION.put(sink);
    ENGINE_VERSION.put(sink);
    0u32.put(sink); // flags
    total.put(sink);
    (SECTION_COUNT as u32).put(sink);
    0u32.put(sink); // reserved
    let mut entry = |number: u32, offset: u64, length: u64| {
        number.put(sink);
        0u32.put(sink); // reserved
        offset.put(sink);
        length.put(sink);
    };
    // Section 1 is the header itself; the others follow each other with no gap.
    entry(1, 0, HEADER_LEN);
    let mut offset = HEADER_LEN;
    for (index, length) in lengths.iter().enumerate() {
        entry(index as u32 + 2, offset, *length);
        offset += length;
    }
    entry(SECTION_COUNT as u32, offset, END_LEN);
}

/// Writes the end marker: its magic and the total length again.
pub(crate) fn write_end<S: Sink>(sink: &mut S, counts: &Counts) {
    sink.put(&END_MAGIC);
    counts.image_len().put(sink);
}

/// Writes the count in front of a counted part.
pub(crate) fn write_count<S: Sink>(sink: &mut S, count: u32) {
    count.put(sink);
}

// ---- Reading the frame ---------------------------------------------------------------------

fn bad(offset: usize) -> PhysError {
    PhysError::BadImage {
        offset: offset as u64,
    }
}

fn u32_at(bytes: &[u8], at: usize) -> Result<u32, PhysError> {
    match bytes.get(at..).and_then(|rest| rest.first_chunk::<4>()) {
        Some(raw) => Ok(u32::from_le_bytes(*raw)),
        None => Err(bad(bytes.len())),
    }
}

fn u64_at(bytes: &[u8], at: usize) -> Result<u64, PhysError> {
    match bytes.get(at..).and_then(|rest| rest.first_chunk::<8>()) {
        Some(raw) => Ok(u64::from_le_bytes(*raw)),
        None => Err(bad(bytes.len())),
    }
}

/// Stage 1 of `NETCODE.md` 6, the frame: the magic and the versions; the stated total
/// length equals the number of bytes given; the section table lies inside the bytes; the
/// eleven sections are there once each, in order, one after the other with no gap; the
/// end marker closes the image. Returns the bytes of sections 2 to 10 and the length the
/// table states for each of them.
///
/// `BadImage` carries the offset of the field that is wrong, or the length of the input
/// if the input ends too soon. A version this build does not read is `VersionMismatch`.
pub(crate) fn read_frame(bytes: &[u8]) -> Result<(&[u8], [u64; STATE_SECTIONS]), PhysError> {
    let header = HEADER_LEN as usize;
    if bytes.len() < header + END_LEN as usize {
        return Err(bad(bytes.len()));
    }
    if !bytes.starts_with(&MAGIC) {
        return Err(bad(0));
    }
    if u32_at(bytes, 8)? != IMAGE_FORMAT_VERSION || u32_at(bytes, 12)? != DETERMINISM_VERSION {
        return Err(PhysError::VersionMismatch);
    }
    // Offset 16 is the engine version, which is not judged.
    if u32_at(bytes, 20)? != 0 {
        return Err(bad(20));
    }
    if u64_at(bytes, 24)? != bytes.len() as u64 {
        return Err(bad(24));
    }
    if u32_at(bytes, 32)? != SECTION_COUNT as u32 {
        return Err(bad(32));
    }
    if u32_at(bytes, 36)? != 0 {
        return Err(bad(36));
    }
    let mut lengths = [0u64; STATE_SECTIONS];
    let mut expected_offset = 0u64;
    for index in 0..SECTION_COUNT {
        let entry = 40 + 24 * index;
        if u32_at(bytes, entry)? != index as u32 + 1 {
            return Err(bad(entry));
        }
        if u32_at(bytes, entry + 4)? != 0 {
            return Err(bad(entry + 4));
        }
        if u64_at(bytes, entry + 8)? != expected_offset {
            return Err(bad(entry + 8));
        }
        let length = u64_at(bytes, entry + 16)?;
        // Every section lies inside the input: its end is not beyond the input's.
        let end = match expected_offset.checked_add(length) {
            Some(end) if end <= bytes.len() as u64 => end,
            _ => return Err(bad(entry + 16)),
        };
        let fixed = match index {
            0 => Some(HEADER_LEN),
            10 => Some(END_LEN),
            _ => None,
        };
        match (fixed, lengths.get_mut(index.wrapping_sub(1))) {
            (Some(fixed), _) if length != fixed => return Err(bad(entry + 16)),
            (None, Some(slot)) => *slot = length,
            _ => {}
        }
        expected_offset = end;
    }
    // The table's last entry is the end marker, and the image ends where it ends.
    if expected_offset != bytes.len() as u64 {
        return Err(bad(40 + 24 * (SECTION_COUNT - 1) + 16));
    }
    let end = bytes.len() - END_LEN as usize;
    let marker = bytes.get(end..).ok_or(bad(bytes.len()))?;
    if !marker.starts_with(&END_MAGIC) {
        return Err(bad(end));
    }
    if u64_at(bytes, end + 8)? != bytes.len() as u64 {
        return Err(bad(end + 8));
    }
    let state = bytes.get(header..end).ok_or(bad(bytes.len()))?;
    Ok((state, lengths))
}

/// One part of the state as [`walk`] found it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Part<'a> {
    /// The number of records. 1 for a part that is not counted.
    pub(crate) count: u32,
    /// The records, `count` times the schema's record length.
    pub(crate) records: &'a [u8],
    /// Where the records begin, counted from the start of the state bytes.
    pub(crate) offset: usize,
}

/// Stage 2 of `NETCODE.md` 6, "counts before memory", driven by the schema: goes through
/// the bytes of sections 2 to 10 part by part, reads each count and checks it against the
/// bytes that are really there (`count * record size` fits) before anything is cut or
/// allocated. A part of a section that format version 1 leaves empty must have the count
/// 0. The parts must use the bytes exactly. Returns the parts in schema order and the
/// length each section turned out to have.
///
/// The offset in `BadImage` is counted from the start of `state`; the caller of an image
/// adds the header's length.
pub(crate) fn walk(
    state: &[u8],
) -> Result<([Part<'_>; PART_COUNT], [u64; STATE_SECTIONS]), PhysError> {
    let empty = Part {
        count: 0,
        records: &state[..0],
        offset: 0,
    };
    let mut parts = [empty; PART_COUNT];
    let mut lengths = [0u64; STATE_SECTIONS];
    let mut at = 0usize;
    let mut slots = parts.iter_mut();
    for (length, section) in lengths.iter_mut().zip(&SCHEMA) {
        let start = at;
        for schema in section.parts {
            let count = if schema.counted {
                let count = u32_at(state, at)?;
                if count != 0 && section.id >= FIRST_EMPTY_SECTION {
                    return Err(bad(at));
                }
                at += 4;
                count
            } else {
                1
            };
            let rest = state.get(at..).ok_or(bad(state.len()))?;
            let need = u64::from(count) * u64::from(schema.record_len);
            if need > rest.len() as u64 {
                // The count says more records than there are bytes.
                return Err(bad(if schema.counted { at - 4 } else { state.len() }));
            }
            let records = &rest[..need as usize];
            if let Some(slot) = slots.next() {
                *slot = Part {
                    count,
                    records,
                    offset: at,
                };
            }
            at += records.len();
        }
        *length = (at - start) as u64;
    }
    if at != state.len() {
        return Err(bad(at));
    }
    Ok((parts, lengths))
}

// ---- Assets --------------------------------------------------------------------------------

/// The assets of one world, or of one loader's table: for each slot the ID, the content
/// hash and the hull itself. Slots are given in the order of registration, and no single
/// asset is ever unregistered, so the list is state only through its (ID, hash) rows
/// (`NETCODE.md` 4). The one way the list gets shorter is a rollback restore, which takes
/// it back to the assets of the save (`truncate`; `docs/DECISIONS.md` D-039).
///
/// The list grows as assets are registered, up to its capacity. A hull asset has a fixed
/// size of about 1.3 kB, so the room is not taken in advance; registering is never part
/// of a step. The room for an asset is asked for before the asset is put in, in both
/// lists, so a system without memory gives `OutOfMemory` and the list is what it was.
#[derive(Debug)]
pub(crate) struct AssetList {
    capacity: u32,
    rows: Vec<AssetRow>,
    hulls: Vec<HullAsset>,
}

impl AssetList {
    pub(crate) fn new(capacity: u32) -> AssetList {
        AssetList {
            capacity,
            rows: Vec::new(),
            hulls: Vec::new(),
        }
    }

    /// Another limit for the number of assets. The caller does not lower it below the
    /// number there is.
    pub(crate) fn set_capacity(&mut self, capacity: u32) {
        self.capacity = capacity;
    }

    /// The rows of section 3, by slot.
    pub(crate) fn rows(&self) -> &[AssetRow] {
        &self.rows
    }

    /// The hulls, by slot.
    pub(crate) fn hulls(&self) -> &[HullAsset] {
        &self.hulls
    }

    /// The slot of the asset with this ID. A search through the list: a world has few
    /// assets, and the answer does not depend on anything but the list.
    pub(crate) fn find(&self, id: AssetId) -> Option<u32> {
        self.rows
            .iter()
            .position(|row| row.id == id)
            .map(|slot| slot as u32)
    }

    /// The hull in a slot.
    pub(crate) fn hull(&self, slot: u32) -> Option<&HullAsset> {
        self.hulls.get(slot as usize)
    }

    /// Room for `count` assets in all, in both lists. The loader takes it once, before it
    /// adopts the assets of an image.
    pub(crate) fn make_room(&mut self, count: usize) -> Result<(), PhysError> {
        make_room(&mut self.rows, count)?;
        make_room(&mut self.hulls, count)
    }

    /// `World::register_hull` without the poison check: builds the hull, then looks for
    /// the ID, then for room. Nothing changes on an error.
    ///
    /// An ID that is registered already is not registered twice: with the same points it
    /// returns the hash again and changes nothing; with other points it is
    /// `AssetMismatch` ("same ID, different content hash", `ARCHITECTURE.md` 7).
    ///
    /// Without memory, for the builder's working lists or for the asset's place in this
    /// list: `OutOfMemory`.
    pub(crate) fn register_hull(
        &mut self,
        id: AssetId,
        points: &[Vec3],
    ) -> Result<AssetHash, PhysError> {
        let hull = HullAsset::build(points).map_err(|why| match why {
            HullError::NoMemory => PhysError::OutOfMemory,
            // Every reason the builder has to refuse a point set is a bad argument
            // (`World::register_hull` lists them). They are named, so that a new kind of
            // refusal does not become one unseen.
            HullError::NonFinite
            | HullError::TooFewPoints
            | HullError::TooManyPoints
            | HullError::NoVolume
            | HullError::TooManyCorners => PhysError::InvalidArgument,
        })?;
        let hash = hull.content_hash();
        if let Some(slot) = self.find(id) {
            return match self.rows.get(slot as usize) {
                Some(row) if row.content_hash == hash => Ok(hash),
                _ => Err(PhysError::AssetMismatch),
            };
        }
        if self.rows.len() as u64 >= u64::from(self.capacity) {
            return Err(PhysError::CapacityExceeded {
                kind: CapacityKind::Assets,
                needed: self.capacity.saturating_add(1),
            });
        }
        // Room in both lists before either gets its entry: a row without its hull would be
        // a world that cannot be used.
        room_for_one(&mut self.rows)?;
        room_for_one(&mut self.hulls)?;
        self.rows.push(AssetRow {
            id,
            content_hash: hash,
            kind: ASSET_KIND_HULL,
        });
        self.hulls.push(hull);
        Ok(hash)
    }

    /// The loader's way to fill a new world's list: the asset a row of an image names,
    /// taken from the caller's table. Not registered there: `AssetMissing`. There with
    /// another hash: `AssetMismatch` (`NETCODE.md` 4).
    pub(crate) fn adopt(&mut self, row: &AssetRow, from: &AssetList) -> Result<(), PhysError> {
        let slot = from.find(row.id).ok_or(PhysError::AssetMissing)?;
        let hull = from.hull(slot).ok_or(PhysError::AssetMissing)?;
        if hull.content_hash() != row.content_hash {
            return Err(PhysError::AssetMismatch);
        }
        // As in `register_hull`. The loader took the room for all its assets before, so
        // this asks for nothing there.
        room_for_one(&mut self.rows)?;
        room_for_one(&mut self.hulls)?;
        self.rows.push(*row);
        // A hull has a fixed size and nothing on the heap: the copy takes no memory but
        // its place in the list.
        self.hulls.push(hull.clone());
        Ok(())
    }

    /// Keeps the first `count` assets and removes the ones registered after them: what a
    /// rollback restore does with the assets registered since the save (`NETCODE.md` 2;
    /// the user's decision of 2026-12-13, `docs/DECISIONS.md` D-039). A list that has
    /// `count` assets or fewer is unchanged. Nothing is allocated; the removed hulls are
    /// freed.
    pub(crate) fn truncate(&mut self, count: u32) {
        self.rows.truncate(count as usize);
        self.hulls.truncate(count as usize);
    }
}

/// The assets a loader of a portable image may use: every asset an image names must be
/// registered here with the same ID and content hash (`NETCODE.md` 4).
#[derive(Debug)]
pub struct AssetTable {
    list: AssetList,
}

impl AssetTable {
    /// A table with room for `capacity` assets. Every capacity is taken: the room is used
    /// as assets are registered.
    pub fn new(capacity: u32) -> Result<AssetTable, PhysError> {
        Ok(AssetTable {
            list: AssetList::new(capacity),
        })
    }

    /// As `World::register_hull`.
    pub fn register_hull(&mut self, id: AssetId, points: &[Vec3]) -> Result<AssetHash, PhysError> {
        self.list.register_hull(id, points)
    }

    /// As `World::register_mesh`.
    ///
    /// **Not built yet** (Phase 7 plan run).
    pub fn register_mesh(
        &mut self,
        id: AssetId,
        vertices: &[Vec3],
        triangles: &[[u32; 3]],
    ) -> Result<AssetHash, PhysError> {
        let _ = (id, vertices, triangles);
        unimplemented!()
    }

    /// As `World::mesh_report`.
    ///
    /// **Not built yet** (Phase 7 plan run).
    pub fn mesh_report(&self, id: AssetId) -> Result<MeshReport, PhysError> {
        let _ = id;
        unimplemented!()
    }

    pub(crate) fn list(&self) -> &AssetList {
        &self.list
    }
}

// ---- The rollback snapshot -----------------------------------------------------------------

/// The in-process snapshot: copies of a world's arrays in buffers that it owns and reuses
/// (`NETCODE.md` 2). It is a Rust value, never bytes from outside.
///
/// What it holds is the state as `World::write_state` writes it, sections 2 to 10 field
/// by field, the same bytes the state hash is taken over (`docs/DECISIONS.md` D-038), and
/// beside it a copy of the broad-phase trees. The trees are not state and change no result
/// (`MATH.md` 5.3); the copy saves a restore the work of building them.
/// The buffers are filled again at every save and allocate only while they grow. A save
/// asks for the room before it writes: if the system refuses, the save is `OutOfMemory`
/// and the snapshot holds what it held, which can still be restored.
#[derive(Debug)]
pub struct RollbackSnapshot {
    /// The layout signature of the build that saved, or 0 if nothing was saved yet.
    pub(crate) signature: u64,
    pub(crate) state: Vec<u8>,
    pub(crate) trees: BoxTrees,
}

impl RollbackSnapshot {
    /// An empty snapshot. It takes no memory; its buffers grow on the first save.
    pub fn new() -> RollbackSnapshot {
        RollbackSnapshot {
            signature: 0,
            state: Vec::new(),
            trees: BoxTrees::new(),
        }
    }

    /// The bytes the snapshot holds: 0 before the first save, and after a save the length
    /// of sections 2 to 10 of the world's image and the size of the broad-phase trees. The
    /// buffers may have more room than this. For measurements
    /// (`docs/benchmarks/BENCHMARKS.md`, row B5) and for a host that wants to know what a
    /// rollback history costs.
    pub fn size_bytes(&self) -> usize {
        self.state.len() + self.trees.used_bytes()
    }
}

impl Default for RollbackSnapshot {
    fn default() -> Self {
        RollbackSnapshot::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only the tests ask a reader how much is left. The method stood on `Reader` itself
    /// under `cfg(test)`; `ACCEPTANCE.md` section 7 allows `cfg(test)` in a core crate
    /// only on a unit-test module (the gate review's finding m6).
    impl Reader<'_> {
        /// The bytes not read yet.
        fn left(&self) -> usize {
            self.bytes.len()
        }
    }

    /// `SNAPSHOT.md` 4, written out by hand: section, part, record length, and the fields
    /// with their offsets.
    type Table = &'static [(&'static str, FieldKind, u32)];
    const WORLD: Table = &[
        ("tick", FieldKind::U64, 0),
        ("tick_nanos", FieldKind::U64, 8),
        ("substeps", FieldKind::U32, 16),
        ("gravity", FieldKind::Vec3, 20),
    ];
    const ASSETS: Table = &[
        ("id", FieldKind::U64, 0),
        ("content_hash", FieldKind::U64, 8),
        ("kind", FieldKind::U32, 16),
    ];
    const BODIES: Table = &[
        ("generation", FieldKind::U32, 0),
        ("in_use", FieldKind::U32, 4),
        ("flags", FieldKind::U32, 8),
        ("first_shape", FieldKind::U32, 12),
        ("user_tag", FieldKind::U64, 16),
        ("position", FieldKind::Vec3, 24),
        ("orientation", FieldKind::Quat, 36),
        ("linear_velocity", FieldKind::Vec3, 52),
        ("angular_velocity", FieldKind::Vec3, 64),
        ("force", FieldKind::Vec3, 76),
        ("torque", FieldKind::Vec3, 88),
        ("inverse_mass", FieldKind::F32, 100),
        ("inverse_inertia", FieldKind::Vec3, 104),
        ("principal_rotation", FieldKind::Quat, 116),
        ("center_of_mass", FieldKind::Vec3, 132),
        ("gravity_scale", FieldKind::F32, 144),
        ("linear_damping", FieldKind::F32, 148),
        ("angular_damping", FieldKind::F32, 152),
        ("set_mass", FieldKind::F32, 156),
    ];
    const SLOT: Table = &[("slot", FieldKind::U32, 0)];
    const NONE: Table = &[];
    const SHAPES: Table = &[
        ("generation", FieldKind::U32, 0),
        ("in_use", FieldKind::U32, 4),
        ("kind", FieldKind::U32, 8),
        ("asset_slot", FieldKind::U32, 12),
        ("size", FieldKind::Vec3, 16),
        ("local_position", FieldKind::Vec3, 28),
        ("local_rotation", FieldKind::Quat, 40),
        ("density", FieldKind::F32, 56),
        ("static_friction", FieldKind::F32, 60),
        ("kinetic_friction", FieldKind::F32, 64),
        ("restitution", FieldKind::F32, 68),
        ("body", FieldKind::U32, 72),
        ("next_shape", FieldKind::U32, 76),
        ("aabb_min", FieldKind::Vec3, 80),
        ("aabb_max", FieldKind::Vec3, 92),
    ];

    fn check(fields: &[FieldSchema], want: Table) {
        assert_eq!(fields.len(), want.len());
        for (field, (name, kind, offset)) in fields.iter().zip(want) {
            assert_eq!(
                (field.name, field.kind, field.offset),
                (*name, *kind, *offset)
            );
        }
    }

    #[test]
    fn the_schema_is_the_table_of_snapshot_md_4() {
        // A part: its name, counted or not, the record length, the fields.
        type PartTable = (&'static str, bool, u32, Table);
        // A section: its number, its name, its parts.
        type SectionTable = (u32, &'static str, &'static [PartTable]);
        let want: [SectionTable; 9] = [
            (2, "world", &[("world", false, 32, WORLD)]),
            (3, "assets", &[("assets", true, 20, ASSETS)]),
            (4, "bodies", &[("bodies", true, 160, BODIES)]),
            (5, "body_free", &[("body_free", true, 4, SLOT)]),
            (6, "shapes", &[("shapes", true, 104, SHAPES)]),
            (7, "shape_free", &[("shape_free", true, 4, SLOT)]),
            (
                8,
                "joints",
                &[("joints", true, 0, NONE), ("joint_free", true, 4, SLOT)],
            ),
            (9, "manifolds", &[("manifolds", true, 0, NONE)]),
            (10, "events", &[("events", true, 0, NONE)]),
        ];
        let schema = image_schema();
        assert_eq!(schema.len(), want.len());
        let mut parts = 0;
        for (section, (id, name, want_parts)) in schema.iter().zip(want) {
            assert_eq!((section.id, section.name), (id, name));
            assert_eq!(section.parts.len(), want_parts.len());
            for (part, (name, counted, len, fields)) in section.parts.iter().zip(want_parts) {
                assert_eq!(
                    (part.name, part.counted, part.record_len),
                    (*name, *counted, *len)
                );
                check(part.fields, fields);
                parts += 1;
            }
        }
        assert_eq!(parts, PART_COUNT);
    }

    #[test]
    fn the_fields_of_every_record_tile_it() {
        for section in image_schema() {
            for part in section.parts {
                let mut end = 0;
                for field in part.fields {
                    assert_eq!(field.offset, end, "{}.{}", part.name, field.name);
                    end += field.kind.len();
                }
                assert_eq!(end, part.record_len, "{}", part.name);
            }
        }
        assert_eq!(
            [
                FieldKind::U32.len(),
                FieldKind::U64.len(),
                FieldKind::F32.len(),
                FieldKind::Vec3.len(),
                FieldKind::Quat.len()
            ],
            [4, 8, 4, 12, 16]
        );
    }

    /// A body row with a different value in every field, some of them odd floats.
    fn sample_body() -> BodyRow {
        BodyRow {
            generation: 7,
            in_use: 1,
            flags: 0b0110,
            first_shape: 0xFFFF_FFFF,
            user_tag: 0x0123_4567_89AB_CDEF,
            position: Vec3::new(1.0, -2.0, 3.5),
            orientation: Quat {
                x: 0.5,
                y: -0.5,
                z: 0.5,
                w: 0.5,
            },
            linear_velocity: Vec3::new(-0.0, 4.0, f32::MIN_POSITIVE),
            angular_velocity: Vec3::new(9.0, 10.0, 11.0),
            force: Vec3::new(12.0, 13.0, 14.0),
            torque: Vec3::new(15.0, 16.0, 17.0),
            inverse_mass: 0.125,
            inverse_inertia: Vec3::new(18.0, 19.0, 20.0),
            principal_rotation: Quat::IDENTITY,
            center_of_mass: Vec3::new(21.0, 22.0, 23.0),
            gravity_scale: 24.0,
            linear_damping: 25.0,
            angular_damping: 26.0,
            set_mass: 27.0,
        }
    }

    #[test]
    fn every_record_reads_exactly_its_length() {
        // Write, then read: the same row, and the reader is at the end of the record.
        let body = sample_body();
        let mut bytes = Vec::new();
        body.write(&mut bytes);
        assert_eq!(bytes.len() as u32, BodyRow::LEN);
        assert_eq!(BodyRow::read(&bytes), body);

        let shape = ShapeRow {
            generation: 3,
            in_use: 1,
            kind: 2,
            asset_slot: 0xFFFF_FFFF,
            size: Vec3::new(0.75, 0.125, 0.0),
            local_position: Vec3::new(1.0, 2.0, 3.0),
            local_rotation: Quat::IDENTITY,
            density: 750.0,
            static_friction: 0.5,
            kinetic_friction: 0.25,
            restitution: 1.0,
            body: 4,
            next_shape: 9,
            aabb_min: Vec3::new(-1.5, -2.5, -3.5),
            aabb_max: Vec3::new(4.5, 5.5, 6.5),
        };
        let world = WorldRow {
            tick: 99,
            tick_nanos: 16_666_667,
            substeps: 4,
            gravity: Vec3::new(0.0, -9.81, 0.0),
        };
        let asset = AssetRow {
            id: 77,
            content_hash: 0xDEAD_BEEF_0BAD_F00D,
            kind: 0,
        };
        let slot = SlotRow { slot: 12 };
        let mut bytes = Vec::new();
        shape.write(&mut bytes);
        assert_eq!(bytes.len() as u32, ShapeRow::LEN);
        assert_eq!(ShapeRow::read(&bytes), shape);
        bytes.clear();
        world.write(&mut bytes);
        assert_eq!(bytes.len() as u32, WorldRow::LEN);
        assert_eq!(WorldRow::read(&bytes), world);
        bytes.clear();
        asset.write(&mut bytes);
        assert_eq!(bytes.len() as u32, AssetRow::LEN);
        assert_eq!(AssetRow::read(&bytes), asset);
        bytes.clear();
        slot.write(&mut bytes);
        assert_eq!(bytes.len() as u32, SlotRow::LEN);
        assert_eq!(SlotRow::read(&bytes), slot);

        // The reader stops at the end of what the fields take.
        let mut reader = Reader::new(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        assert_eq!(u32::get(&mut reader), 0x0403_0201);
        assert_eq!(reader.left(), 8);
        assert_eq!(u64::get(&mut reader), 0x0C0B_0A09_0807_0605);
        assert_eq!(reader.left(), 0);
    }

    #[test]
    fn each_field_stands_at_its_offset_little_endian() {
        let body = sample_body();
        let mut bytes = Vec::new();
        body.write(&mut bytes);
        // Read with the hand-written table, not with the row's own reader.
        let u32_of = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().expect("4"));
        let f32_of = |at: usize| f32::from_bits(u32_of(at));
        assert_eq!(u32_of(0), 7);
        assert_eq!(u32_of(4), 1);
        assert_eq!(u32_of(8), 0b0110);
        assert_eq!(u32_of(12), 0xFFFF_FFFF);
        assert_eq!(
            u64::from_le_bytes(bytes[16..24].try_into().expect("8")),
            0x0123_4567_89AB_CDEF
        );
        assert_eq!(bytes[16], 0xEF);
        assert_eq!([f32_of(24), f32_of(28), f32_of(32)], [1.0, -2.0, 3.5]);
        assert_eq!(
            [f32_of(36), f32_of(40), f32_of(44), f32_of(48)],
            [0.5, -0.5, 0.5, 0.5]
        );
        // The sign of a zero and a subnormal's bits are kept.
        assert_eq!(u32_of(52), 0x8000_0000);
        assert_eq!(f32_of(60), f32::MIN_POSITIVE);
        assert_eq!(f32_of(100), 0.125);
        assert_eq!(f32_of(144), 24.0);
        assert_eq!(f32_of(152), 26.0);
        // Format version 3: the set mass is the last field, and the record ends after it.
        assert_eq!(f32_of(156), 27.0);
        assert_eq!(bytes.len(), 160);
    }

    #[test]
    fn a_float_keeps_every_bit_both_ways() {
        // The canonical NaN, a NaN with a payload, both zeros, the infinities, a subnormal.
        for bits in [
            0x7FC0_0000u32,
            0x7FC0_1234,
            0xFFC0_0000,
            0,
            0x8000_0000,
            0x7F80_0000,
            0xFF80_0000,
            1,
            0x3F80_0000,
        ] {
            let mut bytes = Vec::new();
            f32::from_bits(bits).put(&mut bytes);
            assert_eq!(bytes, bits.to_le_bytes());
            assert_eq!(f32::get(&mut Reader::new(&bytes)).to_bits(), bits);
        }
    }

    #[test]
    fn a_short_record_reads_zeros_and_never_panics() {
        // Not reached through `walk`; the reader still has to answer.
        let short = [0xFFu8; 6];
        let mut reader = Reader::new(&short);
        assert_eq!(u32::get(&mut reader), 0xFFFF_FFFF);
        assert_eq!(u32::get(&mut reader), 0);
        assert_eq!(u64::get(&mut reader), 0);
        assert_eq!(reader.left(), 0);
        assert_eq!(SlotRow::read(&[]), SlotRow { slot: 0 });
    }

    #[test]
    fn a_free_slot_is_its_generation_and_zeros() {
        let mut bytes = Vec::new();
        BodyRow::free(5).write(&mut bytes);
        assert_eq!(&bytes[..4], &5u32.to_le_bytes());
        assert!(bytes[4..].iter().all(|byte| *byte == 0));
        bytes.clear();
        ShapeRow::free(u32::MAX).write(&mut bytes);
        assert_eq!(&bytes[..4], &[0xFF; 4]);
        assert!(bytes[4..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn the_three_sinks_take_the_same_bytes() {
        let body = sample_body();
        let mut vec = Vec::new();
        body.write(&mut vec);
        let mut buffer = [0u8; 160];
        let mut slice = SliceSink::new(&mut buffer);
        body.write(&mut slice);
        assert_eq!(slice.written(), 160);
        assert_eq!(&buffer[..], &vec[..]);
        let mut hash = Fnv1a::new();
        body.write(&mut hash);
        assert_eq!(hash.finish(), phys_math::fnv::fnv1a(&vec));
        // A buffer that is too small is not written past its end, and the sink still
        // counts what it was given.
        let mut small = [0u8; 10];
        let mut slice = SliceSink::new(&mut small);
        body.write(&mut slice);
        assert_eq!(slice.written(), 160);
        assert_eq!(&small[..8], &vec[..8]);
    }

    fn counts() -> Counts {
        Counts {
            assets: 2,
            bodies: 5,
            body_free: 1,
            shapes: 7,
            shape_free: 3,
        }
    }

    /// The state bytes of an image with these counts, every record zero.
    fn zero_state(counts: &Counts) -> Vec<u8> {
        let mut state = vec![0u8; 32];
        for (count, len) in [
            (counts.assets, 20usize),
            (counts.bodies, 160),
            (counts.body_free, 4),
            (counts.shapes, 104),
            (counts.shape_free, 4),
            (0, 0),
            (0, 4),
            (0, 0),
            (0, 0),
        ] {
            state.extend_from_slice(&count.to_le_bytes());
            state.resize(state.len() + count as usize * len, 0);
        }
        state
    }

    fn zero_image(counts: &Counts) -> Vec<u8> {
        let mut image = Vec::new();
        write_header(&mut image, counts);
        image.extend_from_slice(&zero_state(counts));
        write_end(&mut image, counts);
        image
    }

    #[test]
    fn the_section_lengths_come_from_the_counts() {
        let counts = counts();
        assert_eq!(
            counts.section_lengths(),
            [
                32,
                4 + 2 * 20,
                4 + 5 * 160,
                4 + 4,
                4 + 7 * 104,
                4 + 3 * 4,
                8,
                4,
                4
            ]
        );
        assert_eq!(counts.state_len(), zero_state(&counts).len() as u64);
        assert_eq!(counts.image_len(), 304 + counts.state_len() + 16);
        assert_eq!(HEADER_LEN, 304);
    }

    #[test]
    fn the_header_is_the_frame_of_snapshot_md_2() {
        let counts = counts();
        let image = zero_image(&counts);
        assert_eq!(image.len() as u64, counts.image_len());
        assert_eq!(
            &image[..8],
            &[0x50, 0x48, 0x59, 0x53, 0x49, 0x4D, 0x47, 0x00]
        );
        let u32_of = |at: usize| u32::from_le_bytes(image[at..at + 4].try_into().expect("4"));
        let u64_of = |at: usize| u64::from_le_bytes(image[at..at + 8].try_into().expect("8"));
        assert_eq!(
            [u32_of(8), u32_of(12), u32_of(16), u32_of(20)],
            [3, 3, 3, 0]
        );
        assert_eq!(u64_of(24), image.len() as u64);
        assert_eq!([u32_of(32), u32_of(36)], [11, 0]);
        let mut offset = 0u64;
        let lengths = counts.section_lengths();
        for index in 0..11usize {
            let entry = 40 + 24 * index;
            assert_eq!([u32_of(entry), u32_of(entry + 4)], [index as u32 + 1, 0]);
            assert_eq!(u64_of(entry + 8), offset);
            let want = match index {
                0 => 304,
                10 => 16,
                _ => lengths[index - 1],
            };
            assert_eq!(u64_of(entry + 16), want);
            offset += want;
        }
        assert_eq!(offset, image.len() as u64);
        let end = image.len() - 16;
        assert_eq!(
            &image[end..end + 8],
            &[0x50, 0x48, 0x59, 0x53, 0x45, 0x4E, 0x44, 0x00]
        );
        assert_eq!(u64_of(end + 8), image.len() as u64);
    }

    #[test]
    fn the_frame_and_the_walk_find_every_part() {
        let counts = counts();
        let image = zero_image(&counts);
        let (state, table) = read_frame(&image).expect("a frame");
        assert_eq!(state.len() as u64, counts.state_len());
        assert_eq!(table, counts.section_lengths());
        let (parts, lengths) = walk(state).expect("parts");
        assert_eq!(lengths, table);
        assert_eq!(parts[PART_WORLD].count, 1);
        assert_eq!(parts[PART_WORLD].records.len(), 32);
        assert_eq!(parts[PART_WORLD].offset, 0);
        assert_eq!(parts[PART_ASSETS].count, 2);
        assert_eq!(parts[PART_ASSETS].offset, 36);
        assert_eq!(parts[PART_BODIES].count, 5);
        assert_eq!(parts[PART_BODIES].records.len(), 5 * 160);
        assert_eq!(parts[PART_BODIES].offset, 32 + 44 + 4);
        assert_eq!(parts[PART_BODY_FREE].count, 1);
        assert_eq!(parts[PART_SHAPES].count, 7);
        assert_eq!(parts[PART_SHAPES].records.len(), 7 * 104);
        assert_eq!(parts[PART_SHAPE_FREE].count, 3);
        for part in &parts[PART_SHAPE_FREE + 1..] {
            assert_eq!((part.count, part.records.len()), (0, 0));
        }
    }

    #[test]
    fn a_frame_that_is_not_the_document_s_is_refused() {
        let counts = counts();
        let good = zero_image(&counts);
        assert!(read_frame(&good).is_ok());
        // Too short for a header and an end marker, down to nothing.
        for len in [0, 1, 8, 303, 304, 319] {
            assert_eq!(
                read_frame(&good[..len]),
                Err(PhysError::BadImage { offset: len as u64 })
            );
        }
        // Any other value in a field of the header: the offset of the field comes back.
        for at in [0usize, 7, 20, 24, 32, 36] {
            let mut image = good.clone();
            image[at] ^= 0x40;
            let field = match at {
                7 => 0,
                other => other as u64,
            };
            assert_eq!(
                read_frame(&image),
                Err(PhysError::BadImage { offset: field })
            );
        }
        // Versions this build does not read: every one but 3, the earlier formats included
        // (`SNAPSHOT.md`: no image of version 1 or 2 exists outside this repository's tests).
        for at in [8usize, 12] {
            for version in [0u8, 1, 2, 4] {
                let mut image = good.clone();
                image[at] = version;
                assert_eq!(read_frame(&image), Err(PhysError::VersionMismatch));
            }
        }
        // Another engine version is read.
        let mut image = good.clone();
        image[16] = 9;
        assert!(read_frame(&image).is_ok());
        // The section table: a wrong number, a reserved field, an offset, a length.
        for (index, field) in [
            (0usize, 0usize),
            (3, 0),
            (10, 0),
            (5, 4),
            (0, 8),
            (4, 8),
            (0, 16),
            (10, 16),
        ] {
            let at = 40 + 24 * index + field;
            let mut image = good.clone();
            image[at] ^= 0x01;
            assert_eq!(
                read_frame(&image),
                Err(PhysError::BadImage { offset: at as u64 }),
                "entry {index}, field {field}"
            );
        }
        // A state section one byte longer than it is: the next offset no longer follows.
        let mut image = good.clone();
        image[40 + 24 * 2 + 16] += 1;
        assert!(matches!(
            read_frame(&image),
            Err(PhysError::BadImage { .. })
        ));
        // A length so large that the sum would pass u64.
        let mut image = good.clone();
        image[40 + 24 * 2 + 16..40 + 24 * 2 + 24].copy_from_slice(&u64::MAX.to_le_bytes());
        assert_eq!(
            read_frame(&image),
            Err(PhysError::BadImage {
                offset: (40 + 24 * 2 + 16) as u64
            })
        );
        // The end marker.
        let end = good.len() - 16;
        for at in [end, end + 8] {
            let mut image = good.clone();
            image[at] ^= 0x01;
            assert_eq!(
                read_frame(&image),
                Err(PhysError::BadImage { offset: at as u64 })
            );
        }
        // More bytes than the image says, and fewer.
        let mut longer = good.clone();
        longer.push(0);
        assert_eq!(read_frame(&longer), Err(PhysError::BadImage { offset: 24 }));
        assert_eq!(
            read_frame(&good[..good.len() - 1]),
            Err(PhysError::BadImage { offset: 24 })
        );
    }

    #[test]
    fn counts_are_checked_against_the_bytes_before_anything_is_cut() {
        let counts = counts();
        let good = zero_state(&counts);
        assert!(walk(&good).is_ok());
        // A count that says more records than there are bytes, as large as it can be: the
        // count's own offset comes back, and nothing was cut.
        let bodies_count = 32 + 4 + 2 * 20;
        for lie in [10u32, 1 << 24, u32::MAX] {
            let mut state = good.clone();
            state[bodies_count..bodies_count + 4].copy_from_slice(&lie.to_le_bytes());
            assert_eq!(
                walk(&state).map(|_| ()),
                Err(PhysError::BadImage {
                    offset: bodies_count as u64
                }),
                "{lie}"
            );
        }
        // A count that is off by one either way: the parts no longer use the bytes exactly.
        for lie in [4u32, 6] {
            let mut state = good.clone();
            state[bodies_count..bodies_count + 4].copy_from_slice(&lie.to_le_bytes());
            assert!(walk(&state).is_err(), "{lie}");
        }
        // A part of a section that version 2 leaves empty with a count that is not zero.
        let joints = good.len() - 16;
        for at in [joints, joints + 4, joints + 8, joints + 12] {
            let mut state = good.clone();
            state[at] = 1;
            assert!(
                matches!(walk(&state), Err(PhysError::BadImage { offset }) if offset == at as u64)
            );
        }
        // Bytes cut off anywhere, and one byte too many.
        for len in [0, 31, 33, good.len() - 1] {
            assert!(walk(&good[..len]).is_err(), "{len}");
        }
        let mut longer = good.clone();
        longer.push(0);
        assert_eq!(
            walk(&longer).map(|_| ()),
            Err(PhysError::BadImage {
                offset: good.len() as u64
            })
        );
    }

    fn cube(side: f32) -> Vec<Vec3> {
        (0..8u32)
            .map(|k| {
                Vec3::new(
                    (k & 1) as f32 * side,
                    ((k >> 1) & 1) as f32 * side,
                    ((k >> 2) & 1) as f32 * side,
                )
            })
            .collect()
    }

    #[test]
    fn assets_are_registered_once_in_order_up_to_the_capacity() {
        let mut list = AssetList::new(2);
        let first = list.register_hull(77, &cube(1.0)).expect("a cube");
        assert_eq!(first, phys_collision::content_hash(&cube(1.0)));
        let second = list.register_hull(5, &cube(2.0)).expect("a larger cube");
        assert_ne!(first, second);
        assert_eq!(
            (list.find(77), list.find(5), list.find(6)),
            (Some(0), Some(1), None)
        );
        assert_eq!(list.rows().len(), 2);
        assert_eq!(list.hulls().len(), 2);
        assert_eq!(
            list.rows()[1],
            AssetRow {
                id: 5,
                content_hash: second,
                kind: 0
            }
        );
        assert_eq!(list.hull(1).map(HullAsset::content_hash), Some(second));
        assert!(list.hull(2).is_none());
        // The same ID again: the same points give the hash, other points are a mismatch.
        assert_eq!(list.register_hull(77, &cube(1.0)), Ok(first));
        assert_eq!(
            list.register_hull(77, &cube(3.0)),
            Err(PhysError::AssetMismatch)
        );
        // Points that are no hull are a bad argument, full or not.
        let flat = [
            Vec3::ZERO,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
        ];
        assert_eq!(
            list.register_hull(9, &flat),
            Err(PhysError::InvalidArgument)
        );
        assert_eq!(list.register_hull(9, &[]), Err(PhysError::InvalidArgument));
        // No room for a third.
        assert_eq!(
            list.register_hull(9, &cube(3.0)),
            Err(PhysError::CapacityExceeded {
                kind: CapacityKind::Assets,
                needed: 3
            })
        );
        assert_eq!(list.rows().len(), 2);
        let mut none = AssetTable::new(0).expect("a table");
        assert_eq!(
            none.register_hull(1, &cube(1.0)),
            Err(PhysError::CapacityExceeded {
                kind: CapacityKind::Assets,
                needed: 1
            })
        );
        assert!(none.list().rows().is_empty());
    }

    #[test]
    fn a_list_cut_back_keeps_its_first_assets_and_takes_the_others_again() {
        // What a rollback restore does with the assets registered since the save
        // (D-039), for every length a list of four can be cut back to.
        let sides = [1.0f32, 2.0, 3.0, 4.0];
        for keep in 0..=6u32 {
            let mut list = AssetList::new(4);
            let hashes: Vec<AssetHash> = sides
                .iter()
                .enumerate()
                .map(|(k, side)| {
                    list.register_hull(70 + k as u64, &cube(*side))
                        .expect("room")
                })
                .collect();
            let rows = list.rows().to_vec();
            list.truncate(keep);
            // A count beyond the list changes nothing.
            let kept = (keep as usize).min(4);
            assert_eq!(list.rows(), &rows[..kept]);
            assert_eq!(list.hulls().len(), kept);
            for (k, hash) in hashes.iter().enumerate() {
                let id = 70 + k as u64;
                if k < kept {
                    assert_eq!(list.find(id), Some(k as u32));
                    assert_eq!(
                        list.hull(k as u32).map(HullAsset::content_hash),
                        Some(*hash)
                    );
                } else {
                    assert_eq!(list.find(id), None);
                    assert!(list.hull(k as u32).is_none());
                }
            }
            // The room is there again: the removed assets, registered in the same order,
            // get the slots and the hashes they had.
            for (k, side) in sides.iter().enumerate().skip(kept) {
                assert_eq!(
                    list.register_hull(70 + k as u64, &cube(*side)),
                    Ok(hashes[k])
                );
            }
            assert_eq!(list.rows(), &rows[..]);
            assert_eq!(
                list.register_hull(99, &cube(5.0)),
                Err(PhysError::CapacityExceeded {
                    kind: CapacityKind::Assets,
                    needed: 5
                })
            );
        }
    }

    #[test]
    fn a_loader_takes_an_asset_only_with_the_same_id_and_hash() {
        let mut table = AssetTable::new(4).expect("a table");
        let hash = table.register_hull(77, &cube(1.0)).expect("a cube");
        let mut list = AssetList::new(4);
        let row = AssetRow {
            id: 77,
            content_hash: hash,
            kind: 0,
        };
        assert_eq!(list.adopt(&row, table.list()), Ok(()));
        assert_eq!(list.rows(), &[row]);
        assert_eq!(list.hull(0), table.list().hull(0));
        let unknown = AssetRow { id: 78, ..row };
        assert_eq!(
            list.adopt(&unknown, table.list()),
            Err(PhysError::AssetMissing)
        );
        let other = AssetRow {
            content_hash: hash ^ 1,
            ..row
        };
        assert_eq!(
            list.adopt(&other, table.list()),
            Err(PhysError::AssetMismatch)
        );
        assert_eq!(list.rows().len(), 1);
    }

    #[test]
    fn the_layout_signature_is_the_hash_of_the_two_versions() {
        // FNV-1a over the engine version and the determinism version, each a u32.
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&ENGINE_VERSION.to_le_bytes());
        bytes.extend_from_slice(&DETERMINISM_VERSION.to_le_bytes());
        assert_eq!(layout_signature(), phys_math::fnv::fnv1a(&bytes));
        assert_ne!(layout_signature(), 0);
        let empty = RollbackSnapshot::default();
        assert_eq!(empty.signature, 0);
        assert!(empty.state.is_empty());
    }
}
