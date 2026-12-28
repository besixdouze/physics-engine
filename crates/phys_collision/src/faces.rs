//! The flat faces and the edges of a box or a hull, which the separating axes and the clipping of
//! faces need (`docs/spec/MATH.md` 6.4 and 6.5; `docs/phases/phase-06/PLAN.md` 4.2).
//!
//! A hull asset stores triangles. A flat side with more than three corners is several of them, and
//! their planes differ by what the rounding of the corners to `f32` did. Here they become one face
//! with one plane. The corners stay as they are: nothing is moved, and no corner is left out of
//! the shape.
//!
//! **How the triangles are gathered** ([`Faces::of_hull`]):
//! 1. A face starts with the largest triangle that is in no face yet, so its first plane is a good
//!    one. Equal areas go to the lower index.
//! 2. A neighbour of the face joins it if the far corner of **either** of the two triangles lies in
//!    the plane of the other, to [`FLAT`] of the size. Not of both: the plane of a sliver is made of
//!    rounding, and its neighbour's is not.
//! 3. And if its far corner lies in the plane of the whole face so far, to [`FLAT_FACE`]. Without
//!    this a sliver that lies along an edge would join the two sides of that edge into one face.
//! 4. The plane of a face is square to the sum of its triangles' normals, each as long as its
//!    triangle is large (Newell's normal), and it goes through the corner of the hull that is
//!    farthest out. So no corner is outside any plane.
//!
//! A hull that is thinner than these tolerances can lose its narrow sides that way, and then its
//! faces are no closed surface. That is looked for ([`Faces::is_closed`]), and such a hull is
//! gathered once more, now without the triangles that look another way than the face. If that is no
//! closed surface either, because rounding has bent the narrow sides, it keeps its triangles.

use crate::hull::{MAX_HULL_CORNERS, MAX_HULL_TRIANGLES};
use crate::vector::{AXES, V3, ZERO, add, cross, dot, larger, length, sub, unit, wide};
use phys_math::Vec3;

/// The most edges of a polytope with [`MAX_HULL_CORNERS`] corners: `3 V - 6`, if every face is a
/// triangle (Euler's formula).
pub(crate) const MAX_EDGES: usize = 3 * MAX_HULL_CORNERS - 6;

/// The sides of all faces together: each edge is a side of two.
const MAX_SIDES: usize = 2 * MAX_EDGES;

/// A corner this near to a plane lies in it, as a share of the hull's size. The corners are
/// rounded to `f32`, each to at most 6e-8 of the size on each axis.
const FLAT: f64 = 4.0e-7;

/// The same for the plane of a face that is still growing. That plane is less sure than the one of a
/// finished face, and [`FLAT`] has already been asked for between neighbours.
const FLAT_FACE: f64 = 10.0 * FLAT;

/// "In no face" and "not set".
const NONE: u8 = u8::MAX;

/// An edge: two corners, and the two faces that meet there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Edge {
    /// The lower corner index first.
    pub(crate) ends: [u8; 2],
    /// The face that has this edge from the first corner to the second as one of its sides (they go
    /// round counter-clockwise, seen from outside), then the one that has it the other way.
    pub(crate) faces: [u8; 2],
}

/// The faces and edges of a polytope with at most 64 corners.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Faces {
    normals: [V3; MAX_HULL_TRIANGLES],
    /// The corners of face `f` are `sides[starts[f]..starts[f + 1]]`.
    starts: [u16; MAX_HULL_TRIANGLES + 1],
    sides: [u8; MAX_SIDES],
    edges: [Edge; MAX_EDGES],
    face_count: u8,
    edge_count: u8,
}

/// The six faces and twelve edges of every box. Corner `k` is on the upper side of axis `i` if bit
/// `i` of `k` is set. The faces are `+x, -x, +y, -y, +z, -z`.
pub(crate) static BOX_FACES: Faces = Faces::of_box();

impl Faces {
    const EMPTY: Faces = Faces {
        normals: [ZERO; MAX_HULL_TRIANGLES],
        starts: [0; MAX_HULL_TRIANGLES + 1],
        sides: [0; MAX_SIDES],
        edges: [Edge {
            ends: [0; 2],
            faces: [0; 2],
        }; MAX_EDGES],
        face_count: 0,
        edge_count: 0,
    };

    /// The outward unit normals of the faces.
    #[inline]
    pub(crate) fn normals(&self) -> &[V3] {
        &self.normals[..usize::from(self.face_count)]
    }

    /// The corners of a face, counter-clockwise seen from outside. The first is the lowest index.
    #[inline]
    pub(crate) fn sides(&self, face: usize) -> &[u8] {
        &self.sides[usize::from(self.starts[face])..usize::from(self.starts[face + 1])]
    }

    #[inline]
    pub(crate) fn edges(&self) -> &[Edge] {
        &self.edges[..usize::from(self.edge_count)]
    }

    const fn of_box() -> Faces {
        const SIDES: [[u8; 4]; 6] = [
            [1, 3, 7, 5],
            [0, 4, 6, 2],
            [2, 6, 7, 3],
            [0, 1, 5, 4],
            [4, 5, 7, 6],
            [0, 2, 3, 1],
        ];
        let mut faces = Faces::EMPTY;
        let mut f = 0;
        while f < 6 {
            faces.normals[f][f / 2] = if f % 2 == 0 { 1.0 } else { -1.0 };
            let mut k = 0;
            while k < 4 {
                faces.sides[4 * f + k] = SIDES[f][k];
                k += 1;
            }
            faces.starts[f + 1] = 4 * (f as u16 + 1);
            f += 1;
        }
        faces.face_count = 6;
        // Every side that goes from the lower corner to the higher one is an edge; the face that
        // has it the other way is looked for.
        let mut f = 0;
        while f < 6 {
            let mut k = 0;
            while k < 4 {
                let ends = [SIDES[f][k], SIDES[f][(k + 1) % 4]];
                if ends[0] < ends[1] {
                    let mut other = 0;
                    let mut found = 0;
                    while other < 6 {
                        let mut j = 0;
                        while j < 4 {
                            if SIDES[other][j] == ends[1] && SIDES[other][(j + 1) % 4] == ends[0] {
                                found = other;
                            }
                            j += 1;
                        }
                        other += 1;
                    }
                    faces.edges[faces.edge_count as usize] = Edge {
                        ends,
                        faces: [f as u8, found as u8],
                    };
                    faces.edge_count += 1;
                }
                k += 1;
            }
            f += 1;
        }
        faces
    }

    /// The faces of a closed convex surface of triangles, by the rules at the top of this file.
    /// Nothing is allocated.
    pub(crate) fn of_hull(corners: &[Vec3], triangles: &[[u8; 3]]) -> Faces {
        let surface = Triangles::new(corners, triangles);
        let mut face_of = [NONE; MAX_HULL_TRIANGLES];
        for one_way in [false, true] {
            face_of = [NONE; MAX_HULL_TRIANGLES];
            let count = surface.gather(&mut face_of, one_way);
            if let Some(faces) = surface.outline(&face_of, count)
                && faces.is_closed()
            {
                return faces;
            }
        }
        for (index, face) in face_of.iter_mut().enumerate().take(triangles.len()) {
            *face = index as u8;
        }
        // The triangles are a closed surface (`hull.rs`), so they have an outline each.
        surface
            .outline(&face_of, triangles.len())
            .unwrap_or(Faces::EMPTY)
    }

    /// Whether the faces are the surface of one body: at least four of them, each with at least
    /// three corners; every edge between two different ones; and Euler's formula for the corners
    /// that are in use.
    fn is_closed(&self) -> bool {
        let count = usize::from(self.face_count);
        let mut used = [false; MAX_HULL_CORNERS];
        let mut corners = 0;
        for face in 0..count {
            if self.sides(face).len() < 3 {
                return false;
            }
            for &corner in self.sides(face) {
                corners += usize::from(!used[usize::from(corner)]);
                used[usize::from(corner)] = true;
            }
        }
        let sides = usize::from(self.starts[count]);
        count >= 4
            && self.edges().iter().all(|e| e.faces[0] != e.faces[1])
            && sides == 2 * self.edges().len()
            && corners + count == self.edges().len() + 2
    }
}

/// A closed surface of triangles, while it is worked on.
struct Triangles<'a> {
    corners: &'a [Vec3],
    triangles: &'a [[u8; 3]],
    /// `(b - a) x (c - a)`: outwards, and as long as twice the area.
    normals: [V3; MAX_HULL_TRIANGLES],
    /// The triangle that has the side from the first corner to the second.
    beside: [[u8; MAX_HULL_CORNERS]; MAX_HULL_CORNERS],
    /// The largest distance of a corner from the origin of the hull: the rounding of a corner to
    /// `f32` goes by that.
    size: f64,
}

/// A plane through a point, with a normal of any length.
#[derive(Clone, Copy)]
struct Plane {
    normal: V3,
    through: V3,
}

impl Plane {
    fn holds(&self, p: V3, tolerance: f64) -> bool {
        let height = dot(self.normal, sub(p, self.through)).abs();
        // A normal of length zero is no plane, and holds nothing.
        height <= tolerance * length(self.normal) && dot(self.normal, self.normal) > 0.0
    }
}

/// Whether two normals of any length are 60 degrees apart or more.
fn looks_away(a: V3, b: V3) -> bool {
    let along = dot(a, b);
    along <= 0.0 || along * along < 0.25 * dot(a, a) * dot(b, b)
}

impl<'a> Triangles<'a> {
    fn new(corners: &'a [Vec3], triangles: &'a [[u8; 3]]) -> Triangles<'a> {
        let mut normals = [ZERO; MAX_HULL_TRIANGLES];
        let mut beside = [[NONE; MAX_HULL_CORNERS]; MAX_HULL_CORNERS];
        for (index, triangle) in triangles.iter().enumerate() {
            let [a, b, c] = triangle.map(|k| wide(corners[usize::from(k)]));
            normals[index] = cross(sub(b, a), sub(c, a));
            for k in 0..3 {
                let (from, to) = (triangle[k], triangle[(k + 1) % 3]);
                beside[usize::from(from)][usize::from(to)] = index as u8;
            }
        }
        let size = corners
            .iter()
            .fold(0.0, |size, p| larger(size, length(wide(*p))));
        Triangles {
            corners,
            triangles,
            normals,
            beside,
            size,
        }
    }

    fn corner(&self, index: u8) -> V3 {
        wide(self.corners[usize::from(index)])
    }

    fn plane(&self, triangle: usize) -> Plane {
        Plane {
            normal: self.normals[triangle],
            through: self.corner(self.triangles[triangle][0]),
        }
    }

    /// Puts every triangle into a face and gives the number of faces (rules 1 to 3). `one_way`: a
    /// triangle that looks another way than the face does not join it.
    fn gather(&self, face_of: &mut [u8; MAX_HULL_TRIANGLES], one_way: bool) -> usize {
        let mut count = 0;
        loop {
            let mut first: Option<(f64, usize)> = None;
            for (index, normal) in self.normals.iter().enumerate().take(self.triangles.len()) {
                let area2 = dot(*normal, *normal);
                if face_of[index] == NONE && first.is_none_or(|(most, _)| area2 > most) {
                    first = Some((area2, index));
                }
            }
            let Some((_, first)) = first else {
                return count;
            };
            face_of[first] = count as u8;
            let mut plane = self.plane(first);
            // Until a whole round over the triangles adds none.
            let mut grown = true;
            while grown {
                grown = false;
                for index in 0..self.triangles.len() {
                    if face_of[index] == NONE
                        && !(one_way && looks_away(self.normals[index], plane.normal))
                        && self.joins(index, count as u8, face_of, &plane)
                    {
                        face_of[index] = count as u8;
                        plane.normal = add(plane.normal, self.normals[index]);
                        grown = true;
                    }
                }
            }
            count += 1;
        }
    }

    /// Whether a triangle joins a face that it shares a side with.
    fn joins(&self, index: usize, face: u8, face_of: &[u8], plane: &Plane) -> bool {
        let triangle = self.triangles[index];
        for k in 0..3 {
            let (from, to, far) = (triangle[k], triangle[(k + 1) % 3], triangle[(k + 2) % 3]);
            let other = usize::from(self.beside[usize::from(to)][usize::from(from)]);
            if face_of[other] != face {
                continue;
            }
            let theirs = self.triangles[other];
            let their_far = theirs
                .into_iter()
                .find(|c| *c != from && *c != to)
                .unwrap_or(far);
            let (far, their_far) = (self.corner(far), self.corner(their_far));
            let flat = self.plane(other).holds(far, FLAT * self.size)
                || self.plane(index).holds(their_far, FLAT * self.size);
            if flat && plane.holds(far, FLAT_FACE * self.size) {
                return true;
            }
        }
        false
    }

    /// The outline of every face: the sides of its triangles that lead to another face, in one
    /// round. `None` if some face has no such round, or more than one.
    fn outline(&self, face_of: &[u8; MAX_HULL_TRIANGLES], count: usize) -> Option<Faces> {
        let mut faces = Faces::EMPTY;
        let mut used = 0;
        for face in 0..count {
            // From each corner of the outline to the next one.
            let mut next = [NONE; MAX_HULL_CORNERS];
            let (mut sum, mut length_of_outline, mut start) = (ZERO, 0, NONE);
            for (index, triangle) in self.triangles.iter().enumerate() {
                if usize::from(face_of[index]) != face {
                    continue;
                }
                sum = add(sum, self.normals[index]);
                for k in 0..3 {
                    let (from, to) = (triangle[k], triangle[(k + 1) % 3]);
                    let other = self.beside[usize::from(to)][usize::from(from)];
                    if usize::from(face_of[usize::from(other)]) == face {
                        continue;
                    }
                    if next[usize::from(from)] != NONE {
                        return None;
                    }
                    next[usize::from(from)] = to;
                    length_of_outline += 1;
                    if start == NONE || from < start {
                        start = from;
                    }
                }
            }
            if length_of_outline < 3 {
                return None;
            }
            let mut corner = start;
            for step in 0..length_of_outline {
                *faces.sides.get_mut(used)? = corner;
                used += 1;
                let to = next[usize::from(corner)];
                if to == NONE || (to == start) != (step + 1 == length_of_outline) {
                    return None;
                }
                if corner < to {
                    let other = self.beside[usize::from(to)][usize::from(corner)];
                    *faces.edges.get_mut(usize::from(faces.edge_count))? = Edge {
                        ends: [corner, to],
                        faces: [face as u8, face_of[usize::from(other)]],
                    };
                    faces.edge_count += 1;
                }
                corner = to;
            }
            // If the sum has no length, the face is a sliver thinner than `f64` can show. Any
            // direction will do for it: its plane touches the hull from outside all the same.
            faces.normals[face] = unit(sum).unwrap_or(AXES[0]);
            faces.starts[face + 1] = used as u16;
        }
        faces.face_count = count as u8;
        Some(faces)
    }
}

/// How far the corners reach along each normal: the planes of the faces.
pub(crate) fn reaches(faces: &Faces, corners: &[Vec3]) -> [f64; MAX_HULL_TRIANGLES] {
    let mut reaches = [0.0; MAX_HULL_TRIANGLES];
    for (reach, normal) in reaches.iter_mut().zip(faces.normals()) {
        *reach = corners.iter().fold(f64::NEG_INFINITY, |most, p| {
            larger(most, dot(*normal, wide(*p)))
        });
    }
    reaches
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hull::HullAsset;
    use crate::testing::{Rng, cube, lens, prism};

    /// What the faces of every polytope must be, for its corners as they are.
    fn check(faces: &Faces, corners: &[V3], flat: f64) {
        let count = faces.normals().len();
        let size = corners.iter().fold(0.0, |s, p| larger(s, length(*p)));
        assert!(faces.is_closed(), "{faces:?}");
        // Every edge is a side of its two faces, once in each direction, and no side is left over.
        let mut sides = 0;
        for face in 0..count {
            let own = faces.sides(face);
            sides += own.len();
            assert_eq!(own.iter().min(), own.first());
            for (k, from) in own.iter().enumerate() {
                let to = own[(k + 1) % own.len()];
                let place = usize::from(*from > to);
                let ends = if *from < to { [*from, to] } else { [to, *from] };
                let found: Vec<&Edge> = faces.edges().iter().filter(|e| e.ends == ends).collect();
                assert_eq!(found.len(), 1);
                assert_eq!(usize::from(found[0].faces[place]), face);
            }
        }
        assert_eq!(sides, 2 * faces.edges().len());
        for (face, normal) in faces.normals().iter().enumerate() {
            assert!((length(*normal) - 1.0).abs() < 1.0e-15);
            let own: Vec<V3> = faces
                .sides(face)
                .iter()
                .map(|k| corners[usize::from(*k)])
                .collect();
            // The corners go round counter-clockwise, seen from outside.
            let mut around = ZERO;
            for k in 1..own.len() - 1 {
                around = add(around, cross(sub(own[k], own[0]), sub(own[k + 1], own[0])));
            }
            assert!(dot(around, *normal) > 0.0);
            // Flat, and nothing is outside.
            let height = |p: V3| dot(*normal, p);
            let top = corners
                .iter()
                .fold(f64::NEG_INFINITY, |t, p| larger(t, height(*p)));
            for p in &own {
                assert!(
                    height(*p) >= top - flat * size,
                    "face {face}: {}",
                    top - height(*p)
                );
            }
        }
        // `n0 x n1` goes along the edge, which is what the test of two arcs in `sat.rs` rests on.
        for edge in faces.edges() {
            let [n0, n1] = edge.faces.map(|f| faces.normals()[usize::from(f)]);
            let [p, q] = edge.ends.map(|k| corners[usize::from(k)]);
            let across = cross(n0, n1);
            if length(across) > 1.0e-3 {
                assert!(dot(across, sub(q, p)) > 0.0);
            }
        }
    }

    fn check_hull(points: &[Vec3], flat: f64) -> Faces {
        let asset = HullAsset::build(points).expect("a hull");
        let faces = Faces::of_hull(asset.corners(), asset.triangles());
        let corners: Vec<V3> = asset.corners().iter().map(|p| wide(*p)).collect();
        check(&faces, &corners, flat);
        // The planes touch the hull from outside.
        for (reach, normal) in reaches(&faces, asset.corners()).iter().zip(faces.normals()) {
            assert!(corners.iter().all(|p| dot(*normal, *p) <= *reach));
        }
        faces
    }

    #[test]
    fn a_box_has_six_faces_and_twelve_edges() {
        for half in [[1.0, 1.0, 1.0], [0.1, 2.0, 30.0]] {
            let corners: Vec<V3> = (0..8)
                .map(|k: usize| [0, 1, 2].map(|i| if k >> i & 1 == 1 { half[i] } else { -half[i] }))
                .collect();
            check(&BOX_FACES, &corners, 0.0);
        }
        assert_eq!(BOX_FACES.normals().len(), 6);
        assert_eq!(BOX_FACES.edges().len(), 12);
        for (face, normal) in BOX_FACES.normals().iter().enumerate() {
            let sign = if face % 2 == 0 { 1.0 } else { -1.0 };
            assert_eq!(*normal, scaled_axis(face / 2, sign));
        }
    }

    fn scaled_axis(axis: usize, by: f64) -> V3 {
        AXES[axis].map(|x| if x == 0.0 { 0.0 } else { by })
    }

    /// Prisms and boxes, stretched, turned, moved off their origin and then rounded to `f32`: the
    /// flat sides are flat only to rounding, and must be one face each.
    #[test]
    fn a_flat_side_is_one_face_after_rounding() {
        let mut rng = Rng(601);
        let mut cut_sides = 0;
        for case in 0..600 {
            let sides = 3 + case % 30;
            let size = rng.size(0.02, 5.0);
            let stretch = [
                0.5 * size,
                0.5 * size * rng.size(0.02, 1.0),
                0.5 * size * rng.size(0.02, 1.0),
            ];
            let top = if case % 2 == 0 {
                1.0
            } else {
                rng.range(0.3, 0.9)
            };
            let points = if sides == 4 && case % 4 == 0 {
                cube()
            } else {
                prism(sides, top)
            };
            let away = if case % 3 == 0 {
                rng.unit().map(|x| x * size)
            } else {
                ZERO
            };
            let points = rng.placed(&points, stretch, away);
            let faces = check_hull(&points, 2.0 * FLAT_FACE);
            assert_eq!(
                faces.normals().len(),
                sides + 2,
                "case {case}: {sides} sides, {points:?}"
            );
            assert_eq!(faces.edges().len(), 3 * sides);
            let triangles = HullAsset::build(&points).expect("a hull").triangles().len();
            cut_sides += triangles - faces.normals().len();
        }
        assert!(cut_sides > 1_000, "nothing had to be merged");
    }

    #[test]
    fn triangles_that_lean_against_each_other_stay_apart() {
        let mut rng = Rng(602);
        for case in 0..200 {
            let count = 4 + rng.below(40);
            let size = rng.size(0.02, 5.0);
            let points: Vec<Vec3> = (0..count)
                .map(|_| {
                    let p = rng.unit();
                    Vec3::new(
                        (p[0] * size) as f32,
                        (p[1] * size * 0.5) as f32,
                        (p[2] * size * 0.25) as f32,
                    )
                })
                .collect();
            let Ok(asset) = HullAsset::build(&points) else {
                continue;
            };
            let faces = check_hull(&points, 2.0 * FLAT_FACE);
            // No four points of a ball are in one plane, but some may come near.
            assert!(
                faces.normals().len() + 2 >= asset.triangles().len(),
                "case {case}"
            );
        }
        // 64 corners on two nearly flat caps: the angles between faces are small, and real.
        for bulge in [1.0e-3, 1.0e-2, 0.3] {
            let points = rng.placed(&lens(bulge), [1.0; 3], ZERO);
            let faces = check_hull(&points, 2.0 * FLAT_FACE);
            assert!(faces.normals().len() > 64, "{}", faces.normals().len());
        }
    }

    /// A point in the middle of an edge, moved by a rounding: the sliver there joins one of the two
    /// sides, and does not make them one.
    #[test]
    fn a_sliver_along_an_edge_does_not_join_its_two_sides() {
        let mut rng = Rng(603);
        let mut slivers = 0;
        for case in 0..400 {
            let mut points = cube();
            for _ in 0..1 + case % 4 {
                // On one of the edges, and off it by less than an `f32` can show.
                let (axis, k) = (rng.below(3), rng.below(8));
                let mut p = points[k];
                p[axis] = rng.range(-0.9, 0.9);
                points.push(p);
            }
            let size = rng.size(0.02, 5.0);
            let stretch = [size, size * rng.range(0.3, 1.0), size * rng.range(0.3, 1.0)];
            let points = rng.placed(&points, stretch, ZERO);
            let asset = HullAsset::build(&points).expect("a box");
            slivers += asset.corners().len() - 8;
            let faces = check_hull(&points, 2.0 * FLAT_FACE);
            assert_eq!(faces.normals().len(), 6, "case {case}: {points:?}");
        }
        assert!(slivers > 100, "no point was off its edge: {slivers}");
    }

    /// Its flat sides are exact here, so each is one face, however thin the plate is. A side in two
    /// pieces has the contact points of one of them only.
    #[test]
    fn a_plate_thinner_than_the_tolerance_has_its_sides_whole() {
        for thin in [
            4.0e-42, 1.0e-30, 1.0e-20, 1.0e-12, 1.0e-9, 1.0e-8, 1.0e-7, 1.0e-6, 1.0e-3,
        ] {
            for sides in [3, 4, 5, 8, 20, 32] {
                let points: Vec<Vec3> = prism(sides, 1.0)
                    .iter()
                    .map(|p| Vec3::new(0.3 * p[0] as f32, (p[1] * thin) as f32, p[2] as f32))
                    .collect();
                let faces = check_hull(&points, 2.0 * FLAT_FACE);
                let flat = |sign: f64| {
                    let count = faces.normals().iter().filter(|n| n[1] * sign > 0.9);
                    count.count()
                };
                assert_eq!((flat(1.0), flat(-1.0)), (1, 1), "{thin}, {sides} sides");
            }
        }
    }

    /// A plate that is thinner than the tolerance: its narrow sides can be bent by rounding.
    #[test]
    fn a_hull_thinner_than_rounding_keeps_a_closed_surface() {
        let mut rng = Rng(604);
        for thin in [1.0e-7, 1.0e-6, 1.0e-5, 1.0e-4] {
            for sides in [3, 4, 5, 8, 20] {
                for _ in 0..10 {
                    let points: Vec<Vec3> = prism(sides, 1.0)
                        .iter()
                        .map(|p| Vec3::new(p[0] as f32, (p[1] * thin) as f32, p[2] as f32))
                        .collect();
                    let Ok(asset) = HullAsset::build(&points) else {
                        continue;
                    };
                    let faces = Faces::of_hull(asset.corners(), asset.triangles());
                    assert!(faces.is_closed(), "{thin}, {sides} sides: {faces:?}");
                    // Turned, the corners of one side are no longer in one plane at all.
                    let turned = rng.placed(&prism(sides, 1.0), [1.0, thin, 1.0], ZERO);
                    if let Ok(asset) = HullAsset::build(&turned) {
                        let faces = Faces::of_hull(asset.corners(), asset.triangles());
                        assert!(faces.is_closed(), "{thin}, {sides} sides: {faces:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_smallest_and_the_largest_sizes_have_faces() {
        for size in [1.0e-44f32, 1.0e-30, 1.0, 1.0e30, 1.0e38] {
            let points: Vec<Vec3> = cube()
                .iter()
                .map(|p| Vec3::new(p[0] as f32 * size, p[1] as f32 * size, p[2] as f32 * size))
                .collect();
            // Whether so small a body has a mass is another question.
            if let Ok(asset) = HullAsset::build(&points) {
                let faces = Faces::of_hull(asset.corners(), asset.triangles());
                assert!(faces.is_closed());
                assert_eq!(faces.normals().len(), 6, "{size}");
                assert!(
                    faces
                        .normals()
                        .iter()
                        .all(|n| (length(*n) - 1.0).abs() < 1.0e-12)
                );
            }
        }
    }

    #[test]
    fn the_size_of_an_asset() {
        // `docs/spec/ARCHITECTURE.md` 4.1 names this number. Of it, 16 groups of four corners with 96 bytes
        // each and their count, 8 bytes with what it is filled up by, are for the farthest corner.
        assert_eq!(size_of::<HullAsset>(), 6_608 + 16 * 96 + 8);
    }
}
