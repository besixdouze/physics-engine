# Phase 03 notes (written by Claude Code; rewritten every run)

- Run type: **plan fix, run 2** (small), on your answers of 2026-12-10 to the questions
  of the plan fix run. **Finished.** One BLOCKED item is open by design: B2, the patch
  for the locked CI file, unchanged. The guard refused nothing in this run.
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`). Effort
  setting: not known to me.
- Date: 2026-12-10. Lock code of the order: 42a011a2a90b. HEAD at the start: 9fc8b54.
- Your answers are recorded as D-035 in `docs/DECISIONS.md`.
- The reports before this one: the plan fix run,
  `git show 9fc8b54:docs/phases/phase-03/NOTES.md`; the plan run,
  `git show e9f3b87:docs/phases/phase-03/NOTES.md`.

## Result in three lines

1. Your seven answers are recorded (D-035) and carried out. There are 26 acceptance
   tests where there were 25: a force, torque or impulse on a disabled body is ignored
   (new test), and a point set of more than 64 points whose hull has 64 corners or fewer
   is taken (new control in an existing test). No tolerance was loosened and no engine
   code was written.
2. **AT-03-12's poison test is not changed.** The check you ordered says no: with the
   body inside 4 km, a velocity alone does not force a non-finite state within one tick.
   The Phase 4 unlock is recorded in STATUS.md (row K19; "Reminders by phase", Phase 4).
3. All 26 tests compile, pass Clippy and fail at an engine stub with "not implemented",
   in debug and in release. The gate check says `VERDICT: PLAN: REVIEW THE TESTS`, with
   no RED. Not done, and not possible in a plan run: the new test and the new control
   have no model, so nothing of them has run.

## Gate criteria and evidence

A plan run cannot meet a gate item: it writes the tests that will. "Test written" means
the test exists, compiles, and fails only at an engine stub.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G3.1 | `p03_math.rs` (5 tests); in `p03_motion.rs`: `at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r`, `at_03_06_...`, the three `at_03_11_...` | NOT MET: tests written, no engine |
| G3.2 | `p03_mass.rs` (3 tests; not changed by this run) | NOT MET: tests written, no engine |
| G3.3 | `at_03_01_free_fall_matches_the_integrator`, `at_03_06_orientation_update_accuracy` | NOT MET: tests written, no engine |
| G3.4 | `at_03_04_intermediate_axis_flip`, `at_03_05_free_rotation_keeps_energy_and_momentum` | NOT MET: tests written, no engine |
| G3.5 | `at_03_07_fixed_step_accumulator` | NOT MET: test written, no engine |
| G3.6 | the four `at_03_08_...` tests of `p03_state.rs` | NOT MET: tests written, no engine |
| G3.7 | `at_03_09_same_hashes_run_against_run` and the CI job `hashes` of `P03-ci.patch` | NOT MET: test written; the CI job is not applied (B2) |
| E2 | `cargo test --workspace --locked --no-fail-fast`, the same with `--release` | NOT MET, as a plan run must leave it: the 26 new tests fail. No older acceptance test exists; every other test binary of the workspace passes (Evidence 2) |
| E4 | the four AT-03-08 tests; `docs/spec/SNAPSHOT.md` 5 | NOT MET: tests written, no engine |
| E5 | the CI job `hashes` (`P03-ci.patch`) | NOT MET: patch not applied (B2). wasm32 is not run in CI (known limit K18 in STATUS.md) |
| E6 | `at_03_10_no_heap_allocation_in_step` (not changed by this run) | NOT MET: test written, no engine |
| E7 | step 13 of PLAN.md (`tools/bench`) | NOT RUN: nothing to time |
| The plan's own check | `python tools/gate/gate.py check --phase 3 --type plan` | **`PLAN: REVIEW THE TESTS`**, no RED (Evidence 1) |
| New tests fail for the right reason | Evidence 2 | 26 of 26, in debug and in release |
| A new test that already passes | none | nothing to explain |
| Your point 7: can AT-03-12 be met inside 4 km? | Evidence 3 | **No.** The test is unchanged |

### Evidence 1: the gate check

Run alone on its own line, twice: after the last change to a test file and to a stub,
and again after the documents were written (only this paragraph and the commit came
after the second run). Both runs printed the same lines:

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

- The same 18 new protected files as after the plan fix run. This run created no file
  in the project.
- The lock code is the one of your order, so no locked file differs from its lock. No
  "Locked files were modified" line was printed.
- The three test commands fail because the 26 tests fail at the stubs. Format and Clippy
  raised nothing.
- 72 code markers, as before: this run added no stub and removed none.

### Evidence 2: every test fails at a stub, and nowhere else

After the last change to a test file and to a stub, run by hand with the output saved in
the session's scratch folder outside the project:

    $ cargo fmt -p phys_acceptance -- --check                          exit 0, no output
    $ cargo fmt -p phys_world -- --check                               exit 0, no output
    $ cargo fmt --all -- --check                                       exit 0, no output
    $ cargo clippy --workspace --all-targets --locked -- -D warnings   exit 0
        Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.07s
    $ cargo test --workspace --locked --no-fail-fast                   exit 101 (debug)
    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s    p03_alloc
    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.99s    p03_determinism
    test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 24.78s   p03_mass
    test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.07s    p03_math
    test result: FAILED. 0 passed; 9 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.81s    p03_motion
    test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s    p03_state
    error: 6 targets failed:
    $ cargo test --workspace --release --locked --no-fail-fast         exit 101 (release)
    (the same six lines; 0.00 s, 0.33 s, 5.86 s, 0.18 s, 1.11 s, 0.02 s)

(The binary names at the right are added by me.) Every other test binary and doc-test
of the workspace printed `test result: ok. 0 passed; 0 failed`: 16 such lines in each
profile. They hold no tests. The formatter wrote no file: it was run with `--check`
only, and it found nothing to change.

Where each of the 26 tests stops. The list is the same in debug and in release. Counted
with the Grep tool over the two saved outputs: 26 lines "panicked at" in each, all 26 in
`crates\`, and 26 lines `not implemented` in each.

    at_03_01_free_fall_matches_the_integrator                          crates\phys_world\src\config.rs:39:9
    at_03_02_hull_and_compound_against_two_oracles                     crates\phys_world\src\config.rs:18:9
    at_03_02_inward_winding_is_refused                                 crates\phys_math\src\mass.rs:43:5
    at_03_02_sphere_box_capsule_closed_forms                           crates\phys_world\src\config.rs:18:9
    at_03_03_body_point_moves_at_w_cross_r                             crates\phys_math\src\types.rs:65:9
    at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r          crates\phys_world\src\config.rs:18:9
    at_03_03_inverse_exp_ln_sqrt_within_their_ulp                      crates\phys_math\src\det.rs:40:5
    at_03_03_min_max_clamp_follow_the_one_rule                         crates\phys_math\src\det.rs:77:5
    at_03_03_quaternion_and_matrix_helpers                             crates\phys_math\src\types.rs:87:9
    at_03_03_sin_cos_tan_within_2_ulp                                  crates\phys_math\src\det.rs:20:5
    at_03_04_intermediate_axis_flip                                    crates\phys_world\src\config.rs:18:9
    at_03_05_free_rotation_keeps_energy_and_momentum                   crates\phys_world\src\config.rs:18:9
    at_03_06_orientation_update_accuracy                               crates\phys_world\src\config.rs:18:9
    at_03_07_fixed_step_accumulator                                    crates\phys_world\src\config.rs:18:9
    at_03_08_hash_covers_every_field_of_the_schema                     crates\phys_world\src\config.rs:18:9
    at_03_08_image_layout_matches_snapshot_md                          crates\phys_world\src\snapshot.rs:105:5
    at_03_08_replay_after_restore_gives_the_same_hashes                crates\phys_world\src\config.rs:18:9
    at_03_08_rollback_with_pending_forces_replays_bit_for_bit          crates\phys_world\src\config.rs:18:9
    at_03_09_same_hashes_run_against_run                               crates\phys_math\src\det.rs:20:5
    at_03_10_no_heap_allocation_in_step                                crates\phys_world\src\config.rs:18:9
    at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored   crates\phys_world\src\config.rs:18:9   NEW (D-035)
    at_03_11_force_torque_and_impulse_wake_a_sleeping_body             crates\phys_world\src\config.rs:39:9
    at_03_11_forces_and_impulses                                       crates\phys_world\src\config.rs:39:9
    at_03_12_bad_numbers_are_refused                                   crates\phys_world\src\config.rs:18:9   changed (D-035)
    at_03_12_non_finite_state_poisons_the_world                        crates\phys_world\src\config.rs:18:9   not changed
    at_03_13_damping_is_what_the_document_says                         crates\phys_world\src\body.rs:72:9

What the stubs are: `det.rs:20` is `det::sin`, `det.rs:40` `det::asin`, `det.rs:77`
`det::min`; `types.rs:65` is `Quat::rotate` and `types.rs:87` the quaternion product;
`mass.rs:43` is `closed_mesh`; `config.rs:18` is `Capacities::default`, `config.rs:39`
`WorldConfig::default`; `body.rs:72` is `BodyDesc::default`; `snapshot.rs:105` is
`image_schema`. Every one of the 25 older tests stops where it stopped after the plan
fix run. This run changed comments in `phys_world/src/world.rs` only; no line number
above is in that file.

**The new test and the new control print nothing before the engine.** They check values
that only an engine has, so there is no model to run first, and nothing of them has run.
What the other tests show before their stubs is unchanged and is in the plan fix run's
report.

### Evidence 3: your point 7. Can AT-03-12 be met without a position outside 4 km?

**The locked text** (`docs/spec/ACCEPTANCE.md`, AT-03-12): "A world forced into a
non-finite state (a test-only snapshot image with a huge velocity, loaded through the
normal loader) reports `NonFinite` on the next step", at the default steps.

**The rule I held the answer to.** A test may require `NonFinite` only where every
honest engine must end the tick with a value that is not finite. If two honest ways of
coding the same document give different results, the test must not pick one.

**Where and how.** A scratch crate in the session's scratch folder, outside the project
(package `p7`, edition 2024, no dependency, built with the pinned rustc 1.100.1). It
includes the tests' own `support/p03_num.rs` and `support/p03_rigid.rs` by path and
changes neither. Nothing of it is in the project.

    $ cargo run --release 2>&1 | tee run-release.txt

    A. A huge linear velocity alone. MATH.md 3.1 in f32: x += h v, v = f32::MAX, no gravity.
       30 Hz, 4 substeps, start      0 m: after tick 1 x = 1.1343e37 m (finite: true); first tick that ends non-finite: 31
       30 Hz, 4 substeps, start   4000 m: after tick 1 x = 1.1343e37 m (finite: true); first tick that ends non-finite: 31
          the smallest start from which one tick ends non-finite: 3.2894e38 m = 0.9667 of f32::MAX
       60 Hz, 4 substeps, start      0 m: after tick 1 x = 5.6714e36 m (finite: true); first tick that ends non-finite: 61
       60 Hz, 4 substeps, start   4000 m: after tick 1 x = 5.6714e36 m (finite: true); first tick that ends non-finite: 61
          the smallest start from which one tick ends non-finite: 3.3461e38 m = 0.9833 of f32::MAX
      120 Hz, 4 substeps, start      0 m: after tick 1 x = 2.8357e36 m (finite: true); first tick that ends non-finite: 120
      120 Hz, 4 substeps, start   4000 m: after tick 1 x = 2.8357e36 m (finite: true); first tick that ends non-finite: 120
          the smallest start from which one tick ends non-finite: 3.3745e38 m = 0.9917 of f32::MAX
       60 Hz, 1 substeps, start      0 m: after tick 1 x = 5.6714e36 m (finite: true); first tick that ends non-finite: 61
       60 Hz, 1 substeps, start   4000 m: after tick 1 x = 5.6714e36 m (finite: true); first tick that ends non-finite: 61
          the smallest start from which one tick ends non-finite: 3.3461e38 m = 0.9833 of f32::MAX
       60 Hz, 8 substeps, start      0 m: after tick 1 x = 5.6714e36 m (finite: true); first tick that ends non-finite: 60
       60 Hz, 8 substeps, start   4000 m: after tick 1 x = 5.6714e36 m (finite: true); first tick that ends non-finite: 60
          the smallest start from which one tick ends non-finite: 3.3461e38 m = 0.9833 of f32::MAX

    B. A huge angular velocity alone, three equal moments. MATH.md 3.3: one rational turn; w does not change.
      h = 4.166667e-3 s (60 Hz, 4 substeps); |t|^2 = (h |w| / 2)^2 passes f32::MAX at |w| = 8.854e21 rad/s
      w = (100, 0, 0)
        1 plain f32, as MATH.md 3.3 is written:        finite, q = [0.304425, 0.172478, 0.428582, 0.833003]
        2 the tests' reference model of Quat::turned:  finite, q = [0.304425, 0.172478, 0.428582, 0.833003]
        3 f64 sums per helper, divide then normalise:  finite, q = [0.304425, 0.172478, 0.428582, 0.833003]
        4 f64 sums per helper, normalise once:         finite, q = [0.304425, 0.172478, 0.428582, 0.833003]
      w = (1e20, 0, 0)
        1 plain f32, as MATH.md 3.3 is written:        finite, q = [0.877583, -0.384396, 0.256264, -0.128132]
        2 the tests' reference model of Quat::turned:  finite, q = [0.877583, -0.384396, 0.256264, -0.128132]
        3 f64 sums per helper, divide then normalise:  finite, q = [0.877583, -0.384396, 0.256264, -0.128132]
        4 f64 sums per helper, normalise once:         finite, q = [0.877583, -0.384396, 0.256264, -0.128132]
      w = (1e25, 0, 0)
        1 plain f32, as MATH.md 3.3 is written:        NonFinite (|q|^2 = 0e0 in f32)
        2 the tests' reference model of Quat::turned:  finite, q = [0.877583, -0.384396, 0.256264, -0.128132]
        3 f64 sums per helper, divide then normalise:  NonFinite (|q|^2 = 0e0 in f32)
        4 f64 sums per helper, normalise once:         finite, q = [0.877583, -0.384396, 0.256264, -0.128132]
      w = (f32::MAX, 0, 0)
        1 plain f32, as MATH.md 3.3 is written:        NonFinite (|q|^2 = 0e0 in f32)
        2 the tests' reference model of Quat::turned:  finite, q = [0.877583, -0.384396, 0.256264, -0.128132]
        3 f64 sums per helper, divide then normalise:  NonFinite (|q|^2 = 0e0 in f32)
        4 f64 sums per helper, normalise once:         finite, q = [0.877583, -0.384396, 0.256264, -0.128132]
      w = (f32::MAX, f32::MAX, f32::MAX)
        1 plain f32, as MATH.md 3.3 is written:        NonFinite (|q|^2 = 0e0 in f32)
        2 the tests' reference model of Quat::turned:  finite, q = [0.580650, 0.358719, 0.580650, -0.443862]
        3 f64 sums per helper, divide then normalise:  NonFinite (|q|^2 = 0e0 in f32)
        4 f64 sums per helper, normalise once:         finite, q = [0.580649, 0.358719, 0.580649, -0.443862]

    C. A huge angular velocity alone, unequal moments. MATH.md 3.3: five rational turns.
      moments (0.1, 0.2, 0.3) kg m^2, h = 4.166667e-3 s, one substep, orientation: the identity
      principal axes = body axes, w = 0.5 f32::MAX (1, 1, 1)
        the tests' f64 model of the rule, rounded to f32: w' = [1.7014e38, 1.7014e38, 1.7014e38], |q'| = 1.000000000; finite: true
      principal axes tilted,       w = 0.5 f32::MAX (1, 1, 1)
        the tests' f64 model of the rule, rounded to f32: w' = [1.7014e38, 1.7014e38, 1.7014e38], |q'| = 1.000000000; finite: true
      principal axes tilted,       w = (f32::MAX, 0, 0)
        the tests' f64 model of the rule, rounded to f32: w' = [3.4028e38, 1.8889e22, -1.5112e23], |q'| = 1.000000000; finite: true
      principal axes = body axes, w = 0.5 f32::MAX (1, 1, 1)
        plain f32, as MATH.md 3.3 is written:             w' = [NaN, NaN, NaN], q' = [NaN, NaN, NaN, NaN]; finite: false

      The one kind of case I found in which the rule's own result is out of range: a quarter turn about
      axis 3 (rate 2 / h) carries the momentum of axis 2 to axis 1, whose moment is half as large.
        w = (0, 0.9 f32::MAX, 2 / h), exact
          f64 model: w' = [1.3600e23, 6.1251e38, 4.3200e3]; as f32: [1.3600415e23, inf, 4320.0]; finite: false
        the same with the third rate off by 1e-7 of the second (one f32 rounding of a rotation)
          f64 model: w' = [-9.6000e9, 3.0625e38, 4.0834e31]; as f32: [-9600000000.0, 3.0625412e38, 4.0833883e31]; finite: true
        the same with the third rate off by 1e-16 of the second (one f64 rounding)
          f64 model: w' = [-9.6000e18, 3.0625e38, 4.0834e22]; as f32: [-9.6e18, 3.0625412e38, 4.083388e22]; finite: true

    D. Not a velocity: a pending force of f32::MAX. MATH.md 3.1: v' = v + h F / m, v = 0.
       60 Hz, 4 substeps, mass 1 kg (h / m = 0.0042): three f32 orders [1.4178431e36, 1.4178431e36, 1.4178431e36], f64 rounded once 1.4178431e36
       60 Hz, 4 substeps, mass 0.01 kg (h / m = 0.4167): three f32 orders [inf, 1.4178431e38, 1.4178432e38], f64 rounded once 1.4178433e38
       60 Hz, 4 substeps, mass 0.001 kg (h / m = 4.1667): three f32 orders [inf, inf, inf], f64 rounded once inf
      120 Hz, 4 substeps, mass 1 kg (h / m = 0.0021): three f32 orders [7.089215e35, 7.089215e35, 7.089215e35], f64 rounded once 7.089215e35
      120 Hz, 4 substeps, mass 0.01 kg (h / m = 0.2083): three f32 orders [inf, 7.089215e37, 7.089215e37], f64 rounded once 7.0892153e37
      120 Hz, 4 substeps, mass 0.001 kg (h / m = 2.0833): three f32 orders [inf, inf, inf], f64 rounded once inf

(The three cargo lines at the top of the output are left out. The words of the output
are the scratch program's, so they are mine.)

**Read against your question.**
- **A. A linear velocity alone: no.** From a start anywhere inside 4 km the position
  after one tick is finite, and it takes 31, 61 or 120 ticks to pass the `f32` range.
  For one tick to be enough, the start must be within one tick's travel of the largest
  `f32`: at 0.9667 of `f32::MAX` or beyond at 30 Hz, 0.9917 at 120 Hz.
- **B and C. An angular velocity alone: it depends on the coding, so no.** The exact
  result of the rule is finite: a turn by nearly half a revolution, and for equal
  moments `w` does not change at all. Plain `f32` code overflows on the way (`|t|^2`
  becomes infinite and the quaternion comes out as zero), and `MATH.md` 2.2 then gives
  `NonFinite`. Code that sums in `f64` and rounds once stays finite. **The tests' own
  reference model of `Quat::turned` (coding 2) and their own model of the five turns
  are of the second kind.** D-033, point 10, orders sums of products in `f64`; how much
  of the turn that covers is the build run's choice. A test that required `NonFinite`
  here would fail an engine built like the tests' own models.
- **C, the tuned case: no.** One input family has an exact result out of range, and one
  rounding of the third rate brings it back into range. No engine can be required to
  hit it.
- **So the locked words need the position at the top of the `f32` range**, which is what
  `at_03_12_non_finite_state_poisons_the_world` does (position and velocity `f32::MAX`,
  where `x + h v` overflows in the first substep whatever the order). By your
  instruction the test is left as it is and the Phase 4 unlock is recorded.
- **D is for Phase 4, and is not AT-03-12 as written.** A pending force of `f32::MAX` on
  a body of 0.001 kg at the origin gives an infinite velocity in every order of the
  operations I tried and in `f64` rounded once, at 60 and at 120 Hz. With 0.01 kg it
  depends on the order, so the mass must be below `h` kg. It is a force, not "a huge
  velocity", so it needs new words in the locked text. Recorded as a candidate.

**What this does not show.** There is no engine, so B and C compare my codings of the
document and the tests' models, not an engine. Four codings of the equal-moments turn
and two of the five turns are not every possible one. The claim "no velocity-only case
is forced" rests on the argument (the exact result is finite except in the tuned
family) and on these samples; it is not a proof over all inputs.

### Evidence 4: the two point sets of the new control

The control needs point sets whose hull is known without a hull builder. Computed in the
same scratch crate, from the same numbers the test uses:

    $ cargo run --release --bin bowl 2>&1 | tee run-bowl.txt
    mean of the 64 corners (f32): [-0.0234375, -0.0078125, 0.48828125]
    supporting planes through three corners: 712
    the inner point nearest to the surface of the hull is 0.238490 m inside
    the grid point nearest to a face of the box is 0.125000 m inside
    volume of the grid's own hull over the volume of the box: 0.125

- 128 points: the 64 corners of the bowl (all 64 are corners; the plan fix run's test
  has them) and each corner moved halfway to their mean. Every inner point is 0.238 m
  or more inside the hull of the 64, so the hull of the 128 has exactly those 64
  corners.
- 133 points: a grid of 125 points inside a box of 1 m by 1 m by 0.5 m, 0.125 m or more
  from every face, and the box's 8 corners. The hull is the box. The grid's own hull
  has an eighth of the box's volume, so a builder that reads only the first 64 points
  (all of them grid points) gives a body of an eighth of the mass, and the mass
  comparison fails by far more than its 1e-4.

### Evidence 5: CI on the pushed commit

At the end of this file.

## Review findings handled (fix runs only)

This run had no review file. What it handled are your seven answers. "Stub" means: the
test named fails at an engine stub, in debug and in release (Evidence 2).

| Your answer | What was done | Evidence |
|---|---|---|
| 1 a) capacities of zero: accepted | Nothing to change. `ARCHITECTURE.md` 6 no longer marks it [PROPOSED] | the test had it |
| 1 b) "count corners. A game developer passes a mesh's vertices, so counting input points would refuse most real meshes." | Your reason decides what D-034 b left open: a point set of any size is taken if its hull has 64 corners or fewer. New control in `at_03_12_bad_numbers_are_refused`: 133 points (hull of 8 corners) and 128 points (hull of 64 corners) must be taken; a body with the first hull must have the box's mass, centre and principal moments within AT-03-02's 1e-4. The comment of `register_hull`; `ARCHITECTURE.md` 6; BC-43 | Evidence 4. Stub: `config.rs:18`. **Never run: no model** |
| 1 c) "outside its domain, a det:: function gives the same bits everywhere." | Nothing to change in the test. `DETERMINISM.md` 4 no longer marks the rule [PROPOSED]. The test counts every NaN as one value, as before; see "Questions", 1 | |
| 1 g) "a force on a disabled body is ignored, as for static and kinematic; add a test." | New test `at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored` in `p03_motion.rs`: for each seed 20 bodies at 60 or 120 Hz, awake and asleep, each of the three commands. The call returns `Ok`; hash and image are unchanged; the world equals an untouched twin's while the body is disabled, when it is enabled again in the same tick and three ticks later, and for three ticks after. Control: the same command on the same body while enabled changes the hash. Comments of `apply_force`, `apply_impulse`, `apply_torque`, `set_enabled`; `ARCHITECTURE.md` 6; BC-41 | Stub: `config.rs:18`. **Never run: no model** |
| 1 d, e, f, h, i, j, k: "accepted as written, subject to the second review" | Nothing to change. k is replaced by answer 4 | |
| 2 A second review before the lock, in a separate session | STATUS.md, "Waiting on", says what it should read | |
| 3 BC-40 to BC-44 "not now; bundle them into the patch at Phase 3 approval" | No patch written. `BRIEF_CHANGES.md` says so; BC-41 and BC-43 got the words for the two rules of 1 b and 1 g | |
| 4 `cargo fmt` may write on packages that are not locked; never on `phys_acceptance` | STATUS.md, "Rules for every run". In this run the formatter was run with `--check` only and found nothing | Evidence 2 |
| 5 A refused read-only search is redone with Grep or Read, not with a script file | STATUS.md, "Rules for every run"; the older rule that allowed a script file is corrected. In this run no search was refused, and every search was done with the Grep tool | |
| 6 The review checks the [PROPOSED] rule of `ARCHITECTURE.md` 6; PLAN.md is approved with the test lock; the build-only wasm32 step stays | STATUS.md ("Waiting on"; row K18); PLAN.md, head | |
| 7 AT-03-12 and the world bound of Phase 4 | **Checked; the answer is no; the test is not changed.** The planned unlock is in STATUS.md (row K19; "Reminders by phase", Phase 4), PLAN.md (R12, section 15) and BC-43 | Evidence 3 |

## Deviations from the spec or plan

- **From your words, by my reading** (D-035, choices a to f; the second review and you
  have not seen them):
  - Your answer g names "a force". The test and the comments apply it to force, torque
    and impulse, as D-034's rule for static and kinematic bodies does.
  - A body that is disabled and asleep stays asleep when it gets a command. An enabled
    sleeping body wakes (D-034); a disabled one ignores the command altogether.
  - Your answer b asks for nothing new in the tests. I added the control, because "count
    corners" without it was tested only with 64 and 65 points that are all corners, and
    a builder that counted the points given would have passed.
  - Your answer c says "the same bits". The test compares the bits of every result that
    is a number and counts every NaN as one value. Not changed.
- **From `ACCEPTANCE.md`'s letter:** as after the plan fix run (BC-40 to BC-44; none
  applied; no test depends on one). New in this run: AT-03-11 is also tested for a
  disabled body (BC-41), and AT-03-12 for point sets of more than 64 points (BC-43).
- **Engine stubs:** comments only, in `phys_world/src/world.rs`. No signature was added
  or changed.
- **No tolerance was loosened, and none is new.** The control's 1e-4 is AT-03-02's limit
  for a hull, named `DENSE_HULL_REL` with that reason. The new test compares hashes and
  images for equality.

## BLOCKED

### B2. The cross-platform hash comparison needs a change to the locked CI file (open, unchanged)

- **What is blocked.** Gate items G3.7 and E5 ask that hashes are equal across the CI
  platforms. `.github/workflows/ci.yml` is locked.
- **The exact change:** `docs/phases/phase-03/P03-ci.patch`. To apply:

      git apply --check docs/phases/phase-03/P03-ci.patch
      git apply docs/phases/phase-03/P03-ci.patch

  then your lock (one CHANGED line for this file), commit, push.
- **When** (decided by you, D-033, point 14): "when AT-03-09 first passes on this PC in
  the build run". The build run tells you the moment it does.
- **This run:** the patch file is untouched.
- Until it is applied nothing compares the systems, and E5 stays NOT MET.

### This run: none new

The guard refused no command. Every file change in the project was made with the Edit
or Write tool; every search in a project file was made with the Grep or Read tool; the
shell wrote under `target/`, in the scratch folder outside the project, and through
`git add`, `git commit` and `git push`.

### B1, B3, B4 and B5 (closed)

Their reports are in git: B1 and B3 in `git show e9f3b87:docs/phases/phase-03/NOTES.md`,
B4 and B5 in `git show 9fc8b54:docs/phases/phase-03/NOTES.md`. On B5 you answered on
2026-12-10: not a stop, but the redo with a script file was a workaround; the Grep or
Read tool is the right redo (D-035, point 5; STATUS.md, "Rules for every run").

## Known limits

- **The world bound of Phase 4 will collide with a Phase 3 test, and that cannot be
  avoided in Phase 3** (Evidence 3). `at_03_12_non_finite_state_poisons_the_world`
  requires `read_image` to accept a body at `f32::MAX`. A loader that enforces a 4 km
  bound refuses that image, and the test, locked by then, fails. The Phase 4 plan run
  proposes the new way to poison a world; the unlock of the test and the new words for
  the locked AT-03-12 are yours (STATUS.md, row K19 and "Reminders by phase", Phase 4).
- **No test has run past its first engine call.** That holds for all 26. The new test
  and the new control have no model either, so not one line of them has executed; they
  are compiled and linted only. PLAN.md, risk R11, says what the build run does if a
  locked test turns out wrong.
- **The 128-point set is checked for `Ok` only.** The test's own hull oracle
  (`support/p03_mass.rs`, `hull_triangles`) stops on hull points that lie in one plane,
  and the bowl has flat faces. So "the asset is the hull of all of its points" is
  checked on the 133-point box and not on the bowl.
- **The disabled-body test cannot see inside the engine.** It sees the hash, the image
  and the motion after the body is enabled again. A command stored somewhere that is in
  none of the three, and never used, would pass; that is also not a fault a user can see.
- Not tested either way, as before: `apply_force` followed by `set_asleep(true)` in the
  same tick; the mass fields of a static or kinematic body in the image, beyond
  `inverse_mass == 0`. New: `apply_force` followed by `set_enabled(false)` in the same
  tick (whether the stored force survives being disabled).
- **The review's fakes of a `World` are NOT RUN**; the CI comparison has never run;
  wasm32 is not run in CI (K18); the limits of the plan run still hold. All as in the
  plan fix run's report.
- README.md is unchanged: nothing new exists for a user.
- The gate's self-test: NOT RUN by me. Its command names a locked file. This run
  changed no locked file (the gate check's lock code is the order's), so that it still
  passes is INFERENCE; CI runs it only when the tests pass.

## Benchmarks

NOT RUN. A plan run has no engine code to measure.

## Scenes to open

None. There is no viewer before Phase 4.

## What I am least sure about

1. **The new test and the new control have never run and nobody but me has read them.**
   225 added lines in two files that get locked. The three expectations I would check
   first: that a command on a disabled body leaves the *image* unchanged (it forbids
   storing the force at all, also in a place the hash does not cover); that a body both
   disabled and asleep must stay asleep; that the box's `mass::Props` with the centre
   at the box's middle is what `scenes::reported` gives for a hull whose points are
   given with one corner at the origin (I read both helpers; I could not run them
   against an engine).
2. **The answer to your point 7 is "no" by measurement on models, not by proof.**
   Evidence 3 says what it does not show. If the second review finds a velocity-only
   state that every honest engine must turn non-finite in one tick inside 4 km, the
   test can be changed before the lock. I looked for one in three directions and found
   only the ill-conditioned quarter turn.
3. **Whether a huge angular velocity should poison a world at all** is now visibly
   open: plain `f32` code says `NonFinite`, the tests' reference models say "finite".
   No test asks for either. The build run will pick one by how it codes the turn; if
   you want one of them, it needs a rule in `MATH.md` 3.3 and a test.
4. **My reading of answer g for torque and impulse**, and of a sleeping disabled body
   (Deviations). If you meant a force only, the test is too strict and has to change
   before the lock.
5. **The dense hull and Phase 6's builder.** "Any number of points" has no upper limit
   now. A mesh of a million vertices is a valid call; time and memory of the hull
   builder for such a set are not covered by any Phase 3 test.
6. Carried over and unchanged: the "outside the domain" lines (R14), the stepped body
   point's 32 ulp, the small world of the layout test.

## Questions for the user

None of these blocks the second review or the lock. Each has what I did meanwhile.

1. **"The same bits" and a NaN** (your answer c). The test counts every NaN as one
   value: `det::asin(2)` may return any NaN, as long as it is a NaN on every platform.
   Rust and WebAssembly do not fix a NaN's sign and payload. Do you want one fixed NaN
   (for example `f32::NAN`'s bits) required from every function outside its domain?
   That is stricter, costs one branch per function, and changes the test before the
   lock. Meanwhile: left as it is.
2. **Answer g for torque and impulse, and for a body that is disabled and asleep.** I
   read it as: all three commands are ignored, and the body stays asleep. Right?
   Meanwhile: tested that way.
3. **The control for answer b**: wanted? It is my addition. Without it "count corners"
   is tested only with point sets in which every point is a corner. Meanwhile: in.
4. **Phase 4's way to poison a world.** The candidate is a pending force of `f32::MAX`
   on a body lighter than `h` kg (Evidence 3, D). It needs new words in AT-03-12. No
   answer is needed before the Phase 4 plan run; if you already prefer another way,
   say so and I record it.

## Plain-language explanation

**The main idea.** This run turned your answers into the exam's text. Two answers
changed what the engine must do, so each got a question in the exam. First: a body that
is switched off ignores a push completely. The test pushes a switched-off body, then
compares the whole world, byte for byte, with a twin that was never pushed: now, after
some ticks, and after both are switched on again. If anything of the push was kept, the
two worlds differ. Second: a hull may have at most 64 corners, and what is counted are
the corners of the finished hull, not the points the developer handed in. The test
hands in a box's 8 corners together with 125 points inside the box and expects a body
that weighs what the box weighs.

The third part was a check, not a change. One Phase 3 test makes a world "poisoned" by
loading a body that sits at the largest number an `f32` can hold and moves at that
speed, so that one step pushes the position past the end of the number range. Phase 4
will refuse bodies that far out. You asked whether the same test could work with the
body near the origin. It cannot: at the largest speed there is, a body near the origin
needs 61 ticks at 60 Hz to reach the end of the range, and a huge spin does not reach
it at all if the engine does its sums carefully, which is exactly how the tests' own
reference models do them. So the test stays, and Phase 4 has a planned unlock.

Three questions to check your understanding:
1. Why does the disabled-body test compare with an untouched twin after the body is
   enabled again, and not only right after the push?
2. In the hull control, why do the 125 inner points come first in the list, before the
   8 corners?
3. A body at the origin with a linear velocity of `f32::MAX`: why is the world not
   poisoned after one tick, and what would have to be in the image for one tick to be
   enough?

## Evidence 5: CI on the pushed commit

NOT RUN at the time this file was committed: the commit has to exist before it can be
pushed. I report the run's result to you in the session. Expected, as for commit
9fc8b54: failure at "Tests (debug)" on each of the three systems, on the 26 tests, each
at its stub; Format and Lint pass. That expectation is INFERENCE until the run is read.
