//! `phys_toolkit`: grab, carry, rope, ragdoll and character helpers for co-op games
//! (`docs/BRIEF.md` section 12, `docs/spec/ARCHITECTURE.md` sections 1 and 1.1).
//!
//! **Phase 2 scaffold. This crate is empty.** It has no types and no functions, and nothing
//! in it may be said to work. Code arrives with the phase that first needs it
//! (`docs/ROADMAP.md`).
//!
//! When it has code, it may depend on `phys_world` only, and may use only that crate's
//! public API (`docs/spec/ARCHITECTURE.md` section 1.1).
//!
//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.

#![forbid(unsafe_code)]
