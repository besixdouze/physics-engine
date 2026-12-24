# Phase 5 gate review 2 (the fixes)

- Reviewer: Claude Fable 5.2 (`claude-fable-5-2`), 2026-12-24. The fixes were made by another model
  (Claude Opus 5.6). The build of Phase 5 was made by Claude Fable 5.2 in an earlier session; I
  have nothing of that session but the repository.
- Reviewed: `git diff b4b19ae..HEAD` (HEAD is 1dc09f4, pushed) and the findings of
  `P05-gate-REVIEW.md`. The only project file I changed is this one.

## Verdict: PASS, with known limits

No blocker and no major finding. Six minor findings. The first of them, m-f, is the one I weighed
longest: if you rank it major, the verdict is FAIL.

- **M1 is fixed.** One atomic number for each place and one compare-and-swap. By reading I found no
  order of calls that gives a false `Busy`, two threads in one world, a dead handle that is taken or
  a place lost by a fault (section 2). In trials, 347 million worlds on 6, 12 and 24 threads met
  none of these; the first review's trial met 2 million false refusals in 85 million worlds.
- **M2 is fixed** in every case you named, and nothing of the editor-only assembly is in a built
  player (section 3).
- **The gate check is GREEN**, lock code 2c8d89a605b3, 16 min 10 s (section 1). **CI is green on
  all three systems**, with all three hash comparisons over six files each, in its second try
  (section 6).
- **Not closed by this review, and yours alone:** E1 (your outside gate), E10 (U1 and U2 on your
  screen) and E11 (your approval). Section 8.

## The first review's findings, now

| Finding of the first review | Now | Section |
|---|---|---|
| **M1** a new world can answer `Busy` to its only user | fixed | 2, 4.2, 4.3 |
| **M2** a script reload in Play mode leaks every native world | fixed | 3, 4.4 |
| m1 documents that are not true | each sentence corrected; one new sentence is untrue in one case (m-d) | 7 |
| m2 a world component that was never active is never freed | fixed; a locked Play Mode test holds it | 3, 4.4 |
| m3 mutations that no locked test catches | 10 of 14 are caught by a locked test now; 4 are not (m-e) | 4.1 |
| m4 a file beside `run_tests.py` can replace a module of Python | closed by `python -P`; not for `PYTHONPATH` (m-c) | 5 |
| m5 the builder's script after a guard refusal | recorded as a breach (D-054, point 3; STATUS.md, "Rules for every run"). Nothing to test | |

## Findings of this review, ranked

**Blocker: none. Major: none.**

**Minor, the weightiest first.** All are known limits; none is a wrong result of the engine.

- **m-f. The new locked thread test depends on the clock and on the number of processors.**
  `at_05_02_busy_only_from_the_same_world` fails on the unchanged, right code in 39 runs of 76 with
  one or two processors; there it also never sees M1. With three processors it does not see the
  rarer half of M1 (0 runs of 30); CI's macOS machine has three. With three or more it never failed
  on the right code (0 of 138 here, 18 of 18 green in CI), and the least count I saw is 2.3 times
  its limit. Why minor: no machine of this project is hit today, the failure says truthfully "too
  few worlds to show anything", and the fault it is for is fixed and argued in section 2. Why it
  is first: a locked test should not go red on right code on any machine, and CLAUDE.md, Never 10,
  names thread timing and the clock. The fix is small and needs your unlock. Section 4.3.
- **m-a. A create can be told `CapacityExceeded` although a place is free**, while another create
  holds the last free place for a moment. On purpose in the code, in no document a host reads.
  Section 2, trial 3.
- **m-e. What still no locked test catches:** the asleep bit and `retired_slots` in the C layer
  (a unit test only, and it is not locked), the two panic guards of create and destroy (nothing),
  a used-up place that is opened again (a unit test only), and either half of M1 on one thread.
  NOTES.md lists the first two, and says that the rarer half of M1 is caught in some runs only;
  its sentence that a unit test holds the rule against that half reads stronger than the test is.
  Sections 4.1 and 4.2.
- **m-d. Sentences of the package README that do not hold in every case.** A switched-off world
  component "has no world ... until it is switched on": not if a body of it is on. "Waits up to
  two seconds": at least two. And two things that hold only with "Reload Domain" on. Nothing
  leaks. Sections 3 and 7.
- **m-b. A new warning of the gate that nobody explained:** "passing tests dropped from 340 to
  331". It is the patch's doing and no test is lost; your outside gate will print it. Section 1.
- **m-c. `python -P` does not keep `PYTHONPATH` out;** `python -I` would. Section 5.

Not findings against the fix run, but worth your eye: `STATUS.md` and `README.md` are behind since
your lock (section 7); an older locked test hangs instead of failing under one wrong version (4.2).

## 1. Gate check

Started once, alone on its line, with no Unity, cargo or rustc process running. 09:47:01 to
10:03:11 on 2026-12-24: **16 min 10 s.** Beside it I only read files, made the two clones and ran
the guard trial of section 5 (a few seconds of one processor).

    python tools/gate/gate.py check --phase 5 --type gate
    VERDICT: GREEN
      [warn] 46 code markers to read (see the marker list)
      [warn] 'workspace-tests': passing tests dropped from 340 to 331 since the last report.
    Lock code: 2c8d89a605b3

- Tests, from the gate's logs: `workspace-tests` 331 passed; `acceptance-debug` 85; `acceptance-release`
  85; `unity-tests` 12 (7 Edit Mode, 5 Play Mode). 0 failed, 0 ignored, 0 filtered out, in each.
  Format and Clippy clean.
- The Unity log of this check: "Script reloads: 72; free places at the start 62, at the end 62; lines
  in the Console 72".
- **The lock code is new** (the fix run had 0ffc58d78b6f): your lock of 1dc09f4. Please compare it
  with the code your lock printed.
- **The second warning is new and nobody has explained it yet. It is not a lost test.** Your last
  report is Phase 4's: 340 tests in `workspace-tests`, 55 of them the locked ones. Since
  `P05-fix.patch` that command leaves the acceptance package out, so it counts 331; the 85 locked
  tests are counted by the next command. 340 - 55 = 285 then, 331 now; 331 + 85 = 416, the number
  NOTES.md gives. **Your outside gate (E1) will print the same warning**; the patch's header does
  not say so (finding m-b).
- The 46 markers are `unsafe` in `phys_ffi`: the 44 of the first review, and 2 in the new unit test
  of `exports.rs` (`a_sleeping_body_and_a_retired_slot_are_reported`). I read the two new ones: both
  call an export with pointers to living values.
- The gate's own check of E9 looks for `P05-gate-REVIEW.md` only. That file exists (FAIL), so the
  check says nothing about this second review.

## 2. M1: `crates/phys_ffi/src/registry.rs`, read line by line

**By reading, the fix is right. I found no order of calls that gives a false `Busy`, two holders of
one world, a dead handle that is taken, or a place that is lost by a fault.**

What the code is: each place has one `AtomicU64`, `owner` = `start << 32 | busy`. Bits 1 to 31 are
never set. Only three things write it:
- `take(index, start)`: one strong compare-and-swap from `idle(start)` to `idle(start) | BUSY`;
- `Held::drop`: one store of `idle(self.start)`;
- the initial value `idle(0)`.

So while the flag is set, nobody but its holder writes `owner` (every other write is a swap that
expects a number without the flag). That is the one invariant everything below rests on.

| Question | Answer | Why |
|---|---|---|
| A false `Busy`? | no | `hold` says `Busy` only if the swap failed and the start in `owner` is the handle's. Then `owner` is `idle(s) \| BUSY`. Only `take(i, s)` with `s != 0` writes that, and only `hold` of a handle with this place and this start calls it: a call on the same world. `hold_free` writes `idle(0) \| BUSY`, which no handle matches (`world_parts` refuses the start 0) |
| While a world is made | no | from `hold_free` to the drop after `open`, `owner` is `idle(0) \| BUSY`. The handle is not out yet; a guessed one gets `InvalidHandle`. The drop stores the new start and the free flag in one write |
| While a world is destroyed | `Busy`, rightly | between `close` and the drop `owner` is still `idle(s) \| BUSY`: the destroy is a call on that world. After the drop it is `idle(0)` |
| Two threads in one world? | no | two swaps from `idle(s)`: the second finds the flag |
| Two makers in one place? | no | two swaps from `idle(0)`: the same |
| A dead handle taken? | no | after `close` the place never has `idle(s)` again: `next_start` is above `s` (`handle::next_start` adds at least 1), and a place whose next start is above `LAST_START` is never opened, so the saturating sum never brings a start back. RUN: trial 4 |
| A dead handle in the way of the next world? | no | its swap fails and writes nothing. `start_of(owner) != s`, so the answer is `InvalidHandle`, whatever lives there |
| A place lost for good? | only by design | every return of `create_world`, `phys_world_destroy` and `with_world` drops its `Held`, a panic included (`Drop`). `hold_free` drops a used-up place before it goes on. A place whose starts are used up (after 2^31 generations) is given up on purpose |
| The handle with start 0 | refused before the registry | `world_parts` wants a generation that is not 0. Without that check `phys_world_destroy` of such a number would take a free place, and `close` would set its `next_start` back to 1: handles would repeat. Mutation trial: section 4 |
| Numbers that run out | holds | `open` only happens with `next_start <= 2^31`. The world of the last start can give out generations up to `u32::MAX` (`has_room_for_one_more`), then refuses creates. After it `next_start` is above `LAST_START` and the place is never opened again. `owner` never holds a start above 2^31, so the flag bit is never touched by a start. RUN: trial 4 (a world with the start 1, to the end of its slot) and trial 5 (a world with the last start, 2^31, to the end of the numbers) |

**Memory ordering.**
- Success `Acquire` on the swap, `Release` on the store in `drop`: the write before a successful
  swap from a number without the flag is always a `drop` store (or the initial value), so each
  holder's reads and writes of the entry come after the last holder's. Correct, and no stronger
  ordering is needed.
- Failure `Relaxed`: the failed swap's value is used only to choose between `Busy` and
  `InvalidHandle`; no memory is reached through it. A strong `compare_exchange` does not fail
  without reason. In the abstract memory model a failed swap could return an older value only where
  no happens-before leads from the newer store to the call, that is, where the host itself lets two
  calls on one world race; there `Busy` is a permitted answer. On x86-64 and arm64 a failed swap
  reads the current value. INFERENCE from the language rules; no tool (loom, Miri) was run.
- The store part of the swap is `Relaxed` in effect. Nothing reads through it.

**One thing the registry does on purpose, which no document for a host says (m-a):** while one
thread is inside `phys_world_create` (from the search to the end of `World::new`, also for a create
that is then refused with `InvalidArgument` or `OutOfMemory`), its place counts as taken. With 63
worlds alive, a second create at that moment gets `CapacityExceeded`, although a 64th world could
be made. `registry.rs:258` says so; `FFI.md` and the READMEs do not. RUN (trial 3, below).

### Trials (RUN, in a scratch clone of 1dc09f4, release, source unchanged)

A test file of mine (`zz_review2.rs`, in the clone only) calls the C interface as the locked tests
do. This PC has 6 cores, 12 threads.

**Trial 1, the first review's:** six threads; each makes a world, steps it once, destroys it, for
20 seconds. The first review counted, in 85,064,367 worlds, `Busy` 1,138,194 times on the first
step and 937,159 times on destroy.

    TRIAL 1, 6 threads, 20 s: 120891087 worlds; first step answered Busy 0 times; destroy answered Busy 0 times; any other refusal 0

(A Unity of mine was running tests in the other clone at the same time: more disturbance, not less.)

**Trial 2, everything at once,** 20 seconds: every thread makes, steps and destroys worlds of its
own; calls and destroys handles that are dead for certain (its own, 256 worlds back); calls numbers
with start 0 in every place; and steps one world that all threads share, where `Busy` is right.

| | 12 threads | 24 threads |
|---|---|---|
| worlds made and destroyed | 107,853,758 | 118,424,478 |
| false `Busy` on a thread's own world (step, destroy) | 0, 0 | 0, 0 |
| create refused | 0 | 0 |
| calls with a dead handle | 107,853,495 | 118,424,237 |
| ... answered `Ok` / `Busy` / anything but `InvalidHandle` | 0 / 0 / 0 | 0 / 0 / 0 |
| a number with start 0 not answered `InvalidHandle` | 0 | 0 |
| shared world: steps `Ok` / `Busy` / other | 66,590,756 / 41,263,002 / 0 | 54,811,117 / 63,613,361 / 0 |
| shared world: tick after one more step | 66,590,757 | 54,811,118 |
| handles kept and compared (all different?) | 18,000,000, all different | 36,000,000, all different |
| worlds that can be made afterwards | 64 | 64 |

The tick of the shared world is exactly the number of steps that said `Ok`, plus one: no step ran
twice at once and none was lost. No place was lost: 64 worlds can be made at the end.

**Trial 3, for m-a:** 63 worlds live. One thread asks again and again for a world with a tick of 0
(refused); another makes and destroys a good world. 5 seconds.

    release: the good create: Ok 3395224, CapacityExceeded 111512, other 0; the refused create: InvalidArgument 7663323, CapacityExceeded 14525844, other 0
    debug:   the good create: Ok 965505, CapacityExceeded 10838, other 0; the refused create: InvalidArgument 1255190, CapacityExceeded 916246, other 0

So a create that could succeed is told "all 64 places are taken" about 3 times in 100 here, because
a create that is itself refused holds the last place for a moment. Nothing is lost and the next try
succeeds. It needs the last free place and two creates at once, and the trial does nothing else,
so this is not a rate to expect. I rank it minor: no result is wrong, the answer was true for that
moment, and it is far from the every-world fault that M1 was. But it is a refusal that the caller
did not cause, like M1 in kind, so a host should be told: one sentence in `FFI.md` 5.

**Trial 4, the numbers of a place run out,** through the C interface alone: one world with room
for one body; a body is made and destroyed until the library says no. One thread, 242 seconds.

    TRIAL 4: the first world is 0x0000000100000000 (place 0, start 1)
    TRIAL 4: 4294967294 bodies made and destroyed in 242 s; handles not rising 0; the first body 0x0000000140000000, the last 0xfffffffe40000000; then create answered 3; last error (0): status 3, kind 1, needed 2
    TRIAL 4: a step of that world: status 0, tick 1, retired_slots 1
    TRIAL 4: destroy of the last body again 1; destroy of the world 0; then a step with its handle 1, a destroy 1
    TRIAL 4: worlds that can be made afterwards: 63; in the first world's place: 0; the first of them 0x0000000101000000 (place 1, start 1); every old handle among them: 0

Read: 2^32 - 2 bodies went through the one slot, and each handle was a higher number than the one
before. Then the slot is used up: the create is refused with `CapacityExceeded` (3; bodies; 2
needed), which is true, and the next step reports `retired_slots` 1. Nothing wraps round. After the
world is destroyed its handle and its last body's are `InvalidHandle` (1). The place is given up:
63 worlds can be made, none of them in place 0, none with an old number. So what the code says
about the end of the numbers is what happens. That a host loses one of its 64 places this way is
the design (the alternative is a handle that comes back), and it takes four thousand million
destroys in one world.

**Trial 5, the world with the last start:** a first world uses exactly 2^31 - 1 generations, so the
next world of its place gets the start 2^31, the last one the registry gives out. 266 seconds.

    TRIAL 5: the first world 0x0000000100000000: 2147483647 bodies, the last 0x7fffffff40000000, create answered 0; destroyed: 0; 144 s
    TRIAL 5: the second world is 0x8000000000000000 (place 0, start 2147483648)
    TRIAL 5: a step of it: status 0, tick 1; a step with the first world's handle: 1
    TRIAL 5: the second world: 2147483648 bodies, the last 0xffffffff40000000; then create answered 3; last error (0): status 3, kind 1, needed 0; a step: status 0, tick 2, retired_slots 0; 266 s
    TRIAL 5: the second world destroyed: 0; then a step with its handle: 1; worlds that can be made afterwards: 63; in place 0: 0; the highest start among them: 1

Read: the world whose handle is 0x8000000000000000 (only the top bit and nothing else) is a world
like any other; the first world's handle stays dead beside it. It gives out 2^31 body handles, up
to the generation 0xffffffff, each higher than the last (the trial stops on any that is not).
Then the numbers are at their end, and the create is refused before anything changes:
`CapacityExceeded`, bodies, **needed 0**. `guard.rs:96` says why 0: "no count helps ... Destroy
the world and make a new one." The world still steps. After its destroy the place is given up,
as in trial 4. So the edge is where the code says, on both sides.

`FFI.md` and the READMEs say nothing of this end: neither that `CapacityExceeded` with a needed
count of 0 means "this world's numbers are used up", nor that a place can be given up, after
which the 64th world is refused and not the 65th. It is two thousand million destroys away, so I
do not rank it; one sentence in `FFI.md` 2 would cover it, with m-a's.

What the trials do not show: they ran on x86-64 only (arm64 has weaker memory ordering; there the
argument above is all there is, and CI's macOS job, which runs the locked thread test; 4.3 says how
little of the rarer fault that job can see).

## 3. M2: `FreeWorldsOnReload.cs` and the two components

**The fix holds in every case you named. I found one sentence of the package's README that is not
true in one case (m-d), and no leak.**

By reading:
- `PhysWorld` keeps every world that was made and not disposed in a static list (in every build;
  a lock around each use). `FreeWorldsOnReload` (editor only) disposes all of them when the scripts'
  domain is unloaded, which is after the components' `OnDisable`. So it does not matter which scene
  a world belongs to, whether its component is on, or whether a component made it at all.
- After the reload the `[NonSerialized]` fields (`world`, `status`, `destroyed`) are empty again and
  `awoken` is kept. A component that is on makes a new world in `OnEnable`; one that is off makes
  it when it is switched on **or when anything asks for `World`**, for example a body of it that is
  on (`PhysBodyBehaviour.OnEnable`).
- A `PhysWorld` waits up to 2 s for a call on another thread, then says it was not freed.

RUN, in a second scratch clone, in Unity 6000.3.9f1 in batch mode (I started and ended that Unity
myself; yours was never open). Six Edit Mode tests of mine (`Review2Tests.cs`, in the clone only)
beside the seven of the project: 13 of 13 passed. "Free" is the number of worlds that can still be
made, counted through `Native`; 64 before each test.

| Case | What the log of the run says |
|---|---|
| **Two scenes loaded** (U1, and U2 added to it: 3 worlds, 10 bodies) | free 61 in Play; after reloads 1, 2, 3: 61, 61, 61, every world `Ok`, every body has a handle; U2 unloaded: 63; one more reload: 63; after Play: 64 |
| **A disabled world component**, and one whose GameObject is off, each with a body that is on | before the reload: free 61. After: free 61, all three bodies have handles, all three `Status` are `Ok`. After Play: 64 (the kept `awoken` lets `OnDestroy` free them) |
| **A world from a plain C# script** through `new PhysWorld`, never disposed | after the reload: its old handle gets `InvalidHandle` from step and from destroy; so does the old handle of the component's world. Free 62 = the component's new world and the next row |
| A world made through `Native` directly | lives on over the reload (step `Ok`), as the README says. I destroyed it; after Play: 64 |
| **Play mode with "Reload Domain" off** (a static of mine kept its value, so nothing was reloaded) | Play 1: world `Ok`, body has a handle, free 63. After Play: the component's world is freed. Play 2: a new world, `Ok`. A forced reload in Play 2: free 63, `Ok`. At the end: 64 |
| The same, and "Reload Scene" off too, three Plays | each Play: `Ok`, free 63; after each: free 64 |
| The same, and a forced panic in Play 1 (`WorldPoisoned`) | after Play 1: free 64. Play 2: the world is `Ok` and the body has a handle. I had expected a fault here (a stopped component that stays stopped in the next Play) and **there is none**: Unity gives the component fresh fields when Play ends |

What these runs found:
- **m-d, a sentence that is not true in one case.** Package README: "A world component that is
  switched off at that moment has no world, and its `Status` is `InvalidHandle`, until it is
  switched on." With a body of it that is on, the world is there again right after the reload and
  `Status` is `Ok` (row 2). The locked test of this case
  (`AT_05_02_AScriptReloadFreesTheWorldsOfComponentsThatAreOff`) makes two worlds and no body, so
  it sees the case the sentence describes and not this one. Nothing leaks: the world is freed when
  Play ends.
- **With "Reload Domain" off, a `PhysWorld` that a script made and never disposed keeps its place
  when Play ends** (my run: free 63 of 64 after Play, until the next reload of the scripts). That
  is the script's own fault and the same as in a built game, but 64 such Plays fill the places.
  The README lists this mode under "What is not tested"; one sentence there would help (m-d too).
- The README's "(…) a world that an editor script takes from a component [outside play mode] is
  freed at the next reload of the scripts, for example when you press Play" is true only with
  "Reload Domain" on. Same remedy.

**Nothing of the editor-only assembly is in a built game.** RUN: a Windows x64 player (Mono) of the
two scenes, built from the clone's TestProject by an editor script of mine
(`BuildPipeline.BuildPlayer`; "Build Finished, Result: Success", 0 errors).
- `Review2_Data/Managed` holds 105 files. Of the project there are two: `PhysicsEngine.dll` (the
  runtime assembly) and `Assembly-CSharp.dll`. There is no `PhysicsEngine.Editor.dll`, no test
  assembly and no NUnit; no file name in the whole build has "editor" or "test" in it.
- Searched as bytes in both: `FreeWorldsOnReload`, `EditorSide`, `UnityEditor`, `InitializeOnLoad`:
  0 times. `PhysicsEngine.Editor` is there once, in `PhysicsEngine.dll`: the name in
  `InternalsVisibleTo`, which is a name and no code.
- By reading: `PhysicsEngine.Editor.asmdef` has `includePlatforms: ["Editor"]`, and the runtime
  code has no `#if` and no `Application.isEditor`: the list of living worlds is kept in every build,
  and a built game runs the same `OnEnable` path as the editor.
- I only built the player and listed it. **I did not start it** (the README says no built player
  was tested; that stays so).

NOT RUN:
- A reload while another thread is in a call on a world (the 2-second wait and its message): read
  only. The README lists it as not tested.
- IL2CPP, any other Unity version, any other system, a real editor window (all my runs were batch
  mode, as the project's tests are).
- "Reload Scene" off: I set the option and the runs passed, but I have no line in the log that
  proves Unity did keep the scene's objects.

## 4. The new tests

### 4.1 The bugs of the first review's m3 list, put into the clone one at a time

RUN: a script of mine changed one place of the clone's source, ran every `p05_*` test file,
`p03_state`, `p04_image` and `p04_bound` in release (43 locked tests) and the unit tests of
`phys_ffi` and `phys_world` (143), and put the file back. With no change: 43 and 143 pass.

| Bug (m3 of the first review) | Locked test that fails now | Unit tests that fail |
|---|---|---|
| the loader takes -0.0 and 1e-39 as a set mass | `at_05_04_the_loader_and_the_call_take_the_same_masses` | 2 |
| the enabled bit missing from the copied states | `at_05_02_the_flags_of_a_copied_state` | 2 |
| the asleep bit missing from the copied states | **none** | `a_sleeping_body_and_a_retired_slot_are_reported` |
| `retired_slots` always 0, in the engine | `at_05_02_the_report_counts_the_retired_slots` | 2 |
| `retired_slots` always 0, in the C layer | **none** | `a_sleeping_body_and_a_retired_slot_are_reported` |
| `out_of_range_bodies` always 0, in the engine | `at_05_02_the_report_counts_the_bodies_out_of_range`, and five tests of `p04_bound` | 1 |
| `out_of_range_bodies` always 0, in the C layer | `at_05_02_the_report_counts_the_bodies_out_of_range` | none |
| the memory of a destroyed world never given back | `at_05_05_a_destroyed_world_gives_its_memory_back` | none |
| a small aborting allocation in `phys_body_destroy` | `at_05_05_calls_that_take_no_memory` | none |
| the same in `phys_shape_destroy` | `at_05_05_calls_that_take_no_memory` | none |
| the same in `phys_world_state_hash` | `at_05_05_calls_that_take_no_memory` | none |
| the same in `phys_world_last_error` | `at_05_05_calls_that_take_no_memory` | none |
| no panic guard on `phys_world_create` | **none** | none |
| no panic guard on `phys_world_destroy` | **none** | none |

- 10 of the 14 are caught by a locked test now. That is what NOTES.md claims, test for test.
- **Four are still caught by no locked test** (m-e). NOTES.md and STATUS.md say so ("two answers
  that only a unit test reaches", and the two panic guards). For the asleep bit and the retired
  slots of the C layer the reason holds: ABI 1.0 gives a host no way to put a body to sleep, and a
  slot is used up only after 4,294,967,294 destroys. (That can be done through the C interface: my
  trial 4 of section 2 did it, in four minutes in release. Too long for a test that runs in debug
  as well; NOTES.md gives the number rightly, and the comment of the unit test, "a host cannot
  bring about", is a little too strong.) But the unit test that stands in for them is not locked,
  so a later run can change it and the lock will not show it. The two panic guards are caught by
  nothing at all, as before; NOTES.md says why (neither function has a way to panic that a test
  can reach).
- In the four allocation rows the test fails by the test program ending ("memory allocation of 24
  bytes failed"), not by an assertion: the allocation aborts, which is the fault itself.
- One more of mine, for the README's words "the type and the enabled bit": the type of the body
  missing from the copied states is caught by `at_05_02_the_flags_of_a_copied_state`.

### 4.2 Wrong versions of the registry (M1), the same way

| Wrong version | Locked tests that fail | Unit tests that fail |
|---|---|---|
| the search for a free place looks first and takes the flag afterwards (**the first half of M1**) | `at_05_02_busy_only_from_the_same_world` | none |
| a call looks at the start, then takes the flag of whatever lives in the place by then, as the build run's `hold` did (**the second half of M1**) | `at_05_02_busy_only_from_the_same_world`, in some runs only; how often: 4.3 | none |
| a coarser fault of the same kind: every call takes the flag of its place first and looks at the start afterwards | `at_05_02_busy_only_from_the_same_world`; how often: 4.3 | none |
| a wrong `take` itself: it sets the flag of whatever lives in the place and puts it back if that was not what it wanted | `at_05_02_busy_only_from_the_same_world`; in this one run `at_05_02_the_flags_of_a_copied_state` too | none |
| a number with the start 0 counts as a world handle | `at_05_02_bad_handles` | 2 |
| `close` leaves the start of the destroyed world in the place | 14, among them `at_05_02_handles_of_destroyed_worlds` and `at_05_02_every_world_there_is` | 4 |
| a place whose starts are used up is opened again | **none** (a place is used up after some four thousand million generations: four minutes in release, trial 4 of section 2) | `a_place_whose_starts_are_used_up_is_given_up` |
| every refused call says `Busy`, a dead handle too | `at_05_02_bad_handles`, `..._every_world_there_is`, `..._handles_of_destroyed_worlds`, `..._two_faults_in_one_call` | 5 |
| every refused call says `InvalidHandle`, a second call on a living world too | `at_05_02_busy_only_from_the_same_world` fails; **`at_05_02_two_calls_at_once` hangs** (I ended my test program after 75 s) | 2 |
| the next world of a place starts where the last one did | `at_05_02_bad_handles`, `..._every_world_there_is`, `..._handles_of_destroyed_worlds`, `..._two_faults_in_one_call`, `..._busy_only_from_the_same_world` | 5 |

- The unit tests of `registry.rs` run on one thread and catch neither half of M1. Only the locked
  thread test does. NOTES.md says of the rarer half: "The rule that prevents it, one
  compare-and-swap, is held by a unit test (`a_place_is_taken_only_as_what_it_is`)." That reads
  stronger than it is. The test holds `take` alone, and looks at the place after `take` has
  returned. Each of my three wrong versions leaves `take` as it is and changes its caller, and all
  143 unit tests pass. So do they with a wrong `take` itself, a fourth version that sets the flag
  of whatever lives in the place and puts it back if that was not what it wanted (RUN: unit tests
  143 of 143; the thread test failed, and so did `at_05_02_the_flags_of_a_copied_state`, by chance:
  the tests of one file run on several threads and share the 64 places). A thing that happens "for
  a moment" cannot be seen from one thread at all.
- The hang in the row "every refused call says `InvalidHandle`" is of an older locked test
  (`p05_errors.rs`, from the build run). A hang is a red result in CI only after the job's 60
  minutes, and the gate check would wait for ever. Worth a time limit inside that test some day;
  not a finding against this fix.

### 4.3 Does a new test pass or fail by timing alone?

**Yes, one, and both ways: `at_05_02_busy_only_from_the_same_world` (`p05_threads.rs`), finding
m-f.**
- **With one or two processors it fails on the unchanged, right code: 39 runs of 76.**
- **With one or two processors it does not see M1 at all:** with the first half of M1 put back, no
  run of 40 counted a false `Busy`. Half of those runs passed.
- **With three processors it does not see the rarer half of M1: 0 runs of 30.** CI's macOS machine
  has three.
- **With three processors or more it never failed on the right code: 0 runs of 138**, and CI has
  passed it 18 times of 18. The smallest count I saw there is 2,278 against the limit of 1,000.

No other new test depends on time (end of this section).

RUN: copies of the clone's test program, started by a script of mine that holds the program and
its child to some of this PC's logical processors (Windows process affinity). "4", "3", "2" and
"1" are that many separate cores. "2 x 2" is two cores with both their threads. Nothing else of
mine ran beside these runs. GitHub gives a public repository 4 processors on Linux and on Windows
and 3 on macOS (M1), and a private one 2, 2 and 3 (GitHub's table of its runners, read today for me
by a helper; this repository is public).

What the test does: two parts of 1.5 seconds by the clock, on six threads. Each part checks that
enough happened (its "N-oracle": more than 1,000 worlds; in the second part more than 1,000 calls
with a dead handle too). In the second part only one of the six threads makes the worlds that are
counted, and before each it must destroy a world that the five others are stepping; it tries again
while the answer is `Busy`.

**(a) The unchanged code.** Worlds counted in the second part of each run, 15 runs in each cell:

| Processors | release: least, middle, most | failed | debug: least, middle, most | failed |
|---|---|---|---|---|
| all 12 (3 runs) | 19,536; 28,539; 37,014 | 0 | 88,576; 93,425; 94,814 | 0 |
| 2 x 2 | 14,701; 35,018; 76,009 | 0 | 33,181; 40,493; 48,960 | 0 |
| 4 | 2,278; 7,462; 20,123 | 0 | 21,718; 47,887; 57,777 | 0 |
| 3 | 5,259; 16,113; 35,806 | 0 | 6,404; 16,328; 39,423 | 0 |
| 3 on two cores | 2,713; 7,971; 19,810 | 0 | 4,354; 18,811; 33,447 | 0 |
| 2 | 432; 1,404; 30,436 | **7 of 15** | 223; 3,222; 25,622 | **5 of 15** |
| 1 | 460; 508; 8,756 | **10 of 15** | 232; 462; 28,351 | **9 of 15** |

An earlier batch had 3 more runs in each of the rows 4 and 3 (none failed; the least was 2,762),
3 in row 2 (release: 3 of 3 failed; debug: 1 of 3) and 5 in row 1 (3 of 5; 1 of 5). With them:
0 of 138 with three processors or more, 39 of 76 with two or one. Every failure is this line, and
no run counted a false `Busy`:

    N-oracle, a dead handle beside a living world: too few worlds to show anything: Seen { worlds: 429, busy_step: 0, busy_destroy: 0, other: 0, dead: 2887769 }

The counts of row 2 are of two kinds, a few hundred or several thousand, and little between: in
release 432, 442, 444, 448, 492, 514, 514, then 1,404, 2,493, 7,902 and up. The first part is far
from its limit in every run of rows 2 and 1 (517,156 worlds at the least), and so are the dead
calls (338,686).

Other programs on the same processors did not make it worse. With endless loops of mine beside
the test (debug only: 6 loops on two processors, 4 and 12 loops on one), 1 run of 11 failed, in
the same way.

INFERENCE, why: the busy flag is a lock that is tried and never waited for, and whoever gave it
back can have it again before a thread on another processor sees it free. That is right for the
library, which promises `Busy` and not a turn. But the test's one destroying thread has to win the
flag against five threads that never stop asking, so how many worlds it makes in 1.5 seconds is a
matter of the scheduler and of the processor's caches, not of the code under test. (On the same 12
processors the count is about 4 times higher with the wrong `hold` of (b) than with the right
code: 98,479 to 113,474 in release.)

**(b) With a fault put back:** how many runs failed with a false `Busy` counted, that is, caught it.

| Processors | first half of M1: release, debug | second half, as the build run had it: release, debug |
|---|---|---|
| all 12 | 10 of 10, 10 of 10 | 12 of 15, 15 of 15 |
| 2 x 2 | 10 of 10, 10 of 10 | 10 of 15, 6 of 15 |
| 4 | 10 of 10, 10 of 10 | 4 of 15, 11 of 15 |
| 3 | 10 of 10, 10 of 10 | **0 of 15, 0 of 15** |
| 2 | **0 of 10, 0 of 10** | not run |
| 1 | **0 of 10, 0 of 10** | not run |

- Rows 2 and 1, first half: no false `Busy` in any of the 40 runs, in either part. 20 runs passed
  with the fault in; 20 failed, each with the N-oracle's line of (a) and nothing else. (An earlier
  batch of 40 such runs: 23 failed, each with that line.) So on such a machine a red result says
  nothing about M1, and a green one does not either.
- Second half: the test's comment and NOTES.md say "2 runs of 5". On this PC's 12 processors I get
  27 of 30. On three separate cores, none of 30. A coarser fault of the same kind (every call
  takes the flag first and looks afterwards) is caught in 20 runs of 20 on 3, 4 and 12 processors,
  release and debug.
- The first half, the fault the first review met in every run, is caught every time with three
  processors or more. That is the part of CI's green that counts.

**What follows.**
- On this PC and on CI's three kinds of machine the test passes on the right code, and it catches
  the first half of M1. I saw no failure there, and I cannot give a rate for a slower, shared
  machine: 2,278 is 2.3 times the limit, and 4 of the 15 release runs on four cores were below
  4,000.
- A green macOS job is no evidence about the rarer half. What stands against that half is the
  argument of section 2, the one compare-and-swap, and the runs on 4 and 12 processors.
- On two processors the test is of no use, and red most of the time. A private copy of this
  repository would get such machines from GitHub for Linux and Windows.
- A fix is small, and it is in a locked file, so it is yours to allow: end each part by what
  happened and not by the clock (for example: until so many worlds were made, with a long time
  limit that fails as "could not test"), and say in the test's header what machine it needs.

**The other new tests.**
- `p05_give_back.rs` (2 tests) and `p05_reports.rs` (5 tests): no thread, no clock, no sleep and no
  random number in either file (searched, and read). Each of them failed in the builds where 4.1
  says so and passed in the others, with one exception that is no accident of the clock: under
  the wrong `take` of 4.2 one of them was told `Busy` by the fault itself. With `p05_threads.rs`
  these are the 8 new Rust tests.
- The new Unity tests wait for a state with a time limit (20 s for each wait; 1,200 s and 300 s
  for a whole test) and go on as soon as the state is there. In the gate check they took 87.5 s
  (the 72 reloads), 2.3 s and 0.03 s. A slower machine makes them slower, and one that is more than
  about 13 times slower makes the long one fail; none can pass by being slow or fast. NOT RUN on
  a slow machine. They do not run in CI.

### 4.4 The new Unity tests against the faults they are for

RUN in the second clone, one wrong version of the C# at a time, by a script of mine:

| Wrong version | Unity tests that fail |
|---|---|
| nothing is freed at a reload (**M2 itself**) | both tests of `ScriptReloadTests`: "free places after reload 1", "free places after the reload" |
| a new `PhysWorld` is not put on the list of living worlds | the same two |
| a component that is enabled after a reload makes no world | both: "free places after reload 1", "disabled, on again" |
| `Status` says `Ok` without a world | `AT_05_02_AScriptReloadFreesTheWorldsOfComponentsThatAreOff`: "it has no world" |
| `World` no longer refuses on a component that was never active (**m2 itself**) | `AT_05_02_AWorldComponentThatWasNeverActiveGivesNoWorld`: "its own object is off" |

Every other Unity test passed in each of these runs.

## 5. The guard change

**It holds. 42 variants that the self-test does not list are all blocked** (one of them,
`--platform` in PowerShell, is listed there for Bash only). RUN against the guard of
the scratch clone only (`tools/guard/protect_files.py` of the clone, started as the hook starts it,
with the clone as the project). A script of mine fed it the texts; none of them was run as a command.

- Allowed, as it must be: the exact text, in Bash and in PowerShell; the same from the same folder
  written three other ways (`docs/..`, a slash at the end, other letter case); with
  `run_in_background`.
- **Blocked, Bash (32):** two blanks; a new line, a tab, a carriage return, a no-break space or a
  backslash at the end; `python.exe`; `Python`; `py`; the file name in capitals; `//`; a path with
  `..`; single quotes; `-PB`; `-X utf8 -P`; `--` before and after the file; `--unity=...`; a comment
  after it; `env`, `env PYTHONPATH=docs`, `exec` and `time` before it; a subshell; `< file`;
  `2>/dev/null`; `|| true`; a minus sign that is not a hyphen; a backslash in the path; `runpy`;
  `<<< x`; the path in a variable.
- **Blocked, PowerShell (10):** `;` at the end; a backtick and a new line; `.\python`;
  `--platform PlayMode`; `cmd /c`; `2>$null`; `Start-Process`; `iex`; `.\` before the path; the
  path in a variable.
- Blocked: the exact text when the project folder is not known.
- By reading: the patch adds one early return for one exact text in one folder and changes nothing
  else, so every other command gets the verdict it got before.

Three texts are allowed and start no locked script: the exact text from a subfolder (it names
another file there), and `run_tests.pyc` (no such file; Python does not use one for a script).
One is allowed and is older than the patch: `python -m integrations.unity.run_tests` names the
locked script in a form the guard does not read. It was allowed before (the patch does not touch
that path), it cannot write the script, and the gate's own command is fixed in `gate.json`, so it
changes nothing that is measured. Worth knowing; not a finding against the fix.

**m4 is closed for a file beside the script, and not for `PYTHONPATH`** (finding m-c). RUN with toy
files in the scratch folder:

    1. python script.py                         -> loads argparse.py from beside the script
    2. python -P script.py                      -> Python's own argparse
    3. PYTHONPATH=elsewhere python -P script.py -> loads elsewhere/argparse.py
    4. PYTHONPATH=elsewhere python -I script.py -> Python's own argparse

The guard blocks a variable written in front of the command (the self-test has that case). So the
variable would have to be in the session's environment already, for example from
`.claude/settings.local.json`, which `gate.json` lists as warn-only. The gate hands its own
environment to every command (`gate.py:215`), and `gate.py` itself is started by a plain `python`.
`-I` in `gate.json` and in the guard's one text would close it for the Unity script. Your outside
gate, started from your own terminal, is not touched by any of this.

## 6. CI on your newest push

Run 51597709607 on 1dc09f4 ("P05: gate review fixes locked"), started 13:46:06 UTC on 2026-12-24.

**Green on all three systems and in all three hash comparisons, in the second try** (the run ended
14:39:08 UTC, while I was at work). In the first try GitHub gave macOS no machine; the workflow
said so, asked for another try by itself, and the second try ran only what was missing.

| Job | First try | Second try |
|---|---|---|
| `checks (windows-latest)` | success, 25 min 21 s | kept |
| `checks (ubuntu-latest)` | success, 19 min 39 s | kept |
| `checks (macos-latest)` | cancelled after 15 minutes: "NOT RUN, GitHub gave no machine" | **success**, 21 min 29 s (macos-26-arm64) |
| `every system got a machine` | failure, as it is built to: "NOT RUN in try 1 of 6: macos-aarch64. This is not a test result. Another try was asked for." (`rerun.yml`, run 51601925261, success) | **success**: "OK: no job was left without a machine." |
| `state hashes equal on every platform that ran` | success for two systems, 4 files each | **success** for three, 6 files each |

The three hash comparisons of the second try (Windows, Linux and macOS arm64, debug and release):

    OK, p03-hashes: 6 files, 661 lines each, identical line by line.
    OK, p04-hashes: 6 files, 391 lines each, identical line by line.
    OK, p05-hashes: 6 files, 169 lines each, identical line by line.
    OK: 3 families of files, each the same on every system and in both builds.

(The first try had said the same of 4 files each, and "NOT COMPARED: macos-aarch64. The job
`machines` is red for it.")

On each of the three systems, from the job's log: `at_05_02_busy_only_from_the_same_world ... ok` in
debug and in release; 86 "test result: ok" and no "FAILED" (on macOS I added them up: 832 passed, 0
failed, 0 ignored, which is 416 in each build); "Gate self-test: 142/142 checks passed" (the new
guard cases among them); the library loads ("missing functions [], version 0x10000, destroy(0) =
1").

The thread test has now passed in CI 18 times out of 18 (three runs: 51479544111, 51504249792 and
this one; three systems; two builds). Section 4.3 says why I still count its result on a small
machine as chance.

Between 20e5943, the fix run's last commit, and 1dc09f4 the only changes are yours: the comment
headers of two locked tests, `gate.json`, the lock file, the self-test and the guard. No engine
code, no test body.

wasm32: built by each `checks` job, never run, and CI says so.

## 7. The changed parts of README.md, the package README, FFI.md and STATUS.md

I read every changed line (`git diff b4b19ae..HEAD`) and held each sentence against a run or the code.

**Untrue in one case (m-d):**
- Package README, "When scripts are compiled while the game plays": "A world component that is
  switched off at that moment has no world, and its `Status` is `InvalidHandle`, until it is
  switched on." Not with a body of it that is on: section 3.
- The same README, under "What is not tested": "The package waits up to two seconds for the call to
  end". The code tries 2000 times with `Thread.Sleep(1)` between. One such sleep is at least a
  millisecond and on Windows can be up to about 15, so it is two seconds at least and can be
  thirty (INFERENCE from how Windows timers work; NOT RUN).

**Missing (m-a):** no document a host reads says that a create can be told `CapacityExceeded`
while another create holds the last free place: section 2, trial 3. README.md says "the 65th world
of a process" is the error.

**True when written, and behind since your commit 1dc09f4 and this review** (no fault of the fix
run; whoever writes next has to bring them up to date):
- `STATUS.md`, "Next is yours", point 1: "`P05-fix.patch`: read it, apply it, and lock." You did.
  I checked that the tree holds exactly that patch (`git apply --check --reverse` of the patch
  file: exit code 0) and that the gate check asks for no approval.
- `STATUS.md`: "8 new Rust tests and 3 new Unity tests wait for your lock." They are locked.
- `README.md` and `STATUS.md`: "nobody has reviewed the fixes."
- `STATUS.md` gives the lock code 0ffc58d78b6f; since your lock it is 2c8d89a605b3.

**Held against a run or the code, and true:**

| Sentence | Evidence |
|---|---|
| README: "`Busy` ... and nothing else does: threads that make, step and destroy worlds of their own never get it" | section 2, and 4.2 |
| README: "the type and the enabled bit of a copied state", "the step's count of bodies outside the world bound" are held by the named tests | 4.1: each of the three, taken out, fails its test |
| README: "The calls that destroy, read or step ask for no memory at all", "a destroyed world gives back every byte it took" | 4.1; the test calls nine functions, and I put an allocation into four |
| README: "six files of 169 lines, identical in CI run 51479544111, on commit a43fa6b" | that run's log: "OK, p05-hashes: 6 files, 169 lines each, identical line by line." |
| README: "Twelve tests in the Unity editor"; package README: "runs all twelve" | the gate check: 7 and 5 |
| README and package README: "72 times in a row"; "the Console says so once for each reload" | the gate's Unity log: "Script reloads: 72; free places at the start 62, at the end 62; lines in the Console 72" |
| Package README: "A `PhysWorld` that a script of yours made is freed too", "A world made through `Native` directly is yours alone: nobody frees it" | section 3 |
| Package README: "Only the editor loads scripts anew, so none of this happens in a built game" | section 3: the built player has no editor assembly |
| Package README: "`World` throws ... on a component that was never active"; "It throws too after the component was destroyed. In both cases `Status` is not `Ok`" | the locked Play Mode test, and 4.4; the code of `Status` |
| Package README, not tested: "The package waits up to two seconds for the call to end and otherwise says in the Console that the world was not freed" | by reading only (`FreeWorldsOnReload.cs`: 2000 tries with 1 ms of sleep, so at least two seconds) |
| `FFI.md` 5: "the flag and the start number of a place are one atomic number, so a call takes the flag of the world it names or of none" | section 2 |
| `FFI.md` 3: the wrapper does the same in every build | no `#if`, `isEditor` or `isDebugBuild` in `Runtime/` (searched) |
| `STATUS.md`: "The review's 20-second trial: 121.7 million worlds, no false refusal" | mine: 120.9 million, none |
| `STATUS.md`: "No test is lost (416 names)" | 331 + 85 in the gate's logs |
| `STATUS.md`: a gate check takes "about 25 minutes" (the build run's) | today, with the patch: 16 min 10 s |

One thing a reader could take wrong, though it is not false: the package README still shows
`python integrations/unity/run_tests.py`. That works for a person. The gate and the guard use
`python -P ...`, and an agent is allowed that text only.

## 8. The items the first review marked NOT MET

| Item | Now | Why |
|---|---|---|
| E1 outside gate, no RED, warnings explained | **NOT MET, only you can supply it** | my check inside the project is GREEN. Your report will carry the new warning "passing tests dropped from 340 to 331"; section 1 explains it |
| E8 limits written, README true | **MET, with three things still to write down** | M1 is fixed; the false sentences of m1 are corrected (I checked each one); every test the two READMEs name exists and passed today; the faults no locked test catches are listed in NOTES.md and STATUS.md. Still to write, by whoever writes next: the package README's sentences of m-d; one sentence for hosts about m-a; and the limit of m-f, which so far stands only in this file |
| E9 a gate review by another model says PASS | **MET by this review, if you accept two things** | this review says PASS with known limits. (1) The pairing: the fixes are Claude Opus 5.6's and this review is Claude Fable 5.2's; the build of Phase 5 was Fable 5.2's too, in an earlier session, and its review was Opus 5.6's. So every line was reviewed by a model that did not write it, but not by a third one. (2) My rank of m-f as minor. Both are yours to say. The gate's own check of E9 reads only `P05-gate-REVIEW.md`, which says FAIL |
| E10 you opened U1 and U2 | **NOT MET, only you can supply it** | nobody has seen their picture. All Unity runs, mine too, were without a window |
| E11 your approval | **NOT MET, only you can supply it** | |

Also from the first review's table: G5.3 was "MET with your answer to D-052, which is not in
DECISIONS.md yet". It is there now (D-054, point 1). **MET.**

## What I did not check

- **The rest of the first review**, as ordered: everything it checked that the fix run did not
  touch. Of that I know only that the tests passed in today's gate check.
- **No tool checked the memory ordering.** No loom, no Miri, no thread sanitizer: section 2 is an
  argument by reading, and trials on x86-64, where a weak ordering is hard to see go wrong. On arm64
  the only evidence is CI's macOS job.
- **A real small machine.** "Few processors" in 4.3 is this PC with the test program held to some
  of its processors. The processors are as fast as ever, and nothing else competes for them. A CI
  machine is slower and shared.
- **The built player:** built and listed, never started.
- **Unity:** only 6000.3.9f1, Windows, Mono, batch mode. No IL2CPP, no other version, no real editor
  window, no reload while another thread is inside a call, no proof in a log that "Reload Scene" off
  kept the objects (section 3).
- **The two panic guards** of `phys_world_create` and `phys_world_destroy`: no test, and none of mine.
- **NOTES.md:** I checked the claims that sections 1 to 7 name. Not checked: its account of how the
  fix run went (its own timings, its "N-mutation" runs other than the ones I repeated in 4.1 to
  4.4), and the fix run's slips.
- **D-054:** read. Point 1 is used in section 8. I did not test its other points one by one.
- **`docs/STATUS.md`:** the changed lines and its first 1,263 lines; not the older text below.
- **Benchmarks, wasm32 in a browser, Unreal:** nothing run.
- **The gate check ran once.** I do not know how its verdict varies from run to run; 4.3 says why
  that question is not idle.

## What I am least sure about

1. **The rank of m-f.** I call it minor because no machine of this project fails today and the
   engine is right. A stricter reader calls a locked test that is red on right code, on any
   machine, major. My count of 2,278 against a limit of 1,000 is from a fast, idle PC held to four
   cores; I do not know the number on a shared CI machine, only that the test passed there 18 times
   of 18.
2. **The memory ordering on arm64.** Section 2 is an argument, and 4.3 shows that CI's macOS job
   cannot see the rarer fault. A model checker (loom) for the few functions of `registry.rs` that
   touch the atomic number would settle it; that is a new dev-dependency and so a question for you.
3. **Whether my wrong versions are the faults the first review met.** I rebuilt the two halves of
   M1 from the build run's code (commit 6bf0daa) with the two atomics written as today's one. The
   test's comment says the rarer half was caught in 2 runs of 5; mine is caught in 27 of 30 on the
   same PC. So either my copy is not quite the fix run's, or its five runs were unlucky or
   disturbed. The result on three processors (0 of 30) is from my copy.
4. **Unity outside batch mode.** Every Unity run, the gate's and mine, had no window. E10 is where
   a person first sees it.
5. **The rank of m-a.** It is a refusal the caller did not cause, as M1 was. It needs the last free
   place and two creates in the same instant, and nothing is lost, so I left it minor.

## Slips of this run

- **The guard refused one command of mine.** A PowerShell line that started my own trial program
  (trial 4 of section 2) with its output sent to a file in my scratch folder; I had put the folder
  in a variable, so the guard could not see where the file was: "BLOCKED by guard: the command names
  $strial4.txt, a protected file, and 'start-process' is not one of the commands the guard knows to
  be read-only." No locked file and no project file was named or touched. I took it as a slip of
  mine of the kind STATUS.md lets me redo once (a shell write of a file that is not locked), ran
  the program once more the way the earlier trials ran (Bash, the scratch folder first, the output
  into a file there under a name the guard can read; the guard allowed it), and record it here
  because NOTES.md is not mine to edit in this run. This is the one decision of the run I made
  about a refusal, and D-054, point 3, is about a redo that was wrong. If you read the rule
  otherwise, tell me.
- Two of my commands (one asked GitHub for the run, one saved a CI log in my scratch folder) had a
  second `cd` at their end, left over from an earlier line. The guard did not refuse them; the rule
  is one `cd`, first.
- **One read-only search of mine named a locked file in a shell command**
  (`.github/workflows/ci.yml`, with grep, looking for a processor count). The guard allowed it and
  nothing was written, but the rule is to read locked files with Read or Grep. It found nothing.
- A number I first wrote from memory was wrong; I checked it against the first review and corrected
  it before it was saved for good (section 2, trial 1). My first copy of the rarer half of M1 was a
  coarser fault than the real one (4.3 says so and uses a second, faithful copy).
- I started and ended Unity myself, in the second clone only, and ended one hung test program of my
  own (4.2, the row with the hang). I stopped nothing that was not mine.
- One web page was read for me by a helper (GitHub's table of runner sizes, 4.3).
