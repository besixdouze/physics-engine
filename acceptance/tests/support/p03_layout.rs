//! The byte layout of the portable image, format versions 1 to 3, as the test's own tables:
//! written from `docs/spec/SNAPSHOT.md` sections 1, 2 and 4 and from nothing else. Review
//! finding m12 of `docs/phases/phase-03/P03-test-REVIEW.md`: without it an engine with
//! another layout under format version 1, or with the body's origin where the document says
//! "the centre of mass", passed every test.
//!
//! **Two versions** (the user's decision of 2026-12-14, `docs/DECISIONS.md` D-042, point 1).
//! Version 2 is version 1 with the enlarged box of `docs/spec/MATH.md` 5.2 at the end of a
//! shape's record, 104 bytes in place of 80; nothing else differs. The version an image
//! names in its header chooses the table it is held against, and the table the engine's
//! schema is compared with is chosen by the length of its shape record. So an engine that
//! writes version 1 is held to the table of version 1 as before, and no mixture of the two
//! passes. `write_model` still writes version 1: the images it makes are wrong, or right, in
//! what the versions share.
//!
//! **Version 3** (Phase 5, `docs/phases/phase-05/PLAN.md` section 6) is version 2 with the
//! mass that the host set, `set_mass`, at the end of a body's record, 160 bytes in place of
//! 156. The lengths of the two records together choose the table for a schema.
//!
//! Three things live here, and none of them uses the engine:
//! - `SECTIONS`: offsets, kinds and record lengths, to compare with `image_schema()`;
//! - `check`: reads an image at those offsets, little-endian, and compares the values with
//!   what a test put into the world;
//! - `write_model`: writes an image field after field in the order of the document's
//!   tables, with no offset anywhere. The layout test gives its output to `check` before
//!   it asks the engine: a right image must pass and wrong ones must fail (the N-oracles).
//!   Because one side counts offsets and the other only appends, a slip in either shows.
//!
//! This is a helper, not an oracle: it computes no physical value.

use super::image::{self, END_MAGIC, FieldAt, MAGIC, Tables};
use phys_world::{FieldKind as K, FieldSchema, PartSchema, SectionSchema};

const fn field(name: &'static str, kind: K, offset: u32) -> FieldSchema {
    FieldSchema { name, kind, offset }
}

const fn part(
    name: &'static str,
    counted: bool,
    record_len: u32,
    fields: &'static [FieldSchema],
) -> PartSchema {
    PartSchema {
        name,
        counted,
        record_len,
        fields,
    }
}

// SNAPSHOT.md section 4, table by table.
const WORLD: &[FieldSchema] = &[
    field("tick", K::U64, 0),
    field("tick_nanos", K::U64, 8),
    field("substeps", K::U32, 16),
    field("gravity", K::Vec3, 20),
];
const ASSETS: &[FieldSchema] = &[
    field("id", K::U64, 0),
    field("content_hash", K::U64, 8),
    field("kind", K::U32, 16),
];
const BODIES: &[FieldSchema] = &[
    field("generation", K::U32, 0),
    field("in_use", K::U32, 4),
    field("flags", K::U32, 8),
    field("first_shape", K::U32, 12),
    field("user_tag", K::U64, 16),
    field("position", K::Vec3, 24),
    field("orientation", K::Quat, 36),
    field("linear_velocity", K::Vec3, 52),
    field("angular_velocity", K::Vec3, 64),
    field("force", K::Vec3, 76),
    field("torque", K::Vec3, 88),
    field("inverse_mass", K::F32, 100),
    field("inverse_inertia", K::Vec3, 104),
    field("principal_rotation", K::Quat, 116),
    field("center_of_mass", K::Vec3, 132),
    field("gravity_scale", K::F32, 144),
    field("linear_damping", K::F32, 148),
    field("angular_damping", K::F32, 152),
];
/// Format version 3: the record of versions 1 and 2 and then the mass the host set.
const BODIES_3: &[FieldSchema] = &[
    field("generation", K::U32, 0),
    field("in_use", K::U32, 4),
    field("flags", K::U32, 8),
    field("first_shape", K::U32, 12),
    field("user_tag", K::U64, 16),
    field("position", K::Vec3, 24),
    field("orientation", K::Quat, 36),
    field("linear_velocity", K::Vec3, 52),
    field("angular_velocity", K::Vec3, 64),
    field("force", K::Vec3, 76),
    field("torque", K::Vec3, 88),
    field("inverse_mass", K::F32, 100),
    field("inverse_inertia", K::Vec3, 104),
    field("principal_rotation", K::Quat, 116),
    field("center_of_mass", K::Vec3, 132),
    field("gravity_scale", K::F32, 144),
    field("linear_damping", K::F32, 148),
    field("angular_damping", K::F32, 152),
    field("set_mass", K::F32, 156),
];
const SLOT: &[FieldSchema] = &[field("slot", K::U32, 0)];
const SHAPES: &[FieldSchema] = &[
    field("generation", K::U32, 0),
    field("in_use", K::U32, 4),
    field("kind", K::U32, 8),
    field("asset_slot", K::U32, 12),
    field("size", K::Vec3, 16),
    field("local_position", K::Vec3, 28),
    field("local_rotation", K::Quat, 40),
    field("density", K::F32, 56),
    field("static_friction", K::F32, 60),
    field("kinetic_friction", K::F32, 64),
    field("restitution", K::F32, 68),
    field("body", K::U32, 72),
    field("next_shape", K::U32, 76),
];
/// Format version 2: the record of version 1 and then the enlarged box.
const SHAPES_2: &[FieldSchema] = &[
    field("generation", K::U32, 0),
    field("in_use", K::U32, 4),
    field("kind", K::U32, 8),
    field("asset_slot", K::U32, 12),
    field("size", K::Vec3, 16),
    field("local_position", K::Vec3, 28),
    field("local_rotation", K::Quat, 40),
    field("density", K::F32, 56),
    field("static_friction", K::F32, 60),
    field("kinetic_friction", K::F32, 64),
    field("restitution", K::F32, 68),
    field("body", K::U32, 72),
    field("next_shape", K::U32, 76),
    field("aabb_min", K::Vec3, 80),
    field("aabb_max", K::Vec3, 92),
];

/// Record lengths of SNAPSHOT.md section 4.
pub const WORLD_LEN: u32 = 32;
pub const ASSET_LEN: u32 = 20;
pub const BODY_LEN: u32 = 156;
/// The body record of format version 3.
pub const BODY_LEN_3: u32 = 160;
pub const SHAPE_LEN: u32 = 80;
/// The shape record of format version 2.
pub const SHAPE_LEN_2: u32 = 104;
pub const SLOT_LEN: u32 = 4;
/// "or `0xFFFFFFFF` for none".
pub const NONE: u32 = 0xFFFF_FFFF;

/// Sections 2 to 10 of image format version 1.
const SECTIONS_1: [SectionSchema; 9] = [
    SectionSchema {
        id: 2,
        name: "world",
        parts: &[part("world", false, WORLD_LEN, WORLD)],
    },
    SectionSchema {
        id: 3,
        name: "assets",
        parts: &[part("assets", true, ASSET_LEN, ASSETS)],
    },
    SectionSchema {
        id: 4,
        name: "bodies",
        parts: &[part("bodies", true, BODY_LEN, BODIES)],
    },
    SectionSchema {
        id: 5,
        name: "body_free",
        parts: &[part("body_free", true, SLOT_LEN, SLOT)],
    },
    SectionSchema {
        id: 6,
        name: "shapes",
        parts: &[part("shapes", true, SHAPE_LEN, SHAPES)],
    },
    SectionSchema {
        id: 7,
        name: "shape_free",
        parts: &[part("shape_free", true, SLOT_LEN, SLOT)],
    },
    SectionSchema {
        id: 8,
        name: "joints",
        parts: &[
            part("joints", true, 0, &[]),
            part("joint_free", true, SLOT_LEN, SLOT),
        ],
    },
    SectionSchema {
        id: 9,
        name: "manifolds",
        parts: &[part("manifolds", true, 0, &[])],
    },
    SectionSchema {
        id: 10,
        name: "events",
        parts: &[part("events", true, 0, &[])],
    },
];

/// Section 6 of image format version 2.
const SHAPES_SECTION_2: SectionSchema = SectionSchema {
    id: 6,
    name: "shapes",
    parts: &[part("shapes", true, SHAPE_LEN_2, SHAPES_2)],
};
/// Sections 2 to 10 of image format version 2: version 1 with another section 6.
const SECTIONS_2: [SectionSchema; 9] = {
    let mut sections = SECTIONS_1;
    assert!(sections[4].id == SHAPES_SECTION_2.id);
    sections[4] = SHAPES_SECTION_2;
    sections
};

/// Section 4 of image format version 3.
const BODIES_SECTION_3: SectionSchema = SectionSchema {
    id: 4,
    name: "bodies",
    parts: &[part("bodies", true, BODY_LEN_3, BODIES_3)],
};
/// Sections 2 to 10 of image format version 3: version 2 with another section 4.
const SECTIONS_3: [SectionSchema; 9] = {
    let mut sections = SECTIONS_2;
    assert!(sections[2].id == BODIES_SECTION_3.id);
    sections[2] = BODIES_SECTION_3;
    sections
};

/// The test's own tables of `SNAPSHOT.md` section 4, one for each format version.
pub struct Versions {
    one: [SectionSchema; 9],
    two: [SectionSchema; 9],
    three: [SectionSchema; 9],
}

pub const SECTIONS: Versions = Versions {
    one: SECTIONS_1,
    two: SECTIONS_2,
    three: SECTIONS_3,
};

impl Tables for Versions {
    fn of_version(&self, version: u32) -> &[SectionSchema] {
        match version {
            3 => &self.three,
            2 => &self.two,
            _ => &self.one,
        }
    }
}

// ---------------------------------------------------------------- comparing two schemas

/// One part of a schema as owned data, so that a test can make wrong copies of it. The
/// fields are sorted by offset: `SNAPSHOT.md` 3 fixes the offsets, not the order of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartLayout {
    pub section: u32,
    pub section_name: String,
    pub name: String,
    pub counted: bool,
    pub record_len: u32,
    pub fields: Vec<(String, K, u32)>,
}

/// The sections as owned data. Of the test's own tables it is version 1; `compare` turns
/// that into version 2 or 3 where the other side has the records of that version.
pub fn describe<T: Tables + ?Sized>(tables: &T) -> Vec<PartLayout> {
    let mut out = Vec::new();
    for section in tables.of_version(1) {
        for part in section.parts {
            let mut fields: Vec<(String, K, u32)> = part
                .fields
                .iter()
                .map(|f| (f.name.to_string(), f.kind, f.offset))
                .collect();
            fields.sort_by_key(|f| f.2);
            out.push(PartLayout {
                section: section.id,
                section_name: section.name.to_string(),
                name: part.name.to_string(),
                counted: part.counted,
                record_len: part.record_len,
                fields,
            });
        }
    }
    out
}

/// The fields of every part start at 0, follow each other with no gap and end at the record
/// length (`SNAPSHOT.md` 3). The same rule that `image::walk` applies to a real image.
pub fn tiles(parts: &[PartLayout]) -> Result<(), String> {
    for part in parts {
        let mut covered = 0u32;
        for (name, kind, offset) in &part.fields {
            if *offset != covered {
                return Err(format!(
                    "{}.{name} at {offset} leaves a gap or overlaps",
                    part.name
                ));
            }
            covered += image::kind_len(*kind) as u32;
        }
        if covered != part.record_len {
            return Err(format!(
                "{}: fields cover {covered} bytes of a {} byte record",
                part.name, part.record_len
            ));
        }
    }
    Ok(())
}

/// The lengths of the body and the shape record, which tell the format versions apart.
fn record_lens(parts: &[PartLayout]) -> [Option<u32>; 2] {
    ["bodies", "shapes"].map(|name| {
        let part = parts.iter().find(|p| p.name == name);
        part.map(|p| p.record_len)
    })
}

/// `own` with another record of one part. Every other part stays as it is.
fn with_record(
    own: &[PartLayout],
    name: &str,
    len: u32,
    fields: &[FieldSchema],
) -> Vec<PartLayout> {
    let mut parts = own.to_vec();
    for part in parts.iter_mut().filter(|p| p.name == name) {
        part.record_len = len;
        part.fields = fields
            .iter()
            .map(|f| (f.name.to_string(), f.kind, f.offset))
            .collect();
    }
    parts
}

/// The pass rule of the layout test for a schema: `other` is `own`, part for part and
/// field for field: section number and name, part name, counted or not, record length, and
/// every field's name, kind and offset. `own` is version 1; if `other` has a shape record
/// of 104 bytes it is held to version 2, and if it has a body record of 160 bytes as well,
/// to version 3, every other part included. A body record of 160 bytes beside a shape
/// record of 80 is of no version.
pub fn compare(own: &[PartLayout], other: &[PartLayout]) -> Result<(), String> {
    let [bodies, shapes] = record_lens(other);
    if record_lens(own) != [Some(BODY_LEN), Some(SHAPE_LEN)] || shapes != Some(SHAPE_LEN_2) {
        return compare_parts(own, other);
    }
    let two = with_record(own, "shapes", SHAPE_LEN_2, SHAPES_2);
    if bodies != Some(BODY_LEN_3) {
        return compare_parts(&two, other);
    }
    let three = with_record(&two, "bodies", BODY_LEN_3, BODIES_3);
    compare_parts(&three, other)
}

fn compare_parts(own: &[PartLayout], other: &[PartLayout]) -> Result<(), String> {
    if own.len() != other.len() {
        return Err(format!(
            "{} parts, SNAPSHOT.md has {}",
            other.len(),
            own.len()
        ));
    }
    for (a, b) in own.iter().zip(other) {
        if (a.section, &a.section_name, &a.name, a.counted)
            != (b.section, &b.section_name, &b.name, b.counted)
        {
            return Err(format!(
                "part {}.{} of section {} (counted: {}) where SNAPSHOT.md has {}.{} of section {} (counted: {})",
                b.section_name,
                b.name,
                b.section,
                b.counted,
                a.section_name,
                a.name,
                a.section,
                a.counted
            ));
        }
        if a.record_len != b.record_len {
            return Err(format!(
                "{}: a record of {} bytes, SNAPSHOT.md says {}",
                a.name, b.record_len, a.record_len
            ));
        }
        if a.fields.len() != b.fields.len() {
            return Err(format!(
                "{}: {} fields, SNAPSHOT.md has {}",
                a.name,
                b.fields.len(),
                a.fields.len()
            ));
        }
        for (fa, fb) in a.fields.iter().zip(&b.fields) {
            if fa != fb {
                return Err(format!(
                    "{}: field {} ({:?}) at offset {}, SNAPSHOT.md has {} ({:?}) at offset {}",
                    a.name, fb.0, fb.1, fb.2, fa.0, fa.1, fa.2
                ));
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- a test-side image

/// One body slot of a test-side image, every value as it will be stored.
#[derive(Clone, Debug)]
pub struct ModelBody {
    pub generation: u32,
    pub in_use: bool,
    pub flags: u32,
    pub first_shape: u32,
    pub user_tag: u64,
    pub position: [f32; 3],
    pub orientation: [f32; 4],
    pub linear_velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
    pub force: [f32; 3],
    pub torque: [f32; 3],
    pub inverse_mass: f32,
    pub inverse_inertia: [f32; 3],
    pub principal_rotation: [f32; 4],
    pub center_of_mass: [f32; 3],
    pub gravity_scale: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
}

impl ModelBody {
    /// A slot that is not in use: "every field after `in_use` equal to zero".
    pub fn free(generation: u32) -> ModelBody {
        ModelBody {
            generation,
            in_use: false,
            flags: 0,
            first_shape: 0,
            user_tag: 0,
            position: [0.0; 3],
            orientation: [0.0; 4],
            linear_velocity: [0.0; 3],
            angular_velocity: [0.0; 3],
            force: [0.0; 3],
            torque: [0.0; 3],
            inverse_mass: 0.0,
            inverse_inertia: [0.0; 3],
            principal_rotation: [0.0; 4],
            center_of_mass: [0.0; 3],
            gravity_scale: 0.0,
            linear_damping: 0.0,
            angular_damping: 0.0,
        }
    }
}

/// One shape slot of a test-side image.
#[derive(Clone, Debug)]
pub struct ModelShape {
    pub generation: u32,
    pub in_use: bool,
    pub kind: u32,
    pub asset_slot: u32,
    pub size: [f32; 3],
    pub local_position: [f32; 3],
    pub local_rotation: [f32; 4],
    pub density: f32,
    pub static_friction: f32,
    pub kinetic_friction: f32,
    pub restitution: f32,
    pub body: u32,
    pub next_shape: u32,
}

impl ModelShape {
    pub fn free(generation: u32) -> ModelShape {
        ModelShape {
            generation,
            in_use: false,
            kind: 0,
            asset_slot: 0,
            size: [0.0; 3],
            local_position: [0.0; 3],
            local_rotation: [0.0; 4],
            density: 0.0,
            static_friction: 0.0,
            kinetic_friction: 0.0,
            restitution: 0.0,
            body: 0,
            next_shape: 0,
        }
    }
}

/// A whole test-side image.
#[derive(Clone, Debug)]
pub struct ModelImage {
    pub tick: u64,
    pub tick_nanos: u64,
    pub substeps: u32,
    pub gravity: [f32; 3],
    /// `(id, content hash)`; the kind is 0, a convex hull.
    pub assets: Vec<(u64, u64)>,
    pub bodies: Vec<ModelBody>,
    pub body_free: Vec<u32>,
    pub shapes: Vec<ModelShape>,
    pub shape_free: Vec<u32>,
}

/// The ways `write_model` can write an image wrongly: the N-oracles of the layout test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// As `SNAPSHOT.md` says.
    Nothing,
    /// Sections 2 to 10 with every number big-endian.
    BigEndian,
    /// The body record with `orientation` before `position`: the same 156 bytes, so the
    /// fields still tile and only the values can tell.
    OrientationBeforePosition,
    /// The body record with four more bytes at its end, 160 bytes.
    PaddedBodyRecord,
}

struct Out {
    bytes: Vec<u8>,
    big: bool,
}

impl Out {
    fn u32(&mut self, x: u32) {
        self.bytes.extend(if self.big {
            x.to_be_bytes()
        } else {
            x.to_le_bytes()
        });
    }
    fn u64(&mut self, x: u64) {
        self.bytes.extend(if self.big {
            x.to_be_bytes()
        } else {
            x.to_le_bytes()
        });
    }
    fn f32(&mut self, x: f32) {
        self.u32(x.to_bits());
    }
    fn floats(&mut self, xs: &[f32]) {
        for &x in xs {
            self.f32(x);
        }
    }
}

/// Writes the image field after field, in the order of the tables of `SNAPSHOT.md` 2 and 4.
pub fn write_model(m: &ModelImage, wrong: Wrong) -> Vec<u8> {
    let section = |fill: &dyn Fn(&mut Out)| {
        let mut out = Out {
            bytes: Vec::new(),
            big: wrong == Wrong::BigEndian,
        };
        fill(&mut out);
        out.bytes
    };
    let world = section(&|o| {
        o.u64(m.tick);
        o.u64(m.tick_nanos);
        o.u32(m.substeps);
        o.floats(&m.gravity);
    });
    let assets = section(&|o| {
        o.u32(m.assets.len() as u32);
        for &(id, hash) in &m.assets {
            o.u64(id);
            o.u64(hash);
            o.u32(0);
        }
    });
    let bodies = section(&|o| {
        o.u32(m.bodies.len() as u32);
        for b in &m.bodies {
            o.u32(b.generation);
            o.u32(u32::from(b.in_use));
            o.u32(b.flags);
            o.u32(b.first_shape);
            o.u64(b.user_tag);
            if wrong == Wrong::OrientationBeforePosition {
                o.floats(&b.orientation);
                o.floats(&b.position);
            } else {
                o.floats(&b.position);
                o.floats(&b.orientation);
            }
            o.floats(&b.linear_velocity);
            o.floats(&b.angular_velocity);
            o.floats(&b.force);
            o.floats(&b.torque);
            o.f32(b.inverse_mass);
            o.floats(&b.inverse_inertia);
            o.floats(&b.principal_rotation);
            o.floats(&b.center_of_mass);
            o.f32(b.gravity_scale);
            o.f32(b.linear_damping);
            o.f32(b.angular_damping);
            if wrong == Wrong::PaddedBodyRecord {
                o.u32(0);
            }
        }
    });
    let slots = |list: &[u32]| {
        section(&|o| {
            o.u32(list.len() as u32);
            for &slot in list {
                o.u32(slot);
            }
        })
    };
    let shapes = section(&|o| {
        o.u32(m.shapes.len() as u32);
        for s in &m.shapes {
            o.u32(s.generation);
            o.u32(u32::from(s.in_use));
            o.u32(s.kind);
            o.u32(s.asset_slot);
            o.floats(&s.size);
            o.floats(&s.local_position);
            o.floats(&s.local_rotation);
            o.f32(s.density);
            o.f32(s.static_friction);
            o.f32(s.kinetic_friction);
            o.f32(s.restitution);
            o.u32(s.body);
            o.u32(s.next_shape);
        }
    });
    // Sections 8 to 10: counts of zero. Section 8 has two parts.
    let empty = |parts: usize| section(&|o| (0..parts).for_each(|_| o.u32(0)));
    let state: Vec<Vec<u8>> = vec![
        world,
        assets,
        bodies,
        slots(&m.body_free),
        shapes,
        slots(&m.shape_free),
        empty(2),
        empty(1),
        empty(1),
    ];

    // The frame of SNAPSHOT.md section 2: always little-endian here.
    let total = image::HEADER_LEN + state.iter().map(Vec::len).sum::<usize>() + 16;
    let mut head = Out {
        bytes: Vec::new(),
        big: false,
    };
    head.bytes.extend(MAGIC);
    head.u32(1); // image format version
    head.u32(1); // determinism version
    head.u32(1); // engine version
    head.u32(0); // flags
    head.u64(total as u64);
    head.u32(image::SECTIONS as u32);
    head.u32(0); // reserved
    let mut entry = |number: u32, offset: usize, length: usize| {
        head.u32(number);
        head.u32(0);
        head.u64(offset as u64);
        head.u64(length as u64);
    };
    entry(1, 0, image::HEADER_LEN);
    let mut at = image::HEADER_LEN;
    for (i, bytes) in state.iter().enumerate() {
        entry(i as u32 + 2, at, bytes.len());
        at += bytes.len();
    }
    entry(11, at, 16);
    assert_eq!(
        head.bytes.len(),
        image::HEADER_LEN,
        "the header's own length"
    );
    let mut bytes = head.bytes;
    for part in state {
        bytes.extend(part);
    }
    bytes.extend(END_MAGIC);
    bytes.extend((total as u64).to_le_bytes());
    assert_eq!(bytes.len(), total);
    bytes
}

// ---------------------------------------------------------------- what an image must hold

/// A shape as the test gave it to `create_shape`.
#[derive(Clone, Debug)]
pub struct ExpectShape {
    /// 0 sphere, 1 box, 2 capsule, 3 hull.
    pub kind: u32,
    /// For a hull: the asset's ID.
    pub hull_asset: Option<u64>,
    pub size: [f32; 3],
    pub local_position: [f32; 3],
    pub local_rotation: [f32; 4],
    pub density: f32,
    pub static_friction: f32,
    pub kinetic_friction: f32,
    pub restitution: f32,
}

/// The mass properties of a dynamic body by the oracle.
#[derive(Clone, Debug)]
pub struct ExpectMass {
    /// The centre of mass in world axes: `origin + R(q) c`.
    pub position: [f64; 3],
    /// `c`: the centre of mass from the body's origin, body axes.
    pub center: [f64; 3],
    pub mass: f64,
    /// Principal moments, ascending (`MATH.md` 4.5).
    pub moments: [f64; 3],
    /// The body's size, for the tolerance on lengths.
    pub size: f64,
}

/// A body as the test made it.
#[derive(Clone, Debug)]
pub struct ExpectBody {
    pub user_tag: u64,
    /// Bits 0 and 1: type; bit 2: enabled; bit 3: asleep.
    pub flags: u32,
    pub orientation: [f32; 4],
    pub linear_velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
    /// The force sum for the next tick, to the bit. `None`: not compared.
    pub force: Option<[f32; 3]>,
    /// The torque sum for the next tick, to the bit. `None`: not compared (a force at a
    /// point adds `r x F`, whose rounding no document fixes).
    pub torque: Option<[f32; 3]>,
    pub gravity_scale: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    /// `None` for a static or kinematic body: its inverse mass must be zero, and what its
    /// `position` and `center_of_mass` hold is not compared (no document says).
    pub mass: Option<ExpectMass>,
    pub shapes: Vec<ExpectShape>,
}

#[derive(Clone, Debug)]
pub struct ExpectImage {
    pub tick: u64,
    pub tick_nanos: u64,
    pub substeps: u32,
    pub gravity: [f32; 3],
    pub assets: Vec<(u64, u64)>,
    pub bodies: Vec<ExpectBody>,
    /// Slots that were used and are free now.
    pub free_bodies: usize,
    pub free_shapes: usize,
}

/// The two tolerances of the image rule. The test file names them and gives the reasons.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Relative: mass and principal moments; and, times the size of the body, the centre
    /// of mass in both of its fields.
    pub mass_rel: f64,
    /// How far the length of the stored principal rotation may be from 1.
    pub quat_length: f64,
}

fn bits(xs: &[f32]) -> Vec<u32> {
    xs.iter().map(|x| x.to_bits()).collect()
}

/// Reads at the offsets of `SECTIONS`.
struct Reader<'a> {
    bytes: &'a [u8],
    fields: Vec<FieldAt>,
}

impl Reader<'_> {
    fn at(&self, part: &str, record: usize, name: &str) -> Result<usize, String> {
        self.fields
            .iter()
            .find(|f| f.part == part && f.record == record && f.name == name)
            .map(|f| f.at)
            .ok_or_else(|| format!("no {part}.{name} in record {record}"))
    }
    fn u32(&self, part: &str, record: usize, name: &str) -> Result<u32, String> {
        Ok(image::read_u32(self.bytes, self.at(part, record, name)?))
    }
    fn u64(&self, part: &str, record: usize, name: &str) -> Result<u64, String> {
        Ok(image::read_u64(self.bytes, self.at(part, record, name)?))
    }
    fn floats(&self, part: &str, record: usize, name: &str, n: usize) -> Result<Vec<f32>, String> {
        let at = self.at(part, record, name)?;
        Ok((0..n)
            .map(|i| image::read_f32(self.bytes, at + 4 * i))
            .collect())
    }
    fn count(&self, part: &str, name: &str) -> usize {
        self.fields
            .iter()
            .filter(|f| f.part == part && f.name == name)
            .count()
    }
    /// The floats must be these bits exactly.
    fn same(&self, part: &str, record: usize, name: &str, want: &[f32]) -> Result<(), String> {
        let got = self.floats(part, record, name, want.len())?;
        if bits(&got) == bits(want) {
            Ok(())
        } else {
            Err(format!(
                "{part}.{name} of record {record} is {got:?}, expected {want:?}"
            ))
        }
    }
    fn same_u32(&self, part: &str, record: usize, name: &str, want: u32) -> Result<(), String> {
        let got = self.u32(part, record, name)?;
        if got == want {
            Ok(())
        } else {
            Err(format!(
                "{part}.{name} of record {record} is {got:#x}, expected {want:#x}"
            ))
        }
    }
}

fn close(what: &str, got: f64, want: f64, allowed: f64) -> Result<(), String> {
    if (got - want).abs() <= allowed {
        Ok(())
    } else {
        Err(format!(
            "{what} is {got:e}, expected {want:e} within {allowed:e}"
        ))
    }
}

/// The pass rule of the layout test for an image: the test's own table tiles it, and every
/// value the test put into the world is at the offset, of the size and in the byte order
/// that `SNAPSHOT.md` gives, with the meaning it gives (the centre of mass in `position`,
/// links as slot numbers, free slots as zeros). From format version 2 on every shape in use also
/// has a box by the rule of `NETCODE.md` 6: six finite numbers, no minimum above its
/// maximum. That the box is the right one is not judged here: the Phase 4 test of the boxes
/// in the image compares it with the shape's exact box (`acceptance/tests/p04_image.rs`). In
/// format version 3 the mass the host set is 0 for every body: no world of this rule sets one
/// (AT-05-04 does, `acceptance/tests/p05_mass.rs`).
pub fn check(bytes: &[u8], want: &ExpectImage, limits: &Limits) -> Result<(), String> {
    let fields = image::walk(bytes, &SECTIONS)
        .map_err(|why| format!("the layout of SNAPSHOT.md does not fit the image: {why}"))?;
    let version = image::format_version(bytes);
    let boxes = version >= 2;
    let set_masses = version >= 3;
    let body_len = if set_masses { BODY_LEN_3 } else { BODY_LEN };
    let shape_len = if boxes { SHAPE_LEN_2 } else { SHAPE_LEN };
    let r = Reader { bytes, fields };

    // Section 2.
    if r.u64("world", 0, "tick")? != want.tick {
        return Err(format!(
            "world.tick is {}, expected {}",
            r.u64("world", 0, "tick")?,
            want.tick
        ));
    }
    if r.u64("world", 0, "tick_nanos")? != want.tick_nanos {
        return Err(format!(
            "world.tick_nanos is {}, expected {}",
            r.u64("world", 0, "tick_nanos")?,
            want.tick_nanos
        ));
    }
    r.same_u32("world", 0, "substeps", want.substeps)?;
    r.same("world", 0, "gravity", &want.gravity)?;

    // Section 3: every asset once, with its hash and kind 0.
    let assets = r.count("assets", "id");
    if assets != want.assets.len() {
        return Err(format!(
            "{assets} asset slots, expected {}",
            want.assets.len()
        ));
    }
    let mut asset_slot_of = Vec::new();
    for &(id, hash) in &want.assets {
        let slot = (0..assets)
            .find(|&k| r.u64("assets", k, "id") == Ok(id))
            .ok_or_else(|| format!("no asset slot holds the ID {id:#x}"))?;
        if r.u64("assets", slot, "content_hash")? != hash {
            return Err(format!("asset {id:#x}: another content hash"));
        }
        r.same_u32("assets", slot, "kind", 0)?;
        asset_slot_of.push((id, slot as u32));
    }

    // Sections 4 and 5: the slots ever used, the free ones as zeros and on the free list.
    let slots = r.count("bodies", "in_use");
    if slots != want.bodies.len() + want.free_bodies {
        return Err(format!(
            "{slots} body slots, expected {} in use and {} free",
            want.bodies.len(),
            want.free_bodies
        ));
    }
    let free_list: Vec<u32> = (0..r.count("body_free", "slot"))
        .map(|k| r.u32("body_free", k, "slot"))
        .collect::<Result<_, _>>()?;
    let mut free_found = Vec::new();
    for k in 0..slots {
        if r.u32("bodies", k, "generation")? == 0 {
            return Err(format!("body slot {k} has generation 0"));
        }
        match r.u32("bodies", k, "in_use")? {
            1 => {}
            0 => {
                let start = r.at("bodies", k, "in_use")? + 4;
                let end = r.at("bodies", k, "generation")? + body_len as usize;
                if bytes[start..end].iter().any(|&b| b != 0) {
                    return Err(format!("free body slot {k} is not zero after in_use"));
                }
                free_found.push(k as u32);
            }
            other => return Err(format!("body slot {k} has in_use = {other}")),
        }
    }
    let mut listed = free_list.clone();
    listed.sort_unstable();
    if listed != free_found || free_found.len() != want.free_bodies {
        return Err(format!(
            "free body slots {free_found:?}, the free list holds {free_list:?}, expected {} free",
            want.free_bodies
        ));
    }

    // Sections 6 and 7, the same way.
    let shape_slots = r.count("shapes", "in_use");
    let shape_free: Vec<u32> = (0..r.count("shape_free", "slot"))
        .map(|k| r.u32("shape_free", k, "slot"))
        .collect::<Result<_, _>>()?;
    let mut shapes_free_found = Vec::new();
    for k in 0..shape_slots {
        if r.u32("shapes", k, "generation")? == 0 {
            return Err(format!("shape slot {k} has generation 0"));
        }
        if r.u32("shapes", k, "in_use")? == 0 {
            let start = r.at("shapes", k, "in_use")? + 4;
            let end = r.at("shapes", k, "generation")? + shape_len as usize;
            if bytes[start..end].iter().any(|&b| b != 0) {
                return Err(format!("free shape slot {k} is not zero after in_use"));
            }
            shapes_free_found.push(k as u32);
        } else if boxes {
            let min = r.floats("shapes", k, "aabb_min", 3)?;
            let max = r.floats("shapes", k, "aabb_max", 3)?;
            let is_box =
                (0..3).all(|i| min[i].is_finite() && max[i].is_finite() && min[i] <= max[i]);
            if !is_box {
                return Err(format!(
                    "shape slot {k} is in use and its box is {min:?} to {max:?}"
                ));
            }
        }
    }
    let mut listed = shape_free.clone();
    listed.sort_unstable();
    let shapes_in_use: usize = want.bodies.iter().map(|b| b.shapes.len()).sum();
    if listed != shapes_free_found
        || shapes_free_found.len() != want.free_shapes
        || shape_slots != shapes_in_use + want.free_shapes
    {
        return Err(format!(
            "{shape_slots} shape slots with {shapes_free_found:?} free, the free list holds {shape_free:?}; \
             expected {shapes_in_use} in use and {} free",
            want.free_shapes
        ));
    }

    // Every body, found by its tag.
    for b in &want.bodies {
        let k = (0..slots)
            .find(|&k| {
                r.u32("bodies", k, "in_use") == Ok(1)
                    && r.u64("bodies", k, "user_tag") == Ok(b.user_tag)
            })
            .ok_or_else(|| format!("no body slot in use holds the tag {:#x}", b.user_tag))?;
        let who = format!("the body with tag {:#x}", b.user_tag);
        r.same_u32("bodies", k, "flags", b.flags)
            .map_err(|why| format!("{who}: {why}"))?;
        r.same("bodies", k, "orientation", &b.orientation)?;
        r.same("bodies", k, "linear_velocity", &b.linear_velocity)?;
        r.same("bodies", k, "angular_velocity", &b.angular_velocity)?;
        if let Some(force) = &b.force {
            r.same("bodies", k, "force", force)?;
        }
        if let Some(torque) = &b.torque {
            r.same("bodies", k, "torque", torque)?;
        }
        r.same("bodies", k, "gravity_scale", &[b.gravity_scale])?;
        r.same("bodies", k, "linear_damping", &[b.linear_damping])?;
        r.same("bodies", k, "angular_damping", &[b.angular_damping])?;
        if set_masses {
            r.same("bodies", k, "set_mass", &[0.0])?;
        }
        let inverse_mass = f64::from(r.floats("bodies", k, "inverse_mass", 1)?[0]);
        let inverse_inertia = r.floats("bodies", k, "inverse_inertia", 3)?;
        match &b.mass {
            None => {
                // "0 for a static or kinematic body" (SNAPSHOT.md 4; NETCODE.md 6).
                if inverse_mass != 0.0 {
                    return Err(format!(
                        "{who} is static or kinematic and has inverse mass {inverse_mass:e}"
                    ));
                }
            }
            Some(m) => {
                close(
                    &format!("{who}: 1 / inverse_mass"),
                    1.0 / inverse_mass,
                    m.mass,
                    limits.mass_rel * m.mass,
                )?;
                // Ascending moments are descending inverse moments, in the same order.
                for i in 0..3 {
                    close(
                        &format!("{who}: 1 / inverse_inertia[{i}]"),
                        1.0 / f64::from(inverse_inertia[i]),
                        m.moments[i],
                        limits.mass_rel * m.moments[i],
                    )?;
                }
                let position = r.floats("bodies", k, "position", 3)?;
                let center = r.floats("bodies", k, "center_of_mass", 3)?;
                for i in 0..3 {
                    close(
                        &format!("{who}: position[{i}] (the centre of mass, not the origin)"),
                        f64::from(position[i]),
                        m.position[i],
                        limits.mass_rel * m.size,
                    )?;
                    close(
                        &format!("{who}: center_of_mass[{i}]"),
                        f64::from(center[i]),
                        m.center[i],
                        limits.mass_rel * m.size,
                    )?;
                }
                let p = r.floats("bodies", k, "principal_rotation", 4)?;
                let length = p.iter().map(|x| f64::from(*x).powi(2)).sum::<f64>().sqrt();
                close(
                    &format!("{who}: length of principal_rotation"),
                    length,
                    1.0,
                    limits.quat_length,
                )?;
            }
        }

        // The body's shapes: the list from first_shape through next_shape.
        let mut chain = Vec::new();
        let mut next = r.u32("bodies", k, "first_shape")?;
        while next != NONE {
            if next as usize >= shape_slots || chain.contains(&next) {
                return Err(format!(
                    "{who}: its shape list leaves the slots or runs in a circle at {next}"
                ));
            }
            chain.push(next);
            next = r.u32("shapes", chain[chain.len() - 1] as usize, "next_shape")?;
        }
        if chain.len() != b.shapes.len() {
            return Err(format!(
                "{who}: {} shapes on its list, expected {}",
                chain.len(),
                b.shapes.len()
            ));
        }
        let mut unmatched = chain.clone();
        for s in &b.shapes {
            let asset_slot = match s.hull_asset {
                None => NONE,
                Some(id) => {
                    asset_slot_of
                        .iter()
                        .find(|a| a.0 == id)
                        .ok_or_else(|| format!("{who}: its hull asset {id:#x} is not expected"))?
                        .1
                }
            };
            let fits = |slot: u32| -> Result<(), String> {
                let j = slot as usize;
                r.same_u32("shapes", j, "in_use", 1)?;
                r.same_u32("shapes", j, "kind", s.kind)?;
                r.same_u32("shapes", j, "asset_slot", asset_slot)?;
                r.same("shapes", j, "size", &s.size)?;
                r.same("shapes", j, "local_position", &s.local_position)?;
                r.same("shapes", j, "local_rotation", &s.local_rotation)?;
                r.same("shapes", j, "density", &[s.density])?;
                r.same("shapes", j, "static_friction", &[s.static_friction])?;
                r.same("shapes", j, "kinetic_friction", &[s.kinetic_friction])?;
                r.same("shapes", j, "restitution", &[s.restitution])?;
                r.same_u32("shapes", j, "body", k as u32)
            };
            let mut reasons = Vec::new();
            let found = unmatched.iter().position(|&slot| match fits(slot) {
                Ok(()) => true,
                Err(why) => {
                    reasons.push(why);
                    false
                }
            });
            match found {
                Some(i) => {
                    unmatched.remove(i);
                }
                None => {
                    return Err(format!(
                        "{who}: no shape on its list is the shape of kind {} at {:?}: {}",
                        s.kind,
                        s.local_position,
                        reasons.join("; ")
                    ));
                }
            }
        }
    }
    Ok(())
}
