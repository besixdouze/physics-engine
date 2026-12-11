# P03 run 01: PLAN report

Sections 1 to 7 are written by gate.py. Section 8 is Claude Code's own account: claims, not evidence. Section 9 is yours.

## 1. Verdict

**PLAN: REVIEW THE TESTS**

GREEN means the automatic checks passed. It does not mean the phase passed.

Failures:
- none

Needs approval:
- New protected files need your review: acceptance/tests/p03_alloc.rs, acceptance/tests/p03_determinism.rs, acceptance/tests/p03_mass.rs, acceptance/tests/p03_math.rs, acceptance/tests/p03_motion.rs, acceptance/tests/p03_state.rs, acceptance/tests/support/p03.rs, acceptance/tests/support/p03_host.rs, acceptance/tests/support/p03_image.rs, acceptance/tests/support/p03_mass.rs, acceptance/tests/support/p03_num.rs, acceptance/tests/support/p03_push.rs, acceptance/tests/support/p03_rigid.rs, acceptance/tests/support/p03_rng.rs, acceptance/tests/support/p03_scenes.rs, acceptance/tests/support/p03_trig.rs

Warnings:
- Command 'workspace-tests' failed with exit code 101 (can be expected in a plan run; read the output)
- Command 'acceptance-debug' failed with exit code 101 (can be expected in a plan run; read the output)
- Command 'acceptance-release' failed with exit code 101 (can be expected in a plan run; read the output)
- 72 code markers to read (see the marker list)

## 2. Identity

- Time: 2026-12-09T21:41:29-04:00
- System: Windows-11-10.0.26300-SP0
- Tools: rustc 1.100.1 (20ddd0171 2026-11-25); cargo 1.100.1 (3acc79c0c 2026-11-05); Python 3.15.2
- Commit: e9f3b8738016bc40f72d003b77672905470d8e53 (branch main)
- Compared against: phase-02-approved
- **Lock code: 42a011a2a90b** (must equal the code you wrote down)
- Code saved by the outside copy: 42a011a2a90b (matches)
- Gate script matches the locked version: yes
- Gate script run from inside the project: no

## 3. Gate criteria (copied from the roadmap)

```markdown
## Every gate
- [E1] The report from my outside copy of the gate has no RED. Warnings are explained.
- [E2] All earlier tests still pass in debug and release.
- [E3] Every criterion of the phase maps to a named test, command or document section in NOTES.md.
- [E4] From phase 3: the save, restore and replay test covers every new piece of state.
- [E5] From phase 3: state hashes match on every CI platform. Missing platforms are listed.
- [E6] From phase 3: no heap allocation in `World::step()`.
- [E7] Hot-path changes have benchmarks with machine, command and raw output.
- [E8] Known limits are written down. README.md matches what exists, and each capability it lists names a passing test or benchmark.
- [E9] A gate review in a new session by another model says PASS (code phases, 2 onward).
- [E10] From phase 4: I opened the listed scenes.
- [E11] I approve: tag and lock, following PROMPTS.md.

## Phase 3 — Math, mass properties, bodies, integration, state
Goal: single bodies move correctly and identically everywhere.
- [G3.1] Math tests against an independent oracle.
- [G3.2] Mass properties of sphere, box, capsule, hull and compound against analytic or numerical integration.
- [G3.3] Free fall matches the integrator over many parameters; convergence test.
- [G3.4] Intermediate-axis flip; free-rotation momentum and energy drift within stated bounds.
- [G3.5] Fixed-step accumulator: same tick inputs, same hash at 30, 60, 144 and jittery host frame rates.
- [G3.6] State hash and first snapshot: save, restore, replay.
- [G3.7] One deterministic math module; hashes equal across the CI platforms.
```

## 4. Automatic checks

| Command | Exit | Seconds | Passed | Failed | Ignored | Filtered |
|---|---|---|---|---|---|---|
| `cargo fmt --all --check` | 0 | 0.4 | - | - | - | - |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | 0.3 | - | - | - | - |
| `cargo test --workspace --locked --no-fail-fast` | 101 | 32.2 | 0 | 21 | 0 | 0 |
| `cargo test -p phys_acceptance --locked --no-fail-fast` | 101 | 33.8 | 0 | 21 | 0 | 0 |
| `cargo test -p phys_acceptance --release --locked --no-fail-fast` | 101 | 7.1 | 0 | 21 | 0 | 0 |

- Locked acceptance tests: 0
- New acceptance tests not yet locked: p03_alloc::at_03_10_no_heap_allocation_in_step, p03_determinism::at_03_09_same_hashes_run_against_run, p03_mass::at_03_02_hull_and_compound_against_two_oracles, p03_mass::at_03_02_inward_winding_is_refused, p03_mass::at_03_02_sphere_box_capsule_closed_forms, p03_math::at_03_03_body_point_moves_at_w_cross_r, p03_math::at_03_03_inverse_exp_ln_sqrt_within_their_ulp, p03_math::at_03_03_min_max_clamp_follow_the_one_rule, p03_math::at_03_03_quaternion_and_matrix_helpers, p03_math::at_03_03_sin_cos_tan_within_2_ulp, p03_motion::at_03_01_free_fall_matches_the_integrator, p03_motion::at_03_04_intermediate_axis_flip, p03_motion::at_03_05_free_rotation_keeps_energy_and_momentum, p03_motion::at_03_06_orientation_update_accuracy, p03_motion::at_03_11_forces_and_impulses, p03_motion::at_03_13_damping_is_what_the_document_says, p03_state::at_03_07_fixed_step_accumulator, p03_state::at_03_08_hash_covers_every_field_of_the_schema, p03_state::at_03_08_replay_after_restore_gives_the_same_hashes, p03_state::at_03_12_bad_numbers_are_refused, p03_state::at_03_12_non_finite_state_poisons_the_world
- Locked files modified: none
- Locked files deleted: none
- New protected files: acceptance/tests/p03_alloc.rs, acceptance/tests/p03_determinism.rs, acceptance/tests/p03_mass.rs, acceptance/tests/p03_math.rs, acceptance/tests/p03_motion.rs, acceptance/tests/p03_state.rs, acceptance/tests/support/p03.rs, acceptance/tests/support/p03_host.rs, acceptance/tests/support/p03_image.rs, acceptance/tests/support/p03_mass.rs, acceptance/tests/support/p03_num.rs, acceptance/tests/support/p03_push.rs, acceptance/tests/support/p03_rigid.rs, acceptance/tests/support/p03_rng.rs, acceptance/tests/support/p03_scenes.rs, acceptance/tests/support/p03_trig.rs
- Forbidden crates: none
- Core crate rule problems: none

Code markers (a text scan: it can miss things and can flag harmless lines):

```
FAIL unfinished code: crates/phys_math/src/det.rs:3: //! **Phase 3 plan run: signatures only.** Every function body is `unimplemented!()`.
FAIL unfinished code: crates/phys_math/src/det.rs:14: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:19: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:24: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:29: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:34: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:39: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:44: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:50: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:55: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:60: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:65: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:71: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:76: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:81: unimplemented!()
FAIL unfinished code: crates/phys_math/src/lib.rs:5: //! body is `unimplemented!()`, so every call panics, and nothing in it may be said to work.
FAIL unfinished code: crates/phys_math/src/mass.rs:3: //! **Phase 3 plan run: signatures only.** Every function body is `unimplemented!()`.
FAIL unfinished code: crates/phys_math/src/mass.rs:43: unimplemented!()
FAIL unfinished code: crates/phys_math/src/types.rs:3: //! **Phase 3 plan run: signatures only.** Every function body is `unimplemented!()`. The
FAIL unfinished code: crates/phys_math/src/types.rs:20: unimplemented!()
FAIL unfinished code: crates/phys_math/src/types.rs:25: unimplemented!()
FAIL unfinished code: crates/phys_math/src/types.rs:30: unimplemented!()
FAIL unfinished code: crates/phys_math/src/types.rs:55: unimplemented!()
FAIL unfinished code: crates/phys_math/src/types.rs:60: unimplemented!()
FAIL unfinished code: crates/phys_math/src/types.rs:65: unimplemented!()
FAIL unfinished code: crates/phys_math/src/types.rs:70: unimplemented!()
FAIL unfinished code: crates/phys_math/src/types.rs:78: unimplemented!()
FAIL unfinished code: crates/phys_math/src/types.rs:87: unimplemented!()
FAIL unfinished code: crates/phys_math/src/types.rs:100: unimplemented!()
FAIL unfinished code: crates/phys_math/src/types.rs:105: unimplemented!()
FAIL unfinished code: crates/phys_math/src/types.rs:114: unimplemented!()
FAIL unfinished code: crates/phys_world/src/body.rs:72: unimplemented!()
FAIL unfinished code: crates/phys_world/src/body.rs:121: unimplemented!()
FAIL unfinished code: crates/phys_world/src/body.rs:142: unimplemented!()
FAIL unfinished code: crates/phys_world/src/config.rs:18: unimplemented!()
FAIL unfinished code: crates/phys_world/src/config.rs:39: unimplemented!()
FAIL unfinished code: crates/phys_world/src/error.rs:48: unimplemented!()
FAIL unfinished code: crates/phys_world/src/host.rs:32: unimplemented!()
FAIL unfinished code: crates/phys_world/src/host.rs:37: unimplemented!()
FAIL unfinished code: crates/phys_world/src/lib.rs:5: //! body is `unimplemented!()`, so every call panics, and nothing in it may be said to work.
FAIL unfinished code: crates/phys_world/src/snapshot.rs:23: unimplemented!()
FAIL unfinished code: crates/phys_world/src/snapshot.rs:32: unimplemented!()
FAIL unfinished code: crates/phys_world/src/snapshot.rs:46: unimplemented!()
FAIL unfinished code: crates/phys_world/src/snapshot.rs:52: unimplemented!()
FAIL unfinished code: crates/phys_world/src/snapshot.rs:105: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:31: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:37: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:42: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:47: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:53: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:62: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:67: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:72: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:82: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:87: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:92: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:102: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:108: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:119: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:130: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:135: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:143: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:147: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:157: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:162: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:168: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:176: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:183: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:188: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:193: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:199: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:209: unimplemented!()
```

## 5. What changed

Uncommitted:
```
?? docs/phases/phase-02/P02-run-01-DIFF.md
?? docs/phases/phase-02/P02-run-01-REPORT.md
?? docs/phases/phase-02/P02-run-01-evidence.json
?? docs/phases/phase-02/P02-run-02-DIFF.md
?? docs/phases/phase-02/P02-run-02-REPORT.md
?? docs/phases/phase-02/P02-run-02-evidence.json
```

Diff summary against the comparison point:
```
 Cargo.lock                             |    3 +
 acceptance/tests/p03_alloc.rs          |  167 +++++
 acceptance/tests/p03_determinism.rs    |  311 +++++++++
 acceptance/tests/p03_mass.rs           |  359 ++++++++++
 acceptance/tests/p03_math.rs           |  832 +++++++++++++++++++++++
 acceptance/tests/p03_motion.rs         | 1103 +++++++++++++++++++++++++++++++
 acceptance/tests/p03_state.rs          |  948 +++++++++++++++++++++++++++
 acceptance/tests/support/p03.rs        |   41 ++
 acceptance/tests/support/p03_host.rs   |  225 +++++++
 acceptance/tests/support/p03_image.rs  |  367 +++++++++++
 acceptance/tests/support/p03_mass.rs   |  747 +++++++++++++++++++++
 acceptance/tests/support/p03_num.rs    |  299 +++++++++
 acceptance/tests/support/p03_push.rs   |  347 ++++++++++
 acceptance/tests/support/p03_rigid.rs  |  558 ++++++++++++++++
 acceptance/tests/support/p03_rng.rs    |  186 ++++++
 acceptance/tests/support/p03_scenes.rs | 1127 ++++++++++++++++++++++++++++++++
 acceptance/tests/support/p03_trig.rs   |  339 ++++++++++
 crates/phys_math/Cargo.toml            |    2 +-
 crates/phys_math/src/det.rs            |   82 +++
 crates/phys_math/src/lib.rs            |   13 +-
 crates/phys_math/src/mass.rs           |   44 ++
 crates/phys_math/src/types.rs          |  116 ++++
 crates/phys_world/Cargo.toml           |    7 +-
 crates/phys_world/src/body.rs          |  144 ++++
 crates/phys_world/src/config.rs        |   41 ++
 crates/phys_world/src/error.rs         |   50 ++
 crates/phys_world/src/host.rs          |   39 ++
 crates/phys_world/src/lib.rs           |   31 +-
 crates/phys_world/src/snapshot.rs      |  106 +++
 crates/phys_world/src/world.rs         |  211 ++++++
 docs/DECISIONS.md                      |  118 ++++
 docs/STATUS.md                         |  395 ++++++-----
 docs/phases/phase-03/NOTES.md          |  557 ++++++++++++++++
 docs/phases/phase-03/P03-ci.patch      |  182 ++++++
 docs/phases/phase-03/PLAN.md           |  505 ++++++++++++++
 docs/spec/ARCHITECTURE.md              |   17 +
 docs/spec/SNAPSHOT.md                  |  193 ++++++
 37 files changed, 10628 insertions(+), 184 deletions(-)
```

## 6. Full text of new or changed acceptance tests and specs

### acceptance/tests/p03_alloc.rs

```
//! AT-03-10: no heap allocation in `World::step()` (gate item E6).
//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 3.
//!
//! This file is a test binary of its own with one test in it, because it replaces the
//! global allocator and counts for the whole process: an allocation by any thread while a
//! step runs is counted, so a worker thread of a later phase cannot hide one. Nothing else
//! runs in this process while the test does.
//!
//! Tolerance: none. "Reason: the requirement is zero (BRIEF section 8)."

#[path = "support/p03.rs"]
mod p03;

use p03::rng::seeds;
use p03::scenes;
use phys_world::World;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// AT-03-10: "10 warm-up ticks, then 1,000 measured".
const WARM_UP_TICKS: u64 = 10;
const MEASURED_TICKS: u64 = 1000;

static WATCHING: AtomicBool = AtomicBool::new(false);
static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
static FREES: AtomicU64 = AtomicU64::new(0);
static REALLOCATIONS: AtomicU64 = AtomicU64::new(0);

/// The system allocator with three counters in front of it. It counts only while
/// `WATCHING` is set, and it never allocates itself.
struct Counting;

fn note(counter: &AtomicU64) {
    if WATCHING.load(Ordering::SeqCst) {
        counter.fetch_add(1, Ordering::SeqCst);
    }
}

// SAFETY: every call is passed on unchanged to the system allocator, which upholds the
// contract of `GlobalAlloc`; the counters are atomics and do not allocate.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note(&ALLOCATIONS);
        // SAFETY: the caller's contract for `alloc` is the system allocator's.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note(&ALLOCATIONS);
        // SAFETY: the caller's contract for `alloc_zeroed` is the system allocator's.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        note(&FREES);
        // SAFETY: `ptr` came from this allocator, so from the system allocator, with `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note(&REALLOCATIONS);
        // SAFETY: `ptr` came from the system allocator with `layout`; the caller upholds the rest.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Allocations, frees and reallocations counted so far.
fn counted() -> [u64; 3] {
    [
        ALLOCATIONS.load(Ordering::SeqCst),
        FREES.load(Ordering::SeqCst),
        REALLOCATIONS.load(Ordering::SeqCst),
    ]
}

/// Runs `inside` with the counters on and returns what it added to them.
fn watch<T>(inside: impl FnOnce() -> T) -> (T, [u64; 3]) {
    let before = counted();
    WATCHING.store(true, Ordering::SeqCst);
    let value = inside();
    WATCHING.store(false, Ordering::SeqCst);
    let after = counted();
    (
        value,
        [
            after[0] - before[0],
            after[1] - before[1],
            after[2] - before[2],
        ],
    )
}

// Catches: a hidden `Vec` growth, a temporary `Vec`, `Box` or `String` made inside a step,
// scratch buffers that are freed and made again every tick, and work that a create or a
// destroy between ticks leaves for the next step to allocate.
// Negative check (N-oracle): a step wrapper that allocates once must be counted.
#[test]
fn at_03_10_no_heap_allocation_in_step() {
    // The counter itself, before any world exists. One allocation, kept: [1, 0, 0].
    let (kept, counts) = watch(|| std::hint::black_box(Box::new(7u64)));
    assert_eq!(
        counts,
        [1, 0, 0],
        "N-oracle: a wrapper that allocates once is not counted as one allocation"
    );
    drop(kept);
    // One allocation and its free: [1, 1, 0].
    let ((), counts) = watch(|| drop(std::hint::black_box(vec![1u8, 2, 3])));
    assert_eq!(
        counts,
        [1, 1, 0],
        "N-oracle: an allocation and its free are not counted as one each"
    );
    // A buffer that grows: one reallocation.
    let mut buffer: Vec<u64> = Vec::with_capacity(1);
    buffer.push(1);
    let ((), counts) = watch(|| std::hint::black_box(&mut buffer).push(2));
    assert_eq!(
        counts,
        [0, 0, 1],
        "N-oracle: a growing buffer is not counted as one reallocation"
    );
    // And nothing is counted when nothing allocates.
    let (sum, counts) = watch(|| std::hint::black_box(buffer.iter().sum::<u64>()));
    assert_eq!(
        (sum, counts),
        (3, [0, 0, 0]),
        "the counter counts when nothing allocates"
    );
    println!(
        "AT-03-10 N-oracle: one allocation, one free and one reallocation inside a wrapper are each counted"
    );

    for seed in seeds() {
        for rate in scenes::DEFAULT_RATES_HZ {
            for (name, mut scene) in scenes::stepping_scenes(seed, rate) {
                scenes::drive(scene.as_mut(), WARM_UP_TICKS, &mut scenes::plain_step);
                let mut total = [0u64; 3];
                let mut worst_tick = None;
                let mut tick = 0u64;
                let mut counted_step = |world: &mut World| {
                    // Only the call itself is inside the window. The result is looked at
                    // after it, because a panic message allocates.
                    let (result, counts) = watch(|| world.step());
                    result.expect("World::step failed on a valid world");
                    tick += 1;
                    if counts != [0, 0, 0] && worst_tick.is_none() {
                        worst_tick = Some(tick);
                    }
                    for k in 0..3 {
                        total[k] += counts[k];
                    }
                };
                scenes::drive(scene.as_mut(), MEASURED_TICKS, &mut counted_step);
                assert_eq!(
                    total,
                    [0, 0, 0],
                    "{name} at {rate} Hz, seed {seed:#x}: [allocations, frees, reallocations] inside step() over \
                     {MEASURED_TICKS} ticks after {WARM_UP_TICKS} warm-up ticks; the first at measured tick {worst_tick:?}"
                );
            }
        }
    }
}
```

### acceptance/tests/p03_determinism.rs

```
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
```

### acceptance/tests/p03_mass.rs

```
//! AT-03-02: mass properties (gate item G3.2). `docs/spec/ACCEPTANCE.md`, section 3,
//! Phase 3. The oracles are in `support/p03_mass.rs`: exact integration in `f64` and, as a
//! second and cruder one, a million sampled points. Neither uses the engine.
//!
//! Every test computes its expected values, checks its oracles against each other and
//! runs its negative check **before** it calls the engine for the first time.

#[path = "support/p03.rs"]
mod p03;

use p03::mass::{self, Geom, Part, Principal};
use p03::num::*;
use p03::rng::{Draw, Rng, seeds};
use p03::scenes;
use phys_math::mass::{MassError, closed_mesh};
use phys_world::BodyDesc;

// ---- Tolerances (ACCEPTANCE.md AT-03-02), each with its reason --------------------------

/// Mass, centre and principal moments against the `f64` oracle: 1e-4 relative. Reason
/// (ACCEPTANCE.md): "f32 input vertices; about 200 terms".
const EXACT_REL: f64 = 1.0e-4;
/// Against the sampling oracle: 1%. Reason (ACCEPTANCE.md): "its own noise".
const SAMPLED_REL: f64 = 0.01;
/// A principal axis whose moment differs from the other two by more than 1% must agree
/// with the oracle's within this angle, up to its sign. [PROPOSED in the Phase 3 plan:
/// ACCEPTANCE.md says when axes are compared and gives no angle.] Reason: a tensor that is
/// right to 1e-4 of a moment, with moments at least 1% apart, has its axes right to about
/// 1e-4 / 1e-2 = 1e-2 rad (first-order perturbation of an eigenvector).
const AXIS_TOL: f64 = 1.0e-2;
/// The capsule's closed form against 20,000 slices: 1e-6 relative. Reason: the midpoint
/// rule's error for 20,000 slices of a smooth outline is of order 1e-9; the Phase 1 model
/// script, section D, measured 7e-8 with the same slice count.
const CAPSULE_SLICES: usize = 20_000;
const CAPSULE_SLICE_REL: f64 = 1.0e-6;
/// A box as a 12-triangle mesh against the box formula: 1e-10 relative. Reason: both are
/// exact in exact arithmetic; the Phase 1 model script, section D, measured 9e-13.
const BOX_MESH_REL: f64 = 1.0e-10;

/// Cases per seed: 100 each of sphere, box and capsule; 50 hulls and 50 compounds, each
/// of which is also checked with one million sampled points.
const CLOSED_FORM_CASES: usize = 100;
const SAMPLED_CASES: usize = 50;

/// One body with these parts, in a world of its own; returns what the engine reports.
fn engine_body(parts: &[Part]) -> Principal {
    let caps = scenes::capacities(2, 8, 8);
    let mut world = scenes::new_world(&scenes::config(
        scenes::tick_nanos(60),
        None,
        [0.0; 3],
        caps,
    ));
    let body = world
        .create_body(&BodyDesc::default())
        .expect("create_body");
    scenes::attach(&mut world, body, parts, &mut 1);
    scenes::reported(&world, body)
}

fn center_scale(parts: &[Part], want: &Principal) -> f64 {
    norm(want.center).max(mass::body_radius(parts, want.center))
}

// Catches: scalar inertia for a box or a capsule, a capsule made of a cylinder alone or
// with its hemispheres' centres misplaced, a box formula with half sides where full sides
// belong, and moments that are not sorted (MATH.md 4.5).
#[test]
fn at_03_02_sphere_box_capsule_closed_forms() {
    let mut all = Vec::new();
    for seed in seeds() {
        println!("AT-03-02 sphere, box, capsule: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0302_0001);
        let mut cases: Vec<(Vec<Part>, Principal)> = Vec::new();
        let mut worst_slices: f64 = 0.0;
        for kind in 0..3 {
            for case in 0..CLOSED_FORM_CASES {
                let mut d = Draw::new(&mut rng, case);
                let geom = match kind {
                    0 => mass::gen_sphere(&mut d),
                    1 => mass::gen_box(&mut d),
                    _ => mass::gen_capsule(&mut d),
                };
                let density = mass::gen_density(&mut d);
                if let Geom::Capsule {
                    half_height,
                    radius,
                } = &geom
                {
                    // MATH.md 4.2's closed form against the outline integrated in slices.
                    let closed = mass::capsule_props(*half_height, *radius, density);
                    let sliced = mass::capsule_props_by_slices(
                        *half_height,
                        *radius,
                        density,
                        CAPSULE_SLICES,
                    );
                    worst_slices = worst_slices
                        .max((closed.mass / sliced.mass - 1.0).abs())
                        .max((closed.inertia[0][0] / sliced.inertia[0][0] - 1.0).abs())
                        .max((closed.inertia[1][1] / sliced.inertia[1][1] - 1.0).abs());
                }
                let parts = mass::single(geom, density);
                let want = mass::principal(&mass::body_props(&parts));
                cases.push((parts, want));
            }
        }
        println!(
            "  oracle: capsule closed form against {CAPSULE_SLICES} slices, worst relative difference {worst_slices:.1e}"
        );
        assert!(
            worst_slices <= CAPSULE_SLICE_REL,
            "the capsule formula of MATH.md 4.2 disagrees with the slice integration"
        );
        all.push((seed, cases));
    }

    for (seed, cases) in &all {
        for (parts, want) in cases {
            let got = engine_body(parts);
            if let Err(why) = mass::compare(
                &got,
                want,
                EXACT_REL,
                center_scale(parts, want),
                Some(AXIS_TOL),
            ) {
                panic!(
                    "{:?}, density {}, seed {seed:#x}: {why}",
                    parts[0].geom, parts[0].density
                );
            }
        }
    }
}

/// A box as eight corners and twelve triangles wound outward, turned and moved.
fn box_mesh(half: V3, rot: Q4, shift: V3) -> (Vec<V3>, Vec<[usize; 3]>) {
    let r = qmat(rot);
    let mut corners = Vec::new();
    for k in 0..8 {
        let sign = |bit: usize| if k >> bit & 1 == 0 { -1.0 } else { 1.0 };
        corners.push(add(
            mat_vec(r, [sign(0) * half[0], sign(1) * half[1], sign(2) * half[2]]),
            shift,
        ));
    }
    // Corner k has x from bit 0, y from bit 1, z from bit 2.
    let quads = [
        [0, 4, 6, 2],
        [1, 3, 7, 5],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 2, 3, 1],
        [4, 5, 7, 6],
    ];
    let mut triangles = Vec::new();
    for q in quads {
        triangles.push([q[0], q[1], q[2]]);
        triangles.push([q[0], q[2], q[3]]);
    }
    (corners, triangles)
}

// Catches: scalar inertia, a diagonal tensor in a frame that is not the principal one, a
// missing parallel-axis shift (hulls up to 100 m from the origin; compounds), a hull
// builder that drops or adds points, and a tensor taken from the bounding box.
// Negative check (N-oracle): the bounding-box tensor must be rejected for every hull.
#[test]
fn at_03_02_hull_and_compound_against_two_oracles() {
    struct Case {
        parts: Vec<Part>,
        exact: Principal,
        sampled: Principal,
    }
    let mut all = Vec::new();
    for seed in seeds() {
        println!("AT-03-02 hull and compound: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0302_0002);

        // The signed-tetrahedron sum against the box formula, on boxes given as meshes.
        let mut worst_box: f64 = 0.0;
        for case in 0..CLOSED_FORM_CASES {
            let mut d = Draw::new(&mut rng, case);
            let (Geom::Box { half }, density) = (mass::gen_box(&mut d), mass::gen_density(&mut d))
            else {
                unreachable!()
            };
            let (rot, shift) = (
                d.rng().quat(),
                scale(d.rng().unit_vec(), d.rng().range(0.0, 100.0)),
            );
            let (corners, triangles) = box_mesh(half, rot, shift);
            let by_mesh = mass::principal(&mass::mesh_props(&corners, &triangles, density));
            let by_formula = mass::principal(&mass::box_props(half, density));
            worst_box = worst_box.max(mass::spread(&by_mesh, &by_formula));
            let off = norm(sub(by_mesh.center, shift)) / norm(half);
            worst_box = worst_box.max(off);
        }
        println!(
            "  oracle: signed tetrahedra against the box formula, worst relative difference {worst_box:.1e}"
        );
        assert!(
            worst_box <= BOX_MESH_REL,
            "the oracle's tetrahedron sum disagrees with the box formula"
        );

        let mut cases = Vec::new();
        let mut worst_between: f64 = 0.0;
        for kind in 0..2 {
            for case in 0..SAMPLED_CASES {
                let mut d = Draw::new(&mut rng, case);
                let parts = if kind == 0 {
                    let offset = d.range(0.0, mass::HULL_OFFSET_MAX);
                    let geom = mass::gen_hull(&mut d, offset);
                    let density = mass::gen_density(&mut d);
                    mass::single(geom, density)
                } else {
                    mass::gen_compound(&mut d)
                };
                let exact = mass::principal(&mass::body_props(&parts));
                let sampled = mass::principal(&mass::sampled_props(
                    &parts,
                    seed ^ (case as u64) << 8 ^ kind,
                ));
                let scale_c = center_scale(&parts, &exact);
                // The two oracles share no formula. They must agree within the sampling
                // limit before either is used to judge the engine.
                if let Err(why) = mass::compare(&sampled, &exact, SAMPLED_REL, scale_c, None) {
                    panic!(
                        "the two oracles disagree, case {case} kind {kind} seed {seed:#x}: {why}"
                    );
                }
                worst_between = worst_between.max(mass::spread(&sampled, &exact));
                if kind == 0 {
                    // N-oracle: the pass rule must reject the bounding-box tensor.
                    let Geom::Hull { points } = &parts[0].geom else {
                        unreachable!("the generator of hulls made another shape")
                    };
                    let wrong = mass::bounding_box_model(points, parts[0].density);
                    assert!(
                        mass::compare(&wrong, &exact, EXACT_REL, scale_c, Some(AXIS_TOL)).is_err(),
                        "the pass rule accepts the bounding-box tensor for a hull, case {case} seed {seed:#x}"
                    );
                }
                cases.push(Case {
                    parts,
                    exact,
                    sampled,
                });
            }
        }
        println!(
            "  oracle: exact integration against {} sampled points, worst relative difference {:.3}% (limit {}%)",
            mass::SAMPLE_POINTS,
            100.0 * worst_between,
            100.0 * SAMPLED_REL
        );
        println!("  N-oracle: the bounding-box tensor is rejected for all {SAMPLED_CASES} hulls");
        all.push((seed, cases));
    }

    for (seed, cases) in &all {
        for (index, case) in cases.iter().enumerate() {
            let got = engine_body(&case.parts);
            let scale_c = center_scale(&case.parts, &case.exact);
            if let Err(why) = mass::compare(&got, &case.exact, EXACT_REL, scale_c, Some(AXIS_TOL)) {
                panic!(
                    "case {index} ({} parts), seed {seed:#x}, against the exact oracle: {why}",
                    case.parts.len()
                );
            }
            if let Err(why) = mass::compare(&got, &case.sampled, SAMPLED_REL, scale_c, None) {
                panic!(
                    "case {index} ({} parts), seed {seed:#x}, against the sampling oracle: {why}",
                    case.parts.len()
                );
            }
        }
    }
}

// Catches: a mesh integrator that takes the absolute value of the volume, or that returns
// a negative mass, for a mesh wound the wrong way; and one that is wrong for a mesh wound
// the right way.
// Negative check: a mesh with inward winding must be refused with an error.
#[test]
fn at_03_02_inward_winding_is_refused() {
    let mut all = Vec::new();
    for seed in seeds() {
        println!("AT-03-02 winding: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0302_0003);
        let mut cases = Vec::new();
        for case in 0..CLOSED_FORM_CASES {
            let mut d = Draw::new(&mut rng, case);
            let offset = d.range(0.0, mass::HULL_OFFSET_MAX);
            let Geom::Hull { points } = mass::gen_hull(&mut d, offset) else {
                unreachable!()
            };
            let density = mass::gen_density(&mut d);
            let outward = mass::hull_triangles(&points);
            let inward: Vec<[usize; 3]> = outward.iter().map(|t| [t[0], t[2], t[1]]).collect();
            let want = mass::mesh_props(&points, &outward, density);
            // The reason the error must exist (MATH.md 4.3; Phase 1 model script, section
            // D): the same sum over the inward mesh is exactly the negative mass.
            let negative = mass::mesh_props(&points, &inward, density);
            assert!(
                want.mass > 0.0 && negative.mass == -want.mass,
                "oracle: inward winding is not the negative mass"
            );
            cases.push((points, outward, inward, density, mass::principal(&want)));
        }
        all.push((seed, cases));
    }

    for (seed, cases) in &all {
        for (points, outward, inward, density, want) in cases {
            let vertices: Vec<phys_math::Vec3> = points.iter().map(|p| scenes::vec3(*p)).collect();
            let as_u32 = |tris: &[[usize; 3]]| -> Vec<[u32; 3]> {
                tris.iter()
                    .map(|t| [t[0] as u32, t[1] as u32, t[2] as u32])
                    .collect()
            };
            let refused = closed_mesh(&vertices, &as_u32(inward), *density as f32);
            assert_eq!(
                refused,
                Err(MassError::NotPositiveVolume),
                "a mesh wound inward was not refused; seed {seed:#x}"
            );
            let m = closed_mesh(&vertices, &as_u32(outward), *density as f32).unwrap_or_else(|e| {
                panic!("a mesh wound outward was refused with {e:?}; seed {seed:#x}")
            });
            let r = qmat(qnormalize(scenes::q4(m.principal_rotation)));
            let axis = |j: usize| [r[0][j], r[1][j], r[2][j]];
            let got = Principal {
                mass: f64::from(m.mass),
                center: scenes::v3(m.center),
                moments: scenes::v3(m.principal_moments),
                axes: [axis(0), axis(1), axis(2)],
            };
            let radius = points
                .iter()
                .map(|p| norm(sub(*p, want.center)))
                .fold(0.0, f64::max);
            if let Err(why) = mass::compare(
                &got,
                want,
                EXACT_REL,
                norm(want.center).max(radius),
                Some(AXIS_TOL),
            ) {
                panic!(
                    "closed_mesh on a hull of {} points, seed {seed:#x}: {why}",
                    points.len()
                );
            }
        }
    }
}
```

### acceptance/tests/p03_math.rs

```
//! AT-03-03: the deterministic math module against an oracle (gate item G3.1).
//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 3. The oracle is `support/p03_trig.rs` and
//! `support/p03_num.rs`: `f64`, nothing from the engine.
//!
//! Every test below computes all of its expected values and runs its own checks of the
//! oracle **before** it calls the engine for the first time.

#[path = "support/p03.rs"]
mod p03;

use p03::num::{self, Q4, V3};
use p03::rng::{Rng, seeds};
use p03::trig;
use phys_math::{Mat3, Quat, Vec3, det};

// ---- Tolerances (ACCEPTANCE.md AT-03-03), each with its reason -------------------------

/// `sin, cos, sin_cos, tan, asin, acos, atan, atan2, exp, ln`: at most 2 ulp from the true
/// value. Reason (ACCEPTANCE.md): "2 ulp is what a short polynomial in f32 can keep
/// without extended precision".
const DET_ULP: f64 = 2.0;
/// `sqrt`: 0 ulp. Reason: IEEE 754 requires the square root to be correctly rounded.
const SQRT_ULP: f64 = 0.0;
/// Products (quaternion times quaternion, matrix times matrix, matrix times vector, dot,
/// cross): 4 ulp of the largest term of the sum. Reason (ACCEPTANCE.md): "Quaternion
/// products: 4 ulp of the largest term".
const PRODUCT_ULP: f64 = 4.0;
/// A result that is two products in a row (`q v q^-1`; `R(q)` then `R v`; the turn of
/// MATH.md 3.3, a product and a division by a length): 8 ulp of the largest term.
/// [PROPOSED in the Phase 3 plan: ACCEPTANCE.md gives no number for these helpers; this
/// is twice the number it gives for one product.]
const TWO_PRODUCTS_ULP: f64 = 8.0;
/// `Quat::normalized` and `Vec3::length`: 4 ulp of the result. [PROPOSED in the Phase 3
/// plan.] Reason: a sum of squares, one square root and one division, each rounded once,
/// come to at most 4 units of relative rounding, which is 2 to 4 ulp of the result.
const LENGTH_ULP: f64 = 4.0;
/// A body point moves at `w x r`: the speed found from one small turn may differ from
/// `w x r` by `|w| h` of its size. Reason: the turn follows a circle, and over the time
/// `h` the chord differs from the tangent by `|w| h / 2` of the speed; the limit is twice
/// that. A convention error (the body-frame form) is wrong by the whole speed (MATH.md
/// 2.3: "by up to 5.75 times the speed").
const POINT_SPEED_SHARE_PER_WH: f64 = 1.0;
/// And the rounding of two `f32` positions, divided by `h`: 16 ulp of `|r|` over `h`.
const POINT_SPEED_ROUNDING_ULP: f64 = 16.0;
/// The time of the small turn. `|w| h` is at most 0.02.
const POINT_TURN_SECONDS: f32 = 1.0e-3;
/// The share of cases in which the wrong (body-frame) derivative must be rejected. In the
/// other cases the two forms nearly agree: the rotation is small or `w` lies along its
/// axis. Measured by this test on the oracle's own two models, never on the engine.
const WRONG_DERIVATIVE_REJECTED_SHARE: f64 = 0.90;

/// AT-03-03: "1e5 seeded inputs per function over its whole domain".
const INPUTS_PER_FUNCTION: usize = 100_000;
const POINT_CASES: usize = 1_000;

// ---- Inputs ---------------------------------------------------------------------------

/// Any finite `f32`, every exponent as likely as any other (random bits).
fn any_finite(rng: &mut Rng) -> f32 {
    loop {
        let x = f32::from_bits(rng.next_u64() as u32);
        if x.is_finite() {
            return x;
        }
    }
}

const TINY: f32 = f32::MIN_POSITIVE; // the smallest normal number
const SUB_MIN: f32 = 1.0e-45; // the smallest subnormal, 2^-149
const SUB_MAX: f32 = 1.175_494_2e-38; // the largest subnormal

/// Zero with both signs, subnormals, the smallest normal number.
fn tiny_points() -> Vec<f32> {
    vec![0.0, -0.0, SUB_MIN, -SUB_MIN, SUB_MAX, -SUB_MAX, TINY, -TINY]
}

/// Half of the inputs over the whole domain by random bits, half uniform in a range
/// where the function does its ordinary work, plus the special points.
fn inputs(
    rng: &mut Rng,
    special: &[f32],
    lo: f64,
    hi: f64,
    in_domain: impl Fn(f32) -> bool,
) -> Vec<f32> {
    let mut xs: Vec<f32> = special.iter().copied().filter(|x| in_domain(*x)).collect();
    assert_eq!(
        xs.len(),
        special.len(),
        "a special point is outside the domain"
    );
    while xs.len() < special.len() + INPUTS_PER_FUNCTION {
        let x = if xs.len().is_multiple_of(2) {
            any_finite(rng)
        } else {
            rng.range(lo, hi) as f32
        };
        if in_domain(x) {
            xs.push(x);
        }
    }
    xs
}

/// Collects the worst error of one function and fails with the input that caused it.
struct Worst {
    name: &'static str,
    limit: f64,
    worst: f64,
    at: String,
}

impl Worst {
    fn new(name: &'static str, limit: f64) -> Worst {
        Worst {
            name,
            limit,
            worst: 0.0,
            at: String::new(),
        }
    }

    /// `got` against the true value `want`, in ulp; a true zero must come back as a zero
    /// of the same sign.
    fn value(&mut self, input: &dyn std::fmt::Debug, got: f32, want: f64) {
        let mut error = num::ulp_error(got, want);
        if want == 0.0 && (got != 0.0 || got.is_sign_negative() != want.is_sign_negative()) {
            error = f64::INFINITY;
        }
        self.note(input, error, got, want);
    }

    /// `got` against `want` with the error measured in ulp of `scale`.
    fn scaled(&mut self, input: &dyn std::fmt::Debug, got: f32, want: f64, scale: f64) {
        let error = if got.is_finite() {
            (f64::from(got) - want).abs() / num::ulp32(scale)
        } else {
            f64::INFINITY
        };
        self.note(input, error, got, want);
    }

    fn note(&mut self, input: &dyn std::fmt::Debug, error: f64, got: f32, want: f64) {
        if error > self.worst || error.is_nan() {
            self.worst = if error.is_nan() { f64::INFINITY } else { error };
            self.at = format!("input {input:?}: got {got:e}, true value {want:e}");
        }
    }

    fn finish(&self, seed: u64) {
        println!(
            "  {:<24} worst error {:.3} ulp (limit {})",
            self.name, self.worst, self.limit
        );
        assert!(
            self.worst <= self.limit,
            "{}: {:.3} ulp, limit {} ulp, seed {seed:#x}; {}",
            self.name,
            self.worst,
            self.limit,
            self.at
        );
    }
}

/// Checks of the oracle's own argument reduction, before the engine is called.
fn check_trig_oracle(rng: &mut Rng) {
    let mut worst_moderate: f64 = 0.0;
    let mut worst_identity: f64 = 0.0;
    for _ in 0..20_000 {
        // Where every platform library is accurate, the oracle must agree with it. A
        // mistake in the reduction would show as an error of order one.
        let x = rng.log_range(0.5, 1.0e6) as f32 * rng.sign() as f32;
        worst_moderate = worst_moderate
            .max((trig::sin(x) - f64::from(x).sin()).abs())
            .max((trig::cos(x) - f64::from(x).cos()).abs());
        // Where the platform library is not trusted, identities that hold exactly for the
        // true functions: sin^2 + cos^2 = 1, and the double angle (2 y is exact in f32).
        let y = rng.log_range(1.0e6, 1.0e38) as f32;
        let (s, c) = (trig::sin(y), trig::cos(y));
        worst_identity = worst_identity
            .max((s * s + c * c - 1.0).abs())
            .max((trig::sin(2.0 * y) - 2.0 * s * c).abs())
            .max((trig::cos(2.0 * y) - (c * c - s * s)).abs());
        if c.abs() > 1e-3 {
            worst_identity = worst_identity.max((trig::tan(y) - s / c).abs() * c.abs());
        }
    }
    println!(
        "  oracle: differs from the platform's f64 sin and cos by at most {worst_moderate:.1e} for |x| below 1e6"
    );
    println!("  oracle: identities for |x| from 1e6 to 1e38 hold to {worst_identity:.1e}");
    assert!(
        worst_moderate < 1e-9,
        "the oracle's reduction disagrees with the platform for moderate x"
    );
    assert!(
        worst_identity < 1e-13,
        "the oracle's reduction breaks an identity for large x"
    );
}

// Catches: `std` math called directly (its results differ between platforms and are not
// within 2 ulp everywhere), a table or polynomial that is only good near zero, an argument
// reduction that uses a short pi (wrong for large x), and a sin_cos that is not sin and cos.
#[test]
fn at_03_03_sin_cos_tan_within_2_ulp() {
    // The part of every seed that calls the engine runs after every seed's oracle checks.
    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
    for seed in seeds() {
        println!("AT-03-03 sin, cos, sin_cos, tan: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0303_0001);
        check_trig_oracle(&mut rng);
        let half_pi = std::f32::consts::FRAC_PI_2;
        let mut special = tiny_points();
        special.extend([f32::MAX, -f32::MAX, 1.0, -1.0]);
        for k in 1..=64 {
            // Multiples of pi/2: the product rounded to f32, and its two neighbours.
            let x = k as f32 * half_pi;
            special.extend([
                x,
                -x,
                f32::from_bits(x.to_bits() + 1),
                f32::from_bits(x.to_bits() - 1),
            ]);
        }
        for k in [100.0f64, 1.0e3, 1.0e4, 1.0e5, 1.0e6, 1.0e7] {
            special.push((k * std::f64::consts::FRAC_PI_2) as f32);
        }
        let xs = inputs(&mut rng, &special, -30.0, 30.0, |_| true);
        let want: Vec<(f64, f64, f64)> = xs
            .iter()
            .map(|&x| (trig::sin(x), trig::cos(x), trig::tan(x)))
            .collect();

        engine.push(Box::new(move || {
            let (mut sin, mut cos, mut tan) = (
                Worst::new("sin", DET_ULP),
                Worst::new("cos", DET_ULP),
                Worst::new("tan", DET_ULP),
            );
            let (mut pair_sin, mut pair_cos) = (
                Worst::new("sin_cos (sin)", DET_ULP),
                Worst::new("sin_cos (cos)", DET_ULP),
            );
            for (&x, &(s, c, t)) in xs.iter().zip(&want) {
                sin.value(&x, det::sin(x), s);
                cos.value(&x, det::cos(x), c);
                tan.value(&x, det::tan(x), t);
                let (ps, pc) = det::sin_cos(x);
                pair_sin.value(&x, ps, s);
                pair_cos.value(&x, pc, c);
            }
            for w in [sin, cos, tan, pair_sin, pair_cos] {
                w.finish(seed);
            }
        }));
    }
    for part in engine {
        part();
    }
}

// Catches: `std` math called directly, a polynomial that loses accuracy at the ends of
// the domain (asin and acos at 1, exp at its overflow and underflow, ln of subnormals),
// an atan2 with the wrong quadrant or the wrong sign of zero, and a sqrt that is not IEEE.
#[test]
fn at_03_03_inverse_exp_ln_sqrt_within_their_ulp() {
    // The part of every seed that calls the engine runs after every seed's oracle checks.
    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
    for seed in seeds() {
        println!("AT-03-03 asin, acos, atan, atan2, exp, ln, sqrt: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0303_0002);
        let below_one = f32::from_bits(1.0f32.to_bits() - 1);

        let mut unit_special = tiny_points();
        unit_special.extend([1.0, -1.0, 0.5, -0.5, below_one, -below_one]);
        let unit_xs = inputs(&mut rng, &unit_special, -1.0, 1.0, |x| x.abs() <= 1.0);

        let mut atan_special = tiny_points();
        atan_special.extend([1.0, -1.0, f32::MAX, -f32::MAX]);
        let atan_xs = inputs(&mut rng, &atan_special, -100.0, 100.0, |_| true);

        // exp: the last argument that does not overflow is ln(f32::MAX) = 88.7228...; the
        // result is subnormal below -87.3365 and zero below about -103.97.
        let mut exp_special = tiny_points();
        exp_special.extend([
            1.0, -1.0, 88.72283, 88.72284, 88.7229, 89.0, -87.33654, -87.5, -103.0,
        ]);
        exp_special.extend([-103.97, -104.0, -150.0, f32::MAX, -f32::MAX]);
        let exp_xs = inputs(&mut rng, &exp_special, -104.0, 89.0, |_| true);

        let positive_special = [
            SUB_MIN,
            SUB_MAX,
            TINY,
            1.0,
            below_one,
            2.0,
            4.0,
            std::f32::consts::E,
            f32::MAX,
        ];
        let ln_xs = inputs(&mut rng, &positive_special, 0.0, 100.0, |x| x > 0.0);
        let mut sqrt_special = positive_special.to_vec();
        sqrt_special.extend([0.0, -0.0]);
        let sqrt_xs = inputs(&mut rng, &sqrt_special, 0.0, 100.0, |x| x >= 0.0);

        // atan2: both zeros in every combination, the axes, the diagonals, the extremes.
        let mut pairs: Vec<(f32, f32)> = Vec::new();
        let marks = [
            0.0f32,
            -0.0,
            1.0,
            -1.0,
            SUB_MIN,
            -SUB_MIN,
            TINY,
            -TINY,
            f32::MAX,
            -f32::MAX,
        ];
        for y in marks {
            for x in marks {
                pairs.push((y, x));
            }
        }
        while pairs.len() < marks.len() * marks.len() + INPUTS_PER_FUNCTION {
            pairs.push(if pairs.len().is_multiple_of(2) {
                (any_finite(&mut rng), any_finite(&mut rng))
            } else {
                (
                    rng.range(-100.0, 100.0) as f32,
                    rng.range(-100.0, 100.0) as f32,
                )
            });
        }

        let want_asin: Vec<f64> = unit_xs.iter().map(|&x| trig::asin(x)).collect();
        let want_acos: Vec<f64> = unit_xs.iter().map(|&x| trig::acos(x)).collect();
        let want_atan: Vec<f64> = atan_xs.iter().map(|&x| trig::atan(x)).collect();
        let want_exp: Vec<f64> = exp_xs.iter().map(|&x| trig::exp(x)).collect();
        let want_ln: Vec<f64> = ln_xs.iter().map(|&x| trig::ln(x)).collect();
        let want_sqrt: Vec<f64> = sqrt_xs.iter().map(|&x| trig::sqrt(x)).collect();
        let want_atan2: Vec<f64> = pairs.iter().map(|&(y, x)| trig::atan2(y, x)).collect();
        // The oracle's quadrant rules, before the engine is asked (DETERMINISM.md 3).
        assert_eq!(trig::atan2(0.0, -1.0), std::f64::consts::PI);
        assert_eq!(trig::atan2(-0.0, -1.0), -std::f64::consts::PI);

        engine.push(Box::new(move || {
            let mut worst = Worst::new("asin", DET_ULP);
            for (&x, &w) in unit_xs.iter().zip(&want_asin) {
                worst.value(&x, det::asin(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("acos", DET_ULP);
            for (&x, &w) in unit_xs.iter().zip(&want_acos) {
                worst.value(&x, det::acos(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("atan", DET_ULP);
            for (&x, &w) in atan_xs.iter().zip(&want_atan) {
                worst.value(&x, det::atan(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("atan2", DET_ULP);
            for (&(y, x), &w) in pairs.iter().zip(&want_atan2) {
                worst.value(&(y, x), det::atan2(y, x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("exp", DET_ULP);
            for (&x, &w) in exp_xs.iter().zip(&want_exp) {
                worst.value(&x, det::exp(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("ln", DET_ULP);
            for (&x, &w) in ln_xs.iter().zip(&want_ln) {
                worst.value(&x, det::ln(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("sqrt", SQRT_ULP);
            for (&x, &w) in sqrt_xs.iter().zip(&want_sqrt) {
                worst.value(&x, det::sqrt(x), w);
            }
            worst.finish(seed);
        }));
    }
    for part in engine {
        part();
    }
}

// Catches: `f32::min`, `f32::max` or `f32::clamp` used inside (Rust lets them return either
// zero), a rule that prefers the second argument on a tie, and a clamp that is not built
// from the two rules.
#[test]
fn at_03_03_min_max_clamp_follow_the_one_rule() {
    // The part of every seed that calls the engine runs after every seed's oracle checks.
    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
    for seed in seeds() {
        println!("AT-03-03 min, max, clamp: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0303_0003);
        let marks = [
            0.0f32,
            -0.0,
            1.0,
            -1.0,
            SUB_MIN,
            -SUB_MIN,
            TINY,
            -TINY,
            f32::MAX,
            -f32::MAX,
            2.5,
            -2.5,
        ];
        let pick = |rng: &mut Rng, k: usize| {
            if k.is_multiple_of(2) {
                marks[rng.int(0, marks.len() as i64 - 1) as usize]
            } else {
                any_finite(rng)
            }
        };
        let mut triples = Vec::new();
        for a in marks {
            for b in marks {
                triples.push((a, b, a));
            }
        }
        for k in 0..INPUTS_PER_FUNCTION {
            triples.push((
                pick(&mut rng, k),
                pick(&mut rng, k / 2),
                pick(&mut rng, k / 4),
            ));
        }
        // The rule itself (DETERMINISM.md row 9), on the points that make it matter.
        assert!(trig::min(0.0, -0.0).is_sign_positive() && trig::min(-0.0, 0.0).is_sign_negative());
        assert!(trig::max(0.0, -0.0).is_sign_positive() && trig::max(-0.0, 0.0).is_sign_negative());

        engine.push(Box::new(move || {
        for &(a, b, x) in &triples {
            let (got, want) = (det::min(a, b), trig::min(a, b));
            assert_eq!(got.to_bits(), want.to_bits(), "min({a:e}, {b:e}) is {got:e}, the rule gives {want:e}; seed {seed:#x}");
            let (got, want) = (det::max(a, b), trig::max(a, b));
            assert_eq!(got.to_bits(), want.to_bits(), "max({a:e}, {b:e}) is {got:e}, the rule gives {want:e}; seed {seed:#x}");
            // clamp with its bounds in order, and equal bounds of both zero signs.
            let (lo, hi) = (trig::min(a, b), trig::max(b, a));
            let (got, want) = (det::clamp(x, lo, hi), trig::clamp(x, lo, hi));
            assert_eq!(
                got.to_bits(),
                want.to_bits(),
                "clamp({x:e}, {lo:e}, {hi:e}) is {got:e}, the rule gives {want:e}; seed {seed:#x}"
            );
        }
        }));
    }
    for part in engine {
        part();
    }
}

// ---- Quaternion and matrix helpers ------------------------------------------------------

fn quat_of(q: [f32; 4]) -> Quat {
    Quat {
        x: q[0],
        y: q[1],
        z: q[2],
        w: q[3],
    }
}

fn vec_of(v: [f32; 3]) -> Vec3 {
    Vec3 {
        x: v[0],
        y: v[1],
        z: v[2],
    }
}

fn q_parts(q: Quat) -> [f32; 4] {
    [q.x, q.y, q.z, q.w]
}

fn v_parts(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}

/// The largest absolute product among the terms of each component of `a * b`.
fn quat_product_terms(a: Q4, b: Q4) -> [f64; 4] {
    let big = |pairs: [(usize, usize); 4]| {
        pairs
            .iter()
            .map(|&(i, j)| (a[i] * b[j]).abs())
            .fold(0.0, f64::max)
    };
    [
        big([(3, 0), (0, 3), (1, 2), (2, 1)]),
        big([(3, 1), (0, 2), (1, 3), (2, 0)]),
        big([(3, 2), (0, 1), (1, 0), (2, 3)]),
        big([(3, 3), (0, 0), (1, 1), (2, 2)]),
    ]
}

/// The plain `f32` Hamilton product: the reference model. If it could not meet the limit,
/// no honest engine could, and the limit would be wrong.
fn quat_product_f32(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

/// A component with a random sign and a size from 1e-3 to 1e3.
fn wide(rng: &mut Rng) -> f32 {
    (rng.sign() * rng.log_range(1.0e-3, 1.0e3)) as f32
}

fn wide_vec(rng: &mut Rng) -> [f32; 3] {
    [wide(rng), wide(rng), wide(rng)]
}

fn unit_quat(rng: &mut Rng) -> [f32; 4] {
    num::q4_to_f32(rng.quat())
}

/// A rotation matrix of the engine's type from a quaternion, entries rounded to `f32`.
fn mat_of(rows: num::M3) -> Mat3 {
    let col = |j: usize| Vec3 {
        x: rows[0][j] as f32,
        y: rows[1][j] as f32,
        z: rows[2][j] as f32,
    };
    Mat3 {
        cols: [col(0), col(1), col(2)],
    }
}

fn rows_of(m: Mat3) -> num::M3 {
    let c = [v_parts(m.cols[0]), v_parts(m.cols[1]), v_parts(m.cols[2])];
    let row = |i: usize| [f64::from(c[0][i]), f64::from(c[1][i]), f64::from(c[2][i])];
    [row(0), row(1), row(2)]
}

// Catches: a product with a sign or an index wrong (a non-Hamilton product, a transposed
// matrix), `q v q^-1` written as `q^-1 v q`, a rotation that depends on the sign of q, a
// matrix R(q) that is not the rotation of q, and a normalisation that is not one.
#[test]
fn at_03_03_quaternion_and_matrix_helpers() {
    // The part of every seed that calls the engine runs after every seed's oracle checks.
    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
    for seed in seeds() {
        println!("AT-03-03 quaternion and matrix helpers: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0303_0004);

        struct Case {
            a: [f32; 4],
            b: [f32; 4],
            unit: [f32; 4],
            v: [f32; 3],
            u: [f32; 3],
            w: [f32; 3],
            h: f32,
        }
        let mut cases = Vec::with_capacity(INPUTS_PER_FUNCTION);
        for k in 0..INPUTS_PER_FUNCTION {
            let general = |rng: &mut Rng| [wide(rng), wide(rng), wide(rng), wide(rng)];
            let (a, b) = if k.is_multiple_of(2) {
                (unit_quat(&mut rng), unit_quat(&mut rng))
            } else {
                (general(&mut rng), general(&mut rng))
            };
            let spin = rng.log_range(0.1, 50.0);
            cases.push(Case {
                a,
                b,
                unit: unit_quat(&mut rng),
                v: wide_vec(&mut rng),
                u: wide_vec(&mut rng),
                w: num::v3_to_f32(num::scale(rng.unit_vec(), spin)),
                h: rng.range(1.0 / 480.0, 1.0 / 30.0) as f32,
            });
        }

        // The reference models first. A product summed in f64 and rounded once is within
        // half an ulp of the result, so within 2 ulp of the largest term: it must meet the
        // limit. The plain f32 product (one rounding for each operation) is measured for
        // unit quaternions and for the others, and printed.
        let (mut once, mut plain) = (0.0f64, [0.0f64; 2]);
        for (k, c) in cases.iter().enumerate() {
            let want = num::qmul(num::q4_of(c.a), num::q4_of(c.b));
            let terms = quat_product_terms(num::q4_of(c.a), num::q4_of(c.b));
            let got = quat_product_f32(c.a, c.b);
            for i in 0..4 {
                let unit = num::ulp32(terms[i]);
                plain[k % 2] = plain[k % 2].max((f64::from(got[i]) - want[i]).abs() / unit);
                once = once.max((f64::from(want[i] as f32) - want[i]).abs() / unit);
            }
            // The oracle's two forms of a rotation agree with each other.
            let (q, v) = (num::q4_of(c.unit), num::v3_of(c.v));
            let by_product = num::qrot(num::qnormalize(q), v);
            let by_matrix = num::mat_vec(num::qmat(num::qnormalize(q)), v);
            assert!(
                num::norm(num::sub(by_product, by_matrix)) <= 1e-12 * num::norm(v),
                "oracle: q v q^-1 is not R(q) v"
            );
        }
        println!(
            "  quaternion product, worst error in ulp of the largest term (limit {PRODUCT_ULP}): \
             summed in f64 and rounded once {once:.3}; plain f32 {:.3} for unit quaternions, \
             {:.3} for others",
            plain[0], plain[1]
        );
        assert!(
            once <= PRODUCT_ULP,
            "a product rounded once does not meet the limit"
        );

        engine.push(Box::new(move || {
            let mut product = Worst::new("Quat * Quat", PRODUCT_ULP);
            let mut conjugate_exact = true;
            let mut normalized = Worst::new("Quat::normalized", LENGTH_ULP);
            let mut rotate = Worst::new("Quat::rotate", TWO_PRODUCTS_ULP);
            let mut rotate_minus = Worst::new("rotate by -q", TWO_PRODUCTS_ULP);
            let mut by_matrix = Worst::new("to_mat3 then mul_vec3", TWO_PRODUCTS_ULP);
            let mut mat_vec = Worst::new("Mat3::mul_vec3", PRODUCT_ULP);
            let mut mat_mat = Worst::new("Mat3 * Mat3", PRODUCT_ULP);
            let mut transpose_exact = true;
            let mut dot = Worst::new("Vec3::dot", PRODUCT_ULP);
            let mut cross = Worst::new("Vec3::cross", PRODUCT_ULP);
            let mut length = Worst::new("Vec3::length", LENGTH_ULP);
            let mut turned = Worst::new("Quat::turned", TWO_PRODUCTS_ULP);
            for c in &cases {
                let (a, b) = (num::q4_of(c.a), num::q4_of(c.b));
                let got = q_parts(quat_of(c.a) * quat_of(c.b));
                let (want, terms) = (num::qmul(a, b), quat_product_terms(a, b));
                for i in 0..4 {
                    product.scaled(&(c.a, c.b), got[i], want[i], terms[i]);
                }
                let conj = q_parts(quat_of(c.a).conjugate());
                conjugate_exact &= conj == [-c.a[0], -c.a[1], -c.a[2], c.a[3]];
                let got = q_parts(quat_of(c.b).normalized());
                let want = num::qnormalize(b);
                for i in 0..4 {
                    normalized.scaled(&c.b, got[i], want[i], want[i]);
                }

                // Rotations: unit quaternion, R(q) v by the oracle's matrix.
                let (q, v, u) = (
                    num::qnormalize(num::q4_of(c.unit)),
                    num::v3_of(c.v),
                    num::v3_of(c.u),
                );
                let want = num::mat_vec(num::qmat(q), v);
                let scale = num::max_abs(v);
                let got = v_parts(quat_of(c.unit).rotate(vec_of(c.v)));
                let minus = [-c.unit[0], -c.unit[1], -c.unit[2], -c.unit[3]];
                let got_minus = v_parts(quat_of(minus).rotate(vec_of(c.v)));
                let got_matrix = v_parts(quat_of(c.unit).to_mat3().mul_vec3(vec_of(c.v)));
                for i in 0..3 {
                    rotate.scaled(&(c.unit, c.v), got[i], want[i], scale);
                    rotate_minus.scaled(&(minus, c.v), got_minus[i], want[i], scale);
                    by_matrix.scaled(&(c.unit, c.v), got_matrix[i], want[i], scale);
                }

                // Matrices: a rotation matrix rounded to f32, times a vector and times another.
                let (ma, mb) = (mat_of(num::qmat(q)), mat_of(num::qmat(num::qnormalize(a))));
                let (ra, rb) = (rows_of(ma), rows_of(mb));
                let got = v_parts(ma.mul_vec3(vec_of(c.v)));
                for i in 0..3 {
                    let term = (0..3).map(|j| (ra[i][j] * v[j]).abs()).fold(0.0, f64::max);
                    mat_vec.scaled(&(c.unit, c.v), got[i], num::dot(ra[i], v), term);
                }
                let got = rows_of(ma * mb);
                let want = num::mat_mul(ra, rb);
                for i in 0..3 {
                    for j in 0..3 {
                        let term = (0..3)
                            .map(|k| (ra[i][k] * rb[k][j]).abs())
                            .fold(0.0, f64::max);
                        mat_mat.scaled(&(c.unit, c.a), got[i][j] as f32, want[i][j], term);
                    }
                }
                transpose_exact &= rows_of(ma.transpose()) == num::mat_t(ra);

                // Vectors.
                let term = (0..3).map(|i| (v[i] * u[i]).abs()).fold(0.0, f64::max);
                dot.scaled(
                    &(c.v, c.u),
                    vec_of(c.v).dot(vec_of(c.u)),
                    num::dot(v, u),
                    term,
                );
                let got = v_parts(vec_of(c.v).cross(vec_of(c.u)));
                let want = num::cross(v, u);
                for i in 0..3 {
                    let (j, k) = ((i + 1) % 3, (i + 2) % 3);
                    cross.scaled(
                        &(c.v, c.u),
                        got[i],
                        want[i],
                        (v[j] * u[k]).abs().max((v[k] * u[j]).abs()),
                    );
                }
                length.scaled(&c.v, vec_of(c.v).length(), num::norm(v), num::norm(v));

                // The turn of MATH.md 3.3 for three equal moments: (t, 1) * q / sqrt(1 + |t|^2).
                let (w, h) = (num::v3_of(c.w), f64::from(c.h));
                let t = num::scale(w, h / 2.0);
                let want = num::qnormalize(num::qmul([t[0], t[1], t[2], 1.0], num::q4_of(c.unit)));
                let got = q_parts(quat_of(c.unit).turned(vec_of(c.w), c.h));
                for i in 0..4 {
                    turned.scaled(&(c.unit, c.w, c.h), got[i], want[i], 1.0);
                }
            }
            assert!(
                conjugate_exact,
                "Quat::conjugate is not (-x, -y, -z, w) exactly; seed {seed:#x}"
            );
            assert!(
                transpose_exact,
                "Mat3::transpose is not the transpose exactly; seed {seed:#x}"
            );
            for w in [
                product,
                normalized,
                rotate,
                rotate_minus,
                by_matrix,
                mat_vec,
                mat_mat,
                dot,
                cross,
                length,
                turned,
            ] {
                w.finish(seed);
            }
        }));
    }
    for part in engine {
        part();
    }
}

/// The pass rule: the speed of a body point found from one small turn is `w x r`.
fn point_speed_rule(before: V3, after: V3, w: V3, h: f64) -> Result<(), String> {
    let speed = num::scale(num::sub(after, before), 1.0 / h);
    let want = num::cross(w, before);
    let allowed = POINT_SPEED_SHARE_PER_WH * num::norm(w) * h * num::norm(want)
        + POINT_SPEED_ROUNDING_ULP * num::ulp32(num::norm(before)) / h;
    let error = num::norm(num::sub(speed, want));
    if error <= allowed {
        Ok(())
    } else {
        Err(format!(
            "speed {speed:?}, w x r = {want:?}, off by {error:e} (allowed {allowed:e})"
        ))
    }
}

// Catches: body-frame and world-frame conventions mixed up (the angular velocity
// multiplied on the right, MATH.md 2.3), and a turn by half or twice the angle.
// Negative check (N-oracle): the right-multiplied derivative must be rejected.
#[test]
fn at_03_03_body_point_moves_at_w_cross_r() {
    // The part of every seed that calls the engine runs after every seed's oracle checks.
    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
    for seed in seeds() {
        println!("AT-03-03 a body point moves at w x r: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0303_0005);
        let h = f64::from(POINT_TURN_SECONDS);
        let mut cases = Vec::new();
        let mut wrong_rejected = 0usize;
        for _ in 0..POINT_CASES {
            let q = unit_quat(&mut rng);
            let w = num::v3_to_f32(num::scale(rng.unit_vec(), rng.range(0.5, 20.0)));
            let p = num::v3_to_f32(num::scale(rng.unit_vec(), rng.range(0.1, 2.0)));
            let (qd, wd, pd) = (num::qnormalize(num::q4_of(q)), num::v3_of(w), num::v3_of(p));
            let before = num::qrot(qd, pd);
            // The reference model: the left-multiplied turn of MATH.md, in f64. Must pass.
            let t = num::scale(wd, h / 2.0);
            let left = num::qnormalize(num::qmul([t[0], t[1], t[2], 1.0], qd));
            if let Err(why) = point_speed_rule(before, num::qrot(left, pd), wd, h) {
                panic!("the reference model fails its own rule, seed {seed:#x}: {why}");
            }
            // The wrong model: q_dot = 1/2 q (w, 0), the body-frame form.
            let d = num::qmul(qd, [wd[0], wd[1], wd[2], 0.0]);
            let right = num::qnormalize([
                qd[0] + 0.5 * h * d[0],
                qd[1] + 0.5 * h * d[1],
                qd[2] + 0.5 * h * d[2],
                qd[3] + 0.5 * h * d[3],
            ]);
            if point_speed_rule(before, num::qrot(right, pd), wd, h).is_err() {
                wrong_rejected += 1;
            }
            cases.push((q, w, p));
        }
        let share = wrong_rejected as f64 / POINT_CASES as f64;
        println!(
            "  N-oracle: the right-multiplied derivative is rejected in {:.1}% of {POINT_CASES} cases",
            100.0 * share
        );
        assert!(
            share >= WRONG_DERIVATIVE_REJECTED_SHARE,
            "the rule does not reject the body-frame derivative"
        );

        engine.push(Box::new(move || {
            for (q, w, p) in cases {
                let before = v_parts(quat_of(q).rotate(vec_of(p)));
                let after = v_parts(
                    quat_of(q)
                        .turned(vec_of(w), POINT_TURN_SECONDS)
                        .rotate(vec_of(p)),
                );
                if let Err(why) =
                    point_speed_rule(num::v3_of(before), num::v3_of(after), num::v3_of(w), h)
                {
                    panic!("q {q:?}, w {w:?}, body point {p:?}, seed {seed:#x}: {why}");
                }
            }
        }));
    }
    for part in engine {
        part();
    }
}
```

### acceptance/tests/p03_motion.rs

```
//! AT-03-01, 04, 05, 06, 11 and 13: the motion of one free body (gate items G3.1, G3.3,
//! G3.4). `docs/spec/ACCEPTANCE.md`, section 3, Phase 3. Oracles, pass rules and models are
//! in `support/p03_rigid.rs` and `support/p03_push.rs`; neither uses the engine.
//!
//! Every test runs its reference model (which the pass rule must accept, or the limit
//! could not be met) and its wrong models (which the pass rule must reject: the N-oracle
//! checks) **before** it calls the engine for the first time.

#[path = "support/p03.rs"]
mod p03;

use p03::mass::{self, Geom, Part, Principal};
use p03::num::*;
use p03::push::{self, Pose, Stored};
use p03::rigid::{self, ConservationLimits, Model, OrientationLimits};
use p03::rng::{Draw, Rng, seeds};
use p03::scenes::{self, FallParams, FallScene, RotorScene, RotorSpec, Start};
use phys_world::{BodyDesc, BodyHandle, World};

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
/// The closed form of the flip interval against Runge-Kutta steps of 1 ms: 1e-6
/// relative. Reason: the step's own error, `(w dt)^4` per unit of time, and the straight
/// line between two steps at a sign change are both below that for 10 rad/s.
const RK4_STEP: f64 = 1.0e-3;
const RK4_REL: f64 = 1.0e-6;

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
/// hold for any number of steps; it can for 8.
const PUSH_MAX_STEPS: u32 = 8;
/// The mass properties the engine reports must be the oracle's within AT-03-02's limit.
const PUSH_MASS_REL: f64 = 1.0e-4;
/// Scalar inertia must be rejected when the moments differ by more than this. Below it,
/// a scalar is nearly right and the negative check claims nothing.
const DISTINCT_MOMENTS: f64 = 0.01;
/// The unscaled-gravity model must be rejected when the scale is this far from 1.
const DISTINCT_SCALE: f64 = 1.0e-3;
const PUSH_CASES_PER_SEED: usize = 100;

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
```

### acceptance/tests/p03_state.rs

```
//! AT-03-07, AT-03-08 and AT-03-12: the fixed step, the state hash and the first
//! snapshot, and bad numbers (gate items G3.5, G3.6, E4; BC-16).
//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 3. The byte layout these tests read is
//! `docs/spec/SNAPSHOT.md`.
//!
//! None of the three has a tolerance. AT-03-07: "Bit equality. Reason: the tick is fixed, so
//! nothing may depend on the frame length." AT-03-08: "restore must give the same bits, or
//! replay diverges." AT-03-12: "an invalid value is either refused or it is not."

#[path = "support/p03.rs"]
mod p03;

use p03::host::{self, HostLoop};
use p03::image;
use p03::num::fnv1a;
use p03::rng::{Draw, Rng, seeds};
use p03::scenes::{self, FlightScene, Scene, StateScene};
use phys_world::{
    BodyDesc, BodyState, BodyType, FixedStep, Material, PhysError, Quat, RollbackSnapshot,
    ShapeDesc, ShapeKind, Vec3, WakeMode, World, WorldConfig,
};
use std::collections::BTreeSet;

// ---- Case counts and ranges --------------------------------------------------------------

/// AT-03-08: "1 to 200 bodies; save tick T up to 300; K from 1 to 300 ticks after it".
const REPLAY_MAX_BODIES: i64 = 200;
const REPLAY_MAX_SAVE_TICK: i64 = 300;
const REPLAY_MAX_TICKS: i64 = 300;
const REPLAY_CASES_PER_SEED: usize = 100;
/// The worlds whose every field is changed in turn, by body count, and the ticks they
/// run first so that forces, changed properties and reused slots are in the image.
const COVERAGE_BODIES: [usize; 3] = [1, 12, 60];
const COVERAGE_TICKS: u64 = 20;
/// The world of AT-03-12, "a world from AT-03-08".
const REFUSAL_BODIES: usize = 20;
const REFUSAL_TICKS: u64 = 10;

// ---- AT-03-07 ----------------------------------------------------------------------------

fn step_one(scene: &mut FlightScene) {
    scenes::drive(scene, 1, &mut scenes::plain_step);
}

// Catches: `dt` taken from the frame time, substeps that depend on the frame rate, a
// catch-up loop that runs different ticks after a dropped backlog, and a host helper that
// does not follow the documented rule.
// Negative check (N-oracle): a variable-`dt` loop must give different hashes.
#[test]
fn at_03_07_fixed_step_accumulator() {
    for seed in seeds() {
        let plain = host::model_plain(seed, scenes::FLIGHT_BODIES);
        for kind in host::HOST_LOOPS {
            if let Err(why) = host::loops_agree(
                &plain,
                &host::model_fixed(seed, scenes::FLIGHT_BODIES, kind),
            ) {
                panic!(
                    "the reference model (whole fixed ticks) fails the rule, {kind:?}, seed {seed:#x}: {why}"
                );
            }
            // At 1/60 s a frame is one tick, so the wrong model is right there.
            if kind != HostLoop::Hz60 {
                let wrong = host::model_variable(seed, scenes::FLIGHT_BODIES, kind);
                assert!(
                    host::loops_agree(&plain, &wrong).is_err(),
                    "N-oracle: a variable-dt loop gives the plain run's hashes, {kind:?}, seed {seed:#x}"
                );
            }
        }
        println!(
            "AT-03-07: seed {seed:#x}: fixed ticks agree on 4 host loops; variable dt is rejected on 3"
        );
    }

    for seed in seeds() {
        let mut scene = FlightScene::new(seed, 60);
        assert_eq!(
            scene.world().config().tick_nanos,
            host::TICK_NANOS,
            "the 60 Hz tick is not 16,666,667 ns"
        );
        let mut plain = vec![scene.hash()];
        for _ in 0..host::LAST_TICK {
            step_one(&mut scene);
            plain.push(scene.hash());
        }

        for kind in host::HOST_LOOPS {
            let mut scene = FlightScene::new(seed, 60);
            assert_eq!(
                scene.hash(),
                plain[0],
                "the same seed built another world; seed {seed:#x}"
            );
            let mut fixed = FixedStep::new(host::TICK_NANOS, host::MAX_TICKS_PER_FRAME)
                .expect("FixedStep::new");
            let mut own = host::OwnAccumulator::default();
            let (mut run, mut dropped) = (Vec::new(), 0u64);
            for (index, frame) in host::frames(kind).enumerate() {
                let got = fixed.advance(frame);
                let want = own.advance(frame);
                assert_eq!(
                    (got.run, got.dropped),
                    want,
                    "{kind:?}, frame {index} of {frame} ns: FixedStep says (run, dropped) other than the rule of KT-3 part A"
                );
                dropped += got.dropped;
                for _ in 0..got.run {
                    if scene.tick() < host::LAST_TICK {
                        step_one(&mut scene);
                        run.push((scene.tick(), scene.hash()));
                    }
                }
                if scene.tick() >= host::LAST_TICK {
                    break;
                }
            }
            if let Err(why) = host::loops_agree(&plain, &run) {
                panic!("{kind:?}, seed {seed:#x}: {why}");
            }
            if kind == HostLoop::Irregular {
                assert!(dropped > 0, "the 250 ms frame dropped no backlog");
            }
        }
        assert!(
            FixedStep::new(0, host::MAX_TICKS_PER_FRAME).is_err(),
            "FixedStep::new takes a tick of 0 ns"
        );
        assert!(
            FixedStep::new(host::TICK_NANOS, 0).is_err(),
            "FixedStep::new takes a limit of 0 ticks"
        );
    }
}

// ---- AT-03-08 ----------------------------------------------------------------------------

// Catches: state left out of the in-process snapshot or of the portable image (the replay
// diverges), a hash that is not the hash of the image's state bytes, a loader that changes
// what it reads, and anything that depends on how a world was made (stepped or loaded).
#[test]
fn at_03_08_replay_after_restore_gives_the_same_hashes() {
    // The test's own FNV-1a, against the published vectors of the algorithm (64 bits).
    assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);

    for seed in seeds() {
        println!("AT-03-08 replay: seed {seed:#x}, {REPLAY_CASES_PER_SEED} cases");
        let mut rng = Rng::new(seed, 0x0308_0002);
        for case in 0..REPLAY_CASES_PER_SEED {
            let mut d = Draw::new(&mut rng, case);
            let bodies = d.log_int(1, REPLAY_MAX_BODIES) as usize;
            let save_tick = d.log_int(0, REPLAY_MAX_SAVE_TICK) as u64;
            let ticks = d.log_int(1, REPLAY_MAX_TICKS) as u64;
            let world_seed = d.rng().next_u64();
            let rate = scenes::DEFAULT_RATES_HZ[case % 2];
            let mut scene = StateScene::new(world_seed, bodies, rate);
            if let Err(why) = scene.replay_check(save_tick, ticks) {
                panic!(
                    "case {case}: {bodies} bodies at {rate} Hz, saved at tick {save_tick}, replayed for {ticks} ticks, \
                     seed {seed:#x}: {why}"
                );
            }
        }
    }
}

// Catches: a field that is saved and not hashed, or hashed and not restored; raw memory
// hashed with padding (the hash would not be the FNV-1a of the image's state bytes); a
// schema that leaves bytes of the image unnamed; a field of SNAPSHOT.md that is missing.
// A new field that the schema names and the loader or the hash forgets fails here too.
#[test]
fn at_03_08_hash_covers_every_field_of_the_schema() {
    // The two lists of this test name each field of SNAPSHOT.md section 4 once.
    let listed: BTreeSet<(&str, &str)> = image::VALUE_FIELDS
        .iter()
        .chain(&image::LINK_FIELDS)
        .copied()
        .collect();
    assert_eq!(
        listed.len(),
        image::VALUE_FIELDS.len() + image::LINK_FIELDS.len(),
        "a field is listed twice"
    );

    for seed in seeds() {
        let mut accepted: BTreeSet<(&str, &str)> = BTreeSet::new();
        let (mut changes, mut refused) = (0usize, 0usize);
        for (n, &bodies) in COVERAGE_BODIES.iter().enumerate() {
            let rate = scenes::DEFAULT_RATES_HZ[n % 2];
            let mut scene = StateScene::new(seed.wrapping_add(n as u64), bodies, rate);
            for _ in 0..COVERAGE_TICKS {
                scene.inputs();
                scenes::plain_step(&mut scene.world);
            }
            // Commands that wait for the next tick are state too.
            scene.inputs();
            let original = scenes::image_of(&scene.world);
            let hash = scenes::hash_of(&scene.world);
            assert_eq!(
                image::independent_hash(&original),
                Ok(hash),
                "state_hash() is not FNV-1a over sections 2 to 10 of the image; seed {seed:#x}"
            );

            let schema = phys_world::image_schema();
            let named: BTreeSet<(&str, &str)> = schema
                .iter()
                .flat_map(|section| section.parts.iter())
                .flat_map(|part| part.fields.iter().map(move |field| (part.name, field.name)))
                .collect();
            for field in &listed {
                assert!(
                    named.contains(field),
                    "the schema lacks {}.{} of SNAPSHOT.md section 4",
                    field.0,
                    field.1
                );
            }
            let fields = image::walk(&original, schema).unwrap_or_else(|why| {
                panic!("the schema does not describe the image, seed {seed:#x}: {why}")
            });

            for field in &fields {
                let mut changed = original.clone();
                if !image::mutate(&mut changed, field) {
                    continue;
                }
                changes += 1;
                let what = format!("{}.{} of record {}", field.part, field.name, field.record);
                match World::read_image(&changed, &scene.assets, &scene.caps) {
                    Err(_) => refused += 1,
                    Ok(world) => {
                        assert_ne!(
                            scenes::hash_of(&world),
                            hash,
                            "{what} was changed in the image and the loaded world has the old hash: the field is \
                             not restored or not hashed; seed {seed:#x}"
                        );
                        assert!(
                            scenes::image_of(&world) == changed,
                            "{what}: the loader did not keep the bytes it read; seed {seed:#x}"
                        );
                        accepted.insert((field.part, field.name));
                    }
                }
            }
        }
        println!(
            "AT-03-08 coverage: seed {seed:#x}: {changes} one-field changes, {refused} refused by the loader, {} accepted",
            changes - refused
        );
        for field in image::VALUE_FIELDS {
            assert!(
                accepted.contains(&field),
                "no change of {}.{} was accepted by the loader in any of the worlds; seed {seed:#x}",
                field.0,
                field.1
            );
        }
    }
}

// ---- AT-03-12 ----------------------------------------------------------------------------

const NON_FINITE: [(&str, f32); 3] = [
    ("NaN", f32::NAN),
    ("+infinity", f32::INFINITY),
    ("-infinity", f32::NEG_INFINITY),
];

/// One float of an argument of type `T`, by name, with the way to set it.
type Poke<T> = (String, Box<dyn Fn(&mut T, f32)>);

fn scalar<T: 'static>(name: &str, set: fn(&mut T, f32)) -> Vec<Poke<T>> {
    vec![(name.to_string(), Box::new(set))]
}

fn vector<T: 'static>(name: &str, get: fn(&mut T) -> &mut Vec3) -> Vec<Poke<T>> {
    vec![
        (
            format!("{name}.x"),
            Box::new(move |t: &mut T, v: f32| get(t).x = v),
        ),
        (
            format!("{name}.y"),
            Box::new(move |t: &mut T, v: f32| get(t).y = v),
        ),
        (
            format!("{name}.z"),
            Box::new(move |t: &mut T, v: f32| get(t).z = v),
        ),
    ]
}

fn rotation<T: 'static>(name: &str, get: fn(&mut T) -> &mut Quat) -> Vec<Poke<T>> {
    vec![
        (
            format!("{name}.x"),
            Box::new(move |t: &mut T, v: f32| get(t).x = v),
        ),
        (
            format!("{name}.y"),
            Box::new(move |t: &mut T, v: f32| get(t).y = v),
        ),
        (
            format!("{name}.z"),
            Box::new(move |t: &mut T, v: f32| get(t).z = v),
        ),
        (
            format!("{name}.w"),
            Box::new(move |t: &mut T, v: f32| get(t).w = v),
        ),
    ]
}

/// The call must fail with `InvalidArgument` and leave the hash and every byte of the
/// image as they were.
fn refused(world: &mut World, what: &str, call: &dyn Fn(&mut World) -> Result<(), PhysError>) {
    let (hash, bytes) = (scenes::hash_of(world), scenes::image_of(world));
    assert_eq!(
        call(world),
        Err(PhysError::InvalidArgument),
        "{what}: not refused as an invalid argument"
    );
    assert_eq!(
        scenes::hash_of(world),
        hash,
        "{what}: refused, and the hash changed"
    );
    assert!(
        scenes::image_of(world) == bytes,
        "{what}: refused, and the state changed"
    );
}

/// Every float of the argument in turn as NaN, +infinity and -infinity; then the values
/// that are out of range; then the valid argument, which must be taken (a call that
/// refuses everything would pass the rest). Returns the number of refusals checked.
fn check_call<T: Clone>(
    world: &mut World,
    name: &str,
    good: &T,
    pokes: &[Poke<T>],
    out_of_range: &[(&str, T)],
    call: &dyn Fn(&mut World, &T) -> Result<(), PhysError>,
) -> usize {
    let mut count = 0;
    for (field, poke) in pokes {
        for (label, bad) in NON_FINITE {
            let mut argument = good.clone();
            poke(&mut argument, bad);
            refused(world, &format!("{name} with {field} = {label}"), &|w| {
                call(w, &argument)
            });
            count += 1;
        }
    }
    for (label, argument) in out_of_range {
        refused(world, &format!("{name} with {label}"), &|w| {
            call(w, argument)
        });
        count += 1;
    }
    assert_eq!(call(world, good), Ok(()), "{name} refuses valid arguments");
    count
}

#[derive(Clone, Copy)]
struct Pair {
    a: Vec3,
    b: Vec3,
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

const ZERO_QUAT: Quat = Quat {
    x: 0.0,
    y: 0.0,
    z: 0.0,
    w: 0.0,
};
/// Twice the identity: its length is not 1 within 1e-3 (ARCHITECTURE.md section 6).
const LONG_QUAT: Quat = Quat {
    x: 0.0,
    y: 0.0,
    z: 0.0,
    w: 2.0,
};

fn good_body() -> BodyDesc {
    BodyDesc {
        body_type: BodyType::Dynamic,
        position: v(1.0, 2.0, 3.0),
        rotation: Quat {
            x: 0.5,
            y: 0.5,
            z: 0.5,
            w: 0.5,
        },
        linear_velocity: v(0.5, -1.0, 2.0),
        angular_velocity: v(1.0, 0.25, -0.5),
        gravity_scale: 0.5,
        linear_damping: 0.125,
        angular_damping: 0.25,
        ..BodyDesc::default()
    }
}

fn good_shape() -> ShapeDesc {
    // Every field that Phase 3 has is set; a later phase's fields keep their defaults.
    let mut desc = scenes::default_shape();
    desc.kind = ShapeKind::Sphere { radius: 0.5 };
    desc.local_position = v(0.125, 0.0, -0.25);
    desc.local_rotation = Quat {
        x: 0.5,
        y: -0.5,
        z: 0.5,
        w: 0.5,
    };
    desc.density = 1000.0;
    desc.material = scenes::material(0.75, 0.5, 0.25);
    desc
}

/// The sizes of every shape kind, each float in turn non-finite, negative and zero. A
/// capsule's half height may be zero (that is a sphere), so only its other values are
/// tried there.
fn bad_shape_kinds() -> Vec<(String, ShapeKind)> {
    let mut out = Vec::new();
    let mut values: Vec<(&str, f32)> = NON_FINITE.to_vec();
    values.extend([("a negative number", -1.0), ("zero", 0.0)]);
    for (label, bad) in values {
        out.push((
            format!("a sphere's radius = {label}"),
            ShapeKind::Sphere { radius: bad },
        ));
        for axis in 0..3 {
            let mut half = [0.5f32, 0.25, 0.125];
            half[axis] = bad;
            let half_extents = v(half[0], half[1], half[2]);
            out.push((
                format!("a box's half extent {axis} = {label}"),
                ShapeKind::Box { half_extents },
            ));
        }
        out.push((
            format!("a capsule's radius = {label}"),
            ShapeKind::Capsule {
                half_height: 0.5,
                radius: bad,
            },
        ));
        if bad != 0.0 {
            out.push((
                format!("a capsule's half height = {label}"),
                ShapeKind::Capsule {
                    half_height: bad,
                    radius: 0.25,
                },
            ));
        }
    }
    out
}

fn bad_materials() -> Vec<(&'static str, Material)> {
    vec![
        (
            "negative static friction",
            scenes::material(-0.25, 0.0, 0.25),
        ),
        (
            "negative kinetic friction",
            scenes::material(0.75, -0.25, 0.25),
        ),
        (
            "kinetic friction above static friction",
            scenes::material(0.5, 0.75, 0.25),
        ),
    ]
}

// Catches: a NaN or an infinity stored silently, a setter that validates after it has
// written, a zero or a long quaternion normalised into something, a mass that is not
// positive, friction that is negative or larger moving than at rest, and a call that
// refuses valid arguments too.
#[test]
fn at_03_12_bad_numbers_are_refused() {
    for seed in seeds() {
        for rate in scenes::DEFAULT_RATES_HZ {
            let mut scene = StateScene::new(seed, REFUSAL_BODIES, rate);
            for _ in 0..REFUSAL_TICKS {
                scene.inputs();
                scenes::plain_step(&mut scene.world);
            }
            let world = &mut scene.world;
            let body = world
                .create_body(&good_body())
                .expect("create_body with valid arguments");
            let shape = world
                .create_shape(body, &good_shape())
                .expect("create_shape with valid arguments");
            let mut count = 0;

            // create_body
            let mut pokes = vector::<BodyDesc>("position", |d| &mut d.position);
            pokes.extend(rotation::<BodyDesc>("rotation", |d| &mut d.rotation));
            pokes.extend(vector::<BodyDesc>("linear_velocity", |d| {
                &mut d.linear_velocity
            }));
            pokes.extend(vector::<BodyDesc>("angular_velocity", |d| {
                &mut d.angular_velocity
            }));
            pokes.extend(scalar::<BodyDesc>("gravity_scale", |d, x| {
                d.gravity_scale = x
            }));
            pokes.extend(scalar::<BodyDesc>("linear_damping", |d, x| {
                d.linear_damping = x
            }));
            pokes.extend(scalar::<BodyDesc>("angular_damping", |d, x| {
                d.angular_damping = x
            }));
            let out_of_range = [
                (
                    "a zero quaternion",
                    BodyDesc {
                        rotation: ZERO_QUAT,
                        ..good_body()
                    },
                ),
                (
                    "a quaternion of length 2",
                    BodyDesc {
                        rotation: LONG_QUAT,
                        ..good_body()
                    },
                ),
                (
                    "negative linear damping",
                    BodyDesc {
                        linear_damping: -1.0,
                        ..good_body()
                    },
                ),
                (
                    "negative angular damping",
                    BodyDesc {
                        angular_damping: -1.0,
                        ..good_body()
                    },
                ),
            ];
            count += check_call(
                world,
                "create_body",
                &good_body(),
                &pokes,
                &out_of_range,
                &|w, d| w.create_body(d).map(|_| ()),
            );

            // create_shape
            let mut pokes = vector::<ShapeDesc>("local_position", |d| &mut d.local_position);
            pokes.extend(rotation::<ShapeDesc>("local_rotation", |d| {
                &mut d.local_rotation
            }));
            pokes.extend(scalar::<ShapeDesc>("density", |d, x| d.density = x));
            pokes.extend(scalar::<ShapeDesc>("static_friction", |d, x| {
                d.material.static_friction = x
            }));
            pokes.extend(scalar::<ShapeDesc>("kinetic_friction", |d, x| {
                d.material.kinetic_friction = x
            }));
            pokes.extend(scalar::<ShapeDesc>("restitution", |d, x| {
                d.material.restitution = x
            }));
            let kinds = bad_shape_kinds();
            let mut out_of_range: Vec<(&str, ShapeDesc)> = kinds
                .iter()
                .map(|(label, kind)| {
                    (
                        label.as_str(),
                        ShapeDesc {
                            kind: *kind,
                            ..good_shape()
                        },
                    )
                })
                .collect();
            out_of_range.extend([
                (
                    "a zero quaternion",
                    ShapeDesc {
                        local_rotation: ZERO_QUAT,
                        ..good_shape()
                    },
                ),
                (
                    "a quaternion of length 2",
                    ShapeDesc {
                        local_rotation: LONG_QUAT,
                        ..good_shape()
                    },
                ),
                (
                    "negative density (negative mass)",
                    ShapeDesc {
                        density: -1000.0,
                        ..good_shape()
                    },
                ),
                (
                    "zero density (no mass)",
                    ShapeDesc {
                        density: 0.0,
                        ..good_shape()
                    },
                ),
            ]);
            for (label, material) in bad_materials() {
                out_of_range.push((
                    label,
                    ShapeDesc {
                        material,
                        ..good_shape()
                    },
                ));
            }
            count += check_call(
                world,
                "create_shape",
                &good_shape(),
                &pokes,
                &out_of_range,
                &|w, d| w.create_shape(body, d).map(|_| ()),
            );

            // set_body_state
            let state = world.body_state(body).expect("body_state");
            let mut pokes = vector::<BodyState>("position", |s| &mut s.position);
            pokes.extend(rotation::<BodyState>("rotation", |s| &mut s.rotation));
            pokes.extend(vector::<BodyState>("linear_velocity", |s| {
                &mut s.linear_velocity
            }));
            pokes.extend(vector::<BodyState>("angular_velocity", |s| {
                &mut s.angular_velocity
            }));
            let out_of_range = [
                (
                    "a zero quaternion",
                    BodyState {
                        rotation: ZERO_QUAT,
                        ..state
                    },
                ),
                (
                    "a quaternion of length 2",
                    BodyState {
                        rotation: LONG_QUAT,
                        ..state
                    },
                ),
            ];
            for mode in [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto] {
                count += check_call(
                    world,
                    "set_body_state",
                    &state,
                    &pokes,
                    &out_of_range,
                    &|w, s| w.set_body_state(body, s, mode),
                );
            }

            // apply_force, apply_impulse, apply_torque
            let push = Pair {
                a: v(1.0, 2.0, 3.0),
                b: v(0.5, 0.25, -0.5),
            };
            let mut pokes = vector::<Pair>("the vector", |p| &mut p.a);
            pokes.extend(vector::<Pair>("the point", |p| &mut p.b));
            count += check_call(world, "apply_force", &push, &pokes, &[], &|w, p| {
                w.apply_force(body, p.a, p.b)
            });
            count += check_call(world, "apply_impulse", &push, &pokes, &[], &|w, p| {
                w.apply_impulse(body, p.a, p.b)
            });
            count += check_call(world, "apply_torque", &push, &pokes[..3], &[], &|w, p| {
                w.apply_torque(body, p.a)
            });

            // set_gravity_scale, set_damping
            let numbers = Pair {
                a: v(0.5, 0.25, 0.0),
                b: v(0.0, 0.0, 0.0),
            };
            let pokes = scalar::<Pair>("the scale", |p, x| p.a.x = x);
            count += check_call(
                world,
                "set_gravity_scale",
                &numbers,
                &pokes,
                &[],
                &|w, p| w.set_gravity_scale(body, p.a.x),
            );
            let mut pokes = scalar::<Pair>("linear damping", |p, x| p.a.x = x);
            pokes.extend(scalar::<Pair>("angular damping", |p, x| p.a.y = x));
            let out_of_range = [
                (
                    "negative linear damping",
                    Pair {
                        a: v(-1.0, 0.25, 0.0),
                        ..numbers
                    },
                ),
                (
                    "negative angular damping",
                    Pair {
                        a: v(0.5, -1.0, 0.0),
                        ..numbers
                    },
                ),
            ];
            count += check_call(
                world,
                "set_damping",
                &numbers,
                &pokes,
                &out_of_range,
                &|w, p| w.set_damping(body, p.a.x, p.a.y),
            );

            // set_shape_material
            let material = scenes::material(0.75, 0.5, 0.25);
            let mut pokes = scalar::<Material>("static_friction", |m, x| m.static_friction = x);
            pokes.extend(scalar::<Material>("kinetic_friction", |m, x| {
                m.kinetic_friction = x
            }));
            pokes.extend(scalar::<Material>("restitution", |m, x| m.restitution = x));
            count += check_call(
                world,
                "set_shape_material",
                &material,
                &pokes,
                &bad_materials(),
                &|w, m| w.set_shape_material(shape, m),
            );

            // register_hull: one coordinate of one point in turn.
            let corners: Vec<Vec3> = (0..8)
                .map(|k| {
                    v(
                        (k & 1) as f32,
                        ((k >> 1) & 1) as f32,
                        ((k >> 2) & 1) as f32 * 0.5,
                    )
                })
                .collect();
            for (label, bad) in NON_FINITE {
                for axis in 0..3 {
                    let mut points = corners.clone();
                    match axis {
                        0 => points[5].x = bad,
                        1 => points[5].y = bad,
                        _ => points[5].z = bad,
                    }
                    refused(
                        world,
                        &format!("register_hull with coordinate {axis} of a point = {label}"),
                        &|w| w.register_hull(77, &points).map(|_| ()),
                    );
                    count += 1;
                }
            }
            world
                .register_hull(77, &corners)
                .expect("register_hull with valid points");

            // World::new: there is no world whose state could change.
            let config = scenes::config(
                scenes::tick_nanos(rate),
                None,
                [0.0, -9.81, 0.0],
                scene.caps,
            );
            let mut bad_configs: Vec<(String, WorldConfig)> = Vec::new();
            for (label, bad) in NON_FINITE {
                for (axis, gravity) in [v(bad, -9.81, 0.0), v(0.0, bad, 0.0), v(0.0, -9.81, bad)]
                    .into_iter()
                    .enumerate()
                {
                    bad_configs.push((
                        format!("gravity component {axis} = {label}"),
                        WorldConfig { gravity, ..config },
                    ));
                }
            }
            bad_configs.push((
                "a tick of 0 ns".into(),
                WorldConfig {
                    tick_nanos: 0,
                    ..config
                },
            ));
            bad_configs.push((
                "0 substeps".into(),
                WorldConfig {
                    substeps: 0,
                    ..config
                },
            ));
            for (label, bad) in &bad_configs {
                assert_eq!(
                    World::new(bad).err(),
                    Some(PhysError::InvalidArgument),
                    "World::new with {label}: not refused as an invalid argument"
                );
                count += 1;
            }
            assert!(
                World::new(&config).is_ok(),
                "World::new refuses a valid configuration"
            );

            println!(
                "AT-03-12: seed {seed:#x}, {rate} Hz: {count} bad calls refused, state and hash unchanged"
            );
        }
    }
}

// Catches: a loader that takes NaN or infinity; a step that carries on with a non-finite
// state; a poisoned world that still steps, takes commands or gives a hash (a NaN in the
// hash); a restore that does not bring the world back.
#[test]
fn at_03_12_non_finite_state_poisons_the_world() {
    const TAG: u64 = 0x0312_0BAD_F10A_7000;
    for seed in seeds() {
        for rate in scenes::DEFAULT_RATES_HZ {
            let mut scene = StateScene::new(seed, 8, rate);
            let desc = BodyDesc {
                body_type: BodyType::Dynamic,
                user_tag: TAG,
                ..BodyDesc::default()
            };
            let body = scene.world.create_body(&desc).expect("create_body");
            scene
                .world
                .create_shape(body, &good_shape())
                .expect("create_shape");
            for _ in 0..5 {
                scene.inputs();
                scenes::plain_step(&mut scene.world);
            }
            let sane = scenes::image_of(&scene.world);
            let fields = image::walk(&sane, phys_world::image_schema())
                .unwrap_or_else(|why| panic!("the schema does not describe the image: {why}"));
            let record = fields
                .iter()
                .find(|f| {
                    f.part == "bodies"
                        && f.name == "user_tag"
                        && image::read_u64(&sane, f.at) == TAG
                })
                .expect("the tagged body is not in the image")
                .record;
            let at = |name: &str| {
                fields
                    .iter()
                    .find(|f| f.part == "bodies" && f.record == record && f.name == name)
                    .unwrap_or_else(|| panic!("no field bodies.{name}"))
                    .at
            };

            // The loader refuses what is not finite (NETCODE.md 6, "Every float is finite").
            for (label, bad) in NON_FINITE {
                let mut bytes = sane.clone();
                image::write_f32(&mut bytes, at("linear_velocity"), bad);
                let loaded = World::read_image(&bytes, &scene.assets, &scene.caps);
                assert!(
                    matches!(loaded, Err(PhysError::BadImage { .. })),
                    "an image with a velocity of {label} was not refused as a bad image; seed {seed:#x}"
                );
            }

            // A huge and finite state is not the loader's to judge. The body is at the
            // largest f32 and moves outward at the largest f32, so the first substep's
            // position is past the largest f32 whatever the step is.
            let mut bytes = sane.clone();
            image::write_f32(&mut bytes, at("position"), f32::MAX);
            image::write_f32(&mut bytes, at("linear_velocity"), f32::MAX);
            let mut world = World::read_image(&bytes, &scene.assets, &scene.caps)
                .unwrap_or_else(|e| panic!("an image with a huge and finite velocity was refused with {e:?}; seed {seed:#x}"));
            let loaded_hash = scenes::hash_of(&world);
            let mut snapshot = RollbackSnapshot::new();
            world
                .save_rollback(&mut snapshot)
                .expect("save_rollback of a healthy world");

            assert_eq!(
                world.step().err(),
                Some(PhysError::NonFinite),
                "the step after the huge velocity; seed {seed:#x}"
            );
            assert_eq!(
                world.step().err(),
                Some(PhysError::WorldPoisoned),
                "a poisoned world stepped again"
            );
            assert_eq!(
                world.state_hash(),
                Err(PhysError::WorldPoisoned),
                "a poisoned world gave a hash"
            );
            assert_eq!(
                world.set_gravity_scale(body, 1.0),
                Err(PhysError::WorldPoisoned),
                "a poisoned world took a setter"
            );
            assert_eq!(
                world.create_body(&BodyDesc::default()).err(),
                Some(PhysError::WorldPoisoned),
                "a poisoned world took a create call"
            );

            world
                .restore_rollback(&snapshot)
                .expect("a poisoned world refuses the restore");
            assert_eq!(
                world.state_hash(),
                Ok(loaded_hash),
                "after the restore the hash is not the saved one"
            );
            // Restored means usable: the same state steps into the same wall, and the
            // error is NonFinite again, not WorldPoisoned.
            assert_eq!(
                world.step().err(),
                Some(PhysError::NonFinite),
                "after the restore the world is still poisoned"
            );
        }
    }
}
```

### acceptance/tests/support/p03.rs

````
//! Helpers and oracles of the Phase 3 acceptance tests (`docs/spec/ACCEPTANCE.md`
//! section 1). A test file includes this file once:
//!
//! ```text
//! #[path = "support/p03.rs"]
//! mod p03;
//! ```
//!
//! **Oracles** (`num`, `trig`, `mass`, `rigid`, `push`, `host`) are written from the
//! mathematics and import nothing from the engine. **Helpers** (`image`, `scenes`) build worlds through
//! the engine's public API and read the bytes it wrote; they compute no expected value.
//!
//! Each test binary uses only part of this folder, so unused items are allowed here.

#[allow(dead_code)]
#[path = "p03_host.rs"]
pub mod host;
#[allow(dead_code)]
#[path = "p03_image.rs"]
pub mod image;
#[allow(dead_code)]
#[path = "p03_mass.rs"]
pub mod mass;
#[allow(dead_code)]
#[path = "p03_num.rs"]
pub mod num;
#[allow(dead_code)]
#[path = "p03_push.rs"]
pub mod push;
#[allow(dead_code)]
#[path = "p03_rigid.rs"]
pub mod rigid;
#[allow(dead_code)]
#[path = "p03_rng.rs"]
pub mod rng;
#[allow(dead_code)]
#[path = "p03_scenes.rs"]
pub mod scenes;
#[allow(dead_code)]
#[path = "p03_trig.rs"]
pub mod trig;
````

### acceptance/tests/support/p03_host.rs

```
//! The host loops of `docs/spec/ACCEPTANCE.md` KT-3 part A, the test's own accumulator,
//! and a model of bodies in free flight for AT-03-07's negative check. Nothing here comes
//! from the engine.

use super::num::fnv1a;
use super::rng::Rng;

/// KT-3 part A: "tick = 16,666,667 ns".
pub const TICK_NANOS: u64 = 16_666_667;
/// KT-3 part A: "at most 4 per frame".
pub const MAX_TICKS_PER_FRAME: u32 = 4;
/// AT-03-07 and KT-3 part A: "run to tick 600".
pub const LAST_TICK: u64 = 600;

/// The four host loops of KT-3 part A. The fifth run "just steps 600 times".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostLoop {
    /// Frames of 1/30 s.
    Hz30,
    /// Frames of 1/60 s.
    Hz60,
    /// Frames of 1/144 s.
    Hz144,
    /// "frame length in ms = 2 + (x mod 49), x from x' = (1103515245 x + 12345) mod 2^31,
    /// start 12345, plus one 250 ms frame at frame 100".
    Irregular,
}

pub const HOST_LOOPS: [HostLoop; 4] = [
    HostLoop::Hz30,
    HostLoop::Hz60,
    HostLoop::Hz144,
    HostLoop::Irregular,
];

/// Frame lengths in whole nanoseconds, one after another, without end.
pub struct Frames {
    kind: HostLoop,
    index: u64,
    x: u64,
}

pub fn frames(kind: HostLoop) -> Frames {
    Frames {
        kind,
        index: 0,
        x: 12345,
    }
}

impl Iterator for Frames {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let index = self.index;
        self.index += 1;
        Some(match self.kind {
            HostLoop::Hz30 => 33_333_333,
            HostLoop::Hz60 => 16_666_667,
            HostLoop::Hz144 => 6_944_444,
            // The long frame is extra: it takes no number from the sequence.
            HostLoop::Irregular if index == 100 => 250_000_000,
            HostLoop::Irregular => {
                self.x = (1_103_515_245 * self.x + 12_345) % (1 << 31);
                (2 + self.x % 49) * 1_000_000
            }
        })
    }
}

/// The rule of KT-3 part A, written here from its text: "adds frame time in whole
/// nanoseconds, runs whole ticks, at most 4 per frame, and drops the rest of a backlog".
#[derive(Clone, Copy, Debug, Default)]
pub struct OwnAccumulator {
    nanos: u64,
}

impl OwnAccumulator {
    /// Returns the ticks to run now and the whole ticks dropped.
    pub fn advance(&mut self, frame_nanos: u64) -> (u32, u64) {
        self.nanos += frame_nanos;
        let owed = self.nanos / TICK_NANOS;
        self.nanos -= owed * TICK_NANOS;
        let run = owed.min(u64::from(MAX_TICKS_PER_FRAME));
        (run as u32, owed - run)
    }
}

/// The pass rule of AT-03-07: every hash of a run is the hash the plain run has at the
/// same tick number, and the run reaches the last tick. `plain[k]` is the hash at tick
/// `k`; `run` holds `(tick number, hash)` in the order the ticks were stepped.
pub fn loops_agree(plain: &[u64], run: &[(u64, u64)]) -> Result<(), String> {
    let mut expected_tick = 1;
    for &(tick, hash) in run {
        if tick != expected_tick {
            return Err(format!("tick {tick} follows tick {}", expected_tick - 1));
        }
        expected_tick += 1;
        if plain.get(tick as usize) != Some(&hash) {
            return Err(format!(
                "the hash at tick {tick} differs from the plain run's"
            ));
        }
    }
    if expected_tick as usize != plain.len() {
        return Err(format!(
            "the run ends at tick {}, the plain run at {}",
            expected_tick - 1,
            plain.len() - 1
        ));
    }
    Ok(())
}

/// Points in free flight under gravity with a scripted force that depends on the step
/// number alone, in `f32`. A model for the negative check, not a copy of any engine.
pub struct FlightModel {
    seed: u64,
    steps: u64,
    position: Vec<[f32; 3]>,
    velocity: Vec<[f32; 3]>,
}

impl FlightModel {
    pub fn new(seed: u64, bodies: usize) -> FlightModel {
        let mut rng = Rng::new(seed, 0x0307_0002);
        let mut triple = |size: f64| {
            let v = rng.unit_vec();
            [
                (v[0] * size) as f32,
                (v[1] * size) as f32,
                (v[2] * size) as f32,
            ]
        };
        let position = (0..bodies).map(|_| triple(20.0)).collect();
        let velocity = (0..bodies).map(|_| triple(5.0)).collect();
        FlightModel {
            seed,
            steps: 0,
            position,
            velocity,
        }
    }

    /// One step of `dt` seconds: a kick, then a drift (`MATH.md` 3.2).
    pub fn step(&mut self, dt: f32) {
        let mut rng = Rng::new(self.seed, 0x0307_2000_0000 + self.steps);
        let pushed = rng.int(0, self.position.len() as i64 - 1) as usize;
        let push = rng.unit_vec();
        for (i, (x, v)) in self.position.iter_mut().zip(&mut self.velocity).enumerate() {
            for k in 0..3 {
                let mut a = if k == 1 { -9.81f32 } else { 0.0 };
                if i == pushed {
                    a += 50.0 * push[k] as f32;
                }
                v[k] += dt * a;
                x[k] += dt * v[k];
            }
        }
        self.steps += 1;
    }

    pub fn steps(&self) -> u64 {
        self.steps
    }

    pub fn hash(&self) -> u64 {
        let mut bytes = Vec::with_capacity(8 + 24 * self.position.len());
        bytes.extend_from_slice(&self.steps.to_le_bytes());
        for triple in self.position.iter().chain(&self.velocity) {
            for value in triple {
                bytes.extend_from_slice(&value.to_bits().to_le_bytes());
            }
        }
        fnv1a(&bytes)
    }
}

/// The model stepped `LAST_TICK` times with the fixed tick: hashes at step 0 to 600.
pub fn model_plain(seed: u64, bodies: usize) -> Vec<u64> {
    let mut model = FlightModel::new(seed, bodies);
    let dt = (TICK_NANOS as f64 / 1.0e9) as f32;
    let mut hashes = vec![model.hash()];
    for _ in 0..LAST_TICK {
        model.step(dt);
        hashes.push(model.hash());
    }
    hashes
}

/// The reference model: a host loop that runs whole fixed ticks through the accumulator.
pub fn model_fixed(seed: u64, bodies: usize, kind: HostLoop) -> Vec<(u64, u64)> {
    let mut model = FlightModel::new(seed, bodies);
    let dt = (TICK_NANOS as f64 / 1.0e9) as f32;
    let mut accumulator = OwnAccumulator::default();
    let mut run = Vec::new();
    for frame in frames(kind) {
        let (ticks, _) = accumulator.advance(frame);
        for _ in 0..ticks {
            if model.steps() < LAST_TICK {
                model.step(dt);
                run.push((model.steps(), model.hash()));
            }
        }
        if model.steps() >= LAST_TICK {
            break;
        }
    }
    run
}

/// The wrong model of AT-03-07's negative check: one step per frame, with the frame's
/// length as `dt`.
pub fn model_variable(seed: u64, bodies: usize, kind: HostLoop) -> Vec<(u64, u64)> {
    let mut model = FlightModel::new(seed, bodies);
    let mut run = Vec::new();
    for frame in frames(kind) {
        model.step((frame as f64 / 1.0e9) as f32);
        run.push((model.steps(), model.hash()));
        if model.steps() >= LAST_TICK {
            break;
        }
    }
    run
}
```

### acceptance/tests/support/p03_image.rs

```
//! A reader of the portable image, written from `docs/spec/SNAPSHOT.md` and not from the
//! engine: the frame (section 2 of that document), a walk over the records with the
//! engine's schema (section 3), and the one-field changes of AT-03-08 and AT-03-12.
//!
//! This is a helper, not an oracle: it computes no physical value. The hash it gives is
//! the FNV-1a of `p03_num.rs` over bytes the engine wrote.

use super::num::fnv1a;
use phys_world::{FieldKind, SectionSchema};

pub const HEADER_LEN: usize = 304;
pub const MAGIC: [u8; 8] = *b"PHYSIMG\0";
pub const END_MAGIC: [u8; 8] = *b"PHYSEND\0";
pub const SECTIONS: usize = 11;

pub fn read_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

pub fn read_u64(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}

pub fn read_f32(bytes: &[u8], at: usize) -> f32 {
    f32::from_bits(read_u32(bytes, at))
}

pub fn write_u32(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

pub fn write_u64(bytes: &mut [u8], at: usize, value: u64) {
    bytes[at..at + 8].copy_from_slice(&value.to_le_bytes());
}

pub fn write_f32(bytes: &mut [u8], at: usize, value: f32) {
    write_u32(bytes, at, value.to_bits());
}

/// Offset and length of sections 1 to 11 (index 0 is section 1).
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub sections: [(usize, usize); SECTIONS],
}

/// Checks the frame of `SNAPSHOT.md` section 2 and returns where the sections are.
pub fn parse_frame(bytes: &[u8]) -> Result<Frame, String> {
    if bytes.len() < HEADER_LEN + 16 {
        return Err(format!(
            "{} bytes is shorter than a header and an end marker",
            bytes.len()
        ));
    }
    if bytes[0..8] != MAGIC {
        return Err("the magic is wrong".into());
    }
    if read_u32(bytes, 8) != 1 {
        return Err(format!(
            "image format version {}, expected 1",
            read_u32(bytes, 8)
        ));
    }
    if read_u32(bytes, 20) != 0 || read_u32(bytes, 36) != 0 {
        return Err("flags or reserved word not zero".into());
    }
    if read_u64(bytes, 24) != bytes.len() as u64 {
        return Err(format!(
            "total length says {}, the image has {} bytes",
            read_u64(bytes, 24),
            bytes.len()
        ));
    }
    if read_u32(bytes, 32) != SECTIONS as u32 {
        return Err(format!(
            "{} sections, expected {SECTIONS}",
            read_u32(bytes, 32)
        ));
    }
    let mut sections = [(0usize, 0usize); SECTIONS];
    let mut next = 0u64;
    for (i, slot) in sections.iter_mut().enumerate() {
        let entry = 40 + 24 * i;
        let (number, reserved) = (read_u32(bytes, entry), read_u32(bytes, entry + 4));
        let (offset, length) = (read_u64(bytes, entry + 8), read_u64(bytes, entry + 16));
        if number != i as u32 + 1 || reserved != 0 {
            return Err(format!("section table entry {i} names section {number}"));
        }
        if offset != next || offset + length > bytes.len() as u64 {
            return Err(format!(
                "section {number} at {offset} with length {length} does not follow the one before"
            ));
        }
        next = offset + length;
        *slot = (offset as usize, length as usize);
    }
    if sections[0] != (0, HEADER_LEN) {
        return Err(format!("the header section is {:?}", sections[0]));
    }
    let (end, end_len) = sections[SECTIONS - 1];
    if end_len != 16 || end + 16 != bytes.len() || bytes[end..end + 8] != END_MAGIC {
        return Err("the end marker is wrong".into());
    }
    if read_u64(bytes, end + 8) != bytes.len() as u64 {
        return Err("the end marker's length is wrong".into());
    }
    Ok(Frame { sections })
}

/// The bytes the state hash runs over: sections 2 to 10.
pub fn state_bytes<'a>(bytes: &'a [u8], frame: &Frame) -> &'a [u8] {
    let start = frame.sections[1].0;
    let (last, last_len) = frame.sections[9];
    &bytes[start..last + last_len]
}

/// FNV-1a over sections 2 to 10: what `state_hash()` must be (`DETERMINISM.md` 5).
pub fn independent_hash(bytes: &[u8]) -> Result<u64, String> {
    let frame = parse_frame(bytes)?;
    Ok(fnv1a(state_bytes(bytes, &frame)))
}

pub fn kind_len(kind: FieldKind) -> usize {
    match kind {
        FieldKind::U32 | FieldKind::F32 => 4,
        FieldKind::U64 => 8,
        FieldKind::Vec3 => 12,
        FieldKind::Quat => 16,
    }
}

/// One field of one record of an image.
#[derive(Clone, Copy, Debug)]
pub struct FieldAt {
    pub section: u32,
    pub part: &'static str,
    pub record: usize,
    pub name: &'static str,
    pub kind: FieldKind,
    /// Byte offset in the image.
    pub at: usize,
}

/// Walks sections 2 to 10 with the schema and lists every field of every record. It is an
/// error if the schema does not cover the sections exactly: sections 2 to 10 in order; the
/// parts of a section end where the section ends; the fields of a part start at 0, follow
/// each other with no gap and end at the record length; a part with no fields has record
/// length 0 and count 0 (`SNAPSHOT.md` section 3).
pub fn walk(bytes: &[u8], schema: &[SectionSchema]) -> Result<Vec<FieldAt>, String> {
    let frame = parse_frame(bytes)?;
    if schema.len() != 9 {
        return Err(format!(
            "the schema has {} sections, expected 9 (sections 2 to 10)",
            schema.len()
        ));
    }
    let mut out = Vec::new();
    for (i, section) in schema.iter().enumerate() {
        if section.id != i as u32 + 2 {
            return Err(format!(
                "schema entry {i} is section {}, expected {}",
                section.id,
                i + 2
            ));
        }
        let (start, length) = frame.sections[i + 1];
        let mut at = start;
        for part in section.parts {
            let mut fields: Vec<_> = part.fields.to_vec();
            fields.sort_by_key(|f| f.offset);
            let mut covered = 0usize;
            for f in &fields {
                if f.offset as usize != covered {
                    return Err(format!(
                        "{}.{}: field {} at {} leaves a gap or overlaps",
                        section.name, part.name, f.name, f.offset
                    ));
                }
                covered += kind_len(f.kind);
            }
            if covered != part.record_len as usize {
                return Err(format!(
                    "{}.{}: fields cover {covered} bytes of a {} byte record",
                    section.name, part.name, part.record_len
                ));
            }
            let count = if part.counted {
                if at + 4 > start + length {
                    return Err(format!(
                        "{}.{}: no room for the count",
                        section.name, part.name
                    ));
                }
                let count = read_u32(bytes, at) as usize;
                at += 4;
                count
            } else {
                1
            };
            if fields.is_empty() && count != 0 {
                return Err(format!(
                    "{}.{}: {count} records of a part that has no fields",
                    section.name, part.name
                ));
            }
            if at + count * part.record_len as usize > start + length {
                return Err(format!(
                    "{}.{}: {count} records run past the section",
                    section.name, part.name
                ));
            }
            for record in 0..count {
                for f in &fields {
                    out.push(FieldAt {
                        section: section.id,
                        part: part.name,
                        record,
                        name: f.name,
                        kind: f.kind,
                        at: at + f.offset as usize,
                    });
                }
                at += part.record_len as usize;
            }
        }
        if at != start + length {
            return Err(format!(
                "section {} ({}): the schema ends at {at}, the section at {}",
                section.id,
                section.name,
                start + length
            ));
        }
    }
    Ok(out)
}

/// Changes one field to another value that is valid on its own where one exists
/// (`SNAPSHOT.md` section 5, check 4). Returns false if this record holds a value for
/// which the rule has no other valid value (a kinetic friction of zero cannot go lower).
///
/// The rules, by kind and name:
/// - `F32`: `kinetic_friction` is halved (it must stay at or below the static value);
///   `restitution` moves by 0.25 inside `[0, 1]`; any other becomes `1.5 x + 0.25`, which
///   keeps a value that must not be negative from becoming negative.
/// - `Vec3`: `size` is multiplied by 1.5 (unused components stay zero); any other gets
///   `(0.125, 0.25, 0.5)` added.
/// - `Quat`: the conjugate, which has the same length to the last bit; the identity
///   becomes a half turn about X.
/// - `U32`: `flags` has its "enabled" bit flipped; any other gets 1 added.
/// - `U64`: 1 is added.
pub fn mutate(bytes: &mut [u8], field: &FieldAt) -> bool {
    let at = field.at;
    match field.kind {
        FieldKind::F32 => {
            let x = read_f32(bytes, at);
            let y = match field.name {
                "kinetic_friction" => x * 0.5,
                "restitution" => {
                    if x < 0.5 {
                        x + 0.25
                    } else {
                        x - 0.25
                    }
                }
                _ => 1.5 * x + 0.25,
            };
            write_f32(bytes, at, y);
            y.to_bits() != x.to_bits()
        }
        FieldKind::Vec3 => {
            let mut changed = false;
            for (i, add) in [0.125f32, 0.25, 0.5].into_iter().enumerate() {
                let x = read_f32(bytes, at + 4 * i);
                let y = if field.name == "size" {
                    x * 1.5
                } else {
                    x + add
                };
                write_f32(bytes, at + 4 * i, y);
                changed |= y.to_bits() != x.to_bits();
            }
            changed
        }
        FieldKind::Quat => {
            let q: Vec<f32> = (0..4).map(|i| read_f32(bytes, at + 4 * i)).collect();
            let new = if q[0] == 0.0 && q[1] == 0.0 && q[2] == 0.0 {
                [1.0, 0.0, 0.0, 0.0]
            } else {
                [-q[0], -q[1], -q[2], q[3]]
            };
            for (i, v) in new.into_iter().enumerate() {
                write_f32(bytes, at + 4 * i, v);
            }
            true
        }
        FieldKind::U32 => {
            let x = read_u32(bytes, at);
            write_u32(
                bytes,
                at,
                if field.name == "flags" {
                    x ^ 4
                } else {
                    x.wrapping_add(1)
                },
            );
            true
        }
        FieldKind::U64 => {
            write_u64(bytes, at, read_u64(bytes, at).wrapping_add(1));
            true
        }
    }
}

/// The fields of `SNAPSHOT.md` section 4 that can hold another valid value on their own:
/// `(part, field)`. For each of them at least one change must be accepted by the loader.
/// Every other field is a link, a count-like value or an asset reference; a change to one
/// of those may be refused.
pub const VALUE_FIELDS: [(&str, &str); 28] = [
    ("world", "tick"),
    ("world", "tick_nanos"),
    ("world", "substeps"),
    ("world", "gravity"),
    ("bodies", "generation"),
    ("bodies", "flags"),
    ("bodies", "user_tag"),
    ("bodies", "position"),
    ("bodies", "orientation"),
    ("bodies", "linear_velocity"),
    ("bodies", "angular_velocity"),
    ("bodies", "force"),
    ("bodies", "torque"),
    ("bodies", "inverse_mass"),
    ("bodies", "inverse_inertia"),
    ("bodies", "principal_rotation"),
    ("bodies", "center_of_mass"),
    ("bodies", "gravity_scale"),
    ("bodies", "linear_damping"),
    ("bodies", "angular_damping"),
    ("shapes", "generation"),
    ("shapes", "size"),
    ("shapes", "local_position"),
    ("shapes", "local_rotation"),
    ("shapes", "density"),
    ("shapes", "static_friction"),
    ("shapes", "kinetic_friction"),
    ("shapes", "restitution"),
];

/// The other fields of `SNAPSHOT.md` section 4. With `VALUE_FIELDS` this is every field
/// of image format version 1, so a schema that lacks one of them fails AT-03-08.
pub const LINK_FIELDS: [(&str, &str); 13] = [
    ("assets", "id"),
    ("assets", "content_hash"),
    ("assets", "kind"),
    ("bodies", "in_use"),
    ("bodies", "first_shape"),
    ("body_free", "slot"),
    ("shapes", "in_use"),
    ("shapes", "kind"),
    ("shapes", "asset_slot"),
    ("shapes", "body"),
    ("shapes", "next_shape"),
    ("shape_free", "slot"),
    ("joint_free", "slot"),
];
```

### acceptance/tests/support/p03_mass.rs

```
//! Oracles for mass properties (AT-03-02; also the bodies of AT-03-04, 05, 06, 11).
//! Nothing here comes from the engine.
//!
//! Two oracles that share no formula:
//! 1. **Exact integration in `f64`.** Sphere and box: textbook closed forms. Capsule: the
//!    closed form of `docs/spec/MATH.md` 4.2, checked here against a slice integration
//!    that uses only the capsule's outline. Convex hull: the hull is found by brute force
//!    (every triple of points is a face if all other points lie on one side), then signed
//!    tetrahedra are summed (M. Eberly, "Polyhedral Mass Properties (Revisited)", 2002,
//!    gives the monomial integrals over a tetrahedron). Compound: the parts added with the
//!    parallel-axis rule (`MATH.md` 4.4).
//! 2. **Point sampling.** One million seeded points on a jittered grid in boxes around the
//!    parts; mass, centre and second moments are plain sums over the points that fall
//!    inside. No closed form, no tetrahedra, no parallel-axis rule.

use super::num::*;
use super::rng::{Draw, Rng};

/// A shape in its own frame. Every number is the exact `f64` of an `f32`, so the engine
/// can be given the same input bits.
#[derive(Clone, Debug)]
pub enum Geom {
    Sphere {
        radius: f64,
    },
    Box {
        half: V3,
    },
    /// Along Y; the cylinder part is `2 * half_height` long.
    Capsule {
        half_height: f64,
        radius: f64,
    },
    Hull {
        points: Vec<V3>,
    },
}

/// A shape attached to a body: geometry, local pose and density.
#[derive(Clone, Debug)]
pub struct Part {
    pub geom: Geom,
    pub pos: V3,
    /// Unit length to `f32` accuracy; the oracle normalises it again in `f64`.
    pub rot: Q4,
    pub density: f64,
}

/// Mass, centre of mass and the inertia tensor about the centre, in one frame.
#[derive(Clone, Copy, Debug)]
pub struct Props {
    pub mass: f64,
    pub center: V3,
    pub inertia: M3,
}

/// What a pass rule looks at: the form the engine reports (`MATH.md` 2.4).
#[derive(Clone, Copy, Debug)]
pub struct Principal {
    pub mass: f64,
    pub center: V3,
    /// Ascending.
    pub moments: V3,
    /// Unit axes of the three moments, in the frame of `center`.
    pub axes: [V3; 3],
}

pub fn principal(p: &Props) -> Principal {
    let (moments, axes) = sym_eigen(p.inertia);
    Principal {
        mass: p.mass,
        center: p.center,
        moments,
        axes,
    }
}

const PI: f64 = std::f64::consts::PI;

pub fn sphere_props(radius: f64, density: f64) -> Props {
    let mass = density * 4.0 / 3.0 * PI * radius * radius * radius;
    let i = 0.4 * mass * radius * radius;
    Props {
        mass,
        center: [0.0; 3],
        inertia: mat_diag([i, i, i]),
    }
}

/// Full sides `a, b, c = 2 half`: `Ixx = m (b^2 + c^2) / 12`.
pub fn box_props(half: V3, density: f64) -> Props {
    let (a, b, c) = (2.0 * half[0], 2.0 * half[1], 2.0 * half[2]);
    let mass = density * a * b * c;
    let inertia = mat_diag([
        mass * (b * b + c * c) / 12.0,
        mass * (a * a + c * c) / 12.0,
        mass * (a * a + b * b) / 12.0,
    ]);
    Props {
        mass,
        center: [0.0; 3],
        inertia,
    }
}

/// The closed form of `MATH.md` 4.2.
pub fn capsule_props(half_height: f64, radius: f64, density: f64) -> Props {
    let (l, r) = (2.0 * half_height, radius);
    let mc = density * PI * r * r * l;
    let mh = density * 2.0 / 3.0 * PI * r * r * r;
    let iyy = mc * r * r / 2.0 + 2.0 * 0.4 * mh * r * r;
    let ixx = mc * (r * r / 4.0 + l * l / 12.0)
        + 2.0 * mh * (83.0 / 320.0 * r * r + (l / 2.0 + 3.0 * r / 8.0).powi(2));
    Props {
        mass: mc + 2.0 * mh,
        center: [0.0; 3],
        inertia: mat_diag([ixx, iyy, ixx]),
    }
}

/// The same capsule from its outline alone: thin discs along Y, midpoint rule. A disc of
/// radius `p` and thickness `dy` at height `y` has mass `density pi p^2 dy`, moment
/// `p^2 / 2` per unit mass about Y and `p^2 / 4 + y^2` about X.
pub fn capsule_props_by_slices(
    half_height: f64,
    radius: f64,
    density: f64,
    slices: usize,
) -> Props {
    let top = half_height + radius;
    let dy = 2.0 * top / slices as f64;
    let (mut mass, mut iyy, mut ixx) = (0.0, 0.0, 0.0);
    for k in 0..slices {
        let y = -top + (k as f64 + 0.5) * dy;
        let beyond = (y.abs() - half_height).max(0.0);
        let p2 = radius * radius - beyond * beyond;
        let dm = density * PI * p2 * dy;
        mass += dm;
        iyy += dm * p2 / 2.0;
        ixx += dm * (p2 / 4.0 + y * y);
    }
    Props {
        mass,
        center: [0.0; 3],
        inertia: mat_diag([ixx, iyy, ixx]),
    }
}

/// The faces of the convex hull of `points`, by brute force, each wound counter-clockwise
/// seen from outside. Panics if the points are not in general position (four hull points
/// in one plane): the test generators never make such a set, and a silent wrong hull
/// would be worse than a stop.
pub fn hull_triangles(points: &[V3]) -> Vec<[usize; 3]> {
    let n = points.len();
    assert!(n >= 4, "a hull needs at least four points");
    let mut extent: f64 = 0.0;
    for p in points {
        extent = extent.max(norm(sub(*p, points[0])));
    }
    let mut faces = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let (a, b, c) = (points[i], points[j], points[k]);
                let normal = cross(sub(b, a), sub(c, a));
                let eps = 1e-10 * norm(normal) * extent;
                let (mut above, mut below, mut on_plane) = (false, false, false);
                for (m, p) in points.iter().enumerate() {
                    if m == i || m == j || m == k {
                        continue;
                    }
                    let side = dot(sub(*p, a), normal);
                    if side > eps {
                        above = true;
                    } else if side < -eps {
                        below = true;
                    } else {
                        on_plane = true;
                    }
                    if above && below {
                        break;
                    }
                }
                if above && below {
                    continue;
                }
                assert!(
                    norm(normal) > 0.0 && !on_plane,
                    "oracle: hull points not in general position"
                );
                // All other points are on one side. Outward is away from them.
                faces.push(if above { [i, k, j] } else { [i, j, k] });
            }
        }
    }
    // A closed surface: every directed edge appears once, and its reverse once.
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for f in &faces {
        edges.extend([(f[0], f[1]), (f[1], f[2]), (f[2], f[0])]);
    }
    for &(u, v) in &edges {
        assert_eq!(
            edges.iter().filter(|&&e| e == (u, v)).count(),
            1,
            "oracle: hull is not a closed surface"
        );
        assert_eq!(
            edges.iter().filter(|&&e| e == (v, u)).count(),
            1,
            "oracle: hull is not a closed surface"
        );
    }
    faces
}

/// Mass properties of a closed triangle mesh by signed tetrahedra (`MATH.md` 4.3). The
/// tetrahedra start at the first vertex, not at the origin, so that a small mesh far from
/// the origin loses no digits. With `d = a . (b x c)` and `s = a + b + c`, the integrals
/// over the tetrahedron `(0, a, b, c)` are: volume `d / 6`; of `x`: `d s / 24`; of
/// `x x^T`: `d (s s^T + a a^T + b b^T + c c^T) / 120`.
pub fn mesh_props(points: &[V3], triangles: &[[usize; 3]], density: f64) -> Props {
    let origin = points[0];
    let mut volume = 0.0;
    let mut first = [0.0; 3];
    let mut second = [[0.0; 3]; 3];
    for t in triangles {
        let (a, b, c) = (
            sub(points[t[0]], origin),
            sub(points[t[1]], origin),
            sub(points[t[2]], origin),
        );
        let d = dot(a, cross(b, c));
        let s = add(add(a, b), c);
        volume += d / 6.0;
        first = add(first, scale(s, d / 24.0));
        for i in 0..3 {
            for j in 0..3 {
                second[i][j] += d / 120.0 * (s[i] * s[j] + a[i] * a[j] + b[i] * b[j] + c[i] * c[j]);
            }
        }
    }
    let mass = density * volume;
    let local_center = scale(first, 1.0 / volume);
    let trace = second[0][0] + second[1][1] + second[2][2];
    let mut about_origin = mat_scale(second, -density);
    for (i, row) in about_origin.iter_mut().enumerate() {
        row[i] += density * trace;
    }
    let inertia = mat_add(
        about_origin,
        mat_scale(point_inertia(mass, local_center), -1.0),
    );
    Props {
        mass,
        center: add(local_center, origin),
        inertia,
    }
}

pub fn hull_props(points: &[V3], density: f64) -> Props {
    mesh_props(points, &hull_triangles(points), density)
}

/// The part's properties in its own frame.
pub fn geom_props(geom: &Geom, density: f64) -> Props {
    match geom {
        Geom::Sphere { radius } => sphere_props(*radius, density),
        Geom::Box { half } => box_props(*half, density),
        Geom::Capsule {
            half_height,
            radius,
        } => capsule_props(*half_height, *radius, density),
        Geom::Hull { points } => hull_props(points, density),
    }
}

/// Oracle 1 for a body: every part turned into the body's frame and added with the
/// parallel-axis rule (`MATH.md` 4.4).
pub fn body_props(parts: &[Part]) -> Props {
    let mut mass = 0.0;
    let mut first = [0.0; 3];
    let mut placed = Vec::new();
    for part in parts {
        let local = geom_props(&part.geom, part.density);
        let r = qmat(qnormalize(part.rot));
        let center = add(part.pos, mat_vec(r, local.center));
        let inertia = mat_mul(mat_mul(r, local.inertia), mat_t(r));
        mass += local.mass;
        first = add(first, scale(center, local.mass));
        placed.push((local.mass, center, inertia));
    }
    let center = scale(first, 1.0 / mass);
    let mut inertia = [[0.0; 3]; 3];
    for (m, c, i) in placed {
        inertia = mat_add(inertia, mat_add(i, point_inertia(m, sub(c, center))));
    }
    Props {
        mass,
        center,
        inertia,
    }
}

/// The largest distance from `center` to any point of the body, to within the size of a
/// part (an upper bound). The scale for "relative" errors of a centre.
pub fn body_radius(parts: &[Part], center: V3) -> f64 {
    let mut radius: f64 = 0.0;
    for part in parts {
        let r = qmat(qnormalize(part.rot));
        let reach = match &part.geom {
            Geom::Sphere { radius } => *radius,
            Geom::Box { half } => norm(*half),
            Geom::Capsule {
                half_height,
                radius,
            } => half_height + radius,
            Geom::Hull { points } => {
                let mut far: f64 = 0.0;
                for p in points {
                    far = far.max(norm(sub(add(part.pos, mat_vec(r, *p)), center)));
                }
                radius = radius.max(far);
                continue;
            }
        };
        radius = radius.max(norm(sub(part.pos, center)) + reach);
    }
    radius
}

/// The number of sample points of oracle 2 (`docs/spec/ACCEPTANCE.md` AT-03-02).
pub const SAMPLE_POINTS: usize = 1_000_000;

/// Oracle 2: point sampling. Each part gets a box in a frame of its own (for a hull: the
/// principal frame of its vertices, so that the box is tight) and an `n x n x n` jittered
/// grid of points in it, at least `SAMPLE_POINTS` in all. A point counts if it is inside
/// the part. The point's `x` and `y` are drawn once per grid column and its `z` once per
/// cell; where the column's line is inside the part is found once per column.
pub fn sampled_props(parts: &[Part], seed: u64) -> Props {
    let mut rng = Rng::new(seed, 0x5A3D_11E5);
    let mut n = 1usize;
    while n * n * n * parts.len() < SAMPLE_POINTS {
        n += 1;
    }
    let mut mass = 0.0;
    let mut first = [0.0; 3];
    let mut second = [[0.0; 3]; 3];
    for part in parts {
        // The sampling frame: body point = origin + basis (as columns) * u.
        let rot = qmat(qnormalize(part.rot));
        let (basis, origin, lo, hi, planes) = match &part.geom {
            Geom::Sphere { radius } => (rot, part.pos, [-radius; 3], [*radius; 3], Vec::new()),
            Geom::Box { half } => (rot, part.pos, scale(*half, -1.0), *half, Vec::new()),
            Geom::Capsule {
                half_height,
                radius,
            } => {
                let top = half_height + radius;
                (
                    rot,
                    part.pos,
                    [-radius, -top, -radius],
                    [*radius, top, *radius],
                    Vec::new(),
                )
            }
            Geom::Hull { points } => {
                let mut mean = [0.0; 3];
                for p in points {
                    mean = add(mean, scale(*p, 1.0 / points.len() as f64));
                }
                let mut cov = [[0.0; 3]; 3];
                for p in points {
                    let d = sub(*p, mean);
                    for i in 0..3 {
                        for j in 0..3 {
                            cov[i][j] += d[i] * d[j];
                        }
                    }
                }
                let (_, axes) = sym_eigen(cov);
                let frame_t: M3 = [axes[0], axes[1], axes[2]]; // rows are the axes
                let local: Vec<V3> = points
                    .iter()
                    .map(|p| mat_vec(frame_t, sub(*p, mean)))
                    .collect();
                let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
                for u in &local {
                    for i in 0..3 {
                        lo[i] = lo[i].min(u[i]);
                        hi[i] = hi[i].max(u[i]);
                    }
                }
                let mut planes = Vec::new();
                for t in hull_triangles(&local) {
                    let normal =
                        cross(sub(local[t[1]], local[t[0]]), sub(local[t[2]], local[t[0]]));
                    planes.push((normal, dot(normal, local[t[0]])));
                }
                (
                    mat_mul(rot, mat_t(frame_t)),
                    add(part.pos, mat_vec(rot, mean)),
                    lo,
                    hi,
                    planes,
                )
            }
        };
        let cell = [
            (hi[0] - lo[0]) / n as f64,
            (hi[1] - lo[1]) / n as f64,
            (hi[2] - lo[2]) / n as f64,
        ];
        let (mut count, mut s1, mut s2) = (0u64, [0.0; 3], [[0.0; 3]; 3]);
        for i in 0..n {
            for j in 0..n {
                let x = lo[0] + (i as f64 + rng.unit()) * cell[0];
                let y = lo[1] + (j as f64 + rng.unit()) * cell[1];
                // Where the line through (x, y) along z is inside the part.
                let (mut z_lo, mut z_hi) = (lo[2], hi[2]);
                match &part.geom {
                    Geom::Sphere { radius } => {
                        let d2 = radius * radius - x * x - y * y;
                        (z_lo, z_hi) = if d2 >= 0.0 {
                            (-d2.sqrt(), d2.sqrt())
                        } else {
                            (1.0, -1.0)
                        };
                    }
                    Geom::Box { .. } => {}
                    Geom::Capsule {
                        half_height,
                        radius,
                    } => {
                        let beyond = (y.abs() - half_height).max(0.0);
                        let d2 = radius * radius - x * x - beyond * beyond;
                        (z_lo, z_hi) = if d2 >= 0.0 {
                            (-d2.sqrt(), d2.sqrt())
                        } else {
                            (1.0, -1.0)
                        };
                    }
                    Geom::Hull { .. } => {
                        for (normal, offset) in &planes {
                            // Inside: normal . u <= offset.
                            let rest = offset - normal[0] * x - normal[1] * y;
                            if normal[2] > 0.0 {
                                z_hi = z_hi.min(rest / normal[2]);
                            } else if normal[2] < 0.0 {
                                z_lo = z_lo.max(rest / normal[2]);
                            } else if rest < 0.0 {
                                (z_lo, z_hi) = (1.0, -1.0);
                            }
                        }
                    }
                }
                for k in 0..n {
                    let z = lo[2] + (k as f64 + rng.unit()) * cell[2];
                    if z < z_lo || z > z_hi {
                        continue;
                    }
                    let u = [x, y, z];
                    count += 1;
                    s1 = add(s1, u);
                    for a in 0..3 {
                        for b in 0..3 {
                            s2[a][b] += u[a] * u[b];
                        }
                    }
                }
            }
        }
        assert!(count > 0, "oracle: no sample point fell inside a part");
        let box_volume = (hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2]);
        let part_mass = part.density * box_volume * count as f64 / (n * n * n) as f64;
        let mean_u = scale(s1, 1.0 / count as f64);
        let mean_uu = mat_scale(s2, 1.0 / count as f64);
        // x = origin + B u, so E[x] = origin + B E[u] and
        // E[x x^T] = origin origin^T + origin (B E[u])^T + (B E[u]) origin^T + B E[u u^T] B^T.
        let bu = mat_vec(basis, mean_u);
        let buu = mat_mul(mat_mul(basis, mean_uu), mat_t(basis));
        mass += part_mass;
        first = add(first, scale(add(origin, bu), part_mass));
        for a in 0..3 {
            for b in 0..3 {
                second[a][b] += part_mass
                    * (origin[a] * origin[b] + origin[a] * bu[b] + bu[a] * origin[b] + buu[a][b]);
            }
        }
    }
    let center = scale(first, 1.0 / mass);
    let trace = second[0][0] + second[1][1] + second[2][2];
    let mut about_origin = mat_scale(second, -1.0);
    for (i, row) in about_origin.iter_mut().enumerate() {
        row[i] += trace;
    }
    let inertia = mat_add(about_origin, mat_scale(point_inertia(mass, center), -1.0));
    Props {
        mass,
        center,
        inertia,
    }
}

/// The pass rule of AT-03-02: mass, centre and the three principal moments within `rel`
/// (relative), and, if `axis_tol` is given, each principal axis whose moment differs from
/// both others by more than 1% within that angle, up to its sign. The centre's error is
/// taken relative to `center_scale`.
pub fn compare(
    got: &Principal,
    want: &Principal,
    rel: f64,
    center_scale: f64,
    axis_tol: Option<f64>,
) -> Result<(), String> {
    if !within((got.mass - want.mass).abs(), rel * want.mass) {
        return Err(format!(
            "mass {} but the oracle has {}",
            got.mass, want.mass
        ));
    }
    let off = norm(sub(got.center, want.center));
    if !within(off, rel * center_scale) {
        return Err(format!(
            "centre off by {off} m (allowed {} m)",
            rel * center_scale
        ));
    }
    for i in 0..3 {
        if !within(
            (got.moments[i] - want.moments[i]).abs(),
            rel * want.moments[i],
        ) {
            return Err(format!(
                "principal moments {:?} but the oracle has {:?}",
                got.moments, want.moments
            ));
        }
    }
    if let Some(tol) = axis_tol {
        for i in 0..3 {
            let apart = |j: usize| {
                (want.moments[i] - want.moments[j]).abs()
                    > 0.01 * want.moments[i].max(want.moments[j])
            };
            if !(apart((i + 1) % 3) && apart((i + 2) % 3)) {
                continue;
            }
            let c = dot(got.axes[i], want.axes[i]).abs().min(1.0);
            let s = norm(cross(got.axes[i], want.axes[i]));
            let angle = s.atan2(c);
            if !within(angle, tol) {
                return Err(format!(
                    "principal axis {i} off by {angle} rad (allowed {tol})"
                ));
            }
        }
    }
    Ok(())
}

/// The largest relative difference in mass and in the three principal moments: how far
/// two oracles are apart. Centres and axes are compared by `compare`.
pub fn spread(a: &Principal, b: &Principal) -> f64 {
    let mut worst = (a.mass / b.mass - 1.0).abs();
    for i in 0..3 {
        worst = worst.max((a.moments[i] / b.moments[i] - 1.0).abs());
    }
    worst
}

/// The wrong model of AT-03-02's negative check: the body's axis-aligned bounding box as
/// a solid box of the same density.
pub fn bounding_box_model(points: &[V3], density: f64) -> Principal {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in points {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    let mut props = box_props(scale(sub(hi, lo), 0.5), density);
    props.center = scale(add(lo, hi), 0.5);
    principal(&props)
}

/// The exact `f64` of the nearest `f32`.
fn r32(x: f64) -> f64 {
    f64::from(x as f32)
}

fn r32v(v: V3) -> V3 {
    [r32(v[0]), r32(v[1]), r32(v[2])]
}

/// A rotation as the exact `f64` of a quaternion normalised in `f32`.
pub fn rot32(q: Q4) -> Q4 {
    q4_of(q4_to_f32(q))
}

/// AT-03-02's ranges: every full dimension from 0.02 m to 5 m, the longest at most 50
/// times the shortest. Returns three full sides.
pub const SIZE_MIN: f64 = 0.02;
pub const SIZE_MAX: f64 = 5.0;
pub const ASPECT_MAX: f64 = 50.0;
pub const DENSITY_MIN: f64 = 100.0;
pub const DENSITY_MAX: f64 = 5000.0;
pub const HULL_OFFSET_MAX: f64 = 100.0;

fn sides(d: &mut Draw) -> V3 {
    let longest = d.log_range(SIZE_MIN, SIZE_MAX);
    let floor = SIZE_MIN.max(longest / ASPECT_MAX);
    let b = d.log_range(floor, longest);
    let c = d.log_range(floor, longest);
    [longest, b, c]
}

pub fn gen_sphere(d: &mut Draw) -> Geom {
    Geom::Sphere {
        radius: r32(d.log_range(SIZE_MIN, SIZE_MAX) / 2.0),
    }
}

pub fn gen_box(d: &mut Draw) -> Geom {
    let s = sides(d);
    // Which axis is the long one is random.
    let turn = d.rng().int(0, 2) as usize;
    Geom::Box {
        half: r32v([
            s[turn] / 2.0,
            s[(turn + 1) % 3] / 2.0,
            s[(turn + 2) % 3] / 2.0,
        ]),
    }
}

/// Diameter from 0.02 m to 5 m; whole length from 1.02 to 50 diameters, at most 5 m.
pub fn gen_capsule(d: &mut Draw) -> Geom {
    let diameter = d.log_range(SIZE_MIN, SIZE_MAX / 1.02);
    let length = (diameter * d.log_range(1.02, ASPECT_MAX)).min(SIZE_MAX);
    Geom::Capsule {
        half_height: r32((length - diameter) / 2.0),
        radius: r32(diameter / 2.0),
    }
}

/// 4 to 64 random points in a box with AT-03-02's sizes, turned by a random rotation and
/// moved `offset` metres from the origin in a random direction.
pub fn gen_hull(d: &mut Draw, offset: f64) -> Geom {
    let count = d.int(4, 64) as usize;
    let s = sides(d);
    let rot = qmat(d.rng().quat());
    let shift = scale(d.rng().unit_vec(), offset);
    let mut points = Vec::with_capacity(count);
    for _ in 0..count {
        let rng = d.rng();
        let p = [
            rng.range(-0.5, 0.5) * s[0],
            rng.range(-0.5, 0.5) * s[1],
            rng.range(-0.5, 0.5) * s[2],
        ];
        points.push(r32v(add(mat_vec(rot, p), shift)));
    }
    Geom::Hull { points }
}

pub fn gen_density(d: &mut Draw) -> f64 {
    r32(d.log_range(DENSITY_MIN, DENSITY_MAX))
}

/// A shape of a random kind at the body's origin, unturned.
pub fn gen_any_geom(d: &mut Draw) -> Geom {
    match d.rng().int(0, 3) {
        0 => gen_sphere(d),
        1 => gen_box(d),
        2 => gen_capsule(d),
        _ => gen_hull(d, 0.0),
    }
}

fn reach(geom: &Geom) -> f64 {
    match geom {
        Geom::Sphere { radius } => *radius,
        Geom::Box { half } => norm(*half),
        Geom::Capsule {
            half_height,
            radius,
        } => half_height + radius,
        Geom::Hull { points } => points.iter().map(|p| norm(*p)).fold(0.0, f64::max),
    }
}

/// A compound of 2 to 6 parts of random kinds, turned at random and placed so that their
/// bounding spheres do not touch: "children overlap nowhere".
pub fn gen_compound(d: &mut Draw) -> Vec<Part> {
    let count = d.int(2, 6) as usize;
    let mut parts: Vec<Part> = Vec::new();
    let mut spheres: Vec<(V3, f64)> = Vec::new();
    for _ in 0..count {
        let geom = gen_any_geom(d);
        let density = gen_density(d);
        let rot = rot32(d.rng().quat());
        let radius = reach(&geom);
        let mut spread = radius;
        let pos = loop {
            let rng = d.rng();
            let candidate = r32v(scale(rng.unit_vec(), rng.range(0.0, spread)));
            if spheres
                .iter()
                .all(|(c, r)| norm(sub(candidate, *c)) > 1.05 * (r + radius))
            {
                break candidate;
            }
            spread = spread * 1.3 + 0.01;
        };
        spheres.push((pos, radius));
        parts.push(Part {
            geom,
            pos,
            rot,
            density,
        });
    }
    parts
}

/// One part at the body's origin, unturned.
pub fn single(geom: Geom, density: f64) -> Vec<Part> {
    vec![Part {
        geom,
        pos: [0.0; 3],
        rot: IDENTITY_Q,
        density,
    }]
}

/// The volume of a body: its mass at density 1.
pub fn volume(parts: &[Part]) -> f64 {
    let unit: Vec<Part> = parts
        .iter()
        .map(|p| Part {
            density: 1.0,
            ..p.clone()
        })
        .collect();
    body_props(&unit).mass
}
```

### acceptance/tests/support/p03_num.rs

```
//! `f64` vectors, quaternions and matrices for the oracles, the `f32` gap `ulp`, and an
//! FNV-1a of the test's own. Written from the definitions in `docs/spec/MATH.md` 1 and 2
//! and `docs/spec/DETERMINISM.md` 5. Nothing here comes from the engine.

pub type V3 = [f64; 3];
/// A quaternion `x, y, z, w` with the Hamilton product (`MATH.md` 2.1).
pub type Q4 = [f64; 4];
/// A matrix as three rows.
pub type M3 = [[f64; 3]; 3];

pub const IDENTITY_Q: Q4 = [0.0, 0.0, 0.0, 1.0];

/// True if `x` is at most `limit`. A NaN is within no limit, so a rule written with this
/// fails on a NaN.
pub fn within(x: f64, limit: f64) -> bool {
    x <= limit
}

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: V3) -> V3 {
    scale(a, 1.0 / norm(a))
}

/// The largest absolute component.
pub fn max_abs(a: V3) -> f64 {
    a[0].abs().max(a[1].abs()).max(a[2].abs())
}

/// Hamilton product `a * b`: the rotation `b` first, then `a`.
pub fn qmul(a: Q4, b: Q4) -> Q4 {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

pub fn qconj(q: Q4) -> Q4 {
    [-q[0], -q[1], -q[2], q[3]]
}

pub fn qlen(q: Q4) -> f64 {
    (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt()
}

pub fn qnormalize(q: Q4) -> Q4 {
    let n = qlen(q);
    [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
}

/// The rotation matrix `R(q)` of a unit quaternion, as rows.
pub fn qmat(q: Q4) -> M3 {
    let [x, y, z, w] = q;
    [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - w * z),
            2.0 * (x * z + w * y),
        ],
        [
            2.0 * (x * y + w * z),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - w * x),
        ],
        [
            2.0 * (x * z - w * y),
            2.0 * (y * z + w * x),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ]
}

/// `v' = q v q^-1` for a unit quaternion, through the product itself (not through `qmat`),
/// so the two forms check each other in the tests.
pub fn qrot(q: Q4, v: V3) -> V3 {
    let p = qmul(qmul(q, [v[0], v[1], v[2], 0.0]), qconj(q));
    [p[0], p[1], p[2]]
}

/// The rotation by the angle `|rv|` about `rv`.
pub fn qexp(rv: V3) -> Q4 {
    let angle = norm(rv);
    if angle < 1e-300 {
        return IDENTITY_Q;
    }
    let s = (0.5 * angle).sin() / angle;
    [rv[0] * s, rv[1] * s, rv[2] * s, (0.5 * angle).cos()]
}

/// The rotation vector (axis times angle, angle in `[0, pi]`) of a unit quaternion.
pub fn qlog(q: Q4) -> V3 {
    let q = if q[3] < 0.0 {
        [-q[0], -q[1], -q[2], -q[3]]
    } else {
        q
    };
    let s = norm([q[0], q[1], q[2]]);
    if s < 1e-300 {
        return [0.0, 0.0, 0.0];
    }
    let angle = 2.0 * s.atan2(q[3]);
    scale([q[0], q[1], q[2]], angle / s)
}

/// The angle in `[0, pi]` of the rotation that takes orientation `a` to orientation `b`.
pub fn qangle(a: Q4, b: Q4) -> f64 {
    norm(qlog(qmul(b, qconj(a))))
}

pub fn mat_vec(m: M3, v: V3) -> V3 {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}

pub fn mat_t(m: M3) -> M3 {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}

pub fn mat_mul(a: M3, b: M3) -> M3 {
    let bt = mat_t(b);
    [
        [dot(a[0], bt[0]), dot(a[0], bt[1]), dot(a[0], bt[2])],
        [dot(a[1], bt[0]), dot(a[1], bt[1]), dot(a[1], bt[2])],
        [dot(a[2], bt[0]), dot(a[2], bt[1]), dot(a[2], bt[2])],
    ]
}

pub fn mat_add(a: M3, b: M3) -> M3 {
    [add(a[0], b[0]), add(a[1], b[1]), add(a[2], b[2])]
}

pub fn mat_scale(a: M3, s: f64) -> M3 {
    [scale(a[0], s), scale(a[1], s), scale(a[2], s)]
}

pub fn mat_diag(d: V3) -> M3 {
    [[d[0], 0.0, 0.0], [0.0, d[1], 0.0], [0.0, 0.0, d[2]]]
}

/// `m (|d|^2 E - d d^T)`: the parallel-axis term for a point mass `m` at `d`
/// (`MATH.md` 4.4).
pub fn point_inertia(m: f64, d: V3) -> M3 {
    let dd = dot(d, d);
    [
        [m * (dd - d[0] * d[0]), -m * d[0] * d[1], -m * d[0] * d[2]],
        [-m * d[1] * d[0], m * (dd - d[1] * d[1]), -m * d[1] * d[2]],
        [-m * d[2] * d[0], -m * d[2] * d[1], m * (dd - d[2] * d[2])],
    ]
}

/// The eigenvalues of a symmetric matrix in ascending order, and the matching unit
/// eigenvectors. Cyclic Jacobi rotations until the off-diagonal part is below 1e-30 of
/// the matrix (Golub and Van Loan, "Matrix Computations", section 8.5). The oracle stops
/// on the data; the engine may not (`MATH.md` 4.5), which is one of the things compared.
pub fn sym_eigen(m: M3) -> (V3, [V3; 3]) {
    let mut a = m;
    let mut v: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..100 {
        let off = a[0][1] * a[0][1] + a[0][2] * a[0][2] + a[1][2] * a[1][2];
        let all = a[0][0] * a[0][0] + a[1][1] * a[1][1] + a[2][2] * a[2][2] + 2.0 * off;
        if off <= 1e-30 * all {
            break;
        }
        for (p, q) in [(0usize, 1usize), (0, 2), (1, 2)] {
            if a[p][q] == 0.0 {
                continue;
            }
            let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            for row in &mut a {
                let (akp, akq) = (row[p], row[q]);
                row[p] = c * akp - s * akq;
                row[q] = s * akp + c * akq;
            }
            for k in 0..3 {
                let (apk, aqk) = (a[p][k], a[q][k]);
                a[p][k] = c * apk - s * aqk;
                a[q][k] = s * apk + c * aqk;
            }
            for row in &mut v {
                let (vp, vq) = (row[p], row[q]);
                row[p] = c * vp - s * vq;
                row[q] = s * vp + c * vq;
            }
        }
    }
    let mut order = [0usize, 1, 2];
    order.sort_by(|&i, &j| a[i][i].partial_cmp(&a[j][j]).unwrap());
    let values = [
        a[order[0]][order[0]],
        a[order[1]][order[1]],
        a[order[2]][order[2]],
    ];
    let column = |j: usize| [v[0][j], v[1][j], v[2][j]];
    (
        values,
        [column(order[0]), column(order[1]), column(order[2])],
    )
}

/// `2^e` as an exact `f64`, for `e` in the normal range.
pub fn pow2(e: i32) -> f64 {
    f64::from_bits(((e + 1023) as u64) << 52)
}

/// The gap between neighbouring `f32` values at size `|x|` (`ACCEPTANCE.md` section 1,
/// "Rounding bounds"): `2^(floor(log2 |x|) - 23)`, and `2^-149` below `2^-126`. Read from
/// the bits of `x`, so no logarithm is involved.
pub fn ulp32(x: f64) -> f64 {
    let x = x.abs();
    assert!(x.is_finite(), "ulp32 of a value that is not finite");
    if x < pow2(-126) {
        return pow2(-149);
    }
    let exponent = ((x.to_bits() >> 52) & 0x7ff) as i32 - 1023;
    pow2(exponent.min(127) - 23)
}

/// How far `got` is from the true value `want`, in `f32` gaps at the size of `want`
/// (AT-03-03). An infinity must be matched exactly; a NaN from the engine is never close.
pub fn ulp_error(got: f32, want: f64) -> f64 {
    if got.is_nan() || want.is_nan() {
        return f64::INFINITY;
    }
    let rounded = want as f32;
    if rounded.is_infinite() || got.is_infinite() {
        return if got == rounded { 0.0 } else { f64::INFINITY };
    }
    (f64::from(got) - want).abs() / ulp32(f64::from(rounded))
}

/// FNV-1a, 64 bits (`DETERMINISM.md` 5): start `0xcbf29ce484222325`; for each byte, XOR
/// then multiply by `0x100000001b3`, wrapping. Source of the constants: Fowler, Noll and
/// Vo, IETF draft "The FNV Non-Cryptographic Hash Algorithm".
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub fn v3_of(v: [f32; 3]) -> V3 {
    [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])]
}

pub fn v3_to_f32(v: V3) -> [f32; 3] {
    [v[0] as f32, v[1] as f32, v[2] as f32]
}

pub fn q4_of(q: [f32; 4]) -> Q4 {
    [
        f64::from(q[0]),
        f64::from(q[1]),
        f64::from(q[2]),
        f64::from(q[3]),
    ]
}

/// A quaternion rounded to `f32` and normalised again in `f32`, so that what the test
/// hands to the engine is unit length to the last bit an `f32` can give.
pub fn q4_to_f32(q: Q4) -> [f32; 4] {
    let r = [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32];
    let n = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2] + r[3] * r[3]).sqrt();
    [r[0] / n, r[1] / n, r[2] / n, r[3] / n]
}
```

### acceptance/tests/support/p03_push.rs

```
//! Pass rules and models for AT-03-11 (forces and impulses) and AT-03-13 (damping).
//! Written from Newton's second law for a rigid body and from `docs/spec/MATH.md` 3.5.
//! Nothing here comes from the engine.
//!
//! As in `p03_rigid.rs`: a **pass rule** looks at a result and says yes or no; the
//! **reference model** does the arithmetic in `f32`, the way an honest engine would, and
//! the rule must accept it (or the tolerance cannot be met); a **wrong model** must be
//! rejected.

use super::num::*;

/// The mass properties a body is said to have: by the engine (what it reports) or by a
/// model (what it stores). Every number is the exact `f64` of an `f32`.
#[derive(Clone, Copy, Debug)]
pub struct Stored {
    pub mass: f64,
    /// Centre of mass in body axes.
    pub center: V3,
    /// Principal moments about the centre of mass.
    pub moments: V3,
    /// The rotation from principal axes to body axes, as a matrix.
    pub axes: M3,
}

/// Origin, orientation, velocity of the centre of mass and angular velocity, world axes.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub origin: V3,
    pub q: Q4,
    pub v: V3,
    pub w: V3,
}

pub fn world_center(stored: &Stored, origin: V3, q: Q4) -> V3 {
    add(origin, mat_vec(qmat(qnormalize(q)), stored.center))
}

/// `R Q D^-1 Q^T R^T`: the inverse inertia in world axes.
pub fn inverse_inertia_world(stored: &Stored, q: Q4) -> M3 {
    let a = mat_mul(qmat(qnormalize(q)), stored.axes);
    let d = mat_diag([
        1.0 / stored.moments[0],
        1.0 / stored.moments[1],
        1.0 / stored.moments[2],
    ]);
    mat_mul(a, mat_mul(d, mat_t(a)))
}

fn close(name: &str, i: usize, got: f64, want: f64, term: f64, ulps: f64) -> Result<(), String> {
    let error = (got - want).abs() / ulp32(term);
    if error <= ulps {
        Ok(())
    } else {
        Err(format!(
            "{name}[{i}] is {got:e}, expected {want:e}: off by {error:.2} ulp of the largest term {term:e} (allowed {ulps})"
        ))
    }
}

/// The pass rule of AT-03-11 for one impulse `P` at the world point `point`:
/// `v' = v + P / m` and `w' = w + I_world^-1 (r x P)`, `r` from the centre of mass.
///
/// "The largest term" is, for a component of `v'`, the largest of `|v|`, `|P / m|` and
/// `|v'|` in that component. For `w'` it is the largest of that component of `w` and
/// `|P| L / I_min`, where `L` is the largest of `|point|`, `|centre of mass|` and `|r|`:
/// `r` is a difference of two world positions, so it carries their rounding.
pub fn impulse_rule(
    stored: &Stored,
    before: &Pose,
    impulse: V3,
    point: V3,
    after: (V3, V3),
    ulps: f64,
) -> Result<(), String> {
    let dv = scale(impulse, 1.0 / stored.mass);
    for i in 0..3 {
        let want = before.v[i] + dv[i];
        let term = before.v[i].abs().max(dv[i].abs()).max(want.abs());
        close("linear velocity", i, after.0[i], want, term, ulps)?;
    }
    let x = world_center(stored, before.origin, before.q);
    let r = sub(point, x);
    let dw = mat_vec(inverse_inertia_world(stored, before.q), cross(r, impulse));
    let reach = norm(point).max(norm(x)).max(norm(r));
    let least = stored.moments[0]
        .min(stored.moments[1])
        .min(stored.moments[2]);
    let size = norm(impulse) * reach / least;
    for i in 0..3 {
        let want = before.w[i] + dw[i];
        close(
            "angular velocity",
            i,
            after.1[i],
            want,
            before.w[i].abs().max(size),
            ulps,
        )?;
    }
    Ok(())
}

type F3 = [f32; 3];
type FM = [F3; 3];

fn f3(v: V3) -> F3 {
    [v[0] as f32, v[1] as f32, v[2] as f32]
}

fn d3(v: F3) -> V3 {
    [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])]
}

fn fm(m: M3) -> FM {
    [f3(m[0]), f3(m[1]), f3(m[2])]
}

fn cross32(a: F3, b: F3) -> F3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn mat_vec32(m: &FM, v: F3) -> F3 {
    let row = |r: &F3| r[0] * v[0] + r[1] * v[1] + r[2] * v[2];
    [row(&m[0]), row(&m[1]), row(&m[2])]
}

fn mat_t32(m: &FM) -> FM {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}

fn mat_mul32(a: &FM, b: &FM) -> FM {
    let bt = mat_t32(b);
    [
        mat_vec32(&bt, a[0]),
        mat_vec32(&bt, a[1]),
        mat_vec32(&bt, a[2]),
    ]
}

/// The rotation matrix of a unit quaternion, in `f32` arithmetic.
fn qmat32(q: Q4) -> FM {
    let (x, y, z, w) = (q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32);
    [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - w * z),
            2.0 * (x * z + w * y),
        ],
        [
            2.0 * (x * y + w * z),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - w * x),
        ],
        [
            2.0 * (x * z - w * y),
            2.0 * (y * z + w * x),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ]
}

/// The reference model of an impulse: every operation in `f32`. Returns the new linear
/// and angular velocity.
pub fn impulse_model_reference(stored: &Stored, before: &Pose, impulse: V3, point: V3) -> (V3, V3) {
    let (p, at) = (f3(impulse), f3(point));
    let rot = qmat32(before.q);
    let c = mat_vec32(&rot, f3(stored.center));
    let o = f3(before.origin);
    let x = [o[0] + c[0], o[1] + c[1], o[2] + c[2]];
    let r = [at[0] - x[0], at[1] - x[1], at[2] - x[2]];
    let torque = cross32(r, p);
    let a = mat_mul32(&rot, &fm(stored.axes));
    let in_axes = mat_vec32(&mat_t32(&a), torque);
    let m = f3(stored.moments);
    let dw = mat_vec32(
        &a,
        [
            in_axes[0] * (1.0 / m[0]),
            in_axes[1] * (1.0 / m[1]),
            in_axes[2] * (1.0 / m[2]),
        ],
    );
    let inverse_mass = 1.0 / stored.mass as f32;
    let (v, w) = (f3(before.v), f3(before.w));
    let v = [
        v[0] + p[0] * inverse_mass,
        v[1] + p[1] * inverse_mass,
        v[2] + p[2] * inverse_mass,
    ];
    (d3(v), d3([w[0] + dw[0], w[1] + dw[1], w[2] + dw[2]]))
}

/// The wrong model of AT-03-11's negative check: `dw = (r x P) / I_scalar`, with the mean
/// of the three moments as the scalar. Exact arithmetic otherwise.
pub fn impulse_model_scalar_inertia(
    stored: &Stored,
    before: &Pose,
    impulse: V3,
    point: V3,
) -> (V3, V3) {
    let r = sub(point, world_center(stored, before.origin, before.q));
    let mean = (stored.moments[0] + stored.moments[1] + stored.moments[2]) / 3.0;
    let dw = scale(cross(r, impulse), 1.0 / mean);
    (
        add(before.v, scale(impulse, 1.0 / stored.mass)),
        add(before.w, dw),
    )
}

/// The wrong model named under "Catches" in AT-03-11: the impulse acts at the centre of
/// mass, wherever it was applied.
pub fn impulse_model_at_centre(stored: &Stored, before: &Pose, impulse: V3) -> (V3, V3) {
    (add(before.v, scale(impulse, 1.0 / stored.mass)), before.w)
}

/// The pass rule of AT-03-11 for a constant acceleration `a` (a force over the mass, or
/// gravity times the gravity scale): after `N` substeps, `v = v0 + N h a`. `speeds[k]` is
/// the velocity after tick `k + 1`. The largest term of a component is the largest of
/// `|v0|`, `|N h a|` and `|v|` in that component.
pub fn push_rule(
    v0: V3,
    accel: V3,
    h: f64,
    substeps: u32,
    speeds: &[V3],
    ulps: f64,
) -> Result<(), String> {
    for (k, v) in speeds.iter().enumerate() {
        let n = ((k + 1) * substeps as usize) as f64;
        for i in 0..3 {
            let dv = n * h * accel[i];
            let want = v0[i] + dv;
            let term = v0[i].abs().max(dv.abs()).max(want.abs());
            close("velocity", i, v[i], want, term, ulps)
                .map_err(|why| format!("tick {}: {why}", k + 1))?;
        }
    }
    Ok(())
}

/// The reference model of a force: `v += h (F / m)` every substep, in `f32`.
pub fn force_model_reference(
    v0: V3,
    force: V3,
    mass: f64,
    h: f64,
    substeps: u32,
    ticks: u32,
) -> Vec<V3> {
    let inverse_mass = 1.0 / mass as f32;
    let (h, f, mut v) = (h as f32, f3(force), f3(v0));
    let mut out = Vec::new();
    for _ in 0..ticks {
        for _ in 0..substeps {
            for i in 0..3 {
                v[i] += h * (f[i] * inverse_mass);
            }
        }
        out.push(d3(v));
    }
    out
}

/// The reference model of gravity with a gravity scale: `v += h (g s)`, in `f32`.
pub fn gravity_model_reference(
    v0: V3,
    g: V3,
    s: f64,
    h: f64,
    substeps: u32,
    ticks: u32,
) -> Vec<V3> {
    let (h, g, s, mut v) = (h as f32, f3(g), s as f32, f3(v0));
    let mut out = Vec::new();
    for _ in 0..ticks {
        for _ in 0..substeps {
            for i in 0..3 {
                v[i] += h * (g[i] * s);
            }
        }
        out.push(d3(v));
    }
    out
}

/// The wrong model for the gravity scale: the scale is ignored.
pub fn gravity_model_unscaled(v0: V3, g: V3, h: f64, substeps: u32, ticks: u32) -> Vec<V3> {
    (1..=ticks)
        .map(|k| add(v0, scale(g, f64::from(k * substeps) * h)))
        .collect()
}

/// The pass rule of AT-03-13: after `N` substeps `v = v0 / (1 + h c)^N`, within
/// `ulps_per_step` ulp of the speed `|v0|` for every step taken.
pub fn damping_rule(
    v0: V3,
    c: f64,
    h: f64,
    substeps: u32,
    speeds: &[V3],
    ulps_per_step: f64,
) -> Result<(), String> {
    let unit = ulp32(norm(v0));
    for (k, v) in speeds.iter().enumerate() {
        let n = (k + 1) * substeps as usize;
        let want = scale(v0, (1.0 + h * c).powi(-(n as i32)));
        let allowed = ulps_per_step * n as f64 * unit;
        let error = max_abs(sub(*v, want));
        if !within(error, allowed) {
            return Err(format!(
                "tick {} ({n} steps): velocity {v:?}, expected {want:?}, off by {:.2} ulp of |v0| per step (allowed {ulps_per_step})",
                k + 1,
                error / (n as f64 * unit)
            ));
        }
    }
    Ok(())
}

/// The reference model of `MATH.md` 3.5: `v <- v / (1 + h c)` every substep, in `f32`.
pub fn damping_model_reference(v0: V3, c: f64, h: f64, substeps: u32, ticks: u32) -> Vec<V3> {
    let (h, c, mut v) = (h as f32, c as f32, f3(v0));
    let mut out = Vec::new();
    for _ in 0..ticks {
        for _ in 0..substeps {
            let divisor = 1.0 + h * c;
            v = [v[0] / divisor, v[1] / divisor, v[2] / divisor];
        }
        out.push(d3(v));
    }
    out
}

/// The wrong model of AT-03-13's negative check: `v0 (1 - h c)^N`.
pub fn damping_model_explicit(v0: V3, c: f64, h: f64, substeps: u32, ticks: u32) -> Vec<V3> {
    (1..=ticks)
        .map(|k| scale(v0, (1.0 - h * c).powi((k * substeps) as i32)))
        .collect()
}
```

### acceptance/tests/support/p03_rigid.rs

```
//! Oracles and models for the motion tests (AT-03-01, 04, 05, 06). `f64`, written from
//! `docs/spec/MATH.md` 3. Nothing here comes from the engine.
//!
//! Three kinds of thing live here, and the tests keep them apart:
//! - **closed forms** that give the expected value (free fall, the flip interval);
//! - **pass rules**: functions that look at a trajectory and say yes or no. The engine's
//!   trajectory and every model's trajectory go through the same function;
//! - **models**: a reference model of the rule in `MATH.md` (the pass rule must accept it,
//!   or the tolerance cannot be met) and deliberately wrong models (the pass rule must
//!   reject them: the N-oracle checks of `docs/spec/ACCEPTANCE.md` section 1).

use super::num::*;

// ---------------------------------------------------------------- free fall (AT-03-01)

/// One free-fall case. Every number is the exact `f64` of the `f32` the engine is given.
#[derive(Clone, Copy, Debug)]
pub struct FallCase {
    pub g: f64,
    pub v0: f64,
    pub y0: f64,
    /// The substep the engine steps with.
    pub h: f64,
    pub substeps: u32,
    pub ticks: u32,
}

/// What the test knows after one tick.
#[derive(Clone, Copy, Debug)]
pub struct FallRow {
    /// Substeps taken so far.
    pub n: u64,
    /// `y0 + v0 N h - g h^2 N (N + 1) / 2` (`MATH.md` 3.1).
    pub y: f64,
    /// `(N + 1) ulp(Ymax) + h N^2 ulp(Vmax)`, with the largest sizes on the path so far.
    pub bound: f64,
    /// `g h^2 N`: how far explicit Euler is from the formula.
    pub euler_gap: f64,
}

pub fn fall_table(c: &FallCase) -> Vec<FallRow> {
    let total = u64::from(c.ticks) * u64::from(c.substeps);
    let (mut y_max, mut v_max) = (c.y0.abs(), c.v0.abs());
    let mut rows = Vec::with_capacity(c.ticks as usize);
    for n in 1..=total {
        let nf = n as f64;
        let y = c.y0 + c.v0 * nf * c.h - c.g * c.h * c.h * nf * (nf + 1.0) / 2.0;
        let v = c.v0 - c.g * c.h * nf;
        y_max = y_max.max(y.abs());
        v_max = v_max.max(v.abs());
        if n % u64::from(c.substeps) == 0 {
            let bound = (nf + 1.0) * ulp32(y_max) + c.h * nf * nf * ulp32(v_max);
            rows.push(FallRow {
                n,
                y,
                bound,
                euler_gap: c.g * c.h * c.h * nf,
            });
        }
    }
    rows
}

/// A case is resolving if after some tick explicit Euler is more than twice the bound
/// away from the formula (AT-03-01).
pub fn fall_resolving(table: &[FallRow]) -> bool {
    table.iter().any(|row| row.euler_gap > 2.0 * row.bound)
}

/// The pass rule of AT-03-01: after every tick the height is within the bound.
pub fn fall_rule(table: &[FallRow], heights: &[f64]) -> Result<(), String> {
    if heights.len() != table.len() {
        return Err(format!(
            "{} heights for {} ticks",
            heights.len(),
            table.len()
        ));
    }
    for (tick, (row, y)) in table.iter().zip(heights).enumerate() {
        if !within((y - row.y).abs(), row.bound) {
            return Err(format!(
                "tick {}: y = {y}, formula {}, off by {:e} m, bound {:e} m",
                tick + 1,
                row.y,
                (y - row.y).abs(),
                row.bound
            ));
        }
    }
    Ok(())
}

/// Semi-implicit Euler in `f32`, the way `MATH.md` 3.1 writes it: the reference model.
pub fn fall_model_reference(c: &FallCase) -> Vec<f64> {
    let (g, h) = (c.g as f32, c.h as f32);
    let (mut y, mut v) = (c.y0 as f32, c.v0 as f32);
    let mut out = Vec::new();
    for _ in 0..c.ticks {
        for _ in 0..c.substeps {
            v += h * -g;
            y += h * v;
        }
        out.push(f64::from(y));
    }
    out
}

/// Explicit Euler (the position moves with the old velocity): the wrong model.
pub fn fall_model_explicit(c: &FallCase) -> Vec<f64> {
    let (g, h) = (c.g as f32, c.h as f32);
    let (mut y, mut v) = (c.y0 as f32, c.v0 as f32);
    let mut out = Vec::new();
    for _ in 0..c.ticks {
        for _ in 0..c.substeps {
            y += h * v;
            v += h * -g;
        }
        out.push(f64::from(y));
    }
    out
}

// ---------------------------------------------------------------- free rotation

/// A free body: its inertia about the centre of mass in body axes, the principal moments
/// (ascending) and unit principal axes in body axes, and the step.
#[derive(Clone, Copy, Debug)]
pub struct Rotor {
    pub inertia: M3,
    pub moments: V3,
    pub axes: [V3; 3],
    /// The substep, the exact `f64` of the engine's `f32`.
    pub h: f64,
    pub substeps: u32,
}

/// Orientation (body axes to world axes) and world angular velocity.
#[derive(Clone, Copy, Debug)]
pub struct Spin {
    pub q: Q4,
    pub w: V3,
}

impl Rotor {
    pub fn new(inertia: M3, h: f64, substeps: u32) -> Rotor {
        let (moments, mut axes) = sym_eigen(inertia);
        // A right-handed triad.
        if dot(cross(axes[0], axes[1]), axes[2]) < 0.0 {
            axes[2] = scale(axes[2], -1.0);
        }
        Rotor {
            inertia,
            moments,
            axes,
            h,
            substeps,
        }
    }

    /// The angular velocity along the three principal axes.
    pub fn rates(&self, s: &Spin) -> V3 {
        let w_body = mat_vec(mat_t(qmat(s.q)), s.w);
        [
            dot(self.axes[0], w_body),
            dot(self.axes[1], w_body),
            dot(self.axes[2], w_body),
        ]
    }

    /// World angular velocity from the principal components of the angular momentum.
    fn spin_from(&self, q: Q4, p: V3) -> Spin {
        let mut w_body = [0.0; 3];
        for i in 0..3 {
            w_body = add(w_body, scale(self.axes[i], p[i] / self.moments[i]));
        }
        Spin {
            q,
            w: mat_vec(qmat(q), w_body),
        }
    }

    fn momentum_principal(&self, s: &Spin) -> V3 {
        let r = self.rates(s);
        [
            self.moments[0] * r[0],
            self.moments[1] * r[1],
            self.moments[2] * r[2],
        ]
    }

    /// Rotational energy `w . I w / 2`, from the tensor (no principal axes involved).
    pub fn energy(&self, s: &Spin) -> f64 {
        0.5 * dot(s.w, self.momentum_world(s))
    }

    /// World angular momentum `R I R^T w`.
    pub fn momentum_world(&self, s: &Spin) -> V3 {
        let r = qmat(s.q);
        mat_vec(r, mat_vec(self.inertia, mat_vec(mat_t(r), s.w)))
    }

    pub fn equal_moments(&self) -> bool {
        (self.moments[2] - self.moments[0]).abs() <= 1e-9 * self.moments[2]
    }
}

/// Complete elliptic integral of the first kind, parameter `m = k^2`, by the
/// arithmetic-geometric mean: `K(m) = pi / (2 agm(1, sqrt(1 - m)))` (Abramowitz and
/// Stegun, "Handbook of Mathematical Functions", 17.6).
pub fn elliptic_k(m: f64) -> f64 {
    let (mut a, mut b) = (1.0, (1.0 - m).sqrt());
    for _ in 0..60 {
        (a, b) = ((a + b) / 2.0, (a * b).sqrt());
    }
    std::f64::consts::PI / (2.0 * a)
}

/// The time between two sign changes of the middle-axis angular velocity: half a period
/// (`MATH.md` 3.4; Landau and Lifshitz, "Mechanics", section 37). `moments` ascending and
/// distinct, `rates` along the principal axes.
pub fn flip_interval(moments: V3, rates: V3) -> f64 {
    let [i1, i2, i3] = moments;
    let l2: f64 = (0..3).map(|i| (moments[i] * rates[i]).powi(2)).sum();
    let e2: f64 = (0..3).map(|i| moments[i] * rates[i] * rates[i]).sum();
    let period = if l2 > e2 * i2 {
        let m = (i2 - i1) * (e2 * i3 - l2) / ((i3 - i2) * (l2 - e2 * i1));
        4.0 * elliptic_k(m) * (i1 * i2 * i3 / ((i3 - i2) * (l2 - e2 * i1))).sqrt()
    } else {
        let m = (i3 - i2) * (l2 - e2 * i1) / ((i2 - i1) * (e2 * i3 - l2));
        4.0 * elliptic_k(m) * (i1 * i2 * i3 / ((i2 - i1) * (e2 * i3 - l2))).sqrt()
    };
    period / 2.0
}

/// Euler's equations in principal axes, `I w_dot = (I w) x w`, by classical Runge-Kutta
/// with step `dt`. Returns the times at which the middle rate changes sign. The second
/// oracle for the flip interval (`ACCEPTANCE.md` section 1, "Reference integrators").
pub fn rk4_flip_times(moments: V3, rates: V3, t_end: f64, dt: f64) -> Vec<f64> {
    let rhs = |w: V3| {
        let t = cross([moments[0] * w[0], moments[1] * w[1], moments[2] * w[2]], w);
        [t[0] / moments[0], t[1] / moments[1], t[2] / moments[2]]
    };
    let (mut w, mut t, mut flips) = (rates, 0.0, Vec::new());
    while t < t_end {
        let k1 = rhs(w);
        let k2 = rhs(add(w, scale(k1, dt / 2.0)));
        let k3 = rhs(add(w, scale(k2, dt / 2.0)));
        let k4 = rhs(add(w, scale(k3, dt)));
        let next = add(
            w,
            scale(
                add(add(k1, scale(k2, 2.0)), add(scale(k3, 2.0), k4)),
                dt / 6.0,
            ),
        );
        if w[1] * next[1] < 0.0 {
            flips.push(t + dt * w[1] / (w[1] - next[1]));
        }
        (w, t) = (next, t + dt);
    }
    flips
}

/// The update rules a trajectory can be made with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    /// `MATH.md` 3.3: five rational turns about the principal axes; one turn about `w` for
    /// three equal moments. The reference.
    Splitting,
    /// The first text of `MATH.md` 3.3: the turns are about the body's axes, not its
    /// principal axes. Wrong when the two differ (review finding R9).
    SplittingBodyAxes,
    /// Explicit Euler on the gyroscopic term, then the exact turn by the new velocity.
    ExplicitEuler,
    /// Implicit Euler with one Newton step (E. Catto, "Physics for Game Programmers:
    /// Numerical Methods", GDC 2015), then the exact turn. `MATH.md` 3.3 gives the formula.
    ImplicitOneNewton,
    /// The angular velocity never changes: no gyroscopic term at all.
    ConstantVelocity,
    /// `q += h/2 (w, 0) q` and no normalisation.
    FirstOrderNoNormalise,
    /// The body turns by half the angle each step.
    HalfAngle,
}

fn solve3(m: M3, b: V3) -> V3 {
    let det = |a: M3| dot(a[0], cross(a[1], a[2]));
    let d = det(m);
    let mut out = [0.0; 3];
    for k in 0..3 {
        let mut mk = m;
        for row in 0..3 {
            mk[row][k] = b[row];
        }
        out[k] = det(mk) / d;
    }
    out
}

fn skew(v: V3) -> M3 {
    [[0.0, -v[2], v[1]], [v[2], 0.0, -v[0]], [-v[1], v[0], 0.0]]
}

/// One substep of free rotation.
pub fn step(rotor: &Rotor, s: Spin, model: Model) -> Spin {
    let h = rotor.h;
    let turn_world = |q: Q4, w: V3, time: f64| qnormalize(qmul(qexp(scale(w, time)), q));
    match model {
        Model::Splitting | Model::SplittingBodyAxes => {
            if model == Model::Splitting && rotor.equal_moments() {
                let t = scale(s.w, h / 2.0);
                let turned = qmul([t[0], t[1], t[2], 1.0], s.q);
                return Spin {
                    q: qnormalize(turned),
                    w: s.w,
                };
            }
            let mut p = rotor.momentum_principal(&s);
            let mut q = s.q;
            for (i, part) in [(0usize, 0.5), (1, 0.5), (2, 1.0), (1, 0.5), (0, 0.5)] {
                let t = part * h * p[i] / rotor.moments[i] / 2.0;
                let (cos, sin) = ((1.0 - t * t) / (1.0 + t * t), 2.0 * t / (1.0 + t * t));
                // P turns about axis i by minus the angle.
                let (j, k) = ((i + 1) % 3, (i + 2) % 3);
                (p[j], p[k]) = (p[j] * cos + p[k] * sin, -p[j] * sin + p[k] * cos);
                // The body turns by plus the angle about its own principal axis i.
                let axis = if model == Model::Splitting {
                    rotor.axes[i]
                } else {
                    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]][i]
                };
                let n = (1.0 + t * t).sqrt();
                q = qmul(
                    q,
                    [t * axis[0] / n, t * axis[1] / n, t * axis[2] / n, 1.0 / n],
                );
            }
            rotor.spin_from(qnormalize(q), p)
        }
        Model::ExplicitEuler => {
            let r = rotor.rates(&s);
            let m = rotor.moments;
            let torque = cross([m[0] * r[0], m[1] * r[1], m[2] * r[2]], r);
            let r2 = [
                r[0] + h * torque[0] / m[0],
                r[1] + h * torque[1] / m[1],
                r[2] + h * torque[2] / m[2],
            ];
            // A turn about `w` leaves `w` where it is, so the world velocity is `next.w`.
            let next = rotor.spin_from(s.q, [m[0] * r2[0], m[1] * r2[1], m[2] * r2[2]]);
            Spin {
                q: turn_world(s.q, next.w, h),
                w: next.w,
            }
        }
        Model::ImplicitOneNewton => {
            // f = h w x (I w); J = I + h (skew(w) I - skew(I w)); w <- w - J^-1 f.
            let r = rotor.rates(&s);
            let m = rotor.moments;
            let lw = [m[0] * r[0], m[1] * r[1], m[2] * r[2]];
            let f = scale(cross(r, lw), h);
            let (sw, sl) = (skew(r), skew(lw));
            let mut jac = [[0.0; 3]; 3];
            for row in 0..3 {
                for col in 0..3 {
                    jac[row][col] = if row == col { m[col] } else { 0.0 }
                        + h * (sw[row][col] * m[col] - sl[row][col]);
                }
            }
            let r2 = sub(r, solve3(jac, f));
            let next = rotor.spin_from(s.q, [m[0] * r2[0], m[1] * r2[1], m[2] * r2[2]]);
            Spin {
                q: turn_world(s.q, next.w, h),
                w: next.w,
            }
        }
        Model::ConstantVelocity => Spin {
            q: turn_world(s.q, s.w, h),
            w: s.w,
        },
        Model::FirstOrderNoNormalise => {
            let d = qmul([s.w[0], s.w[1], s.w[2], 0.0], s.q);
            let q = [
                s.q[0] + 0.5 * h * d[0],
                s.q[1] + 0.5 * h * d[1],
                s.q[2] + 0.5 * h * d[2],
                s.q[3] + 0.5 * h * d[3],
            ];
            Spin { q, w: s.w }
        }
        Model::HalfAngle => Spin {
            q: turn_world(s.q, s.w, h / 2.0),
            w: s.w,
        },
    }
}

/// The state after every tick, `ticks` of them.
pub fn run(rotor: &Rotor, start: Spin, ticks: usize, model: Model) -> Vec<Spin> {
    let mut s = start;
    let mut out = Vec::with_capacity(ticks);
    for _ in 0..ticks {
        for _ in 0..rotor.substeps {
            s = step(rotor, s, model);
        }
        out.push(s);
    }
    out
}

/// The times at which the middle-axis rate changes sign, by linear interpolation between
/// ticks. `states[k]` is the state after tick `k + 1`.
pub fn flip_times(rotor: &Rotor, start: &Spin, states: &[Spin]) -> Vec<f64> {
    let tick = rotor.h * f64::from(rotor.substeps);
    let mut before = rotor.rates(start)[1];
    let mut flips = Vec::new();
    for (k, s) in states.iter().enumerate() {
        let after = rotor.rates(s)[1];
        if before * after < 0.0 {
            flips.push((k as f64 + before / (before - after)) * tick);
        }
        before = after;
    }
    flips
}

/// The pass rule of AT-03-04: the middle-axis rate changes sign at least `intervals + 1`
/// times, and each of the first `intervals` times between sign changes is the closed form
/// within `tol`. AT-03-04 asks for four intervals. Returns the largest error.
pub fn flip_rule(
    rotor: &Rotor,
    start: &Spin,
    states: &[Spin],
    tol: f64,
    intervals: usize,
) -> Result<f64, String> {
    let want = flip_interval(rotor.moments, rotor.rates(start));
    let flips = flip_times(rotor, start, states);
    if flips.len() < intervals + 1 {
        return Err(format!(
            "{} sign changes of the middle-axis rate; {} are needed",
            flips.len(),
            intervals + 1
        ));
    }
    let mut worst: f64 = 0.0;
    for k in 0..intervals {
        let error = ((flips[k + 1] - flips[k]) - want).abs() / want;
        worst = worst.max(error);
        if !within(error, tol) {
            return Err(format!(
                "interval {} is {} s, closed form {want} s, off by {:.4}% (allowed {:.2}%)",
                k + 1,
                flips[k + 1] - flips[k],
                100.0 * error,
                100.0 * tol
            ));
        }
    }
    Ok(worst)
}

/// The limits of AT-03-05.
#[derive(Clone, Copy, Debug)]
pub struct ConservationLimits {
    pub energy: f64,
    pub momentum_size: f64,
    pub momentum_angle: f64,
}

/// The pass rule of AT-03-05: at every tick the energy, the size of the world angular
/// momentum and its direction are within the limits of their starting values.
pub fn conservation_rule(
    rotor: &Rotor,
    start: &Spin,
    states: &[Spin],
    limits: &ConservationLimits,
) -> Result<(), String> {
    let e0 = rotor.energy(start);
    let l0 = rotor.momentum_world(start);
    for (k, s) in states.iter().enumerate() {
        let e = rotor.energy(s);
        if !within((e / e0 - 1.0).abs(), limits.energy) {
            return Err(format!(
                "tick {}: energy changed by {:.4}%",
                k + 1,
                100.0 * (e / e0 - 1.0)
            ));
        }
        let l = rotor.momentum_world(s);
        if !within((norm(l) / norm(l0) - 1.0).abs(), limits.momentum_size) {
            return Err(format!(
                "tick {}: size of the angular momentum changed by {:.4}%",
                k + 1,
                100.0 * (norm(l) / norm(l0) - 1.0)
            ));
        }
        let angle = norm(cross(l, l0)).atan2(dot(l, l0));
        if !within(angle, limits.momentum_angle) {
            return Err(format!(
                "tick {}: the angular momentum turned by {:.4} degrees",
                k + 1,
                angle.to_degrees()
            ));
        }
    }
    Ok(())
}

/// The limits of AT-03-06.
#[derive(Clone, Copy, Debug)]
pub struct OrientationLimits {
    pub length: f64,
    pub angle_share: f64,
    pub angle_floor: f64,
}

/// The pass rule of AT-03-06 for a body with three equal moments and angular velocity
/// `w`: every stored quaternion has length 1 within `limits.length`, and the rotation
/// turned so far, summed tick by tick as a rotation vector so that whole turns are
/// counted, differs from `w t` by at most `angle_share (|w| h)^2` of the angle `|w| t`
/// plus `angle_floor`.
pub fn orientation_rule(
    w: V3,
    h: f64,
    substeps: u32,
    start: Q4,
    orientations: &[Q4],
    limits: &OrientationLimits,
) -> Result<(), String> {
    let (length_tol, angle_share, angle_floor) =
        (limits.length, limits.angle_share, limits.angle_floor);
    let mut turned = [0.0; 3];
    let mut before = start;
    for (k, q) in orientations.iter().enumerate() {
        if !within((qlen(*q) - 1.0).abs(), length_tol) {
            return Err(format!("tick {}: quaternion length {}", k + 1, qlen(*q)));
        }
        turned = add(
            turned,
            qlog(qmul(qnormalize(*q), qconj(qnormalize(before)))),
        );
        before = *q;
        let t = (k as f64 + 1.0) * h * f64::from(substeps);
        let angle = norm(w) * t;
        let allowed = angle_share * (norm(w) * h).powi(2) * angle + angle_floor;
        let error = norm(sub(turned, scale(w, t)));
        if !within(error, allowed) {
            return Err(format!(
                "tick {}: turned {:?} rad, expected {:?} rad, off by {error:e} rad (allowed {allowed:e})",
                k + 1,
                turned,
                scale(w, t)
            ));
        }
    }
    Ok(())
}
```

### acceptance/tests/support/p03_rng.rs

```
//! The acceptance crate's own seeded generator (`docs/spec/ACCEPTANCE.md` section 1,
//! "Ranges"). It is not the engine's and uses nothing from it.
//!
//! Algorithm: SplitMix64 (Steele, Lea and Flood, "Fast splittable pseudorandom number
//! generators", OOPSLA 2014; the constants are the ones of that paper's `mix64`).

/// The three fixed seeds every test runs. Arbitrary numbers, fixed here.
pub const SEEDS: [u64; 3] = [
    0x0003_5EED_0000_0001,
    0x0003_5EED_0000_0002,
    0x0003_5EED_0000_0003,
];

/// The fixed seeds, plus one more from the environment variable `PHYS_ACCEPT_SEED` if it is
/// set (decimal, or hexadecimal with `0x`). The gate review sets it to a value that is in
/// no file. A value that is not a number is an error, never silently ignored.
pub fn seeds() -> Vec<u64> {
    let mut all = SEEDS.to_vec();
    if let Ok(text) = std::env::var("PHYS_ACCEPT_SEED") {
        let text = text.trim();
        let parsed = match text.strip_prefix("0x") {
            Some(hex) => u64::from_str_radix(hex, 16),
            None => text.parse::<u64>(),
        };
        match parsed {
            Ok(seed) => all.push(seed),
            Err(_) => panic!("PHYS_ACCEPT_SEED is not a number: {text:?}"),
        }
    }
    all
}

/// One stream of numbers. `stream` keeps the tests of one seed apart.
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64, stream: u64) -> Rng {
        let mut rng = Rng {
            state: seed ^ stream.wrapping_mul(0xD6E8_FEB8_6659_FD93),
        };
        rng.next_u64();
        rng
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform in `[lo, hi)`.
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    /// Uniform in the logarithm, for ranges that span decades. `0 < lo <= hi`.
    pub fn log_range(&mut self, lo: f64, hi: f64) -> f64 {
        (lo.ln() + (hi.ln() - lo.ln()) * self.unit())
            .exp()
            .clamp(lo, hi)
    }

    /// Uniform integer in `[lo, hi]`, both ends included.
    pub fn int(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next_u64() % ((hi - lo + 1) as u64)) as i64
    }

    /// An integer in `[lo, hi]`, uniform in the logarithm (small values are common).
    pub fn log_int(&mut self, lo: i64, hi: i64) -> i64 {
        let x = self.log_range(lo as f64 + 0.5, hi as f64 + 1.5) - 0.5;
        (x.floor() as i64).clamp(lo, hi)
    }

    /// `-1.0` or `1.0`.
    pub fn sign(&mut self) -> f64 {
        if self.next_u64() & 1 == 0 { -1.0 } else { 1.0 }
    }

    /// A direction, uniform on the sphere (rejection from the cube).
    pub fn unit_vec(&mut self) -> [f64; 3] {
        loop {
            let v = [
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            ];
            let n2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
            if n2 > 1e-4 && n2 <= 1.0 {
                let n = n2.sqrt();
                return [v[0] / n, v[1] / n, v[2] / n];
            }
        }
    }

    /// A rotation, uniform over all rotations (rejection from the 4-cube), as `x, y, z, w`.
    pub fn quat(&mut self) -> [f64; 4] {
        loop {
            let q = [
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            ];
            let n2 = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
            if n2 > 1e-4 && n2 <= 1.0 {
                let n = n2.sqrt();
                return [q[0] / n, q[1] / n, q[2] / n, q[3] / n];
            }
        }
    }
}

/// Draws the parameters of case number `case`, with the corner values of every range
/// always included (`ACCEPTANCE.md` section 1): case 0 takes the low end of every range,
/// case 1 the high end, case `2 + 2 s` the low end of the range drawn `s`-th and case
/// `3 + 2 s` its high end, with every other range random.
pub struct Draw<'a> {
    rng: &'a mut Rng,
    case: usize,
    slot: usize,
}

impl<'a> Draw<'a> {
    pub fn new(rng: &'a mut Rng, case: usize) -> Draw<'a> {
        Draw { rng, case, slot: 0 }
    }

    fn corner(&mut self) -> Option<bool> {
        let slot = self.slot;
        self.slot += 1;
        match self.case {
            0 => Some(false),
            1 => Some(true),
            c if c == 2 + 2 * slot => Some(false),
            c if c == 3 + 2 * slot => Some(true),
            _ => None,
        }
    }

    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        match self.corner() {
            Some(false) => lo,
            Some(true) => hi,
            None => self.rng.range(lo, hi),
        }
    }

    pub fn log_range(&mut self, lo: f64, hi: f64) -> f64 {
        match self.corner() {
            Some(false) => lo,
            Some(true) => hi,
            None => self.rng.log_range(lo, hi),
        }
    }

    pub fn int(&mut self, lo: i64, hi: i64) -> i64 {
        match self.corner() {
            Some(false) => lo,
            Some(true) => hi,
            None => self.rng.int(lo, hi),
        }
    }

    pub fn log_int(&mut self, lo: i64, hi: i64) -> i64 {
        match self.corner() {
            Some(false) => lo,
            Some(true) => hi,
            None => self.rng.log_int(lo, hi),
        }
    }

    /// The generator itself, for values that have no range with corners (directions,
    /// rotations, signs).
    pub fn rng(&mut self) -> &mut Rng {
        self.rng
    }
}
```

### acceptance/tests/support/p03_scenes.rs

```
//! Worlds built through the engine's public API, shared by the Phase 3 tests: the scenes
//! of AT-03-01, 04, 05, 06, 07, 08, 11 and 13, which AT-03-09 hashes and AT-03-10 counts
//! allocations in.
//!
//! This is a helper, not an oracle. It builds, steps and reads. Every expected value comes
//! from `p03_rigid.rs` and `p03_mass.rs`, which import nothing from the engine.

use super::image;
use super::mass::{self, Geom, Part, Principal};
use super::num::*;
use super::rigid::{self, ConservationLimits, FallCase, OrientationLimits, Rotor, Spin};
use super::rng::{Draw, Rng};
use phys_world::{
    AssetId, AssetTable, BodyDesc, BodyHandle, BodyType, Capacities, Material, PhysError, Quat,
    RollbackSnapshot, ShapeDesc, ShapeHandle, ShapeKind, Vec3, WakeMode, World, WorldConfig,
};

pub fn vec3(v: V3) -> Vec3 {
    Vec3 {
        x: v[0] as f32,
        y: v[1] as f32,
        z: v[2] as f32,
    }
}

pub fn quat(q: Q4) -> Quat {
    Quat {
        x: q[0] as f32,
        y: q[1] as f32,
        z: q[2] as f32,
        w: q[3] as f32,
    }
}

pub fn v3(v: Vec3) -> V3 {
    [f64::from(v.x), f64::from(v.y), f64::from(v.z)]
}

pub fn q4(q: Quat) -> Q4 {
    [
        f64::from(q.x),
        f64::from(q.y),
        f64::from(q.z),
        f64::from(q.w),
    ]
}

/// "Tests run at 60 Hz and 120 Hz ticks unless they list other rates" (`ACCEPTANCE.md`
/// section 1). A test whose step is "defaults" runs at both.
pub const DEFAULT_RATES_HZ: [u32; 2] = [60, 120];

/// One tick of `1 / rate_hz` seconds in whole nanoseconds, rounded to nearest: 16,666,667
/// at 60 Hz, as `docs/spec/ACCEPTANCE.md` KT-3 part A writes it.
pub fn tick_nanos(rate_hz: u32) -> u64 {
    (1_000_000_000 + u64::from(rate_hz) / 2) / u64::from(rate_hz)
}

/// The substep the engine must step with (`docs/DECISIONS.md` D-033): the tick in
/// nanoseconds over `1e9 * substeps`, divided in `f64` and rounded to `f32`. Written here
/// from the definition; `new_world` compares the engine's own value with it.
pub fn expected_h(tick_nanos: u64, substeps: u32) -> f32 {
    (tick_nanos as f64 / (1.0e9 * f64::from(substeps))) as f32
}

// Starting from the engine's defaults keeps these tests compiling when a later phase adds
// a field. The helper functions avoid a struct literal that names every field.
fn default_config() -> WorldConfig {
    WorldConfig::default()
}

fn default_capacities() -> Capacities {
    Capacities::default()
}

fn default_material() -> Material {
    Material::default()
}

pub fn default_shape() -> ShapeDesc {
    ShapeDesc::default()
}

/// The substep count a world gets when the test asks for none: "the engine default at the
/// time" (`ACCEPTANCE.md` section 1). A test reads it here and never assumes one.
pub fn default_substeps() -> u32 {
    default_config().substeps
}

pub fn capacities(bodies: u32, shapes: u32, assets: u32) -> Capacities {
    let mut caps = default_capacities();
    caps.bodies = bodies;
    caps.shapes = shapes;
    caps.assets = assets;
    caps
}

pub fn material(static_friction: f32, kinetic_friction: f32, restitution: f32) -> Material {
    let mut m = default_material();
    m.static_friction = static_friction;
    m.kinetic_friction = kinetic_friction;
    m.restitution = restitution;
    m
}

/// A configuration with the engine's default substeps unless `substeps` is given.
pub fn config(
    tick_nanos: u64,
    substeps: Option<u32>,
    gravity: V3,
    caps: Capacities,
) -> WorldConfig {
    let mut config = default_config();
    config.tick_nanos = tick_nanos;
    config.gravity = vec3(gravity);
    config.capacities = caps;
    if let Some(n) = substeps {
        config.substeps = n;
    }
    config
}

/// Makes a world and checks that it steps with the substep the configuration defines:
/// an engine with a hard-coded step fails here, in every test that steps.
pub fn new_world(config: &WorldConfig) -> World {
    let world = World::new(config).expect("World::new refused a valid configuration");
    let substeps = world.config().substeps;
    assert!(substeps >= 1, "the world reports {substeps} substeps");
    let want = expected_h(config.tick_nanos, substeps);
    let got = world.substep_seconds();
    assert_eq!(
        got.to_bits(),
        want.to_bits(),
        "substep_seconds() is {got:e}; tick {} ns over {substeps} substeps is {want:e}",
        config.tick_nanos
    );
    world
}

/// The substep of a world as the exact `f64` of its `f32`.
pub fn h_of(world: &World) -> f64 {
    f64::from(world.substep_seconds())
}

pub fn shape_desc(part: &Part, asset: Option<AssetId>) -> ShapeDesc {
    let kind = match &part.geom {
        Geom::Sphere { radius } => ShapeKind::Sphere {
            radius: *radius as f32,
        },
        Geom::Box { half } => ShapeKind::Box {
            half_extents: vec3(*half),
        },
        Geom::Capsule {
            half_height,
            radius,
        } => ShapeKind::Capsule {
            half_height: *half_height as f32,
            radius: *radius as f32,
        },
        Geom::Hull { .. } => ShapeKind::Hull {
            asset: asset.expect("a hull part needs an asset"),
        },
    };
    ShapeDesc {
        kind,
        local_position: vec3(part.pos),
        local_rotation: quat(part.rot),
        density: part.density as f32,
        ..ShapeDesc::default()
    }
}

/// Attaches the parts to a body. A hull part is registered first under the next asset ID.
pub fn attach(
    world: &mut World,
    body: BodyHandle,
    parts: &[Part],
    next_asset: &mut AssetId,
) -> Vec<ShapeHandle> {
    let mut shapes = Vec::new();
    for part in parts {
        let asset = if let Geom::Hull { points } = &part.geom {
            let id = *next_asset;
            *next_asset += 1;
            let points: Vec<Vec3> = points.iter().map(|p| vec3(*p)).collect();
            world
                .register_hull(id, &points)
                .expect("register_hull refused a valid hull");
            Some(id)
        } else {
            None
        };
        shapes.push(
            world
                .create_shape(body, &shape_desc(part, asset))
                .expect("create_shape refused a valid shape"),
        );
    }
    shapes
}

/// Where a body starts: its origin, rotation, the velocity of its centre of mass and its
/// angular velocity, all in world axes.
#[derive(Clone, Copy, Debug)]
pub struct Start {
    pub position: V3,
    pub rotation: Q4,
    pub linear_velocity: V3,
    pub angular_velocity: V3,
}

/// Makes a dynamic body, attaches the parts, then sets the velocities. The velocities are
/// set last, when the centre of mass is known, so that nothing depends on what a shape
/// added later does to a velocity given earlier.
pub fn spawn(
    world: &mut World,
    parts: &[Part],
    start: &Start,
    next_asset: &mut AssetId,
) -> BodyHandle {
    spawn_from(world, BodyDesc::default(), parts, start, next_asset)
}

/// As `spawn`, with the other fields of the body taken from `desc`.
pub fn spawn_from(
    world: &mut World,
    mut desc: BodyDesc,
    parts: &[Part],
    start: &Start,
    next_asset: &mut AssetId,
) -> BodyHandle {
    desc.position = vec3(start.position);
    desc.rotation = quat(start.rotation);
    let body = world
        .create_body(&desc)
        .expect("create_body refused a valid body");
    attach(world, body, parts, next_asset);
    let mut state = world.body_state(body).expect("body_state");
    state.linear_velocity = vec3(start.linear_velocity);
    state.angular_velocity = vec3(start.angular_velocity);
    world
        .set_body_state(body, &state, WakeMode::Wake)
        .expect("set_body_state refused valid velocities");
    body
}

/// The mass properties the engine reports for a body, with its principal axes as vectors.
pub fn reported(world: &World, body: BodyHandle) -> Principal {
    let m = world
        .body_mass_properties(body)
        .expect("body_mass_properties of a body with shapes");
    let r = qmat(qnormalize(q4(m.principal_rotation)));
    let axis = |j: usize| [r[0][j], r[1][j], r[2][j]];
    Principal {
        mass: f64::from(m.mass),
        center: v3(m.center),
        moments: v3(m.principal_moments),
        axes: [axis(0), axis(1), axis(2)],
    }
}

/// The portable image of a world, through the two calls a host makes: one with no room,
/// which must say how much is needed, and one with exactly that much.
pub fn image_of(world: &World) -> Vec<u8> {
    let needed = match world.write_image(&mut []) {
        Err(PhysError::BufferTooSmall { needed }) => needed as usize,
        other => panic!("write_image into an empty buffer gave {other:?}, expected BufferTooSmall"),
    };
    let mut bytes = vec![0u8; needed];
    let written = world
        .write_image(&mut bytes)
        .expect("write_image refused a buffer of the size it asked for");
    assert_eq!(
        written, needed,
        "write_image wrote another length than it asked for"
    );
    bytes
}

pub fn hash_of(world: &World) -> u64 {
    world.state_hash().expect("state_hash of a healthy world")
}

/// A world that a test steps: inputs before each tick, a look after it.
pub trait Scene {
    fn world(&mut self) -> &mut World;
    fn before_tick(&mut self) {}
    fn after_tick(&mut self) {}
}

pub fn plain_step(world: &mut World) {
    world.step().expect("World::step failed on a valid world");
}

/// Runs `ticks` ticks. `stepper` makes the one call of `World::step()`; the tests that
/// hash or count pass their own.
pub fn drive(scene: &mut dyn Scene, ticks: u64, stepper: &mut dyn FnMut(&mut World)) {
    for _ in 0..ticks {
        scene.before_tick();
        stepper(scene.world());
        scene.after_tick();
    }
}

// ---------------------------------------------------------------- AT-03-01

/// The ranges of AT-03-01.
#[derive(Clone, Copy, Debug)]
pub struct FallParams {
    pub g: f64,
    pub v0: f64,
    pub y0: f64,
    pub x0: f64,
    pub z0: f64,
    pub seconds: f64,
}

fn r32(x: f64) -> f64 {
    f64::from(x as f32)
}

fn r32v(v: V3) -> V3 {
    [r32(v[0]), r32(v[1]), r32(v[2])]
}

/// g 1 to 20, v0 and y0 -10 to 10, up to 4 s. The shortest run is a quarter of a second.
pub fn gen_fall(d: &mut Draw) -> FallParams {
    let g = r32(d.range(1.0, 20.0));
    let v0 = r32(d.range(-10.0, 10.0));
    let y0 = r32(d.range(-10.0, 10.0));
    let seconds = d.range(0.25, 4.0);
    let rng = d.rng();
    FallParams {
        g,
        v0,
        y0,
        x0: r32(rng.range(-10.0, 10.0)),
        z0: r32(rng.range(-10.0, 10.0)),
        seconds,
    }
}

pub fn fall_ticks(p: &FallParams, rate_hz: u32) -> u32 {
    ((p.seconds * f64::from(rate_hz)).round() as u32).max(1)
}

/// The case as the oracle sees it, for a given substep count.
pub fn fall_case(p: &FallParams, rate_hz: u32, substeps: u32, ticks: u32) -> FallCase {
    let h = f64::from(expected_h(tick_nanos(rate_hz), substeps));
    FallCase {
        g: p.g,
        v0: p.v0,
        y0: p.y0,
        h,
        substeps,
        ticks,
    }
}

/// One dynamic sphere falling, no contacts, damping at its default.
pub struct FallScene {
    world: World,
    body: BodyHandle,
    start: (u32, u32),
    pub case: FallCase,
    pub heights: Vec<f64>,
    pub sideways: Option<String>,
}

impl FallScene {
    pub fn new(p: &FallParams, rate_hz: u32, ticks: u32) -> FallScene {
        let mut world = new_world(&config(
            tick_nanos(rate_hz),
            None,
            [0.0, -p.g, 0.0],
            capacities(4, 4, 1),
        ));
        let case = fall_case(p, rate_hz, world.config().substeps, ticks);
        let parts = mass::single(Geom::Sphere { radius: 0.5 }, 1000.0);
        let start = Start {
            position: [p.x0, p.y0, p.z0],
            rotation: IDENTITY_Q,
            linear_velocity: [0.0, p.v0, 0.0],
            angular_velocity: [0.0; 3],
        };
        let body = spawn(&mut world, &parts, &start, &mut 1);
        let start = ((p.x0 as f32).to_bits(), (p.z0 as f32).to_bits());
        FallScene {
            world,
            body,
            start,
            case,
            heights: Vec::new(),
            sideways: None,
        }
    }

    /// AT-03-01's rule after every tick; and nothing may move the body sideways.
    pub fn check(&self) -> Result<(), String> {
        if let Some(problem) = &self.sideways {
            return Err(problem.clone());
        }
        rigid::fall_rule(&rigid::fall_table(&self.case), &self.heights)
    }
}

impl Scene for FallScene {
    fn world(&mut self) -> &mut World {
        &mut self.world
    }

    fn after_tick(&mut self) {
        let state = self.world.body_state(self.body).expect("body_state");
        self.heights.push(f64::from(state.position.y));
        if (state.position.x.to_bits(), state.position.z.to_bits()) != self.start
            && self.sideways.is_none()
        {
            self.sideways = Some(format!(
                "tick {}: x and z are ({}, {}), and no force acts along them",
                self.heights.len(),
                state.position.x,
                state.position.z
            ));
        }
    }
}

// ---------------------------------------------------------------- AT-03-04, 05, 06

/// A free body for the rotation tests: its parts, starting rotation and world angular
/// velocity.
#[derive(Clone, Debug)]
pub struct RotorSpec {
    pub parts: Vec<Part>,
    pub q0: Q4,
    pub w0: V3,
}

/// The thinnest side of an AT-03-04 box is at least this share of its longest.
pub const FLIP_THINNEST: f64 = 1.0 / 50.0;

/// The largest `I3 / I2` a solid body can have for a given `I2 / I1`. Principal moments
/// obey `I1 + I2 >= I3` (the triangle rule for moments of inertia), so the square of
/// ranges in AT-03-04 is not all reachable. This bound keeps a box's thinnest side at
/// `FLIP_THINNEST` of its longest.
pub fn flip_ratio_limit(r21: f64) -> f64 {
    let k = FLIP_THINNEST * FLIP_THINNEST;
    ((1.0 + k) + (1.0 - k) * r21) / ((1.0 + k) * r21)
}

/// AT-03-04: a box with `I2 / I1` from 1.3 to 2.5 and `I3 / I2` from 1.3 to the limit
/// above, attached with a random local rotation, spun at 2 to 10 rad/s about its middle
/// axis with 10% to 30% of that on each other axis.
pub fn gen_flip(d: &mut Draw) -> RotorSpec {
    let r21 = d.range(1.3, 2.5);
    let r32 = d.range(1.3, flip_ratio_limit(r21).min(2.5));
    let spin = d.range(2.0, 10.0);
    let wobble1 = d.range(0.10, 0.30);
    let wobble3 = d.range(0.10, 0.30);
    let (i1, i2, i3) = (1.0, r21, r21 * r32);
    // Full sides a > b > c with I1 = m (b^2 + c^2) / 12 and so on.
    let sides = [
        (i2 + i3 - i1).sqrt(),
        (i1 + i3 - i2).sqrt(),
        (i1 + i2 - i3).sqrt(),
    ];
    let rng = d.rng();
    let longest_half = rng.range(0.1, 1.0);
    let half = r32v(scale(sides, longest_half / sides[0]));
    let local = mass::rot32(rng.quat());
    let q0 = mass::rot32(rng.quat());
    let rates = [
        rng.sign() * wobble1 * spin,
        spin,
        rng.sign() * wobble3 * spin,
    ];
    let w_body = mat_vec(qmat(qnormalize(local)), rates);
    let w0 = r32v(mat_vec(qmat(qnormalize(q0)), w_body));
    let parts = vec![Part {
        geom: Geom::Box { half },
        pos: [0.0; 3],
        rot: local,
        density: 1000.0,
    }];
    RotorSpec { parts, q0, w0 }
}

/// AT-03-05's extra bodies: symmetric tops (a box with two equal sides, a capsule) and
/// bodies with three equal moments (a sphere, a cube), spun at 2 to 10 rad/s about any
/// axis.
pub fn gen_top(d: &mut Draw) -> RotorSpec {
    let spin = d.range(2.0, 10.0);
    let shape = d.int(0, 3);
    let rng = d.rng();
    let size = rng.range(0.1, 1.0);
    let other = size * rng.range(0.3, 0.9);
    let geom = match shape {
        0 => Geom::Box {
            half: r32v([size, other, other]),
        },
        1 => Geom::Capsule {
            half_height: r32(size),
            radius: r32(other),
        },
        2 => Geom::Sphere { radius: r32(size) },
        _ => Geom::Box {
            half: r32v([size, size, size]),
        },
    };
    let local = mass::rot32(rng.quat());
    let q0 = mass::rot32(rng.quat());
    let w0 = r32v(scale(rng.unit_vec(), spin));
    RotorSpec {
        parts: vec![Part {
            geom,
            pos: [0.0; 3],
            rot: local,
            density: 1000.0,
        }],
        q0,
        w0,
    }
}

/// AT-03-06: a sphere or a cube, angular velocity 0.1 to 50 rad/s about any axis.
pub fn gen_equal(d: &mut Draw) -> RotorSpec {
    let spin = d.log_range(0.1, 50.0);
    let rng = d.rng();
    let size = r32(rng.range(0.1, 1.0));
    let geom = if rng.int(0, 1) == 0 {
        Geom::Sphere { radius: size }
    } else {
        Geom::Box { half: [size; 3] }
    };
    let local = mass::rot32(rng.quat());
    let q0 = mass::rot32(rng.quat());
    let w0 = r32v(scale(rng.unit_vec(), spin));
    RotorSpec {
        parts: vec![Part {
            geom,
            pos: [0.0; 3],
            rot: local,
            density: 1000.0,
        }],
        q0,
        w0,
    }
}

/// The oracle's view of a rotor spec for a given step.
pub fn rotor_of(spec: &RotorSpec, h: f64, substeps: u32) -> (Rotor, Spin) {
    let rotor = Rotor::new(mass::body_props(&spec.parts).inertia, h, substeps);
    (
        rotor,
        Spin {
            q: qnormalize(spec.q0),
            w: spec.w0,
        },
    )
}

/// One free body, no gravity.
pub struct RotorScene {
    world: World,
    body: BodyHandle,
    pub rotor: Rotor,
    pub start: Spin,
    pub states: Vec<Spin>,
}

impl RotorScene {
    pub fn new(spec: &RotorSpec, tick_nanos: u64, substeps: Option<u32>) -> RotorScene {
        let mut world = new_world(&config(tick_nanos, substeps, [0.0; 3], capacities(4, 4, 1)));
        let (rotor, start) = rotor_of(spec, h_of(&world), world.config().substeps);
        let begin = Start {
            position: [0.0; 3],
            rotation: spec.q0,
            linear_velocity: [0.0; 3],
            angular_velocity: spec.w0,
        };
        let body = spawn(&mut world, &spec.parts, &begin, &mut 1);
        RotorScene {
            world,
            body,
            rotor,
            start,
            states: Vec::new(),
        }
    }

    pub fn tick_seconds(&self) -> f64 {
        self.rotor.h * f64::from(self.rotor.substeps)
    }

    pub fn check_flip(&self, tol: f64, intervals: usize) -> Result<f64, String> {
        rigid::flip_rule(&self.rotor, &self.start, &self.states, tol, intervals)
    }

    pub fn check_conservation(&self, limits: &ConservationLimits) -> Result<(), String> {
        rigid::conservation_rule(&self.rotor, &self.start, &self.states, limits)
    }

    pub fn check_orientation(&self, limits: &OrientationLimits) -> Result<(), String> {
        let orientations: Vec<Q4> = self.states.iter().map(|s| s.q).collect();
        rigid::orientation_rule(
            self.start.w,
            self.rotor.h,
            self.rotor.substeps,
            self.start.q,
            &orientations,
            limits,
        )
    }
}

impl Scene for RotorScene {
    fn world(&mut self) -> &mut World {
        &mut self.world
    }

    fn after_tick(&mut self) {
        let state = self.world.body_state(self.body).expect("body_state");
        self.states.push(Spin {
            q: q4(state.rotation),
            w: v3(state.angular_velocity),
        });
    }
}

// ---------------------------------------------------------------- AT-03-07

/// 50 bodies in free flight with forces that depend on the tick number alone.
pub struct FlightScene {
    world: World,
    bodies: Vec<BodyHandle>,
    /// Mass and reach of each body by the oracle, to give the scripted pushes a size that
    /// suits the body: an acceleration of up to 50 m/s^2 and 20 rad/s^2.
    sizes: Vec<(f64, f64)>,
    seed: u64,
}

pub const FLIGHT_BODIES: usize = 50;

impl FlightScene {
    pub fn new(seed: u64, rate_hz: u32) -> FlightScene {
        let mut rng = Rng::new(seed, 0x0307_0001);
        let mut world = new_world(&config(
            tick_nanos(rate_hz),
            None,
            [0.0, -9.81, 0.0],
            capacities(64, 64, 1),
        ));
        let (mut bodies, mut sizes) = (Vec::new(), Vec::new());
        for case in 0..FLIGHT_BODIES {
            let mut d = Draw::new(&mut rng, case + 1000);
            let geom = match d.rng().int(0, 2) {
                0 => mass::gen_sphere(&mut d),
                1 => mass::gen_box(&mut d),
                _ => mass::gen_capsule(&mut d),
            };
            let density = mass::gen_density(&mut d);
            let rng = d.rng();
            let start = Start {
                position: r32v(scale(rng.unit_vec(), rng.range(0.0, 20.0))),
                rotation: mass::rot32(rng.quat()),
                linear_velocity: r32v(scale(rng.unit_vec(), rng.range(0.0, 5.0))),
                angular_velocity: r32v(scale(rng.unit_vec(), rng.range(0.0, 5.0))),
            };
            let parts = mass::single(geom, density);
            let props = mass::body_props(&parts);
            sizes.push((props.mass, mass::body_radius(&parts, props.center)));
            bodies.push(spawn(&mut world, &parts, &start, &mut 1));
        }
        FlightScene {
            world,
            bodies,
            sizes,
            seed,
        }
    }

    pub fn tick(&self) -> u64 {
        self.world.tick()
    }

    pub fn hash(&self) -> u64 {
        hash_of(&self.world)
    }
}

impl Scene for FlightScene {
    fn world(&mut self) -> &mut World {
        &mut self.world
    }

    /// Eight forces and two torques, a function of the seed and the tick number only.
    fn before_tick(&mut self) {
        let mut rng = Rng::new(self.seed, 0x0307_1000_0000 + self.world.tick());
        for k in 0..10 {
            let index = rng.int(0, FLIGHT_BODIES as i64 - 1) as usize;
            let (body, (mass, reach)) = (self.bodies[index], self.sizes[index]);
            let direction = rng.unit_vec();
            if k < 8 {
                let force = vec3(scale(direction, mass * rng.range(0.0, 50.0)));
                let at = self.world.body_state(body).expect("body_state").position;
                self.world
                    .apply_force(body, force, at)
                    .expect("apply_force");
            } else {
                let torque = vec3(scale(
                    direction,
                    mass * reach * reach * rng.range(0.0, 20.0),
                ));
                self.world.apply_torque(body, torque).expect("apply_torque");
            }
        }
    }
}

// ---------------------------------------------------------------- AT-03-08

/// What the host must keep next to a snapshot: the handles it holds.
#[derive(Clone, Debug)]
pub struct Host {
    pub bodies: Vec<BodyHandle>,
    pub shapes: Vec<Vec<ShapeHandle>>,
}

/// A random world with forces, sleeping flags and changed properties.
pub struct StateScene {
    pub world: World,
    pub host: Host,
    pub seed: u64,
    pub assets: AssetTable,
    pub caps: Capacities,
}

const STATE_HULLS: u64 = 2;

fn state_shape(rng: &mut Rng) -> ShapeDesc {
    let size = rng.range(0.05, 1.0) as f32;
    let other = size * rng.range(0.3, 1.0) as f32;
    let kind = match rng.int(0, 3) {
        0 => ShapeKind::Sphere { radius: size },
        1 => ShapeKind::Box {
            half_extents: Vec3 {
                x: size,
                y: other,
                z: other,
            },
        },
        2 => ShapeKind::Capsule {
            half_height: size,
            radius: other,
        },
        _ => ShapeKind::Hull {
            asset: 1 + rng.next_u64() % STATE_HULLS,
        },
    };
    let static_friction = rng.range(0.05, 1.2) as f32;
    let mut desc = default_shape();
    desc.kind = kind;
    desc.local_position = vec3(scale(rng.unit_vec(), rng.range(0.0, 0.5)));
    desc.local_rotation = quat(mass::rot32(rng.quat()));
    desc.density = rng.range(100.0, 5000.0) as f32;
    desc.material = material(
        static_friction,
        static_friction * rng.range(0.2, 1.0) as f32,
        rng.range(0.05, 0.95) as f32,
    );
    desc
}

fn state_body(world: &mut World, host: &mut Host, rng: &mut Rng, slot: Option<usize>) {
    let body_type = match rng.int(0, 9) {
        0 => BodyType::Static,
        1 => BodyType::Kinematic,
        _ => BodyType::Dynamic,
    };
    let desc = BodyDesc {
        body_type,
        position: vec3(scale(rng.unit_vec(), rng.range(0.0, 20.0))),
        rotation: quat(mass::rot32(rng.quat())),
        gravity_scale: rng.range(-2.0, 2.0) as f32,
        linear_damping: if rng.int(0, 1) == 0 {
            0.0
        } else {
            rng.range(0.0, 2.0) as f32
        },
        angular_damping: if rng.int(0, 1) == 0 {
            0.0
        } else {
            rng.range(0.0, 2.0) as f32
        },
        user_tag: rng.next_u64(),
        ..BodyDesc::default()
    };
    let body = world.create_body(&desc).expect("create_body");
    let mut shapes = Vec::new();
    for _ in 0..rng.int(1, 2) {
        shapes.push(
            world
                .create_shape(body, &state_shape(rng))
                .expect("create_shape"),
        );
    }
    let mut state = world.body_state(body).expect("body_state");
    state.linear_velocity = vec3(scale(rng.unit_vec(), rng.range(0.0, 5.0)));
    state.angular_velocity = vec3(scale(rng.unit_vec(), rng.range(0.0, 5.0)));
    world
        .set_body_state(body, &state, WakeMode::Wake)
        .expect("set_body_state");
    if rng.int(0, 7) == 0 {
        world.set_asleep(body, true).expect("set_asleep");
    }
    if rng.int(0, 15) == 0 {
        world.set_enabled(body, false).expect("set_enabled");
    }
    match slot {
        Some(i) => {
            host.bodies[i] = body;
            host.shapes[i] = shapes;
        }
        None => {
            host.bodies.push(body);
            host.shapes.push(shapes);
        }
    }
}

fn hull_points(rng: &mut Rng, count: usize) -> Vec<Vec3> {
    (0..count)
        .map(|_| {
            vec3([
                rng.range(-0.5, 0.5),
                rng.range(-0.4, 0.4),
                rng.range(-0.3, 0.3),
            ])
        })
        .collect()
}

impl StateScene {
    pub fn new(seed: u64, bodies: usize, rate_hz: u32) -> StateScene {
        let mut rng = Rng::new(seed, 0x0308_0001);
        let caps = capacities(
            bodies as u32 + 8,
            2 * bodies as u32 + 16,
            STATE_HULLS as u32 + 2,
        );
        let mut world = new_world(&config(tick_nanos(rate_hz), None, [0.0, -9.81, 0.0], caps));
        let mut assets = AssetTable::new(caps.assets).expect("AssetTable::new");
        for id in 1..=STATE_HULLS {
            let points = hull_points(&mut rng, 6 + 5 * id as usize);
            let in_world = world.register_hull(id, &points).expect("register_hull");
            let in_table = assets
                .register_hull(id, &points)
                .expect("AssetTable::register_hull");
            assert_eq!(in_world, in_table, "one hull, two content hashes");
        }
        let mut host = Host {
            bodies: Vec::new(),
            shapes: Vec::new(),
        };
        for _ in 0..bodies {
            state_body(&mut world, &mut host, &mut rng, None);
        }
        StateScene {
            world,
            host,
            seed,
            assets,
            caps,
        }
    }

    /// The commands of one tick: a function of the seed, the tick number and the handles
    /// the host holds. Replaying them after a restore is "the same inputs".
    pub fn inputs(&mut self) {
        let tick = self.world.tick();
        let mut rng = Rng::new(self.seed, 0x0308_1000_0000 + tick);
        let world = &mut self.world;
        for _ in 0..rng.int(0, 3) {
            let i = rng.int(0, self.host.bodies.len() as i64 - 1) as usize;
            let body = self.host.bodies[i];
            // Sizes that keep the lightest body of this scene (about 0.05 kg) at speeds a
            // game has: up to 10 N, 0.01 N m and 0.5 N s.
            let push = scale(rng.unit_vec(), rng.range(0.0, 1.0));
            match rng.int(0, 19) {
                0..=3 => {
                    let at = world.body_state(body).expect("body_state").position;
                    world
                        .apply_force(body, vec3(scale(push, 10.0)), at)
                        .expect("apply_force");
                }
                4..=5 => world
                    .apply_torque(body, vec3(scale(push, 0.01)))
                    .expect("apply_torque"),
                6..=7 => {
                    let at = world.body_state(body).expect("body_state").position;
                    world
                        .apply_impulse(body, vec3(scale(push, 0.5)), at)
                        .expect("apply_impulse");
                }
                8..=9 => world
                    .set_gravity_scale(body, rng.range(-2.0, 2.0) as f32)
                    .expect("set_gravity_scale"),
                10..=11 => world
                    .set_damping(body, rng.range(0.0, 2.0) as f32, rng.range(0.0, 2.0) as f32)
                    .expect("set_damping"),
                12..=13 => world
                    .set_asleep(body, rng.int(0, 1) == 0)
                    .expect("set_asleep"),
                14 => world
                    .set_enabled(body, rng.int(0, 3) != 0)
                    .expect("set_enabled"),
                15 => {
                    let shape = self.host.shapes[i][0];
                    let s = rng.range(0.05, 1.2) as f32;
                    world
                        .set_shape_material(
                            shape,
                            &material(s, s * 0.5, rng.range(0.0, 1.0) as f32),
                        )
                        .expect("set_shape_material");
                }
                16 => {
                    let t = [BodyType::Static, BodyType::Kinematic, BodyType::Dynamic]
                        [rng.int(0, 2) as usize];
                    world.set_body_type(body, t).expect("set_body_type");
                }
                17..=18 => {
                    let mut state = world.body_state(body).expect("body_state");
                    state.position = vec3(scale(rng.unit_vec(), rng.range(0.0, 20.0)));
                    state.rotation = quat(mass::rot32(rng.quat()));
                    let mode =
                        [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto][rng.int(0, 2) as usize];
                    world
                        .set_body_state(body, &state, mode)
                        .expect("set_body_state");
                }
                _ => {
                    world.destroy_body(body).expect("destroy_body");
                    state_body(world, &mut self.host, &mut rng, Some(i));
                }
            }
        }
    }

    /// AT-03-08's expected result, for this scene: save at tick `save_tick`, run `k`
    /// ticks, hash; restore, replay the same inputs, hash; equal at every tick. Once
    /// through the in-process snapshot and once through the portable image. Also: the
    /// engine's hash is the test's own FNV-1a over sections 2 to 10 of the image, and an
    /// image read and written again is the same bytes. Returns the hash after every tick
    /// of the first run, from the scene's next tick to tick `save_tick + k`.
    pub fn replay_check(&mut self, save_tick: u64, k: u64) -> Result<Vec<u64>, String> {
        fn step_and_hash(scene: &mut StateScene, ticks: u64) -> Vec<u64> {
            let mut hashes = Vec::new();
            for _ in 0..ticks {
                scene.inputs();
                plain_step(&mut scene.world);
                hashes.push(hash_of(&scene.world));
            }
            hashes
        }
        let mut all = step_and_hash(self, save_tick);
        if self.world.tick() != save_tick {
            return Err(format!(
                "after {save_tick} ticks the world says tick {}",
                self.world.tick()
            ));
        }
        let saved_hash = hash_of(&self.world);
        let saved_image = image_of(&self.world);
        let own_hash = image::independent_hash(&saved_image)?;
        if own_hash != saved_hash {
            return Err(format!(
                "state_hash() is {saved_hash:016x}; FNV-1a over sections 2 to 10 of the image is {own_hash:016x}"
            ));
        }
        let mut snapshot = RollbackSnapshot::new();
        self.world
            .save_rollback(&mut snapshot)
            .map_err(|e| format!("save_rollback: {e:?}"))?;
        let saved_host = self.host.clone();
        let first = step_and_hash(self, k);

        self.world
            .restore_rollback(&snapshot)
            .map_err(|e| format!("restore_rollback: {e:?}"))?;
        self.host = saved_host.clone();
        if self.world.tick() != save_tick || hash_of(&self.world) != saved_hash {
            return Err("after restore_rollback the tick or the hash is not the saved one".into());
        }
        let second = step_and_hash(self, k);
        if let Some(t) = (0..first.len()).find(|&t| first[t] != second[t]) {
            return Err(format!(
                "replay after restore_rollback differs {} ticks after the save",
                t + 1
            ));
        }

        self.world = World::read_image(&saved_image, &self.assets, &self.caps)
            .map_err(|e| format!("read_image: {e:?}"))?;
        self.host = saved_host;
        if self.world.tick() != save_tick || hash_of(&self.world) != saved_hash {
            return Err("after read_image the tick or the hash is not the saved one".into());
        }
        if image_of(&self.world) != saved_image {
            return Err("an image read and written again is not the same bytes".into());
        }
        let third = step_and_hash(self, k);
        if let Some(t) = (0..first.len()).find(|&t| first[t] != third[t]) {
            return Err(format!(
                "replay after read_image differs {} ticks after the save",
                t + 1
            ));
        }
        all.extend(first);
        Ok(all)
    }
}

impl Scene for StateScene {
    fn world(&mut self) -> &mut World {
        &mut self.world
    }

    fn before_tick(&mut self) {
        self.inputs();
    }
}

// ---------------------------------------------------------------- AT-03-11, AT-03-13

/// One body pushed by the same force every tick, with a gravity scale and damping set:
/// the stepping of AT-03-11 and AT-03-13 as a scene, for AT-03-10.
pub struct PushScene {
    world: World,
    body: BodyHandle,
    force: Vec3,
}

impl PushScene {
    pub fn new(seed: u64, rate_hz: u32) -> PushScene {
        let mut rng = Rng::new(seed, 0x0311_0001);
        let mut world = new_world(&config(
            tick_nanos(rate_hz),
            None,
            [0.0, -9.81, 0.0],
            capacities(4, 8, 8),
        ));
        let mut d = Draw::new(&mut rng, 1000);
        let parts = mass::gen_compound(&mut d);
        let start = Start {
            position: [0.0, 5.0, 0.0],
            rotation: mass::rot32(rng.quat()),
            linear_velocity: [1.0, 2.0, 3.0],
            angular_velocity: [0.5, -1.0, 2.0],
        };
        let body = spawn(&mut world, &parts, &start, &mut 1);
        world
            .set_gravity_scale(body, rng.range(-2.0, 2.0) as f32)
            .expect("set_gravity_scale");
        world
            .set_damping(body, rng.range(0.0, 2.0) as f32, rng.range(0.0, 2.0) as f32)
            .expect("set_damping");
        PushScene {
            world,
            body,
            force: vec3(scale(rng.unit_vec(), 50.0)),
        }
    }
}

impl Scene for PushScene {
    fn world(&mut self) -> &mut World {
        &mut self.world
    }

    fn before_tick(&mut self) {
        let at = self
            .world
            .body_state(self.body)
            .expect("body_state")
            .position;
        self.world
            .apply_force(self.body, self.force, at)
            .expect("apply_force");
    }
}

/// One world from every scene of this phase that steps, built from `seed`
/// (AT-03-10, "worlds from every scene of this phase").
pub fn stepping_scenes(seed: u64, rate_hz: u32) -> Vec<(&'static str, Box<dyn Scene>)> {
    let mut rng = Rng::new(seed, 0x0310_0001);
    let fall = gen_fall(&mut Draw::new(&mut rng, 1000));
    let flip = gen_flip(&mut Draw::new(&mut rng, 1000));
    let top = gen_top(&mut Draw::new(&mut rng, 1000));
    let equal = gen_equal(&mut Draw::new(&mut rng, 1000));
    vec![
        (
            "AT-03-01 free fall",
            Box::new(FallScene::new(&fall, rate_hz, 0)),
        ),
        (
            "AT-03-04 flip",
            Box::new(RotorScene::new(&flip, tick_nanos(rate_hz), Some(1))),
        ),
        (
            "AT-03-05 symmetric top",
            Box::new(RotorScene::new(&top, tick_nanos(rate_hz), None)),
        ),
        (
            "AT-03-06 equal moments",
            Box::new(RotorScene::new(&equal, tick_nanos(rate_hz), None)),
        ),
        ("AT-03-07 flight", Box::new(FlightScene::new(seed, rate_hz))),
        (
            "AT-03-08 state world",
            Box::new(StateScene::new(seed, 50, rate_hz)),
        ),
        (
            "AT-03-11 and AT-03-13 push",
            Box::new(PushScene::new(seed, rate_hz)),
        ),
    ]
}
```

### acceptance/tests/support/p03_trig.rs

```
//! The oracle for the deterministic math module (AT-03-03): the true value of each
//! function as an `f64`, for an `f32` argument. Nothing here comes from the engine.
//!
//! `asin, acos, atan, atan2, exp, ln, sqrt` are the platform's `f64` functions. Their
//! error is far below one `f32` gap (29 more bits), whatever the platform.
//!
//! `sin, cos, tan` of a large argument need the argument reduced by a multiple of pi/2
//! with far more digits of pi than an `f64` has (at `x = 3e38` the multiple has 128 bits).
//! A platform library may or may not do that well, so the oracle does it itself:
//! pi is computed here to about 300 bits with Machin's formula
//! `pi = 16 atan(1/5) - 4 atan(1/239)` (J. Machin, 1706; the series is Gregory's,
//! `atan(1/n) = sum (-1)^k / ((2k+1) n^(2k+1))`) in 384-bit fixed-point integers, and the
//! reduction is exact integer arithmetic. The platform's `f64` `sin` and `cos` are then
//! used only on `[-pi/4, pi/4]`.

use std::cmp::Ordering;
use std::sync::OnceLock;

const LIMBS: usize = 6;
/// Fractional bits: five limbs. The sixth limb is the integer part.
const FRAC: i32 = 320;
/// Unsigned fixed point, least significant limb first.
type Fix = [u64; LIMBS];

const ZERO: Fix = [0; LIMBS];
const ONE: Fix = [0, 0, 0, 0, 0, 1];

fn fix_add(a: &Fix, b: &Fix) -> Fix {
    let mut out = ZERO;
    let mut carry = 0u128;
    for i in 0..LIMBS {
        let sum = u128::from(a[i]) + u128::from(b[i]) + carry;
        out[i] = sum as u64;
        carry = sum >> 64;
    }
    assert_eq!(carry, 0, "fixed-point overflow in the oracle");
    out
}

/// `a - b` for `a >= b`.
fn fix_sub(a: &Fix, b: &Fix) -> Fix {
    let mut out = ZERO;
    let mut borrow = false;
    for i in 0..LIMBS {
        let (d1, b1) = a[i].overflowing_sub(b[i]);
        let (d2, b2) = d1.overflowing_sub(u64::from(borrow));
        out[i] = d2;
        borrow = b1 || b2;
    }
    assert!(
        !borrow,
        "fixed-point subtraction went negative in the oracle"
    );
    out
}

fn fix_cmp(a: &Fix, b: &Fix) -> Ordering {
    for i in (0..LIMBS).rev() {
        match a[i].cmp(&b[i]) {
            Ordering::Equal => {}
            other => return other,
        }
    }
    Ordering::Equal
}

fn fix_mul_small(a: &Fix, m: u64) -> Fix {
    let mut out = ZERO;
    let mut carry = 0u128;
    for i in 0..LIMBS {
        let product = u128::from(a[i]) * u128::from(m) + carry;
        out[i] = product as u64;
        carry = product >> 64;
    }
    assert_eq!(carry, 0, "fixed-point overflow in the oracle");
    out
}

fn fix_div_small(a: &Fix, d: u64) -> Fix {
    let mut out = ZERO;
    let mut rem = 0u128;
    for i in (0..LIMBS).rev() {
        let cur = (rem << 64) | u128::from(a[i]);
        out[i] = (cur / u128::from(d)) as u64;
        rem = cur % u128::from(d);
    }
    out
}

fn fix_shl(a: &Fix, bits: u32) -> Fix {
    let (limbs, rest) = ((bits / 64) as usize, bits % 64);
    let mut out = ZERO;
    for i in (0..LIMBS).rev() {
        if i < limbs {
            continue;
        }
        let mut v = a[i - limbs] << rest;
        if rest > 0 && i > limbs {
            v |= a[i - limbs - 1] >> (64 - rest);
        }
        out[i] = v;
    }
    out
}

fn fix_shr1(a: &Fix) -> Fix {
    let mut out = ZERO;
    for i in 0..LIMBS {
        out[i] = a[i] >> 1;
        if i + 1 < LIMBS {
            out[i] |= a[i + 1] << 63;
        }
    }
    out
}

/// The value as an `f64`: the top 64 bits, then the conversion's rounding.
fn fix_to_f64(a: &Fix) -> f64 {
    let mut top = LIMBS;
    while top > 0 && a[top - 1] == 0 {
        top -= 1;
    }
    if top == 0 {
        return 0.0;
    }
    let hi = a[top - 1];
    let lz = hi.leading_zeros();
    let mut mantissa = hi << lz;
    if lz > 0 && top >= 2 {
        mantissa |= a[top - 2] >> (64 - lz);
    }
    let exponent = 64 * (top as i32 - 1) - lz as i32 - FRAC;
    (mantissa as f64) * super::num::pow2(exponent)
}

/// `atan(1/n)` by Gregory's series. Every term is cut off below `2^-320`.
fn atan_inverse(n: u64) -> Fix {
    let mut power = fix_div_small(&ONE, n);
    let (mut plus, mut minus) = (ZERO, ZERO);
    let mut k = 0u64;
    loop {
        let term = fix_div_small(&power, 2 * k + 1);
        if term == ZERO {
            break;
        }
        if k.is_multiple_of(2) {
            plus = fix_add(&plus, &term);
        } else {
            minus = fix_add(&minus, &term);
        }
        power = fix_div_small(&power, n * n);
        k += 1;
    }
    fix_sub(&plus, &minus)
}

struct Reducer {
    two_pi: Fix,
    half_pi: Fix,
    quarter_pi: Fix,
    /// `2^k mod 2 pi` for `k` from 0 to 127.
    powers: Vec<Fix>,
}

fn reducer() -> &'static Reducer {
    static REDUCER: OnceLock<Reducer> = OnceLock::new();
    REDUCER.get_or_init(|| {
        let pi = fix_sub(
            &fix_mul_small(&atan_inverse(5), 16),
            &fix_mul_small(&atan_inverse(239), 4),
        );
        // A second derivation must agree: the first 256 fractional bits of pi in
        // hexadecimal, 3.243F6A88 85A308D3 13198A2E 03707344 A4093822 299F31D0 082EFA98
        // EC4E6C89 (the digits every table of pi in base 16 begins with; they are also the
        // first eight words of the Blowfish cipher's P-array, B. Schneier, 1993).
        assert_eq!(pi[5], 3, "pi oracle: integer part");
        assert_eq!(
            pi[4], 0x243F_6A88_85A3_08D3,
            "pi oracle: fractional bits 1 to 64"
        );
        assert_eq!(
            pi[3], 0x1319_8A2E_0370_7344,
            "pi oracle: fractional bits 65 to 128"
        );
        assert_eq!(
            pi[2], 0xA409_3822_299F_31D0,
            "pi oracle: fractional bits 129 to 192"
        );
        assert_eq!(
            pi[1], 0x082E_FA98_EC4E_6C89,
            "pi oracle: fractional bits 193 to 256"
        );
        let two_pi = fix_mul_small(&pi, 2);
        let half_pi = fix_shr1(&pi);
        let quarter_pi = fix_shr1(&half_pi);
        let mut powers = Vec::with_capacity(128);
        let mut p = ONE;
        for _ in 0..128 {
            powers.push(p);
            p = fix_mul_small(&p, 2);
            if fix_cmp(&p, &two_pi) != Ordering::Less {
                p = fix_sub(&p, &two_pi);
            }
        }
        Reducer {
            two_pi,
            half_pi,
            quarter_pi,
            powers,
        }
    })
}

/// For a finite `x > 0`: `(n, y)` with `x = n pi/2 + y` modulo `2 pi`, `n` in 0 to 4 and
/// `|y| <= pi/4`. The error of `y` is below `2^-150` before it is rounded to `f64`.
fn reduce(x: f32) -> (u32, f64) {
    let red = reducer();
    let bits = x.to_bits();
    let raw_exponent = ((bits >> 23) & 0xff) as i32;
    let fraction = u64::from(bits & 0x007f_ffff);
    // x = mantissa * 2^exponent, exactly.
    let (mantissa, exponent) = if raw_exponent == 0 {
        (fraction, -149)
    } else {
        (fraction | 0x0080_0000, raw_exponent - 150)
    };
    let mut value = if exponent >= 0 {
        fix_mul_small(&red.powers[exponent as usize], mantissa)
    } else {
        let mut m = ZERO;
        m[0] = mantissa;
        fix_shl(&m, (FRAC + exponent) as u32)
    };
    // value < 2^24 * 2 pi: take off 2 pi * 2^j from the top down.
    for j in (0..=24).rev() {
        let step = fix_shl(&red.two_pi, j);
        if fix_cmp(&value, &step) != Ordering::Less {
            value = fix_sub(&value, &step);
        }
    }
    assert_eq!(fix_cmp(&value, &red.two_pi), Ordering::Less);
    let mut n = 0u32;
    while fix_cmp(&value, &red.half_pi) != Ordering::Less {
        value = fix_sub(&value, &red.half_pi);
        n += 1;
    }
    if fix_cmp(&value, &red.quarter_pi) == Ordering::Greater {
        (n + 1, -fix_to_f64(&fix_sub(&red.half_pi, &value)))
    } else {
        (n, fix_to_f64(&value))
    }
}

/// Below this size no multiple of pi/2 is taken off and the platform function is used
/// on the argument itself.
const DIRECT_BELOW: f32 = 0.5;

pub fn sin(x: f32) -> f64 {
    if x.abs() < DIRECT_BELOW {
        return f64::from(x).sin();
    }
    let (n, y) = reduce(x.abs());
    let value = match n & 3 {
        0 => y.sin(),
        1 => y.cos(),
        2 => -y.sin(),
        _ => -y.cos(),
    };
    if x < 0.0 { -value } else { value }
}

pub fn cos(x: f32) -> f64 {
    if x.abs() < DIRECT_BELOW {
        return f64::from(x).cos();
    }
    let (n, y) = reduce(x.abs());
    match n & 3 {
        0 => y.cos(),
        1 => -y.sin(),
        2 => -y.cos(),
        _ => y.sin(),
    }
}

pub fn tan(x: f32) -> f64 {
    if x.abs() < DIRECT_BELOW {
        return f64::from(x).tan();
    }
    let (n, y) = reduce(x.abs());
    let value = if n & 1 == 0 {
        y.sin() / y.cos()
    } else {
        -y.cos() / y.sin()
    };
    if x < 0.0 { -value } else { value }
}

pub fn asin(x: f32) -> f64 {
    f64::from(x).asin()
}

pub fn acos(x: f32) -> f64 {
    f64::from(x).acos()
}

pub fn atan(x: f32) -> f64 {
    f64::from(x).atan()
}

pub fn atan2(y: f32, x: f32) -> f64 {
    f64::from(y).atan2(f64::from(x))
}

pub fn exp(x: f32) -> f64 {
    f64::from(x).exp()
}

pub fn ln(x: f32) -> f64 {
    f64::from(x).ln()
}

pub fn sqrt(x: f32) -> f64 {
    f64::from(x).sqrt()
}

/// The rule of `docs/spec/DETERMINISM.md` row 9, written out: `b` if `b < a`, else `a`.
pub fn min(a: f32, b: f32) -> f32 {
    if b < a { b } else { a }
}

/// `b` if `b > a`, else `a`.
pub fn max(a: f32, b: f32) -> f32 {
    if b > a { b } else { a }
}

/// `min(max(x, lo), hi)` with the two rules above.
pub fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
    min(max(x, lo), hi)
}
```


### PLAN.md (the coding agent's plan)

```markdown
# Phase 3 plan: math, mass properties, bodies, integration, state

- Run type: plan. Date: 2026-12-09. Lock code of the order: 42a011a2a90b. HEAD at the
  start: 7316e64.
- **Status: proposed. The plan as a whole is not approved, and nothing is locked.** The
  tests in `acceptance/tests/p03_*.rs` are written and fail at the engine's
  `unimplemented!()` stubs. No engine code exists.
- **Decided by you on 2026-12-09** (D-033, points 8 to 15), and marked "Decided" where
  they stand below: products are summed in `f64` and AT-03-03's 4 ulp stays (C3, 10.2);
  AT-03-04 uses the buildable part of its ranges, with no new mass-properties call
  (10.1); negative damping is refused (C10, 10.14); a system with no hash file fails the
  comparison job (section 8); `P03-ci.patch` is applied when AT-03-09 first passes on
  this PC in the build run (section 8); `tools/bench` is agreed (step 13).
  `docs/spec/SNAPSHOT.md` stays proposed: a separate session reviews it with the tests
  before you lock anything.
- Words in quotation marks after a file name and line are copied from that file.

## 0. What the review must check hardest

1. **`docs/spec/SNAPSHOT.md`** (new, [PROPOSED], 193 lines). `ACCEPTANCE.md` line 782 says
   "The list of fields is read from the snapshot schema", and no document defined a schema
   or a byte layout. I wrote one: the frame, the eleven sections, every field of format
   version 1 with its offset, the rule that an image is canonical, and the five checks of
   AT-03-08 with their stated limit. `acceptance/tests/p03_state.rs` and
   `acceptance/tests/support/p03_image.rs` read it and get locked. A mistake there is
   locked with them. Its own section 7 says what I am least sure about.
2. **My readings of spec text that is unclear** (section 10 below, 22 items). Each one
   decided how a locked test is written. Three of them are more than a reading:
   - 10.1: AT-03-04's ranges cannot all be built from a solid body. The test draws from
     the part that can.
   - 10.2: a plain `f32` quaternion product does not meet AT-03-03's "4 ulp of the largest
     term". The test keeps 4 ulp, and the design sums products in `f64` (section 4, C3).
   - 10.3: AT-03-11's "8 ulp of the largest term" cannot hold for a force applied over
     many steps. The test runs it for at most 8 substeps.
3. **D-033** in `docs/DECISIONS.md`: your answers of 2026-12-09 and the choices I made
   inside them.

## 1. What Phase 3 builds, and what it does not

Builds: `Vec3`, `Quat`, `Mat3`; the deterministic math module; mass properties of a
sphere, a box, a capsule, a convex hull and a compound; bodies and shapes with handles;
the integrator of `MATH.md` 3 (velocity, position, free rotation, damping); the fixed
step and the host's accumulator; the portable image, the in-process snapshot, the state
hash; validation of every input; the poisoned world.

Does not build: broad-phase, queries, the viewer (Phase 4); the C ABI (Phase 5); any
contact, any solver (Phases 6 to 8); sleeping rules (Phase 9: `set_asleep` only stores a
flag, D-033); joints, events. Sections 8 to 10 of the image exist and are empty.

## 2. Steps of the build run, in order

Each step is one commit, keeps the workspace building and Clippy clean, and ends with the
named tests passing in debug and in release. A step adds its own unit tests inside the
crate. "Passes" below always means the acceptance test named, unchanged.

| # | Step | Crate | Passes after it |
|---|---|---|---|
| 1 | `Vec3`, `Quat`, `Mat3`: `dot`, `cross`, `length`, `conjugate`, `normalized`, `rotate`, `to_mat3`, `turned`, the two products (C3) | `phys_math::types` | `at_03_03_quaternion_and_matrix_helpers`, `at_03_03_body_point_moves_at_w_cross_r` |
| 2 | `min`, `max`, `clamp` by the one rule; `sqrt` | `phys_math::det` | `at_03_03_min_max_clamp_follow_the_one_rule` |
| 3 | `sin`, `cos`, `sin_cos`, `tan`: argument reduction and kernels, ported (C4) | `phys_math::det` | `at_03_03_sin_cos_tan_within_2_ulp` |
| 4 | `asin`, `acos`, `atan`, `atan2`, `exp`, `ln`, ported (C4) | `phys_math::det` | `at_03_03_inverse_exp_ln_sqrt_within_their_ulp` |
| 5 | Mass properties: signed tetrahedra in `f64`, closed forms, the parallel-axis sum for compounds, the principal frame by a fixed-count Jacobi (`MATH.md` 4.1 to 4.6) | `phys_math::mass` | `at_03_02_inward_winding_is_refused` |
| 6 | Shape data; the convex hull of 4 to 64 points by fixed rules; the hull asset and its content hash. **The first dependency between crates** | `phys_collision` | unit tests only (the hull is reached through step 8) |
| 7 | Body arrays; the integrator: forces and gravity, damping, position, free rotation by five rational turns or one (`MATH.md` 3.1 to 3.5) | `phys_dynamics` | unit tests only |
| 8 | `PhysError`, `WorldConfig`, handles with generations and free lists, `World::new`, create and destroy, mass recomputed from the shapes, `body_state` and `set_body_state` with the origin and centre-of-mass conversion (C7), every validation | `phys_world` | `at_03_02_sphere_box_capsule_closed_forms`, `at_03_02_hull_and_compound_against_two_oracles`, `at_03_12_bad_numbers_are_refused` |
| 9 | `World::step`: stages 0, 5 (integration only) and 8 of `ARCHITECTURE.md` 5; forces, impulses, torques; the setters | `phys_world` | `at_03_01_free_fall_matches_the_integrator`, `at_03_04_intermediate_axis_flip`, `at_03_05_free_rotation_keeps_energy_and_momentum`, `at_03_06_orientation_update_accuracy`, `at_03_11_forces_and_impulses`, `at_03_13_damping_is_what_the_document_says` |
| 10 | The schema as one list; `write_image`, `read_image`, `state_hash`, `save_rollback`, `restore_rollback` written from it; `AssetTable`; the loader's validation (`NETCODE.md` 6); `NonFinite` and the poisoned world | `phys_world::snapshot` | `at_03_08_replay_after_restore_gives_the_same_hashes`, `at_03_08_hash_covers_every_field_of_the_schema`, `at_03_12_non_finite_state_poisons_the_world` |
| 11 | `FixedStep`: whole nanoseconds, at most `N` ticks per frame, the rest of a backlog dropped | `phys_world::host` | `at_03_07_fixed_step_accumulator` |
| 12 | Whatever the two whole-engine tests find. No new feature. **When `at_03_09_same_hashes_run_against_run` first passes on this PC, the run says so to you at once: that is when you apply `P03-ci.patch`** (D-033, point 14) | all | `at_03_10_no_heap_allocation_in_step`, `at_03_09_same_hashes_run_against_run` |
| 13 | `tools/bench` (agreed by you, D-033, point 15): a plain runner (BRIEF section 12 has the folder) for rows B5 and B6 of `BENCHMARKS.md`, for the step time of the AT-03-07 scene, and for **the cost of summing products in `f64` against plain `f32`** (D-033, point 10: "Measure the cost in the build run"). Raw output under `docs/benchmarks/raw/` | `tools/bench` | E7 (section 6) |
| 14 | README "What exists today", each item with its test; NOTES, STATUS | docs | E8 |

Order between steps: 1 to 5 depend only on each other in that order; 6 and 7 need 5; 8
needs 6 and 7; 9 to 11 need 8; 12 needs all.

Step 13 adds a package. If the guard or the gate refuses the change to the root
`Cargo.toml`, the run stops and asks.

## 3. The signatures this run added

All bodies are `unimplemented!()`. 67 of them: 27 in `phys_math`, 40 in `phys_world`.
`phys_collision` and `phys_dynamics` are untouched; the build run fills them (steps 6
and 7) behind this API.

- `phys_math`: `Vec3`, `Quat`, `Mat3` (`types.rs`); `det::{sin, cos, sin_cos, tan, asin,
  acos, atan, atan2, exp, ln, sqrt, min, max, clamp}`; `mass::{MassProperties, MassError,
  closed_mesh}`.
- `phys_world`: `PhysError`; `WorldConfig`, `Capacities`; `BodyHandle`, `ShapeHandle`,
  `BodyType`, `WakeMode`, `BodyDesc`, `BodyState`, `ShapeKind`, `Material`, `ShapeDesc`;
  `FixedStep`, `FrameTicks`; `AssetTable`, `RollbackSnapshot`, `FieldKind`, `FieldSchema`,
  `PartSchema`, `SectionSchema`, `image_schema()`; `StepReport`; `World` with the calls of
  `ARCHITECTURE.md` 6 that Phase 3 needs.

**Where the API differs from `ARCHITECTURE.md` 6** (lines 188 to 250; its heading says
"names may change in the Phase 3 plan"):

| `ARCHITECTURE.md` 6 | This plan | Why |
|---|---|---|
| `world.state_hash() -> u64` | `-> Result<u64, PhysError>` | A poisoned world must not give a hash: `ACCEPTANCE.md` line 831, "No NaN ever reaches the hash." |
| `world.save_rollback(into)` with no result | `-> Result<(), PhysError>` | The same reason: a poisoned world is not saved |
| `World::read_image(bytes, assets, config_limits)` | `config_limits` is `&Capacities` | One struct for the configuration's capacities and the loader's limits |
| no such call | `world.substep_seconds() -> f32` | `ACCEPTANCE.md` line 649: "`h` is the `f32` value the engine steps with". A test must read it, not work it out (C1) |
| no such call | `world.body_mass_properties(body)` | AT-03-02 compares "values at creation" (line 675); AT-03-11 needs the mass the engine uses |
| no such call | `world.set_asleep(body, bool)` | AT-03-08 asks for "sleeping flags" (line 776); the rules that set them are Phase 9 (D-033) |
| no such field | `ShapeDesc.density` | D-033: mass properties are derived from the shapes |
| no such call | `phys_world::image_schema()` | `SNAPSHOT.md` 3 |
| `reserve`, `capacity`, `in_use`, `shift_origin`, `rebuild_broadphase`, `register_mesh`, `set_bullet`, `set_shape_filter`, joints, batches, events, queries, debug | not in Phase 3 | Their phases add them. No Phase 3 test needs one |

## 4. Design choices, each tied to its section

- **C1. The substep.** `h = (tick_nanos as f64 / (1e9 * substeps as f64)) as f32`: two
  `f64` operations and one rounding, the same bits everywhere (`DETERMINISM.md` line 75).
  Follows `ARCHITECTURE.md` 5 ("advances exactly one fixed tick"), `NETCODE.md` 3, row 2
  ("tick length (whole nanoseconds), substeps"), and `MATH.md` 3.1. The tick is whole
  nanoseconds, so 60 Hz is 16,666,667 ns, and `h` at 60 Hz with 4 substeps is the `f32`
  nearest to 0.00416666675 s. The tests take `h` from `substep_seconds()` and check that
  it has these bits.
- **C2. Integration order** (`MATH.md` 3.1, 3.2, 3.5; `ARCHITECTURE.md` 5, stage 5). Per
  substep: `v += h (g s + F / m)`; `w` by the torque; damping `v <- v / (1 + h c)`, the
  same for `w`; `x += h v`; the free rotation. A force lasts one tick: it acts in every
  substep of the next tick and stage 8 clears it. An impulse changes the velocities in
  the call itself.
- **C3. Products are summed in `f64` and rounded once.** `Quat * Quat`, `Mat3 * Mat3`,
  `Mat3 * Vec3`, `dot`, `cross`, `rotate`. Follows `DETERMINISM.md` 4 ("written with
  `+ - * /` only, each in one fixed order of operations") and line 75. Reason: section
  10.2. Measured in this run: worst error 2.0 ulp of the largest term, against 5.5 ulp for
  the plain `f32` product. Cost: not measured (no engine); step 13 times it. **Decided
  by you on 2026-12-09** (D-033, point 10): "Keep AT-03-03's 4 ulp limit. Sum the
  products in f64 and round once, as planned. Measure the cost in the build run."
- **C4. The deterministic math module is a port** of the single-precision routines of
  FreeBSD's `msun` (section 11), in plain Rust, with their order of operations kept.
  Follows `DETERMINISM.md` lines 93 to 98, option 1. No dependency. Each ported file
  carries Sun's notice and names the file and the commit it came from (CLAUDE.md
  "Never" 14). `sqrt` is `f32::sqrt`: it is not in the lint list, and it is correctly
  rounded (`DETERMINISM.md` line 87).
- **C5. Free rotation** as `MATH.md` 3.3 writes it: five rational turns in the principal
  frame (half, half, whole, half, half), carried on `q_w = q * q_p`; one turn about the
  world `w` when the three stored moments are equal. Nothing is added to it. "Equal" is
  bit equality of the three stored inverse moments (my reading; `MATH.md` line 129 says
  "If the three stored moments are equal").
- **C6. Mass properties** (`MATH.md` 4). Sphere, box and capsule by closed form; a hull by
  signed tetrahedra over its faces; a compound by the parallel-axis sum; everything summed
  in `f64` and stored as `f32`. The principal frame by Jacobi sweeps of a fixed count
  (`DETERMINISM.md` row 26). An inward mesh has negative volume and is refused with
  `MassError::NotPositiveVolume`, which `phys_world` turns into `InvalidArgument`.
- **C7. Origin and centre of mass** (D-033, your answer 3). `BodyState.position` and
  `BodyDesc.position` are the body's origin; `linear_velocity` is the velocity of the
  centre of mass. The world stores the centre of mass, as `MATH.md` 1 defines the pose.
  The conversion `x_com = x_origin + R(q) c` happens in `create_body`, `body_state` and
  `set_body_state` only. `ARCHITECTURE.md` 6 now says so. A shape attached to or removed from
  a moving body changes `c`; the origin stays, and the new centre of mass gets the
  velocity `v + w x (x_com_new - x_com_old)` [PROPOSED; no Phase 3 test pins it].
- **C8. One schema list** (`SNAPSHOT.md` 3). `write_image`, `read_image`, both snapshot
  kinds and the hash are written from one list of fields. Follows `DETERMINISM.md` row 13
  ("written field by field") and section 5 (FNV-1a over sections 2 to 10).
- **C9. Handles and capacities** (`ARCHITECTURE.md` 3 and 8). `generation << 32 | index`;
  free lists in stack order, which are state (`DETERMINISM.md` row 16). Every array is
  sized in `World::new` from `Capacities { bodies, shapes, assets }`, so no call inside
  `step()` can grow one (E6). A create call beyond a capacity returns `CapacityExceeded`.
- **C10. Validation** (`ARCHITECTURE.md` lines 242 to 245 and section 7). Every setter and
  create call checks all its arguments before it writes anything. Out of range, as the
  tests pin it: a non-finite number anywhere; a rotation whose length is not within 1e-3
  of 1; density, sphere radius, box half extent or capsule radius not above 0; capsule
  half height below 0; negative friction; `mu_k > mu_s`; **negative damping** (no
  document says it; decided by you on 2026-12-09, D-033, point 12; section 10.14); a zero
  tick or substep count.
- **C11. Poison** (`ARCHITECTURE.md` lines 181 to 183 and 274 to 277). Stage 8 checks
  every awake body. A non-finite value returns `NonFinite` and poisons the world. A
  poisoned world answers `WorldPoisoned` to `step`, `state_hash`, every setter and every
  create call, and accepts `restore_rollback`.
- **C12. The host loop** (`ARCHITECTURE.md` lines 248 to 250; `DETERMINISM.md` row 24).
  `FixedStep::advance(frame_nanos)` returns how many ticks to run (at most the limit, 4
  by default) and how many nanoseconds of backlog it dropped. Integer arithmetic only.

**Built on sections that had no second read** (D-024's gap, row K11): `ARCHITECTURE.md` 5
to 8 and `NETCODE.md` 2 to 6 carry edits of fix runs 1 and 3. This plan builds on them.
The tests that exercise them are AT-03-08 and AT-03-12.

## 5. Dependencies

- **Core crates: none new, and none allowed** (D-016; the gate's rule of D-032). The
  build run adds `phys_collision -> phys_math`, `phys_dynamics -> phys_math,
  phys_collision` and `phys_world -> phys_dynamics, phys_collision`: core crates only, in
  the direction of `ARCHITECTURE.md` 1. This run added `phys_world -> phys_math`.
- **The acceptance crate: none new.** `proptest = "=1.12.0"` is already there (MIT OR
  Apache-2.0, `ARCHITECTURE.md` 1) and **is not used by any Phase 3 test**:
  `ACCEPTANCE.md` line 107 asks for "the acceptance crate's own generator, not the
  engine's". The generator is `acceptance/tests/support/p03_rng.rs`: SplitMix64, three
  fixed seeds, one more from `PHYS_ACCEPT_SEED`, corner values first. Every test prints
  its seed.
- **How proptest is seeded** (the reminder in STATUS): **UNVERIFIED.** I did not open
  proptest's documentation in this run, because nothing uses it. A later plan that uses
  it must open it and fix the seed and the place of the failure files.
- `tools/bench` (step 13): `phys_world` only. No `criterion` in Phase 3; rows B5 and B6
  are whole-call timings, which `BENCHMARKS.md` line 32 gives to the plain runner.
- The CI patch names two GitHub actions (section 8).

## 6. Gate items and what proves each

Commands: `cargo test --workspace --locked --no-fail-fast` and the same with `--release`
(the gate's and CI's). A test name below is a function in the file named.

| Item | What proves it |
|---|---|
| G3.1 math against an independent oracle | `p03_math.rs`: `at_03_03_sin_cos_tan_within_2_ulp`, `at_03_03_inverse_exp_ln_sqrt_within_their_ulp`, `at_03_03_min_max_clamp_follow_the_one_rule`, `at_03_03_quaternion_and_matrix_helpers`, `at_03_03_body_point_moves_at_w_cross_r`. `p03_motion.rs`: `at_03_06_orientation_update_accuracy`, `at_03_11_forces_and_impulses`. Oracle: `support/p03_trig.rs`, the platform's `f64` functions (29 bits finer than an `f32` gap), with its own exact argument reduction for `sin`, `cos` and `tan` (pi to about 300 bits by Machin's formula, in 384-bit fixed point). It calls no engine code |
| G3.2 mass properties | `p03_mass.rs`: `at_03_02_sphere_box_capsule_closed_forms`, `at_03_02_hull_and_compound_against_two_oracles`, `at_03_02_inward_winding_is_refused` |
| G3.3 free fall; convergence | `p03_motion.rs`: `at_03_01_free_fall_matches_the_integrator` (four tick rates; explicit Euler rejected in every resolving case); `at_03_06_orientation_update_accuracy` (ten step sizes, error bound in `(w h)^2`) |
| G3.4 flip; momentum and energy | `p03_motion.rs`: `at_03_04_intermediate_axis_flip`, `at_03_05_free_rotation_keeps_energy_and_momentum`. Both also require the error to shrink when the step is halved (`ACCEPTANCE.md` line 161) |
| G3.5 accumulator | `p03_state.rs`: `at_03_07_fixed_step_accumulator` |
| G3.6 hash and first snapshot | `p03_state.rs`: `at_03_08_replay_after_restore_gives_the_same_hashes`, `at_03_08_hash_covers_every_field_of_the_schema` |
| G3.7 one math module; hashes equal across CI platforms | `p03_determinism.rs`: `at_03_09_same_hashes_run_against_run`, **and** the CI job `hashes` of `P03-ci.patch` (section 8). Lint: `cargo clippy --workspace --all-targets --locked -- -D warnings` refuses `std` math in core crates (G2.4) |
| E2 earlier tests still pass in debug and release | The two `cargo test` commands above; `python tools/gate/gate.py check --phase 3 --type build`. No acceptance test existed before Phase 3; "earlier" is the gate's self-test (`python tools/gate/selftest.py`, 113 checks) and, from step 2 on, the tests of the steps before |
| E4 save, restore and replay covers every new piece of state | `at_03_08_hash_covers_every_field_of_the_schema` (every field of every record, through the loader) and `at_03_08_replay_after_restore_gives_the_same_hashes` (both snapshot kinds). Limit: `SNAPSHOT.md` 5, last paragraph |
| E5 hashes match on every CI platform; missing ones listed | The CI job `hashes` (section 8). It names wasm32 as not run. **Open until you apply the patch** |
| E6 no heap allocation in `World::step()` | `p03_alloc.rs`: `at_03_10_no_heap_allocation_in_step` (section 7) |
| E7 hot-path changes have benchmarks | Step 13: `cargo run --release -p phys_bench -- snapshots`, `-- hash`, `-- step` [names PROPOSED], with machine, command and raw output in `docs/benchmarks/raw/`, rows B5 and B6 of `BENCHMARKS.md` filled in. NOT RUN in a plan run: there is nothing to time |
| AT-03-12 and AT-03-13 (no gate number: "found missing") | `p03_state.rs`: `at_03_12_bad_numbers_are_refused`, `at_03_12_non_finite_state_poisons_the_world`. `p03_motion.rs`: `at_03_13_damping_is_what_the_document_says` |

**N-mutation checks** (`ACCEPTANCE.md` lines 153 to 155) are the gate review's, in a
throwaway copy. The ones Phase 3 names: swap the two updates (AT-03-01); drop one field
from the snapshot writer (AT-03-08); call `f32::sin` once (AT-03-09; the lint must refuse
it too); remove the validation from one setter (AT-03-12). The build run tries each once
in a copy outside the project and records what failed, so the review does not start cold.

## 7. E6: how "no heap allocation in step" is proven by a test

`acceptance/tests/p03_alloc.rs` is a test binary of its own with one test in it.

- It installs a `#[global_allocator]` that passes every call to the system allocator and
  counts allocations, frees and reallocations while a flag is set. The counters are
  process-wide atomics, so an allocation by any thread is counted.
- The flag is set only around the call `world.step()`. The result is looked at after the
  flag is cleared, because a panic message allocates.
- **The counter is tested first** (the N-oracle of AT-03-10): a wrapper that allocates
  once must show `[1, 0, 0]`; an allocation and its free `[1, 1, 0]`; a growing `Vec`
  `[0, 0, 1]`; arithmetic alone `[0, 0, 0]`. This part passes today:
  `AT-03-10 N-oracle: one allocation, one free and one reallocation inside a wrapper are
  each counted`.
- Then, for every seed and at 60 and 120 Hz, each of seven scenes (free fall, flip,
  symmetric top, equal moments, the 50-body flight with forces, a 50-body AT-03-08 world
  with creates, destroys and setters between ticks, the pushed body): 10 warm-up ticks,
  1,000 measured, and the three counts must be `[0, 0, 0]`.
- What it cannot show: wasm32 (not run; the test says so), and a scene that no phase has
  yet. `ACCEPTANCE.md` line 805: "Each later phase adds its scenes."
- The acceptance crate has no lint against `unsafe`; the allocator needs one
  `unsafe impl`. No core crate changes.

## 8. G3.7 and E5: the same hashes on Windows, Linux and macOS

By your answer 2 (D-033): **run against run, and no reference file of hashes anywhere.**

- **The test** `at_03_09_same_hashes_run_against_run` runs 16 scenes for each seed at
  60 Hz for 600 ticks: 4 free falls (AT-03-01), 4 flips (AT-03-04), 4 free rotations
  (AT-03-05: two flip bodies and two tops or spheres) and 4 AT-03-08 worlds of 1, 10, 50
  and 200 bodies, saved at tick 300 and replayed.
  - Each scene runs **twice in the same process** and the 601 hashes must be equal.
  - Each scene runs **its physical check in the same test** (`DETERMINISM.md` line 127):
    the free-fall rule, the flip rule at 60 Hz, the conservation rule, the replay rule.
  - It writes `target/tmp/p03-hashes-<os>-<arch>-<debug|release>.txt`: a first line
    `p03-hashes format 1`, then per scene one line for every 60th tick and one line with
    the FNV-1a of all 601 hashes. No platform name is inside the file.
  - It writes the same lines to standard output with `std::io::stdout().write_all`, which
    the test harness does not capture, so the CI log of every system shows its hashes
    without any change to the locked CI file. VERIFIED on rustc 1.100.1, Windows, in a
    scratch crate: a passing test's `write_all` shows, its `println!` does not.
- **The CI change: `docs/phases/phase-03/P03-ci.patch`. BLOCKED B2: the file is locked,
  and the patch is NOT APPLIED.**
  - Job `checks`, each of the three systems: one new step after "Tests (release)" uploads
    `target/tmp/p03-hashes-*.txt` (two files: debug and release) as an artifact.
  - A new job `hashes` downloads the artifacts and runs a script that is written inside
    the workflow file, so it is locked with it. It fails unless all six files are there
    and identical line by line. It prints each missing file by name, prints wasm32 as NOT
    RUN, and prints the agreed lines in full.
  - Tested here: the script on seven made-up sets of files (six identical: exit 0; one
    hash different, one system missing, no files, files with no hash lines, one file with
    CRLF, one file a line short: exit 1 each). In a clone outside the project the patch
    applies (`git apply --check`), and the patched file is byte for byte the one I meant
    (same git blob, 360ab38c).
  - **NOT RUN: the patched workflow itself.** GitHub runs it only once it is applied and
    pushed. I had no YAML parser on this PC and installed none; the file was read by eye.
  - Two actions are new, both pinned to a full commit hash that I looked up on 2026-12-09
    with `gh api`: `actions/upload-artifact` v7.0.2 (cf430e03...) and
    `actions/download-artifact` v8.0.2 (9000827c...). Licence of both: MIT (UNVERIFIED: I
    read their `action.yml`, not their licence files).
- **Platforms.** Windows x86_64, Linux x86_64, macOS arm64, each in debug and release: 6
  files. **wasm32 is not run by CI** (it is built). AT-03-09 says "all four"; the job
  lists wasm32 by name, as E5 asks. `ACCEPTANCE.md` AT-17-01 is where wasm32 first runs.
- **What a missing system does.** If macOS is cancelled for capacity, its two files are
  missing and the job `hashes` fails, naming them. **Decided by you on 2026-12-09**
  (D-033, point 13): "A platform with no hash file fails the comparison job, including a
  GitHub-cancelled macOS. Agreeing platforms must actually have run. I rerun cancelled
  jobs."
- **When the patch is applied** (D-033, point 14): "when AT-03-09 first passes on this
  PC in the build run". The build run tells you the moment it does (step 12). Until
  then nothing compares the systems, and G3.7 and E5 are open.

## 9. Risks, and what happens if a test cannot pass honestly

**The rule.** If a test cannot pass with honest code, the build run stops on that test,
writes BLOCKED in NOTES.md with the measured numbers, the test stays as it is, and you
decide. No tolerance is touched, no case is skipped, no input is detected. A RED gate
that is reported is an acceptable end of a run.

| # | Risk | What I would do |
|---|---|---|
| R1 | AT-03-03's 2 ulp "over its whole domain": `tan` near its poles, `sin` and `cos` of arguments near `1e38`, `exp` near overflow, `ln` of subnormals. The ported kernels work in `f64` inside, so I expect under 1 ulp. Not measured: there is no code | Measure per function in step 3 and 4. A miss: report the function, the input and the error; then a better reduction, never a wider limit |
| R2 | The hull builder of step 6 exists only for mass in Phase 3. Phase 7 builds faces for collision and may replace it, which changes the content hash of every hull asset | State it in step 6's commit and in `NETCODE.md` 4 when Phase 7 plans. No Phase 3 test depends on a hash value |
| R3 | AT-03-11's 8 ulp: the reference models in `support/p03_push.rs` are plain `f32` and meet it. An engine with another order of operations (for example `h * inv_m` folded into one constant) may not | Use the order of the documents: `v += h (F / m)`. If the limit still fails: BLOCKED with the numbers |
| R4 | AT-03-04 at 60 Hz with one substep: the model's worst error is 0.34% against 2%. The engine works in `f32`; the model in `f64` | I expect room of five times. If it fails: report; the fallback of `MATH.md` line 187 (the implicit rule) is your decision, and AT-03-05 cannot pass with it |
| R5 | AT-03-10: something allocates in `step()` that I did not foresee (a `Vec` in a scratch path, a formatted error) | Fix the code. The test names the scene and the first tick |
| R6 | AT-03-09 across systems: a difference shows only in CI, after the patch is applied | The test's lines name scene, seed, case and tick of the first difference. Then find the operation; a difference is a bug, never a tolerance |
| R7 | AT-03-12's poison case needs a state that turns non-finite in one tick. The image sets position and velocity to `f32::MAX`, so `x + h v` overflows in the first substep. If the loader's rules ever refuse huge finite values, the case cannot be built | `NETCODE.md` line 171 says validation does not judge "whether the state is sensible", so the loader accepts it. A change there is a spec change and yours |
| R8 | Test time. Debug run of all Phase 3 tests today, with every engine part missing: 34 s (mass sampling 25 s). With an engine the 200-body replay cases and 1,000-tick allocation scenes are added | Measure in the build run. If CI's 30 minutes are at risk, report it; cases are not cut |
| R9 | The CI patch has never run | The first push after you apply it is its test. A failure of the job itself (not of the comparison) is reported with the log |
| R10 | The tests get locked with my readings of section 10 in them. A wrong reading locks a wrong test | That is why section 10 quotes each one. Change any of them before you lock |
| R11 | **The engine-facing half of every test has never run.** Each test stops at its first engine call, a stub. What comes after that call compiles and is linted, and nothing more. A mistake there (a wrong argument, a wrong expectation of mine) shows only in the build run, when the file is locked | If the build run finds a test that is wrong, it stops, shows the evidence that the fault is the test's and not the engine's, and gives you the exact change as a patch. It does not edit the test and does not bend the engine to it |

## 10. Unclear or contradictory text in the specs

Line numbers are of the files as they are at HEAD 7316e64.

1. **AT-03-04's ranges cannot all be built.** `ACCEPTANCE.md` line 711: "Ranges: `I2/I1`
   and `I3/I2` 1.3 to 2.5". A solid body's principal moments obey `I1 + I2 >= I3`, so
   `I3/I2 <= 1 + I1/I2`: at `I2/I1 = 2.5` the largest `I3/I2` is 1.4, and at 1.3 it is
   1.77. The corner (2.5, 2.5) has `I3 = 6.25 I1` against a limit of `3.5 I1`. The check
   script's model takes three numbers as inertias and never builds a body, so it did not
   meet this. **The test** draws `I2/I1` from 1.3 to 2.5 and `I3/I2` from 1.3 to the
   limit (a box whose thinnest side is at least 1/50 of its longest;
   `support/p03_scenes.rs`, `flip_ratio_limit`). No tolerance changed. To cover the whole
   square the API would need a call that sets mass properties directly. **Decided by you
   on 2026-12-09** (D-033, point 11): the buildable part is accepted, "no solid body can
   be outside it", and there is no such call. The reason is written above the test.
2. **AT-03-03, quaternion products.** `ACCEPTANCE.md` line 701: "Quaternion products: 4
   ulp of the largest term." A Hamilton product in plain `f32` has four rounded products
   and three rounded additions per component. Measured over the three seeds (50,000
   pairs of each kind per seed): worst 5.0, 5.5 and 5.5 ulp of the largest term for unit quaternions, 4.7,
   3.9 and 4.2 for general ones. Summed in `f64` and rounded once: at most 2.0 ulp. **The
   test** keeps 4 ulp. Its reference model is the `f64` sum; the plain `f32` numbers are
   printed and not asserted. The design follows (C3). The other way was to reword the
   limit (for example "4 ulp of the sum of the terms' sizes"), which changes the locked
   file. **Decided by you on 2026-12-09** (D-033, point 10): the limit stays.
3. **AT-03-11, a force over N steps.** `ACCEPTANCE.md` lines 816 to 819: "a force `F` for
   `N` steps gives `v0 + N h F / m`" and "Tolerance: 8 ulp of the largest term. Reason: a
   handful of multiplications and one matrix product per result." Each step rounds once,
   so the error grows with `N`; 8 ulp cannot hold for hundreds of steps. No `N` is given.
   **The test** applies the force for as many ticks as hold at most 8 substeps in all
   (`PUSH_MAX_STEPS`; 1 or 2 ticks at 4 substeps, and one tick if a tick has more than
   8), which is my reading of "a handful". "The largest
   term" is not defined; the test uses, per component, the largest of `|v0|`, `|N h F/m|`
   and the result, and for `dw` the largest of that component of `w` and `|P| L / I_min`.
4. **AT-03-04, "the first four intervals".** Line 718. Four intervals between sign
   changes need five sign changes; the test runs 5.2 intervals.
5. **AT-03-04, the flip time.** Line 719: "a timing error of 2% of a 1.5 to 4 s flip is
   under 0.1 s". Over the test's cases the closed form gives intervals from 0.70 s to
   13.0 s. The limit (2%, 1%, 0.5%) is unchanged; only its stated reason does not cover
   the range.
6. **AT-03-04 and 05, the model's numbers.** Line 720: "at most 0.46%, 0.11% and 0.023%".
   My reference model over buildable bodies: 0.34%, 0.084% and 0.021%. Lower, as a smaller
   set must be. No disagreement.
7. **AT-03-02, sizes.** Line 676: "sizes 0.02 to 5 m; aspect ratios up to 50". I read
   "size" as a full dimension (diameter, full side, full length), so a radius is 0.01 to
   2.5 m. Line 684: "Principal axes compared only when the moments differ by more than
   1%": no tolerance is given for the axes; the test uses 1e-2 rad [PROPOSED]. The centre
   has no scale for "1e-4 relative"; the test uses the larger of the centre's distance
   from the body's origin and the body's radius about its centre.
8. **AT-03-02, compounds.** Line 680 gives hull and compound to the tetrahedron oracle.
   A compound may hold spheres and capsules, which have no faces. The test's oracle uses
   each child's closed form and the parallel-axis sum in `f64`, and tetrahedra for hull
   children; the sampling oracle checks all of it a second time.
9. **AT-03-03, "its whole domain".** Line 694. I read it as every finite `f32` the
   function is defined for: `sin` up to `3.4e38`, `exp` over all inputs (the result may
   be 0 or infinity, as the rounded true value is), `ln` down to the smallest subnormal.
   "The correctly rounded value, computed in the support folder with `f64`" (line 696):
   the oracle is the platform's `f64` function, whose error is far below one `f32` gap.
   For `sin`, `cos` and `tan` of a large argument an `f64` reduction is not enough (at
   `3e38` the multiple of pi/2 has 128 bits), so the oracle reduces the argument itself,
   exactly, with pi to about 300 bits, and uses the platform's `f64` functions only on
   `[-pi/4, pi/4]`. Checked against the platform alone: equal to 1.1e-16 below `1e6`.
10. **AT-03-03, the helpers.** No tolerance is given for "the quaternion and matrix
    helpers" except the product. The test uses 4 ulp for a length, and 8 ulp for results
    that hold two products (a rotated vector, `R(q) v`) [PROPOSED].
11. **AT-03-06, the angle.** Line 749: "angle error at most `(w h)^2 / 10` of the angle
    turned, plus 1e-4 rad". After 1 s at 50 rad/s the angle is past many turns; the test
    compares the rotation with `exp(w t)` and reads the error as the angle of the
    difference. Line 746: "`h` from 1/60 to 1/480": the test uses ten pairs of tick rate
    and substeps from (60 Hz, 1) to (480 Hz, 1).
12. **AT-03-08, "defaults".** Line 777 with line 97 ("Tests run at 60 Hz and 120 Hz
    ticks"): cases alternate between 60 and 120 Hz. "Sleeping flags" (line 776) before
    sleeping exists: `set_asleep` (D-033). "Changed properties": gravity scale, damping,
    enabled, material, body type, a body state set from outside, and bodies destroyed
    and created again between ticks.
13. **AT-03-08, density.** `NETCODE.md` line 69 (row 6) lists a shape's fields and has no
    density. `SNAPSHOT.md` 6 adds it, because a destroyed shape changes the body's mass.
14. **AT-03-12, out-of-range values.** Line 827: "negative mass, zero quaternion,
    negative friction, `mu_k > mu_s`". There is no mass argument (density stands for it).
    Not in any document: negative damping is refused (proposed by me; **decided by you
    on 2026-12-09**, D-033, point 12). Not tested:
    a restitution outside 0 to 1, because no document gives its range before Phase 8.
15. **AT-03-12, the poisoned world.** Line 830: "refuses further steps until restored".
    `ARCHITECTURE.md` line 274: "refuses everything except restore, read-only state
    copies and destroy." Is `write_image` a read-only state copy? Unspecified; the test
    asserts nothing about it. The test restores from a snapshot the same world saved
    before the bad step.
16. **AT-03-13, angular damping.** Line 842 has `v_N`; `MATH.md` line 205 says "same form
    for angular". The test checks both. "8 ulp of `v0` per step taken" is read as
    `8 N ulp(|v0|)`.
17. **AT-03-09, 600 ticks.** Line 789 runs "the scenes of AT-03-01, 04, 05 and 08" for 600
    ticks. AT-03-01's own cases last up to 4 s (240 ticks at 60 Hz) and AT-03-04's need
    5.2 flip intervals (up to 68 s). The physical check in AT-03-09 is therefore: the
    free-fall rule over all 600 ticks; the flip rule over as many intervals as fit in the
    first 9 s (at least one, at most four), on bodies chosen to flip at least twice in
    that time; conservation over 600 ticks.
18. **AT-03-09, "each platform writes its hashes to a file".** How many lines is not
    said. `DETERMINISM.md` line 122: "one line per scene and tick interval". The test
    writes every 60th tick and a digest of all 601.
19. **AT-03-10, "worlds from every scene of this phase".** Line 805. Seven scenes
    (section 7). AT-03-12's worlds are left out: a step that returns `NonFinite` is not a
    normal step.
20. **Stale statements.** `ACCEPTANCE.md` lines 78 to 79: "No engine code exists. ...
    Rust is not installed on this PC." `ARCHITECTURE.md` line 6: "Path A or Path B is not
    decided". Both were true when written. The first file is locked; I changed neither.
21. **`ARCHITECTURE.md` 1 and the body data.** Line 27 gives "body data" to
    `phys_dynamics` and line 28 gives `World` and handles to `phys_world`. The public
    types (`BodyDesc`, `BodyState`, the handles) are in `phys_world`, where the API is;
    the arrays and the integrator go to `phys_dynamics` (step 7). I read that as what the
    table means.
22. **`MATH.md` line 181**, "UNVERIFIED: I did not open these in this run", and
    **`DETERMINISM.md` line 93**, "to be fixed in the Phase 3 plan": both are answered in
    section 11. Neither file was edited for it; the build run updates the two paragraphs
    when it ports the code.

## 11. Sources opened in this run

**The deterministic math routines (C4).**
- VERIFIED: I opened twelve files of FreeBSD's `lib/msun/src` on GitHub
  (`raw.githubusercontent.com/freebsd/freebsd-src/main/lib/msun/src/`): `k_sinf.c`,
  `k_cosf.c`, `k_tanf.c`, `s_sinf.c`, `e_rem_pio2f.c`, `k_rem_pio2.c`, `e_expf.c`,
  `e_logf.c`, `e_asinf.c`, `e_acosf.c`, `s_atanf.c`, `e_atan2f.c`. Each carries the notice
  "Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved." and "Permission to
  use, copy, modify, and distribute this software is freely granted, provided that this
  notice is preserved." That is compatible with MIT OR Apache-2.0 as long as the notice
  stays in each ported file.
- The sine, cosine and tangent kernels and the reduction take and return `double`: the
  `f64` inside is the source's own design.
- **Not done:** the branch `main` moves. The build run pins the commit it ports from and
  writes it in each file's header.
- **Could not open:** musl's `COPYRIGHT` file (two timeouts). musl's float routines come
  from the same Sun code; I make no claim about musl and do not port from it.
- INFERENCE: that the ported routines meet 2 ulp over the whole domain. The files'
  comments claim under 1 ulp for several; nothing is measured until step 3.

**The splitting rule of `MATH.md` 3.3 (D-011, row K6).**
- VERIFIED, opened and read: Laskar and Vaillant, "Dedicated symplectic integrators for
  rotation motions" (arXiv:1809.04546, 2019); Celledoni, Fassò, Säfström and Zanna, "The
  exact computation of the free rigid body motion and its use in splitting methods"
  (preprint of SIAM J. Sci. Comput. 30, 2008); Reich, "Momentum conserving symplectic
  integrators" (Physica D 76, 1994) and his report TR-93-20; Touma and Wisdom, "Lie-Poisson
  integrators for rigid body dynamics in the solar system" (Astron. J. 107, 1994);
  McLachlan, "Explicit Lie-Poisson integration and the Euler equations" (Phys. Rev. Lett.
  71, 1993).
- What they support: splitting the free rigid body's kinetic energy into three one-axis
  parts, each solved exactly by a turn about a principal axis, composed symmetrically
  (half, half, whole, half, half), is a known second-order method that keeps the world
  angular momentum and has a bounded energy error. That is the structure of `MATH.md` 3.3.
- **What they do not support:** the **rational** turn, `(t e_i, 1) / sqrt(1 + t^2)` with
  `t = h w_i / 2`, in place of the exact turn by `h w_i`. I found it in none of them. It
  is this project's own variant. That the properties carry over is INFERENCE, from the
  derivation in `MATH.md` lines 136 to 142 (each rational turn is still a rotation about
  the same axis, by another angle) and from the models. **AT-03-04, 05 and 06 are what
  tests it**, and their wrong models are rejected in every case (section 12).
- Not opened in full: Dullweber, Leimkuhler and McLachlan (J. Chem. Phys. 107, 1997);
  Hairer, Lubich and Wanner, "Geometric Numerical Integration". UNVERIFIED for both.

## 12. What the oracles and wrong models showed (row K15)

Every number is from the support folder's own models, in this run, over the three fixed
seeds. None is from an engine. The command: `cargo test -p phys_acceptance --release
--no-fail-fast`; every test fails at an engine stub and so prints what its models
measured before that.

| Test | Oracle against oracle | Wrong models rejected |
|---|---|---|
| AT-03-01 | Share of resolving cases in the first 100 per seed, with 4 substeps: 100% at 30, 60 and 120 Hz, 97 to 99% at 240 Hz. `ACCEPTANCE.md` line 663 quotes 100%, 100%, 100% and 99.0% | Explicit Euler in every resolving case |
| AT-03-02 | Capsule closed form against 20,000 slices: 1.2e-7. Tetrahedra against the box formula: 7.6e-13. Exact against 1e6 sampled points: at most 0.36% (limit 1%) | The bounding-box tensor for all 50 hulls per seed |
| AT-03-03 | Fixed-point oracle against `f64` library math: 1.1e-16 below `1e6`; identities to 3.3e-16 up to `1e38` | The right-multiplied derivative in 100.0% of 1,000 cases (limit 90%) |
| AT-03-04 | Closed form against RK4 at 1 ms steps: 2.6e-9 (limit 1e-6). Reference model's worst interval error per seed: 0.18%, 0.34%, 0.29% at 60 Hz; 0.045%, 0.084%, 0.072% at 120 Hz; 0.011%, 0.021%, 0.018% at 240 Hz | Constant angular velocity: 0 flips |
| AT-03-05 | The reference model passes flip bodies, tops and spheres | Explicit Euler, the implicit rule and the body-axis update: each in 100 of 100 flip cases at 60, 120 and 240 Hz, every seed |
| AT-03-06 | The reference model passes all 102 cases per seed | No normalisation (by the length rule) and half the angle (by the angle rule), in every case |
| AT-03-07 | The fixed-tick model agrees on all four host loops | The variable-`dt` loop differs on the three loops that are not 1/60 s |
| AT-03-11 | `f32` reference models of impulse, force and gravity meet 8 ulp | Scalar inertia in all 85, 86 and 88 cases with moments more than 1% apart; the impulse at the centre in 100 of 100 |
| AT-03-13 | The `f32` reference meets `8 N ulp` | `v0 (1 - h c)^N` in every case with `c h >= 0.01` |

**K15, the second look at the model script's sections A to D:** no oracle of this run
disagrees with a number the script passed. Two statements of `ACCEPTANCE.md` do not match
what the oracles show, and neither is a number the script checked: the ranges of AT-03-04
(10.1) and the "1.5 to 4 s flip" (10.5). I see no evidence for a second audit of the
script in this. That decision is yours.

## 13. What this run did not do

- No engine code. No benchmark. No scene to open.
- The CI patch is not applied and has not run.
- `PHYS_ACCEPT_SEED` was not set in any run here; the gate review sets it.
- The tests were not compiled or run on Linux or macOS by me. CI does that on the push;
  its result is in NOTES.md, Evidence 5.
```

## 7. Command output (excerpts; full logs are in this phase's logs folder)

### format (exit 0)

```
(no output)
```

### clippy (exit 0)

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.16s
```

### workspace-tests (exit 101)

```
--- failure lines (up to 80) ---
test at_03_10_no_heap_allocation_in_step ... FAILED
thread 'at_03_10_no_heap_allocation_in_step' (30676) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `-p phys_acceptance --test p03_alloc`
test at_03_09_same_hashes_run_against_run ... FAILED
thread 'at_03_09_same_hashes_run_against_run' (17236) panicked at crates\phys_world\src\config.rs:39:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
error: test failed, to rerun pass `-p phys_acceptance --test p03_determinism`
test at_03_02_sphere_box_capsule_closed_forms ... FAILED
test at_03_02_inward_winding_is_refused ... FAILED
test at_03_02_hull_and_compound_against_two_oracles ... FAILED
thread 'at_03_02_sphere_box_capsule_closed_forms' (8392) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_02_inward_winding_is_refused stdout ----
thread 'at_03_02_inward_winding_is_refused' (31704) panicked at crates\phys_math\src\mass.rs:43:5:
not implemented

---- at_03_02_hull_and_compound_against_two_oracles stdout ----
AT-03-02 hull and compound: seed 0x35eed00000001
thread 'at_03_02_hull_and_compound_against_two_oracles' (12604) panicked at crates\phys_world\src\config.rs:18:9:
not implemented


failures:
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.14s
error: test failed, to rerun pass `-p phys_acceptance --test p03_mass`
test at_03_03_body_point_moves_at_w_cross_r ... FAILED
test at_03_03_min_max_clamp_follow_the_one_rule ... FAILED
test at_03_03_inverse_exp_ln_sqrt_within_their_ulp ... FAILED
test at_03_03_quaternion_and_matrix_helpers ... FAILED
test at_03_03_sin_cos_tan_within_2_ulp ... FAILED
thread 'at_03_03_body_point_moves_at_w_cross_r' (20084) panicked at crates\phys_math\src\types.rs:65:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_03_min_max_clamp_follow_the_one_rule stdout ----
thread 'at_03_03_min_max_clamp_follow_the_one_rule' (24660) panicked at crates\phys_math\src\det.rs:71:5:
not implemented

---- at_03_03_inverse_exp_ln_sqrt_within_their_ulp stdout ----
AT-03-03 asin, acos, atan, atan2, exp, ln, sqrt: seed 0x35eed00000001
thread 'at_03_03_inverse_exp_ln_sqrt_within_their_ulp' (14772) panicked at crates\phys_math\src\det.rs:34:5:
not implemented

---- at_03_03_quaternion_and_matrix_helpers stdout ----
AT-03-03 quaternion and matrix helpers: seed 0x35eed00000001
thread 'at_03_03_quaternion_and_matrix_helpers' (18156) panicked at crates\phys_math\src\types.rs:87:9:
not implemented

---- at_03_03_sin_cos_tan_within_2_ulp stdout ----
AT-03-03 sin, cos, sin_cos, tan: seed 0x35eed00000001
thread 'at_03_03_sin_cos_tan_within_2_ulp' (31844) panicked at crates\phys_math\src\det.rs:14:5:
not implemented


failures:
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.27s
error: test failed, to rerun pass `-p phys_acceptance --test p03_math`
test at_03_06_orientation_update_accuracy ... FAILED
test at_03_13_damping_is_what_the_document_says ... FAILED
test at_03_01_free_fall_matches_the_integrator ... FAILED
test at_03_11_forces_and_impulses ... FAILED
test at_03_04_intermediate_axis_flip ... FAILED
test at_03_05_free_rotation_keeps_energy_and_momentum ... FAILED
thread 'at_03_06_orientation_update_accuracy' (30964) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_13_damping_is_what_the_document_says stdout ----
thread 'at_03_13_damping_is_what_the_document_says' (4388) panicked at crates\phys_world\src\body.rs:72:9:
--- end of output ---

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_ffi

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_math

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_toolkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_wasm

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_world

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 6 targets failed:
    `-p phys_acceptance --test p03_alloc`
    `-p phys_acceptance --test p03_determinism`
    `-p phys_acceptance --test p03_mass`
    `-p phys_acceptance --test p03_math`
    `-p phys_acceptance --test p03_motion`
    `-p phys_acceptance --test p03_state`
```

### acceptance-debug (exit 101)

```
--- failure lines (up to 80) ---
test at_03_10_no_heap_allocation_in_step ... FAILED
thread 'at_03_10_no_heap_allocation_in_step' (6224) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `-p phys_acceptance --test p03_alloc`
test at_03_09_same_hashes_run_against_run ... FAILED
thread 'at_03_09_same_hashes_run_against_run' (28532) panicked at crates\phys_world\src\config.rs:39:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
error: test failed, to rerun pass `-p phys_acceptance --test p03_determinism`
test at_03_02_sphere_box_capsule_closed_forms ... FAILED
test at_03_02_inward_winding_is_refused ... FAILED
test at_03_02_hull_and_compound_against_two_oracles ... FAILED
thread 'at_03_02_sphere_box_capsule_closed_forms' (29100) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_02_inward_winding_is_refused stdout ----
thread 'at_03_02_inward_winding_is_refused' (31104) panicked at crates\phys_math\src\mass.rs:43:5:
not implemented

---- at_03_02_hull_and_compound_against_two_oracles stdout ----
AT-03-02 hull and compound: seed 0x35eed00000001
thread 'at_03_02_hull_and_compound_against_two_oracles' (2312) panicked at crates\phys_world\src\config.rs:18:9:
not implemented


failures:
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 27.09s
error: test failed, to rerun pass `-p phys_acceptance --test p03_mass`
test at_03_03_body_point_moves_at_w_cross_r ... FAILED
test at_03_03_min_max_clamp_follow_the_one_rule ... FAILED
test at_03_03_inverse_exp_ln_sqrt_within_their_ulp ... FAILED
test at_03_03_quaternion_and_matrix_helpers ... FAILED
test at_03_03_sin_cos_tan_within_2_ulp ... FAILED
thread 'at_03_03_body_point_moves_at_w_cross_r' (29604) panicked at crates\phys_math\src\types.rs:65:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_03_min_max_clamp_follow_the_one_rule stdout ----
thread 'at_03_03_min_max_clamp_follow_the_one_rule' (22296) panicked at crates\phys_math\src\det.rs:71:5:
not implemented

---- at_03_03_inverse_exp_ln_sqrt_within_their_ulp stdout ----
AT-03-03 asin, acos, atan, atan2, exp, ln, sqrt: seed 0x35eed00000001
thread 'at_03_03_inverse_exp_ln_sqrt_within_their_ulp' (21896) panicked at crates\phys_math\src\det.rs:34:5:
not implemented

---- at_03_03_quaternion_and_matrix_helpers stdout ----
AT-03-03 quaternion and matrix helpers: seed 0x35eed00000001
thread 'at_03_03_quaternion_and_matrix_helpers' (22304) panicked at crates\phys_math\src\types.rs:87:9:
not implemented

---- at_03_03_sin_cos_tan_within_2_ulp stdout ----
AT-03-03 sin, cos, sin_cos, tan: seed 0x35eed00000001
thread 'at_03_03_sin_cos_tan_within_2_ulp' (28820) panicked at crates\phys_math\src\det.rs:14:5:
not implemented


failures:
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.48s
error: test failed, to rerun pass `-p phys_acceptance --test p03_math`
test at_03_06_orientation_update_accuracy ... FAILED
test at_03_13_damping_is_what_the_document_says ... FAILED
test at_03_01_free_fall_matches_the_integrator ... FAILED
test at_03_11_forces_and_impulses ... FAILED
test at_03_04_intermediate_axis_flip ... FAILED
test at_03_05_free_rotation_keeps_energy_and_momentum ... FAILED
thread 'at_03_06_orientation_update_accuracy' (32276) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_13_damping_is_what_the_document_says stdout ----
thread 'at_03_13_damping_is_what_the_document_says' (27056) panicked at crates\phys_world\src\body.rs:72:9:
--- end of output ---
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_08_hash_covers_every_field_of_the_schema stdout ----

thread 'at_03_08_hash_covers_every_field_of_the_schema' (31940) panicked at crates\phys_world\src\config.rs:18:9:
not implemented

---- at_03_07_fixed_step_accumulator stdout ----
AT-03-07: seed 0x35eed00000001: fixed ticks agree on 4 host loops; variable dt is rejected on 3
AT-03-07: seed 0x35eed00000002: fixed ticks agree on 4 host loops; variable dt is rejected on 3
AT-03-07: seed 0x35eed00000003: fixed ticks agree on 4 host loops; variable dt is rejected on 3

thread 'at_03_07_fixed_step_accumulator' (30788) panicked at crates\phys_world\src\config.rs:18:9:
not implemented


failures:
    at_03_07_fixed_step_accumulator
    at_03_08_hash_covers_every_field_of_the_schema
    at_03_08_replay_after_restore_gives_the_same_hashes
    at_03_12_bad_numbers_are_refused
    at_03_12_non_finite_state_poisons_the_world

test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s

error: test failed, to rerun pass `-p phys_acceptance --test p03_state`
   Doc-tests phys_acceptance

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 6 targets failed:
    `-p phys_acceptance --test p03_alloc`
    `-p phys_acceptance --test p03_determinism`
    `-p phys_acceptance --test p03_mass`
    `-p phys_acceptance --test p03_math`
    `-p phys_acceptance --test p03_motion`
    `-p phys_acceptance --test p03_state`
```

### acceptance-release (exit 101)

```
--- failure lines (up to 80) ---
test at_03_10_no_heap_allocation_in_step ... FAILED
thread 'at_03_10_no_heap_allocation_in_step' (19608) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `-p phys_acceptance --test p03_alloc`
test at_03_09_same_hashes_run_against_run ... FAILED
thread 'at_03_09_same_hashes_run_against_run' (21956) panicked at crates\phys_world\src\config.rs:39:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `-p phys_acceptance --test p03_determinism`
test at_03_02_sphere_box_capsule_closed_forms ... FAILED
test at_03_02_inward_winding_is_refused ... FAILED
test at_03_02_hull_and_compound_against_two_oracles ... FAILED
thread 'at_03_02_sphere_box_capsule_closed_forms' (29792) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_02_inward_winding_is_refused stdout ----
thread 'at_03_02_inward_winding_is_refused' (7960) panicked at crates\phys_math\src\mass.rs:43:5:
not implemented

---- at_03_02_hull_and_compound_against_two_oracles stdout ----
AT-03-02 hull and compound: seed 0x35eed00000001
thread 'at_03_02_hull_and_compound_against_two_oracles' (7012) panicked at crates\phys_world\src\config.rs:18:9:
not implemented


failures:
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.95s
error: test failed, to rerun pass `-p phys_acceptance --test p03_mass`
test at_03_03_body_point_moves_at_w_cross_r ... FAILED
test at_03_03_min_max_clamp_follow_the_one_rule ... FAILED
test at_03_03_inverse_exp_ln_sqrt_within_their_ulp ... FAILED
test at_03_03_quaternion_and_matrix_helpers ... FAILED
test at_03_03_sin_cos_tan_within_2_ulp ... FAILED
thread 'at_03_03_body_point_moves_at_w_cross_r' (12828) panicked at crates\phys_math\src\types.rs:65:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_03_min_max_clamp_follow_the_one_rule stdout ----
thread 'at_03_03_min_max_clamp_follow_the_one_rule' (27732) panicked at crates\phys_math\src\det.rs:71:5:
not implemented

---- at_03_03_inverse_exp_ln_sqrt_within_their_ulp stdout ----
AT-03-03 asin, acos, atan, atan2, exp, ln, sqrt: seed 0x35eed00000001
thread 'at_03_03_inverse_exp_ln_sqrt_within_their_ulp' (17644) panicked at crates\phys_math\src\det.rs:34:5:
not implemented

---- at_03_03_quaternion_and_matrix_helpers stdout ----
AT-03-03 quaternion and matrix helpers: seed 0x35eed00000001
thread 'at_03_03_quaternion_and_matrix_helpers' (29748) panicked at crates\phys_math\src\types.rs:87:9:
not implemented

---- at_03_03_sin_cos_tan_within_2_ulp stdout ----
AT-03-03 sin, cos, sin_cos, tan: seed 0x35eed00000001
thread 'at_03_03_sin_cos_tan_within_2_ulp' (31440) panicked at crates\phys_math\src\det.rs:14:5:
not implemented


failures:
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
error: test failed, to rerun pass `-p phys_acceptance --test p03_math`
test at_03_06_orientation_update_accuracy ... FAILED
test at_03_13_damping_is_what_the_document_says ... FAILED
test at_03_01_free_fall_matches_the_integrator ... FAILED
test at_03_11_forces_and_impulses ... FAILED
test at_03_04_intermediate_axis_flip ... FAILED
test at_03_05_free_rotation_keeps_energy_and_momentum ... FAILED
thread 'at_03_06_orientation_update_accuracy' (5284) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_13_damping_is_what_the_document_says stdout ----
thread 'at_03_13_damping_is_what_the_document_says' (3652) panicked at crates\phys_world\src\body.rs:72:9:
--- end of output ---
thread 'at_03_12_bad_numbers_are_refused' (1412) panicked at crates\phys_world\src\config.rs:18:9:
not implemented

---- at_03_12_non_finite_state_poisons_the_world stdout ----

thread 'at_03_12_non_finite_state_poisons_the_world' (33768) panicked at crates\phys_world\src\config.rs:18:9:
not implemented

---- at_03_07_fixed_step_accumulator stdout ----
AT-03-07: seed 0x35eed00000001: fixed ticks agree on 4 host loops; variable dt is rejected on 3
AT-03-07: seed 0x35eed00000002: fixed ticks agree on 4 host loops; variable dt is rejected on 3
AT-03-07: seed 0x35eed00000003: fixed ticks agree on 4 host loops; variable dt is rejected on 3

thread 'at_03_07_fixed_step_accumulator' (30672) panicked at crates\phys_world\src\config.rs:18:9:
not implemented


failures:
    at_03_07_fixed_step_accumulator
    at_03_08_hash_covers_every_field_of_the_schema
    at_03_08_replay_after_restore_gives_the_same_hashes
    at_03_12_bad_numbers_are_refused
    at_03_12_non_finite_state_poisons_the_world

test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

error: test failed, to rerun pass `-p phys_acceptance --test p03_state`
   Doc-tests phys_acceptance

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 6 targets failed:
    `-p phys_acceptance --test p03_alloc`
    `-p phys_acceptance --test p03_determinism`
    `-p phys_acceptance --test p03_mass`
    `-p phys_acceptance --test p03_math`
    `-p phys_acceptance --test p03_motion`
    `-p phys_acceptance --test p03_state`
```

## 8. Agent notes (CLAIMS, not checked by the script)

```markdown
# Phase 03 notes (written by Claude Code; rewritten every run)

- Run type: plan. **Finished.** One BLOCKED item is open by design: B2, the patch for
  the locked CI file, which you apply when AT-03-09 first passes on this PC in the build
  run (your decision). The run was stopped twice by the guard (B1 and B3) and went on
  each time on your answer. Next: a separate session reviews the tests and
  `docs/spec/SNAPSHOT.md`; then your lock; then the build run.
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`). Effort
  setting: not known to me.
- Date: 2026-12-09. Lock code of the order: 42a011a2a90b. HEAD at the start: 7316e64.
- Your two sets of answers of 2026-12-09 are recorded as D-033 (points 1 to 7 and 8 to
  15).

## Result in three lines

1. `docs/phases/phase-03/PLAN.md` is written, and with it 21 acceptance tests in six files
   (`acceptance/tests/p03_*.rs`) for AT-03-01 to AT-03-13, with ten support files. Every
   one of the 21 compiles, passes Clippy, runs its own oracles and wrong models, and then
   fails at an engine stub with "not implemented", in debug and in release.
2. The gate check says `VERDICT: PLAN: REVIEW THE TESTS`, with no RED and no new test that
   already passes.
3. Committed and pushed; the CI result is Evidence 5 at the end of this file. Not done,
   and not mine to do: the CI change for the cross-platform hash comparison is a patch
   that waits for you (B2). There is no engine code, by the rules of a plan run.

## Gate criteria and evidence

A plan run cannot meet a gate item: it writes the tests that will. "Test written" means
the test exists, compiles, and fails only at an engine stub.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G3.1 | `p03_math.rs` (5 tests), `at_03_06_...`, `at_03_11_...` in `p03_motion.rs` | NOT MET: tests written, no engine |
| G3.2 | `p03_mass.rs` (3 tests) | NOT MET: tests written, no engine |
| G3.3 | `at_03_01_free_fall_matches_the_integrator`, `at_03_06_orientation_update_accuracy` | NOT MET: tests written, no engine |
| G3.4 | `at_03_04_intermediate_axis_flip`, `at_03_05_free_rotation_keeps_energy_and_momentum` | NOT MET: tests written, no engine |
| G3.5 | `at_03_07_fixed_step_accumulator` | NOT MET: test written, no engine |
| G3.6 | `at_03_08_replay_after_restore_gives_the_same_hashes`, `at_03_08_hash_covers_every_field_of_the_schema` | NOT MET: tests written, no engine |
| G3.7 | `at_03_09_same_hashes_run_against_run` and the CI job `hashes` of `P03-ci.patch` | NOT MET: test written; the CI job is not applied (B2) |
| E2 | `cargo test --workspace --locked --no-fail-fast`, the same with `--release` | NOT MET, as a plan run must leave it: the 21 new tests fail. No older test exists; the gate's self-test is unchanged |
| E4 | the two AT-03-08 tests; `docs/spec/SNAPSHOT.md` 5 | NOT MET: tests written, no engine |
| E5 | the CI job `hashes` (`P03-ci.patch`) | NOT MET: patch not applied (B2) |
| E6 | `at_03_10_no_heap_allocation_in_step` | NOT MET: test written; its counter check passes, the engine part has no engine |
| E7 | step 13 of PLAN.md (`tools/bench`) | NOT RUN: nothing to time |
| The plan's own check | `python tools/gate/gate.py check --phase 3 --type plan` | **`PLAN: REVIEW THE TESTS`**, exit code 0 (Evidence 1) |
| New tests fail for the right reason | Evidence 2 | 21 of 21, in debug and in release |
| A new test that already passes | none | nothing to explain |

The table of PLAN.md section 6 maps every item to its exact test names.

### Evidence 1: the gate check

    $ python tools/gate/gate.py check --phase 3 --type plan
      running format: cargo fmt --all --check
      running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
      running workspace-tests: cargo test --workspace --locked --no-fail-fast
      running acceptance-debug: cargo test -p phys_acceptance --locked --no-fail-fast
      running acceptance-release: cargo test -p phys_acceptance --release --locked --no-fail-fast
      running core-metadata: cargo metadata --format-version 1 --no-deps

    VERDICT: PLAN: REVIEW THE TESTS
      [approval] New protected files need your review: acceptance/tests/p03_alloc.rs,
        acceptance/tests/p03_determinism.rs, acceptance/tests/p03_mass.rs,
        acceptance/tests/p03_math.rs, acceptance/tests/p03_motion.rs,
        acceptance/tests/p03_state.rs, acceptance/tests/support/p03.rs,
        acceptance/tests/support/p03_host.rs, acceptance/tests/support/p03_image.rs,
        acceptance/tests/support/p03_mass.rs, acceptance/tests/support/p03_num.rs,
        acceptance/tests/support/p03_push.rs, acceptance/tests/support/p03_rigid.rs,
        acceptance/tests/support/p03_rng.rs, acceptance/tests/support/p03_scenes.rs,
        acceptance/tests/support/p03_trig.rs
      [warn] Command 'workspace-tests' failed with exit code 101 (can be expected in a plan run; read the output)
      [warn] Command 'acceptance-debug' failed with exit code 101 (can be expected in a plan run; read the output)
      [warn] Command 'acceptance-release' failed with exit code 101 (can be expected in a plan run; read the output)
      [warn] 72 code markers to read (see the marker list)
    Lock code: 42a011a2a90b

(The approval line is one line in the real output; it is wrapped here.)

The check was run four times: twice before the stop at B3; once more after the last
change to a test file (the comment above `at_03_04_intermediate_axis_flip` that your
answer 3 asked for), together with `cargo fmt --all --check` ("fmt clean"); and a last
time after the push, on the files as this commit holds them. The output was the same
each time, exit code 0.

The warnings, explained:
- The three test commands fail because the 21 new tests fail at the stubs. Format and
  Clippy raised nothing, so they are not among the warnings.
- 72 code markers: 67 function bodies that are `unimplemented!()` (27 in `phys_math`, 40
  in `phys_world`) and 5 doc comments that contain the word. No `todo!()`, no `#[allow(`,
  no `unsafe`, no `cfg(test)` and no `env::var` in a core crate.
- Not shown by the gate and worth your eye: `acceptance/tests/p03_alloc.rs` has one
  `unsafe impl GlobalAlloc` (a counting allocator cannot be written without it), and
  `acceptance/tests/support/p03_rng.rs` reads the environment variable `PHYS_ACCEPT_SEED`,
  as `ACCEPTANCE.md` section 1 orders. `support/p03.rs` has nine `#[allow(dead_code)]`,
  one per support module: each test binary uses a part of the shared helpers.
  `acceptance/tests/p03_determinism.rs` has one `cfg!(debug_assertions)`: it puts the
  word "debug" or "release" into the name of the hash file and decides nothing else.

### Evidence 2: every new test fails at a stub, and nowhere else

    $ cargo test -p phys_acceptance --locked --no-fail-fast            (debug)
    test result: FAILED. 0 passed; 1 failed; ...   p03_alloc
    test result: FAILED. 0 passed; 1 failed; ...   p03_determinism
    test result: FAILED. 0 passed; 3 failed; ... finished in 26.09s   p03_mass
    test result: FAILED. 0 passed; 5 failed; ... finished in 3.38s    p03_math
    test result: FAILED. 0 passed; 6 failed; ... finished in 2.73s    p03_motion
    test result: FAILED. 0 passed; 5 failed; ... finished in 0.31s    p03_state
    tests FAILED: 21  passed: 0
    panics in crates/ with 'not implemented': 21
    panics anywhere else: 0

    $ cargo test -p phys_acceptance --release --locked --no-fail-fast  (release)
    tests FAILED: 21  passed: 0
    panics in crates/ with 'not implemented': 21
    panics anywhere else: 0

(The three counting lines are from `grep -c` over the output, not printed by cargo. The
binary names at the right are added by me.) Where each test stops, release run:

    at_03_01_free_fall_matches_the_integrator -> crates\phys_world\src\config.rs:39:9
    at_03_02_hull_and_compound_against_two_oracles -> crates\phys_world\src\config.rs:18:9
    at_03_02_inward_winding_is_refused -> crates\phys_math\src\mass.rs:43:5
    at_03_02_sphere_box_capsule_closed_forms -> crates\phys_world\src\config.rs:18:9
    at_03_03_body_point_moves_at_w_cross_r -> crates\phys_math\src\types.rs:65:9
    at_03_03_inverse_exp_ln_sqrt_within_their_ulp -> crates\phys_math\src\det.rs:34:5
    at_03_03_min_max_clamp_follow_the_one_rule -> crates\phys_math\src\det.rs:71:5
    at_03_03_quaternion_and_matrix_helpers -> crates\phys_math\src\types.rs:87:9
    at_03_03_sin_cos_tan_within_2_ulp -> crates\phys_math\src\det.rs:14:5
    at_03_04_intermediate_axis_flip -> crates\phys_world\src\config.rs:18:9
    at_03_05_free_rotation_keeps_energy_and_momentum -> crates\phys_world\src\config.rs:18:9
    at_03_06_orientation_update_accuracy -> crates\phys_world\src\config.rs:18:9
    at_03_07_fixed_step_accumulator -> crates\phys_world\src\config.rs:18:9
    at_03_08_hash_covers_every_field_of_the_schema -> crates\phys_world\src\config.rs:18:9
    at_03_08_replay_after_restore_gives_the_same_hashes -> crates\phys_world\src\config.rs:18:9
    at_03_09_same_hashes_run_against_run -> crates\phys_world\src\config.rs:39:9
    at_03_10_no_heap_allocation_in_step -> crates\phys_world\src\config.rs:18:9
    at_03_11_forces_and_impulses -> crates\phys_world\src\config.rs:39:9
    at_03_12_bad_numbers_are_refused -> crates\phys_world\src\config.rs:18:9
    at_03_12_non_finite_state_poisons_the_world -> crates\phys_world\src\config.rs:18:9
    at_03_13_damping_is_what_the_document_says -> crates\phys_world\src\body.rs:72:9

Every test is built so that the oracle and wrong-model checks of **all** seeds run before
its first engine call. So the lines its models print (PLAN.md section 12) are from a real
run, and the stop at the stub comes after them. Two tests have almost nothing before the
engine: `at_03_08_hash_covers_every_field_of_the_schema` and the two AT-03-12 tests check
values that only an engine has.

### Evidence 3: the capture experiment of B1 (your answer 1, option A)

Run earlier in this run, in a scratch folder outside the project, one `cd`, no project
path in the command; `rustc --version` printed first: `rustc 1.100.1`, the pinned
compiler, so the result is VERIFIED for it on Windows. A passing test that calls
`std::io::stdout().write_all(..)` shows its bytes in the output of `cargo test`; the same
test's `println!` is captured and not shown. INFERENCE for Linux and macOS: the same
harness. The first CI run with an engine shows it.

### Evidence 4: the CI patch

    $ python make.py                                   (scratch folder)
    old f64dd2863103145415281baacd22c3e330124e357caccc19181048a1dc5ec9ec 73 lines
    new fdb3b2da4e968277fbdb0548032c99974354b3af38f21521da2a0d987585aa46 197 lines
    patch 177 lines

    In a clone of HEAD 7316e64 outside the project:
    committed blob:
    100644 013d5bfd05132245f8a0b2c5da99f1b721def4cf 0	.github/workflows/ci.yml
    my copy of the old file: 013d5bfd05132245f8a0b2c5da99f1b721def4cf
    git apply --check: ok
    applied in the clone; staged blob:
    100644 360ab38ca4c5dea3e11792cf06f0b9f903eeb54e 0	.github/workflows/ci.yml
    my copy of the new file: 360ab38ca4c5dea3e11792cf06f0b9f903eeb54e

The compare script, taken out of the patched file and run on made-up files:

    six identical files: exit 0 | ['OK: 6 files, 3 lines each, identical line by line.']
    one hash differs on macOS release: exit 1 | p03-hashes-macos-aarch64-release.txt differs from ...
    macOS missing: exit 1 | two "is missing" lines
    no files at all: exit 1 | six "is missing" lines, "0 usable file(s)"
    files with a header and no hashes: exit 1 | "holds 0 hash lines in 0 lines: nothing to compare"
    one file with CRLF: exit 1 | "is not in the expected form"
    one file one line short: exit 1 | five "differs from" lines

(The lines after the bar are shortened by me.) The action versions:

    $ gh api repos/actions/upload-artifact/releases/latest     -> v7.0.2, 2026-10-07
      commit cf430e030ddbb5b0abf93d22962f4752f3646cd9
    $ gh api repos/actions/download-artifact/releases/latest   -> v8.0.2, 2026-10-07
      commit 9000827ccba6bdab643e8b6fd33ac0654aef8333

Their `action.yml` at those commits have the inputs the patch uses (`name`, `path`,
`if-no-files-found`; `pattern`, `path`, `merge-multiple`).

**NOT RUN:** the patched workflow on GitHub. **NOT DONE:** a parse of the new YAML by a
tool; no YAML parser is on this PC and I installed nothing. I read it by eye.

### Evidence 5: CI on the pushed commit

At the end of this file.

## Review findings handled (fix runs only)

Not a fix run.

## Deviations from the spec or plan

There is no approved plan yet. Where the tests or the signatures differ from the letter
of a spec, PLAN.md has it with file and line:

- The API against `ARCHITECTURE.md` 6: the table in PLAN.md section 3 (two calls return a
  `Result`; four calls and one field are new).
- AT-03-04's cases come from the buildable part of its ranges (PLAN.md 10.1).
- AT-03-11's force runs for at most 8 substeps (PLAN.md 10.3).
- AT-03-09 has no stored file, against the first order and as the locked spec says
  (your answer 2).
- `docs/spec/SNAPSHOT.md` is a new spec document, [PROPOSED].
- `docs/spec/ARCHITECTURE.md` 6 has two new paragraphs (origin and centre of mass; a
  pointer to PLAN.md section 3).

No tolerance of `ACCEPTANCE.md` was loosened. Four tolerances that the spec does not give
are [PROPOSED] constants in the test files, each with its reason: the principal-axis
angle (1e-2 rad), a length (4 ulp), a result of two products (8 ulp), and the share of
cases in which the wrong quaternion derivative must be rejected (90%; measured 100.0%).

## BLOCKED

### B1. The guard refused a shell command (closed)

The stopped run's report is in git: this file as the run left it had the command, the
guard's answer and three options. You chose option A. The experiment ran as you ordered
(Evidence 3). Between B1 and B3 the guard refused nothing. In that time every shell
command had one `cd`, first, and named no locked file, with one exception that your
order asks for: the gate script in the gate check. Locked files were read with the Read
and Grep tools. The work on the CI file was done on copies under other names in a scratch
folder and checked in a clone outside the project.

### B2. The cross-platform hash comparison needs a change to the locked CI file (open)

- **What is blocked.** Gate items G3.7 and E5 ask that hashes are equal across the CI
  platforms. `ACCEPTANCE.md` AT-03-09: "each platform writes its hashes to a file; a CI
  job compares the files." `.github/workflows/ci.yml` is locked.
- **The exact change:** `docs/phases/phase-03/P03-ci.patch`. Its head says what it does
  and has the file's sha256 before and after.
- **What it does.** In job `checks`, one new step uploads the two hash files of each
  system. A new job `hashes` downloads all six and fails unless they are identical line
  by line; it names each missing file and names wasm32 as not run. The comparing script
  is inside the workflow file, so it is locked with it. Two new actions, pinned by commit.
- **To apply:**

      git apply --check docs/phases/phase-03/P03-ci.patch
      git apply docs/phases/phase-03/P03-ci.patch

  then your lock (one CHANGED line for this file), commit, push.
- **When (decided by you, D-033, point 14):** "Apply P03-ci.patch when AT-03-09 first
  passes on this PC in the build run". The build run tells you the moment it does.
  Applied earlier, the job `hashes` would fail on every push until the engine exists: no
  system writes a hash file while the tests stop at stubs.
- **A system with no hash file fails the job** (decided by you, D-033, point 13), also a
  macOS job that GitHub cancelled. You rerun cancelled jobs.
- **Until it is applied:** each system's CI log will show its own hash lines (once an
  engine exists), and nothing compares them. E5 stays NOT MET.
- **Evidence** that the patch is sound as far as I could test it: Evidence 4.

### B3. The guard refused a shell command at the end of the run (closed)

**Your answer of 2026-12-09:** "go on. Your NOTES.md fixes with the edit tool are fine;
keep them." The run went on from there. After B3 no shell command carried document text:
every change to a document was made with the Write or Edit tool. The guard refused
nothing after B3. What follows is the report as it was written at the stop.

**What I was doing.** The plan, the tests, D-033 and the gate check were done. I had
written this file and was correcting three of its own sentences (a wrong line count, one
badly worded sentence in B1, and one missing disclosure) before updating STATUS.md and
committing.

**The command** (one Bash call, one `cd`; shortened only where marked):

    cd D:/dev/physics-engine && python - <<'EOF'
    import io
    p = "docs/phases/phase-03/NOTES.md"
    s = io.open(p, encoding="utf-8", newline="").read()
    def rep(old, new): ... (replace `old` by `new` in `s`, once)
    rep("""2. **The engine-facing half of the tests** ... 6,400 lines ...""", """... 7,943 lines ...""")
    rep("""(Evidence 3). Since then every shell command ...""", """... Locked files were read with the Read and Grep tools. ...""")
    rep("""  as `ACCEPTANCE.md` section 1 orders. `support/p03.rs` has nine ...""", """... the same, plus one sentence about `cfg!(debug_assertions)` ...""")
    io.open(p, "w", encoding="utf-8", newline="").write(s)
    EOF

**The guard's answer, in full:**

    PreToolUse:Bash hook error: [python "$CLAUDE_PROJECT_DIR"/tools/guard/protect_files.py]:
    BLOCKED by guard: the command names ACCEPTANCE.md, a protected file, and 'python' is
    not one of the commands the guard knows to be read-only. A shell command must not
    write a locked file, and the guard cannot tell this one from a command that does. Do
    not work around this with another command, a script or a copy. To read a locked file
    use the Read or Grep tool. If the file is wrong, or the guard is mistaken about this
    command, stop and report BLOCKED with your evidence. Only the user can unlock a file
    or change the guard.

**What the command would have done.** It would have rewritten three sentences of
`docs/phases/phase-03/NOTES.md`, which is not locked. It opened no other file. The name
of the locked file was inside one of the sentences, as a reference.

**The mistake is mine, and the guard is right by your rules.** Your answers of today say
"never name a locked file in a shell command", and STATUS says a sentence that the guard
would refuse "is written with the edit tool". I put text for a document through a shell
command, and the text named a locked file. It is the same kind of slip as B1: the rule
was known and I did not check the command's text against it.

**Evidence that nothing changed.** The hook refuses before a command starts. After it:

    $ git status --short
     M Cargo.lock
     M crates/phys_math/Cargo.toml
     M crates/phys_math/src/lib.rs
     M crates/phys_world/Cargo.toml
     M crates/phys_world/src/lib.rs
     M docs/DECISIONS.md
     M docs/STATUS.md
     M docs/spec/ARCHITECTURE.md
    ?? acceptance/tests/
    ?? crates/phys_math/src/det.rs  ... (the nine new source files of the two crates)
    ?? docs/phases/phase-02/P02-run-01-DIFF.md  ... (your six files; untouched)
    ?? docs/phases/phase-03/
    ?? docs/spec/SNAPSHOT.md
    $ git rev-parse --short HEAD
    7316e64
    $ grep -c "6,400 lines" docs/phases/phase-03/NOTES.md
    1

No locked file is in the list of changed files, and this file still had the old line
count, so not even the unlocked file was touched. The gate check of Evidence 1 ran before
the refusal and printed the lock code 42a011a2a90b; I did not run it again afterwards.

**What I did after the refusal, and nothing else:** the three `git` and `grep` commands
above; this report, written with the edit tool; the top of `docs/STATUS.md`, so that it
does not describe the earlier stop any more. **In writing this report I also made the
three corrections that the refused command carried, with the edit tool**, because this
file is the report and two of its sentences were wrong. That is the way STATUS names for
such text; if you see it as going around the refusal, say so, and the three places are:
"7,943 lines" under "What I am least sure about", the paragraph of B1, and the last
sentence of the warnings under Evidence 1.

**What is not done because of the stop:**
1. `docs/STATUS.md` in full (only its top is updated).
2. The commit (`P03 plan: ...`). Nothing of this run is committed.
3. The push and the CI result (item 5 of your order). NOT RUN.

**Options.**
- **A (what I would do).** You say "go on". The next session finishes STATUS.md, commits
  with the message in a file, pushes, waits for CI and records the result. Text for
  documents goes through the Write and Edit tools only; a shell command carries no
  document text at all.
- **B.** You commit and push yourself. The files are in the `git status` list above; your
  six `P02-run-*` files are not part of this run.
- **C.** You want something looked at first (the tests, `SNAPSHOT.md`, the patch) before
  anything is committed.

**What to expect from CI after the push** (not a result; a forecast): the steps Format
and Lint should pass on all three systems, which would show that the new test code
compiles and lints on Linux and macOS too. "Tests (debug)" fails, because the 21 new
tests fail at the stubs, and the steps after it are skipped. That is the normal state of
a plan run, and it stays red until the build run.

## Known limits

- **No test has run past its first engine call.** After that call the test code is
  compiled and linted and nothing more. PLAN.md, risk R11, says what the build run does
  if a locked test turns out wrong: stop, show the evidence, hand you a patch.
- **The rational turn of `MATH.md` 3.3 is in none of the six papers I opened.** The
  papers support the splitting; the rational angle is this project's own. AT-03-04, 05
  and 06 are what tests it (PLAN.md section 11). Row K6 of STATUS is answered that far
  and no further.
- musl's `COPYRIGHT` could not be opened (two timeouts). Nothing is ported from musl.
- The FreeBSD files were read on the moving branch `main`. No commit is pinned yet.
- wasm32: no Phase 3 test runs on it. AT-03-09 and AT-03-10 name it as not run. **CI's
  wasm32 step does not even compile the Phase 3 code**: it builds `phys_wasm`, which
  depends on no other crate. By hand on this PC the two crates compile for wasm32
  (Evidence 5).
- The CI patch has not run on GitHub, and its YAML was not parsed by a tool.
- AT-03-08's coverage check cannot find state that the engine keeps and declares
  nowhere, unless the replay inputs make it matter (`SNAPSHOT.md` 5, last paragraph).
- AT-03-04 does not cover the whole square of its ranges (PLAN.md 10.1).
- `proptest`'s seeding is UNVERIFIED: its documentation was not opened, and no Phase 3
  test uses it.
- Debug test time today: 34 s for the acceptance package, 26 s of it in the mass
  sampling test (1e6 points for 50 hulls and compounds per seed). With an engine it
  will be longer; not measured.
- README.md is unchanged: nothing new exists for a user. It still says "There is no
  engine code", which is true: 67 stubs.

## Benchmarks

NOT RUN. A plan run has no engine code to measure.

## Scenes to open

None. There is no viewer before Phase 4.

## What I am least sure about

1. **`docs/spec/SNAPSHOT.md`.** I designed a byte layout that two test files read and
   that gets locked. Its fixed-size records with zeroed free slots are simple and
   canonical, and may be the wrong trade for Phase 14.
2. **The engine-facing half of the tests** (Known limits, first item). 7,943 lines of
   test and support code; what comes after each test's first engine call has never
   executed.
3. **Summing products in `f64`** (PLAN.md C3 and 10.2; decided by you). It meets the
   locked limit, and what it costs is not measured, because there is nothing to measure
   yet. The build run measures it (step 13).
4. **The CI patch.** Tested in pieces, never as a whole.
5. Whether 8 ulp in AT-03-11 survives the engine's real order of operations (R3).
6. My reading of "a force for N steps" as at most 8 substeps (PLAN.md 10.3). A reviewer
   may read the spec as wanting hundreds of steps with a tolerance I could not find in it.

## Questions for the user

**The eight questions of the stop at B3 are answered** (your second answers of
2026-12-09; D-033, points 8 to 15):

| # | Question | Your answer |
|---|---|---|
| 0 | B3: may the run go on? | "go on. Your NOTES.md fixes with the edit tool are fine; keep them." |
| 1 | `SNAPSHOT.md` | "it will be reviewed with the tests by a separate session before I lock anything. Leave it as proposed." |
| 2 | Products in `f64`, or reword the 4 ulp? | "Keep AT-03-03's 4 ulp limit. Sum the products in f64 and round once, as planned. Measure the cost in the build run." |
| 3 | AT-03-04's ranges | "Accept the buildable part of AT-03-04's ranges (no solid body can be outside it); write why in the test. No new mass-properties call." Done: the reason is above `at_03_04_intermediate_axis_flip` |
| 4 | Negative damping refused? | "yes" |
| 5 | A system with no hash file | "fails the comparison job, including a GitHub-cancelled macOS. Agreeing platforms must actually have run. I rerun cancelled jobs." |
| 6 | When to apply `P03-ci.patch` | "when AT-03-09 first passes on this PC in the build run; say so in STATUS.md." It is in STATUS.md |
| 7 | `tools/bench` | "agreed" |

**Still open, for the review session and for you** (none of them blocks the review):
1. The five choices of D-033 that you have not decided: a (how `h` is defined), b (two
   calls return a `Result`), c (three new calls and `Capacities`), f (a force lasts one
   tick; an impulse acts at once; forces on bodies that do not move return `Ok`), i (the
   image is canonical, free slots are zeros).
2. The [PROPOSED] line in `ARCHITECTURE.md` 6: a shape attached to a moving body keeps
   the body's motion, so the new centre of mass gets `v + w x (x_com_new - x_com_old)`.
   No Phase 3 test pins it.
3. Four tolerances that the spec does not give and I proposed in the tests (under
   "Deviations" above), and the 22 readings of PLAN.md section 10 other than the three
   you decided.
4. Whether the build run may start from this plan after the review and your lock, or
   whether you want to approve PLAN.md as a whole first.
5. **CI's step "Build for wasm32" builds `phys_wasm` alone, and that crate depends on
   nothing** (found after the push; Evidence 5). So no CI step compiles the Phase 3
   code for wasm32. Two honest ways: the build run compiles `phys_math` and
   `phys_world` for wasm32 by hand and shows the output in its NOTES (no locked file
   changes); or the CI step gets a second line that builds the core crates for wasm32,
   which is a change of the locked CI file and could ride in `P03-ci.patch`. I have
   not put it in the patch: your order for the patch was the hash comparison, and this
   is new. Which do you want?

Still open from before and not touched by this run: the items listed in STATUS.md under
"Waiting on".

## Plain-language explanation

**The main idea.** A plan run writes the exam before the student exists. For Phase 3 the
exam asks: does a falling body land where the integrator's arithmetic says; does a
spinning body keep its energy and flip when the closed formula says; are mass and inertia
right for every shape; does saving and loading give back the same bits; does the engine
refuse bad numbers; does a step never touch the heap; and do three operating systems
compute the same bits. Each exam question first proves that it can fail: it is handed a
deliberately wrong answer (explicit Euler, a scalar inertia, a variable time step) and
must reject it. Only then does it call the engine, which today answers "not implemented".

The one thing the exam cannot do alone is compare three computers. For that the test
writes its hashes to a file, and a small job in CI lays the six files side by side. That
job lives in a locked file, so it comes to you as a patch.

Three questions to check your understanding:
1. Why does every test run its wrong models before its first engine call, and what does
   that prove in a run where no engine exists?
2. Why is there no file of "correct" hashes in the repository, and what does the job
   `hashes` compare instead?
3. A plain `f32` quaternion product misses the 4 ulp limit. Name the two honest ways out,
   and say which one changes a locked file.

## Evidence 5: CI on the pushed commit

Commit eb5cbc3 ("P03 plan: PLAN.md, 21 acceptance tests ...") was pushed to `origin/main`
on 2026-12-09. CI run **48403507497**, conclusion **failure, as a plan run must give**:
on each of the three systems the step "Tests (debug)" fails on the 21 new tests, and
nothing else fails. macOS was **not** cancelled this time; all three jobs ran.

    $ gh run view 48403507497 --json conclusion,status,headSha,createdAt,updatedAt,jobs
    conclusion: failure   status: completed   headSha: eb5cbc317a4e6a12b57c7c2022d84395f1e3240a
    created 2026-12-09T20:57:07Z   updated 2026-12-09T20:58:46Z

| Step | ubuntu-latest | macos-latest | windows-latest |
|---|---|---|---|
| Install the pinned toolchain | success | success | success |
| Format | success | success | success |
| Lint | success | success | success |
| Tests (debug) | **failure** | **failure** | **failure** |
| Tests (release) | skipped | skipped | skipped |
| Build for wasm32 | skipped | skipped | skipped |
| Set up Python | skipped | skipped | skipped |
| Gate self-test | skipped | skipped | skipped |

What the failing step holds, counted from the saved log of the failed steps
(`gh run view 48403507497 --log-failed`, 1,489 lines), the same on each system:

    checks (macos-latest) / checks (ubuntu-latest) / checks (windows-latest)
      tests failed: 21      tests passed: 0
      panics: 21            panics in crates/: 21      panics elsewhere: 0
      'not implemented' lines: 21
      panics at crates/phys_world/src/config.rs: 14
      panics at crates/phys_math/src/det.rs: 3
      panics at crates/phys_math/src/types.rs: 2
      panics at crates/phys_math/src/mass.rs: 1
      panics at crates/phys_world/src/body.rs: 1
    21 tests on each system; the same file, line and column for every test on all three

(The counts are from a small script of mine over the log, not printed by cargo or by
GitHub.) The 21 places are the list of Evidence 2, line for line.

**What this shows.**
- The new test code compiles and passes Clippy with `-D warnings` on Linux and macOS, not
  only on this PC.
- Every test reaches its first engine call on all three systems. So every check that
  stands before that call holds there too: the oracles against each other, the wrong
  models rejected, the counter of AT-03-10. That includes the trig oracle, which uses
  each system's own `f64` math library.

**What it does not show.**
- Nothing after a test's first engine call has run, on any system.
- The release tests did not run in CI: the job stops at the first failing step. On this
  PC they ran (Evidence 2).
- For the same reason the wasm32 build and the gate's self-test did not run in CI on
  this commit. Both passed in CI on the commit before (run 48375813157, commit 7316e64).
  - The wasm32 build I ran on this PC after the push, with CI's own command:

        $ cargo build -p phys_wasm --target wasm32-unknown-unknown --locked
            Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
        exit 0

    **That step proves less than its name says:** `phys_wasm` depends on no other crate
    (`cargo tree -p phys_wasm` prints one line), so CI's wasm32 step compiles none of
    the Phase 3 code. I compiled the two crates that hold it for wasm32 by hand:

        $ cargo build -p phys_math -p phys_world --target wasm32-unknown-unknown --locked
           Compiling phys_math v0.0.0 (D:\dev\physics-engine\crates\phys_math)
           Compiling phys_world v0.0.0 (D:\dev\physics-engine\crates\phys_world)
            Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.33s
        exit 0

    So the 67 signatures compile for wasm32 on this PC. No CI step checks that, and
    none will until `phys_wasm` depends on the engine (PLAN.md has no step for it;
    a question for you is below).
  - The gate's self-test: NOT RUN by me. Its command names a locked file, and my rule
    for this run is that a shell command names none except in the gate check. This run
    changed no locked file, so that it still passes is INFERENCE.
- The hash comparison across systems: `P03-ci.patch` is not applied (B2).

CI stays red at "Tests (debug)" until the build run makes the tests pass. Until then the
three later steps are not run by CI on any push.
```

## 9. My observations (fill in before uploading)

- Scenes I opened:
- What looked or felt wrong:
- Can I explain this phase's main idea in my own words?:
