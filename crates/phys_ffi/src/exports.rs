//! The exported functions of ABI version 1.0 (`docs/spec/FFI.md`;
//! `docs/phases/phase-05/PLAN.md` section 4): make a world, put bodies with shapes into it,
//! push them, step it, read the poses, learn what went wrong.
//!
//! Every function but `phys_abi_version` returns a status, the numbers of
//! `docs/spec/ARCHITECTURE.md` 7 (0 is success). A refused call changes nothing and writes to
//! no out-pointer, with one exception: `phys_bodies_copy_states` writes the count it needs
//! together with `BufferTooSmall`.
//!
//! **Every function is `extern "C"` and none lets a panic out.** A function with a world is
//! one call of the guard (`guard.rs`), which catches a panic, poisons that world and returns
//! `Panic`. `phys_world_create` has no world yet and `phys_world_destroy` ends with none:
//! each has its own `catch_unwind`. `phys_abi_version` returns a constant.
//!
//! **The order of the checks** is the same for every call (PLAN.md section 4.2): the world
//! handle, the busy flag, a poisoned world, the float settings of the calling thread (for a
//! call that steps or changes a world), then the pointers and the `struct_size`, then the
//! handle of the body or the shape, then the engine's own checks in its own order. So two
//! faults in one call always give the same status.
//!
//! **No call here takes memory but `phys_world_create`,** and that one asks for it and can be
//! refused: `OutOfMemory`, and no world exists (PLAN.md section 7).
//!
//! No physics is computed here. A call checks what it is given, turns the host's axes into
//! the engine's ([`crate::convert`]) and calls `phys_world`.
//!
//! # Safety
//!
//! The same for every function here: a pointer is null, or it points to memory of the stated
//! type (for a buffer: `capacity * stride` bytes) that nothing else uses during the call. A
//! null pointer, a pointer that is not aligned to 4 bytes, and a `struct_size` the library
//! does not know are `InvalidArgument`. A handle may be any number at all.

use crate::convert::{self, Convention};
use crate::float_env;
use crate::guard::{self, OK, Scope, Use, with_world};
use crate::registry::{Refused, WORLDS};
use crate::types::{
    PHYS_ABI_VERSION, PhysBodyDesc, PhysBodyState, PhysErrorDetail, PhysShapeDesc, PhysStepReport,
    PhysWorldDesc,
};
use phys_world::{
    BodyDesc, BodyInfo, BodyMass, BodyType, Capacities, CapacityKind, Material, PhysError, Quat,
    ShapeDesc, ShapeKind, Vec3, World, WorldConfig,
};
use std::panic::{AssertUnwindSafe, catch_unwind};

// ---------------------------------------------------------------- pointers

/// Whether a pointer can be read or written here: not null, and aligned to 4 bytes. More is
/// not asked of a host, so a field of 8 bytes is read and written unaligned (`FFI.md` 1,
/// rule 6; PLAN.md section 4.1).
fn is_usable<T>(pointer: *const T) -> bool {
    !pointer.is_null() && pointer.addr().is_multiple_of(4)
}

/// Checks a pointer to a struct that begins with its own size (`FFI.md` 1, rule 5). ABI 1.0
/// knows one size of each struct.
///
/// # Safety
/// `pointer` is null or points to a `T`, whose first field is a `u32`.
unsafe fn check_sized<T>(pointer: *const T) -> Result<(), PhysError> {
    if !is_usable(pointer) {
        return Err(PhysError::InvalidArgument);
    }
    // SAFETY: not null, aligned to 4 bytes, and by the caller's word a `T`, which begins
    // with a `u32`.
    let size = unsafe { pointer.cast::<u32>().read() };
    if size as usize == size_of::<T>() {
        Ok(())
    } else {
        Err(PhysError::InvalidArgument)
    }
}

/// Reads a struct that begins with its own size.
///
/// # Safety
/// As [`check_sized`].
unsafe fn read_sized<T: Copy>(pointer: *const T) -> Result<T, PhysError> {
    // SAFETY: the caller's word, passed on.
    unsafe { check_sized(pointer)? };
    // SAFETY: checked above; unaligned, because the address may be a multiple of 4 only.
    Ok(unsafe { pointer.read_unaligned() })
}

/// Reads three numbers.
///
/// # Safety
/// `pointer` is null or points to three `f32`.
unsafe fn read_three(pointer: *const f32) -> Result<[f32; 3], PhysError> {
    if !is_usable(pointer) {
        return Err(PhysError::InvalidArgument);
    }
    // SAFETY: not null, aligned as an `f32` is, and by the caller's word three of them.
    Ok(unsafe { pointer.cast::<[f32; 3]>().read() })
}

// ---------------------------------------------------------------- numbers

fn vec3(v: [f32; 3]) -> Vec3 {
    Vec3::new(v[0], v[1], v[2])
}

fn quat(q: [f32; 4]) -> Quat {
    Quat {
        x: q[0],
        y: q[1],
        z: q[2],
        w: q[3],
    }
}

/// `mass` of the C interface: 0 is "from the shapes", either zero. Everything else goes to
/// the engine as a set mass, which refuses what is not positive and finite.
fn mass_of(mass: f32) -> BodyMass {
    if mass == 0.0 {
        BodyMass::FromShapes
    } else {
        BodyMass::Total(mass)
    }
}

/// A size that the kind of shape does not use must be 0: anything else is a mistake of the
/// caller (PLAN.md section 4.2).
fn unused(size: f32) -> Result<(), PhysError> {
    if size == 0.0 {
        Ok(())
    } else {
        Err(PhysError::InvalidArgument)
    }
}

/// `CapacityExceeded`, for the 65th world. A call without a world has no record of its
/// error, so there is no kind and no count to give with it: the number is all there is.
const NO_PLACE: u32 = 3;

/// Whether a caller that was compiled with `caller` can use this library: the same major,
/// and a minor that is not newer (`FFI.md` 1, rule 8).
fn takes_version(caller: u32) -> bool {
    // With the majors equal, a number that is no larger is a minor that is no newer.
    caller >> 16 == PHYS_ABI_VERSION >> 16 && caller <= PHYS_ABI_VERSION
}

/// One record of `phys_bodies_copy_states`, in the world's convention.
fn state_record(scope: &Scope<'_>, info: &BodyInfo) -> PhysBodyState {
    let (convention, state) = (scope.convention, &info.state);
    let (p, q) = (state.position, state.rotation);
    let (v, w) = (state.linear_velocity, state.angular_velocity);
    PhysBodyState {
        body: scope.name_body(info.body),
        position: convert::vector(convention, [p.x, p.y, p.z]),
        rotation: convert::rotation(convention, [q.x, q.y, q.z, q.w]),
        linear_velocity: convert::vector(convention, [v.x, v.y, v.z]),
        angular_velocity: convert::axial(convention, [w.x, w.y, w.z]),
        flags: info.body_type.code()
            | (u32::from(info.enabled) << 2)
            | (u32::from(state.asleep) << 3),
    }
}

// ---------------------------------------------------------------- the library and its worlds

/// `major << 16 | minor` of the library. Cannot fail.
#[unsafe(no_mangle)]
pub extern "C" fn phys_abi_version() -> u32 {
    PHYS_ABI_VERSION
}

/// Makes a world. `abi_version` is the version the caller was compiled with: another major,
/// or a newer minor, is `VersionMismatch`. A host without room for the capacities gets
/// `OutOfMemory`. At most 64 worlds live at once: one more is `CapacityExceeded`.
///
/// The checks, in this order: the version; the float settings of the calling thread
/// (`FpEnvironment`); the pointers and the `struct_size`; the convention (`Unsupported` for
/// a number that is neither 0 nor 1); a free place; then the
/// engine's own (`InvalidArgument` for a tick or a substep count of 0, a gravity that is not
/// finite or a capacity above 2^24; `OutOfMemory`).
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phys_world_create(
    abi_version: u32,
    desc: *const PhysWorldDesc,
    out_world: *mut u64,
) -> u32 {
    let made = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the caller's word, passed on.
        unsafe { create_world(abi_version, desc, out_world) }
    }));
    match made {
        Ok(status) => status,
        Err(payload) => {
            guard::let_go(payload);
            PhysError::Panic.code()
        }
    }
}

/// # Safety
/// As `phys_world_create`.
unsafe fn create_world(abi_version: u32, desc: *const PhysWorldDesc, out_world: *mut u64) -> u32 {
    if !takes_version(abi_version) {
        return PhysError::VersionMismatch.code();
    }
    // Making a world changes one, and its gravity is turned here (`DETERMINISM.md` 2, row 12).
    if !float_env::is_default() {
        return PhysError::FpEnvironment.code();
    }
    if !is_usable(out_world) {
        return PhysError::InvalidArgument.code();
    }
    // SAFETY: the caller's word, passed on.
    let desc = match unsafe { read_sized(desc) } {
        Ok(desc) => desc,
        Err(error) => return error.code(),
    };
    let convention = match desc.convention {
        0 => Convention::Engine,
        1 => Convention::Unity,
        // 2 is kept free for Unreal (`FFI.md` 9).
        _ => return PhysError::Unsupported.code(),
    };
    let config = WorldConfig {
        tick_nanos: desc.tick_nanos,
        substeps: desc.substeps,
        gravity: vec3(convert::vector(convention, desc.gravity)),
        capacities: Capacities {
            bodies: desc.max_bodies,
            shapes: desc.max_shapes,
            assets: desc.max_assets,
            pairs: desc.max_pairs,
        },
    };
    let Some(mut held) = WORLDS.hold_free() else {
        return NO_PLACE;
    };
    // The world is made where nobody can see it, and moved into its place whole. A refusal
    // leaves the place as it was: dropping `held` gives it back.
    let world = match World::new(&config) {
        Ok(world) => world,
        Err(error) => return error.code(),
    };
    let handle = held.open(world, convention);
    drop(held);
    // SAFETY: checked above: not null and aligned to 4 bytes; by the caller's word a `u64`.
    unsafe { out_world.write_unaligned(handle) };
    OK
}

/// Frees a world, poisoned or not. Its handle and every handle into it are dead then, for
/// the life of the process.
#[unsafe(no_mangle)]
pub extern "C" fn phys_world_destroy(world: u64) -> u32 {
    let ended = catch_unwind(|| {
        let mut held = match WORLDS.hold(world) {
            Ok(held) => held,
            Err(Refused::NoSuchWorld) => return PhysError::InvalidHandle.code(),
            Err(Refused::Busy) => return PhysError::Busy.code(),
        };
        let gone = held.close();
        // The place is free before the memory is: a panic in a `Drop` cannot keep it.
        drop(held);
        drop(gone);
        OK
    });
    match ended {
        Ok(status) => status,
        Err(payload) => {
            guard::let_go(payload);
            PhysError::Panic.code()
        }
    }
}

/// Advances the world by one fixed tick.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phys_world_step(world: u64, report: *mut PhysStepReport) -> u32 {
    with_world(&WORLDS, world, Use::Change, |scope| {
        // SAFETY: the caller's word, passed on.
        unsafe { check_sized(report.cast_const())? };
        let step = scope.world.step()?;
        let out = PhysStepReport {
            struct_size: size_of::<PhysStepReport>() as u32,
            awake_bodies: step.awake_bodies,
            retired_slots: step.retired_slots,
            pairs: step.pairs,
            out_of_range_bodies: step.out_of_range_bodies,
            reserved: 0,
            tick: scope.world.tick(),
        };
        // SAFETY: checked above; unaligned, because the address may be a multiple of 4 only.
        unsafe { report.write_unaligned(out) };
        Ok(())
    })
}

/// The state hash (`docs/spec/DETERMINISM.md` 5): of the engine's own state, so the
/// convention does not change it.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phys_world_state_hash(world: u64, out_hash: *mut u64) -> u32 {
    with_world(&WORLDS, world, Use::Read, |scope| {
        if !is_usable(out_hash) {
            return Err(PhysError::InvalidArgument);
        }
        let hash = scope.world.state_hash()?;
        // SAFETY: checked above; by the caller's word a `u64`, written unaligned.
        unsafe { out_hash.write_unaligned(hash) };
        Ok(())
    })
}

/// The last call on this world that failed. A call that succeeds does not clear it, and this
/// call never changes it. Answers in a poisoned world.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phys_world_last_error(world: u64, detail: *mut PhysErrorDetail) -> u32 {
    with_world(&WORLDS, world, Use::Report, |scope| {
        // SAFETY: the caller's word, passed on.
        unsafe { check_sized(detail.cast_const())? };
        // SAFETY: checked above; unaligned, because the address may be a multiple of 4 only.
        unsafe { detail.write_unaligned(scope.error.detail()) };
        Ok(())
    })
}

// ---------------------------------------------------------------- bodies

/// Makes a body with no shapes.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phys_body_create(
    world: u64,
    desc: *const PhysBodyDesc,
    out_body: *mut u64,
) -> u32 {
    with_world(&WORLDS, world, Use::Change, |scope| {
        if !is_usable(out_body) {
            return Err(PhysError::InvalidArgument);
        }
        // SAFETY: the caller's word, passed on.
        let desc = unsafe { read_sized(desc)? };
        let body_type = match desc.body_type {
            0 => BodyType::Static,
            1 => BodyType::Kinematic,
            2 => BodyType::Dynamic,
            _ => return Err(PhysError::InvalidArgument),
        };
        let enabled = match desc.enabled {
            0 => false,
            1 => true,
            _ => return Err(PhysError::InvalidArgument),
        };
        let convention = scope.convention;
        let engine = BodyDesc {
            mass: mass_of(desc.mass),
            body_type,
            position: vec3(convert::vector(convention, desc.position)),
            rotation: quat(convert::rotation(convention, desc.rotation)),
            linear_velocity: vec3(convert::vector(convention, desc.linear_velocity)),
            angular_velocity: vec3(convert::axial(convention, desc.angular_velocity)),
            gravity_scale: desc.gravity_scale,
            linear_damping: desc.linear_damping,
            angular_damping: desc.angular_damping,
            enabled,
            user_tag: desc.user_tag,
        };
        scope.room_for_a_handle(CapacityKind::Bodies)?;
        let body = scope.world.create_body(&engine)?;
        let handle = scope.give_body(body);
        // SAFETY: checked above; by the caller's word a `u64`, written unaligned.
        unsafe { out_body.write_unaligned(handle) };
        Ok(())
    })
}

/// Destroys a body and its shapes.
#[unsafe(no_mangle)]
pub extern "C" fn phys_body_destroy(world: u64, body: u64) -> u32 {
    with_world(&WORLDS, world, Use::Change, |scope| {
        let body = scope.body(body)?;
        scope.world.destroy_body(body)
    })
}

/// Sets the mass of a body in kilograms; 0 takes it from the densities of the shapes again
/// (`phys_world::World::set_body_mass`).
#[unsafe(no_mangle)]
pub extern "C" fn phys_body_set_mass(world: u64, body: u64, mass: f32) -> u32 {
    with_world(&WORLDS, world, Use::Change, |scope| {
        let body = scope.body(body)?;
        scope.world.set_body_mass(body, mass_of(mass))
    })
}

/// Changes the velocities of a body at once by an impulse of `impulse` (3 numbers, kg m/s) at
/// the point `point` (3 numbers) of the world, both in the world's convention
/// (`phys_world::World::apply_impulse`): ignored on a static, a kinematic or a disabled body;
/// `Unsupported` on a dynamic body with neither a shape nor a set mass.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phys_body_apply_impulse(
    world: u64,
    body: u64,
    impulse: *const f32,
    point: *const f32,
) -> u32 {
    with_world(&WORLDS, world, Use::Change, |scope| {
        // SAFETY: the caller's word, passed on, for both.
        let (impulse, point) = unsafe { (read_three(impulse)?, read_three(point)?) };
        let body = scope.body(body)?;
        let convention = scope.convention;
        scope.world.apply_impulse(
            body,
            vec3(convert::vector(convention, impulse)),
            vec3(convert::vector(convention, point)),
        )
    })
}

// ---------------------------------------------------------------- shapes

/// Attaches a shape to a body.
///
/// After the pointers and the body: a kind above 3 is `InvalidArgument`; a hull (3) is
/// `Unsupported`; a size that the kind does not use and that is not 0 is `InvalidArgument`;
/// then the engine's own checks.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phys_shape_create(
    world: u64,
    body: u64,
    desc: *const PhysShapeDesc,
    out_shape: *mut u64,
) -> u32 {
    with_world(&WORLDS, world, Use::Change, |scope| {
        if !is_usable(out_shape) {
            return Err(PhysError::InvalidArgument);
        }
        // SAFETY: the caller's word, passed on.
        let desc = unsafe { read_sized(desc)? };
        // The body before the numbers (PLAN.md section 4.2). The engine asks again when it
        // makes the shape; this question comes before the kind is looked at.
        let body = scope.body(body)?;
        scope.world.body_state(body)?;
        let size = desc.size;
        let kind = match desc.kind {
            0 => {
                unused(size[1])?;
                unused(size[2])?;
                ShapeKind::Sphere { radius: size[0] }
            }
            1 => ShapeKind::Box {
                half_extents: vec3(size),
            },
            2 => {
                unused(size[2])?;
                ShapeKind::Capsule {
                    half_height: size[0],
                    radius: size[1],
                }
            }
            // A hull needs an asset, and assets do not cross this ABI before Phase 11.
            3 => return Err(PhysError::Unsupported),
            _ => return Err(PhysError::InvalidArgument),
        };
        let convention = scope.convention;
        let engine = ShapeDesc {
            kind,
            local_position: vec3(convert::vector(convention, desc.local_position)),
            local_rotation: quat(convert::rotation(convention, desc.local_rotation)),
            density: desc.density,
            material: Material {
                static_friction: desc.static_friction,
                kinetic_friction: desc.kinetic_friction,
                restitution: desc.restitution,
            },
        };
        scope.room_for_a_handle(CapacityKind::Shapes)?;
        let shape = scope.world.create_shape(body, &engine)?;
        let handle = scope.give_shape(shape);
        // SAFETY: checked above; by the caller's word a `u64`, written unaligned.
        unsafe { out_shape.write_unaligned(handle) };
        Ok(())
    })
}

/// Removes a shape from its body.
#[unsafe(no_mangle)]
pub extern "C" fn phys_shape_destroy(world: u64, shape: u64) -> u32 {
    with_world(&WORLDS, world, Use::Change, |scope| {
        let shape = scope.shape(shape)?;
        scope.world.destroy_shape(shape)
    })
}

// ---------------------------------------------------------------- the poses

/// Copies one record for every body in use, ascending slot index. `stride` is the distance
/// between two records in bytes: at least 64 and a multiple of 4. If there are more bodies
/// than `capacity`, nothing is copied, `out_count` gets the number needed and the status is
/// `BufferTooSmall`. `out` may be null when `capacity` is 0: it is not looked at then.
/// Answers in a poisoned world, whose numbers may be NaN.
///
/// # Safety
/// See the module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phys_bodies_copy_states(
    world: u64,
    out: *mut PhysBodyState,
    capacity: u32,
    stride: u32,
    out_count: *mut u32,
) -> u32 {
    with_world(&WORLDS, world, Use::Copy, |scope| {
        let record_bytes = size_of::<PhysBodyState>() as u32;
        let stride_ok = stride >= record_bytes && stride.is_multiple_of(4);
        let out_ok = capacity == 0 || is_usable(out);
        if !is_usable(out_count) || !stride_ok || !out_ok {
            return Err(PhysError::InvalidArgument);
        }
        let count = scope.world.in_use(CapacityKind::Bodies);
        if count > capacity {
            // SAFETY: checked above: not null and aligned as a `u32` is; by the caller's
            // word a `u32`.
            unsafe { out_count.write(count) };
            return Err(PhysError::BufferTooSmall {
                needed: u64::from(count),
            });
        }
        let mut copied = 0u32;
        for slot in 0..scope.world.body_slots() {
            let Some(info) = scope.world.body_at(slot) else {
                continue;
            };
            // Never past the room that was counted, whatever the two walks say.
            assert!(copied < count, "more bodies than were counted");
            let record = state_record(scope, &info);
            // SAFETY: `out` is not null and is aligned to 4 bytes (checked above, because
            // `capacity` is not 0 here), and by the caller's word it has
            // `capacity * stride` bytes. `copied < count <= capacity` and `stride >= 64`,
            // so the 64 bytes at `copied * stride` are inside, and the product is no
            // larger than the size of that memory. Unaligned, because the address is a
            // multiple of 4 only.
            unsafe {
                out.cast::<u8>()
                    .add(copied as usize * stride as usize)
                    .cast::<PhysBodyState>()
                    .write_unaligned(record);
            }
            copied += 1;
        }
        // SAFETY: as above, for the count.
        unsafe { out_count.write(copied) };
        Ok(())
    })
}

// ---------------------------------------------------------------- for the tests of the guard

/// Panics inside the guard and does nothing else: returns `Panic` and poisons the world. In
/// every build, the released one too, so that what is tested is what ships (`FFI.md` 4). A
/// world that is poisoned already answers `WorldPoisoned`.
#[unsafe(no_mangle)]
pub extern "C" fn phys_debug_force_panic(world: u64) -> u32 {
    with_world(&WORLDS, world, Use::Change, |_| -> Result<(), PhysError> {
        panic!("phys_debug_force_panic: the panic that the host asked for")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::PhysWorldDesc;

    fn world_desc(convention: u32) -> PhysWorldDesc {
        PhysWorldDesc {
            struct_size: 48,
            convention,
            tick_nanos: 16_666_667,
            substeps: 4,
            gravity: [0.0, -9.81, 0.0],
            max_bodies: 8,
            max_shapes: 8,
            max_assets: 0,
            max_pairs: 16,
        }
    }

    fn body_desc() -> PhysBodyDesc {
        PhysBodyDesc {
            struct_size: 88,
            body_type: 2,
            user_tag: 0,
            position: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            linear_velocity: [0.0; 3],
            angular_velocity: [0.0; 3],
            gravity_scale: 1.0,
            linear_damping: 0.0,
            angular_damping: 0.0,
            mass: 0.0,
            enabled: 1,
        }
    }

    fn shape_desc(kind: u32, size: [f32; 3]) -> PhysShapeDesc {
        PhysShapeDesc {
            struct_size: 64,
            kind,
            size,
            local_position: [0.0; 3],
            local_rotation: [0.0, 0.0, 0.0, 1.0],
            density: 1000.0,
            static_friction: 0.6,
            kinetic_friction: 0.6,
            restitution: 0.0,
        }
    }

    fn make_world(convention: u32) -> u64 {
        let mut world = 0u64;
        // SAFETY: both pointers are to living values of the declared types.
        let status =
            unsafe { phys_world_create(PHYS_ABI_VERSION, &world_desc(convention), &mut world) };
        assert_eq!(status, OK);
        world
    }

    fn make_body(world: u64, desc: &PhysBodyDesc) -> u64 {
        let mut body = 0u64;
        // SAFETY: both pointers are to living values of the declared types.
        assert_eq!(unsafe { phys_body_create(world, desc, &mut body) }, OK);
        body
    }

    fn hash(world: u64) -> u64 {
        let mut hash = 0u64;
        // SAFETY: the pointer is to a living value of the declared type.
        assert_eq!(unsafe { phys_world_state_hash(world, &mut hash) }, OK);
        hash
    }

    #[test]
    fn a_caller_of_the_same_major_and_no_newer_minor_is_taken() {
        assert_eq!(phys_abi_version(), 0x0001_0000);
        // Written out for 1.0: the same major, and the minor 0.
        for caller in 0..=0x0004_0000u32 {
            assert_eq!(takes_version(caller), caller == 0x0001_0000, "{caller:#x}");
        }
        for caller in [0xFFFF_0000, 0x0001_FFFF, u32::MAX, 0x8001_0000] {
            assert!(!takes_version(caller), "{caller:#x}");
        }
        // The one status that is written here as a number.
        let full = PhysError::CapacityExceeded {
            kind: CapacityKind::Bodies,
            needed: 0,
        };
        assert_eq!(NO_PLACE, full.code());
    }

    #[test]
    fn either_zero_is_the_mass_of_the_shapes() {
        assert_eq!(mass_of(0.0), BodyMass::FromShapes);
        assert_eq!(mass_of(-0.0), BodyMass::FromShapes);
        for mass in [f32::MIN_POSITIVE, 1.0, -1.0, f32::INFINITY, 1.0e-45] {
            assert_eq!(mass_of(mass), BodyMass::Total(mass));
        }
        // A NaN is not 0: it goes to the engine, which refuses it.
        assert!(matches!(mass_of(f32::NAN), BodyMass::Total(m) if m.is_nan()));

        // Through the calls: a set mass changes the hash, either zero takes it back.
        let world = make_world(1);
        let body = make_body(world, &body_desc());
        let mut shape = 0u64;
        let a_box = shape_desc(1, [0.5, 1.0, 1.5]);
        // SAFETY: both pointers are to living values of the declared types.
        assert_eq!(
            unsafe { phys_shape_create(world, body, &a_box, &mut shape) },
            OK
        );
        let from_shapes = hash(world);
        for zero in [0.0f32, -0.0] {
            assert_eq!(phys_body_set_mass(world, body, 3.0), OK);
            assert_ne!(hash(world), from_shapes);
            assert_eq!(phys_body_set_mass(world, body, zero), OK);
            assert_eq!(hash(world), from_shapes, "a mass of {zero:?}");
        }
        assert_eq!(phys_world_destroy(world), OK);
    }

    #[test]
    fn a_size_that_the_kind_does_not_use_must_be_zero() {
        let world = make_world(0);
        let body = make_body(world, &body_desc());
        // The status; a call that is refused must leave the place for the handle as it was.
        let create = |kind: u32, size: [f32; 3]| {
            let (desc, mut out) = (shape_desc(kind, size), 77u64);
            // SAFETY: both pointers are to living values of the declared types.
            let status = unsafe { phys_shape_create(world, body, &desc, &mut out) };
            assert_eq!(status == OK, out != 77, "status {status}, handle {out:#x}");
            status
        };
        for other in [1.0f32, -1.0, 1.0e-30, f32::NAN, f32::INFINITY] {
            assert_eq!(create(0, [0.5, other, 0.0]), 2, "a sphere, {other}");
            assert_eq!(create(0, [0.5, 0.0, other]), 2, "a sphere, {other}");
            assert_eq!(create(2, [0.5, 0.25, other]), 2, "a capsule, {other}");
        }
        // Either zero is 0, and a box uses all three.
        assert_eq!(create(0, [0.5, -0.0, 0.0]), OK);
        assert_eq!(create(2, [0.5, 0.25, -0.0]), OK);
        assert_eq!(create(1, [0.5, 0.25, 0.125]), OK);
        // A hull is not of this ABI yet, and there is no kind above it.
        assert_eq!(create(3, [0.5, 0.0, 0.0]), 14);
        assert_eq!(create(4, [0.5, 0.0, 0.0]), 2);
        assert_eq!(phys_world_destroy(world), OK);
    }

    #[test]
    fn a_count_query_does_not_look_at_the_buffer() {
        let world = make_world(1);
        let mut count = 77u32;
        // Any address at all, with room for nothing.
        for out in [
            core::ptr::null_mut(),
            core::ptr::without_provenance_mut::<PhysBodyState>(1),
        ] {
            // SAFETY: `capacity` is 0, so the buffer has no bytes; the count is a living `u32`.
            let status = unsafe { phys_bodies_copy_states(world, out, 0, 64, &mut count) };
            assert_eq!((status, count), (OK, 0), "an empty world");
        }
        let bodies = [
            make_body(world, &body_desc()),
            make_body(world, &body_desc()),
        ];
        // SAFETY: as above.
        let status =
            unsafe { phys_bodies_copy_states(world, core::ptr::null_mut(), 0, 64, &mut count) };
        assert_eq!((status, count), (6, 2), "two bodies and room for none");
        // With room, the records name the bodies in the order of their slots.
        let mut records = [PhysBodyState {
            body: 0,
            position: [9.0; 3],
            rotation: [9.0; 4],
            linear_velocity: [9.0; 3],
            angular_velocity: [9.0; 3],
            flags: 9,
        }; 3];
        // SAFETY: the buffer holds three records of 64 bytes.
        let status =
            unsafe { phys_bodies_copy_states(world, records.as_mut_ptr(), 3, 64, &mut count) };
        assert_eq!((status, count), (OK, 2));
        assert_eq!([records[0].body, records[1].body], bodies);
        // Dynamic (2), enabled (4), awake.
        assert_eq!((records[0].flags, records[1].flags), (6, 6));
        assert_eq!(
            (records[2].body, records[2].flags),
            (0, 9),
            "past the count"
        );
        assert_eq!(phys_world_destroy(world), OK);
    }

    /// Two things a host cannot bring about through the 14 functions, and that the library must
    /// report all the same: a body that sleeps, and a slot that is used up. So the test reaches
    /// into the registry and puts them there. What it looks at is what the host is told.
    #[test]
    fn a_sleeping_body_and_a_retired_slot_are_reported() {
        let world = make_world(1);
        let bodies = [0; 3].map(|_: i32| make_body(world, &body_desc()));
        let flags = || {
            let empty = PhysBodyState {
                body: 0,
                position: [0.0; 3],
                rotation: [0.0; 4],
                linear_velocity: [0.0; 3],
                angular_velocity: [0.0; 3],
                flags: 0,
            };
            let (mut records, mut count) = ([empty; 3], 0u32);
            // SAFETY: the buffer holds three records of 64 bytes.
            let status =
                unsafe { phys_bodies_copy_states(world, records.as_mut_ptr(), 3, 64, &mut count) };
            assert_eq!(status, OK);
            records.map(|record| record.flags)
        };
        assert_eq!(flags(), [6, 6, 6], "dynamic, enabled, awake");
        let inside = |change: &dyn Fn(&mut World)| {
            let mut held = WORLDS.hold(world).expect("nobody uses this world");
            change(held.entry().world.as_mut().expect("a living world"));
        };
        inside(&|engine| {
            let second = engine.body_at(1).expect("the second body").body;
            engine.set_asleep(second, true).expect("alive");
        });
        assert_eq!(flags(), [6, 6 | 8, 6], "the second one sleeps");

        // The same world, loaded from an image that says that the first body's slot was used
        // more than four thousand million times: one more destroy and it is retired.
        inside(&|engine| {
            let mut bytes = vec![0u8; 1 << 16];
            let length = engine.write_image(&mut bytes).expect("room");
            bytes.truncate(length);
            // `docs/spec/SNAPSHOT.md` 2 and 4: the table entry of section 4 (the bodies) is at 40
            // + 3 * 24 and has the offset at 8; after a count of 4 bytes the first record begins
            // with its generation.
            let at = 40 + 3 * 24 + 8;
            let section = u64::from_le_bytes(bytes[at..at + 8].try_into().expect("8 bytes"));
            let generation = section as usize + 4;
            assert_eq!(bytes[generation..generation + 4], 1u32.to_le_bytes());
            bytes[generation..generation + 4].copy_from_slice(&(u32::MAX - 1).to_le_bytes());
            let assets = phys_world::AssetTable::new(0).expect("an empty table");
            let capacities = engine.config().capacities;
            *engine = World::read_image(&bytes, &assets, &capacities).expect("a good image");
        });
        let retired = || {
            let mut report = PhysStepReport {
                struct_size: 32,
                awake_bodies: 0,
                retired_slots: 77,
                pairs: 0,
                out_of_range_bodies: 0,
                reserved: 0,
                tick: 0,
            };
            // SAFETY: the pointer is to a living value of the declared type.
            assert_eq!(unsafe { phys_world_step(world, &mut report) }, OK);
            report.retired_slots
        };
        assert_eq!(retired(), 0);
        inside(&|engine| {
            let first = engine.body_at(0).expect("the first body").body;
            engine.destroy_body(first).expect("alive");
        });
        assert_eq!(retired(), 1);
        assert_eq!(phys_body_destroy(world, bodies[2]), OK, "the others live");
        assert_eq!(phys_world_destroy(world), OK);
    }

    #[test]
    fn a_destroyed_world_takes_no_call() {
        let world = make_world(1);
        let body = make_body(world, &body_desc());
        assert_eq!(phys_world_destroy(world), OK);
        assert_eq!(phys_world_destroy(world), 1);
        assert_eq!(phys_body_destroy(world, body), 1);
        assert_eq!(phys_body_set_mass(world, body, 1.0), 1);
        assert_eq!(phys_debug_force_panic(world), 1);
        let mut hash = 77u64;
        // SAFETY: the pointer is to a living value of the declared type.
        assert_eq!(unsafe { phys_world_state_hash(world, &mut hash) }, 1);
        assert_eq!(hash, 77);
    }
}
