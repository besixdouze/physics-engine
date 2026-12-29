//! The closest points of two cores (`docs/spec/MATH.md` 6.1 and 6.3): closed forms for points and
//! segments, and the search of Gilbert, Johnson and Keerthi (GJK) where a box or a hull is in the
//! pair.
//!
//! **Source of the search:** E. Catto, "Computing Distance", GDC 2010 (VERIFIED in Phase 0, see
//! `MATH.md` 6.3); the method is of 1988. Written here from the mathematics. The two shapes are
//! apart by `d` where the origin is `d` away from the convex body `A - B`, the set of all
//! differences of a point of A and a point of B. The search holds a simplex of at most four corners
//! of that body, finds the point of the simplex nearest to the origin, and takes the corner of the
//! body that is farthest from there towards the origin into the simplex, until none is any nearer.
//!
//! **How it ends.** "Apart" needs its proof: no corner is nearer to the origin along the direction of the
//! nearest point than that point is. Without the proof each round brings the simplex nearer, so no round
//! comes twice, and there are at most [`GJK_MAX_ITER`] of them. Where rounding does not let a round come
//! nearer, the whole search is done again with twice the digits (`again.rs`).

use super::again::search_again;
use super::pair::{Core, Difference, Pair, TOUCH};
use super::{GJK_MAX_ITER, LimitHits};
use crate::vector::{AXES, V3, ZERO, along, cross, dot, length, negated, scaled, sub, within};

/// The search ends when the next corner is nearer to the origin by less than this share
/// (`MATH.md` 1 and 6.3).
pub(super) const GJK_REL_EPS: f64 = 1.0e-12;

/// A triangle whose normal is this short, as a share of the square of its sides, is a line: the
/// square of the sine of its angle at the first corner.
const LINE: f64 = 1.0e-24;

/// How a search ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ended {
    Apart,
    /// The cores touch or overlap.
    Touching,
    /// At [`GJK_MAX_ITER`] rounds. The points are points of the cores, and not the nearest ones.
    AtTheLimit,
    /// Apart by more than the caller asked for ([`closest_within`]). `distance` is then no more than the
    /// true one, and nothing else is known.
    Beyond,
}

/// The closest points of two cores.
#[derive(Clone, Copy, Debug)]
pub(super) struct Closest {
    pub(super) ended: Ended,
    /// From the point of B to the point of A, in the axes of A. If the cores are apart, its
    /// direction is as good as `f64` can say, also where the two points are nearly at one place.
    pub(super) from_b: V3,
    /// The length of `from_b`. If the cores touch, it is that of the last simplex and says nothing.
    pub(super) distance: f64,
    /// In the frame of A.
    pub(super) on_a: V3,
    /// In the frame of B.
    pub(super) on_b: V3,
    pub(super) rounds: u32,
    /// The corners of the two cores that the points are made of, as pairs; `corner_count` of them.
    /// None for a closed form.
    pub(super) corners: [[u8; 2]; 4],
    pub(super) corner_count: u8,
}

impl Closest {
    pub(super) fn new(ended: Ended, from_b: V3, on_a: V3, on_b: V3, rounds: u32) -> Closest {
        Closest {
            ended,
            from_b,
            distance: length(from_b),
            on_a,
            on_b,
            rounds,
            corners: [[0; 2]; 4],
            corner_count: 0,
        }
    }

    /// Apart by at least this.
    pub(super) fn beyond(distance: f64, rounds: u32) -> Closest {
        Closest {
            ended: Ended::Beyond,
            from_b: ZERO,
            distance,
            on_a: ZERO,
            on_b: ZERO,
            rounds,
            corners: [[0; 2]; 4],
            corner_count: 0,
        }
    }
}

/// The closest points of the cores of a pair. A search that stops at its limit is counted.
pub(super) fn closest(pair: &Pair, hits: &mut LimitHits) -> Closest {
    closest_within(pair, f64::INFINITY, hits)
}

/// The same, for a caller that needs no points of cores that are farther apart than `enough`: the search
/// ends as soon as one direction proves that they are.
pub(super) fn closest_within(pair: &Pair, enough: f64, hits: &mut LimitHits) -> Closest {
    let found = match (&pair.a.core, &pair.b.core) {
        (Core::Point | Core::Segment(_), Core::Point | Core::Segment(_)) => round(pair),
        _ => search(pair, enough),
    };
    hits.distance += u64::from(found.ended == Ended::AtTheLimit);
    found
}

/// Two points, a point and a segment, or two segments.
fn round(pair: &Pair) -> Closest {
    let half = |core: &Core| match core {
        Core::Segment(half) => *half,
        _ => 0.0,
    };
    let (half_a, half_b) = (half(&pair.a.core), half(&pair.b.core));
    let theirs = column(&pair.between.rows, 1);
    let (s, t) = segments(AXES[1], theirs, pair.between.shift, half_a, half_b);
    let on_a = [0.0, s, 0.0];
    let at_b = along(pair.between.shift, theirs, t);
    let from_b = sub(on_a, at_b);
    let ended = if length(from_b) <= TOUCH * pair.size {
        Ended::Touching
    } else {
        Ended::Apart
    };
    Closest::new(ended, from_b, on_a, [0.0, t, 0.0], 0)
}

fn column(rows: &[V3; 3], k: usize) -> V3 {
    [rows[0][k], rows[1][k], rows[2][k]]
}

/// Where on two segments the closest points are: the one along the unit vector `own` around the
/// origin, the other along the unit vector `theirs` around `center`, each half as long as said (0
/// for a point). Both numbers count from the middle of their segment.
///
/// Between two lines `s` and `t` come from the cross product and not from `1 - (u . v)^2`, which for
/// nearly parallel lines is the difference of two nearly equal numbers. Then each is made the foot of
/// the other on its own line, which also handles the ends. (C. Ericson, "Real-Time Collision
/// Detection", 2005, 5.1.9, describes the same quantities.)
pub(super) fn segments(own: V3, theirs: V3, center: V3, half_a: f64, half_b: f64) -> (f64, f64) {
    let across = cross(own, theirs);
    let sine2 = dot(across, across);
    let cosine = dot(own, theirs);
    let foot_a = |t: f64| within(dot(center, own) + t * cosine, -half_a, half_a);
    let foot_b = |s: f64| within(s * cosine - dot(center, theirs), -half_b, half_b);
    let start = if sine2 > 0.0 {
        within(dot(cross(center, theirs), across) / sine2, -half_a, half_a)
    } else {
        foot_a(0.0)
    };
    let t = foot_b(start);
    let s = foot_a(t);
    (s, foot_b(s))
}

/// Up to four corners of `A - B`, and how much of each makes the point nearest to the origin.
#[derive(Clone, Copy, Debug)]
struct Simplex {
    corners: [Difference; 4],
    shares: [f64; 4],
    count: usize,
    /// The point nearest to the origin.
    nearest: V3,
}

/// Some corners of a simplex by their places in it, with their shares, and the point they make.
#[derive(Clone, Copy, Debug)]
struct Part {
    places: [usize; 3],
    shares: [f64; 3],
    count: usize,
    nearest: V3,
}

impl Part {
    fn corner(place: usize, w: V3) -> Part {
        Part {
            places: [place, 0, 0],
            shares: [1.0, 0.0, 0.0],
            count: 1,
            nearest: w,
        }
    }

    fn nearer(self, other: Part) -> Part {
        let square = |part: &Part| dot(part.nearest, part.nearest);
        if square(&other) < square(&self) {
            other
        } else {
            self
        }
    }
}

/// The part of the segment from `p` to `q` that is nearest to the origin.
fn on_segment([i, j]: [usize; 2], p: V3, q: V3) -> Part {
    let edge = sub(q, p);
    let square = dot(edge, edge);
    let t = -dot(p, edge) / square;
    // For two corners at one place `t` is no number.
    if t.is_nan() || t <= 0.0 {
        return Part::corner(i, p);
    }
    if t >= 1.0 {
        return Part::corner(j, q);
    }
    // `p + t edge`, made square to the edge once more: the sum is off by the rounding of `p`, and
    // the direction of a short vector must not be (`MATH.md` 6.3).
    let point = along(p, edge, t);
    Part {
        places: [i, j, 0],
        shares: [1.0 - t, t, 0.0],
        count: 2,
        nearest: along(point, edge, -dot(point, edge) / square),
    }
}

/// The part of the triangle that is nearest to the origin.
fn on_triangle(places: [usize; 3], [a, b, c]: [V3; 3]) -> Part {
    let (ab, bc, ca) = (sub(b, a), sub(c, b), sub(a, c));
    let normal = cross(ab, negated(ca));
    let square = dot(normal, normal);
    let flat = square > LINE * dot(ab, ab) * dot(ca, ca);
    // The share of each corner is the area of the triangle that the foot of the origin makes with
    // the side across. The areas are measured along the sides, so a small triangle far away keeps
    // its digits.
    let areas = [
        dot(normal, cross(b, bc)),
        dot(normal, cross(c, ca)),
        dot(normal, cross(a, ab)),
    ];
    if flat && areas[0] > 0.0 && areas[1] > 0.0 && areas[2] > 0.0 {
        let sum = areas[0] + areas[1] + areas[2];
        return Part {
            places,
            shares: areas.map(|area| area / sum),
            count: 3,
            // From the normal and not from the sum of the corners (`MATH.md` 6.3).
            nearest: scaled(normal, dot(normal, a) / square),
        };
    }
    // Beyond a side whose area is not above zero. All three are asked if there is no area.
    let [i, j, k] = places;
    let mut best: Option<Part> = None;
    for (beyond, ends, p, q) in [
        (areas[2], [i, j], a, b),
        (areas[0], [j, k], b, c),
        (areas[1], [k, i], c, a),
    ] {
        if !flat || beyond <= 0.0 {
            let part = on_segment(ends, p, q);
            best = Some(best.map_or(part, |best| best.nearer(part)));
        }
    }
    best.unwrap_or(Part::corner(i, a))
}

/// The part of the tetrahedron that is nearest to the origin, or `None` if the origin is inside.
fn on_tetrahedron(w: [V3; 4]) -> Option<Part> {
    let volume = |p: V3, q: V3, r: V3| dot(p, cross(q, r));
    let whole = volume(sub(w[1], w[0]), sub(w[2], w[0]), sub(w[3], w[0]));
    let mut best: Option<Part> = None;
    // Each face with its corners so that the fourth corner is on the side that `whole` says.
    for places in [[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]] {
        let [p, q, r] = places.map(|k| w[k]);
        let height = -dot(cross(sub(q, p), sub(r, p)), p);
        // The origin on the other side than the fourth corner: the face can be the nearest. In a
        // tetrahedron with no volume every face can.
        let outside = if whole > 0.0 {
            height < 0.0
        } else if whole < 0.0 {
            height > 0.0
        } else {
            true
        };
        if outside {
            let part = on_triangle(places, [p, q, r]);
            best = Some(best.map_or(part, |best| best.nearer(part)));
        }
    }
    best
}

impl Simplex {
    fn new(first: Difference) -> Simplex {
        Simplex {
            corners: [first; 4],
            shares: [1.0, 0.0, 0.0, 0.0],
            count: 1,
            nearest: first.w,
        }
    }

    fn has(&self, corner: &Difference) -> bool {
        self.corners[..self.count]
            .iter()
            .any(|c| c.a == corner.a && c.b == corner.b)
    }

    /// The simplex with one more corner, cut down to the part that is nearest to the origin; `None`
    /// if the origin is inside it.
    fn with(&self, corner: Difference) -> Option<Simplex> {
        let mut corners = self.corners;
        corners[self.count] = corner;
        let w = corners.map(|c| c.w);
        let part = match self.count {
            1 => on_segment([0, 1], w[0], w[1]),
            2 => on_triangle([0, 1, 2], [w[0], w[1], w[2]]),
            _ => on_tetrahedron(w)?,
        };
        let mut next = Simplex {
            corners,
            shares: [0.0; 4],
            count: part.count,
            nearest: part.nearest,
        };
        for k in 0..part.count {
            next.corners[k] = corners[part.places[k]];
            next.shares[k] = part.shares[k];
        }
        Some(next)
    }

    fn points(&self, pair: &Pair) -> (V3, V3) {
        let (mut on_a, mut on_b) = (ZERO, ZERO);
        for (corner, share) in self.corners.iter().zip(self.shares).take(self.count) {
            on_a = along(on_a, pair.a.core.corner(corner.a), share);
            on_b = along(on_b, pair.b.core.corner(corner.b), share);
        }
        (on_a, on_b)
    }
}

fn search(pair: &Pair, enough: f64) -> Closest {
    // The first direction is the line between the two origins.
    let shift = pair.between.shift;
    let first = if dot(shift, shift) > 0.0 {
        shift
    } else {
        AXES[0]
    };
    // The farthest corner along any direction says how far the cores are apart along it at the least:
    // `ahead`, over the length of the direction, whose square is `square`.
    let enough2 = enough * enough;
    let beyond = |ahead: f64, square: f64, rounds: u32| {
        let proved = ahead > 0.0 && ahead * ahead > enough2 * square;
        proved.then(|| Closest::beyond(ahead / square.sqrt(), rounds))
    };
    let corner = pair.support(first);
    if let Some(apart) = beyond(-dot(first, corner.w), dot(first, first), 1) {
        return apart;
    }
    let mut simplex = Simplex::new(corner);
    let touch2 = TOUCH * pair.size * TOUCH * pair.size;
    let mut rounds = 1;
    let ended = loop {
        let v = simplex.nearest;
        let square = dot(v, v);
        if square <= touch2 {
            break Ended::Touching;
        }
        if rounds == GJK_MAX_ITER {
            break Ended::AtTheLimit;
        }
        rounds += 1;
        let corner = pair.support(negated(v));
        let ahead = dot(v, corner.w);
        if let Some(apart) = beyond(ahead, square, rounds) {
            return apart;
        }
        if square - ahead <= GJK_REL_EPS * square {
            break Ended::Apart;
        }
        // No proof, and yet nothing new: that is rounding, here and below.
        if simplex.has(&corner) {
            return search_again(pair);
        }
        let Some(next) = simplex.with(corner) else {
            break Ended::Touching;
        };
        if dot(next.nearest, next.nearest) >= square {
            return search_again(pair);
        }
        simplex = next;
    };
    let (on_a, on_b) = simplex.points(pair);
    Closest {
        corners: simplex.corners.map(|c| [c.a, c.b]),
        corner_count: simplex.count as u8,
        ..Closest::new(ended, simplex.nearest, on_a, on_b, rounds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::narrow::oracle::pair;
    use crate::testing::{KINDS, Rng};
    use crate::vector::{add, larger, smaller, unit};

    /// How far a point is outside a core, at the most.
    fn outside(core: &Core, p: V3) -> f64 {
        match core {
            Core::Point => length(p),
            Core::Segment(half) => length([p[0], p[1] - within(p[1], -half, *half), p[2]]),
            _ => {
                let faces = core.faces().expect("a polytope").normals();
                faces
                    .iter()
                    .enumerate()
                    .fold(f64::NEG_INFINITY, |most, (f, n)| {
                        larger(most, dot(*n, p) - core.face_reach(f))
                    })
            }
        }
    }

    /// Directions in which two shapes are most likely to be apart, and random ones.
    fn directions(pair: &Pair, rng: &mut Rng) -> Vec<V3> {
        let mut all: Vec<V3> = (0..50).map(|_| rng.unit()).collect();
        if let Some(faces) = pair.a.core.faces() {
            all.extend(faces.normals());
        }
        if let Some(faces) = pair.b.core.faces() {
            all.extend(
                faces
                    .normals()
                    .iter()
                    .map(|n| negated(pair.between.turn(*n))),
            );
        }
        all
    }

    /// The answer proves itself: the two points are points of the cores, and the plane between them
    /// parts the cores by as much as the points are apart. So no two points are nearer.
    fn prove(pair: &Pair, found: &Closest, at: &str) {
        let size = pair.size;
        let bad = |what: &str| -> ! { panic!("{at}: {what}\n{found:?}\n{pair:?}") };
        if outside(&pair.a.core, found.on_a) > 1e-12 * size
            || outside(&pair.b.core, found.on_b) > 1e-12 * size
        {
            bad("a point is not on its core");
        }
        let between = sub(found.on_a, pair.between.place(found.on_b));
        if length(sub(between, found.from_b)) > 1e-12 * size {
            bad("the points are not where the difference says");
        }
        if found.ended != Ended::Apart {
            return;
        }
        let Some(n) = unit(negated(found.from_b)) else {
            bad("apart by nothing")
        };
        let parted = -pair.overlap(n);
        if parted < found.distance * (1.0 - 1e-9) - 1e-13 * size {
            bad(&format!("the plane parts by {parted} only"));
        }
    }

    #[test]
    fn the_closest_points_prove_themselves() {
        let mut rng = Rng(611);
        let (mut apart, mut touching, mut at_the_limit, mut most) = (0, 0, 0, 0);
        for case in 0..16 * 600 {
            let kinds = [case % 4, case / 4 % 4];
            let sizes = [0, 1].map(|_| match case % 5 {
                0 => rng.size(1e-3, 1e3),
                _ => rng.size(0.05, 5.0),
            });
            let thin = [0.3, 0.3, 0.02][case % 3];
            let mut two = rng.two(kinds, sizes, thin, ZERO);
            let small = smaller(sizes[0], sizes[1]);
            let gap = match rng.below(5) {
                0 => rng.range(-1e-7, 1e-7),
                1 => rng.size(1e-9, 1e-3),
                2 => rng.size(1e-3, 3.0) * small,
                3 => -rng.size(1e-6, 1.0) * small,
                _ => rng.range(0.0, 0.03),
            };
            let at_one_place = pair(&two);
            let ways = directions(&at_one_place, &mut rng);
            let n = ways[rng.below(ways.len())];
            // Along `n` by the overlap and the gap, and a little to the side.
            let side = cross(n, rng.unit()).map(|x| x * rng.range(0.0, 0.5) * small);
            let way = if case % 7 < 2 {
                // Deep in each other: the centres are nearly at one place.
                rng.unit().map(|x| x * rng.range(0.0, 0.3) * small)
            } else {
                add(scaled(n, at_one_place.overlap(n) + gap), side)
            };
            two.b.frame.origin = two.a.frame.turn(way);

            let pair = pair(&two);
            let at = format!("case {case}, {} and {}", KINDS[kinds[0]], KINDS[kinds[1]]);
            let mut hits = LimitHits::default();
            let found = closest(&pair, &mut hits);
            prove(&pair, &found, &at);
            assert!(found.rounds <= GJK_MAX_ITER);
            assert_eq!(hits.distance, u64::from(found.ended == Ended::AtTheLimit));
            most = most.max(found.rounds);
            match found.ended {
                Ended::Apart => apart += 1,
                Ended::AtTheLimit => at_the_limit += 1,
                Ended::Beyond => panic!("{at}: left early, and nobody asked for it"),
                Ended::Touching => {
                    touching += 1;
                    for n in directions(&pair, &mut rng) {
                        let parted = -pair.overlap(n);
                        assert!(
                            parted <= 1e-11 * pair.size,
                            "{at}: touching, but {n:?} parts them by {parted}\n{pair:?}"
                        );
                    }
                }
            }
        }
        println!("{apart} apart, {touching} touching, {at_the_limit} at the limit, {most} rounds");
        assert!(apart > 4_000 && touching > 1_000 && at_the_limit < 20);
    }

    /// Two axes: against the nearest of many points of the two.
    #[test]
    fn two_segments_against_samples() {
        let mut rng = Rng(612);
        for case in 0..2_000 {
            let theirs = match case % 4 {
                0 => AXES[1],
                1 => [0.0, -1.0, 0.0],
                2 => unit([1e-9 * rng.range(-1.0, 1.0), 1.0, 1e-9]).expect("a direction"),
                _ => rng.unit(),
            };
            let center = rng.unit().map(|x| x * rng.range(0.0, 3.0));
            let halves = [rng.range(0.0, 2.0), rng.range(0.0, 2.0)];
            let halves = halves.map(|h| if rng.below(8) == 0 { 0.0 } else { h });
            let far = |s: f64, t: f64| length(sub([0.0, s, 0.0], along(center, theirs, t)));
            let (s, t) = segments(AXES[1], theirs, center, halves[0], halves[1]);
            assert!(s.abs() <= halves[0] && t.abs() <= halves[1]);
            let found = far(s, t);
            let place = |k: i32, half: f64| half * f64::from(k) / 20.0;
            for i in -20..=20 {
                for j in -20..=20 {
                    let sample = far(place(i, halves[0]), place(j, halves[1]));
                    assert!(
                        found <= sample + 1e-12,
                        "case {case}: {found} is not the least, {sample} is less\n\
                         {center:?} {theirs:?} {halves:?}"
                    );
                }
            }
        }
    }
}
