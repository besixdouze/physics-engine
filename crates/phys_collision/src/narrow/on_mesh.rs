//! The contacts of a convex shape with a triangle mesh (`docs/spec/MATH.md` 7;
//! `docs/phases/phase-07/PLAN.md` 4.3 to 4.7).
//!
//! **Signatures only** (Phase 7 plan run). Every body is `unimplemented!()`; the build run writes
//! them.
//!
//! As the other functions of the narrow-phase: a pure function of its arguments. The room it works
//! in is the caller's and holds nothing between two calls that an answer depends on.

use super::{Contact, ContactPoint, LimitHits, MAX_CONTACT_POINTS, PairError, Posed};
use crate::bounds::Frame;
use crate::hull::HullAsset;
use crate::mesh::{MeshAsset, NO_TRIANGLE};
use crate::room::NoMemory;
use phys_math::Vec3;

/// Room for the work on one pair of a mesh and a shape. It is taken once, and a call takes none.
#[derive(Debug)]
pub struct MeshRoom {
    _not_built: (),
}

impl MeshRoom {
    /// Room for shapes that touch up to so many triangles of one mesh at once.
    pub fn new(triangles: u32) -> Result<MeshRoom, NoMemory> {
        let _ = triangles;
        unimplemented!()
    }
}

/// One contact of a shape with a mesh: with all triangles that push it the same way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshContact {
    /// Which part of the mesh. With the two shapes it is the key of the contact (`MATH.md` 7): the
    /// same number in the next tick is the same part. No two contacts of one call have the same.
    pub child: u32,
    /// The number, in the host's list, of the triangle with the deepest point.
    pub triangle: u32,
    /// The mesh is the first shape. [`ContactPoint::feature`] and [`ContactPoint::part`] together
    /// name a point.
    pub contact: Contact,
}

impl MeshContact {
    /// What a caller fills a buffer with.
    pub const NONE: MeshContact = MeshContact {
        child: 0,
        triangle: NO_TRIANGLE,
        contact: Contact {
            normal: Vec3::ZERO,
            points: [ContactPoint {
                on_a: Vec3::ZERO,
                on_b: Vec3::ZERO,
                separation: 0.0,
                feature: 0,
                part: 0,
            }; MAX_CONTACT_POINTS],
            count: 0,
            limit_hit: false,
        },
    };
}

/// The contacts of `shape` with the mesh at `at`, closer than `margin` metres, in ascending order of
/// the child. Gives how many there are. If that is more than `out` holds, what is in `out` says
/// nothing.
///
/// [`PairError::NoRoom`] if the shape touches more triangles than `room` was made for: nothing was
/// left out in silence. `needed` is a number for [`MeshRoom::new`], and with a room made for it the
/// same question has its answer.
#[allow(clippy::too_many_arguments)]
pub fn mesh_contacts(
    mesh: &MeshAsset,
    at: &Frame,
    shape: &Posed,
    margin: f64,
    hulls: &[HullAsset],
    room: &mut MeshRoom,
    hits: &mut LimitHits,
    out: &mut [MeshContact],
) -> Result<usize, PairError> {
    let _ = (mesh, at, shape, margin, hulls, room, hits, out);
    unimplemented!()
}
