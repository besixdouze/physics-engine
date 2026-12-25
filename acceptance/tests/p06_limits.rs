//! AT-06-03 (gate item G6.3; `docs/spec/ACCEPTANCE.md`, Phase 6): what the narrow-phase functions
//! do with a million pairs, many of them made to be hard: they return within their limits, and
//! what did not converge says so. And what they do with numbers that are no numbers: they refuse,
//! by name, and count it.
//!
//! The functions are called directly; nothing is stepped.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p06.rs"]
mod p06;
#[path = "support/p06_hard.rs"]
mod p06_hard;

use p03::num::*;
use p03::rng::{Rng, seeds};
use p06::distance::{gap, segments};
use p06::engine::{Pair, Table, points, v3, vec3};
use p06::shapes::*;
use p06_hard::LONG_WAY;
use phys_collision::{
    CastStatus, DistanceStatus, Frame, GJK_MAX_ITER, Geometry, LimitHits, PairError, Posed,
    SPECULATIVE_MARGIN, TOI_MAX_ITER,
};
use phys_math::{Quat, Vec3};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

/// AT-06-03: "1e6 random and adversarial pairs". Together for the fixed seeds.
const PAIRS: usize = 1_000_000;
/// One piece of work.
const BLOCK: usize = 2_000;
/// AT-06-03: "under a wall-clock guard". One block takes far less than a second, so this says "it
/// hangs" and not "it is slow".
const GUARD: Duration = Duration::from_secs(300);
/// An answer that is not flagged is held to AT-06-01's tolerance, plus the rounding of its points
/// to `f32`.
const SHARE: f64 = 1.0e-4;
const LENGTH: f64 = 2.0e-5;

/// What a pair is made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hard {
    /// Random shapes of AT-06-01, near each other.
    Random,
    /// Faces or edges side by side to the last bits, at a gap or an overlap of nearly nothing.
    Aligned,
    /// Sizes from a thousandth of a millimetre to a thousand kilometres, mixed.
    Ratio,
    /// Sizes below the smallest normal `f32`.
    Subnormal,
    /// Two hulls of 64 corners that lie on nearly flat caps, back to back.
    Lenses,
    /// Two hulls between which a search from corner to corner has a long way to go.
    LongWay,
    /// Up to a million times as long as wide.
    Slivers,
    /// The same place, often the same shape.
    SamePlace,
}

const HARD: [Hard; 6] = [
    Hard::Random,
    Hard::Aligned,
    Hard::Ratio,
    Hard::Subnormal,
    Hard::Slivers,
    Hard::SamePlace,
];

/// Each kind has many thousands of pairs. Those of hulls with many corners take a hundred times
/// as long as the others, so they are one in 40 each.
fn kind_of(index: usize) -> Hard {
    match index % 40 {
        0 => Hard::Lenses,
        1 => Hard::LongWay,
        k => HARD[k % HARD.len()],
    }
}

/// The shapes of a seed, made once: a hull takes longer to build than to test.
struct Pool {
    plain: Vec<Shape>,
    lenses: Vec<Shape>,
    long_way: Vec<[Shape; 2]>,
    table: Table,
}

impl Pool {
    fn new(seed: u64) -> Pool {
        let mut rng = Rng::new(seed, 0x0603_0000);
        let mut plain = Vec::new();
        for k in 0..64 {
            let form = [Form::Plain, Form::Needle, Form::Plate][k / 4 % 3];
            let size = rng.log_range(SMALLEST, LARGEST);
            plain.push(shape_of(&mut rng, KINDS[k % 4], size, form));
        }
        let lenses: Vec<Shape> = (0..6).map(|_| lens(&mut rng)).collect();
        let long_way: Vec<[Shape; 2]> = LONG_WAY
            .iter()
            .map(|pair| pair.map(|corners| in_any_order(&mut rng, corners)))
            .collect();
        let hulls = plain.iter().chain(&lenses).chain(long_way.iter().flatten());
        let table = Table::new(hulls);
        Pool {
            plain,
            lenses,
            long_way,
            table,
        }
    }
}

/// The corners in another order, so that no search begins where another one did.
fn in_any_order(rng: &mut Rng, corners: &[[f32; 3]]) -> Shape {
    let mut corners: Vec<V3> = corners.iter().map(|p| v3_of(*p)).collect();
    for k in (1..corners.len()).rev() {
        corners.swap(k, rng.int(0, k as i64) as usize);
    }
    Shape::hull(&corners)
}

/// 64 corners on two nearly flat caps.
fn lens(rng: &mut Rng) -> Shape {
    let size = rng.log_range(0.1, 5.0);
    let bulge = rng.log_range(1e-3, 0.3);
    let rings = [(1usize, 0.0), (7, 0.35), (11, 0.65), (13, 1.0)];
    let mut points = Vec::new();
    for side in [-1.0, 1.0] {
        for (count, r) in rings {
            let start = rng.range(0.0, std::f64::consts::TAU);
            for k in 0..count {
                let angle = start + std::f64::consts::TAU * k as f64 / count as f64;
                let y = side * (0.02 + bulge * (1.0 - r * r));
                points.push(scale([r * angle.cos(), y, r * angle.sin()], size));
            }
        }
    }
    Shape::hull(
        &points
            .iter()
            .map(|p| v3_of(v3_to_f32(*p)))
            .collect::<Vec<V3>>(),
    )
}

fn sized(rng: &mut Rng, kind: i64, size: f64, thin: f64) -> Shape {
    match kind {
        0 => Shape::sphere(size),
        1 => Shape::capsule(size, size * thin),
        _ => {
            let mut h = [
                size,
                size * thin,
                size * if rng.int(0, 1) == 0 { thin } else { 1.0 },
            ];
            h.rotate_left(rng.int(0, 2) as usize);
            Shape::cuboid(h)
        }
    }
}

fn hard_pair(rng: &mut Rng, pool: &Pool, hard: Hard) -> (Placed, Placed) {
    let any = |rng: &mut Rng, of: &[Shape]| of[rng.int(0, of.len() as i64 - 1) as usize].clone();
    let (a, b) = match hard {
        Hard::Ratio => {
            let mut one = || {
                let (kind, size) = (rng.int(0, 2), rng.log_range(1e-6, 1e6));
                sized(rng, kind, size, 0.5)
            };
            (one(), one())
        }
        Hard::Subnormal => {
            // Subnormal `f32` lie below 1.2e-38; the smallest is 1.4e-45.
            let (kind, size) = (rng.int(0, 2), rng.log_range(1.5e-45, 1e-38));
            let small = sized(rng, kind, size, 1.0);
            let other = if rng.int(0, 1) == 0 {
                any(rng, &pool.plain)
            } else {
                let (kind, size) = (rng.int(0, 2), rng.log_range(1.5e-45, 1e-38));
                sized(rng, kind, size, 1.0)
            };
            if rng.int(0, 1) == 0 {
                (small, other)
            } else {
                (other, small)
            }
        }
        Hard::Lenses => (any(rng, &pool.lenses), any(rng, &pool.lenses)),
        Hard::LongWay => {
            let [a, b] = pool.long_way[rng.int(0, 3) as usize].clone();
            if rng.int(0, 1) == 0 { (a, b) } else { (b, a) }
        }
        Hard::Slivers => {
            let mut one = || {
                let (kind, size) = (rng.int(1, 2), rng.log_range(0.1, 10.0));
                let thin = rng.log_range(1e-6, 1e-2);
                sized(rng, kind, size, thin)
            };
            (one(), one())
        }
        Hard::SamePlace if rng.int(0, 1) == 0 => {
            let a = any(rng, &pool.plain);
            (a.clone(), a)
        }
        _ => (any(rng, &pool.plain), any(rng, &pool.plain)),
    };
    let place = [
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
    ];
    let place = scale(place, [0.0, 1.0, 1_000.0][rng.int(0, 2) as usize]);
    let a = Placed::new(a, place, rng.quat());
    if hard == Hard::LongWay {
        // The corners of the two are in one frame.
        return (a.clone(), Placed::new(b, a.pos, q4_of(a.rot32)));
    }
    if hard == Hard::SamePlace {
        let rot = if rng.int(0, 1) == 0 {
            q4_of(a.rot32)
        } else {
            rng.quat()
        };
        return (a.clone(), Placed::new(b, a.pos, rot));
    }
    let (rot, away) = if hard == Hard::Aligned || hard == Hard::Lenses {
        // A face of the one against a face of the other, or an edge along an edge.
        let own = direction(rng, &a.shape, hard == Hard::Lenses);
        let other = direction(rng, &b, hard == Hard::Lenses);
        let target = scale(mat_vec(a.rot, own), -1.0);
        let spin = qexp(scale(target, rng.range(0.0, std::f64::consts::TAU)));
        (qmul(spin, onto(other, target)), scale(target, -1.0))
    } else {
        (rng.quat(), rng.unit_vec())
    };
    let b = Placed::new(b, a.pos, rot);
    let (size_a, size_b) = (a.ball().1, b.ball().1);
    let gap = match rng.int(0, 3) {
        0 => rng.range(-1e-7, 1e-7),
        1 => -rng.log_range(1e-6, 1.0) * size_a.min(size_b),
        2 => rng.log_range(1e-6, 1.0) * size_a.max(size_b),
        _ => rng.range(0.0, 0.03),
    };
    let side = scale(
        cross(away, rng.unit_vec()),
        rng.range(0.0, 1.0) * size_a.min(size_b),
    );
    let to = add(
        b.pos,
        add(scale(away, overlap_along(&a, &b, away) + gap), side),
    );
    (a, Placed::new(b.shape, to, rot))
}

fn direction(rng: &mut Rng, shape: &Shape, axis: bool) -> V3 {
    match shape.poly() {
        Some(poly) if !axis => poly.faces[rng.int(0, poly.faces.len() as i64 - 1) as usize].normal,
        _ if rng.int(0, 1) == 0 => [0.0, 1.0, 0.0],
        _ => [0.0, -1.0, 0.0],
    }
}

/// What the calls of a block did.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    pairs: usize,
    apart: usize,
    by_the_oracle: usize,
    distance_flags: u64,
    cast_flags: u64,
    tangent_flags: u64,
    most_rounds: u32,
    most_cast_rounds: u32,
}

/// Whether a point (world) is in a shape, to within `room`.
fn holds(p: &Placed, x: V3, room: f64) -> bool {
    match p.shape.poly() {
        Some(poly) => {
            let local = p.to_local(x);
            poly.faces
                .iter()
                .all(|f| dot(f.normal, sub(local, poly.corners[f.corners[0]])) <= room)
        }
        None => {
            let core = p.core();
            let (near, _) = segments(core[0], core[core.len() - 1], x, x);
            norm(sub(x, near)) <= p.radius() + room
        }
    }
}

/// A shape smaller than a millionth of a millimetre is a point to the oracle: in world
/// coordinates its corners would all be the same number.
fn as_a_point(p: &Placed) -> Placed {
    if p.ball().1 > 1e-9 {
        return p.clone();
    }
    Placed::new(Shape::sphere(0.0), p.pos, IDENTITY_Q)
}

/// Calls everything with one pair and checks what an answer says about itself.
fn check(table: &Table, a: &Placed, b: &Placed, seen: &mut Seen, at: &str) {
    let pair = table.pair(a, b);
    let mut hits = LimitHits::default();
    let d = pair.distance(&mut hits);
    let flags = hits.distance;
    let bad = |what: &str| -> ! { panic!("{at}: {what}\n{d:?}\n{a:?}\n{b:?}") };
    if d.iterations > GJK_MAX_ITER {
        bad("more rounds than the limit");
    }
    let flagged = d.status == DistanceStatus::IterationLimit;
    if flagged && flags != 1 || !flagged && flags != 0 && d.status != DistanceStatus::Overlapping {
        bad("the flag and the counter do not agree");
    }
    seen.pairs += 1;
    seen.distance_flags += flags;
    seen.most_rounds = seen.most_rounds.max(d.iterations);
    let far = f64::from(d.distance);
    if !(far >= 0.0 && far.is_finite()) {
        bad("not a distance");
    }
    // The points are rounded to `f32` in the frames of their shapes.
    let size =
        a.ball().1 + b.ball().1 + norm(sub(a.pos, a.ball().0)) + norm(sub(b.pos, b.ball().0));
    let room = SHARE * far + LENGTH + 4.0 * ulp32(size);
    if d.status != DistanceStatus::Overlapping {
        // The two points are in the shapes, so the true distance is no more than theirs.
        let (p, q) = (a.to_world(v3(d.on_a)), b.to_world(v3(d.on_b)));
        let way = sub(q, p);
        if !(holds(a, p, room) && holds(b, q, room) && within((norm(way) - far).abs(), room)) {
            bad("the points are not on the shapes, or not that far apart");
        }
        // The plane between them parts the shapes by as much, so it is no less. The rounding of
        // the points turns the plane a little, and at the far end of a shape that is a length.
        let turned = 4.0 * ulp32(size) / far;
        if !flagged && turned < 1e-3 {
            let along = -overlap_along(a, b, scale(way, 1.0 / norm(way)));
            if !within(far - along, 2.0 * room + turned * size) {
                bad("not the least distance, and no flag");
            }
        }
        seen.apart += 1;
    }

    // Where the gap is too small for that, and for "overlapping", the oracle itself. It is too slow
    // for every pair.
    if seen.pairs.is_multiple_of(16) && !flagged {
        let want = gap(&as_a_point(a), &as_a_point(b)).distance;
        if !within((far - want).abs(), SHARE * want + room) {
            panic!("{at}: the distance is {far}, not {want}, and there is no flag\n{a:?}\n{b:?}");
        }
        seen.by_the_oracle += 1;
    }

    let before = hits;
    let depth = pair.penetration(&mut hits);
    if let Some(p) = depth {
        let n = v3(p.normal);
        let along = overlap_along(a, b, n);
        let deep = f64::from(p.depth);
        if !within((norm(n) - 1.0).abs(), 1e-6)
            || !within(-deep, 0.0)
            || !within(
                (along - deep).abs(),
                SHARE * deep + LENGTH + 4.0 * ulp32(size),
            )
        {
            panic!("{at}: the depth is not what a move along the normal needs: {p:?}, {along}");
        }
        if p.limit_hit != (hits.distance > before.distance) {
            panic!("{at}: the flag and the counter do not agree: {p:?}");
        }
        // Not both apart and overlapping.
        if far > 2.0 * room && !flagged {
            bad("a depth for shapes that are apart");
        }
    } else if d.status == DistanceStatus::Overlapping && hits == before {
        // Neither apart nor overlapping: only at a touch, where a direction has no overlap left.
        let touch = pair.contact(SPECULATIVE_MARGIN, &mut hits);
        let gap = f64::from(touch.points[0].separation);
        if touch.count == 0 || !within(gap.abs(), room) {
            bad("said to overlap, but with no depth");
        }
    }

    let before = hits;
    let contact = pair.contact(SPECULATIVE_MARGIN, &mut hits);
    if contact.limit_hit != (hits.distance > before.distance) {
        panic!("{at}: the flag and the counter do not agree: {contact:?}");
    }
    for p in points(&contact, a, b) {
        if !(p.separation.is_finite() && max_abs(p.on_a).is_finite() && max_abs(p.on_b).is_finite())
        {
            panic!("{at}: not a contact point: {p:?}");
        }
    }
    let near = d.status == DistanceStatus::Overlapping || far < SPECULATIVE_MARGIN - room;
    // Flagged or not: the two points of a distance that did not converge are in the shapes too, so
    // these are no farther apart than it says.
    if near && contact.count == 0 {
        bad("no contact");
    }
}

/// Casts one shape past the other so that it nearly touches: the hardest case for a search that
/// goes from one time to the next.
fn check_cast(rng: &mut Rng, table: &Table, a: &Placed, b: &Placed, seen: &mut Seen, at: &str) {
    let across = rng.unit_vec();
    let along = unit(cross(across, rng.unit_vec()));
    let reach = a.ball().1 + b.ball().1;
    let length = rng.log_range(0.1, 100.0) * reach;
    // `b` just beyond `a`, as seen square to the motion.
    let miss = [0.0, 1.0, -1.0][rng.int(0, 2) as usize] * rng.log_range(1e-9, 1e-2) * reach;
    let beside = Placed::new(b.shape.clone(), a.pos, q4_of(b.rot32));
    let to = add(
        a.pos,
        scale(across, overlap_along(a, &beside, across) + miss),
    );
    let b = Placed::new(
        b.shape.clone(),
        add(to, scale(along, 0.5 * length)),
        q4_of(b.rot32),
    );
    let motion = v3_to_f32(scale(along, length));
    let mut hits = LimitHits::default();
    let cast = table.pair(a, &b).cast(motion, &mut hits);
    seen.cast_flags += hits.cast;
    seen.most_cast_rounds = seen.most_cast_rounds.max(cast.iterations);
    let flagged = cast.status == CastStatus::IterationLimit;
    let bad = |what: &str| -> ! { panic!("{at}: {what}\n{cast:?}\n{motion:?}\n{a:?}\n{b:?}") };
    if cast.iterations > TOI_MAX_ITER {
        bad("more rounds than the limit");
    }
    if hits.cast != u64::from(flagged) {
        bad("the flag and the counter do not agree");
    }
    if !(0.0..=1.0).contains(&cast.fraction) {
        bad("not a part of the motion");
    }
}

/// Casts a sphere past another so that the two touch in one point at half the way and are apart
/// before and after. Radii and places are powers of two, so nothing here is rounded. Near the
/// touch each step of a search only halves the way that is left. The largest radius is
/// 6.9e10 m.
///
/// The search may find the touch or say that it gave up. "Miss" is wrong: they do touch, and a
/// search that has not come past half the way cannot know better.
fn check_tangent(rng: &mut Rng, seen: &mut Seen, at: &str) {
    let radius = 2.0f64.powi(rng.int(-6, 36) as i32);
    let half_way = radius * 2.0f64.powi(rng.int(-3, 6) as i32);
    let a = Placed::new(Shape::sphere(radius), [0.0; 3], IDENTITY_Q);
    let axis = rng.int(0, 2) as usize;
    let (mut to, mut motion) = ([0.0; 3], [0.0; 3]);
    to[axis] = 2.0 * radius;
    to[(axis + 1) % 3] = half_way;
    motion[(axis + 1) % 3] = 2.0 * half_way;
    let b = Placed::new(Shape::sphere(radius), to, IDENTITY_Q);
    let mut hits = LimitHits::default();
    let cast = Pair::new(&a, &b).cast(v3_to_f32(motion), &mut hits);
    seen.tangent_flags += hits.cast;
    let flagged = cast.status == CastStatus::IterationLimit;
    let on_time = f64::from(cast.fraction) <= 0.5 + f64::from(f32::EPSILON);
    let missed = cast.status == CastStatus::Miss;
    if cast.iterations > TOI_MAX_ITER || hits.cast != u64::from(flagged) || !on_time || missed {
        panic!(
            "{at}: a touch at half the way, radius {radius}, way {half_way}: {cast:?}, {hits:?}"
        );
    }
}

/// What a host hands over for one shape.
#[derive(Clone, Copy, Debug)]
struct Given {
    geometry: Geometry,
    at: [f32; 3],
    turn: [f32; 4],
}

impl Given {
    fn new(posed: &Posed, placed: &Placed) -> Given {
        Given {
            geometry: posed.geometry,
            at: placed.pos32,
            turn: placed.rot32,
        }
    }

    fn posed(&self) -> Posed {
        let [x, y, z, w] = self.turn;
        Posed {
            geometry: self.geometry,
            frame: Frame::new(vec3(self.at), Quat { x, y, z, w }),
        }
    }
}

/// The same shape with one of its sizes replaced.
fn with_size(geometry: Geometry, k: usize, size: f32) -> Geometry {
    match geometry {
        Geometry::Sphere { .. } => Geometry::Sphere { radius: size },
        Geometry::Capsule { radius, .. } if k.is_multiple_of(2) => Geometry::Capsule {
            half_height: size,
            radius: if size == 0.0 { -radius } else { radius },
        },
        Geometry::Capsule { half_height, .. } => Geometry::Capsule {
            half_height,
            radius: size,
        },
        Geometry::Box { half_extents: h } => {
            let mut h = [h.x, h.y, h.z];
            h[k % 3] = size;
            Geometry::Box {
                half_extents: vec3(h),
            }
        }
        hull => hull,
    }
}

/// Every way in which one shape can hold a number that is none, or that no shape and no place has.
fn bad_ones(good: Given) -> Vec<(String, Given)> {
    let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
    let mut all = Vec::new();
    for x in odd {
        for k in 0..3 {
            let mut bad = good;
            bad.at[k] = x;
            all.push((format!("a place with {x}"), bad));
        }
        for k in 0..4 {
            let mut bad = good;
            bad.turn[k] = x;
            all.push((format!("a rotation with {x}"), bad));
        }
    }
    for zero in [0.0, -0.0] {
        let bad = Given {
            turn: [zero; 4],
            ..good
        };
        all.push(("a rotation of zeros".into(), bad));
    }
    if !matches!(good.geometry, Geometry::Hull { .. }) {
        for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -0.5] {
            for k in 0..3 {
                let geometry = with_size(good.geometry, k, x);
                all.push((format!("a size of {x}"), Given { geometry, ..good }));
            }
        }
    }
    all
}

/// The four functions with the same shapes: what each says, and how it counts.
fn ask_all(
    a: &Posed,
    b: &Posed,
    motion: Vec3,
    margin: f64,
    pair: &Pair,
) -> [(&'static str, Result<(), PairError>, LimitHits); 4] {
    // Not zero, so that a count that is set and not added to shows.
    let before = LimitHits {
        distance: 3,
        cast: 5,
        fallback: 7,
        bad_input: 11,
    };
    let mut hits = [before; 4];
    let [d, p, c, t] = &mut hits;
    let hulls = &pair.hulls;
    let said = [
        phys_collision::distance(a, b, hulls, d).map(|_| ()),
        phys_collision::penetration(a, b, hulls, p).map(|_| ()),
        phys_collision::contact(a, b, margin, hulls, c).map(|_| ()),
        phys_collision::cast(a, motion, b, hulls, t).map(|_| ()),
    ];
    let names = ["distance", "penetration", "contact", "cast"];
    [0, 1, 2, 3].map(|k| (names[k], said[k], hits[k]))
}

// AT-06-03 (G6.3), numbers that are no numbers (`docs/spec/MATH.md` 6.11; the user's decision,
// `docs/DECISIONS.md` D-058, F9).
// Catches: a panic for a NaN; "far apart" for an infinity; a contact, a depth or a hit made of them;
// a refusal that nobody counts, or that is counted as a search that gave up; a check of one of the
// two shapes only.
// Negative check: the same call with the good number is answered and not counted, before and after
// each bad one; and shapes that are as far apart as an `f32` allows are answered too.
#[test]
fn at_06_03_bad_numbers_are_refused() {
    let refused = LimitHits {
        distance: 3,
        cast: 5,
        fallback: 7,
        bad_input: 12,
    };
    let (mut bad_calls, mut good_calls) = (0, 0);
    for seed in seeds() {
        for (number, kinds) in KINDS
            .iter()
            .flat_map(|a| KINDS.map(|b| (*a, b)))
            .enumerate()
        {
            let mut rng = Rng::new(seed, 0x0603_0009 << 32 | number as u64);
            // One pair that overlaps, and one that is apart.
            for case in [Case::Shallow, Case::Apart] {
                let (a, b) = pair(&mut rng, kinds, case, 2);
                let pair = Pair::new(&a, &b);
                let (ga, gb) = (Given::new(&pair.a, &a), Given::new(&pair.b, &b));
                let motion = v3_to_f32(scale(rng.unit_vec(), rng.range(0.1, 10.0)));
                let mut good = |what: &str| {
                    for (name, said, hits) in ask_all(
                        &ga.posed(),
                        &gb.posed(),
                        vec3(motion),
                        SPECULATIVE_MARGIN,
                        &pair,
                    ) {
                        assert!(
                            said.is_ok() && hits.bad_input == 11,
                            "{kinds:?}, {what}: {name} refuses good numbers: {said:?}, {hits:?}\n\
                             {a:?}\n{b:?}"
                        );
                        good_calls += 1;
                    }
                };
                good("before");
                // `only`: the functions that take the number.
                let mut bad = |what: &str, a: Given, b: Given, by: Vec3, m: f64, only: &[usize]| {
                    let all = ask_all(&a.posed(), &b.posed(), by, m, &pair);
                    for (name, said, hits) in only.iter().map(|k| all[*k]) {
                        assert!(
                            said == Err(PairError::BadInput) && hits == refused,
                            "{kinds:?}, {what}: {name} says {said:?} and counts {hits:?}\n\
                             {a:?}\n{b:?}\n{by:?}, margin {m}"
                        );
                        bad_calls += 1;
                    }
                };
                let (by, margin, all) = (vec3(motion), SPECULATIVE_MARGIN, [0, 1, 2, 3]);
                for (what, bad_a) in bad_ones(ga) {
                    let what = format!("the first shape has {what}");
                    bad(&what, bad_a, gb, by, margin, &all);
                }
                for (what, bad_b) in bad_ones(gb) {
                    let what = format!("the second shape has {what}");
                    bad(&what, ga, bad_b, by, margin, &all);
                }
                for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0e-9] {
                    bad(&format!("a margin of {x}"), ga, gb, by, x, &[2]);
                }
                for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                    for k in 0..3 {
                        let mut by = motion;
                        by[k] = x;
                        let what = format!("a motion with {x}");
                        bad(&what, ga, gb, vec3(by), margin, &[3]);
                    }
                }
                // Farther apart than an `f32` can say, though each number is one.
                let (mut one, mut other) = (ga, gb);
                (one.at[1], other.at[1]) = (-f32::MAX, f32::MAX);
                bad("too far apart", one, other, by, margin, &all);
                let far = vec3([f32::MAX, -f32::MAX, 0.0]);
                bad("too long a motion", ga, gb, far, margin, &[3]);
                // A hull that nobody registered has its own name, but the numbers come first.
                let mut lost = ga;
                lost.geometry = Geometry::Hull { slot: 1_000 };
                for (name, said, hits) in ask_all(&lost.posed(), &gb.posed(), by, margin, &pair) {
                    assert!(
                        said == Err(PairError::NoAsset) && hits.bad_input == 11,
                        "{kinds:?}: a hull that is not there: {name} says {said:?}, {hits:?}"
                    );
                }
                lost.at[0] = f32::NAN;
                bad("no asset and no place", lost, gb, by, margin, &all);
                good("after");

                // A quarter of the way to the end of `f32`: an answer, and the right one.
                other.at = [0.0, f32::MAX / 4.0, 0.0];
                let mut hits = LimitHits::default();
                let (one, other) = (ga.posed(), other.posed());
                let d = phys_collision::distance(&one, &other, &pair.hulls, &mut hits);
                let d = d.expect("the numbers are numbers");
                let want = f64::from(f32::MAX / 4.0);
                assert!(
                    d.status == DistanceStatus::Separated
                        && within((f64::from(d.distance) - want).abs(), SHARE * want)
                        && hits == LimitHits::default(),
                    "{kinds:?}, {want} m apart: {d:?}, {hits:?}"
                );
            }
        }
    }
    println!("AT-06-03, bad numbers: {bad_calls} calls refused, {good_calls} good ones answered");
    assert!(bad_calls > 10_000 && good_calls >= 2 * 2 * 4 * 16 * seeds().len());
}

fn block(seed: u64, pool: &Pool, number: usize) -> Seen {
    let mut rng = Rng::new(seed, 0x0603 << 32 | number as u64);
    let mut seen = Seen::default();
    for index in 0..BLOCK {
        let hard = kind_of(index);
        let (a, b) = hard_pair(&mut rng, pool, hard);
        let at = format!("seed {seed:#x}, block {number}, pair {index}, {hard:?}");
        check(&pool.table, &a, &b, &mut seen, &at);
        if index.is_multiple_of(4) {
            check_cast(&mut rng, &pool.table, &a, &b, &mut seen, &at);
            check_tangent(&mut rng, &mut seen, &at);
        }
    }
    seen
}

// AT-06-03 (G6.3).
// Catches: a loop without a limit; "no contact" or "apart" when a search gives up; a flag without
// a count, or a count without a flag; a panic or a NaN for sizes at the edge of `f32`.
// Negative check: the pairs must contain some that reach the limits, by the engine's own
// counters, or the test is too easy and fails. An answer without a flag must prove itself: its
// two points are in the shapes, and the plane between them parts the shapes by as much.
#[test]
fn at_06_03_what_does_not_converge_says_so() {
    let each = PAIRS.div_ceil(p03::rng::SEEDS.len() * BLOCK);
    let asked = seeds().len() * each * BLOCK;
    let mut work = Vec::new();
    for seed in seeds() {
        let pool = Arc::new(Pool::new(seed));
        work.extend((0..each).map(|number| (seed, pool.clone(), number)));
    }
    let (work, next) = (Arc::new(work), Arc::new(AtomicUsize::new(0)));
    let (done, results) = channel();
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let running: Vec<_> = (0..workers)
        .map(|_| {
            let (work, next, done) = (work.clone(), next.clone(), done.clone());
            std::thread::spawn(move || {
                while let Some((seed, pool, number)) =
                    work.get(next.fetch_add(1, Ordering::Relaxed))
                {
                    if done.send(block(*seed, pool, *number)).is_err() {
                        return;
                    }
                }
            })
        })
        .collect();
    drop(done);
    let mut all = Seen::default();
    loop {
        match results.recv_timeout(GUARD) {
            Ok(seen) => {
                all.pairs += seen.pairs;
                all.apart += seen.apart;
                all.by_the_oracle += seen.by_the_oracle;
                all.distance_flags += seen.distance_flags;
                all.cast_flags += seen.cast_flags;
                all.tangent_flags += seen.tangent_flags;
                all.most_rounds = all.most_rounds.max(seen.most_rounds);
                all.most_cast_rounds = all.most_cast_rounds.max(seen.most_cast_rounds);
            }
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => panic!("no block ended within {GUARD:?}: it hangs"),
        }
    }
    for worker in running {
        if let Err(panic) = worker.join() {
            std::panic::resume_unwind(panic);
        }
    }
    println!("AT-06-03: {all:?}");
    assert_eq!(all.pairs, asked, "pairs are missing");
    // AT-06-03: "the pairs must contain some that do not converge", by "the engine's own counter".
    // Casts that reach their limit are printed and not asked for (docs/DECISIONS.md D-058, F1): a
    // cast that stops by the part of the motion that is left can come through all of these. One that
    // gives up in silence says "miss", and `check_tangent` refuses that.
    assert!(
        all.distance_flags > 0,
        "the distance search never reached its limit: the pairs are too easy, or it does not say so"
    );
}
