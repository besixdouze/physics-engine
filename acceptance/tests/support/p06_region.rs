//! The true contact polygon of two flat faces, in `f64`, for AT-06-02 and AT-06-06. Nothing here
//! comes from the engine.
//!
//! The polygon is where the two faces lie over each other, seen along the reference face's
//! normal, and where the gap between them is at most the pair margin (`docs/spec/MATH.md` 6.5).
//! It is a set of half-planes in the plane of the reference face: one for each side of each face,
//! and one for the margin. **Its corners are found by brute force:** every two border lines are
//! crossed, and a crossing counts if it is inside all the others. That is not how a clipping
//! algorithm works, and it has no order in it.

use super::distance::{segments, surface};
use super::shapes::{Placed, Poly, Solid};
use crate::p03::num::*;

/// A border line: inside is `n . x <= d`.
#[derive(Clone, Copy, Debug)]
struct Side {
    n: [f64; 2],
    d: f64,
}

/// The polygon, and the plane it lies in.
#[derive(Clone, Debug)]
pub struct Region {
    origin: V3,
    x: V3,
    y: V3,
    /// Out of the reference face; unit length, world axes.
    pub normal: V3,
    /// The corners, counter-clockwise about `normal`, in the plane.
    pub corners: Vec<[f64; 2]>,
    /// The gap between the faces along `normal`: at the origin of the plane, and how it grows.
    gap: f64,
    slope: [f64; 2],
}

/// A corner this little higher than the deepest one, in metres, is as deep as any: the length that
/// AT-06-01's rule leaves to the depth of a contact.
const AS_DEEP: f64 = 1.0e-4;

impl Region {
    /// The point of the plane under a world point.
    pub fn flat(&self, p: V3) -> [f64; 2] {
        let d = sub(p, self.origin);
        [dot(d, self.x), dot(d, self.y)]
    }

    pub fn area(&self) -> f64 {
        area(&self.corners)
    }

    /// The gap between the two faces at a point of the plane.
    pub fn gap_at(&self, p: [f64; 2]) -> f64 {
        self.gap + self.slope[0] * p[0] + self.slope[1] * p[1]
    }

    /// The polygon of those corners at which the gap is at most `most`. (Not the polygon cut off at
    /// that gap: that one has two more corners, and `region` gives it.)
    pub fn up_to(&self, most: f64) -> Region {
        let mut some = self.clone();
        some.corners.retain(|p| self.gap_at(*p) <= most);
        some
    }

    /// The largest area that four corners of the polygon can cover if one of them is as deep as any:
    /// a contact without its deepest point does not say how deep it is (AT-06-01, and
    /// `docs/spec/MATH.md` 6.6, which begins with that point). No four points of a convex polygon
    /// cover more than four of its corners. It is the whole polygon if that has four corners or
    /// fewer.
    pub fn best_four(&self) -> f64 {
        let deep = self.as_deep_as_any();
        self.best_four_with(|four| four.iter().any(|m| deep[*m]))
    }

    /// The same where the shape stands on an edge: a side of the polygon from a corner that is as
    /// deep as any, which rises by less than a tenth of a degree or ends as deep. A right answer may
    /// keep both ends of it, whatever that costs, or the shape could turn about the one that is
    /// left (`docs/spec/MATH.md` 6.6). With several such sides, the least that one of them allows.
    pub fn best_four_on_an_edge(&self) -> f64 {
        const LIES: f64 = 1.75e-3;
        let (deep, c, n) = (self.as_deep_as_any(), &self.corners, self.corners.len());
        let lies = |u: usize, v: usize| {
            let long = (c[v][0] - c[u][0]).hypot(c[v][1] - c[u][1]);
            let rise = (self.gap_at(c[v]) - self.gap_at(c[u])).abs();
            deep[u] && deep[v] || (deep[u] || deep[v]) && rise <= LIES * long + AS_DEEP
        };
        (0..n)
            .map(|k| (k, (k + 1) % n))
            .filter(|(u, v)| lies(*u, *v))
            .map(|(u, v)| self.best_four_with(|four| four.contains(&u) && four.contains(&v)))
            .fold(self.best_four(), f64::min)
    }

    fn as_deep_as_any(&self) -> Vec<bool> {
        let gaps: Vec<f64> = self.corners.iter().map(|p| self.gap_at(*p)).collect();
        let least = gaps.iter().copied().fold(f64::INFINITY, f64::min);
        gaps.iter().map(|gap| *gap <= least + AS_DEEP).collect()
    }

    fn best_four_with(&self, may: impl Fn(&[usize; 4]) -> bool) -> f64 {
        let c = &self.corners;
        let n = c.len();
        if n <= 4 {
            return self.area();
        }
        let mut best: f64 = 0.0;
        for i in 0..n {
            for j in i + 1..n {
                for k in j + 1..n {
                    for l in k + 1..n {
                        if may(&[i, j, k, l]) {
                            best = best.max(area(&[c[i], c[j], c[k], c[l]]));
                        }
                    }
                }
            }
        }
        best
    }
}

/// Twice the area of the triangle `u v p`: above zero if `p` is on the left of `u v`.
fn turn(u: [f64; 2], v: [f64; 2], p: [f64; 2]) -> f64 {
    (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0])
}

fn area(c: &[[f64; 2]]) -> f64 {
    let n = c.len();
    (0..n)
        .map(|k| c[k][0] * c[(k + 1) % n][1] - c[(k + 1) % n][0] * c[k][1])
        .sum::<f64>()
        / 2.0
}

/// The area of the convex hull of a few points of the plane (at most four are ever asked for).
pub fn hull_area(points: &[[f64; 2]]) -> f64 {
    let n = points.len();
    let mut border = Vec::new();
    for i in 0..n {
        for j in 0..n {
            // `i j` is a side of the hull if nothing is on its right.
            if i != j && points.iter().all(|p| turn(points[i], points[j], *p) >= 0.0) {
                border.push((points[i], points[j]));
            }
        }
    }
    border
        .iter()
        .map(|(u, v)| u[0] * v[1] - v[0] * u[1])
        .sum::<f64>()
        / 2.0
}

/// How far `p` is outside the convex hull of a few points of the plane; 0 inside it. The hull is
/// every triangle of them together, and one point or two are a hull too.
pub fn outside(points: &[[f64; 2]], p: [f64; 2]) -> f64 {
    let n = points.len();
    let mut least = f64::INFINITY;
    for i in 0..n {
        for j in i..n {
            let (u, v) = (points[i], points[j]);
            let e = [v[0] - u[0], v[1] - u[1]];
            let long = e[0] * e[0] + e[1] * e[1];
            let along = (p[0] - u[0]) * e[0] + (p[1] - u[1]) * e[1];
            let t = if long > 0.0 {
                (along / long).clamp(0.0, 1.0)
            } else {
                0.0
            };
            least = least.min((p[0] - u[0] - t * e[0]).hypot(p[1] - u[1] - t * e[1]));
            for w in &points[j..] {
                let turns = [turn(u, v, p), turn(v, *w, p), turn(*w, u, p)];
                if turn(u, v, *w) != 0.0
                    && (turns.iter().all(|t| *t >= 0.0) || turns.iter().all(|t| *t <= 0.0))
                {
                    return 0.0;
                }
            }
        }
    }
    least
}

fn face_in_world(p: &Placed, poly: &Poly, face: usize) -> (V3, Vec<V3>) {
    let f = &poly.faces[face];
    (
        mat_vec(p.rot, f.normal),
        f.corners
            .iter()
            .map(|i| p.to_world(poly.corners[*i]))
            .collect(),
    )
}

/// The region of the face `of_ref` of `reference` with the face `of_other` of `other`. `None` if
/// they do not lie over each other within the margin.
pub fn region(reference: (&Placed, usize), other: (&Placed, usize), margin: f64) -> Option<Region> {
    let (poly_r, poly_o) = (reference.0.shape.poly()?, other.0.shape.poly()?);
    let (normal, own) = face_in_world(reference.0, poly_r, reference.1);
    let (against, theirs) = face_in_world(other.0, poly_o, other.1);
    let origin = own[0];
    let x = unit(sub(own[1], own[0]));
    let mut region = Region {
        origin,
        x,
        y: cross(normal, x),
        normal,
        corners: Vec::new(),
        gap: 0.0,
        slope: [0.0; 2],
    };
    let mut sides = Vec::new();
    let mut borders = |loop_of: Vec<[f64; 2]>| {
        let n = loop_of.len();
        // The other face is wound the other way round, seen from here.
        let sign = if area(&loop_of) >= 0.0 { 1.0 } else { -1.0 };
        for k in 0..n {
            let (u, v) = (loop_of[k], loop_of[(k + 1) % n]);
            let out = [sign * (v[1] - u[1]), sign * (u[0] - v[0])];
            let long = out[0].hypot(out[1]);
            if long > 1e-12 {
                let n = [out[0] / long, out[1] / long];
                sides.push(Side {
                    n,
                    d: n[0] * u[0] + n[1] * u[1],
                });
            }
        }
    };
    borders(own.iter().map(|p| region.flat(*p)).collect());
    borders(theirs.iter().map(|p| region.flat(*p)).collect());
    // The gap over the plane is a linear function: from the plane of the other face,
    // `against . (x - theirs[0]) = 0`, along `normal`.
    let lean = dot(against, normal);
    if lean.abs() < 1e-6 {
        return None;
    }
    let slope = [
        -dot(against, region.x) / lean,
        -dot(against, region.y) / lean,
    ];
    let at_origin = dot(against, sub(theirs[0], origin)) / lean;
    let steep = slope[0].hypot(slope[1]);
    if steep > 1e-12 {
        sides.push(Side {
            n: [slope[0] / steep, slope[1] / steep],
            d: (margin - at_origin) / steep,
        });
    } else if at_origin > margin {
        return None;
    }
    let size = own
        .iter()
        .map(|p| norm(sub(*p, origin)))
        .fold(0.0, f64::max);
    let eps = 1e-10 * size;
    let mut found: Vec<[f64; 2]> = Vec::new();
    for (i, s) in sides.iter().enumerate() {
        for t in &sides[i + 1..] {
            let det = s.n[0] * t.n[1] - s.n[1] * t.n[0];
            if det.abs() < 1e-12 {
                continue;
            }
            let p = [
                (s.d * t.n[1] - t.d * s.n[1]) / det,
                (s.n[0] * t.d - t.n[0] * s.d) / det,
            ];
            let inside = sides
                .iter()
                .all(|r| r.n[0] * p[0] + r.n[1] * p[1] <= r.d + eps);
            // Corners closer than a hundredth of a millimetre are one: no answer is held to less.
            if inside
                && found
                    .iter()
                    .all(|q| (q[0] - p[0]).hypot(q[1] - p[1]) > 1e-5)
            {
                found.push(p);
            }
        }
    }
    if found.len() < 3 {
        return None;
    }
    let n = found.len() as f64;
    let middle = found
        .iter()
        .fold([0.0; 2], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
    found.sort_by(|p, q| {
        let angle = |r: &[f64; 2]| (r[1] - middle[1]).atan2(r[0] - middle[0]);
        angle(p).total_cmp(&angle(q))
    });
    region.corners = found;
    region.gap = at_origin;
    region.slope = slope;
    Some(region)
}

/// How far a world point is from the surface of a shape, from inside or from outside.
pub fn to_surface(p: &Placed, x: V3) -> f64 {
    match &p.shape.solid {
        Solid::Round { radius, .. } => {
            let core = p.core();
            let (near, _) = segments(core[0], core[core.len() - 1], x, x);
            (norm(sub(x, near)) - radius).abs()
        }
        Solid::Poly(poly) => surface(p, poly)
            .iter()
            .map(|face| norm(sub(x, face.closest(x))))
            .fold(f64::INFINITY, f64::min),
    }
}

/// The face whose normal is nearest to `n` (world), and the angle between them.
pub fn face_along(p: &Placed, n: V3) -> Option<(usize, f64)> {
    let poly = p.shape.poly()?;
    let mut best = (0, f64::INFINITY);
    for (k, face) in poly.faces.iter().enumerate() {
        let off = super::overlap::angle(mat_vec(p.rot, face.normal), n);
        if off < best.1 {
            best = (k, off);
        }
    }
    Some(best)
}

/// The faces of `p` that can meet a plane whose normal is `n` from the outside: those with a corner
/// that is as far along `-n` as any, most against `n` first.
pub fn faces_against(p: &Placed, n: V3) -> Vec<usize> {
    let Some(poly) = p.shape.poly() else {
        return Vec::new();
    };
    let height = |i: &usize| dot(p.to_world(poly.corners[*i]), n);
    let all: Vec<usize> = (0..poly.corners.len()).collect();
    let lowest = all.iter().map(height).fold(f64::INFINITY, f64::min);
    let mut faces: Vec<(f64, usize)> = poly
        .faces
        .iter()
        .enumerate()
        .filter(|(_, f)| f.corners.iter().any(|i| height(i) <= lowest + 1e-5))
        .map(|(k, f)| (dot(mat_vec(p.rot, f.normal), n), k))
        .collect();
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    faces.into_iter().map(|(_, k)| k).collect()
}
