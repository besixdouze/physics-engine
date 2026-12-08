# Source diff

````diff
diff --git a/docs/BRIEF.md b/docs/BRIEF.md
index 2f6c151..41ba846 100644
--- a/docs/BRIEF.md
+++ b/docs/BRIEF.md
@@ -10,13 +10,15 @@ This file is locked. To change it, write the proposal in `docs/research/BRIEF_CH
 
 ## 1. Goals
 
+Priorities when goals compete (DECISIONS.md D-006): first, developer adoption (usable and fully
+functional for big indie co-op games, Unity first); second, written from scratch.
+
 - [REQ] A 3D rigid-body physics engine written from scratch in Rust, built with Claude Code.
 - [REQ] A tool for developers: they download it and use it in their own games. It must solve real
   problems they have (section 3), not only run demos.
 - [REQ] Main target: 3D games made in Unity and Unreal, especially chaotic co-op "friendslop"
   games such as PEAK, R.E.P.O., Lethal Company and Backrooms-style games.
 - [REQ] It offers a real reason to try it instead of what already exists.
-- [REQ] It is a resume project. I must be able to explain how every part works.
 - [REQ] A nice interactive 3D viewport to spawn and move blocks and other shapes and test collisions.
 - [REQ] The browser version is a limited preview. It must never weaken the main engine.
 - [REQ] Optimized: no unnecessary draw calls, stable with large piles of objects, no crashes.
@@ -58,36 +60,63 @@ Not goals: shipping a game, building a game engine, playing audio, or doing netw
 
 Re-verify each item in Phase 0 and add what is missing.
 
-- Rapier (Rust): snapshots and optional cross-platform determinism.
+- Rapier (Rust): snapshots and optional cross-platform determinism. It ships C bindings with an
+  ABI check function and a C# example.
   https://rapier.rs/docs/user_guides/rust/determinism/
+  https://github.com/dimforge/rapier/blob/master/bindings/c/README.md
 - Jolt (C++): saves and restores simulation state.
   https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md
 - Box3D (C): continuous collision, cross-platform determinism, recording and replay.
   https://box2d.org/posts/2026/06/announcing-box3d/
-- box3d-unity: open-source Unity bindings for Box3D.
+- box3d-unity: open-source Unity bindings for Box3D (latest tag v0.8.4; its README calls its
+  status early), with determinism record and replay and a collision debugger.
+  https://github.com/Suvitruf/box3d-unity
   https://discussions.unity.com/t/box3d-for-unity-c-bindings-for-erin-cattos-new-3d-physics-engine/1730144
 - unified-box3d: a Box3D port to Odin that adds whole-world snapshots for rollback, made for
-  co-op games. https://github.com/FylmTM/unified-box3d
-- Photon Quantum (Unity): deterministic predict and rollback with its own 3D physics.
-  https://blog.photonengine.com/quantum-3-1-stable-release/
+  co-op games. It states that loading a snapshot is safe on any bytes.
+  https://github.com/FylmTM/unified-box3d
+  Two forks of Box3D add rollback snapshots as well: https://github.com/erincatto/box3d/issues/134
+- Photon Quantum (Unity): deterministic predict and rollback with its own 3D physics. Version 3.1
+  added ragdolls that stay in sync on all clients. It ships "Quantum Friendslop", a sample game of
+  this genre with grab, carry and throw, ragdolls and jointed props; one player at a time holds a
+  prop. https://blog.photonengine.com/quantum-3-1-stable-release/
+  https://doc.photonengine.com/quantum/v3/game-samples/friendslop/overview
+- Photon Fusion (Unity): networks Unity's own physics in three ways, including full prediction and
+  re-simulation. https://doc.photonengine.com/fusion/v2/manual/physics
+- Klotho: an open-source deterministic rollback framework with its own fixed-point physics, for
+  Unity and Godot. https://github.com/xpTURN/Klotho
 - Unity physics backend API: may let a native engine run underneath Unity's own Rigidbody and
-  Collider components. Not proven: a community project's PhysX backend is only a stub
+  Collider components. Not proven for this engine, or on my Unity version (6000.3): a community
+  project runs PhysX 5 as a backend on Unity 6000.6.3f1 or newer, with listed gaps
   (https://github.com/lge-ros2/unity-physics-backends), and a forum report says a registered
   backend cannot be selected
   (https://discussions.unity.com/t/iunityphysicsbackendsystem-a-registered-backend-can-never-be-selected-because-native-plugins-load-after-backendsystem-select-6000-3-and-6000-6/1738344).
+  A staff post of 2026-09-15 says the load-order problem is fixed in 6000.6.3f1 and the 6000.7
+  betas, and that 6000.3 is in the works
+  (https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988).
   Phase 5 investigates it.
 - Unreal Chaos: its Networked Physics has a built-in resimulation mode that rewinds the physics,
   applies the server's corrections and simulates forward again. Check its current maturity.
   https://dev.epicgames.com/documentation/en-us/unreal-engine/networked-physics-overview
+- Havok: Havok Physics for Unity, a package for ECS projects, is dropped from Unity's plans from
+  6.3 on (https://unity.com/products/pricing-updates). A Havok backend for GameObject projects is
+  off Unity's roadmap (`docs/research/COMPARISON.md` section 4).
 - Also assess PhysX, Unity Physics (DOTS) and Avian.
 
-Determinism, rollback, replay and Unity bindings are NOT unique.
-
-[PROPOSED] Candidate position, a HYPOTHESIS to test: **co-op physics that is proven to behave under
-bad networks.** Grab, carry, rope and ragdoll that stay stable with several players, full
-rollback-safe state, an easy Unity package, and a public test lab (`tools/netlab`) where anyone can
-re-run the latency and packet-loss results. Phase 0 must say plainly if someone already offers this
-or if the gap is not real. No marketing claim without a test or a cited source.
+Determinism, rollback, replay, Unity bindings, a C ABI from Rust and validated snapshots are NOT
+unique.
+
+Position (DECISIONS.md D-001, accepted 2026-12-02): **a from-scratch co-op physics
+engine built in the open, and a public lab that measures how any engine, this one included, behaves
+for carrying, ropes and ragdolls under stated network conditions.** It replaces the earlier
+candidate, "co-op physics that is proven to behave under bad networks": Phase 0 found that others
+already offer most of that. The planned features are unchanged: grab, carry, rope and ragdoll that
+stay stable with several players, full rollback-safe state, an easy Unity package, and the lab
+(`tools/netlab`), where anyone can re-run the latency and packet-loss results. As a product that
+studios would adopt, the case for this engine is NOT SHOWN until the kill tests (ROADMAP G2.7)
+have run. After their results I decide between this project's own engine and building on an
+existing one. No claim of being first or unique. No marketing claim without a test or a cited
+source.
 
 ## 5. Scope
 
@@ -123,7 +152,8 @@ or if the gap is not real. No marketing claim without a test or a cited source.
 
 ### 5.4 Netcode readiness (the engine itself does NO networking)
 One networking model does not fit every game, so support both [PROPOSED]:
-- Rollback or lockstep: fixed ticks, ordered inputs, determinism, full save and restore.
+- Rollback or lockstep: fixed ticks, ordered inputs, determinism, full save and restore. Rollback
+  is for small active scenes: every re-played tick costs a full step (section 8).
 - Host-authoritative with prediction or state sync: read and set body state, apply corrections,
   keep resting and sleeping bodies at rest, report which bodies changed. Visual smoothing of
   corrections belongs on the rendering side and must not change simulation state.
@@ -226,7 +256,13 @@ One networking model does not fit every game, so support both [PROPOSED]:
   projectile against a thin wall.
 - [PROPOSED] Benchmarks: 1,000 awake bodies and a 5,000-body settling pile. Record CPU, OS, build
   flags, thread count, median and worst-percentile step time. Goal to evaluate: 1,000 awake bodies
-  within 8 ms per 60 Hz tick on my machine.
+  within 8 ms per 60 Hz tick on my machine. This goal is for host-authoritative scenes. Meeting it
+  does not make rollback possible: re-playing k ticks and running the new one costs at least
+  k + 1 step times inside one frame.
+- [PROPOSED] A second, separate goal for rollback: a two-player carry scene with 200 awake bodies
+  steps in 0.5 ms or less, so that 10 re-played ticks and the new one take 5.5 ms plus save and
+  restore. Both numbers are placeholders with no measurement behind them. Numbers from the phase 8
+  prototypes replace them, recorded in `docs/DECISIONS.md`.
 
 ### 8.1 Big piles
 Simulating a pile and drawing it are two separate problems. Solving one does not solve the other.
diff --git a/docs/CHAT_HANDOFF.md b/docs/CHAT_HANDOFF.md
index 15f4439..96e1e1f 100644
--- a/docs/CHAT_HANDOFF.md
+++ b/docs/CHAT_HANDOFF.md
@@ -5,7 +5,7 @@ are what you know about my project. If you need another file, ask for it by name
 
 ## The project
 A 3D rigid-body physics engine written from scratch in Rust with Claude Code. It is a tool for
-developers of co-op games, Unity first and Unreal later. I must be able to explain every part.
+developers of co-op games, Unity first and Unreal later.
 `BRIEF.md` says what to build, `ROADMAP.md` the phases and gates,
 `STATUS.md` where it is now and `DECISIONS.md` what was decided. This file does not repeat the
 current state, so that it cannot go out of date.
diff --git a/docs/DECISIONS.md b/docs/DECISIONS.md
index 187cd89..e3aa0b8 100644
--- a/docs/DECISIONS.md
+++ b/docs/DECISIONS.md
@@ -339,6 +339,9 @@ is about the lab, not the engine.**
 - Approved by user: yes, 2026-12-02. Accepted as written; only the label "Decision (proposed)"
   became "Decision". The numbers marked [PROPOSED] stay proposals: Phase 1 fixes them before
   any test runs (D-005).
+  (Phase 1 run of 2026-12-02: the numbers of tests 2 and 3 are now fixed in
+  `docs/spec/ACCEPTANCE.md` section 2. D-015 lists where they differ from the text above.
+  The text above is left as it was approved.)
 
 ### D-003: Machine, platforms and Unity version
 - Phase: 0
@@ -409,12 +412,15 @@ is about the lab, not the engine.**
     cannot be called at all, because stable Rust refuses to compile a call to an unstable
     method. Then no ban is missing in practice. A gap opens if the pin is a nightly build, or
     when Rust makes one of the four stable and the pin moves to that version.
-- Status: **accepted, not applied.** The user said on 2026-12-02 not to apply it now. The file
-  is locked and Claude Code did not touch it. The exact change is in
-  `docs/phases/phase-00/P00-locked-files.patch` (second version, 66 entries), and
-  `docs/research/BRIEF_CHANGES.md` (BC-35) shows the same text. The user applies it through
-  the unlock steps and then locks again. It has to be in place before the Phase 2 build run,
-  which copies this file into every core crate.
+- Status: **applied and locked** (updated in the Phase 1 run of 2026-12-02; before that this
+  line said the list was accepted and waiting). The user applied
+  `docs/phases/phase-00/P00-locked-files.patch` by hand on 2026-12-02 (commit ae58d3d) and
+  locked again. `tools/gate/core-clippy.toml` now has the 66 entries, 33 for each float type.
+  Its hash in `tools/gate/protected.lock.json` is `45cc81a4...`, the value the patch
+  predicted. `docs/research/BRIEF_CHANGES.md` (BC-35) shows the same text. Claude Code did
+  not touch the file.
+  - NOT TESTED: whether Clippy accepts the list. Rust is not installed on this PC.
+  - Still to do: the 8 deferred entries, when the toolchain is pinned in Phase 2 (below).
 - What would make us change it: Phase 2 finds that Clippy rejects an entry; or the solver needs
   one of these methods and no deterministic replacement can be written.
 - Approved by user: yes. The list on 2026-12-01 ("Accept the clippy ban list"). On 2026-12-02:
@@ -438,13 +444,14 @@ is about the lab, not the engine.**
     that a gate item in the roadmap.
   - **BC-01 to BC-04 accepted**, on the condition that Claude Code had read them in full. It
     had, on 2026-12-02. What was read, and what the reading turned up, is in BRIEF_CHANGES.md
-    section 9. Not applied: BRIEF.md is locked, and the exact wording for the brief is not
-    written yet. It goes in a second patch at the start of Phase 1 (D-007).
+    section 9. BRIEF.md is locked, so the brief still has the old text. The exact wording is
+    written: `docs/phases/phase-01/P01-brief.patch` (Phase 1 run of 2026-12-02), for the user
+    to apply by hand.
   - **BC-35 accepted** (it is the text for D-004). It reaches the locked file only through the
-    unlock steps that the user runs.
+    user. (The user applied it on 2026-12-02: "Status" below.)
   - BC-05 to BC-31: not decided.
-  - BC-36 (the resume line in the brief): proposed. Its wording goes in the same second patch
-    (D-007). The user approves it, or not, when that patch is written.
+  - BC-36 (the resume line in the brief): **proposed.** Its wording is in the same second
+    patch, changed to fit D-008. The user decides when reading that patch.
 - Options considered: leave the roadmap as it is (first comparison in phase 14); BC-32 only;
   BC-32 and BC-33 together.
 - Why: the kill tests need only other engines, cost days, and can remove two of the three
@@ -452,23 +459,34 @@ is about the lab, not the engine.**
   fix run (it is now a combination of existing parts), so its place in the roadmap deserves a
   separate decision with the corrected facts.
 - Evidence: `docs/research/BRIEF_CHANGES.md` BC-32 to BC-34; D-002.
-- Status: **nothing is applied.** `docs/ROADMAP.md`, `docs/BRIEF.md` and
-  `tools/gate/core-clippy.toml` are locked and Claude Code did not touch them. The exact
-  changes for G2.7 and BC-35 are in `docs/phases/phase-00/P00-locked-files.patch`, written for
-  the user to apply. BC-32 offered two places for the new item; the user chose Phase 2. The
-  line the patch adds after G2.6 is:
+- Status (updated in the Phase 1 run of 2026-12-02; before that, none of these changes was
+  in the files):
+  - **G2.7 and BC-35 are applied and locked.** The user applied
+    `docs/phases/phase-00/P00-locked-files.patch` by hand on 2026-12-02 (commit ae58d3d) and
+    locked again. Claude Code did not touch either file.
+  - **The brief changes are waiting.** BC-01 to BC-04 (accepted) and BC-36 (proposed) are in
+    `docs/phases/phase-01/P01-brief.patch`. `docs/BRIEF.md` is unchanged.
+
+  BC-32 offered two places for the new item; the user chose Phase 2. The line the patch added
+  after G2.6 is:
   ``- [G2.7] In `tools/comparison`, run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt. Record pass or fail with numbers in DECISIONS.md. A pass by an outside engine removes that differentiator.``
   (Before 2026-12-02 this entry printed the line without the backticks around the folder name.
   The patch has BC-32's wording, with them, like the other paths in the roadmap.)
   Two things follow from G2.7:
-  1. The numbers in D-002 tests 2 and 3 are still [PROPOSED]. Phase 1 must fix them before G2.7
-     runs, or the tests could be tuned after seeing results.
+  1. The numbers in D-002 tests 2 and 3 were [PROPOSED]. Phase 1 had to fix them before G2.7
+     runs, or the tests could be tuned after seeing results. (Done in the Phase 1 run of
+     2026-12-02: `docs/spec/ACCEPTANCE.md` section 2, recorded as D-015. They are final
+     when the user locks that file.)
   2. Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet.
 - What would make us change it: the developer answers show no interest in carrying or in
   corrections at all (then the two tests measure something nobody asked for); or Phase 1 cannot
   define the tests precisely enough to be fair to outside engines.
 - Approved by user: yes. BC-32 on 2026-12-01. Its place inside Phase 2, BC-01 to BC-04 and
   BC-35 on 2026-12-02. BC-33: on hold. BC-34: not decided.
+  BC-36: accepted on 2026-12-05 (recorded in the approval run; the user: "BC-36 accepted").
+  Its wording is block 1 of `docs/phases/phase-01/P01-brief.patch`, which the user applies
+  by hand; `docs/BRIEF.md` is locked and still has the old line. Where the text above and
+  D-006 to D-008 call BC-36 "proposed", that is the record of 2026-12-02.
 
 ### D-006: The user's priorities
 - Phase: 0
@@ -489,9 +507,10 @@ is about the lab, not the engine.**
     `docs/CHAT_HANDOFF.md` no longer calls the project a resume project.
   - "Plans are not made around hours" was already the rule: D-003 says phases are scoped by
     their gates.
-  - Left alone: the requirement that the user can explain every part (CLAUDE.md, and the
-    second half of the same line in the brief). Confirmed by the user later on 2026-12-02:
-    "The requirement that I can explain every part stays."
+  - Left alone at the time: the requirement that the user can explain every part (CLAUDE.md,
+    and the second half of the same line in the brief). The user confirmed it on 2026-12-02
+    ("The requirement that I can explain every part stays") and **withdrew it later the same
+    day: see D-008.** It no longer stands.
 - What the user should see next to these priorities (Claude Code's reading, not confirmed):
   - Priority 1 is the goal for which D-001's verdict is NOT SHOWN. Nothing gathered in Phase 0
     supports it yet. The first evidence that can bear on it is the kill tests (G2.7) and the
@@ -517,8 +536,10 @@ is about the lab, not the engine.**
   - README.md is left as it is. (Point 5 of D-001 says to keep it saying "learning and
     research engine". It has never said that, and it is not changed to say it.)
   - The exact brief wording for BC-01 to BC-04 and BC-36 goes in a second patch at the start
-    of Phase 1.
-  - The requirement that the user can explain every part stays (see D-006).
+    of Phase 1. (Written on 2026-12-02: `docs/phases/phase-01/P01-brief.patch`.)
+  - **Changed by D-008.** This entry used to end with: "The requirement that the user can
+    explain every part stays (see D-006)." The user withdrew that on 2026-12-02. It no longer
+    stands. Reviews, not the user, carry that job.
 - Options considered: move or delete the script; install the newer Unity now; do the three
   items in Phase 0; add "learning and research engine" to the README; write the second patch
   now.
@@ -539,7 +560,1560 @@ is about the lab, not the engine.**
   them the same day.
 - What would make us change it: Phase 5 coming up (for Unity); the user asking for the three
   items.
-- Approved by user: yes, 2026-12-02.
+- Approved by user: yes, 2026-12-02. The last point was changed by the user the same day
+  (D-008).
+
+### D-008: The "explain" requirement is dropped; reviews carry that job
+- Phase: recorded at the start of Phase 1. The user made the change right after approving
+  Phase 0.
+- Decision (the user's, 2026-12-02):
+  - Gate item E10 no longer has the clause "In every phase I can explain the main idea." The
+    user changed line 28 of `docs/ROADMAP.md` and locked again (commit 72022f8, "E10: drop
+    explain requirement"). E10 now reads: "[E10] From phase 4: I opened the listed scenes."
+  - The sentence in D-007 (and in D-006) that the requirement "that the user can explain
+    every part stays" no longer stands.
+  - In the user's words: "Reviews, not me, carry that job."
+- Options considered: none. This is the user's decision, recorded as given.
+- Why: the user's choice.
+- Evidence: the diff of commit 72022f8 (one line of `docs/ROADMAP.md`). The roadmap's hash
+  was `940f2f0f...` at Phase 0 approval (commit 527368d) and is `bb8c13b9...` now. Lock code
+  now: 31e24c88135d. `python tools/gate/gate.py check --phase 1 --type docs` printed that
+  code with no RED on 2026-12-02.
+- What follows (Claude Code's reading, not confirmed by the user):
+  - Three files still state the old requirement.
+    - `CLAUDE.md`, line 4: "The user must be able to explain every part of it." Locked.
+      Proposed change: BRIEF_CHANGES.md BC-37. Until the user changes it, CLAUDE.md and this
+      decision disagree, and this decision is the later statement.
+    - `docs/BRIEF.md`, section 1: "[REQ] It is a resume project. I must be able to explain
+      how every part works." Locked. BC-36 now proposes removing the whole line; it is in
+      `docs/phases/phase-01/P01-brief.patch`, marked proposed.
+    - `docs/CHAT_HANDOFF.md` said "I must be able to explain every part." It is not locked.
+      Claude Code removed that sentence on 2026-12-02, so that a chat reviewer does not hold
+      a run to a requirement that was dropped.
+  - Not changed, and for the user to decide:
+    - The notes template (`docs/phases/_template/NOTES.md`) still ends with "three questions
+      to check the user's understanding", and the build prompts in `docs/prompts/PROMPTS.md`
+      ask for the same. Claude Code keeps writing the plain-language explanation, because
+      reviewers read it too, and keeps the three questions until the user says to stop.
+    - `tools/gate/gate.py` (locked, the user's) still prints the line "Can I explain this
+      phase's main idea in my own words?" in section 9 of every report.
+  - D-001 names "an engine you can explain" as a goal in three places, and its "Notes at
+    approval" give "the wish to be able to explain the engine" as one of the things that
+    carry CHANGE over STOP. Read them without that part. What is left to carry CHANGE over
+    STOP: the from-scratch requirement, and the fact that the product case is untested, not
+    refuted.
+  - Unchanged: comments explain why, each algorithm names its source, and project knowledge
+    lives in repo files (CLAUDE.md, "Engineering"). Reviews depend on all three.
+- What would make us change it: the user.
+- Approved by user: yes, 2026-12-02 (the user's own change to the locked roadmap, and the
+  instruction to record it).
+
+### D-009: `phys_toolkit` is a separate crate and keeps no state (proposed)
+- Phase: 1 (Prompt 1 asks for this decision)
+- Decision (proposed): `phys_toolkit` stays its own crate. It may use only `phys_world`'s
+  public API. Its types hold handles and constant settings, nothing else. What grabbing and
+  ropes need to remember lives in the world: the grab joint and the distance limit are core
+  joint types. The character helper recomputes everything from the world each tick.
+- Options considered: merge it into `phys_world`; make it a module of `phys_dynamics`; a
+  separate crate with its own state and its own snapshot hooks.
+- Why: gate G13.8 ("the toolkit keeps no simulation state that snapshots miss") is then
+  half enforced by the compiler, and it shows the public API is enough to build co-op
+  features on.
+- Evidence: `docs/spec/ARCHITECTURE.md` 1.1; test AT-13-08 in `docs/spec/ACCEPTANCE.md`.
+- What would make us change it: a toolkit feature that needs memory between ticks which
+  cannot be a joint or body in the world. (Then that memory becomes a world record. It
+  still does not live in the toolkit.)
+- Under Path B: kept as it is, pointed at the other engine.
+- Approved by user: yes, 2026-12-05 (recorded in the approval run).
+
+### D-010: A full pair or contact buffer refuses the step (proposed; changes BC-25)
+- Phase: 1 (BRIEF 8.1: "Phase 1 chooses, per limit")
+- Decision (proposed): creating a body, shape or joint past its capacity returns an error.
+  A pair or contact buffer that is too small makes `step()` return `CapacityExceeded` with
+  the kind and the exact count needed, **with the world unchanged**. The host calls
+  `reserve` (between ticks) and steps again. Nothing is ever dropped.
+- Options considered: (a) this; (b) Phase 0's suggestion in BC-25: finish the step, drop
+  contacts in a fixed order, report; (c) offer both as a setting.
+- Why: dropped contacts are visibly wrong physics (PROBLEMS.md P23). With (b) the result of
+  a tick depends on the capacity, so two peers with different capacities diverge. With (a)
+  capacity never changes a result. (c) doubles what must be tested.
+- Cost: a host that ignores the error has frozen physics; the collision work of a refused
+  step is done twice. The C interface offers `step_or_grow`, which reserves and retries
+  and reports that it did.
+- Evidence: `docs/spec/ARCHITECTURE.md` 5 and 8; tests AT-04-04, AT-08-11. No measurement.
+- What would make us change it: first users finding the error path a burden even with the
+  helper; a platform where growing memory between ticks is not allowed and freezing is
+  worse than sinking.
+- Under Path B: cannot be promised; it depends on the other engine.
+- Added in the fix run of 2026-12-02 (unreviewed (fix run)). The decision is unchanged;
+  three things around it are now exact:
+  - The manifolds of sleeping pairs are carried over from tick to tick and count toward
+    the manifold capacity (`docs/spec/MATH.md` 12; review finding R5). A world full of
+    sleeping piles needs room for their contacts.
+  - Limits that no `reserve` can raise (64 hull vertices, 2^24 mesh triangles, 2^24 bodies
+    and shapes) return `InvalidArgument`. `docs/spec/ARCHITECTURE.md` 8 said
+    "`InvalidArgument` or `CapacityExceeded`" before (review finding R20).
+  - Tests: AT-04-04 now also covers shapes; AT-07-05 (assets, hull and mesh limits) and
+    AT-12-06 (joints) are new. Neither has a gate item of its own.
+- Approved by user: yes, 2026-12-05 (recorded in the approval run). The entry asked for this yes
+  because the decision reverses Phase 0's suggestion in BC-25.
+
+### D-011: Free rotation by a splitting rule, not the implicit gyroscopic step (proposed)
+- Phase: 1
+- Decision (proposed): the rotation part of a step is five exact turns about the body's
+  own principal axes (`docs/spec/MATH.md` 3.3), using rational turn formulas (no sine or
+  cosine). Phase 0 named Catto's implicit one-step method as the leading option.
+- Options considered: the implicit step (Catto 2015); explicit with the size of the
+  angular momentum restored; the splitting rule with sine and cosine; the splitting rule
+  with rational turns.
+- Why: in a Python model of each rule (not an engine), for a body tumbling about its
+  middle axis for 10 s at 60 Hz, the implicit step lost 30% of the rotation energy and 16%
+  of the angular momentum. The splitting rule changed the energy by 0.005% and kept the
+  angular momentum vector to rounding. Over 40 random bodies the implicit step lost up to
+  56% at 60 Hz and 24% at 240 Hz.
+- Evidence: `docs/spec/check_spec_math.py` section C; output in
+  `docs/phases/phase-01/check_spec_math.out.txt`. The literature for the method was **not
+  opened** in this run (UNVERIFIED); the derivation in MATH.md stands on its own.
+- What would make us change it: jitter or energy gain at spinning contacts in Phase 3 or
+  in the Phase 8 prototypes that the implicit rule does not show. The fallback is the
+  implicit rule, and tests AT-03-04 and AT-03-05 would then need new limits from you.
+- **Changed in the fix run of 2026-12-02 (unreviewed (fix run)):**
+  - The update of the orientation was wrong for bodies whose principal axes are tilted
+    against their body frame (review R9). `MATH.md` 3.3 had `q <- q * (t e_i, 1)`; it is
+    now `q <- q * q_p * (t e_i, 1) * q_p^-1`. In the model the first form lost the world
+    angular momentum (up to 1.88 times its size in 10 s); the fixed form keeps it to
+    3e-14. The docs run's model had no tilted body, so it did not see this. AT-03-04 and
+    AT-03-05 now use tilted bodies.
+  - A body with three equal moments takes **one** rational turn about `w`, not five
+    (review R14). Five turns gave an error that depended on the axis (0.23% to 0.91% of
+    the angle at 20 rad/s and 60 Hz); one turn gives 0.91% about every axis. The claims
+    "the same result" and "the physics does not depend on which axes" were wrong at
+    second order and are corrected in `MATH.md` 3.3 and 4.6.
+  - The decision itself (splitting, rational turns) is unchanged.
+- Under Path B: unused.
+- Approved by user: yes, 2026-12-05 (recorded in the approval run), with the user's
+  addition: "with caution: AT-03-06 in Phase 3 checks it".
+
+### D-012: Narrow-phase without EPA (proposed)
+- Phase: 1
+- Decision (proposed): closed forms for sphere and capsule pairs; SAT and face clipping
+  for boxes and hulls; GJK for distance, closest points and time of impact. EPA is not
+  implemented. BRIEF 5.6.3 lists EPA among the things to specify.
+- Options considered: GJK with EPA for every pair (as Jolt does); SAT only; this mix.
+- Why: every shape in scope is a polytope, or a point or segment with a radius. SAT is
+  exact for those and names the faces that clipping needs. EPA would be a second algorithm
+  with its own failure cases and no gain.
+- Evidence: `docs/spec/MATH.md` 6.1 and 6.8. No code, no measurement.
+- What would make us change it: a new shape that is neither (cylinder, cone); SAT on
+  64-vertex hulls being too slow in Phase 6 profiles.
+- Under Path B: unused.
+- Approved by user: yes, 2026-12-05 (recorded in the approval run).
+
+### D-013: Two snapshot formats; derived data stays out of the state (proposed; BC-17)
+- Phase: 1
+- Decision (proposed):
+  - An in-process rollback snapshot (array copies, never accepted from outside) and a
+    portable, versioned image (validated, treated as hostile). BC-17 proposed this split.
+  - The broad-phase tree's shape and the islands are **derived**: rebuilt from state, never
+    hashed. BRIEF section 6 lists "broad-phase state" and "islands" as snapshot contents;
+    here the enlarged boxes and the sleep flags are the state, and the rest follows.
+  - The loader is strict: unknown sections and unknown versions are errors.
+  - The state hash is 64-bit FNV-1a over the image's state sections.
+- Options considered: one format for both uses; an arena copy (needs `unsafe`); snapshot
+  the tree; a tolerant loader.
+- Why: rollback needs speed and no validation; late join and bug reports need portability
+  and validation. A tree that is not state cannot cause a history-dependent desync.
+- Evidence: `docs/spec/NETCODE.md` 2, 3, 5, 6; `docs/spec/DETERMINISM.md` 5; tests
+  AT-03-08, AT-04-02, AT-14-03, AT-14-07. No measurement.
+- What would make us change it: phase 14 numbers showing the array copy is too slow for
+  the rollback goal; FNV-1a too slow per tick.
+- Under Path B: the formats would be the other engine's.
+- Added in the fix run of 2026-12-02 (unreviewed (fix run)). The decision is unchanged;
+  what the state holds changed in four places (`docs/spec/NETCODE.md` 2 and 3):
+  - The manifolds carried over for sleeping pairs are in the manifold section, so they are
+    saved and hashed (review finding R5).
+  - The changed-body set is no longer state: it is not in either snapshot kind and not in
+    the hash, which now runs over sections 2 to 10 (review finding R7).
+  - The stored friction impulse of a contact point is a world vector, three numbers, not
+    two numbers along tangents (review finding R19; decision D-018, not approved).
+  - "Layout signature" is defined: a hash of the engine version and the determinism
+    version. Capacities are not part of it, so `reserve` does not change it (review
+    finding R21). This is a new definition. No test restores a snapshot across a
+    `reserve` yet.
+- Added in fix run 3 of 2026-12-03 (unreviewed (fix run 3)). The decision is unchanged;
+  the state holds one more thing: the slip flag of `MATH.md` 9.3, one bit per manifold
+  point (was the point's slip above `STATIC_FRICTION_SPEED` at the last tick start). It
+  is in the manifold section of both snapshot kinds and in the hash (`NETCODE.md` 3,
+  row 9), and it is copied and carried over with the point's impulses. It follows from
+  the user's decision on O-1 (D-020 point 1). No test restores a snapshot between the
+  two ticks in which a point turns kinetic; AT-03-08 does compare the saved field list
+  with the hashed one.
+- Approved by user: yes, 2026-12-05 (recorded in the approval run).
+
+### D-014: Solver comparison: criteria fixed before any prototype (proposed; gate G1.2)
+- Phase: 1
+- Decision (proposed): three candidates (Soft Step, sequential impulse with split impulse,
+  substepped XPBD), ten fixed scenes, five hurdles that remove a candidate, and a rank sum
+  over scenes 1 to 8. If nothing clears the hurdles the result is BLOCKED; no hurdle is
+  moved.
+- **Changed in the fix run of 2026-12-02 (review finding R10; unreviewed (fix run)):**
+  1. Each candidate's own settings are fixed now. Each has one tuned setting with exactly
+     four listed values (S: contact frequency 20, 30, 45, 60 Hz; P: share of the overlap
+     removed per tick 0.1, 0.2, 0.4, 0.8; X: contact compliance 0, 1e-8, 1e-7, 1e-6 m/N).
+     One value is chosen per candidate for all scenes by a fixed rule. All 12 result sets
+     are reported.
+  2. The cost budget is absolute: 4 ms for the solve stage on the 1,000-body scene, half
+     of BRIEF section 8's 8 ms goal. Each candidate uses the largest work count of its
+     list that fits. The first text took the budget from Soft Step's own time.
+  3. Every ranked measure is lower-is-better (scene 6 now counts cases outside the
+     tolerance), and scene 8 has one ranked measure.
+  4. The tie rule no longer favours Soft Step within 10%. An exact tie goes to the lower
+     solve time, then to the order S, P, X.
+  5. Soft Step can fail a hurdle or the budget like any other. If it is out or loses,
+     `MATH.md` 8.1 to 8.6 are rewritten for the winner.
+  The value lists and the 4 ms are my own choices, made before any prototype exists.
+  **If you want other values, change them before Phase 8 starts, not after.**
+- Options considered: choose Soft Step now on public evidence; compare without fixed
+  criteria.
+- Why: BRIEF 5.6.4 and gate G8.1 require a comparison, and criteria chosen after seeing
+  numbers can be bent toward the favourite.
+- Evidence: `docs/spec/MATH.md` 8.7. Check script G (arithmetic only): Soft Step's four
+  frequencies put the 15-box stack at 19.4, 9.73, 5.44 and 3.93 mm against the 10 mm
+  hurdle.
+- What would make us change it: a prototype that cannot be built fairly inside the plan
+  (then say so before running the others).
+- Risk stated: fairness also depends on how well each prototype is written, which no rule
+  here fixes.
+- Note of fix run 3 (2026-12-03; unreviewed (fix run 3); D-020 point 1). No candidate,
+  value list, budget, ranking rule or hurdle value changed. Scene 5 is AT-08-03's scene,
+  and AT-08-03 now states what it left open: each box starts `LINEAR_SLOP` deep and the
+  first 0.5 s are settling. Scene 5 takes that with it: its creep is the larger of the
+  move in the settling and the move in the 5 s after it, and its acceleration is
+  measured from 0.5 s to 2 s. In the model (`MATH.md` 8.7) the same 1 of 23 stay cases
+  still fails the 1 mm, so Soft Step is still predicted to fail scene 5's hurdle on that
+  case. If you read "creep in 5 s" differently, say so before Phase 8 starts.
+- Note of fix run 5 (2026-12-04; unreviewed (fix run 5); D-022). No candidate, value
+  list, budget, ranking rule or hurdle value changed. The user had the friction rule at
+  the limit replaced (`MATH.md` 9.1). With it the model of scene 5 clears both halves of
+  the hurdle on the same 50 cases: 0 of 23 stay cases and 0 of 27 slide cases are
+  outside. So the prediction of fix run 3's note no longer holds for scene 5. It is a
+  model of 50 cases: in the dense sweep of AT-08-03's stay range a few of the tallest
+  boxes near the end of the range still fail at 60 Hz (`MATH.md` 9.3).
+  **Scene 1 is now the one where a model says Soft Step fails a hurdle** (open point
+  O-5; D-022). In a model of the 15-box stack that fix run 5 wrote, the stack falls
+  over at a contact frequency of 30 Hz, and at 45 and 60 Hz it stands and still drifts
+  5.8 and 20.4 mm, more than the hurdle's 2 mm. On paper the 20 Hz value was already
+  out on overlap. So no value of Soft Step's list that was run clears scene 1 in that
+  model. By the rules of this entry a candidate with no value left is out. That is a
+  model nobody has reviewed, with stated simplifications, and not a result. Nothing in
+  this entry was changed for it.
+- Under Path B: unused; the kill tests choose the engine instead.
+- Approved by user: yes, 2026-12-05 (recorded in the approval run).
+
+### D-015: The kill-test numbers are fixed (D-002 tests 2 and 3), before any result
+- Phase: 1 (the user's item 4 for this run; D-005 "Two things follow", point 1)
+- Decision (proposed until `docs/spec/ACCEPTANCE.md` is locked): section 2 of that file
+  defines KT-2 and KT-3 completely: scenes, masses, steps, rounding, pass rules, what is
+  only reported, and a settings grid for outside engines. No engine had been run on these
+  scenes when it was written. Rust is not installed on this PC.
+- **Where it differs from D-002's text, or adds to it:**
+  1. KT-2 creep rule: "last 100 ticks no larger than the first 100" became "no larger
+     than the first 100 plus 0.1 mm". An exact comparison of two noisy windows fails by
+     chance.
+  2. KT-2: angular velocity is rounded to 0.001 rad/s (D-002 gave no unit for it); a
+     settle check with one retry; a repeatability check; orientation error is reported
+     and not judged.
+  3. KT-3: the cube is 20 kg and each grabber is limited to 400 N at 5 Hz and damping
+     ratio 1 (D-002 gave no values).
+  4. KT-3 part B: the force is measured from outside as mass times acceleration, in the
+     cooperating case only, and a run where the limit is never reached is "invalid".
+  5. KT-3 part C: one fixed threshold, 0.1 J (1% of the 10 J the cube has at 1 m/s), in
+     place of "1% of its peak", so the opposing cases are judged the same way; and a
+     25 m/s speed guard.
+  6. KT-3 part D: the 5 mm applies from tick 120 on (the steady press). The impact before
+     that is reported, not judged, for outside engines. This engine must also keep the
+     impact under 20 mm (AT-13-03).
+  7. Outside engines get a fixed settings grid, and one grid point must pass every part.
+     This engine must pass at its shipped defaults.
+  **Added in the fix run of 2026-12-02 (unreviewed (fix run)); before any engine result:**
+  8. KT-3 parts B and C: where the grabbers hold the cube. One grabber at the centre, two
+     on a line through the centre, three or four on top corners. D-002 does not say. With
+     the first text (top corners always) one or two grabbers could not pass part C on a
+     correct engine: a point grabber does not damp a swing about itself (review R1).
+  9. What counts as a grabber on an outside engine: a position-only constraint of the
+     engine's own API with a force limit. Every such constraint may be tried. Force code
+     written by the tester does not count (review R2, R11).
+  10. KT-3 part B has an opposing case: two grabbers pull apart, one is removed, and the
+      other's force is measured in the ticks after. D-002 asks for the limit "cooperating
+      and opposing"; item 4 above measured the cooperating case only (review R11).
+  11. KT-3 part A: both target paths are given by formulas (review R11).
+  12. KT-2: a centre is read after the step and after that tick's correction; the grid
+      multiplies every solver count the engine has; a setting an engine lacks drops out
+      of its grid and is recorded (review R11).
+  **Added in fix run 2 of 2026-12-03 (unreviewed (fix run 2)); before any engine result.
+  Review 2 found the list incomplete (N10) and the spring without a form for engines
+  that take a stiffness (N11). Items 13 to 18 name what section 2 already said. No scene,
+  number or pass rule of KT-2 or KT-3 was changed in fix run 2:**
+  13. KT-2's scene values, where D-002 says only "stacks of 10 and 20 boxes of 0.5 m":
+      a ground box with half extents (10, 0.5, 10) m; density 1,000 kg/m^3 (125 kg a
+      cube); friction 0.6; restitution 0; gravity 9.81 m/s^2; no gap, no rotation.
+  14. KT-3 part A is judged on the cube's state bit for bit (position, rotation, both
+      velocities). D-002 says "the same state hash". An outside engine has no state hash
+      to compare. This engine must give the same state hash as well (AT-13-01, added in
+      fix run 2).
+  15. KT-2's procedure written out: the rounding function `floor(x / q + 0.5) * q` in
+      `f64`; a quaternion with `w < 0` negated first; the "do not wake" option used
+      where an engine has one; a fourth pass rule (no NaN, no infinite value); rule 3's
+      speed is linear, read after the step and before the correction; an outside
+      engine's documented option for stable stacking is on.
+  16. KT-3's scene values, none in D-002: friction 0.6, restitution 0; part A's ground,
+      script, five host loops and tick budget (4 a frame, backlog dropped); part B's
+      start, jump and length; part C's target motions and energy formula; part D's wall,
+      gap, three grabber cases, targets and length, and where the overlap is read.
+  17. KT-3 part D has a second pass rule: the cube's centre never crosses the wall's
+      face. D-002 gives the 5 mm only.
+  18. A third outcome for outside engines, "could not be built": not a pass and not a
+      fail.
+  19. KT-3's spring for engines that take a stiffness and a damping coefficient:
+      `k = m (2 pi f)^2` = 19,739 N/m and `c = 2 z m (2 pi f)` = 1,257 N s/m for each
+      grabber, `m` = 20 kg (the cube's whole mass). This is the spring of this engine's
+      grab joint (`MATH.md` 11.5) and of the check script's models. Option considered: a
+      share of the mass for each grabber (`m / n`), so that n grabbers together give
+      5 Hz; not taken, because this engine's joint does not do that, and one grabber's
+      spring would then depend on how many others hold the cube.
+  20. (Fix run 5, review 3 finding m5; unreviewed (fix run 5).) "Body settings not named
+      here (linear and angular damping, speed limits) stay at the engine's defaults and
+      are recorded." The sentence stands in KT-3, under "What counts as a grabber".
+      D-002 says nothing about such settings. KT-2's settings grid starts from "(G0)
+      defaults" and names no body setting either, so an outside engine runs both kill
+      tests with its default damping. The sentence has stood in section 2 since the
+      first fix run (it is absent at commit `b0e220a` and present at `fe78bcd`), and no
+      item of this list named it until review 3 found it. It matters: default damping
+      can help a stack pass KT-2's creep rule. The sentence was not changed in fix
+      run 5. It is named here, not altered.
+  **Changed in fix run 6 of 2026-12-04, on the user's decision D-023, point 1
+  (unreviewed (fix run 6)); before any engine result. Unlike items 13 to 20, this one
+  changes a rule:**
+  21. KT-2's settle check measures each cube's centre from its **settled pose**, the
+      centre at the end of tick 60 of the settle, the same tick for every engine. Until
+      fix run 5 it measured from where the cube started. D-002 has no settle check;
+      item 2 added one, and this item changes its reference. The 0.05 m, the two speed
+      limits, the 300 and 600 ticks, the one retry and the stack heights (10 and 20)
+      are unchanged, and so is every other number and rule of KT-2 and KT-3. Why
+      (review 4, finding M1): soft contacts sink under load by design (`MATH.md` 8.2
+      and 8.4), and the top cube of `n` cubes sinks `n^2 g / w^2 + n LINEAR_SLOP`:
+      47.6 mm for 10 cubes and 150.4 mm for 20 with contacts at 30 Hz, 26.9 mm and
+      67.6 mm at 60 Hz. Measured from the start, a stack of 20 that sinks and then
+      lies still could not pass. KT-2 is about drift and falling, not about the static
+      sink. Tick 60 is the user's kind of rule (a fixed tick); the number 60 was
+      chosen by me (D-023).
+  I read section 2 against D-002's tests 2 and 3 line by line to make items 13 to 18.
+  Item 20 shows that the reading missed a sentence, so the next line still holds.
+  The list can still have a gap; what gets locked is section 2's text.
+  Also in the fix run: the kill tests have no varied runs (the first text's section 7
+  said they had, without defining them); this engine's own tests carry the varied scenes.
+  KT-2 and KT-3 each state what they catch and how the pass rules are checked on made-up
+  traces before any engine is run (review R8).
+- Options considered: keep D-002's wording exactly (several values were missing, so the
+  test could not be built the same way twice). In the fix run, for item 8: add a ground
+  with friction; drop the one- and two-grabber cases; change the rule to "no growth".
+  Moving the anchors keeps D-002's rule and numbers and keeps all four grabber counts.
+- Why: G2.7's results decide Path A or B. Tests that can be tuned afterwards decide
+  nothing.
+- Evidence: `docs/spec/ACCEPTANCE.md` section 2; `docs/spec/check_spec_math.py` sections
+  H and I for the arithmetic behind the numbers; sections O and P (fix run) for models of
+  the carry scenes and for the pass rules tried on made-up traces. Models in Python, not
+  an engine.
+- What would make us change it: you. After the lock, only by a new, separately labeled
+  run.
+- Risk stated: with soft contacts, this engine's own defaults may not meet KT-3 part D's
+  5 mm or the 15-box stack's 10 mm (`docs/spec/MATH.md` 8.3). That would be reported.
+- Risk stated (fix run): KT-3 part C's opposing case with two grabbers depends on how a
+  joint behaves at its force limit. In the model, a joint that keeps the solved impulse's
+  direction settles far more slowly than one that pulls along the error. An outside
+  engine could fail there for that reason. That would be a true result of the rule as
+  D-002 wrote it, and it is reported as such.
+- **Expected result of this engine in KT-2, stated before any engine is run** (fix run
+  6; the user's decision D-023, point 1 c; unreviewed (fix run 6)). **The engine as
+  `docs/spec/MATH.md` specifies it is expected to FAIL KT-2's run with 20 cubes, by
+  tipping over at the settle check.** Review 4's statics and its model: a stack of 0.5 m
+  cubes with contacts at 30 Hz (`CONTACT_HERTZ`, the default) stands up to 12 cubes, and
+  up to 19 at 60 Hz. The project's model agrees (check script V: 5.6 m from the settled
+  pose at tick 300). The run with 10 cubes settles in the model; whether it passes
+  under corrections is not modelled. This is a **known limit for Phase 9**, judged as
+  written and not PROVISIONAL (`ACCEPTANCE.md`, the start of Phase 9, AT-09-01 and
+  AT-14-04). **The G2.7 decision between Path A and Path B must take into account that
+  our own design is expected to fail this run too.** An outside engine that fails KT-2
+  with 20 cubes fails where this design is expected to fail as well; that failure
+  alone does not show that this engine would do better. G2.7 must report this engine's
+  expected result next to the outside engines' results (`docs/STATUS.md`, "Before
+  Phase 2"). From models and statics; no engine exists.
+- Approved by user: yes, 2026-12-05 (recorded in the approval run): the kill-test
+  numbers with all twenty-one differences from D-002's text, the tick of item 21, 60,
+  among them (D-023). They become final when the user locks `docs/spec/ACCEPTANCE.md`,
+  as the Decision line above says; the approval run did not lock it.
+  (Until the approval run this line read "not yet" and asked the user to read the
+  twenty-one differences before locking: twelve until fix run 2, seven more listed in
+  fix run 2, item 20 in fix run 5 and item 21 in fix run 6. The words "unreviewed (fix
+  run ...)" on those items are the record of the day each was written; D-024 has the
+  reviews that came after.)
+
+### D-016: Tools and smaller choices of Phase 1 (proposed)
+- Phase: 1
+- Decision (proposed):
+  - Tools (BRIEF section 14 leaves two to Phase 1): `proptest` for property tests;
+    `cargo-fuzz` on Linux CI (it needs a nightly toolchain, so it is never the only
+    evidence) plus an in-tree seeded fuzzer on the pinned toolchain; `cbindgen` to
+    generate the C header. All outside the core crates.
+  - No third-party crates in the five core crates. The deterministic maths is written in
+    `phys_math`. The `libm` crate is not used.
+  - `f32` state; documented working range 4 km from the origin; `World::shift_origin`.
+  - Angular velocity in world axes; `q_dot = 1/2 (w, 0) q`.
+  - Coordinate conversion happens inside `phys_ffi`, chosen per world.
+  - Material combine rule as Unity's (Maximum over Multiply over Minimum over Average).
+  - The default constants in `docs/spec/MATH.md` section 1.
+  - "Big" and "fully functional" (D-006, priority 1) get the measures in
+    `docs/spec/ARCHITECTURE.md` section 13.
+  - `docs/spec/check_spec_math.py` sits next to the specs it checks, as D-007 did for
+    Phase 0's script. BRIEF section 12 lists only documents under `docs/spec/`.
+- Options considered: each document's "rejected" notes.
+- Why: each is argued where it is specified.
+- Evidence: the spec documents. VERIFIED on 2026-12-02 from their own pages: proptest's
+  license, cargo-fuzz's nightly requirement, the `libm` crate's default feature, Unity's
+  combine priority.
+- Added in the fix run (review finding R21; unreviewed (fix run)): the licenses of the
+  four tools are now listed in `docs/spec/ARCHITECTURE.md` section 1. VERIFIED from the
+  crates.io registry on 2026-12-02: `proptest` MIT OR Apache-2.0, `criterion` Apache-2.0
+  OR MIT, `cargo-fuzz` MIT OR Apache-2.0, `cbindgen` MPL-2.0. `cbindgen` is the only one
+  that is not MIT or Apache-2.0; whether a build tool under MPL-2.0 is acceptable is your
+  decision (the alternative is a header written by hand).
+- What would make us change it: a schedule that cannot afford an own maths module; a
+  target game with a map larger than the range.
+- Approved by user: yes, 2026-12-05 (recorded in the approval run), with the user's
+  addition: "cbindgen licence decided in Phase 5". So the question the entry leaves to
+  the user (a build tool under MPL-2.0, or a header written by hand) is open until then.
+
+### D-017: Continuous collision: sweep at the contact margin, a backstop for pairs in contact, kinematic reach (proposed; unreviewed (fix run))
+- Phase: 1 (fix run of 2026-12-02, review findings R3 and R4). All of it is unreviewed.
+- Decision (proposed), `docs/spec/MATH.md` 5.2, 5.3 and 10:
+  1. A dynamic body is swept when it moves more than `min(SPECULATIVE_MARGIN, 0.5 r_min)`
+     in a tick (the first text: `0.5 r_min`). A bullet is swept in every tick.
+  2. A pair that already has a manifold at the start of the tick is left to its contact
+     rows. The sweep is a backstop for it: a centre sphere, then the end pose tested
+     against the shape moved back by `TOI_ALLOWED_OVERLAP` (15 mm, new constant), and an
+     advance of the full shape only if that test fails.
+  3. A pair with a moving kinematic body gets a contact margin of `SPECULATIVE_MARGIN` plus
+     the kinematic body's travel in the tick. A body that the sweep stops against a
+     kinematic shape is carried with it to the end of the tick.
+  4. Enlarged boxes are built from reach boxes (tight box plus the contact margin). Stage 6
+     refits before it sweeps. Moving kinematic shapes get scratch motion boxes at stage 1.
+  5. The envelope and its claim (no centre crosses, no overlap above 20 mm) keep their
+     numbers. Three cases where only the centre rule holds are now written down.
+  6. Two tests added: AT-10-08 (kinematic body at up to 20 m/s) and AT-10-09 (a swept
+     body in contact keeps its motion). AT-04-01 and AT-10-01 each got one more
+     expectation or negative check. No limit of an existing test was changed.
+- Options considered:
+  - A contact margin that grows with every body's speed. Rejected: a row's normal is a
+    tick old, so a margin as long as a tick's travel acts on bodies that would have
+    missed, and AT-10-03's 20 mm bound on ghost contacts could not hold (INFERENCE; not
+    modelled in the check script). Kept only for kinematic bodies, where nothing else
+    works, and AT-10-08 measures the side effect.
+  - Only a centre sphere for a pair in contact (what Box2D v3 does: UNVERIFIED, from
+    memory). Rejected: check script J, 1,378 mm deep with a spin of 50 rad/s and no row
+    acting; the 20 mm claim could not be made.
+  - Keep the threshold at `0.5 r_min` and promise only "no centre crosses". Possible, and
+    cheaper. It is the fallback if the cost of item 1 is too high.
+- Why: the first text failed its own test (R4: a 1 m cube ended 227 mm inside a wall),
+  froze swept bodies in contact (R3 a), read boxes a tick old (R3 b) and had no mechanism
+  for kinematic bodies (R3 c).
+- Evidence: `python -I docs/spec/check_spec_math.py j` reproduces each fault with the
+  first text and tests the new rules. It is a model against a plane with no contact row
+  acting, and a one-dimensional model for the kinematic case. No engine. Not modelled: a
+  fast body against a moving kinematic shape, bullets, meshes.
+- Cost, stated and not measured: almost every moving body is swept (any body above
+  1.2 m/s at 60 Hz). Phase 10 benchmarks it.
+- What would make us change it: that benchmark; a mesh case the triangle rule cannot
+  handle (a slit at concave seams is already known); a simpler rule that gives the same
+  bound.
+- Under Path B: unused; the outside engine's own continuous collision is what AT-10-01 to
+  AT-10-09 would test.
+- Note of fix run 2 (2026-12-03; unreviewed (fix run 2)), for review 2's finding N2. No
+  rule of this decision changed. A consequence was not stated before: the swept body
+  keeps its **end-of-tick** velocity while part of its motion is dropped, so a falling
+  body lands up to `(1 - 1/(2 n_sub)) g h_tick` faster than its fall gives (0.14 m/s at
+  60 Hz with 4 substeps; derived in `MATH.md` 9.6; check script F). The fix run's model
+  of a bounce had no sweep and so did not show it. AT-13-07's upper bound was `v` and
+  failed in 2,896 of 4,000 modelled drops. It is now the derived bound (D-019, point 2).
+  Two changes to this decision would remove the effect instead, and neither is made:
+  (1) set the velocity back together with the pose (needs each body's velocity after
+  every substep; taking it as linear across the tick would be wrong for a body that was
+  struck inside the tick, and taking off the dropped time's gravity would be wrong for a
+  body that rests on something); (2) leave the body as it is and report the speed at the
+  moment of the hit (needs the same record, and a value kept to the next tick).
+- Note of fix run 3 (2026-12-03; unreviewed (fix run 3)), for open point O-3 (D-020,
+  point 4). No rule of this decision changed. Point 3's evidence for the kinematic
+  reach was one-dimensional. Check script T now has AT-10-08's scene in three
+  dimensions, without the sweep. For a sphere the result is the same: no overlap, the
+  plate's speed. For a box, a capsule and a hull hit square on, the rows that
+  `reach_K` gives are there in time, and the one solve pass per substep does not make
+  full use of them: up to 5.4, 0.4 and 29.3 mm of overlap at a tick end, and the body
+  leaves up to 2.15 m/s faster than the plate (open point O-4). A box turned at random
+  is more than `TOI_ALLOWED_OVERLAP` inside the plate at a tick end in 11 of 400 cases
+  of that model; what the backstop of point 2 would do there was not modelled.
+  (Fix run 5, unreviewed (fix run 5): check script T uses the friction rule of D-018,
+  which the user replaced on 2026-12-04, D-022. With it the same model gives the same
+  depths, up to 2.20 m/s, and 12 of 400.)
+- Approved by user: yes, 2026-12-05 (recorded in the approval run), with the user's
+  addition: "cost measured in Phase 10". This is the yes that CLAUDE.md rule 13 asks for
+  before a change of design.
+
+### D-018: Friction: one 2x2 solve per point; at the limit the exact law for one point, by five Newton steps; the stored tangent impulse is a world vector (proposed; point 1 rewritten in fix run 5 on the user's decision D-022; unreviewed (fix run 5))
+- Phase: 1. First written in the fix run of 2026-12-02 (review finding R19). Point 1 was
+  rewritten in fix run 2 of 2026-12-03 for review 2's finding N1, on the user's decision
+  D-019, and again in fix run 5 of 2026-12-04 for review 3's findings M1 and M2, on the
+  user's decision D-022. **This entry was rewritten as a whole in fix run 5 and all of
+  it is unreviewed (fix run 5).** The entry as fix run 4 left it:
+  `git show 34a57de:docs/DECISIONS.md`.
+- Decision (proposed where it says so), `docs/spec/MATH.md` 9.1 and 9.2:
+  1. The two tangent directions of a contact point are solved together, with the 2x2
+     matrix `K_t` of that point: `j* = j_t - K_t^-1 s`, where `s` is the slip the row
+     reads, and `L = mu j_n`.
+     - `|j*| <= L`: `j_t <- j*`. The point sticks. Unchanged since the first fix run.
+     - `|j*| > L`: `j_t` becomes the impulse of size `L` that opposes the slip it
+       leaves, the exact Coulomb law for one point: `(K_t + a I) j = K_t j*` with the
+       `a >= 0` that makes `|j| = L`. **This is the user's decision (D-022, point 1):
+       option (b) below, solved by a root search with a fixed number of steps and a
+       fixed starting value, with no exit that depends on the data.**
+     How the root search is written is **my proposal inside that decision** (chosen by
+     me; `MATH.md` 9.1 has the lines):
+     - the equation is divided by `|j*|`, so that nothing divides by `L` and `L = 0`
+       needs no special case: `w(c) = (ell K_t + c I)^-1 K_t u` with `u = j* / |j*|`
+       and `ell = L / |j*|`, and the root of `|w(c)| = 1` is wanted;
+     - Newton's method on `1 / |w(c)| = 1`, which is rising and concave, from the fixed
+       start `c = 0`; it cannot pass the root, so it needs no bracket;
+     - **five steps** (`FRICTION_NEWTON_STEPS = 5`), the first one in closed form;
+     - the result is scaled to the size `L` at the end, so the size is exact whatever
+       error the steps leave in the direction.
+     The rule has no "slides" test. It does not read `STATIC_FRICTION_SPEED` or the
+     sorting of 9.3; 9.3 only chooses `mu`.
+  2. The friction impulse kept for the warm start is a world vector (three numbers per
+     point). Each tick it is projected on that tick's tangents and applied as stored.
+     The rows then apply point 1. The first text kept the two tangent numbers.
+     Unchanged in fix run 5.
+  3. The snapshot's manifold record grows by 4 bytes per point: 264 bytes for four
+     points in the layout arithmetic, 248 before (`NETCODE.md` 3, `ARCHITECTURE.md`
+     4.1). The sorting of 9.3 keeps one flag per point, which is state (D-020 point 1,
+     D-013). Fix run 5 adds no state: the rule of point 1 has no memory.
+- Options considered:
+  - Keep two single rows and only withdraw the sentence "the physics does not depend
+    on which basis is picked" (the first review offered this). Cheaper by one 2x2
+    inverse per point. Not taken: the result of friction would then depend on the
+    world axes, by 18.7% in the median case after one pass in the model.
+  - Keep the two stored numbers and turn them when the basis changes. Not taken: the
+    world vector does the same with no special case.
+  - **At the limit, review 2 gave three options.** (a) the impulse against the current
+    slip; (b) the exact law for one point; (c) keep the first rule and widen AT-08-04.
+    The user chose (a) on 2026-12-03 (D-019). Fix runs 2 to 4 wrote (a) with a second
+    branch for points that are over the limit and not sliding (the solved vector scaled
+    to the limit), because (a) for every point let 19 of 43 modelled boxes slide off
+    an incline. Review 3 showed that this second branch is not the exact law for a box
+    corner (M2) and that the rule fails judged stay cases of AT-08-03 (M1). **On
+    2026-12-04 the user replaced it by (b) (D-022).**
+  - **The step count.** Three, four, five, six and eight steps were modelled (check
+    script U, in double and in single precision). Three leave 0.002 degrees at a box's
+    most uneven `K_t`. Four are at the rounding of single precision for every box and
+    leave 0.006 degrees at a condition number of 30. Five are at that rounding up to
+    30. Six and eight change nothing that single precision can hold up to 30; they
+    only help bodies with a more uneven `K_t` than any single uniform shape that was
+    sampled. Five is proposed. Four would be the choice if only boxes mattered.
+  - **A bisection with a fixed count.** It has the same guarantees and needs about 50
+    halvings for single precision, each as dear as a Newton step. Not taken.
+  - **A closed form.** `|j(a)| = L` is a quartic in `a`. Its closed solution needs cube
+    roots and case splits. Not taken: more operations whose rounding differs between
+    platforms, and no gain in speed that was shown.
+  - **A start taken from the last tick** (warm-starting the root search). Not taken:
+    it would be new state per point, and the user ordered a fixed starting value.
+  - **Doing the steps in `K_t`'s own axes** (one more square root in the prepare step,
+    then far fewer multiplications per step). Not written out and not checked. It is
+    the first thing to try if Phase 8 measures the cost as too high.
+- Why: the first text claimed something its rule did not deliver, and its stored
+  impulse pointed in another direction after a basis switch (fix run). The rule of the
+  fix run pointed a sliding point's friction the wrong way (fix run 2, N1). The rule of
+  fix runs 2 to 4 was right for a sliding point and wrong for every other point over
+  the limit whose `K_t` is uneven (fix run 5, M1 and M2). The exact law has no such
+  case: it is one rule for every point over the limit.
+- Evidence, fix run (`python -I docs/spec/check_spec_math.py e`), 1,000 random contact
+  points of a box, no limit. Two rows in turn: the impulse changes with the basis by
+  18.7% (median) after one pass; the worst case still differs by 14.8% after 16 passes.
+  The 2x2 solve: the same vector to 7e-15. Stored pair across the switch at
+  `|n.x| = 0.57735`: turned by up to 179 degrees; the projected world vector: by no
+  more than the normal turned.
+- Evidence, fix runs 2 to 4, for the rule they had (check script R, which now runs
+  that rule under the name `run4` so that every number stays reproducible): the first
+  rule fails AT-08-04 in 54 of 63 modelled runs, the rule of fix run 4 in 0; at the
+  corner of AT-08-03's stay range 16 of 60 boxes slid away before fix run 3 and 10 of
+  60 after it (33 of 240 on four sets; 8 of 240 at 120 Hz).
+- Evidence, fix run 5 (`python -I docs/spec/check_spec_math.py e r u`; models in
+  Python, double precision unless it says single; no engine):
+  - **Reproduced first, on the rule of fix run 4, before any change** (check script
+    R). M1: scene 5's case [44] moves 15.479 mm in the settling and 4864.203 mm after
+    it at 60 Hz, 27.847 mm and 5045.323 mm at 120 Hz; 6 of 40 stay cases with
+    `tan / mu_s` in [0.85, 0.9) fail at 60 Hz and 6 of 40 at 120 Hz; 0 of 40 in each
+    of the two bands below. M2: on the review's 2,000 box points the third branch is
+    up to 10.98, 31.69 and 37.69 degrees off the exact direction. These are the
+    review's numbers to the last digit.
+  - **The rule against a bisection** (check script U): the table in `MATH.md` 9.1.
+    Worst remaining error after five steps, double precision: 1e-13 degrees at a
+    condition number of 7 (the most a box can have, DERIVED in 9.1), 7e-10 at 16, 1e-6
+    at 30, 0.004 at 100, 0.98 at 1,000, 4.3 at 10,000, 5.9 at 1,000,000. With every
+    operation rounded to single precision the result is at the rounding of single
+    precision up to 30. No step makes the direction worse and no iterate passes the
+    root (44,000 solves). The size is `L` to rounding in every case.
+    (Fix run 6, review 4 findings m2 and m3; unreviewed (fix run 6). Two corrections.
+    "The most a box can have" holds for a contact point on or inside the box; with
+    the point up to `SPECULATIVE_MARGIN` outside it the condition number reaches about
+    41 on boxes of 1 to 5 cm, where five steps still leave under 1e-4 degrees. And the
+    errors above are the largest in 4,000 samples per row, not bounds: in 20,000
+    samples the largest at 1,000 and at 1,000,000 are 1.09 and 7.2 degrees, and review
+    4's own sample has 7.5 at 1,000,000. `MATH.md` 9.1 has both.)
+  - **AT-08-04**, the 63 runs: 0 fail; largest distance error 0.44 of the tolerance;
+    largest drift 0.095 of its limit (0.29 with fix run 4's rule). The limits are
+    unchanged.
+  - **AT-08-03**, 80 random cases: 0 of 43 stay cases move 1 mm or more; 0 of 37 slide
+    cases outside 2%. **Scene 5** of `MATH.md` 8.7: both halves of the hurdle are
+    cleared; case [44] moves 0.306 mm in the settling and 0.010 mm after it. The
+    review's 40 cases in the band: 0 fail at 60 Hz and 0 at 120 Hz.
+  - **The dense sweep the user ordered** (D-022, point 2): 950 stay cases of AT-08-03,
+    each at 60 Hz and at 120 Hz, with the band 0.85 to 0.9, the three faces, the three
+    edges and the corner of the stay range, and `mu_k` from 0.5 to 1.0 of `mu_s`.
+    **At 120 Hz 0 of 950 fail. At 60 Hz 11 of 950 fail**: 8 of 240 at the corner
+    (33 with fix run 4's rule), 1 of 100 on the face `tan = 0.9 mu_s`, 2 of 40 on the
+    face where the box is as tall as the test allows, 0 of 570 everywhere else. Six
+    of the 11 slide away for good.
+    (Fix run 6, review 4 finding m1; unreviewed (fix run 6): that count read a box
+    corner's depth with the rotation of the tick start. Read as `MATH.md` 8.4 writes
+    it, from the current poses, the same sweep gives 5 of 950 at 60 Hz, 2 sliding away,
+    and 0 of 950 at 120 Hz; AT-08-04 and the 80 random cases pass as before (AT-08-04
+    now with 0.43 of the tolerance and 0.125 of the drift limit, where the lines above
+    have 0.44 and 0.095). D-023, point 2.)
+  - **A resting stack** (D-022, point 2; a new model, `stack_run`): 8 and 10 cubes of
+    0.5 m rest inside AT-09-01's limits with the rule, and the rule of fix run 4 gives
+    the same stack to 0.01 mm. Friction is at the limit in fewer than 1 solve in
+    1,000. **15 cubes, AT-09-01's own scene, do not rest in the model, with either
+    rule.** That is not a result of the friction rule. It is the new open point O-5
+    (`MATH.md` 8.3 and 8.7; `ACCEPTANCE.md` section 10, item 20).
+  - The limit and the basis: 3,000 random points with the limit active, the same world
+    vector in turned bases to 6e-15 (check script E).
+- **Cost** (counted by check script U on the rule itself; nothing is timed): 166
+  arithmetic operations per pass for a point over the limit, 12 of them divisions and 6
+  square roots, where the rule of fix run 4 used under a dozen; 8 passes per tick at
+  the defaults. INFERENCE:
+  about 1 microsecond per tick for each point at the limit. `MATH.md` 9.1 has the
+  count and what it could mean for scene 9's 4 ms.
+- Known limits of the rule as written (`MATH.md` 9.1): the error that five steps leave
+  above a condition number of 30 (the numbers above); and the two ends of the number
+  range, where `|j*|^2` rounds to zero (the rule returns `j*`, an impulse below 2.6e-23
+  in single precision) or overflows (above 1.8e19 in single precision: the result is
+  not finite). Check script U pins both ends as they are.
+- Not checked: anything in an engine; any measured cost; piles; a body whose `K_t` is
+  more uneven than 7 in a whole scene (only in the table of single solves); the rule
+  in single precision inside a whole scene (the scenes are modelled in double; only
+  single solves were run in single precision). No test moves a normal across the
+  basis switch.
+- **Still open after fix run 5: O-1.** The dense sweep does not show 0 failures at
+  60 Hz. With no point ever sorted kinetic, no corner box slides away any more, so the
+  direction at the limit is no longer a cause; what is left is the first ticks of a
+  very tall box and the sorting of 9.3 (`MATH.md` 9.3 has the numbers). By the user's
+  order nothing was made PROVISIONAL, nothing was taken from the PROVISIONAL table and
+  no range was changed. It is the user's decision.
+- What would make us change it: the phase 8 prototype (G8.1); a measured cost; a body
+  in a real scene whose `K_t` is more uneven than the table allows for; how O-1 is
+  settled.
+- Under Path B: unused.
+- Approved by user: yes, 2026-12-05 (recorded in the approval run), **in full**: point 1
+  as it is written out (the division by `|j*|`, Newton's method, five steps, the scaling
+  at the end) and points 2 and 3. Point 1's rule at the limit has had the user's yes
+  since 2026-12-04 (D-022, point 1): option (b), a root search with a fixed number of
+  steps and a fixed start, no exit that depends on the data. This is the yes that
+  CLAUDE.md rule 13 asks for before a change of design.
+
+### D-019: The user's decisions on review 2's findings N1 and N2 (2026-12-03)
+- Phase: 1 (fix run 2, `docs/phases/phase-01/P01-fresh-context-REVIEW-2.md`).
+- Decision (the user's, 2026-12-03, in the user's words):
+  1. N1: "at the friction limit the tangent impulse points AGAINST the slip velocity
+     (magnitude mu j_n), not along the solved vector. Rewrite MATH 9.1 and D-018 to say
+     this, keep the 2x2 solve when below the limit, make the warm-start rule consistent,
+     and state how the direction is chosen deterministically when the slip is zero or
+     tiny." The AT-08-04 limits stay unchanged.
+  2. N2: "I prefer redefining the reported impact speed as the closing speed at the
+     moment of the hit. A wider bound is allowed only if it is derived from the step
+     scheme, with the derivation shown, and not tuned. Choose one, say which and why".
+  3. For the whole run: no tolerance is widened without a derivation, and the kill tests
+     (KT-2, KT-3) are not tuned after any result has been seen.
+- Options considered: for N1 the review's (a), (b) and (c) (D-018); the user took (a).
+  For N2 the review's options; the user stated a preference and left the choice to the
+  run, with a condition.
+- Why: the user's choice.
+- Evidence: where each is carried out. N1: `MATH.md` 9.1 and 9.2, D-018, check script
+  sections E and R. N2: below.
+- **N2, which one was chosen, and why** (the run's choice, as point 2 asks; unreviewed
+  (fix run 2)). **Chosen: the wider bound, derived.** AT-13-07's approach speed must lie
+  between `v - 1.5 g h_tick` and `v + (1 - 1/(2 n_sub)) g h_tick`. The derivation is in
+  `MATH.md` 9.6: a swept tick starts with the gap above `SPECULATIVE_MARGIN`, so below
+  `v - g h / 2`, and the body keeps its end velocity, `g h_tick` more. It was written
+  from the step scheme before any number was looked at for fit. The model then showed
+  0.785 of the 0.875 for 4 substeps, and 0 of 12,000 drops above the bound, against 2,896
+  of 4,000 above `v`. The test also got an equality (the reported speed is the ball's
+  speed at the start of the landing tick), so the wider bound cannot hide a wrong report.
+  **Not chosen: the user's preference, the closing speed at the moment of the hit.**
+  Why not, in this run: (1) a speed read inside the landing tick does not repair
+  anything (above `v` in 3,880 of 4,000), because the kept velocity is already in the
+  body; (2) the speed at the true moment of the hit does keep the old bound in the model
+  (0 of 4,000 above, at most `0.30 g h_tick` below), and it needs three things the
+  specs do not have: each body's velocity after every substep, a value carried from the
+  sweep to the next tick, which is new state in the snapshot and the hash, and a
+  definition for spinning bodies and moving kinematic shapes. That is a change to D-017
+  and D-013. CLAUDE.md rule 13 puts such a change to the user first, and the model is
+  one ball in one dimension. It is question 3 in `docs/phases/phase-01/NOTES.md`.
+- What would make us change it: the user.
+- Approved by user: yes, 2026-12-03, for the three points as worded above. The texts
+  that carry them out (D-018, D-017 and the specs) are proposals and stay "not yet".
+  **Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice
+  the run made inside this entry and for the texts that carry the points out.** Among
+  them: the derived impact-speed bound of AT-13-07, `v + (1 - 1/(2 n_sub)) g h_tick`,
+  taken in place of the fix the user had preferred. Nothing in this entry is "not yet"
+  any more; the sentence before this one is the record of 2026-12-03.
+
+### D-020: The user's decisions on the open points O-1 to O-3 (2026-12-03, fix run 3)
+- Phase: 1 (fix run 3). O-1 to O-3 are the three points that fix run 2 found and left
+  open; no review named them. Fix run 2's report is in git:
+  `git show 136140d:docs/phases/phase-01/NOTES.md`.
+- Decision (the user's, 2026-12-03, in the user's words):
+  1. O-1: "state in AT-08-03 that the box starts LINEAR_SLOP deep and settles first, and
+     write the 9.3 change so that one tick above STATIC_FRICTION_SPEED does not make a
+     point kinetic. Reproduce the 16 of 60 failures first, then show 0 of 60 in the
+     model, and re-check solver-comparison scene 5 and AT-08-04. Do not widen any limit
+     to get there. If 0 cannot be reached, say so with numbers and offer option (b), but
+     do not adopt it."
+  2. "Rule (a) of D-018/D-019 stays. The N2 redefinition stays an option only; do not
+     write it into the specs."
+  3. O-2: "add one derived tick term to AT-08-01's rolling-distance tolerance, with the
+     derivation; reproduce the 11% first."
+  4. O-3: "choose the option for AT-10-08 that needs the fewest new numbers, say which
+     and why, and replace the speed rule that came from a one-dimensional model with one
+     that is checked in a model of the actual scene."
+- Options considered: the ways to settle each point that fix run 2's NOTES.md listed
+  (table "Found in this run, not in the review, NOT fixed"). The user took the first
+  two of O-1's four, O-2's first, and left the choice for O-3 to the run with a rule.
+- Why: the user's choice.
+- **Point 1 (O-1): how it was carried out, and the result. 0 of 60 was NOT reached.**
+  (The run's work; unreviewed (fix run 3). Everything in this block that goes beyond the
+  user's words is proposed and not approved.) Evidence:
+  `python -I docs/spec/check_spec_math.py r`, a model of one box on four corner points.
+  - Reproduced first: with `MATH.md` 9.3 and AT-08-03 as fix run 2 left them, 16 of 60
+    boxes at the corner of the stay range slide away (`tan(theta) = 0.9 mu_s`,
+    `mu_k = 0.5 mu_s`, base over height `1.5 tan(theta)`; 60 Hz).
+  - AT-08-03 now states the start (`LINEAR_SLOP` deep, at rest) and that the first 0.5 s
+    are settling. **Chosen by me inside that:** the 0.5 s (AT-08-02's number, no new
+    one); a limit for the settling itself, the same 1 mm, because otherwise a box could
+    slide any distance in the settling and pass; the move measured as a distance of the
+    centre of mass in any direction; the slide acceleration measured from 0.5 s to 2 s.
+    **Cost, stated in the test:** up to 2 mm from the placing after 5.5 s, where it was
+    1 mm after 5 s. **The stricter option, not taken:** one limit of 1 mm from the
+    placing over the whole 5.5 s. The 43 modelled stay cases would pass it too (they
+    move at most 0.43 mm in the settling and 0.014 mm after it). I did not take it
+    because "settles first" then changes nothing for a stay case. Say so if you want it.
+  - `MATH.md` 9.3 now reads: a point is kinetic only if its slip is above
+    `STATIC_FRICTION_SPEED` at this tick start and was above it at the last one.
+    **Chosen by me inside that:** two tick starts and not more (one bit, no new number);
+    a new point is sorted by its slip alone, so a body that arrives sliding is kinetic at
+    once; one tick start at or below the speed makes the point static again. **This adds
+    state, which fix run 2's rule did not:** one flag per manifold point, in the
+    manifold, in both snapshot kinds and in the hash (`NETCODE.md` 3 row 9,
+    `ARCHITECTURE.md` 4.1 and stage 2; note in D-013). The layout arithmetic keeps 264
+    bytes by counting the four flags as bits of the point-count word.
+  - **Result at the corner: 10 of 60 fail, all 10 slide away for good.** On four sets of
+    60 boxes: 33 of 240 at 60 Hz (32 slide away), 8 of 240 at 120 Hz (6). No limit was
+    widened.
+  - **Why 0 cannot be reached by any change to 9.3:** waiting for 3, 4 or 10 tick starts
+    in a row gives 8 of 60 each time (7, 4 and 3 still moving after the settling), and
+    with no point ever sorted kinetic 8 of 60 fail and 3 slide away for good, up to
+    1.94 m in 5 s. Those slide on `mu_s`, through the third branch of 9.1. So fix run 2's
+    sentence "the cause is in 9.3, not in point 1" (D-018) was wrong: part of the cause
+    is in point 1. Why that branch does not hold them was not found.
+  - **Option (b) of D-018, offered and NOT adopted** (the exact one-point law for every
+    point over the limit, 8 Newton steps per point and pass), with the same 9.3 and the
+    same settling: 1 of 60 fails (1.009 mm in the settling, then it holds; none slides
+    away). On the four sets: 8 of 240 at 60 Hz (5 slide away), 0 of 240 at 120 Hz. If a
+    point also had to be above the speed at three tick starts in a row: 6 of 240 fail at
+    60 Hz and none slides away (they move up to 1.594 mm in the settling, then at most
+    0.057 mm in 5 s). With the contact loaded before the slope pulls, which is not
+    AT-08-03's start: (b) holds 240 of 240, rule (a) loses 12. So (b) is better on every
+    count and does not reach 0 at 60 Hz either. Its cost is as D-018 says: a root search
+    per point over the limit in every pass, not measured.
+  - Re-checked, as asked. AT-08-04: 63 of 63 runs inside its limits, largest error 0.44
+    of the tolerance and drift 0.29, the same as before the change. AT-08-03 in range:
+    0 of 43 stay cases fail, 0 of 37 slide cases outside 2%. Scene 5 of `MATH.md` 8.7:
+    the same 1 of 23 stay cases still slides away; 0 of 27 slide cases outside 2%; with
+    option (b) 0 of 23. No hurdle value changed (note in D-014).
+  - **A cross-check that found a difference between the model and the text.** The box
+    model of script R, like review 2's script, lets a point close freely until it is
+    `LINEAR_SLOP` deep. `MATH.md` 8.4 says the rigid row ends at touching and the soft
+    row takes over there. The two differ only for a point between touching and
+    `LINEAR_SLOP` deep. Run with 8.4 word for word, the results are the same in kind:
+    AT-08-04 0 of 63 outside, the 43 and 37 in-range cases pass, scene 5 loses the same
+    one case, and the corner goes from 13 of 60 before to 8 of 60 now (3 slide away with
+    no kinetic point; 0 fail with option (b)). `MATH.md` 8.4 was not changed.
+- **Point 2:** nothing of N2's redefinition was written into the specs. Rule (a) is
+  unchanged in `MATH.md` 9.1; only its two bullets about state and about O-1 were
+  corrected.
+- **Point 3 (O-2): how it was carried out** (the run's work; unreviewed (fix run 3)).
+  Evidence: `python -I docs/spec/check_spec_math.py r`, a model of one sphere on one
+  contact point.
+  - Reproduced first: a correct sphere is 11.0% off `d` in fix run 2's 12 cases. On the
+    8 corners of AT-08-01's ranges and 300 random cases it is outside the 2% in 128 of
+    308 at 60 Hz (worst 36.2%) and in 65 of 308 at 120 Hz (worst 17.0%).
+  - AT-08-01 now asks for `d` between `d - 2%` and `d + 2% + 5 v0 h_tick / 7`. The
+    derivation is in the test: the place is read at the end of the first tick that finds
+    the slip gone, which is less than one tick after `2 v0 / (7 mu g)` and never before
+    it, and the sphere rolls at `5 v0 / 7` meanwhile. The model shows both steps (0.006
+    to 0.997 ticks late) and every sphere inside the new limit (far side at most 0.87).
+    The term was written from the step scheme; the 2%, the speed limit and the time
+    limit are unchanged.
+  - **Chosen by me inside that:** the term is on the far side only, because the
+    derivation gives it one sign. A term on both sides would also be "one term" and
+    would let a sphere pass that stops a tick of rolling short.
+  - **Found on the way, not changed:** the near side. The step scheme leaves the sphere
+    `v0 h / 7` behind the analytic path (`h` the substep), which is 2.08% of `d` at one
+    place in the ranges (`v0` 1.03, `mu` 0.9: the slip ends right at a tick end). The
+    model is 1.86% short there, so it passes with little room. A second term,
+    `v0 h / 7` on the near side, is a twentieth of the tick term at 4 substeps and
+    would close it. The user ordered one term, so it is a question in NOTES.md.
+  - The test has no number for "the slip is gone"; the model uses a slip under
+    `1e-6 v0`. Stated in the test, not changed.
+- **Point 4 (O-3): which option, why, and what the model of the scene showed** (the
+  run's choice, as the point asks; unreviewed (fix run 3)). Evidence:
+  `python -I docs/spec/check_spec_math.py t`, a model of AT-10-08's scene in three
+  dimensions (the rows of `MATH.md` 8.4 in the order of 8.5, one pass per substep,
+  friction by 9.1 to 9.3, the pass of 9.6, the margin of 10.1; no sweep; no engine).
+  - **Chosen: the first of fix run 2's three ways. AT-10-08 says how the pushed body is
+    turned: square on to the plate.** It needs no new number. The second way, a limit
+    on the body's spin, is a new number, and the model shows that spin does not tell
+    the cases apart (bodies hit square on spin at up to 18.8 rad/s). The third way,
+    keeping the speed rule for any orientation, was modelled and does not hold: 210 of
+    389 boxes turned at random are outside it. **A turned body is now in no test.**
+  - **Chosen by me inside that:** what "square on" means for each shape (box: edges
+    along the axes; capsule: its axis parallel to the face, the case with two contact
+    points; hull: the hull of two centred rectangles); "first contact" is the first
+    tick that changes the body's velocity; the body's spin is reported with no limit.
+  - **The speed rule: its two numbers are unchanged (0.98 of the plate's speed; the
+    plate's speed + 0.1 m/s). Its reason no longer rests on the one-dimensional model.
+    The rule was checked in the model of the scene, and the model supports only part
+    of it.** Sphere: 0 of 300 outside, 1.000000 of the plate's speed. Lower bound, all
+    four shapes: holds, lowest 0.9998. **Upper bound, box, capsule and hull: outside in
+    107 + 109 + 90 = 306 of 900, by up to 2.15 m/s.** With the solve run to the end (64
+    passes) and no pass of `MATH.md` 9.6 for a pair with restitution 0: 0 of 120
+    outside. So the rule fits the scene and the solver as written misses it. One pass
+    per substep and no pass of 9.6: 107 of 300. 16 passes and the pass of 9.6: 11 of
+    300. (Fix run 5, unreviewed (fix run 5): with the friction rule of D-022 the same
+    model gives 108 + 109 + 89 = 306 of 900, up to 2.20 m/s, 109 of 300 and 11 of 300.)
+  - **I did not widen the rule and did not take the three shapes out of it.** Either
+    makes the test pass by changing the test, and rule 6 of CLAUDE.md forbids loosening
+    a tolerance or weakening a test. So AT-10-08 now stands as a test that the model
+    says the engine as specified fails for about a third of the boxes, capsules and
+    hulls. That is new open point O-4. It is the same kind of result as
+    O-1, and it is handled the way the user ordered for O-1: said with numbers, options
+    offered, none adopted.
+  - **Options for O-4, none adopted:** (a) change the solver: more passes per substep,
+    and no pass of 9.6 where restitution is 0 (a change to `MATH.md` 8.6 and 9.6 and to
+    the settings D-014 fixes for the comparison); (b) keep the solver; write the upper
+    bound for the sphere only and report the other shapes with no limit; (c) keep the
+    solver; give the other shapes a derived, much weaker bound (no speed gained in the
+    plate's frame, so at most twice the plate's speed); (d) change nothing and let
+    Phase 8's prototypes show whether a real engine does this.
+  - Not modelled: the sweep of `MATH.md` 10.2 together with the rows (1 of 1,200
+    square-on cases goes deeper than `TOI_ALLOWED_OVERLAP`, 11 of 400 turned boxes do);
+    lever arms updated inside a tick (the model fixes them at the tick start, as it
+    fixes the point matrix); anything in an engine.
+- What would make us change it: the user. For O-1: the user's answer on option (b); a
+  prototype in Phase 8 that shows whether a real engine has the corner cases at all.
+  For O-3 and O-4: the user's choice among the four options of point 4; the same
+  prototypes, which will show whether a real engine leaves a pushed box faster than the
+  plate.
+- Approved by user: yes, 2026-12-03, for the four points as worded above. What the run
+  chose inside them (listed above as "chosen by me") and the texts that carry them out
+  are proposals and stay "not yet".
+  **Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice
+  the run made inside this entry (listed above as "chosen by me") and for the texts that
+  carry the points out.** Nothing in this entry is "not yet" any more; the sentence
+  before this one is the record of 2026-12-03.
+
+### D-021: The user's decisions on O-4, O-1, AT-08-01's near side and AT-08-03's two limits (2026-12-04, fix run 4; what the run wrote in this entry is unreviewed (fix run 4))
+- Phase: 1 (fix run 4). These answer questions 1 to 4 of fix run 3's report, which is in
+  git: `git show 8453f1b:docs/phases/phase-01/NOTES.md`. No review named them.
+- Decision (the user's, 2026-12-04, in the user's words; copied by the run, and the copy
+  is unreviewed (fix run 4)):
+  1. O-4: "choice (d) with a safeguard. AT-10-08's upper speed bound stays for the sphere
+     only. For the box, capsule and hull cases mark the upper bound PROVISIONAL (set in
+     Phase 8 from prototypes; do not change the solver), keep the lower bound. Say in
+     ACCEPTANCE.md and in the Phase 8 section of the roadmap notes that Phase 8 must
+     settle it. Do not edit ROADMAP.md (locked); put the reminder in STATUS.md and
+     DECISIONS.md."
+  2. O-1: "leave the corner as a known limit; mark the corner cases of AT-08-03's stay
+     range PROVISIONAL (revisit in Phase 8); do not narrow the range, do not write option
+     (b), do not change any rule."
+  3. AT-08-01: "add the second term v0 h / 7 on the near side, with the derivation;
+     re-check that the modelled sphere at the 1.86% place passes."
+  4. AT-08-03: "keep the two 1 mm limits as written."
+  5. For the run: "Add to ACCEPTANCE.md a short table of every PROVISIONAL item (test,
+     case, reason, phase that settles it), so the gates for those phases cannot treat
+     them as failures by accident."
+- Options considered: for O-4 the four ways (a) to (d) of D-020, point 4; the user took
+  (d) and added the safeguard. For O-1 the three ways of fix run 3's question 2 (option
+  (b) written out as a proposal; the stay range narrowed; the corner left as a known
+  failure until Phase 8); the user took the third. For AT-08-01's near side: a second
+  term, or none. For AT-08-03: the two limits as written, or one limit of 1 mm from the
+  placing over the whole 5.5 s (the stricter option of D-020); the user kept the two.
+- Why: the user's choice.
+- **Reminder for Phase 8 (the user's order in point 1; unreviewed (fix run 4)).**
+  `docs/ROADMAP.md` is locked and was not edited, and no roadmap line says this. So it
+  lives here and in `docs/STATUS.md` under "Before Phase 8", as D-004's lint entries do.
+  **Phase 8 must settle the two PROVISIONAL items** of `docs/spec/ACCEPTANCE.md`
+  (section 1 has the table):
+  1. AT-10-08, the upper speed bound for a box, a capsule and a hull: set from the
+     prototypes of gate G8.1. The solver is not changed for it now.
+  2. AT-08-03, the stay cases at the corner of the stay range: revisited.
+  An item is settled when the user has decided it and the decision is recorded in this
+  file. Until then the item is measured and reported, and it is neither a pass nor a
+  failure.
+- **What PROVISIONAL means** (the run's wording of the user's word; unreviewed (fix run
+  4); proposed, not approved). `docs/spec/ACCEPTANCE.md` section 1 defines it under its
+  own heading: the cases are still drawn and run; what is measured is reported; a result
+  outside the limit is not a failure, and a result inside it is not a pass; everything
+  else in the test is judged as written; the named phase must settle the item; only the
+  user makes an item PROVISIONAL. **Chosen by me inside that:** that a result inside
+  the limit is no pass either (so nothing can be claimed from an unjudged limit); that
+  a gate report of the settling phase names an item that is still marked; where the
+  measured values are reported ("Known limits" in that phase's NOTES.md).
+- **Point 1 (O-4): how it was carried out** (the run's work; unreviewed (fix run 4)).
+  - AT-10-08's Tolerance now says which bound is judged for which shape, and the test
+    has a line "- PROVISIONAL" for the upper bound of the box, the capsule and the hull.
+    The rule's two numbers (0.98 of the plate's speed; the plate's speed plus 0.1 m/s)
+    are the ones it had. The lower bound is judged for all four shapes, the upper bound
+    for the sphere. `docs/spec/MATH.md` was not edited: no rule of the solver changed.
+  - **Chosen by me inside that:** what the test reports until Phase 8 has set the bound
+    (for each of the three shapes the number of cases above the plate's speed plus
+    0.1 m/s and the largest excess); that Phase 8 may also keep the bound it has; and
+    the sentence that the bound is final before AT-10-08 is first judged, because that
+    test runs at the Phase 10 gate.
+  - **What Phase 8 needs for it, and no plan has it yet** (mine, proposed). The
+    prototypes of gate G8.1 have to run AT-10-08's scene with a box, a capsule and a
+    hull square on. That is none of the ten scenes of `MATH.md` 8.7. It is a
+    measurement beside the comparison: no hurdle and not ranked, so D-014 is
+    unchanged. The prototypes need the contact margin of `MATH.md` 10.1 for that scene,
+    as check script T has it; without it the scene shows a missing margin and not the
+    solver. The Phase 8 plan run has to write this down.
+  - **A caution for Phase 8** (mine). A bound read off a prototype's output is close to
+    CLAUDE.md rule 6 (no expected value copied from engine output). The prototypes are
+    throwaway code and not the engine, and the user ordered this. Even so the bound
+    should be a rule with a reason, fixed before the real solver is written (G8.1 has
+    the solver chosen before the real one is written), so that it cannot be fitted to
+    the engine it will judge.
+  - Nothing was run for this point. The numbers quoted for O-4 are fix run 3's (check
+    script T, a model, no engine).
+- **Point 2 (O-1): how it was carried out** (the run's work; unreviewed (fix run 4)).
+  - AT-08-03 has a line "- PROVISIONAL" for the stay cases at the corner of the stay
+    range, and the table in `ACCEPTANCE.md` section 1 has the row. The test's Setup,
+    Ranges and Expected are word for word what fix run 3 left: the range is not
+    narrowed. `MATH.md` 9.1 to 9.3 are untouched: no rule changed. Option (b) of D-018
+    is not written out as a proposal; D-018 and D-020 still hold its numbers as an
+    option that was not taken.
+  - **Chosen by me inside that: which cases "the corner cases" are.** The stay cases
+    with all three of `tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s` and
+    `b / c = 1.5 tan(theta)`, at any slope and base. That is the corner the documents
+    have meant since fix run 2 and the one check script R models. A stay case that is
+    near the corner and not at it is judged in full. The other reading, a band around
+    the corner, needs a new number and would in effect narrow the judged range, which
+    the user ruled out. **What that leaves open:** the model does not say how wide the
+    failing region is (0 of 43 random stay cases fail, 10 of 60 at the corner), so a
+    judged case near the corner may fail in an engine. That would be reported as a
+    failure.
+  - **Chosen by me inside that:** what is reported for the corner cases meanwhile (how
+    many move 1 mm or more, and the largest move); and that the user decides in Phase 8
+    whether they are judged and by which rule.
+  - **Not made PROVISIONAL: scene 5 of `MATH.md` 8.7.** It is AT-08-03's scene, and the
+    model says Soft Step fails its hurdle on 1 of 23 stay cases (D-014, D-020). The
+    user said "do not change any rule", and D-014 says no hurdle is moved. So that
+    hurdle is judged as written. If the user wants it otherwise, that is a change to
+    D-014 and has to be made before Phase 8 starts.
+  - Nothing was run for this point. The counts are fix run 3's (check script R, a model
+    of one box on four corner points, no engine).
+- **Point 3 (AT-08-01's near side): how it was carried out** (the run's work; unreviewed
+  (fix run 4)). Evidence: `python -I docs/spec/check_spec_math.py r`, a model of one
+  sphere on one contact point, no engine.
+  - Shown first, on fix run 3's rule: where the slip ends right at a tick end (`v0`
+    1.03, `mu` 0.9, 60 Hz) the derived lag `v0 h / 7` is 2.08% of `d`, more than the 2%.
+    A sphere that shows all of it is outside `d - 2%` by 0.08% of `d`. **This "before"
+    is a derived trace and not a failing model run:** the modelled sphere is 1.86%
+    short there and passed fix run 3's rule.
+  - AT-08-01 now asks for `d` between `d - 2% - v0 h / 7` and
+    `d + 2% + 5 v0 h_tick / 7`. The derivation is in the test, in four steps: one step
+    takes `mu g h` off the speed and then moves the sphere, so after sliding for the
+    time `t` it is `mu g h t / 2` behind the analytic path, which is `v0 h / 7` at
+    `t* = 2 v0 / (7 mu g)`; the place is read at `t*` or later. The script compares the
+    sum with the closed form on 300 random cases (equal to 1.5e-15).
+  - Re-checked, as ordered: the modelled sphere at the 1.86% place passes. It is 1.86%
+    short against a limit of 4.08% of `d` there, 0.46 of the limit. Over the 308 cases
+    at 60 and at 120 Hz the near side is at most 0.15 of its limit, and the far side
+    0.87 as before.
+  - **Chosen by me inside that:** `h` is the substep, as `ACCEPTANCE.md` section 1
+    defines `h` and as the derivation gives it; the term is on the near side only.
+  - **Cost, stated in the test:** the near side is wider by up to 2.15% of `d` at 60 Hz
+    and 4 substeps, and by up to 8.6% with one substep. A sphere one tick of rolling
+    short of `d` (41.7% at that place) is still rejected.
+  - Not changed: the 2%, the far-side term, the speed and time limits, and the test's
+    Setup, Ranges, Expected, Catches and Negative check.
+- **Point 4 (AT-08-03's two limits): how it was carried out** (the run's work;
+  unreviewed (fix run 4)). The rule is unchanged: less than 1 mm during the settling,
+  and less than 1 mm during the 5 s after it. The test's Tolerance now says that the
+  user decided this and that the stricter option of D-020 (one limit of 1 mm from the
+  placing over the whole 5.5 s) is not taken. With this the user has decided two things
+  that D-020 point 1 lists as "chosen by me": that the settling has a limit of its own,
+  and that it is the same 1 mm. The 0.5 s and the way a move is measured are still
+  "chosen by me" there, and are not approved.
+- What would make us change it: the user. For points 1 and 2: what the prototypes of
+  Phase 8 show.
+- Approved by user: yes, 2026-12-04, for the five points as worded above. What the run
+  chose inside them (listed in this entry as "chosen by me") and the texts that carry
+  them out are proposals and stay "not yet". Every other entry keeps the approval line
+  it had: D-009 to D-018 are still "not yet".
+  **Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice
+  the run made inside this entry (listed as "chosen by me": what PROVISIONAL means and
+  which cases are the corner cases among them) and for the texts that carry the points
+  out.** Nothing in this entry is "not yet" any more, and D-009 to D-018 are approved,
+  each on its own line; the sentences before this one are the record of 2026-12-04.
+
+### D-022: The user's decisions on review 3's findings M1, M2 and m1 to m5 (2026-12-04, fix run 5; what the run wrote in this entry is unreviewed (fix run 5))
+- Phase: 1 (fix run 5, `docs/phases/phase-01/P01-fresh-context-REVIEW-3.md`, verdict FAIL:
+  two major findings, M1 and M2, and five minor ones, m1 to m5).
+- Decision (the user's, 2026-12-04, in the user's words; copied by the run, and the copy
+  is unreviewed (fix run 5)):
+  1. M1 and M2: "the review overturned the premise of D-021 point 2 (failures are not
+     confined to the exact corner). I choose option (c): replace the friction rule at the
+     limit in MATH 9.1 with option (b) of D-018, the exact one-point law, solved by a root
+     search with a FIXED number of iterations and a fixed starting value, no
+     data-dependent exit, so it is deterministic and independent of the tangent basis.
+     State the iteration count and why it is enough, show the worst remaining error, and
+     state the cost per sliding point. Rewrite D-018, 9.1, 9.3 as needed, and the tests
+     that rest on them (AT-08-03, AT-08-04, solver-comparison scene 5)."
+  2. "Reproduce the review's M1 result first (6 of 40 sliding away in the 0.85 to 0.9
+     band, and scene 5 case [44]), then show the new rule on a DENSE sweep of the whole
+     stay range of AT-08-03 (at least 500 cases, including the band 0.85 to 0.9 and the
+     corner, mu_k from 0.5 to 1.0 of mu_s, both 60 and 120 Hz), plus AT-08-04's 63 runs,
+     plus a resting stack case. No limit may be widened and no case removed from any
+     range."
+  3. "If the dense sweep shows 0 failures, remove the PROVISIONAL mark and table row for
+     the corner cases (O-1). If it does not, STOP and report the numbers; do not make
+     anything PROVISIONAL yourself and do not narrow ranges."
+  4. "Minor findings: fix all five. The stay range wording "< 0.9 mu_s" against the
+     corner at "= 0.9" must be made consistent; MATH 9.3's cost note must include the
+     branch ticks; every check that cannot fail must become a real check or be removed
+     and listed as a limit; the older kill-test addition that D-015 does not list must be
+     added to the list (the count changes). NOTES.md's G1.6 claim that everything the
+     model fails is PROVISIONAL is false; correct it."
+  5. Rules for the run: "commit after each item; update NOTES.md as you go; mark changed
+     text "unreviewed (fix run 5)". Do not lock ACCEPTANCE.md, do not run gate.py report,
+     lock or unlock, do not run G2.7, do not edit locked files, BRIEF.md or README.md. Do
+     not tune KT-2 or KT-3. Claim nothing about Rust."
+- **What this changes in earlier decisions of the user** (the run's reading; unreviewed
+  (fix run 5)). Point 1 replaces three earlier orders, and each of those entries keeps
+  its text as the record of its day:
+  - D-019 point 1 ("at the friction limit the tangent impulse points AGAINST the slip
+    velocity"): replaced. The impulse at the limit now opposes the slip that it leaves.
+  - D-020 point 2 ("Rule (a) of D-018/D-019 stays"): replaced for the rule at the limit.
+    Its second half stands: the N2 redefinition is still an option only.
+  - D-021 point 2 ("do not write option (b), do not change any rule"): replaced. The
+    rest of that point stands until point 3 above is decided by the dense sweep: the
+    corner is PROVISIONAL, and the range is not narrowed.
+- **Point 1 (the rule at the limit): how it was carried out** (the run's work; unreviewed
+  (fix run 5)). `MATH.md` 9.1 has the new rule and its derivation. D-018 was rewritten as
+  a whole. 9.2 and 9.3 were reworded where they described the old branches. The check
+  script has the rule as `friction_law` (rule name `spec`) and keeps the rule of fix
+  runs 2 to 4 as `run4`, so that N1, O-1, M1 and M2 stay reproducible (sections E, R and
+  U). What the user asked to be stated:
+  - **The iteration count:** five Newton steps (`FRICTION_NEWTON_STEPS = 5`), the first
+    in closed form, from the fixed start `c = 0`. No test ends them early.
+  - **Why it is enough:** the `K_t` of a box has a condition number of at most 7
+    (derived in 9.1). There five steps are exact to rounding, in double precision and in
+    single precision alike. The other single bodies that were sampled stay under 16.
+  - **The worst remaining error** (the angle between the rule's impulse and the exact
+    one; its size is `L` in every case): 1e-13 degrees at a condition number of 7, 7e-10
+    at 16, 1e-6 at 30, 0.004 at 100, 0.98 at 1,000, 4.3 at 10,000, 5.9 at 1,000,000, in
+    double precision. In single precision the result is at the rounding of single
+    precision itself, under 0.0002 degrees, up to 30.
+    (Fix run 6, review 4 findings m2 and m3; unreviewed (fix run 6): the bound 7 is for
+    a point on or inside the box, and these errors are the largest in 4,000 samples per
+    row, not bounds. D-018's evidence and `MATH.md` 9.1 have the corrected numbers;
+    the largest found at 1,000,000 is 7.5 degrees.)
+  - **The cost per sliding point:** 166 arithmetic operations per pass for a point at
+    the limit (96 multiplications, 52 additions and subtractions, 12 divisions, 6 square
+    roots), where the old rule used under a dozen. 8 passes per tick, so 1,328 per tick.
+    Counted by check script U, which runs the rule on numbers that count their
+    operations; not timed. INFERENCE: about 1 microsecond per tick for each point at the
+    limit; 1,000 boxes that slide on four points each would use about the 4 ms that
+    `MATH.md` 8.7 gives scene 9 for its whole solve.
+  - **Chosen by me inside that** (proposals, "not yet"): Newton's method on
+    `1 / |w(c)| = 1`, and not a bisection or the closed form of the quartic; the
+    division by `|j*|`; the count five (four would do for boxes); the scaling to `L` at
+    the end; that 9.1 no longer reads the sorting of 9.3. D-018 lists the options that
+    were not taken.
+  - **Known limits of the rule as written:** the error that is left above a condition
+    number of 30, and the two ends of the number range, where `|j*|^2` rounds to zero or
+    overflows (`MATH.md` 9.1).
+- **Points 2 and 3 (reproduction, sweep, AT-08-04, stack; the PROVISIONAL mark): how
+  they were carried out** (the run's work; unreviewed (fix run 5)). All numbers are from
+  models in Python (check scripts R and U). There is no engine.
+  - **Reproduced first** (commit `22e247d`, before any rule was changed; check script R
+    on the rule of fix run 4): 6 of 40 stay cases with `tan / mu_s` in [0.85, 0.9) fail
+    at 60 Hz and 6 of 40 at 120 Hz; scene 5's case [44] moves 15.479 mm in the settling
+    and 4864.203 mm after it; M2's three angles are 10.98, 31.69 and 37.69 degrees.
+    These are the review's numbers.
+  - **The dense sweep** (check script U): 950 stay cases of AT-08-03, each at 60 Hz and
+    at 120 Hz. Rows: 150 random over the whole range; 200 random in the band 0.85 to
+    0.9; 100 on the face `tan = 0.9 mu_s`; 40 on the face `mu_k = 0.5 mu_s` and 40 on the
+    face where the box is as tall as the range allows, both inside the band; 40 on each
+    of the three edges; 60 with the tallest box below the band; 240 at the corner.
+    `mu_k` runs from 0.5 to 1.0 of `mu_s` wherever a row does not pin it.
+    **At 120 Hz 0 of 950 fail. At 60 Hz 11 of 950 fail**: 1 of 100 on the face
+    `tan = 0.9 mu_s`, 2 of 40 on the face of the tallest boxes, 8 of 240 at the corner,
+    0 of 570 in the other rows. Six of the 11 slide away for good. Five move 1.0 to
+    1.2 mm in the settling and then hold. With the rule of fix run 4 the same rows gave
+    17 of 200 in the band, 17 of 100 and 3 of 40 on those two faces, and 33 of 240 at
+    the corner.
+    (Fix run 6; unreviewed (fix run 6): these are fix run 5's counts, with the reading
+    of the contact depth that review 4's finding m1 corrected. With `MATH.md` 8.4's
+    reading it is 5 of 950 at 60 Hz and 0 at 120 Hz: D-023, point 2.)
+  - **AT-08-04's 63 runs:** 0 fail; the largest error is 0.44 of the tolerance.
+  - **Point 3: the sweep does not show 0 failures, so the run took the second branch of
+    the order.** The PROVISIONAL mark of AT-08-03's corner cases and its row in the
+    table stand as the user set them in D-021. Nothing was made PROVISIONAL. No range
+    was narrowed, no limit was widened and no case was removed. The numbers are in
+    `docs/phases/phase-01/NOTES.md`.
+  - **My reading of "STOP", stated because it decided what this run did** (mine; say so
+    if it is wrong). I read it as: stop at this decision, change nothing about
+    PROVISIONAL or the ranges, and report. I did not read it as: leave point 4 undone.
+    So the five minor findings were fixed after it. Each is its own commit and can be
+    taken back alone.
+  - **What is left of O-1, for the user to decide** (not decided here): in the model 3
+    of 710 judged stay cases off the corner fail at 60 Hz, and 8 of 240 at the corner.
+    With no point ever sorted kinetic, no corner box slides away, so the direction at
+    the limit is no longer a cause (`MATH.md` 9.3).
+  - **The tests that rest on the rule.** AT-08-04 and AT-08-10 name the new rule; no
+    limit of either changed. AT-08-03's text has the sweep. Scene 5 of `MATH.md` 8.7 is
+    cleared in the model. Check script T (the model of AT-10-08) uses 9.1, so its
+    numbers moved with the rule: 108 + 109 + 89 = 306 of 900 above the bound, where it
+    was 107 + 109 + 90; by up to 2.20 m/s, where it was 2.15; spin up to 32.3 rad/s,
+    where it was 18.8. The numbers that D-017, D-020 and D-021 quote from that script
+    are fix run 3's. O-4 is as open as it was.
+- **Found while carrying out point 2, and not one of the review's findings: O-5** (the
+  run's finding; unreviewed (fix run 5)). The user ordered a resting stack case. In a
+  model (`stack_run`, check script U) stacks of 8 and 10 cubes of 0.5 m rest inside
+  AT-09-01's limits, with the new rule and with the old one alike. 12 cubes creep 15 mm
+  in the 1,000 ticks. 13 and 15 cubes fall over, with either rule. AT-09-01's own scene
+  has 15. INFERENCE, from a statics estimate apart from the model: with contacts as soft
+  as `CONTACT_HERTZ` 30 makes them, each interface is a soft hinge, and a stack of 0.5 m
+  cubes buckles above 12. With the contact frequency at 45 and at 60 Hz the 15 cubes do
+  not fall in the model and still move 5.8 and 20.4 mm, more than the 2 mm.
+  **Nothing was changed for it.** It is outside the review's findings; a change of
+  `CONTACT_HERTZ` or of the solver needs the user (`CLAUDE.md`, rule 13); and KT-2 was
+  not touched. The model is this run's own and nobody has reviewed it.
+  `ACCEPTANCE.md` section 10, item 20; `MATH.md` 8.3 and 8.7.
+- **Point 4 (the five minor findings and the claim under G1.6): how it was carried
+  out** (the run's work; unreviewed (fix run 5)). Each is its own commit.
+  - **m1.** AT-08-03's stay range reads `tan(theta) <= 0.9 mu_s`. **Chosen by me:** the
+    value belongs to the range. The other way round, keeping `<` and rewording the
+    corner, would have made the PROVISIONAL corner cases a set with nothing in it. No
+    case was taken out and no limit changed. What it means: a stay case at that value
+    which is not at the corner of all three ranges is judged, and in the model 1 of 100
+    such cases fails at 60 Hz. The slide range `> 1.1 mu_s` was not touched.
+  - **m2.** `MATH.md` 9.3's cost note has the half it left out: the ticks a point spent
+    on the old third branch, where its impulse was up to 22 degrees off for a cube's
+    corner. With 9.1 as it is now there is no such branch.
+  - **m3.** `check_spec_docs.py`. Reproduced first: with every current file read as
+    empty text, 61 of its ok lines still printed ok, in the review's seven groups. A
+    data-flow pass over the script found 37 `check()` calls whose condition uses no
+    file as it is today: 36 read only git history and one only constants. All 37 were
+    taken out, with three more comparisons between two old texts that sat inside a
+    loop. The mark checks see deletions now: a place where lines were only taken out
+    must touch a marked block. The script has a group SELF that runs both probes on
+    itself and fails if such a check comes back. Checks that this entry made untrue
+    ("MATH 9.1 to 9.3 are what fix run 3 left", "option (b) is not written out", and
+    the like) were taken out and replaced by checks of what stands now. **Where I do
+    not agree with the review:** it names three checks as reading only constants
+    (script lines 322, 820 and 878). Line 820 does. Lines 322 and 878 read today's
+    files through a helper defined inside the function (`has()` reads the tests,
+    `same()` reads `MATH.md`); both were kept.
+  - **m4.** `check_spec_math.py`. Of the review's nine, four became real checks, four
+    became lines of output, and one, the pin on the review's counts, got the finding
+    beside it as a check of its own. From my own audit of sections E, F, R, S and T
+    three more checks now run the model in place of arithmetic and twelve more became
+    lines of output. **One claim was false and is corrected:** AT-08-03's Setup said
+    that a box placed at a wrong depth "sinks to its rest depth and slides while it
+    sinks". Nothing had tested the sliding. Measured along the incline, 0 to 30 of 43
+    such boxes move 1 mm or more; every one moves 1 mm or more by sinking alone. The
+    reason for stating the depth stands: up to 8 of the 43 never stop.
+  - **m5.** The sentence "Body settings not named here (linear and angular damping,
+    speed limits) stay at the engine's defaults and are recorded" is Diff-20 in
+    `ACCEPTANCE.md` section 2 and item 20 in D-015. The count is twenty. No scene,
+    number, pass rule or sentence of KT-2 or KT-3 changed.
+  - **The claim under G1.6 in NOTES.md** ("everything the model fails is PROVISIONAL")
+    was false when it was written, as review 3 showed, and is false now in another way.
+    The new NOTES.md says what the model fails and what of that is PROVISIONAL: the
+    corner cases of AT-08-03 are; 3 of 710 modelled stay cases off the corner that fail
+    at 60 Hz are not; AT-09-01's stack of 15, which does not rest in the model (O-5),
+    is not.
+  - **Known limits of point 4:** sections A to D and G to Q of `check_spec_math.py`
+    were audited by nobody for checks that cannot fail. The data-flow pass can miss a
+    check (it takes every name bound from a file to depend on that file). The
+    reproductions of earlier findings on the texts they were found in are no longer
+    run; they are in the script's history (`git show 34a57de`).
+- Options considered: for M1 the review's three, (a) confirm the exact-corner reading and
+  record that the Phase 8 gate is expected to fail AT-08-03, (b) extend PROVISIONAL to a
+  band, (c) change the rule at the limit in `MATH.md` 9.1. The user took (c).
+- Why: the user's choice. The review showed that the rule of fix runs 2 to 4 fails
+  judged stay cases along the whole face `tan(theta) -> 0.9 mu_s`, at any `mu_k`.
+- What would make us change it: the user; the prototypes of Phase 8 (gate G8.1).
+- Approved by user: yes, 2026-12-04, for the five points as worded above. What the run
+  chose inside them (listed in this entry as "chosen by me") and the texts that carry
+  them out are proposals and stay "not yet". D-009 to D-017 are still "not yet". D-018's
+  line now names the one thing in it that this entry decides, the rule at the limit, and
+  keeps the rest "not yet".
+  **Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice
+  the run made inside this entry (listed as "chosen by me", and the run's reading of
+  "STOP") and for the texts that carry the points out.** Nothing in this entry is "not
+  yet" any more, and D-009 to D-018 are approved, each on its own line; the sentences
+  before this one are the record of 2026-12-04.
+
+### D-023: The user's decisions on review 4's findings M1 and m1 to m5, on O-1 and O-5, and on gate items G1.8, E8 and E11 (2026-12-04, fix run 6; what the run wrote in this entry is unreviewed (fix run 6))
+- Phase: 1 (fix run 6, `docs/phases/phase-01/P01-fresh-context-REVIEW-4.md`, verdict FAIL:
+  one major finding, M1, and five minor ones, m1 to m5; gate items G1.8, E8 and E11 rated
+  NOT MET).
+- Decision (the user's, 2026-12-04, in the user's words; copied by the run, and the copy
+  is unreviewed (fix run 6)):
+  1. "KT-2 (review 4, M1):
+     a) The settle rule measures each cube's drift from its SETTLED pose, not its start
+     pose. Define "settled" precisely and in a way that does not depend on the engine: the
+     pose at a fixed tick (state the tick and why it is long enough for a stack of 20 at
+     30 Hz to settle), the same for every engine. The 50 mm limit is unchanged. Write the
+     physical reason: soft contacts sink under load by design (MATH 8.2 and 8.4), and the
+     test is about drift and falling, not about the static sink. Show in your model what
+     the static sink is at 30 and 60 Hz, and that it is no longer counted.
+     b) Stack heights stay as they are (20 and 10). Do not change any other KT-2 or KT-3
+     number or rule.
+     c) Write down plainly, in KT-2, D-015 and STATUS.md, that the spec engine is expected
+     to FAIL the 20-cube run at 30 Hz by tipping (review 4's model: stands up to 12 cubes
+     at 30 Hz, 19 at 60 Hz), that this is a known limit for Phase 9, and that the G2.7
+     decision (Path A against Path B) must take into account that our own design is
+     expected to fail this run too. Add the line "G2.7 must report this engine's expected
+     result next to the outside engines' results" to STATUS.md for Phase 2.
+     d) This change is made before any outside engine has been run. Say so in D-023 and in
+     KT-2."
+  2. "O-1: mark exactly the failing group PROVISIONAL, settled in Phase 8: 60 Hz, box
+     height within 6% of the tallest allowed, slope under 19 degrees, tan/mu_s above 0.86.
+     Use review 4's m1: count with contact depth measured as MATH 8.4 writes it (5 of
+     950), and fix the project model to measure it that way. Add the row to the
+     PROVISIONAL table. Nothing else becomes PROVISIONAL."
+  3. "O-5 (15-cube stack, AT-09-01): known limit for Phase 9. Write it in AT-09-01's
+     notes, STATUS.md and the Phase 9 reminder list. Do not change contact softness or any
+     rule."
+  4. "Review 4 minor findings:
+     - m2: correct the "condition number at most 7" claim to "for points on or inside the
+       box"; state the measured outside value (about 41) and that the friction direction
+       changes by under 1e-4 degrees there.
+     - m3: replace sampled maxima in the error table with what they are: label them
+       "largest in N samples", give N, and include review 4's 7.5 degrees.
+     - m4: fix as review 4 states it.
+     - m5: for each of the 34 checks that cannot fail, either make it a real check that
+       fails when the spec text or number it guards is wrong (show it failing on purpose
+       once), or remove it and list it in NOTES.md as removed. No check may compare a
+       model with itself.
+     - Make the model script run in under 5 minutes if possible (put the slow sweeps
+       behind a flag, `--full`, and say which checks need it); report both run times."
+  5. "Gate items G1.8, E8 and E11, which review 4 says are not met: for each, say exactly
+     what the item requires, fix what a document can fix, and say plainly what only I can
+     do (for example: a passing review, or my approval)."
+  Rules for the run: "commit after each item; update NOTES.md as you go; mark changed
+  text "unreviewed (fix run 6)". Do not lock ACCEPTANCE.md; do not run gate.py report,
+  lock or unlock; do not run G2.7; do not edit locked files, BRIEF.md or README.md; claim
+  nothing about Rust. No limit may be widened except item 1a, and no case removed from any
+  range."
+- **Made before any outside engine has been run** (point 1 d). On 2026-12-04, when this
+  entry was written, no engine had been run on KT-2's or KT-3's scenes: not this engine
+  (there is none; Rust is not installed on this PC) and no other. `tools/comparison` does
+  not exist. G2.7 has not run. Every number this entry rests on is from a Python model of
+  the formulas in `docs/spec/MATH.md` or from statics.
+- Options considered: for M1 the review's three (change the settle tolerance or measure
+  it from the settled pose; change the stack heights; record that this engine is expected
+  to fail that run). The user took the second half of the first (the 50 mm stays, the
+  reference pose changes), kept the heights, and ordered the third to be written down as
+  well. For O-1: fix run 5's question 2 offered (a) leave everything, (b) mark more cases
+  PROVISIONAL, (c) another fix run on the cause; the user took (b) and described the
+  cases. For O-5: review the model first, or a fix run on the softness; the user took
+  neither and made it a known limit for Phase 9.
+- Why: the user's choice.
+- How each point was carried out is written below this line as each item is committed.
+- **Point 3 (O-5), carried out.** AT-09-01 has a note, "Known limit for Phase 9": the
+  engine as `MATH.md` specifies it is expected to fail the test; what the models say;
+  why; that the varied runs go past the stable height too; that a stiffer contact alone
+  does not pass it in the models. Phase 9 of `ACCEPTANCE.md` section 3 starts with a
+  paragraph that names both known limits. `docs/STATUS.md` has it under "In Phase 9",
+  which is the Phase 9 reminder list (the roadmap is locked and has no line for it).
+  Section 10, item 20 says what was decided. **Not changed:** the contact softness, every
+  rule of `MATH.md`, and every limit, range and number of AT-09-01. The test is judged as
+  written and is not PROVISIONAL.
+- **Point 2 (O-1), carried out.**
+  - **The model fix (review 4, finding m1).** `MATH.md` 8.4 says "each substep the
+    separation is recomputed from the current poses". The project's model
+    (`contact_run` in `docs/spec/check_spec_math.py`) read a box corner's separation
+    with the rotation of the tick start. It now has both readings (`sep`), and section
+    U counts with 8.4's (`READ_84`: the separation from the current poses and the row
+    word for word). m1 was reproduced first: the same 950 cases at 60 Hz give 11 fail
+    (6 slide away) with the old reading, 5 (2) with 8.4's, and 5 (3) and 1 (1) with
+    the two mixed readings, which is review 4's table. At 120 Hz 0 of 950 fail.
+  - **The count the documents use from now on: 5 of 950 at 60 Hz** (1 of 100 on the
+    face `tan = 0.9 mu_s`, 1 of 40 on the face of the tallest boxes, 3 of 240 at the
+    corner). AT-08-04's 63 runs, the 80 random cases of AT-08-03, scene 5 and the
+    review's 40 cases pass with 8.4's reading as they did before.
+  - **The group, in the user's words: "60 Hz, box height within 6% of the tallest
+    allowed, slope under 19 degrees, tan/mu_s above 0.86".** Written out as: at 60 Hz
+    ticks; the height `c` at least 0.94 of `b / (1.5 max(tan(theta), mu_k))`; the
+    slope under 19 degrees; `tan(theta) / mu_s` above 0.86. All 5 failing cases are in
+    it (the one that is not at the tallest height has 0.943 of it). `ACCEPTANCE.md`
+    section 1 has the row (the table has three rows now), AT-08-03 has a second
+    "- PROVISIONAL" line, the start of Phase 8 names it, and `docs/STATUS.md` has it
+    under "In Phase 8". Nothing else was made PROVISIONAL.
+  - **Chosen by me, not yet approved:** (a) "within 6%" is read as "at least 0.94 of
+    the tallest allowed height", the boundary included; (b) the same cases are judged
+    in runs at 120 Hz ticks, because the user's group says 60 Hz; (c) the older corner
+    row of D-021 was left exactly as it was. It overlaps the new row, and it still
+    covers corner cases on slopes of 19 degrees and more and at 120 Hz, none of which
+    fails in the model any more. Narrowing it would make more cases judged; that is
+    the user's to decide (NOTES.md, a question).
+  - **What the group costs, stated:** 121 of the 950 modelled cases are in the group,
+    and 116 of them stay in the model. So at 60 Hz the mark sets aside more cases
+    than fail. Outside the group 0 of 829 fail at 60 Hz.
+  - **Not changed:** no range, no limit, no rule of `MATH.md` 9.1 to 9.3, and the
+    section's sorting. Sections R, S and T of the check script and the stack runs of
+    section U keep the reading they had; section R is history and says so.
+- **Point 1 (KT-2), carried out.**
+  - 1 a. KT-2's "Settle" now reads: a cube's settled pose is its centre at the end of
+    tick 60 of the settle, and at the end of the settle its centre must be within 0.05 m
+    of its settled pose. The reason, the static sinks and the choice of the tick are
+    written under it. `ACCEPTANCE.md` section 2 has the change in its statement block
+    and as Diff-21; D-015 has it as item 21. Check script V is new: the static sink by
+    statics and by a model of the sink alone (47.6 and 150.4 mm at 30 Hz, 26.9 and
+    67.6 mm at 60 Hz, for 10 and 20 cubes), the old rule and the new one on the same
+    traces, and KT-2's own scene.
+  - **Chosen by me, not yet approved: the tick, 60.** Why 60: in the model of the sink
+    alone a stack of 20 with contacts at 30 Hz has 0.88 mm of its 150.4 mm left at the
+    end of tick 60 and moves at 0.0046 m/s; what is left falls to about 0.42 of itself
+    every 10 ticks. The other choice I looked at is tick 120: 0.005 mm left, and 180
+    ticks in place of 240 for a drift to show in the first try. With the softest contact
+    of the list in `MATH.md` 8.7 (20 Hz) 10.6 mm are left at tick 60 and 0.33 mm at
+    tick 120. If you want 120, it is one number in KT-2, Diff-21, item 21 of D-015 and
+    the check script.
+  - **Also chosen by me:** in the retry with 600 settle ticks the settled pose is again
+    the centre at the end of tick 60, and the three limits are read at the end of the
+    600 ticks. And the settled pose is the cube's centre only; the rule compares no
+    rotation, as before.
+  - 1 b. The stack heights are 10 and 20 as before. No other number or rule of KT-2 or
+    KT-3 was changed.
+  - 1 c. The expected failure of the 20-cube run by tipping is written in KT-2
+    ("Expected result of this engine"), in D-015, in AT-14-04 and in `docs/STATUS.md`,
+    with review 4's numbers (12 cubes at 30 Hz, 19 at 60 Hz), as a known limit for
+    Phase 9, and with the sentence that the G2.7 decision must take it into account.
+    `docs/STATUS.md`, "Before Phase 2", has the line "G2.7 must report this engine's
+    expected result next to the outside engines' results".
+  - 1 d. KT-2 and this entry say that the change was made before any outside engine
+    has been run.
+  - **What the changed rule no longer catches** (stated in KT-2): a stack that sinks
+    deep in the first second and then lies still. KT-2 judges no depth. For this engine
+    AT-09-01 limits the overlap to 10 mm; for an outside engine no kill test limits
+    the static sink of a stack.
+- **Point 5 (G1.8, E8, E11), carried out.** `ACCEPTANCE.md` section 5 has a new table,
+  "What G1.8, E8 and E11 require, written out": for each item the roadmap's words, what
+  it takes and who can do it. `docs/STATUS.md` ("Waiting on: you") and NOTES.md say the
+  same.
+  - **G1.8** ("Benchmark plan with no invented numbers. A fresh-context review of all
+    documents."). What a document could fix: the plan. Its 15 result cells and its 4
+    goal cells say NOT RUN, and the text check now counts them. I read the plan again
+    and found no measured or estimated time in it. Two rows gained a sentence: B9 now
+    names the friction rule's share of the step as a thing to measure (`MATH.md` 9.1
+    gives its cost as a count of operations and no time), and B15 says that the G2.7
+    report states this engine's expected result (point 1 c). **What only the user can
+    do:** order a fresh-context review, and get one that does not say FAIL. A fix run
+    cannot review its own text. No review so far has read every document in full; each
+    lists what it did not read.
+  - **E8** ("Known limits are written down. README.md matches what exists, and each
+    capability it lists names a passing test or benchmark."). What a document could
+    fix: the limits. Review 4 named one that was not written down, KT-2's run with 20
+    cubes; it is written now (point 1 c). NOTES.md, "Known limits", and
+    `docs/STATUS.md` list every one. README.md was not edited, as ordered. It lists no
+    engine capability and says "There is no engine yet", which is true. **What only
+    the user can do:** say whether README.md should change before approval (for
+    example a line that the Phase 1 specs exist), and make or order that change.
+  - **E11** ("I approve: tag and lock, following PROMPTS.md."). Nothing here is a
+    document's to fix. **What only the user can do:** say yes or no to D-009 to D-018
+    and to what the runs chose inside D-019 to D-023; read the twenty-one differences
+    of D-015; lock `docs/spec/ACCEPTANCE.md`; make the outside gate report (E1); then
+    the three steps that `docs/prompts/PROMPTS.md` lists under "Approving a phase".
+- **Point 4 (m2 to m5 and `--full`), carried out.** m2, m3 and m4 were reproduced first
+  with the project's own functions; the check script's lines start "m2 reproduced", "m3
+  reproduced" and "m4 reproduced". No rule, constant, limit or range changed for any of
+  the five.
+  - **m2.** `MATH.md` 9.1 now says that a box's `K_t` has a condition number of at most
+    7 **for a contact point on or inside the box**, and why: the first step of the
+    derivation needs it. Outside, the number is not bounded by 7. Measured with a corner
+    20 mm out of a face: about 41 on boxes with sides of 1 to 5 cm (41.09; review 4's
+    sample: 41.55). There five steps leave at most 2.0e-5 degrees, so the friction
+    direction changes by under 1e-4 degrees.
+  - **m3.** The error table of 9.1 says what its entries are: each is the largest value
+    in N = 4,000 samples (N = 1,500 in the single-precision table). It is a sample
+    maximum and no bound. A second table gives the column for five steps three times:
+    the table's 4,000 samples, 20,000 samples, and review 4's own 4,000 with its 7.50
+    degrees at a condition number of 1,000,000.
+  - **m4**, as review 4 states it. `MATH.md` 10.2, the table of 10.4 and 10.5 (d) now say
+    that step 2 bounds the overlap of a **swept** body by 15 mm. A body that moves no
+    more than `min(SPECULATIVE_MARGIN, 0.5 r_min)` in the tick is not swept; with no row
+    acting it ends up to 20 mm deeper than it started. Review 4's two cases come out of
+    the project's functions as 19.17 and 23.33 mm. The two checks of check script J
+    that carried the old claim now say "ARE SWEPT", and two new ones hold the
+    reproduction and a sample inside the slow band (41 of 4,000 over 15 mm).
+  - **m5.** Every check of sections A to D and G to Q of the model script was read and
+    judged on its code. A sub-agent did the reading and wrote the change; I read the
+    whole change, merged it, ran it, and judged the four checks of m4 myself. Of the 89
+    checks these sections had: 62 were real and are unchanged, 12 could not fail and are
+    real now, 1 was removed, 12 were partly vacuous and are fixed, and 2 are the checks
+    of m4. Two checks are new, so with the two that m4 added the sections have 92 now.
+    - **How a check was made real:** its result is compared with the number that a
+      document prints. The script reads 31 sentences from `ACCEPTANCE.md`, `MATH.md` and
+      `DETERMINISM.md` for this; if one of them is reworded its check fails.
+    - **Shown failing on purpose:**
+      `docs/phases/phase-01/check_spec_math_mutations.py` changes one thing at a time in
+      memory (a line of the model, or a number in a document) and requires that the
+      named check prints FAIL. 48 of 48 mutations do; 30 checks are named, which is
+      every check that was made real, fixed or added, and the four of m4.
+    - **Removed:** "no gyroscopic term -> no flip" in section C. Its model keeps the
+      angular velocity constant, so it compared a constant with itself. The line is
+      still printed. NOTES.md lists it as removed.
+    - **A wrong number that this work found, outside review 4's list:** `MATH.md` 8.4
+      printed the third of four gaps as 7.0 mm. The formula of the same paragraph gives
+      6.949 mm. Nothing had compared the two. It reads 6.9 now; the rule is unchanged.
+    - **My count is not review 4's.** The review says 34 checks cannot fail and 10 are
+      partly vacuous. I found 13 and 12. The review gives no list. It says that its
+      author re-read eight of the verdicts and re-ran the two checks of m4, and that the
+      other verdicts are unverified; all eight are among the checks changed here. So I
+      cannot say that each of "the 34" was handled. I can say that each of
+      the 89 was judged, and NOTES.md has the verdict for each. My guess at the gap:
+      about 17 checks that show a wrong rule failing against a one-sided limit. I count
+      them as real, because they fail if the wrong rule stops being wrong.
+  - **`--full`.** Without the flag the model script leaves out 39 checks in 5 blocks and
+    prints each block as NOT RUN where it stands and again at its end: the history of
+    the box runs with the rules of fix runs 2 to 4 (section R, 26 checks), the cause of
+    O-4 (section T, 2), and in section U the start depth of AT-08-03 (1), the dense
+    sweep of 950 cases at both rates and with all four readings (8) and the secondary
+    stacks (2). Without the flag the 121 cases of point 2's group are still run at 60
+    Hz. Run times on this PC: 166 s without the flag and 1,400 s with it (1,817 s in a
+    run the night before). Two earlier runs without the flag took 216 and 280 s. The
+    saved output is a run with the flag, and the output without it is saved next to
+    it. (As committed in
+    de50cbe the script said 41 checks, with 27 and 9 for two of the blocks. The two
+    outputs differ by 39. The script's two numbers were corrected and both runs made
+    again before the run ended.)
+- What would make us change it: the user; for point 1, only by a new, separately labeled
+  run once `docs/spec/ACCEPTANCE.md` is locked (D-015).
+- Approved by user: yes, 2026-12-04, for the five points and the rules as worded above.
+  What the run chose inside them (listed in this entry as "chosen by me") and the texts
+  that carry them out are proposals and stay "not yet". D-009 to D-018 keep the approval
+  lines they had.
+  **Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice
+  the run made inside this entry and for the texts that carry the points out:**
+  - **tick 60 for KT-2's settled pose**, with the retry taking its settled pose at the
+    same tick and the pose being the cube's centre only;
+  - **the three readings of the O-1 group:** (a) "within 6%" is "at least 0.94 of the
+    tallest allowed height", the boundary included; (b) the same cases are judged in runs
+    at 120 Hz ticks; (c) the older corner row of D-021 stays as it was, overlapping the
+    new row.
+  Nothing in this entry is "not yet" any more, and D-009 to D-018 are approved, each on
+  its own line. The words "not yet approved" in the bullets above and the sentences
+  before this one are the record of 2026-12-04.
+  Wording added in the approval run for the minor findings n1 to n4 of review 5
+  (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`), with no number or rule
+  changed: KT-2 now says that the settle check misses any movement that ends before
+  tick 60, a slide or a lean as well as a deep sink (the bullet "What the changed rule
+  no longer catches" above names only the sink); that with contacts at 20 Hz the stack
+  is still sinking at tick 60, faster than the check's 0.01 m/s, a known limit for
+  Phase 9; and that the margins of the 10-cube run are one model's. AT-08-03 now says
+  that `b` is the smaller side of a base that is not square, as the models used it,
+  and that two of the five failing cases sit at the group's edges.
+
+### D-024: Gate item G1.8 is met by the series of fresh-context reviews 1 to 5; the sub-agent's patch of fix run 6 is accepted (the user's decisions of 2026-12-05, approval run)
+- Phase: 1 (approval run). It answers the fifth fresh-context review
+  (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`, 2026-12-05, verdict PASS with
+  known limits), which rates G1.8 NOT MET "on its own" and says that only the user can
+  supply it: "order a full review, or decide that the series of reviews is enough and
+  have DECISIONS.md record it". It also answers that review's finding n5 and question
+  3 (c) of fix run 6's report (`git show 9d989b1:docs/phases/phase-01/NOTES.md`).
+- Decision (the user's, 2026-12-05, in the user's words; copied by the run):
+  1. "G1.8 is met by the series of fresh-context reviews 1 to 5 (review 1 read all
+     documents; reviews 2 to 5 reviewed every fix). Gap stated: the ARCHITECTURE and
+     NETCODE edits of fix runs 1 and 3 had no second read; Phases 2 and 3 test them in
+     code."
+  2. "applying the sub-agent's patch in fix run 6 is accepted; from now on, if the guard
+     blocks a sub-agent, stop and report."
+- Options considered: for G1.8, review 5's two: one more review that reads every
+  document in full, or the user's decision that the series is enough. The user took the
+  second and stated the gap. For the patch: accept it, or have the m5 commit (2cb11b0)
+  taken back (fix run 6 had said it can be taken back alone). The user accepted it.
+- Why: the user's choice.
+- What the review files and git say about point 1 (the run's reading, not the user's
+  words; VERIFIED means that I opened the file or ran the command in the approval run):
+  - Review 1 (2026-12-02, `P01-fresh-context-REVIEW.md`) reviewed the first text of the
+    Phase 1 documents. Its 22 findings name ACCEPTANCE, MATH, ARCHITECTURE, NETCODE,
+    FFI, DETERMINISM and BENCHMARKS, and its list "COULD NOT CHECK" names no document
+    as unread (VERIFIED). It does not say in so many words that it read each one in
+    full.
+  - Review 2 (2026-12-03) reviewed the first fix run and says of NETCODE.md "Read in
+    full". Review 3 (2026-12-04) reviewed fix runs 2 to 4, review 4 (2026-12-04) fix
+    runs 2 to 5, review 5 (2026-12-05) fix run 6. Verdicts: FAIL, FAIL, FAIL, PASS with
+    known limits (VERIFIED).
+  - The gap. `git log -- docs/spec/ARCHITECTURE.md docs/spec/NETCODE.md` lists the docs
+    run (b0e220a), four commits of the first fix run (ab514f5, fcd1a5e, ce6e956,
+    57ccc0c) and one of fix run 3 (94c7688), and no other (VERIFIED). So no run after
+    fix run 3 changed either file.
+  - What the review files say of those edits (VERIFIED). Review 2 rates NETCODE.md
+    "Read in full. No finding", and names the lines of both files at which it checked
+    the fixes of R7, R20 and R21 (R21: "FIXED as far as checked"); it does not say that
+    it read ARCHITECTURE.md in full. Review 3 rates NETCODE.md "MET (changed text
+    only)" for fix run 3's additions, and says of ARCHITECTURE.md and four other
+    files that it did not read them in full: "Only the changed parts and the parts
+    the request named." Review 4 lists both files as not read in full, and review 5
+    did not read them. **So the review files show a second read of part of these
+    edits, and no read of either file as a whole after fix run 3. The gap as the user
+    states it is the wider of the two readings, and it is the one recorded.**
+  - Review 5 says, under G1.8, that "no review has read every document" (VERIFIED).
+    The user's decision is how the gate item is read from here on; the sentence stays
+    in the review file as its author wrote it.
+- What point 2 means for the runs (my reading): if the guard refuses an edit that a
+  sub-agent tries, the run stops, writes BLOCKED in NOTES.md with the evidence and the
+  options, and waits. It does not apply the sub-agent's change itself, in the main
+  checkout or anywhere else. The m5 change of fix run 6 (commit 2cb11b0) stays.
+- Where the gap is carried: `docs/STATUS.md`, in the list of known limits and under
+  "Before Phase 2". The roadmap is locked and has no line for it.
+- What would make us change it: the user; a fault that Phase 2 or Phase 3 code finds in
+  the ARCHITECTURE or NETCODE text that the gap names.
+- Approved by user: yes, 2026-12-05 (the user's own decision; recorded in the approval
+  run).
 
 ---
 
diff --git a/docs/STATUS.md b/docs/STATUS.md
index 0f45daf..ac8e068 100644
--- a/docs/STATUS.md
+++ b/docs/STATUS.md
@@ -1,100 +1,416 @@
 # Status
 
-- Current phase: 0
-- Last run: Phase 0 docs run of 2026-12-02, in two steps. Step 1 recorded your decisions and
-  wrote the patch for the locked files (commit 0f30684). Step 2 applied your answers to its
-  three questions: the lint list went from 74 entries to 66, and the patch was made again.
-  Before it: the fix run of 2026-12-01 (evening) for
-  `docs/phases/phase-00/P00-run-03-REVIEW.md`.
-- Next run type: none planned. Phase 0 waits for your approval. After that: the Phase 1 docs
-  run, which starts with the second patch (see "Open for the start of Phase 1").
-- Approved phases: none
+- Current phase: 1 (architecture, math and acceptance specs; documents only).
+  **Phase 1 is ready for you to lock.**
+- Last run: Phase 1 **approval run** (a small docs run), on your order dated 2026-12-05.
+  It ran on 2026-12-07 by this PC's clock; every approval is recorded with your date,
+  2026-12-05. It recorded your approvals, wrote D-024, added wording for review 5's
+  minor findings n1 to n4 and brought this file up to date. **It changed no number,
+  range, limit or rule of any test.** It locked nothing, edited no locked file and ran no
+  gate command but `check`. Its report is `docs/phases/phase-01/NOTES.md`.
+  The runs before it: the docs run and the first fix run (2026-12-02); review 2 and fix
+  runs 2 and 3 (2026-12-03); fix run 4, review 3, fix run 5 and review 4 (2026-12-04);
+  fix run 6 (2026-12-04 and 2026-12-05, on D-023); review 5 (2026-12-05).
+- **Review 5** (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`): **PASS with known
+  limits.** No blocker and no major finding. It rebuilt KT-2's stack and AT-08-03's box in
+  models of its own and got fix run 6's numbers. Five minor findings: n1 to n4 are
+  wording and are closed in the text by the approval run; n5 (the sub-agent's patch) is
+  answered by D-024.
+- **What the approval run recorded** (each line is in `docs/DECISIONS.md` with the date
+  2026-12-05):
+  - **Approved:** D-009; D-010; D-011, "with caution: AT-03-06 in Phase 3 checks it";
+    D-012; D-013; D-014; D-015 with its twenty-one differences from D-002's text; D-016,
+    "cbindgen licence decided in Phase 5"; D-017, "cost measured in Phase 10"; D-018 in
+    full.
+  - **Approved:** every choice the runs made inside D-019 to D-023. Among them: the
+    derived impact-speed bound of AT-13-07 (D-019), tick 60 for KT-2's settled pose and
+    the three readings of the O-1 group (D-023).
+  - **BC-36 accepted.** `docs/research/BRIEF_CHANGES.md` and the header of
+    `docs/phases/phase-01/P01-brief.patch` say so. The patch's diff is byte for byte what
+    it was, and it still fits `docs/BRIEF.md` (`git apply --check`). **Not applied:** the
+    brief is locked and applying it is yours.
+  - **D-024 (yours):** gate item G1.8 is met by the series of fresh-context reviews 1 to
+    5. The gap you stated: the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no
+    second read; Phases 2 and 3 test them in code. The sub-agent's patch of fix run 6 is
+    accepted. From now on, if the guard blocks a sub-agent, the run stops and reports.
+  - **Wording only, for review 5's n1 to n4** (`docs/spec/ACCEPTANCE.md`; each added
+    piece is marked "unreviewed (approval run)", and nothing was taken out):
+    - n1: KT-2 says that its settle check misses any movement that ends before tick 60,
+      a slide or a lean as well as a deep sink.
+    - n2: KT-2 says that with contacts at 20 Hz the stack is still sinking at tick 60
+      (0.0117 m/s for 10 cubes, 0.037 m/s for 20), faster than the 0.01 m/s limit. A
+      known limit for Phase 9.
+    - n3: AT-08-03 says that `b` is the smaller side of a base that is not square, as
+      the models used it, and that the failing cases C[94] and D2[15] sit 0.003 and
+      0.006 inside the group's edges.
+    - n4: KT-2 says that the margins of its 10-cube run (16 mm, 48.8 mm) come from one
+      model, and gives review 5's numbers next to them (24.6 mm, 54.7 mm).
+- Waiting on: you. **What is yours to do now, in the order I suggest** (gate items E1
+  and E11):
+  1. **Lock `docs/spec/ACCEPTANCE.md`** with your outside copy of the gate. It is
+     protected and **not locked**; `gate.py check` says "NEEDS YOUR APPROVAL" until it
+     is. **G2.7 must not run before this file is locked.**
+  2. **Apply `docs/phases/phase-01/P01-brief.patch`**, all four blocks, and lock again.
+     Its first lines say how, and what the lock step must print. The lock code changes.
+  3. **BC-37** is still proposed, and your order did not name it: `CLAUDE.md` line 4
+     still says "The user must be able to explain every part of it." If you accept it,
+     it is a one-line edit by hand before the same lock. Until then CLAUDE.md and D-008
+     disagree, and Claude Code follows D-008.
+  4. **Make the report** with your outside copy of the gate (phase 1; gate item E1).
+     The gate's DIFF file leaves out `docs/phases/`, so attach the patch file, NOTES.md
+     and the check scripts yourself if a reviewer should see them.
+  5. **Approve Phase 1:** lock, commit "P01 approved", tag `phase-01-approved`
+     (`docs/prompts/PROMPTS.md`, Part 2, "Approving a phase").
+  Not needed for the lock, still yours:
+  - README.md (gate item E8). Review 5: it claims nothing that does not exist, and by
+    its own rule it lists only work that passed its phase gate. A line for the Phase 1
+    specs can follow the approval, if you want one. It was not edited.
+  - Post the five developer questions at the end of `docs/DECISIONS.md` and bring back
+    the answers, or the fact that nobody answered. (Open since Phase 0.)
+  - The questions in `docs/phases/phase-01/NOTES.md`.
+- Open BLOCKED items: **none.** The guard stopped nothing in the approval run. The two
+  things it stopped in fix run 6 are answered: applying the sub-agent's patch is accepted
+  (D-024), and **from now on a run stops and reports when the guard blocks a sub-agent.**
+  A command that only carries the words of the gate's lock command inside text is still
+  refused by the guard; such a sentence is written with the edit tool. The one BLOCKED
+  item of fix run 3 (AT-10-08's upper speed bound for a box, a capsule and a hull: O-4)
+  is PROVISIONAL by D-021, point 1, and Phase 8 has to set it.
+- **Gate items of Phase 1, as they stand** (the table with evidence is in NOTES.md):
+  - G1.1 to G1.7: the documents exist with the listed content. Review 5 rated G1.2 MET
+    and G1.6 MET in form, and could not tell for the documents it was not ordered to
+    read (G1.1, G1.3, G1.4, G1.5, G1.7).
+  - G1.8: **met by your decision D-024**, with the gap stated there.
+  - E3: met. E8: met (review 5), and the two gaps it found in KT-2's text are closed.
+  - E1 and E11: **yours.** Your yes to the decisions is recorded. Nothing is locked,
+    reported or tagged yet.
+- Approved phases: 0 (commit 527368d, tag `phase-00-approved`). Lock code at the start and
+  at the end of every Phase 1 run so far, the approval run included: 31e24c88135d.
 - **Your priorities** (D-006, set on 2026-12-02), in this order:
   1. Developer adoption: usable and fully functional for big indie co-op games, Unity first.
   2. The engine must be written from scratch.
   3. Your resume is not a goal. Plans are not made around your hours.
+  The requirement that you can explain every part is dropped (D-008). Reviews carry that job.
 - **Where the project stands on them:**
   - As a product that studios would adopt, the case is **NOT SHOWN** (D-001). It stays that
-    until the kill tests have run (gate G2.7, in Phase 2). This is priority 1, and nothing
-    gathered in Phase 0 supports it yet.
-  - "From scratch" is a requirement. Claude Code does not drop it on its own.
-  - **Path A** (own engine) or **Path B** (build on Box3D or Rapier): you decide after the
-    BC-32 results. Until then the work follows Path A. Note the order: Phase 1 specifies an
-    own engine before those results exist.
-- Decided by you. Each is in `docs/DECISIONS.md` with "Approved by user: yes":
-  - D-001: CHANGE, accepted as written (2026-12-02).
-  - D-002: the three candidate differentiators, accepted as written (2026-12-02). Their
-    numbers are still [PROPOSED].
-  - D-003: machine, Unity 6000.3, platforms (2026-12-01, and again 2026-12-02).
-  - D-004: the extended lint list (BC-35), with 66 entries. Not to be applied now. The 8
-    entries for `gamma`, `ln_gamma`, `erf` and `erfc` are deferred to Phase 2, when the pinned
-    toolchain exists.
-  - D-005: BC-32 accepted and placed inside Phase 2 as G2.7. BC-33 on hold until the BC-32
-    results and the first developer answers. BC-34 not decided. BC-01 to BC-04 accepted; I
-    read them in full first (BRIEF_CHANGES.md section 9).
-  - D-006: the priorities above. The requirement that you can explain every part stays.
-  - D-007: `docs/research/check_formulas.py` stays where it is. Unity 6000.6.3f1: not now.
-    README.md is left as it is. The brief wording for BC-01 to BC-04 and BC-36 goes in a
-    second patch at the start of Phase 1.
-- **Not applied.** These files are locked and I did not touch them:
-  - `docs/ROADMAP.md` (the G2.7 line) and `tools/gate/core-clippy.toml` (the lint list, from
-    18 entries to 66): the exact change is `docs/phases/phase-00/P00-locked-files.patch`. Its
-    first lines say how to apply it and what was checked. This is its second version. If you
-    saved a copy of the first one (74 entries, commit 0f30684), do not apply that copy.
-    NOT TESTED: whether Clippy accepts the list (no Rust on this PC).
-  - `docs/BRIEF.md`: BC-01 to BC-04 are accepted, and their exact wording for the brief is
-    not written yet. The brief also still says "It is a resume project" (BC-36, proposed).
-    Both wait for the second patch.
-- **Open for the start of Phase 1: the second patch.** It will hold the exact brief wording
-  for BC-01 to BC-04 and BC-36 (your decision of 2026-12-02). It is not written yet.
-  - What each item still needs is in `docs/research/BRIEF_CHANGES.md`, section 9.
-  - Prompt 1 in `docs/prompts/PROMPTS.md` has no step for it. Name it when you start the
-    Phase 1 run, or point to this line.
-  - You apply it the same way as the first patch, and the lock code changes again.
-- Waiting on: you.
-  1. Make a new report with your outside copy of the gate (type `docs`), then have it
-     reviewed or approve it yourself. The gate's DIFF file leaves out `docs/phases/`, so
-     attach the patch file yourself if the reviewer should see it. Make the report before you
-     apply the patch, or after you have locked again: in between, the gate is RED.
-  2. Read the patch file, apply it and lock again. The steps are in its first lines. One thing
-     to know first: unlocking `core-clippy.toml` does not let Claude Code edit it, because the
-     guard blocks everything under `tools/gate/`. Applying the patch by hand needs no unlock.
-     The roadmap line should be in before the Phase 1 run, the lint list before the Phase 2
-     build run.
-  3. Post the five developer questions at the end of `docs/DECISIONS.md` and bring back the
-     answers, or the fact that nobody answered.
-  4. Gate item E10: your run 04 report says "skipped" for explaining the phase's main idea.
-     The plain-language part of NOTES.md is written for that.
-  5. Approve Phase 0 (lock, commit, tag: `docs/prompts/PROMPTS.md`, Part 2), or say what is
-     missing.
-- **Unreviewed text.** Two layers, and no independent review has looked at either:
-  - The fix run of 2026-12-01 ended with a second review that found 15 things. I corrected
-    them after checking each against its source. Those corrections are marked "(second
-    review)" in the documents.
-  - Everything written on 2026-12-02, in both steps: the approval lines and notes in D-001 to
-    D-005, the new D-006 and D-007, the changes in BRIEF_CHANGES.md (with the 66-entry lint
-    text), both versions of the patch file, this file and NOTES.md.
-  The full list is in NOTES.md.
-- Later (your list of 2026-12-02; not part of Phase 0):
+    until the kill tests have run (gate G2.7, in Phase 2).
+  - **Path A** (own engine) or **Path B** (build on Box3D or Rapier) is **open** until the
+    G2.7 results (D-001, D-006). The Phase 1 specs describe Path A. Each document has a
+    section "Under Path B" that says which parts would be unused.
+  - Nothing has been compiled or run. No engine code exists. Rust is not installed on this
+    PC, so Clippy has never run on the lint list. Every number in the specs that is not a
+    formula comes from a Python model or from statics.
+
+## PROVISIONAL items and known limits, each with the phase that settles it
+
+"Settles" means: you decide it there and `docs/DECISIONS.md` records it. The roadmap is
+locked and has no line for any of these. They live in this table, in the lists under
+"Reminders by phase" below and in the decisions named.
+
+**PROVISIONAL** (`docs/spec/ACCEPTANCE.md` section 1 has the table: three rows). Until
+settled, each is measured and reported, and is neither a pass nor a failure.
+
+| # | Item | What the models say | Decision | Phase that settles it |
+|---|---|---|---|---|
+| P1 | AT-10-08: the upper speed bound for a box, a capsule and a hull pushed by a fast kinematic plate (O-4) | 306 of 900 leave faster than the bound, by up to 2.20 m/s | D-021, point 1 | **Phase 8** sets it from the prototypes of gate G8.1. The test is first judged at the Phase 10 gate |
+| P2 | AT-08-03: the stay cases at the corner of the stay range (O-1) | 3 of 240 fail at 60 Hz, 0 of 240 at 120 Hz | D-021, point 2 | **Phase 8**, before its own gate is reported |
+| P3 | AT-08-03, at 60 Hz ticks only: the group of the tallest boxes on shallow slopes near the end of the stay range (O-1) | 5 of 950 stay cases fail at 60 Hz, all in the group (121 cases); 0 of 829 outside it; 0 of 950 at 120 Hz. Two of the five sit 0.003 and 0.006 inside the group's edges, so an engine may fail a judged case just outside it | D-023, point 2 | **Phase 8**, before its own gate is reported |
+
+**Known limits.** Each test is judged as written; a failure is reported as a failure.
+
+| # | Limit | Where it is written | Phase that settles it |
+|---|---|---|---|
+| K1 | O-5: AT-09-01, the stack of 15 cubes (gate G9.1), is **expected to FAIL** by tipping. A stack of 0.5 m cubes stands up to 12 cubes with contacts at 30 Hz | AT-09-01's note; D-023, point 3 | **Phase 9.** The Phase 8 prototypes show it first (scene 1 of the solver comparison) |
+| K2 | KT-2's run with 20 cubes, and with it AT-14-04 (gate G14.4), is **expected to FAIL** at the settle check, by tipping | KT-2, "Expected result of this engine"; D-015; D-023, point 1 c | **Phase 9.** Phase 2 reports it first: G2.7 states this engine's expected result next to the outside engines' |
+| K3 | KT-2's settle check with contacts at 20 Hz: the stack is still sinking at tick 60 (0.0117 m/s for 10 cubes, 0.037 m/s for 20), faster than the check's 0.01 m/s. 20 Hz is not a default | KT-2, "Why tick 60"; the start of Phase 9 in ACCEPTANCE.md | **Phase 9** (your order of 2026-12-05) |
+| K4 | KT-2's settle check misses any movement that ends before tick 60: a slide or a lean, not only a deep sink. No kill test judges how deep a stack sinks | KT-2, "What the check still catches, and what it no longer does" | None. It comes with a reference taken at a fixed tick, which you ordered and approved (D-023) |
+| K5 | KT-2's run with 10 cubes: its margins are one model's (16 mm from the settled pose and 48.8 mm from the start; review 5's model: 24.6 mm and 54.7 mm). With contacts at 60 Hz, not a default, the 10 cubes move near the 0.01 m/s limit (0.0095, 0.0110 and 0.0092 m/s in three models) | KT-2, "Expected result of this engine"; ACCEPTANCE.md section 10, item 21 | No decision names one. An engine shows it first in Phase 2 (G2.7, outside engines) and in Phase 8 (prototypes) |
+| K6 | D-011, free rotation by a splitting rule: approved "with caution". The literature for the method was not opened | D-011 | **Phase 3:** AT-03-06 checks it (your words) |
+| K7 | D-016: `cbindgen` is under MPL-2.0. A build tool under that licence, or a header written by hand | D-016 | **Phase 5** decides the licence |
+| K8 | D-017, continuous collision: the cost is not measured. At 60 Hz almost every body faster than 1.2 m/s is swept | D-017 | **Phase 10** measures it |
+| K9 | D-018, friction at the limit: the cost is counted (166 arithmetic operations per pass for a point at the limit), not timed. The error table gives the largest of each sample, not a bound | D-018; `MATH.md` 9.1; benchmark row B9 | **Phase 8** times it (the prototypes of G8.1) |
+| K10 | The contact softness and slop defaults (`MATH.md` 1 and 8.3) are [PROPOSED] | D-014; `MATH.md` 8.7 | **Phase 8:** the solver comparison decides them with the solver |
+| K11 | D-024's gap: the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no second read | D-024 | **Phases 2 and 3** test them in code |
+| K12 | A body too slow to be swept is held by its contact rows only. That the rows hold it is INFERENCE; no model has a row and a sweep together | `MATH.md` 10.2 | **Phase 10** |
+| K13 | A swept ball reports an impact speed above the ideal fall's. AT-13-07 has the derived bound, `v + (1 - 1/(2 n_sub)) g h_tick`; the fix you first preferred needs new snapshot state and was not taken | D-019 (approved 2026-12-05); `MATH.md` 9.6 | None planned. AT-13-07 runs at the Phase 13 gate |
+| K14 | Soft contacts rest a few millimetres deep under load, and joints sag by the same formula. AT-09-01's 10 mm for 15 boxes (9.73 mm on paper), KT-3 part D's 5 mm and AT-12-02's 100:1 chain (14.9 mm against 20 mm) leave little room | `MATH.md` 8.3; "Results you should know", item 2, below | The gates that run them: **Phase 2** (KT-3, outside engines), **Phases 9, 12 and 14** |
+| K15 | The model script's audit for checks that cannot fail (review 4, m5): 13 found and fixed and 12 partly vacuous fixed, against the review's 34 and 10 with no list. Review 5: fixed for every defect review 4 named; the count of 34 cannot be reconciled | NOTES.md, "Known limits" | None. Another fix run only if you order one |
+| K16 | Smaller gaps in tests, as fix runs 3 and 4 left them: a body that is turned and pushed by a kinematic plate is in no test; no test restores a snapshot between the two ticks in which a contact point turns kinetic; AT-08-06's ratio rule at one substep; AT-13-09's one kind of pull; AT-07-05's largest mesh | NOTES.md, "Known limits" | No phase is named for any of them |
+| K17 | Everything is a model: one box on four corner points, one sphere, one pushed body, one stack of cubes, in Python. There is no engine | every spec; NOTES.md | **Phase 2** (toolchain; G2.7 on outside engines); **Phase 3** on (this engine) |
+
+## Reminders by phase
+
+The marks "unreviewed (fix run ...)" that these lists carried are gone from this file:
+reviews 3 and 4 read fix runs 2 to 5, review 5 read fix run 6, and you approved the
+decisions behind them on 2026-12-05. What the approval run added is unreviewed.
+
+- Before Phase 2:
+  - **G2.7 must report this engine's expected result next to the outside engines'
+    results** (your decision of 2026-12-04, D-023, point 1 c; repeated in your order of
+    2026-12-05).
+    **The engine as `MATH.md` specifies it is expected to FAIL KT-2's run with 20 cubes,
+    by tipping over at the settle check** (review 4's model and statics: a stack of
+    0.5 m cubes stands up to 12 cubes with contacts at 30 Hz and up to 19 at 60 Hz; the
+    project's model, check script V, agrees; in review 5's model the 20 cubes tip at
+    every contact frequency of the list). The run with 10 cubes settles in the model.
+    It is a known limit for Phase 9. **The G2.7 decision between Path A and Path B must
+    take into account that our own design is expected to fail this run too.**
+  - **Install Rust on this PC and pin the toolchain** (`rustc` and `cargo` were not found
+    on 2026-12-02). Pinned means a `rust-toolchain.toml` with an exact version, so that
+    every run and every reviewer builds with the same compiler.
+  - **Add the 8 deferred lint entries** (`gamma`, `ln_gamma`, `erf`, `erfc`, for `f32`
+    and `f64`). Once the toolchain is pinned, the run tests whether Clippy takes them,
+    with or without `allow-invalid`, and brings you the result. The entries go into the
+    locked lint file `tools/gate/core-clippy.toml`, so the change itself is yours to
+    make or to unlock. No roadmap item and no prompt says this, so it lives here (D-004).
+  - Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet. Name it when you start
+    the Phase 2 runs, or point to this line.
+  - **D-024's gap:** the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no
+    second read. Phases 2 and 3 test them in code; a plan run that builds on those
+    sections should say so in its PLAN.md.
+  - The tests found missing in Phase 1 (ACCEPTANCE.md section 6), and the five tests added
+    in the fix run, have no gate number. If you want the gate to enforce them, the roadmap
+    (locked) needs lines for them.
+- In Phase 3: AT-03-06 checks the rotation rule of D-011, which you approved "with
+  caution" (2026-12-05).
+- Before Phase 5: Unity 6000.6.3f1 is not installed, by your decision (D-007). On 6000.3
+  alone the backend spike will most likely end in "registers but cannot be selected"
+  (BRIEF_CHANGES.md BC-21, not decided). The question comes back then. Also in Phase 5:
+  the `cbindgen` licence question of D-016 (your words of 2026-12-05: "cbindgen licence
+  decided in Phase 5").
+- Before Phase 8: the contact softness and slop defaults (MATH.md 1 and 8.3) are
+  [PROPOSED]. The solver comparison (MATH.md 8.7) decides them together with the solver.
+  Its value lists and its 4 ms budget are fixed now (D-014, approved 2026-12-05). If you
+  want other values, change them before Phase 8 starts, not after.
+- **In Phase 8: settle the PROVISIONAL items** (your decisions of 2026-12-04, D-021 and
+  D-023). The roadmap is locked and has no line for this, so the reminder lives here, in
+  D-021 and in D-023. `docs/spec/ACCEPTANCE.md` section 1 has the table: three rows.
+  1. **AT-10-08, the upper speed bound for a box, a capsule and a hull.** Phase 8 sets
+     it from the prototypes of gate G8.1. For that the prototypes have to run
+     AT-10-08's scene with those three shapes square on, as a measurement beside the
+     comparison (no hurdle, not ranked). The Phase 8 plan run must write that down.
+  2. **AT-08-03, the stay cases at the corner of the stay range** (`tan(theta) = 0.9
+     mu_s`, `mu_k = 0.5 mu_s`, `b / c = 1.5 tan(theta)`). Left as a known limit (O-1).
+     Phase 8 revisits them with the prototypes, before its own gate is reported: that
+     gate runs AT-08-03. Only the corner itself is marked. A stay case near it is
+     judged in full, and scene 5 of the solver comparison is not PROVISIONAL.
+     Fix run 5: with the friction rule of D-022 the model fails 8 of 240 corner cases
+     at 60 Hz and none at 120 Hz, and 3 of 710 judged cases off the corner at 60 Hz.
+     Fix run 6: counted with the contact depth read as `MATH.md` 8.4 writes it, 3 of
+     240 corner cases fail at 60 Hz and none at 120 Hz. This row was not changed by
+     D-023; item 3 overlaps it.
+  3. **AT-08-03, at 60 Hz ticks: the group of stay cases that fails in the model**
+     (your decision of 2026-12-04, D-023, point 2): box height within 6% of the tallest
+     allowed, slope under 19 degrees, `tan(theta) / mu_s` above 0.86. Counted as
+     `MATH.md` 8.4 writes the contact depth, 5 of 950 modelled stay cases fail at
+     60 Hz, all in this group, and 0 of 950 at 120 Hz. 121 of the 950 cases are in the
+     group; outside it 0 of 829 fail. The same cases are judged at 120 Hz. Phase 8
+     settles it with the prototypes, before its own gate is reported.
+     Approval run: "within 6%" is "at least 0.94 of the tallest allowed height, the
+     boundary included" (your yes of 2026-12-05), and `b` is the smaller side of a base
+     that is not square. Two of the five failing cases sit 0.003 and 0.006 inside the
+     group's edges (review 5, n3).
+  Also for Phase 8, from the table above: the prototypes time the friction rule of
+  D-018 (K9), and the solver comparison decides the contact softness (K10).
+  An item is settled when you have decided it and DECISIONS.md records it. Until then
+  it is measured and reported, and it is neither a pass nor a failure.
+- **In Phase 9: deal with the known limits** (your decisions of 2026-12-04, D-023, and
+  of 2026-12-05 for item 3). This is the Phase 9 reminder list. The roadmap is locked and
+  has no line for it, so it lives here, at the start of Phase 9 in
+  `docs/spec/ACCEPTANCE.md` and in D-023. A known limit is not PROVISIONAL: the test is
+  judged as written, and a failure is reported as a failure.
+  1. **O-5: AT-09-01, the stack of 15 cubes (gate G9.1). The engine as `MATH.md`
+     specifies it is expected to FAIL it, by tipping over.** In two models written apart
+     from each other (the project's and review 4's) and by statics, a stack of 0.5 m
+     cubes with `CONTACT_HERTZ` 30 stands up to 12 cubes; 13 and 15 fall. The cause is
+     the soft contact (each interface is a soft hinge), not the friction rule. A stiffer
+     contact alone does not pass the test in the models: at 45 Hz the 15 cubes stand and
+     move 5.8 to 9.3 mm against the 2 mm; at 60 Hz they keep moving about 20 mm in every
+     1,000 ticks. By your decision nothing was changed: not the contact softness, not a
+     rule, not a number of the test. Phase 9 has to deal with it: either the solver and
+     settings that gate G8.1 chooses do better than the models, or you decide what
+     changes. Scene 1 of the solver comparison (`MATH.md` 8.7) is the same stack, so the
+     Phase 8 prototypes will show it first.
+  2. **KT-2's run with 20 cubes, and with it AT-14-04 (gate G14.4). Expected to FAIL at
+     the settle check, by tipping,** for the same reason: 20 cubes are more than the 12
+     that stand at 30 Hz. KT-2's settle check itself was changed by your decision (it
+     measures from the settled pose, the centre at the end of tick 60, so the static
+     sink is no longer counted); the tipping is not a matter of that check.
+  3. **KT-2's settle check with contacts at 20 Hz** (review 5, n2; your order of
+     2026-12-05). The stack is still sinking at the end of tick 60: at 0.0117 m/s for 10
+     cubes and 0.037 m/s for 20 in review 5's model of the sink alone, and the same in
+     the project's. That is faster than the check's own 0.01 m/s limit, and 4.1 mm and
+     10.6 mm of the sink are still to come. 20 Hz is the softest value of the list in
+     `MATH.md` 8.7 and not a default. The tick, 60, is approved and unchanged.
+- In Phase 10: measure the cost of continuous collision (D-017; your words of 2026-12-05:
+  "cost measured in Phase 10").
+- Later (your list of 2026-12-02; not part of Phase 0 or 1):
   - P25: LEGO Voyagers as a numbered problem in PROBLEMS.md.
   - A proper assessment of Klotho (only its README was read).
   - A proper assessment of Photon's Quantum Friendslop sample (run it; read the remaining
     Quantum pages).
-- Still open in `docs/research/BRIEF_CHANGES.md`: BC-05 to BC-31, BC-33 (on hold) and BC-34.
-  BC-36 is proposed and waits for the second patch.
-- Open BLOCKED items: none
-- Before Phase 1 is approved: fix the numbers in D-002 tests 2 and 3. They are still
-  [PROPOSED], and the kill tests (G2.7) must not be tuned after seeing results.
-- Before Phase 2:
-  - Install Rust on this PC (`rustc` and `cargo` were not found on 2026-12-02).
-  - Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet.
-  - **The 8 deferred lint entries** (`gamma`, `ln_gamma`, `erf`, `erfc`, for `f32` and `f64`).
-    Once the toolchain is pinned, test whether Clippy takes them, with or without
-    `allow-invalid`, and bring the result to you. Adding them is one more change to the
-    locked lint file. No roadmap item and no prompt says this, so it lives here (D-004).
-- Before Phase 5: Unity 6000.6.3f1 is not installed, by your decision (D-007). On 6000.3 alone
-  the backend spike will most likely end in "registers but cannot be selected"
-  (BRIEF_CHANGES.md BC-21, not decided). The question comes back then.
-- Evidence that is not in the project: the first run's saved page copies and its reviewer's
-  full report are in Windows temp folders (paths in the run 03 review). Copy them somewhere
-  safe if you want to keep them.
+
+## What Phase 1 has produced
+
+- The documents (all approved in their decisions on 2026-12-05; none is locked yet):
+  - `docs/spec/ARCHITECTURE.md`, `MATH.md`, `DETERMINISM.md`, `NETCODE.md`, `FFI.md`,
+    `ACCEPTANCE.md`; `docs/benchmarks/BENCHMARKS.md` (a plan; every result says NOT RUN).
+  - `docs/spec/ACCEPTANCE.md` has the two kill tests (section 2) and 93 tests (section 3):
+    88 from the docs run and 5 added in the first fix run. No run since added or removed
+    a test. It is protected and **not locked**. Its section 10 has the open points:
+    item 13 (O-1), item 14 (O-2), item 17 (O-3 and O-4), item 20 (O-5) and item 21
+    (KT-2). The end of its section 1 has the three PROVISIONAL rows.
+  - `docs/spec/check_spec_math.py` and its saved output
+    `docs/phases/phase-01/check_spec_math.out.txt`: 245 checks, all "ok", in a run
+    with `--full` (fix run 6's; the approval run did not change the script and ran it
+    without the flag, as ordered). Without the flag 206 of them run; that output is
+    saved as `check_spec_math.quick.out.txt`.
+    Plain Python models of the formulas. Not engine code. The checks compare the models
+    with the numbers the documents print, so rewording one of 31 quoted sentences makes
+    its check fail. `docs/phases/phase-01/check_spec_math_mutations.py` and its saved
+    output `check_spec_math_mutations.out.txt` show each check that fix run 6 changed
+    failing on purpose once (48 of 48).
+    **Several of its "ok" lines state a failure of the specified engine in the model**
+    (O-1, O-4, O-5, KT-2 with 20 cubes): "ok" there means the script reproduced the
+    number the documents quote.
+  - `docs/phases/phase-01/check_spec_docs.py` and its saved output
+    `check_spec_docs.out.txt`: checks of the documents' text, one group per finding and
+    per item of each run; the count is in NOTES.md. The approval run added the groups
+    APPROVAL7, D24, BC36, WORDING7, STATUS7 and NOTES7 and changed the checks that
+    pinned "not yet" (NOTES.md lists each). MARKS checks that every block a run changed
+    carries that run's mark. SELF checks the script itself: no check may pass without
+    reading a file as it is today.
+    `check_spec_docs.numbers.txt` to `check_spec_docs.numbers7.txt` list every number
+    that a test lost or gained since the docs run, since the text that review 2 read,
+    and since the end of each fix run.
+  - `docs/phases/phase-01/DECISIONS-FOR-ANDREW.md`: D-009 to D-023 in plain language, as
+    fix run 6 left it, with one line that all were answered with yes on 2026-12-05. A
+    summary; `docs/DECISIONS.md` is right where the two differ.
+  - `docs/phases/phase-01/P01-brief.patch`: the brief wording for BC-01 to BC-04 and
+    BC-36, all accepted. **Not applied.**
+  - `docs/phases/phase-01/P01-fresh-context-REVIEW.md`: the review of the first text.
+    `P01-fresh-context-REVIEW-2.md`: the first fix run (FAIL).
+    `P01-fresh-context-REVIEW-3.md`: fix runs 2 to 4 (FAIL).
+    `P01-fresh-context-REVIEW-4.md`: fix runs 2 to 5 (FAIL).
+    `P01-fresh-context-REVIEW-5.md`: fix run 6 (PASS with known limits).
+- **Results you should know before reading the specs:**
+  1. The rotation method Phase 0 named as the leading option (the implicit gyroscopic step)
+     lost 30% of the rotation energy in 10 s at 60 Hz in a model. The specs use a
+     different rule (D-011, approved with caution). The first fix run found that the
+     first text of that rule was wrong for bodies whose principal axes are tilted, and
+     corrected it.
+  2. Soft contacts rest a few millimetres deep under load, by a formula (MATH.md 8.3).
+     Joints sag by the same formula. The 15-box limit of 10 mm, the kill test's 5 mm and
+     the 100:1 chain (14.9 mm against 20 mm) leave little room. This engine may fail them
+     at first. That would be reported.
+  3. Kill test KT-3 parts B and C, as first written, could not be passed by any correct
+     engine (review R1). The grabbers now hold the cube at fixed "carry anchors". D-002's
+     pass rule and its numbers are unchanged. The kill tests have no varied runs, and
+     their numbers and rules were fixed before any engine result exists (D-015).
+  4. The first fix run redesigned continuous collision (D-017) and changed friction to
+     one 2x2 solve per contact point (D-018). D-017 has a cost that is not measured: at
+     60 Hz almost every body moving faster than 1.2 m/s is swept.
+  5. The friction rule at the limit was changed twice after reviews. Review 2 showed
+     that D-018's first rule was wrong (a correct box failed AT-08-04 in 53 of 63 runs);
+     review 3 showed that the three-branch rule that followed fails judged stay cases of
+     AT-08-03. By your decision of 2026-12-04 (D-022) the rule is the exact Coulomb law
+     for one contact point, by five Newton steps from a fixed start, with no exit that
+     depends on the data. AT-08-04 passes all 63 modelled runs. A point at the limit
+     costs 166 arithmetic operations per pass; that is counted and not timed.
+  6. A swept ball reports an impact speed above the ideal fall's (review 2, N2). Your
+     preferred fix (report the closing speed at the moment of the hit) was not taken: it
+     needs new state in the snapshot and the hash. AT-13-07 has a derived upper bound
+     instead, `v + (1 - 1/(2 n_sub)) g h_tick`, and an equality that pins the reported
+     speed. You approved that choice on 2026-12-05 (D-019).
+  7. **Four tests are expected to fail, in part or whole, with the engine as
+     specified** (models and statics only). Two are PROVISIONAL and two are known
+     limits:
+     - AT-10-08 (O-4): a box, a capsule and a hull pushed by a fast kinematic plate
+       leave faster than the plate. The upper speed bound is PROVISIONAL for those
+       shapes (D-021).
+     - AT-08-03 (O-1): it passes at 120 Hz in the model; at 60 Hz 5 of 950 stay cases
+       fail, all of them very tall boxes on shallow slopes near the end of the stay
+       range. That group is PROVISIONAL at 60 Hz (D-023), and the corner cases are
+       PROVISIONAL by D-021. In the model nothing that fails is judged any more; an
+       engine may still fail a judged case just outside the group.
+     - AT-09-01 (O-5): the stack of 15 cubes falls over. Judged as written; a **known
+       limit for Phase 9** (D-023, point 3).
+     - KT-2's run with 20 cubes, and with it AT-14-04: expected to fail at the settle
+       check, by tipping. Judged as written; a **known limit for Phase 9** (D-023,
+       point 1 c). The run with 10 cubes settles in the model.
+     No limit, range or number of the four tests was changed for this, except KT-2's
+     settle reference, which you ordered.
+  8. Friction has one flag of state per contact point (`MATH.md` 9.3, fix run 3). It is
+     in the manifold record, both snapshot kinds and the hash.
+- **Decisions.** Every entry of `docs/DECISIONS.md`, D-001 to D-024, has "Approved by
+  user: yes" with a date. D-001 to D-008: 2026-12-01 and 2026-12-02. D-019 and D-020:
+  your points on 2026-12-03. D-021, D-022 and D-023: your points on 2026-12-04. D-009
+  to D-018, the choices the runs made inside D-019 to D-023, and D-024: 2026-12-05,
+  recorded in the approval run. D-017 and D-018 are design changes; your yes is the one
+  CLAUDE.md rule 13 asks for. The headings of D-009 to D-018 still say "(proposed)":
+  they are the record of the day each was written, and the approval line under each
+  entry is what counts (the file's first lines say so).
+- **Locked files: none was touched,** in any Phase 1 run. Changes that wait for you to
+  make by hand:
+  - `docs/BRIEF.md`: apply `docs/phases/phase-01/P01-brief.patch` (all four blocks are
+    accepted now; its first lines say how), then lock again. The lock code changes.
+  - `CLAUDE.md` line 4 still says "The user must be able to explain every part of it."
+    (BC-37, proposed, no patch). Until you change it, CLAUDE.md and D-008 disagree, and
+    Claude Code follows D-008.
+- The Phase 0 patch (`docs/phases/phase-00/P00-locked-files.patch`) is **applied and
+  locked** (commit ae58d3d). Its header says so. The lint list in the locked file has
+  66 entries.
+- Still open in `docs/research/BRIEF_CHANGES.md`: BC-05 to BC-31, BC-33 (on hold) and
+  BC-34; BC-37 is proposed. BC-36 is accepted (2026-12-05) and not applied. Two of the
+  open items are decided in substance by decisions you approved on 2026-12-05, and the
+  brief's own text has no change for them: BC-25 (D-010 takes the option the brief
+  allows and Phase 0 did not suggest) and BC-17 (D-013 takes the split it proposes).
+  Whether the brief should say so is a question in NOTES.md.
+- Evidence that is not in the project: the first Phase 0 run's saved page copies and its
+  reviewer's full report are in Windows temp folders (paths in
+  `docs/phases/phase-00/P00-run-03-REVIEW.md`). The throwaway clones used to check
+  `P01-brief.patch` are in a temp folder too; the scripts that made them are in
+  `docs/phases/phase-01/logs/`, which git ignores. Copy what you want to keep.
+
+## The record of the fix runs, in short
+
+Every number is from a Python model or from statics, not an engine.
+
+- **Fix run 6** (D-023; its report: `git show 9d989b1:docs/phases/phase-01/NOTES.md`;
+  read by review 5):
+  - **KT-2's settle check measures each cube from its settled pose:** the cube's centre
+    at the end of tick 60 of the settle, the same tick for every engine; at the end of
+    the settle the centre must be within 0.05 m of it. The 0.05 m, the stack heights (10
+    and 20) and every other number and rule of KT-2 and KT-3 are unchanged. The static
+    sink that is no longer counted: 47.6 mm for 10 cubes and 150.4 mm for 20 with
+    contacts at 30 Hz, 26.9 mm and 67.6 mm at 60 Hz. The change was made before any
+    outside engine has been run.
+  - **O-1 counted as `MATH.md` 8.4 writes the contact depth:** of the 950 stay cases of
+    AT-08-03, 0 of 950 fail at 120 Hz and 5 of 950 at 60 Hz (fix run 5 counted 11 of
+    950: its model read a box corner's depth with the rotation of the tick start). The
+    group you described is PROVISIONAL at 60 Hz ticks. With the same reading AT-08-04's
+    63 modelled runs still all pass (0.43 of the tolerance and 0.125 of the drift
+    limit).
+  - **O-5 became a known limit for Phase 9.** Nothing was changed for it.
+  - **Review 4's minor findings.** m2: "condition number at most 7" holds for a contact
+    point on or inside the box. m3: the error table of `MATH.md` 9.1 gives the largest
+    of each sample. m4: "at most 15 mm with no row acting" holds for a swept body only.
+    m5: every check of sections A to D and G to Q of the model script was judged on its
+    code; 12 that could not fail are real now, 12 partly vacuous are fixed and 1 is
+    removed. One wrong digit in `MATH.md` 8.4 was corrected (7.0 mm to 6.9 mm).
+  - **The model script has a flag, `--full`.** Without it the script leaves out 39
+    checks in 5 blocks (in sections R, T and U) and prints each block as NOT RUN.
+- **Fix run 5** (D-022; its report: `git show c9349ca:docs/phases/phase-01/NOTES.md`):
+  the friction rule at the limit became the exact Coulomb law for one contact point
+  (`MATH.md` 9.1, D-018). Review 3's M1 and M2 were reproduced first. The stack case you
+  ordered found O-5.
+- **Fix run 4** (D-021; its report: `git show 34a57de:docs/phases/phase-01/NOTES.md`):
+  AT-10-08's upper speed bound became PROVISIONAL for a box, a capsule and a hull; the
+  corner cases of AT-08-03's stay range became PROVISIONAL; AT-08-01 got its near-side
+  term; `ACCEPTANCE.md` section 1 got the table of PROVISIONAL items; the plain-language
+  page was written.
+- **Fix run 3** (D-020; its report: `git show 8453f1b:docs/phases/phase-01/NOTES.md`):
+  AT-08-01's distance got its tick term on the far side; AT-08-03 states its start and a
+  settling time; `MATH.md` 9.3 needs two tick starts above the speed, which adds one
+  flag per contact point to the state; AT-10-08 says the pushed body is square on to the
+  plate, and in a model a box, a capsule and a hull leave faster than the plate in 306
+  of 900 cases (O-4).
diff --git a/docs/benchmarks/BENCHMARKS.md b/docs/benchmarks/BENCHMARKS.md
new file mode 100644
index 0000000..bc139cd
--- /dev/null
+++ b/docs/benchmarks/BENCHMARKS.md
@@ -0,0 +1,91 @@
+# Benchmark plan
+
+Phase 1, written 2026-12-02. **This is a plan. It contains no results.** No engine code
+exists and Rust is not installed on this PC. Every result cell below says NOT RUN. A
+number appears in this file only together with the command that produced it and a link to
+its raw output.
+
+## 1. Rules for every benchmark
+
+1. **Same engine code** as the tests, the sandbox and the Unity package. Release build.
+   No benchmark-only switches (CLAUDE.md rule 8).
+2. **Recorded with every result:** CPU, memory, operating system, Rust version, build
+   profile and flags, thread count, commit, determinism version, the exact command, and
+   the path of the raw output under `docs/benchmarks/raw/`.
+3. **Awake bodies are reported with every timing.** A scene that has fallen asleep looks
+   fast and proves nothing (RESEARCH.md section 9). Timed scenes run with sleeping
+   disabled unless the row says otherwise, and the awake count is printed per sample.
+4. **What is reported:** median and 99th percentile step time over at least 1,000 ticks
+   after 100 warm-up ticks, the worst single tick, and the count of ticks over 16.7 ms.
+   Never a mean alone.
+5. **A step that was refused** for capacity is counted and shown, not left out.
+6. **Timings do not repeat exactly.** Each is the median of 5 runs, and the spread is
+   shown.
+7. **Other engines** are measured only in `tools/comparison`, on the same scene
+   definition, same machine, with their version and settings stated. Agreement or a
+   faster number is evidence, not proof (BRIEF section 11). Their published numbers are
+   never mixed with ours in one table.
+8. **Profile before optimising** (G15.1). Each optimisation has before and after numbers
+   and unchanged hashes (G15.2).
+
+Machine for all rows unless stated: yours (D-003: Ryzen 5 5600X, Windows 11).
+Tool [PROPOSED]: `criterion` for micro-benchmarks; `tools/bench` (a plain runner that
+writes CSV) for whole scenes.
+
+## 2. Scenes and measurements
+
+| ID | Scene | What is measured | First run in | Result |
+|---|---|---|---|---|
+| B1 | 1,000 mixed bodies kept awake: a pile in a slowly tilting container, sleeping disabled | step time (median, p99, worst), per-stage breakdown, manifolds | phase 9; again phase 15 | NOT RUN |
+| B2 | 5,000-body pile settling (AT-09-04 scene) | step time while awake, step time asleep, memory in use, peak manifolds | phase 9 | NOT RUN |
+| B3 | 200 awake bodies: a co-op room (stack, ragdoll, carried box, rope) | step time | phase 9; phase 14 | NOT RUN |
+| B4 | Re-simulation: restore, then 5, 10 and 25 ticks, at 100, 200, 500 and 1,000 awake bodies | total time per rollback; share spent on save and restore | phase 14 (G14.6) | NOT RUN |
+| B5 | Snapshots at the same four body counts | save time, restore time and size in bytes, for the in-process snapshot and the portable image separately | phase 3 (first), phase 14 | NOT RUN |
+| B6 | State hash at the same counts | time per hash | phase 3 | NOT RUN |
+| B7 | Broad-phase alone: 10,000 moving boxes, sizes 0.1 to 10 m | time to produce the sorted pair list; pairs | phase 4 | NOT RUN |
+| B8 | Narrow-phase per pair kind, random poses | time per pair for each of the 10 pairs and for mesh triangles | phase 6, phase 7 | NOT RUN |
+| B9 | Solver prototypes on scene B1 (`MATH.md` 8.7, scene 9) | median step time per candidate (this sets the equal-cost budget). Added in fix run 6 (gate item G1.8; unreviewed (fix run 6)): also the share of the step spent in the friction rule at the limit (`MATH.md` 9.1: five Newton steps, 166 operations per pass, counted by the check script and never timed) | phase 8 (G8.1) | NOT RUN |
+| B10 | Continuous collision: 100 fast bodies in a room | sweep time per tick; sweeps; iteration-limit hits | phase 10 | NOT RUN |
+| B11 | The C interface: copy 5,000 body states; set 1,000 states | time per call; managed allocation per frame in Unity | phase 11 (G11.4) | NOT RUN |
+| B12 | Loading a portable image, with validation | time against size; time for rejected images | phase 14 | NOT RUN |
+| B13 | Thread scaling on B1 and B2 with 1, 2, 4, 6 and 12 threads | step time; hashes equal across counts | phase 15 | NOT RUN |
+| B14 | B1, B2 and B3 on Rapier and, if a C toolchain is available, Box3D or Jolt | the same measurements, their settings stated | when `tools/comparison` exists (phase 2 on) | NOT RUN |
+| B15 | Kill tests KT-2 and KT-3 (`ACCEPTANCE.md` 2) | not a timing: pass or fail with the listed values. Added in fix run 6 (the user's decision of 2026-12-04, D-023, point 1 c; unreviewed (fix run 6)): the G2.7 report states this engine's expected result next to each outside engine's result. For KT-2 with 20 cubes that expected result is a FAIL by tipping (`ACCEPTANCE.md` section 2, KT-2); it comes from models and statics and is not a measurement | phase 2 (G2.7) | NOT RUN |
+
+## 3. Goals to report as met or missed (G15.4)
+
+These are goals from BRIEF section 8 and BRIEF_CHANGES.md. None is a claim.
+
+| Goal | Source | Status |
+|---|---|---|
+| 1,000 awake bodies within 8 ms per 60 Hz tick on your machine (scene B1) | BRIEF section 8 [PROPOSED] | NOT RUN |
+| 5,000-body pile settles; step time awake and asleep and memory reported (B2) | BRIEF section 8, G9.4 | NOT RUN |
+| Rollback goal: 200 awake bodies in 0.5 ms per tick (B3) | BC-02 [PROPOSED placeholder; replaced by the phase 8 prototype numbers]. In `P01-brief.patch`, not yet in the brief | NOT RUN |
+| No heap allocation in `World::step()` | BRIEF section 8, E6 | NOT RUN (it is a test, AT-03-10, not a timing) |
+
+Reminder of the arithmetic (RESEARCH.md section 11, not a measurement): a rollback of `k`
+ticks costs at least `(k + 1)` steps. An engine that only just meets 8 ms can roll back
+at most one tick inside a 16.7 ms frame (2 x 8 = 16 ms, before the cost of save and
+restore) and not two (24 ms). That is why B3 and B4 exist next to B1. (The first text said
+it could not roll back at all, against BRIEF_CHANGES.md BC-02; corrected in the fix run
+for review finding R21.)
+
+## 4. What these benchmarks will not show
+
+- That the engine is "fast". Only how it does on these scenes on one machine.
+- Anything about networks. B4 and B5 are costs on one machine; the netlab (G14.5) measures
+  corrections.
+- Anything about drawing. Draw calls and frame time belong to the viewer (phases 4, 17).
+
+## 5. Layout arithmetic that is not a benchmark
+
+`docs/spec/check_spec_math.py`, section N, adds up the field lists of `NETCODE.md`
+section 3: 156 bytes per body, 128 per shape, 264 per four-point manifold (248 before the
+fix run, when the stored tangent impulse grew from two numbers to three). It is a sum of
+field sizes I wrote down, with an assumed three manifolds per body for the totals. B2 and B5 replace it with measurements.
+
+## 6. Under Path B (build on Box3D or Rapier)
+
+All rows stay, and they would measure the chosen engine plus this project's layer. B8, B9
+and B13 lose their purpose (no narrow-phase, solver or threading of our own to tune). B14
+becomes the main table.
diff --git a/docs/research/BRIEF_CHANGES.md b/docs/research/BRIEF_CHANGES.md
index 834d08d..168db1c 100644
--- a/docs/research/BRIEF_CHANGES.md
+++ b/docs/research/BRIEF_CHANGES.md
@@ -1,27 +1,35 @@
 # Proposed changes to BRIEF.md and ROADMAP.md
 
-Phase 0, 2026-12-01. Both files are locked. Nothing here has been applied. Each item says what is
-wrong or missing, the evidence, and the exact change I propose. You decide.
-
-**Status after the user's decisions of 2026-12-02** (recorded in `docs/DECISIONS.md`, D-004 and
-D-005):
-- BC-01 to BC-04: **accepted.** Not applied: BRIEF.md is locked. Their exact wording for the
-  brief is not written yet. Section 9 says what is missing for each. The wording goes in a
-  second patch at the start of Phase 1 (the user, 2026-12-02).
-- BC-32: **accepted**, placed inside Phase 2 as G2.7. Not applied: ROADMAP.md is locked. The
-  exact change is in `docs/phases/phase-00/P00-locked-files.patch`.
+Phase 0, 2026-12-01. Both files are locked. Each item says what is wrong or missing, the
+evidence, and the exact change I propose. You decide. When this file was written, none of it
+was in the locked files. The list below says what is in them now.
+
+**Status on 2026-12-02, after Phase 0 was approved** (updated in the Phase 1 docs run;
+decisions are in `docs/DECISIONS.md`, D-004, D-005 and D-008; the line on BC-36 was
+updated in the Phase 1 approval run of 2026-12-05):
+- BC-01 to BC-04: **accepted.** BRIEF.md is locked and still has the old text. Their exact
+  wording for the brief is written: `docs/phases/phase-01/P01-brief.patch`, for the user to
+  apply by hand. Section 9 says what had to be settled for each.
+- BC-32: **accepted, applied and locked.** It is gate item G2.7 in Phase 2. The user applied
+  `docs/phases/phase-00/P00-locked-files.patch` on 2026-12-02 (commit ae58d3d).
 - BC-33: **on hold** by the user until the BC-32 results and the first developer answers are
   in. Read the note under BC-33 first: the lab is no longer "the one differentiator that
   survives".
 - BC-34: **not decided.** The user will post the five questions.
-- BC-35 (section 8): **accepted**, with 66 entries. The 8 entries for `gamma`, `ln_gamma`,
-  `erf` and `erfc` are deferred to Phase 2, when the pinned toolchain exists. Not applied: the
-  file is locked. The exact change is in the same patch file, for the user to apply.
-- BC-36 (new, section 9): the brief still calls the project a resume project, and the user's
-  priorities say that is not a goal. **Proposed.** On 2026-12-02 the user sent its wording to
-  the same second patch as BC-01 to BC-04 and confirmed that "I must be able to explain every
-  part" stays a requirement. Not applied.
-- BC-05 to BC-31: not decided.
+- BC-35 (section 8): **accepted, applied and locked**, with 66 entries (33 for each float
+  type), by the same patch. The 8 entries for `gamma`, `ln_gamma`, `erf` and `erfc` are
+  deferred to Phase 2, when the pinned toolchain exists.
+- BC-36 (section 9): the brief still has "[REQ] It is a resume project. I must be able to
+  explain how every part works." The user's priorities say the resume is not a goal (D-006),
+  and on 2026-12-02 the user dropped the "explain" requirement too (D-008). **Accepted by
+  the user on 2026-12-05** (recorded in the approval run; `docs/DECISIONS.md`, D-005):
+  remove the whole line and add a line of priorities. BRIEF.md is locked and still has the
+  old line. The exact wording is block 1 of `docs/phases/phase-01/P01-brief.patch`, for
+  the user to apply by hand together with BC-01 to BC-04.
+- BC-37 (new, section 9): `CLAUDE.md` line 4 still states the "explain" requirement.
+  **Proposed.** No patch written.
+- BC-05 to BC-31: not decided. Phase 1 writes its specifications as if the brief were
+  unchanged on these points, and says so where one of them matters.
 - Wording corrected in the fix run of 2026-12-01: BC-01, BC-02, BC-07 and item 1 of section 6.
 
 Evidence files: `PROBLEMS.md`, `COMPARISON.md`, `RESEARCH.md` in this folder. "R" plus a number
@@ -230,6 +238,10 @@ No formula in section 9 is wrong. Five are incomplete as test definitions.
 - Proposed default for Phase 1 to confirm (R9): creation past a limit is refused with an error;
   contacts past a limit are dropped in a fixed, documented order, the step completes, and the
   status reports how many and the capacity needed; buffers may grow only between steps.
+- **Phase 1 did not confirm this (2026-12-02).** `docs/spec/ARCHITECTURE.md` section 8
+  proposes the other option BRIEF 8.1 allows: a full pair or contact buffer refuses the step
+  with the state unchanged, and nothing is ever dropped. The reasons are there and in
+  DECISIONS.md D-010. It waits for the user's decision.
 
 ### BC-26. ROADMAP: compare against other engines as each feature lands
 - Today `tools/comparison` first matters in phase 14. Each differentiator in D-002 is disproved
@@ -301,13 +313,14 @@ Sections 6 (fixed timestep, determinism warnings), 8.1 (simulation and drawing a
 
 ## 8. Accepted change to a locked config file
 
-### BC-35. `tools/gate/core-clippy.toml`: the exact text (accepted, not applied)
+### BC-35. `tools/gate/core-clippy.toml`: the exact text (accepted; applied and locked on 2026-12-02)
 - The user accepted the extended ban list on 2026-12-01 (DECISIONS.md D-004). The file is
-  locked, so Claude Code did not edit it. To apply: use the patch file
-  `docs/phases/phase-00/P00-locked-files.patch` (its first lines say how), then lock again and
-  write down the new lock code. (The first version of this item said "or unlock it for one
-  run". That does not work for this file: the guard blocks Claude Code's file tools on
-  everything under `tools/gate/`, whether or not the file is in the lock.)
+  locked, so Claude Code did not edit it. The user applied the patch file
+  `docs/phases/phase-00/P00-locked-files.patch` by hand on 2026-12-02 (commit ae58d3d) and
+  locked again. The locked file's hash is `45cc81a4...`, the value the patch predicted.
+  (The first version of this item said "or unlock it for one run". That does not work for
+  this file: the guard blocks Claude Code's file tools on everything under `tools/gate/`,
+  whether or not the file is in the lock.)
 - Decided by the user on 2026-12-02, in two steps:
   1. "The allow-invalid fields stay out until Phase 2." Claude Code read this as "keep every
      entry and drop only the field", wrote a text with 74 entries (commit 0f30684) and asked
@@ -436,12 +449,14 @@ all of BRIEF.md; COMPARISON.md (cited by BC-01 and BC-03); RESEARCH.md section 1
 BC-02); DECISIONS.md D-001 (cited by BC-04). The web sources behind those documents were not
 opened again that day.
 
-None of the four is applied, and no patch was written for them: the user asked for a patch for
-BC-35 and G2.7. Before they can be applied, each needs exact wording for the brief.
+In Phase 0 no patch was written for these four: the user asked then for a patch for BC-35 and
+G2.7 only. Each needed exact wording for the brief first.
 
 **Decided by the user on 2026-12-02:** the brief wording for BC-01 to BC-04 and BC-36 goes in a
-second patch at the start of Phase 1. The table below is the list of what that patch still has
-to settle.
+second patch at the start of Phase 1. **That patch is written:**
+`docs/phases/phase-01/P01-brief.patch`. Its first lines give the old and the new text of every
+item and say how each point in the table below was settled. BRIEF.md itself is unchanged
+until the user applies the patch.
 
 | Item | Exact brief text exists? | What reading it in full turned up |
 |---|---|---|
@@ -450,21 +465,46 @@ to settle.
 | BC-03 | No: a list of eight things, without bullet text or links | Two phrases are looser than the corrected facts in COMPARISON.md. "box3d-unity is at 0.8.4": the newest tag is v0.8.4, its README says 0.8.x, and it has no releases. "Havok for Unity is being withdrawn": it is dropped from Unity's plans from 6.3 on, it is a package for ECS projects, and the Havok backend for GameObject projects is off the roadmap. The brief text should take its wording and links from COMPARISON.md sections 2 and 4 |
 | BC-04 | No: it points to DECISIONS.md D-001, point 2 of "What changes if you accept" | That position sentence was accepted with D-001. Path A or Path B is decided after the BC-32 results (D-001), so this part of the brief may change again then |
 
-### BC-36. Section 1: the resume goal and the order of priorities (new; proposed, not applied)
+### BC-36. Section 1: the resume goal, the "explain" requirement and the order of priorities (accepted on 2026-12-05; not applied yet)
+- **Accepted by the user on 2026-12-05** ("BC-36 accepted"; recorded in the Phase 1
+  approval run; `docs/DECISIONS.md`, D-005). What is accepted is the change below, word
+  for word: it is block 1 of `docs/phases/phase-01/P01-brief.patch`. The alternative at
+  the end of this item was not taken. BRIEF.md is locked, so the user applies the patch
+  and locks again. The lines below are as they were written while the item was a
+  proposal.
 - What is wrong: section 1 of the brief has "[REQ] It is a resume project. I must be able to
-  explain how every part works." On 2026-12-02 the user set priorities (DECISIONS.md D-006):
-  developer adoption first, written from scratch second, and "my resume is not a goal".
-- Why this is a proposal: the user asked for the priorities to be recorded in DECISIONS.md and
-  STATUS.md. The brief was not named, and it is locked.
-- Change, exact text. Replace that line with:
-  `- [REQ] I must be able to explain how every part works.`
-  And add one line directly under the heading `## 1. Goals`, followed by an empty line:
+  explain how every part works." Both halves are out of date:
+  - On 2026-12-02 the user set priorities (DECISIONS.md D-006): developer adoption first,
+    written from scratch second, and "my resume is not a goal".
+  - Later that day the user dropped the "explain" requirement (DECISIONS.md D-008): "Reviews,
+    not me, carry that job."
+- Why this is a proposal: the user asked for these decisions to be recorded in DECISIONS.md.
+  The brief was not named, and it is locked. The user said to mark this item "proposed"
+  until deciding.
+- Change, exact text (rewritten in the Phase 1 run of 2026-12-02 to fit D-008). Remove the
+  line
+  `- [REQ] It is a resume project. I must be able to explain how every part works.`
+  and add one line directly under the heading `## 1. Goals`, followed by an empty line:
   `Priorities when goals compete (DECISIONS.md D-006): first, developer adoption (usable and fully functional for big indie co-op games, Unity first); second, written from scratch.`
-- Why the second half of the old line stays: CLAUDE.md states it on its own ("The user must be
-  able to explain every part of it"), and the user confirmed it on 2026-12-02: "The
-  requirement that I can explain every part stays."
-- Where it goes: into the second patch at the start of Phase 1, with BC-01 to BC-04 (the user,
-  2026-12-02). The user did not say "accepted" for this item in so many words. The patch is
-  where the user sees the exact text and approves it or not.
-- `docs/CHAT_HANDOFF.md` had the same clause ("It is also a resume project, so ..."). That file
-  is not locked. It was changed on 2026-12-02.
+- The version of this item written in Phase 0 kept the second half of the old line, as
+  "[REQ] I must be able to explain how every part works", because the user had confirmed it
+  that day. D-008 withdrew that.
+- An alternative the user may prefer to plain removal. It is not in the patch, because the
+  user has not stated it as a requirement: replace the line with
+  `- [REQ] Every part is documented well enough for an independent review to check it.`
+- Where it is: `docs/phases/phase-01/P01-brief.patch`, as its own block of the diff, so it
+  can be left out. The patch's first lines say how.
+- `docs/CHAT_HANDOFF.md` had the same clauses. That file is not locked. "It is also a resume
+  project, so ..." was removed on 2026-12-02 in Phase 0, and "I must be able to explain every
+  part" on 2026-12-02 in the Phase 1 run.
+
+### BC-37. `CLAUDE.md` line 4: the "explain" requirement (new; proposed, no patch)
+- What is wrong: `CLAUDE.md` says, under its title: "The user must be able to explain every
+  part of it." The user dropped that requirement on 2026-12-02 (DECISIONS.md D-008).
+  CLAUDE.md is locked, and Claude Code reads it at the start of every session.
+- Change, exact text. Remove that sentence, so that the paragraph under the title reads:
+  `A from-scratch 3D rigid-body engine for developers of co-op games (Unity first, Unreal later).`
+- Not in any patch: the user asked for a patch against `docs/BRIEF.md` only. If the user
+  accepts this, it is a one-line edit by hand, followed by a new lock.
+- Until then: CLAUDE.md and D-008 disagree on this sentence. Claude Code follows D-008, the
+  later statement, and does nothing that the sentence alone would require.
diff --git a/docs/research/RESEARCH.md b/docs/research/RESEARCH.md
index 85fff81..f16ac2d 100644
--- a/docs/research/RESEARCH.md
+++ b/docs/research/RESEARCH.md
@@ -443,6 +443,9 @@ differently, and one different digit grows into a different pile.
 the other 21, including `hypot`, `cbrt`, `to_radians`, `to_degrees`, `tanh`, `log2` and `exp2`.
 It also allows `min`, `max` and `clamp`, which need a wrapper with a fixed rule for zeros.
 The file is locked; the proposed change is recorded in `docs/phases/phase-00/NOTES.md`.
+(Note added on 2026-12-02: this paragraph describes the file as it was on 2026-12-01. The
+user has since applied the extended list: 66 entries, 33 for each float type, with four
+names deferred to Phase 2. See `docs/DECISIONS.md` D-004.)
 
 **WebAssembly** ([Wasm numerics], VERIFIED): arithmetic follows the same standard, but when a
 result is NaN its sign and payload may differ between engines. The spec has a "deterministic
diff --git a/docs/spec/ACCEPTANCE.md b/docs/spec/ACCEPTANCE.md
new file mode 100644
index 0000000..9b9400f
--- /dev/null
+++ b/docs/spec/ACCEPTANCE.md
@@ -0,0 +1,3027 @@
+# Acceptance tests
+
+Phase 1, written 2026-12-02. **Status: proposed. Nothing here is final until you lock this file.**
+A fix run on the same day changed this file for the 22 findings of
+`docs/phases/phase-01/P01-fresh-context-REVIEW.md`. The table in
+`docs/phases/phase-01/NOTES.md` says what was done for each. **Nobody has reviewed the text
+changed in the fix run**, and the fix run did not lock this file. Read section 2 (the kill
+tests), decision D-015 and section 10 before you lock it. When to lock is your decision.
+After the lock, a change to a test, range or tolerance needs your approval (BRIEF section 10).
+
+**Fix run 2 (2026-12-03)** changed this file again, for the 11 findings (N1 to N11) of
+`docs/phases/phase-01/P01-fresh-context-REVIEW-2.md`. Every such change is marked
+"fix run 2" where it stands, and **nobody has reviewed it** ("unreviewed (fix run 2)").
+Fix run 2 did not lock this file. It also found three open points that no review named
+and that are not fixed: section 10, items 13, 14 and 17.
+
+**Fix run 4 (2026-12-04)** changed this file on the user's decisions of that day (D-021),
+after fix run 3 (2026-12-03) had changed AT-08-01, AT-08-03, AT-10-08 and section 10 on
+the decisions of D-020. Every change of fix run 4 is marked "unreviewed (fix run 4)"
+where it stands, or stands under a heading that is, and **nobody has reviewed it**. Fix
+run 4 did not lock this file. What it changed: AT-08-01's distance has a second derived
+term, on the near side. **Two things are marked PROVISIONAL and are not judged until
+Phase 8 has settled them:** the upper speed bound of AT-10-08 for a box, a capsule and a
+hull, and the stay cases at the corner of AT-08-03's stay range. Section 1 ends with
+what PROVISIONAL means and a table of every such item. A gate counts them neither as
+failures nor as passes.
+
+**Fix run 5 (2026-12-04)** changed this file on the user's decisions of that day (D-022),
+after a third fresh-context review (`docs/phases/phase-01/P01-fresh-context-REVIEW-3.md`:
+FAIL, findings M1, M2 and m1 to m5). Every change of fix run 5 is marked "unreviewed
+(fix run 5)" where it stands, and **nobody has reviewed it**. Fix run 5 did not lock this
+file. What it changed: the friction rule at the limit in `MATH.md` 9.1 was replaced on
+the user's order, and AT-08-03, AT-08-04 and AT-08-10 now name the new rule; AT-08-03's
+stay range reads `tan(theta) <= 0.9 mu_s`, so that its corner value is inside it; the
+list of differences from D-002 has a twentieth item. **No limit was widened and no case
+was taken out of a range.** The user had ordered a dense sweep of AT-08-03's stay range
+and made the removal of the corner's PROVISIONAL mark depend on 0 failures. The sweep
+shows 11 of 950 at 60 Hz and 0 of 950 at 120 Hz in the model (section 10, item 13). So
+both PROVISIONAL items stand as the user set them, and nothing was added to them. Two
+things in section 10 are for the user to decide: item 13 (O-1, with the sweep's numbers)
+and item 20 (O-5, new: the 15-box stack of AT-09-01 does not rest in a model).
+
+**Fix run 6 (2026-12-04 and 2026-12-05)** changed this file on the user's decisions of
+2026-12-04 (D-023), after a fourth fresh-context review (`docs/phases/phase-01/P01-fresh-context-REVIEW-4.md`:
+FAIL, findings M1 and m1 to m5). Every change of fix run 6 is marked "unreviewed (fix run
+6)" where it stands, and **nobody has reviewed it**. Fix run 6 did not lock this file.
+What it changed: (1) **KT-2's settle check measures each cube from its settled pose, its
+centre at the end of tick 60 of the settle, and no longer from its start pose.** The 0.05
+m limit and every other number of KT-2 and KT-3 are as they were. This is the one limit
+the user allowed to be widened. It was changed before any engine, this one or another,
+had been run on the scene (section 2; Diff-21). (2) **Three known limits are written
+down, and nothing was changed for them:** this engine as `MATH.md` specifies it is
+expected to FAIL KT-2 with 20 cubes by tipping, and so AT-14-04, which runs KT-2; and
+it is expected to fail AT-09-01, the stack of 15 (O-5). All are for Phase 9. (3) **A third
+PROVISIONAL item:** AT-08-03's stay cases in one group, at 60 Hz ticks only (section 1,
+the table's third row; O-1). The model, read as `MATH.md` 8.4 writes the contact depth,
+has 5 of 950 stay cases failing at 60 Hz, all in that group, and 0 of 950 at 120 Hz.
+Nothing else became PROVISIONAL. (4) Section 10 has the corrections of review 4's minor
+findings where they touch this file (item 15). (5) AT-08-04's notes give two numbers of
+its 63 modelled runs as the check script counts them now (the same finding m1); its
+limits are as they were. **No other limit was widened, and no case was taken out of a
+range.**
+
+**Approval run (2026-12-05).** The user approved D-009 to D-018 and every choice the
+runs had made inside D-019 to D-023: tick 60 for KT-2's settled pose and the three
+readings of AT-08-03's group among them. The user also decided how gate item G1.8 is
+met (D-024). `docs/DECISIONS.md` has each line. A fifth fresh-context review had read
+fix run 6 (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`: PASS with known
+limits, five minor findings). The approval run changed wording only, for its findings
+n1 to n4: three notes in KT-2's bullet "Settle", a bullet and a note in AT-08-03, and
+one paragraph each at the start of Phase 9, in section 5 and in section 10, item 21.
+**No number, range, limit or rule of any test changed, and no sentence was taken out.**
+Each added piece is marked "unreviewed (approval run)": nobody has reviewed it. The
+approval run did not lock this file. The words "nobody has reviewed it" in the four
+paragraphs above are the record of the day each was written; D-024 has the reviews that
+came after.
+
+No engine code exists. No test in this file has been run on any engine, this one or another.
+Rust is not installed on this PC.
+
+Every number marked [PROPOSED] is a requirement I chose and gave a reason for. None is a
+measurement. Numbers that come out of the check script are from small Python models of the
+formulas in `MATH.md`, in double precision. They show that a tolerance is reachable. They are
+never the expected value of a test: that is always a formula or an independent oracle.
+
+Contents: 1 rules for every test; 2 the two kill tests (G2.7); 3 tests by phase;
+4 gate items that are not automated tests; 5 "Every gate" E1 to E11; 6 tests I found missing;
+7 special casing; 8 the PROBLEMS.md map; 9 under Path B; 10 what I am least sure about.
+
+## 1. Rules for every test
+
+**Format.** Each test has: ID, phase and gate, setup, step, parameter ranges, expected value,
+tolerance and its reason, what wrong or faked implementation it catches, and a negative check.
+Platforms are "all four" (Windows x86_64, Linux x86_64, macOS arm64, wasm32; D-003) unless the
+test says otherwise. Tests that need Unity run on your machine and say so.
+
+**Step.** "Tick" is one call of `World::step()`. Tests run at 60 Hz and 120 Hz ticks (BRIEF
+section 6) unless they list other rates. `h` is the step the integrator really uses: the tick
+divided by the number of substeps. The substep count is the engine default at the time (4 is
+the proposal in `MATH.md` 8.6; the solver is chosen at gate G8.1). A test that depends on `h`
+reads the substep count from the world configuration and puts it in the formula. It never
+assumes one. `h_tick` is the tick itself. A value that the engine reads once per tick (the
+approach speed for a bounce or an impact event, `MATH.md` 9.6 and 13.2) has `h_tick` in its
+tolerance, not `h` (fix run, review finding R6).
+
+**Ranges.** Every analytic test draws its cases from the stated ranges with a seeded generator
+in `acceptance/tests/support/` (the acceptance crate's own generator, not the engine's). Each
+test runs at least 3 fixed seeds and at least 100 cases per seed unless it says otherwise. If
+the environment variable `PHYS_ACCEPT_SEED` is set, each test runs one more seed taken from
+it. The gate review sets it to a value that is in no file. Corner values of every range are
+always included.
+
+**Independent oracles.** They live in `acceptance/tests/support/`, use `f64`, and may not call
+engine code. Four are used by many tests:
+- **Overlap checker.** Reads shapes and poses through the public API. It says whether two
+  shapes overlap and, if they do, gives the depth and the direction of least depth. Two
+  polytopes: a brute-force separating-axis test over every face normal and every edge pair,
+  with nothing pruned. A sphere is a point with a radius and a capsule a segment with a
+  radius. Against a polytope: if the point or the segment is outside it, the depth is the
+  radius minus the distance oracle's distance; if it is inside or cuts in, the depth is the
+  radius plus the least depth over every face normal (for a segment also its direction
+  crossed with every edge). Two spheres or capsules: closed forms. It is slow on purpose.
+  **It gives no distance** (fix run, review finding R17; unreviewed). Its largest
+  separation over those axes is smaller than the distance whenever the closest features
+  are two vertices, or a vertex and an edge. In check script Q, 684 of 1,500 pairs of
+  boxes would fail AT-06-01's tolerance if that value were used as the expected distance.
+- **Distance oracle** (added in the fix run for review finding R17; unreviewed). For two
+  shapes that the overlap checker calls apart: the separation and the two closest points.
+  It uses no separating axis and no support function, so it shares no method with the
+  engine's GJK. A face is a closed flat polygon and an edge a closed segment. Two
+  polytopes: the least of every vertex of one to every face of the other (both ways) and
+  every edge of one to every edge of the other. A sphere or a capsule against a polytope:
+  the centre, or the axis segment to every face (a segment against a polygon is 0 if it
+  crosses it, else the least of its two ends to the polygon and the segment to each
+  side), with the radius taken off at the end. Two spheres or capsules: closed forms. When
+  the closest pair is not unique (parallel faces or edges) the oracle says so, and a test
+  then compares the distance only. Check script Q builds this oracle for boxes and
+  compares it with another method (alternating projections): equal to 1e-15 m on 1,500
+  pairs of boxes and on 1,226 segments against a box.
+  **First touch of a straight cast.** While one convex shape moves along a straight line
+  without turning, its distance to another is a convex function of the time (check script
+  Q: midpoint test on 300 casts). The oracle finds the least distance by golden-section
+  search. If that is 0, bisection between the start and that time gives the first touch.
+  It does not bisect on "do they overlap" over the whole cast, as the first text said: a
+  long cast past a thin shape is apart at both ends.
+- **Brute-force pair finder.** All pairs, exact AABB test.
+- **Reference integrators.** RK4 in `f64` with a small step, for free rotation and pendulums.
+
+**Negative checks.** A test that cannot fail proves nothing. Two kinds are used:
+- **N-oracle** (runs in CI every time): the test's own pass rule is given a deliberately wrong
+  model written in the support folder (for example a rotation update with no gyroscopic term)
+  and must reject it.
+- **N-mutation** (gate review, in a throwaway copy): the named change is made to the engine
+  and the named test must fail. `cargo-mutants` covers the rest (BRIEF section 14). The engine
+  never contains a switch that exists only to make a test fail (CLAUDE.md rule 15).
+
+**Tolerances** are named constants in the test file with the reason next to them
+(`acceptance/README.md`). Two kinds appear below:
+- **Rounding bounds.** `ulp(x)` is the gap between neighbouring `f32` values at size `x`.
+- **Method bounds.** Where the integrator has a known error order, the tolerance is a stated
+  number per step size, and the error must shrink when the step is halved.
+
+**Units.** SI, radians, right-handed, Y up (`MATH.md` 1).
+
+### PROVISIONAL limits and cases (fix run 4; the user's decisions of 2026-12-04, D-021; unreviewed (fix run 4))
+
+A limit, or a set of cases, that is marked PROVISIONAL stays in its test and is not
+final. A later phase, named in the table below, sets it or revisits it. Until that phase
+has settled it:
+
+- The cases are drawn and run like every other case, in every run of the test.
+- What is measured is reported: in the test's output, and under "Known limits" in the
+  NOTES.md of the phase that runs it, with the number of cases outside the limit and the
+  largest value.
+- A result outside a PROVISIONAL limit, or a PROVISIONAL case that fails, is **not a
+  failure** of the test or of a gate. A result inside it is **not a pass** either:
+  nothing may be claimed from it (CLAUDE.md rule 18).
+- Everything else in the same test is judged as written. The mark takes no case out of a
+  range and changes no number.
+- The phase in the last column **must settle** the item: the user decides the final limit
+  or rule, `docs/DECISIONS.md` records it, and the mark is removed from the test and from
+  this table. If that phase's gate is reported while the item is still marked, the report
+  names it as not settled. It does not pass over it.
+- Only the user makes an item PROVISIONAL. A run that marked a failing test PROVISIONAL
+  on its own would be weakening a test (CLAUDE.md rule 6).
+
+PROVISIONAL is not [PROPOSED]. A [PROPOSED] number is one I chose and gave a reason for,
+and it is judged. A test that has a PROVISIONAL item says so in a line of its own,
+"- PROVISIONAL". This table lists every one of them. (Fix run 6, the user's decision
+D-023, point 2; unreviewed (fix run 6): the table has three rows. The third is new.)
+
+| Test, and the gate that runs it | Case | What is not judged until it is settled | Reason | Phase that settles it |
+|---|---|---|---|---|
+| AT-10-08 (G10.4, Phase 10) | The pushed body is a box, a capsule or a hull | The upper speed bound, the plate's speed plus 0.1 m/s. The lower bound and every other rule of the test are judged for these shapes, and both bounds are judged for the sphere | In a model of the scene the solver as `MATH.md` 8.5, 8.6 and 9.6 write it leaves 306 of 900 such bodies above the bound, by up to 2.15 m/s (open point O-4; with the friction rule of fix run 5 the same model gives 306 of 900 and up to 2.20 m/s: unreviewed (fix run 5)). A model is not an engine. The user decided not to change the solver and not to widen the bound on that evidence (D-021, point 1) | **Phase 8.** It sets the bound from the prototypes of gate G8.1 |
+| AT-08-03 (G8.2, Phase 8) | Stay cases at the corner of the stay range: all three of `tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s` and `b / c = 1.5 tan(theta)`, at any slope and base | The stay rule for these cases: less than 1 mm in the settling and less than 1 mm in the 5 s after it. Every other stay case is judged, however near the corner it is, and so are the slide and the tip cases | In a model 10 of 60 such boxes slide away at 60 Hz with friction as `MATH.md` 9.1 to 9.3 write it (33 of 240 on four sets; 8 of 240 at 120 Hz; open point O-1). The user left the corner as a known limit: the range is not narrowed, no rule is changed and option (b) is not written out (D-021, point 2). Fix run 5 (unreviewed (fix run 5)): those counts are for the friction rule of fix runs 2 to 4. On 2026-12-04 the user had the rule at the limit replaced by option (b) (D-022, point 1). With `MATH.md` 9.1 as it is now the model gives 8 of 240 such boxes at 60 Hz (5 slide away) and 0 of 240 at 120 Hz. D-022, point 3, has this row removed only if a dense sweep shows 0 failures; it shows 11 of 950 at 60 Hz, so the row stands as the user wrote it. Fix run 6 (unreviewed (fix run 6)): counted with the contact depth read as `MATH.md` 8.4 writes it (review 4, finding m1), 3 of 240 such boxes fail at 60 Hz (2 slide away) and 0 of 240 at 120 Hz. This row was not changed by D-023; the row below overlaps it | **Phase 8.** It revisits the corner with the prototypes of gate G8.1, before its own gate is reported |
+| AT-08-03 (G8.2, Phase 8) | **At 60 Hz ticks only:** stay cases with all three of: the box's height `c` at least 0.94 of the tallest height the stay range allows for it, `b / (1.5 max(tan(theta), mu_k))` ("within 6% of the tallest allowed"); a slope under 19 degrees; `tan(theta) / mu_s` above 0.86 | The stay rule for these cases in runs at 60 Hz ticks: less than 1 mm in the settling and less than 1 mm in the 5 s after it. The same cases are judged in runs at 120 Hz ticks. Every stay case outside the group is judged at both rates, and so are the slide and the tip cases | Added in fix run 6 (the user's decision of 2026-12-04, D-023, point 2; unreviewed (fix run 6)). In a model, with the contact depth read as `MATH.md` 8.4 writes it, 5 of 950 stay cases fail at 60 Hz and 0 of 950 at 120 Hz (open point O-1). All 5 are in this group; 121 of the 950 modelled cases are in the group, and outside it 0 of 829 fail. 2 of the 5 slide away; 3 move 1.0 to 1.2 mm in the settling and then hold. A model is not an engine. The user marked exactly this group and nothing else (D-023, point 2). No range was narrowed and no limit widened | **Phase 8.** It settles the group with the prototypes of gate G8.1, before its own gate is reported |
+
+## 2. The two kill tests (gate G2.7; D-002 tests 2 and 3)
+
+These are the numbers D-002 left [PROPOSED]. They are fixed here, **before any result exists**.
+
+> **Statement.** On 2026-12-02, when this section was written, no engine had been run on
+> these scenes by me: not this engine (there is none) and no other. `tools/comparison` does
+> not exist yet. The numbers below become final when you lock this file. After that they are
+> not changed in the light of results. If a number turns out to be badly chosen, the result
+> is reported with the number as it stands, and a change is proposed for a later, separately
+> labeled run.
+>
+> **Changed in the fix run of the same day, still before any result exists.** A
+> fresh-context review found faults in this section (findings R1, R2, R8 and R11 of
+> `docs/phases/phase-01/P01-fresh-context-REVIEW.md`). The fixes come from that review and
+> from models of the scenes in the check script (sections O and P), which are Python and
+> not an engine. No engine, this one or another, has been run on these scenes. What
+> changed is marked "fix run" where it stands, and is listed as Diff-8 to Diff-12 below.
+>
+> **Changed in fix run 2 (2026-12-03), still before any result exists.** A second
+> fresh-context review (`docs/phases/phase-01/P01-fresh-context-REVIEW-2.md`, findings N10
+> and N11) found that the list of differences below was not complete, and that the spring
+> settings had no form for engines that take a stiffness. The list now has Diff-13 to
+> Diff-19, and KT-3 has the conversion. **No scene, number or pass rule of KT-2 or KT-3
+> was changed in fix run 2**: Diff-13 to Diff-18 only name what this section already
+> said, and Diff-19 fills a gap with values that follow from the definition of the
+> spring. No engine, this one or another, has been run on these scenes.
+>
+> **Changed in fix run 5 (2026-12-04), still before any result exists
+> (unreviewed (fix run 5)).** A third fresh-context review
+> (`docs/phases/phase-01/P01-fresh-context-REVIEW-3.md`, finding m5) found one more
+> addition to D-002 that the list did not name. The list now has Diff-20. **No scene,
+> number, pass rule or sentence of KT-2 or KT-3 was changed in fix run 5**: Diff-20 names
+> a sentence that has stood in this section since the first fix run.
+>
+> **Changed in fix run 6 (2026-12-04), still before any result exists
+> (unreviewed (fix run 6)).** A fourth fresh-context review
+> (`docs/phases/phase-01/P01-fresh-context-REVIEW-4.md`, finding M1) showed that KT-2's
+> run with 20 cubes could not pass its settle check on an engine with soft contacts, even
+> with a stack that stands still: the check measured each cube from where it started, and
+> the stack's own sink under its weight is larger than the 0.05 m. By the user's decision
+> of that day (D-023, point 1) the settle check now measures each cube from its **settled
+> pose**, its centre at the end of tick 60. **This is the one rule of KT-2 that changed.
+> The 0.05 m is unchanged, the stack heights stay 10 and 20, and no other scene, number,
+> pass rule or sentence of KT-2 or KT-3 was changed in fix run 6.** The list now has
+> Diff-21. KT-2 also says now what this engine is expected to do in it. No engine, this
+> one or another, has been run on these scenes, and G2.7 has not run.
+
+**Who must pass what.**
+- An **outside engine** passes a kill test if **any one** point of that test's settings grid
+  passes **every** part of it. One passing engine removes the differentiator (ROADMAP G2.7).
+- **This engine**, when it exists, must pass at its shipped defaults (AT-13-01 to AT-13-03,
+  AT-14-04). That is stricter on purpose. Added in fix run 6 (D-023, point 1 c;
+  unreviewed (fix run 6)): as `MATH.md` specifies it, it is **expected to fail KT-2's run
+  with 20 cubes**. KT-2 says why, under "Expected result of this engine".
+- Every run records: engine and version, settings, machine, and all the measured values
+  listed, pass or fail. A scene that an engine cannot build through its public API is
+  recorded as "could not be built", with the reason. That is not a pass and not a fail.
+
+**The scenes are fixed, with no varied runs.** A kill test is exactly the scenes written in
+this section, for every engine. This engine's own tests add varied scenes, so that it
+cannot special-case these: the ranges are in AT-09-01, AT-13-01 to AT-13-03 and AT-14-04.
+
+**Where this section differs from D-002's text, or adds to it.** The same list is in
+`docs/DECISIONS.md` D-015. Read it before you lock this file.
+- Diff-1. KT-2 creep rule: "last 100 ticks no larger than the first 100" became "no larger
+  than the first 100 plus 0.1 mm".
+- Diff-2. KT-2: angular velocity is rounded to 0.001 rad/s (D-002 gave no unit); a settle
+  check with one retry; a repeatability check; the orientation error is reported and not
+  judged.
+- Diff-3. KT-3: the cube is 20 kg and each grabber is limited to 400 N, at 5 Hz and
+  damping ratio 1 (D-002 gave no values).
+- Diff-4. KT-3 part B: the force is measured from outside, as mass times acceleration, and
+  a run in which the limit is never reached is "invalid".
+- Diff-5. KT-3 part C: one fixed threshold, 0.1 J, in place of "1% of its peak"; and a
+  25 m/s speed guard.
+- Diff-6. KT-3 part D: the 5 mm applies from tick 120 on. The impact before that is
+  reported and not judged for outside engines.
+- Diff-7. Outside engines get a fixed settings grid, and one grid point must pass every
+  part. This engine must pass at its shipped defaults.
+- Diff-8 (fix run, R1). KT-3 parts B and C: where the grabbers hold the cube (the carry
+  anchors). D-002 does not say. With the first text's top corners, one or two grabbers
+  could not pass part C on a correct engine.
+- Diff-9 (fix run, R2 and R11). What counts as a grabber on an outside engine. Force code
+  written by the tester does not.
+- Diff-10 (fix run, R11). KT-3 part B has an opposing case. D-002 asks for the force limit
+  "cooperating and opposing"; the first text measured the cooperating case only.
+- Diff-11 (fix run, R11). KT-3 part A: both target paths are given by formulas.
+- Diff-12 (fix run, R11). KT-2: when a centre is read; which settings the grid multiplies;
+  what happens when an engine lacks a grid setting.
+- Diff-13 (fix run 2, N10; unreviewed (fix run 2)). KT-2's scene values. D-002 says
+  "stacks of 10 and 20 boxes of 0.5 m" and no more. Added here: the ground, a box with
+  half extents (10, 0.5, 10) m; density 1,000 kg/m^3, so 125 kg a cube; friction 0.6;
+  restitution 0; gravity 9.81 m/s^2; the cubes on one axis, not rotated, with no gap.
+- Diff-14 (fix run 2, N10). KT-3 part A is judged on the cube's state, bit for bit:
+  position, rotation, both velocities. D-002 says "the same state hash". An outside
+  engine has no state hash that could be compared, so the cube's state is the measure
+  for every engine. This engine must give the same state hash as well (AT-13-01).
+- Diff-15 (fix run 2, N10). KT-2's procedure, written out where D-002 has one sentence:
+  the rounding function `floor(x / q + 0.5) * q` in `f64`; a quaternion with `w < 0` is
+  negated before it is rounded; the write uses the engine's "do not wake" option where
+  it has one; pass rule 4 (no NaN, no infinite value); the speed of rule 3 is the linear
+  speed, read after the step and before the correction; an outside engine's documented
+  option for stable stacking is turned on.
+- Diff-16 (fix run 2, N10). KT-3's scene values, none of which D-002 gives: friction 0.6
+  and restitution 0. Part A: the ground, the script (grabbers attach at ticks 30 and
+  150, release at 400, 600 ticks), the five host loops, at most 4 ticks a frame with the
+  rest of a backlog dropped. Part B: no ground, the cube at rest at (0, 5, 0), a jump of
+  (+3, +1, 0) m at tick 60, 180 ticks, 1 to 4 grabbers. Part C: targets at 1 m/s for 120
+  ticks, the opposing patterns for 2 and 4 grabbers, the formula for the kinetic energy.
+  Part D: gravity off, the wall, the 0.25 m gap, the three grabber cases, targets 2 m
+  beyond, 600 ticks, the overlap read at the cube's 8 corners.
+- Diff-17 (fix run 2, N10). KT-3 part D has a second pass rule: the cube's centre never
+  has x > 1.0, so it never crosses the wall's face. D-002 gives the 5 mm only.
+- Diff-18 (fix run 2, N10). A third outcome for outside engines: a scene that cannot be
+  built through the public API is "could not be built", which is not a pass and not a
+  fail. D-002 knows pass and fail.
+- Diff-19 (fix run 2, N11). KT-3's spring for engines that take a stiffness and a damping
+  coefficient: `k = m (2 pi f)^2` = 19,739 N/m and `c = 2 z m (2 pi f)` = 1,257 N s/m
+  for each grabber, with `m` the cube's 20 kg. D-002 gives no spring values (Diff-3).
+- Diff-20 (fix run 5, review 3 finding m5; unreviewed (fix run 5)). "Body settings not
+  named here (linear and angular damping, speed limits) stay at the engine's defaults
+  and are recorded." The sentence stands under "What counts as a grabber" in KT-3.
+  D-002 says nothing about such settings. KT-2's settings grid starts from "(G0)
+  defaults" and names no body setting either, so an outside engine runs both kill tests
+  with its default damping. It matters: default damping can help a stack pass KT-2's
+  creep rule. The sentence is as old as the first fix run; this item names it and
+  changes nothing.
+- Diff-21 (fix run 6, review 4 finding M1; the user's decision D-023, point 1; unreviewed
+  (fix run 6)). KT-2's settle check measures each cube's centre from its **settled
+  pose**, the centre at the end of tick 60 of the settle. Until fix run 5 it measured
+  from where the cube started. D-002 has no settle check; Diff-2 added one, and this item
+  changes its reference. The 0.05 m, the two speed limits, the 300 and 600 ticks and the
+  one retry are unchanged. **Unlike Diff-13 to Diff-20 this item changes a rule.** It was
+  made before any engine was run on the scene.
+
+I read this section against D-002's tests 2 and 3 line by line in fix run 2 to make the
+list. It can still have a gap: review 3 found one, Diff-20 (added in fix run 5;
+unreviewed (fix run 5)). Diff-21 is not a gap that was found: it is a rule that was
+changed in fix run 6 (unreviewed (fix run 6)). What you lock is this section's text, not
+the list.
+
+### KT-2. An awake stack under rounded network states (D-002 test 2)
+
+- **Scene.** Static ground: a box with half extents (10, 0.5, 10) m whose top face is at
+  y = 0. `n` cubes of side 0.5 m, density 1000 kg/m^3 (125 kg each), stacked on the y axis:
+  centre of cube `i` at (0, 0.25 + 0.5 i, 0), no rotation, no gap. Friction 0.6 (static and
+  kinetic the same where an engine has both), restitution 0. Gravity (0, -9.81, 0).
+  `n` is 10 and 20. Sleeping is **disabled**.
+- **Step.** 60 Hz ticks. Substeps and iterations come from the settings grid.
+- **Settle.** 300 ticks. A cube's **settled pose** is its centre at the end of tick 60 of
+  the settle: the same tick for every engine and every grid point. At the end of the 300
+  ticks every cube must have linear speed below 0.01 m/s, angular speed below 0.01 rad/s,
+  and its centre within 0.05 m of its settled pose. If not, the whole run is repeated
+  once with 600 settle ticks; the settled pose is again the centre at the end of tick 60,
+  and the three limits are read at the end of the 600 ticks. If it still does not hold,
+  the result is "did not settle", which is a fail for that grid point.
+  - **Changed in fix run 6** (the user's decision of 2026-12-04, D-023, point 1; review
+    4, finding M1; unreviewed (fix run 6)). Until fix run 5 the centre had to be within
+    0.05 m "of where it started". **Made before any outside engine has been run**: on
+    2026-12-04 no engine, this one or another, had been run on this scene, and G2.7 had
+    not run. Nothing else in KT-2 changed: not the 0.05 m, not the two speed limits, not
+    the 300 and 600 ticks, not the one retry, not the stack heights.
+  - **Why.** Soft contacts sink under load by design (`MATH.md` 8.2 and 8.4). A soft
+    contact row is a spring: under a steady force `F` it rests `F k / w^2` deep, and
+    `LINEAR_SLOP` deeper (`MATH.md` 8.3). In a stack the sinks add up: the top cube of
+    `n` cubes ends `n^2 g / w^2 + n LINEAR_SLOP` below where it was placed, at any cube
+    size and mass. That is the **static sink**. It happens once, in the first second,
+    and then the stack lies still. KT-2 is about drift and falling under corrections. It
+    is not about the static sink. The check as it stood counted the static sink
+    against the 0.05 m, so it measured how soft the contacts are.
+  - **The static sink** of the top cube, from statics, and reproduced by a model of the
+    sink alone (check script V; `w = 2 pi` times the contact frequency; `MATH.md` has 30
+    Hz as its default, and 60 Hz is the stiffest value of the solver comparison's list
+    in `MATH.md` 8.7 and is not a default): **10 cubes: 47.6 mm at 30 Hz, 26.9 mm at
+    60 Hz. 20 cubes: 150.4 mm at 30 Hz, 67.6 mm at 60 Hz.** So measured from the start
+    a stack of 20 that sinks and then lies perfectly still "did not settle" at either
+    value, and a stack of 10 at 30 Hz had 2.4 mm of the 50 mm left for everything
+    else. Measured from the settled pose the same four stacks are within 0.9 mm
+    (0.46, 0.004, 0.88 and 0.40 mm): the static sink is no longer counted.
+  - **Why tick 60.** The sink has to be over, and enough ticks have to be left in which
+    a drift can show. In the model of the sink alone, a stack of 20 with contacts at 30
+    Hz has sunk 149.56 mm of its 150.44 mm at the end of tick 60. It has 0.88 mm left and
+    moves at 0.0046 m/s, below this check's own 0.01 m/s; what is left falls to about
+    0.42 of itself every 10 ticks (11.9 mm at tick 30, 0.16 mm at tick 80). At 60 Hz
+    0.40 mm is left at tick 60. What is left after tick 60 still counts against the
+    0.05 m: for these stacks it is under 2% of it. With the softest contact of the
+    list in `MATH.md` 8.7, 20 Hz, the stack sinks 288 mm and has 10.6 mm left at tick
+    60. A later tick would leave fewer ticks for a drift to show: 240 are left in the
+    first try and 540 in the retry. The tick is a fixed number in this text. It is not
+    read from an engine and not chosen for one.
+    (Approval run, 2026-12-05; review 5, finding n2; wording only; unreviewed (approval
+    run). With contacts at 20 Hz the sink is not over at tick 60. The stack is still
+    sinking then: at 0.0117 m/s for 10 cubes and 0.037 m/s for 20 in review 5's model
+    of the sink alone, faster than this check's own 0.01 m/s limit. The project's
+    model of the sink alone gives the same two speeds. So "it happens once, in the
+    first second" above holds for contacts at 30 Hz and stiffer, and not at 20 Hz.
+    20 Hz is not a default. This is a known limit for Phase 9. The tick, 60, was
+    approved by the user on 2026-12-05 (D-023) and is unchanged.)
+  - **What the check still catches, and what it no longer does.** A stack that leans,
+    creeps or falls after tick 60 is caught as before, and so is one that is still
+    moving at the end. What is no longer caught: a stack that sinks deep in the first
+    second and then lies still. KT-2 judges no depth. For this engine AT-09-01 limits
+    the overlap of a resting stack to 10 mm. For an outside engine no kill test limits
+    the static sink of a stack.
+    (Approval run, 2026-12-05; review 5, finding n1; wording only; unreviewed (approval
+    run). "A stack that sinks deep" names too little. The settled pose is taken at
+    the end of tick 60, so the check misses any movement that ends before tick 60, in
+    any direction: a stack that slides or leans in the first 60 ticks and then lies
+    still is "settled", not only one that sinks deep. That comes with a reference
+    taken at a fixed tick, which the user ordered (D-023, point 1 a). The rule is
+    unchanged.)
+  - **Expected result of this engine** (D-023, point 1 c). **The engine as `MATH.md`
+    specifies it is expected to FAIL KT-2's run with 20 cubes, at this settle check, by
+    tipping over.** Not by sinking: by review 4's statics and its model, a stack of 0.5 m
+    cubes with contacts at 30 Hz stands up to 12 cubes, and up to 19 at 60 Hz; each
+    interface is a soft hinge, and a tall stack buckles (the note in AT-09-01 says
+    more). In the project's model (check script V) the 20 cubes are 5.6 m from their
+    settled pose at tick 300, and the retry fails as well; with contacts at 60 Hz they
+    tip more slowly (0.24 m at tick 300, 7 m at tick 600). In the same model the run
+    with 10 cubes settles at the first try: 16 mm from the settled pose at tick 300,
+    with 48.8 mm from the start, 1.2 mm inside the limit as it stood. Whether the 10
+    cubes then pass rules 1 to 4 under corrections is not modelled. All of this is
+    from models and statics; no engine exists.
+    (Approval run, 2026-12-05; review 5, finding n4; wording only; unreviewed (approval
+    run). The margins of the 10-cube run, 16 mm and 48.8 mm, come from one model, the
+    project's. Review 5's own model of the same run gives 24.6 mm from the settled
+    pose and 54.7 mm from the start, so there the rule as it stood up to fix run 5
+    would have failed the run. Review 4's model gives 48.76 mm from the start. Review
+    5 finds that the run settles by the rule as it stands now in all three models.
+    The 1.2 mm is a property of one model and not a margin of the design.)
+    **This is a known limit for Phase 9** (section 3, the paragraph at the start of
+    Phase 9). It is judged as written, here and in AT-14-04, and it is not PROVISIONAL.
+    **The G2.7 decision between Path A and Path B must take into account that our own
+    design is expected to fail this run too:** an outside engine that fails KT-2 with
+    20 cubes fails where this design is expected to fail as well, so that failure
+    alone does not show that this engine would do better. G2.7 must report this
+    engine's expected result next to the outside engines' results (`docs/STATUS.md`,
+    "Before Phase 2").
+- **Reference run.** 600 more ticks with no corrections. Record every cube's centre at every
+  tick. Run it twice. If the two runs differ by more than 0.1 mm anywhere, the engine is
+  recorded as "not repeatable in one process" and the comparison uses the first run.
+- **Corrected run.** Same scene, same settle. Then for 600 ticks, after every `K`-th step,
+  each cube's state is read, rounded and written back through the engine's public API, with
+  the "do not wake" option where the API has one. `K` is 1 and 6.
+- **Rounding** (done in `f64`, then stored): `round(x, q) = floor(x / q + 0.5) * q`.
+  Position: q = 0.001 m per component. Rotation: if `w < 0` negate the quaternion; round
+  each component with q = 0.001; normalise. Linear velocity: q = 0.001 m/s. Angular velocity:
+  q = 0.001 rad/s.
+- **Pass**, for all four runs (n = 10 and 20, K = 1 and 6):
+  1. At every tick, every cube's centre is within **2.0 mm** of the reference run.
+     A centre is read after the step, and after that tick's correction if the tick has
+     one: the state a player would be shown (fix run, R11).
+     Reason: rounding alone moves a centre by up to 0.866 mm (check script, section H), so
+     2 mm allows about 1.1 mm of response. More than that is a visible pop.
+  2. No creep: `E_last <= E_first + 0.1 mm`, where `E_first` is the largest distance in
+     ticks 1 to 100 and `E_last` the largest in ticks 501 to 600.
+     **Changed from D-002**, which said "no larger than". Two windows of a noisy bounded
+     value differ by chance, so an exact "no larger" fails without any creep. 0.1 mm is a
+     tenth of the rounding step. Strike the allowance if you want D-002's exact words.
+  3. No cube is faster than **0.05 m/s** at any tick (read after the step, before the
+     correction).
+  4. No value is NaN or infinite.
+- **Reported, not pass or fail:** the largest angle between corrected and reference
+  orientation. Rounding alone gives up to 0.002 rad (check script, section H).
+- **Settings grid for outside engines:** (G0) defaults; (G1) every solver count the engine
+  has (substeps, velocity iterations, position iterations) at twice its default; (G2) at
+  four times (fix run, R11: the first text said "iterations or substeps" and did not say
+  which). If the engine documents an option for stable stacking, each point runs with it
+  on, and the result names the option and links its page.
+- **What it cannot show.** Passing means the engine tolerates rounded corrections on a
+  stack. It says nothing about a real network.
+- **Catches.** An engine that wakes or re-settles the stack at every correction (a pop:
+  rule 1 or 3). Stored contact state that a state write throws away, so that the stack
+  sinks a little at each correction (creep: rule 2). A correction fought by the velocity
+  left from before it (rule 3). On this engine also forced sleep, because sleeping is
+  disabled here.
+- **Negative check** (N-oracle; added in the fix run, review finding R8). The pass rule is
+  code in `tools/comparison`. Before any engine is run it is given made-up traces, built
+  on a made-up reference: the stack at rest with each centre off its place by up to 0.5 mm
+  per axis. It must reject the reference with one cube moved 3 mm to the side for ten
+  ticks (rule 1); with one cube drifting 0.002 mm per tick (rule 2 alone: 0.2 mm in the
+  first window, 1.2 mm in the last); with one cube at 0.06 m/s for one tick (rule 3); with
+  one NaN (rule 4). It must accept the reference with every centre rounded to 1 mm and
+  nothing else changed. If it does not, the rule's code is wrong and no result is
+  recorded with it. The rule as written here does this (check script, section P).
+
+### KT-3. Several players carrying one object (D-002 test 3)
+
+Common to all four parts: one cube of side 0.5 m and mass 20 kg (inertia `m s^2 / 6` =
+0.8333 kg m^2), friction 0.6, restitution 0. A **grabber** is one constraint that pulls a
+point fixed on the cube toward a target point in the world, with its force limited to
+**400 N**. Where the engine's constraint takes spring settings, they are 5 Hz and damping
+ratio 1. Otherwise its defaults are used and recorded. Outside engines build the grabber
+from their standard joints. 60 Hz ticks.
+
+**Spring settings as a stiffness** (fix run 2, review 2 finding N11; unreviewed (fix run
+2)). "Spring settings" above means a frequency and a damping ratio. Where an engine's
+constraint takes a stiffness and a damping coefficient instead, they are, for each
+grabber,
+
+    k = m (2 pi f)^2   = 20 * 31.416^2    = 19,739 N/m
+    c = 2 z m (2 pi f) = 2 * 20 * 31.416  =  1,257 N s/m
+
+with `m` = 20 kg, the cube's whole mass, however many grabbers hold it. This is the
+spring that this engine's grab joint has at 5 Hz and ratio 1 (`MATH.md` 11.5: stiffness
+and damping against the body's mass), and the one every model of the check script used
+(sections O, P and S). Only a constraint with no spring setting of either kind runs at
+its defaults. Each run records which form the engine took and the values that were set.
+The numbers follow from the definition. They were not chosen after a result: there is
+none.
+
+**What counts as a grabber on an outside engine** (fix run; R2 and R11). Any constraint,
+joint or motor of the engine's public API that
+(a) acts between one point fixed on the cube and one point fixed in the world, or on a
+static or kinematic body that the test moves to the target each tick;
+(b) acts on position only, with no angular part; and
+(c) has a setting for its largest force, or its largest impulse per step, which is set to
+400 N (or to 400 N times the step).
+If an engine has several such constraints, each is a candidate. Every candidate is run on
+the whole grid and every result is recorded. The engine passes KT-3 if one candidate
+passes at one grid point. Force code written by the tester (forces or impulses applied
+through the API each tick) is not a grabber: the test is about what the engine's own
+constraints do. Body settings not named here (linear and angular damping, speed limits)
+stay at the engine's defaults and are recorded. This engine's grabber is the grab joint
+of `MATH.md` 11.5.
+
+Anchor points, in the cube's own frame:
+- **Top corners**, in this fixed order: T1 (0.25, 0.25, 0.25), T2 (-0.25, 0.25, -0.25),
+  T3 (0.25, 0.25, -0.25), T4 (-0.25, 0.25, 0.25). Part A uses T1 and T2.
+- **Carry anchors**, used by parts B and C, by number of grabbers:
+  n = 1: the centre (0, 0, 0). n = 2: (0.25, 0, 0.25) and (-0.25, 0, -0.25).
+  n = 3: T1, T2, T3. n = 4: T1 to T4.
+- **Why the carry anchors differ for one and two grabbers** (changed in the fix run; review
+  finding R1). A grabber holds a point. It does not hold the cube's rotation. A cube
+  hanging from one off-centre point is a pendulum, and a cube held at two points can swing
+  about the line through them. Nothing in a correct engine damps those swings, so part C's
+  rule (the cube comes to rest) could not be passed by correct physics: a model of the
+  first text kept 43 J with one top-corner grabber and 10 J with two, for ever (check
+  script, section O). With the anchor at the centre, or with two anchors on a line through
+  the centre, gravity has no lever and every motion that the targets can excite is damped
+  by the grabbers. Three or four top corners hold every motion already.
+
+- **Part A. Same inputs, same state at any host frame rate.**
+  - Scene: ground as in KT-2; the cube rests on it; gravity on.
+  - Inputs are a function of the tick number only: tick 30, grabber 1 attaches at T1 and its
+    target rises to height 1.5 m in 60 ticks, then moves on a horizontal circle of radius
+    1 m with period 2 s; tick 150, grabber 2 attaches at T2 and its target circles grabber
+    1's target at 2 rad/s, 0.7 m away; tick 400, both release; run to tick 600.
+  - The same, exactly (fix run, R11). The cube starts centred at (0, 0.25, 0), so T1 is at
+    (0.25, 0.5, 0.25). `k` is the tick number. Target 1, from tick 30 to 400:
+    `p1(k) = (0.25, 0.5 + (k - 30) / 60, 0.25)` for k from 30 to 90, and
+    `p1(k) = (-0.75 + cos(a), 1.5, 0.25 + sin(a))` with `a = 2 pi (k - 90) / 120` after
+    that. Target 2, from tick 150 to 400: `p2(k) = p1(k) + 0.7 (cos(b), 0, sin(b))` with
+    `b = 2 (k - 150) / 60`. Target 2 does not start at its anchor; the grabber's force
+    limit deals with the jump. The targets are computed in `f64`, and every host loop
+    passes the same values for the same tick number.
+  - Host loops: frames of 1/30 s, 1/60 s, 1/144 s, and an irregular sequence (frame length
+    in ms = 2 + (x mod 49), x from `x' = (1103515245 x + 12345) mod 2^31`, start 12345,
+    plus one 250 ms frame at frame 100). The loop adds frame time in whole nanoseconds
+    (tick = 16,666,667 ns), runs whole ticks, at most 4 per frame, and drops the rest of a
+    backlog.
+  - Pass: at every tick number from 0 to 600 the cube's position, rotation and both
+    velocities are bit-identical across the four loops and a fifth run that just steps 600
+    times.
+  - Expected to pass on any engine with a fixed step. D-002 already says so.
+- **Part B. The force limit holds.**
+  - Scene: no ground. The cube starts at rest at (0, 5, 0), gravity on, held by `n` grabbers
+    at the carry anchors, whose targets are their anchors' starting points. At tick 60 every target jumps by
+    (+3, +1, 0) m. Run to tick 180. `n` = 1, 2, 3, 4.
+  - Measured from outside: `F(t) = m * |(v(t+1) - v(t)) / tick - g|`, the total grab force
+    averaged over one tick.
+  - Pass: `max F <= 1.01 * n * 400 N`. The 1% is D-002's.
+  - Validity: `max F >= 0.90 * n * 400 N`. Otherwise the limit was never reached and the
+    result is "invalid", not "pass". (A 5 Hz spring 3 m from its target asks for about
+    60 kN on 20 kg, so the limit is reached.)
+  - **Opposing case** (fix run, R11). Two grabbers at the carry anchors, start as above.
+    At tick 60 target 1 jumps by (+3, 0, 0) m and target 2 by (-3, 0, 0) m. At tick 180
+    grabber 2 is removed. Run to tick 240. `F(t)` is measured as above for ticks 180 to
+    239. Pass: `max F <= 1.01 * 400 N`. Validity: `max F >= 0.90 * 400 N`.
+    Reason: while two grabbers pull against each other their forces cancel, and nothing
+    measured from outside shows them. The tick after one lets go shows what the other was
+    applying. In the check script (section O) a grabber whose limit is 10% too high stays
+    under the total-force rule while both pull, and shows 1.10 times the limit after the
+    release; a correct one shows 1.00. Where an engine reports a joint force, it is
+    recorded for ticks 60 to 179 as well, and is not part of the pass rule.
+- **Part C. No energy blow-up, cooperating and opposing.**
+  - Start as part B: held at rest for 60 ticks.
+  - Cooperating, n = 1 to 4: every target moves +x at 1 m/s for 120 ticks, then stops.
+  - Opposing, n = 2: target 1 moves toward +x and target 2 toward -x, at 1 m/s each, for 60
+    ticks, then both stop. Opposing, n = 4: targets 1 and 2 as before, and at the same time
+    target 3 moves toward -z and target 4 toward +z at 1 m/s.
+    (No anchor lies on its pull line, so the pulls also twist the cube. That is intended.)
+  - `KE = m |v|^2 / 2 + (m s^2 / 6) |w|^2 / 2`. Let `T` be the tick the targets stop.
+  - Pass: `KE < 0.1 J` at every tick from `T + 120` to `T + 720`, and the cube's speed never
+    exceeds 25 m/s at any tick. 0.1 J is 1% of the 10 J the cube has at 1 m/s, which is
+    D-002's "1% of its peak" for the cooperating case, used as one fixed number so the
+    opposing cases (where the cube hardly moves) are judged the same way. 25 m/s: four
+    grabbers at 400 N cannot take 20 kg past `sqrt(2 * 80 * 3)` = 21.9 m/s within 3 m.
+  - That a correct engine can pass was checked with a model of the scene, not with an
+    engine (check script, section O: a rigid cube and force-limited spring-dampers,
+    integrated in double precision). With the carry anchors its kinetic energy is under
+    0.1 J from tick T + 10 on in the cooperating cases and from T + 40 on in the opposing
+    ones. The rule and its numbers (0.1 J, T + 120 to T + 720, 25 m/s) are the first
+    text's. Only the anchors changed.
+- **Part D. Pressed into a wall at maximum force.**
+  - Scene: gravity off. Static wall: a box with half extents (0.1, 2, 2) m centred at
+    (1.1, 0, 0), so its near face is the plane x = 1.0. The cube starts at rest centred at
+    (0.5, 0, 0), no rotation: a 0.25 m gap.
+  - Three cases: one grabber at the cube's centre; one grabber at (-0.25, 0.25, 0.25); four
+    grabbers at (-0.25, +-0.25, +-0.25). Each target is its anchor's starting point moved by
+    (+2, 0, 0): behind the wall, so the grabber pulls at its limit for the whole run.
+    600 ticks.
+  - Measured by the independent checker at every tick: `overlap = max(0, max over the
+    cube's 8 corners of (x - 1.0))`.
+  - Pass: `overlap <= 5 mm` at every tick from 120 on, and the cube's centre never has
+    x > 1.0. The 5 mm is D-002's.
+  - Reported, not pass or fail: the largest overlap in ticks 0 to 119 (the impact; the cube
+    arrives at 3.2 m/s with one grabber and 6.3 m/s with four, check script section I).
+- **Settings grid for outside engines:** every solver count, as in KT-2 (default, x2, x4);
+  allowed penetration or contact slop (default, 1 mm); continuous collision (off, on).
+  Twelve points. **One** point must pass A, B, C and D together. If an engine has no such
+  setting, the grid has only the points that exist for it, and the missing setting is
+  recorded (fix run, R11).
+- **Catches.** Part A: a step that depends on the frame length. Part B: a grab that is a
+  position snap or a spring with no limit, or a limit applied to each axis on its own.
+  Part C: grabbers that feed energy into the body when they pull against each other.
+  Part D: a grab that drives the body into geometry.
+- **Negative check** (N-oracle; added in the fix run, review finding R8). The pass rules
+  are code in `tools/comparison`. Before any engine is run they are given traces that
+  must be rejected. Part A: two runs that differ in one bit at one tick. Part B: the scene
+  model of the check script with no force limit, and with the limit applied per axis
+  (section P: 90 times and 1.414 times the limit); in the opposing case, the model with a
+  limit 10% too high (section O: 1.10 after the release). Part C: the model with the first
+  text's anchors (43 J and 10 J) and the model whose limited force does not point at the
+  target (459 J; section O). Part D: a trace that rests 6 mm inside the wall, and one
+  whose centre crosses the plane x = 1.0. They must accept the model with the carry
+  anchors in parts B and C (section O). If they do not, the rules' code is wrong and no
+  result is recorded with it.
+
+## 3. Tests by phase
+
+Phases 0 to 2 have no engine tests. Their gate items are in section 4.
+
+### Phase 3. Math, mass, bodies, integration, state
+
+**AT-03-01. Free fall matches the integrator** (G3.3)
+- Setup: one dynamic sphere, no contacts, damping 0, gravity (0, -g, 0).
+- Step and platforms: ticks 1/30, 1/60, 1/120 and 1/240 with the default substeps; all four.
+- Ranges: g 1 to 20; v0 -10 to 10 m/s; y0 -10 to 10 m; total time up to 4 s.
+- Expected: after every tick, `y_N = y0 + v0 N h - g h^2 N (N+1) / 2` with `N` and `h`
+  counting substeps (`MATH.md` 3.1; check script section A). `h` is the `f32` value the
+  engine steps with. Said another way: the body is `g h t / 2` below the parabola
+  `y0 + v0 t - g t^2 / 2`, so that gap halves when `h` halves. Explicit Euler is above
+  the parabola by the same amount, so it differs from the formula by `g h^2 N`.
+- Tolerance: `(N + 1) ulp(Ymax) + h N^2 ulp(Vmax)`, where `Ymax` and `Vmax` are the largest
+  sizes on the path up to step `N`. Reason: one rounding per addition, worst case.
+  **Where the test can tell the two integrators apart (fix run, review finding R18;
+  unreviewed).** The bound grows faster than the difference to explicit Euler. At the end
+  of a long run with a fine step it is the larger of the two: tick 1/240, 4 s, g = 20:
+  bound 0.1465 m, difference 0.0833 m. A comparison at the end of the run alone catches
+  nothing there. So the comparison is made after every tick, and a case is called
+  **resolving** if after some tick `g h^2 N` is more than twice the bound at that `N`.
+  Check script A, 2,000 cases per tick rate over these ranges: looking only at the end of
+  the run, 100%, 100%, 94.0% and 41.5% of the cases resolve at ticks 1/30, 1/60, 1/120 and
+  1/240; looking after every tick, 100%, 100%, 100% and 99.0%. Every seed must hold at
+  least 100 resolving cases at every tick rate; the generator draws more cases until it
+  does. The claims about explicit Euler below are made for resolving cases only. The
+  bound itself is unchanged.
+- Catches: in resolving cases: explicit Euler, and position updated before velocity (the
+  same thing). In every case: hidden damping and a hard-coded 1/60, once their effect is
+  larger than the bound.
+- Negative check: N-oracle with an explicit-Euler model: it must be rejected in every
+  resolving case. N-mutation: swap the two updates.
+
+**AT-03-02. Mass properties** (G3.2)
+- Setup: sphere, box, capsule, convex hull, compound of 2 to 6 children.
+- Step and platforms: no stepping (values at creation); all four.
+- Ranges: sizes 0.02 to 5 m; aspect ratios up to 50; density 100 to 5000; hulls of 4 to 64
+  random points, rotated and moved up to 100 m from the origin; compound children overlap
+  nowhere.
+- Expected: sphere `2/5 m r^2`; box `m (b^2 + c^2) / 12`; capsule formulas of `MATH.md` 4.2;
+  hull and compound against the support folder's own signed-tetrahedron integration in
+  `f64`, plus a seeded point-sampling check (1e6 points) as a second, cruder oracle.
+- Tolerance: mass, centre and principal moments within 1e-4 relative of the `f64` oracle
+  (`f32` input vertices; about 200 terms); within 1% of the sampling oracle (its own noise).
+  Principal axes compared only when the moments differ by more than 1%.
+- Catches: scalar inertia, a diagonal tensor in a non-principal frame, missing parallel-axis
+  shift, wrong winding.
+- Negative check: N-oracle with the bounding-box tensor for a hull; a mesh with inward
+  winding must be refused with an error, not accepted with negative mass.
+
+**AT-03-03. Deterministic math module against an oracle** (G3.1)
+- Setup: the functions `sin, cos, sin_cos, tan, asin, acos, atan, atan2, exp, ln, sqrt`, the
+  engine's own `min, max, clamp`, and the quaternion and matrix helpers, called directly.
+- Step and platforms: no stepping; all four.
+- Ranges: 1e5 seeded inputs per function over its whole domain, plus the special points
+  (0, -0, the ends of the domain, multiples of pi/2, subnormals).
+- Expected: the correctly rounded value, computed in the support folder with `f64` and
+  rounded to `f32`. Also: rotating a vector by `q` gives `R(q) v`; `q` and `-q` give the
+  same rotation; a rotation about a non-principal axis moves a body point at `w x r`
+  (`MATH.md` 2.3; check script section B).
+- Tolerance: at most 2 ulp. `sqrt`: 0 ulp (IEEE). `min, max, clamp`: exact, with the fixed
+  rule for zeros (`DETERMINISM.md` rule 9). Quaternion products: 4 ulp of the largest term.
+  Reason: 2 ulp is what a short polynomial in `f32` can keep without extended precision.
+- Catches: body-frame and world-frame conventions mixed up; std math called directly.
+- Negative check: N-oracle with the right-multiplied quaternion derivative.
+
+**AT-03-04. Intermediate-axis flip** (G3.4)
+- Setup: one free body, no gravity, principal inertias `I1 < I2 < I3`, spun about axis 2.
+  Its principal axes are turned against its body frame by a random rotation (the shape is
+  attached with a rotated local pose), so `q_p` is not the identity (fix run, R9).
+- Step and platforms: ticks 1/60, 1/120 and 1/240 with one substep; all four.
+- Ranges: `I2/I1` and `I3/I2` 1.3 to 2.5; spin 2 to 10 rad/s; starting spin on the other two
+  axes 10% to 30% of it; random body orientation. The perturbation is 10% or more because
+  the interval grows like the logarithm of one over the perturbation, so smaller ones
+  magnify any error without limit.
+- Expected: the middle-axis angular velocity changes sign. The time between sign changes is
+  the closed form of `MATH.md` 3.4 (an elliptic integral, checked against RK4 to 3e-12 in
+  the check script, section C).
+- Tolerance: [PROPOSED] 2% at 60 Hz, 1% at 120 Hz, 0.5% at 240 Hz, over the first four
+  intervals. Reason: a timing error of 2% of a 1.5 to 4 s flip is under 0.1 s. The Python
+  model of the proposed rule gives at most 0.46%, 0.11% and 0.023%.
+- Catches: no gyroscopic term (no flip at all), scalar inertia, wrong frame.
+- Negative check: N-oracle with a constant-angular-velocity model (0 flips).
+
+**AT-03-05. Free rotation keeps energy and angular momentum** (G3.4)
+- Setup: as AT-03-04, plus symmetric tops and spheres.
+- Step and platforms: as AT-03-04.
+- Ranges: as AT-03-04; each case runs 4.2 flip intervals, or 10 s where there is no flip.
+- Expected: rotational energy `w . I w / 2` and the world angular momentum vector constant
+  (no torque acts: a conservation law, not a model result).
+- Tolerance: [PROPOSED] energy within 0.5% of its start at every tick; momentum size within
+  0.1%; momentum direction within 0.1 degree. Reason: the proposed rule keeps the momentum
+  vector exactly (rounding only) and its energy error is bounded, not growing. The model
+  gives 0.093% and 8e-14. The limits leave room for `f32` over about 2,500 steps.
+- Catches: explicit integration of the gyroscopic term (energy doubles in 15 s in the
+  model); the implicit rule (loses up to 56% of the energy in this range in the model);
+  an update that turns the body about its body axes when its principal axes are tilted
+  (the momentum's direction moves by up to 140 degrees in the model).
+- Negative check: N-oracle with the explicit-Euler model, with the implicit model, and
+  with the first text's update for tilted principal axes (fix run, R9). All three must be
+  rejected.
+- **If the implicit rule is chosen after all** (`MATH.md` 3.3 says what would cause that),
+  this test cannot pass, and its limits have to be set again by you before Phase 3's plan.
+
+**AT-03-06. Orientation update accuracy** (G3.1, G3.3; found missing)
+- Setup: a sphere and a body with equal inertias, constant angular velocity, no torque.
+- Step and platforms: `h` from 1/60 to 1/480; all four.
+- Ranges: |w| 0.1 to 50 rad/s, any axis; 1 s.
+- Expected: the rotation `exp(w t)`; the stored quaternion has length 1.
+- Tolerance: angle error at most `(w h)^2 / 10` of the angle turned, plus 1e-4 rad; length
+  within 1e-6. Reason: a body with three equal moments takes one rational turn per step,
+  `2 atan(a/2)` for an intended `a` (`MATH.md` 3.3); the model gives `(w h)^2 / 12` about
+  every axis.
+- Catches: a quaternion that is not kept at length 1; an angle wrong by a factor (a lost
+  1/2); a turn about a body axis in place of `w`. It does **not** catch a first-order
+  update with normalisation: that turns the same angle as the rule (check script B and C;
+  fix run, R14). Nothing in this file asks for the exact exponential.
+- Negative check: N-oracle with a first-order update that is not normalised (the length
+  rule rejects it: the length reaches 122 after 1 s at 50 rad/s in the model) and with a
+  turn of half the angle (the angle rule rejects it). The first text's check, "remove the
+  normalisation", could not fail this test: the rule's turn has length 1 by construction.
+
+**AT-03-07. Fixed-step accumulator** (G3.5)
+- Setup: 50 bodies in free flight with scripted forces indexed by tick number.
+- Step and platforms: 60 Hz ticks driven by five host loops; all four.
+- Ranges: the host loops of KT-3 part A (1/30 s, 1/60 s, 1/144 s, the irregular sequence,
+  and plain stepping); 3 seeds for the forces.
+- Expected: the state hash at every tick number is identical across all loops. A backlog
+  beyond 4 ticks per frame is dropped: later frames run fewer ticks, never different ones.
+- Tolerance: none. Bit equality. Reason: the tick is fixed, so nothing may depend on the
+  frame length.
+- Catches: `dt` taken from the frame time, frame-rate dependent substeps.
+- Negative check: N-oracle: a variable-`dt` loop in the support folder must give different
+  hashes.
+
+**AT-03-08. State hash and first snapshot** (G3.6, E4)
+- Setup: random worlds with forces, sleeping flags and changed properties.
+- Step and platforms: defaults (section 1); all four.
+- Ranges: 1 to 200 bodies; save tick T up to 300; K from 1 to 300 ticks after it.
+- Expected: save at tick T, run K ticks, hash; restore, replay the same inputs, hash; equal.
+  The same through the portable image and the in-process snapshot. Hash coverage: for
+  every field of the state listed in `NETCODE.md` 3, changing only that field changes the
+  hash. The list of fields is read from the snapshot schema, so a new field without hash
+  coverage fails the test.
+- Tolerance: none. Reason: restore must give the same bits, or replay diverges.
+- Catches: state left out of the snapshot or the hash; raw memory hashed with padding.
+- Negative check: N-mutation: drop one field from the snapshot writer.
+
+**AT-03-09. One deterministic math module; same hashes everywhere** (G3.7, E5)
+- Setup: the scenes of AT-03-01, 04, 05 and 08 run for 600 ticks; each platform writes its
+  hashes to a file; a CI job compares the files.
+- Step and platforms: 60 Hz; all four, each in debug and in release.
+- Ranges: those of the named tests, 3 seeds each.
+- Expected: identical on all four platforms, and identical between debug and release
+  builds. Missing platforms are listed by name in the job's output.
+- Tolerance: none. Reason: this is the determinism claim itself. Hashes are compared run
+  against run and never against a stored value.
+- Catches: std math, fused multiply-add, platform differences.
+- Negative check: N-mutation: call `f32::sin` once (the lint must also refuse it: G2.4).
+
+**AT-03-10. No heap allocation in `World::step()`** (E6)
+- Setup: a counting global allocator in the test binary; 10 warm-up ticks, then 1,000
+  measured.
+- Step and platforms: defaults; the three native platforms (wasm32 has its own allocator
+  and is counted the same way where the test harness allows; otherwise listed as not run).
+- Ranges: worlds from every scene of this phase. Each later phase adds its scenes.
+- Expected: 0 allocations, 0 frees, 0 reallocations inside `step`.
+- Tolerance: none. Reason: the requirement is zero (BRIEF section 8).
+- Catches: a hidden `Vec` growth.
+- Negative check: N-oracle: a step wrapper that allocates once must be counted.
+
+**AT-03-11. Forces and impulses** (G3.1)
+- Setup: one free body, no contacts; gravity on only for the gravity-scale case.
+- Step and platforms: defaults; all four.
+- Ranges: mass 0.01 to 1e4 kg; any inertia from AT-03-02; impulse at a random point;
+  gravity scale -2 to 2.
+- Expected: `dv = P / m`, `dw = I_world^-1 (r x P)`; a force `F` for `N` steps gives
+  `v0 + N h F / m`; gravity scale `s` gives `g s` (Newton's second law for a rigid body).
+- Tolerance: 8 ulp of the largest term. Reason: a handful of multiplications and one
+  matrix product per result.
+- Catches: local and world inertia mixed up, impulse applied at the centre only.
+- Negative check: N-oracle with `dw = (r x P) / I_scalar`.
+
+**AT-03-12. Bad numbers are refused** (BC-16; found missing)
+- Setup: a world from AT-03-08; every public setter and create call.
+- Step and platforms: defaults; all four.
+- Ranges: each argument in turn set to NaN, +infinity, -infinity and its out-of-range
+  values (negative mass, zero quaternion, negative friction, `mu_k > mu_s`).
+- Expected: an error code; state unchanged; hash unchanged. A world forced into a
+  non-finite state (a test-only snapshot image with a huge velocity, loaded through the
+  normal loader) reports `NonFinite` on the next step and refuses further steps until
+  restored. No NaN ever reaches the hash.
+- Tolerance: none. Reason: an invalid value is either refused or it is not.
+- Catches: a NaN stored silently; a setter that validates after it has written.
+- Negative check: N-mutation: remove the validation from one setter; the test must fail
+  for that setter.
+
+**AT-03-13. Damping is what the document says** (found missing; BRIEF rule 10.2)
+- Setup: one free body, no gravity, no contacts.
+- Step and platforms: defaults; all four.
+- Ranges: damping `c` 0 to 10 per second; v0 0.1 to 10 m/s; up to 600 steps.
+- Expected: default damping is 0 (AT-03-01 and AT-03-05 already fail if it is not). With
+  `c` set: `v_N = v0 / (1 + h c)^N` (`MATH.md` 3.5).
+- Tolerance: 8 ulp of `v0` per step taken. Reason: one division per step.
+- Catches: hidden damping; a different damping formula from the documented one.
+- Negative check: N-oracle with `v0 (1 - h c)^N` must be rejected for `c h >= 0.01`.
+
+### Phase 4. Broad-phase, queries, viewer
+
+**AT-04-01. Pairs equal brute force** (G4.1)
+- Setup: moving shapes of mixed kinds, kinematic bodies among them; bodies teleported,
+  created and removed during the run; 300 ticks.
+- Step and platforms: defaults; all four.
+- Ranges: 10 to 2,000 shapes; sizes from 0.01 to 100 m in one scene (ratio 1e4); kinematic
+  bodies at up to 20 m/s.
+- Expected: at every tick the engine's pair list, as a set, contains every pair whose
+  reach boxes overlap (the exact AABBs grown by `SPECULATIVE_MARGIN`; brute-force oracle),
+  and every pair that a moving kinematic shape's motion box makes with a reach box
+  (`MATH.md` 5.3). It contains nothing else than pairs whose enlarged AABBs overlap or
+  that a motion box gives.
+- Tolerance: none. Reason: it is a comparison of sets.
+- Catches: a missed pair after a fast move, a stale enlarged box, a tree that loses
+  leaves, a pair inside the contact margin that is not reported, a fast kinematic body
+  whose pairs come a tick late.
+- Negative check: N-mutation: skip the refit of moved shapes. N-mutation: enlarge the
+  tight box where the reach box is asked for; two shapes 15 mm apart must then be missing
+  from the list in some tick. (The second expectation, the kinematic one and this
+  mutation were added in the fix run with review finding R3; unreviewed.)
+
+**AT-04-02. Pair order is deterministic** (G4.2)
+- Setup: the scenes of AT-04-01.
+- Step and platforms: defaults; all four.
+- Ranges: restore tick and rebuild tick random in 1 to 300; 3 seeds.
+- Expected: the list is in ascending key order (`MATH.md` 5.3) at every tick. Restore at
+  tick T (both snapshot kinds) and continue: the lists and hashes equal the uninterrupted
+  run. Rebuild the tree from scratch at a random tick (a public `rebuild_broadphase()`
+  call; this part was found missing): hashes for the next 300 ticks do not change.
+- Tolerance: none. Reason: order is part of the determinism rule.
+- Catches: results that depend on tree history or insertion order.
+- Negative check: N-mutation: emit pairs in tree order (skip the sort); the rebuild part
+  must fail.
+
+**AT-04-03. Ray and overlap queries equal brute force** (G4.3)
+- Setup: the scenes of AT-04-01, queried between ticks.
+- Step and platforms: defaults; all four.
+- Ranges: 1e4 random rays and 1e4 random query boxes and spheres per scene.
+- Expected: the same hit shape and distance as a brute-force test of every shape; the same
+  set for overlap queries; results in the documented order (distance, then shape index).
+- Tolerance: distance within 1e-4 relative + 1e-5 m. Reason: the engine works in `f32` and
+  the oracle in `f64`.
+- Catches: early exit that skips the nearest hit; order from tree layout.
+- Negative check: N-oracle: a query that returns the first hit it finds must be rejected.
+
+**AT-04-04. Body, shape and pair capacity** (G4.5)
+- Setup: a world with small capacities.
+- Step and platforms: defaults; all four.
+- Ranges: body capacity 16 to 4,096, shape capacity 16 to 8,192 and pair capacity 16 to
+  65,536; 3 seeds.
+- Expected: creating one body past the capacity returns `CapacityExceeded` and changes
+  nothing. With the pair buffer one short, the step returns `CapacityExceeded` with the
+  kind and the number needed; the state hash is unchanged; after `reserve` with that
+  number the same step succeeds and equals a run that had the larger capacity from the
+  start. Added in the fix run for review finding R20 (unreviewed): adding one shape past
+  the shape capacity returns `CapacityExceeded` with the kind and the number needed, the
+  body it was meant for keeps exactly the shapes it had, and the state hash is unchanged.
+  A `WorldConfig`, or a `reserve`, that asks for more than 2^24 bodies or more than 2^24
+  shapes returns `InvalidArgument`, allocates nothing and changes nothing
+  (`ARCHITECTURE.md` 8: no `reserve` can ever meet such a request).
+- Tolerance: none. Reason: refused means unchanged, bit for bit.
+- Catches: silent dropping; a partial step; a body left with half of its shapes; an index
+  that wraps at 24 bits.
+- Negative check: N-mutation: truncate the pair list instead of refusing. N-mutation:
+  return success for the shape past the capacity without storing it.
+
+### Phase 5. Early Unity checks (your machine, Unity 6000.3)
+
+**AT-05-01. Coordinate round trips** (G5.1)
+- Setup: a pure Rust part (CI) that calls the conversion functions of `FFI.md` 9, and a
+  Unity part: a scene driven by the library with a body in a known tilted spin, compared
+  by a C# test with values computed by Unity's own `Quaternion` maths.
+- Step and platforms: Rust part: no stepping, all four. Unity part: 60 Hz, your machine
+  (Windows x86_64, Unity 6000.3).
+- Ranges: 1e4 random rotations, vectors and angular velocities.
+- Expected: "convert, then rotate in Unity's convention" equals "rotate, then convert";
+  converting there and back is the identity. In Unity: `Transform.position`, `rotation`
+  and the reported angular velocity equal the computed ones (check script section K).
+- Tolerance: there and back: bit for bit. Commuting rule: 4 ulp. Unity part: 1e-5. Reason:
+  the mapping only changes signs and order; Unity's own maths is `f32`.
+- Catches: the naive `(x, y, -z, w)` rotation rule (wrong by up to the full vector); angular
+  velocity treated as an ordinary vector.
+- Negative check: N-oracle with the naive rule must be rejected.
+
+**AT-05-02. Panic and bad handles** (G5.2)
+- Setup: two worlds in one process, called through the C interface.
+- Step and platforms: your machine in the Unity editor; the same as a C program in CI on
+  the three native platforms.
+- Ranges: handles that are null, stale (destroyed), of the wrong kind, from the other
+  world, and 1e4 random 64-bit values.
+- Expected: `phys_debug_force_panic` returns the `Panic` code; the editor is still running;
+  that world reports `WorldPoisoned` afterwards and the other world still works. Every bad
+  handle returns `InvalidHandle`. Never a crash.
+- Tolerance: none. Reason: a crash or a wrong code is a failure outright.
+- Catches: a panic that crosses the C boundary; an index used without a check.
+- Negative check: N-mutation: remove the panic guard from one export in a throwaway copy;
+  the test process then aborts, which the harness records as a failure.
+
+**AT-05-03. Floating-point environment probe** (found missing)
+- Setup: a thread that changes its float settings, then calls the library.
+- Step and platforms: 60 Hz; the three native platforms (wasm32 has no such settings).
+- Ranges: flush-to-zero on; denormals-are-zero on; each of the three other rounding modes.
+- Expected: the step returns `FpEnvironment` (`DETERMINISM.md` rule 12) and the state hash
+  is unchanged.
+- Tolerance: none.
+- Catches: results that silently differ under a host's float settings.
+- Negative check: with the default settings the probe must not fire in 10,000 steps;
+  N-mutation: remove the probe, and the test fails because the step runs.
+
+### Phase 6. Narrow-phase for convex shapes
+
+**AT-06-01. Every shape pair against the oracle** (G6.1)
+- Setup: all 10 pairs of sphere, box, capsule and hull, called as pure functions.
+- Step and platforms: no stepping; all four.
+- Ranges: sizes 0.02 to 5 m; relative poses from clearly apart to deeply overlapping; the
+  special cases of BRIEF section 9 are generated on purpose: just touching, one inside the
+  other, parallel edges, needles and flat plates (aspect 50), size ratio up to 1e3.
+- Expected: overlapping: depth and normal from the overlap checker. Apart (fix run, review
+  finding R17; unreviewed; the first text took the separation from the overlap checker,
+  which gives none): the engine's distance function (`MATH.md` 6.3, the one behind
+  closest-point queries and sweeps) returns the distance oracle's separation. The contact
+  function returns no point when that separation is larger than the pair margin
+  (`MATH.md` 10.1), and never a point with a negative gap while the shapes are apart.
+- Tolerance: distance and depth within 1e-4 relative + 2e-5 m; normal within 0.5 degree
+  where the minimum is unique (the oracle says when it is not; then any minimising normal
+  is accepted and the depth must still match). Reason: `f32` against `f64` at these sizes.
+  A case whose separation is within that tolerance of the pair margin is not used for the
+  "no point" rule.
+- Catches: bounding spheres or AABBs used as the shape; a normal pointing the wrong way.
+- Negative check: N-oracle with a bounding-sphere model.
+
+**AT-06-02. Manifolds and feature IDs** (G6.2)
+- Setup: face on face, edge on face and edge on edge, for boxes and hulls.
+- Step and platforms: no stepping; all four.
+- Ranges: sizes as AT-06-01; random poses; for the stability part, the pair is moved by
+  less than 1 mm and 0.1 degree.
+- Expected: face contacts give 3 or 4 points whose convex hull covers at least 90% of the
+  true contact polygon's area (the oracle clips in `f64`); every point is within 1e-4 m of
+  both surfaces' contact region; point count never above 4. Stability: after the small
+  move the same feature IDs come back for at least 95% of the points.
+- Tolerance: the 90%, 1e-4 m and 95% above [PROPOSED]. Reason: four points cannot cover
+  every polygon exactly; 1e-4 m is `f32` rounding at these sizes; an ID may change when a
+  clip edge is crossed.
+- Catches: one point where four are needed (CLAUDE.md rule 1); IDs from array position.
+- Negative check: N-mutation: keep only the deepest point: this test and AT-09-01 fail.
+
+**AT-06-03. Non-convergence is detected** (G6.3)
+- Setup: the narrow-phase functions called directly, under a wall-clock guard.
+- Step and platforms: no stepping; all four.
+- Ranges: 1e6 random and adversarial pairs (near-degenerate, huge size ratios, subnormal
+  sizes).
+- Expected: every call returns within the documented iteration limit; a result that did
+  not converge is flagged and counted; no panic; no endless loop.
+- Tolerance: none. The limits are counts.
+- Catches: `loop {}` without a limit; a silent "no contact" on failure.
+- Negative check: the set must contain cases that reach the limit (the engine's own counter
+  is above zero), or the test fails as too easy. N-mutation: return "no contact" at the
+  limit; the count check must fail.
+
+**AT-06-04. Far from the origin and large ratios** (G6.4)
+- Setup: the scenes of AT-06-01, moved away from the origin.
+- Step and platforms: no stepping; all four.
+- Ranges: 1, 100, 1,000 and 4,000 m from the origin.
+- Expected: the same results as at the origin.
+- Tolerance: `4 ulp(distance from origin)` + the AT-06-01 tolerance. Reason: the limit is
+  stated, not hidden: at 4,000 m one `f32` step is 0.24 mm.
+- Catches: contact maths done in world coordinates, which loses the small digits far out.
+- Negative check: N-oracle: a model that subtracts world coordinates in `f32` must fail at
+  4,000 m.
+
+**AT-06-05. Shape casts and closest points** (G6.5)
+- Setup: every shape pair, queried as pure functions.
+- Step and platforms: no stepping; all four.
+- Ranges: 1e4 random casts and closest-point queries per pair; sizes as AT-06-01; cast
+  lengths 0.01 to 100 m.
+- Expected: (fix run, review finding R17; unreviewed) closest points and separation from
+  the distance oracle. Time of first touch from the oracle's cast rule (section 1): the
+  least distance along the cast, then the first time the distance is 0.
+- Tolerance: first touch within 1e-3 of the cast length; closest points within 1e-4
+  relative + 2e-5 m; where the oracle says the closest pair is not unique, only the
+  distance is compared. Reason: the cast stops at a small target gap, not at exact
+  contact. For the same reason a cast that misses by less than that target gap may be
+  reported as a hit or as a miss; the test counts these cases and does not judge them.
+- Catches: a cast that steps in fixed increments and jumps over thin shapes.
+- Negative check: N-oracle: a cast model with 20 fixed steps must be rejected.
+
+**AT-06-06. Symmetry and frame independence** (found missing)
+- Setup: every pair of AT-06-01, evaluated twice.
+- Step and platforms: no stepping; all four.
+- Ranges: as AT-06-01; the common rigid motion is a random rotation and a shift up to 10 m.
+- Expected: swapping A and B gives the opposite normal and the same depth and points;
+  moving both shapes by the same rigid motion changes nothing.
+- Tolerance: 4 ulp of the largest coordinate, plus the AT-06-01 tolerance. Reason: only
+  rounding may differ.
+- Catches: a code path for (A, B) that differs from (B, A); dependence on world axes.
+- Negative check: N-mutation: flip the normal in one pair kind's swapped path.
+
+### Phase 7. Static meshes and compounds
+
+**AT-07-01. Mesh collision against the oracle** (G7.1)
+- Setup: meshes: a flat grid, a ramp, stairs, a room with a corridor, random terrain.
+  Shapes: sphere, box, capsule, hull.
+- Step and platforms: no stepping; all four.
+- Ranges: 2 to 20,000 triangles; triangle size 0.05 to 5 m; shape sizes as AT-06-01.
+- Expected: per-triangle results equal the convex oracle on that triangle.
+- Tolerance: as AT-06-01. Reason: a triangle is a convex shape like the others.
+- Catches: a mesh replaced by its bounding box or by a height field; missed triangles in
+  the mesh's tree.
+- Negative check: N-oracle: a model that tests only the triangle nearest the shape's
+  centre must be rejected.
+
+**AT-07-02. No bump on a seam** (G7.2)
+- Setup: a flat floor of triangles with seams in every direction; a box, a sphere and a
+  capsule slide or roll over it.
+- Step and platforms: defaults; all four.
+- Ranges: speed 0.5 to 20 m/s; direction any; friction 0 to 1; triangle size 0.05 to 5 m.
+- Expected: (fix run, review finding R17; unreviewed: the first text compared the sphere
+  and the capsule only with the same engine on a flat box) a formula for each body. The
+  sliding box: `v(t) = v0 - mu g t` until it stops. The sphere and the capsule are
+  launched rolling without slipping (spin `v0 / r`; the capsule about its own axis, moving
+  across it), so their speed stays constant at `v0` for any friction. For all three the
+  height of the centre stays constant. The run on one large flat box (the same engine,
+  the same step) is kept as a second comparison.
+- Tolerance: [PROPOSED] after the first 0.5 s the height of the centre varies by less than
+  1 mm over the run, and never differs by more than 1 mm from the flat-box run; speed
+  along the path never differs by more than 1% of `v0` from the formula, nor from the
+  flat-box run; no spin appears on the sliding box (below 0.01 rad/s). Reason: a bump
+  that a player could see or feel is larger than this. The numbers are those of the first
+  text; what they are compared with is new.
+- Catches: per-triangle normals at inner edges.
+- Negative check: N-mutation: turn the edge rule off.
+
+**AT-07-03. Compounds** (G7.3)
+- Setup: a body with 2 to 6 child shapes against every shape kind.
+- Step and platforms: no stepping for the contact part; defaults for a 300-tick drop; all
+  four.
+- Ranges: children as AT-03-02; poses as AT-06-01.
+- Expected: the contacts of the compound equal the union of its children's (oracle per
+  child); mass properties as AT-03-02.
+- Tolerance: as AT-06-01 and AT-03-02.
+- Catches: a compound collided as its convex hull or bounding box; a child left out.
+- Negative check: N-oracle: the convex hull of the children in place of the compound must
+  be rejected (an L-shaped compound has an empty corner).
+
+**AT-07-04. Assets by ID and content hash** (G7.4)
+- Setup: a world that references a mesh asset; its portable image.
+- Step and platforms: no stepping; all four.
+- Ranges: meshes of 2 to 100,000 triangles; the changed copy differs in one vertex by one
+  `f32` step.
+- Expected: the image loads only when the same ID and hash are registered. Missing:
+  `AssetMissing`. Same ID, one vertex changed: `AssetMismatch`. The world is unchanged in
+  both cases.
+- Tolerance: none.
+- Catches: a snapshot that silently binds to different geometry.
+- Negative check: N-mutation: compare the ID only; the changed-vertex case must fail.
+
+**AT-07-05. Asset capacity and creation limits** (BRIEF section 9, "push each limit";
+`ARCHITECTURE.md` 8; added in the fix run for review finding R20; unreviewed; no gate item
+of its own)
+- Setup: a world with a small asset capacity; hull and mesh data built by the test.
+- Step and platforms: no stepping; all four. The mesh of 2^24 + 1 triangles is built on
+  all four platforms (changed in fix run 2, review 2 finding N9; unreviewed (fix run 2)).
+  Its index list is 201 MB, and the test allocates it, not the engine. The first text
+  left wasm32 out because of that size. That was not a platform reason: wasm32 can
+  address 4 GiB (INFERENCE; whether the CI's wasm host grants 201 MB is UNVERIFIED). If
+  a host refuses the allocation, the test prints "NOT RUN: the host gave no memory for
+  the index list" for that one case, the summary counts it as not run, and it is not a
+  pass. That would be a limit of the CI host, and it is reported as one.
+- Ranges: asset capacity 1 to 64; hulls of 4 to 64 points; point sets of 65 to 256 points
+  that are all corners of their hull (points on a sphere); 3 seeds.
+  **Which points** (fix run 2, N9; unreviewed (fix run 2)): on a sphere of radius 0.5 m,
+  drawn at random, and a point is drawn again when it is nearer than 0.15 rad, seen from
+  the centre, to one already kept. Every point is then at least `R (1 - cos 0.15)` =
+  5.6 mm outside the hull of all the others, because the others lie beyond the cap around
+  it (DERIVED; check script S: 5.62 mm for 64, 65, 128 and 256 points, 3 seeds, at most
+  1,055 draws). The 64-point set that must be accepted is drawn the same way. No
+  document fixes the hull builder's merge tolerance yet; Phase 7 does. This test needs
+  it below 5.6 mm at this size (1.1% of the radius). If Phase 7 chooses a larger one,
+  the spacing here changes with it, in a labeled run. With no spacing rule a point of
+  256 random ones lay 0.28 mm or less outside the hull of the others (script S), so a
+  correct builder with a tolerance of a millimetre could keep fewer than 65 vertices
+  and accept the set.
+- Expected: registering one asset past the asset capacity returns `CapacityExceeded` with
+  the kind and the number needed and changes nothing: the number of assets in use and the
+  hash of every registered ID are the same. After `reserve` with that number the same
+  call succeeds. A point set whose hull has 65 vertices or more returns `InvalidArgument`;
+  64 is accepted. A mesh of 2^24 + 1 triangles returns `InvalidArgument`. In each refused
+  case nothing is registered.
+- Tolerance: none. Reason: refused means unchanged.
+- Catches: an asset table that grows by itself or drops an entry; a hull cut down to 64
+  vertices without saying so (the shape would not be the one the game gave); a triangle
+  index that wraps at 24 bits.
+- Negative check: N-mutation: keep the first 64 points of a hull instead of refusing. The
+  65-point case must fail.
+
+### Phase 8. Solver, friction, bouncing
+
+Gate G8.1 (choose the solver from prototypes) is in section 4.
+
+**Phase 8 must settle the PROVISIONAL items (fix run 4; the user's decisions of
+2026-12-04, D-021; unreviewed (fix run 4)).** The table at the end of section 1 lists
+them, and both name this phase: the stay cases at the corner of AT-08-03's stay range,
+below, and the upper speed bound of AT-10-08 for a box, a capsule and a hull, which is a
+Phase 10 test and is easy to miss from here. The prototypes of gate G8.1 give the
+numbers, the user decides, and `docs/DECISIONS.md` records it. The roadmap is locked and
+has no line for this; the reminder is also in `docs/STATUS.md` and in D-021.
+
+**A third PROVISIONAL item, added in fix run 6 (the user's decision of 2026-12-04, D-023,
+point 2; unreviewed (fix run 6)).** The table now has three rows, and the third names
+this phase as well: a group of AT-08-03's stay cases, in runs at 60 Hz ticks (the tallest
+boxes on shallow slopes near the end of the stay range; the test below defines it). Phase
+8 must settle it like the other two. The reminder is also in `docs/STATUS.md` and in
+D-023.
+
+**AT-08-01. Sliding sphere starts to roll** (G8.2)
+- Setup: a sphere set sliding on flat static ground with no spin; gravity 9.81.
+- Step and platforms: defaults (section 1); all four.
+- Ranges: v0 1 to 10 m/s; mu 0.1 to 0.9; r 0.05 to 0.5 m; direction any; restitution 0;
+  rolling resistance off.
+- Expected: rolls without slipping at `v = 5 v0 / 7`, at `t = 2 v0 / (7 mu g)`, after
+  `d = 12 v0^2 / (49 mu g)` (check script section E).
+- Tolerance: v within 1% + `mu g h`; t within 2 ticks; `d` between `d - 2% - v0 h / 7`
+  and `d + 2% + 5 v0 h_tick / 7`. Reason: friction acts in whole steps.
+  **The tick term on `d` (fix run 3, open point O-2; the user's decision of 2026-12-03,
+  D-020; unreviewed (fix run 3)).** Before, this read "d within 2%": `v` and `t` each had
+  a term for the step and `d` had none. DERIVED:
+  1. While it slides, the sphere slows at `mu g` and the slip of its contact point
+     shrinks at `7 mu g / 2`. The slip ends at `t* = 2 v0 / (7 mu g)`, after the distance
+     `d`. From then on the sphere rolls at `5 v0 / 7`.
+  2. The test reads the sphere at tick ends only. The place is read at the end of the
+     first tick that finds the slip gone. That is at `t* + tau` with `0 <= tau < h_tick`:
+     never before `t*`, and less than one tick after it.
+  3. During `tau` the sphere rolls on at `5 v0 / 7`. So the place that is read is up to
+     `5 v0 h_tick / 7` beyond `d`, and for this reason never short of it. Hence this
+     term is on the far side only.
+  Its size at 60 Hz is `0.477 mu / v0` of `d` (`v0` in m/s): 43% at `v0` 1, `mu` 0.9 and
+  0.48% at `v0` 10, `mu` 0.1. Check script R (one sphere on one contact point; the 8
+  corners of the ranges and 300 random cases, at 60 and at 120 Hz): with no term a
+  correct sphere is outside the 2% in 128 of 308 cases at 60 Hz (worst 36.2%) and in 65
+  of 308 at 120 Hz (worst 17.0%); the slip is seen to end 0.006 to 0.997 ticks after
+  `t*`; with the term every sphere is inside, the far side at most 0.87 of its limit.
+  **What the term costs, stated:** where `mu / v0` is large the far side is wide (up to
+  45% beyond `d` at `v0` 1, `mu` 0.9), so there this limit shows little. The negative
+  checks below are caught by the speed limit, which did not change.
+  **The step term on the near side (fix run 4; the user's decision of 2026-12-04, D-021,
+  point 3; unreviewed (fix run 4)).** Until fix run 4 the near side was `d - 2%` with no
+  term, and this field said that a second term "was not ordered and is not added".
+  DERIVED:
+  1. In one step the solver first takes `mu g h` off the sphere's speed and then moves
+     the sphere with the new speed (`MATH.md` 8.5: the solve comes before "integrate
+     positions"). `h` is the substep (section 1).
+  2. After `n` steps of sliding the sphere has covered the sum of `(v0 - k mu g h) h`
+     for `k` from 1 to `n`. With `t = n h` that is `v0 t - mu g t^2 / 2 - mu g h t / 2`.
+     The analytic path is `v0 t - mu g t^2 / 2`, so the sphere is `mu g h t / 2` behind
+     it.
+  3. The lag grows only while the sphere slides: a sphere that rolls keeps its speed,
+     and a constant speed is stepped exactly. It slides for `t* = 2 v0 / (7 mu g)`, so
+     the lag ends at `mu g h t* / 2 = v0 h / 7`, or a little less where the slip ends
+     inside a step.
+  4. The place is read at `t* + tau` with `tau >= 0` (step 2 of the tick term), where
+     the analytic path is at `d` or beyond it. So the place that is read is at most
+     `v0 h / 7` short of `d` for this reason, and never beyond it. Hence this term is
+     on the near side only.
+  Its size is `h / (5 h_tick)` of the tick term: a twentieth at 4 substeps. At 60 Hz and
+  4 substeps it is `0.0238 mu / v0` of `d` (`v0` in m/s): 2.15% at `v0` 1, `mu` 0.9 and
+  0.024% at `v0` 10, `mu` 0.1. Why it was needed: at the largest `mu / v0` in these
+  ranges at which the slip can end right at a tick end (0.874 s/m: `v0` 1.03, `mu` 0.9,
+  at 60 Hz) nothing is added on the far side and the lag is 2.08% of `d`, more than the
+  2% alone. A sphere that shows all of it was outside the limit by 0.08% of `d`. Check
+  script R: the sum of step 2 and its closed form agree to rounding; the modelled
+  sphere is 1.86% short at that place, the limit there is now 4.08% of `d`, and the
+  sphere uses 0.46 of it; over the 308 cases at 60 and at 120 Hz the near side is at
+  most 0.15 of its limit, and the far side 0.87 as before.
+  **What this term costs, stated:** the near side is wider by up to 2.15% of `d` at
+  60 Hz and 4 substeps, and by up to 8.6% with one substep, where `h` is the whole
+  tick. It is not as wide as the far side: a sphere that stops one tick of rolling
+  short of `d` at that place is 41.7% short and is still rejected.
+  "The slip is gone" has no number in this test. In the model it is a slip speed under
+  `1e-6 v0`: the stick branch of `MATH.md` 9.1 takes the slip out whole, so it is zero
+  but for rounding.
+- Catches: a wrong or missing inertia, friction with no torque.
+- Negative check: N-oracle with a hoop's inertia `m r^2` (it gives `v = v0 / 2`) and with a
+  friction model that applies no torque (the sphere stops). Both must be rejected.
+
+**AT-08-02. Sphere on an incline** (G8.2; BC-06)
+- Setup: a sphere released at rest on a static incline; gravity 9.81.
+- Step and platforms: defaults; all four.
+- Ranges: slope `theta` 5 to 50 degrees; r 0.05 to 0.5 m. No-slip cases: static mu at least
+  1.3 times `2 tan(theta) / 7`. Slipping cases: kinetic mu 0.2 to 0.8 times
+  `2 tan(theta) / 7`, and static mu equal to the kinetic value.
+- Expected: no slip: `a = 5 g sin(theta) / 7`. Slipping: `a = g (sin - mu_k cos)` and
+  angular acceleration `5 mu_k g cos / (2 r)` (`MATH.md` 9.8). Added in the fix run
+  (review finding R13; unreviewed): in the same window the distance of the sphere's centre
+  from the incline stays constant.
+- Tolerance: 1%, measured between 0.5 s and 2 s. Reason: for a constant force the speed
+  gained per step is exact, so what is left is the solver's own error; the window skips
+  the first 0.5 s, while the contact settles. [PROPOSED] The distance varies by less than
+  0.5 mm. Reason: nothing changes the load on a rolling ball, so its rest depth is
+  constant; a contact anchor fixed on the ball's surface reads a gap of up to 12 mm in
+  one tick at 3 m/s (`MATH.md` 8.4), and a ball that carries no load for a tick falls
+  `g h_tick^2 / 2` = 1.4 mm.
+- Catches: friction with no torque (`a = g sin`, 40% high); a hoop's inertia (`a = g sin / 2`,
+  30% low); a sphere that slips when it should grip; a rolling ball that hops because its
+  contact anchor turned away with it.
+- Negative check: N-oracle with `a = g sin / 2` and with `a = g sin`. Both must be rejected.
+  N-mutation: store a sphere's contact anchor as a point of its surface fixed in the body.
+  The distance rule must then fail for the faster cases.
+
+**AT-08-03. Box on an incline** (G8.2; BC-07)
+- Setup: a box placed at rest, face down, on a static incline; gravity 9.81. Three kinds of
+  case: it stays, it slides, it tips.
+  **The start, stated in fix run 3 (open point O-1; the user's decision of 2026-12-03,
+  D-020; unreviewed (fix run 3)).** The box is created with zero velocity, its base
+  parallel to the incline and `LINEAR_SLOP` (2 mm) inside the surface. At that depth the
+  soft row of `MATH.md` 8.4 has no bias, so the box is neither dropped onto the incline
+  nor pushed out of it. In a stay case and in a slide case the first 0.5 s are
+  **settling**: the same 0.5 s that AT-08-02's window skips. Why the depth has to be
+  stated (check scripts R and U, a model): placed touching, 1 mm deep or 1 mm above the
+  surface, the box sinks to its rest depth. That alone moves every one of 43 modelled
+  stay cases by 1 mm or more. Some of the boxes also slide while they sink: along the
+  incline 0 to 30 of the 43 move 1 mm or more, depending on the depth and on how the
+  normal row is read; the largest move in the settling is 273 mm, and up to 8 of the 43
+  never stop.
+  (Corrected in fix run 5, review 3 finding m4; unreviewed (fix run 5). This read "the
+  box sinks to its rest depth and slides while it sinks", of every box, with "by up to
+  275 mm" and "up to 9 of the 43". The count behind it was in three dimensions, so
+  sinking alone counted, and nothing tested the sliding. The numbers above are for
+  `MATH.md` 9.1 as it is now; with the rule of fix run 4 they were 0 to 31, 275 mm and
+  9.)
+- Step and platforms: defaults; all four.
+- Ranges: slope 5 to 50 degrees; base `b` 0.2 to 2 m, height `c` with `b / c` at least 1.5
+  times both `tan(theta)` and `mu_k` (so it does not tip). Stay cases: `tan(theta) <= 0.9
+  mu_s`. Slide cases: `tan(theta) > 1.1 mu_s`. `mu_k` is 0.5 to 1 times `mu_s`.
+  (Fix run 5, review 3 finding m1; unreviewed (fix run 5). The stay range read
+  `tan(theta) < 0.9 mu_s`. Read to the letter, that left the value `tan(theta) = 0.9
+  mu_s` outside the range, while section 1 has every test include the corner values of
+  its ranges and the PROVISIONAL line below is defined at that value. The value belongs
+  to the range: a stay case may have `tan(theta) = 0.9 mu_s`, and section 1 has it
+  drawn. No case was taken out and no limit changed. Cases with that value which are
+  not at the corner of all three ranges are judged like every other stay case.)
+  Tipping cases (found missing): `b / c` from 0.3 to 0.8 times `tan(theta)` and high
+  friction, drawn only where the pivot equation of `MATH.md` 9.8 reaches 0.5 rad/s within
+  1 s. (Changed in the fix run, review finding R15, unreviewed: as first written a
+  correct box could not pass in part of the ranges. At 5 degrees with a 2 m base the box
+  is 28.6 m tall and reaches 0.025 rad/s in 2 s; 116 of 720 grid cases were like that.
+  482 of the 720 qualify under the new rule. The 0.5 rad/s and the 2 s are unchanged.)
+- Which side is `b` (approval run, 2026-12-05; review 5, finding n3; wording only;
+  unreviewed (approval run)): the Ranges line does not say that the base is square, and
+  it need not be. If the two sides of the base differ, **`b` is the smaller one**,
+  wherever this test writes `b`: in `b / c` of the Ranges line, at the corner
+  (`b / c = 1.5 tan(theta)`) and in the tallest allowed height
+  `b / (1.5 max(tan(theta), mu_k))` of the group below. That is how the models behind
+  every count in this test used it. The project's check script draws each side of the
+  base on its own from 0.2 to 2 m, turns the box by any angle about the incline's
+  normal, and takes the smaller side for the height (`incline_cases`, `incline_band`,
+  `in_o1_group`); review 5's model ran the same cases with the same rule. A test that
+  took the longer side would allow a taller box and would put other cases in the
+  group. No range changed: this states what the Ranges line left open.
+- Expected: stays: during the settling the box's centre of mass moves less than 1 mm from
+  where it was placed, and during the 5 s after the settling less than 1 mm from where
+  it was when the settling ended. A move is the distance between the two places of the
+  centre of mass, in any direction. Slides: `a = g (sin - mu_k cos)`, measured between
+  0.5 s and 2 s. Tips: the box tips over: its angular speed passes 0.5 rad/s within 2 s
+  of the start. (Fix run 3; unreviewed (fix run 3). Before, the stay rule read "moves
+  less than 1 mm in 5 s", from the placing, and `a` had no window.)
+- Tolerance: the 1 mm above, for the settling and again for the 5 s after it; `a` within
+  2%. Reason: settling into the soft contact moves a box by a fraction of a millimetre
+  (`MATH.md` 8.3), and a box that creeps moves far more in 5 s; 2% as in AT-08-02, with
+  one more percent for the four contact points.
+  Fix run 3 (unreviewed (fix run 3)): the settling has a limit of its own because a box
+  could otherwise slide any distance in its first 0.5 s and then pass. It is the same
+  1 mm and not a new number. **What "settles first" costs, stated:** a box can now be up
+  to 2 mm from its placing after 5.5 s, where the text before allowed 1 mm after 5 s. In
+  the model the 43 random stay cases move at most 0.43 mm in the settling and 0.014 mm
+  in the 5 s after it. With the test as it was they moved at most 0.26 mm along the
+  incline in 5 s. So the model does not need the second millimetre; a rule with one 1 mm
+  from the placing over the whole 5.5 s is the stricter option and is in D-020.
+  Decided in fix run 4 (the user, 2026-12-04, D-021, point 4; unreviewed (fix run 4)):
+  the two 1 mm limits stay as written. The stricter option is not taken.
+- Catches: no static friction (the box creeps); one coefficient used for both; a box that
+  cannot tip because its normal force always acts at the centre.
+- Negative check: N-oracle with a kinetic-only friction model (the stay cases with
+  `mu_k < tan(theta)` then slide) and with a point-mass model (it never tips). Both must be
+  rejected. Added in fix run 3 (unreviewed (fix run 3)): N-oracle with a box that slides
+  5 mm down the incline in its first 0.5 s and then does not move. It must be rejected,
+  by the limit on the settling.
+- Open after fix run 3, and still open after fix run 5 (rewritten in fix run 5;
+  unreviewed (fix run 5)): O-1, section 10 item 13. All numbers are from a model, check
+  scripts R and U; no engine.
+  With the friction rule of fix runs 2 to 4: 0 of 43 random stay cases failed; at the
+  corner of the stay range (`tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s`,
+  `b / c = 1.5 tan(theta)`) 10 of 60 boxes slid away at 60 Hz, 33 of 240 on four sets,
+  8 of 240 at 120 Hz; and review 3 found what those 43 cases had missed: 6 of 40 stay
+  cases with `tan(theta)` from 0.85 to 0.9 of `mu_s` failed at 60 Hz and 6 of 40 at
+  120 Hz, at any `mu_k` (finding M1).
+  With `MATH.md` 9.1 as the user had it rewritten on 2026-12-04 (D-022): the review's
+  40 cases all hold, at both rates. The dense sweep the user ordered, 950 stay cases,
+  each at 60 Hz and at 120 Hz: **at 120 Hz 0 of 950 fail; at 60 Hz 11 of 950 fail.** By
+  where they are: 0 of 350 random cases over the whole range and over the band 0.85 to
+  0.9; 1 of 100 with `tan(theta) = 0.9 mu_s`; 2 of 40 with the box as tall as the range
+  allows (`b / c` at its limit) and `tan(theta)` from 0.85 to 0.9 of `mu_s`; 0 of 220
+  on the other face, on the three edges and with the tallest box below the band; 8 of
+  240 at the corner. Six of the 11 slide away for good. The other five move 1.0 to
+  1.2 mm in the settling and then hold. Every failing box is within 6% of the tallest
+  the range allows and stands on a slope under 19 degrees.
+  **No limit of this test was widened and no case was removed to hide that.** As this
+  test and `MATH.md` 9.1 to 9.3 stand, the model says the engine as specified passes
+  this test at 120 Hz and fails it at 60 Hz for a few of the tallest boxes near the end
+  of the stay range: at the corner, where the line below applies, and in 3 of 710
+  modelled cases off the corner, which are judged.
+  **Counted again in fix run 6 (review 4, finding m1; the user's decision of 2026-12-04,
+  D-023, point 2; unreviewed (fix run 6)).** The model behind the paragraph above read
+  a box corner's depth with the rotation the box had at the start of the tick.
+  `MATH.md` 8.4 says "each substep the separation is recomputed from the current
+  poses". Review 4 found the difference; the model now reads the depth as 8.4 writes
+  it. The same 950 cases then give: **at 120 Hz 0 of 950 fail; at 60 Hz 5 of 950
+  fail.** By where they are: 1 of 100 with `tan(theta) = 0.9 mu_s`; 1 of 40 with the
+  box as tall as the range allows and `tan(theta)` from 0.85 to 0.9 of `mu_s`; 3 of
+  240 at the corner; 0 of 570 in the other rows. Two of the 5 slide away for good; the
+  other three move 1.0 to 1.2 mm in the settling and then hold. The 11 of 950 above
+  was the older reading's count; with it the same model still gives 11. Neither
+  count is an engine's.
+  The 5 share what the user's group names: 60 Hz ticks, a height of at least 0.94 of
+  the tallest the range allows, a slope under 19 degrees and `tan(theta) / mu_s` above
+  0.86. Of the 950 modelled cases 121 are in that group. Outside it 0 of 829 fail at
+  60 Hz. The second PROVISIONAL line below marks the group. **No limit of this test
+  was widened and no case was taken out of a range.**
+- PROVISIONAL (fix run 4; the user's decision of 2026-12-04, D-021, point 2; unreviewed
+  (fix run 4)): **the stay cases at the corner of the stay range.** These are the stay
+  cases with all three of `tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s` and
+  `b / c = 1.5 tan(theta)`, at any slope and base: each of the three at the limit of
+  its range. It is the corner the model was run at, and section 1 has every test
+  include the corner values of its ranges. For these cases the stay rule is measured
+  and reported: how many move 1 mm or more in the settling or in the 5 s after it, and
+  the largest move. Such a box is not a failure of this test, and a corner box that
+  stays is not a pass that anything is claimed from (section 1, "PROVISIONAL limits and
+  cases"). The corner is left as a **known limit** (O-1): in the model 10 of 60 such
+  boxes slide away at 60 Hz. **Not changed in fix run 4, as the user ordered then:** the
+  stay range is not narrowed, so every other stay case is judged in full, however near
+  the corner it is; no rule of `MATH.md` 9.1 to 9.3 changed; option (b) of D-018 is not
+  written out.
+  (Fix run 5; the user's decision of 2026-12-04, D-022; unreviewed (fix run 5). The
+  last two points of that order were replaced by the user: the rule at the limit of
+  `MATH.md` 9.1 is now option (b) of D-018, written out with a fixed number of steps.
+  The stay range is still not narrowed. With the new rule 8 of 240 corner boxes fail
+  at 60 Hz in the model, 5 of them sliding away, and 0 of 240 at 120 Hz. The user's
+  condition for removing this line and the row in section 1 was a dense sweep with 0
+  failures. The sweep shows 11 of 950 at 60 Hz. So this line and the row stand, and
+  fix run 5 marked nothing else PROVISIONAL.)
+  **Phase 8 revisits it** with the prototypes of gate G8.1 and the solver it chooses.
+  The user then decides whether the corner cases are judged, and by which rule;
+  DECISIONS.md records it, and this line and the row in section 1 are removed. This
+  test is run at the Phase 8 gate, so that has to happen before that gate is reported.
+- PROVISIONAL (fix run 6; the user's decision of 2026-12-04, D-023, point 2; unreviewed
+  (fix run 6)): **at 60 Hz ticks, the stay cases of the group that fails in the model.**
+  A stay case is in the group if all three hold:
+  1. its height `c` is at least 0.94 of the tallest height the stay range allows for
+     it. The Ranges line asks for `b / c` at least 1.5 times both `tan(theta)` and
+     `mu_k`, so the tallest allowed height is `b / (1.5 max(tan(theta), mu_k))`. This
+     is "box height within 6% of the tallest allowed";
+  2. its slope is under 19 degrees;
+  3. `tan(theta) / mu_s` is above 0.86.
+  In a run at 60 Hz ticks the stay rule is measured and reported for these cases: how
+  many move 1 mm or more in the settling or in the 5 s after it, and the largest move.
+  Such a box is not a failure of this test, and one that stays is not a pass that
+  anything is claimed from (section 1, "PROVISIONAL limits and cases"). **In a run at
+  120 Hz ticks the same cases are judged in full.** Every stay case outside the group
+  is judged at both rates, however near the group it is.
+  Why this group: it is where the model fails, counted with the contact depth read as
+  `MATH.md` 8.4 writes it: 5 of 950 stay cases at 60 Hz, all 5 in the group, 0 of 829
+  outside it, 0 of 950 at 120 Hz (check script U). The three numbers of the group
+  (6%, 19 degrees, 0.86) are the user's. They were read off the failing cases of the
+  model; they are not derived. The group is wider than the cases that fail: 121 of
+  the 950 modelled cases are in it and 116 of those stay.
+  (Approval run, 2026-12-05; review 5, finding n3; wording only; unreviewed (approval
+  run). Two of the five failing cases sit at the group's edges. Case C[94] has a
+  height of 0.94298 of the tallest allowed: 0.003 inside the edge at 0.94. Case D2[15]
+  has `tan(theta) / mu_s` = 0.8659: 0.006 inside the edge at 0.86. The names are the
+  model script's, a row of its sweep and an index in it (check script U). "Within 6%"
+  stands as "at least 0.94 of the tallest allowed height, the boundary included"; the
+  user approved that reading on 2026-12-05 (D-023). Read the other way, as "the
+  tallest allowed is at most 1.06 times the height" (`c` at least 0.9434 of the
+  tallest), C[94] would be outside the group: a judged case that fails in the model.
+  With edges this close, an engine may fail a judged case just outside the group.
+  That would be reported as a failure.)
+  It overlaps the line above. A corner case with a slope under 19 degrees is in both
+  at 60 Hz. A corner case on a steeper slope, or in a run at 120 Hz, is PROVISIONAL
+  by the line above only; D-023 did not change that line. In the model no such case
+  fails any more (0 of 240 corner boxes at 120 Hz; at 60 Hz the 3 that fail have
+  slopes under 13 degrees).
+  **Phase 8 settles it** with the prototypes of gate G8.1 and the solver it chooses:
+  the user decides whether these cases are judged at 60 Hz, and by which rule;
+  DECISIONS.md records it, and this line and its row in section 1 are removed. This
+  test is run at the Phase 8 gate, so that has to happen before that gate is reported.
+  Nothing else in this test is PROVISIONAL.
+
+**AT-08-04. Friction is the same in every direction** (G8.2; BC-11)
+- Setup: a box slides on flat ground from speed v0 until it stops; ground and box are
+  rotated by a random yaw.
+- Step and platforms: defaults; all four.
+- Ranges: v0 1 to 10 m/s; mu 0.1 to 0.9; direction 0 to 360 degrees in 15 degree steps and
+  random.
+- Expected: `d = v0^2 / (2 mu g)`, a straight path.
+- Tolerance: d within 1% + `v0 h`; sideways drift under 0.5% of d. Reason: the stop is
+  noticed in whole steps, which is up to `v0 h` of travel; friction opposes the velocity,
+  so a steady drift to one side is an error.
+- Catches: per-axis clamping (stops 29% short at 45 degrees; check script section E).
+  Added in fix run 2 (review 2, finding N1; unreviewed (fix run 2)): an impulse at the
+  limit that does not oppose the slip. The rule of D-018 as first written (the solved
+  vector scaled to the limit) lets a cube slide 6.4% too far along a face axis and a thin
+  box drift 19% of its path sideways at 30 degrees (check script R: 54 of 63 modelled
+  runs outside these limits; 0 of 63 with the rule of fix runs 2 to 4). The limits above
+  are unchanged.
+  Fix run 5 (the user's decision D-022; unreviewed (fix run 5)): `MATH.md` 9.1 now has
+  the exact law for one point at the limit, the impulse that opposes the slip it leaves.
+  The same 63 runs in check script U: 0 outside these limits, largest distance error
+  0.44 of the tolerance, largest sideways drift 0.095 of its limit (0.29 with the rule
+  of fix runs 2 to 4). What this test catches is unchanged, and so are its limits.
+  Fix run 6 (review 4, finding m1; unreviewed (fix run 6)): those two numbers were
+  counted with a box corner's depth read with the rotation of the tick start. Read as
+  `MATH.md` 8.4 writes it, the same 63 runs give 0 outside these limits, largest
+  distance error 0.43 of the tolerance, largest sideways drift 0.125 of its limit. The
+  limits are unchanged.
+- Negative check: N-oracle with a per-axis friction model. Added in fix run 2 (unreviewed
+  (fix run 2)): N-oracle with the model that scales the solved vector to the limit, at
+  5 m/s with `mu` 0.5: a cube of 0.5 m sliding along a face axis (`d` 6.4% long) and a
+  box of 1 x 0.2 x 0.5 m sliding at 30 degrees to its long side (19% of `d` sideways).
+  Both must be rejected.
+
+**AT-08-05. Friction stays inside the cone** (G8.3)
+- Setup: every scene of this phase; every contact point at every tick, read through the
+  debug contact view.
+- Step and platforms: those of each scene; all four.
+- Ranges: those of each scene.
+- Expected: `|j_t| <= mu j_n` at every point (`MATH.md` 9.1).
+- Tolerance: a factor `(1 + 1e-5)` on the right-hand side. Reason: the clamp scales a
+  vector in `f32`; 1e-5 is about 100 ulp.
+- Catches: a box clamp (up to 1.414 times the limit on a diagonal); no clamp.
+- Negative check: N-oracle: contact records from a per-axis clamp model must be rejected.
+  The run must also contain points at the edge of the cone (within 1% of it), or the test
+  fails as too easy.
+
+**AT-08-06. Bounce** (G8.2; BC-08)
+- Setup: a sphere, no spin, dropped from height H onto static ground.
+- Step and platforms: tick 1/60 to 1/240, default substeps; all four.
+- Ranges: H 0.5 to 10 m; e 0.2 to 1; 500 heights per tick rate for the convergence part.
+- Expected: energy per unit mass just after the bounce (`v^2 / 2 + g y`) is `e^2 g H`.
+  The mean **absolute** error, the mean of `|E - e^2 g H|` in J/kg over the 500 heights,
+  must halve when the tick halves (ratio 0.35 to 0.65). ("Absolute", and the unit, added
+  in fix run 2, review 2 finding N6; unreviewed (fix run 2). A swept ball lands too fast
+  and a ball caught by its contact row too slow, so the errors have both signs. In the
+  check script with the sweep, a correct ball gives 0.424 and 0.557 for this mean, and
+  0.409 to 0.550 over ten other sets of heights. The signed mean gives 0.233 and -0.438.
+  The mean of the errors divided by `e^2 g H` gives 0.464 and 0.709. Both of those fail
+  a correct ball, so neither is what this test means.)
+- Tolerance: `e^2 (1.5 g h_tick sqrt(2 g H) + (g h_tick)^2) + g * LINEAR_SLOP`
+  (changed in the fix run, review finding R6). Reason: the engine reads the approach
+  speed at the start of the tick in which the ball lands (`MATH.md` 9.6), up to
+  `1.5 h_tick` before the true impact, so that speed is up to `1.5 g h_tick` too low.
+  The last term is the height error of a ball resting inside the contact slop (2 mm
+  proposed). In the check script a model of the rule with 1, 2, 4 and 8 substeps stays
+  inside the first part in 4,000 runs (largest ratio 0.989). (Fix run 2, review 2 finding
+  N2, unreviewed (fix run 2): that model had a contact row in every tick. With the margin
+  and the sweep of `MATH.md` 10 in the model, a swept ball lands up to `0.875 g h_tick`
+  FASTER than `sqrt(2 g H)`; the error then has the other sign and is still inside the
+  first part, largest ratio 0.969 in 11,498 runs. The tolerance is unchanged.) The first
+  text wrote the
+  tolerance with the substep, which the spec'd engine fails, and added `g` times 25 mm,
+  which let a ball that does not bounce pass at e = 0.2 and H = 0.5 m.
+- Catches: restitution taken from the speed after the solve; a wrong power of `e`; no
+  bounce at all.
+- Negative check: N-oracle with a rebound of `sqrt(e) v` (in the check script it falls
+  outside the first part of the tolerance 6 to 28 times over), and with a ball that does
+  not bounce (outside the whole tolerance at least 3.8 times over at every corner of the
+  ranges).
+
+**AT-08-07. Head-on collision, any masses** (G8.2; BC-09)
+- Setup: two spheres approach each other on one line; no gravity.
+- Step and platforms: defaults; all four.
+- Ranges: masses 0.1 to 100 kg; speeds 0 to 20 m/s; e 0 to 1; equal and unequal radii,
+  0.05 to 1 m. Two limits on the draw (fix run, review finding R6): the closing speed at
+  least 2 m/s, twice `RESTITUTION_SPEED`, because slower impacts do not bounce by design
+  (AT-08-14); and each sphere's travel per tick at most `0.4 r`, so that the pair meets
+  inside the discrete envelope without being marked as bullets.
+- Expected: the two formulas of `MATH.md` 9.7; with equal masses and e = 1 the spheres
+  exchange velocities.
+- Tolerance: 1e-3 of the closing speed. Reason: one solver pass leaves a residual;
+  restitution uses the speed before the solve.
+- Catches: restitution applied to each body's own speed; a response that ignores the
+  masses; momentum not kept.
+- Negative check: N-oracle with the equal-mass rule used for unequal masses. It must be
+  rejected whenever the masses differ by more than 1%.
+
+**AT-08-08. Momentum** (G8.2; BC-13)
+- Setup: 2 to 50 bodies of all shapes collide; no gravity, no static or kinematic body, no
+  user force. The test adds up the momentum itself, from the public state and from the
+  mass properties of AT-03-02's oracle.
+- Step and platforms: defaults; all four.
+- Ranges: 2 to 50 bodies; masses 0.1 to 100 kg; speeds up to 10 m/s; 600 ticks.
+- Expected: linear momentum constant; angular momentum about the origin constant.
+- Tolerance: linear: within 16 ulp of the largest term per tick. Angular: within 1e-3 of
+  its largest size over 600 ticks. Reason: contact impulses are equal and opposite at one
+  point, so they add no angular momentum; what remains is position correction and rounding.
+- Catches: an impulse applied at two different points; a correction that adds momentum; an
+  inertia that is not the body's own.
+- Negative check: N-oracle: the same sums over a trace in which one body of each pair
+  received 0.1% more impulse than the other. It must be rejected.
+
+**AT-08-09. Rolling and spinning resistance** (G8.4)
+- Setup: a sphere on flat ground. (a) It rolls without slipping at v0. (b) It spins in
+  place about the vertical at w0.
+- Step and platforms: defaults; all four.
+- Ranges: v0 0.5 to 5 m/s; r 0.05 to 0.5 m; `mu_r` 0.02 to 0.2 with static mu at least
+  `5 mu_r / 7`; w0 1 to 50 rad/s; `rho` 0.005 to 0.05 m.
+- Expected: off (default): the rolling sphere loses less than 0.1% of its speed in 10 s.
+  On: it stops after `7 v0^2 / (10 mu_r g)`; the spinning sphere stops after
+  `I w0 / (mu_s rho m g)` (`MATH.md` 9.5).
+- Tolerance: the 0.1% above; both stopping values within 3%. Reason: nothing takes energy
+  from a sphere rolling on a flat plane, so 0.1% is room for rounding only; the resistance
+  is an impulse limit applied in whole steps, and the stop is noticed up to a step late.
+- Catches: hidden damping (the off case); resistance that is on by default; resistance
+  modelled as damping in proportion to speed.
+- Negative check: N-oracle: a model with velocity damping of 0.001 per second fails the
+  off case (it loses 1% in 10 s); a model that decays in proportion to speed fails the on
+  case.
+
+**AT-08-10. Negative checks for this phase** (G8.5)
+- Setup: a throwaway copy of the engine at the gate review; one change at a time
+  (N-mutations).
+- Step and platforms: those of each named test; one native platform is enough.
+- Ranges: those of each named test.
+- Expected: each change must fail the named test: tangent 2 removed (AT-08-04); cone clamp
+  replaced by a box (AT-08-04, 05); the impulse of a point at the limit put along the
+  solved vector `j*`, that is, the Newton steps of `MATH.md` 9.1 left out
+  (AT-08-04; added in fix run 2, unreviewed (fix run 2); worded for the rule of fix
+  run 5, unreviewed (fix run 5): it read "branch 3 of `MATH.md` 9.1 used in place of
+  branch 2", and 9.1 has no such branches now. The mutated engine is the same one: its
+  impulse at the limit is `L j* / |j*|`); the sphere's inertia replaced by `m r^2`
+  (AT-08-01, 02) and a box's tensor replaced by one number (AT-03-04, AT-08-08); manifold
+  cut to one point (AT-06-02, AT-09-01); restitution applied to resting contacts
+  (AT-08-14).
+- Tolerance: none. A test fails or it does not.
+- Catches: tests that cannot fail.
+- Negative check: this test is the negative check of the others. Its own control: the
+  unchanged copy passes every named test in the same session, or a failure shows nothing.
+
+**AT-08-11. Contact capacity** (G8.6)
+- Setup: a world with a small manifold buffer and a pile that grows until it overflows.
+- Step and platforms: defaults; all four.
+- Ranges: manifold capacity 16 to 65,536; 3 seeds.
+- Expected: as AT-04-04 for the manifold buffer: the step that would overflow returns
+  `CapacityExceeded` with the kind and the number needed; the state hash is unchanged;
+  after `reserve` with that number the same step succeeds and equals a run that had the
+  larger capacity from the start.
+- Tolerance: none. Reason: refused means unchanged, bit for bit.
+- Catches: contacts dropped silently (PROBLEMS.md P23); a partial step.
+- Negative check: N-mutation: drop the manifolds that do not fit.
+
+**AT-08-12. Material combine rules** (found missing)
+- Setup: the slide of AT-08-04 and the bounce of AT-08-06, with a different material on
+  each of the two bodies.
+- Step and platforms: defaults; all four.
+- Ranges: every pair of the four combine modes, in both orders; values 0 to 1.5
+  (restitution at most 1). A friction pair value of 0 is checked as "no speed lost in 2 s".
+- Expected: the pair value is the documented one (`MATH.md` 9.4), checked through the slide
+  distance of AT-08-04 and the bounce of AT-08-06.
+- Tolerance: those of AT-08-04 and AT-08-06.
+- Catches: one combine rule for everything; the priority order reversed; a result that
+  depends on which body is A.
+- Negative check: N-oracle with "always average". It must be rejected in every case where
+  the documented value differs from the average by more than 5%, and there must be at
+  least 100 such cases.
+
+**AT-08-13. Overlap is pushed apart at a bounded speed** (BRIEF 8.1; found missing)
+- Setup: two bodies are created overlapping; gravity on.
+- Step and platforms: defaults; all four.
+- Ranges: overlap 1% to 90% of their size; shapes of all kinds.
+- Expected: they separate; no body ever moves faster than the documented push-out speed
+  (3 m/s proposed) + `g t`; kinetic energy after separation below `m (3 m/s)^2 / 2`.
+- Tolerance: none beyond the limits above. Reason: the push-out speed is a documented
+  solver setting (`MATH.md` 8.4), so the limit is the setting itself.
+- Catches: unbounded position correction ("launch").
+- Negative check: N-oracle: a model that removes the whole overlap in one tick must be
+  rejected for every overlap above 5 cm (3 m/s for one tick at 60 Hz).
+
+**AT-08-14. Resting contact does not bounce** (found missing)
+- Setup: a box with e = 1 at rest on the ground.
+- Step and platforms: defaults; all four.
+- Ranges: 600 ticks. The case is fixed: the smallest approach speed is the hard one.
+- Expected: the box stays at rest.
+- Tolerance: it never moves faster than 0.02 m/s. Reason: a resting contact approaches at
+  about `g h`, far below `RESTITUTION_SPEED` (1 m/s), so no bounce may be applied; what
+  remains is the soft contact settling.
+- Catches: restitution applied to resting contacts.
+- Negative check: N-mutation (AT-08-10): apply restitution at every approach speed.
+  N-oracle: a model that reflects the `g h` approach each tick must be rejected.
+
+**AT-08-15. Contact events** (BRIEF 5.2; BC-22; found missing)
+- Setup: scenes in which contacts begin, last and end for each reason: separation, body
+  removed, body disabled, filter changed.
+- Step and platforms: defaults; all four.
+- Ranges: 2 to 50 bodies; 600 ticks; 3 seeds.
+- Expected: begin, stay and end arrive in the documented order (`MATH.md` 13.1), once
+  each. An end event is sent when a contact ends for any reason. Two runs give
+  byte-identical event lists.
+- Tolerance: none. Counts and order are exact.
+- Catches: a missing end event when a body is removed; a second begin without an end
+  between; order taken from a hash map.
+- Negative check: N-oracle: event lists with one end event removed, and with two events
+  swapped, must be rejected. N-mutation: send no end event on body removal.
+
+**AT-08-16. Filters, triggers and kinematic bodies** (found missing)
+- Setup: three small scenes: a filtered pair that crosses; a body that falls through a
+  trigger; a kinematic body that moves into dynamic bodies.
+- Step and platforms: defaults; all four.
+- Ranges: speeds 0.5 to 10 m/s; sizes 0.1 to 1 m; all shape kinds.
+- Expected: filtered pairs produce no contact and no event. Triggers report overlap and
+  apply no impulse. A kinematic body pushes dynamic bodies and is not moved by them.
+- Tolerance: the filtered and the trigger body follow the free-flight formula within
+  AT-03-01's tolerance; the kinematic body is at `x0 + v t` within 4 ulp per tick. Reason:
+  nothing may act on them.
+- Catches: a trigger that pushes; a filter that stops the impulse and still sends events;
+  a kinematic body slowed by what it hits.
+- Negative check: N-mutation: treat a trigger as a solid shape. N-oracle: a kinematic body
+  given a finite mass must be rejected.
+
+### Phase 9. Islands, sleeping, stacks, piles
+
+**Known limits that Phase 9 has to deal with (the user's decisions of 2026-12-04, D-023,
+points 1 c and 3; unreviewed (fix run 6)).** In models, an engine built to `MATH.md` at
+its defaults does not keep a tall stack of cubes standing: a stack of 0.5 m cubes stands
+up to 12 cubes with `CONTACT_HERTZ` 30 (up to 19 at 60 Hz). Two tests run into that. Both
+are judged as written, and neither is PROVISIONAL. The first is **AT-09-01, the stack of
+15 cubes (O-5)**: expected to fail by tipping; the note is in the test, below. The second
+is **KT-2's run with 20 cubes** (section 2), and with it AT-14-04, which runs KT-2 on
+this engine: expected to fail at the settle step, by tipping. The roadmap is locked and
+has no line for this. The reminder is also in `docs/STATUS.md` ("In Phase 9") and in
+D-023. No contact softness and no rule of `MATH.md` was changed for either.
+
+**A third known limit for Phase 9, named in the approval run (2026-12-05; review 5,
+finding n2; unreviewed (approval run)).** KT-2's settle check takes each cube's settled
+pose at the end of tick 60. With contacts at 20 Hz, the softest value of the list in
+`MATH.md` 8.7, a stack is still sinking at tick 60, faster than the check's 0.01 m/s
+(0.0117 m/s for 10 cubes and 0.037 m/s for 20 in review 5's model of the sink alone).
+20 Hz is not this engine's default. KT-2 says so under "Why tick 60". The tick and the
+check are unchanged.
+
+**AT-09-01. 15-box stack** (G9.1)
+- Setup: as KT-2 with n = 15. Settle 600 ticks. Then 1,000 ticks. With sleeping off and on.
+- Step and platforms: defaults; all four.
+- Ranges: the scene is fixed by the brief (15 cubes of 0.5 m). Varied runs, so that the
+  scene cannot be special-cased: n 8 to 15; cube side 0.3 to 0.8 m; density 200 to
+  5,000 kg/m^3; the same limits in millimetres. n stops at 15 because the limit does: a
+  soft contact's rest depth grows with the number of boxes above it and does not depend
+  on their size or mass (`MATH.md` 8.3; check script section G: 9.73 mm at n = 15 and
+  11.39 mm at n = 18 with the proposed defaults).
+- Expected: [PROPOSED] no box centre moves more than 2 mm during the 1,000 ticks; overlap
+  never above 10 mm (overlap checker); no NaN. With sleeping on, the stack is asleep by
+  tick 600 and then does not move at all.
+- Tolerance: the 2 mm and 10 mm above. Why 10 mm: 2% of the box. `MATH.md` 8.3 shows a soft
+  contact under the weight of 14 boxes rests about `28 g / w^2` deep: 7.7 mm at 30 Hz
+  softness, 1.9 mm at 60 Hz. The solver defaults have to be chosen to meet 10 mm. It is
+  not derived from them. Why 2 mm: a settled stack has no reason to move; 2 mm is under
+  what a player sees as drift.
+- Catches: one-point manifolds, no warm starting, forced sleep (sleeping off must pass too).
+- Negative check: N-mutation: manifold cut to one point (AT-08-10). N-oracle: a trace that
+  creeps 3 mm in the 1,000 ticks and a trace that rests 12 mm deep must be rejected.
+- Known limit for Phase 9 (the user's decision of 2026-12-04, D-023, point 3; unreviewed
+  (fix run 6)): **O-5. The engine as `MATH.md` specifies it is expected to FAIL this
+  test.** All of this is from models and statics; no engine exists.
+  - What the models say. With `CONTACT_HERTZ` 30 a stack of 0.5 m cubes stands up to 12
+    cubes and tips over above that; this test's own scene has 15. Two models written
+    apart from each other agree (check script U, `stack_run`; review 4's
+    `review4_stack.py`), and so does a statics estimate: 10 cubes rest, 12 creep 15 to
+    19 mm in the 1,000 ticks, 13 and 15 fall over.
+  - Why. A soft contact point is a spring whose stiffness comes from the mass at the
+    point and not from the load on it (`MATH.md` 8.2 and 8.3). So each interface is a
+    soft hinge, the hinges do not get stiffer with the weight above them, and a tall
+    stack buckles. The friction rule is not the cause.
+  - The varied runs go past the stable height as well. By review 4's statics the tallest
+    stable stack at 30 Hz is 10 cubes of 0.3 m, 12 of 0.5 m and 14 of 0.8 m; density
+    drops out. The ranges here go to 15 cubes at every side.
+  - A stiffer contact alone does not pass it in the models. At 45 Hz the 15 cubes stand
+    and move 5.8 to 9.3 mm in the 1,000 ticks, against the 2 mm; in review 4's longer
+    run they come to rest later (0.04 mm in the fourth 1,000 ticks). At 60 Hz they
+    move about 20 mm in every 1,000 ticks and do not come to rest; neither model
+    explains that. `MATH.md` has neither value as a default.
+  - What was NOT done, as the user ordered: the contact softness is unchanged and so is
+    every rule of `MATH.md`. No limit, range or number of this test changed, and no
+    case was taken out.
+  - **This test is judged as written. It is not on the table of section 1.** A failure at gate G9.1 is
+    a failure and is reported as one. Phase 9 has to deal with it: either the solver
+    and settings that gate G8.1 chooses do better than these models, or the user
+    decides what changes. Scene 1 of `MATH.md` 8.7 is the same stack, so the
+    prototypes of Phase 8 will show it first. KT-2's stack of 20 cubes tips for the
+    same reason (section 2, KT-2).
+
+**AT-09-02. High mass ratio stacks** (G9.2)
+- Setup: a heavy box on a light one, on the ground of KT-2; and a 10-box stack with the
+  heaviest on top. 600 ticks.
+- Step and platforms: defaults; all four.
+- Ranges: mass ratios 1, 10, 100, 1,000.
+- Expected: [PROPOSED] must pass at 10:1: the limits of AT-09-01. At 100:1: no NaN, speeds
+  below 0.05 m/s after 600 ticks, overlap at most 50 mm (10% of the light box).
+  Reported: the first ratio at which each limit is broken, and the overlap at every ratio.
+- Tolerance: the limits above. Reason: a soft contact rests deeper in proportion to its
+  load (`MATH.md` 8.3), so the limit at 100:1 is wider, and 1,000:1 is reported and not
+  required.
+- Catches: a solver that explodes, sinks without limit or returns NaN at large ratios.
+- Negative check: N-oracle: traces with one NaN, with a speed of 0.1 m/s left at the end,
+  and with 60 mm of overlap. Each must be rejected.
+
+**AT-09-03. Wake rules** (G9.3)
+- Setup: a sleeping stack of boxes. Remove the bottom box, or move it, or shrink it, or
+  change its filter. Also: an awake body touches a sleeping one; the user applies a force,
+  an impulse or a velocity; a joint is removed; a moving kinematic body touches a sleeper.
+- Step and platforms: defaults; all four.
+- Ranges: 2 to 15 boxes.
+- Expected: every box above is awake within one tick and falls (after 30 ticks each has
+  dropped by `g t^2 / 2`, or it has landed again). An awake body touching a sleeping one
+  wakes its whole island; a force, impulse or velocity set by the user wakes; a joint
+  removed wakes both sides; a moving kinematic body wakes what it touches.
+  Added in the fix run (review finding R5; unreviewed): when the stack falls asleep no
+  contact end event is sent and `touching_pairs` lists the same pairs as before. A
+  sleeping stack woken by the user's wake call and stepped once has every box's speed
+  under 0.02 m/s at the end of that tick.
+  Added in fix run 2 (review 2, finding N3; unreviewed (fix run 2)): a joint with
+  collision off (the default) is made between two boxes of the sleeping stack that touch.
+  After the next tick that pair has had one contact end event, `touching_pairs` no longer
+  lists it, and both boxes are awake. With collision on, nothing changes: no event, the
+  pair is still listed, the stack still sleeps.
+- Tolerance: the drop within 10%. Reason: the integrator's own gap from `g t^2 / 2` is one
+  part in 30 after 30 ticks, and waking one tick late is two parts in 30. [PROPOSED] The
+  0.02 m/s. Reason: a box that has no contact in its first awake tick gains
+  `g h_tick` = 0.16 m/s, eight times the limit. Whether the limit also catches lost
+  stored impulses is not known; AT-09-05 covers those bit for bit.
+- Catches: Jolt's documented rule (removal does not wake neighbours); manifolds of
+  sleeping pairs that are dropped, so that sleep sends end events and a woken island is
+  solved for one tick without its contacts (review R5).
+- Negative check: N-mutation: do not wake the neighbours of a removed body. The stack then
+  hangs in the air and the drop rule fails. N-mutation: drop the manifolds of pairs that
+  are not in the pair list. Falling asleep must then send end events, and the woken
+  boxes must reach about 0.16 m/s in their first tick. Added in fix run 2 (unreviewed (fix
+  run 2)): N-mutation: carry a manifold over without asking whether a joint disables the
+  pair (`MATH.md` 12 as it was). The jointed pair must then stay in `touching_pairs`.
+
+**AT-09-04. 5,000-body pile** (G9.4)
+- Setup: 5,000 mixed bodies dropped into a box container over 10 s; run until asleep or
+  60 s.
+- Step and platforms: 60 Hz; all four.
+- Ranges: spheres, boxes, capsules, hulls; 0.1 to 0.5 m; 3 seeds, one pile each; and one
+  more pile per seed with a body count drawn from 3,000 to 4,999.
+- Expected: no NaN; no body outside the container; the pile is asleep at the end.
+  Measured and reported separately: step time while awake, step time asleep, memory. No
+  pass limit on time here (that is G15.4).
+- Tolerance: [PROPOSED] no body faster than 30 m/s at any tick; once settled, overlap at
+  most 20 mm. Reason: free fall from the spawn height gives 14 m/s, so 30 m/s is twice
+  what gravity can give; 20 mm is a product judgement (section 10).
+- Catches: a pile that explodes, leaks through the container or never comes to rest.
+- Negative check: N-oracle: traces with one body at 40 m/s, with one body outside the
+  container, and with 25 mm of overlap after settling. Each must be rejected.
+
+**AT-09-05. Sleep and warm-start state survive save and restore** (G9.5)
+- Setup: a pile with one part asleep and one part awake. Save; restore; replay.
+- Step and platforms: defaults; all four.
+- Ranges: 50 to 500 bodies; save tick random; both snapshot kinds; 3 seeds.
+- Expected: hashes equal. Wake the restored sleeping stack: its first-tick speeds equal
+  the uninterrupted run's.
+- Tolerance: none. Bit equality.
+- Catches: sleep timers, manifolds or stored impulses left out of the snapshot.
+- Negative check: N-mutation: leave the stored contact impulses out of the snapshot
+  writer. The first-tick speeds then differ.
+
+**AT-09-06. Soak and fuzz** (BRIEF section 9; found missing as a named test)
+- Setup: random create, destroy, set-state, force and query calls on small worlds, with
+  capacity errors answered by `reserve`. The fuzzer keeps its own list of live handles
+  and checks every returned code against it.
+- Step and platforms: defaults; all four.
+- Ranges: 1e6 ticks in total; worlds of 1 to 200 bodies; the call mix comes from the seed.
+- Expected: no panic, no NaN, no endless loop, memory in use does not grow after warm-up.
+- Tolerance: none.
+- Catches: crashes on call orders no other test uses; leaks; use of a stale handle.
+- Negative check: the run must reach every kind of call and every error code at least
+  once, or it fails as too easy. N-mutation: accept stale handles; the fuzzer's own list
+  must then disagree.
+
+### Phase 10. Continuous collision
+
+The envelope [PROPOSED] (`MATH.md` 10.4): body thickness at least 5 cm in every direction;
+linear speed up to 100 m/s; spin up to 50 rad/s; against static shapes and meshes of any
+thickness, including a single triangle; against kinematic bodies moving up to 20 m/s;
+against a dynamic body only when one of the two is marked as a bullet: a bullet against a
+dynamic body moving up to 5 m/s (this last limit was missing here; fix run, review finding
+R16).
+
+**Pass-through** means: at the end of some tick the body's centre is on the far side of the
+surface it started in front of, or its overlap with a static shape exceeds 20 mm.
+
+**AT-10-01. Matrix against static shapes and meshes** (G10.1)
+- Setup: one body is launched at a static wall or mesh.
+- Step and platforms: 60 and 120 Hz; all four.
+- Ranges: speed 1 to 100 m/s; body size 0.05 to 1 m (spheres, boxes, capsules, hulls);
+  wall thickness 0 (triangle) to 0.5 m; angle 0 to 85 degrees from the normal; spin 0 to
+  50 rad/s; start distance random within one tick of travel; at least 1e5 cases.
+- Expected: 0 pass-throughs. The body also arrives at the wall when physics says: arrival
+  tick within 1 of `distance / speed`.
+- Tolerance: none on pass-throughs. One tick on arrival. Reason: a swept body can lose up
+  to one tick of travel at a hit (`MATH.md` 10.5).
+- Catches: speed capping (the arrival rule), discrete-only detection, a sweep threshold
+  that leaves a band of speeds with neither a contact row nor a sweep (review R4).
+- Negative check: N-oracle: a discrete-only model must tunnel in the same matrix (the
+  check script gives 3.6 m/s as the first failing speed for a 5 cm ball and a 2 cm wall).
+  N-mutation: sweep a body only when it moves more than `0.5 r_min` in a tick (the first
+  text's rule). A 1 m cube at 14.9 m/s that starts a tick 21 mm from the wall must then
+  end it 227 mm inside (check script J; the model finds 13 such cases in 5,125).
+
+**AT-10-02. Fast dynamic against dynamic** (G10.2)
+- Setup: a bullet body (a sphere) is fired at a free box, along the normal of one of its
+  faces and through its centre of mass, so the box does not start to spin; no gravity.
+  The whole scene is turned by a random rotation.
+- Step and platforms: 60 and 120 Hz; all four.
+- Ranges: bullet speed `u1` 10 to 100 m/s; box 0.1 to 1 m. Added in the fix run (review
+  finding R16; unreviewed): bullet 0.05 to 0.3 m; masses `m1` (bullet) 0.1 to 10 kg and
+  `m2` (box) 0.1 to 50 kg; restitution `e` 0 to 1; the box moves along the same line at
+  `u2` from -5 to 5 m/s (toward the bullet or away from it; 5 m/s is the envelope's
+  limit).
+- Expected: it hits in every case. The first text did not define by how much the box's
+  momentum must change. It is the amount for two bodies that meet through their centres:
+  the box's momentum along the line changes by `m1 m2 (1 + e) (u1 - u2) / (m1 + m2)`, and
+  the bullet's by the opposite amount (check script J).
+- Tolerance: within 5%. Reason: [PROPOSED] the hit is spread over two ticks (the sweep
+  stops the bullet 5 mm short, the rows and the bounce act in the next tick) and a soft
+  row leaves a small error; a bullet that passes through changes the box's momentum by
+  nothing, which is an error of 100%.
+- Catches: a bullet flag that does nothing (the bullet passes through and the box's
+  momentum does not change).
+- Negative check: N-oracle: a discrete-only model, in which the bullet passes through the
+  small boxes, must be rejected.
+
+**AT-10-03. Ghost-contact side effects** (G10.3)
+- Setup: a body flies past a corner or over a ledge, never touching.
+- Step and platforms: 60 and 120 Hz; all four.
+- Ranges: clearance 1 to 50 mm; the bodies and speeds of AT-10-01.
+- Expected: the body's free path (a straight line, or the free-fall formula).
+- Tolerance: [PROPOSED] its speed changes by less than 1% and its path bends by less than
+  0.5 degree when the clearance is above the speculative margin (20 mm); below it, the
+  deviation is measured and reported with a bound of 5%. Reason: a speculative row may
+  act only when the approach in one step would close the gap, which cannot happen on a
+  path that clears the corner by more than the margin.
+- Catches: speculative rows that act like touching contacts; an oversized margin.
+- Negative check: N-mutation: remove the gap term from the speculative row, so that it
+  stops any approach inside the margin. The body is then deflected at the corner.
+
+**AT-10-04. The envelope is documented** (G10.4)
+- Setup: a script reads the README's section on continuous collision and the range limits
+  in the test files of AT-10-01, AT-10-02 and AT-10-08. Cases outside the envelope are
+  also run.
+- Step and platforms: 60 and 120 Hz; all four.
+- Ranges: outside cases: speed 200 m/s, 1 cm bodies.
+- Expected: the README section exists and each number in it is a range limit of one of
+  those tests: AT-10-01 for static shapes and meshes (thickness, speed, spin), AT-10-08
+  for kinematic bodies (20 m/s), AT-10-02 for a bullet against a moving dynamic body
+  (5 m/s). The first text read AT-10-01 only (fix run, review finding R16). The outside
+  cases are run and their pass-through rate is reported, with no pass limit.
+- Tolerance: none. The numbers are compared as written.
+- Catches: a README that promises more than is tested (CLAUDE.md rule 18).
+- Negative check: N-mutation: change one number in a copy of the README. The comparison
+  must fail.
+
+**AT-10-05. Nothing depends on frame rate** (G10.5)
+- Setup: AT-10-01's scenes under the host loops of KT-3 part A.
+- Step and platforms: 60 Hz ticks; all four.
+- Ranges: 100 cases of AT-10-01 per seed; the five host loops.
+- Expected: identical hashes at every tick number.
+- Tolerance: none. Bit equality.
+- Catches: a sweep or a substep count that depends on the frame length.
+- Negative check: N-oracle: a variable-`dt` loop in the support folder must give different
+  hashes (as AT-03-07).
+
+**AT-10-06. Speed gained inside a tick** (G10.6)
+- Setup: a resting body sits next to a thin static wall. A heavier body, marked as a
+  bullet, hits it toward the wall, face to face and through both centres. The bullet mark
+  was added in the fix run (review finding R16; unreviewed). Without it nothing sweeps the
+  heavy body against the resting one. In the check script's model of the first text
+  (section J) its centre passes the resting body's centre, or it never touches it, in 752
+  of 20,000 cases, and "0 pass-throughs" is then true without a hit.
+- Step and platforms: 60 and 120 Hz; all four.
+- Ranges: resting body 0.1 to 0.5 m, 1 to 20 mm from a 1 cm wall; the other body 10 to 100
+  times heavier, at 5 to 50 m/s; restitution 0 (the default) to 0.5.
+- Expected: 0 pass-throughs of the resting body through the wall. Added in the fix run
+  (unreviewed): the heavy body's centre never passes the resting body's centre; and the
+  hit happens: in a twin run without the wall the resting body's momentum changes by the
+  amount of AT-10-02's formula.
+- Tolerance: none on the pass-throughs and on the order of the centres. The twin run:
+  AT-10-02's 5%.
+- Catches: a sweep decided from the speed at the start of the tick, when the body was
+  still at rest.
+- Negative check: N-mutation: decide the sweep from the start-of-tick velocity. The
+  resting body must then pass through the wall in some cases.
+
+**AT-10-07. Fast rotation** (BRIEF section 9)
+- Setup: a spinning bar is moved slowly toward a thin wall and toward a post.
+- Step and platforms: 60 and 120 Hz; all four.
+- Ranges: bar 2 m by 5 cm; spin 10 to 50 rad/s; post 5 cm.
+- Expected: it never ends a tick with the post or wall on the other side of the bar (the
+  checker tracks which side each end is on); contact begins at the oracle's first-touch
+  time.
+- Tolerance: within one tick of the first-touch time. Reason: `MATH.md` 10.5 (a).
+- Catches: a straight-line cast that ignores rotation.
+- Negative check: N-oracle: a sweep model that uses the linear motion only. The bar's end
+  moves up to 0.83 m per tick, so it must be seen to pass the post.
+
+**AT-10-08. A fast kinematic body** (G10.4, the envelope's kinematic line; `MATH.md` 10.1)
+- Setup: a kinematic plate moves at a constant velocity toward a body that rests with no
+  gravity and nothing behind it. A second body sits beside the plate's path and is never
+  touched. (Added in the fix run for review findings R3 and R16; unreviewed.)
+  **Written out in fix run 2 (review 2, finding N8; unreviewed (fix run 2)).** The plate
+  is a box 0.1 m thick whose face is a square of side 6 m. The face's normal and the
+  plate's velocity are +x, and the plate does not turn. The pushed body starts with its
+  centre of mass on the plate's axis, the line through the middle of the face along +x.
+  The second body is a sphere of radius 0.1 m and 1 kg: dynamic, awake, at rest. Along x
+  its centre lies between the plate's face and the pushed body's centre of mass as they
+  start, so the plate passes it in the first two ticks. Sideways it lies outside the
+  square column that the face sweeps, by its clearance: the smallest distance between
+  the sphere and that column. Friction is 0.5 on all three bodies.
+  **Why the pushed body cannot reach the sphere** (INFERENCE; arithmetic in check script
+  S). The face is flat, so every push on the body is along +x, and friction is at most
+  0.5 of the push (`MATH.md` 9.1). So the body's sideways speed is never above half its
+  forward speed, and its centre of mass stays inside a cone of slope 0.5 that opens
+  forward from where it started. The sphere is behind that start and 3 m or more from
+  the axis. The centre of mass therefore stays at least 2.67 m from the sphere, and no
+  point of a body that fits in a 1 m cube is farther than 1.73 m from its centre of
+  mass: 0.94 m or more stay between the two. This holds for any orientation of the
+  pushed body. (Fix run 2's text ended here with "This test does not say what that
+  orientation is". From fix run 3 on it does: the next paragraph.)
+  **How the pushed body is turned, stated in fix run 3 (open point O-3; the user's
+  decision of 2026-12-03, D-020; unreviewed (fix run 3)).** The pushed body is **square
+  on** to the plate and is not turned in any other way. Sphere: nothing to state. Box:
+  its edges are along the world axes, so one face is parallel to the plate's face.
+  Capsule: its axis is along z, parallel to the plate's face, so it meets the plate
+  along its side. Hull: the convex hull of two rectangles with sides along y and z, one
+  in each of two planes of constant x, both centred on the plate's axis; the one nearer
+  the plate is the face that meets it. Every extent is drawn from "Ranges". With the centre
+  of mass on the plate's axis, the part of the body that meets the plate is centred on
+  the push. Of the three ways fix run 2 listed, this is the one that needs no new
+  number. A limit on the body's spin would be a new number, and the model shows that
+  spin does not tell the cases apart. Keeping the speed rule for every orientation does
+  not hold: in check script T a box turned at random is outside it in 210 of 389
+  modelled cases. **A body that is turned is not in this test** (section 10, item 17).
+- Step and platforms: 60 and 120 Hz; all four.
+- Ranges: plate speed 1 to 20 m/s; body 0.05 to 1 m (sphere, box, capsule, hull), 0.1 to
+  100 kg; start distance random within two ticks of the plate's travel; restitution 0;
+  the second body's clearance from the path 1 mm to 0.5 m; at least 1e4 cases.
+  (Fix run 2, N8: the sizes are full extents, so every body fits in a 1 m cube; "the
+  path" is the column of the setup.)
+- Expected: 0 pass-throughs (the definition above; the surface is the plate's face).
+  30 ticks after first contact the body is ahead of the plate, and its speed along the
+  plate's normal is the plate's speed. The second body, when its clearance is above
+  20 mm plus the plate's travel in one tick, keeps a velocity of exactly zero. Closer
+  than that, its largest speed is measured and reported with no limit.
+  Added in fix run 2 (N8; unreviewed (fix run 2)): over the whole run the distance
+  between the pushed body's centre of mass and the sphere, measured by the test from the
+  recorded poses, is at least 2.67 m. Less means the body got more sideways impulse than
+  friction allows, and then the sphere's rule shows nothing.
+  Added in fix run 3 (O-3; unreviewed (fix run 3)): First contact is the first tick at
+  whose end the pushed body's velocity is not zero. The body starts at rest and nothing
+  else acts on it, so that is the first tick in which the plate pushed it. The term had
+  no definition before, and it needs one: the row of `MATH.md` 10.1 pushes the body
+  before the two touch, and a point that was pushed in one substep can end the tick
+  with no stored impulse. The pushed body's spin 30 ticks after first contact is
+  measured and reported, with no limit.
+- Tolerance: none on pass-throughs. [PROPOSED] The speed is at least 0.98 of the plate's
+  and at most the plate's plus 0.1 m/s. (From fix run 4 on, unreviewed (fix run 4): the
+  "at most" is judged for the sphere only. For the box, the capsule and the hull it is
+  PROVISIONAL: the last paragraph of this field and the line after it.)
+  Reason: with restitution 0 and a pusher of
+  unlimited mass the body can only take the plate's speed. A body that is hit square on
+  also does not turn: after the hit every point of the part that touches moves with the
+  plate. More than the plate's speed means the pair overlapped and was pushed out, or a
+  stored impulse was applied twice.
+  **The rule checked in a model of the scene (fix run 3, open point O-3; the user's
+  decision D-020; unreviewed (fix run 3)).** Until fix run 3 this reason cited "the
+  check script's one-dimensional model gives 1.0000". Check script T now has the scene
+  in three dimensions: the rows of `MATH.md` 8.4 in the order of 8.5 with one pass per
+  substep (8.6), friction 0.5 by 9.1 to 9.3, the pass of 9.6, the margin of 10.1; no
+  sweep; 300 cases of each shape, square on, at 60 and 120 Hz. What it shows:
+  - Sphere (one contact point): 0 of 300 outside the rule. 1.000000 of the plate's
+    speed, no spin, no overlap, as in one dimension.
+  - The lower bound, every shape: it holds. The lowest speed is 0.9998 of the plate's
+    (lowest 0.9998 in 1,200 cases), and the body is ahead of the plate.
+  - **The upper bound, box, capsule and hull: the model does NOT support it for the
+    solver as `MATH.md` writes it.** 107, 109 and 90 of 300 are more than 0.1 m/s above
+    the plate's speed, by up to 2.15 m/s (1.156 of the plate's speed), and they spin at
+    up to 18.8 rad/s although they are hit square on. With the plate at 1 to 2 m/s it
+    is 10 of 450: the excess is a share of the plate's speed.
+  - Why, in the model: with 64 solve and relax passes per substep and no pass of 9.6
+    for this pair, 0 of 120 are outside and none is more than 0.017 m/s above the
+    plate's speed. So the rule is right for the scene, and the miss is the solver's:
+    one pass per substep does not take back all of the stored impulse that 8.5 applies
+    again in each substep (107 of 300 with one pass and no pass of 9.6), and the pass
+    of 9.6 is run for a pair with restitution 0 (11 of 300 with 16 passes and that
+    pass).
+  **The rule was not widened, and no shape was taken out of it.** Either would make
+  the test pass by changing the test. As this test and `MATH.md` 8.5, 8.6 and 9.6
+  stand, the model says the engine as specified fails this rule for about a third of
+  the boxes, capsules and hulls. That is the new open point O-4 (section 10, item 17),
+  and it is the user's to settle. A model is not an engine: Phase 8's prototypes will
+  show whether a real one does this.
+  **The model run again in fix run 5 (unreviewed (fix run 5)).** Check script T uses the
+  friction rule of `MATH.md` 9.1, which the user had replaced on 2026-12-04 (D-022). The
+  numbers above are fix run 3's, with the friction rule of that run. With the rule as it
+  is now the same model gives: sphere 0 of 300; box, capsule and hull 108, 109 and 89 of
+  300 above the upper bound (306 of 900), by up to 2.20 m/s (1.156 of the plate's
+  speed), with spin up to 32.3 rad/s; the lower bound holds for every shape; 109 of 300
+  with one pass and no pass of 9.6, 11 of 300 with 16 passes and that pass; a box turned
+  at random is outside the rule in 225 of 400 cases. Nothing of this test changed in fix
+  run 5. O-4 is as open as it was, and the friction rule is not its cause.
+  **Which shapes each bound is judged for (fix run 4; the user's decision of 2026-12-04,
+  D-021, point 1: option (d) with a safeguard; unreviewed (fix run 4)).** The lower
+  bound, 0.98 of the plate's speed, is judged for all four shapes. The upper bound, the
+  plate's speed plus 0.1 m/s, is judged for the sphere only. For the box, the capsule
+  and the hull the upper bound is **PROVISIONAL**. Neither number changed, and no rule
+  of the solver changed: `MATH.md` is what fix run 3 left. So the paragraph before this
+  one is fix run 3's and still describes the model; what it calls open is decided for
+  now, and Phase 8 has to finish it.
+- PROVISIONAL (fix run 4; the user's decision of 2026-12-04, D-021, point 1; unreviewed
+  (fix run 4)): **the upper speed bound for the box, the capsule and the hull.** Until
+  Phase 8 has set it, the test measures how far above the plate's speed each of these
+  bodies is 30 ticks after first contact, and reports for each of the three shapes the
+  number of cases above the plate's speed plus 0.1 m/s and the largest excess. A value
+  above the bound is not a failure of this test, and a value below it is not a pass
+  that anything is claimed from (section 1, "PROVISIONAL limits and cases"). Everything
+  else is judged for these shapes as for the sphere: 0 pass-throughs, ahead of the
+  plate, the lower bound, the 2.67 m, the second body. Reason: in the model the solver
+  as `MATH.md` 8.5, 8.6 and 9.6 write it leaves 306 of 900 such bodies above the bound;
+  a model is not an engine; and the user decided not to change the solver and not to
+  widen the bound on that evidence. **Phase 8 must settle it:** from the prototypes of
+  gate G8.1 it sets the final upper bound for these three shapes, or keeps this one;
+  the user decides, DECISIONS.md records it, and this line and the row in section 1
+  are then removed. This test is run at the Phase 10 gate, so the bound is final before
+  the test is first judged.
+- Catches: a kinematic body that passes through slow bodies because only the slow body's
+  own motion decides the sweep (review R3 c); a pair margin that ignores a kinematic
+  body's speed; a margin so long that it moves bodies the plate never reaches.
+- Negative check: N-mutation: remove `reach_K` from the pair margin. A plate at 20 m/s
+  must then end ticks up to about 0.3 m inside the body, and beyond the centre of the
+  small ones (check script J: 301 mm; 201 of 3,000 cases).
+
+**AT-10-09. A swept body in contact keeps its motion** (G10.1, G10.3; `MATH.md` 10.2)
+- Setup: a body slides without friction, or a ball rolls without slipping (friction 0.5,
+  started with the matching spin), on flat ground: one box, and a flat mesh of many
+  triangles. It starts at its rest depth. (Added in the fix run for review finding R3;
+  unreviewed.)
+- Step and platforms: 60 and 120 Hz; all four.
+- Ranges: speed 3 to 30 m/s, so every case moves more than the sweep threshold in a tick;
+  body 0.05 to 1 m (sphere, box, capsule, hull); triangles 0.1 to 2 m; 2 s; 1,000 cases.
+  **Rolling cases** (changed in fix run 2, review 2 finding N5; unreviewed (fix run 2)):
+  speed 3 to 25 m/s, and the ball's radius is at least `v / (50 rad/s)`, so that its spin
+  `v / r` stays inside the envelope of `MATH.md` 10.4 (50 rad/s). The sizes above are
+  full extents, so the largest ball has a radius of 0.5 m and can roll at 25 m/s. As
+  first written a ball of 0.05 m could roll at 30 m/s: 1,200 rad/s, 24 times the
+  envelope, where nothing is promised. The sliding cases are unchanged.
+- Expected: the distance covered after 2 s is `v t`: no force acts along the ground. The
+  sweep counter shows the body was swept in every tick, so the test is about swept
+  bodies.
+- Tolerance: [PROPOSED] 0.5% of the distance. Reason: only rounding acts along the ground.
+  A body that is put back at its start pose in every tick covers nothing, and one that
+  is stopped at a seam loses up to a tick each time.
+- Catches: a sweep that stops a body already in contact (review R3 a); a sweep that stops
+  a body at the flat seams of a mesh.
+- Negative check: N-mutation: remove the "already in contact" case of `MATH.md` 10.2, so
+  the full shape is advanced against a shape it touches. The body must then stay where it
+  started (check script J: 1,899 of 2,000 sliding boxes).
+
+### Phase 11. Unity alpha (your machine)
+
+**AT-11-01. ABI version and header** (G11.1)
+- Setup: the built library and the generated C header; and a host compiled against a
+  header whose version constant differs.
+- Step and platforms: no stepping; the three native platforms in CI, and Unity on your
+  machine.
+- Ranges: the other version is one lower, one higher, 0 and the largest value.
+- Expected: `phys_abi_version()` equals the constant in the generated C header; a host
+  compiled against another version gets `VersionMismatch` from `phys_world_create`.
+- Tolerance: none.
+- Catches: a header and a library that have drifted apart; a create call that does not
+  compare versions.
+- Negative check: N-mutation: remove the version comparison from `phys_world_create`.
+
+**AT-11-02. Batched transforms, no per-frame garbage** (G11.4)
+- Setup: a C# test steps 1,000 bodies for 600 frames and reads all transforms with one call
+  per frame.
+- Step and platforms: 60 Hz; your machine (Windows x86_64, Unity 6000.3).
+- Ranges: the case is fixed (1,000 bodies, 600 frames); the bodies' start states are
+  random.
+- Expected: `GC.GetAllocatedBytesForCurrentThread()` does not change after warm-up. You
+  confirm the same in the Unity profiler.
+- Tolerance: none. 0 bytes.
+- Catches: one call across the boundary per body; arrays allocated every frame.
+- Negative check: N-oracle: a C# loop that allocates one array per frame must move the
+  counter.
+
+### Phase 12. Joints
+
+**AT-12-01. Joint behaviour** (G12.1)
+- Setup: five parts. (a) Ball-socket and hinge pendulums. (b) A distance joint with a
+  swinging body. (c) Cone and twist limits driven against the limit. (d) A motor. (e) A
+  joint loaded past its break force.
+- Step and platforms: 60 Hz with default substeps, and 120 Hz for the convergence part;
+  all four.
+- Ranges: length 0.2 to 3 m; start angle 5 to 150 degrees; rod, box and sphere bobs; the
+  distance joint's body 1 to 50 kg.
+- Expected: (a) period `4 sqrt(L_eff / g) K(sin^2(theta0 / 2))`, `L_eff = I_pivot / (m d)`
+  (`MATH.md` 11.6; check script section M). (b) The length is kept. (c) The angle stays
+  inside the limit. (d) The motor reaches the target speed; its torque is never above its
+  limit (measured from angular acceleration, as in KT-3 part B). (e) The joint breaks in
+  the tick after the reaction first exceeds the limit, not before; a break event is sent
+  once.
+- Tolerance: (a) 1% at 60 Hz with default substeps, and the error shrinks with the step;
+  amplitude loss under 2% per swing. (b) Length error under 1 mm. (c) The angle never
+  passes the limit by more than 1 degree. Reason: joint rows are soft and then relaxed
+  (`MATH.md` 11.1), so a small error is expected and a growing one is not.
+- Catches: a joint that drifts apart; stabilisation that eats the swing; a motor above its
+  torque limit; a break that fires early or twice.
+- Negative check: N-oracle: the small-angle period `2 pi sqrt(L / g)` must be rejected
+  above 30 degrees (at 150 degrees the true period is 1.762 times it), and a point-mass
+  length in place of `L_eff` must be rejected for rod and box bobs.
+
+**AT-12-02. Joint error under load** (G12.2)
+- Setup: a chain of 10 bodies hanging from a fixed point, with a heavy last body.
+- Step and platforms: defaults; all four.
+- Ranges: mass ratios 1, 10, 100, 1,000.
+- Expected: [PROPOSED] must pass: anchor separation at most 5 mm at 10:1 and 20 mm at
+  100:1 after 2 s, with no growth over the next 10 s. Reported: every ratio, and the
+  first that fails.
+- Tolerance: the limits above. They are product judgements (section 10). What they leave
+  (fix run, review finding R12): at the proposed joint softness of 60 Hz the sag alone is
+  2.48 mm at 10:1 and 14.91 mm at 100:1, before motion and lever arms; at 1,000:1 it is
+  139 mm (`MATH.md` 8.3; check script G). The limits are not changed.
+- Catches: joints that stretch without limit under load.
+- Negative check: N-oracle: a trace that stretches by 1 mm per second must be rejected by
+  the no-growth rule.
+
+**AT-12-03. Ragdoll spawned overlapping a wall** (G12.3)
+- Setup: a 15-body ragdoll is created partly inside a static wall.
+- Step and platforms: defaults; all four.
+- Ranges: 10% to 80% of its volume inside the wall; 200 random poses.
+- Expected: [PROPOSED] it ends on one side of the wall, at rest; joint error back under
+  5 mm within 2 s.
+- Tolerance: [PROPOSED] no body faster than 5 m/s at any tick. Reason: push-out 3 m/s +
+  fall.
+- Catches: unbounded push-out; a ragdoll that explodes or is left across the wall.
+- Negative check: N-oracle: a model that removes the whole overlap in one tick must be
+  rejected in the deep cases (it moves a body at more than 5 m/s).
+
+**AT-12-04. Joint state survives save and restore** (G12.4)
+- Setup: as AT-03-08 with every joint type, saved mid-swing, at a limit, with a motor
+  running, and one tick before a break.
+- Step and platforms: defaults; all four.
+- Ranges: those of AT-03-08; the pendulums of AT-12-01.
+- Expected: after restore and replay the hashes equal the uninterrupted run's.
+- Tolerance: none. Bit equality.
+- Catches: stored joint impulses, motor state or break bookkeeping left out of the
+  snapshot.
+- Negative check: N-mutation: leave the joints' stored impulses out of the snapshot
+  writer.
+
+**AT-12-05. Joint yank next to a thin wall** (G12.5)
+- Setup: a body next to a thin static wall is jointed to a second body, which is thrown
+  toward the wall's far side.
+- Step and platforms: 60 and 120 Hz; all four.
+- Ranges: a 0.1 to 0.5 m body 1 to 20 mm from a 1 cm wall; throw speed 5 to 30 m/s.
+- Expected: 0 pass-throughs.
+- Tolerance: none.
+- Catches: speed that a joint adds inside a tick, with the sweep decided at its start.
+- Negative check: N-mutation: decide the sweep from the start-of-tick velocity (as
+  AT-10-06).
+
+**AT-12-06. Joint capacity** (BRIEF section 9, "push each limit"; `ARCHITECTURE.md` 8;
+added in the fix run for review finding R20; unreviewed; no gate item of its own)
+- Setup: a world with a small joint capacity and bodies to connect.
+- Step and platforms: defaults; all four.
+- Ranges: joint capacity 1 to 1,024; every joint kind of `MATH.md` 11, the grab joint
+  included; 3 seeds.
+- Expected: creating one joint past the capacity returns `CapacityExceeded` with the kind
+  and the number needed and changes nothing: the state hash is the same, and the next 60
+  ticks equal those of a twin world in which the call was never made. After `reserve`
+  with that number the same call succeeds, and the run equals one that had the larger
+  capacity from the start.
+- Tolerance: none. Reason: refused means unchanged, bit for bit.
+- Catches: a joint dropped without a word; a joint written half-way (one body's list has
+  it and the other's does not).
+- Negative check: N-mutation: return success without storing the joint.
+
+### Phase 13. Co-op toolkit
+
+**AT-13-01. Carry: same state at any frame rate** (G13.1)
+- Setup: KT-3 part A on this engine at shipped defaults, built through `phys_toolkit`.
+- Step and platforms: 60 Hz ticks under the five host loops; all four.
+- Ranges: the scene is fixed by D-002. Varied runs: cube side 0.3 to 0.8 m; mass 5 to
+  40 kg; circle radius 0.5 to 1.5 m; the same rule.
+- Expected: KT-3 part A's pass rule. And for this engine (fix run 2, review 2 finding
+  N10; unreviewed (fix run 2)): the state hash of the whole world (`DETERMINISM.md` 5) is
+  the same at every tick number from 0 to 600 in all five runs. Those are D-002's own
+  words for this test; KT-3 judges the cube's state because an outside engine has no
+  such hash (Diff-14).
+- Tolerance: none. Bit equality.
+- Catches: as KT-3 part A (section 2).
+- Negative check: as KT-3 (section 2).
+
+**AT-13-02. Carry: force limit and no energy blow-up** (G13.2)
+- Setup: KT-3 parts B and C on this engine at shipped defaults.
+- Step and platforms: 60 Hz; all four.
+- Ranges: the scenes are fixed by D-002. Varied runs: cube side `s` 0.3 to 0.8 m, with the
+  anchors scaled by `s / 0.5`; mass `m` 5 to 40 kg; force limit 20 N per kg of `m` (the
+  fixed scene's ratio); part C's limit becomes 1% of `m (1 m/s)^2 / 2`. The model of the
+  check script passes these too (section O).
+- Expected: the pass rules of KT-3 parts B and C. The engine's own reported joint force
+  must also stay within the limit in the opposing cases.
+- Tolerance: those of KT-3 parts B and C.
+- Catches: as KT-3 parts B and C (section 2).
+- Negative check: as KT-3 (section 2).
+
+**AT-13-03. Carry: pressed into a wall** (G13.3)
+- Setup: KT-3 part D on this engine at shipped defaults.
+- Step and platforms: 60 Hz; all four.
+- Ranges: the scene is fixed by D-002. Varied runs: cube side 0.3 to 0.8 m, starting with
+  the same 0.25 m gap; mass `m` 5 to 40 kg; force limit 20 N per kg of `m`; the same
+  limits in millimetres (the rest depth of a soft contact depends on force over mass:
+  `MATH.md` 8.3).
+- Expected: KT-3 part D's pass rule.
+- Tolerance: that of KT-3 part D, plus: [PROPOSED] the overlap in ticks 0 to 119 never
+  exceeds 20 mm. Reason: the impact is not judged by the kill test; a product needs a
+  limit there too (section 10).
+- Catches: as KT-3 part D (section 2).
+- Negative check: as KT-3 (section 2).
+
+**AT-13-04. Ragdoll dragged through a doorway** (G13.4)
+- Setup: the AT-12-03 ragdoll is pulled by one hand through a doorway in a static wall.
+- Step and platforms: defaults; all four.
+- Ranges: a 0.8 m doorway; pull speed 1 to 4 m/s; a 400 N grab; start poses random.
+- Expected: [PROPOSED] no pass-through of the wall; joint error back under 5 mm within 1 s
+  of stopping.
+- Tolerance: [PROPOSED] joint error never above 20 mm. It is a product judgement
+  (section 10).
+- Catches: ragdolls that stretch (PROBLEMS.md P08); limbs pulled through the door frame.
+- Negative check: N-oracle: a trace with a joint error of 25 mm, and a trace with one
+  limb's centre on the far side of the wall, must be rejected.
+
+**AT-13-05. Rope** (G13.5)
+- Setup: two bodies joined by a rope of length L (one distance limit, `MATH.md` 11.4).
+- Step and platforms: defaults; all four.
+- Ranges: L 0.5 to 10 m; mass ratios up to 10:1 must pass; limits beyond 10:1 are measured
+  and stated.
+- Expected: the distance never exceeds L; a slack rope applies no force (free-fall
+  oracle).
+- Tolerance: the distance exceeds L by no more than 5 mm; the slack part within AT-03-01's
+  tolerance. Reason: a rope is one soft row (`MATH.md` 11.1).
+- Catches: a rope that pushes like a rod; a rope that stretches.
+- Negative check: N-oracle: a rod model (a distance held from both sides) must be rejected
+  by the slack part.
+
+**AT-13-06. Character move-and-slide, with moving platforms** (G13.6; BC-24 proposes
+"specified", and this file specifies it)
+- Setup: a character capsule driven by `character_move`. (a) Walls and slopes. (b) Moving
+  and turning platforms, with no input.
+- Step and platforms: defaults; all four.
+- Ranges: walking into a wall at any angle; slopes on both sides of the limit; a platform
+  moving at up to 5 m/s or turning at up to 1 rad/s.
+- Expected: (a) the character slides along the wall with its tangential speed kept; slopes
+  up to the limit are climbed, steeper ones are not. (b) The character keeps its place on
+  the platform, in the one update order of `MATH.md` 15.
+- Tolerance: tangential speed within 1%; the capsule never overlaps static geometry by
+  more than 1 mm (overlap checker); its place on the platform within 1 mm per tick.
+  Reason: 1 mm is the helper's skin (`MATH.md` 15).
+- Catches: a character that sticks to walls; one that slides off a platform
+  (PROBLEMS.md P19); an update order that changes.
+- Negative check: N-oracle: a model that takes the platform's motion one tick late must be
+  rejected (it lags by 83 mm at 5 m/s); a model that stops at a wall must be rejected by
+  the tangential-speed rule.
+
+**AT-13-07. Impact events** (G13.7)
+- Setup: bodies are dropped on the ground; one body lies at rest.
+- Step and platforms: defaults; all four.
+- Ranges: drop height 0.1 to 10 m.
+- Expected: one impact event per impact, with the impulse `m (1 + e) v` and the approach
+  speed `v = sqrt(2 g H)`; a body at rest for 600 ticks produces none; two runs give the
+  same list in the same order.
+- Tolerance: impulse within 2% + `2 m g h_tick`; approach speed between `v - 1.5 g h_tick`
+  and `v + (1 - 1/(2 n_sub)) g h_tick`, which is `v + 0.875 g h_tick` with the default
+  4 substeps (the lower bound and the impulse: changed in the fix run, review finding R6;
+  the upper bound: changed in fix run 2, review 2 finding N2, unreviewed (fix run 2); it
+  was `v`). Reason: both are read for the tick in which the body lands, and the speed at
+  that tick's start is up to `1.5 g h_tick` below `v`. The first text's flat 2% cannot
+  hold for low drops: 9.6% off at 0.1 to 0.2 m and 60 Hz in the model.
+  **Why the upper bound is not `v`** (derived from the step scheme, not fitted to a
+  result; `MATH.md` 9.6 has the derivation, check script F the model). A ball that starts
+  a tick more than `SPECULATIVE_MARGIN` above the ground has no contact row, so the sweep
+  stops it short of the ground and it keeps its end-of-tick velocity (`MATH.md` 10.4).
+  That velocity is one whole tick of gravity above the speed at the tick's start, and the
+  speed at the start was below `v - g h / 2` (`h` the substep). So the landing tick
+  starts below `v + g h_tick - g h / 2`. With the bound `v` the model of the engine as
+  specified failed in 2,896 of 4,000 drops at 60 Hz (the review's count, reproduced); with
+  this bound in 0 of 12,000 (1, 2, 4 and 8 substeps; 60, 120 and 240 Hz). The bound has
+  little slack: the model reaches 0.785 of the 0.875. With the sweep in the model the
+  impulse is off by up to `2.65 m g h_tick` and stays inside its tolerance (0.72 of it).
+  Added in fix run 2 [PROPOSED; unreviewed (fix run 2)], so that the wider bound cannot
+  hide a wrong report: the event's approach speed equals the ball's downward speed at the
+  start of the landing tick (its velocity read through the API at the end of the tick
+  before), within `1e-5 v`. Reason: that is the definition in `MATH.md` 13.2, and for a
+  ball with no spin on flat ground only `f32` rounding separates the two.
+- Catches: events from resting contacts; two events for one impact; an impulse that
+  leaves out the bounce.
+- Negative check: N-oracle: a model that reports `m v` as the impulse must be rejected for
+  every e above 0.05; a model that sends an event on every tick of a resting contact must
+  be rejected. Added in fix run 2 (unreviewed (fix run 2)): a model that reports the speed
+  with which the ball enters the substep of its first contact impulse (up to
+  `1.04 g h_tick` above `v` at 60 Hz in the check script) must be rejected, by the upper
+  bound or by the equality.
+
+**AT-13-08. The toolkit keeps no state** (G13.8)
+- Setup: every toolkit feature is driven for 300 ticks; then the world is saved, **all
+  toolkit objects are dropped and rebuilt from the handles**, the world is restored, and
+  the run continues.
+- Step and platforms: defaults; all four.
+- Ranges: every toolkit feature; save tick random in 1 to 300; 3 seeds.
+- Expected: hashes equal the uninterrupted run. A source check also confirms that
+  `phys_toolkit` has no `static`, no interior mutability and no field that is not a handle
+  or a constant setting.
+- Tolerance: none. Bit equality.
+- Catches: state hidden in the toolkit, which a snapshot would miss.
+- Negative check: N-mutation: keep the last grab target in a field of the toolkit object.
+  Both the hash part and the source check must fail.
+
+**AT-13-09. Grab yank next to a thin wall** (BRIEF section 9, "yanked by a joint or
+grab"; added in the fix run for review finding R16; unreviewed; no gate item of its own)
+- Setup: a body held by one grab joint (`MATH.md` 11.5) rests next to a thin static wall.
+  The grab's target jumps to a point on the far side of the wall and stays there.
+  **Written out in fix run 2 (review 2, finding N7; unreviewed (fix run 2)).** Gravity is
+  off and there is no ground, as in KT-3 part D; "rests" means "is at rest". The wall is
+  a static box with half extents (0.005, 2, 2) m centred at (0.005, 0, 0): 1 cm thick,
+  its near face the plane x = 0. The body is dynamic, awake, at rest (both velocities
+  zero) and not rotated: a box's faces are parallel to the wall's, a capsule's axis is the
+  y axis. Its centre of mass is on the x axis at x < 0, where the smallest distance
+  between the body and the wall's near face is the gap. The grab joint acts on position
+  only and is anchored at the body's centre of mass. Before the first tick its target is
+  set to (D, 0, 0) and stays there: straight through the wall, on the wall's normal
+  through the body's centre.
+- Step and platforms: 60 and 120 Hz, 120 ticks; all four.
+- Ranges: a 0.1 to 0.5 m body (sphere, box, capsule) 1 to 50 mm from a 1 cm wall; the
+  target 0.5 to 3 m beyond the wall; grab frequency and damping at their defaults; force
+  limit 20 to 300 N per kg of the body [PROPOSED]. (Fix run 2, N7: the sizes are full
+  extents: a sphere's diameter, each side of a box, a capsule's diameter and its whole
+  length, the length at least the diameter. Mass 0.1 to 100 kg. The gap is the 1 to
+  50 mm. D, the 0.5 to 3 m, is measured from the plane x = 0. At least 1,000 cases at
+  each tick rate.) Reason for the upper end: a grab is
+  limited in force, so it cannot add speed the way a rigid joint can. At 300 N per kg a
+  body at rest moves 52 mm in its first 60 Hz tick (check script J), which is beyond the
+  20 mm contact margin, so the sweep is needed. And a pull that lasts presses the body
+  into the wall by the soft contact's rest depth, `F / (m w^2)` (`MATH.md` 8.3): 8.4 mm
+  at 300 N per kg, plus the 2 mm slop. **Outside the envelope, stated (BRIEF section 9
+  asks for it):** above about 640 N per kg that rest depth alone passes 20 mm. No sweep
+  can change that. It is a property of soft contacts at 30 Hz, and a game that needs
+  stronger grabs must raise the contact frequency or accept the overlap.
+  **Not covered, stated (fix run 2, N7; unreviewed (fix run 2)):** (a) gravity, a ground
+  and friction. (b) An anchor away from the centre of mass. The centre gets the same
+  pull and the body spins as well: a 0.1 m cube held at the middle of a face under 300 N
+  per kg gains about 150 rad/s in one 60 Hz tick, three times the envelope's 50 rad/s
+  (check script S). (c) A body that is turned so that a corner hits first: a 0.1 m cube
+  that arrives at 5.5 m/s can leave one inelastic hit at up to 67 rad/s, also outside
+  the envelope (INFERENCE, a one-impulse estimate; check script S). (d) A target off the
+  wall's normal. (e) A grab with an angular part. KT-3 part D and AT-13-03 press a cube
+  into a wall with an off-centre grab, at 20 N per kg and from a 0.25 m gap.
+- Expected: 0 pass-throughs (the definition at the head of Phase 10). And the pull is
+  real: in a twin run without the wall the body's centre crosses the wall's plane (the
+  plane x = 0).
+- Tolerance: none.
+- Catches: speed that a grab adds inside a tick, with the sweep decided at its start; a
+  grab that sets the body's position.
+- Negative check: N-mutation: decide the sweep from the start-of-tick velocity (as
+  AT-10-06). At 60 Hz a body that starts 21 to 30 mm from the wall under a limit of 300 N
+  per kg must then end its first tick 22 to 31 mm past the wall's face (check script J).
+
+### Phase 14. Netcode readiness
+
+**AT-14-01. Save, restore, replay over random histories** (G14.1)
+- Setup: as AT-03-08 with every feature; bodies, shapes and joints added and removed;
+  properties changed.
+- Step and platforms: defaults; all four.
+- Ranges: 1,000 histories of up to 2,000 ticks.
+- Expected: after restore and replay the hashes equal the uninterrupted run's.
+- Tolerance: none. Bit equality.
+- Catches: any state outside the snapshot; a restore that depends on what the world held
+  before.
+- Negative check: N-mutation: drop one field from the snapshot writer (as AT-03-08).
+
+**AT-14-02. Static assets are not copied** (G14.2)
+- Setup: a world with a 100k-triangle mesh and 1,000 bodies.
+- Step and platforms: no stepping for the size part; all four.
+- Ranges: the mesh at 100k triangles and at ten times that; both snapshot kinds.
+- Expected: the snapshot's size does not change when the mesh grows tenfold. Sizes of both
+  snapshot kinds are measured and recorded for the benchmark scenes.
+- Tolerance: none. The two sizes are equal to the byte.
+- Catches: mesh data copied into every snapshot (PROBLEMS.md P12).
+- Negative check: N-oracle: a snapshot writer in the support folder that appends the mesh
+  must be rejected.
+
+**AT-14-03. Hostile bytes** (G14.3)
+- Setup: fuzzing of the portable loader (`NETCODE.md` 6).
+- Step and platforms: no stepping; all four.
+- Ranges: random bytes; valid images with 1 to 64 bytes flipped, truncated, extended, and
+  with every count and length field set to its extremes. At least 1e7 cases per gate; the
+  in-tree seeded fuzzer runs 1e5 in normal CI.
+- Expected: an error or a valid world. Never a panic, a hang, or an allocation larger than
+  the stated bound. After an error the old world is unchanged (hash).
+- Tolerance: none.
+- Catches: a loader that trusts a count or a length; a half-loaded world left behind.
+- Negative check: N-mutation: remove the bound check on one count field. The fuzzer must
+  find it within the gate's cases.
+
+**AT-14-04. Corrections** (G14.4)
+- Setup: KT-2 on this engine at shipped defaults. Also a sleeping stack whose states are
+  set to themselves, and then to their rounded values, with `WakeMode::Keep`.
+- Step and platforms: 60 Hz; all four.
+- Ranges: KT-2's scenes; varied runs of KT-2 with n 5 to 20 and cube side 0.3 to 0.8 m
+  under the same limits; sleeping stacks of 2 to 15 boxes.
+- Expected: KT-2's pass rule. The sleeping stack set to its own state stays asleep and its
+  hash does not change; with rounded states it stays asleep. A changed-bodies list names
+  exactly the bodies whose state was set or that woke. Added in the fix run (review
+  finding R7; unreviewed): two runs of the same input stream, one that reads the
+  changed-bodies list every tick and one that never reads it, have equal hashes at every
+  tick; after a restore the list names every body in use.
+- Tolerance: those of KT-2. With rounded states every body is within 0.866 mm of where it
+  was. Reason: that is the largest move rounding to 1 mm can make (check script,
+  section H).
+- Catches: as KT-2; a correction that wakes a resting stack (PROBLEMS.md P06); a hash that
+  depends on when the host reads the changed-bodies list (review R7).
+- Negative check: as KT-2 (section 2). N-mutation: wake on every state write. The sleeping
+  part must fail. N-mutation: put the changed-body bits into the hashed bytes. The two
+  runs' hashes must then differ.
+- Known limit for Phase 9 (the user's decision of 2026-12-04, D-023, point 1; unreviewed
+  (fix run 6)). KT-2's settle check changed in fix run 6: it measures each cube from its
+  settled pose, the centre at the end of tick 60. This test uses KT-2's procedure and so
+  uses the changed check; nothing in this test's own text changed. **The engine as
+  `MATH.md` specifies it is expected to FAIL this test in KT-2's run with 20 cubes, by
+  tipping** (section 2, KT-2, "Expected result of this engine"). The varied runs go past
+  the stable height as well: by review 4's statics a stack with contacts at 30 Hz stands
+  up to 10 cubes of 0.3 m, 12 of 0.5 m and 14 of 0.8 m, and the ranges here go to 20
+  cubes at every side. From models and statics; no engine exists. The test is judged as
+  written and is not on the table of section 1: a failure at gate G14.4 is a failure. Phase 9 has to
+  deal with the cause first (the paragraph at the start of Phase 9).
+
+**AT-14-05. The network lab re-runs** (G14.5)
+- Setup: `tools/netlab` is run twice with one command.
+- Step and platforms: 60 Hz; one native platform.
+- Ranges: the lab's own scenes and network settings (D-002).
+- Expected: every deterministic output (D-002: correction distances, counts, snapshot
+  bytes) is byte-identical between the runs. Bad results are in the output too. No pass
+  limit on the values.
+- Tolerance: none. Byte equality.
+- Catches: results that cannot be repeated; a report that leaves out the bad runs.
+- Negative check: N-mutation: seed the lab's latency model from the clock. The two runs
+  must then differ.
+
+**AT-14-06. Cost of re-simulating** (G14.6)
+- Setup: restore and re-run a number of ticks, timed as `BENCHMARKS.md` says.
+- Step and platforms: 60 Hz; the benchmark machine.
+- Ranges: 5, 10 and 25 ticks at the body counts of `BENCHMARKS.md`.
+- Expected: measured and reported. If it does not fit a 60 Hz frame, the report says so.
+- Tolerance: none. There is no pass limit; the test fails only if a number is missing.
+- Catches: a rollback claim with no measurement behind it (CLAUDE.md rule 18).
+- Negative check: the same run with a sleep of 5 ms added to each step in the harness
+  must report at least 5 ms more per tick, which shows the timer measures the step.
+
+**AT-14-07. The two snapshot kinds agree** (found missing)
+- Setup: one world restored twice: from the portable image (tree rebuilt) and from the
+  in-process snapshot (tree copied).
+- Step and platforms: defaults; all four.
+- Ranges: the worlds of AT-14-01; 3 seeds.
+- Expected: the same hashes for 600 ticks.
+- Tolerance: none. Bit equality.
+- Catches: results that depend on the shape of the broad-phase tree.
+- Negative check: N-mutation: emit pairs in tree order (as AT-04-02).
+
+### Phases 15 to 18
+
+**AT-15-01. Optimisation keeps the hashes** (G15.2)
+- Setup: the hash files of AT-03-09 and of every later scene, before and after each
+  optimisation commit.
+- Step and platforms: 60 Hz; all four.
+- Ranges: every hashed scene.
+- Expected: the files are unchanged by each optimisation commit, or the change carries a
+  new determinism version that you approved.
+- Tolerance: none.
+- Catches: an optimisation that changes results without saying so.
+- Negative check: N-mutation: reorder one sum in the solver. The files must differ.
+
+**AT-15-02. Any thread count** (G15.3)
+- Setup: the scenes of AT-09-04 and AT-14-01.
+- Step and platforms: 60 Hz; the three native platforms.
+- Ranges: 1, 2, 4, 8 and 16 threads.
+- Expected: identical hashes.
+- Tolerance: none.
+- Catches: results that depend on thread timing or on how work is split.
+- Negative check: N-mutation: add up the islands' results in the order the threads
+  finish.
+
+**AT-16-01. Misuse of the C interface** (G16.1)
+- Setup: every exported function is called wrongly. A C++ program that includes the header
+  is built and run in CI.
+- Step and platforms: no stepping; the three native platforms.
+- Ranges: null pointers, short buffers, wrong strides, stale handles, and calls from two
+  threads at once.
+- Expected: an error code each time.
+- Tolerance: none.
+- Catches: an export that trusts its caller; a header that C++ cannot include.
+- Negative check: N-mutation: remove the null check from one export. The run must crash
+  or report it.
+
+**AT-16-02. Record and replay** (G16.2)
+- Setup: a recorded session of every sample scene is replayed from the file.
+- Step and platforms: 60 Hz; all four, and a file recorded on one platform is replayed on
+  another.
+- Ranges: every sample scene; 600 ticks each.
+- Expected: the replay is bit-exact.
+- Tolerance: none.
+- Catches: input left out of the recording; a replay that depends on the machine.
+- Negative check: N-oracle: a recording with one input removed must give different
+  hashes.
+
+**AT-16-03. Errors and capacities are documented** (G16.4)
+- Setup: a script reads the error codes from the header, the messages from the library,
+  the README, and the capacities from `phys_world_get_capacity`.
+- Step and platforms: no stepping; one native platform.
+- Ranges: every error code; every capacity in `ARCHITECTURE.md` 8.
+- Expected: every error code has a message and a README entry; every capacity in
+  `ARCHITECTURE.md` 8 is reported by `phys_world_get_capacity`.
+- Tolerance: none.
+- Catches: an error code nobody explained; a limit the host cannot read.
+- Negative check: N-mutation: add an error code with no README entry. The script must
+  fail.
+
+**AT-17-01. Native and web agree** (G17.2)
+- Setup: one shared scene, run natively and in wasm32 in a headless browser in CI.
+- Step and platforms: 60 Hz; one native platform and wasm32.
+- Ranges: the scenes of AT-03-09; 600 ticks.
+- Expected: the same hash.
+- Tolerance: none.
+- Catches: a web build that takes another code path.
+- Negative check: N-mutation: call the browser's `Math.sin` in the web build.
+
+**AT-17-02. The web work does not touch the core** (G17.3)
+- Setup: a source check over the core crates, and a diff of the ABI header.
+- Step and platforms: no stepping; CI.
+- Ranges: every file under `crates/phys_math`, `phys_collision`, `phys_dynamics`,
+  `phys_world`, `phys_toolkit` and `phys_ffi`.
+- Expected: no file contains `target_arch = "wasm32"` or a web feature flag; the ABI
+  header is unchanged by the web work (diff).
+- Tolerance: none.
+- Catches: browser limits that weaken the core or the C ABI (CLAUDE.md rule 12).
+- Negative check: N-mutation: add one `cfg(target_arch = "wasm32")` line to a core crate.
+  The check must fail.
+
+## 4. Gate items that are not automated tests
+
+| Gate | Evidence |
+|---|---|
+| G0.1 to G0.7 | Phase 0 documents (approved, tag `phase-00-approved`) |
+| G1.1 | `ARCHITECTURE.md` (crates, layout, step order, API, rejected options); `MATH.md` |
+| G1.2 | `MATH.md` 8.7, the solver comparison plan |
+| G1.3 | `DETERMINISM.md` |
+| G1.4 | `NETCODE.md` |
+| G1.5 | `FFI.md` |
+| G1.6 | this file |
+| G1.7 | section 8 of this file |
+| G1.8 | `docs/benchmarks/BENCHMARKS.md`; the review in `docs/phases/phase-01/NOTES.md` |
+| G2.1 | layout check in the gate; `cargo fmt --check`, `cargo clippy`, `cargo test` |
+| G2.2 | `python tools/gate/selftest.py` (you run it) |
+| G2.3 | the guard blocks a real edit attempt; shown in NOTES.md |
+| G2.4 | a HashMap added in a throwaway copy fails lint; command and output in NOTES.md |
+| G2.5 | CI run links for the three systems and the wasm32 build |
+| G2.6 | `acceptance/Cargo.toml` |
+| G2.7 | KT-2 and KT-3 results in DECISIONS.md |
+| G4.4 | viewer checklist; `cargo tree -p sandbox_desktop` shows no physics code of its own; E10 |
+| G5.3 | spike report and go or no-go in DECISIONS.md |
+| G8.1 | prototype numbers in DECISIONS.md, against `MATH.md` 8.7 |
+| G11.2 | you install it in a fresh Unity project from the README alone |
+| G11.3, G11.5 | sample scenes listed for E10; the coexistence section of the Unity README |
+| G11.6, G18.1 | recorded feedback, or the recorded absence of it |
+| G15.1, G15.4 | profiles and the met-or-missed table in `BENCHMARKS.md` |
+| G16.3, G16.5, G16.6 | debug-draw checklist; docs; the platform table with tested status |
+| G17.1 | showcase checklist with live draw calls, body counts and physics time |
+| G18.2 to G18.4 | license list (`cargo deny` or equal), version policy, claim-to-test table, release notes |
+
+## 5. "Every gate" E1 to E11
+
+| Item | How it is checked |
+|---|---|
+| E1 | your outside copy of `gate.py report` |
+| E2 | `cargo test --workspace` and `cargo test --workspace --release`, all earlier `pNN_*.rs` |
+| E3 | the criteria table in each phase's NOTES.md names a test from this file or a command |
+| E4 | AT-03-08's schema-driven coverage, extended by each phase's own restore test (AT-09-05, AT-12-04, AT-13-08, AT-14-01) |
+| E5 | AT-03-09's CI hash comparison, with each phase's scenes added |
+| E6 | AT-03-10, with each phase's scenes added |
+| E7 | `BENCHMARKS.md` and raw output files under `docs/benchmarks/` |
+| E8 | "Known limits" in NOTES.md; the README's "What exists today" names a test per line |
+| E9 | `PNN-gate-REVIEW.md` |
+| E10 | the "Scenes to open" list in NOTES.md, from phase 4 |
+| E11 | your approval, tag and lock |
+
+### What G1.8, E8 and E11 require, written out (unreviewed (fix run 6))
+
+Fix run 6; the user's decision D-023, point 5; review 4 rated the three NOT MET
+(unreviewed (fix run 6)). The roadmap's words are quoted.
+`docs/phases/phase-01/NOTES.md` says for each what fix run 6 did and what is left.
+
+| Item | The roadmap's words | What it takes | Who can do it |
+|---|---|---|---|
+| G1.8 | "Benchmark plan with no invented numbers. A fresh-context review of all documents." | (a) Every result cell of `docs/benchmarks/BENCHMARKS.md` says NOT RUN until a number comes with its command and raw output; every other number there is a scene size, a goal with its source, or arithmetic that the text itself calls "not a measurement" or "not a benchmark" (the cost of a rollback in steps; the byte sums and the operation count of the check script). (b) A review of the Phase 1 documents by a session that did not write them, saved as `P01-fresh-context-REVIEW-N.md`. Review 4 read it as: the newest such review must not say FAIL. No review so far has read every document in full; each lists what it did not read | (a) a document: the 15 result cells and the 4 goal cells say NOT RUN, and the text check counts them; I read the plan again in fix run 6 and found no measured or estimated time in it. (b) only the user can order the review, and only a reviewer can write it. A fix run cannot review its own text |
+| E8 | "Known limits are written down. README.md matches what exists, and each capability it lists names a passing test or benchmark." | (a) Every limit that a model, a review or the design itself has shown is written where the claim it limits stands, and listed in NOTES.md, "Known limits". (b) README.md's "What exists today" is true. (c) Each engine capability it lists names a passing test or benchmark | (a) a document: the list is in NOTES.md and `docs/STATUS.md`. (b) and (c): README.md lists no engine capability today, and there is no engine. Fix run 6 was told not to edit README.md. Whether it needs a line for Phase 1's documents after approval is the user's to say |
+| E11 | "I approve: tag and lock, following PROMPTS.md." | The user's yes or no on every decision that waits (D-009 to D-018, and what the runs chose inside D-019 to D-023), the twenty-one differences of D-015 read, the outside gate report with no RED (E1), then the three steps that `docs/prompts/PROMPTS.md` lists under "Approving a phase": the lock, the commit "P01 approved" and the tag `phase-01-approved` | only the user. A document can only list what waits; NOTES.md has the list |
+
+- **After the approval run (2026-12-05; unreviewed (approval run)).** The table above is
+  as fix run 6 wrote it. Since then:
+  - **G1.8.** A fifth fresh-context review read fix run 6
+    (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`: PASS with known limits). It
+    was ordered narrow and rated G1.8 NOT MET on its own. On 2026-12-05 the user decided
+    that G1.8 is met by the series of reviews 1 to 5, and stated the gap that leaves
+    (D-024).
+  - **E8.** Review 5 rated it MET, with two gaps in KT-2's text (its findings n1 and
+    n2). KT-2 now has both, in marked notes. README.md is unchanged.
+  - **E11.** The user's yes to D-009 to D-018 and to the choices inside D-019 to D-023
+    is recorded in `docs/DECISIONS.md`, dated 2026-12-05. Still the user's to do: the
+    lock of this file, the outside gate report (E1), and the steps of
+    `docs/prompts/PROMPTS.md`, "Approving a phase".
+
+## 6. Tests I found missing from BRIEF section 9 and the roadmap
+
+AT-03-06, AT-03-12, AT-03-13, AT-05-03, AT-06-06, the tipping case of AT-08-03, AT-08-12 to
+AT-08-16, AT-09-06 as a named test, AT-14-07, and the tree-rebuild part of AT-04-02.
+Added in the fix run (unreviewed): AT-07-05 and AT-12-06 (review finding R20), AT-13-09
+(R16), AT-10-08 and AT-10-09 (R3).
+Each says "found missing" where it is defined. None has a gate number of its own. If you
+want them enforced by the gate, they need roadmap lines (a locked file).
+
+## 7. Tests that special casing could pass, and what prevents it
+
+| Risk | Tests exposed | What prevents it |
+|---|---|---|
+| Return a hard-coded number for a fixed input | every analytic test | ranges, 3 seeds, and one seed the reviewer picks (section 1) |
+| Detect the test scene (body count 15, cube 0.5 m, 5,000 bodies) | AT-09-01, AT-09-04, AT-13-01 to AT-13-03, AT-14-04 | these scenes are fixed by BRIEF and D-002, so this engine's tests also run them varied; each test states its own varied ranges and limits. The kill tests of section 2 have no varied runs. cargo-mutants and the gate review read the diff for constants |
+| Sleep everything to pass a stability test | AT-09-01, KT-2 | both run with sleeping disabled |
+| Damp or clamp velocity to pass energy and blow-up tests | AT-13-02, AT-12-03, AT-08-13 | AT-03-01, 05 and AT-08-09 fail with any hidden damping; AT-10-01 checks arrival time, so a speed cap fails |
+| Copy expected values from the engine | all | every expected value above is a formula or a support-folder oracle in `f64`; no golden numbers. Hash tests compare run against run, never against a stored hash |
+| Different code under test | all | acceptance tests link the same crates as the sandbox and FFI (G2.6); no `cfg(test)` in core crates outside unit-test modules (lint in Phase 2) |
+| Weak oracle sharing a bug with the engine | AT-06-01, AT-06-05, AT-07-01 | the oracles share no code with the engine: they are written from the definitions, in `f64`, in the support folder. One method is shared (review finding R17): for two overlapping polytopes the overlap checker and the engine both use a separating-axis test. The checker tries every axis and has no pruning, no preferred-axis rule and no clipping, so a mistake in those parts of the engine is caught; a mistake in the idea itself would not be. For shapes that are apart, the distance oracle uses no separating axis and no support function, so the engine's GJK is tested by a different method |
+| Pass determinism by doing nothing | AT-03-09, AT-15-02 | each hashed scene must also pass its physical test in the same run |
+| Capacity test passed by a huge hidden buffer | AT-04-04, AT-07-05, AT-08-11, AT-12-06 | the tests read the capacity through the API and fill to exactly one past it |
+
+## 8. Every item in PROBLEMS.md
+
+"Feature" is what the engine provides. "Test" is what shows it. Items marked NETCODE or
+GAME there are not solved by an engine; the engine's part is listed.
+
+| ID | Problem | Feature | Test or scope |
+|---|---|---|---|
+| P01 | Smooth physics for other players | cheap step, snapshots, correction API | AT-14-04, AT-14-05, AT-14-06. Smoothing itself: out of scope (netcode and rendering) |
+| P02 | Grab differs by frame rate | fixed tick; grab is a joint inside the world | AT-13-01, AT-03-07 |
+| P03 | Two carriers fight | force-limited grab joints, 1 to 4 holders | AT-13-02, AT-14-05 |
+| P04 | Holder sees flicker | correction API, changed-body list | AT-14-04, AT-14-05. Predicting the holder: out of scope (netcode) |
+| P05 | Replicated constraints desync | joint state in snapshots | AT-12-04, AT-14-01 |
+| P06 | Resting object jitters on the client | set state without waking; rounded corrections | AT-14-04 (KT-2) |
+| P07 | One machine in charge feels laggy | both models supported | AT-14-05 shows both. Fixing lag: out of scope |
+| P08 | Ragdolls stretch or explode | bounded push-out, joint limits | AT-12-03, AT-13-04 |
+| P09 | Restored world drifts | complete snapshots | AT-03-08, AT-14-01 |
+| P10 | Changes outside the step | commands are part of the input stream; state set through one API | AT-14-01 |
+| P11 | Untrusted state is unsafe | validated portable image | AT-14-03 |
+| P12 | Snapshots with meshes too large | assets by ID and hash | AT-07-04, AT-14-02 |
+| P13 | No one networking model | rollback and host-authoritative support | AT-14-05 |
+| P14 | Re-simulation too expensive | measured cost; small-scene rollback goal | AT-14-06, `BENCHMARKS.md` |
+| P15 | Networked ropes jitter | rope as one distance limit | AT-13-05. Network part: out of scope |
+| P16 | Held objects clip into walls | force-limited grab, CCD, overlap recovery | AT-13-03, AT-13-09, AT-10-06, AT-12-05 |
+| P17 | Predicted collisions worsen with latency | none can fix it | measured only: AT-14-05 |
+| P18 | Large mass ratios jitter | substeps, soft constraints | AT-09-02, AT-12-02, limits reported |
+| P19 | Characters on moving platforms | character helper, one update order | AT-13-06. Network part: out of scope |
+| P20 | Hard to see why physics misbehaved | record and replay, debug drawing | AT-16-02, G16.3 |
+| P21 | Built-in Unity physics not enough | the Unity package as a whole | G11.2, G11.6, G18.1 (people, not a test) |
+| P22 | Fast bodies pass through geometry | TOI sweep inside a stated envelope | AT-10-01 to AT-10-09. Teleported bodies: overlap recovery, AT-08-13 |
+| P23 | Full capacity drops contacts silently | refuse and report | AT-04-04, AT-07-05, AT-08-11, AT-12-06 |
+| P24 | Replacing Unity physics costs components | own components; backend API only if G5.3 says go | G5.3, G11.5. Not solved by a test; stated as a cost in the README |
+
+## 9. Under Path B (build on Box3D or Rapier)
+
+Path A or B is still open until the G2.7 results (D-001 and D-006; the first text cited
+D-005, which only places the kill tests). If you choose B:
+- **Still used:** KT-2 and KT-3; phase 13 (toolkit) and phase 14 (netcode) tests, run
+  against the outside engine through the toolkit; AT-05-xx, AT-11-xx, AT-16-xx (the Unity
+  and ABI work); AT-03-07 (fixed step); the oracles and the overlap checker.
+- **Unused:** phases 3, 4, 6, 7, 8, 9, 10 and 12 as tests of this project's own code. Some
+  would become a conformance check of the chosen engine, with its failures reported and
+  not fixable here.
+- **Changes meaning:** determinism tests would test someone else's guarantee.
+
+## 10. What I am least sure about
+
+1. **AT-09-01's 10 mm and KT-3 part D's 5 mm.** A soft contact rests deeper under load by a
+   known amount (`MATH.md` 8.3). With the softness Box2D ships (30 Hz) the 15-box stack
+   sits 7.7 mm deep at its lowest box-on-box contact before any slop, and the wall press
+   2.25 mm. The limits are reachable only with small slop (2 mm) or stiffer contacts.
+   This engine may fail its own limit at first. That would be reported, not hidden.
+2. **AT-03-04 and 05 assume the splitting rule for rotation.** It came out of this run's
+   check script, not out of Phase 0. If it turns out to work badly with contacts, those
+   two limits must be set again by you.
+3. **The [PROPOSED] limits in phases 10, 12 and 13** (20 mm, 5 mm, 5 m/s and so on) are
+   product judgements with reasons, not derivations.
+4. **KT-3 part C's fixed 0.1 J** replaces "1% of peak" for the opposing cases. It is in the
+   spirit of D-002 and it is not its literal text.
+5. **Whether one settings grid is fair to every outside engine.** It names the three
+   settings I know all of them have. An engine expert might pass with a setting I left out.
+
+Added in the fix run (unreviewed):
+
+6. **The fixes themselves.** Section 2 was rewritten in the fix run, every test of
+   section 3 got new text (the fields it lacked), and five tests are new (AT-07-05,
+   AT-10-08, AT-10-09, AT-12-06, AT-13-09). The same author wrote the first text and the
+   fixes. Seven times in the fix run a rule, a model or a check of mine was wrong before
+   it was right (rows R2, R3, R11, R13, R15, R16 and R21 of the table in NOTES.md).
+7. **KT-3 part C, two grabbers pulling against each other.** The result depends on how an
+   engine's joint behaves at its force limit. A correct outside engine could fail there.
+   That is what D-002's rule says, and it would be reported as such (D-015).
+8. **Tolerances that the fix run changed.** AT-08-06's first term is now written with the
+   tick, which widens it; its added term shrank from `g` x 25 mm to `g` x 2 mm. AT-13-07's
+   impulse bound is wider. AT-08-03's tipping cases are drawn from a smaller part of the
+   ranges. Each has its reason in the test. Each is still my choice.
+9. **Phase 10.** The sweep rules behind AT-10-01 to AT-10-09 are my own design (D-017, not
+   approved). The models are a spinning box against a plane and scenes in one dimension.
+   Not modelled: a bullet pressing a pinned body, a fast body against a moving kinematic
+   shape, and meshes.
+10. **AT-13-09** covers grab force limits of 20 to 300 N per kg. Above about 640 N per kg a
+    lasting pull sinks the body more than 20 mm by the soft contact's rest depth alone
+    (`MATH.md` 10.4). The test does not cover that range. That is a stated limit of the
+    engine as specified.
+11. **The distance oracle** (section 1) is specified here and modelled for boxes in the
+    check script. The real one is Phase 6 work and has to be checked again there. The
+    segment-to-segment routine in the model is written from memory of a textbook
+    (UNVERIFIED) and checked against a second method.
+12. **No test moves a contact normal across the tangent-basis switch** (`MATH.md` 9.2,
+    D-018). The model in the check script covers it. An acceptance test does not.
+
+Added in fix run 2 (unreviewed (fix run 2)):
+
+13. **O-1, still open after fix run 3: the stay cases of AT-08-03 at the corner of their
+    range (and one case of scene 5 of `MATH.md` 8.7).** (Rewritten in fix run 3;
+    unreviewed (fix run 3). All numbers are from check script R: a model of one box on
+    four corner points, no engine.) Fix run 2 found two things. (a) The test said "placed
+    at rest" and not how deep: placed touching, 28 of 43 modelled stay cases moved 1 mm
+    or more. (b) Started `LINEAR_SLOP` deep all 43 stayed, but at the corner of the range
+    (`tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s`) 16 of 60 slid away: a corner ended the
+    first tick slipping at up to 17 mm/s, `MATH.md` 9.3 sorted it as kinetic, and `mu_k`
+    could not stop the box. **What fix run 3 did, on the user's decision (D-020):**
+    AT-08-03 now states the start and a settling time, which settles (a); and 9.3 now
+    needs two tick starts in a row above `STATIC_FRICTION_SPEED` before a point is
+    kinetic. **What that reached: 10 of 60, not 0.** On four sets of 60 corner boxes: 33
+    of 240 at 60 Hz, 8 of 240 at 120 Hz. With no point ever sorted kinetic, 3 of 60 still
+    slide away on static friction alone, so no change to 9.3 can reach 0: part of the
+    cause is the third branch of `MATH.md` 9.1. Fix run 2's sentence here, that the
+    friction rule at the limit changes the count "and not the cause", was wrong. In the
+    middle of the range nothing fails: 0 of 43. No limit was widened. **The option that
+    does better in the model, offered and not adopted:** the review's option (b) for the
+    limit (the exact one-point law, D-018). With the same 9.3 and the same settling: 1 of
+    60 (1.009 mm in the settling, then it holds), on the four sets 8 of 240 at 60 Hz with
+    5 sliding away, and 0 of 240 at 120 Hz. So (b) does not reach 0 at 60 Hz either. It
+    is the user's choice: rule (a) of D-019 stays until then.
+    **O-1 after fix run 4: left as a known limit (the user, 2026-12-04, D-021, point 2;
+    unreviewed (fix run 4)).** The stay cases at that corner are PROVISIONAL: measured
+    and reported, not judged, until Phase 8 has revisited them (section 1, the table).
+    The stay range was not narrowed, no rule changed and option (b) is not written out.
+    The two 1 mm limits stay as written (D-021, point 4). What stays uncertain: only
+    the corner itself is marked. The model has not mapped how far from the corner a box
+    still slides away (0 of 43 random cases in the range fail, 10 of 60 at the corner).
+    A judged case close to the corner could therefore fail in an engine; that would be
+    a failure of the test and would be reported as one. And scene 5 of `MATH.md` 8.7
+    is not PROVISIONAL: its hurdle is judged as D-014 fixes it, and the model still
+    says that Soft Step fails it on one stay case.
+    **O-1 after fix run 5: the rule at the limit was replaced, the count fell, and it
+    is still not 0 (the user's decision of 2026-12-04, D-022; unreviewed (fix run 5)).**
+    Review 3 mapped what the paragraph above called uncertain. With the rule of fix
+    runs 2 to 4, judged stay cases failed well away from the corner: 6 of 40 with
+    `tan(theta)` from 0.85 to 0.9 of `mu_s`, at any `mu_k` (M1), because the third
+    branch of that rule was not the exact law for a box corner (M2). The user had
+    `MATH.md` 9.1 rewritten with the exact law for one point, solved by a fixed number
+    of Newton steps (five; D-018), and ordered a dense sweep with the condition "0
+    failures" for removing the corner's PROVISIONAL mark. **The sweep, 950 stay cases
+    in check script U: 0 of 950 fail at 120 Hz; 11 of 950 fail at 60 Hz.** 0 of 350
+    random cases (whole range, and the band 0.85 to 0.9); 1 of 100 on the face
+    `tan(theta) = 0.9 mu_s`; 2 of 40 on the face where the box is as tall as the range
+    allows; 0 of 220 in the other rows; 8 of 240 at the corner (33 with the old rule).
+    Six of the 11 slide away; five move 1.0 to 1.2 mm in the settling and then hold.
+    Scene 5 of `MATH.md` 8.7 is cleared in the model: 0 of 23 and 0 of 27. **What is
+    left of the cause:** with no point ever sorted kinetic, no corner box slides away
+    (6 of 240 still move 1.0 to 1.6 mm in the settling). So the direction at the limit
+    is no longer a cause. What is left is the first ticks of a very tall box at 60 Hz
+    and the sorting of `MATH.md` 9.3. **As ordered, nothing was done about it:** the
+    PROVISIONAL mark and its row stand, nothing else was marked, no range was narrowed
+    and no limit widened. The 3 failing cases off the corner are judged cases. It is
+    the user's to decide. The numbers by row are in `docs/phases/phase-01/NOTES.md`.
+    **O-1 after fix run 6: counted as `MATH.md` 8.4 writes the depth, and the failing
+    group made PROVISIONAL (the user's decision of 2026-12-04, D-023, point 2;
+    unreviewed (fix run 6)).** Review 4 (finding m1) found that the model read a box
+    corner's depth with the rotation of the tick start, where 8.4 says "from the
+    current poses". Read as 8.4 writes it, the same sweep gives **5 of 950 at 60 Hz
+    (2 slide away) and 0 of 950 at 120 Hz**: 2 of 710 off the corner and 3 of 240 at
+    it. The count depends on that reading and on how the normal row is read inside
+    the slop band: the four combinations give 11, 5, 5 and 1 of 950. So the count is
+    a property of the first ticks of a very tall box, and it is sensitive. The user
+    marked the failing group PROVISIONAL at 60 Hz ticks (section 1, the third row;
+    AT-08-03, the second PROVISIONAL line): height within 6% of the tallest allowed,
+    slope under 19 degrees, `tan(theta) / mu_s` above 0.86. What stays uncertain:
+    (a) the three numbers of the group were read off the model's five failing cases.
+    An engine may fail a judged case just outside the group; that would be a failure
+    of the test and would be reported as one. (b) The group is wider than the
+    failures: 121 of the 950 modelled cases are in it, and 116 of them stay. (c) The
+    older corner row was not changed and now covers cases that no longer fail in the
+    model; whether to narrow it is a question in NOTES.md. (d) Scene 5 of `MATH.md`
+    8.7 is not PROVISIONAL and is cleared in the model with either reading.
+14. **O-2, fixed in fix run 3 with one thing left: AT-08-01's `d` has a term for the
+    tick.** (Rewritten in fix run 3; unreviewed (fix run 3).) Fix run 2 found that the
+    slip ends at a tick boundary, up to one tick after the analytic time, and the sphere
+    rolls on meanwhile. One tick of rolling is `0.477 mu / v0` of `d` (with `v0` in
+    m/s): 43% at `v0` 1, `mu` 0.9; 0.5% at `v0` 10, `mu` 0.1; under 2% only where
+    `mu / v0` is under 0.042 s/m. In the model a correct sphere was off by 11.0%, and
+    128 of 308 were outside the 2% at 60 Hz. On the user's decision (D-020) the far side
+    of the limit now has that one term, `5 v0 h_tick / 7`, with its derivation in the
+    test, and every modelled sphere is inside. **Left:** the near side has no term. The
+    sphere is behind the analytic path by up to `v0 h / 7`, which is 2.08% of `d` at one
+    place in the ranges; the model is 1.86% short there. A second, smaller term would
+    close it and is the user's to decide. And where `mu / v0` is large the far side is
+    wide, so the distance limit shows little there; the speed limit carries the
+    negative checks.
+    **O-2 after fix run 4: the near side has its term (the user, 2026-12-04, D-021,
+    point 3; unreviewed (fix run 4)).** The near side of the limit is now
+    `d - 2% - v0 h / 7`, with the derivation in the test: one step takes the friction
+    off the speed before it moves the sphere, so a sliding sphere ends up to `v0 h / 7`
+    behind the analytic path. In the model the sphere at the 1.86% place uses 0.46 of
+    the new limit, which is 4.08% of `d` there. What stays as it was: where `mu / v0`
+    is large the far side is wide, and the speed limit carries the negative checks.
+    New with this term: it grows with the substep, so with one substep it is 8.6% of
+    `d` at `v0` 1, `mu` 0.9.
+15. **Friction at the limit for a point that is only a little over it** (`MATH.md` 9.1,
+    "known limit of branch 2"). The boxes and the sphere of AT-08-01, 03 and 04 pass
+    through that range in the model and stay inside their limits. No test looks at it
+    alone, and stacks were not modelled with the new rule.
+    **After fix run 5 (unreviewed (fix run 5)): that limit is gone with the branch.**
+    The rule of `MATH.md` 9.1 is now the exact law for one point, and a point a little
+    over the limit gets the exact impulse in one application. What is uncertain now is
+    different: (a) five Newton steps are exact to rounding for a box and for the single
+    bodies that were sampled, and leave an error for a body whose `K_t` is far more
+    uneven (0.004 degrees at a condition number of 100, 1 degree at 1,000; the table
+    in `MATH.md` 9.1), and the tests with shapes other than boxes and spheres were not
+    checked for how uneven their `K_t` is; (b) its cost, 166 operations per pass for
+    each point at the limit, is counted and not measured; (c) stacks were modelled with
+    it only up to what item 20 says.
+    (Fix run 6, review 4 findings m2 and m3; unreviewed (fix run 6). Two corrections
+    to (a). "Exact to rounding for a box" holds for a contact point on or inside the
+    box; a point up to `SPECULATIVE_MARGIN` outside a small box has a `K_t` up to
+    about 41 uneven, where five steps leave under 1e-4 degrees. And the errors quoted
+    are the largest in 4,000 samples, not bounds: the largest found at a condition
+    number of 1,000 is 1.09 degrees, and at 1,000,000 it is 7.5 degrees.)
+16. **AT-13-07's upper bound is wider than it was, and your preferred option was not
+    taken** (review 2, finding N2; D-019). The bound is derived, and the test now also
+    checks the reported speed against the ball's own velocity. What the event reports
+    after a sweep stop is the velocity the ball really carries in the engine, which is up
+    to `0.875 g h_tick` (0.14 m/s at 60 Hz) above the speed of the ideal fall. Reporting
+    "the closing speed at the moment of the hit" instead keeps the old bound in the model,
+    and needs new state; it is question 3 in NOTES.md.
+17. **O-3 after fix run 3: AT-10-08 says how the pushed body is turned, and its speed
+    rule was checked in a model of the scene. The check found a new open point, O-4.**
+    (Rewritten in fix run 3; unreviewed (fix run 3). Numbers from check script T, a
+    model in three dimensions, no engine, no sweep.) Fix run 2 found that the test did
+    not say how the body is turned and that its speed rule came from a one-dimensional
+    model. On the user's decision (D-020) the body is now square on to the plate, which
+    of the three ways listed then is the one that needs no new number. **A turned body
+    is in no test:** in the model 210 of 389 boxes turned at random are outside the
+    speed rule, and in 11 of 400 the box is more than 15 mm inside the plate at a tick
+    end (at most 175.7 mm). The model has no sweep. In each of those cases the body
+    moves 40 mm or more in that tick, so in an engine it is a swept body there
+    (`MATH.md` 10.2); what the sweep then does was not modelled. A test for turned
+    bodies would need its own rule and a model with the sweep.
+    **O-4, open: for a box, a capsule and a hull hit square on, the model says the
+    solver as `MATH.md` 8.5, 8.6 and 9.6 write it does not give the plate's speed.**
+    Outside the rule's upper bound (the plate's speed + 0.1 m/s) in 107 + 109 + 90 =
+    306 of 900 cases, by up to 2.15 m/s, with spin up to 18.8 rad/s. The sphere holds
+    (0 of 300) and so does the lower bound (lowest 0.9998). Two causes in the model:
+    one solve pass per substep, and the pass of 9.6 run for a pair with restitution 0.
+    With the solve run to the end and without that pass the rule holds (0 of 120). The
+    rule's two numbers are unchanged. Ways to settle it, and none is adopted:
+    (a) change the solver's defaults or the rule of 9.6 (more passes; no pass of 9.6
+    where restitution is 0), which is a change to D-014's fixed settings and to the
+    solver; (b) keep the solver and write the upper bound for the sphere only, with the
+    other shapes measured and reported; (c) keep the solver and give the other shapes a
+    derived, much weaker bound (no speed gained in the plate's frame: at most twice the
+    plate's speed); (d) leave the test as it is and let Phase 8's prototypes show
+    whether a real engine does this. Until one is chosen, (d) is what the documents say.
+    **O-4 after fix run 4: the user chose (d) with a safeguard (2026-12-04, D-021,
+    point 1; unreviewed (fix run 4)).** The upper bound stays for the sphere. For the
+    box, the capsule and the hull it is PROVISIONAL: measured and reported, not judged,
+    until Phase 8 sets it from the prototypes of gate G8.1 (section 1, the table). The
+    lower bound is judged for every shape. The solver was not changed and neither
+    number of the rule changed. What stays uncertain: whether a real engine shows the
+    excess at all, and so whether Phase 8 will keep the 0.1 m/s or need another bound.
+    **O-4 after fix run 5 (unreviewed (fix run 5)): unchanged.** The model uses the
+    friction rule of `MATH.md` 9.1. With the rule of fix run 5 it gives 108 + 109 + 89 =
+    306 of 900 above the bound, by up to 2.20 m/s, with spin up to 32.3 rad/s; a box
+    turned at random is outside the rule in 225 of 400 cases and more than 15 mm inside
+    the plate at a tick end in 12 of 400 (at most 175.0 mm). The counts above are fix
+    run 3's. The friction rule is not the cause.
+18. **AT-13-09 covers one kind of yank** (finding N7): a pull through the centre of mass,
+    straight at the wall, on a body that is not rotated, with no gravity. The test says
+    what it leaves out and why two of those cases are outside the envelope. No test
+    yanks a body by an off-centre grab next to a wall.
+19. **AT-07-05's largest mesh may be reported NOT RUN on a host that refuses 201 MB**
+    (finding N9). That is a limit of the host, and the test prints it. Whether the CI's
+    wasm host grants the memory is UNVERIFIED.
+20. **O-5, new in fix run 5 and open: the 15-box stack of AT-09-01 does not rest in a
+    model of the solver as `MATH.md` writes it** (unreviewed (fix run 5); check script
+    U, `stack_run`: cubes on four corner points per interface, the rows of 8.4 in the
+    order of 8.5, 60 Hz, 4 substeps, `CONTACT_HERTZ` 30; double precision; no engine).
+    The user ordered a resting stack case for the new friction rule. Stacks of 8 and
+    10 cubes of 0.5 m rest inside this test's limits (10 cubes: 0.11 mm of movement
+    in the 1,000 ticks, 7.2 mm deep), with the new rule and with the old one alike.
+    **12 cubes creep 15 mm in the 1,000 ticks. 13 and 15 cubes fall over**, with
+    either friction rule: more than 1 m of movement and more than 40 mm of overlap.
+    The friction rule is not the cause. INFERENCE, from a statics estimate that is
+    apart from the model: a soft contact point is a spring whose stiffness comes from
+    the mass at the point and not from the load (`MATH.md` 8.3), so each interface is
+    a soft hinge, and a stack of 0.5 m cubes buckles above 12 cubes at 30 Hz and above
+    19 at 60 Hz. With the contact frequency at 45 and at 60 Hz in place of 30, which
+    `MATH.md` does not have, the 15 cubes do not fall in the model, and they still move
+    5.8 mm and 20.4 mm in the 1,000 ticks, more than this test's 2 mm; the estimate
+    does not explain that. Item 1 above and AT-09-01's ranges knew how deep the stack
+    rests at 30 Hz (9.73 mm at n = 15, check script G). They did not ask whether it
+    stands. AT-09-01's varied runs go down to cubes of 0.3 m, which buckle sooner by
+    the same estimate (above 10 cubes at 30 Hz). **Nothing was changed for it:** no
+    limit, no range, no solver setting, and KT-2 was not touched. It was found by a
+    model that this run wrote and that nobody has reviewed; the model leaves out what
+    `stack_run` lists (the manifold is never rebuilt, the normal stays vertical when
+    the cubes lean, no sleeping). It bears on scene 1 of `MATH.md` 8.7 and on the
+    choice of `CONTACT_HERTZ`. It is the user's to decide what to do with it.
+    **O-5 after fix run 6: a known limit for Phase 9 (the user's decision of
+    2026-12-04, D-023, point 3; unreviewed (fix run 6)).** Review 4 built the stack
+    again in a model of its own and got the same picture: at 30 Hz 12 cubes stand and
+    13 fall, and its statics give 9, 12, 15 and 19 cubes at 20, 30, 45 and 60 Hz. The
+    user decided: no change to the contact softness or to any rule; the limit is
+    written in AT-09-01's notes, in `docs/STATUS.md` and at the start of Phase 9. The
+    test is judged as written and is not PROVISIONAL. What stays uncertain: both
+    models leave out what `stack_run` lists, so an engine may stand taller or shorter
+    than 12 cubes; and neither model explains why 15 cubes at 60 Hz keep moving 20 mm
+    in every 1,000 ticks.
+21. **KT-2's settle check after fix run 6** (the user's decision of 2026-12-04, D-023,
+    point 1; unreviewed (fix run 6)). Three things. (a) **The tick, 60, is my choice.**
+    It rests on a model of the sink alone (one contact point under the centres at each
+    interface; check script V) with contacts as `MATH.md` writes them. An outside
+    engine's stack may sink more slowly than that; what it still sinks after tick 60
+    counts against its 0.05 m. With the softest contact of the list in `MATH.md` 8.7
+    that is 10.6 mm in the model. (b) **No kill test judges how deep a stack sinks
+    any more.** That is what the user ordered, and it is said in KT-2. (c) **The
+    expected failure with 20 cubes comes from models and statics,** the project's and
+    review 4's. They agree with each other and are not an engine. In the same models
+    the run with 10 cubes is not safe at every setting: with contacts at 60 Hz, which
+    is not a default, the 10 cubes keep moving near the check's 0.01 m/s (0.0095 m/s
+    at tick 300 in the project's model, 0.0110 m/s in review 4's), so that run could
+    end as "did not settle" on the speed limit.
+    **After the approval run (2026-12-05; unreviewed (approval run)).** The user
+    approved the tick, 60 (D-023), so (a) is no longer only my choice. Review 5 (PASS
+    with known limits) built the stack in models of its own and added three things,
+    which KT-2 now says in marked notes. The check misses any movement that ends
+    before tick 60: a slide or a lean as well as a sink (n1). With contacts at 20 Hz
+    the stack is still sinking at tick 60, at 0.0117 m/s for 10 cubes and 0.037 m/s
+    for 20, so the 10.6 mm of (a) is not all there is to say there; a known limit for
+    Phase 9 (n2). And the margins of the 10-cube run (16 mm, 48.8 mm) are one
+    model's: review 5's model gives 24.6 mm and 54.7 mm (n4).
diff --git a/docs/spec/ARCHITECTURE.md b/docs/spec/ARCHITECTURE.md
new file mode 100644
index 0000000..faf7d2a
--- /dev/null
+++ b/docs/spec/ARCHITECTURE.md
@@ -0,0 +1,386 @@
+# Architecture
+
+Phase 1, written 2026-12-02. **Status: proposed.** No engine code exists. Signatures below
+are a specification, not code that was compiled. Rust is not installed on this PC.
+
+**Path A or Path B is not decided** (D-001 and D-006: you decide after the G2.7 kill
+tests, which D-005 placed in Phase 2). This document specifies an own engine, as Path A
+needs. Section 12 lists what would be unused
+under Path B. Nothing here is a reason to prefer A.
+
+## 1. Crates and the direction of dependencies
+
+```
+phys_math  <--  phys_collision  <--  phys_dynamics  <--  phys_world  <--  phys_toolkit
+                                                              ^                 ^
+                                                              +---- phys_ffi ---+
+                                                              +---- phys_wasm --+
+```
+
+An arrow points at what a crate may use. Nothing points the other way, and nothing skips
+`phys_world` to reach inside it.
+
+| Crate | Holds | May depend on |
+|---|---|---|
+| `phys_math` | `Vec3`, `Quat`, `Mat3`, `Aabb`, mass properties, the deterministic math module | nothing |
+| `phys_collision` | shapes, mesh and hull assets, broad-phase, narrow-phase, manifolds, time of impact, query algorithms | `phys_math` |
+| `phys_dynamics` | body data, constraint rows, the solver, joints, islands, sleeping | `phys_math`, `phys_collision` |
+| `phys_world` | `World`, handles, the fixed step, commands, events, snapshots, the state hash, errors | the three above |
+| `phys_toolkit` | grab, carry, rope, ragdoll builder, character helper | `phys_world` **public API only** |
+| `phys_ffi` | the C ABI (`cdylib`), handle registries, panic catching | `phys_world`, `phys_toolkit` |
+| `phys_wasm` | browser bindings | `phys_world`, `phys_toolkit` |
+
+- **Third-party crates in the five core crates: none [PROPOSED].** The math is small and
+  must be bit-identical everywhere, so it is written here (`DETERMINISM.md` rule 1). BRIEF
+  section 11 allows `glam` and `libm` "if justified"; I do not see the need. The `libm`
+  crate's default features turn on architecture-specific routines (VERIFIED, its
+  `Cargo.toml`, opened 2026-12-02), which is the opposite of what the core needs.
+- Outside the core: `acceptance` uses a property-testing crate (`proptest`) as a
+  dev-dependency; fuzzing uses `cargo-fuzz` (nightly only, VERIFIED), so it lives outside
+  the pinned workspace build; benchmarks use `criterion` (BRIEF section 14); the C header
+  is generated by `cbindgen` (`FFI.md` 1, rule 9). The renderer's crates never enter the core.
+- **Licenses of these tools** (BRIEF section 11, "list every dependency and its license";
+  the last three were missing: fix run, review finding R21). VERIFIED: the license field
+  of the newest version in the crates.io registry, read on 2026-12-02. The versions are
+  the newest on that day; Phase 2 pins them. Their own dependencies are not listed here:
+  the license check of G18.2 covers those.
+
+  | Tool | Used for | License | Version read |
+  |---|---|---|---|
+  | `proptest` | property tests in `acceptance` | MIT OR Apache-2.0 | 1.12.0 |
+  | `criterion` | benchmarks | Apache-2.0 OR MIT | 0.8.2 |
+  | `cargo-fuzz` | fuzzing the image loader, Linux CI only | MIT OR Apache-2.0 | 0.13.2 |
+  | `cbindgen` | generating the C header at build time | MPL-2.0 | 0.29.4 |
+
+  `cbindgen` is the only one that is not MIT or Apache-2.0. It is a program that is run;
+  none of its code is linked into the engine or copied into the header (INFERENCE: I
+  read the license name, not a legal opinion on generated output). If that is not
+  acceptable, the header is written by hand and still compiled and run by the C++ test
+  of G16.1. Your decision; question in NOTES.md.
+- Core crates keep `#![forbid(unsafe_code)]` and the gate's `clippy.toml` (CLAUDE.md).
+  `phys_ffi` needs `unsafe` for raw pointers and is not a core crate.
+
+### 1.1 Does `phys_toolkit` exist as a separate crate? Yes [PROPOSED]
+
+- **Why separate.** Gate G13.8 says the toolkit keeps no simulation state that snapshots
+  miss. As a separate crate that can only call `phys_world`'s public API, it has no way to
+  reach or add hidden engine state: the compiler enforces half of the gate. It also proves
+  the public API is enough to build co-op features on, which is the point of the product.
+- **What makes it possible.** Everything the toolkit needs to remember lives in the world
+  as ordinary bodies and joints. Grab is the core's grab joint (`MATH.md` 11.5); its target
+  and force limit are joint state. A rope is one distance joint. A ragdoll is a builder
+  that creates bodies and joints and returns their handles. The character helper is a
+  function that recomputes everything from the world each tick (`MATH.md` 15).
+- **Rule.** Toolkit types hold handles and constant settings only. No `static`, no
+  interior mutability, no cache. Test: AT-13-08 drops and rebuilds every toolkit object
+  mid-run.
+- **Cost.** The grab joint and the distance limit must be core joint types, not toolkit
+  inventions. That is the right place for them anyway: they must be in snapshots.
+- **Rejected:** merging it into `phys_world` (the boundary would be a convention, not a
+  compiler error); making it a module of `phys_dynamics` (same, and game-specific code in
+  the solver crate).
+
+## 2. Ownership: who holds what
+
+- `World` owns every array. There are no references between objects, only indices and
+  handles. There is no global state anywhere in the core.
+- **Assets** (convex hulls, triangle meshes) are immutable once built. A world holds a
+  table of the assets registered with it: ID, content hash, data. Shapes refer to a table
+  slot. Assets are not copied into snapshots (`NETCODE.md` 4).
+- Several worlds can exist in one process and share nothing.
+
+## 3. Handles
+
+- `BodyHandle`, `ShapeHandle`, `JointHandle`: separate types, each a `u64` =
+  `generation << 32 | index`. Generation 0 is never issued, so the value 0 means "none".
+- A handle is valid when its index is in range and the slot's generation equals the
+  handle's. Using a stale or foreign handle returns `InvalidHandle`. It never panics.
+- **Slots never move.** Destroying an object bumps the slot's generation and pushes the
+  index on that kind's free list (last in, first out). Creating pops the free list, or
+  takes the next unused index.
+- The free lists and generations are in the snapshot. Two peers that apply the same
+  create and destroy calls in the same order get the same handles.
+- A slot whose generation reaches `u32::MAX` is retired and never reused; a counter
+  reports retired slots.
+
+## 4. Data layout
+
+### 4.1 Arrays
+
+Plain arrays indexed by slot, sized once from the capacities (section 8).
+
+| Array | Per entry | Notes |
+|---|---|---|
+| body, hot | position, orientation, linear and angular velocity, inverse mass, inverse principal moments, flags | what the solver touches |
+| body, cold | force and torque sums, principal-frame rotation, centre-of-mass offset, gravity scale, damping, sleep timer, list heads, user tag (`u64`), generation | touched rarely |
+| shape | kind, size data or asset slot, local pose, material, filter, body index, enlarged AABB, generation | one broad-phase entry each |
+| joint | kind, body indices, local anchors and axes, limits, motor and grab targets, accumulated impulses, flags, generation | |
+| manifold (two buffers: last tick, this tick) | key, normal, pair material values, point count, rolling and spinning impulses; 1 to 4 points: both local anchors, separation, feature ID, accumulated normal impulse, tangent impulse as a world vector (`MATH.md` 9.2), approach speed at tick start, the slip flag of `MATH.md` 9.3 (one bit; added in fix run 3, unreviewed (fix run 3)) | sorted by key. The same fields as `NETCODE.md` 3, row 9 (the two lists differed; fix run, review findings R19 and R21) |
+| pair scratch | key | rebuilt each tick |
+| event | kind, key or handles, payload | sorted (`MATH.md` 13.1) |
+| broad-phase tree nodes | box, children, parent, height | derived data |
+
+- The hot and cold split and "arrays of small structs" are the starting point. Moving to
+  one array per field (BRIEF section 8's "structure of arrays") is a Phase 15 question,
+  decided by profiles, with state hashes required to stay the same.
+- **Order of processing is always ascending slot index or ascending key.** Awake bodies
+  are an index list in ascending order. Nothing is ever iterated in hash-table or pointer
+  order; there are no hash tables in the core.
+- Last tick's manifolds are matched to this tick's by walking both sorted lists together.
+  No map.
+- Layout arithmetic from the field lists (check script N; **not a measurement**): a body
+  record is 156 bytes, a shape record 128, a four-point manifold 264 (248 before the
+  tangent impulse became a world vector). 5,000 bodies with one shape and three manifolds
+  each come to about 5.4 MB. G9.4 and G14.2 measure the
+  real figures. (Fix run 3, unreviewed (fix run 3): the four slip flags of `MATH.md` 9.3
+  are counted as four bits of the word that holds the point count, so the 264 did not
+  change. That is a plan for the layout, not a measurement either.)
+
+### 4.2 `f32`, and how far from the origin
+
+All state is `f32`. The gap between neighbouring `f32` values is 0.06 mm at 1 km,
+0.24 mm at 4 km and 0.49 mm at 8 km (check script L). `LINEAR_SLOP` is 2 mm. So:
+**documented working range: within 4 km of the origin** [PROPOSED], tested at 4 km
+(AT-06-04). Beyond it the engine still runs; contacts get visibly noisier, and the README
+says so. Contact maths works in each pair's local frame (`MATH.md` 6.10), which removes the
+worst of it. A game with a larger world shifts its origin; the API has
+`World::shift_origin` for that (an ordinary, snapshotted state change).
+
+## 5. One tick: the step order
+
+`World::step()` advances exactly one fixed tick. It takes no time argument.
+
+**Between ticks** the host calls commands: create, destroy, set state, apply force, set
+joint targets. Each takes effect at once, in call order. The sequence of commands and
+ticks is the input stream; determinism is defined over it (`DETERMINISM.md` 1). A command
+that moves a shape updates its broad-phase entry in the same call.
+
+**Inside `step()`:**
+
+| # | Stage | Reads | Writes |
+|---|---|---|---|
+| 0 | Checks: world not poisoned; floating-point environment as expected (FFI only) | | |
+| 1 | **Find pairs** from the enlarged boxes, and from the motion boxes of moving kinematic shapes, which are built here as scratch (`MATH.md` 5.3) | trees, shapes, kinematic poses and velocities | pair scratch, motion-box scratch |
+| 2 | **Narrow-phase** for each pair, in key order; copy impulses from last tick's manifold with the same key and feature ID, and with them the point's slip flag (`MATH.md` 9.3; fix run 3, unreviewed (fix run 3)); a point with no match is new, with no impulses and no flag. In the same walk, carry over unchanged the manifolds of pairs that are not in the pair list because their bodies sleep (`MATH.md` 12) | shapes, poses, last manifolds | **next** manifold buffer |
+| | *If the pair scratch or the manifold buffer is too small: stop here. Nothing that is state has been written. Return `CapacityExceeded` with the kind and the count needed (section 8).* | | |
+| 3 | **Commit:** swap manifold buffers | | manifolds |
+| 4 | **Islands and waking** (`MATH.md` 12). A wake adds no pairs: the woken bodies' carried manifolds are solved in this tick | manifolds, joints | awake list, sleep flags |
+| 5 | **Solve** (`MATH.md` 8.5): prepare; substeps of velocities, warm start, joints, contacts, positions, relax; restitution; store impulses | | bodies, manifolds, joints |
+| 6 | **Refit, then sweep:** give every awake dynamic shape the box of its motion in this tick (`MATH.md` 5.2), in ascending shape index; then sweep (`MATH.md` 10.2) | start-of-tick and end-of-tick poses, this tick's manifolds, stage 1's motion boxes | shapes, trees, body poses |
+| 7 | **Sleep** timers and decisions | bodies | sleep state |
+| 8 | **Finish:** refit the boxes of kinematic shapes and of bodies the sweep moved; build and sort events; clear force sums; check every awake body's state is finite; tick counter + 1 | | shapes, trees, events |
+
+- Stages 1 and 2 only read state and write scratch. That is what makes "refuse the step,
+  state unchanged" possible without copying the world first.
+- Stage 6 refits before it sweeps (changed in the fix run for review finding R3,
+  unreviewed). The first text refitted only at stage 8, so the sweep read boxes that were
+  a tick old and could miss a shape that had moved more than `AABB_MARGIN`.
+- After stage 3 nothing can run out of room: every later buffer is sized for the worst
+  case from the capacities when they are set (solver rows from the manifold capacity,
+  events from manifolds and joints, tree nodes from shapes).
+- If stage 8 finds a non-finite value the step returns `NonFinite` and the world is
+  poisoned (section 7). That should never happen with valid input; it is a bug report,
+  not a normal path.
+- No stage allocates (E6). No stage reads a clock, a random source or a thread ID.
+- Stages are fixed. Threads (Phase 15) may split the work inside a stage, never reorder
+  stages or change the order results are merged in (`DETERMINISM.md` rule 6).
+
+## 6. Public API of `phys_world` (shape of it; names may change in the Phase 3 plan)
+
+```rust
+// World
+World::new(config: &WorldConfig) -> Result<World, PhysError>
+world.step() -> Result<StepReport, PhysError>            // one fixed tick
+world.reserve(kind: CapacityKind, count: u32) -> Result<(), PhysError>   // may allocate; only between ticks
+world.capacity(kind) -> u32;  world.in_use(kind) -> u32
+world.tick() -> u64;  world.config() -> &WorldConfig
+world.shift_origin(offset: Vec3) -> Result<(), PhysError>
+world.rebuild_broadphase()                                // changes no result (AT-04-02)
+
+// Assets
+world.register_hull(id: AssetId, points: &[Vec3]) -> Result<AssetHash, PhysError>
+world.register_mesh(id: AssetId, vertices: &[Vec3], triangles: &[[u32; 3]]) -> Result<AssetHash, PhysError>
+
+// Bodies and shapes
+world.create_body(desc: &BodyDesc) -> Result<BodyHandle, PhysError>
+world.destroy_body(h) -> Result<(), PhysError>            // wakes what touched it
+world.create_shape(body, desc: &ShapeDesc) -> Result<ShapeHandle, PhysError>
+world.destroy_shape(h) -> Result<(), PhysError>
+world.body_state(h) -> Result<BodyState, PhysError>       // position, rotation, velocities, asleep
+world.set_body_state(h, state: &BodyState, wake: WakeMode) -> Result<(), PhysError>
+world.apply_force(h, force, at_point) / apply_impulse / apply_torque -> Result<(), PhysError>
+world.set_body_type / set_gravity_scale / set_damping / set_enabled / set_bullet(...)
+world.set_shape_material / set_shape_filter(...)
+
+// Joints
+world.create_joint(desc: &JointDesc) -> Result<JointHandle, PhysError>
+world.destroy_joint(h);  world.set_joint_target(h, target: &JointTarget);  world.joint_state(h) -> JointState
+
+// Batches (no per-object calls per frame)
+world.copy_body_states(out: &mut [BodyStateOut]) -> Result<u32, PhysError>   // ascending index
+world.copy_changed_bodies(out: &mut [BodyHandle]) -> Result<u32, PhysError>  // moved, woke, slept or set since last call; clears the list. The list is not state (NETCODE.md 3)
+world.events() -> &[Event]                                 // this tick's, in the documented order
+world.touching_pairs() -> impl Iterator                    // "stay", in key order
+
+// Queries (read only)
+world.ray_cast(ray, filter) -> Option<RayHit>;  world.ray_cast_all(ray, filter, out: &mut [RayHit]) -> u32
+world.overlap(shape, pose, filter, out: &mut [ShapeHandle]) -> u32
+world.shape_cast(shape, pose, motion, filter) -> Option<CastHit>
+world.closest_point(shape, pose, filter, max_distance) -> Option<ClosestHit>
+
+// State
+world.state_hash() -> u64
+world.save_rollback(into: &mut RollbackSnapshot)           // in-process only; buffers reused
+world.restore_rollback(from: &RollbackSnapshot) -> Result<(), PhysError>
+world.write_image(out: &mut [u8]) -> Result<usize, PhysError>     // portable, versioned
+World::read_image(bytes: &[u8], assets: &AssetTable, config_limits) -> Result<World, PhysError>
+
+// Debug (read only; never needed for correctness)
+world.debug_contacts() / debug_islands() / debug_aabbs() / debug_joint_errors() / counters()
+```
+
+- Every function that can fail returns `Result`. Nothing in the public API panics on bad
+  input.
+- Setters validate: finite numbers, unit-length rotations (within 1e-3, then normalised),
+  positive mass, `mu_k <= mu_s`.
+- `StepReport` carries counters: pairs, manifolds, awake bodies, sweeps, iteration-limit
+  hits, retired slots.
+- The host's fixed-step loop (accumulate frame time, run whole ticks, at most `N` per
+  frame, drop the rest of a backlog) is a small documented helper next to the API, not
+  inside `step()`. Default catch-up limit: 4 ticks per frame [PROPOSED].
+
+## 7. Errors
+
+One enum, with fixed numbers that the C ABI reuses (`FFI.md` 3).
+
+| Code | Name | Meaning |
+|---|---|---|
+| 0 | `Ok` | |
+| 1 | `InvalidHandle` | null, stale, wrong kind, wrong world |
+| 2 | `InvalidArgument` | NaN, infinity, out of range, bad shape data |
+| 3 | `CapacityExceeded` | carries the kind and the count needed |
+| 4 | `WorldPoisoned` | an earlier panic or `NonFinite`; restore or destroy the world |
+| 5 | `Busy` | another call is using this world (FFI) |
+| 6 | `BufferTooSmall` | carries the size needed |
+| 7 | `BadImage` | portable image failed validation; carries where |
+| 8 | `VersionMismatch` | image or ABI version not supported |
+| 9 | `AssetMissing` | an asset the image names is not registered |
+| 10 | `AssetMismatch` | same ID, different content hash |
+| 11 | `NonFinite` | a state value became NaN or infinite |
+| 12 | `Panic` | a Rust panic was caught at the boundary (FFI) |
+| 13 | `FpEnvironment` | the calling thread's float settings would change results (FFI) |
+| 14 | `Unsupported` | valid request this build cannot do |
+
+A **poisoned** world refuses everything except restore, read-only state copies and
+destroy. An error never leaves a usable world half changed: every call either does all of
+its work or none. The two exceptions are `Panic` and `NonFinite`. They can happen part-way
+through a tick, so the world is poisoned, and its state must not be trusted until a restore.
+
+## 8. Capacity limits and what happens when one is full
+
+Capacities are set in `WorldConfig` and can be raised with `reserve` between ticks.
+
+| Limit | When it is hit | What happens |
+|---|---|---|
+| bodies, shapes, joints, assets | a create call | the call returns `CapacityExceeded`; nothing changes |
+| candidate pairs, manifolds | inside `step()`, stages 1 and 2 | **the step is refused**: `CapacityExceeded` with the kind and the exact count needed; state and hash unchanged |
+| events, solver rows, tree nodes | never at run time | sized for the worst case from the other capacities |
+| hull vertices (64), mesh triangles (2^24), bodies and shapes (2^24) | at creation, in `WorldConfig` and in `reserve` | `InvalidArgument`; nothing changes and nothing is allocated. These are fixed limits of the formats, so no `reserve` can meet such a request. (The first text said "`InvalidArgument` or `CapacityExceeded`"; made exact in the fix run for review finding R20, tests AT-04-04 and AT-07-05; unreviewed) |
+
+**The step is refused, never thinned out [PROPOSED]. This changes Phase 0's suggestion**
+(BC-25 proposed: finish the step, drop contacts in a fixed order, report). Reasons:
+1. Dropped contacts are wrong physics that the player sees: things sink or fall through
+   (PROBLEMS.md P23). A refused step is a visible, recoverable pause.
+2. With dropping, the result of a tick depends on the capacity. Two peers with different
+   capacities would diverge. With refusing, **capacity never changes a result**: any peer
+   that completes tick `T` has the same state.
+3. Recovery is one call: `reserve(kind, needed)` and step again. The allocation happens
+   between ticks, so "no allocation inside `step()`" stays true. The FFI and the Unity
+   package ship a helper (`phys_world_step_or_grow`, `FFI.md` 6) that reserves what was
+   asked plus 50%, steps again and reports that it did. The extra half only saves later
+   calls: capacity never changes a result (reason 2). (The first text said the helper
+   reserves exactly what was asked; `FFI.md` said plus 50%. Fix run, review finding R21.)
+4. A host that must not allocate can still decide what to do (stop spawning, remove
+   bodies). It is told; nothing is hidden.
+- **Cost, stated:** stages 1 and 2 are wasted when a step is refused (they run again after
+  `reserve`). And a host that ignores the error has frozen physics. The error is loud for
+  that reason.
+- BRIEF 8.1 asks Phase 1 to choose per limit; this is the choice. It needs your approval
+  (question in NOTES.md).
+- Memory for a given capacity is a documented formula of the record sizes (4.1), printed
+  by `World::memory_bytes(config)` and checked in G9.4.
+
+## 9. Rendering is separate
+
+- The core crates draw nothing and know no renderer type. `apps/sandbox_desktop` and
+  `apps/sandbox_web` read `copy_body_states` and the debug views, and draw.
+- The viewer contains no physics: no collision test, no integration, no "fix-ups" of what
+  it reads (CLAUDE.md rule 9). Interpolating between two ticks for display is allowed and
+  labeled, and never written back.
+- Tests, benchmarks, the sandbox, the Unity package and the web preview all link the same
+  core crates with the same features (CLAUDE.md rule 8).
+- Drawing itself (instancing, draw calls per pass, texture arrays) is specified in BRIEF
+  8.1 and built in phases 4 and 17. It does not belong in this document's engine design.
+
+## 10. Alternatives I rejected, and why
+
+| Alternative | Why not |
+|---|---|
+| An entity-component framework as the data model | a general framework's iteration order and storage are its own; this engine needs fixed order and a snapshot it fully controls |
+| Shapes as trait objects (`dyn Shape`) | a heap pointer per shape, virtual calls in the hot loop, no fixed layout for snapshots; a closed enum is enough for five shape kinds |
+| `f64` state | twice the snapshot and cache cost; Unity uses `f32`, so the ABI would convert anyway; the documented 4 km range covers the target games |
+| A hash map for the pair or manifold cache | iteration order (CLAUDE.md rule 10); sorted arrays merge in one pass |
+| Snapshot by copying one memory arena | fastest known (unified-box3d, RESEARCH.md section 11), and it needs `unsafe` and pointer-free memory. The core forbids `unsafe`. The in-process snapshot here copies arrays instead (`NETCODE.md` 2); the difference is measured in phase 14 |
+| Finish the step and drop contacts when full | section 8 |
+| Persistent pair list updated incrementally from the start | faster, and the pair set then depends on history; a pure function of the boxes is easier to prove right. An incremental version may replace it in Phase 15 if it yields the identical sorted set |
+| Solver sets that move bodies between arrays when they sleep | faster for big sleeping worlds, and it moves slots; stable slots keep handles and order simple. Revisit with profiles |
+| Callbacks from the engine into the host | re-entrancy, panics across the boundary, order questions; events are a list the host reads |
+| A time argument on `step(dt)` | invites frame-rate dependence; the tick is part of the configuration |
+
+## 11. Open risks
+
+1. **The solver is not chosen** until G8.1. Sections 4 and 5 assume a substep solver with
+   a manifold cache; XPBD would change what the manifold stores.
+2. **`forbid(unsafe_code)` and speed.** Bounds checks and no arena copy. Nobody has
+   measured what it costs here. If it makes the 8 ms goal or the rollback goal
+   unreachable, that comes back to you as a decision (it is a guardrail, not mine to drop).
+3. **`f32` range.** Section 4.2. A game with a 20 km map must shift its origin.
+4. **Determinism with SIMD and threads** (Phase 15). Scalar code first; `DETERMINISM.md`.
+5. **Snapshot size and copy time** for rollback: unmeasured. BC-02's second goal (200
+   awake bodies in 0.5 ms) is a placeholder until phase 8.
+6. **Unity's backend API** may not be usable (G5.3). The package must work without it.
+7. **Refusing steps** (section 8) makes capacity a thing users must handle. The helper
+   and the defaults have to make that painless, or adoption suffers. That is priority 1
+   (D-006).
+8. **The free-rotation rule** in `MATH.md` 3.3 is new in this run and untested with
+   contacts.
+
+## 12. Under Path B (build on Box3D or Rapier)
+
+| Part of this document | Under Path B |
+|---|---|
+| `phys_math`, `phys_collision`, `phys_dynamics` (sections 1, 4, 5) | **unused**; the chosen engine replaces them |
+| `phys_world` | becomes a thin layer over the chosen engine: handles, fixed step, commands, events, errors, snapshots as far as that engine exposes them |
+| `phys_toolkit`, and the decision in 1.1 | **kept**, re-pointed at the layer |
+| `phys_ffi`, sections 6 and 7 as the shape of the API | **kept**, minus whatever the other engine cannot do |
+| Section 3 handles | kept at the layer; mapped to the other engine's |
+| Section 8 capacity policy | **cannot be promised**: it depends on the other engine's behaviour when full |
+| Section 9 | kept |
+| "From scratch" (D-006, priority 2) | not met. That is your trade to make, with the G2.7 results |
+
+## 13. Two words in D-006 that need a measure
+
+Priority 1 says "usable and fully functional for big indie co-op games". Two proposals,
+so that later phases can test against something [PROPOSED; question in NOTES.md]:
+- **"Big"**: a level with up to 5,000 bodies of which up to 1,000 are awake at once, up to
+  1 million static triangles, 4 to 8 players, a 60 Hz tick (BRIEF section 8's numbers).
+- **"Fully functional"**: every feature in BRIEF 5.1 to 5.5 that is not marked "stretch" or
+  "out of scope" has a passing acceptance test and a sample scene, on Windows x64 in
+  Unity 6000.3.
+
+## 14. What I am least sure about
+
+1. Section 8. It is the right call for determinism and honesty. It may be the wrong call
+   for a first-time user who just wants things to keep moving.
+2. Whether "no third-party crates in the core" survives contact with a real schedule.
+3. The record sizes in 4.1 are arithmetic on a field list I wrote today.
diff --git a/docs/spec/DETERMINISM.md b/docs/spec/DETERMINISM.md
new file mode 100644
index 0000000..d630b13
--- /dev/null
+++ b/docs/spec/DETERMINISM.md
@@ -0,0 +1,156 @@
+# Determinism
+
+Phase 1, written 2026-12-02. **Status: proposed.** No engine code exists, so nothing here
+has been tested. Cross-platform bit-equality is a test result, never a property of a
+language (RESEARCH.md section 10). Until AT-03-09 passes in CI it is a goal.
+
+Labels as in `MATH.md`: VERIFIED, DERIVED, INFERENCE, UNVERIFIED, [PROPOSED].
+
+## 1. What is promised
+
+> The same engine source version and configuration, built with the pinned toolchain for
+> each platform, given the same ordered stream of inputs, produces bit-identical state on
+> Windows x86_64, Linux x86_64, macOS arm64 and wasm32.
+
+- "Same build" cannot be meant literally: one binary does not run on four platforms
+  (BC-18).
+- **The input stream** is the sequence of API calls that change the world, in order, with
+  their arguments as bits, and the `step()` calls between them. Reads do not count.
+  One read clears something: `copy_changed_bodies` empties the changed-body list. That
+  list is not state and is not hashed (`NETCODE.md` 3; review finding R7), so the rule
+  holds: when a host reads cannot change any hash.
+- **State** is everything in `NETCODE.md` section 3. Equality is checked with the state
+  hash (section 5) and, in tests, with a full comparison of the portable image.
+- **Determinism version.** A number compiled into the engine. It changes whenever a change
+  could alter results (a solver default, a reordered sum, a new compiler). Snapshots and
+  replays carry it. Peers with different numbers must not be mixed.
+- **Not promised:** that a whole game is deterministic (BRIEF section 6); equality across
+  different determinism versions; equality on platforms that are not in the list
+  (big-endian machines, 32-bit x86).
+
+## 2. Every source of divergence, its rule, and the test that detects it
+
+| # | Source | Rule | Detected by |
+|---|---|---|---|
+| 1 | Library math (`sin`, `cos`, `atan2`, `exp`, ...). Rust documents their precision as unspecified: it varies by platform and version (VERIFIED, [Rust f32]) | One module, `phys_math::det`, written in plain Rust arithmetic (section 4). The std methods are banned in core crates by the gate's lint list: 33 names for `f32` and the same for `f64` (applied and locked, D-004) | AT-03-03, AT-03-09; lint (G2.4) |
+| 2 | Fused multiply-add: `a*b+c` in one rounding instead of two | Never used. `mul_add` is in the lint list. Rust does not fuse on its own: its float semantics require results that "exactly match IEEE 754-2008", which rules out fusing (VERIFIED, Rust RFC 3514, opened 2026-12-02). Check script L shows the two forms differ for `a = 1 + 2^-12`, `c = -1` | AT-03-09 (arm64 has FMA hardware; x86_64 baseline does not) |
+| 3 | SIMD width | Scalar code only until Phase 15. After that: the same operations per lane at one fixed width, or a separate determinism version. No runtime CPU dispatch that changes arithmetic | AT-15-01 |
+| 4 | Fast-math style flags, `target-cpu=native` | None. Build flags are in the locked configuration. Stable Rust has no fast-math switch (INFERENCE) | AT-03-09; gate check of build files |
+| 5 | Optimisation level | Rust's rule in row 2 holds at every level, so debug and release must agree | AT-03-09 compares debug with release |
+| 6 | Thread count and timing | One thread until Phase 15. After that: work is split by fixed rules and results are merged in a fixed order (ascending index or key), never in completion order | AT-15-02 |
+| 7 | Ties in sorting | Every sort key is unique (pair keys, slot indices), so any correct sort gives one order | AT-04-02, AT-08-15 |
+| 8 | Hash-table iteration order | No `HashMap` or `HashSet` in core crates (lint) | lint (G2.4) |
+| 9 | `min`, `max`, `clamp` with `+0.0` and `-0.0`: Rust says either may be returned (VERIFIED, [Rust f32]) | The engine's own versions with one rule: `min(a, b)` is `b` if `b < a`, else `a`; `max(a, b)` is `b` if `b > a`, else `a`; `clamp` is built from them. The std methods are in the lint list | AT-03-03 (special points) |
+| 10 | NaN: sign and payload are not fixed in Rust or WebAssembly (VERIFIED, RESEARCH.md section 10) | A NaN is an error, never state. Inputs are validated at the API. Every awake body is checked for finite state at the end of a tick; failure returns `NonFinite` and poisons the world. A NaN is never hashed or written to a snapshot (BC-16) | AT-03-12 |
+| 11 | Denormal handling (flush-to-zero, denormals-are-zero) | The engine never changes the float environment. wasm cannot | row 12 |
+| 12 | The **host's** float environment: a game or editor thread may have set flush-to-zero or a rounding mode before calling in (INFERENCE; whether Unity's threads do is UNVERIFIED) | At each FFI call that steps or mutates, a short arithmetic probe checks that tiny values are not flushed and that rounding is to nearest. If not: `FpEnvironment`, nothing changes. The probe is plain arithmetic on values the compiler cannot fold [PROPOSED] | AT-05-03 |
+| 13 | Padding bytes and uninitialised memory in a hash | The hash and the portable image are written field by field. Core crates forbid `unsafe`, so raw memory cannot be read as bytes | AT-03-08 (coverage test) |
+| 14 | Compiler and dependency versions | `rust-toolchain.toml` and `Cargo.lock` are pinned and locked. A new compiler is a new determinism version unless the hash job shows no change | AT-03-09 on the pinned toolchain; AT-15-01 |
+| 15 | History inside containers (the broad-phase tree; Box3D issue 186, VERIFIED in Phase 0) | The tree's shape is not state. The pair set is a pure function of the enlarged boxes and of the kinematic bodies' poses and velocities, and comes out sorted; queries sort their results (`MATH.md` 5.3, 5.4) | AT-04-02 (rebuild the tree mid-run) |
+| 16 | Handle numbering | Free lists and generations are state. The same create and destroy calls give the same handles | AT-14-01 |
+| 17 | Capacity | Capacity never changes a result: a full buffer refuses the step (`ARCHITECTURE.md` 8). Capacities are not hashed | AT-04-04 |
+| 18 | Clock and randomness | The core reads no clock (lint) and has no random source. If one is ever added its state goes into the snapshot | lint; AT-03-08 |
+| 19 | `usize` is 32 bits on wasm32 and 64 elsewhere | Indices and counts in state are `u32` or `u64`. `usize` is never hashed, never serialised, and never the type of a value whose overflow could differ | AT-03-09, AT-17-01 |
+| 20 | Byte order | The image and the hash stream are little-endian by definition. All four targets are little-endian. Big-endian is unsupported and untested | stated limit |
+| 21 | Order of events | Sorted by the rule in `MATH.md` 13.1 | AT-08-15 |
+| 22 | Island numbering | An island's ID is its lowest body index | AT-09-05 |
+| 23 | Order of commands between ticks | Part of the input stream. Every peer must apply them in the same order; that is the netcode's job, and the netlab does it | AT-14-01 |
+| 24 | Host frame rate | Fixed tick; the host helper counts time in whole nanoseconds; only the number of ticks matters | AT-03-07, AT-13-01, AT-10-05 |
+| 25 | Integer overflow: debug builds panic, release builds wrap | No arithmetic that can overflow. Where wrapping is meant (the hash) it is written `wrapping_mul`. Float-to-integer casts happen only on validated ranges (Rust's casts saturate, the same everywhere: INFERENCE) | AT-03-09 (debug against release) |
+| 26 | Iteration counts (GJK, time of impact, Jacobi) | Fixed limits, and the count is a pure function of the inputs. No time-based cut-off | AT-06-03 |
+| 27 | Asset building (hull faces, mesh tree, mass sums) | Built by fixed rules from the input data; the content hash covers the input data and the builder's version. Peers register the same data | AT-07-04 |
+| 28 | `debug_assert!` with side effects | Assertions never change state | AT-03-09 (debug against release) |
+| 29 | Angle unit conversion (`to_radians`, `to_degrees` have unspecified precision) | In the lint list; the core multiplies by a literal constant | lint |
+| 30 | Numbers parsed from text | The core takes binary `f32` only. No text parsing in core crates | review |
+| 31 | 80-bit x87 arithmetic on 32-bit x86 | Not a target platform | stated limit |
+| 32 | Sleeping and waking decisions | Pure functions of state (`MATH.md` 12) | AT-09-05 |
+
+**Still to add to the lint list when the toolchain is pinned (Phase 2):** the 8 deferred
+entries `gamma`, `ln_gamma`, `erf`, `erfc` for `f32` and `f64` (D-004). They are unstable
+methods today, so stable code cannot call them; the entries guard against a later
+toolchain. NOT TESTED: whether Clippy accepts the current list (no Rust on this PC).
+
+## 3. Float facts this relies on
+
+- `+ - * /` and `sqrt` on `f32` and `f64` are correctly rounded in Rust on every target
+  (VERIFIED in Phase 0, [Rust f32]; RFC 3514).
+- WebAssembly follows the same standard; only NaN bits can differ (VERIFIED in Phase 0,
+  [Wasm numerics]).
+- The gap between neighbouring `f32` values (check script L): 0.0001 mm at 1 m, 0.0076 mm
+  at 100 m, 0.061 mm at 1 km, 0.24 mm at 4 km, 0.49 mm at 8 km.
+- `1 / +0.0` and `1 / -0.0` differ in sign, and `atan2(+0.0, -1)` is `+pi` where
+  `atan2(-0.0, -1)` is `-pi` (check script L). That is why row 9 exists.
+
+## 4. The deterministic math module
+
+- **What it holds:** `sin, cos, sin_cos, tan, asin, acos, atan, atan2, exp, ln`, the fixed
+  `min, max, clamp`, and nothing that is not needed. `sqrt` is the language's (correctly
+  rounded).
+- **How:** argument reduction and polynomial evaluation written with `+ - * /` only, each
+  in one fixed order of operations (Horner form, no "the compiler may regroup").
+- **Accuracy:** within 2 ulp of the true value (AT-03-03). It does not have to be
+  correctly rounded. It has to be the **same** everywhere.
+- **Where the algorithms come from:** to be fixed in the Phase 3 plan. Two options:
+  port the single-precision routines of an existing open library with a permissive
+  license and attribute them (CLAUDE.md rule 14), or derive polynomials here. Either way
+  the code is plain Rust in `phys_math`, not a dependency. The `libm` crate as a
+  dependency is **not** proposed: its default features enable architecture-specific
+  routines (VERIFIED, its `Cargo.toml`).
+- **How little it is used:** the free-rotation rule in `MATH.md` 3.3 needs no
+  trigonometry. The hot loop uses `sqrt` and division only. The module serves joint
+  limits (`atan2`, `acos`), user-facing helpers (axis-angle) and tools.
+- Every simulation crate calls maths through this module (CLAUDE.md, "Determinism").
+
+## 5. The state hash
+
+- **Definition [PROPOSED]:** FNV-1a, 64 bits, over the canonical byte stream: the state
+  sections of the portable image (`NETCODE.md` 3 and 5) in their fixed order, every field
+  little-endian, floats as their raw bits.
+  `hash = 0xcbf29ce484222325; for each byte: hash = (hash XOR byte) wrapping_mul 0x100000001b3`.
+- **Why this one:** it is fully specified in two lines, so a test can check the engine's
+  hash against an independent implementation over the same image. It is not a security
+  feature. If it is too slow for a per-tick check (measured in `BENCHMARKS.md`), a faster
+  word-based hash is proposed with numbers, as a new determinism version.
+- **`-0.0` and `+0.0` hash differently.** They are different states (section 3), and with
+  the rules above they arise identically on every platform.
+- **Not hashed:** capacities, counters, derived data (tree shape, scratch buffers), debug
+  views, the changed-body list.
+- **Coverage:** AT-03-08 changes each state field in turn and requires the hash to change.
+
+## 6. How the cross-platform claim is tested
+
+- Each platform runs the same scenes and writes one line per scene and tick interval:
+  scene, tick, hash. A CI job compares the files and names any platform that is missing
+  (E5). wasm32 runs in a headless runtime.
+- **No stored "golden" hash is evidence of correctness.** Hashes are compared run against
+  run: platform against platform, debug against release, before a change against after it
+  (AT-15-01 runs the parent commit and the new commit). Each hashed scene must also pass
+  its physical test in the same run, so "identical and wrong" cannot pass.
+- A desync tool (phase 16) finds the first tick and the first field that differ between
+  two recordings.
+
+## 7. Threads and SIMD (Phase 15)
+
+Not designed yet. The constraints any design must meet:
+- Any thread count gives the same bits (G15.3).
+- If constraints are solved in parallel, the split into groups is a pure function of the
+  state, and the order inside and across groups is fixed.
+- If SIMD changes any result, it is a new determinism version that you approve (G15.2).
+
+## 8. Under Path B (build on Box3D or Rapier)
+
+- Rows 1 to 5, 9 to 11 and 25 to 29 describe code this project would no longer write. The
+  chosen engine's own determinism claim replaces them, and its authors call it fragile
+  (RESEARCH.md section 10). This project could test it and could not fix it.
+- **Still used:** section 1's definition; rows 12, 16, 17, 23 and 24 at the layer;
+  sections 5 and 6 as the test method (over whatever state that engine lets us read);
+  AT-03-07.
+
+## 9. What I am least sure about
+
+1. Row 12. I do not know what float settings Unity's threads use. If the probe fires in
+   normal use, the package needs a different answer (for example, stepping on its own
+   thread).
+2. Row 4. "Stable Rust has no fast-math" is from memory.
+3. Whether a 2 ulp maths module written here is the best use of time against porting one.
+4. FNV-1a's speed on megabyte states.
diff --git a/docs/spec/FFI.md b/docs/spec/FFI.md
new file mode 100644
index 0000000..6c49b6d
--- /dev/null
+++ b/docs/spec/FFI.md
@@ -0,0 +1,279 @@
+# The C interface (FFI)
+
+Phase 1, written 2026-12-02. **Status: proposed.** No code exists. Nothing here has been
+compiled or called from Unity. Rust is not installed on this PC.
+
+`phys_ffi` is a C library (`cdylib`) around `phys_world` and `phys_toolkit`. Unity's C#
+wrapper, a later Unreal plugin and the C++ test program all use the same header.
+
+Path A or B is not decided (D-001, D-006). Section 14 says what changes under Path B: most of
+this document does not.
+
+## 1. Rules of the ABI
+
+1. **C calling convention, C names, one prefix.** Every exported symbol starts with
+   `phys_`. iOS and WebGL builds of Unity link native code statically, so names must not
+   clash (RESEARCH.md section 12).
+2. **Scalars and pointers only in signatures.** No struct is passed or returned by value.
+   Burst-compiled C# cannot call functions that do (the box3d-unity author's report,
+   VERIFIED in Phase 0). Structs are `#[repr(C)]`, plain data, and travel behind a pointer.
+3. **Fixed-width types.** `u8, u32, i32, u64, f32`. No `bool` (use `u8`: 0 or 1). No
+   `size_t` or `usize`: counts are `u32`, byte lengths are `u64`, the same on wasm32.
+   Enums are `u32` with fixed values.
+4. **Every function returns a status** (`u32`, section 3). Results come back through
+   out-pointers. The exceptions are `phys_abi_version` and `phys_status_name`, which
+   cannot fail.
+5. **Descriptor structs start with their own size** (`u32 struct_size`), so a newer
+   library can accept an older caller and reject a struct it does not know.
+6. **Batch buffers are (pointer, capacity, stride).** The function checks that the pointer
+   is not null and is aligned to 4 bytes, and that the stride is at least the record size.
+   A larger stride is allowed, so the host can embed the record in its own struct.
+7. **No callbacks into the host.** No function pointers are taken. Events are copied out.
+   (Re-entrancy, panics crossing back, and ordering are the reasons: `ARCHITECTURE.md` 10.)
+8. **`phys_abi_version()`** returns `major << 16 | minor`. The header carries the same
+   constant; `phys_world_create` takes the caller's value and returns `VersionMismatch`
+   when the major differs or the caller's minor is newer. (Rapier's C bindings have such a
+   check: VERIFIED in Phase 0.)
+9. **The header is generated** from the Rust source in CI, checked in, and compiled by a
+   C++ program that then runs (G16.1) [PROPOSED tool: `cbindgen`, a build-time tool of
+   `phys_ffi` only, never a dependency of a core crate].
+10. **Additive within a major version:** functions and trailing struct fields may be
+    added. Nothing is removed or changed without a new major.
+
+## 2. Handles and lifetimes
+
+- Worlds, bodies, shapes and joints are `u64` handles: generation and index
+  (`ARCHITECTURE.md` 3). 0 is "none".
+- **World handles** index a registry inside `phys_ffi`. A null, stale, random or
+  wrong-kind handle returns `InvalidHandle`. It is an array lookup and a generation
+  compare, never a pointer dereference, so a bad handle cannot be undefined behaviour.
+- **Version 1 returns no pointers into engine memory.** Every read copies into a buffer
+  the caller owns. So there is no lifetime rule to get wrong: nothing the host holds can
+  dangle.
+  - BRIEF section 7 asks to evaluate read-only views of contiguous state. Assessed: a
+    view would be valid only until the next mutating call and would freeze the internal
+    layout into the ABI. Copying 5,000 transforms is about 140 KB per frame. Not in
+    version 1; revisit only if a profile shows the copy matters.
+- Buffers the host passes in are used only during the call. The engine keeps no pointer.
+- `phys_world_destroy` frees the world and retires its handle. Using it afterwards
+  returns `InvalidHandle`.
+- Text (status names, the last error message) is copied into a caller buffer as UTF-8
+  with a terminating zero. If it does not fit: `BufferTooSmall` and the size needed.
+
+## 3. Errors
+
+The numbers are those of `ARCHITECTURE.md` section 7, unchanged: 0 `Ok`, 1
+`InvalidHandle`, 2 `InvalidArgument`, 3 `CapacityExceeded`, 4 `WorldPoisoned`, 5 `Busy`,
+6 `BufferTooSmall`, 7 `BadImage`, 8 `VersionMismatch`, 9 `AssetMissing`, 10
+`AssetMismatch`, 11 `NonFinite`, 12 `Panic`, 13 `FpEnvironment`, 14 `Unsupported`.
+
+- A failed call changes nothing (all or nothing). The two exceptions are `Panic` and
+  `NonFinite`: they poison the world (section 4; `ARCHITECTURE.md` 7).
+- Detail is fetched with `phys_world_last_error(world, &detail)`: for
+  `CapacityExceeded` the kind and the count needed; for `BufferTooSmall` the size; for
+  `BadImage` the stage and byte offset; for `Panic` the message.
+- The C# wrapper turns statuses into exceptions only in editor and development builds
+  [PROPOSED]. In release builds it returns them, because exceptions allocate.
+
+## 4. Panics
+
+- **Every exported function catches panics inside itself** with `catch_unwind`. A panic
+  that reaches an `extern "C"` boundary aborts the process since Rust 1.81 (VERIFIED in
+  Phase 0), and in an editor that closes the editor.
+- On a caught panic: the world involved is marked **poisoned**, the message is stored, and
+  the call returns `Panic`. A poisoned world accepts only restore, read-only copies and
+  destroy. Other worlds are unaffected.
+- **`phys_debug_force_panic(world)`** exists in every build, including release. It panics
+  inside the guarded region and does nothing else. It is how gate G5.2 tests the shipped
+  binary and not a special test build (CLAUDE.md rule 15).
+- **What a catch cannot stop, stated plainly (BC-19):**
+  - A build with `panic = "abort"`. The library refuses to compile that way (a
+    compile-time check), and the build profile is in the locked configuration.
+  - Stack overflow. The core uses no recursion; tree walks use fixed-size explicit stacks.
+  - Running out of memory. Allocation happens only in create, register and `reserve`
+    calls, through fallible reservation that returns `CapacityExceeded`. `step()` never
+    allocates.
+  - A panic while already panicking.
+  "Never abort the host editor" is therefore a goal with these named exceptions.
+
+## 5. Threads
+
+- **One call at a time per world.** Each world has a busy flag taken with an atomic
+  compare-and-swap at the start of every call. A second call on the same world while one
+  is running returns `Busy`. It is never a data race, even if the host gets it wrong.
+- **Any thread may call**, as long as calls on one world do not overlap. The engine keeps
+  no thread-local state.
+- Different worlds are independent and may run on different threads at once.
+- The engine starts no threads before Phase 15. After that, a world may own a worker pool
+  whose size is a setting; results do not depend on it (`DETERMINISM.md` rule 6).
+- The calling thread's float settings are probed (`DETERMINISM.md` rule 12).
+
+## 6. Batching: no per-object call per frame, no per-frame garbage
+
+| Call | Does |
+|---|---|
+| `phys_world_step(world, &report)` | one fixed tick |
+| `phys_world_step_or_grow(world, &report)` | steps; on `CapacityExceeded` reserves what was asked plus 50% and steps again; reports that it did |
+| `phys_bodies_copy_states(world, out, capacity, stride, &count)` | position, rotation, velocities, flags for every body, ascending index |
+| `phys_bodies_copy_changed(world, out, capacity, stride, &count)` | only bodies that moved, woke, slept or were set since the last call; the call clears the list. The list is not simulation state and is not hashed (`NETCODE.md` 3) |
+| `phys_bodies_set_states(world, in, count, stride, wake_mode)` | corrections in one call |
+| `phys_bodies_apply_forces(world, in, count, stride)` | forces, torques, impulses in one call |
+| `phys_joints_set_targets(world, in, count, stride)` | grab and motor targets |
+| `phys_events_copy(world, out, capacity, stride, &count)` | this tick's events, in the documented order |
+| `phys_bodies_create(world, in_descs, count, stride, out_handles)` | many bodies in one call |
+
+- If a buffer is too small the call returns `BufferTooSmall` with the count needed and
+  writes nothing.
+- The C# wrapper uses buffers it allocates once (`NativeArray`), and structs only. Test:
+  AT-11-02 measures managed allocation per frame as zero after warm-up; you confirm in the
+  Unity profiler (G11.4).
+- Single-object functions exist too, for setup and tools. The per-frame path does not
+  need them.
+
+## 7. Queries, assets, snapshots across the boundary
+
+- Queries take a pointer to a query struct and fill a caller buffer with hits in the
+  documented order. Batched ray casts take an array of rays.
+- `phys_asset_register_hull` and `phys_asset_register_mesh` take vertex and index buffers
+  and an asset ID, copy what they need, and return the content hash.
+- `phys_world_write_image` and `phys_world_read_image` move the portable image as bytes
+  (`NETCODE.md`). `read_image` treats its input as hostile. The in-process rollback
+  snapshot is an opaque handle with create, save, restore and destroy.
+
+## 8. What the host must know (the contract, in one place)
+
+1. Check `phys_abi_version` once.
+2. One call at a time per world.
+3. Pass buffers you own. Do not expect the engine to remember them.
+4. Check every status. After `Panic` or `NonFinite`, restore the world or destroy it.
+5. After `CapacityExceeded`, call reserve and step again, or use `step_or_grow`.
+6. Call the engine with the default float environment.
+
+## 9. Coordinates
+
+**The core is always right-handed, Y up, metres, radians.** Conversion is done in
+`phys_ffi`, chosen once per world by a `convention` field at creation: `Engine` (no
+change), `Unity`, `Unreal`. Every position, rotation, velocity, angular quantity, force,
+torque and mesh that crosses the ABI for that world is converted on the way in and out,
+inside the batch loops. So there is one implementation with one set of tests, and C# does
+no maths per frame.
+
+**The general rule (DERIVED).** A handedness change is a linear map `P` with determinant
+-1. Ordinary vectors (position, velocity, force) become `P v`. Axial quantities (angular
+velocity, torque, angular momentum, the vector part of a quaternion) become `-P w`,
+because they are defined through a cross product, which changes sign under a mirror. The
+quaternion's `w` is unchanged. Triangle winding flips.
+
+**Unity** (left-handed, Y up, Z forward: VERIFIED in Phase 0). `P` mirrors Z.
+
+| Quantity | Engine to Unity |
+|---|---|
+| position, linear velocity, force | `(x, y, z) -> (x, y, -z)` |
+| rotation quaternion | `(x, y, z, w) -> (-x, -y, z, w)` |
+| angular velocity, torque | `(x, y, z) -> (-x, -y, z)` |
+| mesh triangles | swap two indices of each triangle |
+| lengths, masses, time | unchanged |
+
+The map is its own inverse. Check script K: for 1,000 random rotations and angular
+velocities, "convert then rotate with the host's formula" equals "rotate then convert" to
+rounding (error 0); the naive rule `(x, y, -z, w)` is wrong by up to 15.7 on vectors of
+length up to 8.7.
+
+**Unreal** (left-handed, Z up, X forward: VERIFIED in Phase 0; **the unit is UNVERIFIED**,
+BRIEF says "normally centimetres", BC-28). Planned for after 1.0 and untested. `P` swaps
+Y and Z, and lengths are multiplied by 100.
+
+| Quantity | Engine to Unreal |
+|---|---|
+| position, linear velocity | `(x, y, z) -> 100 (x, z, y)` |
+| rotation quaternion | `(x, y, z, w) -> (-x, -z, -y, w)` |
+| angular velocity (rad/s) | `(x, y, z) -> (-x, -z, -y)` |
+| force | `100 (x, z, y)` in Unreal's own force unit; torque needs `100^2`; **to be checked against Epic's documentation before any Unreal work** |
+
+Check script K confirms the rotation and angular velocity rules for this map (errors
+below 1e-14). Which horizontal engine axis becomes Unreal's forward axis is a convention
+of the plugin, to be fixed then.
+
+**Tests:** AT-05-01 (random rotations, never only axis-aligned ones; a round trip that
+must be the identity bit for bit; a tilted spin compared with Unity's own maths in a real
+scene).
+
+## 10. Unity specifics
+
+- **Target:** Unity 6000.3 (D-003), Windows x64 first. Other platforms are listed with
+  their real tested status (G16.6), never implied.
+- **How engine bodies meet Unity's own physics (G11.5):** they do not interact. A Unity
+  `Rigidbody` and an engine body pass through each other. The package brings its own
+  components. Level geometry is converted from Unity meshes and primitive colliders to
+  engine shapes by an editor tool. Unity's `Physics.Raycast` does not see engine bodies;
+  the package has its own query calls. This is the main cost of adopting any outside
+  engine (PROBLEMS.md P24), and the README says so.
+- **Unity's physics backend API** could remove that cost. It is an internal protocol with
+  no guarantee (COMPARISON.md), and on 6000.3 a third-party backend probably cannot be
+  selected (BC-21). Gate G5.3 investigates. **The package must work without it.**
+- The wrapper calls `step` from `FixedUpdate`, or from its own fixed loop with the
+  documented catch-up limit; the choice is a package setting and both give the same ticks.
+- Display interpolation between ticks is done in the wrapper, is labeled, and never
+  touches engine state.
+
+## 11. The web build
+
+`phys_wasm` is a separate binding for browsers. It is not this C ABI and is not allowed
+to change it or the core (CLAUDE.md rule 12; AT-17-02).
+
+## 12. Tests
+
+| What | Test |
+|---|---|
+| coordinate conversion | AT-05-01 |
+| forced panic, bad handles | AT-05-02 |
+| float environment | AT-05-03 |
+| version check, header | AT-11-01 |
+| batching, zero garbage | AT-11-02 |
+| every function misused; C++ program in CI | AT-16-01 |
+| errors documented | AT-16-03 |
+
+## 13. Function list (shape only; fixed in the Phase 5 and 11 plans)
+
+```
+phys_abi_version, phys_status_name
+phys_world_create, phys_world_destroy, phys_world_step, phys_world_step_or_grow,
+phys_world_reserve, phys_world_get_capacity, phys_world_last_error, phys_world_state_hash,
+phys_world_write_image, phys_world_read_image, phys_world_shift_origin
+phys_rollback_create, phys_rollback_save, phys_rollback_restore, phys_rollback_destroy
+phys_asset_register_hull, phys_asset_register_mesh
+phys_body_create, phys_bodies_create, phys_body_destroy, phys_body_get_state,
+phys_bodies_copy_states, phys_bodies_copy_changed, phys_bodies_set_states,
+phys_bodies_apply_forces, phys_body_set_property
+phys_shape_create, phys_shape_destroy, phys_shape_set_material, phys_shape_set_filter
+phys_joint_create, phys_joint_destroy, phys_joints_set_targets, phys_joint_get_state
+phys_events_copy, phys_touching_pairs_copy
+phys_query_ray, phys_query_rays, phys_query_overlap, phys_query_shape_cast, phys_query_closest
+phys_toolkit_grab_begin, phys_toolkit_grab_end, phys_toolkit_rope_create,
+phys_toolkit_ragdoll_create, phys_toolkit_character_move
+phys_debug_force_panic, phys_debug_copy_contacts, phys_debug_copy_aabbs, phys_debug_counters
+```
+
+## 14. Under Path B (build on Box3D or Rapier)
+
+- **Kept almost whole:** sections 1 to 6, 8 to 10 and 12. An ABI for Unity is needed
+  either way, and these rules do not depend on whose solver runs underneath.
+- **Changes:** section 4's promises extend only as far as the other engine's own code
+  allows. A C engine (Box3D) can crash in ways no Rust catch stops, so "poisoned world,
+  editor survives" could not be promised for faults inside it. Section 7's snapshot calls
+  follow that engine's format. Section 9 would convert to that engine's convention, with
+  the same tests.
+- **Already exists elsewhere:** Unity bindings for Box3D (box3d-unity) and C bindings for
+  Rapier (COMPARISON.md). Under Path B the honest question is what this layer adds to
+  those.
+
+## 15. What I am least sure about
+
+1. **The float-environment probe and Unity's threads** (`DETERMINISM.md` rule 12).
+2. **Conversion inside `phys_ffi`** against conversion in C#. One implementation is safer;
+   it also puts an engine-specific switch into the ABI.
+3. **`step_or_grow` as the default in the Unity package.** It hides the capacity error
+   that `ARCHITECTURE.md` 8 makes loud on purpose. I think a logged, automatic grow is
+   right for most users. It is your call.
+4. **The Unreal table.** Only the rotation rules are checked. Units for force and torque
+   are not.
diff --git a/docs/spec/MATH.md b/docs/spec/MATH.md
new file mode 100644
index 0000000..121edcc
--- /dev/null
+++ b/docs/spec/MATH.md
@@ -0,0 +1,1667 @@
+# Math and algorithms
+
+Phase 1, written 2026-12-02. **Status: proposed.** No engine code exists.
+
+Labels, as in `docs/research/RESEARCH.md`: **VERIFIED** = a source I opened says it (the
+source is named; most were opened in Phase 0 and are cited through RESEARCH.md by short
+name). **DERIVED** = worked out here; the check script `docs/spec/check_spec_math.py` tests
+it and the section letter is given. **INFERENCE** = textbook knowledge or my conclusion, not
+re-opened. **UNVERIFIED** = from memory, not opened. **[PROPOSED]** = a choice you have not
+approved yet.
+
+Path A (own engine) is not settled (D-001, D-006). Section 17 says what in this file would be
+unused under Path B.
+
+The check script is not engine code. Its `[model]` lines run small Python versions of the
+rules below in double precision. They show what a rule does. They are not results of an
+engine.
+
+## 1. Conventions, units and named tolerances
+
+- Right-handed axes, Y up. Metres, kilograms, seconds, radians (BRIEF section 7).
+- `f32` everywhere in simulation state [PROPOSED; `ARCHITECTURE.md` 4.2 gives the limits].
+- Vectors are columns. `R(q)` is the rotation matrix of quaternion `q`.
+- A body's pose is the position `x` of its **centre of mass** and the rotation `q` from body
+  axes to world axes: a body point `p_b` is at `x + R(q) p_b`.
+- `h_tick` is one tick. `h = h_tick / n_sub` is one substep. `g = 9.81 m/s^2` by default.
+
+All tolerances are named constants in one place in the code. Starting values [PROPOSED]:
+
+| Name | Value | Used for | Where from |
+|---|---|---|---|
+| `LINEAR_SLOP` | 2 mm | overlap a resting contact keeps | own choice; see 8.3 for why not 5 mm |
+| `SPECULATIVE_MARGIN` | 20 mm | contacts are made when closer than this | Jolt's default is 0.02 m (VERIFIED, `PhysicsSettings.h`) |
+| `AABB_MARGIN` | 0.1 m | enlarged boxes in the broad-phase | own choice; Box2D's value was not found |
+| `PUSH_OUT_SPEED` | 3 m/s | fastest overlap removal | Box2D v3 `contactSpeed` (VERIFIED, `types.c`) |
+| `CONTACT_HERTZ` | 30 Hz | contact softness | Box2D v3 (VERIFIED); likely to rise, see 8.3 |
+| `CONTACT_DAMPING_RATIO` | 10 | contact softness | Box2D v3 (VERIFIED) |
+| `RESTITUTION_SPEED` | 1 m/s | slower impacts do not bounce | Box2D v3 `restitutionThreshold` (VERIFIED) |
+| `STATIC_FRICTION_SPEED` | 0.01 m/s | below it a contact uses static friction | own choice |
+| `SLEEP_SPEED` | 0.05 m/s | sleep test | Box2D v3 body default (VERIFIED) |
+| `SLEEP_TIME` | 0.5 s | time below `SLEEP_SPEED` before sleep | own choice; Box2D's value was not found |
+| `GJK_MAX_ITER` | 32 | iteration limit | own choice |
+| `GJK_REL_EPS` | 1e-6 | GJK progress test | own choice |
+| `TOI_MAX_ITER` | 20 | conservative advancement | own choice; check script J |
+| `TOI_TARGET_GAP` | 5 mm | where a swept body is stopped | own choice |
+| `TOI_ALLOWED_OVERLAP` | 15 mm | overlap the sweep leaves to the contact rows of a pair already in contact (10.2) | own choice (fix run): above `LINEAR_SLOP` plus the rest depths of 8.3, so a loaded resting body is not stopped; below the envelope's 20 mm |
+| `PARALLEL_EPS` | 1e-6 (sine squared) | "these two edges are parallel" | own choice |
+| `MESH_EDGE_ANGLE` | 5 degrees | flat mesh edges are inactive | Jolt's default (VERIFIED, [Jolt arch]) |
+| `JACOBI_SWEEPS` | 8 | principal axes | DERIVED, check script D |
+| `FRICTION_NEWTON_STEPS` | 5 | Newton steps of the friction rule at the limit (9.1) | DERIVED, check script U (fix run 5; unreviewed (fix run 5)); the count is proposed, D-018 |
+
+## 2. Vectors, quaternions and frames
+
+**2.1 Types.** `Vec3`, `Quat` (stored `x, y, z, w`; Hamilton product), `Mat3`, `Aabb`.
+Every operation is plain `+ - * /` and `sqrt` on `f32`, written out, in a fixed order.
+`DETERMINISM.md` says why.
+
+**2.2 Rotation by a quaternion.** `v' = q v q^-1`. `q` and `-q` are the same rotation.
+Quaternions in state are kept at unit length: after every update `q <- q / |q|`.
+If `|q|^2` is not finite or is below 1e-12 the world reports `NonFinite` (it never guesses).
+
+**2.3 Angular velocity.** `w` is in **world** axes. A body point at offset `r` from the
+centre of mass moves at `v + w x r`. The orientation changes by
+
+    q_dot = 1/2 (w, 0) * q        (the angular velocity quaternion multiplies on the LEFT)
+
+DERIVED, check script B: over 100 random states the left form reproduces `w x r` to 1e-5;
+the right form (`q * (w, 0)`, which is correct only for `w` in body axes) is wrong by up to
+5.75 times the speed.
+
+**2.4 Inertia.** Each body stores its inertia in its principal frame: three principal
+moments `(I1, I2, I3)` as their inverses, and a fixed rotation `q_p` from principal axes to
+body axes. (Jolt stores it the same way: INFERENCE.) Then
+
+    I_world^-1 = R D R^T,   R = R(q) R(q_p),   D = diag(1/I1, 1/I2, 1/I3)
+
+It is recomputed from `q` whenever `q` changes. A diagonal tensor is used **only** in the
+principal frame (BRIEF 5.6.1). A static or kinematic body has inverse mass 0 and `D = 0`.
+
+## 3. Integration
+
+**3.1 Linear motion: semi-implicit Euler.** `v' = v + h (g s + F / m)`, then `x' = x + h v'`
+(`s` is the body's gravity scale). Source: [Catto 2015] recommends it (VERIFIED).
+With constant `g` and `N` steps (DERIVED, check script A, 200 random cases stepped one step
+at a time: the formula to 5.0e-13, the gap below to 1.4e-11 m):
+
+    y_N = y0 + v0 N h - g h^2 N (N + 1) / 2
+
+It is lower than the exact parabola by `g h t / 2` at `t = N h`, for any `v0`: 0.08175 m
+after 1 s at 60 Hz with one substep, 0.02044 m with four.
+
+**3.2 The step is "kick, then drift".** A substep first changes velocities (gravity, forces,
+contact and joint impulses) and then lets every body **move freely** for `h` with the new
+velocity. Linear free motion is `x += h v`. Rotational free motion is 3.3.
+
+**3.3 Free rotation [PROPOSED; this changes Phase 0's leading option].**
+
+Euler's equation for a free body, in principal axes, with body angular momentum
+`P = (I1 w1, I2 w2, I3 w3)`:
+
+    P_dot = P x w_b,     w_b = (P1 / I1, P2 / I2, P3 / I3)
+
+The energy is `H = P1^2 / (2 I1) + P2^2 / (2 I2) + P3^2 / (2 I3)`: a sum of three terms.
+The motion under **one** term alone, say term `i`, is exact and simple: `P_i` does not
+change, the body turns about its own axis `i` at the constant rate `P_i / I_i`, and `P`
+(seen from the body) turns the other way by the same angle. DERIVED: put `w_b = (P_i / I_i)
+e_i` into the equation above.
+
+**The rule.** One free step of length `h` is five such turns, in the order
+axis 1 for `h/2`, axis 2 for `h/2`, axis 3 for `h`, axis 2 for `h/2`, axis 1 for `h/2`
+(a symmetric splitting). For each turn, with `a = c h P_i / I_i` (`c` is 1/2 or 1) and
+`t = a / 2`:
+
+    cos = (1 - t^2) / (1 + t^2),   sin = 2 t / (1 + t^2)     (a turn by 2 atan(a / 2))
+    P  <- turn of P about e_i by the angle with (cos, -sin)
+    q  <- q * q_p * (t e_i, 1) * q_p^-1 / sqrt(1 + t^2)      (the body turns by +angle about its own PRINCIPAL axis i)
+
+then `q` is normalised and `w = R(q) R(q_p) (P1/I1, P2/I2, P3/I3)`.
+Only `+ - * /` and `sqrt` are used: no sine or cosine in the step.
+`q_p` is the fixed rotation from the principal frame to the body frame (4.5). The same
+thing, cheaper: carry `q_w = q * q_p` through the five turns with
+`q_w <- q_w * (t e_i, 1) / sqrt(1 + t^2)`, and set `q = q_w * q_p^-1` at the end.
+**Fixed in the fix run (review finding R9; unreviewed).** The first text had
+`q <- q * (t e_i, 1)`, which turns the body about its body axis `i`. For a body whose
+principal axes are tilted against its body frame (hulls, compounds) that loses the world
+angular momentum: by up to 1.88 times its size in 10 s in the model, against 3e-14 with
+the line above (check script C, 20 random bodies).
+
+**Three equal moments** (fix run, review finding R14; unreviewed). If the three stored
+moments are equal (spheres, cubes), the free step is one rational turn about `w`, in
+world axes: with `t = h w / 2`, `q <- (t, 1) * q / sqrt(1 + |t|^2)`, and `w` does not
+change. Five turns would keep `w` too, but their error would depend on how `w` lies to
+axes that 4.5 picked arbitrarily: 0.23% to 0.91% of the angle at 20 rad/s and 60 Hz in
+the model. One turn gives 0.91% about every axis.
+
+Why it is good (DERIVED, check script C):
+- `R P`, the angular momentum in world axes, is **exactly** unchanged by every turn, because
+  the body and `P` turn by opposite angles. Only rounding remains.
+- Each turn is the exact motion of an energy that depends on `P_i` alone (the rational
+  angle only changes which one). Such steps cannot gain or lose energy steadily; the energy
+  error stays bounded.
+- A sphere, or any body with `w = 0`, is unchanged apart from turning at its constant rate.
+
+What the models show, full update with orientation, 10 s, inertias (1, 2, 3), spin 5 rad/s
+about the middle axis with a 10% wobble:
+
+| Rule | Step | Energy change | Size of L | Direction of L | Flip interval error |
+|---|---|---|---|---|---|
+| Implicit Euler, one Newton step ([Catto 2015]) | 60 Hz | 30.3% | -16.1% | 3.13 deg | 0.45% |
+| same | 240 Hz | 9.1% | -4.6% | 0.52 deg | 0.11% |
+| Explicit, size of L restored (as Jolt does: UNVERIFIED, from memory) | 60 Hz | 0.37% | 0 | 1.50 deg | 5.4% |
+| **Splitting, rational turns (proposed)** | 60 Hz | 0.0045% | 0 | 0 | 0.045% |
+| same | 240 Hz | 0.0003% | 0 | 0 | 0.003% |
+
+Over 90 random bodies (inertia ratios 1.3 to 2.5, spin 2 to 10 rad/s, wobble 10% to 30%)
+the proposed rule's largest energy change is 0.093% at 60 Hz and its largest flip-interval
+error 0.46%. The implicit rule in the same ranges loses up to 56% of the energy at 60 Hz
+and 24% at 240 Hz.
+
+- **What Phase 0 said.** RESEARCH.md section 1 named Catto's implicit step as the leading
+  option and expected it to lose "a little" energy. The model says it loses a lot for a
+  tumbling body. Its own formula is there: `f = h w_b x (I w_b)`,
+  `J = I + h (skew(w_b) I - skew(I w_b))`, `w_b <- w_b - J^-1 f` (VERIFIED, [Catto 2015]).
+  A fully solved implicit step never raises energy or the size of L (DERIVED: `|L2|^2 =
+  |L1|^2 - h^2 |w2 x L2|^2`, check script C). The one-Newton-step version can raise them
+  slightly in one step (by up to 2.2% in energy and 2.6% in `|L|` over the script's 4,000
+  states, spin up to 60 rad/s), though over 20 s it never climbed above its start in 40
+  random bodies.
+- **Cost.** Five turns per body per substep: about 5 divisions, 5 square roots and 100
+  multiplications. Bodies with `w = 0` skip the step. Bodies with three equal moments
+  take one turn (above).
+- **Accuracy of the angle.** A turn intended as `a` is `2 atan(a / 2)`, so a body with
+  three equal moments turns too little by about `(w h)^2 / 12` of its angle, about any
+  axis: 0.058% at 20 rad/s with 240 Hz substeps, 0.91% at 60 Hz (DERIVED, check script
+  C). The world angular velocity stays exact. For other bodies the five turns have an
+  error of the same order, which depends on the axes; the tests bound it through the
+  flip interval (AT-03-04). A first-order update with normalisation turns the same
+  `2 atan(a / 2)`, so the angle alone does not tell the two apart (fix run, R14).
+- **Sources.** Splitting the free rigid body into three axis turns is a known method in
+  the numerical literature (McLachlan 1993; Reich 1994; Hairer, Lubich and Wanner,
+  "Geometric Numerical Integration"). **UNVERIFIED: I did not open these in this run.** The
+  derivation above does not depend on them. Phase 3's plan must open one before coding.
+- **Not yet known.** How this behaves inside the contact solver. The solver's prediction of
+  where a contact point will be assumes the body turns by `h w`; this rule turns it by an
+  angle that differs at second order. I expect no problem (the usual update has an error of
+  the same order). It is untested. See section 18.
+- **What would change the choice.** If Phase 3 or the Phase 8 prototypes show jitter or
+  energy gain at spinning contacts that the implicit rule does not show. The fallback is
+  the implicit rule, and then AT-03-05's limits must be set again.
+
+**3.4 The flip interval (the oracle for AT-03-04).** For `I1 < I2 < I3`, with `L^2 = sum
+(I_i w_i)^2` and `2E = sum I_i w_i^2` (INFERENCE: Landau and Lifshitz, Mechanics, section
+37; DERIVED check against RK4 to 3e-12, check script C). If `L^2 > 2 E I2`:
+
+    k^2 = (I2 - I1)(2E I3 - L^2) / ((I3 - I2)(L^2 - 2E I1))
+    T   = 4 K(k^2) sqrt(I1 I2 I3 / ((I3 - I2)(L^2 - 2E I1)))
+
+otherwise swap the roles of `I1` and `I3` in both lines. `K` is the complete elliptic
+integral of the first kind, computed by the arithmetic-geometric mean. The middle-axis
+angular velocity changes sign every `T / 2`. For inertias (1, 2, 3) at 5 rad/s the period
+is 6.859 s with a 0.1 rad/s wobble and 10.052 s with 0.01 rad/s: the same numbers Phase 0
+got by integration.
+
+**3.5 Damping.** Default 0. If the user sets linear damping `c`: `v <- v / (1 + h c)` each
+substep (an implicit step, stable for any `c`; same form for angular). It is visible in the
+configuration and tested at stated values (AT-03-13). Nothing else damps.
+
+## 4. Mass properties
+
+**4.1 Sphere and box.** Sphere `I = 2/5 m r^2`. Box with full sides `a, b, c`:
+`Ixx = m (b^2 + c^2) / 12` and so on (INFERENCE, textbook).
+
+**4.2 Capsule** along Y, cylinder height `L`, radius `r`, cylinder mass `mc`, each
+hemisphere `mh` (DERIVED; check script D, 20 random capsules against 20,000-slice
+integration, worst difference 7e-8):
+
+    Iyy = mc r^2 / 2 + 2 (2/5) mh r^2
+    Ixx = Izz = mc (r^2 / 4 + L^2 / 12) + 2 mh [ (83/320) r^2 + (L/2 + 3 r / 8)^2 ]
+
+**4.3 Convex hull or closed mesh.** Sum signed tetrahedra from the origin to each
+triangle `(a, b, c)` with outward winding. With `d = a . (b x c)` (DERIVED; check script D,
+50 rotated and shifted boxes as 12-triangle meshes, worst difference 9e-13):
+
+    volume     += d / 6
+    first moment += d (a + b + c) / 24
+    covariance += (d / 120) A M A^T,   A = [a b c],   M = [[2,1,1],[1,2,1],[1,1,2]]
+
+Then mass `= density * volume`, centre `= first moment / volume`, inertia about the origin
+`= density (trace(C) E - C)`, shifted to the centre by the parallel-axis rule. Source for
+the approach: [Eberly] (VERIFIED in Phase 0). Sums are done in `f64` at shape creation
+(not in the step) and stored as `f32`. Negative or zero volume is an error
+(`InvalidArgument`): inward winding gives exactly the negative mass (check script D).
+
+**4.4 Compound.** Rotate each child's tensor into the body frame, shift it to the common
+centre of mass with `I' = I + m (|d|^2 E - d d^T)`, and add.
+
+**4.5 Principal axes.** Cyclic Jacobi rotations with a **fixed** 8 sweeps, no data-dependent
+stop (check script D: 2,000 random tensors, 30% with nearly equal moments; the off-diagonal
+part is about 2e-22 relative after 4 sweeps). Then, so the answer is unique: sort the
+moments ascending with ties kept in index order; flip axis signs so the largest component
+of axes 1 and 2 is positive; set axis 3 = axis 1 x axis 2.
+
+**4.6 Limits.** Moments below 1e-9 of `m r_max^2` are refused at creation (a needle with no
+thickness has no usable inertia). Equal moments make the axes arbitrary; the rule in 4.5
+still gives one answer, so every machine uses the same axes. The exact motion does not
+depend on the choice. The computed motion of a body with two equal moments does, at
+second order in `w h` (the five turns of 3.3). A body with three equal moments takes
+one turn about `w`, which uses no axes (fix run, review finding R14).
+
+## 5. Broad-phase
+
+**5.1 Choice [PROPOSED]: a dynamic tree of enlarged AABBs**, one tree for moving shapes
+and one for static shapes.
+
+| Method | Good at | Weak at | Verdict |
+|---|---|---|---|
+| Dynamic AABB tree, enlarged boxes | mixed sizes, sparse worlds, rays and queries | shape depends on history | chosen |
+| Sweep and prune | mostly still scenes | bodies lined up on one axis; teleports (network corrections) | rejected |
+| Grid or spatial hash | many equal sizes | size ratio 1e4 (AT-04-01); needs hashing | rejected |
+
+Honest cost (INFERENCE): a query is about `log N` in a balanced tree; a tick is about
+`N log N` in a spread-out scene. If everything overlaps everything, there are `N^2 / 2`
+pairs and no structure helps.
+
+**5.2 Enlarged boxes.** Each shape has a **reach box**: its tight box grown by
+`SPECULATIVE_MARGIN` on every side, so that two shapes closer than the margin always have
+reach boxes that overlap. Its **enlarged box** is a reach box plus `AABB_MARGIN`, and it
+changes only when the reach box leaves it. The enlarged boxes are simulation state (they
+depend on history) and are in snapshots. **The tree's shape is not state:** see 5.3.
+
+**The box of a motion** from pose 0 to pose 1 is the reach box at pose 0, joined with the
+same box moved by `x1 - x0`, and grown by `r_max * angle(q0, q1)`: no point of a turning
+body is farther than that from where the straight move alone would put it. Stage 6 uses it
+as the reach box of every awake dynamic shape, so the enlarged boxes cover the whole tick
+before the sweep reads them (10.2). Stage 1 uses it for moving kinematic shapes (5.3).
+(Changed in the fix run, unreviewed. The first text enlarged the tight box, which does not
+guarantee that two shapes 20 mm apart are a pair; I found that while fixing review
+finding R3, and it is needed for 10.1 to hold.)
+
+**5.3 The pair set is a pure function of the enlarged boxes and of the kinematic bodies'
+poses and velocities.** A pair `(A, B)`, shape indices with `A < B`, is in the set when:
+the enlarged boxes overlap, or one of the two is a moving kinematic shape whose motion box
+(below) overlaps the other's enlarged box; the filter allows it; the shapes are on
+different bodies; at least one body is dynamic and awake (or a
+moving kinematic one); and no joint between the bodies disables collision. The set is
+produced in ascending order of the key `(A << 32) | B`. However the tree is shaped, the
+same boxes give the same sorted list. Rebuilding the tree changes nothing (AT-04-02).
+Manifolds for a mesh or compound add the child index: key `(A, B, child)`.
+A pair that drops out of the set only because its bodies fell asleep keeps its manifold:
+it is carried over (section 12).
+This is the lesson of Box3D issue 186 (VERIFIED in Phase 0, RESEARCH.md section 3).
+
+**Moving kinematic shapes (fix run, review finding R3; unreviewed).** A kinematic body's
+velocity is set by the host and holds for the whole tick, so stage 1 knows its motion. For
+each moving kinematic shape, in ascending shape index, stage 1 builds a **motion box**
+(5.2's box of the motion from the pose now to the pose at the end of the tick) and queries
+both trees with it. The motion boxes are scratch, not state: stage 1 may not write state
+(`ARCHITECTURE.md` 5), and they follow from state (pose and velocity) alone. Stage 6 reads
+the same list. This is what gives a slow body a contact row against a fast kinematic one
+before they touch (10.1).
+
+**5.4 Queries** (ray, overlap, shape cast, closest point) walk the trees and return hits
+sorted by distance, then shape index. Never in tree order.
+
+## 6. Narrow-phase
+
+**6.1 Which method for which pair [PROPOSED].**
+
+| Pair | Method | Points |
+|---|---|---|
+| sphere, sphere | closed form | 1 |
+| sphere, capsule | closest point on the segment | 1 |
+| capsule, capsule | closest points of two segments; parallel case handled apart | 1 or 2 |
+| sphere, box or hull | GJK distance from the centre; if the centre is inside, the nearest face (exact) | 1 |
+| capsule, box or hull | GJK distance from the axis segment when apart; SAT with the segment when it cuts in; face clipping when the axis is parallel to a face | 1 or 2 |
+| box or hull, box or hull | SAT, then face clipping, or the edge pair's closest points | 1 to 4 |
+| any, mesh triangle | as "hull" for the triangle, then the edge rule of 7.2 | 1 to 4 |
+
+A box is a hull with 8 vertices and gets a faster path with the same results. Spheres and
+capsules are a point or a segment plus a radius, so they are never approximated by
+polygons, and no shape is replaced by a bounding volume (CLAUDE.md rule 1).
+
+**6.2 Support function.** `support(d)` = the vertex with the largest `d . v`; ties go to
+the lowest vertex index. Box: sign pattern of `d`. Hull: a scan (at most 64 vertices
+[PROPOSED]; hill climbing is an optimisation for later).
+
+**6.3 GJK** (distance between the point sets; [Catto 2010], VERIFIED in Phase 0).
+Simplex of at most 4 points; closest point by barycentric coordinates with the
+sub-simplex choice done by exact sign tests in a fixed order. Stops when the support
+point makes no progress (`d . (w - v) <= GJK_REL_EPS |v|^2`), when the simplex contains
+the origin (overlap), or after `GJK_MAX_ITER`. It returns closest points, distance and a
+status: `Separated`, `Overlapping`, or `IterationLimit`. The last is counted and handled
+by 6.9.
+
+**6.4 SAT** for polytopes. Candidate axes: face normals of A, face normals of B, and
+cross products of edge pairs (15 for two boxes). The axis of least overlap wins. Rules:
+- An edge pair is skipped when `|e_a x e_b|^2 < PARALLEL_EPS |e_a|^2 |e_b|^2`.
+- Face axes are preferred over an edge axis unless the edge axis is better by more than
+  5% of the depth plus 0.1 mm [PROPOSED], so a resting box does not flicker between a
+  face contact and an edge contact. Ties between equal axes go to the lower feature index.
+- Edge pairs that cannot be a contact are pruned with the Gauss-map test of
+  [Gregorius 2015] (VERIFIED as the source of the idea in Phase 0; the test itself is
+  INFERENCE until Phase 6 re-opens it).
+
+**6.5 Face clipping** ([Gregorius 2015], VERIFIED in Phase 0). Reference face = the face of
+the winning axis. Incident face = the face of the other shape most against it. Clip the
+incident polygon by the reference face's side planes; keep points below the reference
+plane plus the pair margin (10.1: `SPECULATIVE_MARGIN`, more for a moving kinematic body).
+
+**6.6 Reduction to four points.** In this order: the deepest point; the point farthest
+from it; the point giving the largest triangle area with those two; the point adding the
+most area on the other side. Ties go to the lower clip index. ([Gregorius 2015].)
+
+**6.7 Feature IDs.** Each point's ID is built from what made it: an incident vertex
+(vertex index), or the crossing of incident edge `i` with reference side plane `j`
+(`i`, `j`), packed with the kind into 32 bits. Sphere and capsule pairs use fixed IDs.
+A point with the same pair key and the same ID next tick inherits its impulses (warm
+start). Nothing else does.
+
+**6.8 EPA: assessed, not used [PROPOSED].** BRIEF 5.6.3 lists EPA. Every shape here is a
+polytope, or a point or segment with a radius. For those, SAT gives the exact depth and
+names the features that clipping needs. EPA would add a second algorithm with its own
+failure cases (flat faces in the expanding polytope) for no gain. If a later shape is
+neither (a cylinder, a cone), EPA comes back with it.
+
+**6.9 When something does not converge.** The result is flagged, a counter goes up, and
+the pair falls back in a fixed way: GJK at its limit returns its last simplex's closest
+points (still a valid upper bound on distance). There is no silent "no contact" and no
+unbounded loop (AT-06-03).
+
+**6.10 Degenerate cases covered by AT-06-01:** just touching (distance 0: `Overlapping`
+with depth 0); containment (SAT still finds the least-depth axis); parallel edges (6.4);
+needles and plates (aspect up to 50); size ratio up to 1e3; far from the origin: contact
+points are computed in the frame of body A and stored relative to each body's centre
+(the fix described by [Solver2D], VERIFIED in Phase 0).
+
+## 7. Static meshes and compounds
+
+**7.1 Mesh.** An immutable asset: vertices, triangles (counter-clockwise seen from the
+front, right-handed), a bounding-volume tree built once with a fixed deterministic rule
+(median split on the longest axis), and per-edge flags. Triangles are one-sided [PROPOSED].
+
+**7.2 The edge rule.** At build time each edge is classed from the angle between its two
+triangles: **flat** (within `MESH_EDGE_ANGLE`), **concave**, or **convex**. Only convex
+edges and open border edges are "active". At contact time, if the winning axis for a
+triangle comes from an inactive edge or one of its end vertices, the normal is replaced
+by the triangle's face normal and the depth is measured along it. For an active convex
+edge the normal must lie between the two face normals; otherwise it is clamped to the
+nearer one. Sources: Jolt's active edges and Box2D's ghost-collision rule (both VERIFIED in
+Phase 0, RESEARCH.md section 5). This engine's version is INFERENCE until built.
+
+**7.3 The bound** is AT-07-02's: height within 1 mm and speed within 1% of the same motion
+on one flat box.
+
+**7.4 Compounds.** A body may carry several shapes, each with its own pose in the body
+frame. Each shape is its own broad-phase entry. Mass comes from 4.4.
+
+## 8. The solver
+
+The solver is **not chosen**. 8.7 is the plan that chooses it at gate G8.1. Sections 8.1
+to 8.6 describe the leading hypothesis, Soft Step (BRIEF 5.6.4), in enough detail to
+build its prototype. They are [PROPOSED] as a whole.
+
+**8.1 A velocity constraint.** One row has a Jacobian `J`; the constraint speed is
+`v_c = J v`; the inverse effective mass is `k = J M^-1 J^T`. For a contact normal `n` at
+offsets `r_A`, `r_B` from the centres of mass:
+
+    v_c = n . (v_B + w_B x r_B - v_A - w_A x r_A)
+    k   = 1/m_A + 1/m_B + (r_A x n) . I_A^-1 (r_A x n) + (r_B x n) . I_B^-1 (r_B x n)
+
+An impulse `j` along the row changes velocities by `M^-1 J^T j`. The **accumulated**
+impulse is clamped, not the increment ([Solver2D], VERIFIED in Phase 0).
+
+**8.2 Soft constraints.** A constraint with position error `C` is treated as a spring and
+damper with frequency `f` (`w = 2 pi f`) and damping ratio `z`, stepped implicitly:
+
+    a1 = 2 z + h w,  a2 = h w a1,  a3 = 1 / (1 + a2)
+    bias_rate = w / a1,   mass_scale = a2 a3,   impulse_scale = a3
+    dj = -(mass_scale / k) (v_c + bias_rate C) - impulse_scale j_accumulated
+
+VERIFIED: these are the lines of `b2MakeSoft` in Box2D v3 (`src/solver.h`, opened
+2026-12-02). DERIVED: check script G solves the implicit spring-damper step directly for
+500 random cases and gets the same impulse to 2e-13, also when reached in three passes.
+
+**8.3 How deep a soft contact rests.** In steady state the formula above gives
+(DERIVED; check script G, 40 random cases to 5e-15):
+
+    depth = F k / w^2          (F = the force the row carries, k from 8.1)
+
+For cubes: a cube on the ground with `N` cubes' weight on its four corner points rests
+`N g / w^2` deep. A cube on another cube under `N` cubes' weight rests `2 N g / w^2` deep.
+(Check script G computes a corner's `k` from 8.1, `4 / m` against the ground and so `8 / m`
+between two cubes, and runs four coupled corner rows to `N g / w^2` within 2.4e-15. The
+first text cited the script for these cases when it held only a one-row model: review
+finding R15.)
+
+Joints are soft rows too (11.1), so they sag by the same formula (review finding R12; the
+first text applied it to contacts only). In a hanging chain, joint `i` carries the weight
+below it, with `k = 1 / m_a + 1 / m_b`, or `1 / m` for the joint to the world. Check
+script G gives the numbers and a one-dimensional chain model that settles at them
+(1.8e-15).
+
+| Case | 30 Hz | 60 Hz | 120 Hz |
+|---|---|---|---|
+| one box on the ground | 0.28 mm | 0.07 mm | 0.02 mm |
+| ground contact under a 15-box stack | 4.14 mm | 1.04 mm | 0.26 mm |
+| lowest box-on-box contact in that stack | 7.73 mm | 1.93 mm | 0.48 mm |
+| 1,600 N grab press on a 20 kg box | 2.25 mm | 0.56 mm | 0.14 mm |
+| second joint of a 10-body chain, last body 10 times heavier | 9.94 mm | 2.48 mm | 0.62 mm |
+| the same, last body 100 times heavier | 59.64 mm | 14.91 mm | 3.73 mm |
+| the same, last body 1,000 times heavier | 556.6 mm | 139.15 mm | 34.79 mm |
+
+The column is the frequency of the row in question: `CONTACT_HERTZ` for the contact rows
+(proposed default 30 Hz), the joint frequency of 11.1 for the joint rows (proposed default
+60 Hz). `LINEAR_SLOP` adds to the contact rows only. **For joints:** AT-12-02 allows 5 mm
+at 10:1 and 20 mm at 100:1, so at 60 Hz the sag alone uses 2.48 mm and 14.91 mm of them
+before any motion and before lever arms, which add more; at 1,000:1 it is 139 mm, so that
+ratio is expected to be the first that fails. KT-3 part D at the defaults is
+2.25 + 2 = 4.25 mm of its 5 mm before anything moves.
+
+**Consequence:** AT-09-01 (10 mm) and KT-3 part D (5 mm) can
+be met only if slop plus this depth stays under the limit. With 30 Hz softness and 2 mm
+slop the stack is at 9.7 mm: no margin. So either the contact frequency rises toward
+60 Hz (which needs substeps of 240 Hz or faster to stay stable: INFERENCE; Box2D limits
+the contact frequency to a quarter of the substep rate, UNVERIFIED, from memory), or the
+limit is missed and reported. The prototypes decide (8.7, scene 1).
+**Depth is not the only thing softness costs a stack: open point O-5 (fix run 5;
+unreviewed (fix run 5)).** In a model of the 15-box stack the stack does not stand at
+30 Hz. It leans and falls, because every interface is a hinge with the spring stiffness
+above. The numbers are in 8.7 under scene 1. No value of this section was changed.
+
+**8.4 The contact row.** Per manifold point: anchors stored in each body's frame; each
+substep the separation is recomputed from the current poses,
+`s = n . ((x_B + R_B r_B) - (x_A + R_A r_A)) + s_adjust`.
+- `s > 0` (not touching yet): `bias = s / h`, rigid. The bodies may close the gap this
+  substep and no more. This is the speculative contact (10.1).
+- `s <= 0`: `bias = max(bias_rate (s + LINEAR_SLOP), -PUSH_OUT_SPEED)`, soft.
+- `j_n >= 0` always.
+
+**Round shapes (fix run, review finding R13; unreviewed).** For a sphere, and for the
+round side and ends of a capsule, the anchor stored in the body's frame is the **centre of
+the round part** (the sphere's centre; the nearest point of the capsule's axis), and the
+radius is added along the normal:
+
+    s = n . (c_B - c_A) - rad_A - rad_B + s_adjust        (rad = 0 for a flat or sharp feature)
+
+The lever arm of the impulse is still the contact point, the centre moved by the radius
+along the normal. Reason: the point of a ball's surface that touched at the start of the
+tick is not where the ball touches after it has turned. With the anchor fixed on the
+surface, a ball of radius 0.1 m rolling at 3 m/s would read a gap of 0.78, 3.1, 6.9 and
+12.2 mm over the four substeps (`r (1 - cos(w h k))`; check script G), carry no load, and
+fall until the gap closes. AT-08-01 and AT-08-02 reach 143 to 214 rad/s, which is 0.6 to
+0.9 rad per substep. With the centre as the anchor the error is zero: a ball's centre does
+not move when the ball turns. Boxes and hulls keep anchors fixed in the body, because
+their contact features do turn with them. This rule is my own [PROPOSED]; the review says
+Box2D stores anchors fixed in the body for every shape (UNVERIFIED by me). **Risk kept:**
+the size of the fall was the review's estimate, not a result of mine; AT-08-02 now bounds
+the height of a rolling ball, so a wrong anchor fails a test.
+(One digit corrected in fix run 6; unreviewed (fix run 6): the third gap read 7.0 mm.
+The formula gives 6.949 mm. The check script compared nothing with this sentence until
+review 4's finding m5 had its check made real; the check then failed on that digit. The
+rule of this section is unchanged.)
+
+**8.5 Order of one tick's solve** (after [Solver2D]'s Soft Step, VERIFIED in Phase 0):
+prepare joints and contacts; then for each of `n_sub` substeps: integrate velocities
+(3.1, 3.5); warm start (apply last accumulated impulses); solve joints, then contacts,
+with bias; integrate positions (3.2, 3.3); relax (solve again with no bias and rigid
+rows). After the substeps: restitution (9.6); store impulses in the manifolds.
+Constraints are visited in ascending joint index, then ascending manifold key, then point
+index: one fixed order.
+
+**8.6 Defaults [PROPOSED until G8.1]:** tick 1/60 s; `n_sub = 4`; one solve pass and one
+relax pass per substep; values of section 1. Rapier's default is 4 solver iterations
+(VERIFIED, Rapier 0.36 docs); Jolt's is 10 velocity and 2 position steps (VERIFIED,
+`PhysicsSettings.h`). They are not comparable one to one.
+**What one pass per substep does to a hard push: open point O-4 (fix run 3; unreviewed
+(fix run 3); check script T, a model of AT-10-08's scene in three dimensions, no
+engine).** A kinematic plate at 1 to 20 m/s hits a resting body square on, with no
+restitution. A sphere leaves at the plate's speed, as in one dimension. A box, a capsule
+and a hull leave faster than the plate in 306 of 900 modelled cases, by up to 2.15 m/s
+(1.156 of the plate's speed), and spinning at up to 18.8 rad/s. Two causes were found
+(INFERENCE, from the count beside each). (1) The warm start of 8.5 applies the stored
+impulse again in every substep. After a hard push that impulse is large, and one pass
+over the points of a manifold does not take all of it back: 107 of 300 with one pass
+and no pass of 9.6. (2) The pass of 9.6 is run for a pair with restitution 0. It then
+stops a point that has not touched yet, and it goes through the points once: 11 of 300
+with 16 passes and that pass. With 64 passes per substep and no pass of 9.6 for such a
+pair, 0 of 120 are outside AT-10-08's rule. (Fix run 5, unreviewed (fix run 5): those
+are fix run 3's counts, with the friction rule of that run. The model uses 9.1, which
+the user had replaced on 2026-12-04. With the rule as it is now: 306 of 900, by up to
+2.20 m/s (1.156 of the plate's speed), spin up to 32.3 rad/s; 109 of 300 with one pass
+and no pass of 9.6; 11 of 300 with 16 passes and that pass; still 0 of 120 with 64
+passes and no pass of 9.6. The friction rule is not the cause of O-4.) **No rule of
+8.4, 8.5, 8.6 or 9.6 was changed for this.** A change to the solver is the user's decision (CLAUDE.md rule 13),
+the work counts and the passes are fixed in 8.7 for the comparison, and this is a
+model. It is in `docs/phases/phase-01/NOTES.md`.
+
+**8.7 The solver comparison plan (gate G1.2). Criteria fixed now, before any prototype.**
+
+**Changed in the fix run (review finding R10; unreviewed (fix run)).** The first text left
+each candidate's own settings free, took its cost budget and its tie rule from Soft Step,
+ranked one scene on a higher-is-better number and one on two numbers, and did not say what
+happens if Soft Step fails a hurdle. Those five points are fixed below. No prototype
+exists and no number of any candidate has been seen.
+
+- **Candidates.** (S) Soft Step: substeps, warm start, soft contacts, relax. (P)
+  Sequential impulse (PGS) with warm start and split impulse for overlap. (X) Substepped
+  XPBD. AVBD gets a prototype only if the three are done and time remains; its result
+  would be reported and could not win by default (BRIEF 5.6.7).
+- **Same for all:** this document's narrow-phase and manifolds; the friction rule of 9.1
+  to 9.3 (two tangents, one limit on the vector; wording changed in fix run 2 with 9.1,
+  unreviewed (fix run 2)); the restitution rule of 9.6; `LINEAR_SLOP`, `PUSH_OUT_SPEED` and
+  `RESTITUTION_SPEED`; `f32`; one thread; release build; your machine (D-003).
+- **Each candidate's own settings, fixed now.** Every setting is either fixed at one
+  value, or it is the candidate's one tuned setting, which takes exactly the four values
+  listed. Nothing else may be changed once any prototype has produced a number.
+
+| Candidate | Fixed | The tuned setting (four values) | Work count, chosen from |
+|---|---|---|---|
+| S | damping ratio 10; one solve and one relax pass per substep; warm start | contact frequency: 20, 30, 45, 60 Hz | substeps: 2, 3, 4, 6, 8 |
+| P | warm start; overlap removed by split impulse (a correction speed that never enters the real velocity), at most `PUSH_OUT_SPEED`; no substeps | share of the overlap beyond the slop removed per tick: 0.1, 0.2, 0.4, 0.8 | iterations: 4, 6, 8, 12, 16 |
+| X | one position pass per substep; velocity from the position change; friction and restitution in a velocity pass as in [XPBD bodies]; no warm start (the method has none) | contact compliance: 0, 1e-8, 1e-7, 1e-6 m/N | substeps: 2, 3, 4, 6, 8 |
+
+  Where the values come from. S: 30 Hz and ratio 10 are Box2D v3's defaults (VERIFIED);
+  the others bracket 30 Hz, and 60 Hz is a quarter of the 240 Hz substep rate (the limit
+  Box2D is said to apply: UNVERIFIED, from memory). P: 0.2 is the usual Baumgarte factor
+  (UNVERIFIED, from memory); the others are factors of two around it. X: 0 is the rigid
+  contact of [XPBD bodies] (UNVERIFIED: not re-opened for this); the others are my own
+  choice (at 1e-6 m/N a 200 N load sinks 0.2 mm). The lists are short on purpose: four
+  values each is the whole tuning budget, and it is the same for all three.
+- **Equal cost: an absolute budget.** The budget is **4 ms** for the solve stage
+  (`ARCHITECTURE.md` 5, stage 5) at the median on scene 9. [PROPOSED; own choice: half of
+  the 8 ms that BRIEF section 8 gives as the goal for a whole tick with 1,000 awake
+  bodies.] Each candidate runs with the **largest** work count of its list whose median is
+  inside the budget. The count is found once, with the candidate's second listed value,
+  and then frozen for every scene and every value. No candidate sets the budget, and
+  Soft Step can fail it like the others.
+- **One value for all scenes.** Each candidate is run with each of its four values on
+  every scene: 12 result sets, all reported. A candidate's **chosen value** is the one with
+  the lowest sum of ranks among its own four values on scenes 1 to 8 (ranked as below),
+  taken from the values that clear every hurdle; a tie goes to the value listed first.
+  There is no value per scene.
+- **Scenes and what is measured.** The first measure of scenes 1 to 8 is the ranked one,
+  and for every one of them **lower is better**. Anything after it is reported, not
+  ranked.
+
+| # | Scene | Ranked measure (lower is better); then what is only reported |
+|---|---|---|
+| 1 | 15-box stack (AT-09-01) | largest drift over 1,000 ticks; largest overlap |
+| 2 | pyramid, 20 boxes at the base (210) | ticks until every speed stays under 0.01 m/s for 60 ticks (cap 1,800) |
+| 3 | heavy box on a light one, 10:1 and 100:1 | largest overlap; settles or not |
+| 4 | chain of 10 links, last one 100 times heavier | joint separation after 2 s |
+| 5 | box on inclines (AT-08-03 ranges, 50 cases) | creep at rest in 5 s; error of sliding acceleration |
+| 6 | bounce (AT-08-06 ranges, 50 cases) | share of cases outside the tolerance |
+| 7 | ragdoll created inside a wall (AT-12-03, 50 poses) | top speed; time until joint error is under 5 mm |
+| 8 | KT-2 (n 10 and 20, K 1 and 6) | largest error with warm starting kept; the same with the cache cleared at each correction is reported, not ranked |
+| 9 | 1,000 awake bodies in a pile | not ranked: median and 99th percentile of the solve stage and of the whole step (the budget) |
+| 10 | every scene run twice | not ranked: bit-identical or not (a hurdle) |
+
+- **Hurdles.** A value that fails any one is out, and a candidate with no value left is
+  out, **Soft Step included**: no NaN and no body above 100 m/s in any scene; scene 1 drift
+  under 2 mm and overlap at most 10 mm; scene 5 creep under 1 mm and acceleration error
+  under 2%; scene 10 identical; scene 9 inside the budget at the smallest work count of
+  the list. (On paper, 8.3 puts Soft Step's scene-1 overlap at 19.4, 9.73, 5.44 and 3.93 mm
+  for its four frequencies: check script G. So its 20 Hz value should fail and its 30 Hz
+  value has 0.27 mm of room. That is arithmetic, not a result.)
+  Scene 5 checked again in fix run 2 (review 2, finding N1; unreviewed (fix run 2); check
+  script R, a model of Soft Step at 30 Hz and 4 substeps, 50 cases, no engine). The
+  sliding half of the hurdle: 11 of 27 slide cases outside 2% with the friction rule of
+  the fix run before, 0 of 27 with 9.1 as it is now. The resting half: 1 of 23 stay
+  cases slides away, with the old rule and with 9.1 alike. That is O-1 in
+  `docs/phases/phase-01/NOTES.md`, open. As the hurdle and 9.1 to 9.3 stand, the model
+  says Soft Step would fail it on that case.
+  Scene 5 checked again in fix run 3 (open point O-1; unreviewed (fix run 3); the same
+  model and the same 50 cases). Scene 5 is AT-08-03's scene, so it takes what AT-08-03
+  now states: each box starts `LINEAR_SLOP` deep, the first 0.5 s are settling, creep is
+  the larger of the move in the settling and the move in the 5 s after it, and the
+  acceleration is measured from 0.5 s to 2 s. **No hurdle value changed**: 1 mm and 2%.
+  With 9.3 as it reads now the same 1 of 23 stay cases still slides away (slope 47.9
+  degrees, `tan = 0.90 mu_s`, `mu_k = 0.85 mu_s`), and 0 of 27 slide cases are outside
+  2%. With option (b) of D-018, which is not adopted, 0 of 23. So the sentence above
+  stands: on this model Soft Step would fail scene 5's hurdle on that one case.
+  Scene 5 checked again in fix run 5 (review 3, finding M1; the user's decision D-022;
+  unreviewed (fix run 5); check script U, the same model and the same 50 cases). That
+  one case is the review's case [44]: with the rule of fix runs 2 to 4 it moves
+  15.479 mm in the settling and 4864.203 mm after it. The user had 9.1 rewritten with
+  option (b), which the lines above call "not adopted". With 9.1 as it is now: 0 of 23
+  stay cases and 0 of 27 slide cases are outside the hurdle, and case [44] moves
+  0.306 mm and 0.010 mm. **No hurdle value changed.** On this model Soft Step clears
+  scene 5's hurdle with these 50 cases. That is a model of 50 cases and not a result:
+  in the dense sweep of 9.1 a few of the tallest boxes near the end of the stay range
+  still fail at 60 Hz.
+  Scene 1 looked at in fix run 5 (the user's order for a resting stack case; unreviewed
+  (fix run 5); check script U, `stack_run`: cubes on four corner points per interface;
+  a model that this run wrote, no engine). **New open point O-5.** With Soft Step at
+  30 Hz and 4 substeps, 8 and 10 cubes of 0.5 m rest inside the hurdle's numbers (10
+  cubes: 0.11 mm of drift, 7.2 mm of overlap). 12 cubes creep 15 mm in the 1,000 ticks.
+  13 and 15 cubes fall over, with the friction rule of 9.1 as it is now and with the
+  one before it alike, so friction is not the cause. INFERENCE, from a statics estimate
+  that is apart from the model (`stack_stable` in the script): the contact points of an
+  interface are springs of the stiffness of 8.3, so the interface is a soft hinge, and
+  a stack of 0.5 m cubes buckles above 9, 12, 15 and 19 cubes at Soft Step's four
+  contact frequencies of 20, 30, 45 and 60 Hz. The sentence above that the 30 Hz value
+  "has 0.27 mm of room" is arithmetic for the depth alone. It did not ask whether the
+  stack stands. The 15 cubes were also run in the model at 45 and at 60 Hz: they do not
+  fall and stay under 10 mm deep, and they still move 5.8 mm and 20.4 mm in the
+  1,000 ticks, more than the hurdle's 2 mm. The estimate explains the falls and not
+  this movement. 20 Hz was not run. So in this model no value of Soft Step's list that
+  was run lets the 15 cubes clear scene 1's hurdle.
+  **Nothing was changed for it:** no hurdle, no list of values, no setting. The
+  prototypes of scene 1 will show it or not. It is the user's to decide whether
+  anything is done before them.
+- **Ranking** among the candidates left, each with its chosen value: on each of scenes 1
+  to 8 they are ranked on the ranked measure. Values are sorted from best to worst, and a
+  value shares the rank of the one before it when it is within 10% of the best value that
+  has that rank. The lowest sum of ranks wins.
+- **Tie rule.** If the two lowest sums are equal, the candidate with the lower solve-stage
+  median on scene 9 wins. If that is equal too: S, then P, then X, the order of
+  BRIEF 5.6.4. (The first text gave Soft Step the win whenever it was within 10% of the
+  best. That is removed: it let the favourite win while behind.)
+- **If Soft Step is out, or does not win:** the winner is recorded in DECISIONS.md and
+  sections 8.1 to 8.6 are rewritten for it before Phase 8 builds anything. No candidate is
+  the reference.
+- **If nothing clears the hurdles:** BLOCKED, with the numbers. No hurdle is moved, no
+  value is added to a list, and no budget is changed after a number has been seen.
+- **Reported:** every number for every candidate and every value, losers included, in
+  DECISIONS.md.
+- **What changes the leading choice** is therefore built in: another candidate having the
+  lowest sum of ranks, or Soft Step failing a hurdle with all four values.
+- Caution kept from BRIEF 5.6.4: [Solver2D]'s results are 2D. Its author says solver
+  algorithms are not substantially different in 3D (VERIFIED in Phase 0). These scenes are
+  the 3D check.
+- **What I could not fix by rule:** how well each prototype is written. A careless
+  prototype of P or X would lose for the wrong reason. The guard is that all three share
+  everything outside the solve stage and that every number is reported; it is not a
+  proof of fairness.
+
+## 9. Friction, restitution, materials
+
+**9.1 Coulomb friction with two tangents.** At each contact point there are two tangents
+`t1` and `t2 = n x t1` (9.2). The tangent impulse is one 2D vector `j_t = (j_1, j_2)`. Both
+parts are solved together and limited together (the lines from `if |j*| <= L` on were
+rewritten in fix run 5; unreviewed (fix run 5)):
+
+    K_t = [ t1.K t1   t1.K t2 ]        K = the 3x3 point matrix of 11.2 for this contact point
+          [ t1.K t2   t2.K t2 ]        v_t = (v.t1, v.t2), the relative velocity at the point
+
+    s  = v_t - target             the slip as the row reads it now: after the warm start and
+                                  after every impulse applied so far
+    j* = j_t - K_t^-1 s           one 2x2 solve: the impulse that would stop the slip
+    L  = mu j_n                   the limit (mu from 9.3; j_n as the normal row just left it)
+
+    if |j*| <= L:                 j_t <- j*          inside the limit: the point sticks
+    else:                         j_t <- the impulse of size L that opposes the slip it
+                                         leaves behind: Coulomb's law for this one point
+
+    The second line, written out. FRICTION_NEWTON_STEPS = 5. No test ends the steps early.
+
+        u = j* / |j*|             ell = L / |j*|          so 0 <= ell < 1
+        e = K_t u
+        c = (1 - ell) / (u . K_t^-1 u)                    step 1, from the fixed start c = 0
+        4 times:                                          steps 2 to 5
+            w = (ell K_t + c I)^-1 e
+            c = c + (|w| - 1) |w|^2 / (w . (ell K_t + c I)^-1 w)
+        w = (ell K_t + c I)^-1 e
+        j_t <- L w / |w|
+
+The solve pass and the relax pass of a substep (8.5) both use this rule.
+
+**Rewritten in fix run 5 (review 3, findings M1 and M2; the user's decision of
+2026-12-04, D-022; unreviewed (fix run 5)).** What stood here before, in short. The first
+fix run scaled the solved vector for every point over the limit, `j_t <- L j* / |j*|`.
+Review 2 showed that this is not Coulomb's law (N1): for a cube's bottom corner
+`K_t m = [[4, -1.5], [-1.5, 4]]`, the solved vector is 20.56 degrees off the slip, four
+corners give `0.936 mu N`, and AT-08-04 failed in 54 of 63 modelled runs. Fix runs 2 to
+4 had three branches: inside the limit `j*`; a sliding point `-L s / |s|`, against the
+slip; any other point over the limit `L j* / |j*|`. That passed AT-08-04. It also said
+that the third branch "is where branch 2 ends, not a second law". Review 3 showed that
+this sentence is false (M2) and that the rule fails judged stay cases of AT-08-03 (M1).
+Both were reproduced in check script R before anything was changed, on the rule as it
+stood (it is kept there under the name `run4`): 6 of 40 stay cases with `tan / mu_s`
+from 0.85 to 0.9 slide at 60 Hz and 6 of 40 at 120 Hz, at any `mu_k`; scene 5's case
+[44] moves 4.86 m; and for a box point the third branch is up to 11 degrees off the
+exact direction at `|j*|` under `2 L` and up to 38 degrees further over. The user then
+replaced both branches at the limit by the exact law for one point, solved with a fixed
+number of steps. That is option (b) of D-018, which fix runs 2 to 4 had modelled and not
+taken.
+
+- **Where the law comes from** (unreviewed (fix run 5))
+  (DERIVED). After an impulse `j` the slip that is left is
+  `s' = s + K_t (j - j_t) = K_t (j - j*)`. Coulomb's law at the limit asks for an impulse
+  of size `L` against that slip: `j = -L s' / |s'|`. Write `a = |s'| / L`. Then
+  `s' = -a j`, and so `(K_t + a I) j = K_t j*` with `a >= 0`. `|j|` falls steadily as `a`
+  rises, from `|j*|` at `a = 0` toward 0, so when `|j*| > L` exactly one `a` gives
+  `|j| = L`. That `a` is not zero, because the slip left is not zero. So `j` is along
+  `j*` only where `K_t` is a multiple of the identity (a sphere, or a point under the
+  centre of mass). For a box corner it is not. That is M2.
+- **How it is solved** (unreviewed (fix run 5))
+  (DERIVED; check script U). Divide by `|j*|`: with `u`, `ell` and
+  `e` as above and `c = a ell`, `j = L w(c)` where `w(c) = (ell K_t + c I)^-1 e`, and
+  the wanted `c` is the root of `|w(c)| = 1`. In `K_t`'s own axes, where it has the
+  eigenvalues `k_1, k_2 > 0` and `e` the parts `e_1, e_2`,
+  `1 / |w(c)| = (x_1^-2 + x_2^-2)^(-1/2)` with `x_i = (ell k_i + c) / |e_i|`. Each `x_i`
+  is a rising straight line in `c`, and `(x_1^-2 + x_2^-2)^(-1/2)` is rising and concave
+  in positive `x` (a power mean of order -2, up to a factor). So `1 / |w(c)|` is rising
+  and concave. Newton's method on `1 / |w(c)| = 1` therefore never passes the root when
+  it starts left of it: every tangent lies above the curve. `1 / |w(0)| = ell < 1`, so
+  `c = 0` is left of the root. Each step moves `c` up and toward the root, and never
+  past it. No bracket and no safeguard is needed. Step 1 has a closed form, because at
+  `c = 0` `w = u / ell` and the slope is `u . K_t^-1 u`; it is written out above so
+  that nothing divides by `ell` or by `L`. With 0 steps the result would be
+  `L j* / |j*|`, the third branch of fix runs 2 to 4. Where `K_t = k I`, step 1 is
+  already exact. Check script U, 44,000 random solves with 8 steps each, `K_t` up to a
+  condition number of 10,000: no step made the direction worse, no iterate passed the
+  root, `c` never fell. ("Never" is to rounding: the check counts a fall of more than
+  1e-9 of `c`. Review 4, finding m3, measured the largest fall on 4,000 box points as
+  5e-16 of the size of `ell K_t + c I`, and notes that a test relative to `c` alone
+  flags rounding where `c` is tiny: fix run 6; unreviewed (fix run 6).)
+  (At a condition number of 1,000,000 the root is reached to
+  rounding within the 8 steps and `c` then moves by rounding: in 361 of 4,000 samples it
+  falls by more than 1e-9 of itself, in double precision. `|w|` is never below 1 by
+  more than rounding.)
+- **What five steps leave** (unreviewed (fix run 5))
+  [check script U; double precision; the worst of 4,000 random
+  solves per row: any direction of `j*`, `|j*| / L` from 1.001 to 1e6]. The error is
+  the angle between the rule's impulse and the exact one, in degrees. Its size is `L`
+  in every row, to rounding, because the last line scales it. `kappa` is the condition
+  number of `K_t`, its larger eigenvalue over its smaller one.
+  **Every entry of the table is the largest value in N = 4,000 samples** (corrected in
+  fix run 6, review 4 finding m3; unreviewed (fix run 6)). It is a sample maximum. It
+  is not a bound, and no bound on the error after five steps is derived here. Up to
+  `kappa` 100 another sample gives nearly the same number. From `kappa` 1,000 up the
+  largest value moves with the sample; the lines under the table show by how much.
+
+  | `kappa` | 0 steps (branch 3 of fix run 4) | 1 | 2 | 3 | 4 | **5** | 6 | 8 |
+  |---|---|---|---|---|---|---|---|---|
+  | 1 | rounding | rounding | rounding | rounding | rounding | **rounding** | rounding | rounding |
+  | 1.5 | 11.5 | 0.103 | 2.0e-5 | 1.1e-12 | rounding | **rounding** | rounding | rounding |
+  | 2.2 | 22 | 0.698 | 1.9e-3 | 1.8e-8 | rounding | **rounding** | rounding | rounding |
+  | 4 | 36.9 | 3.17 | 6.9e-2 | 4.0e-5 | 1.5e-11 | **rounding** | rounding | rounding |
+  | 7 | 48.6 | 7 | 0.452 | 2.4e-3 | 8.2e-8 | **rounding** | rounding | rounding |
+  | 10 | 54.9 | 9.93 | 1.03 | 1.6e-2 | 4.0e-6 | **rounding** | rounding | rounding |
+  | 16 | 61.9 | 14 | 2.33 | 9.5e-2 | 1.8e-4 | **6.8e-10** | rounding | rounding |
+  | 30 | 69.3 | 19.3 | 4.94 | 0.46 | 5.8e-3 | **9.7e-7** | rounding | rounding |
+  | 100 | 78.6 | 27.3 | 11.2 | 2.99 | 0.312 | **4.0e-3** | 6.8e-7 | 1.8e-12 |
+  | 1,000 | 86.4 | 37.6 | 20.5 | 10.5 | 4.28 | **0.979** | 7.1e-2 | 3.1e-8 |
+  | 10,000 | 88.8 | 42.1 | 25.2 | 14.4 | 8.28 | **4.29** | 1.71 | 2.0e-2 |
+  | 1,000,000 | 89.6 | 42.9 | 27.1 | 17.2 | 10.5 | **5.89** | 2.69 | 0.618 |
+
+  "rounding" stands for an angle under 1e-12 degrees.
+
+  The column for five steps again, to show what a sample maximum is worth (fix run 6,
+  review 4 finding m3; unreviewed (fix run 6)) [check script U; the last row is copied
+  from review 4, which drew its own 4,000 samples with a 60-digit reference]:
+
+  | Five steps, degrees | `kappa` 16 | 30 | 100 | 1,000 | 10,000 | 1,000,000 |
+  |---|---|---|---|---|---|---|
+  | largest in the table's 4,000 samples | 6.8e-10 | 9.7e-7 | 4.0e-3 | 0.979 | 4.29 | 5.89 |
+  | largest in 20,000 samples (the table's and four more sets of 4,000) | 6.8e-10 | 1.1e-6 | 4.0e-3 | 1.09 | 4.29 | 7.22 |
+  | largest in review 4's 4,000 samples | 6.84e-10 | 1.08e-6 | 3.84e-3 | 1.04 | 4.04 | **7.50** |
+
+  At `kappa` 1,000,000 the five sets of 4,000 gave 5.89, 5.13, 7.22, 5.78 and 3.31
+  degrees. The largest error anyone has found there is review 4's 7.5 degrees.
+
+  The same operations in single precision [check script U, `friction_law_f32`: every
+  operation rounded to `f32`, the reference in double]. Every entry is the largest in
+  N = 1,500 samples for its row (fix run 6: said so; unreviewed (fix run 6)):
+
+  | `kappa` | 3 steps | 4 | **5** | 6 | 8 |
+  |---|---|---|---|---|---|
+  | 1 | 6.0e-6 | 7.0e-6 | **7.0e-6** | 6.0e-6 | 7.0e-6 |
+  | 2.2 | 1.2e-5 | 1.2e-5 | **1.2e-5** | 1.2e-5 | 1.2e-5 |
+  | 7 | 2.3e-3 | 2.9e-5 | **2.2e-5** | 2.9e-5 | 2.9e-5 |
+  | 16 | 9.1e-2 | 1.7e-4 | **6.5e-5** | 6.5e-5 | 6.5e-5 |
+  | 30 | 4.9e-1 | 5.8e-3 | **1.4e-4** | 1.2e-4 | 1.4e-4 |
+  | 100 | 2.8 | 3.0e-1 | **4.0e-3** | 4.7e-4 | 4.3e-4 |
+  | 1,000 | 1.0e1 | 4.0 | **1.0** | 9.3e-2 | 1.0e-2 |
+
+- **Why five is enough, and where it is not exact.** (unreviewed (fix run 5))
+  - *Every box, for a contact point on or inside the box.* For a uniform box and a
+    contact point `r` on its surface or inside it (`|r_i| <= h_i` in the box's axes),
+    `e . K e = 1/m + sum_i (r x e)_i^2 / I_i` for a unit vector `e`. With half
+    extents `(h_x, h_y, h_z)`: `(r x e)_x^2 <= (h_y^2 + h_z^2)(e_y^2 + e_z^2)` and
+    `I_x = m (h_y^2 + h_z^2) / 3`, so the x term is at most `(3/m)(e_y^2 + e_z^2)`, and
+    the three terms together at most `6/m`. So `1/m <= e . K e <= 7/m` in every direction,
+    and `K_t`, a 2x2 cut of `K`, has `kappa <= 7` (DERIVED). For two boxes `K` is the
+    sum of two such matrices and the bound is the same. The sample agrees: the largest
+    `kappa` of 20,000 random box corners is 6.994. At `kappa` 7 five steps leave
+    1e-13 degrees in double precision. In single precision four steps already reach
+    the rounding of `f32` itself, so the fifth is a spare.
+    **Corrected in fix run 6 (review 4, finding m2; unreviewed (fix run 6)).** This
+    bullet read "Every box" and "a contact point `r` on its surface", with no word on
+    points outside. The first step of the derivation needs `|r_i| <= h_i`: the point on
+    or inside the box. A contact point's anchor need not be there. 6.5 keeps clipped
+    points up to the pair margin above the reference face, so the anchor on the other
+    box can lie up to `SPECULATIVE_MARGIN` (20 mm) outside it. **Outside, `kappa` is
+    not bounded by 7.** Measured [check script U; 3,000 boxes per entry; the largest
+    condition number of the 3x3 `K`, which no `K_t` of it can pass]: with a corner
+    moved 20 mm out of a face, about 41 on boxes with sides of 1 to 5 cm (41.09; review
+    4's own sample: 41.55), 10.9 on sides of 4 to 20 cm, 7.4 on sides of 20 cm to 1 m;
+    with 2 mm out, 8.2 on the smallest boxes. With the face's own normal `K_t` reaches
+    9.0 there. **Nothing physical changes:** at `kappa` 41.55 five steps leave at most
+    2.0e-5 degrees (the largest in 20,000 samples; review 4: 1.7e-5 in 4,000), so the
+    friction direction changes by under 1e-4 degrees there. And a point that is still
+    apart usually carries `j_n = 0`, so its limit `L` is 0 and it has no friction
+    (INFERENCE, review 4's).
+  - *The other single bodies sampled:* 15.97 at a vertex of 8,000 random tetrahedra
+    and 5.82 on 20,000 random capsules (uniform density, any normal). Up to `kappa`
+    16 five steps leave 7e-10 degrees in double and are at the rounding of `f32`.
+  - *Up to `kappa` 30* five steps are at the rounding of `f32` (0.00014 degrees; eight
+    steps give 0.00014). A sixth step would cost a fifth more and change nothing that
+    `f32` can hold.
+  - *Beyond that* the rule is not exact. The largest error found in the table's 4,000
+    samples per row: 0.004 degrees at `kappa` 100, 0.98 at 1,000, 4.3 at 10,000, 5.9 at
+    1,000,000. (Fix run 6, review 4 finding m3; unreviewed (fix run 6): this read "this
+    is the error that is left". These are sample maxima and not bounds. In 20,000
+    samples the largest are 0.004, 1.09, 4.3 and 7.2 degrees, and review 4's own sample
+    has 7.5 degrees at 1,000,000.) Such a `K_t` needs a compound body or an inertia
+    given by hand: a long
+    lever on a small inertia. Even there the impulse has size `L` exactly, and its
+    direction is closer to the exact one than the third branch of fix run 4 was, in
+    every sample (with 0 steps the same rows are off by 78.6, 86.4, 88.8 and 89.6
+    degrees). It is a known limit. The two tests that judge the direction of friction
+    at the limit, AT-08-03 and AT-08-04, use boxes. Tests with other shapes (AT-08-08
+    has bodies of all shapes) were not checked for their `kappa`.
+  - *Fewer steps.* Four leave 0.0002 degrees at `kappa` 16 and 0.006 at 30, and
+    are enough for boxes. Three leave 0.002 degrees at a box's `kappa` 7. I propose
+    five. The user ordered a fixed count and its reason (D-022); the count itself is my
+    choice and is in D-018 as proposed.
+- **Deterministic, and free of the tangent basis.** (unreviewed (fix run 5))
+  There is one comparison
+  (`|j*|^2 <= L^2`) and then the same operations for every point: additions,
+  multiplications, 12 divisions and 6 square roots, all correctly rounded in IEEE
+  arithmetic. No trigonometric function, no loop that ends on the data, no starting
+  value taken from an earlier tick. `u`, `e`, `w` are vectors and `ell`, `c`,
+  `u . K_t^-1 u`, `|w|`, `w . (ell K_t + c I)^-1 w` are numbers that do not depend on
+  which tangent pair is used. Check script E: 3,000 random points with the limit
+  active, 870 inside it and 2,130 over it, in the basis of 9.2 and in that basis turned
+  by 15 to 75 degrees: the same world vector to 6e-15.
+- **No division by a small number.** (unreviewed (fix run 5))
+  On this branch `|j*| > L >= 0`, so `1 / |j*|` is
+  defined. `u . K_t^-1 u > 0` because `K_t` is positive definite. After step 1 `c > 0`
+  (or `c = 0` when `ell` rounds to 1, and then `ell K_t` alone is positive definite),
+  so `ell K_t + c I` is positive definite, its determinant is positive and
+  `w . (ell K_t + c I)^-1 w > 0`. `|w| >= 1` up to rounding. With `L = 0`: `ell = 0`,
+  the steps run on `c I`, and the last line gives the zero vector. Nothing divides by
+  `L`. The determinants are of the size of `det K_t`, which the 2x2 inverse of the
+  prepare step already needs. Check script U, in double precision: with `L = 0` the
+  result is exactly the zero vector for `|j*|` from 1e-150 to 1e150 and `K_t` over 12
+  decades (18 combinations); with `L` from 1e-300 to 1e100 below such a `|j*|` the
+  result is finite and has the size `L` to 2e-16 (63 combinations). In the
+  single-precision model, over the ranges of the table, no result is infinite or NaN
+  and the size is `L` to 2e-7.
+- **Known limit: the two ends of the number range** (unreviewed (fix run 5))
+  [check script U pins both]. The
+  comparison is made on squares. (1) Where `|j*|^2` rounds to zero, the first line
+  holds whatever `L` is, and the rule returns `j*` itself. That is an impulse below
+  2.6e-23 in single precision (1.5e-162 in double). It is over the limit only if `L`
+  is smaller still, for example `L = 0`. An exact zero `j*` gives an exact zero. (2)
+  Where `|j*|^2` overflows, above 1.8e19 in single precision (1.3e154 in double),
+  `1 / |j*|` is zero and the result is not finite. INFERENCE: a tangent impulse of
+  1.8e19 is twelve decades above a body of 10,000 kg at 1,000 m/s, and a non-finite
+  value ends the step with `NonFinite` (`ARCHITECTURE.md` 5, stage 8). Neither end
+  was changed: a guard for either would be a second rule. The model of the rule of
+  fix runs 2 to 4 compared squares too and had end (1); at end (2) its third branch
+  gave a zero impulse where this rule gives a non-finite one.
+- **No new constant but the step count, and no new state.** (unreviewed (fix run 5))
+  The rule no longer asks
+  whether a point "slides", so 9.1 no longer reads `STATIC_FRICTION_SPEED` or the
+  sorting of 9.3. 9.3 still chooses `mu`. `FRICTION_NEWTON_STEPS` is in the table of
+  section 1. Nothing is added to the snapshot or the hash: the rule has no memory
+  beyond the stored impulse of 9.2. The solver keeps `K_t` beside `K_t^-1` for the
+  tick (three more numbers per point of working memory).
+- **The two old branches are its two ends** (unreviewed (fix run 5))
+  (DERIVED from `(K_t + a I) j = K_t j*`;
+  check scripts E and U). Far over the limit `a` is large and `j` goes to
+  `-L s' / |s'|` with `s'` close to `s`: against the slip. A cube sliding at 1,000 m/s
+  gets `mu N` along its motion to 2e-10 (check script E). Just over the limit `a` is
+  small and `j` is close to `j*`. Between the two the old rule had to pick a branch;
+  this one does not. The "known limit of branch 2" that stood here (a point a few times
+  over the limit with an uneven `K_t` did not close on the exact direction when the
+  row was applied again and again) is gone with the branch: the rule returns the exact
+  impulse for the point in one application, to the table above.
+- **What it costs** (unreviewed (fix run 5))
+  [counted by check script U, which runs the rule on numbers that count their
+  operations; the count is the same for every input; nothing is timed, there is no
+  engine]. Every point, as before: the 2x2 solve and the test, 12 operations. A point
+  over the limit, in addition, per pass: 96 multiplications, 52 additions and
+  subtractions, 12 divisions and 6 square roots, 166 operations. Fix run 4's rule used
+  under a dozen there. With the defaults of 8.6 a point is solved 8 times per tick (one
+  solve pass and one relax pass in each of 4 substeps): 1,328 operations per tick for a
+  point that stays at the limit, 96 of them divisions and 48 square roots.
+  INFERENCE, not measured: on a current desktop core that is 0.1 to 0.2 microseconds
+  per pass, about 1 microsecond per tick per point at the limit, 4 for a box sliding
+  on four points. 1,000 such boxes would be about 4 ms per tick, which is the whole
+  solve budget of 8.7's scene 9. A pile at rest has few points at the limit: in the
+  modelled stacks that rest, fewer than 1 solve in 1,000 (check script U). Phase 8
+  must measure it (G8.1). If it is too much, the options are fewer steps for bodies
+  whose `kappa` is known to be small (four are enough for boxes), and doing the steps
+  in `K_t`'s own axes, which removes most of the multiplications. Neither is written
+  out or checked here.
+- **What the models show** (unreviewed (fix run 5))
+  [check script U: one box on four corner points, the rows of
+  8.4 in the order of 8.5, 60 Hz and 4 substeps unless a rate is named; double
+  precision; no engine]. AT-08-04, the 63 runs of review 2: 0 fail, largest distance
+  error 0.44 of the tolerance, largest drift 0.095 of its limit (0.29 with fix run
+  4's rule); 456,811 solves ended at the limit, the largest `kappa` among them was
+  4.37, and the five steps were within 6e-14 degrees of a bisection. AT-08-03, 80
+  random cases: 0 of 43 stay cases move 1 mm or more (at most 0.43 mm in the settling,
+  0.014 mm after it), 0 of 37 slide cases outside 2% (largest error 0.0003%). Scene 5
+  of 8.7: both halves of the hurdle are cleared; its case [44] moves 0.306 mm in the
+  settling and 0.010 mm after it. The review's 40 cases in the band: 0 fail at 60 Hz
+  and 0 at 120 Hz. AT-08-01's sphere: unchanged, since `K_t` is a multiple of the
+  identity there (check script R).
+  (Fix run 6, review 4 finding m1; unreviewed (fix run 6). The numbers of this bullet
+  were counted with a box corner's depth read with the rotation of the tick start.
+  8.4 says "from the current poses", and check script U now reads it so. Nothing in
+  this bullet turns: AT-08-04, 0 of 63 fail, largest distance error 0.43 of the
+  tolerance, largest drift 0.125 of its limit; AT-08-03, 0 of 43 stay cases move 1 mm
+  or more (at most 0.43 mm in the settling, 0.016 mm after it), 0 of 37 slide cases
+  outside 2%; scene 5 cleared, its case [44] at 0.306 mm and 0.010 mm; the review's
+  40 cases, 0 fail at 60 Hz and 0 at 120 Hz.)
+- **Not solved by this rule: O-1** (rewritten in fix run 5; unreviewed (fix run 5)).
+  The user ordered a dense sweep of AT-08-03's stay range and set the condition that
+  it show 0 failures. It does not. 950 stay cases, each at 60 Hz and at 120 Hz [check
+  script U]: at 120 Hz 0 of 950 fail. At 60 Hz 11 of 950 fail: 0 of 350 random cases
+  over the whole range and over the band `tan / mu_s` 0.85 to 0.9; 1 of 100 on the
+  face `tan = 0.9 mu_s`; 2 of 40 on the face where the box is as tall as the test
+  allows; 0 of 220 on the other face, on the three edges and with the tallest box
+  below the band; and 8 of 240 at the corner, where fix run 4's rule failed 33. Six of
+  the 11 slide away for good; the other five move 1.0 to 1.2 mm in the settling and
+  then hold. All 11 are boxes within 6% of the tallest the test allows, on slopes under
+  19 degrees, with `tan / mu_s` above 0.86. The numbers and what is left of the cause are in 9.3. By
+  the user's order (D-022, point 3) nothing was taken from the PROVISIONAL table,
+  nothing was added to it and no range was changed. O-1 stays open.
+  **Counted again in fix run 6 (review 4, finding m1; the user's decision of
+  2026-12-04, D-023, point 2; unreviewed (fix run 6)).** The model behind the count
+  above read the depth of a box corner with the rotation the box had at the start of
+  the tick. 8.4 says: "each substep the separation is recomputed from the current
+  poses". The model now does that [check script U, `READ_84`]. The same 950 cases:
+  **at 120 Hz 0 of 950 fail; at 60 Hz 5 of 950 fail**: 1 of 100 on the face
+  `tan = 0.9 mu_s`, 1 of 40 on the face of the tallest boxes, 3 of 240 at the corner,
+  0 of 570 in the other rows. Two of the 5 slide away; three move 1.0 to 1.2 mm in the
+  settling and then hold. The count is sensitive to how the first ticks are read: the
+  older reading still gives 11, and the two mixed readings (the row inside the slop
+  band read the other way) give 5 and 1. The user made the failing group PROVISIONAL
+  at 60 Hz ticks, to be settled in Phase 8: height within 6% of the tallest AT-08-03
+  allows, slope under 19 degrees, `tan / mu_s` above 0.86 (`ACCEPTANCE.md` section 1
+  and AT-08-03). No rule of this section was changed for it.
+
+`K_t` is symmetric and positive definite for any body with mass, so the 2x2 inverse is the
+closed formula with `det = K_11 K_22 - K_12^2 > 0`. It is computed once per point in the
+prepare step. From fix run 5 on `K_t` itself is kept beside it for the tick, because the
+rule at the limit uses both (unreviewed (fix run 5)).
+
+**Changed in the fix run (review finding R19; unreviewed; decision D-018, not approved).**
+The first text solved the two tangents one after the other, each with its own `1 / k_t`,
+and then said the physics does not depend on the basis. It did: `t1.K t2` is not zero for
+a point away from the centre, so the result of two single rows depends on which two
+directions they are. Check script E, 1,000 random contact points of a box, the basis of
+9.2 against the same basis turned by 15 to 75 degrees, no clamp: after one pass the
+impulse changes by 18.7% in the median case and by several times its size in the worst
+(thin boxes, long arms); after 16 passes the worst case still differs by 14.8%. The 2x2
+solve gives the same vector in every basis, to 7e-15. The option that was not taken is in
+D-018: keep the two rows and only withdraw the sentence.
+
+DERIVED (check script E): clamping each tangent on its own gives up to 1.414 times the
+force and stops a box 29% short at 45 degrees. BRIEF 5.6.4 and CLAUDE.md rule 4 require
+the cone. (Fix run 2, unreviewed (fix run 2): script E now computes the force of each of
+the three rules for a cube at 0, 30 and 45 degrees. The fix run before printed the line
+"cone clamp (specified): 1.000 / 1.000 / 1.000" as a fixed string. Fix run 5, unreviewed
+(fix run 5): it computes five rules now, the rule of this section, the same law by
+bisection, the rule of fix runs 2 to 4, the first rule and the per-axis clamp.)
+
+**9.2 Tangent basis.** If `|n.x| >= 0.57735`: `t1 = normalize(n.y, -n.x, 0)`, else
+`t1 = normalize(0, n.z, -n.y)`; `t2 = n x t1`. Orthonormal for 100,000 random normals to
+4e-16 (check script L).
+**What is stored for the warm start** (changed in the fix run, review finding R19;
+unreviewed): the world vector `J_t = j_1 t1 + j_2 t2`, three numbers per point, not the
+pair `(j_1, j_2)`. At the next tick it is projected on that tick's tangents:
+`j_1 = J_t . t1`, `j_2 = J_t . t2`. The first text stored the pair. When a normal moves
+across `|n.x| = 0.57735` the basis jumps, and the same two numbers then push in another
+direction: in check script E, for two normals 0.00014 degrees apart, by up to 179
+degrees. The projected world vector turns no more than the normal did.
+**The warm start and the limit** (fix run 2, review 2 finding N1; unreviewed (fix run 2)).
+`J_t` is the accumulated tangent impulse as the last relax pass of the tick left it. At
+each substep it is applied as stored (projected, not scaled and not limited again). The
+first friction row of the substep then applies 9.1 with the slip it reads after that
+warm start and with the new `j_n`. The stored impulse enters the rule in one place only,
+`j* = j_t - K_t^-1 s`, the whole impulse that would hold the point. A stored impulse
+larger than the new limit is brought to the limit by the same rule. There is no separate
+rule for it. (Reworded in fix run 5; unreviewed (fix run 5). Until then this paragraph
+explained why "against the slip the row reads" agreed with "against the slip that
+remains" for a sliding point. The rule of 9.1 now uses the slip that remains itself, for
+every point over the limit.)
+With the 2x2 solve, the limit rule of 9.1 and the stored world vector, the result does
+not depend on which basis is picked (check script E, with the limit active; see 9.1).
+What still depends on an order is the order of the points (8.5), as for every row.
+
+**9.3 Static and kinetic.** `mu_k <= mu_s` is enforced at creation. Every point is sorted
+once per tick, at the start of the tick, from its tangential slip speed there and from
+one stored flag (the rule as fix run 3 wrote it; unreviewed (fix run 3)):
+
+    above   = slip speed at this tick start > STATIC_FRICTION_SPEED
+    kinetic = above AND (slipped OR the point is new in this tick)
+    slipped <- above                  stored with the point, for the next tick
+
+A kinetic point uses `mu_k` for this tick, every other point `mu_s`. The slip speed is
+read once per tick from state, so the choice is deterministic. From fix run 5 on the
+sorting does this and nothing else: 9.1 no longer asks whether a point slides
+(unreviewed (fix run 5); from fix run 2 to fix run 4 the same sorting was also the first
+half of "the point slides" in 9.1).
+
+**Changed in fix run 3 (open point O-1; the user's decision of 2026-12-03, D-020;
+unreviewed (fix run 3)).** Until fix run 3 a point was kinetic whenever its slip at this
+tick start was above the speed, and this section said "it is computed again each tick and
+is not stored". So one tick above the speed made a point kinetic. A box placed at rest on
+an incline has nothing stored in its first tick, a corner can end that tick slipping
+faster than `STATIC_FRICTION_SPEED` (up to 17.3 mm/s in check script R), the next tick
+sorted it as kinetic, and with `mu_k < tan(theta)` nothing could stop the box. Now a point
+that was at or below the speed at the last tick start is not kinetic in this tick,
+whatever its slip. In words: a point becomes kinetic at the second tick start in a row
+that finds it above the speed, and it is static again at the first tick start that finds
+it at or below.
+
+- **The flag is state** (fix run 3; unreviewed (fix run 3)). `slipped` is one bit per
+  manifold point. It is kept in the manifold with the point's impulses, copied with them
+  from last tick's point with the same key and feature ID (`ARCHITECTURE.md` 5, stage
+  2), carried over with the manifold of a sleeping pair (12), and it is in both snapshot
+  kinds and in the state hash (`NETCODE.md` 3, row 9). Without that, a world restored
+  between the two ticks would sort a point differently from the run the snapshot was
+  taken from.
+- **A new point** (fix run 3; unreviewed (fix run 3); no point with the same key and
+  feature ID in last tick's manifold) has no flag to read. It is sorted by its slip
+  alone: `kinetic = above`. A body that arrives sliding is kinetic from its first tick,
+  as before. The boxes of AT-08-04 and the sphere of AT-08-01 start that way, and the
+  model gives them the numbers it gave before the change (AT-08-04: 63 of 63 runs inside
+  the limits, largest error 0.44 of the tolerance and largest drift 0.29 of its limit,
+  both as before).
+- **What it costs a slide that starts from rest** (fix run 3; unreviewed (fix run 3)):
+  its points use `mu_s` for one tick more than before, so the body is slower by at most
+  `(mu_s - mu_k) g cos(theta) h_tick` from then on (DERIVED: one tick with the larger
+  coefficient; 0.07 m/s at 60 Hz for `mu_s - mu_k = 0.45` on flat ground). The slide
+  cases of AT-08-03 measure the acceleration after the settling and are not changed by
+  it: 0 of 37 outside 2% in the model, largest error 0.0003%, before and after.
+  **The other half of the cost, which this bullet left out (review 3, finding m2; fix
+  run 5; unreviewed (fix run 5)).** From fix run 3 to fix run 4, in the ticks before a
+  point became kinetic it was "over the limit and not sliding", so it ran on the third
+  branch of 9.1 as it then was, and its impulse was not against its slip either: up to
+  22 degrees off for a cube's corner and up to 48.6 for the most uneven box (M2; the
+  0-steps column of the table in 9.1). The text gave the speed and not the direction.
+  With 9.1 as it is now there is no such branch. In those ticks the point gets the
+  exact impulse of size `mu_s j_n`. So the two-tick rule now costs the larger
+  coefficient for one tick, and nothing in the direction. The 0 of 37 holds with the
+  new rule too (check script U).
+- **Why two tick starts and not more** (fix run 3; unreviewed (fix run 3)). Two needs one
+  bit and no new number. Waiting for three, four or ten in a row needs a counter and a
+  number, and does not close O-1 either (below).
+- **What this change settles, and what it does not** [check script R: one box on four
+  corner points, the rows of 8.4 in the order of 8.5; no engine]. At the corner of
+  AT-08-03's stay range (`tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s`, base over height
+  `1.5 tan(theta)`), 60 boxes at 60 Hz: 16 slid away before fix run 3. With this section
+  and AT-08-03 as they read now, 10 fail the test and all 10 slide away for good. On four
+  sets of 60 boxes: 33 of 240 at 60 Hz (32 slide away) and 8 of 240 at 120 Hz (6). With
+  three, four and ten tick starts in a row: 8 of 60 fail each time (7, 4 and 3 of them
+  still moving after the settling). **With no point ever sorted kinetic, 8 of 60 fail and
+  3 slide away for good, the farthest 1.94 m in 5 s.** Those boxes slide on `mu_s`: their
+  points are over the limit and not sliding, which is branch 3 of 9.1. So no sorting rule
+  reaches 0 while 9.1 is as it is, and fix run 2's sentence that the cause is in this
+  section alone was wrong. Why branch 3 does not hold them was not found in this run.
+  With option (b) of D-018 in place of branches 2 and 3, which is **not adopted**: 1 of
+  60 fails (it moves 1.009 mm in the settling and then holds) and none slides away; on
+  the four sets 8 of 240 fail at 60 Hz (5 slide away) and 0 of 240 at 120 Hz. In the
+  middle of the range nothing changed: 0 of 43 random stay cases fail, before and after.
+  O-1 stays open: `docs/phases/phase-01/NOTES.md`.
+- **The same after fix run 5** (unreviewed (fix run 5); check script U; the bullet above
+  is fix run 3's and describes 9.1 as it was then). Review 3 found why branch 3 did not
+  hold those boxes: it is not the exact law for a box corner (M2). And "in the middle of
+  the range nothing changed" rested on 43 cases of which one had `tan / mu_s` above
+  0.85; in that band 6 of 40 failed (M1). With 9.1 as it is now, on the user's decision
+  D-022: the review's 40 all hold; scene 5 is cleared; in a dense sweep of 950 stay
+  cases 0 fail at 120 Hz and 11 at 60 Hz. At the corner: 8 of 240 at 60 Hz, 5 of them
+  sliding away, where it was 33 and 32. **With no point ever sorted kinetic, 6 of 240
+  corner boxes fail and none slides away:** they move 1.0 to 1.6 mm in the settling and
+  then hold. With three tick starts in a row in place of two (not in this section): 6
+  fail as well, none sliding away. So with the new 9.1 the direction at the limit is no
+  longer a cause. Two things are left. (1) The first ticks: a box as tall as AT-08-03
+  allows, on a shallow slope with `tan / mu_s` above 0.86, moves its centre of mass by
+  a little over 1 mm while its soft contact settles at 60 Hz (at 120 Hz at most
+  0.6 mm). (2) This section's sorting: in that settling a corner can be above the speed
+  at two tick starts in a row, becomes kinetic, and with `mu_k < tan(theta)` the box
+  then slides away (5 of 240 at the corner, 1 of 40 on the face of the tallest boxes).
+  Neither was changed. O-1 stays open and is the user's to decide.
+- **The same after fix run 6** (review 4, finding m1; the user's decision D-023, point
+  2; unreviewed (fix run 6); check script U). The counts of the bullet above came from
+  a model that read a corner's depth with the rotation of the tick start. With the
+  depth read as 8.4 writes it, from the current poses: 5 of 950 fail at 60 Hz and 0 at
+  120 Hz; at the corner 3 of 240 at 60 Hz, 2 of them sliding away. The two things that
+  are left are the same two, and both are smaller: three boxes only settle a little
+  over 1 mm and hold, and two become kinetic and slide away (both at the corner).
+  This section's sorting was not changed. The user made the failing group PROVISIONAL
+  at 60 Hz ticks (9.1, the last bullet; `ACCEPTANCE.md` AT-08-03).
+
+**9.4 Combining two materials.** Friction and restitution each have a combine mode per
+material: Average, Minimum, Multiply, Maximum. The pair uses the mode with the higher
+priority: Maximum over Multiply over Minimum over Average. This is Unity's rule (VERIFIED,
+Unity manual "combine", opened 2026-12-02), chosen so Unity users get what they expect.
+Default mode: Average for friction, Maximum for restitution [PROPOSED].
+
+**9.5 Rolling and spinning resistance [default off].** Rolling: a torque opposing the
+relative angular velocity in the contact plane, limited to `mu_r r j_n` per step (`r` =
+the contact's radius of curvature; Box2D has the same idea, VERIFIED in Phase 0). A solid
+sphere then slows at `a = 5 mu_r g / 7` and stops after `7 v0^2 / (10 mu_r g)`, and needs
+static friction of at least `5 mu_r / 7` (DERIVED, check script E). Spinning: a torque
+about the normal limited to `mu_s rho j_n` with `rho` a contact patch radius set per
+material. BC-30 notes that neither traces to a problem ID; they are in BRIEF 5.2.
+
+**9.6 Restitution.** After the substeps, for each point whose approach speed at the start
+of the tick was above `RESTITUTION_SPEED` and whose impulse was positive: set the target
+normal speed to `-e` times that approach speed and solve once more. Using the speed from
+before the solve is what makes a bounce independent of solver softness.
+The approach speed is read once per tick, so the tolerance of a bounce is written with
+the **tick** `h_tick`, not with the substep (fix run, review finding R6; unreviewed).
+A 1D model of the rule with 1, 2, 4 and 8 substeps stays within
+`e^2 (1.5 g h_tick sqrt(2 g H) + (g h_tick)^2)` of `e^2 g H` in 4,000 runs (check script
+F; the largest ratio is 0.989, so the factor 1.5 has almost no slack). The first text
+wrote this with the substep, and with 4 substeps the same model was outside it in 732 of
+971 runs. The tolerance is up to 16% of the rebound energy for a 0.5 m drop at 60 Hz and
+0.9% for 10 m at 240 Hz. For the same reason an impact event's approach speed is up to
+`1.5 g h_tick` below `sqrt(2 g H)` (13.2; check script F).
+
+**The approach speed can also be ABOVE `sqrt(2 g H)`** (fix run 2, review 2 finding N2;
+unreviewed (fix run 2)). The model of the fix run had a contact row in every tick. The
+engine of section 10 does not: a row exists only when the tick starts with the gap inside
+`SPECULATIVE_MARGIN`, and a ball that starts a tick farther away is stopped by the sweep,
+2.5 to 5 mm above the ground, and **keeps its end-of-tick velocity** (10.4). The next
+tick reads that velocity as the approach speed. DERIVED from the step scheme (`h` the
+substep, `n_sub` substeps per tick):
+
+    after every substep of a free fall from rest:   (v + g h/2)^2 = 2 g (H - gap) + (g h/2)^2
+    a swept tick starts with gap > SPECULATIVE_MARGIN, so its start speed is below
+        sqrt(2 g (H - SPECULATIVE_MARGIN) + (g h/2)^2) - g h/2   <   sqrt(2 g H) - g h/2
+        (the second step needs SPECULATIVE_MARGIN >= g h^2 / 8: 1.4 mm at 30 Hz with one substep)
+    the ball keeps its END speed, which is g h_tick more:
+        approach speed  <  sqrt(2 g H) + (1 - 1/(2 n_sub)) g h_tick
+
+That is `0.875 g h_tick` with 4 substeps: 0.14 m/s at 60 Hz. A landing tick that starts
+with a row starts below `sqrt(2 g H)`, as before. Check script F, with the margin and the
+sweep in the model: above `sqrt(2 g H)` in 2,896 of 4,000 drops at 60 Hz (the review's
+count; highest +0.787 `g h_tick`); above the derived bound in 0 of 12,000 (1, 2, 4 and 8
+substeps; 60, 120, 240 Hz); highest 0.785 of the 0.875 with 4 substeps; never more than
+`1.5 g h_tick` below. AT-13-07 has this bound now. It is derived, not fitted.
+- The bounce of such a ball starts from a speed that is too high, not too low. Its energy
+  error stays inside the tolerance above: largest ratio 0.969 in 11,498 runs.
+- The impulse of the landing tick is off `m (1 + e) sqrt(2 g H)` by up to
+  `2.65 m g h_tick` with the sweep. The fix run wrote "within `2 m g h_tick`" here, from
+  the model without the sweep (1.94). That sentence is withdrawn. AT-13-07's tolerance is
+  2% + `2 m g h_tick`, and the model stays inside it (0.72 of it).
+- **The option that was not taken** (the user's preference, D-019): report "the closing
+  speed at the moment of the hit". Read inside the landing tick it is worse (above
+  `sqrt(2 g H)` in 3,880 of 4,000, by up to `1.04 g h_tick`), because the kept velocity is
+  already in the ball. Read on the stepped path at the moment the sweep first holds the
+  ball it is right: 0 of 4,000 above, at most `0.30 g h_tick` below. That needs each
+  body's velocity after every substep and a value kept from the sweep to the next tick:
+  new state in the snapshot and the hash, and a rule for spinning bodies and moving
+  kinematic shapes. It is a design change, so it waits for the user (NOTES.md, question
+  3).
+
+**9.7 Two bodies head-on** (DERIVED, check script F, 1,000 random cases to 3e-14):
+
+    v1 = (m1 u1 + m2 u2 - m2 e (u1 - u2)) / (m1 + m2)
+    v2 = (m1 u1 + m2 u2 + m1 e (u1 - u2)) / (m1 + m2)
+    energy lost = 1/2 (m1 m2 / (m1 + m2)) (1 - e^2) (u1 - u2)^2
+
+**9.8 Other oracles used by the tests** (all DERIVED, check script E): sliding sphere
+`v = 5 v0 / 7` at `t = 2 v0 / (7 mu g)` after `d = 12 v0^2 / (49 mu g)`; rolling incline
+`a = 5 g sin / 7` when `mu_s >= 2 tan / 7`, else `a = g (sin - mu_k cos)` with angular
+acceleration `5 mu_k g cos / (2 r)`; a box of base `b` and height `c` stays flat while
+`tan(theta) < b / c` at rest and `mu_k < b / c` while sliding (the normal force acts
+`c tan(theta) / 2`, or `mu_k c / 2`, from the centre). Past that it turns over its lower
+edge, without slipping if friction is high, by the **pivot equation**
+
+    phi'' = (3 g / (2 sqrt(b^2 + c^2))) sin(theta - atan(b / c) + phi)
+
+(Fix run, review finding R15: the script only printed the tipping rule. It now tests the
+rule with the box as 1,600 point masses, 0 of 400 cases wrong, and integrates the pivot
+equation. A tall box tips slowly: at 5 degrees with a 2 m base it is 28.6 m tall and
+reaches 0.025 rad/s in 2 s.)
+
+## 10. Continuous collision
+
+**Changed in the fix run (review findings R3 and R4; unreviewed).** The first text swept a
+body only when it moved more than half its smallest half-extent in a tick, had no rule for
+a body that starts a tick in contact, read boxes that were a tick old, and had no
+mechanism for a moving kinematic body. Check script J reproduces each fault and tests the
+rules below against a plane. The rules are [PROPOSED] and recorded as D-017. Where they
+are my own design, that is said.
+
+**10.1 Speculative contacts.** A contact row exists for any point closer than the **pair
+margin**. While apart it only limits the approach (8.4). Cheap, and it handles rotation,
+but it cannot stop a body that gains more speed inside the tick than the margin covers
+([PhysX CCD], VERIFIED in Phase 0). So there is a second stage.
+
+The pair margin is `SPECULATIVE_MARGIN`, with one addition. When one body of the pair is a
+moving kinematic body, its travel in this tick is added:
+
+    reach_K = h_tick (|v_K| + |w_K| r_max,K)        pair margin = SPECULATIVE_MARGIN + reach_K
+
+Reason: a kinematic body moves as the host says, and nothing can put it back. The only way
+to keep it out of a slower body is to let the solver move that body out of the way inside
+the tick, and that needs a row before they touch. Its velocity holds for the whole tick,
+so `reach_K` is exact. Check script J (one dimension, the row of 8.4 in the order of 8.5,
+3,000 cases at 1 to 20 m/s): with the 20 mm margin alone the plate ends a tick up to
+301 mm inside the body, and beyond the centre of the small ones; with `reach_K` the overlap
+is 0.00 mm and the body leaves at the plate's speed. (Fix run 3, unreviewed (fix run 3):
+script J is one-dimensional, which is a sphere. Check script T has the scene in three
+dimensions, without the sweep. For a sphere it gives the same. For a box, a capsule and
+a hull hit square on it does not: at a tick end the body is up to 5.4, 0.4 and 29.3 mm
+inside the plate, in 1 of 1,200 cases deeper than `TOI_ALLOWED_OVERLAP`, and afterwards
+up to 2.15 m/s faster than the plate. The cause is in the solve, not in the margin: 8.6,
+open point O-4. The rule of this section is unchanged. Fix run 5, unreviewed (fix run 5):
+with the friction rule of 9.1 as it is now the same model gives the same depths to
+0.1 mm and up to 2.20 m/s.) The margin of every other pair does
+**not** grow with speed. A long margin makes ghost contacts (10.5 b), and the sweep covers
+those pairs.
+
+**10.2 The sweep.** It runs after the solve.
+
+- **Who is swept.** A dynamic body whose motion in this tick could carry one of its points
+  farther than the contact margin reaches:
+
+      travel = |x1 - x0| + angle(q0, q1) r_max  >  min(SPECULATIVE_MARGIN, 0.5 r_min)
+
+  `x0, q0` and `x1, q1` are the **actual** poses at the start and end of the tick, so speed
+  gained inside the tick counts (G10.6). (`angle(q0, q1)` is the angle of the shortest
+  rotation between the two, so it is at most pi. A spin above pi per tick, 188 rad/s at
+  60 Hz, reads as less than it is. That is outside the envelope of 10.4, which ends at
+  50 rad/s. INFERENCE; stated in fix run 2 for review 2's finding N5; unreviewed (fix run
+  2).) A body that moves less cannot reach a shape it has
+  no row with, because every shape within `SPECULATIVE_MARGIN` had one. (`0.5 r_min` is the
+  smaller of the two only for bodies thinner than 8 cm.) The first text's threshold was
+  `0.5 r_min` alone. That left a band, from 20 mm to `0.5 r_min` per tick, with neither a
+  row nor a sweep: a 1 m cube at 14.9 m/s that starts a tick 21 mm from a wall ended it
+  227 mm inside (review finding R4; check script J). A body marked as a **bullet** is
+  swept in every tick, because the body it must not pass may be the one that moves.
+- **Against what.** Static shapes, always. Kinematic shapes, always, by the motion
+  relative to the kinematic shape (both of its poses are known). Dynamic shapes only if
+  the swept body is a bullet, also by relative motion.
+- **Which boxes the sweep queries** (review finding R3 b). Stage 6 first gives every awake
+  dynamic shape the box of its motion in this tick as its reach box (5.2), in ascending
+  shape index. Static boxes do not move. Moving kinematic shapes are read from stage 1's
+  list of motion boxes (5.3). The swept body's own query box is the box of its motion. So
+  no candidate is missed because a box is a tick old.
+- **A pair that starts the tick apart** (no manifold from this tick's narrow-phase): the
+  full shape is advanced by 10.3 and stopped where the gap is `TOI_TARGET_GAP`.
+- **A pair already in contact at the start of the tick** (it has a manifold from this
+  tick's narrow-phase, so its rows were in the solve). The rows own this pair and the
+  sweep must not undo their work: a body that rests, slides or rolls must not be stopped.
+  The first text stopped it at `t = 0` in every tick, which puts it back where it started
+  (review finding R3 a; check script J: 1,899 of 2,000 sliding boxes never moved). For
+  such a pair the sweep is only a backstop, in three steps:
+  1. The **centre sphere** (radius `0.25 r_min`, at the centre of mass) is advanced
+     against the shape by 10.3. It has no rotation term. A hit stops the body. This keeps
+     the centre from crossing, whatever else happens.
+  2. The body's end pose is tested against the shape **moved back** by
+     `TOI_ALLOWED_OVERLAP` along the manifold's normal. If the two do not touch, the end
+     pose is accepted. The overlap is then at most `TOI_ALLOWED_OVERLAP`, because moving
+     the shape back by that much separates them.
+  3. If they touch, the full shape is advanced by 10.3 against the moved-back shape and
+     stopped where that gap is `TOI_TARGET_GAP`. If that gap is already at most
+     `TOI_TARGET_GAP` at `t = 0` (the pair started the tick about 10 mm deep or more),
+     step 3 does nothing, and only step 1 protects the pair in this tick.
+
+  Sources: the centre sphere is what Box2D v3 does for a shape that starts a sweep
+  touching (UNVERIFIED, from memory). Steps 2 and 3 are my own design. Box2D v2's target
+  separation inside a shape's skin is an older idea of the same kind (UNVERIFIED, from
+  memory). Check script J, 4,000 boxes in contact with any velocity up to 100 m/s and spin
+  up to 50 rad/s, and no row acting at all: deepest 14.95 mm with the three steps, and
+  1,378 mm with the centre sphere alone.
+
+  **Corrected in fix run 6 (review 4, finding m4; unreviewed (fix run 6)).** The 14.95 mm
+  is the largest in that sample of 4,000. It is not a bound for every pair in contact.
+  The three steps act only on a body that is swept. A body that moves no more than
+  `min(SPECULATIVE_MARGIN, 0.5 r_min)` in the tick is not swept at all ("Which bodies"
+  above). With no row acting nothing holds it: it ends the tick as deep as it started
+  plus what it moved, so up to 20 mm deeper than it started, and that can be more than
+  `TOI_ALLOWED_OVERLAP`. The sample did not show it because not one of its 4,000 boxes
+  was that slow (speeds were drawn evenly from 0 to 100 m/s). Review 4's two cases, with
+  the project's own functions [check script J]: a cube of half extent 0.05 m at 2.3 m/s
+  and 120 Hz that starts touching moves 19.17 mm, is not swept and ends 19.17 mm deep;
+  the same cube at 1.1 m/s and 60 Hz with its lowest corner 5 mm below the plane ends
+  23.33 mm deep. In a sample of 4,000 boxes drawn inside that slow band, 41 end more
+  than 15 mm deep, the deepest 19.23 mm, and none ends deeper than its start depth plus
+  `min(SPECULATIVE_MARGIN, 0.5 r_min)`. So the true statement is: **step 2 bounds the
+  overlap of a swept body by `TOI_ALLOWED_OVERLAP`; for a body too slow to be swept the
+  sweep bounds nothing, and the pair's rows are what hold it.** That is the design (the
+  rows own this pair), and a row at rest or in slow approach is the case the solver is
+  built for. That the rows do hold such a pair is INFERENCE until Phase 10: check script
+  J has no row in it. No rule, constant or limit is changed by this correction.
+- **Mesh triangles** follow the same two cases, one triangle at a time (key
+  `(A, B, child)`), with two differences. A triangle also counts as "already in contact"
+  when the body does not start the tick wholly in front of its plane: a body that slides
+  on one triangle is already below the plane of the next flat one and must not be stopped
+  at the seam. And the direction it is moved back in is always its face normal. INFERENCE
+  until Phase 10 builds it; see section 18.
+
+**10.3 Conservative advancement** ([Catto 2013], VERIFIED in Phase 0). Along the motion
+from pose 0 to pose 1 (position linear in `t`, rotation about one axis at a constant
+rate), with `d(t)` the distance from GJK and `T` the end of the tick:
+
+    bound = |v_rel . n| + |w_A| r_max,A + |w_B| r_max,B      (largest possible closing speed)
+    t = 0;  repeat, at most TOI_MAX_ITER times:
+        if d(t) <= TOI_TARGET_GAP:      a hit at t
+        step = d(t) - TOI_TARGET_GAP / 2                      (above zero here)
+        if step >= bound (T - t):       no hit in this tick   (bound = 0 ends here)
+        t <- t + step / bound                                 (bound > 0 here; the new t is before T)
+
+If the limit is reached the current `t` is used: the body stops **early**, never late.
+The same loop serves every case of 10.2: `d(t)` is measured to the shape, to the
+moved-back shape, or from the centre sphere. Check script J: 4,000 random spinning boxes
+(up to 100 m/s and 100 rad/s) that start apart from a plane never ended below it
+(smallest gap 2.51 mm); median 1 step, 99th percentile 11; 4 reached the limit and
+stopped short.
+**The loop written out (fix run 2, review 2 finding N4; unreviewed (fix run 2)).** The
+text was one line, `t <- t + (d(t) - TOI_TARGET_GAP / 2) / bound until d(t) <=
+TOI_TARGET_GAP`. It did not say when the loop ends without a hit, and with `bound = 0` it
+divides by zero. That is not a rare case. The centre sphere of 10.2 step 1 has no
+rotation term, so for a body that slides along the ground `v_rel . n` is exactly 0 in
+every tick (AT-10-09). In `f32` the division gives infinity and the next distance call
+gets a pose that is not a number. Now the test `step >= bound (T - t)` comes before any
+division. With no closing speed the gap cannot shrink, so "no hit" is the right answer,
+and it needs no special case. The check script's own loop already returned "no hit"
+there; this document did not say so. Check script S: the one-line form divides by zero
+for a sliding body; the loop above gives "no hit" for 2,000 of 2,000; and for 3,000
+spinning boxes it gives the same outcome, the same time and the same step count as the
+loop before.
+
+**10.4 What happens at a hit.** The swept body is put at its pose at the smallest time `t`
+found over all its candidates and keeps its velocity; the rest of its motion for this tick
+is dropped. Next tick the contact rows handle the contact. ("Its velocity" is the velocity
+at the END of the tick. The body has then gained a whole tick of gravity and moved only a
+part of it: 9.6 gives the size of that, and 10.5 (a) lists it. Said in fix run 2 for
+review 2's finding N2; unreviewed (fix run 2). The rule itself is unchanged.) Against a moving kinematic
+shape the pose is taken relative to that shape and applied at the shape's end-of-tick
+pose: the body ends the tick where it first met the kinematic shape, carried along with it
+(my own rule; putting the body back in world space would leave it where the kinematic
+shape then is). Stage 8 checks the box of every body the sweep moved again. Bodies are
+processed in ascending index. A bullet is swept against a dynamic body's own motion, and
+only the bullet is moved back (Box2D does the same: UNVERIFIED, from memory).
+
+**The envelope [PROPOSED; G10.4]:** bodies at least 5 cm thick in every direction; up to
+100 m/s; spin up to 50 rad/s; against static shapes and meshes of any thickness; against
+kinematic bodies up to 20 m/s; a bullet against a dynamic body moving up to 5 m/s. Inside
+it the claim to test is: no body's centre crosses a surface and no overlap exceeds 20 mm.
+**Outside it** nothing is promised; the README says so. Never "penetration-free".
+
+**How the claim is delivered.** Script J models the first four lines against a plane with
+no contact row acting. That is the sweep alone, not an engine.
+
+| Case | What bounds it | Evidence so far |
+|---|---|---|
+| a body that is not swept | it moves at most 20 mm, so it reaches only shapes it has rows with | the rule itself |
+| a pair that starts the tick apart, body swept | the body stops with a gap | script J: smallest gap 2.51 mm in 5,125 cases; the first text left 13 of them up to 163 mm inside |
+| a pair in contact at the start, convex shape | steps 1 to 3 of 10.2: overlap at most 15 mm, centre never across. Corrected in fix run 6 (review 4, finding m4; unreviewed (fix run 6)): this holds for a body that is swept. A body too slow to be swept is in the first line of this table, and only its rows hold it | script J: deepest 14.95 mm, the largest in 4,000 samples, all of them swept. Not swept and no row acting: start depth plus up to 20 mm (19.17 and 23.33 mm in review 4's two cases) |
+| a moving kinematic shape and a slower body | rows from `reach_K` (10.1) | script J, one dimension: 0.00 mm. Script T, three dimensions, square on, no sweep (fix run 3, unreviewed (fix run 3)): sphere 0.00 mm; box up to 5.4 mm, capsule 0.4 mm, hull 29.3 mm (one case of 1,200 deeper than 15 mm). A box turned at random, no sweep: deeper than 15 mm in 11 of 400, at most 175.7 mm. In each of these 12 cases the body moves 40 mm or more in that tick, so it is a swept body there (10.2); what the sweep then does is not modelled. Fix run 5, unreviewed (fix run 5), the same model with the friction rule of 9.1 as it is now: square on the same depths; turned boxes deeper than 15 mm in 12 of 400, at most 175.0 mm; each of the 13 cases moves 39 mm or more in that tick |
+| a fast body and a moving kinematic shape | the sweep in the kinematic shape's frame (10.4) | none: not modelled |
+| a bullet and a dynamic body | 10.4 | none: not modelled; see section 18 |
+
+**Where only the centre rule holds, inside the envelope (stated limits):** (i) a pair that
+starts a tick about 10 mm deep or more. The sweep cannot produce that by itself. Two
+things can: being crushed between a kinematic body and a wall; and a force that lasts and
+is larger than about 640 N per kg of the body, which presses it more than 20 mm deep by
+the rest depth of 8.3 alone (added in the fix run with test AT-13-09, review finding R16;
+unreviewed; check script J); (ii) a sharp corner pressed into a
+concave seam between two mesh triangles, where the two moved-back triangles leave a slit
+(INFERENCE); (iii) two dynamic bodies when neither is a bullet: no promise at all, as
+before.
+
+**10.5 Side effects, stated.** (a) Time loss: a swept body can lose up to one tick of
+travel at a hit. Its velocity is not set back with it, so a falling body lands up to
+`(1 - 1/(2 n_sub)) g h_tick` faster than its fall gives (9.6; fix run 2, unreviewed (fix
+run 2)). (b) Ghost contacts: a speculative row can slow a body that would have
+missed by less than the margin; AT-10-03 bounds it. Next to a moving kinematic body the
+margin includes `reach_K` (0.33 m at 20 m/s and 60 Hz), so a ghost contact can reach that
+far there; AT-10-08 measures it. (c) Cost, **not measured**: every body that moves more
+than 20 mm in a tick (1.2 m/s at 60 Hz) is swept. That is one tree query, and for each
+candidate either a few distance calls (a pair that starts apart: median 1 step in script
+J) or one sphere cast and one distance call (a pair in contact). For fast bodies little
+changes: in script J's matrix 5,999 of 6,000 are swept, against 5,914 under the first
+text. The new cost is the slow bodies. A counter reports sweeps and iteration-limit hits,
+and Phase 10 benchmarks it. If it is too high, raising the threshold is a recorded
+decision with a narrower claim (D-017), never a silent change. (d) A body can end a tick
+up to 15 mm inside a shape it was already touching, if its rows failed to hold it. They
+then push it out at up to `PUSH_OUT_SPEED`. (Corrected in fix run 6, review 4 finding m4;
+unreviewed (fix run 6): the 15 mm is for a body that is swept. A body that moves no more
+than `min(SPECULATIVE_MARGIN, 0.5 r_min)` in the tick is not swept, and if its rows
+failed it would end the tick up to 20 mm deeper than it started: 10.2.)
+
+**10.6 Not CCD:** nothing caps a body's speed (CLAUDE.md rule 5).
+
+## 11. Joints
+
+**11.1 General.** A joint is a set of rows (8.1) between two bodies, or a body and the
+world, with anchors and axes stored in each body's frame. Rows are soft (8.2) with joint
+frequency 60 Hz and damping ratio 2 [PROPOSED; Box2D v3 uses similar values, UNVERIFIED]
+followed by the rigid relax pass. This holds for every joint except the grab joint, which
+is a spring on purpose (11.5). Joint error is the size of `C`: metres for points,
+radians for angles. Whether jointed bodies collide is a per-joint flag (default: no).
+
+**11.2 Ball-socket.** `C = (x_B + r_B) - (x_A + r_A) = 0`, three rows solved together with
+the 3x3 matrix `K = (1/m_A + 1/m_B) E - [r_A]x I_A^-1 [r_A]x - [r_B]x I_B^-1 [r_B]x`.
+
+**11.3 Hinge.** Ball-socket plus two angular rows that keep the hinge axes aligned:
+`C = (b_A . a_B, c_A . a_B)` with `b_A, c_A` perpendicular to `a_A`.
+
+**11.4 Distance and rope.** `C = |d| - L`. Rigid, or with a lower and upper limit. A rope
+is the upper limit only: one row, no chain of bodies (PROBLEMS.md P15).
+
+**11.5 Limits, motors, breaking, grab.**
+- Cone limit: the angle between the two twist axes stays under `theta_c`. Twist limit: the
+  twist angle from a swing-twist split of the relative rotation stays in a range. Both are
+  one-sided rows. Angles come from `atan2` and `acos` of the deterministic module.
+- Motor: a row with a target speed and an impulse clamp `|j| <= tau_max h`.
+- Break: if the reaction force (`|j| / h`, summed over the tick) exceeds the limit, the
+  joint is switched off at the start of the next tick and one event is sent.
+- **Grab (target) joint** (rewritten in the fix run for review finding R2; unreviewed).
+  It pulls a body point toward a world target like a spring and a damper that act against
+  the body's mass, with a limit on the size of the force. Settings: frequency `f` (5 Hz by
+  default), damping ratio `z` (1), largest force `F_max`. With `w_s = 2 pi f`,
+  `k_s = m w_s^2` and `c_s = 2 m z w_s`, in the joint solve of every substep (8.5):
+
+      r = R(q) anchor        C = x + r - target        v_a = v + w x r
+      rhs   = -h (k_s C + (h k_s + c_s) v_a)
+      gamma = h (h k_s + c_s)
+      solve (E + gamma K) j = rhs,    K = (1/m) E - [r]x I^-1 [r]x     (11.2 with one body)
+      if |j| > F_max h:   j = (F_max h) rhs / |rhs|
+      apply j at the anchor
+
+  This is one implicit step of the force `F = -k_s C - c_s v_a`: the step of 8.2, for
+  three rows at once. **When the force is over the limit, the joint applies exactly
+  `F_max` along `rhs`**, the direction of the spring and damper force itself. It does not
+  keep the direction of the solved `j`. Reason (DERIVED, check script O): with an
+  off-centre anchor the solve turns `j` away from the error. A limited force that does
+  not point along the error is not the force of any spring, and two grabbers that pull
+  against each other then feed energy into the body. In a model of two opposing grabbers
+  on a cube's top corners, a soft row solved with `K`, accumulated and clamped as a
+  vector (one reading of this section's first text) reached 459 J. The solved `j` scaled
+  down to the limit kept a swing of 8.95 J. The rule above gave 0.017 J, and a continuous
+  model of the same scene 0.004 J.
+  The grab impulse is computed afresh in each substep. It is not accumulated and not warm
+  started, and it takes no part in the relax pass: the row is soft on purpose, and a rigid
+  pass would undo the spring. The force the joint reports is the largest `|j| / h` of the
+  tick's substeps.
+  Known limit: while the force is at its limit, the damper acts only by tilting the
+  force, so a body held between opposing grabbers settles more slowly than one that is
+  carried (check script O: about 40 ticks against about 10 in KT-3 part C).
+  An optional angular part holds an orientation by the same rule, with the rotation error
+  in place of `C`, `I` in place of `m`, and a torque limit. The check script does not
+  model it.
+  The target is joint state inside the world. This is the whole of "grab" at engine level.
+
+**11.6 Pendulum oracle** (DERIVED, check script M, RK4 to 2e-11): period
+`4 sqrt(L / g) K(sin^2(theta0 / 2))`; for a rigid body on a pivot `L = I_pivot / (m d)`.
+At 150 degrees it is 1.762 times the small-angle period.
+
+## 12. Islands and sleeping
+
+- **Islands.** Union-find over awake dynamic bodies, joined by touching contacts and by
+  joints. Static and kinematic bodies join nothing. The root is the lowest body index, so
+  an island's ID is its smallest body index: no dependence on memory or timing. Rebuilt
+  every tick (incremental islands are an optimisation for Phase 15, with hashes unchanged).
+- **Sleep test.** A body is quiet when `|v| + |w| r_max < SLEEP_SPEED`. Its timer counts
+  quiet time and resets otherwise. An island sleeps when every body's timer is at least
+  `SLEEP_TIME` and no moving kinematic body touches it. Velocities are then set to zero;
+  manifolds and their impulses are kept. This is documented behaviour with visible
+  settings, and every stability test also runs with sleeping off.
+- **Manifolds of sleeping pairs are carried over (fix run, review finding R5;
+  unreviewed).** The pair set (5.3) holds only pairs with an awake dynamic body or a
+  moving kinematic one, and the narrow-phase writes the next manifold buffer from it. As
+  first written, that dropped a pair's manifold in the first tick both its bodies slept.
+  The rule now: when stage 2 walks the pair list and last tick's manifolds together
+  (both sorted by key), a manifold whose key is **not** in the pair list is copied to the
+  next buffer unchanged, anchors and impulses included, if both its shapes still exist,
+  the filter still allows the pair, no joint between the two bodies disables their
+  collision (the same condition as in 5.3), and neither body is an awake dynamic body or
+  a moving kinematic one. Otherwise it is dropped, with an end event if it was touching
+  (13.1).
+  **The joint condition was missing (fix run 2, review 2 finding N3; unreviewed (fix run
+  2)).** Whether jointed bodies collide is a flag of the joint, and the default is no
+  (11). A joint made between two sleeping bodies that touch left their manifold in the
+  buffer: 5.3 would never make that pair, yet it was carried tick after tick, listed in
+  `touching_pairs`, counted in the hash, and solved for one tick at the wake. Check script
+  S, 300 random worlds: with the rule as it was, the manifold stays to the end of the run
+  in all 300; with the condition it is dropped in the first tick after the joint exists,
+  once, with an end event. A manifold dropped this way is a removed contact in the sense
+  of the wake rules below, so stage 4 of the same tick wakes both bodies' islands: a body
+  that leaned on the other must be free to move.
+  Consequences: falling asleep sends no end event; `touching_pairs` still lists the pair;
+  carried manifolds count toward the manifold capacity; they are in the manifold section
+  of the snapshot and so in the hash (`NETCODE.md` 3), which is what lets islands be
+  rebuilt from the snapshot.
+- **A wake inside a tick adds no pairs.** A wake caused by a touch is found at stage 4,
+  after the narrow-phase. Stage 4 takes every sleeping body touched by an awake dynamic
+  body or a moving kinematic one in this tick's manifolds, in ascending body index, and
+  wakes everything reachable from it through carried manifolds that touch and through
+  joints. Those bodies' own contacts are already in the buffer, carried since they fell
+  asleep and still exact because sleeping bodies do not move. So the woken island is
+  solved in the same tick with its contacts and their stored impulses. From the next tick
+  its pairs are in the pair set, and each new manifold inherits the carried impulses by
+  key and feature ID (6.7). A wake caused by a command between ticks uses the same walk
+  at once, in the call.
+- **Known gap, not fixed here:** a sleeping body moved by more than `LINEAR_SLOP` with
+  `Keep` (below) keeps manifolds that no longer fit, until it wakes. `Keep` is meant for
+  moves of a rounding step.
+- **Wake rules.** A sleeping island wakes when: an awake dynamic body or a moving kinematic
+  body touches it; the user applies a force or impulse or sets a velocity; a joint or
+  contact on one of its bodies is removed; **a body it touches is removed, moved, resized
+  or re-filtered** (BRIEF 8.1; not Jolt's rule); or the user says so.
+  A carried manifold that stage 2 drops because a new joint disables the pair's collision
+  is "a contact removed" (fix run 2, finding N3; unreviewed (fix run 2)). **Stated, not
+  changed:** making a joint is not by itself a wake reason. A joint made between sleeping
+  bodies that do not touch, or one that leaves their collision on, acts only once
+  something wakes them.
+- **Corrections.** `set_body_state` takes a wake mode: `Wake`, `Keep` (never changes sleep
+  state), `Auto` (wakes only if the new state differs from the old by more than
+  `LINEAR_SLOP` or `SLEEP_SPEED`). `Keep` is what a netcode layer uses for resting bodies
+  (PROBLEMS.md P06). Other engines have the same option (RESEARCH.md section 8).
+
+## 13. Events and impact strength
+
+**13.1 Order.** After each tick one list: contact **end** events, then **begin** events,
+each in ascending pair key; then joint break events in ascending joint index; then impact
+events in ascending pair key. "Stay" is not a list: the game walks the touching pairs in
+key order. An end event is sent whenever a touching pair stops existing, for any reason
+(separation, removal, disabling, filter change: BC-22). The list is state until the next
+tick replaces it (RESEARCH.md section 11).
+
+**13.2 Impact events.** For a pair with a point whose approach speed at the start of the
+tick was above an impact threshold (default `RESTITUTION_SPEED`) and whose impulse was
+positive: the deepest point, the normal, the **approach speed** `v_n` (m/s), the **normal
+impulse** summed over the tick (N s), the two material IDs, and the **impact energy**
+
+    E = 1/2 (1 / k) v_n^2 (1 - e^2)        (joules; k from 8.1 at that point)
+
+which is the kinetic energy lost along the normal in a two-body impact (9.7). Impulse and
+energy are different quantities with different units; both are given.
+**What the approach speed is** (stated in fix run 2, review 2 finding N2; unreviewed (fix
+run 2)): the speed at the start of the tick, as the first sentence says, and so the
+velocity the body really has in the engine. It is not the speed of an ideal fall. For a
+drop from height `H` it lies between `sqrt(2 g H) - 1.5 g h_tick` and
+`sqrt(2 g H) + (1 - 1/(2 n_sub)) g h_tick` (9.6). The upper part comes from the sweep,
+which stops a body and lets it keep its end-of-tick velocity. Impulse, bounce and energy
+in the event all belong to this same speed. A resting contact
+approaches at about `g h` (0.16 m/s at 60 Hz), far below the threshold, so it sends none.
+"Broadcast radius" is **not offered**: how far a monster hears is the game's rule.
+
+## 14. Queries
+
+Ray cast (nearest, or all sorted), overlap (shape against world), shape cast (linear
+motion; conservative advancement with GJK), closest point (GJK). All take a filter. All
+return results in the order of 5.4. They read state and change nothing.
+
+## 15. Character move-and-slide (toolkit)
+
+A kinematic capsule. One update order, the same every tick [PROPOSED]:
+1. The game sets this tick's velocities of moving platforms (kinematic bodies).
+2. `character_move(world, body, wish_velocity, settings)`:
+   a. Ground probe: a short downward shape cast. If it hits a body, the capsule first
+      takes that body's motion for this tick at the contact point (linear and turning).
+   b. Up to 4 times: cast the capsule along the remaining motion; advance to the hit less
+      a 1 mm skin; remove the part of the remaining motion that goes into the surface
+      (with two surfaces, keep only the part along their crease).
+   c. Slopes steeper than the limit count as walls for horizontal motion.
+   d. If it was on the ground and now is within the step height above ground, snap down.
+   e. Set the kinematic body's velocity to `total displacement / h_tick` and return the
+      result: grounded or not, ground body, ground normal.
+3. `World::step()` moves platforms and the capsule together and lets the capsule push
+   dynamic bodies.
+The helper keeps nothing between calls. What the game needs to remember is in the return
+value, and everything the next tick needs is recomputed from the world.
+
+## 16. Methods assessed and not used as the default (BRIEF 5.6.7)
+
+| Method | Verdict | Reason |
+|---|---|---|
+| AVBD | optional prototype in phase 8, cannot be the default without a decision | headline numbers are from a GPU; forces spread only as far as the iteration count; no penetration guarantee found (RESEARCH.md section 6, VERIFIED) |
+| Rigid IPC | not used | guarantees no intersection per step, and its authors call it less efficient than the alternatives (BRIEF 5.6.7); far outside an 8 ms budget for 1,000 bodies (INFERENCE) |
+| Affine Body Dynamics | not used | fast compared with other intersection-free methods, not with impulse solvers; changes what a body's state is (12 numbers, slightly deformable), which touches every other document (INFERENCE) |
+| OGC | inspiration only | stated for cloth and rods, not rigid bodies (BRIEF section 2). The idea kept: a conservative bound on motion from the distance to nearby geometry, which is what 10.3 does |
+| XPBD | a candidate in 8.7 | not the default; [Solver2D] reports friction and far-from-origin trouble |
+| EPA | not used | 6.8 |
+
+## 17. Under Path B (build on Box3D or Rapier)
+
+- **Unused:** sections 3 to 12 as designs to build (integration, mass, broad-phase,
+  narrow-phase, meshes, solver, friction, CCD, joints, islands). The chosen engine brings
+  its own.
+- **Still used:** section 1's units and section 2's conventions, as the toolkit's and the
+  ABI's convention, with a conversion to the other engine's; the oracles in 3.1, 3.4, 9.7,
+  9.8 and 11.6, to test the chosen engine; 8.3 and 13.2 as explanations of what is
+  measured; section 15 (character helper) and the grab joint's definition in 11.5, built
+  from the other engine's joints; 8.7 turns into "which engine", decided by KT-2 and KT-3.
+
+## 18. What I am least sure about
+
+1. **3.3 inside a contact solver.** The rule is well supported for free bodies. Its
+   interaction with contacts and joints is untested, and I found it in this run, so it has
+   had less scrutiny than the rest.
+2. **8.3's trade.** Soft contacts rest deeper under load, and joints sag by the same
+   formula: at the proposed 60 Hz a 10-body chain with a 100 times heavier end uses
+   14.91 mm of AT-12-02's 20 mm before anything moves. The limits in ACCEPTANCE were
+   chosen as product requirements; the defaults that meet them are not known yet.
+3. **6.4's 5% face preference and 7.2's edge rule.** Standard ideas, my own numbers.
+4. **10.2's sweep rules (fix run).** Three parts are my own design and have only a model
+   against a plane behind them: the overlap allowed to a pair already in contact; its
+   mesh-triangle version (flat seams are the case it was written for; a concave seam
+   leaves a slit); and carrying a body along with the kinematic shape it hit. The lower
+   sweep threshold makes almost every moving body a swept body, and its cost is not
+   measured. **10.4's dynamic-against-dynamic rule:** moving back only the bullet can leave
+   a small overlap when the other body moves fast. The 5 m/s limit is a guess to be
+   measured.
+5. **Sources marked UNVERIFIED** (the splitting literature, two Box2D details, Jolt's
+   gyroscopic rule). None of them carries a derivation here; each is context.
+6. **The default numbers in section 1** that are "own choice".
+7. **8.4's anchor rule for round shapes (fix run).** My own rule, with arithmetic 
[CUT: the diff is longer than this file allows.]
````
