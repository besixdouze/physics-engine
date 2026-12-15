# Phase 4 plan: broad-phase, queries and a debug viewer

- Run type: plan (resumed after a usage limit). Date: 2026-12-14. Lock code of the order:
  379150d4eb76. HEAD at the start of the resumed run: e323747.
- **Status: proposed. Nothing of this plan is approved and no Phase 4 test is locked.**
  The tests in `acceptance/tests/p04_*.rs` are written. 15 of them fail at the engine's
  `unimplemented!()` stubs or at the missing world bound; 7 pass, because they hold Phase 3
  code in place (section 9). No engine code of Phase 4 exists.
- **Five things wait for you before a build run can start.** They are D-041 in
  `docs/DECISIONS.md`, and section 0 below says where each one sits in the tests:
  the enlarged boxes and the locked image format (option A or B); the rules of the world
  bound; the rules for query arguments; the change of the locked CI file for the hash
  comparison; the viewer's dependencies.
- Words in quotation marks after a file name are copied from that file.
- Labels: RUN means I ran it in this run and saw the output. NOT RUN means I did not.
  VERIFIED, INFERENCE and UNVERIFIED are for claims about sources (section 12).

## 0. What the review must check hardest

1. **The enlarged boxes are state, and the image format is pinned by locked Phase 3
   files.** `docs/spec/MATH.md` 5.2: "The enlarged boxes are simulation state (they depend
   on history) and are in snapshots." `docs/spec/SNAPSHOT.md` 4 foresaw it: the "enlarged
   AABB of `NETCODE.md` 3, row 6, come with Phases 4 and 8". A new field is a new layout,
   so a new format version (the same section says it for the world's fields: "added by
   the phases that first use them, with a new format version"; that the same holds for a
   shape field is my reading). But two locked helpers of Phase 3 hold format version 1:
   `acceptance/tests/support/p03_image.rs` line 57, `if read_u32(bytes, 8) != 1`, and
   `acceptance/tests/support/p03_layout.rs`, `SHAPE_LEN: u32 = 80` with the list of the
   shape fields. An engine that writes the boxes into the image fails AT-03-08 until those
   two files change. I cannot change them and did not try. (`ACCEPTANCE.md` section 5
   has E4 as "AT-03-08's schema-driven coverage, extended by each phase's own restore
   test": AT-03-08 reads its list of fields from the engine's schema. INFERENCE, not
   tried: those checks would take a new field as it comes, and the version check and the
   layout table are the two parts that would not.) Two ways out:
   - **Option A: boxes without history.** The enlarged box is the reach box moved outward
     to a grid of `AABB_MARGIN` (0.1 m). It follows from the pose alone, so it is not
     state, nothing is added to the image and the format stays 1. It **changes
     `MATH.md` 5.2** ("it changes only when the reach box leaves it") and, from Phase 10,
     stage 6 of `ARCHITECTURE.md` 5: the box of a motion inside a tick becomes scratch.
   - **Option B: the spec as written.** The boxes are saved and hashed. Image format
     version 2; a shape record grows from 80 to 104 bytes. **You apply a patch to the two
     locked helpers** (section 4, C3 has its three parts).
   - A third way, to build the boxes fresh when an image is loaded, is not possible:
     AT-04-02 compares the boxes and the pair lists after a restore with the
     uninterrupted run.
   - **The Phase 4 tests hold under A and under B.** I recommend B (D-041, point 1).
2. **The world bound** (section 5; the proposed AT-04-05, four tests in `p04_bound.rs`).
   You decided that the bound is enforced from this phase (D-034). Where, and what each
   case returns, is my proposal: a cube and not a ball; 4,000 m itself is inside;
   `InvalidArgument` from commands; `BadImage` from the loader; **a body that leaves
   during a step is counted and not touched.** If you decide otherwise, these four tests
   change before the lock.
3. **Rules that no spec gives and that tests now hold** (the proposed AT-04-06, and parts
   of AT-04-01 to AT-04-04; section 11 has all of them). The ones with most weight: a
   disabled body has no pairs and is not found by a query, a sleeping one is found; shapes
   are solid for a ray; an overlap query takes a sphere or a box, and a capsule or a hull
   as the query volume is `Unsupported` until Phase 6; a new enlarged box may be at most
   1e-5 m plus 1e-5 of its size and distance larger than "reach box plus `AABB_MARGIN`".
4. **CI does not compare the Phase 4 hash file.** The locked workflow takes
   `p03-hashes-*` only. Gate item E5 for Phase 4's scenes needs a change of that file,
   which is yours (section 8 has the exact change).
5. **Seven new tests pass before the build run** (`p04_owed.rs`). The gate check warns
   about each. That is as it must be: they are the locked tests the Phase 3 gate review
   found missing, for code that exists. Each runs wrong models of its rule first.
6. **The 15 failing tests have never run past their first engine call.** Their pass rules
   ran on models (section 13). A rule can still be wrong where no model reached.
7. **New tolerances.** Every one is a named constant with its reason beside it:
   `bp::BOX_SLACK_ABS` and `BOX_SLACK_REL` (1e-5); `POINT_GAPS` (4 `f32` steps),
   `NORMAL_LENGTH` and `NORMAL_AGAINST` (1e-3) in `p04_queries.rs`. AT-04-03's own
   "1e-4 relative + 1e-5 m" is used as written.

## 1. Goal, and what Phase 4 builds and does not

`docs/ROADMAP.md`, Phase 4: "Goal: find every candidate pair, and see what the engine is
doing." Gate items G4.1 to G4.5. It serves BRIEF section 8.1 ("[REQ] No silent loss") and
section 8 (the renderer is separate from the engine; instanced drawing).

Builds:
- the box of a shape, of its reach and of a motion; the enlarged boxes (`MATH.md` 5.2);
- two dynamic trees of boxes, one for the shapes of static bodies and one for the others
  (`MATH.md` 5.1), in `phys_collision`;
- the candidate pairs of a step, sorted by key (`MATH.md` 5.3), with the motion boxes of
  moving kinematic shapes;
- the pair capacity and `reserve` for every capacity (`ARCHITECTURE.md` 8);
- ray casts and overlap queries against the real shapes (`MATH.md` 5.4);
- the world bound (D-034);
- the viewer `apps/sandbox_desktop` (G4.4).

Does not build: any contact, manifold or solver (Phases 6 to 8). **Nothing collides after
Phase 4.** Bodies pass through each other; a pair is a candidate and has no effect on the
motion. Also not: `shape_cast` and `closest_point` (they need the narrow-phase and the
sweep; no Phase 4 test asks for them), `shift_origin` (section 11, U3), shape filters and
layers (Phase 8), joints, events, sleeping rules (Phase 9), the C ABI (Phase 5), the web
viewer (Phase 17).

## 2. Steps of the build run, in order

Each step is one commit, keeps the workspace building and Clippy clean, adds its own unit
tests inside the crate, and ends with the named acceptance tests passing unchanged in
debug and in release. A unit test of a formula covers a range of inputs.

| # | Step | Passes when it is done |
|---|---|---|
| 0 | **Yours, before the run:** the answers to D-041; the review of the tests; the lock. Under option B also the patch of the two Phase 3 helpers (C3) | |
| 1 | `phys_math::Aabb`: join, grow, overlap, contains. `phys_collision`: the tight box of a sphere, a box, a capsule and a hull at a pose; the reach box; the box of a motion. Computed as C2 says | unit tests: every box holds every corner and extreme point of its shape, over random poses and sizes from 0.01 to 100 m |
| 2 | The dynamic tree in `phys_collision` (C1): node pool, insert, remove, move, walk with a fixed stack, rebuild in ascending shape index | unit tests: every leaf is reachable once; a parent holds its children; a box query equals a loop over all leaves; the height stays under the stack's room |
| 3 | The broad-phase in `phys_world`: a box for every shape; commands that create, move or remove a shape update the tree in the same call; stage 1 finds and sorts the pairs (C4, C5); the refit of stages 6 and 8; `StepReport.pairs`; `debug_pairs`, `debug_aabbs`, `in_use`, `capacity`, `rebuild_broadphase` | `at_04_01_pairs_equal_brute_force`; `at_04_02_pair_order_restore_and_rebuild` (under B: its restore part passes after step 4) |
| 4 | **Option B only:** the boxes in the image, the rollback snapshot and the hash; format version 2; `SNAPSHOT.md` 4. Under A: `MATH.md` 5.2 and `NETCODE.md` 3 say that the boxes are derived | all of AT-03-08 again (with your patch under B); AT-04-02 complete |
| 5 | `reserve` for bodies, shapes, assets and pairs; the pair capacity | `at_04_04_body_capacity`, `at_04_04_shape_capacity`, `at_04_04_pair_capacity`, `at_04_04_a_request_above_the_limit_allocates_nothing` |
| 6 | The world bound: commands, loader, the count in `StepReport` (section 5) | `at_04_05_commands_refuse_a_position_outside_the_bound`, `at_04_05_the_loader_refuses_a_position_outside_the_bound`, `at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched`, `at_04_05_pairs_with_bodies_far_outside_the_bound` (its pairs need step 3, its count this step) |
| 7 | Queries: `ray_cast`, `ray_cast_all`, `overlap` (C8 to C10) | `at_04_03_rays_equal_brute_force`, `at_04_03_overlaps_equal_brute_force`, `at_04_06_query_arguments` |
| 8 | E5 and E6 on the Phase 4 scenes; the patch for the CI file, made in a clone outside the project, when the hash test first passes on this PC (as in Phase 3, D-033) | `at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4`, `at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4` |
| 9 | Benchmarks of the new hot path in `tools/bench` (E7): pairs for N shapes, refit, ray casts; machine, command, raw output | `docs/benchmarks/` has the raw output |
| 10 | The viewer `apps/sandbox_desktop` (sections 6 and 7) | its unit tests; `cargo tree -p sandbox_desktop`; the checklist of section 6.4 |
| 11 | Documents: README "What exists today"; `ARCHITECTURE.md` 6 (the API block as built); `SNAPSHOT.md`; NOTES; STATUS | the gate check |

The order can change inside the run if a step needs another one first; NOTES then says so.

## 3. The signatures this run added

All are in `phys_world` unless named. **Every new function body is `unimplemented!()`.**
Two fields are not stubs but placeholders, and are named here so that nobody reads them
as results: **`StepReport.pairs` and `StepReport.out_of_range_bodies` exist and `step`
writes 0 to both** (`crates/phys_world/src/world.rs`). The Phase 4 tests fail on them.

| Added | `ARCHITECTURE.md` 6 has | Difference, and why |
|---|---|---|
| `World::reserve(kind, count) -> Result<(), PhysError>` | the same | none |
| `World::capacity(kind) -> u32`, `World::in_use(kind) -> u32` | the same | `in_use(Pairs)` is the number of pairs of the last completed step: my reading (U14) |
| `CapacityKind::Pairs`; `Capacities.pairs`, default 65,536 | "candidate pairs" in section 8 | the default is my proposal (D-041, point 5): four pairs for each shape of the default shape capacity |
| `World::rebuild_broadphase() -> Result<(), PhysError>` | `rebuild_broadphase()` with no result | a `Result`, so that a poisoned world answers as `ARCHITECTURE.md` 7 says |
| `World::debug_aabbs(out: &mut [ShapeAabb]) -> Result<u32, PhysError>` | `debug_aabbs()` with no signature | the caller's buffer, and `BufferTooSmall` with the count |
| `World::debug_pairs(out: &mut [ShapePair]) -> Result<u32, PhysError>` | nothing | **new.** AT-04-01 compares "the engine's pair list", and no call returned it (U12). A debug view: the pairs are scratch and not state |
| `Ray`, `RayHit`, `QueryFilter` | named, no fields | the fields are the plan's |
| `World::ray_cast(&Ray, &QueryFilter) -> Result<Option<RayHit>, PhysError>` | `-> Option<RayHit>` | a `Result`: a ray can be invalid (AT-04-06) |
| `World::ray_cast_all(&Ray, &QueryFilter, out) -> Result<u32, PhysError>` | `-> u32` | a `Result`: invalid ray; `BufferTooSmall` with the count, so no hit is left out in silence |
| `World::overlap(&ShapeKind, position, rotation, &QueryFilter, out) -> Result<u32, PhysError>` | `overlap(shape, pose, filter, out) -> u32` | a `Result`; position and rotation in place of a pose type, which does not exist |
| `BodyHandle::index()`, `generation()`; `ShapeHandle::index()`, `generation()` | not named | were `pub(crate)`. The pair key and the order of query results are written in shape indices (`MATH.md` 5.3, 5.4), so a test must read them |
| `phys_math::Aabb { min, max }` | named in BRIEF section 12 | the type only; its operations are step 1 |
| `StepReport.pairs` | "pairs" among the counters | placeholder 0 |
| `StepReport.out_of_range_bodies` | nothing | **new, proposed** (section 5). Placeholder 0 |

Not added: `shape_cast`, `closest_point`, `shift_origin`, `debug_contacts`,
`debug_islands`, `debug_joint_errors`, `counters`.

Two changes follow from the new field `Capacities.pairs`: `crates/phys_world/src/state.rs`
and `tools/bench/src/main.rs` name it or use `..Capacities::default()`. No behaviour
changed: RUN, all 31 locked Phase 3 tests and all 183 unit tests pass (section 13).

## 4. Design choices, each tied to its section

**C1. Two dynamic trees of boxes, in `phys_collision`** (`MATH.md` 5.1, chosen there over
sweep and prune and over a grid). One tree for the shapes of static bodies, one for all
others. A node pool is sized from the shape capacity when the world is made (`2 n - 1`
nodes for `n` leaves) and grown only by `reserve`. Insertion chooses the sibling by the
smallest growth of surface area; **every tie goes to the lower node index.** The tree is
kept balanced by rotations, so its height is bounded and a walk uses a stack of fixed
size; if a walk ever needed more room it would be an error of the step, never a pair left
out (CLAUDE.md, never 17). The tree's shape is not state and is in no snapshot.
Source: the dynamic tree of Box2D (E. Catto, MIT licence). The build run opens the file,
names it and its version in the module header, and says there whether code was ported
(then with the licence notice) or written from the description.
Alternatives: one tree (static shapes would be walked for static-static pairs that can
never be listed); a tree rebuilt every tick (simple and deterministic, but the cost of a
tick no longer depends on what moved).

**C2. A box is computed in `f64` from the stored `f32` state and then pushed outward by
one `f32` step.** Reason: the first rule of the pair test has no tolerance. The oracle
computes the reach box in `f64` from the same stored numbers, and the engine's enlarged
box must contain it. `SPECULATIVE_MARGIN` as an `f32` is 0.0199999996, which is less than
0.02: an engine that added the `f32` constant would be short by 4.5e-10 m and fail. Only
`+`, `-`, `*` and `sqrt` are needed, which IEEE 754 rounds the same way on every
platform; no trigonometry. The turn of a motion box is `|w| T` (angular speed
times the tick), which is never less than the angle the integrator turns by.
Alternative: `f32` with an error bound added. Rejected: the bound would have to be
derived for every shape kind, and a mistake in it is a missed pair.

**C3. The enlarged boxes: option A or B** (section 0, point 1; your decision).
- Under B the patch to the locked helpers has three parts: (1) `p03_image.rs`,
  `parse_frame`: the version check; (2) `p03_layout.rs`: two fields more in `SHAPES`
  (`aabb_min` at offset 80 and `aabb_max` at 92, both Vec3), `SHAPE_LEN` 104, and
  `write_model` and `check` for them; (3) `SNAPSHOT.md` 4 (not locked; the build run
  edits it). **I propose that the patched helpers know both versions**, 1 and 2, each
  with its own table. Then the patch can be applied before the build run and no test is
  red in between; an engine that stays at version 1 still passes Phase 3's tests and
  fails AT-04-02. The patch is made in a clone outside the project and comes to you as a
  file. Under B the loader refuses a stored box that does not contain the shape's reach
  box (`BadImage`): a too-small box is a missed pair. It keeps any larger box as stored,
  so that an image stays canonical.
- Under A the box of a shape is `floor` and `ceil` of the reach box on the 0.1 m grid,
  pushed outward as in C2. It is never more than `AABB_MARGIN` larger than the reach box,
  so it passes the same rule. Cost: a body that rests on a grid line can change its box,
  and its place in the tree, in every tick. That is time, not a wrong result.
- The rest of the design is the same under both.

**C4. Each pair is found exactly once, by a fixed rule.** The shapes of awake dynamic
bodies and of moving kinematic bodies ask the trees, in ascending shape index. A moving
kinematic shape asks with its enlarged box joined with its motion box (`MATH.md` 5.3). A
pair is listed when the two shapes are on different bodies, both bodies are enabled, and
at least one is dynamic and awake or kinematic and moving. When both shapes of a pair ask,
the one with the lower index lists it, unless only the other one's question finds the
pair. So nothing has to be removed afterwards and the count is exact after one walk. The
keys `(A << 32) | B` are sorted in place with `sort_unstable`: keys are unique, so the
result does not depend on the sort being stable, and the sort does not allocate
(INFERENCE from the standard library's documentation; the E6 test counts it, and its
model with a stable sort is counted on every plan).

**C5. The pair capacity** (`ARCHITECTURE.md` 8: "the step is refused ... the exact count
needed; state and hash unchanged"). Stage 1 writes keys while there is room and goes on
counting when there is none. Stage 1 writes scratch only, so a refused step has written
no state. The list of the last completed step stays readable after a refusal: two
buffers, swapped when a step succeeds. Memory: 8 bytes for each pair in each buffer,
1 MB in all at the default of 65,536.

**C6. Disabled and sleeping bodies** (no spec text; D-041, point 3). The shapes of a
disabled body keep their boxes and are in `debug_aabbs`; they are in no pair and no query
finds them. A sleeping body is found by queries like an awake one; it is in a pair only
with a body that is dynamic and awake or kinematic and moving (`MATH.md` 5.3).

**C7. `reserve`** grows the arrays and the node pools, between ticks only, and never
shrinks. Capacities are not state and are not hashed: AT-04-04, "equals a run that had
the larger capacity from the start". A request above 2^24 bodies or shapes is refused
before anything is allocated.

**C8. Queries test the real shapes** (CLAUDE.md, never 1). The trees only choose which
shapes to test. A ray against a sphere: the quadratic; a capsule: the cylinder and the
two end spheres; a box: slabs in the box's frame; a hull: the ray cut by the planes of the
faces. An overlap of a query sphere: the distance from its centre to the shape against
its radius. An overlap of a query box: separating axes against a box and a hull; the
distance from the box to the centre or to the axis segment against the radius for a
sphere and a capsule. No GJK: that is Phase 6. Results go into the caller's buffer and
are sorted there by distance and then shape index (`MATH.md` 5.4); an overlap has no
distance and is in ascending shape index. Every function goes through the deterministic
math module: a query result feeds game logic and is in the hash lines of E5.

**C9. What a ray is** (AT-04-06, proposed). Shapes are solid: a ray that starts inside a
shape hits it at distance 0, at its origin, with the normal against the ray. The
direction must have a length within 1e-3 of 1 and is then normalised, as a rotation is
(`ARCHITECTURE.md` 6). `max_distance` is finite and not negative; 0 is allowed. Anything
else, and any NaN or infinity, is `InvalidArgument`. A buffer that is too small is
`BufferTooSmall` with the count needed.

**C10. What an overlap is.** Touching counts. The query volume is a sphere or a box in
Phase 4; a capsule or a hull is `Unsupported` (code 14) until the narrow-phase exists.
Reason: capsule against hull needs the general distance of two convex shapes.

**C11. The world bound:** section 5.

**C12. The viewer is not part of the engine:** section 6.

**C13. New state, the snapshot and the hash** (CLAUDE.md, "Determinism"). Under B the
enlarged boxes are new state and go into the image, the rollback snapshot and the hash
in the same step that makes them state (step 4). Pairs, motion boxes and the trees are
scratch or derived. The count of bodies outside the bound is derived from the positions.
Capacities are not state.

## 5. The world bound

What is decided (yours, D-034): "the bound (D-016's working range) is enforced from the
phase that adds the broad-phase". `docs/STATUS.md`: "The plan run says where else the
bound is enforced (`create_body`, `set_body_state`, a body that flies out during a step)
and what each case returns." `ARCHITECTURE.md` 4.2: "documented working range: within
4 km of the origin".

What I propose, and the four tests of AT-04-05 hold:

| Where | Rule | Returns |
|---|---|---|
| What "inside" is | every coordinate of the position is within 4,000 m of zero; 4,000 m itself is inside | |
| `create_body` | a position outside is refused; nothing changes, no slot is taken | `InvalidArgument`, the code it already gives for a number that is not finite |
| `set_body_state` | the same | `InvalidArgument` |
| the loader of an image | a body's `position` outside is refused | `BadImage` at the field |
| a body that leaves during a step | **the step succeeds. The body is not stopped, clamped, moved back, put to sleep or disabled.** `StepReport.out_of_range_bodies` is the number of bodies in use, enabled or not, whose stored position is outside at the end of the tick; in every tick, for as long as they are | `Ok` with the count |
| the check for numbers that are not finite | comes first and is unchanged; AT-03-12 stays as it is (D-036) | `NonFinite`, poisoned |

Reasons.
- **A cube, not a ball.** The reason for the bound is the gap between two `f32` values,
  and that depends on each coordinate alone. The first `f32` beyond the bound is
  4000.000244, one gap of 0.24 mm further (`ARCHITECTURE.md` 4.2: "0.24 mm at 4 km").
- **Counted, not touched.** Stopping or clamping a body at the bound would hide a bug
  (CLAUDE.md, never 2), and disabling it would drop it from the world without the host's
  word. A step error would freeze every body because one flew away. The host knows what
  the body is and decides: destroy it, move it back, shift the world.
- **The count covers disabled bodies.** Then the count is above zero exactly when the
  image of the world would be refused by the loader.
- The broad-phase must go on working with bodies far outside: the test has bodies at
  1e30 m/s and 1e6 m/s, and every pair of the others must still be found.

Open, and asked in D-041 (point 2):
1. **A world with a body outside writes an image that the loader refuses.** The
   alternative is that `write_image` refuses too; then a host cannot save such a world at
   all.
2. **`set_body_state` cannot change the velocity of a body that is outside** without
   also moving it inside: it takes the whole state.
3. **Which point of a body the bound is on.** The image holds the centre of mass, and the
   loader and the count use it. `create_body` gets the origin, and a new body has no
   shape, so the two are the same point. For `set_body_state` on a body whose shapes put
   its centre of mass away from its origin I propose the stored position too, so that one
   rule holds everywhere. **No test holds this case**; and `create_shape` can still move
   a centre of mass across the face, and is not refused.
4. `gravity_scale` has no range (STATUS, the reminder for this phase): unchanged.

## 6. The viewer: package, dependencies and licences

### 6.1 The package

`apps/sandbox_desktop`, package name `sandbox_desktop`, a member of the engine workspace
(BRIEF section 12 has the folder; `ACCEPTANCE.md` section 4 asks for
`cargo tree -p sandbox_desktop`, which needs a member). A binary. It depends on the engine
crates of this workspace and on the crates of 6.2, and on nothing else.
`#![forbid(unsafe_code)]`. It is not a core crate: it may read the clock (frame time and
the "physics milliseconds" it shows) and use `f32` functions of the standard library for
the camera. **It steps the world through `phys_world::FixedStep` and nothing else, and has
no integrator, no collision code and no query code of its own**: picking with the mouse is
`World::ray_cast`; the boxes it draws are `World::debug_aabbs`; the pairs are
`World::debug_pairs`. It never changes a body except through the commands a game uses
(CLAUDE.md, never 8 and 9).

Parts: `main` (window and loop), `render` (pipelines, meshes, instance buffers), `camera`,
`scenes` (one file for each scene of section 7), `ui` (the panels). The scene code and
the instance lists do not need a window, so they have unit tests, and
`sandbox_desktop --check <scene> <ticks>` runs a scene with no window and prints its
state hash: that is how a run without a screen, and CI, can exercise the scenes.

### 6.2 Dependencies

Versions as crates.io showed them on 2026-12-14. **I did not open these pages myself: a
sub-agent of this run fetched them and reported** (so: UNVERIFIED by me). The build run
checks each again and pins it with `=` in the package's `Cargo.toml`; `Cargo.lock` pins
the rest.

| Crate | Version | Licence | Why | Effect on determinism |
|---|---|---|---|---|
| `wgpu` | **the newest 30.x** | MIT OR Apache-2.0 | drawing (BRIEF section 8: "[PROPOSED] One wgpu + egui renderer for desktop and web") | none: no engine crate depends on it |
| `winit` | 0.30.13 | Apache-2.0 | window and input | none |
| `egui`, `egui-wgpu`, `egui-winit` | 0.38.0 | MIT OR Apache-2.0 | the panels: buttons, stats | none |
| `bytemuck` | 1.25.2 | Zlib OR Apache-2.0 OR MIT | vertex and instance data as bytes, without `unsafe` | none |
| `pollster` | 1.0.3 | MIT OR Apache-2.0 | waits for the graphics device at start | none |

- **`wgpu` is 30.x and not the newest 31.0.1**, because `egui-wgpu` 0.38.0 asks for
  `wgpu` `^30.0`. The exact 30.x number was not looked up.
- `egui-winit`'s default features are `clipboard`, `links`, `wayland`, `x11` and winit's
  defaults. The plan turns the defaults off and takes `wayland` and `x11` only: clipboard
  and links pull more crates and the viewer needs neither.
- The pinned toolchain is Rust 1.100.1; the highest minimum that was reported for these
  crates is 1.95 (egui).
- All licences are compatible with this project's MIT OR Apache-2.0 (D-027).
  **The licences of the crates these five pull in were not checked** (a few hundred).
  The build run lists every one with `cargo tree -p sandbox_desktop --format "{p} {l}"`
  in NOTES and stops if one is not compatible.
- **No physics or collision library** (CLAUDE.md, never 16). `cargo tree` shows it.
- The engine crates have no dependency outside the workspace today (RUN:
  `cargo tree -p phys_world --locked` shows `phys_collision`, `phys_dynamics` and
  `phys_math` only), and the viewer does not change that.

### 6.3 Drawing

One mesh for each kind: a unit sphere, a unit box, a cylinder and a half sphere for the
capsule, one mesh for each hull asset, a wire box for the boxes of the broad-phase.
**One instanced draw call for all copies of a mesh** in a render pass; each copy adds its
transform, its sizes and its colour. One render pass in Phase 4 (no shadows). The panel
shows the draw calls of the pass and the instances, as BRIEF section 8.1 asks ("Show draw
calls per render pass").

### 6.4 The checklist for G4.4

`ACCEPTANCE.md` section 4: "viewer checklist; `cargo tree -p sandbox_desktop` shows no
physics code of its own; E10". Section 5 has E10 as "the 'Scenes to open' list in
NOTES.md, from phase 4".

| # | Item of G4.4 | How it is shown |
|---|---|---|
| 1 | camera | orbit with the mouse; fly with the keys |
| 2 | spawn | a button and a key add a body of the chosen kind in front of the camera, through `create_body` and `create_shape` |
| 3 | pause | the world is not stepped; the tick counter stands still |
| 4 | single step | one press is one `World::step()`; the tick counter rises by one |
| 5 | AABB drawing | a switch; the boxes are `debug_aabbs`; pairs from `debug_pairs` are tinted |
| 6 | stats | tick, bodies, awake and asleep, shapes, pairs, bodies outside the bound, physics milliseconds, draw calls and instances |
| 7 | instancing | with 10 and with 2,000 copies of a sphere the pass has the same number of draw calls |
| 8 | no physics code of its own | `cargo tree -p sandbox_desktop`; the viewer's source calls `phys_world` for every motion and query |

## 7. The scenes for E10

`docs/ROADMAP.md`, E10: "From phase 4: I opened the listed scenes." **Nothing collides in
Phase 4**, so no scene has a floor that holds anything. Each scene shows one thing this
phase builds. NOTES of the build run repeats the list with the keys.

| # | Scene | What to do | Correct looks like | Wrong looks like |
|---|---|---|---|---|
| S1 | Falling shapes: spheres, boxes, capsules and hulls fall and pass through each other | switch the boxes on; pause; single step | every shape is inside its box with a visible gap; two boxes that overlap are tinted as a pair, and the pair count in the panel is the number of tinted pairs; pausing changes nothing | a shape that sticks out of its box; two overlapping boxes with no tint; a tint that flickers while paused |
| S2 | Size ratio: one 100 m box, many 1 cm spheres, kinematic bodies at 20 m/s | follow a fast body; single step as it nears a small one | the pair is tinted one tick before the fast body's box reaches the other one's: it comes from the motion of the coming tick (the motion box itself is scratch and is not drawn) | the pair appears a tick late, or never |
| S3 | Rays and overlaps: a field of mixed shapes | move the mouse; switch between ray, sphere and box | the hit point is on the surface you see, the normal stands on it; a ray through a gap between two shapes hits neither, though it is inside their boxes; the shapes a volume touches are tinted, and no other | a hit in empty space at a box's face; a farther shape reported before a nearer one |
| S4 | Capacity: a world with room for few pairs | press spawn until the step is refused; then "reserve" | a banner: the step was refused, the kind and the number needed; the tick counter stands still and no body moves; after `reserve` the run goes on | bodies that go on moving with pairs missing; no message |
| S5 | Save, restore, rebuild | save; run on; restore; run to the same tick; press "rebuild" | the hash at the same tick is the same as in the first run, shown side by side; "rebuild" changes no hash and no pair | another hash; pairs that change at the rebuild |
| S6 | The world bound: bodies thrown outward, one falling with no floor | watch the counter; spawn outside with the button | the counter rises by one when a body passes 4,000 m on an axis; the body flies on; a spawn outside is refused with a message | a body that stops at the face; a counter that stays at 0 |
| S7 | Kinematic motion (owed from Phase 3): a kinematic body with a velocity, gravity on and a damping set; a dynamic and a static body beside it | let it run | the kinematic body moves in a straight line at constant speed; the dynamic one falls; the static one stands | the kinematic body sinks or slows down |

## 8. Gate items and what proves each

Test names are `file::function` in `acceptance/tests/`. "Proposed" means: its line in
`ACCEPTANCE.md` is a proposal in `docs/research/BRIEF_CHANGES.md` (BC-49 to BC-51).

| Item | What proves it | State now |
|---|---|---|
| G4.1 pairs equal brute force | `p04_pairs::at_04_01_pairs_equal_brute_force`; `p04_bound::at_04_05_pairs_with_bodies_far_outside_the_bound` (proposed) | written; fail at stubs |
| G4.2 pair order, also after restore | `p04_pairs::at_04_02_pair_order_restore_and_rebuild`; the pair and box lines of `p04_determinism` | written; fails at a stub |
| G4.3 ray and overlap queries equal brute force | `p04_queries::at_04_03_rays_equal_brute_force`, `at_04_03_overlaps_equal_brute_force`; `at_04_06_query_arguments` (proposed) | written; fail at stubs |
| G4.4 the viewer | the checklist of 6.4; `cargo tree -p sandbox_desktop`; E10 | build run |
| G4.5 capacity status and counters; nothing left out unreported | `p04_capacity::at_04_04_body_capacity`, `at_04_04_shape_capacity`, `at_04_04_pair_capacity`; `p04_reserve::at_04_04_a_request_above_the_limit_allocates_nothing`; `BufferTooSmall` with the count in AT-04-06 | written; fail at stubs |
| E1 outside gate | yours | |
| E2 earlier tests pass, debug and release | the gate check and CI: the 31 tests of Phase 3 | RUN now: 31 of 31, debug and release |
| E3 every criterion maps to a test | this table, repeated in NOTES of the build run | |
| E4 restore covers every new piece of state | under B: AT-03-08 with the patched helpers, and the restore part of AT-04-02 (boxes and lists after a restore, both snapshot kinds). Under A: there is no new state; AT-04-02 shows that boxes and lists after a restore are the uninterrupted run's | |
| E5 hashes equal on every CI platform | `p04_determinism::at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4` writes `target/tmp/p04-hashes-<os>-<arch>-<profile>.txt`. **CI compares it only after the workflow changes** (below) | written; fails at a stub |
| E6 no heap allocation in `step()` | `p04_alloc::at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4`; Phase 3's `p03_alloc` unchanged | written; fails at a stub |
| E7 benchmarks of hot-path changes | step 9: `tools/bench`, machine, command, raw output | build run |
| E8 known limits; README matches | NOTES and README of the build run | |
| E9 gate review by another model | after the build run | |
| E10 the listed scenes opened | section 7 | build run, then yours |
| E11 approval | yours | |

**The change the locked CI file needs for E5** (`.github/workflows/ci.yml`; yours to
apply; the build run brings it as a patch made outside the project, when the test first
passes here):
1. the upload step also takes `target/tmp/p04-hashes-*.txt`;
2. the download step's pattern takes both families of files;
3. the comparison is done for each family apart: six files `p03-hashes-…` with the first
   line `p03-hashes format 1`, and six files `p04-hashes-…` with the first line
   `p04-hashes format 1`; a missing file of either family fails the job, as now.

Until then the Phase 4 file is written and uploaded by nobody, E5 holds for Phase 3's
scenes only, and for Phase 4's on one computer: two runs in one process, and debug
against release by hand.

`tools/bench`, to say what is true (STATUS, D-038 s): the benchmark runner depends on
`phys_math`, `phys_dynamics` and `phys_world`, not on `phys_world` only.

## 9. Tests

22 new tests in 8 files; under `acceptance/tests/support/` the module file `p04.rs`, 5
helper files and one allocator. Seeds: `p03::rng::seeds()`, which is the three fixed seeds
and one more from `PHYS_ACCEPT_SEED` when the gate review sets it, as in Phase 3. Every oracle works in `f64` and imports nothing from the engine. Every
N-oracle runs before the first engine call, so it runs today.

| Gate item | Test | Parameter ranges | Oracle or formula | Wrong implementation it catches |
|---|---|---|---|---|
| G4.1 | `at_04_01_pairs_equal_brute_force` | 5 scenes for each seed: 10, 2,000 and three counts between, log-uniform; sizes 0.01 to 100 m with one shape at each end; a kinematic body at 20 m/s; 60 and 120 Hz; 300 ticks; between ticks bodies are teleported, created, removed, disabled, put to sleep, changed in type. And a scene of 10 balls built by hand | every pair of shapes; the exact box of each in `f64` (`p04_bp.rs`, `p04_geom.rs`) | models rejected: tight box enlarged, no refit, no motion box, every pair listed, huge boxes, pairs of sleeping bodies |
| G4.2 | `at_04_02_pair_order_restore_and_rebuild` | the same scenes; restore tick and rebuild tick in 1 to 300, both ends among the first scenes | ascending key at every tick; state hash, pair list and boxes of every later tick equal the uninterrupted run's, after a rollback restore, after an image read into a new world, and after `rebuild_broadphase` | an unsorted list; a pair order that changes at a rebuild (a comparison of state hashes alone would pass it); boxes made anew at a restore |
| G4.3 | `at_04_03_rays_equal_brute_force` | 10,000 rays for each scene, asked at 20 moments of its 300 ticks | every shape tested (`p04_query.rs`): nearest hit, distance within 1e-4 relative + 1e-5 m, all hits in the order distance then shape index; the hit point and the normal | first hit found in place of the nearest; hits in the order found; a shape tested as its box |
| G4.3 | `at_04_03_overlaps_equal_brute_force` | 10,000 spheres and boxes for each scene, at 20 moments | every shape tested: the set, in ascending shape index | a set from boxes; a tree walk that stops early; a wrong count |
| G4.3, G4.5 (proposed AT-04-06) | `at_04_06_query_arguments` | directions that are not unit, NaN, infinite; negative and infinite lengths; a buffer one short; capsule and hull volumes; a disabled, a sleeping and a filtered body | fixed answers: `InvalidArgument`, `BufferTooSmall` with the count, `Unsupported`; the row of shapes is first checked with the oracle | a NaN that reaches the tree; a direction used without normalising; hits dropped when the buffer is full |
| G4.5 | `at_04_04_body_capacity`, `at_04_04_shape_capacity` | capacities 16 to 4,096 and 16 to 8,192, both ends and four between, log-uniform | filled to the capacity the API reports, then one more: `CapacityExceeded` with the kind and the number; image and hash unchanged; after `reserve` the call succeeds | a hidden larger buffer; a refusal that takes a slot; success for a shape that is not stored |
| G4.5 | `at_04_04_pair_capacity` | pair room 16 to 65,536, both ends and four between | the scene is built so that the brute-force finder counts exactly one pair more than the room; refused twice with that number; image, hash and tick unchanged; after `reserve` the run equals a world that had twice the room from the start | a list cut off at the capacity; a step that is half done; `needed` that is the capacity plus one |
| G4.5 | `at_04_04_a_request_above_the_limit_allocates_nothing` | 2^24 + 1 up to `u32::MAX`, for bodies and shapes, in `WorldConfig` and in `reserve` | a counting allocator: zero allocations; state and capacity unchanged. A request that can be met must be counted | an allocation before the check |
| world bound (proposed AT-04-05) | `at_04_05_commands_refuse_a_position_outside_the_bound` | 3 body types; 6 positions on the faces (accepted); 18 outside, from the first `f32` beyond to `f32::MAX` | fixed answers; the accepted position is stored bit for bit | no bound; a ball; a bound without its edge; a bound on one axis |
| world bound | `at_04_05_the_loader_refuses_a_position_outside_the_bound` | the `position` field of 6 bodies set outside on each axis and side | `BadImage` at the field | a loader that takes it |
| world bound | `at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched` | 12 bodies for each case: at rest on a face, moving in, kinematic and dynamic ones that leave, one that falls out, one thrown out and back; 60 and 120 Hz | the free-fall table of AT-03-01 for the positions; the count between "outside for certain" and "outside at the most", and equal to the stored positions | models rejected: clamped, stopped, counts nothing, counts the face, counts only the tick of leaving, skips kinematic bodies, counts by distance |
| G4.1, world bound | `at_04_05_pairs_with_bodies_far_outside_the_bound` | 8 balls, among them 1e30 m/s, 1e6 m/s and a kinematic one at 1e5 m/s; 120 ticks | the brute-force finder | a broad-phase that finds nothing once a body is far away |
| E5 | `at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4` | the scenes of AT-04-01; 300 ticks; 200 rays and 200 overlaps at five moments | two runs compared; every 60th tick against the brute-force finder | models: an unsorted list changes the pair lines only; huge boxes change the box lines and no state line |
| E6 | `at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4` | the scenes of AT-04-01 with the host's commands; 10 + 1,000 ticks, the first step counted | a counting allocator around `step()`; the reported pairs are the list's length; scenes of 100 shapes or more must have pairs | models counted: a buffer that grows with the pairs, a stable sort, a stack made in every step |
| owed (proposed AT-03-14) | `at_03_14_kinematic_motion` | 40 cases: speed 1 to 20 m/s, g 1 to 20, 0.25 to 4 s, damping 0.1 to 2, gravity scale 0.5 to 2, spin 0 to 10 rad/s | `x0 + v t` within AT-03-01's bound; the velocity unchanged, bit for bit; a static body does not move | gravity or damping on a kinematic body (the review's mutation M16) |
| owed (proposed AT-03-15) | `at_03_15_sums_of_products_are_rounded_once` | 2,000 cases of sums that cancel and are exact in `f64` | the exact value | a sum in `f32` (mutation M08b) |
| owed (proposed AT-03-16) | `at_03_16_free_lists_are_stacks` | 600 random creates and destroys, room for 24 | a model stack | first in, first out (mutation M13); lowest free index |
| owed (proposed AT-03-17) | four tests `at_03_17_*` | 12 cases each | the rules of D-039: a restore removes later assets; a push on a body with no mass is `Unsupported`; a hull of a missing asset is `AssetMissing`; the loader refuses a push on a static or kinematic body | each rule left out |

## 10. Risks, and what happens if a test cannot pass honestly

The rule for all of them: if a test cannot pass with honest code, the build run writes
BLOCKED in NOTES with the evidence and stops. It does not change a test, a tolerance or a
range, and it does not detect a scene.

- **R1. The locked image format** (section 0, point 1). Under B the build run cannot
  finish G4.2 without your patch.
- **R2. Time in CI.** The job limit is 30 minutes for format, lint, tests in debug and in
  release. Today the debug tests of Phase 3 take about 90 s here (RUN). The oracle of
  AT-04-01 looks at every pair of up to 2,000 shapes at every tick; my estimate for its
  side alone is a few minutes in debug on this PC (not measured as a whole: the test
  stops at the stub). The viewer's crates add build time in two profiles. If the job
  does not fit, the answer is yours (the limit is in a locked file); the run does not
  shorten a test.
- **R3. The viewer's crates on the Linux runner** may need system packages to build.
  UNVERIFIED either way. The workflow is locked and has no install step. The build run
  finds out in a scratch clone before it adds the package; if a package is needed, it
  asks before the workspace changes.
- **R4. The rule with no tolerance** (a box contains the exact reach box): C2.
- **R5. A broad-phase without motion boxes is certain to be caught at 60 Hz only.** At
  120 Hz a body at 20 m/s moves 0.167 m in a tick, less than the margins of two fresh
  boxes together. The engine runs the scenes at both rates.
- **R6. Rules that never met an engine** (section 0, point 6). The query band and the
  4 `f32` steps of a hit point are the likeliest to be too tight or too loose.
- **R7. A hull with faces that are nearly in one plane**: the ray and the overlap of the
  engine and of the oracle may disagree inside the band's edge. The scenes draw hulls
  from random points; no test builds a degenerate one on purpose.
- **R8. The scene generator uses the platform's `f64` `ln` and `exp`** (`Rng::log_range`).
  If two platforms rounded one differently, the hash lines would differ for a reason that
  is the test's. Phase 3's scenes use the same generator and are equal on the three CI
  platforms today (INFERENCE that Phase 4's will be).
- **R9. Memory.** The default pair capacity and the two trees add about 2 MB to a default
  world (my estimate; the build run prints the formula, `ARCHITECTURE.md` 8).

## 11. Unclear or contradictory text in the specs

Each reading decided how a test is written. The ones I ask you about are in D-041.

- **U1.** `MATH.md` 5.2 and `SNAPSHOT.md` 4 (boxes in the image, new format version)
  against the locked helpers that hold version 1. Section 0, point 1.
- **U2.** `ARCHITECTURE.md` 4.2: "Beyond it the engine still runs". D-034: the bound "is
  enforced". Reading: commands and the loader refuse; the step still runs and counts.
- **U3.** `World::shift_origin` is in the API block of `ARCHITECTURE.md` 6 and 4.2 ("an
  ordinary, snapshotted state change"). No roadmap phase names it and no test asks for
  it. Not planned for Phase 4. With an enforced bound a large world needs it: asked.
- **U4.** `ARCHITECTURE.md` 8 gives a fixed limit for bodies and shapes (2^24) and none
  for pairs. `reserve(Pairs, u32::MAX)` would ask for tens of gigabytes (8 bytes for each pair)
  and end the process when the memory is not there (the same gap as finding m10, which you put into the Phase 5 plan).
  Not tested. Asked: a limit for pairs too?
- **U5.** AT-04-01: "nothing else than pairs whose enlarged AABBs overlap or that a
  motion box gives" says nothing if a box may be anything. Reading: the three rules of
  `bp::check_boxes` (one box for each shape in use; it contains the reach box; a new or
  changed box is at most the reach box, or the box of the step's motion, grown by
  `AABB_MARGIN` and the slack). A motion box may use the whole body's radius.
- **U6.** AT-04-01, "sizes from 0.01 to 100 m": the largest dimension of a shape.
  "Kinematic bodies at up to 20 m/s": one at 20 m/s in every scene.
- **U7.** AT-04-03, "1e4 random rays and 1e4 random query boxes and spheres per scene":
  10,000 volumes in all, boxes and spheres mixed. "Queried between ticks": at 20 moments.
- **U8.** AT-04-03, "the same hit shape": when two shapes are hit within the tolerance of
  each other, either may be first. The oracle asks about the shape shrunk and grown by
  the band: inside the shrunk one a hit must be reported, outside the grown one it must
  not.
- **U9.** `MATH.md` 5.4, "sorted by distance, then shape index": an overlap has no
  distance, so ascending shape index.
- **U10.** No text says whether a query finds a disabled or a sleeping body, or whether a
  disabled body has pairs. C6.
- **U11.** No text says what a ray does that starts inside a shape. C9.
- **U12.** No call returned "the engine's pair list". `debug_pairs` is new.
- **U13.** AT-04-04's ranges are read as ranges of the capacity.
- **U14.** `in_use(Pairs)`: the pairs of the last completed step.
- **U15.** `ARCHITECTURE.md` 5, stage 6, gives an awake dynamic shape the box of its
  motion. Nothing sweeps in Phase 4. The tests pass a refit to the end pose and a refit to
  the whole motion.
- **U16.** E5 and E6: "AT-03-09's CI hash comparison, with each phase's scenes added" and
  "AT-03-10, with each phase's scenes added". Phase 3's files are locked, so the scenes
  are added as new files with new test names that carry the old numbers.
- **U17.** AT-04-04: exactly 2^24 bodies is allowed and is not tested (the memory).
- **U18.** `MATH.md` 5.3: "the filter allows it" and "no joint between the bodies
  disables collision". Phase 4 has no filter and no joint.
- **U19.** "A moving kinematic" body: one whose linear or angular velocity is not zero.
- **U20.** G4.5, "the documented status and counters": `CapacityExceeded` with the kind
  and the number, `capacity`, `in_use` and `StepReport.pairs`.

## 12. Sources opened in this run

- The project's own documents, opened and quoted: `ROADMAP.md`, `ACCEPTANCE.md` (Phase 4
  and sections 1, 4, 5 and 7), `MATH.md` 5, `ARCHITECTURE.md` 4.2, 5, 6 and 8, `SNAPSHOT.md`,
  `NETCODE.md` 3 and 6, `BRIEF.md` 8, 8.1 and 12, the locked Phase 3 helpers and the CI
  file. VERIFIED.
- crates.io pages of the viewer's crates: read by a fetch sub-agent on 2026-12-14, not by
  me. UNVERIFIED by me.
- C. Ericson, "Real-Time Collision Detection" (2005), named in `p04_geom.rs` for the slab
  test, the closest point on a triangle and the separating axes. **Not opened in this
  run.** The code was written from the mathematics; the section numbers in the file's
  header are from memory. UNVERIFIED.
- Box2D's dynamic tree (C1): not opened in this run. The build run opens it. UNVERIFIED.
- `MATH.md` 5.3 cites Box2D issue 186 as verified in Phase 0; not opened again.

## 13. What the oracles and wrong models showed

All RUN on this PC (Windows 11, Rust 1.100.1), in debug and in release.

- **The whole workspace, `cargo test --workspace --locked --no-fail-fast`, debug and
  release: 221 tests pass and 15 fail, the same in both.** The 31 locked tests of Phase 3
  pass (1 + 1 + 4 + 5 + 13 + 7). The 183 unit tests pass (`phys_math` 56, `phys_world` 71,
  `phys_collision` 22, `phys_dynamics` 26, `phys_bench` 8). The 7 owed tests pass. The 15
  Phase 4 tests fail, each for its reason:

  | Tests | Fail at |
  |---|---|
  | `at_04_01`, `at_04_02`, the E5 test, the E6 test, `at_04_05_pairs_…` | `broadphase.rs:48`, "not implemented: Phase 4 build run: World::in_use" |
  | the three `at_04_04_*` of `p04_capacity`, and `p04_reserve` | `broadphase.rs:41`, "… World::capacity" |
  | `at_04_03_rays…`, `at_04_06` | `query.rs:80`, "… World::ray_cast_all" |
  | `at_04_03_overlaps…` | `query.rs:99`, "… World::overlap" |
  | `at_04_05_commands…` | `create_body` outside the bound returned `Ok` where `InvalidArgument` is expected |
  | `at_04_05_the_loader…` | "the loader took the image; the bound is 4000 m" |
  | `at_04_05_a_body_that_leaves…` | "0 bodies reported outside the bound; by the formula 5 are outside for certain and 6 at the most" |

- **Pairs.** The pass rules accept a model that follows `MATH.md` 5.2 and 5.3 at 60 and
  120 Hz and reject seven wrong models. With the pair rule alone, the model that enlarges
  the tight box is missing "two shapes 15 mm apart" in some tick, in AT-04-01's own words.
- **Queries.** On 300 planned shapes and 2,000 queries for each seed, the rule for the
  nearest hit rejects "the first hit found" in 325, 102 and 70 queries; the order rule
  rejects "in the order found" in 475, 293 and 374; a query that tests boxes is rejected
  in more than 1,800 of 2,000, for rays and for volumes. The floor is 20 of 2,000.
  A census with the oracle alone (temporary code, removed): of 10,000 rays of a scene
  2,041 to 4,319 hit a shape and 101 to 1,002 hit more than one; 1,813 to 4,009 of
  10,000 volumes touch a shape. So the scenes do exercise the rules.
- **Capacity.** For all 18 cases the brute-force finder counts exactly the pairs the scene
  was built for (room 16: 9 bodies, 17 pairs; room 65,536: 559 bodies, 65,537 pairs).
- **World bound.** With the Phase 3 engine's own paths and the count taken from the
  stored positions (temporary code, removed), the rule passes in all 24 cases; the worst
  position error is 0.45 to 0.50 of what AT-03-01's bound allows. Seven wrong models of
  the count are rejected. The first `f32` beyond 4,000 is asserted to be one gap away.
- **No allocation.** The four pair models: the one sized at the start is not counted, the
  three others are. With the pair checks switched off (temporary, reverted) the Phase 3
  step ran the 15 scenes for 1,010 ticks each with the commands between the steps and
  allocated nothing, so the scenes and the counter work.
- **Owed tests.** Each rejects its wrong models (gravity and damping on a kinematic body;
  sums in `f32`; first in, first out) before it asks the engine.

## 14. What this run did not do

- No engine code. No locked file, test, tolerance or config changed.
- **No Phase 4 test ran past its first engine call** (there is no engine to call).
- No mutation of the engine (the N-mutations of AT-04-01, 02 and 04 are the gate
  review's).
- The patch for the locked Phase 3 helpers (option B) and the patch for the CI file are
  described, not made.
- The viewer: nothing built; its crates were not downloaded or compiled; the licences of
  the crates they pull in were not checked.
- No benchmark.
- `ACCEPTANCE.md` has no line yet for AT-03-14 to AT-03-17, AT-04-05 and AT-04-06: the
  proposals are BC-49 to BC-51.
