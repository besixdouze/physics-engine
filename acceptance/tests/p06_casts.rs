//! AT-06-05 (gate item G6.5; `docs/spec/ACCEPTANCE.md`, Phase 6): shape casts and closest points,
//! for every pair of shapes, against the distance oracle.
//!
//! The functions are called directly; nothing is stepped.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p06.rs"]
mod p06;

use p03::num::*;
use p03::rng::{Rng, SEEDS, seeds};
use p06::distance::{Touch, first_touch, gap};
use p06::engine::{Pair, v3};
use p06::on_all_processors;
use p06::shapes::*;
use phys_collision::{CastStatus, DistanceStatus, LimitHits};

/// AT-06-05: "1e4 random casts and closest-point queries per pair". Together for the fixed seeds.
const EACH: usize = 10_000;
/// One piece of work.
const BLOCK: usize = 100;
/// AT-06-05: "first touch within 1e-3 of the cast length".
const TOUCH: f64 = 1.0e-3;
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

    /// The pass rule. `said` is the time of the first touch, or `None` for a miss. Gives `false`
    /// where a miss is too near to judge.
    ///
    /// The distance is convex in the time. So if the shapes are apart `TOUCH` before the time that
    /// was said and touch `TOUCH` after it, the oracle's first touch lies between the two, and the
    /// answer is right; that costs two distances. In every other case the oracle's own search
    /// decides (`docs/spec/ACCEPTANCE.md` section 1: "the least distance along the cast, then the
    /// first time the distance is 0").
    fn judge(&self, said: Option<f64>) -> Result<bool, String> {
        if let Some(t) = said {
            let before = t - TOUCH;
            let apart = before <= 0.0 || gap(&self.at(before), &self.b).distance > 0.0;
            if apart && gap(&self.at((t + TOUCH).min(1.0)), &self.b).distance == 0.0 {
                return Ok(true);
            }
        }
        match (first_touch(&self.a, self.motion, &self.b, NEAR), said) {
            (Touch::Never(least), _) if least <= NEAR => Ok(false),
            (Touch::Never(_), None) => Ok(true),
            (Touch::At(want), Some(t)) if within((t - want).abs(), TOUCH) => Ok(true),
            // The end of a motion that only just reaches the other shape, or a graze that goes in
            // by no more than `NEAR`.
            (Touch::At(want), None) if self.only_just(want) => Ok(false),
            // The same graze, said to be a hit, at a time when the gap is that small.
            (Touch::At(want), Some(t))
                if gap(&self.at(t), &self.b).distance <= NEAR && self.only_just(want) =>
            {
                Ok(false)
            }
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
}

fn jobs() -> Vec<(u64, usize, usize)> {
    let blocks = EACH.div_ceil(SEEDS.len() * BLOCK);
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
// box or a ball around the shape; one that stops a visible gap early; a miss that is reported
// because a search gave up.
// Negative check: N-oracle: a cast with 20 fixed steps goes through the same rule and must be
// refused, for every pair of kinds, and must have jumped over some shapes.
#[test]
fn at_06_05_casts() {
    let jobs = jobs();
    let all = on_all_processors(jobs.len(), |k| {
        let (seed, kinds, block) = jobs[k];
        let mut rng = Rng::new(seed, 0x0605 << 32 | (kinds << 16 | block) as u64);
        let kinds = kind_pairs()[kinds];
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
                let late = TOUCH * dot(throw.motion, n).max(0.0);
                let along = overlap_along(&throw.at(t), &throw.b, n);
                if !within((norm(n) - 1.0).abs(), 1e-6) || !within(along, late + LENGTH) {
                    panic!(
                        "the normal does not part the shapes: {along}, {cast:?}, {}",
                        at()
                    );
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
        (kinds, tally)
    });
    for kinds in kind_pairs() {
        let mut sum = Tally::default();
        for (_, t) in all.iter().filter(|(k, _)| *k == kinds) {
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
        assert!(sum.too_near < count / 50, "too many casts are not judged");
        assert!(
            sum.model_refused > sum.model_asked / 4 && sum.model_jumped_over > 0,
            "{kinds:?}: N-oracle: 20 fixed steps pass too often"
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
        let (seed, kinds, block) = jobs[k];
        let mut rng = Rng::new(seed, 0x0605_0001 << 32 | (kinds << 16 | block) as u64);
        let kinds = kind_pairs()[kinds];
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
        (kinds, [apart, compared, refused])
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
