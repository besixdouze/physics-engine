//! `phys_ffi`: the C ABI of the engine (`docs/BRIEF.md` section 12, `docs/spec/FFI.md`).
//!
//! **Phase 2 scaffold. This crate is empty.** The library it builds exports no symbol, so
//! there is nothing yet for Unity or any other host to call.
//!
//! Not a core crate. A C ABI needs `unsafe` code for raw pointers
//! (`docs/spec/ARCHITECTURE.md` section 1), so this crate does not forbid it and has no copy
//! of the core lint list.
