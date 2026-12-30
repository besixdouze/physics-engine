# Source diff

````diff
diff --git a/.github/workflows/ci.yml b/.github/workflows/ci.yml
index fe522a9..52a3933 100644
--- a/.github/workflows/ci.yml
+++ b/.github/workflows/ci.yml
@@ -16,6 +16,10 @@
 # run is green only when every system was compared, and a red `hashes` always means that files
 # differ or that a system which ran wrote none.
 #
+# From Phase 6 (docs/phases/phase-06/PLAN.md) the debug and the release tests of a system are two
+# jobs that run at the same time, each with the whole time limit. Every step is in one of them,
+# and every test runs in both.
+#
 # Protected file (.github/workflows/** in tools/gate/gate.json). Once the user has locked it,
 # only the user changes it.
 #
@@ -34,18 +38,26 @@ env:
   CARGO_TERM_COLOR: never
 
 jobs:
+  # No `if` and no `needs` on this job (docs/phases/phase-06/P06-test-REVIEW.md, F13). GitHub calls a
+  # job that such a line stops "skipped". `machines` does not count that as "no machine", and if
+  # an earlier try of the same run left its hash files, `hashes` compares those: the run would be
+  # green with tests that nobody ran. Whoever needs one of the two must first make `machines` red
+  # for every job of its list that did not end with a result of its own.
   checks:
-    name: checks (${{ matrix.os }})
+    name: checks (${{ matrix.os }}, ${{ matrix.build }})
     runs-on: ${{ matrix.os }}
     # Every test runs in debug and in release on every system, and none is shortened to save
-    # time. The limit only ends a job that hangs. (30 until Phase 4.)
+    # time. The limit only ends a job that hangs. (30 until Phase 4; for both builds together
+    # until Phase 6.)
     timeout-minutes: 60
     strategy:
-      # One system failing must not hide the result of the others.
+      # One job failing must not hide the result of the others.
       fail-fast: false
       matrix:
         # windows-latest and ubuntu-latest are x86_64; macos-latest is arm64.
         os: [windows-latest, ubuntu-latest, macos-latest]
+        # Gate item E2: all tests pass in debug and in release.
+        build: [debug, release]
     steps:
       - name: Check out
         uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
@@ -65,36 +77,42 @@ jobs:
           cargo fmt --version
 
       - name: Format
+        if: matrix.build == 'debug'
         run: cargo fmt --all --check
 
       - name: Lint
+        if: matrix.build == 'debug'
         run: cargo clippy --workspace --all-targets --locked -- -D warnings
 
       - name: Tests (debug)
+        if: matrix.build == 'debug'
         run: cargo test --workspace --locked --no-fail-fast
 
-      # Gate item E2: all tests pass in debug and in release.
       - name: Tests (release)
+        if: matrix.build == 'release'
         run: cargo test --workspace --release --locked --no-fail-fast
 
-      # The tests of AT-03-09 wrote one file each in each of the two test steps above
+      # The tests of AT-03-09 wrote one file each in the test step above
       # (at_03_09_same_hashes_run_against_run in acceptance/tests/p03_determinism.rs, and
       # at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4 in p04_determinism.rs,
-      # ..._of_phase_5 in p05_determinism.rs: the last through the C interface).
+      # ..._of_phase_5 in p05_determinism.rs, through the C interface, and ..._on_the_pairs_of_phase_6
+      # in p06_determinism.rs, which hashes what the narrow-phase returns).
       # The step runs after a failure too, and fails if there is no file at all. One that is
       # missing among others is found by the job `hashes`.
       - name: Upload the state hashes
         if: always()
         uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
         with:
-          name: state-hashes-${{ matrix.os }}
+          name: state-hashes-${{ matrix.os }}-${{ matrix.build }}
           path: |
             target/tmp/p03-hashes-*.txt
             target/tmp/p04-hashes-*.txt
             target/tmp/p05-hashes-*.txt
+            target/tmp/p06-hashes-*.txt
           if-no-files-found: error
 
       - name: Build for wasm32
+        if: matrix.build == 'debug'
         run: cargo build -p phys_wasm --target wasm32-unknown-unknown --locked
 
       - name: Set up Python
@@ -103,15 +121,18 @@ jobs:
           python-version: "3.15"
 
       - name: Gate self-test
+        if: matrix.build == 'debug'
         run: python tools/gate/selftest.py
 
       # CI has no Unity (docs/phases/phase-05/PLAN.md section 9). The rules of the C interface
       # are tested by the p05 tests above, which link the library into a Rust program. This step
       # shows that the shared library itself can be built, loaded and called from outside Rust.
       - name: Build the native library
+        if: matrix.build == 'release'
         run: cargo build -p phys_ffi --release --locked
 
       - name: Load the native library and call it
+        if: matrix.build == 'release'
         shell: python
         run: |
           import ctypes
@@ -137,10 +158,10 @@ jobs:
           # Version 1.0; code 1 is InvalidHandle.
           sys.exit(0 if not missing and version == 0x10000 and status == 1 else 1)
 
-  # Says which systems got no machine, and asks for another try. A job that started and then
+  # Says which jobs got no machine, and asks for another try. A job that started and then
   # failed, hung or was cancelled is not one of them: that is a result. "Re-run failed jobs"
   # would repeat it too, so after such a result no other try is asked for. If this job
-  # cannot read GitHub's record it names no system, and `hashes` then fails on the missing files.
+  # cannot read GitHub's record it names none, and `hashes` then fails on the missing files.
   machines:
     name: every system got a machine
     needs: checks
@@ -170,10 +191,15 @@ jobs:
           import subprocess
           import sys
 
+          # The jobs, and the end of the name of the files that each one writes.
           SYSTEMS = {
-              "checks (windows-latest)": "windows-x86_64",
-              "checks (ubuntu-latest)": "linux-x86_64",
-              "checks (macos-latest)": "macos-aarch64",
+              f"checks ({machine}, {build})": f"{system}-{build}"
+              for machine, system in (
+                  ("windows-latest", "windows-x86_64"),
+                  ("ubuntu-latest", "linux-x86_64"),
+                  ("macos-latest", "macos-aarch64"),
+              )
+              for build in ("debug", "release")
           }
           # GitHub's words on a job that no machine took. With other words a job is not counted
           # as "never started" and nothing is tried again.
@@ -190,6 +216,9 @@ jobs:
           repo, run, attempt = os.environ["GH_REPO"], os.environ["RUN"], int(os.environ["ATTEMPT"])
           jobs = ask(f"repos/{repo}/actions/runs/{run}/attempts/{attempt}/jobs?per_page=100")["jobs"]
           not_run, not_good = [], []
+          absent = sorted(set(SYSTEMS) - {job["name"] for job in jobs})
+          if absent:
+              sys.exit(f"The list in this job is out of date: no job is called {', '.join(absent)}.")
           for job in jobs:
               if job["name"] not in SYSTEMS:
                   continue
@@ -243,7 +272,7 @@ jobs:
 
       # The whole rule is here, in a locked file. A file that is missing, empty or different
       # fails the job. The only files that may be missing are those of a system that got no
-      # machine: the job `machines` is red for it. If such a file is there all the same, from
+      # machine, build by build: the job `machines` is red for it. If one is there all the same, from
       # an earlier try, it is compared. The lines that all systems agree on are printed in full.
       - name: Compare the hash files
         if: always()
@@ -258,18 +287,18 @@ jobs:
           SYSTEMS = ["windows-x86_64", "linux-x86_64", "macos-aarch64"]
           BUILDS = ["debug", "release"]
           # One family of files for each phase whose scenes are hashed (docs/ROADMAP.md E5).
-          FAMILIES = ["p03-hashes", "p04-hashes", "p05-hashes"]
+          FAMILIES = ["p03-hashes", "p04-hashes", "p05-hashes", "p06-hashes"]
           # AT-03-09 names four platforms. This workflow builds wasm32 and has no test runner for it.
           NOT_RUN = ["wasm32, debug and release: built by the checks job, never run (no test runner in CI)"]
-          # Systems that got no machine in this try.
+          # Systems and builds that got no machine in this try, such as macos-aarch64-debug.
           NO_MACHINE = os.environ["NO_MACHINE"].split()
-          NOT_RUN += [f"{system}, debug and release: GitHub gave no machine in this try" for system in NO_MACHINE]
+          NOT_RUN += [f"{job}: GitHub gave no machine in this try" for job in NO_MACHINE]
 
 
           def compare(family, folder):
               """Compares the files of one family. Prints what it sees; returns the problems."""
               expected = [f"{family}-{system}-{build}.txt" for system in SYSTEMS for build in BUILDS]
-              excused = [f"{family}-{system}-{build}.txt" for system in NO_MACHINE for build in BUILDS]
+              excused = [f"{family}-{job}.txt" for job in NO_MACHINE]
               first_line = f"{family} format 1"
               found = {}
               if folder.is_dir():
@@ -348,6 +377,6 @@ jobs:
                   print(f"  - {problem}")
               sys.exit(1)
           if NO_MACHINE:
-              print(f"OK for the systems that ran. NOT COMPARED: {', '.join(NO_MACHINE)}. The job `machines` is red for it.")
+              print(f"OK for the jobs that ran. NOT COMPARED: {', '.join(NO_MACHINE)}. The job `machines` is red for it.")
               sys.exit(0)
           print(f"OK: {len(FAMILIES)} families of files, each the same on every system and in both builds.")
diff --git a/README.md b/README.md
index 0aeafdf..9127763 100644
--- a/README.md
+++ b/README.md
@@ -3,10 +3,10 @@
 A 3D rigid-body physics engine, written from scratch in Rust, for developers of co-op games.
 Unity comes first, Unreal later.
 
-> **Status: early. Bodies move, the engine finds which ones are near each other, and nothing
-> collides yet.** A first Unity package moves such bodies in the Unity editor on Windows. It was
-> built in phase 5, it has not passed its gate yet, and it is a check of the way from Rust into
-> Unity, not something to make a game with. Nothing under "Planned" works today.
+> **Status: early. Bodies move, and the engine can say where two of them touch, but nothing pushes
+> them apart: bodies still pass through each other.** A first Unity package moves such bodies in the
+> Unity editor on Windows. It is a check of the way from Rust into Unity, not something to make a
+> game with. Nothing under "Planned" works today.
 
 Every item below names the test that shows it, and says what that test measures.
 - A name that starts with `at_` or `e6_` is a locked acceptance test in `acceptance/tests/`.
@@ -18,8 +18,9 @@ Every item below names the test that shows it, and says what that test measures.
   to run them.
 - Every test draws its inputs from fixed seeds. A limit below holds for those inputs.
 
-**Nothing collides.** Bodies pass through each other and through the ground. There are no
-contacts, no joints and no sleeping rules. What exists is the layer under them.
+**Bodies still pass through each other** and through the ground. The contact points of two shapes
+can be asked for (see "Built in phase 6"), but no step uses them. There are no joints and no
+sleeping rules. What exists is the layer under them.
 
 ## What exists today
 
@@ -59,8 +60,7 @@ approved on 2026-12-13):
   `at_03_02_hull_and_compound_against_two_oracles`,
   `at_03_02_compound_without_a_destroyed_part`). A convex hull has at most 64 corners,
   counted on the hull and not on the points given (`at_03_12_bad_numbers_are_refused`).
-  **Limit:** what passed its gate takes a body's mass only from its shapes. A mass set
-  directly on a body is built and not yet approved (see "Built in phase 5" below).
+  A mass can also be set directly on a body: see phase 5 below.
 - **Bodies that move** (crate `phys_world`), at a fixed timestep.
   - Free fall follows the formula of the integrator (semi-implicit Euler) at 30, 60, 120
     and 240 ticks per second (`at_03_01_free_fall_matches_the_integrator`). **Limit:**
@@ -77,8 +77,9 @@ approved on 2026-12-13):
     `(w h)^2 / 10` of itself plus 0.0001 rad (`at_03_06_orientation_update_accuracy`).
   - Forces, torques and impulses on dynamic bodies (`at_03_11_forces_and_impulses`,
     `at_03_11_force_at_a_point_and_torque_turn_the_body`). **Limit:** a dynamic body with
-    no shape has no mass. Gravity moves it; a force, a torque or an impulse on it returns
-    the error `Unsupported` and changes nothing (`at_03_17_push_on_a_body_with_no_mass`).
+    no shape and no mass set on it has no mass. Gravity moves it; a force, a torque or an
+    impulse on it returns the error `Unsupported` and changes nothing
+    (`at_03_17_push_on_a_body_with_no_mass`).
   - Damping (`at_03_13_damping_is_what_the_document_says`).
   - A kinematic body moves at the velocity it was given, and gravity and damping do not
     act on it; a static body does not move (`at_03_14_kinematic_motion`).
@@ -118,15 +119,15 @@ And from phase 4 (reviewed by a second reviewer, approved on 2026-12-16):
   shapes from 0.01 to 100 m in one scene: no pair is missing, and no pair is there without a
   reason (`at_04_01_pairs_equal_brute_force`). The list is the same after a restore and
   after the search trees are built again (`at_04_02_pair_order_restore_and_rebuild`).
-  **Limit:** a pair says "may touch". Nothing looks at whether the two shapes do, and
-  nothing pushes them apart.
+  **Limit:** a pair says "may touch", not "touch", and nothing pushes the two apart.
 - **Queries.** `ray_cast` (the nearest hit), `ray_cast_all` (every hit, sorted) and `overlap`
-  (every shape that a sphere or a box touches) test the real shapes: spheres, boxes, capsules
-  and convex hulls. Compared with a test of every shape in double precision
-  (`at_04_03_rays_equal_brute_force`, `at_04_03_overlaps_equal_brute_force`). A wrong
-  argument is an error and not an empty answer (`at_04_06_query_arguments`). **Limits:** a
-  ray that starts inside a shape hits it at distance 0; a capsule or a hull as the volume of
-  an `overlap` is refused (`Unsupported`).
+  (every shape that a volume touches) test the real shapes: spheres, boxes, capsules
+  and convex hulls. The volume of an `overlap` is a ball or a box; a capsule or a hull too since
+  phase 6, which is not approved yet. Compared with a test of every shape in double
+  precision (`at_04_03_rays_equal_brute_force`, `at_04_03_overlaps_equal_brute_force`,
+  `at_04_03_overlaps_of_capsules_and_hulls_equal_brute_force`). A wrong
+  argument is an error and not an empty answer (`at_04_06_query_arguments`). **Limit:** a
+  ray that starts inside a shape hits it at distance 0.
 - **Full means an error, never a lost body or pair.** At the limit for bodies or shapes the
   create call fails; at the limit for pairs the step is refused, the world does not change,
   and the error has the number that is needed. `reserve` raises a limit between two steps
@@ -142,7 +143,7 @@ And from phase 4 (reviewed by a second reviewer, approved on 2026-12-16):
   identical in CI run 49707210632, on commit 3ebc934), and no memory allocated inside a step
   (`at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4`).
 - **A desktop viewer for debugging** (`apps/sandbox_desktop`), with seven scenes that show
-  the items above. It draws what the engine says and has no physics of its own. Its unit
+  the items above, and five more since phase 6. It draws what the engine says and has no physics of its own. Its unit
   tests run every scene without a window: `cargo test -p sandbox_desktop --locked`.
   **Limit:** its window was opened on one Windows PC only.
 
@@ -156,19 +157,17 @@ thread, release build; 2026-12-15 and 16, commits ad3b1a8 and 8b0428b), all medi
 - A step of 1,000 moving bodies with four substeps takes 1.9 ms. Before the engine looked for
   pairs it was 0.42 ms.
 - **A step of 10,000 boxes that all overlap others takes 110 ms**, far too long for a game.
-  With 1,000 such boxes it takes 2.2 ms. Nothing is optimised yet.
+  With 1,000 such boxes it takes 2.2 ms. (With the code of phase 6 it is 21.6 and 1.5 ms: see
+  "Built in phase 6".)
 - At 1,000 bodies, saving a rollback snapshot takes 0.068 ms and restoring one 0.055 ms, for
   381,648 bytes; the state hash takes 0.25 ms. One ray into that many bodies takes 0.0024 ms.
 
 Nothing collides in these scenes, so the numbers say nothing about a scene with contacts.
 
-## Built in phase 5, not yet through its gate
-
-Built on 2026-12-22 and 23. **It is not approved:** a second reviewer found two faults, a false
-`Busy` and worlds that were lost when Unity loaded the scripts anew. Both are fixed since, and
-nobody has reviewed the fixes. Every test named here passed on one Windows PC (x86_64), in a debug
-and in a release build; the Unity tests in the Unity editor 6000.3.9f1 on that PC. Still nothing
-collides.
+And from phase 5 (reviewed twice by a second reviewer, approved on 2026-12-24). The first review
+found two faults, a false `Busy` and worlds that were lost when Unity loaded the scripts anew; the
+second read and tried the fixes and passed them. The Rust tests run on the three systems of CI, the
+Unity tests in the Unity editor 6000.3.9f1 on one Windows PC only. Still nothing collides.
 
 - **A mass set directly on a body**, with or without shapes, as Unity's `Rigidbody.mass`
   (`BodyMass::Total`, `World::set_body_mass`). With shapes, the shapes say where the mass
@@ -202,15 +201,23 @@ collides.
     error and changes nothing (`at_05_02_bad_arguments`, `at_05_02_two_faults_in_one_call`).
   - **A panic inside the library becomes an error code.** The program that called goes on;
     that one world answers `WorldPoisoned` from then on and other worlds are untouched
-    (`at_05_02_forced_panic`).
+    (`at_05_02_forced_panic`). **Limit:** no test reaches the guards of the two calls that make
+    and destroy a world.
   - A full world, and the 65th world of a process, are errors that say what was full
     (`at_05_02_room_and_the_last_error`, `at_05_02_every_world_there_is`). A second call
     into a world while one is running returns `Busy` (`at_05_02_two_calls_at_once`), and nothing
-    else does: threads that make, step and destroy worlds of their own never get it
-    (`at_05_02_busy_only_from_the_same_world`).
+    else does: the library's own list of worlds runs under two and three scripted threads in every
+    order of their steps (`at_05_02_every_order_of_calls`), and real threads that make, step and
+    destroy worlds of their own never get it (`at_05_02_busy_only_from_the_same_world`).
+    **Limits:** real threads rarely meet at the right moment, so of the two only the first is
+    strong evidence. And two threads that make worlds at the same moment can meet at the last free
+    place of the 64: one can be told `CapacityExceeded` although the place is free again a moment
+    later (`docs/spec/FFI.md` 5).
   - The answers a host reads are held too: the type and the enabled bit of a copied state
     (`at_05_02_the_flags_of_a_copied_state`), and the step's count of bodies outside the world
-    bound (`at_05_02_the_report_counts_the_bodies_out_of_range`).
+    bound (`at_05_02_the_report_counts_the_bodies_out_of_range`). **Limit:** the asleep bit and the
+    count of used-up slots are held by a unit test only (`phys_ffi`
+    `a_sleeping_body_and_a_retired_slot_are_reported`).
   - **A thread with other float settings is refused** (another rounding mode, flush to
     zero, denormals are zero) by every call that would change a world, because its results
     would differ from other computers' (`at_05_03_float_environment`).
@@ -273,11 +280,82 @@ collides.
   2b2b7dd), at 1,000 bodies: the step 1.9 ms, the state hash 0.25 ms, restoring a rollback
   snapshot 0.055 ms, saving one 0.062 ms. A snapshot is 385,648 bytes now, 4 more for a body.
 
+## Built in phase 6, not approved yet
+
+Built on 2026-12-27 and 28. A second reviewer examined it on 2026-12-28 and did not pass it: a search for the
+closest points could stop without its proof and still say "apart", in 6 of 2,000,000 hard pairs and 12
+of 560,000 hard casts, with a wrong direction or a hit that was late. That is repaired (2026-12-29). The
+reviewer examined the repair on the same day and passed it with known limits and three minor findings
+(`docs/phases/phase-06/P06-gate-REVIEW-2.md`). The phase is not approved yet. All 107 acceptance tests pass on the three
+systems of CI (Windows x86_64, Linux x86_64, macOS arm64), debug and release, in CI run 52377940427 on commit
+3dd3062, before the repair, and on one Windows PC after it.
+**It says where two shapes touch. Nothing uses it yet: bodies still pass through each other.**
+
+- **Four functions for every two of sphere, box, capsule and convex hull** (crate
+  `phys_collision`): `distance`, `penetration`, `contact` and `cast`. They work on the shapes
+  themselves, never on a ball or a box in place of one. Compared with a slow, separate
+  double-precision method on 10,800 pairs from 5 mm to 5 m, among them pairs that just touch, one
+  shape inside the other, needles, thin plates and sizes up to 1 to 1,000: distance and depth
+  within 0.01% plus 0.02 mm, the direction within half a degree
+  (`at_06_01_every_pair_against_the_oracle`). The same holds up to 4,000 m from the origin, plus
+  four steps of an `f32` there, about 1 mm (`at_06_04_far_from_the_origin`).
+  - **"Apart" is only said with a proof.** Where rounding hides it, the search runs once more with twice the
+    digits. Held by unit tests of `phys_collision` with boxes, hulls and capsules of 0.3 mm to 100 m against
+    each other, as thin as 1 to 1,000 (`apart_is_always_proven`,
+    `the_contacts_that_the_review_names_have_their_proof`). **Limit:** a few pairs that are some nanometres apart are
+    said to touch.
+- **Up to four contact points for a pair**, each with its place on both shapes, the gap there, and a
+  number that says which corner or edges made it. Where two faces lie on each other the points
+  cover at least 90% of what four corners can cover (`at_06_02_the_points_cover_the_contact`,
+  `at_06_02_leaning_faces_keep_their_corners`), and after a move of less than 1 mm and 0.1 degree at
+  least 95% of the numbers come back (`at_06_02_ids_come_back_after_a_small_move`).
+  - **Limits:** two parallel edges that touch have one point and not two. A capsule at a box or a
+    hull has two points at most. With the two shapes in the other order the numbers are others,
+    and up to 2% of the points of a pair of kinds may then be told apart in another way
+    (`at_06_06_ids_name_the_same_places_in_both_orders`).
+- **A cast of a moving shape**, which finds thin walls too: the first touch is never said to be
+  late, and early by at most 0.001% of the way, 1 mm for 100 m (`at_06_05_casts`; 10,200 casts for
+  each two kinds). It also gives the direction in which the two meet (unit tests
+  `the_normal_parts_the_shapes_at_the_touch` and `no_hit_is_late_and_its_normal_is_that_of_the_touch`; the
+  second also with needles, plates and sizes from 0.3 mm to 100 m). **Limits:** the shape does not turn on
+  its way, and there is no world query for it yet. A shape of 0.2 mm that is thrown 100 m stops at the limit of
+  the search in about 3 casts of 1,000; the answer then says so.
+- **A search that does not end says so.** Each search has a limit of rounds; at the limit the answer
+  is marked and counted, in a set of 1,002,000 hard pairs (`at_06_03_what_does_not_converge_says_so`), and
+  `World::debug_contacts` keeps the contact with its mark (`phys_world`
+  `a_contact_whose_search_stopped_at_its_limit_is_there_and_says_so`). **Limit:** a world does not count such
+  searches yet; only the four functions do.
+  Numbers that no shape has are refused by name (`at_06_03_bad_numbers_are_refused`).
+- **No memory and nothing remembered:** the four functions allocate nothing
+  (`e6_the_narrow_phase_allocates_nothing`) and give the same bits in two runs
+  (`at_03_09_same_hashes_run_against_run_on_the_pairs_of_phase_6`), in a debug and a release build, and
+  on the three systems of CI: six files of 193 lines, identical in CI run 52377940427, on commit 3dd3062.
+  **Limit:** wasm32 is built and never run.
+- **`World::debug_contacts`** gives the contacts of a world as it stands now, for looking at
+  (`phys_world` `contacts::tests`). It takes memory while it runs and is not for every frame.
+- **The search trees are built anew in every tenth step**, so crowded worlds stay fast. No answer
+  depends on it, also not after a restore (`at_06_07_saved_around_a_rebuild`).
+- **Five more scenes in the viewer**, S8 to S12: contact points for every two kinds, a box that is
+  tipped, the same pairs near and far from the origin, hard shapes, and casts
+  (`cargo run --release --locked -p sandbox_desktop -- s8`, and so on to `s12`).
+
+**Measured on the same PC** (`docs/benchmarks/BENCHMARKS.md`, sections 12 and 13; one thread,
+release build), medians:
+- The contacts of 1,000 bodies of all four kinds, packed so densely that 10,628 pairs are near each
+  other, take 2.4 ms. A pair of boxes that touch takes 0.92 microseconds, a pair of hulls with 64 corners
+  5.65. This was planned to be faster for the first two (2.0 ms and 0.35 microseconds). Since 2026-12-28 the
+  measured speed is accepted, and these limits hold against getting slower, by the least time on this PC:
+  2.5 ms, 1.0 and 7 microseconds. Measured by it on 2026-12-29: 2.19 ms, 0.82 and 5.32 microseconds (section
+  13.1).
+- A step of 10,000 boxes that all overlap others takes 21.6 ms where it was 128 before, still too
+  long for a game; with 1,000 such boxes 1.5 ms. With 100 bodies that fly apart a step takes 12%
+  longer than before, with 200 bodies 7%.
+
 ## Planned (not built)
 
-- Collision between spheres, boxes, capsules and convex hulls, plus static triangle meshes
-  for levels
-- Contacts, friction, stacking, joints, sleeping, fast-moving bodies
+- Contacts that act: bodies that push each other apart, friction, stacking, joints, sleeping,
+  fast-moving bodies
+- Static triangle meshes for levels
 - Identical results from identical inputs across the tested platforms, with the platforms
   listed
 - Session record and replay
diff --git a/acceptance/tests/p04_queries.rs b/acceptance/tests/p04_queries.rs
index 8ec4e17..9d4afbf 100644
--- a/acceptance/tests/p04_queries.rs
+++ b/acceptance/tests/p04_queries.rs
@@ -606,9 +606,10 @@ fn row_of_bodies() -> (World, Vec<BodyHandle>) {
 // AT-04-06 (BC-50; the rules: `docs/DECISIONS.md` D-042, point 4): a ray
 // whose direction is not a unit vector within 1e-3, or with a number that is not finite,
 // or with a negative length, is `InvalidArgument`; so is a query volume with a size that
-// is not positive or a rotation that is not a unit quaternion. A capsule or a hull as a
-// query volume is `Unsupported` until Phase 6. A disabled body is never found; a sleeping
-// one is. No query changes the world.
+// is not positive or a rotation that is not a unit quaternion. A capsule and a hull are
+// query volumes like a sphere and a box since Phase 6 (D-057, point 4; D-058); a hull that
+// is not registered is `AssetMissing`. A disabled body is never found; a sleeping one is.
+// No query changes the world.
 // A ray that starts inside a shape hits it at distance 0 with the normal against the ray.
 // Catches: a NaN that reaches the tree walk, a direction that is used without being
 // normalised (the distances are then in other units), a query volume that is silently
@@ -620,7 +621,12 @@ fn row_of_bodies() -> (World, Vec<BodyHandle>) {
 #[test]
 fn at_04_06_query_arguments() {
     check_the_row_with_the_oracle();
-    let (world, bodies) = row_of_bodies();
+    let (mut world, bodies) = row_of_bodies();
+    let corners = [0, 1, 2, 3, 4, 5, 6, 7].map(|k: u32| {
+        let side = |axis: u32, half: f64| if k >> axis & 1 == 0 { -half } else { half };
+        base::vec3([side(0, ROD[0]), side(1, ROD[1]), side(2, ROD[0])])
+    });
+    world.register_hull(7, &corners).expect("register_hull");
     let before = base::image_of(&world);
     let all = every_body();
     // A ray along +x from x = -5, 100 m long: it meets the static box at 4.5 m, the
@@ -869,17 +875,85 @@ fn at_04_06_query_arguments() {
         1,
         "a box of 2 m at x = 10"
     );
-    // A capsule or a hull as the query volume needs the narrow-phase of Phase 6. It is
-    // refused, and never answered with its box or its ball.
-    let capsule = ShapeKind::Capsule {
-        half_height: 0.5,
-        radius: 0.5,
+    // A capsule and a hull, never answered with their box or their ball: the slanted rod
+    // meets nothing, though its box and its ball hold the kinematic sphere.
+    let rod = |half_height: f32, radius: f32| ShapeKind::Capsule {
+        half_height,
+        radius,
     };
-    for kind in [capsule, ShapeKind::Hull { asset: 1 }] {
+    let good_rod = rod((ROD[1] - ROD[0]) as f32, ROD[0] as f32);
+    let hull = ShapeKind::Hull { asset: 7 };
+    for kind in [good_rod, hull] {
+        for (x, degrees, want) in RODS {
+            let position = Vec3::new(x as f32, 0.0, 0.0);
+            let rotation = base::quat(about_z(degrees));
+            let mut by = every_body();
+            let find = |by: &QueryFilter| -> Vec<BodyHandle> {
+                let found = overlap_all(&world, &kind, position, rotation, by);
+                assert!(
+                    found.windows(2).all(|w| w[0].index() < w[1].index()),
+                    "the set is not in ascending shape index: {found:?}"
+                );
+                let ray = |h: &ShapeHandle| hits.iter().find(|r| r.shape == *h);
+                let body = |h| ray(h).expect("a shape the good ray hits").body;
+                found.iter().map(body).collect()
+            };
+            let want: Vec<BodyHandle> = want.iter().map(|k| bodies[*k]).collect();
+            let at = format!("{kind:?} at x = {x}, turned by {degrees} degrees");
+            assert_eq!(find(&all), want, "{at}");
+            // The filter: without the first body found, and without bodies that move.
+            if let Some(first) = want.first() {
+                by.exclude_body = *first;
+                assert_eq!(find(&by), want[1..], "{at}, without {first:?}");
+            }
+            by = every_body();
+            (by.kinematics, by.dynamics) = (false, false);
+            let fixed = want.iter().filter(|b| **b == bodies[0]).copied();
+            assert_eq!(find(&by), fixed.collect::<Vec<_>>(), "{at}, only statics");
+        }
+        // One room short: refused with the count, as for a sphere.
+        let lying = base::quat(about_z(90.0));
+        let place = Vec3::new(15.0, 0.0, 0.0);
+        assert_eq!(
+            world.overlap(&kind, place, lying, &all, &mut [ShapeHandle::NONE; 1]),
+            Err(PhysError::BufferTooSmall { needed: 2 }),
+            "overlap of {kind:?} with room for 1 of 2 shapes"
+        );
+    }
+    let unknown = ShapeKind::Hull { asset: 8 };
+    let far = Vec3::new(f32::NAN, 0.0, 0.0);
+    let long = Quat { w: 2.0, ..unit };
+    let refused: [(&str, ShapeKind, Vec3, Quat, PhysError); 12] = {
+        use PhysError::{AssetMissing, InvalidArgument};
+        [
+            ("a radius of 0", rod(1.0, 0.0), at, unit, InvalidArgument),
+            ("radius -1", rod(1.0, -1.0), at, unit, InvalidArgument),
+            ("radius NaN", rod(1.0, f32::NAN), at, unit, InvalidArgument),
+            ("height -1", rod(-1.0, 1.0), at, unit, InvalidArgument),
+            ("height NaN", rod(f32::NAN, 1.0), at, unit, InvalidArgument),
+            ("a capsule nowhere", good_rod, far, unit, InvalidArgument),
+            ("a hull nowhere", hull, far, unit, InvalidArgument),
+            ("a long rotation", good_rod, at, long, InvalidArgument),
+            ("the same, a hull", hull, at, long, InvalidArgument),
+            ("an unknown hull", unknown, at, unit, AssetMissing),
+            // As in `create_shape`: a bad number is reported before a missing asset.
+            ("both faults", unknown, far, unit, InvalidArgument),
+            ("both, turned", unknown, at, long, InvalidArgument),
+        ]
+    };
+    for (what, kind, position, rotation, why) in refused {
+        assert_eq!(
+            world.overlap(&kind, position, rotation, &all, &mut [ShapeHandle::NONE; 8]),
+            Err(why),
+            "overlap with {what}: {kind:?}"
+        );
+    }
+    // With the bad number made good each is taken; a capsule of half height 0 is a ball.
+    for kind in [rod(1.0, 1.0), rod(0.0, 1.0), good_rod, hull] {
         assert_eq!(
-            world.overlap(&kind, at, unit, &all, &mut [ShapeHandle::NONE; 8]),
-            Err(PhysError::Unsupported),
-            "overlap with the query volume {kind:?}"
+            overlap_all(&world, &kind, at, unit, &all).len(),
+            1,
+            "{kind:?} at x = 10"
         );
     }
     assert!(
@@ -888,6 +962,24 @@ fn at_04_06_query_arguments() {
     );
 }
 
+/// The half thickness and the half length of a rod along Y. The hull has square ends; the
+/// capsule lies inside the hull.
+const ROD: [f64; 2] = [0.25, 6.0];
+/// Where the rod is asked for on the row's line: x, its turn about Z in degrees, and the
+/// bodies of the row that it meets.
+const RODS: [(f64, f64, &[usize]); 5] = [
+    (-0.6, 0.0, &[0]),
+    (10.6, 0.0, &[1]),
+    (15.0, 90.0, &[1, 2]),
+    (14.0, 45.0, &[]),
+    (35.0, 90.0, &[3]),
+];
+
+fn about_z(degrees: f64) -> Q4 {
+    let half = degrees.to_radians() / 2.0;
+    [0.0, 0.0, half.sin(), half.cos()]
+}
+
 /// Rays that start inside a body of the row: the body's place in the row, the origin and
 /// the direction, which meets no other body.
 const STARTS_INSIDE: [(usize, V3, V3); 4] = [
@@ -955,4 +1047,38 @@ fn check_the_row_with_the_oracle() {
         |k: usize, x: f64, radius: f64| p04::geom::sphere_overlaps(&row[k], [x, 0.0, 0.0], radius);
     assert!(touches(1, 10.9, 1.0) && !touches(0, 10.9, 1.0) && !touches(2, 10.9, 1.0));
     assert!((0..4).all(|k| touches(k, 20.0, 30.0)));
+    // The rods, 5 cm or more from any other answer: the thinner capsule still meets what the
+    // hull meets, and a box thicker by 5 cm meets no more.
+    for (x, degrees, want) in RODS {
+        let placed = |solid: Solid| Placed {
+            solid,
+            pos: [x, 0.0, 0.0],
+            rot: qmat(about_z(degrees)),
+        };
+        let thin = placed(Solid::Capsule {
+            half_height: ROD[1] - ROD[0] - 0.05,
+            radius: ROD[0] - 0.05,
+        });
+        let thick = ROD[0] + 0.05;
+        let thick = placed(Solid::Box {
+            half: [thick, ROD[1] + 0.05, thick],
+        });
+        for (k, body) in row.iter().enumerate() {
+            let sure = match &body.solid {
+                Solid::Box { .. } => p04::geom::box_overlaps(&thin, body),
+                _ => p04::geom::sphere_overlaps(&thin, body.pos, 0.5),
+            };
+            assert_eq!(
+                (sure, p04::geom::box_overlaps(body, &thick)),
+                (want.contains(&k), want.contains(&k)),
+                "the rod at x = {x}, turned by {degrees} degrees, and body {k}"
+            );
+        }
+        let around = thin.tight_box();
+        let ball = p04::geom::sphere_overlaps(&row[1], [x, 0.0, 0.0], ROD[1]);
+        assert!(
+            degrees != 45.0 || ball && around.overlaps(&row[1].tight_box()),
+            "the box and the ball around the slanted rod must hold body 1"
+        );
+    }
 }
diff --git a/acceptance/tests/p05_threads.rs b/acceptance/tests/p05_threads.rs
index 95e7684..1c8ba76 100644
--- a/acceptance/tests/p05_threads.rs
+++ b/acceptance/tests/p05_threads.rs
@@ -1,24 +1,514 @@
 //! AT-05-02, "two calls at once", the other half (gate item G5.2; `docs/spec/FFI.md` 5; finding
-//! M1 of `docs/phases/phase-05/P05-gate-REVIEW.md`): `Busy` means that another call is using
-//! **this same world**, and nothing else. `at_05_02_two_calls_at_once` of `p05_errors.rs` shows
-//! that two calls on one world are told apart; here a world belongs to one thread, so no call
-//! of that thread on it may ever be refused.
+//! M1 of `docs/phases/phase-05/P05-gate-REVIEW.md` and finding m-f of `P05-gate-REVIEW-2.md`):
+//! `Busy` means that another call is using **this same world**, and nothing else.
+//! `at_05_02_two_calls_at_once` of `p05_errors.rs` shows that two calls on one world are told
+//! apart; here a world belongs to one thread, so no call of that thread on it may ever be refused.
+//!
+//! Two tests, for two questions:
+//! - `at_05_02_every_order_of_calls`: is the rule right? The registry of the library, the same
+//!   code, runs under two or three scripted threads in every order there is
+//!   (`support/p05_orders.rs`). A fault in the rule shows on every machine, every time.
+//! - `at_05_02_busy_only_from_the_same_world`: does the library keep it with real threads,
+//!   through its C interface? Here a fault shows or not as the threads happen to meet. A pass is
+//!   weak evidence; a failure is a fault.
+//!
+//! Neither reads the clock, and neither passes or fails by the number of processors: every loop
+//! ends after a number of calls that is written here.
 //!
 //! Tolerance: none. One false refusal is a failure.
 
 #[path = "support/p05.rs"]
 mod p05;
+#[path = "support/p05_orders.rs"]
+mod p05_orders;
 
 use p05::abi::*;
 use p05::child;
-use std::sync::Barrier;
-use std::sync::atomic::{AtomicU64, Ordering};
-use std::time::{Duration, Instant};
+use p05_orders::{Orders, Watched, every_order};
+use phys_ffi::convert::Convention;
+use phys_ffi::registry::{Refused, Registry, Word};
+use phys_world::{World, WorldConfig};
+use std::collections::BTreeMap;
+use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
+use std::sync::{Barrier, Mutex, MutexGuard, PoisonError};
+
+// ---------------------------------------------------------------- what is judged
+
+/// A table of worlds. The library's registry is one; the others are wrong on purpose.
+trait Table: Sync {
+    /// A new world, as `phys_world_create` makes it. `entered` is told the place as soon as the
+    /// maker has it. None: no place is free.
+    fn make(&self, entered: &dyn Fn(usize)) -> Option<u64>;
+    /// One call on a world. `entered` is run as soon as the call has the world.
+    fn call(&self, world: u64, entered: &dyn Fn()) -> Result<(), Refused>;
+    /// Ends a world, as `phys_world_destroy` does.
+    fn end(&self, world: u64, entered: &dyn Fn()) -> Result<(), Refused>;
+}
+
+// SAFETY: one number behind a lock, so every thread sees the same one, each call is one step, and
+// who finds a number has seen all that was done before it was written.
+unsafe impl Word for Watched {
+    fn swap_if(&self, from: u64, to: u64) -> Result<(), u64> {
+        Watched::swap_if(self, from, to)
+    }
+
+    fn put(&self, to: u64) {
+        Watched::put(self, to);
+    }
+}
+
+impl Table for Registry<Watched> {
+    fn make(&self, entered: &dyn Fn(usize)) -> Option<u64> {
+        let mut held = self.hold_free()?;
+        entered(held.index());
+        let mut config = WorldConfig::default();
+        config.capacities.bodies = 1;
+        config.capacities.shapes = 1;
+        config.capacities.assets = 0;
+        config.capacities.pairs = 1;
+        let world = World::new(&config).expect("a small world");
+        let handle = held.open(world, Convention::Unity);
+        drop(held);
+        Some(handle)
+    }
+
+    fn call(&self, world: u64, entered: &dyn Fn()) -> Result<(), Refused> {
+        let held = self.hold(world)?;
+        entered();
+        drop(held);
+        Ok(())
+    }
+
+    fn end(&self, world: u64, entered: &dyn Fn()) -> Result<(), Refused> {
+        let mut held = self.hold(world)?;
+        entered();
+        let gone = held.close();
+        drop(held);
+        assert!(gone.is_some(), "a living world is in its place");
+        Ok(())
+    }
+}
+
+/// The rule written a second time, with either half of finding M1 put back. A place's number is
+/// the start of its world times two, plus 1 while somebody uses it.
+///
+/// Each half of the fault is the same mistake: to look at whose the place is, and to take the flag
+/// afterwards, of whoever has the place by then.
+struct Model {
+    places: [Watched; 4],
+    /// The start of the next world of each place. Only who has the place's flag touches it.
+    next: [AtomicU64; 4],
+    search_looks_first: bool,
+    call_looks_first: bool,
+}
+
+impl Model {
+    fn new(search_looks_first: bool, call_looks_first: bool) -> Model {
+        Model {
+            places: Default::default(),
+            next: std::array::from_fn(|_| AtomicU64::new(1)),
+            search_looks_first,
+            call_looks_first,
+        }
+    }
+
+    /// The flag of the place, if the world `start` lives there (0: none).
+    fn take(&self, place: usize, start: u64, looks_first: bool) -> Result<(), Refused> {
+        let number = &self.places[place];
+        let refused = |is: u64| match is / 2 == start {
+            true => Refused::Busy,
+            false => Refused::NoSuchWorld,
+        };
+        if !looks_first {
+            return number.swap_if(2 * start, 2 * start + 1).map_err(refused);
+        }
+        let first = number.look();
+        if first / 2 != start {
+            return Err(Refused::NoSuchWorld);
+        }
+        // The fault: whoever lives here by now, the flag is taken, and only then comes the look
+        // that finds a stranger.
+        let now = number.look() & !1;
+        number.swap_if(now, now + 1).map_err(|_| Refused::Busy)?;
+        if now / 2 != start {
+            number.put(now);
+            return Err(Refused::NoSuchWorld);
+        }
+        Ok(())
+    }
+
+    fn parts(world: u64) -> (usize, u64) {
+        ((world % 4) as usize, world / 4)
+    }
+}
+
+impl Table for Model {
+    fn make(&self, entered: &dyn Fn(usize)) -> Option<u64> {
+        let place = (0..self.places.len())
+            .find(|&place| self.take(place, 0, self.search_looks_first).is_ok())?;
+        entered(place);
+        let start = self.next[place].fetch_add(1, Ordering::Relaxed);
+        self.places[place].put(2 * start);
+        Some(4 * start + place as u64)
+    }
+
+    fn call(&self, world: u64, entered: &dyn Fn()) -> Result<(), Refused> {
+        let (place, start) = Model::parts(world);
+        self.take(place, start, self.call_looks_first)?;
+        entered();
+        self.places[place].put(2 * start);
+        Ok(())
+    }
+
+    fn end(&self, world: u64, entered: &dyn Fn()) -> Result<(), Refused> {
+        let (place, start) = Model::parts(world);
+        self.take(place, start, self.call_looks_first)?;
+        entered();
+        self.places[place].put(0);
+        Ok(())
+    }
+}
+
+// ---------------------------------------------------------------- the rule
+
+/// What a world is at a moment.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+enum Is {
+    Free,
+    /// A call has it.
+    Used,
+    Dead,
+}
+
+/// What the calls of one run were told, or of all runs together.
+#[derive(Clone, Copy, Debug, Default)]
+struct Told {
+    calls: u64,
+    done: u64,
+    busy: u64,
+    dead: u64,
+    /// Of `dead`: another world lived in the place.
+    dead_beside: u64,
+    /// Worlds that were made in a place other than the first, because that was not free.
+    elsewhere: u64,
+}
+
+#[derive(Debug, Default)]
+struct Book {
+    /// For each world its place and everything it was, one after the other.
+    worlds: BTreeMap<u64, (usize, Vec<Is>)>,
+    /// The places in which a world is being made.
+    making: Vec<usize>,
+    told: Told,
+    wrong: Vec<String>,
+}
+
+impl Book {
+    fn lives_in(&self, place: usize) -> bool {
+        self.worlds
+            .values()
+            .any(|(at, was)| *at == place && was.last() != Some(&Is::Dead))
+    }
+}
+
+/// What one run shares: the table, a world that every script knows, and the book. The book is
+/// written in the same turn as the touch that made it true, so it is never behind.
+struct Run<T> {
+    table: T,
+    known: u64,
+    book: Mutex<Book>,
+}
+
+impl<T: Table> Run<T> {
+    /// `lives`: the world that everybody knows is still there when the scripts begin.
+    fn new(table: T, lives: bool) -> Run<T> {
+        let mut run = Run {
+            table,
+            known: 0,
+            book: Mutex::default(),
+        };
+        run.known = run.make().expect("the first world");
+        if !lives {
+            assert!(run.ask(run.known, true), "nobody uses the first world");
+        }
+        run.book().told = Told::default();
+        run
+    }
+
+    fn book(&self) -> MutexGuard<'_, Book> {
+        self.book.lock().unwrap_or_else(PoisonError::into_inner)
+    }
+
+    /// A new world. Rules: there is a place for it, no other world is in that place and no other
+    /// is being made there; no handle comes twice.
+    fn make(&self) -> Option<u64> {
+        let at = AtomicU64::new(u64::MAX);
+        let world = self.table.make(&|place| {
+            at.store(place as u64, Ordering::Relaxed);
+            let mut book = self.book();
+            if book.making.contains(&place) || book.lives_in(place) {
+                book.wrong
+                    .push(format!("place {place} was given to a second world"));
+            }
+            book.making.push(place);
+        });
+        let place = at.into_inner() as usize;
+        let mut book = self.book();
+        book.told.calls += 1;
+        let Some(world) = world else {
+            book.wrong.push("no place for a world".to_owned());
+            return None;
+        };
+        book.told.elsewhere += u64::from(place > 0);
+        book.making.retain(|p| *p != place);
+        if book.worlds.insert(world, (place, vec![Is::Free])).is_some() {
+            book.wrong.push(format!("the handle {world:#x} came twice"));
+        }
+        Some(world)
+    }
+
+    /// A call on a world, or its end. The rule: the answer says what the world was at some moment
+    /// of the call: free, used by another call, or dead. And who gets it is alone with it.
+    fn ask(&self, world: u64, ends: bool) -> bool {
+        let began = self.book().worlds[&world].1.len() - 1;
+        let entered = || {
+            let mut book = self.book();
+            let was = &mut book.worlds.get_mut(&world).expect("a world of this run").1;
+            let before = was.last().copied();
+            was.push(Is::Used);
+            if before != Some(Is::Free) {
+                book.wrong
+                    .push(format!("{world:#x} was given to a call while {before:?}"));
+            }
+        };
+        let answer = match ends {
+            true => self.table.end(world, &entered),
+            false => self.table.call(world, &entered),
+        };
+        let mut book = self.book();
+        book.told.calls += 1;
+        let (place, was) = book.worlds.get_mut(&world).expect("a world of this run");
+        let (place, meanwhile) = (*place, was[began..].to_vec());
+        match answer {
+            Ok(()) => {
+                was.push(if ends { Is::Dead } else { Is::Free });
+                book.told.done += 1;
+            }
+            Err(Refused::Busy) => {
+                book.told.busy += 1;
+                if !meanwhile.contains(&Is::Used) {
+                    book.wrong.push(format!(
+                        "{world:#x} is said to be busy, and it was {meanwhile:?} all the time"
+                    ));
+                }
+            }
+            Err(Refused::NoSuchWorld) => {
+                book.told.dead += 1;
+                book.told.dead_beside += u64::from(book.lives_in(place));
+                if !meanwhile.contains(&Is::Dead) {
+                    book.wrong.push(format!(
+                        "{world:#x} is said to be dead, and it was {meanwhile:?} all the time"
+                    ));
+                }
+            }
+        }
+        answer.is_ok()
+    }
+}
+
+// ---------------------------------------------------------------- the scripts
+
+/// A world of the thread's own: made, used, ended.
+fn own<T: Table>(run: &Run<T>) {
+    if let Some(world) = run.make() {
+        run.ask(world, false);
+        run.ask(world, true);
+    }
+}
+
+/// As `own`, without the end.
+fn make_and_call<T: Table>(run: &Run<T>) {
+    if let Some(world) = run.make() {
+        run.ask(world, false);
+    }
+}
+
+/// Ends the world that everybody knows, in three tries at most: in some orders whoever uses it
+/// never gets its turn.
+fn end_known<T: Table>(run: &Run<T>) -> bool {
+    (0..3).any(|_| run.ask(run.known, true))
+}
+
+/// Ends the world that everybody knows. The next world, of its own, gets the same place.
+fn replace<T: Table>(run: &Run<T>) {
+    if end_known(run) {
+        own(run);
+    }
+}
+
+/// As `replace`, without the end of its own world.
+fn replace_and_call<T: Table>(run: &Run<T>) {
+    if end_known(run) {
+        make_and_call(run);
+    }
+}
+
+/// Two calls with the handle that everybody knows, dead or alive.
+fn call_twice<T: Table>(run: &Run<T>) {
+    run.ask(run.known, false);
+    run.ask(run.known, false);
+}
+
+fn call_once<T: Table>(run: &Run<T>) {
+    run.ask(run.known, false);
+}
+
+/// All that came out of one list of scripts.
+#[derive(Debug, Default)]
+struct Found {
+    orders: Orders,
+    told: Told,
+    /// What was wrong in the last of these orders. Nothing comes after the first that is wrong.
+    wrong: Option<String>,
+}
+
+fn go_through<T: Table>(table: impl Fn() -> T, lives: bool, scripts: &[fn(&Run<T>)]) -> Found {
+    let mut found = Found::default();
+    found.orders = every_order(
+        scripts,
+        || Run::new(table(), lives),
+        |run, panicked| {
+            let mut book = run.book();
+            if let Some(text) = panicked {
+                book.wrong.push(format!("a script panicked: {text}"));
+            }
+            let (all, one) = (&mut found.told, book.told);
+            all.calls += one.calls;
+            all.done += one.done;
+            all.busy += one.busy;
+            all.dead += one.dead;
+            all.dead_beside += one.dead_beside;
+            all.elsewhere += one.elsewhere;
+            if !book.wrong.is_empty() {
+                found.wrong = Some(book.wrong.join("; "));
+            }
+            found.wrong.is_none()
+        },
+    );
+    found
+}
+
+/// The two shortest lists, one for each half of finding M1.
+fn short_lists<T: Table>(table: impl Fn() -> T) -> [(&'static str, Found); 2] {
+    [
+        (
+            "two makers, short",
+            go_through(&table, false, &[make_and_call, make_and_call]),
+        ),
+        (
+            "a dead handle, short",
+            go_through(&table, true, &[replace_and_call, call_once]),
+        ),
+    ]
+}
+
+fn long_lists<T: Table>(table: impl Fn() -> T) -> [(&'static str, Found); 4] {
+    [
+        ("two makers", go_through(&table, false, &[own, own])),
+        (
+            "a dead handle",
+            go_through(&table, true, &[replace, call_twice]),
+        ),
+        (
+            "two callers",
+            go_through(&table, true, &[replace, call_once, call_once]),
+        ),
+        ("a maker more", go_through(&table, true, &[replace, own])),
+    ]
+}
+
+// Catches: a search for a free place that takes the busy flag of a place in which another thread
+// has just opened a world, so that the owner of that world is told `Busy` by its own first call
+// (finding M1, first half); a call with the handle of a destroyed world that does the same to the
+// next world of its place (M1, second half); a place that two makers get; a `Busy` or an
+// `InvalidHandle` that was true at no moment of the call; a flag that is not given back.
+// Negative checks (N-oracle): the rule goes over a second registry first, the test's own. Written
+// right it breaks no rule in any order; with the first half of M1 put back, and with the second, it
+// does, both every time and on every machine. And the library's registry really works through the
+// numbers it is given (a turn for every call at least), and the orders meet every case.
+// N-mutation (P06 plan run, in a clone, on 1, 2, 3 and 12 processors, 10 runs of each in debug and in
+// release): the library's registry with either half put back failed in 160 runs of 160, always with
+// the same words; as it is it failed in 0 of 80.
+#[test]
+fn at_05_02_every_order_of_calls() {
+    let show = |who: &str, lists: &[(&str, Found)]| {
+        for (list, found) in lists {
+            println!("AT-05-02, every order, {who}, {list}: {found:?}");
+        }
+    };
+    let right = || Model::new(false, false);
+    for lists in [&short_lists(right)[..], &long_lists(right)[..]] {
+        show("the rule written again", lists);
+        assert!(
+            lists.iter().all(|(_, found)| found.wrong.is_none()),
+            "N-oracle: a right registry breaks a rule of this test"
+        );
+    }
+    let search = short_lists(|| Model::new(true, false));
+    let call = short_lists(|| Model::new(false, true));
+    show("a search that looks first", &search);
+    show("a call that looks first", &call);
+    for (half, found) in [("first", &search[0].1), ("second", &call[1].1)] {
+        assert!(
+            found.wrong.is_some(),
+            "N-oracle: the {half} half of finding M1 breaks no rule of this test: {found:?}"
+        );
+    }
+
+    let library = || Registry::with_words(Watched::default);
+    let judge = |lists: &[(&str, Found)]| {
+        show("the library", lists);
+        for (list, found) in lists {
+            assert!(
+                found.orders.turns >= found.told.calls,
+                "N-oracle, {list}: the registry does not work through the numbers it was given, so \
+                 the threads were in no order of this test: {found:?}"
+            );
+            assert!(
+                found.wrong.is_none(),
+                "{list}: order {} breaks a rule: {}",
+                found.orders.runs,
+                found.wrong.as_deref().unwrap_or("")
+            );
+        }
+    };
+    // The short ones first: a call that takes more turns than it should is met here, and not after
+    // a hundred thousand orders.
+    judge(&short_lists(library));
+    let library = long_lists(library);
+    judge(&library);
+    let told = |k: usize| library[k].1.told;
+    assert!(
+        told(0).elsewhere > 0
+            && [1, 2]
+                .iter()
+                .all(|&k| told(k).busy > 0 && told(k).dead_beside > 0 && told(k).done > 0),
+        "N-oracle: not every case was met: a second maker, a world in use, a dead handle beside a \
+         living world"
+    );
+}
+
+// ---------------------------------------------------------------- real threads
 
 const THREADS: usize = 6;
-/// The length of each part. The first fault this test is for was met about 100,000 times a second
-/// in a release build.
-const SECONDS: f64 = 1.5;
+/// The first part: the worlds that each thread makes for itself.
+const WORLDS_EACH: u64 = 1_000_000;
+/// The second part: the rounds, the calls of each thread in a round while the world everybody
+/// knows may live and after it is dead, and the worlds that are made in its place.
+const ROUNDS: u64 = 20_000;
+const CALLS_BEFORE: u64 = 100;
+const CALLS_AFTER: u64 = 250;
+const WORLDS_AFTER: u64 = 4;
 
 fn small() -> WorldDesc {
     WorldDesc {
@@ -38,7 +528,7 @@ struct Seen {
     busy_destroy: AtomicU64,
     /// Any answer that no part of this test allows.
     other: AtomicU64,
-    /// The second part only: calls whose handle was dead when it was looked at.
+    /// The second part only: calls with a handle that was dead before the call began.
     dead: AtomicU64,
 }
 
@@ -56,6 +546,8 @@ fn end(world: u64, busy: impl Fn(), other: impl Fn()) {
             BUSY => busy(),
             _ => return other(),
         }
+        // On one processor whoever uses the world needs it to go on.
+        std::thread::yield_now();
     }
 }
 
@@ -73,22 +565,23 @@ fn own_world(seen: &Seen) {
     end(world, || count(&seen.busy_destroy), || count(&seen.other));
 }
 
-fn check(seen: &Seen, part: &str) {
+fn check(seen: &Seen, part: &str, worlds: u64, dead: u64) {
     println!("AT-05-02, {part}: {seen:?}");
     let get = |n: &AtomicU64| n.load(Ordering::Relaxed);
-    assert!(
-        get(&seen.worlds) > 1_000,
-        "N-oracle, {part}: too few worlds to show anything: {seen:?}"
-    );
     assert_eq!(
         [&seen.busy_step, &seen.busy_destroy, &seen.other].map(get),
         [0; 3],
         "{part}: (Busy from a step, Busy from a destroy, any other refusal) on worlds that one \
          thread alone uses: {seen:?}"
     );
+    assert_eq!(
+        [&seen.worlds, &seen.dead].map(get),
+        [worlds, dead],
+        "N-oracle, {part}: (worlds, calls with a dead handle): {seen:?}"
+    );
 }
 
-/// Runs `body` on every thread, again and again until the part is over.
+/// Runs `body` on every thread; they begin together.
 fn on_all_threads(body: impl Fn(usize) + Sync) {
     let start = Barrier::new(THREADS);
     std::thread::scope(|scope| {
@@ -96,10 +589,7 @@ fn on_all_threads(body: impl Fn(usize) + Sync) {
             let (start, body) = (&start, &body);
             scope.spawn(move || {
                 start.wait();
-                let ends = Instant::now() + Duration::from_secs_f64(SECONDS);
-                while Instant::now() < ends {
-                    body(thread);
-                }
+                body(thread);
             });
         }
     });
@@ -107,57 +597,86 @@ fn on_all_threads(body: impl Fn(usize) + Sync) {
 
 fn worlds_of_their_own() {
     let seen = Seen::default();
-    on_all_threads(|_| own_world(&seen));
-    check(&seen, "worlds of their own");
+    on_all_threads(|_| (0..WORLDS_EACH).for_each(|_| own_world(&seen)));
+    check(
+        &seen,
+        "worlds of their own",
+        THREADS as u64 * WORLDS_EACH,
+        0,
+    );
 }
 
-/// One thread makes a world whose handle everybody knows, and destroys it while the others call
-/// with that handle. At once it makes a world in the same place that nobody else knows of. A call
-/// that began with the first handle ends while the second world lives: it must find no world,
-/// and it must not be in the second one's way.
+/// In every round one thread makes a world whose handle everybody knows, and destroys it while the
+/// others call with that handle. At once it makes worlds in the same place that nobody else knows
+/// of, and the others go on calling. A call that began with the first handle ends while a second
+/// world lives: it must find no world, and it must not be in the second one's way.
+///
+/// The callers stop after `CALLS_BEFORE` calls until the world is dead, so the destroying thread
+/// gets its turn on any machine. After that each has `CALLS_AFTER` calls to make.
 fn a_dead_handle_beside_a_living_world() {
     let seen = Seen::default();
     let known = AtomicU64::new(0);
+    let dead = AtomicBool::new(false);
+    let line = Barrier::new(THREADS);
     on_all_threads(|thread| {
-        if thread > 0 {
-            for _ in 0..100 {
-                match step(known.load(Ordering::Relaxed)).0 {
-                    OK | BUSY => {}
-                    INVALID_HANDLE => count(&seen.dead),
-                    _ => count(&seen.other),
+        for _ in 0..ROUNDS {
+            if thread > 0 {
+                line.wait();
+                let world = known.load(Ordering::Relaxed);
+                for _ in 0..CALLS_BEFORE {
+                    if dead.load(Ordering::Acquire) {
+                        break;
+                    }
+                    match step(world).0 {
+                        OK | BUSY | INVALID_HANDLE => {}
+                        _ => count(&seen.other),
+                    }
+                }
+                while !dead.load(Ordering::Acquire) {
+                    std::thread::yield_now();
                 }
+                for _ in 0..CALLS_AFTER {
+                    match step(world).0 {
+                        INVALID_HANDLE => count(&seen.dead),
+                        _ => count(&seen.other),
+                    }
+                }
+                line.wait();
+                continue;
             }
-            return;
-        }
-        let Ok(world) = try_world(&small()) else {
-            return count(&seen.other);
-        };
-        known.store(world, Ordering::Relaxed);
-        // Until somebody else has begun to use it, but not for ever.
-        for _ in 0..200 {
-            std::hint::spin_loop();
+            match try_world(&small()) {
+                Ok(world) => known.store(world, Ordering::Relaxed),
+                Err(_) => count(&seen.other),
+            }
+            dead.store(false, Ordering::Release);
+            line.wait();
+            // Until somebody else has begun to use it, perhaps.
+            for _ in 0..200 {
+                std::hint::spin_loop();
+            }
+            // `Busy` is right here: the others do use this world.
+            end(known.load(Ordering::Relaxed), || {}, || count(&seen.other));
+            dead.store(true, Ordering::Release);
+            (0..WORLDS_AFTER).for_each(|_| own_world(&seen));
+            line.wait();
         }
-        // `Busy` is right here: the others do use this world.
-        end(world, || {}, || count(&seen.other));
-        own_world(&seen);
     });
-    assert!(
-        seen.dead.load(Ordering::Relaxed) > 1_000,
-        "N-oracle: too few calls with a dead handle: {seen:?}"
+    check(
+        &seen,
+        "a dead handle beside a living world",
+        ROUNDS * WORLDS_AFTER,
+        ROUNDS * (THREADS as u64 - 1) * CALLS_AFTER,
     );
-    check(&seen, "a dead handle beside a living world");
 }
 
-// Catches: a search for a free place that takes the busy flag of a place in which another thread
-// has just opened a world, so that the owner of that world is told `Busy` by its own first step
-// (finding M1 of the gate review: about one false `Busy` for 40 worlds); a call with the handle of
-// a destroyed world that does the same to the next world in its place; a place that two makers
-// get.
-// Negative checks (N-oracle): thousands of worlds are made in each part, and in the second part
-// thousands of calls have a dead handle. N-mutation, in the fix run: the registry of the build run
-// (commit 6bf0daa) fails. Today's with the search's half of that fault put back fails too (5 runs
-// of 5). With only the dead handle's half put back it failed in 2 runs of 5: that fault needs two
-// threads within a few nanoseconds of each other, so a pass is weak evidence against it alone.
+// Catches: what `at_05_02_every_order_of_calls` catches, if it is in the C interface and not in the
+// registry, and if the threads happen to meet. On one processor they hardly ever do.
+// Negative checks (N-oracle): the numbers of worlds and of calls with a dead handle are those that
+// are written here; neither the clock nor the machine can make them smaller.
+// N-mutation (as above, 5 runs of each in debug and in release): the first half of M1 put back
+// failed in every run on 2, 3 and 12 processors and in none on 1; the second half in 2 runs of 10 on
+// 12 and in none on 1, 2 and 3. The library as it is failed in 0 of 40. So this test alone is no
+// proof, and the one above is.
 // It runs in a child, because the worlds belong to the process and other tests of this file would
 // share the 64 places.
 #[test]
diff --git a/acceptance/tests/p06_alloc.rs b/acceptance/tests/p06_alloc.rs
new file mode 100644
index 0000000..44d42ba
--- /dev/null
+++ b/acceptance/tests/p06_alloc.rs
@@ -0,0 +1,71 @@
+//! Gate item E6 in Phase 6: "No heap allocation inside `World::step()` after warm-up"
+//! (`docs/ROADMAP.md`, "Every gate"). The step does not call the narrow-phase before Phase 8
+//! (`docs/phases/phase-06/PLAN.md`), so its functions are watched here, one call at a time.
+//!
+//! A test binary of its own with one test in it: `support/p04_counting.rs` replaces the global
+//! allocator.
+
+#[path = "support/p04_counting.rs"]
+mod counting;
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p06.rs"]
+mod p06;
+
+use counting::{NOTHING, watch};
+use p03::num::{scale, v3_to_f32};
+use p03::rng::{Rng, seeds};
+use p06::engine::Pair;
+use p06::shapes::{CASES, kind_pairs, pair};
+use phys_collision::{LimitHits, SPECULATIVE_MARGIN};
+
+/// Pairs of one kind pair and one case, for each seed.
+const EACH: usize = 6;
+
+// Catches: a clipped polygon, a list of directions or a simplex in a `Vec`; a panic that is caught
+// and turned into an answer; a buffer that is taken with the first call and kept.
+// Negative checks (N-oracle): the counter counts (`check_the_counter`); building the hulls of a pair
+// is counted; and the pairs do have contacts, up to four points, and casts that hit.
+#[test]
+fn e6_the_narrow_phase_allocates_nothing() {
+    counting::check_the_counter();
+    let (mut points, mut hits_of_casts, mut built) = ([0u32; 5], 0, 0);
+    for seed in seeds() {
+        for (k, kinds) in kind_pairs().into_iter().enumerate() {
+            let mut rng = Rng::new(seed, 0x0606_0600 + k as u64);
+            for case in CASES {
+                for index in 0..EACH {
+                    let (a, b) = pair(&mut rng, kinds, case, index);
+                    let motion = v3_to_f32(scale(rng.unit_vec(), rng.range(0.01, 10.0)));
+                    let (engine, counts) = watch(|| Pair::new(&a, &b));
+                    built += counts[0];
+                    let mut hits = LimitHits::default();
+                    let ((contact, cast), counts) = watch(|| {
+                        std::hint::black_box(engine.distance(&mut hits));
+                        std::hint::black_box(engine.penetration(&mut hits));
+                        (
+                            engine.contact(SPECULATIVE_MARGIN, &mut hits),
+                            engine.cast(motion, &mut hits),
+                        )
+                    });
+                    assert_eq!(
+                        counts, NOTHING,
+                        "seed {seed:#x}, {kinds:?}, {case:?}, pair {index}: [allocations, frees, \
+                         reallocations]"
+                    );
+                    points[contact.count as usize] += 1;
+                    hits_of_casts += usize::from(cast.status == phys_collision::CastStatus::Hit);
+                }
+            }
+        }
+    }
+    println!("E6: contacts by their number of points {points:?}, casts that hit {hits_of_casts}");
+    assert!(
+        built > 0,
+        "N-oracle: building hulls is not counted as allocating"
+    );
+    assert!(
+        points.iter().all(|n| *n > 0) && hits_of_casts > 0,
+        "N-oracle: contacts by their number of points: {points:?}, casts that hit: {hits_of_casts}"
+    );
+}
diff --git a/acceptance/tests/p06_casts.rs b/acceptance/tests/p06_casts.rs
new file mode 100644
index 0000000..e1089ee
--- /dev/null
+++ b/acceptance/tests/p06_casts.rs
@@ -0,0 +1,803 @@
+//! AT-06-05 (gate item G6.5; `docs/spec/ACCEPTANCE.md`, Phase 6): shape casts and closest points,
+//! for every pair of shapes and both orders of the two, against the distance oracle; a cast that
+//! goes nowhere; and a capsule with no cylinder part, which is a sphere.
+//!
+//! The functions are called directly; nothing is stepped.
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p06.rs"]
+mod p06;
+
+use p03::num::*;
+use p03::rng::{Rng, SEEDS, seeds};
+use p06::distance::{Touch, core_distance, first_touch, gap};
+use p06::engine::{Pair, v3};
+use p06::on_all_processors;
+use p06::shapes::*;
+use phys_collision::{CastStatus, DistanceStatus, LimitHits};
+
+/// AT-06-05: "1e4 random casts and closest-point queries per pair". Together for the fixed seeds.
+const EACH: usize = 10_000;
+/// One piece of work.
+const BLOCK: usize = 100;
+/// AT-06-05: "first touch within 1e-3 of the cast length". The casts are made so that this can be
+/// told; what an answer is held to is the much narrower [`EARLY`].
+const TOUCH: f64 = 1.0e-3;
+/// `docs/spec/MATH.md` 14: a hit is said at most this part of the motion before the first touch, 1 mm
+/// for a cast of 100 m, and never after it. The user's decision (`docs/DECISIONS.md` D-058, F1).
+const EARLY: f64 = 1.0e-5;
+/// The time comes as an `f32`, rounded down: one step of it at 1.
+const STEP: f64 = 1.0 / 8_388_608.0;
+/// What `f64` may be wrong by in the gap of a pair, as a share of its lengths: six digits more than
+/// it has to lose. A gap this small is a touch.
+const ROUNDING: f64 = 1.0e-10;
+/// AT-06-05: "closest points within 1e-4 relative + 2e-5 m".
+const SHARE: f64 = 1.0e-4;
+const LENGTH: f64 = 2.0e-5;
+/// A cast that misses by less than the engine's target gap is counted and not judged. The gap may
+/// be no larger than what AT-06-01 allows a distance to be wrong by; a larger one could not keep
+/// `TOUCH` for the shortest casts either.
+const NEAR: f64 = 2.0e-5;
+
+fn any_shape(rng: &mut Rng, kind: Kind, index: usize) -> Shape {
+    let form = [Form::Plain, Form::Needle, Form::Plate][index % 3];
+    let size = rng.log_range(SMALLEST, LARGEST);
+    shape_of(rng, kind, size, form)
+}
+
+/// The point of a shape that is farthest along `n`.
+fn farthest(p: &Placed, n: V3) -> V3 {
+    let corners = match p.shape.poly() {
+        Some(poly) => poly.corners.iter().map(|c| p.to_world(*c)).collect(),
+        None => p.core(),
+    };
+    let best = corners
+        .iter()
+        .max_by(|x, y| dot(**x, n).total_cmp(&dot(**y, n)));
+    add(*best.expect("a shape has points"), scale(n, p.radius()))
+}
+
+/// Where the shapes shall meet: the direction from `a` to `b`, and the point of each.
+fn meeting(rng: &mut Rng, a: &Placed, b: &Placed, choice: usize) -> (V3, V3, V3) {
+    let any = |rng: &mut Rng, count: usize| rng.int(0, count as i64 - 1) as usize;
+    // Somewhere on a face of the one, with the farthest point of the other.
+    let on_a_face = |rng: &mut Rng, own: &Placed, other: &Placed| {
+        let poly = own.shape.poly()?;
+        let face = &poly.faces[any(rng, poly.faces.len())];
+        let (mut sum, mut point) = (0.0, [0.0; 3]);
+        for corner in &face.corners {
+            let share = rng.range(0.01, 1.0);
+            sum += share;
+            point = add(point, scale(poly.corners[*corner], share));
+        }
+        let n = mat_vec(own.rot, face.normal);
+        let there = farthest(other, scale(n, -1.0));
+        Some((n, own.to_world(scale(point, 1.0 / sum)), there))
+    };
+    if choice % 3 == 1
+        && let Some((n, on_a, on_b)) = on_a_face(rng, a, b)
+    {
+        return (n, on_a, on_b);
+    }
+    if choice % 3 == 2
+        && let Some((n, on_b, on_a)) = on_a_face(rng, b, a)
+    {
+        return (scale(n, -1.0), on_a, on_b);
+    }
+    // An edge of the one across an edge of the other, where both are outermost.
+    if let (Some(pa), Some(pb)) = (a.shape.poly(), b.shape.poly()) {
+        for _ in 0..200 {
+            let end = |p: &Placed, poly: &Poly, edge: [usize; 2]| {
+                edge.map(|k| p.to_world(poly.corners[k]))
+            };
+            let ea = end(a, pa, pa.edges[any(rng, pa.edges.len())]);
+            let eb = end(b, pb, pb.edges[any(rng, pb.edges.len())]);
+            let across = cross(sub(ea[1], ea[0]), sub(eb[1], eb[0]));
+            if norm(across) < 1e-3 * norm(sub(ea[1], ea[0])) * norm(sub(eb[1], eb[0])) {
+                continue;
+            }
+            let n = scale(unit(across), [1.0, -1.0][any(rng, 2)]);
+            let outermost = |p: &Placed, e: V3, n: V3| dot(sub(farthest(p, n), e), n) < 1e-9;
+            if outermost(a, ea[0], n) && outermost(b, eb[0], scale(n, -1.0)) {
+                let mut on = |e: [V3; 2]| lerp(e[0], e[1], rng.range(0.01, 0.99));
+                return (n, on(ea), on(eb));
+            }
+        }
+    }
+    let n = rng.unit_vec();
+    (n, farthest(a, n), farthest(b, scale(n, -1.0)))
+}
+
+fn lerp(a: V3, b: V3, t: f64) -> V3 {
+    add(a, scale(sub(b, a), t))
+}
+
+/// Two shapes and a motion of the first.
+struct Throw {
+    a: Placed,
+    b: Placed,
+    motion: V3,
+}
+
+/// Builds a cast from its touch: a direction `n` in which the shapes shall meet, a point of each
+/// that is farthest that way, and the time at which these two points come together. As the motion
+/// goes towards `n`, a plane parts the shapes until then.
+fn throw(rng: &mut Rng, kinds: (Kind, Kind), index: usize) -> Throw {
+    let place = scale(rng.unit_vec(), rng.range(0.0, 10.0));
+    let a = Placed::new(any_shape(rng, kinds.0, index), place, rng.quat());
+    let b = Placed::new(any_shape(rng, kinds.1, index / 3), [0.0; 3], rng.quat());
+    let length = rng.log_range(0.01, 100.0);
+    let (n, on_a, on_b) = meeting(rng, &a, &b, index / 8);
+    // A rotation in `f32` places the surface of a shape to about one `f32` step of its size. The
+    // way in is not so flat that this alone moves the touch by more than `TOUCH`: for the largest
+    // shapes and the shortest casts, one in ten. Those that graze come below, on purpose.
+    let flattest = ulp32(a.ball().1 + b.ball().1) / (TOUCH * length);
+    let mut way = rng.unit_vec();
+    while dot(way, n).abs() < flattest {
+        way = rng.unit_vec();
+    }
+    if dot(way, n) < 0.0 {
+        way = scale(way, -1.0);
+    }
+    let (time, beside) = match index % 8 {
+        // The motion ends before the touch.
+        5 => (rng.range(1.0, 1.5), 0.0),
+        // Past each other, or just not: least distance, or greatest depth, `beside`.
+        6 => {
+            way = unit(cross(n, way));
+            let size = a.ball().1.min(b.ball().1);
+            // Down to just above `NEAR`, and a few below it, which are counted and not judged.
+            let least = if index % 64 == 6 { 1e-7 } else { 1.5 * NEAR };
+            let beside = [1.0, -1.0][index / 8 % 2] * rng.log_range(least, 0.5 * size);
+            (rng.range(0.0, 1.0), beside)
+        }
+        // They overlap at the start, or move away from each other.
+        7 => (-rng.log_range(1e-3, 0.5), 0.0),
+        _ => (rng.range(0.0, 1.0), 0.0),
+    };
+    let motion = v3_of(v3_to_f32(scale(way, length)));
+    let meet = add(add(on_a, scale(motion, time)), scale(n, beside));
+    let to = sub(meet, on_b);
+    let b = Placed::new(b.shape.clone(), to, q4_of(b.rot32));
+    Throw { a, b, motion }
+}
+
+impl Throw {
+    fn at(&self, t: f64) -> Placed {
+        let mut a = self.a.clone();
+        a.pos = add(a.pos, scale(self.motion, t));
+        a
+    }
+
+    /// Two gaps are the same if they differ by no more than this: the rounding of `f64`, and where
+    /// a hull is in the pair what `f32` did to its corners. A face with more than three of them is
+    /// then no longer flat; the oracle has a plane there, and the engine may have triangles.
+    fn rounding(&self) -> f64 {
+        let ((p, r), (q, s)) = (self.a.ball(), self.b.ball());
+        let mut sum = ROUNDING * (r + s + norm(sub(p, q)) + norm(self.motion));
+        for shape in [&self.a.shape, &self.b.shape] {
+            if shape.kind == Kind::Hull {
+                let corners = shape.points.iter().map(|p| max_abs(v3_of(*p)));
+                sum += 4.0 * ulp32(corners.fold(0.0, f64::max));
+            }
+        }
+        sum
+    }
+
+    /// Whether the first touch is not before `t`, and at most [`EARLY`] after it.
+    ///
+    /// The distance is convex in the time. So if the shapes are apart just before `t` and touch
+    /// [`EARLY`] after it, the first touch lies between the two; that costs two distances. A shape
+    /// can also pass through a corner of the other in less time than that: then the oracle's search
+    /// for the first touch looks at this one part of the motion.
+    fn on_time(&self, t: f64) -> bool {
+        let touch = |t: f64| gap(&self.at(t), &self.b).distance == 0.0;
+        let (rounding, end) = (self.rounding(), (t + EARLY + STEP).min(1.0));
+        let before = t - STEP;
+        if before > 0.0 && touch(before) {
+            // Late. That is right only if the shapes are not deeper in each other than `rounding`
+            // at any time from the first touch on.
+            let (mut free, mut met) = (0.0, before);
+            while met - free > 0.1 * STEP {
+                let middle = 0.5 * (free + met);
+                if touch(middle) {
+                    met = middle;
+                } else {
+                    free = middle;
+                }
+            }
+            return (0..=8).all(|k| {
+                let at = self.at(met + (before - met) * f64::from(k) / 8.0);
+                p06::overlap::overlap(&at, &self.b).is_none_or(|o| o.depth <= rounding)
+            });
+        }
+        if gap(&self.at(end), &self.b).distance <= rounding {
+            return true;
+        }
+        let part = scale(self.motion, end - t);
+        match first_touch(&self.at(t), part, &self.b, rounding) {
+            Touch::At(_) => true,
+            Touch::Never(least) => least <= rounding,
+        }
+    }
+
+    /// How long after `t` the first touch is, as a part of the motion. `None` if the shapes do not
+    /// touch at the end of the time that the rule allows.
+    fn early_by(&self, t: f64) -> Option<f64> {
+        let touch = |after: f64| gap(&self.at(t + after), &self.b).distance == 0.0;
+        let (mut free, mut met) = (0.0, EARLY + STEP);
+        if !touch(met) {
+            return None;
+        }
+        while met - free > 0.1 * STEP {
+            let middle = 0.5 * (free + met);
+            if touch(middle) {
+                met = middle;
+            } else {
+                free = middle;
+            }
+        }
+        Some(met)
+    }
+
+    /// The pass rule. `said` is the time of the first touch, or `None` for a miss. Gives `false`
+    /// where a miss is too near to judge.
+    ///
+    /// Where [`Throw::on_time`] does not settle it, the oracle's own search decides
+    /// (`docs/spec/ACCEPTANCE.md` section 1: "the least distance along the cast, then the first
+    /// time the distance is 0").
+    fn judge(&self, said: Option<f64>) -> Result<bool, String> {
+        if said.is_some_and(|t| self.on_time(t)) {
+            return Ok(true);
+        }
+        // A graze that is said to be a hit must at least be said at a time when the gap is small.
+        let near_then = said.is_none_or(|t| gap(&self.at(t), &self.b).distance <= NEAR);
+        match (first_touch(&self.a, self.motion, &self.b, NEAR), said) {
+            (Touch::Never(least), _) if least <= NEAR && near_then => Ok(false),
+            (Touch::Never(_), None) => Ok(true),
+            // The end of a motion that only just reaches the other shape, or a graze that goes in
+            // by no more than `NEAR`.
+            (Touch::At(want), _) if near_then && self.only_just(want) => Ok(false),
+            (want, said) => Err(format!("the oracle says {want:?}, the answer is {said:?}")),
+        }
+    }
+
+    /// Whether the motion takes the shapes into each other by less than `NEAR`.
+    fn only_just(&self, first: f64) -> bool {
+        // The depth is convex in no simple way, so ask at some places between the first touch and
+        // the end; the deepest of a graze is where the shapes are opposite each other.
+        (0..=64).all(|k| {
+            let t = first + (1.0 - first) * f64::from(k) / 64.0;
+            p06::overlap::overlap(&self.at(t), &self.b).is_none_or(|o| o.depth <= NEAR)
+        })
+    }
+
+    /// N-oracle: a cast that looks at 20 fixed times.
+    fn in_fixed_steps(&self) -> Option<f64> {
+        (0..=20)
+            .map(|k| f64::from(k) / 20.0)
+            .find(|t| gap(&self.at(*t), &self.b).distance == 0.0)
+    }
+}
+
+#[derive(Clone, Copy, Debug, Default)]
+struct Tally {
+    hits: usize,
+    misses: usize,
+    too_near: usize,
+    model_asked: usize,
+    model_refused: usize,
+    model_jumped_over: usize,
+    /// The hits of the pairs whose kinds come in the other order.
+    hits_turned: usize,
+    /// The most that a hit was said before the first touch, of every tenth cast: as a part of the
+    /// motion, and in metres.
+    early: f64,
+    early_metres: f64,
+    /// The same hits, said a little too late and too early.
+    shifted: usize,
+    shifted_refused: usize,
+}
+
+/// The kinds of a block: every second one takes the two in the other order, so that the moving
+/// shape, and the first of two shapes, is also the later of the two kinds. A function that has one
+/// piece of code for (box, sphere) and another for (sphere, box) can be wrong in one of them.
+fn in_order(kinds: usize, block: usize) -> (Kind, Kind) {
+    let (one, other) = kind_pairs()[kinds];
+    if block.is_multiple_of(2) {
+        (one, other)
+    } else {
+        (other, one)
+    }
+}
+
+fn jobs() -> Vec<(u64, usize, usize)> {
+    let blocks = EACH.div_ceil(SEEDS.len() * BLOCK);
+    assert!(blocks.is_multiple_of(2), "half of the blocks are turned");
+    let mut all = Vec::new();
+    for seed in seeds() {
+        for kinds in 0..kind_pairs().len() {
+            all.extend((0..blocks).map(|block| (seed, kinds, block)));
+        }
+    }
+    all
+}
+
+// AT-06-05 (G6.5), casts.
+// Catches: a cast that steps in fixed increments and jumps over thin shapes; one that sweeps a
+// box or a ball around the shape; one that stops more than a hundred-thousandth of its way early,
+// or late; a miss that is reported because a search gave up; one order of two kinds that is wrong
+// where the other is right.
+// Negative check: N-oracle: a cast with 20 fixed steps goes through the same rule and must be
+// refused, for every pair of kinds, and must have jumped over some shapes. So must the right
+// answers, said a little later or earlier than the rule allows.
+#[test]
+fn at_06_05_casts() {
+    assert_eq!(
+        phys_collision::CAST_LEFT,
+        EARLY,
+        "the engine's number is not the one of MATH.md 14"
+    );
+    let jobs = jobs();
+    let all = on_all_processors(jobs.len(), |k| {
+        let (seed, number, block) = jobs[k];
+        let mut rng = Rng::new(seed, 0x0605 << 32 | (number << 16 | block) as u64);
+        let kinds = in_order(number, block);
+        let mut tally = Tally::default();
+        for index in 0..BLOCK {
+            let throw = throw(&mut rng, kinds, index);
+            let at = || {
+                let Throw { a, b, motion } = &throw;
+                format!(
+                    "seed {seed:#x}, {kinds:?}, block {block}, cast {index}: {motion:?}\n{a:?}\n{b:?}"
+                )
+            };
+            let mut hits = LimitHits::default();
+            let cast = Pair::new(&throw.a, &throw.b).cast(v3_to_f32(throw.motion), &mut hits);
+            let said = match cast.status {
+                CastStatus::Hit => Some(f64::from(cast.fraction)),
+                CastStatus::Miss => None,
+                CastStatus::IterationLimit => panic!("a limit was reached: {cast:?}, {}", at()),
+            };
+            match throw.judge(said) {
+                Err(wrong) => panic!("{wrong}: {cast:?}, {}", at()),
+                Ok(false) => tally.too_near += 1,
+                Ok(true) if said.is_some() => tally.hits += 1,
+                Ok(true) => tally.misses += 1,
+            }
+            // The normal points from the moving shape to the other, and a plane square to it
+            // parts them at the touch. Where they overlap from the start there is no touch.
+            if let Some(t) = said
+                && t > 0.0
+            {
+                let n = v3(cast.normal);
+                let along = overlap_along(&throw.at(t), &throw.b, n);
+                if !within((norm(n) - 1.0).abs(), 1e-6) || !within(along, LENGTH) {
+                    panic!(
+                        "the normal does not part the shapes: {along}, {cast:?}, {}",
+                        at()
+                    );
+                }
+            }
+            if let Some(t) = said
+                && index.is_multiple_of(10)
+                && t > 0.0
+                && throw.on_time(t)
+                && let Some(early) = throw.early_by(t)
+            {
+                tally.early = tally.early.max(early);
+                tally.early_metres = tally.early_metres.max(early * norm(throw.motion));
+                // N-oracle: the same hit, said a twentieth of what the rule allows too late or too
+                // early, and the time that the rounding is worth.
+                let first = t + early;
+                let closing = dot(throw.motion, v3(cast.normal));
+                let more = 0.05 * EARLY + 2.0 * STEP + 2.0 * throw.rounding() / closing;
+                for wrong in [first + more, first - EARLY - more] {
+                    if closing > 0.0 && wrong > 0.0 && wrong < 1.0 {
+                        tally.shifted += 1;
+                        tally.shifted_refused += usize::from(!throw.on_time(wrong));
+                    }
+                }
+            }
+            if index.is_multiple_of(10) {
+                let model = throw.in_fixed_steps();
+                tally.model_asked += 1;
+                if throw.judge(model).is_err() {
+                    tally.model_refused += 1;
+                    tally.model_jumped_over += usize::from(model.is_none());
+                }
+            }
+        }
+        if !block.is_multiple_of(2) {
+            tally.hits_turned = tally.hits;
+        }
+        (kind_pairs()[number], tally)
+    });
+    for kinds in kind_pairs() {
+        let mut sum = Tally::default();
+        for (_, t) in all.iter().filter(|(k, _)| *k == kinds) {
+            sum.hits_turned += t.hits_turned;
+            sum.shifted += t.shifted;
+            sum.shifted_refused += t.shifted_refused;
+            sum.early = sum.early.max(t.early);
+            sum.early_metres = sum.early_metres.max(t.early_metres);
+            sum.hits += t.hits;
+            sum.misses += t.misses;
+            sum.too_near += t.too_near;
+            sum.model_asked += t.model_asked;
+            sum.model_refused += t.model_refused;
+            sum.model_jumped_over += t.model_jumped_over;
+        }
+        println!("AT-06-05, {kinds:?}: {sum:?}");
+        let count = sum.hits + sum.misses + sum.too_near;
+        assert_eq!(
+            count,
+            jobs.len() / kind_pairs().len() * BLOCK,
+            "casts are missing"
+        );
+        assert!(
+            sum.hits > count / 3 && sum.misses > count / 10,
+            "too few of one sort"
+        );
+        assert!(
+            sum.hits_turned > count / 6,
+            "too few hits with the kinds in the other order"
+        );
+        // Where a shape passes through a corner of the other in less time than that, the shifted hit
+        // can still be a right one.
+        assert!(
+            sum.shifted > count / 20 && sum.shifted_refused > sum.shifted * 99 / 100,
+            "{kinds:?}: N-oracle: hits that are said late or early pass: {sum:?}"
+        );
+        assert!(sum.too_near < count / 50, "too many casts are not judged");
+        assert!(
+            sum.model_refused > sum.model_asked / 4 && sum.model_jumped_over > 0,
+            "{kinds:?}: N-oracle: 20 fixed steps pass too often"
+        );
+    }
+}
+
+/// The normal of the touch, from the one shape to the other, if it is one direction: the oracle's
+/// overlap a millionth of a metre after `t`, or the line between the centres and axes of round
+/// shapes at the touch. `None` where a corner meets a corner, or a face is as good as the one beside it.
+fn one_normal(throw: &Throw, t: f64, n: V3) -> Option<V3> {
+    let (a, b) = (throw.at(t), &throw.b);
+    if (a.shape.poly().is_none() || b.shape.poly().is_none())
+        && let Some(core) = core_distance(&a, b)
+        && core.distance > 1.0e-4
+    {
+        // `t` is an `f32` that was rounded down, so it is some micrometres before the touch. Next to an
+        // axis 0.2 mm away that turns this line by a degree. The steps are small because a thin shape can
+        // be through the other one in less than `EARLY`.
+        let touch = |t: f64| gap(&throw.at(t), b).distance == 0.0;
+        let (mut free, mut met) = (t, t);
+        while met < t + EARLY + STEP && !touch(met) {
+            free = met;
+            met += 0.25 * STEP;
+        }
+        let core = if met > t && touch(met) {
+            for _ in 0..40 {
+                let middle = 0.5 * (free + met);
+                if touch(middle) {
+                    met = middle;
+                } else {
+                    free = middle;
+                }
+            }
+            core_distance(&throw.at(free), b)?
+        } else {
+            core
+        };
+        return core.unique.then(|| unit(sub(core.on_b, core.on_a)));
+    }
+    let closing = dot(throw.motion, n);
+    let later = if t > 0.0 && closing > 0.1 * norm(throw.motion) {
+        (gap(&a, b).distance + 1.0e-6) / closing
+    } else if t > 0.0 {
+        return None;
+    } else {
+        0.0
+    };
+    let o = p06::overlap::overlap(&throw.at(t + later), b)?;
+    (o.unique && o.steady > 1.0e-5).then_some(o.normals[0])
+}
+
+// AT-06-06, casts (the user's decision, `docs/DECISIONS.md` D-058, F4): every pair of AT-06-01, moved
+// into each other along a random way; and again with the other shape moving the other way.
+// Catches: a cast that has one piece of code for each order of two kinds, and is wrong in one of
+// them: no hit, a hit too early, a normal that is not turned round.
+// Negative check (N-oracle): a normal that is not turned back must be refused wherever normals are
+// compared, and a time that is a hundredth of the motion off wherever times are.
+#[test]
+fn at_06_06_a_cast_with_the_shapes_swapped() {
+    /// As in `p06_pairs.rs`: the same pairs, from the same numbers.
+    const PAIRS: usize = 30;
+    const NORMAL: f64 = 0.5 * std::f64::consts::PI / 180.0;
+    let mut jobs = Vec::new();
+    for seed in seeds() {
+        for number in 0..kind_pairs().len() {
+            jobs.extend((0..CASES.len()).map(|case| (seed, number, case)));
+        }
+    }
+    let found = on_all_processors(jobs.len(), |k| {
+        let (seed, number, case) = jobs[k];
+        let of = |test: u64| Rng::new(seed, test << 16 | (number as u64) << 8 | case as u64);
+        let (mut pairs, mut rng, kinds) = (of(0x0601), of(0x6606), kind_pairs()[number]);
+        // Hits, misses, those too near to compare, the normals compared, and the times compared to a
+        // hundredth of the motion or better.
+        let mut tally = [0usize; 5];
+        for index in 0..PAIRS {
+            let (a, b) = pair(&mut pairs, kinds, CASES[case], index);
+            let motion = scale(rng.unit_vec(), rng.log_range(0.01, 100.0));
+            let motion = v3_of(v3_to_f32(motion));
+            let back = scale(motion, -rng.range(0.0, 1.0));
+            let a = Placed::new(a.shape.clone(), add(a.pos, back), q4_of(a.rot32));
+            let throw = Throw { a, b, motion };
+            let turned = Throw {
+                a: throw.b.clone(),
+                b: throw.a.clone(),
+                motion: scale(motion, -1.0),
+            };
+            let one = |throw: &Throw| {
+                let mut hits = LimitHits::default();
+                let cast = Pair::new(&throw.a, &throw.b).cast(v3_to_f32(throw.motion), &mut hits);
+                assert!(
+                    cast.status != CastStatus::IterationLimit,
+                    "a limit was reached: {cast:?}"
+                );
+                let hit = cast.status == CastStatus::Hit;
+                (hit.then_some(f64::from(cast.fraction)), v3(cast.normal))
+            };
+            let ((t, n), (u, m)) = (one(&throw), one(&turned));
+            let bad = |what: &str| -> ! {
+                panic!(
+                    "seed {seed:#x}, {kinds:?}, {:?}, pair {index}: {what}: {t:?} {n:?}, swapped \
+                     {u:?} {m:?}\n{motion:?}\n{:?}\n{:?}",
+                    CASES[case], throw.a, throw.b
+                )
+            };
+            // Each is right by itself, or too near to say.
+            let judged = [throw.judge(t), turned.judge(u)];
+            let mut near = false;
+            for one in judged {
+                match one {
+                    Err(wrong) => bad(&wrong),
+                    Ok(told) => near |= !told,
+                }
+            }
+            if near {
+                tally[2] += 1;
+                continue;
+            }
+            let (Some(t), Some(u)) = (t, u) else {
+                if t.is_some() != u.is_some() {
+                    bad("one is a hit and one a miss");
+                }
+                tally[1] += 1;
+                continue;
+            };
+            tally[0] += 1;
+            // Both are at most `EARLY` before the one first touch.
+            let more = throw.rounding() / dot(motion, n).abs().max(1.0e-3 * norm(motion));
+            let far = EARLY + 2.0 * STEP + more;
+            if !within((t - u).abs(), far) {
+                bad("not the same part of the motion");
+            }
+            // N-oracle: a hundredth of the motion is refused, but where a large hull goes a
+            // centimetre and nearly beside the other shape.
+            tally[4] += usize::from(far < 0.01);
+            if let (Some(want), Some(also)) = (
+                one_normal(&throw, t, n),
+                one_normal(&throw, u, scale(m, -1.0)),
+            ) && p06::overlap::angle(want, also) < 0.1 * NORMAL
+            {
+                let opposite = |m: V3| p06::overlap::angle(n, m) <= NORMAL;
+                if !opposite(scale(m, -1.0)) || p06::overlap::angle(n, want) > NORMAL {
+                    bad(&format!(
+                        "not opposite normals, or not the oracle's {want:?}"
+                    ));
+                }
+                assert!(!opposite(m), "N-oracle: a normal that is not turned passes");
+                tally[3] += 1;
+            }
+        }
+        tally
+    });
+    for (number, kinds) in kind_pairs().into_iter().enumerate() {
+        let own = found.iter().zip(&jobs).filter(|(_, job)| job.1 == number);
+        let sum = own.fold([0; 5], |sum, (t, _)| [0, 1, 2, 3, 4].map(|k| sum[k] + t[k]));
+        println!("AT-06-06, casts, {kinds:?}: [hits, misses, too near, normals, times] {sum:?}");
+        let count = jobs.len() / kind_pairs().len() * PAIRS;
+        let [hits, misses, near, normals, times] = sum;
+        assert_eq!(hits + misses + near, count, "casts are missing");
+        assert!(
+            hits * 3 > count && misses * 20 > count && near * 10 < count,
+            "{kinds:?}: too few of one sort: {sum:?} of {count}"
+        );
+        assert!(
+            normals * 2 > hits && times * 20 > hits * 19,
+            "{kinds:?}: too few are compared: {sum:?} of {count}"
+        );
+    }
+}
+
+// AT-06-05 (G6.5), casts that go nowhere, and casts that begin where the shapes overlap
+// (`docs/spec/MATH.md` 14; the user's decision, `docs/DECISIONS.md` D-058, F8).
+// Catches: a motion of length zero that is a hit wherever the other shape is, or that is a division
+// by its length; a cast that begins inside the other shape and misses it, or hits it later.
+// Negative check: N-oracle: "always a hit" and "always a miss" go through the same rule, and it must
+// refuse each of them for every pair of kinds.
+#[test]
+fn at_06_05_a_cast_of_no_length() {
+    /// Pairs of one kind pair, one order and one case, for each seed.
+    const PAIRS: usize = 10;
+    let mut jobs = Vec::new();
+    for seed in seeds() {
+        for number in 0..kind_pairs().len() {
+            jobs.extend([0, 1].map(|order| (seed, number, order)));
+        }
+    }
+    let found = on_all_processors(jobs.len(), |k| {
+        let (seed, number, order) = jobs[k];
+        let mut rng = Rng::new(seed, 0x0605_0002 << 32 | (number << 16 | order) as u64);
+        let kinds = in_order(number, order);
+        // Pairs that overlap and pairs that are apart; those too near a touch are not judged.
+        let mut sorts = [0usize; 3];
+        for (case, index) in CASES.iter().flat_map(|c| (0..PAIRS).map(move |k| (*c, k))) {
+            let (a, b) = pair(&mut rng, kinds, case, index);
+            let engine = Pair::new(&a, &b);
+            let motion = scale(rng.unit_vec(), rng.log_range(0.01, 100.0));
+            let depth = p06::overlap::overlap(&a, &b).map(|o| o.depth);
+            let sort = match depth {
+                Some(depth) if depth > NEAR => 0,
+                None if gap(&a, &b).distance > NEAR => 1,
+                _ => 2,
+            };
+            sorts[sort] += 1;
+            // Zero with both signs, and a real motion.
+            for motion in [[0.0; 3], [-0.0, 0.0, -0.0], v3_to_f32(motion)] {
+                let mut hits = LimitHits::default();
+                let cast = engine.cast(motion, &mut hits);
+                let bad = |what: &str| -> ! {
+                    panic!(
+                        "seed {seed:#x}, {kinds:?}, {case:?}, pair {index}, motion {motion:?}: \
+                         {what}: {cast:?}\n{a:?}\n{b:?}"
+                    )
+                };
+                let still = motion.iter().all(|x| *x == 0.0);
+                if hits != LimitHits::default() {
+                    bad("a limit was reached");
+                }
+                match (sort, cast.status) {
+                    (0, CastStatus::Hit) if cast.fraction == 0.0 => {
+                        // One of the least ways out, as `penetration` gives it.
+                        let (depth, n) = (depth.unwrap_or(0.0), v3(cast.normal));
+                        let along = overlap_along(&a, &b, n);
+                        if !within((norm(n) - 1.0).abs(), 1e-6)
+                            || !within(along - depth, SHARE * depth + LENGTH)
+                        {
+                            bad("the normal is not the way out");
+                        }
+                    }
+                    (0, _) => bad("they overlap at the start, and it is not a hit at 0"),
+                    (1, CastStatus::Miss) => {}
+                    (1, _) if still => bad("they are apart, and nothing moves"),
+                    _ => {}
+                }
+            }
+        }
+        sorts
+    });
+    for (number, kinds) in kind_pairs().into_iter().enumerate() {
+        let own = found.iter().zip(&jobs).filter(|(_, job)| job.1 == number);
+        let sum = own.fold([0; 3], |sum, (sorts, _)| {
+            [0, 1, 2].map(|k| sum[k] + sorts[k])
+        });
+        println!("AT-06-05, no motion, {kinds:?}: [overlapping, apart, not judged] {sum:?}");
+        let count: usize = sum.iter().sum();
+        assert!(
+            sum[0] * 4 > count && sum[1] * 4 > count,
+            "N-oracle, {kinds:?}: \"always a hit\" or \"always a miss\" would pass: {sum:?}"
+        );
+    }
+}
+
+// AT-06-05 (G6.5), closest points.
+// Catches: the distance between bounding balls or boxes; points on the wrong shape, or in the
+// wrong frame; the closest corners in place of the closest points.
+// Negative check: N-oracle: the points of two balls around the shapes go through the same rule
+// and must be refused, except between two spheres, which are balls.
+#[test]
+fn at_06_05_closest_points() {
+    let jobs = jobs();
+    let all = on_all_processors(jobs.len(), |k| {
+        let (seed, number, block) = jobs[k];
+        let mut rng = Rng::new(seed, 0x0605_0001 << 32 | (number << 16 | block) as u64);
+        let kinds = in_order(number, block);
+        let (mut apart, mut compared, mut refused) = (0, 0, 0);
+        for index in 0..BLOCK {
+            let (a, b) = if index.is_multiple_of(2) {
+                pair(
+                    &mut rng,
+                    kinds,
+                    CASES[index / 2 % CASES.len()],
+                    index / 2 + block,
+                )
+            } else {
+                // Beside each other, from touching to 100 m.
+                let mut throw = throw(&mut rng, kinds, 0);
+                let away = scale(rng.unit_vec(), rng.log_range(1e-4, 100.0));
+                throw.b = Placed::new(throw.b.shape, add(throw.b.pos, away), q4_of(throw.b.rot32));
+                (throw.a, throw.b)
+            };
+            let want = gap(&a, &b);
+            let far = LENGTH + SHARE * want.distance;
+            // Where a gap within the tolerance is said to be a touch, there are no points.
+            let judge = |said: f64, points: Option<(V3, V3)>| {
+                if !within((said - want.distance).abs(), far) {
+                    return Err(format!("the distance is {said}"));
+                }
+                if let Some((on_a, on_b)) = points
+                    && want.unique
+                    && want.distance > 0.0
+                {
+                    let off = norm(sub(on_a, want.on_a)).max(norm(sub(on_b, want.on_b)));
+                    if !within(off, far) {
+                        return Err(format!(
+                            "the points are {on_a:?} and {on_b:?}, off by {off}"
+                        ));
+                    }
+                }
+                Ok(())
+            };
+            let mut hits = LimitHits::default();
+            let d = Pair::new(&a, &b).distance(&mut hits);
+            let points = (d.status != DistanceStatus::Overlapping)
+                .then(|| (a.to_world(v3(d.on_a)), b.to_world(v3(d.on_b))));
+            let at = format!("seed {seed:#x}, {kinds:?}, block {block}, pair {index}");
+            if d.status == DistanceStatus::IterationLimit || hits.distance > 0 {
+                panic!("{at}: a limit was reached: {d:?}\n{a:?}\n{b:?}");
+            }
+            if let Err(wrong) = judge(f64::from(d.distance), points) {
+                panic!("{at}: {wrong}, the oracle says {want:?}; {d:?}\n{a:?}\n{b:?}");
+            }
+            if want.distance > 0.0 {
+                apart += 1;
+                compared += usize::from(want.unique && points.is_some());
+                let ((x, r), (y, s)) = (a.ball(), b.ball());
+                let way = unit(sub(y, x));
+                let ball = norm(sub(y, x)) - r - s;
+                let ends = (add(x, scale(way, r)), sub(y, scale(way, s)));
+                refused += usize::from(judge(ball.max(0.0), Some(ends)).is_err());
+            }
+        }
+        (kind_pairs()[number], [apart, compared, refused])
+    });
+    for kinds in kind_pairs() {
+        let mut sum = [0; 3];
+        for (_, t) in all.iter().filter(|(k, _)| *k == kinds) {
+            for (sum, t) in sum.iter_mut().zip(t) {
+                *sum += t;
+            }
+        }
+        let count = jobs.len() / kind_pairs().len() * BLOCK;
+        let [apart, compared, refused] = sum;
+        println!(
+            "AT-06-05, {kinds:?}: {count} pairs, {apart} apart, points compared {compared}, balls refused {refused}"
+        );
+        assert!(apart > count / 2, "too few pairs are apart");
+        assert!(
+            compared > apart / 2,
+            "too few pairs have one closest pair of points"
+        );
+        if kinds != (Kind::Sphere, Kind::Sphere) {
+            assert!(
+                refused > apart * 9 / 10,
+                "{kinds:?}: N-oracle: two balls pass too often"
+            );
+        } else {
+            assert_eq!(refused, 0, "two spheres are two balls");
+        }
+    }
+}
diff --git a/acceptance/tests/p06_determinism.rs b/acceptance/tests/p06_determinism.rs
new file mode 100644
index 0000000..886edf4
--- /dev/null
+++ b/acceptance/tests/p06_determinism.rs
@@ -0,0 +1,275 @@
+//! Gate item E5 in Phase 6: "AT-03-09's CI hash comparison, with each phase's scenes added"
+//! (`docs/ROADMAP.md`, "Every gate"; `docs/spec/ACCEPTANCE.md` AT-03-09).
+//!
+//! Phase 6 adds functions and no state, so the hash of a world says nothing about them. What is
+//! hashed here is every bit of what they return for the same pairs of shapes. On one platform, in
+//! one build profile, the test:
+//! 1. asks everything twice and compares;
+//! 2. holds the depth to the oracle of AT-06-01, so that the hashes are of right answers;
+//! 3. writes the hashes as text lines to `target/tmp/p06-hashes-<os>-<arch>-<profile>.txt` and to
+//!    standard output, in the form of the files of Phases 3 to 5.
+//!
+//! What it cannot do alone: compare platforms. The CI job `hashes` does that once the user has
+//! applied `docs/phases/phase-06/P06-ci-hashes.patch`.
+//!
+//! Every number of a pair is drawn with `+`, `*`, `/` and `sqrt` only, which IEEE 754 rounds the
+//! same way everywhere, so a difference between two platforms is never the test's own. (The other
+//! tests of this phase draw with `sin` and `cos`.)
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p06.rs"]
+mod p06;
+
+use p03::num::*;
+use p03::rng::{Rng, seeds};
+use p06::engine::Pair;
+use p06::overlap::overlap;
+use p06::shapes::{KINDS, Kind, Placed, Shape};
+use phys_collision::{CastStatus, DistanceStatus, LimitHits, SPECULATIVE_MARGIN};
+use phys_math::Vec3;
+use std::io::Write;
+
+/// Pairs for each seed and each of the 16 ordered pairs of kinds.
+const PAIRS: usize = 60;
+const FUNCTIONS: [&str; 4] = [
+    "at-06-distance",
+    "at-06-penetration",
+    "at-06-contact",
+    "at-06-cast",
+];
+
+/// The numbers of one answer, one after the other.
+#[derive(Default)]
+struct Bits(Vec<u8>);
+
+impl Bits {
+    fn int(&mut self, x: u32) {
+        self.0.extend(x.to_le_bytes());
+    }
+
+    fn real(&mut self, x: f32) {
+        self.int(x.to_bits());
+    }
+
+    fn vector(&mut self, v: Vec3) {
+        for x in [v.x, v.y, v.z] {
+            self.real(x);
+        }
+    }
+}
+
+fn direction(rng: &mut Rng) -> V3 {
+    loop {
+        let v = [0; 3].map(|_: i32| rng.range(-1.0, 1.0));
+        let squared = dot(v, v);
+        if squared > 0.01 && squared <= 1.0 {
+            return scale(v, 1.0 / squared.sqrt());
+        }
+    }
+}
+
+fn rotation(rng: &mut Rng) -> Q4 {
+    loop {
+        let q = [0; 4].map(|_: i32| rng.range(-1.0, 1.0));
+        let squared: f64 = q.iter().map(|x| x * x).sum();
+        if squared > 0.01 && squared <= 1.0 {
+            return q.map(|x| x / squared.sqrt());
+        }
+    }
+}
+
+/// A shape, and how far along each axis it reaches.
+fn shape(rng: &mut Rng, kind: Kind) -> (Shape, V3) {
+    // 0.02 to 5 m, the small ones as often as the large ones, more or less.
+    let share = rng.range(0.0, 1.0);
+    let size = 0.02 + 4.98 * share * share * share;
+    let half = [0; 3].map(|_: i32| size * rng.range(0.1, 1.0));
+    match kind {
+        Kind::Sphere => (Shape::sphere(size), [size; 3]),
+        Kind::Box => (Shape::cuboid(half), half),
+        Kind::Capsule => {
+            let (long, thick) = (half[0], half[1]);
+            (Shape::capsule(long, thick), [thick, long + thick, thick])
+        }
+        Kind::Hull => {
+            let corners: Vec<V3> = (0..rng.int(6, 24))
+                .map(|_| {
+                    let d = direction(rng);
+                    [half[0] * d[0], half[1] * d[1], half[2] * d[2]]
+                })
+                .collect();
+            (Shape::hull(&corners), half)
+        }
+    }
+}
+
+/// Two shapes: apart, just touching or far into each other. One pair in four has its axes along
+/// the world's and lies exactly side by side: there many directions are equally good, and which
+/// one is taken must not depend on the last bit.
+fn pair(rng: &mut Rng, kinds: (Kind, Kind), index: usize) -> (Placed, Placed) {
+    let ((a, reach_a), (b, reach_b)) = (shape(rng, kinds.0), shape(rng, kinds.1));
+    let at = scale(direction(rng), rng.range(0.0, 100.0));
+    if index.is_multiple_of(4) {
+        let axis = rng.int(0, 2) as usize;
+        let mut off = [0.0; 3];
+        off[axis] = reach_a[axis] + reach_b[axis];
+        return (
+            Placed::new(a, [0.0; 3], IDENTITY_Q),
+            Placed::new(b, off, IDENTITY_Q),
+        );
+    }
+    let far = norm(reach_a) + norm(reach_b);
+    let off = scale(direction(rng), far * rng.range(0.0, 1.0));
+    (
+        Placed::new(a, at, rotation(rng)),
+        Placed::new(b, add(at, off), rotation(rng)),
+    )
+}
+
+/// What the four functions say about one pair.
+fn ask(a: &Placed, b: &Placed, motion: [f32; 3], hits: &mut LimitHits) -> [Bits; 4] {
+    let pair = Pair::new(a, b);
+    let mut all: [Bits; 4] = Default::default();
+    let [distance, penetration, contact, cast] = &mut all;
+
+    let d = pair.distance(hits);
+    distance.int(match d.status {
+        DistanceStatus::Separated => 0,
+        DistanceStatus::Overlapping => 1,
+        DistanceStatus::IterationLimit => 2,
+    });
+    distance.real(d.distance);
+    distance.vector(d.on_a);
+    distance.vector(d.on_b);
+    distance.int(d.iterations);
+
+    if let Some(p) = pair.penetration(hits) {
+        penetration.real(p.depth);
+        penetration.vector(p.normal);
+        penetration.int(u32::from(p.limit_hit));
+    }
+
+    let c = pair.contact(SPECULATIVE_MARGIN, hits);
+    contact.vector(c.normal);
+    contact.int(u32::from(c.limit_hit));
+    contact.int(c.count);
+    for p in &c.points[..c.count as usize] {
+        contact.vector(p.on_a);
+        contact.vector(p.on_b);
+        contact.real(p.separation);
+        contact.int(p.feature);
+    }
+
+    let t = pair.cast(motion, hits);
+    cast.int(match t.status {
+        CastStatus::Hit => 0,
+        CastStatus::Miss => 1,
+        CastStatus::IterationLimit => 2,
+    });
+    cast.real(t.fraction);
+    cast.vector(t.normal);
+    cast.int(t.iterations);
+    all
+}
+
+/// The bytes of everything the functions say about the pairs of one seed and one pair of kinds.
+/// With `nudge` every shape B is one `f32` further along: the N-oracle.
+fn run(seed: u64, kinds: usize, nudge: bool) -> [Vec<u8>; 4] {
+    let mut rng = Rng::new(seed, 0x0309_0600 + kinds as u64);
+    let kinds = (KINDS[kinds / 4], KINDS[kinds % 4]);
+    let mut hits = LimitHits::default();
+    let mut all: [Vec<u8>; 4] = Default::default();
+    let mut overlapping = 0;
+    for index in 0..PAIRS {
+        let (a, mut b) = pair(&mut rng, kinds, index);
+        let motion = v3_to_f32(scale(direction(&mut rng), rng.range(0.01, 10.0)));
+        if nudge {
+            b.pos32 = b.pos32.map(|x| f32::from_bits(x.to_bits() + 1));
+        }
+        let said = ask(&a, &b, motion, &mut hits);
+        if !nudge {
+            // The rule of AT-06-01 for the depth, "within 1e-4 relative + 2e-5 m", and 4 steps of
+            // `f32` at 100 m from the origin (AT-06-04).
+            let limit = |x: f64| 1.0e-4 * x + 2.0e-5 + 4.0 * ulp32(100.0);
+            let depth = overlap(&a, &b).map(|o| o.depth);
+            overlapping += usize::from(depth.is_some());
+            let got = said[1].0.first_chunk::<4>().map(|x| f32::from_le_bytes(*x));
+            let (depth, got) = (depth.unwrap_or(0.0), f64::from(got.unwrap_or(0.0)));
+            assert!(
+                within((depth - got).abs(), limit(depth)),
+                "seed {seed:#x}, {kinds:?}, pair {index}: a depth of {got}, the oracle says {depth}\n\
+                 {a:?}\n{b:?}"
+            );
+        }
+        for (all, one) in all.iter_mut().zip(said) {
+            all.extend(one.0);
+        }
+    }
+    assert!(
+        nudge || overlapping * 5 > PAIRS && overlapping * 5 < 5 * PAIRS,
+        "N-oracle: {overlapping} of {PAIRS} pairs of {kinds:?} overlap"
+    );
+    all[0].extend(hits.distance.to_le_bytes());
+    all[3].extend(hits.cast.to_le_bytes());
+    all
+}
+
+// Catches: an answer that depends on what was asked before, or on memory that was not written; with
+// the CI job, which reads this file: a multiplication and an addition fused into one, or a function
+// of the platform's library, anywhere in the narrow-phase; a choice between two equally good
+// directions or points that the last bit decides; and a difference between debug and release.
+// Negative check (N-oracle): shapes that are one `f32` further along change the hash of every
+// function, for every seed and every pair of kinds.
+#[test]
+fn at_03_09_same_hashes_run_against_run_on_the_pairs_of_phase_6() {
+    let mut text = String::from("p06-hashes format 1\n");
+    for seed in seeds() {
+        for kinds in 0..KINDS.len() * KINDS.len() {
+            let (first, again) = (run(seed, kinds, false), run(seed, kinds, false));
+            let nudged = run(seed, kinds, true);
+            for (k, function) in FUNCTIONS.iter().enumerate() {
+                assert!(
+                    first[k] == again[k],
+                    "{function}, seed {seed:#x}, pair of kinds {kinds}: two runs differ"
+                );
+                assert!(
+                    first[k] != nudged[k],
+                    "N-oracle, {function}, seed {seed:#x}, pair of kinds {kinds}: shapes one f32 \
+                     further along give the same answers"
+                );
+                text.push_str(&format!(
+                    "{function} seed={seed:#018x} case={kinds} pairs={PAIRS} all={:016x}\n",
+                    fnv1a(&first[k])
+                ));
+            }
+        }
+    }
+
+    let profile = if cfg!(debug_assertions) {
+        "debug"
+    } else {
+        "release"
+    };
+    let platform = format!(
+        "{}-{}-{profile}",
+        std::env::consts::OS,
+        std::env::consts::ARCH
+    );
+    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
+        .join(format!("p06-hashes-{platform}.txt"));
+    std::fs::write(&path, &text).unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
+
+    // Directly, because the harness captures `println!` of a passing test, and the CI log
+    // must show these lines.
+    let note = format!(
+        "p06-hashes platform={platform} lines={} file={}\np06-hashes not run by this job: \
+         wasm32 (no test runner in CI)\n",
+        text.lines().count(),
+        path.display()
+    );
+    let mut out = std::io::stdout().lock();
+    out.write_all(note.as_bytes())
+        .and_then(|()| out.write_all(text.as_bytes()))
+        .expect("standard output");
+}
diff --git a/acceptance/tests/p06_limits.rs b/acceptance/tests/p06_limits.rs
new file mode 100644
index 0000000..fd47980
--- /dev/null
+++ b/acceptance/tests/p06_limits.rs
@@ -0,0 +1,785 @@
+//! AT-06-03 (gate item G6.3; `docs/spec/ACCEPTANCE.md`, Phase 6): what the narrow-phase functions
+//! do with a million pairs, many of them made to be hard: they return within their limits, and
+//! what did not converge says so. And what they do with numbers that are no numbers: they refuse,
+//! by name, and count it.
+//!
+//! The functions are called directly; nothing is stepped.
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p06.rs"]
+mod p06;
+#[path = "support/p06_hard.rs"]
+mod p06_hard;
+
+use p03::num::*;
+use p03::rng::{Rng, seeds};
+use p06::distance::{gap, segments};
+use p06::engine::{Pair, Table, points, v3, vec3};
+use p06::shapes::*;
+use p06_hard::LONG_WAY;
+use phys_collision::{
+    CastStatus, DistanceStatus, Frame, GJK_MAX_ITER, Geometry, LimitHits, PairError, Posed,
+    SPECULATIVE_MARGIN, TOI_MAX_ITER,
+};
+use phys_math::{Quat, Vec3};
+use std::sync::Arc;
+use std::sync::atomic::{AtomicUsize, Ordering};
+use std::sync::mpsc::{RecvTimeoutError, channel};
+use std::time::Duration;
+
+/// AT-06-03: "1e6 random and adversarial pairs". Together for the fixed seeds.
+const PAIRS: usize = 1_000_000;
+/// One piece of work.
+const BLOCK: usize = 2_000;
+/// AT-06-03: "under a wall-clock guard". One block takes far less than a second, so this says "it
+/// hangs" and not "it is slow".
+const GUARD: Duration = Duration::from_secs(300);
+/// An answer that is not flagged is held to AT-06-01's tolerance, plus the rounding of its points
+/// to `f32`.
+const SHARE: f64 = 1.0e-4;
+const LENGTH: f64 = 2.0e-5;
+
+/// What a pair is made for.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+enum Hard {
+    /// Random shapes of AT-06-01, near each other.
+    Random,
+    /// Faces or edges side by side to the last bits, at a gap or an overlap of nearly nothing.
+    Aligned,
+    /// Sizes from a thousandth of a millimetre to a thousand kilometres, mixed.
+    Ratio,
+    /// Sizes below the smallest normal `f32`.
+    Subnormal,
+    /// Two hulls of 64 corners that lie on nearly flat caps, back to back.
+    Lenses,
+    /// Two hulls between which a search from corner to corner has a long way to go.
+    LongWay,
+    /// Up to a million times as long as wide.
+    Slivers,
+    /// The same place, often the same shape.
+    SamePlace,
+}
+
+const HARD: [Hard; 6] = [
+    Hard::Random,
+    Hard::Aligned,
+    Hard::Ratio,
+    Hard::Subnormal,
+    Hard::Slivers,
+    Hard::SamePlace,
+];
+
+/// Each kind has many thousands of pairs. Those of hulls with many corners take a hundred times
+/// as long as the others, so they are one in 40 each.
+fn kind_of(index: usize) -> Hard {
+    match index % 40 {
+        0 => Hard::Lenses,
+        1 => Hard::LongWay,
+        k => HARD[k % HARD.len()],
+    }
+}
+
+/// The shapes of a seed, made once: a hull takes longer to build than to test.
+struct Pool {
+    plain: Vec<Shape>,
+    lenses: Vec<Shape>,
+    long_way: Vec<[Shape; 2]>,
+    table: Table,
+}
+
+impl Pool {
+    fn new(seed: u64) -> Pool {
+        let mut rng = Rng::new(seed, 0x0603_0000);
+        let mut plain = Vec::new();
+        for k in 0..64 {
+            let form = [Form::Plain, Form::Needle, Form::Plate][k / 4 % 3];
+            let size = rng.log_range(SMALLEST, LARGEST);
+            plain.push(shape_of(&mut rng, KINDS[k % 4], size, form));
+        }
+        let lenses: Vec<Shape> = (0..6).map(|_| lens(&mut rng)).collect();
+        let long_way: Vec<[Shape; 2]> = LONG_WAY
+            .iter()
+            .map(|pair| pair.map(|corners| in_any_order(&mut rng, corners)))
+            .collect();
+        let hulls = plain.iter().chain(&lenses).chain(long_way.iter().flatten());
+        let table = Table::new(hulls);
+        Pool {
+            plain,
+            lenses,
+            long_way,
+            table,
+        }
+    }
+}
+
+/// The corners in another order, so that no search begins where another one did.
+fn in_any_order(rng: &mut Rng, corners: &[[f32; 3]]) -> Shape {
+    let mut corners: Vec<V3> = corners.iter().map(|p| v3_of(*p)).collect();
+    for k in (1..corners.len()).rev() {
+        corners.swap(k, rng.int(0, k as i64) as usize);
+    }
+    Shape::hull(&corners)
+}
+
+/// 64 corners on two nearly flat caps.
+fn lens(rng: &mut Rng) -> Shape {
+    let size = rng.log_range(0.1, 5.0);
+    let bulge = rng.log_range(1e-3, 0.3);
+    let rings = [(1usize, 0.0), (7, 0.35), (11, 0.65), (13, 1.0)];
+    let mut points = Vec::new();
+    for side in [-1.0, 1.0] {
+        for (count, r) in rings {
+            let start = rng.range(0.0, std::f64::consts::TAU);
+            for k in 0..count {
+                let angle = start + std::f64::consts::TAU * k as f64 / count as f64;
+                let y = side * (0.02 + bulge * (1.0 - r * r));
+                points.push(scale([r * angle.cos(), y, r * angle.sin()], size));
+            }
+        }
+    }
+    Shape::hull(
+        &points
+            .iter()
+            .map(|p| v3_of(v3_to_f32(*p)))
+            .collect::<Vec<V3>>(),
+    )
+}
+
+fn sized(rng: &mut Rng, kind: i64, size: f64, thin: f64) -> Shape {
+    match kind {
+        0 => Shape::sphere(size),
+        1 => Shape::capsule(size, size * thin),
+        _ => {
+            let mut h = [
+                size,
+                size * thin,
+                size * if rng.int(0, 1) == 0 { thin } else { 1.0 },
+            ];
+            h.rotate_left(rng.int(0, 2) as usize);
+            Shape::cuboid(h)
+        }
+    }
+}
+
+fn hard_pair(rng: &mut Rng, pool: &Pool, hard: Hard) -> (Placed, Placed) {
+    let any = |rng: &mut Rng, of: &[Shape]| of[rng.int(0, of.len() as i64 - 1) as usize].clone();
+    let (a, b) = match hard {
+        Hard::Ratio => {
+            let mut one = || {
+                let (kind, size) = (rng.int(0, 2), rng.log_range(1e-6, 1e6));
+                sized(rng, kind, size, 0.5)
+            };
+            (one(), one())
+        }
+        Hard::Subnormal => {
+            // Subnormal `f32` lie below 1.2e-38; the smallest is 1.4e-45.
+            let (kind, size) = (rng.int(0, 2), rng.log_range(1.5e-45, 1e-38));
+            let small = sized(rng, kind, size, 1.0);
+            let other = if rng.int(0, 1) == 0 {
+                any(rng, &pool.plain)
+            } else {
+                let (kind, size) = (rng.int(0, 2), rng.log_range(1.5e-45, 1e-38));
+                sized(rng, kind, size, 1.0)
+            };
+            if rng.int(0, 1) == 0 {
+                (small, other)
+            } else {
+                (other, small)
+            }
+        }
+        Hard::Lenses => (any(rng, &pool.lenses), any(rng, &pool.lenses)),
+        Hard::LongWay => {
+            let [a, b] = pool.long_way[rng.int(0, 3) as usize].clone();
+            if rng.int(0, 1) == 0 { (a, b) } else { (b, a) }
+        }
+        Hard::Slivers => {
+            let mut one = || {
+                let (kind, size) = (rng.int(1, 2), rng.log_range(0.1, 10.0));
+                let thin = rng.log_range(1e-6, 1e-2);
+                sized(rng, kind, size, thin)
+            };
+            (one(), one())
+        }
+        Hard::SamePlace if rng.int(0, 1) == 0 => {
+            let a = any(rng, &pool.plain);
+            (a.clone(), a)
+        }
+        _ => (any(rng, &pool.plain), any(rng, &pool.plain)),
+    };
+    let place = [
+        rng.range(-1.0, 1.0),
+        rng.range(-1.0, 1.0),
+        rng.range(-1.0, 1.0),
+    ];
+    let place = scale(place, [0.0, 1.0, 1_000.0][rng.int(0, 2) as usize]);
+    let a = Placed::new(a, place, rng.quat());
+    if hard == Hard::LongWay {
+        // The corners of the two are in one frame.
+        return (a.clone(), Placed::new(b, a.pos, q4_of(a.rot32)));
+    }
+    if hard == Hard::SamePlace {
+        let rot = if rng.int(0, 1) == 0 {
+            q4_of(a.rot32)
+        } else {
+            rng.quat()
+        };
+        return (a.clone(), Placed::new(b, a.pos, rot));
+    }
+    let (rot, away) = if hard == Hard::Aligned || hard == Hard::Lenses {
+        // A face of the one against a face of the other, or an edge along an edge.
+        let own = direction(rng, &a.shape, hard == Hard::Lenses);
+        let other = direction(rng, &b, hard == Hard::Lenses);
+        let target = scale(mat_vec(a.rot, own), -1.0);
+        let spin = qexp(scale(target, rng.range(0.0, std::f64::consts::TAU)));
+        (qmul(spin, onto(other, target)), scale(target, -1.0))
+    } else {
+        (rng.quat(), rng.unit_vec())
+    };
+    let b = Placed::new(b, a.pos, rot);
+    let (size_a, size_b) = (a.ball().1, b.ball().1);
+    let gap = match rng.int(0, 3) {
+        0 => rng.range(-1e-7, 1e-7),
+        1 => -rng.log_range(1e-6, 1.0) * size_a.min(size_b),
+        2 => rng.log_range(1e-6, 1.0) * size_a.max(size_b),
+        _ => rng.range(0.0, 0.03),
+    };
+    let side = scale(
+        cross(away, rng.unit_vec()),
+        rng.range(0.0, 1.0) * size_a.min(size_b),
+    );
+    let to = add(
+        b.pos,
+        add(scale(away, overlap_along(&a, &b, away) + gap), side),
+    );
+    (a, Placed::new(b.shape, to, rot))
+}
+
+fn direction(rng: &mut Rng, shape: &Shape, axis: bool) -> V3 {
+    match shape.poly() {
+        Some(poly) if !axis => poly.faces[rng.int(0, poly.faces.len() as i64 - 1) as usize].normal,
+        _ if rng.int(0, 1) == 0 => [0.0, 1.0, 0.0],
+        _ => [0.0, -1.0, 0.0],
+    }
+}
+
+/// What the calls of a block did.
+#[derive(Clone, Copy, Debug, Default)]
+struct Seen {
+    pairs: usize,
+    apart: usize,
+    by_the_oracle: usize,
+    distance_flags: u64,
+    cast_flags: u64,
+    tangent_flags: u64,
+    most_rounds: u32,
+    most_cast_rounds: u32,
+}
+
+/// Whether a point (world) is in a shape, to within `room`.
+fn holds(p: &Placed, x: V3, room: f64) -> bool {
+    match p.shape.poly() {
+        Some(poly) => {
+            let local = p.to_local(x);
+            poly.faces
+                .iter()
+                .all(|f| dot(f.normal, sub(local, poly.corners[f.corners[0]])) <= room)
+        }
+        None => {
+            let core = p.core();
+            let (near, _) = segments(core[0], core[core.len() - 1], x, x);
+            norm(sub(x, near)) <= p.radius() + room
+        }
+    }
+}
+
+/// A shape smaller than a millionth of a millimetre is a point to the oracle: in world
+/// coordinates its corners would all be the same number.
+fn as_a_point(p: &Placed) -> Placed {
+    if p.ball().1 > 1e-9 {
+        return p.clone();
+    }
+    Placed::new(Shape::sphere(0.0), p.pos, IDENTITY_Q)
+}
+
+/// Calls everything with one pair and checks what an answer says about itself.
+fn check(table: &Table, a: &Placed, b: &Placed, seen: &mut Seen, at: &str) {
+    let pair = table.pair(a, b);
+    let mut hits = LimitHits::default();
+    let d = pair.distance(&mut hits);
+    let flags = hits.distance;
+    let bad = |what: &str| -> ! { panic!("{at}: {what}\n{d:?}\n{a:?}\n{b:?}") };
+    if d.iterations > GJK_MAX_ITER {
+        bad("more rounds than the limit");
+    }
+    let flagged = d.status == DistanceStatus::IterationLimit;
+    if flagged && flags != 1 || !flagged && flags != 0 && d.status != DistanceStatus::Overlapping {
+        bad("the flag and the counter do not agree");
+    }
+    seen.pairs += 1;
+    seen.distance_flags += flags;
+    seen.most_rounds = seen.most_rounds.max(d.iterations);
+    let far = f64::from(d.distance);
+    if !(far >= 0.0 && far.is_finite()) {
+        bad("not a distance");
+    }
+    // The points are rounded to `f32` in the frames of their shapes.
+    let size =
+        a.ball().1 + b.ball().1 + norm(sub(a.pos, a.ball().0)) + norm(sub(b.pos, b.ball().0));
+    let room = SHARE * far + LENGTH + 4.0 * ulp32(size);
+    if d.status != DistanceStatus::Overlapping {
+        // The two points are in the shapes, so the true distance is no more than theirs.
+        let (p, q) = (a.to_world(v3(d.on_a)), b.to_world(v3(d.on_b)));
+        let way = sub(q, p);
+        if !(holds(a, p, room) && holds(b, q, room) && within((norm(way) - far).abs(), room)) {
+            bad("the points are not on the shapes, or not that far apart");
+        }
+        // The plane between them parts the shapes by as much, so it is no less. The rounding of
+        // the points turns the plane a little, and at the far end of a shape that is a length.
+        let turned = 4.0 * ulp32(size) / far;
+        if !flagged && turned < 1e-3 {
+            let along = -overlap_along(a, b, scale(way, 1.0 / norm(way)));
+            if !within(far - along, 2.0 * room + turned * size) {
+                bad("not the least distance, and no flag");
+            }
+        }
+        seen.apart += 1;
+    }
+
+    // Where the gap is too small for that, and for "overlapping", the oracle itself. It is too slow
+    // for every pair.
+    if seen.pairs.is_multiple_of(16) && !flagged {
+        let want = gap(&as_a_point(a), &as_a_point(b)).distance;
+        if !within((far - want).abs(), SHARE * want + room) {
+            panic!("{at}: the distance is {far}, not {want}, and there is no flag\n{a:?}\n{b:?}");
+        }
+        seen.by_the_oracle += 1;
+    }
+
+    let before = hits;
+    let depth = pair.penetration(&mut hits);
+    if let Some(p) = depth {
+        let n = v3(p.normal);
+        let along = overlap_along(a, b, n);
+        let deep = f64::from(p.depth);
+        if !within((norm(n) - 1.0).abs(), 1e-6)
+            || !within(-deep, 0.0)
+            || !within(
+                (along - deep).abs(),
+                SHARE * deep + LENGTH + 4.0 * ulp32(size),
+            )
+        {
+            panic!("{at}: the depth is not what a move along the normal needs: {p:?}, {along}");
+        }
+        if p.limit_hit != (hits.distance > before.distance) {
+            panic!("{at}: the flag and the counter do not agree: {p:?}");
+        }
+        // Not both apart and overlapping.
+        if far > 2.0 * room && !flagged {
+            bad("a depth for shapes that are apart");
+        }
+    } else if d.status == DistanceStatus::Overlapping && hits == before {
+        // Neither apart nor overlapping: only at a touch, where a direction has no overlap left.
+        let touch = pair.contact(SPECULATIVE_MARGIN, &mut hits);
+        let gap = f64::from(touch.points[0].separation);
+        if touch.count == 0 || !within(gap.abs(), room) {
+            bad("said to overlap, but with no depth");
+        }
+    }
+
+    let before = hits;
+    let contact = pair.contact(SPECULATIVE_MARGIN, &mut hits);
+    if contact.limit_hit != (hits.distance > before.distance) {
+        panic!("{at}: the flag and the counter do not agree: {contact:?}");
+    }
+    for p in points(&contact, a, b) {
+        if !(p.separation.is_finite() && max_abs(p.on_a).is_finite() && max_abs(p.on_b).is_finite())
+        {
+            panic!("{at}: not a contact point: {p:?}");
+        }
+    }
+    let near = d.status == DistanceStatus::Overlapping || far < SPECULATIVE_MARGIN - room;
+    // Flagged or not: the two points of a distance that did not converge are in the shapes too, so
+    // these are no farther apart than it says.
+    if near && contact.count == 0 {
+        bad("no contact");
+    }
+}
+
+/// Casts one shape past the other so that it nearly touches: the hardest case for a search that
+/// goes from one time to the next.
+fn check_cast(rng: &mut Rng, table: &Table, a: &Placed, b: &Placed, seen: &mut Seen, at: &str) {
+    let across = rng.unit_vec();
+    let along = unit(cross(across, rng.unit_vec()));
+    let reach = a.ball().1 + b.ball().1;
+    let length = rng.log_range(0.1, 100.0) * reach;
+    // `b` just beyond `a`, as seen square to the motion.
+    let miss = [0.0, 1.0, -1.0][rng.int(0, 2) as usize] * rng.log_range(1e-9, 1e-2) * reach;
+    let beside = Placed::new(b.shape.clone(), a.pos, q4_of(b.rot32));
+    let to = add(
+        a.pos,
+        scale(across, overlap_along(a, &beside, across) + miss),
+    );
+    let b = Placed::new(
+        b.shape.clone(),
+        add(to, scale(along, 0.5 * length)),
+        q4_of(b.rot32),
+    );
+    let motion = v3_to_f32(scale(along, length));
+    let mut hits = LimitHits::default();
+    let cast = table.pair(a, &b).cast(motion, &mut hits);
+    seen.cast_flags += hits.cast;
+    seen.most_cast_rounds = seen.most_cast_rounds.max(cast.iterations);
+    let flagged = cast.status == CastStatus::IterationLimit;
+    let bad = |what: &str| -> ! { panic!("{at}: {what}\n{cast:?}\n{motion:?}\n{a:?}\n{b:?}") };
+    if cast.iterations > TOI_MAX_ITER {
+        bad("more rounds than the limit");
+    }
+    if hits.cast != u64::from(flagged) {
+        bad("the flag and the counter do not agree");
+    }
+    if !(0.0..=1.0).contains(&cast.fraction) {
+        bad("not a part of the motion");
+    }
+}
+
+/// Casts a sphere past another so that the two touch in one point at half the way and are apart
+/// before and after. Radii and places are powers of two, so nothing here is rounded. Near the
+/// touch each step of a search only halves the way that is left. The largest radius is
+/// 6.9e10 m.
+///
+/// The search may find the touch or say that it gave up. "Miss" is wrong: they do touch, and a
+/// search that has not come past half the way cannot know better.
+fn check_tangent(rng: &mut Rng, seen: &mut Seen, at: &str) {
+    let radius = 2.0f64.powi(rng.int(-6, 36) as i32);
+    let half_way = radius * 2.0f64.powi(rng.int(-3, 6) as i32);
+    let a = Placed::new(Shape::sphere(radius), [0.0; 3], IDENTITY_Q);
+    let axis = rng.int(0, 2) as usize;
+    let (mut to, mut motion) = ([0.0; 3], [0.0; 3]);
+    to[axis] = 2.0 * radius;
+    to[(axis + 1) % 3] = half_way;
+    motion[(axis + 1) % 3] = 2.0 * half_way;
+    let b = Placed::new(Shape::sphere(radius), to, IDENTITY_Q);
+    let mut hits = LimitHits::default();
+    let cast = Pair::new(&a, &b).cast(v3_to_f32(motion), &mut hits);
+    seen.tangent_flags += hits.cast;
+    let flagged = cast.status == CastStatus::IterationLimit;
+    let on_time = f64::from(cast.fraction) <= 0.5 + f64::from(f32::EPSILON);
+    let missed = cast.status == CastStatus::Miss;
+    if cast.iterations > TOI_MAX_ITER || hits.cast != u64::from(flagged) || !on_time || missed {
+        panic!(
+            "{at}: a touch at half the way, radius {radius}, way {half_way}: {cast:?}, {hits:?}"
+        );
+    }
+}
+
+/// What a host hands over for one shape.
+#[derive(Clone, Copy, Debug)]
+struct Given {
+    geometry: Geometry,
+    at: [f32; 3],
+    turn: [f32; 4],
+}
+
+impl Given {
+    fn new(posed: &Posed, placed: &Placed) -> Given {
+        Given {
+            geometry: posed.geometry,
+            at: placed.pos32,
+            turn: placed.rot32,
+        }
+    }
+
+    fn posed(&self) -> Posed {
+        let [x, y, z, w] = self.turn;
+        Posed {
+            geometry: self.geometry,
+            frame: Frame::new(vec3(self.at), Quat { x, y, z, w }),
+        }
+    }
+}
+
+/// The same shape with one of its sizes replaced.
+fn with_size(geometry: Geometry, k: usize, size: f32) -> Geometry {
+    match geometry {
+        Geometry::Sphere { .. } => Geometry::Sphere { radius: size },
+        Geometry::Capsule { radius, .. } if k.is_multiple_of(2) => Geometry::Capsule {
+            half_height: size,
+            radius: if size == 0.0 { -radius } else { radius },
+        },
+        Geometry::Capsule { half_height, .. } => Geometry::Capsule {
+            half_height,
+            radius: size,
+        },
+        Geometry::Box { half_extents: h } => {
+            let mut h = [h.x, h.y, h.z];
+            h[k % 3] = size;
+            Geometry::Box {
+                half_extents: vec3(h),
+            }
+        }
+        hull => hull,
+    }
+}
+
+/// Every way in which one shape can hold a number that is none, or that no shape and no place has.
+fn bad_ones(good: Given) -> Vec<(String, Given)> {
+    let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
+    let mut all = Vec::new();
+    for x in odd {
+        for k in 0..3 {
+            let mut bad = good;
+            bad.at[k] = x;
+            all.push((format!("a place with {x}"), bad));
+        }
+        for k in 0..4 {
+            let mut bad = good;
+            bad.turn[k] = x;
+            all.push((format!("a rotation with {x}"), bad));
+        }
+    }
+    for zero in [0.0, -0.0] {
+        let bad = Given {
+            turn: [zero; 4],
+            ..good
+        };
+        all.push(("a rotation of zeros".into(), bad));
+    }
+    if !matches!(good.geometry, Geometry::Hull { .. }) {
+        for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -0.5] {
+            for k in 0..3 {
+                let geometry = with_size(good.geometry, k, x);
+                all.push((format!("a size of {x}"), Given { geometry, ..good }));
+            }
+        }
+    }
+    all
+}
+
+/// The four functions with the same shapes: what each says, and how it counts.
+fn ask_all(
+    a: &Posed,
+    b: &Posed,
+    motion: Vec3,
+    margin: f64,
+    pair: &Pair,
+) -> [(&'static str, Result<(), PairError>, LimitHits); 4] {
+    // Not zero, so that a count that is set and not added to shows.
+    let before = LimitHits {
+        distance: 3,
+        cast: 5,
+        fallback: 7,
+        bad_input: 11,
+    };
+    let mut hits = [before; 4];
+    let [d, p, c, t] = &mut hits;
+    let hulls = &pair.hulls;
+    let said = [
+        phys_collision::distance(a, b, hulls, d).map(|_| ()),
+        phys_collision::penetration(a, b, hulls, p).map(|_| ()),
+        phys_collision::contact(a, b, margin, hulls, c).map(|_| ()),
+        phys_collision::cast(a, motion, b, hulls, t).map(|_| ()),
+    ];
+    let names = ["distance", "penetration", "contact", "cast"];
+    [0, 1, 2, 3].map(|k| (names[k], said[k], hits[k]))
+}
+
+// AT-06-03 (G6.3), numbers that are no numbers (`docs/spec/MATH.md` 6.11; the user's decision,
+// `docs/DECISIONS.md` D-058, F9).
+// Catches: a panic for a NaN; "far apart" for an infinity; a contact, a depth or a hit made of them;
+// a refusal that nobody counts, or that is counted as a search that gave up; a check of one of the
+// two shapes only.
+// Negative check: the same call with the good number is answered and not counted, before and after
+// each bad one; and shapes that are as far apart as an `f32` allows are answered too.
+#[test]
+fn at_06_03_bad_numbers_are_refused() {
+    let refused = LimitHits {
+        distance: 3,
+        cast: 5,
+        fallback: 7,
+        bad_input: 12,
+    };
+    let (mut bad_calls, mut good_calls) = (0, 0);
+    for seed in seeds() {
+        for (number, kinds) in KINDS
+            .iter()
+            .flat_map(|a| KINDS.map(|b| (*a, b)))
+            .enumerate()
+        {
+            let mut rng = Rng::new(seed, 0x0603_0009 << 32 | number as u64);
+            // One pair that overlaps, and one that is apart.
+            for case in [Case::Shallow, Case::Apart] {
+                let (a, b) = pair(&mut rng, kinds, case, 2);
+                let pair = Pair::new(&a, &b);
+                let (ga, gb) = (Given::new(&pair.a, &a), Given::new(&pair.b, &b));
+                let motion = v3_to_f32(scale(rng.unit_vec(), rng.range(0.1, 10.0)));
+                let mut good = |what: &str| {
+                    for (name, said, hits) in ask_all(
+                        &ga.posed(),
+                        &gb.posed(),
+                        vec3(motion),
+                        SPECULATIVE_MARGIN,
+                        &pair,
+                    ) {
+                        assert!(
+                            said.is_ok() && hits.bad_input == 11,
+                            "{kinds:?}, {what}: {name} refuses good numbers: {said:?}, {hits:?}\n\
+                             {a:?}\n{b:?}"
+                        );
+                        good_calls += 1;
+                    }
+                };
+                good("before");
+                // `only`: the functions that take the number.
+                let mut bad = |what: &str, a: Given, b: Given, by: Vec3, m: f64, only: &[usize]| {
+                    let all = ask_all(&a.posed(), &b.posed(), by, m, &pair);
+                    for (name, said, hits) in only.iter().map(|k| all[*k]) {
+                        assert!(
+                            said == Err(PairError::BadInput) && hits == refused,
+                            "{kinds:?}, {what}: {name} says {said:?} and counts {hits:?}\n\
+                             {a:?}\n{b:?}\n{by:?}, margin {m}"
+                        );
+                        bad_calls += 1;
+                    }
+                };
+                let (by, margin, all) = (vec3(motion), SPECULATIVE_MARGIN, [0, 1, 2, 3]);
+                for (what, bad_a) in bad_ones(ga) {
+                    let what = format!("the first shape has {what}");
+                    bad(&what, bad_a, gb, by, margin, &all);
+                }
+                for (what, bad_b) in bad_ones(gb) {
+                    let what = format!("the second shape has {what}");
+                    bad(&what, ga, bad_b, by, margin, &all);
+                }
+                for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0e-9] {
+                    bad(&format!("a margin of {x}"), ga, gb, by, x, &[2]);
+                }
+                for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
+                    for k in 0..3 {
+                        let mut by = motion;
+                        by[k] = x;
+                        let what = format!("a motion with {x}");
+                        bad(&what, ga, gb, vec3(by), margin, &[3]);
+                    }
+                }
+                // Farther apart than an `f32` can say, though each number is one.
+                let (mut one, mut other) = (ga, gb);
+                (one.at[1], other.at[1]) = (-f32::MAX, f32::MAX);
+                bad("too far apart", one, other, by, margin, &all);
+                let far = vec3([f32::MAX, -f32::MAX, 0.0]);
+                bad("too long a motion", ga, gb, far, margin, &[3]);
+                // A hull that nobody registered has its own name, but the numbers come first.
+                let mut lost = ga;
+                lost.geometry = Geometry::Hull { slot: 1_000 };
+                for (name, said, hits) in ask_all(&lost.posed(), &gb.posed(), by, margin, &pair) {
+                    assert!(
+                        said == Err(PairError::NoAsset) && hits.bad_input == 11,
+                        "{kinds:?}: a hull that is not there: {name} says {said:?}, {hits:?}"
+                    );
+                }
+                lost.at[0] = f32::NAN;
+                bad("no asset and no place", lost, gb, by, margin, &all);
+                good("after");
+
+                // A quarter of the way to the end of `f32`: an answer, and the right one.
+                other.at = [0.0, f32::MAX / 4.0, 0.0];
+                let mut hits = LimitHits::default();
+                let (one, other) = (ga.posed(), other.posed());
+                let d = phys_collision::distance(&one, &other, &pair.hulls, &mut hits);
+                let d = d.expect("the numbers are numbers");
+                let want = f64::from(f32::MAX / 4.0);
+                assert!(
+                    d.status == DistanceStatus::Separated
+                        && within((f64::from(d.distance) - want).abs(), SHARE * want)
+                        && hits == LimitHits::default(),
+                    "{kinds:?}, {want} m apart: {d:?}, {hits:?}"
+                );
+            }
+        }
+    }
+    println!("AT-06-03, bad numbers: {bad_calls} calls refused, {good_calls} good ones answered");
+    assert!(bad_calls > 10_000 && good_calls >= 2 * 2 * 4 * 16 * seeds().len());
+}
+
+fn block(seed: u64, pool: &Pool, number: usize) -> Seen {
+    let mut rng = Rng::new(seed, 0x0603 << 32 | number as u64);
+    let mut seen = Seen::default();
+    for index in 0..BLOCK {
+        let hard = kind_of(index);
+        let (a, b) = hard_pair(&mut rng, pool, hard);
+        let at = format!("seed {seed:#x}, block {number}, pair {index}, {hard:?}");
+        check(&pool.table, &a, &b, &mut seen, &at);
+        if index.is_multiple_of(4) {
+            check_cast(&mut rng, &pool.table, &a, &b, &mut seen, &at);
+            check_tangent(&mut rng, &mut seen, &at);
+        }
+    }
+    seen
+}
+
+// AT-06-03 (G6.3).
+// Catches: a loop without a limit; "no contact" or "apart" when a search gives up; a flag without
+// a count, or a count without a flag; a panic or a NaN for sizes at the edge of `f32`.
+// Negative check: the pairs must contain some that reach the limits, by the engine's own
+// counters, or the test is too easy and fails. An answer without a flag must prove itself: its
+// two points are in the shapes, and the plane between them parts the shapes by as much.
+#[test]
+fn at_06_03_what_does_not_converge_says_so() {
+    let each = PAIRS.div_ceil(p03::rng::SEEDS.len() * BLOCK);
+    let asked = seeds().len() * each * BLOCK;
+    let mut work = Vec::new();
+    for seed in seeds() {
+        let pool = Arc::new(Pool::new(seed));
+        work.extend((0..each).map(|number| (seed, pool.clone(), number)));
+    }
+    let (work, next) = (Arc::new(work), Arc::new(AtomicUsize::new(0)));
+    let (done, results) = channel();
+    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
+    let running: Vec<_> = (0..workers)
+        .map(|_| {
+            let (work, next, done) = (work.clone(), next.clone(), done.clone());
+            std::thread::spawn(move || {
+                while let Some((seed, pool, number)) =
+                    work.get(next.fetch_add(1, Ordering::Relaxed))
+                {
+                    if done.send(block(*seed, pool, *number)).is_err() {
+                        return;
+                    }
+                }
+            })
+        })
+        .collect();
+    drop(done);
+    let mut all = Seen::default();
+    loop {
+        match results.recv_timeout(GUARD) {
+            Ok(seen) => {
+                all.pairs += seen.pairs;
+                all.apart += seen.apart;
+                all.by_the_oracle += seen.by_the_oracle;
+                all.distance_flags += seen.distance_flags;
+                all.cast_flags += seen.cast_flags;
+                all.tangent_flags += seen.tangent_flags;
+                all.most_rounds = all.most_rounds.max(seen.most_rounds);
+                all.most_cast_rounds = all.most_cast_rounds.max(seen.most_cast_rounds);
+            }
+            Err(RecvTimeoutError::Disconnected) => break,
+            Err(RecvTimeoutError::Timeout) => panic!("no block ended within {GUARD:?}: it hangs"),
+        }
+    }
+    for worker in running {
+        if let Err(panic) = worker.join() {
+            std::panic::resume_unwind(panic);
+        }
+    }
+    println!("AT-06-03: {all:?}");
+    assert_eq!(all.pairs, asked, "pairs are missing");
+    // AT-06-03: "the pairs must contain some that do not converge", by "the engine's own counter".
+    // Casts that reach their limit are printed and not asked for (docs/DECISIONS.md D-058, F1): a
+    // cast that stops by the part of the motion that is left can come through all of these. One that
+    // gives up in silence says "miss", and `check_tangent` refuses that.
+    assert!(
+        all.distance_flags > 0,
+        "the distance search never reached its limit: the pairs are too easy, or it does not say so"
+    );
+}
diff --git a/acceptance/tests/p06_manifolds.rs b/acceptance/tests/p06_manifolds.rs
new file mode 100644
index 0000000..74c810b
--- /dev/null
+++ b/acceptance/tests/p06_manifolds.rs
@@ -0,0 +1,1051 @@
+//! AT-06-02 (gate item G6.2; `docs/spec/ACCEPTANCE.md`, Phase 6): the contact points of boxes and
+//! hulls that lie face on face, edge on face and edge on edge, and of faces that lean against each
+//! other; and whether a point keeps its ID when the pair moves a little.
+//!
+//! The functions are called directly; nothing is stepped.
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p06.rs"]
+mod p06;
+
+use p03::num::*;
+use p03::rng::{Draw, Rng, seeds};
+use p06::distance::{gap as distance, segments, surface};
+use p06::engine::{Pair, Point, points, v3};
+use p06::on_all_processors;
+use p06::overlap::{angle, overlap};
+use p06::region::{Region, hull_area, outside, region, to_surface};
+use p06::shapes::*;
+use phys_collision::{LimitHits, SPECULATIVE_MARGIN};
+
+/// AT-06-02: "convex hull covers at least 90% of the true contact polygon's area".
+///
+/// **Where four points can.** "Reason: four points cannot cover every polygon exactly", says
+/// ACCEPTANCE.md, but for many polygons they cannot cover 90% either: at most 0.667 of a regular
+/// hexagon, 0.707 of a regular octagon (`at_06_02_four_points_cannot_cover_every_polygon`). For
+/// those the 90% is of the most that four corners can cover, one of them as deep as any. The test
+/// prints how many they are (docs/phases/phase-06/PLAN.md, "Unclear").
+const COVER: f64 = 0.90;
+/// AT-06-02: "every point is within 1e-4 m of both surfaces' contact region". Reason: `f32`
+/// rounding at these sizes.
+const POINT: f64 = 1.0e-4;
+/// AT-06-02: "the same feature IDs come back for at least 95% of the points". Reason: an ID may
+/// change when a clip edge is crossed.
+const COME_BACK: f64 = 0.95;
+/// AT-06-02: "the pair is moved by less than 1 mm and 0.1 degree".
+const SMALL_SHIFT: f64 = 1.0e-3;
+const SMALL_TURN: f64 = 0.1 * std::f64::consts::PI / 180.0;
+/// A region thinner than this is not used: `POINT` would be a large part of it.
+const THINNEST: f64 = 2.0e-3;
+/// `docs/spec/MATH.md` 6.4: a face is taken unless an edge direction is better by more than this.
+/// The pairs that lie edge on edge are clear of it.
+const FACE_SHARE: f64 = 0.05;
+const FACE_LENGTH: f64 = 1.0e-4;
+
+/// Pairs for each seed, each pair of kinds and each way of lying.
+const EACH: usize = 1_000;
+
+/// Both orders of a box and a hull: a function that has one piece of code for each can be right in
+/// one of them only.
+const KIND_PAIRS: [(Kind, Kind); 4] = [
+    (Kind::Box, Kind::Box),
+    (Kind::Box, Kind::Hull),
+    (Kind::Hull, Kind::Hull),
+    (Kind::Hull, Kind::Box),
+];
+
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+enum Lie {
+    FaceOnFace,
+    EdgeOnFace,
+    EdgeOnEdge,
+}
+
+const LIES: [Lie; 3] = [Lie::FaceOnFace, Lie::EdgeOnFace, Lie::EdgeOnEdge];
+
+/// Where two shapes touch, as the generator laid them and the oracle confirmed it.
+struct Laid {
+    a: Placed,
+    b: Placed,
+    /// From the first shape to the second.
+    normal: V3,
+    /// The gap along it; below zero, the depth.
+    gap: f64,
+    place: Place,
+}
+
+enum Place {
+    /// The two faces.
+    Faces(usize, usize),
+    /// The part of the second shape's edge that is over the first one's face.
+    Edge(V3, V3),
+    /// Where the two edges cross, on the first and on the second.
+    Crossing(V3, V3),
+}
+
+/// A turn that brings the direction `own` of a shape onto `target` (world), and then any turn about
+/// it.
+fn lay(rng: &mut Rng, own: V3, target: V3) -> Q4 {
+    let spin = qexp(scale(target, rng.range(0.0, std::f64::consts::TAU)));
+    qmul(spin, onto(own, target))
+}
+
+/// A point of a face: its corners with random weights.
+fn inside(rng: &mut Rng, poly: &Poly, face: usize) -> V3 {
+    let corners = &poly.faces[face].corners;
+    let weights: Vec<f64> = corners.iter().map(|_| rng.unit()).collect();
+    let sum: f64 = weights.iter().sum();
+    corners.iter().zip(&weights).fold([0.0; 3], |p, (i, w)| {
+        add(p, scale(poly.corners[*i], w / sum))
+    })
+}
+
+/// A direction in which an edge is the outermost part of its shape, at least 10 degrees from the
+/// normals of both its faces, and the direction of the edge. `None` for an edge too blunt for it:
+/// what lies on such an edge nearly lies on a face.
+fn out_of_edge(rng: &mut Rng, poly: &Poly, edge: usize) -> Option<(V3, V3)> {
+    let [u, v] = poly.edges[edge];
+    let along = unit(sub(poly.corners[v], poly.corners[u]));
+    let normals: Vec<V3> = poly
+        .faces
+        .iter()
+        .filter(|f| f.corners.contains(&u) && f.corners.contains(&v))
+        .map(|f| f.normal)
+        .collect();
+    let half = angle(normals[0], normals[1]) / 2.0;
+    let room = half - 10.0f64.to_radians();
+    if room <= 0.0 {
+        return None;
+    }
+    let turn = qexp(scale(along, rng.range(-room, room)));
+    Some((qrot(turn, unit(add(normals[0], normals[1]))), along))
+}
+
+/// How deep, or how far apart: half of the pairs overlap by up to 2% of the smaller shape, and at
+/// most 5 mm; the others are up to 5 mm apart, well inside the margin.
+fn gap_of(rng: &mut Rng, least: f64, may_be_apart: bool) -> f64 {
+    if may_be_apart && rng.int(0, 1) == 0 {
+        rng.range(0.0, 5.0e-3)
+    } else {
+        -rng.log_range(1.0e-5, (0.02 * least).min(5.0e-3))
+    }
+}
+
+/// Whether no other face of the shape leans by less than 5 degrees from this one. A hull with many
+/// corners can have such neighbours, and what lies on one face then lies on the next one too.
+fn alone(poly: &Poly, face: usize) -> bool {
+    let own = poly.faces[face].normal;
+    let others = poly.faces.iter().enumerate().filter(|(k, _)| *k != face);
+    others
+        .map(|(_, f)| angle(f.normal, own))
+        .all(|off| off > 5.0f64.to_radians())
+}
+
+/// Whether every other face of both shapes would need a clearly longer move than the laid one: a
+/// hull can have a face beside it that is nearly as good an answer.
+fn clear(a: &Placed, b: &Placed, gap: f64, laid: [Option<usize>; 2]) -> bool {
+    let room = 2.0 * (FACE_SHARE * gap.abs() + FACE_LENGTH);
+    [(a, 1.0, laid[0]), (b, -1.0, laid[1])]
+        .into_iter()
+        .all(|(shape, sign, own)| {
+            let faces = shape.shape.poly().map_or(&[][..], |poly| &poly.faces);
+            faces.iter().enumerate().all(|(k, face)| {
+                let n = scale(mat_vec(shape.rot, face.normal), sign);
+                Some(k) == own || overlap_along(a, b, n) > -gap + room
+            })
+        })
+}
+
+/// Moves the second shape so that `on_b`, a point of it, is at `gap` from `on_a` along `normal`.
+fn put(shape: &Shape, rot: Q4, on_b: V3, on_a: V3, normal: V3, gap: f64) -> Placed {
+    let at_home = Placed::new(shape.clone(), [0.0; 3], rot);
+    let to = sub(add(on_a, scale(normal, gap)), at_home.to_world(on_b));
+    Placed::new(shape.clone(), to, rot)
+}
+
+/// One try to lay two random shapes as asked. `None` where they do not touch that way: the oracle
+/// finds a shorter way out, or the region is too thin.
+fn laid(rng: &mut Rng, kinds: (Kind, Kind), lie: Lie, index: usize) -> Option<Laid> {
+    let mut draw = Draw::new(rng, index);
+    let sizes = [
+        draw.log_range(SMALLEST, LARGEST),
+        draw.log_range(SMALLEST, LARGEST),
+    ];
+    let form = [
+        Form::Plain,
+        Form::Plain,
+        Form::Plain,
+        Form::Needle,
+        Form::Plate,
+    ][index % 5];
+    let least = sizes[0].min(sizes[1]);
+    let a = shape_of(rng, kinds.0, sizes[0], form);
+    let b = shape_of(rng, kinds.1, sizes[1], form);
+    let place = [
+        rng.range(-1.0, 1.0),
+        rng.range(-1.0, 1.0),
+        rng.range(-1.0, 1.0),
+    ];
+    let turn = rng.quat();
+    let a = Placed::new(a, place, turn);
+    let (pa, pb) = (a.shape.poly()?.clone(), b.poly()?.clone());
+    let any = |rng: &mut Rng, n: usize| rng.int(0, n as i64 - 1) as usize;
+    if lie == Lie::EdgeOnEdge {
+        let (ea, eb) = (any(rng, pa.edges.len()), any(rng, pb.edges.len()));
+        let ((out_a, _), (out_b, _)) = (out_of_edge(rng, &pa, ea)?, out_of_edge(rng, &pb, eb)?);
+        let normal = mat_vec(a.rot, out_a);
+        let rot = lay(rng, out_b, scale(normal, -1.0));
+        let on = |poly: &Poly, edge: usize, t: f64| {
+            let [u, v] = poly.edges[edge];
+            add(
+                poly.corners[u],
+                scale(sub(poly.corners[v], poly.corners[u]), t),
+            )
+        };
+        let (s, t) = (rng.range(0.1, 0.9), rng.range(0.1, 0.9));
+        let gap = gap_of(rng, least, false);
+        let b = put(
+            &b,
+            rot,
+            on(&pb, eb, t),
+            a.to_world(on(&pa, ea, s)),
+            normal,
+            gap,
+        );
+        // The way out must be along the common normal of the two edges, with every face clearly
+        // worse; and they must cross at a clear angle.
+        let o = overlap(&a, &b)?;
+        let ends = |p: &Placed, poly: &Poly, edge: usize| {
+            poly.edges[edge].map(|i| p.to_world(poly.corners[i]))
+        };
+        let ([u, v], [p, q]) = (ends(&a, &pa, ea), ends(&b, &pb, eb));
+        let across = cross(unit(sub(v, u)), unit(sub(q, p)));
+        if norm(across) < 0.2 || !o.unique {
+            return None;
+        }
+        let n = unit(across);
+        let n = if dot(n, o.normals[0]) < 0.0 {
+            scale(n, -1.0)
+        } else {
+            n
+        };
+        if angle(n, o.normals[0]) > 1e-6 || !clear(&a, &b, -o.depth, [None, None]) {
+            return None;
+        }
+        let (x, y) = segments(u, v, p, q);
+        return Some(Laid {
+            normal: n,
+            gap: -o.depth,
+            place: Place::Crossing(x, y),
+            a,
+            b,
+        });
+    }
+    let fa = any(rng, pa.faces.len());
+    if !alone(&pa, fa) {
+        return None;
+    }
+    let normal = mat_vec(a.rot, pa.faces[fa].normal);
+    let on_a = inside(rng, &pa, fa);
+    let on_a = a.to_world(on_a);
+    let gap = gap_of(rng, least, true);
+    let (b, place) = if lie == Lie::FaceOnFace {
+        let fb = any(rng, pb.faces.len());
+        if !alone(&pb, fb) {
+            return None;
+        }
+        // Half of them lie flat to rounding; the others lean by less than 0.06 degrees.
+        let lean = if rng.int(0, 1) == 0 {
+            0.0
+        } else {
+            rng.log_range(1e-6, 1e-3)
+        };
+        let lean = qexp(scale(rng.unit_vec(), lean));
+        let rot = qmul(lean, lay(rng, pb.faces[fb].normal, scale(normal, -1.0)));
+        let on_b = inside(rng, &pb, fb);
+        let first = put(&b, rot, on_b, on_a, normal, gap);
+        let now = -overlap_along(&a, &first, normal);
+        let b = Placed::new(b, add(first.pos, scale(normal, gap - now)), rot);
+        (b, Place::Faces(fa, fb))
+    } else {
+        let eb = any(rng, pb.edges.len());
+        let (out, _) = out_of_edge(rng, &pb, eb)?;
+        let rot = lay(rng, out, scale(normal, -1.0));
+        let [u, v] = pb.edges[eb].map(|i| pb.corners[i]);
+        let on_b = add(u, scale(sub(v, u), rng.unit()));
+        let b = put(&b, rot, on_b, on_a, normal, gap);
+        // The edge, cut off at the borders of the face.
+        let (p, q) = (b.to_world(u), b.to_world(v));
+        let (mut from, mut to) = (0.0f64, 1.0f64);
+        let border = &pa.faces[fa].corners;
+        for (k, i) in border.iter().enumerate() {
+            let c = a.to_world(pa.corners[*i]);
+            let d = a.to_world(pa.corners[border[(k + 1) % border.len()]]);
+            let side = cross(sub(d, c), normal);
+            let (hp, hq) = (dot(side, sub(p, c)), dot(side, sub(q, c)));
+            if hp > 0.0 && hq > 0.0 {
+                return None;
+            }
+            if hp > 0.0 {
+                from = from.max(hp / (hp - hq));
+            } else if hq > 0.0 {
+                to = to.min(hp / (hp - hq));
+            }
+        }
+        let at = |t: f64| add(p, scale(sub(q, p), t));
+        if (to - from) * norm(sub(q, p)) < THINNEST {
+            return None;
+        }
+        (b, Place::Edge(at(from), at(to)))
+    };
+    let own = match place {
+        Place::Faces(fa, fb) => [Some(fa), Some(fb)],
+        _ => [Some(fa), None],
+    };
+    lie_so(&a, &b, normal, gap, own).then_some(Laid {
+        a,
+        b,
+        normal,
+        gap,
+        place,
+    })
+}
+
+/// Whether the way out is along `normal`, and no other face is nearly as good.
+fn lie_so(a: &Placed, b: &Placed, normal: V3, gap: f64, own: [Option<usize>; 2]) -> bool {
+    if !clear(a, b, gap, own) {
+        return false;
+    }
+    // Not beside each other, where they would be apart or farther apart than the gap, and another
+    // direction would be the least.
+    match overlap(a, b) {
+        Some(o) => o.normals.iter().all(|n| angle(*n, normal) <= 2.0e-3),
+        None => {
+            let near = distance(a, b);
+            let way = sub(near.on_b, near.on_a);
+            (near.distance - gap).abs() <= 1.0e-4 && angle(unit(way), normal) <= 2.0e-3
+        }
+    }
+}
+
+/// Two shapes that lie face on face with a corner of the one just inside a side of the other's
+/// face, and the second shape again after a small move that takes this corner just outside. One of
+/// the points there is replaced by two; the others stay what they were.
+fn over_a_side(rng: &mut Rng, kinds: (Kind, Kind), index: usize) -> (Placed, [Placed; 2]) {
+    // The index sets the sizes, and the smallest are too small for this.
+    for tried in 0..10_000 {
+        let laid = next(rng, kinds, Lie::FaceOnFace, index + tried);
+        let Place::Faces(fa, fb) = laid.place else {
+            continue;
+        };
+        let (a, b) = (&laid.a, &laid.b);
+        let corner_of_b = rng.int(0, 1) == 0;
+        let (own, f, other, g) = if corner_of_b {
+            (a, fa, b, fb)
+        } else {
+            (b, fb, a, fa)
+        };
+        let face = |p: &Placed, f: usize| -> Vec<V3> {
+            let poly = p.shape.poly().expect("a polytope");
+            poly.faces[f]
+                .corners
+                .iter()
+                .map(|i| p.to_world(poly.corners[*i]))
+                .collect()
+        };
+        let (sides, corners) = (face(own, f), face(other, g));
+        let k = rng.int(0, sides.len() as i64 - 1) as usize;
+        let (u, v) = (sides[k], sides[(k + 1) % sides.len()]);
+        let corner = corners[rng.int(0, corners.len() as i64 - 1) as usize];
+        // Out of the face `f`, and out of its side.
+        let up = mat_vec(
+            own.rot,
+            own.shape.poly().expect("a polytope").faces[f].normal,
+        );
+        let out = unit(cross(sub(v, u), up));
+        let on_side = add(u, scale(sub(v, u), rng.range(0.1, 0.9)));
+        let to_side = sub(on_side, corner);
+        let to_side = sub(to_side, scale(up, dot(to_side, up)));
+        let moved = [-0.4 * SMALL_SHIFT, 0.4 * SMALL_SHIFT].map(|past| {
+            let by = scale(
+                add(to_side, scale(out, past)),
+                if corner_of_b { 1.0 } else { -1.0 },
+            );
+            Placed::new(b.shape.clone(), add(b.pos, by), q4_of(b.rot32))
+        });
+        let fine = moved.iter().all(|b| {
+            let gap = -overlap_along(a, b, laid.normal);
+            let r = region((a, fa), (b, fb), SPECULATIVE_MARGIN);
+            r.is_some_and(|r| r.area() > 100.0 * THINNEST * THINNEST)
+                && lie_so(a, b, laid.normal, gap, [Some(fa), Some(fb)])
+        });
+        if fine {
+            return (laid.a, moved);
+        }
+    }
+    panic!("the generator finds no pair {kinds:?} with a corner over a side");
+}
+
+/// Tries until two shapes lie as asked.
+fn next(rng: &mut Rng, kinds: (Kind, Kind), lie: Lie, index: usize) -> Laid {
+    for _ in 0..10_000 {
+        if let Some(laid) = laid(rng, kinds, lie, index) {
+            return laid;
+        }
+    }
+    panic!("the generator finds no pair {kinds:?} that lies {lie:?}");
+}
+
+fn ask(a: &Placed, b: &Placed) -> (V3, Vec<Point>) {
+    let mut hits = LimitHits::default();
+    let contact = Pair::new(a, b).contact(SPECULATIVE_MARGIN, &mut hits);
+    (v3(contact.normal), points(&contact, a, b))
+}
+
+/// How much of a contact region the points cover.
+struct Covered {
+    /// Of the region; of the most that four points can cover, where that is below [`COVER`].
+    share: f64,
+    /// Whether four points can cover [`COVER`] of the region itself.
+    possible: bool,
+}
+
+/// The pass rule, but for the last comparison. `None` if the region is too thin to say.
+fn cover(laid: &Laid, normal: V3, points: &[Point]) -> Result<Option<Covered>, String> {
+    let (a, b) = (&laid.a, &laid.b);
+    for p in points {
+        for (shape, on) in [(a, p.on_a), (b, p.on_b)] {
+            let off = to_surface(shape, on);
+            if !within(off, POINT) {
+                return Err(format!("{p:?} is {off} from a surface"));
+            }
+        }
+        let way = sub(sub(p.on_b, p.on_a), scale(normal, p.separation));
+        if !within(norm(way), POINT) {
+            return Err(format!("{p:?}: the two places are not opposite each other"));
+        }
+    }
+    match laid.place {
+        Place::Faces(fa, fb) => {
+            let Some(r) = region((a, fa), (b, fb), SPECULATIVE_MARGIN) else {
+                return Ok(None);
+            };
+            let wide = r
+                .corners
+                .iter()
+                .flat_map(|p| r.corners.iter().map(move |q| (p, q)));
+            let wide = wide
+                .map(|(p, q)| (p[0] - q[0]).hypot(p[1] - q[1]))
+                .fold(0.0, f64::max);
+            if r.area() < THINNEST * wide {
+                return Ok(None);
+            }
+            // On each of the two surfaces the contact region is a part of the laid face; being
+            // opposite each other, checked above, puts the points in both parts.
+            for p in points {
+                for (shape, face, on) in [(a, fa, p.on_a), (b, fb, p.on_b)] {
+                    let faces = shape.shape.poly().map(|poly| surface(shape, poly));
+                    let off = faces.map_or(f64::INFINITY, |f| norm(sub(f[face].closest(on), on)));
+                    if !within(off, POINT) {
+                        return Err(format!("{p:?} is {off} from the face it should be on"));
+                    }
+                }
+            }
+            if points.len() < 3 {
+                return Err(format!("{} points on a face", points.len()));
+            }
+            let flat: Vec<[f64; 2]> = points.iter().map(|p| r.flat(p.on_a)).collect();
+            let (whole, most) = (r.area(), r.best_four());
+            // Clearly: four points rounded to `f32` change the area of the thinnest regions by up
+            // to a thousandth.
+            let possible = most >= 1.001 * COVER * whole;
+            Ok(Some(Covered {
+                share: hull_area(&flat) / if possible { whole } else { most },
+                possible,
+            }))
+        }
+        Place::Edge(p, q) => {
+            // Points higher up on the two sides of the edge may be there too, inside the margin;
+            // those as low as the edge, to the tolerance, must span it.
+            let along = sub(q, p);
+            let long = norm(along);
+            let low = points
+                .iter()
+                .filter(|x| dot(laid.normal, sub(x.on_b, p)) <= POINT)
+                .map(|x| (dot(sub(x.on_b, p), along) / (long * long)).clamp(0.0, 1.0));
+            let (first, last) = low.fold((1.0f64, 0.0f64), |(u, v), t| (u.min(t), v.max(t)));
+            Ok(Some(Covered {
+                share: (last - first).max(0.0),
+                possible: true,
+            }))
+        }
+        Place::Crossing(x, y) => {
+            let [only] = points else {
+                return Err(format!("{} points where two edges cross", points.len()));
+            };
+            let off = norm(sub(only.on_a, x)).max(norm(sub(only.on_b, y)));
+            if !within(off, POINT) {
+                return Err(format!("{only:?} is {off} from where the edges cross"));
+            }
+            Ok(Some(Covered {
+                share: 1.0,
+                possible: true,
+            }))
+        }
+    }
+}
+
+fn jobs() -> Vec<(u64, usize, usize)> {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        for kinds in 0..KIND_PAIRS.len() {
+            for lie in 0..LIES.len() {
+                all.push((seed, kinds, lie));
+            }
+        }
+    }
+    all
+}
+
+fn generator((seed, kinds, lie): (u64, usize, usize), part: u64) -> Rng {
+    Rng::new(
+        seed,
+        0x0602 << 16 | part << 12 | (kinds as u64) << 8 | lie as u64,
+    )
+}
+
+// The arithmetic behind the reading of "90%" above, so that it does not rest on a sentence.
+// Catches: nothing in the engine.
+#[test]
+fn at_06_02_four_points_cannot_cover_every_polygon() {
+    for (sides, want) in [(6u32, 2.0 / 3.0), (8, 0.5f64.sqrt())] {
+        let corner = |k: u32| {
+            let angle = std::f64::consts::TAU * f64::from(k) / f64::from(sides);
+            [angle.cos(), angle.sin()]
+        };
+        let c: Vec<[f64; 2]> = (0..sides).map(corner).collect();
+        let mut best = 0.0f64;
+        for i in 0..c.len() {
+            for j in i + 1..c.len() {
+                for k in j + 1..c.len() {
+                    for l in k + 1..c.len() {
+                        best = best.max(hull_area(&[c[i], c[j], c[k], c[l]]));
+                    }
+                }
+            }
+        }
+        let share = best / hull_area(&c);
+        assert!((share - want).abs() < 1e-12, "{sides} sides: {share}");
+        assert!(share < COVER);
+    }
+}
+
+// AT-06-02 (G6.2), the points.
+// Catches: one point where several are needed (CLAUDE.md rule 1): a face on a face would tip over
+// its one point; points beside the region where the shapes meet; more than four points.
+// Negative check (N-oracle, besides the N-mutation of ACCEPTANCE.md): of the engine's own points
+// only the deepest is kept, and then only the two that are farthest from each other. The rule
+// must refuse both for every pair that lies face on face.
+#[test]
+fn at_06_02_the_points_cover_the_contact() {
+    let jobs = jobs();
+    let found = on_all_processors(jobs.len(), |k| {
+        let (kinds, lie) = (KIND_PAIRS[jobs[k].1], LIES[jobs[k].2]);
+        let mut rng = generator(jobs[k], 1);
+        let (mut judged, mut not_possible) = (0usize, 0usize);
+        let (mut least, mut sum) = (f64::INFINITY, 0.0);
+        for index in 0..EACH {
+            let laid = next(&mut rng, kinds, lie, index);
+            let at = || {
+                format!(
+                    "seed {:#x}, {kinds:?}, {lie:?}, pair {index}, gap {}\n{:?}\n{:?}",
+                    jobs[k].0, laid.gap, laid.a, laid.b
+                )
+            };
+            let (normal, points) = ask(&laid.a, &laid.b);
+            assert!(!points.is_empty(), "no contact point: {}", at());
+            assert!(
+                angle(normal, laid.normal) < 0.01,
+                "the normal is {normal:?}: {}",
+                at()
+            );
+            let covered = match cover(&laid, normal, &points) {
+                Ok(covered) => covered,
+                Err(wrong) => panic!("{wrong}; {points:?}; {}", at()),
+            };
+            let Some(Covered { share, possible }) = covered else {
+                continue;
+            };
+            assert!(
+                share >= COVER,
+                "the points cover {share}: {points:?}; {}",
+                at()
+            );
+            judged += 1;
+            not_possible += usize::from(!possible);
+            least = least.min(share);
+            sum += share;
+            if lie == Lie::FaceOnFace {
+                let deepest = *points
+                    .iter()
+                    .min_by(|p, q| p.separation.total_cmp(&q.separation))
+                    .expect("there are points");
+                let two = farthest_two(&points);
+                for kept in [&[deepest][..], &two[..]] {
+                    let passes = |c: Option<Covered>| c.is_some_and(|c| c.share >= COVER);
+                    let refused = !cover(&laid, normal, kept).is_ok_and(passes);
+                    assert!(refused, "N-oracle: {} points pass: {}", kept.len(), at());
+                }
+            }
+        }
+        (judged, not_possible, least, sum)
+    });
+    for (k, (judged, not_possible, least, sum)) in found.iter().enumerate() {
+        let (seed, kinds, lie) = jobs[k];
+        println!(
+            "AT-06-02, seed {seed:#x}, {:?} {:?}: {judged} pairs, cover: least {least:.3}, mean {:.3}; \
+             four points cannot cover 90% of {not_possible}",
+            KIND_PAIRS[kinds],
+            LIES[lie],
+            sum / *judged as f64
+        );
+        assert!(
+            *judged * 10 >= EACH * 7,
+            "too many regions are too thin: {judged} of {EACH}"
+        );
+    }
+}
+
+/// The angle between the faces, in degrees: from where the pairs that lie flat end to where
+/// nobody would call it a face on a face. The user's decision (`docs/DECISIONS.md` D-058, F5).
+const LEANS: [f64; 2] = [0.06, 10.0];
+/// `docs/spec/MATH.md` 6.5: the points are the corners inside the margin. The test leaves this
+/// much, in metres, to what "inside" is.
+const AT_THE_MARGIN: f64 = 1.0e-4;
+
+/// A small shape that stands on a large one with a face that leans.
+struct Leaning {
+    large: Placed,
+    small: Placed,
+    /// In degrees.
+    lean: f64,
+    /// Where the two faces are over each other, whatever the gap, in the plane of the large one's.
+    whole: Region,
+    /// Out of the large shape's face.
+    up: V3,
+}
+
+/// One try. The face of the large shape is the only good answer for the direction: it reaches so far
+/// beyond the small one that the direction of the leaning face is clearly worse.
+fn leaning(rng: &mut Rng, kinds: (Kind, Kind), index: usize) -> Option<Leaning> {
+    let lean = Draw::new(rng, index).log_range(LEANS[0], LEANS[1]);
+    let size = rng.log_range(0.5, LARGEST);
+    let large = shape_of(rng, kinds.0, size, Form::Plain);
+    let half_as = rng.log_range(0.1, (size / 3.0).min(1.0));
+    let small = shape_of(rng, kinds.1, half_as, Form::Plain);
+    let (place, turn) = (scale(rng.unit_vec(), rng.range(0.0, 2.0)), rng.quat());
+    let large = Placed::new(large, place, turn);
+    let (pl, ps) = (large.shape.poly()?.clone(), small.poly()?.clone());
+    let any = |rng: &mut Rng, n: usize| rng.int(0, n as i64 - 1) as usize;
+    let (fl, fs) = (any(rng, pl.faces.len()), any(rng, ps.faces.len()));
+    if !alone(&pl, fl) {
+        return None;
+    }
+    let up = mat_vec(large.rot, pl.faces[fl].normal);
+    let flat = lay(rng, ps.faces[fs].normal, scale(up, -1.0));
+    // About one of its own sides, so that it stands on an edge, or about any line of the plane, so
+    // that it stands on a corner.
+    let axis = if rng.int(0, 2) == 0 {
+        let corners = &ps.faces[fs].corners;
+        let k = any(rng, corners.len());
+        let side = sub(
+            ps.corners[corners[(k + 1) % corners.len()]],
+            ps.corners[corners[k]],
+        );
+        qrot(qnormalize(flat), unit(side))
+    } else {
+        unit(cross(up, rng.unit_vec()))
+    };
+    let sign = [1.0, -1.0][any(rng, 2)];
+    let rot = qmul(qexp(scale(axis, sign * lean.to_radians())), flat);
+    let gap = rng.range(-2.0e-3, 2.0e-3);
+    let (on_l, on_s) = (inside(rng, &pl, fl), inside(rng, &ps, fs));
+    let first = put(&small, rot, on_s, large.to_world(on_l), up, gap);
+    let now = -overlap_along(&large, &first, up);
+    let small = Placed::new(small, add(first.pos, scale(up, gap - now)), rot);
+    // The leaning face looks more at the large one than any other face of its shape, by 5 degrees,
+    // and it holds the lowest corner. Of the edges there, the flattest is one of its own: beside a
+    // face that leans by 10 degrees a hull can have an edge that lies, and stand on that.
+    let ps = small.shape.poly()?;
+    let to = |k: usize| angle(mat_vec(small.rot, ps.faces[k].normal), scale(up, -1.0));
+    let others = (0..ps.faces.len()).filter(|k| *k != fs).map(to);
+    if others.fold(f64::INFINITY, f64::min) < to(fs) + 5.0f64.to_radians() {
+        return None;
+    }
+    let at: Vec<V3> = ps.corners.iter().map(|c| small.to_world(*c)).collect();
+    let low = (0..at.len()).min_by(|i, j| dot(at[*i], up).total_cmp(&dot(at[*j], up)))?;
+    let own = &ps.faces[fs].corners;
+    let rise = |own_ones: bool| {
+        let edges = ps.edges.iter().filter(|e| e.contains(&low));
+        edges
+            .filter(|e| e.iter().all(|k| own.contains(k)) == own_ones)
+            .map(|[u, v]| (dot(sub(at[*v], at[*u]), up) / norm(sub(at[*v], at[*u]))).abs())
+            .fold(f64::INFINITY, f64::min)
+    };
+    if !own.contains(&low) || rise(true) + 1.0e-3 > rise(false) {
+        return None;
+    }
+    // The way out is square to the large face, and nothing else is: near the border of that face two
+    // edges that cross can be as good, a fraction of a degree beside it.
+    let ways = match overlap(&large, &small) {
+        Some(o) => o.normals,
+        None => {
+            let near = distance(&large, &small);
+            vec![unit(sub(near.on_b, near.on_a))]
+        }
+    };
+    let only_one = ways.iter().all(|n| angle(*n, up) <= 1.0e-5);
+    if !only_one || !lie_so(&large, &small, up, gap, [Some(fl), None]) {
+        return None;
+    }
+    // Seen along the normal, over any gap. The lowest corner is over the face.
+    let whole = region((&large, fl), (&small, fs), 1.0e3)?;
+    let least = whole.corners.iter().map(|c| whole.gap_at(*c));
+    if (least.fold(f64::INFINITY, f64::min) - gap).abs() > 1.0e-5 {
+        return None;
+    }
+    Some(Leaning {
+        large,
+        small,
+        lean,
+        whole,
+        up,
+    })
+}
+
+/// The corners of the two faces' common part that must be inside the hull of the points, and whether
+/// four points can do that.
+struct Wanted {
+    corners: Region,
+    possible: bool,
+}
+
+impl Leaning {
+    fn wanted(&self) -> Wanted {
+        let inside = |more: f64| self.whole.up_to(SPECULATIVE_MARGIN + more);
+        Wanted {
+            corners: inside(-AT_THE_MARGIN),
+            // With a fifth corner so near the margin that it may count, four points are a choice.
+            possible: inside(AT_THE_MARGIN).corners.len() <= 4,
+        }
+    }
+
+    /// The pass rule. `points`: on the large shape, on the small one, and the gap.
+    fn judge(&self, points: &[(V3, V3, f64)]) -> Result<(), String> {
+        for (on_l, on_s, separation) in points {
+            let off = to_surface(&self.large, *on_l).max(to_surface(&self.small, *on_s));
+            let across = norm(sub(sub(*on_s, *on_l), scale(self.up, *separation)));
+            if !within(off, POINT) || !within(across, POINT) {
+                return Err(format!(
+                    "a point is {off} from a surface, or its two places {across} from opposite"
+                ));
+            }
+        }
+        let flat: Vec<[f64; 2]> = points.iter().map(|p| self.whole.flat(p.0)).collect();
+        let corners = &self.whole.corners;
+        let gaps = corners.iter().map(|c| self.whole.gap_at(*c));
+        let least = gaps.fold(f64::INFINITY, f64::min);
+        // The deepest corner; one that is as deep to 0.1 mm will do.
+        let there = corners.iter().any(|c| {
+            self.whole.gap_at(*c) <= least + POINT
+                && flat
+                    .iter()
+                    .any(|p| (p[0] - c[0]).hypot(p[1] - c[1]) <= POINT)
+        });
+        if !there {
+            return Err("the deepest corner is not there".into());
+        }
+        let wanted = self.wanted();
+        if wanted.possible {
+            for c in &wanted.corners.corners {
+                let off = outside(&flat, *c);
+                if !within(off, POINT) {
+                    return Err(format!(
+                        "a corner with a gap of {} is {off} outside the points",
+                        self.whole.gap_at(*c)
+                    ));
+                }
+            }
+        } else {
+            // As for the flat ones: of the most that four corners can cover. If the shape stands on
+            // an edge, both ends of it are among the four.
+            let most = wanted.corners.best_four_on_an_edge();
+            let share = hull_area(&flat);
+            if share < COVER * most {
+                return Err(format!("the points cover {share}, four corners {most}"));
+            }
+        }
+        Ok(())
+    }
+}
+
+// AT-06-02 (G6.2), faces that lean (the user's decision, `docs/DECISIONS.md` D-058, F5).
+// Catches: a face that counts only if it is parallel to a fraction of a degree: a box that tips over
+// its edge then stands on one point, which slides along the edge from tick to tick; points that
+// leave out a corner that will touch within the tick; the deepest corner given up for a wide spread.
+// Negative check (N-oracle): the engine's own points, but only the deepest, and then all but the
+// highest, go through the same rule. It must refuse the first wherever two corners are asked for,
+// and the second wherever the highest is one of them and four points can hold all.
+#[test]
+fn at_06_02_leaning_faces_keep_their_corners() {
+    /// The limits of the four groups of leans that are counted, in degrees.
+    const GROUPS: [f64; 5] = [0.06, 0.2, 1.0, 5.0, 10.1];
+    let mut jobs = Vec::new();
+    for seed in seeds() {
+        jobs.extend((0..KIND_PAIRS.len()).map(|kinds| (seed, kinds)));
+    }
+    let found = on_all_processors(jobs.len(), |k| {
+        let (seed, kinds) = (jobs[k].0, KIND_PAIRS[jobs[k].1]);
+        let mut rng = generator((seed, jobs[k].1, 0), 4);
+        let mut groups = [0usize; 4];
+        // Pairs by the number of corners asked for (five: more than four points can hold), and the
+        // two models: asked, refused.
+        let (mut by_corners, mut models) = ([0usize; 6], [[0usize; 2]; 2]);
+        for index in 0..EACH {
+            // The large one is the first shape and the second in turns.
+            let first = index.is_multiple_of(2);
+            let own_kinds = if first { kinds } else { (kinds.1, kinds.0) };
+            let l = (0..10_000)
+                .find_map(|_| leaning(&mut rng, own_kinds, index))
+                .unwrap_or_else(|| panic!("the generator finds no leaning pair {kinds:?}"));
+            let (a, b) = if first {
+                (&l.large, &l.small)
+            } else {
+                (&l.small, &l.large)
+            };
+            let at = || {
+                format!(
+                    "seed {seed:#x}, {kinds:?}, pair {index}, leaning by {} degrees\n{a:?}\n{b:?}",
+                    l.lean
+                )
+            };
+            let (normal, points) = ask(a, b);
+            let towards = if first { l.up } else { scale(l.up, -1.0) };
+            assert!(
+                angle(normal, towards) < 1.0e-3,
+                "the normal is {normal:?}, {} from the face's: {}",
+                angle(normal, towards),
+                at()
+            );
+            let mut points: Vec<(V3, V3, f64)> = points
+                .iter()
+                .map(|p| {
+                    let (on_l, on_s) = if first {
+                        (p.on_a, p.on_b)
+                    } else {
+                        (p.on_b, p.on_a)
+                    };
+                    (on_l, on_s, p.separation)
+                })
+                .collect();
+            if let Err(wrong) = l.judge(&points) {
+                let place = |c: &[f64; 2]| (*c, l.whole.gap_at(*c));
+                let corners: Vec<_> = l.whole.corners.iter().map(place).collect();
+                let points: Vec<_> = points.iter().map(|p| (l.whole.flat(p.0), p.2)).collect();
+                panic!(
+                    "{wrong}: in the plane, with their gaps, the points {points:?}, the corners \
+                     {corners:?}; {}",
+                    at()
+                );
+            }
+            let wanted = l.wanted();
+            let count = wanted.corners.corners.len();
+            by_corners[if wanted.possible { count } else { 5 }] += 1;
+            groups[(1..4).find(|g| l.lean < GROUPS[*g]).unwrap_or(4) - 1] += 1;
+
+            points.sort_by(|p, q| p.2.total_cmp(&q.2));
+            if count >= 2 {
+                models[0][0] += 1;
+                models[0][1] += usize::from(l.judge(&points[..1]).is_err());
+            }
+            let highest = points[points.len() - 1].2;
+            if wanted.possible && count == points.len() && highest < SPECULATIVE_MARGIN - 2.0e-4 {
+                models[1][0] += 1;
+                models[1][1] += usize::from(l.judge(&points[..count - 1]).is_err());
+            }
+        }
+        (groups, by_corners, models)
+    });
+    for (k, (groups, by_corners, models)) in found.iter().enumerate() {
+        println!(
+            "AT-06-02, seed {:#x}, {:?} leaning: {groups:?} pairs by their lean, {by_corners:?} by \
+             the corners asked for; only the deepest, and all but the highest: [asked, refused] \
+             {models:?}",
+            jobs[k].0, KIND_PAIRS[jobs[k].1]
+        );
+        assert_eq!(groups.iter().sum::<usize>(), EACH, "pairs are missing");
+        assert!(
+            groups.iter().all(|n| *n * 10 > EACH) && by_corners[2..].iter().all(|n| *n > 0),
+            "too few of one sort: {groups:?}, {by_corners:?}"
+        );
+        assert!(
+            models
+                .iter()
+                .all(|m| m[0] * 4 > EACH && m[1] * 100 >= m[0] * 99),
+            "N-oracle: too few points pass: {models:?}"
+        );
+    }
+}
+
+/// The two points that are farthest from each other.
+fn farthest_two(points: &[Point]) -> [Point; 2] {
+    let mut best = (-1.0, [points[0]; 2]);
+    for (k, p) in points.iter().enumerate() {
+        for q in &points[k..] {
+            let far = norm(sub(p.on_a, q.on_a));
+            if far > best.0 {
+                best = (far, [*p, *q]);
+            }
+        }
+    }
+    best.1
+}
+
+/// Of the points of a contact, how many keep their ID after a small move, and how many of
+/// those are also still the same point: no other new point is nearer to where it was.
+#[derive(Clone, Copy, Debug, Default)]
+struct Kept {
+    points: usize,
+    same_id: usize,
+    same_place: usize,
+}
+
+// AT-06-02 (G6.2), the IDs.
+// Catches: IDs that change with the last bit, that name the reference face or that go by depth: the
+// numbers 0 to 3 always "come back", but on other points. So an ID counts as kept only if it is on
+// the point that is still nearest to the old one, and no two points of a contact may have the same
+// ID.
+// Negative check (N-oracle): the engine's own points, numbered in the order of their depth, go
+// through the same rule, and it must refuse them.
+#[test]
+fn at_06_02_ids_come_back_after_a_small_move() {
+    let jobs = jobs();
+    let found = on_all_processors(jobs.len(), |k| {
+        let (kinds, lie) = (KIND_PAIRS[jobs[k].1], LIES[jobs[k].2]);
+        let mut rng = generator(jobs[k], 2);
+        let (mut kept, mut by_order) = (Kept::default(), Kept::default());
+        for index in 0..EACH {
+            let laid = next(&mut rng, kinds, lie, index);
+            let shift = scale(rng.unit_vec(), rng.range(0.0, SMALL_SHIFT));
+            let turn = qexp(scale(rng.unit_vec(), rng.range(0.0, SMALL_TURN)));
+            let rot = qmul(turn, q4_of(laid.b.rot32));
+            let moved = Placed::new(laid.b.shape.clone(), add(laid.b.pos, shift), rot);
+            let (_, before) = ask(&laid.a, &laid.b);
+            let (_, after) = ask(&laid.a, &moved);
+            for all in [&before, &after] {
+                for (i, p) in all.iter().enumerate() {
+                    let twice = all[..i].iter().any(|q| q.feature == p.feature);
+                    assert!(!twice, "two points with one ID: {all:?}");
+                }
+            }
+            count(&mut kept, &before, &after);
+            count(&mut by_order, &numbered(&before), &numbered(&after));
+        }
+        (kept, by_order)
+    });
+    let mut all_by_order = Kept::default();
+    for (k, (kept, by_order)) in found.iter().enumerate() {
+        let (seed, kinds, lie) = jobs[k];
+        let name = format!("seed {seed:#x}, {:?} {:?}", KIND_PAIRS[kinds], LIES[lie]);
+        println!("AT-06-02, {name}: {kept:?}, numbered by depth: {by_order:?}");
+        if LIES[lie] == Lie::FaceOnFace {
+            all_by_order.points += by_order.points;
+            all_by_order.same_place += by_order.same_place;
+        }
+        assert!(
+            kept.same_place as f64 >= COME_BACK * kept.points as f64,
+            "{name}: too few IDs come back: {kept:?}"
+        );
+    }
+    assert!(
+        (all_by_order.same_place as f64) < COME_BACK * all_by_order.points as f64,
+        "N-oracle: IDs from the order of the points pass: {all_by_order:?}"
+    );
+}
+
+// AT-06-02 (G6.2), the IDs again, where the points themselves change.
+// Catches: IDs from the place in an array. In a random small move the points come in the same order
+// again nearly every time, and then their numbers look stable. Here a corner goes over a side
+// during the move: a point goes, others come, and every number after it is on another point. An
+// ID may go (AT-06-02: "an ID may change when a clip edge is crossed"), but one that comes back
+// must be on the same point, or the solver would start with the impulse of another one.
+// Negative check (N-oracle): the engine's own points, numbered by their place in its array, go
+// through the same rule, and it must refuse them.
+#[test]
+fn at_06_02_an_id_that_comes_back_is_the_same_point() {
+    let mut jobs = jobs();
+    jobs.retain(|job| LIES[job.2] == Lie::FaceOnFace);
+    let found = on_all_processors(jobs.len(), |k| {
+        let mut rng = generator(jobs[k], 3);
+        let (mut kept, mut by_place, mut changed) = (Kept::default(), Kept::default(), 0);
+        for index in 0..EACH {
+            let (a, [inside, outside]) = over_a_side(&mut rng, KIND_PAIRS[jobs[k].1], index);
+            let (_, before) = ask(&a, &inside);
+            let (_, after) = ask(&a, &outside);
+            count(&mut kept, &before, &after);
+            let in_array = |points: &[Point]| -> Vec<Point> {
+                let one = |(k, p): (usize, &Point)| Point {
+                    feature: k as u32,
+                    ..*p
+                };
+                points.iter().enumerate().map(one).collect()
+            };
+            count(&mut by_place, &in_array(&before), &in_array(&after));
+            let gone = |p: &Point| after.iter().all(|q| q.feature != p.feature);
+            changed += usize::from(before.iter().any(gone));
+        }
+        (kept, by_place, changed)
+    });
+    let mut all_by_place = Kept::default();
+    for (k, (kept, by_place, changed)) in found.iter().enumerate() {
+        let (seed, kinds, _) = jobs[k];
+        let name = format!("seed {seed:#x}, {:?}", KIND_PAIRS[kinds]);
+        println!(
+            "AT-06-02, {name}: points changed in {changed} of {EACH}: {kept:?}, numbered by place: {by_place:?}"
+        );
+        all_by_place.same_id += by_place.same_id;
+        all_by_place.same_place += by_place.same_place;
+        assert!(
+            kept.same_place as f64 >= COME_BACK * kept.same_id as f64 && kept.same_id > EACH,
+            "{name}: IDs come back on other points: {kept:?}"
+        );
+    }
+    assert!(
+        (all_by_place.same_place as f64) < COME_BACK * all_by_place.same_id as f64,
+        "N-oracle: IDs from the place in the array pass: {all_by_place:?}"
+    );
+}
+
+fn numbered(points: &[Point]) -> Vec<Point> {
+    let mut sorted = points.to_vec();
+    sorted.sort_by(|p, q| p.separation.total_cmp(&q.separation));
+    for (k, p) in sorted.iter_mut().enumerate() {
+        p.feature = k as u32;
+    }
+    sorted
+}
+
+fn count(kept: &mut Kept, before: &[Point], after: &[Point]) {
+    for p in before {
+        kept.points += 1;
+        let Some(same) = after.iter().find(|q| q.feature == p.feature) else {
+            continue;
+        };
+        kept.same_id += 1;
+        // Points that are all within a few moves of each other may trade places.
+        let far = |q: &Point| norm(sub(q.on_a, p.on_a));
+        let nearest = after.iter().map(far).fold(f64::INFINITY, f64::min);
+        kept.same_place += usize::from(far(same) <= nearest + 4.0 * SMALL_SHIFT);
+    }
+}
diff --git a/acceptance/tests/p06_pairs.rs b/acceptance/tests/p06_pairs.rs
new file mode 100644
index 0000000..8a779bf
--- /dev/null
+++ b/acceptance/tests/p06_pairs.rs
@@ -0,0 +1,895 @@
+//! AT-06-01, AT-06-04 and AT-06-06 (gate items G6.1 and G6.4; `docs/spec/ACCEPTANCE.md`, Phase
+//! 6): distance, depth, normal and contact points of every pair of shapes against the oracles,
+//! near the origin and far from it, with the two shapes swapped and with both moved together.
+//!
+//! The functions are called directly; nothing is stepped.
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p06.rs"]
+mod p06;
+
+use p03::num::*;
+use p03::rng::{Rng, seeds};
+use p06::distance::{core_distance, gap, gap_skipping_nothing};
+use p06::engine::{Pair, Table, points, v3};
+use p06::judge::{
+    Answer, Limits, Touching, Truth, balls, boxes_in_world_f32, depth_is_right, judge, truth,
+};
+use p06::on_all_processors;
+use p06::overlap::{angle, overlap};
+use p06::region::{face_along, faces_against, region};
+use p06::shapes::*;
+use phys_collision::{CastStatus, LimitHits, SPECULATIVE_MARGIN};
+
+/// AT-06-01: "distance and depth within 1e-4 relative + 2e-5 m". Reason: `f32` against `f64` at
+/// these sizes.
+const SHARE: f64 = 1.0e-4;
+const LENGTH: f64 = 2.0e-5;
+/// AT-06-01: "normal within 0.5 degree where the minimum is unique".
+const NORMAL: f64 = 0.5 * std::f64::consts::PI / 180.0;
+/// AT-06-02: "every point is within 1e-4 m of both surfaces' contact region". Reason: `f32`
+/// rounding at these sizes.
+const POINT: f64 = 1.0e-4;
+/// `docs/spec/MATH.md` 6.4: a face is taken over an edge direction "unless the edge axis is better
+/// by more than 5% of the depth plus 0.1 mm". It is for the contact points only: the least depth
+/// itself is held to `SHARE` and `LENGTH`.
+const FACE_SHARE: f64 = 0.05;
+const FACE_LENGTH: f64 = 1.0e-4;
+
+const LIMITS: Limits = Limits {
+    share: SHARE,
+    length: LENGTH,
+    normal: NORMAL,
+    point: POINT,
+    face_share: FACE_SHARE,
+    face_length: FACE_LENGTH,
+};
+
+/// Pairs of one kind pair and one case for each seed: with 10 kind pairs and 12 cases, 3,600 pairs
+/// for each seed, and at least 12 for every special case of every kind pair.
+const EACH: usize = 30;
+
+fn ask(pair: &Pair, a: &Placed, b: &Placed, margin: f64) -> Answer {
+    let mut hits = LimitHits::default();
+    let contact = pair.contact(margin, &mut hits);
+    Answer {
+        distance: f64::from(pair.distance(&mut hits).distance),
+        depth: pair
+            .penetration(&mut hits)
+            .map(|p| (f64::from(p.depth), v3(p.normal))),
+        normal: v3(contact.normal),
+        points: points(&contact, a, b)
+            .iter()
+            .map(|p| Touching {
+                on_a: p.on_a,
+                on_b: p.on_b,
+                separation: p.separation,
+            })
+            .collect(),
+    }
+}
+
+/// The pair margins of a case: the one of two bodies that nothing carries, and a wider one, as a
+/// moving kinematic body has it (`MATH.md` 10.1).
+fn margin_of(index: usize) -> f64 {
+    if index % 3 == 2 {
+        0.35
+    } else {
+        SPECULATIVE_MARGIN
+    }
+}
+
+/// Every piece of work of a test: a seed, a kind pair and a case.
+fn jobs() -> Vec<(u64, usize, usize)> {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        for kinds in 0..kind_pairs().len() {
+            for case in 0..CASES.len() {
+                all.push((seed, kinds, case));
+            }
+        }
+    }
+    all
+}
+
+/// The pairs of a piece of work are the same in all three tests: AT-06-04 is about "the scenes of
+/// AT-06-01, moved away from the origin", and AT-06-06 about "every pair of AT-06-01, evaluated
+/// twice".
+fn pairs_of(job: (u64, usize, usize)) -> Vec<(Placed, Placed)> {
+    let mut rng = generator(job, 0x0601);
+    let (kinds, case) = (kind_pairs()[job.1], CASES[job.2]);
+    (0..EACH)
+        .map(|index| pair(&mut rng, kinds, case, index))
+        .collect()
+}
+
+fn generator((seed, kinds, case): (u64, usize, usize), test: u64) -> Rng {
+    Rng::new(seed, test << 16 | (kinds as u64) << 8 | case as u64)
+}
+
+/// How many pairs of a run were what.
+#[derive(Clone, Copy, Debug, Default)]
+struct Tally {
+    pairs: usize,
+    overlapping: usize,
+    beyond_the_margin: usize,
+    no_one_direction: usize,
+    balls_refused: usize,
+}
+
+impl Tally {
+    fn sum(all: &[Tally]) -> Tally {
+        let mut t = Tally::default();
+        for one in all {
+            t.pairs += one.pairs;
+            t.overlapping += one.overlapping;
+            t.beyond_the_margin += one.beyond_the_margin;
+            t.no_one_direction += one.no_one_direction;
+            t.balls_refused += one.balls_refused;
+        }
+        t
+    }
+
+    fn count(&mut self, truth: &Truth, margin: f64) {
+        self.pairs += 1;
+        match truth {
+            Truth::Apart(gap) => self.beyond_the_margin += usize::from(*gap > margin),
+            Truth::Overlapping { unique, .. } => {
+                self.overlapping += 1;
+                self.no_one_direction += usize::from(!unique);
+            }
+        }
+    }
+}
+
+// AT-06-01, the oracles themselves (ACCEPTANCE.md section 1). They are held to cases whose answers
+// are known exactly, and to each other where they share nothing.
+// Catches: nothing in the engine. An oracle that is wrong would make every other test here say
+// the wrong thing, and it would not show.
+#[test]
+fn at_06_01_the_oracles_know_the_exact_answers() {
+    let cube = |h: f64| Shape::cuboid([h, h, h]);
+    let at = |s: &Shape, p: V3, q: Q4| Placed::new(s.clone(), p, q);
+    let near = |x: f64, want: f64| assert!((x - want).abs() < 1e-7, "{x} is not {want}");
+    let turned = |axis: V3, degrees: f64| qexp(scale(axis, degrees.to_radians()));
+    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
+
+    // Two unit cubes side by side: the gap, and that the closest pair is not one pair.
+    let a = at(&cube(0.5), [0.0; 3], IDENTITY_Q);
+    let g = gap(&a, &at(&cube(0.5), [1.25, 0.25, 0.0], IDENTITY_Q));
+    near(g.distance, 0.25);
+    assert!(!g.unique);
+    // Corner to corner: a space diagonal of 1/4, 1/4, 1/4.
+    let g = gap(&a, &at(&cube(0.5), [1.25, 1.25, 1.25], IDENTITY_Q));
+    near(g.distance, 0.25 * 3f64.sqrt());
+    assert!(g.unique);
+    near(norm(sub(g.on_a, [0.5; 3])), 0.0);
+    near(norm(sub(g.on_b, [0.75; 3])), 0.0);
+    // Edge to edge, crossed: one cube turned by 45 degrees about X, the other about Z; the edges
+    // stand out by the half diagonal.
+    let half_diagonal = 0.5 * 2f64.sqrt();
+    let (p, q) = (
+        at(&cube(0.5), [0.0; 3], turned(x, 45.0)),
+        at(&cube(0.5), [0.0, 2.0, 0.0], turned(z, 45.0)),
+    );
+    let g = gap(&p, &q);
+    near(g.distance, 2.0 - 2.0 * half_diagonal);
+    assert!(g.unique);
+    near(norm(sub(g.on_a, [0.0, half_diagonal, 0.0])), 0.0);
+    // The same two, pushed into each other by 0.1: the least depth is along Y.
+    let q = at(
+        &cube(0.5),
+        [0.0, 2.0 * half_diagonal - 0.1, 0.0],
+        turned(z, 45.0),
+    );
+    let o = overlap(&p, &q).expect("they overlap");
+    near(o.depth, 0.1);
+    assert!(o.unique && angle(o.normals[0], y) < 1e-6);
+    // Two cubes 0.25 into each other along X.
+    let o = overlap(&a, &at(&cube(0.5), [0.75, 0.125, 0.0], IDENTITY_Q)).expect("they overlap");
+    near(o.depth, 0.25);
+    assert!(o.unique && angle(o.normals[0], x) < 1e-9);
+    // A small cube in the middle of a large one: six ways out, all as long.
+    let o = overlap(&a, &at(&cube(0.125), [0.0; 3], IDENTITY_Q)).expect("it is inside");
+    near(o.depth, 0.625);
+    assert!(!o.unique && o.normals.len() >= 6);
+    // A small one at one side of it: one way out.
+    let o = overlap(&a, &at(&cube(0.125), [0.0, -0.25, 0.0], IDENTITY_Q)).expect("it is inside");
+    near(o.depth, 0.375);
+    assert!(o.unique && angle(o.normals[0], scale(y, -1.0)) < 1e-9);
+    // Just touching is overlapping by 0.
+    let o = overlap(&a, &at(&cube(0.5), [1.0, 0.0, 0.0], IDENTITY_Q)).expect("they touch");
+    assert_eq!(o.depth, 0.0);
+
+    // Round shapes against a cube: over a face, at an edge, at a corner, inside.
+    let ball = Shape::sphere(0.25);
+    near(
+        gap(&a, &at(&ball, [0.0, 1.0, 0.0], IDENTITY_Q)).distance,
+        0.25,
+    );
+    let g = gap(&a, &at(&ball, [1.0, 1.0, 0.0], IDENTITY_Q));
+    near(g.distance, half_diagonal - 0.25);
+    let g = gap(&a, &at(&ball, [1.0, 1.0, 1.0], IDENTITY_Q));
+    near(g.distance, 0.5 * 3f64.sqrt() - 0.25);
+    let o = overlap(&a, &at(&ball, [0.625, 0.625, 0.0], IDENTITY_Q)).expect("they overlap");
+    near(o.depth, 0.25 - 0.125 * 2f64.sqrt());
+    assert!(angle(o.normals[0], unit([1.0, 1.0, 0.0])) < 1e-6);
+    let o = overlap(&a, &at(&ball, [0.0, 0.0, 0.375], IDENTITY_Q)).expect("it cuts in");
+    near(o.depth, 0.25 + 0.125);
+    let rod = Shape::capsule(0.5, 0.125);
+    // Its axis along Y beside the cube; lying over it along X; and through the middle of it.
+    near(
+        gap(&a, &at(&rod, [1.0, 0.0, 0.0], IDENTITY_Q)).distance,
+        0.375,
+    );
+    let lying = at(&rod, [0.0, 0.75, 0.0], turned(z, 90.0));
+    let g = gap(&a, &lying);
+    near(g.distance, 0.125);
+    assert!(!g.unique);
+    let o = overlap(&a, &at(&rod, [0.0, 0.0, 0.25], turned(z, 90.0))).expect("it cuts in");
+    near(o.depth, 0.25 + 0.125);
+    // Two crossed rods, and two that meet end to end.
+    let g = gap(
+        &at(&rod, [0.0; 3], IDENTITY_Q),
+        &at(&rod, [0.5, 0.0, 0.0], turned(x, 90.0)),
+    );
+    near(g.distance, 0.25);
+    assert!(g.unique);
+    let g = gap(
+        &at(&rod, [0.0; 3], IDENTITY_Q),
+        &at(&rod, [0.0, 2.0, 0.0], IDENTITY_Q),
+    );
+    near(g.distance, 0.75);
+
+    // The contact polygon of two unit squares, one turned by 45 degrees: a regular octagon. No
+    // four points cover more than 1/sqrt(2) of it (docs/phases/phase-06/PLAN.md, "Unclear").
+    let top = at(&cube(0.5), [0.0, 1.0, 0.0], turned(y, 45.0));
+    let (up, _) = face_along(&a, y).expect("a face");
+    let r = region((&a, up), (&top, faces_against(&top, y)[0]), 0.02).expect("they lie over");
+    assert_eq!(r.corners.len(), 8);
+    near(r.area(), 2.0 * 2f64.sqrt() - 2.0);
+    near(r.best_four() / r.area(), 0.5f64.sqrt());
+
+    // The distance oracle against itself without its shortcuts, and against the overlap checker:
+    // no gap along any direction is wider than the distance, and the gap along the line between
+    // the closest points is the distance.
+    let found = on_all_processors(kind_pairs().len(), |k| {
+        let mut rng = Rng::new(seeds()[0], 0x0601_0000 + k as u64);
+        let mut apart = 0;
+        for index in 0..60 {
+            let case = [Case::Apart, Case::Needles, Case::ParallelEdges][index % 3];
+            let (a, b) = pair(&mut rng, kind_pairs()[k], case, index);
+            if overlap(&a, &b).is_some() {
+                assert!(gap(&a, &b).distance < 1e-9, "{a:?} {b:?}");
+                continue;
+            }
+            apart += 1;
+            let (g, all) = (gap(&a, &b), gap_skipping_nothing(&a, &b));
+            assert_eq!(
+                (g.distance, g.unique),
+                (all.distance, all.unique),
+                "{a:?} {b:?}"
+            );
+            // Between points this near each other the direction is made of rounding.
+            if g.distance > 1e-6 {
+                let n = scale(sub(g.on_b, g.on_a), 1.0 / g.distance);
+                let along = -overlap_along(&a, &b, n);
+                assert!(
+                    (along - g.distance).abs() < 1e-6 * (1.0 + g.distance),
+                    "{along} {g:?}"
+                );
+            }
+        }
+        apart
+    });
+    assert!(
+        found.iter().all(|n| *n > 20),
+        "too few pairs apart: {found:?}"
+    );
+}
+
+// AT-06-01 (G6.1). Every pair of shapes against the oracles.
+// Catches: a ball or an axis-aligned box used as the shape; a normal that points the wrong way; a
+// missed edge-edge direction, also of edges that are only nearly parallel (the depth is then too
+// large); a contact that is lost at the margin or made beyond it; a contact point that is on
+// neither shape; a search that gives up and says "apart".
+// Negative check (N-oracle): the model that takes a ball around each shape goes through the same
+// rule, and the rule must refuse it for every pair of kinds but two spheres, for which the model
+// is right.
+#[test]
+fn at_06_01_every_pair_against_the_oracle() {
+    let jobs = jobs();
+    let tallies = on_all_processors(jobs.len(), |k| {
+        let kinds = kind_pairs()[jobs[k].1];
+        let case = CASES[jobs[k].2];
+        let mut tally = Tally::default();
+        for (index, (a, b)) in pairs_of(jobs[k]).into_iter().enumerate() {
+            let at = format!("seed {:#x}, {kinds:?}, {case:?}, pair {index}", jobs[k].0);
+            let (truth, margin) = (truth(&a, &b), margin_of(index));
+            tally.count(&truth, margin);
+            let got = ask(&Pair::new(&a, &b), &a, &b, margin);
+            if let Err(wrong) = judge((&a, &b), &truth, margin, &got, &LIMITS, 0.0) {
+                panic!("{at}: {wrong}\n{a:?}\n{b:?}");
+            }
+            let model = balls(&a, &b, margin);
+            let refused = judge((&a, &b), &truth, margin, &model, &LIMITS, 0.0).is_err();
+            tally.balls_refused += usize::from(refused);
+        }
+        tally
+    });
+    println!("AT-06-01: {:?}", Tally::sum(&tallies));
+    for (k, kinds) in kind_pairs().into_iter().enumerate() {
+        let own: Vec<Tally> = tallies
+            .iter()
+            .zip(&jobs)
+            .filter(|(_, job)| job.1 == k)
+            .map(|(t, _)| *t)
+            .collect();
+        let t = Tally::sum(&own);
+        println!("  {kinds:?}: {t:?}");
+        assert!(
+            t.overlapping * 5 > t.pairs && (t.pairs - t.overlapping) * 5 > t.pairs,
+            "{kinds:?}: too few pairs overlap, or too few are apart: {t:?}"
+        );
+        assert!(
+            t.no_one_direction * 3 < t.overlapping,
+            "{kinds:?}: the normal of too many pairs is not judged: {t:?}"
+        );
+        let two_spheres = kinds == (Kind::Sphere, Kind::Sphere);
+        assert!(
+            if two_spheres {
+                t.balls_refused == 0
+            } else {
+                t.balls_refused * 2 > t.pairs
+            },
+            "N-oracle, {kinds:?}: the model of balls: {t:?}"
+        );
+    }
+}
+
+// AT-06-01, a special case: a capsule whose cylinder has no length is the sphere of its radius
+// (`docs/spec/MATH.md` 6.1; the user's decision, `docs/DECISIONS.md` D-058, F8). The two get the same
+// pose, so every bit of the four answers must be the same, for each kind of the other shape and both
+// orders. What the sphere's answers are is held to the oracles above.
+// Catches: a division by the length of the axis; a capsule of that kind that touches nothing; two
+// points at one place.
+// Negative check (N-oracle): the same capsule with a cylinder of a hundredth of its radius goes
+// through the same rule. It must be refused every time that the oracle's own distance or depth of the
+// two is another one, and that is so for most pairs. (Where a sphere touches the side of the capsule, or
+// two centres are one place, the longer one rightly has the same answer.)
+#[test]
+fn at_06_01_a_capsule_with_no_cylinder_is_a_sphere() {
+    /// Pairs of one kind, one order and one case, for each seed.
+    const PAIRS: usize = 10;
+    let mut jobs = Vec::new();
+    for seed in seeds() {
+        for kind in 0..KINDS.len() {
+            jobs.extend([false, true].map(|turned| (seed, kind, turned)));
+        }
+    }
+    let found = on_all_processors(jobs.len(), |k| {
+        let (seed, kind, turned) = jobs[k];
+        let mut rng = Rng::new(
+            seed,
+            0x0601_0008 << 32 | (kind << 1 | usize::from(turned)) as u64,
+        );
+        let (mut touching, mut hits_of_casts, mut refused, mut told_apart) = (0, 0, 0, 0);
+        for (case, index) in CASES.iter().flat_map(|c| (0..PAIRS).map(move |k| (*c, k))) {
+            let (ball, other) = pair(&mut rng, (Kind::Sphere, KINDS[kind]), case, index);
+            let radius = ball.radius();
+            let capsule = |half: f64| Placed {
+                shape: Shape::capsule(half, radius),
+                ..ball.clone()
+            };
+            let margin = margin_of(index);
+            let motion = v3_to_f32(scale(rng.unit_vec(), rng.log_range(0.01, 100.0)));
+            let all = |round: &Placed| {
+                let engine = if turned {
+                    Pair::new(&other, round)
+                } else {
+                    Pair::new(round, &other)
+                };
+                let mut hits = LimitHits::default();
+                (
+                    engine.distance(&mut hits),
+                    engine.penetration(&mut hits),
+                    engine.contact(margin, &mut hits),
+                    engine.cast(motion, &mut hits),
+                    hits,
+                )
+            };
+            let (want, got) = (all(&ball), all(&capsule(0.0)));
+            assert!(
+                want == got,
+                "seed {seed:#x}, {:?}, {case:?}, pair {index}, the round one is {}: the sphere\n\
+                 {want:?}\nthe capsule\n{got:?}\n{ball:?}\n{other:?}",
+                KINDS[kind],
+                if turned { "second" } else { "first" }
+            );
+            touching += usize::from(want.2.count > 0);
+            hits_of_casts += usize::from(want.3.status == CastStatus::Hit);
+            let long = capsule(0.01 * radius);
+            let is_refused = want != all(&long);
+            refused += usize::from(is_refused);
+            // The gap, or the depth below zero. The answers are `f32`, so a difference of a few of its
+            // steps need not show in them.
+            let [short, longer] = [&ball, &long].map(|round| match truth(round, &other) {
+                Truth::Apart(gap) => gap,
+                Truth::Overlapping { depth, .. } => -depth,
+            });
+            if (short - longer).abs() > 4.0 * ulp32(short) {
+                told_apart += 1;
+                assert!(
+                    is_refused,
+                    "N-oracle: seed {seed:#x}, {:?}, {case:?}, pair {index}: a longer capsule passes, \
+                     but the oracle says {short} and {longer}\n{ball:?}\n{other:?}",
+                    KINDS[kind]
+                );
+            }
+        }
+        (touching, hits_of_casts, refused, told_apart)
+    });
+    let each = CASES.len() * PAIRS;
+    println!(
+        "AT-06-01, capsules with no cylinder: of {each}: [touch, hit, refused, told apart] {found:?}"
+    );
+    for (touching, hits_of_casts, refused, told_apart) in found {
+        assert!(
+            touching * 3 > each && hits_of_casts * 6 > each && told_apart * 4 > each * 3,
+            "N-oracle: {touching} touch, {hits_of_casts} casts hit, {refused} of {each} refused, \
+             {told_apart} told apart by the oracle"
+        );
+    }
+}
+
+// AT-06-04 (G6.4). The same pairs, moved away from the origin.
+// Catches: contact arithmetic in world coordinates, which loses the small digits far out.
+// Negative check (N-oracle): the least depth of two boxes from `f32` world coordinates is held to
+// the same limit. It must stay inside it 1 m from the origin and break it at 4,000 m.
+#[test]
+fn at_06_04_far_from_the_origin() {
+    const PLACES: [f64; 4] = [1.0, 100.0, 1_000.0, 4_000.0];
+    let jobs = jobs();
+    on_all_processors(jobs.len(), |k| {
+        let kinds = kind_pairs()[jobs[k].1];
+        let mut rng = generator(jobs[k], 0x0604);
+        let case = CASES[jobs[k].2];
+        for (index, (a, b)) in pairs_of(jobs[k]).into_iter().enumerate() {
+            let margin = margin_of(index);
+            let home = ask(&Pair::new(&a, &b), &a, &b, margin);
+            let away = rng.unit_vec();
+            for away_by in PLACES {
+                let shift = scale(away, away_by);
+                let (a, b) = (a.moved(IDENTITY_Q, shift), b.moved(IDENTITY_Q, shift));
+                // ACCEPTANCE.md, AT-06-04: "4 ulp(distance from origin) + the AT-06-01 tolerance".
+                let more = 4.0 * ulp32(away_by);
+                let at = format!(
+                    "seed {:#x}, {kinds:?}, {case:?}, pair {index}, {away_by} m away",
+                    jobs[k].0
+                );
+                let truth = truth(&a, &b);
+                let got = ask(&Pair::new(&a, &b), &a, &b, margin);
+                if let Err(wrong) = judge((&a, &b), &truth, margin, &got, &LIMITS, more) {
+                    panic!("{at}: {wrong}\n{a:?}\n{b:?}");
+                }
+                let signed = |x: &Answer| x.depth.map_or(x.distance, |d| -d.0);
+                let (here, there) = (signed(&home), signed(&got));
+                assert!(
+                    (here - there).abs() <= 2.0 * LIMITS.of(here) + more,
+                    "{at}: {there} where the same pair at the origin gives {here}"
+                );
+            }
+        }
+    });
+    // The model, on pairs of boxes that overlap a little.
+    let refused = on_all_processors(seeds().len(), |k| {
+        let mut rng = Rng::new(seeds()[k], 0x0604_FFFF);
+        let mut wrong = [0; 2];
+        for index in 0..1_000 {
+            let (a, b) = pair(&mut rng, (Kind::Box, Kind::Box), Case::Shallow, index);
+            let away = rng.unit_vec();
+            for (count, away_by) in wrong.iter_mut().zip([PLACES[0], PLACES[3]]) {
+                let shift = scale(away, away_by);
+                let (a, b) = (a.moved(IDENTITY_Q, shift), b.moved(IDENTITY_Q, shift));
+                if let Some(o) = overlap(&a, &b) {
+                    let least = (o.depth, &o.normals[..], o.unique);
+                    let more = 4.0 * ulp32(away_by);
+                    let model = boxes_in_world_f32(&a, &b);
+                    let right = depth_is_right((&a, &b), least, model, &LIMITS, more);
+                    *count += usize::from(right.is_err());
+                }
+            }
+        }
+        wrong
+    });
+    println!(
+        "AT-06-04: of 1,000 pairs of boxes, those a model in f32 world coordinates gets wrong"
+    );
+    println!("  1 m and 4,000 m from the origin, for each seed: {refused:?}");
+    assert!(
+        refused.iter().all(|wrong| wrong[0] == 0 && wrong[1] > 0),
+        "N-oracle: {refused:?}"
+    );
+}
+
+/// Two degrees: a face that leans by less from the contact normal may give the contact points.
+const LEANING: f64 = 0.035;
+
+/// Whether the oracles say that the contact points of a pair are one set of points: one least
+/// direction, and a contact polygon with no more corners than a contact has points. Where a choice
+/// is left, two right answers may choose differently, and only depth, normal and the points' own
+/// rules are compared.
+fn one_answer(a: &Placed, b: &Placed, margin: f64, slack: f64) -> bool {
+    let Some(o) = overlap(a, b) else {
+        return false;
+    };
+    if o.steady <= slack {
+        return false;
+    }
+    // Round shapes: the closest points of the centres or axes.
+    if let Some(core) = core_distance(a, b)
+        && !core.unique
+    {
+        return false;
+    }
+    let n = o.normals[0];
+    let mut faces = 0;
+    for (own, other, n) in [(a, b, n), (b, a, scale(n, -1.0))] {
+        let Some((face, off)) = face_along(own, n) else {
+            continue;
+        };
+        // A face that leans a little from an edge direction has points inside the margin too.
+        if off > LEANING {
+            continue;
+        }
+        faces += usize::from(off <= 1e-6);
+        // Which face of the other shape meets it is a choice where several share the lowest
+        // corner. None of them may give more points than a contact holds.
+        for against in faces_against(other, n) {
+            if region((own, face), (other, against), margin).is_some_and(|r| r.corners.len() > 4) {
+                return false;
+            }
+        }
+    }
+    // Two polytopes that meet edge on edge: one point, unless a face is so nearly as good that it
+    // may be taken instead.
+    let polytopes = a.shape.poly().is_some() && b.shape.poly().is_some();
+    let room = FACE_SHARE * o.depth + FACE_LENGTH + LIMITS.of(o.depth);
+    let mut normals = Vec::new();
+    for (shape, sign) in [(a, 1.0), (b, -1.0)] {
+        if let Some(poly) = shape.shape.poly() {
+            normals.extend(
+                poly.faces
+                    .iter()
+                    .map(|f| scale(mat_vec(shape.rot, f.normal), sign)),
+            );
+        }
+    }
+    if faces > 0 || !polytopes {
+        return true;
+    }
+    normals
+        .iter()
+        .all(|n| overlap_along(a, b, *n) > o.depth + room)
+        && cross_clearly(a, b, n, slack)
+}
+
+/// Whether `slack` cannot turn the least direction `n` itself: it is the normal of a face, or that
+/// of two edges that are not nearly parallel. (Round shapes: `Overlap::steady`.)
+fn steady_normal(a: &Placed, b: &Placed, n: V3, slack: f64) -> bool {
+    let polytopes = a.shape.poly().is_some() && b.shape.poly().is_some();
+    let of_a_face = [(a, n), (b, scale(n, -1.0))]
+        .iter()
+        .any(|(p, n)| face_along(p, *n).is_some_and(|(_, off)| off < 1e-6));
+    !polytopes || of_a_face || cross_clearly(a, b, n, slack)
+}
+
+/// Whether the two outermost edges along `n` cross at an angle at which `slack` does not move the
+/// place where they cross by more than `POINT`. Between nearly parallel edges the last bit of a
+/// pose moves it by centimetres; depth and normal hardly change.
+fn cross_clearly(a: &Placed, b: &Placed, n: V3, slack: f64) -> bool {
+    let outermost = |p: &Placed, n: V3| -> Vec<V3> {
+        let Some(poly) = p.shape.poly() else {
+            return Vec::new();
+        };
+        let at: Vec<V3> = poly.corners.iter().map(|c| p.to_world(*c)).collect();
+        let top = at
+            .iter()
+            .map(|c| dot(*c, n))
+            .fold(f64::NEG_INFINITY, f64::max);
+        let on_top = |k: &usize| dot(at[*k], n) > top - 1e-7;
+        let edges = poly.edges.iter().filter(|e| e.iter().all(on_top));
+        edges.map(|[u, v]| unit(sub(at[*v], at[*u]))).collect()
+    };
+    match (&outermost(a, n)[..], &outermost(b, scale(n, -1.0))[..]) {
+        ([u], [v]) => slack <= POINT * norm(cross(*u, *v)),
+        _ => false,
+    }
+}
+
+/// Whether two answers say the same: depth and normal, and the points where they are one set.
+fn same(
+    a: &Answer,
+    b: &Answer,
+    (unique, one_set): (bool, bool),
+    margin: f64,
+    more: f64,
+) -> Result<(), String> {
+    let near = |x: f64, y: f64| (x - y).abs() <= LIMITS.of(x) + more;
+    if !near(a.distance, b.distance) {
+        return Err(format!(
+            "the distances are {} and {}",
+            a.distance, b.distance
+        ));
+    }
+    match (a.depth, b.depth) {
+        (None, None) => {}
+        (Some((d, n)), Some((e, m))) => {
+            if !near(d, e) {
+                return Err(format!("the depths are {d} and {e}"));
+            }
+            if unique && angle(n, m) > NORMAL {
+                return Err(format!("the directions of the depth are {n:?} and {m:?}"));
+            }
+        }
+        (Some((d, _)), None) | (None, Some((d, _))) if d <= LENGTH + more => {}
+        _ => return Err("one says apart and one says overlapping".into()),
+    }
+    if one_set {
+        if angle(a.normal, b.normal) > NORMAL {
+            return Err(format!(
+                "the contact normals are {:?} and {:?}",
+                a.normal, b.normal
+            ));
+        }
+        // Rounding decides whether a point right at the margin is one.
+        let at_the_margin = |p: &Touching| p.separation > margin - LIMITS.of(margin) - more;
+        let matched = |p: &Touching, all: &[Touching]| {
+            at_the_margin(p)
+                || all.iter().any(|q| {
+                    norm(sub(p.on_a, q.on_a)) <= POINT + more
+                        && norm(sub(p.on_b, q.on_b)) <= POINT + more
+                        && near(p.separation, q.separation)
+                })
+        };
+        let all = a.points.iter().all(|p| matched(p, &b.points))
+            && b.points.iter().all(|p| matched(p, &a.points));
+        if !all {
+            return Err("the contact points are not the same".into());
+        }
+    }
+    Ok(())
+}
+
+// AT-06-06. Each pair again with the shapes swapped, and again with both moved by one rotation and
+// one shift.
+// Catches: a code path for (A, B) that differs from the one for (B, A), such as a normal that is
+// not turned round; anything that depends on the world's axes.
+// Negative check: N-mutation at the gate review (the normal turned round in one swapped path).
+// Here, every time: the rule must refuse the swapped answer if its normal is not turned back.
+#[test]
+fn at_06_06_swapped_and_moved_together() {
+    let jobs = jobs();
+    let compared = on_all_processors(jobs.len(), |k| {
+        let kinds = kind_pairs()[jobs[k].1];
+        let mut rng = generator(jobs[k], 0x0606);
+        let (mut sets, mut unturned_refused) = (0, 0);
+        let case = CASES[jobs[k].2];
+        for (index, (a, b)) in pairs_of(jobs[k]).into_iter().enumerate() {
+            let margin = margin_of(index);
+            let at = format!("seed {:#x}, {kinds:?}, {case:?}, pair {index}", jobs[k].0);
+            let (turn, shift) = (rng.quat(), scale(rng.unit_vec(), rng.range(0.0, 10.0)));
+            let (c, d) = (a.moved(turn, shift), b.moved(turn, shift));
+            // "4 ulp of the largest coordinate, plus the AT-06-01 tolerance".
+            let far = max_abs(a.pos).max(max_abs(b.pos));
+            let more = 4.0 * ulp32(far);
+            let more_moved = 4.0 * ulp32(far.max(max_abs(c.pos)).max(max_abs(d.pos)));
+            // The moved pose is rounded to `f32` again: its position, and its rotation on the
+            // length of the shape. Where that could make another direction the least, only the
+            // depth and the rules of AT-06-01 are left to compare.
+            let slack = more_moved + 4.0 * ulp32(LARGEST);
+            let truth = truth(&a, &b);
+            let unique = overlap(&a, &b)
+                .is_some_and(|o| o.steady > slack && steady_normal(&a, &b, o.normals[0], slack));
+            let one_set = one_answer(&a, &b, margin, slack);
+            sets += usize::from(one_set);
+            let first = ask(&Pair::new(&a, &b), &a, &b, margin);
+
+            let swapped = ask(&Pair::new(&b, &a), &b, &a, margin);
+            let turned = Answer {
+                distance: swapped.distance,
+                depth: swapped.depth.map(|(d, n)| (d, scale(n, -1.0))),
+                normal: scale(swapped.normal, -1.0),
+                points: swapped
+                    .points
+                    .iter()
+                    .map(|p| Touching {
+                        on_a: p.on_b,
+                        on_b: p.on_a,
+                        separation: p.separation,
+                    })
+                    .collect(),
+            };
+            judge((&a, &b), &truth, margin, &turned, &LIMITS, more)
+                .and_then(|()| same(&first, &turned, (unique, one_set), margin, more))
+                .unwrap_or_else(|wrong| panic!("{at}, swapped: {wrong}\n{a:?}\n{b:?}"));
+            if unique
+                && let Some((d, n)) = turned.depth
+                && d > 1e-3
+            {
+                let unturned = Answer {
+                    depth: Some((d, scale(n, -1.0))),
+                    ..turned.clone()
+                };
+                let refused = same(&first, &unturned, (unique, one_set), margin, more).is_err();
+                assert!(
+                    refused,
+                    "{at}: N-oracle: a normal that is not turned back passes"
+                );
+                unturned_refused += 1;
+            }
+
+            let more = more_moved;
+            let moved = ask(&Pair::new(&c, &d), &c, &d, margin);
+            let truth = p06::judge::truth(&c, &d);
+            // Back to where the first pair is.
+            let home = qconj(qnormalize(turn));
+            let point = |p: V3| qrot(home, sub(p, shift));
+            let back = Answer {
+                distance: moved.distance,
+                depth: moved.depth.map(|(d, n)| (d, qrot(home, n))),
+                normal: qrot(home, moved.normal),
+                points: moved
+                    .points
+                    .iter()
+                    .map(|p| Touching {
+                        on_a: point(p.on_a),
+                        on_b: point(p.on_b),
+                        separation: p.separation,
+                    })
+                    .collect(),
+            };
+            judge((&c, &d), &truth, margin, &moved, &LIMITS, more)
+                .and_then(|()| same(&first, &back, (unique, one_set), margin, more))
+                .unwrap_or_else(|wrong| panic!("{at}, moved together: {wrong}\n{a:?}\n{b:?}"));
+        }
+        (sets, unturned_refused)
+    });
+    let sets: usize = compared.iter().map(|c| c.0).sum();
+    let unturned: usize = compared.iter().map(|c| c.1).sum();
+    println!("AT-06-06: {sets} pairs whose points were compared one by one, {unturned} unturned");
+    assert!(sets > jobs.len() * EACH / 10 && unturned > jobs.len() * EACH / 10);
+}
+
+/// The places at which the points of a pair are looked at in both orders: where the pair is, and as
+/// often again after a slide and a turn about the contact normal.
+const LOOKS: usize = 8;
+
+/// What the IDs of the points of two shapes are in the one order and in the other.
+#[derive(Default)]
+struct Names {
+    /// The points found at one place in both orders: the ID in (A, B) and that in (B, A).
+    both: Vec<(u32, u32)>,
+    /// The same with the points of (B, A) numbered by their place in the array.
+    by_place: Vec<(u32, u32)>,
+}
+
+impl Names {
+    /// How many of the points have an ID that also stands for another place: of all that share an
+    /// ID in one of the two orders, all but the most common pair.
+    fn wrong(pairs: &[(u32, u32)]) -> usize {
+        let times = |p: &(u32, u32)| pairs.iter().filter(|q| *q == p).count();
+        let most = |p: &&(u32, u32)| {
+            let rivals = pairs.iter().filter(|q| (q.0 == p.0) != (q.1 == p.1));
+            rivals.map(times).max().is_some_and(|n| n >= times(p))
+        };
+        pairs.iter().filter(most).count()
+    }
+}
+
+// AT-06-06, the IDs (the user's decision, `docs/DECISIONS.md` D-058, F4). An ID is a name: what it is
+// may differ between (A, B) and (B, A), but two points that have one name in the one order have one
+// name in the other too. So over several places of the same two shapes, each name of the one order
+// goes with one name of the other. A solver that finds last tick's impulse by the ID depends on it.
+// Catches: IDs that are names in one order of two kinds and numbers of an array in the other.
+// Negative check (N-oracle): the engine's own points, but in (B, A) numbered by their place in the
+// array, go through the same rule, and it must refuse them for every pair of two polytopes.
+#[test]
+fn at_06_06_ids_name_the_same_places_in_both_orders() {
+    /// The share of points whose name may go with two. Reason: where a corner lies on an edge to
+    /// the last bit, the point there is the corner in the one order and the crossing in the other.
+    const MAY_DIFFER: f64 = 0.02;
+    let jobs = jobs();
+    let found = on_all_processors(jobs.len(), |k| {
+        let kinds = kind_pairs()[jobs[k].1];
+        let mut rng = generator(jobs[k], 0x0616);
+        // Points looked at, found in both orders, named two ways, and the same numbered by place.
+        let mut tally = [0usize; 4];
+        for (index, (a, b)) in pairs_of(jobs[k]).into_iter().enumerate() {
+            let margin = margin_of(index);
+            let table = Table::new([&a.shape, &b.shape].into_iter());
+            let ask = |a: &Placed, b: &Placed| {
+                let mut hits = LimitHits::default();
+                let contact = table.pair(a, b).contact(margin, &mut hits);
+                (v3(contact.normal), points(&contact, a, b))
+            };
+            let n = ask(&a, &b).0;
+            let least = a.ball().1.min(b.ball().1);
+            let mut names = Names::default();
+            for look in 0..LOOKS {
+                let b = if look == 0 {
+                    b.clone()
+                } else {
+                    let slide = scale(cross(n, rng.unit_vec()), 0.3 * least * rng.unit());
+                    let turn = qexp(scale(n, rng.range(-0.5, 0.5)));
+                    let rot = qmul(turn, q4_of(b.rot32));
+                    let to = Placed::new(b.shape.clone(), add(b.pos, slide), rot);
+                    // As deep as before, along the normal.
+                    let deeper = overlap_along(&a, &to, n) - overlap_along(&a, &b, n);
+                    Placed::new(to.shape, add(to.pos, scale(n, deeper)), rot)
+                };
+                let ((_, one), (_, other)) = (ask(&a, &b), ask(&b, &a));
+                for all in [&one, &other] {
+                    for (i, p) in all.iter().enumerate() {
+                        let twice = all[..i].iter().any(|q| q.feature == p.feature);
+                        assert!(!twice, "{kinds:?}: two points with one ID: {all:?}");
+                    }
+                }
+                tally[0] += one.len();
+                for p in &one {
+                    // The point of the other order at the same place, if there is one and no
+                    // second one near it.
+                    let far = |q: &p06::engine::Point| {
+                        norm(sub(q.on_b, p.on_a)).max(norm(sub(q.on_a, p.on_b)))
+                    };
+                    let mut near: Vec<(f64, usize)> =
+                        other.iter().map(far).zip(0..other.len()).collect();
+                    near.sort_by(|x, y| x.0.total_cmp(&y.0));
+                    let [first, rest @ ..] = &near[..] else {
+                        continue;
+                    };
+                    let alone = |q: &p06::engine::Point| norm(sub(q.on_a, p.on_a)) > 10.0 * POINT;
+                    if first.0 <= POINT
+                        && rest.first().is_none_or(|second| second.0 > 10.0 * POINT)
+                        && one.iter().filter(|q| !alone(q)).count() == 1
+                    {
+                        names.both.push((p.feature, other[first.1].feature));
+                        names.by_place.push((p.feature, first.1 as u32));
+                    }
+                }
+            }
+            tally[1] += names.both.len();
+            tally[2] += Names::wrong(&names.both);
+            tally[3] += Names::wrong(&names.by_place);
+        }
+        tally
+    });
+    for (number, kinds) in kind_pairs().into_iter().enumerate() {
+        let own = found.iter().zip(&jobs).filter(|(_, job)| job.1 == number);
+        let [looked, matched, wrong, by_place] =
+            own.fold([0; 4], |sum, (t, _)| [0, 1, 2, 3].map(|k| sum[k] + t[k]));
+        println!(
+            "AT-06-06, IDs, {kinds:?}: {looked} points, {matched} at one place in both orders, \
+             {wrong} with a name that goes with two; numbered by place: {by_place}"
+        );
+        let share = |n: usize| n as f64 / matched as f64;
+        assert!(
+            matched * 10 > looked * 7 && matched > 1_000,
+            "{kinds:?}: too few points are at one place in both orders: {matched} of {looked}"
+        );
+        assert!(
+            share(wrong) <= MAY_DIFFER,
+            "{kinds:?}: the IDs of (A, B) and (B, A) do not name the same places: {wrong} of \
+             {matched}"
+        );
+        // A capsule has two points at most, and the place of each is the end it is at.
+        let polytopes = [Kind::Box, Kind::Hull];
+        if polytopes.contains(&kinds.0) && polytopes.contains(&kinds.1) {
+            assert!(
+                share(by_place) > 2.0 * MAY_DIFFER,
+                "{kinds:?}: N-oracle: IDs by the place in the array pass: {by_place} of {matched}"
+            );
+        }
+    }
+}
diff --git a/acceptance/tests/p06_queries.rs b/acceptance/tests/p06_queries.rs
new file mode 100644
index 0000000..1337f67
--- /dev/null
+++ b/acceptance/tests/p06_queries.rs
@@ -0,0 +1,419 @@
+//! AT-04-03 for a capsule and a hull as the query volume of `World::overlap` (gate item G4.3; the user's
+//! decisions `docs/DECISIONS.md` D-042, point 4, D-057, point 4, and D-058): "the same set for overlap
+//! queries" as "a brute-force test of every shape". The rules for bad arguments are AT-04-06's, in
+//! `p04_queries.rs` (`docs/phases/phase-06/P06-queries.patch`).
+//!
+//! The scenes are those of AT-04-01, queried between ticks, as in `p04_queries.rs`, which does the
+//! same for balls and boxes. The oracle is another one: `support/p06_distance.rs` and
+//! `support/p06_overlap.rs`, the exact distance and the exact depth of the volume and of every
+//! shape in `f64`, no tree and no boxes. The two share no code with the engine.
+//!
+//! Tolerance: AT-04-03's, "1e-4 relative + 1e-5 m. Reason: the engine works in `f32` and the oracle in
+//! `f64`", taken on the larger of the two sizes: a shape that is farther from the volume than this
+//! must not be reported, one that is deeper in it than this must be, and between the two it may.
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p04.rs"]
+mod p04;
+#[path = "support/p06.rs"]
+mod p06;
+
+use p03::num::*;
+use p03::rng::{Rng, seeds};
+use p03::scenes as base;
+use p04::geom::Solid;
+use p04::query::{self, Filter, OverlapTruth, QueryShape, Volume};
+use p04::scene::{self, Book, HullAsset, Scene};
+use p04::stored;
+use p06::distance::gap;
+use p06::on_all_processors;
+use p06::overlap::overlap;
+use p06::shapes::{Kind, Placed, Shape, overlap_along};
+use phys_world::{PhysError, Quat, QueryFilter, ShapeHandle, ShapeKind, Vec3, World};
+use std::sync::Arc;
+
+/// AT-04-01: "300 ticks".
+const TICKS: u64 = 300;
+/// The queries of a scene are asked at this many moments of its run, evenly spread.
+const MOMENTS: u64 = 20;
+/// Capsules and hulls in turn, as many as AT-04-03 has "query boxes and spheres per scene".
+const QUERIES: usize = 10_000;
+/// While fewer than one volume in so many has a shape in it, the next is put on one. A scene can be
+/// ten shapes far from each other; how many volumes hold one of them was then a matter of the
+/// seed, and a right engine could fail for it.
+const ON_A_SHAPE: usize = 5;
+/// The models of the negative check are tried on every so many'th query.
+const MODELS: usize = 5;
+
+/// A shape of the world, as the Phase 6 oracles take it.
+struct Known {
+    placed: Placed,
+    ball: (V3, f64),
+}
+
+fn known(s: &QueryShape, hulls: &[(HullAsset, Shape)]) -> Known {
+    let shape = match &s.placed.solid {
+        Solid::Sphere { radius } => Shape::sphere(*radius),
+        Solid::Box { half } => Shape::cuboid(*half),
+        Solid::Capsule {
+            half_height,
+            radius,
+        } => Shape::capsule(*half_height, *radius),
+        Solid::Hull(hull) => {
+            let own = hulls.iter().find(|(a, _)| Arc::ptr_eq(&a.oracle, hull));
+            own.expect("a hull of the scene").1.clone()
+        }
+    };
+    // The pose is a product of two and no `f32`; the oracles read only the `f64` numbers.
+    let placed = Placed {
+        shape,
+        pos: s.placed.pos,
+        rot: s.placed.rot,
+        pos32: [f32::NAN; 3],
+        rot32: [f32::NAN; 4],
+    };
+    let ball = placed.ball();
+    Known { placed, ball }
+}
+
+/// The tolerance for two shapes whose balls have these radii.
+fn band(a: f64, b: f64) -> f64 {
+    query::tolerance(2.0 * a.max(b))
+}
+
+/// Whether the two are farther apart than `by` along a direction that is easy to guess. "Yes" is
+/// certain: the distance is never less than the gap along any direction.
+fn plainly_apart(a: &Placed, b: &Placed, by: f64) -> bool {
+    let faces = |p: &Placed| -> Vec<V3> {
+        let faces = p.shape.poly().map_or(&[][..], |poly| &poly.faces);
+        faces.iter().map(|f| mat_vec(p.rot, f.normal)).collect()
+    };
+    let between = sub(b.pos, a.pos);
+    let mut ways = faces(a);
+    ways.extend(faces(b).iter().map(|n| scale(*n, -1.0)));
+    if norm(between) > 0.0 {
+        ways.push(unit(between));
+    }
+    ways.iter().any(|n| overlap_along(a, b, *n) < -by)
+}
+
+/// What the oracle says of one shape: `None` if it must not be reported.
+fn truth_of(volume: &Known, s: &Known, index: u32) -> Option<OverlapTruth> {
+    let b = band(volume.ball.1, s.ball.1);
+    if norm(sub(volume.ball.0, s.ball.0)) > volume.ball.1 + s.ball.1 + b
+        || plainly_apart(&volume.placed, &s.placed, b)
+        || gap(&volume.placed, &s.placed).distance > b
+    {
+        return None;
+    }
+    let depth = overlap(&volume.placed, &s.placed).map(|o| o.depth);
+    Some(OverlapTruth {
+        index,
+        exact: depth.is_some(),
+        must: depth.is_some_and(|d| d > b),
+    })
+}
+
+fn takes(filter: &Filter, s: &QueryShape) -> bool {
+    s.enabled
+        && s.body_id != filter.exclude_body
+        && match s.kind {
+            query::Kind::Static => filter.statics,
+            query::Kind::Kinematic => filter.kinematics,
+            query::Kind::Dynamic => filter.dynamics,
+        }
+}
+
+fn engine_filter(filter: &Filter, book: &Book) -> QueryFilter {
+    let mut out = QueryFilter {
+        statics: filter.statics,
+        kinematics: filter.kinematics,
+        dynamics: filter.dynamics,
+        ..QueryFilter::default()
+    };
+    if filter.exclude_body != 0 {
+        let mut all = book.bodies.iter().map(|b| b.handle);
+        out.exclude_body = all
+            .find(|h| scene::body_id(*h) == filter.exclude_body)
+            .expect("the filter names a body the host does not hold");
+    }
+    out
+}
+
+/// Every shape a volume overlaps, through the two calls a host makes: one with no room, which must
+/// say how many there are, and one with exactly that much room.
+fn overlap_all(
+    world: &World,
+    kind: &ShapeKind,
+    position: Vec3,
+    rotation: Quat,
+    filter: &QueryFilter,
+) -> Vec<ShapeHandle> {
+    let needed = match world.overlap(kind, position, rotation, filter, &mut []) {
+        Ok(0) => return Vec::new(),
+        Err(PhysError::BufferTooSmall { needed }) => needed as usize,
+        other => panic!("overlap of {kind:?} with no room gave {other:?}"),
+    };
+    let mut found = vec![ShapeHandle::NONE; needed];
+    let written = world
+        .overlap(kind, position, rotation, filter, &mut found)
+        .expect("overlap refused a buffer of the size it asked for");
+    assert_eq!(written as usize, needed, "overlap wrote another count");
+    found
+}
+
+/// A volume near a shape or anywhere, by the rule of `query::draw_volume`: a capsule, or the hull
+/// of the scene whose size is nearest.
+fn draw_volume(
+    rng: &mut Rng,
+    made: &Scene,
+    shapes: &[QueryShape],
+    hulls: &[(HullAsset, Shape)],
+    k: usize,
+) -> (Placed, ShapeKind) {
+    let (ball, _) = query::draw_volume(rng, shapes, made.center, made.half, true);
+    let Volume::Sphere { center, radius } = ball else {
+        panic!("a ball was asked for");
+    };
+    let (shape, kind) = if k.is_multiple_of(2) {
+        let r = radius * rng.range(0.1, 1.0);
+        // One in ten is a ball: a capsule with no cylinder part.
+        let straight = if k.is_multiple_of(20) {
+            0.0
+        } else {
+            radius - r
+        };
+        let shape = Shape::capsule(straight, r);
+        let kind = ShapeKind::Capsule {
+            half_height: straight as f32,
+            radius: r as f32,
+        };
+        (shape, kind)
+    } else {
+        let far = |h: &HullAsset| (h.size / (2.0 * radius)).ln().abs();
+        let nearest = hulls
+            .iter()
+            .min_by(|a, b| far(&a.0).total_cmp(&far(&b.0)))
+            .expect("a scene has hulls");
+        let kind = ShapeKind::Hull {
+            asset: nearest.0.id,
+        };
+        (nearest.1.clone(), kind)
+    };
+    (Placed::new(shape, center, rng.quat()), kind)
+}
+
+/// Wrong volumes for the negative check: the box around it in its own axes, the ball around it, and
+/// the volume with its rotation forgotten.
+fn wrong_volumes(volume: &Placed) -> [Placed; 3] {
+    let own = |d: V3| volume.reach(mat_vec(volume.rot, d));
+    let axis = |k: usize| {
+        let mut d = [0.0; 3];
+        d[k] = 1.0;
+        let (high, low) = (own(d), own(scale(d, -1.0)));
+        (0.5 * (high + low), 0.5 * (high - low))
+    };
+    // `reach` is measured from the world's origin; the middle of the box is where the halves meet.
+    let sides = [axis(0), axis(1), axis(2)];
+    let middle = mat_vec(volume.rot, sides.map(|s| s.1));
+    let as_is = |shape: Shape, pos: V3, rot: M3| Placed {
+        shape,
+        pos,
+        rot,
+        pos32: [f32::NAN; 3],
+        rot32: [f32::NAN; 4],
+    };
+    let (at, radius) = volume.ball();
+    let straight = qmat([0.0, 0.0, 0.0, 1.0]);
+    [
+        as_is(Shape::cuboid(sides.map(|s| s.0)), middle, volume.rot),
+        as_is(Shape::sphere(radius), at, straight),
+        as_is(volume.shape.clone(), volume.pos, straight),
+    ]
+}
+
+/// What one scene showed.
+#[derive(Clone, Copy, Default)]
+struct Tally {
+    /// Volumes asked, by capsule and hull; those that a shape must be reported for.
+    asked: [usize; 2],
+    some: [usize; 2],
+    /// Volumes whose filter took no shape of the world at that moment.
+    none_taken: usize,
+    /// Shapes that must be reported, by their kind.
+    by_kind: [usize; 4],
+    /// Capsules with no cylinder part that found something, compared with the ball.
+    balls: usize,
+    /// Queries on which the wrong volumes were tried, and how many of each the rule refused.
+    models: usize,
+    refused: [usize; 3],
+}
+
+fn ask_scene(seed: u64, case: usize, made: &Scene) -> Tally {
+    let mut rng = Rng::new(seed, 0x0604_0300 + case as u64);
+    let mut tally = Tally::default();
+    // Of the points of an asset some lie inside its hull; the oracle takes only corners.
+    let corners = |h: &HullAsset| -> Vec<V3> {
+        let on = |k: &usize| h.oracle.triangles.iter().flatten().any(|c| c == k);
+        let all = (0..h.points.len()).filter(on);
+        all.map(|k| h.points[k]).collect()
+    };
+    let hulls = made.hulls.iter();
+    let hulls: Vec<(HullAsset, Shape)> = hulls
+        .map(|h| (h.clone(), Shape::hull(&corners(h))))
+        .collect();
+    let (mut world, mut book) = made.build(made.pair_capacity());
+    for tick in 1..=TICKS {
+        scene::commands(made, &mut world, &mut book, tick);
+        if tick % (TICKS / MOMENTS) != 0 {
+            base::plain_step(&mut world);
+            continue;
+        }
+        let hash = base::hash_of(&world);
+        let shapes = scene::query_shapes(&stored::read(&base::image_of(&world)), &made.hulls);
+        let all: Vec<Known> = shapes.iter().map(|s| known(s, &hulls)).collect();
+        for _ in 0..QUERIES / MOMENTS as usize {
+            let k = tally.asked[0] + tally.asked[1];
+            let filter = query::draw_filter(&mut rng, &shapes);
+            let (mut placed, kind) = draw_volume(&mut rng, made, &shapes, &hulls, k);
+            let taken = shapes.iter().zip(&all).filter(|(s, _)| takes(&filter, s));
+            let taken: Vec<&Known> = taken.map(|(_, known)| known).collect();
+            tally.none_taken += usize::from(taken.is_empty());
+            let of = usize::from(placed.shape.kind == Kind::Hull);
+            if tally.some[of] * ON_A_SHAPE <= tally.asked[of] && !taken.is_empty() {
+                // Middle on middle; the other volumes are the ones that only just reach a shape.
+                let (middle, _) = taken[rng.int(0, taken.len() as i64 - 1) as usize].ball;
+                let own = sub(placed.pos, placed.ball().0);
+                placed = Placed::new(placed.shape.clone(), add(middle, own), q4_of(placed.rot32));
+            }
+            let volume = Known {
+                ball: placed.ball(),
+                placed,
+            };
+            let sees = |volume: &Known| -> Vec<OverlapTruth> {
+                let taken = shapes.iter().zip(&all).filter(|(s, _)| takes(&filter, s));
+                taken
+                    .filter_map(|(s, known)| truth_of(volume, known, s.index))
+                    .collect()
+            };
+            let truth = sees(&volume);
+            let at = || {
+                format!(
+                    "seed {seed:#x}, scene {case}, tick {tick}, volume {k}: {kind:?} at {:?}, {:?}, \
+                     {filter:?}",
+                    volume.placed.pos32, volume.placed.rot32
+                )
+            };
+            let by = engine_filter(&filter, &book);
+            let position = p06::engine::vec3(volume.placed.pos32);
+            let [x, y, z, w] = volume.placed.rot32;
+            let rotation = Quat { x, y, z, w };
+            let found = overlap_all(&world, &kind, position, rotation, &by);
+            let listed: Vec<u32> = found.iter().map(|h| h.index()).collect();
+            if let Err(why) = query::check_overlap(&truth, &listed) {
+                panic!("{}: {why}", at());
+            }
+            for h in &found {
+                let known = shapes.iter().any(|s| s.id == scene::shape_id(*h));
+                assert!(known, "{}: {h:?} is not a shape in use", at());
+            }
+            // Counted with the oracle, not with what the engine reported.
+            let is_hull = usize::from(volume.placed.shape.kind == Kind::Hull);
+            let must = truth.iter().filter(|t| t.must);
+            tally.asked[is_hull] += 1;
+            tally.some[is_hull] += usize::from(must.clone().count() > 0);
+            for t in must {
+                let own = shapes.iter().position(|s| s.index == t.index);
+                let kind = all[own.expect("a shape")].placed.shape.kind;
+                let kinds = p06::shapes::KINDS;
+                tally.by_kind[kinds.iter().position(|x| *x == kind).expect("a kind")] += 1;
+            }
+            // `MATH.md` 6.1: a capsule with half height 0 is the ball, for every question.
+            if let ShapeKind::Capsule {
+                half_height: 0.0,
+                radius,
+            } = kind
+            {
+                let ball = ShapeKind::Sphere { radius };
+                let same = overlap_all(&world, &ball, position, rotation, &by);
+                assert_eq!(found, same, "{}: not the set of the ball", at());
+                tally.balls += usize::from(!same.is_empty());
+            }
+            if k.is_multiple_of(MODELS) {
+                tally.models += 1;
+                for (m, wrong) in wrong_volumes(&volume.placed).into_iter().enumerate() {
+                    let wrong = Known {
+                        ball: wrong.ball(),
+                        placed: wrong,
+                    };
+                    let seen = sees(&wrong);
+                    let seen = seen.iter().filter(|t| t.exact).map(|t| t.index);
+                    let seen: Vec<u32> = seen.collect();
+                    tally.refused[m] += usize::from(query::check_overlap(&truth, &seen).is_err());
+                }
+            }
+        }
+        assert_eq!(base::hash_of(&world), hash, "the queries changed the world");
+        base::plain_step(&mut world);
+    }
+    tally
+}
+
+// AT-04-03 (`docs/DECISIONS.md` D-057, point 4: "the test against an independent oracle"), volumes that
+// are capsules and hulls, against shapes of all four kinds, in ascending shape index.
+// Catches: a capsule or a hull that is answered with its box or its ball (CLAUDE.md, never 1); a
+// rotation that is forgotten; a pair of kinds that is only right with the shapes in the other
+// order; a set in tree order; a shape of a disabled or filtered body; `Unsupported`.
+// Negative check (N-oracle): the box around the volume, the ball around it and the volume without
+// its rotation go through the same rule and must be refused often.
+#[test]
+fn at_04_03_overlaps_of_capsules_and_hulls_equal_brute_force() {
+    let mut scenes: Vec<(u64, usize, Scene)> = Vec::new();
+    for seed in seeds() {
+        let made = scene::scenes_of(seed).into_iter().enumerate();
+        scenes.extend(made.map(|(case, made)| (seed, case, made)));
+    }
+    let found = on_all_processors(scenes.len(), |k| {
+        let (seed, case, made) = &scenes[k];
+        ask_scene(*seed, *case, made)
+    });
+    let mut by_kind = [0; 4];
+    for ((seed, case, made), tally) in scenes.iter().zip(&found) {
+        println!(
+            "AT-04-03: seed {seed:#x}, scene {case} ({} shapes at the start): [capsules, hulls] \
+             {:?}, {:?} with a shape in them, {} with a filter that takes none, {:?} shapes by kind, {} \
+             capsules that are balls; of {} the box, the ball and the unturned volume are refused in \
+             {:?}",
+            made.shape_count(),
+            tally.asked,
+            tally.some,
+            tally.none_taken,
+            tally.by_kind,
+            tally.balls,
+            tally.models,
+            tally.refused
+        );
+        assert_eq!(tally.asked, [QUERIES / 2; 2], "volumes asked");
+        assert!(
+            tally.some.iter().all(|n| n * 10 > QUERIES / 2) && tally.balls > 0,
+            "seed {seed:#x}, scene {case}: too few volumes with a shape in them: {:?}",
+            tally.some
+        );
+        (0..4).for_each(|k| by_kind[k] += tally.by_kind[k]);
+    }
+    let sum = |part: &dyn Fn(&Tally) -> usize| found.iter().map(part).sum::<usize>();
+    let models = sum(&|t| t.models);
+    let refused = [0, 1, 2].map(|m| sum(&|t: &Tally| t.refused[m]));
+    println!("AT-04-03: {by_kind:?} shapes by kind; of {models} queries refused {refused:?}");
+    // Most volumes hold nothing, and a small shape near the middle is in all of them. The share is the
+    // one `p04_queries.rs` asks of its wrong normals.
+    assert!(
+        refused.iter().all(|n| n * 50 > models),
+        "N-oracle: the box, the ball or the unturned volume passes: {refused:?} of {models}"
+    );
+    assert!(
+        by_kind.iter().all(|n| *n > 1_000),
+        "too few shapes of one kind: {by_kind:?}"
+    );
+}
diff --git a/acceptance/tests/p06_rebuild.rs b/acceptance/tests/p06_rebuild.rs
new file mode 100644
index 0000000..41ecf93
--- /dev/null
+++ b/acceptance/tests/p06_rebuild.rs
@@ -0,0 +1,648 @@
+//! AT-06-07 (gate item E4; `docs/spec/ACCEPTANCE.md`, Phase 6; the user's decision of 2026-12-24,
+//! `docs/DECISIONS.md` D-056 and D-058): a world that is saved just before, at and just after a
+//! tick in which the broad-phase trees are arranged anew goes on, bit for bit, as if it had not
+//! been saved.
+//!
+//! `docs/spec/MATH.md` 5.3: "The tick number and nothing else starts it", and the shape of a tree is
+//! not a result. This file uses the public API only and holds for an engine that never arranges its
+//! trees as well. There is no tolerance: it is a comparison of bits.
+//!
+//! **How a counter is seen.** A rebuild that keeps a counter of its own gives every result right,
+//! because no result depends on a tree. Only the trees are others than in the run that went on. The
+//! one thing the API shows of them is what a query leaves in a buffer that is too small, in the
+//! order of its walk. The engine says that this must not be used, and no host may; here it is the
+//! window through which the trees are looked at, and nothing about its content is expected, only
+//! that it is the same twice. If a later engine closes the window, the negative check fails and says
+//! so.
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p04.rs"]
+mod p04;
+#[path = "support/p06.rs"]
+mod p06;
+
+use p03::num::*;
+use p03::rng::{Rng, seeds};
+use p03::scenes as base;
+use p04::scene::{pair_list, shape_id};
+use p06::on_all_processors;
+use phys_world::{
+    AssetId, AssetTable, BodyDesc, BodyHandle, BodyType, CapacityKind, PhysError, QueryFilter, Ray,
+    RayHit, RollbackSnapshot, ShapeAabb, ShapeDesc, ShapeHandle, ShapeKind, StepReport, Vec3,
+    WakeMode, World,
+};
+
+/// The run that goes on takes this many ticks.
+const LAST: u64 = 45;
+/// The order's words: "saves at ticks 9, 10, 11, 19, 20 and 21".
+const SAVES: [u64; 6] = [9, 10, 11, 19, 20, 21];
+/// `MATH.md` 5.3: the trees are arranged in the ticks that this divides.
+const EVERY: u64 = 10;
+const SCENES: usize = 4;
+const BODIES: usize = 36;
+/// Half the side of the cube in which bodies are put.
+const HALF: f64 = 4.0;
+const PAIR_ROOM: u32 = 20_000;
+const HULL: AssetId = 7;
+/// Where four equal balls stand on top of each other, so that hits have equal distances.
+const TWINS: V3 = [0.0, 0.0, 9.0];
+const RAYS: usize = 24;
+const VOLUMES: usize = 12;
+
+/// Where a kinematic ball starts that creeps at 1 mm/s. In the whole run it goes less than 1 mm, and
+/// its box has 0.1 m of room (`AABB_MARGIN`), so there is never a reason to make its box anew.
+const CREEPER: V3 = [0.0, 0.0, -9.0];
+const CREEP: V3 = [1.0e-3, 0.0, 0.0];
+
+struct Host {
+    world: World,
+    /// The bodies that the commands may pick.
+    bodies: Vec<BodyHandle>,
+}
+
+/// What a host is promised after a tick, bit for bit.
+#[derive(Clone, Debug, PartialEq)]
+struct Seen {
+    report: StepReport,
+    hash: u64,
+    pairs: Vec<(u64, u64)>,
+    boxes: Vec<(u64, [u32; 6])>,
+    /// Every query between the commands and the step, and after the step.
+    answers: Vec<u64>,
+}
+
+const PARTS: [&str; 5] = ["report", "hash", "pairs", "boxes", "queries"];
+
+impl Seen {
+    fn differs(&self, other: &Seen) -> [bool; 5] {
+        [
+            self.report != other.report,
+            self.hash != other.hash,
+            self.pairs != other.pairs,
+            self.boxes != other.boxes,
+            self.answers != other.answers,
+        ]
+    }
+}
+
+/// The pass rule: everything a host is promised is the same.
+fn same(got: &Seen, want: &Seen) -> Result<(), String> {
+    let differs = got.differs(want);
+    let names: Vec<&str> = (0..5).filter(|k| differs[*k]).map(|k| PARTS[k]).collect();
+    if names.is_empty() {
+        Ok(())
+    } else {
+        Err(format!("not the same: {names:?}"))
+    }
+}
+
+/// What the queries of one moment give, and what they leave in buffers that are one entry short.
+#[derive(Default)]
+struct Asked {
+    answers: Vec<u64>,
+    left: Vec<u64>,
+    /// Two hits of one ray at one distance.
+    ties: usize,
+}
+
+fn vec3(v: V3) -> Vec3 {
+    base::vec3(v)
+}
+
+fn hull_points() -> Vec<Vec3> {
+    [
+        [0.5, 0.0, 0.1],
+        [-0.4, 0.3, 0.0],
+        [-0.3, -0.4, 0.1],
+        [0.1, 0.1, 0.6],
+        [0.0, -0.1, -0.5],
+        [0.3, 0.4, -0.2],
+    ]
+    .map(vec3)
+    .to_vec()
+}
+
+fn inside(rng: &mut Rng, half: f64) -> V3 {
+    [0; 3].map(|_| rng.range(-half, half))
+}
+
+/// The same questions at every call: no number here depends on the world.
+fn ask(world: &World) -> Asked {
+    const NO_HIT: RayHit = RayHit {
+        shape: ShapeHandle::NONE,
+        body: BodyHandle::NONE,
+        distance: -1.0,
+        point: Vec3::ZERO,
+        normal: Vec3::ZERO,
+    };
+    fn bits(hit: &RayHit, out: &mut Vec<u64>) {
+        out.extend([hit.shape.to_bits(), hit.body.to_bits()]);
+        let (p, n) = (hit.point, hit.normal);
+        let numbers = [hit.distance, p.x, p.y, p.z, n.x, n.y, n.z];
+        out.extend(numbers.map(|x| u64::from(x.to_bits())));
+    }
+    let mut rng = Rng::new(0xD056, 0x0607);
+    let all = QueryFilter::default();
+    let mut asked = Asked::default();
+    let mut rays: Vec<(V3, V3, f64)> = (0..RAYS)
+        .map(|_| {
+            let from = inside(&mut rng, 1.5 * HALF);
+            let to = inside(&mut rng, 0.5 * HALF);
+            (from, unit(sub(to, from)), 14.0)
+        })
+        .collect();
+    // From far away through the four balls, and from inside them.
+    rays.push(([0.0, 0.0, 30.0], [0.0, 0.0, -1.0], 60.0));
+    rays.push((TWINS, [0.0, -1.0, 0.0], 40.0));
+    for (from, way, far) in rays {
+        let ray = Ray {
+            origin: vec3(from),
+            direction: vec3(way),
+            max_distance: far as f32,
+        };
+        match world.ray_cast(&ray, &all).expect("ray_cast") {
+            Some(hit) => bits(&hit, &mut asked.answers),
+            None => asked.answers.push(u64::MAX),
+        }
+        let mut out = [NO_HIT; 80];
+        let count = world.ray_cast_all(&ray, &all, &mut out).expect("room");
+        let hits = &out[..count as usize];
+        asked.answers.push(u64::from(count));
+        hits.iter().for_each(|hit| bits(hit, &mut asked.answers));
+        let tied = hits.windows(2).filter(|h| h[0].distance == h[1].distance);
+        asked.ties += tied.count();
+        if count >= 2 {
+            let short = &mut [NO_HIT; 80][..count as usize - 1];
+            let needed = u64::from(count);
+            assert_eq!(
+                world.ray_cast_all(&ray, &all, short),
+                Err(PhysError::BufferTooSmall { needed })
+            );
+            let left = short.iter().map(|hit| hit.shape.to_bits());
+            asked.left.extend(left);
+        }
+    }
+    for k in 0..VOLUMES {
+        let at = vec3(inside(&mut rng, HALF));
+        let turn = base::quat(rng.quat());
+        let kind = if k % 2 == 0 {
+            ShapeKind::Sphere { radius: 1.5 }
+        } else {
+            let half_extents = vec3([1.5, 1.0, 0.5]);
+            ShapeKind::Box { half_extents }
+        };
+        let mut out = [ShapeHandle::NONE; 80];
+        let count = world.overlap(&kind, at, turn, &all, &mut out);
+        let count = count.expect("room") as usize;
+        asked.answers.push(count as u64);
+        let found = out[..count].iter().map(|shape| shape.to_bits());
+        asked.answers.extend(found);
+        if count >= 2 {
+            let short = &mut [ShapeHandle::NONE; 80][..count - 1];
+            let needed = count as u64;
+            assert_eq!(
+                world.overlap(&kind, at, turn, &all, short),
+                Err(PhysError::BufferTooSmall { needed })
+            );
+            asked.left.extend(short.iter().map(|shape| shape.to_bits()));
+        }
+    }
+    asked
+}
+
+fn some_shape(rng: &mut Rng) -> ShapeDesc {
+    let kind = match rng.int(0, 3) {
+        0 => ShapeKind::Sphere {
+            radius: rng.range(0.2, 0.8) as f32,
+        },
+        1 => ShapeKind::Box {
+            half_extents: vec3([0; 3].map(|_| rng.range(0.1, 0.8))),
+        },
+        2 => ShapeKind::Capsule {
+            half_height: rng.range(0.1, 0.6) as f32,
+            radius: rng.range(0.1, 0.4) as f32,
+        },
+        _ => ShapeKind::Hull { asset: HULL },
+    };
+    ShapeDesc {
+        kind,
+        ..base::default_shape()
+    }
+}
+
+fn add_body(host: &mut Host, rng: &mut Rng) {
+    let kinds = [BodyType::Dynamic, BodyType::Kinematic, BodyType::Static];
+    let body_type = kinds[[0, 0, 0, 0, 1, 2][rng.int(0, 5) as usize]];
+    let mut desc = BodyDesc {
+        body_type,
+        position: vec3(inside(rng, HALF)),
+        rotation: base::quat(rng.quat()),
+        ..BodyDesc::default()
+    };
+    if body_type != BodyType::Static {
+        desc.linear_velocity = vec3(scale(rng.unit_vec(), rng.range(0.0, 6.0)));
+        desc.angular_velocity = vec3(scale(rng.unit_vec(), rng.range(0.0, 3.0)));
+    }
+    let body = host.world.create_body(&desc).expect("room for a body");
+    let shape = some_shape(rng);
+    host.world.create_shape(body, &shape).expect("a shape");
+    host.bodies.push(body);
+}
+
+/// A world with room for so many pairs, and the hull.
+fn new_world(pairs: u32) -> World {
+    let mut capacities = base::capacities(200, 300, 2);
+    capacities.pairs = pairs;
+    let gravity = [0.0, -9.81, 0.0];
+    let config = base::config(base::tick_nanos(60), None, gravity, capacities);
+    let mut world = base::new_world(&config);
+    world.register_hull(HULL, &hull_points()).expect("a hull");
+    world
+}
+
+fn start(rng: &mut Rng) -> Host {
+    let mut host = Host {
+        world: new_world(PAIR_ROOM),
+        bodies: Vec::new(),
+    };
+    // They stay out of the host's list, so no command moves them. The creeper is shape 0.
+    for (body_type, position, velocity) in [
+        (BodyType::Kinematic, CREEPER, CREEP),
+        (BodyType::Static, TWINS, [0.0; 3]),
+        (BodyType::Kinematic, TWINS, [0.0; 3]),
+        (BodyType::Dynamic, TWINS, [0.0; 3]),
+        (BodyType::Dynamic, TWINS, [0.0; 3]),
+    ] {
+        let desc = BodyDesc {
+            body_type,
+            position: vec3(position),
+            linear_velocity: vec3(velocity),
+            ..BodyDesc::default()
+        };
+        let body = host.world.create_body(&desc).expect("room for a body");
+        let shape = base::default_shape();
+        host.world.create_shape(body, &shape).expect("a shape");
+    }
+    for _ in 0..BODIES {
+        add_body(&mut host, rng);
+    }
+    host
+}
+
+/// What the host does before a tick: a function of the scene's number, the tick and the host's
+/// list, so a restored run gets the commands of the run that went on. The first one always moves a
+/// body: three others may happen to change nothing, and then a tick without them is no other tick.
+fn commands(host: &mut Host, scene: u64) {
+    let tick = host.world.tick();
+    let mut rng = Rng::new(scene, 0x0607_0000 + tick);
+    for number in 0..3 {
+        let k = rng.int(0, host.bodies.len() as i64 - 1) as usize;
+        let body = host.bodies[k];
+        let world = &mut host.world;
+        match if number == 0 { 0 } else { rng.int(0, 9) } {
+            0..=4 => {
+                let mut state = world.body_state(body).expect("alive");
+                state.position = vec3(inside(&mut rng, HALF));
+                state.rotation = base::quat(rng.quat());
+                let wake = WakeMode::Wake;
+                world.set_body_state(body, &state, wake).expect("alive");
+            }
+            5 => add_body(host, &mut rng),
+            6 if host.bodies.len() > BODIES / 2 => {
+                world.destroy_body(body).expect("alive");
+                host.bodies.swap_remove(k);
+            }
+            7 => {
+                let next = [BodyType::Dynamic, BodyType::Static, BodyType::Kinematic];
+                let next = next[rng.int(0, 2) as usize];
+                world.set_body_type(body, next).expect("alive");
+            }
+            8 => world.set_enabled(body, rng.unit() < 0.7).expect("alive"),
+            _ => {
+                let mut state = world.body_state(body).expect("alive");
+                state.linear_velocity = vec3(scale(rng.unit_vec(), rng.range(0.0, 6.0)));
+                let is_static = world
+                    .body_at(body.index())
+                    .is_none_or(|info| info.body_type == BodyType::Static);
+                if !is_static {
+                    let wake = WakeMode::Wake;
+                    world.set_body_state(body, &state, wake).expect("alive");
+                }
+            }
+        }
+    }
+}
+
+fn boxes(world: &World) -> Vec<(u64, [u32; 6])> {
+    let none = ShapeAabb {
+        shape: ShapeHandle::NONE,
+        aabb: phys_world::Aabb {
+            min: Vec3::ZERO,
+            max: Vec3::ZERO,
+        },
+    };
+    let mut out = vec![none; world.in_use(CapacityKind::Shapes) as usize];
+    let count = world.debug_aabbs(&mut out).expect("room");
+    assert_eq!(count as usize, out.len());
+    out.iter()
+        .map(|b| {
+            let (low, high) = (b.aabb.min, b.aabb.max);
+            let numbers = [low.x, low.y, low.z, high.x, high.y, high.z];
+            (b.shape.to_bits(), numbers.map(f32::to_bits))
+        })
+        .collect()
+}
+
+/// One tick: the commands, the queries, the step, the queries. Gives what a host is promised, what
+/// is left in buffers that are too small after the step, and the number of ties.
+///
+/// With `refused` the world has no room for a pair. The step must then be refused if there is one,
+/// and the world must be what it was; the host makes room and steps again.
+fn tick(host: &mut Host, scene: u64, late: bool, refused: Option<&mut usize>) -> (Seen, Asked) {
+    if !late {
+        commands(host, scene);
+    }
+    let before = ask(&host.world);
+    if let Some(times) = refused {
+        let was = (base::hash_of(&host.world), boxes(&host.world));
+        if let Err(why) = host.world.step() {
+            let kind = CapacityKind::Pairs;
+            assert!(
+                matches!(why, PhysError::CapacityExceeded { kind: k, .. } if k == kind),
+                "a step without room for a pair gave {why:?}"
+            );
+            // `ARCHITECTURE.md` 5: the same hash, boxes and answers, whatever became of the trees.
+            let is = (base::hash_of(&host.world), boxes(&host.world));
+            assert!(was == is, "a refused step changed the world");
+            let again = ask(&host.world);
+            assert!(before.answers == again.answers, "a refused step: queries");
+            host.world.reserve(kind, PAIR_ROOM).expect("memory");
+            *times += 1;
+        } else {
+            panic!("a step that finds pairs and has no room for one was not refused");
+        }
+    }
+    let report = host.world.step().expect("World::step on a valid world");
+    let mut after = ask(&host.world);
+    let mut answers = before.answers;
+    answers.append(&mut after.answers);
+    let pairs = pair_list(&host.world);
+    let pairs = pairs.iter().map(|p| (shape_id(p.a), shape_id(p.b)));
+    let seen = Seen {
+        report,
+        hash: base::hash_of(&host.world),
+        pairs: pairs.collect(),
+        boxes: boxes(&host.world),
+        answers,
+    };
+    (seen, after)
+}
+
+/// The ways a saved world goes on.
+#[derive(Clone, Copy, Debug, PartialEq)]
+enum Way {
+    /// The rollback snapshot, in the world that has gone on to the last tick.
+    Same,
+    /// The rollback snapshot, in a world with another past and more room.
+    Other,
+    /// The rollback snapshot, in a world with no room for pairs: its first step is refused.
+    Refused,
+    /// The portable image, in a new world, as on another machine.
+    Image,
+    /// The rollback snapshot, and then `rebuild_broadphase`: other trees on purpose.
+    Anew,
+}
+
+const WAYS: [Way; 5] = [Way::Same, Way::Other, Way::Refused, Way::Image, Way::Anew];
+
+impl Way {
+    /// A rollback snapshot holds the trees, so the run that goes on from it must have the trees of
+    /// the run that was not saved, in every tick. An image does not hold them.
+    fn has_the_trees(self) -> bool {
+        matches!(self, Way::Same | Way::Other | Way::Refused)
+    }
+}
+
+/// What one scene showed.
+#[derive(Clone, Copy, Default)]
+struct Tally {
+    pairs: usize,
+    ties: usize,
+    compared: usize,
+    refused: usize,
+    /// Ticks before the next rebuild after `Way::Anew`, and in how many the trees differed.
+    window: [usize; 2],
+    /// Right after a tick that `EVERY` divides: looks, and in how many the trees were those of the
+    /// run that went on; for `Way::Anew` and for `Way::Image`.
+    back: [[usize; 2]; 2],
+    /// Neighbouring ticks compared, and how often each part was not the same.
+    neighbours: usize,
+    parts: [usize; 5],
+    /// Runs with one tick's commands left out, and how many of them the rule refused.
+    late: [usize; 2],
+}
+
+fn one_scene(scene: u64) -> Tally {
+    let mut tally = Tally::default();
+    let mut rng = Rng::new(scene, 0x0607_FFFF);
+    let mut on = start(&mut rng);
+    let mut saves = Vec::new();
+    let mut want: Vec<(Seen, Asked)> = Vec::new();
+    for t in 0..LAST {
+        assert_eq!(on.world.tick(), t);
+        if SAVES.contains(&t) {
+            let mut snapshot = RollbackSnapshot::new();
+            on.world.save_rollback(&mut snapshot).expect("usable");
+            let image = base::image_of(&on.world);
+            saves.push((t, snapshot, image, on.bodies.clone()));
+        }
+        let now = tick(&mut on, scene, false, None);
+        tally.pairs += now.0.pairs.len();
+        tally.ties += now.1.ties;
+        want.push(now);
+    }
+    // "A rebuild inside a step rearranges the leaves and changes no box" (D-058). Every replay would
+    // change it in the same tick, so only a box that has no reason to change shows it.
+    let creeper = |seen: &Seen| {
+        let first = seen.boxes[0];
+        assert_eq!(first.0 as u32, 0, "the first box is not that of shape 0");
+        first.1
+    };
+    let first = creeper(&want[0].0);
+    for (t, (seen, _)) in want.iter().enumerate() {
+        let now = creeper(seen);
+        assert_eq!(now, first, "scene {scene:#x}, tick {t}: a box changed");
+    }
+    // Negative check: the rule sees one tick from the next, in each of its five parts.
+    for two in want.windows(2) {
+        tally.neighbours += 1;
+        let differs = two[0].0.differs(&two[1].0);
+        (0..5).for_each(|k| tally.parts[k] += usize::from(differs[k]));
+    }
+
+    for (t, snapshot, image, bodies) in &saves {
+        let t = *t;
+        for way in WAYS {
+            let mut other;
+            let host = match way {
+                Way::Same => {
+                    on.world.restore_rollback(snapshot).expect("its own");
+                    on.bodies.clone_from(bodies);
+                    &mut on
+                }
+                Way::Other => {
+                    other = Host {
+                        world: new_world(PAIR_ROOM + 1_000),
+                        bodies: Vec::new(),
+                    };
+                    // Another past: other bodies, and 7 ticks.
+                    (0..20).for_each(|_| add_body(&mut other, &mut rng));
+                    (0..7).for_each(|_| base::plain_step(&mut other.world));
+                    other.world.restore_rollback(snapshot).expect("room");
+                    other.bodies.clone_from(bodies);
+                    &mut other
+                }
+                Way::Refused | Way::Anew => {
+                    let room = if way == Way::Anew { PAIR_ROOM } else { 0 };
+                    let mut world = new_world(room);
+                    world.restore_rollback(snapshot).expect("room");
+                    if way == Way::Anew {
+                        world.rebuild_broadphase().expect("usable");
+                    }
+                    other = Host {
+                        world,
+                        bodies: bodies.clone(),
+                    };
+                    &mut other
+                }
+                Way::Image => {
+                    let mut table = AssetTable::new(2).expect("a table");
+                    table.register_hull(HULL, &hull_points()).expect("a hull");
+                    let mut capacities = base::capacities(200, 300, 2);
+                    capacities.pairs = PAIR_ROOM;
+                    other = Host {
+                        world: World::read_image(image, &table, &capacities).expect("an image"),
+                        bodies: bodies.clone(),
+                    };
+                    &mut other
+                }
+            };
+            for u in t..LAST {
+                let refuse = way == Way::Refused && u == t;
+                let refused = refuse.then_some(&mut tally.refused);
+                let (got, left) = tick(host, scene, false, refused);
+                let (seen, trees) = &want[u as usize];
+                let place = || format!("scene {scene:#x}, saved at {t}, {way:?}, tick {u}");
+                if let Err(wrong) = same(&got, seen) {
+                    panic!("{wrong}: {}", place());
+                }
+                tally.compared += 1;
+                let same_trees = left.left == trees.left;
+                assert!(
+                    same_trees || !way.has_the_trees(),
+                    "the trees are not those of the run that went on, though the snapshot holds \
+                     them: something else than the tick number changes them: {}",
+                    place()
+                );
+                if way == Way::Anew && (t..=u).all(|x| x % EVERY != 0) {
+                    tally.window[0] += 1;
+                    tally.window[1] += usize::from(!same_trees);
+                }
+                let k = match way {
+                    Way::Anew => 0,
+                    Way::Image => 1,
+                    _ => continue,
+                };
+                if u % EVERY == 0 && t % EVERY != 0 {
+                    tally.back[k][0] += 1;
+                    tally.back[k][1] += usize::from(same_trees);
+                }
+            }
+        }
+    }
+
+    // Negative check: a run that leaves out the commands of its first tick is refused.
+    for (t, snapshot, _, bodies) in &saves {
+        on.world.restore_rollback(snapshot).expect("its own");
+        on.bodies.clone_from(bodies);
+        let (got, _) = tick(&mut on, scene, true, None);
+        tally.late[0] += 1;
+        tally.late[1] += usize::from(same(&got, &want[*t as usize].0).is_err());
+    }
+    tally
+}
+
+// AT-06-07: "saves at ticks 9, 10, 11, 19, 20 and 21, as rollback snapshot and as image; reports,
+// hashes, pairs, boxes and queries compared".
+// Catches: a rebuild that keeps its own counter and does not go back with a rollback, or is cleared by
+// one, or counts a refused step; a rebuild that makes boxes anew; pairs, hits or overlaps in tree
+// order; a refused step that leaves another world.
+// Negative checks: the window sees other trees (`Way::Anew`); each part of the comparison sees one
+// tick from the next; a run without one tick's commands is refused; there are hits at equal
+// distances, which only the shape index can put in order.
+#[test]
+fn at_06_07_saved_around_a_rebuild() {
+    let scenes: Vec<u64> = seeds()
+        .iter()
+        .flat_map(|seed| (0..SCENES as u64).map(move |k| seed.wrapping_mul(64) + k))
+        .collect();
+    let found = on_all_processors(scenes.len(), |k| one_scene(scenes[k]));
+    let mut all = Tally::default();
+    for one in &found {
+        all.pairs += one.pairs;
+        all.ties += one.ties;
+        all.compared += one.compared;
+        all.refused += one.refused;
+        all.neighbours += one.neighbours;
+        for k in 0..2 {
+            all.window[k] += one.window[k];
+            all.late[k] += one.late[k];
+            (0..2).for_each(|j| all.back[k][j] += one.back[k][j]);
+        }
+        (0..5).for_each(|k| all.parts[k] += one.parts[k]);
+    }
+    println!(
+        "AT-06-07: {} scenes, {} pairs and {} ties in the runs that went on; {} ticks compared, {} \
+         first steps refused",
+        scenes.len(),
+        all.pairs,
+        all.ties,
+        all.compared,
+        all.refused
+    );
+    println!(
+        "AT-06-07: trees made anew are seen in {} of {} ticks; of {} neighbouring ticks {PARTS:?} \
+         differ in {:?}; {} of {} runs without one tick's commands refused",
+        all.window[1], all.window[0], all.neighbours, all.parts, all.late[1], all.late[0]
+    );
+    let [anew, image] = all.back;
+    println!(
+        "AT-06-07: right after a tick that {EVERY} divides the trees are again those of the run that \
+         went on in {} of {} looks at trees made anew, in {} of {} at trees from an image",
+        anew[1], anew[0], image[1], image[0]
+    );
+    assert_eq!(all.refused, SAVES.len() * scenes.len(), "refused steps");
+    assert!(all.pairs > 100 * scenes.len(), "too few pairs");
+    assert!(all.ties > 20 * scenes.len(), "too few ties");
+    assert!(
+        all.window[1] * 2 > all.window[0],
+        "the window does not show the trees any more, so this test cannot see a counter: {:?}",
+        all.window
+    );
+    assert!(
+        all.parts.iter().all(|n| n * 4 > all.neighbours) && all.late[1] == all.late[0],
+        "N-oracle: the comparison does not see one tick from the next: {:?}, {:?}",
+        all.parts,
+        all.late
+    );
+    // An engine that arranges its trees by the tick (seen on trees that were made anew) does it in a
+    // world from an image in the same ticks. A counter that a rollback snapshot holds and an image
+    // does not would come here.
+    if anew[1] * 2 > anew[0] {
+        assert!(
+            image[1] * 2 > image[0],
+            "the trees of a world from an image are arranged in other ticks: {image:?}"
+        );
+    }
+}
diff --git a/acceptance/tests/support/p05_orders.rs b/acceptance/tests/support/p05_orders.rs
new file mode 100644
index 0000000..0b46f6c
--- /dev/null
+++ b/acceptance/tests/support/p05_orders.rs
@@ -0,0 +1,222 @@
+//! Runs a few scripted threads in **every order there is**, for the part of AT-05-02 about two
+//! calls at once (`docs/spec/FFI.md` 5; finding m-f of
+//! `docs/phases/phase-05/P05-gate-REVIEW-2.md`).
+//!
+//! The threads share numbers of the type [`Watched`]. Before a thread touches one it stops, and
+//! goes on when it is told to. So one thread runs at a time, from one touch to the next, and the
+//! list of who was told to go on is the whole order of the run. [`every_order`] runs the scripts
+//! again and again, each time with the next list, until there is none left.
+//!
+//! Nothing here depends on the clock, on the number of processors or on chance: a thread waits
+//! until it is told, however long that takes, and the lists are the same on every machine.
+//!
+//! What this cannot show: an order that the processor makes by itself, when it lets one thread
+//! see the writes of another late. Here every write is seen at once. (`Acquire` and `Release` in
+//! `registry.rs` are right by the argument written there; no test of this project shows it.)
+
+use std::cell::RefCell;
+use std::panic::{AssertUnwindSafe, catch_unwind};
+use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
+
+/// A script that touches more numbers than this has no end.
+const MOST_TURNS: usize = 1_000;
+/// The number of orders grows with the power of the number of turns. Above this one the scripts are
+/// too long to go through, which is said and not waited for.
+const MOST_ORDERS: u64 = 200_000;
+
+/// Who runs, and what was decided so far.
+#[derive(Debug, Default)]
+struct State {
+    /// For each thread: it waits to be told.
+    waiting: Vec<bool>,
+    ended: Vec<bool>,
+    turn: Option<usize>,
+    /// The decisions to make first; after them always the first thread that can go on.
+    plan: Vec<usize>,
+    /// Each decision that was made: which of how many.
+    made: Vec<(usize, usize)>,
+}
+
+impl State {
+    /// If every thread waits or has ended, one of those that wait is told to go on.
+    fn decide(&mut self) {
+        let ready: Vec<usize> = (0..self.waiting.len())
+            .filter(|&t| self.waiting[t])
+            .collect();
+        let resting = (0..self.waiting.len()).all(|t| self.waiting[t] || self.ended[t]);
+        if self.turn.is_some() || !resting || ready.is_empty() {
+            return;
+        }
+        assert!(self.made.len() < MOST_TURNS, "a script has no end");
+        let choice = self.plan.get(self.made.len()).copied().unwrap_or(0);
+        self.made.push((choice, ready.len()));
+        self.turn = Some(ready[choice]);
+    }
+}
+
+#[derive(Debug, Default)]
+struct Stage {
+    state: Mutex<State>,
+    moved: Condvar,
+}
+
+impl Stage {
+    /// A script that panics is an answer of the test, not a reason to lose the lock.
+    fn lock(&self) -> MutexGuard<'_, State> {
+        self.state.lock().unwrap_or_else(PoisonError::into_inner)
+    }
+
+    fn wait_for_turn(&self, me: usize) {
+        let mut state = self.lock();
+        if state.turn == Some(me) {
+            state.turn = None;
+        }
+        state.waiting[me] = true;
+        state.decide();
+        self.moved.notify_all();
+        while state.turn != Some(me) {
+            state = self
+                .moved
+                .wait(state)
+                .unwrap_or_else(PoisonError::into_inner);
+        }
+        state.waiting[me] = false;
+    }
+
+    fn end(&self, me: usize) {
+        let mut state = self.lock();
+        if state.turn == Some(me) {
+            state.turn = None;
+        }
+        state.ended[me] = true;
+        state.decide();
+        self.moved.notify_all();
+    }
+}
+
+thread_local! {
+    /// The stage that this thread is on, and its number there. None outside a script.
+    static PLACE: RefCell<Option<(Arc<Stage>, usize)>> = const { RefCell::new(None) };
+}
+
+/// Lets the others go first, as the order of this run wants it.
+fn stop() {
+    let place = PLACE.with_borrow(Clone::clone);
+    if let Some((stage, me)) = place {
+        stage.wait_for_turn(me);
+    }
+}
+
+/// A number that threads share. Outside a script it is a number like any other.
+#[derive(Debug, Default)]
+pub struct Watched(Mutex<u64>);
+
+impl Watched {
+    fn number(&self) -> MutexGuard<'_, u64> {
+        self.0.lock().unwrap_or_else(PoisonError::into_inner)
+    }
+
+    pub fn look(&self) -> u64 {
+        stop();
+        *self.number()
+    }
+
+    /// Makes the number `to` if it is `from`; the error is what it is instead.
+    pub fn swap_if(&self, from: u64, to: u64) -> Result<(), u64> {
+        stop();
+        let mut number = self.number();
+        if *number != from {
+            return Err(*number);
+        }
+        *number = to;
+        Ok(())
+    }
+
+    pub fn put(&self, to: u64) {
+        stop();
+        *self.number() = to;
+    }
+}
+
+/// The number of orders, and of turns in all of them together.
+#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
+pub struct Orders {
+    pub runs: u64,
+    pub turns: u64,
+}
+
+/// Runs the scripts in every order, or until `judge` says that it has seen enough. `fresh` makes
+/// what one run needs; `judge` looks at it when all scripts have ended, with the message of one that
+/// panicked, if one did, and says whether to go on.
+pub fn every_order<T: Sync>(
+    scripts: &[fn(&T)],
+    fresh: impl Fn() -> T,
+    mut judge: impl FnMut(&T, Option<String>) -> bool,
+) -> Orders {
+    let mut orders = Orders::default();
+    let mut plan = Vec::new();
+    loop {
+        let stage = Arc::new(Stage {
+            state: Mutex::new(State {
+                waiting: vec![false; scripts.len()],
+                ended: vec![false; scripts.len()],
+                plan,
+                ..State::default()
+            }),
+            moved: Condvar::new(),
+        });
+        let shared = fresh();
+        let failed = std::thread::scope(|scope| {
+            let running: Vec<_> = scripts
+                .iter()
+                .enumerate()
+                .map(|(me, script)| {
+                    let (stage, shared) = (stage.clone(), &shared);
+                    scope.spawn(move || {
+                        PLACE.set(Some((stage.clone(), me)));
+                        let ended = catch_unwind(AssertUnwindSafe(|| script(shared)));
+                        PLACE.set(None);
+                        stage.end(me);
+                        ended.err().map(|payload| text_of(payload.as_ref()))
+                    })
+                })
+                .collect();
+            running
+                .into_iter()
+                .filter_map(|thread| thread.join().expect("the script's panic was caught"))
+                .next()
+        });
+        let go_on = judge(&shared, failed);
+        let mut made = std::mem::take(&mut stage.lock().made);
+        orders.runs += 1;
+        orders.turns += made.len() as u64;
+        if !go_on {
+            return orders;
+        }
+        assert!(
+            orders.runs < MOST_ORDERS,
+            "could not test: more than {MOST_ORDERS} orders. A call on a world takes more turns than \
+             these scripts were made for; they have to be shorter."
+        );
+        // The next list: the last decision that has another choice left takes it.
+        while made.last().is_some_and(|(choice, of)| choice + 1 == *of) {
+            made.pop();
+        }
+        let Some(last) = made.last_mut() else {
+            return orders;
+        };
+        last.0 += 1;
+        plan = made.iter().map(|(choice, _)| *choice).collect();
+    }
+}
+
+fn text_of(payload: &(dyn std::any::Any + Send)) -> String {
+    match (
+        payload.downcast_ref::<String>(),
+        payload.downcast_ref::<&str>(),
+    ) {
+        (Some(text), _) => text.clone(),
+        (_, Some(text)) => (*text).to_owned(),
+        _ => "a panic without a text".to_owned(),
+    }
+}
diff --git a/acceptance/tests/support/p06.rs b/acceptance/tests/support/p06.rs
new file mode 100644
index 0000000..2f44845
--- /dev/null
+++ b/acceptance/tests/support/p06.rs
@@ -0,0 +1,76 @@
+//! Helpers and oracles of the Phase 6 acceptance tests (`docs/spec/ACCEPTANCE.md` section 1 and
+//! AT-06-01 to AT-06-06). A test file includes this file once, after the Phase 3 one, which the
+//! files here use (`crate::p03`):
+//!
+//! ```text
+//! #[path = "support/p03.rs"]
+//! mod p03;
+//! #[path = "support/p06.rs"]
+//! mod p06;
+//! ```
+//!
+//! **Oracles** (`overlap`, `distance`, `region`) are written from the mathematics in `f64` and
+//! import nothing from the engine: the overlap checker, the distance oracle with the first touch
+//! of a cast, and the true contact polygon. `judge` holds the pass rules and the wrong models
+//! they must reject. `shapes` makes the shapes and the pairs. `engine` is the only file that
+//! calls the engine; it computes no expected value.
+//!
+//! Each test binary uses only part of this folder, so unused items are allowed here.
+
+#[allow(dead_code)]
+#[path = "p06_distance.rs"]
+pub mod distance;
+#[allow(dead_code)]
+#[path = "p06_engine.rs"]
+pub mod engine;
+#[allow(dead_code)]
+#[path = "p06_judge.rs"]
+pub mod judge;
+#[allow(dead_code)]
+#[path = "p06_overlap.rs"]
+pub mod overlap;
+#[allow(dead_code)]
+#[path = "p06_region.rs"]
+pub mod region;
+#[allow(dead_code)]
+#[path = "p06_shapes.rs"]
+pub mod shapes;
+
+use std::sync::atomic::{AtomicUsize, Ordering};
+
+/// Runs `work` once for each number below `count`, on as many threads as the computer has
+/// processors, and gives the results back in the order of the numbers. Each piece of work has a
+/// generator of its own, so the number of threads changes how long it takes and nothing else. A
+/// panic in one piece ends the test with that panic.
+#[allow(dead_code)]
+pub fn on_all_processors<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
+    let next = AtomicUsize::new(0);
+    let workers = std::thread::available_parallelism()
+        .map_or(1, |n| n.get())
+        .min(count.max(1));
+    let mut all: Vec<(usize, T)> = Vec::new();
+    std::thread::scope(|scope| {
+        let running: Vec<_> = (0..workers)
+            .map(|_| {
+                scope.spawn(|| {
+                    let mut own = Vec::new();
+                    loop {
+                        let k = next.fetch_add(1, Ordering::Relaxed);
+                        if k >= count {
+                            return own;
+                        }
+                        own.push((k, work(k)));
+                    }
+                })
+            })
+            .collect();
+        for worker in running {
+            match worker.join() {
+                Ok(own) => all.extend(own),
+                Err(panic) => std::panic::resume_unwind(panic),
+            }
+        }
+    });
+    all.sort_by_key(|(k, _)| *k);
+    all.into_iter().map(|(_, t)| t).collect()
+}
diff --git a/acceptance/tests/support/p06_distance.rs b/acceptance/tests/support/p06_distance.rs
new file mode 100644
index 0000000..0914377
--- /dev/null
+++ b/acceptance/tests/support/p06_distance.rs
@@ -0,0 +1,477 @@
+//! The distance oracle and the oracle for the first touch of a straight cast
+//! (`docs/spec/ACCEPTANCE.md` section 1, "Independent oracles"). In `f64`; nothing here comes
+//! from the engine, and it uses no separating axis and no support function.
+//!
+//! Two polytopes: the least of every corner of one to every face of the other, both ways, and of
+//! every edge of one to every edge of the other. A sphere or a capsule against a polytope: its
+//! centre, or its axis, to every face. Two round shapes: closed forms. Radii come off at the end.
+//!
+//! **What is skipped, and why it is safe.** A corner is not measured against a face whose plane is
+//! already farther away than the best distance so far, and two edges are not measured if the balls
+//! around them are. Both are lower bounds, so the least is never skipped.
+//! `at_06_01_the_oracles_know_the_exact_answers` compares with the search that skips nothing.
+//!
+//! Sources: the closest points of two segments and of a point and a polygon are written from the
+//! mathematics (C. Ericson, "Real-Time Collision Detection", 2005, sections 5.1.2 and 5.1.9
+//! describe the same quantities); no code was copied.
+
+use super::shapes::{Placed, Poly, Solid};
+use crate::p03::num::*;
+
+/// Two shapes that are apart, or touch.
+#[derive(Clone, Copy, Debug)]
+pub struct Gap {
+    /// 0 if they touch or overlap.
+    pub distance: f64,
+    pub on_a: V3,
+    pub on_b: V3,
+    /// Whether no other pair of points is as close, to within [`SAME`].
+    pub unique: bool,
+}
+
+/// Two pairs of points are "as close" if their distances differ by less than this, in metres and
+/// as a share. A tenth of the 2e-5 m and the 1e-4 the answers are held to.
+const SAME: f64 = 2.0e-6;
+const SAME_SHARE: f64 = 1.0e-5;
+
+/// The search for the least, with what it needs to say whether the least is unique.
+struct Least {
+    found: Vec<(f64, V3, V3)>,
+    best: f64,
+    /// Of the two shapes together.
+    radii: f64,
+    skip: bool,
+}
+
+impl Least {
+    fn new(radii: f64, skip: bool) -> Least {
+        Least {
+            found: Vec::new(),
+            best: f64::INFINITY,
+            radii,
+            skip,
+        }
+    }
+
+    /// Whether something that is at least `bound` away can still matter.
+    fn worth(&self, bound: f64) -> bool {
+        !self.skip || bound <= self.best + slack(self.best)
+    }
+
+    fn take(&mut self, p: V3, q: V3) {
+        let d = norm(sub(p, q));
+        if d < self.best {
+            self.best = d;
+        }
+        if d <= self.best + slack(self.best) {
+            self.found.push((d, p, q));
+        }
+    }
+
+    fn answer(&self) -> (f64, V3, V3, bool) {
+        let mut best = self.found[0];
+        for f in &self.found {
+            if f.0 < best.0 {
+                best = *f;
+            }
+        }
+        let limit = best.0 + slack(best.0);
+        // As far apart as the tolerance for a closest point, which goes by the distance of the
+        // shapes and not of their centres or axes.
+        let far = 1e-4 * (best.0 - self.radii).max(0.0) + 2e-5;
+        let unique = self.found.iter().all(|f| {
+            f.0 > limit || (norm(sub(f.1, best.1)) <= far && norm(sub(f.2, best.2)) <= far)
+        });
+        (best.0, best.1, best.2, unique)
+    }
+}
+
+fn slack(d: f64) -> f64 {
+    if d.is_finite() {
+        SAME + SAME_SHARE * d
+    } else {
+        0.0
+    }
+}
+
+/// The closest points of the segments `a b` and `c d`.
+pub fn segments(a: V3, b: V3, c: V3, d: V3) -> (V3, V3) {
+    let (u, v, w) = (sub(b, a), sub(d, c), sub(a, c));
+    let (uu, uv, vv) = (dot(u, u), dot(u, v), dot(v, v));
+    let (uw, vw) = (dot(u, w), dot(v, w));
+    let mut best = (f64::INFINITY, a, c);
+    let mut take = |s: f64, t: f64| {
+        let (p, q) = (add(a, scale(u, s)), add(c, scale(v, t)));
+        let far = norm(sub(p, q));
+        if far < best.0 {
+            best = (far, p, q);
+        }
+    };
+    let on = |x: f64, whole: f64| {
+        if whole > 0.0 {
+            (x / whole).clamp(0.0, 1.0)
+        } else {
+            0.0
+        }
+    };
+    // Inside both, where the line between them is square to both. The textbook's
+    // `uu vv - uv uv` is `|u x v|^2`, but for nearly parallel segments it is the difference of
+    // two nearly equal numbers: at an angle of 1e-6 only four digits would be left. The cross
+    // product keeps ten.
+    let across = cross(u, v);
+    let det = dot(across, across);
+    if det > 1e-18 * uu * vv {
+        let s = dot(cross(v, w), across) / det;
+        let t = dot(cross(u, w), across) / det;
+        if (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t) {
+            // What is left of the error moves both points along the edges, but not by the same
+            // amount. Each made the foot of the other, the line between them is square to both.
+            let t = on(dot(sub(add(a, scale(u, s)), c), v), vv);
+            let s = on(dot(sub(add(c, scale(v, t)), a), u), uu);
+            take(s, t);
+        }
+    }
+    // Else one of the four ends is one of the two points.
+    take(0.0, on(vw, vv));
+    take(1.0, on(vw + uv, vv));
+    take(on(-uw, uu), 0.0);
+    take(on(uv - uw, uu), 1.0);
+    (best.1, best.2)
+}
+
+/// The faces of a polytope in the world.
+pub fn surface(placed: &Placed, poly: &Poly) -> Vec<Flat> {
+    World::of(placed, poly).faces
+}
+
+/// A face in the world.
+pub struct Flat {
+    normal: V3,
+    corners: Vec<V3>,
+}
+
+impl Flat {
+    fn height(&self, p: V3) -> f64 {
+        dot(self.normal, sub(p, self.corners[0]))
+    }
+
+    /// Whether the foot of `p` on the plane is inside the face.
+    fn over(&self, p: V3) -> bool {
+        let n = self.corners.len();
+        (0..n).all(|k| {
+            let (u, v) = (self.corners[k], self.corners[(k + 1) % n]);
+            dot(cross(sub(v, u), sub(p, u)), self.normal) >= 0.0
+        })
+    }
+
+    fn sides(&self) -> impl Iterator<Item = (V3, V3)> + '_ {
+        let n = self.corners.len();
+        (0..n).map(move |k| (self.corners[k], self.corners[(k + 1) % n]))
+    }
+
+    /// The point of the face closest to `p`.
+    pub fn closest(&self, p: V3) -> V3 {
+        if self.over(p) {
+            return sub(p, scale(self.normal, self.height(p)));
+        }
+        let mut best = (f64::INFINITY, p);
+        for (u, v) in self.sides() {
+            let e = sub(v, u);
+            let t = (dot(sub(p, u), e) / dot(e, e)).clamp(0.0, 1.0);
+            let q = add(u, scale(e, t));
+            let far = norm(sub(p, q));
+            if far < best.0 {
+                best = (far, q);
+            }
+        }
+        best.1
+    }
+
+    /// Where the segment `p q` goes through the face.
+    fn crossed(&self, p: V3, q: V3) -> Option<V3> {
+        let (hp, hq) = (self.height(p), self.height(q));
+        if (hp > 0.0) == (hq > 0.0) {
+            return None;
+        }
+        let x = add(p, scale(sub(q, p), hp / (hp - hq)));
+        self.over(x).then_some(x)
+    }
+}
+
+/// A polytope in the world.
+struct World {
+    corners: Vec<V3>,
+    faces: Vec<Flat>,
+    edges: Vec<(V3, V3)>,
+}
+
+impl World {
+    fn of(placed: &Placed, poly: &Poly) -> World {
+        let corners: Vec<V3> = poly.corners.iter().map(|c| placed.to_world(*c)).collect();
+        World {
+            faces: poly
+                .faces
+                .iter()
+                .map(|f| Flat {
+                    normal: mat_vec(placed.rot, f.normal),
+                    corners: f.corners.iter().map(|i| corners[*i]).collect(),
+                })
+                .collect(),
+            edges: poly
+                .edges
+                .iter()
+                .map(|[u, v]| (corners[*u], corners[*v]))
+                .collect(),
+            corners,
+        }
+    }
+
+    fn holds(&self, p: V3) -> bool {
+        self.faces.iter().all(|f| f.height(p) <= 0.0)
+    }
+
+    /// A segment (or a point, if both ends are the same) against this polytope. `None`: they
+    /// touch or overlap.
+    fn to_segment(&self, p: V3, q: V3, least: &mut Least) -> Option<()> {
+        if self.holds(p) || self.holds(q) {
+            return None;
+        }
+        let point = p == q;
+        let both = [p, q];
+        let ends = if point { &both[..1] } else { &both[..] };
+        for face in &self.faces {
+            if !point && face.crossed(p, q).is_some() {
+                return None;
+            }
+            for end in ends {
+                if least.worth(face.height(*end).abs()) {
+                    least.take(*end, face.closest(*end));
+                }
+            }
+        }
+        if !point {
+            for (u, v) in &self.edges {
+                if least.worth(balls_apart((p, q), (*u, *v))) {
+                    let (x, y) = segments(p, q, *u, *v);
+                    least.take(x, y);
+                }
+            }
+        }
+        Some(())
+    }
+
+    fn to_world(&self, other: &World, least: &mut Least) -> Option<()> {
+        if self.corners.iter().any(|p| other.holds(*p))
+            || other.corners.iter().any(|p| self.holds(*p))
+        {
+            return None;
+        }
+        for (near, far, swap) in [(self, other, false), (other, self, true)] {
+            for face in &far.faces {
+                // An edge goes through a face only if its ends are on different sides.
+                let heights: Vec<f64> = near.corners.iter().map(|p| face.height(*p)).collect();
+                if heights.iter().any(|h| *h <= 0.0)
+                    && near
+                        .edges
+                        .iter()
+                        .any(|(p, q)| face.crossed(*p, *q).is_some())
+                {
+                    return None;
+                }
+                for (p, h) in near.corners.iter().zip(heights) {
+                    if least.worth(h.abs()) {
+                        let q = face.closest(*p);
+                        if swap {
+                            least.take(q, *p)
+                        } else {
+                            least.take(*p, q)
+                        }
+                    }
+                }
+            }
+        }
+        for e in &self.edges {
+            for f in &other.edges {
+                if least.worth(balls_apart(*e, *f)) {
+                    let (x, y) = segments(e.0, e.1, f.0, f.1);
+                    least.take(x, y);
+                }
+            }
+        }
+        Some(())
+    }
+}
+
+/// The gap between the balls around two segments: never more than the segments' distance.
+fn balls_apart(e: (V3, V3), f: (V3, V3)) -> f64 {
+    let (m, n) = (scale(add(e.0, e.1), 0.5), scale(add(f.0, f.1), 0.5));
+    norm(sub(m, n)) - 0.5 * norm(sub(e.1, e.0)) - 0.5 * norm(sub(f.1, f.0))
+}
+
+fn ends(p: &Placed) -> (V3, V3) {
+    let core = p.core();
+    (core[0], core[core.len() - 1])
+}
+
+/// The two shapes without their radii. `None`: they touch or overlap.
+fn cores(a: &Placed, b: &Placed, skip: bool) -> Option<(f64, V3, V3, bool)> {
+    let mut least = Least::new(a.radius() + b.radius(), skip);
+    match (&a.shape.solid, &b.shape.solid) {
+        (Solid::Poly(p), Solid::Poly(q)) => {
+            World::of(a, p).to_world(&World::of(b, q), &mut least)?;
+        }
+        (Solid::Round { .. }, Solid::Poly(q)) => {
+            let (u, v) = ends(a);
+            World::of(b, q).to_segment(u, v, &mut least)?;
+        }
+        (Solid::Poly(p), Solid::Round { .. }) => {
+            let (u, v) = ends(b);
+            World::of(a, p).to_segment(u, v, &mut least)?;
+            for f in &mut least.found {
+                *f = (f.0, f.2, f.1);
+            }
+        }
+        (Solid::Round { .. }, Solid::Round { .. }) => {
+            let ((p, q), (u, v)) = (ends(a), ends(b));
+            let (x, y) = segments(p, q, u, v);
+            least.take(x, y);
+            // The ends too: with parallel axes they show that the closest pair is not unique.
+            for e in [p, q] {
+                let (x, y) = segments(e, e, u, v);
+                least.take(x, y);
+            }
+            for e in [u, v] {
+                let (x, y) = segments(p, q, e, e);
+                least.take(x, y);
+            }
+            if least.best == 0.0 {
+                return None;
+            }
+        }
+    }
+    Some(least.answer())
+}
+
+/// The two shapes without their radii; `None` if those touch or overlap. The overlap checker
+/// reads it for the round shapes.
+pub fn core_distance(a: &Placed, b: &Placed) -> Option<Gap> {
+    cores(a, b, true).map(|(distance, on_a, on_b, unique)| Gap {
+        distance,
+        on_a,
+        on_b,
+        unique,
+    })
+}
+
+/// The distance of two shapes and their closest points.
+pub fn gap(a: &Placed, b: &Placed) -> Gap {
+    gap_by(a, b, true)
+}
+
+/// The same, with every corner measured against every face and every edge against every edge.
+pub fn gap_skipping_nothing(a: &Placed, b: &Placed) -> Gap {
+    gap_by(a, b, false)
+}
+
+fn gap_by(a: &Placed, b: &Placed, skip: bool) -> Gap {
+    let radii = a.radius() + b.radius();
+    let touching = Gap {
+        distance: 0.0,
+        on_a: a.pos,
+        on_b: b.pos,
+        unique: false,
+    };
+    let Some((d, p, q, unique)) = cores(a, b, skip) else {
+        return touching;
+    };
+    if d <= radii {
+        return touching;
+    }
+    let n = scale(sub(q, p), 1.0 / d);
+    Gap {
+        distance: d - radii,
+        on_a: add(p, scale(n, a.radius())),
+        on_b: sub(q, scale(n, b.radius())),
+        unique,
+    }
+}
+
+/// What a cast does, by the oracle.
+#[derive(Clone, Copy, Debug)]
+pub enum Touch {
+    /// The first touch, as a part of the motion.
+    At(f64),
+    /// The least distance along the motion, where it is above zero. It is exact to `1e-7` m only
+    /// if it is below `near`; else it is a lower bound that is above `near`.
+    Never(f64),
+}
+
+/// The golden section.
+const GOLDEN: f64 = 0.618_033_988_749_894_9;
+
+/// The first touch of `a`, moved by `motion` without turning, with `b`. The distance is a convex
+/// function of the time, so a golden-section search finds its least value; if that is 0, bisection
+/// between the start and that time gives the first touch.
+///
+/// The search ends early in two ways that change no answer: as soon as it meets a distance of 0,
+/// and as soon as the least distance must be above `near`, because the distance cannot change
+/// faster than the shape moves.
+pub fn first_touch(a: &Placed, motion: V3, b: &Placed, near: f64) -> Touch {
+    let length = norm(motion);
+    let mut moving = a.clone();
+    let mut at = |t: f64| {
+        moving.pos = add(a.pos, scale(motion, t));
+        gap(&moving, b).distance
+    };
+    if at(0.0) == 0.0 {
+        return Touch::At(0.0);
+    }
+    let (mut low, mut high) = (0.0, 1.0);
+    let (mut t1, mut t2) = (1.0 - GOLDEN, GOLDEN);
+    let (mut d1, mut d2) = (at(t1), at(t2));
+    let mut least = d1.min(d2);
+    let mut touching = if d1 == 0.0 {
+        Some(t1)
+    } else if d2 == 0.0 {
+        Some(t2)
+    } else {
+        None
+    };
+    while touching.is_none() {
+        let width = (high - low) * length;
+        if least - width > near || width < 1e-7 {
+            // The two ends of the motion are not in the search's inside.
+            let end = at(1.0);
+            if end == 0.0 {
+                touching = Some(1.0);
+                break;
+            }
+            return Touch::Never((least - if width < 1e-7 { 0.0 } else { width }).min(end));
+        }
+        if d1 <= d2 {
+            high = t2;
+            (t2, d2) = (t1, d1);
+            t1 = high - GOLDEN * (high - low);
+            d1 = at(t1);
+            if d1 == 0.0 {
+                touching = Some(t1);
+            }
+        } else {
+            low = t1;
+            (t1, d1) = (t2, d2);
+            t2 = low + GOLDEN * (high - low);
+            d2 = at(t2);
+            if d2 == 0.0 {
+                touching = Some(t2);
+            }
+        }
+        least = least.min(d1).min(d2);
+    }
+    let (mut free, mut met) = (0.0, touching.unwrap_or(1.0));
+    // To a hundredth of the 1e-3 a cast is held to.
+    while met - free > 1e-5 {
+        let t = 0.5 * (free + met);
+        if at(t) == 0.0 { met = t } else { free = t }
+    }
+    Touch::At(0.5 * (free + met))
+}
diff --git a/acceptance/tests/support/p06_engine.rs b/acceptance/tests/support/p06_engine.rs
new file mode 100644
index 0000000..aaa68c8
--- /dev/null
+++ b/acceptance/tests/support/p06_engine.rs
@@ -0,0 +1,142 @@
+//! Calls into the engine for the Phase 6 tests, and nothing else: it turns a pair of the oracles'
+//! shapes into the engine's, and the engine's answers into `f64` in world axes. It computes no
+//! expected value.
+
+use super::shapes::{Kind, Placed, Shape};
+use crate::p03::num::*;
+use phys_collision::{
+    Contact, Distance, Frame, Geometry, HullAsset, LimitHits, Penetration, Posed,
+};
+use phys_math::{Quat, Vec3};
+use std::borrow::Cow;
+
+pub fn vec3(v: [f32; 3]) -> Vec3 {
+    Vec3::new(v[0], v[1], v[2])
+}
+
+pub fn v3(v: Vec3) -> V3 {
+    v3_of([v.x, v.y, v.z])
+}
+
+/// Two shapes as the engine takes them, with the table that holds their hulls.
+pub struct Pair<'h> {
+    pub a: Posed,
+    pub b: Posed,
+    pub hulls: Cow<'h, [HullAsset]>,
+}
+
+fn build(shape: &Shape) -> HullAsset {
+    let points: Vec<Vec3> = shape.points.iter().map(|q| vec3(*q)).collect();
+    HullAsset::build(&points).expect("the generator makes valid hulls")
+}
+
+/// Hulls built once for many pairs: building one takes much longer than testing a pair.
+pub struct Table {
+    shapes: Vec<Shape>,
+    hulls: Vec<HullAsset>,
+}
+
+impl Table {
+    pub fn new<'s>(shapes: impl Iterator<Item = &'s Shape>) -> Table {
+        let shapes: Vec<Shape> = shapes.filter(|s| s.kind == Kind::Hull).cloned().collect();
+        let hulls = shapes.iter().map(build).collect();
+        Table { shapes, hulls }
+    }
+
+    /// A pair whose hulls are shapes of this table, or copies of them.
+    pub fn pair(&self, a: &Placed, b: &Placed) -> Pair<'_> {
+        let slot = |own: &Shape| {
+            let same = |s: &Shape| match (s.poly(), own.poly()) {
+                (Some(s), Some(own)) => std::ptr::eq(s, own),
+                _ => false,
+            };
+            let slot = self.shapes.iter().position(same);
+            slot.expect("the hull is in the table") as u32
+        };
+        Pair {
+            a: posed(a, slot),
+            b: posed(b, slot),
+            hulls: Cow::Borrowed(&self.hulls),
+        }
+    }
+}
+
+fn posed(p: &Placed, slot: impl FnOnce(&Shape) -> u32) -> Posed {
+    let s = p.shape.size;
+    let geometry = match p.shape.kind {
+        Kind::Sphere => Geometry::Sphere { radius: s[0] },
+        Kind::Box => Geometry::Box {
+            half_extents: vec3(s),
+        },
+        Kind::Capsule => Geometry::Capsule {
+            half_height: s[0],
+            radius: s[1],
+        },
+        Kind::Hull => Geometry::Hull {
+            slot: slot(&p.shape),
+        },
+    };
+    let [x, y, z, w] = p.rot32;
+    Posed {
+        geometry,
+        frame: Frame::new(vec3(p.pos32), Quat { x, y, z, w }),
+    }
+}
+
+impl Pair<'_> {
+    pub fn new(a: &Placed, b: &Placed) -> Pair<'static> {
+        let mut hulls = Vec::new();
+        let mut slot = |shape: &Shape| {
+            hulls.push(build(shape));
+            hulls.len() as u32 - 1
+        };
+        Pair {
+            a: posed(a, &mut slot),
+            b: posed(b, &mut slot),
+            hulls: Cow::Owned(hulls),
+        }
+    }
+
+    pub fn distance(&self, hits: &mut LimitHits) -> Distance {
+        phys_collision::distance(&self.a, &self.b, &self.hulls, hits).expect("the hulls are there")
+    }
+
+    pub fn penetration(&self, hits: &mut LimitHits) -> Option<Penetration> {
+        phys_collision::penetration(&self.a, &self.b, &self.hulls, hits)
+            .expect("the hulls are there")
+    }
+
+    pub fn contact(&self, margin: f64, hits: &mut LimitHits) -> Contact {
+        phys_collision::contact(&self.a, &self.b, margin, &self.hulls, hits)
+            .expect("the hulls are there")
+    }
+
+    pub fn cast(&self, motion: [f32; 3], hits: &mut LimitHits) -> phys_collision::Cast {
+        phys_collision::cast(&self.a, vec3(motion), &self.b, &self.hulls, hits)
+            .expect("the hulls are there")
+    }
+}
+
+/// A contact point with both of its places in world axes.
+#[derive(Clone, Copy, Debug)]
+pub struct Point {
+    pub on_a: V3,
+    pub on_b: V3,
+    pub separation: f64,
+    pub feature: u32,
+}
+
+/// The points a contact has, in the world. Panics if it says it has more than four.
+pub fn points(contact: &Contact, a: &Placed, b: &Placed) -> Vec<Point> {
+    let count = contact.count as usize;
+    assert!(count <= 4, "a contact with {count} points");
+    contact.points[..count]
+        .iter()
+        .map(|p| Point {
+            on_a: a.to_world(v3(p.on_a)),
+            on_b: b.to_world(v3(p.on_b)),
+            separation: f64::from(p.separation),
+            feature: p.feature,
+        })
+        .collect()
+}
diff --git a/acceptance/tests/support/p06_hard.rs b/acceptance/tests/support/p06_hard.rs
new file mode 100644
index 0000000..52ac575
--- /dev/null
+++ b/acceptance/tests/support/p06_hard.rs
@@ -0,0 +1,245 @@
+//! Pairs of hulls that make a search from corner to corner (`docs/spec/MATH.md` 6.3) take a long way.
+//!
+//! Found by a search of their own, outside the project: 64 free corners each, moved one by one as
+//! long as the textbook search needed more rounds; then the corners that no direction reaches were
+//! left out and the rest rounded. Turned by any angle and with their corners in any order, 95 of
+//! 100 copies or more need 32 rounds or more. These are inputs; no expected value is taken from
+//! the search.
+
+/// The corners of the two hulls of a pair, in one frame. They are apart: by about 0.1 mm, 0.01 mm,
+/// 0.8 mm and 71 mm.
+pub const LONG_WAY: [[&[[f32; 3]]; 2]; 4] = [
+    [
+        &[
+            [-1.03071, 0.00092, -0.02542],
+            [0.5744, -0.00071, 0.00976],
+            [-0.98216, -6.34092, 3.7402],
+            [-1.41359, -0.61169, 3.63059],
+            [-0.00252, -0.00014, 0.00491],
+            [-6.33182, -0.56208, -8.06786],
+            [3.57495, -8.37853, -0.59644],
+            [0.05258, -0.00027, 0.00613],
+            [2.84169, -0.5783, -1.07044],
+            [-0.73978, -0.03341, -1.4004],
+            [6.77978, -4.81632, 8.15264],
+            [-1.9139, -0.00236, -0.00405],
+            [-0.72292, -6.71676, -4.19559],
+            [7.68415, -6.67015, -3.96154],
+            [2.21882, -0.67411, 2.22216],
+            [-3.48945, -1.37126, 4.30832],
+            [1.85051, -2.50501, 7.66174],
+            [4.9131, -2.63263, 2.13734],
+            [-3.38528, -0.0072, -0.02655],
+            [5.24561, -9.07134, 2.61141],
+            [-0.80768, -0.00832, -0.56253],
+            [-0.85104, 7e-5, -0.00277],
+            [-4.02273, -5.20176, 3.7427],
+            [-5.41439, -0.73591, 1.05053],
+            [0.91396, -0.00156, 0.0101],
+        ],
+        &[
+            [6.32945, 2.70166, 2.8595],
+            [-5.36355, 6.05975, -0.31695],
+            [2.88142, 0.04798, 0.1631],
+            [0.2378, 0.14644, -0.94801],
+            [-4.89696, 1.76412, -7.4564],
+            [2.88779, 6.307, -2.61876],
+            [-4.88303, 5.61573, 1.26683],
+            [0.01335, -7e-5, 0.00501],
+            [5.65525, 4.68029, -1.27874],
+            [-8.55161, 2.45125, 0.18329],
+            [0.74074, 0.17684, 3.43687],
+            [-1.88455, 1.63041, 9.09427],
+            [-1.35655, 0.05772, 1.43821],
+            [-1.82884, 0.02412, -0.04385],
+            [0.77809, 0.99339, -4.04137],
+            [-5.83066, 1.61033, -5.45944],
+            [0.97927, 8.19031, -0.36745],
+            [-1.42418, 0.09157, -0.59879],
+            [4.95759, 2.54393, -5.58865],
+            [7.43818, 1.18028, -3.456],
+            [3.07674, 6.09072, 4.53157],
+            [0.01281, 7.36181, 1.4883],
+            [3.58095, 0.62896, 6.52522],
+            [7.49164, 0.54896, -0.3651],
+            [-7.2477, 0.31042, -0.66286],
+            [-2.69948, 0.57432, -3.14829],
+        ],
+    ],
+    [
+        &[
+            [6.24192, -0.52923, 0.39221],
+            [-0.59103, -6.48006, -8.20741],
+            [0.83511, 7e-5, 0.58401],
+            [0.65338, -0.02735, -1.80969],
+            [-1.65536, -2.33052, 9.12726],
+            [6.30078, -3.37704, 1.58125],
+            [1.4815, -0.32189, 6.0161],
+            [5.84757, -0.16038, 3.69765],
+            [-8.3292, -1.58077, -9.34579],
+            [1.1738, -3.44586, 7.27303],
+            [5.62071, -5.08268, -6.17698],
+            [5.87869, -2.6075, -6.0758],
+            [6.05368, -0.86623, -4.77904],
+            [0.93326, -0.00601, -0.08464],
+            [0.60057, -0.00068, 0.58437],
+            [6.63622, -1.6556, 1.58161],
+            [6.08751, -3.37875, -4.29883],
+            [0.36486, -0.00703, -0.19569],
+            [-1.55785, -0.09538, -1.56119],
+            [-4.27671, -9.28652, 6.08384],
+            [-4.91174, -0.71608, 1.69162],
+            [0.80907, -0.06794, 1.893],
+            [-0.59897, -0.08015, 0.38397],
+            [5.46963, -6.28576, -0.82995],
+            [-1.33996, -9.52437, 0.07942],
+            [0.60964, -0.00237, 0.66692],
+            [-0.52228, -0.02353, -0.63601],
+            [4.2508, -8.52301, -1.07385],
+            [4.23768, -0.64461, -5.63554],
+            [2.59336, -0.14765, 4.04106],
+            [0.64551, -0.00029, 0.58459],
+        ],
+        &[
+            [4.85244, 0.55399, -0.91563],
+            [2.73411, 1.23429, -5.87234],
+            [-8.37335, 0.41533, 5.66794],
+            [-0.79604, 0.00189, -0.75873],
+            [4.73672, 3.6795, -7.06094],
+            [-2.17326, 0.28791, 6.1036],
+            [2.06105, 0.93427, -4.82944],
+            [-7.83729, 6.82534, -3.75082],
+            [0.64561, -0.00028, 0.58437],
+            [-4.5073, 6.94744, 3.85471],
+            [6.91076, 1.90018, 7.04825],
+            [-5.2665, 2.43774, -5.42549],
+            [-0.21024, -0.0013, 0.04578],
+            [-1.18222, 1.59959, 7.89804],
+            [-9.82676, 1.04462, -4.55197],
+            [0.67077, 8.70525, 0.73794],
+            [3.73832, 0.50696, 5.79891],
+            [7.83628, 4.8361, 0.79164],
+            [-3.37485, 0.04706, -2.08087],
+            [-1.5807, 0.11317, 3.42274],
+            [-1.18685, 7.91325, 2.90465],
+            [8.35942, 2.62366, -2.98802],
+        ],
+    ],
+    [
+        &[
+            [-0.09189, -0.0193, 0.2031],
+            [-0.0262, 0.00035, 0.01854],
+            [-0.19337, -2.16177, -3.38902],
+            [-0.34269, 0.00393, 0.00443],
+            [3.73637, -1.70984, -0.88788],
+            [-2.94885, -1.05256, -2.0588],
+            [-0.1199, -0.0814, -3.85399],
+            [-1.42727, 0.00804, -0.012],
+            [-2.00407, -0.75226, 1.31545],
+            [2.97923, -3.52491, 1.55155],
+            [1.93333, -0.06897, 0.15027],
+            [0.5262, -0.00681, 0.05032],
+            [3.18492, -0.96566, 1.25432],
+            [0.08785, 0.00215, -0.22527],
+            [0.78349, -0.69869, -3.853],
+            [-0.01766, -0.00247, 0.0694],
+            [-0.00196, 0.00261, -1.16663],
+            [-2.82816, -0.06682, -0.88691],
+            [-4.87933, -1.20626, -0.1353],
+            [-0.40465, -1.89988, 2.82846],
+            [3.34761, -3.63652, -1.11054],
+            [1.70252, -3.38182, 2.06271],
+            [0.79569, -0.01134, 0.03834],
+            [0.05249, -3.6088, -0.76442],
+            [3.38271, -0.55072, -3.5191],
+            [-0.00693, 0.00217, -0.09887],
+            [-0.39656, -0.85042, 2.19439],
+            [0.85073, -0.22914, 0.6762],
+        ],
+        &[
+            [-0.34178, 0.0048, 0.00223],
+            [-0.05355, 0.00172, 0.02037],
+            [1.53566, 2.35867, 3.44436],
+            [2.7213, 2.18939, -3.74172],
+            [-3.76018, 0.29001, 1.88884],
+            [-1.27055, 0.13696, -0.46839],
+            [3.0088, 0.23597, 0.06228],
+            [-0.0505, 0.67998, -1.9281],
+            [-1.09111, 0.05732, -0.30426],
+            [-2.51046, 3.78448, 1.91241],
+            [-1.8289, 0.0451, -0.08634],
+            [-1.00616, 0.47132, 5.37536],
+            [0.89603, 0.25728, -1.11403],
+            [1.29275, 3.54127, 1.04494],
+            [2.08696, 0.54073, -1.99084],
+            [-1.39676, 1.36364, -2.4335],
+            [-0.06317, 0.0038, -0.00246],
+            [-0.93376, 2.58639, 3.29225],
+            [-0.42517, 1.79422, -3.60011],
+            [0.6799, 0.0055, 1.08397],
+            [1.01972, 0.03174, 0.2988],
+            [0.69477, 0.00683, 0.08844],
+            [-1.31363, 0.03319, 1.80445],
+            [-0.82535, 2.91003, -0.96053],
+        ],
+    ],
+    [
+        &[
+            [-4.5753, -1.6884, -0.6233],
+            [-0.7676, -2.3605, 4.909],
+            [-2.8035, -5.7114, 2.4011],
+            [3.6928, -3.3895, 3.2447],
+            [-3.6557, -0.5456, 3.553],
+            [-0.7551, -0.0015, 0.0389],
+            [1.5378, -0.1477, -1.1446],
+            [5.6462, -0.8693, -3.0533],
+            [1.307, -3.083, 4.3328],
+            [-0.1101, -0.0258, 1.514],
+            [-3.3542, -0.569, -0.693],
+            [-0.3107, -0.0007, -0.0307],
+            [-2.9857, -0.0476, -0.1597],
+            [0.389, -0.0018, 0.2529],
+            [-1.5014, -0.5297, 5.776],
+            [0.2163, -4.8961, -5.0112],
+            [0.006, -0.0003, 0.0028],
+            [-0.0354, -0.0004, -0.0069],
+            [-1.4529, -0.6493, -2.6171],
+            [-3.4217, -5.9259, 1.1643],
+            [-0.3147, -0.126, 3.1928],
+            [2.8246, -0.4645, 3.25],
+            [0.061, -0.0235, -0.2808],
+            [0.3299, -0.0074, 0.6768],
+            [-3.7418, -1.3471, 3.4555],
+            [3.6785, -0.0706, 1.5575],
+            [0.2482, -1.8131, -4.6057],
+            [1.0848, -0.3711, -3.0833],
+            [-2.4115, -3.8864, -2.5138],
+        ],
+        &[
+            [-3.9217, 1.1203, -2.8408],
+            [-0.3742, 0.3708, 3.1565],
+            [-3.5723, 2.3397, -2.6846],
+            [-0.0122, 0.0702, 0.0027],
+            [-1.0768, 3.3757, -3.2211],
+            [-0.1549, 6.9083, 2.9041],
+            [-6.1713, 0.1974, -0.8422],
+            [3.2204, 4.6523, -3.3461],
+            [3.4941, 0.2635, 1.2413],
+            [4.4354, 3.4844, 3.3389],
+            [-0.0452, 0.0711, 0.0195],
+            [-1.4248, 0.2141, 1.4855],
+            [1.5005, 0.1118, -1.433],
+            [2.6346, 0.2618, -2.1094],
+            [-1.5182, 1.047, -3.3167],
+            [0.7882, 3.9697, -3.3081],
+            [4.8459, 3.0308, -4.162],
+            [0.6072, 0.0715, -0.2165],
+            [-2.0879, 0.7882, 5.3337],
+            [3.397, 0.1015, 0.443],
+            [1.1407, 2.338, -6.0531],
+            [-1.7103, 0.0782, -0.1937],
+            [0.9323, 0.0723, 0.0778],
+            [-1.1276, 0.0737, -0.1756],
+        ],
+    ],
+];
diff --git a/acceptance/tests/support/p06_judge.rs b/acceptance/tests/support/p06_judge.rs
new file mode 100644
index 0000000..62bb2a7
--- /dev/null
+++ b/acceptance/tests/support/p06_judge.rs
@@ -0,0 +1,318 @@
+//! The pass rules of AT-06-01, AT-06-04 and AT-06-06 for one pair of shapes, and the wrong models
+//! they must reject (`docs/spec/ACCEPTANCE.md` section 1, "N-oracle"). The engine's answer and a
+//! wrong model's go through the same rule. Nothing here comes from the engine; the tolerances
+//! are the test's ([`Limits`]), with their reasons there.
+
+use super::distance::gap;
+use super::overlap::{angle, overlap};
+use super::region::to_surface;
+use super::shapes::{Kind, Placed, Solid, overlap_along};
+use crate::p03::num::*;
+
+/// What a pass rule allows.
+#[derive(Clone, Copy, Debug)]
+pub struct Limits {
+    /// Of a distance or a depth: this share of it plus this length.
+    pub share: f64,
+    pub length: f64,
+    /// Of a normal, in radians.
+    pub normal: f64,
+    /// Of a contact point: how far it may be from the surface it lies on.
+    pub point: f64,
+    /// A manifold of two polytopes may take a face over an edge direction that is better by less
+    /// than this share of the depth plus this length (`docs/spec/MATH.md` 6.4).
+    pub face_share: f64,
+    pub face_length: f64,
+}
+
+impl Limits {
+    pub fn of(&self, x: f64) -> f64 {
+        self.share * x.abs() + self.length
+    }
+}
+
+/// What an engine, or a wrong model of one, says about a pair. World axes.
+#[derive(Clone, Debug)]
+pub struct Answer {
+    pub distance: f64,
+    /// The least depth and its direction; `None`: apart.
+    pub depth: Option<(f64, V3)>,
+    pub normal: V3,
+    pub points: Vec<Touching>,
+}
+
+/// One contact point: where it is on each surface, and the gap there.
+#[derive(Clone, Copy, Debug)]
+pub struct Touching {
+    pub on_a: V3,
+    pub on_b: V3,
+    pub separation: f64,
+}
+
+/// What the oracles say about a pair.
+#[derive(Clone, Debug)]
+pub enum Truth {
+    Apart(f64),
+    Overlapping {
+        depth: f64,
+        normals: Vec<V3>,
+        unique: bool,
+    },
+}
+
+pub fn truth(a: &Placed, b: &Placed) -> Truth {
+    match overlap(a, b) {
+        Some(o) => Truth::Overlapping {
+            depth: o.depth,
+            normals: o.normals,
+            unique: o.unique,
+        },
+        None => Truth::Apart(gap(a, b).distance),
+    }
+}
+
+/// `Err` says what is wrong. `more` is added to every length: 0 but for AT-06-04 and AT-06-06.
+pub fn judge(
+    (a, b): (&Placed, &Placed),
+    truth: &Truth,
+    margin: f64,
+    got: &Answer,
+    limits: &Limits,
+    more: f64,
+) -> Result<(), String> {
+    let near = |x: f64, want: f64| (x - want).abs() <= limits.of(want) + more;
+    let small = limits.of(0.0) + more;
+    let fail = |what: String| {
+        Err(format!(
+            "{what}; the oracle: {truth:?}; the answer: {got:?}"
+        ))
+    };
+    // Two polytopes may take a face where an edge direction is a little better.
+    let polytopes = [a, b]
+        .iter()
+        .all(|s| matches!(s.shape.solid, Solid::Poly(_)));
+    match truth {
+        Truth::Apart(gap) => {
+            if !near(got.distance, *gap) {
+                return fail(format!("the distance is {}", got.distance));
+            }
+            if let Some((depth, _)) = got.depth
+                && !(*gap <= limits.of(*gap) + more && within(depth.abs(), small))
+            {
+                return fail(format!("a depth of {depth} for shapes that are apart"));
+            }
+            if *gap > margin + limits.of(*gap) + more && !got.points.is_empty() {
+                return fail("contact points beyond the pair margin".into());
+            }
+            if *gap < margin - limits.of(*gap) - more {
+                if got.points.is_empty() {
+                    return fail("no contact point inside the pair margin".into());
+                }
+                // The rule for the contact normal of an overlap, at a depth of 0.
+                let room = if polytopes { limits.face_length } else { 0.0 };
+                if !within(overlap_along(a, b, got.normal), room + small) {
+                    return fail("the contact normal does not part the shapes".into());
+                }
+            }
+            for p in &got.points {
+                if !(p.separation >= -small && p.separation <= margin + limits.of(margin) + more) {
+                    return fail("a contact point with a gap that cannot be".into());
+                }
+            }
+        }
+        Truth::Overlapping {
+            depth,
+            normals,
+            unique,
+        } => {
+            if !within(got.distance.abs(), if *depth > small { 0.0 } else { small }) {
+                return fail(format!("the distance is {}", got.distance));
+            }
+            depth_is_right((a, b), (*depth, normals, *unique), got.depth, limits, more)
+                .or_else(fail)?;
+            if got.points.is_empty() {
+                return fail("no contact point although the shapes overlap".into());
+            }
+            let room = if polytopes {
+                limits.face_share * depth + limits.face_length
+            } else {
+                0.0
+            } + limits.of(*depth)
+                + more;
+            if !within(overlap_along(a, b, got.normal), depth + room) {
+                return fail(format!(
+                    "the contact normal needs a move of {}",
+                    overlap_along(a, b, got.normal)
+                ));
+            }
+            if !polytopes && *depth > small {
+                normal_is_least((a, b), got.normal, (*depth, normals, *unique), limits, more)
+                    .or_else(|e| fail(format!("the contact normal: {e}")))?;
+            }
+            let deepest = got
+                .points
+                .iter()
+                .map(|p| -p.separation)
+                .fold(f64::NEG_INFINITY, f64::max);
+            if !within((deepest - depth).abs(), room) {
+                return fail(format!("the deepest contact point is {deepest} deep"));
+            }
+        }
+    }
+    points_are_on_the_shapes((a, b), got, limits, more).or_else(fail)
+}
+
+/// The least depth and its direction, of two shapes that overlap.
+pub fn depth_is_right(
+    pair: (&Placed, &Placed),
+    (depth, normals, unique): (f64, &[V3], bool),
+    got: Option<(f64, V3)>,
+    limits: &Limits,
+    more: f64,
+) -> Result<(), String> {
+    let small = limits.of(0.0) + more;
+    match got {
+        None if depth <= small => Ok(()),
+        None => Err("the shapes are said to be apart".into()),
+        Some((d, _)) if !within((d - depth).abs(), limits.of(depth) + more) => {
+            Err(format!("the depth is {d}"))
+        }
+        Some(_) if depth <= small => Ok(()),
+        Some((_, n)) => normal_is_least(pair, n, (depth, normals, unique), limits, more)
+            .map_err(|e| format!("the direction of the depth: {e}")),
+    }
+}
+
+/// Unit length, and within the limit of the least direction; where that is not one direction, any
+/// whose depth is the least.
+fn normal_is_least(
+    (a, b): (&Placed, &Placed),
+    n: V3,
+    (depth, normals, unique): (f64, &[V3], bool),
+    limits: &Limits,
+    more: f64,
+) -> Result<(), String> {
+    if !within((norm(n) - 1.0).abs(), 1e-6) {
+        return Err(format!("{n:?} is not of unit length"));
+    }
+    let off = normals
+        .iter()
+        .map(|m| angle(n, *m))
+        .fold(f64::INFINITY, f64::min);
+    let along = overlap_along(a, b, n);
+    if off <= limits.normal || !unique && along <= depth + limits.of(depth) + more {
+        return Ok(());
+    }
+    Err(format!(
+        "{n:?} is off by {off} rad and needs a move of {along}"
+    ))
+}
+
+/// Each point is on both surfaces, and its gap is the way from one to the other along the normal.
+pub fn points_are_on_the_shapes(
+    (a, b): (&Placed, &Placed),
+    got: &Answer,
+    limits: &Limits,
+    more: f64,
+) -> Result<(), String> {
+    let room = limits.point + more;
+    if !got.points.is_empty() && !within((norm(got.normal) - 1.0).abs(), 1e-6) {
+        return Err(format!(
+            "the contact normal {:?} is not of unit length",
+            got.normal
+        ));
+    }
+    for p in &got.points {
+        for (shape, on, name) in [(a, p.on_a, "first"), (b, p.on_b, "second")] {
+            let off = to_surface(shape, on);
+            if !within(off, room) {
+                return Err(format!(
+                    "{p:?} is {off} from the surface of the {name} shape"
+                ));
+            }
+        }
+        let way = sub(sub(p.on_b, p.on_a), scale(got.normal, p.separation));
+        if !within(norm(way), room) {
+            return Err(format!(
+                "{p:?}: the two places are not its gap apart along the normal"
+            ));
+        }
+    }
+    Ok(())
+}
+
+// ---------------------------------------------------------------- wrong models
+
+/// A model that takes the ball around each shape for the shape.
+pub fn balls(a: &Placed, b: &Placed, margin: f64) -> Answer {
+    let ((p, r), (q, s)) = (a.ball(), b.ball());
+    let d = norm(sub(q, p));
+    let n = if d > 0.0 {
+        scale(sub(q, p), 1.0 / d)
+    } else {
+        [0.0, 1.0, 0.0]
+    };
+    let gap = d - r - s;
+    let points = if gap <= margin {
+        vec![Touching {
+            on_a: add(p, scale(n, r)),
+            on_b: sub(q, scale(n, s)),
+            separation: gap,
+        }]
+    } else {
+        Vec::new()
+    };
+    Answer {
+        distance: gap.max(0.0),
+        depth: (gap <= 0.0).then_some((-gap, n)),
+        normal: n,
+        points,
+    }
+}
+
+/// The least depth of two boxes from corners that are kept in `f32` **world** coordinates, with
+/// every edge the difference of two of them: the way that loses the small digits far from the
+/// origin (AT-06-04). The method is the right one, all 15 directions; only the frame and the
+/// width of the numbers differ. `None` if a direction parts the boxes.
+pub fn boxes_in_world_f32(a: &Placed, b: &Placed) -> Option<(f64, V3)> {
+    assert!(a.shape.kind == Kind::Box && b.shape.kind == Kind::Box);
+    let corners = |p: &Placed| p.core().into_iter().map(v3_to_f32).collect::<Vec<_>>();
+    let (ca, cb) = (corners(a), corners(b));
+    let dot32 = |u: &[f32; 3], v: &[f32; 3]| u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
+    let unit32 = |v: [f32; 3]| v.map(|x| x / dot32(&v, &v).sqrt());
+    // Corner 0 is the lowest; corners 1, 2 and 4 are its neighbours along the three axes.
+    let edges = |c: &[[f32; 3]]| {
+        [1, 2, 4].map(|k: usize| unit32([0, 1, 2].map(|i: usize| c[k][i] - c[0][i])))
+    };
+    let (ea, eb) = (edges(&ca), edges(&cb));
+    let mut axes: Vec<[f32; 3]> = ea.iter().chain(&eb).copied().collect();
+    for u in &ea {
+        for v in &eb {
+            let across = [
+                u[1] * v[2] - u[2] * v[1],
+                u[2] * v[0] - u[0] * v[2],
+                u[0] * v[1] - u[1] * v[0],
+            ];
+            if dot32(&across, &across) > 1e-6 {
+                axes.push(unit32(across));
+            }
+        }
+    }
+    let mut least = (f32::INFINITY, [0.0; 3]);
+    for axis in axes {
+        for n in [axis, axis.map(|x| -x)] {
+            let high = ca
+                .iter()
+                .map(|p| dot32(&n, p))
+                .fold(f32::NEG_INFINITY, f32::max);
+            let low = cb
+                .iter()
+                .map(|p| dot32(&n, p))
+                .fold(f32::INFINITY, f32::min);
+            if high - low < least.0 {
+                least = (high - low, n);
+            }
+        }
+    }
+    (least.0 >= 0.0).then(|| (f64::from(least.0), unit(v3_of(least.1))))
+}
diff --git a/acceptance/tests/support/p06_overlap.rs b/acceptance/tests/support/p06_overlap.rs
new file mode 100644
index 0000000..c7a1656
--- /dev/null
+++ b/acceptance/tests/support/p06_overlap.rs
@@ -0,0 +1,149 @@
+//! The overlap checker (`docs/spec/ACCEPTANCE.md` section 1, "Independent oracles"): whether two
+//! shapes overlap and, if they do, the least depth and its direction. In `f64`; nothing here
+//! comes from the engine.
+//!
+//! Two polytopes: a brute-force separating-axis test over every face normal and every pair of
+//! edges, both ways along each, **with nothing pruned**. A round shape against a polytope: if its
+//! centre or axis is outside, the radius less the distance oracle's distance; if it is inside
+//! or cuts in, the radius plus the least depth over every face normal, for a segment also its
+//! direction crossed with every edge. Two round shapes: closed forms.
+//!
+//! **It gives no distance.** For two shapes that are apart it says so and nothing more.
+
+use super::distance::core_distance;
+use super::shapes::{Placed, Solid, overlap_along};
+use crate::p03::num::*;
+
+/// Two shapes that overlap or touch.
+#[derive(Clone, Debug)]
+pub struct Overlap {
+    /// How far the second must move to end it; the least over all directions.
+    pub depth: f64,
+    /// Every direction found whose depth is the least, to within a tenth of the tolerance; from
+    /// the first shape to the second. The first is the best.
+    pub normals: Vec<V3>,
+    /// Whether they are all one direction, to within a tenth of a degree.
+    pub unique: bool,
+    /// Lengths may change by about this much, in metres, before the direction does: how much
+    /// deeper the next best direction is; for round shapes, what turns the line between two
+    /// points that are this near by a tenth of a degree.
+    pub steady: f64,
+}
+
+/// How near two depths are to be "the same least one": a tenth of the 2e-5 m and the 1e-4 the
+/// answers are held to.
+fn same(depth: f64) -> f64 {
+    2.0e-6 + 1.0e-5 * depth
+}
+
+/// A tenth of a degree.
+const ONE_DIRECTION: f64 = 0.001_745;
+
+/// Below this distance of the cores the direction between them is made of rounding: 1e-6 m is 8
+/// steps of `f32` at 1 m. The normal is then judged as one that is not unique.
+const NO_DIRECTION: f64 = 1.0e-6;
+
+/// The angle between two unit vectors, exact for small ones.
+pub fn angle(a: V3, b: V3) -> f64 {
+    norm(cross(a, b)).atan2(dot(a, b))
+}
+
+/// `None` if the shapes are apart.
+pub fn overlap(a: &Placed, b: &Placed) -> Option<Overlap> {
+    let radii = a.radius() + b.radius();
+    let round = [a, b]
+        .iter()
+        .any(|s| matches!(s.shape.solid, Solid::Round { .. }));
+    let mut axes: Vec<V3> = Vec::new();
+    if round
+        && let Some(core) = core_distance(a, b)
+        && core.distance > 0.0
+    {
+        if core.distance > radii {
+            return None;
+        }
+        return Some(Overlap {
+            depth: radii - core.distance,
+            normals: vec![unit(sub(core.on_b, core.on_a))],
+            unique: core.distance > NO_DIRECTION,
+            steady: core.distance * ONE_DIRECTION,
+        });
+    }
+    let (edges_a, edges_b) = (edge_directions(a), edge_directions(b));
+    for shape in [a, b] {
+        if let Some(poly) = shape.shape.poly() {
+            axes.extend(poly.faces.iter().map(|f| mat_vec(shape.rot, f.normal)));
+        }
+    }
+    for u in &edges_a {
+        for v in &edges_b {
+            let across = cross(*u, *v);
+            let sine = norm(across);
+            // Two edges along one line have no direction square to both that is their own; every
+            // direction there is belongs to a face or another edge.
+            if sine > 1e-9 {
+                axes.push(scale(across, 1.0 / sine));
+            }
+        }
+    }
+    if a.shape.poly().is_none() && b.shape.poly().is_none() {
+        // The axes meet, or the centres: any direction square to what there is of them.
+        let along: Vec<V3> = edges_a.iter().chain(&edges_b).copied().collect();
+        axes.extend(square_to(&along));
+    }
+    let mut all: Vec<(f64, V3)> = Vec::new();
+    for axis in axes {
+        for n in [axis, scale(axis, -1.0)] {
+            all.push((overlap_along(a, b, n), n));
+        }
+    }
+    let mut best = all[0];
+    for one in &all {
+        if one.0 < best.0 {
+            best = *one;
+        }
+    }
+    if best.0 < 0.0 {
+        return None;
+    }
+    let limit = best.0 + same(best.0);
+    let mut normals = vec![best.1];
+    normals.extend(all.iter().filter(|one| one.0 <= limit).map(|one| one.1));
+    let others = all
+        .iter()
+        .filter(|one| angle(one.1, best.1) >= ONE_DIRECTION);
+    let next = others.map(|one| one.0).fold(f64::INFINITY, f64::min);
+    Some(Overlap {
+        depth: best.0,
+        normals,
+        unique: next > limit,
+        steady: next - best.0,
+    })
+}
+
+/// Unit vectors along every edge, in the world; along the axis of a capsule; none for a sphere.
+fn edge_directions(p: &Placed) -> Vec<V3> {
+    match &p.shape.solid {
+        Solid::Round { half_height, .. } if *half_height == 0.0 => Vec::new(),
+        Solid::Round { .. } => vec![mat_vec(p.rot, [0.0, 1.0, 0.0])],
+        Solid::Poly(poly) => poly
+            .edges
+            .iter()
+            .map(|[u, v]| mat_vec(p.rot, unit(sub(poly.corners[*v], poly.corners[*u]))))
+            .collect(),
+    }
+}
+
+/// Some directions square to the one or two given ones, or any three if there are none.
+fn square_to(along: &[V3]) -> Vec<V3> {
+    let any = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
+    match along {
+        [] => any.to_vec(),
+        [u, ..] => any
+            .iter()
+            .map(|x| cross(*u, *x))
+            .filter(|x| norm(*x) > 0.5)
+            .map(unit)
+            .collect(),
+    }
+}
diff --git a/acceptance/tests/support/p06_region.rs b/acceptance/tests/support/p06_region.rs
new file mode 100644
index 0000000..f3013c0
--- /dev/null
+++ b/acceptance/tests/support/p06_region.rs
@@ -0,0 +1,344 @@
+//! The true contact polygon of two flat faces, in `f64`, for AT-06-02 and AT-06-06. Nothing here
+//! comes from the engine.
+//!
+//! The polygon is where the two faces lie over each other, seen along the reference face's
+//! normal, and where the gap between them is at most the pair margin (`docs/spec/MATH.md` 6.5).
+//! It is a set of half-planes in the plane of the reference face: one for each side of each face,
+//! and one for the margin. **Its corners are found by brute force:** every two border lines are
+//! crossed, and a crossing counts if it is inside all the others. That is not how a clipping
+//! algorithm works, and it has no order in it.
+
+use super::distance::{segments, surface};
+use super::shapes::{Placed, Poly, Solid};
+use crate::p03::num::*;
+
+/// A border line: inside is `n . x <= d`.
+#[derive(Clone, Copy, Debug)]
+struct Side {
+    n: [f64; 2],
+    d: f64,
+}
+
+/// The polygon, and the plane it lies in.
+#[derive(Clone, Debug)]
+pub struct Region {
+    origin: V3,
+    x: V3,
+    y: V3,
+    /// Out of the reference face; unit length, world axes.
+    pub normal: V3,
+    /// The corners, counter-clockwise about `normal`, in the plane.
+    pub corners: Vec<[f64; 2]>,
+    /// The gap between the faces along `normal`: at the origin of the plane, and how it grows.
+    gap: f64,
+    slope: [f64; 2],
+}
+
+/// A corner this little higher than the deepest one, in metres, is as deep as any: the length that
+/// AT-06-01's rule leaves to the depth of a contact.
+const AS_DEEP: f64 = 1.0e-4;
+
+impl Region {
+    /// The point of the plane under a world point.
+    pub fn flat(&self, p: V3) -> [f64; 2] {
+        let d = sub(p, self.origin);
+        [dot(d, self.x), dot(d, self.y)]
+    }
+
+    pub fn area(&self) -> f64 {
+        area(&self.corners)
+    }
+
+    /// The gap between the two faces at a point of the plane.
+    pub fn gap_at(&self, p: [f64; 2]) -> f64 {
+        self.gap + self.slope[0] * p[0] + self.slope[1] * p[1]
+    }
+
+    /// The polygon of those corners at which the gap is at most `most`. (Not the polygon cut off at
+    /// that gap: that one has two more corners, and `region` gives it.)
+    pub fn up_to(&self, most: f64) -> Region {
+        let mut some = self.clone();
+        some.corners.retain(|p| self.gap_at(*p) <= most);
+        some
+    }
+
+    /// The largest area that four corners of the polygon can cover if one of them is as deep as any:
+    /// a contact without its deepest point does not say how deep it is (AT-06-01, and
+    /// `docs/spec/MATH.md` 6.6, which begins with that point). No four points of a convex polygon
+    /// cover more than four of its corners. It is the whole polygon if that has four corners or
+    /// fewer.
+    pub fn best_four(&self) -> f64 {
+        let deep = self.as_deep_as_any();
+        self.best_four_with(|four| four.iter().any(|m| deep[*m]))
+    }
+
+    /// The same where the shape stands on an edge: a side of the polygon from a corner that is as
+    /// deep as any, which rises by less than a tenth of a degree or ends as deep. A right answer may
+    /// keep both ends of it, whatever that costs, or the shape could turn about the one that is
+    /// left (`docs/spec/MATH.md` 6.6). With several such sides, the least that one of them allows.
+    pub fn best_four_on_an_edge(&self) -> f64 {
+        const LIES: f64 = 1.75e-3;
+        let (deep, c, n) = (self.as_deep_as_any(), &self.corners, self.corners.len());
+        let lies = |u: usize, v: usize| {
+            let long = (c[v][0] - c[u][0]).hypot(c[v][1] - c[u][1]);
+            let rise = (self.gap_at(c[v]) - self.gap_at(c[u])).abs();
+            deep[u] && deep[v] || (deep[u] || deep[v]) && rise <= LIES * long + AS_DEEP
+        };
+        (0..n)
+            .map(|k| (k, (k + 1) % n))
+            .filter(|(u, v)| lies(*u, *v))
+            .map(|(u, v)| self.best_four_with(|four| four.contains(&u) && four.contains(&v)))
+            .fold(self.best_four(), f64::min)
+    }
+
+    fn as_deep_as_any(&self) -> Vec<bool> {
+        let gaps: Vec<f64> = self.corners.iter().map(|p| self.gap_at(*p)).collect();
+        let least = gaps.iter().copied().fold(f64::INFINITY, f64::min);
+        gaps.iter().map(|gap| *gap <= least + AS_DEEP).collect()
+    }
+
+    fn best_four_with(&self, may: impl Fn(&[usize; 4]) -> bool) -> f64 {
+        let c = &self.corners;
+        let n = c.len();
+        if n <= 4 {
+            return self.area();
+        }
+        let mut best: f64 = 0.0;
+        for i in 0..n {
+            for j in i + 1..n {
+                for k in j + 1..n {
+                    for l in k + 1..n {
+                        if may(&[i, j, k, l]) {
+                            best = best.max(area(&[c[i], c[j], c[k], c[l]]));
+                        }
+                    }
+                }
+            }
+        }
+        best
+    }
+}
+
+/// Twice the area of the triangle `u v p`: above zero if `p` is on the left of `u v`.
+fn turn(u: [f64; 2], v: [f64; 2], p: [f64; 2]) -> f64 {
+    (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0])
+}
+
+fn area(c: &[[f64; 2]]) -> f64 {
+    let n = c.len();
+    (0..n)
+        .map(|k| c[k][0] * c[(k + 1) % n][1] - c[(k + 1) % n][0] * c[k][1])
+        .sum::<f64>()
+        / 2.0
+}
+
+/// The area of the convex hull of a few points of the plane (at most four are ever asked for).
+pub fn hull_area(points: &[[f64; 2]]) -> f64 {
+    let n = points.len();
+    let mut border = Vec::new();
+    for i in 0..n {
+        for j in 0..n {
+            // `i j` is a side of the hull if nothing is on its right.
+            if i != j && points.iter().all(|p| turn(points[i], points[j], *p) >= 0.0) {
+                border.push((points[i], points[j]));
+            }
+        }
+    }
+    border
+        .iter()
+        .map(|(u, v)| u[0] * v[1] - v[0] * u[1])
+        .sum::<f64>()
+        / 2.0
+}
+
+/// How far `p` is outside the convex hull of a few points of the plane; 0 inside it. The hull is
+/// every triangle of them together, and one point or two are a hull too.
+pub fn outside(points: &[[f64; 2]], p: [f64; 2]) -> f64 {
+    let n = points.len();
+    let mut least = f64::INFINITY;
+    for i in 0..n {
+        for j in i..n {
+            let (u, v) = (points[i], points[j]);
+            let e = [v[0] - u[0], v[1] - u[1]];
+            let long = e[0] * e[0] + e[1] * e[1];
+            let along = (p[0] - u[0]) * e[0] + (p[1] - u[1]) * e[1];
+            let t = if long > 0.0 {
+                (along / long).clamp(0.0, 1.0)
+            } else {
+                0.0
+            };
+            least = least.min((p[0] - u[0] - t * e[0]).hypot(p[1] - u[1] - t * e[1]));
+            for w in &points[j..] {
+                let turns = [turn(u, v, p), turn(v, *w, p), turn(*w, u, p)];
+                if turn(u, v, *w) != 0.0
+                    && (turns.iter().all(|t| *t >= 0.0) || turns.iter().all(|t| *t <= 0.0))
+                {
+                    return 0.0;
+                }
+            }
+        }
+    }
+    least
+}
+
+fn face_in_world(p: &Placed, poly: &Poly, face: usize) -> (V3, Vec<V3>) {
+    let f = &poly.faces[face];
+    (
+        mat_vec(p.rot, f.normal),
+        f.corners
+            .iter()
+            .map(|i| p.to_world(poly.corners[*i]))
+            .collect(),
+    )
+}
+
+/// The region of the face `of_ref` of `reference` with the face `of_other` of `other`. `None` if
+/// they do not lie over each other within the margin.
+pub fn region(reference: (&Placed, usize), other: (&Placed, usize), margin: f64) -> Option<Region> {
+    let (poly_r, poly_o) = (reference.0.shape.poly()?, other.0.shape.poly()?);
+    let (normal, own) = face_in_world(reference.0, poly_r, reference.1);
+    let (against, theirs) = face_in_world(other.0, poly_o, other.1);
+    let origin = own[0];
+    let x = unit(sub(own[1], own[0]));
+    let mut region = Region {
+        origin,
+        x,
+        y: cross(normal, x),
+        normal,
+        corners: Vec::new(),
+        gap: 0.0,
+        slope: [0.0; 2],
+    };
+    let mut sides = Vec::new();
+    let mut borders = |loop_of: Vec<[f64; 2]>| {
+        let n = loop_of.len();
+        // The other face is wound the other way round, seen from here.
+        let sign = if area(&loop_of) >= 0.0 { 1.0 } else { -1.0 };
+        for k in 0..n {
+            let (u, v) = (loop_of[k], loop_of[(k + 1) % n]);
+            let out = [sign * (v[1] - u[1]), sign * (u[0] - v[0])];
+            let long = out[0].hypot(out[1]);
+            if long > 1e-12 {
+                let n = [out[0] / long, out[1] / long];
+                sides.push(Side {
+                    n,
+                    d: n[0] * u[0] + n[1] * u[1],
+                });
+            }
+        }
+    };
+    borders(own.iter().map(|p| region.flat(*p)).collect());
+    borders(theirs.iter().map(|p| region.flat(*p)).collect());
+    // The gap over the plane is a linear function: from the plane of the other face,
+    // `against . (x - theirs[0]) = 0`, along `normal`.
+    let lean = dot(against, normal);
+    if lean.abs() < 1e-6 {
+        return None;
+    }
+    let slope = [
+        -dot(against, region.x) / lean,
+        -dot(against, region.y) / lean,
+    ];
+    let at_origin = dot(against, sub(theirs[0], origin)) / lean;
+    let steep = slope[0].hypot(slope[1]);
+    if steep > 1e-12 {
+        sides.push(Side {
+            n: [slope[0] / steep, slope[1] / steep],
+            d: (margin - at_origin) / steep,
+        });
+    } else if at_origin > margin {
+        return None;
+    }
+    let size = own
+        .iter()
+        .map(|p| norm(sub(*p, origin)))
+        .fold(0.0, f64::max);
+    let eps = 1e-10 * size;
+    let mut found: Vec<[f64; 2]> = Vec::new();
+    for (i, s) in sides.iter().enumerate() {
+        for t in &sides[i + 1..] {
+            let det = s.n[0] * t.n[1] - s.n[1] * t.n[0];
+            if det.abs() < 1e-12 {
+                continue;
+            }
+            let p = [
+                (s.d * t.n[1] - t.d * s.n[1]) / det,
+                (s.n[0] * t.d - t.n[0] * s.d) / det,
+            ];
+            let inside = sides
+                .iter()
+                .all(|r| r.n[0] * p[0] + r.n[1] * p[1] <= r.d + eps);
+            // Corners closer than a hundredth of a millimetre are one: no answer is held to less.
+            if inside
+                && found
+                    .iter()
+                    .all(|q| (q[0] - p[0]).hypot(q[1] - p[1]) > 1e-5)
+            {
+                found.push(p);
+            }
+        }
+    }
+    if found.len() < 3 {
+        return None;
+    }
+    let n = found.len() as f64;
+    let middle = found
+        .iter()
+        .fold([0.0; 2], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
+    found.sort_by(|p, q| {
+        let angle = |r: &[f64; 2]| (r[1] - middle[1]).atan2(r[0] - middle[0]);
+        angle(p).total_cmp(&angle(q))
+    });
+    region.corners = found;
+    region.gap = at_origin;
+    region.slope = slope;
+    Some(region)
+}
+
+/// How far a world point is from the surface of a shape, from inside or from outside.
+pub fn to_surface(p: &Placed, x: V3) -> f64 {
+    match &p.shape.solid {
+        Solid::Round { radius, .. } => {
+            let core = p.core();
+            let (near, _) = segments(core[0], core[core.len() - 1], x, x);
+            (norm(sub(x, near)) - radius).abs()
+        }
+        Solid::Poly(poly) => surface(p, poly)
+            .iter()
+            .map(|face| norm(sub(x, face.closest(x))))
+            .fold(f64::INFINITY, f64::min),
+    }
+}
+
+/// The face whose normal is nearest to `n` (world), and the angle between them.
+pub fn face_along(p: &Placed, n: V3) -> Option<(usize, f64)> {
+    let poly = p.shape.poly()?;
+    let mut best = (0, f64::INFINITY);
+    for (k, face) in poly.faces.iter().enumerate() {
+        let off = super::overlap::angle(mat_vec(p.rot, face.normal), n);
+        if off < best.1 {
+            best = (k, off);
+        }
+    }
+    Some(best)
+}
+
+/// The faces of `p` that can meet a plane whose normal is `n` from the outside: those with a corner
+/// that is as far along `-n` as any, most against `n` first.
+pub fn faces_against(p: &Placed, n: V3) -> Vec<usize> {
+    let Some(poly) = p.shape.poly() else {
+        return Vec::new();
+    };
+    let height = |i: &usize| dot(p.to_world(poly.corners[*i]), n);
+    let all: Vec<usize> = (0..poly.corners.len()).collect();
+    let lowest = all.iter().map(height).fold(f64::INFINITY, f64::min);
+    let mut faces: Vec<(f64, usize)> = poly
+        .faces
+        .iter()
+        .enumerate()
+        .filter(|(_, f)| f.corners.iter().any(|i| height(i) <= lowest + 1e-5))
+        .map(|(k, f)| (dot(mat_vec(p.rot, f.normal), n), k))
+        .collect();
+    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
+    faces.into_iter().map(|(_, k)| k).collect()
+}
diff --git a/acceptance/tests/support/p06_shapes.rs b/acceptance/tests/support/p06_shapes.rs
new file mode 100644
index 0000000..045fbee
--- /dev/null
+++ b/acceptance/tests/support/p06_shapes.rs
@@ -0,0 +1,788 @@
+//! Shapes, poses and pairs for the Phase 6 oracles (`docs/spec/ACCEPTANCE.md` section 1 and
+//! AT-06-01 to AT-06-06). Nothing here comes from the engine.
+//!
+//! A polytope is its corners and its flat faces, found by brute force: every plane through three
+//! corners that has all the others on one side. Corners that lie in one plane make one face
+//! with as many corners, so a prism has polygons and not triangles. Every number is the exact
+//! `f64` of the `f32` the engine gets.
+
+use crate::p03::num::*;
+use crate::p03::rng::{Draw, Rng};
+use std::sync::Arc;
+
+/// The range of a shape's longest side, in metres (AT-06-01).
+pub const SMALLEST: f64 = 0.02;
+pub const LARGEST: f64 = 5.0;
+/// Needles and flat plates (AT-06-01).
+pub const ASPECT: f64 = 50.0;
+/// The largest size ratio of a pair (AT-06-01). With 5 m for the large shape the small one has
+/// 5 mm, below `SMALLEST`: the two ranges of AT-06-01 do not fit together otherwise (PLAN.md,
+/// "Unclear").
+pub const RATIO: f64 = 1.0e3;
+/// Corners this close to a plane, as a share of the size, lie in it. They are measured before
+/// they are stretched and rounded to `f32`, where nothing but `f64` rounding is in the way.
+const FLAT: f64 = 1.0e-9;
+
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum Kind {
+    Sphere,
+    Box,
+    Capsule,
+    Hull,
+}
+
+pub const KINDS: [Kind; 4] = [Kind::Sphere, Kind::Box, Kind::Capsule, Kind::Hull];
+
+/// The ten pairs of two kinds.
+pub fn kind_pairs() -> Vec<(Kind, Kind)> {
+    let mut all = Vec::new();
+    for (i, a) in KINDS.iter().enumerate() {
+        for b in &KINDS[i..] {
+            all.push((*a, *b));
+        }
+    }
+    all
+}
+
+/// A flat face: its corners counter-clockwise seen from outside, and its outward unit normal.
+#[derive(Clone, Debug)]
+pub struct Face {
+    pub normal: V3,
+    pub corners: Vec<usize>,
+}
+
+#[derive(Clone, Debug)]
+pub struct Poly {
+    pub corners: Vec<V3>,
+    pub faces: Vec<Face>,
+    pub edges: Vec<[usize; 2]>,
+}
+
+impl Poly {
+    /// The polytope of `rounded`, whose faces are those of `corners`. The one list is the other
+    /// stretched, turned and moved, and then rounded to `f32`: that keeps the faces, but the
+    /// rounded corners of a narrow one no longer lie in a plane that three of them would show.
+    pub fn new(corners: &[V3], rounded: &[V3]) -> Poly {
+        let mut poly = Poly::exact(corners);
+        poly.corners = rounded.to_vec();
+        for face in &mut poly.faces {
+            // Newell's normal: the sum of the triangles of a fan, each as heavy as its area.
+            let first = rounded[face.corners[0]];
+            let mut sum = [0.0; 3];
+            for two in face.corners[1..].windows(2) {
+                let (u, v) = (sub(rounded[two[0]], first), sub(rounded[two[1]], first));
+                sum = add(sum, cross(u, v));
+            }
+            face.normal = unit(sum);
+        }
+        poly
+    }
+
+    fn exact(corners: &[V3]) -> Poly {
+        let n = corners.len();
+        let extent = corners
+            .iter()
+            .map(|p| norm(sub(*p, corners[0])))
+            .fold(0.0, f64::max);
+        let eps = FLAT * extent;
+        let mut found: Vec<Vec<usize>> = Vec::new();
+        let mut faces: Vec<Face> = Vec::new();
+        for i in 0..n {
+            for j in i + 1..n {
+                for k in j + 1..n {
+                    let (a, b, c) = (corners[i], corners[j], corners[k]);
+                    let across = cross(sub(b, a), sub(c, a));
+                    let area = norm(across);
+                    // Three corners on a line say nothing about a plane. A sine of a millionth is
+                    // enough: `f64` rounding then moves the plane by a tenth of `FLAT`, or less.
+                    if area < 1e-6 * norm(sub(b, a)) * norm(sub(c, a))
+                        || area < 1e-6 * norm(sub(c, b)) * norm(sub(c, a))
+                    {
+                        continue;
+                    }
+                    let mut normal = scale(across, 1.0 / area);
+                    let height = |m: usize| dot(normal, sub(corners[m], a));
+                    let (mut above, mut below) = (false, false);
+                    for m in 0..n {
+                        above |= height(m) > eps;
+                        below |= height(m) < -eps;
+                        if above && below {
+                            break;
+                        }
+                    }
+                    if above && below {
+                        continue;
+                    }
+                    let on: Vec<usize> = (0..n).filter(|m| height(*m).abs() <= eps).collect();
+                    if above {
+                        normal = scale(normal, -1.0);
+                    }
+                    if found.contains(&on) {
+                        continue;
+                    }
+                    found.push(on.clone());
+                    faces.push(Face {
+                        normal,
+                        corners: around(corners, &on, normal),
+                    });
+                }
+            }
+        }
+        let mut edges: Vec<[usize; 2]> = Vec::new();
+        let mut directed: Vec<[usize; 2]> = Vec::new();
+        for face in &faces {
+            for (m, u) in face.corners.iter().enumerate() {
+                let v = face.corners[(m + 1) % face.corners.len()];
+                directed.push([*u, v]);
+                if *u < v {
+                    edges.push([*u, v]);
+                }
+            }
+        }
+        // A closed surface: every directed edge once, and its reverse once.
+        for [u, v] in &directed {
+            let times = |e: [usize; 2]| directed.iter().filter(|d| **d == e).count();
+            assert_eq!(
+                (times([*u, *v]), times([*v, *u])),
+                (1, 1),
+                "oracle: the faces found are not a closed surface: {corners:?}"
+            );
+        }
+        assert_eq!(n + faces.len(), edges.len() + 2, "oracle: Euler's formula");
+        Poly {
+            corners: corners.to_vec(),
+            faces,
+            edges,
+        }
+    }
+}
+
+/// The corners `on` of one plane, sorted by their angle around their middle.
+fn around(corners: &[V3], on: &[usize], normal: V3) -> Vec<usize> {
+    let mut middle = [0.0; 3];
+    for i in on {
+        middle = add(middle, scale(corners[*i], 1.0 / on.len() as f64));
+    }
+    let x = unit(sub(corners[on[0]], middle));
+    let y = cross(normal, x);
+    let mut sorted: Vec<(f64, usize)> = on
+        .iter()
+        .map(|i| {
+            let d = sub(corners[*i], middle);
+            (dot(d, y).atan2(dot(d, x)), *i)
+        })
+        .collect();
+    sorted.sort_by(|p, q| p.0.total_cmp(&q.0));
+    sorted.into_iter().map(|(_, i)| i).collect()
+}
+
+/// A shape in its own frame, as the oracles see it: a point or a segment along Y with a radius,
+/// or a polytope.
+#[derive(Clone, Debug)]
+pub enum Solid {
+    Round { half_height: f64, radius: f64 },
+    Poly(Arc<Poly>),
+}
+
+/// A shape with the `f32` numbers the engine gets.
+#[derive(Clone, Debug)]
+pub struct Shape {
+    pub kind: Kind,
+    /// Sphere: radius. Box: half sides. Capsule: half height and radius. Hull: nothing.
+    pub size: [f32; 3],
+    /// The corners of a hull.
+    pub points: Vec<[f32; 3]>,
+    pub solid: Solid,
+}
+
+impl Shape {
+    pub fn sphere(radius: f64) -> Shape {
+        let r = radius as f32;
+        Shape {
+            kind: Kind::Sphere,
+            size: [r, 0.0, 0.0],
+            points: Vec::new(),
+            solid: Solid::Round {
+                half_height: 0.0,
+                radius: f64::from(r),
+            },
+        }
+    }
+
+    pub fn capsule(half_height: f64, radius: f64) -> Shape {
+        let (h, r) = (half_height as f32, radius as f32);
+        Shape {
+            kind: Kind::Capsule,
+            size: [h, r, 0.0],
+            points: Vec::new(),
+            solid: Solid::Round {
+                half_height: f64::from(h),
+                radius: f64::from(r),
+            },
+        }
+    }
+
+    pub fn cuboid(half: V3) -> Shape {
+        let h = v3_to_f32(half);
+        let w = v3_of(h);
+        let corner = |k: usize| {
+            let side = |axis: usize| {
+                if k >> axis & 1 == 0 {
+                    -w[axis]
+                } else {
+                    w[axis]
+                }
+            };
+            [side(0), side(1), side(2)]
+        };
+        let corners: Vec<V3> = (0..8).map(corner).collect();
+        Shape {
+            kind: Kind::Box,
+            size: h,
+            points: Vec::new(),
+            solid: Solid::Poly(Arc::new(Poly::new(&unit_cube(), &corners))),
+        }
+    }
+
+    /// A hull of points that `f32` holds exactly.
+    pub fn hull(points: &[V3]) -> Shape {
+        Shape::hull_like(points, points)
+    }
+
+    /// A hull with the faces of `plain`, of which `points` is a stretched, turned and moved copy.
+    pub fn hull_like(plain: &[V3], points: &[V3]) -> Shape {
+        let points: Vec<[f32; 3]> = points.iter().map(|p| v3_to_f32(*p)).collect();
+        let corners: Vec<V3> = points.iter().map(|p| v3_of(*p)).collect();
+        Shape {
+            kind: Kind::Hull,
+            size: [0.0; 3],
+            points,
+            solid: Solid::Poly(Arc::new(Poly::new(plain, &corners))),
+        }
+    }
+
+    pub fn poly(&self) -> Option<&Poly> {
+        match &self.solid {
+            Solid::Poly(poly) => Some(poly),
+            Solid::Round { .. } => None,
+        }
+    }
+}
+
+/// A shape in the world: `x_world = pos + rot * x_shape`.
+#[derive(Clone, Debug)]
+pub struct Placed {
+    pub shape: Shape,
+    pub pos: V3,
+    pub rot: M3,
+    /// What the engine gets. `pos` and `rot` are its exact `f64`.
+    pub pos32: [f32; 3],
+    pub rot32: [f32; 4],
+}
+
+impl Placed {
+    pub fn new(shape: Shape, pos: V3, rot: Q4) -> Placed {
+        let (pos32, rot32) = (v3_to_f32(pos), q4_to_f32(rot));
+        Placed {
+            shape,
+            pos: v3_of(pos32),
+            rot: qmat(qnormalize(q4_of(rot32))),
+            pos32,
+            rot32,
+        }
+    }
+
+    /// The same shape turned about the world's origin by `turn` and then moved by `shift`.
+    pub fn moved(&self, turn: Q4, shift: V3) -> Placed {
+        Placed::new(
+            self.shape.clone(),
+            add(qrot(turn, self.pos), shift),
+            qmul(turn, q4_of(self.rot32)),
+        )
+    }
+
+    pub fn to_world(&self, p: V3) -> V3 {
+        add(self.pos, mat_vec(self.rot, p))
+    }
+
+    pub fn to_local(&self, p: V3) -> V3 {
+        mat_vec(mat_t(self.rot), sub(p, self.pos))
+    }
+
+    /// The points whose hull, grown by [`Placed::radius`], is the shape: a sphere's centre, the
+    /// two ends of a capsule's axis, or the corners.
+    pub fn core(&self) -> Vec<V3> {
+        match &self.shape.solid {
+            Solid::Round { half_height, .. } if *half_height == 0.0 => vec![self.pos],
+            Solid::Round { half_height, .. } => vec![
+                self.to_world([0.0, -half_height, 0.0]),
+                self.to_world([0.0, *half_height, 0.0]),
+            ],
+            Solid::Poly(poly) => poly.corners.iter().map(|c| self.to_world(*c)).collect(),
+        }
+    }
+
+    pub fn radius(&self) -> f64 {
+        match &self.shape.solid {
+            Solid::Round { radius, .. } => *radius,
+            Solid::Poly(_) => 0.0,
+        }
+    }
+
+    /// How far the shape reaches along the unit direction `d`: the largest `d . x`.
+    pub fn reach(&self, d: V3) -> f64 {
+        let core = self.core();
+        core.iter()
+            .map(|p| dot(*p, d))
+            .fold(f64::NEG_INFINITY, f64::max)
+            + self.radius()
+    }
+
+    /// A ball around the shape.
+    pub fn ball(&self) -> (V3, f64) {
+        let core = self.core();
+        let mut middle = [0.0; 3];
+        for p in &core {
+            middle = add(middle, scale(*p, 1.0 / core.len() as f64));
+        }
+        let far = core
+            .iter()
+            .map(|p| norm(sub(*p, middle)))
+            .fold(0.0, f64::max);
+        (middle, far + self.radius())
+    }
+}
+
+/// How far `b` must move along the unit direction `n` until the two only touch. Negative: the
+/// width of the gap between them along `n`.
+pub fn overlap_along(a: &Placed, b: &Placed, n: V3) -> f64 {
+    a.reach(n) + b.reach(scale(n, -1.0))
+}
+
+// ---------------------------------------------------------------- shapes from numbers
+
+/// How a shape is stretched.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum Form {
+    Plain,
+    Needle,
+    Plate,
+}
+
+/// The two shorter sides as shares of the longest.
+fn shares(rng: &mut Rng, form: Form) -> [f64; 2] {
+    match form {
+        Form::Plain => [rng.log_range(0.2, 1.0), rng.log_range(0.2, 1.0)],
+        Form::Needle => [1.0 / ASPECT, 1.0 / ASPECT],
+        Form::Plate => [1.0 / ASPECT, rng.log_range(0.5, 1.0)],
+    }
+}
+
+/// A shape whose longest side is `size`.
+pub fn shape_of(rng: &mut Rng, kind: Kind, size: f64, form: Form) -> Shape {
+    let half = size / 2.0;
+    match kind {
+        Kind::Sphere => Shape::sphere(half),
+        Kind::Capsule => {
+            let share = match form {
+                Form::Plain => rng.log_range(0.1, 1.0),
+                Form::Needle | Form::Plate => 1.0 / ASPECT,
+            };
+            Shape::capsule(half * (1.0 - share), half * share)
+        }
+        Kind::Box => {
+            let [s, t] = shares(rng, form);
+            let mut h = [half, half * s, half * t];
+            h.rotate_left(rng.int(0, 2) as usize);
+            Shape::cuboid(h)
+        }
+        Kind::Hull => {
+            let (plain, points) = hull_points(rng, size, form);
+            Shape::hull_like(&plain, &points)
+        }
+    }
+}
+
+/// The corners of a hull whose longest side is about `size`: points of an ellipsoid (4 to 64),
+/// a prism or a cut pyramid with 3 to 8 sides, or a box. Every third one is not around its own
+/// origin, and the prisms are turned before they are rounded to `f32`, so their faces are flat
+/// only to rounding, as those of a game's mesh. First the points before they are stretched, turned
+/// and moved, then after.
+fn hull_points(rng: &mut Rng, size: f64, form: Form) -> (Vec<V3>, Vec<V3>) {
+    let [s, t] = shares(rng, form);
+    let axes = [size / 2.0, size / 2.0 * s, size / 2.0 * t];
+    let plain: Vec<V3> = match rng.int(0, 4) {
+        0 | 1 => {
+            let count = match rng.int(0, 19) {
+                0 => 64,
+                1 => rng.int(20, 40),
+                _ => rng.int(4, 12),
+            };
+            ellipsoid(rng, count as usize)
+        }
+        2 | 3 => {
+            let sides = rng.int(3, 8);
+            let top = if rng.int(0, 1) == 0 {
+                1.0
+            } else {
+                rng.range(0.3, 0.9)
+            };
+            let start = rng.range(0.0, std::f64::consts::TAU);
+            let mut p = Vec::new();
+            for (y, r) in [(-1.0, 1.0), (1.0, top)] {
+                for k in 0..sides {
+                    let angle = start + std::f64::consts::TAU * k as f64 / sides as f64;
+                    p.push([r * angle.cos(), y, r * angle.sin()]);
+                }
+            }
+            p
+        }
+        _ => unit_cube(),
+    };
+    let turn = rng.quat();
+    let away = if rng.int(0, 2) == 0 {
+        scale(rng.unit_vec(), rng.range(0.0, size))
+    } else {
+        [0.0; 3]
+    };
+    let turned = rng.int(0, 1) == 0;
+    let points = plain
+        .iter()
+        .map(|p| {
+            let long = [p[0] * axes[0], p[1] * axes[1], p[2] * axes[2]];
+            add(if turned { qrot(turn, long) } else { long }, away)
+        })
+        .collect();
+    (plain, points)
+}
+
+/// The corners of the cube from -1 to 1; corner `k` is above zero on the axes whose bit is set.
+fn unit_cube() -> Vec<V3> {
+    (0..8)
+        .map(|k| [0, 1, 2].map(|axis| if k >> axis & 1 == 0 { -1.0 } else { 1.0 }))
+        .collect()
+}
+
+/// Points of the unit sphere that are not too close to each other and not all on one side, so
+/// that the hull has a body and every point is a corner of it.
+fn ellipsoid(rng: &mut Rng, count: usize) -> Vec<V3> {
+    let apart = 1.0 / (count as f64).sqrt();
+    loop {
+        let mut points: Vec<V3> = Vec::new();
+        for _ in 0..200 * count {
+            let p = rng.unit_vec();
+            if points.iter().all(|q| norm(sub(p, *q)) > apart) {
+                points.push(p);
+                if points.len() == count {
+                    break;
+                }
+            }
+        }
+        if points.len() == count && has_a_body(&points) {
+            return points;
+        }
+    }
+}
+
+/// Every face stands clear of the corners that are not on it, so that nobody can take two faces for
+/// one; and four points are not nearly flat. Among many points some are always near a face, so
+/// what "clear" is goes down with their number.
+fn has_a_body(points: &[V3]) -> bool {
+    let n = points.len();
+    let small = if n == 4 { 0.2 } else { 0.1 / (n * n) as f64 };
+    for i in 0..n {
+        for j in i + 1..n {
+            for k in j + 1..n {
+                let normal = unit(cross(sub(points[j], points[i]), sub(points[k], points[i])));
+                let (mut above, mut below, mut least) = (false, false, f64::INFINITY);
+                for m in 0..n {
+                    if m != i && m != j && m != k {
+                        let h = dot(normal, sub(points[m], points[i]));
+                        above |= h > 0.0;
+                        below |= h <= 0.0;
+                        least = least.min(h.abs());
+                        if above && below {
+                            break;
+                        }
+                    }
+                }
+                if !(above && below) && least < small {
+                    return false;
+                }
+            }
+        }
+    }
+    true
+}
+
+// ---------------------------------------------------------------- pairs
+
+/// What a pair of AT-06-01 is generated for. The first four fill the range from clearly apart to
+/// deeply overlapping; the others are the special cases of BRIEF section 9.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum Case {
+    Apart,
+    NearTheMargin,
+    Shallow,
+    Deep,
+    JustTouching,
+    TouchingExactly,
+    Inside,
+    ParallelEdges,
+    FaceToFace,
+    Needles,
+    Plates,
+    Ratio,
+}
+
+pub const CASES: [Case; 12] = [
+    Case::Apart,
+    Case::NearTheMargin,
+    Case::Shallow,
+    Case::Deep,
+    Case::JustTouching,
+    Case::TouchingExactly,
+    Case::Inside,
+    Case::ParallelEdges,
+    Case::FaceToFace,
+    Case::Needles,
+    Case::Plates,
+    Case::Ratio,
+];
+
+/// A pair of the two kinds for the case, with every pose random but for what the case fixes.
+/// `index` counts the pairs of this case: the first ones take the ends of the size range.
+pub fn pair(rng: &mut Rng, kinds: (Kind, Kind), case: Case, index: usize) -> (Placed, Placed) {
+    let mut draw = Draw::new(rng, index);
+    let mut sizes = [
+        draw.log_range(SMALLEST, LARGEST),
+        draw.log_range(SMALLEST, LARGEST),
+    ];
+    let form = match case {
+        Case::Needles => Form::Needle,
+        Case::Plates => Form::Plate,
+        _ => Form::Plain,
+    };
+    if case == Case::Ratio {
+        sizes = [LARGEST, LARGEST / rng.log_range(100.0, RATIO)];
+        if index < 2 {
+            sizes[1] = LARGEST / RATIO;
+        }
+        if index % 2 == 1 {
+            sizes.reverse();
+        }
+    }
+    if case == Case::Inside {
+        sizes[1] = sizes[0] * rng.log_range(0.02, 0.3);
+    }
+    if case == Case::TouchingExactly {
+        return touching_exactly(rng, kinds, sizes);
+    }
+    let a = shape_of(rng, kinds.0, sizes[0], form);
+    let b = shape_of(rng, kinds.1, sizes[1], form);
+    let least = sizes[0].min(sizes[1]);
+    let place = v3_scaled(rng, 1.0);
+    let turn = rng.quat();
+    let a = Placed::new(a, place, turn);
+    if case == Case::ParallelEdges
+        && index % 4 < 2
+        && let (Some(pa), Some(pb)) = (a.shape.poly(), b.poly())
+    {
+        let b = edge_along_edge(rng, (&a, pa), (&b, pb), least);
+        return (a, b);
+    }
+    let (rot, away) = match case {
+        Case::ParallelEdges | Case::FaceToFace => {
+            let (own, other) = (feature(rng, &a.shape, case), feature(rng, &b, case));
+            // The other shape's axis onto this one's (edges: the same way; faces: against it),
+            // then a turn about it.
+            let target = mat_vec(a.rot, own);
+            let target = if case == Case::FaceToFace {
+                scale(target, -1.0)
+            } else {
+                target
+            };
+            let spin = qexp(scale(target, rng.range(0.0, std::f64::consts::TAU)));
+            // Every second one only nearly parallel: from an angle that `f32` can just show to one
+            // that anybody can see.
+            let tilt = if index % 2 == 1 {
+                rng.log_range(1e-6, 0.1)
+            } else {
+                0.0
+            };
+            let tilt = qexp(scale(rng.unit_vec(), tilt));
+            let rot = qmul(tilt, qmul(spin, onto(other, target)));
+            let away = if case == Case::FaceToFace {
+                scale(target, -1.0)
+            } else {
+                // Somewhere square to the common edge.
+                unit(cross(target, rng.unit_vec()))
+            };
+            (rot, away)
+        }
+        _ => (rng.quat(), rng.unit_vec()),
+    };
+    // The distance the pair gets; below zero, how far it is pushed on after the touch.
+    let gap = match case {
+        // Along `away`, so the true distance is at least that.
+        Case::Apart => rng.log_range(1e-3, 1.0) * sizes[0].max(sizes[1]),
+        Case::NearTheMargin => rng.range(0.0, 0.04),
+        Case::Shallow => -rng.log_range(1e-3, 0.1) * least,
+        Case::Deep | Case::Inside => -rng.range(0.3, 1.0) * least,
+        Case::JustTouching => rng.range(-1e-6, 1e-6),
+        _ => match rng.int(0, 2) {
+            0 => rng.log_range(1e-4, 0.3) * least,
+            1 => -rng.log_range(1e-4, 0.3) * least,
+            _ => rng.range(0.0, 0.03),
+        },
+    };
+    let mut b = Placed::new(b, a.pos, rot);
+    if case == Case::Inside {
+        // The middle of the small one near the middle of the large one, sometimes on it.
+        let (own, _) = a.ball();
+        let (other, _) = b.ball();
+        let off = if index.is_multiple_of(4) {
+            [0.0; 3]
+        } else {
+            v3_scaled(rng, 0.1 * sizes[0])
+        };
+        b = Placed::new(b.shape, add(b.pos, add(sub(own, other), off)), rot);
+        return (a, b);
+    }
+    let touch = overlap_along(&a, &b, away);
+    if case == Case::Apart {
+        b = Placed::new(b.shape, add(b.pos, scale(away, touch + gap)), rot);
+        return (a, b);
+    }
+    // First clearly apart, a little to the side so that corners do not always meet the middle.
+    // Then along the line between the closest points: up to the touch, that shortens the distance
+    // by exactly the way moved, and beyond it no more than that is the depth. A push along any
+    // other line would nearly always slide past.
+    let side = scale(cross(away, rng.unit_vec()), rng.range(0.0, 0.3) * least);
+    let clear = scale(away, touch + 0.1 * least);
+    b = Placed::new(b.shape, add(b.pos, add(clear, side)), rot);
+    let first = super::distance::gap(&a, &b);
+    let way = scale(sub(first.on_a, first.on_b), 1.0 / first.distance);
+    let to = add(b.pos, scale(way, first.distance - gap));
+    b = Placed::new(b.shape, to, rot);
+    (a, b)
+}
+
+/// Lays an edge of `b` along an edge of `a`, both outermost, turned by a small angle, so that they
+/// cross somewhere on both. As long as the depth is below about twice what the angle makes of the
+/// length of the edges, the least depth is along the normal of the two edges. Whoever takes them
+/// for parallel, and leaves that direction out, finds a depth that is wrong by up to that length:
+/// 3 mm for edges of 5 m and an angle of a thousandth.
+fn edge_along_edge(
+    rng: &mut Rng,
+    (a, pa): (&Placed, &Poly),
+    (b, pb): (&Shape, &Poly),
+    least: f64,
+) -> Placed {
+    // A random edge: its middle direction between the two faces, and its ends.
+    let edge = |rng: &mut Rng, poly: &Poly| {
+        let [u, v] = poly.edges[rng.int(0, poly.edges.len() as i64 - 1) as usize];
+        let both = poly
+            .faces
+            .iter()
+            .filter(|f| f.corners.contains(&u) && f.corners.contains(&v));
+        let out = unit(both.fold([0.0; 3], |sum, f| add(sum, f.normal)));
+        (out, poly.corners[u], poly.corners[v])
+    };
+    let ((out_a, u, v), (out_b, p, q)) = (edge(rng, pa), edge(rng, pb));
+    let normal = mat_vec(a.rot, out_a);
+    let along = mat_vec(a.rot, unit(sub(v, u)));
+    // The out-directions against each other, then the edges along each other.
+    let first = onto(out_b, scale(normal, -1.0));
+    let theirs = qrot(first, unit(sub(q, p)));
+    let rest = dot(cross(theirs, along), normal).atan2(dot(theirs, along));
+    let angle = rng.log_range(1e-6, 0.1) * if rng.int(0, 1) == 0 { 1.0 } else { -1.0 };
+    let rot = qmul(qexp(scale(normal, rest + angle)), first);
+    // How much one edge gets beside the other at its end.
+    let beside = angle.abs() * norm(sub(v, u)).min(norm(sub(q, p)));
+    let depth = (rng.log_range(1e-3, 3.0) * beside).min(0.1 * least);
+    let gap = if rng.int(0, 3) == 0 { depth } else { -depth };
+    let on = |rng: &mut Rng, u: V3, v: V3| add(u, scale(sub(v, u), rng.range(0.2, 0.8)));
+    let to = add(a.to_world(on(rng, u, v)), scale(normal, gap));
+    let at_home = Placed::new(b.clone(), [0.0; 3], rot);
+    Placed::new(b.clone(), sub(to, at_home.to_world(on(rng, p, q))), rot)
+}
+
+fn v3_scaled(rng: &mut Rng, s: f64) -> V3 {
+    [rng.range(-s, s), rng.range(-s, s), rng.range(-s, s)]
+}
+
+/// A direction of the shape in its own frame: along an edge, or out of a face. A round shape has
+/// its axis for an edge, and any direction square to it for a face.
+fn feature(rng: &mut Rng, shape: &Shape, case: Case) -> V3 {
+    match (&shape.solid, case) {
+        (Solid::Poly(poly), Case::FaceToFace) => {
+            poly.faces[rng.int(0, poly.faces.len() as i64 - 1) as usize].normal
+        }
+        (Solid::Poly(poly), _) => {
+            let [u, v] = poly.edges[rng.int(0, poly.edges.len() as i64 - 1) as usize];
+            unit(sub(poly.corners[v], poly.corners[u]))
+        }
+        (Solid::Round { .. }, Case::FaceToFace) => {
+            let angle = rng.range(0.0, std::f64::consts::TAU);
+            [angle.cos(), 0.0, angle.sin()]
+        }
+        (Solid::Round { .. }, _) => [0.0, 1.0, 0.0],
+    }
+}
+
+/// A rotation that turns the unit vector `from` onto `to`.
+pub fn onto(from: V3, to: V3) -> Q4 {
+    let c = dot(from, to);
+    if c < -0.999_999 {
+        // Half a turn about anything square to it.
+        let other = if from[0].abs() < 0.9 {
+            [1.0, 0.0, 0.0]
+        } else {
+            [0.0, 1.0, 0.0]
+        };
+        let axis = unit(cross(from, other));
+        return [axis[0], axis[1], axis[2], 0.0];
+    }
+    let v = cross(from, to);
+    qnormalize([v[0], v[1], v[2], 1.0 + c])
+}
+
+/// Two shapes that touch and do not overlap, with no rounding in it: sizes in steps of 2^-10 m,
+/// no rotation, side by side along X.
+fn touching_exactly(rng: &mut Rng, kinds: (Kind, Kind), sizes: [f64; 2]) -> (Placed, Placed) {
+    let step = 1.0 / 1024.0;
+    let whole = |x: f64| (x / step).round().max(1.0) * step;
+    let mut one = |kind: Kind, size: f64| {
+        let half = whole(size / 2.0);
+        let h = [
+            half,
+            whole(half * rng.range(0.2, 1.0)),
+            whole(half * rng.range(0.2, 1.0)),
+        ];
+        let shape = match kind {
+            Kind::Sphere => Shape::sphere(half),
+            Kind::Box => Shape::cuboid(h),
+            Kind::Capsule => Shape::capsule(h[1], half),
+            Kind::Hull => {
+                let corner = |k: usize| {
+                    [0, 1, 2].map(|axis: usize| {
+                        if k >> axis & 1 == 0 {
+                            -h[axis]
+                        } else {
+                            h[axis]
+                        }
+                    })
+                };
+                Shape::hull(&(0..8).map(corner).collect::<Vec<V3>>())
+            }
+        };
+        (shape, half)
+    };
+    let (a, half_a) = one(kinds.0, sizes[0]);
+    let (b, half_b) = one(kinds.1, sizes[1]);
+    (
+        Placed::new(a, [0.0; 3], IDENTITY_Q),
+        Placed::new(b, [half_a + half_b, 0.0, 0.0], IDENTITY_Q),
+    )
+}
diff --git a/apps/sandbox_desktop/Cargo.toml b/apps/sandbox_desktop/Cargo.toml
index 45c64e9..1b6990b 100644
--- a/apps/sandbox_desktop/Cargo.toml
+++ b/apps/sandbox_desktop/Cargo.toml
@@ -10,8 +10,9 @@ publish.workspace = true
 # (docs/DECISIONS.md D-042, point 7; docs/phases/phase-04/PLAN.md 6.2). Each is pinned with
 # "=". No engine crate depends on any of them, and none is a physics or collision library.
 [dependencies]
-# phys_world: the engine. phys_collision: HullAsset only, for the triangles of a hull that is
-# drawn; the viewer asks phys_collision nothing about a world.
+# phys_world: the engine. phys_collision: HullAsset, for the triangles of a hull that is drawn;
+# and since Phase 6 cast and contact, for scene S12 alone, because the world has no shape cast yet.
+# Everything else the viewer shows comes from phys_world.
 phys_collision = { path = "../../crates/phys_collision" }
 phys_world = { path = "../../crates/phys_world" }
 
diff --git a/apps/sandbox_desktop/src/main.rs b/apps/sandbox_desktop/src/main.rs
index 2687cba..9934fb7 100644
--- a/apps/sandbox_desktop/src/main.rs
+++ b/apps/sandbox_desktop/src/main.rs
@@ -1,9 +1,11 @@
-//! `sandbox_desktop`: the debug viewer (`docs/phases/phase-04/PLAN.md` sections 6 and 7).
+//! `sandbox_desktop`: the debug viewer (`docs/phases/phase-04/PLAN.md` sections 6 and 7, and
+//! section 7 of the PLAN.md of each later phase that adds scenes).
 //!
 //! It shows what the engine does, and **it has no physics code of its own**: the world is
 //! stepped through `phys_world::FixedStep` and `World::step()`, a click is
-//! `World::ray_cast`, the boxes are `World::debug_aabbs`, the pairs `World::debug_pairs`,
-//! and a body is changed only with the commands a game has.
+//! `World::ray_cast`, the boxes are `World::debug_aabbs`, the pairs `World::debug_pairs`, the
+//! contacts `World::debug_contacts`, a cast is `phys_collision::cast` (the world has none of its
+//! own yet), and a body is changed only with the commands a game has.
 //!
 //! ```text
 //! sandbox_desktop [scene]                          a window
@@ -112,9 +114,9 @@ mod tests {
             assert_eq!(twice[0], twice[1], "the same run twice");
             assert!(twice[0].starts_with(scene.key));
         }
-        assert!(check("s8", &[]).is_err());
+        assert!(check("s13", &[]).is_err());
         assert!(check("s1", &["dance"]).is_err());
         assert!(run(&["--what"]).is_err());
-        assert!(list().contains("S7"));
+        assert!(list().contains("S12"));
     }
 }
diff --git a/apps/sandbox_desktop/src/render/lists.rs b/apps/sandbox_desktop/src/render/lists.rs
index 5be4cf4..68aebcb 100644
--- a/apps/sandbox_desktop/src/render/lists.rs
+++ b/apps/sandbox_desktop/src/render/lists.rs
@@ -2,7 +2,7 @@
 //! list that is not empty. Nothing here needs a window or a graphics device.
 
 use crate::camera::{V3, sub};
-use crate::scenes::{ProbeKind, Stage, Thing};
+use crate::scenes::{ProbeKind, Stage, Thing, seen};
 use phys_world::{BodyType, Quat, ShapeHandle, ShapeKind, Vec3};
 
 /// One copy of a mesh: where its three unit axes go, where its origin is **relative to the
@@ -42,13 +42,14 @@ impl MeshId {
 pub struct Show {
     pub boxes: bool,
     pub pairs: bool,
+    pub contacts: bool,
 }
 
 #[derive(Debug, Default)]
 pub struct Lists {
     /// By [`MeshId`].
     pub solid: Vec<Vec<Instance>>,
-    /// The volume of the probe, which one can look through.
+    /// What one can look through: the volume of the probe, and the shapes of the scenes about contacts.
     pub glass: Vec<Vec<Instance>>,
     pub wire_boxes: Vec<Instance>,
     pub lines: Vec<Instance>,
@@ -109,6 +110,19 @@ const IN_A_PAIR: [f32; 3] = [1.0, 0.55, 0.1];
 const ALONE: [f32; 3] = [0.25, 0.6, 0.6];
 const PAIR_LINE: [f32; 3] = [1.0, 0.95, 0.2];
 const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
+/// How much of a shape of glass one sees.
+const GLASS: f32 = 0.32;
+
+/// The colour of a contact point: the same ID always has the same one. Two IDs may look alike, but
+/// numbers that follow each other lie far apart on the circle of colours (they are multiplied by
+/// 2^32 over the golden ratio).
+fn colour_of_id(id: u32) -> [f32; 3] {
+    let turn = (id.wrapping_mul(0x9e37_79b9) >> 8) as f32 / (1u32 << 24) as f32;
+    [0.0, 1.0 / 3.0, 2.0 / 3.0].map(|shift| {
+        let part = (((turn + shift).fract() * 6.0 - 3.0).abs() - 1.0).clamp(0.0, 1.0);
+        0.2 + 0.8 * part
+    })
+}
 
 /// Static bodies are grey, kinematic ones blue, dynamic ones have a colour for each kind.
 fn colour_of(thing: &Thing) -> [f32; 3] {
@@ -136,6 +150,8 @@ struct Place {
 struct Writer<'a> {
     lists: &'a mut Lists,
     eye: V3,
+    /// See `Stage::far`.
+    far: V3,
 }
 
 /// An instance from its axes, as the columns of a matrix, and its origin.
@@ -152,7 +168,16 @@ impl Writer<'_> {
     fn turned(&self, place: Place, sizes: [f32; 3], colour: [f32; 4]) -> Instance {
         let m = place.rotation.to_mat3();
         let axes = [0, 1, 2].map(|k| m.cols[k].scale(sizes[k]));
-        instance(axes, sub(place.at, self.eye), colour)
+        instance(axes, sub(seen(place.at, self.far), self.eye), colour)
+    }
+
+    fn ball(&mut self, at: Vec3, radius: f32, colour: [f32; 3]) {
+        let place = Place {
+            at: wide(at),
+            rotation: Quat::IDENTITY,
+        };
+        let [r, g, b] = colour;
+        self.shape(&ShapeKind::Sphere { radius }, place, [r, g, b, 1.0]);
     }
 
     /// The instances of one shape that stands at `place`.
@@ -208,7 +233,7 @@ impl Writer<'_> {
     fn line(&mut self, from: Vec3, to: Vec3, colour: [f32; 3]) {
         let [r, g, b] = colour;
         let along = [to - from, Vec3::ZERO, Vec3::ZERO];
-        let start = sub(wide(from), self.eye);
+        let start = sub(seen(wide(from), self.far), self.eye);
         self.lists
             .lines
             .push(instance(along, start, [r, g, b, 1.0]));
@@ -225,7 +250,12 @@ pub fn fill(lists: &mut Lists, stage: &Stage, show: Show, eye: V3) {
     lists.glass.resize(meshes, Vec::new());
     lists.wire_boxes.clear();
     lists.lines.clear();
-    let mut writer = Writer { lists, eye };
+    let mut writer = Writer {
+        lists,
+        eye,
+        far: stage.far,
+    };
+    let alpha = if stage.see_through { GLASS } else { 1.0 };
 
     for thing in &stage.things {
         // A body that a restore took away has no state.
@@ -248,7 +278,7 @@ pub fn fill(lists: &mut Lists, stage: &Stage, show: Show, eye: V3) {
             colour = colour.map(|part| 0.5 + part * 0.5);
         }
         let [r, g, b] = colour;
-        writer.shape(&thing.desc.kind, place, [r, g, b, 1.0]);
+        writer.shape(&thing.desc.kind, place, [r, g, b, alpha]);
     }
 
     let middle = |aabb: &phys_world::Aabb| (aabb.min + aabb.max).scale(0.5);
@@ -285,16 +315,55 @@ pub fn fill(lists: &mut Lists, stage: &Stage, show: Show, eye: V3) {
         writer.line(guide.from, guide.to, guide.colour);
     }
     for mark in &stage.trail {
-        let place = Place {
-            at: wide(*mark),
-            rotation: Quat::IDENTITY,
-        };
-        let ball = ShapeKind::Sphere { radius: 0.06 };
-        writer.shape(&ball, place, [0.95, 0.95, 0.95, 1.0]);
+        writer.ball(*mark, 0.06, [0.95, 0.95, 0.95]);
+    }
+    if show.contacts {
+        draw_contacts(&mut writer, stage);
     }
+    draw_caster(&mut writer, stage);
     draw_probe(&mut writer, stage);
 }
 
+/// A ball at each contact point, on the first shape of the pair, and the normal as a line from it.
+fn draw_contacts(writer: &mut Writer, stage: &Stage) {
+    for found in &stage.contacts {
+        let normal = found.contact.normal.scale(stage.variant.normal);
+        let points = &found.contact.points[..found.contact.count as usize];
+        for (point, at) in points.iter().zip(found.places) {
+            let colour = colour_of_id(point.feature);
+            writer.ball(at, stage.variant.dot, colour);
+            writer.line(at, at + normal, colour);
+        }
+    }
+}
+
+/// The shape that is cast at the tail of its arrow, the arrow, a pale copy at the first touch, and
+/// a small ball for each cast of the row that met something.
+fn draw_caster(writer: &mut Writer, stage: &Stage) {
+    let Some(caster) = &stage.caster else { return };
+    let kind = caster.kind(stage.variant.number);
+    let place = |at: Vec3| Place {
+        at: wide(at),
+        rotation: caster.rotation,
+    };
+    writer.shape(kind, place(caster.from), [0.4, 0.75, 0.95, 1.0]);
+    let tip = caster.from + caster.motion;
+    writer.line(caster.from, tip, WHITE);
+    let back = caster.motion.scale(-0.03);
+    for side in [Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.0, -0.1, 0.0)] {
+        writer.line(tip, tip + back + side, WHITE);
+    }
+    if let Some(touch) = &caster.found {
+        writer.shape(kind, place(touch.at), [0.75, 0.92, 1.0, 0.55]);
+        let at = touch.point.unwrap_or(touch.at);
+        writer.ball(at, 0.03, PAIR_LINE);
+        writer.line(at, at + touch.normal.scale(0.5), PAIR_LINE);
+    }
+    for at in &caster.row {
+        writer.ball(*at, 0.012, WHITE);
+    }
+}
+
 fn draw_probe(writer: &mut Writer, stage: &Stage) {
     let probe = &stage.probe;
     match probe.kind {
@@ -310,12 +379,7 @@ fn draw_probe(writer: &mut Writer, stage: &Stage) {
                 writer.line(ray.origin, end, WHITE);
             }
             if let Some(hit) = probe.nearest {
-                let place = Place {
-                    at: wide(hit.point),
-                    rotation: Quat::IDENTITY,
-                };
-                let ball = ShapeKind::Sphere { radius: 0.04 };
-                writer.shape(&ball, place, [1.0, 1.0, 1.0, 1.0]);
+                writer.ball(hit.point, 0.04, WHITE);
                 writer.line(hit.point, hit.point + hit.normal.scale(0.6), WHITE);
             }
         }
@@ -337,6 +401,7 @@ mod tests {
     const ALL: Show = Show {
         boxes: true,
         pairs: true,
+        contacts: true,
     };
 
     fn opened(key: &str) -> Stage {
@@ -373,6 +438,7 @@ mod tests {
             let show = Show {
                 boxes: true,
                 pairs: false,
+                contacts: false,
             };
             fill(&mut lists, &stage, show, [0.0; 3]);
             assert_eq!(lists.solid[0].len(), count as usize);
@@ -451,6 +517,7 @@ mod tests {
         let mut writer = Writer {
             lists: &mut lists,
             eye: [0.0; 3],
+            far: [0.0; 3],
         };
         let kind = ShapeKind::Capsule {
             half_height: 2.0,
@@ -476,6 +543,7 @@ mod tests {
             let mut stage = (scene.build)().expect("the scene builds");
             stage.one_tick_of_time();
             stage.refresh();
+            stage.read_contacts();
             let mut lists = Lists::default();
             fill(&mut lists, &stage, ALL, [0.0; 3]);
             let meshes = MeshId::FIXED + stage.hulls.len();
diff --git a/apps/sandbox_desktop/src/scenes/caster.rs b/apps/sandbox_desktop/src/scenes/caster.rs
new file mode 100644
index 0000000..75f64f9
--- /dev/null
+++ b/apps/sandbox_desktop/src/scenes/caster.rs
@@ -0,0 +1,201 @@
+//! A shape that is cast along an arrow, and what it meets first (scene S12).
+//!
+//! `World` has no shape cast yet (`docs/spec/ARCHITECTURE.md` 6: it comes later), so this asks
+//! `phys_collision::cast` about every shape the viewer made and takes the first touch. A host would
+//! do the same today. The arithmetic is the engine's; here is only the loop.
+
+use super::{Stage, Thing};
+use phys_collision::{
+    Cast, CastStatus, Frame, Geometry, HullAsset, LimitHits, Posed, SPECULATIVE_MARGIN, cast,
+    contact,
+};
+use phys_world::{Quat, ShapeHandle, ShapeKind, Vec3, World};
+
+/// How far one press of an arrow key moves the start, metres.
+const PRESS: f32 = 0.05;
+/// The casts of the row are this far apart, and so many to each side of the middle.
+pub const ROW_STEP: f32 = 0.05;
+pub const ROW_HALF: i32 = 40;
+
+pub struct Caster {
+    /// The shapes the button goes through; the number of the variant says which one it is.
+    pub kinds: &'static [ShapeKind],
+    pub rotation: Quat,
+    /// The tail of the arrow: where the middle of the shape starts.
+    pub from: Vec3,
+    pub motion: Vec3,
+    /// What the shape meets first on its way.
+    pub found: Option<Touch>,
+    /// Where the middle of the shape is when it meets something, for a row of starts above and below
+    /// each other. A start that meets nothing has no place here.
+    pub row: Vec<Vec3>,
+    /// Why there is no answer.
+    pub error: Option<String>,
+}
+
+/// The first touch of a cast.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct Touch {
+    pub shape: ShapeHandle,
+    /// Metres along the arrow.
+    pub distance: f32,
+    /// Where the middle of the moving shape is then.
+    pub at: Vec3,
+    /// From the moving shape to the other one.
+    pub normal: Vec3,
+    /// Where the two touch: the deepest contact point there, on the other shape.
+    pub point: Option<Vec3>,
+}
+
+/// The same shape in the words of `phys_collision`. The scenes number their hulls from 1, in the
+/// order of `Stage::hulls`.
+fn geometry(kind: &ShapeKind) -> Geometry {
+    match *kind {
+        ShapeKind::Sphere { radius } => Geometry::Sphere { radius },
+        ShapeKind::Box { half_extents } => Geometry::Box { half_extents },
+        ShapeKind::Capsule {
+            half_height,
+            radius,
+        } => Geometry::Capsule {
+            half_height,
+            radius,
+        },
+        ShapeKind::Hull { asset } => Geometry::Hull {
+            slot: asset as u32 - 1,
+        },
+    }
+}
+
+/// Where a shape of the world is.
+fn posed(world: &World, thing: &Thing) -> Option<Posed> {
+    let state = world.body_state(thing.body).ok()?;
+    let at = thing.desc.local_position;
+    let body = Frame::new(state.position, state.rotation);
+    Some(Posed {
+        geometry: geometry(&thing.desc.kind),
+        frame: body.place([at.x, at.y, at.z].map(f64::from), thing.desc.local_rotation),
+    })
+}
+
+struct Still<'a> {
+    shapes: Vec<(ShapeHandle, Posed)>,
+    hulls: &'a [HullAsset],
+}
+
+impl Still<'_> {
+    /// The first of all touches; of two at the same time that of the lower shape index.
+    fn first(&self, moving: &Posed, motion: Vec3) -> Result<Option<(usize, Cast)>, String> {
+        let mut first: Option<(usize, Cast)> = None;
+        for (at, (_, shape)) in self.shapes.iter().enumerate() {
+            let found = cast(moving, motion, shape, self.hulls, &mut LimitHits::default())
+                .map_err(|why| format!("the cast was refused: {why:?}"))?;
+            match found.status {
+                CastStatus::Miss => {}
+                CastStatus::Hit => {
+                    if first.is_none_or(|(_, before)| found.fraction < before.fraction) {
+                        first = Some((at, found));
+                    }
+                }
+                CastStatus::IterationLimit => {
+                    return Err("a cast stopped at its limit: what is after it is not known".into());
+                }
+            }
+        }
+        Ok(first)
+    }
+}
+
+impl Caster {
+    pub fn new(kinds: &'static [ShapeKind], rotation: Quat, from: Vec3, motion: Vec3) -> Caster {
+        Caster {
+            kinds,
+            rotation,
+            from,
+            motion,
+            found: None,
+            row: Vec::new(),
+            error: None,
+        }
+    }
+
+    /// The shape that is cast in this variant of the scene.
+    pub fn kind(&self, variant: u32) -> &'static ShapeKind {
+        &self.kinds[variant as usize % self.kinds.len()]
+    }
+
+    fn ask(&mut self, stage: &Stage) {
+        (self.found, self.row, self.error) = match self.answers(stage) {
+            Ok((found, row)) => (found, row, None),
+            Err(why) => (None, Vec::new(), Some(why)),
+        };
+    }
+
+    fn answers(&self, stage: &Stage) -> Result<(Option<Touch>, Vec<Vec3>), String> {
+        let shape = |thing: &Thing| Some((thing.shape, posed(&stage.world, thing)?));
+        let mut still = Still {
+            shapes: stage.things.iter().filter_map(shape).collect(),
+            hulls: &stage.hulls,
+        };
+        still.shapes.sort_by_key(|(shape, _)| shape.index());
+        let at = |position: Vec3| Posed {
+            geometry: geometry(self.kind(stage.variant.number)),
+            frame: Frame::new(position, self.rotation),
+        };
+        let mut touch = None;
+        if let Some((which, found)) = still.first(&at(self.from), self.motion)? {
+            let (shape, other) = &still.shapes[which];
+            let place = self.from + self.motion.scale(found.fraction);
+            let mut limits = LimitHits::default();
+            let there = contact(
+                &at(place),
+                other,
+                SPECULATIVE_MARGIN,
+                still.hulls,
+                &mut limits,
+            )
+            .map_err(|why| format!("the contact was refused: {why:?}"))?;
+            let points = &there.points[..there.count as usize];
+            let deepest = points
+                .iter()
+                .min_by(|a, b| a.separation.total_cmp(&b.separation));
+            touch = Some(Touch {
+                shape: *shape,
+                distance: self.motion.length() * found.fraction,
+                at: place,
+                normal: found.normal,
+                point: deepest.map(|point| {
+                    let on_b = [point.on_b.x, point.on_b.y, point.on_b.z].map(f64::from);
+                    super::narrow(other.frame.to_world(on_b))
+                }),
+            });
+        }
+        let mut row = Vec::new();
+        for step in -ROW_HALF..=ROW_HALF {
+            let from = Vec3::new(self.from.x, step as f32 * ROW_STEP, self.from.z);
+            if let Some((_, found)) = still.first(&at(from), self.motion)? {
+                row.push(from + self.motion.scale(found.fraction));
+            }
+        }
+        Ok((touch, row))
+    }
+}
+
+impl Stage {
+    /// Asks the caster again: the world, the shape or the arrow may be others now.
+    pub(super) fn cast_again(&mut self) {
+        if let Some(mut caster) = self.caster.take() {
+            caster.ask(self);
+            self.caster = Some(caster);
+        }
+    }
+
+    /// Moves the arrow by so many presses to the right and up.
+    pub fn move_arrow(&mut self, right: f32, up: f32) {
+        match &mut self.caster {
+            Some(caster) => {
+                caster.from = caster.from + Vec3::new(right * PRESS, up * PRESS, 0.0);
+            }
+            None => self.message = "nothing is cast in this scene".into(),
+        }
+    }
+}
diff --git a/apps/sandbox_desktop/src/scenes/mod.rs b/apps/sandbox_desktop/src/scenes/mod.rs
index 60c67f1..b80c210 100644
--- a/apps/sandbox_desktop/src/scenes/mod.rs
+++ b/apps/sandbox_desktop/src/scenes/mod.rs
@@ -5,6 +5,10 @@
 //! `World`, and a body is changed only with the commands a game has. The stage needs no
 //! window, so the tests and `--check` run the very scenes the window shows.
 
+mod caster;
+mod s10_far;
+mod s11_hard;
+mod s12_casts;
 mod s1_falling;
 mod s2_sizes;
 mod s3_queries;
@@ -12,17 +16,21 @@ mod s4_capacity;
 mod s5_restore;
 mod s6_bound;
 mod s7_kinematic;
+mod s8_pairs;
+mod s9_rocking;
 
-use crate::camera::{Camera, V3};
+use crate::camera::{Camera, V3, add};
+pub use caster::{Caster, ROW_HALF};
 use phys_collision::HullAsset;
 use phys_world::{
-    AssetTable, BodyDesc, BodyHandle, BodyState, BodyType, CapacityKind, FixedStep, PhysError,
-    Quat, QueryFilter, Ray, RayHit, RollbackSnapshot, ShapeAabb, ShapeDesc, ShapeHandle, ShapeKind,
-    ShapePair, StepReport, Vec3, WakeMode, World, WorldConfig,
+    AssetTable, BodyDesc, BodyHandle, BodyState, BodyType, CapacityKind, DebugContact, FixedStep,
+    PhysError, Quat, QueryFilter, Ray, RayHit, RollbackSnapshot, ShapeAabb, ShapeDesc, ShapeHandle,
+    ShapeKind, ShapePair, StepReport, Vec3, WakeMode, World, WorldConfig,
 };
 use std::time::{Duration, Instant};
 
-/// One scene and what its panel says. The texts are the list of PLAN.md section 7.
+/// One scene and what its panel says. The texts are the lists of PLAN.md section 7 of Phase 4 (S1 to
+/// S7) and of Phase 6 (S8 to S12).
 pub struct Scene {
     /// How it is named on the command line.
     pub key: &'static str,
@@ -40,7 +48,7 @@ pub struct Scene {
 /// A button of one scene only: its words, and what it does.
 pub type Button = (&'static str, fn(&mut Stage));
 
-pub static SCENES: [&Scene; 7] = [
+pub static SCENES: [&Scene; 12] = [
     &s1_falling::SCENE,
     &s2_sizes::SCENE,
     &s3_queries::SCENE,
@@ -48,14 +56,25 @@ pub static SCENES: [&Scene; 7] = [
     &s5_restore::SCENE,
     &s6_bound::SCENE,
     &s7_kinematic::SCENE,
+    &s8_pairs::SCENE,
+    &s9_rocking::SCENE,
+    &s10_far::SCENE,
+    &s11_hard::SCENE,
+    &s12_casts::SCENE,
 ];
 
+/// What is farther than this from the origin on an axis can be shown elsewhere: [`Stage::far`].
+const FAR: f64 = 2000.0;
+
 /// The most ticks one frame runs: the proposal of `ARCHITECTURE.md` section 6.
 const MAX_TICKS_PER_FRAME: u32 = 4;
 
-/// The points of the three hulls the scenes use: a wedge, a cut gem and a rough stone. The
-/// asset ID of each is its place in this list plus one.
-pub fn hull_points() -> [Vec<Vec3>; 3] {
+/// How many of the hulls a spawn chooses from. The fourth is for S11 alone.
+const SPAWNED_HULLS: u64 = 3;
+
+/// The points of the hulls the scenes use: a wedge, a cut gem, a rough stone and a six-sided
+/// prism. The asset ID of each is its place in this list plus one.
+pub fn hull_points() -> [Vec<Vec3>; 4] {
     let points = |list: &[[f32; 3]]| list.iter().map(|p| Vec3::new(p[0], p[1], p[2])).collect();
     [
         points(&[
@@ -89,6 +108,21 @@ pub fn hull_points() -> [Vec<Vec3>; 3] {
             [-0.3, -0.2, 0.3],
             [0.35, -0.25, -0.1],
         ]),
+        // 0.43301 is half of the root of 3 times the radius of 0.5.
+        points(&[
+            [0.5, -0.3, 0.0],
+            [0.25, -0.3, 0.43301],
+            [-0.25, -0.3, 0.43301],
+            [-0.5, -0.3, 0.0],
+            [-0.25, -0.3, -0.43301],
+            [0.25, -0.3, -0.43301],
+            [0.5, 0.3, 0.0],
+            [0.25, 0.3, 0.43301],
+            [-0.25, 0.3, 0.43301],
+            [-0.5, 0.3, 0.0],
+            [-0.25, 0.3, -0.43301],
+            [0.25, 0.3, -0.43301],
+        ]),
     ]
 }
 
@@ -156,7 +190,7 @@ impl Kind {
             },
             // A hull has the size its points have.
             Kind::Hull => ShapeKind::Hull {
-                asset: 1 + dice.next() % hull_points().len() as u64,
+                asset: 1 + dice.next() % SPAWNED_HULLS,
             },
         }
     }
@@ -186,6 +220,8 @@ pub struct Save {
     rollback: RollbackSnapshot,
     image: Vec<u8>,
     things: Vec<Thing>,
+    watched: Vec<(&'static str, BodyHandle)>,
+    variant: Variant,
     selected: Option<BodyHandle>,
     pub tick: u64,
     /// What the first run from here gave at each tick, the save itself first.
@@ -239,6 +275,20 @@ pub struct Guide {
     pub colour: [f32; 3],
 }
 
+/// Which of its variants a scene shows, and what the picture of it needs. It belongs to the state of
+/// the scene: a save keeps it, a restore brings it back.
+#[derive(Clone, Copy, Debug)]
+pub struct Variant {
+    pub number: u32,
+    /// What the panel says about it.
+    pub says: &'static str,
+    /// Where the camera goes when this variant is chosen. `None`: it stays where it is.
+    pub camera: Option<Camera>,
+    /// The radius of a contact point in the picture and the length of its normal, metres.
+    pub dot: f32,
+    pub normal: f32,
+}
+
 /// A scene that runs.
 pub struct Stage {
     pub world: World,
@@ -265,6 +315,9 @@ pub struct Stage {
     pub boxes: Vec<ShapeAabb>,
     /// Every shape that is in a pair, sorted.
     paired: Vec<ShapeHandle>,
+    /// `World::debug_contacts`, read again by `read_contacts`. They are those of the poses that are
+    /// drawn, so not of the pairs above, which the last tick began with.
+    pub contacts: Vec<DebugContact>,
     /// What the last button did.
     pub message: String,
     pub selected: Option<BodyHandle>,
@@ -282,11 +335,30 @@ pub struct Stage {
     pub follow: bool,
     /// Whether the scene opens with the boxes and the pairs drawn.
     pub show_boxes: bool,
+    /// Whether it opens with the contacts drawn.
+    pub show_contacts: bool,
+    /// The shapes are drawn as glass, so that one sees the contact points inside them.
+    pub see_through: bool,
+    pub variant: Variant,
+    /// What the picture adds to the place of everything that is more than [`FAR`] from the origin,
+    /// so that two far places stand side by side. A click does not know of it: what is shown
+    /// elsewhere cannot be selected.
+    pub far: V3,
+    pub caster: Option<Caster>,
     dice: Dice,
 }
 
+/// The place in the picture of something in the world: see [`Stage::far`].
+pub fn seen(at: V3, far: V3) -> V3 {
+    if at.iter().any(|x| x.abs() > FAR) {
+        add(at, far)
+    } else {
+        at
+    }
+}
+
 impl Stage {
-    /// An empty world with the three hulls registered.
+    /// An empty world with the hulls registered.
     fn new(config: &WorldConfig, camera: Camera) -> Result<Stage, PhysError> {
         let mut world = World::new(config)?;
         let mut assets = AssetTable::new(config.capacities.assets)?;
@@ -311,6 +383,7 @@ impl Stage {
             pairs: Vec::new(),
             boxes: Vec::new(),
             paired: Vec::new(),
+            contacts: Vec::new(),
             message: String::new(),
             selected: None,
             watched: Vec::new(),
@@ -334,10 +407,33 @@ impl Stage {
             camera,
             follow: false,
             show_boxes: false,
+            show_contacts: false,
+            see_through: false,
+            variant: Variant {
+                number: 0,
+                says: "",
+                camera: None,
+                dot: 0.035,
+                normal: 0.35,
+            },
+            far: [0.0; 3],
+            caster: None,
             dice: Dice(0x5eed),
         })
     }
 
+    /// A stage to look at contacts on: no gravity, the contacts drawn, the shapes of glass.
+    fn for_contacts(camera: Camera) -> Result<Stage, PhysError> {
+        let config = WorldConfig {
+            gravity: Vec3::ZERO,
+            ..WorldConfig::default()
+        };
+        let mut stage = Stage::new(&config, camera)?;
+        stage.show_contacts = true;
+        stage.see_through = true;
+        Ok(stage)
+    }
+
     /// One body with its shapes. If a shape is refused, the body goes again: nothing half
     /// made is left.
     fn add(&mut self, body: &BodyDesc, shapes: &[ShapeDesc]) -> Result<BodyHandle, PhysError> {
@@ -451,6 +547,21 @@ impl Stage {
             .extend(self.pairs.iter().flat_map(|pair| [pair.a, pair.b]));
         self.paired.sort_unstable();
         self.paired.dedup();
+        self.cast_again();
+    }
+
+    /// Asks the world for its contacts as it stands now. It costs what the contacts of a step will
+    /// cost, so the viewer asks only while they are shown.
+    pub fn read_contacts(&mut self) {
+        let mut answer = self.world.debug_contacts(&mut self.contacts);
+        if let Err(PhysError::BufferTooSmall { needed }) = answer {
+            self.contacts.resize(needed as usize, DebugContact::NONE);
+            answer = self.world.debug_contacts(&mut self.contacts);
+        }
+        if let Err(error) = &answer {
+            self.message = format!("debug_contacts was refused: {error:?}");
+        }
+        self.contacts.truncate(answer.unwrap_or(0));
     }
 
     /// Whether a shape is in a pair of the last step.
@@ -477,11 +588,11 @@ impl Stage {
         (awake, asleep)
     }
 
-    /// Where a body is, for the camera.
+    /// Where a body is, for the camera and the labels: its place in the picture.
     pub fn place_of(&self, body: BodyHandle) -> Option<V3> {
         let state = self.world.body_state(body).ok()?;
         let p = state.position;
-        Some([p.x, p.y, p.z].map(f64::from))
+        Some(seen([p.x, p.y, p.z].map(f64::from), self.far))
     }
 
     // ---- What the user does ----------------------------------------------------------------
@@ -701,6 +812,8 @@ impl Stage {
             rollback,
             image,
             things: self.things.clone(),
+            watched: self.watched.clone(),
+            variant: self.variant,
             selected: self.selected,
             tick: self.world.tick(),
             first_run: vec![first],
@@ -730,6 +843,8 @@ impl Stage {
         }
         save.touched = false;
         self.things.clone_from(&save.things);
+        self.watched.clone_from(&save.watched);
+        self.variant = save.variant;
         self.selected = save.selected;
         self.report = None;
         self.refused = None;
@@ -784,6 +899,35 @@ fn grid(corner: Vec3, u: Vec3, v: Vec3, cells: [u32; 2], colour: [f32; 3]) -> Ve
     lines
 }
 
+/// A shape of this kind with everything else as it is by default.
+fn shape_of(kind: ShapeKind) -> ShapeDesc {
+    ShapeDesc {
+        kind,
+        ..ShapeDesc::default()
+    }
+}
+
+/// The rotation by `angle` radians about an axis of length 1.
+fn turned_about(axis: Vec3, angle: f32) -> Quat {
+    let (sin, cos) = (0.5 * angle).sin_cos();
+    Quat {
+        x: axis.x * sin,
+        y: axis.y * sin,
+        z: axis.z * sin,
+        w: cos,
+    }
+}
+
+/// Puts a body somewhere and leaves it at rest: what the scenes do whose bodies follow a plan.
+fn put_at(stage: &mut Stage, body: BodyHandle, at: Vec3, turn: Quat) -> Result<(), PhysError> {
+    let mut state = stage.world.body_state(body)?;
+    state.position = at;
+    state.rotation = turn;
+    state.linear_velocity = Vec3::ZERO;
+    state.angular_velocity = Vec3::ZERO;
+    set_state(stage, body, &state)
+}
+
 /// Gives a body a new place or velocity and leaves its sleep flag: what the scripts use.
 fn set_state(stage: &mut Stage, body: BodyHandle, state: &BodyState) -> Result<(), PhysError> {
     stage.world.set_body_state(body, state, WakeMode::Keep)
diff --git a/apps/sandbox_desktop/src/scenes/s10_far.rs b/apps/sandbox_desktop/src/scenes/s10_far.rs
new file mode 100644
index 0000000..bedfca0
--- /dev/null
+++ b/apps/sandbox_desktop/src/scenes/s10_far.rs
@@ -0,0 +1,97 @@
+//! S10: the same three contacts at the origin and at the edge of the working range, side by side.
+
+use super::s9_rocking::{CUBE, height_of, rocking};
+use super::{Scene, Stage, hull_points, narrow, put_at, shape_of, turned_about};
+use crate::camera::{Camera, V3};
+use phys_world::{BodyDesc, BodyHandle, BodyType, PhysError, Quat, ShapeKind, Vec3};
+
+pub static SCENE: Scene = Scene {
+    key: "s10",
+    title: "S10  Far away",
+    todo: "Compare the left half with the right half. The left floor is at the origin. The right \
+           one is the same, moved by 3,990 m on each of the three axes; the picture draws it next \
+           to the other one. A box rocks, a capsule lifts one end, a hull slides.",
+    right: "Both halves look the same at every moment: the same number of dots, in the same \
+            colours, at the same places.",
+    wrong: "Dots on the right that tremble, stand beside the surface, or come and go while those \
+            on the left stay.",
+    button: None,
+    build,
+};
+
+/// Where the two floors are, metres. A number out there has steps of 0.24 mm.
+pub(super) const ANCHORS: [V3; 2] = [[-2.2, 0.0, 0.0], [3990.0, 3990.0, 3990.0]];
+/// Where the picture shows the second one.
+const SHOWN: V3 = [2.2, 0.0, 0.0];
+
+const HALF_LENGTH: f32 = 0.35;
+const RADIUS: f32 = 0.2;
+
+/// The rotation and the place on its floor of the box, the capsule and the hull at a tick.
+fn poses(tick: u64) -> [(Quat, Vec3); 3] {
+    let (rocks, height) = rocking(tick, false);
+    // 4 seconds up and 4 down.
+    let part = tick % 480;
+    let lifted = (if part < 240 { part } else { 480 - part }) as f32 / 240.0;
+    // It lies along Z.
+    let quarter = std::f32::consts::FRAC_PI_2;
+    let lies = turned_about(Vec3::new(1.0, 0.0, 0.0), quarter + 0.3 * lifted);
+    let ends = [-HALF_LENGTH, HALF_LENGTH].map(|y| Vec3::new(0.0, y, 0.0));
+    let slides = 0.25 * (lifted - 0.5);
+    let wedge = &hull_points()[0];
+    [
+        (rocks, Vec3::new(-1.0, height, 0.0)),
+        (lies, Vec3::new(0.1, height_of(&ends, lies) + RADIUS, 0.0)),
+        (
+            Quat::IDENTITY,
+            Vec3::new(1.1 + slides, height_of(wedge, Quat::IDENTITY), slides),
+        ),
+    ]
+}
+
+fn build() -> Result<Stage, PhysError> {
+    let mut stage = Stage::for_contacts(Camera::new([0.0, 0.2, 0.0], 0.0, 0.45, 10.0))?;
+    stage.far = [0, 1, 2].map(|k| SHOWN[k] - ANCHORS[1][k]);
+    let floor = ShapeKind::Box {
+        half_extents: Vec3::new(1.9, 0.1, 1.0),
+    };
+    let capsule = ShapeKind::Capsule {
+        half_height: HALF_LENGTH,
+        radius: RADIUS,
+    };
+    let wedge = ShapeKind::Hull { asset: 1 };
+    for (anchor, name) in ANCHORS.into_iter().zip(["at the origin", "3,990 m away"]) {
+        let ground = BodyDesc {
+            body_type: BodyType::Static,
+            position: narrow(anchor) - Vec3::new(0.0, 0.1, 0.0),
+            ..BodyDesc::default()
+        };
+        let ground = stage.add(&ground, &[shape_of(floor)])?;
+        stage.watched.push((name, ground));
+        for (kind, (rotation, at)) in [CUBE, capsule, wedge].into_iter().zip(poses(0)) {
+            let body = BodyDesc {
+                position: narrow(anchor) + at,
+                rotation,
+                ..BodyDesc::default()
+            };
+            stage.add(&body, &[shape_of(kind)])?;
+        }
+    }
+    stage.script = script;
+    Ok(stage)
+}
+
+/// The bodies that move, on the first floor and on the second.
+pub(super) fn moving(stage: &Stage) -> [[BodyHandle; 3]; 2] {
+    [1, 5].map(|first| [0, 1, 2].map(|k| stage.things[first + k].body))
+}
+
+fn script(stage: &mut Stage) -> Result<(), PhysError> {
+    let poses = poses(stage.world.tick());
+    for (anchor, bodies) in ANCHORS.into_iter().zip(moving(stage)) {
+        for (body, (rotation, at)) in bodies.into_iter().zip(poses) {
+            put_at(stage, body, narrow(anchor) + at, rotation)?;
+        }
+    }
+    Ok(())
+}
diff --git a/apps/sandbox_desktop/src/scenes/s11_hard.rs b/apps/sandbox_desktop/src/scenes/s11_hard.rs
new file mode 100644
index 0000000..72ce754
--- /dev/null
+++ b/apps/sandbox_desktop/src/scenes/s11_hard.rs
@@ -0,0 +1,165 @@
+//! S11: shapes that are hard for a narrow-phase, one pair after the other.
+
+use super::{Scene, Stage, Variant, shape_of, turned_about};
+use crate::camera::Camera;
+use phys_world::{BodyDesc, BodyType, PhysError, Quat, ShapeKind, Vec3};
+
+pub static SCENE: Scene = Scene {
+    key: "s11",
+    title: "S11  Hard shapes",
+    todo: "Go through the six pairs with the button. The line under the buttons says which one it \
+           is and what is right there. Nothing moves. The camera goes to each pair; the third one \
+           is 5 mm large.",
+    right: "Dots where the two shapes are nearest to each other. For the small box inside the \
+            large one the line shows the shortest way out. The six-sided hull has four dots, and \
+            two corners of its hexagon have none.",
+    wrong: "No dots; a line along a needle instead of across it; a way out through the far side.",
+    button: Some(("Next pair", next)),
+    build,
+};
+
+/// One pair: the still shape stands on the grey side, the other one is free.
+pub(super) struct Case {
+    /// What it is and what is right.
+    pub says: &'static str,
+    pub still: (ShapeKind, Quat),
+    pub free: (ShapeKind, Quat, Vec3),
+    camera: Camera,
+    /// The radius of a dot and the length of a normal, metres.
+    sizes: [f32; 2],
+}
+
+const fn cuboid(x: f32, y: f32, z: f32) -> ShapeKind {
+    ShapeKind::Box {
+        half_extents: Vec3::new(x, y, z),
+    }
+}
+
+const X: Vec3 = Vec3::new(1.0, 0.0, 0.0);
+const Y: Vec3 = Vec3::new(0.0, 1.0, 0.0);
+const Z: Vec3 = Vec3::new(0.0, 0.0, 1.0);
+/// The six-sided hull lies on one of its hexagons: asset 4 of `hull_points`.
+const HEXAGON: ShapeKind = ShapeKind::Hull { asset: 4 };
+
+pub(super) fn cases() -> [Case; 6] {
+    let none = Quat::IDENTITY;
+    let degrees = |axis: Vec3, by: f32| turned_about(axis, by.to_radians());
+    [
+        Case {
+            says: "1 of 6: two needles, 3 m long and 2 cm thick, 5 mm apart, edge over edge. One dot \
+                   where they cross; the line goes from one to the other, never along a needle.",
+            still: (cuboid(1.5, 0.01, 0.01), degrees(Z, 25.0) * degrees(X, 45.0)),
+            free: (
+                cuboid(1.5, 0.01, 0.01),
+                degrees(Z, -25.0) * degrees(X, 45.0),
+                Vec3::new(0.0, 0.0, 0.02 * std::f32::consts::SQRT_2 + 0.005),
+            ),
+            camera: Camera::new([0.0, 0.0, 0.02], 0.9, 0.3, 0.35),
+            sizes: [0.004, 0.06],
+        },
+        Case {
+            says: "2 of 6: two plates, 2 m wide and 1 cm thick, turned by 30 degrees, 5 mm apart. \
+                   Four dots near the rim, and all lines upright.",
+            still: (cuboid(1.0, 0.005, 1.0), none),
+            free: (
+                cuboid(1.0, 0.005, 1.0),
+                degrees(Y, 30.0),
+                Vec3::new(0.0, 0.015, 0.0),
+            ),
+            camera: Camera::new([0.0, 0.0, 0.0], 0.4, 0.5, 4.0),
+            sizes: [0.03, 0.3],
+        },
+        Case {
+            says: "3 of 6: a box of 5 mm on a box of 5 m. Four dots under the corners of the small \
+                   one.",
+            still: (cuboid(2.5, 2.5, 2.5), none),
+            free: (
+                cuboid(0.0025, 0.0025, 0.0025),
+                degrees(Y, 20.0),
+                Vec3::new(0.7, 2.5025, 0.4),
+            ),
+            camera: Camera::new([0.7, 2.502, 0.4], 0.5, 0.35, 0.03),
+            sizes: [0.0003, 0.004],
+        },
+        Case {
+            says: "4 of 6: a small box deep inside a large one. The line shows the shortest way \
+                   out: to the right, 0.7 m, and not through the far side.",
+            still: (cuboid(1.0, 1.0, 1.0), none),
+            free: (
+                cuboid(0.2, 0.2, 0.2),
+                degrees(X, 20.0),
+                Vec3::new(0.5, 0.1, -0.2),
+            ),
+            camera: Camera::new([0.2, 0.0, 0.0], 0.5, 0.35, 5.0),
+            sizes: [0.03, 0.5],
+        },
+        Case {
+            says: "5 of 6: two boxes with parallel edges, one above the other, 5 mm apart. One dot, \
+                   somewhere on the piece that the edges share, and the line upright. Two edges \
+                   have one point, also when they are parallel (MATH.md 6.5).",
+            still: (cuboid(0.5, 0.5, 0.8), degrees(Z, 45.0)),
+            free: (
+                cuboid(0.4, 0.4, 0.8),
+                degrees(Z, 45.0),
+                Vec3::new(0.0, 0.9 * std::f32::consts::SQRT_2 + 0.005, 0.4),
+            ),
+            camera: Camera::new([0.0, 0.7, 0.2], 1.0, 0.15, 4.0),
+            sizes: [0.03, 0.4],
+        },
+        Case {
+            says: "6 of 6: a six-sided hull on a floor. Four dots under its corners; two corners of \
+                   the hexagon have none. More than four are never needed to stand still.",
+            still: (cuboid(1.2, 0.1, 1.2), none),
+            free: (HEXAGON, none, Vec3::new(0.0, 0.1 + 0.3 - 0.001, 0.0)),
+            camera: Camera::new([0.0, 0.2, 0.0], 0.3, 0.55, 3.2),
+            sizes: [0.03, 0.4],
+        },
+    ]
+}
+
+fn build() -> Result<Stage, PhysError> {
+    let mut stage = Stage::for_contacts(cases()[0].camera)?;
+    show(&mut stage, 0)?;
+    Ok(stage)
+}
+
+/// Takes the pair before away and puts this one there.
+fn show(stage: &mut Stage, number: u32) -> Result<(), PhysError> {
+    let case = &cases()[number as usize];
+    // The slot that is free last is taken first. Backwards, so that the still shape has the lower
+    // index in every case, and the lines go from it to the free one.
+    for (_, body) in std::mem::take(&mut stage.watched).into_iter().rev() {
+        stage.world.destroy_body(body)?;
+        stage.things.retain(|thing| thing.body != body);
+    }
+    let still = BodyDesc {
+        body_type: BodyType::Static,
+        rotation: case.still.1.normalized(),
+        ..BodyDesc::default()
+    };
+    let still = stage.add(&still, &[shape_of(case.still.0)])?;
+    let free = BodyDesc {
+        position: case.free.2,
+        rotation: case.free.1.normalized(),
+        ..BodyDesc::default()
+    };
+    let free = stage.add(&free, &[shape_of(case.free.0)])?;
+    // Without a name: a label would cover the dots.
+    stage.watched = vec![("", still), ("", free)];
+    stage.variant = Variant {
+        number,
+        says: case.says,
+        camera: Some(case.camera),
+        dot: case.sizes[0],
+        normal: case.sizes[1],
+    };
+    Ok(())
+}
+
+fn next(stage: &mut Stage) {
+    stage.touch();
+    let number = (stage.variant.number + 1) % cases().len() as u32;
+    if let Err(error) = show(stage, number) {
+        stage.message = format!("the pair was refused: {error:?}");
+    }
+}
diff --git a/apps/sandbox_desktop/src/scenes/s12_casts.rs b/apps/sandbox_desktop/src/scenes/s12_casts.rs
new file mode 100644
index 0000000..0f87a1d
--- /dev/null
+++ b/apps/sandbox_desktop/src/scenes/s12_casts.rs
@@ -0,0 +1,102 @@
+//! S12: a shape is cast along an arrow against a thin wall and a few other shapes. `caster.rs` asks.
+
+use super::{Caster, Scene, Stage, shape_of, turned_about};
+use crate::camera::Camera;
+use phys_world::{BodyDesc, BodyType, PhysError, Quat, ShapeKind, Vec3, WorldConfig};
+
+pub static SCENE: Scene = Scene {
+    key: "s12",
+    title: "S12  Casts along an arrow",
+    todo: "Move the arrow with the arrow keys: up, down, and with left and right farther away and \
+           nearer. The shape at its tail is cast along it. The button takes the next shape. Each \
+           small white ball is one more cast of the same shape, 81 of them, 5 cm apart: it is \
+           where the middle of the shape was stopped.",
+    right: "The pale copy stands where the shape first touches something, and a line shows the \
+            normal there. The panel says which shape it is and after how many metres. Before the \
+            thin wall, 5 mm thick, the white balls make a straight line without a gap.",
+    wrong: "A copy inside the wall or behind it; no copy although the path crosses something; a \
+            white ball behind the wall; a gap in their line where the wall is.",
+    button: Some(("Next shape", next)),
+    build,
+};
+
+/// Every cast goes this far, metres.
+const LENGTH: f32 = 7.0;
+/// Half as thick as the wall is, metres.
+pub(super) const WALL: f32 = 0.0025;
+/// Where the wall stands, and how far up and down it goes.
+pub(super) const WALL_AT: [f32; 2] = [2.0, 1.2];
+
+static KINDS: [ShapeKind; 4] = [
+    ShapeKind::Sphere { radius: 0.12 },
+    ShapeKind::Box {
+        half_extents: Vec3::new(0.2, 0.1, 0.15),
+    },
+    ShapeKind::Capsule {
+        half_height: 0.2,
+        radius: 0.06,
+    },
+    ShapeKind::Hull { asset: 2 },
+];
+
+fn lean() -> Quat {
+    turned_about(Vec3::new(0.0, 0.0, 1.0), 0.6)
+}
+
+fn build() -> Result<Stage, PhysError> {
+    // From the side the casts come from: the wall would hide where they stop.
+    let camera = Camera::new([0.0, 0.0, 0.0], -0.3, 0.15, 9.6);
+    let mut stage = Stage::new(&WorldConfig::default(), camera)?;
+    let cuboid = |x: f32, y: f32, z: f32| ShapeKind::Box {
+        half_extents: Vec3::new(x, y, z),
+    };
+    let [x, high] = WALL_AT;
+    // Between the heights of 0 and 0.45 m nothing is in front of the wall, for the largest of the
+    // shapes that are cast too.
+    let still = [
+        (
+            cuboid(WALL, high, 0.6),
+            Vec3::new(x, 0.0, 0.0),
+            Quat::IDENTITY,
+        ),
+        (
+            ShapeKind::Capsule {
+                half_height: 0.5,
+                radius: 0.15,
+            },
+            Vec3::new(0.4, 1.7, 0.0),
+            lean(),
+        ),
+        (
+            ShapeKind::Sphere { radius: 0.35 },
+            Vec3::new(0.7, -1.8, 0.0),
+            Quat::IDENTITY,
+        ),
+        (
+            ShapeKind::Hull { asset: 3 },
+            Vec3::new(-0.3, -1.1, 0.0),
+            lean(),
+        ),
+        (cuboid(0.3, 0.3, 0.3), Vec3::new(3.0, 1.7, 0.0), lean()),
+    ];
+    for (kind, position, rotation) in still {
+        let body = BodyDesc {
+            body_type: BodyType::Static,
+            position,
+            rotation: rotation.normalized(),
+            ..BodyDesc::default()
+        };
+        stage.add(&body, &[shape_of(kind)])?;
+    }
+    stage.caster = Some(Caster::new(
+        &KINDS,
+        turned_about(Vec3::new(0.0, 0.0, 1.0), 0.3).normalized(),
+        Vec3::new(-3.6, 0.2, 0.0),
+        Vec3::new(LENGTH, 0.0, 0.0),
+    ));
+    Ok(stage)
+}
+
+fn next(stage: &mut Stage) {
+    stage.variant.number = (stage.variant.number + 1) % KINDS.len() as u32;
+}
diff --git a/apps/sandbox_desktop/src/scenes/s8_pairs.rs b/apps/sandbox_desktop/src/scenes/s8_pairs.rs
new file mode 100644
index 0000000..6f4eee1
--- /dev/null
+++ b/apps/sandbox_desktop/src/scenes/s8_pairs.rs
@@ -0,0 +1,126 @@
+//! S8: one pair of every two kinds of shape. The right one of each moves into the left one and
+//! out again.
+
+use super::{Scene, Stage, set_state, shape_of};
+use crate::camera::Camera;
+use phys_world::{BodyDesc, BodyHandle, BodyType, PhysError, Quat, ShapeKind, Vec3};
+
+pub static SCENE: Scene = Scene {
+    key: "s8",
+    title: "S8  Every pair",
+    todo: "Watch. Ten pairs, one for every two kinds of shape. The right shape of each moves \
+           slowly into the grey one on its left and out again. There is no gravity. A ball marks \
+           each contact point, a line its normal, and the colour is the ID of the point.",
+    right: "The dots appear just before the shapes meet and lie on the surface of the grey one. \
+            Every line points from the left shape to the right one. A sphere has one dot. A \
+            capsule beside a box, a hull or a capsule has two. Box and hull in any mixture have \
+            four. The shapes pass through each other: that is right in this phase.",
+    wrong: "Dots in the air or deep inside a shape; a line that jumps to the other side; a pair \
+            that never gets a dot; a colour that changes while a shape only goes on moving.",
+    button: None,
+    build,
+};
+
+/// Ticks from the start to the deepest place, and as many back.
+pub(super) const WAY: u64 = 300;
+/// 0.5 m in 300 ticks.
+const SPEED: f32 = 0.1;
+/// Between the two shapes at the start, metres.
+pub(super) const GAP: f32 = 0.35;
+
+/// The left shape, the right shape, the name, and how many dots they have when they meet.
+pub(super) const PAIRS: [(ShapeKind, ShapeKind, &str, u32); 10] = [
+    (BALL, BALL, "sphere sphere", 1),
+    (BALL, CUBE, "sphere box", 1),
+    (BALL, ROD, "sphere capsule", 1),
+    (BALL, WEDGE, "sphere hull", 1),
+    (CUBE, CUBE, "box box", 4),
+    (CUBE, ROD, "box capsule", 2),
+    (CUBE, WEDGE, "box hull", 4),
+    (ROD, ROD, "capsule capsule", 2),
+    (ROD, WEDGE, "capsule hull", 2),
+    (WEDGE, WEDGE, "hull hull", 4),
+];
+
+const BALL: ShapeKind = ShapeKind::Sphere { radius: 0.5 };
+const CUBE: ShapeKind = ShapeKind::Box {
+    half_extents: Vec3::new(0.5, 0.5, 0.5),
+};
+/// It stands upright, so it lies along the side of the other shape.
+const ROD: ShapeKind = ShapeKind::Capsule {
+    half_height: 0.45,
+    radius: 0.3,
+};
+/// The first hull of `hull_points`: its flat side is at x = -0.5.
+const WEDGE: ShapeKind = ShapeKind::Hull { asset: 1 };
+
+/// From the middle of a shape to the side that meets the other one, metres.
+fn reach(kind: &ShapeKind) -> f32 {
+    match kind {
+        ShapeKind::Capsule { radius, .. } => *radius,
+        _ => 0.5,
+    }
+}
+
+/// Where the two surfaces of a pair meet.
+pub(super) fn middle(number: usize) -> Vec3 {
+    // Three rows of three, and the last one below in the middle.
+    let (column, row) = if number < 9 {
+        (number % 3, number / 3)
+    } else {
+        (1, 3)
+    };
+    Vec3::new(column as f32 * 3.0 - 3.0, 3.0 - row as f32 * 2.0, 0.0)
+}
+
+fn start(number: usize) -> Vec3 {
+    middle(number) + Vec3::new(GAP + reach(&PAIRS[number].1), 0.0, 0.0)
+}
+
+fn build() -> Result<Stage, PhysError> {
+    let mut stage = Stage::for_contacts(Camera::new([0.0, 0.0, 0.0], 0.3, 0.2, 10.5))?;
+    for (number, (left, right, name, _)) in PAIRS.iter().enumerate() {
+        // Half a turn about Y, so that the flat side of a hull looks to the right.
+        let still = BodyDesc {
+            body_type: BodyType::Static,
+            position: middle(number) - Vec3::new(reach(left), 0.0, 0.0),
+            rotation: Quat {
+                x: 0.0,
+                y: 1.0,
+                z: 0.0,
+                w: 0.0,
+            },
+            ..BodyDesc::default()
+        };
+        let still = stage.add(&still, &[shape_of(*left)])?;
+        stage.watched.push((name, still));
+        let moving = BodyDesc {
+            position: start(number),
+            ..BodyDesc::default()
+        };
+        stage.add(&moving, &[shape_of(*right)])?;
+    }
+    stage.script = script;
+    Ok(stage)
+}
+
+/// Turns the moving shapes round at both ends of their way. At the outer end each is put exactly
+/// where it began, so that nothing adds up over hours.
+fn script(stage: &mut Stage) -> Result<(), PhysError> {
+    let tick = stage.world.tick() % (2 * WAY);
+    if !tick.is_multiple_of(WAY) {
+        return Ok(());
+    }
+    let moving = stage.things.iter().take(2 * PAIRS.len()).skip(1).step_by(2);
+    let moving: Vec<BodyHandle> = moving.map(|thing| thing.body).collect();
+    for (number, body) in moving.into_iter().enumerate() {
+        let mut state = stage.world.body_state(body)?;
+        let inwards = if tick == 0 { -1.0 } else { 1.0 };
+        state.linear_velocity = Vec3::new(inwards * SPEED, 0.0, 0.0);
+        if tick == 0 {
+            state.position = start(number);
+        }
+        set_state(stage, body, &state)?;
+    }
+    Ok(())
+}
diff --git a/apps/sandbox_desktop/src/scenes/s9_rocking.rs b/apps/sandbox_desktop/src/scenes/s9_rocking.rs
new file mode 100644
index 0000000..f41d8ea
--- /dev/null
+++ b/apps/sandbox_desktop/src/scenes/s9_rocking.rs
@@ -0,0 +1,108 @@
+//! S9: a box on a floor that rocks from its face to an edge, to a corner and back.
+
+use super::{Scene, Stage, put_at, shape_of, turned_about};
+use crate::camera::Camera;
+use phys_world::{BodyDesc, BodyType, PhysError, Quat, ShapeKind, Vec3};
+
+pub static SCENE: Scene = Scene {
+    key: "s9",
+    title: "S9  A box tilts on a floor",
+    todo: "Watch. Before every tick the scene puts the box where it has to be: on its face, then \
+           tilted onto an edge, then onto a corner, and the same way back. The button turns it by \
+           45 degrees about the vertical.",
+    right: "Four dots while it stands on its face, two on the edge, one on the corner. While the \
+            box rocks slowly a dot keeps its colour: the two of the edge are two of the four, and \
+            the one of the corner is one of the two. All lines point straight up.",
+    wrong: "Dots that change their colour while the box hardly moves; three dots or one on a flat \
+            face; flicker between four and two; a line that is not upright.",
+    button: Some(("Turn by 45 degrees", turn)),
+    build,
+};
+
+/// Half a side of the box, metres.
+const HALF: f32 = 0.5;
+/// How deep its lowest corner is in the floor, metres.
+pub(super) const DEPTH: f32 = 0.001;
+/// Ticks: on the face, onto the edge, onto the corner, on the corner. Then the same way back.
+pub(super) const PARTS: [u64; 4] = [90, 240, 240, 60];
+/// How far it tilts onto the edge and onto the corner, radians.
+const TILTS: [f32; 2] = [0.5, 0.45];
+
+pub(super) const CUBE: ShapeKind = ShapeKind::Box {
+    half_extents: Vec3::new(HALF, HALF, HALF),
+};
+
+/// How far the box has gone onto the edge and onto the corner, each from 0 to 1.
+pub(super) fn progress(tick: u64) -> [f32; 2] {
+    let length: u64 = PARTS.iter().sum();
+    let at = tick % (2 * length);
+    let at = if at < length { at } else { 2 * length - at };
+    let done = |before: u64, part: u64| {
+        let ticks = at.saturating_sub(before).min(part);
+        ticks as f32 / part as f32
+    };
+    [
+        done(PARTS[0], PARTS[1]),
+        done(PARTS[0] + PARTS[1], PARTS[2]),
+    ]
+}
+
+/// The rotation of the rocking box at a tick, and how high its middle is over the floor.
+pub(super) fn rocking(tick: u64, turned: bool) -> (Quat, f32) {
+    let [edge, corner] = progress(tick);
+    let around = if turned {
+        std::f32::consts::FRAC_PI_4
+    } else {
+        0.0
+    };
+    let whole = turned_about(Vec3::new(0.0, 1.0, 0.0), around)
+        * turned_about(Vec3::new(1.0, 0.0, 0.0), corner * TILTS[1])
+        * turned_about(Vec3::new(0.0, 0.0, 1.0), edge * TILTS[0]);
+    let rotation = whole.normalized();
+    let corners = [0, 1, 2, 3, 4, 5, 6, 7].map(|k: u32| {
+        let side = |bit: u32| if k >> bit & 1 == 0 { -HALF } else { HALF };
+        Vec3::new(side(0), side(1), side(2))
+    });
+    (rotation, height_of(&corners, rotation))
+}
+
+/// How high the middle of a shape with these corners is when its lowest one is [`DEPTH`] deep in a
+/// floor at height 0.
+pub(super) fn height_of(corners: &[Vec3], rotation: Quat) -> f32 {
+    let heights = corners.iter().map(|corner| rotation.rotate(*corner).y);
+    -heights.fold(f32::INFINITY, f32::min) - DEPTH
+}
+
+fn build() -> Result<Stage, PhysError> {
+    let mut stage = Stage::for_contacts(Camera::new([0.0, 0.35, 0.0], 0.6, 0.35, 4.2))?;
+    let floor = BodyDesc {
+        body_type: BodyType::Static,
+        position: Vec3::new(0.0, -0.1, 0.0),
+        ..BodyDesc::default()
+    };
+    let slab = ShapeKind::Box {
+        half_extents: Vec3::new(1.6, 0.1, 1.2),
+    };
+    stage.add(&floor, &[shape_of(slab)])?;
+    let (rotation, height) = rocking(0, false);
+    let cube = BodyDesc {
+        position: Vec3::new(0.0, height, 0.0),
+        rotation,
+        ..BodyDesc::default()
+    };
+    let cube = stage.add(&cube, &[shape_of(CUBE)])?;
+    stage.watched.push(("box", cube));
+    stage.script = script;
+    Ok(stage)
+}
+
+fn script(stage: &mut Stage) -> Result<(), PhysError> {
+    let (_, body) = stage.watched[0];
+    let (rotation, height) = rocking(stage.world.tick(), stage.variant.number == 1);
+    put_at(stage, body, Vec3::new(0.0, height, 0.0), rotation)
+}
+
+fn turn(stage: &mut Stage) {
+    stage.touch();
+    stage.variant.number = 1 - stage.variant.number;
+}
diff --git a/apps/sandbox_desktop/src/scenes/tests.rs b/apps/sandbox_desktop/src/scenes/tests.rs
index 1dc1104..bb72063 100644
--- a/apps/sandbox_desktop/src/scenes/tests.rs
+++ b/apps/sandbox_desktop/src/scenes/tests.rs
@@ -402,6 +402,268 @@ fn s7_the_marks_are_where_the_text_says() {
     );
 }
 
+fn contacts(stage: &mut Stage) -> Vec<DebugContact> {
+    stage.read_contacts();
+    assert_eq!(stage.message, "");
+    stage.contacts.clone()
+}
+
+/// The IDs of the points of a contact, sorted.
+fn ids(found: &DebugContact) -> Vec<u32> {
+    let points = &found.contact.points[..found.contact.count as usize];
+    let mut ids: Vec<u32> = points.iter().map(|point| point.feature).collect();
+    ids.sort_unstable();
+    ids
+}
+
+fn places(found: &DebugContact) -> &[Vec3] {
+    &found.places[..found.contact.count as usize]
+}
+
+fn near(a: Vec3, b: Vec3, by: f32) -> bool {
+    (a - b).length() < by
+}
+
+/// A contact is there from this gap on: `MATH.md` 6.1. An `f64` in the engine.
+const MARGIN: f32 = phys_collision::SPECULATIVE_MARGIN as f32;
+
+/// S8: each pair has its dots exactly while the gap is under the margin, so many as the text says,
+/// on the surface of the left shape, with the normal to the right and always the same IDs.
+#[test]
+fn s8_every_pair_has_its_dots_while_the_shapes_are_near_each_other() {
+    let mut stage = opened("s8");
+    let mut names: Vec<Option<Vec<u32>>> = vec![None; s8_pairs::PAIRS.len()];
+    for tick in 1..=2 * s8_pairs::WAY {
+        stage.one_tick_of_time();
+        let way = if tick <= s8_pairs::WAY {
+            tick
+        } else {
+            2 * s8_pairs::WAY - tick
+        };
+        // 0.1 m/s for so many ticks of 1/60 s.
+        let gap = s8_pairs::GAP - 0.1 * way as f32 / 60.0;
+        if (gap - MARGIN).abs() < 1e-3 {
+            continue;
+        }
+        let found = contacts(&mut stage);
+        assert_eq!(found.len(), if gap < MARGIN { 10 } else { 0 }, "{tick}");
+        for found in &found {
+            let at = stage.things.iter().position(|t| t.shape == found.pair.a);
+            let number = at.expect("a shape of the scene") / 2;
+            let (_, _, name, dots) = s8_pairs::PAIRS[number];
+            assert_eq!(stage.things[2 * number + 1].shape, found.pair.b, "{name}");
+            assert_eq!(found.contact.count, dots, "{name} at tick {tick}");
+            let right = Vec3::new(1.0, 0.0, 0.0);
+            assert!(near(found.contact.normal, right, 1e-3), "{name}");
+            for (place, point) in places(found).iter().zip(found.contact.points) {
+                let surface = s8_pairs::middle(number).x;
+                assert!((place.x - surface).abs() < 1e-4, "{name} {place:?}");
+                assert!((point.separation - gap).abs() < 1e-3, "{name} {gap}");
+            }
+            let first = names[number].get_or_insert_with(|| ids(found));
+            assert_eq!(*first, ids(found), "{name} at tick {tick}");
+        }
+    }
+    assert!(names.iter().all(Option::is_some));
+}
+
+/// S9: the dots are the corners of the box that are nearer to the floor than the margin: four, then
+/// the two of the edge, then the one it stands on. The normal stays upright, and a dot that stays
+/// keeps its ID.
+#[test]
+fn s9_the_dots_are_the_low_corners_and_a_dot_that_stays_keeps_its_id() {
+    for turned in [false, true] {
+        let mut stage = opened("s9");
+        if turned {
+            press(&mut stage, "s9");
+        }
+        let mut before: Option<Vec<u32>> = None;
+        let mut seen = [0u32; 5];
+        let way: u64 = s9_rocking::PARTS.iter().sum();
+        for tick in 0..2 * way {
+            stage.one_tick_of_time();
+            let (rotation, height) = s9_rocking::rocking(tick, turned);
+            let corners = [0, 1, 2, 3, 4, 5, 6, 7].map(|k: u32| {
+                let side = |bit: u32| if k >> bit & 1 == 0 { -0.5 } else { 0.5 };
+                rotation.rotate(Vec3::new(side(0), side(1), side(2))) + Vec3::new(0.0, height, 0.0)
+            });
+            let found = contacts(&mut stage);
+            assert_eq!(found.len(), 1);
+            let up = Vec3::new(0.0, 1.0, 0.0);
+            assert!(near(found[0].contact.normal, up, 1e-4), "tick {tick}");
+            if corners.iter().any(|c| (c.y - MARGIN).abs() < 1e-5) {
+                before = None;
+                continue;
+            }
+            let low = corners.iter().filter(|c| c.y < MARGIN).count();
+            assert_eq!(found[0].contact.count as usize, low, "tick {tick}");
+            seen[low] += 1;
+            for place in places(&found[0]) {
+                let under = |c: &Vec3| near(Vec3::new(c.x, 0.0, c.z), *place, 1e-4);
+                assert!(corners.iter().any(under), "tick {tick}: {place:?}");
+            }
+            let now = ids(&found[0]);
+            if let Some(before) = &before {
+                let (few, many) = if now.len() < before.len() {
+                    (&now, before)
+                } else {
+                    (before, &now)
+                };
+                assert!(few.iter().all(|id| many.contains(id)), "tick {tick}");
+            }
+            before = Some(now);
+        }
+        assert!(seen[4] > 100 && seen[2] > 100 && seen[1] > 100, "{seen:?}");
+        assert_eq!(seen[0] + seen[3], 0);
+    }
+}
+
+/// S10: out there a place has steps of 0.24 mm. So the far half has the same dots as the near one but
+/// for that, and where it has one more or one less, that one is as near to the margin.
+#[test]
+fn s10_the_far_half_has_the_dots_of_the_near_one() {
+    const STEPS: f32 = 6e-4;
+    let mut stage = opened("s10");
+    let [near_floor, far_floor] = [0, 4].map(|k| stage.things[k].shape);
+    let mut compared = 0;
+    for tick in 0..1260 {
+        stage.one_tick_of_time();
+        let all = contacts(&mut stage);
+        let of = |floor: ShapeHandle| -> Vec<DebugContact> {
+            all.iter().filter(|c| c.pair.a == floor).copied().collect()
+        };
+        let (here, there) = (of(near_floor), of(far_floor));
+        assert_eq!((here.len(), there.len()), (3, 3), "tick {tick}");
+        for (here, there) in here.iter().zip(&there) {
+            assert!(near(here.contact.normal, there.contact.normal, 1e-4));
+            let listed = |found: &DebugContact, k: usize| {
+                let anchor = narrow(s10_far::ANCHORS[k]);
+                let points = found.contact.points.iter().zip(found.places);
+                let points = points.take(found.contact.count as usize);
+                points
+                    .map(|(point, at)| (point.feature, point.separation, at - anchor))
+                    .collect::<Vec<_>>()
+            };
+            let (here, there) = (listed(here, 0), listed(there, 1));
+            for (some, others) in [(&here, &there), (&there, &here)] {
+                for (id, separation, at) in some {
+                    match others.iter().find(|(other, _, _)| other == id) {
+                        Some((_, _, other)) => {
+                            assert!(near(*at, *other, STEPS), "tick {tick}: {at:?} {other:?}");
+                            compared += 1;
+                        }
+                        None => assert!(*separation > MARGIN - STEPS, "tick {tick}: {id}"),
+                    }
+                }
+            }
+        }
+    }
+    assert!(compared > 10_000, "{compared}");
+}
+
+/// S11: the dots of each pair, and what its text says about the line.
+#[test]
+fn s11_the_hard_pairs_have_the_dots_and_the_lines_of_their_texts() {
+    let mut stage = opened("s11");
+    let up = Vec3::new(0.0, 1.0, 0.0);
+    let dots = [1, 4, 4, 4, 1, 4];
+    for (number, case) in s11_hard::cases().iter().enumerate() {
+        assert_eq!(stage.variant.says, case.says);
+        let found = contacts(&mut stage);
+        assert_eq!(found.len(), 1, "{}", case.says);
+        let found = found[0];
+        assert_eq!(found.contact.count, dots[number], "{}", case.says);
+        let normal = found.contact.normal;
+        let points = &found.contact.points[..dots[number] as usize];
+        let all = |gap: f32| points.iter().all(|p| (p.separation - gap).abs() < 1e-5);
+        match number {
+            // Across both needles: at right angles to their long axes.
+            0 => {
+                for rotation in [case.still.1, case.free.1] {
+                    let along = rotation.rotate(Vec3::new(1.0, 0.0, 0.0));
+                    assert!(normal.dot(along).abs() < 1e-5);
+                }
+                assert!(normal.z > 0.99 && all(0.005), "{found:?}");
+            }
+            1 => assert!(near(normal, up, 1e-5) && all(0.005), "{found:?}"),
+            // The lower edge goes from -0.8 to 0.8 along Z, the upper one from -0.4 to 1.2. The pose
+            // is in `f32`: each edge is up to about 1e-7 m beside its place, and over a gap of
+            // 5 mm that turns the shortest line by up to 4e-5.
+            4 => {
+                assert!(near(normal, up, 5e-5) && all(0.005), "{found:?}");
+                let at = found.places[0];
+                assert!(at.x.abs() < 1e-5 && (-0.4..=0.8).contains(&at.z), "{at:?}");
+            }
+            2 => assert!(near(normal, up, 1e-5) && all(0.0), "{found:?}"),
+            // The shortest way out is 0.7 m to the right.
+            3 => {
+                assert!(near(normal, Vec3::new(1.0, 0.0, 0.0), 1e-5));
+                assert!(points.iter().any(|p| (p.separation + 0.7).abs() < 1e-5));
+                assert!(points.iter().all(|p| p.separation > -0.7 - 1e-5));
+            }
+            _ => {
+                assert!(near(normal, up, 1e-5) && all(-0.001), "{found:?}");
+                let hexagon = &hull_points()[3][..6];
+                let has_a_dot = |corner: &&Vec3| {
+                    let floor = Vec3::new(corner.x, 0.1, corner.z);
+                    places(&found).iter().any(|at| near(*at, floor, 1e-4))
+                };
+                assert_eq!(hexagon.iter().filter(has_a_dot).count(), 4);
+            }
+        }
+        press(&mut stage, "s11");
+    }
+    assert_eq!(stage.variant.number, 0, "round and round");
+    assert_eq!(stage.world.in_use(CapacityKind::Bodies), 2);
+}
+
+/// S12: at the height of the bare wall every cast of the row stops before it, each shape at one
+/// distance; no cast that starts within the wall's height ends behind it; and the copy touches what
+/// the panel says it touches.
+#[test]
+fn s12_no_cast_goes_through_the_thin_wall() {
+    let mut stage = opened("s12");
+    let wall = stage.things[0].shape;
+    let [wall_x, wall_top] = s12_casts::WALL_AT;
+    let face = wall_x - s12_casts::WALL;
+    for _ in 0..4 {
+        stage.refresh();
+        let caster = stage.caster.as_ref().expect("the scene casts");
+        assert_eq!(caster.error, None);
+        let bare: Vec<Vec3> = caster
+            .row
+            .iter()
+            .copied()
+            .filter(|at| at.y > -0.01 && at.y < 0.46)
+            .collect();
+        assert_eq!(bare.len(), 10, "0.00, 0.05, ... 0.45");
+        for at in &bare {
+            assert!(at.x < face && (at.x - bare[0].x).abs() < 1e-4, "{bare:?}");
+        }
+        let starts = (-ROW_HALF..=ROW_HALF).map(|step| step as f32 * caster::ROW_STEP);
+        let level = |y: f32| caster.row.iter().find(|at| (at.y - y).abs() < 1e-3);
+        for y in starts.filter(|y| y.abs() < wall_top) {
+            assert!(level(y).expect("it meets something").x < face, "{y}");
+        }
+
+        let touch = caster.found.expect("the arrow points at the wall");
+        assert_eq!(touch.shape, wall);
+        assert!(near(touch.normal, Vec3::new(1.0, 0.0, 0.0), 1e-4));
+        assert!((touch.at.x - bare[0].x).abs() < 1e-4);
+        let point = touch.point.expect("it touches");
+        assert!((point.x - face).abs() < 1e-4, "{point:?}");
+        assert!((touch.at.x - caster.from.x - touch.distance).abs() < 1e-4);
+        press(&mut stage, "s12");
+    }
+    // The arrow moves, and over everything there is nothing to meet.
+    let before = stage.caster.as_ref().expect("the scene casts").from;
+    stage.move_arrow(-1.0, 60.0);
+    stage.refresh();
+    let caster = stage.caster.as_ref().expect("the scene casts");
+    assert!(near(caster.from, before + Vec3::new(-0.05, 3.0, 0.0), 1e-5));
+    assert_eq!((&caster.found, &caster.error), (&None, &None));
+}
+
 /// The checklist's item 6: the panel's numbers.
 #[test]
 fn awake_and_asleep_are_counted_by_body() {
diff --git a/apps/sandbox_desktop/src/ui.rs b/apps/sandbox_desktop/src/ui.rs
index 9bdd74c..41cd9ac 100644
--- a/apps/sandbox_desktop/src/ui.rs
+++ b/apps/sandbox_desktop/src/ui.rs
@@ -3,7 +3,7 @@
 
 use crate::camera::V3;
 use crate::render::DrawStats;
-use crate::scenes::{Kind, ProbeKind, SCENES, Scene, Stage};
+use crate::scenes::{Kind, ProbeKind, ROW_HALF, SCENES, Scene, Stage};
 use crate::viewer::{Action, Viewer, command_of};
 use egui::{Align2, Color32, FontId, RichText, Ui};
 use phys_world::{BodyHandle, CapacityKind, PhysError, ShapeHandle, Vec3};
@@ -71,6 +71,9 @@ fn tools(ui: &mut Ui, viewer: &mut Viewer, stats: DrawStats, pressed: &mut Vec<A
     {
         pressed.push(Action::Button);
     }
+    if !viewer.stage.variant.says.is_empty() {
+        ui.label(viewer.stage.variant.says);
+    }
     if matches!(
         viewer.stage.refused,
         Some(PhysError::CapacityExceeded { .. })
@@ -81,13 +84,16 @@ fn tools(ui: &mut Ui, viewer: &mut Viewer, stats: DrawStats, pressed: &mut Vec<A
         ui.label(RichText::new(&viewer.stage.message).strong());
     }
 
+    caster(ui, &viewer.stage);
+
     ui.separator();
-    numbers(ui, &viewer.stage, stats);
+    numbers(ui, &viewer.stage, viewer.show.contacts, stats);
 
     ui.separator();
     ui.horizontal_wrapped(|ui| {
         button(ui, Action::Boxes, Some(viewer.show.boxes), pressed);
         button(ui, Action::Pairs, Some(viewer.show.pairs), pressed);
+        button(ui, Action::Contacts, Some(viewer.show.contacts), pressed);
         button(ui, Action::Follow, Some(viewer.stage.follow), pressed);
     });
     ui.horizontal_wrapped(|ui| {
@@ -118,8 +124,34 @@ fn texts(ui: &mut Ui, scene: &Scene) {
     }
 }
 
-fn numbers(ui: &mut Ui, stage: &Stage, stats: DrawStats) {
+/// What a cast met first, and after how many metres.
+fn caster(ui: &mut Ui, stage: &Stage) {
+    let Some(caster) = &stage.caster else { return };
+    ui.separator();
+    match (&caster.error, &caster.found) {
+        (Some(error), _) => {
+            ui.colored_label(BAD, error);
+        }
+        (None, None) => {
+            ui.label("The cast meets nothing.");
+        }
+        (None, Some(touch)) => {
+            let shape = name_of(stage, touch.shape);
+            ui.monospace(format!("meets  {shape} after {:.4} m", touch.distance));
+            ui.monospace(format!("normal {}", three(touch.normal, 3)));
+        }
+    }
+    let row = 2 * ROW_HALF + 1;
+    ui.label(format!(
+        "of the row {} of {row} casts meet something",
+        caster.row.len()
+    ));
+}
+
+fn numbers(ui: &mut Ui, stage: &Stage, contacts: bool, stats: DrawStats) {
     let world = &stage.world;
+    let points = stage.contacts.iter().map(|found| found.contact.count);
+    let points: u32 = points.sum();
     let (awake, asleep) = stage.awake_and_asleep();
     let pairs = world.in_use(CapacityKind::Pairs);
     let room = world.capacity(CapacityKind::Pairs);
@@ -131,6 +163,14 @@ fn numbers(ui: &mut Ui, stage: &Stage, stats: DrawStats) {
         ("moved by the last tick", simulated.to_string()),
         ("shapes", world.in_use(CapacityKind::Shapes).to_string()),
         ("pairs (room)", format!("{pairs} ({room})")),
+        (
+            "contacts / points now",
+            if contacts {
+                format!("{} / {points}", stage.contacts.len())
+            } else {
+                "not asked".to_string()
+            },
+        ),
         ("outside the bound", world.out_of_range_bodies().to_string()),
         (
             "World::step()",
@@ -147,7 +187,8 @@ fn numbers(ui: &mut Ui, stage: &Stage, stats: DrawStats) {
             ui.end_row();
         }
     });
-    if stage.watched.is_empty() {
+    // A body without a name is only remembered by its scene.
+    if stage.watched.iter().all(|(name, _)| name.is_empty()) {
         return;
     }
     egui::Grid::new("watched").striped(true).show(ui, |ui| {
diff --git a/apps/sandbox_desktop/src/viewer.rs b/apps/sandbox_desktop/src/viewer.rs
index 8f0f804..8f49504 100644
--- a/apps/sandbox_desktop/src/viewer.rs
+++ b/apps/sandbox_desktop/src/viewer.rs
@@ -21,6 +21,7 @@ pub enum Action {
     Step,
     Boxes,
     Pairs,
+    Contacts,
     Follow,
     Choose(Kind),
     Spawn,
@@ -35,6 +36,17 @@ pub enum Action {
     Reserve,
     /// The scene's own button.
     Button,
+    /// Moves the arrow of a cast by one step.
+    Move(Way),
+}
+
+/// Where an arrow key points.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum Way {
+    Left,
+    Right,
+    Up,
+    Down,
 }
 
 /// One command: its key, its word for a script on the command line, and its button.
@@ -59,12 +71,13 @@ const fn command(
     }
 }
 
-pub static COMMANDS: [Command; 28] = [
+pub static COMMANDS: [Command; 38] = [
     command(Action::Pause, "SPACE", "pause", "Pause"),
     command(Action::Step, "N", "step", "One tick"),
     command(Action::Restart, "R", "restart", "Start again"),
     command(Action::Boxes, "B", "boxes", "Boxes"),
     command(Action::Pairs, "P", "pairs", "Pair lines"),
+    command(Action::Contacts, "G", "contacts", "Contacts"),
     command(Action::Follow, "F", "follow", "Follow the selected body"),
     command(Action::Choose(Kind::Sphere), "1", "sphere", "Sphere"),
     command(Action::Choose(Kind::Box), "2", "box", "Box"),
@@ -88,6 +101,15 @@ pub static COMMANDS: [Command; 28] = [
     command(Action::Open(4), "F5", "s5", "S5"),
     command(Action::Open(5), "F6", "s6", "S6"),
     command(Action::Open(6), "F7", "s7", "S7"),
+    command(Action::Open(7), "F8", "s8", "S8"),
+    command(Action::Open(8), "F9", "s9", "S9"),
+    command(Action::Open(9), "F10", "s10", "S10"),
+    command(Action::Open(10), "F11", "s11", "S11"),
+    command(Action::Open(11), "F12", "s12", "S12"),
+    command(Action::Move(Way::Left), "LEFT", "left", "Arrow: left"),
+    command(Action::Move(Way::Right), "RIGHT", "right", "Arrow: right"),
+    command(Action::Move(Way::Up), "UP", "up", "Arrow: up"),
+    command(Action::Move(Way::Down), "DOWN", "down", "Arrow: down"),
 ];
 
 /// The command of an action.
@@ -122,6 +144,7 @@ impl Viewer {
             show: Show {
                 boxes: stage.show_boxes,
                 pairs: stage.show_boxes,
+                contacts: stage.show_contacts,
             },
             stage,
             kind: Kind::Sphere,
@@ -163,6 +186,9 @@ impl Viewer {
             }
         }
         self.stage.refresh();
+        if self.show.contacts {
+            self.stage.read_contacts();
+        }
         let ray = self.mouse_ray();
         self.stage.probe_with(ray);
     }
@@ -189,6 +215,7 @@ impl Viewer {
             Action::Step => self.stage.single_step(),
             Action::Boxes => self.show.boxes = !self.show.boxes,
             Action::Pairs => self.show.pairs = !self.show.pairs,
+            Action::Contacts => self.show.contacts = !self.show.contacts,
             Action::Follow => self.stage.follow = !self.stage.follow,
             Action::Choose(kind) => self.kind = kind,
             Action::Spawn => self.spawn(1),
@@ -204,19 +231,41 @@ impl Viewer {
             }
             Action::Hold => self.stage.probe.held = !self.stage.probe.held,
             Action::Save => self.stage.save_now(),
-            Action::Restore => self.stage.restore(false),
-            Action::RestoreImage => self.stage.restore(true),
+            Action::Restore => self.restore(false),
+            Action::RestoreImage => self.restore(true),
             Action::Rebuild => self.stage.rebuild(),
             Action::Reserve => self.stage.reserve(),
             Action::Button => {
                 if let Some((_, press)) = self.scene().button {
                     press(&mut self.stage);
+                    self.go_to_the_variant();
                 }
             }
+            Action::Move(way) => {
+                let [right, up] = match way {
+                    Way::Left => [-1.0, 0.0],
+                    Way::Right => [1.0, 0.0],
+                    Way::Up => [0.0, 1.0],
+                    Way::Down => [0.0, -1.0],
+                };
+                self.stage.move_arrow(right, up);
+            }
         }
         self.look();
     }
 
+    fn restore(&mut self, from_image: bool) {
+        self.stage.restore(from_image);
+        self.go_to_the_variant();
+    }
+
+    /// The variants of a scene can be of very different size, so each has its own camera.
+    fn go_to_the_variant(&mut self) {
+        if let Some(camera) = self.stage.variant.camera {
+            self.camera = camera;
+        }
+    }
+
     fn spawn(&mut self, count: u32) {
         let ahead = self.camera.direction_at([0.0; 2], self.aspect);
         let eye = self.camera.eye();
diff --git a/apps/sandbox_desktop/src/window.rs b/apps/sandbox_desktop/src/window.rs
index 975b703..5237ae9 100644
--- a/apps/sandbox_desktop/src/window.rs
+++ b/apps/sandbox_desktop/src/window.rs
@@ -93,6 +93,16 @@ fn name_of(key: KeyCode) -> Option<&'static str> {
         KeyCode::F5 => "F5",
         KeyCode::F6 => "F6",
         KeyCode::F7 => "F7",
+        KeyCode::F8 => "F8",
+        KeyCode::F9 => "F9",
+        KeyCode::F10 => "F10",
+        KeyCode::F11 => "F11",
+        KeyCode::F12 => "F12",
+        KeyCode::KeyG => "G",
+        KeyCode::ArrowLeft => "LEFT",
+        KeyCode::ArrowRight => "RIGHT",
+        KeyCode::ArrowUp => "UP",
+        KeyCode::ArrowDown => "DOWN",
         _ => return None,
     })
 }
@@ -220,8 +230,8 @@ impl App {
             .filter(|_| down)
             .and_then(|name| COMMANDS.iter().find(|command| command.key == name));
         if let Some(command) = command {
-            // Only the single step goes on while its key is held.
-            if !event.repeat || command.action == Action::Step {
+            // Only the single step and the arrow go on while their key is held.
+            if !event.repeat || matches!(command.action, Action::Step | Action::Move(_)) {
                 self.viewer.perform(command.action);
             }
         }
@@ -391,6 +401,16 @@ mod tests {
             KeyCode::F5,
             KeyCode::F6,
             KeyCode::F7,
+            KeyCode::F8,
+            KeyCode::F9,
+            KeyCode::F10,
+            KeyCode::F11,
+            KeyCode::F12,
+            KeyCode::KeyG,
+            KeyCode::ArrowLeft,
+            KeyCode::ArrowRight,
+            KeyCode::ArrowUp,
+            KeyCode::ArrowDown,
         ];
         for command in &COMMANDS {
             let keys = letters
diff --git a/crates/phys_collision/Cargo.toml b/crates/phys_collision/Cargo.toml
index 3a21a04..8e5a6e5 100644
--- a/crates/phys_collision/Cargo.toml
+++ b/crates/phys_collision/Cargo.toml
@@ -1,6 +1,6 @@
 [package]
 name = "phys_collision"
-description = "Shapes, broad-phase, narrow-phase, manifolds, continuous collision and queries. Phase 3: shape data and convex hull assets; no collision yet."
+description = "Shapes, broad-phase, narrow-phase, manifolds, continuous collision and queries. Phase 6: distance, penetration, contact and cast for two convex shapes; no meshes yet."
 version.workspace = true
 edition.workspace = true
 license.workspace = true
diff --git a/crates/phys_collision/src/bounds.rs b/crates/phys_collision/src/bounds.rs
index 7634392..7d03824 100644
--- a/crates/phys_collision/src/bounds.rs
+++ b/crates/phys_collision/src/bounds.rs
@@ -14,6 +14,7 @@
 
 use crate::hull::HullAsset;
 use crate::shape::Geometry;
+use crate::vector::{larger, largest_part, length, wide};
 use phys_math::{Quat, Vec3, WideAabb};
 
 /// `MATH.md` 1: contacts are made when two shapes are closer than this. In `f64`, because
@@ -29,28 +30,27 @@ pub const AABB_MARGIN: f64 = 0.1;
 /// a millionth of the `f32` step there.
 const ROUNDING: f64 = 1.0 / (1u64 << 44) as f64;
 
-pub(crate) fn wide(v: Vec3) -> [f64; 3] {
-    [f64::from(v.x), f64::from(v.y), f64::from(v.z)]
-}
-
-pub(crate) fn larger(a: f64, b: f64) -> f64 {
-    if b > a { b } else { a }
-}
-
-fn largest_part(v: [f64; 3]) -> f64 {
-    larger(larger(v[0].abs(), v[1].abs()), v[2].abs())
-}
-
-pub(crate) fn length(v: [f64; 3]) -> f64 {
-    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
-}
-
 /// A place in the world: `x_world = origin + rows * x_local`. Exact up to `f64` rounding.
+///
+/// ```
+/// use phys_math::{Quat, Vec3};
+/// let frame = phys_collision::Frame::new(Vec3::new(1.0, 2.0, 3.0), Quat::IDENTITY);
+/// assert_eq!(frame.origin(), [1.0, 2.0, 3.0]);
+/// ```
+///
+/// Only this crate sets its numbers, so the rows are always those of a rotation (finding m2 of the Phase 6
+/// gate review: with rows of 1e300 a contact had the normal `inf`):
+///
+/// ```compile_fail,E0616
+/// use phys_math::{Quat, Vec3};
+/// let mut frame = phys_collision::Frame::new(Vec3::new(1.0, 2.0, 3.0), Quat::IDENTITY);
+/// frame.rows[0][0] = 1e300;
+/// ```
 #[derive(Clone, Copy, Debug, PartialEq)]
 pub struct Frame {
-    pub origin: [f64; 3],
+    pub(crate) origin: [f64; 3],
     /// The rotation matrix by rows: local axes to world axes.
-    pub rows: [[f64; 3]; 3],
+    pub(crate) rows: [[f64; 3]; 3],
     /// The size of the numbers the origin was summed from: what its rounding error is in
     /// proportion to, also where the sum itself came out near zero.
     size: f64,
@@ -67,6 +67,12 @@ impl Frame {
         }
     }
 
+    /// Where the frame's own origin is in the world.
+    #[inline]
+    pub fn origin(&self) -> [f64; 3] {
+        self.origin
+    }
+
     /// The frame of a part whose origin is at `offset` in this frame's axes and whose own
     /// axes are turned by `rotation` against them.
     pub fn place(&self, offset: [f64; 3], rotation: Quat) -> Frame {
diff --git a/crates/phys_collision/src/faces.rs b/crates/phys_collision/src/faces.rs
new file mode 100644
index 0000000..1aa7502
--- /dev/null
+++ b/crates/phys_collision/src/faces.rs
@@ -0,0 +1,683 @@
+//! The flat faces and the edges of a box or a hull, which the separating axes and the clipping of
+//! faces need (`docs/spec/MATH.md` 6.4 and 6.5; `docs/phases/phase-06/PLAN.md` 4.2).
+//!
+//! A hull asset stores triangles. A flat side with more than three corners is several of them, and
+//! their planes differ by what the rounding of the corners to `f32` did. Here they become one face
+//! with one plane. The corners stay as they are: nothing is moved, and no corner is left out of
+//! the shape.
+//!
+//! **How the triangles are gathered** ([`Faces::of_hull`]):
+//! 1. A face starts with the largest triangle that is in no face yet, so its first plane is a good
+//!    one. Equal areas go to the lower index.
+//! 2. A neighbour of the face joins it if the far corner of **either** of the two triangles lies in
+//!    the plane of the other, to [`FLAT`] of the size. Not of both: the plane of a sliver is made of
+//!    rounding, and its neighbour's is not.
+//! 3. And if its far corner lies in the plane of the whole face so far, to [`FLAT_FACE`]. Without
+//!    this a sliver that lies along an edge would join the two sides of that edge into one face.
+//! 4. The plane of a face is square to the sum of its triangles' normals, each as long as its
+//!    triangle is large (Newell's normal), and it goes through the corner of the hull that is
+//!    farthest out. So no corner is outside any plane.
+//!
+//! A hull that is thinner than these tolerances can lose its narrow sides that way, and then its
+//! faces are no closed surface. That is looked for ([`Faces::is_closed`]), and such a hull is
+//! gathered once more, now without the triangles that look another way than the face. If that is no
+//! closed surface either, because rounding has bent the narrow sides, it keeps its triangles.
+
+use crate::hull::{MAX_HULL_CORNERS, MAX_HULL_TRIANGLES};
+use crate::vector::{AXES, V3, ZERO, add, cross, dot, larger, length, sub, unit, wide};
+use phys_math::Vec3;
+
+/// The most edges of a polytope with [`MAX_HULL_CORNERS`] corners: `3 V - 6`, if every face is a
+/// triangle (Euler's formula).
+pub(crate) const MAX_EDGES: usize = 3 * MAX_HULL_CORNERS - 6;
+
+/// The sides of all faces together: each edge is a side of two.
+const MAX_SIDES: usize = 2 * MAX_EDGES;
+
+/// A corner this near to a plane lies in it, as a share of the hull's size. The corners are
+/// rounded to `f32`, each to at most 6e-8 of the size on each axis.
+const FLAT: f64 = 4.0e-7;
+
+/// The same for the plane of a face that is still growing. That plane is less sure than the one of a
+/// finished face, and [`FLAT`] has already been asked for between neighbours.
+const FLAT_FACE: f64 = 10.0 * FLAT;
+
+/// "In no face" and "not set".
+const NONE: u8 = u8::MAX;
+
+/// An edge: two corners, and the two faces that meet there.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub(crate) struct Edge {
+    /// The lower corner index first.
+    pub(crate) ends: [u8; 2],
+    /// The face that has this edge from the first corner to the second as one of its sides (they go
+    /// round counter-clockwise, seen from outside), then the one that has it the other way.
+    pub(crate) faces: [u8; 2],
+}
+
+/// The faces and edges of a polytope with at most 64 corners.
+#[derive(Clone, Debug, PartialEq)]
+pub(crate) struct Faces {
+    normals: [V3; MAX_HULL_TRIANGLES],
+    /// The corners of face `f` are `sides[starts[f]..starts[f + 1]]`.
+    starts: [u16; MAX_HULL_TRIANGLES + 1],
+    sides: [u8; MAX_SIDES],
+    edges: [Edge; MAX_EDGES],
+    face_count: u8,
+    edge_count: u8,
+}
+
+/// The six faces and twelve edges of every box. Corner `k` is on the upper side of axis `i` if bit
+/// `i` of `k` is set. The faces are `+x, -x, +y, -y, +z, -z`.
+pub(crate) static BOX_FACES: Faces = Faces::of_box();
+
+impl Faces {
+    const EMPTY: Faces = Faces {
+        normals: [ZERO; MAX_HULL_TRIANGLES],
+        starts: [0; MAX_HULL_TRIANGLES + 1],
+        sides: [0; MAX_SIDES],
+        edges: [Edge {
+            ends: [0; 2],
+            faces: [0; 2],
+        }; MAX_EDGES],
+        face_count: 0,
+        edge_count: 0,
+    };
+
+    /// The outward unit normals of the faces.
+    #[inline]
+    pub(crate) fn normals(&self) -> &[V3] {
+        &self.normals[..usize::from(self.face_count)]
+    }
+
+    /// The corners of a face, counter-clockwise seen from outside. The first is the lowest index.
+    #[inline]
+    pub(crate) fn sides(&self, face: usize) -> &[u8] {
+        &self.sides[usize::from(self.starts[face])..usize::from(self.starts[face + 1])]
+    }
+
+    #[inline]
+    pub(crate) fn edges(&self) -> &[Edge] {
+        &self.edges[..usize::from(self.edge_count)]
+    }
+
+    const fn of_box() -> Faces {
+        const SIDES: [[u8; 4]; 6] = [
+            [1, 3, 7, 5],
+            [0, 4, 6, 2],
+            [2, 6, 7, 3],
+            [0, 1, 5, 4],
+            [4, 5, 7, 6],
+            [0, 2, 3, 1],
+        ];
+        let mut faces = Faces::EMPTY;
+        let mut f = 0;
+        while f < 6 {
+            faces.normals[f][f / 2] = if f % 2 == 0 { 1.0 } else { -1.0 };
+            let mut k = 0;
+            while k < 4 {
+                faces.sides[4 * f + k] = SIDES[f][k];
+                k += 1;
+            }
+            faces.starts[f + 1] = 4 * (f as u16 + 1);
+            f += 1;
+        }
+        faces.face_count = 6;
+        // Every side that goes from the lower corner to the higher one is an edge; the face that
+        // has it the other way is looked for.
+        let mut f = 0;
+        while f < 6 {
+            let mut k = 0;
+            while k < 4 {
+                let ends = [SIDES[f][k], SIDES[f][(k + 1) % 4]];
+                if ends[0] < ends[1] {
+                    let mut other = 0;
+                    let mut found = 0;
+                    while other < 6 {
+                        let mut j = 0;
+                        while j < 4 {
+                            if SIDES[other][j] == ends[1] && SIDES[other][(j + 1) % 4] == ends[0] {
+                                found = other;
+                            }
+                            j += 1;
+                        }
+                        other += 1;
+                    }
+                    faces.edges[faces.edge_count as usize] = Edge {
+                        ends,
+                        faces: [f as u8, found as u8],
+                    };
+                    faces.edge_count += 1;
+                }
+                k += 1;
+            }
+            f += 1;
+        }
+        faces
+    }
+
+    /// The faces of a closed convex surface of triangles, by the rules at the top of this file.
+    /// Nothing is allocated.
+    pub(crate) fn of_hull(corners: &[Vec3], triangles: &[[u8; 3]]) -> Faces {
+        let surface = Triangles::new(corners, triangles);
+        let mut face_of = [NONE; MAX_HULL_TRIANGLES];
+        for one_way in [false, true] {
+            face_of = [NONE; MAX_HULL_TRIANGLES];
+            let count = surface.gather(&mut face_of, one_way);
+            if let Some(faces) = surface.outline(&face_of, count)
+                && faces.is_closed()
+            {
+                return faces;
+            }
+        }
+        for (index, face) in face_of.iter_mut().enumerate().take(triangles.len()) {
+            *face = index as u8;
+        }
+        // The triangles are a closed surface (`hull.rs`), so they have an outline each.
+        surface
+            .outline(&face_of, triangles.len())
+            .unwrap_or(Faces::EMPTY)
+    }
+
+    /// Whether the faces are the surface of one body: at least four of them, each with at least
+    /// three corners; every edge between two different ones; and Euler's formula for the corners
+    /// that are in use.
+    fn is_closed(&self) -> bool {
+        let count = usize::from(self.face_count);
+        let mut used = [false; MAX_HULL_CORNERS];
+        let mut corners = 0;
+        for face in 0..count {
+            if self.sides(face).len() < 3 {
+                return false;
+            }
+            for &corner in self.sides(face) {
+                corners += usize::from(!used[usize::from(corner)]);
+                used[usize::from(corner)] = true;
+            }
+        }
+        let sides = usize::from(self.starts[count]);
+        count >= 4
+            && self.edges().iter().all(|e| e.faces[0] != e.faces[1])
+            && sides == 2 * self.edges().len()
+            && corners + count == self.edges().len() + 2
+    }
+}
+
+/// A closed surface of triangles, while it is worked on.
+struct Triangles<'a> {
+    corners: &'a [Vec3],
+    triangles: &'a [[u8; 3]],
+    /// `(b - a) x (c - a)`: outwards, and as long as twice the area.
+    normals: [V3; MAX_HULL_TRIANGLES],
+    /// The triangle that has the side from the first corner to the second.
+    beside: [[u8; MAX_HULL_CORNERS]; MAX_HULL_CORNERS],
+    /// The largest distance of a corner from the origin of the hull: the rounding of a corner to
+    /// `f32` goes by that.
+    size: f64,
+}
+
+/// A plane through a point, with a normal of any length.
+#[derive(Clone, Copy)]
+struct Plane {
+    normal: V3,
+    through: V3,
+}
+
+impl Plane {
+    fn holds(&self, p: V3, tolerance: f64) -> bool {
+        let height = dot(self.normal, sub(p, self.through)).abs();
+        // A normal of length zero is no plane, and holds nothing.
+        height <= tolerance * length(self.normal) && dot(self.normal, self.normal) > 0.0
+    }
+}
+
+/// Whether two normals of any length are 60 degrees apart or more.
+fn looks_away(a: V3, b: V3) -> bool {
+    let along = dot(a, b);
+    along <= 0.0 || along * along < 0.25 * dot(a, a) * dot(b, b)
+}
+
+impl<'a> Triangles<'a> {
+    fn new(corners: &'a [Vec3], triangles: &'a [[u8; 3]]) -> Triangles<'a> {
+        let mut normals = [ZERO; MAX_HULL_TRIANGLES];
+        let mut beside = [[NONE; MAX_HULL_CORNERS]; MAX_HULL_CORNERS];
+        for (index, triangle) in triangles.iter().enumerate() {
+            let [a, b, c] = triangle.map(|k| wide(corners[usize::from(k)]));
+            normals[index] = cross(sub(b, a), sub(c, a));
+            for k in 0..3 {
+                let (from, to) = (triangle[k], triangle[(k + 1) % 3]);
+                beside[usize::from(from)][usize::from(to)] = index as u8;
+            }
+        }
+        let size = corners
+            .iter()
+            .fold(0.0, |size, p| larger(size, length(wide(*p))));
+        Triangles {
+            corners,
+            triangles,
+            normals,
+            beside,
+            size,
+        }
+    }
+
+    fn corner(&self, index: u8) -> V3 {
+        wide(self.corners[usize::from(index)])
+    }
+
+    fn plane(&self, triangle: usize) -> Plane {
+        Plane {
+            normal: self.normals[triangle],
+            through: self.corner(self.triangles[triangle][0]),
+        }
+    }
+
+    /// Puts every triangle into a face and gives the number of faces (rules 1 to 3). `one_way`: a
+    /// triangle that looks another way than the face does not join it.
+    fn gather(&self, face_of: &mut [u8; MAX_HULL_TRIANGLES], one_way: bool) -> usize {
+        let mut count = 0;
+        loop {
+            let mut first: Option<(f64, usize)> = None;
+            for (index, normal) in self.normals.iter().enumerate().take(self.triangles.len()) {
+                let area2 = dot(*normal, *normal);
+                if face_of[index] == NONE && first.is_none_or(|(most, _)| area2 > most) {
+                    first = Some((area2, index));
+                }
+            }
+            let Some((_, first)) = first else {
+                return count;
+            };
+            face_of[first] = count as u8;
+            let mut plane = self.plane(first);
+            // Until a whole round over the triangles adds none.
+            let mut grown = true;
+            while grown {
+                grown = false;
+                for index in 0..self.triangles.len() {
+                    if face_of[index] == NONE
+                        && !(one_way && looks_away(self.normals[index], plane.normal))
+                        && self.joins(index, count as u8, face_of, &plane)
+                    {
+                        face_of[index] = count as u8;
+                        plane.normal = add(plane.normal, self.normals[index]);
+                        grown = true;
+                    }
+                }
+            }
+            count += 1;
+        }
+    }
+
+    /// Whether a triangle joins a face that it shares a side with.
+    fn joins(&self, index: usize, face: u8, face_of: &[u8], plane: &Plane) -> bool {
+        let triangle = self.triangles[index];
+        for k in 0..3 {
+            let (from, to, far) = (triangle[k], triangle[(k + 1) % 3], triangle[(k + 2) % 3]);
+            let other = usize::from(self.beside[usize::from(to)][usize::from(from)]);
+            if face_of[other] != face {
+                continue;
+            }
+            let theirs = self.triangles[other];
+            let their_far = theirs
+                .into_iter()
+                .find(|c| *c != from && *c != to)
+                .unwrap_or(far);
+            let (far, their_far) = (self.corner(far), self.corner(their_far));
+            let flat = self.plane(other).holds(far, FLAT * self.size)
+                || self.plane(index).holds(their_far, FLAT * self.size);
+            if flat && plane.holds(far, FLAT_FACE * self.size) {
+                return true;
+            }
+        }
+        false
+    }
+
+    /// The outline of every face: the sides of its triangles that lead to another face, in one
+    /// round. `None` if some face has no such round, or more than one.
+    fn outline(&self, face_of: &[u8; MAX_HULL_TRIANGLES], count: usize) -> Option<Faces> {
+        let mut faces = Faces::EMPTY;
+        let mut used = 0;
+        for face in 0..count {
+            // From each corner of the outline to the next one.
+            let mut next = [NONE; MAX_HULL_CORNERS];
+            let (mut sum, mut length_of_outline, mut start) = (ZERO, 0, NONE);
+            for (index, triangle) in self.triangles.iter().enumerate() {
+                if usize::from(face_of[index]) != face {
+                    continue;
+                }
+                sum = add(sum, self.normals[index]);
+                for k in 0..3 {
+                    let (from, to) = (triangle[k], triangle[(k + 1) % 3]);
+                    let other = self.beside[usize::from(to)][usize::from(from)];
+                    if usize::from(face_of[usize::from(other)]) == face {
+                        continue;
+                    }
+                    if next[usize::from(from)] != NONE {
+                        return None;
+                    }
+                    next[usize::from(from)] = to;
+                    length_of_outline += 1;
+                    if start == NONE || from < start {
+                        start = from;
+                    }
+                }
+            }
+            if length_of_outline < 3 {
+                return None;
+            }
+            let mut corner = start;
+            for step in 0..length_of_outline {
+                *faces.sides.get_mut(used)? = corner;
+                used += 1;
+                let to = next[usize::from(corner)];
+                if to == NONE || (to == start) != (step + 1 == length_of_outline) {
+                    return None;
+                }
+                if corner < to {
+                    let other = self.beside[usize::from(to)][usize::from(corner)];
+                    *faces.edges.get_mut(usize::from(faces.edge_count))? = Edge {
+                        ends: [corner, to],
+                        faces: [face as u8, face_of[usize::from(other)]],
+                    };
+                    faces.edge_count += 1;
+                }
+                corner = to;
+            }
+            // If the sum has no length, the face is a sliver thinner than `f64` can show. Any
+            // direction will do for it: its plane touches the hull from outside all the same.
+            faces.normals[face] = unit(sum).unwrap_or(AXES[0]);
+            faces.starts[face + 1] = used as u16;
+        }
+        faces.face_count = count as u8;
+        Some(faces)
+    }
+}
+
+/// How far the corners reach along each normal: the planes of the faces.
+pub(crate) fn reaches(faces: &Faces, corners: &[Vec3]) -> [f64; MAX_HULL_TRIANGLES] {
+    let mut reaches = [0.0; MAX_HULL_TRIANGLES];
+    for (reach, normal) in reaches.iter_mut().zip(faces.normals()) {
+        *reach = corners.iter().fold(f64::NEG_INFINITY, |most, p| {
+            larger(most, dot(*normal, wide(*p)))
+        });
+    }
+    reaches
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::hull::HullAsset;
+    use crate::testing::{Rng, cube, lens, prism};
+
+    /// What the faces of every polytope must be, for its corners as they are.
+    fn check(faces: &Faces, corners: &[V3], flat: f64) {
+        let count = faces.normals().len();
+        let size = corners.iter().fold(0.0, |s, p| larger(s, length(*p)));
+        assert!(faces.is_closed(), "{faces:?}");
+        // Every edge is a side of its two faces, once in each direction, and no side is left over.
+        let mut sides = 0;
+        for face in 0..count {
+            let own = faces.sides(face);
+            sides += own.len();
+            assert_eq!(own.iter().min(), own.first());
+            for (k, from) in own.iter().enumerate() {
+                let to = own[(k + 1) % own.len()];
+                let place = usize::from(*from > to);
+                let ends = if *from < to { [*from, to] } else { [to, *from] };
+                let found: Vec<&Edge> = faces.edges().iter().filter(|e| e.ends == ends).collect();
+                assert_eq!(found.len(), 1);
+                assert_eq!(usize::from(found[0].faces[place]), face);
+            }
+        }
+        assert_eq!(sides, 2 * faces.edges().len());
+        for (face, normal) in faces.normals().iter().enumerate() {
+            assert!((length(*normal) - 1.0).abs() < 1.0e-15);
+            let own: Vec<V3> = faces
+                .sides(face)
+                .iter()
+                .map(|k| corners[usize::from(*k)])
+                .collect();
+            // The corners go round counter-clockwise, seen from outside.
+            let mut around = ZERO;
+            for k in 1..own.len() - 1 {
+                around = add(around, cross(sub(own[k], own[0]), sub(own[k + 1], own[0])));
+            }
+            assert!(dot(around, *normal) > 0.0);
+            // Flat, and nothing is outside.
+            let height = |p: V3| dot(*normal, p);
+            let top = corners
+                .iter()
+                .fold(f64::NEG_INFINITY, |t, p| larger(t, height(*p)));
+            for p in &own {
+                assert!(
+                    height(*p) >= top - flat * size,
+                    "face {face}: {}",
+                    top - height(*p)
+                );
+            }
+        }
+        // `n0 x n1` goes along the edge, which is what the test of two arcs in `sat.rs` rests on.
+        for edge in faces.edges() {
+            let [n0, n1] = edge.faces.map(|f| faces.normals()[usize::from(f)]);
+            let [p, q] = edge.ends.map(|k| corners[usize::from(k)]);
+            let across = cross(n0, n1);
+            if length(across) > 1.0e-3 {
+                assert!(dot(across, sub(q, p)) > 0.0);
+            }
+        }
+    }
+
+    fn check_hull(points: &[Vec3], flat: f64) -> Faces {
+        let asset = HullAsset::build(points).expect("a hull");
+        let faces = Faces::of_hull(asset.corners(), asset.triangles());
+        let corners: Vec<V3> = asset.corners().iter().map(|p| wide(*p)).collect();
+        check(&faces, &corners, flat);
+        // The planes touch the hull from outside.
+        for (reach, normal) in reaches(&faces, asset.corners()).iter().zip(faces.normals()) {
+            assert!(corners.iter().all(|p| dot(*normal, *p) <= *reach));
+        }
+        faces
+    }
+
+    #[test]
+    fn a_box_has_six_faces_and_twelve_edges() {
+        for half in [[1.0, 1.0, 1.0], [0.1, 2.0, 30.0]] {
+            let corners: Vec<V3> = (0..8)
+                .map(|k: usize| [0, 1, 2].map(|i| if k >> i & 1 == 1 { half[i] } else { -half[i] }))
+                .collect();
+            check(&BOX_FACES, &corners, 0.0);
+        }
+        assert_eq!(BOX_FACES.normals().len(), 6);
+        assert_eq!(BOX_FACES.edges().len(), 12);
+        for (face, normal) in BOX_FACES.normals().iter().enumerate() {
+            let sign = if face % 2 == 0 { 1.0 } else { -1.0 };
+            assert_eq!(*normal, scaled_axis(face / 2, sign));
+        }
+    }
+
+    fn scaled_axis(axis: usize, by: f64) -> V3 {
+        AXES[axis].map(|x| if x == 0.0 { 0.0 } else { by })
+    }
+
+    /// Prisms and boxes, stretched, turned, moved off their origin and then rounded to `f32`: the
+    /// flat sides are flat only to rounding, and must be one face each.
+    #[test]
+    fn a_flat_side_is_one_face_after_rounding() {
+        let mut rng = Rng(601);
+        let mut cut_sides = 0;
+        for case in 0..600 {
+            let sides = 3 + case % 30;
+            let size = rng.size(0.02, 5.0);
+            let stretch = [
+                0.5 * size,
+                0.5 * size * rng.size(0.02, 1.0),
+                0.5 * size * rng.size(0.02, 1.0),
+            ];
+            let top = if case % 2 == 0 {
+                1.0
+            } else {
+                rng.range(0.3, 0.9)
+            };
+            let points = if sides == 4 && case % 4 == 0 {
+                cube()
+            } else {
+                prism(sides, top)
+            };
+            let away = if case % 3 == 0 {
+                rng.unit().map(|x| x * size)
+            } else {
+                ZERO
+            };
+            let points = rng.placed(&points, stretch, away);
+            let faces = check_hull(&points, 2.0 * FLAT_FACE);
+            assert_eq!(
+                faces.normals().len(),
+                sides + 2,
+                "case {case}: {sides} sides, {points:?}"
+            );
+            assert_eq!(faces.edges().len(), 3 * sides);
+            let triangles = HullAsset::build(&points).expect("a hull").triangles().len();
+            cut_sides += triangles - faces.normals().len();
+        }
+        assert!(cut_sides > 1_000, "nothing had to be merged");
+    }
+
+    #[test]
+    fn triangles_that_lean_against_each_other_stay_apart() {
+        let mut rng = Rng(602);
+        for case in 0..200 {
+            let count = 4 + rng.below(40);
+            let size = rng.size(0.02, 5.0);
+            let points: Vec<Vec3> = (0..count)
+                .map(|_| {
+                    let p = rng.unit();
+                    Vec3::new(
+                        (p[0] * size) as f32,
+                        (p[1] * size * 0.5) as f32,
+                        (p[2] * size * 0.25) as f32,
+                    )
+                })
+                .collect();
+            let Ok(asset) = HullAsset::build(&points) else {
+                continue;
+            };
+            let faces = check_hull(&points, 2.0 * FLAT_FACE);
+            // No four points of a ball are in one plane, but some may come near.
+            assert!(
+                faces.normals().len() + 2 >= asset.triangles().len(),
+                "case {case}"
+            );
+        }
+        // 64 corners on two nearly flat caps: the angles between faces are small, and real.
+        for bulge in [1.0e-3, 1.0e-2, 0.3] {
+            let points = rng.placed(&lens(bulge), [1.0; 3], ZERO);
+            let faces = check_hull(&points, 2.0 * FLAT_FACE);
+            assert!(faces.normals().len() > 64, "{}", faces.normals().len());
+        }
+    }
+
+    /// A point in the middle of an edge, moved by a rounding: the sliver there joins one of the two
+    /// sides, and does not make them one.
+    #[test]
+    fn a_sliver_along_an_edge_does_not_join_its_two_sides() {
+        let mut rng = Rng(603);
+        let mut slivers = 0;
+        for case in 0..400 {
+            let mut points = cube();
+            for _ in 0..1 + case % 4 {
+                // On one of the edges, and off it by less than an `f32` can show.
+                let (axis, k) = (rng.below(3), rng.below(8));
+                let mut p = points[k];
+                p[axis] = rng.range(-0.9, 0.9);
+                points.push(p);
+            }
+            let size = rng.size(0.02, 5.0);
+            let stretch = [size, size * rng.range(0.3, 1.0), size * rng.range(0.3, 1.0)];
+            let points = rng.placed(&points, stretch, ZERO);
+            let asset = HullAsset::build(&points).expect("a box");
+            slivers += asset.corners().len() - 8;
+            let faces = check_hull(&points, 2.0 * FLAT_FACE);
+            assert_eq!(faces.normals().len(), 6, "case {case}: {points:?}");
+        }
+        assert!(slivers > 100, "no point was off its edge: {slivers}");
+    }
+
+    /// Its flat sides are exact here, so each is one face, however thin the plate is. A side in two
+    /// pieces has the contact points of one of them only.
+    #[test]
+    fn a_plate_thinner_than_the_tolerance_has_its_sides_whole() {
+        for thin in [
+            4.0e-42, 1.0e-30, 1.0e-20, 1.0e-12, 1.0e-9, 1.0e-8, 1.0e-7, 1.0e-6, 1.0e-3,
+        ] {
+            for sides in [3, 4, 5, 8, 20, 32] {
+                let points: Vec<Vec3> = prism(sides, 1.0)
+                    .iter()
+                    .map(|p| Vec3::new(0.3 * p[0] as f32, (p[1] * thin) as f32, p[2] as f32))
+                    .collect();
+                let faces = check_hull(&points, 2.0 * FLAT_FACE);
+                let flat = |sign: f64| {
+                    let count = faces.normals().iter().filter(|n| n[1] * sign > 0.9);
+                    count.count()
+                };
+                assert_eq!((flat(1.0), flat(-1.0)), (1, 1), "{thin}, {sides} sides");
+            }
+        }
+    }
+
+    /// A plate that is thinner than the tolerance: its narrow sides can be bent by rounding.
+    #[test]
+    fn a_hull_thinner_than_rounding_keeps_a_closed_surface() {
+        let mut rng = Rng(604);
+        for thin in [1.0e-7, 1.0e-6, 1.0e-5, 1.0e-4] {
+            for sides in [3, 4, 5, 8, 20] {
+                for _ in 0..10 {
+                    let points: Vec<Vec3> = prism(sides, 1.0)
+                        .iter()
+                        .map(|p| Vec3::new(p[0] as f32, (p[1] * thin) as f32, p[2] as f32))
+                        .collect();
+                    let Ok(asset) = HullAsset::build(&points) else {
+                        continue;
+                    };
+                    let faces = Faces::of_hull(asset.corners(), asset.triangles());
+                    assert!(faces.is_closed(), "{thin}, {sides} sides: {faces:?}");
+                    // Turned, the corners of one side are no longer in one plane at all.
+                    let turned = rng.placed(&prism(sides, 1.0), [1.0, thin, 1.0], ZERO);
+                    if let Ok(asset) = HullAsset::build(&turned) {
+                        let faces = Faces::of_hull(asset.corners(), asset.triangles());
+                        assert!(faces.is_closed(), "{thin}, {sides} sides: {faces:?}");
+                    }
+                }
+            }
+        }
+    }
+
+    #[test]
+    fn the_smallest_and_the_largest_sizes_have_faces() {
+        for size in [1.0e-44f32, 1.0e-30, 1.0, 1.0e30, 1.0e38] {
+            let points: Vec<Vec3> = cube()
+                .iter()
+                .map(|p| Vec3::new(p[0] as f32 * size, p[1] as f32 * size, p[2] as f32 * size))
+                .collect();
+            // Whether so small a body has a mass is another question.
+            if let Ok(asset) = HullAsset::build(&points) {
+                let faces = Faces::of_hull(asset.corners(), asset.triangles());
+                assert!(faces.is_closed());
+                assert_eq!(faces.normals().len(), 6, "{size}");
+                assert!(
+                    faces
+                        .normals()
+                        .iter()
+                        .all(|n| (length(*n) - 1.0).abs() < 1.0e-12)
+                );
+            }
+        }
+    }
+
+    #[test]
+    fn the_size_of_an_asset() {
+        // `docs/spec/ARCHITECTURE.md` 4.1 names this number. Of it, 16 groups of four corners with 96 bytes
+        // each and their count, 8 bytes with what it is filled up by, are for the farthest corner.
+        assert_eq!(size_of::<HullAsset>(), 6_608 + 16 * 96 + 8);
+    }
+}
diff --git a/crates/phys_collision/src/farthest.rs b/crates/phys_collision/src/farthest.rs
new file mode 100644
index 0000000..19595f7
--- /dev/null
+++ b/crates/phys_collision/src/farthest.rs
@@ -0,0 +1,194 @@
+//! The corner of a hull that is farthest along a direction (`docs/spec/MATH.md` 6.2): the question that
+//! the searches of the narrow-phase ask most.
+//!
+//! Every corner is asked. The corners are kept a second time, in `f64` and in three lists, one for each
+//! coordinate, so that a processor can work on two or four of them at once. The loops are written in
+//! groups of [`LANES`] for that reason; the compiler makes vector instructions of them where it can, and
+//! the answer is the same where it cannot: no sum depends on how the corners are grouped.
+
+use crate::hull::MAX_HULL_CORNERS;
+use crate::vector::{V3, larger, smaller, wide};
+use phys_math::Vec3;
+
+/// How many numbers are looked at together.
+const LANES: usize = 4;
+
+/// One number of each lane is left in the end, and the least or the largest of them is that of all.
+type Lanes = [f64; LANES];
+
+const LEAST: Lanes = [f64::INFINITY; LANES];
+const LARGEST: Lanes = [f64::NEG_INFINITY; LANES];
+
+#[inline]
+fn keep_least(least: &mut Lanes, group: &Lanes) {
+    for (least, x) in least.iter_mut().zip(group) {
+        *least = smaller(*least, *x);
+    }
+}
+
+#[inline]
+fn keep_largest(largest: &mut Lanes, group: &Lanes) {
+    for (largest, x) in largest.iter_mut().zip(group) {
+        *largest = larger(*largest, *x);
+    }
+}
+
+/// Where a number is for the first time. It is there.
+#[inline]
+fn first_place(groups: &[Lanes], number: f64) -> usize {
+    for (k, group) in groups.iter().enumerate() {
+        let mut found = 0u32;
+        for (lane, x) in group.iter().enumerate() {
+            found |= u32::from(*x == number) << lane;
+        }
+        if found != 0 {
+            return k * LANES + found.trailing_zeros() as usize;
+        }
+    }
+    0
+}
+
+/// Four corners: their first coordinates, their second and their third.
+type Group = [Lanes; 3];
+
+/// The most groups of a hull.
+const GROUPS: usize = MAX_HULL_CORNERS / LANES;
+
+/// How far each of the four is along `d`.
+#[inline]
+fn along([x, y, z]: &Group, d: V3) -> Lanes {
+    let mut far = [0.0; LANES];
+    for (lane, far) in far.iter_mut().enumerate() {
+        *far = x[lane] * d[0] + y[lane] * d[1] + z[lane] * d[2];
+    }
+    far
+}
+
+/// The corners of a hull once more, for this one question.
+#[derive(Clone, Debug, PartialEq)]
+pub(crate) struct Corners {
+    /// The places behind the last corner hold the first one again, so that they never win: of equal ones
+    /// the lowest number does.
+    groups: [Group; GROUPS],
+    /// The groups with a corner in them.
+    count: u8,
+}
+
+impl Corners {
+    /// Of at least one corner and at most [`MAX_HULL_CORNERS`].
+    pub(crate) fn new(corners: &[Vec3]) -> Corners {
+        let mut all = Corners {
+            groups: [wide(corners[0]).map(|x| [x; LANES]); GROUPS],
+            count: corners.len().div_ceil(LANES) as u8,
+        };
+        for (k, corner) in corners.iter().enumerate() {
+            let group = &mut all.groups[k / LANES];
+            for (list, x) in group.iter_mut().zip(wide(*corner)) {
+                list[k % LANES] = x;
+            }
+        }
+        all
+    }
+
+    /// The number of the farthest corner; of several the lowest.
+    #[inline]
+    pub(crate) fn farthest(&self, d: V3) -> u8 {
+        let mut far = [[0.0; LANES]; GROUPS];
+        let mut largest = LARGEST;
+        for (far, group) in far.iter_mut().zip(self.groups()) {
+            *far = along(group, d);
+            keep_largest(&mut largest, far);
+        }
+        let largest = largest.into_iter().fold(f64::NEG_INFINITY, larger);
+        first_place(&far[..self.groups().len()], largest) as u8
+    }
+
+    /// The farthest corners along `d` and the other way.
+    pub(crate) fn ends(&self, d: V3) -> [u8; 2] {
+        let mut far = [[0.0; LANES]; GROUPS];
+        let (mut largest, mut least) = (LARGEST, LEAST);
+        for (far, group) in far.iter_mut().zip(self.groups()) {
+            *far = along(group, d);
+            keep_largest(&mut largest, far);
+            keep_least(&mut least, far);
+        }
+        let largest = largest.into_iter().fold(f64::NEG_INFINITY, larger);
+        let least = least.into_iter().fold(f64::INFINITY, smaller);
+        let far = &far[..self.groups().len()];
+        [largest, least].map(|x| first_place(far, x) as u8)
+    }
+
+    /// The corners that are at least as high along `d`, as bits. The bits behind the last corner say
+    /// nothing.
+    pub(crate) fn as_high_as(&self, d: V3, height: f64) -> u64 {
+        let mut bits = 0;
+        for (k, group) in self.groups().iter().enumerate() {
+            for (lane, far) in along(group, d).into_iter().enumerate() {
+                bits |= u64::from(far >= height) << (k * LANES + lane);
+            }
+        }
+        bits
+    }
+
+    /// The groups with a corner in them.
+    #[inline]
+    fn groups(&self) -> &[Group] {
+        &self.groups[..usize::from(self.count)]
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::testing::{Rng, prism};
+    use crate::vector::{AXES, ZERO, dot, negated};
+
+    /// Against one corner after the other, also where many are equally far: a prism along its axis, and
+    /// along the normals of its sides.
+    #[test]
+    fn the_farthest_corner_is_the_one_that_a_plain_loop_finds() {
+        let mut rng = Rng(931);
+        let mut ties = 0;
+        for case in 0..4_000 {
+            let corners: Vec<Vec3> = if case % 3 == 0 {
+                let sides = 3 + rng.below(30);
+                let as_it_is = |p: &V3| Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
+                prism(sides, 1.0).iter().map(as_it_is).collect()
+            } else {
+                let count = 1 + rng.below(MAX_HULL_CORNERS);
+                let points: Vec<V3> = (0..count).map(|_| rng.unit()).collect();
+                rng.placed(&points, [1.0, 0.5, 2.0], ZERO)
+            };
+            let all = Corners::new(&corners);
+            for k in 0..12 {
+                let d = match k {
+                    0..3 => AXES[k],
+                    3..6 => negated(AXES[k - 3]),
+                    6 => wide(corners[rng.below(corners.len())]),
+                    7 => ZERO,
+                    _ => rng.unit().map(|x| x * rng.size(1e-6, 1e3)),
+                };
+                let mut best = (f64::NEG_INFINITY, 0);
+                for (index, corner) in corners.iter().enumerate() {
+                    let far = dot(wide(*corner), d);
+                    if far > best.0 {
+                        best = (far, index);
+                    }
+                }
+                let as_far = |p: &&Vec3| dot(wide(**p), d) == best.0;
+                ties += usize::from(corners.iter().filter(as_far).count() > 1);
+                assert_eq!(usize::from(all.farthest(d)), best.1, "case {case}, {d:?}");
+                let ends = [d, negated(d)].map(|d| all.farthest(d));
+                assert_eq!(all.ends(d), ends, "case {case}, {d:?}");
+                // From the height of any of them on.
+                let height = dot(wide(corners[rng.below(corners.len())]), d);
+                let bits = all.as_high_as(d, height);
+                for (index, corner) in corners.iter().enumerate() {
+                    let high = dot(wide(*corner), d) >= height;
+                    assert_eq!(bits >> index & 1 == 1, high, "case {case}, {d:?}, {index}");
+                }
+            }
+        }
+        assert!(ties > 5_000, "{ties}");
+    }
+}
diff --git a/crates/phys_collision/src/hull.rs b/crates/phys_collision/src/hull.rs
index a82635a..4991f12 100644
--- a/crates/phys_collision/src/hull.rs
+++ b/crates/phys_collision/src/hull.rs
@@ -21,21 +21,28 @@
 //! Refused: a coordinate that is not finite; fewer than 4 points; points that all lie in
 //! one plane, on one line or at one place; a hull of more than 64 corners.
 //!
-//! **Phase 3 uses the asset for mass only.** Phase 7 adds the faces collision needs and
-//! may replace this builder, which changes [`HULL_BUILDER_VERSION`] and with it the content
-//! hash of every hull (`docs/phases/phase-03/PLAN.md`, risk R2).
+//! Since Phase 6 the asset also has the flat faces and the edges of the hull (`faces.rs`), for
+//! the narrow-phase, and its corners a second time in another order (`farthest.rs`). They are worked
+//! out from the corners and triangles when the asset is built: derived data, in no image and in no
+//! hash.
+//!
+//! Phase 7 may replace this builder, which changes [`HULL_BUILDER_VERSION`] and with it the
+//! content hash of every hull (`docs/phases/phase-03/PLAN.md`, risk R2).
 //!
 //! Cost: each point is tested against every face of the surface so far. That is fine for
 //! the vertices of a game's collision mesh and slow for a hundred thousand points; the
 //! builder runs when an asset is registered, never in the step.
 //!
-//! Memory: the asset has a fixed size and is not on the heap. The builder's working lists
-//! are: two numbers for each point, and the faces of the surface so far. All of it is asked
-//! for through [`crate::room`], so a system without memory gets [`HullError::NoMemory`] and
-//! not the end of the process.
+//! Memory: the asset has a fixed size (8,152 bytes) and is not on the heap. The builder's
+//! working lists are: two numbers for each point, and the faces of the surface so far. All of
+//! it is asked for through [`crate::room`], so a system without memory gets
+//! [`HullError::NoMemory`] and not the end of the process.
 
 use crate::exact::{collinear, orient3d};
+use crate::faces::{Faces, reaches};
+use crate::farthest::Corners;
 use crate::room::{NoMemory, filled, push};
+use crate::vector::{V3, larger, length, wide};
 use phys_math::Vec3;
 use phys_math::fnv::Fnv1a;
 use phys_math::mass::{self, MassError, Solid};
@@ -84,6 +91,13 @@ pub struct HullAsset {
     corner_count: u8,
     triangles: [[u8; 3]; MAX_HULL_TRIANGLES],
     triangle_count: u8,
+    /// The corners once more, as the search for the farthest one wants them.
+    searched: Corners,
+    faces: Faces,
+    /// How far the hull reaches along the normal of each face, from its own origin.
+    reaches: [f64; MAX_HULL_TRIANGLES],
+    /// The largest distance of a corner from the hull's own origin.
+    radius: f64,
     unit: Solid,
     content_hash: u64,
 }
@@ -144,11 +158,18 @@ impl HullAsset {
             ) => return Err(HullError::NoVolume),
         };
 
+        let faces = Faces::of_hull(corner_points, &triangles[..triangle_count]);
         Ok(HullAsset {
             corners,
             corner_count: corner_count as u8,
             triangles,
             triangle_count: triangle_count as u8,
+            searched: Corners::new(corner_points),
+            reaches: reaches(&faces, corner_points),
+            faces,
+            radius: corner_points
+                .iter()
+                .fold(0.0, |most, p| larger(most, length(wide(*p)))),
             unit,
             content_hash: content_hash(points),
         })
@@ -159,12 +180,43 @@ impl HullAsset {
         &self.corners[..usize::from(self.corner_count)]
     }
 
+    /// The corner that is farthest along a direction; of several the one with the lowest index.
+    #[inline]
+    pub(crate) fn farthest(&self, d: V3) -> u8 {
+        self.searched.farthest(d)
+    }
+
+    /// The same for a direction and the one against it.
+    pub(crate) fn ends(&self, d: V3) -> [u8; 2] {
+        self.searched.ends(d)
+    }
+
+    /// The corners that are at least as high along a direction, as bits: corner `k` is bit `k`.
+    pub(crate) fn corners_from(&self, d: V3, height: f64) -> u64 {
+        self.searched.as_high_as(d, height)
+    }
+
     /// The surface as triangles of corner indices, counter-clockwise seen from outside.
     /// Flat sides with more than three corners are cut into triangles.
     pub fn triangles(&self) -> &[[u8; 3]] {
         &self.triangles[..usize::from(self.triangle_count)]
     }
 
+    /// The flat faces and the edges.
+    pub(crate) fn faces(&self) -> &Faces {
+        &self.faces
+    }
+
+    /// The largest `n . x` over the hull for the normal `n` of each face.
+    pub(crate) fn reaches(&self) -> &[f64] {
+        &self.reaches[..self.faces.normals().len()]
+    }
+
+    /// The largest distance of a corner from the hull's own origin.
+    pub(crate) fn radius(&self) -> f64 {
+        self.radius
+    }
+
     /// Mass, centre and inertia of the hull at density 1 kg/m^3, in the frame of the
     /// points (`MATH.md` 4.3). [`Solid::scaled`] gives them at another density.
     pub fn unit_solid(&self) -> &Solid {
diff --git a/crates/phys_collision/src/lib.rs b/crates/phys_collision/src/lib.rs
index c39a55d..42c96fa 100644
--- a/crates/phys_collision/src/lib.rs
+++ b/crates/phys_collision/src/lib.rs
@@ -10,12 +10,15 @@
 //! a motion ([`Frame`], [`Motion`]); [`BoxTrees`], the dynamic trees of boxes that find
 //! what is near what; and the tests of one shape against a ray, a ball and a box
 //! ([`Beam`], [`Geometry::ray_hit`], [`Geometry::meets_ball`], [`Geometry::meets_box`]).
-//! **Nothing here collides yet**: contacts are Phases 6 and 7.
 //!
 //! Since Phase 5 (`docs/phases/phase-05/PLAN.md` section 7): what takes memory here asks for
 //! it and can be refused ([`NoMemory`], [`HullError::NoMemory`]): the room of the trees and
 //! the working lists of the hull builder. A system without memory gets an answer.
 //!
+//! Since Phase 6 (`docs/phases/phase-06/PLAN.md`): the narrow-phase for every pair of these
+//! shapes ([`distance`], [`penetration`], [`contact`], [`cast`]). It says where two shapes touch.
+//! **Nothing pushes them apart yet**: no step uses a contact before the solver of Phase 8.
+//!
 //! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
 //! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.
 
@@ -23,16 +26,28 @@
 
 mod bounds;
 pub mod exact;
+mod faces;
+mod farthest;
 mod hull;
+mod narrow;
 mod query;
 mod room;
 mod shape;
+#[cfg(test)]
+mod testing;
 mod tree;
+mod twofold;
+mod vector;
 
 pub use bounds::{AABB_MARGIN, Frame, Motion, SPECULATIVE_MARGIN, chord};
 pub use hull::{
     HULL_BUILDER_VERSION, HullAsset, HullError, MAX_HULL_CORNERS, MAX_HULL_TRIANGLES, content_hash,
 };
+pub use narrow::{
+    CAST_LEFT, Cast, CastStatus, Contact, ContactPoint, Distance, DistanceStatus, GJK_MAX_ITER,
+    LimitHits, MAX_CONTACT_POINTS, PairError, Penetration, Posed, TOI_MAX_ITER, cast, contact,
+    distance, penetration,
+};
 pub use query::{Beam, Crossing, NoAsset};
 pub use room::NoMemory;
 pub use shape::{Geometry, NO_ASSET_SLOT, ShapeRecord};
diff --git a/crates/phys_collision/src/narrow.rs b/crates/phys_collision/src/narrow.rs
new file mode 100644
index 0000000..bc62347
--- /dev/null
+++ b/crates/phys_collision/src/narrow.rs
@@ -0,0 +1,366 @@
+//! The narrow-phase for convex shapes (`docs/spec/MATH.md` 6; `docs/phases/phase-06/PLAN.md`):
+//! the distance of two shapes, how deep they overlap, the contact points between them, and
+//! where a moving shape first touches another.
+//!
+//! - `pair.rs`: two shapes in the frame of the first, and what is refused;
+//! - `closest.rs`: the closest points; `again.rs`: the same with twice the digits, for the pairs that need
+//!   them;
+//! - `axes.rs` and `expand.rs`: the least depth, by the separating axes and by the expanding
+//!   polytope;
+//! - `cores.rs`: which of these answers for which pair;
+//! - `round.rs`: the contact points of a sphere or a capsule with any shape;
+//! - `solid.rs`: those of two boxes or hulls. `clip.rs` finds the polygon that two faces share, and
+//!   `reduce.rs` takes four of its corners;
+//! - `features.rs` finds the faces and edges that a normal belongs to, `manifold.rs` holds the points;
+//! - `cast.rs`: the first touch of a moving shape.
+//!
+//! Every function here is a pure function of its arguments. What it gives does not depend on an
+//! earlier call, so there is nothing to save, to hash or to restore. The counts of
+//! [`LimitHits`] are the caller's.
+//!
+//! **Far from the origin.** Both frames are in `f64`, and the arithmetic is done in the frame of
+//! the first shape (`MATH.md` 6.10). Points are given in the frame of the shape they lie on, so
+//! they are small numbers wherever the pair is.
+//!
+//! **What is refused** (`MATH.md` 6.11). Every function looks at its numbers before anything
+//! else. [`PairError::BadInput`] is the answer, and [`LimitHits::bad_input`] goes up by one, if
+//! - a number of a frame, a size, a motion or a margin is NaN or infinite (the frame of a
+//!   rotation of length zero is NaN),
+//! - a size is not one of a shape (`Geometry::sizes_are_valid`), or a margin is below zero,
+//! - the two shapes and the motion reach over more than an `f32` can hold.
+//!
+//! Such a pair is never "apart", never a contact, and never a panic.
+
+mod again;
+mod axes;
+mod cast;
+mod clip;
+mod closest;
+mod cores;
+mod expand;
+mod features;
+mod manifold;
+#[cfg(test)]
+mod oracle;
+mod pair;
+mod reduce;
+mod round;
+mod solid;
+#[cfg(test)]
+mod tests;
+
+use crate::bounds::Frame;
+use crate::hull::HullAsset;
+use crate::shape::Geometry;
+use crate::vector::{ZERO, along, larger, length, narrow, scaled, wide};
+use axes::Axis;
+use cast::{first_touch, rounded_down};
+use closest::{Ended, closest};
+use cores::{Cores, cores};
+use manifold::Manifold;
+use pair::{Checked, Pair, TOUCH, refused};
+use phys_math::Vec3;
+use round::round_contact;
+use solid::solid_contact;
+
+/// The most points a contact has (`MATH.md` 6.6).
+pub const MAX_CONTACT_POINTS: usize = 4;
+
+/// The most rounds of the distance search (`MATH.md` 1 and 6.3).
+pub const GJK_MAX_ITER: u32 = 32;
+
+/// The most rounds of a shape cast; each has at most two distance searches in it (`MATH.md` 1,
+/// 10.3 and 14).
+pub const TOI_MAX_ITER: u32 = 20;
+
+/// The largest part of the motion that a cast may still have before it when it reports a hit
+/// (`MATH.md` 14): 1 mm of a cast of 100 m. A hit is never late.
+pub const CAST_LEFT: f64 = 1.0e-5;
+
+/// Two shapes are proven to be farther apart than the margin if a direction says so with this share of
+/// their size to spare. Rounding does less than a tenth of it to any direction, so no pair that has a
+/// contact is ever taken for one that has none.
+const SURE: f64 = 1.0e-8;
+
+/// A shape and where it is.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct Posed {
+    pub geometry: Geometry,
+    pub frame: Frame,
+}
+
+/// Why a function here has no answer for a pair.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum PairError {
+    /// A number that no pair of shapes has: see the head of this file. Counted in
+    /// [`LimitHits::bad_input`]. It is looked for first, so a pair with both faults gives this.
+    BadInput,
+    /// One of the shapes is a hull, and the table has no asset in its slot.
+    NoAsset,
+}
+
+/// What did not go the plain way. Every function here adds to it and never clears it. A result
+/// that a search gave which stopped at its limit says so itself, too.
+#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
+pub struct LimitHits {
+    /// Distance searches that stopped at [`GJK_MAX_ITER`], also those inside a contact or a cast.
+    pub distance: u64,
+    /// Casts that stopped at [`TOI_MAX_ITER`].
+    pub cast: u64,
+    /// Pairs whose depth and direction came from the separating axes, because the expanding
+    /// polytope reached its limit or failed its own check (`MATH.md` 6.8). The answer is as
+    /// good; it took longer.
+    pub fallback: u64,
+    /// Calls that were refused with [`PairError::BadInput`].
+    pub bad_input: u64,
+}
+
+/// How a distance search ended (`MATH.md` 6.3).
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum DistanceStatus {
+    /// The shapes are apart: the distance is above zero and the two points are the closest.
+    Separated,
+    /// The shapes touch or overlap. The distance is 0. The points say nothing.
+    Overlapping,
+    /// The search stopped at its limit. The points are points of the two shapes, so the distance
+    /// is not less than the true one, but it may be more (`MATH.md` 6.9).
+    IterationLimit,
+}
+
+/// The distance of two shapes and their closest points.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct Distance {
+    pub status: DistanceStatus,
+    pub distance: f32,
+    /// The closest point of the first shape, in its own frame.
+    pub on_a: Vec3,
+    /// The closest point of the second shape, in its own frame.
+    pub on_b: Vec3,
+    /// Rounds used, at most [`GJK_MAX_ITER`]. 0 for a closed form.
+    pub iterations: u32,
+}
+
+/// The shortest straight move that ends an overlap.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct Penetration {
+    /// The length of that move; 0 if the shapes only touch.
+    pub depth: f32,
+    /// Its direction: moving the second shape by `depth` along it ends the overlap. Unit length,
+    /// world axes, from the first shape to the second.
+    pub normal: Vec3,
+    /// A distance search inside stopped at its limit; the true depth may be larger.
+    pub limit_hit: bool,
+}
+
+/// One point of a contact.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct ContactPoint {
+    /// On the surface of the first shape, in its own frame.
+    pub on_a: Vec3,
+    /// On the surface of the second shape, in its own frame. In the world it is `on_a` moved by
+    /// `separation` along the normal.
+    pub on_b: Vec3,
+    /// The gap at this point along the normal; negative where the shapes overlap.
+    pub separation: f32,
+    /// What made the point (`MATH.md` 6.7): equal numbers in two calls with the same two shapes in
+    /// the same order mean the same features. With the shapes in the other order the numbers may
+    /// be others, but two that are equal in the one order are equal in the other. It does not
+    /// depend on the order of the points.
+    pub feature: u32,
+}
+
+/// The points where two shapes touch or are about to.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct Contact {
+    /// Unit length, world axes, from the first shape to the second; zero if there is no point.
+    pub normal: Vec3,
+    /// The first `count` are the contact's; the others say nothing.
+    pub points: [ContactPoint; MAX_CONTACT_POINTS],
+    pub count: u32,
+    /// A distance search inside stopped at its limit. The points are then made from its last
+    /// result; a contact is never left out for this reason without this mark.
+    pub limit_hit: bool,
+}
+
+/// How a cast ended.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum CastStatus {
+    Hit,
+    Miss,
+    /// The search stopped at its limit. Up to `fraction` the shapes do not touch; what comes
+    /// after it is not known.
+    IterationLimit,
+}
+
+/// Where a moving shape first touches another.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct Cast {
+    pub status: CastStatus,
+    /// The part of the motion before the first touch, from 0 to 1. For a hit the first touch is
+    /// not before it, and at most [`CAST_LEFT`] after it. 0 if the shapes overlap at the start,
+    /// 1 for a miss.
+    pub fraction: f32,
+    /// At the first touch: unit length, world axes, from the moving shape to the other one. For a cast
+    /// that stopped at its limit, the direction between the two where it stopped; zero for a miss.
+    pub normal: Vec3,
+    /// Rounds used, at most [`TOI_MAX_ITER`].
+    pub iterations: u32,
+}
+
+/// The distance of two shapes (`MATH.md` 6.3), for closest-point queries and for the sweep.
+pub fn distance(
+    a: &Posed,
+    b: &Posed,
+    hulls: &[HullAsset],
+    hits: &mut LimitHits,
+) -> Result<Distance, PairError> {
+    let pair = Pair::new(a, b, 0.0, hulls, hits)?;
+    let found = closest(&pair, hits);
+    let gap = found.distance - pair.a.radius - pair.b.radius;
+    // A gap that is too small for an `f32` is none, too. A search that stopped at its limit says
+    // "overlapping" if the radii reach over what it found: the true distance is no larger.
+    let none = gap <= TOUCH * pair.size || gap as f32 <= 0.0;
+    let status = match found.ended {
+        Ended::Touching => DistanceStatus::Overlapping,
+        _ if none => DistanceStatus::Overlapping,
+        Ended::Apart | Ended::Beyond => DistanceStatus::Separated,
+        Ended::AtTheLimit => DistanceStatus::IterationLimit,
+    };
+    if status == DistanceStatus::Overlapping {
+        return Ok(Distance {
+            status,
+            distance: 0.0,
+            on_a: narrow(found.on_a),
+            on_b: narrow(found.on_b),
+            iterations: found.rounds,
+        });
+    }
+    // From the cores out to the surfaces, along the line between the two points.
+    let to_a = scaled(found.from_b, 1.0 / found.distance);
+    Ok(Distance {
+        status,
+        distance: gap as f32,
+        on_a: narrow(along(found.on_a, to_a, -pair.a.radius)),
+        on_b: narrow(along(
+            found.on_b,
+            pair.between.turn_back(to_a),
+            pair.b.radius,
+        )),
+        iterations: found.rounds,
+    })
+}
+
+/// The least depth of two shapes that touch or overlap, over every direction (`MATH.md` 6.4 and
+/// 6.8, without the preference for faces). `None` if they are apart.
+pub fn penetration(
+    a: &Posed,
+    b: &Posed,
+    hulls: &[HullAsset],
+    hits: &mut LimitHits,
+) -> Result<Option<Penetration>, PairError> {
+    let pair = Pair::new(a, b, 0.0, hulls, hits)?;
+    let before = hits.distance;
+    let radii = pair.a.radius + pair.b.radius;
+    let (depth, normal) = match cores(&pair, hits) {
+        Cores::Apart(found) => (
+            radii - found.distance,
+            scaled(found.from_b, -1.0 / found.distance),
+        ),
+        Cores::Meet(axes) => {
+            let Axis { normal, depth } = axes.least();
+            (radii + larger(depth, 0.0), normal)
+        }
+    };
+    if depth < -TOUCH * pair.size {
+        return Ok(None);
+    }
+    Ok(Some(Penetration {
+        depth: larger(depth, 0.0) as f32,
+        normal: narrow(a.frame.turn(normal)),
+        limit_hit: hits.distance > before,
+    }))
+}
+
+/// The contact points of two shapes that are closer than `margin` metres (`MATH.md` 6.1 to 6.9
+/// and 10.1); none if they are farther apart.
+pub fn contact(
+    a: &Posed,
+    b: &Posed,
+    margin: f64,
+    hulls: &[HullAsset],
+    hits: &mut LimitHits,
+) -> Result<Contact, PairError> {
+    if !(margin.is_finite() && margin >= 0.0) {
+        return Err(refused(hits));
+    }
+    let checked = Checked::new(a, b, 0.0, hulls, hits)?;
+    let before = hits.distance;
+    // Most pairs that the broad-phase finds are farther apart than the margin. One direction that proves
+    // it is enough, and the line between the two origins with a ball around each shape is the first.
+    let beyond = margin + SURE * checked.size;
+    let found = if checked.between_the_balls() > beyond {
+        Manifold::new(ZERO)
+    } else {
+        let pair = checked.pair();
+        manifold(&pair, margin, beyond + pair.a.radius + pair.b.radius, hits)
+    };
+    let mut points = [ContactPoint {
+        on_a: Vec3::ZERO,
+        on_b: Vec3::ZERO,
+        separation: 0.0,
+        feature: 0,
+    }; MAX_CONTACT_POINTS];
+    for (point, spot) in points.iter_mut().zip(found.spots()) {
+        *point = ContactPoint {
+            on_a: narrow(spot.on_a),
+            on_b: narrow(spot.on_b),
+            separation: spot.gap as f32,
+            feature: spot.id,
+        };
+    }
+    Ok(Contact {
+        // How far a pair without points was looked at must not show.
+        normal: if found.spots().is_empty() {
+            Vec3::ZERO
+        } else {
+            narrow(a.frame.turn(found.normal))
+        },
+        points,
+        count: found.spots().len() as u32,
+        limit_hit: hits.distance > before,
+    })
+}
+
+/// The contact in the frame of A. The search may leave when the cores are proven to be farther apart than
+/// `enough`, which is more than the margin and the radii together; with `f64::INFINITY` it never does.
+fn manifold(pair: &Pair, margin: f64, enough: f64, hits: &mut LimitHits) -> Manifold {
+    match (pair.a.core.faces(), pair.b.core.faces()) {
+        (Some(of_a), Some(of_b)) => solid_contact(pair, [of_a, of_b], margin, enough, hits),
+        _ => round_contact(pair, margin, enough, hits),
+    }
+}
+
+/// Moves `a` by `motion` (metres, world axes) without turning it, and says where it first touches
+/// `b` (`MATH.md` 14). A motion of length zero is allowed: a hit at 0 if the shapes touch or
+/// overlap, else a miss.
+pub fn cast(
+    a: &Posed,
+    motion: Vec3,
+    b: &Posed,
+    hulls: &[HullAsset],
+    hits: &mut LimitHits,
+) -> Result<Cast, PairError> {
+    let way = wide(motion);
+    let pair = Pair::new(a, b, length(way), hulls, hits)?;
+    let found = first_touch(&pair, a.frame.turn_back(way), hits);
+    Ok(Cast {
+        status: found.status,
+        fraction: rounded_down(found.part),
+        normal: if found.status == CastStatus::Miss {
+            Vec3::ZERO
+        } else {
+            narrow(a.frame.turn(found.normal))
+        },
+        iterations: found.rounds,
+    })
+}
diff --git a/crates/phys_collision/src/narrow/again.rs b/crates/phys_collision/src/narrow/again.rs
new file mode 100644
index 0000000..31b6f2f
--- /dev/null
+++ b/crates/phys_collision/src/narrow/again.rs
@@ -0,0 +1,283 @@
+//! The search for the closest points of two cores once more, with twice the digits
+//! (`docs/spec/MATH.md` 6.3).
+//!
+//! `closest.rs` asks for it where its own search cannot go on and has no proof. In exact arithmetic that
+//! never happens: a round that does not end with the proof has found a corner that is not in the simplex,
+//! and the simplex with it is nearer to the origin. So where it happens, `f64` has too few digits for the
+//! pair: the gap is small against the shapes, or one of them is a needle or a plate.
+//!
+//! It is the same search from the start, and everything in it has all the digits: the corners of
+//! `A - B`, which of them is the farthest (all are asked), every sign, and the nearest point. The way the
+//! shapes lie to each other is taken as exact, so it is the answer for the same pair.
+//!
+//! **How it ends:** with the proof, or because the cores touch, or at [`GJK_MAX_ITER`] rounds, and then it
+//! says so. There is no other way out of it.
+
+use super::GJK_MAX_ITER;
+use super::closest::{Closest, Ended, GJK_REL_EPS};
+use super::pair::{Core, Pair, TOUCH};
+use crate::twofold::{Twofold, W3, along, cross, dot, dot_plain, product, sub, sum};
+use crate::vector::{AXES, dot as plain_dot};
+
+/// A triangle whose height is this short is a line: the square of the height, as a share of that of the
+/// longest side. The numbers are good to some 1e-32 of that side.
+const LINE: f64 = 1.0e-56;
+
+/// A corner of `A - B`: a corner of each core, and the way from the one of B to the one of A.
+#[derive(Clone, Copy, Debug)]
+struct Corner {
+    w: W3,
+    a: u8,
+    b: u8,
+}
+
+impl Corner {
+    fn new(pair: &Pair, a: u8, b: u8) -> Corner {
+        let (p, q) = (pair.a.core.corner(a), pair.b.core.corner(b));
+        let (rows, shift) = (&pair.between.rows, &pair.between.shift);
+        let w = [0, 1, 2].map(|i| {
+            let [x, y, z] = [0, 1, 2].map(|k| product(rows[i][k], q[k]));
+            sum(p[i], -shift[i]) - (x + y + z)
+        });
+        Corner { w, a, b }
+    }
+
+    /// The one that is least far along `v`.
+    fn least(pair: &Pair, v: &W3) -> Corner {
+        let rows = &pair.between.rows;
+        // Of B it is the one that is farthest, and `v` is turned into its axes.
+        let against = [0, 1, 2].map(|k| -dot_plain(v, [rows[0][k], rows[1][k], rows[2][k]]));
+        Corner::new(
+            pair,
+            least_far(&pair.a.core, v),
+            least_far(&pair.b.core, &against),
+        )
+    }
+}
+
+/// The corner of a core that is least far along `v`; of several the one with the lowest index
+/// (`MATH.md` 6.2).
+fn least_far(core: &Core, v: &W3) -> u8 {
+    let mut least = 0;
+    let mut far = dot_plain(v, core.corner(0));
+    for k in 1..core.corner_count() {
+        let next = dot_plain(v, core.corner(k));
+        if next < far {
+            (least, far) = (k, next);
+        }
+    }
+    least
+}
+
+/// Some corners of a simplex by their places in it, how much of each makes the point nearest to the
+/// origin, and that point.
+#[derive(Clone, Copy, Debug)]
+struct Part {
+    places: [usize; 3],
+    shares: [Twofold; 3],
+    count: usize,
+    nearest: W3,
+}
+
+impl Part {
+    fn corner(place: usize, w: &W3) -> Part {
+        Part {
+            places: [place, 0, 0],
+            shares: [Twofold::ONE, Twofold::ZERO, Twofold::ZERO],
+            count: 1,
+            nearest: *w,
+        }
+    }
+}
+
+/// The nearer one; of two that are as near, the first.
+fn nearer(best: Option<Part>, other: Part) -> Option<Part> {
+    let square = |part: &Part| dot(&part.nearest, &part.nearest);
+    best.filter(|best| square(best) <= square(&other))
+        .or(Some(other))
+}
+
+/// The part of the segment from `p` to `q` that is nearest to the origin.
+fn on_segment([i, j]: [usize; 2], [p, q]: [&W3; 2]) -> Part {
+    let edge = sub(q, p);
+    let square = dot(&edge, &edge);
+    let foot = |x: &W3| -dot(x, &edge) / square;
+    // For two corners at one place there is no foot.
+    let t = if square.is_above_zero() {
+        foot(p)
+    } else {
+        Twofold::ZERO
+    };
+    if !t.is_above_zero() {
+        return Part::corner(i, p);
+    }
+    if t >= Twofold::ONE {
+        return Part::corner(j, q);
+    }
+    // Made square to the edge once more, as in `closest.rs`.
+    let point = along(p, &edge, t);
+    Part {
+        places: [i, j, 0],
+        shares: [Twofold::ONE - t, t, Twofold::ZERO],
+        count: 2,
+        nearest: along(&point, &edge, foot(&point)),
+    }
+}
+
+/// The part of the triangle that is nearest to the origin.
+///
+/// Not from areas, as in `closest.rs`: those of a needle are small differences of large numbers. The
+/// longest side and the height on it are square to each other in any triangle, and the foot of the origin
+/// is found along each of them alone. **Everything is made square twice.** The first time leaves what
+/// rounding did to the corners, which is much beside a small gap. The second time leaves as small a share
+/// of what is left, so the point is as exact as the one on a segment. (Gram and Schmidt, with the second
+/// round that is known to be enough.)
+fn on_triangle(places: [usize; 3], w: [&W3; 3]) -> Part {
+    let side = |k: usize| sub(w[(k + 2) % 3], w[(k + 1) % 3]);
+    // The corner across from the longest side.
+    let (mut top, mut edge) = (0, side(0));
+    let mut square = dot(&edge, &edge);
+    for k in 1..3 {
+        let other = side(k);
+        let long = dot(&other, &other);
+        if long > square {
+            (top, edge, square) = (k, other, long);
+        }
+    }
+    let (i, j) = ((top + 1) % 3, (top + 2) % 3);
+    let along_edge = |x: &W3| dot(x, &edge) / square;
+    let slope = sub(w[top], w[i]);
+    let mut shares = [Twofold::ZERO; 3];
+    if square.is_above_zero() {
+        let first = along_edge(&slope);
+        let height = along(&slope, &edge, -first);
+        let second = along_edge(&height);
+        let height = along(&height, &edge, -second);
+        let high = dot(&height, &height);
+        if high > square.times(LINE) {
+            let along_height = |x: &W3| dot(x, &height) / high;
+            let foot = |x: &W3| {
+                let (s, t) = (-along_edge(x), -along_height(x));
+                (s, t, along(&along(x, &edge, s), &height, t))
+            };
+            let (s1, t1, point) = foot(w[i]);
+            let (s2, t2, nearest) = foot(&point);
+            // The height is the slope less `first + second` edges.
+            shares[top] = t1 + t2;
+            shares[j] = (s1 + s2) - shares[top] * (first + second);
+            shares[i] = (Twofold::ONE - shares[j]) - shares[top];
+            if shares.iter().all(|share| share.is_above_zero()) {
+                return Part {
+                    places,
+                    shares,
+                    count: 3,
+                    nearest,
+                };
+            }
+        }
+    }
+    // Beyond a side whose opposite corner has no share. In a line no corner has one.
+    let mut best = None;
+    for (k, share) in shares.iter().enumerate() {
+        if !share.is_above_zero() {
+            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
+            best = nearer(best, on_segment([places[i], places[j]], [w[i], w[j]]));
+        }
+    }
+    best.unwrap_or(Part::corner(places[0], w[0]))
+}
+
+/// The part of the tetrahedron that is nearest to the origin, or `None` if the origin is inside. The
+/// signs are those of `closest.rs`.
+fn on_tetrahedron(w: [&W3; 4]) -> Option<Part> {
+    let [e, f, g] = [1, 2, 3].map(|k| sub(w[k], w[0]));
+    let whole = dot(&e, &cross(&f, &g));
+    let mut best = None;
+    // Each face with its corners so that the fourth corner is on the side that `whole` says.
+    for places in [[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]] {
+        let corners = places.map(|k| w[k]);
+        let [p, q, r] = corners;
+        let below = dot(&cross(&sub(q, p), &sub(r, p)), p);
+        let outside = if whole.is_above_zero() {
+            below.is_above_zero()
+        } else if (-whole).is_above_zero() {
+            (-below).is_above_zero()
+        } else {
+            true
+        };
+        if outside {
+            best = nearer(best, on_triangle(places, corners));
+        }
+    }
+    best
+}
+
+/// The closest points of two cores for which the search in `f64` has no answer. A search that stops at
+/// its limit is not counted here.
+#[cold]
+#[inline(never)]
+pub(super) fn search_again(pair: &Pair) -> Closest {
+    search_to(pair, TOUCH * pair.size)
+}
+
+/// Cores that are not farther apart than `touch` touch.
+fn search_to(pair: &Pair, touch: f64) -> Closest {
+    let shift = pair.between.shift;
+    let first = if plain_dot(shift, shift) > 0.0 {
+        shift
+    } else {
+        AXES[0]
+    };
+    // As in `closest.rs`: the farthest along the line between the two origins.
+    let mut corners = [Corner::least(pair, &first.map(|x| Twofold::from(-x))); 4];
+    let mut part = Part::corner(0, &corners[0].w);
+    let mut rounds = 1;
+    let ended = loop {
+        let v = part.nearest;
+        let square = dot(&v, &v);
+        if square.rounded() <= touch * touch {
+            break Ended::Touching;
+        }
+        if rounds == GJK_MAX_ITER {
+            break Ended::AtTheLimit;
+        }
+        rounds += 1;
+        let corner = Corner::least(pair, &v);
+        if square - dot(&v, &corner.w) <= square.times(GJK_REL_EPS) {
+            break Ended::Apart;
+        }
+        corners[part.count] = corner;
+        let [p, q, r, s] = &corners;
+        let next = match part.count {
+            1 => Some(on_segment([0, 1], [&p.w, &q.w])),
+            2 => Some(on_triangle([0, 1, 2], [&p.w, &q.w, &r.w])),
+            _ => on_tetrahedron([&p.w, &q.w, &r.w, &s.w]),
+        };
+        let Some(next) = next else {
+            break Ended::Touching;
+        };
+        // The corners that make the point go to the first places.
+        let left = next.places.map(|place| corners[place]);
+        corners[..3].copy_from_slice(&left);
+        part = next;
+    };
+    let (mut on_a, mut on_b) = ([Twofold::ZERO; 3], [Twofold::ZERO; 3]);
+    for (corner, share) in corners.iter().zip(part.shares).take(part.count) {
+        let (p, q) = (pair.a.core.corner(corner.a), pair.b.core.corner(corner.b));
+        for k in 0..3 {
+            on_a[k] = on_a[k] + share.times(p[k]);
+            on_b[k] = on_b[k] + share.times(q[k]);
+        }
+    }
+    let [from_b, on_a, on_b] = [part.nearest, on_a, on_b].map(|v| v.map(Twofold::rounded));
+    Closest {
+        corners: corners.map(|c| [c.a, c.b]),
+        corner_count: part.count as u8,
+        ..Closest::new(ended, from_b, on_a, on_b, rounds)
+    }
+}
+
+#[cfg(test)]
+mod named;
+#[cfg(test)]
+mod tests;
diff --git a/crates/phys_collision/src/narrow/again/named.rs b/crates/phys_collision/src/narrow/again/named.rs
new file mode 100644
index 0000000..c7a6115
--- /dev/null
+++ b/crates/phys_collision/src/narrow/again/named.rs
@@ -0,0 +1,729 @@
+//! The pairs and the casts of finding M1 that `docs/phases/phase-06/P06-gate-REVIEW.md` names by a command
+//! of its oracle, as numbers. There the search in `f64` ended without its proof and said "apart".
+
+use super::tests::{Tally, judge_cast, judge_pair};
+use crate::bounds::Frame;
+use crate::hull::HullAsset;
+use crate::narrow::pair::Pair;
+use crate::narrow::{LimitHits, Posed};
+use crate::shape::Geometry;
+use crate::testing::cube;
+use crate::vector::{length, wide};
+use phys_math::{Quat, Vec3};
+
+type Three = [f32; 3];
+
+#[derive(Clone, Copy)]
+enum Form {
+    /// By its half sides.
+    Cuboid(Three),
+    /// The same as a hull, with the corners in the order of a box.
+    CuboidHull(Three),
+    Hull(&'static [Three]),
+}
+
+/// A shape with its position and its rotation (x, y, z, w).
+type Placed = (Form, Three, [f32; 4]);
+
+use Form::{Cuboid, CuboidHull, Hull};
+
+/// The command and the two shapes.
+const CONTACTS: [(&str, Placed, Placed); 6] = [
+    (
+        "one 0xd1ce5eed 15 3429",
+        (
+            Hull(&BALL_94),
+            [-1.9389967, -2.4441547, 5.425512],
+            [0.586157, 0.1850261, -0.4475589, -0.64952004],
+        ),
+        (
+            Hull(&TETRAHEDRON_26),
+            [8.243342, -7.2499523, -0.799805],
+            [0.17579535, 0.9089312, 0.37805447, -0.003857875],
+        ),
+    ),
+    (
+        "one 0xd1ce5eed 13 44279",
+        (
+            Hull(&BALL_93),
+            [0.37679523, 1.5428046, 5.031508],
+            [0.23948984, 0.67981136, -0.58133006, 0.37756655],
+        ),
+        (
+            Cuboid([17.352377, 22.696882, 37.687534]),
+            [33.139214, -27.803299, 22.411161],
+            [0.05377907, -0.68811727, -0.69927245, 0.18606572],
+        ),
+    ),
+    (
+        "one 0xd1ce5eed 13 52493",
+        (
+            Hull(&PRISM_187),
+            [52.711567, 6.8483844, 55.470863],
+            [-0.8147442, -0.11679786, -0.022034308, 0.5675074],
+        ),
+        (
+            Cuboid([17.799273, 10.6456175, 14.928264]),
+            [70.636154, 11.65058, 37.90059],
+            [-0.6958276, -0.3998457, -0.1927553, -0.5646174],
+        ),
+    ),
+    (
+        "one 0xd1ce5eed 13 39069",
+        (
+            Hull(&BALL_94),
+            [-3.4546235, 4.356157, -4.079124],
+            [0.023651533, 0.034890722, 0.56364447, -0.82494134],
+        ),
+        (
+            Cuboid([12.536328, 18.769655, 26.37633]),
+            [-3.9987082, 12.165149, 29.742786],
+            [-0.25436097, 0.03203354, 0.456885, -0.8517807],
+        ),
+    ),
+    (
+        "one 0x6a7e0006 13 49078",
+        (
+            Hull(&BALL_96),
+            [1.9137439, 7.8810296, -0.23712164],
+            [0.70460963, 0.47849372, -0.5152828, 0.09514552],
+        ),
+        (
+            Cuboid([6.879916, 9.86759, 12.677847]),
+            [11.944678, 18.17831, -10.178134],
+            [0.12798522, 0.6403761, 0.58874106, 0.47636357],
+        ),
+    ),
+    (
+        "one 0x6a7e0006 15 32351",
+        (
+            Hull(&BALL_97),
+            [240.36072, 349.04022, 125.25534],
+            [-0.51233304, 0.29318145, 0.6436455, 0.48711383],
+        ),
+        (
+            CuboidHull([31.801954, 31.801954, 31.801954]),
+            [264.44882, 370.71713, 80.711266],
+            [0.43942225, -0.75837326, 0.42228732, -0.2311958],
+        ),
+    ),
+];
+
+/// The command, the shape that moves, the other one, and the motion.
+const CASTS: [(&str, Placed, Placed, Three); 12] = [
+    // Nine with a normal that did not part the shapes at the touch.
+    (
+        "onecast 0xca570006 15 5482",
+        (
+            CuboidHull([0.0018764395, 0.3445813, 0.0018764395]),
+            [-2.9237602, -1.2011479, 1.6960697],
+            [-0.40647608, 0.7439409, 0.44198048, -0.29322755],
+        ),
+        (
+            CuboidHull([0.016729165, 3.3103411, 0.016729165]),
+            [-0.0135820955, -0.004629218, -0.0054307203],
+            [-0.25572044, 0.3675329, 0.7944699, 0.41029775],
+        ),
+        [0.04368368, -0.011799679, -0.3764099],
+    ),
+    (
+        "onecast 0x7e57ca57 7 1066",
+        (
+            Cuboid([0.0010049405, 0.0010049405, 0.89962626]),
+            [-1.4931865, -1.1841125, -3.79109],
+            [-0.43291035, -0.13924122, -0.40604898, 0.79266936],
+        ),
+        (
+            CuboidHull([0.008958461, 5.2046194, 0.008958461]),
+            [0.6895417, 2.7464194, 0.32465458],
+            [-0.31439596, -0.86538786, -0.31089222, -0.23580734],
+        ),
+        [-0.051667053, 0.49062902, 0.3964614],
+    ),
+    (
+        "onecast 0x7e57ca57 13 3970",
+        (
+            CuboidHull([0.00026651804, 0.13939889, 0.00026651804]),
+            [0.015989844, -5.0473485, 6.475407],
+            [0.24348716, -0.23084764, -0.27091378, -0.9022356],
+        ),
+        (
+            Cuboid([0.044919793, 6.948906, 0.044919793]),
+            [-0.81024694, -1.3955382, 0.32593077],
+            [0.6353689, -0.7163258, -0.20610738, 0.20175083],
+        ),
+        [-7.1496887, 4.6975827, -2.4677944],
+    ),
+    (
+        "onecast 0xca570006 5 19458",
+        (
+            Cuboid([7.941811e-5, 0.055890314, 7.941811e-5]),
+            [7.3608913, 2.2732015, -6.9418774],
+            [0.79628724, -0.30190262, 0.35107273, -0.3892677],
+        ),
+        (
+            Cuboid([7.753414, 0.0724453, 4.446657]),
+            [3.1428685, -3.1405947, -1.2920812],
+            [-0.44348773, -0.38833824, -0.71676344, 0.37250796],
+        ),
+        [-0.0713281, -0.0017483777, -0.14621261],
+    ),
+    (
+        "onecast 0xca570006 5 2625",
+        (
+            Cuboid([0.0001, 5.1980645e-5, 8.085386e-5]),
+            [-6.4259396, -9.840222, 5.397905],
+            [-0.8679226, -0.48436263, -0.05010645, 0.09794132],
+        ),
+        (
+            Cuboid([1.3924457, 3.773482, 4.9696474]),
+            [4.889115, 6.744149, -1.2855716],
+            [-0.098072074, 0.41992658, 0.9000911, 0.062285557],
+        ),
+        [61.22578, 64.653824, -45.511395],
+    ),
+    (
+        "onecast 0xca570006 13 10241",
+        (
+            CuboidHull([0.0001, 0.0001, 0.0001]),
+            [-17.118858, -16.698385, -6.84293],
+            [0.008304338, -0.17337428, 0.37711644, -0.90975577],
+        ),
+        (
+            Cuboid([4.1094317, 1.7895619, 3.6652856]),
+            [0.011573148, -0.0075850356, 0.013206884],
+            [0.9634737, -0.0869239, 0.047723316, 0.24876723],
+        ),
+        [66.57463, 71.798355, 20.317848],
+    ),
+    (
+        "onecast 0x7e57ca57 5 1905",
+        (
+            Cuboid([0.0001, 3.4188342e-5, 5.6419027e-5]),
+            [82.277176, 21.941902, -16.937645],
+            [-0.56581515, 0.5141284, 0.48734328, 0.42192623],
+        ),
+        (
+            Cuboid([1.0687302, 3.2242115, 2.7644548]),
+            [0.36484206, -3.270571, 1.0757842],
+            [0.6884924, 0.48217767, 0.033695407, 0.5406917],
+        ),
+        [-92.328636, -31.1984, 22.407213],
+    ),
+    (
+        "onecast 0x7e57ca57 15 4689",
+        (
+            Hull(&MANY_POINTS_60),
+            [15.589092, 19.928486, -7.419712],
+            [0.6684932, 0.56438506, -0.1950334, -0.44333762],
+        ),
+        (
+            Hull(&FEW_POINTS_52),
+            [0.31278944, 4.6863885, -1.0400229],
+            [0.65894455, -0.046779126, -0.37364885, -0.6511454],
+        ),
+        [-62.272827, -73.324936, 27.304743],
+    ),
+    (
+        "onecast 0x7e57ca57 7 12871",
+        (
+            Cuboid([0.00027115352, 0.00090893544, 0.0001999189]),
+            [-10.627241, 12.771159, 8.097035],
+            [-0.3709085, -0.0023738127, -0.6716708, -0.6413108],
+        ),
+        (
+            Hull(&WEDGE_416),
+            [4.2191596, 4.754549, -6.3295116],
+            [-0.62849456, 0.55384046, -0.21380807, 0.502535],
+        ),
+        [38.23512, -51.8915, -20.509575],
+    ),
+    // Three that were late.
+    (
+        "onecast 0xca570006 15 4327",
+        (
+            Hull(&WEDGE_419),
+            [-15.1469145, -27.769703, 45.693153],
+            [0.9081779, 0.12339874, 0.39079487, -0.08523526],
+        ),
+        (
+            Hull(&MANY_POINTS_64),
+            [-0.15551402, 0.9905246, -2.1669824],
+            [0.2114155, -0.64411736, -0.02079345, 0.73483604],
+        ),
+        [0.042179294, 0.36181718, 0.022763647],
+    ),
+    (
+        "onecast 0xca570006 5 15154",
+        (
+            Cuboid([0.09134078, 0.00017612589, 0.00017612589]),
+            [-11.368014, 3.273882, -10.368549],
+            [-0.09586615, 0.86481476, -0.113002956, 0.47972435],
+        ),
+        (
+            Cuboid([6.7474813, 9.246354, 0.023179118]),
+            [-1.5494505, 6.1295166, -5.0448933],
+            [-0.17913066, -0.15383229, 0.9213391, 0.30884004],
+        ),
+        [0.009189737, 0.01372603, -0.0073726038],
+    ),
+    (
+        "onecast 0x7e57ca57 13 10815",
+        (
+            Hull(&FEW_POINTS_34),
+            [5.709435, 22.898417, -61.245693],
+            [0.13282917, -0.21443121, -0.924859, -0.2846252],
+        ),
+        (
+            Cuboid([16.170462, 42.113113, 47.803585]),
+            [-5.916197, 4.6843743, 0.83209527],
+            [-0.8209409, -0.363952, -0.40838727, -0.1637521],
+        ),
+        [0.3381071, 0.055212952, 0.09023722],
+    ),
+];
+
+fn vec3([x, y, z]: Three) -> Vec3 {
+    Vec3::new(x, y, z)
+}
+
+fn posed((form, position, [x, y, z, w]): Placed, hulls: &mut Vec<HullAsset>) -> Posed {
+    let mut hull = |points: &[Vec3]| {
+        hulls.push(HullAsset::build(points).expect("a hull"));
+        Geometry::Hull {
+            slot: hulls.len() as u32 - 1,
+        }
+    };
+    let geometry = match form {
+        Cuboid(half) => Geometry::Box {
+            half_extents: vec3(half),
+        },
+        CuboidHull(half) => {
+            let corner = |c: [f64; 3]| vec3([0, 1, 2].map(|k| c[k] as f32 * half[k]));
+            hull(&cube().into_iter().map(corner).collect::<Vec<_>>())
+        }
+        Hull(points) => hull(&points.iter().map(|p| vec3(*p)).collect::<Vec<_>>()),
+    };
+    Posed {
+        geometry,
+        frame: Frame::new(vec3(position), Quat { x, y, z, w }),
+    }
+}
+
+/// Every one is judged, so that a failure names all that are wrong.
+#[test]
+fn the_contacts_that_the_review_names_have_their_proof() {
+    let mut wrong = Vec::new();
+    for (command, a, b) in CONTACTS {
+        let mut hulls = Vec::new();
+        let (a, b) = (posed(a, &mut hulls), posed(b, &mut hulls));
+        let pair = Pair::new(&a, &b, 0.0, &hulls, &mut LimitHits::default()).expect("a pair");
+        let mut tally = Tally::default();
+        let what = judge_pair(&pair, &mut tally);
+        assert_eq!(tally.apart, 1, "{command}: {tally:?}");
+        wrong.extend(what.map(|what| format!("{command}: {what}")));
+    }
+    assert!(wrong.is_empty(), "{} of 6: {wrong:#?}", wrong.len());
+}
+
+#[test]
+fn the_casts_that_the_review_names_are_right() {
+    let mut wrong = Vec::new();
+    for (command, a, b, motion) in CASTS {
+        let mut hulls = Vec::new();
+        let (a, b) = (posed(a, &mut hulls), posed(b, &mut hulls));
+        let motion = wide(vec3(motion));
+        let mut hits = LimitHits::default();
+        let pair = Pair::new(&a, &b, length(motion), &hulls, &mut hits).expect("a pair");
+        let mut tally = Tally::default();
+        let what = judge_cast(&pair, a.frame.turn_back(motion), &mut tally);
+        assert_eq!(tally.hits + tally.late, 1, "{command}: {tally:?}");
+        wrong.extend(what.map(|what| format!("{command}: {what}")));
+    }
+    assert!(wrong.is_empty(), "{} of 12: {wrong:#?}", wrong.len());
+}
+
+// The hulls of the review's library, each by its form and its number there.
+
+const TETRAHEDRON_26: [Three; 4] = [
+    [7.770443, 9.51166, -3.8295698],
+    [11.945018, 4.1213913, -2.4182127],
+    [9.699605, 7.0869303, -4.605447],
+    [0.24685037, -7.444494, 10.489787],
+];
+
+const FEW_POINTS_34: [Three; 7] = [
+    [4.867614e-5, 0.0002475294, 0.00041480848],
+    [-0.0003775576, -0.00039389302, 2.9126097e-5],
+    [-4.483533e-5, -0.00016732796, -0.00043695403],
+    [-9.658955e-5, 0.00059695006, -3.9733433e-5],
+    [-0.00043941577, -5.2909978e-5, -0.000207311],
+    [-0.00012381359, 0.00041173174, -0.00031732876],
+    [-0.00035224622, 0.00028512572, -0.00024021756],
+];
+
+const FEW_POINTS_52: [Three; 6] = [
+    [-1.6683925, 0.27591264, -1.0509754],
+    [0.75387365, -1.9383495, 0.21652013],
+    [-0.85779214, 0.61758965, -1.6483115],
+    [1.3110846, -0.513697, -1.3851086],
+    [-0.66373676, 0.55907965, 1.7446483],
+    [-0.84749866, -1.6626711, -0.86037475],
+];
+
+const MANY_POINTS_60: [Three; 39] = [
+    [8.34674e-5, -1.0167718e-5, 2.9657316e-5],
+    [4.1106505e-5, -1.6331529e-7, -5.0413026e-5],
+    [-6.5281216e-5, 6.367383e-5, -2.2469756e-5],
+    [9.459061e-5, -2.6551621e-5, 9.1318725e-6],
+    [-7.260604e-5, 2.9047826e-6, 3.7846203e-5],
+    [-4.193399e-5, -7.658991e-5, 2.6892401e-5],
+    [-8.1360784e-5, 5.3535117e-5, -1.1853124e-5],
+    [5.756795e-5, -2.7251568e-5, 4.2569536e-5],
+    [4.876627e-5, 1.4219147e-5, 4.761168e-5],
+    [6.774175e-6, 7.1330555e-6, 5.507934e-5],
+    [-4.460604e-5, -1.665737e-5, -4.8619066e-5],
+    [2.552096e-5, 8.835208e-5, 2.1700009e-5],
+    [-5.6628367e-5, -7.21569e-5, 2.18581e-5],
+    [1.0133019e-6, 4.6919515e-5, -4.887504e-5],
+    [-3.832676e-5, -4.2972963e-5, -4.5210243e-5],
+    [-7.75794e-5, -8.723773e-6, -3.436358e-5],
+    [9.394546e-5, 1.1077145e-5, -1.7301747e-5],
+    [1.357569e-5, 2.4114426e-5, -5.318287e-5],
+    [-8.1316604e-5, -5.6345074e-5, 6.9375124e-6],
+    [6.534668e-5, 7.538041e-5, -1.885925e-6],
+    [5.948206e-5, -1.7195409e-5, 4.3357562e-5],
+    [9.070938e-5, 1.5527474e-5, -2.1158534e-5],
+    [6.957994e-5, 7.153132e-5, 5.7870795e-7],
+    [7.0676375e-5, 5.8201717e-6, -3.8858183e-5],
+    [-5.2774252e-5, 1.1954459e-5, -4.6468314e-5],
+    [9.339067e-6, 4.8540387e-5, 4.811176e-5],
+    [-2.9365989e-5, -8.7050605e-5, -2.1808873e-5],
+    [6.376581e-5, 6.9233094e-5, 1.8410687e-5],
+    [-5.2257295e-5, 5.342617e-5, 3.6680063e-5],
+    [-7.361889e-5, 6.731837e-5, -9.281528e-7],
+    [-9.400806e-5, -3.2365264e-5, 3.5215442e-6],
+    [8.715908e-5, -4.807777e-5, -2.917646e-6],
+    [3.1668683e-6, -9.655677e-5, -1.429113e-5],
+    [1.6662132e-5, -6.186064e-5, -4.2490108e-5],
+    [9.974434e-6, 5.2181247e-5, -4.6889316e-5],
+    [-9.1092246e-5, 1.49173475e-5, -2.0781496e-5],
+    [-6.785602e-5, 6.860034e-5, 1.4119294e-5],
+    [-3.4505498e-5, 6.464742e-5, -3.7621136e-5],
+    [-1.923631e-5, 7.65304e-5, 3.398413e-5],
+];
+
+const MANY_POINTS_64: [Three; 13] = [
+    [0.00017798317, 0.00046921257, 0.00022635302],
+    [0.00013019008, 0.00013823606, 0.00048660583],
+    [-2.7289416e-5, 0.00050236034, 0.0003024482],
+    [-0.00029461295, 0.00035368776, 9.2243914e-5],
+    [0.0001137442, 0.00046520383, 0.000305773],
+    [0.0002551596, -0.00041498066, 0.0001336453],
+    [0.00021292221, 0.00048640333, 9.951223e-5],
+    [4.1772877e-5, 0.0004779309, -0.0003283105],
+    [2.2205882e-5, 0.0004451543, 0.0003656277],
+    [0.00032003195, 0.00019087229, 0.00020941482],
+    [-2.1818292e-5, 0.00045815797, -0.00035311055],
+    [0.0003036203, 0.00034842084, 5.3856174e-6],
+    [0.00035186415, 4.262255e-5, -0.00015977281],
+];
+
+const PRISM_187: [Three; 10] = [
+    [0.0013067499, -0.0021722473, 0.0],
+    [0.00040380794, -0.0021722473, 0.001242793],
+    [-0.0010571829, -0.0021722473, 0.0007680883],
+    [-0.0010571829, -0.0021722473, -0.0007680883],
+    [0.00040380794, -0.0021722473, -0.001242793],
+    [0.0013067499, 0.0021722473, 0.0],
+    [0.00040380794, 0.0021722473, 0.001242793],
+    [-0.0010571829, 0.0021722473, 0.0007680883],
+    [-0.0010571829, 0.0021722473, -0.0007680883],
+    [0.00040380794, 0.0021722473, -0.001242793],
+];
+
+const WEDGE_416: [Three; 6] = [
+    [-9.027342, -5.146137, -12.865343],
+    [9.027342, -5.146137, -12.865343],
+    [0.0, 10.826245, -12.865343],
+    [-9.027342, -5.146137, 12.865343],
+    [9.027342, -5.146137, 7.719206],
+    [0.0, 10.826245, 10.292274],
+];
+
+const WEDGE_419: [Three; 6] = [
+    [-20.588493, -20.0, -50.0],
+    [20.588493, -20.0, -50.0],
+    [0.0, 30.816603, -50.0],
+    [-20.588493, -20.0, 50.0],
+    [20.588493, -20.0, 30.0],
+    [0.0, 30.816603, 40.0],
+];
+
+const BALL_93: [Three; 64] = [
+    [-0.00021445428, -0.00012060468, -0.00030084167],
+    [0.00019916694, 0.00019706147, -0.00026933462],
+    [-0.00022688178, -0.0003128213, 4.1343945e-5],
+    [3.1546886e-5, -0.0002921244, 0.00025438154],
+    [-0.000100230325, 0.0003455862, -0.00014685332],
+    [0.00013846495, -8.3660685e-5, -0.00035336975],
+    [-0.00016110182, -0.0003482535, -6.1705236e-5],
+    [-0.00028218716, -0.00014777927, -0.00022265111],
+    [-0.00036126788, 0.00013399293, -5.0727213e-5],
+    [0.0001635475, -0.0002298005, 0.00026736825],
+    [0.00036118433, -8.692393e-5, -0.0001141575],
+    [8.197101e-5, -0.00012592351, 0.00035842133],
+    [-6.607455e-5, 8.123082e-5, 0.00037426935],
+    [-0.0003789536, -7.314151e-5, 4.5676086e-5],
+    [-0.0003453088, 6.0637678e-5, -0.00016771026],
+    [0.00010388059, -0.0002006354, 0.0003162216],
+    [-0.00020506543, 0.00027131394, 0.0001880924],
+    [0.00021477876, 0.00029924433, -0.00012395464],
+    [1.9194995e-5, -0.00035864738, 0.00014847706],
+    [-0.00034414136, -0.00014229557, 0.00011117792],
+    [0.00026685966, -0.00021113595, -0.00018774813],
+    [0.0003135729, -8.173165e-5, 0.0002145549],
+    [-0.00032979922, 6.2697894e-5, -0.0001958144],
+    [-0.000282526, -0.00010390223, 0.00024581543],
+    [0.0003058073, -5.8408605e-5, -0.0002326202],
+    [-0.00024410551, -0.00027528752, 0.0001251843],
+    [4.17109e-5, 0.0003350371, 0.0001924894],
+    [-0.00021218327, -4.696599e-6, -0.0003255734],
+    [0.00012279599, 3.040511e-5, -0.00036747585],
+    [-0.00015611314, 0.00034932996, 6.8111e-5],
+    [0.00035861068, 0.00012215177, 8.6713066e-5],
+    [-0.00015808683, 0.00023192562, 0.00026881386],
+    [-0.00015594244, -0.00026718123, -0.00023524027],
+    [-0.00010304979, 0.0003540111, -0.00012287681],
+    [-0.00023637645, -4.0094936e-5, -0.00030587646],
+    [-0.00024134785, -0.000122586, -0.00027886505],
+    [0.0003438575, -0.00015022118, 0.00010118027],
+    [-0.00032091595, -0.00020544902, 7.645577e-5],
+    [0.00017946034, -0.00011592255, 0.00032465023],
+    [3.6075344e-5, 0.000121468816, -0.00036740405],
+    [0.00016605256, 0.00023055685, 0.00026516395],
+    [-0.00036758746, -0.00011752507, 4.592534e-5],
+    [-0.00032221535, 1.2293771e-5, -0.0002169515],
+    [-0.00027150678, 0.0002690227, -7.037528e-5],
+    [-0.00015218054, 0.00021840315, 0.000283166],
+    [-0.00010497478, 0.00012950508, -0.0003510706],
+    [0.00035052473, -6.5669934e-5, -0.0001544723],
+    [-0.0002359462, 0.000116192154, 0.0002861304],
+    [-5.260894e-5, -0.00031807102, -0.00021703677],
+    [0.00023760424, -0.0002970119, -7.9812206e-5],
+    [-0.00015974129, -0.00027303863, 0.00022577525],
+    [-3.4945355e-5, 0.00031008205, -0.00023166738],
+    [0.00020946546, 0.00023045394, 0.00023250168],
+    [0.00031616347, 3.0404934e-5, -0.00022395988],
+    [0.00017662228, 0.00030019812, -0.00017241659],
+    [-4.337704e-5, 0.0003856765, 2.0344092e-5],
+    [-0.00027286692, 0.00016484343, 0.00022228838],
+    [-0.00014962265, 0.0001322801, -0.00033340196],
+    [-0.00014154962, -0.0003503733, 9.079698e-5],
+    [-3.0882005e-5, 0.0001521223, 0.00035629614],
+    [-0.00025676558, 1.9843252e-5, -0.00029106616],
+    [0.0003795067, -4.3441738e-5, 7.161914e-5],
+    [-0.00014490269, -0.00031365498, 0.00017794831],
+    [-0.00014154143, 0.00020571133, 0.00029780986],
+];
+
+const BALL_94: [Three; 64] = [
+    [-2.060467e-7, -0.00039813694, -0.0004635176],
+    [0.00014615478, -0.00049176376, -0.00033191688],
+    [-0.0001737297, -0.00022713884, 0.00053998845],
+    [6.509031e-6, 0.0005970988, -0.00012958504],
+    [-0.0005062104, -0.00031999673, -0.00012130448],
+    [9.769845e-5, 0.00039494483, 0.00045588944],
+    [5.3096686e-5, 0.00058541616, 0.00016682413],
+    [-0.00030377548, 0.00025109437, -0.00046694078],
+    [-0.0005029635, 0.00016655274, 0.00030438384],
+    [0.0003586973, 0.00012956296, 0.00047740058],
+    [-0.0004329446, 0.00015865982, -0.00040093347],
+    [4.9967816e-6, 0.0003133858, -0.00052452454],
+    [-0.00019809465, -0.00031612322, 0.0004839279],
+    [0.0005723318, 7.2355404e-5, -0.00020140171],
+    [2.6289113e-6, 0.00049530284, 0.00035781253],
+    [-0.00022658455, -0.00016043615, -0.0005443173],
+    [-1.2539945e-6, 0.00060954, -4.2673782e-5],
+    [-2.0564117e-5, 0.00040734664, -0.0004549807],
+    [0.00022422084, -0.00038907694, 0.00041437394],
+    [-0.00033718877, 0.00012822419, -0.00049317733],
+    [7.078934e-5, -0.0006045924, 5.3089865e-5],
+    [0.00019726732, -0.00056929287, -0.00010174887],
+    [-5.0684416e-6, -0.00060781976, -6.2378575e-5],
+    [-0.00047170708, 0.00035627495, -0.00015466803],
+    [0.00042949145, 0.00043310144, -3.6356865e-5],
+    [0.00034865006, -0.00015173313, -0.0004783114],
+    [0.00059347344, 9.930082e-5, -0.00010625552],
+    [0.000121983896, -0.0005226894, 0.00029202277],
+    [0.0002245495, -7.136433e-5, 0.00056377857],
+    [0.00033354445, -0.0004981275, -0.00011823164],
+    [2.9190187e-6, 0.0002973005, -0.0005338216],
+    [-0.00022882188, -0.00016423648, -0.000542244],
+    [-0.00037054162, -0.0003372517, -0.00034974536],
+    [0.00032388544, 0.00040924049, 0.00031777675],
+    [0.00048023296, 0.00033686403, 0.00017105712],
+    [-0.00012240108, 0.0005190806, 0.00029821953],
+    [-0.00058330805, -0.00011047889, 0.00014459506],
+    [-0.0004680992, 0.0003634499, -0.00014882522],
+    [0.00011226418, -0.00057528313, 0.00017264907],
+    [-0.00045327118, -0.00040569677, -5.7593366e-5],
+    [-0.00051782344, 6.151623e-5, -0.0003184906],
+    [-0.0001710117, -0.00045345494, -0.00037214946],
+    [0.00044930336, 0.0004059329, 8.189367e-5],
+    [0.00058460655, -0.00017764013, 6.3845378e-6],
+    [-0.00038624814, -0.00037777418, -0.00028541312],
+    [-1.9862471e-5, -0.0004930546, -0.0003603668],
+    [0.0005539577, 0.00012985527, 0.00022277802],
+    [-0.00024876825, 0.0005427464, -0.00013000901],
+    [-0.00030004012, -0.00019230953, -0.0004963412],
+    [0.00026635395, -8.479184e-5, 0.00054334843],
+    [8.045621e-5, -0.00035666148, 0.00048957224],
+    [0.00033645815, 0.00023051289, 0.00045499596],
+    [0.00042864375, -0.0002658298, 0.00034490676],
+    [-0.00046464754, -8.1479375e-5, -0.00038836242],
+    [-0.00054574374, -0.00020701224, -0.00018075203],
+    [4.901574e-5, 0.0003353112, 0.000508454],
+    [0.00059677917, 7.867821e-5, -0.000105004656],
+    [-0.00045995953, -0.00029370742, -0.00027483597],
+    [3.5861543e-5, -0.00015090582, 0.0005910186],
+    [-0.00025538268, 0.00031863723, 0.00045454552],
+    [-0.00044761956, 0.00029779988, -0.00029036799],
+    [-0.00032293907, -0.0005052444, 0.00011747344],
+    [0.00027884313, -0.0005436975, 1.0786637e-6],
+    [0.0005746687, 9.350931e-5, -0.00018540099],
+];
+
+const BALL_96: [Three; 64] = [
+    [0.0011278362, -0.0009763212, -0.00023695167],
+    [-0.0010137389, 0.0010895294, -0.00025811334],
+    [0.00038122383, 0.00036064882, 0.0014163207],
+    [0.00023019197, 0.0013975932, 0.0005245078],
+    [0.0010446572, 0.00054979185, 0.0009422228],
+    [0.0005207849, 0.0001314458, -0.00141169],
+    [-0.0012560537, 0.00069446454, -0.00047054383],
+    [-0.000644211, -0.00013098528, -0.0013598524],
+    [-1.953592e-5, 0.0014904506, -0.00024400574],
+    [0.0010917138, -0.0010061134, 0.0002779574],
+    [-0.00045053792, -0.0014156969, 0.0002723627],
+    [-0.0012765974, 0.00058524066, 0.0005560179],
+    [6.193313e-5, -0.00093334826, 0.0011859126],
+    [0.00016213064, 0.0014482929, -0.0003968939],
+    [0.0013282066, 0.00060160435, -0.0003940849],
+    [-0.00031466325, 0.0014688637, -0.00015744794],
+    [1.1479401e-5, 0.00018568063, -0.0014989177],
+    [-0.0012777213, -0.00074676186, 0.00030189185],
+    [-6.5444406e-6, -0.0013669131, 0.00064254913],
+    [-0.0014211142, -0.00045939125, 0.0002252947],
+    [0.0010291594, 0.00063290336, -0.0009064368],
+    [0.0008597877, 0.0012011242, 0.0003153242],
+    [-0.00029333722, 0.00058915484, -0.0013594901],
+    [0.0014661947, 0.0003552349, -7.3786665e-5],
+    [-0.0014938187, -1.2535763e-5, -0.00022296223],
+    [0.0005323446, 0.0012037124, -0.0007409785],
+    [-0.0009218398, 0.0011964267, -1.174826e-5],
+    [0.00013529418, 0.00013753677, 0.0014980462],
+    [0.0009914603, 0.0009191673, 0.00067342515],
+    [-0.0010552187, 0.0010793186, -5.4299275e-5],
+    [-0.0001784029, -0.0007661715, -0.0012893863],
+    [-9.255178e-5, 0.0013622071, -0.00064590195],
+    [-0.0013327387, 0.0003848276, -0.00059756066],
+    [0.0014254322, 0.00045052895, 0.00021570851],
+    [-0.0006824918, 0.0004004973, 0.0012865342],
+    [-0.00054690655, 0.0011648833, -0.00079076155],
+    [-0.00047664953, 0.0014003122, -0.00030544173],
+    [-0.00052954827, -0.0007733112, 0.0011844543],
+    [-0.0006928661, 0.0013421084, 6.726098e-6],
+    [0.0009849546, 0.0009705687, 0.0006076382],
+    [-0.00080929877, -0.0006478437, -0.0010984979],
+    [-0.00066184404, 0.0011488016, -0.0007235888],
+    [-0.00040989704, -0.001024601, 0.0010312811],
+    [0.0004293285, 0.001435712, -0.00018913425],
+    [0.00036552816, 0.00080957444, 0.0012216144],
+    [-0.0014348945, -0.00044616836, 0.00015288917],
+    [0.0005579132, 4.855965e-5, -0.001402761],
+    [0.0001764972, -0.0014194313, -0.00048520826],
+    [-0.0011879079, 0.0009124186, 0.00019424348],
+    [0.0014312713, -0.0001356334, -0.00046306523],
+    [0.00094809924, -0.00023801214, 0.0011514432],
+    [-0.0012772095, -0.0008010112, -9.208999e-5],
+    [0.0013443319, -0.0006687617, 0.00016399127],
+    [-0.0008521648, -0.0012021549, 0.0003316659],
+    [-0.00033832976, 0.0013145164, -0.0006625277],
+    [-0.00063650945, 0.0013551445, -0.00019950538],
+    [7.6419754e-5, -0.0015084126, 1.4655025e-5],
+    [-0.001278498, 0.00014863399, 0.00079038873],
+    [0.0014116087, 0.00050529494, -0.00018276111],
+    [-0.0006765109, -0.0007738486, 0.0011067316],
+    [0.0014293268, 0.00045291774, 0.00018235593],
+    [-0.0005688512, -0.00039255683, 0.0013430081],
+    [0.0012181711, 0.00045239826, -0.0007699081],
+    [0.00010126903, -0.0012647628, 0.0008194407],
+];
+
+const BALL_97: [Three; 64] = [
+    [0.000945613, 0.00018331633, -0.0021706067],
+    [0.0022084578, 0.00059260224, 0.000640983],
+    [0.0010411012, -0.0017359193, 0.0012417788],
+    [-0.0016054237, -0.0017435717, -0.00014796841],
+    [-0.0019051224, -0.00033709334, 0.0013770253],
+    [5.91547e-5, 9.502477e-5, 0.0023720863],
+    [0.0019583567, 0.0012738232, -0.00042607007],
+    [0.0021701707, 0.0008818608, -0.00038987576],
+    [0.0020402013, -0.0012048292, 0.00015901959],
+    [0.00036791273, -0.0015783599, 0.0017357254],
+    [-0.0015867581, -0.0017364682, 0.00032588237],
+    [-0.00083119504, 0.001312122, -0.001796322],
+    [-0.0011408242, 0.0019663281, 0.0006865829],
+    [-0.00044838985, -0.0022580954, -0.0005824719],
+    [-0.00021460457, 0.0020072728, 0.0012506491],
+    [0.0018414762, 0.0009557595, -0.0011553403],
+    [0.0013201059, -0.0019636778, -0.00020152454],
+    [-0.0018602186, 0.0014654791, 0.00017686006],
+    [0.00066989043, -0.0017850419, -0.0014156956],
+    [0.0018784296, 0.0014185312, 0.0003139965],
+    [0.000121796555, 0.0019818118, -0.0013026549],
+    [0.0012044942, -0.0010450359, 0.0017596636],
+    [-0.0020400754, 7.3308394e-5, -0.0012132766],
+    [0.001579077, 0.0013774581, 0.0011173394],
+    [-0.000787027, 0.0022378622, 0.000109008164],
+    [0.0009774537, 0.0021606672, -0.00012419274],
+    [-0.0010986411, 0.001619338, -0.0013453825],
+    [-0.00066173467, -0.0021535177, 0.0007508599],
+    [-0.0020749879, -0.00086549146, -0.00076463877],
+    [0.0007866618, -0.0016300611, 0.0015373308],
+    [1.187333e-5, 0.0007823148, 0.002242134],
+    [-0.0016488374, 0.0012288033, -0.001187729],
+    [-0.001627146, 0.0017291933, -4.0103947e-5],
+    [-0.0014315554, 0.0018894866, 0.00014075468],
+    [-0.0011504323, 0.0016815057, 0.0012199861],
+    [-0.002354886, -0.0001475671, -0.00026843595],
+    [0.0021663522, 0.00036035798, -0.00090353854],
+    [0.00089806074, -0.00041878337, -0.002158108],
+    [0.0011309322, 0.0014993586, 0.0014533541],
+    [-0.00059996464, 0.0019532496, -0.0012100333],
+    [0.0017216561, -0.0015687302, 0.0004629343],
+    [0.0011903442, -0.0020535372, -7.340372e-5],
+    [0.00089824025, 0.0019381599, -0.0010373151],
+    [-0.00019497833, -0.0013239023, 0.0019617819],
+    [-0.0017708668, 6.0065754e-6, -0.0015821874],
+    [-6.134036e-6, 0.0012432153, 0.0020232894],
+    [0.001287434, 0.0014412351, -0.0013801004],
+    [-0.0017356949, -0.00133644, -0.00091684976],
+    [0.002276873, -0.00067349407, 3.971391e-5],
+    [-0.0005686962, -0.0013602574, -0.0018616141],
+    [-0.0013753817, -0.0015743341, 0.0011265519],
+    [-0.00077562785, 0.0019099071, -0.0011789735],
+    [-0.0014534696, -0.0018779637, 7.3683805e-7],
+    [0.00019360245, -0.002177663, -0.00092715945],
+    [0.0005417317, 0.00090012583, -0.0021297],
+    [0.00016170331, 0.00025725795, 0.0023552054],
+    [0.002373751, -6.737245e-5, 9.438257e-6],
+    [-0.0015292101, 0.0010658248, -0.001471345],
+    [-0.0012596046, -0.0019659786, -0.00043318188],
+    [-0.0009894001, -0.00096783077, -0.0019296925],
+    [0.00026502562, 0.0010646721, -0.002106076],
+    [-0.0008076267, 0.0015850811, 0.0015730795],
+    [0.0021871922, 0.0005658998, -0.0007316214],
+    [-0.002352625, -7.804796e-5, 0.0003136667],
+];
diff --git a/crates/phys_collision/src/narrow/again/tests.rs b/crates/phys_collision/src/narrow/again/tests.rs
new file mode 100644
index 0000000..bf7b132
--- /dev/null
+++ b/crates/phys_collision/src/narrow/again/tests.rs
@@ -0,0 +1,522 @@
+//! What the second search is for (finding M1 of the Phase 6 gate review): no search says "apart" without its
+//! proof, no hit is late, and the normal of a hit is that of the touch. Boxes, hulls and capsules of 0.3 mm
+//! to 100 m against each other, down to a thousandth as thin as long, with corners, edges and faces that
+//! meet.
+//!
+//! The judge is the arithmetic of `twofold.rs`, over every corner. That has a test of its own against
+//! whole numbers.
+
+use super::*;
+use crate::bounds::Frame;
+use crate::hull::HullAsset;
+use crate::narrow::cast::{at, first_touch};
+use crate::narrow::closest::closest;
+use crate::narrow::{CAST_LEFT, CastStatus, LimitHits, Posed};
+use crate::shape::Geometry;
+use crate::testing::{Rng, cube, lens, prism};
+use crate::vector::{
+    V3, ZERO, add, cross as plain_cross, larger, length, narrow, scaled, smaller, square_to,
+    sub as plain_sub, unit, wide,
+};
+use phys_math::{Quat, Vec3};
+
+/// Half of the least and of the largest length of a shape: from 0.3 mm to 100 m.
+const HALVES: [f64; 2] = [1.5e-4, 50.0];
+
+/// What `f64` may do to a proof, as a share of the size of the pair. A corner of `A - B` is a sum of five
+/// numbers of that size, and the proof is the difference of two products with such corners: some 30
+/// roundings of 1.1e-16 at the most.
+const ROOM: f64 = 4.0e-15;
+
+/// The distance of the cores, down to 1e-19 of their size.
+fn exact(pair: &Pair) -> Closest {
+    search_to(pair, 1e-19 * pair.size)
+}
+
+/// The gap of the surfaces, and 0 if they touch or overlap. (The `distance` of cores that touch is only that
+/// of the last simplex.)
+fn gap(pair: &Pair) -> f64 {
+    let found = exact(pair);
+    match found.ended {
+        Ended::Apart => larger(0.0, found.distance - pair.a.radius - pair.b.radius),
+        Ended::Touching => 0.0,
+        _ => panic!("the judge has no answer: {found:?}"),
+    }
+}
+
+/// By how much the plane square to the found direction parts the cores less than the points are apart.
+/// The true distance is between the two, so this is what is left to prove.
+fn short(pair: &Pair, found: &Closest) -> f64 {
+    let v = found.from_b.map(Twofold::from);
+    let ahead = dot(&v, &Corner::least(pair, &v).w);
+    (dot(&v, &v) - ahead).rounded() / found.distance
+}
+
+/// What came out of many cases.
+#[derive(Clone, Debug, Default)]
+pub(super) struct Tally {
+    pub(super) apart: usize,
+    touching: usize,
+    /// "Touching", and they are apart by more than 1e-12 of their size.
+    not_quite: usize,
+    at_the_limit: usize,
+    pub(super) hits: usize,
+    misses: usize,
+    at_the_start: usize,
+    /// Hits and misses whose two shapes only pass within 1e-12 of their size.
+    grazes: usize,
+    pub(super) late: usize,
+    wrong_normals: usize,
+    failures: usize,
+    /// The largest share of what is allowed.
+    worst: f64,
+    /// The distance less than the true one, as a share of the size.
+    less: f64,
+    first: Option<String>,
+}
+
+impl Tally {
+    fn add(mut self, other: Tally) -> Tally {
+        for (sum, more) in [
+            (&mut self.apart, other.apart),
+            (&mut self.touching, other.touching),
+            (&mut self.not_quite, other.not_quite),
+            (&mut self.at_the_limit, other.at_the_limit),
+            (&mut self.hits, other.hits),
+            (&mut self.misses, other.misses),
+            (&mut self.at_the_start, other.at_the_start),
+            (&mut self.grazes, other.grazes),
+            (&mut self.late, other.late),
+            (&mut self.wrong_normals, other.wrong_normals),
+            (&mut self.failures, other.failures),
+        ] {
+            *sum += more;
+        }
+        self.worst = larger(self.worst, other.worst);
+        self.less = larger(self.less, other.less);
+        self.first = self.first.or(other.first);
+        self
+    }
+}
+
+/// What is wrong with the closest points of a pair, if anything is.
+pub(super) fn judge_pair(pair: &Pair, tally: &mut Tally) -> Option<String> {
+    let mut hits = LimitHits::default();
+    let found = closest(pair, &mut hits);
+    let (truth, second) = (exact(pair), search_again(pair));
+    let size = pair.size;
+    // The second search answers for every pair, also where nobody asks it.
+    match second.ended {
+        Ended::Apart if short(pair, &second) > GJK_REL_EPS * second.distance + 1e-15 * size => {
+            return Some(format!("no proof of the second search: {second:?}"));
+        }
+        Ended::Apart | Ended::Touching => {}
+        _ => return Some(format!("the second search has no answer: {second:?}")),
+    }
+    if hits.distance != u64::from(found.ended == Ended::AtTheLimit) {
+        return Some(format!("{hits:?}, and {:?}", found.ended));
+    }
+    match found.ended {
+        Ended::Apart => tally.apart += 1,
+        Ended::Touching => {
+            tally.touching += 1;
+            let apart = truth.ended == Ended::Apart && truth.distance > (TOUCH + ROOM) * size;
+            tally.not_quite += usize::from(apart);
+            // Rounding, and no fault of a search that says it touches.
+            let wrong = apart && truth.distance > 1e-10 * size;
+            return wrong.then(|| format!("touching, but {:e} apart", truth.distance));
+        }
+        Ended::AtTheLimit => {
+            tally.at_the_limit += 1;
+            return None;
+        }
+        Ended::Beyond => return Some("left early, and nobody asked for it".into()),
+    }
+    // Two capsules have a closed form and no search. It is as good as a touch is.
+    let room = if found.rounds == 0 { TOUCH } else { ROOM };
+    let (left, allowed) = (
+        short(pair, &found),
+        GJK_REL_EPS * found.distance + room * size,
+    );
+    tally.worst = larger(tally.worst, left / allowed);
+    if left > allowed {
+        return Some(format!(
+            "no proof: {left:e} m of {:e} are left",
+            found.distance
+        ));
+    }
+    // Never more than the true distance, so no step of a cast goes too far. For a needle the first search
+    // can say a little less, and its two points are a little beside each other: far less than what an
+    // `f32` of the answer rounds off, 6e-8.
+    let less = truth.distance - found.distance;
+    tally.less = larger(tally.less, less / size);
+    let points = plain_sub(found.on_a, pair.between.place(found.on_b));
+    let beside = length(plain_sub(points, found.from_b));
+    let wrong = -less > allowed || less > 1e-8 * size || beside > 1e-8 * size;
+    wrong.then(|| {
+        let distances = (found.distance, truth.distance);
+        format!("the distance and the true one: {distances:?}; points {beside:e} m beside")
+    })
+}
+
+/// The first time from `from` on at which the shapes touch, if it is not after `until`. By the steps of a
+/// cast, with all digits: none of them can go past the touch.
+fn touch_time(pair: &Pair, motion: V3, from: f64, until: f64) -> Option<f64> {
+    let mut time = from;
+    for _ in 0..200 {
+        let there = at(pair, motion, time);
+        let found = exact(&there);
+        let gap = found.distance - there.a.radius - there.b.radius;
+        if found.ended != Ended::Apart || gap <= 1e-15 * there.size {
+            break;
+        }
+        let closing = -plain_dot(motion, found.from_b) / found.distance;
+        if closing <= 0.0 {
+            return None;
+        }
+        time += gap / closing;
+        if time > until {
+            return None;
+        }
+    }
+    Some(time)
+}
+
+/// The least gap between two times. On a straight way the gap is convex, so of two times between them the
+/// one with the larger gap is on the far side of the least.
+fn least_gap(pair: &Pair, motion: V3, [mut from, mut to]: [f64; 2]) -> f64 {
+    let there = |time: f64| gap(&at(pair, motion, time));
+    for _ in 0..60 {
+        let third = (to - from) / 3.0;
+        if there(from + third) < there(to - third) {
+            to -= third;
+        } else {
+            from += third;
+        }
+    }
+    there(0.5 * (from + to))
+}
+
+/// What is wrong with a cast, if anything is. `motion` is that of the first shape, in its own axes.
+pub(super) fn judge_cast(pair: &Pair, motion: V3, tally: &mut Tally) -> Option<String> {
+    let mut hits = LimitHits::default();
+    let found = first_touch(pair, motion, &mut hits);
+    let radii = pair.a.radius + pair.b.radius;
+    let way = length(motion);
+    // What a touch is, in metres.
+    let touch = TOUCH * (pair.size + way);
+    if found.status == CastStatus::Miss {
+        tally.misses += 1;
+        let time = touch_time(pair, motion, 0.0, 1.0 - touch / way);
+        // Two corners can come together for one moment and never overlap. Rounding may call that a miss, but
+        // not if they are still together a touch later.
+        return time.and_then(|time| {
+            if gap(&at(pair, motion, time + touch / way)) > 0.0 {
+                tally.grazes += 1;
+                return None;
+            }
+            Some(format!("a miss, but they touch at {time}"))
+        });
+    }
+    if found.part > 0.0 {
+        // A touch before the time that is given they are apart, and still come nearer. The gap of convex
+        // shapes on a straight way is convex, so they did not touch before that either.
+        let before = found.part - touch / plain_dot(motion, found.normal);
+        let there = exact(&at(pair, motion, larger(0.0, before)));
+        let apart = there.ended == Ended::Apart && there.distance > radii;
+        if before > 0.0 && !(apart && plain_dot(motion, there.from_b) < 0.0) {
+            tally.late += 1;
+            let time = touch_time(pair, motion, 0.0, found.part);
+            return Some(format!("late: at {}, the touch is at {time:?}", found.part));
+        }
+    }
+    if found.status == CastStatus::IterationLimit {
+        tally.at_the_limit += 1;
+        return None;
+    }
+    if gap(pair) == 0.0 {
+        tally.at_the_start += 1;
+        return (found.part != 0.0).then(|| "they touch from the start".into());
+    }
+    let from = larger(0.0, found.part - touch / way);
+    let Some(time) = touch_time(pair, motion, from, found.part + 1.1 * CAST_LEFT) else {
+        tally.grazes += 1;
+        let gap = least_gap(pair, motion, [found.part, found.part + CAST_LEFT]);
+        return (gap > touch).then(|| format!("a hit, but they stay {gap:e} m apart"));
+    };
+    tally.hits += 1;
+    // At the touch the planes square to the normal have the shapes on their two sides. An `f32` of the
+    // normal keeps 6e-8 of the larger shape, and what is under 4e-6 of it is no fault of the search.
+    let deep = at(pair, motion, time).overlap(found.normal) + radii;
+    let (small, large) = (
+        smaller(pair.a.reach, pair.b.reach),
+        larger(pair.a.reach, pair.b.reach),
+    );
+    let allowed = larger(1e-3 * small, 4e-6 * large);
+    tally.worst = larger(tally.worst, deep / allowed);
+    let wrong = deep > allowed;
+    tally.wrong_normals += usize::from(wrong);
+    wrong.then(|| format!("at the touch {deep:e} m deep along the normal, of {small:e} m"))
+}
+
+/// How much of the length the two other measures are: a needle, a plate, or anything between.
+fn thin(rng: &mut Rng) -> [f64; 2] {
+    let least = rng.size(1e-3, 1.0);
+    match rng.below(4) {
+        0 => [least, least],
+        1 => [least, 1.0],
+        2 => [1.0, 1.0],
+        _ => [least, rng.size(1e-3, 1.0)],
+    }
+}
+
+/// The three half measures of a shape, the longest along any of the three axes.
+fn measures(rng: &mut Rng) -> V3 {
+    let (size, [p, q]) = (rng.size(HALVES[0], HALVES[1]), thin(rng));
+    let mut all = [size, size * p, size * q];
+    all.swap(0, rng.below(3));
+    all
+}
+
+fn hull(rng: &mut Rng) -> HullAsset {
+    let stretch = measures(rng);
+    loop {
+        let points = match rng.below(6) {
+            0 => cube(),
+            1 => prism(3 + rng.below(30), 1.0),
+            2 => prism(3 + rng.below(6), 0.5),
+            3 => lens(rng.size(0.03, 0.5)),
+            4 => (0..4 + rng.below(3)).map(|_| rng.unit()).collect(),
+            _ => (0..8 + rng.below(50)).map(|_| rng.unit()).collect(),
+        };
+        // One that is flat to the last bits of `f32` is refused.
+        if let Ok(asset) = HullAsset::build(&rng.placed(&points, stretch, ZERO)) {
+            return asset;
+        }
+    }
+}
+
+fn shape(rng: &mut Rng, hulls: &[HullAsset]) -> Geometry {
+    let size = measures(rng);
+    match rng.below(5) {
+        0 => Geometry::Capsule {
+            half_height: larger(size[0], size[1]) as f32,
+            radius: smaller(size[0], size[1]) as f32,
+        },
+        1 | 2 => Geometry::Box {
+            half_extents: narrow(size),
+        },
+        _ => Geometry::Hull {
+            slot: rng.below(hulls.len()) as u32,
+        },
+    }
+}
+
+/// A rotation that takes the unit vector `from` to the unit vector `to`, with any turn around it.
+fn turn_to(rng: &mut Rng, from: V3, to: V3) -> Quat {
+    let mut axes = |x: V3| {
+        let any = plain_cross(x, rng.unit());
+        let y = unit(any).unwrap_or_else(|| square_to(x).expect("a side"));
+        [x, y, plain_cross(x, y)]
+    };
+    let (p, q) = (axes(from), axes(to));
+    let m = |i: usize, j: usize| q[0][i] * p[0][j] + q[1][i] * p[1][j] + q[2][i] * p[2][j];
+    // The four ways to read a quaternion from a matrix; the one with the largest part is good.
+    let (xx, yy, zz) = (m(0, 0), m(1, 1), m(2, 2));
+    let (x, y, z) = (m(2, 1) - m(1, 2), m(0, 2) - m(2, 0), m(1, 0) - m(0, 1));
+    let (xy, xz, yz) = (m(0, 1) + m(1, 0), m(0, 2) + m(2, 0), m(1, 2) + m(2, 1));
+    let ways = [
+        [1.0 + xx - yy - zz, xy, xz, x],
+        [xy, 1.0 - xx + yy - zz, yz, y],
+        [xz, yz, 1.0 - xx - yy + zz, z],
+        [x, y, z, 1.0 + xx + yy + zz],
+    ];
+    let mut best = 0;
+    for k in 1..4 {
+        if ways[k][k] > ways[best][best] {
+            best = k;
+        }
+    }
+    // Twice the root of the largest part times 4 is its length; `to_rows_f64` needs none of 1.
+    let [x, y, z, w] = ways[best].map(|part| (part / (2.0 * ways[best][best].sqrt())) as f32);
+    Quat { x, y, z, w }
+}
+
+/// A direction out of a core, in its own axes: square to a face, between the two faces of an edge, or
+/// any, which is mostly at a corner.
+fn outward(rng: &mut Rng, core: &Core) -> V3 {
+    let any = rng.unit();
+    match (core.faces(), rng.below(3)) {
+        (_, 0) => any,
+        (Some(faces), 1) => {
+            let edge = &faces.edges()[rng.below(faces.edges().len())];
+            let [p, q] = edge.faces.map(|f| faces.normals()[usize::from(f)]);
+            let share = rng.range(0.0, 1.0);
+            unit(add(scaled(p, share), scaled(q, 1.0 - share))).unwrap_or(any)
+        }
+        (Some(faces), _) => faces.normals()[rng.below(faces.normals().len())],
+        // Beside a capsule, and at its end.
+        (None, 1) => unit([any[0], 0.0, any[2]]).unwrap_or(any),
+        (None, _) => AXES[1],
+    }
+}
+
+/// A place on the corner, the edge or the face of a core that is farthest along `d`.
+fn farthest_place(rng: &mut Rng, core: &Core, d: V3, reach: f64) -> V3 {
+    let corners: Vec<V3> = (0..core.corner_count()).map(|k| core.corner(k)).collect();
+    let far = |p: &V3| plain_dot(*p, d);
+    let most = corners.iter().map(far).fold(f64::NEG_INFINITY, larger);
+    let near = corners.iter().filter(|p| far(p) >= most - 1e-6 * reach);
+    let near: Vec<V3> = near.copied().collect();
+    if rng.below(3) == 0 {
+        return near[rng.below(near.len())];
+    }
+    let shares: Vec<f64> = near.iter().map(|_| rng.range(0.0, 1.0)).collect();
+    let sum: f64 = shares.iter().sum();
+    let parts = near.iter().zip(shares);
+    parts.fold(ZERO, |place, (p, share)| {
+        add(place, scaled(*p, share / sum))
+    })
+}
+
+/// Two shapes with a corner, an edge or a face of the first at one of the second, `gap` apart, and the
+/// direction from the first to the second.
+fn meeting(rng: &mut Rng, hulls: &[HullAsset], gap: f64) -> (Posed, Posed, V3) {
+    let turn = rng.quat();
+    let posed = |geometry, turn| Posed {
+        geometry,
+        frame: Frame::new(Vec3::ZERO, turn),
+    };
+    let (a, mut b) = (
+        posed(shape(rng, hulls), turn),
+        posed(shape(rng, hulls), turn),
+    );
+    let beside = b;
+    let mut hits = LimitHits::default();
+    let cores = Pair::new(&a, &beside, 0.0, hulls, &mut hits).expect("a pair");
+    let out = outward(rng, &cores.a.core);
+    let n = a.frame.turn(out);
+    // One time in four both are turned alike, so their faces and edges are side by side to the last bits.
+    // Else a side of B is turned to A. Half of the time B is then a little out of the way.
+    let mut other = turn;
+    if rng.below(4) > 0 {
+        let to_a = outward(rng, &cores.b.core);
+        other = turn_to(rng, to_a, scaled(n, -1.0));
+    }
+    if rng.below(2) == 0 {
+        let most = rng.size(1e-7, 1e-2);
+        for part in [&mut other.x, &mut other.y, &mut other.z, &mut other.w] {
+            *part += rng.range(-most, most) as f32;
+        }
+    }
+    b.frame = Frame::new(Vec3::ZERO, other);
+    let back = b.frame.turn_back(scaled(n, -1.0));
+    let on_a = farthest_place(rng, &cores.a.core, out, cores.a.reach);
+    let on_b = farthest_place(rng, &cores.b.core, back, cores.b.reach);
+    let between = scaled(n, cores.a.radius + cores.b.radius + gap);
+    b.frame.origin = plain_sub(add(a.frame.turn(on_a), between), b.frame.turn(on_b));
+    (a, b, n)
+}
+
+/// A gap of 1e-11 m to 1 cm.
+fn one_pair(rng: &mut Rng, hulls: &[HullAsset], tally: &mut Tally) -> Option<String> {
+    let gap = rng.size(1e-11, 1e-2);
+    let (a, b, _) = meeting(rng, hulls, gap);
+    let pair = Pair::new(&a, &b, 0.0, hulls, &mut LimitHits::default()).expect("a pair");
+    judge_pair(&pair, tally).map(|what| format!("{what}\n{a:?}\n{b:?}"))
+}
+
+/// Thrown 1 cm to 100 m, so that they meet as [`meeting`] has them, or would a little after the end.
+fn one_cast(rng: &mut Rng, hulls: &[HullAsset], tally: &mut Tally) -> Option<String> {
+    let (a, mut b, n) = meeting(rng, hulls, 0.0);
+    let way = loop {
+        let way = add(scaled(rng.unit(), rng.range(0.0, 3.0)), n);
+        if plain_dot(way, n) > 0.01 * length(way) {
+            break scaled(way, rng.size(1e-2, 100.0) / length(way));
+        }
+    };
+    let motion = wide(narrow(way));
+    b.frame.origin = add(b.frame.origin, scaled(motion, rng.range(0.02, 1.05)));
+    let mut hits = LimitHits::default();
+    let pair = Pair::new(&a, &b, length(motion), hulls, &mut hits).expect("a pair");
+    judge_cast(&pair, a.frame.turn_back(motion), tally)
+        .map(|what| format!("{what}\n{a:?}\n{b:?}\n{motion:?}"))
+}
+
+type Case = fn(&mut Rng, &[HullAsset], &mut Tally) -> Option<String>;
+
+/// How many cases one table of hulls is for.
+const BLOCK: usize = 250;
+
+/// Every block has random numbers of its own, so what comes out does not depend on who does which.
+fn block(number: usize, case: Case) -> Tally {
+    let mut rng = Rng(630_000 + number as u64);
+    let hulls: Vec<HullAsset> = (0..12).map(|_| hull(&mut rng)).collect();
+    let mut tally = Tally::default();
+    for _ in 0..BLOCK {
+        if let Some(what) = case(&mut rng, &hulls, &mut tally) {
+            tally.failures += 1;
+            tally.first.get_or_insert(what);
+        }
+    }
+    tally
+}
+
+/// The first 4,000 cases, or as many as `PHYS_WIDE_CASES` says. The numbers of the long runs are in
+/// `docs/phases/phase-06/NOTES.md`.
+fn all(name: &str, case: Case) -> Tally {
+    let asked = std::env::var("PHYS_WIDE_CASES").ok();
+    let cases = asked.map_or(4_000, |text| text.parse().expect("a number of cases"));
+    let (blocks, threads) = (usize::div_ceil(cases, BLOCK), 8);
+    let sum = std::thread::scope(|scope| {
+        let part = |first: usize| {
+            let mine = (first..blocks).step_by(threads);
+            move || mine.fold(Tally::default(), |sum, k| sum.add(block(k, case)))
+        };
+        let parts: Vec<_> = (0..threads).map(|k| scope.spawn(part(k))).collect();
+        let parts = parts.into_iter().map(|part| part.join().expect("no panic"));
+        parts.fold(Tally::default(), Tally::add)
+    });
+    println!("{} {name}: {sum:?}", blocks * BLOCK);
+    let first = sum.first.as_deref().unwrap_or_default();
+    assert_eq!(sum.failures, 0, "failures; one is: {first}");
+    sum
+}
+
+/// `MATH.md` 6.2 for this search too: of equally far corners the one with the lowest index, as the first
+/// search takes it.
+#[test]
+fn of_equally_far_corners_the_lowest_one_is_taken_here_too() {
+    let corners: Vec<Vec3> = cube().into_iter().map(narrow).collect();
+    let asset = HullAsset::build(&corners).expect("a hull");
+    let cores = [
+        Core::Segment(0.5),
+        Core::Box([1.0, 2.0, 1.0]),
+        Core::Hull(&asset),
+    ];
+    const PARTS: [f64; 5] = [-2.0, -1.0, 0.0, 1.0, 2.0];
+    for core in cores {
+        for k in 0..PARTS.len().pow(3) {
+            let v = [PARTS[k % 5], PARTS[k / 5 % 5], PARTS[k / 25]];
+            let least = least_far(&core, &v.map(Twofold::from));
+            assert_eq!(
+                least,
+                core.support(scaled(v, -1.0)),
+                "{core:?} against {v:?}"
+            );
+        }
+    }
+}
+
+#[test]
+fn apart_is_always_proven() {
+    let sum = all("pairs", one_pair);
+    assert!(sum.apart > 3_000 && sum.touching > 50, "{sum:?}");
+    assert_eq!(sum.at_the_limit, 0);
+}
+
+#[test]
+fn no_hit_is_late_and_its_normal_is_that_of_the_touch() {
+    let sum = all("casts", one_cast);
+    assert!(sum.hits > 3_000 && sum.misses > 100, "{sum:?}");
+}
diff --git a/crates/phys_collision/src/narrow/axes.rs b/crates/phys_collision/src/narrow/axes.rs
new file mode 100644
index 0000000..b3e24bc
--- /dev/null
+++ b/crates/phys_collision/src/narrow/axes.rs
@@ -0,0 +1,555 @@
+//! The separating axes (`docs/spec/MATH.md` 6.4): the direction in which two cores overlap least.
+//!
+//! Two convex bodies are apart if there is a direction along which one is before the other. For two
+//! polytopes it is enough to try the normals of the faces of both, and for each edge of the one with
+//! each edge of the other the direction square to both. The least overlap of these is the depth of
+//! the pair: the origin is inside the polytope `A - B`, whose faces are made of just these pairs of
+//! features, and the nearest face is the nearest way out.
+//!
+//! - [`boxes`]: two boxes, 15 axes in closed form (S. Gottschalk's test; C. Ericson, "Real-Time
+//!   Collision Detection", 2005, 4.4.1, has the table). Written here from the matrix of the two
+//!   rotations.
+//! - [`polytopes`]: every axis of two polytopes. It is slow with many corners. It answers where the
+//!   expanding polytope cannot (`MATH.md` 6.8), and it is what the tests compare that with.
+//! - [`round_core`]: a point or a segment against a polytope, for a sphere or a capsule whose core
+//!   is in it.
+//!
+//! **Which pairs of edges make a face of `A - B`** (D. Gregorius, "The Separating Axis Test between
+//! Convex Polyhedra", GDC 2013; VERIFIED in Phase 6, no code taken). The outward directions that an
+//! edge holds out as its highest feature form an arc on the unit sphere, from the normal of its one
+//! face to that of the other. A pair makes a face where the arc of the one crosses the arc of the
+//! other, turned round. The signs below are worked out here: with `n0 x n1` along the edge `e` for
+//! the two faces of each edge (`faces.rs`), the direction `eA x eB` is in the arc of A if
+//! `n0 . eB > 0 > n1 . eB`, and in the turned arc of B if `m0 . eA > 0 > m1 . eA`; the opposite
+//! direction is, if all four signs are the other way.
+
+use super::pair::{Between, Core, Pair};
+use crate::faces::Faces;
+use crate::hull::{MAX_HULL_CORNERS, MAX_HULL_TRIANGLES};
+use crate::vector::{AXES, V3, ZERO, cross, dot, negated, scaled, smaller, sub};
+
+/// `PARALLEL_EPS` of `MATH.md` 1: two edges are parallel if the square of the sine of the angle
+/// between them is less. Then a face has the same normal, to rounding.
+const PARALLEL_EPS: f64 = 1.0e-12;
+
+/// A number times this is below what rounding can make of it over a sine.
+const NOT_MORE: f64 = 1.0 - 1.0e-12;
+
+/// A direction, and how far the cores overlap along it.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub(super) struct Axis {
+    /// Unit length, axes of A, from A to B.
+    pub(super) normal: V3,
+    /// How far B has to go along the normal until no point of its core is before one of A's. Below
+    /// zero: the cores are apart, by that much or more.
+    pub(super) depth: f64,
+}
+
+/// The least of the axes of both kinds.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub(super) struct Axes {
+    pub(super) face: Axis,
+    /// Only if it is less than the face's.
+    pub(super) edges: Option<Axis>,
+}
+
+impl Axes {
+    pub(super) fn least(&self) -> Axis {
+        self.edges.unwrap_or(self.face)
+    }
+}
+
+/// The least so far. A later one has to be less, so ties go to the lower feature index.
+struct Least(Axis);
+
+impl Least {
+    fn new() -> Least {
+        Least(Axis {
+            normal: AXES[0],
+            depth: f64::INFINITY,
+        })
+    }
+
+    #[inline]
+    fn take(&mut self, depth: f64, normal: impl FnOnce() -> V3) {
+        if depth < self.0.depth {
+            self.0 = Axis {
+                normal: normal(),
+                depth,
+            };
+        }
+    }
+}
+
+/// Two boxes with these half sides. `C = between.rows` has the cosines of the angles between their
+/// axes, and every length along every axis is a sum of its entries. If a face parts them by more than
+/// `enough`, the edges are not asked.
+pub(super) fn boxes(between: &Between, a: V3, b: V3, enough: f64) -> Axes {
+    let c = &between.rows;
+    let t = between.shift;
+    let abs = c.map(|row| row.map(f64::abs));
+    let signed = |v: V3, along: f64| if along < 0.0 { negated(v) } else { v };
+    let column = |j: usize| [c[0][j], c[1][j], c[2][j]];
+
+    let mut face = Least::new();
+    for i in 0..3 {
+        let depth = a[i] + dot(abs[i], b) - t[i].abs();
+        face.take(depth, || signed(AXES[i], t[i]));
+    }
+    for j in 0..3 {
+        let way = dot(t, column(j));
+        let reach = a[0] * abs[0][j] + a[1] * abs[1][j] + a[2] * abs[2][j];
+        face.take(b[j] + reach - way.abs(), || signed(column(j), way));
+    }
+    if face.0.depth < -enough {
+        return Axes {
+            face: face.0,
+            edges: None,
+        };
+    }
+
+    let mut edges = Least(face.0);
+    for i in 0..3 {
+        let (i1, i2) = ((i + 1) % 3, (i + 2) % 3);
+        for j in 0..3 {
+            let (j1, j2) = ((j + 1) % 3, (j + 2) % 3);
+            // `A_i x B_j` has no part along `A_i`; `c[i2][j]` and `c[i1][j]` are the other two, so
+            // this is the square of the sine without a difference of two nearly equal numbers.
+            let square = c[i1][j] * c[i1][j] + c[i2][j] * c[i2][j];
+            if square < PARALLEL_EPS {
+                continue;
+            }
+            let way = t[i2] * c[i1][j] - t[i1] * c[i2][j];
+            let reach =
+                a[i1] * abs[i2][j] + a[i2] * abs[i1][j] + b[j1] * abs[i][j2] + b[j2] * abs[i][j1];
+            let long = reach - way.abs();
+            // `size` is a sine, so the depth is not less than this. Most pairs of edges are out by it,
+            // without the root and the division.
+            if long > 0.0 && long * NOT_MORE >= edges.0.depth {
+                continue;
+            }
+            let size = square.sqrt();
+            edges.take(long / size, || {
+                let mut axis = ZERO;
+                axis[i1] = -c[i2][j] / size;
+                axis[i2] = c[i1][j] / size;
+                signed(axis, way)
+            });
+        }
+    }
+    Axes {
+        face: face.0,
+        edges: (edges.0.depth < face.0.depth).then_some(edges.0),
+    }
+}
+
+/// Two polytopes, every axis.
+pub(super) fn polytopes(pair: &Pair, faces_a: &Faces, faces_b: &Faces) -> Axes {
+    let (a, b) = (&pair.a.core, &pair.b.core);
+    let mut placed = [ZERO; MAX_HULL_CORNERS];
+    for (index, corner) in placed.iter_mut().enumerate().take(b.corner_count().into()) {
+        *corner = pair.between.place(b.corner(index as u8));
+    }
+    let of_b = &placed[..usize::from(b.corner_count())];
+    let mut normals_b = [ZERO; MAX_HULL_TRIANGLES];
+    for (turned, normal) in normals_b.iter_mut().zip(faces_b.normals()) {
+        *turned = pair.between.turn(*normal);
+    }
+
+    let mut face = Least::new();
+    for (f, normal) in faces_a.normals().iter().enumerate() {
+        let near = of_b
+            .iter()
+            .fold(f64::INFINITY, |near, p| smaller(near, dot(*normal, *p)));
+        face.take(a.face_reach(f) - near, || *normal);
+    }
+    let count_b = faces_b.normals().len();
+    for (f, outward) in normals_b.iter().enumerate().take(count_b) {
+        let normal = negated(*outward);
+        let far = dot(normal, a.corner(a.support(normal)));
+        let near = dot(normal, pair.between.shift) - b.face_reach(f);
+        face.take(far - near, || normal);
+    }
+
+    let mut edges = Least(face.0);
+    for edge_a in faces_a.edges() {
+        let [p, q] = edge_a.ends.map(|k| a.corner(k));
+        let along_a = sub(q, p);
+        let [n0, n1] = edge_a.faces.map(|f| faces_a.normals()[usize::from(f)]);
+        for edge_b in faces_b.edges() {
+            let [m0, m1] = edge_b
+                .faces
+                .map(|f| dot(normals_b[usize::from(f)], along_a));
+            if m0 * m1 >= 0.0 {
+                continue;
+            }
+            let [r, s] = edge_b.ends.map(|k| of_b[usize::from(k)]);
+            let along_b = sub(s, r);
+            let (d0, d1) = (dot(n0, along_b), dot(n1, along_b));
+            if d0 * d1 >= 0.0 || d0 * m0 <= 0.0 {
+                continue;
+            }
+            let across = cross(along_a, along_b);
+            let square = dot(across, across);
+            if square < PARALLEL_EPS * dot(along_a, along_a) * dot(along_b, along_b) {
+                continue;
+            }
+            let normal = scaled(across, if d0 > 0.0 { 1.0 } else { -1.0 } / square.sqrt());
+            // The edges are the highest features along the normal, so this is the overlap, but for
+            // what the flat faces lost by being flat. No corner can make it less, so the corners are
+            // asked only where it would be the least.
+            if dot(normal, sub(p, r)) < edges.0.depth {
+                edges.take(pair.overlap(normal), || normal);
+            }
+        }
+    }
+    Axes {
+        face: face.0,
+        edges: (edges.0.depth < face.0.depth).then_some(edges.0),
+    }
+}
+
+/// A point or a segment, one of the two cores, against the box or hull that is the other. `None` if
+/// the pair is not of that kind.
+pub(super) fn round_core(pair: &Pair) -> Option<Axis> {
+    let between = &pair.between;
+    // In the frame of the polytope: the middle of the segment, and its half as a vector.
+    let (solid, faces, middle, half) = if let Some(faces) = pair.b.core.faces() {
+        let middle = between.turn_back(negated(between.shift));
+        let half = between.turn_back([0.0, half_length(&pair.a.core)?, 0.0]);
+        (&pair.b.core, faces, middle, half)
+    } else {
+        let half = between.turn([0.0, half_length(&pair.b.core)?, 0.0]);
+        (&pair.a.core, pair.a.core.faces()?, between.shift, half)
+    };
+    let mut least = Least::new();
+    for (f, normal) in faces.normals().iter().enumerate() {
+        let near = dot(*normal, middle) - dot(*normal, half).abs();
+        least.take(solid.face_reach(f) - near, || *normal);
+    }
+    for edge in faces.edges() {
+        let [n0, n1] = edge.faces.map(|f| faces.normals()[usize::from(f)]);
+        // The segment holds out the whole great circle square to it. The arc crosses it if its ends
+        // are on two sides.
+        let (d0, d1) = (dot(n0, half), dot(n1, half));
+        if d0 * d1 >= 0.0 {
+            continue;
+        }
+        let [p, q] = edge.ends.map(|k| solid.corner(k));
+        let way = sub(q, p);
+        let across = cross(way, half);
+        let square = dot(across, across);
+        if square < PARALLEL_EPS * dot(way, way) * dot(half, half) {
+            continue;
+        }
+        // `e x s` is in the arc if `n0 . s > 0 > n1 . s`, as above.
+        let normal = scaled(across, if d0 > 0.0 { 1.0 } else { -1.0 } / square.sqrt());
+        if dot(normal, sub(p, middle)) < least.0.depth {
+            let far = dot(normal, solid.corner(solid.support(normal)));
+            least.take(far - dot(normal, middle), || normal);
+        }
+    }
+    // Out of the polytope is from A to B if the polytope is A.
+    let Axis { normal, depth } = least.0;
+    let normal = if pair.b.core.faces().is_some() {
+        negated(between.turn(normal))
+    } else {
+        normal
+    };
+    Some(Axis { normal, depth })
+}
+
+fn half_length(core: &Core) -> Option<f64> {
+    match core {
+        Core::Point => Some(0.0),
+        Core::Segment(half) => Some(*half),
+        Core::Box(_) | Core::Hull(_) => None,
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::hull::HullAsset;
+    use crate::narrow::oracle::{least_overlap, pair};
+    use crate::shape::Geometry;
+    use crate::testing::{KINDS, Rng, Two};
+    use crate::vector::{add, along, larger, length, unit};
+    use phys_math::Vec3;
+
+    /// Two shapes with their centres near each other, or with a small overlap or gap.
+    fn placed(rng: &mut Rng, kinds: [usize; 2], case: usize) -> Two {
+        let sizes = [0, 1].map(|_| rng.size(0.05, 5.0));
+        let mut two = rng.two(kinds, sizes, [0.3, 0.02][case % 2], ZERO);
+        let small = smaller(sizes[0], sizes[1]);
+        let way = if case.is_multiple_of(3) {
+            scaled(rng.unit(), small * rng.range(0.0, 0.5))
+        } else {
+            let n = rng.unit();
+            scaled(n, pair(&two).overlap(n) - small * rng.range(-0.02, 0.4))
+        };
+        two.b.frame.origin = two.a.frame.turn(way);
+        two
+    }
+
+    fn check(pair: &Pair, found: Axis, rng: &mut Rng, at: &str) {
+        // The planes of flat faces are off by some 4e-7 of the size; those of boxes are not.
+        let room = match (&pair.a.core, &pair.b.core) {
+            (Core::Hull(_), _) | (_, Core::Hull(_)) => 1e-5 * pair.size,
+            _ => 1e-9 * pair.size,
+        };
+        let bad = |what: &str| -> ! { panic!("{at}: {what}\n{found:?}\n{pair:?}") };
+        if (length(found.normal) - 1.0).abs() > 1e-12 {
+            bad("the normal has not length 1");
+        }
+        if (pair.overlap(found.normal) - found.depth).abs() > 1e-12 * pair.size {
+            bad("not the overlap along the normal");
+        }
+        // Where the cores are apart, one of the faces of `A - B` shows it, and an axis that is none
+        // of these faces may show a wider gap. Two boxes try all of them.
+        let least = least_overlap(pair);
+        let two_boxes = matches!((&pair.a.core, &pair.b.core), (Core::Box(_), Core::Box(_)));
+        if least > 0.0 || two_boxes {
+            if (found.depth - least).abs() > room {
+                bad(&format!("the least of all axes is {least}"));
+            }
+        } else if found.depth > room {
+            bad(&format!("an overlap, and an axis parts them by {}", -least));
+        }
+        // And if they overlap, it is the least of all directions, not only of these.
+        if least > 0.0 {
+            for k in 0..200 {
+                let near = add(found.normal, scaled(rng.unit(), [1.0, 1e-2][k % 2]));
+                let n = [rng.unit(), unit(near).unwrap_or(found.normal)][k % 2];
+                if pair.overlap(n) < found.depth - room {
+                    bad(&format!("less along {n:?}"));
+                }
+            }
+        }
+    }
+
+    #[test]
+    fn two_boxes_against_every_axis() {
+        let mut rng = Rng(621);
+        let mut by_edges = 0;
+        for case in 0..4_000 {
+            let two = placed(&mut rng, [2, 2], case);
+            let pair = pair(&two);
+            let (Core::Box(a), Core::Box(b)) = (pair.a.core, pair.b.core) else {
+                panic!("two boxes")
+            };
+            let found = boxes(&pair.between, a, b, f64::INFINITY);
+            by_edges += usize::from(found.edges.is_some());
+            let at = format!("case {case}");
+            check(&pair, found.least(), &mut rng, &at);
+            let slow = polytopes(
+                &pair,
+                pair.a.core.faces().unwrap(),
+                pair.b.core.faces().unwrap(),
+            );
+            for (one, other) in [(found.face, slow.face), 
[CUT: the diff is longer than this file allows.]
````
