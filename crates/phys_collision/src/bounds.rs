//! The boxes of a shape (`docs/spec/MATH.md` 5.2): the tight box, the reach box and the box
//! of a motion; and [`Frame`], where a shape is in the world.
//!
//! **Arithmetic.** Everything here is `f64`, computed from the stored `f32` state with
//! `+ - * /` and `sqrt` in one fixed order, so the bits are the same on every platform
//! (`docs/spec/DETERMINISM.md` 4). The caller rounds once, outwards
//! (`phys_math::WideAabb::outward`). The reach box also has an allowance for the rounding of
//! these sums ([`ROUNDING`]), so "the box holds the shape" needs no tolerance anywhere
//! (`docs/phases/phase-04/PLAN.md`, C2).
//!
//! The formulas are the support functions of the shapes: how far a shape reaches along a
//! world axis (see for example C. Ericson, "Real-Time Collision Detection", 2005, section
//! 4.2.6 for a turned box). Written here from the mathematics.

use crate::hull::HullAsset;
use crate::shape::Geometry;
use crate::vector::{larger, largest_part, length, wide};
use phys_math::{Quat, Vec3, WideAabb};

/// `MATH.md` 1: contacts are made when two shapes are closer than this. In `f64`, because
/// the nearest `f32` is 4.5e-10 m less than 0.02, and a reach box must not be short.
pub const SPECULATIVE_MARGIN: f64 = 0.02;

/// `MATH.md` 1: how much an enlarged box is larger than the reach box it was made from.
pub const AABB_MARGIN: f64 = 0.1;

/// The allowance for the rounding of the sums in this file, as a part of the largest number
/// that went into them: 2^-44, which is 256 units in the last place of an `f64`. The sums
/// have some twenty operations, each off by half a unit at the most. It is 2e-10 m at 4 km,
/// a millionth of the `f32` step there.
const ROUNDING: f64 = 1.0 / (1u64 << 44) as f64;

/// A place in the world: `x_world = origin + rows * x_local`. Exact up to `f64` rounding.
///
/// ```
/// use phys_math::{Quat, Vec3};
/// let frame = phys_collision::Frame::new(Vec3::new(1.0, 2.0, 3.0), Quat::IDENTITY);
/// assert_eq!(frame.origin(), [1.0, 2.0, 3.0]);
/// ```
///
/// Only this crate sets its numbers, so the rows are always those of a rotation (finding m2 of the Phase 6
/// gate review: with rows of 1e300 a contact had the normal `inf`):
///
/// ```compile_fail,E0616
/// use phys_math::{Quat, Vec3};
/// let mut frame = phys_collision::Frame::new(Vec3::new(1.0, 2.0, 3.0), Quat::IDENTITY);
/// frame.rows[0][0] = 1e300;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub(crate) origin: [f64; 3],
    /// The rotation matrix by rows: local axes to world axes.
    pub(crate) rows: [[f64; 3]; 3],
    /// The size of the numbers the origin was summed from: what its rounding error is in
    /// proportion to, also where the sum itself came out near zero.
    size: f64,
}

impl Frame {
    /// The frame at `position`, turned by `rotation / |rotation|`.
    pub fn new(position: Vec3, rotation: Quat) -> Frame {
        let origin = wide(position);
        Frame {
            origin,
            rows: rotation.to_rows_f64(),
            size: largest_part(origin),
        }
    }

    /// Where the frame's own origin is in the world.
    #[inline]
    pub fn origin(&self) -> [f64; 3] {
        self.origin
    }

    /// The frame of a part whose origin is at `offset` in this frame's axes and whose own
    /// axes are turned by `rotation` against them.
    pub fn place(&self, offset: [f64; 3], rotation: Quat) -> Frame {
        let (r, l) = (&self.rows, rotation.to_rows_f64());
        let turned = self.turn(offset);
        let product =
            |i: usize, j: usize| r[i][0] * l[0][j] + r[i][1] * l[1][j] + r[i][2] * l[2][j];
        Frame {
            origin: [
                self.origin[0] + turned[0],
                self.origin[1] + turned[1],
                self.origin[2] + turned[2],
            ],
            rows: [
                [product(0, 0), product(0, 1), product(0, 2)],
                [product(1, 0), product(1, 1), product(1, 2)],
                [product(2, 0), product(2, 1), product(2, 2)],
            ],
            size: self.size + offset[0].abs() + offset[1].abs() + offset[2].abs(),
        }
    }

    /// The frame of a shape on a body: the body's stored position is its centre of mass,
    /// so the shape is at `x + R(q) (p_local - c)` (`MATH.md` 1 and 2.4).
    pub fn of_shape(
        position: Vec3,
        orientation: Quat,
        center_of_mass: Vec3,
        local_position: Vec3,
        local_rotation: Quat,
    ) -> Frame {
        let (p, c) = (wide(local_position), wide(center_of_mass));
        Frame::new(position, orientation)
            .place([p[0] - c[0], p[1] - c[1], p[2] - c[2]], local_rotation)
    }

    /// A direction in this frame's axes, in world axes.
    #[inline]
    pub fn turn(&self, v: [f64; 3]) -> [f64; 3] {
        self.rows.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2])
    }

    /// A direction in world axes, in this frame's axes.
    #[inline]
    pub fn turn_back(&self, v: [f64; 3]) -> [f64; 3] {
        let r = &self.rows;
        [
            r[0][0] * v[0] + r[1][0] * v[1] + r[2][0] * v[2],
            r[0][1] * v[0] + r[1][1] * v[1] + r[2][1] * v[2],
            r[0][2] * v[0] + r[1][2] * v[1] + r[2][2] * v[2],
        ]
    }

    /// A world point in this frame's axes.
    #[inline]
    pub fn to_local(&self, p: [f64; 3]) -> [f64; 3] {
        let o = self.origin;
        self.turn_back([p[0] - o[0], p[1] - o[1], p[2] - o[2]])
    }

    /// A point given in this frame's axes, in the world.
    #[inline]
    pub fn to_world(&self, p: [f64; 3]) -> [f64; 3] {
        let (o, t) = (self.origin, self.turn(p));
        [o[0] + t[0], o[1] + t[1], o[2] + t[2]]
    }
}

/// How far a point at distance 1 from the axis goes, in a straight line, when a body turns
/// from `from` to `to`: `2 sin(angle / 2)`. That is twice the length of the vector part of
/// `to * from^-1`, so it needs no trigonometric function, and it is never more than the
/// angle itself.
pub fn chord(from: Quat, to: Quat) -> f64 {
    let a = [to.x, to.y, to.z, to.w].map(f64::from);
    let b = [from.x, from.y, from.z, from.w].map(f64::from);
    // The vector part of `a * conjugate(b)`.
    let v = [
        a[0] * b[3] - a[3] * b[0] + a[2] * b[1] - a[1] * b[2],
        a[1] * b[3] - a[3] * b[1] + a[0] * b[2] - a[2] * b[0],
        a[2] * b[3] - a[3] * b[2] + a[1] * b[0] - a[0] * b[1],
    ];
    let squares = |q: [f64; 4]| q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
    2.0 * length(v) / (squares(a) * squares(b)).sqrt()
}

/// The movement of a body during a tick, or a part of one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// The stored position (the centre of mass) at the start: the point it turns about.
    pub center: [f64; 3],
    /// How far that point moves.
    pub displacement: [f64; 3],
    /// How far a point at distance 1 from the centre is carried by the turn, at the most:
    /// the [`chord`] between two known poses, or an angle.
    pub turn: f64,
}

impl Motion {
    /// The motion between two poses.
    pub fn between(from: (Vec3, Quat), to: (Vec3, Quat)) -> Motion {
        let (a, b) = (wide(from.0), wide(to.0));
        Motion {
            center: a,
            displacement: [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
            turn: chord(from.1, to.1),
        }
    }

    /// The motion of a body that keeps its velocities for `seconds`. The turn is `|w| t`,
    /// which is not less than the angle the integrator turns by (`MATH.md` 3.3).
    pub fn steady(position: Vec3, linear: Vec3, angular: Vec3, seconds: f64) -> Motion {
        Motion {
            center: wide(position),
            displacement: wide(linear).map(|v| v * seconds),
            turn: length(wide(angular)) * seconds,
        }
    }
}

impl Geometry {
    /// The smallest axis-aligned box around the shape at `frame`, or `None` if it is a
    /// hull and `hulls` has no asset in its slot.
    pub fn tight_box(&self, frame: &Frame, hulls: &[HullAsset]) -> Option<WideAabb> {
        let c = frame.origin;
        Some(match *self {
            Geometry::Sphere { radius } => {
                let r = f64::from(radius);
                WideAabb::around(c, [r, r, r])
            }
            Geometry::Box { half_extents } => {
                let h = wide(half_extents);
                let half = frame
                    .rows
                    .map(|r| r[0].abs() * h[0] + r[1].abs() * h[1] + r[2].abs() * h[2]);
                WideAabb::around(c, half)
            }
            Geometry::Capsule {
                half_height,
                radius,
            } => {
                // The two end spheres: the axis is the shape's Y.
                let (h, r) = (f64::from(half_height), f64::from(radius));
                WideAabb::around(c, frame.rows.map(|row| row[1].abs() * h + r))
            }
            Geometry::Hull { slot } => {
                let mut corners = hulls.get(slot as usize)?.corners().iter();
                let first = frame.turn(wide(*corners.next()?));
                let mut b = WideAabb {
                    min: first,
                    max: first,
                };
                for corner in corners {
                    b.include(frame.turn(wide(*corner)));
                }
                WideAabb {
                    min: [b.min[0] + c[0], b.min[1] + c[1], b.min[2] + c[2]],
                    max: [b.max[0] + c[0], b.max[1] + c[1], b.max[2] + c[2]],
                }
            }
        })
    }

    /// The largest distance from the world point `from` to a point of the shape: the
    /// `r_max` of `MATH.md` 5.2 for this shape. `None` as [`Geometry::tight_box`].
    pub fn farthest(&self, frame: &Frame, from: [f64; 3], hulls: &[HullAsset]) -> Option<f64> {
        let p = frame.to_local(from);
        Some(match *self {
            Geometry::Sphere { radius } => length(p) + f64::from(radius),
            Geometry::Box { half_extents } => {
                // The farthest corner is the one on the other side on every axis.
                let h = wide(half_extents);
                length([p[0].abs() + h[0], p[1].abs() + h[1], p[2].abs() + h[2]])
            }
            Geometry::Capsule {
                half_height,
                radius,
            } => {
                let h = f64::from(half_height);
                length([p[0], p[1].abs() + h, p[2]]) + f64::from(radius)
            }
            Geometry::Hull { slot } => {
                let mut most = 0.0;
                for corner in hulls.get(slot as usize)?.corners() {
                    let q = wide(*corner);
                    let d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
                    most = larger(most, d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
                }
                most.sqrt()
            }
        })
    }

    /// The reach box: the tight box grown by [`SPECULATIVE_MARGIN`] on every side, and by
    /// the allowance for rounding.
    pub fn reach_box(&self, frame: &Frame, hulls: &[HullAsset]) -> Option<WideAabb> {
        let tight = self.tight_box(frame, hulls)?;
        // Every number that went into a side is at most the frame's own size, or the
        // size of the shape, which the box shows.
        let size = frame.size + 2.0 * tight.farthest_coordinate();
        Some(tight.grown(SPECULATIVE_MARGIN + ROUNDING * size))
    }

    /// The box of a motion (`MATH.md` 5.2): the reach box at the start, joined with the
    /// same box moved by the displacement, and grown by `r_max * turn`. No point of a
    /// turning body is farther than that from where the straight move alone would put it.
    ///
    /// It holds the reach box at the end of the motion too, as [`Geometry::reach_box`]
    /// computes it there, **with no tolerance**: the second allowance is larger than the
    /// difference of the two roundings. The world relies on it: a box that a refit stored
    /// must never be judged too small when the same state is loaded.
    ///
    /// `frame` is the shape at the start of the motion.
    pub fn motion_box(
        &self,
        frame: &Frame,
        motion: &Motion,
        hulls: &[HullAsset],
    ) -> Option<WideAabb> {
        let reach = self.reach_box(frame, hulls)?;
        let radius = self.farthest(frame, motion.center, hulls)?;
        let size = frame.size + largest_part(motion.displacement) + radius;
        let more = radius * motion.turn + 8.0 * ROUNDING * size;
        Some(reach.swept(motion.displacement).grown(more))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::ShapeRecord;

    /// SplitMix64 (Steele, Lea and Flood, 2014).
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
        }

        fn vec(&mut self, size: f64) -> Vec3 {
            let mut x = || self.range(-size, size) as f32;
            Vec3::new(x(), x(), x())
        }

        /// A length between `lo` and `hi`, every size as likely as any other.
        fn size(&mut self, lo: f64, hi: f64) -> f64 {
            let ln = |x: f64| f64::from(phys_math::det::ln(x as f32));
            f64::from(phys_math::det::exp(self.range(ln(lo), ln(hi)) as f32))
        }

        fn unit(&mut self) -> Vec3 {
            loop {
                let v = self.vec(1.0);
                let l = v.length();
                if l > 0.1 && l <= 1.0 {
                    return v.scale(1.0 / l);
                }
            }
        }

        fn quat(&mut self) -> Quat {
            loop {
                let mut x = || self.range(-1.0, 1.0) as f32;
                let q = Quat {
                    x: x(),
                    y: x(),
                    z: x(),
                    w: x(),
                };
                let l = q.length_squared_f64();
                if l > 0.01 && l <= 1.0 {
                    return q.normalized();
                }
            }
        }

        /// A rotation about a random axis by `angle` radians.
        fn turn_by(&mut self, angle: f64) -> Quat {
            let axis = self.unit();
            let (s, c) = phys_math::det::sin_cos((angle / 2.0) as f32);
            Quat {
                x: axis.x * s,
                y: axis.y * s,
                z: axis.z * s,
                w: c,
            }
            .normalized()
        }
    }

    /// A shape of each kind, about `size` metres long, and the hull table it needs.
    fn draw(rng: &mut Rng, kind: usize, size: f64) -> (Geometry, Vec<HullAsset>) {
        let side = |rng: &mut Rng| (size * rng.range(0.2, 0.5)) as f32;
        match kind {
            0 => (Geometry::Sphere { radius: side(rng) }, Vec::new()),
            1 => {
                let half_extents = Vec3::new(side(rng), side(rng), side(rng));
                (Geometry::Box { half_extents }, Vec::new())
            }
            2 => {
                let (half_height, radius) = (side(rng), side(rng));
                (
                    Geometry::Capsule {
                        half_height,
                        radius,
                    },
                    Vec::new(),
                )
            }
            _ => loop {
                // A hull that need not have its own origin inside.
                let shift = rng.vec(0.5 * size);
                let points: Vec<Vec3> = (0..12).map(|_| rng.vec(0.5 * size) + shift).collect();
                if let Ok(hull) = HullAsset::build(&points) {
                    return (Geometry::Hull { slot: 0 }, vec![hull]);
                }
            },
        }
    }

    /// Points of the surface, in the shape's own axes: every corner, or for the round
    /// shapes the point farthest along each of many directions.
    fn surface_points(geometry: &Geometry, hulls: &[HullAsset], rng: &mut Rng) -> Vec<[f64; 3]> {
        let directions: Vec<[f64; 3]> = (0..200)
            .map(|_| {
                let d = wide(rng.unit());
                let l = length(d);
                d.map(|x| x / l)
            })
            .collect();
        match *geometry {
            Geometry::Sphere { radius } => directions
                .iter()
                .map(|d| d.map(|x| x * f64::from(radius)))
                .collect(),
            Geometry::Box { half_extents } => {
                let h = wide(half_extents);
                (0..8)
                    .map(|k: u32| {
                        core::array::from_fn(|i| if k >> i & 1 == 0 { -h[i] } else { h[i] })
                    })
                    .collect()
            }
            Geometry::Capsule {
                half_height,
                radius,
            } => directions
                .iter()
                .map(|d| {
                    let end = if d[1] < 0.0 {
                        -half_height
                    } else {
                        half_height
                    };
                    let r = f64::from(radius);
                    [d[0] * r, d[1] * r + f64::from(end), d[2] * r]
                })
                .collect(),
            Geometry::Hull { slot } => hulls[slot as usize]
                .corners()
                .iter()
                .map(|p| wide(*p))
                .collect(),
        }
    }

    /// The point of the shape that is farthest along world axis `axis`, forwards or
    /// backwards, in the shape's own axes.
    fn support(geometry: &Geometry, hulls: &[HullAsset], d: [f64; 3]) -> [f64; 3] {
        let sign = |x: f64| if x < 0.0 { -1.0 } else { 1.0 };
        match *geometry {
            Geometry::Sphere { radius } => d.map(|x| x * f64::from(radius)),
            Geometry::Box { half_extents } => {
                let h = wide(half_extents);
                core::array::from_fn(|i| sign(d[i]) * h[i])
            }
            Geometry::Capsule {
                half_height,
                radius,
            } => {
                let r = f64::from(radius);
                let end = sign(d[1]) * f64::from(half_height);
                [d[0] * r, d[1] * r + end, d[2] * r]
            }
            Geometry::Hull { slot } => {
                let along = |p: &Vec3| {
                    f64::from(p.x) * d[0] + f64::from(p.y) * d[1] + f64::from(p.z) * d[2]
                };
                let corners = hulls[slot as usize].corners();
                let mut best = corners[0];
                for p in corners {
                    if along(p) > along(&best) {
                        best = *p;
                    }
                }
                wide(best)
            }
        }
    }

    fn holds(b: &WideAabb, p: [f64; 3], slack: f64) -> bool {
        (0..3).all(|i| b.min[i] - slack <= p[i] && p[i] <= b.max[i] + slack)
    }

    /// `PLAN.md`, step 1: "every box holds every corner and extreme point of its shape,
    /// over random poses and sizes from 0.01 to 100 m". And it is the smallest such box:
    /// on each of its six sides there is a point of the shape.
    #[test]
    fn the_tight_box_holds_the_shape_and_touches_it_on_every_side() {
        let mut rng = Rng(11);
        for case in 0..2000 {
            let size = rng.size(0.01, 100.0);
            let (geometry, hulls) = draw(&mut rng, case % 4, size);
            let far = rng.size(0.1, 4000.0);
            let frame = Frame::new(rng.vec(far), rng.quat());
            let b = geometry.tight_box(&frame, &hulls).expect("a box");
            let slack = 1.0e-13 * (far + size);
            for p in surface_points(&geometry, &hulls, &mut rng) {
                assert!(holds(&b, frame.to_world(p), slack), "{geometry:?}");
            }
            for axis in 0..3 {
                for (sign, side) in [(-1.0, b.min[axis]), (1.0, b.max[axis])] {
                    let mut d = [0.0; 3];
                    d[axis] = sign;
                    let p = frame.to_world(support(&geometry, &hulls, frame.turn_back(d)));
                    assert!((p[axis] - side).abs() <= 2.0 * slack, "{geometry:?}");
                }
            }
        }
    }

    #[test]
    fn the_reach_box_is_the_tight_box_and_the_margin() {
        let mut rng = Rng(12);
        for case in 0..2000 {
            let size = rng.size(0.01, 100.0);
            let (geometry, hulls) = draw(&mut rng, case % 4, size);
            let far = rng.size(0.1, 4000.0);
            let frame = Frame::new(rng.vec(far), rng.quat());
            let tight = geometry.tight_box(&frame, &hulls).expect("a box");
            let reach = geometry.reach_box(&frame, &hulls).expect("a box");
            for i in 0..3 {
                for grown in [tight.min[i] - reach.min[i], reach.max[i] - tight.max[i]] {
                    // Never less than the margin, and more only by the allowance.
                    assert!(grown >= 0.02, "{grown}");
                    assert!(grown <= 0.02 + 1.0e-9, "{grown}");
                }
            }
        }
    }

    #[test]
    fn farthest_is_the_distance_of_the_farthest_point() {
        let mut rng = Rng(13);
        for case in 0..2000 {
            let size = rng.size(0.01, 100.0);
            let (geometry, hulls) = draw(&mut rng, case % 4, size);
            let frame = Frame::new(rng.vec(10.0), rng.quat());
            let from = frame.to_world(wide(rng.vec(size)));
            let far = geometry.farthest(&frame, from, &hulls).expect("a distance");
            let distance = |p: [f64; 3]| {
                let w = frame.to_world(p);
                length([w[0] - from[0], w[1] - from[1], w[2] - from[2]])
            };
            let mut most = 0.0;
            for p in surface_points(&geometry, &hulls, &mut rng) {
                most = larger(most, distance(p));
            }
            // No point is farther, and the farthest of the sample comes close: exactly
            // for the shapes with corners, by the sample's coarseness for the round ones.
            assert!(most <= far + 1.0e-12 * (size + 10.0), "{most} {far}");
            let near_enough = if case % 4 == 1 || case % 4 == 3 {
                1.0e-12 * (size + 10.0)
            } else {
                0.2 * size
            };
            assert!(most >= far - near_enough, "{most} {far}");
            // For a round shape the farthest point is on the line through the centre (of
            // the sphere, or of the farther end).
            let l = frame.to_local(from);
            match geometry {
                Geometry::Sphere { .. } => {
                    let d = length(l);
                    let p = support(&geometry, &hulls, l.map(|x| -x / d));
                    assert!((distance(p) - far).abs() < 1.0e-12 * (size + 10.0));
                }
                Geometry::Capsule { half_height, .. } => {
                    let end = if l[1] < 0.0 {
                        half_height
                    } else {
                        -half_height
                    };
                    let to = [-l[0], f64::from(end) - l[1], -l[2]];
                    let d = length(to);
                    let p = support(&geometry, &hulls, to.map(|x| x / d));
                    assert!((distance(p) - far).abs() < 1.0e-12 * (size + 10.0));
                }
                _ => {}
            }
        }
    }

    #[test]
    fn the_chord_is_twice_the_sine_of_half_the_angle() {
        let mut rng = Rng(14);
        for _ in 0..2000 {
            let angle = rng.range(0.0, 3.1);
            let from = rng.quat();
            let to = rng.turn_by(angle) * from;
            // Half the angle again, from the sine, so that one rounding of an `f32`
            // function is all there is between the two.
            let wants = 2.0 * f64::from(phys_math::det::sin((angle / 2.0) as f32));
            let got = chord(from, to);
            assert!((got - wants).abs() < 1.0e-6, "{angle}: {got} {wants}");
            // The same for the other quaternion of the same rotation, and for lengths
            // that are not 1.
            let other = Quat {
                x: -2.0 * to.x,
                y: -2.0 * to.y,
                z: -2.0 * to.z,
                w: -2.0 * to.w,
            };
            assert!((chord(from, other) - got).abs() < 1.0e-12);
            assert!((chord(to, from) - got).abs() < 1.0e-12);
        }
        let q = rng.quat();
        assert!(chord(q, q) < 1.0e-15);
    }

    /// Every point of the shape, at the start, at the end and on the way, is in the box.
    /// The way: the straight line for the centre, the turn about one axis at one rate.
    #[test]
    fn the_motion_box_holds_the_shape_all_the_way() {
        let mut rng = Rng(15);
        for case in 0..2000 {
            let size = rng.size(0.01, 100.0);
            let (geometry, hulls) = draw(&mut rng, case % 4, size);
            let center = rng.vec(100.0);
            let start = rng.quat();
            let offset = wide(rng.vec(size));
            let local = rng.quat();
            let way = rng.size(0.001, 50.0);
            let displacement = wide(rng.unit()).map(|x| x * way);
            let angle = rng.range(0.0, 3.0);
            let axis = rng.unit();
            let pose = |part: f64| {
                let (s, c) = phys_math::det::sin_cos((angle * part / 2.0) as f32);
                let q = Quat {
                    x: axis.x * s,
                    y: axis.y * s,
                    z: axis.z * s,
                    w: c,
                };
                let at: [f64; 3] =
                    core::array::from_fn(|i| wide(center)[i] + part * displacement[i]);
                let x = Vec3::new(at[0] as f32, at[1] as f32, at[2] as f32);
                (x, (q * start).normalized())
            };
            let frame = |(x, q): (Vec3, Quat)| Frame::new(x, q).place(offset, local);
            let motion = Motion::between(pose(0.0), pose(1.0));
            let b = geometry
                .motion_box(&frame(pose(0.0)), &motion, &hulls)
                .expect("a box");
            let points = surface_points(&geometry, &hulls, &mut rng);
            for part in [0.0, 0.1, 0.5, 0.9, 1.0] {
                let at = frame(pose(part));
                for p in &points {
                    // The poses between are rounded to `f32`: 1e-5 m at 100 m.
                    assert!(holds(&b, at.to_world(*p), 0.0), "{part} {geometry:?}");
                }
            }
            // The steady motion of the same body over the same time holds it as well.
            let w = axis.scale(angle as f32);
            let v = Vec3::new(
                displacement[0] as f32,
                displacement[1] as f32,
                displacement[2] as f32,
            );
            let steady = Motion::steady(center, v, w, 1.0);
            assert!((steady.turn - angle).abs() < 1.0e-5);
            let c = geometry
                .motion_box(&frame(pose(0.0)), &steady, &hulls)
                .expect("a box");
            for p in &points {
                assert!(holds(&c, frame(pose(1.0)).to_world(*p), 0.0));
            }
        }
    }

    /// What the world relies on, with no tolerance: the rounded motion box holds the
    /// rounded reach box at both ends. The poses are chosen so that coordinates cancel to
    /// near zero, where an `f32` step is far smaller than the rounding of the sums.
    #[test]
    fn the_rounded_motion_box_holds_the_rounded_reach_box_at_both_ends() {
        let mut rng = Rng(16);
        for case in 0..40_000 {
            let size = rng.size(0.01, 100.0);
            let kind = if case % 50 == 0 { 3 } else { case % 3 };
            let (geometry, hulls) = draw(&mut rng, kind, size);
            let far = rng.size(0.01, 1.0e6);
            let x0 = rng.vec(far);
            let q0 = rng.quat();
            // Half of the cases do not move or turn, or only one of the two.
            let x1 = match case % 4 {
                0 => x0,
                1 => Vec3::new(0.0, x0.y, -x0.z),
                _ => x0 + rng.vec(0.01 * far),
            };
            let q1 = match case % 3 {
                0 => q0,
                _ => {
                    let angle = rng.range(0.0, 0.2);
                    (rng.turn_by(angle) * q0).normalized()
                }
            };
            // The shape's origin near the body's, or exactly where the world's origin is.
            let offset = if case % 5 == 0 {
                Frame::new(x0, q0).to_local([0.0; 3])
            } else {
                wide(rng.vec(size))
            };
            let local = rng.quat();
            let (f0, f1) = (
                Frame::new(x0, q0).place(offset, local),
                Frame::new(x1, q1).place(offset, local),
            );
            let b = geometry
                .motion_box(&f0, &Motion::between((x0, q0), (x1, q1)), &hulls)
                .expect("a box")
                .outward();
            for f in [&f0, &f1] {
                let reach = geometry.reach_box(f, &hulls).expect("a box").outward();
                assert!(
                    b.contains(&reach),
                    "case {case}: {geometry:?} {b:?} {reach:?}"
                );
            }
        }
    }

    #[test]
    fn a_frame_places_a_shape_on_a_body() {
        let mut rng = Rng(17);
        for _ in 0..2000 {
            let (x, c, p, point) = (rng.vec(50.0), rng.vec(2.0), rng.vec(2.0), rng.vec(1.0));
            let (q, l) = (rng.quat(), rng.quat());
            let frame = Frame::of_shape(x, q, c, p, l);
            // The long way round: shape to body, less the centre of mass, body to world.
            let in_body = l.rotate(point) + p - c;
            let wants = wide(q.rotate(in_body) + x);
            let got = frame.to_world(wide(point));
            for i in 0..3 {
                assert!((got[i] - wants[i]).abs() < 2.0e-5, "{got:?} {wants:?}");
            }
            let (back, d) = (frame.to_local(got), wide(point));
            assert!((0..3).all(|i| (back[i] - d[i]).abs() < 1.0e-12));
            let there_and_back = frame.turn_back(frame.turn(d));
            assert!((0..3).all(|i| (there_and_back[i] - d[i]).abs() < 1.0e-13));
        }
    }

    #[test]
    fn a_hull_without_its_asset_has_no_box() {
        let lost = Geometry::Hull { slot: 1 };
        let frame = Frame::new(Vec3::ZERO, Quat::IDENTITY);
        assert_eq!(lost.tight_box(&frame, &[]), None);
        assert_eq!(lost.reach_box(&frame, &[]), None);
        assert_eq!(lost.farthest(&frame, [0.0; 3], &[]), None);
        let still = Motion::steady(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, 1.0);
        assert_eq!(lost.motion_box(&frame, &still, &[]), None);
        // A record that was never used has a sphere of radius 0: a box of one point.
        let empty = ShapeRecord::EMPTY.geometry;
        let b = empty.tight_box(&frame, &[]).expect("a point");
        assert_eq!((b.min, b.max), ([0.0; 3], [0.0; 3]));
    }
}
