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
