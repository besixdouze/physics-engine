//! `World`: every array, every command and the fixed step
//! (`docs/spec/ARCHITECTURE.md` sections 2, 5 and 6).
//!
//! Reading and writing the state (the portable image, the state hash, the rollback
//! snapshot) is in `state.rs`.

use crate::body::{
    BodyDesc, BodyHandle, BodyMass, BodyState, BodyType, Material, MeshDesc, ShapeDesc,
    ShapeHandle, ShapeKind, WakeMode, is_unit_within_tolerance,
};
use crate::broadphase::BroadPhase;
use crate::config::WorldConfig;
use crate::error::{CapacityKind, PhysError};
use crate::room::with_room;
use crate::snapshot::{AssetHash, AssetId, AssetList};
use phys_collision::{Geometry, HullAsset, MeshReport, ShapeRecord};
use phys_dynamics::{
    BodyCold, BodyHot, NO_SHAPE, add_force, add_torque, apply_impulse, center_from_origin,
    integrate, move_center_of_mass, origin, state_differs,
};
use phys_math::mass::{MassProperties, Solid, compound};
use phys_math::{Aabb, Quat, Vec3};

/// Counters of one tick (`ARCHITECTURE.md` section 6). Later phases add counters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepReport {
    /// The bodies the tick simulated: enabled, awake and not static.
    pub awake_bodies: u32,
    /// Body and shape slots whose generation reached `u32::MAX`: they are never used
    /// again (`ARCHITECTURE.md` section 3).
    pub retired_slots: u32,
    /// The candidate pairs stage 1 of this tick found (`MATH.md` 5.3). `World::debug_pairs`
    /// lists them.
    pub pairs: u32,
    /// Bodies in use, enabled or not, whose stored position has a coordinate beyond the
    /// working range of 4,000 m at the end of the tick (`docs/spec/ARCHITECTURE.md` 4.2;
    /// `docs/DECISIONS.md` D-042, point 2). The engine does nothing to such a body: the
    /// host decides.
    pub out_of_range_bodies: u32,
}

/// One body, as [`World::body_at`] gives it: what a host needs to draw it and to name it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyInfo {
    pub body: BodyHandle,
    pub state: BodyState,
    pub body_type: BodyType,
    pub enabled: bool,
}

/// One simulated world. It owns every array; several worlds share nothing.
#[derive(Debug)]
pub struct World {
    pub(crate) config: WorldConfig,
    /// The substep `h`, derived from the configuration.
    pub(crate) substep: f32,
    pub(crate) tick: u64,
    /// Set by a step that found a non-finite value; cleared by a restore.
    pub(crate) poisoned: bool,
    /// One entry per body slot ever used, with `cold`. Room for the capacity is taken in
    /// `World::new` and in `World::reserve`, so no other call grows these arrays.
    pub(crate) hot: Vec<BodyHot>,
    pub(crate) cold: Vec<BodyCold>,
    /// The free body slots: the last one is used first. State (`DETERMINISM.md` row 16).
    pub(crate) body_free: Vec<u32>,
    pub(crate) shapes: Vec<ShapeRecord>,
    pub(crate) shape_free: Vec<u32>,
    pub(crate) assets: AssetList,
    /// A counter, derived from the generations; not state.
    pub(crate) retired_slots: u32,
    /// The trees and the scratch of the broad-phase; not state (`broadphase.rs`).
    pub(crate) broad: BroadPhase,
}

/// What a dynamic body gets from its shapes (`docs/spec/MATH.md` 2.4 and 4).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Derived {
    inverse_mass: f32,
    inverse_inertia: Vec3,
    principal_rotation: Quat,
    center_of_mass: Vec3,
}

impl Derived {
    /// A body that is not dynamic, or has no shape: no mass, and the centre at the
    /// body's origin (`MATH.md` 2.4: "inverse mass 0 and `D = 0`").
    const NONE: Derived = Derived {
        inverse_mass: 0.0,
        inverse_inertia: Vec3::ZERO,
        principal_rotation: Quat::IDENTITY,
        center_of_mass: Vec3::ZERO,
    };
}

/// The shapes of one body in list order, with their slots.
#[derive(Clone)]
struct ShapeList<'a> {
    shapes: &'a [ShapeRecord],
    next: u32,
    /// A list is never longer than the array, so the walk ends whatever the links say.
    left: usize,
}

impl<'a> Iterator for ShapeList<'a> {
    type Item = (u32, &'a ShapeRecord);

    fn next(&mut self) -> Option<Self::Item> {
        if self.left == 0 {
            return None;
        }
        let slot = self.next;
        // `NO_SHAPE` is beyond every array, so the end of the list ends the walk here.
        let record = self.shapes.get(slot as usize)?;
        self.left -= 1;
        self.next = record.next_shape;
        Some((slot, record))
    }
}

/// The shapes as one solid in the body's frame: the parts in the order given, added by
/// the parallel-axis rule (`MATH.md` 4.4). `Ok(None)` for no shape at all.
fn total_solid<'a, I>(parts: I, hulls: &[HullAsset]) -> Result<Option<Solid>, PhysError>
where
    I: Iterator<Item = &'a ShapeRecord> + Clone,
{
    if parts.clone().next().is_none() {
        return Ok(None);
    }
    // Every part must have a solid before any is added: `compound` takes solids.
    for record in parts.clone() {
        record
            .solid(hulls)
            .map_err(|_| PhysError::InvalidArgument)?;
    }
    compound(parts.filter_map(|record| record.solid(hulls).ok()))
        .map(Some)
        .ok_or(PhysError::InvalidArgument)
}

/// "From the shapes" in `BodyCold::set_mass` and in the image field of that name.
const MASS_FROM_SHAPES: f32 = 0.0;

/// Each principal moment of a body that has a set mass and no shape, in kg m^2: what Unity
/// 6000.3.9f1 gives a `Rigidbody` with no collider, whatever its mass (measured in the plan
/// run; `docs/phases/phase-05/PLAN.md` section 6, rule 2; `docs/DECISIONS.md` D-048).
const SHAPELESS_MOMENT: f32 = 1.0;

/// The inverse as the body stores it: divided in `f64`, rounded to `f32` once.
fn inverse(x: f32) -> f32 {
    (1.0 / f64::from(x)) as f32
}

/// Whether the host may set this many kilograms: positive, finite, and with an inverse that
/// is a finite `f32` (PLAN section 6, rule 4). So 1e-39 kg is refused: its inverse is beyond
/// `f32`. Nothing is clamped to a smallest mass, as Unity does it (`CLAUDE.md`, never 2).
pub(crate) fn is_settable_mass(kilograms: f32) -> bool {
    kilograms.is_finite() && kilograms > 0.0 && inverse(kilograms).is_finite()
}

/// The mass properties of a dynamic body with these shapes, as the body stores them: the
/// inverse of the mass and of each principal moment, each divided in `f64` and rounded to
/// `f32` once. `InvalidArgument` if the shapes have no usable mass or inertia (`MATH.md`
/// 4.6), or if an inverse is not a positive finite `f32`.
///
/// `set_mass` is the body's `BodyCold::set_mass`. If it is not [`MASS_FROM_SHAPES`] the
/// body has that mass (PLAN section 6, rule 1): the shapes are one solid as before, every
/// density is then multiplied by the one factor that gives the solid this mass. The centre
/// of mass does not depend on that factor, so it is the same bits as from the shapes; the
/// inertia tensor is the shapes' times the factor. With no shape the centre is the origin
/// and each moment is [`SHAPELESS_MOMENT`] (rule 2).
fn derive<'a, I>(parts: I, hulls: &[HullAsset], set_mass: f32) -> Result<Derived, PhysError>
where
    I: Iterator<Item = &'a ShapeRecord> + Clone,
{
    let from_shapes = set_mass == MASS_FROM_SHAPES;
    // Every caller, and the loader of an image, takes a set mass only if
    // `is_settable_mass`. The check is here again so that this function is right alone.
    if !from_shapes && !is_settable_mass(set_mass) {
        return Err(PhysError::InvalidArgument);
    }
    let solid = match total_solid(parts, hulls)? {
        Some(solid) if from_shapes => solid,
        Some(solid) => {
            if !(solid.mass.is_finite() && solid.mass > 0.0) {
                return Err(PhysError::InvalidArgument);
            }
            Solid {
                // Exactly the kilograms asked for, and not `mass * (set / mass)`.
                mass: f64::from(set_mass),
                ..solid.scaled(f64::from(set_mass) / solid.mass)
            }
        }
        None if from_shapes => return Ok(Derived::NONE),
        None => {
            let moment = inverse(SHAPELESS_MOMENT);
            return Ok(Derived {
                inverse_mass: inverse(set_mass),
                inverse_inertia: Vec3::new(moment, moment, moment),
                ..Derived::NONE
            });
        }
    };
    let properties = solid.principal().map_err(|_| PhysError::InvalidArgument)?;
    let moments = properties.principal_moments;
    let derived = Derived {
        inverse_mass: inverse(properties.mass),
        inverse_inertia: Vec3::new(inverse(moments.x), inverse(moments.y), inverse(moments.z)),
        principal_rotation: properties.principal_rotation,
        center_of_mass: properties.center,
    };
    let usable = |x: f32| x.is_finite() && x > 0.0;
    let d = derived.inverse_inertia;
    if usable(derived.inverse_mass)
        && usable(d.x)
        && usable(d.y)
        && usable(d.z)
        && derived.center_of_mass.is_finite()
    {
        Ok(derived)
    } else {
        Err(PhysError::InvalidArgument)
    }
}

/// Gives a body new mass properties. Its origin stays where it is and it keeps moving as
/// it did: the stored position becomes the new centre of mass and the linear velocity
/// becomes that point's velocity, `v + w x (x_new - x_old)` (`ARCHITECTURE.md` section 6).
/// `InvalidArgument` if the result is not finite; the caller works on copies, so nothing
/// has changed then.
fn settle(hot: &mut BodyHot, cold: &mut BodyCold, derived: &Derived) -> Result<(), PhysError> {
    // A centre that does not move leaves position and velocity as they are, to the bit.
    if cold.center_of_mass != derived.center_of_mass {
        move_center_of_mass(hot, cold, derived.center_of_mass);
    }
    cold.center_of_mass = derived.center_of_mass;
    hot.inverse_mass = derived.inverse_mass;
    hot.inverse_inertia = derived.inverse_inertia;
    cold.principal_rotation = derived.principal_rotation;
    if hot.position.is_finite() && hot.linear_velocity.is_finite() {
        Ok(())
    } else {
        Err(PhysError::InvalidArgument)
    }
}

/// The world bound in metres (`docs/spec/ARCHITECTURE.md` 4.2; `docs/DECISIONS.md` D-042,
/// point 2). The gap between two `f32` values is 0.24 mm there.
const WORKING_RANGE: f32 = 4000.0;

/// Whether a stored position is inside the world bound: a cube, because the gap between
/// two `f32` values depends on each coordinate alone. The faces are inside. A coordinate
/// that is not a number or infinite is outside.
fn is_in_range(position: Vec3) -> bool {
    position.x.abs() <= WORKING_RANGE
        && position.y.abs() <= WORKING_RANGE
        && position.z.abs() <= WORKING_RANGE
}

/// A damping value: finite and not negative (`MATH.md` 3.5; `docs/DECISIONS.md` D-033).
pub(crate) fn is_damping(x: f32) -> bool {
    x.is_finite() && x >= 0.0
}

fn is_zero(v: Vec3) -> bool {
    v.x == 0.0 && v.y == 0.0 && v.z == 0.0
}

/// True for a body that no force, torque or impulse can move: its inverse mass and its
/// three inverse moments are all zero (`Derived::NONE`). Every dynamic body with neither a
/// shape nor a set mass is one, and a dynamic body with a shape or a set mass never is when
/// the engine made it (`derive` takes only positive inverses). The rule looks at the stored
/// numbers and not at the shape list, so it stays right for an image whose mass was not
/// judged against its shapes (`NETCODE.md` 6) and for a mass that is set without a shape
/// (`docs/DECISIONS.md` D-039 and D-048).
fn has_no_mass(hot: &BodyHot) -> bool {
    hot.inverse_mass == 0.0 && is_zero(hot.inverse_inertia)
}

impl World {
    /// Makes an empty world at tick 0. May allocate. A zero tick or substep count, a
    /// gravity that is not finite, or a capacity above the format's limit (2^24 bodies,
    /// 2^24 shapes) is `InvalidArgument` (`ARCHITECTURE.md` section 8). A capacity of
    /// zero is valid: the first create call of that kind then returns `CapacityExceeded`
    /// and changes nothing (`docs/DECISIONS.md` D-034).
    ///
    /// All the room for the capacities is taken here, one array at a time. If the system
    /// refuses one of them: `OutOfMemory`, the arrays that were taken are given back, and
    /// no world exists (`docs/phases/phase-05/PLAN.md` section 7).
    pub fn new(config: &WorldConfig) -> Result<World, PhysError> {
        if !config.is_valid() {
            return Err(PhysError::InvalidArgument);
        }
        let bodies = config.capacities.bodies as usize;
        let shapes = config.capacities.shapes as usize;
        // A `?` that leaves here drops the arrays before it.
        Ok(World {
            config: *config,
            substep: config.substep_seconds(),
            tick: 0,
            poisoned: false,
            hot: with_room(bodies)?,
            cold: with_room(bodies)?,
            body_free: with_room(bodies)?,
            shapes: with_room(shapes)?,
            shape_free: with_room(shapes)?,
            assets: AssetList::new(config.capacities.assets),
            retired_slots: 0,
            broad: BroadPhase::new(&config.capacities)?,
        })
    }

    /// Stage 0 of the step, and the first check of every call that changes or hashes the
    /// world (`ARCHITECTURE.md` section 7).
    pub(crate) fn usable(&self) -> Result<(), PhysError> {
        if self.poisoned {
            Err(PhysError::WorldPoisoned)
        } else {
            Ok(())
        }
    }

    /// The slot a body handle names, if the handle is alive: the slot is in use and has
    /// the handle's generation.
    fn body_index(&self, body: BodyHandle) -> Result<usize, PhysError> {
        let index = body.index() as usize;
        match self.cold.get(index) {
            Some(cold) if cold.in_use && cold.generation == body.generation() => Ok(index),
            _ => Err(PhysError::InvalidHandle),
        }
    }

    fn shape_index(&self, shape: ShapeHandle) -> Result<usize, PhysError> {
        let index = shape.index() as usize;
        match self.shapes.get(index) {
            Some(record) if record.in_use && record.generation == shape.generation() => Ok(index),
            _ => Err(PhysError::InvalidHandle),
        }
    }

    /// The shapes of a body, from the head of its list.
    fn shapes_of(&self, first_shape: u32) -> ShapeList<'_> {
        ShapeList {
            shapes: &self.shapes,
            next: first_shape,
            left: self.shapes.len(),
        }
    }

    /// A body slot for a new body: the free slot that was freed last, else the next slot
    /// never used, else `CapacityExceeded` (`ARCHITECTURE.md` sections 3 and 8).
    fn take_body_slot(&mut self) -> Result<usize, PhysError> {
        if let Some(slot) = self.body_free.pop() {
            return Ok(slot as usize);
        }
        let capacity = self.config.capacities.bodies;
        if self.hot.len() >= capacity as usize {
            return Err(PhysError::CapacityExceeded {
                kind: CapacityKind::Bodies,
                needed: capacity.saturating_add(1),
            });
        }
        // Within the room taken in `World::new`: no allocation.
        self.hot.push(BodyHot::EMPTY);
        self.cold.push(BodyCold {
            generation: 1,
            ..BodyCold::EMPTY
        });
        Ok(self.hot.len() - 1)
    }

    fn take_shape_slot(&mut self) -> Result<usize, PhysError> {
        if let Some(slot) = self.shape_free.pop() {
            return Ok(slot as usize);
        }
        let capacity = self.config.capacities.shapes;
        if self.shapes.len() >= capacity as usize {
            return Err(PhysError::CapacityExceeded {
                kind: CapacityKind::Shapes,
                needed: capacity.saturating_add(1),
            });
        }
        self.shapes.push(ShapeRecord {
            generation: 1,
            ..ShapeRecord::EMPTY
        });
        Ok(self.shapes.len() - 1)
    }

    /// Empties a body slot. The generation goes up by one, so every handle to the old
    /// body is dead. A slot whose generation reaches `u32::MAX` is retired: it is not put
    /// on the free list and is never used again.
    fn release_body_slot(&mut self, index: usize) {
        let generation = self.cold[index].generation.saturating_add(1);
        self.hot[index] = BodyHot::EMPTY;
        self.cold[index] = BodyCold {
            generation,
            ..BodyCold::EMPTY
        };
        if generation == u32::MAX {
            self.retired_slots = self.retired_slots.saturating_add(1);
        } else {
            self.body_free.push(index as u32);
        }
    }

    fn release_shape_slot(&mut self, index: usize) {
        self.leave_shape(index);
        let generation = self.shapes[index].generation.saturating_add(1);
        self.shapes[index] = ShapeRecord {
            generation,
            ..ShapeRecord::EMPTY
        };
        if generation == u32::MAX {
            self.retired_slots = self.retired_slots.saturating_add(1);
        } else {
            self.shape_free.push(index as u32);
        }
    }

    /// Advances exactly one fixed tick. It takes no time argument and does not allocate
    /// (`ARCHITECTURE.md` section 5; gate item E6).
    ///
    /// The stages that exist:
    /// - 0: the world is not poisoned. The tick counter cannot pass `u64::MAX`: the step
    ///   that would do it returns `Unsupported` and changes nothing.
    /// - 1: the candidate pairs are found. **If there are more than the pair capacity, the
    ///   step is refused:** `CapacityExceeded` with the exact number needed. Nothing that
    ///   is state has changed, and after `reserve` the same step can be made. Until
    ///   contacts exist (Phases 6 to 8) the pairs have no effect on the motion.
    /// - 5: every enabled, awake body that is not static is integrated, `substeps` times,
    ///   bodies in slot order.
    /// - 8, first part: every simulated body is checked for non-finite values, and the
    ///   force and torque sums of every body are cleared. A non-finite value returns
    ///   `NonFinite` and poisons the world. The check stands before stage 6, so that no box
    ///   is ever made from a number that is not finite.
    /// - 6 and the rest of 8: the enlarged boxes are refitted.
    pub fn step(&mut self) -> Result<StepReport, PhysError> {
        self.usable()?;
        if self.tick == u64::MAX {
            return Err(PhysError::Unsupported);
        }
        self.find_pairs()?;
        self.note_starts();
        let (gravity, h) = (self.config.gravity, self.substep);
        for _ in 0..self.config.substeps {
            // A slot that is not in use reads as a disabled static body, which
            // `integrate` leaves alone.
            for (hot, cold) in self.hot.iter_mut().zip(&self.cold) {
                integrate(hot, cold, gravity, h);
            }
        }
        let mut awake_bodies = 0u32;
        let mut finite = true;
        for (hot, cold) in self.hot.iter().zip(self.cold.iter_mut()) {
            if !cold.in_use {
                continue;
            }
            if hot.is_simulated() {
                awake_bodies += 1;
                finite &= hot.state_is_finite();
            }
            // Of every body, simulated or not: a force lasts one tick.
            cold.force = Vec3::ZERO;
            cold.torque = Vec3::ZERO;
        }
        if !finite {
            self.poisoned = true;
            return Err(PhysError::NonFinite);
        }
        self.refit();
        let pairs = self.commit_pairs();
        self.tick += 1;
        Ok(StepReport {
            awake_bodies,
            retired_slots: self.retired_slots,
            pairs,
            out_of_range_bodies: self.out_of_range_bodies(),
        })
    }

    /// How many bodies in use, enabled or not, have a stored position with a coordinate
    /// beyond the working range of 4,000 m, now: after a load or a restore the count of
    /// that state, with no step needed. [`StepReport::out_of_range_bodies`] is this number
    /// at the end of a tick. It goes through the bodies at every call
    /// (`docs/spec/ARCHITECTURE.md` 4.2; `docs/DECISIONS.md` D-042, point 2).
    ///
    /// The stored position is the centre of mass, so this is not always the place
    /// `body_state` gives. `create_shape`, `destroy_shape` and `set_body_type` can move a
    /// centre of mass out of the range; they are not refused for it, and the body counts.
    pub fn out_of_range_bodies(&self) -> u32 {
        let outside = self
            .hot
            .iter()
            .zip(&self.cold)
            .filter(|(hot, cold)| cold.in_use && !is_in_range(hot.position))
            .count();
        // No more than the bodies, whose number is a `u32`.
        outside as u32
    }

    /// The number of ticks stepped since the world was made.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// The settings and capacities.
    pub fn config(&self) -> &WorldConfig {
        &self.config
    }

    /// The substep `h` the integrator uses: `(tick_nanos as f64 / (1e9 * substeps as f64))`
    /// rounded to `f32` (`docs/DECISIONS.md` D-033). The same bits on every platform.
    pub fn substep_seconds(&self) -> f32 {
        self.substep
    }

    /// Builds the convex hull of the points and registers it under `id`. `InvalidArgument`
    /// and nothing changes if a coordinate is not finite, if there are fewer than 4 points,
    /// if the hull has no volume (all points in one plane, on one line or at one place;
    /// `docs/spec/MATH.md` 4.3), or if it has more than 64 corners (`ARCHITECTURE.md`
    /// section 8). A hull of exactly 64 corners is taken (`docs/DECISIONS.md` D-034).
    ///
    /// The 64 is counted on the corners of the hull, not on the points given: a set of
    /// any number of points is taken if its hull has 64 corners or fewer, and the asset is
    /// the hull of all of them (the user's decision of 2026-12-10, D-035).
    ///
    /// An ID that is registered already: the same points return the same hash and change
    /// nothing; other points are `AssetMismatch`. A full asset table is
    /// `CapacityExceeded`.
    ///
    /// No call unregisters one asset. A rollback restore takes the table back to the
    /// assets of the save, so an asset registered after that save is gone after the
    /// restore and is registered again by the host if it is still needed
    /// (`restore_rollback`; `docs/DECISIONS.md` D-039).
    pub fn register_hull(&mut self, id: AssetId, points: &[Vec3]) -> Result<AssetHash, PhysError> {
        self.usable()?;
        self.assets.register_hull(id, points)
    }

    /// Registers a triangle mesh (`docs/spec/MATH.md` 7; `docs/phases/phase-07/PLAN.md` 4.1 and
    /// 4.2): three numbers of vertices for each triangle, counter-clockwise as seen from its front.
    /// The lists are copied.
    ///
    /// `InvalidArgument`: a NaN or an infinity, a number that is no vertex, no triangle, more than
    /// 2^24 of them, or none with an area. Everything else that is wrong with a mesh is taken, and
    /// [`World::mesh_report`] tells it.
    ///
    /// IDs, the full table and a rollback are as for `register_hull`. Hulls and meshes share the
    /// IDs: an ID that names a hull is `AssetMismatch`.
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

    /// What the builder found in a mesh: holes, turned triangles, closed pieces that are inside out
    /// (each piece of a level for itself), and so on, each with a count and the first triangle
    /// ([`MeshReport`]). `AssetMissing` if the ID names no mesh. Nothing in it is an error, and
    /// nothing was repaired: ask for it after every `register_mesh` of a mesh that is not yours.
    ///
    /// An open sheet that is turned over as a whole is not told: nothing in the data is wrong with
    /// it, and everything falls through.
    ///
    /// **Not built yet** (Phase 7 plan run).
    pub fn mesh_report(&self, id: AssetId) -> Result<MeshReport, PhysError> {
        let _ = id;
        unimplemented!()
    }

    /// Gives a static or a kinematic body a mesh as a shape. The handle is one of a shape as any
    /// other. `Unsupported` for a dynamic body: a surface has no volume and so no mass, and
    /// `docs/BRIEF.md` leaves moving meshes out. `AssetMissing` if the ID names no mesh. The other
    /// answers are those of `create_shape`.
    ///
    /// Of two faults the first in this order is told: a world that is not usable, a handle that is
    /// none, a number that is not finite or a rotation without length (`InvalidArgument`), an ID
    /// that names no mesh, a dynamic body, no room for one more shape (`CapacityExceeded`).
    ///
    /// **Not built yet** (Phase 7 plan run).
    pub fn create_mesh(
        &mut self,
        body: BodyHandle,
        desc: &MeshDesc,
    ) -> Result<ShapeHandle, PhysError> {
        let _ = (body, desc);
        unimplemented!()
    }

    /// Makes a body with no shapes. With `BodyMass::FromShapes`, the default, a dynamic
    /// body has no mass until it has a shape: until then gravity moves it, and a force, a
    /// torque or an impulse on it is refused with `Unsupported` (`apply_force`;
    /// `docs/DECISIONS.md` D-039). With `BodyMass::Total` a dynamic body has that mass at
    /// once, its centre of mass at its origin and three moments of 1 kg m^2, and a push on
    /// it acts (`set_body_mass` has the whole rule).
    ///
    /// `InvalidArgument` and nothing changes if a number is not finite, if the position has
    /// a coordinate beyond the working range of 4,000 m, if the rotation's length is not
    /// within 1e-3 of 1, if a damping is negative, or if a set mass is not one that
    /// `set_body_mass` takes. A static body does not move, so the velocities of `desc` are
    /// not stored for one.
    pub fn create_body(&mut self, desc: &BodyDesc) -> Result<BodyHandle, PhysError> {
        self.usable()?;
        let set_mass = match desc.mass {
            BodyMass::FromShapes => Some(MASS_FROM_SHAPES),
            BodyMass::Total(kilograms) => is_settable_mass(kilograms).then_some(kilograms),
        };
        let numbers_ok = is_in_range(desc.position)
            && is_unit_within_tolerance(desc.rotation)
            && desc.linear_velocity.is_finite()
            && desc.angular_velocity.is_finite()
            && desc.gravity_scale.is_finite()
            && is_damping(desc.linear_damping)
            && is_damping(desc.angular_damping);
        let (Some(set_mass), true) = (set_mass, numbers_ok) else {
            return Err(PhysError::InvalidArgument);
        };
        // Only a dynamic body has mass properties; a static or a kinematic one keeps the
        // choice for the day it is made dynamic (`set_body_type`). No shape yet.
        let derived = if desc.body_type == BodyType::Dynamic {
            derive(core::iter::empty(), self.assets.hulls(), set_mass)?
        } else {
            Derived::NONE
        };
        let index = self.take_body_slot()?;
        let generation = self.cold[index].generation;
        let moves = desc.body_type != BodyType::Static;
        let mut hot = BodyHot {
            // With no shape the centre of mass is the origin.
            position: desc.position,
            orientation: desc.rotation.normalized(),
            linear_velocity: if moves {
                desc.linear_velocity
            } else {
                Vec3::ZERO
            },
            angular_velocity: if moves {
                desc.angular_velocity
            } else {
                Vec3::ZERO
            },
            inverse_mass: derived.inverse_mass,
            inverse_inertia: derived.inverse_inertia,
            flags: 0,
        };
        hot.set_body_type(desc.body_type);
        hot.set_enabled(desc.enabled);
        self.hot[index] = hot;
        self.cold[index] = BodyCold {
            force: Vec3::ZERO,
            torque: Vec3::ZERO,
            principal_rotation: derived.principal_rotation,
            center_of_mass: derived.center_of_mass,
            gravity_scale: desc.gravity_scale,
            linear_damping: desc.linear_damping,
            angular_damping: desc.angular_damping,
            set_mass,
            first_shape: NO_SHAPE,
            user_tag: desc.user_tag,
            generation,
            in_use: true,
        };
        Ok(BodyHandle::new(index as u32, generation))
    }

    /// Destroys a body and its shapes.
    pub fn destroy_body(&mut self, body: BodyHandle) -> Result<(), PhysError> {
        self.usable()?;
        let index = self.body_index(body)?;
        // The shapes go in list order, so the free list is the same on every machine.
        let mut next = self.cold[index].first_shape;
        for _ in 0..self.shapes.len() {
            let Some(record) = self.shapes.get(next as usize) else {
                break;
            };
            let following = record.next_shape;
            self.release_shape_slot(next as usize);
            next = following;
        }
        self.release_body_slot(index);
        Ok(())
    }

    /// Attaches a shape and recomputes the body's mass, centre of mass and inertia from
    /// all of its shapes (`docs/spec/MATH.md` 4). The body's origin does not move, and
    /// the body keeps moving as it did: the rotation and the angular velocity stay, and
    /// the velocity of the new centre of mass is `v + w x (x_com_new - x_com_old)`
    /// (`ARCHITECTURE.md` section 6; pinned by
    /// `at_03_02_a_part_attached_or_removed_keeps_the_motion`).
    ///
    /// `InvalidArgument` and nothing changes if a number of `desc` is out of range, or if
    /// the body is dynamic and its shapes together would have no usable mass or inertia
    /// (`MATH.md` 4.6). Only a dynamic body has mass properties; they are computed when
    /// the body becomes dynamic (`set_body_type`).
    ///
    /// `AssetMissing` and nothing changes if a hull's asset is not registered in this
    /// world (`docs/DECISIONS.md` D-039; it was `InvalidArgument` before). That includes
    /// an asset a rollback restore has removed (`restore_rollback`). A number of `desc`
    /// that is out of range is reported first, and the lack of room last.
    pub fn create_shape(
        &mut self,
        body: BodyHandle,
        desc: &ShapeDesc,
    ) -> Result<ShapeHandle, PhysError> {
        self.usable()?;
        let index = self.body_index(body)?;
        // The numbers that need nothing of the world first: a bad argument is reported
        // before a missing asset, as it is before the lack of room.
        let numbers_ok = desc.local_position.is_finite()
            && is_unit_within_tolerance(desc.local_rotation)
            && desc.density.is_finite()
            && desc.density > 0.0
            && desc.material.is_valid();
        if !numbers_ok {
            return Err(PhysError::InvalidArgument);
        }
        let geometry = match desc.kind {
            ShapeKind::Sphere { radius } => Geometry::Sphere { radius },
            ShapeKind::Box { half_extents } => Geometry::Box { half_extents },
            ShapeKind::Capsule {
                half_height,
                radius,
            } => Geometry::Capsule {
                half_height,
                radius,
            },
            ShapeKind::Hull { asset } => match self.assets.find(asset) {
                Some(slot) => Geometry::Hull { slot },
                None => return Err(PhysError::AssetMissing),
            },
        };
        if !geometry.sizes_are_valid() {
            return Err(PhysError::InvalidArgument);
        }
        let capacity = self.config.capacities.shapes;
        if self.shape_free.is_empty() && self.shapes.len() >= capacity as usize {
            return Err(PhysError::CapacityExceeded {
                kind: CapacityKind::Shapes,
                needed: capacity.saturating_add(1),
            });
        }

        let (mut hot, mut cold) = (self.hot[index], self.cold[index]);
        // The new shape becomes the head of the body's list.
        let mut record = ShapeRecord {
            geometry,
            local_position: desc.local_position,
            local_rotation: desc.local_rotation.normalized(),
            density: desc.density,
            static_friction: desc.material.static_friction,
            kinetic_friction: desc.material.kinetic_friction,
            restitution: desc.material.restitution,
            body: index as u32,
            next_shape: cold.first_shape,
            // Made below, when the body's stored position is known.
            aabb: Aabb::ZERO,
            generation: 0,
            in_use: true,
        };
        if hot.body_type() == BodyType::Dynamic {
            // In list order, as every later recomputation goes through them.
            let others = self.shapes_of(cold.first_shape).map(|(_, other)| other);
            let parts = core::iter::once(&record).chain(others);
            let derived = derive(parts, self.assets.hulls(), cold.set_mass)?;
            settle(&mut hot, &mut cold, &derived)?;
        }

        // Nothing below can fail: there is room, and every number is checked.
        let slot = self.take_shape_slot()?;
        record.generation = self.shapes[slot].generation;
        self.shapes[slot] = record;
        cold.first_shape = slot as u32;
        self.hot[index] = hot;
        self.cold[index] = cold;
        // The new shape's box, and the others': the centre of mass may have moved.
        self.fit_shapes(index);
        self.enter_shape(slot);
        Ok(ShapeHandle::new(slot as u32, record.generation))
    }

    /// Removes a shape and recomputes the body's mass properties, with the same rule for
    /// the origin and the velocities as `create_shape`. The handle is dead afterwards:
    /// a second call with it returns `InvalidHandle`.
    ///
    /// A dynamic body whose last shape is removed has no mass again. `InvalidArgument`
    /// and nothing changes if the shapes that would be left on a dynamic body have no
    /// usable inertia together (`MATH.md` 4.6).
    pub fn destroy_shape(&mut self, shape: ShapeHandle) -> Result<(), PhysError> {
        self.usable()?;
        let slot = self.shape_index(shape)?;
        let record = self.shapes[slot];
        let index = record.body as usize;
        let (Some(&hot), Some(&cold)) = (self.hot.get(index), self.cold.get(index)) else {
            return Err(PhysError::InvalidHandle);
        };
        let (mut hot, mut cold) = (hot, cold);
        let own = slot as u32;
        // The shape whose link names this one, unless this one is the head of the list.
        let previous = if cold.first_shape == own {
            None
        } else {
            let before = self
                .shapes_of(cold.first_shape)
                .find(|(_, other)| other.next_shape == own);
            match before {
                Some((before, _)) => Some(before as usize),
                None => return Err(PhysError::InvalidHandle),
            }
        };
        if hot.body_type() == BodyType::Dynamic {
            let left = self
                .shapes_of(cold.first_shape)
                .filter(|(other, _)| *other != own)
                .map(|(_, other)| other);
            let derived = derive(left, self.assets.hulls(), cold.set_mass)?;
            settle(&mut hot, &mut cold, &derived)?;
        }

        match previous {
            None => cold.first_shape = record.next_shape,
            Some(before) => self.shapes[before].next_shape = record.next_shape,
        }
        self.release_shape_slot(slot);
        self.hot[index] = hot;
        self.cold[index] = cold;
        self.fit_shapes(index);
        Ok(())
    }

    /// The body's origin, rotation, velocities and sleep flag. Also answers in a poisoned
    /// world, with whatever the arrays hold.
    pub fn body_state(&self, body: BodyHandle) -> Result<BodyState, PhysError> {
        let index = self.body_index(body)?;
        Ok(Self::state_of(&self.hot[index], &self.cold[index]))
    }

    /// What `body_state` and `body_at` report of one body's two records.
    fn state_of(hot: &BodyHot, cold: &BodyCold) -> BodyState {
        BodyState {
            // Where the centre of mass is the origin, the stored position is the answer
            // to the bit, the sign of a zero included.
            position: if is_zero(cold.center_of_mass) {
                hot.position
            } else {
                origin(hot, cold)
            },
            rotation: hot.orientation,
            linear_velocity: hot.linear_velocity,
            angular_velocity: hot.angular_velocity,
            asleep: hot.asleep(),
        }
    }

    /// How many body slots have ever been used. Every body that exists is in one of the
    /// slots `0..body_slots()`; some of them may be empty. Also answers in a poisoned world.
    pub fn body_slots(&self) -> u32 {
        // Never more than the capacity, which is a `u32` of at most 2^24.
        self.hot.len() as u32
    }

    /// The body in a slot, or `None` if the slot is empty or there is no such slot. With
    /// `body_slots` this walks all bodies in ascending slot order without a list and without
    /// allocating. Also answers in a poisoned world. The state is the one `body_state` gives
    /// for the same body, to the bit.
    pub fn body_at(&self, slot: u32) -> Option<BodyInfo> {
        let index = slot as usize;
        let (hot, cold) = (self.hot.get(index)?, self.cold.get(index)?);
        if !cold.in_use {
            return None;
        }
        Some(BodyInfo {
            body: BodyHandle::new(slot, cold.generation),
            state: Self::state_of(hot, cold),
            body_type: hot.body_type(),
            enabled: hot.enabled(),
        })
    }

    /// Sets origin, rotation and velocities. `wake` decides the sleep flag: `Wake` clears
    /// it, `Keep` leaves it as it is, and `Auto` clears it only if the new state differs
    /// from the old by more than `LINEAR_SLOP` or `SLEEP_SPEED` (`MATH.md` 12). No mode
    /// puts a body to sleep, and `state.asleep` is not read.
    ///
    /// `Auto` measures the difference as `phys_dynamics::state_differs` does: how far the
    /// farthest point of the body moved, and `|dv| + |dw| r_max`, with `r_max` taken from
    /// the body's shapes at the call. A body with no shape has no size, so only its
    /// centre and its linear velocity count.
    ///
    /// `InvalidArgument` and nothing changes if a number is not finite, if the rotation's
    /// length is not within 1e-3 of 1, or if the body's centre of mass would have a
    /// coordinate beyond the working range of 4,000 m. So a body that has left the range
    /// cannot be given another velocity without being moved back inside. A static body has
    /// no velocity: the velocities given are not stored for one.
    pub fn set_body_state(
        &mut self,
        body: BodyHandle,
        state: &BodyState,
        wake: WakeMode,
    ) -> Result<(), PhysError> {
        self.usable()?;
        let index = self.body_index(body)?;
        let numbers_ok = state.position.is_finite()
            && is_unit_within_tolerance(state.rotation)
            && state.linear_velocity.is_finite()
            && state.angular_velocity.is_finite();
        if !numbers_ok {
            return Err(PhysError::InvalidArgument);
        }
        let old = self.hot[index];
        let center = self.cold[index].center_of_mass;
        let mut new = old;
        new.orientation = state.rotation.normalized();
        new.position = if is_zero(center) {
            state.position
        } else {
            center_from_origin(state.position, new.orientation, center)
        };
        // The bound is on the stored position, the centre of mass. One that is not finite
        // is outside too.
        if !is_in_range(new.position) {
            return Err(PhysError::InvalidArgument);
        }
        if old.body_type() != BodyType::Static {
            new.linear_velocity = state.linear_velocity;
            new.angular_velocity = state.angular_velocity;
        }
        let wakes = match wake {
            WakeMode::Wake => true,
            WakeMode::Keep => false,
            // If the body's size cannot be told, it wakes: sooner is safe, later is not.
            WakeMode::Auto => {
                old.asleep()
                    && match self.reach(index) {
                        Some(reach) => state_differs(&old, &new, reach),
                        None => true,
                    }
            }
        };
        if wakes {
            new.set_asleep(false);
        }
        self.hot[index] = new;
        self.fit_shapes(index);
        Ok(())
    }

    /// An upper bound of the distance from the stored position of a body to its farthest
    /// point: the reach of its shapes about their own centre of mass, plus the distance
    /// of that centre from the stored one (zero for a dynamic body, up to rounding).
    /// 0 for a body with no shape. `None` if the shapes have no mass properties.
    fn reach(&self, index: usize) -> Option<f64> {
        let cold = self.cold.get(index)?;
        let parts = self.shapes_of(cold.first_shape).map(|(_, record)| record);
        let Some(solid) = total_solid(parts, self.assets.hulls()).ok()? else {
            return Some(0.0);
        };
        let c = cold.center_of_mass;
        let d = [
            solid.center[0] - f64::from(c.x),
            solid.center[1] - f64::from(c.y),
            solid.center[2] - f64::from(c.z),
        ];
        let reach = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() + solid.reach;
        reach.is_finite().then_some(reach)
    }

    /// Mass, centre of mass in the body's frame, principal moments and the rotation from
    /// the principal axes to the body's axes (`MATH.md` 2.4 and 4.5).
    ///
    /// The answer is what the body stores: the mass is `1 / inverse_mass` and each moment
    /// `1 / inverse_moment`, divided in `f64` and rounded to `f32`. A body with inverse
    /// mass 0 (static, kinematic, or dynamic with no shape) reports mass 0, moments 0 and
    /// its origin as the centre.
    pub fn body_mass_properties(&self, body: BodyHandle) -> Result<MassProperties, PhysError> {
        let index = self.body_index(body)?;
        let (hot, cold) = (&self.hot[index], &self.cold[index]);
        let back = |inverse: f32| {
            if inverse > 0.0 {
                (1.0 / f64::from(inverse)) as f32
            } else {
                0.0
            }
        };
        let d = hot.inverse_inertia;
        Ok(MassProperties {
            mass: back(hot.inverse_mass),
            center: cold.center_of_mass,
            principal_moments: Vec3::new(back(d.x), back(d.y), back(d.z)),
            principal_rotation: cold.principal_rotation,
        })
    }

    /// Says where the body's mass comes from ([`BodyMass`]) and recomputes its mass
    /// properties, with the rule of `create_shape` for the origin and the velocities. The
    /// choice stays when shapes come and go and when the body's type changes; a static or a
    /// kinematic body keeps it and has no mass until it is made dynamic. It is state: in the
    /// image, the rollback snapshot and the hash. The call does not wake the body.
    ///
    /// `InvalidArgument` and nothing changes if the mass is not positive and finite, if its
    /// inverse is not a finite `f32` (1e-39 kg), or if the body is dynamic and would have an
    /// inverse moment that is not a positive, finite `f32`. A dead handle is reported before
    /// a bad mass.
    ///
    /// The rule (`docs/phases/phase-05/PLAN.md` section 6; `docs/DECISIONS.md` D-048):
    /// - `Total(m)`: the mass is `m`; the centre of mass is that of the shapes; the inertia
    ///   is that of the shapes times `m / (their mass)`. With no shape the centre is the
    ///   body's origin and each moment is 1 kg m^2.
    /// - `FromShapes`: each shape its volume times its density, as before the call.
    ///
    /// Neither choice moves the centre of mass, so the origin, the rotation and both
    /// velocities keep their bits, and no box of the broad-phase changes.
    pub fn set_body_mass(&mut self, body: BodyHandle, mass: BodyMass) -> Result<(), PhysError> {
        self.usable()?;
        let index = self.body_index(body)?;
        let set_mass = match mass {
            BodyMass::FromShapes => MASS_FROM_SHAPES,
            BodyMass::Total(kilograms) if is_settable_mass(kilograms) => kilograms,
            BodyMass::Total(_) => return Err(PhysError::InvalidArgument),
        };
        let (mut hot, mut cold) = (self.hot[index], self.cold[index]);
        let center_before = cold.center_of_mass;
        cold.set_mass = set_mass;
        if hot.body_type() == BodyType::Dynamic {
            let parts = self.shapes_of(cold.first_shape).map(|(_, record)| record);
            let derived = derive(parts, self.assets.hulls(), set_mass)?;
            settle(&mut hot, &mut cold, &derived)?;
        }
        self.hot[index] = hot;
        self.cold[index] = cold;
        // The centre is the shapes' under both choices (`derive`), so this does not happen
        // for a body the engine made. A loaded image's centre was not judged against its
        // shapes (`NETCODE.md` 6); for such a body the shapes are refitted, as after every
        // other command that moves the centre.
        if cold.center_of_mass != center_before {
            self.fit_shapes(index);
        }
        Ok(())
    }

    /// The copies a force, a torque or an impulse works on, or `None` if the body takes
    /// none: it is static, kinematic or disabled. The arguments are checked first, on
    /// every kind of body.
    ///
    /// A dynamic, enabled body with no mass (`has_no_mass`: what a dynamic body with
    /// neither a shape nor a set mass is) is `Unsupported`, and nothing is stored: the push could not act, and
    /// the call must not report success for it (the gate review's finding M3; the user's
    /// decision of 2026-12-13, `docs/DECISIONS.md` D-039). The order is: a poisoned
    /// world, the handle, the numbers, a body that takes no pushes, a body with no mass.
    fn pushed(
        &self,
        body: BodyHandle,
        vectors: [Vec3; 2],
    ) -> Result<Option<(usize, BodyHot, BodyCold)>, PhysError> {
        self.usable()?;
        let index = self.body_index(body)?;
        if !vectors[0].is_finite() || !vectors[1].is_finite() {
            return Err(PhysError::InvalidArgument);
        }
        let hot = self.hot[index];
        if !hot.takes_pushes() {
            return Ok(None);
        }
        if has_no_mass(&hot) {
            return Err(PhysError::Unsupported);
        }
        Ok(Some((index, hot, self.cold[index])))
    }

    /// Stores the result of a force, a torque or an impulse, and wakes the body. If the
    /// result is not finite (a sum or a velocity beyond `f32`) nothing is stored and the
    /// call is `InvalidArgument`.
    fn store_pushed(
        &mut self,
        index: usize,
        mut hot: BodyHot,
        cold: BodyCold,
    ) -> Result<(), PhysError> {
        let finite = hot.linear_velocity.is_finite()
            && hot.angular_velocity.is_finite()
            && cold.force.is_finite()
            && cold.torque.is_finite();
        if !finite {
            return Err(PhysError::InvalidArgument);
        }
        hot.set_asleep(false);
        self.hot[index] = hot;
        self.cold[index] = cold;
        Ok(())
    }

    /// Adds a force at a world point for the next tick: it acts in every substep of that
    /// tick and is cleared at its end (`ARCHITECTURE.md` section 5, stage 8). The force
    /// is in world axes. It pushes the centre of mass and it turns the body with the
    /// torque `r x F`, `r` from the centre of mass to the point at the time of the call
    /// (the user's decision of 2026-12-10, D-036).
    ///
    /// The sums of every body are cleared at the end of every tick, whether or not the
    /// body was simulated in it: a force on a body that is then put to sleep or disabled
    /// before the step is gone after that tick and never acts.
    ///
    /// On a sleeping dynamic body the call clears the sleep flag and the force acts. On a
    /// static or a kinematic body, and on a disabled body of any type, it is ignored and
    /// returns `Ok`: nothing is stored, no flag changes, and the state hash does not
    /// change (`docs/DECISIONS.md` D-034 and D-035). A disabled body that sleeps stays
    /// asleep, and nothing of the command is there when the body is enabled again. The
    /// same holds for `apply_impulse` and `apply_torque`.
    ///
    /// `InvalidArgument` and nothing changes if a number is not finite, or if a sum
    /// would no longer be a finite `f32`.
    ///
    /// `Unsupported` and nothing changes, the sleep flag included, if the body is
    /// dynamic and enabled and has no mass: a dynamic body has none until it has a shape
    /// or a set mass (`create_body`, `set_body_mass`). The push cannot act on such a
    /// body, and the call says so (D-039). The same holds for `apply_impulse` and
    /// `apply_torque`.
    pub fn apply_force(
        &mut self,
        body: BodyHandle,
        force: Vec3,
        at_point: Vec3,
    ) -> Result<(), PhysError> {
        let Some((index, hot, mut cold)) = self.pushed(body, [force, at_point])? else {
            return Ok(());
        };
        add_force(&hot, &mut cold, force, at_point);
        self.store_pushed(index, hot, cold)
    }

    /// Changes the velocities at once: `dv = P / m`, `dw = I_world^-1 (r x P)` with `r`
    /// from the centre of mass to the world point. Wakes a sleeping dynamic body; ignored
    /// on a static, a kinematic or a disabled body, and `Unsupported` on a dynamic body
    /// with no mass, as `apply_force`.
    pub fn apply_impulse(
        &mut self,
        body: BodyHandle,
        impulse: Vec3,
        at_point: Vec3,
    ) -> Result<(), PhysError> {
        let Some((index, mut hot, cold)) = self.pushed(body, [impulse, at_point])? else {
            return Ok(());
        };
        apply_impulse(&mut hot, &cold, impulse, at_point);
        self.store_pushed(index, hot, cold)
    }

    /// Adds a torque for the next tick, as `apply_force`. The torque is a vector in world
    /// axes, as the angular velocity is (`MATH.md` 2.3), whatever the body's rotation
    /// (D-036). Wakes a sleeping dynamic body; ignored on a static, a kinematic or a
    /// disabled body; `Unsupported` on a dynamic body with no mass, as `apply_force`.
    pub fn apply_torque(&mut self, body: BodyHandle, torque: Vec3) -> Result<(), PhysError> {
        let Some((index, hot, mut cold)) = self.pushed(body, [torque, Vec3::ZERO])? else {
            return Ok(());
        };
        add_torque(&mut cold, torque);
        self.store_pushed(index, hot, cold)
    }

    /// Changes how a body takes part. The body's origin, rotation and sleep flag stay.
    ///
    /// - To dynamic: the mass, the centre of mass and the inertia are computed from the
    ///   body's shapes, as `create_shape` does. `InvalidArgument` and nothing changes if
    ///   the shapes have no usable mass or inertia.
    /// - To static or kinematic: the body has inverse mass 0 and its stored centre is its
    ///   origin (`MATH.md` 2.4); force and torque sums are dropped, because such a body
    ///   takes none. A static body also has no velocity.
    ///
    /// In both directions the linear velocity stays the velocity of the stored centre:
    /// it changes by `w x (x_new - x_old)` when that centre moves. The same type again
    /// changes nothing.
    pub fn set_body_type(
        &mut self,
        body: BodyHandle,
        body_type: BodyType,
    ) -> Result<(), PhysError> {
        self.usable()?;
        let index = self.body_index(body)?;
        let (mut hot, mut cold) = (self.hot[index], self.cold[index]);
        if hot.body_type() == body_type {
            return Ok(());
        }
        let derived = if body_type == BodyType::Dynamic {
            let parts = self.shapes_of(cold.first_shape).map(|(_, record)| record);
            derive(parts, self.assets.hulls(), cold.set_mass)?
        } else {
            Derived::NONE
        };
        settle(&mut hot, &mut cold, &derived)?;
        hot.set_body_type(body_type);
        if body_type != BodyType::Dynamic {
            cold.force = Vec3::ZERO;
            cold.torque = Vec3::ZERO;
        }
        if body_type == BodyType::Static {
            hot.linear_velocity = Vec3::ZERO;
            hot.angular_velocity = Vec3::ZERO;
        }
        self.hot[index] = hot;
        self.cold[index] = cold;
        self.fit_shapes(index);
        self.regroup_shapes(index);
        Ok(())
    }

    /// How much of the world's gravity acts on the body. Any finite number.
    pub fn set_gravity_scale(&mut self, body: BodyHandle, scale: f32) -> Result<(), PhysError> {
        self.usable()?;
        let index = self.body_index(body)?;
        if !scale.is_finite() {
            return Err(PhysError::InvalidArgument);
        }
        self.cold[index].gravity_scale = scale;
        Ok(())
    }

    /// Linear and angular damping per second, neither negative (`MATH.md` 3.5).
    pub fn set_damping(
        &mut self,
        body: BodyHandle,
        linear: f32,
        angular: f32,
    ) -> Result<(), PhysError> {
        self.usable()?;
        let index = self.body_index(body)?;
        if !is_damping(linear) || !is_damping(angular) {
            return Err(PhysError::InvalidArgument);
        }
        self.cold[index].linear_damping = linear;
        self.cold[index].angular_damping = angular;
        Ok(())
    }

    /// A disabled body is not simulated, and a force, torque or impulse on it is ignored
    /// (`apply_force`). Enabling does not wake, and neither call touches the velocities.
    pub fn set_enabled(&mut self, body: BodyHandle, enabled: bool) -> Result<(), PhysError> {
        self.usable()?;
        let index = self.body_index(body)?;
        self.hot[index].set_enabled(enabled);
        Ok(())
    }

    /// Sets or clears the stored sleep flag. A body whose flag is set is not integrated.
    /// The rules that set and clear the flag on their own are Phase 9 (D-033). The
    /// velocities are kept as they are.
    pub fn set_asleep(&mut self, body: BodyHandle, asleep: bool) -> Result<(), PhysError> {
        self.usable()?;
        let index = self.body_index(body)?;
        self.hot[index].set_asleep(asleep);
        Ok(())
    }

    /// Sets the surface values of a shape. `InvalidArgument` and nothing changes if one
    /// is not finite, a friction is negative, the kinetic friction is above the static
    /// one, or the restitution is outside 0 to 1.
    pub fn set_shape_material(
        &mut self,
        shape: ShapeHandle,
        material: &Material,
    ) -> Result<(), PhysError> {
        self.usable()?;
        let index = self.shape_index(shape)?;
        if !material.is_valid() {
            return Err(PhysError::InvalidArgument);
        }
        let record = &mut self.shapes[index];
        record.static_friction = material.static_friction;
        record.kinetic_friction = material.kinetic_friction;
        record.restitution = material.restitution;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Capacities;
    use phys_dynamics::{LINEAR_SLOP, SLEEP_SPEED};

    fn v(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(x, y, z)
    }

    fn config(bodies: u32, shapes: u32, assets: u32) -> WorldConfig {
        WorldConfig {
            capacities: Capacities {
                bodies,
                shapes,
                assets,
                ..Capacities::default()
            },
            ..WorldConfig::default()
        }
    }

    fn world() -> World {
        World::new(&config(8, 16, 4)).expect("a world")
    }

    fn sphere(radius: f32) -> ShapeDesc {
        ShapeDesc {
            kind: ShapeKind::Sphere { radius },
            ..ShapeDesc::default()
        }
    }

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

    /// `|a - b|` is at most `tolerance * scale`.
    fn near(a: Vec3, b: Vec3, tolerance: f32, scale: f32) -> bool {
        (a - b).length() <= tolerance * scale
    }

    const BAD_NUMBERS: [f32; 3] = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY];

    #[test]
    fn a_new_world_is_empty_at_tick_zero() {
        let config = config(3, 5, 1);
        let world = World::new(&config).expect("a world");
        assert_eq!(world.tick(), 0);
        assert_eq!(*world.config(), config);
        assert_eq!(world.substep_seconds(), config.substep_seconds());
        assert!(world.hot.is_empty() && world.shapes.is_empty());
        // The room is taken once, here.
        assert!(world.hot.capacity() >= 3 && world.cold.capacity() >= 3);
        assert!(world.body_free.capacity() >= 3);
        assert!(world.shapes.capacity() >= 5 && world.shape_free.capacity() >= 5);
        // Settings that are no world.
        for change in [
            (|c: &mut WorldConfig| c.tick_nanos = 0) as fn(&mut WorldConfig),
            |c| c.substeps = 0,
            |c| c.gravity.y = f32::NAN,
            |c| c.capacities.bodies = (1 << 24) + 1,
            |c| c.capacities.shapes = (1 << 24) + 1,
            |c| c.capacities.pairs = (1 << 24) + 1,
        ] {
            let mut bad = config;
            change(&mut bad);
            assert_eq!(World::new(&bad).err(), Some(PhysError::InvalidArgument));
        }
    }

    #[test]
    fn the_default_capacities_take_the_room_their_comment_says() {
        // The two numbers in `config.rs`: the five state arrays of `World::new` (2,654,208
        // bytes in Phase 3, D-038; a shape record has 24 bytes more since it holds its
        // box), and the room of the broad-phase (3,178,456 bytes in Phase 4; since Phase 6 the
        // trees have room to arrange their leaves: a number and a box of six, 28 bytes, for each
        // of 16,384 shapes). A record that grows changes these numbers, and then that text.
        let capacities = Capacities::default();
        let body = size_of::<BodyHot>() + size_of::<BodyCold>() + size_of::<u32>();
        let shape = size_of::<ShapeRecord>() + size_of::<u32>();
        let bytes = capacities.bodies as usize * body + capacities.shapes as usize * shape;
        assert_eq!(bytes, 3_047_424);
        let world = World::new(&WorldConfig::default()).expect("a world");
        assert_eq!(world.broad.room_bytes(), 3_178_456 + 16_384 * 28);
    }

    #[test]
    fn handles_carry_a_generation_and_free_slots_are_used_last_freed_first() {
        let mut world = world();
        let bodies: Vec<BodyHandle> = (0..4)
            .map(|_| world.create_body(&BodyDesc::default()).expect("room"))
            .collect();
        for (index, body) in bodies.iter().enumerate() {
            assert_eq!((body.index(), body.generation()), (index as u32, 1));
        }
        world.destroy_body(bodies[1]).expect("alive");
        world.destroy_body(bodies[3]).expect("alive");
        assert_eq!(world.body_free, [1, 3]);
        // The handle is dead at once, and stays dead when the slot is used again.
        assert_eq!(
            world.body_state(bodies[1]).err(),
            Some(PhysError::InvalidHandle)
        );
        assert_eq!(world.destroy_body(bodies[1]), Err(PhysError::InvalidHandle));
        let again = world.create_body(&BodyDesc::default()).expect("room");
        assert_eq!((again.index(), again.generation()), (3, 2));
        let again = world.create_body(&BodyDesc::default()).expect("room");
        assert_eq!((again.index(), again.generation()), (1, 2));
        assert_eq!(
            world.body_state(bodies[1]).err(),
            Some(PhysError::InvalidHandle)
        );
        assert!(world.body_state(again).is_ok());
        // Handles that never were.
        for dead in [
            BodyHandle::NONE,
            BodyHandle::new(0, 0),
            BodyHandle::new(0, 2),
            BodyHandle::new(7, 1),
            BodyHandle::new(u32::MAX, 1),
        ] {
            assert_eq!(world.body_state(dead).err(), Some(PhysError::InvalidHandle));
            assert_eq!(world.set_asleep(dead, true), Err(PhysError::InvalidHandle));
        }
        assert_eq!(world.hot.len(), 4);
    }

    #[test]
    fn the_walk_over_the_slots_finds_every_body_and_nothing_else() {
        let mut world = world();
        assert_eq!(world.body_slots(), 0);
        assert_eq!(world.body_at(0), None);
        // Five bodies that differ in everything the walk reports; the third has a shape
        // off its origin, so its stored position is not its origin.
        let types = [
            BodyType::Dynamic,
            BodyType::Static,
            BodyType::Dynamic,
            BodyType::Kinematic,
            BodyType::Dynamic,
        ];
        let mut bodies = Vec::new();
        for (k, body_type) in types.into_iter().enumerate() {
            let desc = BodyDesc {
                body_type,
                position: v(k as f32, -2.0 * k as f32, 0.5),
                linear_velocity: v(0.25, k as f32, -1.0),
                angular_velocity: v(0.0, 0.5, k as f32),
                enabled: k != 3,
                ..BodyDesc::default()
            };
            bodies.push(world.create_body(&desc).expect("room"));
        }
        let off_centre = ShapeDesc {
            local_position: v(0.5, 0.25, -0.125),
            ..sphere(0.5)
        };
        world.create_shape(bodies[2], &off_centre).expect("room");
        world.set_asleep(bodies[4], true).expect("alive");
        world.destroy_body(bodies[1]).expect("alive");

        let check = |world: &World, alive: &[BodyHandle]| {
            assert_eq!(world.body_slots(), 5);
            let mut found = Vec::new();
            for slot in 0..world.body_slots() {
                let Some(info) = world.body_at(slot) else {
                    continue;
                };
                // The slot is the handle's, and the state is `body_state`'s to the bit.
                assert_eq!(info.body.index(), slot);
                let state = world.body_state(info.body).expect("alive");
                assert_eq!(info.state, state);
                assert_eq!(
                    info.state.position.x.to_bits(),
                    state.position.x.to_bits(),
                    "slot {slot}"
                );
                let hot = &world.hot[slot as usize];
                assert_eq!(info.body_type, hot.body_type());
                assert_eq!(info.enabled, hot.enabled());
                found.push(info.body);
            }
            assert_eq!(found, alive);
            // Beyond the slots there is nothing, however far.
            for slot in [5, 6, 8, 1 << 24, u32::MAX] {
                assert_eq!(world.body_at(slot), None);
            }
        };
        check(&world, &[bodies[0], bodies[2], bodies[3], bodies[4]]);
        let info = world.body_at(3).expect("a body");
        assert_eq!((info.body_type, info.enabled), (BodyType::Kinematic, false));
        assert!(world.body_at(4).expect("a body").state.asleep);
        // The origin, not the stored centre of mass.
        let info = world.body_at(2).expect("a body");
        assert!(near(info.state.position, v(2.0, -4.0, 0.5), 1.0e-6, 4.0));
        assert_ne!(world.hot[2].position, info.state.position);

        // A slot that is used again shows the new body, with the new generation.
        let again = world.create_body(&BodyDesc::default()).expect("room");
        assert_eq!((again.index(), again.generation()), (1, 2));
        check(&world, &[bodies[0], again, bodies[2], bodies[3], bodies[4]]);

        // It also answers in a poisoned world.
        world.poisoned = true;
        check(&world, &[bodies[0], again, bodies[2], bodies[3], bodies[4]]);
    }

    #[test]
    fn a_full_world_refuses_and_does_not_change() {
        let mut world = World::new(&config(2, 1, 0)).expect("a world");
        let a = world.create_body(&BodyDesc::default()).expect("room");
        world.create_body(&BodyDesc::default()).expect("room");
        let before = world.state_hash().expect("hash");
        assert_eq!(
            world.create_body(&BodyDesc::default()),
            Err(PhysError::CapacityExceeded {
                kind: CapacityKind::Bodies,
                needed: 3
            })
        );
        world.create_shape(a, &sphere(0.5)).expect("room");
        let with_shape = world.state_hash().expect("hash");
        assert_ne!(before, with_shape);
        assert_eq!(
            world.create_shape(a, &sphere(0.25)),
            Err(PhysError::CapacityExceeded {
                kind: CapacityKind::Shapes,
                needed: 2
            })
        );
        assert_eq!(
            world.register_hull(1, &cube_points(1.0)),
            Err(PhysError::CapacityExceeded {
                kind: CapacityKind::Assets,
                needed: 1
            })
        );
        assert_eq!(world.state_hash(), Ok(with_shape));
        // A bad argument is reported before the lack of room.
        let mut bad = BodyDesc::default();
        bad.position.x = f32::NAN;
        assert_eq!(world.create_body(&bad), Err(PhysError::InvalidArgument));
        // A destroyed body makes room again.
        world.destroy_body(a).expect("alive");
        assert!(world.create_body(&BodyDesc::default()).is_ok());
        assert!(world.shapes.iter().all(|shape| !shape.in_use));
    }

    #[test]
    fn a_slot_whose_generation_runs_out_is_retired() {
        let mut world = world();
        let body = world.create_body(&BodyDesc::default()).expect("room");
        let shape = world.create_shape(body, &sphere(0.5)).expect("room");
        // Four thousand million destroys are not run here: the generations are set to
        // the last one a slot can be used with.
        world.cold[0].generation = u32::MAX - 1;
        world.shapes[0].generation = u32::MAX - 1;
        let body = BodyHandle::new(0, u32::MAX - 1);
        assert_eq!(world.destroy_shape(shape), Err(PhysError::InvalidHandle));
        world.destroy_body(body).expect("alive");
        assert!(world.body_free.is_empty() && world.shape_free.is_empty());
        assert_eq!(world.cold[0].generation, u32::MAX);
        assert_eq!(world.shapes[0].generation, u32::MAX);
        assert_eq!(world.retired_slots, 2);
        assert_eq!(world.step().expect("a tick").retired_slots, 2);
        // The next body gets a slot that was never used, and no handle reaches the
        // retired one.
        let next = world.create_body(&BodyDesc::default()).expect("room");
        assert_eq!((next.index(), next.generation()), (1, 1));
        assert_eq!(
            world.body_state(BodyHandle::new(0, u32::MAX)).err(),
            Some(PhysError::InvalidHandle)
        );
    }

    #[test]
    fn create_body_checks_every_number_and_stores_what_it_is_given() {
        let mut world = world();
        let good = BodyDesc {
            mass: BodyMass::FromShapes,
            body_type: BodyType::Kinematic,
            position: v(1.0, -2.0, 3.0),
            rotation: Quat {
                x: 0.5,
                y: 0.5,
                z: -0.5,
                w: 0.5,
            },
            linear_velocity: v(4.0, 5.0, 6.0),
            angular_velocity: v(-1.0, 0.5, 0.25),
            gravity_scale: -2.0,
            linear_damping: 0.125,
            angular_damping: 0.0,
            enabled: false,
            user_tag: 0xABCD,
        };
        let body = world.create_body(&good).expect("valid");
        let state = world.body_state(body).expect("alive");
        assert_eq!(state.position, good.position);
        assert_eq!(state.rotation, good.rotation);
        assert_eq!(state.linear_velocity, good.linear_velocity);
        assert_eq!(state.angular_velocity, good.angular_velocity);
        assert!(!state.asleep);
        let (hot, cold) = (world.hot[0], world.cold[0]);
        assert_eq!(hot.body_type(), BodyType::Kinematic);
        assert!(!hot.enabled());
        assert_eq!(
            (cold.gravity_scale, cold.linear_damping, cold.user_tag),
            (-2.0, 0.125, 0xABCD)
        );
        assert_eq!(cold.first_shape, NO_SHAPE);
        assert_eq!(cold.principal_rotation, Quat::IDENTITY);

        let before = world.state_hash().expect("hash");
        let mut bad = Vec::new();
        for number in BAD_NUMBERS {
            for field in 0..14 {
                let mut desc = good;
                match field {
                    0 => desc.position.x = number,
                    1 => desc.position.y = number,
                    2 => desc.position.z = number,
                    3 => desc.rotation.x = number,
                    4 => desc.rotation.w = number,
                    5 => desc.linear_velocity.x = number,
                    6 => desc.linear_velocity.y = number,
                    7 => desc.linear_velocity.z = number,
                    8 => desc.angular_velocity.x = number,
                    9 => desc.angular_velocity.y = number,
                    10 => desc.angular_velocity.z = number,
                    11 => desc.gravity_scale = number,
                    12 => desc.linear_damping = number,
                    _ => desc.angular_damping = number,
                }
                bad.push(desc);
            }
        }
        for change in [
            (|d: &mut BodyDesc| d.linear_damping = -0.5) as fn(&mut BodyDesc),
            |d| d.angular_damping = -1.0e-6,
            |d| {
                d.rotation = Quat {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                    w: 0.0,
                }
            },
            |d| {
                d.rotation = Quat {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                    w: 2.0,
                }
            },
            |d| {
                d.rotation = Quat {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                    w: 0.99,
                }
            },
        ] {
            let mut desc = good;
            change(&mut desc);
            bad.push(desc);
        }
        for desc in bad {
            assert_eq!(
                world.create_body(&desc),
                Err(PhysError::InvalidArgument),
                "{desc:?}"
            );
        }
        assert_eq!(world.state_hash(), Ok(before));
        assert_eq!(world.hot.len(), 1);

        // A rotation a little off length 1 is taken and made length 1.
        let mut off = good;
        off.rotation = Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0005,
        };
        let body = world.create_body(&off).expect("within a thousandth");
        assert_eq!(
            world.body_state(body).expect("alive").rotation,
            Quat::IDENTITY
        );
        // A static body is given no velocity.
        let still = BodyDesc {
            body_type: BodyType::Static,
            ..good
        };
        let body = world.create_body(&still).expect("valid");
        let state = world.body_state(body).expect("alive");
        assert_eq!(state.linear_velocity, Vec3::ZERO);
        assert_eq!(state.angular_velocity, Vec3::ZERO);
    }

    #[test]
    fn a_shape_gives_a_dynamic_body_its_mass_and_keeps_its_origin() {
        // Spheres of several sizes and densities, off the body's origin: mass
        // 4/3 pi r^3 rho, moments 2/5 m r^2, centre at the local position; and the
        // origin the body reports does not move.
        for (radius, density, at) in [
            (0.5f32, 1000.0f32, v(0.125, 0.0, -0.25)),
            (0.05, 7800.0, v(0.0, 0.0, 0.0)),
            (3.0, 2.5, v(-1.0, 2.0, 0.5)),
        ] {
            let mut world = world();
            let desc = BodyDesc {
                position: v(10.0, 20.0, -30.0),
                rotation: Quat {
                    x: 0.5,
                    y: 0.5,
                    z: 0.5,
                    w: 0.5,
                },
                ..BodyDesc::default()
            };
            let body = world.create_body(&desc).expect("valid");
            let none = world.body_mass_properties(body).expect("alive");
            assert_eq!(
                (none.mass, none.principal_moments, none.center),
                (0.0, Vec3::ZERO, Vec3::ZERO)
            );
            let shape = ShapeDesc {
                kind: ShapeKind::Sphere { radius },
                local_position: at,
                density,
                ..ShapeDesc::default()
            };
            world.create_shape(body, &shape).expect("valid");
            let got = world.body_mass_properties(body).expect("alive");
            let (r, rho) = (f64::from(radius), f64::from(density));
            let mass = 4.0 / 3.0 * core::f64::consts::PI * r * r * r * rho;
            let moment = 0.4 * mass * r * r;
            assert!((f64::from(got.mass) - mass).abs() <= 1.0e-6 * mass);
            for i in [
                got.principal_moments.x,
                got.principal_moments.y,
                got.principal_moments.z,
            ] {
                assert!((f64::from(i) - moment).abs() <= 1.0e-6 * moment);
            }
            assert_eq!(got.center, at);
            let state = world.body_state(body).expect("alive");
            assert!(near(
                state.position,
                desc.position,
                4.0 * f32::EPSILON,
                40.0
            ));
            assert_eq!(state.rotation, desc.rotation);
            // The stored position is the centre of mass: origin + R c, and this rotation
            // sends (x, y, z) to (z, x, y).
            let center = desc.position + v(at.z, at.x, at.y);
            assert!(near(
                world.hot[0].position,
                center,
                4.0 * f32::EPSILON,
                40.0
            ));
        }
    }

    #[test]
    fn two_shapes_add_up_and_the_last_one_removed_leaves_no_mass() {
        let mut world = world();
        let body = world.create_body(&BodyDesc::default()).expect("valid");
        // Two equal spheres at -1 and +1 on X: the centre is between them, and the
        // moments about Y and Z get 2 m d^2 from the parallel-axis rule.
        let left = ShapeDesc {
            local_position: v(-1.0, 0.0, 0.0),
            ..sphere(0.5)
        };
        let right = ShapeDesc {
            local_position: v(1.0, 0.0, 0.0),
            ..sphere(0.5)
        };
        let first = world.create_shape(body, &left).expect("valid");
        let one = world.body_mass_properties(body).expect("alive");
        let second = world.create_shape(body, &right).expect("valid");
        let two = world.body_mass_properties(body).expect("alive");
        assert!((two.mass - 2.0 * one.mass).abs() <= 1.0e-6 * two.mass);
        assert!(two.center.length() <= 1.0e-6);
        let about_x = 2.0 * one.principal_moments.x;
        let about_yz = about_x + 2.0 * one.mass;
        assert!((two.principal_moments.x - about_x).abs() <= 1.0e-5 * about_x);
        assert!((two.principal_moments.y - about_yz).abs() <= 1.0e-5 * about_yz);
        assert!((two.principal_moments.z - about_yz).abs() <= 1.0e-5 * about_yz);
        // The list: the newest shape is the head, and each shape names its body.
        assert_eq!(world.cold[0].first_shape, second.index());
        assert_eq!(
            world.shapes[second.index() as usize].next_shape,
            first.index()
        );
        assert_eq!(world.shapes[first.index() as usize].next_shape, NO_SHAPE);
        let list = world.shapes_of(world.cold[0].first_shape);
        assert_eq!(list.clone().count(), 2);
        assert!(list.clone().all(|(_, shape)| shape.body == 0));

        // Removing the one that is not the head, then the head.
        world.destroy_shape(first).expect("alive");
        assert_eq!(world.destroy_shape(first), Err(PhysError::InvalidHandle));
        assert_eq!(world.shapes[second.index() as usize].next_shape, NO_SHAPE);
        let back = world.body_mass_properties(body).expect("alive");
        assert!((back.mass - one.mass).abs() <= 1.0e-6 * one.mass);
        assert_eq!(back.center, v(1.0, 0.0, 0.0));
        world.destroy_shape(second).expect("alive");
        assert_eq!(world.cold[0].first_shape, NO_SHAPE);
        let none = world.body_mass_properties(body).expect("alive");
        assert_eq!((none.mass, none.center), (0.0, Vec3::ZERO));
        assert_eq!(world.hot[0].inverse_inertia, Vec3::ZERO);
        assert_eq!(world.hot[0].position, Vec3::ZERO);
        assert_eq!(world.shape_free, [first.index(), second.index()]);
    }

    #[test]
    fn create_shape_checks_every_number() {
        let mut world = world();
        world.register_hull(7, &cube_points(1.0)).expect("a cube");
        let body = world.create_body(&BodyDesc::default()).expect("valid");
        let good = [
            sphere(0.5),
            ShapeDesc {
                kind: ShapeKind::Box {
                    half_extents: v(0.5, 0.25, 1.0),
                },
                ..ShapeDesc::default()
            },
            ShapeDesc {
                kind: ShapeKind::Capsule {
                    half_height: 0.0,
                    radius: 0.25,
                },
                ..ShapeDesc::default()
            },
            ShapeDesc {
                kind: ShapeKind::Hull { asset: 7 },
                ..ShapeDesc::default()
            },
        ];
        for desc in &good {
            let mut world = World::new(&config(1, 1, 1)).expect("a world");
            world.register_hull(7, &cube_points(1.0)).expect("a cube");
            let body = world.create_body(&BodyDesc::default()).expect("valid");
            assert!(world.create_shape(body, desc).is_ok(), "{desc:?}");
        }
        let before = world.state_hash().expect("hash");
        let mut bad: Vec<ShapeDesc> = Vec::new();
        for number in BAD_NUMBERS.into_iter().chain([0.0, -0.5]) {
            bad.push(sphere(number));
            for axis in 0..3 {
                let mut half = v(0.5, 0.25, 1.0);
                match axis {
                    0 => half.x = number,
                    1 => half.y = number,
                    _ => half.z = number,
                }
                bad.push(ShapeDesc {
                    kind: ShapeKind::Box { half_extents: half },
                    ..ShapeDesc::default()
                });
            }
            bad.push(ShapeDesc {
                kind: ShapeKind::Capsule {
                    half_height: 0.5,
                    radius: number,
                },
                ..ShapeDesc::default()
            });
            if number != 0.0 {
                bad.push(ShapeDesc {
                    kind: ShapeKind::Capsule {
                        half_height: number,
                        radius: 0.25,
                    },
                    ..ShapeDesc::default()
                });
            }
            bad.push(ShapeDesc {
                density: number,
                ..ShapeDesc::default()
            });
        }
        for number in BAD_NUMBERS {
            for field in 0..8 {
                let mut desc = ShapeDesc::default();
                match field {
                    0 => desc.local_position.x = number,
                    1 => desc.local_position.y = number,
                    2 => desc.local_position.z = number,
                    3 => desc.local_rotation.y = number,
                    4 => desc.local_rotation.w = number,
                    5 => desc.material.static_friction = number,
                    6 => desc.material.kinetic_friction = number,
                    _ => desc.material.restitution = number,
                }
                bad.push(desc);
            }
        }
        for change in [
            (|d: &mut ShapeDesc| d.local_rotation.w = 0.0) as fn(&mut ShapeDesc),
            |d| d.local_rotation.w = 2.0,
            |d| d.material.kinetic_friction = 0.75,
            |d| d.material.static_friction = -0.25,
            |d| d.material.restitution = 1.25,
            |d| d.material.restitution = -0.25,
            // A hull of an asset that was never registered is `AssetMissing` since D-039:
            // `a_hull_whose_asset_is_not_registered_is_asset_missing`.
        ] {
            let mut desc = ShapeDesc::default();
            change(&mut desc);
            bad.push(desc);
        }
        for desc in bad {
            assert_eq!(
                world.create_shape(body, &desc),
                Err(PhysError::InvalidArgument),
                "{desc:?}"
            );
        }
        assert_eq!(world.state_hash(), Ok(before));
        assert!(world.shapes.is_empty());
        assert_eq!(
            world.create_shape(BodyHandle::NONE, &sphere(0.5)),
            Err(PhysError::InvalidHandle)
        );
    }

    #[test]
    fn a_shape_with_no_usable_inertia_is_refused_on_a_dynamic_body_only() {
        // A needle: a capsule 2,000 km long and 1 mm thick. Its moment about its axis is
        // far below 1e-9 m r_max^2 (MATH.md 4.6).
        let needle = ShapeDesc {
            kind: ShapeKind::Capsule {
                half_height: 1.0e6,
                radius: 1.0e-3,
            },
            ..ShapeDesc::default()
        };
        let mut world = world();
        let body = world.create_body(&BodyDesc::default()).expect("valid");
        let before = world.state_hash().expect("hash");
        assert_eq!(
            world.create_shape(body, &needle),
            Err(PhysError::InvalidArgument)
        );
        assert_eq!(world.state_hash(), Ok(before));
        // A static body has no mass properties, so it takes the shape; it then cannot
        // become dynamic, and stays what it is.
        let ground = world
            .create_body(&BodyDesc {
                body_type: BodyType::Static,
                ..BodyDesc::default()
            })
            .expect("valid");
        world.create_shape(ground, &needle).expect("no mass needed");
        let before = world.state_hash().expect("hash");
        assert_eq!(
            world.set_body_type(ground, BodyType::Dynamic),
            Err(PhysError::InvalidArgument)
        );
        assert_eq!(world.state_hash(), Ok(before));
        // With a sphere beside it on a dynamic body the needle is taken, and then the
        // sphere cannot be removed.
        let ball = world.create_shape(body, &sphere(0.5e6)).expect("valid");
        world.create_shape(body, &needle).expect("usable together");
        let before = world.state_hash().expect("hash");
        assert_eq!(world.destroy_shape(ball), Err(PhysError::InvalidArgument));
        assert_eq!(world.state_hash(), Ok(before));
    }

    #[test]
    fn a_part_attached_to_a_spinning_body_keeps_the_motion() {
        // v_new = v + w x (x_new - x_old); the rotation and the spin are untouched.
        let mut world = world();
        let desc = BodyDesc {
            position: v(1.0, 2.0, 3.0),
            linear_velocity: v(0.5, -1.0, 2.0),
            angular_velocity: v(0.0, 0.0, 2.0),
            ..BodyDesc::default()
        };
        let body = world.create_body(&desc).expect("valid");
        world.create_shape(body, &sphere(0.5)).expect("valid");
        let before = world.hot[0];
        let far = ShapeDesc {
            local_position: v(3.0, 0.0, 0.0),
            ..sphere(0.5)
        };
        let part = world.create_shape(body, &far).expect("valid");
        let after = world.hot[0];
        // Two equal spheres: the centre moved by (1.5, 0, 0); w x d = (0, 3, 0).
        assert!(near(
            after.position,
            before.position + v(1.5, 0.0, 0.0),
            8.0 * f32::EPSILON,
            4.0
        ));
        assert!(near(
            after.linear_velocity,
            before.linear_velocity + v(0.0, 3.0, 0.0),
            8.0 * f32::EPSILON,
            4.0
        ));
        assert_eq!(after.orientation, before.orientation);
        assert_eq!(after.angular_velocity, before.angular_velocity);
        let origin_after = world.body_state(body).expect("alive").position;
        assert!(near(origin_after, desc.position, 4.0 * f32::EPSILON, 4.0));
        // And back.
        world.destroy_shape(part).expect("alive");
        let back = world.hot[0];
        assert!(near(
            back.position,
            before.position,
            8.0 * f32::EPSILON,
            4.0
        ));
        assert!(near(
            back.linear_velocity,
            before.linear_velocity,
            8.0 * f32::EPSILON,
            4.0
        ));
        assert_eq!(back.angular_velocity, before.angular_velocity);
    }

    #[test]
    fn body_state_is_the_origin_and_comes_back_as_it_was_set() {
        let mut world = world();
        let body = world.create_body(&BodyDesc::default()).expect("valid");
        let off_centre = ShapeDesc {
            local_position: v(0.0, 0.5, 0.0),
            ..sphere(0.25)
        };
        world.create_shape(body, &off_centre).expect("valid");
        // A quarter turn about Z takes the body's Y to the world's -X.
        let quarter = Quat {
            x: 0.0,
            y: 0.0,
            z: core::f32::consts::FRAC_1_SQRT_2,
            w: core::f32::consts::FRAC_1_SQRT_2,
        };
        let state = BodyState {
            position: v(4.0, 5.0, 6.0),
            rotation: quarter,
            linear_velocity: v(1.0, 2.0, 3.0),
            angular_velocity: v(0.25, 0.5, 0.75),
            asleep: true,
        };
        world
            .set_body_state(body, &state, WakeMode::Wake)
            .expect("valid");
        assert!(near(
            world.hot[0].position,
            v(3.5, 5.0, 6.0),
            4.0 * f32::EPSILON,
            8.0
        ));
        let got = world.body_state(body).expect("alive");
        assert!(near(got.position, state.position, 4.0 * f32::EPSILON, 8.0));
        assert_eq!(got.linear_velocity, state.linear_velocity);
        assert_eq!(got.angular_velocity, state.angular_velocity);
        // The flag is the mode's, not the argument's.
        assert!(!got.asleep);

        let before = world.state_hash().expect("hash");
        for number in BAD_NUMBERS {
            for field in 0..11 {
                let mut bad = state;
                match field {
                    0 => bad.position.x = number,
                    1 => bad.position.y = number,
                    2 => bad.position.z = number,
                    3 => bad.rotation.x = number,
                    4 => bad.rotation.w = number,
                    5 => bad.linear_velocity.x = number,
                    6 => bad.linear_velocity.y = number,
                    7 => bad.linear_velocity.z = number,
                    8 => bad.angular_velocity.x = number,
                    9 => bad.angular_velocity.y = number,
                    _ => bad.angular_velocity.z = number,
                }
                for mode in [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto] {
                    assert_eq!(
                        world.set_body_state(body, &bad, mode),
                        Err(PhysError::InvalidArgument)
                    );
                }
            }
        }
        let mut no_rotation = state;
        no_rotation.rotation = Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        };
        assert_eq!(
            world.set_body_state(body, &no_rotation, WakeMode::Wake),
            Err(PhysError::InvalidArgument)
        );
        assert_eq!(world.state_hash(), Ok(before));

        // An origin so far out that the centre of mass would be beyond f32: the shape is
        // 3e38 m up the body's Y, and the origin 3e38 m up the world's.
        let long = world.create_body(&BodyDesc::default()).expect("valid");
        let far_part = ShapeDesc {
            local_position: v(0.0, 3.0e38, 0.0),
            ..sphere(0.25)
        };
        world.create_shape(long, &far_part).expect("finite");
        let before = world.state_hash().expect("hash");
        let far = BodyState {
            position: v(0.0, 3.0e38, 0.0),
            rotation: Quat::IDENTITY,
            ..state
        };
        assert_eq!(
            world.set_body_state(long, &far, WakeMode::Wake),
            Err(PhysError::InvalidArgument)
        );
        assert_eq!(world.state_hash(), Ok(before));

        // With no shape the origin is the stored position, to the bit, zeros included.
        let bare = world.create_body(&BodyDesc::default()).expect("valid");
        let odd = BodyState {
            position: v(-0.0, 0.1, 1.0e-30),
            rotation: Quat::IDENTITY,
            linear_velocity: v(-0.0, 0.0, 7.0),
            angular_velocity: Vec3::ZERO,
            asleep: false,
        };
        world
            .set_body_state(bare, &odd, WakeMode::Keep)
            .expect("valid");
        let got = world.body_state(bare).expect("alive");
        assert_eq!(got.position.x.to_bits(), (-0.0f32).to_bits());
        assert_eq!(got.position, odd.position);
        assert_eq!(got.linear_velocity.x.to_bits(), (-0.0f32).to_bits());
    }

    #[test]
    fn the_world_bound_is_a_cube_with_its_faces() {
        let next = WORKING_RANGE.next_up();
        assert_eq!(f64::from(next), 4_000.000_244_140_625);
        for axis in 0..3 {
            for sign in [1.0f32, -1.0] {
                let at = |x: f32| {
                    let mut place = v(3999.0, -3999.0, 3999.0);
                    match axis {
                        0 => place.x = sign * x,
                        1 => place.y = sign * x,
                        _ => place.z = sign * x,
                    }
                    place
                };
                for inside in [0.0, 1.0, WORKING_RANGE.next_down(), WORKING_RANGE] {
                    assert!(is_in_range(at(inside)));
                }
                for outside in [next, 4001.0, 1.0e30, f32::MAX, f32::INFINITY, f32::NAN] {
                    assert!(!is_in_range(at(outside)));
                }
            }
        }
        // A corner is 6,928 m from the origin and inside: it is not a ball.
        assert!(is_in_range(v(4000.0, -4000.0, 4000.0)));
    }

    #[test]
    fn commands_refuse_a_place_outside_and_a_body_that_leaves_is_only_counted() {
        for body_type in [BodyType::Static, BodyType::Kinematic, BodyType::Dynamic] {
            let mut world = world();
            let on_the_face = BodyDesc {
                body_type,
                position: v(4000.0, 0.0, -4000.0),
                ..BodyDesc::default()
            };
            let body = world.create_body(&on_the_face).expect("inside");
            let before = world.state_hash().expect("hash");
            for x in [WORKING_RANGE.next_up(), -5000.0, f32::MAX] {
                let place = v(x, 0.0, 0.0);
                let desc = BodyDesc {
                    position: place,
                    ..on_the_face
                };
                assert_eq!(world.create_body(&desc), Err(PhysError::InvalidArgument));
                let mut state = world.body_state(body).expect("alive");
                state.position = place;
                for mode in [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto] {
                    assert_eq!(
                        world.set_body_state(body, &state, mode),
                        Err(PhysError::InvalidArgument)
                    );
                }
            }
            assert_eq!(world.state_hash(), Ok(before));
            assert_eq!(world.hot.len(), 1);
            assert_eq!(world.out_of_range_bodies(), 0);
        }

        // Over several speeds: the tick in which a body passes the face counts it, the
        // body flies on, and nothing else about it changes. Disabled, it still counts;
        // destroyed, it does not.
        for speed in [60.0f32, 600.0, 1.0e30] {
            let mut world = world();
            let body = world
                .create_body(&BodyDesc {
                    body_type: BodyType::Kinematic,
                    position: v(3998.5, 0.0, 0.0),
                    linear_velocity: v(speed, 0.0, 0.0),
                    ..BodyDesc::default()
                })
                .expect("inside");
            for tick in 0..6 {
                let report = world.step().expect("a tick");
                let x = world.body_state(body).expect("alive").position.x;
                let gone = x > 4000.0;
                assert_eq!(gone, speed > 100.0 || tick > 0, "{speed}: {x} m");
                assert_eq!(report.out_of_range_bodies, u32::from(gone));
                assert_eq!(world.out_of_range_bodies(), u32::from(gone));
            }
            let state = world.body_state(body).expect("alive");
            assert_eq!(state.linear_velocity, v(speed, 0.0, 0.0));
            assert!(!state.asleep && world.hot[0].enabled());
            assert!(state.position.x > 4000.0);
            // Where it is, it cannot be put.
            assert_eq!(
                world.set_body_state(body, &state, WakeMode::Keep),
                Err(PhysError::InvalidArgument)
            );
            world.set_enabled(body, false).expect("alive");
            assert_eq!(world.step().expect("a tick").out_of_range_bodies, 1);
            world.destroy_body(body).expect("alive");
            assert_eq!(world.out_of_range_bodies(), 0);
        }
    }

    #[test]
    fn the_bound_is_on_the_centre_of_mass() {
        // A ball `arm` metres along the body's X. The origin may be outside while the
        // centre is inside, and the other way round.
        for arm in [-40.0f32, 40.0] {
            let mut world = world();
            let body = world.create_body(&BodyDesc::default()).expect("inside");
            let part = ShapeDesc {
                local_position: v(arm, 0.0, 0.0),
                ..sphere(1.0)
            };
            let shape = world.create_shape(body, &part).expect("valid");
            for (origin_x, taken) in [
                (4000.0 - arm, true),
                (4001.0 - arm, false),
                (-4000.0 - arm, true),
                (-4001.0 - arm, false),
            ] {
                let mut state = world.body_state(body).expect("alive");
                state.position = v(origin_x, 0.0, 0.0);
                let result = world.set_body_state(body, &state, WakeMode::Wake);
                assert_eq!(result.is_ok(), taken, "arm {arm}, origin {origin_x}");
                assert_eq!(world.out_of_range_bodies(), 0);
            }
            // Without the shape the centre is the origin again. The command is not
            // refused, and a body that is outside then is counted.
            let outside = world.body_state(body).expect("alive").position.x.abs() > 4000.0;
            assert_eq!(outside, arm > 0.0);
            world.destroy_shape(shape).expect("alive");
            assert_eq!(world.out_of_range_bodies(), u32::from(outside));
        }
    }

    #[test]
    fn the_wake_mode_decides_the_sleep_flag() {
        let mut world = world();
        let body = world.create_body(&BodyDesc::default()).expect("valid");
        world.create_shape(body, &sphere(0.5)).expect("valid");
        let rest = world.body_state(body).expect("alive");
        let moved = |shift: f32| BodyState {
            position: rest.position + v(shift, 0.0, 0.0),
            ..rest
        };
        let pushed = |speed: f32| BodyState {
            linear_velocity: v(0.0, speed, 0.0),
            ..rest
        };
        let spun = |spin: f32| BodyState {
            angular_velocity: v(0.0, 0.0, spin),
            ..rest
        };
        // (the new state, whether it is far from the old one)
        let cases = [
            (rest, false),
            (moved(0.1 * LINEAR_SLOP), false),
            (moved(10.0 * LINEAR_SLOP), true),
            (pushed(0.1 * SLEEP_SPEED), false),
            (pushed(10.0 * SLEEP_SPEED), true),
            // The sphere's radius is 0.5 m: a spin of w moves its surface at 0.5 w.
            (spun(0.1 * SLEEP_SPEED / 0.5), false),
            (spun(10.0 * SLEEP_SPEED / 0.5), true),
        ];
        for (state, far) in cases {
            for asleep in [false, true] {
                for (mode, want) in [
                    (WakeMode::Wake, false),
                    (WakeMode::Keep, asleep),
                    (WakeMode::Auto, asleep && !far),
                ] {
                    world
                        .set_body_state(body, &rest, WakeMode::Wake)
                        .expect("valid");
                    world.set_asleep(body, asleep).expect("alive");
                    // What the argument says about sleep is not read.
                    let given = BodyState {
                        asleep: !asleep,
                        ..state
                    };
                    world.set_body_state(body, &given, mode).expect("valid");
                    let got = world.body_state(body).expect("alive");
                    assert_eq!(got.asleep, want, "{mode:?}, asleep {asleep}, far {far}");
                    assert_eq!(got.linear_velocity, state.linear_velocity);
                    assert_eq!(got.angular_velocity, state.angular_velocity);
                }
            }
        }
        // A body with no shape has no size: a spin alone does not count for it.
        let bare = world.create_body(&BodyDesc::default()).expect("valid");
        world.set_asleep(bare, true).expect("alive");
        let rest = world.body_state(bare).expect("alive");
        let spin = BodyState {
            angular_velocity: v(0.0, 0.0, 100.0),
            ..rest
        };
        world
            .set_body_state(bare, &spin, WakeMode::Auto)
            .expect("valid");
        assert!(world.body_state(bare).expect("alive").asleep);
        assert_eq!(world.reach(bare.index() as usize), Some(0.0));
        assert_eq!(world.reach(body.index() as usize), Some(0.5));
    }

    /// A dynamic body with a sphere of 1 m radius and mass `m`, at rest at `(0, 10, 0)`.
    fn ball(world: &mut World) -> (BodyHandle, f32) {
        let body = world
            .create_body(&BodyDesc {
                position: v(0.0, 10.0, 0.0),
                ..BodyDesc::default()
            })
            .expect("valid");
        world.create_shape(body, &sphere(1.0)).expect("valid");
        let mass = world.body_mass_properties(body).expect("alive").mass;
        (body, mass)
    }

    #[test]
    fn an_impulse_changes_the_velocities_by_the_rule() {
        // dv = P / m; dw = I^-1 (r x P), I = 2/5 m r^2 for the sphere. Over several
        // impulses and points.
        for (impulse, arm) in [
            (v(100.0, 0.0, 0.0), v(0.0, 0.0, 0.0)),
            (v(0.0, 250.0, 0.0), v(1.0, 0.0, 0.0)),
            (v(30.0, -40.0, 50.0), v(0.5, -0.25, 0.75)),
        ] {
            let mut world = world();
            let (body, mass) = ball(&mut world);
            let center = world.hot[0].position;
            world
                .apply_impulse(body, impulse, center + arm)
                .expect("valid");
            let state = world.body_state(body).expect("alive");
            let dv = impulse.scale(1.0 / mass);
            let dw = arm.cross(impulse).scale(1.0 / (0.4 * mass));
            assert!(near(state.linear_velocity, dv, 1.0e-6, dv.length()));
            assert!(near(
                state.angular_velocity,
                dw,
                1.0e-5,
                dw.length() + 1.0e-30
            ));
            assert_eq!(state.position, v(0.0, 10.0, 0.0));
        }
    }

    #[test]
    fn a_force_acts_for_one_tick_and_a_torque_turns() {
        let mut world = World::new(&WorldConfig {
            gravity: Vec3::ZERO,
            ..config(4, 4, 0)
        })
        .expect("a world");
        let (body, mass) = ball(&mut world);
        let center = world.hot[0].position;
        // 1 s of ticks at 60 Hz with a force of m * 3 m/s^2 along X: v = 3 m/s.
        let force = v(3.0 * mass, 0.0, 0.0);
        assert_eq!(center, v(0.0, 10.0, 0.0));
        for _ in 0..60 {
            // Through the centre of mass as it is now: no torque.
            let now = world.hot[0].position;
            world.apply_force(body, force, now).expect("valid");
            world.step().expect("a tick");
        }
        let state = world.body_state(body).expect("alive");
        assert!(
            (state.linear_velocity.x - 3.0).abs() <= 1.0e-4,
            "{}",
            state.linear_velocity.x
        );
        assert!(state.angular_velocity.length() <= 1.0e-6);
        // The sums are gone: without a new force the velocity stays.
        assert_eq!(world.cold[0].force, Vec3::ZERO);
        world.step().expect("a tick");
        assert_eq!(
            world.body_state(body).expect("alive").linear_velocity,
            state.linear_velocity
        );

        // A torque of I * 2 rad/s^2 about Z for one tick: w_z = 2 / 60.
        let inertia = 0.4 * mass;
        world
            .apply_torque(body, v(0.0, 0.0, 2.0 * inertia))
            .expect("valid");
        assert_eq!(world.cold[0].torque, v(0.0, 0.0, 2.0 * inertia));
        world.step().expect("a tick");
        let spin = world.body_state(body).expect("alive").angular_velocity;
        assert!((spin.z - 2.0 / 60.0).abs() <= 1.0e-6, "{}", spin.z);
        // A force off the centre leaves the torque r x F in the sum.
        let now = world.hot[0].position;
        world
            .apply_force(body, v(0.0, 8.0, 0.0), now + v(0.5, 0.0, 0.0))
            .expect("valid");
        assert!(near(world.cold[0].torque, v(0.0, 0.0, 4.0), 1.0e-5, 4.0));
        assert_eq!(world.cold[0].force, v(0.0, 8.0, 0.0));
    }

    #[test]
    fn pushes_check_their_numbers_wake_a_sleeper_and_skip_what_takes_none() {
        let mut world = world();
        let (body, _) = ball(&mut world);
        let p = v(0.0, 10.0, 0.0);
        let before = world.state_hash().expect("hash");
        for number in BAD_NUMBERS {
            for axis in 0..3 {
                let mut bad = v(1.0, 2.0, 3.0);
                match axis {
                    0 => bad.x = number,
                    1 => bad.y = number,
                    _ => bad.z = number,
                }
                assert_eq!(
                    world.apply_force(body, bad, p),
                    Err(PhysError::InvalidArgument)
                );
                assert_eq!(
                    world.apply_force(body, p, bad),
                    Err(PhysError::InvalidArgument)
                );
                assert_eq!(
                    world.apply_impulse(body, bad, p),
                    Err(PhysError::InvalidArgument)
                );
                assert_eq!(
                    world.apply_impulse(body, p, bad),
                    Err(PhysError::InvalidArgument)
                );
                assert_eq!(
                    world.apply_torque(body, bad),
                    Err(PhysError::InvalidArgument)
                );
            }
        }
        // Finite numbers whose sum or result is beyond f32.
        let huge = v(f32::MAX, 0.0, 0.0);
        world.apply_force(body, huge, p).expect("finite");
        assert_eq!(
            world.apply_force(body, huge, p),
            Err(PhysError::InvalidArgument)
        );
        world.cold[0].force = Vec3::ZERO;
        assert_eq!(
            world.apply_force(body, huge, p + v(0.0, 9.0, 0.0)),
            Err(PhysError::InvalidArgument)
        );
        world.apply_torque(body, huge).expect("finite");
        assert_eq!(
            world.apply_torque(body, huge),
            Err(PhysError::InvalidArgument)
        );
        world.cold[0].torque = Vec3::ZERO;
        assert_eq!(world.state_hash(), Ok(before));

        // A sleeping dynamic body wakes at once, exactly as if it had been woken first.
        let mut twin = World::new(&config(8, 16, 4)).expect("a world");
        let (twin_body, _) = ball(&mut twin);
        world.set_asleep(body, true).expect("alive");
        world
            .apply_impulse(body, v(5.0, 0.0, 0.0), p)
            .expect("valid");
        assert!(!world.body_state(body).expect("alive").asleep);
        twin.apply_impulse(twin_body, v(5.0, 0.0, 0.0), p)
            .expect("valid");
        assert_eq!(world.state_hash(), twin.state_hash());

        // Static, kinematic and disabled bodies take nothing: Ok, and no bit changes.
        let ground = world
            .create_body(&BodyDesc {
                body_type: BodyType::Static,
                ..BodyDesc::default()
            })
            .expect("valid");
        let lift = world
            .create_body(&BodyDesc {
                body_type: BodyType::Kinematic,
                ..BodyDesc::default()
            })
            .expect("valid");
        let (off, _) = ball(&mut world);
        world.set_enabled(off, false).expect("alive");
        world.set_asleep(off, true).expect("alive");
        let before = world.state_hash().expect("hash");
        for target in [ground, lift, off] {
            world
                .apply_force(target, v(1.0, 2.0, 3.0), p)
                .expect("ignored");
            world
                .apply_impulse(target, v(1.0, 2.0, 3.0), p)
                .expect("ignored");
            world
                .apply_torque(target, v(1.0, 2.0, 3.0))
                .expect("ignored");
            // The arguments are still checked.
            assert_eq!(
                world.apply_torque(target, v(f32::NAN, 0.0, 0.0)),
                Err(PhysError::InvalidArgument)
            );
        }
        assert_eq!(world.state_hash(), Ok(before));
        assert!(world.body_state(off).expect("alive").asleep);
        // A dynamic body with no shape has no mass: the call is refused by name and the
        // body does not move (D-039; it returned `Ok` before. The whole rule is in
        // `a_push_on_a_dynamic_body_with_no_mass_is_refused_and_stores_nothing`).
        let bare = world.create_body(&BodyDesc::default()).expect("valid");
        assert_eq!(
            world.apply_impulse(bare, v(1.0, 2.0, 3.0), p),
            Err(PhysError::Unsupported)
        );
        assert_eq!(
            world.body_state(bare).expect("alive").linear_velocity,
            Vec3::ZERO
        );
    }

    #[test]
    fn a_push_on_a_dynamic_body_with_no_mass_is_refused_and_stores_nothing() {
        // The gate review's finding M3 and the user's decision of 2026-12-13
        // (`docs/DECISIONS.md` D-039): a dynamic body with no shape has no mass, so a
        // force, a torque or an impulse cannot act on it, and the call says so instead of
        // `Ok`. Over several pushes, awake and asleep.
        let refused = Err(PhysError::Unsupported);
        let bad = v(f32::NAN, 0.0, 0.0);
        for (push, point) in [
            (v(1.0, 2.0, 3.0), v(0.0, 0.0, 0.0)),
            (v(-250.0, 0.0, 0.5), v(0.5, -1.0, 2.0)),
            (v(0.0, 1.0e6, 0.0), v(-3.0, 0.25, 0.0)),
        ] {
            for asleep in [false, true] {
                let mut world = world();
                let bare = world
                    .create_body(&BodyDesc {
                        position: v(0.0, 10.0, 0.0),
                        ..BodyDesc::default()
                    })
                    .expect("valid");
                world.set_asleep(bare, asleep).expect("alive");
                let before = world.state_hash().expect("hash");
                assert_eq!(world.apply_force(bare, push, point), refused);
                assert_eq!(world.apply_impulse(bare, push, point), refused);
                assert_eq!(world.apply_torque(bare, push), refused);
                // Nothing is stored, the body is not woken, and no bit of the state changes.
                assert_eq!(world.state_hash(), Ok(before));
                assert_eq!(world.cold[0].force, Vec3::ZERO);
                assert_eq!(world.cold[0].torque, Vec3::ZERO);
                assert_eq!(world.body_state(bare).expect("alive").asleep, asleep);
                // A bad number is still the first thing reported.
                assert_eq!(
                    world.apply_force(bare, bad, point),
                    Err(PhysError::InvalidArgument)
                );
                assert_eq!(
                    world.apply_impulse(bare, push, bad),
                    Err(PhysError::InvalidArgument)
                );
                assert_eq!(
                    world.apply_torque(bare, bad),
                    Err(PhysError::InvalidArgument)
                );

                // With a shape the body has a mass, takes the same calls and wakes.
                let shape = world.create_shape(bare, &sphere(1.0)).expect("valid");
                world.apply_force(bare, push, point).expect("it has a mass");
                world
                    .apply_impulse(bare, push, point)
                    .expect("it has a mass");
                world.apply_torque(bare, push).expect("it has a mass");
                assert!(!world.body_state(bare).expect("alive").asleep);
                assert_ne!(world.cold[0].force, Vec3::ZERO);
                // Without its last shape it has no mass again.
                world.destroy_shape(shape).expect("alive");
                let before = world.state_hash().expect("hash");
                assert_eq!(world.apply_force(bare, push, point), refused);
                assert_eq!(world.apply_impulse(bare, push, point), refused);
                assert_eq!(world.apply_torque(bare, push), refused);
                assert_eq!(world.state_hash(), Ok(before));

                // A body that takes no pushes at all is ignored as before, with or without
                // a shape: disabled, kinematic or static (D-034, D-035).
                world.set_enabled(bare, false).expect("alive");
                let before = world.state_hash().expect("hash");
                world.apply_force(bare, push, point).expect("ignored");
                world.apply_impulse(bare, push, point).expect("ignored");
                world.apply_torque(bare, push).expect("ignored");
                assert_eq!(world.state_hash(), Ok(before));
                world.set_enabled(bare, true).expect("alive");
                for body_type in [BodyType::Kinematic, BodyType::Static] {
                    world
                        .set_body_type(bare, body_type)
                        .expect("no mass needed");
                    let before = world.state_hash().expect("hash");
                    world.apply_force(bare, push, point).expect("ignored");
                    world.apply_impulse(bare, push, point).expect("ignored");
                    world.apply_torque(bare, push).expect("ignored");
                    assert_eq!(world.state_hash(), Ok(before));
                }
            }
        }
    }

    #[test]
    fn the_rule_for_a_push_looks_at_the_mass_the_body_has() {
        // The rule of D-039 is about the mass, not about the shapes: what a body with no
        // shape lacks is the inverse mass and the inverse inertia. An image may hold a
        // body whose mass does not fit its shapes (`NETCODE.md` 6: not judged), so both
        // cases are built here by writing the stored numbers.
        let refused = Err(PhysError::Unsupported);
        let p = v(0.0, 10.0, 0.0);
        for inverse_mass in [0.5f32, 2.0, 1.0e-3] {
            for impulse in [v(4.0, 0.0, 0.0), v(-1.0, 8.0, 2.0)] {
                // A body with no shape that has a mass takes the impulse at its centre:
                // dv = P / m, one product for each component, and no turn.
                let mut bare_world = World::new(&config(8, 16, 4)).expect("a world");
                let bare = bare_world
                    .create_body(&BodyDesc {
                        position: p,
                        ..BodyDesc::default()
                    })
                    .expect("valid");
                bare_world.hot[0].inverse_mass = inverse_mass;
                bare_world.apply_impulse(bare, impulse, p).expect("a mass");
                let state = bare_world.body_state(bare).expect("alive");
                assert_eq!(state.linear_velocity, impulse.scale(inverse_mass));
                assert_eq!(state.angular_velocity, Vec3::ZERO);

                // A body with a shape whose stored mass and inertia are zero takes none.
                let mut world = World::new(&config(8, 16, 4)).expect("a world");
                let (body, _) = ball(&mut world);
                world.hot[0].inverse_mass = 0.0;
                world.hot[0].inverse_inertia = Vec3::ZERO;
                let before = world.state_hash().expect("hash");
                assert_eq!(world.apply_force(body, impulse, p), refused);
                assert_eq!(world.apply_impulse(body, impulse, p), refused);
                assert_eq!(world.apply_torque(body, impulse), refused);
                assert_eq!(world.state_hash(), Ok(before));
            }
        }
    }

    #[test]
    fn a_hull_whose_asset_is_not_registered_is_asset_missing() {
        // D-038 f as the gate review recommends and D-039 records: the error names what
        // is missing. A bad number of the same call is reported first, as it is before the
        // lack of room.
        let hull = |asset: u64| ShapeDesc {
            kind: ShapeKind::Hull { asset },
            ..ShapeDesc::default()
        };
        for body_type in [BodyType::Dynamic, BodyType::Kinematic, BodyType::Static] {
            let mut world = world();
            world.register_hull(7, &cube_points(1.0)).expect("room");
            let body = world
                .create_body(&BodyDesc {
                    body_type,
                    ..BodyDesc::default()
                })
                .expect("valid");
            let before = world.state_hash().expect("hash");
            for asset in [0u64, 8, 77, u64::MAX] {
                assert_eq!(
                    world.create_shape(body, &hull(asset)),
                    Err(PhysError::AssetMissing),
                    "asset {asset}"
                );
                for change in [
                    (|d: &mut ShapeDesc| d.density = -1.0) as fn(&mut ShapeDesc),
                    |d| d.local_position.x = f32::NAN,
                    |d| d.local_rotation.w = 2.0,
                    |d| d.material.restitution = 1.25,
                ] {
                    let mut desc = hull(asset);
                    change(&mut desc);
                    assert_eq!(
                        world.create_shape(body, &desc),
                        Err(PhysError::InvalidArgument),
                        "{desc:?}"
                    );
                }
            }
            assert_eq!(world.state_hash(), Ok(before));
            assert!(world.shapes.is_empty());
            // The asset that is registered is taken.
            world.create_shape(body, &hull(7)).expect("registered");
        }
    }

    #[test]
    fn a_change_of_type_gives_and_takes_the_mass_and_keeps_the_origin() {
        let mut world = world();
        let body = world
            .create_body(&BodyDesc {
                body_type: BodyType::Kinematic,
                position: v(1.0, 2.0, 3.0),
                linear_velocity: v(1.0, 0.0, 0.0),
                angular_velocity: v(0.0, 0.0, 2.0),
                ..BodyDesc::default()
            })
            .expect("valid");
        let off_centre = ShapeDesc {
            local_position: v(0.0, 1.0, 0.0),
            ..sphere(0.5)
        };
        world.create_shape(body, &off_centre).expect("valid");
        // Kinematic: no mass, the stored position is the origin.
        assert_eq!(world.hot[0].inverse_mass, 0.0);
        assert_eq!(world.hot[0].position, v(1.0, 2.0, 3.0));
        assert_eq!(world.body_mass_properties(body).expect("alive").mass, 0.0);
        // The same type again: nothing.
        let before = world.state_hash().expect("hash");
        world
            .set_body_type(body, BodyType::Kinematic)
            .expect("alive");
        assert_eq!(world.state_hash(), Ok(before));

        // Dynamic: the mass of the sphere, the centre at (0, 1, 0) of the body, and the
        // velocity of that point: v + w x (0, 1, 0) = (1, 0, 0) + (-2, 0, 0).
        world
            .apply_force(body, v(1.0, 1.0, 1.0), Vec3::ZERO)
            .expect("ignored");
        world
            .set_body_type(body, BodyType::Dynamic)
            .expect("usable");
        let properties = world.body_mass_properties(body).expect("alive");
        assert!(properties.mass > 0.0);
        assert_eq!(properties.center, v(0.0, 1.0, 0.0));
        assert_eq!(world.hot[0].position, v(1.0, 3.0, 3.0));
        assert_eq!(world.hot[0].linear_velocity, v(-1.0, 0.0, 0.0));
        assert_eq!(world.hot[0].angular_velocity, v(0.0, 0.0, 2.0));
        assert_eq!(
            world.body_state(body).expect("alive").position,
            v(1.0, 2.0, 3.0)
        );
        assert_eq!(world.cold[0].force, Vec3::ZERO);

        // Static: no mass, no velocity, no pending force; the origin is where it was.
        world
            .apply_force(body, v(1.0, 1.0, 1.0), Vec3::ZERO)
            .expect("valid");
        world.set_asleep(body, true).expect("alive");
        world.set_body_type(body, BodyType::Static).expect("alive");
        let (hot, cold) = (world.hot[0], world.cold[0]);
        assert_eq!((hot.inverse_mass, hot.inverse_inertia), (0.0, Vec3::ZERO));
        assert_eq!(
            (hot.linear_velocity, hot.angular_velocity),
            (Vec3::ZERO, Vec3::ZERO)
        );
        assert_eq!(
            (cold.force, cold.torque, cold.center_of_mass),
            (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO)
        );
        assert_eq!(cold.principal_rotation, Quat::IDENTITY);
        assert_eq!(hot.position, v(1.0, 2.0, 3.0));
        // The sleep flag is the caller's.
        assert!(hot.asleep());
        assert_eq!(
            world.set_body_type(BodyHandle::NONE, BodyType::Static),
            Err(PhysError::InvalidHandle)
        );
    }

    /// A box with these full sizes, its centre at `at` in the body.
    fn block(size: Vec3, at: Vec3, density: f32) -> ShapeDesc {
        ShapeDesc {
            kind: ShapeKind::Box {
                half_extents: size.scale(0.5),
            },
            local_position: at,
            density,
            ..ShapeDesc::default()
        }
    }

    /// `|a - b| <= tolerance * |b|` for each of the three numbers.
    fn each_within(a: Vec3, b: Vec3, tolerance: f32) -> bool {
        [(a.x, b.x), (a.y, b.y), (a.z, b.z)]
            .iter()
            .all(|(a, b)| (a - b).abs() <= tolerance * b.abs())
    }

    /// The masses the tests of the set mass go through: the range of AT-05-04, and the
    /// 523.6 kg of the engine's default shape.
    const SET_MASSES: [f32; 6] = [0.01, 1.0, 4.0, 8.0, 523.6, 10_000.0];

    #[test]
    fn a_set_mass_weighs_a_box_by_the_closed_form_and_moves_nothing() {
        // PLAN section 6, rules 1 and 5, against the closed form of a box (`MATH.md` 4.1):
        // about its centre `I_x = m (b^2 + c^2) / 12`, whatever the density, and the centre
        // is where the box is. The first size with 4 kg is the body Unity 6000.3.9f1 was
        // measured with in the plan run: inertia (4.3333, 3.3333, 1.6667).
        let at = v(0.5, -0.25, 2.0);
        for size in [v(1.0, 2.0, 3.0), v(0.25, 0.5, 4.0), v(3.0, 2.0, 0.125)] {
            for kilograms in SET_MASSES {
                for density in [1.0f32, 1000.0, 7850.0] {
                    for at_creation in [false, true] {
                        let what = format!("{size:?}, {kilograms} kg, density {density}");
                        let mut world = world();
                        let body = world
                            .create_body(&BodyDesc {
                                mass: if at_creation {
                                    BodyMass::Total(kilograms)
                                } else {
                                    BodyMass::FromShapes
                                },
                                position: v(1.0, 2.0, 3.0),
                                linear_velocity: v(0.5, -1.0, 2.0),
                                angular_velocity: v(0.25, 3.0, -1.5),
                                ..BodyDesc::default()
                            })
                            .expect("valid");
                        world
                            .create_shape(body, &block(size, at, density))
                            .expect("valid");
                        world.set_asleep(body, true).expect("alive");
                        let before = (world.body_state(body), world.hot[0], world.shapes[0]);

                        world
                            .set_body_mass(body, BodyMass::Total(kilograms))
                            .expect("a mass");
                        // Nothing moved and nothing woke: the origin, the stored centre,
                        // the rotation, both velocities, the flags and the stored box.
                        let hot = world.hot[0];
                        assert_eq!(world.body_state(body), before.0, "{what}");
                        assert_eq!(
                            (hot.position, hot.orientation, hot.flags),
                            (before.1.position, before.1.orientation, before.1.flags),
                            "{what}"
                        );
                        assert_eq!(
                            (hot.linear_velocity, hot.angular_velocity),
                            (before.1.linear_velocity, before.1.angular_velocity),
                            "{what}"
                        );
                        assert!(hot.asleep(), "{what}");
                        assert_eq!(world.shapes[0], before.2, "{what}");

                        assert_eq!(world.cold[0].set_mass, kilograms);
                        let got = world.body_mass_properties(body).expect("alive");
                        assert!((got.mass - kilograms).abs() <= 1.0e-6 * kilograms, "{what}");
                        assert_eq!(got.center, at, "{what}");
                        let twelfth = kilograms / 12.0;
                        let mut want = [
                            twelfth * (size.y * size.y + size.z * size.z),
                            twelfth * (size.x * size.x + size.z * size.z),
                            twelfth * (size.x * size.x + size.y * size.y),
                        ];
                        want.sort_by(f32::total_cmp);
                        assert!(
                            each_within(
                                got.principal_moments,
                                v(want[0], want[1], want[2]),
                                1.0e-5
                            ),
                            "{what}: {:?}, expected {want:?}",
                            got.principal_moments
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_densities_only_share_a_set_mass_out() {
        // Rule 1 for a compound: two cubes of volumes 1 and 8 at x = -1 and x = 1. With one
        // density for both the centre is at (8 - 1) / 9 = 0.7778, where Unity 6000.3.9f1 has
        // it (PLAN section 6). With densities `d1` and `d2` it is at
        // (8 d2 - d1) / (8 d2 + d1), whatever the set mass. The moments are the shapes' own
        // times (the set mass / their mass).
        for (d1, d2) in [
            (1000.0f32, 1000.0f32),
            (1.0, 1.0),
            (250.0, 4000.0),
            (7850.0, 30.0),
        ] {
            for kilograms in SET_MASSES {
                let what = format!("densities {d1} and {d2}, {kilograms} kg");
                let mut world = world();
                let body = world.create_body(&BodyDesc::default()).expect("valid");
                let small = block(v(1.0, 1.0, 1.0), v(-1.0, 0.0, 0.0), d1);
                let large = block(v(2.0, 2.0, 2.0), v(1.0, 0.0, 0.0), d2);
                world.create_shape(body, &small).expect("valid");
                world.create_shape(body, &large).expect("valid");
                let own = world.body_mass_properties(body).expect("alive");

                world
                    .set_body_mass(body, BodyMass::Total(kilograms))
                    .expect("a mass");
                let set = world.body_mass_properties(body).expect("alive");
                assert!((set.mass - kilograms).abs() <= 1.0e-6 * kilograms, "{what}");
                // The same bits as from the shapes, and the place the formula gives.
                assert_eq!(set.center, own.center, "{what}");
                let x = (8.0 * d2 - d1) / (8.0 * d2 + d1);
                assert!((set.center.x - x).abs() <= 1.0e-6, "{what}");
                assert_eq!((set.center.y, set.center.z), (0.0, 0.0), "{what}");
                let factor = kilograms / own.mass;
                assert!(
                    each_within(
                        set.principal_moments,
                        own.principal_moments.scale(factor),
                        1.0e-5
                    ),
                    "{what}: {:?} is not {:?} times {factor}",
                    set.principal_moments,
                    own.principal_moments
                );
                // Back to the shapes: their own numbers again, to the bit.
                world
                    .set_body_mass(body, BodyMass::FromShapes)
                    .expect("alive");
                assert_eq!(world.body_mass_properties(body), Ok(own), "{what}");
                assert_eq!(world.cold[0].set_mass, 0.0);
            }
        }
    }

    #[test]
    fn a_set_mass_without_a_shape_is_at_the_origin_with_moments_of_one() {
        // Rules 2 and 6: the centre is the body's origin, each moment is 1 kg m^2, and a
        // push acts: `dv = P / m`, and `dw = r x P` because the moments are 1.
        let p = v(1.0, 2.0, 3.0);
        for kilograms in SET_MASSES {
            for at_creation in [false, true] {
                let mut world = world();
                let body = world
                    .create_body(&BodyDesc {
                        mass: if at_creation {
                            BodyMass::Total(kilograms)
                        } else {
                            BodyMass::FromShapes
                        },
                        position: p,
                        ..BodyDesc::default()
                    })
                    .expect("valid");
                if !at_creation {
                    // With neither a shape nor a set mass the push is refused (D-039).
                    assert_eq!(
                        world.apply_impulse(body, v(1.0, 0.0, 0.0), p),
                        Err(PhysError::Unsupported)
                    );
                    world
                        .set_body_mass(body, BodyMass::Total(kilograms))
                        .expect("a mass");
                }
                let (hot, cold) = (world.hot[0], world.cold[0]);
                assert_eq!(hot.inverse_mass, (1.0 / f64::from(kilograms)) as f32);
                assert_eq!(hot.inverse_inertia, v(1.0, 1.0, 1.0));
                assert_eq!(
                    (cold.center_of_mass, cold.principal_rotation),
                    (Vec3::ZERO, Quat::IDENTITY)
                );
                assert_eq!((hot.position, cold.set_mass), (p, kilograms));

                // At the centre: the velocity changes by P / m and nothing turns.
                let impulse = v(8.0, -2.0, 0.5);
                world.apply_impulse(body, impulse, p).expect("a mass");
                let state = world.body_state(body).expect("alive");
                assert_eq!(state.linear_velocity, impulse.scale(hot.inverse_mass));
                assert_eq!(state.angular_velocity, Vec3::ZERO);
                // Off the centre: r x P = (0, 0.5, 0) x (2, 0, 0) = (0, 0, -1).
                world
                    .apply_impulse(body, v(2.0, 0.0, 0.0), p + v(0.0, 0.5, 0.0))
                    .expect("a mass");
                let spin = world.body_state(body).expect("alive").angular_velocity;
                assert!(near(spin, v(0.0, 0.0, -1.0), 1.0e-6, 1.0), "{spin:?}");

                // Back to the shapes, of which there are none: no mass, and no push.
                world
                    .set_body_mass(body, BodyMass::FromShapes)
                    .expect("alive");
                assert!(has_no_mass(&world.hot[0]));
                assert_eq!(
                    world.apply_torque(body, v(1.0, 0.0, 0.0)),
                    Err(PhysError::Unsupported)
                );
            }
        }
    }

    #[test]
    fn a_mass_no_body_can_have_is_refused_and_changes_nothing() {
        // Rule 4: positive, finite, and with a finite inverse. 1e-39 kg is positive and
        // finite; its inverse is beyond `f32`. Nothing is clamped to a smallest mass.
        let bad = [
            0.0f32,
            -0.0,
            -1.0,
            -f32::MIN_POSITIVE,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            1.0e-39,
        ];
        let refused = Some(PhysError::InvalidArgument);
        for body_type in [BodyType::Dynamic, BodyType::Kinematic, BodyType::Static] {
            for with_shape in [false, true] {
                let mut world = world();
                let desc = BodyDesc {
                    body_type,
                    ..BodyDesc::default()
                };
                let body = world.create_body(&desc).expect("valid");
                if with_shape {
                    world.create_shape(body, &sphere(1.0)).expect("valid");
                }
                world
                    .set_body_mass(body, BodyMass::Total(3.0))
                    .expect("a mass");
                let before = world.state_hash().expect("hash");
                for kilograms in bad {
                    let mass = BodyMass::Total(kilograms);
                    let what = format!("{body_type:?}, shape {with_shape}, {kilograms} kg");
                    assert_eq!(world.set_body_mass(body, mass).err(), refused, "{what}");
                    assert_eq!(
                        world.create_body(&BodyDesc { mass, ..desc }).err(),
                        refused,
                        "{what}"
                    );
                }
                assert_eq!(world.state_hash(), Ok(before));
                assert_eq!(world.body_slots(), 1);
                // A handle that is dead is reported before a mass that is bad.
                for gone in [
                    BodyHandle::NONE,
                    BodyHandle::new(0, 2),
                    BodyHandle::new(1, 1),
                ] {
                    assert_eq!(
                        world.set_body_mass(gone, BodyMass::Total(f32::NAN)),
                        Err(PhysError::InvalidHandle)
                    );
                    assert_eq!(
                        world.set_body_mass(gone, BodyMass::FromShapes),
                        Err(PhysError::InvalidHandle)
                    );
                }
                assert_eq!(world.state_hash(), Ok(before));
            }
        }

        // The ends of what is taken. The inverse of 2^-128 kg is 2^128, the first number
        // beyond `f32`; the next mass above it has a finite inverse and is taken.
        let (too_small, smallest) = (f32::from_bits(1 << 21), f32::from_bits((1 << 21) + 1));
        assert!(!is_settable_mass(too_small) && is_settable_mass(smallest));
        let mut world = world();
        let body = world.create_body(&BodyDesc::default()).expect("valid");
        assert_eq!(
            world.set_body_mass(body, BodyMass::Total(too_small)),
            Err(PhysError::InvalidArgument)
        );
        for kilograms in [smallest, f32::MIN_POSITIVE, f32::MAX] {
            world
                .set_body_mass(body, BodyMass::Total(kilograms))
                .expect("a mass with a finite inverse");
            let inverse_mass = world.hot[0].inverse_mass;
            assert!(
                inverse_mass > 0.0 && inverse_mass.is_finite(),
                "{kilograms}"
            );
        }
        // A poisoned world takes no mass.
        world.poisoned = true;
        assert_eq!(
            world.set_body_mass(body, BodyMass::Total(1.0)),
            Err(PhysError::WorldPoisoned)
        );
    }

    #[test]
    fn a_set_mass_stays_through_shapes_and_types_and_ends_with_its_body() {
        // Rule 3: the choice stays when shapes come and go and while the body is static or
        // kinematic. A body that is not dynamic has no mass, and keeps the choice.
        for kilograms in SET_MASSES {
            let mut world = world();
            let body = world
                .create_body(&BodyDesc {
                    body_type: BodyType::Static,
                    ..BodyDesc::default()
                })
                .expect("valid");
            let first = world
                .create_shape(body, &block(v(1.0, 2.0, 3.0), v(0.5, 0.0, 0.0), 1000.0))
                .expect("valid");
            let unset = world.state_hash().expect("hash");
            world
                .set_body_mass(body, BodyMass::Total(kilograms))
                .expect("a mass");
            // Only the choice changed, and the hash says so.
            assert_ne!(world.state_hash(), Ok(unset));
            assert_eq!(world.cold[0].set_mass, kilograms);
            assert!(has_no_mass(&world.hot[0]));

            let weighs = |world: &World| {
                let mass = world.body_mass_properties(body).expect("alive").mass;
                (mass - kilograms).abs() <= 1.0e-6 * kilograms
            };
            for body_type in [BodyType::Kinematic, BodyType::Dynamic] {
                world.set_body_type(body, body_type).expect("usable");
                assert_eq!(
                    has_no_mass(&world.hot[0]),
                    body_type != BodyType::Dynamic,
                    "{body_type:?}"
                );
            }
            assert!(weighs(&world));
            // Another shape, of another density, and the first one gone: the set mass.
            let second = world
                .create_shape(
                    body,
                    &ShapeDesc {
                        density: 7850.0,
                        ..sphere(0.75)
                    },
                )
                .expect("valid");
            assert!(weighs(&world));
            world.destroy_shape(first).expect("alive");
            assert!(weighs(&world));
            // The last shape gone: the rule for no shape.
            world.destroy_shape(second).expect("alive");
            assert!(weighs(&world));
            assert_eq!(world.hot[0].inverse_inertia, v(1.0, 1.0, 1.0));
            assert_eq!(world.cold[0].center_of_mass, Vec3::ZERO);
            assert_eq!(world.cold[0].set_mass, kilograms);

            // The slot of a destroyed body does not hand the choice on.
            world.destroy_body(body).expect("alive");
            let next = world.create_body(&BodyDesc::default()).expect("valid");
            assert_eq!(next.index(), body.index());
            assert_eq!(world.cold[0].set_mass, 0.0);
            assert!(has_no_mass(&world.hot[0]));
        }
    }

    #[test]
    fn the_small_setters_check_and_store() {
        let mut world = world();
        let (body, _) = ball(&mut world);
        let shape = ShapeHandle::new(0, 1);
        world.set_gravity_scale(body, -3.5).expect("finite");
        world.set_damping(body, 0.25, 0.0).expect("valid");
        world.set_enabled(body, false).expect("alive");
        world.set_asleep(body, true).expect("alive");
        let material = Material {
            static_friction: 0.75,
            kinetic_friction: 0.5,
            restitution: 1.0,
        };
        world.set_shape_material(shape, &material).expect("valid");
        let (hot, cold, record) = (world.hot[0], world.cold[0], world.shapes[0]);
        assert_eq!(
            (
                cold.gravity_scale,
                cold.linear_damping,
                cold.angular_damping
            ),
            (-3.5, 0.25, 0.0)
        );
        assert!(!hot.enabled() && hot.asleep());
        assert_eq!(
            (
                record.static_friction,
                record.kinetic_friction,
                record.restitution
            ),
            (0.75, 0.5, 1.0)
        );
        // Enabling does not wake.
        world.set_enabled(body, true).expect("alive");
        assert!(world.hot[0].asleep() && world.hot[0].enabled());

        let before = world.state_hash().expect("hash");
        for number in BAD_NUMBERS.into_iter().chain([-0.5]) {
            if !number.is_finite() {
                assert_eq!(
                    world.set_gravity_scale(body, number),
                    Err(PhysError::InvalidArgument)
                );
            }
            assert_eq!(
                world.set_damping(body, number, 0.0),
                Err(PhysError::InvalidArgument)
            );
            assert_eq!(
                world.set_damping(body, 0.0, number),
                Err(PhysError::InvalidArgument)
            );
            for field in 0..3 {
                let mut bad = material;
                match field {
                    0 => bad.static_friction = number,
                    1 => bad.kinetic_friction = number,
                    _ => bad.restitution = number,
                }
                assert_eq!(
                    world.set_shape_material(shape, &bad),
                    Err(PhysError::InvalidArgument)
                );
            }
        }
        assert_eq!(world.state_hash(), Ok(before));
        let dead = ShapeHandle::new(0, 2);
        assert_eq!(
            world.set_shape_material(dead, &material),
            Err(PhysError::InvalidHandle)
        );
        assert_eq!(
            world.set_shape_material(ShapeHandle::NONE, &material),
            Err(PhysError::InvalidHandle)
        );
        assert_eq!(
            world.set_gravity_scale(BodyHandle::NONE, 1.0),
            Err(PhysError::InvalidHandle)
        );
        assert_eq!(
            world.set_damping(BodyHandle::NONE, 0.0, 0.0),
            Err(PhysError::InvalidHandle)
        );
        assert_eq!(
            world.set_enabled(BodyHandle::NONE, true),
            Err(PhysError::InvalidHandle)
        );
    }

    #[test]
    fn a_step_is_semi_implicit_free_fall_for_what_is_simulated() {
        // After n substeps from rest: v = n h g and y = y0 + h^2 g n (n + 1) / 2
        // (MATH.md 3.1), for several rates and substep counts.
        for (tick_nanos, substeps, ticks) in [
            (16_666_667u64, 4u32, 60u32),
            (8_333_333, 1, 120),
            (33_333_333, 8, 30),
        ] {
            let mut world = World::new(&WorldConfig {
                tick_nanos,
                substeps,
                ..config(8, 8, 0)
            })
            .expect("a world");
            let (falling, _) = ball(&mut world);
            let (asleep, _) = ball(&mut world);
            let (disabled, _) = ball(&mut world);
            let fixed = world
                .create_body(&BodyDesc {
                    body_type: BodyType::Static,
                    position: v(0.0, 10.0, 0.0),
                    ..BodyDesc::default()
                })
                .expect("valid");
            let moving = world
                .create_body(&BodyDesc {
                    body_type: BodyType::Kinematic,
                    position: v(0.0, 10.0, 0.0),
                    linear_velocity: v(2.0, 0.0, 0.0),
                    ..BodyDesc::default()
                })
                .expect("valid");
            world.set_asleep(asleep, true).expect("alive");
            world.set_enabled(disabled, false).expect("alive");
            for tick in 0..ticks {
                let report = world.step().expect("a tick");
                assert_eq!(
                    (
                        report.awake_bodies,
                        report.retired_slots,
                        report.out_of_range_bodies
                    ),
                    (2, 0, 0)
                );
                // The falling ball starts where the sleeping one is: one candidate pair,
                // and none when it has fallen metres away. The disabled ball and the two
                // bodies with no shape are in none. It has no effect on the motion.
                assert!(report.pairs <= 1);
                if tick == 0 {
                    assert_eq!(report.pairs, 1);
                }
                if tick + 1 == ticks {
                    assert_eq!(report.pairs, 0);
                }
                assert_eq!(world.tick(), u64::from(tick) + 1);
            }
            let h = f64::from(world.substep_seconds());
            let n = f64::from(ticks * substeps);
            let state = world.body_state(falling).expect("alive");
            let g = f64::from(-9.81f32);
            let speed = g * h * n;
            let height = 10.0 + g * h * h * n * (n + 1.0) / 2.0;
            // Each substep rounds the velocity and the height once, by at most half an
            // f32 gap of a number below 16: 4.8e-7. Over n <= 240 substeps that is at most
            // 1.2e-4 in the velocity, and the same again in the height through it.
            assert!((f64::from(state.linear_velocity.y) - speed).abs() <= 1.2e-4);
            assert!((f64::from(state.position.y) - height).abs() <= 2.4e-4);
            for still in [asleep, disabled, fixed] {
                let state = world.body_state(still).expect("alive");
                assert_eq!(state.position, v(0.0, 10.0, 0.0));
                assert_eq!(state.linear_velocity, Vec3::ZERO);
            }
            // The kinematic body goes where its velocity says; gravity is not its.
            let state = world.body_state(moving).expect("alive");
            assert!((f64::from(state.position.x) - 2.0 * h * n).abs() <= 3.0e-5);
            assert_eq!(state.position.y, 10.0);
            assert_eq!(state.linear_velocity, v(2.0, 0.0, 0.0));
        }
    }

    #[test]
    fn the_sums_of_every_body_are_cleared_at_the_end_of_the_tick() {
        let mut world = world();
        let (parked, _) = ball(&mut world);
        let (twin, _) = ball(&mut world);
        let p = v(0.0, 10.0, 0.0);
        world
            .apply_force(parked, v(500.0, 0.0, 0.0), p)
            .expect("valid");
        world
            .apply_torque(parked, v(0.0, 70.0, 0.0))
            .expect("valid");
        world.set_asleep(parked, true).expect("alive");
        world.set_asleep(twin, true).expect("alive");
        assert_ne!(world.cold[0].force, Vec3::ZERO);
        world.step().expect("a tick");
        // The force never acted, and nothing of it is left.
        assert_eq!(world.cold[0].force, Vec3::ZERO);
        assert_eq!(world.cold[0].torque, Vec3::ZERO);
        assert_eq!(world.hot[0], world.hot[1]);
        world.set_asleep(parked, false).expect("alive");
        world.set_asleep(twin, false).expect("alive");
        world.step().expect("a tick");
        assert_eq!(world.hot[0], world.hot[1]);
    }

    #[test]
    fn the_tick_counter_does_not_wrap() {
        let mut world = world();
        ball(&mut world);
        world.tick = u64::MAX - 1;
        world.step().expect("the last tick");
        assert_eq!(world.tick(), u64::MAX);
        let before = world.state_hash().expect("hash");
        assert_eq!(world.step(), Err(PhysError::Unsupported));
        assert_eq!(world.state_hash(), Ok(before));
        assert_eq!(world.tick(), u64::MAX);
    }

    #[test]
    fn a_non_finite_state_poisons_the_world_until_it_is_restored() {
        let mut world = world();
        let (body, _) = ball(&mut world);
        let shape = ShapeHandle::new(0, 1);
        let mut saved = crate::RollbackSnapshot::new();
        world.save_rollback(&mut saved).expect("usable");
        let hash = world.state_hash().expect("usable");
        // A velocity at the edge of f32 and a gravity scale that takes it over.
        world.hot[0].linear_velocity = v(0.0, -f32::MAX, 0.0);
        world.cold[0].gravity_scale = f32::MAX;
        assert_eq!(world.step(), Err(PhysError::NonFinite));
        assert_eq!(world.tick(), 0);
        // Everything that changes or hashes the world is refused.
        let p = v(0.0, 10.0, 0.0);
        let poisoned = Err(PhysError::WorldPoisoned);
        assert_eq!(world.step(), Err(PhysError::WorldPoisoned));
        assert_eq!(world.state_hash(), Err(PhysError::WorldPoisoned));
        assert_eq!(world.write_image(&mut []), Err(PhysError::WorldPoisoned));
        assert_eq!(
            world.save_rollback(&mut crate::RollbackSnapshot::new()),
            poisoned
        );
        assert_eq!(
            world.create_body(&BodyDesc::default()).map(|_| ()),
            poisoned
        );
        assert_eq!(world.create_shape(body, &sphere(0.5)).map(|_| ()), poisoned);
        assert_eq!(world.destroy_body(body), poisoned);
        assert_eq!(world.destroy_shape(shape), poisoned);
        assert_eq!(
            world.register_hull(1, &cube_points(1.0)).map(|_| ()),
            poisoned
        );
        let state = world.body_state(body).expect("a read-only copy");
        assert_eq!(world.set_body_state(body, &state, WakeMode::Wake), poisoned);
        assert_eq!(world.apply_force(body, p, p), poisoned);
        assert_eq!(world.apply_impulse(body, p, p), poisoned);
        assert_eq!(world.apply_torque(body, p), poisoned);
        assert_eq!(world.set_body_type(body, BodyType::Static), poisoned);
        assert_eq!(world.set_gravity_scale(body, 1.0), poisoned);
        assert_eq!(world.set_damping(body, 0.0, 0.0), poisoned);
        assert_eq!(world.set_enabled(body, false), poisoned);
        assert_eq!(world.set_asleep(body, true), poisoned);
        assert_eq!(
            world.set_shape_material(shape, &Material::default()),
            poisoned
        );
        // Read-only copies still answer. (`broadphase/tests.rs` has the calls of Phase 4.)
        assert_eq!(world.out_of_range_bodies(), 1);
        assert!(!state.linear_velocity.is_finite());
        assert!(world.body_mass_properties(body).is_ok());
        assert_eq!(world.config().substeps, 4);
        assert_eq!(world.tick(), 0);
        assert!(world.substep_seconds() > 0.0);
        // A restore that is refused leaves the world poisoned (`ARCHITECTURE.md` 7).
        assert_eq!(
            world.restore_rollback(&crate::RollbackSnapshot::new()),
            Err(PhysError::InvalidArgument)
        );
        assert_eq!(world.step(), Err(PhysError::WorldPoisoned));
        assert_eq!(world.state_hash(), Err(PhysError::WorldPoisoned));
        // The restore is the way out.
        world.restore_rollback(&saved).expect("the way out");
        assert_eq!(world.state_hash(), Ok(hash));
        assert!(world.step().is_ok());
    }
}
