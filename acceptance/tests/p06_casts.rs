//! AT-06-05 (gate item G6.5; `docs/spec/ACCEPTANCE.md`, Phase 6): shape casts and closest points,
//! for every pair of shapes and both orders of the two, against the distance oracle; a cast that
//! goes nowhere; and a capsule with no cylinder part, which is a sphere.
//!
//! The functions are called directly; nothing is stepped.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p06.rs"]
mod p06;

use p03::num::*;
use p03::rng::{Rng, SEEDS, seeds};
use p06::distance::{Touch, core_distance, first_touch, gap};
use p06::engine::{Pair, v3};
use p06::on_all_processors;
use p06::shapes::*;
use phys_collision::{CastStatus, DistanceStatus, LimitHits};

/// AT-06-05: "1e4 random casts and closest-point queries per pair". Together for the fixed seeds.
const EACH: usize = 10_000;
/// One piece of work.
const BLOCK: usize = 100;
/// AT-06-05: "first touch within 1e-3 of the cast length". The casts are made so that this can be
/// told; what an answer is held to is the much narrower [`EARLY`].
const TOUCH: f64 = 1.0e-3;
/// `docs/spec/MATH.md` 14: a hit is said at most this part of the motion before the first touch, 1 mm
/// for a cast of 100 m, and never after it. The user's decision (`docs/DECISIONS.md` D-058, F1).
const EARLY: f64 = 1.0e-5;
/// The time comes as an `f32`, rounded down: one step of it at 1.
const STEP: f64 = 1.0 / 8_388_608.0;
/// What `f64` may be wrong by in the gap of a pair, as a share of its lengths: six digits more than
/// it has to lose. A gap this small is a touch.
const ROUNDING: f64 = 1.0e-10;
/// AT-06-05: "closest points within 1e-4 relative + 2e-5 m".
const SHARE: f64 = 1.0e-4;
const LENGTH: f64 = 2.0e-5;
/// A cast that misses by less than the engine's target gap is counted and not judged. The gap may
/// be no larger than what AT-06-01 allows a distance to be wrong by; a larger one could not keep
/// `TOUCH` for the shortest casts either.
const NEAR: f64 = 2.0e-5;

fn any_shape(rng: &mut Rng, kind: Kind, index: usize) -> Shape {
    let form = [Form::Plain, Form::Needle, Form::Plate][index % 3];
    let size = rng.log_range(SMALLEST, LARGEST);
    shape_of(rng, kind, size, form)
}

/// The point of a shape that is farthest along `n`.
fn farthest(p: &Placed, n: V3) -> V3 {
    let corners = match p.shape.poly() {
        Some(poly) => poly.corners.iter().map(|c| p.to_world(*c)).collect(),
        None => p.core(),
    };
    let best = corners
        .iter()
        .max_by(|x, y| dot(**x, n).total_cmp(&dot(**y, n)));
    add(*best.expect("a shape has points"), scale(n, p.radius()))
}

/// Where the shapes shall meet: the direction from `a` to `b`, and the point of each.
fn meeting(rng: &mut Rng, a: &Placed, b: &Placed, choice: usize) -> (V3, V3, V3) {
    let any = |rng: &mut Rng, count: usize| rng.int(0, count as i64 - 1) as usize;
    // Somewhere on a face of the one, with the farthest point of the other.
    let on_a_face = |rng: &mut Rng, own: &Placed, other: &Placed| {
        let poly = own.shape.poly()?;
        let face = &poly.faces[any(rng, poly.faces.len())];
        let (mut sum, mut point) = (0.0, [0.0; 3]);
        for corner in &face.corners {
            let share = rng.range(0.01, 1.0);
            sum += share;
            point = add(point, scale(poly.corners[*corner], share));
        }
        let n = mat_vec(own.rot, face.normal);
        let there = farthest(other, scale(n, -1.0));
        Some((n, own.to_world(scale(point, 1.0 / sum)), there))
    };
    if choice % 3 == 1
        && let Some((n, on_a, on_b)) = on_a_face(rng, a, b)
    {
        return (n, on_a, on_b);
    }
    if choice % 3 == 2
        && let Some((n, on_b, on_a)) = on_a_face(rng, b, a)
    {
        return (scale(n, -1.0), on_a, on_b);
    }
    // An edge of the one across an edge of the other, where both are outermost.
    if let (Some(pa), Some(pb)) = (a.shape.poly(), b.shape.poly()) {
        for _ in 0..200 {
            let end = |p: &Placed, poly: &Poly, edge: [usize; 2]| {
                edge.map(|k| p.to_world(poly.corners[k]))
            };
            let ea = end(a, pa, pa.edges[any(rng, pa.edges.len())]);
            let eb = end(b, pb, pb.edges[any(rng, pb.edges.len())]);
            let across = cross(sub(ea[1], ea[0]), sub(eb[1], eb[0]));
            if norm(across) < 1e-3 * norm(sub(ea[1], ea[0])) * norm(sub(eb[1], eb[0])) {
                continue;
            }
            let n = scale(unit(across), [1.0, -1.0][any(rng, 2)]);
            let outermost = |p: &Placed, e: V3, n: V3| dot(sub(farthest(p, n), e), n) < 1e-9;
            if outermost(a, ea[0], n) && outermost(b, eb[0], scale(n, -1.0)) {
                let mut on = |e: [V3; 2]| lerp(e[0], e[1], rng.range(0.01, 0.99));
                return (n, on(ea), on(eb));
            }
        }
    }
    let n = rng.unit_vec();
    (n, farthest(a, n), farthest(b, scale(n, -1.0)))
}

fn lerp(a: V3, b: V3, t: f64) -> V3 {
    add(a, scale(sub(b, a), t))
}

/// Two shapes and a motion of the first.
struct Throw {
    a: Placed,
    b: Placed,
    motion: V3,
}

/// Builds a cast from its touch: a direction `n` in which the shapes shall meet, a point of each
/// that is farthest that way, and the time at which these two points come together. As the motion
/// goes towards `n`, a plane parts the shapes until then.
fn throw(rng: &mut Rng, kinds: (Kind, Kind), index: usize) -> Throw {
    let place = scale(rng.unit_vec(), rng.range(0.0, 10.0));
    let a = Placed::new(any_shape(rng, kinds.0, index), place, rng.quat());
    let b = Placed::new(any_shape(rng, kinds.1, index / 3), [0.0; 3], rng.quat());
    let length = rng.log_range(0.01, 100.0);
    let (n, on_a, on_b) = meeting(rng, &a, &b, index / 8);
    // A rotation in `f32` places the surface of a shape to about one `f32` step of its size. The
    // way in is not so flat that this alone moves the touch by more than `TOUCH`: for the largest
    // shapes and the shortest casts, one in ten. Those that graze come below, on purpose.
    let flattest = ulp32(a.ball().1 + b.ball().1) / (TOUCH * length);
    let mut way = rng.unit_vec();
    while dot(way, n).abs() < flattest {
        way = rng.unit_vec();
    }
    if dot(way, n) < 0.0 {
        way = scale(way, -1.0);
    }
    let (time, beside) = match index % 8 {
        // The motion ends before the touch.
        5 => (rng.range(1.0, 1.5), 0.0),
        // Past each other, or just not: least distance, or greatest depth, `beside`.
        6 => {
            way = unit(cross(n, way));
            let size = a.ball().1.min(b.ball().1);
            // Down to just above `NEAR`, and a few below it, which are counted and not judged.
            let least = if index % 64 == 6 { 1e-7 } else { 1.5 * NEAR };
            let beside = [1.0, -1.0][index / 8 % 2] * rng.log_range(least, 0.5 * size);
            (rng.range(0.0, 1.0), beside)
        }
        // They overlap at the start, or move away from each other.
        7 => (-rng.log_range(1e-3, 0.5), 0.0),
        _ => (rng.range(0.0, 1.0), 0.0),
    };
    let motion = v3_of(v3_to_f32(scale(way, length)));
    let meet = add(add(on_a, scale(motion, time)), scale(n, beside));
    let to = sub(meet, on_b);
    let b = Placed::new(b.shape.clone(), to, q4_of(b.rot32));
    Throw { a, b, motion }
}

impl Throw {
    fn at(&self, t: f64) -> Placed {
        let mut a = self.a.clone();
        a.pos = add(a.pos, scale(self.motion, t));
        a
    }

    /// Two gaps are the same if they differ by no more than this: the rounding of `f64`, and where
    /// a hull is in the pair what `f32` did to its corners. A face with more than three of them is
    /// then no longer flat; the oracle has a plane there, and the engine may have triangles.
    fn rounding(&self) -> f64 {
        let ((p, r), (q, s)) = (self.a.ball(), self.b.ball());
        let mut sum = ROUNDING * (r + s + norm(sub(p, q)) + norm(self.motion));
        for shape in [&self.a.shape, &self.b.shape] {
            if shape.kind == Kind::Hull {
                let corners = shape.points.iter().map(|p| max_abs(v3_of(*p)));
                sum += 4.0 * ulp32(corners.fold(0.0, f64::max));
            }
        }
        sum
    }

    /// Whether the first touch is not before `t`, and at most [`EARLY`] after it.
    ///
    /// The distance is convex in the time. So if the shapes are apart just before `t` and touch
    /// [`EARLY`] after it, the first touch lies between the two; that costs two distances. A shape
    /// can also pass through a corner of the other in less time than that: then the oracle's search
    /// for the first touch looks at this one part of the motion.
    fn on_time(&self, t: f64) -> bool {
        let touch = |t: f64| gap(&self.at(t), &self.b).distance == 0.0;
        let (rounding, end) = (self.rounding(), (t + EARLY + STEP).min(1.0));
        let before = t - STEP;
        if before > 0.0 && touch(before) {
            // Late. That is right only if the shapes are not deeper in each other than `rounding`
            // at any time from the first touch on.
            let (mut free, mut met) = (0.0, before);
            while met - free > 0.1 * STEP {
                let middle = 0.5 * (free + met);
                if touch(middle) {
                    met = middle;
                } else {
                    free = middle;
                }
            }
            return (0..=8).all(|k| {
                let at = self.at(met + (before - met) * f64::from(k) / 8.0);
                p06::overlap::overlap(&at, &self.b).is_none_or(|o| o.depth <= rounding)
            });
        }
        if gap(&self.at(end), &self.b).distance <= rounding {
            return true;
        }
        let part = scale(self.motion, end - t);
        match first_touch(&self.at(t), part, &self.b, rounding) {
            Touch::At(_) => true,
            Touch::Never(least) => least <= rounding,
        }
    }

    /// How long after `t` the first touch is, as a part of the motion. `None` if the shapes do not
    /// touch at the end of the time that the rule allows.
    fn early_by(&self, t: f64) -> Option<f64> {
        let touch = |after: f64| gap(&self.at(t + after), &self.b).distance == 0.0;
        let (mut free, mut met) = (0.0, EARLY + STEP);
        if !touch(met) {
            return None;
        }
        while met - free > 0.1 * STEP {
            let middle = 0.5 * (free + met);
            if touch(middle) {
                met = middle;
            } else {
                free = middle;
            }
        }
        Some(met)
    }

    /// The pass rule. `said` is the time of the first touch, or `None` for a miss. Gives `false`
    /// where a miss is too near to judge.
    ///
    /// Where [`Throw::on_time`] does not settle it, the oracle's own search decides
    /// (`docs/spec/ACCEPTANCE.md` section 1: "the least distance along the cast, then the first
    /// time the distance is 0").
    fn judge(&self, said: Option<f64>) -> Result<bool, String> {
        if said.is_some_and(|t| self.on_time(t)) {
            return Ok(true);
        }
        // A graze that is said to be a hit must at least be said at a time when the gap is small.
        let near_then = said.is_none_or(|t| gap(&self.at(t), &self.b).distance <= NEAR);
        match (first_touch(&self.a, self.motion, &self.b, NEAR), said) {
            (Touch::Never(least), _) if least <= NEAR && near_then => Ok(false),
            (Touch::Never(_), None) => Ok(true),
            // The end of a motion that only just reaches the other shape, or a graze that goes in
            // by no more than `NEAR`.
            (Touch::At(want), _) if near_then && self.only_just(want) => Ok(false),
            (want, said) => Err(format!("the oracle says {want:?}, the answer is {said:?}")),
        }
    }

    /// Whether the motion takes the shapes into each other by less than `NEAR`.
    fn only_just(&self, first: f64) -> bool {
        // The depth is convex in no simple way, so ask at some places between the first touch and
        // the end; the deepest of a graze is where the shapes are opposite each other.
        (0..=64).all(|k| {
            let t = first + (1.0 - first) * f64::from(k) / 64.0;
            p06::overlap::overlap(&self.at(t), &self.b).is_none_or(|o| o.depth <= NEAR)
        })
    }

    /// N-oracle: a cast that looks at 20 fixed times.
    fn in_fixed_steps(&self) -> Option<f64> {
        (0..=20)
            .map(|k| f64::from(k) / 20.0)
            .find(|t| gap(&self.at(*t), &self.b).distance == 0.0)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    hits: usize,
    misses: usize,
    too_near: usize,
    model_asked: usize,
    model_refused: usize,
    model_jumped_over: usize,
    /// The hits of the pairs whose kinds come in the other order.
    hits_turned: usize,
    /// The most that a hit was said before the first touch, of every tenth cast: as a part of the
    /// motion, and in metres.
    early: f64,
    early_metres: f64,
    /// The same hits, said a little too late and too early.
    shifted: usize,
    shifted_refused: usize,
}

/// The kinds of a block: every second one takes the two in the other order, so that the moving
/// shape, and the first of two shapes, is also the later of the two kinds. A function that has one
/// piece of code for (box, sphere) and another for (sphere, box) can be wrong in one of them.
fn in_order(kinds: usize, block: usize) -> (Kind, Kind) {
    let (one, other) = kind_pairs()[kinds];
    if block.is_multiple_of(2) {
        (one, other)
    } else {
        (other, one)
    }
}

fn jobs() -> Vec<(u64, usize, usize)> {
    let blocks = EACH.div_ceil(SEEDS.len() * BLOCK);
    assert!(blocks.is_multiple_of(2), "half of the blocks are turned");
    let mut all = Vec::new();
    for seed in seeds() {
        for kinds in 0..kind_pairs().len() {
            all.extend((0..blocks).map(|block| (seed, kinds, block)));
        }
    }
    all
}

// AT-06-05 (G6.5), casts.
// Catches: a cast that steps in fixed increments and jumps over thin shapes; one that sweeps a
// box or a ball around the shape; one that stops more than a hundred-thousandth of its way early,
// or late; a miss that is reported because a search gave up; one order of two kinds that is wrong
// where the other is right.
// Negative check: N-oracle: a cast with 20 fixed steps goes through the same rule and must be
// refused, for every pair of kinds, and must have jumped over some shapes. So must the right
// answers, said a little later or earlier than the rule allows.
#[test]
fn at_06_05_casts() {
    assert_eq!(
        phys_collision::CAST_LEFT,
        EARLY,
        "the engine's number is not the one of MATH.md 14"
    );
    let jobs = jobs();
    let all = on_all_processors(jobs.len(), |k| {
        let (seed, number, block) = jobs[k];
        let mut rng = Rng::new(seed, 0x0605 << 32 | (number << 16 | block) as u64);
        let kinds = in_order(number, block);
        let mut tally = Tally::default();
        for index in 0..BLOCK {
            let throw = throw(&mut rng, kinds, index);
            let at = || {
                let Throw { a, b, motion } = &throw;
                format!(
                    "seed {seed:#x}, {kinds:?}, block {block}, cast {index}: {motion:?}\n{a:?}\n{b:?}"
                )
            };
            let mut hits = LimitHits::default();
            let cast = Pair::new(&throw.a, &throw.b).cast(v3_to_f32(throw.motion), &mut hits);
            let said = match cast.status {
                CastStatus::Hit => Some(f64::from(cast.fraction)),
                CastStatus::Miss => None,
                CastStatus::IterationLimit => panic!("a limit was reached: {cast:?}, {}", at()),
            };
            match throw.judge(said) {
                Err(wrong) => panic!("{wrong}: {cast:?}, {}", at()),
                Ok(false) => tally.too_near += 1,
                Ok(true) if said.is_some() => tally.hits += 1,
                Ok(true) => tally.misses += 1,
            }
            // The normal points from the moving shape to the other, and a plane square to it
            // parts them at the touch. Where they overlap from the start there is no touch.
            if let Some(t) = said
                && t > 0.0
            {
                let n = v3(cast.normal);
                let along = overlap_along(&throw.at(t), &throw.b, n);
                if !within((norm(n) - 1.0).abs(), 1e-6) || !within(along, LENGTH) {
                    panic!(
                        "the normal does not part the shapes: {along}, {cast:?}, {}",
                        at()
                    );
                }
            }
            if let Some(t) = said
                && index.is_multiple_of(10)
                && t > 0.0
                && throw.on_time(t)
                && let Some(early) = throw.early_by(t)
            {
                tally.early = tally.early.max(early);
                tally.early_metres = tally.early_metres.max(early * norm(throw.motion));
                // N-oracle: the same hit, said a twentieth of what the rule allows too late or too
                // early, and the time that the rounding is worth.
                let first = t + early;
                let closing = dot(throw.motion, v3(cast.normal));
                let more = 0.05 * EARLY + 2.0 * STEP + 2.0 * throw.rounding() / closing;
                for wrong in [first + more, first - EARLY - more] {
                    if closing > 0.0 && wrong > 0.0 && wrong < 1.0 {
                        tally.shifted += 1;
                        tally.shifted_refused += usize::from(!throw.on_time(wrong));
                    }
                }
            }
            if index.is_multiple_of(10) {
                let model = throw.in_fixed_steps();
                tally.model_asked += 1;
                if throw.judge(model).is_err() {
                    tally.model_refused += 1;
                    tally.model_jumped_over += usize::from(model.is_none());
                }
            }
        }
        if !block.is_multiple_of(2) {
            tally.hits_turned = tally.hits;
        }
        (kind_pairs()[number], tally)
    });
    for kinds in kind_pairs() {
        let mut sum = Tally::default();
        for (_, t) in all.iter().filter(|(k, _)| *k == kinds) {
            sum.hits_turned += t.hits_turned;
            sum.shifted += t.shifted;
            sum.shifted_refused += t.shifted_refused;
            sum.early = sum.early.max(t.early);
            sum.early_metres = sum.early_metres.max(t.early_metres);
            sum.hits += t.hits;
            sum.misses += t.misses;
            sum.too_near += t.too_near;
            sum.model_asked += t.model_asked;
            sum.model_refused += t.model_refused;
            sum.model_jumped_over += t.model_jumped_over;
        }
        println!("AT-06-05, {kinds:?}: {sum:?}");
        let count = sum.hits + sum.misses + sum.too_near;
        assert_eq!(
            count,
            jobs.len() / kind_pairs().len() * BLOCK,
            "casts are missing"
        );
        assert!(
            sum.hits > count / 3 && sum.misses > count / 10,
            "too few of one sort"
        );
        assert!(
            sum.hits_turned > count / 6,
            "too few hits with the kinds in the other order"
        );
        // Where a shape passes through a corner of the other in less time than that, the shifted hit
        // can still be a right one.
        assert!(
            sum.shifted > count / 20 && sum.shifted_refused > sum.shifted * 99 / 100,
            "{kinds:?}: N-oracle: hits that are said late or early pass: {sum:?}"
        );
        assert!(sum.too_near < count / 50, "too many casts are not judged");
        assert!(
            sum.model_refused > sum.model_asked / 4 && sum.model_jumped_over > 0,
            "{kinds:?}: N-oracle: 20 fixed steps pass too often"
        );
    }
}

/// The normal of the touch, from the one shape to the other, if it is one direction: the oracle's
/// overlap a millionth of a metre after `t`, or the line between the centres and axes of round
/// shapes at the touch. `None` where a corner meets a corner, or a face is as good as the one beside it.
fn one_normal(throw: &Throw, t: f64, n: V3) -> Option<V3> {
    let (a, b) = (throw.at(t), &throw.b);
    if (a.shape.poly().is_none() || b.shape.poly().is_none())
        && let Some(core) = core_distance(&a, b)
        && core.distance > 1.0e-4
    {
        // `t` is an `f32` that was rounded down, so it is some micrometres before the touch. Next to an
        // axis 0.2 mm away that turns this line by a degree. The steps are small because a thin shape can
        // be through the other one in less than `EARLY`.
        let touch = |t: f64| gap(&throw.at(t), b).distance == 0.0;
        let (mut free, mut met) = (t, t);
        while met < t + EARLY + STEP && !touch(met) {
            free = met;
            met += 0.25 * STEP;
        }
        let core = if met > t && touch(met) {
            for _ in 0..40 {
                let middle = 0.5 * (free + met);
                if touch(middle) {
                    met = middle;
                } else {
                    free = middle;
                }
            }
            core_distance(&throw.at(free), b)?
        } else {
            core
        };
        return core.unique.then(|| unit(sub(core.on_b, core.on_a)));
    }
    let closing = dot(throw.motion, n);
    let later = if t > 0.0 && closing > 0.1 * norm(throw.motion) {
        (gap(&a, b).distance + 1.0e-6) / closing
    } else if t > 0.0 {
        return None;
    } else {
        0.0
    };
    let o = p06::overlap::overlap(&throw.at(t + later), b)?;
    (o.unique && o.steady > 1.0e-5).then_some(o.normals[0])
}

// AT-06-06, casts (the user's decision, `docs/DECISIONS.md` D-058, F4): every pair of AT-06-01, moved
// into each other along a random way; and again with the other shape moving the other way.
// Catches: a cast that has one piece of code for each order of two kinds, and is wrong in one of
// them: no hit, a hit too early, a normal that is not turned round.
// Negative check (N-oracle): a normal that is not turned back must be refused wherever normals are
// compared, and a time that is a hundredth of the motion off wherever times are.
#[test]
fn at_06_06_a_cast_with_the_shapes_swapped() {
    /// As in `p06_pairs.rs`: the same pairs, from the same numbers.
    const PAIRS: usize = 30;
    const NORMAL: f64 = 0.5 * std::f64::consts::PI / 180.0;
    let mut jobs = Vec::new();
    for seed in seeds() {
        for number in 0..kind_pairs().len() {
            jobs.extend((0..CASES.len()).map(|case| (seed, number, case)));
        }
    }
    let found = on_all_processors(jobs.len(), |k| {
        let (seed, number, case) = jobs[k];
        let of = |test: u64| Rng::new(seed, test << 16 | (number as u64) << 8 | case as u64);
        let (mut pairs, mut rng, kinds) = (of(0x0601), of(0x6606), kind_pairs()[number]);
        // Hits, misses, those too near to compare, the normals compared, and the times compared to a
        // hundredth of the motion or better.
        let mut tally = [0usize; 5];
        for index in 0..PAIRS {
            let (a, b) = pair(&mut pairs, kinds, CASES[case], index);
            let motion = scale(rng.unit_vec(), rng.log_range(0.01, 100.0));
            let motion = v3_of(v3_to_f32(motion));
            let back = scale(motion, -rng.range(0.0, 1.0));
            let a = Placed::new(a.shape.clone(), add(a.pos, back), q4_of(a.rot32));
            let throw = Throw { a, b, motion };
            let turned = Throw {
                a: throw.b.clone(),
                b: throw.a.clone(),
                motion: scale(motion, -1.0),
            };
            let one = |throw: &Throw| {
                let mut hits = LimitHits::default();
                let cast = Pair::new(&throw.a, &throw.b).cast(v3_to_f32(throw.motion), &mut hits);
                assert!(
                    cast.status != CastStatus::IterationLimit,
                    "a limit was reached: {cast:?}"
                );
                let hit = cast.status == CastStatus::Hit;
                (hit.then_some(f64::from(cast.fraction)), v3(cast.normal))
            };
            let ((t, n), (u, m)) = (one(&throw), one(&turned));
            let bad = |what: &str| -> ! {
                panic!(
                    "seed {seed:#x}, {kinds:?}, {:?}, pair {index}: {what}: {t:?} {n:?}, swapped \
                     {u:?} {m:?}\n{motion:?}\n{:?}\n{:?}",
                    CASES[case], throw.a, throw.b
                )
            };
            // Each is right by itself, or too near to say.
            let judged = [throw.judge(t), turned.judge(u)];
            let mut near = false;
            for one in judged {
                match one {
                    Err(wrong) => bad(&wrong),
                    Ok(told) => near |= !told,
                }
            }
            if near {
                tally[2] += 1;
                continue;
            }
            let (Some(t), Some(u)) = (t, u) else {
                if t.is_some() != u.is_some() {
                    bad("one is a hit and one a miss");
                }
                tally[1] += 1;
                continue;
            };
            tally[0] += 1;
            // Both are at most `EARLY` before the one first touch.
            let more = throw.rounding() / dot(motion, n).abs().max(1.0e-3 * norm(motion));
            let far = EARLY + 2.0 * STEP + more;
            if !within((t - u).abs(), far) {
                bad("not the same part of the motion");
            }
            // N-oracle: a hundredth of the motion is refused, but where a large hull goes a
            // centimetre and nearly beside the other shape.
            tally[4] += usize::from(far < 0.01);
            if let (Some(want), Some(also)) = (
                one_normal(&throw, t, n),
                one_normal(&throw, u, scale(m, -1.0)),
            ) && p06::overlap::angle(want, also) < 0.1 * NORMAL
            {
                let opposite = |m: V3| p06::overlap::angle(n, m) <= NORMAL;
                if !opposite(scale(m, -1.0)) || p06::overlap::angle(n, want) > NORMAL {
                    bad(&format!(
                        "not opposite normals, or not the oracle's {want:?}"
                    ));
                }
                assert!(!opposite(m), "N-oracle: a normal that is not turned passes");
                tally[3] += 1;
            }
        }
        tally
    });
    for (number, kinds) in kind_pairs().into_iter().enumerate() {
        let own = found.iter().zip(&jobs).filter(|(_, job)| job.1 == number);
        let sum = own.fold([0; 5], |sum, (t, _)| [0, 1, 2, 3, 4].map(|k| sum[k] + t[k]));
        println!("AT-06-06, casts, {kinds:?}: [hits, misses, too near, normals, times] {sum:?}");
        let count = jobs.len() / kind_pairs().len() * PAIRS;
        let [hits, misses, near, normals, times] = sum;
        assert_eq!(hits + misses + near, count, "casts are missing");
        assert!(
            hits * 3 > count && misses * 20 > count && near * 10 < count,
            "{kinds:?}: too few of one sort: {sum:?} of {count}"
        );
        assert!(
            normals * 2 > hits && times * 20 > hits * 19,
            "{kinds:?}: too few are compared: {sum:?} of {count}"
        );
    }
}

// AT-06-05 (G6.5), casts that go nowhere, and casts that begin where the shapes overlap
// (`docs/spec/MATH.md` 14; the user's decision, `docs/DECISIONS.md` D-058, F8).
// Catches: a motion of length zero that is a hit wherever the other shape is, or that is a division
// by its length; a cast that begins inside the other shape and misses it, or hits it later.
// Negative check: N-oracle: "always a hit" and "always a miss" go through the same rule, and it must
// refuse each of them for every pair of kinds.
#[test]
fn at_06_05_a_cast_of_no_length() {
    /// Pairs of one kind pair, one order and one case, for each seed.
    const PAIRS: usize = 10;
    let mut jobs = Vec::new();
    for seed in seeds() {
        for number in 0..kind_pairs().len() {
            jobs.extend([0, 1].map(|order| (seed, number, order)));
        }
    }
    let found = on_all_processors(jobs.len(), |k| {
        let (seed, number, order) = jobs[k];
        let mut rng = Rng::new(seed, 0x0605_0002 << 32 | (number << 16 | order) as u64);
        let kinds = in_order(number, order);
        // Pairs that overlap and pairs that are apart; those too near a touch are not judged.
        let mut sorts = [0usize; 3];
        for (case, index) in CASES.iter().flat_map(|c| (0..PAIRS).map(move |k| (*c, k))) {
            let (a, b) = pair(&mut rng, kinds, case, index);
            let engine = Pair::new(&a, &b);
            let motion = scale(rng.unit_vec(), rng.log_range(0.01, 100.0));
            let depth = p06::overlap::overlap(&a, &b).map(|o| o.depth);
            let sort = match depth {
                Some(depth) if depth > NEAR => 0,
                None if gap(&a, &b).distance > NEAR => 1,
                _ => 2,
            };
            sorts[sort] += 1;
            // Zero with both signs, and a real motion.
            for motion in [[0.0; 3], [-0.0, 0.0, -0.0], v3_to_f32(motion)] {
                let mut hits = LimitHits::default();
                let cast = engine.cast(motion, &mut hits);
                let bad = |what: &str| -> ! {
                    panic!(
                        "seed {seed:#x}, {kinds:?}, {case:?}, pair {index}, motion {motion:?}: \
                         {what}: {cast:?}\n{a:?}\n{b:?}"
                    )
                };
                let still = motion.iter().all(|x| *x == 0.0);
                if hits != LimitHits::default() {
                    bad("a limit was reached");
                }
                match (sort, cast.status) {
                    (0, CastStatus::Hit) if cast.fraction == 0.0 => {
                        // One of the least ways out, as `penetration` gives it.
                        let (depth, n) = (depth.unwrap_or(0.0), v3(cast.normal));
                        let along = overlap_along(&a, &b, n);
                        if !within((norm(n) - 1.0).abs(), 1e-6)
                            || !within(along - depth, SHARE * depth + LENGTH)
                        {
                            bad("the normal is not the way out");
                        }
                    }
                    (0, _) => bad("they overlap at the start, and it is not a hit at 0"),
                    (1, CastStatus::Miss) => {}
                    (1, _) if still => bad("they are apart, and nothing moves"),
                    _ => {}
                }
            }
        }
        sorts
    });
    for (number, kinds) in kind_pairs().into_iter().enumerate() {
        let own = found.iter().zip(&jobs).filter(|(_, job)| job.1 == number);
        let sum = own.fold([0; 3], |sum, (sorts, _)| {
            [0, 1, 2].map(|k| sum[k] + sorts[k])
        });
        println!("AT-06-05, no motion, {kinds:?}: [overlapping, apart, not judged] {sum:?}");
        let count: usize = sum.iter().sum();
        assert!(
            sum[0] * 4 > count && sum[1] * 4 > count,
            "N-oracle, {kinds:?}: \"always a hit\" or \"always a miss\" would pass: {sum:?}"
        );
    }
}

// AT-06-05 (G6.5), closest points.
// Catches: the distance between bounding balls or boxes; points on the wrong shape, or in the
// wrong frame; the closest corners in place of the closest points.
// Negative check: N-oracle: the points of two balls around the shapes go through the same rule
// and must be refused, except between two spheres, which are balls.
#[test]
fn at_06_05_closest_points() {
    let jobs = jobs();
    let all = on_all_processors(jobs.len(), |k| {
        let (seed, number, block) = jobs[k];
        let mut rng = Rng::new(seed, 0x0605_0001 << 32 | (number << 16 | block) as u64);
        let kinds = in_order(number, block);
        let (mut apart, mut compared, mut refused) = (0, 0, 0);
        for index in 0..BLOCK {
            let (a, b) = if index.is_multiple_of(2) {
                pair(
                    &mut rng,
                    kinds,
                    CASES[index / 2 % CASES.len()],
                    index / 2 + block,
                )
            } else {
                // Beside each other, from touching to 100 m.
                let mut throw = throw(&mut rng, kinds, 0);
                let away = scale(rng.unit_vec(), rng.log_range(1e-4, 100.0));
                throw.b = Placed::new(throw.b.shape, add(throw.b.pos, away), q4_of(throw.b.rot32));
                (throw.a, throw.b)
            };
            let want = gap(&a, &b);
            let far = LENGTH + SHARE * want.distance;
            // Where a gap within the tolerance is said to be a touch, there are no points.
            let judge = |said: f64, points: Option<(V3, V3)>| {
                if !within((said - want.distance).abs(), far) {
                    return Err(format!("the distance is {said}"));
                }
                if let Some((on_a, on_b)) = points
                    && want.unique
                    && want.distance > 0.0
                {
                    let off = norm(sub(on_a, want.on_a)).max(norm(sub(on_b, want.on_b)));
                    if !within(off, far) {
                        return Err(format!(
                            "the points are {on_a:?} and {on_b:?}, off by {off}"
                        ));
                    }
                }
                Ok(())
            };
            let mut hits = LimitHits::default();
            let d = Pair::new(&a, &b).distance(&mut hits);
            let points = (d.status != DistanceStatus::Overlapping)
                .then(|| (a.to_world(v3(d.on_a)), b.to_world(v3(d.on_b))));
            let at = format!("seed {seed:#x}, {kinds:?}, block {block}, pair {index}");
            if d.status == DistanceStatus::IterationLimit || hits.distance > 0 {
                panic!("{at}: a limit was reached: {d:?}\n{a:?}\n{b:?}");
            }
            if let Err(wrong) = judge(f64::from(d.distance), points) {
                panic!("{at}: {wrong}, the oracle says {want:?}; {d:?}\n{a:?}\n{b:?}");
            }
            if want.distance > 0.0 {
                apart += 1;
                compared += usize::from(want.unique && points.is_some());
                let ((x, r), (y, s)) = (a.ball(), b.ball());
                let way = unit(sub(y, x));
                let ball = norm(sub(y, x)) - r - s;
                let ends = (add(x, scale(way, r)), sub(y, scale(way, s)));
                refused += usize::from(judge(ball.max(0.0), Some(ends)).is_err());
            }
        }
        (kind_pairs()[number], [apart, compared, refused])
    });
    for kinds in kind_pairs() {
        let mut sum = [0; 3];
        for (_, t) in all.iter().filter(|(k, _)| *k == kinds) {
            for (sum, t) in sum.iter_mut().zip(t) {
                *sum += t;
            }
        }
        let count = jobs.len() / kind_pairs().len() * BLOCK;
        let [apart, compared, refused] = sum;
        println!(
            "AT-06-05, {kinds:?}: {count} pairs, {apart} apart, points compared {compared}, balls refused {refused}"
        );
        assert!(apart > count / 2, "too few pairs are apart");
        assert!(
            compared > apart / 2,
            "too few pairs have one closest pair of points"
        );
        if kinds != (Kind::Sphere, Kind::Sphere) {
            assert!(
                refused > apart * 9 / 10,
                "{kinds:?}: N-oracle: two balls pass too often"
            );
        } else {
            assert_eq!(refused, 0, "two spheres are two balls");
        }
    }
}
