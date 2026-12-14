//! The axis-aligned box of the broad-phase (`docs/spec/MATH.md` 5.2).
//!
//! Phase 4 plan run: the type only, so that the acceptance tests compile. Its operations
//! (join, grow, overlap, the box of a shape and of a motion) come with the build run
//! (`docs/phases/phase-04/PLAN.md`, step 2).

use crate::Vec3;

/// An axis-aligned box in world axes: every point `p` with `min <= p <= max` on each axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}
