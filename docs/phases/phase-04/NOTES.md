# Phase 04 notes (written by Claude Code; rewritten every run)

- Run type: **fix**. Your order: "Phase 4, small FIX run (gate review findings)", D-046.
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`).
  Effort setting: not known to me.
- Date: 2026-12-16. HEAD at the start: 0af9e31. Lock code in force: **389dafea6c5d** (your
  word).
- The notes of the build run are `git show 76d6cb1:docs/phases/phase-04/NOTES.md`. They have
  the commits of the build, its slips and its deviations, which D-046 approves.

## Result in three lines

1. The major finding (M1) and the six minor ones of the gate review are handled. No engine
   code changed, and no locked file, test or tolerance.
2. One new unit test holds the rule that had none (m1). It fails on the review's mutation, in
   debug and in release, and passes on the engine.
3. Yours now: the seven scenes (E10), your outside gate (E1), your approval (E11).

## Review findings handled (fix runs only)

| Finding | What was done | Evidence |
|---|---|---|
| **M1** PLAN.md C1 says the trees are in no snapshot | C1 says now: in no portable image and not in the hash; a rollback snapshot holds a copy. Also changed: C13 of the plan, a note in D-013 ("rebuilt from state" is true for the image only), one sentence in `BENCHMARKS.md` 8.4, STATUS.md. D-045 is marked as approved | A search of every `.md`, `.rs`, `.py` and `.toml` file for "tree" near "snapshot", "image", "saved", "copied" or "rebuilt". What still has the old sentence is a record: the two reviews, `P04-run-01-REPORT.md`, D-045's own quotation, and C1's note of what it said before |
| **m1** no test for the motion box of stage 6 | New unit test `phys_world` `broadphase::tests::a_step_stores_the_box_of_the_whole_motion_of_a_dynamic_shape` | Below |
| **m2** a sleeping kinematic body asks for pairs | Reminder 6 in the Phase 9 list of STATUS.md | |
| **m3** CI time | STATUS.md, "In the Phase 6 plan run", with the three Windows times | |
| **m4** the step is 4.6 times slower, no profile | STATUS.md, "Before the Phase 6 plan run: REQUIRED" | No profile was made in this run |
| **m5** the CI result of the last commit is missing | "CI" below, and STATUS.md | |
| **m6** `Unsupported` for a walk that runs out of room | `ARCHITECTURE.md` 7 lists every case that returns code 14, with the one that cannot happen; the comment in `error.rs` names the overlap case it had left out. No new error code (D-046, point 6: my choice) | A search of `crates/` for `Unsupported` |

The review's section 9, item 2 (a tumbling body may leave the box a little in the middle of a
tick) is not a finding. It is in the Phase 10 reminders of STATUS.md.

### The test for m1, RUN

What it does: 12 seeds, 40 dynamic bodies each with 1 to 3 shapes of all four kinds, at
up to 100 m/s and up to 80 rad/s on each axis, 6 ticks: 5,766 motions. After
each tick the stored box must hold the shape's reach box at the start of the tick, at the end
and at three poses between, and it must be the box that `MATH.md` 5.2 names and no larger one.
The test also tries two wrong rules on the same motions and counts where they fail: the box
of the end alone (more than 2,000 motions), and the box around start and end without the turn
between (more than 50).

In a clone outside the project, with the review's mutation m16 (`refit` uses only the box at
the end of the tick):

    $ cargo test -p phys_world --locked --no-fail-fast
    test broadphase::tests::a_step_stores_the_box_of_the_whole_motion_of_a_dynamic_shape ... FAILED
    seed 60, slot 3: the stored box Aabb { ... } does not hold the way from (...) to (...)
    test result: FAILED. 99 passed; 1 failed
    $ cargo test -p phys_world --release --locked --no-fail-fast
    test result: FAILED. 99 passed; 1 failed

The 99 that pass are the ones the review ran: none of them sees the mutation. A second
mutation, the box around start and end without the turn, also fails this test and no other
(release only). With the engine as it is, in the same clone: 100 passed, 0 failed.

## Gate criteria and evidence

Test names are `file::function` in `acceptance/tests/`. "RUN" is this PC (Windows 11, Ryzen 5
5600X, rustc 1.100.1), in this run.

| Criterion | Test, command or document section | Status |
|---|---|---|
| G4.1 pairs equal brute force | `p04_pairs::at_04_01_pairs_equal_brute_force`; `p04_bound::at_04_05_pairs_with_bodies_far_outside_the_bound` | MET (RUN, debug and release) |
| G4.2 pair order, also after a restore | `p04_pairs::at_04_02_pair_order_restore_and_rebuild`; the pair and box lines of `p04_determinism` | MET (RUN, debug and release) |
| G4.3 queries equal brute force | `p04_queries::at_04_03_rays_equal_brute_force`, `at_04_03_overlaps_equal_brute_force`, `at_04_06_query_arguments` | MET (RUN, debug and release) |
| G4.4 the viewer | the review read its source (section 3.1 there); `cargo tree -p sandbox_desktop`; its 36 unit tests; the scenes below | MET as far as the source and the tests show it. **You have not opened the scenes (E10)** |
| G4.5 capacity: the documented error and count, nothing left out in silence | `p04_capacity::at_04_04_body_capacity`, `at_04_04_shape_capacity`, `at_04_04_pair_capacity`; `p04_reserve::at_04_04_a_request_above_the_limit_allocates_nothing`; `BufferTooSmall` in `at_04_06_query_arguments` | MET (RUN, debug and release) |
| E1 your outside gate: no RED | yours. The project's copy: "Gate check" below | NOT RUN by you yet, as far as I know |
| E2 earlier tests pass, debug and release | the 31 tests of Phase 3, unchanged | MET (RUN; CI: "CI" below) |
| E3 every criterion maps to a test | this table | MET |
| E4 restore covers every new piece of state | the new state is the stored box of each shape: `p03_state::at_03_08_*` on format version 2; `p04_image::at_03_08_the_image_holds_the_enlarged_boxes`; the restore part of AT-04-02, both snapshot kinds. This run added no state | MET (RUN, debug and release) |
| E5 hashes equal on every CI platform | `p04_determinism::at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4`; the CI job `hashes` | MET for Windows, Linux and macOS on commit 76d6cb1 (run 49804982486). **Missing: wasm32 (row K18).** For this run's commit: "CI" below |
| E6 no heap allocation in `World::step()` | `p04_alloc::at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4`; `p03_alloc::at_03_10_no_heap_allocation_in_step` | MET (RUN, debug and release) |
| E7 benchmarks of the hot path | `docs/benchmarks/BENCHMARKS.md` section 8, seven raw files. This run changed no hot path | MET |
| E8 limits written down; README matches | "Known limits" below; README.md | MET |
| E9 gate review by another model | `P04-gate-REVIEW.md`: PASS (Claude Opus 5.5). The changes of this run came after it and no one has reviewed them | MET |
| E10 you opened the scenes | "Scenes to open" below | yours |
| E11 your approval | | yours |

### The tests, RUN

    $ cargo fmt --all --check                                             clean
    $ cargo clippy --workspace --all-targets --locked -- -D warnings      no warning
    $ cargo test --workspace --locked --no-fail-fast                      340 ok, 0 FAILED, 0 ignored; exit 0
    $ cargo test --workspace --locked --no-fail-fast --release            340 ok, 0 FAILED, 0 ignored; exit 0

| Tests | Number | Debug, seconds | Release, seconds |
|---|---|---|---|
| **locked:** `p03_alloc` | 1 | 10.1 | 1.6 |
| `p03_determinism` | 1 | 40.0 | 4.0 |
| `p03_mass` | 4 | 26.6 | 5.9 |
| `p03_math` | 5 | 3.8 | 0.3 |
| `p03_motion` | 13 | 12.4 | 1.8 |
| `p03_state` | 7 | 33.1 | 4.3 |
| `p04_alloc` | 1 | 75.7 | 18.8 |
| `p04_bound` | 5 | 13.2 | 1.6 |
| `p04_capacity` | 3 | 62.6 | 3.7 |
| `p04_determinism` | 1 | 65.2 | 12.2 |
| `p04_image` | 1 | 0.9 | 0.1 |
| `p04_owed` | 7 | 0.8 | 0.1 |
| `p04_pairs` | 2 | 202.2 | 39.9 |
| `p04_queries` | 3 | 69.7 | 8.8 |
| `p04_reserve` | 1 | 0.1 | 0.0 |
| **all 55 locked tests** | **55** | | |
| unit tests: `phys_math` 63, `phys_collision` 49, `phys_dynamics` 26, `phys_world` 100 (was 99), `phys_bench` 11, `sandbox_desktop` 36 | 285 | | |

### Gate check

RUN alone on 2026-12-16, on 0af9e31 with the changes of this run:

    $ python tools/gate/gate.py check --phase 4 --type fix
      running format: cargo fmt --all --check
      running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
      running workspace-tests: cargo test --workspace --locked --no-fail-fast
      running acceptance-debug: cargo test -p phys_acceptance --locked --no-fail-fast
      running acceptance-release: cargo test -p phys_acceptance --release --locked --no-fail-fast
      running core-metadata: cargo metadata --format-version 1 --no-deps

    VERDICT: GREEN
    Lock code: 389dafea6c5d

No warning. After it only this section and one line of STATUS.md were written.

### CI

- Commit 76d6cb1 (the end of the build run), run 49804982486: green. Both comparisons pass:
  "OK, p03-hashes: 6 files, 661 lines each, identical line by line." and "OK, p04-hashes: 6
  files, 391 lines each, identical line by line." (as the review read them). macOS 13 min 57
  s, Ubuntu 23 min 14 s, Windows 36 min 11 s. It is the first time Linux and macOS built the
  viewer.
- Commit 0af9e31 (the gate review, one document), run 49824091982: **red, and not because of
  the code.** Ubuntu (28 min 31 s) and Windows (37 min 59 s) are green. The macOS job never
  started: "The job was not acquired by Runner of type hosted even after multiple attempts".
  The comparison then failed, as it must, because the files of macOS were missing.
- **The run for this push: NOT READ when this was committed.** Its result is in the closing
  message of the run.

## Deviations from the spec or plan

None new. Those of the build run are D-045, approved in D-046.

## BLOCKED

None.

## Known limits

- **Nothing collides.** A pair says "may touch". There is no contact, no solver, no sleeping
  rule and no joint.
- **The step is slow with many overlapping boxes:** 10,000 take 110 ms, seven times a tick's
  16.7 ms. 1,000 take 2.2 ms. There is no profile; one is required before the Phase 6 plan.
- **The trees seem to get worse as bodies move,** and nothing repairs them except
  `rebuild_broadphase`. A hint from a probe outside the project, not a result.
- **A sleeping kinematic body with a velocity looks for pairs** and does not move (Phase 9).
- **The box of a tick's motion** holds the straight way with one turn. What the substeps of a
  tumbling body do beside it is not tested (Phase 10).
- **The queries:** a capsule or a hull as the volume of an `overlap` is `Unsupported` until
  Phase 6. No test counts whether a query allocates; the code has no allocation in it that I
  know of, and the rule covers `World::step()`.
- **A world of exactly 2^24 bodies is allowed and not tested** (PLAN.md, U17: the memory).
- **`reserve` and `World::new` end the process if the system has no memory left** (finding m10
  of the Phase 3 review; your choice: Phase 5).
- **wasm32 builds and runs no test** (row K18).
- **CI on Windows takes 36 to 38 of its 60 minutes.**
- **The viewer** was opened on one Windows PC, and its window was driven with keys only. CI
  builds it on Linux and macOS and runs its unit tests there. A binary of it that is given to
  others needs the notices of its crates collected; 50 of them have no licence file in their
  package.

## Benchmarks

NOT RUN in this run: no hot path changed. Machine, commands and results of the build run:
`docs/benchmarks/BENCHMARKS.md` section 8, with the seven raw files `p04-*`. Medians on this
PC: `World::step` with 1,000 moving bodies 1.91 ms (Phase 3: 0.42 ms); with 1,000 and 10,000
overlapping boxes 2.24 and 110 ms; `restore_rollback` of 1,000 bodies 0.055 ms.

## Scenes to open

Each command opens one scene. The panel on the right repeats what to do, what is correct and
what is wrong. F1 to F7 change the scene. SPACE pauses, N makes one tick, R starts again, B
shows the boxes, P the pair lines. The first start compiles for a few minutes.

| Scene | Command | What to do | Correct | Wrong |
|---|---|---|---|---|
| **S1** Falling shapes | `cargo run --release --locked -p sandbox_desktop -- s1` | SPACE, then N some times | every shape is inside its box with a gap. Boxes in a pair are orange, with one yellow line for each pair. While paused nothing changes. Shapes fall through each other | a shape sticks out of its box; two boxes overlap, and still are not orange after one more tick; a colour flickers while paused |
| **S2** Sizes and speed | `cargo run --release --locked -p sandbox_desktop -- s2` | it opens paused and follows a blue cube at 20 m/s. Press N | the line from the cube to a ball is there in the first picture in which the cube reaches that ball. Balls near the ground have a line to the middle of the 100 m box | the line comes one press later, or never |
| **S3** Rays and overlaps | `cargo run --release --locked -p sandbox_desktop -- s3` | move the mouse; C changes between ray, sphere and box; V holds it; B shows the boxes | the white ball sits on the surface you see, and its stick stands straight on it. Hits are listed nearest first. A ray between the two grey capsules hits neither, though it passes both boxes. What a volume touches is pink | a hit in empty space; a farther shape before a nearer one; a pink shape that is not touched |
| **S4** Capacity | `cargo run --release --locked -p sandbox_desktop -- s4` | X adds a cube. The 6th makes 15 pairs, the 7th 21, and there is room for 16. Then Y | a red banner: "no room: Pairs, 21 needed, room for 16". The tick counter and every cube stand still. After Y it goes on | cubes turn while the banner is there; no banner |
| **S5** Save and restore | `cargo run --release --locked -p sandbox_desktop -- s5` | K saves; wait; L goes back (rollback) or I (image). T builds the trees again | the hashes of the first run and of this run stand side by side and are equal: "different 0". T changes no hash and no pair | any other hash; pairs that change at T |
| **S6** The world bound | `cargo run --release --locked -p sandbox_desktop -- s6` | watch "outside the bound"; X makes a body at x = 4,010 m | the counter goes up at about 1.6 s, then at 2, 3 and 4 s; the bodies fly on. X is answered with InvalidArgument | a body stops at the bound; the counter stays 0 |
| **S7** Kinematic motion | `cargo run --release --locked -p sandbox_desktop -- s7` | let it run | the blue cube goes straight at 1.5 m/s, its marks 0.5 m apart at one height. The marks of the yellow cube, which falls, get farther and farther apart. The grey cube stands | the blue marks bend down or come nearer to each other |

The scenes are those of the build run; this run did not open them again.

## My slips

1. **Two read-only `grep` commands in the shell reached locked files:** one named
   `acceptance/tests`, and both had `docs/spec/*.md`, which takes in `ACCEPTANCE.md`. The guard
   let both through and nothing was written. Your rule says the Grep tool; I used it for such
   searches afterwards.
2. **My first limits for the new test's own sample were guesses, and two were wrong.** The
   test passed on the engine's rule and failed on its count of motions that tell the second
   wrong rule apart: 17, then 72, then 93, where I had asked for 100. I moved the shapes
   farther from the centre, raised two of the spins, and set the two limits below the
   measured counts (2,823 and 93) to 2,000 and 50. They judge the sample and not the engine.

## What I am least sure about

1. **The new test computes the boxes it compares with `phys_collision`'s own functions**
   (`reach`, `motion_box`). Those have tests of their own against the corners of the shapes. A
   fault in both at once would not show here. What this test holds is which box `refit`
   stores.
2. **Whether CI gets a macOS machine for this push.** It did not for the last one.
3. From the build run, unchanged: the distance from a point or a box to a thin hull
   (`overlap`); why the cost of pairs grows so fast; the viewer with a mouse.

## Questions for the user

1. **D-046, point 6:** is the list in `ARCHITECTURE.md` 7 enough for finding m6, or do you
   want an error code of its own for the case that cannot happen? I recommend the list: the
   codes become the C interface in Phase 5, and a code that nothing can return would be in it
   for good.

## Plain-language explanation

**The main idea.** To let things collide, an engine must first know which things are close to
each other. Asking every body about every other body is far too slow: 10,000 bodies are 50
million questions. So each shape gets a simple box around it, a little larger than the shape,
and the boxes are put into a tree: small boxes inside larger ones, as streets are inside towns
and towns inside countries. To find the neighbours of one shape, the engine goes down only
into the parts of the tree whose box it touches. What comes out is a list of pairs that **may**
touch. Phase 6 will look at the real shapes of each pair.

**What this run added.** A fast body is in one place at the start of a tick and in another at
the end. Its box must cover the whole way between, not only the place where it arrives; else a
later phase that asks "did it pass through something on the way?" would look in the wrong
place. The engine did that already, but if someone had broken it, no test would have said so.
Now one does.

The other point was a sentence. A save for going back in time ("rollback") keeps a copy of the
tree, because copying makes going back more than ten times faster than building it again. The plan said the
opposite of what the engine does; now it says the same.

**Three questions to check your understanding:**
1. Two shapes are in the list of pairs. Do they touch?
2. Why does the box of a fast body have to cover its whole way through the tick?
3. The tree is copied into a rollback save, and it is not in the image that another computer
   gets. Why can it be left out there?

(Answers: 1. Perhaps; only their boxes are sure to overlap, or, for a kinematic body, the path
of this tick. 2. Because a thing it flies past in the middle of the tick would be missed if
only the place of arrival were looked at. 3. It can be built again from the boxes, and the
pairs come out the same; and nothing that can be computed is taken from outside.)
