//! AT-03-09: one deterministic math module; the same hashes everywhere (gate items G3.7 and
//! E5). `docs/spec/ACCEPTANCE.md`, section 3, Phase 3; `docs/DECISIONS.md` D-033.
//!
//! What this test does on one platform, in one build profile:
//! 1. runs the scenes of AT-03-01, 04, 05 and 08 for 600 ticks at 60 Hz, three seeds each,
//!    twice in the same process, and compares the two runs hash by hash;
//! 2. runs each scene's own physical check, so that a wrong and repeatable result is not
//!    called deterministic and left at that;
//! 3. writes the hashes as text lines to `target/tmp/p03-hashes-<os>-<arch>-<profile>.txt`
//!    and, uncaptured, to standard output, so that the job's log shows them.
//!
//! What it cannot do alone: compare platforms. The CI job `p03-hashes` takes the file of
//! every platform and profile and fails unless they are the same, line by line. Nothing is
//! compared with a stored value: there is no reference file, here or in CI ("Hashes are
//! compared run against run and never against a stored value").
//!
//! wasm32 is one of the four platforms of AT-03-09 and CI has no test runner for it. The
//! test and the CI job both say so in their output.

#[path = "support/p03.rs"]
mod p03;

use p03::num::fnv1a;
use p03::rigid::{self, ConservationLimits, Model};
use p03::rng::{Draw, Rng, seeds};
use p03::scenes::{self, FallParams, FallScene, RotorScene, RotorSpec, Scene, StateScene};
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

// Catches: unseeded randomness, HashMap or address order, anything left over from an
// earlier run in the same process (the two runs differ); with the CI job `p03-hashes`: std
// math, fused multiply-add, and differences between platforms and between debug and
// release. The physical checks catch a result that repeats and is wrong.
#[test]
fn at_03_09_same_hashes_run_against_run() {
    let all: Vec<Case> = seeds().into_iter().flat_map(cases).collect();

    let default_substeps = scenes::default_substeps();
    let mut text = String::from("p03-hashes format 1\n");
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
