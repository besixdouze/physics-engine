//! Mass properties (`docs/spec/MATH.md` 2.4 and 4).
//!
//! **Phase 3 plan run: signatures only.** Every function body is `unimplemented!()`.

use crate::{Quat, Vec3};

/// The mass, the centre of mass and the inertia of a body, the inertia in its principal
/// frame (`MATH.md` 2.4 and 4.5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MassProperties {
    /// Kilograms.
    pub mass: f32,
    /// The centre of mass, in the frame the shape or the body was described in.
    pub center: Vec3,
    /// The three principal moments about the centre of mass, ascending (`MATH.md` 4.5).
    pub principal_moments: Vec3,
    /// `q_p`: the rotation from the principal axes to the frame of `center`.
    pub principal_rotation: Quat,
}

/// Why mass properties could not be computed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MassError {
    /// A coordinate or the density is NaN or infinite, or the density is not positive.
    InvalidInput,
    /// A triangle names a vertex that does not exist.
    BadIndex,
    /// The volume is zero or negative. A mesh wound inward has exactly the negative
    /// volume, so it is refused here and never becomes a negative mass (`MATH.md` 4.3).
    NotPositiveVolume,
    /// A principal moment is below `1e-9 m r_max^2` (`MATH.md` 4.6).
    NoUsableInertia,
}

/// The mass properties of a closed triangle mesh of constant density, by signed tetrahedra
/// from the origin (`MATH.md` 4.3). Triangles are wound counter-clockwise seen from
/// outside. The sums are done in `f64` and stored as `f32`.
pub fn closed_mesh(
    _vertices: &[Vec3],
    _triangles: &[[u32; 3]],
    _density: f32,
) -> Result<MassProperties, MassError> {
    unimplemented!()
}
