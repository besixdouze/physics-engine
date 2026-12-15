//! What a world holds, read from its portable image: the stored pose of every body (the
//! centre of mass, `docs/spec/MATH.md` 1) and the data of every shape. The Phase 4 oracles
//! work from these numbers, so they judge the engine against the exact state it has and
//! not against a pose that was rounded once more on its way out (`body_state` reports the
//! origin, `docs/DECISIONS.md` D-033).
//!
//! This is a helper, not an oracle: it computes nothing. It finds the fields by their
//! names in `phys_world::image_schema()` and the sections in the frame of
//! `docs/spec/SNAPSHOT.md` 2, so it reads whatever format version the engine writes. What
//! each field means is pinned by AT-03-08 (`p03_state.rs`).

use crate::p03::num::*;
use phys_world::{FieldKind, PartSchema, image_schema};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Static,
    Kinematic,
    Dynamic,
}

#[derive(Clone, Copy, Debug)]
pub struct StoredBody {
    pub in_use: bool,
    pub generation: u32,
    pub kind: Kind,
    pub enabled: bool,
    pub asleep: bool,
    pub tag: u64,
    /// The centre of mass, world axes.
    pub pos: V3,
    /// Body axes to world axes, as stored (unit to `f32` accuracy).
    pub rot: Q4,
    pub linear: V3,
    pub angular: V3,
    /// The centre of mass in the body's frame, measured from the body's origin.
    pub com: V3,
    /// Where the `position` field of this body is in the image.
    pub position_at: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct StoredShape {
    pub in_use: bool,
    pub generation: u32,
    /// 0 sphere, 1 box, 2 capsule, 3 hull.
    pub kind: u32,
    pub asset_slot: u32,
    pub size: V3,
    pub local_pos: V3,
    pub local_rot: Q4,
    pub body: u32,
}

#[derive(Clone, Debug)]
pub struct Stored {
    pub tick: u64,
    /// The asset ID of every asset slot.
    pub asset_ids: Vec<u64>,
    pub bodies: Vec<StoredBody>,
    pub shapes: Vec<StoredShape>,
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"))
}

fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().expect("eight bytes"))
}

fn f32_at(bytes: &[u8], at: usize) -> f64 {
    f64::from(f32::from_bits(u32_at(bytes, at)))
}

fn v3_at(bytes: &[u8], at: usize) -> V3 {
    [
        f32_at(bytes, at),
        f32_at(bytes, at + 4),
        f32_at(bytes, at + 8),
    ]
}

fn q4_at(bytes: &[u8], at: usize) -> Q4 {
    [
        f32_at(bytes, at),
        f32_at(bytes, at + 4),
        f32_at(bytes, at + 8),
        f32_at(bytes, at + 12),
    ]
}

/// The first part of a section: where its records start, how many there are, and its
/// schema. The section table is at byte 40 of the header, 24 bytes for each section from
/// section 1 on: number, reserved, offset, length (`SNAPSHOT.md` 2).
fn part(bytes: &[u8], section: &str) -> (usize, usize, &'static PartSchema) {
    let schema = image_schema()
        .iter()
        .find(|s| s.name == section)
        .unwrap_or_else(|| panic!("image_schema() has no section {section:?}"));
    let entry = 40 + 24 * (schema.id as usize - 1);
    assert_eq!(
        u32_at(bytes, entry),
        schema.id,
        "the section table does not hold section {} at its place",
        schema.id
    );
    let start = u64_at(bytes, entry + 8) as usize;
    let part = &schema.parts[0];
    if part.counted {
        (start + 4, u32_at(bytes, start) as usize, part)
    } else {
        (start, 1, part)
    }
}

fn offset(part: &PartSchema, name: &str, kind: FieldKind) -> usize {
    let field = part
        .fields
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("the part {:?} has no field {name:?}", part.name));
    assert_eq!(field.kind, kind, "the kind of {}.{name}", part.name);
    field.offset as usize
}

/// Reads the bodies, the shapes and the asset IDs of an image the engine wrote.
pub fn read(bytes: &[u8]) -> Stored {
    let (world_at, _, world) = part(bytes, "world");
    let tick = u64_at(bytes, world_at + offset(world, "tick", FieldKind::U64));

    let (at, count, p) = part(bytes, "assets");
    let id = offset(p, "id", FieldKind::U64);
    let asset_ids = (0..count)
        .map(|k| u64_at(bytes, at + k * p.record_len as usize + id))
        .collect();

    let (at, count, p) = part(bytes, "bodies");
    let f = |name: &str, kind: FieldKind| offset(p, name, kind);
    let (generation, in_use, flags, tag) = (
        f("generation", FieldKind::U32),
        f("in_use", FieldKind::U32),
        f("flags", FieldKind::U32),
        f("user_tag", FieldKind::U64),
    );
    let (position, orientation, linear, angular, com) = (
        f("position", FieldKind::Vec3),
        f("orientation", FieldKind::Quat),
        f("linear_velocity", FieldKind::Vec3),
        f("angular_velocity", FieldKind::Vec3),
        f("center_of_mass", FieldKind::Vec3),
    );
    let bodies = (0..count)
        .map(|k| {
            let r = at + k * p.record_len as usize;
            let bits = u32_at(bytes, r + flags);
            StoredBody {
                in_use: u32_at(bytes, r + in_use) == 1,
                generation: u32_at(bytes, r + generation),
                // SNAPSHOT.md 4: bits 0 and 1 are the type, bit 2 enabled, bit 3 asleep.
                kind: match bits & 3 {
                    0 => Kind::Static,
                    1 => Kind::Kinematic,
                    _ => Kind::Dynamic,
                },
                enabled: bits & 4 != 0,
                asleep: bits & 8 != 0,
                tag: u64_at(bytes, r + tag),
                pos: v3_at(bytes, r + position),
                rot: q4_at(bytes, r + orientation),
                linear: v3_at(bytes, r + linear),
                angular: v3_at(bytes, r + angular),
                com: v3_at(bytes, r + com),
                position_at: r + position,
            }
        })
        .collect();

    let (at, count, p) = part(bytes, "shapes");
    let f = |name: &str, kind: FieldKind| offset(p, name, kind);
    let (generation, in_use, kind, asset_slot, body) = (
        f("generation", FieldKind::U32),
        f("in_use", FieldKind::U32),
        f("kind", FieldKind::U32),
        f("asset_slot", FieldKind::U32),
        f("body", FieldKind::U32),
    );
    let (size, local_pos, local_rot) = (
        f("size", FieldKind::Vec3),
        f("local_position", FieldKind::Vec3),
        f("local_rotation", FieldKind::Quat),
    );
    let shapes = (0..count)
        .map(|k| {
            let r = at + k * p.record_len as usize;
            StoredShape {
                in_use: u32_at(bytes, r + in_use) == 1,
                generation: u32_at(bytes, r + generation),
                kind: u32_at(bytes, r + kind),
                asset_slot: u32_at(bytes, r + asset_slot),
                size: v3_at(bytes, r + size),
                local_pos: v3_at(bytes, r + local_pos),
                local_rot: q4_at(bytes, r + local_rot),
                body: u32_at(bytes, r + body),
            }
        })
        .collect();

    Stored {
        tick,
        asset_ids,
        bodies,
        shapes,
    }
}
