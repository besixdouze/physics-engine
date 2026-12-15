//! Queries: ray casts and overlap tests against the shapes of a world
//! (`docs/spec/ARCHITECTURE.md` section 6; `docs/spec/MATH.md` 5.4 and 14). They read
//! state and change nothing.
//!
//! **Phase 4 plan run: signatures only.** Every body is `unimplemented!()`. The rules
//! written here are the plan's (`docs/phases/phase-04/PLAN.md`, section 3); the user accepted
//! the ones the specs did not give (`docs/DECISIONS.md` D-042, points 3 and 4).

use crate::body::{BodyHandle, ShapeHandle, ShapeKind};
use crate::error::PhysError;
use crate::world::World;
use phys_math::{Quat, Vec3};

/// A ray from `origin` along `direction`, `max_distance` metres long. The direction's
/// length must be within 1e-3 of 1 (it is then normalised), as for a rotation; the
/// length must be finite and not negative. Anything else is `InvalidArgument`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
    pub max_distance: f32,
}

/// Where a ray meets a shape. Shapes are solid: a ray that starts inside a shape hits it
/// at distance 0, at its origin, with the normal against the ray.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    pub shape: ShapeHandle,
    pub body: BodyHandle,
    /// Metres along the ray, from 0 to `max_distance`.
    pub distance: f32,
    /// `origin + distance * direction`.
    pub point: Vec3,
    /// Unit length, pointing out of the shape.
    pub normal: Vec3,
}

/// Which bodies a query looks at. The shapes of a disabled body are never found. A
/// sleeping body is found like an awake one. Filters by layer come with the shape filter
/// (Phase 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueryFilter {
    pub statics: bool,
    pub kinematics: bool,
    pub dynamics: bool,
    /// The shapes of this body are skipped. `BodyHandle::NONE` skips nothing.
    pub exclude_body: BodyHandle,
}

/// Every enabled body.
impl Default for QueryFilter {
    fn default() -> Self {
        QueryFilter {
            statics: true,
            kinematics: true,
            dynamics: true,
            exclude_body: BodyHandle::NONE,
        }
    }
}

impl World {
    /// The nearest hit of the ray, or `None`. Of two hits at the same distance the one
    /// with the lower shape index wins (`MATH.md` 5.4).
    pub fn ray_cast(&self, ray: &Ray, filter: &QueryFilter) -> Result<Option<RayHit>, PhysError> {
        let _ = (ray, filter);
        unimplemented!("Phase 4 build run: World::ray_cast")
    }

    /// Every shape the ray meets, once, sorted by distance and then by shape index, and
    /// how many there are. If `out` is too small: `BufferTooSmall` with the count; no hit
    /// is left out in silence.
    pub fn ray_cast_all(
        &self,
        ray: &Ray,
        filter: &QueryFilter,
        out: &mut [RayHit],
    ) -> Result<u32, PhysError> {
        let _ = (ray, filter, out);
        unimplemented!("Phase 4 build run: World::ray_cast_all")
    }

    /// Every shape that the given solid shape touches or overlaps when it is placed at
    /// `position` with `rotation`, in ascending shape index, and how many there are. The
    /// test is against the real shapes, never against their boxes. If `out` is too small:
    /// `BufferTooSmall` with the count.
    ///
    /// Phase 4 takes a sphere and a box. A capsule and a hull are `Unsupported` until the
    /// narrow-phase exists (Phase 6).
    pub fn overlap(
        &self,
        shape: &ShapeKind,
        position: Vec3,
        rotation: Quat,
        filter: &QueryFilter,
        out: &mut [ShapeHandle],
    ) -> Result<u32, PhysError> {
        let _ = (shape, position, rotation, filter, out);
        unimplemented!("Phase 4 build run: World::overlap")
    }
}
