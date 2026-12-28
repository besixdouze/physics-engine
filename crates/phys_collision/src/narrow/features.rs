//! The faces and edges of a box or a hull that a contact normal picks out (`docs/spec/MATH.md` 6.4
//! and 6.5). Every direction here is in the frame of the shape and points out of it, towards the
//! other one.

use super::closest::segments;
use super::pair::Core;
use crate::faces::Faces;
use crate::hull::MAX_HULL_CORNERS;
use crate::vector::{V3, along, dot, larger, length, scaled, smaller, sub, unit};

/// `FACE_LEAN` of `MATH.md` 1: a face counts as the one that a contact normal belongs to if it leans
/// from it by less than one degree [PROPOSED, to be settled in Phase 8]. Here as the square of the
/// length between the ends of the two unit vectors, `2 - 2 cos(1 degree)`. It keeps its digits at
/// small angles, where a cosine has none.
const FACE_LEAN: f64 = 3.046_096_872_2e-4;

/// An edge is level if its ends are as high as the highest corner to this share of the size of its
/// shape. That is above what the flat faces of a hull lost by being flat (`faces.rs`).
const LEVEL: f64 = 1.0e-5;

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
    let mut best = (f64::INFINITY, 0);
    for edge in faces.edges() {
        let [p, q] = edge.ends;
        if p != top.1 && q != top.1 {
            continue;
        }
        let long = length(sub(core.corner(p), core.corner(q)));
        let fall = (height(p) - height(q)).abs() / long;
        if fall < best.0 {
            let [f, g] = edge.faces.map(usize::from);
            let looks = |f: usize| dot(faces.normals()[f], out);
            let (low, high) = if f < g { (f, g) } else { (g, f) };
            best = (fall, if looks(high) > looks(low) { high } else { low });
        }
    }
    best.1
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

/// The part of a segment that is over a face, seen along `out`: from where to where, as parts of the
/// way from its first end to its second. `None` if no part is. An end that is outside a side by less
/// than `slack` counts as inside.
pub(super) fn over_face(
    core: &Core,
    corners: &[u8],
    out: V3,
    [p, q]: [V3; 2],
    slack: f64,
) -> Option<(f64, f64)> {
    let (mut from, mut to) = (0.0, 1.0);
    for (k, corner) in corners.iter().enumerate() {
        let start = core.corner(*corner);
        let end = core.corner(corners[(k + 1) % corners.len()]);
        // Outwards from the face, square to its side and to `out`. A side with no length seen along
        // `out` bounds nothing.
        let Some(side) = unit(crate::vector::cross(sub(end, start), out)) else {
            continue;
        };
        // Through the corner that is farthest out. Two sides that are nearly in line can lean to each
        // other the wrong way by rounding, and one through its own corners would cut off the others.
        let reach = corners.iter().fold(f64::NEG_INFINITY, |most, c| {
            larger(most, dot(core.corner(*c), side))
        });
        let (at_p, at_q) = (dot(p, side) - reach, dot(q, side) - reach);
        match (at_p <= slack, at_q <= slack) {
            (true, true) => {}
            (false, false) => return None,
            // An end that is on the side is where the segment leaves.
            (true, false) => to = smaller(to, larger(-at_p, 0.0) / (at_q - at_p)),
            (false, true) => from = larger(from, 1.0 - larger(-at_q, 0.0) / (at_p - at_q)),
        }
    }
    (from <= to).then_some((from, to))
}
