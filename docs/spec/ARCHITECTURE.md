# Architecture

Phase 1, written 2026-12-02. **Status: proposed.** No engine code exists. Signatures below
are a specification, not code that was compiled. Rust is not installed on this PC.

**Path A or Path B is not decided** (D-005: you decide after the G2.7 kill tests). This
document specifies an own engine, as Path A needs. Section 12 lists what would be unused
under Path B. Nothing here is a reason to prefer A.

## 1. Crates and the direction of dependencies

```
phys_math  <--  phys_collision  <--  phys_dynamics  <--  phys_world  <--  phys_toolkit
                                                              ^                 ^
                                                              +---- phys_ffi ---+
                                                              +---- phys_wasm --+
```

An arrow points at what a crate may use. Nothing points the other way, and nothing skips
`phys_world` to reach inside it.

| Crate | Holds | May depend on |
|---|---|---|
| `phys_math` | `Vec3`, `Quat`, `Mat3`, `Aabb`, mass properties, the deterministic math module | nothing |
| `phys_collision` | shapes, mesh and hull assets, broad-phase, narrow-phase, manifolds, time of impact, query algorithms | `phys_math` |
| `phys_dynamics` | body data, constraint rows, the solver, joints, islands, sleeping | `phys_math`, `phys_collision` |
| `phys_world` | `World`, handles, the fixed step, commands, events, snapshots, the state hash, errors | the three above |
| `phys_toolkit` | grab, carry, rope, ragdoll builder, character helper | `phys_world` **public API only** |
| `phys_ffi` | the C ABI (`cdylib`), handle registries, panic catching | `phys_world`, `phys_toolkit` |
| `phys_wasm` | browser bindings | `phys_world`, `phys_toolkit` |

- **Third-party crates in the five core crates: none [PROPOSED].** The math is small and
  must be bit-identical everywhere, so it is written here (`DETERMINISM.md` rule 1). BRIEF
  section 11 allows `glam` and `libm` "if justified"; I do not see the need. The `libm`
  crate's default features turn on architecture-specific routines (VERIFIED, its
  `Cargo.toml`, opened 2026-12-02), which is the opposite of what the core needs.
- Outside the core: `acceptance` uses a property-testing crate (`proptest`, MIT OR
  Apache-2.0, VERIFIED) as a dev-dependency; fuzzing uses `cargo-fuzz` (nightly only,
  VERIFIED), so it lives outside the pinned workspace build; benchmarks use `criterion`
  (BRIEF section 14). The renderer's crates never enter the core.
- Core crates keep `#![forbid(unsafe_code)]` and the gate's `clippy.toml` (CLAUDE.md).
  `phys_ffi` needs `unsafe` for raw pointers and is not a core crate.

### 1.1 Does `phys_toolkit` exist as a separate crate? Yes [PROPOSED]

- **Why separate.** Gate G13.8 says the toolkit keeps no simulation state that snapshots
  miss. As a separate crate that can only call `phys_world`'s public API, it has no way to
  reach or add hidden engine state: the compiler enforces half of the gate. It also proves
  the public API is enough to build co-op features on, which is the point of the product.
- **What makes it possible.** Everything the toolkit needs to remember lives in the world
  as ordinary bodies and joints. Grab is the core's grab joint (`MATH.md` 11.5); its target
  and force limit are joint state. A rope is one distance joint. A ragdoll is a builder
  that creates bodies and joints and returns their handles. The character helper is a
  function that recomputes everything from the world each tick (`MATH.md` 15).
- **Rule.** Toolkit types hold handles and constant settings only. No `static`, no
  interior mutability, no cache. Test: AT-13-08 drops and rebuilds every toolkit object
  mid-run.
- **Cost.** The grab joint and the distance limit must be core joint types, not toolkit
  inventions. That is the right place for them anyway: they must be in snapshots.
- **Rejected:** merging it into `phys_world` (the boundary would be a convention, not a
  compiler error); making it a module of `phys_dynamics` (same, and game-specific code in
  the solver crate).

## 2. Ownership: who holds what

- `World` owns every array. There are no references between objects, only indices and
  handles. There is no global state anywhere in the core.
- **Assets** (convex hulls, triangle meshes) are immutable once built. A world holds a
  table of the assets registered with it: ID, content hash, data. Shapes refer to a table
  slot. Assets are not copied into snapshots (`NETCODE.md` 4).
- Several worlds can exist in one process and share nothing.

## 3. Handles

- `BodyHandle`, `ShapeHandle`, `JointHandle`: separate types, each a `u64` =
  `generation << 32 | index`. Generation 0 is never issued, so the value 0 means "none".
- A handle is valid when its index is in range and the slot's generation equals the
  handle's. Using a stale or foreign handle returns `InvalidHandle`. It never panics.
- **Slots never move.** Destroying an object bumps the slot's generation and pushes the
  index on that kind's free list (last in, first out). Creating pops the free list, or
  takes the next unused index.
- The free lists and generations are in the snapshot. Two peers that apply the same
  create and destroy calls in the same order get the same handles.
- A slot whose generation reaches `u32::MAX` is retired and never reused; a counter
  reports retired slots.

## 4. Data layout

### 4.1 Arrays

Plain arrays indexed by slot, sized once from the capacities (section 8).

| Array | Per entry | Notes |
|---|---|---|
| body, hot | position, orientation, linear and angular velocity, inverse mass, inverse principal moments, flags | what the solver touches |
| body, cold | force and torque sums, principal-frame rotation, centre-of-mass offset, gravity scale, damping, sleep timer, list heads, user tag (`u64`), generation | touched rarely |
| shape | kind, size data or asset slot, local pose, material, filter, body index, enlarged AABB, generation | one broad-phase entry each |
| joint | kind, body indices, local anchors and axes, limits, motor and grab targets, accumulated impulses, flags, generation | |
| manifold (two buffers: last tick, this tick) | key, normal, pair material values, 1 to 4 points: local anchors, separation, feature ID, accumulated normal and tangent impulses | sorted by key |
| pair scratch | key | rebuilt each tick |
| event | kind, key or handles, payload | sorted (`MATH.md` 13.1) |
| broad-phase tree nodes | box, children, parent, height | derived data |

- The hot and cold split and "arrays of small structs" are the starting point. Moving to
  one array per field (BRIEF section 8's "structure of arrays") is a Phase 15 question,
  decided by profiles, with state hashes required to stay the same.
- **Order of processing is always ascending slot index or ascending key.** Awake bodies
  are an index list in ascending order. Nothing is ever iterated in hash-table or pointer
  order; there are no hash tables in the core.
- Last tick's manifolds are matched to this tick's by walking both sorted lists together.
  No map.
- Layout arithmetic from the field lists (check script N; **not a measurement**): a body
  record is 156 bytes, a shape record 128, a four-point manifold 248. 5,000 bodies with one
  shape and three manifolds each come to about 5.1 MB. G9.4 and G14.2 measure the
  real figures.

### 4.2 `f32`, and how far from the origin

All state is `f32`. The gap between neighbouring `f32` values is 0.06 mm at 1 km,
0.24 mm at 4 km and 0.49 mm at 8 km (check script L). `LINEAR_SLOP` is 2 mm. So:
**documented working range: within 4 km of the origin** [PROPOSED], tested at 4 km
(AT-06-04). Beyond it the engine still runs; contacts get visibly noisier, and the README
says so. Contact maths works in each pair's local frame (`MATH.md` 6.10), which removes the
worst of it. A game with a larger world shifts its origin; the API has
`World::shift_origin` for that (an ordinary, snapshotted state change).

## 5. One tick: the step order

`World::step()` advances exactly one fixed tick. It takes no time argument.

**Between ticks** the host calls commands: create, destroy, set state, apply force, set
joint targets. Each takes effect at once, in call order. The sequence of commands and
ticks is the input stream; determinism is defined over it (`DETERMINISM.md` 1). A command
that moves a shape updates its broad-phase entry in the same call.

**Inside `step()`:**

| # | Stage | Reads | Writes |
|---|---|---|---|
| 0 | Checks: world not poisoned; floating-point environment as expected (FFI only) | | |
| 1 | **Find pairs** from the enlarged boxes, and from the motion boxes of moving kinematic shapes, which are built here as scratch (`MATH.md` 5.3) | trees, shapes, kinematic poses and velocities | pair scratch, motion-box scratch |
| 2 | **Narrow-phase** for each pair, in key order; copy impulses from last tick's manifold with the same key and feature ID. In the same walk, carry over unchanged the manifolds of pairs that are not in the pair list because their bodies sleep (`MATH.md` 12) | shapes, poses, last manifolds | **next** manifold buffer |
| | *If the pair scratch or the manifold buffer is too small: stop here. Nothing that is state has been written. Return `CapacityExceeded` with the kind and the count needed (section 8).* | | |
| 3 | **Commit:** swap manifold buffers | | manifolds |
| 4 | **Islands and waking** (`MATH.md` 12). A wake adds no pairs: the woken bodies' carried manifolds are solved in this tick | manifolds, joints | awake list, sleep flags |
| 5 | **Solve** (`MATH.md` 8.5): prepare; substeps of velocities, warm start, joints, contacts, positions, relax; restitution; store impulses | | bodies, manifolds, joints |
| 6 | **Refit, then sweep:** give every awake dynamic shape the box of its motion in this tick (`MATH.md` 5.2), in ascending shape index; then sweep (`MATH.md` 10.2) | start-of-tick and end-of-tick poses, this tick's manifolds, stage 1's motion boxes | shapes, trees, body poses |
| 7 | **Sleep** timers and decisions | bodies | sleep state |
| 8 | **Finish:** refit the boxes of kinematic shapes and of bodies the sweep moved; build and sort events; clear force sums; check every awake body's state is finite; tick counter + 1 | | shapes, trees, events |

- Stages 1 and 2 only read state and write scratch. That is what makes "refuse the step,
  state unchanged" possible without copying the world first.
- Stage 6 refits before it sweeps (changed in the fix run for review finding R3,
  unreviewed). The first text refitted only at stage 8, so the sweep read boxes that were
  a tick old and could miss a shape that had moved more than `AABB_MARGIN`.
- After stage 3 nothing can run out of room: every later buffer is sized for the worst
  case from the capacities when they are set (solver rows from the manifold capacity,
  events from manifolds and joints, tree nodes from shapes).
- If stage 8 finds a non-finite value the step returns `NonFinite` and the world is
  poisoned (section 7). That should never happen with valid input; it is a bug report,
  not a normal path.
- No stage allocates (E6). No stage reads a clock, a random source or a thread ID.
- Stages are fixed. Threads (Phase 15) may split the work inside a stage, never reorder
  stages or change the order results are merged in (`DETERMINISM.md` rule 6).

## 6. Public API of `phys_world` (shape of it; names may change in the Phase 3 plan)

```rust
// World
World::new(config: &WorldConfig) -> Result<World, PhysError>
world.step() -> Result<StepReport, PhysError>            // one fixed tick
world.reserve(kind: CapacityKind, count: u32) -> Result<(), PhysError>   // may allocate; only between ticks
world.capacity(kind) -> u32;  world.in_use(kind) -> u32
world.tick() -> u64;  world.config() -> &WorldConfig
world.shift_origin(offset: Vec3) -> Result<(), PhysError>
world.rebuild_broadphase()                                // changes no result (AT-04-02)

// Assets
world.register_hull(id: AssetId, points: &[Vec3]) -> Result<AssetHash, PhysError>
world.register_mesh(id: AssetId, vertices: &[Vec3], triangles: &[[u32; 3]]) -> Result<AssetHash, PhysError>

// Bodies and shapes
world.create_body(desc: &BodyDesc) -> Result<BodyHandle, PhysError>
world.destroy_body(h) -> Result<(), PhysError>            // wakes what touched it
world.create_shape(body, desc: &ShapeDesc) -> Result<ShapeHandle, PhysError>
world.destroy_shape(h) -> Result<(), PhysError>
world.body_state(h) -> Result<BodyState, PhysError>       // position, rotation, velocities, asleep
world.set_body_state(h, state: &BodyState, wake: WakeMode) -> Result<(), PhysError>
world.apply_force(h, force, at_point) / apply_impulse / apply_torque -> Result<(), PhysError>
world.set_body_type / set_gravity_scale / set_damping / set_enabled / set_bullet(...)
world.set_shape_material / set_shape_filter(...)

// Joints
world.create_joint(desc: &JointDesc) -> Result<JointHandle, PhysError>
world.destroy_joint(h);  world.set_joint_target(h, target: &JointTarget);  world.joint_state(h) -> JointState

// Batches (no per-object calls per frame)
world.copy_body_states(out: &mut [BodyStateOut]) -> Result<u32, PhysError>   // ascending index
world.copy_changed_bodies(out: &mut [BodyHandle]) -> Result<u32, PhysError>  // moved, woke, slept or set since last call; clears the list. The list is not state (NETCODE.md 3)
world.events() -> &[Event]                                 // this tick's, in the documented order
world.touching_pairs() -> impl Iterator                    // "stay", in key order

// Queries (read only)
world.ray_cast(ray, filter) -> Option<RayHit>;  world.ray_cast_all(ray, filter, out: &mut [RayHit]) -> u32
world.overlap(shape, pose, filter, out: &mut [ShapeHandle]) -> u32
world.shape_cast(shape, pose, motion, filter) -> Option<CastHit>
world.closest_point(shape, pose, filter, max_distance) -> Option<ClosestHit>

// State
world.state_hash() -> u64
world.save_rollback(into: &mut RollbackSnapshot)           // in-process only; buffers reused
world.restore_rollback(from: &RollbackSnapshot) -> Result<(), PhysError>
world.write_image(out: &mut [u8]) -> Result<usize, PhysError>     // portable, versioned
World::read_image(bytes: &[u8], assets: &AssetTable, config_limits) -> Result<World, PhysError>

// Debug (read only; never needed for correctness)
world.debug_contacts() / debug_islands() / debug_aabbs() / debug_joint_errors() / counters()
```

- Every function that can fail returns `Result`. Nothing in the public API panics on bad
  input.
- Setters validate: finite numbers, unit-length rotations (within 1e-3, then normalised),
  positive mass, `mu_k <= mu_s`.
- `StepReport` carries counters: pairs, manifolds, awake bodies, sweeps, iteration-limit
  hits, retired slots.
- The host's fixed-step loop (accumulate frame time, run whole ticks, at most `N` per
  frame, drop the rest of a backlog) is a small documented helper next to the API, not
  inside `step()`. Default catch-up limit: 4 ticks per frame [PROPOSED].

## 7. Errors

One enum, with fixed numbers that the C ABI reuses (`FFI.md` 3).

| Code | Name | Meaning |
|---|---|---|
| 0 | `Ok` | |
| 1 | `InvalidHandle` | null, stale, wrong kind, wrong world |
| 2 | `InvalidArgument` | NaN, infinity, out of range, bad shape data |
| 3 | `CapacityExceeded` | carries the kind and the count needed |
| 4 | `WorldPoisoned` | an earlier panic or `NonFinite`; restore or destroy the world |
| 5 | `Busy` | another call is using this world (FFI) |
| 6 | `BufferTooSmall` | carries the size needed |
| 7 | `BadImage` | portable image failed validation; carries where |
| 8 | `VersionMismatch` | image or ABI version not supported |
| 9 | `AssetMissing` | an asset the image names is not registered |
| 10 | `AssetMismatch` | same ID, different content hash |
| 11 | `NonFinite` | a state value became NaN or infinite |
| 12 | `Panic` | a Rust panic was caught at the boundary (FFI) |
| 13 | `FpEnvironment` | the calling thread's float settings would change results (FFI) |
| 14 | `Unsupported` | valid request this build cannot do |

A **poisoned** world refuses everything except restore, read-only state copies and
destroy. An error never leaves a usable world half changed: every call either does all of
its work or none. The two exceptions are `Panic` and `NonFinite`. They can happen part-way
through a tick, so the world is poisoned, and its state must not be trusted until a restore.

## 8. Capacity limits and what happens when one is full

Capacities are set in `WorldConfig` and can be raised with `reserve` between ticks.

| Limit | When it is hit | What happens |
|---|---|---|
| bodies, shapes, joints, assets | a create call | the call returns `CapacityExceeded`; nothing changes |
| candidate pairs, manifolds | inside `step()`, stages 1 and 2 | **the step is refused**: `CapacityExceeded` with the kind and the exact count needed; state and hash unchanged |
| events, solver rows, tree nodes | never at run time | sized for the worst case from the other capacities |
| hull vertices (64), mesh triangles (2^24), bodies and shapes (2^24) | at creation, in `WorldConfig` and in `reserve` | `InvalidArgument`; nothing changes and nothing is allocated. These are fixed limits of the formats, so no `reserve` can meet such a request. (The first text said "`InvalidArgument` or `CapacityExceeded`"; made exact in the fix run for review finding R20, tests AT-04-04 and AT-07-05; unreviewed) |

**The step is refused, never thinned out [PROPOSED]. This changes Phase 0's suggestion**
(BC-25 proposed: finish the step, drop contacts in a fixed order, report). Reasons:
1. Dropped contacts are wrong physics that the player sees: things sink or fall through
   (PROBLEMS.md P23). A refused step is a visible, recoverable pause.
2. With dropping, the result of a tick depends on the capacity. Two peers with different
   capacities would diverge. With refusing, **capacity never changes a result**: any peer
   that completes tick `T` has the same state.
3. Recovery is one call: `reserve(kind, needed)` and step again. The allocation happens
   between ticks, so "no allocation inside `step()`" stays true. The FFI and the Unity
   package ship a helper that does exactly this and logs it.
4. A host that must not allocate can still decide what to do (stop spawning, remove
   bodies). It is told; nothing is hidden.
- **Cost, stated:** stages 1 and 2 are wasted when a step is refused (they run again after
  `reserve`). And a host that ignores the error has frozen physics. The error is loud for
  that reason.
- BRIEF 8.1 asks Phase 1 to choose per limit; this is the choice. It needs your approval
  (question in NOTES.md).
- Memory for a given capacity is a documented formula of the record sizes (4.1), printed
  by `World::memory_bytes(config)` and checked in G9.4.

## 9. Rendering is separate

- The core crates draw nothing and know no renderer type. `apps/sandbox_desktop` and
  `apps/sandbox_web` read `copy_body_states` and the debug views, and draw.
- The viewer contains no physics: no collision test, no integration, no "fix-ups" of what
  it reads (CLAUDE.md rule 9). Interpolating between two ticks for display is allowed and
  labeled, and never written back.
- Tests, benchmarks, the sandbox, the Unity package and the web preview all link the same
  core crates with the same features (CLAUDE.md rule 8).
- Drawing itself (instancing, draw calls per pass, texture arrays) is specified in BRIEF
  8.1 and built in phases 4 and 17. It does not belong in this document's engine design.

## 10. Alternatives I rejected, and why

| Alternative | Why not |
|---|---|
| An entity-component framework as the data model | a general framework's iteration order and storage are its own; this engine needs fixed order and a snapshot it fully controls |
| Shapes as trait objects (`dyn Shape`) | a heap pointer per shape, virtual calls in the hot loop, no fixed layout for snapshots; a closed enum is enough for five shape kinds |
| `f64` state | twice the snapshot and cache cost; Unity uses `f32`, so the ABI would convert anyway; the documented 4 km range covers the target games |
| A hash map for the pair or manifold cache | iteration order (CLAUDE.md rule 10); sorted arrays merge in one pass |
| Snapshot by copying one memory arena | fastest known (unified-box3d, RESEARCH.md section 11), and it needs `unsafe` and pointer-free memory. The core forbids `unsafe`. The in-process snapshot here copies arrays instead (`NETCODE.md` 2); the difference is measured in phase 14 |
| Finish the step and drop contacts when full | section 8 |
| Persistent pair list updated incrementally from the start | faster, and the pair set then depends on history; a pure function of the boxes is easier to prove right. An incremental version may replace it in Phase 15 if it yields the identical sorted set |
| Solver sets that move bodies between arrays when they sleep | faster for big sleeping worlds, and it moves slots; stable slots keep handles and order simple. Revisit with profiles |
| Callbacks from the engine into the host | re-entrancy, panics across the boundary, order questions; events are a list the host reads |
| A time argument on `step(dt)` | invites frame-rate dependence; the tick is part of the configuration |

## 11. Open risks

1. **The solver is not chosen** until G8.1. Sections 4 and 5 assume a substep solver with
   a manifold cache; XPBD would change what the manifold stores.
2. **`forbid(unsafe_code)` and speed.** Bounds checks and no arena copy. Nobody has
   measured what it costs here. If it makes the 8 ms goal or the rollback goal
   unreachable, that comes back to you as a decision (it is a guardrail, not mine to drop).
3. **`f32` range.** Section 4.2. A game with a 20 km map must shift its origin.
4. **Determinism with SIMD and threads** (Phase 15). Scalar code first; `DETERMINISM.md`.
5. **Snapshot size and copy time** for rollback: unmeasured. BC-02's second goal (200
   awake bodies in 0.5 ms) is a placeholder until phase 8.
6. **Unity's backend API** may not be usable (G5.3). The package must work without it.
7. **Refusing steps** (section 8) makes capacity a thing users must handle. The helper
   and the defaults have to make that painless, or adoption suffers. That is priority 1
   (D-006).
8. **The free-rotation rule** in `MATH.md` 3.3 is new in this run and untested with
   contacts.

## 12. Under Path B (build on Box3D or Rapier)

| Part of this document | Under Path B |
|---|---|
| `phys_math`, `phys_collision`, `phys_dynamics` (sections 1, 4, 5) | **unused**; the chosen engine replaces them |
| `phys_world` | becomes a thin layer over the chosen engine: handles, fixed step, commands, events, errors, snapshots as far as that engine exposes them |
| `phys_toolkit`, and the decision in 1.1 | **kept**, re-pointed at the layer |
| `phys_ffi`, sections 6 and 7 as the shape of the API | **kept**, minus whatever the other engine cannot do |
| Section 3 handles | kept at the layer; mapped to the other engine's |
| Section 8 capacity policy | **cannot be promised**: it depends on the other engine's behaviour when full |
| Section 9 | kept |
| "From scratch" (D-006, priority 2) | not met. That is your trade to make, with the G2.7 results |

## 13. Two words in D-006 that need a measure

Priority 1 says "usable and fully functional for big indie co-op games". Two proposals,
so that later phases can test against something [PROPOSED; question in NOTES.md]:
- **"Big"**: a level with up to 5,000 bodies of which up to 1,000 are awake at once, up to
  1 million static triangles, 4 to 8 players, a 60 Hz tick (BRIEF section 8's numbers).
- **"Fully functional"**: every feature in BRIEF 5.1 to 5.5 that is not marked "stretch" or
  "out of scope" has a passing acceptance test and a sample scene, on Windows x64 in
  Unity 6000.3.

## 14. What I am least sure about

1. Section 8. It is the right call for determinism and honesty. It may be the wrong call
   for a first-time user who just wants things to keep moving.
2. Whether "no third-party crates in the core" survives contact with a real schedule.
3. The record sizes in 4.1 are arithmetic on a field list I wrote today.
