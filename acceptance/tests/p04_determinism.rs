//! Gate item E5 in Phase 4: "AT-03-09's CI hash comparison, with each phase's scenes
//! added" (`docs/ROADMAP.md`, "Every gate"; `docs/spec/ACCEPTANCE.md` AT-03-09).
//!
//! What this test does on one platform, in one build profile:
//! 1. runs the scenes of AT-04-01 (`support/p04_scene.rs`: 10 to 2,000 shapes, bodies
//!    that come, go, move, sleep and wake between ticks) for 300 ticks, twice in the same
//!    process, and compares the two runs after every tick: the state hash, the pair list
//!    and the enlarged boxes; and at five moments the results of 200 ray casts and 200
//!    overlap queries, bit for bit;
//! 2. holds the pair list of every 60th tick to the brute-force finder
//!    (`support/p04_bp.rs`), so that a wrong and repeatable result is not called
//!    deterministic and left at that. The full check of every tick is AT-04-01, and the
//!    queries are checked against brute force in AT-04-03;
//! 3. writes the hashes as text lines to `target/tmp/p04-hashes-<os>-<arch>-<profile>.txt`
//!    and, uncaptured, to standard output, so that the job's log shows them.
//!
//! What it cannot do alone: compare platforms. And **CI does not compare this file yet**:
//! the job `hashes` of the locked workflow takes the files named `p03-hashes-*` only.
//! The change the workflow needs is written in `docs/phases/phase-04/NOTES.md` for the
//! user to apply. Until then gate item E5 holds for the scenes of Phase 3 only, and for
//! Phase 4's on one computer (two runs, and debug against release by hand).
//!
//! The same limit as AT-03-09's: the generator of the scenes draws some numbers with
//! `Rng::log_range`, which uses the platform's `f64` `ln` and `exp`. If two platforms
//! rounded one of those differently, a scene would start from other numbers and its
//! lines would differ for a reason that is the test's and not the engine's (INFERENCE).
//! The rays and the query volumes of this file are drawn with `+`, `*`, `/` and `sqrt`
//! only, which IEEE 754 rounds the same way everywhere.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p04.rs"]
mod p04;

use p03::num::{V3, fnv1a};
use p03::rng::{Rng, seeds};
use p03::scenes as base;
use p04::bp::{self, ModelBody, ModelBroadPhase, ModelKind, ModelWorld, Subject};
use p04::scene::{self, EngineSubject, Scene};
use phys_world::{Quat, QueryFilter, Ray, ShapeHandle, ShapeKind, World};
use std::io::Write;

/// AT-04-01: "300 ticks".
const TICKS: u64 = 300;
/// A hash line is written for every 60th tick, and one more line holds the FNV-1a of the
/// hashes of all ticks, so every tick counts and the log stays short. The pair list is
/// held to the brute-force finder, and the queries are asked, at the same ticks.
const LINE_EVERY: u64 = 60;
/// Rays, and as many spheres, at each of those ticks.
const QUERIES: usize = 200;
/// Ticks and balls of the model runs of the N-oracle.
const MODEL_TICKS: u64 = 120;
const MODEL_BALLS: usize = 30;

/// One run of one scene: a hash for every tick. `state` and `boxes` start at tick 0, the
/// world as it was built; `pairs` starts at tick 1, the list of the first step.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Run {
    state: Vec<u64>,
    pairs: Vec<u64>,
    boxes: Vec<u64>,
    /// One hash for each tick at which queries are asked.
    queries: Vec<u64>,
}

/// The lines of one sequence of hashes, in the form the CI job reads: a line with
/// ` hash=` for every tick that is a multiple of `LINE_EVERY`, and one with ` all=`.
fn hash_lines(name: &str, seed: u64, case: usize, ticks: &[u64], hashes: &[u64]) -> Vec<String> {
    assert_eq!(ticks.len(), hashes.len(), "{name}: one hash for each tick");
    let head = format!("{name} seed={seed:#018x} case={case}");
    let mut lines: Vec<String> = ticks
        .iter()
        .zip(hashes)
        .filter(|(tick, _)| **tick % LINE_EVERY == 0)
        .map(|(tick, hash)| format!("{head} tick={tick} hash={hash:016x}"))
        .collect();
    let bytes: Vec<u8> = hashes.iter().flat_map(|hash| hash.to_le_bytes()).collect();
    lines.push(format!(
        "{head} ticks={}..={} all={:016x}",
        ticks[0],
        ticks[ticks.len() - 1],
        fnv1a(&bytes)
    ));
    lines
}

fn run_lines(prefix: &str, seed: u64, case: usize, run: &Run) -> Vec<String> {
    let from_0: Vec<u64> = (0..run.state.len() as u64).collect();
    let from_1: Vec<u64> = (1..=run.pairs.len() as u64).collect();
    let asked: Vec<u64> = (1..=run.queries.len() as u64)
        .map(|k| k * LINE_EVERY)
        .collect();
    let mut lines = hash_lines(&format!("{prefix}-state"), seed, case, &from_0, &run.state);
    lines.extend(hash_lines(
        &format!("{prefix}-pairs"),
        seed,
        case,
        &from_1,
        &run.pairs,
    ));
    lines.extend(hash_lines(
        &format!("{prefix}-boxes"),
        seed,
        case,
        &from_0,
        &run.boxes,
    ));
    if !asked.is_empty() {
        lines.extend(hash_lines(
            &format!("{prefix}-queries"),
            seed,
            case,
            &asked,
            &run.queries,
        ));
    }
    lines
}

fn hash_of_pairs(pairs: &[(u32, u32, u32, u32)]) -> u64 {
    let bytes: Vec<u8> = pairs
        .iter()
        .flat_map(|p| [p.0, p.1, p.2, p.3])
        .flat_map(u32::to_le_bytes)
        .collect();
    fnv1a(&bytes)
}

fn hash_of_boxes(boxes: &[(u64, u32, p04::geom::Box3)]) -> u64 {
    let mut bytes = Vec::new();
    for (_, index, b) in boxes {
        bytes.extend(index.to_le_bytes());
        for x in b.min.iter().chain(&b.max) {
            bytes.extend(x.to_bits().to_le_bytes());
        }
    }
    fnv1a(&bytes)
}

/// A unit vector from three draws, with `+`, `*`, `/` and `sqrt` only.
fn direction(rng: &mut Rng) -> V3 {
    loop {
        let v = [
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        ];
        let squared = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
        if squared > 0.01 && squared <= 1.0 {
            let length = squared.sqrt();
            return [v[0] / length, v[1] / length, v[2] / length];
        }
    }
}

fn point_in(rng: &mut Rng, made: &Scene) -> V3 {
    [
        made.center[0] + rng.range(-made.half, made.half),
        made.center[1] + rng.range(-made.half, made.half),
        made.center[2] + rng.range(-made.half, made.half),
    ]
}

/// The results of `QUERIES` nearest-hit rays and as many overlap queries with a sphere,
/// every bit of them: the shape, the distance, the point and the normal of a hit; the
/// shapes of an overlap set in the order they are given.
fn hash_of_queries(world: &World, made: &Scene, rng: &mut Rng) -> u64 {
    let filter = QueryFilter::default();
    let mut found = vec![ShapeHandle::NONE; made.shape_capacity() as usize];
    let mut words: Vec<u32> = Vec::new();
    for _ in 0..QUERIES {
        let ray = Ray {
            origin: base::vec3(point_in(rng, made)),
            direction: base::vec3(direction(rng)),
            max_distance: (4.0 * made.half) as f32,
        };
        match world
            .ray_cast(&ray, &filter)
            .expect("ray_cast refused a valid ray")
        {
            Some(hit) => words.extend([
                hit.shape.index(),
                hit.shape.generation(),
                hit.distance.to_bits(),
                hit.point.x.to_bits(),
                hit.point.y.to_bits(),
                hit.point.z.to_bits(),
                hit.normal.x.to_bits(),
                hit.normal.y.to_bits(),
                hit.normal.z.to_bits(),
            ]),
            None => words.push(u32::MAX),
        }
        let ball = ShapeKind::Sphere {
            radius: (rng.range(0.01, 0.2) * made.half) as f32,
        };
        let center = base::vec3(point_in(rng, made));
        let count = world
            .overlap(&ball, center, Quat::IDENTITY, &filter, &mut found)
            .expect("overlap refused a valid sphere and a buffer for every shape");
        words.push(count);
        for shape in &found[..count as usize] {
            words.extend([shape.index(), shape.generation()]);
        }
    }
    let bytes: Vec<u8> = words.into_iter().flat_map(u32::to_le_bytes).collect();
    fnv1a(&bytes)
}

/// Runs one scene once. With `check`, the pair list of every 60th tick is held to the
/// brute-force finder.
fn run_once(made: &Scene, seed: u64, case: usize, check: bool) -> Run {
    let at = format!("seed {seed:#x}, scene {case}");
    let (world, book) = made.build(made.pair_capacity());
    let mut subject = EngineSubject {
        scene: made,
        world,
        book,
    };
    let mut rng = Rng::new(seed, 0x0309_0400 + case as u64);
    let mut run = Run::default();
    run.state.push(base::hash_of(&subject.world));
    run.boxes
        .push(hash_of_boxes(&scene::enlarged_boxes(&subject.world)));
    for tick in 1..=TICKS {
        subject.commands(tick);
        let before = (check && tick % LINE_EVERY == 0).then(|| subject.observe());
        let (pairs, reported) = subject.step();
        if let Some(before) = before
            && let Err(why) = bp::check_pairs(&before, &pairs, reported)
        {
            panic!("{at}, tick {tick}: the scene's own check fails: {why}");
        }
        run.state.push(base::hash_of(&subject.world));
        let listed: Vec<(u32, u32, u32, u32)> = scene::pair_list(&subject.world)
            .iter()
            .map(|p| (p.a.index(), p.a.generation(), p.b.index(), p.b.generation()))
            .collect();
        run.pairs.push(hash_of_pairs(&listed));
        run.boxes
            .push(hash_of_boxes(&scene::enlarged_boxes(&subject.world)));
        if tick % LINE_EVERY == 0 {
            run.queries
                .push(hash_of_queries(&subject.world, made, &mut rng));
        }
    }
    run
}

/// Balls for the model runs: in a cube of 6 m, so that many of them touch.
fn model_balls(seed: u64) -> Vec<ModelBody> {
    let mut rng = Rng::new(seed, 0x0309_0401);
    (0..MODEL_BALLS)
        .map(|k| {
            let kind = match k % 5 {
                0 => ModelKind::Static,
                1 => ModelKind::Kinematic,
                _ => ModelKind::Dynamic,
            };
            ModelBody {
                kind,
                pos: [
                    rng.range(-3.0, 3.0),
                    rng.range(-3.0, 3.0),
                    rng.range(-3.0, 3.0),
                ],
                vel: if kind == ModelKind::Static {
                    [0.0; 3]
                } else {
                    [
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                    ]
                },
                radius: rng.range(0.3, 0.6),
            }
        })
        .collect()
}

/// The lines of a model broad-phase on the model balls.
fn model_lines(which: ModelBroadPhase, seed: u64) -> Vec<String> {
    let mut model = ModelWorld::new(which, 1.0 / 60.0, model_balls(seed));
    let mut run = Run::default();
    let positions = |model: &ModelWorld| -> u64 {
        let bytes: Vec<u8> = model
            .bodies
            .iter()
            .flat_map(|b| b.pos)
            .flat_map(f64::to_le_bytes)
            .collect();
        fnv1a(&bytes)
    };
    run.state.push(positions(&model));
    run.boxes.push(hash_of_boxes(&model.observe().boxes));
    for _ in 0..MODEL_TICKS {
        let (pairs, _) = model.step();
        let listed: Vec<(u32, u32, u32, u32)> = pairs.iter().map(|p| (p.0, 1, p.1, 1)).collect();
        run.state.push(positions(&model));
        run.pairs.push(hash_of_pairs(&listed));
        run.boxes.push(hash_of_boxes(&model.observe().boxes));
    }
    run_lines("model", seed, 0, &run)
}

fn differing<'a>(a: &'a [String], b: &[String]) -> Vec<&'a String> {
    a.iter()
        .zip(b)
        .filter(|(x, y)| x != y)
        .map(|(x, _)| x)
        .collect()
}

/// Negative checks (N-oracle) of the lines, on models only: the same broad-phase gives
/// the same lines twice; one that gives its pairs in another order changes the lines of
/// the pairs and no other; one with other boxes changes the lines of the boxes.
fn check_the_lines_tell_runs_apart(seed: u64) {
    let reference = model_lines(ModelBroadPhase::Reference, seed);
    for line in &reference {
        assert!(
            line.starts_with("model-") && (line.contains(" hash=") || line.contains(" all=")),
            "a line is not in the form the CI job reads: {line}"
        );
    }
    assert_eq!(
        reference,
        model_lines(ModelBroadPhase::Reference, seed),
        "the same model gives other lines the second time"
    );
    let unsorted = model_lines(ModelBroadPhase::Unsorted, seed);
    let changed = differing(&reference, &unsorted);
    assert!(
        !changed.is_empty() && changed.iter().all(|line| line.starts_with("model-pairs ")),
        "N-oracle: a pair list in another order changes these lines: {changed:?}"
    );
    let huge = model_lines(ModelBroadPhase::HugeBoxes, seed);
    let changed = differing(&reference, &huge);
    assert!(
        changed.iter().any(|line| line.starts_with("model-boxes "))
            && changed.iter().all(|line| !line.starts_with("model-state ")),
        "N-oracle: other enlarged boxes change these lines: {changed:?}"
    );
    println!(
        "E5 in Phase 4, N-oracle, seed {seed:#x}: of the {} lines of a model run, a pair list \
         in another order changes lines of the pairs only, and other boxes change lines of \
         the boxes and none of the state",
        reference.len()
    );
}

// Catches: unseeded randomness, HashMap or address order, a pair order or a box that
// depends on the tree's layout or on what an earlier run left in the process (the two
// runs differ); a query result that depends on the order the tree is walked in; with the
// CI job, once it reads this file: fused multiply-add or a library function in the refit
// of a box or in a ray test, and differences between platforms and between debug and
// release. The check against the brute-force finder catches a pair list that repeats and
// is wrong.
// Negative checks (N-oracle, on models, before the engine is called): a pair list in
// another order and a broad-phase with other boxes each get other lines.
#[test]
fn at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4() {
    for seed in seeds() {
        check_the_lines_tell_runs_apart(seed);
    }

    let mut text = String::from("p04-hashes format 1\n");
    for seed in seeds() {
        for (case, made) in scene::scenes_of(seed).iter().enumerate() {
            let at = format!(
                "seed {seed:#x}, scene {case} ({} shapes at the start, {} Hz)",
                made.shape_count(),
                made.rate_hz
            );
            let first = run_once(made, seed, case, true);
            assert_eq!(
                (first.state.len() as u64, first.pairs.len() as u64),
                (TICKS + 1, TICKS),
                "{at}: hashes for {TICKS} ticks"
            );
            let second = run_once(made, seed, case, false);
            for (what, a, b) in [
                ("the state hash", &first.state, &second.state),
                ("the pair list", &first.pairs, &second.pairs),
                ("the enlarged boxes", &first.boxes, &second.boxes),
                ("the query results", &first.queries, &second.queries),
            ] {
                if let Some(k) = (0..a.len()).find(|&k| b.get(k) != Some(&a[k])) {
                    panic!("{at}: two runs in one process differ in {what}, at entry {k}");
                }
            }
            for line in run_lines("at-04-01", seed, case, &first) {
                text.push_str(&line);
                text.push('\n');
            }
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
        .join(format!("p04-hashes-{platform}.txt"));
    std::fs::write(&path, &text).unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));

    // Written to the process's standard output directly: the test harness captures
    // `println!` of a passing test, and the CI log must show these lines.
    let note = format!(
        "p04-hashes platform={platform} lines={} file={}\np04-hashes not run by this job: \
         wasm32 (CI has no test runner for it)\n",
        text.lines().count(),
        path.display()
    );
    let mut out = std::io::stdout().lock();
    out.write_all(note.as_bytes())
        .and_then(|()| out.write_all(text.as_bytes()))
        .expect("standard output");
}
