# The C interface (FFI)

Phase 1, written 2026-12-02. **Status: proposed, but for ABI 1.0.** The Phase 5 build run
(2026-12-22 and 23) built the 14 functions of that phase and their structs (`crates/phys_ffi`):
what they are, byte for byte, is `docs/phases/phase-05/PLAN.md` section 4, and the tests are
AT-05-01 to AT-05-06. Notes marked "Phase 5", "D-048" or "D-049" below are built, unless the
note itself names a later phase. Everything else in this document is still a proposal: the
other functions of section 13, the batch calls of section 6, sections 7 and 11.

`phys_ffi` is a C library (`cdylib`) around `phys_world` and `phys_toolkit`. Unity's C#
wrapper, a later Unreal plugin and the C++ test program all use the same functions.

Path A, an own engine, was decided on 2026-12-08 (D-031). Section 14 says what would have changed
under Path B: most of this document would not.

## 1. Rules of the ABI

1. **C calling convention, C names, one prefix.** Every exported symbol starts with
   `phys_`. iOS and WebGL builds of Unity link native code statically, so names must not
   clash (RESEARCH.md section 12).
2. **Scalars and pointers only in signatures.** No struct is passed or returned by value.
   Burst-compiled C# cannot call functions that do (the box3d-unity author's report,
   VERIFIED in Phase 0). Structs are `#[repr(C)]`, plain data, and travel behind a pointer.
3. **Fixed-width types.** `u8, u32, i32, u64, f32`. No `bool` (use `u8`: 0 or 1). No
   `size_t` or `usize`: counts are `u32`, byte lengths are `u64`, the same on wasm32.
   Enums are `u32` with fixed values.
4. **Every function returns a status** (`u32`, section 3). Results come back through
   out-pointers. The exceptions are `phys_abi_version` and `phys_status_name`, which
   cannot fail.
5. **Descriptor structs start with their own size** (`u32 struct_size`), so a newer
   library can accept an older caller and reject a struct it does not know.
6. **Batch buffers are (pointer, capacity, stride).** The function checks that the pointer
   is not null and is aligned to 4 bytes, and that the stride is at least the record size.
   A larger stride is allowed, so the host can embed the record in its own struct.
7. **No callbacks into the host.** No function pointers are taken. Events are copied out.
   (Re-entrancy, panics crossing back, and ordering are the reasons: `ARCHITECTURE.md` 10.)
8. **`phys_abi_version()`** returns `major << 16 | minor`. The header carries the same
   constant; `phys_world_create` takes the caller's value and returns `VersionMismatch`
   when the major differs or the caller's minor is newer. (Rapier's C bindings have such a
   check: VERIFIED in Phase 0.)
9. **From Phase 11 there is a C header.** There is none before: Phase 5 has no C or C++ user,
   and C# declares the functions for itself (Phase 5, D-048 point 9). The plan was to
   generate it from the Rust source in CI, check it in, and compile it with a C++ program
   that then runs (G16.1) [PROPOSED tool: `cbindgen`, a build-time tool of `phys_ffi` only,
   never a dependency of a core crate]. The Phase 11 plan decides how it is made.
10. **Additive within a major version:** functions and trailing struct fields may be
    added. Nothing is removed or changed without a new major.

## 2. Handles and lifetimes

- Worlds, bodies, shapes and joints are `u64` handles: generation and index
  (`ARCHITECTURE.md` 3). 0 is "none".
- (Phase 5, D-049) **A handle of the C interface also says its kind and its world**
  (`docs/phases/phase-05/PLAN.md` section 5). The engine's own handles do not, so a body of one
  world would pass for a body of another. **A handle of a destroyed world is refused by every
  later world of the process:** each world counts its generations on from where the last world
  in its place stopped, so no C handle is ever given twice. **The price: a C handle is good in
  one process only. Never send it to a peer, save it or hash it;** use `user_tag` to name a
  body for others.
- **World handles** index a registry inside `phys_ffi`. A null, stale, random or
  wrong-kind handle returns `InvalidHandle`. It is an array lookup and a generation
  compare, never a pointer dereference, so a bad handle cannot be undefined behaviour.
- **Version 1 returns no pointers into engine memory.** Every read copies into a buffer
  the caller owns. So there is no lifetime rule to get wrong: nothing the host holds can
  dangle.
  - BRIEF section 7 asks to evaluate read-only views of contiguous state. Assessed: a
    view would be valid only until the next mutating call and would freeze the internal
    layout into the ABI. Copying 5,000 transforms is about 140 KB per frame. Not in
    version 1; revisit only if a profile shows the copy matters.
- Buffers the host passes in are used only during the call. The engine keeps no pointer.
- `phys_world_destroy` frees the world and retires its handle. Using it afterwards
  returns `InvalidHandle`.
- **The numbers of a place can run out** (found by trial in the second Phase 5 gate review, section
  2, trials 4 and 5; no locked test, because it takes minutes). Every handle is given once, and a
  generation has 32 bits. When a world has no number left, a create returns `CapacityExceeded` with
  a needed count of **0**: no `reserve` helps, make a new world. A place whose worlds have used
  more than 2^31 generations gets no further world, so the process then has room for fewer than 64.
  Both are thousands of millions of creates and destroys away.
- Text (status names, the last error message) is copied into a caller buffer as UTF-8
  with a terminating zero. If it does not fit: `BufferTooSmall` and the size needed.

## 3. Errors

The numbers are those of `ARCHITECTURE.md` section 7, unchanged: 0 `Ok`, 1
`InvalidHandle`, 2 `InvalidArgument`, 3 `CapacityExceeded`, 4 `WorldPoisoned`, 5 `Busy`,
6 `BufferTooSmall`, 7 `BadImage`, 8 `VersionMismatch`, 9 `AssetMissing`, 10
`AssetMismatch`, 11 `NonFinite`, 12 `Panic`, 13 `FpEnvironment`, 14 `Unsupported`, 15
`OutOfMemory` (Phase 5, D-048 point 4).

- A failed call changes nothing (all or nothing). The two exceptions are `Panic` and
  `NonFinite`: they poison the world (section 4; `ARCHITECTURE.md` 7).
- Detail is fetched with `phys_world_last_error(world, &detail)`: for
  `CapacityExceeded` the kind and the count needed; for `BufferTooSmall` the size; for
  `BadImage` the stage and byte offset; for `Panic` the message.
- **The C# wrapper does the same in every build** (D-053, point 1; the user's yes, D-054). A
  method that has a status to return returns it and never throws (`Step`, `CreateBody`,
  `CreateShape`, `DestroyBody`, `DestroyShape`, `SetMass`, `ApplyImpulse`). A `PhysException`
  with the status comes only where there is nothing to return a status in: the constructor of
  `PhysWorld`, `StateHash`, `ReadStates`, `LastError`, `Dispose`, and the property
  `PhysWorldBehaviour.World`. The first proposal, exceptions in the editor and in development
  builds only, is dropped: it needs `#if` or `Debug.isDebugBuild` in the package's runtime code,
  which is code that behaves differently in the editor, where every test runs, than in a player
  (CLAUDE.md, never 15).

## 4. Panics

- **Every exported function catches panics inside itself** with `catch_unwind`. A panic
  that reaches an `extern "C"` boundary aborts the process since Rust 1.81 (VERIFIED in
  Phase 0), and in an editor that closes the editor.
- On a caught panic: the world involved is marked **poisoned**, the message is stored, and
  the call returns `Panic`. A poisoned world accepts only restore, read-only copies and
  destroy (`ARCHITECTURE.md` 7 has the exact list of calls). Other worlds are unaffected.
- **`phys_debug_force_panic(world)`** exists in every build, including release. It panics
  inside the guarded region and does nothing else. It is how gate G5.2 tests the shipped
  binary and not a special test build (CLAUDE.md rule 15).
- **What a catch cannot stop, stated plainly (BC-19):**
  - A build with `panic = "abort"`. The library refuses to compile that way (a
    compile-time check), and the build profile is in the locked configuration.
  - Stack overflow. The core uses no recursion; tree walks use fixed-size explicit stacks.
  - Running out of memory. Allocation happens only in create, register and `reserve`
    calls, through fallible reservation that returns `OutOfMemory` (Phase 5, D-048 point 4;
    the first text said `CapacityExceeded`, which tells a host to ask for more. Built in the
    Phase 5 build run; test: AT-05-05). That holds for the smallest request too, also one of
    `phys_ffi` itself (D-049 point 2). `step()` never allocates. On a system that hands out
    memory it does not have, the end can still come at the first write. A panic while there is
    no memory ends the process as well, because Rust asks for some to carry it (INFERENCE).
  - A panic while already panicking.
  "Never abort the host editor" is therefore a goal with these named exceptions.

## 5. Threads

- **One call at a time per world.** Each world has a busy flag taken with an atomic
  compare-and-swap at the start of every call. A second call on the same world while one
  is running returns `Busy`. It is never a data race, even if the host gets it wrong.
- **Any thread may call**, as long as calls on one world do not overlap. The engine keeps
  no thread-local state.
- Different worlds are independent and may run on different threads at once. **`Busy` means this
  same world and no other**, also while other threads make and destroy worlds: the flag and the
  start number of a place are one atomic number, so a call takes the flag of the world it names
  or of none (Phase 5 fix run, finding M1). Two tests: `at_05_02_every_order_of_calls` runs this
  library's own registry under two and three scripted threads in every order of their steps, so a
  fault in the rule shows every time; `at_05_02_busy_only_from_the_same_world` asks it with real
  threads through the C interface, where a fault shows only if they happen to meet.
- **Making a world while another thread makes one can fail although a place is free** (second Phase 5
  gate review, finding m-a; found by trial, no locked test). A `phys_world_create` holds its place
  from the search to its end, also when it is then refused with `InvalidArgument` or `OutOfMemory`.
  So with 63 worlds alive, a second create at that moment returns `CapacityExceeded`. Nothing is
  lost: call it again. A host that makes its worlds from one thread never meets it.
- The engine starts no threads before Phase 15. After that, a world may own a worker pool
  whose size is a setting; results do not depend on it (`DETERMINISM.md` rule 6).
- The calling thread's float settings are probed (`DETERMINISM.md` rule 12).

## 6. Batching: no per-object call per frame, no per-frame garbage

| Call | Does |
|---|---|
| `phys_world_step(world, &report)` | one fixed tick |
| `phys_world_step_or_grow(world, &report)` | steps; on `CapacityExceeded` reserves what was asked plus 50% and steps again; reports that it did |
| `phys_bodies_copy_states(world, out, capacity, stride, &count)` | position, rotation, velocities, flags for every body, ascending index |
| `phys_bodies_copy_changed(world, out, capacity, stride, &count)` | only bodies that moved, woke, slept or were set since the last call; the call clears the list. The list is not simulation state and is not hashed (`NETCODE.md` 3) |
| `phys_bodies_set_states(world, in, count, stride, wake_mode)` | corrections in one call |
| `phys_bodies_apply_forces(world, in, count, stride)` | forces, torques, impulses in one call |
| `phys_joints_set_targets(world, in, count, stride)` | grab and motor targets |
| `phys_events_copy(world, out, capacity, stride, &count)` | this tick's events, in the documented order |
| `phys_bodies_create(world, in_descs, count, stride, out_handles)` | many bodies in one call |

- If a buffer is too small the call returns `BufferTooSmall` with the count needed and
  writes nothing.
- The C# wrapper uses buffers it allocates once (`NativeArray`), and structs only. Test:
  AT-11-02 measures managed allocation per frame as zero after warm-up; you confirm in the
  Unity profiler (G11.4).
- Single-object functions exist too, for setup and tools. The per-frame path does not
  need them.

## 7. Queries, assets, snapshots across the boundary

- Queries take a pointer to a query struct and fill a caller buffer with hits in the
  documented order. Batched ray casts take an array of rays.
- (D-048 point 7; built in Phase 11) **A ray that starts inside a shape** does not hit that
  shape, as in Unity, unless the query struct has the flag `HIT_FROM_INSIDE`. The engine's own
  rule (a hit at distance 0, AT-04-06) does not change.
- `phys_asset_register_hull` and `phys_asset_register_mesh` take vertex and index buffers
  and an asset ID, copy what they need, and return the content hash.
- `phys_world_write_image` and `phys_world_read_image` move the portable image as bytes
  (`NETCODE.md`). `read_image` treats its input as hostile. The in-process rollback
  snapshot is an opaque handle with create, save, restore and destroy.

## 8. What the host must know (the contract, in one place)

1. Check `phys_abi_version` once.
2. One call at a time per world.
3. Pass buffers you own. Do not expect the engine to remember them.
4. Check every status. After `Panic` or `NonFinite`, restore the world or destroy it.
5. After `CapacityExceeded`, call reserve and step again, or use `step_or_grow`.
6. Call the engine with the default float environment.

## 9. Coordinates

**The core is always right-handed, Y up, metres, radians.** Conversion is done in
`phys_ffi`, chosen once per world by a `convention` field at creation: `Engine` (no
change), `Unity`, `Unreal`. Every position, rotation, velocity, angular quantity, force,
torque and mesh that crosses the ABI for that world is converted on the way in and out,
inside the batch loops. So there is one implementation with one set of tests, and C# does
no maths per frame.

**The general rule (DERIVED).** A handedness change is a linear map `P` with determinant
-1. Ordinary vectors (position, velocity, force) become `P v`. Axial quantities (angular
velocity, torque, angular momentum, the vector part of a quaternion) become `-P w`,
because they are defined through a cross product, which changes sign under a mirror. The
quaternion's `w` is unchanged. Triangle winding flips.

**Unity** (left-handed, Y up, Z forward: VERIFIED in Phase 0). `P` mirrors Z.

| Quantity | Engine to Unity |
|---|---|
| position, linear velocity, force | `(x, y, z) -> (x, y, -z)` |
| rotation quaternion | `(x, y, z, w) -> (-x, -y, z, w)` |
| angular velocity, torque | `(x, y, z) -> (-x, -y, z)` |
| mesh triangles | swap two indices of each triangle |
| lengths, masses, time | unchanged |

The map is its own inverse. Check script K: for 1,000 random rotations and angular
velocities, "convert then rotate with the host's formula" equals "rotate then convert" to
rounding (error 0); the naive rule `(x, y, -z, w)` is wrong by up to 15.7 on vectors of
length up to 8.7.

**Unreal** (left-handed, Z up, X forward: VERIFIED in Phase 0; **the unit is UNVERIFIED**,
BRIEF says "normally centimetres", BC-28). Planned for after 1.0 and untested. `P` swaps
Y and Z, and lengths are multiplied by 100.

| Quantity | Engine to Unreal |
|---|---|
| position, linear velocity | `(x, y, z) -> 100 (x, z, y)` |
| rotation quaternion | `(x, y, z, w) -> (-x, -z, -y, w)` |
| angular velocity (rad/s) | `(x, y, z) -> (-x, -z, -y)` |
| force | `100 (x, z, y)` in Unreal's own force unit; torque needs `100^2`; **to be checked against Epic's documentation before any Unreal work** |

Check script K confirms the rotation and angular velocity rules for this map (errors
below 1e-14). Which horizontal engine axis becomes Unreal's forward axis is a convention
of the plugin, to be fixed then.

**Tests:** AT-05-01 (random rotations, never only axis-aligned ones; a round trip that
must be the identity bit for bit; a tilted spin compared with Unity's own maths in a real
scene).

## 10. Unity specifics

- **Target:** Unity 6000.3 (D-003), Windows x64 first. Other platforms are listed with
  their real tested status (G16.6), never implied.
- **How engine bodies meet Unity's own physics (G11.5):** they do not interact. A Unity
  `Rigidbody` and an engine body pass through each other. The package brings its own
  components. Level geometry is converted from Unity meshes and primitive colliders to
  engine shapes by an editor tool. Unity's `Physics.Raycast` does not see engine bodies;
  the package has its own query calls. This is the main cost of adopting any outside
  engine (PROBLEMS.md P24), and the README says so.
- **Unity's physics backend API** could remove that cost. It is an internal protocol with
  no guarantee (COMPARISON.md), and on 6000.3 a third-party backend probably cannot be
  selected (BC-21). Gate G5.3 investigates. **The package must work without it.**
- The wrapper calls `step` from `FixedUpdate`, or from its own fixed loop with the
  documented catch-up limit; the choice is a package setting and both give the same ticks.
- Display interpolation between ticks is done in the wrapper, is labeled, and never
  touches engine state.

## 11. The web build

`phys_wasm` is a separate binding for browsers. It is not this C ABI and is not allowed
to change it or the core (CLAUDE.md rule 12; AT-17-02).

## 12. Tests

| What | Test |
|---|---|
| coordinate conversion | AT-05-01 |
| forced panic, bad handles | AT-05-02 |
| float environment | AT-05-03 |
| version check, header | AT-11-01 |
| batching, zero garbage | AT-11-02 |
| every function misused; C++ program in CI | AT-16-01 |
| errors documented | AT-16-03 |

## 13. Function list (shape only; fixed in the Phase 5 and 11 plans)

```
phys_abi_version, phys_status_name
phys_world_create, phys_world_destroy, phys_world_step, phys_world_step_or_grow,
phys_world_reserve, phys_world_get_capacity, phys_world_last_error, phys_world_state_hash,
phys_world_write_image, phys_world_read_image, phys_world_shift_origin
phys_rollback_create, phys_rollback_save, phys_rollback_restore, phys_rollback_destroy
phys_asset_register_hull, phys_asset_register_mesh
phys_body_create, phys_bodies_create, phys_body_destroy, phys_body_get_state,
phys_bodies_copy_states, phys_bodies_copy_changed, phys_bodies_set_states,
phys_bodies_apply_forces, phys_body_set_property
phys_shape_create, phys_shape_destroy, phys_shape_set_material, phys_shape_set_filter
phys_joint_create, phys_joint_destroy, phys_joints_set_targets, phys_joint_get_state
phys_events_copy, phys_touching_pairs_copy
phys_query_ray, phys_query_rays, phys_query_overlap, phys_query_shape_cast, phys_query_closest
phys_toolkit_grab_begin, phys_toolkit_grab_end, phys_toolkit_rope_create,
phys_toolkit_ragdoll_create, phys_toolkit_character_move
phys_debug_force_panic, phys_debug_copy_contacts, phys_debug_copy_aabbs, phys_debug_counters
```

Phase 5 has 14 functions (`docs/phases/phase-05/PLAN.md` section 4). Two of them are not in the
list above: `phys_body_set_mass` (D-048 point 1) and `phys_body_apply_impulse`, one push for one
body (D-049 a; yes by D-050). The call for every frame stays `phys_bodies_apply_forces`. The 14,
all built: `phys_abi_version`, `phys_world_create`, `phys_world_destroy`, `phys_world_step`,
`phys_world_state_hash`, `phys_world_last_error`, `phys_body_create`, `phys_body_destroy`,
`phys_body_set_mass`, `phys_body_apply_impulse`, `phys_shape_create`, `phys_shape_destroy`,
`phys_bodies_copy_states`, `phys_debug_force_panic`.

## 14. Under Path B (build on Box3D or Rapier)

- **Kept almost whole:** sections 1 to 6, 8 to 10 and 12. An ABI for Unity is needed
  either way, and these rules do not depend on whose solver runs underneath.
- **Changes:** section 4's promises extend only as far as the other engine's own code
  allows. A C engine (Box3D) can crash in ways no Rust catch stops, so "poisoned world,
  editor survives" could not be promised for faults inside it. Section 7's snapshot calls
  follow that engine's format. Section 9 would convert to that engine's convention, with
  the same tests.
- **Already exists elsewhere:** Unity bindings for Box3D (box3d-unity) and C bindings for
  Rapier (COMPARISON.md). Under Path B the honest question is what this layer adds to
  those.

## 15. What I am least sure about

1. **The float-environment probe and Unity's threads** (`DETERMINISM.md` rule 12).
2. **Conversion inside `phys_ffi`** against conversion in C#. One implementation is safer;
   it also puts an engine-specific switch into the ABI.
3. **`step_or_grow` as the default in the Unity package.** It hides the capacity error
   that `ARCHITECTURE.md` 8 makes loud on purpose. I think a logged, automatic grow is
   right for most users. It is your call.
4. **The Unreal table.** Only the rotation rules are checked. Units for force and torque
   are not.
