//! From the host's axes to the engine's and back (`docs/spec/FFI.md` 9).
//!
//! The engine is right-handed, Y up. Unity is left-handed, Y up, Z forward. The map mirrors
//! Z. It is its own inverse, so one function serves both ways. It changes signs and the order
//! of indices and nothing else: no rounding. This is the only place where the conversion is
//! written; the C# package has none.
//!
//! **Plan run of Phase 5: every body is a stub.**

/// The axes a host uses, chosen once for each world (`PhysWorldDesc::convention`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Convention {
    /// Right-handed, Y up: the engine's own. Nothing is converted.
    Engine,
    /// Left-handed, Y up, Z forward.
    Unity,
}

/// An ordinary vector: a position, a linear velocity, a force, gravity.
/// Unity: `(x, y, z) -> (x, y, -z)`.
pub fn vector(convention: Convention, v: [f32; 3]) -> [f32; 3] {
    let _ = (convention, v);
    unimplemented!("Phase 5 build run: convert::vector")
}

/// An axial vector: an angular velocity, a torque. It is defined through a cross product,
/// which changes its sign under a mirror. Unity: `(x, y, z) -> (-x, -y, z)`.
pub fn axial(convention: Convention, w: [f32; 3]) -> [f32; 3] {
    let _ = (convention, w);
    unimplemented!("Phase 5 build run: convert::axial")
}

/// A rotation as a quaternion `x, y, z, w`. Its vector part is axial.
/// Unity: `(x, y, z, w) -> (-x, -y, z, w)`.
pub fn rotation(convention: Convention, q: [f32; 4]) -> [f32; 4] {
    let _ = (convention, q);
    unimplemented!("Phase 5 build run: convert::rotation")
}

/// The three indices of a triangle. A mirror turns the winding round, so two are swapped:
/// `(a, b, c) -> (a, c, b)`.
pub fn triangle(convention: Convention, t: [u32; 3]) -> [u32; 3] {
    let _ = (convention, t);
    unimplemented!("Phase 5 build run: convert::triangle")
}
