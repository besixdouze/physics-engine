//! The faces and edges of a box or a hull that a contact normal picks out (`docs/spec/MATH.md` 6.4
//! and 6.5). Every direction here is in the frame of the shape and points out of it, towards the
//! other one.

use super::closest::segments;
use super::pair::Core;
use crate::faces::Faces;
use crate::vector::{V3, along, dot, larger, length, scaled, sub, unit};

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

/// Two parts of a direction that differ by less than this share are not told apart by [`box_face`].
const CLEAR: f64 = 1.0e-9;

/// The face of a box that looks most along `out`, from the axis on which `out` is longest. `None` if it is
/// as long on two of them, to rounding.
fn box_face(out: V3) -> Option<usize> {
    let long = out.map(f64::abs);
    let mut axis = 0;
    for k in 1..3 {
        if long[k] > long[axis] {
            axis = k;
        }
    }
    let next = larger(long[(axis + 1) % 3], long[(axis + 2) % 3]);
    (next < long[axis] * (1.0 - CLEAR)).then_some(2 * axis + usize::from(out[axis] < 0.0))
}

/// The face whose normal leans least from `out`, and by how much; `None` if every face leans by
/// `FACE_LEAN` or more. Ties go to the lower number.
pub(super) fn leaning_face(core: &Core, faces: &Faces, out: V3) -> Option<(usize, f64)> {
    if let Core::Box(_) = core {
        // Of a direction that is as long on two axes no face leans by so little.
        let face = box_face(out)?;
        let lean = lean(faces.normals()[face], out);
        return (lean < FACE_LEAN).then_some((face, lean));
    }
    leaning_of_all(faces, out)
}

fn leaning_of_all(faces: &Faces, out: V3) -> Option<(usize, f64)> {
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

/// The highest corner along `out` that is on an edge; of several the one with the lowest index. A corner
/// in the middle of a flat face is on none.
fn top_of_the_edges(core: &Core, faces: &Faces, out: V3) -> u8 {
    let top = core.support(out);
    if faces.edges().iter().any(|edge| edge.ends.contains(&top)) {
        return top;
    }
    let mut best = (f64::NEG_INFINITY, 0);
    for edge in faces.edges() {
        for end in edge.ends {
            let height = dot(core.corner(end), out);
            if height > best.0 || height == best.0 && end < best.1 {
                best = (height, end);
            }
        }
    }
    best.1
}

/// The face that lies at the other shape (the incident face of `MATH.md` 6.5): from the corner that is
/// farthest along `out` the edge that falls least, and of the two faces at that edge the one that looks
/// more that way. The face that looks most that way of all can be one that does not touch. Ties go to
/// the lower number.
pub(super) fn facing_face(core: &Core, faces: &Faces, out: V3) -> usize {
    // On a box the edge that falls least is along another axis than the longest of `out`, and so one of
    // its two faces is the one that looks most that way.
    if let Core::Box(_) = core
        && let Some(face) = box_face(out)
    {
        return face;
    }
    facing_by_the_edges(core, faces, out)
}

fn facing_by_the_edges(core: &Core, faces: &Faces, out: V3) -> usize {
    let mut top = top_of_the_edges(core, faces, out);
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

/// The corners of a shape that are as high along a direction as the highest one, as bits.
#[derive(Clone, Copy, Debug)]
pub(super) struct Level(u64);

impl Level {
    /// `reach` is the size of the shape.
    pub(super) fn new(core: &Core, out: V3, reach: f64) -> Level {
        let height = dot(core.corner(core.support(out)), out) - LEVEL * reach;
        if let Core::Hull(asset) = core {
            return Level(asset.corners_from(out, height));
        }
        let high = |k: u8| u64::from(dot(core.corner(k), out) >= height) << k;
        Level((0..core.corner_count()).map(high).sum())
    }

    /// Whether an edge is level.
    #[inline]
    pub(super) fn holds(&self, ends: [u8; 2]) -> bool {
        self.0 >> ends[0] & self.0 >> ends[1] & 1 == 1
    }
}

/// Two segments at their closest.
#[derive(Clone, Copy, Debug)]
pub(super) struct Nearest {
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
    Nearest {
        on_first: along(m, along_u, s),
        on_second: along(n, along_v, t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faces::BOX_FACES;
    use crate::hull::HullAsset;
    use crate::testing::{Rng, cube};
    use phys_math::Vec3;

    /// The short way for a box gives what the long way for every shape gives, also for a direction with
    /// two or three parts as long as each other, with nothing in some of them, and near one normal.
    #[test]
    fn a_box_has_the_faces_that_asking_all_of_them_gives() {
        let mut rng = Rng(941);
        let (mut leaning, mut unclear) = (0, 0);
        for case in 0..400_000 {
            let long = rng.size(1e-3, 10.0);
            let mut half = [0; 3].map(|_| long * rng.size(1e-6, 1.0));
            if case % 50 == 0 {
                half[rng.below(3)] = rng.size(1e-44, 1e-20);
            }
            let core = Core::Box(half);
            let mut out = rng.unit();
            for k in 0..3 {
                match rng.below(8) {
                    0 => out[k] = 0.0,
                    1 => out[k] *= rng.size(1e-20, 1e-3),
                    2 => {
                        let as_long =
                            out[(k + 1) % 3] * [1.0, 1.0 + rng.range(-1e-8, 1e-8)][rng.below(2)];
                        out[k] = [as_long, -as_long][rng.below(2)];
                    }
                    _ => {}
                }
            }
            let Some(out) = unit(out) else { continue };
            let at = || format!("case {case}: {half:?}, {out:?}");
            let lean = leaning_face(&core, &BOX_FACES, out);
            assert_eq!(lean, leaning_of_all(&BOX_FACES, out), "{}", at());
            leaning += usize::from(lean.is_some());
            let face = facing_face(&core, &BOX_FACES, out);
            assert_eq!(
                face,
                facing_by_the_edges(&core, &BOX_FACES, out),
                "{}",
                at()
            );
            unclear += usize::from(box_face(out).is_none());
        }
        assert!(leaning > 5_000 && unclear > 5_000, "{leaning}, {unclear}");
    }

    /// A corner that stands out of a flat side by less than the face is flat is on no edge, and the
    /// highest one of the others is taken. Level are the corners that are as high as the highest.
    #[test]
    fn the_top_is_the_highest_corner_that_is_on_an_edge() {
        let mut rng = Rng(942);
        let mut on_none = 0;
        for case in 0..2_000 {
            let mut points = if case % 2 == 0 { cube() } else { Vec::new() };
            if case % 2 == 0 {
                points.push([rng.range(-0.5, 0.5), 1.0 + 2e-7, rng.range(-0.5, 0.5)]);
            } else {
                points.extend((0..5 + rng.below(50)).map(|_| rng.unit()));
            }
            let as_it_is = |p: &V3| Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
            let corners: Vec<Vec3> = points.iter().map(as_it_is).collect();
            let asset = HullAsset::build(&corners).expect("a hull");
            let (core, faces) = (Core::Hull(&asset), asset.faces());
            for k in 0..20 {
                let out = if k == 0 { [0.0, 1.0, 0.0] } else { rng.unit() };
                let height = |k: u8| dot(core.corner(k), out);
                let mut best: Option<u8> = None;
                for k in 0..core.corner_count() {
                    let on_an_edge = faces.edges().iter().any(|e| e.ends.contains(&k));
                    if on_an_edge && best.is_none_or(|best| height(k) > height(best)) {
                        best = Some(k);
                    }
                }
                let top = top_of_the_edges(&core, faces, out);
                assert_eq!(Some(top), best, "case {case}: {corners:?}, {out:?}");
                on_none += usize::from(top != core.support(out));

                let highest = height(core.support(out));
                let level = Level::new(&core, out, asset.radius());
                for edge in faces.edges() {
                    let low = |k: u8| height(k) < highest - LEVEL * asset.radius();
                    let want = !edge.ends.into_iter().any(low);
                    assert_eq!(level.holds(edge.ends), want, "case {case}: {out:?}");
                }
            }
        }
        assert!(on_none >= 1_000, "{on_none}");
    }
}
