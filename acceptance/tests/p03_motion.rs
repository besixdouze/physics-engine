//! AT-03-01, 04, 05, 06, 11 and 13, and the world-level part of AT-03-03: the motion of one
//! free body (gate items G3.1, G3.3, G3.4). `docs/spec/ACCEPTANCE.md`, section 3, Phase 3.
//! Oracles, pass rules and models are in `support/p03_rigid.rs` and `support/p03_push.rs`;
//! neither uses the engine.
//!
//! Every test runs its reference model (which the pass rule must accept, or the limit
//! could not be met) and its wrong models (which the pass rule must reject: the N-oracle
//! checks) **before** it calls the engine for the first time. Four tests have no model to
//! run. Three compare worlds of the engine with each other, so their negative checks need
//! an engine: `at_03_11_force_torque_and_impulse_wake_a_sleeping_body`,
//! `at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored` and
//! `at_03_11_force_and_torque_do_not_outlive_their_tick`. The fourth,
//! `at_03_11_set_body_state_wakes_as_its_mode_says`, reads a flag whose expected value is
//! the rule itself.
//!
//! Added in the plan fix run 3 (second test review; the user's decisions of 2026-12-10,
//! `docs/DECISIONS.md` D-036):
//! - B1: AT-03-04's shrink check runs from 60 to 120 Hz for the engine and at all three
//!   rates for the reference model (`SHRINK_RATES_ENGINE`, `SHRINK_RATES_MODEL`).
//! - M2: `at_03_11_force_at_a_point_and_torque_turn_the_body` checks the value of the
//!   turning effect of a force at a point and of a torque.
//! - m1, m2: `at_03_02_a_part_attached_or_removed_keeps_the_motion` calls `destroy_shape`
//!   and `create_shape` on a moving body.
//! - m6, m8: the two tests named last above.

#[path = "support/p03.rs"]
mod p03;

use p03::mass::{self, Geom, Part, Principal};
use p03::num::*;
use p03::push::{self, Pose, RecentreModel, Stored, Turn, TurnLimits, TurnModel, stored_of};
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

/// The turning effect of a force at a point and of a torque: `L' = L + N h (r x F + T)`
/// over a tick of `N` substeps (`push::turn_rule`; second test review, finding M2; the
/// user's decision of 2026-12-10, `docs/DECISIONS.md` D-036). ACCEPTANCE.md states the
/// rule for an impulse only, so both numbers are [PROPOSED in the Phase 3 plan fix run 3];
/// no limit that existed is changed. All in ulp of the largest term:
/// - `command`: AT-03-11's own 8, for the same reason ("a handful of multiplications and
///   one matrix product per result"). What it has to hold: `r` is the difference of two
///   stored positions, up to 2 ulp; the torque sum is stored as an `f32`, up to 1; and
///   the engine keeps the inverse moments as `f32` where the test has the moments the
///   engine reports, two roundings of one number, up to 2 ulp at the start of the tick
///   and 2 at its end. 7 in the worst case.
/// - `per_substep`: 5 more for every substep of the tick. A tick is more than one result:
///   every substep stores the angular velocity and the orientation as `f32` again
///   (`SNAPSHOT.md` 4), and the test computes the angular momentum from what is stored.
///   Half a gap on each component of `w` is at most `2^-24` of `|w|`, 1 ulp of
///   `I_max |w|`. Half a gap on each component of a unit quaternion is at most `2^-24` as
///   a 4-vector, a turn of up to `2^-23` rad, which moves `I_world w` by up to twice that
///   share of `I_max |w|`: 4 ulp.
///
/// The reference model (arithmetic in `f64`, every stored number an `f32`: D-033) is
/// measured against these limits before the engine is called, for 1, 2, 4 and 8 substeps.
const TURN_LIMITS: TurnLimits = TurnLimits {
    command: PUSH_ULP,
    per_substep: 5.0,
};
/// The wrong models of the turning effect, each with the share of the turns it applies to
/// in which the rule must reject it, and whether it applies to a turn with a force, with
/// a torque. In the turns that remain the wrong model is nearly right: the force points
/// along its arm, the torque along the axis the body is turned about, or the body spins
/// so fast that the command is lost in the rounding of its angular momentum. The shares
/// were measured on the oracle's own models, never on the engine.
const WRONG_TURN_MODELS: [(TurnModel, &str, f64, bool, bool); 4] = [
    (
        TurnModel::ForceAtCentre,
        "a force at a point acts at the centre of mass: no r x F",
        0.90,
        true,
        false,
    ),
    (
        TurnModel::ArmFromOrigin,
        "r taken from the body's origin, not from its centre of mass",
        0.90,
        true,
        false,
    ),
    (
        TurnModel::TorqueUnrotated,
        "the inverse principal moments on the world torque, unrotated",
        0.90,
        true,
        true,
    ),
    (
        TurnModel::TorqueInBodyAxes,
        "the torque read in the body's axes",
        0.90,
        false,
        true,
    ),
];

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

/// How many of AT-03-04's three rates the shrink check covers, from 60 Hz up.
///
/// The reference model keeps `f64` between steps and is held to all three: 60 to 120 Hz
/// and 120 to 240 Hz. That shows the method's error shrinks with the step.
///
/// The engine is held to the first two, 60 to 120 Hz only (the user's decision of
/// 2026-12-10, `docs/DECISIONS.md` D-036, option (a) of finding B1 of
/// `docs/phases/phase-03/P03-test-REVIEW-2.md`). Reason: the engine stores its state as
/// `f32` (`docs/spec/SNAPSHOT.md` 4). The method's error falls by four each time the step
/// is halved; the rounding of the stored state does not fall, and it is paid once for
/// every step, so at 240 Hz it is as large as the method's error or larger. Measured in
/// the plan fix run 3 on the reference model with `f32` state (`rigid::run_stored_f32`),
/// three seeds of 100 cases, largest error of a seed: 0.18% to 0.34% at 60 Hz, 0.07% to
/// 0.09% at 120 Hz and 0.03% to 0.14% at 240 Hz, where the same model with `f64` between
/// steps has 0.04% to 0.08% at 120 Hz and 0.01% to 0.02% at 240 Hz. A check from 120 to
/// 240 Hz would compare a method error with a rounding floor. The words
/// proposed for ACCEPTANCE.md section 1: "the error must shrink when the step is halved,
/// until it reaches the rounding floor of the stored f32 state"
/// (`docs/phases/phase-03/P03-accept.patch`).
///
/// No limit is changed by this: every case is still held to 2%, 1% and 0.5% at 60, 120
/// and 240 Hz (`FLIP_TOL`), model and engine alike.
const SHRINK_RATES_MODEL: usize = 3;
const SHRINK_RATES_ENGINE: usize = 2;

/// "The error must shrink when the step is halved" (ACCEPTANCE.md section 1, method
/// bounds), on the largest error over a seed's cases: from each of the first `rates` of
/// 60, 120 and 240 Hz to the next.
fn assert_shrinks(what: &str, worst: [f64; 3], rates: usize, seed: u64) {
    assert!(
        (1..rates).all(|r| worst[r] < worst[r - 1]),
        "{what}: the largest flip-interval error does not shrink with the step over the first {rates} rates: \
         {:.4}% at 60 Hz, {:.4}% at 120 Hz, {:.4}% at 240 Hz; seed {seed:#x}",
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
        let (mut model_worst, mut stored_worst) = ([0.0f64; 3], [0.0f64; 3]);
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
                // The same model with its state kept as `f32` between steps, as an engine
                // keeps it: the rule the engine is held to must accept it at every rate.
                let stored = rigid::run_stored_f32(&rotor, start, ticks, Model::Splitting);
                match rigid::flip_rule(&rotor, &start, &stored, FLIP_TOL[r], FLIP_INTERVALS) {
                    Ok(error) => stored_worst[r] = stored_worst[r].max(error),
                    Err(why) => panic!(
                        "the reference model with f32 state fails the rule, case {index} at {rate} Hz, seed {seed:#x}: {why}"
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
        println!(
            "  reference model with f32 state: worst interval error {:.4}% at 60 Hz, {:.4}% at 120 Hz, {:.4}% at 240 Hz",
            100.0 * stored_worst[0],
            100.0 * stored_worst[1],
            100.0 * stored_worst[2]
        );
        assert!(
            worst_rk4 <= RK4_REL,
            "the closed form of MATH.md 3.4 disagrees with RK4; seed {seed:#x}"
        );
        assert_shrinks("reference model", model_worst, SHRINK_RATES_MODEL, seed);
        assert_shrinks(
            "reference model with f32 state",
            stored_worst,
            SHRINK_RATES_ENGINE,
            seed,
        );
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
        println!(
            "AT-03-04: seed {seed:#x}, engine: worst interval error {:.4}% at 60 Hz, {:.4}% at 120 Hz, {:.4}% at 240 Hz",
            100.0 * worst[0],
            100.0 * worst[1],
            100.0 * worst[2]
        );
        assert_shrinks("engine", worst, SHRINK_RATES_ENGINE, seed);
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

// ---- AT-03-11: the turning effect of a force at a point and of a torque ------------------

/// One thing a body is given for one tick, and whether the body is at rest before it.
#[derive(Clone, Copy, Debug)]
struct TurnCase {
    turn: Turn,
    at_rest: bool,
}

/// Four turns for every body of `push_case`: a force at a point, a torque, both at once,
/// and a force at a point on the body at rest. Each has a point of its own, 0.1 to 2 times
/// the body's reach from its centre of mass in a direction of its own, and its own
/// directions of force and torque. The force gives the centre of mass 0.1 to 100 m/s^2;
/// the torque would give a body of the largest moment 0.1 to 50 rad/s^2.
fn turn_cases(rng: &mut Rng, case: &PushCase) -> Vec<TurnCase> {
    let center = add(
        case.start.position,
        qrot(qnormalize(case.start.rotation), case.oracle.center),
    );
    let reach = mass::body_radius(&case.parts, case.oracle.center);
    let m = case.oracle.moments;
    let most = m[0].max(m[1]).max(m[2]);
    (0..4)
        .map(|kind| {
            let point = rounded(add(
                center,
                scale(rng.unit_vec(), rng.range(0.1, 2.0) * reach),
            ));
            let force = rounded(scale(
                rng.unit_vec(),
                rng.log_range(0.1, 100.0) * case.oracle.mass,
            ));
            let torque = rounded(scale(rng.unit_vec(), rng.log_range(0.1, 50.0) * most));
            TurnCase {
                turn: Turn {
                    force: if kind == 1 { [0.0; 3] } else { force },
                    point,
                    torque: if kind == 1 || kind == 2 {
                        torque
                    } else {
                        [0.0; 3]
                    },
                },
                at_rest: kind == 3,
            }
        })
        .collect()
}

/// Where a turn starts: the case's start, or the same place at rest.
fn turn_start(case: &PushCase, turn: &TurnCase) -> Start {
    if turn.at_rest {
        Start {
            linear_velocity: [0.0; 3],
            angular_velocity: [0.0; 3],
            ..case.start
        }
    } else {
        case.start
    }
}

fn has(v: V3) -> bool {
    v != [0.0; 3]
}

/// One model of one turn against the rule: the error in ulp of the largest term.
fn judge_turn(
    case: &PushCase,
    t: &TurnCase,
    rate: u32,
    substeps: u32,
    model: TurnModel,
) -> Result<f64, String> {
    let stored = stored_by_model(&case.oracle);
    let start = turn_start(case, t);
    let before = Pose {
        origin: start.position,
        q: start.rotation,
        v: start.linear_velocity,
        w: start.angular_velocity,
    };
    let h = oracle_h(rate, substeps);
    let after = push::turn_model(&stored, &before, &t.turn, h, substeps, model);
    push::turn_rule(&stored, &before, &t.turn, h, substeps, after, &TURN_LIMITS)
}

// Catches: a force at a point that only pushes the centre of mass (no `r x F`), `r` taken
// from the body's origin, a torque applied with the inverse moments of the wrong frame, a
// torque read in the body's axes, a force or torque that changes a velocity before the
// step, and one that lasts longer than its tick.
// Negative checks (N-oracle): the four wrong models of `WRONG_TURN_MODELS` must each be
// rejected in the stated share of the turns they apply to.
//
// Second test review, finding M2: until this run the force of AT-03-11 was given at the
// centre of mass and only the linear velocity was compared, so an engine that dropped the
// lever arm or used the wrong frame for a torque passed every test. The user's decision
// of 2026-12-10 (`docs/DECISIONS.md` D-036): "check the VALUE of the angular effect: a
// force at a point gives r x F (several points and directions), and a torque is applied in
// the stated frame." The stated frame is world axes, as for every vector of the API
// (`ARCHITECTURE.md` 6).
#[test]
fn at_03_11_force_at_a_point_and_torque_turn_the_body() {
    let mut all = Vec::new();
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0311_0006);
        let cases: Vec<(PushCase, Vec<TurnCase>)> = (0..PUSH_CASES_PER_SEED)
            .map(|index| {
                let case = push_case(&mut rng, index);
                let turns = turn_cases(&mut rng, &case);
                (case, turns)
            })
            .collect();
        // For each wrong model: the turns it applies to, and those in which it is rejected.
        let mut wrong = [(0usize, 0usize); WRONG_TURN_MODELS.len()];
        let mut model_worst = [0.0f64; CANDIDATE_SUBSTEPS.len()];
        for (index, (case, turns)) in cases.iter().enumerate() {
            let stored = stored_by_model(&case.oracle);
            let m = stored.moments;
            let distinct =
                m[0].max(m[1]).max(m[2]) > (1.0 + DISTINCT_MOMENTS) * m[0].min(m[1]).min(m[2]);
            for (k, t) in turns.iter().enumerate() {
                for rate in scenes::DEFAULT_RATES_HZ {
                    for (s, &substeps) in CANDIDATE_SUBSTEPS.iter().enumerate() {
                        let judge = |model: TurnModel| judge_turn(case, t, rate, substeps, model);
                        match judge(TurnModel::Reference) {
                            Ok(error) => model_worst[s] = model_worst[s].max(error),
                            Err(why) => panic!(
                                "the reference model of a turn fails the rule, case {index}, turn {k}, {rate} Hz, \
                                 {substeps} substeps, seed {seed:#x}: {why}"
                            ),
                        }
                        for (w, (model, _, _, with_force, with_torque)) in
                            WRONG_TURN_MODELS.into_iter().enumerate()
                        {
                            let applies = match model {
                                TurnModel::TorqueUnrotated => distinct,
                                _ => {
                                    (with_force && has(t.turn.force))
                                        || (with_torque && has(t.turn.torque))
                                }
                            };
                            if applies {
                                wrong[w].0 += 1;
                                wrong[w].1 += usize::from(judge(model).is_err());
                            }
                        }
                    }
                }
            }
        }
        println!(
            "AT-03-11 turning: seed {seed:#x}, {} bodies with {} turns each; reference model: worst error \
             {:.2}, {:.2}, {:.2}, {:.2} ulp of the largest term at 1, 2, 4, 8 substeps (allowed {}, {}, {}, {})",
            cases.len(),
            cases[0].1.len(),
            model_worst[0],
            model_worst[1],
            model_worst[2],
            model_worst[3],
            TURN_LIMITS.command + TURN_LIMITS.per_substep,
            TURN_LIMITS.command + 2.0 * TURN_LIMITS.per_substep,
            TURN_LIMITS.command + 4.0 * TURN_LIMITS.per_substep,
            TURN_LIMITS.command + 8.0 * TURN_LIMITS.per_substep,
        );
        for ((model, what, share, _, _), (applies, rejected)) in
            WRONG_TURN_MODELS.into_iter().zip(wrong)
        {
            println!("  N-oracle: {what}: rejected in {rejected} of {applies} checks");
            assert!(
                applies >= 100,
                "too few turns for the wrong model {model:?} to mean anything: {applies}"
            );
            assert!(
                rejected as f64 >= share * applies as f64,
                "N-oracle: {what} passes too often: rejected in {rejected} of {applies} checks (at least {:.0}% \
                 needed); seed {seed:#x}",
                100.0 * share
            );
        }
        all.push((seed, cases));
    }

    // The engine, at its default substep count and with one substep.
    let default_substeps = scenes::default_substeps();
    let counts: Vec<Option<u32>> = if default_substeps == 1 {
        vec![None]
    } else {
        vec![None, Some(1)]
    };
    for (seed, cases) in &all {
        if !CANDIDATE_SUBSTEPS.contains(&default_substeps) {
            for (index, (case, turns)) in cases.iter().enumerate() {
                for (k, t) in turns.iter().enumerate() {
                    for rate in scenes::DEFAULT_RATES_HZ {
                        if let Err(why) =
                            judge_turn(case, t, rate, default_substeps, TurnModel::Reference)
                        {
                            panic!(
                                "the reference model of a turn fails the rule, case {index}, turn {k}, {rate} Hz, \
                                 {default_substeps} substeps, seed {seed:#x}: {why}"
                            );
                        }
                    }
                }
            }
        }
        let mut worst = vec![0.0f64; counts.len()];
        for rate in scenes::DEFAULT_RATES_HZ {
            for (index, (case, turns)) in cases.iter().enumerate() {
                for (k, t) in turns.iter().enumerate() {
                    for (c, &asked) in counts.iter().enumerate() {
                        let at = format!(
                            "case {index}, turn {k} ({:?}) at {rate} Hz, substeps {asked:?}, seed {seed:#x}",
                            t.turn
                        );
                        let mut world = scenes::new_world(&scenes::config(
                            scenes::tick_nanos(rate),
                            asked,
                            [0.0; 3],
                            scenes::capacities(2, 8, 8),
                        ));
                        let (h, substeps) = (scenes::h_of(&world), world.config().substeps);
                        let body =
                            scenes::spawn(&mut world, &case.parts, &turn_start(case, t), &mut 1);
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
                        if has(t.turn.force) {
                            world
                                .apply_force(
                                    body,
                                    scenes::vec3(t.turn.force),
                                    scenes::vec3(t.turn.point),
                                )
                                .expect("apply_force");
                        }
                        if has(t.turn.torque) {
                            world
                                .apply_torque(body, scenes::vec3(t.turn.torque))
                                .expect("apply_torque");
                        }
                        let given = pose_of(&world, body);
                        assert!(
                            given.origin == before.origin
                                && given.q == before.q
                                && given.v == before.v
                                && given.w == before.w,
                            "{at}: a force or a torque changed the body before any step"
                        );
                        scenes::plain_step(&mut world);
                        let after = pose_of(&world, body);
                        match push::turn_rule(
                            &stored,
                            &before,
                            &t.turn,
                            h,
                            substeps,
                            (after.q, after.w),
                            &TURN_LIMITS,
                        ) {
                            Ok(error) => worst[c] = worst[c].max(error),
                            Err(why) => panic!("{at}: {why}"),
                        }
                        // The same force still pushes the centre of mass as if it acted there.
                        if let Err(why) = push::push_rule(
                            before.v,
                            scale(t.turn.force, 1.0 / stored.mass),
                            h,
                            substeps,
                            &[after.v],
                            PUSH_ULP,
                        ) {
                            panic!("{at}: a force at a point: {why}");
                        }
                        // A force and a torque last one tick: the next tick is free motion.
                        scenes::plain_step(&mut world);
                        let later = pose_of(&world, body);
                        let nothing = Turn {
                            force: [0.0; 3],
                            point: t.turn.point,
                            torque: [0.0; 3],
                        };
                        if let Err(why) = push::turn_rule(
                            &stored,
                            &after,
                            &nothing,
                            h,
                            substeps,
                            (later.q, later.w),
                            &TURN_LIMITS,
                        ) {
                            panic!(
                                "{at}: in the tick after the command, with nothing given: {why}"
                            );
                        }
                        assert!(
                            later.v == after.v,
                            "{at}: the velocity of the centre of mass changed in the tick after the command, \
                             from {:?} to {:?}",
                            after.v,
                            later.v
                        );
                    }
                }
            }
        }
        println!(
            "AT-03-11 turning: seed {seed:#x}, engine: worst error {worst:.2?} ulp of the largest term at \
             substeps {counts:?} (default {default_substeps})"
        );
    }
}

// ---- AT-03-02 and AT-03-11: a part attached to or removed from a moving body --------------

/// The velocity of the centre of mass after a shape is attached or removed, in ulp of the
/// largest term (`push::recentre_rule`). [PROPOSED in the Phase 3 plan fix run 3:
/// ACCEPTANCE.md has no line for the rule of `ARCHITECTURE.md` 6; second test review,
/// finding m2.] AT-03-11's 8, for its reason: one rotation, one difference, one cross
/// product and one sum.
const RECENTRE_ULP: f64 = PUSH_ULP;
/// The origin must stay, in ulp of the largest position involved. [PROPOSED, as above.]
/// Reason: the origin is not stored. It is reported as `x_com - R(q) c`, rounded (half a
/// gap), before and after, and between the two the new centre of mass is stored, rounded
/// (half a gap): 1.5 in the worst case for the engine of D-033. An engine that rounds the
/// centre `c` after it has used it adds half a gap twice: 2.5.
const ORIGIN_ULP: f64 = 3.0;
/// The wrong models of the rule, each of which must be rejected in at least this share of
/// the checks. In the rest the wrong model is nearly right: the body turns about an axis
/// along the shift of its centre, or hardly turns at all.
const WRONG_RECENTRE_MODELS: [(RecentreModel, &str); 3] = [
    (
        RecentreModel::VelocityKept,
        "the stored velocity kept for the new centre of mass",
    ),
    (
        RecentreModel::ShiftReversed,
        "the shift taken from the new centre to the old",
    ),
    (
        RecentreModel::CentreKept,
        "the centre of mass kept in the world, so the origin moves",
    ),
];
const WRONG_RECENTRE_SHARE: f64 = 0.90;

/// A body of `push_case` and one more part, placed clear of the body, that holds 1% to
/// 99% of the mass of the two together: neither is lost in the other's rounding.
struct PartCase {
    case: PushCase,
    extra: Part,
    /// The body's parts and the extra one, and the oracle's mass properties of them.
    all_parts: Vec<Part>,
    both: Principal,
}

/// The length the error of a centre of mass is taken against, as in `p03_mass.rs`.
fn center_scale(parts: &[Part], want: &Principal) -> f64 {
    norm(want.center).max(mass::body_radius(parts, want.center))
}

fn part_case(rng: &mut Rng, index: usize) -> PartCase {
    let case = push_case(rng, index);
    let reach = mass::body_radius(&case.parts, [0.0; 3]);
    loop {
        let mut d = Draw::new(rng, 2000);
        let (geom, density) = (mass::gen_any_geom(&mut d), mass::gen_density(&mut d));
        let own = mass::body_radius(&mass::single(geom.clone(), density), [0.0; 3]);
        let rng = d.rng();
        let extra = Part {
            geom,
            pos: rounded(scale(rng.unit_vec(), rng.range(1.05, 2.0) * (reach + own))),
            rot: mass::rot32(rng.quat()),
            density,
        };
        let mut all_parts = case.parts.clone();
        all_parts.push(extra.clone());
        let both = mass::body_props(&all_parts);
        if (0.01..=0.99).contains(&(1.0 - case.oracle.mass / both.mass)) {
            return PartCase {
                case,
                extra,
                all_parts,
                both: mass::principal(&both),
            };
        }
    }
}

/// What the engine reports for the body, which must be the oracle's (AT-03-02's limit).
fn reported_as(
    world: &World,
    body: BodyHandle,
    parts: &[Part],
    want: &Principal,
    at: &str,
) -> Principal {
    let got = scenes::reported(world, body);
    if let Err(why) = mass::compare(&got, want, PUSH_MASS_REL, center_scale(parts, want), None) {
        panic!("{at}: the mass properties the engine reports are not the oracle's: {why}");
    }
    got
}

// Catches: a `destroy_shape` that does nothing, or that takes the shape away and leaves
// the mass, the centre or the inertia as they were; a `create_shape` on a moving body that
// moves its origin, turns it, or changes how it moves; a shape handle that still works
// after its shape is gone.
// Negative checks (N-oracle): the three wrong models of `WRONG_RECENTRE_MODELS` must be
// rejected; the rule of the mass properties must tell the body with its extra part from
// the body alone, both ways, in every case.
//
// Second test review, findings m1 (`destroy_shape` was never called) and m2 (no test
// reached the rule of `ARCHITECTURE.md` 6 for a shape attached to or removed from a moving
// body). The other half of m1 is in `p03_mass.rs`: a part taken out of the middle of a
// compound.
#[test]
fn at_03_02_a_part_attached_or_removed_keeps_the_motion() {
    let mut all = Vec::new();
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0311_0005);
        let cases: Vec<PartCase> = (0..PUSH_CASES_PER_SEED)
            .map(|index| part_case(&mut rng, index))
            .collect();
        let mut rejected = [0usize; WRONG_RECENTRE_MODELS.len()];
        let (mut worst_v, mut worst_o) = (0.0f64, 0.0f64);
        for (index, c) in cases.iter().enumerate() {
            let (alone, both) = (&c.case.oracle, &c.both);
            let (scale_alone, scale_both) = (
                center_scale(&c.case.parts, alone),
                center_scale(&c.all_parts, both),
            );
            assert!(
                mass::compare(both, alone, PUSH_MASS_REL, scale_alone, None).is_err()
                    && mass::compare(alone, both, PUSH_MASS_REL, scale_both, None).is_err(),
                "N-oracle: the rule of the mass properties cannot tell the body with its extra part from the \
                 body alone, case {index}, seed {seed:#x}"
            );
            // The two centres of mass in the body's frame, as an engine stores them.
            let (c_alone, c_both) = (rounded(alone.center), rounded(both.center));
            let start = start_pose(&c.case);
            for (from, to) in [(c_alone, c_both), (c_both, c_alone)] {
                let judge = |model: RecentreModel| {
                    let (before, after) = push::recentre_model(&start, from, to, model);
                    push::recentre_rule(&before, from, to, &after, RECENTRE_ULP, ORIGIN_ULP)
                };
                match judge(RecentreModel::Reference) {
                    Ok((v, o)) => (worst_v, worst_o) = (worst_v.max(v), worst_o.max(o)),
                    Err(why) => panic!(
                        "the reference model of a part attached or removed fails the rule, case {index}, seed \
                         {seed:#x}: {why}"
                    ),
                }
                for (w, (model, _)) in WRONG_RECENTRE_MODELS.into_iter().enumerate() {
                    rejected[w] += usize::from(judge(model).is_err());
                }
            }
        }
        println!(
            "AT-03-02 part attached or removed: seed {seed:#x}, {} bodies; reference model: velocity within \
             {worst_v:.2} ulp of the largest term (allowed {RECENTRE_ULP}), origin within {worst_o:.2} ulp \
             (allowed {ORIGIN_ULP})",
            cases.len()
        );
        for ((model, what), rejected) in WRONG_RECENTRE_MODELS.into_iter().zip(rejected) {
            println!(
                "  N-oracle: {what}: rejected in {rejected} of {} checks",
                2 * cases.len()
            );
            assert!(
                rejected as f64 >= WRONG_RECENTRE_SHARE * 2.0 * cases.len() as f64,
                "N-oracle: {model:?} passes too often: rejected in {rejected} of {} checks; seed {seed:#x}",
                2 * cases.len()
            );
        }
        all.push((seed, cases));
    }

    for (seed, cases) in &all {
        let (mut worst_v, mut worst_o) = (0.0f64, 0.0f64);
        for (index, c) in cases.iter().enumerate() {
            let at = format!("case {index}, seed {seed:#x}");
            let mut world = scenes::new_world(&scenes::config(
                scenes::tick_nanos(60),
                None,
                [0.0; 3],
                scenes::capacities(2, 8, 8),
            ));
            let mut next_asset = 1;
            let body = scenes::spawn(&mut world, &c.case.parts, &c.case.start, &mut next_asset);
            let alone = reported_as(&world, body, &c.case.parts, &c.case.oracle, &at);
            let before = pose_of(&world, body);

            // One more part on the moving body.
            let shape = scenes::attach(
                &mut world,
                body,
                std::slice::from_ref(&c.extra),
                &mut next_asset,
            )[0];
            let both = reported_as(
                &world,
                body,
                &c.all_parts,
                &c.both,
                &format!("{at}, part attached"),
            );
            let attached = pose_of(&world, body);
            match push::recentre_rule(
                &before,
                alone.center,
                both.center,
                &attached,
                RECENTRE_ULP,
                ORIGIN_ULP,
            ) {
                Ok((v, o)) => (worst_v, worst_o) = (worst_v.max(v), worst_o.max(o)),
                Err(why) => panic!("{at}: after create_shape on the moving body: {why}"),
            }

            // And off again.
            assert_eq!(
                world.destroy_shape(shape),
                Ok(()),
                "{at}: destroy_shape of a live shape"
            );
            let rest = reported_as(
                &world,
                body,
                &c.case.parts,
                &c.case.oracle,
                &format!("{at}, part destroyed"),
            );
            let removed = pose_of(&world, body);
            match push::recentre_rule(
                &attached,
                both.center,
                rest.center,
                &removed,
                RECENTRE_ULP,
                ORIGIN_ULP,
            ) {
                Ok((v, o)) => (worst_v, worst_o) = (worst_v.max(v), worst_o.max(o)),
                Err(why) => panic!("{at}: after destroy_shape on the moving body: {why}"),
            }
            assert_eq!(
                world.destroy_shape(shape),
                Err(PhysError::InvalidHandle),
                "{at}: the handle of a destroyed shape was taken again"
            );
            assert!(
                world.body_state(body).is_ok(),
                "{at}: the body is gone with its shape"
            );

            // What is left moves with its own mass and inertia: AT-03-11's impulse rule.
            world
                .apply_impulse(
                    body,
                    scenes::vec3(c.case.impulse),
                    scenes::vec3(c.case.point),
                )
                .expect("apply_impulse");
            let after = pose_of(&world, body);
            if let Err(why) = push::impulse_rule(
                &stored_of(&rest),
                &removed,
                c.case.impulse,
                c.case.point,
                (after.v, after.w),
                PUSH_ULP,
            ) {
                panic!("{at}: an impulse after the part was destroyed: {why}");
            }
        }
        println!(
            "AT-03-02 part attached or removed: seed {seed:#x}, engine: velocity within {worst_v:.2} ulp of the \
             largest term, origin within {worst_o:.2} ulp"
        );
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
// disabled body that sleeps as well: the command does not wake it. Both readings are the
// user's own since 2026-12-10 (D-036): the rule "covers force, torque and impulse, and a
// disabled body that is asleep stays asleep".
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

/// How a body is taken out of the simulation for a tick, and put back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Parked {
    Asleep,
    Disabled,
}

fn park(world: &mut World, body: BodyHandle, how: Parked, parked: bool) {
    match how {
        Parked::Asleep => world.set_asleep(body, parked).expect("set_asleep"),
        Parked::Disabled => world.set_enabled(body, !parked).expect("set_enabled"),
    }
}

// Catches: a force or a torque that waits on a body which is put to sleep or disabled
// before the step, and acts in a later tick; one that is left in the state after its tick.
// Negative check: the same command on the same body, not parked, must change the next
// tick, so every case's command is one that acts where nothing stops it. Like the wake
// test, this compares worlds of the engine with each other: no model runs first.
//
// Second test review, finding m6: "Not tested and not specified: a force given and then
// the body disabled or put to sleep in the same tick." The rule is the one the API already
// states for every force: it is "for the next tick" and "cleared at its end"
// (`ARCHITECTURE.md` 5, stage 8). So the sums of a body that was not simulated in that tick
// are cleared as well, and the force is lost with the tick it was for. What the test does
// not pin: whether the force acts when the body is woken or enabled again before the step
// (an open question of this run, `docs/DECISIONS.md` D-036).
#[test]
fn at_03_11_force_and_torque_do_not_outlive_their_tick() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0311_0007);
        let cases: Vec<PushCase> = (0..WAKE_CASES_PER_SEED)
            .map(|case| push_case(&mut rng, case))
            .collect();
        for (index, case) in cases.iter().enumerate() {
            let rate = scenes::DEFAULT_RATES_HZ[index % 2];
            for command in [Command::Force, Command::Torque] {
                // The control: not parked, the command changes the next tick.
                let at = format!("case {index} at {rate} Hz, {command:?}, seed {seed:#x}");
                let (mut acted, body) = pushed_world(case, rate, BodyType::Dynamic);
                let (mut free, _) = pushed_world(case, rate, BodyType::Dynamic);
                assert_eq!(give(&mut acted, body, case, command), Ok(()), "{at}");
                scenes::plain_step(&mut acted);
                scenes::plain_step(&mut free);
                assert_ne!(
                    scenes::hash_of(&acted),
                    scenes::hash_of(&free),
                    "{at}: the command does not change the next tick of a body that is awake and enabled, so \
                     this case cannot show that it is lost on a parked one"
                );

                for how in [Parked::Asleep, Parked::Disabled] {
                    let at = format!("{at}, then {how:?} before the step");
                    let (mut pushed, body) = pushed_world(case, rate, BodyType::Dynamic);
                    let (mut left_alone, twin) = pushed_world(case, rate, BodyType::Dynamic);
                    assert_eq!(give(&mut pushed, body, case, command), Ok(()), "{at}");
                    park(&mut pushed, body, how, true);
                    park(&mut left_alone, twin, how, true);
                    let parked = pose_of(&pushed, body);
                    scenes::plain_step(&mut pushed);
                    scenes::plain_step(&mut left_alone);
                    let after = pose_of(&pushed, body);
                    assert!(
                        after.origin == parked.origin
                            && after.q == parked.q
                            && after.v == parked.v
                            && after.w == parked.w,
                        "{at}: the body moved or changed a velocity in the tick it was parked for"
                    );
                    assert_eq!(
                        scenes::hash_of(&pushed),
                        scenes::hash_of(&left_alone),
                        "{at}: after the tick the command was for, the body differs from one that got no \
                         command: the force or torque sum was not cleared at the end of the tick"
                    );
                    park(&mut pushed, body, how, false);
                    park(&mut left_alone, twin, how, false);
                    for tick in 1..=WAKE_TICKS_AFTER {
                        scenes::plain_step(&mut pushed);
                        scenes::plain_step(&mut left_alone);
                        assert_eq!(
                            scenes::hash_of(&pushed),
                            scenes::hash_of(&left_alone),
                            "{at}: {tick} ticks after it was put back the body differs from one that got no \
                             command: the command outlived its tick"
                        );
                    }
                }
            }
        }
        println!(
            "AT-03-11 parked: seed {seed:#x}: {} bodies; a force or a torque on a body that is put to sleep or \
             disabled before the step is gone after that tick and never acts",
            cases.len()
        );
    }
}

/// `docs/spec/MATH.md` 1: `LINEAR_SLOP` is 2 mm and `SLEEP_SPEED` is 0.05 m/s. The wake
/// test below changes a state by a tenth of each and by ten times each, far from the
/// limits on both sides, so it does not depend on how the difference is measured (as a
/// length or by its largest component).
const LINEAR_SLOP_M: f64 = 2.0e-3;
const SLEEP_SPEED_M_S: f64 = 0.05;
const WAKE_FAR: f64 = 10.0;
const WAKE_NEAR: f64 = 0.1;

/// What `set_body_state` is given, next to the state the body has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shift {
    Nothing,
    PositionNear,
    PositionFar,
    VelocityNear,
    VelocityFar,
}

const SHIFTS: [Shift; 5] = [
    Shift::Nothing,
    Shift::PositionNear,
    Shift::PositionFar,
    Shift::VelocityNear,
    Shift::VelocityFar,
];

// Catches: a `WakeMode::Auto` that never wakes (it is `Keep`), one that always wakes (it
// is `Wake`), a `Keep` that wakes or puts to sleep, and a `Wake` that leaves a body asleep.
// No model runs first: the expected flag is read off the rule, for each of 30 situations
// per body.
//
// Second test review, finding m8: the replay inputs chose `WakeMode::Auto` at random and
// no test had an expected value for it. The rule is `MATH.md` 12 and `NETCODE.md` 4:
// `Wake` always wakes, `Keep` "never changes sleep state", `Auto` "wakes only if the new
// state differs from the old by more than `LINEAR_SLOP` or `SLEEP_SPEED`". The rules by
// which a body falls asleep on its own are Phase 9 (D-033); this is the explicit call.
#[test]
fn at_03_11_set_body_state_wakes_as_its_mode_says() {
    use phys_world::WakeMode;
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0311_0008);
        let cases: Vec<(PushCase, V3)> = (0..WAKE_CASES_PER_SEED)
            .map(|case| (push_case(&mut rng, case), rng.unit_vec()))
            .collect();
        for (index, (case, direction)) in cases.iter().enumerate() {
            for mode in [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto] {
                for asleep in [false, true] {
                    for shift in SHIFTS {
                        let at = format!(
                            "case {index}, {mode:?} on a body that is asleep: {asleep}, {shift:?}, seed {seed:#x}"
                        );
                        let (mut world, body) = pushed_world(case, 60, BodyType::Dynamic);
                        world.set_asleep(body, asleep).expect("set_asleep");
                        let old = world.body_state(body).expect("body_state");
                        assert_eq!(old.asleep, asleep, "{at}: set_asleep did not set the flag");
                        let mut new = old;
                        let moved = |from, by: f64| {
                            scenes::vec3(add(scenes::v3(from), scale(*direction, by)))
                        };
                        match shift {
                            Shift::Nothing => {}
                            Shift::PositionNear => {
                                new.position = moved(old.position, WAKE_NEAR * LINEAR_SLOP_M)
                            }
                            Shift::PositionFar => {
                                new.position = moved(old.position, WAKE_FAR * LINEAR_SLOP_M)
                            }
                            Shift::VelocityNear => {
                                new.linear_velocity =
                                    moved(old.linear_velocity, WAKE_NEAR * SLEEP_SPEED_M_S)
                            }
                            Shift::VelocityFar => {
                                new.linear_velocity =
                                    moved(old.linear_velocity, WAKE_FAR * SLEEP_SPEED_M_S)
                            }
                        }
                        // The setter does not read `asleep`: the mode decides.
                        new.asleep = !asleep;
                        assert_eq!(
                            world.set_body_state(body, &new, mode),
                            Ok(()),
                            "{at}: set_body_state refused a valid state"
                        );
                        let far = shift == Shift::PositionFar || shift == Shift::VelocityFar;
                        let want = match mode {
                            WakeMode::Wake => false,
                            WakeMode::Keep => asleep,
                            WakeMode::Auto => asleep && !far,
                        };
                        let got = world.body_state(body).expect("body_state");
                        assert_eq!(
                            got.asleep, want,
                            "{at}: after the call the body's sleep flag is {}, and the rule says {want}",
                            got.asleep
                        );
                        assert!(
                            got.linear_velocity == new.linear_velocity
                                && got.angular_velocity == new.angular_velocity,
                            "{at}: the velocities read back are not the ones given"
                        );
                    }
                }
            }
        }
        println!(
            "AT-03-11 wake modes: seed {seed:#x}: {} bodies, 30 situations each: Wake wakes, Keep keeps, Auto wakes \
             a sleeping body moved by {WAKE_FAR} times LINEAR_SLOP or SLEEP_SPEED and not by {WAKE_NEAR} times",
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
