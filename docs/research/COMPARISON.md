# Comparison: planned features against what exists

Phase 0, 2026-12-01. Every source was opened in this run unless a line says otherwise.
**VERIFIED** = I read it on the linked page today. **INFERENCE** = my conclusion.
**UNVERIFIED** = not opened or not confirmed. **NOT FOUND** = searched, found nothing; that does
not prove absence. Star counts and dates come from the GitHub API on 2026-12-01. Nothing here was
benchmarked by me; every speed number is the vendor's or author's own.

**Corrected in the Phase 0 fix run (2026-12-01, evening)**, after the review in
`docs/phases/phase-00/P00-run-03-REVIEW.md`: sections 1 (item 3), 2 (box3d-unity, unified-box3d,
Rapier C bindings, Photon Quantum, Physics Arena, Klotho), 3 (two rows), 4 (dates), 5 and 5a.
Every page named in those corrections was read in full, top to bottom, with no keyword filter.
In the first run "VERIFIED" often meant only that a matching sentence was found in a downloaded
copy. That is enough for a quote and not enough to describe a whole project, which is how the
two errors corrected in section 5a happened.

**Corrected again after the fix run's own second review** (same evening; its findings are in
`docs/phases/phase-00/NOTES.md`). The second reviewer found that the fix run still described
three neighbors of the lab as further away than they are, and missed a Photon sample game of
exactly this project's genre. I checked each point against the source before changing the text.
Places changed after that review are marked "(second review)". **Those places have not been
reviewed by anyone.**

## 1. The short version

1. **Nothing engine-side in BRIEF section 4 is unique.** Cross-platform determinism, state save
   and restore, continuous collision, record and replay, Unity bindings, a C ABI from Rust,
   validation of untrusted snapshots and "physics for co-op rollback" each exist somewhere today.
2. **The field moved fast in the last six months.** Box3D was announced on 2026-06-30. By
   2026-12-01 it has Unity bindings at version 0.8.4, an Asset Store package, and at least three
   forks or ports that add rollback snapshots.
3. **What I did not find:** a public, re-runnable lab that reports measured numbers for how
   different 3D physics engines behave for carry, rope and ragdoll under stated latency, jitter
   and packet loss. NOT FOUND after ten searches aimed at it (two in the first run, eight in
   the fix run; search log in PROBLEMS.md) and after reading the closest results in full.
   **Close neighbors exist, and they are closer than the first version of this file said**
   (section 5a; second review):
   - an open-source netcode playground with latency controls, whose automated checks read and
     print correction sizes under simulated latency, for toy simulations;
   - an open networking library whose examples, among them a carry demo on a real 3D physics
     engine, run under simulated latency, jitter and loss by default (Lightyear);
   - a harness that runs 11 engines on shared scenes and judges physical behavior as well as
     speed, with no network;
   - one more cross-engine speed benchmark, a benchmark of netcode libraries, and an older open
     netcode workbench in 2D.
   What none of them does is **publish** repeatable correction measurements for a physics
   engine under bad network conditions. Every part of the idea exists; the published
   measurement was not found.
4. **The Unity backend API is real but not ready on the user's Unity version** (section 4).
5. **Photon ships a playable sample game of exactly this genre** (second review): "Quantum
   Friendslop", a physics-heavy co-op game for up to 6 players with grab, carry and throw,
   draggable ragdolls and jointed props, downloadable as a Unity project (section 2).

## 2. Engines and packages

| Name | License | Language | Maturity (VERIFIED) | Unity | Unreal |
|---|---|---|---|---|---|
| Rapier | Apache-2.0 | Rust | v0.36.1 (2026-10-04); since 2020; 6.2k stars | C bindings with a C# example; no package found | Same C bindings; no plugin found |
| Box3D | MIT | C17 | v0.1.0 (2026-06-30); author calls it "alpha software"; 6.8k stars | box3d-unity, Anvil (Asset Store) | Author's own game uses it inside Unreal; no public plugin found |
| box3d-unity | MIT | C# over Box3D | Latest tag v0.8.4 (GitHub API; its date 2026-11-21 is from the first run); README calls its status early and gives 0.8.x; no GitHub releases; 285 stars | Yes, this is the package | No |
| unified-box3d | MIT | Odin port of Box3D | Created 2026-11-11; 0 stars; AI-written port, by its own disclosure | No (C API, Godot host) | No |
| Jolt | MIT | C++ | v5.7.0 (2026-11-14); used by Horizon Forbidden West and Death Stranding 2 | Community bindings, "work-in-progress", last push 2025-09 | Community plugins (UnrealJolt, 179 stars) |
| PhysX | BSD-3-Clause | C++ | SDK 5.9.1 tag (2026-10-27) | Built into Unity as an older version (4.1 per a third party) | Not Unreal 5's default |
| Unity Physics (DOTS) | Unity package terms (UNVERIFIED) | C# | Manual version 1.3 opened; built-in package from 6000.5 with a new direct solver (Unity staff) | Yes, for ECS projects only; predicted networking through Netcode for Entities | No |
| Havok for Unity | Commercial | C++ | Dropped from Unity plans from 6.3 on (Unity pricing page) | Ending | n/a |
| Chaos | Unreal EULA (UNVERIFIED) | C++ | Unreal's default; network resimulation "still experimental" | No | Built in |
| Photon Quantum | Commercial, free to develop, priced by concurrent users | C# | 3.1 stable (2026-11-26). A whole simulation framework, not a physics library (notes below) | Yes, Unity only | No |
| Klotho | Apache-2.0 | C# | Created 2026-04-24; 89 stars; pushed 2026-12-01. A whole simulation framework with its own fixed-point physics. Found in the fix run; README only | Yes (Unity 2022.3 or newer; also Godot) | No |
| Avian | MIT or Apache-2.0 | Rust | v0.8.0 (2026-10-20); 3.3k stars | No (Bevy only) | No |
| Bepu v2 | Apache-2.0 | C# (.NET 8) | Active (push 2026-10); 3.0k stars | Not usable today (INFERENCE: needs a newer .NET runtime than Unity ships) | No |

Sources: https://github.com/dimforge/rapier · https://github.com/erincatto/box3d ·
https://box2d.org/posts/2026/06/announcing-box3d/ · https://github.com/Suvitruf/box3d-unity ·
https://github.com/FylmTM/unified-box3d · https://github.com/jrouwe/JoltPhysics ·
https://github.com/seep/JoltPhysicsUnity · https://github.com/Yadhu-S/UnrealJolt ·
https://github.com/NVIDIA-Omniverse/PhysX · https://github.com/avianphysics/avian ·
https://github.com/bepu/bepuphysics2 · https://unity.com/products/pricing-updates ·
https://blog.photonengine.com/quantum-3-1-stable-release/

### Notes per engine

**Rapier** (the closest match by language). VERIFIED:
- Locally deterministic by default; cross-platform with the `enhanced-determinism` feature, which
  cannot be combined with 8-wide SIMD. https://rapier.rs/docs/user_guides/rust/determinism/
- Since 0.35 that feature works with multithreading and gives the same bits for any thread count.
  The changelog says cross-platform determinism now rests on a shared scalar math core plus
  `libm`. https://github.com/dimforge/rapier/blob/master/CHANGELOG.md
- The whole simulation state can be serialized and restored.
  https://rapier.rs/docs/user_guides/rust/serialization/
- CCD exists and is off by default. https://rapier.rs/docs/user_guides/rust/rigid_bodies/
- C bindings ship in the repository, with an ABI check function and a C# interop example. The
  README says its generated API reference covers snapshots; I did not generate or read that
  reference, so "the C bindings document snapshots" is the README's statement, not something I
  saw. (README read in full in the fix run.)
  https://github.com/dimforge/rapier/blob/master/bindings/c/README.md
- So "a Rust physics engine with determinism, snapshots and a C ABI" already exists.

**Box3D** (the strongest new entrant). VERIFIED from the README and announcement:
- Features listed: soft-step solver, continuous collision "for fast translations and rotations",
  island sleep, joints, character mover, "Optimized for large piles of bodies", "Cross platform
  determinism", "Recording and replay".
- Written by Erin Catto as part of his day job; used by s&box and others.
- No public snapshot API yet. The author says the internal snapshot embeds all collision meshes
  and that the goal is small snapshots. https://github.com/erincatto/box3d/issues/134
- An open request: time of impact varies with broad-phase tree order when the same world is
  built in a different order. The reporter says run-to-run determinism is fine, and the author
  calls it "a feature request", needed for snapshots that leave the broad-phase out.
  https://github.com/erincatto/box3d/issues/186

**box3d-unity**. VERIFIED from its README (read in full in the fix run) and forum thread:
- All nine Box3D joints, character mover, debug drawing, a collision debugger, and determinism
  record and replay "For lockstep/rollback netcode and bug repro". Also an experimental component
  layer that mirrors Unity's Rigidbody and Collider model, and an experimental ECS integration.
  Ropes are not in its feature list: the only mention is a contributor credited with a rope
  editor workflow. (The first version of this file said "ropes in the editor".)
- Its own benchmark against Unity's PhysX: 10,000 raining spheres 1.84 ms against 6.70 ms.
  The author's numbers, not mine. Conditions, from the README: Box3D with 16 worker threads and
  4 sub-steps, PhysX at its defaults, both in the Unity editor, machine not stated. In the same
  table PhysX is ahead on a grid of 930 joints (0.54 ms against 0.71 ms).
- Its author looked at Unity's backend API and called it "unstable, with bugs" (post 15,
  2026-08-04).
  https://discussions.unity.com/t/box3d-for-unity-c-bindings-for-erin-cattos-new-3d-physics-engine/1730144
- A Unity forum user wrote that there are "many Fable generated Box3D plugins for unity" (post 2
  of the "Unity NEEDS Box3D" thread, 2026-07-08; link in section 4). One anonymous remark, but
  it matches what I found.

**Rollback snapshots on Box3D** (three separate efforts). VERIFIED:
- unified-box3d: whole-world save and restore by copying one memory arena, a portable image
  format, a state hash, and loading that is "safe on any bytes". Its own numbers on an
  i7-14700KF, 1,000 stacked boxes, one worker: step 240 µs, save 58 µs, restore 60 µs. Its
  README does not say whether the boxes were awake during the measurement (read in full in the
  fix run). It describes itself as
  the physics of "a core for cooperative games with deterministic rollback".
- A fork by the author of Colyseus: portable snapshots with a geometry context; 654 KB for 500
  boxes on a grid mesh; he notes that corrupt bytes of the right length are still not safe.
- A third fork with a Jolt-style filtered save. Both described in issue 134 above.

**Jolt**. VERIFIED from Architecture.md:
- Deterministic; cross-platform with a build option that costs about 8%, and "this feature is
  less tested than other features".
- Save and restore covers only what the step changes, and fails when bodies were added or removed
  in between (PROBLEMS.md P10).
- Removing a body does not wake neighbors; contacts past the maximum "fall through the world".
- CCD is a linear cast and can miss fast rotation.
- https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md

**PhysX and Unity's built-in physics**. VERIFIED:
- Unity's manual says built-in 3D physics uses PhysX.
  https://docs.unity3d.com/6000.3/Documentation/Manual/physics-integrations.html
- PhysX documents the limits of both CCD modes (PROBLEMS.md P22).
- A 2018 article found Unity's PhysX not deterministic. UNVERIFIED for current versions.

**Chaos**. VERIFIED:
- Three replication modes; resimulation rewinds, corrects and re-simulates. The component
  "needs to be implemented manually through C++".
  https://dev.epicgames.com/documentation/en-us/unreal-engine/networked-physics-overview
- The tutorial author, writing for Epic (INFERENCE, see PROBLEMS.md P14): it is "still
  experimental", designed for dedicated servers with full server authority, and "we don't have a
  client authoritative physics multiplayer solution". It is deployed in Fortnite creator islands.
  https://forums.unrealengine.com/t/tutorial-networked-physics-pawn-tutorial/2657596
- So the brief's line "check its current maturity" resolves to: built in, shipping in Epic's own
  products, still called experimental, and not aimed at listen-server co-op.

**Photon Quantum and Fusion** (the nearest thing to the planned position). VERIFIED:
- Quantum: deterministic predict and rollback with its own cross-platform physics; 3.1 adds a
  warm-started solver, ragdolls "fully in sync across all clients" and better stacking.
- Fusion 2.1: three ways to network Unity's physics, including full prediction and
  re-simulation. Its docs point users who need more to Quantum.
  https://doc.photonengine.com/fusion/v2/manual/physics
- These are commercial networking products with a cloud. They do not publish correction
  measurements that others can re-run (NOT FOUND).

**What Quantum's own documentation says** (added in the fix run; the Quantum 3 intro, four
physics manual pages and the pricing page were read in full on 2026-12-01). VERIFIED:
- What it is: a deterministic ECS framework for multiplayer games made with Unity, for up to 128
  players. The developer writes the game's simulation as separate C# code inside Quantum's own
  ECS, declares game state in Quantum's own definition language, and uses fixed-point numbers
  (`FP`, `FPVector3`). Unity only shows the result. The developer writes no networking code.
  https://doc.photonengine.com/quantum/v3/quantum-intro
- Its server part runs on Photon's servers. Pricing is by concurrent users: free while
  developing (20 users) and for one launched app up to 100 users; 500 users cost 125 US dollars
  a month, 1,000 cost 250 and 2,000 cost 500. https://www.photonengine.com/quantum/pricing
- 3D shapes for moving bodies: sphere, box, capsule, and compounds of those. No convex hull is
  listed for moving bodies. Static colliders have their own page, which I did not read.
  https://doc.photonengine.com/quantum/v3/manual/physics/collider-body ·
  https://doc.photonengine.com/quantum/v3/manual/physics/shape-config
- Joints: hinge (angle limits, a motor with a torque limit), spring, distance (the page names
  ropes as a use), and a 3D character joint with twist and swing limits for ragdolls. Page last
  updated 2026-11-18. https://doc.photonengine.com/quantum/v3/manual/physics/joints
- CCD: speculative, switched on per body. Its stated limit, under "Known Limitations": one CCD
  pass per tick, with the rest of the tick integrated without it, so tunnelling can happen with
  very fast bodies in dense scenes. The same page calls the physics engine stateless.
  https://doc.photonengine.com/quantum/v3/manual/physics/ccd
- **The "Quantum Friendslop" game sample** (second review: the fix run missed it, although it is
  listed under "Game Samples" in the menu of every Quantum page above. Overview and architecture
  pages read in full; nothing downloaded or run). VERIFIED:
  - A physics-heavy co-op game for up to 6 players in first person, playable in a browser and
    downloadable as a Unity project. Overview page last updated 2026-11-20.
  - Players grab, carry and throw props and knocked-down characters. Characters fall as
    ragdolls that others can grab by any limb and drag. The ragdolls are simulated in Quantum
    and in sync on all clients.
  - Props built from joints: a door on a hinge, a rope bridge of planks on spring joints, a
    wrecking ball on a chain. Stacked objects.
  - How grab works there: the held body follows a point in front of the player by having its
    velocity set each tick, with a distance joint as a leash. **Only one player can hold a
    loose prop**; a prop someone else holds cannot be grabbed, though a carried ragdoll can be
    taken away.
  - Two workarounds it documents: the bridge planks get an enlarged inertia shape for
    stability, and a system keeps all planks awake together so the bridge does not ripple as
    single planks fall asleep.
  https://doc.photonengine.com/quantum/v3/game-samples/friendslop/overview ·
  https://doc.photonengine.com/quantum/v3/game-samples/friendslop/architecture
- Not read: static colliders, the character controller, performance, settings, queries, the
  ragdoll set-up page, the 3.1 notes, and the other game samples.

What this means for the comparison (INFERENCE; reworked after the second review):
- Quantum sells the outcome this project's position names: co-op physics that stays in sync,
  with ragdolls, a cloud and support (my summary, not their wording). With the Friendslop
  sample it also gives developers a working starting point for this exact genre: grab, carry,
  throw, ragdolls and rope-like props, already networked.
- It is a different kind of product. Adopting it means writing the game's simulation inside
  Quantum and running through Photon's cloud. This project plans a physics library behind a C
  interface that does no networking. A studio with a Unity game built on Rigidbody components
  cannot drop either one in: Quantum needs the game logic moved, and this engine needs the
  physics components replaced (PROBLEMS.md P24). For a developer starting a new co-op game,
  that difference in kind matters much less, and Quantum is the more complete offer today.
- Differences on paper from the brief's list: no convex hull for moving bodies; CCD is
  speculative only (the brief also plans time-of-impact tests); and the sample has one holder
  per prop where the brief wants 1 to 4. All three are read from documentation, not tested, and
  none is a reason to choose this engine until this engine exists and is measured. (An earlier
  wording counted Quantum's documented CCD limit against it. Every engine in RESEARCH.md section
  7 documents one, and this engine will too.)

**Unity Physics and Netcode for Entities** (Unity's own answer for ECS projects). VERIFIED:
- The Unity Physics manual calls it "a completely deterministic rigid body dynamics and spatial
  query system". It keeps no cached state between steps, and gives networking, where "you may
  want to roll back and forward physics state", as a reason.
  https://docs.unity3d.com/Packages/com.unity.physics@1.3/manual/design.html
- Netcode for Entities supports predicted physics: the client re-runs the physics step for each
  predicted tick and the server corrects it. The same page warns that this is CPU intensive and
  can spiral, and that the default quantization causes visible corrections or jitter.
  https://docs.unity3d.com/Packages/com.unity.netcode@1.5/manual/physics.html
- Limits for this comparison: it serves ECS projects, not GameObject projects. Whether
  "completely deterministic" means across platforms: UNVERIFIED. License: UNVERIFIED.
- Forum posters expect GameObjects and ECS to be unified in Unity 7 (speculation by users in
  the thread cited in section 4). If that happens during this project's 18 remaining phases,
  Unity's built-in answer reaches the developers this engine is aimed at.

**Physics Arena** (a public cross-engine comparison tool). **Corrected in the fix run**; README
read in full on 2026-12-01. VERIFIED:
- It runs **11 engines** in its default set: Box3D, Jolt, Bepu, Rapier, Avian, Unity Physics
  (DOTS), two builds of PhysX 3.4, PhysX 5, Unreal Chaos, and one named Entasis. The first
  version of this file named only the first three.
- It records step timing **and judges physical behavior**. A verify option, on by default,
  collects and assesses what the README calls physical quality; each result folder holds
  expected values, measured observations and outcomes. Its latest published results
  (2026-10-05, 11 engines at 60 Hz, one Intel Core i7-13700K) give counts of physical passes
  and failures for two of the four result sets, both stack scenes. The default pile scene and a
  second pyramid set were published with verification off and are marked unverified, and in
  the verified pyramid run most repeats were skipped (second review). The first version of this
  file said it measures speed only.
- Seven scenes: two with 10,000 boxes, a spatial query trace, a ragdoll tumbling down stairs,
  two pyramids, and a ray tracing scene. No carry scene and no rope.
- It ships as a Windows x64 application with the engines included. One command runs a scene.
- Nothing in it simulates a network: no latency, jitter or loss, and no state corrections.
- GitHub reports no license for the repository, so its code cannot be reused without asking the
  author. 12 stars; created 2026-07-02; last push 2026-10-05.
https://github.com/abyssmadeuspart/Physics-Arena

**Klotho** (found by a fix-run search; README read in full; not assessed further). VERIFIED from
its README and the GitHub API: an open-source deterministic multiplayer framework for Unity and
Godot. It has fixed-point math, its own physics (broad-phase, narrow-phase, swept CCD, a
constraint solver, joints), an ECS, rollback with client prediction, a server-driven mode,
replay and a sync test. Its README lists co-op shooters and co-op roguelikes among the genres it
suits. Like Quantum it replaces the game's simulation; it is not a physics library. I did not
check how complete its 3D physics is, and I did not run it. https://github.com/xpTURN/Klotho

**Avian**: Bevy-only, uses the Parry library for collision, XPBD for joints. Not a competitor for
Unity users. Relevant as a second Rust example.

## 3. Planned features: who already has each one

| Planned feature (BRIEF) | Already offered by (VERIFIED) | Unique? |
|---|---|---|
| Cross-platform determinism | Rapier, Jolt, Box3D, Quantum. Unity Physics says "completely deterministic" (cross-platform UNVERIFIED) | No |
| Same result for any thread count | Rapier, Box3D ports (unified states it is tested) | No |
| Whole-state save and restore | Rapier; unified-box3d; Jolt with limits; Unity Physics avoids the need by keeping no cached state | No |
| Predicted physics with re-simulation in a shipping product | Netcode for Entities with Unity Physics; Photon Quantum; Photon Fusion's addon; Chaos (experimental) | No |
| Cross-engine comparison that anyone can re-run | Physics Arena (11 engines; step timing plus pass or fail checks of physical behavior); js-headless-physics-benchmarks (9 engines for JavaScript and WebAssembly; speed). Neither simulates a network | No |
| Static geometry left out of snapshots | Box3D forks; Jolt's save filter | No |
| Safe loading of untrusted snapshot bytes | unified-box3d claims it | No |
| Record and replay | Box3D, box3d-unity | No |
| CCD including rotation | Box3D claims rotations; Bepu lists angular CCD | No |
| Big piles | Box3D ("Optimized for large piles of bodies") | No |
| Documented result when a limit is full | NOT FOUND in the same form. Jolt documents silent loss | Maybe, but small |
| Waking bodies when a support is removed | Box2D docs: bodies wake when a contact is destroyed | No |
| Unity package with samples | box3d-unity, Anvil | No |
| Works under Unity's Rigidbody components | One community PhysX 5 backend (section 4) | No, and hard |
| Grab with a force limit | Any engine with motor joints. Box2D's docs describe it; Box3D's header has motor joints with maximum force settings | No |
| 1 to 4 grabbers with stated limits and tests | The capability follows from the row above plus a fixed step. Packaged grab, carry and throw with ONE holder per object exists as a networked sample (Photon's Quantum Friendslop, section 2; second review). Several players holding one object, with stated limits and tests: NOT FOUND in one search | No as a capability, and no for one holder. Possibly for several holders, as a tested package |
| Set a body's state without waking it | Rapier (wake flag on every setter), Jolt (activation mode on `SetPositionAndRotation`), Box3D (`b3Body_SetAwake`; its transform setter has no flag) | No |
| An awake stack stays put when given rounded network states | Not documented or tested by anyone found; not tested by me | Unknown |
| Public network lab with re-runnable numbers | Neighbors exist (section 5a; second review): an open-source netcode playground whose checks print correction sizes under simulated latency for toy simulations; a networking library whose carry demo runs a real 3D engine under simulated latency, jitter and loss; an old 2D netcode workbench; cross-engine harnesses with no network. PUBLISHED, repeatable correction measurements for a physics engine under bad network conditions: NOT FOUND in ten searches | Only the published measurement; every other part exists |
| Debug drawing | Every engine listed | No |
| Rust with `forbid(unsafe_code)` in the core | Not checked for Rapier. UNVERIFIED | Unknown, and users may not care |

"Possibly" and "Unknown" mean only that I did not find it. Each such row is a hypothesis with a
disproving test in `docs/DECISIONS.md`. Sources for the API rows:
https://rapier.rs/docs/user_guides/rust/rigid_bodies/ ·
https://jrouwe.github.io/JoltPhysics/class_body_interface.html ·
https://github.com/erincatto/box3d/blob/main/include/box3d/box3d.h (all VERIFIED).

## 4. Unity physics backend API: current state

This matters because it decides whether a Unity developer could keep `Rigidbody` and `Collider`
components. VERIFIED unless marked.

- **It exists in the user's install.** `IUnityPhysicsBackendSystem.h` and a `PhysicsBackend`
  folder of command headers are present in Unity 6000.3.9f1 on this PC
  (`Editor/Data/PluginAPI/`). The interface has a single `Register` function that takes one entry
  point; Unity then sends numbered commands to it.
- **Unity staff (alexrvn, forum title "Staff") describe it** as available in 6.3 and later, as
  the internal protocol of the physics module with "no api guarantee", and an "expert" feature
  (posts 7 and 9, 2026-07-09). That it is a C++ plugin with headers is from his post 31 in the
  status thread below, the same day. A backend must implement the commands behind every
  supported component. The "Staff" title was confirmed in the fix run from the forum's own data
  for each post.
  https://discussions.unity.com/t/unity-needs-box3d/1730404
- **Selection bug.** A registered backend could not be selected because the editor chose the
  backend before loading native plugins (reported on 6000.3.25f1 and 6000.6.0f1; thread opened
  2026-10-05). The thread has four posts and no reply from staff.
  https://discussions.unity.com/t/iunityphysicsbackendsystem-a-registered-backend-can-never-be-selected-because-native-plugins-load-after-backendsystem-select-6000-3-and-6000-6/1738344
- **Fix status.** A staff post of **2026-09-15** (post 36; edited 2026-09-17, which is the date
  the first version of this file gave) says "this is fixed" in 7000.0a1, 6000.7.b2 and
  6000.6.3f1, with 6000.3 "in the works". The post is a direct reply to post 33 (2026-08-21), in
  which a user asks how to get a custom backend loaded before the editor applies the selected
  backend, because otherwise the backend reverts to none. The reply goes on to explain that in
  the editor modules initialize before native plugins. So the fix is for the load-order problem
  that the bug thread above describes. (Second review: the fix run first wrote that the post
  does not name the bug and called the link an inference. That was too cautious; I had read the
  post without the post it answers. Both posts are now read from the forum's own data.)
  Note the order: the bug thread above was opened three weeks after this post, on versions
  older than the fix. A user reports it still fails in 6000.7b2 when the backend comes from
  a package manifest. That staff post is the last one; users' later questions, the latest on
  2026-11-24, have no reply.
  https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988
- **Forum dates in this file.** In the first run, dates were read from the forums' raw text,
  which shows the time of the last edit. In the fix run the posting date of every quoted Unity,
  Unreal and Roblox forum post was read from the forum's own data. Three dates were wrong and
  are corrected: the post above, the first post of the status thread (PROBLEMS.md P18), and one
  Unreal thread (PROBLEMS.md P19). The others were right.
- **The brief is out of date about the community project.** `lge-ros2/unity-physics-backends` is
  no longer a stub. Its README (pushed 2026-12-01) says version 0.3.0 runs rigid bodies,
  colliders, joints, articulations, queries and events on PhysX 5.6.1, needs Unity 6000.6.3f1 or
  newer, and copies its library into `Assets/Plugins` because a backend inside a package "is not
  selectable by Unity (known issue)". It lists gaps: `Physics.IgnoreCollision` pairs are not
  forwarded to custom backends. Its Windows build "has not been run in a Windows editor yet".
  https://github.com/lge-ros2/unity-physics-backends
- **Havok for GameObjects**, once the first planned extra backend, is off the roadmap (staff,
  2026-07-09, same thread).

What this means for the roadmap (INFERENCE):
1. The phase 5 spike (G5.3) on the user's 6000.3.9f1 will most likely end in "registers but
   cannot be selected". A fair spike needs 6000.6.3f1 or newer installed next to it.
2. A backend is a C++ plugin that answers Unity's whole component protocol: bodies, shapes,
   joints, queries, events, materials, articulations. For this engine that is a large adapter over
   the C ABI and it breaks whenever Unity changes the protocol. It is not an "easy Unity package".
3. Without it, a developer who adopts this engine gives up Unity's physics components and every
   asset that expects them (PROBLEMS.md P24). box3d-unity answers this with its own component
   layer; this project would need one too.

## 5. Evidence for and against the planned position

Position under test (BRIEF section 4): co-op physics proven to behave under bad networks.

For:
- Vendors say plainly that Unity's built-in physics is expensive to re-simulate and that quality
  falls with ping (PROBLEMS.md P14, P17).
- The author of Epic's networked physics tutorial says its resimulation is not aimed at co-op,
  and that Unreal offers no client-authority option.
- Some Unity developers say they have outgrown built-in physics (P21).
- Nobody found publishes re-runnable network measurements.
- Added in the fix run: R.E.P.O.'s patch notes show grab bugs fixed as late as November 2026
  (P02) and clipping bugs in May 2026 (P16). The cause is not stated in them.
- Added in the fix run: the developers of LEGO Voyagers, a shipped two-player physics co-op
  game, say the physics-driven design made networking harder, and that fast objects could not be
  left to the physics engine (section 5a).
- Added in the fix run, corrected after the second review: Unity dropped its plan for a Havok
  backend for GameObject projects (section 4), so no second built-in engine is coming for them.
  Havok Physics for Unity itself is a package for ECS projects that builds on Unity Physics
  (its manual says so), so its withdrawal takes nothing away from GameObject projects. This is
  a weak reason at best.

Against:
- Photon already sells this outcome, with a deterministic physics engine, ragdolls, a cloud and
  support, to the same Unity developers. It sells it as a whole simulation framework, not as a
  physics library: the game's logic has to be written inside Quantum (section 2). Photon writes
  that the developers of the reference game were happy with their Photon-based setup; the
  studio's own quote on that page is about struggling (P01).
- Box3D covers the engine-side list on paper, comes from the author of Box2D, and has momentum.
  Its author calls it alpha software, it is at v0.1.0, and it has no public snapshot API yet.
- Unity's own stack offers stateless, deterministic physics with predicted networking, for ECS
  projects today.
- One project already names co-op rollback as its purpose (unified-box3d: created 2026-11-11,
  0 stars, written by AI by its own disclosure). Another builds a multiplayer framework with
  rollback and late join on a Box3D fork (the Colyseus author, who says he is not proposing the
  fork as a pull request).
- Added after the second review: Photon ships a playable, downloadable sample game of exactly
  this genre, with grab, carry and throw, draggable ragdolls and jointed props, already
  networked (Quantum Friendslop, section 2). A developer starting a co-op physics game on Unity
  can begin from it today.
- Added in the fix run: an open-source deterministic rollback framework with its own fixed-point
  physics exists for Unity and Godot (Klotho, section 2; README only, 89 stars).
- Added in the fix run, reworded after the second review: the LEGO Voyagers team shipped a
  physics co-op game on Unity's PhysX with Netcode for GameObjects. They say they did not chase
  perfect determinism, and advise others not to force it where it is not needed (section 5a).
  Limits of this as evidence: online play was added when the game was nearly finished, so the
  choice of physics engine was never open; and the statements are about how much
  synchronization a casual game needs, not about adopting an engine. With R.E.P.O. and Roadside
  Research that makes three shipped physics co-op games found, none of which is reported to
  have changed physics engine. All three accounts are hosted by a vendor of the tools they name.
- Half of the sourced problems (12 of 24) belong mainly to netcode, game code or integration,
  where this engine by design does nothing. (This is my own sorting of my own list and not a
  sample; with four borderline items counted as mixed it is 8 of 24. See the note under the
  summary in PROBLEMS.md.)
- "Set state without waking" and force-limited joints, the primitives behind two of the planned
  differentiators, are ordinary APIs in the engines compared (section 3).
- A new engine by an unknown author is the hardest thing to get a studio to depend on
  (INFERENCE). One forum poster argues that even Box3D needs "at least five, more likely ten
  years" before Unity should replace its built-in engine with it; the same poster notes that
  anyone can plug Box3D into a project today (P21).

The recommendation that follows from this is in `docs/DECISIONS.md` (D-001).

## 5a. Neighbors of the planned network lab

Rewritten in the fix run. The first version was written from keyword-filtered copies of two
pages a few minutes before the commit, and got both wrong. Every page named below, except
netcode-workbench and the two "smaller" items, was read in full on 2026-12-01. VERIFIED from each
project's own page unless marked.
- **Colyseus 0.18 Prediction Playground.** Twelve small labs, each isolating one netcode idea,
  each with a latency control and views of the framework's internals. **Its source is public**
  under the MIT license (https://github.com/colyseus/prediction-playground; created 2026-07-13;
  2 stars). The first version of this file called it private. The sentence about a private
  repository on the Colyseus page is about six separate premium demos (among them 3D air hockey
  and a platformer with rideable moving platforms), whose source is for sponsors.
  - The playground's README describes headless probes that check its claims from end to end
    under simulated latency, for example whether aimed shots register at 250 ms with lag
    compensation on and off.
  - Second review: the probes do measure. `scripts/probe-reconcile.mjs` (read in full) runs a
    lab at 200 ms of simulated latency, reads the drift average, the number of corrections and
    the largest correction from the lab's telemetry, and prints them beside each pass or fail
    line. So correction size is measured and printed, for a toy simulation. No table of results
    is published.
  - Second review: the fix run repeated the README's statement that a stand-alone clone does
    not install until Colyseus 0.18 is published. The README is out of date on that: the
    repository's `package.json` depends on published 0.18 packages, and the Colyseus page links
    a live playground. I did not run the install.
  - Limits for this comparison: the labs are tiny top-down simulations written for the purpose;
    it teaches one framework's netcode; it compares no physics engines.
  - The Colyseus netcode page names Rapier and one other engine only as examples of engines
    that can sit behind its prediction API. The first version of this file said "Physics
    through Rapier", which the page does not say.
  https://docs.colyseus.io/netcode
- **netcode-workbench** (MIT, 3 stars, last push 2021): a graphical console for debugging
  netcode algorithms, with simulated latency and packet loss, rollback and lockstep variants,
  downloadable logs, and a small 2D physics simulation. Open and re-runnable, dormant, 2D, no
  engine comparison. https://github.com/supertorpe/netcode-workbench
- **Physics Arena** (section 2): 11 engines, one command, step timing plus pass or fail checks of
  physical behavior. No network. No license.
- **js-headless-physics-benchmarks** (MIT, by the author of Colyseus; found in the fix run):
  nine engines for JavaScript and WebAssembly, among them Box3D, Rapier, Jolt, PhysX and Havok,
  timed on ten scenes in Node from one command, with a published results page. It measures the
  cost of stepping and of work around the step. No network. Its README warns that solver effort
  is not made equal between engines, so a faster step can partly mean less work done.
  https://github.com/endel/js-headless-physics-benchmarks
- **unity-netcode-benchmark** (found in the fix run): compares Unity netcode libraries (Fusion,
  Netick, FishNet, Mirror, Netcode for GameObjects, Mirage) on bandwidth and server CPU. It
  compares netcode libraries, not physics engines. Its README mentions no physics scenes and no
  bad-network conditions; its results are from 2023 and 2024.
  https://github.com/StinkySteak/unity-netcode-benchmark
- **A Jolt prediction and rollback showcase** (found in the fix run): one developer's side
  project, shown as a video at 300 ms of simulated latency, with the source published later. A
  demonstration with no measurements. https://github.com/jrouwe/JoltPhysics/discussions/1057
- **Lightyear** (found in the fix run; described too weakly there, corrected after the second
  review). A networking library for the Bevy engine, in Rust, with client prediction and
  rollback and an integration with the Avian physics engine. 1,243 stars. Bevy only.
  - One of its examples is titled as a carry demo: server-authoritative physics with objects
    that players carry (`examples/timeline_switch/README.md`, read in full). Its `Cargo.toml`
    enables Avian in 3D.
  - Every example client gets a simulated link by default
    (`examples/common/src/cli.rs`, line 212). The preset it uses is defined in
    `crates/io/link/src/conditioner.rs` as 100 ms latency, 15 ms jitter and 2% loss, halved per
    direction. That is close to the conditions D-002 proposes for its primary comparison.
  - So an open project already runs a real 3D physics engine under simulated latency, jitter
    and loss in a carry scene. It publishes no measurements, and its README reports none.
  - I read the demo's README and `Cargo.toml` in full, and looked up the preset and its use in
    the other two files. I did not build or run anything.
  https://github.com/cBournhonesque/lightyear
- Smaller: a rigid-body prediction and reconciliation sample for Unity's Netcode for
  GameObjects with videos at 200 ms delay
  (https://github.com/Apollo99-Games/Rigidbody-Network-Prediction-and-Reconciliation-for-Unity-NGO),
  and bevy_gaff, an unfinished rollback physics demo for Bevy
  (https://github.com/johanhelsing/bevy_gaff).
- A packaged carry system for Unity (corrected after the second review). Grab, carry and throw
  with one holder per object exists as a networked sample: Photon's Quantum Friendslop (section
  2). **Several players holding one object**, packaged and tested: NOT FOUND in one search (the
  first run's; the fix run ran no search aimed at it, although it first said it had).
- **LEGO Voyagers** (was UNVERIFIED; now VERIFIED, read in full in the fix run). An interview on
  Unity's blog, dated 2026-02-26, with the lead programmer and a programmer of this two-player
  physics co-op game, released 2025-09-15.
  - They added online play late in development, when by their own account the game was
    essentially finished, on Unity's Netcode for GameObjects and Relay. The article names NVIDIA
    PhysX; that this is Unity's built-in physics is a fair inference. This is the first source
    found that names the physics engine of a shipped co-op game. Because online play was a
    retrofit, the choice of physics engine was never open to them.
  - They say they did not chase perfect determinism: each client simulated physics locally and
    objects were nudged toward network updates.
  - For fast cases such as catapults they say physics alone was not reliable, so they used fixed
    trajectories and switched PhysX back on after landing.
  - Their hardest system was the brick attachment system, which they solved with host validation.
  - They say the physics-driven design made networking harder, and they advise others not to
    force full determinism where a game does not need it.
  - Read in both directions: the problem is real for a shipped game, and the team handled it in
    netcode and game code. What it does not show: anything about whether a studio would adopt a
    different physics engine, since that choice was not open (second review). It is an
    interview hosted by Unity, the vendor of the tools it names.
  https://unity.com/blog/light-brick-studio-lego-voyagers

What this does to the planned lab (rewritten after the second review): every part of the idea
exists somewhere in public.
- Latency controls with automated checks that read correction sizes exist, for toy simulations
  (the Colyseus playground).
- A real 3D physics engine running a carry scene under simulated latency, jitter and loss
  exists (Lightyear's carry demo, on Avian).
- Running many engines on shared scenes from one command and judging their physical behavior
  exists (Physics Arena).
**What was not found**, in ten searches and the pages above: anyone who **publishes** repeatable
correction measurements for a physics engine under bad network conditions, for one engine or
for several, or for the engines Unity developers actually use. That is much narrower than the
first version of this section said. It is still a NOT FOUND, which does not prove absence.

## 6. Not checked in this run
- Unity Physics (DOTS): whether its determinism holds across platforms; its license; its limits
  with joints and stacks. Havok's current features.
- The PhysX documentation cited is for SDK 5.4.1. Unity's built-in physics is an older PhysX
  and the current SDK is 5.9.1, so details may differ in both directions.
- Six links now redirect to new addresses (two Photon docs pages, three Unity manual pages and
  the Rigid IPC page). They still open.
- PhysX's own determinism options in 5.x.
- Photon Quantum: its prices and its pages on joints, CCD and shapes were read in the fix run
  (section 2), and the Friendslop sample's overview and architecture pages after the second
  review. Still not read: static colliders, the character controller, performance, settings,
  queries, the ragdoll set-up page, the 3.1 notes and the other game samples. Nothing of
  Quantum was run, and the Friendslop project was not downloaded.
- Lightyear: after the second review I read the carry demo's README and `Cargo.toml` in full,
  and, as targeted look-ups, the preset definitions in `conditioner.rs` and the lines of
  `cli.rs` that use them. Nothing was built or run, and its other examples were not opened.
- Klotho: only its README was read. How complete its 3D physics is, and whether any shipped
  game uses it, is not known.
- Not opened in the fix run although the searches listed them: two forum threads on rollback
  cost, a student report hosted by WPI, three small Rust physics crates with rollback or
  determinism features, and the game-engine pull requests that benchmark Rapier, Jolt and PhysX
  (PROBLEMS.md search log).
- Godot's physics and its Jolt integration; Bullet; MuJoCo. Not relevant to Unity users.
- Whether any closed, paid Unity asset offers a tested multi-grabber carry system.
