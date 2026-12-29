//! The expanding polytope (EPA; `docs/spec/MATH.md` 6.8): the least depth of two polytopes that
//! overlap, and its direction.
//!
//! The cores overlap where the origin is inside the convex body `A - B`, and the least depth is the
//! distance from the origin to the nearest face of that body. The method keeps a polytope of corners
//! of `A - B`, so it is inside it. It takes the face whose plane is nearest to the origin and asks for
//! the corner of `A - B` that is farthest out along its normal. If there is none beyond the plane, the
//! face is a face of `A - B`, and no other one is nearer. Else the corner joins the polytope.
//!
//! **Source:** the documentation of the class `EPAPenetrationDepth` of Jolt Physics (VERIFIED, opened
//! on 2026-12-27): with a new corner "remove all faces that are facing the new point and create new
//! triangles to fill up the hole". (Jolt Physics, github.com/jrouwe/JoltPhysics, copyright 2021 Jorrit
//! Rouwe, MIT licence; VERIFIED on 2026-12-29. The sentence is all that is taken from it.) It names G. van
//! den Bergen, "Proximity Queries and Penetration Depth Computation on 3D Game Objects", GDC 2001, as the
//! origin and says that this step departs from it. The text of 2001 could not be opened: UNVERIFIED.
//! Written here from the mathematics; no code was taken.
//!
//! **What differs here.** The offset of a face from the origin has a sign, so the first tetrahedron
//! need not have the origin in it: a face with the origin outside has the least offset, and the
//! polytope grows that way first. So it does not need what the distance search ended with.
//!
//! **How it ends.** With an answer that was measured again on the two shapes, or with a [`Failed`].
//! Then the caller takes the separating axes, and counts it.

use super::axes::Axis;
use super::pair::{Difference, Pair, TOUCH};
use crate::vector::{AXES, V3, ZERO, cross, dot, larger, length, square_to, sub, unit};
use core::hint::select_unpredictable;

/// The most corners that join the first four.
const EPA_MAX_ITER: usize = 96;

/// The search ends where the next corner is beyond the plane by no more than this share of the size.
const EPA_REL_EPS: f64 = 1.0e-11;

/// The depth measured on the two shapes has to be the depth of the face, to this share of the size, or
/// the face has to be thinner than that. Rounding tips the plane of a face the more the thinner it is, so
/// it can do no more than some 5e-8 to both of them at once. Where a surface was broken both were at
/// least 2e-4, in 660,000 hard pairs (NOTES.md of Phase 6). And an `f32` of that size has steps of 1.2e-7.
const EPA_CHECK: f64 = 1.0e-7;

/// A triangle whose height is less than this share of the size has no normal worth the name.
const FLAT: f64 = 1.0e-10;

const MAX_POINTS: usize = 4 + EPA_MAX_ITER;
const MAX_FACES: usize = faces_over(MAX_POINTS);

/// Enough for nearly every pair of a box and a small hull. A small buffer is quicker to make than to use;
/// where it is full, the search starts again with the large one and gives what it would have given.
const FEW_POINTS: usize = 20;
const FEW_FACES: usize = faces_over(FEW_POINTS);

/// Euler's formula for triangles. Each new corner adds two.
const fn faces_over(points: usize) -> usize {
    2 * points - 4
}

/// Why there is no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Failed {
    /// `A - B` is so flat that no four corners make a tetrahedron.
    NoTetrahedron,
    /// [`EPA_MAX_ITER`] corners did not do.
    AtTheLimit,
    /// The depth measured on the shapes is another one than that of the face, or the surface is no longer
    /// closed: a plane was made of rounding.
    Check,
}

#[derive(Clone, Copy, Debug)]
struct Face {
    /// Counter-clockwise, seen from outside.
    corners: [u8; 3],
    /// The face across the side from corner `k` to the next one.
    beside: [u8; 3],
    /// Outward, unit length.
    normal: V3,
}

struct Polytope<const POINTS: usize, const FACES: usize> {
    points: [Difference; POINTS],
    point_count: usize,
    faces: [Face; FACES],
    /// The plane of a face is `normal . x = offset`. Below zero: the origin is outside.
    offsets: [f64; FACES],
    face_count: usize,
    size: f64,
}

/// A side of the hole that a new corner makes: its two corners, and the face behind it.
#[derive(Clone, Copy)]
struct Side {
    to: u8,
    behind: u8,
}

const NONE: u8 = u8::MAX;

/// The least depth of the cores of a pair, or why it could not be found this way. Nothing is
/// allocated.
pub(super) fn expand(pair: &Pair) -> Result<Axis, Failed> {
    let first = tetrahedron(pair).ok_or(Failed::NoTetrahedron)?;
    grow::<FEW_POINTS, FEW_FACES>(pair, first)
        .or_else(|| grow::<MAX_POINTS, MAX_FACES>(pair, first))
        .unwrap_or(Err(Failed::AtTheLimit))
}

/// The search from these four corners on. `None` if there is no room for one more.
fn grow<const POINTS: usize, const FACES: usize>(
    pair: &Pair,
    first: [Difference; 4],
) -> Option<Result<Axis, Failed>> {
    let Some(mut polytope) = Polytope::<POINTS, FACES>::new(first, pair.size) else {
        return Some(Err(Failed::NoTetrahedron));
    };
    // Of all directions so far the one with the least depth, measured on the two shapes. No direction
    // has less than the least depth there is, so this is never too little.
    let mut least: Option<Axis> = None;
    for _ in 0..EPA_MAX_ITER {
        let nearest = polytope.nearest();
        let (normal, offset) = (polytope.faces[nearest].normal, polytope.offsets[nearest]);
        let corner = pair.support(normal);
        let depth = dot(corner.w, normal);
        let best = match least {
            Some(before) if before.depth < depth => before,
            _ => Axis { normal, depth },
        };
        // And the origin is at least as deep in the polytope as its nearest face is far away.
        if best.depth - offset <= EPA_REL_EPS * pair.size {
            return Some(Ok(best));
        }
        least = Some(best);
        if !polytope.has(&corner) {
            if polytope.point_count == POINTS {
                return None;
            }
            if polytope.take_in(nearest, corner).is_none() {
                return Some(Err(Failed::Check));
            }
            continue;
        }
        // A corner that the polytope has already cannot be beyond a face of it. The plane of this face
        // is made of rounding. If the face is a sliver, that does not matter: the faces beside it are as
        // near as it is, to its thickness, and it can be passed over. Else the surface is broken.
        let room = EPA_CHECK * pair.size;
        if depth - offset > room && polytope.thickness(nearest) > room {
            return Some(Err(Failed::Check));
        }
        polytope.offsets[nearest] = depth;
    }
    Some(Err(Failed::AtTheLimit))
}

/// Four corners of `A - B`: the two ends of the axis on which it is widest, the one farthest from the
/// line through them, and the one farthest from the plane through these three. The first three are
/// counter-clockwise from the side where the fourth is not. `None` if it has no such four.
fn tetrahedron(pair: &Pair) -> Option<[Difference; 4]> {
    let flat = FLAT * pair.size;
    let mut widest = (0.0, None);
    for axis in AXES {
        let ends = pair.ends(axis);
        let width = dot(axis, sub(ends[0].w, ends[1].w));
        if width > widest.0 {
            widest = (width, Some(ends));
        }
    }
    let [p, q] = widest.1?;
    let line = unit(sub(q.w, p.w))?;
    // Two directions square to the line and to each other, both ways. A corner is at most 45 degrees off
    // one of them, so none is farther than 1.5 times the farthest of these four.
    let side = square_to(line)?;
    let other = cross(line, side);
    let mut farthest = (flat, None);
    for corner in [side, other].into_iter().flat_map(|d| pair.ends(d)) {
        let far = length(cross(line, sub(corner.w, p.w)));
        if far > farthest.0 {
            farthest = (far, Some(corner));
        }
    }
    let r = farthest.1?;
    let up = unit(cross(sub(q.w, p.w), sub(r.w, p.w)))?;
    let [above, below] = pair.ends(up);
    let height = |c: &Difference| dot(up, sub(c.w, p.w));
    let s = if height(&above) >= -height(&below) {
        above
    } else {
        below
    };
    if height(&s).abs() <= flat {
        return None;
    }
    Some(if height(&s) > 0.0 {
        [p, r, q, s]
    } else {
        [p, q, r, s]
    })
}

impl<const POINTS: usize, const FACES: usize> Polytope<POINTS, FACES> {
    /// The tetrahedron of these four. `None` if one of its faces has no normal.
    fn new(first: [Difference; 4], size: f64) -> Option<Polytope<POINTS, FACES>> {
        let blank = Face {
            corners: [0; 3],
            beside: [0; 3],
            normal: ZERO,
        };
        let nowhere = Difference {
            w: ZERO,
            a: 0,
            b: 0,
        };
        let mut polytope = Polytope {
            points: [nowhere; POINTS],
            point_count: 4,
            faces: [blank; FACES],
            offsets: [0.0; FACES],
            face_count: 4,
            size,
        };
        polytope.points[..4].copy_from_slice(&first);
        for (index, (corners, beside)) in [
            ([0, 1, 2], [1, 2, 3]),
            ([1, 0, 3], [0, 3, 2]),
            ([2, 1, 3], [0, 1, 3]),
            ([0, 2, 3], [0, 2, 1]),
        ]
        .into_iter()
        .enumerate()
        {
            polytope.set_face(index, corners, beside)?;
        }
        Some(polytope)
    }

    /// `None` if the three corners have no normal.
    fn set_face(&mut self, index: usize, corners: [u8; 3], beside: [u8; 3]) -> Option<()> {
        let [a, b, c] = corners.map(|k| self.points[usize::from(k)].w);
        let normal = unit(cross(sub(b, a), sub(c, a)))?;
        self.faces[index] = Face {
            corners,
            beside,
            normal,
        };
        self.offsets[index] = dot(normal, a);
        Some(())
    }

    fn has(&self, corner: &Difference) -> bool {
        let near = TOUCH * self.size;
        self.points[..self.point_count].iter().any(|p| {
            let way = sub(p.w, corner.w);
            p.a == corner.a && p.b == corner.b || dot(way, way) <= near * near
        })
    }

    /// The face with the least offset; of several the lowest number.
    fn nearest(&self) -> usize {
        let (mut nearest, mut least) = (0, f64::INFINITY);
        for (index, offset) in self.offsets[..self.face_count].iter().enumerate() {
            let nearer = *offset < least;
            least = if nearer { *offset } else { least };
            nearest = select_unpredictable(nearer, index, nearest);
        }
        nearest
    }

    /// The least height of the triangle.
    fn thickness(&self, face: usize) -> f64 {
        let [a, b, c] = self.faces[face]
            .corners
            .map(|k| self.points[usize::from(k)].w);
        let longest = larger(
            length(sub(b, a)),
            larger(length(sub(c, b)), length(sub(a, c))),
        );
        length(cross(sub(b, a), sub(c, a))) / longest
    }

    /// Takes a corner in that is beyond face `from`: the faces that it sees go, and the hole is
    /// closed with faces to it. `None` if the hole has no simple rim. There has to be room for it.
    fn take_in(&mut self, from: usize, corner: Difference) -> Option<()> {
        // The faces it sees, from neighbour to neighbour.
        let mut seen = [false; FACES];
        let mut list = [0u8; FACES];
        seen[from] = true;
        list[0] = from as u8;
        let mut count = 1;
        let mut next = 0;
        while next < count {
            let face = self.faces[usize::from(list[next])];
            next += 1;
            for (k, behind) in face.beside.into_iter().enumerate() {
                let index = usize::from(behind);
                if seen[index] {
                    continue;
                }
                let height = dot(self.faces[index].normal, corner.w) - self.offsets[index];
                let sees = height > TOUCH * self.size;
                // A side that points at the corner makes no triangle with it. The face behind it has
                // the corner in its plane then, so it goes too, and its other sides are taken.
                let ends = [face.corners[k], face.corners[(k + 1) % 3]];
                if sees || self.points_at(ends, corner.w) {
                    seen[index] = true;
                    list[count] = behind;
                    count += 1;
                }
            }
        }
        // The rim of the hole: from each corner on it to the next.
        let mut rim = [Side {
            to: NONE,
            behind: NONE,
        }; POINTS];
        let (mut sides, mut start) = (0, 0);
        for &index in &list[..count] {
            let face = self.faces[usize::from(index)];
            for (k, behind) in face.beside.into_iter().enumerate() {
                if seen[usize::from(behind)] {
                    continue;
                }
                let side = &mut rim[usize::from(face.corners[k])];
                if side.to != NONE {
                    return None;
                }
                *side = Side {
                    to: face.corners[(k + 1) % 3],
                    behind,
                };
                start = face.corners[k];
                sides += 1;
            }
        }
        // One round of the rim has two sides more than the hole had triangles.
        if sides != count + 2 {
            return None;
        }
        let added = self.point_count as u8;
        self.points[self.point_count] = corner;
        self.point_count += 1;
        // The new faces take the numbers of the old ones, and the two next ones.
        let first_free = self.face_count;
        let number = |k: usize| {
            if k < count {
                list[k]
            } else {
                (first_free + k - count) as u8
            }
        };
        self.face_count += 2;
        let mut at = start;
        for k in 0..sides {
            let Side { to, behind } = rim[usize::from(at)];
            if to == NONE || (to == start) != (k + 1 == sides) {
                return None;
            }
            let after = number((k + 1) % sides);
            let before = number((k + sides - 1) % sides);
            let own = number(k);
            self.set_face(own.into(), [at, to, added], [behind, after, before])?;
            let there = &mut self.faces[usize::from(behind)];
            let side = there.corners.iter().position(|c| *c == to)?;
            there.beside[side] = own;
            at = to;
        }
        Some(())
    }

    /// Whether the line through two corners goes by a point so near that the three make no triangle.
    fn points_at(&self, ends: [u8; 2], point: V3) -> bool {
        let [p, q] = ends.map(|k| self.points[usize::from(k)].w);
        let way = sub(q, p);
        let area = cross(way, sub(point, p));
        let flat = FLAT * self.size;
        dot(area, area) <= flat * flat * dot(way, way)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bounds::Frame;
    use crate::hull::HullAsset;
    use crate::narrow::axes::polytopes;
    use crate::narrow::closest::{Ended, closest};
    use crate::narrow::oracle::{least_overlap, pair};
    use crate::narrow::{LimitHits, Posed, penetration};
    use crate::shape::Geometry;
    use crate::testing::{Rng, Two};
    use crate::vector::{add, scaled, smaller, wide};
    use phys_math::{Quat, Vec3};

    /// What makes a pair hard for the expanding polytope.
    const HARD: [&str; 7] = [
        "plain",
        "side by side",
        "needles and plates",
        "a thousand to one",
        "at one place",
        "just touching",
        "side by side, turned by next to nothing",
    ];

    /// Two polytopes that overlap, or touch to rounding.
    fn hard_pair(rng: &mut Rng, kinds: [usize; 2], hard: usize) -> Two {
        let sizes = match hard {
            3 => [rng.size(0.005, 0.05), rng.size(0.5, 5.0)],
            _ => [rng.size(0.05, 5.0), rng.size(0.05, 5.0)],
        };
        let sizes = if rng.below(2) == 0 {
            sizes
        } else {
            [sizes[1], sizes[0]]
        };
        let thin = [0.5, 0.5, 0.02, 0.5, 0.2, 0.3, 0.5][hard];
        let mut two = rng.two(kinds, sizes, thin, ZERO);
        let small = smaller(sizes[0], sizes[1]);
        if hard == 1 || hard == 4 && rng.below(2) == 0 {
            two.b.frame.rows = two.a.frame.rows;
        }
        if hard == 6 {
            let turn = rng.size(1e-16, 1e-4);
            let [x, y, z] = rng.unit().map(|x| (x * turn) as f32);
            two.a.frame = Frame::new(Vec3::ZERO, Quat::IDENTITY);
            two.b.frame = Frame::new(Vec3::ZERO, Quat { x, y, z, w: 1.0 });
            if kinds == [3, 3] && rng.below(2) == 0 {
                two.b.geometry = two.a.geometry;
            }
        }
        let way = match hard {
            4 => ZERO,
            _ => {
                // Out along a direction, and back in by the depth.
                let faces = pair(&two).a.core.faces().expect("a polytope").normals();
                let n = if hard == 1 || hard == 6 || rng.below(2) == 0 {
                    faces[rng.below(faces.len())]
                } else {
                    rng.unit()
                };
                let depth = match hard {
                    5 => rng.range(0.0, 1e-7),
                    _ => small * rng.size(1e-6, 1.0),
                };
                let side = scaled(cross(n, rng.unit()), small * rng.range(0.0, 0.2));
                add(scaled(n, pair(&two).overlap(n) - depth), side)
            }
        };
        two.b.frame.origin = two.a.frame.turn(way);
        two
    }

    /// 10,000 pairs that overlap, of these two kinds: the depth is that of every separating axis. In
    /// four parts side by side, each with its own seed: the axes of 64 corners take their time.
    fn against_the_separating_axes(kinds: [usize; 2], seed: u64) {
        let failed: usize = std::thread::scope(|scope| {
            let parts = [0, 1, 2, 3].map(|part| {
                scope.spawn(move || part_against_the_separating_axes(kinds, 10 * seed + part))
            });
            parts
                .map(|part| part.join().expect("no panic"))
                .iter()
                .sum()
        });
        // The fall back is for the pairs that nobody builds. It is not the way for these.
        assert!(failed <= 10, "{failed} without an answer");
    }

    /// 2,500 of them. Gives the number that had no answer.
    fn part_against_the_separating_axes(kinds: [usize; 2], seed: u64) -> usize {
        let mut rng = Rng(seed);
        let (mut overlapping, mut case) = (0, 0);
        let mut failed = [0; HARD.len()];
        let mut worst = [0.0, 0.0];
        while overlapping < 2_500 {
            case += 1;
            let hard = case % HARD.len();
            let two = hard_pair(&mut rng, kinds, hard);
            let pair = pair(&two);
            // The axes take long, and most of the time only say that this pair is apart.
            if closest(&pair, &mut LimitHits::default()).ended == Ended::Apart {
                continue;
            }
            let faces = [&pair.a.core, &pair.b.core].map(|c| c.faces().expect("a polytope"));
            let want = polytopes(&pair, faces[0], faces[1]).least().depth;
            overlapping += 1;
            match expand(&pair) {
                Ok(Axis { normal, depth }) => {
                    let at = format!("case {case}, {}: {depth}, not {want}", HARD[hard]);
                    // Never more than the least one; and less by what the flat faces of `faces.rs`
                    // lost of the corners.
                    let off = (depth - want) / pair.size;
                    assert!(-1e-6 < off && off < 2.0 * EPA_REL_EPS, "{at}\n{pair:?}");
                    assert!((length(normal) - 1.0).abs() < 1e-14, "{at}");
                    let again = pair.overlap(normal);
                    assert!((again - depth).abs() <= 1e-14 * pair.size, "{at}, {again}");
                    worst = [smaller(worst[0], off), larger(worst[1], off)];
                }
                Err(_) => failed[hard] += 1,
            }
        }
        println!("{kinds:?}: off by {worst:?} of the size; no answer: {HARD:?} {failed:?}");
        failed.iter().sum()
    }

    #[test]
    fn two_hulls_against_the_separating_axes() {
        against_the_separating_axes([3, 3], 631);
    }

    #[test]
    fn a_box_and_a_hull_against_the_separating_axes() {
        against_the_separating_axes([2, 3], 632);
    }

    #[test]
    fn a_hull_and_a_box_against_the_separating_axes() {
        against_the_separating_axes([3, 2], 633);
    }

    /// Two hulls that are placed exactly.
    fn exactly(corners: [&[[f32; 3]]; 2], turn: [f32; 4], origin: V3) -> Two {
        let frame = |[x, y, z, w]: [f32; 4], origin: V3| {
            let mut frame = Frame::new(Vec3::ZERO, Quat { x, y, z, w });
            frame.origin = origin;
            frame
        };
        let hulls = corners.map(|corners| {
            let points: Vec<Vec3> = corners
                .iter()
                .map(|p| Vec3::new(p[0], p[1], p[2]))
                .collect();
            HullAsset::build(&points).expect("a hull")
        });
        let posed = |slot: u32, frame: Frame| Posed {
            geometry: Geometry::Hull { slot },
            frame,
        };
        Two {
            a: posed(0, frame([0.0, 0.0, 0.0, 1.0], ZERO)),
            b: posed(1, frame(turn, origin)),
            hulls: hulls.into(),
        }
    }

    /// The pair fails here in this way; the caller gets the answer all the same, and one more in the
    /// count, from `penetration` and nothing else changed.
    fn falls_back(two: &Two, why: Failed, depth: f64, room: f64) {
        assert_eq!(expand(&pair(two)), Err(why));
        let before = LimitHits {
            distance: 3,
            cast: 5,
            fallback: 7,
            bad_input: 11,
        };
        let mut hits = before;
        let found = penetration(&two.a, &two.b, &two.hulls, &mut hits);
        let found = found
            .expect("the numbers are numbers")
            .expect("they overlap");
        let want = LimitHits {
            fallback: 8,
            ..before
        };
        assert_eq!(hits, want, "{why:?}");
        assert!(!found.limit_hit, "the answer is not worse");
        assert!(
            (f64::from(found.depth) - depth).abs() <= room,
            "{why:?}: {found:?}, not {depth}"
        );
        // The first shape is not turned, so its axes are those of the world.
        let along = pair(two).overlap(wide(found.normal));
        assert!(
            (along - depth).abs() <= room,
            "{why:?}: {along} along {found:?}"
        );
    }

    /// Two plates of 2 by 2 metres, 2e-12 thick, the one turned on the other and higher by a quarter
    /// of that. The way out is up: by the two halves less the height, 1.5e-12.
    #[test]
    fn no_tetrahedron_falls_back_and_is_counted() {
        let t = 1.0e-12f32;
        let plate: Vec<[f32; 3]> = (0..8)
            .map(|k| {
                let side = |bit: i32| if k >> bit & 1 == 1 { 1.0 } else { -1.0 };
                [side(0), side(1) * t, side(2)]
            })
            .collect();
        let half = f64::from(t);
        let two = exactly(
            [&plate, &plate],
            [0.0, 0.3, 0.0, 1.0],
            [0.1, 0.5 * half, 0.2],
        );
        falls_back(&two, Failed::NoTetrahedron, 1.5 * half, 1e-6 * half);
        let mut hits = LimitHits::default();
        let found = penetration(&two.a, &two.b, &two.hulls, &mut hits);
        let found = found.expect("numbers").expect("they overlap");
        assert_eq!(found.normal, Vec3::new(0.0, 1.0, 0.0));
    }

    /// Two balls of 64 corners with one centre: some hundred faces of `A - B` are nearly equally far
    /// out, and each has to be looked at.
    #[test]
    fn the_limit_falls_back_and_is_counted() {
        let ball: Vec<[f32; 3]> = (0..64)
            .map(|k| {
                let y = 1.0 - (2.0 * f64::from(k) + 1.0) / 64.0;
                let (sin, cos) = phys_math::det::sin_cos(2.4 * k as f32);
                let r = (1.0 - y * y).sqrt();
                [r * f64::from(cos), y, r * f64::from(sin)].map(|x| x as f32)
            })
            .collect();
        let two = exactly([&ball, &ball], [0.3, -0.5, 0.2, 0.7], ZERO);
        let depth = least_overlap(&pair(&two));
        falls_back(&two, Failed::AtTheLimit, depth, 1e-6);
    }

    /// A small plate at an edge of a large box, two of their edges parallel to rounding: on the way there
    /// is a sliver whose plane is 2e-9 of the size too near. It is passed over, and the depth is that of the
    /// face beside it. The search gave up here and fell back (seed 1 of `p06_casts`, Phase 6 build run).
    #[test]
    fn a_sliver_is_passed_over() {
        let half = [
            [-0.007307847, 0.010834411, 0.0076526925],
            [0.0054471893, 0.00048821478, -0.0141224135],
            [-0.0025967387, 0.010555345, 0.0105448775],
            [0.010158298, 0.00020914846, -0.0112302285f32],
        ];
        let corners: Vec<Vec3> = half
            .iter()
            .flat_map(|p| [1.0, -1.0].map(|s| Vec3::new(s * p[0], s * p[1], s * p[2])))
            .collect();
        let place = |[px, py, pz]: [f32; 3], [x, y, z, w]: [f32; 4]| {
            Frame::new(Vec3::new(px, py, pz), Quat { x, y, z, w })
        };
        let two = Two {
            a: Posed {
                geometry: Geometry::Hull { slot: 0 },
                frame: place(
                    [0.48823333, 0.050512098, -0.86447376],
                    [-0.73228854, -0.63353115, 0.09105623, 0.23259512],
                ),
            },
            b: Posed {
                geometry: Geometry::Box {
                    half_extents: Vec3::new(2.5, 0.88235027, 0.84111905),
                },
                frame: place(
                    [-0.21413285, -0.74093837, -0.13963789],
                    [0.7347172, 0.14365645, 0.6589264, 0.07327721],
                ),
            },
            hulls: vec![HullAsset::build(&corners).expect("a hull")],
        };
        let pair = pair(&two);
        let found = expand(&pair).expect("an answer");
        let want = least_overlap(&pair);
        let off = (found.depth - want) / pair.size;
        assert!(
            off.abs() < 2.0 * EPA_REL_EPS,
            "{off}: {found:?}, not {want}"
        );
    }

    /// A body and its copy, turned by 2e-11: their edges are parallel but for rounding, and `A - B` has
    /// slivers that are too thin for a plane. Found by trying a million such pairs of bodies with their
    /// corners on a grid, turned by 1e-5 to 1e-16. Of these 6 in 10,000 fail.
    #[test]
    fn a_failed_check_falls_back_and_is_counted() {
        let body = [
            [0.75, -0.75, -0.75],
            [-0.25, -0.75, 0.75],
            [-0.75, 0.75, 0.75],
            [-0.75, -0.75, -0.75],
            [-0.75, 0.75, -0.75],
            [0.75, 0.75, 0.75],
        ];
        let two = exactly(
            [&body, &body],
            [-3.8689794e-12, 2.700179e-12, 8.8170304e-12, 1.0],
            [
                0.07209415066453484,
                0.06357805199527736,
                0.02024101164785109,
            ],
        );
        let depth = least_overlap(&pair(&two));
        falls_back(&two, Failed::Check, depth, 1e-6);
    }
}
