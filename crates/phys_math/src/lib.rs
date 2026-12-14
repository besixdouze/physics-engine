//! `phys_math`: vectors, quaternions, matrices, AABB, mass properties and the deterministic
//! math module (`docs/BRIEF.md` section 12, `docs/spec/ARCHITECTURE.md` section 1).
//!
//! What is here since Phase 3 (`docs/phases/phase-03/PLAN.md`): [`Vec3`], [`Quat`] and
//! [`Mat3`], whose sums of products are computed in `f64` and rounded once; [`det`], the
//! deterministic math functions; [`mass`], the mass properties of spheres, boxes,
//! capsules, closed meshes and compounds; and [`fnv`], the one hash function of the engine.
//! Nothing here depends on another crate or calls a
//! `std` math function, so every result has the same bits on every platform
//! (`docs/spec/DETERMINISM.md` 4). [`Aabb`] is the box of the broad-phase; since the Phase 4
//! plan run it is the type only, with no operations yet.
//!
//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.

#![forbid(unsafe_code)]

mod aabb;
pub mod det;
pub mod fnv;
pub mod mass;
mod types;

pub use aabb::Aabb;
pub use types::{Mat3, Quat, Vec3};
