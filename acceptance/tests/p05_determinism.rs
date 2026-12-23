//! Gate item E5 in Phase 5: "AT-03-09's CI hash comparison, with each phase's scenes added"
//! (`docs/ROADMAP.md`, "Every gate"; `docs/spec/ACCEPTANCE.md` AT-03-09).
//!
//! The scenes of this phase are worlds that a host drives through the C interface, in
//! Unity's axes, with masses that the host sets and changes between ticks, pushes, bodies that
//! come and go. On one platform, in one build profile, the test:
//! 1. runs each scene twice in the same process and compares, after every tick, the state
//!    hash and the bytes of every pose that the host reads;
//! 2. writes the hashes as text lines to `target/tmp/p05-hashes-<os>-<arch>-<profile>.txt` and
//!    to standard output, in the form of the files of Phases 3 and 4.
//!
//! What it cannot do alone: compare platforms. **CI does not compare this file yet**: the job
//! `hashes` takes the families that the locked workflow names. The change it needs is
//! `docs/phases/phase-05/P05-ci-hashes.patch`, for the user to apply.
//!
//! Every number of a scene is drawn with `+`, `*`, `/` and `sqrt` only, which IEEE 754 rounds
//! the same way everywhere, so a difference between two platforms is never the test's own.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p05.rs"]
mod p05;

use p03::num::fnv1a;
use p03::rng::{Rng, seeds};
use p05::abi::*;
use std::io::Write;

const TICKS: u64 = 300;
/// As in Phase 4: a line for every 60th tick, and one for all ticks together.
const LINE_EVERY: u64 = 60;
const SCENES: usize = 4;
const BODIES: usize = 150;

/// One hash for tick 0, the world as it was built, and one after each tick.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Run {
    state: Vec<u64>,
    /// Of the records that the host reads: converted back to Unity's axes.
    poses: Vec<u64>,
}

fn f(rng: &mut Rng, lo: f64, hi: f64) -> f32 {
    rng.range(lo, hi) as f32
}

fn vector(rng: &mut Rng, size: f64) -> [f32; 3] {
    [0; 3].map(|_: i32| f(rng, -size, size))
}

/// A rotation from four draws, with `+`, `*`, `/` and `sqrt` only.
fn rotation(rng: &mut Rng) -> [f32; 4] {
    loop {
        let q = [0; 4].map(|_: i32| rng.range(-1.0, 1.0));
        let squared: f64 = q.iter().map(|x| x * x).sum();
        if squared > 0.01 && squared <= 1.0 {
            return q.map(|x| (x / squared.sqrt()) as f32);
        }
    }
}

fn drawn_body(rng: &mut Rng) -> BodyDesc {
    BodyDesc {
        body_type: [DYNAMIC, DYNAMIC, DYNAMIC, KINEMATIC, STATIC][rng.int(0, 4) as usize],
        position: vector(rng, 12.0),
        rotation: rotation(rng),
        linear_velocity: vector(rng, 4.0),
        angular_velocity: vector(rng, 15.0),
        gravity_scale: f(rng, 0.0, 1.5),
        linear_damping: f(rng, 0.0, 0.3),
        angular_damping: f(rng, 0.0, 0.3),
        mass: if rng.int(0, 1) == 0 {
            0.0
        } else {
            f(rng, 0.05, 500.0)
        },
        ..body_desc()
    }
}

fn drawn_shape(rng: &mut Rng) -> ShapeDesc {
    let size = [0; 3].map(|_: i32| f(rng, 0.1, 1.0));
    let kind = rng.int(0, 2) as u32;
    ShapeDesc {
        kind,
        size: match kind {
            SPHERE => [size[0], 0.0, 0.0],
            BOX => size,
            _ => [size[0], size[1], 0.0],
        },
        local_position: vector(rng, 0.5),
        local_rotation: rotation(rng),
        density: f(rng, 100.0, 4000.0),
        ..shape_desc()
    }
}

/// The bytes of every record, field by field, as one hash. `made` holds every handle the host
/// got, in the order it got them.
fn hash_of_states(world: u64, made: &[u64]) -> u64 {
    let mut bytes = Vec::new();
    for s in states(world) {
        // A handle names the world it belongs to, and no two worlds of a process share one
        // (PLAN.md section 5), so two runs have other handles. A host knows a body by when it
        // made it, and that is the same in both.
        let body = made
            .iter()
            .rposition(|&handle| handle == s.body)
            .unwrap_or_else(|| panic!("{:#018x} names no body the host made", s.body));
        bytes.extend((body as u64).to_le_bytes());
        for x in (s.position.iter().chain(&s.rotation))
            .chain(&s.linear_velocity)
            .chain(&s.angular_velocity)
        {
            bytes.extend(x.to_bits().to_le_bytes());
        }
        bytes.extend(s.flags.to_le_bytes());
    }
    fnv1a(&bytes)
}

/// Runs one scene. With `nudge`, one body starts one `f32` further along: the N-oracle.
fn run(seed: u64, scene: usize, nudge: bool) -> Run {
    let mut rng = Rng::new(seed, 0x0309_0500 + scene as u64);
    let w = world(&WorldDesc {
        tick_nanos: [16_666_667, 8_333_333][scene % 2],
        gravity: vector(&mut rng, 10.0),
        max_bodies: 2 * BODIES as u32,
        max_shapes: 4 * BODIES as u32,
        max_pairs: 1 << 16,
        ..world_desc(UNITY)
    });
    let mut made = Vec::new();
    for k in 0..BODIES {
        let mut desc = drawn_body(&mut rng);
        if nudge && k == 0 {
            desc.position[1] = f32::from_bits(desc.position[1].to_bits() + 1);
        }
        let b = body(w, &desc);
        for _ in 0..rng.int(0, 2) {
            shape(w, b, &drawn_shape(&mut rng));
        }
        made.push(b);
    }
    // Every handle ever, the dead ones too; `made` holds the living ones.
    let mut ever = made.clone();
    let mut out = Run {
        state: vec![hash(w)],
        poses: vec![hash_of_states(w, &ever)],
    };
    for _ in 0..TICKS {
        // What a host does between ticks: a new mass, a body less, a body more, a push.
        let k = rng.int(0, made.len() as i64 - 1) as usize;
        match rng.int(0, 7) {
            0 | 1 => {
                let mass = f(&mut rng, 0.05, 500.0);
                // SAFETY: a handle may be any number.
                assert_eq!(unsafe { phys_body_set_mass(w, made[k], mass) }, OK);
            }
            2 => {
                // SAFETY: a handle may be any number.
                assert_eq!(unsafe { phys_body_destroy(w, made[k]) }, OK);
                made[k] = body(w, &drawn_body(&mut rng));
                ever.push(made[k]);
                shape(w, made[k], &drawn_shape(&mut rng));
            }
            3 | 4 => {
                let (impulse, point) = (vector(&mut rng, 50.0), vector(&mut rng, 12.0));
                // Some of these bodies are dynamic and have neither a shape nor a set mass:
                // such a body takes no push (D-039).
                let status = push(w, made[k], impulse, point);
                assert!(status == OK || status == UNSUPPORTED, "a push: {status}");
            }
            _ => {}
        }
        steps(w, 1);
        out.state.push(hash(w));
        out.poses.push(hash_of_states(w, &ever));
    }
    destroy(w);
    out
}

/// The lines of one sequence of hashes, in the form the CI job reads.
fn lines_of(name: &str, seed: u64, scene: usize, hashes: &[u64]) -> String {
    let head = format!("{name} seed={seed:#018x} case={scene}");
    let mut text = String::new();
    for (tick, hash) in (0u64..).zip(hashes) {
        if tick % LINE_EVERY == 0 {
            text.push_str(&format!("{head} tick={tick} hash={hash:016x}\n"));
        }
    }
    let bytes: Vec<u8> = hashes.iter().flat_map(|hash| hash.to_le_bytes()).collect();
    let all = fnv1a(&bytes);
    text.push_str(&format!(
        "{head} ticks=0..={} all={all:016x}\n",
        hashes.len() - 1
    ));
    text
}

// Catches: a conversion or a mass that is worked out differently from one run to the next; a
// C layer that keeps something from an earlier world (the second run takes another place in
// its registry); with the CI job, once it reads this file: a multiplication and an addition
// fused into one, or a library function, in the conversion, in the set mass or in the copy of
// the poses, and differences between platforms and between debug and release.
// Negative check (N-oracle): a body that starts one `f32` further along changes the hashes of
// the state and of the poses from the first tick on.
#[test]
fn at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_5() {
    let mut text = String::from("p05-hashes format 1\n");
    for seed in seeds() {
        for scene in 0..SCENES {
            let at = format!("seed {seed:#x}, scene {scene}");
            let first = run(seed, scene, false);
            let again = run(seed, scene, false);
            for (what, a, b) in [
                ("the state hash", &first.state, &again.state),
                ("the poses", &first.poses, &again.poses),
            ] {
                assert_eq!(a.len() as u64, TICKS + 1, "{at}: a hash for each tick");
                if let Some(tick) = (0..a.len()).find(|&k| b.get(k) != Some(&a[k])) {
                    panic!("{at}: two runs in one process differ in {what} at tick {tick}");
                }
            }
            let nudged = run(seed, scene, true);
            assert!(
                first.state[0] != nudged.state[0] && first.poses[0] != nudged.poses[0],
                "N-oracle, {at}: a body one f32 further along has the same hashes"
            );
            text.push_str(&lines_of("at-05-state", seed, scene, &first.state));
            text.push_str(&lines_of("at-05-poses", seed, scene, &first.poses));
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
        .join(format!("p05-hashes-{platform}.txt"));
    std::fs::write(&path, &text).unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));

    // Directly, because the harness captures `println!` of a passing test, and the CI log
    // must show these lines.
    let note = format!(
        "p05-hashes platform={platform} lines={} file={}\np05-hashes not run by this job: \
         wasm32 (it has no C interface)\n",
        text.lines().count(),
        path.display()
    );
    let mut out = std::io::stdout().lock();
    out.write_all(note.as_bytes())
        .and_then(|()| out.write_all(text.as_bytes()))
        .expect("standard output");
}
