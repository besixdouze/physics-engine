//! The separating axes (`docs/spec/MATH.md` 6.4): the direction in which two cores overlap least.
//!
//! Two convex bodies are apart if there is a direction along which one is before the other. For two
//! polytopes it is enough to try the normals of the faces of both, and for each edge of the one with
//! each edge of the other the direction square to both. The least overlap of these is the depth of
//! the pair: the origin is inside the polytope `A - B`, whose faces are made of just these pairs of
//! features, and the nearest face is the nearest way out.
//!
//! - [`boxes`]: two boxes, 15 axes in closed form (S. Gottschalk's test; C. Ericson, "Real-Time
//!   Collision Detection", 2005, 4.4.1, has the table). Written here from the matrix of the two
//!   rotations.
//! - [`polytopes`]: every axis of two polytopes. It is slow with many corners. It answers where the
//!   expanding polytope cannot (`MATH.md` 6.8), and it is what the tests compare that with.
//! - [`round_core`]: a point or a segment against a polytope, for a sphere or a capsule whose core
//!   is in it.
//!
//! **Which pairs of edges make a face of `A - B`** (D. Gregorius, "The Separating Axis Test between
//! Convex Polyhedra", GDC 2013; VERIFIED in Phase 6, no code taken). The outward directions that an
//! edge holds out as its highest feature form an arc on the unit sphere, from the normal of its one
//! face to that of the other. A pair makes a face where the arc of the one crosses the arc of the
//! other, turned round. The signs below are worked out here: with `n0 x n1` along the edge `e` for
//! the two faces of each edge (`faces.rs`), the direction `eA x eB` is in the arc of A if
//! `n0 . eB > 0 > n1 . eB`, and in the turned arc of B if `m0 . eA > 0 > m1 . eA`; the opposite
//! direction is, if all four signs are the other way.

use super::pair::{Between, Core, Pair};
use crate::faces::Faces;
use crate::hull::{MAX_HULL_CORNERS, MAX_HULL_TRIANGLES};
use crate::vector::{AXES, V3, ZERO, cross, dot, negated, scaled, smaller, sub};

/// `PARALLEL_EPS` of `MATH.md` 1: two edges are parallel if the square of the sine of the angle
/// between them is less. Then a face has the same normal, to rounding.
const PARALLEL_EPS: f64 = 1.0e-12;

/// A number times this is below what rounding can make of it over a sine.
const NOT_MORE: f64 = 1.0 - 1.0e-12;

/// A direction, and how far the cores overlap along it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Axis {
    /// Unit length, axes of A, from A to B.
    pub(super) normal: V3,
    /// How far B has to go along the normal until no point of its core is before one of A's. Below
    /// zero: the cores are apart, by that much or more.
    pub(super) depth: f64,
}

/// The least of the axes of both kinds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Axes {
    pub(super) face: Axis,
    /// Only if it is less than the face's.
    pub(super) edges: Option<Axis>,
}

impl Axes {
    pub(super) fn least(&self) -> Axis {
        self.edges.unwrap_or(self.face)
    }
}

/// The least so far. A later one has to be less, so ties go to the lower feature index.
struct Least(Axis);

impl Least {
    fn new() -> Least {
        Least(Axis {
            normal: AXES[0],
            depth: f64::INFINITY,
        })
    }

    #[inline]
    fn take(&mut self, depth: f64, normal: impl FnOnce() -> V3) {
        if depth < self.0.depth {
            self.0 = Axis {
                normal: normal(),
                depth,
            };
        }
    }
}

/// Two boxes with these half sides. `C = between.rows` has the cosines of the angles between their
/// axes, and every length along every axis is a sum of its entries. If a face parts them by more than
/// `enough`, the edges are not asked.
pub(super) fn boxes(between: &Between, a: V3, b: V3, enough: f64) -> Axes {
    let c = &between.rows;
    let t = between.shift;
    let abs = c.map(|row| row.map(f64::abs));
    let signed = |v: V3, along: f64| if along < 0.0 { negated(v) } else { v };
    let column = |j: usize| [c[0][j], c[1][j], c[2][j]];

    let mut face = Least::new();
    for i in 0..3 {
        let depth = a[i] + dot(abs[i], b) - t[i].abs();
        face.take(depth, || signed(AXES[i], t[i]));
    }
    for j in 0..3 {
        let way = dot(t, column(j));
        let reach = a[0] * abs[0][j] + a[1] * abs[1][j] + a[2] * abs[2][j];
        face.take(b[j] + reach - way.abs(), || signed(column(j), way));
    }
    if face.0.depth < -enough {
        return Axes {
            face: face.0,
            edges: None,
        };
    }

    let mut edges = Least(face.0);
    for i in 0..3 {
        let (i1, i2) = ((i + 1) % 3, (i + 2) % 3);
        for j in 0..3 {
            let (j1, j2) = ((j + 1) % 3, (j + 2) % 3);
            // `A_i x B_j` has no part along `A_i`; `c[i2][j]` and `c[i1][j]` are the other two, so
            // this is the square of the sine without a difference of two nearly equal numbers.
            let square = c[i1][j] * c[i1][j] + c[i2][j] * c[i2][j];
            if square < PARALLEL_EPS {
                continue;
            }
            let way = t[i2] * c[i1][j] - t[i1] * c[i2][j];
            let reach =
                a[i1] * abs[i2][j] + a[i2] * abs[i1][j] + b[j1] * abs[i][j2] + b[j2] * abs[i][j1];
            let long = reach - way.abs();
            // `size` is a sine, so the depth is not less than this. Most pairs of edges are out by it,
            // without the root and the division.
            if long > 0.0 && long * NOT_MORE >= edges.0.depth {
                continue;
            }
            let size = square.sqrt();
            edges.take(long / size, || {
                let mut axis = ZERO;
                axis[i1] = -c[i2][j] / size;
                axis[i2] = c[i1][j] / size;
                signed(axis, way)
            });
        }
    }
    Axes {
        face: face.0,
        edges: (edges.0.depth < face.0.depth).then_some(edges.0),
    }
}

/// Two polytopes, every axis.
pub(super) fn polytopes(pair: &Pair, faces_a: &Faces, faces_b: &Faces) -> Axes {
    let (a, b) = (&pair.a.core, &pair.b.core);
    let mut placed = [ZERO; MAX_HULL_CORNERS];
    for (index, corner) in placed.iter_mut().enumerate().take(b.corner_count().into()) {
        *corner = pair.between.place(b.corner(index as u8));
    }
    let of_b = &placed[..usize::from(b.corner_count())];
    let mut normals_b = [ZERO; MAX_HULL_TRIANGLES];
    for (turned, normal) in normals_b.iter_mut().zip(faces_b.normals()) {
        *turned = pair.between.turn(*normal);
    }

    let mut face = Least::new();
    for (f, normal) in faces_a.normals().iter().enumerate() {
        let near = of_b
            .iter()
            .fold(f64::INFINITY, |near, p| smaller(near, dot(*normal, *p)));
        face.take(a.face_reach(f) - near, || *normal);
    }
    let count_b = faces_b.normals().len();
    for (f, outward) in normals_b.iter().enumerate().take(count_b) {
        let normal = negated(*outward);
        let far = dot(normal, a.corner(a.support(normal)));
        let near = dot(normal, pair.between.shift) - b.face_reach(f);
        face.take(far - near, || normal);
    }

    let mut edges = Least(face.0);
    for edge_a in faces_a.edges() {
        let [p, q] = edge_a.ends.map(|k| a.corner(k));
        let along_a = sub(q, p);
        let [n0, n1] = edge_a.faces.map(|f| faces_a.normals()[usize::from(f)]);
        for edge_b in faces_b.edges() {
            let [m0, m1] = edge_b
                .faces
                .map(|f| dot(normals_b[usize::from(f)], along_a));
            if m0 * m1 >= 0.0 {
                continue;
            }
            let [r, s] = edge_b.ends.map(|k| of_b[usize::from(k)]);
            let along_b = sub(s, r);
            let (d0, d1) = (dot(n0, along_b), dot(n1, along_b));
            if d0 * d1 >= 0.0 || d0 * m0 <= 0.0 {
                continue;
            }
            let across = cross(along_a, along_b);
            let square = dot(across, across);
            if square < PARALLEL_EPS * dot(along_a, along_a) * dot(along_b, along_b) {
                continue;
            }
            let normal = scaled(across, if d0 > 0.0 { 1.0 } else { -1.0 } / square.sqrt());
            // The edges are the highest features along the normal, so this is the overlap, but for
            // what the flat faces lost by being flat. No corner can make it less, so the corners are
            // asked only where it would be the least.
            if dot(normal, sub(p, r)) < edges.0.depth {
                edges.take(pair.overlap(normal), || normal);
            }
        }
    }
    Axes {
        face: face.0,
        edges: (edges.0.depth < face.0.depth).then_some(edges.0),
    }
}

/// A point or a segment, one of the two cores, against the box or hull that is the other. `None` if
/// the pair is not of that kind.
pub(super) fn round_core(pair: &Pair) -> Option<Axis> {
    let between = &pair.between;
    // In the frame of the polytope: the middle of the segment, and its half as a vector.
    let (solid, faces, middle, half) = if let Some(faces) = pair.b.core.faces() {
        let middle = between.turn_back(negated(between.shift));
        let half = between.turn_back([0.0, half_length(&pair.a.core)?, 0.0]);
        (&pair.b.core, faces, middle, half)
    } else {
        let half = between.turn([0.0, half_length(&pair.b.core)?, 0.0]);
        (&pair.a.core, pair.a.core.faces()?, between.shift, half)
    };
    let mut least = Least::new();
    for (f, normal) in faces.normals().iter().enumerate() {
        let near = dot(*normal, middle) - dot(*normal, half).abs();
        least.take(solid.face_reach(f) - near, || *normal);
    }
    for edge in faces.edges() {
        let [n0, n1] = edge.faces.map(|f| faces.normals()[usize::from(f)]);
        // The segment holds out the whole great circle square to it. The arc crosses it if its ends
        // are on two sides.
        let (d0, d1) = (dot(n0, half), dot(n1, half));
        if d0 * d1 >= 0.0 {
            continue;
        }
        let [p, q] = edge.ends.map(|k| solid.corner(k));
        let way = sub(q, p);
        let across = cross(way, half);
        let square = dot(across, across);
        if square < PARALLEL_EPS * dot(way, way) * dot(half, half) {
            continue;
        }
        // `e x s` is in the arc if `n0 . s > 0 > n1 . s`, as above.
        let normal = scaled(across, if d0 > 0.0 { 1.0 } else { -1.0 } / square.sqrt());
        if dot(normal, sub(p, middle)) < least.0.depth {
            let far = dot(normal, solid.corner(solid.support(normal)));
            least.take(far - dot(normal, middle), || normal);
        }
    }
    // Out of the polytope is from A to B if the polytope is A.
    let Axis { normal, depth } = least.0;
    let normal = if pair.b.core.faces().is_some() {
        negated(between.turn(normal))
    } else {
        normal
    };
    Some(Axis { normal, depth })
}

fn half_length(core: &Core) -> Option<f64> {
    match core {
        Core::Point => Some(0.0),
        Core::Segment(half) => Some(*half),
        Core::Box(_) | Core::Hull(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hull::HullAsset;
    use crate::narrow::oracle::{least_overlap, pair};
    use crate::shape::Geometry;
    use crate::testing::{KINDS, Rng, Two};
    use crate::vector::{add, along, larger, length, unit};
    use phys_math::Vec3;

    /// Two shapes with their centres near each other, or with a small overlap or gap.
    fn placed(rng: &mut Rng, kinds: [usize; 2], case: usize) -> Two {
        let sizes = [0, 1].map(|_| rng.size(0.05, 5.0));
        let mut two = rng.two(kinds, sizes, [0.3, 0.02][case % 2], ZERO);
        let small = smaller(sizes[0], sizes[1]);
        let way = if case.is_multiple_of(3) {
            scaled(rng.unit(), small * rng.range(0.0, 0.5))
        } else {
            let n = rng.unit();
            scaled(n, pair(&two).overlap(n) - small * rng.range(-0.02, 0.4))
        };
        two.b.frame.origin = two.a.frame.turn(way);
        two
    }

    fn check(pair: &Pair, found: Axis, rng: &mut Rng, at: &str) {
        // The planes of flat faces are off by some 4e-7 of the size; those of boxes are not.
        let room = match (&pair.a.core, &pair.b.core) {
            (Core::Hull(_), _) | (_, Core::Hull(_)) => 1e-5 * pair.size,
            _ => 1e-9 * pair.size,
        };
        let bad = |what: &str| -> ! { panic!("{at}: {what}\n{found:?}\n{pair:?}") };
        if (length(found.normal) - 1.0).abs() > 1e-12 {
            bad("the normal has not length 1");
        }
        if (pair.overlap(found.normal) - found.depth).abs() > 1e-12 * pair.size {
            bad("not the overlap along the normal");
        }
        // Where the cores are apart, one of the faces of `A - B` shows it, and an axis that is none
        // of these faces may show a wider gap. Two boxes try all of them.
        let least = least_overlap(pair);
        let two_boxes = matches!((&pair.a.core, &pair.b.core), (Core::Box(_), Core::Box(_)));
        if least > 0.0 || two_boxes {
            if (found.depth - least).abs() > room {
                bad(&format!("the least of all axes is {least}"));
            }
        } else if found.depth > room {
            bad(&format!("an overlap, and an axis parts them by {}", -least));
        }
        // And if they overlap, it is the least of all directions, not only of these.
        if least > 0.0 {
            for k in 0..200 {
                let near = add(found.normal, scaled(rng.unit(), [1.0, 1e-2][k % 2]));
                let n = [rng.unit(), unit(near).unwrap_or(found.normal)][k % 2];
                if pair.overlap(n) < found.depth - room {
                    bad(&format!("less along {n:?}"));
                }
            }
        }
    }

    #[test]
    fn two_boxes_against_every_axis() {
        let mut rng = Rng(621);
        let mut by_edges = 0;
        for case in 0..4_000 {
            let two = placed(&mut rng, [2, 2], case);
            let pair = pair(&two);
            let (Core::Box(a), Core::Box(b)) = (pair.a.core, pair.b.core) else {
                panic!("two boxes")
            };
            let found = boxes(&pair.between, a, b, f64::INFINITY);
            by_edges += usize::from(found.edges.is_some());
            let at = format!("case {case}");
            check(&pair, found.least(), &mut rng, &at);
            let slow = polytopes(
                &pair,
                pair.a.core.faces().unwrap(),
                pair.b.core.faces().unwrap(),
            );
            for (one, other) in [(found.face, slow.face), (found.least(), slow.least())] {
                assert!((one.depth - other.depth).abs() < 1e-9 * pair.size, "{at}");
            }
        }
        assert!(by_edges > 500, "{by_edges}");
    }

    /// `docs/phases/phase-06/PLAN.md` 4.4: with a limit of 1e-6 for the square of the sine, two long
    /// boxes that are turned by some 1e-4 against each other got depths that were wrong by
    /// millimetres.
    #[test]
    fn nearly_parallel_edges_are_not_skipped() {
        let mut rng = Rng(622);
        for case in 0..2_000 {
            let half = Vec3::new(5.0, 0.1, 0.1);
            let geometry = Geometry::Box { half_extents: half };
            let mut two = rng.two([2, 2], [1.0; 2], 0.3, ZERO);
            (two.a.geometry, two.b.geometry) = (geometry, geometry);
            two.b.frame = two.a.frame;
            // Turned about an axis square to the long one, by up to 1e-3.
            let turn = rng.size(1e-6, 1e-3);
            let away = unit(cross(AXES[0], rng.unit())).expect("a direction");
            let long = unit(along(AXES[0], away, turn)).expect("a direction");
            let up = unit(cross(long, rng.unit())).expect("a direction");
            let side = cross(long, up);
            let rows = [0, 1, 2].map(|i| [long[i], up[i], side[i]]);
            two.b.frame.rows = [0, 1, 2].map(|i| {
                [0, 1, 2].map(|j| {
                    (0..3)
                        .map(|k| two.a.frame.rows[i][k] * rows[k][j])
                        .sum::<f64>()
                })
            });
            let n = unit(cross(AXES[0], rng.unit())).expect("a direction");
            let way = add(
                scaled(n, pair(&two).overlap(n) - rng.range(0.0, 0.05)),
                [rng.range(-4.0, 4.0), 0.0, 0.0],
            );
            two.b.frame.origin = two.a.frame.turn(way);
            let pair = pair(&two);
            let (Core::Box(a), Core::Box(b)) = (pair.a.core, pair.b.core) else {
                panic!("two boxes")
            };
            check(
                &pair,
                boxes(&pair.between, a, b, f64::INFINITY).least(),
                &mut rng,
                &format!("case {case}, turned by {turn}"),
            );
        }
    }

    #[test]
    fn polytopes_and_round_cores_against_every_axis() {
        let mut rng = Rng(623);
        for case in 0..2_400 {
            let kinds = [
                [3, 3],
                [3, 2],
                [2, 3],
                [0, 3],
                [1, 3],
                [3, 1],
                [1, 2],
                [2, 0],
            ][case % 8];
            let two = placed(&mut rng, kinds, case / 8);
            let pair = pair(&two);
            let at = format!("case {case}, {} and {}", KINDS[kinds[0]], KINDS[kinds[1]]);
            let found = match (pair.a.core.faces(), pair.b.core.faces()) {
                (Some(a), Some(b)) => {
                    assert!(round_core(&pair).is_none());
                    polytopes(&pair, a, b).least()
                }
                _ => round_core(&pair).expect("a round core and a polytope"),
            };
            check(&pair, found, &mut rng, &at);
        }
    }

    /// A box as a hull has the same axes as the box.
    #[test]
    fn a_hull_with_the_corners_of_a_box_has_its_axes() {
        let mut rng = Rng(624);
        for case in 0..500 {
            let mut two = placed(&mut rng, [2, 2], case);
            let Geometry::Box { half_extents: h } = two.a.geometry else {
                panic!("a box")
            };
            let (want, size) = {
                let pair = pair(&two);
                let faces = [&pair.a.core, &pair.b.core].map(|c| c.faces().unwrap());
                (polytopes(&pair, faces[0], faces[1]), pair.size)
            };
            let corners: Vec<Vec3> = (0..8)
                .map(|k| {
                    let side = |bit: i32, h: f32| if k >> bit & 1 == 1 { h } else { -h };
                    Vec3::new(side(0, h.x), side(1, h.y), side(2, h.z))
                })
                .collect();
            two.hulls = vec![HullAsset::build(&corners).expect("a box")];
            two.a.geometry = Geometry::Hull { slot: 0 };
            let pair = pair(&two);
            let faces = [&pair.a.core, &pair.b.core].map(|c| c.faces().unwrap());
            let found = polytopes(&pair, faces[0], faces[1]);
            assert!((found.face.depth - want.face.depth).abs() < 1e-12 * size);
            assert!((found.least().depth - want.least().depth).abs() < 1e-12 * size);
        }
    }

    /// `MATH.md` 6.4: "Ties between equal axes go to the lower feature index". A replay depends on it. Two
    /// cubes of side 2 side by side, as boxes and as hulls, and a point in a cube: along each axis they
    /// overlap by 2 less the way between them, and the numbers here are exact.
    #[test]
    fn of_equal_axes_the_first_one_is_taken() {
        let corners: Vec<Vec3> = crate::testing::cube()
            .iter()
            .map(|p| Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32))
            .collect();
        let hulls = vec![HullAsset::build(&corners).expect("a hull")];
        let cuboid = Geometry::Box {
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        };
        let hull = Geometry::Hull { slot: 0 };
        let ball = Geometry::Sphere { radius: 0.25 };
        let ways = [-1.5, -0.5, 0.0, 0.5, 1.5];
        let mut ties = 0;
        for k in 0..125 {
            let way = [ways[k % 5], ways[k / 5 % 5], ways[k / 25]];
            for (a, b) in [
                (cuboid, cuboid),
                (hull, hull),
                (cuboid, hull),
                (hull, ball),
                (ball, cuboid),
            ] {
                let posed = |geometry, at: V3| crate::narrow::Posed {
                    geometry,
                    frame: crate::bounds::Frame::new(
                        Vec3::new(at[0] as f32, at[1] as f32, at[2] as f32),
                        phys_math::Quat::IDENTITY,
                    ),
                };
                let two = Two {
                    a: posed(a, ZERO),
                    b: posed(b, way),
                    hulls: hulls.clone(),
                };
                let pair = pair(&two);
                // The normals of the faces in their order: those of A, then those of B turned round.
                let of = |core: &Core| core.faces().map_or(vec![], |f| f.normals().to_vec());
                let mut normals = of(&pair.a.core);
                normals.extend(of(&pair.b.core).into_iter().map(negated));
                let depths: Vec<f64> = normals.iter().map(|n| pair.overlap(*n)).collect();
                let least = depths.iter().copied().fold(f64::INFINITY, smaller);
                let first = depths.iter().position(|d| *d == least).expect("one");
                let same = |n: &V3| *n == normals[first];
                ties += usize::from(
                    !normals
                        .iter()
                        .zip(&depths)
                        .all(|(n, d)| *d > least || same(n)),
                );

                let at = format!("{a:?} and {b:?}, {way:?} away");
                let found = match (pair.a.core.faces(), pair.b.core.faces()) {
                    (Some(faces_a), Some(faces_b)) => polytopes(&pair, faces_a, faces_b).least(),
                    _ => round_core(&pair).expect("a round one"),
                };
                assert_eq!((found.normal, found.depth), (normals[first], least), "{at}");
                if let (Core::Box(half_a), Core::Box(half_b)) = (&pair.a.core, &pair.b.core) {
                    let found = boxes(&pair.between, *half_a, *half_b, f64::INFINITY).least();
                    // The closed form asks an axis once, for the side on which B is.
                    let i = first / 2;
                    let mut normal = AXES[i];
                    if way[i] < 0.0 {
                        normal = negated(normal);
                    }
                    assert_eq!(
                        (found.normal, found.depth),
                        (normal, least),
                        "{at}, closed form"
                    );
                }
            }
        }
        assert!(ties > 250, "{ties}");
    }

    #[test]
    fn the_overlap_is_the_largest_way_out() {
        let mut rng = Rng(625);
        for case in 0..200 {
            let two = placed(&mut rng, [case % 4, case / 4 % 4], case);
            let pair = pair(&two);
            let n = rng.unit();
            let mut most = f64::NEG_INFINITY;
            for a in 0..pair.a.core.corner_count() {
                for b in 0..pair.b.core.corner_count() {
                    most = larger(most, dot(n, pair.difference(a, b).w));
                }
            }
            assert!((pair.overlap(n) - most).abs() <= 1e-14 * pair.size);
        }
    }
}
