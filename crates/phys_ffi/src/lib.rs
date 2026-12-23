//! `phys_ffi`: the C ABI of the engine (`docs/BRIEF.md` section 12, `docs/spec/FFI.md`).
//!
//! **Build run of Phase 5, in progress.** The conversion between the host's axes and the
//! engine's works ([`convert`]). Every exported function is still an `unimplemented!()` stub
//! (`docs/phases/phase-05/PLAN.md`, sections 3 and 4), so nothing can be called from C yet.
//!
//! Not a core crate. A C ABI needs `unsafe` code for raw pointers
//! (`docs/spec/ARCHITECTURE.md` section 1), so this crate does not forbid it and has no copy
//! of the core lint list. No physics is computed here: the crate checks what it is given,
//! converts axes ([`convert`]) and calls `phys_world`.

#![deny(unsafe_op_in_unsafe_fn)]

pub mod convert;
mod exports;
pub mod types;

pub use exports::{
    phys_abi_version, phys_bodies_copy_states, phys_body_apply_impulse, phys_body_create,
    phys_body_destroy, phys_body_set_mass, phys_debug_force_panic, phys_shape_create,
    phys_shape_destroy, phys_world_create, phys_world_destroy, phys_world_last_error,
    phys_world_state_hash, phys_world_step,
};
