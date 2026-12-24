//! Shapes, poses and pairs for the Phase 6 oracles (`docs/spec/ACCEPTANCE.md` section 1 and
//! AT-06-01 to AT-06-06). Nothing here comes from the engine.
//!
//! A polytope is its corners and its flat faces, found by brute force: every plane through three
//! corners that has all the others on one side. Corners that lie in one plane make one face
//! with as many corners, so a prism has polygons and not triangles. Every number is the exact
//! `f64` of the `f32` the engine gets.

use crate::p03::num::*;
use crate::p03::rng::{Draw, Rng};
use std::sync::Arc;

/// The range of a shape's longest side, in metres (AT-06-01).
pub const SMALLEST: f64 = 0.02;
pub const LARGEST: f64 = 5.0;
/// Needles and flat plates (AT-06-01).
pub const ASPECT: f64 = 50.0;
/// The largest size ratio of a pair (AT-06-01). With 5 m for the large shape the small one has
/// 5 mm, below `SMALLEST`: the two ranges of AT-06-01 do not fit together otherwise (PLAN.md,
/// "Unclear").
pub const RATIO: f64 = 1.0e3;
/// Corners this close to a plane, as a share of the size, lie in it. They are measured before
/// they are stretched and rounded to `f32`, where nothing but `f64` rounding is in the way.
const FLAT: f64 = 1.0e-9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sphere,
    Box,
    Capsule,
    Hull,
}

pub const KINDS: [Kind; 4] = [Kind::Sphere, Kind::Box, Kind::Capsule, Kind::Hull];

/// The ten pairs of two kinds.
pub fn kind_pairs() -> Vec<(Kind, Kind)> {
    let mut all = Vec::new();
    for (i, a) in KINDS.iter().enumerate() {
        for b in &KINDS[i..] {
            all.push((*a, *b));
        }
    }
    all
}

/// A flat face: its corners counter-clockwise seen from outside, and its outward unit normal.
#[derive(Clone, Debug)]
pub struct Face {
    pub normal: V3,
    pub corners: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Poly {
    pub corners: Vec<V3>,
    pub faces: Vec<Face>,
    pub edges: Vec<[usize; 2]>,
}

impl Poly {
    /// The polytope of `rounded`, whose faces are those of `corners`. The one list is the other
    /// stretched, turned and moved, and then rounded to `f32`: that keeps the faces, but the
    /// rounded corners of a narrow one no longer lie in a plane that three of them would show.
    pub fn new(corners: &[V3], rounded: &[V3]) -> Poly {
        let mut poly = Poly::exact(corners);
        poly.corners = rounded.to_vec();
        for face in &mut poly.faces {
            // Newell's normal: the sum of the triangles of a fan, each as heavy as its area.
            let first = rounded[face.corners[0]];
            let mut sum = [0.0; 3];
            for two in face.corners[1..].windows(2) {
                let (u, v) = (sub(rounded[two[0]], first), sub(rounded[two[1]], first));
                sum = add(sum, cross(u, v));
            }
            face.normal = unit(sum);
        }
        poly
    }

    fn exact(corners: &[V3]) -> Poly {
        let n = corners.len();
        let extent = corners
            .iter()
            .map(|p| norm(sub(*p, corners[0])))
            .fold(0.0, f64::max);
        let eps = FLAT * extent;
        let mut found: Vec<Vec<usize>> = Vec::new();
        let mut faces: Vec<Face> = Vec::new();
        for i in 0..n {
            for j in i + 1..n {
                for k in j + 1..n {
                    let (a, b, c) = (corners[i], corners[j], corners[k]);
                    let across = cross(sub(b, a), sub(c, a));
                    let area = norm(across);
                    // Three corners on a line say nothing about a plane. A sine of a millionth is
                    // enough: `f64` rounding then moves the plane by a tenth of `FLAT`, or less.
                    if area < 1e-6 * norm(sub(b, a)) * norm(sub(c, a))
                        || area < 1e-6 * norm(sub(c, b)) * norm(sub(c, a))
                    {
                        continue;
                    }
                    let mut normal = scale(across, 1.0 / area);
                    let height = |m: usize| dot(normal, sub(corners[m], a));
                    let (mut above, mut below) = (false, false);
                    for m in 0..n {
                        above |= height(m) > eps;
                        below |= height(m) < -eps;
                        if above && below {
                            break;
                        }
                    }
                    if above && below {
                        continue;
                    }
                    let on: Vec<usize> = (0..n).filter(|m| height(*m).abs() <= eps).collect();
                    if above {
                        normal = scale(normal, -1.0);
                    }
                    if found.contains(&on) {
                        continue;
                    }
                    found.push(on.clone());
                    faces.push(Face {
                        normal,
                        corners: around(corners, &on, normal),
                    });
                }
            }
        }
        let mut edges: Vec<[usize; 2]> = Vec::new();
        let mut directed: Vec<[usize; 2]> = Vec::new();
        for face in &faces {
            for (m, u) in face.corners.iter().enumerate() {
                let v = face.corners[(m + 1) % face.corners.len()];
                directed.push([*u, v]);
                if *u < v {
                    edges.push([*u, v]);
                }
            }
        }
        // A closed surface: every directed edge once, and its reverse once.
        for [u, v] in &directed {
            let times = |e: [usize; 2]| directed.iter().filter(|d| **d == e).count();
            assert_eq!(
                (times([*u, *v]), times([*v, *u])),
                (1, 1),
                "oracle: the faces found are not a closed surface: {corners:?}"
            );
        }
        assert_eq!(n + faces.len(), edges.len() + 2, "oracle: Euler's formula");
        Poly {
            corners: corners.to_vec(),
            faces,
            edges,
        }
    }
}

/// The corners `on` of one plane, sorted by their angle around their middle.
fn around(corners: &[V3], on: &[usize], normal: V3) -> Vec<usize> {
    let mut middle = [0.0; 3];
    for i in on {
        middle = add(middle, scale(corners[*i], 1.0 / on.len() as f64));
    }
    let x = unit(sub(corners[on[0]], middle));
    let y = cross(normal, x);
    let mut sorted: Vec<(f64, usize)> = on
        .iter()
        .map(|i| {
            let d = sub(corners[*i], middle);
            (dot(d, y).atan2(dot(d, x)), *i)
        })
        .collect();
    sorted.sort_by(|p, q| p.0.total_cmp(&q.0));
    sorted.into_iter().map(|(_, i)| i).collect()
}

/// A shape in its own frame, as the oracles see it: a point or a segment along Y with a radius,
/// or a polytope.
#[derive(Clone, Debug)]
pub enum Solid {
    Round { half_height: f64, radius: f64 },
    Poly(Arc<Poly>),
}

/// A shape with the `f32` numbers the engine gets.
#[derive(Clone, Debug)]
pub struct Shape {
    pub kind: Kind,
    /// Sphere: radius. Box: half sides. Capsule: half height and radius. Hull: nothing.
    pub size: [f32; 3],
    /// The corners of a hull.
    pub points: Vec<[f32; 3]>,
    pub solid: Solid,
}

impl Shape {
    pub fn sphere(radius: f64) -> Shape {
        let r = radius as f32;
        Shape {
            kind: Kind::Sphere,
            size: [r, 0.0, 0.0],
            points: Vec::new(),
            solid: Solid::Round {
                half_height: 0.0,
                radius: f64::from(r),
            },
        }
    }

    pub fn capsule(half_height: f64, radius: f64) -> Shape {
        let (h, r) = (half_height as f32, radius as f32);
        Shape {
            kind: Kind::Capsule,
            size: [h, r, 0.0],
            points: Vec::new(),
            solid: Solid::Round {
                half_height: f64::from(h),
                radius: f64::from(r),
            },
        }
    }

    pub fn cuboid(half: V3) -> Shape {
        let h = v3_to_f32(half);
        let w = v3_of(h);
        let corner = |k: usize| {
            let side = |axis: usize| {
                if k >> axis & 1 == 0 {
                    -w[axis]
                } else {
                    w[axis]
                }
            };
            [side(0), side(1), side(2)]
        };
        let corners: Vec<V3> = (0..8).map(corner).collect();
        Shape {
            kind: Kind::Box,
            size: h,
            points: Vec::new(),
            solid: Solid::Poly(Arc::new(Poly::new(&unit_cube(), &corners))),
        }
    }

    /// A hull of points that `f32` holds exactly.
    pub fn hull(points: &[V3]) -> Shape {
        Shape::hull_like(points, points)
    }

    /// A hull with the faces of `plain`, of which `points` is a stretched, turned and moved copy.
    pub fn hull_like(plain: &[V3], points: &[V3]) -> Shape {
        let points: Vec<[f32; 3]> = points.iter().map(|p| v3_to_f32(*p)).collect();
        let corners: Vec<V3> = points.iter().map(|p| v3_of(*p)).collect();
        Shape {
            kind: Kind::Hull,
            size: [0.0; 3],
            points,
            solid: Solid::Poly(Arc::new(Poly::new(plain, &corners))),
        }
    }

    pub fn poly(&self) -> Option<&Poly> {
        match &self.solid {
            Solid::Poly(poly) => Some(poly),
            Solid::Round { .. } => None,
        }
    }
}

/// A shape in the world: `x_world = pos + rot * x_shape`.
#[derive(Clone, Debug)]
pub struct Placed {
    pub shape: Shape,
    pub pos: V3,
    pub rot: M3,
    /// What the engine gets. `pos` and `rot` are its exact `f64`.
    pub pos32: [f32; 3],
    pub rot32: [f32; 4],
}

impl Placed {
    pub fn new(shape: Shape, pos: V3, rot: Q4) -> Placed {
        let (pos32, rot32) = (v3_to_f32(pos), q4_to_f32(rot));
        Placed {
            shape,
            pos: v3_of(pos32),
            rot: qmat(qnormalize(q4_of(rot32))),
            pos32,
            rot32,
        }
    }

    /// The same shape turned about the world's origin by `turn` and then moved by `shift`.
    pub fn moved(&self, turn: Q4, shift: V3) -> Placed {
        Placed::new(
            self.shape.clone(),
            add(qrot(turn, self.pos), shift),
            qmul(turn, q4_of(self.rot32)),
        )
    }

    pub fn to_world(&self, p: V3) -> V3 {
        add(self.pos, mat_vec(self.rot, p))
    }

    pub fn to_local(&self, p: V3) -> V3 {
        mat_vec(mat_t(self.rot), sub(p, self.pos))
    }

    /// The points whose hull, grown by [`Placed::radius`], is the shape: a sphere's centre, the
    /// two ends of a capsule's axis, or the corners.
    pub fn core(&self) -> Vec<V3> {
        match &self.shape.solid {
            Solid::Round { half_height, .. } if *half_height == 0.0 => vec![self.pos],
            Solid::Round { half_height, .. } => vec![
                self.to_world([0.0, -half_height, 0.0]),
                self.to_world([0.0, *half_height, 0.0]),
            ],
            Solid::Poly(poly) => poly.corners.iter().map(|c| self.to_world(*c)).collect(),
        }
    }

    pub fn radius(&self) -> f64 {
        match &self.shape.solid {
            Solid::Round { radius, .. } => *radius,
            Solid::Poly(_) => 0.0,
        }
    }

    /// How far the shape reaches along the unit direction `d`: the largest `d . x`.
    pub fn reach(&self, d: V3) -> f64 {
        let core = self.core();
        core.iter()
            .map(|p| dot(*p, d))
            .fold(f64::NEG_INFINITY, f64::max)
            + self.radius()
    }

    /// A ball around the shape.
    pub fn ball(&self) -> (V3, f64) {
        let core = self.core();
        let mut middle = [0.0; 3];
        for p in &core {
            middle = add(middle, scale(*p, 1.0 / core.len() as f64));
        }
        let far = core
            .iter()
            .map(|p| norm(sub(*p, middle)))
            .fold(0.0, f64::max);
        (middle, far + self.radius())
    }
}

/// How far `b` must move along the unit direction `n` until the two only touch. Negative: the
/// width of the gap between them along `n`.
pub fn overlap_along(a: &Placed, b: &Placed, n: V3) -> f64 {
    a.reach(n) + b.reach(scale(n, -1.0))
}

// ---------------------------------------------------------------- shapes from numbers

/// How a shape is stretched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Plain,
    Needle,
    Plate,
}

/// The two shorter sides as shares of the longest.
fn shares(rng: &mut Rng, form: Form) -> [f64; 2] {
    match form {
        Form::Plain => [rng.log_range(0.2, 1.0), rng.log_range(0.2, 1.0)],
        Form::Needle => [1.0 / ASPECT, 1.0 / ASPECT],
        Form::Plate => [1.0 / ASPECT, rng.log_range(0.5, 1.0)],
    }
}

/// A shape whose longest side is `size`.
pub fn shape_of(rng: &mut Rng, kind: Kind, size: f64, form: Form) -> Shape {
    let half = size / 2.0;
    match kind {
        Kind::Sphere => Shape::sphere(half),
        Kind::Capsule => {
            let share = match form {
                Form::Plain => rng.log_range(0.1, 1.0),
                Form::Needle | Form::Plate => 1.0 / ASPECT,
            };
            Shape::capsule(half * (1.0 - share), half * share)
        }
        Kind::Box => {
            let [s, t] = shares(rng, form);
            let mut h = [half, half * s, half * t];
            h.rotate_left(rng.int(0, 2) as usize);
            Shape::cuboid(h)
        }
        Kind::Hull => {
            let (plain, points) = hull_points(rng, size, form);
            Shape::hull_like(&plain, &points)
        }
    }
}

/// The corners of a hull whose longest side is about `size`: points of an ellipsoid (4 to 64),
/// a prism or a cut pyramid with 3 to 8 sides, or a box. Every third one is not around its own
/// origin, and the prisms are turned before they are rounded to `f32`, so their faces are flat
/// only to rounding, as those of a game's mesh. First the points before they are stretched, turned
/// and moved, then after.
fn hull_points(rng: &mut Rng, size: f64, form: Form) -> (Vec<V3>, Vec<V3>) {
    let [s, t] = shares(rng, form);
    let axes = [size / 2.0, size / 2.0 * s, size / 2.0 * t];
    let plain: Vec<V3> = match rng.int(0, 4) {
        0 | 1 => {
            let count = match rng.int(0, 19) {
                0 => 64,
                1 => rng.int(20, 40),
                _ => rng.int(4, 12),
            };
            ellipsoid(rng, count as usize)
        }
        2 | 3 => {
            let sides = rng.int(3, 8);
            let top = if rng.int(0, 1) == 0 {
                1.0
            } else {
                rng.range(0.3, 0.9)
            };
            let start = rng.range(0.0, std::f64::consts::TAU);
            let mut p = Vec::new();
            for (y, r) in [(-1.0, 1.0), (1.0, top)] {
                for k in 0..sides {
                    let angle = start + std::f64::consts::TAU * k as f64 / sides as f64;
                    p.push([r * angle.cos(), y, r * angle.sin()]);
                }
            }
            p
        }
        _ => unit_cube(),
    };
    let turn = rng.quat();
    let away = if rng.int(0, 2) == 0 {
        scale(rng.unit_vec(), rng.range(0.0, size))
    } else {
        [0.0; 3]
    };
    let turned = rng.int(0, 1) == 0;
    let points = plain
        .iter()
        .map(|p| {
            let long = [p[0] * axes[0], p[1] * axes[1], p[2] * axes[2]];
            add(if turned { qrot(turn, long) } else { long }, away)
        })
        .collect();
    (plain, points)
}

/// The corners of the cube from -1 to 1; corner `k` is above zero on the axes whose bit is set.
fn unit_cube() -> Vec<V3> {
    (0..8)
        .map(|k| [0, 1, 2].map(|axis| if k >> axis & 1 == 0 { -1.0 } else { 1.0 }))
        .collect()
}

/// Points of the unit sphere that are not too close to each other and not all on one side, so
/// that the hull has a body and every point is a corner of it.
fn ellipsoid(rng: &mut Rng, count: usize) -> Vec<V3> {
    let apart = 1.0 / (count as f64).sqrt();
    loop {
        let mut points: Vec<V3> = Vec::new();
        for _ in 0..200 * count {
            let p = rng.unit_vec();
            if points.iter().all(|q| norm(sub(p, *q)) > apart) {
                points.push(p);
                if points.len() == count {
                    break;
                }
            }
        }
        if points.len() == count && has_a_body(&points) {
            return points;
        }
    }
}

/// Every face stands clear of the corners that are not on it, so that nobody can take two faces for
/// one; and four points are not nearly flat. Among many points some are always near a face, so
/// what "clear" is goes down with their number.
fn has_a_body(points: &[V3]) -> bool {
    let n = points.len();
    let small = if n == 4 { 0.2 } else { 0.1 / (n * n) as f64 };
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let normal = unit(cross(sub(points[j], points[i]), sub(points[k], points[i])));
                let (mut above, mut below, mut least) = (false, false, f64::INFINITY);
                for m in 0..n {
                    if m != i && m != j && m != k {
                        let h = dot(normal, sub(points[m], points[i]));
                        above |= h > 0.0;
                        below |= h <= 0.0;
                        least = least.min(h.abs());
                        if above && below {
                            break;
                        }
                    }
                }
                if !(above && below) && least < small {
                    return false;
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------- pairs

/// What a pair of AT-06-01 is generated for. The first four fill the range from clearly apart to
/// deeply overlapping; the others are the special cases of BRIEF section 9.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Apart,
    NearTheMargin,
    Shallow,
    Deep,
    JustTouching,
    TouchingExactly,
    Inside,
    ParallelEdges,
    FaceToFace,
    Needles,
    Plates,
    Ratio,
}

pub const CASES: [Case; 12] = [
    Case::Apart,
    Case::NearTheMargin,
    Case::Shallow,
    Case::Deep,
    Case::JustTouching,
    Case::TouchingExactly,
    Case::Inside,
    Case::ParallelEdges,
    Case::FaceToFace,
    Case::Needles,
    Case::Plates,
    Case::Ratio,
];

/// A pair of the two kinds for the case, with every pose random but for what the case fixes.
/// `index` counts the pairs of this case: the first ones take the ends of the size range.
pub fn pair(rng: &mut Rng, kinds: (Kind, Kind), case: Case, index: usize) -> (Placed, Placed) {
    let mut draw = Draw::new(rng, index);
    let mut sizes = [
        draw.log_range(SMALLEST, LARGEST),
        draw.log_range(SMALLEST, LARGEST),
    ];
    let form = match case {
        Case::Needles => Form::Needle,
        Case::Plates => Form::Plate,
        _ => Form::Plain,
    };
    if case == Case::Ratio {
        sizes = [LARGEST, LARGEST / rng.log_range(100.0, RATIO)];
        if index < 2 {
            sizes[1] = LARGEST / RATIO;
        }
        if index % 2 == 1 {
            sizes.reverse();
        }
    }
    if case == Case::Inside {
        sizes[1] = sizes[0] * rng.log_range(0.02, 0.3);
    }
    if case == Case::TouchingExactly {
        return touching_exactly(rng, kinds, sizes);
    }
    let a = shape_of(rng, kinds.0, sizes[0], form);
    let b = shape_of(rng, kinds.1, sizes[1], form);
    let least = sizes[0].min(sizes[1]);
    let place = v3_scaled(rng, 1.0);
    let turn = rng.quat();
    let a = Placed::new(a, place, turn);
    if case == Case::ParallelEdges
        && index % 4 < 2
        && let (Some(pa), Some(pb)) = (a.shape.poly(), b.poly())
    {
        let b = edge_along_edge(rng, (&a, pa), (&b, pb), least);
        return (a, b);
    }
    let (rot, away) = match case {
        Case::ParallelEdges | Case::FaceToFace => {
            let (own, other) = (feature(rng, &a.shape, case), feature(rng, &b, case));
            // The other shape's axis onto this one's (edges: the same way; faces: against it),
            // then a turn about it.
            let target = mat_vec(a.rot, own);
            let target = if case == Case::FaceToFace {
                scale(target, -1.0)
            } else {
                target
            };
            let spin = qexp(scale(target, rng.range(0.0, std::f64::consts::TAU)));
            // Every second one only nearly parallel: from an angle that `f32` can just show to one
            // that anybody can see.
            let tilt = if index % 2 == 1 {
                rng.log_range(1e-6, 0.1)
            } else {
                0.0
            };
            let tilt = qexp(scale(rng.unit_vec(), tilt));
            let rot = qmul(tilt, qmul(spin, onto(other, target)));
            let away = if case == Case::FaceToFace {
                scale(target, -1.0)
            } else {
                // Somewhere square to the common edge.
                unit(cross(target, rng.unit_vec()))
            };
            (rot, away)
        }
        _ => (rng.quat(), rng.unit_vec()),
    };
    // The distance the pair gets; below zero, how far it is pushed on after the touch.
    let gap = match case {
        // Along `away`, so the true distance is at least that.
        Case::Apart => rng.log_range(1e-3, 1.0) * sizes[0].max(sizes[1]),
        Case::NearTheMargin => rng.range(0.0, 0.04),
        Case::Shallow => -rng.log_range(1e-3, 0.1) * least,
        Case::Deep | Case::Inside => -rng.range(0.3, 1.0) * least,
        Case::JustTouching => rng.range(-1e-6, 1e-6),
        _ => match rng.int(0, 2) {
            0 => rng.log_range(1e-4, 0.3) * least,
            1 => -rng.log_range(1e-4, 0.3) * least,
            _ => rng.range(0.0, 0.03),
        },
    };
    let mut b = Placed::new(b, a.pos, rot);
    if case == Case::Inside {
        // The middle of the small one near the middle of the large one, sometimes on it.
        let (own, _) = a.ball();
        let (other, _) = b.ball();
        let off = if index.is_multiple_of(4) {
            [0.0; 3]
        } else {
            v3_scaled(rng, 0.1 * sizes[0])
        };
        b = Placed::new(b.shape, add(b.pos, add(sub(own, other), off)), rot);
        return (a, b);
    }
    let touch = overlap_along(&a, &b, away);
    if case == Case::Apart {
        b = Placed::new(b.shape, add(b.pos, scale(away, touch + gap)), rot);
        return (a, b);
    }
    // First clearly apart, a little to the side so that corners do not always meet the middle.
    // Then along the line between the closest points: up to the touch, that shortens the distance
    // by exactly the way moved, and beyond it no more than that is the depth. A push along any
    // other line would nearly always slide past.
    let side = scale(cross(away, rng.unit_vec()), rng.range(0.0, 0.3) * least);
    let clear = scale(away, touch + 0.1 * least);
    b = Placed::new(b.shape, add(b.pos, add(clear, side)), rot);
    let first = super::distance::gap(&a, &b);
    let way = scale(sub(first.on_a, first.on_b), 1.0 / first.distance);
    let to = add(b.pos, scale(way, first.distance - gap));
    b = Placed::new(b.shape, to, rot);
    (a, b)
}

/// Lays an edge of `b` along an edge of `a`, both outermost, turned by a small angle, so that they
/// cross somewhere on both. As long as the depth is below about twice what the angle makes of the
/// length of the edges, the least depth is along the normal of the two edges. Whoever takes them
/// for parallel, and leaves that direction out, finds a depth that is wrong by up to that length:
/// 3 mm for edges of 5 m and an angle of a thousandth.
fn edge_along_edge(
    rng: &mut Rng,
    (a, pa): (&Placed, &Poly),
    (b, pb): (&Shape, &Poly),
    least: f64,
) -> Placed {
    // A random edge: its middle direction between the two faces, and its ends.
    let edge = |rng: &mut Rng, poly: &Poly| {
        let [u, v] = poly.edges[rng.int(0, poly.edges.len() as i64 - 1) as usize];
        let both = poly
            .faces
            .iter()
            .filter(|f| f.corners.contains(&u) && f.corners.contains(&v));
        let out = unit(both.fold([0.0; 3], |sum, f| add(sum, f.normal)));
        (out, poly.corners[u], poly.corners[v])
    };
    let ((out_a, u, v), (out_b, p, q)) = (edge(rng, pa), edge(rng, pb));
    let normal = mat_vec(a.rot, out_a);
    let along = mat_vec(a.rot, unit(sub(v, u)));
    // The out-directions against each other, then the edges along each other.
    let first = onto(out_b, scale(normal, -1.0));
    let theirs = qrot(first, unit(sub(q, p)));
    let rest = dot(cross(theirs, along), normal).atan2(dot(theirs, along));
    let angle = rng.log_range(1e-6, 0.1) * if rng.int(0, 1) == 0 { 1.0 } else { -1.0 };
    let rot = qmul(qexp(scale(normal, rest + angle)), first);
    // How much one edge gets beside the other at its end.
    let beside = angle.abs() * norm(sub(v, u)).min(norm(sub(q, p)));
    let depth = (rng.log_range(1e-3, 3.0) * beside).min(0.1 * least);
    let gap = if rng.int(0, 3) == 0 { depth } else { -depth };
    let on = |rng: &mut Rng, u: V3, v: V3| add(u, scale(sub(v, u), rng.range(0.2, 0.8)));
    let to = add(a.to_world(on(rng, u, v)), scale(normal, gap));
    let at_home = Placed::new(b.clone(), [0.0; 3], rot);
    Placed::new(b.clone(), sub(to, at_home.to_world(on(rng, p, q))), rot)
}

fn v3_scaled(rng: &mut Rng, s: f64) -> V3 {
    [rng.range(-s, s), rng.range(-s, s), rng.range(-s, s)]
}

/// A direction of the shape in its own frame: along an edge, or out of a face. A round shape has
/// its axis for an edge, and any direction square to it for a face.
fn feature(rng: &mut Rng, shape: &Shape, case: Case) -> V3 {
    match (&shape.solid, case) {
        (Solid::Poly(poly), Case::FaceToFace) => {
            poly.faces[rng.int(0, poly.faces.len() as i64 - 1) as usize].normal
        }
        (Solid::Poly(poly), _) => {
            let [u, v] = poly.edges[rng.int(0, poly.edges.len() as i64 - 1) as usize];
            unit(sub(poly.corners[v], poly.corners[u]))
        }
        (Solid::Round { .. }, Case::FaceToFace) => {
            let angle = rng.range(0.0, std::f64::consts::TAU);
            [angle.cos(), 0.0, angle.sin()]
        }
        (Solid::Round { .. }, _) => [0.0, 1.0, 0.0],
    }
}

/// A rotation that turns the unit vector `from` onto `to`.
pub fn onto(from: V3, to: V3) -> Q4 {
    let c = dot(from, to);
    if c < -0.999_999 {
        // Half a turn about anything square to it.
        let other = if from[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let axis = unit(cross(from, other));
        return [axis[0], axis[1], axis[2], 0.0];
    }
    let v = cross(from, to);
    qnormalize([v[0], v[1], v[2], 1.0 + c])
}

/// Two shapes that touch and do not overlap, with no rounding in it: sizes in steps of 2^-10 m,
/// no rotation, side by side along X.
fn touching_exactly(rng: &mut Rng, kinds: (Kind, Kind), sizes: [f64; 2]) -> (Placed, Placed) {
    let step = 1.0 / 1024.0;
    let whole = |x: f64| (x / step).round().max(1.0) * step;
    let mut one = |kind: Kind, size: f64| {
        let half = whole(size / 2.0);
        let h = [
            half,
            whole(half * rng.range(0.2, 1.0)),
            whole(half * rng.range(0.2, 1.0)),
        ];
        let shape = match kind {
            Kind::Sphere => Shape::sphere(half),
            Kind::Box => Shape::cuboid(h),
            Kind::Capsule => Shape::capsule(h[1], half),
            Kind::Hull => {
                let corner = |k: usize| {
                    [0, 1, 2].map(|axis: usize| {
                        if k >> axis & 1 == 0 {
                            -h[axis]
                        } else {
                            h[axis]
                        }
                    })
                };
                Shape::hull(&(0..8).map(corner).collect::<Vec<V3>>())
            }
        };
        (shape, half)
    };
    let (a, half_a) = one(kinds.0, sizes[0]);
    let (b, half_b) = one(kinds.1, sizes[1]);
    (
        Placed::new(a, [0.0; 3], IDENTITY_Q),
        Placed::new(b, [half_a + half_b, 0.0, 0.0], IDENTITY_Q),
    )
}
