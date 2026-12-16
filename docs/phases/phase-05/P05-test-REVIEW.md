# Phase 5 test review (before lock)

Reviewer: Claude Opus 5.5, 2026-12-16. I did not write these tests. I edited nothing in the project
but this file. Every experiment ran in a scratch clone made with `git clone`.

**Verdict: FAIL.** No blocker. Four major findings: three are gaps in the tests and one is in the
process. A fake the brief names, "C# doing physics itself", passes every Unity test. A small abort
on out-of-memory in the C layer passes every test. A body of a destroyed world is accepted by the
world that takes its place, and that is reachable at once, not "64 worlds away". The p05 Rust tests
are already in the lock record, without the three patches. Each fix is small; section 8 lists them.
After the fixes and the patches, I expect a PASS.

## 1. What ran, with the real output

### 1.1 The gate check (project folder, the tests as committed at 3d4a0d7)

    python tools/gate/gate.py check --phase 5 --type plan

    VERDICT: RED
      [red] Locked test p05_alloc::e6_the_calls_of_every_frame_allocate_nothing in 'acceptance-debug': FAILED
      ... the same for all 19 p05 tests, in 'acceptance-debug' and in 'acceptance-release' (38 lines)
      [warn] Command 'workspace-tests' failed with exit code 101 (can be expected in a plan run; read the output)
      [warn] Command 'acceptance-debug' failed with exit code 101 (...)
      [warn] Command 'acceptance-release' failed with exit code 101 (...)
      [warn] 33 code markers to read (see the marker list)
    Lock code: 1d56d4705d2b

Every red line is a p05 test. **No earlier locked test fails, in debug or in release.** NOTES.md
reported "PLAN: REVIEW THE TESTS, nothing RED, lock code 389dafea6c5d". The difference comes from
commit 3d4a0d7 (finding M4): its new `protected.lock.json` has the 11 p05 files and the 19 p05
tests, so the gate now treats them as locked tests that must pass.

### 1.2 `cargo test -p phys_acceptance --locked --no-fail-fast` (project, debug)

Totals of all `test result:` lines: **passed 55, failed 19, ignored 0, filtered out 0.** Every p05
test failed at a stub. The panic messages, counted:

     10 not implemented: Phase 5 build run: phys_world_create
      2 not implemented: Phase 5 build run: World::set_body_mass
      2 not implemented: Phase 5 build run: create_body with a set mass
      1 not implemented: Phase 5 build run: convert::rotation
      1 not implemented: Phase 5 build run: phys_abi_version

The three p05_memory tests fail at the real abort (`0xc0000409`), as PLAN.md section 12 says.

### 1.3 `python integrations/unity/run_tests.py` (project, Unity 6000.3.9f1, batchmode)

    EditMode: Unity's exit code is 2
      Failed   AT_05_03_TenThousandStepsOnEachKindOfUnityThread   NotImplementedException : ... phys_world_create
      Failed   AT_05_02_TheVersionAndTheLayoutOfEveryStruct       NotImplementedException : ... phys_abi_version
      Failed   AT_05_02_AForcedPanicIsAnErrorAndTheEditorGoesOn   NotImplementedException : ... phys_world_create
      Failed   AT_05_02_BadHandlesAreRefused                      NotImplementedException : ... phys_world_create
    EditMode: 0 of 4 tests passed
    PlayMode: Unity's exit code is 2
      Failed   AT_05_01_ASceneOfTiltedSpinsFollowsUnitysOwnMaths  ... NotImplementedException: ... PhysWorldBehaviour.Awake
      Failed   AT_05_04_TheMassOfTheComponentIsTheMassOfTheBody   ... NotImplementedException: ... PhysWorldBehaviour.Awake
    PlayMode: 0 of 2 tests passed
    UNITY TESTS: FAILED

All six Unity tests fail at stubs, for the stated reason.

## 2. Handedness and units: my own check

`handedness.py` (in the scratch folder, independent of the project's code) writes out Unity's
`Quaternion * Quaternion`, `Quaternion * Vector3` and `AngleAxis` formulas. It checks a map on
2,000 random cases with three rules: a turned position, a spin over time, and the velocity of a
point (w x r). Each map must also be its own inverse. Then it tries every sign pattern of each map.

    FFI.md 9 as written: HOLDS
    position/velocity map: 8 sign patterns tried, the ones that hold: [(1, 1, -1), (-1, -1, 1)]
    angular velocity map: 8 sign patterns tried, the ones that hold: [(-1, -1, 1)]
    rotation map: 16 sign patterns tried, the ones that hold: [(1, 1, -1, -1), (-1, -1, 1, 1)]
    spin converted as a vector: rule 2 (a spin)
    naive rotation (x, y, -z, w): rule 1 (a turned position)
    nothing converted: None

- The table in FFI.md 9 and PLAN.md 8 is right, in both directions. (The second pattern that holds
  for each map is the same map as the first, followed by a half turn, or `-q` for a quaternion. It
  is self-consistent but is another frame, and the hash tests reject it: see `fake_mirror_x`.)
- "Nothing converted" is self-consistent in maths: a world that converts nothing behaves the same
  to Unity. **Only a comparison with a world in the engine's axes can catch it.** The tests do
  that, in Rust (`at_05_01_a_unity_world_is_the_mirror_of_an_engine_world`) and in Unity (by hash
  against `InTheEnginesAxes(..., true)`, with an N-oracle on `false`). Good.
- **A one-axis sign error fails a test.** `at_05_01_the_conversion_functions` compares every
  function with the test's own table, bit for bit, on 10,000 cases per seed. So a flip of any one
  component in any of the four maps fails it. `fake_mirror_x`, `fake_naive_quat`,
  `fake_spin_unconverted`, `fake_spin_as_vector` and `fake_gravity_unconverted` all fail both
  AT-05-01 tests (section 3).
- **Against Unity's own physics, not only its maths.** I added a reviewer test in the clone only
  (`ReviewerRigidbodyTests.cs`). It sets up 32 bodies with a random tilt, spin and velocity, as a
  PhysX `Rigidbody` (inertia 1, 1, 1) and as an engine body through the Unity convention, and runs
  60 ticks of each:

      REVIEWER: Rigidbody against the engine, 32 bodies, 60 ticks: rotation 1.683831E-06,
      position 0.06131531, angular velocity 0

  The position difference comes from PhysX's one step per tick against four substeps under
  gravity. A mirrored axis would be off by metres. This test fails with `fake_naive_quat`,
  `fake_spin_unconverted` and `fake_spin_as_vector`. It passes with `fake_mirror_x`, which is
  self-consistent (see above). **Least sure:** this check uses spherical inertia only, so it says
  nothing about gyroscopic terms across the mirror.
- Units: nothing is scaled. A scaling fault would change the hash of the Unity world against the
  engine world. I did not build that fake.

## 3. Fakes: a throwaway that passes, then wrong versions

**The throwaway** (clone only): it implements PLAN.md sections 4 to 6 in `phys_ffi` and
`phys_world`, with all 13 exports as `extern "C"`. It also has a C# runtime (`PhysWorld`,
`PhysWorldBehaviour`, `PhysBodyBehaviour`, `Native` with `DllImport`). With it:
- Rust: 16 of the 19 p05 tests pass. Three fail because I did not finish them, not because a test
  is wrong. `at_05_04_the_set_mass_is_state` fails because my throwaway keeps `set_mass` out of
  the image and the hash. `at_05_05_a_world_without_memory` and
  `..._images_snapshots_and_hulls_without_memory` fail because my `World::new` still has an
  infallible allocation of 32,184 bytes. **So I have not shown that those three can pass.**
- Unity: **all 6 pass** (EditMode 4 of 4, PlayMode 2 of 2; Unity's exit code is 0 for both), plus
  my two reviewer tests.

      AT-05-01 in Unity: 64 bodies, 60 ticks; largest difference: position 1.192093E-07,
      rotation 1.192093E-07, angular velocity 0, velocity 2.980232E-08 (allowed 1E-05)

**The wrong versions.** In the table, the "Rust" column lists the p05 tests that newly fail
compared with the honest throwaway. "Unity" lists the Unity tests that fail.

| # | Fake | Rust tests that catch it | Unity tests that catch it |
|---|---|---|---|
| 1 | a mirrored axis: X in place of Z (`fake_mirror_x`) | both `at_05_01_*` | `AT_05_01_ASceneOfTiltedSpins...` |
| 2 | quaternion by the naive rule (x, y, -z, w) (`fake_naive_quat`) | both `at_05_01_*` | AT_05_01; my Rigidbody check |
| 3 | angular velocity not converted (`fake_spin_unconverted`) | both `at_05_01_*` | AT_05_01; my Rigidbody check |
| 4 | angular velocity converted as an ordinary vector (`fake_spin_as_vector`) | both `at_05_01_*` | AT_05_01; my Rigidbody check |
| 5 | gravity not converted (`fake_gravity_unconverted`) | `at_05_01_a_unity_world_is_the_mirror...` | AT_05_01 |
| 6 | **a panic crosses the ABI** (no `catch_unwind`; process abort) (`fake_no_guard`) | `at_05_02_forced_panic` | the editor dies: EditMode "there is no results file", so run_tests fails |
| 7 | a caught panic that does not poison (`fake_no_poison`) | `at_05_02_forced_panic` | none |
| 8 | **a bad handle crashes** (index not checked) (`fake_unchecked_index`) | `at_05_02_bad_handles` | the editor dies: EditMode has no results |
| 9 | **a stale handle accepted after destroy** (no generation check) (`fake_stale_accepted`) | `bad_handles`, `every_world_there_is`, `e6_...` | `AT_05_02_BadHandlesAreRefused` |
| 10 | the engine's own handles (no kind, no world) (`fake_engine_handles`) | `bad_handles`, `every_world_there_is` | NOT RUN in Unity |
| 11 | **mass ignored** (`fake_mass_ignored`) | `the_c_interface_sets_the_same_mass`, `bad_arguments`, AT-05-01 mirror | `AT_05_04_TheMassOfTheComponent...` |
| 12 | **out of memory aborts** (a) an infallible `Vec` after `World::new` | **none** | NOT RUN |
| 12 | **out of memory aborts** (b) a small infallible `Vec` before `World::new` | **none** (`huge_worlds` passes; the other two memory tests never call the C interface) | NOT RUN |
| 13 | no float-environment probe (`fake_no_probe`) | `at_05_03_float_environment` | none (Unity's threads have the default settings, which is what the test checks) |
| 14 | the last error of a poisoned world replaced (`fake_record_replaced`) | `at_05_02_forced_panic` | none |
| 15 | no busy flag (`fake_no_busy`) | `at_05_02_two_calls_at_once` | NOT RUN in Unity |
| 16 | the stride not checked (`fake_stride_ignored`) | `bad_arguments`, `room_and_the_last_error` | NOT RUN in Unity |
| 17 | **C# doing physics itself:** exact free motion written to the Transform; the library is stepped but its poses are unused (`PHYS_FAKE_CSHARP_EXACT`) | n/a | **none: 6 of 6 pass** (M1) |
| 18 | C# doing physics itself: its own integrator (`PHYS_FAKE_CSHARP_PHYSICS`) | n/a | AT_05_01 (position off by 0.096) |
| 19 | the Transform written one tick late (`PHYS_FAKE_LATE_TRANSFORM`) | n/a | AT_05_01 (0.0054 and 0.0061) |
| 20 | C# converts the axes as well (a double conversion) (`PHYS_FAKE_CSHARP_CONVERTS`) | n/a | AT_05_01 and AT_05_04 |
| 21 | raycast-from-inside not matching the chosen rule | **cannot be built:** the C interface has no query in Phase 5 (D-048 point 7) | none; the Phase 11 plan must add it |

Every Rust run also failed the three tests that my honest throwaway fails (section 3, top). Those
rows say nothing about those three tests.

## 4. Each test against its AT text: the differences

**AT-05-01**
- m1. The Unity test compares the Transform with exact-motion formulas, and the state with the
  hash of a mirror world. It never compares **the Transform with the library's own output.** So
  fake 17 passes: see M1.
- No other difference. The Rust part covers random rotations (never only axis-aligned ones), bit
  round trips, triangles, five wrong maps (N-oracle), 300 bodies at 60 and 120 Hz with gravity off
  the axes, and hashes after every tick.

**AT-05-02**
- m2. `copy_states` is not called with a body or shape handle in place of the world handle (only
  the world handle is checked for kind).
- m3. Misalignment is not tested for the `last_error` detail pointer, `out_count`, or the shape's
  out-handle. The other pointers are tested.
- m4. No test passes two faults in one call, so the order of checks in PLAN.md 4.2 is not held.
  Example: a poisoned world given a null pointer must say `WorldPoisoned`.
- M3. A body of a destroyed world, used in the world that took its place, is accepted. PLAN.md 5
  states this, but its bound is wrong, and no test holds it. See M3.
- m5. `two_calls_at_once` needs the two threads to overlap within 200,000 steps. If they never
  overlap, the test fails rather than passes, which is the safe way. It may flake on a
  one-core CI runner. Not seen in my runs.

**AT-05-03**
- m6. The probe is tested on 7 calls; `phys_bodies_copy_states` is not one of them. PLAN.md U6
  says why. The AT text says "every call".

**AT-05-04 (proposed)**
- m7. Pushes at points up to 5 m from the centre are applied only in the no-shape test, not to
  bodies with shapes and a set mass. The text asks for both.
- m8. The Unity component's `tickNanos` rule (refuse a world more than 1,000 ns away from Unity's
  step) has no test. Only the rule for 0 is used, indirectly, by AT_05_04.

**AT-05-05 (proposed)**
- M2. A refusal **through the C interface** is tested only in `huge_worlds`, for pieces above
  64 MiB. Each request is refused one at a time (`refuse_each`) on the Rust API only. So an abort
  in `phys_ffi` itself is not caught (fakes 12a and 12b).
- m9. `refuse_each` on `reserve` covers Bodies, Shapes and Pairs, not Assets. The text says
  "every kind".
- m10. `huge_worlds` assumes that each array of a world at 2^24 is one piece above 64 MiB. An
  engine that allocates in chunks would not be refused there, and the test would then expect
  `OutOfMemory` from a world that can be made. That could fail an honest build; it cannot make a
  dishonest one pass. Say so in PLAN.md section 7, or check `Seen` for at least one refusal first.

**E5, E6.** No difference found. `p05_determinism` masks the place and kind bits, which is right,
because C handles are local (PLAN.md 5).

## 5. The gate, the "filtered out" fix, and Unity

**Rust: does the gate see every test that runs?** Yes.
- The gate reads `^test (.+?) ... (ok|FAILED|ignored)` at the start of a line and `N filtered out`
  anywhere in a line (`gate.py` `parse_tests`). `p05_child.rs` runs the child with `--exact <one
  test>`, so the child's own summary says "N filtered out". The fix drops the lines that start
  with `test result: ` from the quote, and indents every quoted line by four spaces, so a child's
  `test ... ok` line can never be read as one of the parent's.
- The parent asserts `status.success() && text.contains(DONE)`. A child that runs no test (a
  misspelt name, a filter) prints no DONE, and the parent fails. So the fix hides nothing that
  counts. VERIFIED by reading, and by the child of `bad_handles` printing "child part finished"
  when run alone.

**Unity: can a test be skipped, marked inconclusive or left out without anyone noticing?** I tried
four probes in the clone (EditMode). Unity writes each one in the results:

    Skipped  Probe_CommaExplicit          [Test, Explicit]
    Skipped  Probe_CommaIgnore            [Test, Ignore("probe")]
    Inconclusive Probe_Inconclusive       Assume.That(false)
    Skipped  Probe_SecondLineExplicit     [Test] then [Explicit]
    EditMode: FAILED: the source has [..., 'Probe_Inconclusive'], the run had [..., 'Probe_CommaExplicit',
    'Probe_CommaIgnore', 'Probe_Inconclusive', 'Probe_SecondLineExplicit']

- **run_tests.py catches all four.** Its regex leaves the comma forms out of "wanted", but Unity
  still lists them as Skipped, so the names do not match. The inconclusive test is not "Passed",
  so the count does not match. A test file in a subfolder (the glob is not recursive) gives an
  extra name, which also fails. Unity's exit code must be 0 as well.
- m11. **The gate's marker pattern misses three of the four.** Run on the probe file, the pattern
  in `P05-gate-config.patch` matched only line 23, `[Explicit]` on its own line. It misses
  `[Test, Explicit]`, `[Test, Ignore(...)]` and `Assume.That`. Once the files are locked, this
  matters only to someone reading the marker list. Widen it, for example to
  `\b(Ignore|Explicit|UnityPlatform|Platform)\s*[(\]]` together with `\bAssume\s*\.`.
- M4 (part). **The gate never runs Unity.** A GREEN gate is possible while every Unity test fails.
  That holds only on NOTES.md's word and on the gate reviewer running `run_tests.py` (E9). The
  gate runs on your PC, which has Unity, so it could run `run_tests.py` as a command from phase 5
  on. This is a change to locked config, for you to decide.
- Not protected, and so not part of the measurement: the Runtime C# (`#if UNITY_INCLUDE_TESTS`
  could change behaviour under test) and `ProjectSettings/ProjectSettings.asset` (scripting
  defines; I used `#define` in a file for my fakes). The gate reviewer of the build run should
  search the Runtime folder for `UNITY_INCLUDE_TESTS`, `#if` and `Debug.isDebugBuild`.

## 6. D-048: the twelve points

| # | Point | Verdict |
|---|---|---|
| 1 | a set mass: shapes' centre, inertia scaled; image version 3, 160-byte record | **Accept.** Matches the Unity numbers in PLAN.md 6. `set_mass` is in the hash, the image and the snapshot, and a test (E4) holds it. |
| 2 | a set mass and no shape: 1 kg m^2 on each axis | **Accept, VERIFIED again.** My reviewer test in Unity 6000.3.9f1: `inertiaTensor (1, 1, 1)` at mass 1, 4 and 100; a torque impulse (1, 2, 3) gives angular velocity (1, 2, 3) every time. |
| 3 | a bad mass is refused, where Unity takes 1e-7 | **Accept.** A silent clamp is what CLAUDE.md never-2 forbids. The package README must say so. |
| 4 | `OutOfMemory` = 15 from every call that takes memory | **Accept, with M2:** the tests must hold it through the C interface. |
| 5 | C handles carry the kind and the world's place; 64 worlds | **Change:** see M3. Either put part of the world's generation in body and shape handles, or test and document the real bound. |
| 6 | the last error of a poisoned world is kept | **Accept.** Fake 14 shows the test holds it. |
| 7 | rays from inside: the engine's rule stays, the host layer filters, Phase 11 | **Accept.** No test is possible now (fake 21). The Phase 11 plan must name its AT and an N-oracle for "drop the nearest hit at distance 0" (PLAN.md 11 gives the reason). |
| 8 | the tick in nanoseconds | **Accept, with m8** (the 1,000 ns refusal has no test). |
| 9 | no C header or `cbindgen` in Phase 5 | **Accept.** FFI.md 1.9 still says "generated in CI"; it should say "from Phase 11", so that no text claims a header today. |
| 10 | CI has no Unity; the Unity tests run on your PC | **Accept, with M4:** let the gate run `run_tests.py`, or make the gate reviewer's run of it a condition of E9 in writing. |
| 11 | macOS without a machine: red, "NOT RUN", up to five retries | **Accept**, as long as a run where macOS is NOT RUN never counts for E5. Already committed in 3d4a0d7 (M4). |
| 12 | the spike on 6000.3.9f1; 6000.6.3f1 asked again | **Accept.** |

## 7. The G5.3 spike plan: is its evidence enough?

- **For a no-go: yes.** Step 3's three log lines ("Selected backend", or "Falling back to Null")
  answer "can it be selected" in the editor, with Unity's own words. Steps 1 and 2 show that the
  plugin is loaded, so a no-go cannot be a plugin that never loaded.
- **For a go: not yet.** Three things are missing:
  1. A game ships a player, but "go" asks only for the editor. Step 5 (the player) may be NOT RUN,
     because whether player support is installed was not checked. A go must need step 5, or be
     written as "go for the editor only".
  2. "The adapter is a fraction of the engine's own size" has no number. Give one before the spike
     (for example, the commands that one body, one collider and one ray need, against what
     `phys_ffi` has), so that the result cannot be read to fit.
  3. The headers are "subject to rapid change". Record the exact editor build and a hash of the
     header file that was read, so that the go names the version it holds for.
- Also record a step that answers with "not handled" for every command but still gets selected:
  does the editor then run, warn, or fall back? That decides whether a partial adapter is possible
  at all.

## 8. Findings, ranked

**Blocker:** none.

**Major**
- **M1. A C# layer that does the physics itself passes every Unity test.** Fake 17 writes the
  exact free motion to the Transforms and ignores the poses the library returns. The library is
  still stepped, so the hash checks hold. Result: 6 of 6 pass. AT_05_01 compares the Transform
  only with the same formulas the fake uses. Fix: in each tick, also compare the Transform with
  the mirror world's own state (from `phys_bodies_copy_states` of `mirror`, converted by the
  test's table) to 1e-5. Also add a body whose free motion the C# cannot know in closed form: a
  box with three different moments, tumbling (gyroscopic). Today PLAN.md 9.1 leaves this to the
  gate review's reading of the C#.
- **M2. Out-of-memory through the C interface is held only for pieces above 64 MiB.** Fakes 12a
  and 12b, which abort in `phys_world_create`, pass every test. Fix: run `refuse_each` (each
  request refused one at a time) through `phys_world_create`, `phys_body_create`,
  `phys_shape_create` and `phys_body_set_mass` too, in the child, and expect `OutOfMemory` (15)
  with nothing changed.
- **M3. A body of a destroyed world is accepted by the world that takes its place, and that can
  happen at once.** PLAN.md 5 says "Round robin makes that 64 worlds away". That is false when 63
  worlds are alive: the only free place is reused at once. My test in the clone
  (`crates/phys_ffi/tests/reviewer_stale.rs`, against the honest throwaway):

      old world 0x0000000105000000, new world 0x0000000205000000; old body 0x0000000145000000, new body 0x0000000145000000
      phys_body_set_mass(new world, body of the destroyed world) = 0
      phys_body_destroy(new world, body of the destroyed world) = 0

  The old and new body handles are equal bit for bit. In Unity this is reachable without 63 worlds
  too: with "Enter Play Mode Options" (no domain reload), a static field keeps a handle across
  play sessions, and after 64 sessions the place comes round again. AT-05-02 asks for
  `InvalidHandle` for a stale handle. Fix: in the C handle, mix the world's generation into the
  body and shape generation (for example, XOR with the low bits of a hash of the world's
  generation), and add this case to `bad_handles`. Or keep the design, correct the bound in
  PLAN.md and FFI.md, and test the bound.
- **M4. Process: the lock and the gate.**
  - Commit 3d4a0d7 ("CI retries macOS") rewrote `protected.lock.json`. It already lists the 11 p05
    files and the 19 p05 tests (lock code 1d56d4705d2b), before this review.
  - `P05-locked.patch`, `P05-accept.patch` and `P05-gate-config.patch` are not applied. So the
    Unity tests, `run_tests.py`, `manifest.json` and `ProjectVersion.txt` are not protected
    today.
  - The p04 image test still expects format version 2. The build run cannot pass without
    `P05-locked.patch`.
  - The gate never runs Unity (section 5).

  Before the build run: fix M1 to M3 in the test files, then apply the three patches, then lock
  once.

**Minor:** m1 to m11 above. m1 is the AT-05-01 side of M1. Briefly:
- m2: `copy_states` with a wrong-kind handle.
- m3: misaligned `last_error`, `out_count` and shape out-handle.
- m4: no call with two faults at once.
- m5: the timing in `two_calls_at_once`.
- m6: `copy_states` is not probed for the float settings.
- m7: pushes on bodies with shapes and a set mass.
- m8: the 1,000 ns tick refusal.
- m9: Assets in `reserve`.
- m10: the "one piece" assumption in `huge_worlds`.
- m11: the gate's marker pattern.

## 9. What I did not check, and what I am least sure about

- NOT RUN: fakes 10, 12, 15 and 16 in Unity. The Rust tests catch 10, 15 and 16. M2 covers 12.
- NOT RUN: CI (`P05-ci.patch`, `P05-ci-hashes.patch`). I did not read them line by line; I read
  only D-048 point 11 and the commit's list of files.
- NOT RUN: macOS and Linux. Every run here was Windows x64.
- Read only in part: ARCHITECTURE.md (sections 3 and 7, through FFI.md's references). PLAN.md
  sections 13 to 18 I read only as far as the findings needed.
- Not shown: that `at_05_04_the_set_mass_is_state` and the two refusal tests of p05_memory
  **can** pass. My throwaway did not finish those parts (section 3).
- Least sure:
  - Whether M3 deserves "major". It needs a handle that is held past its world, plus 64 creations
    or 63 live worlds.
  - My Rigidbody comparison uses spherical inertia only.
  - Fake 17 is a fake that a gate reviewer reading the C# would see. I rank it major because the
    brief asks which test catches it, and none does.
- Guard: no command was refused in this run.

## 10. The throwaway, for you to copy

- Clone: `C:\Users\Andrew\AppData\Local\Temp\claude\s\811715728368\scratchpad\clone`
  - Rust: `crates\phys_ffi\src\exports.rs`, `crates\phys_ffi\src\convert.rs`,
    `crates\phys_ffi\Cargo.toml` (the `fake_*` features), `crates\phys_world\src\world.rs`,
    `body.rs`, `broadphase.rs`, `crates\phys_collision\src\tree.rs`, and
    `crates\phys_ffi\tests\reviewer_stale.rs`.
  - C#: `integrations\unity\com.physics-engine.unity\Runtime\` (`Native.cs`, `PhysWorld.cs`,
    `PhysWorldBehaviour.cs`, `PhysBodyBehaviour.cs`; the C# fakes are `#define` names at the top
    of the two behaviour files) and `Tests\Runtime\ReviewerRigidbodyTests.cs`.
- Scripts: `C:\Users\Andrew\AppData\Local\Temp\claude\s\811715728368\scratchpad\run_fakes.sh`
  (Rust fakes), `...\scratchpad\unity_fakes.py` (Unity, one build per feature) and
  `...\scratchpad\handedness.py`.
- Raw output: `...\scratchpad\fakes-rust.txt`, `...\scratchpad\unity-fakes.txt`,
  `...\scratchpad\gate-check.txt`, `...\scratchpad\acceptance.txt` and
  `...\scratchpad\unity-project.txt`.
