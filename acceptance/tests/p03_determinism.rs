//! AT-03-09: one deterministic math module; the same hashes everywhere (gate items G3.7 and
//! E5). `docs/spec/ACCEPTANCE.md`, section 3, Phase 3; `docs/DECISIONS.md` D-033.
//!
//! What this test does on one platform, in one build profile:
//! 1. gives every function of the deterministic math module the seeded inputs of AT-03-03
//!    (`support/p03_det_inputs.rs`) and the edge inputs (a NaN, the infinities, inputs
//!    outside its domain), twice in the same process, and makes one hash line per function
//!    from the bits of its results. No scene of Phase 3 calls `sin` or `atan2`, so without
//!    these lines the module would not be compared between platforms at all (review
//!    finding M2 of `docs/phases/phase-03/P03-test-REVIEW.md`; `docs/DECISIONS.md` D-034).
//!    For an edge input the result is prescribed, and all 32 bits of every such result are
//!    compared here, on this one platform: outside its domain a function returns one fixed
//!    NaN (second test review, finding m4; the user's decision of 2026-12-10, D-036); at
//!    an infinity, and for `ln` at a zero, it returns the exact result that IEEE 754 or the
//!    limit gives, where there is one (the user's decision of 2026-12-10, D-037);
//! 2. runs the scenes of AT-03-01, 04, 05 and 08 for 600 ticks at 60 Hz, three seeds each,
//!    twice in the same process, and compares the two runs hash by hash;
//! 3. runs each scene's own physical check, so that a wrong and repeatable result is not
//!    called deterministic and left at that. For the math lines that check is AT-03-03,
//!    which measures the same functions on the same inputs against the oracle;
//! 4. writes the hashes as text lines to `target/tmp/p03-hashes-<os>-<arch>-<profile>.txt`
//!    and, uncaptured, to standard output, so that the job's log shows them.
//!
//! What it cannot do alone: compare platforms. The CI job `hashes` takes the file of
//! every platform and profile and fails unless they are the same, line by line. Nothing is
//! compared with a stored value: there is no reference file, here or in CI ("Hashes are
//! compared run against run and never against a stored value"). So `std` math inside the
//! module passes this test on one computer; it is the job that catches it, and only once
//! `docs/phases/phase-03/P03-ci.patch` is applied.
//!
//! wasm32 is one of the four platforms of AT-03-09 and CI has no test runner for it. The
//! test and the CI job both say so in their output.
//!
//! A limit, stated: the generators of the scenes draw some of their numbers with
//! `Rng::log_range`, which uses the platform's `f64` `ln` and `exp`. If two platforms
//! rounded one of those differently, a scene would start from different numbers and its
//! lines would differ for a reason that is the test's and not the engine's (INFERENCE; no
//! such difference has been seen, since no two platforms have been compared yet). The
//! inputs of the math lines use no library function at all.

#[path = "support/p03.rs"]
mod p03;

use p03::det_inputs::{
    DET_LINES_PER_SEED, DetFns, HALF_PI_BITS, OUTSIDE_NAN_BITS, PI_BITS, QUARTER_PI_BITS,
    THREE_QUARTER_PI_BITS, check_edge, det_lines, edge_results, prescribed, quiet_nan,
};
use p03::num::fnv1a;
use p03::rigid::{self, ConservationLimits, Model};
use p03::rng::{Draw, Rng, seeds};
use p03::scenes::{self, FallParams, FallScene, RotorScene, RotorSpec, Scene, StateScene};
use p03::trig;
use phys_math::det;
use std::io::Write;

// ---- Limits ------------------------------------------------------------------------------

/// AT-03-09 itself has no tolerance: "this is the determinism claim itself".
/// AT-03-09: "run for 600 ticks", "60 Hz".
const TICKS: u64 = 600;
const RATE_HZ: u32 = 60;
/// A hash line is written for every 60th tick, and one more line holds the FNV-1a of all
/// 601 hashes, so every tick counts and the log stays short.
const LINE_EVERY: usize = 60;
/// Scenes of each kind for each seed.
const CASES_PER_KIND: usize = 4;
/// Body counts of the AT-03-08 worlds, saved at tick 300 and replayed to tick 600.
const STATE_BODIES: [usize; CASES_PER_KIND] = [1, 10, 50, 200];
const STATE_SAVE_TICK: u64 = 300;

/// The physical checks use the limits of their own tests at 60 Hz (`p03_motion.rs` gives
/// the reasons). AT-03-04: 2% of the flip interval. AT-03-05: energy 0.5%, momentum size
/// 0.1%, momentum direction 0.1 degree.
const FLIP_TOL_60_HZ: f64 = 0.02;
const FLIP_INTERVALS: usize = 4;
const CONSERVATION: ConservationLimits = ConservationLimits {
    energy: 0.005,
    momentum_size: 0.001,
    momentum_angle: 0.1 * std::f64::consts::PI / 180.0,
};
/// A flip scene is used if the reference model changes sign at least twice in the first
/// nine tenths of the run. The last tenth is left out so that an engine within 2% of the
/// model's timing shows the same sign changes before the run ends.
const FLIP_WINDOW: f64 = 0.9;
const CANDIDATE_SUBSTEPS: [u32; 4] = [1, 2, 4, 8];

// ---- Scenes ------------------------------------------------------------------------------

enum Kind {
    Fall(FallParams),
    /// A flip scene and the number of intervals its check covers.
    Flip(RotorSpec, usize),
    Spin(RotorSpec),
    State(u64, usize),
}

struct Case {
    name: &'static str,
    seed: u64,
    index: usize,
    kind: Kind,
}

fn oracle_h(substeps: u32) -> f64 {
    f64::from(scenes::expected_h(scenes::tick_nanos(RATE_HZ), substeps))
}

fn check_fall_model(p: &FallParams, substeps: u32) {
    let case = scenes::fall_case(p, RATE_HZ, substeps, TICKS as u32);
    if let Err(why) = rigid::fall_rule(
        &rigid::fall_table(&case),
        &rigid::fall_model_reference(&case),
    ) {
        panic!("the reference model fails the free-fall rule over {TICKS} ticks, {case:?}: {why}");
    }
}

/// The scenes of one seed. Every reference model goes through its pass rule here, before
/// any engine call.
fn cases(seed: u64) -> Vec<Case> {
    let mut out = Vec::new();
    let mut rng = Rng::new(seed, 0x0309_0001);
    for index in 0..CASES_PER_KIND {
        let p = scenes::gen_fall(&mut Draw::new(&mut rng, 1000));
        for substeps in CANDIDATE_SUBSTEPS {
            check_fall_model(&p, substeps);
        }
        out.push(Case {
            name: "at-03-01-free-fall",
            seed,
            index,
            kind: Kind::Fall(p),
        });
    }

    let h = oracle_h(1);
    let mut flips = Vec::new();
    while flips.len() < CASES_PER_KIND + CASES_PER_KIND / 2 {
        let spec = scenes::gen_flip(&mut Draw::new(&mut rng, 1000));
        let (rotor, start) = scenes::rotor_of(&spec, h, 1);
        let states = rigid::run(&rotor, start, TICKS as usize, Model::Splitting);
        let seconds = TICKS as f64 / f64::from(RATE_HZ);
        let early = rigid::flip_times(&rotor, &start, &states)
            .iter()
            .filter(|t| **t < FLIP_WINDOW * seconds)
            .count();
        if early < 2 {
            continue;
        }
        let intervals = (early - 1).min(FLIP_INTERVALS);
        if let Err(why) = rigid::flip_rule(&rotor, &start, &states, FLIP_TOL_60_HZ, intervals) {
            panic!("the reference model fails the flip rule, {spec:?}: {why}");
        }
        if let Err(why) = rigid::conservation_rule(&rotor, &start, &states, &CONSERVATION) {
            panic!(
                "the reference model fails the conservation rule over {TICKS} ticks, {spec:?}: {why}"
            );
        }
        flips.push((spec, intervals));
    }
    let spins: Vec<RotorSpec> = flips
        .split_off(CASES_PER_KIND)
        .into_iter()
        .map(|(spec, _)| spec)
        .collect();
    for (index, (spec, intervals)) in flips.into_iter().enumerate() {
        out.push(Case {
            name: "at-03-04-flip",
            seed,
            index,
            kind: Kind::Flip(spec, intervals),
        });
    }

    // AT-03-05: "as AT-03-04, plus symmetric tops and spheres".
    let mut index = 0;
    for spec in spins {
        out.push(Case {
            name: "at-03-05-rotation",
            seed,
            index,
            kind: Kind::Spin(spec),
        });
        index += 1;
    }
    while index < CASES_PER_KIND {
        let spec = scenes::gen_top(&mut Draw::new(&mut rng, 1000));
        let (rotor, start) = scenes::rotor_of(&spec, h, 1);
        let states = rigid::run(&rotor, start, TICKS as usize, Model::Splitting);
        if let Err(why) = rigid::conservation_rule(&rotor, &start, &states, &CONSERVATION) {
            panic!(
                "the reference model fails the conservation rule over {TICKS} ticks, {spec:?}: {why}"
            );
        }
        out.push(Case {
            name: "at-03-05-rotation",
            seed,
            index,
            kind: Kind::Spin(spec),
        });
        index += 1;
    }

    for (index, bodies) in STATE_BODIES.into_iter().enumerate() {
        out.push(Case {
            name: "at-03-08-state",
            seed,
            index,
            kind: Kind::State(rng.next_u64(), bodies),
        });
    }
    out
}

/// The hash at tick 0 and after each of the 600 ticks.
fn run_hashed(scene: &mut dyn Scene) -> Vec<u64> {
    let mut hashes = vec![scenes::hash_of(scene.world())];
    for _ in 0..TICKS {
        scenes::drive(scene, 1, &mut scenes::plain_step);
        hashes.push(scenes::hash_of(scene.world()));
    }
    hashes
}

/// Runs one scene once: its hashes, and the verdict of its physical check.
fn run_once(case: &Case, default_substeps: u32) -> (Vec<u64>, Result<(), String>) {
    match &case.kind {
        Kind::Fall(p) => {
            if !CANDIDATE_SUBSTEPS.contains(&default_substeps) {
                check_fall_model(p, default_substeps);
            }
            let mut scene = FallScene::new(p, RATE_HZ, TICKS as u32);
            let hashes = run_hashed(&mut scene);
            (hashes, scene.check())
        }
        Kind::Flip(spec, intervals) => {
            let mut scene = RotorScene::new(spec, scenes::tick_nanos(RATE_HZ), Some(1));
            let hashes = run_hashed(&mut scene);
            (
                hashes,
                scene.check_flip(FLIP_TOL_60_HZ, *intervals).map(|_| ()),
            )
        }
        Kind::Spin(spec) => {
            let mut scene = RotorScene::new(spec, scenes::tick_nanos(RATE_HZ), Some(1));
            let hashes = run_hashed(&mut scene);
            (hashes, scene.check_conservation(&CONSERVATION))
        }
        Kind::State(world_seed, bodies) => {
            let mut scene = StateScene::new(*world_seed, *bodies, RATE_HZ);
            let mut hashes = vec![scenes::hash_of(&scene.world)];
            match scene.replay_check(STATE_SAVE_TICK, TICKS - STATE_SAVE_TICK) {
                Ok(later) => {
                    hashes.extend(later);
                    (hashes, Ok(()))
                }
                Err(why) => (hashes, Err(why)),
            }
        }
    }
}

fn hash_lines(case: &Case, hashes: &[u64]) -> Vec<String> {
    let head = format!("{} seed={:#018x} case={}", case.name, case.seed, case.index);
    let mut lines: Vec<String> = hashes
        .iter()
        .enumerate()
        .step_by(LINE_EVERY)
        .map(|(tick, hash)| format!("{head} tick={tick} hash={hash:016x}"))
        .collect();
    let bytes: Vec<u8> = hashes.iter().flat_map(|hash| hash.to_le_bytes()).collect();
    lines.push(format!(
        "{head} ticks=0..={} all={:016x}",
        hashes.len() - 1,
        fnv1a(&bytes)
    ));
    lines
}

// ---- The math module, function by function (review finding M2) ---------------------------

// `DetFns` and `det_lines` are in `support/p03_det_inputs.rs`, next to the inputs they hash.

const ENGINE: DetFns = DetFns {
    sin: det::sin,
    cos: det::cos,
    sin_cos: det::sin_cos,
    tan: det::tan,
    asin: det::asin,
    acos: det::acos,
    atan: det::atan,
    atan2: det::atan2,
    exp: det::exp,
    ln: det::ln,
    sqrt: det::sqrt,
    min: det::min,
    max: det::max,
    clamp: det::clamp,
};

/// The prescribed bits of an edge result as an `f32`, hidden from the optimizer.
///
/// Measured in the plan fix run 4 (rustc 1.100.1, x86_64, release): in
/// `if x.is_nan() || x < 0.0 { return THE_NAN; } x.sqrt()` the optimizer removes the test,
/// because it is true exactly when the square root is a NaN, and the function returns the
/// processor's NaN: the argument's own bits for a NaN argument, `0xFFC00000` for a
/// negative number. A debug build keeps the test. The model below chooses between a
/// prescribed constant and a computed value in the same way, so the constant goes through
/// `black_box`: the model must return the bits it means to in every build. (An engine
/// written in that shape fails this test in release, and rightly: its bits would differ
/// between processors.)
fn from_prescribed(bits: u32) -> f32 {
    f32::from_bits(std::hint::black_box(bits))
}

/// The model's value for one argument: what `prescribed` gives for an edge input (the
/// fixed NaN outside the function's domain, the exact limit value at an infinity;
/// `DETERMINISM.md` 4; the user's decisions of 2026-12-10, D-036 and D-037), else the
/// oracle's.
fn model_one(name: &str, x: f32, inside: fn(f32) -> f64) -> f32 {
    match prescribed(name, &[x]) {
        Some(bits) => from_prescribed(bits),
        None => inside(x) as f32,
    }
}

fn model_sin(x: f32) -> f32 {
    model_one("sin", x, trig::sin)
}

fn model_cos(x: f32) -> f32 {
    model_one("cos", x, trig::cos)
}

fn model_asin(x: f32) -> f32 {
    model_one("asin", x, trig::asin)
}

/// The same for two arguments.
fn model_two(name: &str, a: f32, b: f32, inside: fn(f32, f32) -> f32) -> f32 {
    match prescribed(name, &[a, b]) {
        Some(bits) => from_prescribed(bits),
        None => inside(a, b),
    }
}

/// A model of the module: the oracle's values rounded to `f32`, the exact limit values at
/// an infinity, and the one fixed NaN outside each function's domain. It exists only to
/// show that the lines and the check of the bits tell two modules apart (the N-oracle
/// below). Its lines are never written to the file and never compared between platforms:
/// the oracle uses the platform's `f64` library.
const MODEL: DetFns = DetFns {
    sin: model_sin,
    cos: model_cos,
    sin_cos: |x| (model_sin(x), model_cos(x)),
    tan: |x| model_one("tan", x, trig::tan),
    asin: model_asin,
    acos: |x| model_one("acos", x, trig::acos),
    atan: |x| model_one("atan", x, trig::atan),
    atan2: |y, x| model_two("atan2", y, x, |y, x| trig::atan2(y, x) as f32),
    exp: |x| model_one("exp", x, trig::exp),
    ln: |x| model_one("ln", x, trig::ln),
    sqrt: |x| match prescribed("sqrt", &[x]) {
        Some(bits) => from_prescribed(bits),
        None => trig::sqrt_rounded(x),
    },
    min: |a, b| model_two("min", a, b, trig::min),
    max: |a, b| model_two("max", a, b, trig::max),
    clamp: |x, lo, hi| match prescribed("clamp", &[x, lo, hi]) {
        Some(bits) => from_prescribed(bits),
        None => trig::clamp(x, lo, hi),
    },
};

/// The model with one result of `sin` moved to the next `f32`. `1.0` is a special point of
/// the input set.
fn model_sin_one_off(x: f32) -> f32 {
    let y = model_sin(x);
    if x == 1.0 {
        f32::from_bits(y.to_bits() + 1)
    } else {
        y
    }
}

/// The model with another NaN: the sign bit set and a payload.
fn model_asin_other_nan(x: f32) -> f32 {
    let y = model_asin(x);
    if y.is_nan() {
        f32::from_bits(0xFFC0_0001)
    } else {
        y
    }
}

// Wrong modules for the edge inputs (the user's decision of 2026-12-10, D-037). The first
// four follow the rule that D-037 replaced, or a part of it: the fixed NaN where a limit
// exists. The next three get a limit wrong. The last two mistreat a NaN and an infinity.

/// The fixed NaN for an infinity: `exp(-inf)` is the NaN and not 0.
fn model_exp_nan_at_infinity(x: f32) -> f32 {
    if x.is_infinite() {
        quiet_nan()
    } else {
        (MODEL.exp)(x)
    }
}

/// The same for `min`: `min(1, +inf)` is the NaN and not 1.
fn model_min_nan_at_infinity(a: f32, b: f32) -> f32 {
    if a.is_infinite() || b.is_infinite() {
        quiet_nan()
    } else {
        (MODEL.min)(a, b)
    }
}

/// The same for `sqrt`: `sqrt(+inf)` is the NaN and not plus infinity.
fn model_sqrt_nan_at_infinity(x: f32) -> f32 {
    if x.is_infinite() {
        quiet_nan()
    } else {
        (MODEL.sqrt)(x)
    }
}

/// `ln(0)` is the NaN, as for a negative number, and not minus infinity.
fn model_ln_nan_at_zero(x: f32) -> f32 {
    if x == 0.0 { quiet_nan() } else { (MODEL.ln)(x) }
}

/// A limit that is not correctly rounded: `atan(+inf)` is the `f32` just below `pi/2`.
/// That is `pi/2` rounded down; the nearest `f32` lies above `pi/2`.
fn model_atan_limit_rounded_down(x: f32) -> f32 {
    if x == f32::INFINITY {
        f32::from_bits(HALF_PI_BITS - 1)
    } else {
        (MODEL.atan)(x)
    }
}

/// A limit with the wrong sign of zero: `atan2(-1, +inf)` is `+0` and not `-0`.
fn model_atan2_zero_sign_lost(y: f32, x: f32) -> f32 {
    let value = (MODEL.atan2)(y, x);
    if x == f32::INFINITY && value == 0.0 {
        0.0
    } else {
        value
    }
}

/// `atan2` of two infinities as a quotient would give it: `inf / inf` has no value, so
/// the NaN, where IEEE 754 gives `pi/4` or `3 pi/4`.
fn model_atan2_nan_at_two_infinities(y: f32, x: f32) -> f32 {
    if y.is_infinite() && x.is_infinite() {
        quiet_nan()
    } else {
        (MODEL.atan2)(y, x)
    }
}

/// A NaN handed back as it came in, sign and payload included.
fn model_max_nan_passed_through(a: f32, b: f32) -> f32 {
    if a.is_nan() {
        a
    } else if b.is_nan() {
        b
    } else {
        (MODEL.max)(a, b)
    }
}

/// An infinite value that is not clamped: `clamp(+inf, -1, 1)` is plus infinity.
fn model_clamp_infinity_kept(x: f32, lo: f32, hi: f32) -> f32 {
    let value = (MODEL.clamp)(x, lo, hi);
    if x.is_infinite() && !value.is_nan() {
        x
    } else {
        value
    }
}

/// How far `k pi/4` must stay from the two midpoints between an `f32` and its neighbours
/// for `check_edge_table` to call that `f32` the nearest: far more than the error of the
/// `f64` constant of pi and of the two operations on it (below 1e-15), and far less than
/// the smallest distance there is (7.9e-9, for `pi/4`).
const PI_MARGIN: f64 = 1.0e-9;

/// The platform's library on an edge input: a second derivation of the table of D-037.
/// IEEE 754 (through ISO C's rules for IEC 60559, which the `f64` library follows) gives
/// a NaN exactly where the table has the fixed NaN, and the table's limit value where it
/// has one. `None` where the library has no say: Rust's own `min` and `max` skip a NaN and
/// its `clamp` panics on a NaN bound or on bounds in the wrong order.
fn library_value(name: &str, args: &[f32]) -> Option<f32> {
    let x = f64::from(args[0]);
    Some(match name {
        // The edge inputs of `sin_cos` are a NaN and the infinities, where the sine and
        // the cosine are both a NaN.
        "sin" | "sin_cos" => x.sin() as f32,
        "cos" => x.cos() as f32,
        "tan" => x.tan() as f32,
        "asin" => x.asin() as f32,
        "acos" => x.acos() as f32,
        "atan" => x.atan() as f32,
        "atan2" => x.atan2(f64::from(args[1])) as f32,
        "exp" => x.exp() as f32,
        "ln" => x.ln() as f32,
        "sqrt" => x.sqrt() as f32,
        "min" | "max" | "clamp" if prescribed(name, args) == Some(OUTSIDE_NAN_BITS) => {
            return None;
        }
        "min" => args[0].min(args[1]),
        "max" => args[0].max(args[1]),
        "clamp" => args[0].clamp(args[1], args[2]),
        other => panic!("not a function of the math module: {other}"),
    })
}

/// Checks of the oracle for the edge inputs (`prescribed` in `support/p03_det_inputs.rs`),
/// before any engine call. Returns how many of its values the platform's library confirms.
/// 1. The four constants are `pi/4`, `pi/2`, `3 pi/4` and `pi` rounded to the nearest
///    `f32` (D-037: "correctly rounded"): the true value lies between the midpoints from
///    the constant to its two neighbours. A midpoint of two neighbouring `f32` is exact in
///    `f64`.
/// 2. Every function has edge inputs outside its domain, and each of the eight functions
///    that D-037 gives limit values has inputs with one. So no rule is checked on nothing.
/// 3. For every edge input the platform's library agrees with the table (`library_value`).
fn check_edge_table(seed: u64) -> usize {
    for (bits, quarters) in [
        (QUARTER_PI_BITS, 1.0f64),
        (HALF_PI_BITS, 2.0),
        (THREE_QUARTER_PI_BITS, 3.0),
        (PI_BITS, 4.0),
    ] {
        let value = f64::from(f32::from_bits(bits));
        let low = (value + f64::from(f32::from_bits(bits - 1))) / 2.0;
        let high = (value + f64::from(f32::from_bits(bits + 1))) / 2.0;
        let truth = std::f64::consts::PI * quarters / 4.0;
        assert!(
            low + PI_MARGIN < truth && truth < high - PI_MARGIN,
            "edge oracle: the f32 with the bits {bits:#010x} is not {quarters} pi/4 rounded to the nearest: \
             {truth:e} is not between the midpoints {low:e} and {high:e}"
        );
    }
    let results = edge_results(seed, &MODEL);
    for name in p03::det_inputs::DET_NAMES {
        assert!(
            results
                .iter()
                .any(|r| r.name == name && r.want == OUTSIDE_NAN_BITS),
            "edge oracle: no edge input of {name} is outside its domain"
        );
    }
    for name in ["atan", "atan2", "exp", "ln", "sqrt", "min", "max", "clamp"] {
        assert!(
            results
                .iter()
                .any(|r| r.name == name && r.want != OUTSIDE_NAN_BITS),
            "edge oracle: no edge input of {name} has a limit value"
        );
    }
    let mut confirmed = 0;
    for r in &results {
        let Some(library) = library_value(r.name, &r.args) else {
            continue;
        };
        let agrees = if r.want == OUTSIDE_NAN_BITS {
            library.is_nan()
        } else {
            library.to_bits() == r.want
        };
        assert!(
            agrees,
            "edge oracle: for {}{:?} the rule prescribes the bits {:#010x} and the platform's library gives {:?} \
             with the bits {:#010x}",
            r.name,
            r.args,
            r.want,
            library,
            library.to_bits()
        );
        confirmed += 1;
    }
    confirmed
}

/// Negative checks (N-oracle) of the math lines and of the edge inputs, on models only: a
/// module that differs in one result by one `f32` gap gets another line for that function
/// and for no other; a module that gives another NaN outside a domain, the NaN where a
/// limit exists, a wrong limit, or a NaN handed back as it came, is refused by
/// `check_edge` and gets another line.
fn check_det_lines_tell_modules_apart(seed: u64) {
    let confirmed = check_edge_table(seed);
    let model = det_lines(seed, &MODEL);
    assert_eq!(model.len(), DET_LINES_PER_SEED);
    let checked = match check_edge(seed, &MODEL) {
        Ok(count) => count,
        Err(why) => panic!("the model of the module fails the rule of the edge inputs: {why}"),
    };
    for line in &model {
        assert!(
            line.starts_with("at-03-03-det") && line.contains(" hash="),
            "a math line is not in the form the CI job reads: {line}"
        );
    }
    assert_eq!(
        model,
        det_lines(seed, &MODEL),
        "the same module gives other lines the second time"
    );
    let one_off = det_lines(
        seed,
        &DetFns {
            sin: model_sin_one_off,
            ..MODEL
        },
    );
    let changed: Vec<&String> = model
        .iter()
        .zip(&one_off)
        .filter(|(a, b)| a != b)
        .map(|(a, _)| a)
        .collect();
    assert!(
        changed.len() == 1 && changed[0].contains(" fn=sin ") && !changed[0].contains("-edge"),
        "N-oracle: one result of sin moved by one gap changes these lines: {changed:?}"
    );
    // Ten modules that are wrong on edge inputs only.
    let wrong_at_the_edge = [
        (
            "asin",
            "another NaN (sign set, payload 1)",
            DetFns {
                asin: model_asin_other_nan,
                ..MODEL
            },
        ),
        (
            "exp",
            "the fixed NaN for an infinity, so exp(-inf) is not 0",
            DetFns {
                exp: model_exp_nan_at_infinity,
                ..MODEL
            },
        ),
        (
            "min",
            "the fixed NaN for an infinity, so min(1, +inf) is not 1",
            DetFns {
                min: model_min_nan_at_infinity,
                ..MODEL
            },
        ),
        (
            "sqrt",
            "the fixed NaN for sqrt(+inf)",
            DetFns {
                sqrt: model_sqrt_nan_at_infinity,
                ..MODEL
            },
        ),
        (
            "ln",
            "the fixed NaN for ln(0)",
            DetFns {
                ln: model_ln_nan_at_zero,
                ..MODEL
            },
        ),
        (
            "atan",
            "atan(+inf) one f32 below pi/2 rounded to the nearest",
            DetFns {
                atan: model_atan_limit_rounded_down,
                ..MODEL
            },
        ),
        (
            "atan2",
            "atan2(-1, +inf) = +0, the sign of the zero lost",
            DetFns {
                atan2: model_atan2_zero_sign_lost,
                ..MODEL
            },
        ),
        (
            "atan2",
            "the fixed NaN for atan2 of two infinities",
            DetFns {
                atan2: model_atan2_nan_at_two_infinities,
                ..MODEL
            },
        ),
        (
            "max",
            "a NaN handed back as it came in",
            DetFns {
                max: model_max_nan_passed_through,
                ..MODEL
            },
        ),
        (
            "clamp",
            "an infinite value left unclamped, so clamp(+inf, -1, 1) is not 1",
            DetFns {
                clamp: model_clamp_infinity_kept,
                ..MODEL
            },
        ),
    ];
    for (name, what, wrong) in &wrong_at_the_edge {
        let refused = check_edge(seed, wrong);
        // The message begins with the name and the arguments, as in `atan2[-1.0, inf]`.
        let start = format!("{name}[");
        assert!(
            matches!(&refused, Err(why) if why.starts_with(&start)),
            "N-oracle: the check of the edge inputs does not refuse a module with {what}: {refused:?}"
        );
        let lines = det_lines(seed, wrong);
        let changed: Vec<&String> = model
            .iter()
            .zip(&lines)
            .filter(|(a, b)| a != b)
            .map(|(a, _)| a)
            .collect();
        assert!(
            changed.len() == 1
                && changed[0].contains(&format!(" fn={name} "))
                && changed[0].contains("-edge"),
            "N-oracle: a module with {what} changes these lines: {changed:?}"
        );
    }
    println!(
        "AT-03-09 N-oracle, seed {seed:#x}: one result of sin moved to the next f32 changes the line of sin and no \
         other of the {DET_LINES_PER_SEED}; of the model's edge results {} are the NaN {OUTSIDE_NAN_BITS:#010x} \
         (outside a domain) and {} are exact limit values; the platform's library confirms {confirmed} of them; \
         {} wrong modules (another NaN; the NaN for exp, min and sqrt at an infinity, for ln(0) and for atan2 of two \
         infinities; atan(+inf) rounded down; atan2(-1, +inf) = +0; a NaN handed back; an infinite value left \
         unclamped) are each refused and change one edge line",
        checked.nan,
        checked.exact,
        wrong_at_the_edge.len()
    );
}

// Catches: unseeded randomness, HashMap or address order, anything left over from an
// earlier run in the same process (the two runs differ); with the CI job `p03-hashes`: std
// math (the math lines differ where two platforms' libraries differ), fused multiply-add,
// and differences between platforms and between debug and release. The physical checks
// catch a result that repeats and is wrong. On one computer: a function of the math module
// that returns anything but the one fixed NaN outside its domain, or anything but the
// exact limit value at an infinity (D-037).
// Negative checks (N-oracle): a math module with one result one gap off gets another line;
// one with another NaN, with the NaN where a limit exists (`exp(-inf)`, `min(1, +inf)`,
// `sqrt(+inf)`, `ln(0)`, `atan2(inf, inf)`), with a wrong limit (`atan(+inf)` rounded
// down, `atan2(-1, +inf) = +0`, `clamp(+inf, -1, 1) = +inf`) or with a NaN handed back as
// it came in is refused.
#[test]
fn at_03_09_same_hashes_run_against_run() {
    let all: Vec<Case> = seeds().into_iter().flat_map(cases).collect();
    check_det_lines_tell_modules_apart(seeds()[0]);

    let mut text = String::from("p03-hashes format 1\n");
    // The math module first: it is the first thing every later phase's scenes stand on.
    for seed in seeds() {
        let first = det_lines(seed, &ENGINE);
        let second = det_lines(seed, &ENGINE);
        assert_eq!(
            first, second,
            "the math module gave other results the second time in one process; seed {seed:#x}"
        );
        // Outside its domain every function returns the one fixed NaN, and at an infinity
        // the exact limit value where there is one, bit for bit (the user's decisions of
        // 2026-12-10, D-036 and D-037).
        match check_edge(seed, &ENGINE) {
            Ok(count) => println!(
                "AT-03-09 edge inputs: seed {seed:#x}: {} results outside a domain, all with the bits \
                 {OUTSIDE_NAN_BITS:#010x}; {} results at an infinity or of ln at a zero, all the exact limit value",
                count.nan, count.exact
            ),
            Err(why) => panic!("the math module on an edge input, seed {seed:#x}: {why}"),
        }
        for line in first {
            // Printed at once as well: a run that stops later still shows these lines.
            println!("{line}");
            text.push_str(&line);
            text.push('\n');
        }
    }

    let default_substeps = scenes::default_substeps();
    for case in &all {
        let at = format!("{} case {}, seed {:#x}", case.name, case.index, case.seed);
        let (first, verdict) = run_once(case, default_substeps);
        if let Err(why) = verdict {
            panic!("{at}: the scene's physical check fails: {why}");
        }
        assert_eq!(
            first.len() as u64,
            TICKS + 1,
            "{at}: {} hashes for {TICKS} ticks",
            first.len()
        );
        let (second, _) = run_once(case, default_substeps);
        if let Some(tick) = (0..first.len()).find(|&t| second.get(t) != Some(&first[t])) {
            panic!("{at}: two runs in one process differ at tick {tick}");
        }
        for line in hash_lines(case, &first) {
            text.push_str(&line);
            text.push('\n');
        }
    }

    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let platform = format!(
        "{}-{}-{profile}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("p03-hashes-{platform}.txt"));
    std::fs::write(&path, &text).unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));

    // Written to the process's standard output directly: the test harness captures
    // `println!` of a passing test, and the CI log must show these lines.
    let note = format!(
        "p03-hashes platform={platform} lines={} file={}\np03-hashes not run by this job: wasm32 (CI has no test \
         runner for it)\n",
        text.lines().count(),
        path.display()
    );
    let mut out = std::io::stdout().lock();
    out.write_all(note.as_bytes())
        .and_then(|()| out.write_all(text.as_bytes()))
        .expect("standard output");
}
