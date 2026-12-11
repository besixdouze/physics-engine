//! Mass properties (`docs/spec/MATH.md` 2.4 and 4).
//!
//! Everything here runs when a shape or a body is made or changed, never in the step
//! (`MATH.md` 4.3). All sums are done in `f64` from the `f32` inputs and the result is
//! stored as `f32` once, at the end ([`Solid::principal`]). The arithmetic is `+ - * /` and
//! `sqrt` in one fixed order, so the result has the same bits on every platform
//! (`docs/spec/DETERMINISM.md` 4).
//!
//! The pieces: a [`Solid`] is the mass, the centre and the inertia tensor of one solid, in
//! `f64`. [`sphere`], [`cuboid`] and [`capsule`] make one from a closed form (4.1, 4.2),
//! [`mesh`] from a closed triangle mesh (4.3). [`Solid::placed`] turns and moves one into a
//! parent's frame and [`compound`] adds several (4.4). [`Solid::principal`] finds the
//! principal frame (4.5), applies the limit of 4.6 and rounds.

use crate::{Quat, Vec3};
use core::array::from_fn;
use core::f64::consts::PI;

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
    /// A coordinate or the density is NaN or infinite, or the density is not positive; a
    /// size is not positive; or the numbers are so large or so small that the mass or a
    /// moment is not a finite positive `f32`.
    InvalidInput,
    /// A triangle names a vertex that does not exist.
    BadIndex,
    /// The volume is zero or negative. A mesh wound inward has exactly the negative
    /// volume, so it is refused here and never becomes a negative mass (`MATH.md` 4.3).
    NotPositiveVolume,
    /// A principal moment is below `1e-9 m r_max^2` (`MATH.md` 4.6).
    NoUsableInertia,
}

/// The number of Jacobi sweeps of the principal frame: fixed, with no stop that depends on
/// the data (`MATH.md` 4.5; `DETERMINISM.md` row 26).
pub const JACOBI_SWEEPS: usize = 8;

/// `MATH.md` 4.6: a principal moment below this share of `m r_max^2` is refused.
pub const MIN_MOMENT_SHARE: f64 = 1.0e-9;

/// A mesh whose volume is below this share of the sum of the absolute volumes of its
/// tetrahedra has no volume: the sum is then the rounding of its own terms (each good to
/// about `1e-16`), and a mass made from it would be noise. `MATH.md` 4.3: "Negative or zero
/// volume is an error".
pub const VOLUME_NOISE_SHARE: f64 = 1.0e-12;

type V3 = [f64; 3];
type M3 = [[f64; 3]; 3];

/// One solid, or several added up: everything in `f64`, nothing rounded yet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    /// Kilograms.
    pub mass: f64,
    /// The centre of mass.
    pub center: [f64; 3],
    /// The inertia tensor about the centre of mass, in the axes of the frame `center` is
    /// given in. Symmetric; rows.
    pub inertia: [[f64; 3]; 3],
    /// `r_max` of `MATH.md` 4.6: the largest distance from the centre of mass to a point
    /// of the solid, or an upper bound of it (a compound adds each part's own reach to the
    /// distance of its centre).
    pub reach: f64,
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn length(a: V3) -> f64 {
    dot(a, a).sqrt()
}

fn wide(v: Vec3) -> V3 {
    [f64::from(v.x), f64::from(v.y), f64::from(v.z)]
}

fn mat_vec(m: &M3, v: V3) -> V3 {
    from_fn(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2])
}

fn mat_mul(a: &M3, b: &M3) -> M3 {
    from_fn(|i| from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j]))
}

fn transpose(m: &M3) -> M3 {
    from_fn(|i| from_fn(|j| m[j][i]))
}

fn diagonal(d: V3) -> M3 {
    from_fn(|i| from_fn(|j| if i == j { d[i] } else { 0.0 }))
}

/// `m (|d|^2 E - d d^T)`: the inertia about a point of a point mass at offset `d` from it
/// (the parallel-axis term of `MATH.md` 4.4).
fn point_mass(m: f64, d: V3) -> M3 {
    let d2 = dot(d, d);
    from_fn(|i| from_fn(|j| m * ((if i == j { d2 } else { 0.0 }) - d[i] * d[j])))
}

fn positive(x: f32) -> bool {
    x.is_finite() && x > 0.0
}

/// A solid sphere (`MATH.md` 4.1): `I = 2/5 m r^2`.
pub fn sphere(radius: f32, density: f32) -> Result<Solid, MassError> {
    if !positive(radius) || !positive(density) {
        return Err(MassError::InvalidInput);
    }
    let r = f64::from(radius);
    let mass = f64::from(density) * (4.0 / 3.0) * PI * r * r * r;
    let i = 0.4 * mass * r * r;
    Ok(Solid {
        mass,
        center: [0.0; 3],
        inertia: diagonal([i, i, i]),
        reach: r,
    })
}

/// A solid box with the given half extents (`MATH.md` 4.1): with full sides `a, b, c`,
/// `Ixx = m (b^2 + c^2) / 12`, which is `m (hy^2 + hz^2) / 3` in half extents.
pub fn cuboid(half_extents: Vec3, density: f32) -> Result<Solid, MassError> {
    let h = half_extents;
    if !positive(h.x) || !positive(h.y) || !positive(h.z) || !positive(density) {
        return Err(MassError::InvalidInput);
    }
    let h = wide(h);
    let mass = f64::from(density) * 8.0 * h[0] * h[1] * h[2];
    let square = [h[0] * h[0], h[1] * h[1], h[2] * h[2]];
    Ok(Solid {
        mass,
        center: [0.0; 3],
        inertia: diagonal([
            mass * (square[1] + square[2]) / 3.0,
            mass * (square[0] + square[2]) / 3.0,
            mass * (square[0] + square[1]) / 3.0,
        ]),
        reach: length(h),
    })
}

/// A solid capsule along Y (`MATH.md` 4.2): a cylinder of height `L = 2 half_height` and
/// radius `r`, of mass `mc`, with a half sphere of mass `mh` on each end.
///
/// ```text
/// Iyy = mc r^2 / 2 + 2 (2/5) mh r^2
/// Ixx = Izz = mc (r^2 / 4 + L^2 / 12) + 2 mh [ (83/320) r^2 + (L/2 + 3 r / 8)^2 ]
/// ```
///
/// A half height of zero is a sphere.
pub fn capsule(half_height: f32, radius: f32, density: f32) -> Result<Solid, MassError> {
    if !half_height.is_finite() || half_height < 0.0 || !positive(radius) || !positive(density) {
        return Err(MassError::InvalidInput);
    }
    let (l, r, rho) = (
        2.0 * f64::from(half_height),
        f64::from(radius),
        f64::from(density),
    );
    let mc = rho * PI * r * r * l;
    let mh = rho * (2.0 / 3.0) * PI * r * r * r;
    let iyy = mc * r * r / 2.0 + 2.0 * 0.4 * mh * r * r;
    let lever = l / 2.0 + 3.0 * r / 8.0;
    let ixx = mc * (r * r / 4.0 + l * l / 12.0) + 2.0 * mh * (83.0 / 320.0 * r * r + lever * lever);
    Ok(Solid {
        mass: mc + 2.0 * mh,
        center: [0.0; 3],
        inertia: diagonal([ixx, iyy, ixx]),
        reach: f64::from(half_height) + r,
    })
}

/// A closed triangle mesh of constant density, by signed tetrahedra (`MATH.md` 4.3; the
/// approach is Eberly's, "Polyhedral Mass Properties (Revisited)"). Triangles are wound
/// counter-clockwise seen from outside. With `d = a . (b x c)` for a triangle `(a, b, c)`:
///
/// ```text
/// volume       += d / 6
/// first moment += d (a + b + c) / 24
/// covariance   += (d / 120) A M A^T,   A = [a b c],   M = [[2,1,1],[1,2,1],[1,1,2]]
/// ```
///
/// then the inertia about that point is `density (trace(C) E - C)`, shifted to the centre
/// by the parallel-axis rule.
///
/// The point the tetrahedra are taken from is the mesh's first vertex, not the origin of
/// the coordinates: the sums are the same in exact arithmetic, and a mesh far from the
/// origin does not lose digits to it. A mesh wound inward gives exactly the negative of
/// every term, so exactly the negative volume, and is refused.
pub fn mesh(vertices: &[Vec3], triangles: &[[u32; 3]], density: f32) -> Result<Solid, MassError> {
    if !positive(density) || vertices.iter().any(|v| !v.is_finite()) {
        return Err(MassError::InvalidInput);
    }
    if triangles
        .iter()
        .flatten()
        .any(|&i| i as usize >= vertices.len())
    {
        return Err(MassError::BadIndex);
    }
    let Some(&first_vertex) = vertices.first() else {
        return Err(MassError::NotPositiveVolume);
    };
    let origin = wide(first_vertex);
    let corner = |i: u32| sub(wide(vertices[i as usize]), origin);

    let (mut volume, mut absolute) = (0.0f64, 0.0f64);
    let mut first = [0.0f64; 3];
    let mut covariance = [[0.0f64; 3]; 3];
    for t in triangles {
        let (a, b, c) = (corner(t[0]), corner(t[1]), corner(t[2]));
        let d = dot(a, cross(b, c));
        let s = [a[0] + b[0] + c[0], a[1] + b[1] + c[1], a[2] + b[2] + c[2]];
        volume += d / 6.0;
        absolute += d.abs() / 6.0;
        for i in 0..3 {
            first[i] += d * s[i] / 24.0;
            for j in 0..3 {
                // (A M A^T)_ij = a_i a_j + b_i b_j + c_i c_j + s_i s_j
                covariance[i][j] +=
                    d / 120.0 * (a[i] * a[j] + b[i] * b[j] + c[i] * c[j] + s[i] * s[j]);
            }
        }
    }
    if !volume.is_finite() || !absolute.is_finite() {
        return Err(MassError::InvalidInput);
    }
    if volume <= VOLUME_NOISE_SHARE * absolute {
        return Err(MassError::NotPositiveVolume);
    }

    let rho = f64::from(density);
    let mass = rho * volume;
    let local: V3 = [first[0] / volume, first[1] / volume, first[2] / volume];
    let trace = covariance[0][0] + covariance[1][1] + covariance[2][2];
    // About the first vertex, then to the centre: I_c = I_o - m (|c|^2 E - c c^T).
    let shift = point_mass(mass, local);
    let inertia: M3 = from_fn(|i| {
        from_fn(|j| rho * ((if i == j { trace } else { 0.0 }) - covariance[i][j]) - shift[i][j])
    });
    let center = [
        local[0] + origin[0],
        local[1] + origin[1],
        local[2] + origin[2],
    ];
    let mut reach = 0.0f64;
    for v in vertices {
        let far = length(sub(wide(*v), center));
        if far > reach {
            reach = far;
        }
    }
    Ok(Solid {
        mass,
        center,
        inertia,
        reach,
    })
}

/// The mass properties of a closed triangle mesh of constant density, by signed tetrahedra
/// (`MATH.md` 4.3), in its principal frame. Triangles are wound counter-clockwise seen from
/// outside. The sums are done in `f64` and stored as `f32`. See [`mesh`].
pub fn closed_mesh(
    vertices: &[Vec3],
    triangles: &[[u32; 3]],
    density: f32,
) -> Result<MassProperties, MassError> {
    mesh(vertices, triangles, density)?.principal()
}

/// Several solids in one frame as one (`MATH.md` 4.4): each tensor is shifted to the common
/// centre of mass with `I' = I + m (|d|^2 E - d d^T)` and added. `None` if there is no part
/// or the total mass is not positive. One part alone comes back unchanged.
///
/// The parts are gone through twice (the centre first, then the tensors about it), in the
/// order the iterator gives them, which the caller keeps fixed.
pub fn compound<I>(parts: I) -> Option<Solid>
where
    I: Iterator<Item = Solid> + Clone,
{
    let mut mass = 0.0f64;
    let mut first = [0.0f64; 3];
    let mut count = 0usize;
    let mut only = None;
    for part in parts.clone() {
        mass += part.mass;
        for (sum, c) in first.iter_mut().zip(part.center) {
            *sum += part.mass * c;
        }
        count += 1;
        only = Some(part);
    }
    if !mass.is_finite() || mass <= 0.0 {
        return None;
    }
    if count == 1 {
        // One part is itself, to the last bit: `(m c) / m` is not always `c`.
        return only;
    }
    let center = [first[0] / mass, first[1] / mass, first[2] / mass];
    let mut inertia = [[0.0f64; 3]; 3];
    let mut reach = 0.0f64;
    for part in parts {
        let d = sub(part.center, center);
        let shift = point_mass(part.mass, d);
        for (row, (own, moved)) in inertia.iter_mut().zip(part.inertia.iter().zip(&shift)) {
            for (sum, (a, b)) in row.iter_mut().zip(own.iter().zip(moved)) {
                *sum += a + b;
            }
        }
        let far = length(d) + part.reach;
        if far > reach {
            reach = far;
        }
    }
    Some(Solid {
        mass,
        center,
        inertia,
        reach,
    })
}

impl Solid {
    /// The same solid seen from a parent's frame in which it is turned by `rotation` and
    /// then moved by `position`: the centre becomes `R c + p` and the tensor `R I R^T`
    /// (`MATH.md` 4.4). `R` is the rotation of `rotation / |rotation|`.
    pub fn placed(&self, rotation: Quat, position: Vec3) -> Solid {
        let r = rotation.to_rows_f64();
        let c = mat_vec(&r, self.center);
        let p = wide(position);
        Solid {
            mass: self.mass,
            center: [c[0] + p[0], c[1] + p[1], c[2] + p[2]],
            inertia: mat_mul(&mat_mul(&r, &self.inertia), &transpose(&r)),
            reach: self.reach,
        }
    }

    /// The same shape with every density multiplied by `factor`: mass and inertia scale,
    /// the centre and the reach do not.
    pub fn scaled(&self, factor: f64) -> Solid {
        Solid {
            mass: self.mass * factor,
            center: self.center,
            inertia: self.inertia.map(|row| row.map(|entry| entry * factor)),
            reach: self.reach,
        }
    }

    /// The principal frame (`MATH.md` 4.5), the limit of 4.6, and the rounding to `f32`.
    ///
    /// The moments are sorted ascending, ties kept in index order. The axes of the first
    /// two are given the sign that makes their largest component positive (of equal
    /// components, the first), and the third axis is the first cross the second, so the
    /// frame is right-handed and every machine gets the same one.
    pub fn principal(&self) -> Result<MassProperties, MassError> {
        let all_finite = self.mass.is_finite()
            && self.reach.is_finite()
            && self.center.iter().all(|c| c.is_finite())
            && self.inertia.iter().flatten().all(|i| i.is_finite());
        if !all_finite {
            return Err(MassError::InvalidInput);
        }
        if self.mass <= 0.0 {
            return Err(MassError::NotPositiveVolume);
        }
        let (values, vectors) = jacobi(&self.inertia);

        // Sort ascending; equal moments keep their index order.
        let mut order = [0usize, 1, 2];
        for end in 1..3 {
            let mut k = end;
            while k > 0 && values[order[k]] < values[order[k - 1]] {
                order.swap(k, k - 1);
                k -= 1;
            }
        }
        let moments = [values[order[0]], values[order[1]], values[order[2]]];
        if moments[0] < MIN_MOMENT_SHARE * self.mass * self.reach * self.reach || moments[0] <= 0.0
        {
            return Err(MassError::NoUsableInertia);
        }

        let axis = |k: usize| -> V3 {
            let column = order[k];
            let mut v = [vectors[0][column], vectors[1][column], vectors[2][column]];
            let mut largest = 0;
            for i in 1..3 {
                if v[i].abs() > v[largest].abs() {
                    largest = i;
                }
            }
            if v[largest] < 0.0 {
                v = [-v[0], -v[1], -v[2]];
            }
            v
        };
        let (first, second) = (axis(0), axis(1));
        let third = cross(first, second);
        // The matrix with the axes as columns takes principal coordinates to the frame of
        // `center`: that is q_p.
        let rows: M3 = from_fn(|i| [first[i], second[i], third[i]]);
        let principal_rotation = quat_from_rows(&rows);

        let out = MassProperties {
            mass: self.mass as f32,
            center: Vec3::new(
                self.center[0] as f32,
                self.center[1] as f32,
                self.center[2] as f32,
            ),
            principal_moments: Vec3::new(moments[0] as f32, moments[1] as f32, moments[2] as f32),
            principal_rotation,
        };
        let usable = positive(out.mass)
            && out.center.is_finite()
            && positive(out.principal_moments.x)
            && positive(out.principal_moments.y)
            && positive(out.principal_moments.z)
            && out.principal_rotation.is_finite();
        if !usable {
            return Err(MassError::InvalidInput);
        }
        Ok(out)
    }
}

/// The eigenvalues and eigenvectors of a symmetric matrix by cyclic Jacobi rotations, a
/// fixed number of sweeps (`MATH.md` 4.5). Returns `(values, V)` with the eigenvectors as
/// the **columns** of `V`, so that `A = V diag(values) V^T`.
///
/// The method is Jacobi's (1846); it is in Golub and Van Loan, "Matrix Computations", in
/// the chapter on the symmetric eigenvalue problem. The step, derived here so that it does
/// not rest on a book not opened in this run: a rotation `J` in the plane `(p, q)` with
/// cosine `c` and sine `s` gives `(J^T A J)_pq = c s (a_pp - a_qq) + (c^2 - s^2) a_pq`. It
/// is zero if `t = s / c` solves `t^2 + 2 theta t - 1 = 0` with
/// `theta = (a_qq - a_pp) / (2 a_pq)`. The root of smaller size,
/// `t = sign(theta) / (|theta| + sqrt(theta^2 + 1))`, is the rotation of at most 45
/// degrees, which is the one that converges. Then `a_pp -= t a_pq`, `a_qq += t a_pq`, and
/// the third row and column mix with `c` and `s`.
///
/// Only the upper triangle of `a` is read.
fn jacobi(a: &M3) -> (V3, M3) {
    let mut a = *a;
    let mut v = diagonal([1.0, 1.0, 1.0]);
    for _ in 0..JACOBI_SWEEPS {
        for (p, q, r) in [(0usize, 1usize, 2usize), (0, 2, 1), (1, 2, 0)] {
            let apq = a[p][q];
            if apq == 0.0 {
                continue;
            }
            let theta = (a[q][q] - a[p][p]) / (2.0 * apq);
            let sign = if theta < 0.0 { -1.0 } else { 1.0 };
            let t = sign / (theta.abs() + (theta * theta + 1.0).sqrt());
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            a[p][p] -= t * apq;
            a[q][q] += t * apq;
            a[p][q] = 0.0;
            // The third row and column: a_rp and a_rq, kept in the upper triangle.
            let (rp, rq) = (upper(r, p), upper(r, q));
            let (arp, arq) = (a[rp.0][rp.1], a[rq.0][rq.1]);
            a[rp.0][rp.1] = c * arp - s * arq;
            a[rq.0][rq.1] = s * arp + c * arq;
            // V <- V J
            for row in &mut v {
                let (vp, vq) = (row[p], row[q]);
                row[p] = c * vp - s * vq;
                row[q] = s * vp + c * vq;
            }
        }
    }
    ([a[0][0], a[1][1], a[2][2]], v)
}

/// The place of the entry `(i, j)` in the upper triangle.
fn upper(i: usize, j: usize) -> (usize, usize) {
    if i < j { (i, j) } else { (j, i) }
}

/// The unit quaternion of a rotation matrix given by rows, by the largest of its four
/// squared parts (the method known as Shepperd's, 1978). Derived from the matrix of
/// [`Quat::to_rows_f64`] for a unit `(x, y, z, w)`: the trace is `4 w^2 - 1`,
/// `R00 - R11 - R22` is `4 x^2 - 1` and so on, and `R21 - R12 = 4 w x`,
/// `R10 + R01 = 4 x y` and so on. Taking the square root of the largest of the four keeps
/// the divisor away from zero: the four add up to zero, so the largest is not negative.
///
/// The sign is fixed: `w` is not negative, and if `w` is zero the first part that is not
/// zero is positive. The result is normalised in `f64` and rounded to `f32` once.
fn quat_from_rows(m: &M3) -> Quat {
    let trace = m[0][0] + m[1][1] + m[2][2];
    let four = [
        trace,
        m[0][0] - m[1][1] - m[2][2],
        m[1][1] - m[0][0] - m[2][2],
        m[2][2] - m[0][0] - m[1][1],
    ];
    let mut largest = 0;
    for i in 1..4 {
        if four[i] > four[largest] {
            largest = i;
        }
    }
    // Twice the chosen part; never below 1.
    let twice = (1.0 + four[largest]).sqrt();
    let k = 0.5 / twice;
    let (x, y, z, w) = match largest {
        0 => (
            (m[2][1] - m[1][2]) * k,
            (m[0][2] - m[2][0]) * k,
            (m[1][0] - m[0][1]) * k,
            0.5 * twice,
        ),
        1 => (
            0.5 * twice,
            (m[1][0] + m[0][1]) * k,
            (m[0][2] + m[2][0]) * k,
            (m[2][1] - m[1][2]) * k,
        ),
        2 => (
            (m[1][0] + m[0][1]) * k,
            0.5 * twice,
            (m[2][1] + m[1][2]) * k,
            (m[0][2] - m[2][0]) * k,
        ),
        _ => (
            (m[0][2] + m[2][0]) * k,
            (m[2][1] + m[1][2]) * k,
            0.5 * twice,
            (m[1][0] - m[0][1]) * k,
        ),
    };
    let q = [x, y, z, w];
    // The first part that is not zero, looking at w first, decides the sign.
    let mut negative = false;
    for part in [w, x, y, z] {
        if part != 0.0 {
            negative = part < 0.0;
            break;
        }
    }
    let n = (x * x + y * y + z * z + w * w).sqrt();
    let scale = if negative { -1.0 / n } else { 1.0 / n };
    Quat {
        x: (q[0] * scale) as f32,
        y: (q[1] * scale) as f32,
        z: (q[2] * scale) as f32,
        w: (q[3] * scale) as f32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SplitMix64 (Steele, Lea and Flood, 2014), seeded with a constant.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }

        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
        }

        /// From 0.01 to 5, small sizes as likely as large ones: a product of three
        /// uniform draws.
        fn size(&mut self) -> f32 {
            (0.01 + 4.99 * self.range(0.0, 1.0) * self.range(0.0, 1.0) * self.range(0.0, 1.0))
                as f32
        }

        fn density(&mut self) -> f32 {
            self.range(100.0, 5000.0) as f32
        }

        fn vec(&mut self, size: f64) -> Vec3 {
            Vec3::new(
                self.range(-size, size) as f32,
                self.range(-size, size) as f32,
                self.range(-size, size) as f32,
            )
        }

        fn rotation(&mut self) -> Quat {
            loop {
                let q = Quat {
                    x: self.range(-1.0, 1.0) as f32,
                    y: self.range(-1.0, 1.0) as f32,
                    z: self.range(-1.0, 1.0) as f32,
                    w: self.range(-1.0, 1.0) as f32,
                };
                let n2 = q.length_squared_f64();
                if n2 > 0.01 && n2 <= 1.0 {
                    return q.normalized();
                }
            }
        }
    }

    const CASES: usize = 300;

    fn close(a: f64, b: f64, rel: f64) -> bool {
        (a - b).abs() <= rel * if b.abs() > a.abs() { b.abs() } else { a.abs() }
    }

    fn tensors_close(a: &M3, b: &M3, rel: f64) -> bool {
        let mut size = 0.0f64;
        for entry in a.iter().flatten().chain(b.iter().flatten()) {
            if entry.abs() > size {
                size = entry.abs();
            }
        }
        a.iter()
            .flatten()
            .zip(b.iter().flatten())
            .all(|(x, y)| (x - y).abs() <= rel * size)
    }

    /// The tensor a set of rounded mass properties stands for: `R diag(I) R^T`.
    fn tensor_of(m: &MassProperties) -> M3 {
        let r = m.principal_rotation.to_rows_f64();
        let d = diagonal(wide(m.principal_moments));
        mat_mul(&mat_mul(&r, &d), &transpose(&r))
    }

    /// A box as eight corners and twelve triangles wound outward, turned and moved.
    fn box_mesh(half: Vec3, rotation: Quat, shift: Vec3) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let mut corners = Vec::new();
        for k in 0..8u32 {
            let sign = |bit: u32| if (k >> bit) & 1 == 0 { -1.0f32 } else { 1.0 };
            let local = Vec3::new(sign(0) * half.x, sign(1) * half.y, sign(2) * half.z);
            corners.push(rotation.rotate(local) + shift);
        }
        // Corner k has x from bit 0, y from bit 1, z from bit 2. Each face is listed
        // counter-clockwise seen from outside.
        let quads = [
            [0, 4, 6, 2],
            [1, 3, 7, 5],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
            [0, 2, 3, 1],
            [4, 5, 7, 6],
        ];
        let mut triangles = Vec::new();
        for q in quads {
            triangles.push([q[0], q[1], q[2]]);
            triangles.push([q[0], q[2], q[3]]);
        }
        (corners, triangles)
    }

    #[test]
    fn sphere_matches_its_formula_and_has_no_preferred_axis() {
        let mut rng = Rng(61);
        for _ in 0..CASES {
            let (r, rho) = (rng.size(), rng.density());
            let s = sphere(r, rho).expect("a sphere");
            let (rd, rhod) = (f64::from(r), f64::from(rho));
            let volume = 4.0 / 3.0 * PI * rd * rd * rd;
            assert!(close(s.mass, rhod * volume, 1.0e-14));
            assert_eq!(s.center, [0.0; 3]);
            assert_eq!(s.reach, rd);
            let m = s.principal().expect("principal frame of a sphere");
            assert!(close(f64::from(m.mass), s.mass, 1.0e-7));
            let want = 0.4 * s.mass * rd * rd;
            assert!(close(f64::from(m.principal_moments.x), want, 1.0e-7));
            assert_eq!(m.principal_moments.x, m.principal_moments.y);
            assert_eq!(m.principal_moments.y, m.principal_moments.z);
            assert_eq!(m.principal_rotation, Quat::IDENTITY);
        }
    }

    #[test]
    fn cuboid_matches_the_box_formula_with_its_moments_sorted() {
        let mut rng = Rng(62);
        for _ in 0..CASES {
            let half = Vec3::new(rng.size(), rng.size(), rng.size());
            let rho = rng.density();
            let s = cuboid(half, rho).expect("a box");
            let (a, b, c) = (
                2.0 * f64::from(half.x),
                2.0 * f64::from(half.y),
                2.0 * f64::from(half.z),
            );
            let mass = f64::from(rho) * a * b * c;
            assert!(close(s.mass, mass, 1.0e-14));
            let full = [
                mass * (b * b + c * c) / 12.0,
                mass * (a * a + c * c) / 12.0,
                mass * (a * a + b * b) / 12.0,
            ];
            assert!(tensors_close(&s.inertia, &diagonal(full), 1.0e-14));
            let m = s.principal().expect("principal frame of a box");
            let p = m.principal_moments;
            assert!(p.x <= p.y && p.y <= p.z, "moments are ascending");
            // The same tensor, whatever order the axes came out in.
            assert!(tensors_close(&tensor_of(&m), &diagonal(full), 1.0e-6));
            // A cube has three equal moments, bit for bit, and keeps the body axes.
            let cube = cuboid(Vec3::new(half.x, half.x, half.x), rho).expect("a cube");
            let m = cube.principal().expect("principal frame of a cube");
            assert_eq!(m.principal_moments.x, m.principal_moments.z);
            assert_eq!(m.principal_rotation, Quat::IDENTITY);
        }
    }

    /// A capsule from its outline alone: thin discs along Y, midpoint rule. A disc of
    /// radius `p` at height `y` has moment `p^2 / 2` per unit mass about Y and
    /// `p^2 / 4 + y^2` about X.
    fn capsule_by_slices(
        half_height: f64,
        radius: f64,
        density: f64,
        slices: usize,
    ) -> (f64, f64, f64) {
        let top = half_height + radius;
        let dy = 2.0 * top / slices as f64;
        let (mut mass, mut iyy, mut ixx) = (0.0, 0.0, 0.0);
        for k in 0..slices {
            let y = -top + (k as f64 + 0.5) * dy;
            let beyond = y.abs() - half_height;
            let p2 = if beyond > 0.0 {
                radius * radius - beyond * beyond
            } else {
                radius * radius
            };
            let dm = density * PI * p2 * dy;
            mass += dm;
            iyy += dm * p2 / 2.0;
            ixx += dm * (p2 / 4.0 + y * y);
        }
        (mass, ixx, iyy)
    }

    #[test]
    fn capsule_matches_slices_of_its_outline() {
        let mut rng = Rng(63);
        for _ in 0..40 {
            let (r, rho) = (rng.size(), rng.density());
            let half_height = r * rng.range(0.0, 25.0) as f32;
            let s = capsule(half_height, r, rho).expect("a capsule");
            let (mass, ixx, iyy) =
                capsule_by_slices(f64::from(half_height), f64::from(r), f64::from(rho), 20_000);
            assert!(close(s.mass, mass, 1.0e-6));
            assert!(close(s.inertia[0][0], ixx, 1.0e-6));
            assert!(close(s.inertia[1][1], iyy, 1.0e-6));
            assert_eq!(s.inertia[0][0], s.inertia[2][2]);
            assert_eq!(s.reach, f64::from(half_height) + f64::from(r));
        }
        // No cylinder: a sphere.
        let (ball, round) = (
            capsule(0.0, 0.5, 1000.0).expect("capsule"),
            sphere(0.5, 1000.0).expect("sphere"),
        );
        assert!(close(ball.mass, round.mass, 1.0e-14));
        assert!(tensors_close(&ball.inertia, &round.inertia, 1.0e-14));
    }

    #[test]
    fn sizes_and_densities_that_are_not_positive_numbers_are_refused() {
        let bad = [0.0f32, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
        for x in bad {
            assert_eq!(sphere(x, 1000.0), Err(MassError::InvalidInput));
            assert_eq!(sphere(1.0, x), Err(MassError::InvalidInput));
            assert_eq!(
                cuboid(Vec3::new(x, 1.0, 1.0), 1000.0),
                Err(MassError::InvalidInput)
            );
            assert_eq!(
                cuboid(Vec3::new(1.0, x, 1.0), 1000.0),
                Err(MassError::InvalidInput)
            );
            assert_eq!(
                cuboid(Vec3::new(1.0, 1.0, x), 1000.0),
                Err(MassError::InvalidInput)
            );
            assert_eq!(
                cuboid(Vec3::new(1.0, 1.0, 1.0), x),
                Err(MassError::InvalidInput)
            );
            assert_eq!(capsule(1.0, x, 1000.0), Err(MassError::InvalidInput));
            assert_eq!(capsule(1.0, 1.0, x), Err(MassError::InvalidInput));
            if x != 0.0 {
                assert_eq!(capsule(x, 1.0, 1000.0), Err(MassError::InvalidInput));
            }
            let (corners, triangles) =
                box_mesh(Vec3::new(1.0, 1.0, 1.0), Quat::IDENTITY, Vec3::ZERO);
            assert_eq!(mesh(&corners, &triangles, x), Err(MassError::InvalidInput));
        }
        // A mass that is not an f32: a sphere the size of the largest number.
        let huge = sphere(1.0e30, 1000.0).expect("the f64 sums are finite");
        assert_eq!(huge.principal(), Err(MassError::InvalidInput));
    }

    #[test]
    fn a_box_as_a_mesh_is_the_box() {
        let mut rng = Rng(64);
        for _ in 0..CASES {
            let half = Vec3::new(rng.size(), rng.size(), rng.size());
            let (rho, rotation, shift) = (rng.density(), rng.rotation(), rng.vec(100.0));
            let (corners, triangles) = box_mesh(half, rotation, shift);
            let by_mesh = mesh(&corners, &triangles, rho).expect("a box mesh");
            let by_formula = cuboid(half, rho).expect("a box").placed(rotation, shift);
            // The corners are rounded to f32 at up to 100 m, so the mesh is the box only to
            // about 1e-5 m in each corner.
            let mut thinnest = half.x;
            for side in [half.y, half.z] {
                if side < thinnest {
                    thinnest = side;
                }
            }
            let rel = 4.0e-5 / f64::from(thinnest);
            assert!(close(by_mesh.mass, by_formula.mass, rel));
            assert!(length(sub(by_mesh.center, by_formula.center)) < 2.0e-5);
            assert!(tensors_close(
                &by_mesh.inertia,
                &by_formula.inertia,
                2.0 * rel
            ));
            // And in its own frame, where nothing is rounded: to the last digits.
            let (corners, triangles) = box_mesh(half, Quat::IDENTITY, Vec3::ZERO);
            let by_mesh = mesh(&corners, &triangles, rho).expect("a box mesh");
            let by_formula = cuboid(half, rho).expect("a box");
            assert!(close(by_mesh.mass, by_formula.mass, 1.0e-13));
            assert!(length(by_mesh.center) < 1.0e-13);
            assert!(tensors_close(
                &by_mesh.inertia,
                &by_formula.inertia,
                1.0e-12
            ));
            assert!(close(by_mesh.reach, by_formula.reach, 1.0e-13));
            let frame = closed_mesh(&corners, &triangles, rho).expect("closed_mesh of a box");
            assert_eq!(Ok(frame), by_mesh.principal());
        }
    }

    #[test]
    fn a_mesh_wound_inward_is_refused_and_bad_meshes_too() {
        let mut rng = Rng(65);
        for _ in 0..CASES {
            let half = Vec3::new(rng.size(), rng.size(), rng.size());
            let (rho, rotation, shift) = (rng.density(), rng.rotation(), rng.vec(100.0));
            let (corners, triangles) = box_mesh(half, rotation, shift);
            let inward: Vec<[u32; 3]> = triangles.iter().map(|t| [t[0], t[2], t[1]]).collect();
            assert_eq!(
                mesh(&corners, &inward, rho),
                Err(MassError::NotPositiveVolume)
            );
            assert_eq!(
                closed_mesh(&corners, &inward, rho),
                Err(MassError::NotPositiveVolume)
            );
            // Both windings at once: a surface that encloses nothing.
            let both: Vec<[u32; 3]> = triangles.iter().chain(&inward).copied().collect();
            assert_eq!(
                mesh(&corners, &both, rho),
                Err(MassError::NotPositiveVolume)
            );
            // A flat mesh: the four corners of one face, both sides.
            let flat = [[0u32, 4, 6], [0, 6, 2], [0, 6, 4], [0, 2, 6]];
            assert_eq!(
                mesh(&corners, &flat, rho),
                Err(MassError::NotPositiveVolume)
            );
            // An index beyond the vertices.
            let mut wrong = triangles.clone();
            wrong[3][1] = 8;
            assert_eq!(mesh(&corners, &wrong, rho), Err(MassError::BadIndex));
            // A vertex that is not a number.
            let mut broken = corners.clone();
            broken[5].y = f32::NAN;
            assert_eq!(mesh(&broken, &triangles, rho), Err(MassError::InvalidInput));
            broken[5].y = f32::INFINITY;
            assert_eq!(mesh(&broken, &triangles, rho), Err(MassError::InvalidInput));
        }
        assert_eq!(mesh(&[], &[], 1000.0), Err(MassError::NotPositiveVolume));
        assert_eq!(
            mesh(&[Vec3::ZERO], &[], 1000.0),
            Err(MassError::NotPositiveVolume)
        );
    }

    #[test]
    fn a_tetrahedron_has_its_textbook_volume_and_centre() {
        let mut rng = Rng(66);
        for _ in 0..CASES {
            let p = [rng.vec(3.0), rng.vec(3.0), rng.vec(3.0), rng.vec(3.0)];
            // The edges from the first corner, exact in f64.
            let edge = |k: usize| sub(wide(p[k]), wide(p[0]));
            let six_volumes = dot(edge(1), cross(edge(2), edge(3)));
            if six_volumes.abs() < 1.0e-3 {
                continue;
            }
            // Outward winding for a positive orientation; the other way round otherwise.
            let outward = if six_volumes > 0.0 {
                [[0u32, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]]
            } else {
                [[0u32, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]]
            };
            let s = mesh(&p, &outward, 1000.0).expect("a tetrahedron");
            assert!(close(s.mass, 1000.0 * six_volumes.abs() / 6.0, 1.0e-12));
            for (i, center) in s.center.iter().enumerate() {
                let mean = (wide(p[0])[i] + wide(p[1])[i] + wide(p[2])[i] + wide(p[3])[i]) / 4.0;
                assert!((center - mean).abs() < 1.0e-12);
            }
            // The tensor is symmetric, and its trace is twice the sum of the squared
            // distances: positive.
            assert!((s.inertia[0][1] - s.inertia[1][0]).abs() <= 1.0e-12 * s.inertia[0][0].abs());
            assert!(s.inertia[0][0] > 0.0 && s.inertia[1][1] > 0.0 && s.inertia[2][2] > 0.0);
        }
    }

    #[test]
    fn two_boxes_side_by_side_are_one_long_box() {
        let mut rng = Rng(67);
        for _ in 0..CASES {
            let half = Vec3::new(rng.size(), rng.size(), rng.size());
            let rho = rng.density();
            let part = cuboid(half, rho).expect("a box");
            let left = part.placed(Quat::IDENTITY, Vec3::new(-half.x, 0.0, 0.0));
            let right = part.placed(Quat::IDENTITY, Vec3::new(half.x, 0.0, 0.0));
            let both = compound([left, right].into_iter()).expect("two parts");
            let whole = cuboid(Vec3::new(2.0 * half.x, half.y, half.z), rho).expect("the long box");
            assert!(close(both.mass, whole.mass, 1.0e-14));
            assert!(length(both.center) < 1.0e-14);
            assert!(tensors_close(&both.inertia, &whole.inertia, 1.0e-13));
            assert!(both.reach >= whole.reach);
            // One part alone is itself, bit for bit; none is nothing.
            assert_eq!(compound([left].into_iter()), Some(left));
            assert_eq!(compound(core::iter::empty()), None);
            // The order of the parts changes rounding only.
            let other = compound([right, left].into_iter()).expect("two parts");
            assert!(tensors_close(&both.inertia, &other.inertia, 1.0e-14));
        }
    }

    #[test]
    fn placing_turns_the_tensor_and_moves_the_centre() {
        // A quarter turn about z swaps the x and y moments.
        let s = cuboid(Vec3::new(1.0, 2.0, 3.0), 1000.0).expect("a box");
        let root_half = 0.5f32.sqrt();
        let quarter = Quat {
            x: 0.0,
            y: 0.0,
            z: root_half,
            w: root_half,
        };
        let turned = s.placed(quarter, Vec3::new(4.0, 5.0, 6.0));
        assert!(close(turned.inertia[0][0], s.inertia[1][1], 1.0e-12));
        assert!(close(turned.inertia[1][1], s.inertia[0][0], 1.0e-12));
        assert!(close(turned.inertia[2][2], s.inertia[2][2], 1.0e-12));
        assert_eq!(turned.center, [4.0, 5.0, 6.0]);
        assert_eq!(turned.mass, s.mass);

        let mut rng = Rng(68);
        for _ in 0..CASES {
            let half = Vec3::new(rng.size(), rng.size(), rng.size());
            let (rho, q, p) = (rng.density(), rng.rotation(), rng.vec(10.0));
            let own = cuboid(half, rho).expect("a box");
            let placed = own.placed(q, p);
            // The trace does not change under a rotation, and the moments do not either.
            let trace = |m: &M3| m[0][0] + m[1][1] + m[2][2];
            assert!(close(trace(&placed.inertia), trace(&own.inertia), 1.0e-13));
            let (a, b) = (
                own.principal().expect("frame"),
                placed.principal().expect("frame"),
            );
            assert!(close(
                f64::from(a.principal_moments.x),
                f64::from(b.principal_moments.x),
                1.0e-6
            ));
            assert!(close(
                f64::from(a.principal_moments.y),
                f64::from(b.principal_moments.y),
                1.0e-6
            ));
            assert!(close(
                f64::from(a.principal_moments.z),
                f64::from(b.principal_moments.z),
                1.0e-6
            ));
            assert_eq!(b.center, p);
            // Turning there and back gives the solid again.
            let back = placed
                .placed(Quat::IDENTITY, -p)
                .placed(q.conjugate(), Vec3::ZERO);
            assert!(tensors_close(&back.inertia, &own.inertia, 1.0e-12));
            // A density twice as large: twice the mass and the tensor.
            let heavy = own.scaled(2.0);
            assert_eq!(heavy.mass, 2.0 * own.mass);
            assert_eq!(heavy.inertia[1][1], 2.0 * own.inertia[1][1]);
            assert_eq!((heavy.center, heavy.reach), (own.center, own.reach));
        }
    }

    #[test]
    fn the_parallel_axis_rule_for_two_balls_on_a_rod() {
        let mut rng = Rng(69);
        for _ in 0..CASES {
            let (r, rho, d) = (rng.size(), rng.density(), rng.size() + 0.1);
            let ball = sphere(r, rho).expect("a ball");
            let two = compound(
                [
                    ball.placed(Quat::IDENTITY, Vec3::new(d, 0.0, 0.0)),
                    ball.placed(Quat::IDENTITY, Vec3::new(-d, 0.0, 0.0)),
                ]
                .into_iter(),
            )
            .expect("two balls");
            let own = ball.inertia[0][0];
            let dd = f64::from(d) * f64::from(d);
            assert!(close(two.mass, 2.0 * ball.mass, 1.0e-14));
            assert!(close(two.inertia[0][0], 2.0 * own, 1.0e-13));
            assert!(close(
                two.inertia[1][1],
                2.0 * own + 2.0 * ball.mass * dd,
                1.0e-13
            ));
            assert!(close(
                two.inertia[2][2],
                2.0 * own + 2.0 * ball.mass * dd,
                1.0e-13
            ));
            assert!(close(two.reach, f64::from(d) + f64::from(r), 1.0e-14));
            // The rod is the axis of the smallest moment, with the sign rule: +x.
            let m = two.principal().expect("frame");
            let axis = m.principal_rotation.rotate(Vec3::new(1.0, 0.0, 0.0));
            assert!((axis.x - 1.0).abs() < 1.0e-6 && m.principal_moments.x < m.principal_moments.y);
        }
    }

    fn random_symmetric(rng: &mut Rng, kind: usize) -> M3 {
        // A rotation times a diagonal times its transpose: known eigenvalues.
        let d = match kind % 4 {
            0 => [
                rng.range(0.1, 10.0),
                rng.range(0.1, 10.0),
                rng.range(0.1, 10.0),
            ],
            // two nearly equal, then three nearly equal
            1 => {
                let a = rng.range(0.1, 10.0);
                [a, a * (1.0 + rng.range(0.0, 1.0e-9)), rng.range(0.1, 10.0)]
            }
            2 => {
                let a = rng.range(0.1, 10.0);
                [
                    a,
                    a * (1.0 + rng.range(0.0, 1.0e-12)),
                    a * (1.0 + rng.range(0.0, 1.0e-12)),
                ]
            }
            _ => [
                rng.range(1.0e-6, 1.0e-3),
                rng.range(1.0, 10.0),
                rng.range(100.0, 1.0e4),
            ],
        };
        let r = rng.rotation().to_rows_f64();
        let m = mat_mul(&mat_mul(&r, &diagonal(d)), &transpose(&r));
        // exactly symmetric
        from_fn(|i| from_fn(|j| if i <= j { m[i][j] } else { m[j][i] }))
    }

    #[test]
    fn jacobi_diagonalises_any_symmetric_tensor_in_its_fixed_sweeps() {
        let mut rng = Rng(70);
        for case in 0..2_000 {
            let a = random_symmetric(&mut rng, case);
            let (values, v) = jacobi(&a);
            // V is a rotation or a reflection: V^T V = 1.
            let unit = mat_mul(&transpose(&v), &v);
            assert!(tensors_close(&unit, &diagonal([1.0; 3]), 1.0e-14));
            // A = V D V^T.
            let back = mat_mul(&mat_mul(&v, &diagonal(values)), &transpose(&v));
            assert!(tensors_close(&back, &a, 1.0e-13), "case {case}");
            // The trace is kept.
            let trace = a[0][0] + a[1][1] + a[2][2];
            assert!(close(values[0] + values[1] + values[2], trace, 1.0e-13));
            // Each column is an eigenvector: A v = lambda v.
            for (k, &lambda) in values.iter().enumerate() {
                let column = [v[0][k], v[1][k], v[2][k]];
                let av = mat_vec(&a, column);
                for i in 0..3 {
                    assert!((av[i] - lambda * column[i]).abs() <= 1.0e-12 * trace.abs());
                }
            }
        }
        // A diagonal tensor is left alone.
        let (values, v) = jacobi(&diagonal([3.0, 1.0, 2.0]));
        assert_eq!(values, [3.0, 1.0, 2.0]);
        assert_eq!(v, diagonal([1.0; 3]));
    }

    #[test]
    fn the_principal_frame_follows_its_three_rules() {
        let mut rng = Rng(71);
        for case in 0..1_000 {
            let inertia = random_symmetric(&mut rng, case);
            let solid = Solid {
                mass: 1.0,
                center: [0.0; 3],
                inertia,
                reach: 1.0,
            };
            let Ok(m) = solid.principal() else {
                // The fourth kind has a smallest moment down to 1e-6: still usable.
                panic!("case {case} was refused");
            };
            let p = m.principal_moments;
            assert!(p.x <= p.y && p.y <= p.z);
            // A unit quaternion with w not negative.
            assert!((m.principal_rotation.length_squared_f64() - 1.0).abs() < 3.0e-7);
            assert!(m.principal_rotation.w >= 0.0);
            // R diag(I) R^T is the tensor again.
            assert!(
                tensors_close(&tensor_of(&m), &inertia, 2.0e-6),
                "case {case}"
            );
            // The largest component of the first two axes is positive.
            let r = m.principal_rotation.to_rows_f64();
            for k in 0..2 {
                let axis = [r[0][k], r[1][k], r[2][k]];
                let mut largest = 0;
                for i in 1..3 {
                    if axis[i].abs() > axis[largest].abs() {
                        largest = i;
                    }
                }
                // Two components within the f32 rounding of each other may have swapped
                // places; then the rule cannot be read off the rounded axis.
                let mut runner_up = 0.0f64;
                for (i, component) in axis.iter().enumerate() {
                    if i != largest && component.abs() > runner_up {
                        runner_up = component.abs();
                    }
                }
                if axis[largest].abs() - runner_up > 1.0e-6 {
                    assert!(axis[largest] > 0.0, "case {case}, axis {k}: {axis:?}");
                }
            }
        }
    }

    #[test]
    fn a_needle_with_no_thickness_is_refused() {
        // MATH.md 4.6: a moment below 1e-9 of m r_max^2.
        let needle = cuboid(Vec3::new(1.0, 1.0e-6, 1.0e-6), 1000.0).expect("the sums");
        assert_eq!(needle.principal(), Err(MassError::NoUsableInertia));
        // The limit: I_min / (m r^2) is (hy^2 + hz^2) / 3 for a unit half length.
        let just_thick_enough = cuboid(Vec3::new(1.0, 5.0e-5, 5.0e-5), 1000.0).expect("the sums");
        assert!(just_thick_enough.principal().is_ok());
        let too_thin = cuboid(Vec3::new(1.0, 3.0e-5, 3.0e-5), 1000.0).expect("the sums");
        assert_eq!(too_thin.principal(), Err(MassError::NoUsableInertia));
        // A plate 1:50 and a rod 1:50, the extremes AT-03-02 uses, are far inside.
        assert!(
            cuboid(Vec3::new(2.5, 2.5, 0.05), 100.0)
                .expect("a plate")
                .principal()
                .is_ok()
        );
        assert!(
            cuboid(Vec3::new(2.5, 0.05, 0.05), 100.0)
                .expect("a rod")
                .principal()
                .is_ok()
        );
        // A solid with no mass, or with numbers that are not finite.
        let nothing = Solid {
            mass: 0.0,
            center: [0.0; 3],
            inertia: diagonal([1.0; 3]),
            reach: 1.0,
        };
        assert_eq!(nothing.principal(), Err(MassError::NotPositiveVolume));
        let broken = Solid {
            mass: 1.0,
            center: [f64::NAN, 0.0, 0.0],
            inertia: diagonal([1.0; 3]),
            reach: 1.0,
        };
        assert_eq!(broken.principal(), Err(MassError::InvalidInput));
    }

    #[test]
    fn a_quaternion_comes_back_from_its_matrix() {
        let mut rng = Rng(72);
        for _ in 0..5_000 {
            let q = rng.rotation();
            let back = quat_from_rows(&q.to_rows_f64());
            // The same rotation with w not negative: q or -q.
            let sign = if q.w < 0.0 { -1.0f32 } else { 1.0 };
            assert!(
                (back.x - sign * q.x).abs() < 2.0e-7,
                "{q:?} came back as {back:?}"
            );
            assert!((back.y - sign * q.y).abs() < 2.0e-7);
            assert!((back.z - sign * q.z).abs() < 2.0e-7);
            assert!((back.w - sign * q.w).abs() < 2.0e-7);
            assert!(back.w >= 0.0);
        }
        // Half turns, where w is zero and each of the other three branches is taken.
        for (axis, want) in [
            (
                diagonal([1.0, -1.0, -1.0]),
                Quat {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                    w: 0.0,
                },
            ),
            (
                diagonal([-1.0, 1.0, -1.0]),
                Quat {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                    w: 0.0,
                },
            ),
            (
                diagonal([-1.0, -1.0, 1.0]),
                Quat {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                    w: 0.0,
                },
            ),
        ] {
            assert_eq!(quat_from_rows(&axis), want);
        }
        assert_eq!(quat_from_rows(&diagonal([1.0; 3])), Quat::IDENTITY);
    }
}
