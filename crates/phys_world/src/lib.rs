//! `phys_world`: the public API, the fixed step, events, snapshots and the state hash
//! (`docs/BRIEF.md` section 12, `docs/spec/ARCHITECTURE.md` sections 1 and 6).
//!
//! **Phase 3 plan run. This crate has signatures and no implementation.** Every function
//! body is `unimplemented!()`, so every call panics, and nothing in it may be said to work.
//! The signatures are the ones the Phase 3 acceptance tests need
//! (`docs/phases/phase-03/PLAN.md`). The build run writes the bodies.
//!
//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.

#![forbid(unsafe_code)]

mod body;
mod config;
mod error;
mod host;
mod snapshot;
mod world;

pub use body::{
    BodyDesc, BodyHandle, BodyState, BodyType, Material, ShapeDesc, ShapeHandle, ShapeKind,
    WakeMode,
};
pub use config::{Capacities, WorldConfig};
pub use error::{CapacityKind, PhysError};
pub use host::{FixedStep, FrameTicks};
pub use phys_math::mass::MassProperties;
pub use phys_math::{Mat3, Quat, Vec3};
pub use snapshot::{
    AssetHash, AssetId, AssetTable, FieldKind, FieldSchema, PartSchema, RollbackSnapshot,
    SectionSchema, image_schema,
};
pub use world::{StepReport, World};
