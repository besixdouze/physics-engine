//! `phys_ffi`: the C ABI of the engine (`docs/BRIEF.md` section 12, `docs/spec/FFI.md`).
//!
//! **ABI 1.0, the surface of Phase 5** (`docs/phases/phase-05/PLAN.md` section 4): 14
//! functions to make a world, put bodies with shapes into it, push them, step it, read the
//! poses and learn what went wrong. Unity's C# package calls them; so can any C caller.
//!
//! - [`exports`]: the functions. Each checks what it is given and calls `phys_world`.
//! - [`types`]: the structs that cross the boundary, behind pointers.
//! - [`convert`]: the host's axes to the engine's and back. Only here; C# has none.
//! - `guard`: a panic is caught, poisons its world and becomes a status. None leaves the
//!   library.
//! - `float_env`: a thread whose float settings would change results is told so.
//! - `registry`: the 64 places where worlds live, with one call at a time for each.
//! - `handle`: a handle says its kind and its world, and is never given twice.
//!
//! Not a core crate. A C ABI needs `unsafe` code for raw pointers
//! (`docs/spec/ARCHITECTURE.md` section 1), so this crate does not forbid it and has no copy
//! of the core lint list. No physics is computed here.

#![deny(unsafe_op_in_unsafe_fn)]

// A panic that is caught becomes the status `Panic` and a poisoned world. A build that
// aborts on a panic has nothing to catch: every fault of the engine would end the host's
// process, and in an editor that is the editor (`FFI.md` 4).
#[cfg(panic = "abort")]
compile_error!(
    "phys_ffi must be built with panic = \"unwind\": with panic = \"abort\" a panic inside the \
     engine ends the host's process in place of returning the status Panic (docs/spec/FFI.md 4)."
);

pub mod convert;
mod exports;
mod float_env;
mod guard;
mod handle;
// Public for one acceptance test, which orders its threads (`registry.rs` says why).
#[doc(hidden)]
pub mod registry;
pub mod types;

pub use exports::{
    phys_abi_version, phys_bodies_copy_states, phys_body_apply_impulse, phys_body_create,
    phys_body_destroy, phys_body_set_mass, phys_debug_force_panic, phys_shape_create,
    phys_shape_destroy, phys_world_create, phys_world_destroy, phys_world_last_error,
    phys_world_state_hash, phys_world_step,
};
