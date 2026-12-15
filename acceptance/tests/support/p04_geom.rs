//! Exact geometry in `f64` for the Phase 4 oracles (`docs/spec/ACCEPTANCE.md` section 1,
//! "Oracles"): the box of a shape, of a reach and of a motion (`docs/spec/MATH.md` 5.2),
//! where a ray enters a shape, how far a point is from a shape, and whether a box
//! overlaps a shape.
//!
//! Nothing here comes from the engine, and nothing here knows a tree, a grid or any other
//! search structure: every function looks at one shape, and the callers look at every
//! shape (the brute-force rule of `ACCEPTANCE.md` section 1).
//!
//! Sources: the slab test for a ray and a box, and the closest point on a triangle, are
//! from C. Ericson, "Real-Time Collision Detection" (2005), sections 5.3.3 and 5.1.5
//! (written here from the mathematics, no code copied). The separating-axis test for two
//! convex polyhedra uses the axis set of the same book, section 5.2.1: the face normals
//! of both and the cross products of their edge directions.

use crate::p03::mass::hull_triangles;
use crate::p03::num::*;
use std::sync::Arc;

/// An axis-aligned box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Box3 {
    pub min: V3,
    pub max: V3,
}

impl Box3 {
    pub fn grown(&self, by: f64) -> Box3 {
        Box3 {
            min: [self.min[0] - by, self.min[1] - by, self.min[2] - by],
            max: [self.max[0] + by, self.max[1] + by, self.max[2] + by],
        }
    }

    pub fn moved(&self, d: V3) -> Box3 {
        Box3 {
            min: add(self.min, d),
            max: add(self.max, d),
        }
    }

    pub fn join(&self, o: &Box3) -> Box3 {
        let mut b = *self;
        for i in 0..3 {
            b.min[i] = b.min[i].min(o.min[i]);
            b.max[i] = b.max[i].max(o.max[i]);
        }
        b
    }

    /// Touching counts as overlapping.
    #[inline(always)]
    pub fn overlaps(&self, o: &Box3) -> bool {
        self.min[0] <= o.max[0]
            && o.min[0] <= self.max[0]
            && self.min[1] <= o.max[1]
            && o.min[1] <= self.max[1]
            && self.min[2] <= o.max[2]
            && o.min[2] <= self.max[2]
    }

    /// Whether `o` lies inside this box, faces included.
    pub fn contains(&self, o: &Box3) -> bool {
        (0..3).all(|i| self.min[i] <= o.min[i] && o.max[i] <= self.max[i])
    }

    /// The longest side.
    pub fn extent(&self) -> f64 {
        (0..3)
            .map(|i| self.max[i] - self.min[i])
            .fold(0.0, f64::max)
    }

    /// The largest coordinate, as a size.
    pub fn reach(&self) -> f64 {
        max_abs(self.min).max(max_abs(self.max))
    }

    pub fn is_finite(&self) -> bool {
        self.min.iter().chain(&self.max).all(|x| x.is_finite())
    }
}

/// A convex hull as the oracle sees it: the points the test gave, the faces found by
/// brute force (`p03_mass::hull_triangles`), their planes and their edges.
#[derive(Debug)]
pub struct Hull {
    pub points: Vec<V3>,
    pub triangles: Vec<[usize; 3]>,
    /// Unit normal pointing outwards and offset: inside is `n . x <= d`.
    pub planes: Vec<(V3, f64)>,
    pub edges: Vec<[usize; 2]>,
}

impl Hull {
    pub fn new(points: &[V3]) -> Hull {
        let triangles = hull_triangles(points);
        let mut planes = Vec::new();
        let mut edges: Vec<[usize; 2]> = Vec::new();
        for t in &triangles {
            let (a, b, c) = (points[t[0]], points[t[1]], points[t[2]]);
            let n = unit(cross(sub(b, a), sub(c, a)));
            planes.push((n, dot(n, a)));
            for (u, v) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let e = [u.min(v), u.max(v)];
                if !edges.contains(&e) {
                    edges.push(e);
                }
            }
        }
        Hull {
            points: points.to_vec(),
            triangles,
            planes,
            edges,
        }
    }
}

/// A shape in its own frame. The numbers are the exact `f64` of the `f32` the engine holds.
#[derive(Clone, Debug)]
pub enum Solid {
    Sphere {
        radius: f64,
    },
    Box {
        half: V3,
    },
    /// Along Y, as `ShapeKind::Capsule`.
    Capsule {
        half_height: f64,
        radius: f64,
    },
    Hull(Arc<Hull>),
}

/// A shape in the world: `x_world = pos + rot * x_shape`.
#[derive(Clone, Debug)]
pub struct Placed {
    pub solid: Solid,
    pub pos: V3,
    pub rot: M3,
}

fn to_local(p: &Placed, x: V3) -> V3 {
    mat_vec(mat_t(p.rot), sub(x, p.pos))
}

fn dir_to_local(p: &Placed, d: V3) -> V3 {
    mat_vec(mat_t(p.rot), d)
}

fn column(m: M3, j: usize) -> V3 {
    [m[0][j], m[1][j], m[2][j]]
}

impl Placed {
    /// The smallest axis-aligned box around the shape.
    pub fn tight_box(&self) -> Box3 {
        let c = self.pos;
        match &self.solid {
            Solid::Sphere { radius } => Box3 { min: c, max: c }.grown(*radius),
            Solid::Box { half } => {
                let mut e = [0.0; 3];
                for (i, row) in self.rot.iter().enumerate() {
                    e[i] = row[0].abs() * half[0] + row[1].abs() * half[1] + row[2].abs() * half[2];
                }
                Box3 {
                    min: sub(c, e),
                    max: add(c, e),
                }
            }
            Solid::Capsule {
                half_height,
                radius,
            } => {
                let a = scale(column(self.rot, 1), *half_height);
                let e = [a[0].abs(), a[1].abs(), a[2].abs()];
                Box3 {
                    min: sub(c, e),
                    max: add(c, e),
                }
                .grown(*radius)
            }
            Solid::Hull(hull) => {
                let first = add(c, mat_vec(self.rot, hull.points[0]));
                let mut b = Box3 {
                    min: first,
                    max: first,
                };
                for p in &hull.points {
                    let w = add(c, mat_vec(self.rot, *p));
                    b = b.join(&Box3 { min: w, max: w });
                }
                b
            }
        }
    }

    /// The largest distance from `from` to a point of the shape.
    pub fn farthest(&self, from: V3) -> f64 {
        let c = self.pos;
        match &self.solid {
            Solid::Sphere { radius } => norm(sub(c, from)) + radius,
            Solid::Box { half } => {
                let mut far: f64 = 0.0;
                for corner in 0..8 {
                    let l = [
                        if corner & 1 == 0 { -half[0] } else { half[0] },
                        if corner & 2 == 0 { -half[1] } else { half[1] },
                        if corner & 4 == 0 { -half[2] } else { half[2] },
                    ];
                    far = far.max(norm(sub(add(c, mat_vec(self.rot, l)), from)));
                }
                far
            }
            Solid::Capsule {
                half_height,
                radius,
            } => {
                let a = scale(column(self.rot, 1), *half_height);
                norm(sub(add(c, a), from)).max(norm(sub(sub(c, a), from))) + radius
            }
            Solid::Hull(hull) => hull
                .points
                .iter()
                .map(|p| norm(sub(add(c, mat_vec(self.rot, *p)), from)))
                .fold(0.0, f64::max),
        }
    }

    /// A size for tolerances: the diameter of a ball around the shape's own origin.
    pub fn size(&self) -> f64 {
        2.0 * self.farthest(self.pos)
    }

    /// The corners of a box or a hull in the world; empty for the round shapes.
    fn corners(&self) -> Vec<V3> {
        match &self.solid {
            Solid::Box { half } => (0..8)
                .map(|corner| {
                    let l = [
                        if corner & 1 == 0 { -half[0] } else { half[0] },
                        if corner & 2 == 0 { -half[1] } else { half[1] },
                        if corner & 4 == 0 { -half[2] } else { half[2] },
                    ];
                    add(self.pos, mat_vec(self.rot, l))
                })
                .collect(),
            Solid::Hull(hull) => hull
                .points
                .iter()
                .map(|p| add(self.pos, mat_vec(self.rot, *p)))
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// The box of a motion (`MATH.md` 5.2): `reach` joined with the same box moved by
/// `displacement`, and grown by `r_max * angle`.
pub fn motion_box(reach: &Box3, displacement: V3, r_max: f64, angle: f64) -> Box3 {
    reach.join(&reach.moved(displacement)).grown(r_max * angle)
}

// ---------------------------------------------------------------- rays

fn ray_sphere(o: V3, d: V3, radius: f64) -> Option<f64> {
    let c = dot(o, o) - radius * radius;
    if c <= 0.0 {
        return Some(0.0);
    }
    let b = dot(o, d);
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let t = -b - disc.sqrt();
    (t >= 0.0).then_some(t)
}

/// Clips the ray against half-spaces `n . x <= d`. The entry distance, 0 if the origin is
/// inside.
fn ray_planes(o: V3, d: V3, planes: impl Iterator<Item = (V3, f64)>) -> Option<f64> {
    let (mut enter, mut exit) = (0.0f64, f64::INFINITY);
    for (n, offset) in planes {
        let speed = dot(n, d);
        let height = dot(n, o) - offset;
        if speed == 0.0 {
            if height > 0.0 {
                return None;
            }
        } else if speed < 0.0 {
            enter = enter.max(-height / speed);
        } else {
            exit = exit.min(-height / speed);
        }
        if enter > exit {
            return None;
        }
    }
    Some(enter)
}

/// Where the ray `origin + t * direction` (unit direction, `t >= 0`) enters the shape
/// grown by `offset` (shrunk if negative): 0 if the origin is inside, `None` if the ray
/// misses. Growing is by the radius for the round shapes and by the face offsets for a
/// box and a hull, so a grown shape always contains the shape and a shrunk one is always
/// inside it.
pub fn ray_entry(p: &Placed, origin: V3, direction: V3, offset: f64) -> Option<f64> {
    let o = to_local(p, origin);
    let d = dir_to_local(p, direction);
    match &p.solid {
        Solid::Sphere { radius } => {
            let r = radius + offset;
            if r <= 0.0 {
                return None;
            }
            ray_sphere(o, d, r)
        }
        Solid::Box { half } => {
            let h = [half[0] + offset, half[1] + offset, half[2] + offset];
            if h.iter().any(|x| *x <= 0.0) {
                return None;
            }
            let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
            let planes = (0..6).map(|k| {
                let n = if k < 3 {
                    axes[k]
                } else {
                    scale(axes[k - 3], -1.0)
                };
                (n, h[k % 3])
            });
            ray_planes(o, d, planes)
        }
        Solid::Capsule {
            half_height,
            radius,
        } => {
            let r = radius + offset;
            if r <= 0.0 {
                return None;
            }
            let hh = *half_height;
            // A capsule is a cylinder and two balls. A ray that enters through a flat end
            // of the cylinder is inside one of the balls there, so the side of the
            // cylinder and the two balls are all the ways in.
            let mut best: Option<f64> = None;
            let mut take = |t: Option<f64>| {
                if let Some(t) = t {
                    best = Some(best.map_or(t, |b: f64| b.min(t)));
                }
            };
            take(ray_sphere(sub(o, [0.0, hh, 0.0]), d, r));
            take(ray_sphere(sub(o, [0.0, -hh, 0.0]), d, r));
            let a = d[0] * d[0] + d[2] * d[2];
            let c = o[0] * o[0] + o[2] * o[2] - r * r;
            if c <= 0.0 {
                // Inside the endless cylinder: inside the capsule if between the ends.
                if o[1].abs() <= hh {
                    take(Some(0.0));
                }
            } else if a > 0.0 {
                let b = o[0] * d[0] + o[2] * d[2];
                let disc = b * b - a * c;
                if disc >= 0.0 {
                    let t = (-b - disc.sqrt()) / a;
                    if t >= 0.0 && (o[1] + t * d[1]).abs() <= hh {
                        take(Some(t));
                    }
                }
            }
            best
        }
        Solid::Hull(hull) => ray_planes(o, d, hull.planes.iter().map(|(n, at)| (*n, at + offset))),
    }
}

/// Where the same ray leaves the grown shape for good: `None` if it misses. The shape is
/// convex, so the way out is the way in of the ray that comes back from beyond it.
pub fn ray_exit(p: &Placed, origin: V3, direction: V3, offset: f64) -> Option<f64> {
    let enter = ray_entry(p, origin, direction, offset)?;
    let back = scale(direction, -1.0);
    // A grown box or hull has corners that reach farther than the shape and the offset
    // together, so the start of the way back moves out until it is outside.
    let mut far = norm(sub(p.pos, origin)) + p.farthest(p.pos) + offset.max(0.0) + 1.0;
    while ray_entry(p, add(origin, scale(direction, far)), back, offset) == Some(0.0) {
        far *= 2.0;
    }
    // A ray that only just touches may miss on the way back, by rounding: then it leaves
    // where it enters.
    let length = ray_entry(p, add(origin, scale(direction, far)), back, offset);
    Some(length.map_or(enter, |l| (far - l).max(enter)))
}

/// The outward unit normals the surface of the shape has within `slack` metres of the
/// world point `x`, a point of the surface. Each comes with how far it may turn there, as
/// the length of the difference of two unit vectors:
/// - on a ball and a capsule there is one normal, from the nearest point of the centre or
///   of the axis segment, and over `slack` metres it turns by `slack / radius` at the most
///   (`x` minus its nearest point of a convex set changes by no more than `x` does);
/// - on a box and a hull it is the normal of every face whose plane is within `slack` of
///   `x`, and it does not turn. Inside a face that is one; at an edge or a corner it is
///   each face that meets there.
pub fn surface_normals(p: &Placed, x: V3, slack: f64) -> Vec<(V3, f64)> {
    let l = to_local(p, x);
    let mut out: Vec<(V3, f64)> = Vec::new();
    match &p.solid {
        Solid::Sphere { radius } => out.push((unit(l), slack / radius)),
        Solid::Box { half } => {
            for axis in 0..3 {
                for sign in [-1.0, 1.0] {
                    if (sign * l[axis] - half[axis]).abs() <= slack {
                        let mut n = [0.0; 3];
                        n[axis] = sign;
                        out.push((n, 0.0));
                    }
                }
            }
        }
        Solid::Capsule {
            half_height,
            radius,
        } => {
            let nearest = [0.0, l[1].clamp(-half_height, *half_height), 0.0];
            out.push((unit(sub(l, nearest)), slack / radius));
        }
        Solid::Hull(hull) => {
            for (n, at) in &hull.planes {
                if (dot(*n, l) - at).abs() <= slack {
                    out.push((*n, 0.0));
                }
            }
        }
    }
    for (n, _) in &mut out {
        *n = mat_vec(p.rot, *n);
    }
    out
}

// ---------------------------------------------------------------- distances

fn closest_on_triangle(p: V3, a: V3, b: V3, c: V3) -> V3 {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, scale(ab, d1 / (d1 - d3)));
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(a, scale(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return add(b, scale(sub(c, b), w));
    }
    let denom = 1.0 / (va + vb + vc);
    add(a, add(scale(ab, vb * denom), scale(ac, vc * denom)))
}

/// The distance from a world point to the shape; 0 inside it.
pub fn point_distance(p: &Placed, x: V3) -> f64 {
    let l = to_local(p, x);
    match &p.solid {
        Solid::Sphere { radius } => (norm(l) - radius).max(0.0),
        Solid::Box { half } => {
            let d = [
                (l[0].abs() - half[0]).max(0.0),
                (l[1].abs() - half[1]).max(0.0),
                (l[2].abs() - half[2]).max(0.0),
            ];
            norm(d)
        }
        Solid::Capsule {
            half_height,
            radius,
        } => {
            let y = l[1].clamp(-half_height, *half_height);
            (norm(sub(l, [0.0, y, 0.0])) - radius).max(0.0)
        }
        Solid::Hull(hull) => {
            if hull.planes.iter().all(|(n, at)| dot(*n, l) <= *at) {
                return 0.0;
            }
            hull.triangles
                .iter()
                .map(|t| {
                    let q = closest_on_triangle(
                        l,
                        hull.points[t[0]],
                        hull.points[t[1]],
                        hull.points[t[2]],
                    );
                    norm(sub(l, q))
                })
                .fold(f64::INFINITY, f64::min)
        }
    }
}

/// Whether a ball of this centre and radius touches or overlaps the shape.
pub fn sphere_overlaps(p: &Placed, center: V3, radius: f64) -> bool {
    radius > 0.0 && point_distance(p, center) <= radius
}

/// The separating-axis test for two convex polyhedra given by their corners, their face
/// normals and their edge directions. True if no axis separates them.
fn polyhedra_overlap(
    a: &[V3],
    a_normals: &[V3],
    a_edges: &[V3],
    b: &[V3],
    b_normals: &[V3],
    b_edges: &[V3],
) -> bool {
    let separated = |axis: V3| {
        let n2 = dot(axis, axis);
        if n2 < 1e-24 {
            // Parallel edges: no axis.
            return false;
        }
        let span = |points: &[V3]| {
            points
                .iter()
                .map(|p| dot(*p, axis))
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                    (lo.min(x), hi.max(x))
                })
        };
        let (a_lo, a_hi) = span(a);
        let (b_lo, b_hi) = span(b);
        a_hi < b_lo || b_hi < a_lo
    };
    if a_normals.iter().chain(b_normals).any(|n| separated(*n)) {
        return false;
    }
    for ea in a_edges {
        for eb in b_edges {
            if separated(unit_or_zero(cross(*ea, *eb))) {
                return false;
            }
        }
    }
    true
}

fn unit_or_zero(v: V3) -> V3 {
    let n = norm(v);
    if n < 1e-12 {
        [0.0; 3]
    } else {
        scale(v, 1.0 / n)
    }
}

fn hull_edge_dirs(p: &Placed, hull: &Hull) -> Vec<V3> {
    hull.edges
        .iter()
        .map(|e| unit_or_zero(mat_vec(p.rot, sub(hull.points[e[1]], hull.points[e[0]]))))
        .collect()
}

/// Whether the box `q` (a `Placed` whose solid is a box) touches or overlaps the shape.
pub fn box_overlaps(p: &Placed, q: &Placed) -> bool {
    let Solid::Box { half } = &q.solid else {
        panic!("oracle: the query shape of box_overlaps is a box");
    };
    if half.iter().any(|h| *h <= 0.0) {
        return false;
    }
    // A ball around each: if the balls are apart, so are the shapes. This only saves
    // time; it never says "overlap".
    if norm(sub(p.pos, q.pos)) > p.farthest(p.pos) + q.farthest(q.pos) {
        return false;
    }
    let q_axes = [column(q.rot, 0), column(q.rot, 1), column(q.rot, 2)];
    match &p.solid {
        Solid::Sphere { radius } => point_distance(q, p.pos) <= *radius,
        Solid::Capsule {
            half_height,
            radius,
        } => {
            // The distance from a point to a box is a convex function of the point, so
            // along the capsule's segment it has one valley: a ternary search finds it.
            let a = scale(column(p.rot, 1), *half_height);
            let at = |t: f64| point_distance(q, add(p.pos, scale(a, t)));
            let (mut lo, mut hi) = (-1.0f64, 1.0f64);
            for _ in 0..80 {
                let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if at(m1) <= at(m2) {
                    hi = m2;
                } else {
                    lo = m1;
                }
            }
            at(0.5 * (lo + hi)).min(at(-1.0)).min(at(1.0)) <= *radius
        }
        Solid::Box { .. } => {
            let p_axes = [column(p.rot, 0), column(p.rot, 1), column(p.rot, 2)];
            polyhedra_overlap(
                &q.corners(),
                &q_axes,
                &q_axes,
                &p.corners(),
                &p_axes,
                &p_axes,
            )
        }
        Solid::Hull(hull) => {
            let normals: Vec<V3> = hull
                .planes
                .iter()
                .map(|(n, _)| mat_vec(p.rot, *n))
                .collect();
            polyhedra_overlap(
                &q.corners(),
                &q_axes,
                &q_axes,
                &p.corners(),
                &normals,
                &hull_edge_dirs(p, hull),
            )
        }
    }
}
