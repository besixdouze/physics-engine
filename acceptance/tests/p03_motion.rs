//! AT-03-01, 04, 05, 06, 11 and 13, and the world-level part of AT-03-03: the motion of one
//! free body (gate items G3.1, G3.3, G3.4). `docs/spec/ACCEPTANCE.md`, section 3, Phase 3.
//! Oracles, pass rules and models are in `support/p03_rigid.rs` and `support/p03_push.rs`;
//! neither uses the engine.
//!
//! Every test runs its reference model (which the pass rule must accept, or the limit
//! could not be met) and its wrong models (which the pass rule must reject: the N-oracle
//! checks) **before** it calls the engine for the first time. Two tests have no model to
//! run: `at_03_11_force_torque_and_impulse_wake_a_sleeping_body` and
//! `at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored` compare worlds of
//! the engine with each other, so their negative checks need an engine.

#[path = "support/p03.rs"]
mod p03;

use p03::mass::{self, Geom, Part, Principal};
use p03::num::*;
use p03::push::{self, Pose, Stored};
use p03::rigid::{self, ConservationLimits, Model, OrientationLimits, PointSpeedLimits, Spin};
use p03::rng::{Draw, Rng, seeds};
use p03::scenes::{self, FallParams, FallScene, RotorScene, RotorSpec, Start};
use phys_world::{BodyDesc, BodyHandle, BodyType, PhysError, World};

// ---- Tolerances and case counts, each with its reason ------------------------------------

// AT-03-01. The bound is `(N + 1) ulp(Ymax) + h N^2 ulp(Vmax)`, computed for every tick by
// `rigid::fall_table`. Reason (ACCEPTANCE.md): "one rounding per addition, worst case". It
// holds no constant that could be named here.
/// AT-03-01: "ticks 1/30, 1/60, 1/120 and 1/240 with the default substeps".
const FALL_RATES_HZ: [u32; 4] = [30, 60, 120, 240];
/// AT-03-01: "Every seed must hold at least 100 resolving cases at every tick rate; the
/// generator draws more cases until it does."
const FALL_RESOLVING_PER_SEED: usize = 100;
const FALL_CASES_PER_SEED: usize = 100;
/// The generator gives up here and the test fails: with fewer than one resolving case in
/// 200, the test could not tell the two integrators apart at that step.
const FALL_DRAW_LIMIT: usize = 20_000;
/// The models are checked for these substep counts before the engine is asked for its
/// own; if the engine's default is another count, it is checked as well.
const CANDIDATE_SUBSTEPS: [u32; 4] = [1, 2, 4, 8];

/// AT-03-04: "ticks 1/60, 1/120 and 1/240 with one substep".
const FLIP_RATES_HZ: [u32; 3] = [60, 120, 240];
/// AT-03-04, [PROPOSED] in ACCEPTANCE.md: 2% at 60 Hz, 1% at 120 Hz, 0.5% at 240 Hz.
/// Reason (ACCEPTANCE.md): "a timing error of 2% of a 1.5 to 4 s flip is under 0.1 s".
const FLIP_TOL: [f64; 3] = [0.02, 0.01, 0.005];
/// AT-03-04: "over the first four intervals".
const FLIP_INTERVALS: usize = 4;
/// A flip run lasts 5.2 intervals: the first sign change comes within one interval of the
/// start and four whole intervals follow it. The Phase 1 model script runs as long.
const FLIP_RUN_INTERVALS: f64 = 5.2;
const FLIP_CASES_PER_SEED: usize = 100;
/// The closed form of the flip interval against Runge-Kutta steps of 0.25 ms: 1e-9
/// relative. Reason: the step's own error is about `(w dt)^4` per unit of time, which is
/// `(11 rad/s x 0.25 ms)^4 = 6e-11` at the fastest spin of AT-03-04, over runs of up to
/// 20 s; the straight line between two steps at a sign change adds less, because the
/// middle rate has no curvature where it is zero. (Review finding m10: the first text had
/// steps of 1 ms and 1e-6, a thousand times looser, where ACCEPTANCE.md reports 3e-12 for
/// the Phase 1 check script. This is the oracle's check of itself, not a limit of the
/// engine.)
const RK4_STEP: f64 = 2.5e-4;
const RK4_REL: f64 = 1.0e-9;

/// The world-level part of AT-03-03 (review finding m4): "a rotation about a non-principal
/// axis moves a body point at `w x r`", for a body with unequal moments that the engine
/// steps. ACCEPTANCE.md gives no number for it. [PROPOSED in the Phase 3 plan fix run,
/// D-034.] The three limits of `rigid::body_point_rule`, with their reasons:
/// - the chord of the turn against its tangent is `|w| h / 2` of the speed; the limit is
///   twice that, as in `p03_math.rs`;
/// - a free body with unequal moments changes its angular velocity by `h w_dot` in a step,
///   so the mean speed of the point differs from `w x r` by up to `h |w_dot| |r| / 2`; the
///   limit is twice that;
/// - the stored orientation is the result of five turns and one normalisation
///   (`MATH.md` 3.3), each a product rounded once: up to 7 roundings of half an ulp of 1
///   on each of 4 components, 8.4e-7 as a 4-vector, which moves a point at `|r|` by up to
///   twice that, 28 ulp of `|r|`. The limit is 32 ulp of `|r|`, divided by `h`.
const POINT_LIMITS: PointSpeedLimits = PointSpeedLimits {
    share_per_wh: 1.0,
    share_per_wdot_h: 1.0,
    rounding_ulp: 32.0,
};
/// Body points for each body, 0.1 to 2 m from the centre of mass.
const POINT_POINTS_PER_BODY: usize = 10;
/// The wrong models of the world-level part of AT-03-03, each with the share of checks in
/// which the rule must reject it. In the other checks the point lies near the axis of
/// rotation, where every model gives nearly no speed. The shares were measured on the
/// oracle's own models, never on the engine.
const WRONG_POINT_MODELS: [(Model, &str, f64); 3] = [
    (
        Model::RightMultiplied,
        "the body-frame derivative q (w, 0)",
        0.90,
    ),
    (
        Model::SplittingBodyAxes,
        "turns about the body axes, principal axes tilted",
        0.90,
    ),
    (Model::HalfAngle, "half the angle", 0.90),
];

/// AT-03-05, [PROPOSED] in ACCEPTANCE.md: energy within 0.5% of its start at every tick,
/// momentum size within 0.1%, momentum direction within 0.1 degree. Reason
/// (ACCEPTANCE.md): the rule "keeps the momentum vector exactly (rounding only) and its
/// energy error is bounded, not growing"; the limits "leave room for f32 over about 2,500
/// steps".
const CONSERVATION: ConservationLimits = ConservationLimits {
    energy: 0.005,
    momentum_size: 0.001,
    momentum_angle: 0.1 * std::f64::consts::PI / 180.0,
};
/// AT-03-05: "each case runs 4.2 flip intervals, or 10 s where there is no flip".
const CONSERVATION_RUN_INTERVALS: f64 = 4.2;
const NO_FLIP_SECONDS: f64 = 10.0;
const TOP_CASES_PER_SEED: usize = 100;
/// The wrong models of AT-03-05, which "must be rejected".
const WRONG_ROTATION_MODELS: [(Model, &str); 3] = [
    (
        Model::ExplicitEuler,
        "explicit Euler on the gyroscopic term",
    ),
    (
        Model::ImplicitOneNewton,
        "implicit Euler with one Newton step",
    ),
    (
        Model::SplittingBodyAxes,
        "turns about the body axes, principal axes tilted",
    ),
];

/// AT-03-06: "angle error at most (w h)^2 / 10 of the angle turned, plus 1e-4 rad; length
/// within 1e-6". Reason (ACCEPTANCE.md): one rational turn per step is `2 atan(a / 2)` for
/// an intended `a`; "the model gives (w h)^2 / 12 about every axis".
const ORIENTATION: OrientationLimits = OrientationLimits {
    length: 1.0e-6,
    angle_share: 0.1,
    angle_floor: 1.0e-4,
};
/// AT-03-06: "h from 1/60 to 1/480", as (tick rate in Hz, substeps), coarsest first.
const STEP_COMBOS: [(u32, u32); 10] = [
    (60, 1),
    (60, 2),
    (120, 1),
    (60, 4),
    (120, 2),
    (240, 1),
    (60, 8),
    (120, 4),
    (240, 2),
    (480, 1),
];
const ORIENTATION_CASES_PER_SEED: usize = 100;

/// AT-03-11: "8 ulp of the largest term". Reason (ACCEPTANCE.md): "a handful of
/// multiplications and one matrix product per result". `push::impulse_rule` and
/// `push::push_rule` say which term that is.
const PUSH_ULP: f64 = 8.0;
/// A force or gravity is followed for at most this many substeps. [PROPOSED in the Phase 3
/// plan.] Reason: every substep rounds the velocity once more, so 8 ulp in total cannot
/// hold for any number of steps; it can for 8. ACCEPTANCE.md says "for `N` steps" and gives
/// no range for `N` (review finding m6); the range is proposed for it as BC-41 in
/// `docs/research/BRIEF_CHANGES.md`.
const PUSH_MAX_STEPS: u32 = 8;
/// The mass properties the engine reports must be the oracle's within AT-03-02's limit.
const PUSH_MASS_REL: f64 = 1.0e-4;
/// Scalar inertia must be rejected when the moments differ by more than this. Below it,
/// a scalar is nearly right and the negative check claims nothing.
const DISTINCT_MOMENTS: f64 = 0.01;
/// The unscaled-gravity model must be rejected when the scale is this far from 1.
const DISTINCT_SCALE: f64 = 1.0e-3;
const PUSH_CASES_PER_SEED: usize = 100;

/// The wake rule (the user's decision of 2026-12-09, D-034): bodies for each seed, the
/// ticks a body sleeps before the command, and the ticks compared after it. The rule for
/// a disabled body (the user's decision of 2026-12-10, D-035) uses the first and the last
/// of the three. They are counts of cases and of ticks, not tolerances: both tests
/// compare bit for bit.
const WAKE_CASES_PER_SEED: usize = 20;
const WAKE_SLEEP_TICKS: u64 = 2;
const WAKE_TICKS_AFTER: u64 = 3;

/// AT-03-13: "8 ulp of v0 per step taken". Reason (ACCEPTANCE.md): "one division per step".
const DAMPING_ULP_PER_STEP: f64 = 8.0;
/// AT-03-13: "up to 600 steps".
const DAMPING_MAX_STEPS: u32 = 600;
/// AT-03-13: the explicit form "must be rejected for c h >= 0.01".
const EXPLICIT_REJECTED_FROM: f64 = 0.01;
const DAMPING_CASES_PER_SEED: usize = 100;

// ---- Shared helpers ----------------------------------------------------------------------

fn oracle_h(rate_hz: u32, substeps: u32) -> f64 {
    f64::from(scenes::expected_h(scenes::tick_nanos(rate_hz), substeps))
}

fn ticks_for(seconds: f64, rate_hz: u32) -> usize {
    (seconds * f64::from(rate_hz)).ceil() as usize
}

/// The exact `f64` of the nearest `f32`, component by component.
fn rounded(v: V3) -> V3 {
    v3_of(v3_to_f32(v))
}

fn run_scene(scene: &mut dyn scenes::Scene, ticks: usize) {
    scenes::drive(scene, ticks as u64, &mut scenes::plain_step);
}

// ---- AT-03-01 ----------------------------------------------------------------------------

struct FallSet {
    cases: Vec<(FallParams, u32)>,
    resolving: usize,
}

/// Draws cases until there are `FALL_CASES_PER_SEED` of them and `resolving_needed`
/// resolving ones. Every case goes through the two models on the way.
fn fall_set(seed: u64, rate_hz: u32, substeps: u32, resolving_needed: usize) -> FallSet {
    let mut rng = Rng::new(seed, 0x0301_0000 + u64::from(rate_hz));
    let mut set = FallSet {
        cases: Vec::new(),
        resolving: 0,
    };
    while set.cases.len() < FALL_CASES_PER_SEED || set.resolving < resolving_needed {
        let index = set.cases.len();
        assert!(
            index < FALL_DRAW_LIMIT,
            "{rate_hz} Hz, {substeps} substeps, seed {seed:#x}: {} resolving cases in {index}; the test cannot tell \
             semi-implicit from explicit Euler at this step",
            set.resolving
        );
        let p = scenes::gen_fall(&mut Draw::new(&mut rng, index));
        let ticks = scenes::fall_ticks(&p, rate_hz);
        let case = scenes::fall_case(&p, rate_hz, substeps, ticks);
        let table = rigid::fall_table(&case);
        if let Err(why) = rigid::fall_rule(&table, &rigid::fall_model_reference(&case)) {
            panic!(
                "the reference model (semi-implicit Euler in f32) fails the rule, {case:?}, seed {seed:#x}: {why}"
            );
        }
        if rigid::fall_resolving(&table) {
            set.resolving += 1;
            assert!(
                rigid::fall_rule(&table, &rigid::fall_model_explicit(&case)).is_err(),
                "N-oracle: explicit Euler passes in a resolving case, {case:?}, seed {seed:#x}"
            );
        }
        set.cases.push((p, ticks));
    }
    set
}

// Catches: explicit Euler and position updated before velocity (in resolving cases),
// hidden damping, a hard-coded 1/60 step, and anything that moves the body sideways.
// Negative check (N-oracle): explicit Euler must be rejected in every resolving case.
#[test]
fn at_03_01_free_fall_matches_the_integrator() {
    for seed in seeds() {
        println!(
            "AT-03-01 models: seed {seed:#x}; share of resolving cases in the first {FALL_CASES_PER_SEED}"
        );
        for rate in FALL_RATES_HZ {
            let shares: Vec<String> = CANDIDATE_SUBSTEPS
                .iter()
                .map(|&n| {
                    format!(
                        "{n} substeps {}%",
                        fall_set(seed, rate, n, 0).resolving * 100 / FALL_CASES_PER_SEED
                    )
                })
                .collect();
            println!("  {rate:>3} Hz: {}", shares.join(", "));
        }
    }

    let substeps = scenes::default_substeps();
    for seed in seeds() {
        for rate in FALL_RATES_HZ {
            let set = fall_set(seed, rate, substeps, FALL_RESOLVING_PER_SEED);
            println!(
                "AT-03-01 engine: seed {seed:#x}, {rate} Hz, {substeps} substeps: {} cases, {} resolving",
                set.cases.len(),
                set.resolving
            );
            for (index, (p, ticks)) in set.cases.iter().enumerate() {
                let mut scene = FallScene::new(p, rate, *ticks);
                assert_eq!(
                    scene.case.substeps, substeps,
                    "a world made with no substep count has not the default"
                );
                run_scene(&mut scene, *ticks as usize);
                if let Err(why) = scene.check() {
                    panic!("case {index} at {rate} Hz, {p:?}, seed {seed:#x}: {why}");
                }
            }
        }
    }
}

// ---- AT-03-04 ----------------------------------------------------------------------------

fn flip_cases(seed: u64, stream: u64) -> Vec<RotorSpec> {
    let mut rng = Rng::new(seed, stream);
    (0..FLIP_CASES_PER_SEED)
        .map(|case| scenes::gen_flip(&mut Draw::new(&mut rng, case)))
        .collect()
}

/// "The error must shrink when the step is halved" (ACCEPTANCE.md section 1, method
/// bounds), on the largest error over a seed's cases at 60, 120 and 240 Hz.
fn assert_shrinks(what: &str, worst: [f64; 3], seed: u64) {
    assert!(
        worst[1] < worst[0] && worst[2] < worst[1],
        "{what}: the largest flip-interval error does not shrink with the step: {:.4}% at 60 Hz, {:.4}% at 120 Hz, \
         {:.4}% at 240 Hz; seed {seed:#x}",
        100.0 * worst[0],
        100.0 * worst[1],
        100.0 * worst[2]
    );
}

// Catches: no gyroscopic term (no flip at all), scalar inertia (no flip either), an
// inertia tensor used in the wrong frame (another interval), and a method whose error
// does not shrink with the step.
// Negative check (N-oracle): a constant-angular-velocity model must be rejected.
//
// Why the cases cover only a part of AT-03-04's ranges (the user's decision of 2026-12-09,
// docs/DECISIONS.md D-033). ACCEPTANCE.md gives `I2/I1` and `I3/I2` each as 1.3 to 2.5. The
// principal moments of a solid body are sums of squares over its mass,
// `I1 = sum m (y^2 + z^2)` and so on, so `I1 + I2 - I3 = 2 sum m z^2 >= 0`: the largest
// moment is never more than the other two together. With the two ratios that reads
// `I3/I2 <= 1 + I1/I2`. At `I2/I1 = 2.5` the largest possible `I3/I2` is 1.4, and at 1.3 it
// is 1.77; the corner (2.5, 2.5) asks for `I3 = 6.25 I1` where no body can have more than
// `3.5 I1`. The engine takes mass properties from shapes only, so the test draws `I2/I1`
// from 1.3 to 2.5 and `I3/I2` from 1.3 up to that bound, held a little inside it so that the
// box's thinnest side is at least 1/50 of its longest (`scenes::flip_ratio_limit`,
// `scenes::gen_flip`). Every body that can exist in the ranges, down to that thinness, can
// be drawn. No tolerance, rate or number of the test is changed by this.
#[test]
fn at_03_04_intermediate_axis_flip() {
    let mut all = Vec::new();
    for seed in seeds() {
        let cases = flip_cases(seed, 0x0304_0001);
        let mut plan = Vec::new();
        let mut model_worst = [0.0f64; 3];
        let (mut shortest, mut longest, mut worst_rk4) = (f64::INFINITY, 0.0f64, 0.0f64);
        for (index, spec) in cases.iter().enumerate() {
            for (r, &rate) in FLIP_RATES_HZ.iter().enumerate() {
                let (rotor, start) = scenes::rotor_of(spec, oracle_h(rate, 1), 1);
                let want = rigid::flip_interval(rotor.moments, rotor.rates(&start));
                if r == 0 {
                    (shortest, longest) = (shortest.min(want), longest.max(want));
                    // The second oracle: Euler's equations integrated by Runge-Kutta.
                    let flips = rigid::rk4_flip_times(
                        rotor.moments,
                        rotor.rates(&start),
                        FLIP_RUN_INTERVALS * want,
                        RK4_STEP,
                    );
                    assert!(
                        flips.len() > FLIP_INTERVALS,
                        "oracle: RK4 finds {} sign changes, case {index}",
                        flips.len()
                    );
                    for k in 0..FLIP_INTERVALS {
                        worst_rk4 = worst_rk4.max(((flips[k + 1] - flips[k]) / want - 1.0).abs());
                    }
                }
                let ticks = ticks_for(FLIP_RUN_INTERVALS * want, rate);
                let states = rigid::run(&rotor, start, ticks, Model::Splitting);
                match rigid::flip_rule(&rotor, &start, &states, FLIP_TOL[r], FLIP_INTERVALS) {
                    Ok(error) => model_worst[r] = model_worst[r].max(error),
                    Err(why) => panic!(
                        "the reference model fails the rule, case {index} at {rate} Hz, seed {seed:#x}: {why}"
                    ),
                }
                let still = rigid::run(&rotor, start, ticks, Model::ConstantVelocity);
                assert!(
                    rigid::flip_rule(&rotor, &start, &still, FLIP_TOL[r], FLIP_INTERVALS).is_err(),
                    "N-oracle: a constant angular velocity passes, case {index} at {rate} Hz, seed {seed:#x}"
                );
                plan.push((index, r, ticks));
            }
        }
        println!(
            "AT-03-04: seed {seed:#x}, {} cases, flip intervals from {shortest:.3} s to {longest:.3} s",
            cases.len()
        );
        println!(
            "  oracle: closed form against RK4, worst relative difference {worst_rk4:.1e} (limit {RK4_REL:.0e})"
        );
        println!(
            "  reference model: worst interval error {:.4}% at 60 Hz, {:.4}% at 120 Hz, {:.4}% at 240 Hz",
            100.0 * model_worst[0],
            100.0 * model_worst[1],
            100.0 * model_worst[2]
        );
        assert!(
            worst_rk4 <= RK4_REL,
            "the closed form of MATH.md 3.4 disagrees with RK4; seed {seed:#x}"
        );
        assert_shrinks("reference model", model_worst, seed);
        all.push((seed, cases, plan));
    }

    for (seed, cases, plan) in all {
        let mut worst = [0.0f64; 3];
        for (index, r, ticks) in plan {
            let rate = FLIP_RATES_HZ[r];
            let mut scene = RotorScene::new(&cases[index], scenes::tick_nanos(rate), Some(1));
            assert_eq!(
                scene.rotor.substeps, 1,
                "a world asked for one substep has another count"
            );
            run_scene(&mut scene, ticks);
            match scene.check_flip(FLIP_TOL[r], FLIP_INTERVALS) {
                Ok(error) => worst[r] = worst[r].max(error),
                Err(why) => panic!(
                    "case {index} at {rate} Hz, {:?}, seed {seed:#x}: {why}",
                    cases[index]
                ),
            }
        }
        assert_shrinks("engine", worst, seed);
    }
}

// ---- AT-03-03, the world-level part ------------------------------------------------------

/// One substep for each tick, of 1 ms (the step of the helper test in `p03_math.rs`) and
/// of 1/240 s.
fn point_ticks() -> [u64; 2] {
    [1_000_000, scenes::tick_nanos(240)]
}

/// An orientation as an engine stores it: rounded to `f32` and normalised again.
fn stored_orientation(q: Q4) -> Q4 {
    q4_of(q4_to_f32(q))
}

// Catches: the body-frame derivative used with a world-frame angular velocity on the path
// that bodies with unequal moments take (MATH.md 3.3, the five turns), turns about the body
// axes where the principal axes are tilted, a turn by half the angle, and an inertia
// tensor that turns the body the wrong way round.
// Negative checks (N-oracle): the three wrong models of `WRONG_POINT_MODELS` must be
// rejected in the share of checks given there.
//
// Review finding m4. `at_03_03_body_point_moves_at_w_cross_r` in `p03_math.rs` turns
// through `Quat::turned`, which is the path of a body with three equal moments only. Here
// the bodies are those of AT-03-04: unequal moments, principal axes tilted against the
// body's axes, an angular velocity along no principal axis.
#[test]
fn at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r() {
    let mut all = Vec::new();
    for seed in seeds() {
        let cases = flip_cases(seed, 0x0303_0008);
        let mut rng = Rng::new(seed, 0x0303_0009);
        let points: Vec<Vec<V3>> = cases
            .iter()
            .map(|_| {
                (0..POINT_POINTS_PER_BODY)
                    .map(|_| rounded(scale(rng.unit_vec(), rng.range(0.1, 2.0))))
                    .collect()
            })
            .collect();
        let mut rejected = [0usize; WRONG_POINT_MODELS.len()];
        let mut checks = 0usize;
        for (index, spec) in cases.iter().enumerate() {
            for nanos in point_ticks() {
                let h = f64::from(scenes::expected_h(nanos, 1));
                let (rotor, start) = scenes::rotor_of(spec, h, 1);
                let reference = stored_orientation(rigid::step(&rotor, start, Model::Splitting).q);
                let wrong: Vec<Q4> = WRONG_POINT_MODELS
                    .iter()
                    .map(|(model, _, _)| stored_orientation(rigid::step(&rotor, start, *model).q))
                    .collect();
                for p in &points[index] {
                    checks += 1;
                    if let Err(why) =
                        rigid::body_point_rule(&rotor, &start, reference, *p, &POINT_LIMITS)
                    {
                        panic!(
                            "the reference model fails the rule, case {index} with a tick of {nanos} ns, seed \
                             {seed:#x}: {why}"
                        );
                    }
                    for (k, after) in wrong.iter().enumerate() {
                        if rigid::body_point_rule(&rotor, &start, *after, *p, &POINT_LIMITS)
                            .is_err()
                        {
                            rejected[k] += 1;
                        }
                    }
                }
            }
        }
        println!(
            "AT-03-03 body point of an unequal body: seed {seed:#x}, {} bodies, {checks} checks; the reference \
             model passes all",
            cases.len()
        );
        for (k, (_, name, share)) in WRONG_POINT_MODELS.iter().enumerate() {
            let got = rejected[k] as f64 / checks as f64;
            println!(
                "  N-oracle: {name}: rejected in {:.1}% of the checks (at least {:.0}% needed)",
                100.0 * got,
                100.0 * share
            );
            assert!(
                got >= *share,
                "N-oracle: the rule rejects the wrong model \"{name}\" in too few checks; seed {seed:#x}"
            );
        }
        all.push((seed, cases, points));
    }

    for (seed, cases, points) in all {
        for (index, spec) in cases.iter().enumerate() {
            for nanos in point_ticks() {
                let mut scene = RotorScene::new(spec, nanos, Some(1));
                assert_eq!(
                    scene.rotor.substeps, 1,
                    "a world asked for one substep has another count"
                );
                // The orientation as the engine stores it, and the angular velocity as it
                // was given: an engine that keeps another velocity is not excused.
                let before = Spin {
                    q: scene.spin_now().q,
                    w: scene.start.w,
                };
                run_scene(&mut scene, 1);
                let after = scene.states[0].q;
                for p in &points[index] {
                    if let Err(why) =
                        rigid::body_point_rule(&scene.rotor, &before, after, *p, &POINT_LIMITS)
                    {
                        panic!(
                            "case {index} with a tick of {nanos} ns, {:?}, seed {seed:#x}: {why}",
                            cases[index]
                        );
                    }
                }
            }
        }
    }
}

// ---- AT-03-05 ----------------------------------------------------------------------------

// Catches: explicit integration of the gyroscopic term (the energy grows), the implicit
// rule (the energy is lost), an update that turns the body about its body axes when its
// principal axes are tilted (the momentum's direction moves), and hidden angular damping.
// Negative check (N-oracle): the explicit model, the implicit model and the body-axes
// model must all be rejected.
#[test]
fn at_03_05_free_rotation_keeps_energy_and_momentum() {
    let mut all = Vec::new();
    for seed in seeds() {
        let mut cases = flip_cases(seed, 0x0305_0001);
        let flips = cases.len();
        let mut rng = Rng::new(seed, 0x0305_0002);
        cases.extend(
            (0..TOP_CASES_PER_SEED).map(|case| scenes::gen_top(&mut Draw::new(&mut rng, case))),
        );

        let mut plan = Vec::new();
        let mut rejected = [[0usize; 3]; 3];
        for (index, spec) in cases.iter().enumerate() {
            let flipping = index < flips;
            for (r, &rate) in FLIP_RATES_HZ.iter().enumerate() {
                let (rotor, start) = scenes::rotor_of(spec, oracle_h(rate, 1), 1);
                let seconds = if flipping {
                    CONSERVATION_RUN_INTERVALS
                        * rigid::flip_interval(rotor.moments, rotor.rates(&start))
                } else {
                    NO_FLIP_SECONDS
                };
                let ticks = ticks_for(seconds, rate);
                let states = rigid::run(&rotor, start, ticks, Model::Splitting);
                if let Err(why) = rigid::conservation_rule(&rotor, &start, &states, &CONSERVATION) {
                    panic!(
                        "the reference model fails the rule, case {index} at {rate} Hz, {spec:?}, seed {seed:#x}: {why}"
                    );
                }
                if flipping {
                    for (m, (model, _)) in WRONG_ROTATION_MODELS.iter().enumerate() {
                        let states = rigid::run(&rotor, start, ticks, *model);
                        if rigid::conservation_rule(&rotor, &start, &states, &CONSERVATION).is_err()
                        {
                            rejected[m][r] += 1;
                        }
                    }
                }
                plan.push((index, r, ticks));
            }
        }
        println!(
            "AT-03-05: seed {seed:#x}, {flips} flip cases and {} tops and spheres",
            cases.len() - flips
        );
        for (m, (_, name)) in WRONG_ROTATION_MODELS.iter().enumerate() {
            println!(
                "  N-oracle: {name}: rejected in {} of {flips} flip cases at 60 Hz, {} at 120 Hz, {} at 240 Hz",
                rejected[m][0], rejected[m][1], rejected[m][2]
            );
            for (r, rate) in FLIP_RATES_HZ.iter().enumerate() {
                assert_eq!(
                    rejected[m][r], flips,
                    "N-oracle: {name} is not rejected in every flip case at {rate} Hz; seed {seed:#x}"
                );
            }
        }
        all.push((seed, cases, plan));
    }

    for (seed, cases, plan) in all {
        for (index, r, ticks) in plan {
            let rate = FLIP_RATES_HZ[r];
            let mut scene = RotorScene::new(&cases[index], scenes::tick_nanos(rate), Some(1));
            assert_eq!(
                scene.rotor.substeps, 1,
                "a world asked for one substep has another count"
            );
            run_scene(&mut scene, ticks);
            if let Err(why) = scene.check_conservation(&CONSERVATION) {
                panic!(
                    "case {index} at {rate} Hz, {:?}, seed {seed:#x}: {why}",
                    cases[index]
                );
            }
        }
    }
}

// ---- AT-03-06 ----------------------------------------------------------------------------

// Catches: a quaternion that is not kept at length 1, an angle wrong by a factor (a lost
// 1/2), a turn about a body axis in place of w. It does not catch a first-order update
// with normalisation: that turns the same angle as the rule (ACCEPTANCE.md says so).
// Negative check (N-oracle): a first-order update with no normalisation must be rejected
// by the length rule, and a turn of half the angle by the angle rule.
#[test]
fn at_03_06_orientation_update_accuracy() {
    let mut all = Vec::new();
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0306_0001);
        let mut cases: Vec<(RotorSpec, u32, u32)> = Vec::new();
        for case in 0..ORIENTATION_CASES_PER_SEED {
            let mut d = Draw::new(&mut rng, case);
            let (rate, substeps) = STEP_COMBOS[d.int(0, STEP_COMBOS.len() as i64 - 1) as usize];
            cases.push((scenes::gen_equal(&mut d), rate, substeps));
        }
        // The two corners that the rule above does not pair: the fastest spin with the
        // coarsest step, and the slowest with the finest.
        for (spin, (rate, substeps)) in [
            (50.0, STEP_COMBOS[0]),
            (0.1, STEP_COMBOS[STEP_COMBOS.len() - 1]),
        ] {
            let mut spec = scenes::gen_equal(&mut Draw::new(&mut rng, 1000));
            spec.w0 = rounded(scale(unit(spec.w0), spin));
            cases.push((spec, rate, substeps));
        }

        for (index, (spec, rate, substeps)) in cases.iter().enumerate() {
            let (rotor, start) = scenes::rotor_of(spec, oracle_h(*rate, *substeps), *substeps);
            assert!(
                rotor.equal_moments(),
                "the generator made a body with unequal moments, case {index}"
            );
            let judge = |model: Model| {
                let turned: Vec<Q4> = rigid::run(&rotor, start, *rate as usize, model)
                    .iter()
                    .map(|s| s.q)
                    .collect();
                rigid::orientation_rule(
                    start.w,
                    rotor.h,
                    rotor.substeps,
                    start.q,
                    &turned,
                    &ORIENTATION,
                )
            };
            if let Err(why) = judge(Model::Splitting) {
                panic!(
                    "the reference model fails the rule, case {index}, {spec:?}, seed {seed:#x}: {why}"
                );
            }
            let by_length = judge(Model::FirstOrderNoNormalise)
                .expect_err("N-oracle: an update with no normalisation passes");
            assert!(
                by_length.contains("quaternion length"),
                "N-oracle: not the length rule that rejects it: {by_length}"
            );
            let by_angle =
                judge(Model::HalfAngle).expect_err("N-oracle: a turn of half the angle passes");
            assert!(
                by_angle.contains("turned"),
                "N-oracle: not the angle rule that rejects it: {by_angle}"
            );
        }
        println!(
            "AT-03-06: seed {seed:#x}, {} cases: the reference model passes; no normalisation is rejected by the length rule, half the angle by the angle rule",
            cases.len()
        );
        all.push((seed, cases));
    }

    for (seed, cases) in all {
        for (index, (spec, rate, substeps)) in cases.iter().enumerate() {
            let mut scene = RotorScene::new(spec, scenes::tick_nanos(*rate), Some(*substeps));
            assert_eq!(
                scene.rotor.substeps, *substeps,
                "a world asked for {substeps} substeps has another count"
            );
            run_scene(&mut scene, *rate as usize);
            if let Err(why) = scene.check_orientation(&ORIENTATION) {
                panic!(
                    "case {index}, {rate} Hz with {substeps} substeps, {spec:?}, seed {seed:#x}: {why}"
                );
            }
        }
    }
}

// ---- AT-03-11 ----------------------------------------------------------------------------

struct PushCase {
    parts: Vec<Part>,
    oracle: Principal,
    start: Start,
    impulse: V3,
    /// Where the impulse acts, in world axes.
    point: V3,
    force: V3,
    gravity: V3,
    gravity_scale: f64,
    tick_pick: u64,
}

/// A box with a mass at one end of AT-03-11's range, attached off-centre and turned.
fn corner_box(rng: &mut Rng, sides: V3, density: f64) -> Vec<Part> {
    let half = rounded(scale(sides, 0.5));
    let pos = rounded(scale(rng.unit_vec(), 0.5 * sides[0]));
    vec![Part {
        geom: Geom::Box { half },
        pos,
        rot: mass::rot32(rng.quat()),
        density,
    }]
}

/// Mass 0.01 to 1e4 kg, any inertia from AT-03-02, an impulse at a random point, a
/// gravity scale from -2 to 2.
fn push_case(rng: &mut Rng, case: usize) -> PushCase {
    let mut d = Draw::new(rng, case);
    let speed = d.log_range(0.01, 10.0);
    let gravity_scale = f64::from(d.range(-2.0, 2.0) as f32);
    let g = d.range(1.0, 20.0);
    let rng = d.rng();
    let parts = match case {
        // 0.1 m x 0.05 m x 0.02 m at 100 kg/m^3 is 0.01 kg; 2 m x 1 m x 1 m at 5000 is 1e4 kg.
        0 => corner_box(rng, [0.1, 0.05, 0.02], 100.0),
        1 => corner_box(rng, [2.0, 1.0, 1.0], 5000.0),
        _ => loop {
            let mut shape = Draw::new(rng, 1000);
            let parts = if case.is_multiple_of(2) {
                let (geom, density) = (
                    mass::gen_any_geom(&mut shape),
                    mass::gen_density(&mut shape),
                );
                let reach = mass::body_radius(&mass::single(geom.clone(), density), [0.0; 3]);
                let pos = rounded(scale(shape.rng().unit_vec(), 0.5 * reach));
                vec![Part {
                    geom,
                    pos,
                    rot: mass::rot32(shape.rng().quat()),
                    density,
                }]
            } else {
                mass::gen_compound(&mut shape)
            };
            if (0.01..=1.0e4).contains(&mass::body_props(&parts).mass) {
                break parts;
            }
        },
    };
    let oracle = mass::principal(&mass::body_props(&parts));
    let far = if case % 4 < 2 { 1.0 } else { 20.0 };
    let start = Start {
        position: rounded(scale(rng.unit_vec(), rng.range(0.0, far))),
        rotation: mass::rot32(rng.quat()),
        linear_velocity: rounded(scale(rng.unit_vec(), rng.range(0.0, 5.0))),
        angular_velocity: rounded(scale(rng.unit_vec(), rng.range(0.0, 2.0))),
    };
    let center = add(
        start.position,
        qrot(qnormalize(start.rotation), oracle.center),
    );
    let reach = mass::body_radius(&parts, oracle.center);
    PushCase {
        impulse: rounded(scale(rng.unit_vec(), speed * oracle.mass)),
        point: rounded(add(
            center,
            scale(rng.unit_vec(), rng.range(0.1, 2.0) * reach),
        )),
        force: rounded(scale(
            rng.unit_vec(),
            rng.log_range(0.1, 100.0) * oracle.mass,
        )),
        gravity: rounded(scale(rng.unit_vec(), g)),
        gravity_scale,
        tick_pick: rng.next_u64(),
        parts,
        oracle,
        start,
    }
}

/// Mass properties as the rule takes them: the principal axes as a matrix.
fn stored_of(p: &Principal) -> Stored {
    let a = p.axes;
    Stored {
        mass: p.mass,
        center: p.center,
        moments: p.moments,
        axes: [
            [a[0][0], a[1][0], a[2][0]],
            [a[0][1], a[1][1], a[2][1]],
            [a[0][2], a[1][2], a[2][2]],
        ],
    }
}

/// What an engine would store for the oracle's body: every number rounded to `f32`.
fn stored_by_model(p: &Principal) -> Stored {
    let s = stored_of(p);
    Stored {
        mass: f64::from(s.mass as f32),
        center: rounded(s.center),
        moments: rounded(s.moments),
        axes: [rounded(s.axes[0]), rounded(s.axes[1]), rounded(s.axes[2])],
    }
}

fn pose_of(world: &World, body: BodyHandle) -> Pose {
    let s = world.body_state(body).expect("body_state");
    Pose {
        origin: scenes::v3(s.position),
        q: scenes::q4(s.rotation),
        v: scenes::v3(s.linear_velocity),
        w: scenes::v3(s.angular_velocity),
    }
}

fn push_ticks(case: &PushCase, substeps: u32) -> u32 {
    1 + (case.tick_pick % u64::from((PUSH_MAX_STEPS / substeps).max(1))) as u32
}

/// The models of one case, for one tick rate and one substep count.
fn check_push_models(case: &PushCase, rate: u32, substeps: u32, seed: u64) {
    let stored = stored_by_model(&case.oracle);
    let (h, ticks) = (oracle_h(rate, substeps), push_ticks(case, substeps));
    let v0 = case.start.linear_velocity;
    let by_force = push::force_model_reference(v0, case.force, stored.mass, h, substeps, ticks);
    if let Err(why) = push::push_rule(
        v0,
        scale(case.force, 1.0 / stored.mass),
        h,
        substeps,
        &by_force,
        PUSH_ULP,
    ) {
        panic!(
            "the reference model of a force fails the rule, {rate} Hz, {substeps} substeps, seed {seed:#x}: {why}"
        );
    }
    let accel = scale(case.gravity, case.gravity_scale);
    let by_gravity =
        push::gravity_model_reference(v0, case.gravity, case.gravity_scale, h, substeps, ticks);
    if let Err(why) = push::push_rule(v0, accel, h, substeps, &by_gravity, PUSH_ULP) {
        panic!(
            "the reference model of gravity fails the rule, {rate} Hz, {substeps} substeps, seed {seed:#x}: {why}"
        );
    }
    if (case.gravity_scale - 1.0).abs() > DISTINCT_SCALE {
        let unscaled = push::gravity_model_unscaled(v0, case.gravity, h, substeps, ticks);
        assert!(
            push::push_rule(v0, accel, h, substeps, &unscaled, PUSH_ULP).is_err(),
            "N-oracle: gravity with the scale {} ignored passes; seed {seed:#x}",
            case.gravity_scale
        );
    }
}

fn start_pose(case: &PushCase) -> Pose {
    Pose {
        origin: case.start.position,
        q: case.start.rotation,
        v: case.start.linear_velocity,
        w: case.start.angular_velocity,
    }
}

// Catches: local and world inertia mixed up, scalar inertia, an impulse applied at the
// centre of mass only, a force that depends on the frame or lasts longer than its tick, a
// gravity scale that is ignored or applied to the mass.
// Negative check (N-oracle): `dw = (r x P) / I_scalar` must be rejected.
#[test]
fn at_03_11_forces_and_impulses() {
    let mut all = Vec::new();
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0311_0002);
        let cases: Vec<PushCase> = (0..PUSH_CASES_PER_SEED)
            .map(|case| push_case(&mut rng, case))
            .collect();
        let (mut distinct, mut at_centre_rejected) = (0usize, 0usize);
        let (mut lightest, mut heaviest) = (f64::INFINITY, 0.0f64);
        for (index, case) in cases.iter().enumerate() {
            (lightest, heaviest) = (
                lightest.min(case.oracle.mass),
                heaviest.max(case.oracle.mass),
            );
            let (stored, before) = (stored_by_model(&case.oracle), start_pose(case));
            let judge = |after: (V3, V3)| {
                push::impulse_rule(&stored, &before, case.impulse, case.point, after, PUSH_ULP)
            };
            if let Err(why) = judge(push::impulse_model_reference(
                &stored,
                &before,
                case.impulse,
                case.point,
            )) {
                panic!(
                    "the reference model of an impulse fails the rule, case {index}, seed {seed:#x}: {why}"
                );
            }
            let m = stored.moments;
            let (least, most) = (m[0].min(m[1]).min(m[2]), m[0].max(m[1]).max(m[2]));
            if most > (1.0 + DISTINCT_MOMENTS) * least {
                distinct += 1;
                assert!(
                    judge(push::impulse_model_scalar_inertia(
                        &stored,
                        &before,
                        case.impulse,
                        case.point
                    ))
                    .is_err(),
                    "N-oracle: scalar inertia passes, case {index} with moments {m:?}, seed {seed:#x}"
                );
            }
            if judge(push::impulse_model_at_centre(
                &stored,
                &before,
                case.impulse,
            ))
            .is_err()
            {
                at_centre_rejected += 1;
            }
            for rate in scenes::DEFAULT_RATES_HZ {
                for substeps in CANDIDATE_SUBSTEPS {
                    check_push_models(case, rate, substeps, seed);
                }
            }
        }
        println!(
            "AT-03-11: seed {seed:#x}, {} cases, mass from {lightest:.4} kg to {heaviest:.1} kg",
            cases.len()
        );
        println!(
            "  N-oracle: scalar inertia rejected in all {distinct} cases with moments more than 1% apart"
        );
        println!(
            "  an impulse moved to the centre of mass is rejected in {at_centre_rejected} of {} cases",
            cases.len()
        );
        assert!(
            distinct * 2 > cases.len(),
            "too few cases with distinct moments for the negative check to mean anything"
        );
        // Review finding m7: this model was counted and printed, and nothing was asked of
        // the count. The impulses act at random points up to twice the body's reach from
        // its centre, so the rule must tell the centre from the point in most cases.
        assert!(
            at_centre_rejected * 2 > cases.len(),
            "N-oracle: an impulse moved to the centre of mass passes the rule in half of the cases or more; \
             seed {seed:#x}"
        );
        all.push((seed, cases));
    }

    let substeps = scenes::default_substeps();
    for (seed, cases) in &all {
        for rate in scenes::DEFAULT_RATES_HZ {
            for (index, case) in cases.iter().enumerate() {
                if !CANDIDATE_SUBSTEPS.contains(&substeps) {
                    check_push_models(case, rate, substeps, *seed);
                }
                let at = format!("case {index} at {rate} Hz, seed {seed:#x}");
                let caps = scenes::capacities(2, 8, 8);
                let ticks = push_ticks(case, substeps);

                // An impulse: the velocities change at once, the pose does not.
                let mut world = scenes::new_world(&scenes::config(
                    scenes::tick_nanos(rate),
                    None,
                    [0.0; 3],
                    caps,
                ));
                let body = scenes::spawn(&mut world, &case.parts, &case.start, &mut 1);
                let reported = scenes::reported(&world, body);
                let scale_c = norm(case.oracle.center)
                    .max(mass::body_radius(&case.parts, case.oracle.center));
                if let Err(why) =
                    mass::compare(&reported, &case.oracle, PUSH_MASS_REL, scale_c, None)
                {
                    panic!(
                        "{at}: the mass properties the engine reports are not the oracle's: {why}"
                    );
                }
                let stored = stored_of(&reported);
                let before = pose_of(&world, body);
                world
                    .apply_impulse(body, scenes::vec3(case.impulse), scenes::vec3(case.point))
                    .expect("apply_impulse");
                let after = pose_of(&world, body);
                assert!(
                    before.origin == after.origin && before.q == after.q,
                    "{at}: an impulse moved the body"
                );
                if let Err(why) = push::impulse_rule(
                    &stored,
                    &before,
                    case.impulse,
                    case.point,
                    (after.v, after.w),
                    PUSH_ULP,
                ) {
                    panic!(
                        "{at}, impulse {:?} at {:?}: {why}",
                        case.impulse, case.point
                    );
                }

                // A force at the centre of mass, given again before every tick.
                let mut world = scenes::new_world(&scenes::config(
                    scenes::tick_nanos(rate),
                    None,
                    [0.0; 3],
                    caps,
                ));
                let body = scenes::spawn(&mut world, &case.parts, &case.start, &mut 1);
                let v0 = pose_of(&world, body).v;
                let mut speeds = Vec::new();
                for _ in 0..ticks {
                    let now = pose_of(&world, body);
                    let center = push::world_center(&stored, now.origin, now.q);
                    world
                        .apply_force(body, scenes::vec3(case.force), scenes::vec3(center))
                        .expect("apply_force");
                    scenes::plain_step(&mut world);
                    speeds.push(pose_of(&world, body).v);
                }
                let h = scenes::h_of(&world);
                if let Err(why) = push::push_rule(
                    v0,
                    scale(case.force, 1.0 / stored.mass),
                    h,
                    substeps,
                    &speeds,
                    PUSH_ULP,
                ) {
                    panic!("{at}, force {:?}: {why}", case.force);
                }

                // Gravity with a gravity scale, set at creation or by the setter.
                let mut world = scenes::new_world(&scenes::config(
                    scenes::tick_nanos(rate),
                    None,
                    case.gravity,
                    caps,
                ));
                let body = if index.is_multiple_of(2) {
                    let desc = BodyDesc {
                        gravity_scale: case.gravity_scale as f32,
                        ..BodyDesc::default()
                    };
                    scenes::spawn_from(&mut world, desc, &case.parts, &case.start, &mut 1)
                } else {
                    let body = scenes::spawn(&mut world, &case.parts, &case.start, &mut 1);
                    world
                        .set_gravity_scale(body, case.gravity_scale as f32)
                        .expect("set_gravity_scale");
                    body
                };
                let v0 = pose_of(&world, body).v;
                let mut speeds = Vec::new();
                for _ in 0..ticks {
                    scenes::plain_step(&mut world);
                    speeds.push(pose_of(&world, body).v);
                }
                let accel = scale(case.gravity, case.gravity_scale);
                if let Err(why) = push::push_rule(v0, accel, h, substeps, &speeds, PUSH_ULP) {
                    panic!(
                        "{at}, gravity {:?} with scale {}: {why}",
                        case.gravity, case.gravity_scale
                    );
                }
            }
        }
    }
}

// ---- AT-03-11: commands on bodies that sleep or cannot be pushed -------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Force,
    Torque,
    Impulse,
}

const COMMANDS: [Command; 3] = [Command::Force, Command::Torque, Command::Impulse];

/// The case's force at its point, the same vector as a torque, or the case's impulse at
/// its point.
fn give(
    world: &mut World,
    body: BodyHandle,
    case: &PushCase,
    command: Command,
) -> Result<(), PhysError> {
    let (force, point) = (scenes::vec3(case.force), scenes::vec3(case.point));
    match command {
        Command::Force => world.apply_force(body, force, point),
        Command::Torque => world.apply_torque(body, force),
        Command::Impulse => world.apply_impulse(body, scenes::vec3(case.impulse), point),
    }
}

/// A world with no gravity and the case's body in it, of the given type.
fn pushed_world(case: &PushCase, rate: u32, body_type: BodyType) -> (World, BodyHandle) {
    let mut world = scenes::new_world(&scenes::config(
        scenes::tick_nanos(rate),
        None,
        [0.0; 3],
        scenes::capacities(2, 8, 8),
    ));
    let desc = BodyDesc {
        body_type,
        ..BodyDesc::default()
    };
    // A static body does not move, so it is given no velocity.
    let start = if body_type == BodyType::Static {
        Start {
            linear_velocity: [0.0; 3],
            angular_velocity: [0.0; 3],
            ..case.start
        }
    } else {
        case.start
    };
    let body = scenes::spawn_from(&mut world, desc, &case.parts, &start, &mut 1);
    (world, body)
}

/// The case's dynamic body, put to sleep and stepped while it sleeps. A sleeping body is
/// not integrated (`docs/DECISIONS.md` D-033, point 2): it has a velocity here, and it
/// must be where it was.
fn slept_world(case: &PushCase, rate: u32, at: &str) -> (World, BodyHandle) {
    let (mut world, body) = pushed_world(case, rate, BodyType::Dynamic);
    world.set_asleep(body, true).expect("set_asleep");
    let asleep = world.body_state(body).expect("body_state");
    assert!(asleep.asleep, "{at}: set_asleep(true) did not set the flag");
    for _ in 0..WAKE_SLEEP_TICKS {
        scenes::plain_step(&mut world);
    }
    assert!(
        world.body_state(body).expect("body_state") == asleep,
        "{at}: a sleeping body moved, changed its velocity or woke in {WAKE_SLEEP_TICKS} ticks without a command"
    );
    (world, body)
}

// Catches: a force, torque or impulse that a sleeping body swallows; one that clears the
// flag and is then dropped; a flag that only the next step clears; a command on a sleeping
// body that acts differently from the same command on the same body awake; and a force,
// torque or impulse that moves or marks a static or kinematic body, or is refused there.
// Negative checks: they compare worlds of the engine with each other (a body woken by
// hand, with and without the command), so they need an engine; no model runs first.
//
// The user's decision of 2026-12-09 (`docs/DECISIONS.md` D-034): "a force, torque or
// impulse on a SLEEPING dynamic body clears its sleep flag and acts (as Unity's AddForce
// does). On static and kinematic bodies they are ignored and return Ok."
#[test]
fn at_03_11_force_torque_and_impulse_wake_a_sleeping_body() {
    let substeps = scenes::default_substeps();
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0311_0003);
        let cases: Vec<PushCase> = (0..WAKE_CASES_PER_SEED)
            .map(|case| push_case(&mut rng, case))
            .collect();
        for (index, case) in cases.iter().enumerate() {
            let rate = scenes::DEFAULT_RATES_HZ[index % 2];
            for command in COMMANDS {
                let at = format!("case {index} at {rate} Hz, {command:?}, seed {seed:#x}");

                // The sleeper: asleep, then the command.
                let (mut sleeper, body) = slept_world(case, rate, &at);
                let reported = scenes::reported(&sleeper, body);
                let scale_c = norm(case.oracle.center)
                    .max(mass::body_radius(&case.parts, case.oracle.center));
                if let Err(why) =
                    mass::compare(&reported, &case.oracle, PUSH_MASS_REL, scale_c, None)
                {
                    panic!(
                        "{at}: the mass properties the engine reports are not the oracle's: {why}"
                    );
                }
                let stored = stored_of(&reported);
                let before = pose_of(&sleeper, body);
                assert_eq!(
                    give(&mut sleeper, body, case, command),
                    Ok(()),
                    "{at}: the command on a sleeping body is not Ok"
                );
                assert!(
                    !sleeper.body_state(body).expect("body_state").asleep,
                    "{at}: the command did not clear the sleep flag at once"
                );

                // The twin: woken by hand, then the same command. The same state, bit for
                // bit, at once and after every tick.
                let (mut twin, twin_body) = slept_world(case, rate, &at);
                twin.set_asleep(twin_body, false).expect("set_asleep");
                // The control: woken by hand, no command. It must not be the same.
                let (mut control, control_body) = slept_world(case, rate, &at);
                control.set_asleep(control_body, false).expect("set_asleep");
                assert_eq!(
                    give(&mut twin, twin_body, case, command),
                    Ok(()),
                    "{at}: the command on an awake body is not Ok"
                );
                assert_eq!(
                    scenes::hash_of(&sleeper),
                    scenes::hash_of(&twin),
                    "{at}: right after the command the sleeper is not the body that was woken by hand and given \
                     the same command"
                );
                assert_ne!(
                    scenes::hash_of(&sleeper),
                    scenes::hash_of(&control),
                    "{at}: right after the command the sleeper is the body that got no command: the command is \
                     not in the state"
                );

                // An impulse acts in the call: the rule of AT-03-11.
                let after = pose_of(&sleeper, body);
                assert!(
                    before.origin == after.origin && before.q == after.q,
                    "{at}: the command moved the body before any step"
                );
                if command == Command::Impulse {
                    if let Err(why) = push::impulse_rule(
                        &stored,
                        &before,
                        case.impulse,
                        case.point,
                        (after.v, after.w),
                        PUSH_ULP,
                    ) {
                        panic!("{at}: the impulse on the sleeping body: {why}");
                    }
                } else {
                    assert!(
                        before.v == after.v && before.w == after.w,
                        "{at}: a force or torque changed a velocity before any step"
                    );
                }

                for tick in 1..=WAKE_TICKS_AFTER {
                    scenes::plain_step(&mut sleeper);
                    scenes::plain_step(&mut twin);
                    scenes::plain_step(&mut control);
                    assert_eq!(
                        scenes::hash_of(&sleeper),
                        scenes::hash_of(&twin),
                        "{at}: {tick} ticks after the command the sleeper differs from the body woken by hand"
                    );
                    assert_ne!(
                        scenes::hash_of(&sleeper),
                        scenes::hash_of(&control),
                        "{at}: {tick} ticks after the command the sleeper is where the body with no command is"
                    );
                    if tick == 1 && command == Command::Force {
                        // A force acts in every substep of the next tick: the rule of
                        // AT-03-11, from the velocity the body slept with.
                        let h = scenes::h_of(&sleeper);
                        let speeds = [pose_of(&sleeper, body).v];
                        if let Err(why) = push::push_rule(
                            before.v,
                            scale(case.force, 1.0 / stored.mass),
                            h,
                            substeps,
                            &speeds,
                            PUSH_ULP,
                        ) {
                            panic!("{at}: the force on the sleeping body: {why}");
                        }
                    }
                }
            }

            // Static and kinematic bodies: every command is Ok and changes nothing, in the
            // call and in the ticks after it.
            for body_type in [BodyType::Static, BodyType::Kinematic] {
                let at = format!("case {index} at {rate} Hz, a {body_type:?} body, seed {seed:#x}");
                let (mut pushed, body) = pushed_world(case, rate, body_type);
                let (mut left_alone, _) = pushed_world(case, rate, body_type);
                assert_eq!(
                    scenes::hash_of(&pushed),
                    scenes::hash_of(&left_alone),
                    "{at}: the same calls made two different worlds"
                );
                for command in COMMANDS {
                    let (hash, bytes) = (scenes::hash_of(&pushed), scenes::image_of(&pushed));
                    assert_eq!(
                        give(&mut pushed, body, case, command),
                        Ok(()),
                        "{at}: {command:?} is not Ok"
                    );
                    assert!(
                        scenes::hash_of(&pushed) == hash && scenes::image_of(&pushed) == bytes,
                        "{at}: {command:?} changed the state; it must be ignored"
                    );
                }
                for tick in 1..=WAKE_TICKS_AFTER {
                    scenes::plain_step(&mut pushed);
                    scenes::plain_step(&mut left_alone);
                    assert_eq!(
                        scenes::hash_of(&pushed),
                        scenes::hash_of(&left_alone),
                        "{at}: {tick} ticks later the body differs from one that got no command"
                    );
                }
            }
        }
        println!(
            "AT-03-11 wake: seed {seed:#x}: {} bodies; force, torque and impulse wake a sleeping body and act as \
             on the same body awake; on static and kinematic bodies they are ignored",
            cases.len()
        );
    }
}

/// The case's dynamic body, disabled; put to sleep first if `asleep` says so.
fn disabled_world(case: &PushCase, rate: u32, asleep: bool) -> (World, BodyHandle) {
    let (mut world, body) = pushed_world(case, rate, BodyType::Dynamic);
    if asleep {
        world.set_asleep(body, true).expect("set_asleep");
    }
    world.set_enabled(body, false).expect("set_enabled");
    (world, body)
}

// Catches: a force, torque or impulse that a disabled body stores and gets back when it is
// enabled again; one that changes its velocity, wakes it or enables it; one that is kept
// somewhere outside the hashed state and acts later; and one that is refused.
// Negative check: the same command on the same body while it is enabled must change the
// state hash, so every case's command is one that leaves a trace where it is not ignored.
// Like the wake test, this compares worlds of the engine with each other: it needs an
// engine, and no model runs first.
//
// The user's decision of 2026-12-10 (`docs/DECISIONS.md` D-035): "a force on a disabled
// body is ignored, as for static and kinematic; add a test." It is read here for the three
// commands, as the rule for static and kinematic bodies names them (D-034), and for a
// disabled body that sleeps as well: the command does not wake it.
#[test]
fn at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0311_0004);
        let cases: Vec<PushCase> = (0..WAKE_CASES_PER_SEED)
            .map(|case| push_case(&mut rng, case))
            .collect();
        for (index, case) in cases.iter().enumerate() {
            let rate = scenes::DEFAULT_RATES_HZ[index % 2];
            for asleep in [false, true] {
                // The control: the same body, enabled, takes each command.
                for command in COMMANDS {
                    let at = format!(
                        "case {index} at {rate} Hz, {command:?} on the enabled body (asleep: {asleep}), seed {seed:#x}"
                    );
                    let (mut enabled, body) = pushed_world(case, rate, BodyType::Dynamic);
                    if asleep {
                        enabled.set_asleep(body, true).expect("set_asleep");
                    }
                    let untouched = scenes::hash_of(&enabled);
                    assert_eq!(
                        give(&mut enabled, body, case, command),
                        Ok(()),
                        "{at}: the command is not Ok"
                    );
                    assert_ne!(
                        scenes::hash_of(&enabled),
                        untouched,
                        "{at}: the command leaves no trace in the state, so this case cannot show that a disabled \
                         body ignores it"
                    );
                }

                // The disabled body gets all three commands. It is enabled again in the same
                // tick (a command that was kept has had no step in which it could be
                // cleared) or after some ticks.
                for wait in [0, WAKE_TICKS_AFTER] {
                    let at = format!(
                        "case {index} at {rate} Hz, a disabled body (asleep: {asleep}), enabled again after {wait} \
                         ticks, seed {seed:#x}"
                    );
                    let (mut pushed, body) = disabled_world(case, rate, asleep);
                    let (mut left_alone, twin) = disabled_world(case, rate, asleep);
                    assert_eq!(
                        scenes::hash_of(&pushed),
                        scenes::hash_of(&left_alone),
                        "{at}: the same calls made two different worlds"
                    );
                    for command in COMMANDS {
                        let (hash, bytes) = (scenes::hash_of(&pushed), scenes::image_of(&pushed));
                        assert_eq!(
                            give(&mut pushed, body, case, command),
                            Ok(()),
                            "{at}: {command:?} is not Ok"
                        );
                        assert!(
                            scenes::hash_of(&pushed) == hash && scenes::image_of(&pushed) == bytes,
                            "{at}: {command:?} changed the state; it must be ignored"
                        );
                    }
                    for tick in 1..=wait {
                        scenes::plain_step(&mut pushed);
                        scenes::plain_step(&mut left_alone);
                        assert_eq!(
                            scenes::hash_of(&pushed),
                            scenes::hash_of(&left_alone),
                            "{at}: {tick} ticks later, still disabled, the body differs from one that got no command"
                        );
                    }
                    pushed.set_enabled(body, true).expect("set_enabled");
                    left_alone.set_enabled(twin, true).expect("set_enabled");
                    assert_eq!(
                        scenes::hash_of(&pushed),
                        scenes::hash_of(&left_alone),
                        "{at}: enabled again, the body differs from one that got no command"
                    );
                    for tick in 1..=WAKE_TICKS_AFTER {
                        scenes::plain_step(&mut pushed);
                        scenes::plain_step(&mut left_alone);
                        assert_eq!(
                            scenes::hash_of(&pushed),
                            scenes::hash_of(&left_alone),
                            "{at}: {tick} ticks after it was enabled again the body differs from one that got no \
                             command: something of a command was kept"
                        );
                    }
                }
            }
        }
        println!(
            "AT-03-11 disabled: seed {seed:#x}: {} bodies, awake and asleep; force, torque and impulse on a disabled \
             body are ignored: in the call, while it stays disabled and after it is enabled again",
            cases.len()
        );
    }
}

// ---- AT-03-13 ----------------------------------------------------------------------------

struct DampCase {
    v0: V3,
    w0: V3,
    linear: f64,
    angular: f64,
    share: f64,
    radius: f64,
}

/// Damping 0 to 10 per second, speed 0.1 to 10 m/s (and rad/s), up to 600 steps.
fn damp_case(rng: &mut Rng, case: usize) -> DampCase {
    let mut d = Draw::new(rng, case);
    let linear = f64::from(d.range(0.0, 10.0) as f32);
    let angular = f64::from(d.range(0.0, 10.0) as f32);
    let speed = d.log_range(0.1, 10.0);
    let spin = d.log_range(0.1, 10.0);
    let share = d.range(0.0, 1.0);
    let rng = d.rng();
    DampCase {
        v0: rounded(scale(rng.unit_vec(), speed)),
        w0: rounded(scale(rng.unit_vec(), spin)),
        linear,
        angular,
        share,
        radius: f64::from(rng.range(0.1, 1.0) as f32),
    }
}

fn damp_ticks(case: &DampCase, substeps: u32) -> u32 {
    ((case.share * f64::from(DAMPING_MAX_STEPS / substeps)).round() as u32).max(1)
}

/// The models of one case; returns whether it is a case in which the explicit form must
/// be, and was, rejected.
fn check_damping_models(case: &DampCase, rate: u32, substeps: u32, seed: u64) -> bool {
    let (h, ticks) = (oracle_h(rate, substeps), damp_ticks(case, substeps));
    let mut claimed = false;
    for (v0, c) in [(case.v0, case.linear), (case.w0, case.angular)] {
        let reference = push::damping_model_reference(v0, c, h, substeps, ticks);
        if let Err(why) = push::damping_rule(v0, c, h, substeps, &reference, DAMPING_ULP_PER_STEP) {
            panic!(
                "the reference model fails the rule, c = {c}, {rate} Hz, {substeps} substeps, seed {seed:#x}: {why}"
            );
        }
        if c * h >= EXPLICIT_REJECTED_FROM {
            claimed = true;
            let explicit = push::damping_model_explicit(v0, c, h, substeps, ticks);
            assert!(
                push::damping_rule(v0, c, h, substeps, &explicit, DAMPING_ULP_PER_STEP).is_err(),
                "N-oracle: v0 (1 - h c)^N passes with c h = {}; seed {seed:#x}",
                c * h
            );
        }
    }
    claimed
}

// Catches: hidden damping (a default that is not 0, or a body that slows with c = 0), and
// a damping formula other than the documented one (explicit, exponential, per tick in
// place of per substep), for linear and for angular velocity.
// Negative check (N-oracle): `v0 (1 - h c)^N` must be rejected for `c h >= 0.01`.
#[test]
fn at_03_13_damping_is_what_the_document_says() {
    let mut all = Vec::new();
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0313_0001);
        let cases: Vec<DampCase> = (0..DAMPING_CASES_PER_SEED)
            .map(|case| damp_case(&mut rng, case))
            .collect();
        println!("AT-03-13: seed {seed:#x}, {} cases", cases.len());
        for rate in scenes::DEFAULT_RATES_HZ {
            for substeps in CANDIDATE_SUBSTEPS {
                let claimed = cases
                    .iter()
                    .filter(|case| check_damping_models(case, rate, substeps, seed))
                    .count();
                println!(
                    "  N-oracle: {rate} Hz, {substeps} substeps: the explicit form is rejected in all {claimed} cases with c h >= 0.01"
                );
            }
        }
        all.push((seed, cases));
    }

    let defaults = BodyDesc::default();
    assert!(
        defaults.linear_damping == 0.0 && defaults.angular_damping == 0.0,
        "default damping is ({}, {}), not 0",
        defaults.linear_damping,
        defaults.angular_damping
    );
    let substeps = scenes::default_substeps();
    for (seed, cases) in &all {
        for rate in scenes::DEFAULT_RATES_HZ {
            let mut claimed = 0;
            for (index, case) in cases.iter().enumerate() {
                if check_damping_models(case, rate, substeps, *seed) {
                    claimed += 1;
                }
                let caps = scenes::capacities(2, 2, 1);
                let mut world = scenes::new_world(&scenes::config(
                    scenes::tick_nanos(rate),
                    None,
                    [0.0; 3],
                    caps,
                ));
                let parts = mass::single(
                    Geom::Sphere {
                        radius: case.radius,
                    },
                    1000.0,
                );
                let start = Start {
                    position: [0.0; 3],
                    rotation: IDENTITY_Q,
                    linear_velocity: case.v0,
                    angular_velocity: case.w0,
                };
                let (linear, angular) = (case.linear as f32, case.angular as f32);
                let body = if index.is_multiple_of(2) {
                    let desc = BodyDesc {
                        linear_damping: linear,
                        angular_damping: angular,
                        ..BodyDesc::default()
                    };
                    scenes::spawn_from(&mut world, desc, &parts, &start, &mut 1)
                } else {
                    let body = scenes::spawn(&mut world, &parts, &start, &mut 1);
                    world
                        .set_damping(body, linear, angular)
                        .expect("set_damping");
                    body
                };
                let first = pose_of(&world, body);
                let (mut linear_speeds, mut angular_speeds) = (Vec::new(), Vec::new());
                for _ in 0..damp_ticks(case, substeps) {
                    scenes::plain_step(&mut world);
                    let now = pose_of(&world, body);
                    linear_speeds.push(now.v);
                    angular_speeds.push(now.w);
                }
                let h = scenes::h_of(&world);
                let at = format!("case {index} at {rate} Hz, seed {seed:#x}");
                if let Err(why) = push::damping_rule(
                    first.v,
                    case.linear,
                    h,
                    substeps,
                    &linear_speeds,
                    DAMPING_ULP_PER_STEP,
                ) {
                    panic!("{at}, linear damping {}: {why}", case.linear);
                }
                if let Err(why) = push::damping_rule(
                    first.w,
                    case.angular,
                    h,
                    substeps,
                    &angular_speeds,
                    DAMPING_ULP_PER_STEP,
                ) {
                    panic!("{at}, angular damping {}: {why}", case.angular);
                }
            }
            assert!(
                claimed > 0,
                "at {rate} Hz with {substeps} substeps no case has c h >= 0.01; seed {seed:#x}"
            );
        }
    }
}
