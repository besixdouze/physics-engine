//! The plain data that crosses the C boundary (`docs/spec/FFI.md` 1, 2 and 9;
//! `docs/phases/phase-05/PLAN.md` section 4).
//!
//! Every struct is `#[repr(C)]` and travels behind a pointer, never by value. Every field has
//! a fixed width. A field's unit and axes are those of the world's convention ([`crate::convert`]).
//! The sizes and offsets are part of the ABI: the acceptance tests and the Unity tests hold
//! them with tables of their own.

/// `major << 16 | minor` (`FFI.md` 1, rule 8). Version 1.0: the surface of Phase 5.
pub const PHYS_ABI_VERSION: u32 = 1 << 16;

/// What `phys_world_create` is told about the world.
///
/// 48 bytes. `struct_size` is the size the caller compiled (`FFI.md` 1, rule 5).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PhysWorldDesc {
    pub struct_size: u32,
    /// 0 the engine's own axes, 1 Unity's. Others are `Unsupported`.
    pub convention: u32,
    /// One tick in whole nanoseconds. Not zero.
    pub tick_nanos: u64,
    /// Substeps of a tick. Not zero.
    pub substeps: u32,
    /// m/s^2, in the world's convention.
    pub gravity: [f32; 3],
    pub max_bodies: u32,
    pub max_shapes: u32,
    pub max_assets: u32,
    pub max_pairs: u32,
}

/// What `phys_body_create` is told about a body. 88 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PhysBodyDesc {
    pub struct_size: u32,
    /// 0 static, 1 kinematic, 2 dynamic: the numbers of `docs/spec/SNAPSHOT.md` 4.
    pub body_type: u32,
    pub user_tag: u64,
    /// The body's origin.
    pub position: [f32; 3],
    /// `x, y, z, w`. Unit length within 1e-3.
    pub rotation: [f32; 4],
    /// Of the centre of mass.
    pub linear_velocity: [f32; 3],
    /// Radians per second.
    pub angular_velocity: [f32; 3],
    pub gravity_scale: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    /// Kilograms. 0: the mass comes from the densities of the shapes. Anything else that is
    /// not positive and finite is `InvalidArgument`.
    pub mass: f32,
    /// 0 or 1.
    pub enabled: u32,
}

/// What `phys_shape_create` is told about a shape. 64 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PhysShapeDesc {
    pub struct_size: u32,
    /// 0 sphere, 1 box, 2 capsule. A hull (3) is `Unsupported` until assets cross the ABI
    /// (Phase 11).
    pub kind: u32,
    /// Sphere `(radius, 0, 0)`; box: half extents; capsule `(half_height, radius, 0)`, along
    /// the shape's Y axis (`SNAPSHOT.md` 4). A number that the kind does not use is 0: any
    /// other value is `InvalidArgument`, because it is a mistake of the caller.
    pub size: [f32; 3],
    /// The shape's origin in the body's frame.
    pub local_position: [f32; 3],
    /// Shape axes to body axes, `x, y, z, w`.
    pub local_rotation: [f32; 4],
    /// kg/m^3.
    pub density: f32,
    pub static_friction: f32,
    pub kinetic_friction: f32,
    pub restitution: f32,
}

/// One record of `phys_bodies_copy_states`. 64 bytes; the buffer needs an alignment of 4.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PhysBodyState {
    pub body: u64,
    /// The body's origin.
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    /// Of the centre of mass.
    pub linear_velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
    /// Bits 0 and 1: the type; bit 2: enabled; bit 3: asleep (`SNAPSHOT.md` 4).
    pub flags: u32,
}

/// What `phys_world_step` reports. 32 bytes. The caller sets `struct_size`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PhysStepReport {
    pub struct_size: u32,
    pub awake_bodies: u32,
    pub retired_slots: u32,
    pub pairs: u32,
    pub out_of_range_bodies: u32,
    /// 0.
    pub reserved: u32,
    /// The world's tick after the step.
    pub tick: u64,
}

/// What `phys_world_last_error` copies out: the last call on the world that failed. The record
/// of a poisoned world stays what it was when the world was poisoned, whatever is refused
/// after that, so the reason stays readable; `Busy` is never recorded. 256 bytes. The caller
/// sets `struct_size`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PhysErrorDetail {
    pub struct_size: u32,
    /// The status that call returned; 0 if no call on this world has failed yet.
    pub status: u32,
    /// For `CapacityExceeded`: 1 bodies, 2 shapes, 3 assets, 4 pairs. Else 0.
    pub capacity_kind: u32,
    /// 0.
    pub reserved: u32,
    /// For `CapacityExceeded` and `BufferTooSmall`: the count that was needed. Else 0.
    pub needed: u64,
    /// For `BadImage`: the byte offset. Else 0.
    pub offset: u64,
    /// For `Panic`: the message, UTF-8, cut at a character and ended with a zero. Else empty.
    pub message: [u8; 224],
}
