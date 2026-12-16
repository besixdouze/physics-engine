//! The exported functions of ABI version 1.0 (`docs/spec/FFI.md`;
//! `docs/phases/phase-05/PLAN.md` section 4): make a world, put bodies with shapes into it,
//! push them, step it, read the poses, learn what went wrong.
//!
//! Every function but `phys_abi_version` returns a status, the numbers of
//! `docs/spec/ARCHITECTURE.md` 7 (0 is success). A refused call changes nothing and writes to
//! no out-pointer, with one exception: `phys_bodies_copy_states` writes the count it needs
//! together with `BufferTooSmall`.
//!
//! **Plan run of Phase 5: every body is a stub.** The stubs have the ABI string `"C-unwind"`
//! for one reason: a panic that leaves an `extern "C"` function ends the process, so every
//! test that meets a stub would take the whole test binary down and none of them could be
//! reported as failed. **The build run makes them `extern "C"`,** each with its panic guard
//! inside (`FFI.md` 4). For a call that returns, the two are the same calling convention.
//!
//! # Safety
//!
//! The same for every function here: a pointer is null, or it points to memory of the stated
//! type (for a buffer: `capacity * stride` bytes) that nothing else uses during the call. A
//! null pointer, a pointer that is not aligned to 4 bytes, and a `struct_size` the library
//! does not know are `InvalidArgument`. A handle may be any number at all.

use crate::types::{
    PhysBodyDesc, PhysBodyState, PhysErrorDetail, PhysShapeDesc, PhysStepReport, PhysWorldDesc,
};

/// `major << 16 | minor` of the library. Cannot fail.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn phys_abi_version() -> u32 {
    unimplemented!("Phase 5 build run: phys_abi_version")
}

/// Makes a world. `abi_version` is the version the caller was compiled with: another major,
/// or a newer minor, is `VersionMismatch`. A host without room for the capacities gets
/// `OutOfMemory`. At most 64 worlds live at once: one more is `CapacityExceeded`.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn phys_world_create(
    abi_version: u32,
    desc: *const PhysWorldDesc,
    out_world: *mut u64,
) -> u32 {
    let _ = (abi_version, desc, out_world);
    unimplemented!("Phase 5 build run: phys_world_create")
}

/// Frees a world, poisoned or not. Its handle and every handle into it are dead then.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn phys_world_destroy(world: u64) -> u32 {
    let _ = world;
    unimplemented!("Phase 5 build run: phys_world_destroy")
}

/// Advances the world by one fixed tick.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn phys_world_step(world: u64, report: *mut PhysStepReport) -> u32 {
    let _ = (world, report);
    unimplemented!("Phase 5 build run: phys_world_step")
}

/// The state hash (`docs/spec/DETERMINISM.md` 5): of the engine's own state, so the
/// convention does not change it.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn phys_world_state_hash(world: u64, out_hash: *mut u64) -> u32 {
    let _ = (world, out_hash);
    unimplemented!("Phase 5 build run: phys_world_state_hash")
}

/// The last call on this world that failed. A call that succeeds does not clear it, and this
/// call never changes it. Answers in a poisoned world.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn phys_world_last_error(
    world: u64,
    detail: *mut PhysErrorDetail,
) -> u32 {
    let _ = (world, detail);
    unimplemented!("Phase 5 build run: phys_world_last_error")
}

/// Makes a body with no shapes.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn phys_body_create(
    world: u64,
    desc: *const PhysBodyDesc,
    out_body: *mut u64,
) -> u32 {
    let _ = (world, desc, out_body);
    unimplemented!("Phase 5 build run: phys_body_create")
}

/// Destroys a body and its shapes.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn phys_body_destroy(world: u64, body: u64) -> u32 {
    let _ = (world, body);
    unimplemented!("Phase 5 build run: phys_body_destroy")
}

/// Sets the mass of a body in kilograms; 0 takes it from the densities of the shapes again
/// (`phys_world::World::set_body_mass`).
#[unsafe(no_mangle)]
pub extern "C-unwind" fn phys_body_set_mass(world: u64, body: u64, mass: f32) -> u32 {
    let _ = (world, body, mass);
    unimplemented!("Phase 5 build run: phys_body_set_mass")
}

/// Changes the velocities of a body at once by an impulse of `impulse` (3 numbers, kg m/s) at
/// the point `point` (3 numbers) of the world, both in the world's convention
/// (`phys_world::World::apply_impulse`): ignored on a static, a kinematic or a disabled body;
/// `Unsupported` on a dynamic body with neither a shape nor a set mass.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn phys_body_apply_impulse(
    world: u64,
    body: u64,
    impulse: *const f32,
    point: *const f32,
) -> u32 {
    let _ = (world, body, impulse, point);
    unimplemented!("Phase 5 build run: phys_body_apply_impulse")
}

/// Attaches a shape to a body.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn phys_shape_create(
    world: u64,
    body: u64,
    desc: *const PhysShapeDesc,
    out_shape: *mut u64,
) -> u32 {
    let _ = (world, body, desc, out_shape);
    unimplemented!("Phase 5 build run: phys_shape_create")
}

/// Removes a shape from its body.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn phys_shape_destroy(world: u64, shape: u64) -> u32 {
    let _ = (world, shape);
    unimplemented!("Phase 5 build run: phys_shape_destroy")
}

/// Copies one record for every body in use, ascending slot index. `stride` is the distance
/// between two records in bytes: at least 64 and a multiple of 4. If there are more bodies
/// than `capacity`, nothing is copied, `out_count` gets the number needed and the status is
/// `BufferTooSmall`. `out` may be null when `capacity` is 0. Answers in a poisoned world, whose
/// numbers may be NaN.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn phys_bodies_copy_states(
    world: u64,
    out: *mut PhysBodyState,
    capacity: u32,
    stride: u32,
    out_count: *mut u32,
) -> u32 {
    let _ = (world, out, capacity, stride, out_count);
    unimplemented!("Phase 5 build run: phys_bodies_copy_states")
}

/// Panics inside the guard and does nothing else: returns `Panic` and poisons the world. In
/// every build, the released one too, so that what is tested is what ships (`FFI.md` 4). A
/// world that is poisoned already answers `WorldPoisoned`.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn phys_debug_force_panic(world: u64) -> u32 {
    let _ = world;
    unimplemented!("Phase 5 build run: phys_debug_force_panic")
}
