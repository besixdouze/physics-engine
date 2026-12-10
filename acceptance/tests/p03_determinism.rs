//! AT-03-09: one deterministic math module; the same hashes everywhere (gate items G3.7 and
//! E5). `docs/spec/ACCEPTANCE.md`, section 3, Phase 3; `docs/DECISIONS.md` D-033.
//!
//! What this test does on one platform, in one build profile:
//! 1. gives every function of the deterministic math module the seeded inputs of AT-03-03
//!    (`support/p03_det_inputs.rs`) and inputs outside its domain, twice in the same
//!    process, and makes one hash line per function from the bits of its results. No scene
//!    of Phase 3 calls `sin` or `atan2`, so without these lines the module would not be
//!    compared between platforms at all (review finding M2 of
//!    `docs/phases/phase-03/P03-test-REVIEW.md`; `docs/DECISIONS.md` D-034);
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

use p03::det_inputs::{DET_LINES_PER_SEED, DetFns, det_lines};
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

fn model_sin(x: f32) -> f32 {
    if x.is_finite() {
        trig::sin(x) as f32
    } else {
        f32::NAN
    }
}

fn model_cos(x: f32) -> f32 {
    if x.is_finite() {
        trig::cos(x) as f32
    } else {
        f32::NAN
    }
}

fn model_tan(x: f32) -> f32 {
    if x.is_finite() {
        trig::tan(x) as f32
    } else {
        f32::NAN
    }
}

/// A model of the module: the oracle's values rounded to `f32`. It exists only to show
/// that the lines tell two modules apart (the N-oracle below). Its lines are never written
/// to the file and never compared between platforms: the oracle uses the platform's `f64`
/// library.
const MODEL: DetFns = DetFns {
    sin: model_sin,
    cos: model_cos,
    sin_cos: |x| (model_sin(x), model_cos(x)),
    tan: model_tan,
    asin: |x| trig::asin(x) as f32,
    acos: |x| trig::acos(x) as f32,
    atan: |x| trig::atan(x) as f32,
    atan2: |y, x| trig::atan2(y, x) as f32,
    exp: |x| trig::exp(x) as f32,
    ln: |x| trig::ln(x) as f32,
    sqrt: trig::sqrt_rounded,
    min: trig::min,
    max: trig::max,
    clamp: trig::clamp,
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
    let y = trig::asin(x) as f32;
    if y.is_nan() {
        f32::from_bits(0xFFC0_0001)
    } else {
        y
    }
}

/// Negative checks (N-oracle) of the math lines, on models only: a module that differs in
/// one result by one `f32` gap gets another line for that function and for no other; a
/// module that gives another NaN gets the same lines.
fn check_det_lines_tell_modules_apart(seed: u64) {
    let model = det_lines(seed, &MODEL);
    assert_eq!(model.len(), DET_LINES_PER_SEED);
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
        changed.len() == 1 && changed[0].contains(" fn=sin ") && !changed[0].contains("-outside"),
        "N-oracle: one result of sin moved by one gap changes these lines: {changed:?}"
    );
    let other_nan = det_lines(
        seed,
        &DetFns {
            asin: model_asin_other_nan,
            ..MODEL
        },
    );
    assert_eq!(
        model, other_nan,
        "a NaN with another sign and payload changes a line"
    );
    println!(
        "AT-03-09 N-oracle, seed {seed:#x}: one result of sin moved to the next f32 changes the line of sin and no \
         other of the {DET_LINES_PER_SEED}; another NaN changes none"
    );
}

// Catches: unseeded randomness, HashMap or address order, anything left over from an
// earlier run in the same process (the two runs differ); with the CI job `p03-hashes`: std
// math (the math lines differ where two platforms' libraries differ), fused multiply-add,
// and differences between platforms and between debug and release. The physical checks
// catch a result that repeats and is wrong.
// Negative check (N-oracle): a math module with one result one gap off gets another line.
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
