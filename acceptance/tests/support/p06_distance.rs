//! The distance oracle and the oracle for the first touch of a straight cast
//! (`docs/spec/ACCEPTANCE.md` section 1, "Independent oracles"). In `f64`; nothing here comes
//! from the engine, and it uses no separating axis and no support function.
//!
//! Two polytopes: the least of every corner of one to every face of the other, both ways, and of
//! every edge of one to every edge of the other. A sphere or a capsule against a polytope: its
//! centre, or its axis, to every face. Two round shapes: closed forms. Radii come off at the end.
//!
//! **What is skipped, and why it is safe.** A corner is not measured against a face whose plane is
//! already farther away than the best distance so far, and two edges are not measured if the balls
//! around them are. Both are lower bounds, so the least is never skipped.
//! `at_06_01_the_oracles_know_the_exact_answers` compares with the search that skips nothing.
//!
//! Sources: the closest points of two segments and of a point and a polygon are written from the
//! mathematics (C. Ericson, "Real-Time Collision Detection", 2005, sections 5.1.2 and 5.1.9
//! describe the same quantities); no code was copied.

use super::shapes::{Placed, Poly, Solid};
use crate::p03::num::*;

/// Two shapes that are apart, or touch.
#[derive(Clone, Copy, Debug)]
pub struct Gap {
    /// 0 if they touch or overlap.
    pub distance: f64,
    pub on_a: V3,
    pub on_b: V3,
    /// Whether no other pair of points is as close, to within [`SAME`].
    pub unique: bool,
}

/// Two pairs of points are "as close" if their distances differ by less than this, in metres and
/// as a share. A tenth of the 2e-5 m and the 1e-4 the answers are held to.
const SAME: f64 = 2.0e-6;
const SAME_SHARE: f64 = 1.0e-5;

/// The search for the least, with what it needs to say whether the least is unique.
struct Least {
    found: Vec<(f64, V3, V3)>,
    best: f64,
    /// Of the two shapes together.
    radii: f64,
    skip: bool,
}

impl Least {
    fn new(radii: f64, skip: bool) -> Least {
        Least {
            found: Vec::new(),
            best: f64::INFINITY,
            radii,
            skip,
        }
    }

    /// Whether something that is at least `bound` away can still matter.
    fn worth(&self, bound: f64) -> bool {
        !self.skip || bound <= self.best + slack(self.best)
    }

    fn take(&mut self, p: V3, q: V3) {
        let d = norm(sub(p, q));
        if d < self.best {
            self.best = d;
        }
        if d <= self.best + slack(self.best) {
            self.found.push((d, p, q));
        }
    }

    fn answer(&self) -> (f64, V3, V3, bool) {
        let mut best = self.found[0];
        for f in &self.found {
            if f.0 < best.0 {
                best = *f;
            }
        }
        let limit = best.0 + slack(best.0);
        // As far apart as the tolerance for a closest point, which goes by the distance of the
        // shapes and not of their centres or axes.
        let far = 1e-4 * (best.0 - self.radii).max(0.0) + 2e-5;
        let unique = self.found.iter().all(|f| {
            f.0 > limit || (norm(sub(f.1, best.1)) <= far && norm(sub(f.2, best.2)) <= far)
        });
        (best.0, best.1, best.2, unique)
    }
}

fn slack(d: f64) -> f64 {
    if d.is_finite() {
        SAME + SAME_SHARE * d
    } else {
        0.0
    }
}

/// The closest points of the segments `a b` and `c d`.
pub fn segments(a: V3, b: V3, c: V3, d: V3) -> (V3, V3) {
    let (u, v, w) = (sub(b, a), sub(d, c), sub(a, c));
    let (uu, uv, vv) = (dot(u, u), dot(u, v), dot(v, v));
    let (uw, vw) = (dot(u, w), dot(v, w));
    let mut best = (f64::INFINITY, a, c);
    let mut take = |s: f64, t: f64| {
        let (p, q) = (add(a, scale(u, s)), add(c, scale(v, t)));
        let far = norm(sub(p, q));
        if far < best.0 {
            best = (far, p, q);
        }
    };
    let on = |x: f64, whole: f64| {
        if whole > 0.0 {
            (x / whole).clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    // Inside both, where the line between them is square to both. The textbook's
    // `uu vv - uv uv` is `|u x v|^2`, but for nearly parallel segments it is the difference of
    // two nearly equal numbers: at an angle of 1e-6 only four digits would be left. The cross
    // product keeps ten.
    let across = cross(u, v);
    let det = dot(across, across);
    if det > 1e-18 * uu * vv {
        let s = dot(cross(v, w), across) / det;
        let t = dot(cross(u, w), across) / det;
        if (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t) {
            // What is left of the error moves both points along the edges, but not by the same
            // amount. Each made the foot of the other, the line between them is square to both.
            let t = on(dot(sub(add(a, scale(u, s)), c), v), vv);
            let s = on(dot(sub(add(c, scale(v, t)), a), u), uu);
            take(s, t);
        }
    }
    // Else one of the four ends is one of the two points.
    take(0.0, on(vw, vv));
    take(1.0, on(vw + uv, vv));
    take(on(-uw, uu), 0.0);
    take(on(uv - uw, uu), 1.0);
    (best.1, best.2)
}

/// The faces of a polytope in the world.
pub fn surface(placed: &Placed, poly: &Poly) -> Vec<Flat> {
    World::of(placed, poly).faces
}

/// A face in the world.
pub struct Flat {
    normal: V3,
    corners: Vec<V3>,
}

impl Flat {
    fn height(&self, p: V3) -> f64 {
        dot(self.normal, sub(p, self.corners[0]))
    }

    /// Whether the foot of `p` on the plane is inside the face.
    fn over(&self, p: V3) -> bool {
        let n = self.corners.len();
        (0..n).all(|k| {
            let (u, v) = (self.corners[k], self.corners[(k + 1) % n]);
            dot(cross(sub(v, u), sub(p, u)), self.normal) >= 0.0
        })
    }

    fn sides(&self) -> impl Iterator<Item = (V3, V3)> + '_ {
        let n = self.corners.len();
        (0..n).map(move |k| (self.corners[k], self.corners[(k + 1) % n]))
    }

    /// The point of the face closest to `p`.
    pub fn closest(&self, p: V3) -> V3 {
        if self.over(p) {
            return sub(p, scale(self.normal, self.height(p)));
        }
        let mut best = (f64::INFINITY, p);
        for (u, v) in self.sides() {
            let e = sub(v, u);
            let t = (dot(sub(p, u), e) / dot(e, e)).clamp(0.0, 1.0);
            let q = add(u, scale(e, t));
            let far = norm(sub(p, q));
            if far < best.0 {
                best = (far, q);
            }
        }
        best.1
    }

    /// Where the segment `p q` goes through the face.
    fn crossed(&self, p: V3, q: V3) -> Option<V3> {
        let (hp, hq) = (self.height(p), self.height(q));
        if (hp > 0.0) == (hq > 0.0) {
            return None;
        }
        let x = add(p, scale(sub(q, p), hp / (hp - hq)));
        self.over(x).then_some(x)
    }
}

/// A polytope in the world.
struct World {
    corners: Vec<V3>,
    faces: Vec<Flat>,
    edges: Vec<(V3, V3)>,
}

impl World {
    fn of(placed: &Placed, poly: &Poly) -> World {
        let corners: Vec<V3> = poly.corners.iter().map(|c| placed.to_world(*c)).collect();
        World {
            faces: poly
                .faces
                .iter()
                .map(|f| Flat {
                    normal: mat_vec(placed.rot, f.normal),
                    corners: f.corners.iter().map(|i| corners[*i]).collect(),
                })
                .collect(),
            edges: poly
                .edges
                .iter()
                .map(|[u, v]| (corners[*u], corners[*v]))
                .collect(),
            corners,
        }
    }

    fn holds(&self, p: V3) -> bool {
        self.faces.iter().all(|f| f.height(p) <= 0.0)
    }

    /// A segment (or a point, if both ends are the same) against this polytope. `None`: they
    /// touch or overlap.
    fn to_segment(&self, p: V3, q: V3, least: &mut Least) -> Option<()> {
        if self.holds(p) || self.holds(q) {
            return None;
        }
        let point = p == q;
        let both = [p, q];
        let ends = if point { &both[..1] } else { &both[..] };
        for face in &self.faces {
            if !point && face.crossed(p, q).is_some() {
                return None;
            }
            for end in ends {
                if least.worth(face.height(*end).abs()) {
                    least.take(*end, face.closest(*end));
                }
            }
        }
        if !point {
            for (u, v) in &self.edges {
                if least.worth(balls_apart((p, q), (*u, *v))) {
                    let (x, y) = segments(p, q, *u, *v);
                    least.take(x, y);
                }
            }
        }
        Some(())
    }

    fn to_world(&self, other: &World, least: &mut Least) -> Option<()> {
        if self.corners.iter().any(|p| other.holds(*p))
            || other.corners.iter().any(|p| self.holds(*p))
        {
            return None;
        }
        for (near, far, swap) in [(self, other, false), (other, self, true)] {
            for face in &far.faces {
                // An edge goes through a face only if its ends are on different sides.
                let heights: Vec<f64> = near.corners.iter().map(|p| face.height(*p)).collect();
                if heights.iter().any(|h| *h <= 0.0)
                    && near
                        .edges
                        .iter()
                        .any(|(p, q)| face.crossed(*p, *q).is_some())
                {
                    return None;
                }
                for (p, h) in near.corners.iter().zip(heights) {
                    if least.worth(h.abs()) {
                        let q = face.closest(*p);
                        if swap {
                            least.take(q, *p)
                        } else {
                            least.take(*p, q)
                        }
                    }
                }
            }
        }
        for e in &self.edges {
            for f in &other.edges {
                if least.worth(balls_apart(*e, *f)) {
                    let (x, y) = segments(e.0, e.1, f.0, f.1);
                    least.take(x, y);
                }
            }
        }
        Some(())
    }
}

/// The gap between the balls around two segments: never more than the segments' distance.
fn balls_apart(e: (V3, V3), f: (V3, V3)) -> f64 {
    let (m, n) = (scale(add(e.0, e.1), 0.5), scale(add(f.0, f.1), 0.5));
    norm(sub(m, n)) - 0.5 * norm(sub(e.1, e.0)) - 0.5 * norm(sub(f.1, f.0))
}

fn ends(p: &Placed) -> (V3, V3) {
    let core = p.core();
    (core[0], core[core.len() - 1])
}

/// The two shapes without their radii. `None`: they touch or overlap.
fn cores(a: &Placed, b: &Placed, skip: bool) -> Option<(f64, V3, V3, bool)> {
    let mut least = Least::new(a.radius() + b.radius(), skip);
    match (&a.shape.solid, &b.shape.solid) {
        (Solid::Poly(p), Solid::Poly(q)) => {
            World::of(a, p).to_world(&World::of(b, q), &mut least)?;
        }
        (Solid::Round { .. }, Solid::Poly(q)) => {
            let (u, v) = ends(a);
            World::of(b, q).to_segment(u, v, &mut least)?;
        }
        (Solid::Poly(p), Solid::Round { .. }) => {
            let (u, v) = ends(b);
            World::of(a, p).to_segment(u, v, &mut least)?;
            for f in &mut least.found {
                *f = (f.0, f.2, f.1);
            }
        }
        (Solid::Round { .. }, Solid::Round { .. }) => {
            let ((p, q), (u, v)) = (ends(a), ends(b));
            let (x, y) = segments(p, q, u, v);
            least.take(x, y);
            // The ends too: with parallel axes they show that the closest pair is not unique.
            for e in [p, q] {
                let (x, y) = segments(e, e, u, v);
                least.take(x, y);
            }
            for e in [u, v] {
                let (x, y) = segments(p, q, e, e);
                least.take(x, y);
            }
            if least.best == 0.0 {
                return None;
            }
        }
    }
    Some(least.answer())
}

/// The two shapes without their radii; `None` if those touch or overlap. The overlap checker
/// reads it for the round shapes.
pub fn core_distance(a: &Placed, b: &Placed) -> Option<Gap> {
    cores(a, b, true).map(|(distance, on_a, on_b, unique)| Gap {
        distance,
        on_a,
        on_b,
        unique,
    })
}

/// The distance of two shapes and their closest points.
pub fn gap(a: &Placed, b: &Placed) -> Gap {
    gap_by(a, b, true)
}

/// The same, with every corner measured against every face and every edge against every edge.
pub fn gap_skipping_nothing(a: &Placed, b: &Placed) -> Gap {
    gap_by(a, b, false)
}

fn gap_by(a: &Placed, b: &Placed, skip: bool) -> Gap {
    let radii = a.radius() + b.radius();
    let touching = Gap {
        distance: 0.0,
        on_a: a.pos,
        on_b: b.pos,
        unique: false,
    };
    let Some((d, p, q, unique)) = cores(a, b, skip) else {
        return touching;
    };
    if d <= radii {
        return touching;
    }
    let n = scale(sub(q, p), 1.0 / d);
    Gap {
        distance: d - radii,
        on_a: add(p, scale(n, a.radius())),
        on_b: sub(q, scale(n, b.radius())),
        unique,
    }
}

/// What a cast does, by the oracle.
#[derive(Clone, Copy, Debug)]
pub enum Touch {
    /// The first touch, as a part of the motion.
    At(f64),
    /// The least distance along the motion, where it is above zero. It is exact to `1e-7` m only
    /// if it is below `near`; else it is a lower bound that is above `near`.
    Never(f64),
}

/// The golden section.
const GOLDEN: f64 = 0.618_033_988_749_894_9;

/// The first touch of `a`, moved by `motion` without turning, with `b`. The distance is a convex
/// function of the time, so a golden-section search finds its least value; if that is 0, bisection
/// between the start and that time gives the first touch.
///
/// The search ends early in two ways that change no answer: as soon as it meets a distance of 0,
/// and as soon as the least distance must be above `near`, because the distance cannot change
/// faster than the shape moves.
pub fn first_touch(a: &Placed, motion: V3, b: &Placed, near: f64) -> Touch {
    let length = norm(motion);
    let mut moving = a.clone();
    let mut at = |t: f64| {
        moving.pos = add(a.pos, scale(motion, t));
        gap(&moving, b).distance
    };
    if at(0.0) == 0.0 {
        return Touch::At(0.0);
    }
    let (mut low, mut high) = (0.0, 1.0);
    let (mut t1, mut t2) = (1.0 - GOLDEN, GOLDEN);
    let (mut d1, mut d2) = (at(t1), at(t2));
    let mut least = d1.min(d2);
    let mut touching = if d1 == 0.0 {
        Some(t1)
    } else if d2 == 0.0 {
        Some(t2)
    } else {
        None
    };
    while touching.is_none() {
        let width = (high - low) * length;
        if least - width > near || width < 1e-7 {
            // The two ends of the motion are not in the search's inside.
            let end = at(1.0);
            if end == 0.0 {
                touching = Some(1.0);
                break;
            }
            return Touch::Never((least - if width < 1e-7 { 0.0 } else { width }).min(end));
        }
        if d1 <= d2 {
            high = t2;
            (t2, d2) = (t1, d1);
            t1 = high - GOLDEN * (high - low);
            d1 = at(t1);
            if d1 == 0.0 {
                touching = Some(t1);
            }
        } else {
            low = t1;
            (t1, d1) = (t2, d2);
            t2 = low + GOLDEN * (high - low);
            d2 = at(t2);
            if d2 == 0.0 {
                touching = Some(t2);
            }
        }
        least = least.min(d1).min(d2);
    }
    let (mut free, mut met) = (0.0, touching.unwrap_or(1.0));
    // To a hundredth of the 1e-3 a cast is held to.
    while met - free > 1e-5 {
        let t = 0.5 * (free + met);
        if at(t) == 0.0 { met = t } else { free = t }
    }
    Touch::At(0.5 * (free + met))
}
