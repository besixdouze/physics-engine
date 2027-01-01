//! The asset of a static triangle mesh (`docs/spec/MATH.md` 7; `docs/phases/phase-07/PLAN.md` 4.1
//! and 4.2): what is stored, what is refused, and what the builder tells about the rest.
//!
//! **Signatures only** (Phase 7 plan run). Every body is `unimplemented!()`; the build run writes
//! them.
//!
//! A triangle is seen from the side from which its corners go round counter-clockwise
//! (`MATH.md` 7.1). Two vertices at the same position are one, whatever their numbers in the
//! host's list: a game's mesh has a vertex more than once at every hard edge and at every seam of
//! its texture.

use phys_math::Vec3;

/// Goes into the content hash. A change of what the builder makes of the same lists raises it.
pub const MESH_BUILDER_VERSION: u32 = 1;

/// The most triangles of one mesh (`docs/spec/ARCHITECTURE.md` section 8).
pub const MAX_MESH_TRIANGLES: usize = 1 << 24;

/// "No triangle": in a [`Finding`] that found nothing, and where a contact is not one with a mesh.
pub const NO_TRIANGLE: u32 = u32::MAX;

/// Why a mesh is refused. The checks are made in this order, so a mesh with two faults gives the
/// first one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshError {
    /// More than [`MAX_MESH_TRIANGLES`]. Said before a single vertex or index is read.
    TooManyTriangles,
    NoTriangles,
    /// A vertex with a NaN or an infinity, also one that no triangle uses.
    NonFinite,
    /// An index that is no vertex.
    BadIndex,
    /// No triangle has an area, so nothing could be touched.
    NoArea,
    /// The system gave no memory. What was taken is given back.
    NoMemory,
}

/// How often something was found in a mesh, and where first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Finding {
    pub count: u32,
    /// The lowest number, in the host's list, of a triangle it was found at. [`NO_TRIANGLE`] if
    /// `count` is 0.
    pub first: u32,
}

/// What the builder found in a mesh that it took. **Nothing here is an error, and all of it is
/// told:** the host shows it to whoever made the mesh. The words are defined in
/// `docs/phases/phase-07/PLAN.md` 4.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeshReport {
    /// Triangles that collide: those given, without `no_area` and `twice`.
    pub triangles: u32,
    /// Triangles left out because they have no area, or so little that they have no direction.
    pub no_area: Finding,
    /// Triangles left out because one with the same three positions and the same winding is there.
    pub twice: Finding,
    /// Sides of triangles that have no neighbour, each side counted once: the border of a terrain,
    /// and every hole.
    pub open_edges: Finding,
    /// Those of the open sides that lie at another triangle all the same, within 0.1 mm: a vertex
    /// of the one side in the middle of an edge of the other, or two borders that nearly meet. A
    /// triangle that has both ends of the side does not make it loose: there is no gap, and the
    /// fault is told as `turned_edges` or `crowded_edges`.
    pub loose_edges: Finding,
    /// Sides at an edge with more than two triangles, each side counted once.
    pub crowded_edges: Finding,
    /// Sides at which a triangle and its neighbour have opposite winding, each side counted once,
    /// so two for one such edge: one of the two triangles is seen from the wrong side.
    pub turned_edges: Finding,
    /// Closed pieces that look inwards, each piece counted once; `first` is the lowest triangle of
    /// any of them. A piece is all triangles that hang together over neighbours, and it is closed
    /// if none of its sides is open. Right for a room, wrong for a crate: nothing outside would
    /// touch it. An open piece is never told here, whichever way it looks.
    pub inside_out: Finding,
}

/// A triangle mesh, ready for contacts and queries. It never changes.
///
/// Everything in it but [`MeshAsset::content_hash`] and the host's numbers of the triangles is a
/// function of the positions alone. So the order of the host's two lists decides no contact.
#[derive(Clone, Debug)]
pub struct MeshAsset {
    _not_built: (),
}

impl MeshAsset {
    /// Builds the asset from the vertices, in metres, and three indices for each triangle. It
    /// copies what it needs.
    pub fn build(vertices: &[Vec3], triangles: &[[u32; 3]]) -> Result<MeshAsset, MeshError> {
        let _ = (vertices, triangles);
        unimplemented!()
    }

    /// FNV-1a with 64 bits over the builder's version, the number of vertices, the bits of their
    /// coordinates, the number of triangles and their indices, in the host's order
    /// (`docs/spec/NETCODE.md` 4).
    pub fn content_hash(&self) -> u64 {
        unimplemented!()
    }

    pub fn report(&self) -> MeshReport {
        unimplemented!()
    }
}
