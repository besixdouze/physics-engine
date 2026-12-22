# Phase 5 notes (written by Claude Code; rewritten every run)

- Run type: plan fix, on the test review `P05-test-REVIEW.md` (FAIL, no blocker, four major
  findings) and your order, D-049. Started on 2026-12-16 and stopped by a usage limit; **resumed
  and finished on 2026-12-22**, on your order of that day. The plan run's report is
  `git show e859c11:docs/phases/phase-05/NOTES.md`.
- Model: Claude Fable 5.2 on both days. No sub-agents.
- Lock code 1d56d4705d2b, at the start and at the end.

## Result in three lines

1. The four major findings are fixed in the tests, in the plan and in the gate's config: 22 Rust
   tests (19 before) and 9 Unity tests (6 before). In the project the Phase 5 tests fail at stubs, as
   they must; the gate check is RED on the 19 of them that are locked, and on nothing else.
2. The proof was run again on 2026-12-22, in one go, on the tests as they are now. The reviewer's
   throwaway engine, finished, passes all 77 acceptance tests in debug and in release and all 9 Unity
   tests. All 20 of the reviewer's wrong versions that can be built fail, and so do the 22 new ones.
3. Four patches wait for you, then the lock. Five readings of mine need your yes or no (D-049, a to
   e). The fifth is new: one place where the test patch makes something happen less often.

## What the resumed session found and did

- **What was there:** D-049, the tests, the patches and PLAN.md (commit 27685d7), and your commit
  9a0091f with a later version of `P05-tests.patch`, PLAN.md 17.1, STATUS.md and these notes, which
  still had a placeholder where the results belong.
- **What was missing:** results for the tests as they are. In the last full run of the wrong
  libraries on 2026-12-16 (its `rust-fakes-debug.txt`) one of them still passed all 22 tests:
  `fake_world_xor`. The tests then changed (the long life of one slot; two tests force their panic
  in a process of their own), and after that the session ran only 7 of the 30 again. No gate check
  was recorded.
- **What I did:** all of the proof again, below; three gate checks; D-049 e; these notes. **No test,
  no patch and no engine file changed on 2026-12-22.** PLAN.md 9.4 and 17.1 have the new numbers.
- **The PC went down once, at 12:39** (Windows' log: "The previous system shutdown at 12:39:43 PM on
  12/22/2026 was unexpected"). It cost one test run that had started some seconds before. I deleted
  its half-written build folder in the evidence folder and started the run again. Nothing in the
  project was touched by it: `git status` was clean afterwards and the clones passed `git fsck`.

## Review findings handled

| Finding | What was done | Evidence |
|---|---|---|
| **M1** C# that does the physics passes | New Unity scene `AT_05_01_ThePushedSceneMovesAsTheLibrarySays`: 24 tumbling boxes, 240 pushes, 40 new masses, 120 ticks. The same commands go to a second world through the test's own `DllImport`, with the engine's axes and converted numbers. After every tick: equal state hashes, every reported state equal to the bit, Transforms within 1e-5. Half of the commands bypass the package | `PHYS_FAKE_CSHARP_EXACT` passed all 6 tests before; now "Failed AT_05_01_ThePushedSceneMovesAsTheLibrarySays: Transform.position". Twelve more wrong C# layers fail too |
| **M2** a small allocation aborts | `at_05_05_the_c_interface_without_memory`: every request, however small, refused inside world, body and shape create, set mass and push. Status 15, nothing changed, no place lost | The review's 12a and 12b: "the process without memory did not get to its end: exit code: 0xc0000409" |
| **M3** a dead world's body is taken | Handles never repeat in a process (PLAN.md 5). `at_05_02_handles_of_destroyed_worlds` with 63 live worlds, and the same in Unity | The plan run's handles fail both: "round 1: the handle 0x000000017f000000 was given out before in this process"; in Unity "a body of a world destroyed before round 1" |
| **M4** the gate does not run Unity | `P05-gate-config.patch`: command `unity-tests` from phase 5 on; `run_tests.py` prints the lines of `cargo test`; wider C# patterns | "The gate with the patches" below |
| D-048 point 10 | changed as the review says (D-049, point 4; PLAN.md 9.3, 9.4) | |
| G5.3 | PLAN.md 10: a built Windows player, the size figure with a limit fixed before the spike, both editor builds with changeset and header hashes; "go for the editor only" is not a go | |
| m1 | with M1 | |
| m2 `copy_states` with a wrong kind | **no change needed:** `calls_with_world` gives a body's and a shape's handle to every call that takes a world, `copy_states` among them | `p05_errors.rs`, `at_05_02_bad_handles` |
| m3 misaligned pointers | added: last error, count, the shape's out-handle | `at_05_02_bad_arguments` |
| m4 two faults in one call | new test `at_05_02_two_faults_in_one_call` | a fake that looks at a pointer first fails it: "no world: step, null" |
| m5 timing of `two_calls_at_once` | **not changed:** it fails on the safe side; PLAN.md R9 says what it means | |
| m6 `copy_states` is not probed | **not changed**, said in PLAN.md U6 | |
| m7 pushes on shapes with a set mass | added | `at_05_04_a_set_mass_with_shapes` |
| m8 the 1,000 ns rule | new Unity test `AT_05_01_ATickThatIsNotUnitysIsRefused` | two fakes fail it: "a tick -1001 ns away" |
| m9 `reserve` of assets | added | `at_05_05_a_world_without_memory` |
| m10 "one piece" in `huge_worlds` | said in PLAN.md 7 | |
| m11 the C# pattern | widened | "The gate with the patches" below |

## Gate criteria and evidence

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G5.1, G5.2 | PLAN.md section 12 names the tests | NOT MET: plan run, they fail at stubs |
| G5.3 | PLAN.md section 10 is the plan of the spike | NOT RUN: build run |
| E1 | your outside gate | NOT RUN: yours |
| E2 | the gate check; the 55 earlier locked tests, debug and release | NOT MET: the gate check is RED on the 19 locked p05 tests, which fail at stubs. MET for the earlier phases: their 55 tests pass, also with `P05-locked.patch` applied (below) |
| E3 | PLAN.md section 12 | every item has a test, a step or a person |
| E4, E5, E6 | `p05_mass`, `p05_determinism`, `p05_alloc` | NOT MET: build run |
| E7, E9, E10, E11 | | NOT RUN: after the build run |
| E8 | "Known limits" below | MET for a plan run; README unchanged, because what exists did not change |

## The proof, all RUN on 2026-12-22

**Where.** Two clones of commit 9a0091f in this session's scratch folder, both with the four patches
applied. `fresh` has nothing else: it is the project as it will be after you apply them. `throwaway`
has, over that, the 18 files of the throwaway engine (the reviewer's, finished on 2026-12-16; none of
them is a test). By SHA-256, no file under `acceptance/`, no Unity test and not `run_tests.py` differs
between the two. The raw output is in `D:\dev\phase-05-evidence\plan-fix-2\`.

| What | Command | Result | File there |
|---|---|---|---|
| the throwaway, every acceptance test, debug | `cargo test -p phys_acceptance --locked --no-fail-fast` | **77 passed, 0 failed, 0 ignored, 0 filtered out**; exit code 0 | `honest-debug.txt` |
| the same, release | the same with `--release` | **77 passed, 0 failed, 0 ignored, 0 filtered out**; exit code 0 | `honest-release.txt` |
| its hash files, debug against release | `cmp` | identical: 661 lines (Phase 3), 391 (Phase 4), 169 (Phase 5) | `target\tmp\` |
| the throwaway, the Unity tests | the project's `run_tests.run()`, both platforms | **EditMode 5 of 5, PlayMode 4 of 4**; Unity's exit code 0 twice | `unity-honest.txt` |
| 30 wrong libraries, the seven `p05` files, debug | `rust_fakes.py` | **30 of 30 fail**; the honest one passes 22 of 22 in the same run | `rust-fakes-debug.txt` |
| the same, release | | **30 of 30 fail**, each on the same tests as in debug; honest 22 of 22 | `rust-fakes-release.txt` |
| 13 wrong C# layers, both Unity platforms | `unity_fakes.py` | **13 of 13 fail**, each on a check of a test, none on a compile error | `unity-fakes-cs.txt` |
| 19 of the wrong libraries in Unity | | 17 fail; `fake_world_xor` and `fake_world_16_bits` pass there and fail in Rust, as PLAN.md 17.1 says they must; the honest one passes after them | `unity-fakes-rust.txt` |
| the project with the patches, at stubs | the gate check of the clone `fresh` | `cargo test --workspace`: 340 passed, 22 failed. Acceptance: 55 passed, 22 failed, in debug and in release. Unity: 0 passed, 9 failed. Nothing ignored or filtered out anywhere | `gate-fresh-clone\` |
| the project itself, the Unity tests | `python integrations/unity/run_tests.py` | 0 of 9 pass; exit code 1 | `project-unity-stubs.txt` |

- **The throwaway's numbers in Unity:** the pushed scene, "24 bodies, 120 ticks, 240 pushes, 40 new
  masses; largest difference between a Transform and the library: position 0, rotation 5.960464E-08
  (allowed 1E-05)". The scene of tilted spins: "position 3.635883E-06, rotation 6.556511E-07, angular
  velocity 0, velocity 2.980232E-08 (allowed 1E-05)".
- **How the 22 fail at stubs:** 18 at `not implemented: Phase 5 build run: …` (`phys_world_create`
  12 times, `create_body with a set mass` 2, `World::set_body_mass` 2, `phys_abi_version` 1,
  `convert::rotation` 1), five of them inside the process they start. The 4 of `p05_memory` end as the
  process ends: "memory allocation of 30 bytes failed", exit code 0xc0000409. The three new tests are
  among the 18: `two_faults_in_one_call` and `handles_of_destroyed_worlds` at `phys_world_create`;
  `the_c_interface_without_memory` is one of the 4.
- **How the 9 Unity tests fail at stubs:** eight with `NotImplementedException: Phase 5 build run: …`
  (`phys_world_create`, `phys_abi_version`, `PhysWorldBehaviour.Awake`); the tick test with "Expected:
  <PhysicsEngine.PhysException> But was: <System.NotImplementedException: Phase 5 build run:
  PhysWorldBehaviour.World".
- **The earlier tests:** all 55 earlier locked tests pass in debug and in release with
  `P05-locked.patch` applied, on today's engine; so do the 285 unit tests.
- **The wrong versions, counted:** the reviewer's 20 that can be built are 17 libraries (12 is two of
  them) and 4 C# layers; the 22 new ones are 13 libraries and 9 C# layers. PLAN.md 17.1 has the table
  of which test catches which.
- **Two wrong libraries end the Unity editor**, as they should (no guard; an index not checked):
  "EditMode: Unity's exit code is 3221226505", no results file, five tests "filtered out", FAILED.
- **One fake took long:** without the busy flag, `two_calls_at_once` ran 553 s in debug before it said
  "201376 steps accepted, 0 refused with Busy" (70 s in release). It ran beside two other jobs.

## The gate check of the project

RUN on 2026-12-22 from 13:35 to 13:58, alone in its command, on commit f285e65 with the documents of
this run being written beside it (the check reads none of them but these notes):

    python tools/gate/gate.py check --phase 5 --type plan

VERDICT: RED

    [red] Locked test p05_alloc::e6_the_calls_of_every_frame_allocate_nothing in 'acceptance-debug': FAILED
    ... one line for each of the 19 locked p05 tests, in debug and in release (38 lines)
    [warn] Command 'workspace-tests' failed with exit code 101 (can be expected in a plan run; read the output)
    [warn] Command 'acceptance-debug' failed with exit code 101 (can be expected in a plan run; read the output)
    [warn] Command 'acceptance-release' failed with exit code 101 (can be expected in a plan run; read the output)
    [warn] 35 code markers to read (see the marker list)
    Lock code: 1d56d4705d2b

- **It is RED because the Phase 5 tests are in the lock record and fail at stubs,** as the review
  saw (M4). Nothing of this run can make it green: the tests pass in the build run, or not at all.
- **No other red line.** No locked file is modified. Format and Clippy pass. From the logs:
  `workspace-tests` 340 passed, 19 failed; `acceptance-debug` 55 passed, 19 failed;
  `acceptance-release` 55 passed, 19 failed; nothing ignored, nothing filtered out. The 19 are the
  p05 tests as they are locked, and no other test fails.
- The Unity tests are not in this check: the project's gate config is still the one without
  `P05-gate-config.patch`.
- What it printed and its five logs are also in `D:\dev\phase-05-evidence\plan-fix-2\gate-project\`.

## The gate with the patches (M4)

Two gate checks in the clones, with `tools/gate/gate.json` as `P05-gate-config.patch` makes it.

**1. The clone `fresh` (the project's stubs), as a plan run.** This is what you will see between
applying the patches and locking:

    running unity-tests: python integrations/unity/run_tests.py
    VERDICT: RED
      [red] Locked files were modified: acceptance/tests/p04_image.rs, ... (the 13 files of the patches)
      [red] Locked test p05_alloc::e6_the_calls_of_every_frame_allocate_nothing in 'acceptance-debug': FAILED
      ... the same for the 19 p05 tests of the lock record, in debug and in release (38 lines)
      [approval] New protected files need your review: ... (19 files: the Unity tests, run_tests.py,
                 manifest.json, ProjectVersion.txt)
      [warn] Command 'workspace-tests' failed with exit code 101 (can be expected in a plan run; read the output)
      [warn] Command 'acceptance-debug' failed with exit code 101 (...)
      [warn] Command 'acceptance-release' failed with exit code 101 (...)
      [warn] Command 'unity-tests' failed with exit code 1 (can be expected in a plan run; read the output)
      [warn] 39 code markers to read (see the marker list)
    Lock code: 1d56d4705d2b

- No earlier locked test is red. No line says "ignored" or "filtered out". No line says "forbidden
  code markers", so the new C# patterns are quiet on the project's own files.
- The first red line goes away with your lock. **The 38 lines stay until the build run**, then for
  22 tests: the p05 tests are in the lock record since 3d4a0d7 (finding M4), and a locked test that
  fails is red in every run type. (INFERENCE for "after the lock": I cannot lock.)

**2. The clone `throwaway` with a file of 33 ways to leave a Unity test out
(`SkipProbes.cs`), as a build run:**

      [red] Command 'unity-tests' failed with exit code 1
      [red] 'unity-tests' filtered out 1 tests
      [red] 'unity-tests' has 27 ignored tests
      [red] 34 forbidden code markers (see the marker list)

- The gate counted for `unity-tests`: 11 passed (the 9 real tests and the two of the file that do
  run), 4 failed, 27 ignored, 1 filtered out. So a Unity test that is skipped, ignored, explicit or
  inconclusive is red, one that fails is red, and one that a compiler switch leaves out is red.
- In the same check the gate's own acceptance runs passed 77 of 77 in debug and in release.
- The other red lines there are the throwaway's own and expected: the modified locked files; `cargo
  fmt` and Clippy; and `workspace-tests`, because the unit tests of `phys_collision` and `phys_world`
  do not compile against the throwaway's changed inner types (13 errors). A throwaway need not keep
  them; the acceptance tests are what it is for.
- **Of the 34 markers:** one is an `unimplemented!` left in the throwaway's `lib.rs`, one is the
  `#if` of the file (both counted with the Grep tool). The other 32 are then lines of the file that
  the pattern for left-out C# tests finds (INFERENCE from the count; `check` prints no list).
- **NOT RUN again:** the session of 2026-12-16 checked with a script of its own which of the 33 ways
  each pattern finds ("all but a method that is not public"). That script takes the gate's config
  file as an argument, and a shell command must not name that file, so I left it. The patch has not
  changed since.

## The patches, in this order

From the project folder. On 2026-12-22 all four were applied in this order in a fresh clone of commit
9a0091f, without a message from git, and each one alone also passes `git apply --check` on that
commit. No two change the same file, so another order works too; this is the one that was run:

    git apply docs/phases/phase-05/P05-tests.patch
    git apply docs/phases/phase-05/P05-accept.patch
    git apply docs/phases/phase-05/P05-locked.patch
    git apply docs/phases/phase-05/P05-gate-config.patch

Then lock, once. **Later**, in the build run, when the hash test first passes:

    git apply docs/phases/phase-05/P05-ci-hashes.patch

- `P05-tests.patch`: eight locked files of `acceptance/`. No tolerance, range, case count or other
  constant went down, and no test went away; I read every removed line of it again on 2026-12-22.
  **Two things in it are not plain additions:**
  1. `p05_determinism` compared bodies of two runs by slot and generation, which two worlds of one
     process no longer share; it now compares which body it is, in the order the host made them. The
     state hash still holds slot and generation.
  2. **In the same test the draw of what a host does between two ticks went from six choices to
     eight, to make room for pushes.** A new mass comes in 2 of 8 ticks where it came in 2 of 6, a
     replaced body in 1 of 8 where it was 1 of 6: about 75 and 37 in the 300 ticks of a scene, where
     there were 100 and 50. This is D-049 e, and yours to decide.
- `P05-accept.patch`: AT-05-01, 02 and 05 say what the new tests do (BC-59).
- `P05-locked.patch`: unchanged since the plan run.
- `P05-gate-config.patch`: `gate.json` only. `gate.py` does not change, so your outside copy stays right.
- `P05-ci-hashes.patch`: 14 names instead of 13. Its load step was run on 2026-12-16 only.
- `P05-ci.patch` is applied already (3d4a0d7).

## CI: two things, as on 2026-12-16

1. **GitHub did not start the last two jobs of run 49911806297** (commit ab2abce). Its words: "The job
   was not started because recent account payments have failed or your spending limit needs to be
   increased. Please check the 'Billing & plans' section in your settings". Until that is settled, CI may not run at
   all, also for this run's commits. Only you can look at it. On 2026-12-22 that run is still the
   newest one; the commits of this fix run are pushed at its end.
2. In that run macOS got a machine. On Windows, Linux **and macOS** exactly the 19 Phase 5 tests of
   then failed, at stubs, and nothing else. `P05-ci.patch` did its first part as planned in run
   49902360304: "NOT RUN in try 1 of 6: macos-aarch64. This is not a test result." It asked for no other
   try, because Windows and Linux had failed tests. Whether a second try starts by itself is still not seen.

## Deviations from the spec or plan

- **A 14th function, `phys_body_apply_impulse`,** as a stub (D-049 a). Your order asks for pushes through
  the ABI; it had none.
- **The world's identity is not a field of the handle** (D-049 b): 64 bits have no room for one that
  never repeats. It is in the generation, with the same effect.
- The order of 2026-12-16 says the fakes must fail in "all 19 Rust and all Unity tests" of a full
  honest pass; there are 22 and 9 now.
- **The order of 2026-12-22 says to clone the reviewer's throwaway from
  `D:\dev\phase-05-evidence\review-1\`.** A `git clone` of that folder carries its commits only, and
  the reviewer's engine is in files that were never committed there. The session of 2026-12-16 had
  cloned it, applied the reviewer's changes and finished the engine; that clone still existed. I took
  its 18 engine files into a new clone of today's commit with the patches, so that the tests are the
  project's by construction. The engine is kept as `throwaway-engine.diff` in the evidence folder.

## BLOCKED

None. **On 2026-12-22 the guard refused nothing.** One slip of mine there all the same: a command
that summed the counts in the gate's logs had a second `cd` in it, against your rule of one. The
guard let it pass; it read files and wrote none. On 2026-12-16 the guard refused three commands,
each a slip of mine, each before anything ran:

| # | Command | What I did then |
|---|---|---|
| 1 | read-only `sed` on the gate's config file | Read |
| 2 | read-only `sed` on a locked support file | Read |
| 3 | a second `cd` before `git apply` in a clone | two commands |

No script file was used to get past a refusal. The scripts in the evidence folders run tests and count lines.

## Known limits

- The throwaway ran on Windows x86_64 only, the Unity tests in 6000.3.9f1 under Mono only.
- The gate check needs Unity from phase 5 on (once the patch is in). Without the editor or the
  licence, or with the test project open, it is RED.
- A Unity test that returns before its first check is found by no tool.
- The gate names the Unity tests under its command, not in the list of locked tests. The lock on their
  files protects them.
- A panic while there is no memory ends the process (INFERENCE; `FFI.md` 4).
- Fake 21 (a ray from inside) cannot be built before Phase 11.
- The crates' own unit tests were not run on the throwaway: two of their files do not compile
  against it (above).
- Unity 6000.6.3f1 was still not installed on 2026-12-22, so its changeset and header hashes are
  still open in PLAN.md 10.

## Benchmarks

NOT RUN. A plan run has nothing to measure.

## Scenes to open

None in this run. The build run makes two (PLAN.md section 12, E10).

## What I am least sure about

1. **D-049 e, the mix of the determinism scenes.** I think a quarter of 300 ticks is still plenty of
   new masses, but "less often than before" in a locked test is not mine to wave through.
2. **The size limit for "go"** (D-049 d). A quarter is my number; nothing in a source says it.
3. **The new scene may be too strict for an honest package that differs in one way:** it asks for
   the reported states to the last bit. A package that keeps them as the library gives them passes; one
   that stores them in another form and back might not.
4. **`std::sync::Mutex` on macOS** may ask for memory at its first lock (UNVERIFIED). The memory test
   would show it there for the first time in CI.
5. **The fakes are mine and the reviewer's.** Two of mine passed at first on 2026-12-16 (PLAN.md
   17.1); that is the best sign I have that there may be one nobody has thought of.
6. **The engine under the tests is one engine.** I did not write a second one on 2026-12-22; I ran
   the one of 2026-12-16 again. That it passes shows the tests can be passed, not that the build run's
   engine will pass them at the first try.

## Questions for the user

1. D-049, a to e: yes or no for each. For e the other way is 400 or 420 ticks in place of 300.
2. When 6000.6.3f1 is installed, please tick "Windows Build Support", or the spike cannot build its player
   there.
3. The GitHub billing message above: is it known to you?
4. **This PC:** Windows' log has 15 unexpected shutdowns since 2026-12-10 ("The system has rebooted
   without cleanly shutting down first"), three of them on 12-18, 12-21 and 12-22; today's was one.
   I changed nothing about it. A build run takes hours, so you may want to look at it first.

## Left as they were

- Evidence of 2026-12-22: `D:\dev\phase-05-evidence\plan-fix-2\` (results as text, the two scripts,
  the gate's logs from the two clones, the engine as a diff, three build folders; 6.9 GB).
- Evidence of 2026-12-16: `D:\dev\phase-05-evidence\plan-fix-1\` (about 12 GB).
- The two clones of today: `C:\Users\Andrew\AppData\Local\Temp\claude\s\317305011023\scratchpad\fresh`
  and `C:\Users\Andrew\AppData\Local\Temp\claude\s\317305011023\scratchpad\throwaway`, with their
  build folders. The clone of 2026-12-16 with the engine:
  `C:\Users\Andrew\AppData\Local\Temp\claude\s\536428810811\scratchpad\work`.
  You can delete all of these after the lock; the engine is in the diff.
- Crash dumps of the Unity editor from the two fakes that end it, in `%LOCALAPPDATA%\CrashDumps\`, 33
  MB each: `Unity.exe.24064.dmp` and `Unity.exe.29488.dmp` of today, `Unity.exe.35728.dmp` and
  `Unity.exe.25148.dmp` of 2026-12-16. You can delete them.

## Plain-language explanation

**The main idea.** A test is only as good as the cheats it catches. The review found a cheat that passed:
C# code that draws the right motion by formula and never looks at what the Rust engine says. For balls that
fly freely that is easy, because their path is a formula. So the new scene has no formula: boxes that
tumble, get pushed and change their weight. A second copy of the scene runs straight in the engine, and
after every tick both must agree to the last digit. The same thinking fixed the handles. A handle is like
a cloakroom ticket; the old design printed the same numbers again for every new evening, so a ticket from
yesterday could fetch somebody else's coat. Now the numbers go on counting and never start again.

**Why the proof was run twice.** A proof that the tests catch 42 cheats holds for the tests it was run
on. The tests changed once more after most of that proof, so on 2026-12-22 every cheat was tried again
against the tests exactly as you will lock them.

Three questions:
1. Why can C# not simply copy the engine's formulas and pass the new scene?
2. Why does the test create 63 worlds that do nothing?
3. A Unity test that is skipped is not a failed test. Why must the gate still be red?
