# Phase 5 gate review

- Reviewer: Claude Opus 5.6 (`claude-opus-5-6`), 2026-12-23. Another model made the build (Claude
  Fable 5.2).
- Reviewed: `phase-04-approved..a43fa6b` (136 files). The only project file I changed is this one.
- Your two decisions, taken as given: D-053 point 1 yes; D-052 accepted, second look in Phase 11.

## Verdict: FAIL, no blocker

G5.1, G5.2 and G5.3 are met, the gate check is GREEN, and CI is green on all three systems. Two
major findings stand in the way of E8:

- **M1:** a world can answer `Busy` although nobody else uses it. `FFI.md` 5, `registry.rs` and the
  package's README promise the opposite.
- **M2:** each script reload in Play mode leaks every native world, until no world can be made and
  the editor has to be restarted.

One short fix run is enough: M1, M2 and the documents of m1. The other minor findings can go with
it or wait.

## Findings

### Major

**M1. A new world can answer `Busy` to its only user.** RUN.
- Trial (scratch clone, release, 20 s): six threads, each making a world, stepping it once and
  destroying it. No thread ever sees another's handle.

      85064367 worlds; first step answered Busy 1138194 times; destroy answered Busy 937159 times; any other refusal 0

- Cause, by reading: `Registry::hold_free` (`crates/phys_ffi/src/registry.rs:226`) reads
  `start == 0`, then takes the busy flag. If another thread opens a world in that place and lets
  go of the flag in between, `hold_free` holds the flag of a living world for a moment. The
  owner's call then gets `Busy`.
- It needs a world being made on another thread at that moment. The trial does nothing else, so
  1.3% is not a rate to expect in a game. A server that makes rooms on several threads can meet it.
- What it does in Unity: a world component that gets `Busy` from one step stops for good
  (`PhysWorldBehaviour.cs:145`), and `PhysWorld.Dispose` throws.
- No data race: only one thread ever has the entry. No result changes.
- No locked test makes worlds on two threads. `at_05_02_two_calls_at_once` makes its three first.
- Fix to consider: reserve a free place by a compare-and-swap on `start` (0 to a reserved value), so
  that making a world never takes the flag of a living one. Add a test like the trial.

**M2. A script reload in Play mode leaks every native world.** RUN in Unity 6000.3.9f1, on scene U2
in a scratch clone, with an editor script of mine that calls `EditorUtility.RequestScriptReload()`.

| Moment | Free places of 64 |
|---|---|
| playing, before any reload | 62 (59 after the trial of m2 took three) |
| after 1, 2, 3 reloads | 57, 55, 53 |
| after 30 reloads | 0 |
| after 31 to 34 | 0; "the body of 'world A, cube 1' was not made: … CapacityExceeded" |
| back in edit mode, Play ended | **0** |

- Cause: `PhysWorldBehaviour.world` is not kept over a reload, `Awake` does not run again, and
  nothing disposes the old world.
- Until the places run out it is silent. The bodies are made anew in a new world and start again
  with the velocities of the inspector.
- After they run out, `Status` still says `Ok` although there is no world.
- The package's README and NOTES.md say this was expected and not tested. That was honest. You
  asked for cleanup on reload, and there is none.
- Fix to consider: dispose the world when the component is disabled by a reload, or keep the
  handle in a serialized field and take the living world up again. Both need a test in the editor.

### Minor

**m1. Documents that are not true today.**
- "Different worlds can be used from different threads" (package README, "Threads"), "Different
  worlds share nothing" (`registry.rs`), `FFI.md` 5: see M1.
- `README.md`: "Not compared between systems. CI does not read this file yet." It does, since
  a43fa6b. The same sentence is in the locked `p05_determinism.rs` (header).
- "about 85 minutes" for a gate check (NOTES.md twice, STATUS.md): see section 7. It takes 25.

**m2. A world component that was never active is never freed.** RUN: three such components, each
asked for `World` and destroyed, took the free places from 62 to 59. Unity does not call
`OnDestroy` on them. `World` should refuse while the component has not been active.

**m3. Mutations that no locked test catches** (section 3). The engine's code is right in each case;
only the tests are thin:
- the loader taking -0.0 and 1e-39 as a set mass. The unlocked unit test
  `the_loader_and_the_call_take_the_same_set_masses` catches it;
- the enabled bit missing from the copied states. The unlocked unit test
  `a_count_query_does_not_look_at_the_buffer` catches it;
- caught by nothing at all: the asleep bit missing from the copied states; `retired_slots` or
  `out_of_range_bodies` always 0 in the step report; the memory of a destroyed world never given
  back; a small aborting allocation in `phys_body_destroy`, `phys_shape_destroy`,
  `phys_world_state_hash` or `phys_world_last_error`; no panic guard on `phys_world_create` or
  `phys_world_destroy` (PLAN.md 0.4 admits the last two).

**m4. A file beside `run_tests.py` can replace a module of Python.** `python <folder>/run_tests.py`
looks in that folder first. RUN with two toy files: `argparse.py` beside the script was loaded in
place of Python's own; with `python -P` it was not. Such a file is not locked, so it could print
the lines the gate reads. **None is there today** (`git ls-files`). Fix, yours: lock
`integrations/unity/*.py`, or let `gate.json` run `python -P`.

**m5. The builder's script after the sixth guard refusal** (NOTES.md, "BLOCKED"). By "Rules for every
run" I read `count_variants.py` as a breach: it did what the refused line was for. It touched no
project file and the builder reported it.

## 1. Gate check, format, lint

Started once, alone on its line; 21:10:57 to 21:36:21 (25 min 24 s, with my trials beside it).

    python tools/gate/gate.py check --phase 5 --type build
    VERDICT: GREEN
      [warn] 44 code markers to read (see the marker list)
    Lock code: 0ffc58d78b6f

- 406 workspace tests, 77 locked in debug, 77 in release, 9 of 9 in Unity; 0 failed, 0 ignored.
- **The lock code is not the build run's 3059ba8ac36b.** I take the difference to be your CI patch
  (a43fa6b). Please compare it with the code you noted.
- In the clone with the C# mutation the check ran with `--type gate`. Its only extra line was the
  warning that no review file was there yet.
- The 44 markers are the `unsafe` of `phys_ffi`. I read all of them.
- `cargo fmt --all --check`: exit code 0. `cargo clippy --workspace --all-targets --locked -- -D
  warnings`: clean, in the gate and once more in a clone.

## 2. The diff against the rules

**`phys_ffi`**
- Every `unsafe` block: null, 4-byte alignment and `struct_size` are checked before a read or
  write. What cannot be checked (that the memory is there, and its length) is written down as the
  caller's duty. I found no fault.
- Panics: every export that takes a world goes through the guard; create and destroy have their
  own. True by reading; for those two no test shows it (m3).
- Handles of destroyed worlds: refused. Five wrong versions were all caught.
- Two threads: no data race. M1 is the fault.
- Allocations: each asks first and can be refused. I found none that aborts.

**C#**
- No physics and no conversion. The struct layouts equal Rust's.
- Changing the scene and leaving Play mode free every world. RUN in the editor, free places: 64
  before Play, 62 in U2, 63 after changing to U1, 62 back in U2, 64 after Play.
- Reload: M2. Never active: m2.

**Locked files.** They changed only in commits before the build run and in your CI commit. The
changes to older tests add image version 3 and loosen no tolerance.

**BRIEF section 10 and the "Never" list.** Beyond the findings above I found no breach.

## 3. Mutation trials

37 wrong versions of the real code: 36 in Rust, one in C#. The Rust ones ran against all of
`p05_*`, `p03_state` and `p04_image` in release. A script of mine changed and restored the scratch
clones only.

| Your list | Result | Locked tests that fail |
|---|---|---|
| a mirrored axis | caught | `at_05_01_the_conversion_functions`, `at_05_01_a_unity_world_is_the_mirror_of_an_engine_world` |
| a wrong quaternion sign | caught | the same two |
| angular velocity not converted, in; out | caught, both | `..._mirror_of_an_engine_world` |
| panic guard removed (`with_world`) | caught | `at_05_02_forced_panic`, `..._two_faults_in_one_call`, `at_05_03_float_environment` |
| panic guard removed (create; destroy) | **not caught, twice** | none |
| stale handle: body; shape | caught, both | `at_05_02_bad_handles`; for the body `at_05_04_what_is_refused_and_what_is_kept` too |
| stale handle: destroyed world, its body, a start one too low | caught, all three | `at_05_02_handles_of_destroyed_worlds`, two of them by `at_05_02_bad_handles` too |
| handle of another world | caught | `at_05_02_bad_handles`, `..._every_world_there_is` and two more |
| set mass missing from the image | caught | `at_05_04_the_set_mass_is_state`, `at_03_08_hash_covers_every_field_of_the_schema` |
| set mass missing from the hash | caught | the same two |
| set mass missing from the rollback snapshot | caught | `at_05_04_the_set_mass_is_state` |
| loader takes any mass | caught | `at_05_04_the_set_mass_is_state` |
| loader takes -0.0 and 1e-39 | **not caught** | none; a unit test does |
| small allocation aborts: `with_room`; body create | caught, both | `at_05_05_the_c_interface_without_memory`; for `with_room` three more |
| small allocation aborts: four other calls | **not caught, four times** | none |
| C# struct with two fields swapped (the two velocities of `PhysBodyState`) | caught; that clone's gate check is RED | Unity: `AT_05_02_TheVersionAndTheLayoutOfEveryStruct`, `AT_05_01_ThePushedSceneMovesAsTheLibrarySays`, `AT_05_01_ASceneOfTiltedSpinsFollowsUnitysOwnMaths` |

Of my own:
- **Caught:** shape rotation not converted; an allocation in the step; the busy flag refusing
  nobody (`p05_errors` hung and I ended it after 150 s); `enabled` ignored; `user_tag` dropped;
  dampings swapped; restitution dropped.
- **Not caught by a locked test:** the enabled bit, the asleep bit, the two counts of the step
  report, the memory of a destroyed world (m3).

## 4. CI

Run 51479544111 on a43fa6b: **success. macOS got a machine at the first try.**
- `p03-hashes` (661 lines), `p04-hashes` (391) and `p05-hashes` (169): six files each, Windows and
  Linux x86_64 and macOS arm64, debug and release, "identical line by line".
- The native library loads and answers on all three: "missing functions [], version 0x10000,
  destroy(0) = 1".
- `at_05_03_float_environment` passed on macOS arm64, so the float probe has now run there. It was
  an open limit in NOTES.md.
- Missing platform: wasm32 is built and never run.

## 5. D-052 and D-053

**D-052: accept**, with your second look in Phase 11. The log lines support "cannot be selected" on
6000.3.9f1 and "selected, size not shown" on 6000.7.1f1. "No go yet" follows the plan's own rule.

**D-053, points 2 to 28.** "Surprise" marks what a Unity developer would not expect.

| Point | Judgement |
|---|---|
| 2 enabling makes a new body | accept for ABI 1.0. **Surprise:** the velocity is lost. Needs an on/off call by Phase 11 |
| 3 all or nothing | accept |
| 4 `State` before the first tick | accept |
| 5 no finalizer | accept: a finalizer would call in from another thread. **Surprise:** a lost world keeps its place. M2 must be solved another way |
| 6 `Dispose` throws on `Busy` | accept once M1 is fixed. **Surprise:** `Dispose` should not throw; today it can without the caller's fault |
| 7 runs before other scripts | accept |
| 8 logged once | accept |
| 9 `maxAssets` 0 | accept |
| 10 `World` throws after `OnDestroy` | **change:** also refuse on a component that was never active (m2) |
| 11 place before numbers | accept. **Surprise:** bad numbers with 64 worlds say `CapacityExceeded` |
| 12 four kinds of call | accept |
| 13 either zero | accept: C# code writes `-0f` by accident |
| 14 capacity 0 | accept |
| 15 order of a shape's checks | accept |
| 16 refuses one use early | accept: it cannot matter in practice |
| 17, 18 poisoned world | accept |
| 19, 20, 21, 22, 23 memory | accept: internal, and each is the safe side |
| 24 loader does not compare the two masses | accept: the same rule as for shapes |
| 25 last bits of the principal rotation | accept: deterministic, and CI agrees |
| 26 tests from the document | accept |
| 27 benchmark through the `rlib` | accept: the documents say so |
| 28 scenes made by a script | accept |

Other surprises, not in D-053:
- one failed step, whatever the reason, stops the world component for good;
- changing `Time.fixedDeltaTime` during play (slow motion) is neither followed nor reported;
- a new shape in the inspector starts with rotation (0, 0, 0, 0) and is refused;
- the Transform's scale is ignored, and a Transform moved by hand is put back.

The package's README says all of these. The second is worth an error in the Console.

## 6. May the guard allow `python integrations/unity/run_tests.py`?

**Yes. It opens no new hole, on three conditions:**
1. the whole command is exactly that text: no argument, no variable before it, nothing after it;
2. the working folder is the root of the project, or the same text names another file;
3. m4 is closed first. That hole is there today through the gate check, which runs the same command.

Why it adds no power: the script is locked, and an agent can already start it through the gate
check. `cargo test`, which is allowed, already runs code the agent wrote. The gain is large: the
Unity part takes about 25 seconds.

## 7. Where the time of the gate check goes

**It takes about 25 minutes, not 85.** I found no run of 85 minutes:
- today: 25 min 24 s (section 1);
- the build run's last one: at most 24 min 21 s (commit c8711d8 at 17:53:19, last log at 18:17:40);
- the one of its step 9: at most 28 min 27 s (clone made at 16:46:50, logs at 17:15:16).

From the saved logs of the build run's last check, seconds of test time:

| Part | Seconds | Largest |
|---|---|---|
| `workspace-tests` | 665, of which 658 are the locked tests | `p04_pairs` 202 |
| `acceptance-debug`: **the same locked tests again** | 651 | `p04_pairs` 197, `p04_alloc` 76, `p04_queries` 65, `p04_capacity` 64, `p04_determinism` 64 |
| `acceptance-release` | 106 | `p04_pairs` 38 |
| Unity | about 25 | |

**Proposals. All are in locked files, so yours:**
1. `--exclude phys_acceptance` in `workspace-tests`. The locked tests still run in debug, in the next
   command. **Saves about 11 minutes: 25 becomes about 14.** No test is lost.
2. Run the test programs of one command side by side, two to four at once; today they run one after
   another. The debug part cannot go below `p04_pairs` (about 200 s). Perhaps 6 to 8 minutes in all
   (INFERENCE). `at_05_02_two_calls_at_once` needs two free processor threads.
3. Not proposed: optimised debug builds. They would change what the debug run shows.

## 8. Benchmarks and README

- **E7:** every median in `BENCHMARKS.md` 9.1 to 9.4 matches its raw file; machine, command and
  commit are there. I did not repeat the measurements.
- **E8:** every test named in the two READMEs exists and passed today. The false sentences are in m1.

## 9. The gate

| Item | Judgement |
|---|---|
| G5.1 Unity scene, round trips, handedness | **MET** |
| G5.2 panic and bad handles, the editor survives | **MET** |
| G5.3 spike, evidence, go or no-go | **MET** with your answer to D-052, which is not in DECISIONS.md yet |
| E1 outside gate | **NOT MET**, only you can supply it |
| E2 earlier tests, debug and release | **MET**, here and on three systems |
| E3 criteria mapped to tests | **MET** (NOTES.md) |
| E4 new state saved, restored, replayed | **MET**; three mutations confirm it |
| E5 hashes on every CI platform | **MET**, macOS included; wasm32 missing and listed |
| E6 no allocation in the step | **MET** |
| E7 benchmarks | **MET** |
| E8 limits written, README true | **NOT MET**: M1 and m1. A fix run can supply it |
| E9 gate review says PASS | **NOT MET**: this review |
| E10 you opened U1 and U2 | **NOT MET**, only you can supply it |
| E11 your approval | **NOT MET**, only you can supply it |

## What I did not check

- A built player, IL2CPP, another Unity version, a call from Burst: NOT RUN.
- The picture of the two scenes: nobody has seen it.
- The spike was not repeated. I read its report, not every log.
- STATUS.md after line 1263 was not read.
- The fixes named under M1, M2 and m2 are ideas. I did not build them.
- The Unity test of the float settings with a broken probe: NOT RUN.

**Least sure about:** whether M1 and M2 are worth a FAIL to you. Neither gives a wrong result in one
thread, and M2 is a nuisance of the editor only. I hold to it because M1 breaks a written promise of
the C interface, and README claims have to be true at the gate.

**Slips:** no guard refusal in this run.
