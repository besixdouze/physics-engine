//! The broad-phase as the public API sees it: capacities, the candidate pairs of a step and
//! the debug views (`docs/spec/ARCHITECTURE.md` sections 6 and 8; `docs/spec/MATH.md` 5).
//!
//! **Phase 4 plan run: signatures only.** Every body is `unimplemented!()`. The build run
//! writes them (`docs/phases/phase-04/PLAN.md`); the tree and the pair finder themselves go
//! into `phys_collision`.

use crate::body::ShapeHandle;
use crate::error::{CapacityKind, PhysError};
use crate::world::World;
use phys_math::Aabb;

/// One candidate pair of a step: two shapes of different bodies with `a.index() <
/// b.index()` (`MATH.md` 5.3). Its key is `(a.index() << 32) | b.index()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapePair {
    pub a: ShapeHandle,
    pub b: ShapeHandle,
}

/// The enlarged box of one shape, as the broad-phase uses it (`MATH.md` 5.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeAabb {
    pub shape: ShapeHandle,
    pub aabb: Aabb,
}

impl World {
    /// Raises a capacity to at least `count`. May allocate; only between ticks
    /// (`ARCHITECTURE.md` section 8). A `count` at or below the capacity changes nothing
    /// and is `Ok`. More than 2^24 bodies, shapes or pairs is `InvalidArgument`: nothing
    /// is allocated and nothing changes. Capacities are not state and are not hashed.
    pub fn reserve(&mut self, kind: CapacityKind, count: u32) -> Result<(), PhysError> {
        let _ = (kind, count);
        unimplemented!("Phase 4 build run: World::reserve")
    }

    /// The room the world has for this kind.
    pub fn capacity(&self, kind: CapacityKind) -> u32 {
        let _ = kind;
        unimplemented!("Phase 4 build run: World::capacity")
    }

    /// How many of this kind exist now: live bodies, live shapes, registered assets, and
    /// for `Pairs` the candidate pairs of the last completed step.
    pub fn in_use(&self, kind: CapacityKind) -> u32 {
        let _ = kind;
        unimplemented!("Phase 4 build run: World::in_use")
    }

    /// How many bodies in use, enabled or not, have a stored position with a coordinate
    /// beyond the working range of 4,000 m, now: after a load or a restore the count of
    /// that state, with no step needed. [`crate::StepReport::out_of_range_bodies`] is this
    /// number at the end of a tick. It goes through the bodies at every call
    /// (`docs/spec/ARCHITECTURE.md` 4.2; `docs/DECISIONS.md` D-042, point 2).
    pub fn out_of_range_bodies(&self) -> u32 {
        unimplemented!("Phase 4 build run: World::out_of_range_bodies")
    }

    /// Builds the broad-phase trees again from the stored boxes, in ascending shape index.
    /// It changes no result: the trees' shape is not state (`MATH.md` 5.3; AT-04-02).
    pub fn rebuild_broadphase(&mut self) -> Result<(), PhysError> {
        unimplemented!("Phase 4 build run: World::rebuild_broadphase")
    }

    /// Copies the candidate pairs that stage 1 of the last completed step found, in
    /// ascending key order, and returns how many there are. If `out` is too small:
    /// `BufferTooSmall` with the count. A debug view: read only, and not state (there are
    /// none before the first step and after a restore).
    pub fn debug_pairs(&self, out: &mut [ShapePair]) -> Result<u32, PhysError> {
        let _ = out;
        unimplemented!("Phase 4 build run: World::debug_pairs")
    }

    /// Copies the enlarged box of every shape in use, in ascending shape index, and
    /// returns how many there are. If `out` is too small: `BufferTooSmall` with the count.
    /// A debug view (`ARCHITECTURE.md` section 6): the viewer draws these.
    pub fn debug_aabbs(&self, out: &mut [ShapeAabb]) -> Result<u32, PhysError> {
        let _ = out;
        unimplemented!("Phase 4 build run: World::debug_aabbs")
    }
}
