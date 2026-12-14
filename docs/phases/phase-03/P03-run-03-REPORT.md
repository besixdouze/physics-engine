# P03 run 03: GATE report

Sections 1 to 7 are written by gate.py. Section 8 is Claude Code's own account: claims, not evidence. Section 9 is yours.

## 1. Verdict

**GREEN**

GREEN means the automatic checks passed. It does not mean the phase passed.

Failures:
- none

Needs approval:
- none

Warnings:
- none

## 2. Identity

- Time: 2026-12-13T22:28:45-04:00
- System: Windows-11-10.0.26300-SP0
- Tools: rustc 1.100.1 (20ddd0171 2026-11-25); cargo 1.100.1 (3acc79c0c 2026-11-05); Python 3.15.2
- Commit: ec4e945d71dec450b64015484bfc0b19b1f5e0e4 (branch main)
- Compared against: phase-02-approved
- **Lock code: 379150d4eb76** (must equal the code you wrote down)
- Code saved by the outside copy: 379150d4eb76 (matches)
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
| `cargo fmt --all --check` | 0 | 0.9 | - | - | - | - |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | 0.3 | - | - | - | - |
| `cargo test --workspace --locked --no-fail-fast` | 0 | 87.0 | 214 | 0 | 0 | 0 |
| `cargo test -p phys_acceptance --locked --no-fail-fast` | 0 | 79.4 | 31 | 0 | 0 | 0 |
| `cargo test -p phys_acceptance --release --locked --no-fail-fast` | 0 | 12.8 | 31 | 0 | 0 | 0 |

- Locked acceptance tests: 31
- New acceptance tests not yet locked: none
- Locked files modified: none
- Locked files deleted: none
- New protected files: none
- Forbidden crates: none
- Core crate rule problems: none

Code markers (a text scan: it can miss things and can flag harmless lines):

```
none
```

## 5. What changed

Uncommitted:
```
(clean)
```

Diff summary against the comparison point:
```
 .github/workflows/ci.yml                         |   126 +-
 Cargo.lock                                       |    20 +
 Cargo.toml                                       |     4 +
 README.md                                        |   135 +-
 acceptance/tests/p03_alloc.rs                    |   337 +
 acceptance/tests/p03_determinism.rs              |   840 ++
 acceptance/tests/p03_mass.rs                     |   491 +
 acceptance/tests/p03_math.rs                     |   897 ++
 acceptance/tests/p03_motion.rs                   |  2568 ++++
 acceptance/tests/p03_state.rs                    |  2541 ++++
 acceptance/tests/support/p03.rs                  |    50 +
 acceptance/tests/support/p03_det_inputs.rs       |   750 +
 acceptance/tests/support/p03_host.rs             |   225 +
 acceptance/tests/support/p03_image.rs            |   398 +
 acceptance/tests/support/p03_layout.rs           |   960 ++
 acceptance/tests/support/p03_mass.rs             |   747 +
 acceptance/tests/support/p03_num.rs              |   299 +
 acceptance/tests/support/p03_push.rs             |   650 +
 acceptance/tests/support/p03_rigid.rs            |   653 +
 acceptance/tests/support/p03_rng.rs              |   186 +
 acceptance/tests/support/p03_scenes.rs           |  1361 ++
 acceptance/tests/support/p03_trig.rs             |   371 +
 crates/phys_collision/Cargo.toml                 |     7 +-
 crates/phys_collision/src/exact.rs               |   584 +
 crates/phys_collision/src/hull.rs                |   963 ++
 crates/phys_collision/src/lib.rs                 |    17 +-
 crates/phys_collision/src/shape.rs               |   414 +
 crates/phys_dynamics/Cargo.toml                  |     8 +-
 crates/phys_dynamics/src/body.rs                 |   326 +
 crates/phys_dynamics/src/integrate.rs            |   938 ++
 crates/phys_dynamics/src/lib.rs                  |    22 +-
 crates/phys_dynamics/src/wake.rs                 |   200 +
 crates/phys_math/Cargo.toml                      |     2 +-
 crates/phys_math/src/det.rs                      |   374 +
 crates/phys_math/src/det/exp_ln.rs               |   410 +
 crates/phys_math/src/det/inverse.rs              |   617 +
 crates/phys_math/src/det/rem_pio2.rs             |   416 +
 crates/phys_math/src/det/trig.rs                 |   469 +
 crates/phys_math/src/fnv.rs                      |   107 +
 crates/phys_math/src/lib.rs                      |    17 +-
 crates/phys_math/src/mass.rs                     |  1273 ++
 crates/phys_math/src/types.rs                    |   797 ++
 crates/phys_world/Cargo.toml                     |    11 +-
 crates/phys_world/src/body.rs                    |   335 +
 crates/phys_world/src/config.rs                  |   157 +
 crates/phys_world/src/error.rs                   |   116 +
 crates/phys_world/src/host.rs                    |   149 +
 crates/phys_world/src/lib.rs                     |    34 +-
 crates/phys_world/src/snapshot.rs                |  1748 +++
 crates/phys_world/src/state.rs                   |  1795 +++
 crates/phys_world/src/world.rs                   |  2547 ++++
 docs/DECISIONS.md                                |  1089 ++
 docs/STATUS.md                                   |  1105 +-
 docs/benchmarks/BENCHMARKS.md                    |   209 +-
 docs/benchmarks/README.md                        |     4 +
 docs/benchmarks/raw/p03-2026-12-11-det.csv       |   247 +
 docs/benchmarks/raw/p03-2026-12-11-hash.csv      |    41 +
 docs/benchmarks/raw/p03-2026-12-11-integrate.csv |    35 +
 docs/benchmarks/raw/p03-2026-12-11-products.csv  |   115 +
 docs/benchmarks/raw/p03-2026-12-11-snapshots.csv |   118 +
 docs/benchmarks/raw/p03-2026-12-11-step.csv      |    44 +
 docs/phases/phase-02/P02-run-01-DIFF.md          | 12124 ++++++++++++++++
 docs/phases/phase-02/P02-run-01-REPORT.md        |   897 ++
 docs/phases/phase-02/P02-run-01-evidence.json    |    66 +
 docs/phases/phase-02/P02-run-02-DIFF.md          | 12124 ++++++++++++++++
 docs/phases/phase-02/P02-run-02-REPORT.md        |   893 ++
 docs/phases/phase-02/P02-run-02-evidence.json    |    68 +
 docs/phases/phase-03/NOTES.md                    |   422 +
 docs/phases/phase-03/P03-accept-more.patch       |    99 +
 docs/phases/phase-03/P03-accept.patch            |   175 +
 docs/phases/phase-03/P03-ci.patch                |   190 +
 docs/phases/phase-03/P03-gate-REVIEW.md          |   570 +
 docs/phases/phase-03/P03-run-01-DIFF.md          |  9913 +++++++++++++
 docs/phases/phase-03/P03-run-01-REPORT.md        |  9721 +++++++++++++
 docs/phases/phase-03/P03-run-01-evidence.json    |   656 +
 docs/phases/phase-03/P03-run-02-DIFF.md          | 15266 +++++++++++++++++++++
 docs/phases/phase-03/P03-run-02-REPORT.md        |  2192 +++
 docs/phases/phase-03/P03-run-02-evidence.json    |   678 +
 docs/phases/phase-03/P03-test-REVIEW-2.md        |   571 +
 docs/phases/phase-03/P03-test-REVIEW.md          |   631 +
 docs/phases/phase-03/PLAN.md                     |   905 ++
 docs/research/BRIEF_CHANGES.md                   |   316 +
 docs/spec/ACCEPTANCE.md                          |    85 +-
 docs/spec/ARCHITECTURE.md                        |   127 +-
 docs/spec/DETERMINISM.md                         |   137 +-
 docs/spec/FFI.md                                 |     2 +-
 docs/spec/MATH.md                                |    30 +-
 docs/spec/NETCODE.md                             |    40 +-
 docs/spec/SNAPSHOT.md                            |   234 +
 tools/bench/Cargo.toml                           |    15 +
 tools/bench/src/main.rs                          |  1380 ++
 tools/gate/protected.lock.json                   |    58 +-
 92 files changed, 102799 insertions(+), 255 deletions(-)
```

## 6. Full text of new or changed acceptance tests and specs

None.

### Gate review by a separate session

````markdown
# Phase 3 gate review

- Run type: **gate review** (CLAUDE.md). Date: 2026-12-13.
- Reviewer: Claude Opus 5.5, in a session that did not write this code. The build commits
  of Phase 3 carry `Co-Authored-By: Claude Fable 5.2`. Two commits carry Opus 5.5: they
  are the two test reviews (ba0f362, 3d7b39f), not code. 3165ff2 and 2105d83 are the user's
  (lock, CI patch). This review edited nothing in the project except this file.
- Reviewed: `phase-02-approved..HEAD`.
  - Base `7316e64`, HEAD `f81ee1381f87ebc0905a1ace8a6e06c1ebac0a47`.
  - 25 commits, 90 files, +101,303 / -244 lines. Of these, engine crates and `tools/bench`:
    31 files, +15,731 / -23.
- Read:
  - CLAUDE.md; ROADMAP Phase 3 and "Every gate"; STATUS.md (rules, rows K1 to K21, "For
    the Phase 3 gate review").
  - Phase 3 PLAN.md and NOTES.md. NOTES was read as claims and checked where this review
    says so.
  - DECISIONS D-033 to D-038.
  - MATH, DETERMINISM, SNAPSHOT, ARCHITECTURE and NETCODE: the sections the phase uses.
  - ACCEPTANCE AT-03-01 to AT-03-13; BRIEF sections 6, 8, 9 and 10; README.md;
    BENCHMARKS.md section 7; `P03-accept-more.patch`.
- Engine code read: `det.rs`, parts of `det/trig.rs`, `types.rs`, `integrate.rs`,
  `world.rs`, `state.rs`, `snapshot.rs`, `config.rs`, `host.rs`, `body.rs`, parts of
  `mass.rs`, and the header and filter of `exact.rs`.
- Where experiments ran (nothing was run inside the project except the commands of section
  2 and one `cargo test` quoted in section 6):
  - **Mutation trials:** in a `git clone` of HEAD in the session's scratch folder (the
    order's own command). Below, `<clone>` stands for it.
  - **Probes:** in a separate crate in the scratch folder (`review_probe`). It names
    `crates/phys_world` and `crates/phys_math` as path dependencies, read only, and builds
    into its own `target` folder.
  - After all runs the project's `git status --porcelain` printed 0 lines.
  - The scripts and the probe are in the scratch folder and are not committed.

**Result in short: PASS.**

- No blocker.
- Three major findings:
  1. a README sentence claims more than its test shows (M1);
  2. D-038 l, assets at a restore (M2);
  3. D-038 b, a shapeless dynamic body (M3).
- Ten minor findings (section 7).
- Of 26 deliberate bugs:
  - 21 fail a locked test;
  - 1 fails the lint;
  - 1 cannot be seen through the public calls (a unit test catches it);
  - 3 pass every locked test and fail the crates' own unit tests (section 4).
- G3.1 to G3.7 are met for Windows, Linux and macOS. wasm32 is not run anywhere.

## 1. Gate check

```
$ python tools/gate/gate.py check --phase 3 --type gate
  running format: cargo fmt --all --check
  running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
  running workspace-tests: cargo test --workspace --locked --no-fail-fast
  running acceptance-debug: cargo test -p phys_acceptance --locked --no-fail-fast
  running acceptance-release: cargo test -p phys_acceptance --release --locked --no-fail-fast
  running core-metadata: cargo metadata --format-version 1 --no-deps

VERDICT: GREEN
  [warn] No gate review file yet. Criterion E9 is not met.
Lock code: c6ca78bcc4cf
exit code: 0
```

- The one warning is this file, which did not exist yet.
- The lock code is the one the build run printed at its end (NOTES.md, line 7). Whether it
  is the code of the user's lock only the user can say: the order gave no code to compare
  with.

## 2. The commands

In the project, at HEAD f81ee13, working tree clean:

| Command | Exit | Result |
|---|---|---|
| `cargo test --workspace --locked` | 0 | Acceptance: 31 passed. By file: `p03_alloc` 1, `p03_determinism` 1, `p03_mass` 4, `p03_math` 5, `p03_motion` 13, `p03_state` 7. Unit tests: `phys_bench` 8, `phys_collision` 22, `phys_dynamics` 26, `phys_math` 55, `phys_world` 65. |
| `cargo test --workspace --locked --release` | 0 | The same counts, all passed. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | No warning. |
| `cargo fmt --all --check` | 0 | No output. |

Debug wall times of the acceptance binaries:

| Binary | Seconds |
|---|---|
| `p03_alloc` | 3.96 |
| `p03_determinism` | 26.52 |
| `p03_mass` | 24.98 |
| `p03_math` | 3.97 |
| `p03_motion` | 7.02 |
| `p03_state` | 17.88 |

## 3. The diff against CLAUDE.md and BRIEF section 10

| Rule | What I did | Result |
|---|---|---|
| No code that depends on test values, seeds, scenes or body counts (Never 6) | Grep of the core crates for the seeds (`0x35eed`), the test names and constants from the support files; reading of `world.rs`, `state.rs`, `integrate.rs` | Nothing found. No D-038 point is needed to pass a test, except D-038 m's "mass not checked against the shapes". That one is demanded by ACCEPTANCE AT-03-08 itself: only "a changed link, count, asset reference or type bit may be refused by the loader". |
| No hidden state outside the snapshot | Listed the fields of `World` and compared them with the `record!` rows of `snapshot.rs` | One list of rows makes the image, the hash and the rollback bytes. Not in it, each for a stated reason: `substep` and `retired_slots` are derived and computed again on restore (D-038 p); `poisoned` cannot be saved (save and hash refuse) and restore clears it; `capacities` is storage size, given again to `read_image`. `FixedStep` is host-side, outside `World`. The probe `history` agrees (section 5). One gap: assets registered after a save (finding M2). |
| No allocation in `step()` (Never 11) | Read `World::step`; mutation M07 | No allocation in the code. AT-03-10 counts from the first step and catches one `Vec::with_capacity` per tick: `left: [[10, 10, 0], [1000, 1000, 0]]`. |
| `det::` functions computed, not `std` calls | Read `det.rs` and `det/trig.rs`; exhaustive sweep (section 5); mutation M06 | Real msun kernels with `+ - * /`, polynomials in `f64`. A `std` call passes all 31 tests (row K20, as stated); the lint refuses it (M06). |
| The `sqrt` NaN guard on the bits | Read `det.rs`; mutations M09, M10 | Correct: `bits > INFINITY_BITS && bits != SIGN_BIT` returns `0x7FC00000`, else `x.sqrt()`. **Written as a float test, the guard works in debug (31 pass) and is removed by the optimizer in release.** There AT-03-09 sees `sqrt[NaN] (argument bits 0xffc00000) returned NaN with the bits 0xffc00000` (M10). This is the reason `det.rs` line 132 gives for the bits form, and the reason the test must run in both modes. |
| `f64` sums of products | Read `types.rs`; mutations M08, M08b | `dot`, `cross`, `length`, `Quat * Quat`, `Mat3` products sum in `f64` and round once. The locked test cannot tell an `f32` dot product from this; a unit test can (finding m2). |
| Scalar inertia, gyroscopic behaviour (Never 3) | Read `integrate.rs`, `mass.rs`; mutations M19, M23; probe `spin` | Full tensor in its principal frame; free rotation by the rational turn of MATH 3.3. Wrong frames or swapped moments fail up to 10 tests. |
| Hidden damping, clamps, snapping (Never 2) | Read `integrate.rs`, `body.rs` | Damping is `v / (1 + h c)` with `c` set by the user. The default is 0 for both (`body.rs` lines 103 and 104). Quaternions are normalised in the turn (NOTES deviation 5): a rounding repair, not a physics fix. |
| Ordering, no HashMap, no clock, no unseeded randomness (Never 10) | Grep of the core crates for `HashMap`, `HashSet`, `Instant`, `SystemTime`, `thread_local`, `static mut`, `env::var`, `println`, `debug_assertions` | None. Free lists are stacks (`pop`), as ARCHITECTURE 3 says. No locked test pins that; a unit test does (finding m3). |
| Different code under test (Never 8, 15) | Grep for `cfg(test)` | Only on unit-test modules, plus one helper method outside them (finding m6). The acceptance tests link the same crates as `tools/bench`. |
| Stubs, `todo!`, `unimplemented!` (Never 7) | Grep of `crates/` | None. Two `panic!` calls, both inside unit tests. |
| Outside libraries (Never 16) | `[dependencies]` of every core crate and `tools/bench` | Engine crates only. |
| Each algorithm names its source | Grep of the crates' comments | Catto (integrator), FreeBSD msun c8341e61 (`det`), Eberly (polyhedral mass), Jacobi / Golub and Van Loan (eigen), Shewchuk (the idea of the filter), de Berg et al. (incremental hull), Fowler, Noll and Vo (FNV-1a). |
| `sqrt` outside `det::` | Grep for `.sqrt()` | `f64::sqrt` is called directly in `integrate.rs`, `wake.rs`, `mass.rs`, `types.rs`, `hull.rs` and `world.rs`, always on a sum of squares. DETERMINISM 4: "`sqrt` is the language's (correctly rounded)". Only a NaN argument could give other NaN bits, and a NaN in the state poisons the world before any hash. Not a finding. |
| Never 13: architecture changes recorded | D-038 | Recorded, not approved (section 6). |
| Never 18: public text claims only what a test shows | README.md | One sentence claims more than its test (finding M1). Kinematic motion is listed next to tests that do not show it (finding m1). |

## 4. Mutation trials (PLAN section 6, B11)

### 4.1 How

- `mutate.py` in the scratch folder, run on each trial in turn:
  1. reset `crates/` in `<clone>` (`git checkout -- crates`, then check that
     `git status --porcelain` is empty);
  2. apply exact text replacements, each of which must match once;
  3. run `cargo test -p phys_acceptance --locked --no-fail-fast --release`;
  4. read the `test ... FAILED` lines.
- For M06 it also ran `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- M00 is the unchanged clone: 31 passed.
- Every trial below ran in release. The survivors and M10 ran again in debug, and against
  the crates' own unit tests (section 4.3).
- The order's list maps to the trials like this:
  - wrong sign in the integrator: M01, M02, M02b;
  - skipped field: M03a, M03b;
  - dropped pending force: M04;
  - wake rule: M05;
  - std call in `det::`: M06;
  - allocation in step: M07;
  - `f32` product sums: M08, M08b;
  - wrong NaN bits: M09.
- PLAN's own four are M01, M03a/M03b, M06 and M11.
- **A skipped field in the hash alone cannot be made.** One writer feeds the image, the
  hash and the rollback bytes. M03a and M03b instead write a constant in that one writer,
  which is PLAN's "write a constant for one image field".

### 4.2 Results (release, the 31 locked tests)

| ID | The bug | Locked tests that fail | First failure message |
|---|---|---|---|
| M01 | Drift with the old velocity (explicit Euler; PLAN's swap of the two updates) | `at_03_01_free_fall_matches_the_integrator`, `at_03_09_same_hashes_run_against_run` | `tick 1: y = -9.625245094299316, formula -9.626548248943909, off by 1.303154644592297e-3 m, bound 4.772345225223518e-6 m` |
| M02 | Wrong sign of the momentum turn in free rotation | `at_03_05_free_rotation_keeps_energy_and_momentum`, `at_03_11_force_at_a_point_and_torque_turn_the_body`, `at_03_09` | |
| M02b | Wrong sign of the lever arm of a force at a point | `at_03_11_force_at_a_point_and_torque_turn_the_body` | |
| M03a | `user_tag` written as 0 by the state writer | `at_03_08_hash_covers_every_field_of_the_schema`, `at_03_08_image_layout_matches_snapshot_md`, `at_03_08_rollback_with_pending_forces_replays_bit_for_bit`, `at_03_12_non_finite_state_poisons_the_world` | |
| M03b | `angular_damping` written as 0 by the state writer | the three `at_03_08` above, `at_03_08_replay_after_restore_gives_the_same_hashes`, `at_03_09` | |
| M04 | Restore and loader drop the pending force | `at_03_08_rollback_with_pending_forces_replays_bit_for_bit`, `at_03_08_hash_covers_every_field_of_the_schema` | `after the restore (Rollback) the image of the world is not the saved image`; `no change of bodies.force was accepted by the loader in any of the worlds` |
| M05 | Wake rule removed: a push leaves a sleeping body asleep | `at_03_11_force_torque_and_impulse_wake_a_sleeping_body` | `the command did not clear the sleep flag at once` |
| M06 | `det::sin` calls `f32::sin` for finite inputs | **none of the 31 tests** (row K20, as NOTES says). Caught by the lint: clippy exit 101 | `error: use of a disallowed method 'f32::sin'` |
| M07 | A `Vec::with_capacity` in `step` every tick | `at_03_10_no_heap_allocation_in_step` | `left: [[10, 10, 0], [1000, 1000, 0]]` |
| M08 | `Quat * Quat` summed in `f32` | `at_03_03_quaternion_and_matrix_helpers` | |
| **M08b** | **`Vec3::dot` summed in `f32`** | **none** | (finding m2) |
| M09 | Outside NaN `0xFFC00000` instead of `0x7FC00000` | `at_03_09` | `sin[NaN] (argument bits 0x7fc00000) returned NaN with the bits 0xffc00000` |
| M10 | `sqrt` guard written as `x.is_nan() \|\| x < 0.0` | `at_03_09` (release only, see 4.3) | `sqrt[NaN] (argument bits 0xffc00000) returned NaN with the bits 0xffc00000` |
| M11 | `set_gravity_scale` without its finite check | `at_03_12_bad_numbers_are_refused` | `set_gravity_scale with the scale = NaN: not refused as an invalid argument` |
| M12 | Restore and loader do not bring back gravity | none: **cannot be seen through the public calls** (below) | |
| **M13** | **Body free list first-in first-out instead of a stack** | **none** | (finding m3) |
| M14 | Linear damping as `v (1 - h c)` instead of `v / (1 + h c)` | `at_03_13_damping_is_what_the_document_says` | |
| M15 | Force and torque cleared only on simulated bodies | `at_03_11_force_and_torque_do_not_outlive_their_tick` | |
| **M16** | **Kinematic bodies get gravity and damping** | **none** | (finding m1) |
| M17 | The step's finite check removed (no poison) | `at_03_12_non_finite_state_poisons_the_world` | |
| M18 | Impulse at the centre only (no `r x P`) | `at_03_11_forces_and_impulses`, `at_03_11_force_torque_and_impulse_wake_a_sleeping_body`, `at_03_02_a_part_attached_or_removed_keeps_the_motion` | |
| M19 | Inverse inertia applied in world axes | the three above and `at_03_11_force_at_a_point_and_torque_turn_the_body` | |
| M20 | `FixedStep` runs every owed tick (no limit) | `at_03_07_fixed_step_accumulator` | |
| M21 | `WakeMode::Auto` never wakes | `at_03_11_set_body_state_wakes_as_its_mode_says` | |
| M22 | Restore and loader keep the current tick | `at_03_09`, three `at_03_08` tests | |
| M23 | Box: first two moments swapped | 10 tests in `p03_mass`, `p03_motion` and `p03_determinism` | |

**Why M12 cannot be seen through the public calls.**

- Phase 3 has no call that changes the world's gravity (grep for `pub fn set_gravity`: only
  `set_gravity_scale`, which is per body).
- `read_image` builds its world with `World::new` and the image's own gravity before `fill`
  (`state.rs` lines 719 to 730).
- So no world reached through public calls meets another gravity at a restore or a load. A
  unit test, which can reach inside, catches it (4.3).

### 4.3 Survivors in debug, and against the crates' own unit tests

The two commands, in `<clone>`:

- Debug: `cargo test -p phys_acceptance --locked --no-fail-fast`.
- Unit tests (release, not locked):
  `cargo test --workspace --exclude phys_acceptance --locked --no-fail-fast --release`.
  M00 passes all 176 of them.

| ID | Debug, 31 locked tests | Crates' unit tests that fail |
|---|---|---|
| M06 | 31 pass; clippy exit 101 | not run (the lint catches it) |
| M08b | 31 pass | `phys_math` `types::tests::dot_cross_and_length_agree_with_exact_small_integers` |
| M10 | **31 pass** | not run |
| M12 | 31 pass | `phys_world` `state::tests::a_restore_brings_back_the_settings_too` |
| M13 | 31 pass | `phys_world` `world::tests::handles_carry_a_generation_and_free_slots_are_used_last_freed_first` |
| M16 | 31 pass | `phys_dynamics` `integrate::tests::a_kinematic_body_moves_at_the_velocity_it_has`; `phys_world` `world::tests::a_step_is_semi_implicit_free_fall_for_what_is_simulated` |

- **Every deliberate bug fails some test, or the lint.**
- **M10 is caught only in release.** The gate and CI run the locked tests in both modes, so
  it is caught. It shows why the guard is written on the bits.
- **M08b, M13 and M16 are caught only by unit tests.** Those are not locked, so a later run
  may change them without the guard noticing. Findings m1 to m3.

## 5. Probes at values no locked test uses (BRIEF section 9)

The probe is `review_probe <name>`, release build unless said otherwise.

| Probe | What it does | Output (copied) | Reading |
|---|---|---|---|
| `det`, `detbig` | Every finite `f32` input of `sin`, `cos`, `tan` (4,278,190,080 each, in two sweeps split at 1e5), `atan`, and the whole domain of `asin`, `acos`, `exp`, `ln`, `sqrt`, against the platform's `f64` functions (Windows UCRT) rounded to `f32`; `atan2` on 1e8 random pairs; `sin_cos` on 5e7 random bit patterns | `sin worst=0.501 ulp ... over1=0 over2=0`; `cos 0.501`; `tan 0.800`; `asin 0.672`; `acos 0.895`; `atan 0.852`; `exp 0.910`; `ln 0.888`; `sqrt 0.500`; above 1e5: `sin 0.501`, `cos 0.501`, `tan 0.800`, `over1=0 over2=0`; `atan2 worst=1.479 ulp ... over2=0`; `sin_cos: 0 differ from (sin, cos)` | No input above 1 ulp except `atan2` (1.48, below its 2). The large-argument reduction ran on every finite `f32` above 1e5 with no panic (index checks stay in release builds). That settles NOTES' first "least sure" item for every `f32` input on this platform. |
| `fall` | 60 bodies: ticks of 50, 90, 144, 30 and 1000 Hz; 3, 5, 7 and 16 substeps; gravity (0, -3.71, 0), (1.5, -9.81, -0.7) and (0, 24.79, 0); gravity scale -2 to 2; 157 ticks. Compared with the documented formula in `f64` with the documented roundings (`v = f32(v + h g s)`, `x = f32(x + h v)`) | `cases whose position and velocity equal, bit for bit, the documented formula with its roundings: 60/60` | Semi-implicit Euler exactly, also at substep counts, tick rates, gravity directions and scales outside AT-03-01. |
| `mass` | Box 0.02 x 6 x 0.4 m at 7,800 kg/m3; capsule of half height 0 against a sphere; capsule of half height 5 and radius 0.05; hull of a turned 0.6 x 2.2 x 4.6 box plus 200 inside points; two spheres 3 m apart | `worst relative error over the five = 2.39e-7`; `centre of the two spheres: got 2.7578814, want x = 2.757881` | Within `f32` rounding of the closed forms. |
| `spin` | Free rotation with no torque, 3,000 ticks: a plate of moments near 1:10:100, a near-symmetric body, a needle; 30 Hz x 1, 240 Hz x 8, 60 Hz x 3 | worst `max \|dL\|/\|L\| = 9.88e-6`, worst `max \|dE\|/E = 2.30e-4` (near-symmetric, 30 Hz x 1) | Inside AT-03-05's 0.1% and 0.5%, with inertia ratios and a tick rate outside its ranges. |
| `kinematic` | A kinematic body at 100 Hz x 3 with gravity (0, -9.81, 0), linear damping 5 and velocity (1, 2, -3), for 1 s | `position (0.99999917, 1.9999983, -2.9999976) ... velocity (1.0, 2.0, -3.0)` | Correct: no gravity, no damping. No locked test checks this (M16, finding m1). |
| `history` | 315 bodies (bodies made and destroyed along the way), save at tick 500, 400 ticks after, by rollback and by image | `rollback: hash at restore equal: true; 400 replayed ticks with equal hashes: 400/400`; `image: hash at load equal: true; 400/400` | E4 holds over a longer history than AT-03-08. |
| `fuzz` | 60,000 images of 2,316 bytes with random damage, loaded; release and debug (overflow checks on) | `0 panics, 49245 refused, 10755 loaded, 66 loaded but wrote back other bytes`; the 66 differ only at offsets 16 to 19 | Offsets 16 to 19 are the engine version (SNAPSHOT 2, the frame, line 33), which the writer writes as its own. No panic in either build. |
| `assets` | D-038 l: save, register asset 2, restore; then step 10 ticks next to a peer that never registered asset 2 | `hash at save 0xdf2b7c7ae437dce3, after registering asset 2 and restoring 0x360e01fc61bdbe6c: equal = false`; `after 10 ticks, same body state: true; same state hash: false` | Finding M2. |
| `shapeless` | D-038 b: a dynamic body with no shape; force, impulse and torque | `force Ok(()), impulse Ok(()), torque Ok(()); after one tick v = (0, -0.16350001, 0), w = (0, 0, 0); mass properties ... mass: 0.0` | Finding M3. |
| `poison` | D-038 j | `step -> Err(NonFinite)`; `destroy_body -> Err(WorldPoisoned); body_state(other) -> ok true; state_hash -> Err(WorldPoisoned); write_image -> Err(WorldPoisoned)` | As D-038 j says. |
| `fixedstep` | 2,000 random hosts x 500 frames, frame times from tiny to huge | `0 violations of 'run <= limit' or 'run + dropped = whole ticks owed'` | |
| `wake` | D-038 h: `WakeMode::Auto` on a sleeping body | `dx = 0.0019 m -> asleep = true`; `0.0021 -> false`; `dv = 0.049 m/s -> true`; `0.051 -> false` | The thresholds are where D-038 h puts them. |
| `dot` | `Vec3::dot` with cancellation, built by hand: a = (32768.004, 2^-18, 32768), b = (32768.004, 2^-18, -32768.008) | `engine Vec3::dot = 1.5258789e-5 (bits 0x37800000); exact = 1.5258804e-5 (bits 0x37800008); error = 8.0 ulp of the exact value; largest term 2^30` | Finding M1. |

## 6. D-038 and the other choices of the build run

For each point:

- **Spec:** whether it contradicts a spec.
- **Test:** whether it makes a locked test easier.
- **Unity:** whether it would surprise a Unity developer.

Facts about Unity are from memory and **UNVERIFIED**: I opened no Unity source or manual in
this run.

| Point | Spec | Test | Unity | Recommend |
|---|---|---|---|---|
| a) Defaults: capacities 8,192 / 16,384 / 1,024; friction 0.6 / 0.6, restitution 0; default shape a sphere of radius 0.5 at 1,000 kg/m3; versions 1 | No document gives numbers. | No. | The default sphere weighs 523.6 kg; Unity's default Rigidbody mass is 1 kg. Friction 0.6 / 0.6 and bounciness 0 match Unity's default material. | **Accept.** Say the default mass in the binding's documents when there is a binding. |
| b) A dynamic body with no shape has no mass: it falls, and a push returns `Ok` and does nothing | MATH 2.4 gives inverse mass 0 to static and kinematic bodies only. A dynamic body with inverse mass 0 is a behaviour no document names. | No locked test makes a dynamic body without a shape and pushes it (grep). | Yes. The user's own remark: a Rigidbody with no collider responds to forces with its set mass. | **Change** (finding M3). |
| c) A static body has no velocity; the loader refuses one that has | No. | No. | No: a Unity static collider has no Rigidbody. | **Accept.** Make the loader treat force and torque the same way (finding m7). |
| d) Every command all or nothing; a non-finite result is `InvalidArgument` | No. ARCHITECTURE 6 asks the setters to validate. | No. It refuses more than AT-03-12 asks. | No. | **Accept.** |
| e) `CapacityExceeded.needed` | No. | No. | No. | **Accept.** |
| f) An unregistered hull in `create_shape` is `InvalidArgument` | No rule. The loader and the restore say `AssetMissing` for the same fact. | No test reads it (grep). | Slightly: two errors for one cause. | **Change** to `AssetMissing`; small. Accepting it is also fine. |
| g) A shape that would leave a dynamic body without usable inertia is refused, also in `destroy_shape` | No. It serves Never 3. | No. | A refused `destroy_shape` is unusual: Unity lets any collider be removed. Rare in practice. | **Accept.** |
| h) `WakeMode::Auto` wakes on more than 2 mm or 0.05 m/s | MATH 12 names the mode, not the thresholds. | No. M21 ("never wakes") fails a locked test, so the rule is tested. | Possibly: setting a Rigidbody's position wakes it in Unity. Here a move of 1.9 mm leaves the body asleep (probe `wake`). | **Accept** until Phase 9 sets the sleep rules, as D-038 says. |
| i) The tick counter does not wrap | No. | No. | No. | **Accept.** |
| j) A poisoned world refuses `write_image`, `save_rollback`, `state_hash`, `register_hull`, every setter, create and destroy | ARCHITECTURE 7 excepts "read-only state copies". That can be read to include `write_image` and `save_rollback`. | No. | A developer who wants to save a poisoned world for a bug report cannot. | **Accept the rule, and write the exact list into ARCHITECTURE 7** (finding m9). |
| k) Rollback snapshot is sections 2 to 10 as bytes from the one writer; restore brings back tick length, substeps and gravity | Matches PLAN C8. | No: M03a, M03b, M04 and M22 fail locked tests. | No. | **Accept.** |
| l) Assets at a restore: a prefix rule; later assets stay | NETCODE 2 says later assets stay. AT-03-08 says "restore must give the same bits, or replay diverges", and NETCODE 3 puts the asset rows in the hash. The two cannot both hold once an asset is registered after a save. | AT-03-08 registers no asset after a save, so it never meets the case. | Yes: a false desync between peers (probe `assets`). | **Change, the user's decision** (finding M2). |
| m) What the loader checks | The mass is not checked against the shapes. That follows ACCEPTANCE AT-03-08: only links, counts, asset references and type bits may be refused. A force on a non-dynamic body is accepted while c refuses a static body's velocity. | The mass point is what the locked text asks, not a fit to the test. | No. | **Accept.** Make c and m agree (finding m7). |
| n) The asset list grows when assets are registered | Contradicts the letter of PLAN C9 and ARCHITECTURE 4.1 ("sized once"). | No. `register_hull` is not in `step`, and AT-03-10 counts the step only. | No. | **Accept, and change ARCHITECTURE 4.1** (finding m8). |
| o) A pending force keeps the torque computed at the call when the centre of mass moves in the same tick | Agrees with `P03-accept-more.patch`: "`r` from the centre of mass to the point at the time of the call". | No. | No. Unity's `AddForceAtPosition` also takes the arm at the call. | **Accept.** |
| p) `retired_slots` is derived, not in the image | No. It is computed again from the generations, which are in the image. | No. | No. | **Accept.** |
| q) Crates | Approved by the user. | | | (approved) |
| r) `RollbackSnapshot::size_bytes()` | A public call that is not in the plan. It reads a length. | No. | No. | **Accept.** |
| s) `tools/bench` also depends on `phys_math` and `phys_dynamics` | PLAN 5 says "`phys_world` only". | No. Never 8 holds: the same engine crates. | No. | **Accept.** Change PLAN's wording in a later plan. |

**The other choices in NOTES "Deviations":**

- **2. Phase 3 in its own README section.** Accept. README's own rule says "What exists today"
  lists only work that passed a gate.
- **5. Normalising quaternions.** `Quat::rotate` and `to_mat3` divide by `|q|^2`, and
  `Quat::turned` normalises.
  - Accept: a rounding repair inside the formulas for a unit quaternion.
  - MATH 3.3 should say that the stored turn is normalised. Today only the code and NOTES
    say it.
- **6. `Cargo.lock` edited by hand.** Accept.
  - Every `--locked` command in sections 1 and 2 passed.
  - The tree stayed clean after them.
  - So cargo agrees with the file.
- **7. Steps 8 to 11 in two commits.** Process only. Accept.
- **9. Unit tests in the core crates use no `std` math.** Accept. It is the lint's rule.

**`P03-accept-more.patch` (BC-46 to BC-48): recommend applying it.** It writes into
ACCEPTANCE what the locked tests already check, and the numbers match what the tests
print. Commands and output:

```
$ cargo test -p phys_acceptance --release --locked --test p03_motion -- --nocapture --test-threads 1 \
    at_03_11_force_at_a_point_and_torque_turn_the_body at_03_02_a_part_attached_or_removed_keeps_the_motion
AT-03-02 part attached or removed: seed 0x35eed00000003, 100 bodies; reference model: velocity within 0.93 ulp of the largest term (allowed 8), origin within 1.00 ulp (allowed 3)
AT-03-11 turning: seed 0x35eed00000002, 100 bodies with 4 turns each; reference model: worst error 1.49, 2.24, 2.68, 4.68 ulp of the largest term at 1, 2, 4, 8 substeps (allowed 13, 18, 28, 48)
AT-03-11 turning: seed 0x35eed00000002, engine: worst error [3.06, 1.05] ulp of the largest term at substeps [None, Some(1)] (default 4)
test result: ok. 2 passed; 0 failed
```

- "8 ulp of the largest term and 5 more for each substep" gives 13, 18, 28 and 48. The
  part limits are 8 and 3.
- The warm-up ticks are counted in AT-03-10: M07's message counts "the first 10 ticks of the
  world and ... the 1000 after them".

## 7. Findings

### Blocker

None.

### Major

**M1. README claims "within 4 units in the last place of the exact value"; its test measures
4 ulp of the largest term of the sum.**

- README.md lines 25 to 27: "Results stay within 4 units in the last place of the exact
  value, 8 for rotating a vector (`at_03_03_quaternion_and_matrix_helpers`)".
- The test's limit is `PRODUCT_ULP = 4.0`, described as "4 ulp of the largest term of the
  sum" (`p03_math.rs` lines 46 to 52).
- With cancellation the two differ by any factor. Probe `dot`:
  - inputs a = (32768.004, 2^-18, 32768), b = (32768.004, 2^-18, -32768.008);
  - the engine gives `0x37800000`; the exact value is `0x37800008`;
  - so the engine is **8 ulp from the exact value**;
  - the largest term is 2^30, so this is far inside the test's limit.
- The engine does what D-033 point 10 says (sum in `f64`, round once). Only the README
  sentence is wrong.
- This breaks CLAUDE.md Never 18 and leaves E8 unmet as written.
- Fix: "within 4 units in the last place of the largest term of each sum (8 for rotating a
  vector)". It is a sentence in a fix run, or at approval when the section moves up.

**M2. D-038 l: after a restore with an asset registered since the save, the state hash is
not the saved one, and two peers with the same bodies report different hashes.**

- Probe `assets`:
  - hash at the save `0xdf2b7c7ae437dce3`; after registering asset 2 and restoring
    `0x360e01fc61bdbe6c`;
  - after 10 more ticks next to a peer that never registered asset 2: same body state, other
    state hash.
- The engine follows NETCODE 2 ("assets registered after the save stay registered"). That
  sentence cannot hold together with AT-03-08's "restore must give the same bits" and
  NETCODE 3's asset rows in the hash.
- In a game: a peer that registers an asset on a mispredicted input, then rolls back, is
  reported as desynced by the hash, though its bodies are right.
- It is a spec conflict, not a code defect. The asset rows are part of the image format
  (SNAPSHOT 4), so it is cheaper to settle before Phase 13 builds on it.
- Options for the user:
  1. Leave the asset table out of the state hash and the rollback state. Hash only the
     shapes' asset references (ID and content hash).
  2. Drop at a restore the assets registered after the save, when no shape uses them. This
     changes NETCODE 2.
  3. Require all assets to be registered before the first save, and refuse
     `register_hull` after it.
- I would take 1.

**M3. D-038 b: a dynamic body with no shape takes no force, torque or impulse, and says
`Ok`.**

- Probe `shapeless`:
  - all three calls return `Ok(())`;
  - after one tick `v = (0, -0.1635, 0)`: gravity acts;
  - angular velocity 0; mass 0.
- The user has flagged it (D-038, approval line). Three reasons to change it now:
  1. Unity developers often add the Rigidbody before the colliders, or use one with no
     collider as a joint anchor (Phase 12).
  2. A push that does nothing and reports success is close to Never 17. That rule names full
     buffers, not this, so it is not a breach of its letter.
  3. An explicit mass is new state in the image and the hash. SNAPSHOT 4 is easier to change
     before the C ABI freezes it.
- Recommend, the user's decision:
  1. an optional explicit mass and inertia on `BodyDesc` (Unity's `mass` with automatic
     centre and tensor, or set ones);
  2. until then, return an error such as `InvalidArgument` for a push on a dynamic body with
     no mass, instead of `Ok`.

### Minor

**m1. No locked test checks how a kinematic body moves.**

- M16 gives kinematic bodies gravity and damping, and all 31 locked tests pass, in debug and
  release.
- Two unit tests catch it, but they are not locked:
  - `phys_dynamics` `integrate::tests::a_kinematic_body_moves_at_the_velocity_it_has`;
  - `phys_world` `world::tests::a_step_is_semi_implicit_free_fall_for_what_is_simulated`.
- The engine is right today: probe `kinematic`.
- README line 39 lists "static, kinematic and dynamic bodies under gravity, forces, torques,
  impulses and damping", and names only tests about dynamic bodies.
- A kinematic body is how a Unity developer makes a moving platform. AT-08-16 locks "the
  kinematic body is at `x0 + v t`" only from Phase 8.
- Fix:
  - README should name the unit test for kinematic motion;
  - the user may add a kinematic case to AT-03-01 or AT-03-11 now: `x0 + v t` within
    AT-03-01's bound, the velocity unchanged, with gravity and damping set.

**m2. The `f64` sum rule of `Vec3::dot` is not pinned by a locked test.**

- M08b (`dot` summed in `f32`) passes all 31 tests in both modes.
- An `f32` sum stays within "4 ulp of the largest term". On the probe's input it gives 0.0
  against 2^-16 + 2^-36, still far inside the limit.
- So the locked test cannot tell the rule D-033 point 10 states from the plain formula. M08
  (`Quat * Quat`) is caught.
- The unit test `types::tests::dot_cross_and_length_agree_with_exact_small_integers` catches
  it.
- Fix, the user's: a locked case with cancellation, judged in ulp of the exact value, for the
  helpers that promise "rounded once".

**m3. ARCHITECTURE 3's stack order of the free lists ("last in, first out") is not pinned by
a locked test.**

- M13 (first-in first-out) passes all 31 in both modes.
- The unit test
  `world::tests::handles_carry_a_generation_and_free_slots_are_used_last_freed_first`
  catches it.
- Peers running the same code still agree, so it does not break determinism. It does change
  which slot a new body gets, which the spec fixes.

**m4. The CI run of HEAD is red, and STATUS and NOTES do not say so.**

- Run 48839682033 on f81ee13: `checks (macos-latest) | cancelled`, and so
  `state hashes equal on every platform | failure`, because the macOS hash files are missing.
  Windows and Linux passed.
- `git diff --stat 34447c1..HEAD` touches only README.md, `docs/STATUS.md` and NOTES.md, so
  the engine code at HEAD is the code of the green run 48838042546.
- The user reruns the cancelled job (D-033 point 13). NOTES' line "No job was cancelled"
  speaks of the earlier run, and is true of it.

**m5. STATUS "What is yours to do now", item 3, says to apply `P03-accept.patch` at
approval. It is already applied.**

- The patch's "after" sha256 (`0da9e6c6...`) is the hash of the locked ACCEPTANCE.md in
  `protected.lock.json`.
- So the user applied it in 3165ff2. Applying it again would fail or confuse.
- The item should go. `P03-accept-more.patch` is the one still open.

**m6. One `#[cfg(test)]` item outside a unit-test module.**

- `crates/phys_world/src/snapshot.rs` line 197: `fn left()` on `Reader`.
- ACCEPTANCE section 7 says: "no `cfg(test)` in core crates outside unit-test modules".
- It changes no behaviour: it is a helper that the unit tests use. It should move into the
  test module.

**m7. The loader is not consistent about state that a non-dynamic body cannot use.**

- It refuses a static body with a velocity (D-038 c).
- It accepts a force or a torque on a static or kinematic body (D-038 m, "Not checked").
  Such a force does nothing and is cleared at the next step (M15's test shows the clearing),
  but it is in the hash at load.
- Pick one rule for both. Both choices pass AT-03-08: it asks only that some change of each
  field is accepted somewhere.

**m8. D-038 n departs from ARCHITECTURE 4.1 and PLAN C9.** The asset list is not sized in
`World::new`. Harmless for `step`. The document should say what the code does.

**m9. D-038 j reads ARCHITECTURE 7 narrowly.** ARCHITECTURE 7 should list what a poisoned
world still answers, as D-038 j does, so the next phase does not read it the other way.

**m10. `World::new` with very large capacities ends the process if memory runs out, instead
of returning an error.**

- `Vec::with_capacity` aborts when the memory cannot be had.
- The format allows capacities whose arrays take gigabytes. In a Unity host that is a crash
  of the game, not an error code.
- `try_reserve` would give an error. Before the C ABI phase.
- **NOT RUN:** INFERENCE from reading `World::new`. I did not allocate gigabytes to show it.

### Checked, not findings

- **NOTES' "least sure" items.**
  - Item 1 (the bounds of `rem_pio2`): settled by the exhaustive sweep for every `f32` input
    on this platform (section 5).
  - Item 2 (the hull filter): I followed the derivation in `exact.rs`.
    - The depth is eight roundings per term, and the computed permanent is at least
      `(1 - u)^8` of the true one.
    - That gives under `9 u`, and the code uses `16 u`.
    - No underflow or overflow is possible for differences of `f32`.
    - I agree with it. INFERENCE: I did not test it with adversarial points.
  - Item 5 (FNV-1a vectors): `fnv1a("a") = 0xaf63dc4c8601ec8c` and
    `fnv1a("foobar") = 0x85944171f73967e8` agree with my memory of the published list.
    UNVERIFIED: I did not open the list. The locked layout test computes the hash with its
    own code.
- **M12** cannot be seen through the public calls today (section 4.2).

## 8. Gate criteria

| Criterion | Status | Evidence |
|---|---|---|
| G3.1 math against an independent oracle | MET | 5 `at_03_03` tests and the motion tests (section 2). My sweep of every `f32` input against UCRT `f64`: no function above 1 ulp, `atan2` 1.48 (section 5). |
| G3.2 mass of sphere, box, capsule, hull, compound | MET | 4 `at_03_02` tests in `p03_mass`, plus `at_03_02_a_part_attached_or_removed_keeps_the_motion`. Probe `mass`: 2.39e-7. M23 fails 10 tests. |
| G3.3 free fall; convergence | MET | `at_03_01` (resolving cases, every tick), `at_03_06`. Probe `fall`: 60/60 bit for bit. M01 caught. |
| G3.4 intermediate-axis flip; momentum and energy drift | MET | `at_03_04`, `at_03_05`. Probe `spin` inside the bounds outside the ranges. M02 caught. |
| G3.5 fixed-step accumulator | MET | `at_03_07`. Probe `fixedstep`. M20 caught. |
| G3.6 state hash and first snapshot | MET | 4 `at_03_08` tests. Probe `history` 400/400. M03a, M03b, M04, M22 caught. Spec conflict on assets: finding M2. |
| G3.7 one math module; hashes equal across CI platforms | MET for Windows, Linux, macOS; wasm32 NOT RUN | One module and the lint (M06). CI run 48838042546: `OK: 6 files, 661 lines each, identical line by line.` The job lists `NOT RUN wasm32, debug and release: built by the checks job, never run (no test runner in CI)`. The HEAD run needs the macOS job rerun (m4). |
| E1 the user's outside gate has no RED | NOT MET yet; **only the user can supply it** | In-repo check GREEN, lock code `c6ca78bcc4cf` (section 1). |
| E2 earlier tests pass in debug and release | MET | No acceptance test is older than Phase 3. Every workspace test passes in both modes (section 2). Gate self-test in CI: `113/113 checks passed` on all three systems (run 48838042546). |
| E3 every criterion maps to a named test | MET | NOTES table, checked against the test names. |
| E4 save, restore and replay cover every new piece of state | MET, except assets registered after a save | Section 3; probe `history`; finding M2. |
| E5 hashes match on every CI platform; missing ones listed | MET for three platforms; wasm32 listed as not run | Run 48838042546, job "state hashes equal on every platform". |
| E6 no heap allocation in `step()` | MET | `at_03_10`, counting from the first step. M07 caught. |
| E7 benchmarks with machine, command and raw output | MET on one PC | See below. |
| E8 known limits written; README matches what exists | **NOT MET as written** | Limits: NOTES "Known limits" and STATUS K1 to K21. README: finding M1 (one sentence) and m1 (name the unit test). Fixable by text. |
| E9 gate review says PASS | This file: PASS | |
| E10 scenes opened | Does not apply | No viewer before Phase 4. |
| E11 approval | The user's | |

**E7 in detail:**

- Recorded:
  - machine: Ryzen 5 5600X, Windows 11 Home 10.0.26300, rustc 1.100.1, release profile, no
    `RUSTFLAGS`;
  - commit c4ef6c2, tree clean;
  - the command `cargo run --release --locked -q -p phys_bench -- <mode> --out docs/benchmarks/raw/p03-2026-12-11-<mode>.csv`;
  - six raw CSV files, written by the runner, with every one of the 5 runs and the median.
- **The cost of the `f64` sums is measured per call:** 1.35 to 2.05 times a plain `f32`
  formula, 0.2 to 1.9 ns. The plain formulas are labelled as not engine code.
- **Its share of a whole step is not measured.** BENCHMARKS 7.5 says so.
- I did not rerun the benchmarks. The numbers above are the build run's, checked against the
  raw files' presence and form, not against a rerun.

## 9. Not checked

- **wasm32:** not run anywhere. CI builds it; there is no runner.
- **Other machines:** only this PC and CI's logs. Two of the three CI systems are x86_64.
- **Benchmarks:** not rerun.
- **`D:\dev\phase-03-evidence\`** (the reviewers' baseline engine and fakes): not opened.
  The mutation trials here were made fresh in the clone.
- **The engine diff was not read line by line.**
  - Read in full or in their main paths: `det.rs`, `types.rs`, `integrate.rs`, `world.rs`,
    `state.rs`, `snapshot.rs`, `config.rs`, `host.rs`, `body.rs`.
  - Read in part: `trig.rs`, `mass.rs`, `exact.rs`.
  - Not read: `hull.rs` beyond its header, `rem_pio2.rs`, `inverse.rs`, `exp`/`ln`, the
    bench runner.
- **The test files** were read only where a finding needed them. They were reviewed twice
  before they were locked.
- **The `det::` sweep's oracle** is the platform's `f64` library, not a correctly rounded
  one. It is far finer than an `f32` ulp, so it cannot hide a 2-ulp error. It can move a
  count near 0.5 ulp.
- **`World::new` running out of memory** (m10): not run.
- **The hull filter** (`exact.rs`): checked by reading only.

## 10. What I am least sure about

1. **PASS with M1 open.** A README sentence that claims more than its test is a Never-18
   breach, and a strict reading would make it FAIL.
   - I chose PASS for three reasons: the sentence sits in a section marked "not yet through
     its gate", the engine does what the specs say, and the fix is one sentence.
   - If the user reads Never 18 strictly for text not yet promoted, this is FAIL until the
     sentence is fixed.
2. **How much M2 matters** depends on Phase 13's netcode design: when assets may be
   registered, and whether a peer can register one speculatively.
3. **The Unity behaviours** in section 6 are from memory (UNVERIFIED).
4. **Whether m1 should be major.** I ranked it minor because unit tests catch M16. Those
   tests are not locked, and a kinematic regression would be plain to see in a game.

## 11. My slips in this run

The order says to write only this file, so they are recorded here and not in NOTES.md.

1. **I named locked files in two read-only shell commands:**
   - `git log` with `-- docs/spec/ACCEPTANCE.md .github/workflows/ci.yml tools/gate/protected.lock.json ...`;
   - `git diff phase-02-approved..HEAD -- docs/spec/ACCEPTANCE.md`.

   The guard did not refuse them. Nothing was written. This breaks the order's "never name a
   locked file in a shell command". After it I read locked files only with Read and Grep.
2. **One guard refusal, my own slip.** One shell command with `grep` and `sed` over
   `crates/**/*.rs` and the `Cargo.toml` files was refused: "the command names *.rs, a
   protected file, and 'sed' is not one of the commands the guard knows to be read-only".
   Redone once with the Grep tool, by STATUS's rule. Nothing was written.

## Verdict

**PASS.**

- No blocker. The engine does what PLAN.md and the specs say on every point I could test.
- 21 of 26 deliberate bugs fail a locked test. One more fails the lint, and the other four
  fail the crates' unit tests.
- Free fall is semi-implicit Euler to the bit at rates and gravities outside the tests.
- The math module is within 1 ulp on every `f32` input (`atan2` 1.48).
- Before approval:
  - **M1** (one README sentence) should be fixed, since E8 depends on it, and README should
    name the unit test for kinematic motion (m1).
  - **M2 and M3** need the user's decision on D-038 l and b.
  - The CI run of HEAD needs its macOS job rerun (m4).
````

## 7. Command output (excerpts; full logs are in this phase's logs folder)

### format (exit 0)

```
(no output)
```

### clippy (exit 0)

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.15s
```

### workspace-tests (exit 0)

```
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_dynamics

running 0 tests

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
```

### acceptance-debug (exit 0)

```
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.47s

     Running tests\p03_motion.rs (target\debug\build\phys_acceptance/de11e3b113c504bf\out\p03_motion-de11e3b113c504bf.exe)

running 13 tests
test at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r ... ok
test at_03_06_orientation_update_accuracy ... ok
test at_03_13_damping_is_what_the_document_says ... ok
test at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored ... ok
test at_03_11_force_and_torque_do_not_outlive_their_tick ... ok
test at_03_11_force_torque_and_impulse_wake_a_sleeping_body ... ok
test at_03_11_set_body_state_wakes_as_its_mode_says ... ok
test at_03_01_free_fall_matches_the_integrator ... ok
test at_03_11_forces_and_impulses ... ok
test at_03_02_a_part_attached_or_removed_keeps_the_motion ... ok
test at_03_11_force_at_a_point_and_torque_turn_the_body ... ok
test at_03_05_free_rotation_keeps_energy_and_momentum ... ok
test at_03_04_intermediate_axis_flip ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.06s

     Running tests\p03_state.rs (target\debug\build\phys_acceptance/91fce91764c0e56c\out\p03_state-91fce91764c0e56c.exe)

running 7 tests
test at_03_08_image_layout_matches_snapshot_md ... ok
test at_03_12_non_finite_state_poisons_the_world ... ok
test at_03_12_bad_numbers_are_refused ... ok
test at_03_08_rollback_with_pending_forces_replays_bit_for_bit ... ok
test at_03_07_fixed_step_accumulator ... ok
test at_03_08_hash_covers_every_field_of_the_schema ... ok
test at_03_08_replay_after_restore_gives_the_same_hashes ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.49s

   Doc-tests phys_acceptance

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### acceptance-release (exit 0)

```
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s

     Running tests\p03_motion.rs (target\release\build\phys_acceptance/79941fd3762003af\out\p03_motion-79941fd3762003af.exe)

running 13 tests
test at_03_06_orientation_update_accuracy ... ok
test at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r ... ok
test at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored ... ok
test at_03_11_force_and_torque_do_not_outlive_their_tick ... ok
test at_03_11_force_torque_and_impulse_wake_a_sleeping_body ... ok
test at_03_11_set_body_state_wakes_as_its_mode_says ... ok
test at_03_13_damping_is_what_the_document_says ... ok
test at_03_01_free_fall_matches_the_integrator ... ok
test at_03_11_forces_and_impulses ... ok
test at_03_02_a_part_attached_or_removed_keeps_the_motion ... ok
test at_03_11_force_at_a_point_and_torque_turn_the_body ... ok
test at_03_05_free_rotation_keeps_energy_and_momentum ... ok
test at_03_04_intermediate_axis_flip ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.57s

     Running tests\p03_state.rs (target\release\build\phys_acceptance/056bbe48fb073429\out\p03_state-056bbe48fb073429.exe)

running 7 tests
test at_03_08_image_layout_matches_snapshot_md ... ok
test at_03_12_non_finite_state_poisons_the_world ... ok
test at_03_12_bad_numbers_are_refused ... ok
test at_03_08_rollback_with_pending_forces_replays_bit_for_bit ... ok
test at_03_08_hash_covers_every_field_of_the_schema ... ok
test at_03_07_fixed_step_accumulator ... ok
test at_03_08_replay_after_restore_gives_the_same_hashes ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.92s

   Doc-tests phys_acceptance

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## 8. Agent notes (CLAIMS, not checked by the script)

```markdown
# Phase 03 notes (written by Claude Code; rewritten every run)

- Run type: **fix**, on your order of 2026-12-13, for the findings of
  `docs/phases/phase-03/P03-gate-REVIEW.md`.
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`).
  Effort setting: not known to me.
- Date: 2026-12-13. HEAD at the start: 6fcbb62 ("P03 gate review: PASS ..."), working
  tree clean. Lock code of the order: c6ca78bcc4cf. Lock code printed by the gate check at
  the end: **c6ca78bcc4cf**, the same ("Evidence", item 7).
- The report before this one (the build run):
  `git show 6fcbb62:docs/phases/phase-03/NOTES.md`.

## Result in three lines

1. **Every finding of the gate review is handled as you decided (D-039): M1, M2, M3,
   D-038 f and j, and the minor findings m4 to m9 are fixed; m1, m2 and m3 are listed for
   the Phase 4 plan, m10 for the Phase 5 plan.** Each change of the engine's behaviour has
   a unit test that failed before the change.
2. **All 31 locked tests pass unchanged, in debug and in release, on this PC.** No locked
   file, test or tolerance was touched. The gate check says `VERDICT: GREEN`, lock code
   c6ca78bcc4cf. **CI on the pushed commit f4cbe34 is green on Windows, Linux and macOS,
   and the state hashes of the three are identical** (run 49194628139).
3. **Eleven choices of mine inside your decisions wait for you** (D-039; "Questions for
   the user" below). The one to look at first: the error for a push on a body with no
   mass is `Unsupported`, not the review's `InvalidArgument`.

## Gate criteria and evidence

Commands, all on this PC (Windows 11, rustc 1.100.1): `cargo test --workspace --locked
--no-fail-fast` and the same with `--release`, run on the final code of this run. The
real output is under "Evidence". A test name that starts with `at_` is a function in a
file under `acceptance/tests/`.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G3.1 math against an independent oracle | The five `at_03_03_*` tests of `p03_math.rs`; `p03_motion.rs`: `at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r`, `at_03_06_orientation_update_accuracy`, the six `at_03_11_*` tests | MET on this PC, debug and release |
| G3.2 mass properties | The four `at_03_02_*` tests of `p03_mass.rs`; `at_03_02_a_part_attached_or_removed_keeps_the_motion` | MET on this PC, debug and release |
| G3.3 free fall; convergence | `at_03_01_free_fall_matches_the_integrator`, `at_03_06_orientation_update_accuracy` | MET on this PC, debug and release |
| G3.4 intermediate-axis flip; drift | `at_03_04_intermediate_axis_flip`, `at_03_05_free_rotation_keeps_energy_and_momentum` | MET on this PC, debug and release |
| G3.5 fixed-step accumulator | `at_03_07_fixed_step_accumulator` | MET on this PC, debug and release |
| G3.6 state hash and first snapshot | The four `at_03_08_*` tests. New in this run, unit tests only: a restore removes the assets registered after the save (`phys_world` `state::tests::a_restore_removes_the_assets_registered_after_the_save`) | MET on this PC, debug and release |
| G3.7 one math module; hashes equal across the CI platforms | The lint (exit 0). `at_03_09_same_hashes_run_against_run`. This PC's two hash files with the fixed code are byte for byte the six files of the green CI run 48838042546 ("Evidence", item 6). CI of this run's commit: "CI", below | **MET for Windows, Linux and macOS on this run's commit** (CI run 49194628139: six files, 661 lines each, identical). wasm32: NOT RUN (row K18) |
| E1 the report of your outside gate has no RED | Yours. Mine: `python tools/gate/gate.py check --phase 3 --type fix` ("Evidence", item 7) | NOT RUN (yours) |
| E2 all earlier tests still pass in debug and release | The two commands above: every test of the workspace passes in both. CI run 49194628139: debug and release tests pass on Windows, Linux and macOS; gate self-test `113/113 checks passed` on each | MET |
| E3 every criterion maps to a named test, command or section | This table | MET |
| E4 save, restore and replay covers every new piece of state | No new state in this run. The review's exception ("except assets registered after a save", M2) is closed by your decision: the restore gives back the saved asset table. Unit test as in G3.6 | MET on this PC; the new rule has a unit test and **no locked test** |
| E5 hashes match on every CI platform; missing ones listed | The CI job `hashes`, run 49194628139 on f4cbe34: `OK: 6 files, 661 lines each, identical line by line.` It lists wasm32 as not run | **MET for Windows, Linux and macOS.** Missing platform, listed: wasm32 |
| E6 no heap allocation in `World::step()` | `at_03_10_no_heap_allocation_in_step`. `World::step` was not changed in this run | MET on this PC, debug and release |
| E7 hot-path changes have benchmarks | `restore_rollback` changed (one `truncate` of the asset list). **Not measured again**: "Benchmarks", below | NOT RUN for the changed restore |
| E8 known limits written; README matches what exists | README: M1 fixed and every other claim of the Phase 3 section checked against its test ("Review findings handled", M1). Limits: "Known limits" below, STATUS K21 | MET, as far as my own check goes; the review did not read the new text |
| E9 gate review says PASS | `P03-gate-REVIEW.md`: PASS. **Nobody but me has reviewed this fix run** | PASS for the code of f81ee13 |
| E10 scenes | No viewer before Phase 4 | does not apply |
| E11 approval | Yours | NOT RUN |

## Review findings handled (fix runs only)

"Failed first" means: the unit test was written before the engine change, run, and seen
to fail for the reason named. The output of that run is under "Evidence", item 2.

| Finding | Your decision (D-039) | Test, and whether it failed first | Fix |
|---|---|---|---|
| **M1** README: "within 4 units in the last place of the exact value" | Claim what the tests measure; check every other claim | `phys_math` `types::tests::a_dot_product_that_cancels_is_the_f64_sum_rounded_once`. **It did not fail first and cannot:** the engine does what D-033 point 10 says, and the finding is about a sentence. The test shows the old sentence was false (the result is 8 to 32,768 units from the exact value over its cases, among them the review's own input) and what does hold (the `f64` sum rounded once; within 2^-31 unit of the largest term) | README only. The list of the sixteen places is below this table |
| **M2** (D-038 l) assets at a restore | A restore gives back exactly the saved state, the asset table included | `phys_world` `state::tests::a_restore_removes_the_assets_registered_after_the_save`: **failed first** (`left: 2, right: 1`, the asset count after the restore). `snapshot::tests::a_list_cut_back_keeps_its_first_assets_and_takes_the_others_again`: written with the helper it tests, so not seen failing | `AssetList::truncate` (`snapshot.rs`); one call in `restore_rollback` after the checks, before the arrays are filled (`state.rs`). `NETCODE.md` 2; `ARCHITECTURE.md` 6 |
| **M3** (D-038 b) push on a dynamic body with no shape | An error, not `Ok`; an explicit mass is planned | `phys_world` `world::tests::a_push_on_a_dynamic_body_with_no_mass_is_refused_and_stores_nothing` and `world::tests::the_rule_for_a_push_looks_at_the_mass_the_body_has`: **both failed first** (`left: Ok(()), right: Err(Unsupported)`) | `has_no_mass` and one check in `pushed` (`world.rs`). `ARCHITECTURE.md` 6 and 7; `MATH.md` 2.4; STATUS row K21 |
| **D-038 f** hull with an unregistered asset | As the review recommends: `AssetMissing` | `phys_world` `world::tests::a_hull_whose_asset_is_not_registered_is_asset_missing`: **failed first** (`left: Err(InvalidArgument), right: Err(AssetMissing)`) | `create_shape` (`world.rs`); `ARCHITECTURE.md` 6 and 7 |
| **D-038 j** and **m9** what a poisoned world answers | The exact list in `ARCHITECTURE.md` 7 | `phys_world` `world::tests::a_non_finite_state_poisons_the_world_until_it_is_restored` calls every public method of `World` in the list. I added five assertions to it (`tick`, `substep_seconds`, a refused restore leaves the world poisoned). They passed at once: no engine change | `ARCHITECTURE.md` 7 (the list); `FFI.md` 3 points to it |
| **m1** no locked test for kinematic motion | A locked test in the Phase 4 plan | Unit tests exist (named in README). Not locked | README names them and says "No locked test checks these two yet". STATUS, "For the Phase 4 plan run", item 1 |
| **m2** the `f64` sum rule of `dot` has no locked test | For a later phase | Unit tests exist (the build run's, and M1's above). Not locked | STATUS, "For the Phase 4 plan run", item 2 |
| **m3** the stack order of the free lists has no locked test | For a later phase | A unit test exists. Not locked | STATUS, "For the Phase 4 plan run", item 3 |
| **m4** the red CI run of f81ee13 was not recorded | Fix | Not code | STATUS, "Before it: the Phase 3 gate review". This run's CI: "CI", below |
| **m5** stale item about `P03-accept.patch` | Drop it | Not code | STATUS: the item is gone; three more places that said "not applied" say "applied (3165ff2)" |
| **m6** a `#[cfg(test)]` item outside a test module | Fix | No test can show it; the build and the lint are the check | `Reader::left` moved into `mod tests` of `snapshot.rs` |
| **m7** the loader takes a force on a static body | Fix | `phys_world` `state::tests::a_force_or_a_torque_on_a_body_that_is_not_dynamic_is_refused`: **failed first** (an image with a force on a body that is not dynamic was taken) | `check_body` (`state.rs`): a static or kinematic body with a force or a torque is refused. `SNAPSHOT.md` 4; `NETCODE.md` 6 |
| **m8** the asset list is not sized at creation | Fix (docs) | Not code | `ARCHITECTURE.md` 4.1 names the exception |
| **m10** `World::new` with huge capacities ends the process | **Not fixed** (my choice 10 of D-039) | NOT RUN | STATUS, "For the Phase 5 plan run", item 2 |
| Review section 6, deviation 5 | Accepted with the review | Not code | `MATH.md` 3.3 says that the stored turn is normalised |

**README, claim by claim** (your order: "Check every other README claim against its test
the same way"). I read each sentence of the Phase 3 section against the constants and the
assertions of the test it names.

| # | Before | What the test shows | Now |
|---|---|---|---|
| 1 | "within 4 units in the last place of the exact value, 8 for rotating a vector" | 4 ulp of the largest term (`PRODUCT_ULP`), 8 of the vector's largest component or of 1 (`TWO_PRODUCTS_ULP`), 4 of the result for a length (`LENGTH_ULP`) | Says exactly that, with the limit where terms cancel (M1) |
| 2 | "written in plain Rust so that it does not call the platform's math library" | No test shows a negative. The module calls the language's `sqrt`; the lint list refuses the other `std` math | Says what it is written with and what the lint refuses |
| 3 | "Within 2 units in the last place of an independent reference" | The reference is the test's own `f64` computation; 100,000 seeded inputs per function and seed; `sqrt` at 0 ulp | Says so |
| 4 | Mass: no limit given | 1e-4 relative; axes 0.01 rad where a moment differs by more than 1% | Limits stated |
| 5 | "A convex hull has at most 64 corners": no test named | `at_03_12_bad_numbers_are_refused` (64 taken, 65 refused, counted on the hull) | Test named |
| 6 | "Free fall" | The integrator's formula, not the parabola | Says so, with the difference `g h t / 2` |
| 7 | "tumbles as a real one does" | 2%, 1%, 0.5% of the flip interval at one substep; energy 0.5%; momentum 0.1% and 0.1 degree; `(w h)^2 / 10` + 1e-4 rad | Limits stated |
| 8 | "static, kinematic and dynamic bodies under ... forces" | The force tests are of dynamic bodies | "on dynamic bodies", and the limit for a body with no mass (M3) |
| 9 | Kinematic and static bodies listed next to tests that do not show them (m1) | Two unit tests show them | Unit tests named; "No locked test checks these two yet" |
| 10 | `FixedStep`: "the same ticks give the same state hash" | 600 ticks | "Over 600 ticks" |
| 11 | Restore | New rule (M2), unit test | Added, with the unit test |
| 12 | Hashes "identical in CI run 48838042546" | That run was on commit 34447c1; the code changed today | Names the run of the fixed code: 49194628139 on f4cbe34 (written in the second commit, after that run had passed) |
| 13 | "a hull turned inside out: the call returns an error and the world is unchanged" | `at_03_02_inward_winding_is_refused` is about the mass function of a triangle mesh, not a world call. AT-03-12 compares the state hash | Two sentences, each with its test |
| 14 | "No memory is allocated inside a step" | 10 + 1,000 ticks, bodies added and removed | Says so |
| 15 | Benchmarks | Measured on 2026-12-11 at c4ef6c2; the restore changed since | Date and commit; "not measured again" |
| 16 | "Planned" | | A mass set directly on a body is listed as planned |

## Progress, step by step

| Step | What |
|---|---|
| 1 | Read the review, NOTES, D-038, STATUS, the code paths and the locked tests that the findings touch (with the Read and Grep tools) |
| 2 | Baseline at 6fcbb62: every workspace test passes in debug (31 locked; unit tests 55, 22, 26, 65, 8) |
| 3 | Wrote the unit tests for M2, M3, f, m7 and M1. Ran them: 5 fail, each for its reason ("Evidence", item 2) |
| 4 | The engine changes: `AssetList::truncate` and the restore; `has_no_mass` and `pushed`; `create_shape`; `check_body`; `Reader::left` moved. Changed the three older unit tests that held the replaced choices ("Deviations", item 1) |
| 5 | All unit tests pass; format, lint, the whole workspace in debug and release |
| 6 | Specs: `NETCODE.md` 2 and 6, `ARCHITECTURE.md` 4.1, 6 and 7, `FFI.md` 3, `MATH.md` 2.4 and 3.3, `SNAPSHOT.md` 4 |
| 7 | README, claim by claim. D-039. STATUS. This file |
| 8 | The final runs on the final code, the comparison of the hash files, the gate check, the commit, the push, CI |

One commit holds all of it, and a second one records the CI result.

## Evidence

All commands ran in `D:\dev\physics-engine` on 2026-12-13.

**1. Baseline, before any change (HEAD 6fcbb62).**
`cargo test --workspace --locked --no-fail-fast`: every test passed. Locked tests: 1 + 1 +
4 + 5 + 13 + 7 = 31. Unit tests: `phys_math` 55, `phys_collision` 22, `phys_dynamics` 26,
`phys_world` 65, `phys_bench` 8.

**2. The new unit tests before the engine changes.**
`cargo test -p phys_world -p phys_math --locked --no-fail-fast`, as my filter of the
output kept it (it cut the message line of the first failure):

    thread 'state::tests::a_force_or_a_torque_on_a_body_that_is_not_dynamic_is_refused' (360) panicked at crates\phys_world\src\state.rs:1438:33:
    thread 'state::tests::a_restore_removes_the_assets_registered_after_the_save' (16924) panicked at crates\phys_world\src\state.rs:1096:13:
    assertion `left == right` failed
      left: 2
     right: 1
    thread 'world::tests::a_hull_whose_asset_is_not_registered_is_asset_missing' (22208) panicked at crates\phys_world\src\world.rs:2133:17:
    assertion `left == right` failed: asset 0
      left: Err(InvalidArgument)
     right: Err(AssetMissing)
    thread 'world::tests::a_push_on_a_dynamic_body_with_no_mass_is_refused_and_stores_nothing' (25328) panicked at crates\phys_world\src\world.rs:2012:17:
    assertion `left == right` failed
      left: Ok(())
     right: Err(Unsupported)
    thread 'world::tests::the_rule_for_a_push_looks_at_the_mass_the_body_has' (7460) panicked at crates\phys_world\src\world.rs:2105:17:
    assertion `left == right` failed
      left: Ok(())
     right: Err(Unsupported)
    test result: FAILED. 65 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.31s

`phys_math`: 56 passed (the M1 test passes on the unchanged engine, as said above).

**3. Format and lint, on the final code.**

    $ cargo fmt -p phys_world -p phys_math && cargo fmt --all --check && echo FMT-CLEAN
    FMT-CLEAN
    $ cargo clippy --workspace --all-targets --locked -- -D warnings
        Checking phys_world v0.0.0 (D:\dev\physics-engine\crates\phys_world)
        Checking phys_acceptance v0.0.0 (D:\dev\physics-engine\acceptance)
        Checking phys_bench v0.0.0 (D:\dev\physics-engine\tools\bench)
        Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.88s

**4. The whole workspace, debug, on the final code.**
`cargo test --workspace --locked --no-fail-fast`, the result lines of the targets that
hold tests:

    p03_alloc        test result: ok. 1 passed; 0 failed; 0 ignored; finished in 3.90s
    p03_determinism  test result: ok. 1 passed; 0 failed; 0 ignored; finished in 27.31s
    p03_mass         test result: ok. 4 passed; 0 failed; 0 ignored; finished in 25.26s
    p03_math         test result: ok. 5 passed; 0 failed; 0 ignored; finished in 3.62s
    p03_motion       test result: ok. 13 passed; 0 failed; 0 ignored; finished in 6.88s
    p03_state        test result: ok. 7 passed; 0 failed; 0 ignored; finished in 15.45s
    phys_bench       test result: ok. 8 passed; 0 failed; 0 ignored
    phys_collision   test result: ok. 22 passed; 0 failed; 0 ignored
    phys_dynamics    test result: ok. 26 passed; 0 failed; 0 ignored
    phys_math        test result: ok. 56 passed; 0 failed; 0 ignored
    phys_world       test result: ok. 71 passed; 0 failed; 0 ignored

(Shortened by me: the name in front is the test file or the crate, and "0 measured; 0
filtered out" is cut. Every other target has 0 tests and says `ok`.) **31 of 31 locked
tests.**

**5. The same in release.** `cargo test --workspace --locked --no-fail-fast --release`:

    p03_alloc        test result: ok. 1 passed; 0 failed; 0 ignored; finished in 0.54s
    p03_determinism  test result: ok. 1 passed; 0 failed; 0 ignored; finished in 2.67s
    p03_mass         test result: ok. 4 passed; 0 failed; 0 ignored; finished in 6.01s
    p03_math         test result: ok. 5 passed; 0 failed; 0 ignored; finished in 0.24s
    p03_motion       test result: ok. 13 passed; 0 failed; 0 ignored; finished in 1.58s
    p03_state        test result: ok. 7 passed; 0 failed; 0 ignored; finished in 1.93s
    phys_bench 8, phys_collision 22, phys_dynamics 26, phys_math 56, phys_world 71: ok, 0 failed

**31 of 31 locked tests.**

**6. The hash lines before and after the fix.** `at_03_09_same_hashes_run_against_run`
writes its 661 lines to `target/tmp/`. I downloaded the six files of the green CI run
48838042546 (the code before the fix) into a new scratch folder with `gh run download`
and compared each with this PC's two files of the runs above (`cmp -s`): **all twelve
comparisons say identical.** Both of this PC's files have 661 lines and 52,142 bytes. So
the fix changed no bit of that test's math results and scenes.

**7. The gate check, alone, on the final tree** (run once more after its own output was
written into this file, and a third time on the files of the second commit, which holds
the CI result; all three runs print the same):

    $ python tools/gate/gate.py check --phase 3 --type fix
      running format: cargo fmt --all --check
      running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
      running workspace-tests: cargo test --workspace --locked --no-fail-fast
      running acceptance-debug: cargo test -p phys_acceptance --locked --no-fail-fast
      running acceptance-release: cargo test -p phys_acceptance --release --locked --no-fail-fast
      running core-metadata: cargo metadata --format-version 1 --no-deps

    VERDICT: GREEN
    Lock code: c6ca78bcc4cf

NOT RUN by me: `python tools/gate/selftest.py` (CI runs it); any system but Windows
(CI does); wasm32; the benchmarks; m10.

## Deviations from the spec or plan

1. **Three older unit tests of `phys_world` were changed, because each asserted a choice
   of D-038 that you replaced.** They are my crates' unit tests, not locked tests. I say
   it here in full because changing a test is what "Never" 6 is about.
   - `state::tests::a_rollback_puts_every_bit_back` (l): it registered an asset after the
     save and asserted that the restored world keeps 2 assets and that its hash is **not**
     the saved one. It now asserts 1 asset, an image equal to the saved image, and equal
     hashes over the replay.
   - `world::tests::create_shape_checks_every_number` (f): the case "a hull whose asset
     is not registered" was in its list of `InvalidArgument` cases. It is out of that
     list; the new test for `AssetMissing` holds it.
   - `world::tests::pushes_check_their_numbers_wake_a_sleeper_and_skip_what_takes_none`
     (b): for the body with no shape it expected `Ok`. It expects `Err(Unsupported)`.

   Nothing else in these tests changed, and no assertion was removed without the opposite
   one taking its place.
2. **M1 was not reproduced by a failing test** (the table above says why). The unit test
   for the asset list's `truncate` and the five added assertions of the poison test were
   not seen failing either.
3. **Spec files changed beyond the two you named** (`NETCODE.md` 2, `ARCHITECTURE.md` 7):
   `ARCHITECTURE.md` 4.1 and 6, `FFI.md` 3 (one pointer), `MATH.md` 2.4 and 3.3,
   `SNAPSHOT.md` 4, `NETCODE.md` 6. Each follows from a finding you ordered fixed (m7, m8,
   M3, deviation 5). None is a locked file.
4. **`ROADMAP.md` names no phase for an explicit mass.** STATUS row K21 says "Phase 5,
   proposed". The roadmap is locked and unchanged.
5. **A second commit records the CI result** in this file and in STATUS, as the build run
   did. Your order names one commit. The second changes documents only.
6. **The benchmarks were not run again** though `restore_rollback` changed (E7).

## BLOCKED

Nothing blocked this run. The guard refused no command.

**B11** (the build run's: the guard refused the `robocopy` for the mutation trials) is
answered by the gate review, which ran the trials in a `git clone` in its own scratch
folder (its section 4). STATUS says so. If you want B11 kept open for another reason, say
so.

## My slips

1. **Two mistakes in my own new tests, found before the first run:** a final hash
   comparison in the M3 test compared against a hash taken while the body was disabled;
   and a local variable named like the test module's helper function `world`. Both were
   fixed before any result was read.
2. **My filter of the first failing run cut one line** (the message of the m7 test's
   panic), so "Evidence" item 2 shows that failure without its message.
3. No guard refusal. No shell command wrote a project file. I read locked files with the
   Read and Grep tools only.

## Known limits

1. **Nothing collides.** No broad-phase, no contacts, no joints, no sleeping rules.
   Phases 4 to 9.
2. **A dynamic body with no shape has no mass** (row K21). It falls under gravity; a
   force, a torque or an impulse on it returns `Unsupported`. An explicit mass is planned
   (Phase 5, proposed) and not built. Until then a Unity-style "Rigidbody first, colliders
   later" order works only if no force is applied in between.
3. **A restore removes the assets registered after the save, and the host must register
   them again.** Registering a hull builds it again, and the hull builder tests each point
   against every face. A game that registers hulls while it also rolls back pays that on
   every such restore. Not measured. The rule for netcode is in `NETCODE.md` 2.
4. **The four rules of this run have unit tests and no locked test** (STATUS, "For the
   Phase 4 plan run", item 4). A later run could change a unit test.
5. **m1, m2 and m3 are as the review found them:** kinematic motion, the `f64` sum rule
   and the free lists' order are held by unit tests only.
6. **m10 is open:** `World::new` with capacities that need more memory than there is ends
   the process. NOT RUN.
7. **An image with a force or a torque on a static or kinematic body is refused now.**
   The engine never writes such an image; one made by other code would be refused.
8. **Three systems, and one PC for the rest**; wasm32 is not run anywhere (row K18).
9. **A math module made of `std` calls would pass every test on one PC** (row K20).
10. **No world bound** (row K19). Phase 4.
11. **The tick counter does not wrap**; at its end the step returns `Unsupported`.
12. **The benchmarks are of bodies that do not touch**, and they are two days and one
    change of `restore_rollback` old.
13. **The rational turn of `MATH.md` 3.3 is this project's own variant** (row K6).

## Benchmarks

**NOT RUN in this run.** The numbers in `docs/benchmarks/BENCHMARKS.md` section 7 and in
README are the build run's (2026-12-11, commit c4ef6c2).

- What changed since on a measured path: `restore_rollback` has one more call, a
  `truncate` of the asset list, which does nothing when no asset was registered after the
  save (the benchmark's case). INFERENCE: the 42.1 µs for 1,000 bodies still holds. Not
  measured.
- `World::step`, the integrator, the hash and the math module were not changed.
- Why not run: your order did not ask for it, and a fix run does only the findings.
  README says "not measured again". If you want the row measured again:
  `cargo run --release --locked -q -p phys_bench -- snapshots --out docs/benchmarks/raw/p03-<date>-snapshots.csv`.

## Scenes to open

None. There is no viewer before Phase 4.

## What I am least sure about

1. **The error name `Unsupported`** (D-039, choice 1). You asked for "a named error"; the
   review's example was `InvalidArgument`. I chose by the meaning `ARCHITECTURE.md` 7
   gives code 14. The codes are fixed once the C header exists.
2. **Whether you read item 1 of "Deviations" as I do.** The three unit tests held rules
   you replaced, so I changed what they expect. If you would rather have had them left
   failing and reported, that is the place to look.
3. **"No version change"** (choice 9). The hash lines of AT-03-09 are identical before
   and after, which is RUN. That two inputs behave differently and still carry
   determinism version 1 is a judgement, and it is yours.
4. **The cost of M2 for a game** (known limit 3). The decision is yours and the engine
   does it; what a rollback loop pays when hulls are registered late is not measured, and
   Phase 13's design may want assets registered up front.
5. **My own check of README.** I read each sentence against its test's constants. I am
   the author of most of those sentences, and the review found M1 in one of them. Rows
   6 and 7 of the list quote limits from the locked tests' constants; I did not rerun the
   tests with `--nocapture` to compare the measured values with them in this run.
6. **The list of `ARCHITECTURE.md` 7** is every public method of `World` today (27 with
   the two that make a world; I counted them with a search). A method added later must
   be added to the list; nothing checks that.
7. **"No mass" read from the stored numbers** (choice 2). For an image whose mass does
   not match its shapes the rule and "no shape" can differ. `NETCODE.md` 6 says the loader
   does not judge the mass against the shapes.
8. Carried over from the build run and unchanged: the reduction of large angles
   (`rem_pio2.rs`), the hull builder's `f64` filter, and the FNV-1a vectors from memory.
   The review read the filter and agreed (INFERENCE on its side too).

## Questions for the user

Each is a choice of D-039 that you have not seen. "Yes" to all leaves the code as it is.

1. **`Unsupported` (code 14) for a push on a dynamic body with no mass:** yes, or
   `InvalidArgument`, or a new code?
2. **A disabled dynamic body with no shape still answers `Ok`** to a push (a disabled
   body ignores a push, D-035, and that check comes first): yes?
3. **Phase 5 for the explicit mass:** yes, or another phase?
4. **No new determinism version:** yes?
5. **m10 left for the Phase 5 plan,** with the question of an "out of memory" error code:
   yes?
6. **The locked tests for m1, m2, m3 and for this run's four rules:** written in the
   Phase 4 plan run as new tests of Phase 4's files, or do you want a Phase 3 file
   unlocked for them?
7. **B11:** closed by the review's trials?

## Plain-language explanation

**The main idea.** The review found three places where the engine or its description did
not say the truth to a game developer, and this run made each one honest. First, the
README promised more accuracy than the tests measure: when numbers of opposite sign nearly
cancel, the small result has few correct digits, in this engine as in any other; the text
now says what is measured. Second, a rewind did not quite rewind: a shape asset registered
after the save survived the restore, so two players with the same bodies could have
different state hashes and the game would report a desync that is not one. Now a restore
puts the asset table back too. Third, pushing a body that has no shape (and so no mass)
did nothing and said "ok", which looks like a bug in the game; now it says "not supported"
until a body can be given a mass directly. The smaller fixes follow the same line: a
saved world cannot hold a force on a body that can never use it, and the documents list
exactly what a broken ("poisoned") world still answers.

**Three questions to check your understanding.**

1. Two peers hold the same bodies, but one of them registered a hull, rolled back and did
   not use the hull. Before this run their hashes differed. Why, and why is "the restore
   removes the asset" a fix and not a loss?
2. `a = (1, 1 + tiny, 0)`, `b = (1, -1, 0)`. The dot product is `-tiny`. Why can the
   engine's result be exact to the last bit "of the largest term" and still be far from
   the exact value, counted in its own last bits?
3. Why is an error better than `Ok` for a force on a body with no mass, and what would
   Unity do with the same call?

## CI

**Run 49194628139 on commit f4cbe34 (this run's commit, pushed on 2026-12-13): success.
All four jobs passed. No job was cancelled, so nothing was rerun.**

    $ gh run view 49194628139 --json jobs       (name | status | conclusion)
    checks (ubuntu-latest) | completed | success
    checks (macos-latest) | completed | success
    checks (windows-latest) | completed | success
    state hashes equal on every platform | completed | success

- **Each of the three `checks` jobs ran every step, and every step passed:** Format,
  Lint, Tests (debug), Tests (release), Upload the state hashes, Build for wasm32, Gate
  self-test. The self-test printed `113/113 checks passed` on each system.
- **The job `hashes`**, its own lines:

        present     p03-hashes-windows-x86_64-debug.txt  (52142 bytes)
        present     p03-hashes-windows-x86_64-release.txt  (52142 bytes)
        present     p03-hashes-linux-x86_64-debug.txt  (52142 bytes)
        present     p03-hashes-linux-x86_64-release.txt  (52142 bytes)
        present     p03-hashes-macos-aarch64-debug.txt  (52142 bytes)
        present     p03-hashes-macos-aarch64-release.txt  (52142 bytes)
        NOT RUN     wasm32, debug and release: built by the checks job, never run (no test runner in CI)
        identical   p03-hashes-linux-x86_64-release.txt  and  p03-hashes-linux-x86_64-debug.txt  (661 lines)
        identical   p03-hashes-macos-aarch64-debug.txt  and  p03-hashes-linux-x86_64-debug.txt  (661 lines)
        identical   p03-hashes-macos-aarch64-release.txt  and  p03-hashes-linux-x86_64-debug.txt  (661 lines)
        identical   p03-hashes-windows-x86_64-debug.txt  and  p03-hashes-linux-x86_64-debug.txt  (661 lines)
        identical   p03-hashes-windows-x86_64-release.txt  and  p03-hashes-linux-x86_64-debug.txt  (661 lines)
      OK: 6 files, 661 lines each, identical line by line.

- **What this does not show:** wasm32 (row K18); any system outside these three; the
  four new rules of this run, which are in unit tests and not in the hash lines. CI runs
  the unit tests on all three systems (they are part of "Tests").
- **m4, for the record:** the run before this one, 49183886177 on commit 6fcbb62 (the
  gate review's commit, your push), is green too, all four jobs. So the red run of
  f81ee13 (48839682033, macOS cancelled) is followed by a green run of the same engine
  code, and I reran nothing.
- The commit that records this result (README, STATUS, this file) starts one more CI
  run. It changes documents only. Its result is in my closing message, not in this file.
```

## 9. My observations (fill in before uploading)

- Scenes I opened:
- What looked or felt wrong:
- Can I explain this phase's main idea in my own words?:
