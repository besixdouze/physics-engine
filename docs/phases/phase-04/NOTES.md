# Phase 04 notes (written by Claude Code; rewritten every run)

- Run type: **build**. Your order: "Phase 4, BUILD run."
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`).
  Effort setting: not known to me.
- Date: started 2026-12-15. HEAD at the start: 1ebd516. Lock code of the order: the
  placeholder `<PASTE CODE>` was still in the text. Lock code the gate check printed at the
  start: **d1ea4735797f** (the gate's output, not your word).
- Your order is **D-044** in `docs/DECISIONS.md`; the plan is `PLAN.md` next to this file.
  The notes of plan fix run 2 are `git show 1ebd516:docs/phases/phase-04/NOTES.md`.

**This file is written as the run goes. While this line is here, the run is not finished.**

## Progress

| Step of PLAN.md | Commit | State |
|---|---|---|
| D-044 recorded | 7db7f30 | done |
| 1 boxes | 5c33a57 (with a wrong message, see "My slips") | done. Unit tests only; it turns no acceptance test green |
| 2 the tree | "P04 build: step 2" | done. Unit tests only. Box2D 2.4.1's tree was opened (MIT); the code was written from the description, not ported. An insertion always goes down to a leaf, so the height has a proof (at most 34 for 2^24 shapes) and the fixed stack of 64 cannot run out |
| 3 pairs | "P04 build: step 3" | done. Green: `at_04_01_pairs_equal_brute_force`, `at_04_02_pair_order_restore_and_rebuild`, `at_03_08_the_image_holds_the_enlarged_boxes`, `at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4` (release). The commit also holds the boxes in the image record: the snapshot, the hash and the record are one struct, so the step could not be built without them |
| 4 boxes in the image | "P04 build: step 4" | done. The code came with step 3; this step added the loader's unit test (every field of the box in every slot: which values are refused and where, which are taken and written back) and SNAPSHOT.md. Green: all Phase 3 tests on version 2 |
| 5 `reserve` | "P04 build: step 5" | done. Green: `at_04_04_body_capacity`, `at_04_04_shape_capacity`, `at_04_04_pair_capacity`, `at_04_04_a_request_above_the_limit_allocates_nothing` (release) |
| 6 world bound | "P04 build: step 6" | done. Green: the five `at_04_05_*` tests (release) |
| 7 queries | "P04 build: step 7" | done. Green: `at_04_03_rays_equal_brute_force`, `at_04_03_overlaps_equal_brute_force`, `at_04_06_query_arguments` (release). The unit tests found one real fault before the first commit: the distance to a hull left out triangles whose plane the point is behind, so a point on a flat side of many triangles could be measured to a far one |
| 8 E5, E6, CI patch | "P04 build: step 8" | done on this PC. `at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4` and `at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4` pass in debug and release; both hash files are the same in debug and in release, byte for byte. **The whole workspace: 298 tests ok, 0 failed, 0 ignored, in debug (619 s) and in release (about 100 s); all 55 locked tests are among them.** `P04-ci.patch` written and checked in a fresh clone. **STOP here, as ordered: you apply it, then the run goes on** |
| the CI patch | 3ebc934, yours | Lock code in force since then: **389dafea6c5d** (your word). CI run 49707210632 for it: all green, nothing cancelled, nothing rerun. macOS aarch64 11 min, Ubuntu x86_64 16 min, Windows x86_64 23.5 min; on each 596 tests passed (debug and release), 0 failed, 0 ignored. The comparison job: "OK, p03-hashes: 6 files, 661 lines each, identical line by line." and "OK, p04-hashes: 6 files, 391 lines each, identical line by line." |
| 9 benchmarks | ad3b1a8 (the runner), "P04 build: step 9, the results" | done. `docs/benchmarks/BENCHMARKS.md` section 8, six raw files. **Slow, and said so there:** 10,000 overlapping boxes take 110 ms for one step; a restore of 1,000 bodies takes 0.64 ms, 15 times Phase 3's, because it builds the trees anew |
| 10 viewer | "P04 build: step 10" | done on this PC. `apps/sandbox_desktop`, seven scenes, 36 unit tests of its own. I looked at every scene in pictures drawn by the same code as the window, and drove the real window with keys (scene change, spawn, refused step, reserve, resize, minimise, close). **Not tried by me: the mouse in the real window.** `Cargo.lock` holds no crate and no version beyond those whose licences were read |
| 11 documents | | |

## Choices of mine inside the plan (for D-045)

1. **The turn of a motion between two known poses is the chord, `2 sin(angle / 2)`, and not
   the angle** (`phys_collision::chord`; `MATH.md` 5.2 says `r_max * angle`). A point at
   distance `r` from the axis moves exactly `r` times the chord in a straight line, so the box
   still holds the shape all the way, it is never larger than the spec's, and it needs no
   trigonometric function. For a moving kinematic shape it is `|w| T`, as PLAN.md C2 says.
2. **Three version numbers went from 1 to 2, not one.** The plan asks for the image format
   version. The determinism version goes up too, because the same commands now give another
   state hash (`DETERMINISM.md` 1), and the engine version with it, because the layout
   signature of a rollback snapshot is made of these two (`NETCODE.md` 2) and the record
   layout changed.
3. **A sleeping kinematic body with a velocity still counts as moving** in the pair rule.
   `MATH.md` 5.3 names sleep for dynamic bodies only, and the locked oracle reads it the same
   way. It can only arise from `set_asleep` or a type change; Phase 9 decides what sleep means
   for kinematic bodies.
4. **The check for non-finite values stands before the refit**, not after it: no box is ever
   made from a NaN. The step still ends in `NonFinite` with the same poisoned state as before.
5. **A refit also writes the kept box into the tree.** After a load with a wrong stored box
   the tree uses another box than the stored one. When the shape then moves into its stored
   box, the tree must change over, or the world and a copy loaded from its image could list
   different pairs. A unit test holds this.
6. **`debug_pairs` names the shapes the pairs were found for**, also when the host destroyed
   one and its slot was used again: the handle is then dead, never a later shape's.

7. **Two hits are compared by the distance that is returned** (an `f32`), then by shape
   index. So what the caller sees is in order, and `ray_cast` is the first hit of
   `ray_cast_all` also when two shapes differ by less than an `f32` can show.
8. **A hull whose asset is missing answers `AssetMissing` in a query.** No call can make such
   a world; the query must not act as if the shape were not there.

## Found out for later steps

- **R3, the viewer on the Linux runner: no system package is needed, so the CI patch has no
  install step.** From the build scripts of the downloaded crates (VERIFIED by reading; that
  the runner builds it is INFERENCE until CI runs): `wayland-sys` looks for a system library
  only without its feature `dlopen`, which winit's default feature `wayland-dlopen` turns on;
  `x11-dl` goes on when it finds none; `khronos-egl` looks only with its feature `static`;
  `smithay-client-toolkit` looks only with its feature `xkbcommon`, which winit does not turn
  on. Step 10 must therefore keep winit's default features and look at the feature tree for
  Linux. **Looked at in step 10** (`cargo tree --target x86_64-unknown-linux-gnu`):
  `wayland-sys` has `dlopen`, `smithay-client-toolkit` has no `xkbcommon`, `khronos-egl` has
  no `static`.
- **`cargo` took newer versions than the plan run read** when the viewer joined the
  workspace: nine crates (`epaint`, `epaint_default_fonts`, `ecolor`, `emath` 0.38.1;
  `jobserver`, `rustc-hash`, `zlib-rs`, `zune-core`, `zune-jpeg`). I set them back to the
  versions whose licences were read (`cargo update --precise`). No name was new. Against the
  lock file before the viewer nothing changed and nothing is gone.

## My slips

1. **The guard refused three read-only commands that named a locked file:** `sed -n` on the
   gate script, on `acceptance/tests/support/p04_bp.rs` and on `docs/ROADMAP.md`. Nothing
   was written. Each was redone once with the Read tool, as your rule says. The second and
   the third should not have happened after the first.
   **A fourth refusal** came in step 3: a `grep` with a backslash in its pattern, which the
   guard read as a name for every file. Read-only, nothing was written; redone once with the
   Grep tool.
   **Once more in step 8:** a read-only `grep` for headings named `docs/BRIEF.md`. The guard
   let it pass; your rule does not. Nothing was written; the text was then read with the Read
   tool. **A fifth refusal** in step 9: a read-only `grep` and `sed` on `tree.rs`, not a locked
   file, with a pattern of slashes and a star that the guard read as a file name. Redone once
   with the Read tool. **A sixth refusal** in step 10: a read-only listing of a downloaded
   crate's folder with the pattern `*.rs`, which the guard read as a name for protected files.
   Redone once with the Glob and Read tools. **A seventh refusal**, also in step 10: a
   read-only `cargo tree` whose output went through a `grep` with a backslash and a star.
   Redone without a pattern.
   **More than one `cd` in one command, three times** (step 8, and twice in step 10, all
   read-only, none refused). Your rule is one.
2. **Commit 5c33a57 has the wrong message.** It says "D-044 …" and holds the code of step 1.
   I sent the commit together with the writing of its message file, and that write had been
   refused. The history is not rewritten (your decision for the same slip in Phase 3).
