//! The overlap checker (`docs/spec/ACCEPTANCE.md` section 1, "Independent oracles"): whether two
//! shapes overlap and, if they do, the least depth and its direction. In `f64`; nothing here
//! comes from the engine.
//!
//! Two polytopes: a brute-force separating-axis test over every face normal and every pair of
//! edges, both ways along each, **with nothing pruned**. A round shape against a polytope: if its
//! centre or axis is outside, the radius less the distance oracle's distance; if it is inside
//! or cuts in, the radius plus the least depth over every face normal, for a segment also its
//! direction crossed with every edge. Two round shapes: closed forms.
//!
//! **It gives no distance.** For two shapes that are apart it says so and nothing more.

use super::distance::core_distance;
use super::shapes::{Placed, Solid, overlap_along};
use crate::p03::num::*;

/// Two shapes that overlap or touch.
#[derive(Clone, Debug)]
pub struct Overlap {
    /// How far the second must move to end it; the least over all directions.
    pub depth: f64,
    /// Every direction found whose depth is the least, to within a tenth of the tolerance; from
    /// the first shape to the second. The first is the best.
    pub normals: Vec<V3>,
    /// Whether they are all one direction, to within a tenth of a degree.
    pub unique: bool,
    /// Lengths may change by about this much, in metres, before the direction does: how much
    /// deeper the next best direction is; for round shapes, what turns the line between two
    /// points that are this near by a tenth of a degree.
    pub steady: f64,
}

/// How near two depths are to be "the same least one": a tenth of the 2e-5 m and the 1e-4 the
/// answers are held to.
fn same(depth: f64) -> f64 {
    2.0e-6 + 1.0e-5 * depth
}

/// A tenth of a degree.
const ONE_DIRECTION: f64 = 0.001_745;

/// Below this distance of the cores the direction between them is made of rounding: 1e-6 m is 8
/// steps of `f32` at 1 m. The normal is then judged as one that is not unique.
const NO_DIRECTION: f64 = 1.0e-6;

/// The angle between two unit vectors, exact for small ones.
pub fn angle(a: V3, b: V3) -> f64 {
    norm(cross(a, b)).atan2(dot(a, b))
}

/// `None` if the shapes are apart.
pub fn overlap(a: &Placed, b: &Placed) -> Option<Overlap> {
    let radii = a.radius() + b.radius();
    let round = [a, b]
        .iter()
        .any(|s| matches!(s.shape.solid, Solid::Round { .. }));
    let mut axes: Vec<V3> = Vec::new();
    if round
        && let Some(core) = core_distance(a, b)
        && core.distance > 0.0
    {
        if core.distance > radii {
            return None;
        }
        return Some(Overlap {
            depth: radii - core.distance,
            normals: vec![unit(sub(core.on_b, core.on_a))],
            unique: core.distance > NO_DIRECTION,
            steady: core.distance * ONE_DIRECTION,
        });
    }
    let (edges_a, edges_b) = (edge_directions(a), edge_directions(b));
    for shape in [a, b] {
        if let Some(poly) = shape.shape.poly() {
            axes.extend(poly.faces.iter().map(|f| mat_vec(shape.rot, f.normal)));
        }
    }
    for u in &edges_a {
        for v in &edges_b {
            let across = cross(*u, *v);
            let sine = norm(across);
            // Two edges along one line have no direction square to both that is their own; every
            // direction there is belongs to a face or another edge.
            if sine > 1e-9 {
                axes.push(scale(across, 1.0 / sine));
            }
        }
    }
    if a.shape.poly().is_none() && b.shape.poly().is_none() {
        // The axes meet, or the centres: any direction square to what there is of them.
        let along: Vec<V3> = edges_a.iter().chain(&edges_b).copied().collect();
        axes.extend(square_to(&along));
    }
    let mut all: Vec<(f64, V3)> = Vec::new();
    for axis in axes {
        for n in [axis, scale(axis, -1.0)] {
            all.push((overlap_along(a, b, n), n));
        }
    }
    let mut best = all[0];
    for one in &all {
        if one.0 < best.0 {
            best = *one;
        }
    }
    if best.0 < 0.0 {
        return None;
    }
    let limit = best.0 + same(best.0);
    let mut normals = vec![best.1];
    normals.extend(all.iter().filter(|one| one.0 <= limit).map(|one| one.1));
    let others = all
        .iter()
        .filter(|one| angle(one.1, best.1) >= ONE_DIRECTION);
    let next = others.map(|one| one.0).fold(f64::INFINITY, f64::min);
    Some(Overlap {
        depth: best.0,
        normals,
        unique: next > limit,
        steady: next - best.0,
    })
}

/// Unit vectors along every edge, in the world; along the axis of a capsule; none for a sphere.
fn edge_directions(p: &Placed) -> Vec<V3> {
    match &p.shape.solid {
        Solid::Round { half_height, .. } if *half_height == 0.0 => Vec::new(),
        Solid::Round { .. } => vec![mat_vec(p.rot, [0.0, 1.0, 0.0])],
        Solid::Poly(poly) => poly
            .edges
            .iter()
            .map(|[u, v]| mat_vec(p.rot, unit(sub(poly.corners[*v], poly.corners[*u]))))
            .collect(),
    }
}

/// Some directions square to the one or two given ones, or any three if there are none.
fn square_to(along: &[V3]) -> Vec<V3> {
    let any = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    match along {
        [] => any.to_vec(),
        [u, ..] => any
            .iter()
            .map(|x| cross(*u, *x))
            .filter(|x| norm(*x) > 0.5)
            .map(unit)
            .collect(),
    }
}
