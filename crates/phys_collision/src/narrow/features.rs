//! The faces and edges of a box or a hull that a contact normal picks out (`docs/spec/MATH.md` 6.4
//! and 6.5). Every direction here is in the frame of the shape and points out of it, towards the
//! other one.

use super::closest::segments;
use super::pair::Core;
use crate::faces::Faces;
use crate::hull::MAX_HULL_CORNERS;
use crate::vector::{V3, along, dot, length, scaled, sub, unit};

/// `FACE_LEAN` of `MATH.md` 1: a face counts as the one that a contact normal belongs to if it leans
/// from it by less than one degree [PROPOSED, to be settled in Phase 8]. Here as the square of the
/// length between the ends of the two unit vectors, `2 - 2 cos(1 degree)`. It keeps its digits at
/// small angles, where a cosine has none.
const FACE_LEAN: f64 = 3.046_096_872_2e-4;

/// An edge is level if its ends are as high as the highest corner to this share of the size of its
/// shape. That is above what the flat faces of a hull lost by being flat (`faces.rs`).
const LEVEL: f64 = 1.0e-5;

/// An edge that rises by more than this share of its length leads to a higher corner. That is far above
/// rounding, so every such step goes up, and there is a last one.
const RISES: f64 = 1.0e-9;

/// The square of how far a face leans from a direction, as [`FACE_LEAN`] counts it.
#[inline]
pub(super) fn lean(normal: V3, direction: V3) -> f64 {
    let off = sub(normal, direction);
    dot(off, off)
}

/// The face whose normal leans least from `out`, and by how much; `None` if every face leans by
/// `FACE_LEAN` or more. Ties go to the lower number.
pub(super) fn leaning_face(faces: &Faces, out: V3) -> Option<(usize, f64)> {
    let mut best: Option<(usize, f64)> = None;
    let mut least = FACE_LEAN;
    for (f, normal) in faces.normals().iter().enumerate() {
        let lean = lean(*normal, out);
        if lean < least {
            least = lean;
            best = Some((f, lean));
        }
    }
    best
}

/// The face that lies at the other shape (the incident face of `MATH.md` 6.5): from the corner that is
/// farthest along `out` the edge that falls least, and of the two faces at that edge the one that looks
/// more that way. The face that looks most that way of all can be one that does not touch. Ties go to
/// the lower number.
pub(super) fn facing_face(core: &Core, faces: &Faces, out: V3) -> usize {
    let mut heights = [0.0; MAX_HULL_CORNERS];
    for (k, height) in heights
        .iter_mut()
        .enumerate()
        .take(usize::from(core.corner_count()))
    {
        *height = dot(core.corner(k as u8), out);
    }
    let height = |k: u8| heights[usize::from(k)];
    // A corner in the middle of a flat face is on no edge, and is not the one.
    let mut top = (f64::NEG_INFINITY, 0);
    for edge in faces.edges() {
        for end in edge.ends {
            if height(end) > top.0 || height(end) == top.0 && end < top.1 {
                top = (height(end), end);
            }
        }
    }
    let mut top = top.1;
    'at_the_top: loop {
        let mut best = (f64::INFINITY, 0);
        for edge in faces.edges() {
            let other = match edge.ends {
                [p, q] if p == top => q,
                [p, q] if q == top => p,
                _ => continue,
            };
            // Along the edge, and not from the two heights: on an edge that is very short beside the
            // shape the difference of these is rounding.
            let way = sub(core.corner(other), core.corner(top));
            let rise = dot(way, out) / length(way);
            // So the two sides of a plate can be equally high, and the corner on the wrong one.
            if rise > RISES {
                top = other;
                continue 'at_the_top;
            }
            if rise.abs() < best.0 {
                let [f, g] = edge.faces.map(usize::from);
                let looks = |f: usize| dot(faces.normals()[f], out);
                let (low, high) = if f < g { (f, g) } else { (g, f) };
                best = (
                    rise.abs(),
                    if looks(high) > looks(low) { high } else { low },
                );
            }
        }
        return best.1;
    }
}

/// The height along `out` from which on an edge is level.
pub(super) fn level(core: &Core, out: V3, reach: f64) -> f64 {
    dot(core.corner(core.support(out)), out) - LEVEL * reach
}

/// Two segments at their closest.
#[derive(Clone, Copy, Debug)]
pub(super) struct Nearest {
    pub(super) distance: f64,
    pub(super) on_first: V3,
    pub(super) on_second: V3,
}

/// The closest points of two segments, each given by its ends.
pub(super) fn nearest(first: [V3; 2], second: [V3; 2]) -> Nearest {
    let middle = |[p, q]: [V3; 2]| scaled([p[0] + q[0], p[1] + q[1], p[2] + q[2]], 0.5);
    let half = |[p, q]: [V3; 2]| scaled(sub(q, p), 0.5);
    let (m, n) = (middle(first), middle(second));
    let (u, v) = (half(first), half(second));
    // A segment without a length has no direction, and needs none.
    let along_u = unit(u).unwrap_or([0.0, 1.0, 0.0]);
    let along_v = unit(v).unwrap_or([0.0, 1.0, 0.0]);
    let (s, t) = segments(along_u, along_v, sub(n, m), length(u), length(v));
    let (on_first, on_second) = (along(m, along_u, s), along(n, along_v, t));
    Nearest {
        distance: length(sub(on_first, on_second)),
        on_first,
        on_second,
    }
}
