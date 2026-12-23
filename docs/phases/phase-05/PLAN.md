# Phase 5 plan: early Unity checks

- Run type: plan (2026-12-16), on your order and D-047; changed the same day by a plan fix run,
  on the test review (`P05-test-REVIEW.md`) and your order, D-049. That run stopped at a usage
  limit and was finished on 2026-12-22: sections 9.4 and 17.1 have what was run then. Lock code
  1d56d4705d2b.
- **Status: nothing in it is built.** The choices of D-048 are approved, with the changes of
  D-049. Five readings of the plan fix run wait for your yes or no: D-049, a to e; section 0
  names them. The Rust tests of Phase 5 are locked as they were before the review; their changes
  are in `P05-tests.patch`, which you apply before you lock again.
- Words in quotation marks after a file name are copied from that file.
- Labels: RUN means I ran it in this run and saw the output. NOT RUN means I did not.
  VERIFIED, INFERENCE and UNVERIFIED are for claims about sources (section 16).

## 0. What the review must check hardest

**New since the test review (D-049), a to e being my readings:**

- a. **A 14th function, `phys_body_apply_impulse`** (section 4). Your order asks for a scene with
  pushes through the ABI; the ABI had no call for one.
- b. **How a handle names its world for ever** (section 5): not in a field of its own, for which
  there is no room, but in a generation that no earlier world of the same place has used.
- c. **The gate reads Unity's tests as it reads Rust's** (section 9.4), because `run_tests.py`
  prints the same lines. `gate.py` does not change.
- d. **The number behind "a fraction of the engine's size"** (section 10), fixed before the spike.
- e. **The one place where `P05-tests.patch` makes something happen less often** (found on
  2026-12-22): the scenes of the hash test got pushes, and the draw of what a host does between two
  ticks went from six choices to eight. A new mass comes in a quarter of the ticks where it came in
  a third, a replaced body in an eighth where it was a sixth. The other way is 400 or 420 ticks
  instead of 300.

**From the plan run:**

1. **A set mass becomes state: the portable image gets format version 3** (section 6). Two
   locked helpers and one locked test know versions 1 and 2 only, so the build run needs
   `P05-locked.patch`. It must not loosen anything about version 2.
2. **The inertia of a body with a set mass and no shape: 1 kg m^2 about each axis** (section
   6). It is what Unity 6000.3.9f1 does (measured; Unity's manual does not say it). It is an
   invented number in an engine that otherwise has none. Accepted (D-049).
3. **A C handle is not the engine's handle** (section 5). It carries the kind and the world.
   So the same body has different C handles on two peers, and a host must not send a C handle
   over the network. `user_tag` is for that.
4. **Only one export can be made to panic from outside.** The exports that use a world share one
   guard function, and the tests hold that guard. That every export uses it, and that the other
   three are guarded too, is something a person has to read (section 4.4).
5. **Formulas alone cannot show the handedness.** Free motion looks the same in a mirror: a
   library that converts nothing passed the first version of the Unity scene test (RUN). So
   both tests of G5.1, in Unity and in Rust, also build the same scene in a world with the
   engine's own axes, mirror the numbers themselves and ask for the same state hash. Now that
   library fails both (RUN).
6. **The tests have met two throwaway engines** that share their idea of this plan (section
   17): the plan run's, and the reviewer's, which the plan fix run finished. An engine that works
   in another way and is right could still meet a rule that is too tight.
7. **The Unity tests are outside the gate until you apply `P05-gate-config.patch`.** With it the
   gate locks them and runs them (section 9.4).

## 1. Goal, and what Phase 5 builds and does not

`docs/ROADMAP.md`, Phase 5, "Early Unity checks": G5.1 "A Unity scene is driven by the native
library; position, rotation and angular velocity round trips are tested, including
handedness."; G5.2 "A forced panic and bad handles return errors; the editor survives."; G5.3
"Spike on Unity's physics backend API with the real Unity version". It also takes what
earlier phases put here: an explicit mass (K21), memory that runs out (finding m10), rays
that start inside a collider (D-043, point 4).

Builds:
- `crates/phys_ffi`: a C interface of 14 functions (section 4);
- `integrations/unity/com.physics-engine.unity`: a Unity package with no physics, no
  mathematics and no conversion in C# (section 9);
- in the core: `BodyMass`, `OutOfMemory`, handles as bits, a walk over the bodies;
- the spike (section 10).

Does not build: the queries, forces (but one push, section 4), snapshots, events, assets and
batch writes of the C interface (Phase 11), mesh colliders, display interpolation, a generated header (section 15,
U2), any platform other than Windows x86_64 in Unity. **Nothing collides after Phase 5**: the
narrow-phase is Phase 6. A Unity scene shows bodies that fly, spin and fall through each other.

## 2. Steps of the build run, in order

Each step is one commit, keeps the workspace building and Clippy clean, adds its own unit
tests inside the crate, and ends with the named tests passing unchanged in debug and release.

| # | Step | Passes when it is done |
|---|---|---|
| 0 | **Yours, before the run:** your answers to a to e of section 0; `P05-tests.patch`, `P05-accept.patch`, `P05-locked.patch`, `P05-gate-config.patch`; the lock; Unity 6000.6.3f1 | the 55 earlier tests pass with the patches |
| 1 | Handles as bits; `body_slots`, `body_at` (section 3) | unit tests |
| 2 | The set mass (section 6): the rule, the image field, format version 3, the hash, the rollback snapshot | AT-05-04 without its C part; AT-03-08 and `p04_image` again |
| 3 | `OutOfMemory` (section 7) in every call that takes memory | `at_05_05_a_world_without_memory`, `at_05_05_images_snapshots_and_hulls_without_memory` |
| 4 | `phys_ffi`: the conversion (section 8) | `at_05_01_the_conversion_functions` |
| 5 | `phys_ffi`: the registry, the guard, the 14 functions (sections 4, 5) | the rest of AT-05-01, all of AT-05-02, AT-05-04, AT-05-05, and the E6 test |
| 6 | The float probe (`DETERMINISM.md` 2, row 12) | AT-05-03 |
| 7 | E5: the hash file of Phase 5; then you can apply `P05-ci-hashes.patch` | the E5 test |
| 8 | The Unity package: `DllImport`, `PhysWorld`, the two components | `python integrations/unity/run_tests.py`: 9 of 9; then the gate check runs it too |
| 9 | N-mutations: the guard taken out, the probe taken out, in a clone outside the project (section 17 has what they did to the throwaway engine) | each fails its test, the guard's in the editor too |
| 10 | The spike (section 10), outside the project, in both editors and in a built Windows player; the report in `docs/phases/phase-05/SPIKE.md` with the size figure and the exact builds, go or no-go in `docs/DECISIONS.md` | G5.3 |
| 11 | Two scenes for you (section 12, E10); the benchmark of a step through the C interface against the Rust call, and of `copy_states` (E7) | `docs/benchmarks/` has the raw output |
| 12 | Documents: the package's own README (the default masses, that a mass of 0 or less is refused where Unity takes 1e-7, C handles, one editor at a time, what is untested); README, `ARCHITECTURE.md`, `SNAPSHOT.md`, `MATH.md`, `FFI.md` as built; NOTES; STATUS | the gate check |

## 3. The signatures of the plan

Every new function body is `unimplemented!()`; every C# body throws
`NotImplementedException` (but `OnDestroy` and `OnDisable`, which are empty: Unity calls them
after a failed test too).

| Added | Where | Why |
|---|---|---|
| `BodyMass { FromShapes, Total(f32) }`, `BodyDesc.mass`, `World::set_body_mass` | `phys_world` | section 6 |
| `PhysError::OutOfMemory`, code 15 | `phys_world` | section 7 |
| `BodyHandle::to_bits`, `from_bits`, the same for `ShapeHandle` | `phys_world` | a C handle is a number; nothing turned one into the other |
| `World::body_slots() -> u32`, `World::body_at(slot) -> Option<BodyInfo>`, `BodyInfo { body, state, body_type, enabled }` | `phys_world` | `phys_bodies_copy_states` has to walk all bodies; no public call did, and none told a body's type |
| 14 functions (`phys_body_apply_impulse` since the test review), 6 structs, `convert::{Convention, vector, axial, rotation, triangle}` | `phys_ffi` | sections 4 and 8 |
| `Native`, 6 structs and 4 enums of plain data, `PhysWorld`, `PhysException`, `PhysWorldBehaviour`, `PhysBodyBehaviour`, `PhysShapeSettings` | the package | section 9 |

`create_body` with `BodyMass::FromShapes`, the default, is today's code: the 55 earlier tests
pass (section 17). Only `Total` is a stub. The exports are `extern "C-unwind"` in this run, so
that a stub's panic is a failed test and not the end of the test process. **The build run
makes them `extern "C"`**: there a panic that gets past the guard must end the process and
not run on through a C caller.

## 4. The C interface of this phase (ABI 1.0)

`FFI.md` sections 1 to 6 are followed. This is the part that G5.1 and G5.2 need.

| Function | Does | In a poisoned world |
|---|---|---|
| `phys_abi_version()` | `65536` (1.0) | |
| `phys_world_create(abi_version, desc, out_world)` | checks the version first | |
| `phys_world_destroy(world)` | frees it; its handle never comes back | works |
| `phys_world_step(world, report)` | one fixed tick | `WorldPoisoned` |
| `phys_world_state_hash(world, out_hash)` | | `WorldPoisoned` |
| `phys_world_last_error(world, detail)` | the last call on this world that failed | works |
| `phys_body_create(world, desc, out_body)` | | `WorldPoisoned` |
| `phys_body_destroy(world, body)` | with its shapes | `WorldPoisoned` |
| `phys_body_set_mass(world, body, mass)` | 0: from the shapes | `WorldPoisoned` |
| `phys_body_apply_impulse(world, body, impulse, point)` | one push: three numbers in N s at a point of the world, both in the world's own axes; the rule of `World::apply_impulse` (D-049 a) | `WorldPoisoned` |
| `phys_shape_create(world, body, desc, out_shape)` | sphere, box, capsule | `WorldPoisoned` |
| `phys_shape_destroy(world, shape)` | | `WorldPoisoned` |
| `phys_bodies_copy_states(world, out, capacity, stride, out_count)` | every body, ascending slot; `out` may be null if `capacity` is 0 | works |
| `phys_debug_force_panic(world)` | panics inside the guard; in every build | `WorldPoisoned` |

### 4.1 The structs

Offsets in bytes. `f32 x 3` is three numbers in a row. A pointer needs an alignment of 4 and
no more, so an 8-byte field is read unaligned.

| `PhysWorldDesc`, 48 | at | `PhysBodyDesc`, 88 | at | `PhysShapeDesc`, 64 | at |
|---|---|---|---|---|---|
| `struct_size` u32 | 0 | `struct_size` u32 | 0 | `struct_size` u32 | 0 |
| `convention` u32 | 4 | `body_type` u32 | 4 | `kind` u32 | 4 |
| `tick_nanos` u64 | 8 | `user_tag` u64 | 8 | `size` f32 x 3 | 8 |
| `substeps` u32 | 16 | `position` f32 x 3 | 16 | `local_position` f32 x 3 | 20 |
| `gravity` f32 x 3 | 20 | `rotation` f32 x 4 | 28 | `local_rotation` f32 x 4 | 32 |
| `max_bodies` u32 | 32 | `linear_velocity` f32 x 3 | 44 | `density` f32 | 48 |
| `max_shapes` u32 | 36 | `angular_velocity` f32 x 3 | 56 | `static_friction` f32 | 52 |
| `max_assets` u32 | 40 | `gravity_scale` f32 | 68 | `kinetic_friction` f32 | 56 |
| `max_pairs` u32 | 44 | `linear_damping` f32 | 72 | `restitution` f32 | 60 |
| | | `angular_damping` f32 | 76 | | |
| | | `mass` f32 | 80 | | |
| | | `enabled` u32 | 84 | | |

| `PhysBodyState`, 64 | at | `PhysStepReport`, 32 | at | `PhysErrorDetail`, 256 | at |
|---|---|---|---|---|---|
| `body` u64 | 0 | `struct_size` u32 | 0 | `struct_size` u32 | 0 |
| `position` f32 x 3 | 8 | `awake_bodies` u32 | 4 | `status` u32 | 4 |
| `rotation` f32 x 4 | 20 | `retired_slots` u32 | 8 | `capacity_kind` u32 | 8 |
| `linear_velocity` f32 x 3 | 36 | `pairs` u32 | 12 | `reserved` u32 | 12 |
| `angular_velocity` f32 x 3 | 48 | `out_of_range_bodies` u32 | 16 | `needed` u64 | 16 |
| `flags` u32 | 60 | `reserved` u32 | 20 | `offset` u64 | 24 |
| | | `tick` u64 | 24 | `message` u8 x 224 | 32 |

`flags`: bits 0 and 1 the type, bit 2 enabled, bit 3 asleep (`SNAPSHOT.md` 4). `capacity_kind`:
1 bodies, 2 shapes, 3 assets, 4 pairs. The comments in `crates/phys_ffi/src/types.rs` say the rest.

### 4.2 The order of the checks

World handle; busy flag; poisoned; float environment (calls that step or change the world);
pointers and `struct_size`; the handle of the body or the shape; then the engine's own checks in
its own order. So two faults in one call always give the same status, and
`at_05_02_two_faults_in_one_call` and `p05_float_env` hold it. `phys_world_create` checks the
version before it reads the struct. My choices where `FFI.md` is silent: a convention other than 0 and 1 is `Unsupported`
(Unreal's number is kept free); a body type above 2, a shape kind above 3 and `enabled` above 1
are `InvalidArgument`; a hull (3) is `Unsupported` until assets cross the boundary; a size that
the kind does not use must be 0.

### 4.3 The last error

The last call that failed, until another one fails; a success does not clear it. **Once the
world is poisoned the record stays what it was**, whatever is refused after that. Without this
rule the first `BufferTooSmall` of a count query would wipe out the panic's message (found in
this run, on the throwaway engine). `Busy` is never recorded, because the caller that got it
does not own the world at that moment. A failure without a world (`phys_world_create`, a bad
world handle) has no record: the status is all there is.

### 4.4 How a panic is caught (G5.2)

- One private function takes the world handle, the kind of use and a closure. It finds the
  world, takes the busy flag by compare-and-swap, checks poisoning and the float settings, runs
  the closure inside `catch_unwind`, records the error, gives the flag back through a `Drop`.
  **Every export with a world goes through it and has no other code of its own.**
  `phys_world_create` has no world yet, and `phys_world_destroy` ends with none; each has its own
  `catch_unwind`. `phys_abi_version` returns a constant and has nothing that could panic.
- A caught panic, and `NonFinite` from a step, poison that world. Others are not touched: there
  is no lock that a panic could leave behind.
- `phys_ffi` refuses to compile with `panic = "abort"` (`compile_error!`).
- The message is kept (224 bytes, cut at a character). Rust's panic hook also prints it to
  standard error. The library does not replace the hook: it belongs to the process.
- What a catch cannot stop: `FFI.md` section 4 has the list (a panic while panicking, the end of
  the stack, a panic while there is no memory). A refused request for memory is off that list after
  section 7.

### 4.5 The registry

64 places, fixed, in a `static`; the worlds are stored in it and not behind a `Box`, because
`Box::new` ends the process when there is no memory. The 65th living world is
`CapacityExceeded`. **64** (D-048, point 5): a Unity game needs one, a test run a few; six bits is
also what the handle has room for. Each place keeps two numbers of 32 bits: the **start** of the
world in it, and the start of the next one (section 5). A refused `phys_world_create` gives its
place back.

For the build run: a lock of the standard library may take memory the first time it is used
(`std::sync::Mutex` on macOS: UNVERIFIED). The atomic busy flag of `FFI.md` 5 needs none.

## 5. Handles

Inside the engine a handle is a generation (32 bits) and an index (`ARCHITECTURE.md` 3). The
first body and the first shape of every world are then the same number, and the host has only
numbers: `phys_body_destroy(world_b, body_of_world_a)` would destroy a body of B. AT-05-02 asks
for `InvalidHandle` there ("of the wrong kind, from the other world").

    bits 63..32  generation, counted from the world's start
    bits 31..30  kind: 0 world, 1 body, 2 shape
    bits 29..24  the world's place in the registry
    bits 23..0   index (0 for a world)

- 2^24 is the fixed limit of bodies and of shapes (`ARCHITECTURE.md` 8), so 24 bits are enough.
- 0 is never a handle: generations start at 1.
- The engine's own handles, the image and the state hash do not change.

**A handle of a destroyed world is refused by every later world, always** (D-049, point 3). A field
for the world's identity has no room beside the rest, so the identity is in the generation
(D-049 b):
1. A world has a start `W`. It is the generation of the world's own handle.
2. The C generation of a body or a shape is `W + g - 1`, where `g` is the engine's own generation of
   that slot, from 1. Both ways it is one subtraction or addition, and nothing is stored for it.
3. When the world is destroyed, the next start of that place is `W + h`, where `h` is the highest
   engine generation that the world gave out to anything, at least 1.
4. So the generations of two worlds of one place never overlap. **Place and generation together
   belong to one world for the life of the process, and no C handle is given twice.**
5. A start above 2^31 is not used: that place is given up, and a world that finds no place gets
   `CapacityExceeded`. `W + g` can then overflow only after another 2^31 uses of one slot; the
   create call refuses that with `CapacityExceeded` before it changes anything.

- **How long it lasts:** a place takes 2^31 worlds of short life: 24 days at 1,000 worlds a second.
  A world whose busiest slot was used a million times takes a million of them.
- `h` needs the highest generation of any slot. The throwaway engine keeps it as handles are given
  out. **For Phase 11:** after an image is loaded or a snapshot is restored into a world, `h` is the
  largest over all slots, then and before; the Phase 11 plan needs a test for it.
- The mapping is a function of the world and the engine's handle only. So a rollback, when it
  comes, gives the same handles back.
- **The cost:** two peers have different C handles for the same body: their worlds sit in other
  places or had other ones before them. A C handle must not be sent, saved or hashed by the host.
  The header and the package say so.
- The plan run's layout had a plain generation and said of this fault "Round robin makes that 64
  worlds away". That was wrong: with 63 worlds alive the one free place is used again at once
  (finding M3; RUN in the test: section 17).
- Other ways: a tag kept in the core (it would be state and would be in the hash); a table from
  C handles to engine handles (memory and a lookup for every call); a hash of the world's identity
  mixed into the generation (it makes a repetition rare and not impossible: section 17).

## 6. The mass the host sets (K21)

Your decision of 2026-12-13: like Unity's `Rigidbody.mass`. What Unity 6000.3.9f1 does,
measured in this run (a throwaway project, RUN; NOTES.md has the numbers):

| In Unity | Measured |
|---|---|
| a new `Rigidbody` | mass 1, no damping, angular damping 0.05 |
| a box 1 x 2 x 3 at x = 0.5, mass 4 | centre (0.5, 0, 0), inertia (4.3333, 3.3333, 1.6667); mass 8 doubles the inertia |
| two boxes, volumes 1 and 8, at x = -1 and 1, mass 9 | centre 0.7778: the shares go by volume |
| no collider, mass 1 or 4 | inertia (1, 1, 1) both times; an impulse of 8 on mass 4 gives 2 m/s |
| mass 0 or -1 | becomes 1e-7 |

**The rule (D-048, points 1 to 3; accepted).** `BodyMass::Total(m)`:
1. The mass is `m`. The centre of mass is that of the shapes. The inertia is that of the
   shapes times `m / (the mass of the shapes)`. So the densities only say how the shapes share
   the mass; with one density for all it is Unity's rule.
2. With no shape the centre is the body's origin and the three moments are 1 kg m^2.
3. The choice stays when shapes come and go and while the body is static or kinematic, until
   `BodyMass::FromShapes`.
4. `m` must be positive and finite, with a finite inverse, or it is `InvalidArgument` and
   nothing changes. Unity's silent 1e-7 is not copied (CLAUDE.md, never 2).
5. Setting it moves nothing: origin, rotation and both velocities are the same bits. It does
   not wake the body.
6. A push on such a body acts. `Unsupported` stays for a dynamic body with neither a shape nor
   a set mass (D-039).

**New state.** One field in the body record of `SNAPSHOT.md` 4: `set_mass`, `f32`, kilograms, at
offset 156, 0 for "from the shapes". The record grows from 156 to 160 bytes. **Image format,
determinism and engine version become 3.** The loader refuses, at its byte, every value that
`set_body_mass` would refuse: negative, a negative zero, not finite, or with an inverse that is not
a finite `f32` (D-051, point 1, 2026-12-22; the sentence said "negative or not finite" until the
build run). It is in the hash and in the rollback snapshot.

In C and C#: `mass` in the descriptor and `phys_body_set_mass`; 0 means "from the shapes". The
component's default is 1 kg, as `Rigidbody`'s. The engine's default stays `FromShapes`, so the
default shape still weighs 523.6 kg there (D-038 a); the package's README says so.

Other ways: the host sets mass, centre and inertia all three (Unity can do that too; it can
come later without a break); density scaled in the shapes (then the shapes no longer say what
the host gave).

## 7. A system without memory (finding m10)

**RUN in this run, so no longer an inference:** `World::new` with capacities of 2^24 and little
memory ends the process (exit code 0xc0000409). In Unity that is the editor.

**A new code, `OutOfMemory` = 15** (D-048, point 4; accepted). `CapacityExceeded` says "ask for more"; here the
opposite is right. Every call that takes memory reserves it first, fallibly: `World::new`,
`reserve`, `read_image`, building and registering a hull, `save_rollback`. On a refusal it
returns the code, and the world, the table or the snapshot is what it was; `capacity` goes up
only after the room is there. `step()` takes none (E6). No `Vec::with_capacity`, `vec![]`,
`Box::new` or `collect` is left in the calls a host can reach; the build run adds a search for
them to its NOTES.

**The C layer itself is held to it too** (finding M2): `at_05_05_the_c_interface_without_memory`
refuses every single request, however small, inside `phys_world_create`, `phys_body_create`,
`phys_shape_create`, `phys_body_set_mass` and `phys_body_apply_impulse`. Each returns 15, writes no
handle, leaves the hash, and the last error says 15; after 128 refused worlds all 64 places can
still be used.

`reserve` of assets is tested as well (finding m9), but may ask for nothing: the asset list takes
its room when an asset is registered (`ARCHITECTURE.md` 4.1).

The test of huge worlds takes for granted that each array of a world at 2^24 is one piece above
64 MiB (finding m10). `ARCHITECTURE.md` 4.1 says so ("Plain arrays indexed by slot, sized once"). An
engine that took its memory in small pieces would fail that test though it is right; it could not
pass one that it should fail. Such an engine would be a change of the architecture, and the test
would then change with it.

What it cannot promise: a system that hands out memory it does not have (Linux by default) says
yes and ends the process later, at the first write. The tests refuse in the allocator, so they
are the same on every system. `FFI.md` 4 said, until this run, "through fallible reservation that
returns `CapacityExceeded`". The sentence now has the proposed code and says so (BC-58).

## 8. Axes and units

The engine: right-handed, Y up, metres, kilograms, seconds, radians. Unity: left-handed, Y up, Z
forward, the same units for what crosses (a `Transform` has no unit of its own; the package
says "1 unit is 1 m"). **Z is mirrored, and nothing is scaled** (`FFI.md` 9):

| | To the engine and back, the same rule |
|---|---|
| position, linear velocity, gravity, the position of a shape in its body | `(x, y, z) -> (x, y, -z)` |
| angular velocity (an axial vector) | `(x, y, z) -> (-x, -y, z)` |
| rotation, also of a shape in its body | `(x, y, z, w) -> (-x, -y, z, w)` |
| triangle | `(a, b, c) -> (a, c, b)` |
| mass, density, sizes, time, radians | unchanged |

Only signs and order change, so there and back is the identity to the bit. It is done in
`phys_ffi`, chosen by `convention` when the world is made, and nowhere else: not in C#, and not
in the state. So a Unity client and a server that uses the Rust API have the same state hash
(tested).

**Tested both ways:** into the engine, a world that gets Unity's numbers has the hash of a world
that gets numbers converted by the test's own table; out of it, what the Unity world reports is
the mirror of what the engine world reports; and in Unity, Unity's own `Quaternion` says where
the `Transform` must be. Five wrong maps are refused.

**Degrees:** Unity's inspector shows angles in degrees, `Rigidbody.angularVelocity` is in radians
per second. The package takes radians per second, and its field says so.

**The tick.** `Time.fixedDeltaTime` is a float: `1f / 60f` is 16,666,668 ns, where the engine's
tests and a server have 16,666,667 (RUN: the hashes differ). So the world component has a field
`tickNanos`: 0 takes Unity's value to the nearest nanosecond; a game with peers sets the number
its server has. More than 1,000 ns away from Unity's own step it refuses to make the world
(`AT_05_01_ATickThatIsNotUnitysIsRefused`).

## 9. The Unity package, its tests, and CI

### 9.1 Layout

    integrations/unity/
      com.physics-engine.unity/            the package (the name is a placeholder: yours)
        package.json
        README.md                          build run, step 12
        Runtime/    Native.cs  PhysTypes.cs  PhysWorld.cs  PhysWorldBehaviour.cs  PhysBodyBehaviour.cs
        Plugins/x86_64/phys_ffi.dll        built by the script, not in git
        Tests/Editor/    LayoutTests.cs  PanicAndHandleTests.cs  FloatEnvironmentTests.cs
        Tests/Runtime/   TiltedSpinTests.cs  PushedSceneTests.cs
      TestProject/                         an empty project that uses the package by path
      run_tests.py

- `Native` is one `DllImport` for each function and nothing else. `PhysWorld` keeps the handle
  and one buffer. `PhysWorldBehaviour` steps in `FixedUpdate`, reads all states in one call and
  writes the poses to the Transforms. `PhysBodyBehaviour` makes a body from its fields.
- **No physics, no mathematics and no conversion in C#.** Since the test review a test holds it, not
  only a reader (finding M1): `AT_05_01_ThePushedSceneMovesAsTheLibrarySays`. Its scene has no
  solution in closed form. A second world, with the engine's own axes, gets the same commands from
  the test itself, without the package; after every tick the hashes must be equal, every state the
  package reports must be that world's to the bit, mirrored, and the Transforms must show it. Half
  of the pushes and masses go to the library past the package, so a C# copy of the integrator does
  not know of them. The gate review still reads the Runtime folder: for an integrator, a query, a
  minus sign on a coordinate, and for `UNITY_INCLUDE_TESTS`, `#if` and `Debug.isDebugBuild`, by which
  code could behave differently under test.
- A status that is not `Ok` is an exception in the editor and in development builds, and is
  returned in others (`FFI.md` 3). In `FixedUpdate` the component logs one error, keeps the
  status and steps no more: a poisoned world would otherwise log 60 times a second.
- The scale of a Transform is not used, and Unity's own `Rigidbody` and colliders are not seen.
- The `.meta` files are in git: they hold the numbers by which scenes find the components.

### 9.2 Running the tests on this PC

    python integrations/unity/run_tests.py

It builds the library in release, copies it into the package and starts, for `EditMode` and then
`PlayMode`, in the editor that `TestProject/ProjectSettings/ProjectVersion.txt` names:

    Unity.exe -batchmode -nographics -projectPath <TestProject> -runTests
              -testPlatform <EditMode|PlayMode> -testResults <xml> -logFile <log>

RUN in the plan run: 33 s for both, with the first import. Three things it must not get wrong:
- **no `-quit`**: with it the tests do not run;
- **Unity's exit code is 0 also when no test was run at all, or when tests were skipped**, so the
  script compares the tests in the results with the tests in the source files, by class and name;
- **an editor that dies writes no results**: the script deletes the old file first, and a missing
  file is a failure. That is how "the editor survives" is measured (RUN: section 17).

The project must not be open in an editor at the same time. Nothing needed a sign-in: the
installed licence (Unity Personal) is active.

### 9.3 CI has no Unity

Unity needs a licence on the machine that runs it, and this plan puts none on GitHub. CI does
this instead, on Windows, Linux and macOS:
1. builds `phys_ffi` and runs the p05 tests, which call the C functions through declarations of
   their own, not through the crate's types: conversion, handles, panics, float settings, mass,
   memory, hashes, allocations;
2. with `P05-ci-hashes.patch`: compares the Phase 5 hashes of the three systems, builds the shared
   library, loads it from Python, checks that the 14 names are there and calls it.

So CI does not hold: the C# structs, the components, Mono's threads, anything in an editor.
Those are held by the gate on your PC (9.4).

### 9.4 The gate runs the Unity tests (D-049, point 4)

`P05-gate-config.patch` adds the command `unity-tests` to `tools/gate/gate.json`, from phase 5 on, in
every run type: `python integrations/unity/run_tests.py`. The script prints the lines that
`cargo test` prints, so `gate.py` counts the tests as it counts Rust's and does not change:

| In Unity | The script's line | The gate |
|---|---|---|
| passed | `test … ... ok` | counts it |
| failed, not runnable, unknown; ended by `Assert.Pass` or a `SuccessException` | `FAILED`, exit code 1 | RED (in a plan run a warning, as for new Rust tests) |
| skipped, ignored, explicit, wrong platform or culture, inconclusive | `ignored` | RED in every run type |
| in the source and not in the results: left out by `#if`, code that does not compile, an editor that died or is missing | `filtered out` | RED in every run type |
| in the results and not in the source | `FAILED`, exit code 1 | as failed |

- The gate also looks for the words by which a C# test is left out ("ignored test in C#"), now in
  every form that the script catches, and for a compiler switch in a test file (a new marker). RUN on
  33 ways to write such a test: the script catches 32, and the 33rd, a `ConditionalIgnore` whose
  condition is not met, did run; the gate's two patterns find all but a method that is not public,
  which Unity itself fails. The patterns are quiet on the project's own C#.
- **RUN with the gate itself on 2026-12-22, in two clones that have the four patches.** With the
  project's stubs, as a plan run: `running unity-tests: python integrations/unity/run_tests.py`, then
  `[warn] Command 'unity-tests' failed with exit code 1 (can be expected in a plan run; read the
  output)`; 9 tests counted, all failed, none ignored, none left out; no forbidden marker, so the
  patterns for left-out C# tests are quiet on the project's own files. With the throwaway engine and
  the file of the 33 ways among its tests, as a build run: `[red] Command 'unity-tests' failed with
  exit code 1`, `[red] 'unity-tests' filtered out 1 tests`, `[red] 'unity-tests' has 27 ignored
  tests`, `[red] 34 forbidden code markers`; beside them the gate counts 11 passed, the 9 real tests
  and the two of the file that do run. A gate check of an earlier phase does not start the command
  (read in `gate.py`: `from_phase`; not run).
- What neither finds: a test that returns before its first check. The lock and a reader hold that.
- **The gate check needs the editor from phase 5 on**, the licence, and the test project closed. On a PC
  without Unity 6000.3.9f1 it is RED. The order says "from phase 5 on", so this holds for every
  later phase too; it costs under a minute, and more at the first import.
- The gate lists the Unity tests under its command and not among its locked tests by name: those
  are read from `acceptance/tests`. What stops a Unity test from being removed is that its file is
  protected.

## 10. The spike on Unity's physics backend API (G5.3)

**The question, in the roadmap's words:** "can a minimal native backend be registered and
selected, what must it implement, which versions work. Evidence and a go or no-go in DECISIONS.md.
A no-go is a normal result."

**The exact editors** (D-049, point 6). The report names, for each, the version, the changeset and a
hash of the headers that were read, because they are "subject to rapid change":

| Editor | Changeset | Headers in `Editor/Data/PluginAPI/`, SHA-256 |
|---|---|---|
| 6000.3.9f1 | 7a9955a4f2fa | `IUnityPhysicsBackendSystem.h`: f663cf90c25e4096801bc7adec1eb4203558084ea87c3634d3af6edc099e8af9. That file and the 27 of `PhysicsBackend/`, joined in the order of their names (4,646 lines in the 27): 6242ac53babcc85a20574a77c2ce5f25161c621fc9e45847ad3127386b3061df |
| 6000.6.3f1 | to be read when it is installed (2026-12-22: not there yet) | the same two hashes |

What the plan run already knows of 6000.3.9f1 (RUN or read in the installed headers):
- `IUnityPhysicsBackendSystem` has one function, `Register`. A backend then answers numbered
  commands: more than 250, in 7 families (SDK, world, body, shape, query, joint, articulation).
- The editor's binary has the text "BackendSystem::Register attempted to register an incompatible
  backend: %s, at a minimum a valid integration must support all dynamics features."
- The choice is `m_CurrentBackendId` in `ProjectSettings/DynamicsManager.asset`. The log says
  "[Physics::Module] Selected backend", "Name", "Id" at every start.
- The headers are under Unity's companion licence and "subject to rapid change between different
  Unity versions". **They are not copied into this repository.**

What to try, in this order, in a folder outside the project, **each step in both editors**. The
spike does not grow past these seven. Steps 1 to 3 and 5 are done in any case; 4 only if 3 failed, 6
and 7 only if the backend was selected somewhere:

| # | Try | Evidence |
|---|---|---|
| 1 | a C++ plugin of one file that registers a backend with its own id and the dynamics feature bit, and answers every command with "not handled", logging its number | the plugin's log; Unity's log |
| 2 | is it listed? `GetIntegrationInfos` through reflection | the printed list: PhysX, and the new id or not |
| 3 | set `m_CurrentBackendId` to the new id and start the editor again | the three log lines: the new name, or "unable to find SDK integration with ID … Falling back to Null" |
| 4 | the plugin in `Assets/Plugins` and in a package, each with "load on startup" on | the same lines, for both |
| 5 | **a built Windows player** (x86_64, Mono) with the plugin and the same setting, where no editor module starts first; built in batchmode by a script and then started | the build's log with its result; the player's `Player.log` with the same lines; the player's file version, which names the build of Unity |
| 6 | if it was selected anywhere: a scene with one falling `Rigidbody`, one collider and one `Physics.Raycast` in each tick; which commands come, in which order. **And what does Unity do when every command is "not handled": does it run on, warn, fall back, or end?** | the command log; Unity's log |
| 7 | from that log: the list of commands a body, a collider and a ray cast need, against what this engine has; the size figure below | a table |

The C++ compiler is there (Visual Studio Build Tools, through `vcvars64.bat`, as
`tools/comparison/build_cpp.bat` uses it). Unity's Windows player support is installed for 6000.3.9f1,
with Mono and IL2CPP (looked at on 2026-12-16: `PlaybackEngines/windowsstandalonesupport`). For
6000.6.3f1 it has to be there too: please tick "Windows Build Support" if the Hub offers it. No
player has been built yet.

**The size figure** (D-049 d; my proposal, fixed before the spike):
- `E` = the source lines of `phys_math`, `phys_collision`, `phys_dynamics` and `phys_world`: no
  comments, no blank lines, no tests. 6,652 today; the build run counts again at its own commit. It
  will never be smaller, because the narrow-phase and the solver are still to come, so the
  comparison is a strict one.
- `A` = (the commands of step 7 that need an answer) x (the source lines of `phys_ffi` as built,
  divided by its 14 functions) + the source lines of the spike's own plugin.
- "A fraction" is `A <= E / 4`. The report gives `A`, `E`, the list of commands and the counts, also
  when the answer is no-go for another reason, as far as they are known.

**Go** needs all three: selected **in the editor and in the built Windows player** on a version you
are willing to use; `A <= E / 4`; and nothing on the list of step 7 that this engine does not plan.
**"Go for the editor only" is not a go**: a game ships a player. **No-go** means one of: it registers
and cannot be selected; it can be selected only in a version you do not use, or only in the editor;
the protocol asks for things this engine does not plan (articulations, PhysX's own extension
commands); the adapter is too large. A step that could not be done is NOT RUN, and then there is no
go. What I expect (INFERENCE, `COMPARISON.md` section 4): no-go on 6000.3.9f1 with "registers but
cannot be selected", because the editor picks the backend before it loads native plugins; Unity staff
say it is fixed in 6000.6.3f1. The answer is given for each version by itself.

Either way the package works without it (`FFI.md` 10). Nothing in this phase waits for it.

## 11. Rays that start inside a collider

Measured in Unity 6000.3.9f1 (RUN): `Physics.Raycast` and `RaycastAll` report nothing for a ray
that starts inside a sphere, a box, a capsule or a convex mesh, or exactly on its surface. Its
manual says: "Raycasts will not detect Colliders for which the Raycast origin is inside the
Collider." (VERIFIED.) The engine reports such a shape at distance 0 (AT-04-06, D-043).

**The engine keeps its rule, and the host layer matches Unity by default** (D-048, point 7;
accepted).
- When the ray call comes to the C interface (Phase 11), its query struct has a flag
  `HIT_FROM_INSIDE`, off by default. Off: hits at distance 0 are left out, and the nearest of the
  others is reported. It is done in `phys_ffi`, so C# still has no query code.
- It cannot be done by asking for the nearest hit and dropping it if its distance is 0: a ray that
  starts inside a room-sized trigger would then see nothing behind it. The nearest-hit call
  has to skip such shapes while it walks the tree; that is a flag in `QueryFilter`, and the
  Phase 11 plan adds it with its test. **That plan must name the test and give it an N-oracle that
  drops the nearest hit at distance 0**, which must be rejected (asked for by the test review).
- In this phase nothing is built for it: the C interface has no query.

Other ways: the engine's default on both sides (every Unity developer is surprised once: the ray
from a character's own chest hits the character); Unity's rule in the engine (it would change a
locked test, and a server that asks "is this point inside something" loses its answer).

## 12. Gate items and what proves each

Test names are `file::function` in `acceptance/tests/`, or the Unity method. "Proposed" means: its
text is in `P05-accept.patch`, which you apply when you lock.

| Item | What proves it | State now |
|---|---|---|
| G5.1 a Unity scene driven by the library; round trips; handedness | Unity: `AT_05_01_ASceneOfTiltedSpinsFollowsUnitysOwnMaths`, `AT_05_01_ThePushedSceneMovesAsTheLibrarySays`, `AT_05_01_ATickThatIsNotUnitysIsRefused`. Rust: `p05_convert::at_05_01_the_conversion_functions`, `at_05_01_a_unity_world_is_the_mirror_of_an_engine_world` | written; fail at stubs |
| G5.2 a panic and bad handles; the editor survives | Unity: `AT_05_02_AForcedPanicIsAnErrorAndTheEditorGoesOn`, `AT_05_02_BadHandlesAreRefused`, `AT_05_02_HandlesOfADestroyedWorldAreRefusedInItsPlace`, `AT_05_02_TheVersionAndTheLayoutOfEveryStruct`. Rust: the eight of `p05_errors` | written; fail at stubs |
| G5.3 the spike | section 10; `SPIKE.md`; DECISIONS.md | build run |
| no gate item: float settings | Unity: `AT_05_03_TenThousandStepsOnEachKindOfUnityThread`. Rust: `p05_float_env::at_05_03_float_environment` | written; fail at stubs |
| no gate item: the set mass (proposed AT-05-04) | Unity: `AT_05_04_TheMassOfTheComponentIsTheMassOfTheBody`. Rust: the five of `p05_mass` | written; fail at stubs |
| no gate item: memory (proposed AT-05-05) | the four of `p05_memory` | written; fail at today's real abort, the one through the C interface at a stub |
| E1 outside gate | yours | |
| E2 earlier tests, debug and release | the gate check and CI | RUN now: 55 of 55 (section 17) |
| E3 every criterion maps to a test | this table, repeated in NOTES of the build run | |
| E4 restore covers new state | AT-03-08 with the patched helpers; `p05_mass::at_05_04_the_set_mass_is_state` | written; fail (format version 2; a stub) |
| E5 hashes equal on every CI platform | `p05_determinism::at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_5`; then `P05-ci-hashes.patch` | written; fails at a stub |
| E6 no heap allocation | `p05_alloc::e6_the_calls_of_every_frame_allocate_nothing`: the step and the copy, through the C interface | written; fails at a stub |
| E7 benchmarks | step 11 | build run |
| E8 known limits; README | NOTES and README of the build run | |
| E9 gate review by another model | after the build run; the gate check it runs starts `run_tests.py` (9.4) | |
| E10 the scenes opened | two scenes in `TestProject/Assets`: **U1**, tilted bodies that spin beside `Rigidbody` bodies with the same start (correct: each pair turns the same way at the same speed; wrong: mirrored or the other way round); **U2**, a button for `phys_debug_force_panic` (correct: one error in the console, the bodies of that world stand still, those of the other go on, the editor lives) | build run, then yours |
| E11 approval | yours | |

## 13. Tests

22 Rust tests in 7 files, with their support files, and 9 Unity tests in 5 files (19 and 6 before the
test review; the changes to the Rust ones are in `P05-tests.patch`). Seeds and oracles
as in Phases 3 and 4: three fixed seeds and one from `PHYS_ACCEPT_SEED`; every oracle works in
`f64` and imports nothing from the engine. Every test has its "Catches" line above it.

| Test | Ranges | Oracle | Wrong implementation it catches |
|---|---|---|---|
| `at_05_01_the_conversion_functions` | 10,000 random rotations, vectors, spins, triangles for each seed | the table of `FFI.md` 9, written again; there and back to the bit; turning before or after within 4 ulp | the naive `(x, y, -z, w)`; a spin as an ordinary vector; X for Z; a map that rounds; winding kept |
| `at_05_01_a_unity_world_is_the_mirror_of_an_engine_world` | 300 bodies, 60 and 120 Hz, 60 ticks, gravity on no axis | a world that gets converted numbers, and one through the Rust API: equal hashes at every tick | one field not converted; converted twice; converted in the state; fields in each other's place |
| `AT_05_01_ASceneOf…` (Unity) | 64 balls off their centre, spins to 1.04 rad/s, 60 ticks | Unity's `Quaternion` and `Vector3`, 1e-5; a world with the engine's axes and numbers that the test mirrors: equal hashes at every tick | a wrong sign in or out; nothing converted; velocity of the origin for that of the centre; a Transform one tick late |
| `AT_05_01_ThePushedScene…` (Unity; M1) | 24 tumbling boxes under gravity and damping, 120 ticks, 240 pushes, 40 new masses | the library itself through the test's own `DllImport`: a world in the engine's axes, the same commands; hashes equal and every state equal to the bit after every tick; Transforms 1e-5; the closed form of free motion is more than 1,000 tolerances away | a C# layer that computes the motion: by formula, with its own integrator, one tick at a time from the library's state, or in a world of its own; a push or a mass kept in C#; a Transform one tick late |
| `AT_05_01_ATickThatIsNotUnitysIsRefused` (Unity; m8) | 1,001 ns away on both sides and 8 ms; 0 and 1,000 ns on both sides | section 8: `InvalidArgument`, or a world | any tick taken; Unity's put in its place without a word |
| `at_05_02_bad_handles`, and in Unity | null, stale, wrong kind, other world, one bit changed, 10,000 random; every call | fixed answer `InvalidHandle`; hashes unchanged | no check; no generation; engine handles passed on; pointers as handles |
| `at_05_02_forced_panic`, and in Unity | every seed | `Panic`, then the list of `ARCHITECTURE.md` 7; a twin of the other world | no guard (the process ends); no poisoning; a message lost |
| `at_05_02_bad_arguments` | every field of every struct: NaN, infinite, out of range; sizes, null, misaligned, versions | fixed answers; the offsets of section 4.1 | a struct of another version read; a check after the first change |
| `at_05_02_two_faults_in_one_call` (m4) | the order of 4.2, every call | the fault that comes first in 4.2 | a pointer read before the world is known; a poisoned world that says the argument is wrong |
| `at_05_02_handles_of_destroyed_worlds`, and in Unity (M3) | 63 other worlds alive; 120 rounds for each seed with slots used again; 70,000 worlds in one place; three worlds in one place whose one slot is used 70,000 times. Unity: 63 others, 20 rounds, slots used up to five times | `InvalidHandle` from every later world; a set of all handles ever given | a generation that starts anew in each world; one mixed with the world's number; 16 bits of it |
| `at_05_02_room_and_the_last_error` | 100 cases for each seed | the count named, then success with it; the bytes between records untouched | a buffer written though too small; a stride ignored |
| `at_05_02_every_world_there_is` | 64 worlds, 1,000 rounds of one leaving and one coming | a set of all handles ever given | a registry that wraps; a world's handle that lives again |
| `at_05_02_two_calls_at_once` | two threads, one world; another beside it | `Busy` or a step, and the state of a twin | no flag; a flag not given back; one flag for all |
| `AT_05_02_TheVersionAndTheLayout…` (Unity) | every field | the table of 4.1 | C# and Rust disagree on a byte |
| `at_05_03_float_environment` | 5 settings, every call that changes a world, 100 cases each | `FpEnvironment`, hash unchanged; quiet for 10,000 steps | no probe; one for results only; one worked out at compile time |
| `AT_05_03_TenThousandSteps…` (Unity) | main thread, managed thread, job thread | all `Ok`, one hash | a probe that fires on Unity's threads |
| `at_05_04_*` (5), and in Unity | masses 0.01 to 10,000 kg; the compounds of AT-03-02 | section 6 in `f64`; three bodies measured in Unity | old inertia kept; mass lost at a load, a restore or the next shape; not in the hash; a bad mass clamped |
| `at_05_05_*` (4) | the k-th request refused, for every k, also inside the create calls of the C interface (M2); 2^23 and 2^24 of each kind | an allocator that refuses | an abort, also of a small piece; a capacity raised too early; half a snapshot; a place in the registry lost |
| the E5 and E6 tests | 4 scenes of 150 bodies, 300 ticks; 200 bodies, 300 ticks | two runs; a counting allocator | something kept from an earlier world; a `Vec` in every call |

## 14. Risks, and what happens if a test cannot pass honestly

The rule is the one of every phase: BLOCKED in NOTES.md with the evidence, and stop.

- **R1. `P05-locked.patch` is not applied**: then step 2 cannot end. The locked helpers stop at
  "image format version 3, expected one of [1, 2]" (RUN).
- **R2. The float probe on other machines.** It has met x86_64 only. On arm64 (macOS) the test sets
  the settings with other instructions; that part is compiled by nobody yet. CI's macOS job is the
  first to run it.
- **R3. Time in CI.** Windows took 37 minutes on 2026-12-16 (run 49872152128); the limit is 60. The
  Phase 5 tests take 30 s in debug on this PC (`p05_determinism` 15 s, `p05_memory` 10 s). INFERENCE:
  one to two minutes more for both builds.
- **R4. `p05_memory` on Linux and macOS**: the same allocator trick; RUN on Windows only.
- **R5. Unity's results file is the only witness.** A Unity update can rename a field in it. The
  script then fails; it does not pass.
- **R6. The editor keeps a loaded library until it closes.** With an open editor the script cannot
  replace the DLL. It fails with Windows' message (INFERENCE, not tried); the package's README will
  say "close the project".
- **R7. Mono and IL2CPP.** The tests run under Mono in the editor. A player built with IL2CPP is
  NOT RUN in this phase and is listed as untested. The player of the spike is a Mono one.
- **R8. The gate now needs Unity.** A licence that has run out, an open test project or a Unity update
  makes the gate RED for a reason that is not the engine's. The script's lines say which.
- **R9. `two_calls_at_once` needs two threads to meet** (finding m5). If they never do within 200,000
  steps it fails, which is the safe way. On a machine with one free core an honest engine could meet
  that. Not seen in any run so far; if CI shows it, it is reported and not retried away.

## 15. Unclear or contradictory text

- **U1.** AT-05-02: "the same as a C program in CI on the three native platforms". The pinned
  toolchain has no C compiler, a C program would be a second build in the gate and in CI, and
  AT-16-01 brings the C++ program. Reading: a Rust program that declares the functions and structs
  for itself (BC-56). What it does not show: that a C compiler accepts a header. There is none yet
  (U2).
- **U2.** `FFI.md` 1, rule 9: "The header is generated from the Rust source in CI … [PROPOSED tool:
  `cbindgen`…]" against your words "cbindgen licence decided in Phase 5" (K7; MPL-2.0). No C or C++
  code uses the interface in this phase: C# declares it for itself, and `LayoutTests` holds that to
  the table. **No header and no cbindgen in Phase 5; the decision moves to Phase 11's plan** (accepted,
  D-049; `FFI.md` 1 says it now), with two choices then: cbindgen as a tool that is run and not linked (its licence covers
  its own files, not the header it writes: UNVERIFIED), or a header by hand that a C++ program in CI
  checks with `offsetof`.
- **U3.** `FFI.md` 1, rule 3: "No `bool` (use `u8`: 0 or 1)". `PhysBodyDesc.enabled` is a `u32`,
  because a `u8` would leave three bytes of padding that nobody checks.
- **U4.** `FFI.md` 4 gave `CapacityExceeded` for memory that runs out, which also means "a limit of the
  world is full, ask for more". Section 7.
- **U5.** `FFI.md` 1, rule 4: "The exceptions are `phys_abi_version` and `phys_status_name`". The
  second is not in this phase: C# has the names in its enum.
- **U6.** `DETERMINISM.md` 2, row 12: which calls probe the float settings. `copy_states` changes no
  state but turns the offset of the centre, so a flushed number could show in a pose. Reading: it is
  not probed; a host that breaks rule 6 of `FFI.md` 8 finds out at the next step. So
  AT-05-03 is held for the calls that step or change a world, and not for this one (finding m6).
- **U7.** AT-05-01: "a body in a known tilted spin", "1e-5". The engine's turn is too small by
  `(w h)^2 / 12` of itself (`MATH.md` 3.3). Over one second at 240 substeps that is 1e-5 rad at 1.9
  rad/s, and rounding comes on top. Reading: slow spins, exact values, the tolerance as written (in
  BC-56).
- **U8.** `ARCHITECTURE.md` 7's list of poisoned-world calls does not name `set_body_mass`, the new
  one. It is with the refused ones.

## 16. Sources

- The project's documents named above: opened in this run. VERIFIED.
- Unity, `Physics.Raycast`, 6000.3:
  https://docs.unity.com/en-us/engine/6000.3/script-reference/unityengine/physics/raycast.
  VERIFIED (quoted in section 11). `Rigidbody.inertiaTensor`: "If you don't set the inertia tensor
  from a script, it is calculated automatically from all colliders attached to the Rigidbody."
  VERIFIED. The case with no collider is in neither page.
- Unity Test Framework 1.6.0, the command line: its documentation and source in the installed
  editor. VERIFIED. The exit code 0 without any test is from its source.
- Unity's backend headers, `Editor/Data/PluginAPI/`: opened. VERIFIED.
- GitHub: what the workflow token may start
  (https://docs.github.com/en/actions/concepts/security/github_token), reruns
  (https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs).
  VERIFIED. That the jobs of a run can be read and annotated as `P05-ci.patch` does it: RUN on
  three real runs.
- Rust: a panic that reaches `extern "C"` ends the process (since 1.81): RUN (exit code 0xc0000409).

## 17. What the throwaway engine and the wrong ones showed

All RUN on this PC (Windows 11, Rust 1.100.1, Unity 6000.3.9f1). A throwaway engine is an
implementation of sections 4 to 8 in a clone outside the project. **Nothing of it is in the project,
and the build run does not copy it.**

### 17.1 The plan fix run: the reviewer's throwaway, finished

The reviewer's engine passed 16 of the 19 Rust tests of then. This run finished it (the set mass as
state, fallible memory everywhere, the handles of section 5, the 14th function) and ran the tests as
they are now, with `P05-tests.patch` and `P05-locked.patch`.

**Everything in this section was run again on 2026-12-22, in one go, after the last change of the
tests** (the run of 2026-12-16 had been made in pieces while the tests still changed). The clone is
commit 9a0091f with the four patches applied, and over it the 18 files of the throwaway engine. By
SHA-256, no file under `acceptance/`, no Unity test and not `run_tests.py` differs from the project
with the patches.

| What | Result |
|---|---|
| all 77 acceptance tests (55 earlier, 22 of Phase 5), debug and release | pass, none ignored; the hash files of Phases 3, 4 and 5 are the same in the two builds (661, 391 and 169 lines) |
| the 9 Unity tests, through `run_tests.py` | pass; Unity's exit code is 0 for both platforms. The pushed scene: 24 bodies, 120 ticks, 240 pushes, 40 new masses; a Transform is at most 6.0e-8 away from the library's state (allowed: 1e-5) |
| the load step of `P05-ci-hashes.patch` on its library | 14 functions, version 1.0 (RUN on 2026-12-16; not run again) |

**The reviewer's 21 wrong versions.** 20 can be built, and all 20 fail now; the 21st (a ray from
inside) cannot, because the C interface has no query yet. In Rust each was run against the seven
`p05` files in debug and in release, and the same tests fail in both; in Unity against both
platforms:

| # | Wrong version | Fails in Rust | Fails in Unity |
|---|---|---|---|
| 1 to 5 | X mirrored; the naive quaternion; the spin not converted, or as an ordinary vector; gravity not converted | both `at_05_01_*` (5: the mirror test) | both scenes of AT-05-01 |
| 6, 8 | no guard; an index not checked | 6: `forced_panic`, `two_faults_in_one_call`, `float_environment`; 8: `bad_handles`; each time the test's own process ends (0xc0000409) | the editor ends (0xC0000409), no results file, the five editor tests "filtered out" |
| 7, 9, 10 | no poisoning; a stale handle taken; the engine's handles | 7: `forced_panic`, `two_faults_in_one_call`, `float_environment`; 9 and 10: `bad_handles`, `handles_of_destroyed_worlds`, `every_world_there_is` and one or two more | `AT_05_02_*` (7: three of them; 9 and 10: two) |
| 11 | the mass ignored | `the_c_interface_sets_the_same_mass`, `bad_arguments`, the mirror test | `AT_05_04_…` |
| **12a, 12b** | **a small allocation that ends the process**, after or before `World::new` | **`at_05_05_the_c_interface_without_memory`** | not run |
| 13 to 16 | no float probe; the record replaced; no busy flag; the stride not checked | `float_environment`; `forced_panic` and `two_faults_in_one_call`; `two_calls_at_once`; `room_and_the_last_error` and `bad_arguments` | not run |
| **17** | **C# writes the exact free motion** | | **`AT_05_01_ThePushedScene…`** |
| 18 to 20 | C# with an integrator; a Transform one tick late; C# converts as well | | both scenes of AT-05-01, and AT-05-04 for 20 |

**New wrong versions of this run: 22, and all fail.**
- **C# (9), all in Unity:** the engine's own integrator copied into C#, in double precision; one tick
  computed in C# from the library's state; a second world that C# drives and shows; a push kept in
  C#; a push converted twice; a push at the centre; a mass kept in C#; any tick taken; a wrong tick
  replaced without a word.
- **Memory (4), in Rust:** `phys_body_create` or `phys_shape_create` ends the process; a refused world
  loses its place; a refusal with another code.
- **Handles (4), in Rust:** the plan run's handles (the fault of M3); the next world one generation
  later; the world's number mixed in by XOR; 16 bits for the world. The first two fail in Unity too;
  the other two repeat a handle only after hundreds or thousands of uses, which the Rust test makes.
- **Pushes (4), in Rust and in Unity:** ignored; not converted; converted as a spin; the point not
  converted.
- **The order of the checks (1), in Rust:** a pointer looked at before the world.

**Two of them passed at first, and the tests changed, not the list:** the XOR passed all 22 Rust tests
until one slot was used 70,000 times in a world; "one generation later" passed the Unity test until
its worlds used their slots again.

### 17.2 The plan run

The numbers below are of that run's own throwaway engine and of the tests as they were then (19 and 6).

**The project itself, with stubs:**

| What | Result |
|---|---|
| the 19 p05 tests, debug and release | all fail: 16 at a stub (`not implemented: Phase 5 build run: …`), the 3 of `p05_memory` because the process ends (0xc0000409, "memory allocation of … bytes failed") |
| the 6 Unity tests | all fail with `NotImplementedException: Phase 5 build run: …` |
| the 340 earlier tests, the 55 locked ones among them | pass |

**The throwaway engine:**

| What | Result |
|---|---|
| the 19 p05 tests, debug and release | pass; the hash files of the two builds are the same |
| the 55 locked tests with `P05-locked.patch`, debug | pass |
| the 6 Unity tests | pass. Largest differences in the scene of AT-05-01: position 3.6e-6, rotation 6.6e-7, velocity 3.0e-8 (allowed: 1e-5) |
| loading the DLL from Python as `P05-ci-hashes.patch` does | 13 functions, version 1.0 |

**`P05-locked.patch` on today's engine** (format version 2), debug: the 55 locked tests pass. So the
patch can go in before the build run.

**Wrong engines: 32, each one change of the throwaway engine. All 32 fail a p05 test.** They are:
- the guard: none (the process ends); a caught panic does not poison; the record is replaced after it;
- the float probe: none; it misses subnormal inputs; subnormal results; the rounding mode;
- handles: with neither kind nor world; without the world; a world's generation not compared;
- arguments: the version not checked; `struct_size` not checked; the stride ignored;
- memory in every frame: in the copy; in the step;
- axes: the naive quaternion; an axial vector turned as an ordinary one; winding kept; the spin,
  the gravity, the offset of a shape or its turn not converted at creation; nothing converted;
- mass: inertia not scaled; scaled twice; inertia of a body without a shape equal to its mass; the
  mass forgotten at the next shape, or when a shape goes; not in the state; a bad mass clamped;
- no memory: the lists end the process; the hull builder does.

**In the Unity editor without the guard:** the first test with a panic ends the editor (exit code
0xC0000409), there is no results file, and the script says FAILED. With the guard the same test
passes and the editor goes on to the next ones. **Two wrong conversions in the editor,** nothing
converted and the naive quaternion: the scene test of AT-05-01 fails on both.

**Mistakes that the throwaway engine found in the tests, all corrected before this report, none by
loosening a tolerance:** the Unity scene that passed without any conversion; a test that forgot a
living shape in its own list; spins too fast for an oracle of exact motion; `1f / 60f` against
16,666,667 ns (a gap in the design, now `tickNanos`); an `f32` model where the rule needs `f64`; the
last error read after it had been replaced (a gap in the design, now 4.3); tests that shared the 64
places of one process.

**Mistakes of the plan fix run, found by the finished throwaway and corrected in the tests, none by
loosening a tolerance:** the memory test gave a sphere sizes that its kind does not use; it expected
`reserve` of assets to ask for memory, which `ARCHITECTURE.md` 4.1 says it does not.

## 18. What the two runs did not do

- No engine code. No locked file, tolerance or config changed; the patches are yours to apply.
- The throwaway engines ran on Windows only. No IL2CPP player. No Unity window was opened.
- `P05-ci-hashes.patch` ran nowhere as a workflow; its Python part did, on this PC. `P05-ci.patch` is
  applied and ran on GitHub (run 49902360304): it named macOS "NOT RUN" and asked for no other try,
  because Windows and Linux had failed tests. Its second try has not been seen yet.
- The spike was not started, no player was built, and 6000.6.3f1 was not there.
- No benchmark.
