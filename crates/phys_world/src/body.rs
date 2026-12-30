//! Handles and the plain data of bodies and shapes (`docs/spec/ARCHITECTURE.md` 3 and 6).

use crate::snapshot::AssetId;
use phys_math::{Quat, Vec3};

/// How a body takes part in the simulation: static, kinematic or dynamic. The type is
/// defined next to the body records, in `phys_dynamics`.
pub use phys_dynamics::BodyType;

/// `generation << 32 | index`. Generation 0 is never issued, so 0 means "none"
/// (`ARCHITECTURE.md` section 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BodyHandle(u64);

impl BodyHandle {
    /// The handle that names no body.
    pub const NONE: BodyHandle = BodyHandle(0);

    pub(crate) fn new(index: u32, generation: u32) -> BodyHandle {
        BodyHandle(pack(index, generation))
    }

    /// The slot the handle names. Public since the Phase 4 plan run: the body index is
    /// what the documented orders are written in (`docs/spec/MATH.md` 5.3 and 5.4).
    pub fn index(self) -> u32 {
        self.0 as u32
    }

    /// The generation the slot had when the handle was issued.
    pub fn generation(self) -> u32 {
        (self.0 >> 32) as u32
    }

    /// The handle as one number, for a host that keeps it in its own data: the C ABI.
    /// `from_bits` gives it back. The number is `generation << 32 | index`.
    pub fn to_bits(self) -> u64 {
        self.0
    }

    /// Any number is taken. One that names no living body is a dead handle: every call with
    /// it returns `InvalidHandle`.
    pub fn from_bits(bits: u64) -> BodyHandle {
        BodyHandle(bits)
    }
}

/// `generation << 32 | index`, as [`BodyHandle`], for shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ShapeHandle(u64);

impl ShapeHandle {
    /// The handle that names no shape.
    pub const NONE: ShapeHandle = ShapeHandle(0);

    pub(crate) fn new(index: u32, generation: u32) -> ShapeHandle {
        ShapeHandle(pack(index, generation))
    }

    /// The shape index: the slot the handle names. The pair key of `MATH.md` 5.3 is
    /// `(A << 32) | B` of two shape indices, and query results are ordered by it
    /// (`MATH.md` 5.4). Public since the Phase 4 plan run.
    pub fn index(self) -> u32 {
        self.0 as u32
    }

    /// The generation the slot had when the handle was issued.
    pub fn generation(self) -> u32 {
        (self.0 >> 32) as u32
    }

    /// As [`BodyHandle::to_bits`].
    pub fn to_bits(self) -> u64 {
        self.0
    }

    /// As [`BodyHandle::from_bits`].
    pub fn from_bits(bits: u64) -> ShapeHandle {
        ShapeHandle(bits)
    }
}

fn pack(index: u32, generation: u32) -> u64 {
    (u64::from(generation) << 32) | u64::from(index)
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

/// Where a body's mass comes from (`docs/phases/phase-05/PLAN.md` section 6;
/// `docs/DECISIONS.md` D-048). The choice is state: it is in the image, the rollback
/// snapshot and the hash, and it stays when shapes come and go and while the body is static
/// or kinematic (`World::set_body_mass`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BodyMass {
    /// The sum over the shapes, each its volume times its density. A body with no shape has
    /// no mass.
    FromShapes,
    /// This many kilograms in all, positive and finite, whatever the densities: what Unity's
    /// `Rigidbody.mass` is. The densities give the shares, so the centre of mass is that of
    /// the shapes and the inertia is theirs times (this mass / their mass). With no shape the
    /// centre is the body's origin and each moment is 1 kg m^2, as Unity 6000.3 does it.
    /// A mass that is zero, negative, not finite, or so small that its inverse is not a
    /// finite `f32` is refused with `InvalidArgument`; Unity's silent 1e-7 is not copied.
    Total(f32),
}

/// The arguments of `create_body`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyDesc {
    /// `FromShapes` by default.
    pub mass: BodyMass,
    pub body_type: BodyType,
    /// World position of the body's **origin** (`docs/DECISIONS.md` D-033).
    pub position: Vec3,
    /// Rotation from body axes to world axes. Unit length within 1e-3, then normalised.
    pub rotation: Quat,
    /// Velocity of the **centre of mass**, world axes (D-033). A static body has no
    /// velocity: what is given here is not stored for one.
    pub linear_velocity: Vec3,
    /// Angular velocity, world axes. Not stored for a static body.
    pub angular_velocity: Vec3,
    pub gravity_scale: f32,
    /// Per second, not negative (`MATH.md` 3.5).
    pub linear_damping: f32,
    /// Per second, not negative.
    pub angular_damping: f32,
    pub enabled: bool,
    pub user_tag: u64,
}

/// A dynamic, enabled body at the origin, at rest, gravity scale 1, damping 0, tag 0. Its
/// mass comes from its shapes.
impl Default for BodyDesc {
    fn default() -> Self {
        BodyDesc {
            mass: BodyMass::FromShapes,
            body_type: BodyType::Dynamic,
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            gravity_scale: 1.0,
            linear_damping: 0.0,
            angular_damping: 0.0,
            enabled: true,
            user_tag: 0,
        }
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

impl Material {
    /// Whether the three numbers are a material: finite, no friction below zero, the
    /// kinetic friction not above the static one, the restitution from 0 to 1.
    pub(crate) fn is_valid(&self) -> bool {
        let (s, k, e) = (
            self.static_friction,
            self.kinetic_friction,
            self.restitution,
        );
        s.is_finite()
            && k.is_finite()
            && e.is_finite()
            && k >= 0.0
            && k <= s
            && (0.0..=1.0).contains(&e)
    }
}

/// The engine's default material: static and kinetic friction 0.6, restitution 0
/// (`docs/DECISIONS.md` D-038: the build run's choice; no document gave numbers, and
/// nothing uses a material before Phase 8).
impl Default for Material {
    fn default() -> Self {
        Material {
            static_friction: 0.6,
            kinetic_friction: 0.6,
            restitution: 0.0,
        }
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
        ShapeDesc {
            kind: ShapeKind::Sphere { radius: 0.5 },
            local_position: Vec3::ZERO,
            local_rotation: Quat::IDENTITY,
            density: 1000.0,
            material: Material::default(),
        }
    }
}

/// The arguments of `create_mesh`. A mesh is a surface: it has no density, and it gives a body no
/// mass (`docs/phases/phase-07/PLAN.md` 4.8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshDesc {
    /// A mesh registered with `World::register_mesh`.
    pub asset: AssetId,
    /// The origin of the mesh in the body's frame.
    pub local_position: Vec3,
    /// Rotation from the axes of the mesh to body axes. Unit length within 1e-3, then normalised.
    pub local_rotation: Quat,
    pub material: Material,
}

/// Asset 0 at the body's origin, the default material.
impl Default for MeshDesc {
    fn default() -> Self {
        MeshDesc {
            asset: 0,
            local_position: Vec3::ZERO,
            local_rotation: Quat::IDENTITY,
            material: Material::default(),
        }
    }
}

/// "Unit length within 1e-3" (`ARCHITECTURE.md` section 6): the length of the quaternion,
/// taken in `f64`, is from 0.999 to 1.001. A NaN or an infinity in it fails the test.
pub(crate) fn is_unit_within_tolerance(q: Quat) -> bool {
    const LOW: f64 = 0.999 * 0.999;
    const HIGH: f64 = 1.001 * 1.001;
    let length_squared = q.length_squared_f64();
    q.is_finite() && (LOW..=HIGH).contains(&length_squared)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_handle_is_generation_and_index() {
        for (index, generation) in [(0u32, 1u32), (7, 1), (0x00ff_ffff, 2), (u32::MAX, u32::MAX)] {
            let body = BodyHandle::new(index, generation);
            assert_eq!((body.index(), body.generation()), (index, generation));
            assert_eq!(body.0, (u64::from(generation) << 32) | u64::from(index));
            let shape = ShapeHandle::new(index, generation);
            assert_eq!((shape.index(), shape.generation()), (index, generation));
            assert_ne!(body, BodyHandle::NONE);
            assert_ne!(shape, ShapeHandle::NONE);
        }
        // "None" is generation 0, which is never issued.
        assert_eq!(BodyHandle::NONE.generation(), 0);
        assert_eq!(ShapeHandle::NONE.generation(), 0);
        // Handles of one slot order by generation, then by index.
        assert!(BodyHandle::new(5, 1) < BodyHandle::new(5, 2));
        assert!(BodyHandle::new(9, 1) < BodyHandle::new(5, 2));
    }

    #[test]
    fn a_handle_goes_to_one_number_and_back() {
        for (index, generation) in [(0u32, 1u32), (7, 1), (0x00ff_ffff, 2), (u32::MAX, u32::MAX)] {
            let bits = (u64::from(generation) << 32) | u64::from(index);
            let body = BodyHandle::new(index, generation);
            assert_eq!(body.to_bits(), bits);
            assert_eq!(BodyHandle::from_bits(bits), body);
            let shape = ShapeHandle::new(index, generation);
            assert_eq!(shape.to_bits(), bits);
            assert_eq!(ShapeHandle::from_bits(bits), shape);
        }
        // Any number is taken, and comes back as it was given: the checks are the world's.
        for bits in [
            0u64,
            1,
            u64::MAX,
            0x8000_0000_0000_0000,
            0x0123_4567_89ab_cdef,
        ] {
            let body = BodyHandle::from_bits(bits);
            assert_eq!(body.to_bits(), bits);
            assert_eq!(
                (body.index(), body.generation()),
                (bits as u32, (bits >> 32) as u32)
            );
            assert_eq!(ShapeHandle::from_bits(bits).to_bits(), bits);
        }
        assert_eq!(BodyHandle::from_bits(0), BodyHandle::NONE);
        assert_eq!(ShapeHandle::from_bits(0), ShapeHandle::NONE);
    }

    #[test]
    fn the_defaults_are_what_their_comments_say() {
        let body = BodyDesc::default();
        assert_eq!(body.body_type, BodyType::Dynamic);
        assert_eq!(body.mass, BodyMass::FromShapes);
        assert!(body.enabled);
        assert_eq!(body.position, Vec3::ZERO);
        assert_eq!(body.rotation, Quat::IDENTITY);
        assert_eq!(body.linear_velocity, Vec3::ZERO);
        assert_eq!(body.angular_velocity, Vec3::ZERO);
        assert_eq!(
            (
                body.gravity_scale,
                body.linear_damping,
                body.angular_damping
            ),
            (1.0, 0.0, 0.0)
        );
        assert_eq!(body.user_tag, 0);
        let shape = ShapeDesc::default();
        assert_eq!(shape.kind, ShapeKind::Sphere { radius: 0.5 });
        assert_eq!(shape.local_position, Vec3::ZERO);
        assert_eq!(shape.local_rotation, Quat::IDENTITY);
        assert_eq!(shape.density, 1000.0);
        assert_eq!(shape.material, Material::default());
        assert!(Material::default().is_valid());
    }

    #[test]
    fn a_material_has_ordered_friction_and_a_restitution_from_0_to_1() {
        let material = |s, k, e| Material {
            static_friction: s,
            kinetic_friction: k,
            restitution: e,
        };
        for (s, k, e) in [
            (0.0, 0.0, 0.0),
            (0.5, 0.5, 1.0),
            (1.5, 0.25, 0.5),
            (100.0, 0.0, 1.0),
        ] {
            assert!(material(s, k, e).is_valid(), "{s} {k} {e}");
        }
        for (s, k, e) in [
            (-0.25, 0.0, 0.25),
            (0.75, -0.25, 0.25),
            (0.5, 0.75, 0.25),
            (0.75, 0.5, -0.25),
            (0.75, 0.5, 1.25),
            (f32::NAN, 0.5, 0.5),
            (0.75, f32::NAN, 0.5),
            (0.75, 0.5, f32::NAN),
            (f32::INFINITY, 0.5, 0.5),
            (f32::INFINITY, f32::INFINITY, 0.5),
            (0.75, f32::NEG_INFINITY, 0.5),
            (0.75, 0.5, f32::INFINITY),
        ] {
            assert!(!material(s, k, e).is_valid(), "{s} {k} {e}");
        }
    }

    #[test]
    fn a_rotation_is_a_quaternion_of_length_1_within_a_thousandth() {
        let q = |x, y, z, w| Quat { x, y, z, w };
        assert!(is_unit_within_tolerance(Quat::IDENTITY));
        assert!(is_unit_within_tolerance(q(0.5, -0.5, 0.5, 0.5)));
        // Just inside and just outside, both ways, along each part.
        for scale in [0.9991f32, 1.0009] {
            assert!(is_unit_within_tolerance(q(scale, 0.0, 0.0, 0.0)));
            assert!(is_unit_within_tolerance(q(0.0, 0.0, 0.0, -scale)));
            assert!(is_unit_within_tolerance(q(
                0.5 * scale,
                0.5 * scale,
                -0.5 * scale,
                0.5 * scale
            )));
        }
        for scale in [0.0f32, 0.5, 0.9989, 1.0011, 2.0, 1.0e20] {
            assert!(
                !is_unit_within_tolerance(q(0.0, scale, 0.0, 0.0)),
                "{scale}"
            );
            assert!(
                !is_unit_within_tolerance(q(0.0, 0.0, 0.0, scale)),
                "{scale}"
            );
        }
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(!is_unit_within_tolerance(q(bad, 0.0, 0.0, 1.0)));
            assert!(!is_unit_within_tolerance(q(0.0, 0.0, 0.0, bad)));
        }
    }
}
