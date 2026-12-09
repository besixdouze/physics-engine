//! `phys_math`: vectors, quaternions, matrices, AABB, mass properties and the deterministic
//! math module (`docs/BRIEF.md` section 12, `docs/spec/ARCHITECTURE.md` section 1).
//!
//! **Phase 3 plan run. This crate has signatures and no implementation.** Every function
//! body is `unimplemented!()`, so every call panics, and nothing in it may be said to work.
//! The signatures are the ones the Phase 3 acceptance tests need
//! (`docs/phases/phase-03/PLAN.md`). The build run writes the bodies.
//!
//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.

#![forbid(unsafe_code)]

pub mod det;
pub mod mass;
mod types;

pub use types::{Mat3, Quat, Vec3};
