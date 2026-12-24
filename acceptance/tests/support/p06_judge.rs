//! The pass rules of AT-06-01, AT-06-04 and AT-06-06 for one pair of shapes, and the wrong models
//! they must reject (`docs/spec/ACCEPTANCE.md` section 1, "N-oracle"). The engine's answer and a
//! wrong model's go through the same rule. Nothing here comes from the engine; the tolerances
//! are the test's ([`Limits`]), with their reasons there.

use super::distance::gap;
use super::overlap::{angle, overlap};
use super::region::to_surface;
use super::shapes::{Kind, Placed, Solid, overlap_along};
use crate::p03::num::*;

/// What a pass rule allows.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Of a distance or a depth: this share of it plus this length.
    pub share: f64,
    pub length: f64,
    /// Of a normal, in radians.
    pub normal: f64,
    /// Of a contact point: how far it may be from the surface it lies on.
    pub point: f64,
    /// A manifold of two polytopes may take a face over an edge direction that is better by less
    /// than this share of the depth plus this length (`docs/spec/MATH.md` 6.4).
    pub face_share: f64,
    pub face_length: f64,
}

impl Limits {
    pub fn of(&self, x: f64) -> f64 {
        self.share * x.abs() + self.length
    }
}

/// What an engine, or a wrong model of one, says about a pair. World axes.
#[derive(Clone, Debug)]
pub struct Answer {
    pub distance: f64,
    /// The least depth and its direction; `None`: apart.
    pub depth: Option<(f64, V3)>,
    pub normal: V3,
    pub points: Vec<Touching>,
}

/// One contact point: where it is on each surface, and the gap there.
#[derive(Clone, Copy, Debug)]
pub struct Touching {
    pub on_a: V3,
    pub on_b: V3,
    pub separation: f64,
}

/// What the oracles say about a pair.
#[derive(Clone, Debug)]
pub enum Truth {
    Apart(f64),
    Overlapping {
        depth: f64,
        normals: Vec<V3>,
        unique: bool,
    },
}

pub fn truth(a: &Placed, b: &Placed) -> Truth {
    match overlap(a, b) {
        Some(o) => Truth::Overlapping {
            depth: o.depth,
            normals: o.normals,
            unique: o.unique,
        },
        None => Truth::Apart(gap(a, b).distance),
    }
}

/// `Err` says what is wrong. `more` is added to every length: 0 but for AT-06-04 and AT-06-06.
pub fn judge(
    (a, b): (&Placed, &Placed),
    truth: &Truth,
    margin: f64,
    got: &Answer,
    limits: &Limits,
    more: f64,
) -> Result<(), String> {
    let near = |x: f64, want: f64| (x - want).abs() <= limits.of(want) + more;
    let small = limits.of(0.0) + more;
    let fail = |what: String| {
        Err(format!(
            "{what}; the oracle: {truth:?}; the answer: {got:?}"
        ))
    };
    // Two polytopes may take a face where an edge direction is a little better.
    let polytopes = [a, b]
        .iter()
        .all(|s| matches!(s.shape.solid, Solid::Poly(_)));
    match truth {
        Truth::Apart(gap) => {
            if !near(got.distance, *gap) {
                return fail(format!("the distance is {}", got.distance));
            }
            if let Some((depth, _)) = got.depth
                && !(*gap <= limits.of(*gap) + more && within(depth.abs(), small))
            {
                return fail(format!("a depth of {depth} for shapes that are apart"));
            }
            if *gap > margin + limits.of(*gap) + more && !got.points.is_empty() {
                return fail("contact points beyond the pair margin".into());
            }
            if *gap < margin - limits.of(*gap) - more {
                if got.points.is_empty() {
                    return fail("no contact point inside the pair margin".into());
                }
                // The rule for the contact normal of an overlap, at a depth of 0.
                let room = if polytopes { limits.face_length } else { 0.0 };
                if !within(overlap_along(a, b, got.normal), room + small) {
                    return fail("the contact normal does not part the shapes".into());
                }
            }
            for p in &got.points {
                if !(p.separation >= -small && p.separation <= margin + limits.of(margin) + more) {
                    return fail("a contact point with a gap that cannot be".into());
                }
            }
        }
        Truth::Overlapping {
            depth,
            normals,
            unique,
        } => {
            if !within(got.distance.abs(), if *depth > small { 0.0 } else { small }) {
                return fail(format!("the distance is {}", got.distance));
            }
            depth_is_right((a, b), (*depth, normals, *unique), got.depth, limits, more)
                .or_else(fail)?;
            if got.points.is_empty() {
                return fail("no contact point although the shapes overlap".into());
            }
            let room = if polytopes {
                limits.face_share * depth + limits.face_length
            } else {
                0.0
            } + limits.of(*depth)
                + more;
            if !within(overlap_along(a, b, got.normal), depth + room) {
                return fail(format!(
                    "the contact normal needs a move of {}",
                    overlap_along(a, b, got.normal)
                ));
            }
            if !polytopes && *depth > small {
                normal_is_least((a, b), got.normal, (*depth, normals, *unique), limits, more)
                    .or_else(|e| fail(format!("the contact normal: {e}")))?;
            }
            let deepest = got
                .points
                .iter()
                .map(|p| -p.separation)
                .fold(f64::NEG_INFINITY, f64::max);
            if !within((deepest - depth).abs(), room) {
                return fail(format!("the deepest contact point is {deepest} deep"));
            }
        }
    }
    points_are_on_the_shapes((a, b), got, limits, more).or_else(fail)
}

/// The least depth and its direction, of two shapes that overlap.
pub fn depth_is_right(
    pair: (&Placed, &Placed),
    (depth, normals, unique): (f64, &[V3], bool),
    got: Option<(f64, V3)>,
    limits: &Limits,
    more: f64,
) -> Result<(), String> {
    let small = limits.of(0.0) + more;
    match got {
        None if depth <= small => Ok(()),
        None => Err("the shapes are said to be apart".into()),
        Some((d, _)) if !within((d - depth).abs(), limits.of(depth) + more) => {
            Err(format!("the depth is {d}"))
        }
        Some(_) if depth <= small => Ok(()),
        Some((_, n)) => normal_is_least(pair, n, (depth, normals, unique), limits, more)
            .map_err(|e| format!("the direction of the depth: {e}")),
    }
}

/// Unit length, and within the limit of the least direction; where that is not one direction, any
/// whose depth is the least.
fn normal_is_least(
    (a, b): (&Placed, &Placed),
    n: V3,
    (depth, normals, unique): (f64, &[V3], bool),
    limits: &Limits,
    more: f64,
) -> Result<(), String> {
    if !within((norm(n) - 1.0).abs(), 1e-6) {
        return Err(format!("{n:?} is not of unit length"));
    }
    let off = normals
        .iter()
        .map(|m| angle(n, *m))
        .fold(f64::INFINITY, f64::min);
    let along = overlap_along(a, b, n);
    if off <= limits.normal || !unique && along <= depth + limits.of(depth) + more {
        return Ok(());
    }
    Err(format!(
        "{n:?} is off by {off} rad and needs a move of {along}"
    ))
}

/// Each point is on both surfaces, and its gap is the way from one to the other along the normal.
pub fn points_are_on_the_shapes(
    (a, b): (&Placed, &Placed),
    got: &Answer,
    limits: &Limits,
    more: f64,
) -> Result<(), String> {
    let room = limits.point + more;
    if !got.points.is_empty() && !within((norm(got.normal) - 1.0).abs(), 1e-6) {
        return Err(format!(
            "the contact normal {:?} is not of unit length",
            got.normal
        ));
    }
    for p in &got.points {
        for (shape, on, name) in [(a, p.on_a, "first"), (b, p.on_b, "second")] {
            let off = to_surface(shape, on);
            if !within(off, room) {
                return Err(format!(
                    "{p:?} is {off} from the surface of the {name} shape"
                ));
            }
        }
        let way = sub(sub(p.on_b, p.on_a), scale(got.normal, p.separation));
        if !within(norm(way), room) {
            return Err(format!(
                "{p:?}: the two places are not its gap apart along the normal"
            ));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- wrong models

/// A model that takes the ball around each shape for the shape.
pub fn balls(a: &Placed, b: &Placed, margin: f64) -> Answer {
    let ((p, r), (q, s)) = (a.ball(), b.ball());
    let d = norm(sub(q, p));
    let n = if d > 0.0 {
        scale(sub(q, p), 1.0 / d)
    } else {
        [0.0, 1.0, 0.0]
    };
    let gap = d - r - s;
    let points = if gap <= margin {
        vec![Touching {
            on_a: add(p, scale(n, r)),
            on_b: sub(q, scale(n, s)),
            separation: gap,
        }]
    } else {
        Vec::new()
    };
    Answer {
        distance: gap.max(0.0),
        depth: (gap <= 0.0).then_some((-gap, n)),
        normal: n,
        points,
    }
}

/// The least depth of two boxes from corners that are kept in `f32` **world** coordinates, with
/// every edge the difference of two of them: the way that loses the small digits far from the
/// origin (AT-06-04). The method is the right one, all 15 directions; only the frame and the
/// width of the numbers differ. `None` if a direction parts the boxes.
pub fn boxes_in_world_f32(a: &Placed, b: &Placed) -> Option<(f64, V3)> {
    assert!(a.shape.kind == Kind::Box && b.shape.kind == Kind::Box);
    let corners = |p: &Placed| p.core().into_iter().map(v3_to_f32).collect::<Vec<_>>();
    let (ca, cb) = (corners(a), corners(b));
    let dot32 = |u: &[f32; 3], v: &[f32; 3]| u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
    let unit32 = |v: [f32; 3]| v.map(|x| x / dot32(&v, &v).sqrt());
    // Corner 0 is the lowest; corners 1, 2 and 4 are its neighbours along the three axes.
    let edges = |c: &[[f32; 3]]| {
        [1, 2, 4].map(|k: usize| unit32([0, 1, 2].map(|i: usize| c[k][i] - c[0][i])))
    };
    let (ea, eb) = (edges(&ca), edges(&cb));
    let mut axes: Vec<[f32; 3]> = ea.iter().chain(&eb).copied().collect();
    for u in &ea {
        for v in &eb {
            let across = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            if dot32(&across, &across) > 1e-6 {
                axes.push(unit32(across));
            }
        }
    }
    let mut least = (f32::INFINITY, [0.0; 3]);
    for axis in axes {
        for n in [axis, axis.map(|x| -x)] {
            let high = ca
                .iter()
                .map(|p| dot32(&n, p))
                .fold(f32::NEG_INFINITY, f32::max);
            let low = cb
                .iter()
                .map(|p| dot32(&n, p))
                .fold(f32::INFINITY, f32::min);
            if high - low < least.0 {
                least = (high - low, n);
            }
        }
    }
    (least.0 >= 0.0).then(|| (f64::from(least.0), unit(v3_of(least.1))))
}
