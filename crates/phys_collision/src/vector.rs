//! Three numbers in `f64`, and what the boxes, the queries and the narrow-phase do with them.
//!
//! `+ - * /` and `sqrt` in one fixed order, never a fused multiply-add, so the bits are the same on
//! every platform (`docs/spec/DETERMINISM.md` 4). Private to this crate: what goes out of it is a
//! `phys_math::Vec3`.

use phys_math::Vec3;

pub(crate) type V3 = [f64; 3];

pub(crate) const ZERO: V3 = [0.0; 3];

pub(crate) const AXES: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[inline]
pub(crate) fn wide(v: Vec3) -> V3 {
    [f64::from(v.x), f64::from(v.y), f64::from(v.z)]
}

/// Each number rounded to the nearest `f32`.
#[inline]
pub(crate) fn narrow(v: V3) -> Vec3 {
    Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

#[inline]
pub(crate) fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
pub(crate) fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
pub(crate) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// `a + t b`.
#[inline]
pub(crate) fn along(a: V3, b: V3, t: f64) -> V3 {
    [a[0] + t * b[0], a[1] + t * b[1], a[2] + t * b[2]]
}

#[inline]
pub(crate) fn scaled(a: V3, t: f64) -> V3 {
    [a[0] * t, a[1] * t, a[2] * t]
}

#[inline]
pub(crate) fn negated(a: V3) -> V3 {
    [-a[0], -a[1], -a[2]]
}

#[inline]
pub(crate) fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
pub(crate) fn length(v: V3) -> f64 {
    dot(v, v).sqrt()
}

#[inline]
pub(crate) fn larger(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

#[inline]
pub(crate) fn smaller(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// `x` between `lo` and `hi`.
#[inline]
pub(crate) fn within(x: f64, lo: f64, hi: f64) -> f64 {
    larger(lo, smaller(hi, x))
}

/// The largest of the three without their signs.
#[inline]
pub(crate) fn largest_part(v: V3) -> f64 {
    larger(larger(v[0].abs(), v[1].abs()), v[2].abs())
}

/// A unit vector square to `v`, or `None` for one of length zero.
pub(crate) fn square_to(v: V3) -> Option<V3> {
    let [x, y, z] = v.map(f64::abs);
    let least = if x <= y && x <= z {
        0
    } else if y <= z {
        1
    } else {
        2
    };
    unit(cross(v, AXES[least]))
}

/// The vector at length 1, or `None` for one of length zero (or of a length that `f64` rounds to
/// zero): it has no direction.
#[inline]
pub(crate) fn unit(v: V3) -> Option<V3> {
    let size = length(v);
    (size > 0.0).then(|| [v[0] / size, v[1] / size, v[2] / size])
}
