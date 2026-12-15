# Phase 04 notes (written by Claude Code; rewritten every run)

- Run type: **plan fix**. Your order: "Phase 4, PLAN FIX run (my answers)."
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`).
  Effort setting: not known to me.
- Date: 2026-12-15. HEAD at the start: 41778ac. Lock code of the order: 379150d4eb76. Lock
  code printed by the gate check at the end: **379150d4eb76**, the same.
- Your answers are **D-042** in `docs/DECISIONS.md`. The plan is `PLAN.md`, next to this
  file. The plan run's notes are `git show 41778ac:docs/phases/phase-04/NOTES.md`.

## Result in three lines

1. **Your nine answers are recorded and in the tests, the specs and the plan.** Three
   patches for locked files are ready in this folder; none is applied.
2. **221 tests pass and 17 fail, in debug and in release.** The 31 tests of Phase 3 pass.
   The 17 are Phase 4 tests and fail at a stub or at a rule that is not built yet.
3. **One question needs your answer** (the font licences of the viewer), and **three
   readings of mine need your look** ("Questions for the user").

## Your answers, point by point

| # | What was done | Where |
|---|---|---|
| 1 Enlarged boxes, option B | format version 2 in `SNAPSHOT.md`; the patch for the two helpers; a new test that the image has the boxes | `P04-locked.patch`; `p04_image.rs` |
| 2 World bound, with your change | the loader takes a body outside and counts it; it refuses only what is not finite and the other `BadImage` cases. `NETCODE.md` is **not locked**, so it is edited directly and is not in the patch | `NETCODE.md` 6; `ARCHITECTURE.md` 4.2; `p04_bound.rs` |
| 3 Disabled and sleeping bodies | recorded; the tests had it | D-042 |
| 4 Queries | recorded; the tests had it | D-042 |
| 5 Pairs | default 65,536; more than 2^24 is `InvalidArgument` | `ARCHITECTURE.md` 8; `p04_reserve.rs` |
| 6 CI | comes as a patch in the build run | PLAN.md section 8; STATUS.md |
| 7 Viewer | versions accepted; every crate's licence read | PLAN.md section 6.2, and below |
| 8 `shift_origin` | the Phase 13 plan decides | STATUS.md, "In Phase 13"; `ARCHITECTURE.md` 4.2 |
| 9 BC-49 to BC-51 | written as a patch | `P04-accept.patch` |

## Gate criteria and evidence

A plan fix run meets no gate item; it writes the tests for them.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G4.1 pairs equal brute force | `p04_pairs.rs`: `at_04_01_pairs_equal_brute_force`; `p04_bound.rs`: `at_04_05_pairs_with_bodies_far_outside_the_bound` | NOT MET (no engine). Written; fail at `World::in_use` |
| G4.2 pair order, also after restore | `p04_pairs.rs`: `at_04_02_pair_order_restore_and_rebuild` | NOT MET. Written; fails at `World::in_use` |
| G4.3 ray and overlap queries equal brute force | `p04_queries.rs`: three tests | NOT MET. Written; fail at `World::ray_cast_all` and `World::overlap` |
| G4.4 the viewer | PLAN.md sections 6 and 7 | NOT MET. Planned; nothing built |
| G4.5 capacity status and counters | `p04_capacity.rs`: three `at_04_04_*` tests; `p04_reserve.rs` | NOT MET. Written; fail at `World::capacity` and at the missing limit for pairs |
| E1 outside gate | Yours. Mine: the gate check below | NOT RUN (yours) |
| E2 earlier tests pass in debug and release | `cargo test --workspace --locked --no-fail-fast`, and with `--release` | **MET on this PC**: 31 of 31 locked tests, 183 of 183 unit tests |
| E3 every criterion maps to a test | PLAN.md section 8 | MET for the plan |
| E4 restore covers every new piece of state | `p04_image.rs`: `at_03_08_the_image_holds_the_enlarged_boxes`; AT-04-02; AT-03-08 with your patch | NOT MET. Written; the first fails at "format version 1, expected 2" |
| E5 hashes equal on every CI platform | `p04_determinism.rs` writes the Phase 4 hash file | NOT MET. Fails at `World::in_use`. The CI patch comes in the build run |
| E6 no heap allocation in `step()` | `p04_alloc.rs`; `p03_alloc.rs` | MET for Phase 3's scenes; NOT MET for Phase 4's |
| E7 benchmarks | build run, step 9 | NOT RUN |
| E8 known limits; README | "Known limits" below. README.md is unchanged: nothing new works | MET for this run |
| E9 gate review | after the build run. Before it: the review of these tests | NOT RUN |
| E10 scenes | PLAN.md section 7; no viewer exists | NOT RUN |
| E11 approval | Yours | NOT RUN |
| World bound | `p04_bound.rs`: five `at_04_05_*` tests | NOT MET. Written; fail at the missing bound, count and calls |
| Tests owed from Phase 3 | `p04_owed.rs`: seven tests | **MET on this PC**: 7 of 7, debug and release |

## Review findings handled (fix runs only)

There was no review. The table "Your answers, point by point" has the same use.

## Evidence

All RUN on this PC (Windows 11, rustc 1.100.1).

**1. `P04-locked.patch` in a clone** of commit b27ca76, outside the project:

```
git apply --check exit 0
git apply exit 0
 M acceptance/tests/support/p03_image.rs
 M acceptance/tests/support/p03_layout.rs
== cargo test -p phys_acceptance --locked  (the six p03 files)
test result: ok. 1 passed; 0 failed      p03_alloc         4.12s
test result: ok. 1 passed; 0 failed      p03_determinism  29.81s
test result: ok. 4 passed; 0 failed      p03_mass         27.42s
test result: ok. 5 passed; 0 failed      p03_math          4.05s
test result: ok. 13 passed; 0 failed     p03_motion        6.61s
test result: ok. 7 passed; 0 failed      p03_state        18.17s
== cargo test -p phys_acceptance --locked --release (the six p03 files)
test result: ok. 1, 1, 4, 5, 13 and 7 passed; 0 failed
```
(The file names are added and the lines shortened.) That is the engine as it is, which
writes version 1. **With a throwaway engine that writes version 2 the 31 pass as well**,
debug and release. Three wrong version 2 engines are refused by
`at_03_08_image_layout_matches_snapshot_md`: version word 1 with a record of 104 bytes;
the two box fields exchanged ("field aabb_max (Vec3) at offset 80, SNAPSHOT.md has
aabb_min"); zeros in place of the box.

**2. The three patches together.** In a clone, each of these orders passes
`git apply --check` and `git apply` with exit 0, and the files get the blob ids the patch
headers name: accept; accept-more; accept, accept-more; accept-more, accept; locked,
accept, accept-more; accept-more, accept, locked.

**3. The whole workspace.** `cargo test --workspace --locked --no-fail-fast`, debug and
release: **221 passed, 17 failed, in both, with the same reasons.** Phase 3: 1 + 1 + 4 +
5 + 13 + 7 = 31. Unit tests: `phys_bench` 8, `phys_collision` 22, `phys_dynamics` 26,
`phys_math` 56, `phys_world` 71. Owed tests: 7.

| Test | Panic |
|---|---|
| `at_04_01_pairs_equal_brute_force`, `at_04_02_pair_order_restore_and_rebuild`, `at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4`, `at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4`, `at_04_05_pairs_with_bodies_far_outside_the_bound` | `broadphase.rs:48:9: not implemented: Phase 4 build run: World::in_use` |
| `at_04_04_body_capacity`, `at_04_04_shape_capacity`, `at_04_04_pair_capacity` | `broadphase.rs:41:9: not implemented: Phase 4 build run: World::capacity` |
| `at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it`, `at_04_05_the_loader_takes_every_image_the_engine_writes` | `broadphase.rs:57:9: not implemented: Phase 4 build run: World::out_of_range_bodies` |
| `at_04_03_rays_equal_brute_force`, `at_04_06_query_arguments` | `query.rs:80:9: not implemented: Phase 4 build run: World::ray_cast_all` |
| `at_04_03_overlaps_equal_brute_force` | `query.rs:99:9: not implemented: Phase 4 build run: World::overlap` |
| `at_04_05_commands_refuse_a_position_outside_the_bound` | `create_body at [-4000.000244140625, ...], outside the bound of 4000 m  left: Ok(BodyHandle(4294967297))  right: Err(InvalidArgument)` |
| `at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched` | `tick 1: 0 bodies reported outside the bound; by the formula 5 are outside for certain and 6 at the most` |
| `at_04_04_a_request_above_the_limit_allocates_nothing` | `World::new with room for 16777217 Pairs  left: None  right: Some(InvalidArgument)` |
| `at_03_08_the_image_holds_the_enlarged_boxes` | `the image has format version 1, expected 2: the enlarged boxes are state and are not in it` |

**4. The new tests can be passed, and refuse wrong engines.** In a clone I wrote a
throwaway engine: boxes compared by brute force, format version 2, the bound, `reserve`,
no queries. **It was never in the project and is not a start for the build run.** In
release the 31 tests of Phase 3 pass on it, and so do 13 of the 17 tests above: all but
the three query tests and the E5 test, which stop at the query stubs. Then the same
engine with one fault each, against `p04_image.rs` and `p04_bound.rs`:

| Fault | Refused with |
|---|---|
| the loader has a bound | `the loader refused the image with BadImage { offset: 0 }` |
| the loaded world does not count | `bodies counted outside the bound right after the load  left: 0  right: 1` |
| the loader refits the boxes it reads | `the loader did not keep the bytes` |
| the broad-phase believes any stored box | `the box ... listed for shape 1 does not hold the reach box` |
| the loader refuses a box that does not hold its shape | `the loader refused it with BadImage { offset: 2736 }` |

**5. Why the loader does not judge a stored box.** PLAN.md (C3) had said that it refuses
one that does not hold its shape. With that rule in the throwaway engine two **locked**
tests fail: AT-03-12 ("was refused with BadImage { offset: 2916 }") and AT-03-08 ("no
change of bodies.position was accepted by the loader in any of the worlds"). Both change a
position in an image and leave the rest. So the rule is now: keep the box, do not use it
if it does not hold the shape, and take the box a refit gives.

**6. The fault in the counting allocator.** On the slow throwaway engine `p04_alloc`
failed with `[2, 2, 1]` allocations, frees and reallocations "inside step()" at 60.17 s.
With the counts kept apart by thread: the step did nothing, and the test harness's own
thread did exactly `[2, 2, 1]` when it printed "has been running for over 60 seconds". The
allocator now keeps that one thread apart. It checks itself both ways: a thread that the
test or the engine starts is counted, and one that was there before is not. After the
correction the test passes on the same engine in 61 s.

**7. The licences** (PLAN.md 6.2; from `Cargo.lock` and each crate's own `license` field,
through `cargo metadata`, in a test package outside the project; nothing was added to the
workspace). 322 crates for all systems. 313 can be used under MIT, Apache-2.0, BSD, Zlib,
ISC or 0BSD. The other nine:

| Crate | Licence |
|---|---|
| **`epaint_default_fonts` 0.38.0** | **(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0** |
| `yoke` 0.8.4, `yoke-derive` 0.8.4, `zerofrom` 0.1.8, `zerofrom-derive` 0.1.8 | Unicode-3.0 (permissive) |
| `unicode-ident` 1.0.27, `unicode-properties` 0.1.5 | (MIT OR Apache-2.0) AND Unicode-3.0 (permissive) |
| `clipboard-win` 5.5.0, `error-code` 3.4.0 | BSL-1.0 (Boost; permissive); built on none of the three systems |

Two crates offer a copyleft licence as one of several choices; the permissive choice is
taken: `self_cell` 1.3.0 (Apache-2.0 OR GPL-2.0-only), `r-efi` 7.2.0 (MIT OR Apache-2.0 OR
LGPL-2.1-or-later). 50 crates have no licence file in their package, only the field. No
crate's name looks like a physics or collision library. **Core crates do not depend on
any of them:** nothing was added, and the gate check reports nothing on the core crates'
dependencies.

**8. Format, lint and the gate check.** `cargo fmt --all --check`: exit 0.
`cargo clippy --workspace --all-targets --locked -- -D warnings`: no warning.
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
commands are the 17 tests of item 3. The seven owed tests pass because the code they hold
exists since Phase 3; each runs wrong models of its rule first. The code markers are the
`unimplemented!()` stubs (ten functions) and comments that name them.

## Deviations from the spec or plan

1. **`World::out_of_range_bodies` is a new public call** (a stub). `read_image` returns a
   world and no report, so your "counts them like step does" needed a place.
2. **C3 of the plan is changed** ("Evidence", item 5).
3. **`P04-accept-more.patch` was not ordered.** Your limit for pairs changes one sentence
   of AT-04-04, so I wrote it down as BC-52 and kept it out of the patch you ordered.
4. **The patched helpers know versions 1 and 2, not only 2.** With version 2 only, the
   Phase 3 tests would be red from the day you apply the patch until the build run.
   `p04_image.rs` is what holds the engine to version 2.
5. `NETCODE.md`, `SNAPSHOT.md`, `MATH.md` and `ARCHITECTURE.md` are not in the lock list,
   so they are edited directly.

## BLOCKED

None. **The build run needs `P04-locked.patch` applied first**; without it AT-03-08 fails
as soon as the engine writes format version 2.

## My slips

1. **Five shell commands were refused by the guard.** Nothing was written by any of them.
   Four were read-only and fall under your rule: a `sed` and `grep` line that named the
   roadmap; a `sed` with a backslash and a star in its pattern, in the licence scratch
   folder; a `sed` on a locked helper; and, after the push, a command that read the CI log
   with such a pattern again. Each was redone once the right way.
   **The fifth held `git apply` for a scratch clone and began with `git clone`, so its
   `cd` was not the first thing in the command**, and the guard could not know the folder.
   I took it as the slip "a second cd", as in the Phase 3 plan fix run 4 (B9), and redid
   it once as two commands. No locked file of the project was named or touched.
2. **My first text of D-042 gave a wrong reason** for not refitting boxes at load, and the
   plan a wrong count of licences (310 for 313). Both corrected before the commit.
3. **Two scratch clones lost part of their git objects** during the run: those dated
   before 2026-12-08. Something cleans old files out of the Windows temp folder
   (INFERENCE from the dates). **Your repository is healthy:** `git fsck` and
   `git commit-graph verify` both exit 0 there. I made new clones and ran the proof of
   "Evidence", item 1, again in one of them.

## Known limits

- **The three query tests and the E5 test never ran past their first query.** Their rules
  ran on models only.
- **The locked `p03_alloc.rs` counts the test harness's thread too.** It takes 4.1 s in
  debug here; the fault needs more than 60 s. It is locked and was not touched.
- **A command cannot change the velocity of a body outside the bound** without moving it
  inside (D-041, point 2 e; not changed by your answer).
- **No test holds a body whose origin and centre of mass lie on different sides of the
  bound.**
- **Until `shift_origin` exists, a game larger than the cube of 8 km a side cannot keep
  its bodies inside.**
- The viewer's crates were compiled on Windows only. Linux and macOS: NOT RUN.
- The Phase 4 hash file is compared by nobody until the build run's CI patch.
- From the plan run, unchanged: exactly 2^24 bodies, shapes or pairs is not tested (the
  memory); `Quat::rotate` and `Quat::to_mat3` are not covered by AT-03-15; the oracle of
  AT-04-01 is slow; wasm32 is not run (K18).

## Benchmarks

NOT RUN. A plan fix run adds no code to time.

## Scenes to open

None yet: there is no viewer. PLAN.md section 7 lists the seven scenes of the build run.

## What I am least sure about

1. **The rule for a box that does not hold its shape.** It is the only rule I found that
   passes the locked tests and loses no pair. It costs one comparison for each shape that
   is walked; the cost is not measured.
2. **The query rules against a real `f32` engine:** the band around a surface, the 4 `f32`
   steps for a hit point. No engine has met them.
3. **Whether the viewer's crates build on the Linux CI runner** with no added system
   package, and how long CI then takes.
4. **What the font licences say in detail.** I read the licence names from the crate, not
   the licence texts.

## Questions for the user

1. **The fonts of the viewer.** egui draws its text with `epaint_default_fonts`, whose
   fonts are under OFL-1.1 and the Ubuntu font licence. Accepted for the viewer? I
   recommend yes: no engine crate sees them. If no: give the viewer a font under a licence
   you choose.
2. **The three readings of D-042:** the call `World::out_of_range_bodies`; a loader that
   does not judge a stored box; a broad-phase that does not use such a box. Agreed?
3. **`P04-accept-more.patch`** (BC-52): do you want it with the other one?

## Plain-language explanation

The main idea of this run: what is saved, and what the engine believes. A shape's enlarged
box depends on where the shape was before, so it must be in the saved image. Then an
image can hold a box that is wrong, for example when somebody changed a position in it.
The engine keeps what it reads, checks the box against the shape when it needs it, and
makes a new one if it does not fit. So a wrong box costs a little time and never a
collision. The world bound follows the same thought: the engine says "this body is
outside" and counts it. It does not move the body, and it never refuses a world that it
saved itself.

Three questions to check the understanding:
1. Why may the loader not refuse a body outside the bound? (A body can fly out during a
   step. Then the engine itself would write an image that it cannot load, and a player
   could not rejoin a running game.)
2. Why is the box saved, when it could be computed from the shape's place? (It changes only
   when the shape leaves it. A fresh box would differ from the old one, so a loaded world
   could find other candidate pairs than the world it came from.)
3. The two helpers accept versions 1 and 2 of the image. What keeps the engine from staying
   at version 1? (The new test in `p04_image.rs`, which asks for version 2 and for the
   boxes.)

## CI

**Red, for the expected reason and no other.** Run 49548051989 on commit e8dc0ad, read
with `gh run view` and in its log:

| System | Format, Lint | Tests (debug) |
|---|---|---|
| windows-latest | success | 221 passed, 17 failed |
| macos-latest | success | 221 passed, 17 failed |
| ubuntu-latest | success | 221 passed, 17 failed |

The 17 are the tests of "Evidence", item 3, on every system, with the same panic lines.
The job that compares the hashes: the three debug files of Phase 3 are identical (661
lines each), and it fails because the three release files are missing. **NOT RUN in CI:**
the release tests, the wasm32 build and the gate self-test, because a failed step skips
the later ones. CI stays red until the build run.

The commit that records this changes documents only and starts one more run. Nobody has
read that run's result.
