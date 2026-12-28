//! The contact of a pair with a sphere or a capsule in it (`docs/spec/MATH.md` 6.1): one point, or two
//! where a capsule lies along the other shape.
//!
//! **Where the two points are.** At the ends of the stretch that the two shapes share. Both surfaces are
//! met on one line along the normal, so the two places of a point are always opposite each other. The
//! line goes through the end of an axis, or through the place where the axis leaves the face.
//!
//! **When one point is right.** Two points stand for the whole stretch only if one of them is as deep as
//! the pair. Two capsules that cross each other at a small angle are deepest in the middle, and then the
//! closest pair is the only point.

use super::LimitHits;
use super::clip::Outline;
use super::closest::{Closest, Ended, closest};
use super::cores::{Cores, cores_within, crossing};
use super::features::{Level, leaning_face, nearest};
use super::manifold::{LOWER_END, Manifold, SINGLE, Spot, UPPER_END, deepest_room};
use super::pair::{Convex, Core, Pair};
use crate::faces::Faces;
use crate::hull::MAX_HULL_CORNERS;
use crate::vector::{
    AXES, V3, along, cross, dot, larger, length, negated, scaled, square_to, sub, unit,
};

/// The sine of the angle between two axes that are side by side, at the most [PROPOSED].
const SIDE_BY_SIDE: f64 = 0.05;

/// Two points that are nearer to each other than this, in metres, are one place.
const ONE_PLACE: f64 = 1.0e-4;

/// The contact of a pair of which at least one is a sphere or a capsule. Two cores that are farther apart
/// than `enough` have none.
pub(super) fn round_contact(
    pair: &Pair,
    margin: f64,
    enough: f64,
    hits: &mut LimitHits,
) -> Manifold {
    if let Some(faces) = pair.a.core.faces() {
        Lying::new(pair, true, faces).contact(margin, enough, hits)
    } else if let Some(faces) = pair.b.core.faces() {
        Lying::new(pair, false, faces).contact(margin, enough, hits)
    } else {
        two_round(pair, margin, hits)
    }
}

fn half_of(core: &Core) -> f64 {
    match core {
        Core::Segment(half) => *half,
        _ => 0.0,
    }
}

/// How far the line from `p` along the unit vector `n` goes until it leaves the capsule for good; `None`
/// if it never meets it. All in the frame of the capsule. A sphere is a capsule with no half height.
fn leaves(half: f64, radius: f64, p: V3, n: V3) -> Option<f64> {
    // Square to the axis, everything is a circle.
    let nn = n[0] * n[0] + n[2] * n[2];
    let pn = p[0] * n[0] + p[2] * n[2];
    let pp = p[0] * p[0] + p[2] * p[2];
    let inside = pn * pn - nn * (pp - radius * radius);
    let upwards = if nn > 0.0 {
        if inside < 0.0 {
            return None;
        }
        let t = (inside.sqrt() - pn) / nn;
        let y = p[1] + t * n[1];
        if y.abs() <= half {
            return Some(t);
        }
        y > 0.0
    } else {
        n[1] > 0.0
    };
    // Through the ball at that end.
    let w = [p[0], p[1] - if upwards { half } else { -half }, p[2]];
    let wn = dot(w, n);
    let inside = wn * wn - (dot(w, w) - radius * radius);
    (inside >= 0.0).then(|| inside.sqrt() - wn)
}

/// Two of sphere and capsule.
fn two_round(pair: &Pair, margin: f64, hits: &mut LimitHits) -> Manifold {
    let found = closest(pair, hits);
    let normal = match found.ended {
        Ended::Touching => crossing(pair).normal,
        _ => scaled(found.from_b, -1.0 / found.distance),
    };
    let gap = found.distance - pair.a.radius - pair.b.radius;
    let mut contact = Manifold::new(normal);
    if gap > margin {
        return contact;
    }
    if let (Core::Segment(half_a), Core::Segment(half_b)) = (&pair.a.core, &pair.b.core) {
        side_by_side(pair, [*half_a, *half_b], margin, &mut contact);
    }
    if contact.least_gap() > gap + deepest_room(0.0) {
        contact = Manifold::new(normal);
        let back = pair.between.turn_back(normal);
        contact.push(Spot {
            on_a: along(found.on_a, normal, pair.a.radius),
            on_b: along(found.on_b, back, -pair.b.radius),
            gap,
            id: SINGLE,
        });
    }
    contact
}

/// The two ends of the stretch that two capsules share, if their axes are side by side. Each is an end
/// of one of the two axes, and the point is on the line along the normal through that end. So the points
/// are the same whichever capsule is the first.
fn side_by_side(pair: &Pair, [half_a, half_b]: [f64; 2], margin: f64, contact: &mut Manifold) {
    let (own, theirs) = (AXES[1], pair.between.turn(AXES[1]));
    let across = cross(own, theirs);
    if dot(across, across) >= SIDE_BY_SIDE * SIDE_BY_SIDE {
        return;
    }
    let normal = contact.normal;
    // Between the two axes, and square to the normal: seen along the normal, both lie along it.
    let sign = if dot(own, theirs) < 0.0 { -1.0 } else { 1.0 };
    let both = along(own, theirs, sign);
    let Some(way) = unit(along(both, normal, -dot(both, normal))) else {
        return;
    };
    let (reach_a, reach_b) = (half_a * dot(own, way), sign * half_b * dot(theirs, way));
    let middle = dot(pair.between.shift, way);
    // Which axis ends first, below and above. At one place, the first one.
    let ends = [
        (-reach_a, -half_a, middle - reach_b, -sign * half_b),
        (-reach_a, half_a, -middle - reach_b, sign * half_b),
    ];
    let stretch = ends
        .iter()
        .fold(0.0, |sum, (a, _, b, _)| sum - larger(*a, *b));
    if stretch < ONE_PLACE {
        return;
    }
    let back = pair.between.turn_back(normal);
    for ((a, end_a, b, end_b), id) in ends.into_iter().zip([LOWER_END, UPPER_END]) {
        let (in_a, in_b) = if a >= b {
            let p = [0.0, end_a, 0.0];
            (p, pair.between.turn_back(sub(p, pair.between.shift)))
        } else {
            let p = [0.0, end_b, 0.0];
            (pair.between.place(p), p)
        };
        let (Some(out_of_a), Some(out_of_b)) = (
            leaves(half_a, pair.a.radius, in_a, normal),
            leaves(half_b, pair.b.radius, in_b, negated(back)),
        ) else {
            continue;
        };
        let gap = -out_of_b - out_of_a;
        if gap <= margin {
            contact.push(Spot {
                on_a: along(in_a, normal, out_of_a),
                on_b: along(in_b, back, -out_of_b),
                gap,
                id,
            });
        }
    }
}

/// A sphere or a capsule at a box or a hull, in the frame of the latter, the **solid**.
struct Lying<'a> {
    pair: &'a Pair<'a>,
    solid_is_a: bool,
    solid: &'a Convex<'a>,
    faces: &'a Faces,
    half: f64,
    radius: f64,
    /// The lower and the upper end of the axis.
    axis: [V3; 2],
}

/// The contact normal: out of the solid, and in the axes of the round shape towards the solid.
#[derive(Clone, Copy)]
struct Ways {
    out: V3,
    into: V3,
}

impl<'a> Lying<'a> {
    fn new(pair: &'a Pair<'a>, solid_is_a: bool, faces: &'a Faces) -> Lying<'a> {
        let between = &pair.between;
        let (solid, round) = if solid_is_a {
            (&pair.a, &pair.b)
        } else {
            (&pair.b, &pair.a)
        };
        let half = half_of(&round.core);
        let axis = [-half, half].map(|y| {
            let end = [0.0, y, 0.0];
            if solid_is_a {
                between.place(end)
            } else {
                between.turn_back(sub(end, between.shift))
            }
        });
        Lying {
            pair,
            solid_is_a,
            solid,
            faces,
            half,
            radius: round.radius,
            axis,
        }
    }

    fn contact(&self, margin: f64, enough: f64, hits: &mut LimitHits) -> Manifold {
        let (normal, core_gap, found) = match cores_within(self.pair, enough, hits) {
            Cores::Apart(found) => {
                let normal = scaled(found.from_b, -1.0 / found.distance);
                (normal, found.distance, Some(found))
            }
            Cores::Meet(axes) => {
                let least = axes.least();
                (least.normal, -least.depth, None)
            }
        };
        let mut contact = Manifold::new(normal);
        let gap = core_gap - self.radius;
        if gap > margin {
            return contact;
        }
        let back = self.pair.between.turn_back(negated(normal));
        let ways = if self.solid_is_a {
            Ways {
                out: normal,
                into: back,
            }
        } else {
            Ways {
                out: back,
                into: normal,
            }
        };
        if self.half > 0.0 {
            self.along_a_face(ways, margin, &mut contact);
        }
        if contact.least_gap() > gap + deepest_room(self.pair.size) {
            contact = Manifold::new(normal);
            contact.push(self.single(ways, core_gap, found));
        }
        contact
    }

    /// The place on the axis at `part` of the way from the lower end to the upper: in the frame of the
    /// solid, and in that of the round shape.
    fn on_axis(&self, part: f64) -> (V3, V3) {
        let [p, q] = self.axis;
        let y = self.half * (2.0 * part - 1.0);
        (along(p, sub(q, p), part), [0.0, y, 0.0])
    }

    fn spot(&self, on_solid: V3, on_round: V3, gap: f64, id: u32) -> Spot {
        let (on_a, on_b) = if self.solid_is_a {
            (on_solid, on_round)
        } else {
            (on_round, on_solid)
        };
        Spot {
            on_a,
            on_b,
            gap,
            id,
        }
    }

    /// The ends of the part of the axis that is over the face the normal belongs to, if there is one.
    fn along_a_face(&self, ways: Ways, margin: f64, contact: &mut Manifold) {
        let core = &self.solid.core;
        let Some((face, _)) = leaning_face(core, self.faces, ways.out) else {
            return;
        };
        let Some(u) = square_to(ways.out) else {
            return;
        };
        let v = cross(ways.out, u);
        let seen = |p: V3| [dot(p, u), dot(p, v)];
        let corners = self.faces.sides(face).iter().map(|k| seen(core.corner(*k)));
        let outline: Outline<MAX_HULL_CORNERS> = Outline::new(corners);
        let Some((from, to)) = outline.part_over(self.axis.map(seen)) else {
            return;
        };
        let plane = self.faces.normals()[face];
        let ends = [(from, LOWER_END), (to, UPPER_END)].map(|(part, id)| {
            let (place, own) = self.on_axis(part);
            // From the axis to the face, and to the surface of the capsule; the face is out of the
            // solid, the capsule towards it.
            let to_face = (core.face_reach(face) - dot(plane, place)) / dot(plane, ways.out);
            let below = leaves(self.half, self.radius, own, ways.into).unwrap_or(self.radius);
            self.spot(
                along(place, ways.out, to_face),
                along(own, ways.into, below),
                -below - to_face,
                id,
            )
        });
        let whole = sub(self.axis[1], self.axis[0]);
        let seen = along(whole, ways.out, -dot(whole, ways.out));
        if length(seen) * (to - from) < ONE_PLACE {
            // A capsule that stands on its end, or that is over the face with its end only.
            let deeper = usize::from(ends[1].gap < ends[0].gap);
            contact.push(ends[deeper]);
            return;
        }
        for end in ends {
            if end.gap <= margin {
                contact.push(end);
            }
        }
    }

    /// The only point: the closest pair of the cores, or, where the axis cuts in, the place on the
    /// surface that is the nearest way out.
    fn single(&self, ways: Ways, core_gap: f64, found: Option<Closest>) -> Spot {
        let (part, on_solid) = if let Some(found) = found {
            let (on_solid, own) = if self.solid_is_a {
                (found.on_a, found.on_b)
            } else {
                (found.on_b, found.on_a)
            };
            let part = if self.half > 0.0 {
                0.5 + 0.5 * own[1] / self.half
            } else {
                0.5
            };
            (part, on_solid)
        } else {
            self.under_the_surface(ways.out, -core_gap)
        };
        // An end of the axis has the name of the end. A sphere has one point.
        let id = if self.half == 0.0 || part > 1e-6 && part < 1.0 - 1e-6 {
            SINGLE
        } else if part < 0.5 {
            LOWER_END
        } else {
            UPPER_END
        };
        let own = self.on_axis(part).1;
        self.spot(
            on_solid,
            along(own, ways.into, self.radius),
            core_gap - self.radius,
            id,
        )
    }

    /// Where the axis cuts in, and a move by `depth` along `out` lays it on the surface of the solid: the
    /// place on the axis, and the one on the surface. It is an end of the axis under a face, or where the
    /// axis is under an edge: whichever fits best.
    fn under_the_surface(&self, out: V3, depth: f64) -> (f64, V3) {
        let core = &self.solid.core;
        let mut best = (0.0, along(self.axis[0], out, depth));
        let mut least = core.off_the_surface(best.1);
        if self.half == 0.0 {
            return best;
        }
        let other = (1.0, along(self.axis[1], out, depth));
        let off = core.off_the_surface(other.1);
        if off < least {
            (best, least) = (other, off);
        }
        let level = Level::new(core, out, self.solid.reach);
        let whole = sub(self.axis[1], self.axis[0]);
        for edge in self.faces.edges() {
            if !level.holds(edge.ends) {
                continue;
            }
            let ends = edge.ends.map(|k| core.corner(k));
            // Not the nearest edge: on a side that is very thin the one at the back is level too, and
            // nearer.
            let near = nearest(ends, self.axis);
            let off = length(along(sub(near.on_second, near.on_first), out, depth));
            if off < least {
                let part = dot(sub(near.on_second, self.axis[0]), whole) / dot(whole, whole);
                (best, least) = ((part, near.on_first), off);
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bounds::Frame;
    use crate::narrow::oracle::{contact_is_right, pair};
    use crate::narrow::{Contact, Posed, contact, distance, penetration};
    use crate::shape::Geometry;
    use crate::testing::{Rng, Two};
    use crate::vector::{ZERO, add, smaller, wide};
    use phys_math::{Quat, Vec3};

    /// The contact of two shapes and the gap between them; below zero, their depth.
    fn ask(two: &Two, margin: f64) -> (Contact, f64) {
        let mut hits = LimitHits::default();
        let (a, b, hulls) = (&two.a, &two.b, &two.hulls);
        let gap = match penetration(a, b, hulls, &mut hits).expect("numbers") {
            Some(found) => -f64::from(found.depth),
            None => distance(a, b, hulls, &mut hits)
                .expect("numbers")
                .distance
                .into(),
        };
        let found = contact(a, b, margin, hulls, &mut hits).expect("numbers");
        assert_eq!(hits, LimitHits::default());
        assert!(!found.limit_hit);
        (found, gap)
    }

    fn swapped(two: &Two) -> Two {
        Two {
            a: two.b,
            b: two.a,
            hulls: two.hulls.clone(),
        }
    }

    /// A frame whose Y axis goes along `up`.
    fn upright(rng: &mut Rng, up: V3) -> [V3; 3] {
        let x = unit(cross(up, rng.unit())).expect("a direction");
        let z = cross(x, up);
        [0, 1, 2].map(|i| [x[i], up[i], z[i]])
    }

    /// Two shapes with a small gap or overlap, often with an axis that lies along a face or along the
    /// other axis, or leans from it by a little.
    fn lying(rng: &mut Rng, kinds: [usize; 2], case: usize) -> Two {
        let sizes = [0, 1].map(|_| rng.size(0.05, 5.0));
        let mut two = rng.two(kinds, sizes, [0.3, 0.05][case % 2], ZERO);
        let small = smaller(sizes[0], sizes[1]);
        let mut n = rng.unit();
        if !case.is_multiple_of(3) {
            // `n` in the axes of the first shape, and the axis of the round one square to it.
            let faces = pair(&two).a.core.faces().map(|f| f.normals().to_vec());
            let faces_b = pair(&two).b.core.faces().map(|f| f.normals().to_vec());
            let lean = match rng.below(3) {
                0 => 0.0,
                1 => rng.size(1e-7, 1e-2),
                _ => rng.size(1e-2, 0.2),
            };
            let square = |rng: &mut Rng, n: V3| {
                let way = unit(cross(n, rng.unit())).expect("a direction");
                unit(along(way, rng.unit(), lean)).expect("a direction")
            };
            if let Some(faces) = faces {
                n = faces[rng.below(faces.len())];
                let up = two.a.frame.turn(square(rng, n));
                two.b.frame.rows = upright(rng, up);
            } else if let Some(faces) = faces_b {
                let m = faces[rng.below(faces.len())];
                let up = two.b.frame.turn(square(rng, m));
                two.a.frame.rows = upright(rng, up);
                n = negated(two.a.frame.turn_back(two.b.frame.turn(m)));
            } else {
                n = unit(cross(AXES[1], rng.unit())).expect("a direction");
                let up = unit(along(AXES[1], rng.unit(), lean)).expect("a direction");
                let up = two.a.frame.turn(up);
                two.b.frame.rows = upright(rng, up);
            }
        }
        let gap = match rng.below(4) {
            0 => rng.range(-1e-6, 1e-6),
            1 => -rng.size(1e-5, 0.5) * small,
            _ => rng.range(-0.01, 0.03),
        };
        let radii = {
            let pair = pair(&two);
            pair.a.radius + pair.b.radius
        };
        let side = scaled(
            cross(n, rng.unit()),
            rng.range(0.0, 0.8) * larger(sizes[0], sizes[1]),
        );
        let way = add(scaled(n, pair(&two).overlap(n) + radii + gap), side);
        two.b.frame.origin = two.a.frame.turn(way);
        two
    }

    #[test]
    fn the_points_are_on_both_surfaces_and_the_same_in_both_orders() {
        const KINDS: [[usize; 2]; 12] = [
            [0, 0],
            [0, 1],
            [1, 0],
            [1, 1],
            [1, 1],
            [0, 2],
            [2, 0],
            [0, 3],
            [1, 2],
            [2, 1],
            [1, 3],
            [3, 1],
        ];
        let mut rng = Rng(641);
        let mut counts = [[0usize; 3]; KINDS.len()];
        let mut compared = 0;
        for case in 0..KINDS.len() * 1_500 {
            let number = case % KINDS.len();
            let two = lying(&mut rng, KINDS[number], case / KINDS.len());
            let margin = [0.02, 0.35][rng.below(2)];
            let at = format!("case {case}, {:?}, margin {margin}\n{two:?}", KINDS[number]);
            let (found, gap) = ask(&two, margin);
            let size = pair(&two).size;
            let hull = KINDS[number].contains(&3);
            let limits = (1e-5, if hull { 1e-6 * size } else { 0.0 });
            if let Err(wrong) = contact_is_right(&two, margin, gap, &found, limits) {
                panic!("{wrong}\n{found:?}\n{at}");
            }
            counts[number][found.count as usize] += 1;

            let (other, _) = ask(&swapped(&two), margin);
            // Two normals are right where an end is over an edge between two faces, or the like.
            let turned = add(wide(found.normal), wide(other.normal));
            if length(turned) > 1e-6 || (gap - margin).abs() < 1e-5 {
                continue;
            }
            compared += 1;
            let places = |c: &Contact, first: bool| -> Vec<V3> {
                let points = &c.points[..c.count as usize];
                let own = points.iter().map(|p| if first { p.on_a } else { p.on_b });
                own.map(wide).collect()
            };
            let near_the_margin = found.points[..found.count as usize]
                .iter()
                .chain(&other.points[..other.count as usize])
                .any(|p| (f64::from(p.separation) - margin).abs() < 1e-5);
            if near_the_margin {
                continue;
            }
            let (one, two) = (places(&found, true), places(&other, false));
            assert_eq!(one.len(), two.len(), "{found:?}\n{other:?}\n{at}");
            for p in &one {
                let near = two.iter().any(|q| length(sub(*p, *q)) < 2e-5);
                assert!(near, "{found:?}\n{other:?}\n{at}");
            }
        }
        println!("[none, one, two] points: {counts:?}; {compared} compared");
        assert!(compared > 10_000, "{compared}");
        for (kinds, count) in KINDS.iter().zip(counts) {
            assert!(count[1] > 100, "{kinds:?}: {count:?}");
            let two_points = kinds.contains(&1) && !kinds.contains(&0);
            assert_eq!(count[2] > 100, two_points, "{kinds:?}: {count:?}");
        }
    }

    fn posed(geometry: Geometry, at: V3, turn: [f32; 4]) -> Posed {
        let [x, y, z, w] = turn;
        let mut frame = Frame::new(Vec3::ZERO, Quat { x, y, z, w });
        frame.origin = at;
        Posed { geometry, frame }
    }

    /// Turned about Z by `angle`, so that a capsule's axis goes from Y towards -X.
    fn about_z(angle: f64) -> [f32; 4] {
        let (sin, cos) = phys_math::det::sin_cos((angle / 2.0) as f32);
        [0.0, 0.0, sin, cos]
    }

    /// How many points, their IDs and where they are along the X axis of the world, by hand.
    fn found(a: Posed, b: Posed) -> Vec<(u32, f64)> {
        let two = Two {
            a,
            b,
            hulls: Vec::new(),
        };
        let (contact, _) = ask(&two, 0.02);
        contact.points[..contact.count as usize]
            .iter()
            .map(|p| (p.feature, a.frame.to_world(wide(p.on_a))[0]))
            .collect()
    }

    fn assert_near(got: &[(u32, f64)], want: &[(u32, f64)]) {
        let same = |(g, w): (&(u32, f64), &(u32, f64))| g.0 == w.0 && (g.1 - w.1).abs() < 1e-5;
        assert!(
            got.len() == want.len() && got.iter().zip(want).all(same),
            "{got:?}, not {want:?}"
        );
    }

    /// A capsule of 1 m between its ends and a radius of 0.1 m on a floor of 4 by 4 m whose top is at
    /// Y = 0; and on another such capsule that lies on X.
    #[test]
    fn capsules_that_lie_stand_lean_and_cross() {
        const LYING: f64 = core::f64::consts::FRAC_PI_2;
        const DEGREE: f64 = LYING / 90.0;
        let capsule = Geometry::Capsule {
            half_height: 0.5,
            radius: 0.1,
        };
        let half_extents = Vec3::new(2.0, 0.5, 2.0);
        let floor = posed(
            Geometry::Box { half_extents },
            [0.0, -0.5, 0.0],
            about_z(0.0),
        );
        let lower = LOWER_END;
        let upper = UPPER_END;

        // Turned by 90 degrees about Z its lower end is at +X.
        let lying = |x: f64, y: f64| posed(capsule, [x, y, 0.0], about_z(LYING));
        assert_near(
            &found(floor, lying(0.0, 0.1)),
            &[(lower, 0.5), (upper, -0.5)],
        );
        assert_near(
            &found(floor, lying(0.0, 0.05)),
            &[(lower, 0.5), (upper, -0.5)],
        );
        // Over the edge of the floor at X = 2: the axis is there from 1.3 to 2.3.
        assert_near(
            &found(floor, lying(1.8, 0.11)),
            &[(lower, 2.0), (upper, 1.3)],
        );
        assert_near(&found(floor, lying(0.0, 0.13)), &[]);
        // On its end, and leaning by 5 degrees: 1 m times the sine is above the margin. The axis goes
        // from Y to (-sin 95, cos 95), so its upper end is the low one, at -X.
        let standing = posed(capsule, [0.3, 0.6, 0.0], about_z(0.0));
        assert_near(&found(floor, standing), &[(lower, 0.3)]);
        let (sin, cos) = phys_math::det::sin_cos((5.0 * DEGREE) as f32);
        let up = 0.1 + 0.5 * f64::from(sin);
        let leaning = posed(capsule, [0.0, up, 0.0], about_z(LYING + 5.0 * DEGREE));
        let x = -0.5 * f64::from(cos);
        assert_near(&found(floor, leaning), &[(upper, x)]);

        // On the other capsule, moved along it by 0.4: they share 0.6 m.
        let below = lying(0.0, 0.0);
        assert_near(
            &found(below, lying(0.4, 0.2)),
            &[(lower, 0.5), (upper, -0.1)],
        );
        // Half a turn: the same places, by the ends of the first one.
        let turned = posed(capsule, [0.4, 0.2, 0.0], about_z(-LYING));
        assert_near(&found(below, turned), &[(lower, 0.5), (upper, -0.1)]);
        // End to end.
        assert_near(&found(below, lying(1.21, 0.0)), &[(SINGLE, 0.6)]);
        // Crossing in the middle, seen from above, at a large angle and at 2 degrees: the ends are
        // 17 mm beside each other there and 1.5 mm higher, so they are not where the two meet.
        for angle in [40.0f64, 2.0] {
            let (sin, cos) = phys_math::det::sin_cos((angle * DEGREE) as f32);
            let mut crossing = lying(0.0, 0.2);
            let along_y = [f64::from(cos), 0.0, f64::from(sin)];
            crossing.frame.rows = upright(&mut Rng(1), along_y);
            assert_near(&found(below, crossing), &[(SINGLE, 0.0)]);
        }
    }

    #[test]
    fn a_line_leaves_a_capsule_where_the_surface_is() {
        let mut rng = Rng(642);
        let mut missed = 0;
        for _ in 0..20_000 {
            let (half, radius) = (rng.range(0.0, 2.0), rng.size(0.01, 1.0));
            let half = if rng.below(5) == 0 { 0.0 } else { half };
            let p = scaled(rng.unit(), rng.range(0.0, 2.0));
            let n = match rng.below(4) {
                0 => AXES[1],
                1 => negated(AXES[1]),
                _ => rng.unit(),
            };
            let axis = [[0.0, -half, 0.0], [0.0, half, 0.0]];
            let off = |t: f64| {
                let q = along(p, n, t);
                let found = nearest([q, q], axis);
                length(sub(found.on_first, found.on_second)) - radius
            };
            if let Some(t) = leaves(half, radius, p, n) {
                assert!(off(t).abs() < 1e-7, "{half} {radius} {p:?} {n:?}: {t}");
                assert!(off(t + 1e-3) > 0.0, "{half} {radius} {p:?} {n:?}: {t}");
            } else {
                missed += 1;
                for k in -400..=400 {
                    assert!(off(f64::from(k) / 100.0) > -1e-6);
                }
            }
        }
        assert!(missed > 1_000, "{missed}");
    }
}
