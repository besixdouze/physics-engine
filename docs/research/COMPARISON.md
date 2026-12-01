# Comparison: planned features against what exists

Phase 0, 2026-12-01. Every source was opened in this run unless a line says otherwise.
**VERIFIED** = I read it on the linked page today. **INFERENCE** = my conclusion.
**UNVERIFIED** = not opened or not confirmed. **NOT FOUND** = searched, found nothing; that does
not prove absence. Star counts and dates come from the GitHub API on 2026-12-01. Nothing here was
benchmarked by me; every speed number is the vendor's or author's own.

## 1. The short version

1. **Nothing engine-side in BRIEF section 4 is unique.** Cross-platform determinism, state save
   and restore, continuous collision, record and replay, Unity bindings, a C ABI from Rust,
   validation of untrusted snapshots and "physics for co-op rollback" each exist somewhere today.
2. **The field moved fast in the last six months.** Box3D was announced on 2026-06-30. By
   2026-12-01 it has Unity bindings at version 0.8.4, an Asset Store package, and at least three
   forks or ports that add rollback snapshots.
3. **What I did not find:** a public, re-runnable lab that reports measured numbers for how
   different 3D physics engines behave for carry, rope and ragdoll under stated latency, jitter
   and packet loss. NOT FOUND after three searches aimed at it (search log in PROBLEMS.md).
   **Close neighbors do exist** (section 5a): an interactive netcode playground with latency
   sliders, an older open netcode workbench with a 2D physics engine, and a cross-engine speed
   benchmark. The gap is the combination, not the idea.
4. **The Unity backend API is real but not ready on the user's Unity version** (section 4).

## 2. Engines and packages

| Name | License | Language | Maturity (VERIFIED) | Unity | Unreal |
|---|---|---|---|---|---|
| Rapier | Apache-2.0 | Rust | v0.36.1 (2026-10-04); since 2020; 6.2k stars | C bindings with a C# example; no package found | Same C bindings; no plugin found |
| Box3D | MIT | C17 | v0.1.0 (2026-06-30); author calls it "alpha software"; 6.8k stars | box3d-unity, Anvil (Asset Store) | Author's own game uses it inside Unreal; no public plugin found |
| box3d-unity | MIT | C# over Box3D | 0.8.4 (2026-11-21); "Status: early"; 285 stars | Yes, this is the package | No |
| unified-box3d | MIT | Odin port of Box3D | Created 2026-11-11; 0 stars; AI-written port, by its own disclosure | No (C API, Godot host) | No |
| Jolt | MIT | C++ | v5.7.0 (2026-11-14); used by Horizon Forbidden West and Death Stranding 2 | Community bindings, "work-in-progress", last push 2025-09 | Community plugins (UnrealJolt, 179 stars) |
| PhysX | BSD-3-Clause | C++ | SDK 5.9.1 tag (2026-10-27) | Built into Unity as an older version (4.1 per a third party) | Not Unreal 5's default |
| Unity Physics (DOTS) | Unity package terms (UNVERIFIED) | C# | Manual version 1.3 opened; built-in package from 6000.5 with a new direct solver (Unity staff) | Yes, for ECS projects only; predicted networking through Netcode for Entities | No |
| Havok for Unity | Commercial | C++ | Dropped from Unity plans from 6.3 on (Unity pricing page) | Ending | n/a |
| Chaos | Unreal EULA (UNVERIFIED) | C++ | Unreal's default; network resimulation "still experimental" | No | Built in |
| Photon Quantum | Commercial, free to develop, priced by concurrent users | C# | 3.1 stable (2026-11-26) | Yes, Unity only | No |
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
- C bindings ship in the repository, with an ABI check function, snapshot documentation and a C#
  interop example. https://github.com/dimforge/rapier/blob/master/bindings/c/README.md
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

**box3d-unity**. VERIFIED from its README and forum thread:
- All nine Box3D joints, ropes in the editor, character mover, debug drawing, a collision
  debugger, and determinism record and replay "For lockstep/rollback netcode and bug repro".
- Its own benchmark against Unity's PhysX: 10,000 raining spheres 1.84 ms against 6.70 ms.
  The author's numbers, not mine.
- Its author looked at Unity's backend API in August 2026 and called it "unstable, with bugs".
  https://discussions.unity.com/t/box3d-for-unity-c-bindings-for-erin-cattos-new-3d-physics-engine/1730144
- A Unity forum user wrote in July 2026 that there are "many Fable generated Box3D plugins for
  unity". One anonymous remark, but it matches what I found.

**Rollback snapshots on Box3D** (three separate efforts). VERIFIED:
- unified-box3d: whole-world save and restore by copying one memory arena, a portable image
  format, a state hash, and loading that is "safe on any bytes". Its own numbers on an
  i7-14700KF, 1,000 stacked boxes: step 240 µs, save 58 µs, restore 60 µs. It describes itself as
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
- These are commercial networking products with a cloud. In effect they already sell co-op
  physics that stays in sync (my summary, not their wording). They do not publish correction
  measurements that others can re-run (NOT FOUND).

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

**Physics Arena** (a public cross-engine benchmark tool). VERIFIED from its README: it runs
Box3D, Jolt and Bepu on shared scenarios, including a 10,000-box pile and a ragdoll tumble, with
timing charts and saved replays, from one command. 12 stars, no license file, last push
2026-10. It measures speed, not behavior under network conditions.
https://github.com/abyssmadeuspart/Physics-Arena

**Avian**: Bevy-only, uses the Parry library for collision, XPBD for joints. Not a competitor for
Unity users. Relevant as a second Rust example.

## 3. Planned features: who already has each one

| Planned feature (BRIEF) | Already offered by (VERIFIED) | Unique? |
|---|---|---|
| Cross-platform determinism | Rapier, Jolt, Box3D, Quantum. Unity Physics says "completely deterministic" (cross-platform UNVERIFIED) | No |
| Same result for any thread count | Rapier, Box3D ports (unified states it is tested) | No |
| Whole-state save and restore | Rapier; unified-box3d; Jolt with limits; Unity Physics avoids the need by keeping no cached state | No |
| Predicted physics with re-simulation in a shipping product | Netcode for Entities with Unity Physics; Photon Quantum; Photon Fusion's addon; Chaos (experimental) | No |
| Cross-engine comparison that anyone can re-run | Physics Arena, for speed | No, for speed |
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
| 1 to 4 grabbers with stated limits and tests | The capability follows from the row above plus a fixed step. A packaged, tested feature: NOT FOUND | No as a capability. Possibly as a tested package |
| Set a body's state without waking it | Rapier (wake flag on every setter), Jolt (activation mode on `SetPositionAndRotation`), Box3D (`b3Body_SetAwake`; its transform setter has no flag) | No |
| An awake stack stays put when given rounded network states | Not documented or tested by anyone found; not tested by me | Unknown |
| Public network lab with re-runnable numbers | Neighbors exist (section 5a): a closed-source netcode playground, an old 2D netcode workbench, a speed benchmark. Measured co-op scenarios across 3D engines: NOT FOUND | Possibly, narrowly |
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
  the internal protocol of the physics module with "no api guarantee", C++ only, and an "expert"
  feature. A backend must implement the commands behind every supported component.
  https://discussions.unity.com/t/unity-needs-box3d/1730404
- **Selection bug.** A registered backend could not be selected because the editor chose the
  backend before loading native plugins (reported on 6000.3.25f1 and 6000.6.0f1, 2026-10).
  https://discussions.unity.com/t/iunityphysicsbackendsystem-a-registered-backend-can-never-be-selected-because-native-plugins-load-after-backendsystem-select-6000-3-and-6000-6/1738344
- **Fix status, from staff on 2026-09-17:** fixed in 7000.0a1, 6000.7.b2 and 6000.6.3f1;
  "6000.3 is in the works". A user reports it still fails in 6000.7b2 when the backend comes from
  a package manifest. That staff post is the last one; users' later questions, the latest on
  2026-11-24, have no reply.
  https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988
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
- Epic says its resimulation is not aimed at co-op, and offers no client-authority option.
- Some Unity developers say they have outgrown built-in physics (P21).
- Nobody found publishes re-runnable network measurements.

Against:
- Photon already sells this outcome, with a deterministic physics engine, ragdolls, a cloud and
  support, to the same Unity developers. Developers of the reference game used Photon and were
  happy (P01).
- Box3D covers the engine-side list, comes from the author of Box2D, and has momentum.
- Unity's own stack offers stateless, deterministic physics with predicted networking, for ECS
  projects today.
- One project already names co-op rollback as its purpose (unified-box3d). Another builds a
  multiplayer framework with rollback and late join on Box3D (the Colyseus author).
- Half of the sourced problems (12 of 24) belong mainly to netcode, game code or integration,
  where this engine by design does nothing.
- "Set state without waking" and force-limited joints, the primitives behind two of the planned
  differentiators, are ordinary APIs in the engines compared (section 3).
- A new engine by an unknown author is the hardest thing to get a studio to depend on
  (INFERENCE). One forum poster argues that even Box3D needs "at least five, more likely ten
  years" before Unity should replace its built-in engine with it; the same poster notes that
  anyone can plug Box3D into a project today (P21).

The recommendation that follows from this is in `docs/DECISIONS.md` (D-001).

## 5a. Neighbors of the planned network lab

Found by searches run after the fresh-context review. VERIFIED from each project's own page.
- **Colyseus 0.18 "Prediction Playground"**: twelve small browser labs, each with a latency
  slider and views of the framework's internals, plus six playable prototypes, among them 3D
  air hockey where "everything is predicted" and a platformer with rideable moving platforms.
  Physics through Rapier. The source is in a private repository for sponsors. It teaches one
  framework's netcode; it does not publish measurements or compare engines.
  https://docs.colyseus.io/netcode
- **netcode-workbench** (MIT, 3 stars, last push 2021): a graphical console for debugging
  netcode algorithms, with simulated latency and packet loss, rollback and lockstep variants,
  downloadable logs, and a small 2D physics simulation. Open and re-runnable, dormant, 2D, no
  engine comparison. https://github.com/supertorpe/netcode-workbench
- **Physics Arena** (section 2): cross-engine, one command, speed only.
- Smaller: a rigid-body prediction and reconciliation sample for Unity's Netcode for
  GameObjects with videos at 200 ms delay
  (https://github.com/Apollo99-Games/Rigidbody-Network-Prediction-and-Reconciliation-for-Unity-NGO),
  and bevy_gaff, an unfinished rollback physics demo for Bevy
  (https://github.com/johanhelsing/bevy_gaff).
- A packaged, tested multi-player carry system for Unity: NOT FOUND in one search. A search
  result (not opened, UNVERIFIED) says LEGO Voyagers, a two-player co-op physics game, shipped
  on Unity's Netcode for GameObjects. If true it is one more game that did not need a new
  physics engine.

What this does to the planned lab: the idea of a latency-slider lab is not new. What would be
new is narrow: measured, repeatable numbers, several 3D engines side by side, and co-op
scenarios (carry, rope, ragdoll).

## 6. Not checked in this run
- Unity Physics (DOTS): whether its determinism holds across platforms; its license; its limits
  with joints and stacks. Havok's current features.
- The PhysX documentation cited is for SDK 5.4.1. Unity's built-in physics is an older PhysX
  and the current SDK is 5.9.1, so details may differ in both directions.
- Six links now redirect to new addresses (two Photon docs pages, three Unity manual pages and
  the Rigid IPC page). They still open.
- PhysX's own determinism options in 5.x.
- Photon Quantum's exact prices (the page did not load as text) and its physics limits.
- Godot's physics and its Jolt integration; Bullet; MuJoCo. Not relevant to Unity users.
- Whether any closed, paid Unity asset offers a tested multi-grabber carry system.
