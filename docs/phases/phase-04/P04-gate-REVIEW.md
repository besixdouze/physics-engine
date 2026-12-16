# Phase 4 gate review

- Run type: **gate review** (CLAUDE.md). Date: 2026-12-16.
- Reviewer: Claude Opus 5.5, in a new session. I did not write this code. The build commits
  of Phase 4 carry `Co-Authored-By: Claude Fable 5.2`. One commit carries Opus 5.5: 91babc5,
  the test review, which is not code. 8cd5dbf, 1ebd516 and 3ebc934 are the user's (lock,
  acceptance text, CI patch with the 60-minute limit).
- I edited nothing in the project except this file.
- Reviewed: `phase-03-approved..HEAD`.
  - Base `ec4e945`, HEAD `76d6cb17602f518f21a88236a7725d8199bc676b`.
  - 36 commits, 98 files, +58,475 / -542 lines. Engine crates and `tools/bench`: 20 files,
    +6,685 / -94. The viewer `apps/sandbox_desktop`: 25 files, +5,025.
- Read:
  - CLAUDE.md; ROADMAP Phase 4 and "Every gate"; STATUS.md (top, "Rules for every run",
    rows K18 to K21).
  - Phase 4 PLAN.md and NOTES.md. NOTES was read as claims and checked where this review
    says so.
  - DECISIONS D-041 to D-045.
  - MATH.md 5 (5.1 to 5.4, 5.2 with the chord) and 14; NETCODE.md 1 to 3; SNAPSHOT.md 1
    to 3; README.md; BENCHMARKS.md section 8 and the raw file headers.
- Engine code read in full: `phys_world/src/broadphase.rs`, `phys_world/src/query.rs`,
  `phys_collision/src/tree.rs` (without its tests). Read as diffs: `world.rs`, `state.rs`,
  `snapshot.rs`, `config.rs`, `body.rs`, `phys_collision/src/shape.rs`. Read in parts:
  `phys_collision/src/bounds.rs` (`chord`, `Motion`, `motion_box`), `phys_collision/src/query.rs`
  (`ray_hit`, `meets_ball`). The viewer: `Cargo.toml`, `scenes/s5_restore.rs`, and every line
  of `src/` that calls the engine (search below).
- Where experiments ran:
  - **Mutation trials and the extra seed:** in a `git clone` of HEAD in this session's
    scratch folder (`<clone>` below), by the order's own command. Each mutation is a patch
    file applied with `git apply` and taken back with `git apply -R`; `git status --short`
    of the clone was empty after the last one.
  - Nothing else was run inside the project except the commands of sections 1 and 2.
  - After all runs the project's `git status --porcelain` printed 0 lines.
- The reviewers' throwaway engine and fakes in `D:\dev\phase-04-evidence\review-1\` were
  listed and not run again: they belong to the test review, and this review mutates the real
  engine instead (section 3).

**Result in short: PASS.**

- No blocker.
- One major finding, in a document and not in code: **PLAN.md C1 still says that the trees
  are "in no snapshot"** (M1). The code does what the user decided (D-045 point 1, NETCODE.md
  2, AT-14-07): the rollback snapshot copies the trees, the image rebuilds them.
- Six minor findings (section 6). The one I would fix first: the motion box of stage 6 (D-045
  point 10) has no test at all; a mutation that drops it passes all 55 locked tests and all
  99 unit tests of `phys_world` (m1).
- Of 16 deliberate bugs in the real engine, **15 fail at least one locked test, in release**.
  The one that survives is m1.
- G4.1, G4.2, G4.3 and G4.5 are met. G4.4 is met as far as the source and the unit tests can
  show it; the scenes are the user's (E10).

## 1. Gate check

Run alone, from the project root, on HEAD 76d6cb1:

    $ python tools/gate/gate.py check --phase 4 --type gate
      running format: cargo fmt --all --check
      running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
      running workspace-tests: cargo test --workspace --locked --no-fail-fast
      running acceptance-debug: cargo test -p phys_acceptance --locked --no-fail-fast
      running acceptance-release: cargo test -p phys_acceptance --release --locked --no-fail-fast
      running core-metadata: cargo metadata --format-version 1 --no-deps

    VERDICT: GREEN
      [warn] No gate review file yet. Criterion E9 is not met.
    Lock code: 389dafea6c5d

Exit code 0. The one warning is this file, which did not exist yet. The lock code is the one
NOTES.md names.

## 2. The commands

All RUN on this PC (Windows 11, rustc 1.100.1 from `rust-toolchain.toml`), HEAD 76d6cb1:

| Command | Result |
|---|---|
| `cargo test --workspace --locked --no-fail-fast` | **339 passed, 0 failed, 0 ignored**; exit 0 |
| `cargo test --workspace --locked --no-fail-fast --release` | **339 passed, 0 failed, 0 ignored**; exit 0 |
| `cargo fmt --all --check` | no output; exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | `Finished`, no warning; exit 0 |
| in `<clone>`: `cargo test -p phys_acceptance --release --locked --no-fail-fast` | 55 passed, 0 failed (17 test binaries) |
| in `<clone>`: the same with `PHYS_ACCEPT_SEED=9137428815`, a seed in no file | 55 passed, 0 failed (section 3.3) |

The numbers match NOTES.md ("339 ok, 0 FAILED, 0 ignored" in both profiles).

## 3. The diff against CLAUDE.md and BRIEF section 10

### 3.1 The rules

What I looked for, and what I found:

| Rule | How it was checked | Found |
|---|---|---|
| No special-casing of test values (never 6) | search of `crates/*/src` for `PHYS_ACCEPT`, `seed`, `env::var`, `cfg(test)`, `debug_assertions` outside test modules; the extra seed (3.3) | nothing. The one `#[cfg(test)]` item outside a test module is `BroadPhase::room_bytes`, a read-only size for a unit test; no behaviour differs under test |
| No hidden state outside the snapshot (Determinism) | every field of `BroadPhase`, and what reads it | the stored box is in the shape record, so in the image, the rollback snapshot and the hash (`snapshot.rs`, `aabb_min`/`aabb_max` at 80 and 92; `state.rs` `shape_row`/`shape_from_row`). `BroadPhase` holds the trees, the pair keys, the motion boxes, the start poses, the generations for `debug_pairs`, and one flag. **None of them changes a later result:** the pairs are sorted, the dedupe rule reads boxes only, the queries sort and break ties by shape index, and `in_use(Pairs)` and `debug_pairs` are reports (0 after a restore, documented). The mutation that leaves stale trees after a restore is caught (m15 in 3.2) |
| No allocation in `World::step()` (never 11) | the locked E6 tests; reading the step path | `find_pairs` pushes into `found` only below `room` and counts the rest; `motions`, `starts` and `generations` are filled within the room `World::new` and `reserve` take; `refit` calls `BoxTrees::set_box`, which takes one node back for each it gives. `BoxTrees::insert` can grow `leaf_of`, and is called only from commands. Both E6 tests pass in debug and release |
| Deterministic pair order (G4.2) | `find_pairs`; mutations m02, m03 | keys `(A << 32) \| B`, each listed once, then `sort_unstable`: one result for one set. A tree walk in any order gives the same set |
| Deterministic math | search of the engine diff for `sin`, `cos`, `powf`, `exp`, `ln`, `atan`, `mul_add` | none in the engine. `f64::sqrt` in `bounds.rs` and `query.rs`: correctly rounded by IEEE 754 and allowed by the lint (clippy passes). `Instant` and `powf` appear in `tools/bench` only |
| `HashMap`, `HashSet`, `unsafe` (never 10; core crates forbid unsafe) | the same search | none |
| No physics or collision library (never 16) | `cargo tree -p <crate> --locked -e normal` | `phys_world` depends on `phys_collision`, `phys_dynamics`, `phys_math` and nothing else; the viewer on `phys_world`, `phys_collision`, and the crates of PLAN.md 6.2 |
| The viewer has no physics of its own (G4.4, never 8 and 9) | `Cargo.toml`; a search of `apps/sandbox_desktop/src` for `step`, `FixedStep`, `ray_cast`, `overlap`, `debug_*`, `set_body_state`, `read_image`, `restore_rollback`, and for vector arithmetic | the world moves only through `FixedStep` and `World::step()` (`scenes/mod.rs` 371, 399); picking is `World::ray_cast`; probes are `ray_cast`, `ray_cast_all`, `overlap`; boxes and pairs are `debug_aabbs` and `debug_pairs`. The vector arithmetic in `camera.rs`, `render/mesh.rs` and the shader is for the camera, mesh volumes and lighting. `phys_collision` is a dependency for `HullAsset` only, to draw a hull's triangles. Scene S5 turns a body's velocity round when it leaves 5 m (`s5_restore.rs` 55 to 68), through `set_body_state`, as a game would: host logic in a scene with no contacts, not a physics fix |
| Locked files, gate, CI (never 15) | `git log 1ebd516..HEAD -- acceptance tools/gate .github` | only 3ebc934, the user's CI patch. The build run changed no locked file. Commit f26aaa6 adds the viewer to the root `Cargo.toml`, as D-042 point 7 accepted |
| Drop nothing silently (never 17) | `find_pairs`; queries; `debug_*` | a full pair list refuses the step with the exact count; a full query buffer is `BufferTooSmall` with the count; a tree walk that ran out of room would refuse (`TooDeep` mapped to `Unsupported`; unreachable by the height bound in `tree.rs`). Mutations m07 and m14 are caught |
| Code from elsewhere (never 14) | `tree.rs` header | Box2D 2.4.1's dynamic tree, MIT, "written from that description; no code was copied". I did not compare it with Box2D's file |

### 3.2 Mutation trials

How: 16 patches, each a bug a real engine could have; for each, the 55 locked tests in
release (`cargo test -p phys_acceptance --release --locked --no-fail-fast`). The clean clone
passes all 55 first. The patches are in the scratch folder, not committed.

| # | Bug put in | Where | Locked tests that fail |
|---|---|---|---|
| m01 | **a pair missed at a large size ratio**: a box a million times larger in volume than the asker's is skipped | `broadphase.rs`, `Asker::shape` | `at_04_01_pairs_equal_brute_force`, `at_03_08_the_image_holds_the_enlarged_boxes`, `at_03_09_..._scenes_of_phase_4` |
| m02 | **unstable pair order**: the keys stay in tree order | `find_pairs`, the sort removed | `at_04_01`, `at_04_02_pair_order_restore_and_rebuild`, `at_04_04_pair_capacity`, `at_04_05_pairs_with_bodies_far_outside_the_bound`, `at_03_08_the_image_holds...`, `at_03_09_..._phase_4` |
| m03 | **order changed after a restore**: the first step after a rollback restore does not sort | `find_pairs`, `restore_trees` | `at_04_02_pair_order_restore_and_rebuild` |
| m04 | **enlarged box not saved**: the image and the snapshot write zeros for it | `state.rs`, `shape_row` | `at_03_08_the_image_holds_the_enlarged_boxes`, `at_04_02` |
| m05 | **ray normal wrong**: the normal is not turned with the body | `phys_collision/src/query.rs`, `ray_hit` | `at_04_03_rays_equal_brute_force` |
| m06 | **overlap ignoring rotation**: the query box is placed unrotated | `phys_world/src/query.rs`, `overlap` | `at_04_03_overlaps_equal_brute_force` |
| m07 | **silent pair drop at capacity**: a full list is cut off and the step goes on | `find_pairs` | `at_04_04_pair_capacity` |
| m08 | **bound not counted** for a disabled body | `World::out_of_range_bodies` | `at_04_05_commands_refuse...`, `at_04_05_the_loader_takes_a_position...`, `at_04_05_a_body_that_leaves...` |
| m09 | **loader refusing an engine-written image**: the loader refuses a position beyond 4,000 m | `state.rs`, `check_body` | `at_04_05_the_loader_takes_every_image_the_engine_writes`, `at_04_05_the_loader_takes_a_position...`, `at_04_05_commands_refuse...` |
| m10 | **sleeping body hidden from queries** | `World::candidate` | `at_04_03_rays...`, `at_04_03_overlaps...`, `at_04_06_query_arguments` |
| m11 | bound counted on X only | `World::out_of_range_bodies` | all five `at_04_05_*` |
| m12 | no motion box for a moving kinematic shape in stage 1 | `find_pairs` | `at_04_01`, `at_04_05_pairs_with_bodies_far...`, `at_03_09_..._phase_4` |
| m13 | a pair listed twice when both shapes ask | `Asker::shape` | `at_04_01`, `at_04_02`, `at_04_04_pair_capacity`, `at_04_05_pairs...`, `at_03_08_the_image...`, `at_03_09_..._phase_4` |
| m14 | `needed` is the capacity plus one, not the count | `find_pairs` | `at_04_04_pair_capacity` |
| m15 | stale trees after a rollback restore (the trees of the moment before the restore are kept) | `restore_trees` | `at_04_02`, `at_03_08_replay_after_restore_gives_the_same_hashes`, `at_03_08_rollback_with_pending_forces_replays_bit_for_bit`, `at_03_09_same_hashes_run_against_run` |
| m16 | **the refit of stage 6 uses the reach box at the end pose only, not the box of the tick's motion** (D-045 point 10; `MATH.md` 5.2) | `World::refit` | **none.** Also none of the 99 unit tests of `phys_world` (RUN in `<clone>`, release). Finding m1 |

The ten bugs the order named are m01 to m10: **all ten are caught**, each by a test of its
own gate item. m11 to m15 are caught too. NOT RUN: the mutations in debug (release only, for
time). A bug that shows only in one profile would not have been seen.

### 3.3 The extra seed

`PHYS_ACCEPT_SEED=9137428815` adds a fourth seed to every seeded locked test
(`acceptance/tests/support/p03_rng.rs`). RUN in `<clone>`, release:

    $ PHYS_ACCEPT_SEED=9137428815 cargo test -p phys_acceptance --release --locked --no-fail-fast
    17 test binaries: 55 passed, 0 failed, 0 ignored; exit 0

The engine passes the locked tests with a seed that is in no file. Not run in debug.

## 4. D-045

### 4.1 Point 1: the rollback snapshot keeps a copy of the trees

The user's decision, following `NETCODE.md` 2 and the locked AT-14-07.

- **The code matches it.** `save_rollback` writes the state and then `save_trees` (`state.rs`
  ~603): `BoxTrees::copy_from`, node for node. `restore_rollback` fills the state and then
  `restore_trees` (`state.rs` ~669; `broadphase.rs` 464): the saved trees, and the pair lists
  cleared. `read_image` builds the trees from the state (`reset_broadphase`), so nothing
  derived comes from outside (`NETCODE.md` 2, "no (rebuilt on load)"). The trees are in no
  image and not in the hash. `RollbackSnapshot::size_bytes` counts them.
- **Why the copy is safe:** a tree leaf holds "the box that is used", which follows from the
  state alone (the stored box if it holds the reach box, else the refit box). The saved trees
  were made from the saved state, so after a restore they hold what a rebuild would hold, in
  another shape, and the pairs are sorted. Mutation m15 (stale trees) is caught by four tests.
- **PLAN.md is NOT corrected.** Line 149, C1: "The tree's shape is not state and is in no
  snapshot." This is finding M1. Everything else agrees: `MATH.md` 5.2 ("The tree's shape is
  not state"), `NETCODE.md` 2 and 3, `ACCEPTANCE.md` AT-14-07, `BENCHMARKS.md` 8.4, the code
  comments. D-045 itself still says "Approved by user: not yet".
- One remark, not a finding: a snapshot restored into another world with the same layout
  signature (allowed by `NETCODE.md` 2) may need more tree nodes than that world reserved;
  `copy_from` then grows the vector. That is in `restore_rollback`, not in `step()`, so it
  breaks no rule.

### 4.2 Points 2 to 12

| Point | What | Judgement | Why |
|---|---|---|---|
| 2 | the turn of a motion between two poses is the chord `2 sin(angle/2)`, not the angle | **accept** | it is the exact distance a point at `r` moves in a straight line, so the box still holds start and end; it is never larger than `r * angle`; `chord` uses `+ - * sqrt` only, and divides by the lengths of the two quaternions, so a quaternion that is not exactly unit does not shrink it. Unit tests `the_chord_is_twice_the_sine_of_half_the_angle` and `the_motion_box_holds_the_shape_all_the_way` (2,000 cases each, sizes 0.01 to 100 m). `MATH.md` 5.2 says so. What it holds is the straight path with one turn; see section 8, item 2 |
| 3 | three version numbers from 1 to 2 | **accept** | `DETERMINISM.md` 1: the determinism version changes whenever results change, and the hash of the same commands changed. The layout signature is made of the engine and determinism versions (`NETCODE.md` 2), so a snapshot of version 1 is refused |
| 4 | a sleeping kinematic body with a velocity counts as moving in the pair rule | **accept until Phase 9, with a note (m2)** | it adds pairs and never loses one, so G4.1 holds. But stage 5 does not move a sleeping body (`BodyHot::is_simulated` excludes `asleep`), so stage 1 builds a motion box for a motion that does not happen. Phase 9 should decide that "moving" means "moves in this tick" |
| 5 | the non-finite check stands before the refit | **accept** | required: a box made from a NaN would break the tree and the image's `min <= max` rule; the step then returns `NonFinite` with the world poisoned, as Phase 3 does |
| 6 | a refit writes a kept box into the tree too | **accept** | after an image with a stored box that does not hold its shape, the tree holds the refit box; when the stored box becomes right again the tree must follow it, or the world and its copy could list different pairs. Unit test `the_tree_follows_a_stored_box_that_becomes_right_again` |
| 7 | `debug_pairs` names the shapes the pairs were found for, also when one was destroyed since | **accept** | a dead handle is the honest answer; a live handle of another shape in the same slot would be wrong |
| 8 | two ray hits are compared by the returned `f32` distance, then shape index | **accept** | the order is then right in the numbers the caller sees, and `ray_cast` and the first entry of `ray_cast_all` agree. `ray_cast` prunes at `distance.next_up()`, so an equal `f32` distance is not cut off |
| 9 | a query that meets a hull with no asset answers `AssetMissing` | **accept** | unreachable by any call; an error is better than a silent miss (never 17) |
| 10 | the refit box of an awake dynamic shape is the box of its motion in the tick | **accept the rule; add a test (m1)** | it is what `MATH.md` 5.2 and stage 6 say, and Phase 10's sweep needs it. But no test holds it: mutation m16 passes everything. The stored box is state and is hashed, so the rule decides state and still has no test |
| 11 | the default capacities take 6.2 MB | **accept** | measured by a unit test (`the_default_capacities_take_the_room_their_comment_says`); a game can ask for less in `WorldConfig` |
| 12 | the viewer's `--check` and `--picture` modes; S2's wording | **accept** | the modes use the window's own drawing and scene code, no second engine; the S2 text says what can be seen between two presses of N |

## 5. CI, benchmarks

### 5.1 CI run 49804982486 (commit 76d6cb1, HEAD)

RUN: `gh run view 49804982486`. Conclusion `success`; nothing cancelled.

- **Both hash comparisons pass:** "OK, p03-hashes: 6 files, 661 lines each, identical line by
  line." and "OK, p04-hashes: 6 files, 391 lines each, identical line by line." (log of the
  job "state hashes equal on every platform"). Windows x86_64, Linux x86_64, macOS arm64, debug
  and release. wasm32 is built and not run (K18).
- Job times: macOS 13 min 57 s, Ubuntu 23 min 14 s, **Windows 36 min 11 s** (13:13:33 to
  13:49:44). In the Windows job: Lint 2 min 19 s, **Tests (debug) 21 min 24 s**, Tests
  (release) 11 min 35 s.
- **The risk (m3).** The Windows job uses 60% of its `timeout-minutes: 60`. It was 23.5 min
  on 3ebc934 (run 49707210632); the viewer's crates came since. Phase 4 alone added about 8
  minutes of debug acceptance tests on this PC (NOTES.md: `p04_pairs` 201 s, `p04_alloc`
  75 s, `p04_queries` 66 s, `p04_capacity` 65 s, `p04_determinism` 65 s in debug). The
  Windows job grew by 12.7 minutes from run 49707210632 to this one. If each later phase adds
  8 to 13 minutes there, the limit is reached in two or three phases, around Phase 6 or 7.
  That is INFERENCE from two runs. Nothing to change in this phase; the user should watch the number.

### 5.2 Benchmarks (E7)

`BENCHMARKS.md` section 8 and seven raw files `docs/benchmarks/raw/p04-*`. Each raw file
starts with the command, the commit, the processor (Ryzen 5 5600X), memory, OS, power plan,
`rustc` version, build profile and the sampling rule (checked: `p04-2026-12-15-step.csv`).
**E7 is met.** I did not run the benchmarks again.

**The 4.6x step slowdown** (1,000 moving bodies: 0.418 ms in Phase 3, 1.915 ms now):

- Expected in direction: every step now computes, for every awake shape, a reach box and a
  motion box in `f64` (a hull walks its points), asks the trees once, sorts the keys, and
  re-inserts every shape that left its box. Section 8.2 alone, with no pairs, shows 0.25 to
  0.5 microseconds per shape.
- **Larger than it needs to be, and not explained by a profile.** About 1.5 microseconds per
  body of broad-phase cost at 1,000 bodies, and 10.9 at 10,000 in the dense scene, which
  should grow with `log N` (`MATH.md` 5.1). The run's own probe says the trees degrade as
  bodies move (nodes visited per search rising from 150 to 210 up to about 280 at 1,000), and
  nothing repairs them except `rebuild_broadphase`. That is plausible: the tree keeps its
  height bound but not its area quality. It is INFERENCE; there is no profile.
- My judgement: **acceptable for this gate**, because no Phase 4 criterion sets a time and
  nothing is optimised before Phase 15. It is a minor finding (m4) because the BRIEF goal of
  8 ms for 1,000 awake bodies has to hold contacts and a solver too, and the broad-phase
  already takes 1.9 to 2.2 ms of it. A profile before Phase 6 would show whether the tree or
  the boxes cost the time.

## 6. Findings

### Blocker

None.

### Major

**M1. PLAN.md C1 contradicts the code and the user's decision on the trees.** Line 149: "The
tree's shape is not state and is in no snapshot." The code copies the trees into the rollback
snapshot (section 4.1), as `NETCODE.md` 2 and AT-14-07 say and the user decided. D-045 still
reads "Approved by user: not yet", and STATUS.md item 1 still asks for the answer.
Fix: a docs change only: correct C1 (the trees are not state, are in no image and no hash,
and a rollback snapshot holds a copy of them); record the user's answer in D-045. No code
change. Major because it is the approved plan and the next reader of it is misled; it does
not block the gate.

### Minor

**m1. The motion box of stage 6 has no test.** `World::refit` gives every awake dynamic shape
the box of its motion in the tick (`MATH.md` 5.2; D-045 point 10). Mutation m16 replaces it
by the reach box at the end pose. RUN: all 55 locked tests pass in release, and so do the 99
unit tests of `phys_world`. The stored box is state and is hashed, so this rule decides the
state, and every test compares the engine with itself (hashes) or accepts both boxes (the
pair rules of AT-04-01 allow either). Fix: a unit test in `phys_world` that checks the stored
box of a fast-turning or fast-moving body holds its start pose and its end pose after a tick;
the locked check belongs to Phase 10 (the sweep reads it).

**m2. D-045 point 4: a sleeping kinematic body with a velocity asks for pairs with a motion
box, but does not move.** `moves_by_itself` ignores sleep; `is_simulated` excludes it.
Only extra pairs, never a missed one. Phase 9 should decide what sleep means for a kinematic
body and make both places agree.

**m3. CI time.** Windows 36 min 11 s of 60 (section 5.1). Debug tests 21 min 24 s. Not a
failure; a trend to watch.

**m4. The step is 4.6 times as slow as in Phase 3 at 1,000 bodies, and there is no profile**
(section 5.2). Accept for this gate; profile before Phase 6.

**m5. STATUS.md and NOTES.md do not have the CI result of the last commit.** NOTES "CI": "The
run for this push: NOT READ when this was committed." That run is 49804982486 (section 5.1):
green, both hash families identical, and the first time Linux and macOS built the viewer. The
next run should write it down.

**m6. A tree walk that runs out of room is reported as `Unsupported`** (`broadphase.rs` 295
and 319). It cannot happen (the height bound in `tree.rs` is 34 against a stack of 64), and
the step is refused, so nothing is lost. But `Unsupported` already means "a tick counter at
`u64::MAX`" and "a capsule as an overlap volume"; if it ever happened, a host could not tell
these apart. A nit; a distinct error or a comment in `ARCHITECTURE.md` 7 would do.

### Checked, not findings

- **The world bound** (D-042 point 2): `is_in_range` is a cube with its faces inside;
  `create_body` and `set_body_state` refuse outside; the loader takes and counts; the count
  covers disabled bodies. Mutations m08, m09 and m11 are caught.
- **The dedupe rule of `Asker::shape`:** a pair is listed by the lower index unless only the
  higher one's question finds it. I checked every case of "who asks" (both, one, a kinematic
  motion box on either side): each pair is counted once. m13 (no dedupe) is caught by six
  tests.
- **Tree balance:** `join` always goes down to a leaf and `mend` rotates on the way up, so the
  AVL bound in the header holds as far as I can follow it. The unit tests check the height.
- **`create_shape`** fits the boxes before the new shape enters the tree; `Aabb::ZERO` can
  never hold a reach box (the reach box has `SPECULATIVE_MARGIN` on every side), so the new
  shape always gets a real box.
- **Scene S5's script** and the viewer's use of `phys_collision::HullAsset`: section 3.
- **README.md** "Built in phase 4, not yet through its gate": each item names a test that
  passes; the limits are beside the claims; the benchmark numbers match `BENCHMARKS.md` 8.

## 7. Gate criteria

| Item | Status | Evidence |
|---|---|---|
| G4.1 pairs equal brute force, large size ratios | **MET** | `at_04_01_pairs_equal_brute_force`, `at_04_05_pairs_with_bodies_far_outside_the_bound` pass, debug and release; m01, m12, m13 caught; the extra seed (3.3) |
| G4.2 pair order deterministic, also after restore | **MET** | `at_04_02_pair_order_restore_and_rebuild`; the p04 hash file identical on six builds in CI; m02, m03, m15 caught |
| G4.3 ray and overlap queries equal brute force | **MET** | `at_04_03_rays_equal_brute_force`, `at_04_03_overlaps_equal_brute_force`, `at_04_06_query_arguments`; m05, m06, m10 caught |
| G4.4 viewer: camera, spawn, pause, single step, boxes, stats, instancing, no physics of its own | **MET as far as the source shows; CANNOT TELL the window** | the source reading of section 3; the 36 unit tests of `sandbox_desktop` pass. I did not open the window; the user does (E10). The mouse was never tried by anyone (NOTES) |
| G4.5 capacity: documented status and counters, nothing left out | **MET** | the four `at_04_04_*` tests and `BufferTooSmall` in `at_04_06`; m07, m14 caught |
| E1 the user's outside gate: no RED | **NOT MET; only the user can supply it** | the project's copy: `VERDICT: GREEN`, lock code 389dafea6c5d (section 1) |
| E2 earlier tests pass, debug and release | **MET** | 339 of 339 in both profiles, the 31 Phase 3 tests among them; CI green |
| E3 every criterion maps to a named test | **MET** | NOTES.md "Gate criteria and evidence" |
| E4 restore covers every new piece of state | **MET** | the one new piece of state is the stored box: in the schema, so `at_03_08_hash_covers_every_field_of_the_schema` holds it; `at_03_08_the_image_holds_the_enlarged_boxes`; the restore part of AT-04-02, both snapshot kinds; m04 caught |
| E5 hashes match on every CI platform | **MET for Windows, Linux and macOS**, debug and release (run 49804982486, HEAD). **Missing: wasm32** (K18) | section 5.1 |
| E6 no heap allocation in `World::step()` | **MET** | `at_03_10_no_heap_allocation_in_step` and `..._on_the_scenes_of_phase_4` pass, debug and release; section 3 |
| E7 benchmarks with machine, command, raw output | **MET** | section 5.2 |
| E8 known limits written; README matches | **MET**, with M1 | NOTES "Known limits"; README checked (section 6). PLAN.md is the one document that says otherwise |
| E9 gate review by another model says PASS | **this review: PASS** | |
| E10 the user opened the scenes | **NOT MET; the user's** | NOTES "Scenes to open" |
| E11 the user's approval | **NOT MET; the user's** | |

## 8. What I did not check

- The seven scenes in a window, the mouse, and the viewer on Linux or macOS at run time (CI
  builds it and runs its unit tests there). E10 is the user's.
- The mutations in debug; the extra seed in debug.
- The tree's code against Box2D's file (licence and "no code copied" are the run's word).
- `hull_distance2` and the box-against-hull separating axes in detail: the run names thin
  hulls as its weakest point (NOTES, least sure, item 1). I read them only as far as the locked
  tests exercise them; no probe with thin or nearly flat hulls was made.
- The benchmarks were not run again; the 4.6x is the run's number.
- The font licence texts beside the viewer; the licences of the 322 crates.
- `P04-run-01-DIFF.md`, `P04-run-01-REPORT.md` and `P04-run-01-evidence.json` (generated
  files), and `P04-test-REVIEW.md` beyond its verdict line.
- `tools/bench` beyond its use of `Instant` and `powf`.

## 9. What I am least sure about

1. **The extra-seed run is one seed.** A broad-phase that misses a pair only in a rare
   geometry would pass it too. The brute-force comparison over 300 ticks and five scene sizes
   per seed makes that unlikely, not impossible.
2. **The motion box holds the straight path with one turn**, from the pose at the start to the
   pose at the end. The integrator's substeps, with gyroscopic terms, do not turn about one
   fixed axis, so a point in the middle of a tick can be a little outside what the chord
   covers. Nothing reads the box inside a tick before Phase 10, and `AABB_MARGIN` is far larger
   than such a difference at today's speeds; Phase 10's plan should check it with a fast,
   tumbling body. INFERENCE, not measured.
3. **Whether the tree degrades as the run's probe says.** I have no measurement of my own.

## 10. My slips in this run

None that the guard refused. Two things I did that the rules touch:
- I searched `.github/workflows` and `acceptance/tests/support` with the Grep tool (read only),
  as the rules ask for locked files.
- The mutation patches were written in the scratch clone through a Python script in the shell.
  The clone is outside the project, and its engine files are not protected; no file under
  `acceptance/` was touched in the clone.

## Verdict

**PASS.**

No blocker; no finding in the engine code that breaks a gate item. The ten bugs the order
named are each caught by a locked test of their own item, and five more are caught too. The
one surviving bug (m1) sits in a rule that nothing reads until Phase 10, and wants a unit test
now. M1 is a document to correct before the user tags the phase. E1, E10 and E11 are the
user's.
