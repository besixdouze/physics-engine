# Research done before Phase 0 (Claude chat, 2026-12-01)

Input for Phase 0, not a finished result. Pages were read through web tools that return excerpts
or summaries, so Phase 0 must open each link itself (gate G0.7).

Labels: **SOURCE** = the linked page says it. **TESTED** = run in a Linux sandbox.
**INFERENCE** = my conclusion. **NOT FOUND** = this search did not find it, which does not prove it
does not exist.

## 1. The NVIDIA video and clipping

- SOURCE: https://youtu.be/7NF3CdXkm68 is "NVIDIA Just Solved The Hardest Problem in Physics
  Simulation!" by Two Minute Papers, 2025-09-27.
- SOURCE: the paper is Offset Geometric Contact (SIGGRAPH 2025) by Chen, Hsu, Liu, Macklin, Yang
  and Yuksel. Chen lists the University of Utah and NVIDIA; Macklin lists NVIDIA.
  https://graphics.cs.utah.edu/research/projects/ogc/Offset_Geometric_Contact-SIGGRAPH2025.pdf
- SOURCE: the guarantee is stated for codimensional objects (cloth, yarn, rods). Rigid bodies are
  not demonstrated (the paper's keyword list does include "rigid body"). Volumetric bodies are
  handled only partly; in a cloth-on-body test, body against cloth penetration can occur.
- SOURCE: each vertex gets a movement limit from its distance to nearby geometry, and movement
  past it is cut back. The start must have no intersections. High speed with few collisions can
  need more iterations and be slower than the earlier method (IPC).
- SOURCE: on the project page, the 50-layer cloth scene takes 6.3 ms on average (11.5 ms at most)
  per time step on an RTX 4090. The paper uses a 1/1200 s step there, so one step is not one
  game frame. https://graphics.cs.utah.edu/research/projects/ogc/

## 2. Rigid bodies and clipping

- SOURCE (PhysX 5.4.1 docs): contacts start when shapes come within a "contact offset". Sweep CCD
  is best-effort, runs a limited number of CCD substeps and drops leftover time. Speculative CCD
  can still let objects tunnel, for example when the solver speeds a body up so much that it
  passes an object within that step.
  https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/AdvancedCollisionDetection.html
- SOURCE (Jolt docs): the default motion mode is discrete, so small fast objects can tunnel. Its
  linear cast option can still miss fast-rotating long objects.
  https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md
- SOURCE (Jolt settings docs): too large a speculative contact distance causes ghost collisions.
  https://jrouwe.github.io/JoltPhysics/struct_physics_settings.html
- SOURCE: Rigid IPC (2021) guarantees intersection-free states at every time step, and its authors
  call it less efficient than the alternatives. https://ipc-sim.github.io/rigid-ipc
- SOURCE: Affine Body Dynamics (2022) reports intersection-free motion, with timings comparable to
  or better than leading rigid-body libraries in its tests. It treats bodies as very stiff
  "affine" bodies. https://www.arxiv.org/pdf/2201.10022
- SOURCE: AVBD (2025) is a newer solver for hard constraints and stacking, rigid bodies included.
  A no-penetration guarantee was NOT FOUND (the paper was not read in full).
  https://graphics.cs.utah.edu/research/projects/avbd/
- INFERENCE: the realistic promise for this engine is "no pass-through inside a tested envelope,
  and measured maximum overlap", not "never clips". A guarantee would mean a barrier method, which
  is a different and harder engine design. Phase 1 should say why it takes or rejects that path.

## 3. Big piles (the potatoes)

What is reported:
- SOURCE: a player spawned 20,000 potatoes with console commands on PC. The article says the player
  admitted that Starfield could not handle 100,000. It gives no frame rates.
  https://www.techspot.com/news/100042-see-starfield-physics-engine-handle-20000-potatoes-stuffed.html
- SOURCE (a forum copy of an IGN article, not the original): one developer commented that the
  frame rate did not drop substantially; another guessed at a newer Havok version or a special
  optimization for bulk objects; a third asked whether lower potatoes are merged. The page says
  none of the quoted developers claims to know Starfield's code.
  https://sameteem.com/threads/starfields-giant-pile-of-20-000-potatoes-explained-by-game-developers.23764/
- A fan site reports a drop from 30 to about 20 fps. This is weak evidence.
  https://starfieldportal.com/article/starfield-player-hoards-20k-potatoes-and-proves-game-physics
- NOT FOUND: any statement from Bethesda on how the potatoes are simulated or drawn. "Starfield
  uses instancing and sleeping" is a reasonable guess, not a known fact.

How this engine can approach it (INFERENCE; the rules are in BRIEF 8.1):
- Drawing: the potato mesh and textures are loaded once. If every copy uses the same mesh, level
  of detail and pipeline, one instanced draw call per render pass draws them all. A 3x4 float
  transform is 48 bytes, so 20,000 of them are 960,000 bytes (about 0.96 MB).
- Triangles still add up. Example: 20,000 copies of a 500-triangle mesh are 10 million triangles
  per pass.
- Simulation: instancing does nothing for it. It needs a broad-phase, cheap collision shapes,
  sleeping, preallocated memory, a defined result when a limit is full, and measured step times.
- SOURCE (Jolt): whole islands sleep, and removing a body does not wake its neighbors there.
  https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md
- SOURCE (Jolt API docs): contacts beyond the maximum are not processed and objects fall through.
  https://jrouwe.github.io/JoltPhysics/class_contact_constraint_manager.html
- SOURCE: Chrome introduced multi-draw indirect as an experimental, non-standard WebGPU feature.
  Whether that has changed since was not checked. https://developer.chrome.com/blog/new-in-webgpu-131

## 4. Claims from the planning chat with Gemini

| Claim | Finding |
|---|---|
| Rust's strictness lets you build a 100% deterministic engine | Wrong reason. SOURCE: Rust says math function precision varies by platform and version. https://doc.rust-lang.org/std/primitive.f32.html Determinism must be designed and tested |
| Neither Unity PhysX nor Unreal Chaos can natively rewind physics for multiplayer | Too broad. SOURCE: Unreal documents a resimulation mode that rewinds and re-simulates. That page describes server-corrected resimulation, not deterministic lockstep. Unity was not re-checked here. https://dev.epicgames.com/documentation/en-us/unreal-engine/networked-physics-overview |
| A panic unwinding across `extern "C"` is undefined behavior | Out of date. TESTED, rustc 1.97.0: the process aborted (exit code 134). Caught inside the function, it returned an error code. Catching is still required |
| Snapshot and restore are a `memcpy` in microseconds, "O(1)" | Not O(1): copying grows with size. No time has been measured for this engine |
| Starfield uses GPU instancing and aggressive sleeping | NOT FOUND, see section 3 |
| 5,000 blocks in one draw call | Only for copies sharing a mesh and render state, and per render pass |
| The video's method is the model for anti-clipping | It targets cloth, yarn and rods, see section 1 |
| Speculative contacts plus CCD mean objects never tunnel | Too strong, see section 2 |
| Substepped XPBD or TGS keeps stacks and grabbed objects "rock-solid" | Unproven. BRIEF 5.6 requires a comparison first |
| Extra substeps when one player's frame rate drops | Breaks determinism: players would simulate different steps (BRIEF 6) |
| Free-fall test `y0 - g t^2 / 2` | Must match the integrator. Semi-implicit Euler at 60 Hz differs by about 8.2 cm after 1 s |
| GJK and EPA are mandatory for boxes | Exact SAT and analytic tests are also valid (BRIEF 5.6) |
| Passing phase tests stops the "pretty renderer over broken math" trap | Not enough. TESTED earlier: one hard-coded value passed a single-input test (GUARDRAILS) |
