//! The C interface as a C caller sees it: every function declared here by its exported name,
//! every struct and number written from `docs/phases/phase-05/PLAN.md` section 4 and
//! `docs/spec/FFI.md`, and nothing taken from the Rust types of `phys_ffi`. So an exported
//! name, a field, an offset or a number that the crate changes is a failing test and not a
//! silent change of both sides.
//!
//! `use phys_ffi as _` only links the library.
//!
//! The functions are declared `extern "C-unwind"`. For a call that returns, that is the C
//! calling convention. If a panic leaves the library (the plan run's stubs do it, and so
//! would an export that has no guard and is not `extern "C"`), the test fails with the panic's
//! message in place of undefined behaviour.

use phys_ffi as _;

pub const VERSION: u32 = 0x0001_0000;

// docs/spec/ARCHITECTURE.md 7.
pub const OK: u32 = 0;
pub const INVALID_HANDLE: u32 = 1;
pub const INVALID_ARGUMENT: u32 = 2;
pub const CAPACITY_EXCEEDED: u32 = 3;
pub const WORLD_POISONED: u32 = 4;
pub const BUSY: u32 = 5;
pub const BUFFER_TOO_SMALL: u32 = 6;
pub const VERSION_MISMATCH: u32 = 8;
pub const PANIC: u32 = 12;
pub const FP_ENVIRONMENT: u32 = 13;
pub const UNSUPPORTED: u32 = 14;
pub const OUT_OF_MEMORY: u32 = 15;

/// `WorldDesc::convention`.
pub const ENGINE: u32 = 0;
pub const UNITY: u32 = 1;

/// `BodyDesc::body_type`, and bits 0 and 1 of `BodyState::flags`.
pub const STATIC: u32 = 0;
pub const KINEMATIC: u32 = 1;
pub const DYNAMIC: u32 = 2;
/// Bit 2 of `BodyState::flags`.
pub const ENABLED: u32 = 4;

pub const SPHERE: u32 = 0;
pub const BOX: u32 = 1;
pub const CAPSULE: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WorldDesc {
    pub struct_size: u32,
    pub convention: u32,
    pub tick_nanos: u64,
    pub substeps: u32,
    pub gravity: [f32; 3],
    pub max_bodies: u32,
    pub max_shapes: u32,
    pub max_assets: u32,
    pub max_pairs: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct BodyDesc {
    pub struct_size: u32,
    pub body_type: u32,
    pub user_tag: u64,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub linear_velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
    pub gravity_scale: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub mass: f32,
    pub enabled: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ShapeDesc {
    pub struct_size: u32,
    pub kind: u32,
    pub size: [f32; 3],
    pub local_position: [f32; 3],
    pub local_rotation: [f32; 4],
    pub density: f32,
    pub static_friction: f32,
    pub kinetic_friction: f32,
    pub restitution: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct BodyState {
    pub body: u64,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub linear_velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct StepReport {
    pub struct_size: u32,
    pub awake_bodies: u32,
    pub retired_slots: u32,
    pub pairs: u32,
    pub out_of_range_bodies: u32,
    pub reserved: u32,
    pub tick: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ErrorDetail {
    pub struct_size: u32,
    pub status: u32,
    pub capacity_kind: u32,
    pub reserved: u32,
    pub needed: u64,
    pub offset: u64,
    pub message: [u8; 224],
}

// The sizes of PLAN.md section 4, where the fields are listed with their offsets. A struct
// of this file that does not have them is a mistake of this file.
const _: () = assert!(size_of::<WorldDesc>() == 48);
const _: () = assert!(size_of::<BodyDesc>() == 88);
const _: () = assert!(size_of::<ShapeDesc>() == 64);
const _: () = assert!(size_of::<BodyState>() == 64);
const _: () = assert!(size_of::<StepReport>() == 32);
const _: () = assert!(size_of::<ErrorDetail>() == 256);

// SAFETY: the signatures are those of PLAN.md section 4.
unsafe extern "C-unwind" {
    pub fn phys_abi_version() -> u32;
    pub fn phys_world_create(abi_version: u32, desc: *const WorldDesc, out_world: *mut u64) -> u32;
    pub fn phys_world_destroy(world: u64) -> u32;
    pub fn phys_world_step(world: u64, report: *mut StepReport) -> u32;
    pub fn phys_world_state_hash(world: u64, out_hash: *mut u64) -> u32;
    pub fn phys_world_last_error(world: u64, detail: *mut ErrorDetail) -> u32;
    pub fn phys_body_create(world: u64, desc: *const BodyDesc, out_body: *mut u64) -> u32;
    pub fn phys_body_destroy(world: u64, body: u64) -> u32;
    pub fn phys_body_set_mass(world: u64, body: u64, mass: f32) -> u32;
    pub fn phys_body_apply_impulse(
        world: u64,
        body: u64,
        impulse: *const f32,
        point: *const f32,
    ) -> u32;
    pub fn phys_shape_create(
        world: u64,
        body: u64,
        desc: *const ShapeDesc,
        out_shape: *mut u64,
    ) -> u32;
    pub fn phys_shape_destroy(world: u64, shape: u64) -> u32;
    pub fn phys_bodies_copy_states(
        world: u64,
        out: *mut BodyState,
        capacity: u32,
        stride: u32,
        out_count: *mut u32,
    ) -> u32;
    pub fn phys_debug_force_panic(world: u64) -> u32;
}

// ---------------------------------------------------------------- descriptions

/// A world at 60 Hz with Earth's gravity, the engine's default substeps and little room.
pub fn world_desc(convention: u32) -> WorldDesc {
    WorldDesc {
        struct_size: 48,
        convention,
        tick_nanos: 16_666_667,
        substeps: 4,
        gravity: [0.0, -9.81, 0.0],
        max_bodies: 16,
        max_shapes: 16,
        max_assets: 1,
        max_pairs: 256,
    }
}

/// A dynamic, enabled body at the origin, at rest, whose mass comes from its shapes.
pub fn body_desc() -> BodyDesc {
    BodyDesc {
        struct_size: 88,
        body_type: DYNAMIC,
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

/// A box of 1 x 2 x 3 m at the body's origin: three different moments.
pub fn shape_desc() -> ShapeDesc {
    ShapeDesc {
        struct_size: 64,
        kind: BOX,
        size: [0.5, 1.0, 1.5],
        local_position: [0.0; 3],
        local_rotation: [0.0, 0.0, 0.0, 1.0],
        density: 1000.0,
        static_friction: 0.6,
        kinetic_friction: 0.6,
        restitution: 0.0,
    }
}

pub const NO_STATE: BodyState = BodyState {
    body: 0,
    position: [0.0; 3],
    rotation: [0.0; 4],
    linear_velocity: [0.0; 3],
    angular_velocity: [0.0; 3],
    flags: 0,
};

/// An empty report with its size filled in, as the caller hands it over.
pub fn step_report() -> StepReport {
    StepReport {
        struct_size: 32,
        awake_bodies: 0,
        retired_slots: 0,
        pairs: 0,
        out_of_range_bodies: 0,
        reserved: 0,
        tick: 0,
    }
}

/// An error detail with its size filled in and a message that no zero ends yet.
pub fn error_detail() -> ErrorDetail {
    ErrorDetail {
        struct_size: 256,
        status: 0,
        capacity_kind: 0,
        reserved: 0,
        needed: 0,
        offset: 0,
        message: [0xFF; 224],
    }
}

// ---------------------------------------------------------------- calls that must succeed

/// Makes a world, or says which status the library gave. A handle is never 0.
pub fn try_world(desc: &WorldDesc) -> Result<u64, u32> {
    let mut world = 0u64;
    // SAFETY: both pointers are to living values of the declared types.
    let status = unsafe { phys_world_create(VERSION, desc, &mut world) };
    if status == OK {
        assert_ne!(world, 0, "phys_world_create succeeded with the handle 0");
        Ok(world)
    } else {
        Err(status)
    }
}

pub fn world(desc: &WorldDesc) -> u64 {
    try_world(desc).unwrap_or_else(|status| panic!("phys_world_create gave status {status}"))
}

pub fn body(world: u64, desc: &BodyDesc) -> u64 {
    let mut body = 0u64;
    // SAFETY: both pointers are to living values of the declared types.
    let status = unsafe { phys_body_create(world, desc, &mut body) };
    assert_eq!(status, OK, "phys_body_create of {desc:?}");
    assert_ne!(body, 0, "phys_body_create succeeded with the handle 0");
    body
}

pub fn shape(world: u64, body: u64, desc: &ShapeDesc) -> u64 {
    let mut shape = 0u64;
    // SAFETY: both pointers are to living values of the declared types.
    let status = unsafe { phys_shape_create(world, body, desc, &mut shape) };
    assert_eq!(status, OK, "phys_shape_create of {desc:?}");
    assert_ne!(shape, 0, "phys_shape_create succeeded with the handle 0");
    shape
}

/// An impulse in kg m/s at a point of the world, both in the world's own convention.
pub fn push(world: u64, body: u64, impulse: [f32; 3], point: [f32; 3]) -> u32 {
    // SAFETY: both pointers are to three living numbers.
    unsafe { phys_body_apply_impulse(world, body, impulse.as_ptr(), point.as_ptr()) }
}

/// One step and its status.
pub fn step(world: u64) -> (u32, StepReport) {
    let mut report = step_report();
    // SAFETY: the pointer is to a living value of the declared type.
    let status = unsafe { phys_world_step(world, &mut report) };
    (status, report)
}

pub fn steps(world: u64, ticks: u64) {
    for k in 0..ticks {
        let (status, _) = step(world);
        assert_eq!(status, OK, "phys_world_step, call {k}");
    }
}

pub fn hash(world: u64) -> u64 {
    let mut hash = 0u64;
    // SAFETY: the pointer is to a living value of the declared type.
    let status = unsafe { phys_world_state_hash(world, &mut hash) };
    assert_eq!(status, OK, "phys_world_state_hash");
    hash
}

/// The states of every body, as a host reads them: first the count, then the copy.
pub fn states(world: u64) -> Vec<BodyState> {
    let mut count = 0u32;
    // SAFETY: capacity 0 allows a null buffer (PLAN.md section 4).
    let status = unsafe { phys_bodies_copy_states(world, std::ptr::null_mut(), 0, 64, &mut count) };
    let want = if count == 0 { OK } else { BUFFER_TOO_SMALL };
    assert_eq!(status, want, "phys_bodies_copy_states without room");
    let mut out = vec![NO_STATE; count as usize];
    let mut copied = 0u32;
    // SAFETY: the buffer holds `count` records of 64 bytes.
    let status =
        unsafe { phys_bodies_copy_states(world, out.as_mut_ptr(), count, 64, &mut copied) };
    assert_eq!((status, copied), (OK, count), "phys_bodies_copy_states");
    out
}

pub fn last_error(world: u64) -> (ErrorDetail, String) {
    let mut detail = error_detail();
    // SAFETY: the pointer is to a living value of the declared type.
    let status = unsafe { phys_world_last_error(world, &mut detail) };
    assert_eq!(status, OK, "phys_world_last_error");
    let end = detail
        .message
        .iter()
        .position(|&b| b == 0)
        .expect("the message ends with a zero inside its 224 bytes");
    let text = std::str::from_utf8(&detail.message[..end]).expect("the message is UTF-8");
    (detail, text.to_string())
}

pub fn destroy(world: u64) {
    // SAFETY: a handle may be any number.
    let status = unsafe { phys_world_destroy(world) };
    assert_eq!(status, OK, "phys_world_destroy of a living world");
}
