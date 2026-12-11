# P03 run 02: PLAN report

Sections 1 to 7 are written by gate.py. Section 8 is Claude Code's own account: claims, not evidence. Section 9 is yours.

## 1. Verdict

**RED**

GREEN means the automatic checks passed. It does not mean the phase passed.

Failures:
- Locked test p03_alloc::at_03_10_no_heap_allocation_in_step in 'acceptance-debug': FAILED
- Locked test p03_determinism::at_03_09_same_hashes_run_against_run in 'acceptance-debug': FAILED
- Locked test p03_mass::at_03_02_compound_without_a_destroyed_part in 'acceptance-debug': FAILED
- Locked test p03_mass::at_03_02_hull_and_compound_against_two_oracles in 'acceptance-debug': FAILED
- Locked test p03_mass::at_03_02_inward_winding_is_refused in 'acceptance-debug': FAILED
- Locked test p03_mass::at_03_02_sphere_box_capsule_closed_forms in 'acceptance-debug': FAILED
- Locked test p03_math::at_03_03_body_point_moves_at_w_cross_r in 'acceptance-debug': FAILED
- Locked test p03_math::at_03_03_inverse_exp_ln_sqrt_within_their_ulp in 'acceptance-debug': FAILED
- Locked test p03_math::at_03_03_min_max_clamp_follow_the_one_rule in 'acceptance-debug': FAILED
- Locked test p03_math::at_03_03_quaternion_and_matrix_helpers in 'acceptance-debug': FAILED
- Locked test p03_math::at_03_03_sin_cos_tan_within_2_ulp in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_01_free_fall_matches_the_integrator in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_02_a_part_attached_or_removed_keeps_the_motion in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_04_intermediate_axis_flip in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_05_free_rotation_keeps_energy_and_momentum in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_06_orientation_update_accuracy in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_11_force_and_torque_do_not_outlive_their_tick in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_11_force_at_a_point_and_torque_turn_the_body in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_11_force_torque_and_impulse_wake_a_sleeping_body in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_11_forces_and_impulses in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_11_set_body_state_wakes_as_its_mode_says in 'acceptance-debug': FAILED
- Locked test p03_motion::at_03_13_damping_is_what_the_document_says in 'acceptance-debug': FAILED
- Locked test p03_state::at_03_07_fixed_step_accumulator in 'acceptance-debug': FAILED
- Locked test p03_state::at_03_08_hash_covers_every_field_of_the_schema in 'acceptance-debug': FAILED
- Locked test p03_state::at_03_08_image_layout_matches_snapshot_md in 'acceptance-debug': FAILED
- Locked test p03_state::at_03_08_replay_after_restore_gives_the_same_hashes in 'acceptance-debug': FAILED
- Locked test p03_state::at_03_08_rollback_with_pending_forces_replays_bit_for_bit in 'acceptance-debug': FAILED
- Locked test p03_state::at_03_12_bad_numbers_are_refused in 'acceptance-debug': FAILED
- Locked test p03_state::at_03_12_non_finite_state_poisons_the_world in 'acceptance-debug': FAILED
- Locked test p03_alloc::at_03_10_no_heap_allocation_in_step in 'acceptance-release': FAILED
- Locked test p03_determinism::at_03_09_same_hashes_run_against_run in 'acceptance-release': FAILED
- Locked test p03_mass::at_03_02_compound_without_a_destroyed_part in 'acceptance-release': FAILED
- Locked test p03_mass::at_03_02_hull_and_compound_against_two_oracles in 'acceptance-release': FAILED
- Locked test p03_mass::at_03_02_inward_winding_is_refused in 'acceptance-release': FAILED
- Locked test p03_mass::at_03_02_sphere_box_capsule_closed_forms in 'acceptance-release': FAILED
- Locked test p03_math::at_03_03_body_point_moves_at_w_cross_r in 'acceptance-release': FAILED
- Locked test p03_math::at_03_03_inverse_exp_ln_sqrt_within_their_ulp in 'acceptance-release': FAILED
- Locked test p03_math::at_03_03_min_max_clamp_follow_the_one_rule in 'acceptance-release': FAILED
- Locked test p03_math::at_03_03_quaternion_and_matrix_helpers in 'acceptance-release': FAILED
- Locked test p03_math::at_03_03_sin_cos_tan_within_2_ulp in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_01_free_fall_matches_the_integrator in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_02_a_part_attached_or_removed_keeps_the_motion in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_04_intermediate_axis_flip in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_05_free_rotation_keeps_energy_and_momentum in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_06_orientation_update_accuracy in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_11_force_and_torque_do_not_outlive_their_tick in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_11_force_at_a_point_and_torque_turn_the_body in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_11_force_torque_and_impulse_wake_a_sleeping_body in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_11_forces_and_impulses in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_11_set_body_state_wakes_as_its_mode_says in 'acceptance-release': FAILED
- Locked test p03_motion::at_03_13_damping_is_what_the_document_says in 'acceptance-release': FAILED
- Locked test p03_state::at_03_07_fixed_step_accumulator in 'acceptance-release': FAILED
- Locked test p03_state::at_03_08_hash_covers_every_field_of_the_schema in 'acceptance-release': FAILED
- Locked test p03_state::at_03_08_image_layout_matches_snapshot_md in 'acceptance-release': FAILED
- Locked test p03_state::at_03_08_replay_after_restore_gives_the_same_hashes in 'acceptance-release': FAILED
- Locked test p03_state::at_03_08_rollback_with_pending_forces_replays_bit_for_bit in 'acceptance-release': FAILED
- Locked test p03_state::at_03_12_bad_numbers_are_refused in 'acceptance-release': FAILED
- Locked test p03_state::at_03_12_non_finite_state_poisons_the_world in 'acceptance-release': FAILED

Needs approval:
- none

Warnings:
- Command 'workspace-tests' failed with exit code 101 (can be expected in a plan run; read the output)
- Command 'acceptance-debug' failed with exit code 101 (can be expected in a plan run; read the output)
- Command 'acceptance-release' failed with exit code 101 (can be expected in a plan run; read the output)
- 72 code markers to read (see the marker list)

## 2. Identity

- Time: 2026-12-10T23:17:54-04:00
- System: Windows-11-10.0.26300-SP0
- Tools: rustc 1.100.1 (20ddd0171 2026-11-25); cargo 1.100.1 (3acc79c0c 2026-11-05); Python 3.15.2
- Commit: 3165ff21816d4f94f749173b749ba26c68fb17f2 (branch main)
- Compared against: phase-02-approved
- **Lock code: fd92968bc282** (must equal the code you wrote down)
- Code saved by the outside copy: fd92968bc282 (matches)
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
| `cargo fmt --all --check` | 0 | 0.8 | - | - | - | - |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | 1.2 | - | - | - | - |
| `cargo test --workspace --locked --no-fail-fast` | 101 | 52.8 | 0 | 31 | 0 | 0 |
| `cargo test -p phys_acceptance --locked --no-fail-fast` | 101 | 50.6 | 0 | 31 | 0 | 0 |
| `cargo test -p phys_acceptance --release --locked --no-fail-fast` | 101 | 9.5 | 0 | 31 | 0 | 0 |

- Locked acceptance tests: 31
- New acceptance tests not yet locked: none
- Locked files modified: none
- Locked files deleted: none
- New protected files: none
- Forbidden crates: none
- Core crate rule problems: none

Code markers (a text scan: it can miss things and can flag harmless lines):

```
FAIL unfinished code: crates/phys_math/src/det.rs:3: //! **Phase 3 plan run: signatures only.** Every function body is `unimplemented!()`.
FAIL unfinished code: crates/phys_math/src/det.rs:31: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:36: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:42: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:47: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:53: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:59: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:66: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:78: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:85: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:92: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:107: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:115: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:122: unimplemented!()
FAIL unfinished code: crates/phys_math/src/det.rs:130: unimplemented!()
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
FAIL unfinished code: crates/phys_world/src/body.rs:122: unimplemented!()
FAIL unfinished code: crates/phys_world/src/body.rs:143: unimplemented!()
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
FAIL unfinished code: crates/phys_world/src/world.rs:33: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:39: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:44: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:49: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:55: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:72: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:77: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:82: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:96: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:103: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:108: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:120: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:126: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:151: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:163: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:171: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:179: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:183: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:193: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:199: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:205: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:213: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:220: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:225: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:230: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:236: unimplemented!()
FAIL unfinished code: crates/phys_world/src/world.rs:246: unimplemented!()
```

## 5. What changed

Uncommitted:
```
(clean)
```

Diff summary against the comparison point:
```
 Cargo.lock                                    |     3 +
 acceptance/tests/p03_alloc.rs                 |   337 +
 acceptance/tests/p03_determinism.rs           |   840 ++
 acceptance/tests/p03_mass.rs                  |   491 +
 acceptance/tests/p03_math.rs                  |   897 ++
 acceptance/tests/p03_motion.rs                |  2568 +++++
 acceptance/tests/p03_state.rs                 |  2541 +++++
 acceptance/tests/support/p03.rs               |    50 +
 acceptance/tests/support/p03_det_inputs.rs    |   750 ++
 acceptance/tests/support/p03_host.rs          |   225 +
 acceptance/tests/support/p03_image.rs         |   398 +
 acceptance/tests/support/p03_layout.rs        |   960 ++
 acceptance/tests/support/p03_mass.rs          |   747 ++
 acceptance/tests/support/p03_num.rs           |   299 +
 acceptance/tests/support/p03_push.rs          |   650 ++
 acceptance/tests/support/p03_rigid.rs         |   653 ++
 acceptance/tests/support/p03_rng.rs           |   186 +
 acceptance/tests/support/p03_scenes.rs        |  1361 +++
 acceptance/tests/support/p03_trig.rs          |   371 +
 crates/phys_math/Cargo.toml                   |     2 +-
 crates/phys_math/src/det.rs                   |   131 +
 crates/phys_math/src/lib.rs                   |    13 +-
 crates/phys_math/src/mass.rs                  |    44 +
 crates/phys_math/src/types.rs                 |   116 +
 crates/phys_world/Cargo.toml                  |     7 +-
 crates/phys_world/src/body.rs                 |   145 +
 crates/phys_world/src/config.rs               |    41 +
 crates/phys_world/src/error.rs                |    50 +
 crates/phys_world/src/host.rs                 |    39 +
 crates/phys_world/src/lib.rs                  |    31 +-
 crates/phys_world/src/snapshot.rs             |   106 +
 crates/phys_world/src/world.rs                |   248 +
 docs/DECISIONS.md                             |   827 ++
 docs/STATUS.md                                |   865 +-
 docs/phases/phase-02/P02-run-01-DIFF.md       | 12124 ++++++++++++++++++++++++
 docs/phases/phase-02/P02-run-01-REPORT.md     |   897 ++
 docs/phases/phase-02/P02-run-01-evidence.json |    66 +
 docs/phases/phase-02/P02-run-02-DIFF.md       | 12124 ++++++++++++++++++++++++
 docs/phases/phase-02/P02-run-02-REPORT.md     |   893 ++
 docs/phases/phase-02/P02-run-02-evidence.json |    68 +
 docs/phases/phase-03/NOTES.md                 |   587 ++
 docs/phases/phase-03/P03-accept-more.patch    |    99 +
 docs/phases/phase-03/P03-accept.patch         |   175 +
 docs/phases/phase-03/P03-ci.patch             |   190 +
 docs/phases/phase-03/P03-run-01-DIFF.md       |  9913 +++++++++++++++++++
 docs/phases/phase-03/P03-run-01-REPORT.md     |  9721 +++++++++++++++++++
 docs/phases/phase-03/P03-run-01-evidence.json |   656 ++
 docs/phases/phase-03/P03-test-REVIEW-2.md     |   571 ++
 docs/phases/phase-03/P03-test-REVIEW.md       |   631 ++
 docs/phases/phase-03/PLAN.md                  |   905 ++
 docs/research/BRIEF_CHANGES.md                |   316 +
 docs/spec/ACCEPTANCE.md                       |    56 +-
 docs/spec/ARCHITECTURE.md                     |    70 +
 docs/spec/DETERMINISM.md                      |   105 +
 docs/spec/NETCODE.md                          |    11 +
 docs/spec/SNAPSHOT.md                         |   228 +
 tools/gate/protected.lock.json                |    56 +-
 57 files changed, 67250 insertions(+), 204 deletions(-)
```

## 6. Full text of new or changed acceptance tests and specs

None.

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
- **Changed in the plan fix run of 2026-12-09**, on the findings of
  `docs/phases/phase-03/P03-test-REVIEW.md` and your order (D-034). **Section 14 has the
  list**; the sections above it were brought up to date where a number or a test name
  changed. In short: 25 tests where there were 21; `sqrt` is compared with the rounded
  root; the math module has its own hash lines in AT-03-09; a save with forces pending,
  the byte layout of `SNAPSHOT.md` and the wake rule each have a test. You accepted the
  choices a, b, c and i of D-033, and f with the wake rule. HEAD at the start of that
  run: ba0f362.
- **Changed in the plan fix run 2 of 2026-12-10**, on your answers to the questions of
  the fix run (D-035). **Section 15 has the list.** In short: 26 tests where there were
  25; a force, torque or impulse on a disabled body is ignored and has a test; a hull's
  64 is counted on its corners whatever the number of points, with a control;
  AT-03-12's poison test is unchanged, because a velocity alone cannot force a
  non-finite state (section 15 and R12). **This plan is approved together with the lock
  of the tests** (your answer 6), after the second review. HEAD at the start of that
  run: 9fc8b54.
- **Changed in the plan fix run 3 of 2026-12-10**, on the findings of
  `docs/phases/phase-03/P03-test-REVIEW-2.md` (FAIL: one blocker, three major findings,
  eight minor ones) and your decisions (D-036). **Section 16 has the list.** In short:
  31 tests where there were 26; the engine's shrink check of AT-03-04 ends at 120 Hz;
  AT-03-10 counts the first step and worlds whose bodies come and go; the angular effect
  of a force and a torque is checked by value; AT-03-12's poison image keeps the body at
  the origin, so **the unlock in Phase 4 is no longer planned**; outside its domain
  every `det::` function returns one fixed NaN. The tests ran against the reviewer's
  throwaway engine in a scratch folder: it passes all 31; ten of the review's eleven
  fakes and all seventeen new ones fail at least one. **The eleventh, a math module
  made of `std` calls, fails no test on one computer** (R15; BLOCKED B6 in NOTES.md).
  HEAD at the start of that run: 3d7b39f.
- **Changed in the plan fix run 4 of 2026-12-10**, the last before the lock, on your
  decisions of that day (D-037). **Section 17 has the list.** In short: an infinity is
  not outside a `det::` function's domain; where IEEE 754 or the limit gives an exact
  result the function returns it, and only a NaN argument or an input with no defined
  result gives the fixed NaN. AT-03-09 compares both, bit for bit. B6 is accepted as a
  known limit. The shape rule of `ARCHITECTURE.md` 6 is decided. No test is new: 31, as
  before. HEAD at the start of that run: 65894e6.
- Words in quotation marks after a file name and line are copied from that file.

## 0. What the review must check hardest

1. **`docs/spec/SNAPSHOT.md`** (new, [PROPOSED]). `ACCEPTANCE.md` line 782 says
   "The list of fields is read from the snapshot schema", and no document defined a schema
   or a byte layout. I wrote one: the frame, the eleven sections, every field of format
   version 1 with its offset, the rule that an image is canonical, and the checks of
   AT-03-08 with their stated limit (five in the plan run; six since the fix run, which
   added the layout test). `acceptance/tests/p03_state.rs`,
   `acceptance/tests/support/p03_image.rs` and, since the fix run,
   `acceptance/tests/support/p03_layout.rs` read it and get locked. A mistake there is
   locked with them. Its own section 7 says what I am least sure about. The review read
   it (its item 5) and found the layout unpinned (m12); that is fixed.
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
4. **Since the fix run: D-034 and section 14 below.** Eleven choices of mine (a to k)
   were in the new and changed tests. **You decided them on 2026-12-10 (D-035; section
   15):** a, b and c accepted; g changed; the others accepted as written, subject to
   this review. The ones with most weight: capacities of zero are valid; the 64 of a
   hull is counted on its corners; a `det::` function outside its domain must give the
   same result on every platform; the new 32 ulp term of the stepped body point.
5. **Since the fix run 2: D-035 and section 15 below.** One test and one control are
   new and have never run (they have no model): a force, torque or impulse on a
   disabled body is ignored; more than 64 points with a hull of 64 corners or fewer are
   taken. Six choices of mine (a to f of D-035) are in them and you have not seen them.
   **Since then (D-036):** you confirmed a and b, kept the control, answered e (one
   fixed NaN) and replaced f (the review's image inside 4 km). Both have run against
   the reviewer's throwaway engine and against a fake each.
6. **Since the fix run 3: D-036 and section 16 below.** Five tests are new and five
   are changed. Unlike before, they have run past their first engine call: against the
   reviewer's throwaway engine in a scratch folder, not against this project's engine,
   which does not exist. Twelve choices of mine (a to l of D-036) are in them. The ones
   with most weight:
   - an infinity is outside every `det::` function's domain, so `exp(-inf)` and
     `min(1.0, inf)` must be the fixed NaN (choice b). **Replaced by your decision of
     D-037: an infinity is not outside the domain; `exp(-inf)` is 0 and `min(1.0, inf)`
     is 1 (section 17);**
   - three new limits, one of them 8 to 10 times wider than anything measured
     (choice d);
   - the [PROPOSED] rule for a shape attached to a moving body is now in a test that
     gets locked (choice e). **Decided as written by you (D-037);**
   - a force lasts one tick on every body, also one that was put to sleep after the
     call (choice g).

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
| 6 | Shape data; the convex hull of a point set by fixed rules, at most 64 corners; fewer than 4 points, a set with no volume and a hull of more than 64 corners are refused (D-034); a point set of any size whose hull has 64 corners or fewer is taken, and the asset is the hull of all of its points (D-035); the hull asset and its content hash. **The first dependency between crates** | `phys_collision` | unit tests only (the hull is reached through step 8) |
| 7 | Body arrays; the integrator: forces and gravity, damping, position, free rotation by five rational turns or one (`MATH.md` 3.1 to 3.5) | `phys_dynamics` | unit tests only |
| 8 | `PhysError`, `WorldConfig`, handles with generations and free lists, `World::new`, create and destroy, mass recomputed from the shapes, `body_state` and `set_body_state` with the origin and centre-of-mass conversion (C7), every validation | `phys_world` | `at_03_02_sphere_box_capsule_closed_forms`, `at_03_02_hull_and_compound_against_two_oracles`, `at_03_12_bad_numbers_are_refused` |
| 9 | `World::step`: stages 0, 5 (integration only) and 8 of `ARCHITECTURE.md` 5; forces, impulses, torques, which wake a sleeping dynamic body and are ignored on static and kinematic bodies (D-034) and on disabled bodies (D-035); the setters | `phys_world` | `at_03_01_free_fall_matches_the_integrator`, `at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r`, `at_03_04_intermediate_axis_flip`, `at_03_05_free_rotation_keeps_energy_and_momentum`, `at_03_06_orientation_update_accuracy`, `at_03_11_forces_and_impulses`, `at_03_11_force_torque_and_impulse_wake_a_sleeping_body` and `at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored` (both also need `state_hash` and `write_image` of step 10), `at_03_13_damping_is_what_the_document_says` |
| 10 | The schema as one list; `write_image`, `read_image`, `state_hash`, `save_rollback`, `restore_rollback` written from it; `AssetTable`; the loader's validation (`NETCODE.md` 6; no world bound in Phase 3, D-034); `NonFinite` and the poisoned world | `phys_world::snapshot` | `at_03_08_replay_after_restore_gives_the_same_hashes`, `at_03_08_rollback_with_pending_forces_replays_bit_for_bit`, `at_03_08_hash_covers_every_field_of_the_schema`, `at_03_08_image_layout_matches_snapshot_md`, `at_03_12_non_finite_state_poisons_the_world` |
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
and 7) behind this API. **The fix run added no signature and changed none.** It changed
comments only, in `phys_math/src/det.rs`, `phys_world/src/world.rs` and
`phys_world/src/body.rs`, so that they say what D-034 decided. **The fix run 2 did the
same** for D-035, in `phys_world/src/world.rs` only (`register_hull`, the three push
calls, `set_enabled`).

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
| G3.1 math against an independent oracle | `p03_math.rs`: `at_03_03_sin_cos_tan_within_2_ulp`, `at_03_03_inverse_exp_ln_sqrt_within_their_ulp`, `at_03_03_min_max_clamp_follow_the_one_rule`, `at_03_03_quaternion_and_matrix_helpers`, `at_03_03_body_point_moves_at_w_cross_r`. `p03_motion.rs`: `at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r` (fix run, m4), `at_03_06_orientation_update_accuracy`, `at_03_11_forces_and_impulses`, `at_03_11_force_torque_and_impulse_wake_a_sleeping_body` (fix run, D-034), `at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored` (fix run 2, D-035), and since the fix run 3 (D-036) `at_03_11_force_at_a_point_and_torque_turn_the_body` (M2), `at_03_11_force_and_torque_do_not_outlive_their_tick` (m6) and `at_03_11_set_body_state_wakes_as_its_mode_says` (m8). Since the fix run `sqrt` is compared with the root rounded to `f32`, and every other function with the true value and with the rounded value, the larger error counting. Oracle: `support/p03_trig.rs`, the platform's `f64` functions (29 bits finer than an `f32` gap), with its own exact argument reduction for `sin`, `cos` and `tan` (pi to about 300 bits by Machin's formula, in 384-bit fixed point). It calls no engine code |
| G3.2 mass properties | `p03_mass.rs`: `at_03_02_sphere_box_capsule_closed_forms`, `at_03_02_hull_and_compound_against_two_oracles`, `at_03_02_inward_winding_is_refused`, and since the fix run 3 `at_03_02_compound_without_a_destroyed_part` (m1). `p03_motion.rs`, since the fix run 3: `at_03_02_a_part_attached_or_removed_keeps_the_motion` (m2) |
| G3.3 free fall; convergence | `p03_motion.rs`: `at_03_01_free_fall_matches_the_integrator` (four tick rates; explicit Euler rejected in every resolving case); `at_03_06_orientation_update_accuracy` (ten step sizes, error bound in `(w h)^2`) |
| G3.4 flip; momentum and energy | `p03_motion.rs`: `at_03_04_intermediate_axis_flip`, `at_03_05_free_rotation_keeps_energy_and_momentum`. Both also require the error to shrink when the step is halved (`ACCEPTANCE.md` line 161). **Since the fix run 3 (D-036, B1):** in AT-03-04 the engine's largest error must shrink from 60 to 120 Hz, and the reference model's from 60 to 120 and from 120 to 240 Hz; every case is held to its limit at the three rates |
| G3.5 accumulator | `p03_state.rs`: `at_03_07_fixed_step_accumulator` |
| G3.6 hash and first snapshot | `p03_state.rs`: `at_03_08_replay_after_restore_gives_the_same_hashes`, `at_03_08_hash_covers_every_field_of_the_schema`, and since the fix run `at_03_08_rollback_with_pending_forces_replays_bit_for_bit` (M3) and `at_03_08_image_layout_matches_snapshot_md` (m12) |
| G3.7 one math module; hashes equal across CI platforms | `p03_determinism.rs`: `at_03_09_same_hashes_run_against_run`, **and** the CI job `hashes` of `P03-ci.patch` (section 8). Since the fix run the test's file starts with 28 hash lines for each seed over the results of the math module itself (M2), so the job compares the module and not only the scenes. Since the fix run 3 the test also requires, on one computer, that every result outside a function's domain has the bits `0x7FC00000` (D-036). Lint: `cargo clippy --workspace --all-targets --locked -- -D warnings` refuses `std` math in core crates (G2.4). **The lint and the CI job are the only guards against `std` math: no test fails for it on one computer** (R15) |
| E2 earlier tests still pass in debug and release | The two `cargo test` commands above; `python tools/gate/gate.py check --phase 3 --type build`. No acceptance test existed before Phase 3; "earlier" is the gate's self-test (`python tools/gate/selftest.py`, 113 checks) and, from step 2 on, the tests of the steps before |
| E4 save, restore and replay covers every new piece of state | `at_03_08_hash_covers_every_field_of_the_schema` (every field of every record, through the loader), `at_03_08_replay_after_restore_gives_the_same_hashes` (both snapshot kinds) and `at_03_08_rollback_with_pending_forces_replays_bit_for_bit` (both kinds, saved with a force and a torque pending). Limit: `SNAPSHOT.md` 5, "The limit, stated" |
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
- Then, for every seed and at 60 and 120 Hz, each of eight worlds (free fall, flip,
  symmetric top, equal moments, the 50-body flight with forces, a 50-body AT-03-08 world
  with creates, destroys and setters between ticks, the pushed body, and since the fix
  run 3 a world that starts empty with room for 300 bodies): 10 warm-up ticks and 1,000
  more, and the three counts must be `[0, 0, 0]`.
- **Since the fix run 3 (D-036, finding M1):**
  - every step is counted, from the first step of a world. The ten warm-up ticks are
    reported on their own and held to zero like the 1,000 after them. A world is ready
    when `World::new` returns;
  - between steps the test creates and destroys guest bodies in every world, by a
    seeded plan, so that the number of bodies rises to what the world has room for,
    falls and rises again, at least twice in the 1,010 ticks;
  - four models of a step that fills a buffer run on the same plans before any world
    exists. Sized when the world is made: must count nothing. Grown from empty, made
    anew every step, and grown from a room of 16 made earlier: each must be counted.
  - What this is for: the review's two fakes (a buffer behind a lazy static with room
    for 16; a buffer held by the world that starts empty) allocated only in the first
    step or when the world grew, and passed the test as it was.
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
  - **Since the fix run (M2, D-034) the file starts with the math module's own lines:**
    for each seed and each of the 14 functions, one line `at-03-03-det ... fn=<name>
    inputs=<count> hash=<FNV-1a of the result bits>` over the function's AT-03-03 inputs
    and one line `at-03-03-det-outside ...` over inputs outside its domain (**since the
    fix run 4, D-037: `at-03-03-det-edge ...`, over NaNs, the infinities and inputs
    outside its domain**). Both are
    computed twice in the process and compared. The inputs come from
    `support/p03_det_inputs.rs`, which uses the generator's integers and `+ - * /` only.
    Before the engine is called, the test shows on its own models that one result moved
    to the next `f32` changes the line of that function and no other, and that another
    NaN changes none. Measured in the fix run with a module made of `std` calls: Windows
    and wasm32 (under node) differ in 36 of the 84 lines (`sin`, `cos`, `sin_cos`, `tan`,
    `asin`, `acos`, `atan`, `atan2`, `exp`, `ln`; and `atan`, `atan2` outside the domain)
    and agree in every line of `sqrt`, `min`, `max` and `clamp`.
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
  - Fix run: the script needs no change for the math lines, and the patch's diff is
    untouched (a note was added to its head; `git apply --check` still passes in a
    clone). The script, taken out of the patch, exits 0 on six equal files of math lines,
    and 1 when one of the six comes from the other math library or lacks the lines of
    one function.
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
| R7 | AT-03-12's poison case needs a state that turns non-finite in one tick. The image sets position and velocity to `f32::MAX`, so `x + h v` overflows in the first substep. If the loader's rules ever refuse huge finite values, the case cannot be built | `NETCODE.md` line 171 says validation does not judge "whether the state is sensible", so the loader accepts it. A change there is a spec change and yours. **Decided by you on 2026-12-09 (D-034, review finding M1): Phase 3 has no world bound; the test stays as written.** See R12 |
| R12 | **The world bound of Phase 4 against this locked test.** `NETCODE.md` 6 now says that the bound (4 km, D-016) is enforced from Phase 4. A loader that enforces it refuses a body at `f32::MAX`, and `at_03_12_non_finite_state_poisons_the_world` requires that image to load | The Phase 4 plan run proposes another way to poison a world and the change of this test; the unlock is yours (BC-43; STATUS.md, "Reminders by phase"). **Checked in the fix run 2 at your order (D-035, point 7): the test cannot be changed now so that it survives.** A velocity alone, with the body inside 4 km, forces no non-finite state within one tick (section 15). One way for Phase 4 that keeps the body inside 4 km is a pending force of `f32::MAX` on a body lighter than `h` kg; it needs other words than the locked "a huge velocity". **Closed in the fix run 3 (D-036, review 2, finding M3): the second review found an image inside 4 km that a velocity and a gravity scale poison in the first kick. The test uses it at twenty combinations of rate and substep count, the body stays at the origin, and no unlock is planned.** What remains: a later phase that gives `gravity_scale` a range would refuse this image; nothing bounds it today (section 16) |
| R13 | **`Quat::rotate` and `to_mat3` then `mul_vec3` have little room.** The reference model (sums in `f64`, rounded once, the unit quaternion not normalised again) measures 5.239 and 7.479 ulp against the limit of 8, which you kept (D-034). An engine that orders the operations otherwise may measure more | Measure in step 1. Above 8: BLOCKED with the numbers; the limit is not touched |
| R14 | **The 14 "outside the domain" lines of AT-03-09** ask that `det::asin(2)` or `det::exp(NaN)` give the same result on every platform [PROPOSED, D-034]. The ported kernels were not written for such inputs | Give every function a first branch for inputs outside its domain, with a fixed result. If a platform still differs: BLOCKED with the line. **Since the fix run 3 (D-036) the fixed result is prescribed: the NaN with the bits `0x7FC00000`, written as `f32::from_bits`, for every input outside the list of `DETERMINISM.md` 4, an infinity included.** The test checks the bits on one computer, so this no longer waits for CI. **Since the fix run 4 (D-037): an infinity is not outside the domain. The first branch returns the exact limit value where there is one and the fixed NaN otherwise, and it must not hand a NaN argument back. Measured in that run: a test of the input written with float comparisons in front of `x.sqrt()` is removed by the optimizer in release, and the processor's NaN comes out. The branch tests the bits (section 17)** |
| R15 | **A math module made of `std` calls fails no test on one computer** (review 2, finding m3; RUN in the fix run 3: 31 of 31 pass in debug and release). Only two things stop it: the lint list (RUN: Clippy names each of the fake's nine `std` calls as a disallowed method) and the CI job `hashes`, which is not applied and which compares Windows, Linux and macOS only | The build run does not rely on a test here: step 3 and 4 port the routines and the lint stays on. If you want a test to catch it on one computer, the ways are in NOTES.md, BLOCKED B6; each is a decision of yours. **Accepted by you (D-037): "The guards against a std-math det module are the lint and the cross-platform CI comparison (P03-ci.patch, applied when AT-03-09 first passes)." Known limit K20 in STATUS.md** |
| R16 | **Three limits are new and no engine of this project has met them** (D-036, choice d): the angular momentum within 8 ulp and 5 more for each substep; after a shape change the velocity within 8 ulp and the origin within 3. The reviewer's throwaway engine meets them with room (3.06 of 28; 0.91 of 8; 1.00 of 3). **The origin's 3 ulp has the least room** | Measure in the build run. Above a limit: BLOCKED with the numbers; the limit is not touched |
| R17 | **The fixed NaN changes what engine code may pass to `det::`.** `det::min(x, f32::INFINITY)` and `det::clamp(x, 0.0, f32::INFINITY)` return the NaN (D-036, choice b). Code that uses an infinity as "no limit" would poison a world | In the build run no call site passes an infinity; where "no limit" is needed the code branches before the call. If you read "outside its domain" otherwise, the test's list of inputs changes before the lock. **Closed by your decision of D-037: you read it otherwise. `det::min(x, f32::INFINITY)` is `x` and `det::clamp(x, 0.0, f32::INFINITY)` clamps from below only, so an infinity may stand for "no limit". What remains of the risk: `clamp` with `lo > hi` and any NaN argument still give the fixed NaN** |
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
| AT-03-03 | Fixed-point oracle against `f64` library math: 1.1e-16 below `1e6`; identities to 3.3e-16 up to `1e38`. **Fix run:** the rounded root is the `f32` nearest to the true root for all 100,011 inputs of every seed (exact integer check); `f32::sqrt` as a model: 0.000 ulp (limit 0). The reference model of the helpers (sums in `f64`, rounded once), worst of three seeds: `Quat * Quat` 1.999, `Mat3 * Mat3` 2.000, `dot` 1.988, `cross` 1.000 (limit 4); `normalized` and `length` 0.500 (limit 4); `rotate` 5.239, `to_mat3` then `mul_vec3` 7.479, `turned` 1.063 (limit 8). The stepped body with unequal moments: the reference model passes all 2,000 checks of every seed | The right-multiplied derivative in 100.0% of 1,000 cases (limit 90%). **Fix run:** `x * (1 / sqrt(x))` is not the rounded root for 50,985, 51,343 and 51,043 of 100,011 inputs, by up to 2.000 ulp. For the stepped body: the body-frame derivative in 100.0%, turns about the body axes in 99.9% to 100.0%, half the angle in 100.0% of the checks (limit 90%) |
| AT-03-04 | Closed form against RK4 at 0.25 ms steps: 6.6e-11, 6.1e-11 and 6.1e-11 (limit 1e-9; in the plan run 1 ms steps gave 2.6e-9 against a limit of 1e-6, review finding m10). Reference model's worst interval error per seed: 0.18%, 0.34%, 0.29% at 60 Hz; 0.045%, 0.084%, 0.072% at 120 Hz; 0.011%, 0.021%, 0.018% at 240 Hz | Constant angular velocity: 0 flips |
| AT-03-05 | The reference model passes flip bodies, tops and spheres | Explicit Euler, the implicit rule and the body-axis update: each in 100 of 100 flip cases at 60, 120 and 240 Hz, every seed |
| AT-03-06 | The reference model passes all 102 cases per seed | No normalisation (by the length rule) and half the angle (by the angle rule), in every case |
| AT-03-07 | The fixed-tick model agrees on all four host loops | The variable-`dt` loop differs on the three loops that are not 1/60 s |
| AT-03-08 (fix run) | The test's own table of `SNAPSHOT.md` 4 tiles every record; an image the test writes from that table passes its own rule. A model snapshot that keeps the pending force and torque sums passes the pending-commands rule | A schema with the body record reordered and one with a 160-byte body record; seven wrong images (big-endian numbers; orientation before position; a 160-byte body record; the body's origin in place of the centre of mass; force and torque exchanged; a free slot that is not zeros; shape-to-body links that are not the slot numbers); a model snapshot that drops the force or the torque sum, in all 48 runs of every seed, also when its hash does not cover them |
| AT-03-09 (fix run) | Two runs of the math lines over the test's own models are equal | One result of `sin` moved to the next `f32` changes the line of `sin` and none of the other 27; a NaN with other bits changes none |
| AT-03-11 | `f32` reference models of impulse, force and gravity meet 8 ulp | Scalar inertia in all 85, 86 and 88 cases with moments more than 1% apart; the impulse at the centre in 100 of 100 (asserted since the fix run, m7). The wake test has no model: it compares worlds of the engine with each other |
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

## 14. The plan fix run of 2026-12-09: what changed after the test review

The review (`P03-test-REVIEW.md`, commit ba0f362) said FAIL: one blocker, three major
findings, a decision before the lock, twelve minor findings. Your order decided each
(D-034). No tolerance was loosened and no engine code was written.

**The tests: 25, in the same six files; twelve support files (two new).**

| Finding | What changed | Where |
|---|---|---|
| B1 | `det::sqrt` is compared with the true root rounded to `f32`. The test first proves with integer arithmetic that this value is the nearest `f32` for every input, requires `f32::sqrt` to pass as a model, and requires `x * (1 / sqrt(x))` to be rejected | `p03_math.rs`, `support/p03_trig.rs` |
| M1 | No test change (your decision). `NETCODE.md` 6: Phase 3 has no world bound; Phase 4 enforces it | `NETCODE.md`, STATUS.md, R12 above |
| M2 | 28 hash lines for each seed over the results of the 14 math functions, in the hash file before the scene lines | `p03_determinism.rs`, `support/p03_det_inputs.rs` (new) |
| M3 | New test: a save taken with a force and a torque pending, through both snapshot kinds; its control zeroes the saved sums and requires another hash | `p03_state.rs` |
| D1 | Choices a, b, c, i accepted; f accepted with the wake rule. New test for the wake and for static and kinematic bodies | `p03_motion.rs`; D-034 |
| m1 | An error is measured from the true value and from the rounded value; the larger counts. One rule in `DETERMINISM.md` 4; BC-40 for the locked text | `p03_math.rs` |
| m2 | The domain of each function is written down; inputs outside it go to AT-03-09 | `support/p03_det_inputs.rs`, `DETERMINISM.md` 4 |
| m3 | A reference model (sums in `f64`, rounded once) goes through the same judge before the engine, for every helper. The limits are unchanged; 8 ulp on `rotate` is kept (your decision) | `p03_math.rs` |
| m4 | New test: a body with unequal moments, stepped by the engine, moves its points at `w x r` | `p03_motion.rs`, `support/p03_rigid.rs` |
| m5 | The claim "catches std math" is carried by M2's lines; BC-40 for the locked text | |
| m6 | `PUSH_MAX_STEPS = 8` stays; its comment names BC-41, which proposes the range of `N` for the locked text | `p03_motion.rs` |
| m7 | The count of "an impulse at the centre only" is asserted | `p03_motion.rs` |
| m8 | Every bit of a body's `flags` is changed in turn; enabled and asleep must be accepted; `SNAPSHOT.md` 5 says that a refusal counts for links and type bits | `p03_state.rs`, `support/p03_image.rs` |
| m9 | Restitution outside 0 to 1; hulls of 0 to 3 points, with no volume, with 65 corners; capacities above 2^24; capacities of zero | `p03_state.rs` |
| m10 | The oracle's check of itself: RK4 steps of 0.25 ms, limit 1e-9 | `p03_motion.rs` |
| m11 | wasm32 is not run in CI: a known limit in STATUS.md and `DETERMINISM.md` 6 | |
| m12 | New test: `image_schema()` against the test's own table of `SNAPSHOT.md` 4, and the bytes of a small world read with that table | `p03_state.rs`, `support/p03_layout.rs` (new) |

**What I chose inside your order, and you had not seen** (D-034, a to k). **Decided by
you on 2026-12-10 (D-035; section 15 says what each answer changed):**
- a) capacities of zero are valid, and the first create call returns `CapacityExceeded`;
- b) the 64 of a hull is counted on its corners; 65 or more input points with a smaller
  hull are not tested either way;
- c) outside its domain a `det::` function has no prescribed value, must not panic and
  must give the same result on every platform;
- d) "2 ulp" is measured both ways;
- e) the numbers of the stepped body point (32 ulp of `|r|` over `h`; 90%);
- f) a changed type bit in an image may be refused;
- g) a force on a disabled body returns `Ok`, and no test says whether it is stored;
- h) the layout test pins no mass field of a static or a kinematic body except
  `inverse_mass == 0`, and not the direction of the stored principal rotation;
- i) the tighter self-check of the flip oracle;
- j) `PUSH_MAX_STEPS = 8` stays;
- k) `cargo fmt` is run with `--check` only (the rule for every run in STATUS.md).

**What the fix run could not show.** The engine-side half of the four new tests and of
every changed test has never run: each stops at a stub (R11). The review's world-level
fakes (a snapshot that drops pending forces, a loader that drops a flag bit) need a
working `World` and were not built. The math-level fakes were built in a throwaway clone
and behave as they should (the fix run's NOTES.md, Evidence 3:
`git show 9fc8b54:docs/phases/phase-03/NOTES.md`).

## 15. The plan fix run 2 of 2026-12-10: your answers to the fix run's questions

Your answers are D-035. No tolerance was loosened and no engine code was written.

**The tests: 26, in the same six files; twelve support files (none new, none changed).**

| Your answer | What changed | Where |
|---|---|---|
| a) capacities of zero: accepted | Nothing. The test had it | |
| b) "count corners. A game developer passes a mesh's vertices" | The case that D-034 b left open is decided: a point set of any size is taken if its hull has 64 corners or fewer. New control: 133 points with a hull of 8 corners and 128 points with a hull of 64 corners must be taken; a body with the first hull must have the mass properties of the box, within AT-03-02's 1e-4 | `p03_state.rs`, in `at_03_12_bad_numbers_are_refused`; the comment of `register_hull`; `ARCHITECTURE.md` 6 |
| c) outside its domain "the same bits everywhere": accepted | Nothing. `DETERMINISM.md` 4 no longer marks the rule [PROPOSED]. The test counts every NaN as one value, as before (an open question of D-035) | |
| g) "a force on a disabled body is ignored, as for static and kinematic; add a test" | New test `at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored`: 20 bodies for each seed, awake and asleep, the three commands. The call is `Ok`; hash and image do not change; the world equals an untouched twin's while the body stays disabled, when it is enabled again in the same tick or three ticks later, and for three ticks after. Control: the same command on the same body while enabled changes the hash | `p03_motion.rs`; the comments of the three push calls and of `set_enabled`; `ARCHITECTURE.md` 6 |
| d, e, f, h, i, j: accepted as written | Nothing | |
| k) and your answer 4: `cargo fmt` may write on packages that are not locked | The rule in STATUS.md. In this run the formatter found nothing to change | |
| 7) AT-03-12 against the world bound of Phase 4 | **No change of the test.** The check you ordered says no (below) | R12; STATUS.md, row K19 and "Reminders by phase", Phase 4 |

**Why AT-03-12's poison test is not changed.** The locked text asks for "a huge
velocity" and `NonFinite` "on the next step", at the default steps. Measured in a scratch
crate with the tests' own models (NOTES.md, Evidence 3):
- a linear velocity of `f32::MAX` from a start inside 4 km: the position after one tick
  is finite (5.67e36 m at 60 Hz); the first tick that ends non-finite is tick 31, 61 or
  120 at 30, 60 or 120 Hz;
- an angular velocity of `f32::MAX`: the exact result of the rule of `MATH.md` 3.3 is
  finite. Plain `f32` code reports `NonFinite` because `(h |w| / 2)^2` overflows on the
  way; the tests' own reference model of `Quat::turned` and their `f64` model of the
  five turns give a finite state. A test cannot require one of two honest results;
- the one tuned case whose exact result is out of range (a quarter turn that carries
  momentum to an axis of smaller moment) is finite again after one rounding.
So "a huge velocity" with "on the next step" needs the body within one tick's travel of
the largest `f32`, and the test keeps its `f32::MAX`. **The unlock in Phase 4 is
planned** (R12).

**What I chose inside your answers, and you have not seen** (D-035, a to f):
- a) the rule for a disabled body is applied to the three commands; your words name a
  force;
- b) a body that is disabled and asleep stays asleep when it gets a command;
- c) what "ignored" is tested as (the table above);
- d) the control for the hull compares mass properties, and the points inside come
  first in both point sets;
- e) a NaN result outside the domain still counts as one value, where your words are
  "the same bits";
- f) the pending force is named as one way for Phase 4, and not done now.

**What this run could not show.** The new test and the new control have no model, so
nothing of them has run: each stops at `Capacities::default` (R11). The second review
reads them before the lock.

**Since then:** the second review ran both against its own throwaway engine and against
fakes, and section 16 replaces what this section says about AT-03-12 and about a NaN.

## 16. The plan fix run 3 of 2026-12-10: the second test review

The review is `docs/phases/phase-03/P03-test-REVIEW-2.md`: FAIL, with one blocker, three
major findings and eight minor ones. Your decisions are D-036. No tolerance that existed
was loosened, and no engine code was written in the project.

**The tests: 31, in the same six files; twelve support files (none new, five changed).**
The five new tests:

| Test | File | What it pins | Finding |
|---|---|---|---|
| `at_03_11_force_at_a_point_and_torque_turn_the_body` | `p03_motion.rs` | Over a tick of `N` substeps the angular momentum about the centre of mass changes by `N h (r x F + T)`; force and torque in world axes | M2 |
| `at_03_02_compound_without_a_destroyed_part` | `p03_mass.rs` | After `destroy_shape` the body has the mass properties of the shapes that are left; a dead handle returns `InvalidHandle` | m1 |
| `at_03_02_a_part_attached_or_removed_keeps_the_motion` | `p03_motion.rs` | The origin, the rotation and the angular velocity stay; the new centre of mass moves at `v + w x (x_com_new - x_com_old)`; an impulse afterwards acts on the new mass | m2 (and m1) |
| `at_03_11_force_and_torque_do_not_outlive_their_tick` | `p03_motion.rs` | A force or a torque on a body that is put to sleep or disabled before the step is gone after that tick | m6 |
| `at_03_11_set_body_state_wakes_as_its_mode_says` | `p03_motion.rs` | `Wake`, `Keep` and `Auto`, in 30 situations for each body | m8 |

The five changed tests:

| Test | What changed | Finding |
|---|---|---|
| `at_03_04_intermediate_axis_flip` | The engine's shrink check runs from 60 to 120 Hz; the reference model's at all three rates. The model also runs with its state stored as `f32` and must meet every per-case limit | B1 |
| `at_03_10_no_heap_allocation_in_step` | Section 7: every step counted from the first; guest bodies come and go; an eighth world; four buffer models | M1 |
| `at_03_12_non_finite_state_poisons_the_world` | The image: the body's centre of mass at the origin, `linear_velocity.y = -f32::MAX`, `gravity_scale = f32::MAX`; at 30, 60, 120 and 240 Hz, each with the default substep count and with 1, 2, 4 and 8. A model of the first kick runs first; its control is the old kind of image (a velocity alone), which stays finite | M3 |
| `at_03_09_same_hashes_run_against_run` | Every result outside a function's domain must have the bits `0x7FC00000`, in the model and in the engine. Three wrong modules are refused: another NaN, `exp(-inf) = 0`, `min(1, inf) = 1`. **Replaced in the fix run 4 (D-037, section 17): the last two are now the right answers, and the modules that return the NaN there are the ones refused** | m4; your decision on the NaN |
| `at_03_08_hash_covers_every_field_of_the_schema` | An image in which one bit makes a static body kinematic must load, and each seed must hold such a case | m5 |

Also changed: the replay inputs of the state world (`support/p03_scenes.rs`) destroy and
attach shapes, so AT-03-07 to AT-03-10 see those calls too (m1).

**What the build run has to do that it did not have to do before** (each is in a stub's
comment, in `ARCHITECTURE.md` 6 or in `DETERMINISM.md` 4):
- every `det::` function starts with a test of its input and returns
  `f32::from_bits(0x7FC0_0000)` outside its domain, an infinity included (R14, R17).
  **Replaced in the fix run 4 (D-037): an infinity is not included; section 17 has the
  rule as it is now;**
- `apply_force` adds `r x F` with `r` from the centre of mass at the time of the call;
  `apply_torque` takes world axes; both sums are cleared at the end of every tick on
  every body, also on one that was not simulated;
- `create_shape` and `destroy_shape` on a body that moves keep the origin and give the
  new centre of mass the velocity `v + w x (x_com_new - x_com_old)`;
- `set_body_state` does not read the `asleep` field of the state it is given; the wake
  mode decides;
- no buffer is made or grown inside `step()`, not in the first step and not when bodies
  were added since the last one: everything is sized in `World::new` from the
  capacities;
- the loader takes a body whose type bits say kinematic where they said static.

**How the tests were tried, for the first time past their first engine call.** The
reviewer's throwaway engine (`D:\dev\phase-03-evidence\review-2\clone`) was copied to a
scratch folder outside the project. It is not this project's engine and none of it was
copied into the project. Results, in debug and in release (NOTES.md has the table):
- it passes 31 of 31. Before this run's changes it passed 25 of 26 and failed AT-03-04's
  shrink check (B1). Where it was itself wrong: without the NaN rule it fails AT-03-09;
- ten of the review's eleven fakes fail at least one test, and so does each of the
  seventeen fakes this run added. The two fakes of M1 and the two of M2 that passed
  everything in the review now fail;
- **the eleventh, `fake_std_f32`, fails no test** (R15);
- a control: the same engine with a loader that refuses a body beyond 4 km passes 31 of
  31, so AT-03-12 holds with a world bound.

**What I chose inside your decisions, and you have not seen** (D-036, a to l): the bits
of the NaN; that an infinity is outside every function's domain (**you decided
otherwise, D-037**); world axes for force
and torque; three new limits; a test for the [PROPOSED] shape rule; the static body made
kinematic; that a force lasts one tick on every body; what the wake modes do with the
`asleep` field; a world is ready when it is created; the twenty combinations of
AT-03-12; `InvalidHandle` for a dead shape handle; some words in the patch.

**What this run could not show.**
- That a `std` math module fails a test: it does not (R15).
- wasm32, and the comparison across platforms: not run.
- A fake for m5: a loader that refuses every changed type bit cannot be written without
  the original image to compare with.
- **Not pinned by any test:** a force, then sleep, then a wake before the step; how
  `Auto` measures a difference near its limits; the order of kick and turn inside a
  substep for a torque (the momentum rule holds for either).
- Nothing in the project's own engine: it is still stubs.

**The patch for the locked `ACCEPTANCE.md`** is written, at your order:
`docs/phases/phase-03/P03-accept.patch` (your sentence for section 1, and BC-40 to
BC-44). A second file, `P03-accept-more.patch`, holds three proposals you did not order
(BC-46 to BC-48). Both are for you to apply at approval. **Since the fix run 4
(D-037):** the first is rewritten in three places; the second is not applied and is kept
for the Phase 3 gate review to judge.

## 17. The plan fix run 4 of 2026-12-10: your decisions before the lock

Your decisions are D-037. There was no review file. No tolerance was changed and no
engine code was written in the project. **31 tests, as before: none is new, one is
changed** (`at_03_09_same_hashes_run_against_run`), with its support file
`support/p03_det_inputs.rs`; one comment changed in `p03_math.rs`.

**What you decided.**
- B6 is accepted: the lint and the CI comparison are the guards against a `std` math
  module (R15; row K20 of STATUS.md).
- **An infinity is not outside a `det::` function's domain.** Where IEEE 754 or the
  mathematical limit gives an exact result, the function returns it. Only a NaN
  argument, or an input with no defined result, gives the fixed NaN `0x7FC00000`.
- The shape rule of `ARCHITECTURE.md` 6 is decided as written.
- `P03-accept-more.patch` is not applied and is kept for the gate review.
- No third review; the tests are locked after this run.
- During the run: `atan2(±inf, ±inf)` follows IEEE 754 (`±pi/4`, `±3 pi/4`); "inf-inf
  cases" meant the subtraction of infinities.

**The rule, as the test has it** (`DETERMINISM.md` 4 has the table). Three kinds of
input:

| Kind of input | What the function returns | Which test |
|---|---|---|
| A finite input at which the function has a real value | within 2 ulp (`sqrt`: 0 ulp; `min`, `max`, `clamp`: exact) | AT-03-03, unchanged |
| An infinity, and `ln` at a zero, where IEEE 754 or the limit gives an exact result | that result, bit for bit: `exp(-inf) = +0`; `exp(+inf)`, `ln(+inf)`, `sqrt(+inf)` are `+inf`; `ln(±0) = -inf`; `atan(±inf) = ±pi/2` as the nearest `f32`; `atan2` as IEEE 754 lists it; `min`, `max`, `clamp` by the rule of row 9 with an infinity ordered like any number | AT-03-09 |
| A NaN in any argument; `sin`, `cos`, `sin_cos`, `tan` of an infinity; `asin`, `acos` of `\|x\| > 1`; `ln`, `sqrt` of a negative number; `clamp` with `lo > hi` | the NaN with the bits `0x7FC00000`, whatever the sign or payload of a NaN that came in | AT-03-09 |

**What changed in AT-03-09.**
- The oracle `prescribed` (`support/p03_det_inputs.rs`) gives the bits for every edge
  input: the fixed NaN, or the limit value. It is written from the table, not from any
  engine.
- The edge inputs: NaNs with five bit patterns and both infinities in every place of
  every function; the fixed inputs outside a domain of the run 3; 1,000 seeded pairs
  with one infinity; 1,000 seeded `clamp` triples with an infinite bound or value.
  10,580 results for each seed: 6,361 the fixed NaN, 4,219 a limit value.
- Before the engine is called, the test checks its oracle: the four constants for
  `pi/4`, `pi/2`, `3 pi/4` and `pi` are the nearest `f32`; every function has inputs of
  each kind it should have; the platform's `f64` library agrees on the 8,439 edge
  inputs it has a say on. Then ten wrong modules of the test's own are each refused:
  another NaN; the NaN for `exp`, `min` and `sqrt` at an infinity, for `ln(0)` and for
  `atan2` of two infinities; `atan(+inf)` one `f32` too low; `atan2(-1, +inf) = +0`; a
  NaN handed back; an infinite value left unclamped.
- The engine's results at the edge inputs are compared with the oracle, all 32 bits,
  for three seeds.
- The hash line of these inputs is named `at-03-03-det-edge` (it was `-outside`). Still
  28 lines for each seed; `P03-ci.patch` is unchanged.

**What the build run has to do that it did not have to do before.** This replaces the
first item of the list in section 16.
- Every `det::` function tests its input first. A NaN in any argument: return
  `f32::from_bits(0x7FC0_0000)`, never the NaN that came in. An input with no defined
  result: the same. An infinity where the table has a limit value: return that value
  exactly, with its sign.
- `min`, `max` and `clamp` need no branch for an infinity: the rule of row 9 already
  gives the result. Engine code may pass an infinity as "no limit" (R17 is closed).
- **A guard in front of an operation that itself makes a NaN for the guarded inputs is
  written on the bits.** Measured in this run (rustc 1.100.1, x86_64): in a release
  build the optimizer removes `if x.is_nan() || x < 0.0 { return THE_NAN; }` in front
  of `x.sqrt()`, and the processor's NaN comes out (the argument's own bits for a NaN,
  `0xFFC00000` for a negative number); a debug build keeps the guard. The same test on
  `x.to_bits()` with integer comparisons holds in both builds. NOTES.md has the probe's
  output.
- **AT-03-09 sees that fault in a release build only.** The build run runs the
  acceptance tests in release as well as in debug before it calls a function done.

**How the tests were tried.** The scratch copy of the reviewer's throwaway engine (from
`D:\dev\phase-03-evidence\fix-3`), its math module updated to the rule, outside the
project (NOTES.md has the tables):
- it passes 31 of 31 in debug and in release;
- a module that returns the NaN for every infinity fails AT-03-09; so does each of six
  modules that get one limit wrong, a module that hands a NaN back, and the module the
  run 3's tests asked for: in debug and in release;
- the float guard of `sqrt` fails AT-03-09 in release and passes all 31 in debug;
- the run 3's fakes on the changed tests: the two of the NaN rule fail; the 25 of the
  world fail the same tests as before (release only); `fake_std_f32` passes (K20).

**What I chose inside your decisions** (D-037, a to o). Choice a is confirmed by you.
The others you have not seen: which inputs with an infinity have no defined result;
`ln(-0) = -inf`; the signs (`exp(-inf) = +0`, the zero's sign in `atan2`); five NaN
patterns and no NaN handed back; `min`, `max`, `clamp` by row 9 and not by IEEE 754's
`minimum`; the line's name; the check against the platform's library inside the test;
the bit checks kept in AT-03-09; the model's constants passed through `black_box`; the
torque in world axes kept; the three limits of the run 3 kept as written; the fakes of
this run not copied anywhere; the words in the patch.

**What this run could not show.**
- The check of the table against the platform's library on Linux and macOS: it has run
  on Windows only. It runs in CI on the first push, before the test reaches its stub.
- wasm32, and the comparison across platforms: not run.
- That a `std` math module fails a test: it does not (K20, accepted).
- Nothing in the project's own engine: it is still stubs.

**Not answered, and pinned by no test** (question 6 of the run 3; D-037, choice n): a
force, then sleep, then a wake before the step. It is a rule of sleeping and is noted
for the Phase 9 plan run in STATUS.md.

**The run stopped once**, when the guard refused a folder copy in the scratch folder
(NOTES.md, B10). You answered, and gave a rule for copies of a scratch clone (STATUS.md,
"Rules for every run").
```

## 7. Command output (excerpts; full logs are in this phase's logs folder)

### format (exit 0)

```
(no output)
```

### clippy (exit 0)

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.08s
```

### workspace-tests (exit 101)

```
--- failure lines (up to 80) ---
test at_03_10_no_heap_allocation_in_step ... FAILED
thread 'at_03_10_no_heap_allocation_in_step' (23264) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
error: test failed, to rerun pass `-p phys_acceptance --test p03_alloc`
test at_03_09_same_hashes_run_against_run ... FAILED
thread 'at_03_09_same_hashes_run_against_run' (26388) panicked at crates\phys_math\src\det.rs:31:5:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.15s
error: test failed, to rerun pass `-p phys_acceptance --test p03_determinism`
test at_03_02_sphere_box_capsule_closed_forms ... FAILED
test at_03_02_inward_winding_is_refused ... FAILED
test at_03_02_compound_without_a_destroyed_part ... FAILED
test at_03_02_hull_and_compound_against_two_oracles ... FAILED
thread 'at_03_02_sphere_box_capsule_closed_forms' (30320) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_02_inward_winding_is_refused stdout ----
thread 'at_03_02_inward_winding_is_refused' (24784) panicked at crates\phys_math\src\mass.rs:43:5:
not implemented

---- at_03_02_compound_without_a_destroyed_part stdout ----
AT-03-02 destroyed part: seed 0x35eed00000001, 100 compounds, 303 parts destroyed, the first of them neither the first nor the last shape of its body in 49 compounds
thread 'at_03_02_compound_without_a_destroyed_part' (2540) panicked at crates\phys_world\src\config.rs:18:9:
not implemented

---- at_03_02_hull_and_compound_against_two_oracles stdout ----
AT-03-02 hull and compound: seed 0x35eed00000001
thread 'at_03_02_hull_and_compound_against_two_oracles' (31640) panicked at crates\phys_world\src\config.rs:18:9:
not implemented


failures:
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.44s
error: test failed, to rerun pass `-p phys_acceptance --test p03_mass`
test at_03_03_body_point_moves_at_w_cross_r ... FAILED
test at_03_03_min_max_clamp_follow_the_one_rule ... FAILED
test at_03_03_inverse_exp_ln_sqrt_within_their_ulp ... FAILED
test at_03_03_quaternion_and_matrix_helpers ... FAILED
test at_03_03_sin_cos_tan_within_2_ulp ... FAILED
thread 'at_03_03_body_point_moves_at_w_cross_r' (17872) panicked at crates\phys_math\src\types.rs:65:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_03_min_max_clamp_follow_the_one_rule stdout ----
thread 'at_03_03_min_max_clamp_follow_the_one_rule' (2068) panicked at crates\phys_math\src\det.rs:115:5:
not implemented

---- at_03_03_inverse_exp_ln_sqrt_within_their_ulp stdout ----
AT-03-03 asin, acos, atan, atan2, exp, ln, sqrt: seed 0x35eed00000001
thread 'at_03_03_inverse_exp_ln_sqrt_within_their_ulp' (30868) panicked at crates\phys_math\src\det.rs:53:5:
not implemented

---- at_03_03_quaternion_and_matrix_helpers stdout ----
AT-03-03 quaternion and matrix helpers: seed 0x35eed00000001
thread 'at_03_03_quaternion_and_matrix_helpers' (28424) panicked at crates\phys_math\src\types.rs:87:9:
not implemented

---- at_03_03_sin_cos_tan_within_2_ulp stdout ----
AT-03-03 sin, cos, sin_cos, tan: seed 0x35eed00000001
thread 'at_03_03_sin_cos_tan_within_2_ulp' (29188) panicked at crates\phys_math\src\det.rs:31:5:
not implemented


failures:
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.09s
error: test failed, to rerun pass `-p phys_acceptance --test p03_math`
test at_03_11_force_torque_and_impulse_wake_a_sleeping_body ... FAILED
test at_03_06_orientation_update_accuracy ... FAILED
test at_03_11_set_body_state_wakes_as_its_mode_says ... FAILED
test at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored ... FAILED
test at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r ... FAILED
test at_03_11_force_and_torque_do_not_outlive_their_tick ... FAILED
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
thread 'at_03_10_no_heap_allocation_in_step' (30908) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
error: test failed, to rerun pass `-p phys_acceptance --test p03_alloc`
test at_03_09_same_hashes_run_against_run ... FAILED
thread 'at_03_09_same_hashes_run_against_run' (28228) panicked at crates\phys_math\src\det.rs:31:5:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.02s
error: test failed, to rerun pass `-p phys_acceptance --test p03_determinism`
test at_03_02_sphere_box_capsule_closed_forms ... FAILED
test at_03_02_inward_winding_is_refused ... FAILED
test at_03_02_compound_without_a_destroyed_part ... FAILED
test at_03_02_hull_and_compound_against_two_oracles ... FAILED
thread 'at_03_02_sphere_box_capsule_closed_forms' (4472) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_02_inward_winding_is_refused stdout ----
thread 'at_03_02_inward_winding_is_refused' (5536) panicked at crates\phys_math\src\mass.rs:43:5:
not implemented

---- at_03_02_compound_without_a_destroyed_part stdout ----
AT-03-02 destroyed part: seed 0x35eed00000001, 100 compounds, 303 parts destroyed, the first of them neither the first nor the last shape of its body in 49 compounds
thread 'at_03_02_compound_without_a_destroyed_part' (21488) panicked at crates\phys_world\src\config.rs:18:9:
not implemented

---- at_03_02_hull_and_compound_against_two_oracles stdout ----
AT-03-02 hull and compound: seed 0x35eed00000001
thread 'at_03_02_hull_and_compound_against_two_oracles' (2024) panicked at crates\phys_world\src\config.rs:18:9:
not implemented


failures:
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.18s
error: test failed, to rerun pass `-p phys_acceptance --test p03_mass`
test at_03_03_body_point_moves_at_w_cross_r ... FAILED
test at_03_03_min_max_clamp_follow_the_one_rule ... FAILED
test at_03_03_inverse_exp_ln_sqrt_within_their_ulp ... FAILED
test at_03_03_quaternion_and_matrix_helpers ... FAILED
test at_03_03_sin_cos_tan_within_2_ulp ... FAILED
thread 'at_03_03_body_point_moves_at_w_cross_r' (14920) panicked at crates\phys_math\src\types.rs:65:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_03_min_max_clamp_follow_the_one_rule stdout ----
thread 'at_03_03_min_max_clamp_follow_the_one_rule' (27960) panicked at crates\phys_math\src\det.rs:115:5:
not implemented

---- at_03_03_inverse_exp_ln_sqrt_within_their_ulp stdout ----
AT-03-03 asin, acos, atan, atan2, exp, ln, sqrt: seed 0x35eed00000001
thread 'at_03_03_inverse_exp_ln_sqrt_within_their_ulp' (21292) panicked at crates\phys_math\src\det.rs:53:5:
not implemented

---- at_03_03_quaternion_and_matrix_helpers stdout ----
AT-03-03 quaternion and matrix helpers: seed 0x35eed00000001
thread 'at_03_03_quaternion_and_matrix_helpers' (16396) panicked at crates\phys_math\src\types.rs:87:9:
not implemented

---- at_03_03_sin_cos_tan_within_2_ulp stdout ----
AT-03-03 sin, cos, sin_cos, tan: seed 0x35eed00000001
thread 'at_03_03_sin_cos_tan_within_2_ulp' (28560) panicked at crates\phys_math\src\det.rs:31:5:
not implemented


failures:
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.13s
error: test failed, to rerun pass `-p phys_acceptance --test p03_math`
test at_03_11_force_torque_and_impulse_wake_a_sleeping_body ... FAILED
test at_03_06_orientation_update_accuracy ... FAILED
test at_03_11_set_body_state_wakes_as_its_mode_says ... FAILED
test at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored ... FAILED
test at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r ... FAILED
test at_03_11_force_and_torque_do_not_outlive_their_tick ... FAILED
--- end of output ---
AT-03-08 pending commands: seed 0x35eed00000002, 12 cases: a model snapshot that keeps the sums passes; N-oracle: one that drops the force or the torque sum is rejected in all 48 runs, also with a hash that does not cover them
AT-03-08 pending commands: seed 0x35eed00000003, 12 cases: a model snapshot that keeps the sums passes; N-oracle: one that drops the force or the torque sum is rejected in all 48 runs, also with a hash that does not cover them

thread 'at_03_08_rollback_with_pending_forces_replays_bit_for_bit' (23232) panicked at crates\phys_world\src\config.rs:18:9:
not implemented

---- at_03_07_fixed_step_accumulator stdout ----
AT-03-07: seed 0x35eed00000001: fixed ticks agree on 4 host loops; variable dt is rejected on 3
AT-03-07: seed 0x35eed00000002: fixed ticks agree on 4 host loops; variable dt is rejected on 3
AT-03-07: seed 0x35eed00000003: fixed ticks agree on 4 host loops; variable dt is rejected on 3

thread 'at_03_07_fixed_step_accumulator' (30080) panicked at crates\phys_world\src\config.rs:18:9:
not implemented


failures:
    at_03_07_fixed_step_accumulator
    at_03_08_hash_covers_every_field_of_the_schema
    at_03_08_image_layout_matches_snapshot_md
    at_03_08_replay_after_restore_gives_the_same_hashes
    at_03_08_rollback_with_pending_forces_replays_bit_for_bit
    at_03_12_bad_numbers_are_refused
    at_03_12_non_finite_state_poisons_the_world

test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s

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
thread 'at_03_10_no_heap_allocation_in_step' (5236) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
error: test failed, to rerun pass `-p phys_acceptance --test p03_alloc`
test at_03_09_same_hashes_run_against_run ... FAILED
thread 'at_03_09_same_hashes_run_against_run' (228) panicked at crates\phys_math\src\det.rs:31:5:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.27s
error: test failed, to rerun pass `-p phys_acceptance --test p03_determinism`
test at_03_02_sphere_box_capsule_closed_forms ... FAILED
test at_03_02_inward_winding_is_refused ... FAILED
test at_03_02_compound_without_a_destroyed_part ... FAILED
test at_03_02_hull_and_compound_against_two_oracles ... FAILED
thread 'at_03_02_sphere_box_capsule_closed_forms' (28884) panicked at crates\phys_world\src\config.rs:18:9:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_02_inward_winding_is_refused stdout ----
thread 'at_03_02_inward_winding_is_refused' (29852) panicked at crates\phys_math\src\mass.rs:43:5:
not implemented

---- at_03_02_compound_without_a_destroyed_part stdout ----
AT-03-02 destroyed part: seed 0x35eed00000001, 100 compounds, 303 parts destroyed, the first of them neither the first nor the last shape of its body in 49 compounds
thread 'at_03_02_compound_without_a_destroyed_part' (31548) panicked at crates\phys_world\src\config.rs:18:9:
not implemented

---- at_03_02_hull_and_compound_against_two_oracles stdout ----
AT-03-02 hull and compound: seed 0x35eed00000001
thread 'at_03_02_hull_and_compound_against_two_oracles' (13616) panicked at crates\phys_world\src\config.rs:18:9:
not implemented


failures:
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.83s
error: test failed, to rerun pass `-p phys_acceptance --test p03_mass`
test at_03_03_min_max_clamp_follow_the_one_rule ... FAILED
test at_03_03_body_point_moves_at_w_cross_r ... FAILED
test at_03_03_inverse_exp_ln_sqrt_within_their_ulp ... FAILED
test at_03_03_quaternion_and_matrix_helpers ... FAILED
test at_03_03_sin_cos_tan_within_2_ulp ... FAILED
thread 'at_03_03_min_max_clamp_follow_the_one_rule' (26756) panicked at crates\phys_math\src\det.rs:115:5:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_03_03_body_point_moves_at_w_cross_r stdout ----
thread 'at_03_03_body_point_moves_at_w_cross_r' (7148) panicked at crates\phys_math\src\types.rs:65:9:
not implemented

---- at_03_03_inverse_exp_ln_sqrt_within_their_ulp stdout ----
AT-03-03 asin, acos, atan, atan2, exp, ln, sqrt: seed 0x35eed00000001
thread 'at_03_03_inverse_exp_ln_sqrt_within_their_ulp' (2136) panicked at crates\phys_math\src\det.rs:53:5:
not implemented

---- at_03_03_quaternion_and_matrix_helpers stdout ----
AT-03-03 quaternion and matrix helpers: seed 0x35eed00000001
thread 'at_03_03_quaternion_and_matrix_helpers' (24832) panicked at crates\phys_math\src\types.rs:87:9:
not implemented

---- at_03_03_sin_cos_tan_within_2_ulp stdout ----
AT-03-03 sin, cos, sin_cos, tan: seed 0x35eed00000001
thread 'at_03_03_sin_cos_tan_within_2_ulp' (4996) panicked at crates\phys_math\src\det.rs:31:5:
not implemented


failures:
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
error: test failed, to rerun pass `-p phys_acceptance --test p03_math`
test at_03_11_force_torque_and_impulse_wake_a_sleeping_body ... FAILED
test at_03_11_set_body_state_wakes_as_its_mode_says ... FAILED
test at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored ... FAILED
test at_03_11_force_and_torque_do_not_outlive_their_tick ... FAILED
test at_03_06_orientation_update_accuracy ... FAILED
test at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r ... FAILED
--- end of output ---
AT-03-08 pending commands: seed 0x35eed00000002, 12 cases: a model snapshot that keeps the sums passes; N-oracle: one that drops the force or the torque sum is rejected in all 48 runs, also with a hash that does not cover them
AT-03-08 pending commands: seed 0x35eed00000003, 12 cases: a model snapshot that keeps the sums passes; N-oracle: one that drops the force or the torque sum is rejected in all 48 runs, also with a hash that does not cover them

thread 'at_03_08_rollback_with_pending_forces_replays_bit_for_bit' (29252) panicked at crates\phys_world\src\config.rs:18:9:
not implemented

---- at_03_07_fixed_step_accumulator stdout ----
AT-03-07: seed 0x35eed00000001: fixed ticks agree on 4 host loops; variable dt is rejected on 3
AT-03-07: seed 0x35eed00000002: fixed ticks agree on 4 host loops; variable dt is rejected on 3
AT-03-07: seed 0x35eed00000003: fixed ticks agree on 4 host loops; variable dt is rejected on 3

thread 'at_03_07_fixed_step_accumulator' (20868) panicked at crates\phys_world\src\config.rs:18:9:
not implemented


failures:
    at_03_07_fixed_step_accumulator
    at_03_08_hash_covers_every_field_of_the_schema
    at_03_08_image_layout_matches_snapshot_md
    at_03_08_replay_after_restore_gives_the_same_hashes
    at_03_08_rollback_with_pending_forces_replays_bit_for_bit
    at_03_12_bad_numbers_are_refused
    at_03_12_non_finite_state_poisons_the_world

test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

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

- Run type: **plan fix, run 4** (the last before the lock), on your order of 2026-12-10.
  **Finished.** It stopped once, at BLOCKED B10 (the guard refused a folder copy in the
  scratch folder), and went on with your answer. B2, the patch for the locked CI file,
  is open by design and unchanged.
- The session ran out of context once and went on from a summary of its first half.
  Outputs quoted here were read again from the saved files where a file exists. Where
  none exists the text says "from the session's summary".
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`).
  Effort setting: not known to me.
- Date: 2026-12-10. Lock code of the order: 42a011a2a90b. HEAD at the start: 65894e6.
- Your decisions are recorded as D-037 in `docs/DECISIONS.md`.
- The reports before this one: the plan fix run 3,
  `git show 65894e6:docs/phases/phase-03/NOTES.md`; the plan fix run 2,
  `git show ec3d612:docs/phases/phase-03/NOTES.md`; the plan fix run,
  `git show 9fc8b54:docs/phases/phase-03/NOTES.md`; the plan run,
  `git show e9f3b87:docs/phases/phase-03/NOTES.md`.

## Result in three lines

1. Your decision on the infinities is in the spec, in the test's oracle, in the test and
   in the stubs' comments (D-037). 31 tests, as before; none is new and no tolerance
   was changed. In the project all 31 stop at an engine stub with "not implemented", in
   debug and in release, and the gate check says `VERDICT: PLAN: REVIEW THE TESTS`.
2. The reviewer's throwaway engine, updated to the rule in a scratch folder, passes 31
   of 31 in debug and in release. A module that returns the NaN for every infinity
   fails AT-03-09, and so does each of six modules that get one limit wrong, in debug
   and in release.
3. One thing nobody asked for was found: in a release build the optimizer removes the
   natural guard in front of `sqrt`, and another NaN comes out than in debug. The spec
   and the stub's comment say how the build run must write that guard.

## Gate criteria and evidence

A plan run cannot meet a gate item: it writes the tests that will. Against the run 3
only the rows of AT-03-09 changed.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G3.1 to G3.6, E4, E6 | as in the run 3's report; no test of theirs was changed | NOT MET: tests written, no engine |
| G3.7 | `at_03_09_same_hashes_run_against_run` (changed: D-037) and the CI job `hashes` of `P03-ci.patch` | NOT MET: test written; the CI job is not applied (B2) |
| E2 | `cargo test --workspace --locked --no-fail-fast`, the same with `--release` | NOT MET, as a plan run must leave it: the 31 tests fail at stubs (Evidence 2) |
| E5 | the CI job `hashes` (`P03-ci.patch`) | NOT MET: patch not applied (B2). wasm32 is not run in CI (K18) |
| E7 | step 13 of PLAN.md (`tools/bench`) | NOT RUN: nothing to time |
| The plan's own check | `python tools/gate/gate.py check --phase 3 --type plan` | **`PLAN: REVIEW THE TESTS`**, no RED (Evidence 1) |
| In the project all tests fail at stubs | Evidence 2 | 31 of 31, in debug and in release |
| Your proof: the baseline, updated to the rule, passes all tests | Evidence 3 | **Shown.** 31 of 31 in debug and in release |
| Your proof: a fake that returns the NaN for infinities fails | Evidence 4 | **Shown**, in debug and in release |
| Your proof: a fake that gets a limit wrong fails | Evidence 4 | **Shown** for six fakes, in debug and in release |
| No tolerance loosened | "Deviations", last item | No limit was changed |
| No engine code in the project | `git diff --stat -- crates` | one file, `crates/phys_math/src/det.rs`, 83 changed lines, all in comments of stubs |

### Evidence 1: the gate check

Run alone on its own line, once, after the last change to a test file, to a stub and to
every document (only this section, one line of STATUS.md and the commit came after it):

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
        acceptance/tests/support/p03_det_inputs.rs, acceptance/tests/support/p03_host.rs,
        acceptance/tests/support/p03_image.rs, acceptance/tests/support/p03_layout.rs,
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

- The same 18 new protected files as before. This run created no file under
  `acceptance/`; it changed three of the eighteen (`p03_determinism.rs`, `p03_math.rs`,
  `support/p03_det_inputs.rs`).
- The lock code is the one of your order, so no locked file differs from its lock. No
  "Locked files were modified" line was printed.
- The three test commands fail because the 31 tests fail at the stubs (Evidence 2).
  Format and Clippy raised nothing.
- 72 code markers, as before: this run added no stub and removed none.

### Evidence 2: in the project every test fails at a stub, and nowhere else

After the last change to a test file and to a stub's comment, with the output saved in
the scratch folder outside the project:

    $ cargo fmt -p phys_acceptance -- --check                          exit 0, no output
    $ cargo fmt -p phys_math -p phys_world -- --check                  exit 0, no output
    $ cargo clippy --workspace --all-targets --locked -- -D warnings   exit 0
    $ cargo test -p phys_acceptance --locked --no-fail-fast            exit 101
    $ cargo test -p phys_acceptance --locked --no-fail-fast --release  exit 101

(Earlier in the run the formatter's check named three places in the new test code. Each
was changed with the Edit tool; `cargo fmt` did not write. From the session's summary.)

Both test runs, per test binary:

    tests\p03_alloc.rs        0 passed; 1 failed
    tests\p03_determinism.rs  0 passed; 1 failed
    tests\p03_mass.rs         0 passed; 4 failed
    tests\p03_math.rs         0 passed; 5 failed
    tests\p03_motion.rs       0 passed; 13 failed
    tests\p03_state.rs        0 passed; 7 failed

31 tests, 31 panics, each with the message "not implemented". Where each test stops,
the same in debug and in release:

    crates\phys_math\src\det.rs:31:5       at_03_03_sin_cos_tan_within_2_ulp
    crates\phys_math\src\det.rs:31:5       at_03_09_same_hashes_run_against_run
    crates\phys_math\src\det.rs:53:5       at_03_03_inverse_exp_ln_sqrt_within_their_ulp
    crates\phys_math\src\det.rs:115:5      at_03_03_min_max_clamp_follow_the_one_rule
    crates\phys_math\src\mass.rs:43:5      at_03_02_inward_winding_is_refused
    crates\phys_math\src\types.rs:65:9     at_03_03_body_point_moves_at_w_cross_r
    crates\phys_math\src\types.rs:87:9     at_03_03_quaternion_and_matrix_helpers
    crates\phys_world\src\body.rs:72:9     at_03_13_damping_is_what_the_document_says
    crates\phys_world\src\config.rs:18:9   17 tests
    crates\phys_world\src\config.rs:39:9   5 tests
    crates\phys_world\src\snapshot.rs:105:5  at_03_08_image_layout_matches_snapshot_md

(The line numbers in `det.rs` moved against the run 3's report: the comments above the
stubs are longer. Nothing else in the file changed.)

AT-03-09 reaches its stub only after its own checks of the oracle have passed. Its
line, the same in the debug and in the release run:

    AT-03-09 N-oracle, seed 0x35eed00000001: one result of sin moved to the next f32 changes the
    line of sin and no other of the 28; of the model's edge results 6361 are the NaN 0x7fc00000
    (outside a domain) and 4219 are exact limit values; the platform's library confirms 8439 of
    them; 10 wrong modules (another NaN; the NaN for exp, min and sqrt at an infinity, for ln(0)
    and for atan2 of two infinities; atan(+inf) rounded down; atan2(-1, +inf) = +0; a NaN handed
    back; an infinite value left unclamped) are each refused and change one edge line

### Evidence 3: the baseline, updated to the rule, passes all tests

**What was run.** `D:\dev\phase-03-evidence\fix-3` (the reviewer's throwaway engine with
the run 3's 28 fakes) was copied to the session's scratch folder outside the project:
`C:\Users\Andrew\AppData\Local\Temp\claude\s\432038390161\scratchpad\base`. Before the
runs the project's `acceptance/tests` folder was copied over the copy's, and `diff -rq`
of the two printed nothing, then and again at the end of the run. Nothing was copied
the other way. sha256 of the three changed test files, taken in the copy:

    4be419630baf5e5d70a1c3af2ddcc7c1548b17e349e3c93c922075f41ed248cb  acceptance/tests/p03_determinism.rs
    456746ee5f0730236c11121e66ed649b3f53deb38d36c315052b5537d7c4e707  acceptance/tests/p03_math.rs
    47e783c3cdf9620c806a6b072694ea35fda1842c9499c4f7a1b3c9a03bcd996a  acceptance/tests/support/p03_det_inputs.rs

**What I changed in the copy.** Only its math module, `crates/phys_math/src/det.rs`, and
the feature lists of two `Cargo.toml` files. The guards follow D-037: the fixed NaN for
a NaN argument and for an input with no defined result; at an infinity the value of the
platform's `f64` library, which is the limit value. `phys_world` is as it was.

    $ cargo test -p phys_acceptance --locked --no-fail-fast            exit 0
    p03_alloc 1 passed (1.97 s); p03_determinism 1 passed (24.67 s); p03_mass 4 passed (25.82 s);
    p03_math 5 passed (3.48 s); p03_motion 13 passed (6.43 s); p03_state 7 passed (11.02 s)

    $ cargo test -p phys_acceptance --locked --no-fail-fast --release  exit 0
    p03_alloc 1 passed (0.58 s); p03_determinism 1 passed (2.60 s); p03_mass 4 passed (5.93 s);
    p03_math 5 passed (0.24 s); p03_motion 13 passed (1.63 s); p03_state 7 passed (2.08 s)

31 of 31 in debug and in release.

**What the engine's results were checked against** (AT-03-09 alone with
`-- --nocapture --test-threads=1`, on the final test files, in debug and in release;
the same three lines in both):

    AT-03-09 edge inputs: seed 0x35eed00000001: 6361 results outside a domain, all with the bits
      0x7fc00000; 4219 results at an infinity or of ln at a zero, all the exact limit value
    (the same line for the seeds 0x35eed00000002 and 0x35eed00000003)

**The baseline's hash files of the two builds are the same.** `diff` of
`target/tmp/p03-hashes-windows-x86_64-debug.txt` and `...-release.txt` in the copy
prints nothing: 661 lines each, 42 of them `at-03-03-det-edge` lines (14 functions,
three seeds).

**Where the baseline was itself wrong, and what it showed.** My first version of the
updated module passed in debug and failed in release (the tests as they were then,
before the helper `from_prescribed`):

    $ cargo test -p phys_acceptance --locked --no-fail-fast            exit 0     (31 of 31)
    $ cargo test -p phys_acceptance --locked --no-fail-fast --release  exit 101   (30 of 31)
    the math module on an edge input, seed 0x35eed00000001: sqrt[NaN] (argument bits 0xffc00000)
    returned NaN with the bits 0xffc00000; outside its domain a function returns the NaN with
    the bits 0x7fc00000

The module had `guard(x.is_nan() || x < 0.0, x.sqrt())`. With the new rule that guard is
true exactly when `x.sqrt()` is a NaN, and the optimizer removes it. The run 3's guard
(`x.is_finite() && x >= 0.0`) also refused plus infinity and was not removed. A probe of
one file outside the project (`...\scratchpad\nanprobe\probe.rs`; rustc 1.100.1,
`x86_64-pc-windows-msvc`), each function kept out of line, the argument hidden with
`black_box`:

    $ rustc --edition 2024 -O probe.rs     (release)
    in 0xffc00000: a 0xffc00000  b 0xffc00000  c 0x7fc00000  d 0x7fc00000
    in 0x7f800001: a 0x7fc00001  b 0x7fc00001  c 0x7fc00000  d 0x7fc00000
    in 0xffffffff: a 0xffffffff  b 0xffffffff  c 0x7fc00000  d 0x7fc00000
    in 0xbf800000: a 0xffc00000  b 0xffc00000  c 0x7fc00000  d 0x7fc00000
    in 0xffc00000: g (run 3's guard) 0x7fc00000
    $ rustc --edition 2024 probe.rs        (debug)
    every line: a, b, c, d and g 0x7fc00000

- `a`: the root first, then `if x.is_nan() || x < 0.0 { THE_NAN } else { root }`.
- `b`: `if x.is_nan() || x < 0.0 { return THE_NAN; } x.sqrt()`.
- `c`: the same test written on `x.to_bits()` with integer comparisons.
- `d`: the root first, then the result's bits tested.
- `0xbf800000` is `-1.0`. The full output has seven inputs and three more columns
  (`min` with a float test of its arguments, and `x + 1.0` after a NaN test: neither was
  folded).

So a float guard in front of `sqrt` gives one result in debug and another in release,
and hands a NaN argument back. The baseline now tests the bits (form `c`). The float
form is kept as the fake `fake_sqrt_float_test`. `DETERMINISM.md` 4 and the comment of
the `sqrt` stub say it for the build run. Why the optimizer may do this is INFERENCE:
it treats the sign and payload of a NaN that an operation produces as unspecified.

**The test's own model had the same shape** (a prescribed constant or a computed
value). It passed in both builds. I still pass its constants through
`std::hint::black_box` (`from_prescribed`), so that the model returns the bits it means
to whatever a compiler does; the test compares the model with the oracle bit for bit
before the engine is called, so a model that went wrong would fail loudly.

### Evidence 4: the fakes

Each fake is one feature of the scratch copy, run by a script in the scratch folder
that writes one output file for each fake and profile:

    $ cargo test -p phys_acceptance --locked --no-fail-fast --release --features phys_world/<fake>
    $ cargo test -p phys_acceptance --locked --no-fail-fast --features phys_world/<fake>

**The fakes of this run** (written by me in the scratch copy's math module; each is a
few lines). "Fails" means: 30 tests pass and `at_03_09_same_hashes_run_against_run`
fails. The message is the same in debug and in release.

| Your order | Fake | What it does wrong | Release | Debug | First message |
|---|---|---|---|---|---|
| the NaN for infinities | `fake_det_inf_nan` | every function returns the fixed NaN for an infinite argument | fails | fails | "atan[inf] (argument bits 0x7f800000) returned NaN with the bits 0x7fc00000; here IEEE 754 or the limit gives an exact result, 1.5707964 with the bits 0x3fc90fdb, and the function returns it" |
| the same | `run3_module` (`fake_det_inf_nan` with `fake_limit_ln_zero_nan`: the module the run 3's tests asked for) | the NaN at every infinity and for `ln(0)` | fails | fails | the same |
| a limit wrong | `fake_limit_ln_zero_nan` | `ln(0)` is the NaN | fails | fails | "ln[0.0] (argument bits 0x00000000) returned NaN with the bits 0x7fc00000; here ... -inf with the bits 0xff800000" |
| a limit wrong | `fake_limit_atan2_nan` | `atan2` of two infinities is the NaN | fails | fails | "atan2[inf, inf] ... returned NaN with the bits 0x7fc00000; here ... 0.7853982 with the bits 0x3f490fdb" |
| a limit wrong | `fake_limit_atan_down` | `atan(±inf)` is the `f32` below `pi/2` | fails | fails | "atan[inf] ... returned 1.5707963 with the bits 0x3fc90fda; here ... 1.5707964 with the bits 0x3fc90fdb" |
| a limit wrong | `fake_limit_exp_neg_inf` | `exp` returns its argument at an infinity | fails | fails | "exp[-inf] ... returned -inf with the bits 0xff800000; here ... 0.0 with the bits 0x00000000" |
| a limit wrong | `fake_limit_zero_sign` | `atan2(y, +inf)` is `+0` whatever the sign of `y` | fails | fails | "atan2[-0.0, inf] ... returned 0.0 with the bits 0x00000000; here ... -0.0 with the bits 0x80000000" |
| a limit wrong | `fake_limit_clamp_inf` | `clamp` returns an infinite `x` as it is | fails | fails | "clamp[-inf, 0.0, inf] ... returned -inf with the bits 0xff800000; here ... 0.0 with the bits 0x00000000" |
| (mine) | `fake_det_nan_passthrough` | a NaN argument is handed back as it came | fails | fails | "sin[NaN] (argument bits 0xffc00000) returned NaN with the bits 0xffc00000; outside its domain a function returns the NaN with the bits 0x7fc00000" |
| (mine) | `fake_sqrt_float_test` | the guard of `sqrt` as float comparisons (Evidence 3) | fails | **passes: 31 of 31** | release: "sqrt[NaN] (argument bits 0xffc00000) returned NaN with the bits 0xffc00000; ..." |

- **Count:** ten runs with a fake of this run, nine features. Nine fail in debug and in
  release. The tenth fails in release only, and that is the finding of Evidence 3: a
  debug build keeps the guard. The gate check runs both builds.

**The run 3's three fakes of the math module, on the changed tests:**

| Fake | What it does wrong | Release | Debug | First message |
|---|---|---|---|---|
| `fake_det_no_domain` | no NaN rule (the reviewer's module) | fails AT-03-09 | fails AT-03-09 | "sin[NaN] (argument bits 0xffc00000) returned NaN with the bits 0xffc00000; outside its domain ..." |
| `fake_det_other_nan` | one fixed NaN, with the sign bit set | fails AT-03-09 | fails AT-03-09 | "sin[NaN] (argument bits 0x7fc00000) returned NaN with the bits 0xffc00000; ..." |
| `fake_std_f32` | the nine functions are the `f32` std calls, behind the guards | **passes: 31 of 31** | **passes: 31 of 31** | K20 (B6, accepted by you) |
| `fake_std_f32` with `fake_det_no_domain` | the same without the guards | fails AT-03-09 | not run | "sin[NaN] ... returned NaN with the bits 0xffc00000; ..." (the missing rule, not the std calls) |

**The run 3's 25 fakes of the world, and its control.** Your answer at B10 was: "Skip
re-running the 25 world fakes from run 3: their test files are unchanged since 65894e6,
so report them as NOT RUN with that reason." I cannot write NOT RUN for them: the
script that was queued before the guard's refusal had already run all of them, in
release, while the run stood still. I did not run them again, and **in debug they are
NOT RUN**, for your reason: the four test files that judge them (`p03_alloc.rs`,
`p03_mass.rs`, `p03_motion.rs`, `p03_state.rs`) and their support files are byte for
byte those of commit 65894e6. What the release runs gave:

- **Each of the 25 fails, with exit code 101, and fails the same tests as in the run
  3's table** (`git show 65894e6:docs/phases/phase-03/NOTES.md`, Evidence 4):
  `fake_hash_skip` 4 tests (AT-03-09 among them); `fake_ignore_torque` 4;
  `fake_destroy_shape_noop` 3; `fake_sleep_ignore`, `fake_torque_body_frame`,
  `fake_torque_kept` and `fake_destroy_no_recompute` 2 each; the other 18 one test
  each (the six buffer fakes AT-03-10; the four turning fakes the turning test; the
  four poison fakes the poison test; `fake_rollback_drop`, `fake_recentre_keeps_v`,
  `fake_force_kept_while_parked` and `fake_auto_is_keep` their one test).
- **The control `ctl_world_bound`** (a loader that refuses a body beyond 4 km): exit 0,
  31 of 31.
- I compared the names of the failing tests with the run 3's table. I did not compare
  the messages.

### Evidence 5: the sources of the table

Opened on 2026-12-10 through a sub-agent that fetched the pages (the quotations are from
the session's summary of its report):
- cppreference, `atan2`: "If `y` is `±∞` and `x` is `-∞`, `±3π/4` is returned"; "If `y`
  is `±∞` and `x` is `+∞`, `±π/4` is returned".
- cppreference, `log`: "If the argument is ±0, -∞ is returned".
- cppreference, `exp`: "If the argument is -∞, +0 is returned".
- The pages for `atan`, `sqrt`, `sin` and `asin` give `±π/2` for `atan(±∞)`, plus
  infinity for `sqrt(+∞)`, and a NaN for `sin(±∞)` and for `asin` outside `[-1, 1]`
  (read, not quoted word for word here).
- **VERIFIED:** the table of `DETERMINISM.md` 4 is the list that these pages give for
  IEC 60559 arithmetic. **INFERENCE:** that IEEE 754's own text has the same list; it
  was not opened.
- **Not verified word for word:** Unity's `AddTorque` ("Torque vector in world
  coordinates") and `AddRelativeTorque` ("in local coordinates"). The pages redirected
  and the sentences came from a page summary. They are the support for choice k of
  D-037 (the torque's frame) next to `MATH.md` 3.2.
- A second derivation runs inside the test (`check_edge_table`): the platform's `f64`
  library agrees with the table on all 8,439 edge inputs it has a say on, and the four
  constants for `pi/4`, `pi/2`, `3 pi/4` and `pi` are shown to be the nearest `f32`.
  **Run on Windows only before the push** (Evidence 7 has the other systems, if CI
  was read).

### Evidence 6: the two patches apply

In a fresh clone of commit 65894e6 in the scratch folder, with the patch files read from
the project as they are committed with this run:

    b3a745c3e2df01a704f20e749a72a07c1eab9c23d36050da012a191936536299  the file as locked
    $ git apply --check <project>/docs/phases/phase-03/P03-accept.patch         check 1 ok
    $ git apply <project>/docs/phases/phase-03/P03-accept.patch                 apply 1 ok
    0da9e6c6ad73c80af7c3363dca1b6a35c5fa6a84e6c663da458a30c93ec65157  the patched file
    $ git apply --check <project>/docs/phases/phase-03/P03-accept-more.patch    check 2 ok
    $ git apply <project>/docs/phases/phase-03/P03-accept-more.patch            apply 2 ok
    7e1e04dfaafe479ae0c210492d29a0d195770633b438de5c86306407542d5d6e  the patched file
     docs/spec/ACCEPTANCE.md | 85 +++++++++++++++++++++++++++++++++++++------------
     1 file changed, 64 insertions(+), 21 deletions(-)

The checksums are the ones at the top of each patch. The first patch changed in three
places for D-037 (listed at its top; exact words in `docs/research/BRIEF_CHANGES.md`,
BC-40 and BC-44). No word of the second changed; it was moved onto the first. The
locked file was not written.

### Evidence 7: CI on the pushed commit

At the end of this file.

## Review findings handled (fix runs only)

This run had no review file. It carried out your decisions of D-037.

| Your decision | What was done | Evidence |
|---|---|---|
| "B6: accepted. ... Known limit in STATUS.md." | Row K20; B6 closed; PLAN.md, R15 | STATUS.md |
| "Infinity: NOT outside the domain. ..." | `DETERMINISM.md` 4: three kinds of input, the table, the `atan2` list. `support/p03_det_inputs.rs`: `prescribed`, `limit_value`, `atan2_at_infinity`, `outside_domain`, `edge`, `check_edge`. `p03_determinism.rs`: `check_edge_table`, ten wrong modules, the engine's edge results compared bit for bit for three seeds. The hash line is named `at-03-03-det-edge`; `P03-ci.patch` is unchanged | Evidence 2 to 5 |
| "add fakes that return NaN for infinities and that get a limit wrong; show both fail" | Nine fakes in the scratch copy, ten runs | Evidence 4 |
| "show the baseline (updated to this rule) passes all tests" | The scratch copy's math module updated | Evidence 3 |
| "ARCHITECTURE.md 6 shape rule: decided as written; remove [PROPOSED]." | Removed. BC-48 says so | `docs/spec/ARCHITECTURE.md` 6 |
| "Your other NOTES questions: answer the ones you can decide yourself within these rules; list the rest." | D-037, choices k to n; "Questions for the user" below | |
| "P03-accept-more.patch: not applied; keep it for the Phase 3 gate review to judge." | Kept; moved onto the rewritten first patch | Evidence 6 |
| "No third review; the tests are locked after this run." | STATUS.md, "Waiting on" | |
| At B10: "atan2: your reading is right. 'inf-inf cases' meant subtraction of infinities, not atan2. ... Record that in D-037." | D-037, choice a and "The stop at B10"; `DETERMINISM.md` 4. Nothing changed in the tests | |
| At B10: "for copies of a scratch clone, do not use tar on a folder containing protected file names; if a copy is needed, ask me." | STATUS.md, "Rules for every run" | |

## Deviations from the spec or plan

- **From your words, by my reading** (D-037, choices b to j; you have not seen them):
  - Which inputs with an infinity have no defined result: `sin`, `cos`, `sin_cos`,
    `tan` of an infinity; `asin` and `acos` of an infinity; `ln` and `sqrt` of minus
    infinity; `clamp` with `lo > hi`.
  - "min/max/clamp with infinity per IEEE" is read as IEEE's ordering of the
    infinities under the one rule of `DETERMINISM.md` row 9, not as IEEE 754's
    `minimum` operation. With an infinity and a finite number both give the same.
  - `ln(-0)` is minus infinity, as `ln(+0)`. `exp(-inf)` is `+0`.
  - (Choice a, `atan2` of two infinities as IEEE 754 gives it, is confirmed by you.)
- **From your answer at B10:** the 25 world fakes are reported as run in release, not
  as NOT RUN, because they had run (Evidence 4).
- **Beyond your words:**
  - A NaN argument is tried with five bit patterns, and the function must not hand it
    back. The run 3 tried one.
  - The test checks its own table against the platform's `f64` library before the
    engine is called.
  - The hash line's name (`-edge` for `-outside`).
  - The finding about the guard of `sqrt`, and the sentences for the build run that
    follow from it.
- **From `ACCEPTANCE.md`'s letter:** as in the run 3, BC-40 to BC-48. Three places of
  BC-40 and BC-44 are rewritten. None is applied and no test depends on one.
- **Specs changed in this run** (none is locked): `DETERMINISM.md` 4 and 6;
  `ARCHITECTURE.md` 6 (the shape rule's mark; a note on the torque's frame).
- **Engine stubs:** comments only, in `crates/phys_math/src/det.rs`.
- **No tolerance was changed.** At an infinity the test now asks for the exact value
  where it asked for the NaN: another expected value by your decision, not a wider
  limit.

## BLOCKED

### B10. The guard refused a folder copy in the scratch folder (closed by your answer)

- **The command** (one `cd`, first, into the scratch folder outside the project):

      cd "<scratch>" && nproc && mkdir base2 && tar -C base --exclude=./target -cf - . | tar -C base2 -xf - && ls base2 && diff -rq base/acceptance/tests base2/acceptance/tests; ...

- **The guard's words:**

      BLOCKED by guard: 'tar' is used on ., a folder that holds protected files (name the
      files in full, not the folder). A shell command must not write a locked file, and the
      guard cannot tell this one from a command that does. Do not work around this with
      another command, a script or a copy. ... If the file is wrong, or the guard is
      mistaken about this command, stop and report BLOCKED with your evidence.

- **What it was for.** A second copy of the scratch engine without its build folder, so
  that the run 3's world fakes could run at the same time as the new ones.
- **What happened.** The hook refuses before a command starts. Nothing ran: there is no
  folder `base2` (checked with the Glob tool). No project file and no locked file was
  named or touched.
- **Why I stopped.** It was none of the three kinds of slip that your rule lets me redo
  ("a shell edit of a file that is NOT locked, a second cd, or a locked file named in a
  read-only command"), and "Any other refusal ... still stops the run." I made no other
  copy and no second try, wrote this file as a report of the stop, and asked.
- **Your answer:** "Go on without the second copy. ..."; the confirmation for `atan2`;
  and the rule "for copies of a scratch clone, do not use tar on a folder containing
  protected file names; if a copy is needed, ask me." The rule is in STATUS.md.
- **What follows from the rule for this run's scratch engine.** I had thought of
  copying it next to the run 3's, as a folder `fix-4` under `D:\dev\phase-03-evidence`.
  I did not, and I did not ask for it as a need: nothing of the run depends on it. It
  stays in the temp folder (the path is in Evidence 3) until a cleanup. Say so if you
  want it kept, and how.

### B9. A command refused by the guard for a second `cd` (closed under your standing rule)

Early in the run, a command in the scratch folder that cloned the project and applied
the patch in the clone had a second `cd`. The guard refused before anything ran ("'git
apply' can rewrite working files, and the text does not show that no locked file is
among them"; from the session's summary). Nothing was written. The kind of slip: "a
second cd". Redone once as two commands, each with one `cd` first, and the run went on.

### B6. A `std` math module fails no test on one computer (closed: accepted by you)

"B6: accepted. The guards against a std-math det module are the lint and the
cross-platform CI comparison (P03-ci.patch, applied when AT-03-09 first passes)." It is
row K20 in STATUS.md. No test that recognises the fake was written. Run again on the
changed tests: `fake_std_f32` passes 31 of 31 in debug and in release (Evidence 4).

### B2. The cross-platform hash comparison needs a change to the locked CI file (open, unchanged)

- `docs/phases/phase-03/P03-ci.patch`, applied by you "when AT-03-09 first passes on
  this PC in the build run" (D-033, point 14). The build run tells you the moment. To
  apply:

      git apply --check docs/phases/phase-03/P03-ci.patch
      git apply docs/phases/phase-03/P03-ci.patch

  then your lock (one CHANGED line for this file), commit, push.
- This run did not touch the patch file. The renamed line (`at-03-03-det-edge`) needs no
  change of it: its script reads the lines by ` hash=` and ` all=`, and there are 28
  lines for each seed as before.
- Until it is applied nothing compares the systems, and E5 stays NOT MET.

### What the shell wrote in this run

Under `target/` in the project (the build tools); in the scratch folder outside the
project (the copy of the scratch engine and its build folder, two clones for the
patches, output files, two scripts that run the fakes, the probe); and through
`git add`, `git commit` and `git push`. Every file change in the project was made with
the Edit or Write tool. No locked file was written.

### B1, B3 to B5, B7 and B8 (closed)

Their reports are in git: B1 and B3 in `git show e9f3b87:docs/phases/phase-03/NOTES.md`,
B4 and B5 in `git show 9fc8b54:docs/phases/phase-03/NOTES.md`, B7 and B8 in
`git show 65894e6:docs/phases/phase-03/NOTES.md`.

## Known limits

- **The tests have run against one engine, and it is not ours**, as before.
- **In the project no test has run past its first engine call**, as before.
- **`std` math passes every test on one computer** (K20; accepted).
- **AT-03-09 sees a float guard in front of `sqrt` only in a release build.** A debug
  run passes it. The gate check runs both builds.
- **The table of limit values was checked against the platform's library on Windows
  only before the push.** That check is inside the test that gets locked and runs
  before the engine. If the `f64` library of Linux or macOS gave another value for one
  edge input, the test would fail there for a reason that is not the engine's. I expect
  none (INFERENCE: the values are those of the C standard's list for IEC 60559). CI
  shows it on the first push: the line "AT-03-09 N-oracle ... the platform's library
  confirms 8439 of them" is printed in each system's log before the test reaches its
  stub (Evidence 7).
- **Not pinned by any test,** as in the run 3: a force, then sleep, then a wake before
  the step; how `Auto` measures a difference near its limits; the order of kick and
  turn inside a substep for a torque; `destroy_shape` on a body's last shape.
- **NOT RUN:** the run 3's 25 world fakes in debug; `fake_std_f32` with
  `fake_det_no_domain` in debug; wasm32 (K18); the comparison across platforms (B2);
  the gate's self-test (its command names a locked file; this run changed no locked
  file, so that it still passes is INFERENCE).
- **This run's scratch engine and its outputs are in a temp folder** and are gone after
  a cleanup (B10).
- README.md is unchanged: nothing new exists for a user.

## Benchmarks

NOT RUN. A plan run has no engine code to measure.

## Scenes to open

None. There is no viewer before Phase 4.

## What I am least sure about

1. **The check against the platform's library inside a test that gets locked.** It
   guards a table typed by hand. Once the table is locked the check can only fail for a
   platform's reason. I kept it because nothing else had checked the table. Read
   Evidence 7 before you lock: if Linux and macOS print the same line as Windows, the
   doubt is gone for the three systems of CI.
2. **`min`, `max` and `clamp` "per IEEE".** I kept the rule of row 9 and took from IEEE
   only the ordering of the infinities. If you meant IEEE 754's `minimum`, the rule for
   the two zeros would change too, in AT-03-03 as well.
3. **The float guard and the other functions.** I measured `sqrt`, `min` and `x + 1.0`.
   A ported routine of the build run could meet the same folding in another place.
   AT-03-09 in release is what would show it.
4. **`from_prescribed`.** `black_box` is a hint to the compiler, not a promise. The
   model is checked against the oracle in the same test, so a failure would be seen.
5. **The changed test code** (about 700 changed lines in three files) has been read by
   nobody but me, and by your decision there is no third review.
6. **Stopping at B10.** The refused command was not needed, and I read your rule by its
   letter. Your new rule covers this case; a refusal of yet another kind would stop a
   run again.

## Questions for the user

1. **`min`, `max` and `clamp` with an infinity:** the one rule of row 9 with the
   infinities ordered like numbers, as tested now? Meanwhile: yes.
2. **The torque's frame** (question 3 of the run 3): I kept world axes (D-037, choice
   k). Say so before the lock if a torque is meant in the body's axes.
3. **This run's scratch engine** (the baseline updated to the rule, nine fakes, every
   output, the probe): kept next to `fix-3`, or left to the temp folder's cleanup?
   Meanwhile: not copied.
4. **Listed, not answered** (question 6 of the run 3): a force, then sleep, then a wake
   before the step. It is a rule of sleeping and is noted for the Phase 9 plan run in
   STATUS.md. No test pins it.
5. The three new limits of the run 3 (its question 4) are kept as written; the gate
   review judges them with `P03-accept-more.patch` (choice l). Nothing to answer unless
   you want them changed before the lock.

## Plain-language explanation

**The main idea.** A math function can be asked for something that has no answer, like
the square root of minus one, or for something at infinity. In the last run the exam
said: in both cases return one fixed "not a number" value. You decided otherwise for
infinity: where the answer is clear, return it. The exponential of minus infinity is
zero. The arc tangent of infinity is a quarter turn. The smaller of 1 and infinity is 1.
Only a question with no answer at all gets the fixed "not a number": the sine of
infinity, the root of a negative number, or an input that is itself not a number.

So the exam's answer key was rewritten. It now holds a small table of exact answers at
infinity, and the exam compares every bit of the engine's answer with it. To make sure
the table is right, the exam also asks the computer's own math library, which follows
the same international standard, and requires the two to agree before the engine is
even called.

Then the usual experiment: an honest engine must pass and broken ones must fail. The
honest one passes all 31 tests. One broken copy still answers "not a number" at every
infinity. Six get exactly one answer of the table wrong, one of them by the smallest
step a number can take. Each fails.

The experiment also found something nobody had asked about. The honest engine's square
root checked its input the natural way, "is it not a number, or negative?", and then
took the root. In the fast build the compiler noticed that the root is "not a number"
in exactly those cases, removed the check as needless, and the processor's own "not a
number" came out, which has other bits. The slow build kept the check. Two builds, two
results: the very thing this module exists to prevent. The cure is to look at the raw
bits of the input, which the compiler cannot merge with the root. The exam catches the
mistake, but only in the fast build.

Last, why the run stopped once. I wanted a second copy of the experiment folder to run
two things at once. The guard that protects the locked files refused the copy command,
because it could not tell which folder it would write to. Your rule for a refusal of
this kind is to stop and ask, so I did. You said to go on without the copy.

Three questions to check your understanding:
1. Why is `min(1, +inf)` allowed to be 1 now, while `sin(+inf)` is still the fixed
   "not a number"?
2. The square-root guard was correct code. Why did it return different bits in the
   debug and in the release build, and why does a guard written on the bits not?
3. The exam checks its own table against the computer's math library. What does that
   check protect against, and why could it not replace the table?

## Evidence 7: CI on the pushed commit

NOT RUN at the time this file was committed: the commit has to exist before it can be
pushed. I report the run's result to you in the session. Expected, as for the earlier
plan runs: failure at "Tests (debug)" on each of the three systems, on the 31 tests,
each at its stub; Format and Lint pass. That expectation is INFERENCE until the run is
read. **What to look for in each system's log:** the line "AT-03-09 N-oracle ... the
platform's library confirms 8439 of them", printed before the test reaches its stub.
```

## 9. My observations (fill in before uploading)

- Scenes I opened:
- What looked or felt wrong:
- Can I explain this phase's main idea in my own words?:
