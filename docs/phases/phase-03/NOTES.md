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
