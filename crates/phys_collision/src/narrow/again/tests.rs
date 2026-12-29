//! What the second search is for (finding M1 of the Phase 6 gate review): no search says "apart" without its
//! proof, no hit is late, and the normal of a hit is that of the touch. Boxes, hulls and capsules of 0.3 mm
//! to 100 m against each other, down to a thousandth as thin as long, with corners, edges and faces that
//! meet.
//!
//! The judge is the arithmetic of `twofold.rs`, over every corner. That has a test of its own against
//! whole numbers.

use super::*;
use crate::bounds::Frame;
use crate::hull::HullAsset;
use crate::narrow::cast::{at, first_touch};
use crate::narrow::closest::closest;
use crate::narrow::{CAST_LEFT, CastStatus, LimitHits, Posed};
use crate::shape::Geometry;
use crate::testing::{Rng, cube, lens, prism};
use crate::vector::{
    V3, ZERO, add, cross as plain_cross, larger, length, narrow, scaled, smaller, square_to,
    sub as plain_sub, unit, wide,
};
use phys_math::{Quat, Vec3};

/// Half of the least and of the largest length of a shape: from 0.3 mm to 100 m.
const HALVES: [f64; 2] = [1.5e-4, 50.0];

/// What `f64` may do to a proof, as a share of the size of the pair. A corner of `A - B` is a sum of five
/// numbers of that size, and the proof is the difference of two products with such corners: some 30
/// roundings of 1.1e-16 at the most.
const ROOM: f64 = 4.0e-15;

/// The distance of the cores, down to 1e-19 of their size.
fn exact(pair: &Pair) -> Closest {
    search_to(pair, 1e-19 * pair.size)
}

/// The gap of the surfaces, and 0 if they touch or overlap. (The `distance` of cores that touch is only that
/// of the last simplex.)
fn gap(pair: &Pair) -> f64 {
    let found = exact(pair);
    match found.ended {
        Ended::Apart => larger(0.0, found.distance - pair.a.radius - pair.b.radius),
        Ended::Touching => 0.0,
        _ => panic!("the judge has no answer: {found:?}"),
    }
}

/// By how much the plane square to the found direction parts the cores less than the points are apart.
/// The true distance is between the two, so this is what is left to prove.
fn short(pair: &Pair, found: &Closest) -> f64 {
    let v = found.from_b.map(Twofold::from);
    let ahead = dot(&v, &Corner::least(pair, &v).w);
    (dot(&v, &v) - ahead).rounded() / found.distance
}

/// What came out of many cases.
#[derive(Clone, Debug, Default)]
pub(super) struct Tally {
    pub(super) apart: usize,
    touching: usize,
    /// "Touching", and they are apart by more than 1e-12 of their size.
    not_quite: usize,
    at_the_limit: usize,
    pub(super) hits: usize,
    misses: usize,
    at_the_start: usize,
    /// Hits and misses whose two shapes only pass within 1e-12 of their size.
    grazes: usize,
    pub(super) late: usize,
    wrong_normals: usize,
    failures: usize,
    /// The largest share of what is allowed.
    worst: f64,
    /// The distance less than the true one, as a share of the size.
    less: f64,
    first: Option<String>,
}

impl Tally {
    fn add(mut self, other: Tally) -> Tally {
        for (sum, more) in [
            (&mut self.apart, other.apart),
            (&mut self.touching, other.touching),
            (&mut self.not_quite, other.not_quite),
            (&mut self.at_the_limit, other.at_the_limit),
            (&mut self.hits, other.hits),
            (&mut self.misses, other.misses),
            (&mut self.at_the_start, other.at_the_start),
            (&mut self.grazes, other.grazes),
            (&mut self.late, other.late),
            (&mut self.wrong_normals, other.wrong_normals),
            (&mut self.failures, other.failures),
        ] {
            *sum += more;
        }
        self.worst = larger(self.worst, other.worst);
        self.less = larger(self.less, other.less);
        self.first = self.first.or(other.first);
        self
    }
}

/// What is wrong with the closest points of a pair, if anything is.
pub(super) fn judge_pair(pair: &Pair, tally: &mut Tally) -> Option<String> {
    let mut hits = LimitHits::default();
    let found = closest(pair, &mut hits);
    let (truth, second) = (exact(pair), search_again(pair));
    let size = pair.size;
    // The second search answers for every pair, also where nobody asks it.
    match second.ended {
        Ended::Apart if short(pair, &second) > GJK_REL_EPS * second.distance + 1e-15 * size => {
            return Some(format!("no proof of the second search: {second:?}"));
        }
        Ended::Apart | Ended::Touching => {}
        _ => return Some(format!("the second search has no answer: {second:?}")),
    }
    if hits.distance != u64::from(found.ended == Ended::AtTheLimit) {
        return Some(format!("{hits:?}, and {:?}", found.ended));
    }
    match found.ended {
        Ended::Apart => tally.apart += 1,
        Ended::Touching => {
            tally.touching += 1;
            let apart = truth.ended == Ended::Apart && truth.distance > (TOUCH + ROOM) * size;
            tally.not_quite += usize::from(apart);
            // Rounding, and no fault of a search that says it touches.
            let wrong = apart && truth.distance > 1e-10 * size;
            return wrong.then(|| format!("touching, but {:e} apart", truth.distance));
        }
        Ended::AtTheLimit => {
            tally.at_the_limit += 1;
            return None;
        }
        Ended::Beyond => return Some("left early, and nobody asked for it".into()),
    }
    // Two capsules have a closed form and no search. It is as good as a touch is.
    let room = if found.rounds == 0 { TOUCH } else { ROOM };
    let (left, allowed) = (
        short(pair, &found),
        GJK_REL_EPS * found.distance + room * size,
    );
    tally.worst = larger(tally.worst, left / allowed);
    if left > allowed {
        return Some(format!(
            "no proof: {left:e} m of {:e} are left",
            found.distance
        ));
    }
    // Never more than the true distance, so no step of a cast goes too far. For a needle the first search
    // can say a little less, and its two points are a little beside each other: far less than what an
    // `f32` of the answer rounds off, 6e-8.
    let less = truth.distance - found.distance;
    tally.less = larger(tally.less, less / size);
    let points = plain_sub(found.on_a, pair.between.place(found.on_b));
    let beside = length(plain_sub(points, found.from_b));
    let wrong = -less > allowed || less > 1e-8 * size || beside > 1e-8 * size;
    wrong.then(|| {
        let distances = (found.distance, truth.distance);
        format!("the distance and the true one: {distances:?}; points {beside:e} m beside")
    })
}

/// The first time from `from` on at which the shapes touch, if it is not after `until`. By the steps of a
/// cast, with all digits: none of them can go past the touch.
fn touch_time(pair: &Pair, motion: V3, from: f64, until: f64) -> Option<f64> {
    let mut time = from;
    for _ in 0..200 {
        let there = at(pair, motion, time);
        let found = exact(&there);
        let gap = found.distance - there.a.radius - there.b.radius;
        if found.ended != Ended::Apart || gap <= 1e-15 * there.size {
            break;
        }
        let closing = -plain_dot(motion, found.from_b) / found.distance;
        if closing <= 0.0 {
            return None;
        }
        time += gap / closing;
        if time > until {
            return None;
        }
    }
    Some(time)
}

/// The least gap between two times. On a straight way the gap is convex, so of two times between them the
/// one with the larger gap is on the far side of the least.
fn least_gap(pair: &Pair, motion: V3, [mut from, mut to]: [f64; 2]) -> f64 {
    let there = |time: f64| gap(&at(pair, motion, time));
    for _ in 0..60 {
        let third = (to - from) / 3.0;
        if there(from + third) < there(to - third) {
            to -= third;
        } else {
            from += third;
        }
    }
    there(0.5 * (from + to))
}

/// What is wrong with a cast, if anything is. `motion` is that of the first shape, in its own axes.
pub(super) fn judge_cast(pair: &Pair, motion: V3, tally: &mut Tally) -> Option<String> {
    let mut hits = LimitHits::default();
    let found = first_touch(pair, motion, &mut hits);
    let radii = pair.a.radius + pair.b.radius;
    let way = length(motion);
    // What a touch is, in metres.
    let touch = TOUCH * (pair.size + way);
    if found.status == CastStatus::Miss {
        tally.misses += 1;
        let time = touch_time(pair, motion, 0.0, 1.0 - touch / way);
        // Two corners can come together for one moment and never overlap. Rounding may call that a miss, but
        // not if they are still together a touch later.
        return time.and_then(|time| {
            if gap(&at(pair, motion, time + touch / way)) > 0.0 {
                tally.grazes += 1;
                return None;
            }
            Some(format!("a miss, but they touch at {time}"))
        });
    }
    if found.part > 0.0 {
        // A touch before the time that is given they are apart, and still come nearer. The gap of convex
        // shapes on a straight way is convex, so they did not touch before that either.
        let before = found.part - touch / plain_dot(motion, found.normal);
        let there = exact(&at(pair, motion, larger(0.0, before)));
        let apart = there.ended == Ended::Apart && there.distance > radii;
        if before > 0.0 && !(apart && plain_dot(motion, there.from_b) < 0.0) {
            tally.late += 1;
            let time = touch_time(pair, motion, 0.0, found.part);
            return Some(format!("late: at {}, the touch is at {time:?}", found.part));
        }
    }
    if found.status == CastStatus::IterationLimit {
        tally.at_the_limit += 1;
        return None;
    }
    if gap(pair) == 0.0 {
        tally.at_the_start += 1;
        return (found.part != 0.0).then(|| "they touch from the start".into());
    }
    let from = larger(0.0, found.part - touch / way);
    let Some(time) = touch_time(pair, motion, from, found.part + 1.1 * CAST_LEFT) else {
        tally.grazes += 1;
        let gap = least_gap(pair, motion, [found.part, found.part + CAST_LEFT]);
        return (gap > touch).then(|| format!("a hit, but they stay {gap:e} m apart"));
    };
    tally.hits += 1;
    // At the touch the planes square to the normal have the shapes on their two sides. An `f32` of the
    // normal keeps 6e-8 of the larger shape, and what is under 4e-6 of it is no fault of the search.
    let deep = at(pair, motion, time).overlap(found.normal) + radii;
    let (small, large) = (
        smaller(pair.a.reach, pair.b.reach),
        larger(pair.a.reach, pair.b.reach),
    );
    let allowed = larger(1e-3 * small, 4e-6 * large);
    tally.worst = larger(tally.worst, deep / allowed);
    let wrong = deep > allowed;
    tally.wrong_normals += usize::from(wrong);
    wrong.then(|| format!("at the touch {deep:e} m deep along the normal, of {small:e} m"))
}

/// How much of the length the two other measures are: a needle, a plate, or anything between.
fn thin(rng: &mut Rng) -> [f64; 2] {
    let least = rng.size(1e-3, 1.0);
    match rng.below(4) {
        0 => [least, least],
        1 => [least, 1.0],
        2 => [1.0, 1.0],
        _ => [least, rng.size(1e-3, 1.0)],
    }
}

/// The three half measures of a shape, the longest along any of the three axes.
fn measures(rng: &mut Rng) -> V3 {
    let (size, [p, q]) = (rng.size(HALVES[0], HALVES[1]), thin(rng));
    let mut all = [size, size * p, size * q];
    all.swap(0, rng.below(3));
    all
}

fn hull(rng: &mut Rng) -> HullAsset {
    let stretch = measures(rng);
    loop {
        let points = match rng.below(6) {
            0 => cube(),
            1 => prism(3 + rng.below(30), 1.0),
            2 => prism(3 + rng.below(6), 0.5),
            3 => lens(rng.size(0.03, 0.5)),
            4 => (0..4 + rng.below(3)).map(|_| rng.unit()).collect(),
            _ => (0..8 + rng.below(50)).map(|_| rng.unit()).collect(),
        };
        // One that is flat to the last bits of `f32` is refused.
        if let Ok(asset) = HullAsset::build(&rng.placed(&points, stretch, ZERO)) {
            return asset;
        }
    }
}

fn shape(rng: &mut Rng, hulls: &[HullAsset]) -> Geometry {
    let size = measures(rng);
    match rng.below(5) {
        0 => Geometry::Capsule {
            half_height: larger(size[0], size[1]) as f32,
            radius: smaller(size[0], size[1]) as f32,
        },
        1 | 2 => Geometry::Box {
            half_extents: narrow(size),
        },
        _ => Geometry::Hull {
            slot: rng.below(hulls.len()) as u32,
        },
    }
}

/// A rotation that takes the unit vector `from` to the unit vector `to`, with any turn around it.
fn turn_to(rng: &mut Rng, from: V3, to: V3) -> Quat {
    let mut axes = |x: V3| {
        let any = plain_cross(x, rng.unit());
        let y = unit(any).unwrap_or_else(|| square_to(x).expect("a side"));
        [x, y, plain_cross(x, y)]
    };
    let (p, q) = (axes(from), axes(to));
    let m = |i: usize, j: usize| q[0][i] * p[0][j] + q[1][i] * p[1][j] + q[2][i] * p[2][j];
    // The four ways to read a quaternion from a matrix; the one with the largest part is good.
    let (xx, yy, zz) = (m(0, 0), m(1, 1), m(2, 2));
    let (x, y, z) = (m(2, 1) - m(1, 2), m(0, 2) - m(2, 0), m(1, 0) - m(0, 1));
    let (xy, xz, yz) = (m(0, 1) + m(1, 0), m(0, 2) + m(2, 0), m(1, 2) + m(2, 1));
    let ways = [
        [1.0 + xx - yy - zz, xy, xz, x],
        [xy, 1.0 - xx + yy - zz, yz, y],
        [xz, yz, 1.0 - xx - yy + zz, z],
        [x, y, z, 1.0 + xx + yy + zz],
    ];
    let mut best = 0;
    for k in 1..4 {
        if ways[k][k] > ways[best][best] {
            best = k;
        }
    }
    // Twice the root of the largest part times 4 is its length; `to_rows_f64` needs none of 1.
    let [x, y, z, w] = ways[best].map(|part| (part / (2.0 * ways[best][best].sqrt())) as f32);
    Quat { x, y, z, w }
}

/// A direction out of a core, in its own axes: square to a face, between the two faces of an edge, or
/// any, which is mostly at a corner.
fn outward(rng: &mut Rng, core: &Core) -> V3 {
    let any = rng.unit();
    match (core.faces(), rng.below(3)) {
        (_, 0) => any,
        (Some(faces), 1) => {
            let edge = &faces.edges()[rng.below(faces.edges().len())];
            let [p, q] = edge.faces.map(|f| faces.normals()[usize::from(f)]);
            let share = rng.range(0.0, 1.0);
            unit(add(scaled(p, share), scaled(q, 1.0 - share))).unwrap_or(any)
        }
        (Some(faces), _) => faces.normals()[rng.below(faces.normals().len())],
        // Beside a capsule, and at its end.
        (None, 1) => unit([any[0], 0.0, any[2]]).unwrap_or(any),
        (None, _) => AXES[1],
    }
}

/// A place on the corner, the edge or the face of a core that is farthest along `d`.
fn farthest_place(rng: &mut Rng, core: &Core, d: V3, reach: f64) -> V3 {
    let corners: Vec<V3> = (0..core.corner_count()).map(|k| core.corner(k)).collect();
    let far = |p: &V3| plain_dot(*p, d);
    let most = corners.iter().map(far).fold(f64::NEG_INFINITY, larger);
    let near = corners.iter().filter(|p| far(p) >= most - 1e-6 * reach);
    let near: Vec<V3> = near.copied().collect();
    if rng.below(3) == 0 {
        return near[rng.below(near.len())];
    }
    let shares: Vec<f64> = near.iter().map(|_| rng.range(0.0, 1.0)).collect();
    let sum: f64 = shares.iter().sum();
    let parts = near.iter().zip(shares);
    parts.fold(ZERO, |place, (p, share)| {
        add(place, scaled(*p, share / sum))
    })
}

/// Two shapes with a corner, an edge or a face of the first at one of the second, `gap` apart, and the
/// direction from the first to the second.
fn meeting(rng: &mut Rng, hulls: &[HullAsset], gap: f64) -> (Posed, Posed, V3) {
    let turn = rng.quat();
    let posed = |geometry, turn| Posed {
        geometry,
        frame: Frame::new(Vec3::ZERO, turn),
    };
    let (a, mut b) = (
        posed(shape(rng, hulls), turn),
        posed(shape(rng, hulls), turn),
    );
    let beside = b;
    let mut hits = LimitHits::default();
    let cores = Pair::new(&a, &beside, 0.0, hulls, &mut hits).expect("a pair");
    let out = outward(rng, &cores.a.core);
    let n = a.frame.turn(out);
    // One time in four both are turned alike, so their faces and edges are side by side to the last bits.
    // Else a side of B is turned to A. Half of the time B is then a little out of the way.
    let mut other = turn;
    if rng.below(4) > 0 {
        let to_a = outward(rng, &cores.b.core);
        other = turn_to(rng, to_a, scaled(n, -1.0));
    }
    if rng.below(2) == 0 {
        let most = rng.size(1e-7, 1e-2);
        for part in [&mut other.x, &mut other.y, &mut other.z, &mut other.w] {
            *part += rng.range(-most, most) as f32;
        }
    }
    b.frame = Frame::new(Vec3::ZERO, other);
    let back = b.frame.turn_back(scaled(n, -1.0));
    let on_a = farthest_place(rng, &cores.a.core, out, cores.a.reach);
    let on_b = farthest_place(rng, &cores.b.core, back, cores.b.reach);
    let between = scaled(n, cores.a.radius + cores.b.radius + gap);
    b.frame.origin = plain_sub(add(a.frame.turn(on_a), between), b.frame.turn(on_b));
    (a, b, n)
}

/// A gap of 1e-11 m to 1 cm.
fn one_pair(rng: &mut Rng, hulls: &[HullAsset], tally: &mut Tally) -> Option<String> {
    let gap = rng.size(1e-11, 1e-2);
    let (a, b, _) = meeting(rng, hulls, gap);
    let pair = Pair::new(&a, &b, 0.0, hulls, &mut LimitHits::default()).expect("a pair");
    judge_pair(&pair, tally).map(|what| format!("{what}\n{a:?}\n{b:?}"))
}

/// Thrown 1 cm to 100 m, so that they meet as [`meeting`] has them, or would a little after the end.
fn one_cast(rng: &mut Rng, hulls: &[HullAsset], tally: &mut Tally) -> Option<String> {
    let (a, mut b, n) = meeting(rng, hulls, 0.0);
    let way = loop {
        let way = add(scaled(rng.unit(), rng.range(0.0, 3.0)), n);
        if plain_dot(way, n) > 0.01 * length(way) {
            break scaled(way, rng.size(1e-2, 100.0) / length(way));
        }
    };
    let motion = wide(narrow(way));
    b.frame.origin = add(b.frame.origin, scaled(motion, rng.range(0.02, 1.05)));
    let mut hits = LimitHits::default();
    let pair = Pair::new(&a, &b, length(motion), hulls, &mut hits).expect("a pair");
    judge_cast(&pair, a.frame.turn_back(motion), tally)
        .map(|what| format!("{what}\n{a:?}\n{b:?}\n{motion:?}"))
}

type Case = fn(&mut Rng, &[HullAsset], &mut Tally) -> Option<String>;

/// How many cases one table of hulls is for.
const BLOCK: usize = 250;

/// Every block has random numbers of its own, so what comes out does not depend on who does which.
fn block(number: usize, case: Case) -> Tally {
    let mut rng = Rng(630_000 + number as u64);
    let hulls: Vec<HullAsset> = (0..12).map(|_| hull(&mut rng)).collect();
    let mut tally = Tally::default();
    for _ in 0..BLOCK {
        if let Some(what) = case(&mut rng, &hulls, &mut tally) {
            tally.failures += 1;
            tally.first.get_or_insert(what);
        }
    }
    tally
}

/// The first 4,000 cases, or as many as `PHYS_WIDE_CASES` says. The numbers of the long runs are in
/// `docs/phases/phase-06/NOTES.md`.
fn all(name: &str, case: Case) -> Tally {
    let asked = std::env::var("PHYS_WIDE_CASES").ok();
    let cases = asked.map_or(4_000, |text| text.parse().expect("a number of cases"));
    let (blocks, threads) = (usize::div_ceil(cases, BLOCK), 8);
    let sum = std::thread::scope(|scope| {
        let part = |first: usize| {
            let mine = (first..blocks).step_by(threads);
            move || mine.fold(Tally::default(), |sum, k| sum.add(block(k, case)))
        };
        let parts: Vec<_> = (0..threads).map(|k| scope.spawn(part(k))).collect();
        let parts = parts.into_iter().map(|part| part.join().expect("no panic"));
        parts.fold(Tally::default(), Tally::add)
    });
    println!("{} {name}: {sum:?}", blocks * BLOCK);
    let first = sum.first.as_deref().unwrap_or_default();
    assert_eq!(sum.failures, 0, "failures; one is: {first}");
    sum
}

/// `MATH.md` 6.2 for this search too: of equally far corners the one with the lowest index, as the first
/// search takes it.
#[test]
fn of_equally_far_corners_the_lowest_one_is_taken_here_too() {
    let corners: Vec<Vec3> = cube().into_iter().map(narrow).collect();
    let asset = HullAsset::build(&corners).expect("a hull");
    let cores = [
        Core::Segment(0.5),
        Core::Box([1.0, 2.0, 1.0]),
        Core::Hull(&asset),
    ];
    const PARTS: [f64; 5] = [-2.0, -1.0, 0.0, 1.0, 2.0];
    for core in cores {
        for k in 0..PARTS.len().pow(3) {
            let v = [PARTS[k % 5], PARTS[k / 5 % 5], PARTS[k / 25]];
            let least = least_far(&core, &v.map(Twofold::from));
            assert_eq!(
                least,
                core.support(scaled(v, -1.0)),
                "{core:?} against {v:?}"
            );
        }
    }
}

#[test]
fn apart_is_always_proven() {
    let sum = all("pairs", one_pair);
    assert!(sum.apart > 3_000 && sum.touching > 50, "{sum:?}");
    assert_eq!(sum.at_the_limit, 0);
}

#[test]
fn no_hit_is_late_and_its_normal_is_that_of_the_touch() {
    let sum = all("casts", one_cast);
    assert!(sum.hits > 3_000 && sum.misses > 100, "{sum:?}");
}
