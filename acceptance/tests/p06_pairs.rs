//! AT-06-01, AT-06-04 and AT-06-06 (gate items G6.1 and G6.4; `docs/spec/ACCEPTANCE.md`, Phase
//! 6): distance, depth, normal and contact points of every pair of shapes against the oracles,
//! near the origin and far from it, with the two shapes swapped and with both moved together.
//!
//! The functions are called directly; nothing is stepped.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p06.rs"]
mod p06;

use p03::num::*;
use p03::rng::{Rng, seeds};
use p06::distance::{core_distance, gap, gap_skipping_nothing};
use p06::engine::{Pair, Table, points, v3};
use p06::judge::{
    Answer, Limits, Touching, Truth, balls, boxes_in_world_f32, depth_is_right, judge, truth,
};
use p06::on_all_processors;
use p06::overlap::{angle, overlap};
use p06::region::{face_along, faces_against, region};
use p06::shapes::*;
use phys_collision::{CastStatus, LimitHits, SPECULATIVE_MARGIN};

/// AT-06-01: "distance and depth within 1e-4 relative + 2e-5 m". Reason: `f32` against `f64` at
/// these sizes.
const SHARE: f64 = 1.0e-4;
const LENGTH: f64 = 2.0e-5;
/// AT-06-01: "normal within 0.5 degree where the minimum is unique".
const NORMAL: f64 = 0.5 * std::f64::consts::PI / 180.0;
/// AT-06-02: "every point is within 1e-4 m of both surfaces' contact region". Reason: `f32`
/// rounding at these sizes.
const POINT: f64 = 1.0e-4;
/// `docs/spec/MATH.md` 6.4: a face is taken over an edge direction "unless the edge axis is better
/// by more than 5% of the depth plus 0.1 mm". It is for the contact points only: the least depth
/// itself is held to `SHARE` and `LENGTH`.
const FACE_SHARE: f64 = 0.05;
const FACE_LENGTH: f64 = 1.0e-4;

const LIMITS: Limits = Limits {
    share: SHARE,
    length: LENGTH,
    normal: NORMAL,
    point: POINT,
    face_share: FACE_SHARE,
    face_length: FACE_LENGTH,
};

/// Pairs of one kind pair and one case for each seed: with 10 kind pairs and 12 cases, 3,600 pairs
/// for each seed, and at least 12 for every special case of every kind pair.
const EACH: usize = 30;

fn ask(pair: &Pair, a: &Placed, b: &Placed, margin: f64) -> Answer {
    let mut hits = LimitHits::default();
    let contact = pair.contact(margin, &mut hits);
    Answer {
        distance: f64::from(pair.distance(&mut hits).distance),
        depth: pair
            .penetration(&mut hits)
            .map(|p| (f64::from(p.depth), v3(p.normal))),
        normal: v3(contact.normal),
        points: points(&contact, a, b)
            .iter()
            .map(|p| Touching {
                on_a: p.on_a,
                on_b: p.on_b,
                separation: p.separation,
            })
            .collect(),
    }
}

/// The pair margins of a case: the one of two bodies that nothing carries, and a wider one, as a
/// moving kinematic body has it (`MATH.md` 10.1).
fn margin_of(index: usize) -> f64 {
    if index % 3 == 2 {
        0.35
    } else {
        SPECULATIVE_MARGIN
    }
}

/// Every piece of work of a test: a seed, a kind pair and a case.
fn jobs() -> Vec<(u64, usize, usize)> {
    let mut all = Vec::new();
    for seed in seeds() {
        for kinds in 0..kind_pairs().len() {
            for case in 0..CASES.len() {
                all.push((seed, kinds, case));
            }
        }
    }
    all
}

/// The pairs of a piece of work are the same in all three tests: AT-06-04 is about "the scenes of
/// AT-06-01, moved away from the origin", and AT-06-06 about "every pair of AT-06-01, evaluated
/// twice".
fn pairs_of(job: (u64, usize, usize)) -> Vec<(Placed, Placed)> {
    let mut rng = generator(job, 0x0601);
    let (kinds, case) = (kind_pairs()[job.1], CASES[job.2]);
    (0..EACH)
        .map(|index| pair(&mut rng, kinds, case, index))
        .collect()
}

fn generator((seed, kinds, case): (u64, usize, usize), test: u64) -> Rng {
    Rng::new(seed, test << 16 | (kinds as u64) << 8 | case as u64)
}

/// How many pairs of a run were what.
#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    pairs: usize,
    overlapping: usize,
    beyond_the_margin: usize,
    no_one_direction: usize,
    balls_refused: usize,
}

impl Tally {
    fn sum(all: &[Tally]) -> Tally {
        let mut t = Tally::default();
        for one in all {
            t.pairs += one.pairs;
            t.overlapping += one.overlapping;
            t.beyond_the_margin += one.beyond_the_margin;
            t.no_one_direction += one.no_one_direction;
            t.balls_refused += one.balls_refused;
        }
        t
    }

    fn count(&mut self, truth: &Truth, margin: f64) {
        self.pairs += 1;
        match truth {
            Truth::Apart(gap) => self.beyond_the_margin += usize::from(*gap > margin),
            Truth::Overlapping { unique, .. } => {
                self.overlapping += 1;
                self.no_one_direction += usize::from(!unique);
            }
        }
    }
}

// AT-06-01, the oracles themselves (ACCEPTANCE.md section 1). They are held to cases whose answers
// are known exactly, and to each other where they share nothing.
// Catches: nothing in the engine. An oracle that is wrong would make every other test here say
// the wrong thing, and it would not show.
#[test]
fn at_06_01_the_oracles_know_the_exact_answers() {
    let cube = |h: f64| Shape::cuboid([h, h, h]);
    let at = |s: &Shape, p: V3, q: Q4| Placed::new(s.clone(), p, q);
    let near = |x: f64, want: f64| assert!((x - want).abs() < 1e-7, "{x} is not {want}");
    let turned = |axis: V3, degrees: f64| qexp(scale(axis, degrees.to_radians()));
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);

    // Two unit cubes side by side: the gap, and that the closest pair is not one pair.
    let a = at(&cube(0.5), [0.0; 3], IDENTITY_Q);
    let g = gap(&a, &at(&cube(0.5), [1.25, 0.25, 0.0], IDENTITY_Q));
    near(g.distance, 0.25);
    assert!(!g.unique);
    // Corner to corner: a space diagonal of 1/4, 1/4, 1/4.
    let g = gap(&a, &at(&cube(0.5), [1.25, 1.25, 1.25], IDENTITY_Q));
    near(g.distance, 0.25 * 3f64.sqrt());
    assert!(g.unique);
    near(norm(sub(g.on_a, [0.5; 3])), 0.0);
    near(norm(sub(g.on_b, [0.75; 3])), 0.0);
    // Edge to edge, crossed: one cube turned by 45 degrees about X, the other about Z; the edges
    // stand out by the half diagonal.
    let half_diagonal = 0.5 * 2f64.sqrt();
    let (p, q) = (
        at(&cube(0.5), [0.0; 3], turned(x, 45.0)),
        at(&cube(0.5), [0.0, 2.0, 0.0], turned(z, 45.0)),
    );
    let g = gap(&p, &q);
    near(g.distance, 2.0 - 2.0 * half_diagonal);
    assert!(g.unique);
    near(norm(sub(g.on_a, [0.0, half_diagonal, 0.0])), 0.0);
    // The same two, pushed into each other by 0.1: the least depth is along Y.
    let q = at(
        &cube(0.5),
        [0.0, 2.0 * half_diagonal - 0.1, 0.0],
        turned(z, 45.0),
    );
    let o = overlap(&p, &q).expect("they overlap");
    near(o.depth, 0.1);
    assert!(o.unique && angle(o.normals[0], y) < 1e-6);
    // Two cubes 0.25 into each other along X.
    let o = overlap(&a, &at(&cube(0.5), [0.75, 0.125, 0.0], IDENTITY_Q)).expect("they overlap");
    near(o.depth, 0.25);
    assert!(o.unique && angle(o.normals[0], x) < 1e-9);
    // A small cube in the middle of a large one: six ways out, all as long.
    let o = overlap(&a, &at(&cube(0.125), [0.0; 3], IDENTITY_Q)).expect("it is inside");
    near(o.depth, 0.625);
    assert!(!o.unique && o.normals.len() >= 6);
    // A small one at one side of it: one way out.
    let o = overlap(&a, &at(&cube(0.125), [0.0, -0.25, 0.0], IDENTITY_Q)).expect("it is inside");
    near(o.depth, 0.375);
    assert!(o.unique && angle(o.normals[0], scale(y, -1.0)) < 1e-9);
    // Just touching is overlapping by 0.
    let o = overlap(&a, &at(&cube(0.5), [1.0, 0.0, 0.0], IDENTITY_Q)).expect("they touch");
    assert_eq!(o.depth, 0.0);

    // Round shapes against a cube: over a face, at an edge, at a corner, inside.
    let ball = Shape::sphere(0.25);
    near(
        gap(&a, &at(&ball, [0.0, 1.0, 0.0], IDENTITY_Q)).distance,
        0.25,
    );
    let g = gap(&a, &at(&ball, [1.0, 1.0, 0.0], IDENTITY_Q));
    near(g.distance, half_diagonal - 0.25);
    let g = gap(&a, &at(&ball, [1.0, 1.0, 1.0], IDENTITY_Q));
    near(g.distance, 0.5 * 3f64.sqrt() - 0.25);
    let o = overlap(&a, &at(&ball, [0.625, 0.625, 0.0], IDENTITY_Q)).expect("they overlap");
    near(o.depth, 0.25 - 0.125 * 2f64.sqrt());
    assert!(angle(o.normals[0], unit([1.0, 1.0, 0.0])) < 1e-6);
    let o = overlap(&a, &at(&ball, [0.0, 0.0, 0.375], IDENTITY_Q)).expect("it cuts in");
    near(o.depth, 0.25 + 0.125);
    let rod = Shape::capsule(0.5, 0.125);
    // Its axis along Y beside the cube; lying over it along X; and through the middle of it.
    near(
        gap(&a, &at(&rod, [1.0, 0.0, 0.0], IDENTITY_Q)).distance,
        0.375,
    );
    let lying = at(&rod, [0.0, 0.75, 0.0], turned(z, 90.0));
    let g = gap(&a, &lying);
    near(g.distance, 0.125);
    assert!(!g.unique);
    let o = overlap(&a, &at(&rod, [0.0, 0.0, 0.25], turned(z, 90.0))).expect("it cuts in");
    near(o.depth, 0.25 + 0.125);
    // Two crossed rods, and two that meet end to end.
    let g = gap(
        &at(&rod, [0.0; 3], IDENTITY_Q),
        &at(&rod, [0.5, 0.0, 0.0], turned(x, 90.0)),
    );
    near(g.distance, 0.25);
    assert!(g.unique);
    let g = gap(
        &at(&rod, [0.0; 3], IDENTITY_Q),
        &at(&rod, [0.0, 2.0, 0.0], IDENTITY_Q),
    );
    near(g.distance, 0.75);

    // The contact polygon of two unit squares, one turned by 45 degrees: a regular octagon. No
    // four points cover more than 1/sqrt(2) of it (docs/phases/phase-06/PLAN.md, "Unclear").
    let top = at(&cube(0.5), [0.0, 1.0, 0.0], turned(y, 45.0));
    let (up, _) = face_along(&a, y).expect("a face");
    let r = region((&a, up), (&top, faces_against(&top, y)[0]), 0.02).expect("they lie over");
    assert_eq!(r.corners.len(), 8);
    near(r.area(), 2.0 * 2f64.sqrt() - 2.0);
    near(r.best_four() / r.area(), 0.5f64.sqrt());

    // The distance oracle against itself without its shortcuts, and against the overlap checker:
    // no gap along any direction is wider than the distance, and the gap along the line between
    // the closest points is the distance.
    let found = on_all_processors(kind_pairs().len(), |k| {
        let mut rng = Rng::new(seeds()[0], 0x0601_0000 + k as u64);
        let mut apart = 0;
        for index in 0..60 {
            let case = [Case::Apart, Case::Needles, Case::ParallelEdges][index % 3];
            let (a, b) = pair(&mut rng, kind_pairs()[k], case, index);
            if overlap(&a, &b).is_some() {
                assert!(gap(&a, &b).distance < 1e-9, "{a:?} {b:?}");
                continue;
            }
            apart += 1;
            let (g, all) = (gap(&a, &b), gap_skipping_nothing(&a, &b));
            assert_eq!(
                (g.distance, g.unique),
                (all.distance, all.unique),
                "{a:?} {b:?}"
            );
            // Between points this near each other the direction is made of rounding.
            if g.distance > 1e-6 {
                let n = scale(sub(g.on_b, g.on_a), 1.0 / g.distance);
                let along = -overlap_along(&a, &b, n);
                assert!(
                    (along - g.distance).abs() < 1e-6 * (1.0 + g.distance),
                    "{along} {g:?}"
                );
            }
        }
        apart
    });
    assert!(
        found.iter().all(|n| *n > 20),
        "too few pairs apart: {found:?}"
    );
}

// AT-06-01 (G6.1). Every pair of shapes against the oracles.
// Catches: a ball or an axis-aligned box used as the shape; a normal that points the wrong way; a
// missed edge-edge direction, also of edges that are only nearly parallel (the depth is then too
// large); a contact that is lost at the margin or made beyond it; a contact point that is on
// neither shape; a search that gives up and says "apart".
// Negative check (N-oracle): the model that takes a ball around each shape goes through the same
// rule, and the rule must refuse it for every pair of kinds but two spheres, for which the model
// is right.
#[test]
fn at_06_01_every_pair_against_the_oracle() {
    let jobs = jobs();
    let tallies = on_all_processors(jobs.len(), |k| {
        let kinds = kind_pairs()[jobs[k].1];
        let case = CASES[jobs[k].2];
        let mut tally = Tally::default();
        for (index, (a, b)) in pairs_of(jobs[k]).into_iter().enumerate() {
            let at = format!("seed {:#x}, {kinds:?}, {case:?}, pair {index}", jobs[k].0);
            let (truth, margin) = (truth(&a, &b), margin_of(index));
            tally.count(&truth, margin);
            let got = ask(&Pair::new(&a, &b), &a, &b, margin);
            if let Err(wrong) = judge((&a, &b), &truth, margin, &got, &LIMITS, 0.0) {
                panic!("{at}: {wrong}\n{a:?}\n{b:?}");
            }
            let model = balls(&a, &b, margin);
            let refused = judge((&a, &b), &truth, margin, &model, &LIMITS, 0.0).is_err();
            tally.balls_refused += usize::from(refused);
        }
        tally
    });
    println!("AT-06-01: {:?}", Tally::sum(&tallies));
    for (k, kinds) in kind_pairs().into_iter().enumerate() {
        let own: Vec<Tally> = tallies
            .iter()
            .zip(&jobs)
            .filter(|(_, job)| job.1 == k)
            .map(|(t, _)| *t)
            .collect();
        let t = Tally::sum(&own);
        println!("  {kinds:?}: {t:?}");
        assert!(
            t.overlapping * 5 > t.pairs && (t.pairs - t.overlapping) * 5 > t.pairs,
            "{kinds:?}: too few pairs overlap, or too few are apart: {t:?}"
        );
        assert!(
            t.no_one_direction * 3 < t.overlapping,
            "{kinds:?}: the normal of too many pairs is not judged: {t:?}"
        );
        let two_spheres = kinds == (Kind::Sphere, Kind::Sphere);
        assert!(
            if two_spheres {
                t.balls_refused == 0
            } else {
                t.balls_refused * 2 > t.pairs
            },
            "N-oracle, {kinds:?}: the model of balls: {t:?}"
        );
    }
}

// AT-06-01, a special case: a capsule whose cylinder has no length is the sphere of its radius
// (`docs/spec/MATH.md` 6.1; the user's decision, `docs/DECISIONS.md` D-058, F8). The two get the same
// pose, so every bit of the four answers must be the same, for each kind of the other shape and both
// orders. What the sphere's answers are is held to the oracles above.
// Catches: a division by the length of the axis; a capsule of that kind that touches nothing; two
// points at one place.
// Negative check (N-oracle): the same capsule with a cylinder of a hundredth of its radius goes
// through the same rule. It must be refused every time that the oracle's own distance or depth of the
// two is another one, and that is so for most pairs. (Where a sphere touches the side of the capsule, or
// two centres are one place, the longer one rightly has the same answer.)
#[test]
fn at_06_01_a_capsule_with_no_cylinder_is_a_sphere() {
    /// Pairs of one kind, one order and one case, for each seed.
    const PAIRS: usize = 10;
    let mut jobs = Vec::new();
    for seed in seeds() {
        for kind in 0..KINDS.len() {
            jobs.extend([false, true].map(|turned| (seed, kind, turned)));
        }
    }
    let found = on_all_processors(jobs.len(), |k| {
        let (seed, kind, turned) = jobs[k];
        let mut rng = Rng::new(
            seed,
            0x0601_0008 << 32 | (kind << 1 | usize::from(turned)) as u64,
        );
        let (mut touching, mut hits_of_casts, mut refused, mut told_apart) = (0, 0, 0, 0);
        for (case, index) in CASES.iter().flat_map(|c| (0..PAIRS).map(move |k| (*c, k))) {
            let (ball, other) = pair(&mut rng, (Kind::Sphere, KINDS[kind]), case, index);
            let radius = ball.radius();
            let capsule = |half: f64| Placed {
                shape: Shape::capsule(half, radius),
                ..ball.clone()
            };
            let margin = margin_of(index);
            let motion = v3_to_f32(scale(rng.unit_vec(), rng.log_range(0.01, 100.0)));
            let all = |round: &Placed| {
                let engine = if turned {
                    Pair::new(&other, round)
                } else {
                    Pair::new(round, &other)
                };
                let mut hits = LimitHits::default();
                (
                    engine.distance(&mut hits),
                    engine.penetration(&mut hits),
                    engine.contact(margin, &mut hits),
                    engine.cast(motion, &mut hits),
                    hits,
                )
            };
            let (want, got) = (all(&ball), all(&capsule(0.0)));
            assert!(
                want == got,
                "seed {seed:#x}, {:?}, {case:?}, pair {index}, the round one is {}: the sphere\n\
                 {want:?}\nthe capsule\n{got:?}\n{ball:?}\n{other:?}",
                KINDS[kind],
                if turned { "second" } else { "first" }
            );
            touching += usize::from(want.2.count > 0);
            hits_of_casts += usize::from(want.3.status == CastStatus::Hit);
            let long = capsule(0.01 * radius);
            let is_refused = want != all(&long);
            refused += usize::from(is_refused);
            // The gap, or the depth below zero. The answers are `f32`, so a difference of a few of its
            // steps need not show in them.
            let [short, longer] = [&ball, &long].map(|round| match truth(round, &other) {
                Truth::Apart(gap) => gap,
                Truth::Overlapping { depth, .. } => -depth,
            });
            if (short - longer).abs() > 4.0 * ulp32(short) {
                told_apart += 1;
                assert!(
                    is_refused,
                    "N-oracle: seed {seed:#x}, {:?}, {case:?}, pair {index}: a longer capsule passes, \
                     but the oracle says {short} and {longer}\n{ball:?}\n{other:?}",
                    KINDS[kind]
                );
            }
        }
        (touching, hits_of_casts, refused, told_apart)
    });
    let each = CASES.len() * PAIRS;
    println!(
        "AT-06-01, capsules with no cylinder: of {each}: [touch, hit, refused, told apart] {found:?}"
    );
    for (touching, hits_of_casts, refused, told_apart) in found {
        assert!(
            touching * 3 > each && hits_of_casts * 6 > each && told_apart * 4 > each * 3,
            "N-oracle: {touching} touch, {hits_of_casts} casts hit, {refused} of {each} refused, \
             {told_apart} told apart by the oracle"
        );
    }
}

// AT-06-04 (G6.4). The same pairs, moved away from the origin.
// Catches: contact arithmetic in world coordinates, which loses the small digits far out.
// Negative check (N-oracle): the least depth of two boxes from `f32` world coordinates is held to
// the same limit. It must stay inside it 1 m from the origin and break it at 4,000 m.
#[test]
fn at_06_04_far_from_the_origin() {
    const PLACES: [f64; 4] = [1.0, 100.0, 1_000.0, 4_000.0];
    let jobs = jobs();
    on_all_processors(jobs.len(), |k| {
        let kinds = kind_pairs()[jobs[k].1];
        let mut rng = generator(jobs[k], 0x0604);
        let case = CASES[jobs[k].2];
        for (index, (a, b)) in pairs_of(jobs[k]).into_iter().enumerate() {
            let margin = margin_of(index);
            let home = ask(&Pair::new(&a, &b), &a, &b, margin);
            let away = rng.unit_vec();
            for away_by in PLACES {
                let shift = scale(away, away_by);
                let (a, b) = (a.moved(IDENTITY_Q, shift), b.moved(IDENTITY_Q, shift));
                // ACCEPTANCE.md, AT-06-04: "4 ulp(distance from origin) + the AT-06-01 tolerance".
                let more = 4.0 * ulp32(away_by);
                let at = format!(
                    "seed {:#x}, {kinds:?}, {case:?}, pair {index}, {away_by} m away",
                    jobs[k].0
                );
                let truth = truth(&a, &b);
                let got = ask(&Pair::new(&a, &b), &a, &b, margin);
                if let Err(wrong) = judge((&a, &b), &truth, margin, &got, &LIMITS, more) {
                    panic!("{at}: {wrong}\n{a:?}\n{b:?}");
                }
                let signed = |x: &Answer| x.depth.map_or(x.distance, |d| -d.0);
                let (here, there) = (signed(&home), signed(&got));
                assert!(
                    (here - there).abs() <= 2.0 * LIMITS.of(here) + more,
                    "{at}: {there} where the same pair at the origin gives {here}"
                );
            }
        }
    });
    // The model, on pairs of boxes that overlap a little.
    let refused = on_all_processors(seeds().len(), |k| {
        let mut rng = Rng::new(seeds()[k], 0x0604_FFFF);
        let mut wrong = [0; 2];
        for index in 0..1_000 {
            let (a, b) = pair(&mut rng, (Kind::Box, Kind::Box), Case::Shallow, index);
            let away = rng.unit_vec();
            for (count, away_by) in wrong.iter_mut().zip([PLACES[0], PLACES[3]]) {
                let shift = scale(away, away_by);
                let (a, b) = (a.moved(IDENTITY_Q, shift), b.moved(IDENTITY_Q, shift));
                if let Some(o) = overlap(&a, &b) {
                    let least = (o.depth, &o.normals[..], o.unique);
                    let more = 4.0 * ulp32(away_by);
                    let model = boxes_in_world_f32(&a, &b);
                    let right = depth_is_right((&a, &b), least, model, &LIMITS, more);
                    *count += usize::from(right.is_err());
                }
            }
        }
        wrong
    });
    println!(
        "AT-06-04: of 1,000 pairs of boxes, those a model in f32 world coordinates gets wrong"
    );
    println!("  1 m and 4,000 m from the origin, for each seed: {refused:?}");
    assert!(
        refused.iter().all(|wrong| wrong[0] == 0 && wrong[1] > 0),
        "N-oracle: {refused:?}"
    );
}

/// Two degrees: a face that leans by less from the contact normal may give the contact points.
const LEANING: f64 = 0.035;

/// Whether the oracles say that the contact points of a pair are one set of points: one least
/// direction, and a contact polygon with no more corners than a contact has points. Where a choice
/// is left, two right answers may choose differently, and only depth, normal and the points' own
/// rules are compared.
fn one_answer(a: &Placed, b: &Placed, margin: f64, slack: f64) -> bool {
    let Some(o) = overlap(a, b) else {
        return false;
    };
    if o.steady <= slack {
        return false;
    }
    // Round shapes: the closest points of the centres or axes.
    if let Some(core) = core_distance(a, b)
        && !core.unique
    {
        return false;
    }
    let n = o.normals[0];
    let mut faces = 0;
    for (own, other, n) in [(a, b, n), (b, a, scale(n, -1.0))] {
        let Some((face, off)) = face_along(own, n) else {
            continue;
        };
        // A face that leans a little from an edge direction has points inside the margin too.
        if off > LEANING {
            continue;
        }
        faces += usize::from(off <= 1e-6);
        // Which face of the other shape meets it is a choice where several share the lowest
        // corner. None of them may give more points than a contact holds.
        for against in faces_against(other, n) {
            if region((own, face), (other, against), margin).is_some_and(|r| r.corners.len() > 4) {
                return false;
            }
        }
    }
    // Two polytopes that meet edge on edge: one point, unless a face is so nearly as good that it
    // may be taken instead.
    let polytopes = a.shape.poly().is_some() && b.shape.poly().is_some();
    let room = FACE_SHARE * o.depth + FACE_LENGTH + LIMITS.of(o.depth);
    let mut normals = Vec::new();
    for (shape, sign) in [(a, 1.0), (b, -1.0)] {
        if let Some(poly) = shape.shape.poly() {
            normals.extend(
                poly.faces
                    .iter()
                    .map(|f| scale(mat_vec(shape.rot, f.normal), sign)),
            );
        }
    }
    if faces > 0 || !polytopes {
        return true;
    }
    normals
        .iter()
        .all(|n| overlap_along(a, b, *n) > o.depth + room)
        && cross_clearly(a, b, n, slack)
}

/// Whether `slack` cannot turn the least direction `n` itself: it is the normal of a face, or that
/// of two edges that are not nearly parallel. (Round shapes: `Overlap::steady`.)
fn steady_normal(a: &Placed, b: &Placed, n: V3, slack: f64) -> bool {
    let polytopes = a.shape.poly().is_some() && b.shape.poly().is_some();
    let of_a_face = [(a, n), (b, scale(n, -1.0))]
        .iter()
        .any(|(p, n)| face_along(p, *n).is_some_and(|(_, off)| off < 1e-6));
    !polytopes || of_a_face || cross_clearly(a, b, n, slack)
}

/// Whether the two outermost edges along `n` cross at an angle at which `slack` does not move the
/// place where they cross by more than `POINT`. Between nearly parallel edges the last bit of a
/// pose moves it by centimetres; depth and normal hardly change.
fn cross_clearly(a: &Placed, b: &Placed, n: V3, slack: f64) -> bool {
    let outermost = |p: &Placed, n: V3| -> Vec<V3> {
        let Some(poly) = p.shape.poly() else {
            return Vec::new();
        };
        let at: Vec<V3> = poly.corners.iter().map(|c| p.to_world(*c)).collect();
        let top = at
            .iter()
            .map(|c| dot(*c, n))
            .fold(f64::NEG_INFINITY, f64::max);
        let on_top = |k: &usize| dot(at[*k], n) > top - 1e-7;
        let edges = poly.edges.iter().filter(|e| e.iter().all(on_top));
        edges.map(|[u, v]| unit(sub(at[*v], at[*u]))).collect()
    };
    match (&outermost(a, n)[..], &outermost(b, scale(n, -1.0))[..]) {
        ([u], [v]) => slack <= POINT * norm(cross(*u, *v)),
        _ => false,
    }
}

/// Whether two answers say the same: depth and normal, and the points where they are one set.
fn same(
    a: &Answer,
    b: &Answer,
    (unique, one_set): (bool, bool),
    margin: f64,
    more: f64,
) -> Result<(), String> {
    let near = |x: f64, y: f64| (x - y).abs() <= LIMITS.of(x) + more;
    if !near(a.distance, b.distance) {
        return Err(format!(
            "the distances are {} and {}",
            a.distance, b.distance
        ));
    }
    match (a.depth, b.depth) {
        (None, None) => {}
        (Some((d, n)), Some((e, m))) => {
            if !near(d, e) {
                return Err(format!("the depths are {d} and {e}"));
            }
            if unique && angle(n, m) > NORMAL {
                return Err(format!("the directions of the depth are {n:?} and {m:?}"));
            }
        }
        (Some((d, _)), None) | (None, Some((d, _))) if d <= LENGTH + more => {}
        _ => return Err("one says apart and one says overlapping".into()),
    }
    if one_set {
        if angle(a.normal, b.normal) > NORMAL {
            return Err(format!(
                "the contact normals are {:?} and {:?}",
                a.normal, b.normal
            ));
        }
        // Rounding decides whether a point right at the margin is one.
        let at_the_margin = |p: &Touching| p.separation > margin - LIMITS.of(margin) - more;
        let matched = |p: &Touching, all: &[Touching]| {
            at_the_margin(p)
                || all.iter().any(|q| {
                    norm(sub(p.on_a, q.on_a)) <= POINT + more
                        && norm(sub(p.on_b, q.on_b)) <= POINT + more
                        && near(p.separation, q.separation)
                })
        };
        let all = a.points.iter().all(|p| matched(p, &b.points))
            && b.points.iter().all(|p| matched(p, &a.points));
        if !all {
            return Err("the contact points are not the same".into());
        }
    }
    Ok(())
}

// AT-06-06. Each pair again with the shapes swapped, and again with both moved by one rotation and
// one shift.
// Catches: a code path for (A, B) that differs from the one for (B, A), such as a normal that is
// not turned round; anything that depends on the world's axes.
// Negative check: N-mutation at the gate review (the normal turned round in one swapped path).
// Here, every time: the rule must refuse the swapped answer if its normal is not turned back.
#[test]
fn at_06_06_swapped_and_moved_together() {
    let jobs = jobs();
    let compared = on_all_processors(jobs.len(), |k| {
        let kinds = kind_pairs()[jobs[k].1];
        let mut rng = generator(jobs[k], 0x0606);
        let (mut sets, mut unturned_refused) = (0, 0);
        let case = CASES[jobs[k].2];
        for (index, (a, b)) in pairs_of(jobs[k]).into_iter().enumerate() {
            let margin = margin_of(index);
            let at = format!("seed {:#x}, {kinds:?}, {case:?}, pair {index}", jobs[k].0);
            let (turn, shift) = (rng.quat(), scale(rng.unit_vec(), rng.range(0.0, 10.0)));
            let (c, d) = (a.moved(turn, shift), b.moved(turn, shift));
            // "4 ulp of the largest coordinate, plus the AT-06-01 tolerance".
            let far = max_abs(a.pos).max(max_abs(b.pos));
            let more = 4.0 * ulp32(far);
            let more_moved = 4.0 * ulp32(far.max(max_abs(c.pos)).max(max_abs(d.pos)));
            // The moved pose is rounded to `f32` again: its position, and its rotation on the
            // length of the shape. Where that could make another direction the least, only the
            // depth and the rules of AT-06-01 are left to compare.
            let slack = more_moved + 4.0 * ulp32(LARGEST);
            let truth = truth(&a, &b);
            let unique = overlap(&a, &b)
                .is_some_and(|o| o.steady > slack && steady_normal(&a, &b, o.normals[0], slack));
            let one_set = one_answer(&a, &b, margin, slack);
            sets += usize::from(one_set);
            let first = ask(&Pair::new(&a, &b), &a, &b, margin);

            let swapped = ask(&Pair::new(&b, &a), &b, &a, margin);
            let turned = Answer {
                distance: swapped.distance,
                depth: swapped.depth.map(|(d, n)| (d, scale(n, -1.0))),
                normal: scale(swapped.normal, -1.0),
                points: swapped
                    .points
                    .iter()
                    .map(|p| Touching {
                        on_a: p.on_b,
                        on_b: p.on_a,
                        separation: p.separation,
                    })
                    .collect(),
            };
            judge((&a, &b), &truth, margin, &turned, &LIMITS, more)
                .and_then(|()| same(&first, &turned, (unique, one_set), margin, more))
                .unwrap_or_else(|wrong| panic!("{at}, swapped: {wrong}\n{a:?}\n{b:?}"));
            if unique
                && let Some((d, n)) = turned.depth
                && d > 1e-3
            {
                let unturned = Answer {
                    depth: Some((d, scale(n, -1.0))),
                    ..turned.clone()
                };
                let refused = same(&first, &unturned, (unique, one_set), margin, more).is_err();
                assert!(
                    refused,
                    "{at}: N-oracle: a normal that is not turned back passes"
                );
                unturned_refused += 1;
            }

            let more = more_moved;
            let moved = ask(&Pair::new(&c, &d), &c, &d, margin);
            let truth = p06::judge::truth(&c, &d);
            // Back to where the first pair is.
            let home = qconj(qnormalize(turn));
            let point = |p: V3| qrot(home, sub(p, shift));
            let back = Answer {
                distance: moved.distance,
                depth: moved.depth.map(|(d, n)| (d, qrot(home, n))),
                normal: qrot(home, moved.normal),
                points: moved
                    .points
                    .iter()
                    .map(|p| Touching {
                        on_a: point(p.on_a),
                        on_b: point(p.on_b),
                        separation: p.separation,
                    })
                    .collect(),
            };
            judge((&c, &d), &truth, margin, &moved, &LIMITS, more)
                .and_then(|()| same(&first, &back, (unique, one_set), margin, more))
                .unwrap_or_else(|wrong| panic!("{at}, moved together: {wrong}\n{a:?}\n{b:?}"));
        }
        (sets, unturned_refused)
    });
    let sets: usize = compared.iter().map(|c| c.0).sum();
    let unturned: usize = compared.iter().map(|c| c.1).sum();
    println!("AT-06-06: {sets} pairs whose points were compared one by one, {unturned} unturned");
    assert!(sets > jobs.len() * EACH / 10 && unturned > jobs.len() * EACH / 10);
}

/// The places at which the points of a pair are looked at in both orders: where the pair is, and as
/// often again after a slide and a turn about the contact normal.
const LOOKS: usize = 8;

/// What the IDs of the points of two shapes are in the one order and in the other.
#[derive(Default)]
struct Names {
    /// The points found at one place in both orders: the ID in (A, B) and that in (B, A).
    both: Vec<(u32, u32)>,
    /// The same with the points of (B, A) numbered by their place in the array.
    by_place: Vec<(u32, u32)>,
}

impl Names {
    /// How many of the points have an ID that also stands for another place: of all that share an
    /// ID in one of the two orders, all but the most common pair.
    fn wrong(pairs: &[(u32, u32)]) -> usize {
        let times = |p: &(u32, u32)| pairs.iter().filter(|q| *q == p).count();
        let most = |p: &&(u32, u32)| {
            let rivals = pairs.iter().filter(|q| (q.0 == p.0) != (q.1 == p.1));
            rivals.map(times).max().is_some_and(|n| n >= times(p))
        };
        pairs.iter().filter(most).count()
    }
}

// AT-06-06, the IDs (the user's decision, `docs/DECISIONS.md` D-058, F4). An ID is a name: what it is
// may differ between (A, B) and (B, A), but two points that have one name in the one order have one
// name in the other too. So over several places of the same two shapes, each name of the one order
// goes with one name of the other. A solver that finds last tick's impulse by the ID depends on it.
// Catches: IDs that are names in one order of two kinds and numbers of an array in the other.
// Negative check (N-oracle): the engine's own points, but in (B, A) numbered by their place in the
// array, go through the same rule, and it must refuse them for every pair of two polytopes.
#[test]
fn at_06_06_ids_name_the_same_places_in_both_orders() {
    /// The share of points whose name may go with two. Reason: where a corner lies on an edge to
    /// the last bit, the point there is the corner in the one order and the crossing in the other.
    const MAY_DIFFER: f64 = 0.02;
    let jobs = jobs();
    let found = on_all_processors(jobs.len(), |k| {
        let kinds = kind_pairs()[jobs[k].1];
        let mut rng = generator(jobs[k], 0x0616);
        // Points looked at, found in both orders, named two ways, and the same numbered by place.
        let mut tally = [0usize; 4];
        for (index, (a, b)) in pairs_of(jobs[k]).into_iter().enumerate() {
            let margin = margin_of(index);
            let table = Table::new([&a.shape, &b.shape].into_iter());
            let ask = |a: &Placed, b: &Placed| {
                let mut hits = LimitHits::default();
                let contact = table.pair(a, b).contact(margin, &mut hits);
                (v3(contact.normal), points(&contact, a, b))
            };
            let n = ask(&a, &b).0;
            let least = a.ball().1.min(b.ball().1);
            let mut names = Names::default();
            for look in 0..LOOKS {
                let b = if look == 0 {
                    b.clone()
                } else {
                    let slide = scale(cross(n, rng.unit_vec()), 0.3 * least * rng.unit());
                    let turn = qexp(scale(n, rng.range(-0.5, 0.5)));
                    let rot = qmul(turn, q4_of(b.rot32));
                    let to = Placed::new(b.shape.clone(), add(b.pos, slide), rot);
                    // As deep as before, along the normal.
                    let deeper = overlap_along(&a, &to, n) - overlap_along(&a, &b, n);
                    Placed::new(to.shape, add(to.pos, scale(n, deeper)), rot)
                };
                let ((_, one), (_, other)) = (ask(&a, &b), ask(&b, &a));
                for all in [&one, &other] {
                    for (i, p) in all.iter().enumerate() {
                        let twice = all[..i].iter().any(|q| q.feature == p.feature);
                        assert!(!twice, "{kinds:?}: two points with one ID: {all:?}");
                    }
                }
                tally[0] += one.len();
                for p in &one {
                    // The point of the other order at the same place, if there is one and no
                    // second one near it.
                    let far = |q: &p06::engine::Point| {
                        norm(sub(q.on_b, p.on_a)).max(norm(sub(q.on_a, p.on_b)))
                    };
                    let mut near: Vec<(f64, usize)> =
                        other.iter().map(far).zip(0..other.len()).collect();
                    near.sort_by(|x, y| x.0.total_cmp(&y.0));
                    let [first, rest @ ..] = &near[..] else {
                        continue;
                    };
                    let alone = |q: &p06::engine::Point| norm(sub(q.on_a, p.on_a)) > 10.0 * POINT;
                    if first.0 <= POINT
                        && rest.first().is_none_or(|second| second.0 > 10.0 * POINT)
                        && one.iter().filter(|q| !alone(q)).count() == 1
                    {
                        names.both.push((p.feature, other[first.1].feature));
                        names.by_place.push((p.feature, first.1 as u32));
                    }
                }
            }
            tally[1] += names.both.len();
            tally[2] += Names::wrong(&names.both);
            tally[3] += Names::wrong(&names.by_place);
        }
        tally
    });
    for (number, kinds) in kind_pairs().into_iter().enumerate() {
        let own = found.iter().zip(&jobs).filter(|(_, job)| job.1 == number);
        let [looked, matched, wrong, by_place] =
            own.fold([0; 4], |sum, (t, _)| [0, 1, 2, 3].map(|k| sum[k] + t[k]));
        println!(
            "AT-06-06, IDs, {kinds:?}: {looked} points, {matched} at one place in both orders, \
             {wrong} with a name that goes with two; numbered by place: {by_place}"
        );
        let share = |n: usize| n as f64 / matched as f64;
        assert!(
            matched * 10 > looked * 7 && matched > 1_000,
            "{kinds:?}: too few points are at one place in both orders: {matched} of {looked}"
        );
        assert!(
            share(wrong) <= MAY_DIFFER,
            "{kinds:?}: the IDs of (A, B) and (B, A) do not name the same places: {wrong} of \
             {matched}"
        );
        // A capsule has two points at most, and the place of each is the end it is at.
        let polytopes = [Kind::Box, Kind::Hull];
        if polytopes.contains(&kinds.0) && polytopes.contains(&kinds.1) {
            assert!(
                share(by_place) > 2.0 * MAY_DIFFER,
                "{kinds:?}: N-oracle: IDs by the place in the array pass: {by_place} of {matched}"
            );
        }
    }
}
