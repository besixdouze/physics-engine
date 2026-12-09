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
