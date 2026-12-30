//! `phys_collision`: shapes, broad-phase, narrow-phase, manifolds, continuous collision and
//! queries (`docs/BRIEF.md` section 12, `docs/spec/ARCHITECTURE.md` section 1).
//!
//! What is here since Phase 3 (`docs/phases/phase-03/PLAN.md`, step 6): [`Geometry`], the
//! size data of a shape with its mass properties and its place in the portable image;
//! [`HullAsset`], the convex hull of a point set with at most 64 corners, and its content
//! hash; and [`exact`], the exact side tests the hull builder stands on.
//!
//! Since Phase 4 (`docs/phases/phase-04/PLAN.md`): the boxes of a shape, of its reach and of
//! a motion ([`Frame`], [`Motion`]); [`BoxTrees`], the dynamic trees of boxes that find
//! what is near what; and the tests of one shape against a ray, a ball and a box
//! ([`Beam`], [`Geometry::ray_hit`], [`Geometry::meets_ball`], [`Geometry::meets_box`]).
//!
//! Since Phase 5 (`docs/phases/phase-05/PLAN.md` section 7): what takes memory here asks for
//! it and can be refused ([`NoMemory`], [`HullError::NoMemory`]): the room of the trees and
//! the working lists of the hull builder. A system without memory gets an answer.
//!
//! Since Phase 6 (`docs/phases/phase-06/PLAN.md`): the narrow-phase for every pair of these
//! shapes ([`distance`], [`penetration`], [`contact`], [`cast`]). It says where two shapes touch.
//! **Nothing pushes them apart yet**: no step uses a contact before the solver of Phase 8.
//!
//! Phase 7 (`docs/phases/phase-07/PLAN.md`) brings static triangle meshes: [`MeshAsset`] and
//! [`mesh_contacts`]. **Until its build run they are signatures only:** every body is
//! `unimplemented!()`.
//!
//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.

#![forbid(unsafe_code)]

mod bounds;
pub mod exact;
mod faces;
mod farthest;
mod hull;
mod mesh;
mod narrow;
mod query;
mod room;
mod shape;
#[cfg(test)]
mod testing;
mod tree;
mod twofold;
mod vector;

pub use bounds::{AABB_MARGIN, Frame, Motion, SPECULATIVE_MARGIN, chord};
pub use hull::{
    HULL_BUILDER_VERSION, HullAsset, HullError, MAX_HULL_CORNERS, MAX_HULL_TRIANGLES, content_hash,
};
pub use mesh::{
    Finding, MAX_MESH_TRIANGLES, MESH_BUILDER_VERSION, MeshAsset, MeshError, MeshReport,
    NO_TRIANGLE,
};
pub use narrow::{
    CAST_LEFT, Cast, CastStatus, Contact, ContactPoint, Distance, DistanceStatus, GJK_MAX_ITER,
    LimitHits, MAX_CONTACT_POINTS, MeshContact, MeshRoom, PairError, Penetration, Posed,
    TOI_MAX_ITER, cast, contact, distance, mesh_contacts, penetration,
};
pub use query::{Beam, Crossing, NoAsset};
pub use room::NoMemory;
pub use shape::{Geometry, NO_ASSET_SLOT, ShapeRecord};
pub use tree::{BoxTrees, Group, TooDeep, Visit};
