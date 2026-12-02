# Roadmap: 19 phases (0 to 18)

Locked file. Propose changes in `docs/research/BRIEF_CHANGES.md`.
One phase at a time. The next one starts only after I approve the current one.

| Milestone | Phases | At the end you have |
|---|---|---|
| A. Decide | 0 to 2 | A tested reason to build it, a full spec, and guardrails proven to work |
| B. Collide | 3 to 7 | Correct math, collision detection and level geometry, plus early Unity checks |
| C. Behave | 8 to 11 | Stable physics and a first Unity version another developer can try |
| D. Co-op | 12 to 14 | Joints, grabbing and netcode readiness: the main reason to use it |
| E. Ship | 15 to 18 | Fast, documented, shown, tried by others, released |

**If it gets too big, cut in this order:** the web part of phase 17; SIMD and threads in phase 15;
compounds; rope. **Smallest release worth publishing:** through phase 13, plus the packaging,
safety and quickstart parts of phase 16, labeled 0.x with netcode readiness marked unfinished.

## Every gate
- [E1] The report from my outside copy of the gate has no RED. Warnings are explained.
- [E2] All earlier tests still pass in debug and release.
- [E3] Every criterion of the phase maps to a named test, command or document section in NOTES.md.
- [E4] From phase 3: the save, restore and replay test covers every new piece of state.
- [E5] From phase 3: state hashes match on every CI platform. Missing platforms are listed.
- [E6] From phase 3: no heap allocation in `World::step()`.
- [E7] Hot-path changes have benchmarks with machine, command and raw output.
- [E8] Known limits are written down. README.md matches what exists, and each capability it lists names a passing test or benchmark.
- [E9] A gate review in a new session by another model says PASS (code phases, 2 onward).
- [E10] From phase 4: I opened the listed scenes. In every phase I can explain the main idea.
- [E11] I approve: tag and lock, following PROMPTS.md.

## Phase 0 — Research and problem validation (documents only)
Goal: decide whether the planned position solves real problems that are still open.
- [G0.1] Every source in PROBLEMS.md re-opened and labeled by strength; unsourced items resolved or kept marked.
- [G0.2] COMPARISON.md uses primary sources and covers every engine and package in BRIEF section 4.
- [G0.3] At most three differentiators, each with a measurable test and what result would disprove it.
- [G0.4] A go, change or stop recommendation on the position, in DECISIONS.md.
- [G0.5] Five short questions I can ask developers of co-op games.
- [G0.6] Brief challenged: every formula rederived; proposed changes in BRIEF_CHANGES.md.
- [G0.7] Every claim and link in PREWORK.md is re-opened, then confirmed, corrected or marked unverified.

## Phase 1 — Architecture, math and acceptance specs (documents only)
Goal: everything is specified before any code exists.
- [G1.1] ARCHITECTURE.md and MATH.md with derivations, data layout, step order, API and rejected options.
- [G1.2] A solver comparison plan with decision criteria fixed in advance.
- [G1.3] DETERMINISM.md lists every source of divergence and how each is handled or tested.
- [G1.4] NETCODE.md: snapshot contents, both networking models, and what the engine will not do.
- [G1.5] FFI.md: ABI rules, panic and error handling, lifetimes, coordinate conversion.
- [G1.6] ACCEPTANCE.md: every test in the required format with parameter ranges and a negative check.
- [G1.7] Every item in PROBLEMS.md maps to a feature and a test, or is explicitly out of scope.
- [G1.8] Benchmark plan with no invented numbers. A fresh-context review of all documents.

## Phase 2 — Scaffold and proof that the guardrails work
Goal: an empty project where cheating is already visible.
- [G2.1] The layout matches BRIEF section 12. Empty crates do not pretend to work. Format, lint and tests pass.
- [G2.2] `python tools/gate/selftest.py` passes completely on my machine.
- [G2.3] Inside Claude Code, an attempted edit of a locked file is really blocked by the guard.
- [G2.4] Each core crate has the required clippy.toml and forbids unsafe code; a HashMap added in a throwaway copy fails lint.
- [G2.5] CI runs format, lint and tests on Windows, Linux and macOS and builds wasm32, or says what is unavailable.
- [G2.6] `acceptance/Cargo.toml` already lists every core crate and phys_ffi as dev-dependencies.
- [G2.7] In `tools/comparison`, run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt. Record pass or fail with numbers in DECISIONS.md. A pass by an outside engine removes that differentiator.

## Phase 3 — Math, mass properties, bodies, integration, state
Goal: single bodies move correctly and identically everywhere.
- [G3.1] Math tests against an independent oracle.
- [G3.2] Mass properties of sphere, box, capsule, hull and compound against analytic or numerical integration.
- [G3.3] Free fall matches the integrator over many parameters; convergence test.
- [G3.4] Intermediate-axis flip; free-rotation momentum and energy drift within stated bounds.
- [G3.5] Fixed-step accumulator: same tick inputs, same hash at 30, 60, 144 and jittery host frame rates.
- [G3.6] State hash and first snapshot: save, restore, replay.
- [G3.7] One deterministic math module; hashes equal across the CI platforms.

## Phase 4 — Broad-phase, queries and a debug viewer
Goal: find every candidate pair, and see what the engine is doing.
- [G4.1] Pairs equal brute force on randomized moving scenes with large size ratios.
- [G4.2] Pair order is deterministic, including after restore.
- [G4.3] Ray and overlap queries equal brute force.
- [G4.4] Viewer with camera, spawn, pause, single step, AABB drawing and stats, using instancing and no physics code of its own.
- [G4.5] Going past the body or pair capacity gives the documented status and counters; nothing is left out without being reported.

## Phase 5 — Early Unity checks (needs Unity)
Goal: find integration problems while they are cheap, before the ABI grows.
- [G5.1] A Unity scene is driven by the native library; position, rotation and angular velocity round trips are tested, including handedness.
- [G5.2] A forced panic and bad handles return errors; the editor survives.
- [G5.3] Spike on Unity's physics backend API with the real Unity version: can a minimal native backend be registered and selected, what must it implement, which versions work. Evidence and a go or no-go in DECISIONS.md. A no-go is a normal result.

## Phase 6 — Narrow-phase for convex shapes
Goal: correct contacts between spheres, boxes, capsules and hulls.
- [G6.1] Every shape pair against an independent oracle: distance, depth and normal, including degenerate cases.
- [G6.2] Face and edge contacts produce correct multi-point manifolds with stable feature IDs.
- [G6.3] Non-convergence is detected and handled as specified; no endless loops.
- [G6.4] Far-from-origin and large size ratio cases, with limits stated.
- [G6.5] Shape casts and closest-point queries against the oracle.

## Phase 7 — Level geometry: static triangle meshes and compounds
Goal: real rooms and corridors work.
- [G7.1] Mesh collision against an oracle.
- [G7.2] Boxes, spheres and capsules cross triangle seams without bumps, with a stated bound.
- [G7.3] Compound contacts and mass properties.
- [G7.4] Static data is referenced by asset ID and content hash; a mismatch is an error.

## Phase 8 — Contact solver, friction and bouncing
Goal: objects behave like their physics.
- [G8.1] Throwaway prototypes run identical scenes; the solver is chosen with numbers in DECISIONS.md before the real one is written.
- [G8.2] Sliding sphere, rolling incline, box incline, friction isotropy, bounce, equal spheres and momentum, each over parameter ranges.
- [G8.3] Friction stays inside the cone with two tangents.
- [G8.4] Rolling and spinning resistance documented and tested both off and on.
- [G8.5] Negative checks: breaking friction, inertia or manifolds makes the matching tests fail.
- [G8.6] Going past the contact capacity gives the documented status; no contact is left out without being reported.

## Phase 9 — Islands, sleeping, stacks and big piles
Goal: the potato pile.
- [G9.1] 15-box stack bound with sleeping off and on.
- [G9.2] High mass ratio stacks, with the point where it fails reported.
- [G9.3] Wake rules, including a removed support.
- [G9.4] A 5,000-body pile settles with no NaN or explosion and bounded penetration. Step time while awake, step time asleep and memory used are measured separately.
- [G9.5] Sleep and warm-start state survive save and restore.

## Phase 10 — Continuous collision (anti-tunneling)
Goal: fast objects do not pass through things inside a documented envelope.
- [G10.1] Matrix of speed, size, thickness, angle and spin against static shapes and meshes: no pass-throughs inside the envelope.
- [G10.2] Fast dynamic against dynamic.
- [G10.3] Ghost-contact side effects measured and bounded.
- [G10.4] The envelope and behavior outside it are documented.
- [G10.5] Nothing depends on host frame rate.
- [G10.6] A slow body that gains speed inside a tick from a collision does not pass through a thin wall inside the envelope.

## Phase 11 — Unity alpha 0.1 (needs Unity)
Goal: the first version someone else can install.
- [G11.1] C ABI and header for the current features, with an ABI version.
- [G11.2] A fresh Unity project installs it by following only the README.
- [G11.3] Sample scenes: stacks, pile, thrown objects, a level mesh.
- [G11.4] Transforms are batched; I confirm per-frame C# allocation in the Unity profiler.
- [G11.5] How it coexists with Unity's own physics is documented.
- [G11.6] I invite outside developers. Feedback is recorded, or the absence of it.

## Phase 12 — Joints
Goal: joints that do not stretch apart or explode.
- [G12.1] Ball-socket, hinge, distance; cone and twist limits; motors; break force.
- [G12.2] Joint error under load at 10:1 and 100:1 mass ratios, measured, with limits stated.
- [G12.3] A ragdoll spawned overlapping a wall recovers with bounded speeds and joint error.
- [G12.4] Joint state survives save and restore.
- [G12.5] A body yanked by a joint next to a thin wall does not pass through inside the CCD envelope.

## Phase 13 — Co-op toolkit
Goal: grabbing and carrying that feel consistent.
- [G13.1] Same tick inputs, same hash at any host frame rate while grabbing, rotating and throwing.
- [G13.2] 1 to 4 grabbers, cooperating and opposing: force limits hold, no energy blow-up.
- [G13.3] A held object pushed into a wall at maximum force stays within the penetration limit.
- [G13.4] A ragdoll dragged through a doorway keeps joint error within bounds.
- [G13.5] Rope behavior, with limits stated.
- [G13.6] Character move-and-slide, including moving platforms if specified in ACCEPTANCE.md.
- [G13.7] Impact events in deterministic order, with no repeats from resting contact.
- [G13.8] The toolkit keeps no simulation state that snapshots miss.

## Phase 14 — Netcode readiness and the network lab
Goal: prove the engine works with multiplayer without containing any networking.
- [G14.1] Save, restore, replay across random histories with added and removed bodies and changed properties.
- [G14.2] Static assets are not copied into snapshots; sizes measured.
- [G14.3] Corrupt or hostile snapshot bytes return errors; fuzzed.
- [G14.4] Correction API: a resting body set to a resting state stays at rest.
- [G14.5] netlab runs two-player carry, rope and ragdoll with set latency, jitter and loss, in a rollback setup and a host-authoritative setup. Correction size and frequency are reported, including bad results. Anyone can re-run it with one command.
- [G14.6] Cost of re-simulating 5, 10 and 25 ticks at stated body counts. If too slow, say so and propose options.

## Phase 15 — Performance
Goal: faster without changing correctness.
- [G15.1] Profiles before any optimization.
- [G15.2] Each change has before and after numbers; state hashes are unchanged, or the change is versioned and approved.
- [G15.3] Thread count does not change results.
- [G15.4] Targets from BRIEF section 8 reported as met or missed.

## Phase 16 — Unity package and developer experience (needs Unity)
Goal: a developer can use it, debug it and report a bug.
- [G16.1] Full ABI with misuse tests; a C++ program using the header is compiled and run in CI.
- [G16.2] Record a session to a file and replay it bit-exact.
- [G16.3] Debug drawing in Unity: contacts, normals, islands, sleep, joint error.
- [G16.4] Clear errors and documented capacity limits.
- [G16.5] Quickstart, API docs and one sample per co-op feature.
- [G16.6] Binaries only for tested platforms; others listed as untested.

## Phase 17 — Showcase viewport and web preview
Goal: anyone can try it.
- [G17.1] Desktop showcase with all scenes and live draw calls, body counts and physics time.
- [G17.2] Web preview with body caps, running the same engine code; a shared scene gives the same hash natively and in wasm.
- [G17.3] No web limit changed the core or the ABI.

## Phase 18 — Outside beta and 1.0
Goal: release something honest.
- [G18.1] Outside developers tried it; their issues are triaged.
- [G18.2] Licenses, dependency list, version and ABI policy.
- [G18.3] Every public claim links to a test or benchmark.
- [G18.4] Release, with known limits on the front page.

## Later (separate approval)
Unreal plugin, heightfields, deformable denting.
