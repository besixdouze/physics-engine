# Phase 5 notes (written by Claude Code; rewritten every run)

- Run type: plan fix (2026-12-16), on the test review `P05-test-REVIEW.md` (FAIL, no blocker, four
  major findings) and your order, D-049. The plan run's report is
  `git show e859c11:docs/phases/phase-05/NOTES.md`.
- Model: Claude Fable 5.2. No sub-agents.

## Result in three lines

1. The four major findings are fixed in the tests, in the plan and in the gate's config: 22 Rust
   tests (19 before) and 9 Unity tests (6 before). In the project the Phase 5 tests fail at stubs, as they must.
2. The reviewer's throwaway engine, finished, passes everything in debug, in release and in Unity.
   All 20 of the reviewer's wrong versions that can be built fail now, and so do 22 new ones.
3. Four patches wait for you, then the lock. Four readings of mine need your yes or no (D-049, a to d).

## Review findings handled

| Finding | What was done | Evidence |
|---|---|---|
| **M1** C# that does the physics passes | New Unity scene `AT_05_01_ThePushedSceneMovesAsTheLibrarySays`: 24 tumbling boxes, 240 pushes, 40 new masses, 120 ticks. The same commands go to a second world through the test's own `DllImport`, with the engine's axes and converted numbers. After every tick: equal state hashes, every reported state equal to the bit, Transforms within 1e-5. Half of the commands bypass the package | `PHYS_FAKE_CSHARP_EXACT` passed all 6 tests before; now "FAILED: Transform.position". Nine stronger C# fakes fail too |
| **M2** a small allocation aborts | `at_05_05_the_c_interface_without_memory`: every request, however small, refused inside world, body and shape create, set mass and push. Status 15, nothing changed, no place lost | The review's 12a and 12b: "the process without memory did not get to its end: exit code: 0xc0000409" |
| **M3** a dead world's body is taken | Handles never repeat in a process (PLAN.md 5). `at_05_02_handles_of_destroyed_worlds` with 63 live worlds, and the same in Unity | The plan run's handles fail both: "a body of a world destroyed before round 1" |
| **M4** the gate does not run Unity | `P05-gate-config.patch`: command `unity-tests` from phase 5 on; `run_tests.py` prints the lines of `cargo test`; wider C# patterns | see "The gate with the patches" |
| D-048 point 10 | changed as the review says (D-049, point 4; PLAN.md 9.3, 9.4) | |
| G5.3 | PLAN.md 10: a built Windows player, the size figure with a limit fixed before the spike, both editor builds with changeset and header hashes; "go for the editor only" is not a go | |
| m1 | with M1 | |
| m2 `copy_states` with a wrong kind | **no change needed:** `calls_with_world` gives a body's and a shape's handle to every call that takes a world, `copy_states` among them | `p05_errors.rs`, `at_05_02_bad_handles` |
| m3 misaligned pointers | added: last error, count, the shape's out-handle | `at_05_02_bad_arguments` |
| m4 two faults in one call | new test `at_05_02_two_faults_in_one_call` | a fake that looks at a pointer first fails it |
| m5 timing of `two_calls_at_once` | **not changed:** it fails on the safe side; PLAN.md R9 says what it means | |
| m6 `copy_states` is not probed | **not changed**, said in PLAN.md U6 | |
| m7 pushes on shapes with a set mass | added | `at_05_04_a_set_mass_with_shapes` |
| m8 the 1,000 ns rule | new Unity test `AT_05_01_ATickThatIsNotUnitysIsRefused` | two fakes fail it |
| m9 `reserve` of assets | added | `at_05_05_a_world_without_memory` |
| m10 "one piece" in `huge_worlds` | said in PLAN.md 7 | |
| m11 the C# pattern | widened; RUN on 33 ways to leave a test out | PLAN.md 9.4 |

## Gate criteria and evidence

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G5.1, G5.2 | PLAN.md section 12 names the tests | NOT MET: plan run, they fail at stubs |
| G5.3 | PLAN.md section 10 is the plan of the spike | NOT RUN: build run |
| E1 | your outside gate | NOT RUN: yours |
| E2 | the 55 earlier locked tests, debug and release | MET for the earlier phases |
| E3 | PLAN.md section 12 | every item has a test, a step or a person |
| E4, E5, E6 | `p05_mass`, `p05_determinism`, `p05_alloc` | NOT MET: build run |
| E7, E9, E10, E11 | | NOT RUN: after the build run |
| E8 | "Known limits" below | MET for a plan run; README unchanged, because what exists did not change |

@@RESULTS@@

## The patches, in this order

From the project folder. All of them were applied in this order in a fresh clone of commit 27685d7,
and no two change the same file:

    git apply docs/phases/phase-05/P05-tests.patch
    git apply docs/phases/phase-05/P05-accept.patch
    git apply docs/phases/phase-05/P05-locked.patch
    git apply docs/phases/phase-05/P05-gate-config.patch

Then lock, once. **Later**, in the build run, when the hash test first passes:

    git apply docs/phases/phase-05/P05-ci-hashes.patch

- `P05-tests.patch` (new): eight locked files of `acceptance/`. **No tolerance, range or case count went
  down and no test went away.** One check changed its form: `p05_determinism` compared bodies of two runs
  by slot and generation, which two worlds of one process no longer share; it now compares which body it
  is, in the order the host made them. The state hash still holds slot and generation.
- `P05-accept.patch`: AT-05-01, 02 and 05 say what the new tests do (BC-59).
- `P05-locked.patch`: unchanged.
- `P05-gate-config.patch`: `gate.json` only. `gate.py` does not change, so your outside copy stays right.
- `P05-ci-hashes.patch`: 14 names instead of 13.
- `P05-ci.patch` is applied already (3d4a0d7).

## CI: two things

1. **GitHub did not start the last two jobs of run 49911806297** (commit ab2abce). Its words: "The job
   was not started because recent account payments have failed or your spending limit needs to be
   increased. Please check the 'Billing & plans' section in your settings". Until that is settled, CI may not run at
   all, also for this run's commits. Only you can look at it.
2. In that run macOS got a machine. On Windows, Linux **and macOS** exactly the 19 Phase 5 tests of
   then failed, at stubs, and nothing else. `P05-ci.patch` did its first part as planned in run
   49902360304: "NOT RUN in try 1 of 6: macos-aarch64. This is not a test result." It asked for no other
   try, because Windows and Linux had failed tests. Whether a second try starts by itself is still not seen.

## Deviations from the spec or plan

- **A 14th function, `phys_body_apply_impulse`,** as a stub (D-049 a). Your order asks for pushes through
  the ABI; it had none.
- **The world's identity is not a field of the handle** (D-049 b): 64 bits have no room for one that
  never repeats. It is in the generation, with the same effect.
- The order says the fakes must fail in "all 19 Rust and all Unity tests" of a full honest pass; there
  are 22 and 9 now.

## BLOCKED

None. The guard refused three commands, each a slip of mine, each before anything ran:

| # | Command | What I did then |
|---|---|---|
| 1 | read-only `sed` on the gate's config file | Read |
| 2 | read-only `sed` on a locked support file | Read |
| 3 | a second `cd` before `git apply` in a clone | two commands |

No script file was used to get past a refusal. The scripts in the evidence folder run tests and count lines.

## Known limits

- The throwaway ran on Windows x86_64 only, the Unity tests in 6000.3.9f1 under Mono only.
- The gate check needs Unity from phase 5 on (once the patch is in). Without the editor or the
  licence, or with the test project open, it is RED.
- A Unity test that returns before its first check is found by no tool.
- The gate names the Unity tests under its command, not in the list of locked tests. The lock on their
  files protects them.
- A panic while there is no memory ends the process (INFERENCE; `FFI.md` 4).
- Fake 21 (a ray from inside) cannot be built before Phase 11.

## Benchmarks

NOT RUN. A plan run has nothing to measure.

## Scenes to open

None in this run. The build run makes two (PLAN.md section 12, E10).

## What I am least sure about

1. **The size limit for "go"** (D-049 d). A quarter is my number; nothing in a source says it.
2. **The new scene may be too strict for an honest package that differs in one way:** it asks for
   the reported states to the last bit. A package that keeps them as the library gives them passes; one
   that stores them in another form and back might not.
3. **`std::sync::Mutex` on macOS** may ask for memory at its first lock (UNVERIFIED). The memory test
   would show it there for the first time in CI.
4. **The fakes are mine and the reviewer's.** Two of mine passed at first (PLAN.md 17.1); that is the
   best sign I have that there may be one nobody has thought of.

## Questions for the user

1. D-049, a to d: yes or no for each.
2. When 6000.6.3f1 is installed, please tick "Windows Build Support", or the spike cannot build its player
   there.
3. The GitHub billing message above: is it known to you?

## Left as they were

- Evidence: `D:\dev\phase-05-evidence\plan-fix-1\` (results as text, the scripts, a fresh clone, build
  folders of several GB; you can delete the folder after the lock).
- Two crash dumps of the Unity editor from my fakes 6 and 8 in `%LOCALAPPDATA%\CrashDumps\`:
  `Unity.exe.35728.dmp` and `Unity.exe.25148.dmp`, 34 MB each. You can delete them.

## Plain-language explanation

**The main idea.** A test is only as good as the cheats it catches. The review found a cheat that passed:
C# code that draws the right motion by formula and never looks at what the Rust engine says. For balls that
fly freely that is easy, because their path is a formula. So the new scene has no formula: boxes that
tumble, get pushed and change their weight. A second copy of the scene runs straight in the engine, and
after every tick both must agree to the last digit. The same thinking fixed the handles. A handle is like
a cloakroom ticket; the old design printed the same numbers again for every new evening, so a ticket from
yesterday could fetch somebody else's coat. Now the numbers go on counting and never start again.

Three questions:
1. Why can C# not simply copy the engine's formulas and pass the new scene?
2. Why does the test create 63 worlds that do nothing?
3. A Unity test that is skipped is not a failed test. Why must the gate still be red?
