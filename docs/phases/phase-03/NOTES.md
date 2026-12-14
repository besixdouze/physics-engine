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
