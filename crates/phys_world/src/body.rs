//! Handles and the plain data of bodies and shapes (`docs/spec/ARCHITECTURE.md` 3 and 6).

use crate::snapshot::AssetId;
use phys_math::{Quat, Vec3};

/// `generation << 32 | index`. Generation 0 is never issued, so 0 means "none"
/// (`ARCHITECTURE.md` section 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BodyHandle(u64);

impl BodyHandle {
    /// The handle that names no body.
    pub const NONE: BodyHandle = BodyHandle(0);
}

/// `generation << 32 | index`, as [`BodyHandle`], for shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ShapeHandle(u64);

impl ShapeHandle {
    /// The handle that names no shape.
    pub const NONE: ShapeHandle = ShapeHandle(0);
}

/// How a body takes part in the simulation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyType {
    /// Never moves. Inverse mass 0.
    Static,
    /// Moves at the velocity it is given. Forces and gravity do nothing. Inverse mass 0.
    Kinematic,
    /// Moved by forces, gravity and impulses.
    Dynamic,
}

/// What `set_body_state` does to the sleep flag (`docs/spec/MATH.md` section 12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WakeMode {
    /// The body is awake after the call.
    Wake,
    /// The sleep flag is never changed.
    Keep,
    /// Wakes only if the new state differs from the old by more than `LINEAR_SLOP` or
    /// `SLEEP_SPEED`.
    Auto,
}

/// The arguments of `create_body`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyDesc {
    pub body_type: BodyType,
    /// World position of the body's **origin** (`docs/DECISIONS.md` D-033).
    pub position: Vec3,
    /// Rotation from body axes to world axes. Unit length within 1e-3, then normalised.
    pub rotation: Quat,
    /// Velocity of the **centre of mass**, world axes (D-033).
    pub linear_velocity: Vec3,
    /// Angular velocity, world axes.
    pub angular_velocity: Vec3,
    pub gravity_scale: f32,
    /// Per second, not negative (`MATH.md` 3.5).
    pub linear_damping: f32,
    /// Per second, not negative.
    pub angular_damping: f32,
    pub enabled: bool,
    pub user_tag: u64,
}

/// A dynamic, enabled body at the origin, at rest, gravity scale 1, damping 0, tag 0.
impl Default for BodyDesc {
    fn default() -> Self {
        unimplemented!()
    }
}

/// What `body_state` returns and `set_body_state` takes. `position` is the body's origin
/// and `linear_velocity` is the velocity of the centre of mass (D-033). The setter does
/// not read `asleep`: its `WakeMode` argument decides the flag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyState {
    pub position: Vec3,
    pub rotation: Quat,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    pub asleep: bool,
}

/// The geometry of a shape, in the shape's own frame. Later phases add kinds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShapeKind {
    Sphere {
        radius: f32,
    },
    /// Half of each full side.
    Box {
        half_extents: Vec3,
    },
    /// Along the shape's Y axis. The cylinder part is `2 * half_height` long.
    Capsule {
        half_height: f32,
        radius: f32,
    },
    /// A convex hull registered with `World::register_hull`.
    Hull {
        asset: AssetId,
    },
}

/// Surface values of a shape. Stored, validated, saved and hashed from Phase 3; first used
/// by the solver in Phase 8. `kinetic_friction <= static_friction`, neither negative.
/// `restitution` is from 0 to 1, both ends included (`docs/DECISIONS.md` D-034).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub static_friction: f32,
    pub kinetic_friction: f32,
    pub restitution: f32,
}

/// The engine's default material.
impl Default for Material {
    fn default() -> Self {
        unimplemented!()
    }
}

/// The arguments of `create_shape`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeDesc {
    pub kind: ShapeKind,
    /// The shape's origin in the body's frame.
    pub local_position: Vec3,
    /// Rotation from shape axes to body axes. Unit length within 1e-3, then normalised.
    pub local_rotation: Quat,
    /// kg/m^3, positive. A body's mass, centre and inertia are derived from the densities
    /// of its shapes (`MATH.md` 4; D-033).
    pub density: f32,
    pub material: Material,
}

/// A sphere of radius 0.5 m at the body's origin, density 1000, the default material.
impl Default for ShapeDesc {
    fn default() -> Self {
        unimplemented!()
    }
}
