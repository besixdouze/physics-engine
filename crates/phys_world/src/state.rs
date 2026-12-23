//! The state of a `World` as bytes: the portable image, the state hash and the rollback
//! snapshot, and the two ways back (`docs/spec/NETCODE.md` 2 to 6;
//! `docs/spec/SNAPSHOT.md`).
//!
//! **One writer.** [`World::write_state`] writes sections 2 to 10 through the rows of
//! `snapshot.rs`. `write_image` gives it the caller's buffer, `state_hash` an FNV-1a hash
//! and `save_rollback` the snapshot's own buffer. So the three hold the same bytes.
//!
//! **One reader.** `World::fill` puts the records of those bytes into the arrays. It is
//! total: it cannot fail, so it cannot leave a world half filled. `restore_rollback`
//! checks what can be wrong with a snapshot of this build (layout, room, assets) and then
//! fills. `read_image` trusts nothing: it runs the stages of `NETCODE.md` 6 over the bytes
//! first and fills a world of its own only when every stage has passed.

use crate::body::{Material, is_unit_within_tolerance};
use crate::config::{Capacities, WorldConfig};
use crate::error::{CapacityKind, PhysError};
use crate::room::{filled, make_room, room_for_one, with_room};
use crate::snapshot::{
    ASSET_KIND_HULL, AssetRow, AssetTable, BodyRow, Counts, FieldSchema, HEADER_LEN, PART_ASSETS,
    PART_BODIES, PART_BODY_FREE, PART_COUNT, PART_SHAPE_FREE, PART_SHAPES, PART_WORLD, Part,
    RollbackSnapshot, STATE_SECTIONS, ShapeRow, Sink, SliceSink, SlotRow, WorldRow,
    layout_signature, read_frame, walk, write_count, write_end, write_header,
};
use crate::world::{World, is_damping, is_settable_mass};
use phys_collision::{Geometry, ShapeRecord};
use phys_dynamics::{BodyCold, BodyHot, BodyType, FLAG_ALL, FLAG_TYPE_MASK, NO_SHAPE};
use phys_math::Vec3;
use phys_math::fnv::Fnv1a;

// ---- Records and rows ----------------------------------------------------------------------

/// The image row of a body slot. A slot that is not in use is its generation and zeros,
/// whatever the arrays hold (`SNAPSHOT.md` 1, "Canonical").
fn body_row(hot: &BodyHot, cold: &BodyCold) -> BodyRow {
    if !cold.in_use {
        return BodyRow::free(cold.generation);
    }
    BodyRow {
        generation: cold.generation,
        in_use: 1,
        flags: hot.flags,
        first_shape: cold.first_shape,
        user_tag: cold.user_tag,
        position: hot.position,
        orientation: hot.orientation,
        linear_velocity: hot.linear_velocity,
        angular_velocity: hot.angular_velocity,
        force: cold.force,
        torque: cold.torque,
        inverse_mass: hot.inverse_mass,
        inverse_inertia: hot.inverse_inertia,
        principal_rotation: cold.principal_rotation,
        center_of_mass: cold.center_of_mass,
        gravity_scale: cold.gravity_scale,
        linear_damping: cold.linear_damping,
        angular_damping: cold.angular_damping,
        set_mass: cold.set_mass,
    }
}

/// The body slot a row stands for. Total: any `in_use` that is not 0 reads as "in use".
/// A row that this does not write back as it came is not canonical, and the loader of an
/// untrusted image refuses it before it gets here.
fn body_from_row(row: &BodyRow) -> (BodyHot, BodyCold) {
    if row.in_use == 0 {
        return (
            BodyHot::EMPTY,
            BodyCold {
                generation: row.generation,
                ..BodyCold::EMPTY
            },
        );
    }
    (
        BodyHot {
            position: row.position,
            orientation: row.orientation,
            linear_velocity: row.linear_velocity,
            angular_velocity: row.angular_velocity,
            inverse_mass: row.inverse_mass,
            inverse_inertia: row.inverse_inertia,
            flags: row.flags,
        },
        BodyCold {
            force: row.force,
            torque: row.torque,
            principal_rotation: row.principal_rotation,
            center_of_mass: row.center_of_mass,
            gravity_scale: row.gravity_scale,
            linear_damping: row.linear_damping,
            angular_damping: row.angular_damping,
            set_mass: row.set_mass,
            first_shape: row.first_shape,
            user_tag: row.user_tag,
            generation: row.generation,
            in_use: true,
        },
    )
}

fn shape_row(record: &ShapeRecord) -> ShapeRow {
    if !record.in_use {
        return ShapeRow::free(record.generation);
    }
    ShapeRow {
        generation: record.generation,
        in_use: 1,
        kind: record.geometry.kind_code(),
        asset_slot: record.geometry.asset_slot(),
        size: record.geometry.size(),
        local_position: record.local_position,
        local_rotation: record.local_rotation,
        density: record.density,
        static_friction: record.static_friction,
        kinetic_friction: record.kinetic_friction,
        restitution: record.restitution,
        body: record.body,
        next_shape: record.next_shape,
        aabb_min: record.aabb.min,
        aabb_max: record.aabb.max,
    }
}

/// The shape slot a row stands for. Total, as [`body_from_row`]: three geometry fields
/// that are not the one way to write a geometry read as a hull, which does not write back
/// as it came.
fn shape_from_row(row: &ShapeRow) -> ShapeRecord {
    if row.in_use == 0 {
        return ShapeRecord {
            generation: row.generation,
            ..ShapeRecord::EMPTY
        };
    }
    let geometry =
        Geometry::from_image(row.kind, row.size, row.asset_slot).unwrap_or(Geometry::Hull {
            slot: row.asset_slot,
        });
    ShapeRecord {
        geometry,
        local_position: row.local_position,
        local_rotation: row.local_rotation,
        density: row.density,
        static_friction: row.static_friction,
        kinetic_friction: row.kinetic_friction,
        restitution: row.restitution,
        body: row.body,
        next_shape: row.next_shape,
        aabb: row.aabb(),
        generation: row.generation,
        in_use: true,
    }
}

/// The records of a part, one after the other.
fn records<'a>(part: &Part<'a>, len: u32) -> core::slice::ChunksExact<'a, u8> {
    part.records.chunks_exact(len as usize)
}

// ---- The untrusted loader's checks ---------------------------------------------------------

fn offset_of(fields: &[FieldSchema], name: &str) -> usize {
    fields
        .iter()
        .find(|field| field.name == name)
        .map_or(0, |field| field.offset as usize)
}

/// Stage 3 of `NETCODE.md` 6 for one body row. `Err` names the field that is wrong.
///
/// A slot that is not in use: its generation is not zero; that the rest is zeros is the
/// canonical check of the caller. A slot in use: a generation a live slot can have; flag
/// bits that exist and a type that exists; every float finite; both quaternions of unit
/// length within 1e-3; no negative damping; and a possible combination of type and
/// numbers: a body that is not dynamic has inverse mass 0, inverse moments 0 and no
/// force or torque waiting, a static body has no velocity either, and a dynamic body's
/// inverse moments are all zero or all positive. Whether the mass fits the shapes is not
/// judged (`NETCODE.md` 6: "What validation does not judge"), and neither is any finite
/// position: a body outside the world bound is taken and counted, because the engine itself
/// writes images of such worlds (`docs/DECISIONS.md` D-042, point 2).
///
/// The mass the host set (format version 3) is the zero of "from the shapes", written the
/// one way there is (all bits zero), or a mass `set_body_mass` takes: positive, finite,
/// with a finite inverse. So a negative number, a negative zero, a NaN and an infinity are
/// refused at that field. Whether the stored inverse mass is the set mass's is not judged,
/// as it is not judged against the shapes.
fn check_body(row: &BodyRow, shapes: u32) -> Result<(), &'static str> {
    if row.generation == 0 {
        return Err("generation");
    }
    if row.in_use == 0 {
        return Ok(());
    }
    if row.in_use != 1 {
        return Err("in_use");
    }
    // A slot whose generation reached the last one is retired, never in use.
    if row.generation == u32::MAX {
        return Err("generation");
    }
    let body_type = match BodyType::from_code(row.flags & FLAG_TYPE_MASK) {
        Some(body_type) if row.flags & !FLAG_ALL == 0 => body_type,
        _ => return Err("flags"),
    };
    if row.first_shape != NO_SHAPE && row.first_shape >= shapes {
        return Err("first_shape");
    }
    let vectors = [
        (row.position, "position"),
        (row.linear_velocity, "linear_velocity"),
        (row.angular_velocity, "angular_velocity"),
        (row.force, "force"),
        (row.torque, "torque"),
        (row.inverse_inertia, "inverse_inertia"),
        (row.center_of_mass, "center_of_mass"),
    ];
    for (vector, name) in vectors {
        if !vector.is_finite() {
            return Err(name);
        }
    }
    if !is_unit_within_tolerance(row.orientation) {
        return Err("orientation");
    }
    if !is_unit_within_tolerance(row.principal_rotation) {
        return Err("principal_rotation");
    }
    if !(row.inverse_mass.is_finite() && row.inverse_mass >= 0.0) {
        return Err("inverse_mass");
    }
    if !row.gravity_scale.is_finite() {
        return Err("gravity_scale");
    }
    if !is_damping(row.linear_damping) {
        return Err("linear_damping");
    }
    if !is_damping(row.angular_damping) {
        return Err("angular_damping");
    }
    if !(row.set_mass.to_bits() == 0 || is_settable_mass(row.set_mass)) {
        return Err("set_mass");
    }
    let is_zero = |v: Vec3| v.x == 0.0 && v.y == 0.0 && v.z == 0.0;
    let d = row.inverse_inertia;
    let no_inertia = is_zero(d);
    let dynamic = body_type == BodyType::Dynamic;
    if !dynamic && row.inverse_mass != 0.0 {
        return Err("inverse_mass");
    }
    let all_positive = d.x > 0.0 && d.y > 0.0 && d.z > 0.0;
    if !(no_inertia || (dynamic && all_positive)) {
        return Err("inverse_inertia");
    }
    if body_type == BodyType::Static {
        if !is_zero(row.linear_velocity) {
            return Err("linear_velocity");
        }
        if !is_zero(row.angular_velocity) {
            return Err("angular_velocity");
        }
    }
    // A static or a kinematic body takes no force and no torque, and `set_body_type`
    // drops the sums, so the engine never holds one there (the gate review's finding m7;
    // `docs/DECISIONS.md` D-039). A dynamic body may hold them, asleep or disabled too:
    // the sums wait for the end of the tick.
    if !dynamic {
        if !is_zero(row.force) {
            return Err("force");
        }
        if !is_zero(row.torque) {
            return Err("torque");
        }
    }
    Ok(())
}

/// Stage 3 for one shape row: the geometry is written the one way there is and its sizes
/// are valid; a hull names an asset slot that exists; the local pose is finite and its
/// rotation of unit length; the density is positive; the material is one
/// `set_shape_material` takes; the links name slots that exist; the enlarged box has finite
/// corners and no minimum above its maximum.
fn check_shape(row: &ShapeRow, counts: &Counts) -> Result<(), &'static str> {
    if row.generation == 0 {
        return Err("generation");
    }
    if row.in_use == 0 {
        return Ok(());
    }
    if row.in_use != 1 {
        return Err("in_use");
    }
    if row.generation == u32::MAX {
        return Err("generation");
    }
    let Some(geometry) = Geometry::from_image(row.kind, row.size, row.asset_slot) else {
        return Err("kind");
    };
    if !geometry.sizes_are_valid() {
        return Err("size");
    }
    if matches!(geometry, Geometry::Hull { slot } if slot >= counts.assets) {
        return Err("asset_slot");
    }
    if !row.local_position.is_finite() {
        return Err("local_position");
    }
    if !is_unit_within_tolerance(row.local_rotation) {
        return Err("local_rotation");
    }
    if !(row.density.is_finite() && row.density > 0.0) {
        return Err("density");
    }
    let material = Material {
        static_friction: row.static_friction,
        kinetic_friction: row.kinetic_friction,
        restitution: row.restitution,
    };
    if !material.is_valid() {
        // The first of the three that is wrong on its own, else the pair.
        let (s, e) = (row.static_friction, row.restitution);
        return Err(if !(s.is_finite() && s >= 0.0) {
            "static_friction"
        } else if !(e.is_finite() && (0.0..=1.0).contains(&e)) {
            "restitution"
        } else {
            "kinetic_friction"
        });
    }
    if row.body >= counts.bodies {
        return Err("body");
    }
    if row.next_shape != NO_SHAPE && row.next_shape >= counts.shapes {
        return Err("next_shape");
    }
    // The enlarged box is a box. Whether it holds its shape is not judged (`NETCODE.md` 6;
    // `docs/DECISIONS.md` D-044): the broad-phase does not use one that does not.
    if !row.aabb_min.is_finite() {
        return Err("aabb_min");
    }
    if !row.aabb_max.is_finite() {
        return Err("aabb_max");
    }
    if !row.aabb().is_valid() {
        return Err("aabb_min");
    }
    Ok(())
}

/// "Canonical" (`SNAPSHOT.md` 1): the record is the one this build writes for what it
/// reads from it. `rewrite` writes the record back; the bytes must be the same.
fn is_canonical(record: &[u8], rewrite: impl FnOnce(&mut SliceSink<'_>)) -> bool {
    let mut again = [0u8; BodyRow::LEN as usize];
    let Some(room) = again.get_mut(..record.len()) else {
        return false;
    };
    let mut sink = SliceSink::new(room);
    rewrite(&mut sink);
    sink.written() == record.len() && again.get(..record.len()) == Some(record)
}

/// Why stages 3 and 4 end without a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refused {
    /// Something in the image is wrong, at this offset in the state bytes.
    At(usize),
    /// A helper list of the loader got no memory. Nothing is wrong with the image.
    NoMemory,
}

impl From<PhysError> for Refused {
    /// The one error the helper lists can give (`room.rs`).
    fn from(_: PhysError) -> Refused {
        Refused::NoMemory
    }
}

/// Adds an entry to a helper list that was given its room before. If the room were not
/// there it would be asked for, and a refusal would be `NoMemory`: never the end of the
/// process.
fn note<T>(list: &mut Vec<T>, value: T) -> Result<(), Refused> {
    room_for_one(list)?;
    list.push(value);
    Ok(())
}

/// Stage 4, a free list: it holds exactly the free slots, each once. `free[slot]` says
/// whether a slot is free: not in use and not retired. `At` is the offset of the entry
/// that is wrong, or of the list's count if a free slot is missing.
fn check_free_list(list: &Part<'_>, free: &[bool]) -> Result<(), Refused> {
    let mut seen = filled(false, free.len())?;
    for (entry, record) in records(list, SlotRow::LEN).enumerate() {
        let slot = SlotRow::read(record).slot as usize;
        match (free.get(slot), seen.get_mut(slot)) {
            (Some(true), Some(seen)) if !*seen => *seen = true,
            _ => return Err(Refused::At(list.offset + entry * SlotRow::LEN as usize)),
        }
    }
    if seen == free {
        Ok(())
    } else {
        Err(Refused::At(list.offset.saturating_sub(4)))
    }
}

/// Stages 3 and 4 of `NETCODE.md` 6 over the parts [`walk`] found: every record, then the
/// structure. Reads only; [`Refused::At`] is the offset, in the state bytes, of what is
/// wrong.
///
/// Every loop runs over a count that [`walk`] checked against the bytes, and the helper
/// lists have one entry per slot, so the work and the memory are linear in the input. The
/// lists ask for their memory (`room.rs`): without it the answer is [`Refused::NoMemory`].
fn validate(parts: &[Part<'_>; PART_COUNT], counts: &Counts) -> Result<(), Refused> {
    let world = &parts[PART_WORLD];
    let row = WorldRow::read(world.records);
    for (wrong, name) in [
        (row.tick_nanos == 0, "tick_nanos"),
        (row.substeps == 0, "substeps"),
        (!row.gravity.is_finite(), "gravity"),
    ] {
        if wrong {
            return Err(Refused::At(
                world.offset + offset_of(WorldRow::FIELDS, name),
            ));
        }
    }

    let assets = &parts[PART_ASSETS];
    for (slot, record) in records(assets, AssetRow::LEN).enumerate() {
        let at = assets.offset + slot * AssetRow::LEN as usize;
        let row = AssetRow::read(record);
        if row.kind != ASSET_KIND_HULL {
            return Err(Refused::At(at + offset_of(AssetRow::FIELDS, "kind")));
        }
        // An ID names one asset.
        let twice = records(assets, AssetRow::LEN)
            .take(slot)
            .any(|earlier| AssetRow::read(earlier).id == row.id);
        if twice {
            return Err(Refused::At(at));
        }
    }

    // Bodies: each record, and for the structure which slots are free and where each
    // body's shape list begins.
    let bodies = &parts[PART_BODIES];
    let mut body_free: Vec<bool> = with_room(counts.bodies as usize)?;
    let mut heads: Vec<Option<u32>> = with_room(counts.bodies as usize)?;
    for (slot, record) in records(bodies, BodyRow::LEN).enumerate() {
        let at = bodies.offset + slot * BodyRow::LEN as usize;
        let row = BodyRow::read(record);
        if let Err(name) = check_body(&row, counts.shapes) {
            return Err(Refused::At(at + offset_of(BodyRow::FIELDS, name)));
        }
        let (hot, cold) = body_from_row(&row);
        if !is_canonical(record, |sink| body_row(&hot, &cold).write(sink)) {
            return Err(Refused::At(at));
        }
        note(
            &mut body_free,
            row.in_use == 0 && row.generation != u32::MAX,
        )?;
        note(&mut heads, (row.in_use != 0).then_some(row.first_shape))?;
    }
    check_free_list(&parts[PART_BODY_FREE], &body_free)?;

    // Shapes: each record, and its links.
    let shapes = &parts[PART_SHAPES];
    let mut shape_free: Vec<bool> = with_room(counts.shapes as usize)?;
    let mut links: Vec<Option<(u32, u32)>> = with_room(counts.shapes as usize)?;
    for (slot, record) in records(shapes, ShapeRow::LEN).enumerate() {
        let at = shapes.offset + slot * ShapeRow::LEN as usize;
        let row = ShapeRow::read(record);
        if let Err(name) = check_shape(&row, counts) {
            return Err(Refused::At(at + offset_of(ShapeRow::FIELDS, name)));
        }
        if !is_canonical(record, |sink| shape_row(&shape_from_row(&row)).write(sink)) {
            return Err(Refused::At(at));
        }
        note(
            &mut shape_free,
            row.in_use == 0 && row.generation != u32::MAX,
        )?;
        note(
            &mut links,
            (row.in_use != 0).then_some((row.body, row.next_shape)),
        )?;
    }
    check_free_list(&parts[PART_SHAPE_FREE], &shape_free)?;

    // Each body's list: every shape on it is in use, names that body and is on no list
    // twice. A shape is marked when it is reached, so a list that runs in a circle stops
    // at the first shape it meets again.
    let mut reached = filled(false, links.len())?;
    let first_shape = offset_of(BodyRow::FIELDS, "first_shape");
    let next_shape = offset_of(ShapeRow::FIELDS, "next_shape");
    for (body, head) in heads.iter().enumerate() {
        let Some(head) = head else {
            continue;
        };
        let mut link_at = bodies.offset + body * BodyRow::LEN as usize + first_shape;
        let mut next = *head;
        while next != NO_SHAPE {
            let slot = next as usize;
            match (links.get(slot), reached.get_mut(slot)) {
                (Some(Some((owner, following))), Some(seen))
                    if *owner as usize == body && !*seen =>
                {
                    *seen = true;
                    link_at = shapes.offset + slot * ShapeRow::LEN as usize + next_shape;
                    next = *following;
                }
                _ => return Err(Refused::At(link_at)),
            }
        }
    }
    // Every shape in use is on the list of its body.
    let lost = links
        .iter()
        .zip(&reached)
        .position(|(link, seen)| link.is_some() && !*seen);
    if let Some(slot) = lost {
        return Err(Refused::At(
            shapes.offset + slot * ShapeRow::LEN as usize + offset_of(ShapeRow::FIELDS, "body"),
        ));
    }
    Ok(())
}

fn counts_of(parts: &[Part<'_>; PART_COUNT]) -> Counts {
    Counts {
        assets: parts[PART_ASSETS].count,
        bodies: parts[PART_BODIES].count,
        body_free: parts[PART_BODY_FREE].count,
        shapes: parts[PART_SHAPES].count,
        shape_free: parts[PART_SHAPE_FREE].count,
    }
}

impl World {
    pub(crate) fn counts(&self) -> Counts {
        // Every length is at most a capacity, which is a `u32`.
        Counts {
            assets: self.assets.rows().len() as u32,
            bodies: self.hot.len() as u32,
            body_free: self.body_free.len() as u32,
            shapes: self.shapes.len() as u32,
            shape_free: self.shape_free.len() as u32,
        }
    }

    /// Writes sections 2 to 10 of the image, in the order of `image_schema()`: the state,
    /// all of it and nothing else.
    pub(crate) fn write_state<S: Sink>(&self, sink: &mut S) {
        let counts = self.counts();
        WorldRow {
            tick: self.tick,
            tick_nanos: self.config.tick_nanos,
            substeps: self.config.substeps,
            gravity: self.config.gravity,
        }
        .write(sink);
        write_count(sink, counts.assets);
        for row in self.assets.rows() {
            row.write(sink);
        }
        write_count(sink, counts.bodies);
        for (hot, cold) in self.hot.iter().zip(&self.cold) {
            body_row(hot, cold).write(sink);
        }
        write_count(sink, counts.body_free);
        for slot in &self.body_free {
            SlotRow { slot: *slot }.write(sink);
        }
        write_count(sink, counts.shapes);
        for record in &self.shapes {
            shape_row(record).write(sink);
        }
        write_count(sink, counts.shape_free);
        for slot in &self.shape_free {
            SlotRow { slot: *slot }.write(sink);
        }
        // The parts that later phases fill: joints, joint_free, manifolds, events.
        for _ in PART_SHAPE_FREE + 1..PART_COUNT {
            write_count(sink, 0);
        }
    }

    /// Puts the records of a state into the arrays and clears the poison. Total: it
    /// reads whatever the parts hold. The caller has checked that the counts fit the
    /// capacities, so no array grows beyond the room taken in `World::new`. The caller
    /// gives the broad-phase its trees next: they are not part of the state.
    fn fill(&mut self, parts: &[Part<'_>; PART_COUNT]) {
        let row = WorldRow::read(parts[PART_WORLD].records);
        self.tick = row.tick;
        self.config.tick_nanos = row.tick_nanos;
        self.config.substeps = row.substeps;
        self.config.gravity = row.gravity;
        self.substep = self.config.substep_seconds();

        self.hot.clear();
        self.cold.clear();
        self.retired_slots = 0;
        for record in records(&parts[PART_BODIES], BodyRow::LEN) {
            let (hot, cold) = body_from_row(&BodyRow::read(record));
            if !cold.in_use && cold.generation == u32::MAX {
                self.retired_slots = self.retired_slots.saturating_add(1);
            }
            self.hot.push(hot);
            self.cold.push(cold);
        }
        self.body_free.clear();
        for record in records(&parts[PART_BODY_FREE], SlotRow::LEN) {
            self.body_free.push(SlotRow::read(record).slot);
        }
        self.shapes.clear();
        for record in records(&parts[PART_SHAPES], ShapeRow::LEN) {
            let shape = shape_from_row(&ShapeRow::read(record));
            if !shape.in_use && shape.generation == u32::MAX {
                self.retired_slots = self.retired_slots.saturating_add(1);
            }
            self.shapes.push(shape);
        }
        self.shape_free.clear();
        for record in records(&parts[PART_SHAPE_FREE], SlotRow::LEN) {
            self.shape_free.push(SlotRow::read(record).slot);
        }
        self.poisoned = false;
    }

    /// FNV-1a, 64 bits, over sections 2 to 10 of the portable image
    /// (`docs/spec/DETERMINISM.md` 5). A poisoned world gives `WorldPoisoned`: a NaN never
    /// reaches the hash.
    pub fn state_hash(&self) -> Result<u64, PhysError> {
        self.usable()?;
        let mut hash = Fnv1a::new();
        self.write_state(&mut hash);
        Ok(hash.finish())
    }

    /// Copies the state into the snapshot's own buffers, and the broad-phase trees beside
    /// it so that a restore need not build them (`docs/spec/NETCODE.md` 2). The buffers
    /// grow to the size of the state on the first save and are used again by every later
    /// one. A poisoned world gives `WorldPoisoned` and leaves the snapshot as it was.
    ///
    /// A snapshot that has to grow asks for the memory before anything is written. If the
    /// system refuses: `OutOfMemory`, and the snapshot holds the state it held, which can
    /// still be restored (`docs/phases/phase-05/PLAN.md` section 7).
    pub fn save_rollback(&self, into: &mut RollbackSnapshot) -> Result<(), PhysError> {
        self.usable()?;
        // All the room first, for the state and for the trees. Taking room changes nothing
        // the snapshot holds.
        let needed =
            usize::try_from(self.counts().state_len()).map_err(|_| PhysError::OutOfMemory)?;
        make_room(&mut into.state, needed)?;
        self.room_to_save_trees(&mut into.trees)?;
        // From here on nothing takes memory. The buffer gets the length of the state,
        // within its room, and the state is written into exactly that.
        into.state.resize(needed, 0);
        let mut sink = SliceSink::new(&mut into.state);
        self.write_state(&mut sink);
        if sink.written() != needed {
            // `state_len` is the length `write_state` writes (the unit test
            // `the_hash_is_the_hash_of_sections_2_to_10_of_the_image` holds them together).
            // If they ever differed, the buffer would hold part of a state: the snapshot is
            // marked as holding nothing, and the save says that it failed.
            into.signature = 0;
            return Err(PhysError::Unsupported);
        }
        self.save_trees(&mut into.trees);
        into.signature = layout_signature();
        Ok(())
    }

    /// Puts the state back. Also the way out of a poisoned world.
    ///
    /// The world must be able to take the snapshot, and is unchanged if it cannot:
    /// - a snapshot nothing was saved into is `InvalidArgument`;
    /// - a snapshot of another layout signature is `VersionMismatch` (`NETCODE.md` 2);
    /// - more body or shape slots than this world has room for is `CapacityExceeded`
    ///   with the kind and the count;
    /// - every asset of the snapshot must be registered in this world in the same slot
    ///   with the same ID and hash: an ID that is not registered is `AssetMissing`, an ID
    ///   with another hash or in another slot is `AssetMismatch`.
    ///
    /// A restore gives back exactly the saved state, the asset table included (the user's
    /// decision of 2026-12-13, `docs/DECISIONS.md` D-039): **an asset registered after
    /// the save is removed**, and the host registers it again if it still needs it. So
    /// the state hash after a restore is the hash at the save, and a peer that never
    /// registered the asset has the same hash. No shape of the restored state can name a
    /// removed asset: the shapes are the saved ones.
    ///
    /// A restore does not change the capacities and does not allocate; it frees the
    /// hulls of the assets it removes.
    pub fn restore_rollback(&mut self, from: &RollbackSnapshot) -> Result<(), PhysError> {
        if from.signature == 0 {
            return Err(PhysError::InvalidArgument);
        }
        if from.signature != layout_signature() {
            return Err(PhysError::VersionMismatch);
        }
        // The bytes are this build's own, so the walk finds its parts.
        let Ok((parts, _)) = walk(&from.state) else {
            return Err(PhysError::InvalidArgument);
        };
        let counts = counts_of(&parts);
        let capacities = self.config.capacities;
        for (count, capacity, kind) in [
            (counts.bodies, capacities.bodies, CapacityKind::Bodies),
            (counts.shapes, capacities.shapes, CapacityKind::Shapes),
        ] {
            if count > capacity {
                return Err(PhysError::CapacityExceeded {
                    kind,
                    needed: count,
                });
            }
        }
        if counts.body_free > counts.bodies || counts.shape_free > counts.shapes {
            return Err(PhysError::InvalidArgument);
        }
        // The shapes of the snapshot name asset slots, so the snapshot's assets must be
        // this world's first assets, slot for slot.
        for (slot, record) in records(&parts[PART_ASSETS], AssetRow::LEN).enumerate() {
            let row = AssetRow::read(record);
            match self.assets.rows().get(slot) {
                Some(own) if own.id == row.id && own.content_hash == row.content_hash => {}
                _ if self.assets.find(row.id).is_some() => return Err(PhysError::AssetMismatch),
                _ => return Err(PhysError::AssetMissing),
            }
        }
        // The last thing that could refuse, before anything changes (`broadphase.rs`).
        self.room_to_restore_trees(&from.trees)?;
        // Every check has passed. The assets of the save are this world's first assets;
        // the ones registered after it go, so that section 3 is the saved one again.
        self.assets.truncate(counts.assets);
        self.fill(&parts);
        // Trees of no more shape slots than this world has room for (checked above), so
        // they fit (`phys_collision`, `tree.rs`).
        self.restore_trees(&from.trees);
        Ok(())
    }

    /// Writes the portable image and returns its length. If `out` is too small:
    /// `BufferTooSmall` with the length needed, and nothing is written. A poisoned world
    /// gives `WorldPoisoned`: the loader refuses a non-finite number, so an image of one
    /// could not be read back.
    pub fn write_image(&self, out: &mut [u8]) -> Result<usize, PhysError> {
        self.usable()?;
        let counts = self.counts();
        let needed = counts.image_len();
        let room = usize::try_from(needed)
            .ok()
            .and_then(|length| out.get_mut(..length));
        let Some(room) = room else {
            return Err(PhysError::BufferTooSmall { needed });
        };
        let mut sink = SliceSink::new(room);
        write_header(&mut sink, &counts);
        self.write_state(&mut sink);
        write_end(&mut sink, &counts);
        Ok(sink.written())
    }

    /// Builds a new world from an untrusted image (`NETCODE.md` 6). The new world's
    /// capacities are `limits`.
    ///
    /// The stages, in order; the first that fails ends the call, and no world exists:
    /// 1. The frame (`SNAPSHOT.md` 2): `BadImage` with the offset of what is wrong;
    ///    another image format version or determinism version is `VersionMismatch`.
    /// 2. Counts before memory: each count against the bytes that are there (`BadImage`)
    ///    and against `limits` (`CapacityExceeded` with the kind and the count), before
    ///    anything is allocated. `limits` above the format's own limits are
    ///    `InvalidArgument`, as in `World::new`.
    /// 3. Records and 4. structure: `BadImage` with the offset of the field.
    /// 5. Every asset the image names is taken from `assets`: `AssetMissing` if the ID is
    ///    not registered there, `AssetMismatch` if it is with another hash.
    ///
    /// The loader keeps the bits it reads: writing the new world's image gives the bytes
    /// that were read.
    pub fn read_image(
        bytes: &[u8],
        assets: &AssetTable,
        limits: &Capacities,
    ) -> Result<World, PhysError> {
        let (state, table) = read_frame(bytes)?;
        let header = HEADER_LEN as usize;
        let in_image = |error: PhysError| match error {
            PhysError::BadImage { offset } => PhysError::BadImage {
                offset: offset + HEADER_LEN,
            },
            other => other,
        };
        let (parts, lengths) = walk(state).map_err(in_image)?;
        // The section table must say what the parts take.
        let stated: &[u64; STATE_SECTIONS] = &table;
        if let Some(index) = stated.iter().zip(&lengths).position(|(a, b)| a != b) {
            // The length field of that section's entry; section 2 is the second entry.
            return Err(PhysError::BadImage {
                offset: (40 + 24 * (index + 1) + 16) as u64,
            });
        }
        let counts = counts_of(&parts);
        for (count, limit, kind) in [
            (counts.assets, limits.assets, CapacityKind::Assets),
            (counts.bodies, limits.bodies, CapacityKind::Bodies),
            (counts.shapes, limits.shapes, CapacityKind::Shapes),
        ] {
            if count > limit {
                return Err(PhysError::CapacityExceeded {
                    kind,
                    needed: count,
                });
            }
        }
        // A free list is never longer than its array.
        for (list, slots) in [
            (PART_BODY_FREE, PART_BODIES),
            (PART_SHAPE_FREE, PART_SHAPES),
        ] {
            if parts[list].count > parts[slots].count {
                return Err(PhysError::BadImage {
                    offset: (header + parts[list].offset.saturating_sub(4)) as u64,
                });
            }
        }
        validate(&parts, &counts).map_err(|refused| match refused {
            Refused::At(offset) => PhysError::BadImage {
                offset: (header + offset) as u64,
            },
            Refused::NoMemory => PhysError::OutOfMemory,
        })?;

        // Every stage has passed. The new world, in storage of its own. If the system has
        // no memory for it: `OutOfMemory`, and what was taken is given back with the world
        // that never was.
        let row = WorldRow::read(parts[PART_WORLD].records);
        let mut world = World::new(&WorldConfig {
            tick_nanos: row.tick_nanos,
            substeps: row.substeps,
            gravity: row.gravity,
            capacities: *limits,
        })?;
        world.assets.make_room(counts.assets as usize)?;
        for record in records(&parts[PART_ASSETS], AssetRow::LEN) {
            world.assets.adopt(&AssetRow::read(record), assets.list())?;
        }
        world.fill(&parts);
        // Nothing derived comes from outside: the trees are built from the state.
        world.reset_broadphase();
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{
        BodyDesc, BodyHandle, BodyMass, BodyState, ShapeDesc, ShapeHandle, ShapeKind, WakeMode,
    };
    use crate::snapshot::{END_LEN, image_schema};
    use phys_math::Quat;
    use phys_math::fnv::fnv1a;

    fn v(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(x, y, z)
    }

    const LIMITS: Capacities = Capacities {
        bodies: 8,
        shapes: 8,
        assets: 2,
        pairs: 64,
    };

    fn cube_points(side: f32) -> Vec<Vec3> {
        (0..8u32)
            .map(|k| {
                v(
                    (k & 1) as f32 * side,
                    ((k >> 1) & 1) as f32 * side,
                    ((k >> 2) & 1) as f32 * side,
                )
            })
            .collect()
    }

    fn table() -> AssetTable {
        let mut table = AssetTable::new(2).expect("a table");
        table.register_hull(77, &cube_points(1.0)).expect("a cube");
        table
    }

    /// A small world with one of everything: a dynamic body with two shapes (a sphere
    /// and a hull) that moves and has a force pending, a kinematic body, a static body, a
    /// sleeping body, a disabled body, and a free body slot and a free shape slot.
    fn sample() -> (World, Vec<BodyHandle>) {
        let mut world = World::new(&WorldConfig {
            capacities: LIMITS,
            ..WorldConfig::default()
        })
        .expect("a world");
        world.register_hull(77, &cube_points(1.0)).expect("a cube");
        let ball = ShapeDesc::default();
        let hull = ShapeDesc {
            kind: ShapeKind::Hull { asset: 77 },
            local_position: v(0.5, 0.0, -0.25),
            local_rotation: Quat {
                x: 0.5,
                y: 0.5,
                z: 0.5,
                w: 0.5,
            },
            density: 250.0,
            ..ShapeDesc::default()
        };
        let gone = world.create_body(&BodyDesc::default()).expect("room");
        let extra = world.create_shape(gone, &ball).expect("room");
        let dynamic = world
            .create_body(&BodyDesc {
                position: v(1.0, 20.0, -3.0),
                rotation: Quat {
                    x: 0.5,
                    y: -0.5,
                    z: 0.5,
                    w: 0.5,
                },
                linear_velocity: v(0.25, 0.0, 1.0),
                angular_velocity: v(0.0, 2.0, -1.0),
                linear_damping: 0.125,
                user_tag: 42,
                ..BodyDesc::default()
            })
            .expect("room");
        world.create_shape(dynamic, &ball).expect("room");
        world.create_shape(dynamic, &hull).expect("room");
        let kinematic = world
            .create_body(&BodyDesc {
                body_type: BodyType::Kinematic,
                linear_velocity: v(3.0, 0.0, 0.0),
                ..BodyDesc::default()
            })
            .expect("room");
        world.create_shape(kinematic, &ball).expect("room");
        let fixed = world
            .create_body(&BodyDesc {
                body_type: BodyType::Static,
                position: v(0.0, -1.0, 0.0),
                ..BodyDesc::default()
            })
            .expect("room");
        world.create_shape(fixed, &hull).expect("room");
        let sleeper = world.create_body(&BodyDesc::default()).expect("room");
        world.create_shape(sleeper, &ball).expect("room");
        world.set_asleep(sleeper, true).expect("alive");
        // A mass the host set: on a dynamic body, where it is the body's mass, and on a
        // static one, which only keeps the choice.
        world
            .set_body_mass(sleeper, BodyMass::Total(4.5))
            .expect("a mass");
        world
            .set_body_mass(fixed, BodyMass::Total(0.375))
            .expect("a mass");
        let disabled = world
            .create_body(&BodyDesc {
                enabled: false,
                ..BodyDesc::default()
            })
            .expect("room");
        // A free shape slot and a free body slot.
        world.destroy_shape(extra).expect("alive");
        world.destroy_body(gone).expect("alive");
        for _ in 0..3 {
            world.step().expect("a tick");
        }
        world
            .apply_force(dynamic, v(10.0, 20.0, 30.0), v(1.0, 19.0, -3.0))
            .expect("valid");
        world
            .apply_torque(dynamic, v(-1.0, 2.0, 0.5))
            .expect("valid");
        (world, vec![dynamic, kinematic, fixed, sleeper, disabled])
    }

    fn image(world: &World) -> Vec<u8> {
        let needed = match world.write_image(&mut []) {
            Err(PhysError::BufferTooSmall { needed }) => needed as usize,
            other => panic!("an empty buffer was not too small: {other:?}"),
        };
        let mut bytes = vec![0u8; needed];
        assert_eq!(world.write_image(&mut bytes), Ok(needed));
        bytes
    }

    fn load(bytes: &[u8]) -> Result<World, PhysError> {
        World::read_image(bytes, &table(), &LIMITS)
    }

    /// Where a field of a record of a part stands in the image.
    fn field_at(bytes: &[u8], part: usize, record: usize, name: &str) -> usize {
        let (state, _) = read_frame(bytes).expect("a frame");
        let (parts, _) = walk(state).expect("parts");
        let schema: Vec<_> = image_schema()
            .iter()
            .flat_map(|section| section.parts)
            .collect();
        304 + parts[part].offset
            + record * schema[part].record_len as usize
            + offset_of(schema[part].fields, name)
    }

    fn put(bytes: &mut [u8], at: usize, value: &[u8]) {
        bytes[at..at + value.len()].copy_from_slice(value);
    }

    #[test]
    fn rows_and_records_are_each_other_s_inverse() {
        let (world, _) = sample();
        for (hot, cold) in world.hot.iter().zip(&world.cold) {
            assert_eq!(body_from_row(&body_row(hot, cold)), (*hot, *cold));
        }
        for record in &world.shapes {
            assert_eq!(shape_from_row(&shape_row(record)), *record);
        }
        // A slot that is not in use is its generation and zeros, whatever memory holds.
        let mut hot = world.hot[1];
        let mut cold = world.cold[1];
        cold.in_use = false;
        hot.flags = 0b1111;
        assert_eq!(body_row(&hot, &cold), BodyRow::free(cold.generation));
        let mut shape = world.shapes[1];
        shape.in_use = false;
        assert_eq!(shape_row(&shape), ShapeRow::free(shape.generation));
        // The one free body slot and the one free shape slot of the sample are like that.
        assert!(!world.cold[0].in_use && !world.shapes[0].in_use);
        assert_eq!(world.hot[0], BodyHot::EMPTY);
        assert_eq!(
            world.shapes[0],
            ShapeRecord {
                generation: 2,
                ..ShapeRecord::EMPTY
            }
        );
    }

    #[test]
    fn the_hash_is_the_hash_of_sections_2_to_10_of_the_image() {
        let (world, _) = sample();
        let bytes = image(&world);
        let (state, lengths) = read_frame(&bytes).expect("a frame");
        assert_eq!(world.state_hash(), Ok(fnv1a(state)));
        assert_eq!(lengths, world.counts().section_lengths());
        assert_eq!(state.len() as u64, world.counts().state_len());
        // The rollback snapshot holds the same bytes.
        let mut snapshot = RollbackSnapshot::new();
        world.save_rollback(&mut snapshot).expect("usable");
        assert_eq!(snapshot.state, state);
        assert_eq!(snapshot.signature, layout_signature());
        // The tick stands first: three steps.
        assert_eq!(&state[..8], &3u64.to_le_bytes());
        assert_eq!(
            &state[8..16],
            &[0x2B, 0x50, 0xFE, 0x00, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn a_buffer_that_is_too_small_is_not_written() {
        let (world, _) = sample();
        let whole = image(&world);
        for len in [0, 1, 303, whole.len() - 1] {
            let mut out = vec![0xAAu8; len];
            assert_eq!(
                world.write_image(&mut out),
                Err(PhysError::BufferTooSmall {
                    needed: whole.len() as u64
                })
            );
            assert!(out.iter().all(|byte| *byte == 0xAA));
        }
        // A larger buffer gets the image at its start and is not touched after it.
        let mut out = vec![0xAAu8; whole.len() + 7];
        assert_eq!(world.write_image(&mut out), Ok(whole.len()));
        assert_eq!(&out[..whole.len()], &whole[..]);
        assert!(out[whole.len()..].iter().all(|byte| *byte == 0xAA));
    }

    #[test]
    fn an_image_read_back_is_the_same_world() {
        let (mut world, bodies) = sample();
        let bytes = image(&world);
        let mut loaded = load(&bytes).expect("a valid image");
        assert_eq!(image(&loaded), bytes);
        assert_eq!(loaded.state_hash(), world.state_hash());
        assert_eq!(loaded.tick(), 3);
        assert_eq!(loaded.config().capacities, LIMITS);
        assert_eq!(loaded.substep_seconds(), world.substep_seconds());
        // Handles from before name the same bodies, and the two worlds go on alike.
        for body in &bodies {
            assert_eq!(loaded.body_state(*body), world.body_state(*body));
            assert_eq!(
                loaded.body_mass_properties(*body),
                world.body_mass_properties(*body)
            );
        }
        for _ in 0..5 {
            world.step().expect("a tick");
            loaded.step().expect("a tick");
            assert_eq!(loaded.state_hash(), world.state_hash());
        }
        // The same create calls give the same handles: the free lists came along.
        let a = world.create_body(&BodyDesc::default()).expect("room");
        let b = loaded.create_body(&BodyDesc::default()).expect("room");
        assert_eq!(a, b);
        assert_eq!(
            world.create_shape(a, &ShapeDesc::default()),
            loaded.create_shape(b, &ShapeDesc::default())
        );
        assert_eq!(image(&loaded), image(&world));
    }

    #[test]
    fn a_rollback_puts_every_bit_back() {
        let (mut world, bodies) = sample();
        let mut snapshot = RollbackSnapshot::new();
        assert_eq!(snapshot.size_bytes(), 0);
        world.save_rollback(&mut snapshot).expect("usable");
        let saved = image(&world);
        // Its state is sections 2 to 10: the image without its header and its end. Beside it
        // are the trees (Phase 4), and its size counts both.
        assert_eq!(
            snapshot.state.len(),
            saved.len() - HEADER_LEN as usize - END_LEN as usize
        );
        assert!(snapshot.trees.used_bytes() > 0);
        assert_eq!(
            snapshot.size_bytes(),
            snapshot.state.len() + snapshot.trees.used_bytes()
        );
        let room = snapshot.state.capacity();
        // The run that is to be repeated.
        let mut hashes = Vec::new();
        for _ in 0..4 {
            world.step().expect("a tick");
            hashes.push(world.state_hash().expect("usable"));
        }
        // Change everything a restore has to undo.
        world.destroy_body(bodies[0]).expect("alive");
        world
            .set_body_type(bodies[1], BodyType::Dynamic)
            .expect("usable");
        world.set_enabled(bodies[4], true).expect("alive");
        // The sleeper's set mass goes, and a body that had none gets one.
        world
            .set_body_mass(bodies[3], BodyMass::FromShapes)
            .expect("alive");
        world
            .set_body_mass(bodies[4], BodyMass::Total(2.0))
            .expect("a mass");
        world.create_body(&BodyDesc::default()).expect("room");
        world.register_hull(5, &cube_points(2.0)).expect("room");
        world.restore_rollback(&snapshot).expect("its own snapshot");
        assert_eq!(world.tick(), 3);
        // The asset registered after the save is gone with everything else (D-039; it
        // stayed before, and the hashes of the replay were not the saved run's): every
        // byte of the image is the saved one, and the replay gives the same hashes.
        assert_eq!(world.assets.rows().len(), 1);
        assert_eq!(image(&world), saved);
        for want in &hashes {
            world.step().expect("a tick");
            assert_eq!(world.state_hash(), Ok(*want));
        }
        // A world that changed nothing but its ticks: the same, in the same buffer.
        let (mut world, _) = sample();
        world.save_rollback(&mut snapshot).expect("usable");
        assert_eq!(snapshot.state.capacity(), room);
        let mut hashes = Vec::new();
        for _ in 0..4 {
            world.step().expect("a tick");
            hashes.push(world.state_hash().expect("usable"));
        }
        world.restore_rollback(&snapshot).expect("its own snapshot");
        assert_eq!(image(&world), saved);
        for want in hashes {
            world.step().expect("a tick");
            assert_eq!(world.state_hash(), Ok(want));
        }
    }

    /// One snapshot, saved into by worlds of many sizes in turn, larger and smaller than
    /// the one before. A save takes its room first and then writes the state into exactly
    /// that length (Phase 5), so the snapshot holds the state of the last save and no tail
    /// of an earlier one; its room never gets smaller; and another world restores from it.
    #[test]
    fn one_snapshot_takes_larger_and_smaller_states_in_turn() {
        let mut snapshot = RollbackSnapshot::new();
        let mut most = 0usize;
        for (round, bodies) in [3u32, 0, 8, 1, 8, 2, 0, 5].into_iter().enumerate() {
            let mut world = World::new(&WorldConfig {
                capacities: LIMITS,
                ..WorldConfig::default()
            })
            .expect("a world");
            for k in 0..bodies {
                let body = world
                    .create_body(&BodyDesc {
                        position: v(3.0 * k as f32, round as f32, 0.0),
                        linear_velocity: v(0.0, 1.0 + k as f32, 0.0),
                        ..BodyDesc::default()
                    })
                    .expect("room");
                world
                    .create_shape(body, &ShapeDesc::default())
                    .expect("room");
            }
            world.step().expect("a tick");
            world.save_rollback(&mut snapshot).expect("usable");
            let bytes = image(&world);
            let (state, _) = read_frame(&bytes).expect("a frame");
            assert_eq!(snapshot.state, state, "round {round}");
            assert_eq!(
                snapshot.size_bytes(),
                state.len() + snapshot.trees.used_bytes()
            );
            if snapshot.state.capacity() > most {
                most = snapshot.state.capacity();
            }
            assert_eq!(snapshot.state.capacity(), most, "round {round}");

            // A world that held something else takes the state back, and goes on as the
            // saved world does.
            let (mut other, _) = sample();
            other.restore_rollback(&snapshot).expect("it fits");
            assert_eq!(image(&other), bytes, "round {round}");
            world.step().expect("a tick");
            other.step().expect("a tick");
            assert_eq!(other.state_hash(), world.state_hash(), "round {round}");
        }
    }

    /// A save that cannot be made leaves the snapshot as it was. A poisoned world is one
    /// such save; the other, a system without memory, is AT-05-05's, which has an
    /// allocator that refuses. What the snapshot held is restored afterwards, bit for bit.
    #[test]
    fn a_save_that_is_refused_leaves_the_snapshot_as_it_was() {
        let (mut world, _) = sample();
        let mut snapshot = RollbackSnapshot::new();
        world.save_rollback(&mut snapshot).expect("usable");
        let saved = image(&world);
        let (held, room) = (snapshot.state.clone(), snapshot.state.capacity());
        let trees = format!("{:?}", snapshot.trees);

        // A larger world, poisoned: its save would need more room than the snapshot has.
        let mut large = World::new(&WorldConfig {
            capacities: Capacities {
                bodies: 64,
                shapes: 64,
                ..LIMITS
            },
            ..WorldConfig::default()
        })
        .expect("a world");
        for k in 0..64 {
            let body = large
                .create_body(&BodyDesc {
                    position: v(3.0 * k as f32, 0.0, 0.0),
                    ..BodyDesc::default()
                })
                .expect("room");
            large
                .create_shape(body, &ShapeDesc::default())
                .expect("room");
        }
        large.step().expect("a tick");
        assert!(large.counts().state_len() > room as u64);
        large.poisoned = true;
        assert_eq!(
            large.save_rollback(&mut snapshot),
            Err(PhysError::WorldPoisoned)
        );
        assert_eq!(snapshot.state, held);
        assert_eq!(snapshot.state.capacity(), room);
        assert_eq!(format!("{:?}", snapshot.trees), trees);
        assert_eq!(snapshot.signature, layout_signature());
        for _ in 0..3 {
            world.step().expect("a tick");
        }
        world.restore_rollback(&snapshot).expect("its own snapshot");
        assert_eq!(image(&world), saved);
    }

    #[test]
    fn a_restore_removes_the_assets_registered_after_the_save() {
        // The gate review's finding M2 and the user's decision of 2026-12-13
        // (`docs/DECISIONS.md` D-039): a restore gives back the saved state, the asset
        // table included, so the hash after it is the hash at the save. Over several
        // numbers of ticks before the save, between the save and the restore, and after.
        let late = ShapeDesc {
            kind: ShapeKind::Hull { asset: 5 },
            ..ShapeDesc::default()
        };
        for (before, between, after) in [(0u32, 0u32, 1u32), (3, 4, 10), (7, 1, 5)] {
            let (mut world, bodies) = sample();
            // A peer that does the same and never registers the second asset.
            let (mut peer, _) = sample();
            for _ in 0..before {
                world.step().expect("a tick");
                peer.step().expect("a tick");
            }
            let mut snapshot = RollbackSnapshot::new();
            world.save_rollback(&mut snapshot).expect("usable");
            let saved_hash = world.state_hash().expect("usable");
            let saved_image = image(&world);

            // What a mispredicted input may do: a new asset, a body with a shape of it,
            // and some ticks.
            let late_hash = world.register_hull(5, &cube_points(2.0)).expect("room");
            // The asset rows are state (`NETCODE.md` 3): the hash has changed already.
            assert_ne!(world.state_hash(), Ok(saved_hash));
            let extra = world.create_body(&BodyDesc::default()).expect("room");
            world.create_shape(extra, &late).expect("registered");
            for _ in 0..between {
                world.step().expect("a tick");
            }

            world.restore_rollback(&snapshot).expect("its own snapshot");
            // Every bit of the saved state: the asset registered after the save is gone.
            assert_eq!(world.assets.rows().len(), 1);
            assert_eq!(world.assets.hulls().len(), 1);
            assert_eq!(world.assets.find(5), None);
            assert_eq!(world.state_hash(), Ok(saved_hash));
            assert_eq!(image(&world), saved_image);
            assert_eq!(world.state_hash(), peer.state_hash());
            // A shape cannot name the asset until the host registers it again, and the
            // refused call changes nothing.
            assert_eq!(
                world.create_shape(bodies[0], &late),
                Err(PhysError::AssetMissing)
            );
            assert_eq!(world.state_hash(), Ok(saved_hash));

            // The world goes on as the peer that never had the asset.
            for _ in 0..after {
                world.step().expect("a tick");
                peer.step().expect("a tick");
                assert_eq!(world.state_hash(), peer.state_hash());
            }
            // Registered again, the asset has its slot and its hash again, and is usable.
            assert_eq!(world.register_hull(5, &cube_points(2.0)), Ok(late_hash));
            assert_eq!(world.assets.find(5), Some(1));
            world
                .create_shape(bodies[0], &late)
                .expect("registered again");
            // A second restore of the same snapshot removes it once more.
            world.restore_rollback(&snapshot).expect("its own snapshot");
            assert_eq!(world.state_hash(), Ok(saved_hash));
            assert_eq!(image(&world), saved_image);
        }

        // A world that had no asset at the save has none after the restore.
        let mut world = World::new(&WorldConfig {
            capacities: LIMITS,
            ..WorldConfig::default()
        })
        .expect("a world");
        let body = world.create_body(&BodyDesc::default()).expect("room");
        world
            .create_shape(body, &ShapeDesc::default())
            .expect("room");
        let mut snapshot = RollbackSnapshot::new();
        world.save_rollback(&mut snapshot).expect("usable");
        let saved_hash = world.state_hash().expect("usable");
        world.register_hull(77, &cube_points(1.0)).expect("room");
        world.register_hull(5, &cube_points(2.0)).expect("room");
        world.restore_rollback(&snapshot).expect("its own snapshot");
        assert!(world.assets.rows().is_empty() && world.assets.hulls().is_empty());
        assert_eq!(world.state_hash(), Ok(saved_hash));
    }

    #[test]
    fn a_snapshot_the_world_cannot_take_changes_nothing() {
        let (world, _) = sample();
        let mut snapshot = RollbackSnapshot::new();
        // Nothing was saved yet.
        let (mut target, _) = sample();
        let before = image(&target);
        assert_eq!(
            target.restore_rollback(&snapshot),
            Err(PhysError::InvalidArgument)
        );
        world.save_rollback(&mut snapshot).expect("usable");
        // Another layout.
        let other = RollbackSnapshot {
            signature: snapshot.signature ^ 1,
            state: snapshot.state.clone(),
            trees: phys_collision::BoxTrees::new(),
        };
        assert_eq!(
            target.restore_rollback(&other),
            Err(PhysError::VersionMismatch)
        );
        assert_eq!(image(&target), before);

        // Too small a world: 6 body slots and 6 shape slots were used.
        let fresh = |bodies: u32, shapes: u32| {
            let mut world = World::new(&WorldConfig {
                capacities: Capacities {
                    bodies,
                    shapes,
                    assets: 2,
                    ..LIMITS
                },
                ..WorldConfig::default()
            })
            .expect("a world");
            world.register_hull(77, &cube_points(1.0)).expect("a cube");
            world
        };
        let mut small = fresh(5, 8);
        assert_eq!(
            small.restore_rollback(&snapshot),
            Err(PhysError::CapacityExceeded {
                kind: CapacityKind::Bodies,
                needed: 6
            })
        );
        let mut small = fresh(8, 5);
        assert_eq!(
            small.restore_rollback(&snapshot),
            Err(PhysError::CapacityExceeded {
                kind: CapacityKind::Shapes,
                needed: 6
            })
        );
        assert!(small.hot.is_empty());
        // Another world of the same layout with room and the asset takes it.
        let mut twin = fresh(6, 6);
        twin.restore_rollback(&snapshot).expect("room and assets");
        assert_eq!(twin.state_hash(), world.state_hash());
        assert_eq!(twin.config().capacities.bodies, 6);

        // The asset is not there, is another one, or is in another slot.
        let mut bare = World::new(&WorldConfig {
            capacities: LIMITS,
            ..WorldConfig::default()
        })
        .expect("a world");
        assert_eq!(
            bare.restore_rollback(&snapshot),
            Err(PhysError::AssetMissing)
        );
        bare.register_hull(77, &cube_points(2.0))
            .expect("another cube");
        assert_eq!(
            bare.restore_rollback(&snapshot),
            Err(PhysError::AssetMismatch)
        );
        let mut shifted = World::new(&WorldConfig {
            capacities: LIMITS,
            ..WorldConfig::default()
        })
        .expect("a world");
        shifted.register_hull(5, &cube_points(2.0)).expect("a cube");
        shifted
            .register_hull(77, &cube_points(1.0))
            .expect("a cube");
        assert_eq!(
            shifted.restore_rollback(&snapshot),
            Err(PhysError::AssetMismatch)
        );
        assert!(shifted.hot.is_empty() && bare.hot.is_empty());
    }

    #[test]
    fn the_loader_asks_the_table_for_every_asset_and_the_limits_for_room() {
        let (world, _) = sample();
        let bytes = image(&world);
        let empty = AssetTable::new(2).expect("a table");
        assert_eq!(
            World::read_image(&bytes, &empty, &LIMITS).err(),
            Some(PhysError::AssetMissing)
        );
        let mut other = AssetTable::new(2).expect("a table");
        other.register_hull(77, &cube_points(2.0)).expect("a cube");
        assert_eq!(
            World::read_image(&bytes, &other, &LIMITS).err(),
            Some(PhysError::AssetMismatch)
        );
        // The order in the table does not matter; the image's slots are the new world's.
        let mut shuffled = AssetTable::new(2).expect("a table");
        shuffled
            .register_hull(5, &cube_points(2.0))
            .expect("a cube");
        shuffled
            .register_hull(77, &cube_points(1.0))
            .expect("a cube");
        let loaded = World::read_image(&bytes, &shuffled, &LIMITS).expect("the asset is there");
        assert_eq!(image(&loaded), bytes);

        for (limits, kind, needed) in [
            (
                Capacities {
                    bodies: 5,
                    ..LIMITS
                },
                CapacityKind::Bodies,
                6,
            ),
            (
                Capacities {
                    shapes: 5,
                    ..LIMITS
                },
                CapacityKind::Shapes,
                6,
            ),
            (
                Capacities {
                    assets: 0,
                    ..LIMITS
                },
                CapacityKind::Assets,
                1,
            ),
        ] {
            assert_eq!(
                World::read_image(&bytes, &table(), &limits).err(),
                Some(PhysError::CapacityExceeded { kind, needed })
            );
        }
        // Limits no world can have.
        let huge = Capacities {
            bodies: (1 << 24) + 1,
            ..LIMITS
        };
        assert_eq!(
            World::read_image(&bytes, &table(), &huge).err(),
            Some(PhysError::InvalidArgument)
        );
        // Exactly enough room is enough.
        let tight = Capacities {
            bodies: 6,
            shapes: 6,
            assets: 1,
            ..LIMITS
        };
        assert!(World::read_image(&bytes, &table(), &tight).is_ok());
    }

    #[test]
    fn a_record_that_cannot_be_is_refused_at_its_field() {
        let (world, _) = sample();
        let good = image(&world);
        let nan = f32::NAN.to_le_bytes();
        let two = 2.0f32.to_le_bytes();
        let one = 1.0f32.to_le_bytes();
        // Body slots: 0 free, 1 dynamic, 2 kinematic, 3 static, 4 asleep, 5 disabled.
        // Shape slots: 0 free, 1 sphere and 2 hull of the dynamic body, 3 sphere, 4 hull.
        let cases: Vec<(usize, usize, &str, Vec<u8>)> = vec![
            (PART_WORLD, 0, "tick_nanos", vec![0; 8]),
            (PART_WORLD, 0, "substeps", vec![0; 4]),
            (PART_WORLD, 0, "gravity", nan.to_vec()),
            (PART_ASSETS, 0, "kind", vec![1]),
            (PART_BODIES, 1, "generation", vec![0; 4]),
            (PART_BODIES, 1, "generation", vec![0xFF; 4]),
            (PART_BODIES, 0, "generation", vec![0; 4]),
            (PART_BODIES, 1, "in_use", vec![2]),
            (PART_BODIES, 1, "flags", vec![0b0111]),
            (PART_BODIES, 1, "flags", vec![0b0110, 1]),
            (PART_BODIES, 1, "first_shape", vec![9]),
            (PART_BODIES, 1, "position", nan.to_vec()),
            (PART_BODIES, 1, "orientation", two.to_vec()),
            (
                PART_BODIES,
                1,
                "linear_velocity",
                f32::INFINITY.to_le_bytes().to_vec(),
            ),
            (PART_BODIES, 1, "angular_velocity", nan.to_vec()),
            (PART_BODIES, 1, "force", nan.to_vec()),
            (
                PART_BODIES,
                1,
                "torque",
                f32::NEG_INFINITY.to_le_bytes().to_vec(),
            ),
            (
                PART_BODIES,
                1,
                "inverse_mass",
                (-1.0f32).to_le_bytes().to_vec(),
            ),
            (PART_BODIES, 1, "inverse_mass", nan.to_vec()),
            (PART_BODIES, 1, "inverse_inertia", vec![0; 4]),
            (
                PART_BODIES,
                1,
                "inverse_inertia",
                (-1.0f32).to_le_bytes().to_vec(),
            ),
            (PART_BODIES, 1, "principal_rotation", two.to_vec()),
            (PART_BODIES, 1, "center_of_mass", nan.to_vec()),
            (PART_BODIES, 1, "gravity_scale", nan.to_vec()),
            (
                PART_BODIES,
                1,
                "linear_damping",
                (-0.5f32).to_le_bytes().to_vec(),
            ),
            (PART_BODIES, 1, "angular_damping", nan.to_vec()),
            // The mass the host set: no call takes a negative one, a NaN, an infinity or
            // one whose inverse is beyond `f32` (1e-39), and "from the shapes" is the zero
            // with no bit set. On the body that has one (4, asleep), on a body that has
            // none (1), and on the static body (3), which only keeps it.
            (PART_BODIES, 4, "set_mass", (-1.0f32).to_le_bytes().to_vec()),
            (PART_BODIES, 4, "set_mass", nan.to_vec()),
            (
                PART_BODIES,
                4,
                "set_mass",
                f32::INFINITY.to_le_bytes().to_vec(),
            ),
            (
                PART_BODIES,
                4,
                "set_mass",
                f32::NEG_INFINITY.to_le_bytes().to_vec(),
            ),
            (
                PART_BODIES,
                4,
                "set_mass",
                1.0e-39f32.to_le_bytes().to_vec(),
            ),
            (PART_BODIES, 1, "set_mass", (-0.0f32).to_le_bytes().to_vec()),
            (PART_BODIES, 1, "set_mass", nan.to_vec()),
            (PART_BODIES, 3, "set_mass", (-2.0f32).to_le_bytes().to_vec()),
            // A kinematic and a static body with mass, a static body that moves.
            (PART_BODIES, 2, "inverse_mass", one.to_vec()),
            (PART_BODIES, 2, "inverse_inertia", [one, one, one].concat()),
            (PART_BODIES, 3, "inverse_mass", one.to_vec()),
            (PART_BODIES, 3, "linear_velocity", one.to_vec()),
            (PART_BODIES, 3, "angular_velocity", one.to_vec()),
            (PART_SHAPES, 1, "generation", vec![0; 4]),
            (PART_SHAPES, 1, "generation", vec![0xFF; 4]),
            (PART_SHAPES, 1, "in_use", vec![3]),
            (PART_SHAPES, 1, "kind", vec![4]),
            (PART_SHAPES, 1, "kind", vec![3]),
            (PART_SHAPES, 1, "size", vec![0; 4]),
            (PART_SHAPES, 1, "size", nan.to_vec()),
            (PART_SHAPES, 2, "asset_slot", vec![1]),
            (PART_SHAPES, 1, "local_position", nan.to_vec()),
            (PART_SHAPES, 1, "local_rotation", vec![0; 16]),
            (PART_SHAPES, 1, "density", vec![0; 4]),
            (
                PART_SHAPES,
                1,
                "static_friction",
                (-1.0f32).to_le_bytes().to_vec(),
            ),
            (PART_SHAPES, 1, "kinetic_friction", two.to_vec()),
            (PART_SHAPES, 1, "restitution", two.to_vec()),
            (PART_SHAPES, 1, "body", vec![6]),
            (PART_SHAPES, 1, "next_shape", vec![6]),
        ];
        for (part, record, name, value) in cases {
            let mut bytes = good.clone();
            let at = field_at(&bytes, part, record, name);
            put(&mut bytes, at, &value);
            assert_eq!(
                load(&bytes).err(),
                Some(PhysError::BadImage { offset: at as u64 }),
                "part {part}, record {record}, {name}"
            );
        }
    }

    #[test]
    fn a_force_or_a_torque_on_a_body_that_is_not_dynamic_is_refused() {
        // The gate review's finding m7 (`docs/DECISIONS.md` D-039): a static or a kinematic
        // body takes no force and no torque, and `set_body_type` drops the sums, so an
        // image that holds one there is not a state the engine can be in. It is refused
        // at the field, as a static body's velocity is. A dynamic body may hold one,
        // asleep or disabled too: the sums wait for the end of the tick.
        let (world, _) = sample();
        let good = image(&world);
        // Body slots: 1 dynamic, 2 kinematic, 3 static, 4 asleep, 5 disabled; 4 and 5 are
        // dynamic.
        let records = [(1, false), (2, true), (3, true), (4, false), (5, false)];
        for value in [1.0f32, -0.5, 1.0e-30, 3.0e38] {
            for component in 0..3 {
                for name in ["force", "torque"] {
                    for (record, refused) in records {
                        let mut bytes = good.clone();
                        let at = field_at(&bytes, PART_BODIES, record, name);
                        put(&mut bytes, at + 4 * component, &value.to_le_bytes());
                        let what = format!("{name}[{component}] = {value} on body slot {record}");
                        match load(&bytes) {
                            Ok(loaded) => {
                                assert!(!refused, "{what} was taken");
                                assert_eq!(image(&loaded), bytes, "{what}");
                            }
                            Err(why) => {
                                assert!(refused, "{what} was refused with {why:?}");
                                assert_eq!(
                                    why,
                                    PhysError::BadImage { offset: at as u64 },
                                    "{what}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_stored_box_is_a_box_and_is_not_judged_otherwise() {
        let (world, _) = sample();
        let good = image(&world);
        // Slot 0 is free, slots 1 to 5 are in use.
        for record in 1..6usize {
            let lower = field_at(&good, PART_SHAPES, record, "aabb_min");
            let upper = field_at(&good, PART_SHAPES, record, "aabb_max");
            assert_eq!(upper, lower + 12);
            let start = field_at(&good, PART_SHAPES, record, "generation");
            assert_eq!(lower, start + 80);
            let edited = |at: usize, value: f32| {
                let mut bytes = good.clone();
                put(&mut bytes, at, &value.to_le_bytes());
                bytes
            };
            for axis in 0..3 {
                let (low, high) = (lower + 4 * axis, upper + 4 * axis);
                for (field, at) in [(lower, low), (upper, high)] {
                    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                        assert_eq!(
                            load(&edited(at, value)).err(),
                            Some(PhysError::BadImage {
                                offset: field as u64
                            }),
                            "record {record}, axis {axis}, {value}"
                        );
                    }
                }
                // A minimum above the maximum, by one step of f32 and by far.
                let top = f32::from_le_bytes(good[high..high + 4].try_into().expect("4"));
                for value in [top.next_up(), top + 1.0, f32::MAX] {
                    assert_eq!(
                        load(&edited(low, value)).err(),
                        Some(PhysError::BadImage {
                            offset: lower as u64
                        }),
                        "record {record}, axis {axis}, {value}"
                    );
                }
                // A flat box, a huge one, and one that does not hold the shape are boxes:
                // they are taken, and every byte is written back.
                let low_value = f32::from_le_bytes(good[low..low + 4].try_into().expect("4"));
                for bytes in [
                    edited(low, top),
                    edited(high, low_value),
                    edited(low, -f32::MAX),
                    edited(high, f32::MAX),
                ] {
                    let loaded = load(&bytes).expect("a box");
                    assert_eq!(image(&loaded), bytes);
                    assert_ne!(loaded.state_hash(), world.state_hash());
                }
            }
        }
        // A free slot holds zeros there too.
        for name in ["aabb_min", "aabb_max"] {
            for axis in 0..3 {
                for value in [1.0f32, -0.0] {
                    let mut bytes = good.clone();
                    let at = field_at(&bytes, PART_SHAPES, 0, name) + 4 * axis;
                    put(&mut bytes, at, &value.to_le_bytes());
                    let start = field_at(&bytes, PART_SHAPES, 0, "generation");
                    assert_eq!(
                        load(&bytes).err(),
                        Some(PhysError::BadImage {
                            offset: start as u64
                        }),
                        "{name}[{axis}] = {value}"
                    );
                }
            }
        }
    }

    #[test]
    fn an_image_that_is_not_canonical_is_refused() {
        let (world, _) = sample();
        let good = image(&world);
        // A free slot with something left in it; a sphere with a second size or an asset
        // slot; a hull with a size. Each is refused at the start of its record or at the
        // field that says what the record is.
        let cases = [
            (PART_BODIES, 0, "user_tag", "generation"),
            (PART_BODIES, 0, "angular_damping", "generation"),
            (PART_SHAPES, 0, "next_shape", "generation"),
            (PART_SHAPES, 0, "kind", "generation"),
        ];
        for (part, record, name, reported) in cases {
            let mut bytes = good.clone();
            let at = field_at(&bytes, part, record, name);
            bytes[at] = 1;
            let want = field_at(&bytes, part, record, reported);
            assert_eq!(
                load(&bytes).err(),
                Some(PhysError::BadImage {
                    offset: want as u64
                }),
                "{name}"
            );
        }
        let mut bytes = good.clone();
        let at = field_at(&bytes, PART_SHAPES, 1, "size") + 4;
        put(&mut bytes, at, &1.0f32.to_le_bytes());
        let kind = field_at(&bytes, PART_SHAPES, 1, "kind");
        assert_eq!(
            load(&bytes).err(),
            Some(PhysError::BadImage {
                offset: kind as u64
            })
        );
        // -0.0 in a size the kind does not use is another image of the same sphere.
        put(&mut bytes, at, &(-0.0f32).to_le_bytes());
        assert_eq!(
            load(&bytes).err(),
            Some(PhysError::BadImage {
                offset: kind as u64
            })
        );
        let mut bytes = good.clone();
        let at = field_at(&bytes, PART_SHAPES, 1, "asset_slot");
        put(&mut bytes, at, &0u32.to_le_bytes());
        assert_eq!(
            load(&bytes).err(),
            Some(PhysError::BadImage {
                offset: kind as u64
            })
        );
        let mut bytes = good.clone();
        let at = field_at(&bytes, PART_SHAPES, 2, "size");
        put(&mut bytes, at, &1.0f32.to_le_bytes());
        let kind = field_at(&bytes, PART_SHAPES, 2, "kind");
        assert_eq!(
            load(&bytes).err(),
            Some(PhysError::BadImage {
                offset: kind as u64
            })
        );
    }

    #[test]
    fn a_structure_that_cannot_be_is_refused() {
        let (world, _) = sample();
        let good = image(&world);
        let entry = |bytes: &[u8], part: usize| field_at(bytes, part, 0, "slot");
        // The free lists: a slot that is in use, a slot that does not exist.
        for (part, slot) in [
            (PART_BODY_FREE, 1u8),
            (PART_BODY_FREE, 6),
            (PART_SHAPE_FREE, 1),
            (PART_SHAPE_FREE, 200),
        ] {
            let mut bytes = good.clone();
            let at = entry(&bytes, part);
            bytes[at] = slot;
            assert_eq!(
                load(&bytes).err(),
                Some(PhysError::BadImage { offset: at as u64 }),
                "{part} {slot}"
            );
        }
        // A shape list that runs in a circle: the hull of the dynamic body (slot 2, the
        // head) names the sphere (slot 1), and the sphere is made to name the hull.
        let mut bytes = good.clone();
        let at = field_at(&bytes, PART_SHAPES, 1, "next_shape");
        put(&mut bytes, at, &2u32.to_le_bytes());
        assert_eq!(
            load(&bytes).err(),
            Some(PhysError::BadImage { offset: at as u64 })
        );
        // A list that runs into another body's shape, and a list that names a free slot.
        for target in [3u32, 0] {
            let mut bytes = good.clone();
            put(&mut bytes, at, &target.to_le_bytes());
            assert_eq!(
                load(&bytes).err(),
                Some(PhysError::BadImage { offset: at as u64 }),
                "{target}"
            );
        }
        // A body that drops its list: its shapes are on no list.
        let mut bytes = good.clone();
        let head = field_at(&bytes, PART_BODIES, 1, "first_shape");
        put(&mut bytes, head, &NO_SHAPE.to_le_bytes());
        let lost = field_at(&bytes, PART_SHAPES, 1, "body");
        assert_eq!(
            load(&bytes).err(),
            Some(PhysError::BadImage {
                offset: lost as u64
            })
        );
        // A shape that names another body than the one whose list it is on: refused at
        // the link that leads to it, which is the head shape's.
        let mut bytes = good.clone();
        let owner = field_at(&bytes, PART_SHAPES, 1, "body");
        put(&mut bytes, owner, &2u32.to_le_bytes());
        let link = field_at(&bytes, PART_SHAPES, 2, "next_shape");
        assert_eq!(
            load(&bytes).err(),
            Some(PhysError::BadImage {
                offset: link as u64
            })
        );
        // A shape whose body is a free slot.
        let mut bytes = good.clone();
        put(&mut bytes, owner, &0u32.to_le_bytes());
        assert!(matches!(load(&bytes), Err(PhysError::BadImage { .. })));
        // The same asset ID in two slots.
        let (mut world, _) = sample();
        world.register_hull(5, &cube_points(2.0)).expect("room");
        let mut bytes = image(&world);
        let second = field_at(&bytes, PART_ASSETS, 1, "id");
        put(&mut bytes, second, &77u64.to_le_bytes());
        assert_eq!(
            load(&bytes).err(),
            Some(PhysError::BadImage {
                offset: second as u64
            })
        );
    }

    #[test]
    fn a_free_list_that_is_short_or_long_is_refused() {
        // Counts are part of the frame of a section, so these images are built whole: a
        // world whose free body slot is left off the list, and one that lists it twice.
        let (mut world, _) = sample();
        world.body_free.clear();
        let bytes = image(&world);
        let count = field_at(&bytes, PART_BODY_FREE, 0, "slot") - 4;
        assert_eq!(
            load(&bytes).err(),
            Some(PhysError::BadImage {
                offset: count as u64
            })
        );
        let (mut world, _) = sample();
        world.body_free.push(0);
        let bytes = image(&world);
        let second = field_at(&bytes, PART_BODY_FREE, 1, "slot");
        assert_eq!(
            load(&bytes).err(),
            Some(PhysError::BadImage {
                offset: second as u64
            })
        );
        // A retired slot is on no list, and that is an image that can be.
        let (mut world, _) = sample();
        world.body_free.clear();
        world.cold[0].generation = u32::MAX;
        let bytes = image(&world);
        let loaded = load(&bytes).expect("a retired slot");
        assert_eq!(loaded.retired_slots, 1);
        assert_eq!(image(&loaded), bytes);
        // More entries than slots is refused before the list is read.
        let (mut world, _) = sample();
        world.shape_free.extend([0; 8]);
        let bytes = image(&world);
        let count = field_at(&bytes, PART_SHAPE_FREE, 0, "slot") - 4;
        assert_eq!(
            load(&bytes).err(),
            Some(PhysError::BadImage {
                offset: count as u64
            })
        );
    }

    #[test]
    fn the_section_table_must_say_what_the_parts_take() {
        // The table gives the last byte of the bodies' section to the section after it:
        // every section is still inside the image and follows the one before, so the
        // frame is whole, and the parts no longer fit their sections.
        let (world, _) = sample();
        let good = image(&world);
        let mut bytes = good.clone();
        let bodies_length = 40 + 24 * 3 + 16;
        let stated = u64::from_le_bytes(
            bytes[bodies_length..bodies_length + 8]
                .try_into()
                .expect("8"),
        );
        put(&mut bytes, bodies_length, &(stated - 1).to_le_bytes());
        let next_offset = 40 + 24 * 4 + 8;
        let offset = u64::from_le_bytes(bytes[next_offset..next_offset + 8].try_into().expect("8"));
        put(&mut bytes, next_offset, &(offset - 1).to_le_bytes());
        let next_length = next_offset + 8;
        let length = u64::from_le_bytes(bytes[next_length..next_length + 8].try_into().expect("8"));
        put(&mut bytes, next_length, &(length + 1).to_le_bytes());
        assert_eq!(
            load(&bytes).err(),
            Some(PhysError::BadImage {
                offset: bodies_length as u64
            })
        );
        assert!(load(&good).is_ok());
    }

    #[test]
    fn what_the_loader_takes_it_writes_back_to_the_bit() {
        // Every byte of the sample's image is changed in three ways, one at a time. The
        // loader may refuse, and must never panic; what it takes, it must write back
        // exactly as it read it (SNAPSHOT.md 1: one state, one image; the loader keeps
        // the bits).
        let (world, _) = sample();
        let good = image(&world);
        let hash = world.state_hash().expect("usable");
        let (mut taken, mut refused) = (0u32, 0u32);
        for at in 0..good.len() {
            for flip in [0x01u8, 0x80, 0xFF] {
                let mut bytes = good.clone();
                bytes[at] ^= flip;
                match load(&bytes) {
                    Ok(loaded) => {
                        taken += 1;
                        // Bytes 16 to 19 are the engine version, which the loader does
                        // not judge and the writer sets to its own.
                        let from = if (16..20).contains(&at) { 20 } else { 0 };
                        assert_eq!(
                            image(&loaded)[from..],
                            bytes[from..],
                            "byte {at} ^ {flip:#x}"
                        );
                        // Past the header every byte is state: another byte, another hash.
                        if at >= 304 && at < good.len() - 16 {
                            assert_ne!(loaded.state_hash(), Ok(hash), "byte {at} ^ {flip:#x}");
                        }
                    }
                    Err(_) => refused += 1,
                }
            }
        }
        // Both happen: values are taken, links and frames are refused.
        assert!(
            taken > 500 && refused > 500,
            "{taken} taken, {refused} refused"
        );
        // And cut short anywhere, it is refused.
        for len in 0..good.len() {
            assert!(load(&good[..len]).is_err(), "{len} bytes");
        }
    }

    #[test]
    fn a_loaded_state_that_is_finite_and_overflows_poisons_the_world() {
        // D-036: a velocity of -f32::MAX and a gravity scale of f32::MAX are finite, so
        // the loader takes them; the first step is not.
        let (world, bodies) = sample();
        let mut bytes = image(&world);
        let velocity = field_at(&bytes, PART_BODIES, 1, "linear_velocity");
        put(&mut bytes, velocity + 4, &(-f32::MAX).to_le_bytes());
        let scale = field_at(&bytes, PART_BODIES, 1, "gravity_scale");
        put(&mut bytes, scale, &f32::MAX.to_le_bytes());
        let mut loaded = load(&bytes).expect("finite");
        let mut saved = RollbackSnapshot::new();
        loaded.save_rollback(&mut saved).expect("usable");
        let hash = loaded.state_hash().expect("usable");
        assert_eq!(loaded.step(), Err(PhysError::NonFinite));
        assert_eq!(loaded.state_hash(), Err(PhysError::WorldPoisoned));
        assert!(loaded.body_state(bodies[0]).is_ok());
        loaded.restore_rollback(&saved).expect("the way out");
        assert_eq!(loaded.state_hash(), Ok(hash));
        assert_eq!(loaded.step(), Err(PhysError::NonFinite));
    }

    #[test]
    fn a_restore_brings_back_the_settings_too() {
        // Tick length, substeps and gravity are state (section 2 of the image).
        let (world, _) = sample();
        let mut snapshot = RollbackSnapshot::new();
        world.save_rollback(&mut snapshot).expect("usable");
        let mut other = World::new(&WorldConfig {
            tick_nanos: 8_333_333,
            substeps: 2,
            gravity: v(0.0, -1.0, 0.0),
            capacities: LIMITS,
        })
        .expect("a world");
        other.register_hull(77, &cube_points(1.0)).expect("a cube");
        other.restore_rollback(&snapshot).expect("room and assets");
        assert_eq!(other.config().tick_nanos, 16_666_667);
        assert_eq!(other.config().substeps, 4);
        assert_eq!(other.config().gravity, v(0.0, -9.81, 0.0));
        assert_eq!(other.substep_seconds(), world.substep_seconds());
        assert_eq!(other.state_hash(), world.state_hash());
        // A state set from outside comes back too.
        let body = BodyHandle::new(1, 1);
        let state = BodyState {
            position: v(7.0, 8.0, 9.0),
            rotation: Quat::IDENTITY,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            asleep: false,
        };
        other
            .set_body_state(body, &state, WakeMode::Wake)
            .expect("valid");
        assert_ne!(other.state_hash(), world.state_hash());
        other.restore_rollback(&snapshot).expect("room and assets");
        assert_eq!(other.body_state(body), world.body_state(body));
        assert!(
            other
                .set_shape_material(ShapeHandle::new(1, 1), &Material::default())
                .is_ok()
        );
    }

    #[test]
    fn the_mass_the_host_set_is_state() {
        // `SNAPSHOT.md` 4, format version 3: `set_mass` is the last field of a body's
        // record, at offset 156. With one body and no asset the first record begins after
        // the header (304), the world's record (32) and two counts (4 and 4).
        let off_centre = ShapeDesc {
            local_position: v(0.0, 1.5, 0.0),
            density: 300.0,
            ..ShapeDesc::default()
        };
        for kilograms in [0.01f32, 1.0, 4.5, 523.6, 10_000.0] {
            for with_shape in [false, true] {
                let what = format!("{kilograms} kg, shape {with_shape}");
                let mut world = World::new(&WorldConfig {
                    capacities: LIMITS,
                    ..WorldConfig::default()
                })
                .expect("a world");
                let body = world.create_body(&BodyDesc::default()).expect("room");
                if with_shape {
                    world
                        .create_shape(body, &ShapeDesc::default())
                        .expect("room");
                }
                let unset = (world.state_hash().expect("usable"), image(&world));
                let at = field_at(&unset.1, PART_BODIES, 0, "set_mass");
                assert_eq!(at, 304 + 32 + 4 + 4 + 156);
                assert_eq!(unset.1[at..at + 4], [0u8; 4], "{what}");

                world
                    .set_body_mass(body, BodyMass::Total(kilograms))
                    .expect("a mass");
                let (hash, bytes) = (world.state_hash().expect("usable"), image(&world));
                assert_ne!(hash, unset.0, "{what}");
                assert_eq!(bytes[at..at + 4], kilograms.to_le_bytes(), "{what}");

                // A world loaded from the image, and one restored from a snapshot after
                // the choice was taken back, are the world that was saved.
                let mut loaded = load(&bytes).expect("its own image");
                assert_eq!(loaded.state_hash(), Ok(hash), "{what}");
                assert_eq!(image(&loaded), bytes, "{what}");
                let mut snapshot = RollbackSnapshot::new();
                world.save_rollback(&mut snapshot).expect("usable");
                world
                    .set_body_mass(body, BodyMass::FromShapes)
                    .expect("alive");
                // Taking the choice back gives the world before it, to the byte.
                assert_eq!(image(&world), unset.1, "{what}");
                world.restore_rollback(&snapshot).expect("its own snapshot");
                assert_eq!(image(&world), bytes, "{what}");

                // In both, the next shape is weighed by the set mass.
                for world in [&mut world, &mut loaded] {
                    world.create_shape(body, &off_centre).expect("room");
                    let mass = world.body_mass_properties(body).expect("alive").mass;
                    assert!((mass - kilograms).abs() <= 1.0e-6 * kilograms, "{what}");
                }
                assert_eq!(loaded.state_hash(), world.state_hash(), "{what}");
            }
        }

        // The same kilograms from the shapes and set by the host are two states: they part
        // at the next shape, so the hash has to tell them apart before it.
        let mut world = World::new(&WorldConfig {
            capacities: LIMITS,
            ..WorldConfig::default()
        })
        .expect("a world");
        let body = world.create_body(&BodyDesc::default()).expect("room");
        world
            .create_shape(body, &ShapeDesc::default())
            .expect("room");
        let own = world.state_hash().expect("usable");
        let same = world.body_mass_properties(body).expect("alive").mass;
        world
            .set_body_mass(body, BodyMass::Total(same))
            .expect("a mass");
        assert_ne!(world.state_hash(), Ok(own));

        // A slot that is not in use writes no set mass, whatever memory holds.
        let mut cold = world.cold[0];
        cold.in_use = false;
        assert_eq!(
            body_row(&world.hot[0], &cold),
            BodyRow::free(cold.generation)
        );
    }

    #[test]
    fn the_loader_and_the_call_take_the_same_set_masses() {
        // `docs/DECISIONS.md` D-051, point 1: the loader refuses every set mass that
        // `set_body_mass` would refuse, and takes every one it would take. So every image
        // the engine writes can be loaded again, and no image holds a mass no call gives.
        //
        // The rule, written here on the bits and not with the engine's own function: a
        // positive finite `f32` above 2^-128 kg. The inverse of 2^-128 is 2^128, the first
        // number beyond `f32`; the inverse of the next `f32` above it rounds to a finite
        // one. As bits: above 0x0020_0000 (2^-128, a subnormal) and below 0x7F80_0000
        // (plus infinity). Every negative number, both zeros, the infinities and every NaN
        // are outside.
        let rule = |bits: u32| bits > 0x0020_0000 && bits < 0x7F80_0000;

        // The edge values, then a grid over every exponent and both signs, then 20,000
        // patterns from a fixed sequence (Knuth's 32-bit linear congruential constants).
        let mut patterns = vec![
            0u32,        // +0: "from the shapes" in an image; no mass for the call
            0x8000_0000, // -0
            1,           // the smallest subnormal
            0x001F_FFFF, // just below 2^-128
            0x0020_0000, // 2^-128: the inverse is 2^128
            0x0020_0001, // the smallest mass with a finite inverse
            0x007F_FFFF, // the largest subnormal
            0x0080_0000, // f32::MIN_POSITIVE
            0x3F80_0000, // 1 kg
            0x7F7F_FFFE, // just below f32::MAX
            0x7F7F_FFFF, // f32::MAX
            0x7F80_0000, // +infinity
            0x7F80_0001, // a signalling NaN
            0x7FC0_0000, // the quiet NaN
            0x7FFF_FFFF, // the NaN with every bit
            0xFF80_0000, // -infinity
            0xFFC0_0000, // a negative NaN
            0x8000_0001, // the smallest negative subnormal
            0x8020_0001, // minus the smallest taken mass
            0xBF80_0000, // -1 kg
            0xFF7F_FFFF, // -f32::MAX
            1.0e-39f32.to_bits(),
            (-1.0e-39f32).to_bits(),
        ];
        let edges = patterns.len();
        for exponent in 0..=255u32 {
            for mantissa in [
                0u32,
                1,
                0x001F_FFFF,
                0x0020_0000,
                0x0020_0001,
                0x0040_0000,
                0x007F_FFFF,
            ] {
                for sign in [0u32, 1] {
                    patterns.push((sign << 31) | (exponent << 23) | mantissa);
                }
            }
        }
        let grid = patterns.len();
        let mut next = 0x2545_F491u32;
        for _ in 0..20_000 {
            next = next.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            patterns.push(next);
        }

        // Three bodies. Without a shape (slot 0) and on a static body (slot 2) the mass is
        // the only thing the call can refuse. With a shape (slot 1) a mass can also be
        // refused because the body's inverse moments would not be finite: the call may be
        // stricter there, never looser.
        let mut world = World::new(&WorldConfig {
            capacities: LIMITS,
            ..WorldConfig::default()
        })
        .expect("a world");
        let bare = world.create_body(&BodyDesc::default()).expect("room");
        let shaped = world.create_body(&BodyDesc::default()).expect("room");
        let fixed = world
            .create_body(&BodyDesc {
                body_type: BodyType::Static,
                ..BodyDesc::default()
            })
            .expect("room");
        for body in [shaped, fixed] {
            world
                .create_shape(body, &ShapeDesc::default())
                .expect("room");
        }
        let bodies = [bare, shaped, fixed];
        let assets = AssetTable::new(LIMITS.assets).expect("a table");
        let load = |bytes: &[u8]| World::read_image(bytes, &assets, &LIMITS);
        let base = image(&world);
        let fields = [0usize, 1, 2].map(|slot| field_at(&base, PART_BODIES, slot, "set_mass"));

        let (mut taken, mut refused) = (0u32, 0u32);
        for (index, bits) in patterns.iter().copied().enumerate() {
            let kilograms = f32::from_bits(bits);
            let want = rule(bits);
            // The engine's own rule is the one written above.
            assert_eq!(is_settable_mass(kilograms), want, "{bits:#010x}");
            // The edges and the grid go to all three bodies, the rest to one in turn.
            let slots = if index < grid {
                0..3
            } else {
                index % 3..index % 3 + 1
            };
            for slot in slots {
                let what = format!("{bits:#010x} ({kilograms:e} kg), body {slot}");

                // The call.
                let before = world.state_hash().expect("usable");
                let answer = world.set_body_mass(bodies[slot], BodyMass::Total(kilograms));
                match answer {
                    Ok(()) => assert!(want, "{what}: the call took it"),
                    Err(PhysError::InvalidArgument) => {
                        // Only the body with a shape may refuse a mass of the rule.
                        assert!(!want || slot == 1, "{what}: the call refused it");
                        assert_eq!(world.state_hash(), Ok(before), "{what}");
                    }
                    Err(other) => panic!("{what}: {other:?}"),
                }
                // Whatever the call said, the engine's image loads and is the same bytes.
                let written = image(&world);
                let again = load(&written).unwrap_or_else(|why| panic!("{what}: {why:?}"));
                assert_eq!(image(&again), written, "{what}");
                if answer.is_ok() {
                    assert_eq!(written[fields[slot]..fields[slot] + 4], bits.to_le_bytes());
                }

                // The loader, given the same number in the same body's field.
                let mut changed = base.clone();
                put(&mut changed, fields[slot], &bits.to_le_bytes());
                match load(&changed) {
                    Ok(loaded) => {
                        // The zero with no bit set is the image's "from the shapes".
                        assert!(want || bits == 0, "{what}: the loader took it");
                        assert_eq!(image(&loaded), changed, "{what}");
                        taken += 1;
                    }
                    Err(PhysError::BadImage { offset }) => {
                        assert!(!want && bits != 0, "{what}: the loader refused it");
                        assert_eq!(offset as usize, fields[slot], "{what}");
                        refused += 1;
                    }
                    Err(other) => panic!("{what}: {other:?}"),
                }
            }
        }
        // Both answers were given many times, and the edges were all there.
        assert!(
            edges == 23 && taken > 5_000 && refused > 5_000,
            "{taken}, {refused}"
        );
    }
}
