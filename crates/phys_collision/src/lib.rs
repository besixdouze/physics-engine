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
//! **Nothing here collides yet**: contacts are Phases 6 and 7.
//!
//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.

#![forbid(unsafe_code)]

mod bounds;
pub mod exact;
mod hull;
mod query;
mod shape;
mod tree;

pub use bounds::{AABB_MARGIN, Frame, Motion, SPECULATIVE_MARGIN, chord};
pub use hull::{
    HULL_BUILDER_VERSION, HullAsset, HullError, MAX_HULL_CORNERS, MAX_HULL_TRIANGLES, content_hash,
};
pub use query::{Beam, Crossing, NoAsset};
pub use shape::{Geometry, NO_ASSET_SLOT, ShapeRecord};
pub use tree::{BoxTrees, Group, TooDeep, Visit};
