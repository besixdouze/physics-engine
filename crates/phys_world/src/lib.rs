//! `phys_world`: the public API, the fixed step, events, snapshots and the state hash
//! (`docs/BRIEF.md` section 12, `docs/spec/ARCHITECTURE.md` sections 1 and 6).
//!
//! **What exists after Phase 3** (`docs/phases/phase-03/PLAN.md`): a world of bodies that
//! move freely. Bodies and shapes with handles, mass properties from the shapes, forces,
//! torques and impulses, the fixed step with its integrator, the state hash, the portable
//! image with its loader for untrusted bytes, the rollback snapshot, and the host's
//! fixed-step accumulator.
//!
//! **What Phase 4 adds** (`docs/phases/phase-04/PLAN.md`): the broad-phase with the
//! candidate pairs of every step, capacities that can be reserved, ray casts and overlap
//! tests, and the world bound. A pair says that two shapes may touch, and nothing acts on it.
//!
//! **What Phase 5 adds** (`docs/phases/phase-05/PLAN.md`): handles as bits and the walk
//! over the body slots, for the C interface; the mass a host sets (`World::set_body_mass`);
//! and `OutOfMemory`: every call that takes memory asks for it and can be refused, and then
//! nothing has changed (`room.rs`).
//!
//! **What Phase 6 adds** (`docs/phases/phase-06/PLAN.md`): `overlap` takes a capsule and a hull as
//! its volume; the trees are arranged anew in every tenth tick; and `World::debug_contacts` shows
//! where shapes touch, computed by `phys_collision::contact`. **Bodies still pass through each
//! other:** no step uses a contact before the solver of Phase 8.
//!
//! **What Phase 7 brings** (`docs/phases/phase-07/PLAN.md`): static triangle meshes as assets
//! (`World::register_mesh`, `World::mesh_report`, `World::create_mesh`). **Until its build run
//! these are signatures only:** every body is `unimplemented!()`.
//!
//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.

#![forbid(unsafe_code)]

mod body;
mod broadphase;
mod config;
mod contacts;
mod error;
mod host;
mod query;
mod room;
mod snapshot;
mod state;
mod world;

pub use body::{
    BodyDesc, BodyHandle, BodyMass, BodyState, BodyType, Material, MeshDesc, ShapeDesc,
    ShapeHandle, ShapeKind, WakeMode,
};
pub use broadphase::{ShapeAabb, ShapePair};
pub use config::{Capacities, WorldConfig};
pub use contacts::DebugContact;
pub use error::{CapacityKind, PhysError};
pub use host::{FixedStep, FrameTicks};
pub use phys_collision::{
    Contact, ContactPoint, Finding, MAX_CONTACT_POINTS, MeshReport, NO_TRIANGLE,
};
pub use phys_math::mass::MassProperties;
pub use phys_math::{Aabb, Mat3, Quat, Vec3};
pub use query::{QueryFilter, Ray, RayHit};
pub use snapshot::{
    AssetHash, AssetId, AssetTable, FieldKind, FieldSchema, PartSchema, RollbackSnapshot,
    SectionSchema, image_schema,
};
pub use world::{BodyInfo, StepReport, World};
