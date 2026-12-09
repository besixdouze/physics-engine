//! `Vec3`, `Quat` and `Mat3` (`docs/spec/MATH.md` 2.1).
//!
//! **Phase 3 plan run: signatures only.** Every function body is `unimplemented!()`. The
//! build run writes them with `+ - * /` and `sqrt`, in one fixed order
//! (`docs/spec/DETERMINISM.md` 4). A result that is a sum of products is summed in `f64`
//! and rounded to `f32` once (`docs/phases/phase-03/PLAN.md`, C3): the plain `f32` sum
//! does not meet AT-03-03's limit for quaternion products.

/// A column vector of three `f32`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    /// `self . other`.
    pub fn dot(self, _other: Vec3) -> f32 {
        unimplemented!()
    }

    /// `self x other`, right-handed.
    pub fn cross(self, _other: Vec3) -> Vec3 {
        unimplemented!()
    }

    /// The Euclidean length.
    pub fn length(self) -> f32 {
        unimplemented!()
    }
}

/// A quaternion stored `x, y, z, w` with the Hamilton product (`MATH.md` 2.1). A rotation
/// is a quaternion of length 1; `q` and `-q` are the same rotation (`MATH.md` 2.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quat {
    /// The rotation that turns nothing.
    pub const IDENTITY: Quat = Quat {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// `(-x, -y, -z, w)`: the inverse of a rotation.
    pub fn conjugate(self) -> Quat {
        unimplemented!()
    }

    /// `self / |self|`.
    pub fn normalized(self) -> Quat {
        unimplemented!()
    }

    /// `v' = q v q^-1` for a rotation `q` (`MATH.md` 2.2).
    pub fn rotate(self, _v: Vec3) -> Vec3 {
        unimplemented!()
    }

    /// The rotation matrix `R(q)` (`MATH.md` 1).
    pub fn to_mat3(self) -> Mat3 {
        unimplemented!()
    }

    /// One free step of a body with three equal moments (`MATH.md` 3.3): a turn about the
    /// **world** angular velocity `w` for the time `h`, by the rational angle
    /// `2 atan(|w| h / 2)`: with `t = h w / 2`, `(t, 1) * self / sqrt(1 + |t|^2)`. The
    /// angular velocity multiplies on the left (`MATH.md` 2.3).
    pub fn turned(self, _w: Vec3, _h: f32) -> Quat {
        unimplemented!()
    }
}

/// The Hamilton product `self * rhs`: the rotation `rhs` first, then `self`.
impl core::ops::Mul for Quat {
    type Output = Quat;

    fn mul(self, _rhs: Quat) -> Quat {
        unimplemented!()
    }
}

/// A 3 x 3 matrix stored by columns (vectors are columns, `MATH.md` 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub cols: [Vec3; 3],
}

impl Mat3 {
    /// `self v`.
    pub fn mul_vec3(self, _v: Vec3) -> Vec3 {
        unimplemented!()
    }

    /// The transpose.
    pub fn transpose(self) -> Mat3 {
        unimplemented!()
    }
}

/// The matrix product `self rhs`.
impl core::ops::Mul for Mat3 {
    type Output = Mat3;

    fn mul(self, _rhs: Mat3) -> Mat3 {
        unimplemented!()
    }
}
