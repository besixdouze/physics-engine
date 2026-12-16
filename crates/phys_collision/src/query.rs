//! What a query asks of one shape: where a ray meets it, and whether a ball or a box
//! touches it (`docs/spec/MATH.md` 14; `docs/phases/phase-04/PLAN.md`, C8 to C10). Always
//! the real shape, never its box.
//!
//! **Shapes are solid and closed.** A ray that starts inside a shape or on its surface hits
//! it at distance 0, with the normal against the ray. A volume that only touches a shape
//! touches it.
//!
//! **Arithmetic.** `f64` with `+ - * /` and `sqrt` in one fixed order, as in `bounds.rs`, so
//! the bits are the same on every platform (`docs/spec/DETERMINISM.md` 4). The work is done
//! in the frame of the shape or of the query box, so it loses nothing far from the origin.
//!
//! **Methods**, all textbook geometry, written here from the mathematics (see for example
//! C. Ericson, "Real-Time Collision Detection", 2005, chapters 4 and 5):
//! - ray against a ball: the quadratic, with the distance from the centre to the line taken
//!   first, so that a far start does not cancel;
//! - ray against a capsule: the round side and the two end balls;
//! - ray against a box or a hull: the ray cut by the plane of every face (Cyrus and Beck);
//! - ball against a shape: the distance from the centre to the shape;
//! - box against a ball or a capsule: the distance from the box to the centre, or to the
//!   axis segment;
//! - box against a box or a hull: separating axes: the faces of both, and every edge of
//!   the one crossed with every edge of the other.

use crate::bounds::{Frame, larger, length, wide};
use crate::hull::{HullAsset, MAX_HULL_CORNERS};
use crate::shape::Geometry;
use phys_math::{Aabb, Vec3};

type V3 = [f64; 3];

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// `a + t b`.
fn along(a: V3, b: V3, t: f64) -> V3 {
    [a[0] + t * b[0], a[1] + t * b[1], a[2] + t * b[2]]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn smaller(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// `x` between `lo` and `hi`.
fn within(x: f64, lo: f64, hi: f64) -> f64 {
    larger(lo, smaller(hi, x))
}

/// A hull shape names an asset slot that holds no asset. The answer is not known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoAsset;

/// A ray: a point, a unit direction and a length in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beam {
    pub origin: [f64; 3],
    pub direction: [f64; 3],
    pub length: f64,
}

/// Where a ray enters a shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    /// Metres along the ray, from 0 to its length.
    pub distance: f64,
    /// Unit length, out of the shape.
    pub normal: [f64; 3],
}

impl Beam {
    /// The direction is made length 1. It must be finite and not zero.
    pub fn new(origin: Vec3, direction: Vec3, length_of_ray: f32) -> Beam {
        let d = wide(direction);
        let size = length(d);
        Beam {
            origin: wide(origin),
            direction: d.map(|x| x / size),
            length: f64::from(length_of_ray),
        }
    }

    /// The point at distance `t`.
    pub fn at(&self, t: f64) -> [f64; 3] {
        along(self.origin, self.direction, t)
    }

    /// Whether the first `reach` metres of the ray meet the box: the ray cut by the three
    /// pairs of planes. Never `false` for a box the ray does meet: the quotients are each
    /// off by less than 2^-51 of themselves, and the last comparison gives that away.
    pub fn meets(&self, aabb: &Aabb, reach: f64) -> bool {
        const SLACK: f64 = 1.0 + 1.0 / (1u64 << 49) as f64;
        let (lo, hi) = (wide(aabb.min), wide(aabb.max));
        let (mut enter, mut leave) = (0.0, reach);
        for ((o, d), (lo, hi)) in self
            .origin
            .iter()
            .zip(&self.direction)
            .zip(lo.iter().zip(&hi))
        {
            if *d == 0.0 {
                if o < lo || o > hi {
                    return false;
                }
                continue;
            }
            let (to_lo, to_hi) = ((lo - o) / d, (hi - o) / d);
            enter = larger(enter, smaller(to_lo, to_hi));
            leave = smaller(leave, larger(to_lo, to_hi));
        }
        enter <= leave * SLACK
    }
}

/// How a ray meets a shape, in the shape's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Entry {
    /// It starts inside, or on the surface.
    Inside,
    /// It comes in at this distance, where the surface has this outward normal (of any
    /// length).
    Surface(f64, V3),
}

/// The part of a ray that is inside a set of half spaces, as it is cut down plane by plane.
struct Clip {
    enter: f64,
    leave: f64,
    normal: V3,
    /// The ray starts inside every half space so far.
    inside: bool,
}

impl Clip {
    fn new() -> Clip {
        Clip {
            enter: f64::NEG_INFINITY,
            leave: f64::INFINITY,
            normal: [0.0; 3],
            inside: true,
        }
    }

    /// Cuts with the half space `normal . x <= offset`. `room` is how much of the offset is
    /// left at the start of the ray, `offset - normal . origin`.
    fn cut(&mut self, normal: V3, room: f64, direction: V3) {
        self.inside &= room >= 0.0;
        let speed = dot(normal, direction);
        if speed > 0.0 {
            self.leave = smaller(self.leave, room / speed);
        } else if speed < 0.0 {
            let t = room / speed;
            if t > self.enter {
                self.enter = t;
                self.normal = normal;
            }
        } else if room < 0.0 {
            // Alongside the plane and outside it.
            self.leave = f64::NEG_INFINITY;
        }
    }

    fn result(&self, reach: f64) -> Option<Entry> {
        if self.inside {
            return Some(Entry::Inside);
        }
        let hit = self.enter >= 0.0 && self.enter <= self.leave && self.enter <= reach;
        hit.then_some(Entry::Surface(self.enter, self.normal))
    }
}

/// A ray from `m`, seen from the centre of a ball.
fn ray_ball(m: V3, d: V3, radius: f64, reach: f64) -> Option<Entry> {
    let r2 = radius * radius;
    if dot(m, m) <= r2 {
        return Some(Entry::Inside);
    }
    let b = dot(m, d);
    if b >= 0.0 {
        return None;
    }
    // From the centre to the nearest point of the line.
    let off = along(m, d, -b);
    let half_chord2 = r2 - dot(off, off);
    if half_chord2 < 0.0 {
        return None;
    }
    let t = larger(0.0, -b - half_chord2.sqrt());
    (t <= reach).then(|| Entry::Surface(t, along(m, d, t)))
}

/// From the nearest point of a capsule's axis segment to `p`. The axis is Y.
fn off_the_axis(p: V3, half_height: f64) -> V3 {
    [p[0], p[1] - within(p[1], -half_height, half_height), p[2]]
}

/// A ray from `m`, in the frame of a capsule along the Y axis.
fn ray_capsule(m: V3, d: V3, half_height: f64, radius: f64, reach: f64) -> Option<Entry> {
    let off = off_the_axis(m, half_height);
    if dot(off, off) <= radius * radius {
        return Some(Entry::Inside);
    }
    let mut first = f64::INFINITY;
    let mut best = None;
    // The round side, seen along the axis: a circle.
    let a = d[0] * d[0] + d[2] * d[2];
    if a > 0.0 {
        let beside = m[0] * d[2] - m[2] * d[0];
        let disc = a * radius * radius - beside * beside;
        if disc >= 0.0 {
            let t = (-(m[0] * d[0] + m[2] * d[2]) - disc.sqrt()) / a;
            let p = along(m, d, t);
            if t >= 0.0 && t <= reach && p[1].abs() <= half_height {
                first = t;
                best = Some(Entry::Surface(t, [p[0], 0.0, p[2]]));
            }
        }
    }
    for end in [-half_height, half_height] {
        match ray_ball(sub(m, [0.0, end, 0.0]), d, radius, reach) {
            Some(Entry::Surface(t, _)) if t >= first => {}
            Some(entry) => {
                if let Entry::Surface(t, _) = entry {
                    first = t;
                }
                best = Some(entry);
            }
            None => {}
        }
    }
    best
}

/// The corners of a triangle of a hull.
fn corners_of(hull: &HullAsset, triangle: &[u8; 3]) -> [V3; 3] {
    let corners = hull.corners();
    triangle.map(|index| wide(corners[usize::from(index)]))
}

/// The outward normal of a triangle that is counter-clockwise seen from outside. Not of
/// unit length.
fn normal_of([a, b, c]: [V3; 3]) -> V3 {
    cross(sub(b, a), sub(c, a))
}

/// The square of the distance from `p` to a box around the origin.
fn box_distance2(p: V3, half: V3) -> f64 {
    let over = |k: usize| larger(0.0, p[k].abs() - half[k]);
    let d = [over(0), over(1), over(2)];
    dot(d, d)
}

/// The square of the distance from `p` to the segment from `a` to `b`.
fn segment_distance2(p: V3, a: V3, b: V3) -> f64 {
    let (way, from) = (sub(b, a), sub(p, a));
    let size = dot(way, way);
    let t = if size > 0.0 {
        within(dot(from, way) / size, 0.0, 1.0)
    } else {
        0.0
    };
    let off = sub(from, along([0.0; 3], way, t));
    dot(off, off)
}

/// The square of the distance from `p` to a hull; 0 inside. From outside it is the distance
/// to the nearest triangle of the surface.
///
/// Every triangle is measured, also those whose plane `p` is behind. In exact numbers they
/// could be left out. But a flat side of several triangles has several planes that differ
/// by a rounding, and a point on that side can be outside the plane of a far triangle and
/// inside that of the one it lies on.
fn hull_distance2(p: V3, hull: &HullAsset) -> f64 {
    let mut best = f64::INFINITY;
    let mut inside = true;
    for triangle in hull.triangles() {
        let corners = corners_of(hull, triangle);
        let normal = normal_of(corners);
        let height = dot(normal, sub(p, corners[0]));
        inside &= height <= 0.0;
        let mut over_the_face = true;
        for k in 0..3 {
            let (a, b) = (corners[k], corners[(k + 1) % 3]);
            best = smaller(best, segment_distance2(p, a, b));
            over_the_face &= dot(cross(normal, sub(b, a)), sub(p, a)) >= 0.0;
        }
        if over_the_face {
            best = smaller(best, height * height / dot(normal, normal));
        }
    }
    if inside { 0.0 } else { best }
}

/// The square of the distance between the segment from `a` to `b` and a box around the
/// origin. Along the segment the square of the distance to the box is a convex function,
/// and a quadratic between the points where the segment crosses a plane of a face. Every
/// such piece is minimised.
fn segment_box_distance2(a: V3, b: V3, half: V3) -> f64 {
    let way = sub(b, a);
    let mut stops = [0.0f64; 8];
    let mut count = 1;
    for k in 0..3 {
        for side in [-half[k], half[k]] {
            let t = (side - a[k]) / way[k];
            // False for the NaN and the infinities of a segment along the plane.
            if t > 0.0 && t < 1.0 {
                stops[count] = t;
                count += 1;
            }
        }
    }
    stops[count] = 1.0;
    let stops = &mut stops[..=count];
    stops.sort_unstable_by(f64::total_cmp);
    let mut best = smaller(box_distance2(a, half), box_distance2(b, half));
    for piece in stops.windows(2) {
        let middle = along(a, way, 0.5 * (piece[0] + piece[1]));
        // The distance on this piece is measured to these planes.
        let (mut square, mut slope) = (0.0, 0.0);
        for k in 0..3 {
            if middle[k].abs() > half[k] {
                let side = if middle[k] > 0.0 { half[k] } else { -half[k] };
                square += way[k] * way[k];
                slope += way[k] * (a[k] - side);
            }
        }
        let t = if square > 0.0 {
            within(-slope / square, piece[0], piece[1])
        } else {
            piece[0]
        };
        best = smaller(best, box_distance2(along(a, way, t), half));
    }
    best
}

/// Whether all the points are on one side of the box around the origin, seen along `axis`.
/// Every vector is a fair axis, whatever its length, also one that rounding made: the
/// projections are those of the vector as it is. A zero axis separates nothing.
fn separates(axis: V3, points: &[V3], half: V3) -> bool {
    let reach = axis[0].abs() * half[0] + axis[1].abs() * half[1] + axis[2].abs() * half[2];
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in points {
        let x = dot(axis, *p);
        low = smaller(low, x);
        high = larger(high, x);
    }
    low > reach || high < -reach
}

/// The axes `x`, `y` and `z`, each crossed with `edge`.
fn crossed_with_the_axes([x, y, z]: V3) -> [V3; 3] {
    [[0.0, -z, y], [z, 0.0, -x], [-y, x, 0.0]]
}

const AXES: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn asset(slot: u32, hulls: &[HullAsset]) -> Result<&HullAsset, NoAsset> {
    hulls.get(slot as usize).ok_or(NoAsset)
}

impl Geometry {
    /// Where the ray meets the solid shape at `frame`, or `None` if it does not. At an edge
    /// or a corner the normal is that of one of the faces that meet there.
    pub fn ray_hit(
        &self,
        frame: &Frame,
        beam: &Beam,
        hulls: &[HullAsset],
    ) -> Result<Option<Crossing>, NoAsset> {
        let (m, d) = (frame.to_local(beam.origin), frame.turn_back(beam.direction));
        let reach = beam.length;
        let hit = match *self {
            Geometry::Sphere { radius } => ray_ball(m, d, f64::from(radius), reach),
            Geometry::Capsule {
                half_height,
                radius,
            } => ray_capsule(m, d, f64::from(half_height), f64::from(radius), reach),
            Geometry::Box { half_extents } => {
                let half = wide(half_extents);
                let mut clip = Clip::new();
                for (k, axis) in AXES.into_iter().enumerate() {
                    clip.cut(axis, half[k] - m[k], d);
                    clip.cut(axis.map(|x| -x), half[k] + m[k], d);
                }
                clip.result(reach)
            }
            Geometry::Hull { slot } => {
                let hull = asset(slot, hulls)?;
                let mut clip = Clip::new();
                for triangle in hull.triangles() {
                    let corners = corners_of(hull, triangle);
                    let normal = normal_of(corners);
                    clip.cut(normal, dot(normal, sub(corners[0], m)), d);
                }
                clip.result(reach)
            }
        };
        Ok(hit.map(|entry| match entry {
            Entry::Inside => Crossing {
                distance: 0.0,
                normal: beam.direction.map(|x| -x),
            },
            Entry::Surface(distance, normal) => {
                let size = length(normal);
                Crossing {
                    distance,
                    normal: frame.turn(normal.map(|x| x / size)),
                }
            }
        }))
    }

    /// Whether the solid shape at `frame` and the ball around the world point `center`
    /// have a point in common.
    pub fn meets_ball(
        &self,
        frame: &Frame,
        center: [f64; 3],
        radius: f64,
        hulls: &[HullAsset],
    ) -> Result<bool, NoAsset> {
        let p = frame.to_local(center);
        let (distance2, reach) = match *self {
            Geometry::Sphere { radius: own } => (dot(p, p), f64::from(own) + radius),
            Geometry::Capsule {
                half_height,
                radius: own,
            } => {
                let off = off_the_axis(p, f64::from(half_height));
                (dot(off, off), f64::from(own) + radius)
            }
            Geometry::Box { half_extents } => (box_distance2(p, wide(half_extents)), radius),
            Geometry::Hull { slot } => (hull_distance2(p, asset(slot, hulls)?), radius),
        };
        Ok(distance2 <= reach * reach)
    }

    /// Whether the solid shape at `frame` and the solid box with half sides `half` at `at`
    /// have a point in common.
    pub fn meets_box(
        &self,
        frame: &Frame,
        at: &Frame,
        half: [f64; 3],
        hulls: &[HullAsset],
    ) -> Result<bool, NoAsset> {
        // Everything in the frame of the query box.
        let turned = |v: V3| at.turn_back(frame.turn(v));
        let center = at.to_local(frame.origin);
        match *self {
            Geometry::Sphere { radius } => {
                let r = f64::from(radius);
                Ok(box_distance2(center, half) <= r * r)
            }
            Geometry::Capsule {
                half_height,
                radius,
            } => {
                let (axis, r) = (turned(AXES[1]), f64::from(radius));
                let ends = [-1.0, 1.0].map(|s| along(center, axis, s * f64::from(half_height)));
                Ok(segment_box_distance2(ends[0], ends[1], half) <= r * r)
            }
            Geometry::Box { half_extents } => {
                let (own, axes) = (wide(half_extents), AXES.map(turned));
                let mut points = [[0.0; 3]; 8];
                for (index, point) in points.iter_mut().enumerate() {
                    *point = center;
                    for k in 0..3 {
                        let side = if index >> k & 1 == 1 { own[k] } else { -own[k] };
                        *point = along(*point, axes[k], side);
                    }
                }
                let apart = AXES
                    .into_iter()
                    .chain(axes)
                    .chain(axes.into_iter().flat_map(crossed_with_the_axes))
                    .any(|axis| separates(axis, &points, half));
                Ok(!apart)
            }
            Geometry::Hull { slot } => {
                let hull = asset(slot, hulls)?;
                let mut room = [[0.0; 3]; MAX_HULL_CORNERS];
                let count = hull.corners().len();
                for (point, corner) in room.iter_mut().zip(hull.corners()) {
                    *point = along(center, turned(wide(*corner)), 1.0);
                }
                let points = &room[..count];
                if AXES.into_iter().any(|axis| separates(axis, points, half)) {
                    return Ok(false);
                }
                for triangle in hull.triangles() {
                    if separates(turned(normal_of(corners_of(hull, triangle))), points, half) {
                        return Ok(false);
                    }
                }
                for triangle in hull.triangles() {
                    for k in 0..3 {
                        let (a, b) = (triangle[k], triangle[(k + 1) % 3]);
                        // The surface is closed, so every edge is there once each way.
                        if a > b {
                            continue;
                        }
                        let edge = sub(
                            wide(hull.corners()[usize::from(b)]),
                            wide(hull.corners()[usize::from(a)]),
                        );
                        if crossed_with_the_axes(turned(edge))
                            .into_iter()
                            .any(|axis| separates(axis, points, half))
                        {
                            return Ok(false);
                        }
                    }
                }
                Ok(true)
            }
        }
    }
}

#[cfg(test)]
mod tests;
