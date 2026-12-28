//! The convex hull of a point set, as an asset (`docs/spec/ARCHITECTURE.md` 2 and 6;
//! `docs/spec/NETCODE.md` 4; `docs/spec/DETERMINISM.md` row 27).
//!
//! The rules, each one fixed so that every machine builds the same asset from the same
//! points:
//!
//! 1. The hull is built by adding the points one at a time, in the order given, to a
//!    closed surface of triangles (the incremental method; see for example de Berg,
//!    Cheong, van Kreveld and Overmars, "Computational Geometry", the chapter on convex
//!    hulls in three dimensions). A point is added only if it lies strictly outside the
//!    surface so far. Which side of a face a point lies on is decided exactly
//!    ([`crate::exact`]), so a point in the plane of a face is always "not outside".
//! 2. A **corner** is a point of the surface where faces of three or more different planes
//!    meet. A point that ended up inside a flat side or on a straight edge is not one.
//!    The limit of 64 is counted on the corners (`docs/DECISIONS.md` D-035), whatever the
//!    number of points given.
//! 3. The asset is the hull of the corners, built again by rule 1 from the corners alone in
//!    the order they were given. So it does not depend on the points that are not corners,
//!    except through the content hash, which covers the input as given.
//!
//! Refused: a coordinate that is not finite; fewer than 4 points; points that all lie in
//! one plane, on one line or at one place; a hull of more than 64 corners.
//!
//! Since Phase 6 the asset also has the flat faces and the edges of the hull (`faces.rs`), for
//! the narrow-phase, and its corners a second time in another order (`farthest.rs`). They are worked
//! out from the corners and triangles when the asset is built: derived data, in no image and in no
//! hash.
//!
//! Phase 7 may replace this builder, which changes [`HULL_BUILDER_VERSION`] and with it the
//! content hash of every hull (`docs/phases/phase-03/PLAN.md`, risk R2).
//!
//! Cost: each point is tested against every face of the surface so far. That is fine for
//! the vertices of a game's collision mesh and slow for a hundred thousand points; the
//! builder runs when an asset is registered, never in the step.
//!
//! Memory: the asset has a fixed size (8,152 bytes) and is not on the heap. The builder's
//! working lists are: two numbers for each point, and the faces of the surface so far. All of
//! it is asked for through [`crate::room`], so a system without memory gets
//! [`HullError::NoMemory`] and not the end of the process.

use crate::exact::{collinear, orient3d};
use crate::faces::{Faces, reaches};
use crate::farthest::Corners;
use crate::room::{NoMemory, filled, push};
use crate::vector::{V3, larger, length, wide};
use phys_math::Vec3;
use phys_math::fnv::Fnv1a;
use phys_math::mass::{self, MassError, Solid};

/// The most corners a hull may have (`ARCHITECTURE.md` section 8).
pub const MAX_HULL_CORNERS: usize = 64;

/// The most triangles a closed surface over [`MAX_HULL_CORNERS`] points has: `2 V - 4`
/// (Euler's formula for a surface of triangles).
pub const MAX_HULL_TRIANGLES: usize = 2 * MAX_HULL_CORNERS - 4;

/// The version of the rules above. It is part of the content hash, so two builds whose
/// builders differ do not take each other's hulls for the same asset (`NETCODE.md` 4).
pub const HULL_BUILDER_VERSION: u32 = 1;

/// Why a point set has no hull asset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HullError {
    /// A coordinate is NaN or infinite.
    NonFinite,
    /// Fewer than 4 points.
    TooFewPoints,
    /// More points than a `u32` can count.
    TooManyPoints,
    /// The points all lie in one plane, on one line or at one place, or the hull is so
    /// flat that its volume cannot be told from rounding (`docs/spec/MATH.md` 4.3).
    NoVolume,
    /// The hull has more than [`MAX_HULL_CORNERS`] corners.
    TooManyCorners,
    /// The system had no memory for the builder's working lists (Phase 5,
    /// `docs/phases/phase-05/PLAN.md` section 7). Nothing was built; the same points give
    /// the asset when there is memory.
    NoMemory,
}

impl From<NoMemory> for HullError {
    fn from(_: NoMemory) -> HullError {
        HullError::NoMemory
    }
}

/// A convex hull, immutable once built.
#[derive(Clone, Debug, PartialEq)]
pub struct HullAsset {
    corners: [Vec3; MAX_HULL_CORNERS],
    corner_count: u8,
    triangles: [[u8; 3]; MAX_HULL_TRIANGLES],
    triangle_count: u8,
    /// The corners once more, as the search for the farthest one wants them.
    searched: Corners,
    faces: Faces,
    /// How far the hull reaches along the normal of each face, from its own origin.
    reaches: [f64; MAX_HULL_TRIANGLES],
    /// The largest distance of a corner from the hull's own origin.
    radius: f64,
    unit: Solid,
    content_hash: u64,
}

impl HullAsset {
    /// Builds the hull of `points` by the rules at the top of this file. Takes working
    /// memory in proportion to the number of points and gives it back before it returns;
    /// the asset itself has a fixed size. Without memory: [`HullError::NoMemory`].
    pub fn build(points: &[Vec3]) -> Result<HullAsset, HullError> {
        if points.iter().any(|p| !p.is_finite()) {
            return Err(HullError::NonFinite);
        }
        if points.len() < 4 {
            return Err(HullError::TooFewPoints);
        }
        if u32::try_from(points.len()).is_err() {
            return Err(HullError::TooManyPoints);
        }
        let first = Surface::build(points)?;

        let mut corners = [Vec3::ZERO; MAX_HULL_CORNERS];
        let mut corner_count = 0usize;
        for (index, creases) in first.creases(points)?.iter().enumerate() {
            if *creases >= 3 {
                let Some(slot) = corners.get_mut(corner_count) else {
                    return Err(HullError::TooManyCorners);
                };
                *slot = points[index];
                corner_count += 1;
            }
        }

        // Rule 3: the surface over the corners alone.
        let corner_points = &corners[..corner_count];
        let surface = Surface::build(corner_points)?;
        let mut triangles = [[0u8; 3]; MAX_HULL_TRIANGLES];
        let mut wide_triangles = [[0u32; 3]; MAX_HULL_TRIANGLES];
        let mut triangle_count = 0usize;
        for face in surface.live_faces() {
            // A closed surface over at most 64 points has at most 124 triangles, and every
            // index is below 64.
            triangles[triangle_count] = face.v.map(|index| index as u8);
            wide_triangles[triangle_count] = face.v;
            triangle_count += 1;
        }

        let unit = match mass::mesh(corner_points, &wide_triangles[..triangle_count], 1.0) {
            Ok(solid) => solid,
            // With finite corners, indices in range and density 1, the one refusal this
            // mesh can get is the first: `mesh` found the volume inside the rounding of
            // its own sum. The others are listed so that a new kind of refusal does not
            // pass through here unseen.
            Err(
                MassError::NotPositiveVolume
                | MassError::InvalidInput
                | MassError::BadIndex
                | MassError::NoUsableInertia,
            ) => return Err(HullError::NoVolume),
        };

        let faces = Faces::of_hull(corner_points, &triangles[..triangle_count]);
        Ok(HullAsset {
            corners,
            corner_count: corner_count as u8,
            triangles,
            triangle_count: triangle_count as u8,
            searched: Corners::new(corner_points),
            reaches: reaches(&faces, corner_points),
            faces,
            radius: corner_points
                .iter()
                .fold(0.0, |most, p| larger(most, length(wide(*p)))),
            unit,
            content_hash: content_hash(points),
        })
    }

    /// The corners, in the order they were given. At most [`MAX_HULL_CORNERS`].
    pub fn corners(&self) -> &[Vec3] {
        &self.corners[..usize::from(self.corner_count)]
    }

    /// The corner that is farthest along a direction; of several the one with the lowest index.
    #[inline]
    pub(crate) fn farthest(&self, d: V3) -> u8 {
        self.searched.farthest(d)
    }

    /// The same for a direction and the one against it.
    pub(crate) fn ends(&self, d: V3) -> [u8; 2] {
        self.searched.ends(d)
    }

    /// The corners that are at least as high along a direction, as bits: corner `k` is bit `k`.
    pub(crate) fn corners_from(&self, d: V3, height: f64) -> u64 {
        self.searched.as_high_as(d, height)
    }

    /// The surface as triangles of corner indices, counter-clockwise seen from outside.
    /// Flat sides with more than three corners are cut into triangles.
    pub fn triangles(&self) -> &[[u8; 3]] {
        &self.triangles[..usize::from(self.triangle_count)]
    }

    /// The flat faces and the edges.
    pub(crate) fn faces(&self) -> &Faces {
        &self.faces
    }

    /// The largest `n . x` over the hull for the normal `n` of each face.
    pub(crate) fn reaches(&self) -> &[f64] {
        &self.reaches[..self.faces.normals().len()]
    }

    /// The largest distance of a corner from the hull's own origin.
    pub(crate) fn radius(&self) -> f64 {
        self.radius
    }

    /// Mass, centre and inertia of the hull at density 1 kg/m^3, in the frame of the
    /// points (`MATH.md` 4.3). [`Solid::scaled`] gives them at another density.
    pub fn unit_solid(&self) -> &Solid {
        &self.unit
    }

    /// See [`content_hash`].
    pub fn content_hash(&self) -> u64 {
        self.content_hash
    }
}

/// The content hash of a hull asset (`NETCODE.md` 4): FNV-1a, 64 bits, over
/// [`HULL_BUILDER_VERSION`] (`u32`), the number of points (`u64`) and the bits of every
/// coordinate in the order given (`x, y, z` as `u32`), all little-endian.
///
/// It covers the input as given: the same hull from the points in another order, or with
/// `-0.0` for `0.0`, is another asset. Peers register the same data.
pub fn content_hash(points: &[Vec3]) -> u64 {
    let mut hash = Fnv1a::new();
    hash.write_u32(HULL_BUILDER_VERSION);
    hash.write_u64(points.len() as u64);
    for p in points {
        hash.write_u32(p.x.to_bits());
        hash.write_u32(p.y.to_bits());
        hash.write_u32(p.z.to_bits());
    }
    hash.finish()
}

/// "No face" in a link that is not set yet.
const NO_FACE: u32 = u32::MAX;

/// One triangle of the surface. `v` are point indices, counter-clockwise seen from
/// outside. `adj[i]` is the face on the other side of the edge from `v[i]` to
/// `v[(i + 1) % 3]`.
#[derive(Clone, Copy, Debug)]
struct Face {
    v: [u32; 3],
    adj: [u32; 3],
}

/// A closed surface of triangles around a convex body, grown point by point.
struct Surface {
    faces: Vec<Face>,
    alive: Vec<bool>,
    /// Slots of dead faces, reused last in, first out.
    free: Vec<u32>,
}

impl Surface {
    /// The hull of `points`. [`HullError::NoVolume`] if they have no four points that span
    /// a volume; [`HullError::NoMemory`] if a working list got no room.
    ///
    /// What makes it work with exact side tests (rule 1):
    /// - The faces seen from a point strictly outside are never none, and they form one
    ///   patch with one closed rim. (Send the point to infinity: the faces seen are then
    ///   the upper side of the body, the graph of one function over the body's shadow.)
    /// - A new triangle joins a rim edge to the point. It is never flat: a rim edge
    ///   belongs to a face that is seen, so the point is not in that face's plane, and so
    ///   not on the edge's line.
    fn build(points: &[Vec3]) -> Result<Surface, HullError> {
        // The first tetrahedron: the first point, the first one at another place, the
        // first one off their line, the first one off their plane.
        let flat = HullError::NoVolume;
        let p0 = *points.first().ok_or(flat)?;
        let i1 = points
            .iter()
            .position(|p| !same_place(*p, p0))
            .ok_or(flat)?;
        let i2 = points
            .iter()
            .position(|p| !collinear(p0, points[i1], *p))
            .ok_or(flat)?;
        let i3 = points
            .iter()
            .position(|p| orient3d(p0, points[i1], points[i2], *p) != 0)
            .ok_or(flat)?;
        let (i1, i2) = if orient3d(p0, points[i1], points[i2], points[i3]) > 0 {
            (i1, i2)
        } else {
            (i2, i1)
        };
        // Now the fourth point is on the counter-clockwise side of (0, 1, 2), so that
        // face is (0, 2, 1) seen from outside, and the other three follow.
        let (a, b, c, d) = (0u32, i1 as u32, i2 as u32, i3 as u32);
        let mut surface = Surface {
            faces: Vec::new(),
            alive: Vec::new(),
            free: Vec::new(),
        };
        // They get the slots 0 to 3, in this order: the links say so.
        for face in [
            Face {
                v: [a, c, b],
                adj: [3, 2, 1],
            },
            Face {
                v: [a, b, d],
                adj: [0, 2, 3],
            },
            Face {
                v: [b, c, d],
                adj: [0, 3, 1],
            },
            Face {
                v: [c, a, d],
                adj: [0, 1, 2],
            },
        ] {
            surface.add(face)?;
        }

        let mut seen: Vec<bool> = Vec::new();
        let mut rim: Vec<(u32, u32, u32)> = Vec::new();
        // For a point that starts a rim edge: the new face on that edge.
        let mut face_from = filled(NO_FACE, points.len())?;
        for (index, &p) in points.iter().enumerate() {
            seen.clear();
            let mut any = false;
            for (face, &alive) in surface.faces.iter().zip(&surface.alive) {
                let [x, y, z] = face.v.map(|k| points[k as usize]);
                let sees = alive && orient3d(x, y, z, p) > 0;
                any |= sees;
                push(&mut seen, sees)?;
            }
            if !any {
                // Inside the surface or on it: not a new point of the hull.
                continue;
            }
            // The rim: edges of seen faces whose other side is not seen. In slot order.
            rim.clear();
            for (face, _) in surface.faces.iter().zip(&seen).filter(|(_, sees)| **sees) {
                for (edge, &outer) in face.adj.iter().enumerate() {
                    if !seen[outer as usize] {
                        push(&mut rim, (face.v[edge], face.v[(edge + 1) % 3], outer))?;
                    }
                }
            }
            for (slot, sees) in seen.iter().enumerate() {
                if *sees {
                    surface.alive[slot] = false;
                    push(&mut surface.free, slot as u32)?;
                }
            }
            // One new face on each rim edge, linked to the face beyond the edge.
            for &(from, to, outer) in &rim {
                let slot = surface.add(Face {
                    v: [from, to, index as u32],
                    adj: [outer, NO_FACE, NO_FACE],
                })?;
                let beyond = &mut surface.faces[outer as usize];
                for edge in 0..3 {
                    if beyond.v[edge] == to && beyond.v[(edge + 1) % 3] == from {
                        beyond.adj[edge] = slot;
                    }
                }
                face_from[from as usize] = slot;
            }
            // And to each other, round the rim: the face on the edge that starts where
            // this one ends is its neighbour across the edge to the new point.
            for &(from, to, _) in &rim {
                let (this, next) = (face_from[from as usize], face_from[to as usize]);
                surface.faces[this as usize].adj[1] = next;
                surface.faces[next as usize].adj[2] = this;
            }
        }
        Ok(surface)
    }

    /// Puts a face into a slot of a dead face, or into a new one, and gives the slot.
    fn add(&mut self, face: Face) -> Result<u32, NoMemory> {
        if let Some(slot) = self.free.pop() {
            self.faces[slot as usize] = face;
            self.alive[slot as usize] = true;
            Ok(slot)
        } else {
            // If the second list gets no room the two differ in length. The caller gives
            // the whole surface up then.
            push(&mut self.faces, face)?;
            push(&mut self.alive, true)?;
            Ok((self.faces.len() - 1) as u32)
        }
    }

    /// The faces of the surface, in slot order.
    fn live_faces(&self) -> impl Iterator<Item = &Face> {
        self.faces
            .iter()
            .zip(&self.alive)
            .filter(|(_, alive)| **alive)
            .map(|(face, _)| face)
    }

    /// For each point: the number of surface edges at it whose two faces lie in different
    /// planes. Rule 2: three or more make it a corner. A point inside a flat side has
    /// none; a point on a straight edge has the two along that edge.
    fn creases(&self, points: &[Vec3]) -> Result<Vec<u32>, NoMemory> {
        let mut creases = filled(0u32, points.len())?;
        for (slot, face) in self.faces.iter().enumerate() {
            if !self.alive[slot] {
                continue;
            }
            let [x, y, z] = face.v.map(|k| points[k as usize]);
            for (edge, &other) in face.adj.iter().enumerate() {
                // Each edge once: from the face with the lower slot.
                if (other as usize) < slot {
                    continue;
                }
                let (from, to) = (face.v[edge], face.v[(edge + 1) % 3]);
                let across = self.faces[other as usize];
                let flat = across
                    .v
                    .iter()
                    .filter(|&&k| k != from && k != to)
                    .all(|&k| orient3d(x, y, z, points[k as usize]) == 0);
                if !flat {
                    creases[from as usize] += 1;
                    creases[to as usize] += 1;
                }
            }
        }
        Ok(creases)
    }
}

/// Whether two points are at one place. `-0.0` and `0.0` are the same place.
fn same_place(a: Vec3, b: Vec3) -> bool {
    a.x == b.x && a.y == b.y && a.z == b.z
}

#[cfg(test)]
mod tests {
    use super::*;
    use phys_math::Quat;

    /// SplitMix64 (Steele, Lea and Flood, 2014), seeded with a constant.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }

        fn below(&mut self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }

        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
        }

        fn point(&mut self, size: f64) -> Vec3 {
            Vec3::new(
                self.range(-size, size) as f32,
                self.range(-size, size) as f32,
                self.range(-size, size) as f32,
            )
        }

        fn rotation(&mut self) -> Quat {
            loop {
                let q = Quat {
                    x: self.range(-1.0, 1.0) as f32,
                    y: self.range(-1.0, 1.0) as f32,
                    z: self.range(-1.0, 1.0) as f32,
                    w: self.range(-1.0, 1.0) as f32,
                };
                let n2 = q.length_squared_f64();
                if n2 > 0.01 && n2 <= 1.0 {
                    return q.normalized();
                }
            }
        }

        fn shuffle<T>(&mut self, items: &mut [T]) {
            for k in (1..items.len()).rev() {
                items.swap(k, self.below(k + 1));
            }
        }
    }

    fn v(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(x, y, z)
    }

    /// Everything a hull asset must be, checked against the points it was built from.
    fn check(asset: &HullAsset, points: &[Vec3]) {
        let (corners, triangles) = (asset.corners(), asset.triangles());
        let count = corners.len();
        assert!((4..=MAX_HULL_CORNERS).contains(&count));
        // A closed surface of triangles: 2 V - 4 of them, every edge once in each
        // direction, every corner used.
        assert_eq!(triangles.len(), 2 * count - 4);
        let mut edges = vec![0u8; count * count];
        let mut used = vec![false; count];
        for t in triangles {
            for k in 0..3 {
                let (from, to) = (usize::from(t[k]), usize::from(t[(k + 1) % 3]));
                assert!(from < count && from != to);
                edges[from * count + to] += 1;
                used[from] = true;
            }
        }
        for from in 0..count {
            for to in 0..count {
                assert!(edges[from * count + to] <= 1);
                assert_eq!(edges[from * count + to], edges[to * count + from]);
            }
        }
        assert!(used.iter().all(|&u| u));
        // Each corner is one of the points, and they keep the order of the points.
        let mut from = 0;
        for corner in corners {
            let at = points[from..]
                .iter()
                .position(|p| {
                    p.x.to_bits() == corner.x.to_bits()
                        && p.y.to_bits() == corner.y.to_bits()
                        && p.z.to_bits() == corner.z.to_bits()
                })
                .expect("a corner that is not one of the points, or out of order");
            from += at + 1;
        }
        // Convex, and around every point: no point is strictly outside a face, and no face
        // is flat.
        for t in triangles {
            let [a, b, c] = t.map(|k| corners[usize::from(k)]);
            assert!(!collinear(a, b, c));
            for p in points {
                assert!(orient3d(a, b, c, *p) <= 0, "a point outside its own hull");
            }
        }
        // Every corner is needed: at each one, faces of at least three planes meet.
        let mut planes = vec![0u32; count];
        for (i, s) in triangles.iter().enumerate() {
            for t in &triangles[i + 1..] {
                let shared: Vec<u8> = s.iter().copied().filter(|k| t.contains(k)).collect();
                if shared.len() == 2 {
                    let [a, b, c] = s.map(|k| corners[usize::from(k)]);
                    let apex = t
                        .iter()
                        .find(|k| !shared.contains(k))
                        .expect("two faces on the same three corners");
                    if orient3d(a, b, c, corners[usize::from(*apex)]) != 0 {
                        planes[usize::from(shared[0])] += 1;
                        planes[usize::from(shared[1])] += 1;
                    }
                }
            }
        }
        assert!(
            planes.iter().all(|&n| n >= 3),
            "a corner that is not a corner: {planes:?}"
        );
        assert!(asset.unit_solid().mass > 0.0);
        assert_eq!(asset.content_hash(), content_hash(points));
    }

    /// The faces of the hull of points in general position, by trying every three of them:
    /// a face has every other point strictly behind it. Slow and simple.
    fn faces_by_trying_all(points: &[Vec3]) -> Vec<[usize; 3]> {
        let n = points.len();
        let mut faces = Vec::new();
        for i in 0..n {
            for j in i + 1..n {
                for k in j + 1..n {
                    let side = |m: usize| orient3d(points[i], points[j], points[k], points[m]);
                    let others = || (0..n).filter(|&m| m != i && m != j && m != k);
                    if others().all(|m| side(m) < 0) || others().all(|m| side(m) > 0) {
                        faces.push([i, j, k]);
                    }
                }
            }
        }
        faces
    }

    fn sorted(mut t: [usize; 3]) -> [usize; 3] {
        t.sort_unstable();
        t
    }

    #[test]
    fn random_points_give_the_faces_found_by_trying_every_three() {
        let mut rng = Rng(21);
        for case in 0..60 {
            let n = 4 + rng.below(28);
            let size = [0.01, 1.0, 300.0][case % 3];
            let shift = rng.point(100.0);
            let points: Vec<Vec3> = (0..n).map(|_| rng.point(size) + shift).collect();
            let asset = HullAsset::build(&points).expect("random points have a hull");
            check(&asset, &points);
            // Random points are in general position, so the faces are triangles and there
            // is one way to list them.
            let mut want: Vec<[usize; 3]> = faces_by_trying_all(&points)
                .into_iter()
                .map(sorted)
                .collect();
            let index_of = |corner: Vec3| {
                points
                    .iter()
                    .position(|p| same_place(*p, corner))
                    .expect("corner")
            };
            let mut got: Vec<[usize; 3]> = asset
                .triangles()
                .iter()
                .map(|t| sorted(t.map(|k| index_of(asset.corners()[usize::from(k)]))))
                .collect();
            want.sort_unstable();
            got.sort_unstable();
            assert_eq!(got, want, "case {case}");
        }
    }

    fn box_corners(half: Vec3) -> Vec<Vec3> {
        (0..8u32)
            .map(|k| {
                let sign = |bit: u32| if (k >> bit) & 1 == 0 { -1.0f32 } else { 1.0 };
                v(sign(0) * half.x, sign(1) * half.y, sign(2) * half.z)
            })
            .collect()
    }

    #[test]
    fn a_box_with_points_inside_on_its_sides_and_on_its_edges() {
        let mut rng = Rng(22);
        for case in 0..40 {
            // Half sides that are whole multiples of 1/8, so that points on the sides and
            // edges are there exactly.
            let half = v(
                (1 + rng.below(40)) as f32 / 8.0,
                (1 + rng.below(40)) as f32 / 8.0,
                (1 + rng.below(40)) as f32 / 8.0,
            );
            let mut points = Vec::new();
            for _ in 0..rng.below(120) {
                // A point of the grid of sixteenths in the box: inside, on a side, on an
                // edge or at a corner.
                let mut pick = |h: f32| {
                    let steps = (h * 16.0) as usize;
                    (rng.below(2 * steps + 1) as f32 - steps as f32) / 16.0
                };
                points.push(v(pick(half.x), pick(half.y), pick(half.z)));
            }
            points.extend(box_corners(half));
            rng.shuffle(&mut points);
            let asset = HullAsset::build(&points).expect("a box");
            check(&asset, &points);
            assert_eq!(asset.corners().len(), 8, "case {case}");
            assert_eq!(asset.triangles().len(), 12);
            // The mass properties of the box, at density 1.
            let want = mass::cuboid(half, 1.0).expect("the box formula");
            let got = asset.unit_solid();
            assert!((got.mass - want.mass).abs() <= 1.0e-12 * want.mass);
            for k in 0..3 {
                assert!(got.center[k].abs() <= 1.0e-12);
                assert!(
                    (got.inertia[k][k] - want.inertia[k][k]).abs() <= 1.0e-12 * want.inertia[k][k]
                );
            }
        }
    }

    #[test]
    fn a_turned_box_far_from_the_origin_with_many_points_inside() {
        let mut rng = Rng(23);
        for _ in 0..20 {
            let half = v(
                rng.range(0.01, 2.5) as f32,
                rng.range(0.01, 2.5) as f32,
                rng.range(0.01, 2.5) as f32,
            );
            let (turn, shift) = (rng.rotation(), rng.point(100.0));
            let place = |p: Vec3| turn.rotate(p) + shift;
            let mut points: Vec<Vec3> = (0..300)
                .map(|_| {
                    place(v(
                        (rng.range(-0.9, 0.9) * f64::from(half.x)) as f32,
                        (rng.range(-0.9, 0.9) * f64::from(half.y)) as f32,
                        (rng.range(-0.9, 0.9) * f64::from(half.z)) as f32,
                    ))
                })
                .collect();
            let corners: Vec<Vec3> = box_corners(half).into_iter().map(place).collect();
            points.extend(&corners);
            rng.shuffle(&mut points);
            let asset = HullAsset::build(&points).expect("a box");
            check(&asset, &points);
            // The corners are rounded, so a side is four points that are no longer in one
            // plane; all eight are corners of the hull all the same.
            assert_eq!(asset.corners().len(), 8);
            for corner in &corners {
                assert!(asset.corners().iter().any(|c| same_place(*c, *corner)));
            }
            // The volume of the box, to the rounding of its corners at 100 m.
            let want = 8.0 * f64::from(half.x) * f64::from(half.y) * f64::from(half.z);
            let thinnest = [half.x, half.y, half.z]
                .iter()
                .fold(f32::MAX, |a, &b| if b < a { b } else { a });
            assert!((asset.unit_solid().mass - want).abs() <= want * 1.0e-4 / f64::from(thinnest));
        }
    }

    /// `count` points on the curve `(t, t^2, t^3)`: each one is a corner of their hull, and
    /// no four are in one plane. Whole numbers, exact in `f32` up to `t = 64`.
    fn curve(count: usize) -> Vec<Vec3> {
        (0..count)
            .map(|t| {
                let t = t as f32;
                v(t, t * t, t * t * t)
            })
            .collect()
    }

    #[test]
    fn sixty_four_corners_are_taken_and_sixty_five_are_not() {
        let mut rng = Rng(24);
        for round in 0..6 {
            let mut points = curve(64);
            if round > 0 {
                rng.shuffle(&mut points);
            }
            let asset = HullAsset::build(&points).expect("64 corners");
            check(&asset, &points);
            assert_eq!(asset.corners().len(), 64);
            assert_eq!(asset.triangles().len(), MAX_HULL_TRIANGLES);
            assert_eq!(asset.corners(), &points[..]);

            let mut points = curve(65);
            if round > 0 {
                rng.shuffle(&mut points);
            }
            assert_eq!(HullAsset::build(&points), Err(HullError::TooManyCorners));
        }
        // Counted on the corners: 64 corners and many points that are not corners.
        let corners = curve(64);
        let middle = corners
            .iter()
            .fold(Vec3::ZERO, |sum, p| sum + p.scale(1.0 / 64.0));
        let mut points: Vec<Vec3> = Vec::new();
        for k in 0..500 {
            // Between a corner and the middle: inside the hull.
            let corner = corners[k % 64];
            let share = rng.range(0.1, 0.9) as f32;
            points.push(middle + (corner - middle).scale(share));
        }
        points.extend(&corners);
        for round in 0..4 {
            if round > 0 {
                rng.shuffle(&mut points);
            }
            let asset = HullAsset::build(&points).expect("564 points, 64 corners");
            check(&asset, &points);
            assert_eq!(asset.corners().len(), 64);
        }
        // More corners at first than the limit, and fewer in the end: a small ball of 200
        // points, then the eight corners of a box around it.
        let mut points: Vec<Vec3> = Vec::new();
        while points.len() < 200 {
            let p = rng.point(1.0);
            let r2 = f64::from(p.dot(p));
            if r2 > 0.01 && r2 <= 1.0 {
                points.push(p.scale((1.0 / r2.sqrt()) as f32));
            }
        }
        assert_eq!(HullAsset::build(&points), Err(HullError::TooManyCorners));
        points.extend(box_corners(v(2.0, 2.0, 2.0)));
        let asset = HullAsset::build(&points).expect("a box around a ball");
        check(&asset, &points);
        assert_eq!(asset.corners().len(), 8);
    }

    #[test]
    fn point_sets_with_no_volume_are_refused() {
        let mut rng = Rng(25);
        let cube = box_corners(v(1.0, 1.0, 1.0));
        for n in 0..4 {
            assert_eq!(HullAsset::build(&cube[..n]), Err(HullError::TooFewPoints));
        }
        for case in 0..200 {
            // Whole-number directions, so that "in one plane" is exact.
            let mut whole = || {
                v(
                    (rng.below(17) as f32) - 8.0,
                    (rng.below(17) as f32) - 8.0,
                    (rng.below(17) as f32) - 8.0,
                )
            };
            let (start, u, w) = (whole(), whole(), whole());
            let n = 4 + case % 12;
            let mut steps = || ((rng.below(9) as f32) - 4.0, (rng.below(9) as f32) - 4.0);
            let plane: Vec<Vec3> = (0..n)
                .map(|_| {
                    let (s, t) = steps();
                    start + u.scale(s) + w.scale(t)
                })
                .collect();
            assert_eq!(
                HullAsset::build(&plane),
                Err(HullError::NoVolume),
                "plane, case {case}"
            );
            let line: Vec<Vec3> = (0..n).map(|_| start + u.scale(steps().0)).collect();
            assert_eq!(
                HullAsset::build(&line),
                Err(HullError::NoVolume),
                "line, case {case}"
            );
            let place = vec![start; n];
            assert_eq!(HullAsset::build(&place), Err(HullError::NoVolume));
            // One point off the plane, anywhere in the list, and there is a hull, unless the
            // plane's points were on one line.
            let normal = u.cross(w);
            if normal.dot(normal) > 0.0
                && !plane.iter().all(|p| collinear(plane[0], plane[1], *p))
                && !same_place(plane[0], plane[1])
            {
                let mut solid = plane.clone();
                solid.insert(rng.below(n + 1), start + normal);
                let asset = HullAsset::build(&solid).expect("a pyramid");
                check(&asset, &solid);
            }
        }
        // Three places, each twice; zero and minus zero are one place.
        let twice: Vec<Vec3> = (0..6).map(|k| cube[k % 3]).collect();
        assert_eq!(HullAsset::build(&twice), Err(HullError::NoVolume));
        let zeros = [
            v(0.0, 0.0, 0.0),
            v(-0.0, 0.0, -0.0),
            v(0.0, -0.0, 0.0),
            v(-0.0, -0.0, -0.0),
        ];
        assert_eq!(HullAsset::build(&zeros), Err(HullError::NoVolume));
    }

    #[test]
    fn a_coordinate_that_is_not_a_number_is_refused() {
        let cube = box_corners(v(1.0, 1.0, 1.0));
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            for index in 0..8 {
                for axis in 0..3 {
                    let mut points = cube.clone();
                    match axis {
                        0 => points[index].x = bad,
                        1 => points[index].y = bad,
                        _ => points[index].z = bad,
                    }
                    assert_eq!(HullAsset::build(&points), Err(HullError::NonFinite));
                    // Also when there are too few points to have a hull anyway.
                    assert_eq!(
                        HullAsset::build(&points[index..=index]),
                        Err(HullError::NonFinite)
                    );
                }
            }
        }
    }

    #[test]
    fn points_given_twice_and_the_first_tetrahedron_late_in_the_list() {
        let mut rng = Rng(26);
        for _ in 0..40 {
            let cloud: Vec<Vec3> = (0..12).map(|_| rng.point(2.0)).collect();
            let alone = HullAsset::build(&cloud).expect("a cloud");
            // The same points, each given three times, after a run of copies of the first
            // point and of points on one line.
            let mut points = vec![cloud[0]; 5];
            for k in 0..5 {
                points.push(cloud[0] + (cloud[1] - cloud[0]).scale(k as f32));
            }
            for _ in 0..3 {
                points.extend(&cloud);
            }
            let asset = HullAsset::build(&points).expect("a cloud with repeats");
            check(&asset, &points);
            // The same hull, up to the points on the line that reach beyond the cloud.
            let outside = points
                .iter()
                .filter(|p| !cloud.iter().any(|c| same_place(*c, **p)))
                .count();
            if outside == 0 {
                assert_eq!(asset.corners().len(), alone.corners().len());
            }
            assert_ne!(asset.content_hash(), alone.content_hash());
        }
    }

    #[test]
    fn the_same_points_give_the_same_asset_and_the_hash_covers_the_input() {
        let mut rng = Rng(27);
        for _ in 0..30 {
            let n = 4 + rng.below(40);
            let points: Vec<Vec3> = (0..n).map(|_| rng.point(3.0)).collect();
            let asset = HullAsset::build(&points).expect("a cloud");
            assert_eq!(HullAsset::build(&points), Ok(asset.clone()));
            let hash = asset.content_hash();
            // One bit of one coordinate.
            let mut changed = points.clone();
            let k = rng.below(n);
            changed[k].y = f32::from_bits(changed[k].y.to_bits() ^ 1);
            assert_ne!(content_hash(&changed), hash);
            // Another order.
            let mut swapped = points.clone();
            swapped.swap(0, n - 1);
            assert_ne!(content_hash(&swapped), hash);
            // One point more, one point fewer.
            let mut longer = points.clone();
            longer.push(points[0]);
            assert_ne!(content_hash(&longer), hash);
            assert_ne!(content_hash(&points[..n - 1]), hash);
            // Minus zero is other data.
            let mut signed = points.clone();
            signed[k].x = 0.0;
            let plus = content_hash(&signed);
            signed[k].x = -0.0;
            assert_ne!(content_hash(&signed), plus);
        }
        // By the rule, for a list short enough to write out: version, count, coordinates.
        let points = [v(1.0, 2.0, 3.0)];
        let mut bytes = Vec::new();
        bytes.extend(HULL_BUILDER_VERSION.to_le_bytes());
        bytes.extend(1u64.to_le_bytes());
        for x in [1.0f32, 2.0, 3.0] {
            bytes.extend(x.to_bits().to_le_bytes());
        }
        assert_eq!(content_hash(&points), phys_math::fnv::fnv1a(&bytes));
    }

    #[test]
    fn the_largest_and_the_smallest_numbers_together() {
        // A tetrahedron with one corner at the largest number and edges of the smallest:
        // the side tests are exact, so the hull is found; whether it has a mass is the
        // mass sum's question.
        let (tiny, huge) = (f32::from_bits(1), 1.0e30f32);
        let points = [
            v(0.0, 0.0, 0.0),
            v(huge, 0.0, 0.0),
            v(0.0, tiny, 0.0),
            v(0.0, 0.0, tiny),
        ];
        let surface = Surface::build(&points).expect("four points that are not in one plane");
        assert_eq!(surface.live_faces().count(), 4);
        let creases = surface.creases(&points).expect("memory");
        assert!(creases.iter().all(|&n| n == 3));
        // Large and well shaped: built, with the volume of the tetrahedron.
        let points = [
            v(0.0, 0.0, 0.0),
            v(huge, 0.0, 0.0),
            v(0.0, huge, 0.0),
            v(0.0, 0.0, huge),
            v(1.0, 1.0, 1.0),
        ];
        let asset = HullAsset::build(&points).expect("a large tetrahedron");
        check(&asset, &points);
        assert_eq!(asset.corners().len(), 4);
        let want = f64::from(huge) * f64::from(huge) * f64::from(huge) / 6.0;
        assert!((asset.unit_solid().mass - want).abs() <= 1.0e-12 * want);
    }

    #[test]
    fn the_first_tetrahedron_is_closed_and_faces_outward() {
        let mut rng = Rng(28);
        for _ in 0..200 {
            let points: Vec<Vec3> = (0..4).map(|_| rng.point(1.0)).collect();
            let surface = match Surface::build(&points) {
                Ok(surface) => surface,
                Err(HullError::NoVolume) => continue,
                Err(other) => panic!("{other:?}"),
            };
            assert_eq!(surface.faces.len(), 4);
            for (slot, face) in surface.faces.iter().enumerate() {
                // The fourth point is behind each face.
                let fourth = (0..4u32)
                    .find(|k| !face.v.contains(k))
                    .expect("three of four");
                let [a, b, c] = face.v.map(|k| points[k as usize]);
                assert_eq!(orient3d(a, b, c, points[fourth as usize]), -1);
                // Each link leads to the face with the same edge the other way round, and
                // that face links back.
                for edge in 0..3 {
                    let (from, to) = (face.v[edge], face.v[(edge + 1) % 3]);
                    let other = surface.faces[face.adj[edge] as usize];
                    let back = (0..3)
                        .find(|&k| other.v[k] == to && other.v[(k + 1) % 3] == from)
                        .expect("no twin edge");
                    assert_eq!(other.adj[back] as usize, slot);
                }
            }
        }
    }

    #[test]
    fn links_stay_right_while_the_surface_grows() {
        let mut rng = Rng(29);
        for _ in 0..40 {
            let n = 5 + rng.below(60);
            let points: Vec<Vec3> = (0..n).map(|_| rng.point(1.0)).collect();
            let surface = Surface::build(&points).expect("a cloud");
            let mut live = 0;
            for (slot, face) in surface.faces.iter().enumerate() {
                if !surface.alive[slot] {
                    assert!(surface.free.contains(&(slot as u32)));
                    continue;
                }
                live += 1;
                for edge in 0..3 {
                    let (from, to) = (face.v[edge], face.v[(edge + 1) % 3]);
                    assert!(surface.alive[face.adj[edge] as usize]);
                    let other = surface.faces[face.adj[edge] as usize];
                    let back = (0..3)
                        .find(|&k| other.v[k] == to && other.v[(k + 1) % 3] == from)
                        .expect("no twin edge");
                    assert_eq!(other.adj[back] as usize, slot);
                }
            }
            assert_eq!(live + surface.free.len(), surface.faces.len());
            assert_eq!(surface.live_faces().count(), live);
            // Random points: every point of the surface is a corner, with at least three
            // creases; every other point has none.
            let creases = surface.creases(&points).expect("memory");
            let corners = creases.iter().filter(|&&c| c >= 3).count();
            assert_eq!(live, 2 * corners - 4);
            assert!(creases.iter().all(|&c| c == 0 || c >= 3));
            // The slots the builder took: never more than two for each point after the
            // first four, because a point that kills `k` faces makes at most `k + 2`.
            assert!(surface.faces.len() <= 2 * points.len() - 4);
        }
    }
}
