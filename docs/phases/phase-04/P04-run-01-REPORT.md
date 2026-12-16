# P04 run 01: PLAN report

Sections 1 to 7 are written by gate.py. Section 8 is Claude Code's own account: claims, not evidence. Section 9 is yours.

## 1. Verdict

**RED**

GREEN means the automatic checks passed. It does not mean the phase passed.

Failures:
- Locked test p04_alloc::at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4 in 'acceptance-debug': FAILED
- Locked test p04_bound::at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched in 'acceptance-debug': FAILED
- Locked test p04_bound::at_04_05_commands_refuse_a_position_outside_the_bound in 'acceptance-debug': FAILED
- Locked test p04_bound::at_04_05_pairs_with_bodies_far_outside_the_bound in 'acceptance-debug': FAILED
- Locked test p04_bound::at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it in 'acceptance-debug': FAILED
- Locked test p04_bound::at_04_05_the_loader_takes_every_image_the_engine_writes in 'acceptance-debug': FAILED
- Locked test p04_capacity::at_04_04_body_capacity in 'acceptance-debug': FAILED
- Locked test p04_capacity::at_04_04_pair_capacity in 'acceptance-debug': FAILED
- Locked test p04_capacity::at_04_04_shape_capacity in 'acceptance-debug': FAILED
- Locked test p04_determinism::at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4 in 'acceptance-debug': FAILED
- Locked test p04_image::at_03_08_the_image_holds_the_enlarged_boxes in 'acceptance-debug': FAILED
- Locked test p04_pairs::at_04_01_pairs_equal_brute_force in 'acceptance-debug': FAILED
- Locked test p04_pairs::at_04_02_pair_order_restore_and_rebuild in 'acceptance-debug': FAILED
- Locked test p04_queries::at_04_03_overlaps_equal_brute_force in 'acceptance-debug': FAILED
- Locked test p04_queries::at_04_03_rays_equal_brute_force in 'acceptance-debug': FAILED
- Locked test p04_queries::at_04_06_query_arguments in 'acceptance-debug': FAILED
- Locked test p04_reserve::at_04_04_a_request_above_the_limit_allocates_nothing in 'acceptance-debug': FAILED
- Locked test p04_alloc::at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4 in 'acceptance-release': FAILED
- Locked test p04_bound::at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched in 'acceptance-release': FAILED
- Locked test p04_bound::at_04_05_commands_refuse_a_position_outside_the_bound in 'acceptance-release': FAILED
- Locked test p04_bound::at_04_05_pairs_with_bodies_far_outside_the_bound in 'acceptance-release': FAILED
- Locked test p04_bound::at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it in 'acceptance-release': FAILED
- Locked test p04_bound::at_04_05_the_loader_takes_every_image_the_engine_writes in 'acceptance-release': FAILED
- Locked test p04_capacity::at_04_04_body_capacity in 'acceptance-release': FAILED
- Locked test p04_capacity::at_04_04_pair_capacity in 'acceptance-release': FAILED
- Locked test p04_capacity::at_04_04_shape_capacity in 'acceptance-release': FAILED
- Locked test p04_determinism::at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4 in 'acceptance-release': FAILED
- Locked test p04_image::at_03_08_the_image_holds_the_enlarged_boxes in 'acceptance-release': FAILED
- Locked test p04_pairs::at_04_01_pairs_equal_brute_force in 'acceptance-release': FAILED
- Locked test p04_pairs::at_04_02_pair_order_restore_and_rebuild in 'acceptance-release': FAILED
- Locked test p04_queries::at_04_03_overlaps_equal_brute_force in 'acceptance-release': FAILED
- Locked test p04_queries::at_04_03_rays_equal_brute_force in 'acceptance-release': FAILED
- Locked test p04_queries::at_04_06_query_arguments in 'acceptance-release': FAILED
- Locked test p04_reserve::at_04_04_a_request_above_the_limit_allocates_nothing in 'acceptance-release': FAILED

Needs approval:
- none

Warnings:
- Command 'workspace-tests' failed with exit code 101 (can be expected in a plan run; read the output)
- Command 'acceptance-debug' failed with exit code 101 (can be expected in a plan run; read the output)
- Command 'acceptance-release' failed with exit code 101 (can be expected in a plan run; read the output)
- 13 code markers to read (see the marker list)

## 2. Identity

- Time: 2026-12-15T21:45:32-04:00
- System: Windows-11-10.0.26300-SP0
- Tools: rustc 1.100.1 (20ddd0171 2026-11-25); cargo 1.100.1 (3acc79c0c 2026-11-05); Python 3.15.2
- Commit: 8cd5dbf65561d86a764267d62caf65a45022e4fa (branch main)
- Compared against: phase-03-approved
- **Lock code: d7930a53a7ad** (must equal the code you wrote down)
- Code saved by the outside copy: d7930a53a7ad (matches)
- Gate script matches the locked version: yes
- Gate script run from inside the project: no

## 3. Gate criteria (copied from the roadmap)

```markdown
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
- [E10] From phase 4: I opened the listed scenes.
- [E11] I approve: tag and lock, following PROMPTS.md.

## Phase 4 — Broad-phase, queries and a debug viewer
Goal: find every candidate pair, and see what the engine is doing.
- [G4.1] Pairs equal brute force on randomized moving scenes with large size ratios.
- [G4.2] Pair order is deterministic, including after restore.
- [G4.3] Ray and overlap queries equal brute force.
- [G4.4] Viewer with camera, spawn, pause, single step, AABB drawing and stats, using instancing and no physics code of its own.
- [G4.5] Going past the body or pair capacity gives the documented status and counters; nothing is left out without being reported.
```

## 4. Automatic checks

| Command | Exit | Seconds | Passed | Failed | Ignored | Filtered |
|---|---|---|---|---|---|---|
| `cargo fmt --all --check` | 0 | 2.0 | - | - | - | - |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | 3.0 | - | - | - | - |
| `cargo test --workspace --locked --no-fail-fast` | 101 | 104.1 | 221 | 17 | 0 | 0 |
| `cargo test -p phys_acceptance --locked --no-fail-fast` | 101 | 96.0 | 38 | 17 | 0 | 0 |
| `cargo test -p phys_acceptance --release --locked --no-fail-fast` | 101 | 22.9 | 38 | 17 | 0 | 0 |

- Locked acceptance tests: 55
- New acceptance tests not yet locked: none
- Locked files modified: none
- Locked files deleted: none
- New protected files: none
- Forbidden crates: none
- Core crate rule problems: none

Code markers (a text scan: it can miss things and can flag harmless lines):

```
FAIL unfinished code: crates/phys_world/src/broadphase.rs:4: //! **Phase 4 plan run: signatures only.** Every body is `unimplemented!()`. The build run
FAIL unfinished code: crates/phys_world/src/broadphase.rs:35: unimplemented!("Phase 4 build run: World::reserve")
FAIL unfinished code: crates/phys_world/src/broadphase.rs:41: unimplemented!("Phase 4 build run: World::capacity")
FAIL unfinished code: crates/phys_world/src/broadphase.rs:48: unimplemented!("Phase 4 build run: World::in_use")
FAIL unfinished code: crates/phys_world/src/broadphase.rs:57: unimplemented!("Phase 4 build run: World::out_of_range_bodies")
FAIL unfinished code: crates/phys_world/src/broadphase.rs:63: unimplemented!("Phase 4 build run: World::rebuild_broadphase")
FAIL unfinished code: crates/phys_world/src/broadphase.rs:72: unimplemented!("Phase 4 build run: World::debug_pairs")
FAIL unfinished code: crates/phys_world/src/broadphase.rs:80: unimplemented!("Phase 4 build run: World::debug_aabbs")
FAIL unfinished code: crates/phys_world/src/lib.rs:13: //! and every one of them is `unimplemented!()`.
FAIL unfinished code: crates/phys_world/src/query.rs:5: //! **Phase 4 plan run: signatures only.** Every body is `unimplemented!()`. The rules
FAIL unfinished code: crates/phys_world/src/query.rs:67: unimplemented!("Phase 4 build run: World::ray_cast")
FAIL unfinished code: crates/phys_world/src/query.rs:80: unimplemented!("Phase 4 build run: World::ray_cast_all")
FAIL unfinished code: crates/phys_world/src/query.rs:99: unimplemented!("Phase 4 build run: World::overlap")
```

## 5. What changed

Uncommitted:
```
(clean)
```

Diff summary against the comparison point:
```
 acceptance/tests/p04_alloc.rs                 |   206 +
 acceptance/tests/p04_bound.rs                 |  1316 +++
 acceptance/tests/p04_capacity.rs              |   569 +
 acceptance/tests/p04_determinism.rs           |   425 +
 acceptance/tests/p04_image.rs                 |   617 +
 acceptance/tests/p04_owed.rs                  |  1204 ++
 acceptance/tests/p04_pairs.rs                 |   513 +
 acceptance/tests/p04_queries.rs               |   958 ++
 acceptance/tests/p04_reserve.rs               |   143 +
 acceptance/tests/support/p03_image.rs         |    41 +-
 acceptance/tests/support/p03_layout.rs        |   130 +-
 acceptance/tests/support/p04.rs               |    34 +
 acceptance/tests/support/p04_bp.rs            |   563 +
 acceptance/tests/support/p04_counting.rs      |   235 +
 acceptance/tests/support/p04_geom.rs          |   642 +
 acceptance/tests/support/p04_query.rs         |   687 ++
 acceptance/tests/support/p04_scene.rs         |   894 ++
 acceptance/tests/support/p04_stored.rs        |   215 +
 crates/phys_math/src/aabb.rs                  |    14 +
 crates/phys_math/src/lib.rs                   |     5 +-
 crates/phys_world/src/body.rs                 |    15 +-
 crates/phys_world/src/broadphase.rs           |    82 +
 crates/phys_world/src/config.rs               |    16 +-
 crates/phys_world/src/error.rs                |     3 +
 crates/phys_world/src/lib.rs                  |    10 +-
 crates/phys_world/src/query.rs                |   101 +
 crates/phys_world/src/state.rs                |     3 +
 crates/phys_world/src/world.rs                |    18 +-
 docs/DECISIONS.md                             |   298 +-
 docs/STATUS.md                                |   198 +-
 docs/phases/phase-03/P03-run-03-DIFF.md       | 15073 ++++++++++++++++++++++++
 docs/phases/phase-03/P03-run-03-REPORT.md     |  1343 +++
 docs/phases/phase-03/P03-run-03-evidence.json |   105 +
 docs/phases/phase-04/NOTES.md                 |   289 +
 docs/phases/phase-04/P04-accept-more.patch    |    40 +
 docs/phases/phase-04/P04-accept.patch         |   288 +
 docs/phases/phase-04/P04-locked.patch         |   346 +
 docs/phases/phase-04/P04-test-REVIEW.md       |   400 +
 docs/phases/phase-04/PLAN.md                  |   676 ++
 docs/research/BRIEF_CHANGES.md                |   326 +
 docs/spec/ARCHITECTURE.md                     |    37 +-
 docs/spec/MATH.md                             |     9 +
 docs/spec/NETCODE.md                          |    31 +-
 docs/spec/SNAPSHOT.md                         |    55 +-
 tools/bench/src/main.rs                       |     2 +
 tools/gate/protected.lock.json                |    48 +-
 46 files changed, 29141 insertions(+), 82 deletions(-)
```

## 6. Full text of new or changed acceptance tests and specs

None.

### PLAN.md (the coding agent's plan)

```markdown
# Phase 4 plan: broad-phase, queries and a debug viewer

- Run type: plan (2026-12-14), then plan fix (2026-12-15) on your answers, which are
  **D-042** in `docs/DECISIONS.md`, then plan fix run 2 (2026-12-15) on the test review
  (`P04-test-REVIEW.md`) and your order, **D-043**. Lock code of the three orders:
  379150d4eb76.
- **Status: your answers and the review's findings are in this plan and in the tests. No
  Phase 4 test is locked yet.** The tests in `acceptance/tests/p04_*.rs` are written: 24.
  17 of them fail at the engine's `unimplemented!()` stubs, at the missing world bound, at
  the missing pair limit or at image format version 1; 7 pass, because they hold Phase 3
  code in place (section 9). No engine code of Phase 4 exists.
- **What has to happen before a build run:** you lock the Phase 4 tests (a second look at
  what run 2 changed is yours to order), and apply `P04-locked.patch` (two helpers of
  Phase 3) and `P04-accept.patch` (`ACCEPTANCE.md`). The font licences are accepted for the
  viewer only (D-043, point 5). `P04-accept-more.patch`, one sentence of AT-04-04 about
  pairs (BC-52), is offered and was not ordered.
- Words in quotation marks after a file name are copied from that file.
- Labels: RUN means I ran it in this run and saw the output. NOT RUN means I did not.
  VERIFIED, INFERENCE and UNVERIFIED are for claims about sources (section 12).

## 0. What the review must check hardest

1. **The patch to the two locked helpers of Phase 3, `P04-locked.patch`** (D-042, point 1:
   option B, the boxes are saved and hashed, image format version 2, a shape record of 104
   bytes). The helpers, `acceptance/tests/support/p03_image.rs` and `p03_layout.rs`, then
   know versions 1 and 2, each with its own table; nothing that they check of version 1
   is looser. They do not say which version the engine must write. `p04_image.rs` does.
   NOTES.md has what was run: the 31 tests of Phase 3 pass with the patch on today's
   engine and on a throwaway engine that writes version 2, and wrong version 2 engines are
   refused. In run 2 its rule for a box became the loader's own, `min <= max` (D-043,
   point 6).
   - **One rule here is mine and not yours yet: the loader does not judge whether a stored
     box holds its shape** (C3). My first rule, to refuse such an image, fails two locked
     tests.
2. **The world bound** (section 5; AT-04-05, five tests in `p04_bound.rs`): your decisions
   (D-042, point 2). **The loader takes a body outside and counts it.** My reading of
   "counts them like step does" is a new read-only call, `World::out_of_range_bodies`,
   because `read_image` returns a world and no report.
3. **Rules that no spec gives and that tests now hold** (AT-04-06, and parts of AT-04-01 to
   AT-04-04; section 11 has all of them). Accepted by you (D-042, points 3 and 4): a
   disabled body has no pairs and is not found by a query, a sleeping one is found; shapes
   are solid for a ray; an overlap query takes a sphere or a box, and a capsule or a hull
   as the query volume is `Unsupported` until Phase 6. Not named in your answers: a new
   enlarged box may be at most 1e-5 m plus 1e-5 of its size and distance larger than
   "reach box plus `AABB_MARGIN`" (point 7 below).
4. **CI does not compare the Phase 4 hash file.** The locked workflow takes
   `p03-hashes-*` only. Gate item E5 for Phase 4's scenes needs a change of that file. It
   comes as a patch in the build run (D-042, point 6; section 8 has the exact change).
5. **Seven new tests pass before the build run** (`p04_owed.rs`). The gate check warns
   about each. That is as it must be: they are the locked tests the Phase 3 gate review
   found missing, for code that exists. Each runs wrong models of its rule first.
6. **All 24 tests have met an engine that passes them:** the reviewer's throwaway engine,
   which has queries (section 13). It is one engine, written by one model. An engine that
   works in another way and is right could still meet a rule that is too tight.
7. **New tolerances.** Every one is a named constant with its reason beside it:
   `bp::BOX_SLACK_ABS` and `BOX_SLACK_REL` (1e-5); `query::POINT_GAPS` (4 `f32` steps) and
   `query::NORMAL_TOLERANCE` (1e-3, new in run 2) in `p04_query.rs`; `NORMAL_LENGTH` and
   `NORMAL_AGAINST` (1e-3) in `p04_queries.rs`. AT-04-03's own "1e-4 relative + 1e-5 m" is
   used as written.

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
| 0 | **Yours, before the run:** `P04-locked.patch` and `P04-accept.patch`; the lock | the 31 tests of Phase 3 pass with the patch |
| 1 | `phys_math::Aabb`: join, grow, overlap, contains. `phys_collision`: the tight box of a sphere, a box, a capsule and a hull at a pose; the reach box; the box of a motion. Computed as C2 says | unit tests: every box holds every corner and extreme point of its shape, over random poses and sizes from 0.01 to 100 m |
| 2 | The dynamic tree in `phys_collision` (C1): node pool, insert, remove, move, walk with a fixed stack, rebuild in ascending shape index | unit tests: every leaf is reachable once; a parent holds its children; a box query equals a loop over all leaves; the height stays under the stack's room |
| 3 | The broad-phase in `phys_world`: a box for every shape; commands that create, move or remove a shape update the tree in the same call; stage 1 finds and sorts the pairs (C4, C5); the refit of stages 6 and 8; `StepReport.pairs`; `debug_pairs`, `debug_aabbs`, `in_use`, `capacity`, `rebuild_broadphase` | `at_04_01_pairs_equal_brute_force`; `at_04_02_pair_order_restore_and_rebuild` (its restore part passes after step 4) |
| 4 | The boxes in the image, the rollback snapshot and the hash; format version 2; the rule for the box that is used (C3) | all of AT-03-08 again, with your patch; `at_03_08_the_image_holds_the_enlarged_boxes`; AT-04-02 complete |
| 5 | `reserve` for bodies, shapes, assets and pairs; the pair capacity and its limit of 2^24 | `at_04_04_body_capacity`, `at_04_04_shape_capacity`, `at_04_04_pair_capacity`, `at_04_04_a_request_above_the_limit_allocates_nothing` |
| 6 | The world bound: commands, the count in `StepReport` and in `World::out_of_range_bodies`; the loader stays without a bound (section 5) | `at_04_05_commands_refuse_a_position_outside_the_bound`, `at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it`, `at_04_05_the_loader_takes_every_image_the_engine_writes`, `at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched`, `at_04_05_pairs_with_bodies_far_outside_the_bound` (its pairs need step 3, its count this step) |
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
| `CapacityKind::Pairs`; `Capacities.pairs`, default 65,536, at most 2^24 | "candidate pairs" in section 8 | the default is four pairs for each shape of the default shape capacity; more than 2^24 is `InvalidArgument` (D-042, point 5) |
| `World::out_of_range_bodies() -> u32` | nothing | **new** (plan fix run; D-042, point 2, the run's reading): the number of bodies outside the world bound now. After a load it is the loader's count. Computed from state, not state; answers in a poisoned world |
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
| `StepReport.out_of_range_bodies` | nothing | **new** (section 5; D-042, point 2). Placeholder 0 |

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

**C3. The enlarged boxes are saved and hashed** (D-042, point 1: option B; `MATH.md` 5.2;
`SNAPSHOT.md` 4).
- Image format version 2: a shape record has `aabb_min` at offset 80 and `aabb_max` at 92,
  both Vec3, and is 104 bytes long. The engine's loader lists version 2 only.
- `P04-locked.patch` changes the two locked helpers. They know both versions, each with
  its own table, so the patch can be applied before the build run and no test is red in
  between. An engine that stays at version 1 fails `p04_image.rs`.
- **The loader does not judge whether a stored box holds its shape.** It refuses a number
  that is not finite, a minimum above a maximum and a box in a free slot, and keeps the
  bytes of every other box. (This plan said before that it refuses a box that does not
  hold the reach box. With that rule two locked tests fail: AT-03-08, "no change of
  bodies.position was accepted by the loader in any of the worlds", and AT-03-12.)
- **The box the broad-phase uses** is the stored one if it holds the reach box, and else
  the box a refit gives. So a wrong box in an image costs no pair, and a world and its
  loaded copy find the same pairs. One comparison for each shape that is walked; the
  build run measures it (E7). The tree leaf holds the box that is used.
- A bound that no finite `f32` can hold is stored as the largest finite `f32`: the engine
  must never write an image its loader refuses (D-042, point 2).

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
the larger capacity from the start". A request above 2^24 bodies, shapes or pairs is
refused with `InvalidArgument` before anything is allocated, in `World::new` too.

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
shape hits it at distance 0, at its origin, with the normal against the ray (D-043, point
4). Every other hit has the shape's outward surface normal at the hit point (D-043, point
2); at an edge or a corner, that of any face that meets there. The
direction must have a length within 1e-3 of 1 and is then normalised, as a rotation is
(`ARCHITECTURE.md` 6). `max_distance` is finite and not negative; 0 is allowed. Anything
else, and any NaN or infinity, is `InvalidArgument`. A buffer that is too small is
`BufferTooSmall` with the count needed.

**C10. What an overlap is.** Touching counts. The query volume is a sphere or a box in
Phase 4; a capsule or a hull is `Unsupported` (code 14) until the narrow-phase exists.
Reason: capsule against hull needs the general distance of two convex shapes.

**C11. The world bound:** section 5.

**C12. The viewer is not part of the engine:** section 6.

**C13. New state, the snapshot and the hash** (CLAUDE.md, "Determinism"). The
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

The rules, accepted or changed by you (D-042, point 2). The five tests of AT-04-05 hold
them:

| Where | Rule | Returns |
|---|---|---|
| What "inside" is | every coordinate of the stored position, the centre of mass, is within 4,000 m of zero; 4,000 m itself is inside | |
| `create_body` | a position outside is refused; nothing changes, no slot is taken | `InvalidArgument`, the code it already gives for a number that is not finite |
| `set_body_state` | the same | `InvalidArgument` |
| the loader of an image | **"any image the engine writes, its loader must accept."** A body outside is taken as it is and counted: `World::out_of_range_bodies` of the loaded world. Only a position that is not finite is refused | `Ok`; `BadImage` at the field for NaN and infinity |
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
- **The count covers disabled bodies.** A disabled body that is outside is outside, and
  it comes back into the simulation there when it is enabled.
- The broad-phase must go on working with bodies far outside: the test has bodies at
  1e30 m/s and 1e6 m/s, and every pair of the others must still be found.

Known consequences, named to you in D-041 (point 2 e) and not changed by your answer:
1. A loaded world can hold bodies outside that no command could have put there. The
   commands keep their bound in such a world (tested).
2. **`set_body_state` cannot change the velocity of a body that is outside** without
   also moving it inside: it takes the whole state.
3. **Which point of a body the bound is on.** The image holds the centre of mass, and the
   loader and the count use it. `create_body` gets the origin, and a new body has no
   shape, so the two are the same point. For `set_body_state` on a body whose shapes put
   its centre of mass away from its origin it is the stored position too, so that one rule
   holds everywhere (D-042, point 2). **Tested since plan fix run 2** (finding m3), for the
   command, the count and the loader. `create_shape` can still move a centre of mass
   across the face, and is not refused; no test holds that.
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

**Accepted by you** (D-042, point 7). The versions were resolved, downloaded and compiled
in the plan fix run, in a test package outside the project (below). The build run pins
each with `=` in the package's `Cargo.toml`; `Cargo.lock` pins the rest.

| Crate | Version | Licence | Why | Effect on determinism |
|---|---|---|---|---|
| `wgpu` | 30.0.2, the newest 30.x | MIT OR Apache-2.0 | drawing (BRIEF section 8: "[PROPOSED] One wgpu + egui renderer for desktop and web") | none: no engine crate depends on it |
| `winit` | 0.30.13 | Apache-2.0 | window and input | none |
| `egui`, `egui-wgpu`, `egui-winit` | 0.38.0 | MIT OR Apache-2.0 | the panels: buttons, stats | none |
| `bytemuck` | 1.25.2 | Zlib OR Apache-2.0 OR MIT | vertex and instance data as bytes, without `unsafe` | none |
| `pollster` | 1.0.3 | MIT OR Apache-2.0 | waits for the graphics device at start | none |

- **`wgpu` is 30.x and not the newest 31.0.1**, because `egui-wgpu` 0.38.0 asks for
  `wgpu` `^30.0`.
- **`egui` needs its feature `default_fonts` named**, or a font of the viewer's own: in
  0.38.0 the default features are empty, and without a font no text is drawn.
- `egui-winit`'s default features are `clipboard`, `links`, `wayland`, `x11` and winit's
  defaults. The plan turns the defaults off and takes `wayland` and `x11` only: clipboard
  and links pull more crates and the viewer needs neither.
- The pinned toolchain is Rust 1.100.1; the highest minimum that was reported for these
  crates is 1.95 (egui).
- **The licences, transitive crates included** (your order; VERIFIED on 2026-12-15 from
  the `Cargo.lock` of the test package and the `license` field of each crate's own
  `Cargo.toml`, through `cargo metadata`). `Cargo.lock` names 322 crates for all systems;
  built on Windows 131, Linux 160, macOS 125.
  - 313 of them can be used under MIT, Apache-2.0, BSD, Zlib, ISC or 0BSD alone. Two of
    these offer a copyleft licence as one choice, and the project takes the other:
    `self_cell` 1.3.0 (Apache-2.0 OR GPL-2.0-only), `r-efi` 7.2.0 (MIT OR Apache-2.0 OR
    LGPL-2.1-or-later).
  - **Not MIT, Apache-2.0, BSD or Zlib:**

    | Crate | Licence | What it is |
    |---|---|---|
    | **`epaint_default_fonts` 0.38.0** | (MIT OR Apache-2.0) **AND OFL-1.1 AND Ubuntu-font-1.0** | **the fonts egui draws text with.** Font licences: free to use and to ship inside a program, with conditions: the licence text goes with the fonts, they may not be sold by themselves, and a changed font needs another name |
    | `yoke`, `yoke-derive` 0.8.4; `zerofrom`, `zerofrom-derive` 0.1.8 | Unicode-3.0 | permissive, in the manner of MIT |
    | `unicode-ident` 1.0.27, `unicode-properties` 0.1.5 | (MIT OR Apache-2.0) AND Unicode-3.0 | the same, for the Unicode tables |
    | `clipboard-win` 5.5.0, `error-code` 3.4.0 | BSL-1.0 (Boost) | permissive. Named in `Cargo.lock` and built on none of the three systems |

  - **"Fonts OFL-1.1 and the Ubuntu font licence: accepted for the viewer only"** (D-043,
    point 5). No engine crate, and no binding, may depend on `epaint_default_fonts`. What
    the licences say is from memory and not from their texts: UNVERIFIED. The build run
    reads the texts and puts them beside the viewer.
  - 50 crates have no licence file in their package, only the field (all of the egui
    family and the macOS `objc2` family among them). That matters when a binary of the
    viewer is given to others: the notices have to be collected from the repositories.
  - The build run makes the list again from the real `Cargo.lock` and stops if a crate is
    new to it.
- The test package compiled on this PC in about a minute and found a graphics adapter. It
  was built for Windows only; Linux and macOS are resolved, not compiled (R3).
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
| 8 | no physics code of its own | `cargo tree -p sandbox_desktop` shows no physics or collision library. **It cannot show code that the viewer writes itself, so the gate review reads the viewer's source as well** (finding m6): every motion comes from `World::step()`, every query from `phys_world`, and there is no integrator, no pair test and no ray test in it |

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

Test names are `file::function` in `acceptance/tests/`. "Proposed" means: its line is not
in `ACCEPTANCE.md` yet. It is in `P04-accept.patch` (BC-49 to BC-51 of
`docs/research/BRIEF_CHANGES.md`), which you apply when the Phase 4 tests are locked.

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
| E4 restore covers every new piece of state | AT-03-08 with the patched helpers; `p04_image::at_03_08_the_image_holds_the_enlarged_boxes`; the restore part of AT-04-02 (boxes and lists after a restore, both snapshot kinds) | written; the last two fail (format version 1; a stub) |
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

24 new tests in 9 files; under `acceptance/tests/support/` the module file `p04.rs`, 5
helper files and one allocator. Seeds: `p03::rng::seeds()`, which is the three fixed seeds
and one more from `PHYS_ACCEPT_SEED` when the gate review sets it, as in Phase 3. Every
oracle works in `f64` and imports nothing from the engine. Every N-oracle runs before the
first engine call, so it runs today. `ACCEPTANCE.md` section 1 asks for 100 cases for each
seed "unless it says otherwise"; where a test has fewer, `P04-accept.patch` writes the real
number and the reason into its text (D-043, point 3; BC-55).

| Gate item | Test | Parameter ranges | Oracle or formula | Wrong implementation it catches |
|---|---|---|---|---|
| G4.1 | `at_04_01_pairs_equal_brute_force` | 5 scenes for each seed: 10, 2,000 and three counts between, log-uniform; sizes 0.01 to 100 m with one shape at each end; a kinematic body at 20 m/s; 60 and 120 Hz; 300 ticks; between ticks bodies are teleported, created, removed, disabled, put to sleep, changed in type. And a scene of 10 balls built by hand | every pair of shapes; the exact box of each in `f64` (`p04_bp.rs`, `p04_geom.rs`) | models rejected: tight box enlarged, no refit, no motion box, every pair listed, huge boxes, pairs of sleeping bodies. Every seed must hold at least ten pairs a tick of two shapes of which one is 1,000 times as large as the other |
| G4.2 | `at_04_02_pair_order_restore_and_rebuild` | the same scenes; restore tick and rebuild tick in 1 to 300, both ends among the first scenes | ascending key at every tick; state hash, pair list and boxes of every later tick equal the uninterrupted run's, after a rollback restore, after an image read into a new world, and after `rebuild_broadphase` | an unsorted list; a pair order that changes at a rebuild (a comparison of state hashes alone would pass it); boxes made anew at a restore |
| G4.3 | `at_04_03_rays_equal_brute_force` | 10,000 rays for each scene, asked at 20 moments of its 300 ticks | every shape tested (`p04_query.rs`): nearest hit, distance within 1e-4 relative + 1e-5 m, all hits in the order distance then shape index; the hit point; the normal is the shape's outward surface normal at the hit point within 1e-3 (on a round surface also `e / r`) | first hit found in place of the nearest; hits in the order found; a shape tested as its box; a normal that is always against the ray, points inwards, is not turned with the body or comes from the middle of the shape; a grazing hit before or after the shape |
| G4.3 | `at_04_03_overlaps_equal_brute_force` | 10,000 spheres and boxes for each scene, at 20 moments | every shape tested: the set, in ascending shape index | a set from boxes; a tree walk that stops early; a wrong count |
| G4.3, G4.5 (proposed AT-04-06) | `at_04_06_query_arguments` | directions that are not unit, NaN, infinite; negative and infinite lengths; a buffer one short; capsule and hull volumes; a disabled, a sleeping and a filtered body; four rays that start inside a shape | fixed answers: `InvalidArgument`, `BufferTooSmall` with the count, `Unsupported`; from inside a shape: distance 0, the point is the origin, the normal is against the ray; the row of shapes is first checked with the oracle | a NaN that reaches the tree; a direction used without normalising; hits dropped when the buffer is full; a start inside that misses, or that has a face's normal |
| G4.5 | `at_04_04_body_capacity`, `at_04_04_shape_capacity` | capacities 16 to 4,096 and 16 to 8,192, 100 cases for each seed, both ends among them, log-uniform | filled to the capacity the API reports, then one more: `CapacityExceeded` with the kind and the number; image and hash unchanged; after `reserve` the call succeeds | a hidden larger buffer; a refusal that takes a slot; success for a shape that is not stored |
| G4.5 | `at_04_04_pair_capacity` | pair room 16 to 65,536, both ends among them; for each seed 100 cases in which one pair is too many and 100 in which the last body adds many pairs at once | the scene is built so that the brute-force finder counts the number it plans, more than the room; in the second hundred it is more than the room plus one; refused twice with that number; image, hash and tick unchanged; after `reserve` the run equals a world that had twice the room from the start | a list cut off at the capacity; a step that is half done; `needed` that is the capacity plus one |
| E4 | `at_03_08_the_image_holds_the_enlarged_boxes` (`p04_image.rs`) | for each seed two scenes of AT-04-01's generator, 10 shapes at 60 Hz and 100 at 120 Hz, 60 ticks with commands; then in the image of a small world the stored box made larger, grown over another shape, collapsed to a point, and left behind by a moved body; non-finite numbers, minimum above maximum, a box in a free slot | the test's own offsets: version 2, the boxes of `debug_aabbs` in the records; a larger box is used after a load; a box that does not hold its shape is kept in the bytes and not used; the bad ones are `BadImage` | version 1; boxes not saved, or in another order; a loader that refuses, refits or believes a stale box |
| G4.5 | `at_04_04_a_request_above_the_limit_allocates_nothing` | 2^24 + 1 up to `u32::MAX`, for bodies, shapes and pairs, in `WorldConfig` and in `reserve` | a counting allocator: zero allocations; state and capacity unchanged. A request that can be met must be counted | an allocation before the check |
| world bound (proposed AT-04-05) | `at_04_05_commands_refuse_a_position_outside_the_bound` | 100 cases for each seed; 3 body types; 6 positions on the faces (accepted); 18 outside, from the first `f32` beyond to `f32::MAX`; and bodies whose centre of mass is 1 to 10 m from the origin, the two on different sides of a face | fixed answers; the accepted position is stored bit for bit; the centre of mass decides | no bound; a ball; a bound without its edge; a bound on one axis; a bound or a count on the origin |
| world bound | `at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it` | images with 1 to 6 bodies set outside on each axis and side, from the first `f32` beyond to `f32::MAX`; on a face; NaN and both infinities | taken, the bytes kept, the count right after the load and after a step equal to the number of bodies moved; on a face: not counted; not finite: `BadImage` at the field; the commands keep their bound after the load | a loader that refuses, or takes and does not count; one that takes NaN |
| world bound | `at_04_05_the_loader_takes_every_image_the_engine_writes` | worlds whose bodies leave the bound, at 60 and 120 Hz, the image taken whenever the count changes; the scene with bodies at 1e30 m/s | the loaded world has the same hash and count, and steps like the first one for 10 ticks | a loader with a bound; a count that starts at the first step; a box too large for an `f32` |
| world bound | `at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched` | 12 bodies for each case: at rest on a face, moving in, kinematic and dynamic ones that leave, one that falls out, one thrown out and back; 60 and 120 Hz | the free-fall table of AT-03-01 for the positions; the count between "outside for certain" and "outside at the most", and equal to the stored positions | models rejected: clamped, stopped, counts nothing, counts the face, counts only the tick of leaving, skips kinematic bodies, counts by distance |
| G4.1, world bound | `at_04_05_pairs_with_bodies_far_outside_the_bound` | 8 balls, among them 1e30 m/s, 1e6 m/s and a kinematic one at 1e5 m/s; 120 ticks | the brute-force finder | a broad-phase that finds nothing once a body is far away |
| E5 | `at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4` | the scenes of AT-04-01; 300 ticks; 200 rays and 200 overlaps at five moments | two runs compared; every 60th tick against the brute-force finder | models: an unsorted list changes the pair lines only; huge boxes change the box lines and no state line |
| E6 | `at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4` | the scenes of AT-04-01 with the host's commands; 10 + 1,000 ticks, the first step counted | a counting allocator around `step()`; the reported pairs are the list's length; scenes of 100 shapes or more must have pairs | models counted: a buffer that grows with the pairs, a stable sort, a stack made in every step |
| owed (proposed AT-03-14) | `at_03_14_kinematic_motion` | 100 cases for each seed, at both rates: speed 1 to 20 m/s, g 1 to 20, 0.25 to 4 s, damping 0.1 to 2, gravity scale 0.5 to 2, spin 0 to 10 rad/s | `x0 + v t` within AT-03-01's bound; the velocity unchanged, bit for bit; a static body does not move | gravity or damping on a kinematic body (the review's mutation M16) |
| owed (proposed AT-03-15) | `at_03_15_sums_of_products_are_rounded_once` | 2,000 cases of sums that cancel and are exact in `f64` | the exact value | a sum in `f32` (mutation M08b) |
| owed (proposed AT-03-16) | `at_03_16_free_lists_are_stacks` | 600 random creates and destroys, room for 24 | a model stack | first in, first out (mutation M13); lowest free index |
| owed (proposed AT-03-17) | four tests `at_03_17_*` | 100 cases each, for each seed | the rules of D-039: a restore removes later assets; a push on a body with no mass is `Unsupported`; a hull of a missing asset is `AssetMissing`; the loader refuses a push on a static or kinematic body | each rule left out |

## 10. Risks, and what happens if a test cannot pass honestly

The rule for all of them: if a test cannot pass with honest code, the build run writes
BLOCKED in NOTES with the evidence and stops. It does not change a test, a tolerance or a
range, and it does not detect a scene.

- **R1. The locked image format** (section 0, point 1). The build run cannot write format
  version 2 without your patch: AT-03-08 would fail.
- **R2. Time in CI.** The job limit is 30 minutes for format, lint, tests in debug and in
  release. **Measured in plan fix run 2 on the reviewer's throwaway engine:** the acceptance
  crate takes 848 s in debug on this PC with nothing else running, of which 336 s are the
  queries and 179 s the pairs. CI took 1.0 to 1.5 times this PC's time for the same Phase 3
  test, so about 14 to 21 minutes of debug tests there (INFERENCE; the real engine has
  other costs). The release tests and the viewer's crates in two profiles come on top. If
  the job does not fit, the answer is yours (the limit is in a locked file); the run does
  not shorten a test.
- **R3. The viewer's crates on the Linux runner** may need system packages to build.
  UNVERIFIED either way. The workflow is locked and has no install step. The build run
  finds out in a scratch clone before it adds the package; if a package is needed, it
  asks before the workspace changes.
- **R4. The rule with no tolerance** (a box contains the exact reach box): C2.
- **R5. A broad-phase without motion boxes is certain to be caught at 60 Hz only.** At
  120 Hz a body at 20 m/s moves 0.167 m in a tick, less than the margins of two fresh
  boxes together. The engine runs the scenes at both rates.
- **R6. Rules that have met one honest engine only** (section 0, point 6). That engine
  computes its queries in its own way. The query band, the 4 `f32` steps of a hit point and
  the normal near an edge are the likeliest to be too tight for another honest engine.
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

Each reading decided how a test is written. Your answers to the ones I asked about are
in D-042.

- **U1. Answered** (D-042, point 1). `MATH.md` 5.2 and `SNAPSHOT.md` 4 (boxes in the
  image, new format version) against the locked helpers that hold version 1: option B and
  `P04-locked.patch`.
- **U2. Answered** (point 2). `ARCHITECTURE.md` 4.2: "Beyond it the engine still runs".
  D-034: the bound "is enforced". Commands refuse; the step and the loader count.
- **U3. Answered** (point 8): `World::shift_origin` is not built now; the Phase 13 plan
  decides. It is in the API block of `ARCHITECTURE.md` 6 and in 4.2.
- **U4. Answered** (point 5). `ARCHITECTURE.md` 8 had no fixed limit for pairs: it is 2^24
  now, `InvalidArgument` above it. Pairs of exactly 2^24 take 134 MB for each key buffer,
  by arithmetic (8 bytes for each pair); a computer without that memory ends the process,
  as with bodies and shapes (finding m10, which you put into the Phase 5 plan).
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
- **U11. Answered** (D-043, point 4). No text said what a ray does that starts inside a
  shape: it hits at t = 0 with the normal against the ray. C9; AT-04-06 in BC-50.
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
- The viewer's crates: their own `Cargo.toml` files, downloaded by Cargo on 2026-12-15
  (versions, `license` fields, egui's feature list). VERIFIED. The texts of the licences
  OFL-1.1, Ubuntu-font-1.0, Unicode-3.0 and BSL-1.0: not opened. UNVERIFIED.
- C. Ericson, "Real-Time Collision Detection" (2005), named in `p04_geom.rs` for the slab
  test, the closest point on a triangle and the separating axes. **Not opened in this
  run.** The code was written from the mathematics; the section numbers in the file's
  header are from memory. UNVERIFIED.
- Box2D's dynamic tree (C1): not opened in this run. The build run opens it. UNVERIFIED.
- `MATH.md` 5.3 cites Box2D issue 186 as verified in Phase 0; not opened again.

## 13. What the oracles and wrong models showed

All RUN on this PC (Windows 11, Rust 1.100.1), in debug and in release.

- **The whole workspace, `cargo test --workspace --locked --no-fail-fast`, debug and
  release, in the plan fix run: 221 tests pass and 17 fail, the same in both.** The 31
  locked tests of Phase 3 pass (1 + 1 + 4 + 5 + 13 + 7). The 183 unit tests pass
  (`phys_math` 56, `phys_world` 71, `phys_collision` 22, `phys_dynamics` 26, `phys_bench`
  8). The 7 owed tests pass. The 17 Phase 4 tests fail, each for its reason:

  | Tests | Fail at |
  |---|---|
  | `at_04_01`, `at_04_02`, the E5 test, the E6 test, `at_04_05_pairs_…` | `broadphase.rs:48`, "not implemented: Phase 4 build run: World::in_use" |
  | the three `at_04_04_*` of `p04_capacity` | `broadphase.rs:41`, "… World::capacity" |
  | `at_04_05_the_loader_takes_a_position…`, `at_04_05_the_loader_takes_every_image…` | `broadphase.rs:57`, "… World::out_of_range_bodies" |
  | `at_04_03_rays…`, `at_04_06` | `query.rs:80`, "… World::ray_cast_all" |
  | `at_04_03_overlaps…` | `query.rs:99`, "… World::overlap" |
  | `at_04_05_commands…` | `create_body` outside the bound returned `Ok` where `InvalidArgument` is expected |
  | `at_04_05_a_body_that_leaves…` | "0 bodies reported outside the bound; by the formula 5 are outside for certain and 6 at the most" |
  | `p04_reserve` | a world with room for 2^24 + 1 pairs is made where `InvalidArgument` is expected |
  | `p04_image` | "the image has format version 1, expected 2: the enlarged boxes are state and are not in it" |

- **A throwaway engine** (plan fix run; in a clone outside the project, never in it):
  every pair of boxes compared by brute force, format version 2, the bound, `reserve`,
  and no queries. In release the 31 tests of Phase 3 pass on it, and 13 of the 17 Phase 4
  tests that fail here: all but the three query tests and the E5 test, which stop at the
  query stubs. So those 13 can be passed. It also found a fault in the counting allocator
  (D-042, "A correction"), which is corrected.
- **Five wrong versions of that engine** are refused by `p04_image` or `p04_bound`: a
  loader with a bound; one that does not count; one that refits the boxes it reads; a
  broad-phase that believes a stored box that does not hold its shape; a loader that
  refuses such a box.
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
- **Capacity.** For every case, now 200 for each seed, the brute-force finder counts
  exactly the pairs the scene was built for. In the first hundred that is the room plus
  one, in the second hundred more than that; the test asserts both before it asks the
  engine.
- **World bound** (plan run, with the 24 cases of that day). With the Phase 3 engine's own
  paths and the count taken from the stored positions (temporary code, removed), the rule
  passes in all 24 cases; the worst position error is 0.45 to 0.50 of what AT-03-01's
  bound allows. Seven wrong models of the count are rejected. The first `f32` beyond
  4,000 is asserted to be one gap away.
- **No allocation.** The four pair models: the one sized at the start is not counted, the
  three others are. With the pair checks switched off (temporary, reverted) the Phase 3
  step ran the 15 scenes for 1,010 ticks each with the commands between the steps and
  allocated nothing, so the scenes and the counter work.
- **Owed tests.** Each rejects its wrong models (gravity and damping on a kinematic body;
  sums in `f32`; first in, first out) before it asks the engine.
- **Plan fix run 2, after the test review** (NOTES.md has the output). The workspace as
  before: 221 pass, 17 fail, the same tests at the same places. On the reviewer's throwaway
  engine, which has queries, all 55 acceptance tests pass, in debug and in release. Each
  of the reviewer's 20 wrong engines is refused; two of them were not before (a number
  needed that is always the capacity plus one; a normal that is always against the ray).
  Three more wrong engines of this run are refused: zeros in place of the boxes in the
  image; the bound on the body's origin; the count on the body's origin.
- **The normal.** On 2,000 rays for each seed the rule accepts the reference in all 6,024
  to 6,662 hits and rejects the direction against the ray in 858 to 1,031 of them, the
  inward normal in 863 to 1,033, the normal not turned with the body in 863 to 1,033 and
  the one from the middle of the shape in 583 to 762. The floor is 200. In each of the 15
  scenes 867 to 1,864 hits of the engine are such that the direction against the ray would
  be wrong.

## 14. What the plan run and the two plan fix runs did not do

- No engine code in the project. No locked file, test, tolerance or config changed.
- The tests met one honest engine only, the reviewer's. It is a throwaway, with brute force
  in place of trees.
- No mutation of a real engine (the N-mutations of AT-04-01, 02 and 04 ran on throwaway
  engines; on the real one they are the gate review's).
- The three patches are made and not applied; that is yours. The patch for the CI file is
  described, not made: it comes in the build run (D-042, point 6).
- The viewer: nothing of it is built. Its crates were compiled on Windows only.
- No benchmark.
```

## 7. Command output (excerpts; full logs are in this phase's logs folder)

### format (exit 0)

```
(no output)
```

### clippy (exit 0)

```
    Checking phys_acceptance v0.0.0 (D:\dev\physics-engine\acceptance)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.83s
```

### workspace-tests (exit 101)

```
--- failure lines (up to 80) ---
test at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4 ... FAILED
thread 'at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4' (17476) panicked at crates\phys_world\src\broadphase.rs:48:9:
not implemented: Phase 4 build run: World::in_use
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.46s
error: test failed, to rerun pass `-p phys_acceptance --test p04_alloc`
test at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it ... FAILED
test at_04_05_the_loader_takes_every_image_the_engine_writes ... FAILED
test at_04_05_pairs_with_bodies_far_outside_the_bound ... FAILED
test at_04_05_commands_refuse_a_position_outside_the_bound ... FAILED
test at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched ... FAILED
thread 'at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it' (37856) panicked at crates\phys_world\src\broadphase.rs:57:9:
not implemented: Phase 4 build run: World::out_of_range_bodies
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_04_05_the_loader_takes_every_image_the_engine_writes stdout ----
thread 'at_04_05_the_loader_takes_every_image_the_engine_writes' (24248) panicked at crates\phys_world\src\broadphase.rs:57:9:
not implemented: Phase 4 build run: World::out_of_range_bodies

---- at_04_05_pairs_with_bodies_far_outside_the_bound stdout ----
AT-04-05 N-oracles: the rules accept the reference broad-phase with bodies far outside the bound at 60 and 120 Hz and reject one that then finds nothing
thread 'at_04_05_pairs_with_bodies_far_outside_the_bound' (32376) panicked at crates\phys_world\src\broadphase.rs:48:9:
not implemented: Phase 4 build run: World::in_use

---- at_04_05_commands_refuse_a_position_outside_the_bound stdout ----

thread 'at_04_05_commands_refuse_a_position_outside_the_bound' (20024) panicked at acceptance\tests\p04_bound.rs:320:21:
assertion `left == right` failed: seed 0x35eed00000001, case 0, a Static body: create_body at [-4000.000244140625, -1624.4798583984375, -777.8798828125], outside the bound of 4000 m
  left: Ok(BodyHandle(4294967297))
 right: Err(InvalidArgument)

thread 'at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched' (33656) panicked at acceptance\tests\p04_bound.rs:1126:17:
seed 0x35eed00000001, case 0, 60 Hz: tick 1: 0 bodies reported outside the bound; by the formula 5 are outside for certain and 6 at the most


failures:
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.08s
error: test failed, to rerun pass `-p phys_acceptance --test p04_bound`
test at_04_04_shape_capacity ... FAILED
test at_04_04_body_capacity ... FAILED
test at_04_04_pair_capacity ... FAILED
thread 'at_04_04_shape_capacity' (35148) panicked at crates\phys_world\src\broadphase.rs:41:9:
not implemented: Phase 4 build run: World::capacity
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_04_04_body_capacity stdout ----
thread 'at_04_04_body_capacity' (3968) panicked at crates\phys_world\src\broadphase.rs:41:9:
not implemented: Phase 4 build run: World::capacity

---- at_04_04_pair_capacity stdout ----
AT-04-04 N-oracle, seed 0x35eed00000001, case 0, room for 16 pairs: 9 bodies; the brute-force finder counts 16 pairs before the last body arrives and 17 with it in place
thread 'at_04_04_pair_capacity' (41976) panicked at crates\phys_world\src\broadphase.rs:41:9:
not implemented: Phase 4 build run: World::capacity


failures:
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.43s
error: test failed, to rerun pass `-p phys_acceptance --test p04_capacity`
test at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4 ... FAILED
thread 'at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4' (40240) panicked at crates\phys_world\src\broadphase.rs:48:9:
not implemented: Phase 4 build run: World::in_use
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s
error: test failed, to rerun pass `-p phys_acceptance --test p04_determinism`
test at_03_08_the_image_holds_the_enlarged_boxes ... FAILED
thread 'at_03_08_the_image_holds_the_enlarged_boxes' (2012) panicked at acceptance\tests\p04_image.rs:537:17:
seed 0x35eed00000001, 10 shapes at 60 Hz, before the first step: the image has format version 1, expected 2: the enlarged boxes are state and are not in it
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `-p phys_acceptance --test p04_image`
test at_04_01_pairs_equal_brute_force ... FAILED
test at_04_02_pair_order_restore_and_rebuild ... FAILED
thread 'at_04_01_pairs_equal_brute_force' (21736) panicked at crates\phys_world\src\broadphase.rs:48:9:
not implemented: Phase 4 build run: World::in_use
--- end of output ---

   Doc-tests phys_ffi

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_math

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_toolkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_wasm

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_world

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 8 targets failed:
    `-p phys_acceptance --test p04_alloc`
    `-p phys_acceptance --test p04_bound`
    `-p phys_acceptance --test p04_capacity`
    `-p phys_acceptance --test p04_determinism`
    `-p phys_acceptance --test p04_image`
    `-p phys_acceptance --test p04_pairs`
    `-p phys_acceptance --test p04_queries`
    `-p phys_acceptance --test p04_reserve`
```

### acceptance-debug (exit 101)

```
--- failure lines (up to 80) ---
test at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4 ... FAILED
thread 'at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4' (2012) panicked at crates\phys_world\src\broadphase.rs:48:9:
not implemented: Phase 4 build run: World::in_use
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.78s
error: test failed, to rerun pass `-p phys_acceptance --test p04_alloc`
test at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it ... FAILED
test at_04_05_the_loader_takes_every_image_the_engine_writes ... FAILED
test at_04_05_pairs_with_bodies_far_outside_the_bound ... FAILED
test at_04_05_commands_refuse_a_position_outside_the_bound ... FAILED
test at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched ... FAILED
thread 'at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it' (8168) panicked at crates\phys_world\src\broadphase.rs:57:9:
not implemented: Phase 4 build run: World::out_of_range_bodies
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_04_05_the_loader_takes_every_image_the_engine_writes stdout ----
thread 'at_04_05_the_loader_takes_every_image_the_engine_writes' (41572) panicked at crates\phys_world\src\broadphase.rs:57:9:
not implemented: Phase 4 build run: World::out_of_range_bodies

---- at_04_05_pairs_with_bodies_far_outside_the_bound stdout ----
AT-04-05 N-oracles: the rules accept the reference broad-phase with bodies far outside the bound at 60 and 120 Hz and reject one that then finds nothing
thread 'at_04_05_pairs_with_bodies_far_outside_the_bound' (10932) panicked at crates\phys_world\src\broadphase.rs:48:9:
not implemented: Phase 4 build run: World::in_use

---- at_04_05_commands_refuse_a_position_outside_the_bound stdout ----

thread 'at_04_05_commands_refuse_a_position_outside_the_bound' (30380) panicked at acceptance\tests\p04_bound.rs:320:21:
assertion `left == right` failed: seed 0x35eed00000001, case 0, a Static body: create_body at [-4000.000244140625, -1624.4798583984375, -777.8798828125], outside the bound of 4000 m
  left: Ok(BodyHandle(4294967297))
 right: Err(InvalidArgument)

thread 'at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched' (25956) panicked at acceptance\tests\p04_bound.rs:1126:17:
seed 0x35eed00000001, case 0, 60 Hz: tick 1: 0 bodies reported outside the bound; by the formula 5 are outside for certain and 6 at the most


failures:
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.94s
error: test failed, to rerun pass `-p phys_acceptance --test p04_bound`
test at_04_04_body_capacity ... FAILED
test at_04_04_shape_capacity ... FAILED
test at_04_04_pair_capacity ... FAILED
thread 'at_04_04_body_capacity' (28344) panicked at crates\phys_world\src\broadphase.rs:41:9:
not implemented: Phase 4 build run: World::capacity
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_04_04_shape_capacity stdout ----
thread 'at_04_04_shape_capacity' (24056) panicked at crates\phys_world\src\broadphase.rs:41:9:
not implemented: Phase 4 build run: World::capacity

---- at_04_04_pair_capacity stdout ----
AT-04-04 N-oracle, seed 0x35eed00000001, case 0, room for 16 pairs: 9 bodies; the brute-force finder counts 16 pairs before the last body arrives and 17 with it in place
thread 'at_04_04_pair_capacity' (17032) panicked at crates\phys_world\src\broadphase.rs:41:9:
not implemented: Phase 4 build run: World::capacity


failures:
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.40s
error: test failed, to rerun pass `-p phys_acceptance --test p04_capacity`
test at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4 ... FAILED
thread 'at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4' (3060) panicked at crates\phys_world\src\broadphase.rs:48:9:
not implemented: Phase 4 build run: World::in_use
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
error: test failed, to rerun pass `-p phys_acceptance --test p04_determinism`
test at_03_08_the_image_holds_the_enlarged_boxes ... FAILED
thread 'at_03_08_the_image_holds_the_enlarged_boxes' (1160) panicked at acceptance\tests\p04_image.rs:537:17:
seed 0x35eed00000001, 10 shapes at 60 Hz, before the first step: the image has format version 1, expected 2: the enlarged boxes are state and are not in it
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `-p phys_acceptance --test p04_image`
test at_04_01_pairs_equal_brute_force ... FAILED
test at_04_02_pair_order_restore_and_rebuild ... FAILED
thread 'at_04_01_pairs_equal_brute_force' (41804) panicked at crates\phys_world\src\broadphase.rs:48:9:
not implemented: Phase 4 build run: World::in_use
--- end of output ---
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.33s

error: test failed, to rerun pass `-p phys_acceptance --test p04_queries`
     Running tests\p04_reserve.rs (target\debug\build\phys_acceptance/a35ca7b421f2eb98\out\p04_reserve-a35ca7b421f2eb98.exe)

running 1 test
test at_04_04_a_request_above_the_limit_allocates_nothing ... FAILED

failures:

---- at_04_04_a_request_above_the_limit_allocates_nothing stdout ----

thread 'at_04_04_a_request_above_the_limit_allocates_nothing' (8848) panicked at acceptance\tests\p04_reserve.rs:74:21:
assertion `left == right` failed: seed 0x35eed00000001, case 0: World::new with room for 16777217 Pairs
  left: None
 right: Some(InvalidArgument)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    at_04_04_a_request_above_the_limit_allocates_nothing

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p phys_acceptance --test p04_reserve`
   Doc-tests phys_acceptance

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 8 targets failed:
    `-p phys_acceptance --test p04_alloc`
    `-p phys_acceptance --test p04_bound`
    `-p phys_acceptance --test p04_capacity`
    `-p phys_acceptance --test p04_determinism`
    `-p phys_acceptance --test p04_image`
    `-p phys_acceptance --test p04_pairs`
    `-p phys_acceptance --test p04_queries`
    `-p phys_acceptance --test p04_reserve`
```

### acceptance-release (exit 101)

```
--- failure lines (up to 80) ---
test at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4 ... FAILED
thread 'at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4' (34948) panicked at crates\phys_world\src\broadphase.rs:48:9:
not implemented: Phase 4 build run: World::in_use
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
error: test failed, to rerun pass `-p phys_acceptance --test p04_alloc`
test at_04_05_the_loader_takes_every_image_the_engine_writes ... FAILED
test at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it ... FAILED
test at_04_05_pairs_with_bodies_far_outside_the_bound ... FAILED
test at_04_05_commands_refuse_a_position_outside_the_bound ... FAILED
test at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched ... FAILED
thread 'at_04_05_the_loader_takes_every_image_the_engine_writes' (40672) panicked at crates\phys_world\src\broadphase.rs:57:9:
not implemented: Phase 4 build run: World::out_of_range_bodies

---- at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it stdout ----

thread 'at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it' (42936) panicked at crates\phys_world\src\broadphase.rs:57:9:
not implemented: Phase 4 build run: World::out_of_range_bodies
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_04_05_pairs_with_bodies_far_outside_the_bound stdout ----
thread 'at_04_05_pairs_with_bodies_far_outside_the_bound' (39368) panicked at crates\phys_world\src\broadphase.rs:48:9:
not implemented: Phase 4 build run: World::in_use

---- at_04_05_commands_refuse_a_position_outside_the_bound stdout ----

thread 'at_04_05_commands_refuse_a_position_outside_the_bound' (33516) panicked at acceptance\tests\p04_bound.rs:320:21:
assertion `left == right` failed: seed 0x35eed00000001, case 0, a Static body: create_body at [-4000.000244140625, -1624.4798583984375, -777.8798828125], outside the bound of 4000 m
  left: Ok(BodyHandle(4294967297))
 right: Err(InvalidArgument)

thread 'at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched' (41416) panicked at acceptance\tests\p04_bound.rs:1126:17:
seed 0x35eed00000001, case 0, 60 Hz: tick 1: 0 bodies reported outside the bound; by the formula 5 are outside for certain and 6 at the most


failures:
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s
error: test failed, to rerun pass `-p phys_acceptance --test p04_bound`
test at_04_04_body_capacity ... FAILED
test at_04_04_shape_capacity ... FAILED
test at_04_04_pair_capacity ... FAILED
thread 'at_04_04_body_capacity' (18088) panicked at crates\phys_world\src\broadphase.rs:41:9:
not implemented: Phase 4 build run: World::capacity
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- at_04_04_shape_capacity stdout ----
thread 'at_04_04_shape_capacity' (38300) panicked at crates\phys_world\src\broadphase.rs:41:9:
not implemented: Phase 4 build run: World::capacity

---- at_04_04_pair_capacity stdout ----
AT-04-04 N-oracle, seed 0x35eed00000001, case 0, room for 16 pairs: 9 bodies; the brute-force finder counts 16 pairs before the last body arrives and 17 with it in place
thread 'at_04_04_pair_capacity' (35528) panicked at crates\phys_world\src\broadphase.rs:41:9:
not implemented: Phase 4 build run: World::capacity


failures:
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s
error: test failed, to rerun pass `-p phys_acceptance --test p04_capacity`
test at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4 ... FAILED
thread 'at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4' (14620) panicked at crates\phys_world\src\broadphase.rs:48:9:
not implemented: Phase 4 build run: World::in_use
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
error: test failed, to rerun pass `-p phys_acceptance --test p04_determinism`
test at_03_08_the_image_holds_the_enlarged_boxes ... FAILED
thread 'at_03_08_the_image_holds_the_enlarged_boxes' (33300) panicked at acceptance\tests\p04_image.rs:537:17:
seed 0x35eed00000001, 10 shapes at 60 Hz, before the first step: the image has format version 1, expected 2: the enlarged boxes are state and are not in it
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `-p phys_acceptance --test p04_image`
test at_04_01_pairs_equal_brute_force ... FAILED
test at_04_02_pair_order_restore_and_rebuild ... FAILED
thread 'at_04_01_pairs_equal_brute_force' (33380) panicked at crates\phys_world\src\broadphase.rs:48:9:
not implemented: Phase 4 build run: World::in_use
--- end of output ---
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s

error: test failed, to rerun pass `-p phys_acceptance --test p04_queries`
     Running tests\p04_reserve.rs (target\release\build\phys_acceptance/918da01f9d3a7125\out\p04_reserve-918da01f9d3a7125.exe)

running 1 test
test at_04_04_a_request_above_the_limit_allocates_nothing ... FAILED

failures:

---- at_04_04_a_request_above_the_limit_allocates_nothing stdout ----

thread 'at_04_04_a_request_above_the_limit_allocates_nothing' (30820) panicked at acceptance\tests\p04_reserve.rs:74:21:
assertion `left == right` failed: seed 0x35eed00000001, case 0: World::new with room for 16777217 Pairs
  left: None
 right: Some(InvalidArgument)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    at_04_04_a_request_above_the_limit_allocates_nothing

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p phys_acceptance --test p04_reserve`
   Doc-tests phys_acceptance

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 8 targets failed:
    `-p phys_acceptance --test p04_alloc`
    `-p phys_acceptance --test p04_bound`
    `-p phys_acceptance --test p04_capacity`
    `-p phys_acceptance --test p04_determinism`
    `-p phys_acceptance --test p04_image`
    `-p phys_acceptance --test p04_pairs`
    `-p phys_acceptance --test p04_queries`
    `-p phys_acceptance --test p04_reserve`
```

## 8. Agent notes (CLAIMS, not checked by the script)

````markdown
# Phase 04 notes (written by Claude Code; rewritten every run)

- Run type: **plan fix, run 2**. Your order: "Phase 4, PLAN FIX run 2 (test review
  findings)."
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`).
  Effort setting: not known to me.
- Date: 2026-12-15. HEAD at the start: 91babc5. Lock code of the order: 379150d4eb76. Lock
  code printed by the gate check at the end: **379150d4eb76**, the same.
- Your order is **D-043** in `docs/DECISIONS.md`. The review is `P04-test-REVIEW.md`, the
  plan `PLAN.md`, both next to this file. The notes of plan fix run 1 are
  `git show 3947192:docs/phases/phase-04/NOTES.md`.

## Result in three lines

1. **Both major findings are fixed, and it is shown on engines:** the honest engine passes
   all 55 tests; all 20 of the reviewer's wrong engines fail, the two that passed before
   among them.
2. **In the project 221 tests pass and 17 fail, in debug and in release,** the same 17 as
   before, at stubs and at rules that are not built. The 31 tests of Phase 3 pass.
3. **The patches are ready and not applied.** Four choices of mine need your look
   ("Questions for the user").

## Gate criteria and evidence

A plan fix run meets no gate item; it corrects the tests for them.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G4.1 pairs equal brute force | `p04_pairs.rs`: `at_04_01_pairs_equal_brute_force`; `p04_bound.rs`: `at_04_05_pairs_with_bodies_far_outside_the_bound` | NOT MET (no engine). Written; fail at `World::in_use` |
| G4.2 pair order, also after restore | `p04_pairs.rs`: `at_04_02_pair_order_restore_and_rebuild` | NOT MET. Written; fails at `World::in_use` |
| G4.3 ray and overlap queries equal brute force | `p04_queries.rs`: three tests | NOT MET. Written; fail at `World::ray_cast_all` and `World::overlap` |
| G4.4 the viewer | PLAN.md sections 6 and 7 | NOT MET. Planned; nothing built |
| G4.5 capacity status and counters | `p04_capacity.rs`: three `at_04_04_*` tests; `p04_reserve.rs` | NOT MET. Written; fail at `World::capacity` and at the missing limit for pairs |
| E1 outside gate | Yours. Mine: the gate check below | NOT RUN (yours) |
| E2 earlier tests pass in debug and release | `cargo test --workspace --locked --no-fail-fast`, and with `--release` | **MET on this PC**: 31 of 31 tests of Phase 3, 183 of 183 unit tests |
| E3 every criterion maps to a test | PLAN.md section 8 | MET for the plan |
| E4 restore covers every new piece of state | `p04_image.rs`; AT-04-02; AT-03-08 with your patch | NOT MET. Written; the first fails at "format version 1, expected 2" |
| E5 hashes equal on every CI platform | `p04_determinism.rs` writes the Phase 4 hash file | NOT MET. Fails at `World::in_use`. The CI patch comes in the build run |
| E6 no heap allocation in `step()` | `p04_alloc.rs`; `p03_alloc.rs` | MET for Phase 3's scenes; NOT MET for Phase 4's |
| E7 benchmarks | build run, step 9 | NOT RUN |
| E8 known limits; README | "Known limits" below. README.md is unchanged: nothing new works | MET for this run |
| E9 gate review | after the build run | NOT RUN |
| E10 scenes | PLAN.md section 7; no viewer exists | NOT RUN |
| E11 approval | Yours | NOT RUN |
| World bound | `p04_bound.rs`: five `at_04_05_*` tests | NOT MET. Written; fail at the missing bound, count and calls |
| Tests owed from Phase 3 | `p04_owed.rs`: seven tests | **MET on this PC**: 7 of 7, debug and release |

## Review findings handled (fix runs only)

| Finding | What was done | Evidence |
|---|---|---|
| **M1** the pair buffer was always one short | `at_04_04_pair_capacity`: as many cases again in which the last body adds many pairs at once. The test first asserts that the number needed is more than the capacity plus one | the engine that reports "capacity + 1" (F09) now fails: room for 16, 19 needed, `left: Err(CapacityExceeded { kind: Pairs, needed: 17 })` |
| **M2** the normal was not compared with the surface | `check_normal` in `p04_query.rs`, used for every hit of AT-04-03. Four wrong normals must be rejected before the engine is asked. Text in `P04-accept.patch` (BC-53) | the engine that returns `-direction` (F15) now fails: "the normal [...] is not the outward normal of its surface" |
| **m1** fewer than 100 cases and no text said so | raised to 100 for each seed where it costs little (AT-03-14, AT-03-17, AT-04-04, AT-04-05). For the scene tests the real count and the reason are in the AT texts (BC-55). No count was lowered | "Case counts" below |
| **m2** a hit that may be reported had no upper bound | it may not be later than the place where the ray leaves the shape | 200 grazing rays for each seed: a hit one size of the ball too late, or too early, is refused |
| **m3** origin or centre of mass | the comment is corrected; bodies whose origin and centre of mass lie on different sides of a face, for the command, the count and the loader | two wrong engines of mine, G02 and G03, fail |
| **m4** `min < max` in the patched helper | `min <= max`, as `NETCODE.md` 6. The helper then takes a box of six zeros; the test of the boxes in the image refuses it | the engine that writes zeros (G01) fails there |
| **m5** CI does not compare the Phase 4 hash file | nothing: it comes as a patch in the build run (D-042, point 6) | |
| **m6** `cargo tree` does not show code the viewer writes itself | PLAN.md 6.4, item 8: the gate review reads the viewer's source too | |
| **m7** a ray that starts inside a shape | your sentence is in AT-04-06 (BC-50); four rays from inside in the test; the note about Unity is in STATUS.md, "For the Phase 5 plan run", item 5 | |
| **m8** pairs of very different sizes were not asserted | a counter with a floor, for every seed | counted on the honest engine: 139,734, 145,607 and 107,515 such pairs for the three seeds; the floor is 3,000. One small scene has none, so the floor is for a seed and not for a scene |
| Fonts | "accepted for the viewer only": D-043 point 5, PLAN.md 6.2, STATUS.md | |

## Evidence

All RUN on this PC (Windows 11, rustc 1.100.1).

**1. The honest engine.** A clone of the reviewer's clone (engine at 8f5a639), with this
run's tests and the helper of the new `P04-locked.patch`.
`cargo test -p phys_acceptance --no-fail-fast`, the whole suite:

```
release: exit 0, 55 ok, 0 FAILED
debug:   exit 0, 55 ok, 0 FAILED
```

**2. The wrong engines**, each the honest engine with one fault, whole suite, release. All
23 exit with 101 and no build error. F01 to F20 are the reviewer's, G01 to G03 mine.

| Engine | Fault | Tests that fail |
|---|---|---|
| **F09** | needed = capacity + 1 | **`at_04_04_pair_capacity`** (passed everything before) |
| **F15** | normal = `-direction` | **`at_04_03_rays…`** (passed everything before) |
| F01, F02 | pairs of very different sizes missed (100×, 1,000×) | `at_04_01`, E5, `at_03_08_…enlarged_boxes` |
| F03, F04 | pairs in hash order; pairs not sorted | `at_04_01`, `at_04_02`, `at_04_04_pair_capacity`, `at_04_05_pairs…`, E5, `at_03_08_…enlarged_boxes` |
| F05 | order changes after a restore | `at_04_02`, `at_04_05_the_loader_takes_every_image…`, `at_03_08_…enlarged_boxes` |
| F06 | a ray misses at a grazing angle | `at_04_03_rays…` |
| F07 | the query box's rotation ignored | `at_04_03_overlaps…` |
| F08 | pairs dropped without a word | `at_04_04_pair_capacity` |
| F10 | the loader has a bound | both loader tests and the command test of AT-04-05 |
| F11 | a load does not count | both loader tests, the command test and `…a_body_that_leaves…` |
| F12 | boxes made anew at a restore | eleven tests, four of them locked Phase 3 tests |
| F13 | sleeping bodies hidden from queries | both `at_04_03` tests, `at_04_06` |
| F14 | disabled bodies paired | `at_04_01`, E5, `at_03_08_…enlarged_boxes` |
| F16, F17 | no refit; no `SPECULATIVE_MARGIN` | `at_04_01`, E5, `at_03_08_…enlarged_boxes`, `at_04_05_pairs…` |
| F18 | no motion box | `at_04_01`, E5, `at_04_05_pairs…` |
| F19 | a shape past the capacity is not stored | `at_04_04_shape_capacity`, the locked `at_03_12_bad_numbers…` |
| F20 | the lowest index, not the nearest hit | `at_04_03_rays…` |
| G01 | zeros for every box in the image (m4) | `at_03_08_…enlarged_boxes`, `at_04_02` |
| G02, G03 | the bound, or the count, on the body's origin (m3) | `at_04_05_commands…` |

The two that matter most, in the tests' own words:

```
F09  room for 16 pairs, 19 needed: the step with the pair buffer too short
       left: Err(CapacityExceeded { kind: Pairs, needed: 17 })
F15  shape 1: the normal [-0.3325759470462799, -0.3996429741382599, 0.8542123436927795]
     is not the outward normal of its surface
     (the ray's direction: [0.3325759470462799, 0.3996429741382599, -0.8542123436927795])
```
(Shortened.)

**3. The rule for the normal on models**, before any engine is asked. On 2,000 rays for
each seed it accepts the reference in all hits and rejects the wrong normals in:

| Seed | Hits | `-direction` | inwards | not turned with the body | from the middle |
|---|---|---|---|---|---|
| 1 | 6,080 | 1,031 | 1,033 | 1,033 | 762 |
| 2 | 6,024 | 858 | 863 | 863 | 583 |
| 3 | 6,662 | 975 | 979 | 978 | 599 |

The test demands at least 200 of each. Most of the hits come from rays that start inside
a shape, where the right normal is `-direction`; that is why the numbers are far below the
hits. In each scene at least 200 hits of the engine must be such that `-direction` is
wrong; counted: 867 to 1,864.

**4. The project.** `cargo test --workspace --locked --no-fail-fast`, debug and release:
**221 passed, 17 failed in both.** Phase 3: 31 of 31. Unit tests: 183 of 183. Owed tests: 7
of 7. The 17:

| Tests | Stop at |
|---|---|
| `at_04_01`, `at_04_02`, E5, E6, `at_04_05_pairs…` | `not implemented: … World::in_use` |
| three `at_04_04_*` of `p04_capacity` | `not implemented: … World::capacity` |
| two loader tests of AT-04-05 | `not implemented: … World::out_of_range_bodies` |
| `at_04_03_rays…`, `at_04_06` | `not implemented: … World::ray_cast_all` |
| `at_04_03_overlaps…` | `not implemented: … World::overlap` |
| `at_04_05_commands…` | `create_body` outside the bound is taken |
| `at_04_05_a_body_that_leaves…` | "0 bodies reported outside the bound; by the formula 5 are outside for certain and 6 at the most" |
| `at_04_04_a_request_above_the_limit…` | `World::new with room for 16777217 Pairs` is taken |
| `at_03_08_the_image_holds_the_enlarged_boxes` | "format version 1, expected 2" |

**5. The patches in a fresh clone** at commit a6f682e. `git apply --check` and `git apply`
pass for `P04-locked.patch` and then `P04-accept.patch`, and the three files get the ids
the patch headers name (`96a21d63…`, `56bcb452…`, `192f2b36…`). With both applied the
acceptance crate gives 38 passed and the same 17 failed, debug and release: the 31 tests
of Phase 3 and the 7 owed ones pass. `P04-accept-more.patch` also applies, before or after
the others.

**6. Case counts** (m1), for each seed:

| AT | Cases | Before |
|---|---|---|
| AT-03-08 (boxes in the image) | 2 scenes, about 400 changed images | the same; now in the text |
| AT-03-09, AT-03-10 (Phase 4 scenes) | 5 scenes: 1,500 comparisons; 5,050 counted steps | the same; now in the text |
| AT-03-14 | 100 | 40 |
| AT-03-15, AT-03-16 | 2,000; one history of 600 steps | the same |
| AT-03-17 | 100 for each rule | 12 |
| AT-04-01, AT-04-02 | 5 scenes | the same; now in the text |
| AT-04-03 | 5 scenes, 50,000 rays, 50,000 volumes | the same; now in the text |
| AT-04-04 | 100 for each capacity, and 100 more for many pairs at once | 6; 4 for the limit |
| AT-04-05 | 100; the scene far outside is one, built by hand | 8; 4 for the loader |
| AT-04-06 | a fixed list, once | the same; now in the text |

**7. Format, lint and the gate check.** `cargo fmt --all --check`: exit 0.
`cargo clippy --workspace --all-targets --locked -- -D warnings`: no warning, in the
project and in the fresh clone with the patches.

`python tools/gate/gate.py check --phase 4 --type plan`:

```
VERDICT: PLAN: REVIEW THE TESTS
  [approval] New protected files need your review: acceptance/tests/p04_alloc.rs, p04_bound.rs, p04_capacity.rs, p04_determinism.rs, p04_image.rs, p04_owed.rs, p04_pairs.rs, p04_queries.rs, p04_reserve.rs, support/p04.rs, support/p04_bp.rs, support/p04_counting.rs, support/p04_geom.rs, support/p04_query.rs, support/p04_scene.rs, support/p04_stored.rs
  [warn] Command 'workspace-tests' failed with exit code 101 (can be expected in a plan run; read the output)
  [warn] Command 'acceptance-debug' failed with exit code 101 (can be expected in a plan run; read the output)
  [warn] Command 'acceptance-release' failed with exit code 101 (can be expected in a plan run; read the output)
  [warn] New test p04_owed::... PASSES before implementation (the seven owed tests, in debug and in release)
  [warn] 13 code markers to read (see the marker list)
Lock code: 379150d4eb76
```
(The paths and the fourteen equal warnings are shortened.) No RED. The three failed
commands are the 17 tests of item 4. The seven owed tests pass because the code they hold
exists since Phase 3; each runs wrong models of its rule first. The code markers are the
`unimplemented!()` stubs and comments that name them.

## Deviations from the spec or plan

1. **I raised case counts; you asked for texts.** Your order was to write the real counts
   and the reasons down. Where 100 cases cost little I made the test run 100, so that no
   exemption is needed there. The three files with raised counts that take longest in debug
   are the capacities (60 s), the bound (12 s) and the owed tests (1 s).
2. **`P04-accept.patch` now also touches AT-03-08, AT-03-09 and AT-03-10**, one to four
   lines each: they hold the Phase 4 tests of E4, E5 and E6, which run 2 or 5 scenes for
   each seed.
3. **The patched helper is looser in one point than before** (m4): `min <= max`. It is the
   rule of the spec, and the wrong engine it no longer refuses is refused by another test.

## BLOCKED

None. **The build run needs `P04-locked.patch` applied first**; without it AT-03-08 fails
as soon as the engine writes format version 2.

## My slips

1. **The guard refused one command:** a read-only `awk` line that added up numbers in a
   scratch output. The guard misread its pattern as the name of a protected file. I redid
   the search with the Grep tool, as your rule says. Nothing was written.
2. **My first test for m3 was wrong.** It used static and kinematic bodies too, whose
   stored position is their origin, and it refused the honest engine. It now uses dynamic
   bodies. I changed the test because the spec says so (`ARCHITECTURE.md` 4.2 speaks of the
   stored position), not because the engine failed it.
3. **A wrong number in my draft of these notes** (the pairs of very different sizes, m8).
   Corrected from the test's output before the commit.

## Known limits

- **The debug tests will take a large part of CI's 30 minutes.** On the honest engine, with
  nothing else running: 848 s in debug for the acceptance crate (queries 336 s, pairs
  179 s, hashes 79 s, capacities 60 s, allocations 55 s). In the last CI run the same test
  of Phase 3 (`p03_mass`) took 25 s on Windows, 36 s on Linux and 39 s on macOS; here it
  takes 26 s. So about 14 to 21 minutes of debug tests in CI (INFERENCE: the real engine
  has other costs than the throwaway one), and then the release tests and the viewer's
  crates. If it does not fit, the answer is yours; the run does not shorten a test
  (PLAN.md, R2).
- **One honest engine only has met these tests.** It is a throwaway with brute force in
  place of trees, written by one model.
- The 23 wrong engines ran in release only. In debug: NOT RUN (about 14 minutes each).
- **A fault in the normal near an edge can hide:** the normal of the neighbouring face is
  taken there. A hit the ray only touches is held to length 1 and "against the ray" only.
- `create_shape` can move a centre of mass across the world bound and is not refused; no
  test holds that (PLAN.md section 5).
- The Phase 4 hash file is compared by nobody until the build run's CI patch (m5).
- The locked `p03_alloc.rs` counts the test harness's thread too. It takes 4.4 s in debug
  here; the fault needs more than 60 s.
- What the font licences say: not read, UNVERIFIED. The build run reads them.
- From the runs before, unchanged: a command cannot change the velocity of a body outside
  the bound without moving it inside; until `shift_origin` exists a larger game cannot
  keep its bodies inside; the viewer's crates were compiled on Windows only; exactly 2^24
  bodies, shapes or pairs is not tested; `Quat::rotate` and `Quat::to_mat3` are not
  covered by AT-03-15; wasm32 is not run (K18).

## Benchmarks

NOT RUN. A plan fix run adds no engine code to time.

## Scenes to open

None yet: there is no viewer. PLAN.md section 7 lists the seven scenes of the build run.

## What I am least sure about

1. **The rule for the normal near an edge.** It takes the normal of any face whose plane is
   within the distance the hit point may be off. The reviewer's engine passes it, in some
   150,000 rays for the three seeds. Another honest engine could still meet a case I did
   not think of.
2. **The time of the debug tests in CI** ("Known limits").
3. **Whether 1e-3 is the tolerance you want for the normal.** An honest `f32` engine is far
   inside it; a fault smaller than 0.06 degrees would not be seen.

## Questions for the user

1. **The four choices of D-043** marked "Run's choice": the tolerance of the normal (1e-3),
   any face's normal at an edge, what is not judged, and the counts raised to 100. Agreed?
2. Still open from D-042: its three "Run's reading" points, and whether you want
   `P04-accept-more.patch` (BC-52).

## Plain-language explanation

The main idea of this run: a test is only as good as the wrong engine it refuses. Two
tests said in their comments what they catch, and did not catch it. "The buffer is one
short" made the lazy answer "one more than you have" right by accident. "The normal points
against the ray" let an engine pass that never looked at the surface. The cure is the same
in both: choose the case so that the lazy answer is wrong, and let the test prove that
before it asks the engine.

Three questions to check the understanding:
1. Why is one pair too many a bad case to test the count with? (The number needed is then
   always the capacity plus one, and an engine can say that without counting.)
2. A ray hits the edge of a box. Which normal is right? (That of either face that meets
   there. In `f32` the hit can land on one side or the other, so the test takes both.)
3. Why does the engine report a hit for a ray that starts inside a shape, when Unity does
   not? (Shapes are solid in the engine. What the users of a Unity game see is decided in
   the Unity layer, which can leave such hits out.)

## CI

**NOT READ when this was committed:** the run starts with the push. Expected: red on the 17
tests of "Evidence", item 4, and on nothing else, as in the run before (49548051989). CI
stays red until the build run.
````

## 9. My observations (fill in before uploading)

- Scenes I opened:
- What looked or felt wrong:
- Can I explain this phase's main idea in my own words?:
