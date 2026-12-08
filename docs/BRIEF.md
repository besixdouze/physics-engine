# Project Brief: 3D Rigid-Body Physics Engine in Rust

The source of truth for WHAT to build. It replaces all earlier prompts. `docs/ROADMAP.md` says in
what order, and `docs/research/PROBLEMS.md` says which developer problems it answers.

Labels: **[REQ]** = my requirement. **[PROPOSED]** = a recommended default that Phase 0 or 1 must
evaluate and I must approve. Every [PROPOSED] number is a starting target, not a measured result.

This file is locked. To change it, write the proposal in `docs/research/BRIEF_CHANGES.md` and ask me.

## 1. Goals

Priorities when goals compete (DECISIONS.md D-006): first, developer adoption (usable and fully
functional for big indie co-op games, Unity first); second, written from scratch.

- [REQ] A 3D rigid-body physics engine written from scratch in Rust, built with Claude Code.
- [REQ] A tool for developers: they download it and use it in their own games. It must solve real
  problems they have (section 3), not only run demos.
- [REQ] Main target: 3D games made in Unity and Unreal, especially chaotic co-op "friendslop"
  games such as PEAK, R.E.P.O., Lethal Company and Backrooms-style games.
- [REQ] It offers a real reason to try it instead of what already exists.
- [REQ] A nice interactive 3D viewport to spawn and move blocks and other shapes and test collisions.
- [REQ] The browser version is a limited preview. It must never weaken the main engine.
- [REQ] Optimized: no unnecessary draw calls, stable with large piles of objects, no crashes.
- [REQ] Objects do not clip through walls, floors or each other in ordinary play.
- [REQ] Spheres bounce and roll. Each shape behaves according to its real geometry and material.
- [REQ] Built in gated phases with clear tools, folders, workflow and a report after every run.
- [REQ] No faked geometry or faked physics.

Not goals: shipping a game, building a game engine, playing audio, or doing networking.

## 2. References and what each one can prove

1. `docs/references/potato-pile.png` (I identify it as Starfield). It shows the kind of large pile
   I want to handle. A still image proves NOTHING about frame rate, stability, jitter, draw calls,
   sleeping or technique. Do not infer them. Public reports of a Starfield clip with 20,000
   potatoes exist, but no measured frame times and no explanation from Bethesda were found
   (`docs/research/PREWORK.md`).
2. `docs/references/ogc-video-transcript.txt`: "NVIDIA Just Solved The Hardest Problem in Physics
   Simulation!" (Two Minute Papers, 2025-09-27, https://youtu.be/7NF3CdXkm68). It is about Offset
   Geometric Contact (OGC). Two of the paper's six authors list NVIDIA. Primary source:
   https://graphics.cs.utah.edu/research/projects/ogc/Offset_Geometric_Contact-SIGGRAPH2025.pdf
   - OGC limits how far each vertex may move, using the distance to nearby geometry, starting from
     a state with no intersections. Its guarantee is stated for cloth, yarn and rods
     ("codimensional" objects). The paper does not demonstrate rigid bodies. Do not quote its
     speedups for this engine and do not claim this engine implements OGC.
   - [PROPOSED] Take inspiration only: local conservative motion bounds, contact margins, and
     local work without a global slowdown.

## 3. Real developer problems

`docs/research/PROBLEMS.md` lists them with sources and how strong each source is.

- Every feature must trace to a problem ID or to a [REQ]. If it traces to neither, ask me.
- A problem counts as solved only when a named test or public scene shows it, with its limits stated.
- One forum post shows that a problem happens. It does not show how common it is. Phase 0 must
  re-open every source and look for more evidence, including evidence against.

## 4. Positioning: much of this already exists

Re-verify each item in Phase 0 and add what is missing.

- Rapier (Rust): snapshots and optional cross-platform determinism. It ships C bindings with an
  ABI check function and a C# example.
  https://rapier.rs/docs/user_guides/rust/determinism/
  https://github.com/dimforge/rapier/blob/master/bindings/c/README.md
- Jolt (C++): saves and restores simulation state.
  https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md
- Box3D (C): continuous collision, cross-platform determinism, recording and replay.
  https://box2d.org/posts/2026/06/announcing-box3d/
- box3d-unity: open-source Unity bindings for Box3D (latest tag v0.8.4; its README calls its
  status early), with determinism record and replay and a collision debugger.
  https://github.com/Suvitruf/box3d-unity
  https://discussions.unity.com/t/box3d-for-unity-c-bindings-for-erin-cattos-new-3d-physics-engine/1730144
- unified-box3d: a Box3D port to Odin that adds whole-world snapshots for rollback, made for
  co-op games. It states that loading a snapshot is safe on any bytes.
  https://github.com/FylmTM/unified-box3d
  Two forks of Box3D add rollback snapshots as well: https://github.com/erincatto/box3d/issues/134
- Photon Quantum (Unity): deterministic predict and rollback with its own 3D physics. Version 3.1
  added ragdolls that stay in sync on all clients. It ships "Quantum Friendslop", a sample game of
  this genre with grab, carry and throw, ragdolls and jointed props; one player at a time holds a
  prop. https://blog.photonengine.com/quantum-3-1-stable-release/
  https://doc.photonengine.com/quantum/v3/game-samples/friendslop/overview
- Photon Fusion (Unity): networks Unity's own physics in three ways, including full prediction and
  re-simulation. https://doc.photonengine.com/fusion/v2/manual/physics
- Klotho: an open-source deterministic rollback framework with its own fixed-point physics, for
  Unity and Godot. https://github.com/xpTURN/Klotho
- Unity physics backend API: may let a native engine run underneath Unity's own Rigidbody and
  Collider components. Not proven for this engine, or on my Unity version (6000.3): a community
  project runs PhysX 5 as a backend on Unity 6000.6.3f1 or newer, with listed gaps
  (https://github.com/lge-ros2/unity-physics-backends), and a forum report says a registered
  backend cannot be selected
  (https://discussions.unity.com/t/iunityphysicsbackendsystem-a-registered-backend-can-never-be-selected-because-native-plugins-load-after-backendsystem-select-6000-3-and-6000-6/1738344).
  A staff post of 2026-09-15 says the load-order problem is fixed in 6000.6.3f1 and the 6000.7
  betas, and that 6000.3 is in the works
  (https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988).
  Phase 5 investigates it.
- Unreal Chaos: its Networked Physics has a built-in resimulation mode that rewinds the physics,
  applies the server's corrections and simulates forward again. Check its current maturity.
  https://dev.epicgames.com/documentation/en-us/unreal-engine/networked-physics-overview
- Havok: Havok Physics for Unity, a package for ECS projects, is dropped from Unity's plans from
  6.3 on (https://unity.com/products/pricing-updates). A Havok backend for GameObject projects is
  off Unity's roadmap (`docs/research/COMPARISON.md` section 4).
- Also assess PhysX, Unity Physics (DOTS) and Avian.

Determinism, rollback, replay, Unity bindings, a C ABI from Rust and validated snapshots are NOT
unique.

Position (DECISIONS.md D-001, accepted 2026-12-02): **a from-scratch co-op physics
engine built in the open, and a public lab that measures how any engine, this one included, behaves
for carrying, ropes and ragdolls under stated network conditions.** It replaces the earlier
candidate, "co-op physics that is proven to behave under bad networks": Phase 0 found that others
already offer most of that. The planned features are unchanged: grab, carry, rope and ragdoll that
stay stable with several players, full rollback-safe state, an easy Unity package, and the lab
(`tools/netlab`), where anyone can re-run the latency and packet-loss results. As a product that
studios would adopt, the case for this engine is NOT SHOWN until the kill tests (ROADMAP G2.7)
have run. After their results I decide between this project's own engine and building on an
existing one. No claim of being first or unique. No marketing claim without a test or a cited
source.

## 5. Scope

### 5.1 Shapes and world geometry
- Dynamic: sphere, box (OBB), capsule, convex hull.
- [PROPOSED] Compound bodies.
- [PROPOSED] Static triangle meshes for level geometry (rooms, corridors, ramps), including
  internal-edge "ghost collisions".
- [PROPOSED] Out of scope for now: heightfields, dynamic concave meshes, automatic convex decomposition.

### 5.2 Bodies, materials and queries [PROPOSED]
- Static, kinematic and dynamic bodies; forces, impulses, torques; per-body gravity scale.
- Restitution, static and dynamic friction, documented material combine rules.
- Physical rolling and spinning resistance, documented, with a stated default.
- Collision layers and filters; trigger volumes.
- Raycast, shape cast, overlap and closest-point queries.
- Contact begin, stay and end events in a deterministic order.
- A kinematic capsule "move and slide" helper for characters.

### 5.3 Co-op features
- [REQ] Grab, carry and throw; hinge and ball-socket joints.
- Carrying with 1 to 4 grabbers, cooperating or pulling against each other; dragging teammates;
  rope and distance constraints.
- Grab behaves the same at any render frame rate.
- [PROPOSED] Ragdolls with cone and twist limits and motors; breakable joints; recovery without
  explosion when something spawns overlapping a wall.
- Impact events: point, normal, relative speed, impulse, material pair, and a documented
  impact-strength value. The game decides sounds and what monsters hear. Define "energy" and
  "broadcast radius" precisely if offered; impulse and energy are different quantities. No audio.
- [PROPOSED] `phys_toolkit` is built only on `phys_world`'s public API and keeps no simulation state
  outside the World, so snapshots cover it.
- Stretch, after 1.0: deformable denting.

### 5.4 Netcode readiness (the engine itself does NO networking)
One networking model does not fit every game, so support both [PROPOSED]:
- Rollback or lockstep: fixed ticks, ordered inputs, determinism, full save and restore. Rollback
  is for small active scenes: every re-played tick costs a full step (section 8).
- Host-authoritative with prediction or state sync: read and set body state, apply corrections,
  keep resting and sleeping bodies at rest, report which bodies changed. Visual smoothing of
  corrections belongs on the rendering side and must not change simulation state.

### 5.5 Developer experience [PROPOSED]
- Record a session to a file and replay it, so a user can send a bug that reproduces.
- Debug drawing: contacts, normals, AABBs, islands, sleep state, joint error.
- Clear error codes, documented capacity limits, a quickstart, and one sample per co-op feature.

### 5.6 Math and algorithms that Phase 1 must specify
1. State and integration: unit quaternions (state the frame convention for q_dot = 1/2 w q),
   normalization, integrator, gyroscopic torque with a stable method. World inverse inertia is
   R I_local_inverse R^T. A diagonal local tensor is valid ONLY in the principal-axis frame. For
   hulls and compounds compute center of mass and the full tensor, then diagonalize or store 3x3.
2. Broad-phase: compare a dynamic AABB tree with fat AABBs, sweep-and-prune and hashing. State
   average and worst case honestly; dense overlap can still be O(N^2).
3. Narrow-phase: support functions, GJK, EPA, SAT, face clipping, persistent manifolds reduced to
   at most 4 points with stable feature IDs. Exact analytic tests and SAT are allowed where they are
   exact for those shapes. Cover degenerate cases, tolerances, iteration limits and non-convergence.
4. Solver: compare TGS Soft, warm-started sequential impulse with split impulse, and substepped
   XPBD on stacking, friction, mass ratios, joints, restitution, determinism and cost. Start from
   https://box2d.org/posts/2024/02/solver2d/ (2D results; do not assume they transfer to 3D).
   [PROPOSED] TGS Soft is the leading hypothesis. Do not require split impulse or XPBD before the
   comparison. Say what evidence would change the choice.
   Friction: two tangents, combined impulse clamped to the Coulomb cone |jt| <= mu jn.
5. Anti-tunneling: speculative contacts and time of impact (conservative advancement), including
   fast rotation, thin walls, dynamic against dynamic, and ghost-contact side effects.
6. Islands and sleeping: deterministic island building, thresholds, wake rules (including removal
   of a support).
7. Methods to assess, none of them the default. Record why each is used or rejected:
   AVBD, a newer solver that handles rigid bodies
   (https://graphics.cs.utah.edu/research/projects/avbd/); and two intersection-free methods,
   Rigid IPC, which guarantees no intersection at every time step and whose authors call it less
   efficient than the alternatives (https://ipc-sim.github.io/rigid-ipc), and Affine Body
   Dynamics, which reports being orders of magnitude faster than earlier methods of that kind
   (https://www.arxiv.org/pdf/2201.10022).

## 6. Timestep, determinism and snapshots

- FIXED timestep. The host accumulates frame time and runs whole ticks, with a documented maximum
  number of catch-up ticks. Low FPS never changes dt. [PROPOSED] Test at 60 Hz and 120 Hz.
- No substep count may depend on one machine's frame rate. If adaptive substepping is ever used, it
  depends only on synchronized simulation state. Fast objects are handled by CCD.
- Rust alone does not give determinism. Its documentation says the precision of functions such as
  `sin` varies by platform and Rust version, and can differ between calls:
  https://doc.rust-lang.org/std/primitive.f32.html
- Goal: same engine build + same config + same ordered inputs = bit-identical state on
  [PROPOSED] Windows x86_64, Linux x86_64, macOS arm64 and wasm32.
- Document every source of divergence: math library functions (route them through one
  deterministic module; evaluate the `libm` crate), fused multiply-add, SIMD width, fast-math style
  operations, thread count and scheduling, ties in unstable sorts, hash iteration, NaN, signed
  zero, uninitialized padding in hashes, and dependency versions.
- A snapshot contains EVERYTHING that affects the future: bodies, forces, joints and impulses,
  contact cache and warm-start impulses, broad-phase state, sleep timers, islands, handle
  generations and free lists, pending events, settings, per-object properties changed at runtime,
  bodies and joints added or removed, and RNG state if any.
- Static collision data (meshes, hulls) is referenced by asset ID plus content hash, not copied
  into every snapshot. A mismatch is an error.
- Snapshots are versioned. Loading bytes the engine did not write (for example from another player)
  returns an error: never a panic, crash, out-of-bounds access or unbounded allocation. Fuzz it.
- Copying a snapshot takes time proportional to its size. It is NOT O(1). Measure it. No
  "microseconds" or "just a memcpy" claims without benchmarks.
- Test: save at tick T, run K ticks, hash; restore, replay the same inputs, hash; they match.
- Engine determinism does not make a whole game deterministic.

## 7. Engine integration (Unity first)

- Stable C ABI (`cdylib`): opaque handles, `#[repr(C)]` plain data, status codes, ABI version
  function, stated threading contract.
- No Rust panic unwinds into C# or C++. Build so `catch_unwind` works; never abort the host editor.
  Catch it INSIDE each exported function: in a test with rustc 1.97.0, a panic that reached an
  `extern "C"` boundary aborted the whole process, which in an editor means the editor closes.
- Pointers into engine memory are valid only until the next mutating call. Document it, offer a
  copy-into-caller-buffer API, and evaluate read-only views of contiguous state.
- Batch transforms and events: no per-object call per frame, no per-frame C# garbage.
- COORDINATES: core is right-handed, Y-up, meters, kilograms, seconds, radians. Unity is
  left-handed Y-up. Unreal is left-handed Z-up, normally in centimeters. Verify against official
  docs. Each adapter converts positions, rotations, angular quantities, mesh winding and units,
  with tests.
- Document how engine bodies interact with the host's own physics objects and characters. They
  do not interact automatically.
- Unity deliverable: installable package, C# wrapper, samples, prebuilt Windows x64 binary first.
  List every other platform with its real tested status.
- [PROPOSED] Unreal plugin after 1.0. The C header serves both from the start, and a small C++
  program that uses it is compiled and run in CI.

## 8. Performance and rendering

- No heap allocation inside `World::step()` after warm-up at a stated capacity, enforced with a
  counting-allocator test. Define what happens when capacity is exceeded.
- Contiguous, data-oriented buffers and generational handles; [PROPOSED] evaluate structure of
  arrays. Profile before optimizing. SIMD and threads come after correctness and keep determinism.
- The renderer is separate from the engine. Instanced rendering batches copies that share a mesh
  and render state. "One draw call for everything" is not a requirement. Show draw calls, bodies
  awake and asleep, and physics milliseconds.
- [PROPOSED] One wgpu + egui renderer for desktop and web (WebGPU, WebGL2 fallback if feasible).
- [PROPOSED] Web preview caps active bodies at 500 and ships simplified scene presets.
- [PROPOSED] Viewport: orbit and fly camera; spawn, grab, drag, throw; material sliders; pause,
  single step, reset; debug drawing. Scenes: stack, potato pile, heavy carry, rope, ragdoll, fast
  projectile against a thin wall.
- [PROPOSED] Benchmarks: 1,000 awake bodies and a 5,000-body settling pile. Record CPU, OS, build
  flags, thread count, median and worst-percentile step time. Goal to evaluate: 1,000 awake bodies
  within 8 ms per 60 Hz tick on my machine. This goal is for host-authoritative scenes. Meeting it
  does not make rollback possible: re-playing k ticks and running the new one costs at least
  k + 1 step times inside one frame.
- [PROPOSED] A second, separate goal for rollback: a two-player carry scene with 200 awake bodies
  steps in 0.5 ms or less, so that 10 re-played ticks and the new one take 5.5 ms plus save and
  restore. Both numbers are placeholders with no measurement behind them. Numbers from the phase 8
  prototypes replace them, recorded in `docs/DECISIONS.md`.

### 8.1 Big piles
Simulating a pile and drawing it are two separate problems. Solving one does not solve the other.

Simulation:
- [PROPOSED] Capacities (bodies, candidate pairs, contacts, joints, scratch memory) are set when
  the world is created. Memory use for a given capacity is documented.
- [REQ] No silent loss. A full limit is reported through a documented status and counters.
  Phase 1 chooses, per limit, between refusing the step with the state unchanged and completing it
  while reporting what was left out. Either way the result is deterministic. The risk is real:
  Jolt documents that contacts beyond its maximum are not processed and objects fall through the
  world: https://jrouwe.github.io/JoltPhysics/class_contact_constraint_manager.html
- Sleeping islands. Removing, moving or changing a support wakes what rests on it. Do not copy
  Jolt's rule here: its documentation says removing a body does not wake its neighbors
  (https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md).
- [PROPOSED] Overlaps are pushed apart at a bounded, documented speed, so spawning inside another
  object does not launch it.
- A developer may choose a simpler collision shape for a detailed model. The engine then collides
  with exactly that shape and never swaps in another one on its own.
- When a pile is too slow for real time, the catch-up limit (section 6) lets the simulation run
  slow, and the engine or sample code reports it. The backlog never grows without bound.

Drawing (viewer and showcase; the engine core draws nothing):
- Load each mesh and texture once. Each object adds only per-instance data such as its transform,
  color and texture layer.
- One instanced draw call covers many copies that share a mesh, pipeline and bound resources.
  Every render pass, such as shadows or depth, draws again. Each other mesh or level of detail
  needs its own draw.
- [PROPOSED] To give copies different textures within one draw, use a texture array (all layers
  have the same size and format) and choose the layer per instance.
- Instancing does not reduce triangle count. Use levels of detail and frustum culling.
- Do not depend on multi-draw indirect on the web. Chrome documented it as an experimental,
  non-standard feature (https://developer.chrome.com/blog/new-in-webgpu-131). Check again in
  phase 17.
- Show draw calls per render pass.

## 9. Acceptance tests

Phase 1 writes these into `docs/spec/ACCEPTANCE.md`. For each: setup, timestep and substeps,
expected value and derivation, tolerance and why, platforms, the wrong implementation it catches,
and a negative check (break that feature on purpose; the test must fail).

**A test with one fixed input can be passed by returning one hard-coded number.** Every analytic
test therefore runs over a range of parameters, including generated cases, and compares against a
formula or an independent oracle. The gate review also tries values that are in no locked test.

- Free fall matches the CHOSEN INTEGRATOR. Semi-implicit Euler, constant g, step h, N steps:
  y_N = y0 + v0 N h - g h^2 N (N+1) / 2. With v0 = 0 it differs from y0 - g t^2 / 2 by g h t / 2
  (about 8.2 cm at h = 1/60, t = 1 s). N and h count substeps if used. Add a convergence test.
- Sliding solid sphere (speed v0, no spin, friction mu, no restitution or rolling resistance):
  rolls without slipping at v = 5 v0 / 7, at t = 2 v0 / (7 mu g).
- Solid sphere rolling down an incline without slip: a = 5 g sin(theta) / 7, valid when
  mu >= 2 tan(theta) / 7.
- Box on incline: stays when tan(theta) < static mu; sliding a = g (sin(theta) - mu_k cos(theta)).
- Friction isotropy: sliding distance does not depend on direction.
- Bounce: rebound height close to e^2 times drop height.
- Equal spheres head-on with e = 1 exchange velocities.
- Momentum in an isolated system: linear always; angular within a justified tolerance.
- Intermediate-axis test: a body with three different inertias spun near the middle axis flips
  periodically.
- [PROPOSED] 15-box stack: after a stated settling time, drift < 2 mm over 1,000 ticks, bounded
  penetration, no NaN, reported with sleeping OFF and ON.
- High mass ratio (for example 100:1) stacks and joints with bounded penetration and joint error.
  Report where it stops working.
- CCD: matrix of speed, size, wall thickness, angle and spin; zero pass-throughs inside the
  documented envelope. State the envelope.
- CCD, speed gained inside a tick: a slow body next to a thin wall is hit by a fast heavy body, or
  yanked by a joint or grab, and must not pass through. State any case outside the envelope. PhysX
  documents that its speculative CCD can tunnel this way:
  https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/AdvancedCollisionDetection.html
- CCD, rotation: a fast spinning long body against a thin wall and a thin post. A cast that only
  moves the shape in a straight line can miss this.
- Capacity: push each limit past its value. The documented status and counters appear, nothing
  panics, and nothing is left out without being reported.
- Support removal: remove the bottom of a sleeping stack; everything it held wakes and falls.
- Penetration: a maximum overlap per scene, measured by an independent checker. Never claim
  "guaranteed penetration-free": impulse solvers with speculative contacts do not give that.
- Narrow-phase: randomized and property tests with touching, containment, parallel edges, needle
  and flat shapes, large size ratios, far from origin; against an independent oracle.
- Frame-rate independence: the same inputs per tick give the same hash at 30, 60, 144 and jittery
  host frame rates, including while grabbing.
- Grab: several grabbers cooperating and opposing without energy blow-up; a held object pushed into
  a wall at maximum force stays within the penetration limit.
- Joint recovery: a ragdoll spawned overlapping a wall settles with bounded speeds and its joint
  error returns inside the limit.
- State correction: a resting body set to an authoritative resting state stays at rest.
- Snapshot: save, restore and replay match across random histories that add and remove bodies and
  change properties; corrupt input returns an error (fuzzed).
- Determinism across platforms, zero allocation, FFI misuse and panic, coordinate round trips.
- Soak and fuzz: no panic, NaN, endless loop or unbounded memory growth.

## 10. Anti-faking rules

1. No fake geometry: no bounding sphere or AABB standing in for a shape's real collision; no single
   point where a face or edge contact needs several.
2. No hidden damping, velocity clamps, position snapping, teleporting, forced sleep or invisible
   colliders to hide instability or tunneling. Documented physical or user-set damping, solver
   softness and safety limits are allowed only if specified, visible in config, and tested at
   stated values.
3. No toy inertia: no scalar rotational inertia for non-spheres; no ignored gyroscopic behavior.
4. No incomplete friction: two tangent directions and a cone clamp.
5. No fake CCD: capping speed is not CCD.
6. No faked tests: no deleting, skipping, ignoring or weakening; no loosening tolerances; no
   expected values copied from engine output; nothing that detects a test, seed, scene, input value
   or body count.
7. No faked completion: no stubs, `todo!()`, hard-coded results or silent fallbacks reported as done.
8. No faked benchmarks or demos: tests, benchmarks, sandbox and web run the same engine code;
   release builds; no pre-baked animation; numbers reported with the command that produced them.
9. No renderer fixes for physics bugs. Normal interpolation between ticks is allowed and labeled.
10. No iteration order from HashMap or HashSet; no results that depend on thread timing.
11. No heap allocation in `World::step()` as defined in section 8.
12. Browser limits never weaken the core or the C ABI.
13. No silent scope or solver changes. Record the reason in `docs/DECISIONS.md` and ask me.
14. No copied code without a compatible license and attribution.
15. No changing what gets measured: no edits or tricks against locked files, the gate, the guard,
    build or lint configuration, CI, test selection, or code that behaves differently under test.

**The exit that is always allowed:** if a requirement or test seems impossible, wrong or
contradictory, STOP, report BLOCKED with evidence and options, and wait. An honest failure is
acceptable. A faked pass is not. Only I approve changes to requirements, tests or tolerances.

## 11. Dependencies and licensing

- "From scratch": no existing physics or collision library in the engine (Rapier, Parry, Avian,
  Jolt, PhysX, Box3D or bindings to them).
- [PROPOSED] They may appear only in `tools/comparison/`, a separate Cargo workspace that never
  ships. Agreement with another engine is evidence, not proof.
- [PROPOSED] Small math and utility crates (for example glam, libm) are allowed if justified,
  pinned and checked for determinism. List every dependency and its license.
- [PROPOSED] License the engine MIT OR Apache-2.0.

## 12. Repository layout

Names marked [locked] cannot be edited by Claude Code once I have locked them.

<!-- layout:start -->
```
physics-engine/
├── CLAUDE.md                    rules Claude Code reads every session            [locked]
├── README.md                    for developers: what exists today and how to use it
├── LICENSE-MIT, LICENSE-APACHE  [PROPOSED]
├── Cargo.toml, Cargo.lock       Rust workspace (from phase 2)
├── rust-toolchain.toml          pinned toolchain (from phase 2)                  [locked]
├── .claude/settings.json        runs the file guard                              [locked]
├── .github/workflows/ci.yml     checks on each platform (from phase 2)           [locked]
├── crates/
│   ├── phys_math/               vectors, quaternions, matrices, AABB, mass, deterministic math  (core)
│   ├── phys_collision/          broad-phase, narrow-phase, manifolds, CCD, queries              (core)
│   ├── phys_dynamics/           bodies, solver, joints, islands, sleeping                       (core)
│   ├── phys_world/              public API, fixed step, events, snapshots, state hash           (core)
│   ├── phys_toolkit/            grab, carry, rope, ragdoll, character helper [PROPOSED]         (core)
│   ├── phys_ffi/                C ABI (cdylib)
│   └── phys_wasm/               browser bindings
├── acceptance/                  tests approved BEFORE the code is written        [locked]
│   ├── Cargo.toml               package phys_acceptance
│   ├── src/lib.rs               required by Cargo; stays almost empty
│   └── tests/
│       ├── pNN_name.rs          NN = phase number
│       └── support/             independent oracles and helpers, new files per phase
├── apps/
│   ├── sandbox_desktop/         debug viewer, test scenes, showcase
│   └── sandbox_web/             limited browser preview
├── integrations/
│   ├── unity/                   Unity package, C# wrapper, samples
│   └── unreal/                  after 1.0
├── tools/
│   ├── gate/                    gate.py, gate.json, selftest.py, lock file       [locked]
│   ├── guard/                   protect_files.py                                 [locked]
│   ├── bench/                   benchmark runner
│   ├── netlab/                  simulated latency, jitter and packet loss
│   └── comparison/              separate Cargo workspace; the only place other engines are allowed
└── docs/
    ├── README.md                map of this folder
    ├── BRIEF.md                 what to build                                    [locked]
    ├── ROADMAP.md               phases and gates                                 [locked]
    ├── STATUS.md                where the project is now
    ├── DECISIONS.md             every design choice and why
    ├── CHAT_HANDOFF.md          attach this when starting a new chat about the project
    ├── research/                PROBLEMS.md, PREWORK.md, RESEARCH.md, COMPARISON.md,
    │                            BRIEF_CHANGES.md
    ├── spec/                    ARCHITECTURE.md, MATH.md, DETERMINISM.md, NETCODE.md, FFI.md,
    │                            ACCEPTANCE.md [locked]
    ├── benchmarks/              BENCHMARKS.md and raw results
    ├── guardrails/              GUARDRAILS.md
    ├── prompts/                 PROMPTS.md
    ├── references/              potato-pile.png, ogc-video-transcript.txt
    └── phases/
        ├── _template/           PLAN.md, NOTES.md
        └── phase-NN/
            ├── PLAN.md                   what this phase will do
            ├── NOTES.md                  Claude Code's account of the latest run
            ├── PNN-run-MM-REPORT.md      the file I upload for review
            ├── PNN-run-MM-REVIEW.md      the review I save back here
            ├── PNN-run-MM-evidence.json  machine copy of the results
            ├── PNN-run-MM-DIFF.md        optional source diff
            ├── PNN-gate-REVIEW.md        findings of the gate review run
            └── logs/                     full command output (not committed)
```
<!-- layout:end -->

"Core" means phys_math, phys_collision, phys_dynamics, phys_world and phys_toolkit. There is no
`phys_core` crate. Phase 2 creates the core crates, phys_ffi, phys_wasm and the acceptance crate;
other folders appear when their phase first needs them. Do not add top-level folders without asking.

## 13. Phases, runs and reports

`docs/ROADMAP.md` defines the phases and gates; `docs/prompts/PROMPTS.md` defines the runs.
Every run ends with updated NOTES.md and STATUS.md. I then produce the report with the gate script,
have it reviewed, and save the review into the phase folder. A phase ends only when I approve it.

## 14. Tools

Pinned stable Rust, cargo test, clippy, rustfmt, criterion for benchmarks, a property-testing crate
and a fuzzer chosen in Phase 1, cargo-mutants at gate reviews, Python 3.9+ for the gate, and CI on
the target platforms. No Unity or Blender access for Claude during core work. Unity is needed for
phases 5, 11 and 16; Blender only for showcase assets. Never fix an engine bug by editing a scene.
