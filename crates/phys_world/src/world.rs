//! `World`: every array, every command and the fixed step
//! (`docs/spec/ARCHITECTURE.md` sections 2, 5 and 6).

use crate::body::{
    BodyDesc, BodyHandle, BodyState, BodyType, Material, ShapeDesc, ShapeHandle, WakeMode,
};
use crate::config::{Capacities, WorldConfig};
use crate::error::PhysError;
use crate::snapshot::{AssetHash, AssetId, AssetTable, RollbackSnapshot};
use phys_math::Vec3;
use phys_math::mass::MassProperties;

/// Counters of one tick (`ARCHITECTURE.md` section 6). Later phases add counters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepReport {
    pub awake_bodies: u32,
    pub retired_slots: u32,
}

/// One simulated world. It owns every array; several worlds share nothing.
#[derive(Debug)]
pub struct World {
    _private: (),
}

impl World {
    /// Makes an empty world at tick 0. May allocate. A zero tick or substep count, a
    /// gravity that is not finite, or a capacity above the format's limit (2^24 bodies,
    /// 2^24 shapes) is `InvalidArgument` (`ARCHITECTURE.md` section 8). A capacity of
    /// zero is valid: the first create call of that kind then returns `CapacityExceeded`
    /// and changes nothing (`docs/DECISIONS.md` D-034).
    pub fn new(_config: &WorldConfig) -> Result<World, PhysError> {
        unimplemented!()
    }

    /// Advances exactly one fixed tick. It takes no time argument and does not allocate
    /// (`ARCHITECTURE.md` section 5; gate item E6).
    pub fn step(&mut self) -> Result<StepReport, PhysError> {
        unimplemented!()
    }

    /// The number of ticks stepped since the world was made.
    pub fn tick(&self) -> u64 {
        unimplemented!()
    }

    /// The settings and capacities.
    pub fn config(&self) -> &WorldConfig {
        unimplemented!()
    }

    /// The substep `h` the integrator uses: `(tick_nanos as f64 / (1e9 * substeps as f64))`
    /// rounded to `f32` (`docs/DECISIONS.md` D-033). The same bits on every platform.
    pub fn substep_seconds(&self) -> f32 {
        unimplemented!()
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
    pub fn register_hull(
        &mut self,
        _id: AssetId,
        _points: &[Vec3],
    ) -> Result<AssetHash, PhysError> {
        unimplemented!()
    }

    /// Makes a body with no shapes. A dynamic body has no mass until it has a shape.
    pub fn create_body(&mut self, _desc: &BodyDesc) -> Result<BodyHandle, PhysError> {
        unimplemented!()
    }

    /// Destroys a body and its shapes.
    pub fn destroy_body(&mut self, _body: BodyHandle) -> Result<(), PhysError> {
        unimplemented!()
    }

    /// Attaches a shape and recomputes the body's mass, centre of mass and inertia from
    /// all of its shapes (`docs/spec/MATH.md` 4). The body's origin does not move, and
    /// the body keeps moving as it did: the rotation and the angular velocity stay, and
    /// the velocity of the new centre of mass is `v + w x (x_com_new - x_com_old)`
    /// (`ARCHITECTURE.md` section 6; pinned by
    /// `at_03_02_a_part_attached_or_removed_keeps_the_motion`).
    pub fn create_shape(
        &mut self,
        _body: BodyHandle,
        _desc: &ShapeDesc,
    ) -> Result<ShapeHandle, PhysError> {
        unimplemented!()
    }

    /// Removes a shape and recomputes the body's mass properties, with the same rule for
    /// the origin and the velocities as `create_shape`. The handle is dead afterwards:
    /// a second call with it returns `InvalidHandle`.
    pub fn destroy_shape(&mut self, _shape: ShapeHandle) -> Result<(), PhysError> {
        unimplemented!()
    }

    /// The body's origin, rotation, velocities and sleep flag.
    pub fn body_state(&self, _body: BodyHandle) -> Result<BodyState, PhysError> {
        unimplemented!()
    }

    /// Sets origin, rotation and velocities. `wake` decides the sleep flag: `Wake` clears
    /// it, `Keep` leaves it as it is, and `Auto` clears it only if the new state differs
    /// from the old by more than `LINEAR_SLOP` or `SLEEP_SPEED` (`MATH.md` 12).
    pub fn set_body_state(
        &mut self,
        _body: BodyHandle,
        _state: &BodyState,
        _wake: WakeMode,
    ) -> Result<(), PhysError> {
        unimplemented!()
    }

    /// Mass, centre of mass in the body's frame, principal moments and the rotation from
    /// the principal axes to the body's axes (`MATH.md` 2.4 and 4.5).
    pub fn body_mass_properties(&self, _body: BodyHandle) -> Result<MassProperties, PhysError> {
        unimplemented!()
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
    pub fn apply_force(
        &mut self,
        _body: BodyHandle,
        _force: Vec3,
        _at_point: Vec3,
    ) -> Result<(), PhysError> {
        unimplemented!()
    }

    /// Changes the velocities at once: `dv = P / m`, `dw = I_world^-1 (r x P)` with `r`
    /// from the centre of mass to the world point. Wakes a sleeping dynamic body; ignored
    /// on a static, a kinematic or a disabled body, as `apply_force`.
    pub fn apply_impulse(
        &mut self,
        _body: BodyHandle,
        _impulse: Vec3,
        _at_point: Vec3,
    ) -> Result<(), PhysError> {
        unimplemented!()
    }

    /// Adds a torque for the next tick, as `apply_force`. The torque is a vector in world
    /// axes, as the angular velocity is (`MATH.md` 2.3), whatever the body's rotation
    /// (D-036). Wakes a sleeping dynamic body; ignored on a static, a kinematic or a
    /// disabled body.
    pub fn apply_torque(&mut self, _body: BodyHandle, _torque: Vec3) -> Result<(), PhysError> {
        unimplemented!()
    }

    pub fn set_body_type(
        &mut self,
        _body: BodyHandle,
        _body_type: BodyType,
    ) -> Result<(), PhysError> {
        unimplemented!()
    }

    pub fn set_gravity_scale(&mut self, _body: BodyHandle, _scale: f32) -> Result<(), PhysError> {
        unimplemented!()
    }

    /// Linear and angular damping per second, neither negative (`MATH.md` 3.5).
    pub fn set_damping(
        &mut self,
        _body: BodyHandle,
        _linear: f32,
        _angular: f32,
    ) -> Result<(), PhysError> {
        unimplemented!()
    }

    /// A disabled body is not simulated, and a force, torque or impulse on it is ignored
    /// (`apply_force`).
    pub fn set_enabled(&mut self, _body: BodyHandle, _enabled: bool) -> Result<(), PhysError> {
        unimplemented!()
    }

    /// Sets or clears the stored sleep flag. A body whose flag is set is not integrated.
    /// The rules that set and clear the flag on their own are Phase 9 (D-033).
    pub fn set_asleep(&mut self, _body: BodyHandle, _asleep: bool) -> Result<(), PhysError> {
        unimplemented!()
    }

    pub fn set_shape_material(
        &mut self,
        _shape: ShapeHandle,
        _material: &Material,
    ) -> Result<(), PhysError> {
        unimplemented!()
    }

    /// FNV-1a, 64 bits, over sections 2 to 10 of the portable image
    /// (`docs/spec/DETERMINISM.md` 5). A poisoned world gives `WorldPoisoned`: a NaN never
    /// reaches the hash.
    pub fn state_hash(&self) -> Result<u64, PhysError> {
        unimplemented!()
    }

    /// Copies the state into the snapshot's own buffers (`docs/spec/NETCODE.md` 2).
    pub fn save_rollback(&self, _into: &mut RollbackSnapshot) -> Result<(), PhysError> {
        unimplemented!()
    }

    /// Puts the state back. Also the way out of a poisoned world.
    pub fn restore_rollback(&mut self, _from: &RollbackSnapshot) -> Result<(), PhysError> {
        unimplemented!()
    }

    /// Writes the portable image and returns its length. If `out` is too small:
    /// `BufferTooSmall` with the length needed, and nothing is written.
    pub fn write_image(&self, _out: &mut [u8]) -> Result<usize, PhysError> {
        unimplemented!()
    }

    /// Builds a new world from an untrusted image (`NETCODE.md` 6). The new world's
    /// capacities are `limits`.
    pub fn read_image(
        _bytes: &[u8],
        _assets: &AssetTable,
        _limits: &Capacities,
    ) -> Result<World, PhysError> {
        unimplemented!()
    }
}
