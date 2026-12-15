# Phase 04 notes (written by Claude Code; rewritten every run)

- Run type: **plan**, resumed. Your order of 2026-12-14: "Phase 4, PLAN run, RESUME."
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`).
  Effort setting: not known to me.
- Date: 2026-12-14. HEAD at the start of the resumed run: e323747 ("P04 plan run: work in
  progress", your commit of the first session's work). Lock code of the order:
  379150d4eb76. Lock code printed by the gate check at the end: **379150d4eb76**, the same.
- The plan is `docs/phases/phase-04/PLAN.md`. The proposals that wait for you are D-041 in
  `docs/DECISIONS.md`.

## Result in three lines

1. **The plan run is complete.** PLAN.md is written; 22 acceptance tests in 8 files are
   written; the gate check says `VERDICT: PLAN: REVIEW THE TESTS`. No engine code was
   written: every new function is `unimplemented!()`.
2. **15 new tests fail for the right reason** (12 at a stub, 3 at the missing world
   bound and its count; the table is under "Evidence"). **7 new tests pass**: they are the locked tests
   owed from Phase 3, for code that exists. **All 31 locked tests of Phase 3 pass**, in
   debug and in release, unchanged.
3. **The build run cannot start before you answer D-041, point 1.** `MATH.md` 5.2 puts the
   enlarged boxes of the broad-phase into the snapshot, and two locked Phase 3 helpers hold
   the image at format version 1. Option A changes the spec; option B changes those two
   files, by your hand. I recommend B.

## Gate criteria and evidence

A plan run meets no gate item; it writes the tests for them. "Written" means the test
exists and fails at a stub or at the missing rule. Test names are functions in
`acceptance/tests/`.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G4.1 pairs equal brute force | `p04_pairs.rs`: `at_04_01_pairs_equal_brute_force`; `p04_bound.rs`: `at_04_05_pairs_with_bodies_far_outside_the_bound` | NOT MET (no engine). Written; fail at `World::in_use` |
| G4.2 pair order, also after restore | `p04_pairs.rs`: `at_04_02_pair_order_restore_and_rebuild` | NOT MET. Written; fails at `World::in_use` |
| G4.3 ray and overlap queries equal brute force | `p04_queries.rs`: `at_04_03_rays_equal_brute_force`, `at_04_03_overlaps_equal_brute_force`, `at_04_06_query_arguments` | NOT MET. Written; fail at `World::ray_cast_all` and `World::overlap` |
| G4.4 the viewer | PLAN.md sections 6 and 7 | NOT MET. Planned; nothing built |
| G4.5 capacity status and counters | `p04_capacity.rs`: three `at_04_04_*` tests; `p04_reserve.rs`: `at_04_04_a_request_above_the_limit_allocates_nothing` | NOT MET. Written; fail at `World::capacity` |
| E1 outside gate | Yours. Mine: the gate check below | NOT RUN (yours) |
| E2 earlier tests pass in debug and release | `cargo test --workspace --locked --no-fail-fast`, and with `--release` | **MET on this PC**: 31 of 31 locked tests, 183 of 183 unit tests |
| E3 every criterion maps to a test | PLAN.md section 8 | MET for the plan |
| E4 restore covers every new piece of state | PLAN.md section 8; depends on D-041, point 1 | NOT MET. Open |
| E5 hashes equal on every CI platform | `p04_determinism.rs` writes the Phase 4 hash file. **The locked CI file does not compare it** ("BLOCKED", item 2) | NOT MET. Written; fails at `World::in_use` |
| E6 no heap allocation in `step()` | `p04_alloc.rs`; Phase 3's `at_03_10_no_heap_allocation_in_step` still passes | MET for Phase 3's scenes; NOT MET for Phase 4's (written; fails at `World::in_use`) |
| E7 benchmarks | build run, step 9 | NOT RUN |
| E8 known limits; README | "Known limits" below. README.md is unchanged: nothing new works | MET for this run |
| E9 gate review | after the build run. Before it: the review of these tests | NOT RUN |
| E10 scenes | PLAN.md section 7; no viewer exists | NOT RUN |
| E11 approval | Yours | NOT RUN |
| World bound (your decision D-034) | `p04_bound.rs`: four `at_04_05_*` tests | NOT MET. Written; fail at the missing bound, the missing count and `World::in_use` |
| Tests owed from Phase 3 (D-039, D-040) | `p04_owed.rs`: `at_03_14_kinematic_motion`, `at_03_15_sums_of_products_are_rounded_once`, `at_03_16_free_lists_are_stacks`, four `at_03_17_*` | **MET on this PC**, debug and release: 7 of 7 pass |

## Review findings handled (fix runs only)

Does not apply: a plan run.

## Progress, step by step

| Commit | What |
|---|---|
| e323747 (yours) | the first session's work: the stubs, five helper files, D-040 |
| 67c751c | the tests owed from Phase 3; `support/p04.rs` |
| 4aa5e80 | AT-04-01 and AT-04-02; the helper files compile, format and lint |
| b14a9a1 | AT-04-03 and the proposed AT-04-06 |
| 18b8d21 | AT-04-04 |
| dc6cdee | the proposed AT-04-05; one doc comment in `world.rs` |
| 2d6188a | E6 on Phase 4's scenes; the part of AT-04-04 that counts allocations |
| 14b4c97 | E5 on Phase 4's scenes |
| 08f2a5f | PLAN.md |
| b21d3c1 | D-041; BC-49 to BC-51 |
| 1c2c5be | NOTES.md, STATUS.md; pushed |
| the last commit | the CI result; three corrections of my own text, found on reading it again: in PLAN.md and D-041 a quotation of `SNAPSHOT.md` that joined two sentences; in PLAN.md, BC-49 and BC-51 a wrong section number of `ACCEPTANCE.md` (the table of gate items is section 4, not 8); in PLAN.md, C2, a reference to `DETERMINISM.md` 4 that I had not opened in this run, removed. And one sentence added to PLAN.md section 0 about E4, marked INFERENCE |

Engine files this resumed run touched: **one doc comment**, of
`StepReport::out_of_range_bodies` in `crates/phys_world/src/world.rs`. Everything else
under `crates/` and `tools/` is as your commit e323747 left it.

## Evidence

All on this PC (Windows 11, rustc 1.100.1), on the final test files.

**1. The whole workspace, debug and release.**
`cargo test --workspace --locked --no-fail-fast` and the same with `--release`. Counted
from the output: **221 tests `ok` and 15 `FAILED` in debug; the same in release; none
ignored.**

```
     Running tests\p03_alloc.rs        test result: ok. 1 passed; 0 failed
     Running tests\p03_determinism.rs  test result: ok. 1 passed; 0 failed
     Running tests\p03_mass.rs         test result: ok. 4 passed; 0 failed
     Running tests\p03_math.rs         test result: ok. 5 passed; 0 failed
     Running tests\p03_motion.rs       test result: ok. 13 passed; 0 failed
     Running tests\p03_state.rs        test result: ok. 7 passed; 0 failed
     Running tests\p04_alloc.rs        test result: FAILED. 0 passed; 1 failed
     Running tests\p04_bound.rs        test result: FAILED. 0 passed; 4 failed
     Running tests\p04_capacity.rs     test result: FAILED. 0 passed; 3 failed
     Running tests\p04_determinism.rs  test result: FAILED. 0 passed; 1 failed
     Running tests\p04_owed.rs         test result: ok. 7 passed; 0 failed
     Running tests\p04_pairs.rs        test result: FAILED. 0 passed; 2 failed
     Running tests\p04_queries.rs      test result: FAILED. 0 passed; 3 failed
     Running tests\p04_reserve.rs      test result: FAILED. 0 passed; 1 failed
     phys_bench 8, phys_collision 22, phys_dynamics 26, phys_math 56, phys_world 71: ok
```
(The lines are shortened; the counts are the output's. Debug times of the Phase 3 files:
4.1, 30.2, 27.5, 3.6, 6.5 and 16.1 s.)

**2. Why each new test fails** (the panic lines of the debug run; release has the same):

| Test | Panic |
|---|---|
| `at_04_01_pairs_equal_brute_force`, `at_04_02_pair_order_restore_and_rebuild`, `at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4`, `at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4`, `at_04_05_pairs_with_bodies_far_outside_the_bound` | `crates\phys_world\src\broadphase.rs:48:9: not implemented: Phase 4 build run: World::in_use` |
| `at_04_04_body_capacity`, `at_04_04_shape_capacity`, `at_04_04_pair_capacity`, `at_04_04_a_request_above_the_limit_allocates_nothing` | `crates\phys_world\src\broadphase.rs:41:9: not implemented: Phase 4 build run: World::capacity` |
| `at_04_03_rays_equal_brute_force`, `at_04_06_query_arguments` | `crates\phys_world\src\query.rs:80:9: not implemented: Phase 4 build run: World::ray_cast_all` |
| `at_04_03_overlaps_equal_brute_force` | `crates\phys_world\src\query.rs:99:9: not implemented: Phase 4 build run: World::overlap` |
| `at_04_05_commands_refuse_a_position_outside_the_bound` | `create_body at [-4000.000244140625, ...], outside the bound of 4000 m  left: Ok(BodyHandle(4294967297))  right: Err(InvalidArgument)` |
| `at_04_05_the_loader_refuses_a_position_outside_the_bound` | `bodies.position[0] of the Static body with no shape set to -4000.0002: the loader took the image; the bound is 4000 m` |
| `at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched` | `tick 1: 0 bodies reported outside the bound; by the formula 5 are outside for certain and 6 at the most` |

Every N-oracle of these tests runs before the first engine call and passed (PLAN.md
section 13 has the numbers).

**3. Format and lint.** `cargo fmt --all --check`: exit 0.
`cargo clippy --workspace --all-targets --locked -- -D warnings`: exit 0, no warning.

**4. The gate check**, `python tools/gate/gate.py check --phase 4 --type plan`:

```
VERDICT: PLAN: REVIEW THE TESTS
  [approval] New protected files need your review: acceptance/tests/p04_alloc.rs, acceptance/tests/p04_bound.rs, acceptance/tests/p04_capacity.rs, acceptance/tests/p04_determinism.rs, acceptance/tests/p04_owed.rs, acceptance/tests/p04_pairs.rs, acceptance/tests/p04_queries.rs, acceptance/tests/p04_reserve.rs, acceptance/tests/support/p04.rs, acceptance/tests/support/p04_bp.rs, acceptance/tests/support/p04_counting.rs, acceptance/tests/support/p04_geom.rs, acceptance/tests/support/p04_query.rs, acceptance/tests/support/p04_scene.rs, acceptance/tests/support/p04_stored.rs
  [warn] Command 'workspace-tests' failed with exit code 101 (can be expected in a plan run; read the output)
  [warn] Command 'acceptance-debug' failed with exit code 101 (can be expected in a plan run; read the output)
  [warn] New test p04_owed::at_03_14_kinematic_motion PASSES before implementation in 'acceptance-debug'. It may not test anything. Ask why.
  (the same warning for the six other tests of p04_owed, and all seven again for 'acceptance-release')
  [warn] Command 'acceptance-release' failed with exit code 101 (can be expected in a plan run; read the output)
  [warn] 12 code markers to read (see the marker list)
  [warn] NOTES.md for this phase is missing.
Lock code: 379150d4eb76
```

The warnings, explained:
- **The three failed commands** are the 15 new tests of item 2.
- **"PASSES before implementation", seven tests of `p04_owed.rs`.** Why: they are the
  locked tests that the Phase 3 gate review found missing (your order, D-039 and D-040:
  "New locked tests owed from Phase 3 go into Phase 4's test files"). The code they hold
  in place is Phase 3's and exists. So that such a test cannot pass by testing nothing,
  each one first runs wrong models of its rule through its own pass rule and fails if one
  gets through: gravity and damping on a kinematic body; sums in `f32`; a free list that
  is first in, first out; and for each rule of D-039 the valid case next to the refused
  one. The review's own mutations M16, M08b and M13 are what these tests are for; **I did
  not run those mutations on the engine** (the gate review's job).
- **12 code markers**: nine `unimplemented!(...)` calls (six in
  `crates/phys_world/src/broadphase.rs`, three in `query.rs`) and three comments that
  name the macro. All are the stubs of this plan run.
- **NOTES.md missing**: this file was written after that check. The check was run again
  after it; see "CI and the last gate check".

## Deviations from the spec or plan

1. **Tests that `ACCEPTANCE.md` does not have.** AT-04-05 (the world bound) and AT-04-06
   (query arguments) are new, and AT-03-14 to AT-03-17 are the owed ones. Their lines are
   proposed as BC-49 to BC-51 in `docs/research/BRIEF_CHANGES.md`. The file is locked and
   was not changed.
2. **E5 and E6 are new files, not Phase 3's files with scenes added**: `p03_determinism.rs`
   and `p03_alloc.rs` are locked. The new tests carry the old numbers in their names.
3. **Signatures that differ from `ARCHITECTURE.md` 6**: the queries and
   `rebuild_broadphase` return a `Result`; `debug_pairs` and
   `StepReport.out_of_range_bodies` are new; the handle indices are public. PLAN.md
   section 3 has the table. The spec's API block is not edited until you approve.
4. **`StepReport.pairs` and `StepReport.out_of_range_bodies` are placeholders**: the
   fields exist and `step` writes 0. They are not results.
5. **The first session wrote `p04_geom.rs` with section numbers of Ericson's book from
   memory**; the book was not opened in either session.

## BLOCKED

Nothing blocked this run. **Two things will block the build run, and both are yours:**

1. **The image format (D-041, point 1).**
   - What: an engine that follows `MATH.md` 5.2 saves the enlarged boxes; the locked
     helpers `acceptance/tests/support/p03_image.rs` (line 57,
     `if read_u32(bytes, 8) != 1`) and `p03_layout.rs` (`SHAPE_LEN: u32 = 80`, the list
     `SHAPES`) then fail AT-03-08.
   - Options: A, boxes with no history (no locked file changes; `MATH.md` 5.2 changes); B,
     the spec as written (you patch the two helpers; the plan proposes helpers that know
     both versions, so nothing is red in between).
   - You decide: A or B. I recommend B. If B: say whether the next run may prepare the
     patch in a clone outside the project for you to apply.
2. **The CI file and the Phase 4 hash file (D-041, point 8).**
   - What: `.github/workflows/ci.yml` uploads `target/tmp/p03-hashes-*.txt` and its job
     `hashes` compares the six files `p03-hashes-…` only. The Phase 4 test writes
     `target/tmp/p04-hashes-<os>-<arch>-<profile>.txt`.
   - The change, in the file's own places: (a) the step "Upload the state hashes" also
     takes `target/tmp/p04-hashes-*.txt`; (b) the step "Download the hash files of every
     system" takes both families; (c) in "Compare the hash files", `EXPECTED` and
     `FIRST_LINE` exist once for each family (`p03-hashes format 1`,
     `p04-hashes format 1`), and the files are compared inside their family.
   - When: not now. With the change in place and no Phase 4 file written, the upload step
     and the job fail. The build run brings the patch when the test first passes here,
     as `P03-ci.patch` came in Phase 3.
   - You decide: whether you want it that way.

## My slips

1. **Two shell commands that named locked files were refused by the guard** (first part
   of this resumed run): `sed -n` on `.github/workflows/ci.yml`, and on
   `acceptance/tests/p03_alloc.rs` and `p03_determinism.rs`. Both were read-only. Nothing
   was written. I read the files with the Read and Grep tools and went on, as your rule
   says. No other refusal happened.
2. A comment in `p04_capacity.rs` named `p04_alloc.rs` where `p04_reserve.rs` is meant.
   Fixed in commit 08f2a5f.
3. Three errors in documents I had already pushed, corrected in the last commit (the
   table under "Progress" names them). No test and no number changed.

## Known limits

- **No Phase 4 test has run past its first engine call.** Their rules ran on models only.
- **A broad-phase without motion boxes is certain to be caught at 60 Hz only** (PLAN.md,
  R5). The engine is run at 60 and 120 Hz.
- **Exactly 2^24 bodies or shapes is not tested** (the memory it needs).
- **`Quat::rotate` and `Quat::to_mat3` are not covered by AT-03-15**: they are not one sum
  of products of their inputs. AT-03-03 holds them to its own bound.
- **AT-04-06 is a list of fixed cases**, like AT-03-12: bad arguments, not a range.
- **The oracle side of AT-04-01 is slow in debug** (every pair of up to 2,000 shapes, 300
  ticks, 15 scenes). Not measured as a whole: the test stops at the stub. CI's job limit
  is 30 minutes (PLAN.md, R2).
- **The Phase 4 hash file is compared by nobody** until the CI file changes.
- **The scene generator uses the platform's `f64` `ln` and `exp`**, as Phase 3's does
  (PLAN.md, R8).
- **No test holds a body whose origin and centre of mass lie on different sides of the
  bound** (D-041, point 2 e).
- wasm32 is still not run (K18).

## Benchmarks

NOT RUN. A plan run adds no code to time.

## Scenes to open

None yet: there is no viewer. PLAN.md section 7 lists the seven scenes the build run
makes (falling shapes with boxes and pairs; size ratio with fast kinematic bodies; rays
and overlaps; capacity; save, restore and rebuild; the world bound; kinematic motion),
each with what correct and wrong look like.

## What I am least sure about

1. **Option B's patch.** I read what the two locked helpers do; I did not work out
   whether every check of AT-03-08 can hold for a box field as it holds for a position
   (the test changes each field of an image and looks at what the loader and the hash
   do). That needs the patch made and run in a clone.
2. **The query rules against a real `f32` engine**: the band around a surface, the 4
   `f32` steps for a hit point, the 1e-3 for a normal. The models passed; a model is not
   an engine.
3. **Whether the viewer's crates build on the Linux CI runner with no added system
   package**, and how long CI then takes. Not tried.
4. **The viewer's crate versions and licences**: a sub-agent read crates.io; I did not.
5. **The world bound on the centre of mass and not on the origin**, for a body with
   shapes: a choice with no test behind it.
6. **AT-04-01's rule for a box after a step** accepts a refit to the end pose and a refit
   to the whole motion. If you choose option A, the wording of that rule should be read
   once more against the grid.

## Questions for the user

All are D-041. The first one holds up the build run; the others change tests before the
lock if you answer otherwise.

1. **Enlarged boxes: option A or B?** (I recommend B.)
2. **The world bound.** Accept: a cube with its faces inside; `InvalidArgument` from
   commands; `BadImage` from the loader; a body that leaves is counted and not touched?
   And: may a world with a body outside write an image that the loader then refuses?
3. **Disabled bodies have no pairs and are not found by queries; sleeping ones are
   found.** Accept?
4. **Queries.** Solid shapes for a ray; a sphere or a box as the overlap volume, a
   capsule or a hull `Unsupported` until Phase 6; the calls return a `Result`. Accept?
5. **Pair capacity.** Default 65,536? A fixed upper limit like the 2^24 of bodies?
6. **The CI change** ("BLOCKED", item 2): as described, at the build run?
7. **The viewer**: the crates of PLAN.md 6.2, and `apps/sandbox_desktop` as a member of
   the engine workspace (CI then builds it on three systems)?
8. **`World::shift_origin`**: which phase?
9. **BC-49 to BC-51**: do you want the lines for `ACCEPTANCE.md` as a patch, and when?

## Plain-language explanation

The main idea of Phase 4: before two shapes can collide, the engine must know which
shapes are near each other. Testing every shape against every other is too slow for
thousands of shapes, so each shape gets a simple box around it, a little larger than the
shape, and the boxes are kept in a tree. The tree answers "which boxes overlap this one"
quickly. The list of overlapping boxes is the list of candidate pairs; a later phase looks
at each pair exactly. The same tree answers questions from a game: what does this ray
hit, what is inside this sphere. The rule of this project is that the tree may only make
things faster. It must never change an answer: the list is the same as if every pair had
been tested, it comes in a fixed order, and it is the same after a save and a restore.
The tests of this run check exactly that, by testing every pair the slow way and
comparing.

Three questions to check the understanding:
1. Why is a shape's box made a little larger than the shape, and what does that have to
   do with a saved game? (The box need not change at every small move. But then the box
   depends on where the shape was before, so it must be saved, or be made in a way that
   does not depend on the past: option B or A.)
2. A fast kinematic platform moves 0.33 m in one tick. Its box at the start of the tick
   does not touch a small ball that it will reach during the tick. How does the pair get
   into the list in time? (From the box of its whole motion in the coming tick.)
3. The pair buffer has room for 100 pairs and a step finds 101. What happens, and why not
   simply drop one? (The step is refused, nothing changes, the error names the number
   needed; the host reserves and steps again. A dropped pair is two bodies that pass
   through each other with no word, and two computers with different room would then
   disagree.)

## CI and the last gate check

**CI of the plan run: red, for the expected reason and no other.** Run 49455491766 on
commit 1c2c5be (pushed `ec4e945..1c2c5be`; started 2026-12-15 03:30 UTC, under four
minutes). RUN: `gh run view 49455491766` and its log.

| Job | Result | What the log shows |
|---|---|---|
| `checks (windows-latest)` | failure | Format: success. Lint: success. **Tests (debug): 221 tests `ok`, 15 `FAILED`** |
| `checks (ubuntu-latest)` | failure | the same: 221 `ok`, 15 `FAILED` |
| `checks (macos-latest)` | failure | the same: 221 `ok`, 15 `FAILED` |
| `state hashes equal on every platform` | failure | the three debug files of Phase 3 are present (52,142 bytes) and **identical, 661 lines**; the three release files are missing |

- **The 15 failed tests are the same 15 on each system, with the same panic lines as on
  this PC** ("Evidence", item 2): 5 at `World::in_use`, 4 at `World::capacity`, 2 at
  `World::ray_cast_all`, 1 at `World::overlap`, and the three of `p04_bound.rs` at lines
  205, 326 and 805. So every N-oracle of the new tests also passed on Linux and on macOS.
- **All 31 locked tests of Phase 3, the unit tests and the 7 owed tests pass in debug on
  the three systems.**
- **NOT RUN in CI, because a failed step skips the ones after it:** "Tests (release)",
  "Build for wasm32" and "Gate self-test". No release hash file was written, which is why
  the job `hashes` reports three files missing. On this PC the release tests ran
  ("Evidence", item 1).
- This is what a plan run with failing new tests gives with this workflow. CI stays red
  until the build run makes the Phase 4 tests pass.
- The commit that records this table changes documents only and starts one more run; its
  result is in the closing message of the run.
- The gate check was run once more after this file was written (RUN):
  `VERDICT: PLAN: REVIEW THE TESTS`, lock code 379150d4eb76, the same warnings as under
  "Evidence", item 4, without the one about NOTES.md.
