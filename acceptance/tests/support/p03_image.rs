//! A reader of the portable image, written from `docs/spec/SNAPSHOT.md` and not from the
//! engine: the frame (section 2 of that document), a walk over the records with the
//! engine's schema (section 3), and the one-field changes of AT-03-08 and AT-03-12.
//!
//! This is a helper, not an oracle: it computes no physical value. The hash it gives is
//! the FNV-1a of `p03_num.rs` over bytes the engine wrote.
//!
//! It reads image format versions 1, 2 and 3 (the user's decision of 2026-12-14,
//! `docs/DECISIONS.md` D-042, point 1; Phase 5, `docs/phases/phase-05/PLAN.md` section 6).
//! The frame is the same in all. Version 2 adds the enlarged box to a shape's record,
//! version 3 the mass the host set to a body's; the tables are in `p03_layout.rs`.

use super::num::fnv1a;
use phys_world::{FieldKind, SectionSchema};

/// The image format versions of `SNAPSHOT.md`. An image of any other version is refused.
pub const FORMAT_VERSIONS: [u32; 3] = [1, 2, 3];

/// A description of sections 2 to 10, for `walk`.
pub trait Tables {
    /// The sections of an image of this format version.
    fn of_version(&self, version: u32) -> &[SectionSchema];
}

/// One list of sections describes one format: the engine's `image_schema()` is the layout
/// of the images the engine writes, so it is held against them whatever version they say.
impl Tables for [SectionSchema] {
    fn of_version(&self, _version: u32) -> &[SectionSchema] {
        self
    }
}

pub const HEADER_LEN: usize = 304;
pub const MAGIC: [u8; 8] = *b"PHYSIMG\0";
pub const END_MAGIC: [u8; 8] = *b"PHYSEND\0";
pub const SECTIONS: usize = 11;

pub fn read_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

pub fn read_u64(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}

pub fn read_f32(bytes: &[u8], at: usize) -> f32 {
    f32::from_bits(read_u32(bytes, at))
}

pub fn write_u32(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

pub fn write_u64(bytes: &mut [u8], at: usize, value: u64) {
    bytes[at..at + 8].copy_from_slice(&value.to_le_bytes());
}

pub fn write_f32(bytes: &mut [u8], at: usize, value: f32) {
    write_u32(bytes, at, value.to_bits());
}

/// The image format version the header names (`SNAPSHOT.md` 2: 4 bytes at offset 8).
pub fn format_version(bytes: &[u8]) -> u32 {
    read_u32(bytes, 8)
}

/// Offset and length of sections 1 to 11 (index 0 is section 1).
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub sections: [(usize, usize); SECTIONS],
}

/// Checks the frame of `SNAPSHOT.md` section 2 and returns where the sections are.
pub fn parse_frame(bytes: &[u8]) -> Result<Frame, String> {
    if bytes.len() < HEADER_LEN + 16 {
        return Err(format!(
            "{} bytes is shorter than a header and an end marker",
            bytes.len()
        ));
    }
    if bytes[0..8] != MAGIC {
        return Err("the magic is wrong".into());
    }
    if !FORMAT_VERSIONS.contains(&format_version(bytes)) {
        return Err(format!(
            "image format version {}, expected one of {FORMAT_VERSIONS:?}",
            format_version(bytes)
        ));
    }
    if read_u32(bytes, 20) != 0 || read_u32(bytes, 36) != 0 {
        return Err("flags or reserved word not zero".into());
    }
    if read_u64(bytes, 24) != bytes.len() as u64 {
        return Err(format!(
            "total length says {}, the image has {} bytes",
            read_u64(bytes, 24),
            bytes.len()
        ));
    }
    if read_u32(bytes, 32) != SECTIONS as u32 {
        return Err(format!(
            "{} sections, expected {SECTIONS}",
            read_u32(bytes, 32)
        ));
    }
    let mut sections = [(0usize, 0usize); SECTIONS];
    let mut next = 0u64;
    for (i, slot) in sections.iter_mut().enumerate() {
        let entry = 40 + 24 * i;
        let (number, reserved) = (read_u32(bytes, entry), read_u32(bytes, entry + 4));
        let (offset, length) = (read_u64(bytes, entry + 8), read_u64(bytes, entry + 16));
        if number != i as u32 + 1 || reserved != 0 {
            return Err(format!("section table entry {i} names section {number}"));
        }
        if offset != next || offset + length > bytes.len() as u64 {
            return Err(format!(
                "section {number} at {offset} with length {length} does not follow the one before"
            ));
        }
        next = offset + length;
        *slot = (offset as usize, length as usize);
    }
    if sections[0] != (0, HEADER_LEN) {
        return Err(format!("the header section is {:?}", sections[0]));
    }
    let (end, end_len) = sections[SECTIONS - 1];
    if end_len != 16 || end + 16 != bytes.len() || bytes[end..end + 8] != END_MAGIC {
        return Err("the end marker is wrong".into());
    }
    if read_u64(bytes, end + 8) != bytes.len() as u64 {
        return Err("the end marker's length is wrong".into());
    }
    Ok(Frame { sections })
}

/// The bytes the state hash runs over: sections 2 to 10.
pub fn state_bytes<'a>(bytes: &'a [u8], frame: &Frame) -> &'a [u8] {
    let start = frame.sections[1].0;
    let (last, last_len) = frame.sections[9];
    &bytes[start..last + last_len]
}

/// FNV-1a over sections 2 to 10: what `state_hash()` must be (`DETERMINISM.md` 5).
pub fn independent_hash(bytes: &[u8]) -> Result<u64, String> {
    let frame = parse_frame(bytes)?;
    Ok(fnv1a(state_bytes(bytes, &frame)))
}

pub fn kind_len(kind: FieldKind) -> usize {
    match kind {
        FieldKind::U32 | FieldKind::F32 => 4,
        FieldKind::U64 => 8,
        FieldKind::Vec3 => 12,
        FieldKind::Quat => 16,
    }
}

/// One field of one record of an image.
#[derive(Clone, Copy, Debug)]
pub struct FieldAt {
    pub section: u32,
    pub part: &'static str,
    pub record: usize,
    pub name: &'static str,
    pub kind: FieldKind,
    /// Byte offset in the image.
    pub at: usize,
}

/// Walks sections 2 to 10 with the schema and lists every field of every record. It is an
/// error if the schema does not cover the sections exactly: sections 2 to 10 in order; the
/// parts of a section end where the section ends; the fields of a part start at 0, follow
/// each other with no gap and end at the record length; a part with no fields has record
/// length 0 and count 0 (`SNAPSHOT.md` section 3).
pub fn walk<T: Tables + ?Sized>(bytes: &[u8], tables: &T) -> Result<Vec<FieldAt>, String> {
    let frame = parse_frame(bytes)?;
    let schema = tables.of_version(format_version(bytes));
    if schema.len() != 9 {
        return Err(format!(
            "the schema has {} sections, expected 9 (sections 2 to 10)",
            schema.len()
        ));
    }
    let mut out = Vec::new();
    for (i, section) in schema.iter().enumerate() {
        if section.id != i as u32 + 2 {
            return Err(format!(
                "schema entry {i} is section {}, expected {}",
                section.id,
                i + 2
            ));
        }
        let (start, length) = frame.sections[i + 1];
        let mut at = start;
        for part in section.parts {
            let mut fields: Vec<_> = part.fields.to_vec();
            fields.sort_by_key(|f| f.offset);
            let mut covered = 0usize;
            for f in &fields {
                if f.offset as usize != covered {
                    return Err(format!(
                        "{}.{}: field {} at {} leaves a gap or overlaps",
                        section.name, part.name, f.name, f.offset
                    ));
                }
                covered += kind_len(f.kind);
            }
            if covered != part.record_len as usize {
                return Err(format!(
                    "{}.{}: fields cover {covered} bytes of a {} byte record",
                    section.name, part.name, part.record_len
                ));
            }
            let count = if part.counted {
                if at + 4 > start + length {
                    return Err(format!(
                        "{}.{}: no room for the count",
                        section.name, part.name
                    ));
                }
                let count = read_u32(bytes, at) as usize;
                at += 4;
                count
            } else {
                1
            };
            if fields.is_empty() && count != 0 {
                return Err(format!(
                    "{}.{}: {count} records of a part that has no fields",
                    section.name, part.name
                ));
            }
            if at + count * part.record_len as usize > start + length {
                return Err(format!(
                    "{}.{}: {count} records run past the section",
                    section.name, part.name
                ));
            }
            for record in 0..count {
                for f in &fields {
                    out.push(FieldAt {
                        section: section.id,
                        part: part.name,
                        record,
                        name: f.name,
                        kind: f.kind,
                        at: at + f.offset as usize,
                    });
                }
                at += part.record_len as usize;
            }
        }
        if at != start + length {
            return Err(format!(
                "section {} ({}): the schema ends at {at}, the section at {}",
                section.id,
                section.name,
                start + length
            ));
        }
    }
    Ok(out)
}

/// The one-bit changes of a body's `flags`, in the order of `mutate`'s `variant`: the bit
/// and its name (`SNAPSHOT.md` section 4: bits 0 and 1 are the type, bit 2 enabled, bit 3
/// asleep). Review finding m8: the first text flipped the enabled bit only.
pub const FLAG_BITS: [(u32, &str); 4] = [
    (4, "enabled"),
    (8, "asleep"),
    (1, "type, bit 0"),
    (2, "type, bit 1"),
];
/// The flag changes of which at least one must be accepted by the loader: a body that is
/// enabled or not, and one that is asleep or not, is a valid state on its own. A changed
/// type bit may be refused (a static body has inverse mass 0, `NETCODE.md` 6; type 3 does
/// not exist), so it stands with the links: an error or another hash. One type change is
/// always a possible body and must be accepted: a static body made kinematic, both with
/// inverse mass 0 (second test review, finding m5; the coverage test of `p03_state.rs`
/// asserts it for every static body).
pub const FLAG_BITS_ACCEPTED: usize = 2;

/// How many different one-field changes `mutate` has for this field.
pub fn variants(field: &FieldAt) -> usize {
    if field.part == "bodies" && field.name == "flags" {
        FLAG_BITS.len()
    } else {
        1
    }
}

/// Changes one field to another value that is valid on its own where one exists
/// (`SNAPSHOT.md` section 5, check 4). Returns false if this record holds a value for
/// which the rule has no other valid value (a kinetic friction of zero cannot go lower).
/// `variant` is below `variants(field)`.
///
/// The rules, by kind and name:
/// - `F32`: `kinetic_friction` is halved (it must stay at or below the static value);
///   `restitution` moves by 0.25 inside `[0, 1]`; any other becomes `1.5 x + 0.25`, which
///   keeps a value that must not be negative from becoming negative.
/// - `Vec3`: `size` is multiplied by 1.5 (unused components stay zero); any other gets
///   `(0.125, 0.25, 0.5)` added.
/// - `Quat`: the conjugate, which has the same length to the last bit; the identity
///   becomes a half turn about X.
/// - `U32`: a body's `flags` has the bit of `FLAG_BITS[variant]` flipped; any other gets 1
///   added.
/// - `U64`: 1 is added.
pub fn mutate(bytes: &mut [u8], field: &FieldAt, variant: usize) -> bool {
    assert!(variant < variants(field), "no such change of this field");
    let at = field.at;
    match field.kind {
        FieldKind::F32 => {
            let x = read_f32(bytes, at);
            let y = match field.name {
                "kinetic_friction" => x * 0.5,
                "restitution" => {
                    if x < 0.5 {
                        x + 0.25
                    } else {
                        x - 0.25
                    }
                }
                _ => 1.5 * x + 0.25,
            };
            write_f32(bytes, at, y);
            y.to_bits() != x.to_bits()
        }
        FieldKind::Vec3 => {
            let mut changed = false;
            for (i, add) in [0.125f32, 0.25, 0.5].into_iter().enumerate() {
                let x = read_f32(bytes, at + 4 * i);
                let y = if field.name == "size" {
                    x * 1.5
                } else {
                    x + add
                };
                write_f32(bytes, at + 4 * i, y);
                changed |= y.to_bits() != x.to_bits();
            }
            changed
        }
        FieldKind::Quat => {
            let q: Vec<f32> = (0..4).map(|i| read_f32(bytes, at + 4 * i)).collect();
            let new = if q[0] == 0.0 && q[1] == 0.0 && q[2] == 0.0 {
                [1.0, 0.0, 0.0, 0.0]
            } else {
                [-q[0], -q[1], -q[2], q[3]]
            };
            for (i, v) in new.into_iter().enumerate() {
                write_f32(bytes, at + 4 * i, v);
            }
            true
        }
        FieldKind::U32 => {
            let x = read_u32(bytes, at);
            write_u32(
                bytes,
                at,
                if field.part == "bodies" && field.name == "flags" {
                    x ^ FLAG_BITS[variant].0
                } else {
                    x.wrapping_add(1)
                },
            );
            true
        }
        FieldKind::U64 => {
            write_u64(bytes, at, read_u64(bytes, at).wrapping_add(1));
            true
        }
    }
}

/// The fields of `SNAPSHOT.md` section 4 that can hold another valid value on their own:
/// `(part, field)`. For each of them at least one change must be accepted by the loader.
/// Every other field is a link, a count-like value or an asset reference; a change to one
/// of those may be refused, and a refusal counts (`SNAPSHOT.md` section 5, check 4): the
/// loader did not drop the field. What never passes is a loaded world with the old hash.
///
/// The list holds the fields of format version 1, which version 2 has too. `p03_state.rs`
/// changes every field the engine's schema names, so it changes the two box fields of
/// version 2 as well; that at least one change of each is accepted is asserted by the
/// Phase 4 test of the boxes in the image (`acceptance/tests/p04_image.rs`), because this
/// list must hold for an engine that still writes version 1.
pub const VALUE_FIELDS: [(&str, &str); 28] = [
    ("world", "tick"),
    ("world", "tick_nanos"),
    ("world", "substeps"),
    ("world", "gravity"),
    ("bodies", "generation"),
    ("bodies", "flags"),
    ("bodies", "user_tag"),
    ("bodies", "position"),
    ("bodies", "orientation"),
    ("bodies", "linear_velocity"),
    ("bodies", "angular_velocity"),
    ("bodies", "force"),
    ("bodies", "torque"),
    ("bodies", "inverse_mass"),
    ("bodies", "inverse_inertia"),
    ("bodies", "principal_rotation"),
    ("bodies", "center_of_mass"),
    ("bodies", "gravity_scale"),
    ("bodies", "linear_damping"),
    ("bodies", "angular_damping"),
    ("shapes", "generation"),
    ("shapes", "size"),
    ("shapes", "local_position"),
    ("shapes", "local_rotation"),
    ("shapes", "density"),
    ("shapes", "static_friction"),
    ("shapes", "kinetic_friction"),
    ("shapes", "restitution"),
];

/// The other fields of `SNAPSHOT.md` section 4. With `VALUE_FIELDS` this is every field
/// of image format version 1, so a schema that lacks one of them fails AT-03-08.
pub const LINK_FIELDS: [(&str, &str); 13] = [
    ("assets", "id"),
    ("assets", "content_hash"),
    ("assets", "kind"),
    ("bodies", "in_use"),
    ("bodies", "first_shape"),
    ("body_free", "slot"),
    ("shapes", "in_use"),
    ("shapes", "kind"),
    ("shapes", "asset_slot"),
    ("shapes", "body"),
    ("shapes", "next_shape"),
    ("shape_free", "slot"),
    ("joint_free", "slot"),
];
