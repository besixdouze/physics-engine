# Source diff

````diff
diff --git a/.github/workflows/ci.yml b/.github/workflows/ci.yml
index 013d5bf..360ab38 100644
--- a/.github/workflows/ci.yml
+++ b/.github/workflows/ci.yml
@@ -2,10 +2,15 @@
 # self-test (docs/ROADMAP.md G2.5). The cargo commands are the ones in tools/gate/gate.json,
 # so CI and the gate measure the same thing.
 #
+# From Phase 3 (docs/ROADMAP.md G3.7 and E5; docs/spec/ACCEPTANCE.md AT-03-09; docs/DECISIONS.md
+# D-033): every system writes its state hashes to a file, in debug and in release, and the job
+# `hashes` fails unless all the files are the same, line by line. They are compared run
+# against run. No reference file of hashes is stored anywhere.
+#
 # Protected file (.github/workflows/** in tools/gate/gate.json). Once the user has locked it,
 # only the user changes it.
 #
-# Both actions are pinned to a full commit hash, so a moved tag cannot change what runs.
+# Every action is pinned to a full commit hash, so a moved tag cannot change what runs.
 name: ci
 
 on:
@@ -61,6 +66,17 @@ jobs:
       - name: Tests (release)
         run: cargo test --workspace --release --locked --no-fail-fast
 
+      # The test at_03_09_same_hashes_run_against_run wrote one file in each of the two test
+      # steps above (acceptance/tests/p03_determinism.rs). The step runs after a failure too,
+      # and fails if there is no file: a system that wrote no hashes must not look complete.
+      - name: Upload the state hashes
+        if: always()
+        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
+        with:
+          name: p03-hashes-${{ matrix.os }}
+          path: target/tmp/p03-hashes-*.txt
+          if-no-files-found: error
+
       - name: Build for wasm32
         run: cargo build -p phys_wasm --target wasm32-unknown-unknown --locked
 
@@ -71,3 +87,111 @@ jobs:
 
       - name: Gate self-test
         run: python tools/gate/selftest.py
+
+  # Gate items G3.7 and E5. Runs also when a `checks` job failed or was cancelled, so that a
+  # missing system is named and fails the job, and is never passed over in silence.
+  hashes:
+    name: state hashes equal on every platform
+    needs: checks
+    if: always()
+    runs-on: ubuntu-latest
+    timeout-minutes: 10
+    steps:
+      - name: Download the hash files of every system
+        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
+        with:
+          pattern: p03-hashes-*
+          path: hashes
+          merge-multiple: true
+
+      - name: Set up Python
+        if: always()
+        uses: actions/setup-python@6d4fd22b20465ccc0f7354476588e8df7c9ca0e0 # v7.1.0
+        with:
+          python-version: "3.15"
+
+      # The whole rule is here, in a locked file. A file that is missing, empty or different
+      # fails the job. The lines that all systems agree on are printed in full.
+      - name: Compare the hash files
+        if: always()
+        shell: python
+        run: |
+          import pathlib
+          import sys
+
+          SYSTEMS = ["windows-x86_64", "linux-x86_64", "macos-aarch64"]
+          BUILDS = ["debug", "release"]
+          EXPECTED = [f"p03-hashes-{system}-{build}.txt" for system in SYSTEMS for build in BUILDS]
+          # AT-03-09 names four platforms. This workflow builds wasm32 and has no test runner for it.
+          NOT_RUN = ["wasm32, debug and release: built by the checks job, never run (no test runner in CI)"]
+          FIRST_LINE = "p03-hashes format 1"
+
+          folder = pathlib.Path("hashes")
+          found = {}
+          if folder.is_dir():
+              for path in sorted(folder.glob("p03-hashes-*.txt")):
+                  found[path.name] = path.read_bytes()
+
+          print("State hashes of every system and build, compared run against run.")
+          print("There is no stored reference: a file is compared only with the other files of this run.")
+          print()
+          problems = []
+          for name in EXPECTED:
+              if name in found:
+                  print(f"  present     {name}  ({len(found[name])} bytes)")
+              else:
+                  print(f"  MISSING     {name}")
+                  problems.append(f"{name} is missing: that system or build wrote no hashes in this run")
+          for name in found:
+              if name not in EXPECTED:
+                  print(f"  unexpected  {name}  (compared with the others; the list in this job is out of date)")
+          for line in NOT_RUN:
+              print(f"  NOT RUN     {line}")
+          print()
+
+          texts = {}
+          for name, data in found.items():
+              try:
+                  text = data.decode("ascii")
+              except UnicodeDecodeError:
+                  problems.append(f"{name} is not plain text")
+                  continue
+              lines = text.split("\n")
+              if "\r" in text or not text.endswith("\n") or lines[0] != FIRST_LINE:
+                  problems.append(f"{name} is not in the expected form (first line '{FIRST_LINE}', lines end with LF)")
+                  continue
+              hashes = [line for line in lines[1:-1] if " hash=" in line or " all=" in line]
+              if not hashes or len(hashes) != len(lines) - 2:
+                  problems.append(f"{name} holds {len(hashes)} hash lines in {len(lines) - 2} lines: nothing to compare")
+                  continue
+              texts[name] = lines[:-1]
+
+          names = list(texts)
+          if len(names) < 2:
+              problems.append(f"{len(names)} usable file(s): a comparison needs at least two")
+          for name in names[1:]:
+              first, other = texts[names[0]], texts[name]
+              if first == other:
+                  print(f"  identical   {name}  and  {names[0]}  ({len(other)} lines)")
+                  continue
+              different = [k for k in range(min(len(first), len(other))) if first[k] != other[k]]
+              print(f"  DIFFERENT   {name}  and  {names[0]}: {len(first)} and {len(other)} lines, {len(different)} lines differ")
+              for k in different[:10]:
+                  print(f"    line {k + 1}")
+                  print(f"      {names[0]}: {first[k]}")
+                  print(f"      {name}: {other[k]}")
+              problems.append(f"{name} differs from {names[0]}")
+          print()
+
+          if names:
+              print(f"The lines of {names[0]}:")
+              for line in texts[names[0]]:
+                  print(f"  {line}")
+              print()
+
+          if problems:
+              print("FAILED:")
+              for problem in problems:
+                  print(f"  - {problem}")
+              sys.exit(1)
+          print(f"OK: {len(names)} files, {len(texts[names[0]])} lines each, identical line by line.")
diff --git a/Cargo.toml b/Cargo.toml
index 045fd87..5f3696c 100644
--- a/Cargo.toml
+++ b/Cargo.toml
@@ -3,6 +3,9 @@
 # tools/comparison is NOT a member. It is a separate Cargo workspace, the only place where
 # other physics engines may appear (BRIEF section 11), and it never ships. The folder does
 # not exist yet; the "exclude" line keeps it out from the day it does.
+#
+# tools/bench is a member since Phase 3 (docs/DECISIONS.md D-033, point 15): the plain
+# benchmark runner. It uses engine crates only, no third-party crate, and never ships.
 [workspace]
 resolver = "3"
 members = [
@@ -14,6 +17,7 @@ members = [
     "crates/phys_ffi",
     "crates/phys_wasm",
     "acceptance",
+    "tools/bench",
 ]
 exclude = ["tools/comparison"]
 
diff --git a/README.md b/README.md
index 7feeb49..1e01ba2 100644
--- a/README.md
+++ b/README.md
@@ -3,19 +3,135 @@
 A 3D rigid-body physics engine, written from scratch in Rust, for developers of co-op games.
 Unity comes first, Unreal later.
 
-> **Status: planning. There is no engine yet.** Nothing under "Planned" works today.
+> **Status: early. Bodies move, and nothing collides yet.** There is no Unity package and
+> nothing to install. Nothing under "Planned" works today.
 
 ## What exists today
 
-The project brief, the roadmap, the development rules and the scripts that check each
-development run. There is no engine code.
+The project brief, the roadmap, the development rules, the pinned toolchain, the lint list,
+CI on Windows, Linux and macOS, and the scripts that check each development run (roadmap
+phases 0 to 2, approved).
+
+## Built in phase 3, not yet through its gate
+
+Phase 3 is built and its tests pass. A second reviewer has reviewed it
+(`docs/phases/phase-03/P03-gate-REVIEW.md`) and its findings were fixed on 2026-12-13. Its
+approval has not happened, so it is listed here and not above.
+
+Every item names the test that shows it, and says what that test measures.
+- A name that starts with `at_` is a locked acceptance test in `acceptance/tests/`. Run
+  them with `cargo test -p phys_acceptance --locked` (and the same with `--release`).
+- A name with a crate in front of it is a unit test inside that crate. Run those with
+  `cargo test -p <crate> --locked`.
+- Every test draws its inputs from fixed seeds. A limit below holds for those inputs.
+
+**There is no collision detection.** Bodies pass through each other and through the ground.
+There are no contacts, no joints and no sleeping rules. What exists is the layer under them:
+
+- **Math types** `Vec3`, `Quat`, `Mat3` (crate `phys_math`), measured in units in the last
+  place of an `f32` (`at_03_03_quaternion_and_matrix_helpers`):
+  - a result that is a sum of products (quaternion times quaternion, matrix times matrix,
+    matrix times vector, `dot`, `cross`): within 4 units of **the largest term of its sum**;
+  - a vector rotated by a unit quaternion: within 8 units of the vector's largest
+    component; a quaternion turned by an angular velocity: within 8 units of 1;
+  - a length and a normalised quaternion: within 4 units of the result.
+  - **Limit:** where the terms of a sum cancel, the result can be many units in the last
+    place away from the exact value: 8 to 32,768 in the unit test `phys_math`
+    `types::tests::a_dot_product_that_cancels_is_the_f64_sum_rounded_once`.
+- **One math module for the simulation** (`phys_math::det`): `sin`, `cos`, `tan`, `asin`,
+  `acos`, `atan`, `atan2`, `exp`, `ln`, `sqrt`, `min`, `max`, `clamp`.
+  - Written with `+ - * /` and bit operations, plus the language's `sqrt`. The lint list
+    that every development run is checked with refuses the standard library's other math
+    functions in the engine's core crates.
+  - `sin` to `ln`: within 2 units in the last place of the true value, which the test
+    computes in double precision, at 100,000 seeded inputs over each function's domain
+    for each seed (`at_03_03_sin_cos_tan_within_2_ulp`,
+    `at_03_03_inverse_exp_ln_sqrt_within_their_ulp`). `sqrt` is the correctly rounded root
+    (the second of these tests).
+  - `min`, `max` and `clamp` follow one written rule for zeros of either sign and for
+    values that are not numbers (`at_03_03_min_max_clamp_follow_the_one_rule`).
+- **Mass, centre of mass and the full inertia tensor** of a sphere, a box, a capsule, a
+  convex hull and a body made of several shapes, from each shape's density. The mass, the
+  centre and the three principal moments are within 1 part in 10,000 of a double-precision
+  reference, and a principal axis within 0.01 rad where its moment differs from the other
+  two by more than 1% (`at_03_02_sphere_box_capsule_closed_forms`,
+  `at_03_02_hull_and_compound_against_two_oracles`,
+  `at_03_02_compound_without_a_destroyed_part`). A convex hull has at most 64 corners,
+  counted on the hull and not on the points given (`at_03_12_bad_numbers_are_refused`).
+  **Limit:** a body's mass comes only from its shapes. A mass set directly on a body is
+  planned (see "Planned").
+- **Bodies that move** (crate `phys_world`), at a fixed timestep.
+  - Free fall follows the formula of the integrator (semi-implicit Euler) at 30, 60, 120
+    and 240 ticks per second (`at_03_01_free_fall_matches_the_integrator`). **Limit:**
+    that formula is below the exact parabola by `g h t / 2`, with `h` the length of a
+    substep: about 2 cm after 1 s at 60 ticks per second with four substeps
+    (`docs/spec/MATH.md` 3.1).
+  - Free rotation with the full inertia tensor. A body spun about its middle axis flips
+    over when a double-precision reference says, within 2% of the interval at 60 ticks per
+    second, 1% at 120 and 0.5% at 240, each with one substep
+    (`at_03_04_intermediate_axis_flip`). A free body
+    keeps its energy within 0.5% and its angular momentum within 0.1% in size and 0.1
+    degree in direction (`at_03_05_free_rotation_keeps_energy_and_momentum`). The angle
+    turned in a step of `h` seconds at `w` radians per second is off by at most
+    `(w h)^2 / 10` of itself plus 0.0001 rad (`at_03_06_orientation_update_accuracy`).
+  - Forces, torques and impulses on dynamic bodies (`at_03_11_forces_and_impulses`,
+    `at_03_11_force_at_a_point_and_torque_turn_the_body`). **Limit:** a dynamic body with
+    no shape has no mass. Gravity moves it; a force, a torque or an impulse on it returns
+    the error `Unsupported` and changes nothing (unit test `phys_world`
+    `world::tests::a_push_on_a_dynamic_body_with_no_mass_is_refused_and_stores_nothing`).
+  - Damping (`at_03_13_damping_is_what_the_document_says`).
+  - A kinematic body moves at the velocity it was given, and gravity and damping do not
+    act on it; a static body does not move. **No locked test checks these two yet.** The
+    unit tests `phys_dynamics`
+    `integrate::tests::a_kinematic_body_moves_at_the_velocity_it_has` and `phys_world`
+    `world::tests::a_step_is_semi_implicit_free_fall_for_what_is_simulated` do.
+- **A fixed-step helper** (`FixedStep`) that turns frame times into whole ticks. Over 600
+  ticks, every tick gives the same state hash at 30, 60 and 144 frames per second and with
+  uneven frames (`at_03_07_fixed_step_accumulator`).
+- **Saving and restoring the state**: a state hash, a portable image of the world, and a
+  snapshot for rollback. A world that is restored and stepped again gives the same hashes as
+  the first time (`at_03_08_replay_after_restore_gives_the_same_hashes`,
+  `at_03_08_rollback_with_pending_forces_replays_bit_for_bit`,
+  `at_03_08_hash_covers_every_field_of_the_schema`). A rollback restore also removes the
+  shape assets (convex hulls) registered after the save, so the hash after it is the hash
+  at the save; the game registers such an asset again if it still needs it (unit test
+  `phys_world` `state::tests::a_restore_removes_the_assets_registered_after_the_save`).
+- **Same input, same bits, on the systems that were compared.** The test
+  `at_03_09_same_hashes_run_against_run` writes 661 lines of hashes over math results and
+  scene states. The CI job `hashes` compares the files of Windows (x86_64), Linux (x86_64)
+  and macOS (arm64), each in a debug and a release build: all six were identical in CI run
+  49194628139, on commit f4cbe34 (the code with the fixes of 2026-12-13). **Limits:** these
+  are scenes without contacts and the inputs the test draws; wasm32 is built and never
+  run; no other system or processor was compared.
+- **Bad input is refused, not stored.** A value that is not a number, a negative radius, a
+  point set with no volume: the call returns an error and the world's state hash is
+  unchanged (`at_03_12_bad_numbers_are_refused`). The function that computes the mass of a
+  closed triangle mesh refuses a mesh whose triangles face inward
+  (`at_03_02_inward_winding_is_refused`). A step whose result leaves the range of numbers
+  stops the world with an error instead of going on with broken values
+  (`at_03_12_non_finite_state_poisons_the_world`).
+- **No memory is allocated inside a step**, from the first step of a world on, over 1,010
+  ticks of worlds whose bodies are added and removed between steps
+  (`at_03_10_no_heap_allocation_in_step`).
+
+**Measured on one PC** (`docs/benchmarks/BENCHMARKS.md`, section 7; Ryzen 5 5600X, one
+thread, release build; on 2026-12-11, at commit c4ef6c2): a step of 1,000 moving bodies
+with four substeps takes 0.42 ms (median). At 1,000 bodies, saving a rollback snapshot
+takes 0.053 ms and restoring one 0.042 ms, for 252,088 bytes; the state hash takes
+0.22 ms. These bodies do not collide, so the numbers say nothing about a scene with
+contacts. The restore has changed since the measurement (it now also removes assets
+registered after the save) and was not measured again.
 
 ## Planned (not built)
 
-- Spheres, boxes, capsules and convex hulls, plus static triangle meshes for levels
-- A fixed-step simulation designed to give identical results from identical inputs, with the
-  tested platforms listed
-- Saving and restoring the physics state for rollback, and session record and replay
+- Collision between spheres, boxes, capsules and convex hulls, plus static triangle meshes
+  for levels
+- Contacts, friction, stacking, joints, sleeping, fast-moving bodies
+- A mass set directly on a body, with or without shapes (as Unity's `Rigidbody.mass`).
+  Today a body's mass comes only from its shapes and their densities
+- Identical results from identical inputs across the tested platforms, with the platforms
+  listed
+- Session record and replay
 - Grab, carry, rope and ragdoll tools for co-op games
 - A Unity package (Windows first) built on a C interface; Unreal later
 - A desktop viewer and a smaller web preview
@@ -27,8 +143,9 @@ the simulation. Your game decides what to send, show and play.
 
 ## Install and use
 
-There is nothing to install yet. This section will be written with the first Unity version
-(roadmap phase 11) and tested by following it in a new project.
+There is nothing to install yet. The Rust crates are not published. This section will be
+written with the first Unity version (roadmap phase 11) and tested by following it in a new
+project.
 
 ## Rules for this file
 
diff --git a/acceptance/tests/p03_alloc.rs b/acceptance/tests/p03_alloc.rs
new file mode 100644
index 0000000..7775760
--- /dev/null
+++ b/acceptance/tests/p03_alloc.rs
@@ -0,0 +1,337 @@
+//! AT-03-10: no heap allocation in `World::step()` (gate item E6).
+//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 3.
+//!
+//! This file is a test binary of its own with one test in it, because it replaces the
+//! global allocator and counts for the whole process: an allocation by any thread while a
+//! step runs is counted, so a worker thread of a later phase cannot hide one. Nothing else
+//! runs in this process while the test does.
+//!
+//! Tolerance: none. "Reason: the requirement is zero (BRIEF section 8)."
+//!
+//! Changed in the plan fix run 3 of 2026-12-10 (second test review, finding M1; the
+//! user's decision, `docs/DECISIONS.md` D-036): "the measured scenes add and remove bodies
+//! between steps, the first step is measured too, and a buffer held by the world or behind
+//! a lazy static that grows inside step() must fail."
+//! - Every step of every world is counted, from its first. A world is ready when
+//!   `World::new` returns. ACCEPTANCE.md's "10 warm-up ticks" are still stepped first and
+//!   reported on their own, and they are held to zero like the 1,000 after them.
+//! - Between steps the test adds guest bodies to every scene's world and removes them
+//!   (`scenes::Guests`), so the number of bodies rises to what the world has room for,
+//!   falls and rises again. One more world, empty at the start with room for 300, lets
+//!   the number pass many doublings.
+//! - Three models of a step that keeps a buffer run on the same plan before the engine is
+//!   called: one sized when the world is made (must pass), one that starts empty and one
+//!   that starts with room for 16 (must fail).
+
+#[path = "support/p03.rs"]
+mod p03;
+
+use p03::rng::seeds;
+use p03::scenes::{self, Change};
+use phys_world::World;
+use std::alloc::{GlobalAlloc, Layout, System};
+use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
+
+/// AT-03-10: "10 warm-up ticks, then 1,000 measured". Both are counted (see the top of
+/// this file).
+const WARM_UP_TICKS: u64 = 10;
+const MEASURED_TICKS: u64 = 1000;
+/// What the lazy buffer of the review's fake had room for.
+const LAZY_ROOM: usize = 16;
+
+static WATCHING: AtomicBool = AtomicBool::new(false);
+static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
+static FREES: AtomicU64 = AtomicU64::new(0);
+static REALLOCATIONS: AtomicU64 = AtomicU64::new(0);
+
+/// The system allocator with three counters in front of it. It counts only while
+/// `WATCHING` is set, and it never allocates itself.
+struct Counting;
+
+fn note(counter: &AtomicU64) {
+    if WATCHING.load(Ordering::SeqCst) {
+        counter.fetch_add(1, Ordering::SeqCst);
+    }
+}
+
+// SAFETY: every call is passed on unchanged to the system allocator, which upholds the
+// contract of `GlobalAlloc`; the counters are atomics and do not allocate.
+unsafe impl GlobalAlloc for Counting {
+    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
+        note(&ALLOCATIONS);
+        // SAFETY: the caller's contract for `alloc` is the system allocator's.
+        unsafe { System.alloc(layout) }
+    }
+
+    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
+        note(&ALLOCATIONS);
+        // SAFETY: the caller's contract for `alloc_zeroed` is the system allocator's.
+        unsafe { System.alloc_zeroed(layout) }
+    }
+
+    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
+        note(&FREES);
+        // SAFETY: `ptr` came from this allocator, so from the system allocator, with `layout`.
+        unsafe { System.dealloc(ptr, layout) }
+    }
+
+    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
+        note(&REALLOCATIONS);
+        // SAFETY: `ptr` came from the system allocator with `layout`; the caller upholds the rest.
+        unsafe { System.realloc(ptr, layout, new_size) }
+    }
+}
+
+#[global_allocator]
+static GLOBAL: Counting = Counting;
+
+/// Allocations, frees and reallocations counted so far.
+fn counted() -> [u64; 3] {
+    [
+        ALLOCATIONS.load(Ordering::SeqCst),
+        FREES.load(Ordering::SeqCst),
+        REALLOCATIONS.load(Ordering::SeqCst),
+    ]
+}
+
+/// Runs `inside` with the counters on and returns what it added to them.
+fn watch<T>(inside: impl FnOnce() -> T) -> (T, [u64; 3]) {
+    let before = counted();
+    WATCHING.store(true, Ordering::SeqCst);
+    let value = inside();
+    WATCHING.store(false, Ordering::SeqCst);
+    let after = counted();
+    (
+        value,
+        [
+            after[0] - before[0],
+            after[1] - before[1],
+            after[2] - before[2],
+        ],
+    )
+}
+
+/// Where a model of a step gets the buffer that it fills with one entry for every body
+/// slot of its world.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+enum BufferModel {
+    /// Sized for the world's capacity when the world is made: what the engine has to do.
+    SizedAtStart,
+    /// Held by the world and empty at the start; the step that needs more room makes it
+    /// (the review's `fake_grow_scratch`).
+    GrowsFromEmpty,
+    /// Behind a lazy static with room for 16, in the case that is hardest to see: an
+    /// earlier world has already made it, so no step ever makes it (the review's
+    /// `fake_lazy_alloc`).
+    GrowsFromLazy,
+    /// A temporary buffer made and freed in every step.
+    FreshEveryStep,
+}
+
+/// Follows the guest plan of one scene with a model of a step, with no engine. Returns
+/// what the counter saw inside the model's steps, as `[warm-up ticks, measured ticks]`,
+/// and how many times the world was full of guests.
+///
+/// The model world has `own` body slots in use at the start. A body that comes takes a
+/// free slot if there is one and a new slot otherwise; a body that leaves frees its slot
+/// (`docs/spec/ARCHITECTURE.md` 4).
+fn model_counts(seed: u64, own: usize, room: usize, model: BufferModel) -> ([[u64; 3]; 2], usize) {
+    let mut plan = scenes::guest_plan(seed);
+    let (mut guests, mut slots, mut free, mut full) = (0usize, own, 0usize, 0usize);
+    let mut buffer: Vec<u64> = match model {
+        BufferModel::SizedAtStart => Vec::with_capacity(own + room),
+        BufferModel::GrowsFromEmpty | BufferModel::FreshEveryStep => Vec::new(),
+        BufferModel::GrowsFromLazy => Vec::with_capacity(LAZY_ROOM),
+    };
+    let mut totals = [[0u64; 3]; 2];
+    for tick in 0..WARM_UP_TICKS + MEASURED_TICKS {
+        match scenes::guest_change(&mut plan, guests, room) {
+            Change::Come(count) => {
+                for _ in 0..count {
+                    if free > 0 {
+                        free -= 1;
+                    } else {
+                        slots += 1;
+                    }
+                }
+                guests += count;
+            }
+            Change::Leave(places) => {
+                free += places.len();
+                guests -= places.len();
+            }
+            Change::Stay => {}
+        }
+        if room > 0 && guests == room {
+            full += 1;
+        }
+        let ((), counts) = watch(|| {
+            if model == BufferModel::FreshEveryStep {
+                let fresh: Vec<u64> = (0..slots as u64).collect();
+                std::hint::black_box(&fresh);
+            } else {
+                buffer.clear();
+                for slot in 0..slots as u64 {
+                    buffer.push(slot);
+                }
+                std::hint::black_box(&buffer);
+            }
+        });
+        let part = usize::from(tick >= WARM_UP_TICKS);
+        for k in 0..3 {
+            totals[part][k] += counts[k];
+        }
+    }
+    (totals, full)
+}
+
+const NOTHING: [[u64; 3]; 2] = [[0; 3]; 2];
+
+// Catches: a hidden `Vec` growth, a temporary `Vec`, `Box` or `String` made inside a step,
+// scratch buffers that are freed and made again every tick, work that a create or a
+// destroy between ticks leaves for the next step to allocate, a buffer that the first step
+// of a world makes, and a buffer (held by the world or behind a lazy static) that a step
+// makes larger when the world has more bodies than before.
+// Negative checks (N-oracle): a step wrapper that allocates once must be counted; a model
+// step with a buffer that starts empty, one whose buffer has room for 16, and one that
+// makes its buffer anew every step must each be counted on the plan the engine is run on.
+#[test]
+fn at_03_10_no_heap_allocation_in_step() {
+    // The counter itself, before any world exists. One allocation, kept: [1, 0, 0].
+    let (kept, counts) = watch(|| std::hint::black_box(Box::new(7u64)));
+    assert_eq!(
+        counts,
+        [1, 0, 0],
+        "N-oracle: a wrapper that allocates once is not counted as one allocation"
+    );
+    drop(kept);
+    // One allocation and its free: [1, 1, 0].
+    let ((), counts) = watch(|| drop(std::hint::black_box(vec![1u8, 2, 3])));
+    assert_eq!(
+        counts,
+        [1, 1, 0],
+        "N-oracle: an allocation and its free are not counted as one each"
+    );
+    // A buffer that grows: one reallocation.
+    let mut buffer: Vec<u64> = Vec::with_capacity(1);
+    buffer.push(1);
+    let ((), counts) = watch(|| std::hint::black_box(&mut buffer).push(2));
+    assert_eq!(
+        counts,
+        [0, 0, 1],
+        "N-oracle: a growing buffer is not counted as one reallocation"
+    );
+    // And nothing is counted when nothing allocates.
+    let (sum, counts) = watch(|| std::hint::black_box(buffer.iter().sum::<u64>()));
+    assert_eq!(
+        (sum, counts),
+        (3, [0, 0, 0]),
+        "the counter counts when nothing allocates"
+    );
+    println!(
+        "AT-03-10 N-oracle: one allocation, one free and one reallocation inside a wrapper are each counted"
+    );
+
+    // The models, on the guest plan of every scene and seed, before any world exists.
+    let mut full_houses = Vec::new();
+    for seed in seeds() {
+        for (name, own, room) in scenes::STEPPING {
+            let at = format!("{name}, seed {seed:#x}");
+            let (sized, full) = model_counts(seed, own, room, BufferModel::SizedAtStart);
+            assert_eq!(
+                sized, NOTHING,
+                "{at}: the model whose buffer is sized when the world is made is counted as allocating in a step, \
+                 so the rule cannot be met"
+            );
+            assert!(
+                full >= 2,
+                "{at}: the guests fill the world {full} times in {} ticks; the number of bodies must rise to the \
+                 room there is, fall and rise again",
+                WARM_UP_TICKS + MEASURED_TICKS
+            );
+            let (grown, _) = model_counts(seed, own, room, BufferModel::GrowsFromEmpty);
+            assert_ne!(
+                grown, NOTHING,
+                "N-oracle, {at}: a step that grows a buffer from empty is not counted"
+            );
+            let (fresh, _) = model_counts(seed, own, room, BufferModel::FreshEveryStep);
+            assert_ne!(
+                fresh, NOTHING,
+                "N-oracle, {at}: a step that makes a buffer anew every time is not counted"
+            );
+            // A buffer with room for 16 can only be seen to grow in a world of more than
+            // 16 bodies: the flight, the state world, and the world that only has guests.
+            if own + room > LAZY_ROOM {
+                let (lazy, _) = model_counts(seed, own, room, BufferModel::GrowsFromLazy);
+                assert_ne!(
+                    lazy, NOTHING,
+                    "N-oracle, {at}: a step that grows a buffer made earlier with room for {LAZY_ROOM} is not counted"
+                );
+            }
+            full_houses.push(full);
+        }
+        println!(
+            "AT-03-10 models, seed {seed:#x}: on the guest plans of {} scenes a buffer sized at the start is \
+             counted as nothing; one grown from empty, one made anew every step and (in worlds of more than \
+             {LAZY_ROOM} bodies) one grown from room for {LAZY_ROOM} are each counted",
+            scenes::STEPPING.len()
+        );
+    }
+
+    let mut full_houses = full_houses.into_iter();
+    for seed in seeds() {
+        // The plan does not depend on the rate, so both rates of a seed follow one plan.
+        let planned: Vec<usize> = full_houses.by_ref().take(scenes::STEPPING.len()).collect();
+        for rate in scenes::DEFAULT_RATES_HZ {
+            let worlds = scenes::stepping_scenes(seed, rate);
+            assert_eq!(
+                worlds.len(),
+                scenes::STEPPING.len(),
+                "stepping_scenes and STEPPING list different scenes"
+            );
+            for (index, ((name, mut scene), (listed, _, room))) in
+                worlds.into_iter().zip(scenes::STEPPING).enumerate()
+            {
+                assert_eq!(
+                    name, listed,
+                    "stepping_scenes and STEPPING are in different orders"
+                );
+                let mut guests = scenes::Guests::new(seed, room);
+                let mut totals = NOTHING;
+                let mut first_tick = None;
+                let mut tick = 0u64;
+                let mut counted_step = |world: &mut World| {
+                    // Guests come and go between two steps, outside the window.
+                    guests.between_steps(world);
+                    // Only the call itself is inside the window. The result is looked at
+                    // after it, because a panic message allocates.
+                    let (result, counts) = watch(|| world.step());
+                    result.expect("World::step failed on a valid world");
+                    tick += 1;
+                    if counts != [0, 0, 0] && first_tick.is_none() {
+                        first_tick = Some(tick);
+                    }
+                    let part = usize::from(tick > WARM_UP_TICKS);
+                    for k in 0..3 {
+                        totals[part][k] += counts[k];
+                    }
+                };
+                scenes::drive(
+                    scene.as_mut(),
+                    WARM_UP_TICKS + MEASURED_TICKS,
+                    &mut counted_step,
+                );
+                assert_eq!(
+                    guests.full_houses, planned[index],
+                    "{name} at {rate} Hz, seed {seed:#x}: the guests did not follow the plan the models ran on"
+                );
+                assert_eq!(
+                    totals, NOTHING,
+                    "{name} at {rate} Hz, seed {seed:#x}: [allocations, frees, reallocations] inside step(), in the \
+                     first {WARM_UP_TICKS} ticks of the world and in the {MEASURED_TICKS} after them, with up to \
+                     {room} guest bodies coming and going between steps; the first at tick {first_tick:?}"
+                );
+            }
+        }
+    }
+}
diff --git a/acceptance/tests/p03_determinism.rs b/acceptance/tests/p03_determinism.rs
new file mode 100644
index 0000000..66356fe
--- /dev/null
+++ b/acceptance/tests/p03_determinism.rs
@@ -0,0 +1,840 @@
+//! AT-03-09: one deterministic math module; the same hashes everywhere (gate items G3.7 and
+//! E5). `docs/spec/ACCEPTANCE.md`, section 3, Phase 3; `docs/DECISIONS.md` D-033.
+//!
+//! What this test does on one platform, in one build profile:
+//! 1. gives every function of the deterministic math module the seeded inputs of AT-03-03
+//!    (`support/p03_det_inputs.rs`) and the edge inputs (a NaN, the infinities, inputs
+//!    outside its domain), twice in the same process, and makes one hash line per function
+//!    from the bits of its results. No scene of Phase 3 calls `sin` or `atan2`, so without
+//!    these lines the module would not be compared between platforms at all (review
+//!    finding M2 of `docs/phases/phase-03/P03-test-REVIEW.md`; `docs/DECISIONS.md` D-034).
+//!    For an edge input the result is prescribed, and all 32 bits of every such result are
+//!    compared here, on this one platform: outside its domain a function returns one fixed
+//!    NaN (second test review, finding m4; the user's decision of 2026-12-10, D-036); at
+//!    an infinity, and for `ln` at a zero, it returns the exact result that IEEE 754 or the
+//!    limit gives, where there is one (the user's decision of 2026-12-10, D-037);
+//! 2. runs the scenes of AT-03-01, 04, 05 and 08 for 600 ticks at 60 Hz, three seeds each,
+//!    twice in the same process, and compares the two runs hash by hash;
+//! 3. runs each scene's own physical check, so that a wrong and repeatable result is not
+//!    called deterministic and left at that. For the math lines that check is AT-03-03,
+//!    which measures the same functions on the same inputs against the oracle;
+//! 4. writes the hashes as text lines to `target/tmp/p03-hashes-<os>-<arch>-<profile>.txt`
+//!    and, uncaptured, to standard output, so that the job's log shows them.
+//!
+//! What it cannot do alone: compare platforms. The CI job `hashes` takes the file of
+//! every platform and profile and fails unless they are the same, line by line. Nothing is
+//! compared with a stored value: there is no reference file, here or in CI ("Hashes are
+//! compared run against run and never against a stored value"). So `std` math inside the
+//! module passes this test on one computer; it is the job that catches it, and only once
+//! `docs/phases/phase-03/P03-ci.patch` is applied.
+//!
+//! wasm32 is one of the four platforms of AT-03-09 and CI has no test runner for it. The
+//! test and the CI job both say so in their output.
+//!
+//! A limit, stated: the generators of the scenes draw some of their numbers with
+//! `Rng::log_range`, which uses the platform's `f64` `ln` and `exp`. If two platforms
+//! rounded one of those differently, a scene would start from different numbers and its
+//! lines would differ for a reason that is the test's and not the engine's (INFERENCE; no
+//! such difference has been seen, since no two platforms have been compared yet). The
+//! inputs of the math lines use no library function at all.
+
+#[path = "support/p03.rs"]
+mod p03;
+
+use p03::det_inputs::{
+    DET_LINES_PER_SEED, DetFns, HALF_PI_BITS, OUTSIDE_NAN_BITS, PI_BITS, QUARTER_PI_BITS,
+    THREE_QUARTER_PI_BITS, check_edge, det_lines, edge_results, prescribed, quiet_nan,
+};
+use p03::num::fnv1a;
+use p03::rigid::{self, ConservationLimits, Model};
+use p03::rng::{Draw, Rng, seeds};
+use p03::scenes::{self, FallParams, FallScene, RotorScene, RotorSpec, Scene, StateScene};
+use p03::trig;
+use phys_math::det;
+use std::io::Write;
+
+// ---- Limits ------------------------------------------------------------------------------
+
+/// AT-03-09 itself has no tolerance: "this is the determinism claim itself".
+/// AT-03-09: "run for 600 ticks", "60 Hz".
+const TICKS: u64 = 600;
+const RATE_HZ: u32 = 60;
+/// A hash line is written for every 60th tick, and one more line holds the FNV-1a of all
+/// 601 hashes, so every tick counts and the log stays short.
+const LINE_EVERY: usize = 60;
+/// Scenes of each kind for each seed.
+const CASES_PER_KIND: usize = 4;
+/// Body counts of the AT-03-08 worlds, saved at tick 300 and replayed to tick 600.
+const STATE_BODIES: [usize; CASES_PER_KIND] = [1, 10, 50, 200];
+const STATE_SAVE_TICK: u64 = 300;
+
+/// The physical checks use the limits of their own tests at 60 Hz (`p03_motion.rs` gives
+/// the reasons). AT-03-04: 2% of the flip interval. AT-03-05: energy 0.5%, momentum size
+/// 0.1%, momentum direction 0.1 degree.
+const FLIP_TOL_60_HZ: f64 = 0.02;
+const FLIP_INTERVALS: usize = 4;
+const CONSERVATION: ConservationLimits = ConservationLimits {
+    energy: 0.005,
+    momentum_size: 0.001,
+    momentum_angle: 0.1 * std::f64::consts::PI / 180.0,
+};
+/// A flip scene is used if the reference model changes sign at least twice in the first
+/// nine tenths of the run. The last tenth is left out so that an engine within 2% of the
+/// model's timing shows the same sign changes before the run ends.
+const FLIP_WINDOW: f64 = 0.9;
+const CANDIDATE_SUBSTEPS: [u32; 4] = [1, 2, 4, 8];
+
+// ---- Scenes ------------------------------------------------------------------------------
+
+enum Kind {
+    Fall(FallParams),
+    /// A flip scene and the number of intervals its check covers.
+    Flip(RotorSpec, usize),
+    Spin(RotorSpec),
+    State(u64, usize),
+}
+
+struct Case {
+    name: &'static str,
+    seed: u64,
+    index: usize,
+    kind: Kind,
+}
+
+fn oracle_h(substeps: u32) -> f64 {
+    f64::from(scenes::expected_h(scenes::tick_nanos(RATE_HZ), substeps))
+}
+
+fn check_fall_model(p: &FallParams, substeps: u32) {
+    let case = scenes::fall_case(p, RATE_HZ, substeps, TICKS as u32);
+    if let Err(why) = rigid::fall_rule(
+        &rigid::fall_table(&case),
+        &rigid::fall_model_reference(&case),
+    ) {
+        panic!("the reference model fails the free-fall rule over {TICKS} ticks, {case:?}: {why}");
+    }
+}
+
+/// The scenes of one seed. Every reference model goes through its pass rule here, before
+/// any engine call.
+fn cases(seed: u64) -> Vec<Case> {
+    let mut out = Vec::new();
+    let mut rng = Rng::new(seed, 0x0309_0001);
+    for index in 0..CASES_PER_KIND {
+        let p = scenes::gen_fall(&mut Draw::new(&mut rng, 1000));
+        for substeps in CANDIDATE_SUBSTEPS {
+            check_fall_model(&p, substeps);
+        }
+        out.push(Case {
+            name: "at-03-01-free-fall",
+            seed,
+            index,
+            kind: Kind::Fall(p),
+        });
+    }
+
+    let h = oracle_h(1);
+    let mut flips = Vec::new();
+    while flips.len() < CASES_PER_KIND + CASES_PER_KIND / 2 {
+        let spec = scenes::gen_flip(&mut Draw::new(&mut rng, 1000));
+        let (rotor, start) = scenes::rotor_of(&spec, h, 1);
+        let states = rigid::run(&rotor, start, TICKS as usize, Model::Splitting);
+        let seconds = TICKS as f64 / f64::from(RATE_HZ);
+        let early = rigid::flip_times(&rotor, &start, &states)
+            .iter()
+            .filter(|t| **t < FLIP_WINDOW * seconds)
+            .count();
+        if early < 2 {
+            continue;
+        }
+        let intervals = (early - 1).min(FLIP_INTERVALS);
+        if let Err(why) = rigid::flip_rule(&rotor, &start, &states, FLIP_TOL_60_HZ, intervals) {
+            panic!("the reference model fails the flip rule, {spec:?}: {why}");
+        }
+        if let Err(why) = rigid::conservation_rule(&rotor, &start, &states, &CONSERVATION) {
+            panic!(
+                "the reference model fails the conservation rule over {TICKS} ticks, {spec:?}: {why}"
+            );
+        }
+        flips.push((spec, intervals));
+    }
+    let spins: Vec<RotorSpec> = flips
+        .split_off(CASES_PER_KIND)
+        .into_iter()
+        .map(|(spec, _)| spec)
+        .collect();
+    for (index, (spec, intervals)) in flips.into_iter().enumerate() {
+        out.push(Case {
+            name: "at-03-04-flip",
+            seed,
+            index,
+            kind: Kind::Flip(spec, intervals),
+        });
+    }
+
+    // AT-03-05: "as AT-03-04, plus symmetric tops and spheres".
+    let mut index = 0;
+    for spec in spins {
+        out.push(Case {
+            name: "at-03-05-rotation",
+            seed,
+            index,
+            kind: Kind::Spin(spec),
+        });
+        index += 1;
+    }
+    while index < CASES_PER_KIND {
+        let spec = scenes::gen_top(&mut Draw::new(&mut rng, 1000));
+        let (rotor, start) = scenes::rotor_of(&spec, h, 1);
+        let states = rigid::run(&rotor, start, TICKS as usize, Model::Splitting);
+        if let Err(why) = rigid::conservation_rule(&rotor, &start, &states, &CONSERVATION) {
+            panic!(
+                "the reference model fails the conservation rule over {TICKS} ticks, {spec:?}: {why}"
+            );
+        }
+        out.push(Case {
+            name: "at-03-05-rotation",
+            seed,
+            index,
+            kind: Kind::Spin(spec),
+        });
+        index += 1;
+    }
+
+    for (index, bodies) in STATE_BODIES.into_iter().enumerate() {
+        out.push(Case {
+            name: "at-03-08-state",
+            seed,
+            index,
+            kind: Kind::State(rng.next_u64(), bodies),
+        });
+    }
+    out
+}
+
+/// The hash at tick 0 and after each of the 600 ticks.
+fn run_hashed(scene: &mut dyn Scene) -> Vec<u64> {
+    let mut hashes = vec![scenes::hash_of(scene.world())];
+    for _ in 0..TICKS {
+        scenes::drive(scene, 1, &mut scenes::plain_step);
+        hashes.push(scenes::hash_of(scene.world()));
+    }
+    hashes
+}
+
+/// Runs one scene once: its hashes, and the verdict of its physical check.
+fn run_once(case: &Case, default_substeps: u32) -> (Vec<u64>, Result<(), String>) {
+    match &case.kind {
+        Kind::Fall(p) => {
+            if !CANDIDATE_SUBSTEPS.contains(&default_substeps) {
+                check_fall_model(p, default_substeps);
+            }
+            let mut scene = FallScene::new(p, RATE_HZ, TICKS as u32);
+            let hashes = run_hashed(&mut scene);
+            (hashes, scene.check())
+        }
+        Kind::Flip(spec, intervals) => {
+            let mut scene = RotorScene::new(spec, scenes::tick_nanos(RATE_HZ), Some(1));
+            let hashes = run_hashed(&mut scene);
+            (
+                hashes,
+                scene.check_flip(FLIP_TOL_60_HZ, *intervals).map(|_| ()),
+            )
+        }
+        Kind::Spin(spec) => {
+            let mut scene = RotorScene::new(spec, scenes::tick_nanos(RATE_HZ), Some(1));
+            let hashes = run_hashed(&mut scene);
+            (hashes, scene.check_conservation(&CONSERVATION))
+        }
+        Kind::State(world_seed, bodies) => {
+            let mut scene = StateScene::new(*world_seed, *bodies, RATE_HZ);
+            let mut hashes = vec![scenes::hash_of(&scene.world)];
+            match scene.replay_check(STATE_SAVE_TICK, TICKS - STATE_SAVE_TICK) {
+                Ok(later) => {
+                    hashes.extend(later);
+                    (hashes, Ok(()))
+                }
+                Err(why) => (hashes, Err(why)),
+            }
+        }
+    }
+}
+
+fn hash_lines(case: &Case, hashes: &[u64]) -> Vec<String> {
+    let head = format!("{} seed={:#018x} case={}", case.name, case.seed, case.index);
+    let mut lines: Vec<String> = hashes
+        .iter()
+        .enumerate()
+        .step_by(LINE_EVERY)
+        .map(|(tick, hash)| format!("{head} tick={tick} hash={hash:016x}"))
+        .collect();
+    let bytes: Vec<u8> = hashes.iter().flat_map(|hash| hash.to_le_bytes()).collect();
+    lines.push(format!(
+        "{head} ticks=0..={} all={:016x}",
+        hashes.len() - 1,
+        fnv1a(&bytes)
+    ));
+    lines
+}
+
+// ---- The math module, function by function (review finding M2) ---------------------------
+
+// `DetFns` and `det_lines` are in `support/p03_det_inputs.rs`, next to the inputs they hash.
+
+const ENGINE: DetFns = DetFns {
+    sin: det::sin,
+    cos: det::cos,
+    sin_cos: det::sin_cos,
+    tan: det::tan,
+    asin: det::asin,
+    acos: det::acos,
+    atan: det::atan,
+    atan2: det::atan2,
+    exp: det::exp,
+    ln: det::ln,
+    sqrt: det::sqrt,
+    min: det::min,
+    max: det::max,
+    clamp: det::clamp,
+};
+
+/// The prescribed bits of an edge result as an `f32`, hidden from the optimizer.
+///
+/// Measured in the plan fix run 4 (rustc 1.100.1, x86_64, release): in
+/// `if x.is_nan() || x < 0.0 { return THE_NAN; } x.sqrt()` the optimizer removes the test,
+/// because it is true exactly when the square root is a NaN, and the function returns the
+/// processor's NaN: the argument's own bits for a NaN argument, `0xFFC00000` for a
+/// negative number. A debug build keeps the test. The model below chooses between a
+/// prescribed constant and a computed value in the same way, so the constant goes through
+/// `black_box`: the model must return the bits it means to in every build. (An engine
+/// written in that shape fails this test in release, and rightly: its bits would differ
+/// between processors.)
+fn from_prescribed(bits: u32) -> f32 {
+    f32::from_bits(std::hint::black_box(bits))
+}
+
+/// The model's value for one argument: what `prescribed` gives for an edge input (the
+/// fixed NaN outside the function's domain, the exact limit value at an infinity;
+/// `DETERMINISM.md` 4; the user's decisions of 2026-12-10, D-036 and D-037), else the
+/// oracle's.
+fn model_one(name: &str, x: f32, inside: fn(f32) -> f64) -> f32 {
+    match prescribed(name, &[x]) {
+        Some(bits) => from_prescribed(bits),
+        None => inside(x) as f32,
+    }
+}
+
+fn model_sin(x: f32) -> f32 {
+    model_one("sin", x, trig::sin)
+}
+
+fn model_cos(x: f32) -> f32 {
+    model_one("cos", x, trig::cos)
+}
+
+fn model_asin(x: f32) -> f32 {
+    model_one("asin", x, trig::asin)
+}
+
+/// The same for two arguments.
+fn model_two(name: &str, a: f32, b: f32, inside: fn(f32, f32) -> f32) -> f32 {
+    match prescribed(name, &[a, b]) {
+        Some(bits) => from_prescribed(bits),
+        None => inside(a, b),
+    }
+}
+
+/// A model of the module: the oracle's values rounded to `f32`, the exact limit values at
+/// an infinity, and the one fixed NaN outside each function's domain. It exists only to
+/// show that the lines and the check of the bits tell two modules apart (the N-oracle
+/// below). Its lines are never written to the file and never compared between platforms:
+/// the oracle uses the platform's `f64` library.
+const MODEL: DetFns = DetFns {
+    sin: model_sin,
+    cos: model_cos,
+    sin_cos: |x| (model_sin(x), model_cos(x)),
+    tan: |x| model_one("tan", x, trig::tan),
+    asin: model_asin,
+    acos: |x| model_one("acos", x, trig::acos),
+    atan: |x| model_one("atan", x, trig::atan),
+    atan2: |y, x| model_two("atan2", y, x, |y, x| trig::atan2(y, x) as f32),
+    exp: |x| model_one("exp", x, trig::exp),
+    ln: |x| model_one("ln", x, trig::ln),
+    sqrt: |x| match prescribed("sqrt", &[x]) {
+        Some(bits) => from_prescribed(bits),
+        None => trig::sqrt_rounded(x),
+    },
+    min: |a, b| model_two("min", a, b, trig::min),
+    max: |a, b| model_two("max", a, b, trig::max),
+    clamp: |x, lo, hi| match prescribed("clamp", &[x, lo, hi]) {
+        Some(bits) => from_prescribed(bits),
+        None => trig::clamp(x, lo, hi),
+    },
+};
+
+/// The model with one result of `sin` moved to the next `f32`. `1.0` is a special point of
+/// the input set.
+fn model_sin_one_off(x: f32) -> f32 {
+    let y = model_sin(x);
+    if x == 1.0 {
+        f32::from_bits(y.to_bits() + 1)
+    } else {
+        y
+    }
+}
+
+/// The model with another NaN: the sign bit set and a payload.
+fn model_asin_other_nan(x: f32) -> f32 {
+    let y = model_asin(x);
+    if y.is_nan() {
+        f32::from_bits(0xFFC0_0001)
+    } else {
+        y
+    }
+}
+
+// Wrong modules for the edge inputs (the user's decision of 2026-12-10, D-037). The first
+// four follow the rule that D-037 replaced, or a part of it: the fixed NaN where a limit
+// exists. The next three get a limit wrong. The last two mistreat a NaN and an infinity.
+
+/// The fixed NaN for an infinity: `exp(-inf)` is the NaN and not 0.
+fn model_exp_nan_at_infinity(x: f32) -> f32 {
+    if x.is_infinite() {
+        quiet_nan()
+    } else {
+        (MODEL.exp)(x)
+    }
+}
+
+/// The same for `min`: `min(1, +inf)` is the NaN and not 1.
+fn model_min_nan_at_infinity(a: f32, b: f32) -> f32 {
+    if a.is_infinite() || b.is_infinite() {
+        quiet_nan()
+    } else {
+        (MODEL.min)(a, b)
+    }
+}
+
+/// The same for `sqrt`: `sqrt(+inf)` is the NaN and not plus infinity.
+fn model_sqrt_nan_at_infinity(x: f32) -> f32 {
+    if x.is_infinite() {
+        quiet_nan()
+    } else {
+        (MODEL.sqrt)(x)
+    }
+}
+
+/// `ln(0)` is the NaN, as for a negative number, and not minus infinity.
+fn model_ln_nan_at_zero(x: f32) -> f32 {
+    if x == 0.0 { quiet_nan() } else { (MODEL.ln)(x) }
+}
+
+/// A limit that is not correctly rounded: `atan(+inf)` is the `f32` just below `pi/2`.
+/// That is `pi/2` rounded down; the nearest `f32` lies above `pi/2`.
+fn model_atan_limit_rounded_down(x: f32) -> f32 {
+    if x == f32::INFINITY {
+        f32::from_bits(HALF_PI_BITS - 1)
+    } else {
+        (MODEL.atan)(x)
+    }
+}
+
+/// A limit with the wrong sign of zero: `atan2(-1, +inf)` is `+0` and not `-0`.
+fn model_atan2_zero_sign_lost(y: f32, x: f32) -> f32 {
+    let value = (MODEL.atan2)(y, x);
+    if x == f32::INFINITY && value == 0.0 {
+        0.0
+    } else {
+        value
+    }
+}
+
+/// `atan2` of two infinities as a quotient would give it: `inf / inf` has no value, so
+/// the NaN, where IEEE 754 gives `pi/4` or `3 pi/4`.
+fn model_atan2_nan_at_two_infinities(y: f32, x: f32) -> f32 {
+    if y.is_infinite() && x.is_infinite() {
+        quiet_nan()
+    } else {
+        (MODEL.atan2)(y, x)
+    }
+}
+
+/// A NaN handed back as it came in, sign and payload included.
+fn model_max_nan_passed_through(a: f32, b: f32) -> f32 {
+    if a.is_nan() {
+        a
+    } else if b.is_nan() {
+        b
+    } else {
+        (MODEL.max)(a, b)
+    }
+}
+
+/// An infinite value that is not clamped: `clamp(+inf, -1, 1)` is plus infinity.
+fn model_clamp_infinity_kept(x: f32, lo: f32, hi: f32) -> f32 {
+    let value = (MODEL.clamp)(x, lo, hi);
+    if x.is_infinite() && !value.is_nan() {
+        x
+    } else {
+        value
+    }
+}
+
+/// How far `k pi/4` must stay from the two midpoints between an `f32` and its neighbours
+/// for `check_edge_table` to call that `f32` the nearest: far more than the error of the
+/// `f64` constant of pi and of the two operations on it (below 1e-15), and far less than
+/// the smallest distance there is (7.9e-9, for `pi/4`).
+const PI_MARGIN: f64 = 1.0e-9;
+
+/// The platform's library on an edge input: a second derivation of the table of D-037.
+/// IEEE 754 (through ISO C's rules for IEC 60559, which the `f64` library follows) gives
+/// a NaN exactly where the table has the fixed NaN, and the table's limit value where it
+/// has one. `None` where the library has no say: Rust's own `min` and `max` skip a NaN and
+/// its `clamp` panics on a NaN bound or on bounds in the wrong order.
+fn library_value(name: &str, args: &[f32]) -> Option<f32> {
+    let x = f64::from(args[0]);
+    Some(match name {
+        // The edge inputs of `sin_cos` are a NaN and the infinities, where the sine and
+        // the cosine are both a NaN.
+        "sin" | "sin_cos" => x.sin() as f32,
+        "cos" => x.cos() as f32,
+        "tan" => x.tan() as f32,
+        "asin" => x.asin() as f32,
+        "acos" => x.acos() as f32,
+        "atan" => x.atan() as f32,
+        "atan2" => x.atan2(f64::from(args[1])) as f32,
+        "exp" => x.exp() as f32,
+        "ln" => x.ln() as f32,
+        "sqrt" => x.sqrt() as f32,
+        "min" | "max" | "clamp" if prescribed(name, args) == Some(OUTSIDE_NAN_BITS) => {
+            return None;
+        }
+        "min" => args[0].min(args[1]),
+        "max" => args[0].max(args[1]),
+        "clamp" => args[0].clamp(args[1], args[2]),
+        other => panic!("not a function of the math module: {other}"),
+    })
+}
+
+/// Checks of the oracle for the edge inputs (`prescribed` in `support/p03_det_inputs.rs`),
+/// before any engine call. Returns how many of its values the platform's library confirms.
+/// 1. The four constants are `pi/4`, `pi/2`, `3 pi/4` and `pi` rounded to the nearest
+///    `f32` (D-037: "correctly rounded"): the true value lies between the midpoints from
+///    the constant to its two neighbours. A midpoint of two neighbouring `f32` is exact in
+///    `f64`.
+/// 2. Every function has edge inputs outside its domain, and each of the eight functions
+///    that D-037 gives limit values has inputs with one. So no rule is checked on nothing.
+/// 3. For every edge input the platform's library agrees with the table (`library_value`).
+fn check_edge_table(seed: u64) -> usize {
+    for (bits, quarters) in [
+        (QUARTER_PI_BITS, 1.0f64),
+        (HALF_PI_BITS, 2.0),
+        (THREE_QUARTER_PI_BITS, 3.0),
+        (PI_BITS, 4.0),
+    ] {
+        let value = f64::from(f32::from_bits(bits));
+        let low = (value + f64::from(f32::from_bits(bits - 1))) / 2.0;
+        let high = (value + f64::from(f32::from_bits(bits + 1))) / 2.0;
+        let truth = std::f64::consts::PI * quarters / 4.0;
+        assert!(
+            low + PI_MARGIN < truth && truth < high - PI_MARGIN,
+            "edge oracle: the f32 with the bits {bits:#010x} is not {quarters} pi/4 rounded to the nearest: \
+             {truth:e} is not between the midpoints {low:e} and {high:e}"
+        );
+    }
+    let results = edge_results(seed, &MODEL);
+    for name in p03::det_inputs::DET_NAMES {
+        assert!(
+            results
+                .iter()
+                .any(|r| r.name == name && r.want == OUTSIDE_NAN_BITS),
+            "edge oracle: no edge input of {name} is outside its domain"
+        );
+    }
+    for name in ["atan", "atan2", "exp", "ln", "sqrt", "min", "max", "clamp"] {
+        assert!(
+            results
+                .iter()
+                .any(|r| r.name == name && r.want != OUTSIDE_NAN_BITS),
+            "edge oracle: no edge input of {name} has a limit value"
+        );
+    }
+    let mut confirmed = 0;
+    for r in &results {
+        let Some(library) = library_value(r.name, &r.args) else {
+            continue;
+        };
+        let agrees = if r.want == OUTSIDE_NAN_BITS {
+            library.is_nan()
+        } else {
+            library.to_bits() == r.want
+        };
+        assert!(
+            agrees,
+            "edge oracle: for {}{:?} the rule prescribes the bits {:#010x} and the platform's library gives {:?} \
+             with the bits {:#010x}",
+            r.name,
+            r.args,
+            r.want,
+            library,
+            library.to_bits()
+        );
+        confirmed += 1;
+    }
+    confirmed
+}
+
+/// Negative checks (N-oracle) of the math lines and of the edge inputs, on models only: a
+/// module that differs in one result by one `f32` gap gets another line for that function
+/// and for no other; a module that gives another NaN outside a domain, the NaN where a
+/// limit exists, a wrong limit, or a NaN handed back as it came, is refused by
+/// `check_edge` and gets another line.
+fn check_det_lines_tell_modules_apart(seed: u64) {
+    let confirmed = check_edge_table(seed);
+    let model = det_lines(seed, &MODEL);
+    assert_eq!(model.len(), DET_LINES_PER_SEED);
+    let checked = match check_edge(seed, &MODEL) {
+        Ok(count) => count,
+        Err(why) => panic!("the model of the module fails the rule of the edge inputs: {why}"),
+    };
+    for line in &model {
+        assert!(
+            line.starts_with("at-03-03-det") && line.contains(" hash="),
+            "a math line is not in the form the CI job reads: {line}"
+        );
+    }
+    assert_eq!(
+        model,
+        det_lines(seed, &MODEL),
+        "the same module gives other lines the second time"
+    );
+    let one_off = det_lines(
+        seed,
+        &DetFns {
+            sin: model_sin_one_off,
+            ..MODEL
+        },
+    );
+    let changed: Vec<&String> = model
+        .iter()
+        .zip(&one_off)
+        .filter(|(a, b)| a != b)
+        .map(|(a, _)| a)
+        .collect();
+    assert!(
+        changed.len() == 1 && changed[0].contains(" fn=sin ") && !changed[0].contains("-edge"),
+        "N-oracle: one result of sin moved by one gap changes these lines: {changed:?}"
+    );
+    // Ten modules that are wrong on edge inputs only.
+    let wrong_at_the_edge = [
+        (
+            "asin",
+            "another NaN (sign set, payload 1)",
+            DetFns {
+                asin: model_asin_other_nan,
+                ..MODEL
+            },
+        ),
+        (
+            "exp",
+            "the fixed NaN for an infinity, so exp(-inf) is not 0",
+            DetFns {
+                exp: model_exp_nan_at_infinity,
+                ..MODEL
+            },
+        ),
+        (
+            "min",
+            "the fixed NaN for an infinity, so min(1, +inf) is not 1",
+            DetFns {
+                min: model_min_nan_at_infinity,
+                ..MODEL
+            },
+        ),
+        (
+            "sqrt",
+            "the fixed NaN for sqrt(+inf)",
+            DetFns {
+                sqrt: model_sqrt_nan_at_infinity,
+                ..MODEL
+            },
+        ),
+        (
+            "ln",
+            "the fixed NaN for ln(0)",
+            DetFns {
+                ln: model_ln_nan_at_zero,
+                ..MODEL
+            },
+        ),
+        (
+            "atan",
+            "atan(+inf) one f32 below pi/2 rounded to the nearest",
+            DetFns {
+                atan: model_atan_limit_rounded_down,
+                ..MODEL
+            },
+        ),
+        (
+            "atan2",
+            "atan2(-1, +inf) = +0, the sign of the zero lost",
+            DetFns {
+                atan2: model_atan2_zero_sign_lost,
+                ..MODEL
+            },
+        ),
+        (
+            "atan2",
+            "the fixed NaN for atan2 of two infinities",
+            DetFns {
+                atan2: model_atan2_nan_at_two_infinities,
+                ..MODEL
+            },
+        ),
+        (
+            "max",
+            "a NaN handed back as it came in",
+            DetFns {
+                max: model_max_nan_passed_through,
+                ..MODEL
+            },
+        ),
+        (
+            "clamp",
+            "an infinite value left unclamped, so clamp(+inf, -1, 1) is not 1",
+            DetFns {
+                clamp: model_clamp_infinity_kept,
+                ..MODEL
+            },
+        ),
+    ];
+    for (name, what, wrong) in &wrong_at_the_edge {
+        let refused = check_edge(seed, wrong);
+        // The message begins with the name and the arguments, as in `atan2[-1.0, inf]`.
+        let start = format!("{name}[");
+        assert!(
+            matches!(&refused, Err(why) if why.starts_with(&start)),
+            "N-oracle: the check of the edge inputs does not refuse a module with {what}: {refused:?}"
+        );
+        let lines = det_lines(seed, wrong);
+        let changed: Vec<&String> = model
+            .iter()
+            .zip(&lines)
+            .filter(|(a, b)| a != b)
+            .map(|(a, _)| a)
+            .collect();
+        assert!(
+            changed.len() == 1
+                && changed[0].contains(&format!(" fn={name} "))
+                && changed[0].contains("-edge"),
+            "N-oracle: a module with {what} changes these lines: {changed:?}"
+        );
+    }
+    println!(
+        "AT-03-09 N-oracle, seed {seed:#x}: one result of sin moved to the next f32 changes the line of sin and no \
+         other of the {DET_LINES_PER_SEED}; of the model's edge results {} are the NaN {OUTSIDE_NAN_BITS:#010x} \
+         (outside a domain) and {} are exact limit values; the platform's library confirms {confirmed} of them; \
+         {} wrong modules (another NaN; the NaN for exp, min and sqrt at an infinity, for ln(0) and for atan2 of two \
+         infinities; atan(+inf) rounded down; atan2(-1, +inf) = +0; a NaN handed back; an infinite value left \
+         unclamped) are each refused and change one edge line",
+        checked.nan,
+        checked.exact,
+        wrong_at_the_edge.len()
+    );
+}
+
+// Catches: unseeded randomness, HashMap or address order, anything left over from an
+// earlier run in the same process (the two runs differ); with the CI job `p03-hashes`: std
+// math (the math lines differ where two platforms' libraries differ), fused multiply-add,
+// and differences between platforms and between debug and release. The physical checks
+// catch a result that repeats and is wrong. On one computer: a function of the math module
+// that returns anything but the one fixed NaN outside its domain, or anything but the
+// exact limit value at an infinity (D-037).
+// Negative checks (N-oracle): a math module with one result one gap off gets another line;
+// one with another NaN, with the NaN where a limit exists (`exp(-inf)`, `min(1, +inf)`,
+// `sqrt(+inf)`, `ln(0)`, `atan2(inf, inf)`), with a wrong limit (`atan(+inf)` rounded
+// down, `atan2(-1, +inf) = +0`, `clamp(+inf, -1, 1) = +inf`) or with a NaN handed back as
+// it came in is refused.
+#[test]
+fn at_03_09_same_hashes_run_against_run() {
+    let all: Vec<Case> = seeds().into_iter().flat_map(cases).collect();
+    check_det_lines_tell_modules_apart(seeds()[0]);
+
+    let mut text = String::from("p03-hashes format 1\n");
+    // The math module first: it is the first thing every later phase's scenes stand on.
+    for seed in seeds() {
+        let first = det_lines(seed, &ENGINE);
+        let second = det_lines(seed, &ENGINE);
+        assert_eq!(
+            first, second,
+            "the math module gave other results the second time in one process; seed {seed:#x}"
+        );
+        // Outside its domain every function returns the one fixed NaN, and at an infinity
+        // the exact limit value where there is one, bit for bit (the user's decisions of
+        // 2026-12-10, D-036 and D-037).
+        match check_edge(seed, &ENGINE) {
+            Ok(count) => println!(
+                "AT-03-09 edge inputs: seed {seed:#x}: {} results outside a domain, all with the bits \
+                 {OUTSIDE_NAN_BITS:#010x}; {} results at an infinity or of ln at a zero, all the exact limit value",
+                count.nan, count.exact
+            ),
+            Err(why) => panic!("the math module on an edge input, seed {seed:#x}: {why}"),
+        }
+        for line in first {
+            // Printed at once as well: a run that stops later still shows these lines.
+            println!("{line}");
+            text.push_str(&line);
+            text.push('\n');
+        }
+    }
+
+    let default_substeps = scenes::default_substeps();
+    for case in &all {
+        let at = format!("{} case {}, seed {:#x}", case.name, case.index, case.seed);
+        let (first, verdict) = run_once(case, default_substeps);
+        if let Err(why) = verdict {
+            panic!("{at}: the scene's physical check fails: {why}");
+        }
+        assert_eq!(
+            first.len() as u64,
+            TICKS + 1,
+            "{at}: {} hashes for {TICKS} ticks",
+            first.len()
+        );
+        let (second, _) = run_once(case, default_substeps);
+        if let Some(tick) = (0..first.len()).find(|&t| second.get(t) != Some(&first[t])) {
+            panic!("{at}: two runs in one process differ at tick {tick}");
+        }
+        for line in hash_lines(case, &first) {
+            text.push_str(&line);
+            text.push('\n');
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
+        .join(format!("p03-hashes-{platform}.txt"));
+    std::fs::write(&path, &text).unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
+
+    // Written to the process's standard output directly: the test harness captures
+    // `println!` of a passing test, and the CI log must show these lines.
+    let note = format!(
+        "p03-hashes platform={platform} lines={} file={}\np03-hashes not run by this job: wasm32 (CI has no test \
+         runner for it)\n",
+        text.lines().count(),
+        path.display()
+    );
+    let mut out = std::io::stdout().lock();
+    out.write_all(note.as_bytes())
+        .and_then(|()| out.write_all(text.as_bytes()))
+        .expect("standard output");
+}
diff --git a/acceptance/tests/p03_mass.rs b/acceptance/tests/p03_mass.rs
new file mode 100644
index 0000000..0a008ad
--- /dev/null
+++ b/acceptance/tests/p03_mass.rs
@@ -0,0 +1,491 @@
+//! AT-03-02: mass properties (gate item G3.2). `docs/spec/ACCEPTANCE.md`, section 3,
+//! Phase 3. The oracles are in `support/p03_mass.rs`: exact integration in `f64` and, as a
+//! second and cruder one, a million sampled points. Neither uses the engine.
+//!
+//! Every test computes its expected values, checks its oracles against each other and
+//! runs its negative check **before** it calls the engine for the first time.
+//!
+//! Added in the plan fix run 3 of 2026-12-10 (second test review, finding m1;
+//! `docs/DECISIONS.md` D-036): `at_03_02_compound_without_a_destroyed_part` calls
+//! `destroy_shape`. The same call on a moving body is in `p03_motion.rs`.
+
+#[path = "support/p03.rs"]
+mod p03;
+
+use p03::mass::{self, Geom, Part, Principal};
+use p03::num::*;
+use p03::rng::{Draw, Rng, seeds};
+use p03::scenes;
+use phys_math::mass::{MassError, closed_mesh};
+use phys_world::{BodyDesc, PhysError};
+
+// ---- Tolerances (ACCEPTANCE.md AT-03-02), each with its reason --------------------------
+
+/// Mass, centre and principal moments against the `f64` oracle: 1e-4 relative. Reason
+/// (ACCEPTANCE.md): "f32 input vertices; about 200 terms".
+const EXACT_REL: f64 = 1.0e-4;
+/// Against the sampling oracle: 1%. Reason (ACCEPTANCE.md): "its own noise".
+const SAMPLED_REL: f64 = 0.01;
+/// A principal axis whose moment differs from the other two by more than 1% must agree
+/// with the oracle's within this angle, up to its sign. [PROPOSED in the Phase 3 plan:
+/// ACCEPTANCE.md says when axes are compared and gives no angle.] Reason: a tensor that is
+/// right to 1e-4 of a moment, with moments at least 1% apart, has its axes right to about
+/// 1e-4 / 1e-2 = 1e-2 rad (first-order perturbation of an eigenvector).
+const AXIS_TOL: f64 = 1.0e-2;
+/// The capsule's closed form against 20,000 slices: 1e-6 relative. Reason: the midpoint
+/// rule's error for 20,000 slices of a smooth outline is of order 1e-9; the Phase 1 model
+/// script, section D, measured 7e-8 with the same slice count.
+const CAPSULE_SLICES: usize = 20_000;
+const CAPSULE_SLICE_REL: f64 = 1.0e-6;
+/// A box as a 12-triangle mesh against the box formula: 1e-10 relative. Reason: both are
+/// exact in exact arithmetic; the Phase 1 model script, section D, measured 9e-13.
+const BOX_MESH_REL: f64 = 1.0e-10;
+
+/// Cases per seed: 100 each of sphere, box and capsule; 50 hulls and 50 compounds, each
+/// of which is also checked with one million sampled points.
+const CLOSED_FORM_CASES: usize = 100;
+const SAMPLED_CASES: usize = 50;
+
+/// One body with these parts, in a world of its own; returns what the engine reports.
+fn engine_body(parts: &[Part]) -> Principal {
+    let caps = scenes::capacities(2, 8, 8);
+    let mut world = scenes::new_world(&scenes::config(
+        scenes::tick_nanos(60),
+        None,
+        [0.0; 3],
+        caps,
+    ));
+    let body = world
+        .create_body(&BodyDesc::default())
+        .expect("create_body");
+    scenes::attach(&mut world, body, parts, &mut 1);
+    scenes::reported(&world, body)
+}
+
+fn center_scale(parts: &[Part], want: &Principal) -> f64 {
+    norm(want.center).max(mass::body_radius(parts, want.center))
+}
+
+// Catches: scalar inertia for a box or a capsule, a capsule made of a cylinder alone or
+// with its hemispheres' centres misplaced, a box formula with half sides where full sides
+// belong, and moments that are not sorted (MATH.md 4.5).
+#[test]
+fn at_03_02_sphere_box_capsule_closed_forms() {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        println!("AT-03-02 sphere, box, capsule: seed {seed:#x}");
+        let mut rng = Rng::new(seed, 0x0302_0001);
+        let mut cases: Vec<(Vec<Part>, Principal)> = Vec::new();
+        let mut worst_slices: f64 = 0.0;
+        for kind in 0..3 {
+            for case in 0..CLOSED_FORM_CASES {
+                let mut d = Draw::new(&mut rng, case);
+                let geom = match kind {
+                    0 => mass::gen_sphere(&mut d),
+                    1 => mass::gen_box(&mut d),
+                    _ => mass::gen_capsule(&mut d),
+                };
+                let density = mass::gen_density(&mut d);
+                if let Geom::Capsule {
+                    half_height,
+                    radius,
+                } = &geom
+                {
+                    // MATH.md 4.2's closed form against the outline integrated in slices.
+                    let closed = mass::capsule_props(*half_height, *radius, density);
+                    let sliced = mass::capsule_props_by_slices(
+                        *half_height,
+                        *radius,
+                        density,
+                        CAPSULE_SLICES,
+                    );
+                    worst_slices = worst_slices
+                        .max((closed.mass / sliced.mass - 1.0).abs())
+                        .max((closed.inertia[0][0] / sliced.inertia[0][0] - 1.0).abs())
+                        .max((closed.inertia[1][1] / sliced.inertia[1][1] - 1.0).abs());
+                }
+                let parts = mass::single(geom, density);
+                let want = mass::principal(&mass::body_props(&parts));
+                cases.push((parts, want));
+            }
+        }
+        println!(
+            "  oracle: capsule closed form against {CAPSULE_SLICES} slices, worst relative difference {worst_slices:.1e}"
+        );
+        assert!(
+            worst_slices <= CAPSULE_SLICE_REL,
+            "the capsule formula of MATH.md 4.2 disagrees with the slice integration"
+        );
+        all.push((seed, cases));
+    }
+
+    for (seed, cases) in &all {
+        for (parts, want) in cases {
+            let got = engine_body(parts);
+            if let Err(why) = mass::compare(
+                &got,
+                want,
+                EXACT_REL,
+                center_scale(parts, want),
+                Some(AXIS_TOL),
+            ) {
+                panic!(
+                    "{:?}, density {}, seed {seed:#x}: {why}",
+                    parts[0].geom, parts[0].density
+                );
+            }
+        }
+    }
+}
+
+/// A box as eight corners and twelve triangles wound outward, turned and moved.
+fn box_mesh(half: V3, rot: Q4, shift: V3) -> (Vec<V3>, Vec<[usize; 3]>) {
+    let r = qmat(rot);
+    let mut corners = Vec::new();
+    for k in 0..8 {
+        let sign = |bit: usize| if k >> bit & 1 == 0 { -1.0 } else { 1.0 };
+        corners.push(add(
+            mat_vec(r, [sign(0) * half[0], sign(1) * half[1], sign(2) * half[2]]),
+            shift,
+        ));
+    }
+    // Corner k has x from bit 0, y from bit 1, z from bit 2.
+    let quads = [
+        [0, 4, 6, 2],
+        [1, 3, 7, 5],
+        [0, 1, 5, 4],
+        [2, 6, 7, 3],
+        [0, 2, 3, 1],
+        [4, 5, 7, 6],
+    ];
+    let mut triangles = Vec::new();
+    for q in quads {
+        triangles.push([q[0], q[1], q[2]]);
+        triangles.push([q[0], q[2], q[3]]);
+    }
+    (corners, triangles)
+}
+
+// Catches: scalar inertia, a diagonal tensor in a frame that is not the principal one, a
+// missing parallel-axis shift (hulls up to 100 m from the origin; compounds), a hull
+// builder that drops or adds points, and a tensor taken from the bounding box.
+// Negative check (N-oracle): the bounding-box tensor must be rejected for every hull.
+#[test]
+fn at_03_02_hull_and_compound_against_two_oracles() {
+    struct Case {
+        parts: Vec<Part>,
+        exact: Principal,
+        sampled: Principal,
+    }
+    let mut all = Vec::new();
+    for seed in seeds() {
+        println!("AT-03-02 hull and compound: seed {seed:#x}");
+        let mut rng = Rng::new(seed, 0x0302_0002);
+
+        // The signed-tetrahedron sum against the box formula, on boxes given as meshes.
+        let mut worst_box: f64 = 0.0;
+        for case in 0..CLOSED_FORM_CASES {
+            let mut d = Draw::new(&mut rng, case);
+            let (Geom::Box { half }, density) = (mass::gen_box(&mut d), mass::gen_density(&mut d))
+            else {
+                unreachable!()
+            };
+            let (rot, shift) = (
+                d.rng().quat(),
+                scale(d.rng().unit_vec(), d.rng().range(0.0, 100.0)),
+            );
+            let (corners, triangles) = box_mesh(half, rot, shift);
+            let by_mesh = mass::principal(&mass::mesh_props(&corners, &triangles, density));
+            let by_formula = mass::principal(&mass::box_props(half, density));
+            worst_box = worst_box.max(mass::spread(&by_mesh, &by_formula));
+            let off = norm(sub(by_mesh.center, shift)) / norm(half);
+            worst_box = worst_box.max(off);
+        }
+        println!(
+            "  oracle: signed tetrahedra against the box formula, worst relative difference {worst_box:.1e}"
+        );
+        assert!(
+            worst_box <= BOX_MESH_REL,
+            "the oracle's tetrahedron sum disagrees with the box formula"
+        );
+
+        let mut cases = Vec::new();
+        let mut worst_between: f64 = 0.0;
+        for kind in 0..2 {
+            for case in 0..SAMPLED_CASES {
+                let mut d = Draw::new(&mut rng, case);
+                let parts = if kind == 0 {
+                    let offset = d.range(0.0, mass::HULL_OFFSET_MAX);
+                    let geom = mass::gen_hull(&mut d, offset);
+                    let density = mass::gen_density(&mut d);
+                    mass::single(geom, density)
+                } else {
+                    mass::gen_compound(&mut d)
+                };
+                let exact = mass::principal(&mass::body_props(&parts));
+                let sampled = mass::principal(&mass::sampled_props(
+                    &parts,
+                    seed ^ (case as u64) << 8 ^ kind,
+                ));
+                let scale_c = center_scale(&parts, &exact);
+                // The two oracles share no formula. They must agree within the sampling
+                // limit before either is used to judge the engine.
+                if let Err(why) = mass::compare(&sampled, &exact, SAMPLED_REL, scale_c, None) {
+                    panic!(
+                        "the two oracles disagree, case {case} kind {kind} seed {seed:#x}: {why}"
+                    );
+                }
+                worst_between = worst_between.max(mass::spread(&sampled, &exact));
+                if kind == 0 {
+                    // N-oracle: the pass rule must reject the bounding-box tensor.
+                    let Geom::Hull { points } = &parts[0].geom else {
+                        unreachable!("the generator of hulls made another shape")
+                    };
+                    let wrong = mass::bounding_box_model(points, parts[0].density);
+                    assert!(
+                        mass::compare(&wrong, &exact, EXACT_REL, scale_c, Some(AXIS_TOL)).is_err(),
+                        "the pass rule accepts the bounding-box tensor for a hull, case {case} seed {seed:#x}"
+                    );
+                }
+                cases.push(Case {
+                    parts,
+                    exact,
+                    sampled,
+                });
+            }
+        }
+        println!(
+            "  oracle: exact integration against {} sampled points, worst relative difference {:.3}% (limit {}%)",
+            mass::SAMPLE_POINTS,
+            100.0 * worst_between,
+            100.0 * SAMPLED_REL
+        );
+        println!("  N-oracle: the bounding-box tensor is rejected for all {SAMPLED_CASES} hulls");
+        all.push((seed, cases));
+    }
+
+    for (seed, cases) in &all {
+        for (index, case) in cases.iter().enumerate() {
+            let got = engine_body(&case.parts);
+            let scale_c = center_scale(&case.parts, &case.exact);
+            if let Err(why) = mass::compare(&got, &case.exact, EXACT_REL, scale_c, Some(AXIS_TOL)) {
+                panic!(
+                    "case {index} ({} parts), seed {seed:#x}, against the exact oracle: {why}",
+                    case.parts.len()
+                );
+            }
+            if let Err(why) = mass::compare(&got, &case.sampled, SAMPLED_REL, scale_c, None) {
+                panic!(
+                    "case {index} ({} parts), seed {seed:#x}, against the sampling oracle: {why}",
+                    case.parts.len()
+                );
+            }
+        }
+    }
+}
+
+// Catches: a `destroy_shape` that does nothing, that takes away another shape than the one
+// named (the first or the last of the body), or that leaves the mass, the centre or the
+// inertia of the body as they were.
+// Negative check (N-oracle): the pass rule must reject the mass properties of the whole
+// compound for the compound without the part; the part taken holds at least 1% of the
+// mass, so this holds in every case.
+//
+// Second test review, finding m1: no test called `destroy_shape`, and an engine in which
+// it did nothing passed all of them. `SNAPSHOT.md` 6 keeps the density of a shape as
+// state "because when a shape is destroyed the body's mass is recomputed".
+#[test]
+fn at_03_02_compound_without_a_destroyed_part() {
+    struct Case {
+        parts: Vec<Part>,
+        /// The parts in the order they are destroyed; the last one stays.
+        order: Vec<usize>,
+        /// The oracle's mass properties after each part is gone.
+        left: Vec<Principal>,
+    }
+    let without = |parts: &[Part], gone: &[usize]| -> Vec<Part> {
+        (0..parts.len())
+            .filter(|i| !gone.contains(i))
+            .map(|i| parts[i].clone())
+            .collect()
+    };
+    let mut all = Vec::new();
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0302_0004);
+        let mut cases = Vec::new();
+        let (mut removals, mut middle) = (0usize, 0usize);
+        for case in 0..CLOSED_FORM_CASES {
+            let mut d = Draw::new(&mut rng, case);
+            let parts = mass::gen_compound(&mut d);
+            let whole = mass::body_props(&parts);
+            // The first part to go holds at least 1% of the mass; one always does, the
+            // heaviest of at most six.
+            let heavy: Vec<usize> = (0..parts.len())
+                .filter(|&i| {
+                    mass::body_props(std::slice::from_ref(&parts[i])).mass >= 0.01 * whole.mass
+                })
+                .collect();
+            let first = heavy[d.rng().int(0, heavy.len() as i64 - 1) as usize];
+            let mut others: Vec<usize> = (0..parts.len()).filter(|&i| i != first).collect();
+            let mut order = vec![first];
+            while others.len() > 1 {
+                order.push(others.remove(d.rng().int(0, others.len() as i64 - 1) as usize));
+            }
+            let left: Vec<Principal> = (1..=order.len())
+                .map(|n| mass::principal(&mass::body_props(&without(&parts, &order[..n]))))
+                .collect();
+            let rest = without(&parts, &order[..1]);
+            assert!(
+                mass::compare(
+                    &mass::principal(&whole),
+                    &left[0],
+                    EXACT_REL,
+                    center_scale(&rest, &left[0]),
+                    Some(AXIS_TOL)
+                )
+                .is_err(),
+                "N-oracle: the pass rule takes the whole compound for the compound without part {first}, case \
+                 {case} seed {seed:#x}"
+            );
+            removals += order.len();
+            middle += usize::from(first != 0 && first != parts.len() - 1);
+            cases.push(Case { parts, order, left });
+        }
+        println!(
+            "AT-03-02 destroyed part: seed {seed:#x}, {} compounds, {removals} parts destroyed, the first of them \
+             neither the first nor the last shape of its body in {middle} compounds",
+            cases.len()
+        );
+        println!(
+            "  N-oracle: the whole compound is rejected for the compound without the part in all {} cases",
+            cases.len()
+        );
+        assert!(
+            middle >= 10,
+            "too few compounds lose a part from their middle: {middle}"
+        );
+        all.push((seed, cases));
+    }
+
+    for (seed, cases) in &all {
+        for (index, case) in cases.iter().enumerate() {
+            let caps = scenes::capacities(2, 8, 8);
+            let mut world = scenes::new_world(&scenes::config(
+                scenes::tick_nanos(60),
+                None,
+                [0.0; 3],
+                caps,
+            ));
+            let body = world
+                .create_body(&BodyDesc::default())
+                .expect("create_body");
+            let shapes = scenes::attach(&mut world, body, &case.parts, &mut 1);
+            for (n, &gone) in case.order.iter().enumerate() {
+                let at = format!(
+                    "case {index} ({} parts), seed {seed:#x}, after destroying parts {:?}",
+                    case.parts.len(),
+                    &case.order[..=n]
+                );
+                assert_eq!(
+                    world.destroy_shape(shapes[gone]),
+                    Ok(()),
+                    "{at}: destroy_shape of a live shape"
+                );
+                let rest = without(&case.parts, &case.order[..=n]);
+                let got = scenes::reported(&world, body);
+                if let Err(why) = mass::compare(
+                    &got,
+                    &case.left[n],
+                    EXACT_REL,
+                    center_scale(&rest, &case.left[n]),
+                    Some(AXIS_TOL),
+                ) {
+                    panic!("{at}: {why}");
+                }
+                assert_eq!(
+                    world.destroy_shape(shapes[gone]),
+                    Err(PhysError::InvalidHandle),
+                    "{at}: the handle of a destroyed shape was taken again"
+                );
+            }
+        }
+    }
+}
+
+// Catches: a mesh integrator that takes the absolute value of the volume, or that returns
+// a negative mass, for a mesh wound the wrong way; and one that is wrong for a mesh wound
+// the right way.
+// Negative check: a mesh with inward winding must be refused with an error.
+#[test]
+fn at_03_02_inward_winding_is_refused() {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        println!("AT-03-02 winding: seed {seed:#x}");
+        let mut rng = Rng::new(seed, 0x0302_0003);
+        let mut cases = Vec::new();
+        for case in 0..CLOSED_FORM_CASES {
+            let mut d = Draw::new(&mut rng, case);
+            let offset = d.range(0.0, mass::HULL_OFFSET_MAX);
+            let Geom::Hull { points } = mass::gen_hull(&mut d, offset) else {
+                unreachable!()
+            };
+            let density = mass::gen_density(&mut d);
+            let outward = mass::hull_triangles(&points);
+            let inward: Vec<[usize; 3]> = outward.iter().map(|t| [t[0], t[2], t[1]]).collect();
+            let want = mass::mesh_props(&points, &outward, density);
+            // The reason the error must exist (MATH.md 4.3; Phase 1 model script, section
+            // D): the same sum over the inward mesh is exactly the negative mass.
+            let negative = mass::mesh_props(&points, &inward, density);
+            assert!(
+                want.mass > 0.0 && negative.mass == -want.mass,
+                "oracle: inward winding is not the negative mass"
+            );
+            cases.push((points, outward, inward, density, mass::principal(&want)));
+        }
+        all.push((seed, cases));
+    }
+
+    for (seed, cases) in &all {
+        for (points, outward, inward, density, want) in cases {
+            let vertices: Vec<phys_math::Vec3> = points.iter().map(|p| scenes::vec3(*p)).collect();
+            let as_u32 = |tris: &[[usize; 3]]| -> Vec<[u32; 3]> {
+                tris.iter()
+                    .map(|t| [t[0] as u32, t[1] as u32, t[2] as u32])
+                    .collect()
+            };
+            let refused = closed_mesh(&vertices, &as_u32(inward), *density as f32);
+            assert_eq!(
+                refused,
+                Err(MassError::NotPositiveVolume),
+                "a mesh wound inward was not refused; seed {seed:#x}"
+            );
+            let m = closed_mesh(&vertices, &as_u32(outward), *density as f32).unwrap_or_else(|e| {
+                panic!("a mesh wound outward was refused with {e:?}; seed {seed:#x}")
+            });
+            let r = qmat(qnormalize(scenes::q4(m.principal_rotation)));
+            let axis = |j: usize| [r[0][j], r[1][j], r[2][j]];
+            let got = Principal {
+                mass: f64::from(m.mass),
+                center: scenes::v3(m.center),
+                moments: scenes::v3(m.principal_moments),
+                axes: [axis(0), axis(1), axis(2)],
+            };
+            let radius = points
+                .iter()
+                .map(|p| norm(sub(*p, want.center)))
+                .fold(0.0, f64::max);
+            if let Err(why) = mass::compare(
+                &got,
+                want,
+                EXACT_REL,
+                norm(want.center).max(radius),
+                Some(AXIS_TOL),
+            ) {
+                panic!(
+                    "closed_mesh on a hull of {} points, seed {seed:#x}: {why}",
+                    points.len()
+                );
+            }
+        }
+    }
+}
diff --git a/acceptance/tests/p03_math.rs b/acceptance/tests/p03_math.rs
new file mode 100644
index 0000000..6afca91
--- /dev/null
+++ b/acceptance/tests/p03_math.rs
@@ -0,0 +1,897 @@
+//! AT-03-03: the deterministic math module against an oracle (gate item G3.1).
+//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 3. The oracle is `support/p03_trig.rs` and
+//! `support/p03_num.rs`: `f64`, nothing from the engine.
+//!
+//! Every test below computes all of its expected values and runs its own checks of the
+//! oracle **before** it calls the engine for the first time.
+//!
+//! **Which value an error is measured from** (review finding m1; `docs/DECISIONS.md`
+//! D-034). `ACCEPTANCE.md` says "the correctly rounded value, computed in the support
+//! folder with `f64` and rounded to `f32`"; `DETERMINISM.md` 4 says "within 2 ulp of the
+//! true value". This file measures both and the larger one counts: the distance from the
+//! `f64` value, and the distance from that value rounded to `f32`, each in gaps of `f32` at
+//! the rounded value. An engine that passes here meets both documents. For `sqrt` the two
+//! are one: the expected value is the rounded root and the limit is 0.
+//!
+//! **Which inputs** (review finding m2): `support/p03_det_inputs.rs` says what "its whole
+//! domain" is for each function. The 2 ulp are measured here at the finite inputs of the
+//! domain. A NaN, the infinities, `ln(0)` and the inputs outside the domain (`asin(2)`)
+//! are not measured here: their results are prescribed bit for bit (the fixed NaN, or the
+//! exact value at an infinity; the user's decisions of 2026-12-10, D-036 and D-037), and
+//! AT-03-09 gives them to the engine and compares the bits (`p03_determinism.rs`).
+//!
+//! The world-level part of AT-03-03's last line ("a rotation about a non-principal axis
+//! moves a body point at `w x r`", for a body with unequal moments stepped by the engine)
+//! is `at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r` in `p03_motion.rs`.
+
+#[path = "support/p03.rs"]
+mod p03;
+
+use p03::det_inputs;
+use p03::num::{self, Q4, V3};
+use p03::rng::{Rng, seeds};
+use p03::trig;
+use phys_math::{Mat3, Quat, Vec3, det};
+
+// ---- Tolerances (ACCEPTANCE.md AT-03-03), each with its reason -------------------------
+
+/// `sin, cos, sin_cos, tan, asin, acos, atan, atan2, exp, ln`: at most 2 ulp from the true
+/// value and from the true value rounded to `f32` (see the top of this file). Reason
+/// (ACCEPTANCE.md): "2 ulp is what a short polynomial in f32 can keep without extended
+/// precision".
+const DET_ULP: f64 = 2.0;
+/// `sqrt`: 0 ulp from the root rounded to `f32`. Reason: IEEE 754 requires the square root
+/// to be correctly rounded.
+const SQRT_ULP: f64 = 0.0;
+/// Products: 4 ulp of the largest term of the sum. Reason (ACCEPTANCE.md): "Quaternion
+/// products: 4 ulp of the largest term". ACCEPTANCE.md gives this number for the quaternion
+/// product only. [PROPOSED in the Phase 3 plan; review finding m3; D-034:] the same number
+/// is used for matrix times matrix, matrix times vector, `dot` and `cross`, which are sums
+/// of products of the same kind. The reference model (each sum in `f64`, rounded once) is
+/// measured against every one of these limits before the engine is called.
+const PRODUCT_ULP: f64 = 4.0;
+/// A result that is two products in a row (`q v q^-1`; `R(q)` then `R v`; the turn of
+/// MATH.md 3.3, a product and a division by a length): 8 ulp of the largest term.
+/// [PROPOSED in the Phase 3 plan: ACCEPTANCE.md gives no number for these helpers; this
+/// is twice the number it gives for one product. Kept at 8 by the user's decision of
+/// 2026-12-09, D-034.] The reference model is measured against it before the engine is
+/// called. Most of the 8 is used up by the unit quaternion itself: its length is 1 only to
+/// the last bit of an `f32`, and the model does not normalise it again.
+const TWO_PRODUCTS_ULP: f64 = 8.0;
+/// `Quat::normalized` and `Vec3::length`: 4 ulp of the result. [PROPOSED in the Phase 3
+/// plan.] Reason: a sum of squares, one square root and one division, each rounded once,
+/// come to at most 4 units of relative rounding, which is 2 to 4 ulp of the result. The
+/// reference model is measured against it before the engine is called.
+const LENGTH_ULP: f64 = 4.0;
+/// A body point moves at `w x r`: the speed found from one small turn may differ from
+/// `w x r` by `|w| h` of its size. Reason: the turn follows a circle, and over the time
+/// `h` the chord differs from the tangent by `|w| h / 2` of the speed; the limit is twice
+/// that. A convention error (the body-frame form) is wrong by the whole speed (MATH.md
+/// 2.3: "by up to 5.75 times the speed").
+const POINT_SPEED_SHARE_PER_WH: f64 = 1.0;
+/// And the rounding of two `f32` positions, divided by `h`: 16 ulp of `|r|` over `h`.
+const POINT_SPEED_ROUNDING_ULP: f64 = 16.0;
+/// The time of the small turn. `|w| h` is at most 0.02.
+const POINT_TURN_SECONDS: f32 = 1.0e-3;
+/// The share of cases in which the wrong (body-frame) derivative must be rejected. In the
+/// other cases the two forms nearly agree: the rotation is small or `w` lies along its
+/// axis. Measured by this test on the oracle's own two models, never on the engine.
+const WRONG_DERIVATIVE_REJECTED_SHARE: f64 = 0.90;
+
+/// AT-03-03: "1e5 seeded inputs per function over its whole domain".
+const INPUTS_PER_FUNCTION: usize = det_inputs::INPUTS_PER_FUNCTION;
+const POINT_CASES: usize = 1_000;
+
+// ---- The pass rule ---------------------------------------------------------------------
+
+/// Collects the worst error of one function and fails with the input that caused it.
+struct Worst {
+    name: &'static str,
+    limit: f64,
+    worst: f64,
+    at: String,
+}
+
+impl Worst {
+    fn new(name: &'static str, limit: f64) -> Worst {
+        Worst {
+            name,
+            limit,
+            worst: 0.0,
+            at: String::new(),
+        }
+    }
+
+    /// `got` against the value `want`, in ulp. The error is the larger of two: from `want`
+    /// itself, and from `want` rounded to `f32` (the top of this file says why). A true
+    /// zero must come back as a zero of the same sign.
+    fn value(&mut self, input: &dyn std::fmt::Debug, got: f32, want: f64) {
+        let rounded = f64::from(want as f32);
+        let mut error = num::ulp_error(got, want).max(num::ulp_error(got, rounded));
+        if want == 0.0 && (got != 0.0 || got.is_sign_negative() != want.is_sign_negative()) {
+            error = f64::INFINITY;
+        }
+        self.note(input, error, got, want);
+    }
+
+    /// `got` against `want` with the error measured in ulp of `scale`.
+    fn scaled(&mut self, input: &dyn std::fmt::Debug, got: f32, want: f64, scale: f64) {
+        let error = if got.is_finite() {
+            (f64::from(got) - want).abs() / num::ulp32(scale)
+        } else {
+            f64::INFINITY
+        };
+        self.note(input, error, got, want);
+    }
+
+    fn note(&mut self, input: &dyn std::fmt::Debug, error: f64, got: f32, want: f64) {
+        if error > self.worst || error.is_nan() {
+            self.worst = if error.is_nan() { f64::INFINITY } else { error };
+            self.at = format!("input {input:?}: got {got:e}, true value {want:e}");
+        }
+    }
+
+    fn passes(&self) -> bool {
+        self.worst <= self.limit
+    }
+
+    fn finish(&self, seed: u64) {
+        println!(
+            "  {:<24} worst error {:.3} ulp (limit {})",
+            self.name, self.worst, self.limit
+        );
+        assert!(
+            self.passes(),
+            "{}: {:.3} ulp, limit {} ulp, seed {seed:#x}; {}",
+            self.name,
+            self.worst,
+            self.limit,
+            self.at
+        );
+    }
+
+    /// The same rule for a reference model. If an honest way to compute the result could
+    /// not meet the limit, no engine could, and the limit would be wrong.
+    fn finish_model(&self, seed: u64) {
+        println!(
+            "  model {:<24} worst error {:.3} ulp (limit {})",
+            self.name, self.worst, self.limit
+        );
+        assert!(
+            self.passes(),
+            "the reference model of {} does not meet the limit: {:.3} ulp, limit {} ulp, seed {seed:#x}; {}",
+            self.name,
+            self.worst,
+            self.limit,
+            self.at
+        );
+    }
+}
+
+/// Checks of the oracle's own argument reduction, before the engine is called.
+fn check_trig_oracle(rng: &mut Rng) {
+    let mut worst_moderate: f64 = 0.0;
+    let mut worst_identity: f64 = 0.0;
+    for _ in 0..20_000 {
+        // Where every platform library is accurate, the oracle must agree with it. A
+        // mistake in the reduction would show as an error of order one.
+        let x = rng.log_range(0.5, 1.0e6) as f32 * rng.sign() as f32;
+        worst_moderate = worst_moderate
+            .max((trig::sin(x) - f64::from(x).sin()).abs())
+            .max((trig::cos(x) - f64::from(x).cos()).abs());
+        // Where the platform library is not trusted, identities that hold exactly for the
+        // true functions: sin^2 + cos^2 = 1, and the double angle (2 y is exact in f32).
+        let y = rng.log_range(1.0e6, 1.0e38) as f32;
+        let (s, c) = (trig::sin(y), trig::cos(y));
+        worst_identity = worst_identity
+            .max((s * s + c * c - 1.0).abs())
+            .max((trig::sin(2.0 * y) - 2.0 * s * c).abs())
+            .max((trig::cos(2.0 * y) - (c * c - s * s)).abs());
+        if c.abs() > 1e-3 {
+            worst_identity = worst_identity.max((trig::tan(y) - s / c).abs() * c.abs());
+        }
+    }
+    println!(
+        "  oracle: differs from the platform's f64 sin and cos by at most {worst_moderate:.1e} for |x| below 1e6"
+    );
+    println!("  oracle: identities for |x| from 1e6 to 1e38 hold to {worst_identity:.1e}");
+    assert!(
+        worst_moderate < 1e-9,
+        "the oracle's reduction disagrees with the platform for moderate x"
+    );
+    assert!(
+        worst_identity < 1e-13,
+        "the oracle's reduction breaks an identity for large x"
+    );
+}
+
+// Catches: a table or polynomial that is only good near zero, an argument reduction that
+// uses a short pi (wrong for large x), and a sin_cos that is not sin and cos.
+// It does NOT catch `std` math called directly on a platform whose library is good: the
+// review ran that fake on Windows and it passed (worst 0.53 ulp). Results that differ
+// between platforms are caught by AT-03-09, which hashes the output bits of every function
+// over these same inputs for the CI job to compare (`p03_determinism.rs`); the lint list
+// (G2.4) stops the call itself.
+#[test]
+fn at_03_03_sin_cos_tan_within_2_ulp() {
+    // The part of every seed that calls the engine runs after every seed's oracle checks.
+    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
+    for seed in seeds() {
+        println!("AT-03-03 sin, cos, sin_cos, tan: seed {seed:#x}");
+        check_trig_oracle(&mut Rng::new(seed, 0x0303_0006));
+        let xs = det_inputs::trig(seed);
+        let want: Vec<(f64, f64, f64)> = xs
+            .iter()
+            .map(|&x| (trig::sin(x), trig::cos(x), trig::tan(x)))
+            .collect();
+
+        engine.push(Box::new(move || {
+            let (mut sin, mut cos, mut tan) = (
+                Worst::new("sin", DET_ULP),
+                Worst::new("cos", DET_ULP),
+                Worst::new("tan", DET_ULP),
+            );
+            let (mut pair_sin, mut pair_cos) = (
+                Worst::new("sin_cos (sin)", DET_ULP),
+                Worst::new("sin_cos (cos)", DET_ULP),
+            );
+            for (&x, &(s, c, t)) in xs.iter().zip(&want) {
+                sin.value(&x, det::sin(x), s);
+                cos.value(&x, det::cos(x), c);
+                tan.value(&x, det::tan(x), t);
+                let (ps, pc) = det::sin_cos(x);
+                pair_sin.value(&x, ps, s);
+                pair_cos.value(&x, pc, c);
+            }
+            for w in [sin, cos, tan, pair_sin, pair_cos] {
+                w.finish(seed);
+            }
+        }));
+    }
+    for part in engine {
+        part();
+    }
+}
+
+// Catches: a polynomial that loses accuracy at the ends of the domain (asin and acos at 1,
+// exp at its overflow and underflow, ln of subnormals), an atan2 with the wrong quadrant or
+// the wrong sign of zero, and a sqrt that is not IEEE. For `std` math see the note above
+// `at_03_03_sin_cos_tan_within_2_ulp`.
+// Negative check (N-oracle): the root computed as `x * (1 / sqrt(x))` must be rejected.
+#[test]
+fn at_03_03_inverse_exp_ln_sqrt_within_their_ulp() {
+    // The part of every seed that calls the engine runs after every seed's oracle checks.
+    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
+    for seed in seeds() {
+        println!("AT-03-03 asin, acos, atan, atan2, exp, ln, sqrt: seed {seed:#x}");
+        let sets = det_inputs::inverse(seed);
+
+        let want_asin: Vec<f64> = sets.unit.iter().map(|&x| trig::asin(x)).collect();
+        let want_acos: Vec<f64> = sets.unit.iter().map(|&x| trig::acos(x)).collect();
+        let want_atan: Vec<f64> = sets.atan.iter().map(|&x| trig::atan(x)).collect();
+        let want_exp: Vec<f64> = sets.exp.iter().map(|&x| trig::exp(x)).collect();
+        let want_ln: Vec<f64> = sets.ln.iter().map(|&x| trig::ln(x)).collect();
+        let want_atan2: Vec<f64> = sets.pairs.iter().map(|&(y, x)| trig::atan2(y, x)).collect();
+        // The oracle's quadrant rules, before the engine is asked (DETERMINISM.md 3).
+        assert_eq!(trig::atan2(0.0, -1.0), std::f64::consts::PI);
+        assert_eq!(trig::atan2(-0.0, -1.0), -std::f64::consts::PI);
+
+        // sqrt. The expected value is the root **rounded to f32** (ACCEPTANCE.md: "the
+        // correctly rounded value, computed in the support folder with f64 and rounded to
+        // f32"), and the limit is 0 ulp. Three things are shown before the engine is asked:
+        // the expected values are right (an exact check, no library trusted); the square
+        // root the language has, which DETERMINISM.md 4 prescribes, passes the rule; a root
+        // that is not correctly rounded fails it.
+        let want_sqrt: Vec<f32> = sets.sqrt.iter().map(|&x| trig::sqrt_rounded(x)).collect();
+        let mut model = Worst::new("sqrt", SQRT_ULP);
+        let mut wrong = Worst::new("sqrt", SQRT_ULP);
+        let (mut wrong_inputs, mut wrong_worst) = (0usize, 0.0f64);
+        for (&x, &w) in sets.sqrt.iter().zip(&want_sqrt) {
+            assert!(
+                trig::sqrt_is_nearest(x, w),
+                "oracle: {w:e} is not the f32 nearest to the square root of {x:e}"
+            );
+            model.value(&x, x.sqrt(), f64::from(w));
+            let not_rounded = x * (1.0 / x.sqrt());
+            wrong.value(&x, not_rounded, f64::from(w));
+            if not_rounded.to_bits() != w.to_bits() {
+                wrong_inputs += 1;
+                if not_rounded.is_finite() {
+                    wrong_worst = wrong_worst.max(num::ulp_error(not_rounded, f64::from(w)));
+                }
+            }
+        }
+        println!(
+            "  oracle: the rounded root is the f32 nearest to the true root for all {} inputs (exact check)",
+            want_sqrt.len()
+        );
+        println!(
+            "  model f32::sqrt (the language's): worst error {:.3} ulp (limit {SQRT_ULP})",
+            model.worst
+        );
+        println!(
+            "  N-oracle: x * (1 / sqrt(x)) is not the rounded root for {wrong_inputs} of {} inputs, by up to \
+             {wrong_worst:.3} ulp; the rule rejects it",
+            want_sqrt.len()
+        );
+        assert!(
+            model.passes(),
+            "the language's square root fails the sqrt rule, seed {seed:#x}; {}",
+            model.at
+        );
+        assert!(
+            !wrong.passes() && wrong_inputs > 0,
+            "N-oracle: a root that is not correctly rounded passes the sqrt rule; seed {seed:#x}"
+        );
+
+        engine.push(Box::new(move || {
+            let mut worst = Worst::new("asin", DET_ULP);
+            for (&x, &w) in sets.unit.iter().zip(&want_asin) {
+                worst.value(&x, det::asin(x), w);
+            }
+            worst.finish(seed);
+            let mut worst = Worst::new("acos", DET_ULP);
+            for (&x, &w) in sets.unit.iter().zip(&want_acos) {
+                worst.value(&x, det::acos(x), w);
+            }
+            worst.finish(seed);
+            let mut worst = Worst::new("atan", DET_ULP);
+            for (&x, &w) in sets.atan.iter().zip(&want_atan) {
+                worst.value(&x, det::atan(x), w);
+            }
+            worst.finish(seed);
+            let mut worst = Worst::new("atan2", DET_ULP);
+            for (&(y, x), &w) in sets.pairs.iter().zip(&want_atan2) {
+                worst.value(&(y, x), det::atan2(y, x), w);
+            }
+            worst.finish(seed);
+            let mut worst = Worst::new("exp", DET_ULP);
+            for (&x, &w) in sets.exp.iter().zip(&want_exp) {
+                worst.value(&x, det::exp(x), w);
+            }
+            worst.finish(seed);
+            let mut worst = Worst::new("ln", DET_ULP);
+            for (&x, &w) in sets.ln.iter().zip(&want_ln) {
+                worst.value(&x, det::ln(x), w);
+            }
+            worst.finish(seed);
+            let mut worst = Worst::new("sqrt", SQRT_ULP);
+            for (&x, &w) in sets.sqrt.iter().zip(&want_sqrt) {
+                worst.value(&x, det::sqrt(x), f64::from(w));
+            }
+            worst.finish(seed);
+        }));
+    }
+    for part in engine {
+        part();
+    }
+}
+
+// Catches: `f32::min`, `f32::max` or `f32::clamp` used inside (Rust lets them return either
+// zero), a rule that prefers the second argument on a tie, and a clamp that is not built
+// from the two rules.
+#[test]
+fn at_03_03_min_max_clamp_follow_the_one_rule() {
+    // The part of every seed that calls the engine runs after every seed's oracle checks.
+    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
+    for seed in seeds() {
+        println!("AT-03-03 min, max, clamp: seed {seed:#x}");
+        let triples = det_inputs::triples(seed);
+        // The rule itself (DETERMINISM.md row 9), on the points that make it matter.
+        assert!(trig::min(0.0, -0.0).is_sign_positive() && trig::min(-0.0, 0.0).is_sign_negative());
+        assert!(trig::max(0.0, -0.0).is_sign_positive() && trig::max(-0.0, 0.0).is_sign_negative());
+
+        engine.push(Box::new(move || {
+        for &(a, b, x) in &triples {
+            let (got, want) = (det::min(a, b), trig::min(a, b));
+            assert_eq!(got.to_bits(), want.to_bits(), "min({a:e}, {b:e}) is {got:e}, the rule gives {want:e}; seed {seed:#x}");
+            let (got, want) = (det::max(a, b), trig::max(a, b));
+            assert_eq!(got.to_bits(), want.to_bits(), "max({a:e}, {b:e}) is {got:e}, the rule gives {want:e}; seed {seed:#x}");
+            // clamp with its bounds in order, and equal bounds of both zero signs.
+            let (lo, hi) = (trig::min(a, b), trig::max(b, a));
+            let (got, want) = (det::clamp(x, lo, hi), trig::clamp(x, lo, hi));
+            assert_eq!(
+                got.to_bits(),
+                want.to_bits(),
+                "clamp({x:e}, {lo:e}, {hi:e}) is {got:e}, the rule gives {want:e}; seed {seed:#x}"
+            );
+        }
+        }));
+    }
+    for part in engine {
+        part();
+    }
+}
+
+// ---- Quaternion and matrix helpers ------------------------------------------------------
+
+fn quat_of(q: [f32; 4]) -> Quat {
+    Quat {
+        x: q[0],
+        y: q[1],
+        z: q[2],
+        w: q[3],
+    }
+}
+
+fn vec_of(v: [f32; 3]) -> Vec3 {
+    Vec3 {
+        x: v[0],
+        y: v[1],
+        z: v[2],
+    }
+}
+
+fn q_parts(q: Quat) -> [f32; 4] {
+    [q.x, q.y, q.z, q.w]
+}
+
+fn v_parts(v: Vec3) -> [f32; 3] {
+    [v.x, v.y, v.z]
+}
+
+/// The largest absolute product among the terms of each component of `a * b`.
+fn quat_product_terms(a: Q4, b: Q4) -> [f64; 4] {
+    let big = |pairs: [(usize, usize); 4]| {
+        pairs
+            .iter()
+            .map(|&(i, j)| (a[i] * b[j]).abs())
+            .fold(0.0, f64::max)
+    };
+    [
+        big([(3, 0), (0, 3), (1, 2), (2, 1)]),
+        big([(3, 1), (0, 2), (1, 3), (2, 0)]),
+        big([(3, 2), (0, 1), (1, 0), (2, 3)]),
+        big([(3, 3), (0, 0), (1, 1), (2, 2)]),
+    ]
+}
+
+/// The plain `f32` Hamilton product: measured and printed, to show why the products are
+/// summed in `f64` (`docs/DECISIONS.md` D-033, point 10).
+fn quat_product_f32(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
+    [
+        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
+        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
+        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
+        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
+    ]
+}
+
+/// A component with a random sign and a size from 1e-3 to 1e3.
+fn wide(rng: &mut Rng) -> f32 {
+    (rng.sign() * rng.log_range(1.0e-3, 1.0e3)) as f32
+}
+
+fn wide_vec(rng: &mut Rng) -> [f32; 3] {
+    [wide(rng), wide(rng), wide(rng)]
+}
+
+fn unit_quat(rng: &mut Rng) -> [f32; 4] {
+    num::q4_to_f32(rng.quat())
+}
+
+/// A matrix of the engine's type from rows whose entries are `f32` values.
+fn mat_of(rows: num::M3) -> Mat3 {
+    let col = |j: usize| Vec3 {
+        x: rows[0][j] as f32,
+        y: rows[1][j] as f32,
+        z: rows[2][j] as f32,
+    };
+    Mat3 {
+        cols: [col(0), col(1), col(2)],
+    }
+}
+
+fn rows_of(m: Mat3) -> num::M3 {
+    let c = [v_parts(m.cols[0]), v_parts(m.cols[1]), v_parts(m.cols[2])];
+    let row = |i: usize| [f64::from(c[0][i]), f64::from(c[1][i]), f64::from(c[2][i])];
+    [row(0), row(1), row(2)]
+}
+
+/// Every entry rounded to `f32`, as the exact `f64` of that `f32`.
+fn round_rows(m: num::M3) -> num::M3 {
+    m.map(|row| row.map(|x| f64::from(x as f32)))
+}
+
+fn round4(q: Q4) -> [f32; 4] {
+    [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32]
+}
+
+/// The inputs of one case of the helpers test.
+struct HelperCase {
+    a: [f32; 4],
+    b: [f32; 4],
+    unit: [f32; 4],
+    v: [f32; 3],
+    u: [f32; 3],
+    w: [f32; 3],
+    h: f32,
+}
+
+/// The helpers under test, as the engine has them or as a model has them. `judge` measures
+/// through this, so the engine and the reference model meet one and the same rule. Matrices
+/// are rows whose entries are `f32` values.
+trait Helpers {
+    fn product(&self, a: [f32; 4], b: [f32; 4]) -> [f32; 4];
+    fn normalized(&self, q: [f32; 4]) -> [f32; 4];
+    fn rotate(&self, q: [f32; 4], v: [f32; 3]) -> [f32; 3];
+    /// `to_mat3` and then `mul_vec3`.
+    fn rotate_by_matrix(&self, q: [f32; 4], v: [f32; 3]) -> [f32; 3];
+    fn mat_vec(&self, m: num::M3, v: [f32; 3]) -> [f32; 3];
+    fn mat_mat(&self, m: num::M3, n: num::M3) -> num::M3;
+    fn dot(&self, a: [f32; 3], b: [f32; 3]) -> f32;
+    fn cross(&self, a: [f32; 3], b: [f32; 3]) -> [f32; 3];
+    fn length(&self, v: [f32; 3]) -> f32;
+    fn turned(&self, q: [f32; 4], w: [f32; 3], h: f32) -> [f32; 4];
+}
+
+struct Engine;
+
+impl Helpers for Engine {
+    fn product(&self, a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
+        q_parts(quat_of(a) * quat_of(b))
+    }
+    fn normalized(&self, q: [f32; 4]) -> [f32; 4] {
+        q_parts(quat_of(q).normalized())
+    }
+    fn rotate(&self, q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
+        v_parts(quat_of(q).rotate(vec_of(v)))
+    }
+    fn rotate_by_matrix(&self, q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
+        v_parts(quat_of(q).to_mat3().mul_vec3(vec_of(v)))
+    }
+    fn mat_vec(&self, m: num::M3, v: [f32; 3]) -> [f32; 3] {
+        v_parts(mat_of(m).mul_vec3(vec_of(v)))
+    }
+    fn mat_mat(&self, m: num::M3, n: num::M3) -> num::M3 {
+        rows_of(mat_of(m) * mat_of(n))
+    }
+    fn dot(&self, a: [f32; 3], b: [f32; 3]) -> f32 {
+        vec_of(a).dot(vec_of(b))
+    }
+    fn cross(&self, a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
+        v_parts(vec_of(a).cross(vec_of(b)))
+    }
+    fn length(&self, v: [f32; 3]) -> f32 {
+        vec_of(v).length()
+    }
+    fn turned(&self, q: [f32; 4], w: [f32; 3], h: f32) -> [f32; 4] {
+        q_parts(quat_of(q).turned(vec_of(w), h))
+    }
+}
+
+/// The reference model (review finding m3): every result is computed in `f64` from the
+/// `f32` inputs as they are and rounded to `f32` once (`docs/DECISIONS.md` D-033, point
+/// 10). Nothing is normalised that the formula does not normalise: `rotate` is `q v q*`
+/// with the quaternion as given, `to_mat3` is the matrix of `MATH.md` 2.2 with its nine
+/// entries rounded, and the turn divides by `sqrt(1 + |t|^2)` as `MATH.md` 3.3 writes it.
+struct RoundedOnce;
+
+impl Helpers for RoundedOnce {
+    fn product(&self, a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
+        round4(num::qmul(num::q4_of(a), num::q4_of(b)))
+    }
+    fn normalized(&self, q: [f32; 4]) -> [f32; 4] {
+        round4(num::qnormalize(num::q4_of(q)))
+    }
+    fn rotate(&self, q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
+        num::v3_to_f32(num::qrot(num::q4_of(q), num::v3_of(v)))
+    }
+    fn rotate_by_matrix(&self, q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
+        let m = round_rows(num::qmat(num::q4_of(q)));
+        num::v3_to_f32(num::mat_vec(m, num::v3_of(v)))
+    }
+    fn mat_vec(&self, m: num::M3, v: [f32; 3]) -> [f32; 3] {
+        num::v3_to_f32(num::mat_vec(m, num::v3_of(v)))
+    }
+    fn mat_mat(&self, m: num::M3, n: num::M3) -> num::M3 {
+        round_rows(num::mat_mul(m, n))
+    }
+    fn dot(&self, a: [f32; 3], b: [f32; 3]) -> f32 {
+        num::dot(num::v3_of(a), num::v3_of(b)) as f32
+    }
+    fn cross(&self, a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
+        num::v3_to_f32(num::cross(num::v3_of(a), num::v3_of(b)))
+    }
+    fn length(&self, v: [f32; 3]) -> f32 {
+        num::norm(num::v3_of(v)) as f32
+    }
+    fn turned(&self, q: [f32; 4], w: [f32; 3], h: f32) -> [f32; 4] {
+        let t = num::scale(num::v3_of(w), f64::from(h) / 2.0);
+        let p = num::qmul([t[0], t[1], t[2], 1.0], num::q4_of(q));
+        let n = (1.0 + num::dot(t, t)).sqrt();
+        round4([p[0] / n, p[1] / n, p[2] / n, p[3] / n])
+    }
+}
+
+/// The worst error of every helper over the cases, each with its limit. The expected
+/// values are the oracle's; nothing here comes from `imp` but the results being judged.
+fn judge(cases: &[HelperCase], imp: &dyn Helpers) -> Vec<Worst> {
+    let mut product = Worst::new("Quat * Quat", PRODUCT_ULP);
+    let mut normalized = Worst::new("Quat::normalized", LENGTH_ULP);
+    let mut rotate = Worst::new("Quat::rotate", TWO_PRODUCTS_ULP);
+    let mut rotate_minus = Worst::new("rotate by -q", TWO_PRODUCTS_ULP);
+    let mut by_matrix = Worst::new("to_mat3 then mul_vec3", TWO_PRODUCTS_ULP);
+    let mut mat_vec = Worst::new("Mat3::mul_vec3", PRODUCT_ULP);
+    let mut mat_mat = Worst::new("Mat3 * Mat3", PRODUCT_ULP);
+    let mut dot = Worst::new("Vec3::dot", PRODUCT_ULP);
+    let mut cross = Worst::new("Vec3::cross", PRODUCT_ULP);
+    let mut length = Worst::new("Vec3::length", LENGTH_ULP);
+    let mut turned = Worst::new("Quat::turned", TWO_PRODUCTS_ULP);
+    for c in cases {
+        let (a, b) = (num::q4_of(c.a), num::q4_of(c.b));
+        let got = imp.product(c.a, c.b);
+        let (want, terms) = (num::qmul(a, b), quat_product_terms(a, b));
+        for i in 0..4 {
+            product.scaled(&(c.a, c.b), got[i], want[i], terms[i]);
+        }
+        let got = imp.normalized(c.b);
+        let want = num::qnormalize(b);
+        for i in 0..4 {
+            normalized.scaled(&c.b, got[i], want[i], want[i]);
+        }
+
+        // Rotations: unit quaternion, R(q) v by the oracle's matrix.
+        let (q, v, u) = (
+            num::qnormalize(num::q4_of(c.unit)),
+            num::v3_of(c.v),
+            num::v3_of(c.u),
+        );
+        let want = num::mat_vec(num::qmat(q), v);
+        let scale = num::max_abs(v);
+        let got = imp.rotate(c.unit, c.v);
+        let minus = [-c.unit[0], -c.unit[1], -c.unit[2], -c.unit[3]];
+        let got_minus = imp.rotate(minus, c.v);
+        let got_matrix = imp.rotate_by_matrix(c.unit, c.v);
+        for i in 0..3 {
+            rotate.scaled(&(c.unit, c.v), got[i], want[i], scale);
+            rotate_minus.scaled(&(minus, c.v), got_minus[i], want[i], scale);
+            by_matrix.scaled(&(c.unit, c.v), got_matrix[i], want[i], scale);
+        }
+
+        // Matrices: a rotation matrix rounded to f32, times a vector and times another.
+        let (ra, rb) = (
+            round_rows(num::qmat(q)),
+            round_rows(num::qmat(num::qnormalize(a))),
+        );
+        let got = imp.mat_vec(ra, c.v);
+        for i in 0..3 {
+            let term = (0..3).map(|j| (ra[i][j] * v[j]).abs()).fold(0.0, f64::max);
+            mat_vec.scaled(&(c.unit, c.v), got[i], num::dot(ra[i], v), term);
+        }
+        let got = imp.mat_mat(ra, rb);
+        let want = num::mat_mul(ra, rb);
+        for i in 0..3 {
+            for j in 0..3 {
+                let term = (0..3)
+                    .map(|k| (ra[i][k] * rb[k][j]).abs())
+                    .fold(0.0, f64::max);
+                mat_mat.scaled(&(c.unit, c.a), got[i][j] as f32, want[i][j], term);
+            }
+        }
+
+        // Vectors.
+        let term = (0..3).map(|i| (v[i] * u[i]).abs()).fold(0.0, f64::max);
+        dot.scaled(&(c.v, c.u), imp.dot(c.v, c.u), num::dot(v, u), term);
+        let got = imp.cross(c.v, c.u);
+        let want = num::cross(v, u);
+        for i in 0..3 {
+            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
+            cross.scaled(
+                &(c.v, c.u),
+                got[i],
+                want[i],
+                (v[j] * u[k]).abs().max((v[k] * u[j]).abs()),
+            );
+        }
+        length.scaled(&c.v, imp.length(c.v), num::norm(v), num::norm(v));
+
+        // The turn of MATH.md 3.3 for three equal moments: (t, 1) * q / sqrt(1 + |t|^2).
+        let (w, h) = (num::v3_of(c.w), f64::from(c.h));
+        let t = num::scale(w, h / 2.0);
+        let want = num::qnormalize(num::qmul([t[0], t[1], t[2], 1.0], num::q4_of(c.unit)));
+        let got = imp.turned(c.unit, c.w, c.h);
+        for i in 0..4 {
+            turned.scaled(&(c.unit, c.w, c.h), got[i], want[i], 1.0);
+        }
+    }
+    vec![
+        product,
+        normalized,
+        rotate,
+        rotate_minus,
+        by_matrix,
+        mat_vec,
+        mat_mat,
+        dot,
+        cross,
+        length,
+        turned,
+    ]
+}
+
+// Catches: a product with a sign or an index wrong (a non-Hamilton product, a transposed
+// matrix), `q v q^-1` written as `q^-1 v q`, a rotation that depends on the sign of q, a
+// matrix R(q) that is not the rotation of q, and a normalisation that is not one.
+#[test]
+fn at_03_03_quaternion_and_matrix_helpers() {
+    // The part of every seed that calls the engine runs after every seed's oracle checks.
+    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
+    for seed in seeds() {
+        println!("AT-03-03 quaternion and matrix helpers: seed {seed:#x}");
+        let mut rng = Rng::new(seed, 0x0303_0004);
+
+        let mut cases = Vec::with_capacity(INPUTS_PER_FUNCTION);
+        for k in 0..INPUTS_PER_FUNCTION {
+            let general = |rng: &mut Rng| [wide(rng), wide(rng), wide(rng), wide(rng)];
+            let (a, b) = if k.is_multiple_of(2) {
+                (unit_quat(&mut rng), unit_quat(&mut rng))
+            } else {
+                (general(&mut rng), general(&mut rng))
+            };
+            let spin = rng.log_range(0.1, 50.0);
+            cases.push(HelperCase {
+                a,
+                b,
+                unit: unit_quat(&mut rng),
+                v: wide_vec(&mut rng),
+                u: wide_vec(&mut rng),
+                w: num::v3_to_f32(num::scale(rng.unit_vec(), spin)),
+                h: rng.range(1.0 / 480.0, 1.0 / 30.0) as f32,
+            });
+        }
+
+        // The reference models first. A product summed in f64 and rounded once is within
+        // half an ulp of the result, so within 2 ulp of the largest term: it must meet the
+        // limit. The plain f32 product (one rounding for each operation) is measured for
+        // unit quaternions and for the others, and printed.
+        let (mut once, mut plain) = (0.0f64, [0.0f64; 2]);
+        for (k, c) in cases.iter().enumerate() {
+            let want = num::qmul(num::q4_of(c.a), num::q4_of(c.b));
+            let terms = quat_product_terms(num::q4_of(c.a), num::q4_of(c.b));
+            let got = quat_product_f32(c.a, c.b);
+            for i in 0..4 {
+                let unit = num::ulp32(terms[i]);
+                plain[k % 2] = plain[k % 2].max((f64::from(got[i]) - want[i]).abs() / unit);
+                once = once.max((f64::from(want[i] as f32) - want[i]).abs() / unit);
+            }
+            // The oracle's two forms of a rotation agree with each other.
+            let (q, v) = (num::q4_of(c.unit), num::v3_of(c.v));
+            let by_product = num::qrot(num::qnormalize(q), v);
+            let by_matrix = num::mat_vec(num::qmat(num::qnormalize(q)), v);
+            assert!(
+                num::norm(num::sub(by_product, by_matrix)) <= 1e-12 * num::norm(v),
+                "oracle: q v q^-1 is not R(q) v"
+            );
+        }
+        println!(
+            "  quaternion product, worst error in ulp of the largest term (limit {PRODUCT_ULP}): \
+             summed in f64 and rounded once {once:.3}; plain f32 {:.3} for unit quaternions, \
+             {:.3} for others",
+            plain[0], plain[1]
+        );
+        assert!(
+            once <= PRODUCT_ULP,
+            "a product rounded once does not meet the limit"
+        );
+        // Every helper of the reference model against the limit the engine gets (review
+        // finding m3): the rule, the cases and the expected values are the engine's.
+        for w in judge(&cases, &RoundedOnce) {
+            w.finish_model(seed);
+        }
+
+        engine.push(Box::new(move || {
+            let worsts = judge(&cases, &Engine);
+            let (mut conjugate_exact, mut transpose_exact) = (true, true);
+            for c in &cases {
+                let conj = q_parts(quat_of(c.a).conjugate());
+                conjugate_exact &= conj == [-c.a[0], -c.a[1], -c.a[2], c.a[3]];
+                let ra = round_rows(num::qmat(num::qnormalize(num::q4_of(c.unit))));
+                transpose_exact &= rows_of(mat_of(ra).transpose()) == num::mat_t(ra);
+            }
+            assert!(
+                conjugate_exact,
+                "Quat::conjugate is not (-x, -y, -z, w) exactly; seed {seed:#x}"
+            );
+            assert!(
+                transpose_exact,
+                "Mat3::transpose is not the transpose exactly; seed {seed:#x}"
+            );
+            for w in worsts {
+                w.finish(seed);
+            }
+        }));
+    }
+    for part in engine {
+        part();
+    }
+}
+
+/// The pass rule: the speed of a body point found from one small turn is `w x r`.
+fn point_speed_rule(before: V3, after: V3, w: V3, h: f64) -> Result<(), String> {
+    let speed = num::scale(num::sub(after, before), 1.0 / h);
+    let want = num::cross(w, before);
+    let allowed = POINT_SPEED_SHARE_PER_WH * num::norm(w) * h * num::norm(want)
+        + POINT_SPEED_ROUNDING_ULP * num::ulp32(num::norm(before)) / h;
+    let error = num::norm(num::sub(speed, want));
+    if error <= allowed {
+        Ok(())
+    } else {
+        Err(format!(
+            "speed {speed:?}, w x r = {want:?}, off by {error:e} (allowed {allowed:e})"
+        ))
+    }
+}
+
+// Catches: body-frame and world-frame conventions mixed up (the angular velocity
+// multiplied on the right, MATH.md 2.3), and a turn by half or twice the angle.
+// Negative check (N-oracle): the right-multiplied derivative must be rejected.
+// This test turns through `Quat::turned`, the path of a body with three equal moments. A
+// body with unequal moments, stepped by the engine, is checked by
+// `at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r` in `p03_motion.rs` (review
+// finding m4).
+#[test]
+fn at_03_03_body_point_moves_at_w_cross_r() {
+    // The part of every seed that calls the engine runs after every seed's oracle checks.
+    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
+    for seed in seeds() {
+        println!("AT-03-03 a body point moves at w x r: seed {seed:#x}");
+        let mut rng = Rng::new(seed, 0x0303_0005);
+        let h = f64::from(POINT_TURN_SECONDS);
+        let mut cases = Vec::new();
+        let mut wrong_rejected = 0usize;
+        for _ in 0..POINT_CASES {
+            let q = unit_quat(&mut rng);
+            let w = num::v3_to_f32(num::scale(rng.unit_vec(), rng.range(0.5, 20.0)));
+            let p = num::v3_to_f32(num::scale(rng.unit_vec(), rng.range(0.1, 2.0)));
+            let (qd, wd, pd) = (num::qnormalize(num::q4_of(q)), num::v3_of(w), num::v3_of(p));
+            let before = num::qrot(qd, pd);
+            // The reference model: the left-multiplied turn of MATH.md, in f64. Must pass.
+            let t = num::scale(wd, h / 2.0);
+            let left = num::qnormalize(num::qmul([t[0], t[1], t[2], 1.0], qd));
+            if let Err(why) = point_speed_rule(before, num::qrot(left, pd), wd, h) {
+                panic!("the reference model fails its own rule, seed {seed:#x}: {why}");
+            }
+            // The wrong model: q_dot = 1/2 q (w, 0), the body-frame form.
+            let d = num::qmul(qd, [wd[0], wd[1], wd[2], 0.0]);
+            let right = num::qnormalize([
+                qd[0] + 0.5 * h * d[0],
+                qd[1] + 0.5 * h * d[1],
+                qd[2] + 0.5 * h * d[2],
+                qd[3] + 0.5 * h * d[3],
+            ]);
+            if point_speed_rule(before, num::qrot(right, pd), wd, h).is_err() {
+                wrong_rejected += 1;
+            }
+            cases.push((q, w, p));
+        }
+        let share = wrong_rejected as f64 / POINT_CASES as f64;
+        println!(
+            "  N-oracle: the right-multiplied derivative is rejected in {:.1}% of {POINT_CASES} cases",
+            100.0 * share
+        );
+        assert!(
+            share >= WRONG_DERIVATIVE_REJECTED_SHARE,
+            "the rule does not reject the body-frame derivative"
+        );
+
+        engine.push(Box::new(move || {
+            for (q, w, p) in cases {
+                let before = v_parts(quat_of(q).rotate(vec_of(p)));
+                let after = v_parts(
+                    quat_of(q)
+                        .turned(vec_of(w), POINT_TURN_SECONDS)
+                        .rotate(vec_of(p)),
+                );
+                if let Err(why) =
+                    point_speed_rule(num::v3_of(before), num::v3_of(after), num::v3_of(w), h)
+                {
+                    panic!("q {q:?}, w {w:?}, body point {p:?}, seed {seed:#x}: {why}");
+                }
+            }
+        }));
+    }
+    for part in engine {
+        part();
+    }
+}
diff --git a/acceptance/tests/p03_motion.rs b/acceptance/tests/p03_motion.rs
new file mode 100644
index 0000000..a824153
--- /dev/null
+++ b/acceptance/tests/p03_motion.rs
@@ -0,0 +1,2568 @@
+//! AT-03-01, 04, 05, 06, 11 and 13, and the world-level part of AT-03-03: the motion of one
+//! free body (gate items G3.1, G3.3, G3.4). `docs/spec/ACCEPTANCE.md`, section 3, Phase 3.
+//! Oracles, pass rules and models are in `support/p03_rigid.rs` and `support/p03_push.rs`;
+//! neither uses the engine.
+//!
+//! Every test runs its reference model (which the pass rule must accept, or the limit
+//! could not be met) and its wrong models (which the pass rule must reject: the N-oracle
+//! checks) **before** it calls the engine for the first time. Four tests have no model to
+//! run. Three compare worlds of the engine with each other, so their negative checks need
+//! an engine: `at_03_11_force_torque_and_impulse_wake_a_sleeping_body`,
+//! `at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored` and
+//! `at_03_11_force_and_torque_do_not_outlive_their_tick`. The fourth,
+//! `at_03_11_set_body_state_wakes_as_its_mode_says`, reads a flag whose expected value is
+//! the rule itself.
+//!
+//! Added in the plan fix run 3 (second test review; the user's decisions of 2026-12-10,
+//! `docs/DECISIONS.md` D-036):
+//! - B1: AT-03-04's shrink check runs from 60 to 120 Hz for the engine and at all three
+//!   rates for the reference model (`SHRINK_RATES_ENGINE`, `SHRINK_RATES_MODEL`).
+//! - M2: `at_03_11_force_at_a_point_and_torque_turn_the_body` checks the value of the
+//!   turning effect of a force at a point and of a torque.
+//! - m1, m2: `at_03_02_a_part_attached_or_removed_keeps_the_motion` calls `destroy_shape`
+//!   and `create_shape` on a moving body.
+//! - m6, m8: the two tests named last above.
+
+#[path = "support/p03.rs"]
+mod p03;
+
+use p03::mass::{self, Geom, Part, Principal};
+use p03::num::*;
+use p03::push::{self, Pose, RecentreModel, Stored, Turn, TurnLimits, TurnModel, stored_of};
+use p03::rigid::{self, ConservationLimits, Model, OrientationLimits, PointSpeedLimits, Spin};
+use p03::rng::{Draw, Rng, seeds};
+use p03::scenes::{self, FallParams, FallScene, RotorScene, RotorSpec, Start};
+use phys_world::{BodyDesc, BodyHandle, BodyType, PhysError, World};
+
+// ---- Tolerances and case counts, each with its reason ------------------------------------
+
+// AT-03-01. The bound is `(N + 1) ulp(Ymax) + h N^2 ulp(Vmax)`, computed for every tick by
+// `rigid::fall_table`. Reason (ACCEPTANCE.md): "one rounding per addition, worst case". It
+// holds no constant that could be named here.
+/// AT-03-01: "ticks 1/30, 1/60, 1/120 and 1/240 with the default substeps".
+const FALL_RATES_HZ: [u32; 4] = [30, 60, 120, 240];
+/// AT-03-01: "Every seed must hold at least 100 resolving cases at every tick rate; the
+/// generator draws more cases until it does."
+const FALL_RESOLVING_PER_SEED: usize = 100;
+const FALL_CASES_PER_SEED: usize = 100;
+/// The generator gives up here and the test fails: with fewer than one resolving case in
+/// 200, the test could not tell the two integrators apart at that step.
+const FALL_DRAW_LIMIT: usize = 20_000;
+/// The models are checked for these substep counts before the engine is asked for its
+/// own; if the engine's default is another count, it is checked as well.
+const CANDIDATE_SUBSTEPS: [u32; 4] = [1, 2, 4, 8];
+
+/// AT-03-04: "ticks 1/60, 1/120 and 1/240 with one substep".
+const FLIP_RATES_HZ: [u32; 3] = [60, 120, 240];
+/// AT-03-04, [PROPOSED] in ACCEPTANCE.md: 2% at 60 Hz, 1% at 120 Hz, 0.5% at 240 Hz.
+/// Reason (ACCEPTANCE.md): "a timing error of 2% of a 1.5 to 4 s flip is under 0.1 s".
+const FLIP_TOL: [f64; 3] = [0.02, 0.01, 0.005];
+/// AT-03-04: "over the first four intervals".
+const FLIP_INTERVALS: usize = 4;
+/// A flip run lasts 5.2 intervals: the first sign change comes within one interval of the
+/// start and four whole intervals follow it. The Phase 1 model script runs as long.
+const FLIP_RUN_INTERVALS: f64 = 5.2;
+const FLIP_CASES_PER_SEED: usize = 100;
+/// The closed form of the flip interval against Runge-Kutta steps of 0.25 ms: 1e-9
+/// relative. Reason: the step's own error is about `(w dt)^4` per unit of time, which is
+/// `(11 rad/s x 0.25 ms)^4 = 6e-11` at the fastest spin of AT-03-04, over runs of up to
+/// 20 s; the straight line between two steps at a sign change adds less, because the
+/// middle rate has no curvature where it is zero. (Review finding m10: the first text had
+/// steps of 1 ms and 1e-6, a thousand times looser, where ACCEPTANCE.md reports 3e-12 for
+/// the Phase 1 check script. This is the oracle's check of itself, not a limit of the
+/// engine.)
+const RK4_STEP: f64 = 2.5e-4;
+const RK4_REL: f64 = 1.0e-9;
+
+/// The world-level part of AT-03-03 (review finding m4): "a rotation about a non-principal
+/// axis moves a body point at `w x r`", for a body with unequal moments that the engine
+/// steps. ACCEPTANCE.md gives no number for it. [PROPOSED in the Phase 3 plan fix run,
+/// D-034.] The three limits of `rigid::body_point_rule`, with their reasons:
+/// - the chord of the turn against its tangent is `|w| h / 2` of the speed; the limit is
+///   twice that, as in `p03_math.rs`;
+/// - a free body with unequal moments changes its angular velocity by `h w_dot` in a step,
+///   so the mean speed of the point differs from `w x r` by up to `h |w_dot| |r| / 2`; the
+///   limit is twice that;
+/// - the stored orientation is the result of five turns and one normalisation
+///   (`MATH.md` 3.3), each a product rounded once: up to 7 roundings of half an ulp of 1
+///   on each of 4 components, 8.4e-7 as a 4-vector, which moves a point at `|r|` by up to
+///   twice that, 28 ulp of `|r|`. The limit is 32 ulp of `|r|`, divided by `h`.
+const POINT_LIMITS: PointSpeedLimits = PointSpeedLimits {
+    share_per_wh: 1.0,
+    share_per_wdot_h: 1.0,
+    rounding_ulp: 32.0,
+};
+/// Body points for each body, 0.1 to 2 m from the centre of mass.
+const POINT_POINTS_PER_BODY: usize = 10;
+/// The wrong models of the world-level part of AT-03-03, each with the share of checks in
+/// which the rule must reject it. In the other checks the point lies near the axis of
+/// rotation, where every model gives nearly no speed. The shares were measured on the
+/// oracle's own models, never on the engine.
+const WRONG_POINT_MODELS: [(Model, &str, f64); 3] = [
+    (
+        Model::RightMultiplied,
+        "the body-frame derivative q (w, 0)",
+        0.90,
+    ),
+    (
+        Model::SplittingBodyAxes,
+        "turns about the body axes, principal axes tilted",
+        0.90,
+    ),
+    (Model::HalfAngle, "half the angle", 0.90),
+];
+
+/// AT-03-05, [PROPOSED] in ACCEPTANCE.md: energy within 0.5% of its start at every tick,
+/// momentum size within 0.1%, momentum direction within 0.1 degree. Reason
+/// (ACCEPTANCE.md): the rule "keeps the momentum vector exactly (rounding only) and its
+/// energy error is bounded, not growing"; the limits "leave room for f32 over about 2,500
+/// steps".
+const CONSERVATION: ConservationLimits = ConservationLimits {
+    energy: 0.005,
+    momentum_size: 0.001,
+    momentum_angle: 0.1 * std::f64::consts::PI / 180.0,
+};
+/// AT-03-05: "each case runs 4.2 flip intervals, or 10 s where there is no flip".
+const CONSERVATION_RUN_INTERVALS: f64 = 4.2;
+const NO_FLIP_SECONDS: f64 = 10.0;
+const TOP_CASES_PER_SEED: usize = 100;
+/// The wrong models of AT-03-05, which "must be rejected".
+const WRONG_ROTATION_MODELS: [(Model, &str); 3] = [
+    (
+        Model::ExplicitEuler,
+        "explicit Euler on the gyroscopic term",
+    ),
+    (
+        Model::ImplicitOneNewton,
+        "implicit Euler with one Newton step",
+    ),
+    (
+        Model::SplittingBodyAxes,
+        "turns about the body axes, principal axes tilted",
+    ),
+];
+
+/// AT-03-06: "angle error at most (w h)^2 / 10 of the angle turned, plus 1e-4 rad; length
+/// within 1e-6". Reason (ACCEPTANCE.md): one rational turn per step is `2 atan(a / 2)` for
+/// an intended `a`; "the model gives (w h)^2 / 12 about every axis".
+const ORIENTATION: OrientationLimits = OrientationLimits {
+    length: 1.0e-6,
+    angle_share: 0.1,
+    angle_floor: 1.0e-4,
+};
+/// AT-03-06: "h from 1/60 to 1/480", as (tick rate in Hz, substeps), coarsest first.
+const STEP_COMBOS: [(u32, u32); 10] = [
+    (60, 1),
+    (60, 2),
+    (120, 1),
+    (60, 4),
+    (120, 2),
+    (240, 1),
+    (60, 8),
+    (120, 4),
+    (240, 2),
+    (480, 1),
+];
+const ORIENTATION_CASES_PER_SEED: usize = 100;
+
+/// AT-03-11: "8 ulp of the largest term". Reason (ACCEPTANCE.md): "a handful of
+/// multiplications and one matrix product per result". `push::impulse_rule` and
+/// `push::push_rule` say which term that is.
+const PUSH_ULP: f64 = 8.0;
+/// A force or gravity is followed for at most this many substeps. [PROPOSED in the Phase 3
+/// plan.] Reason: every substep rounds the velocity once more, so 8 ulp in total cannot
+/// hold for any number of steps; it can for 8. ACCEPTANCE.md says "for `N` steps" and gives
+/// no range for `N` (review finding m6); the range is proposed for it as BC-41 in
+/// `docs/research/BRIEF_CHANGES.md`.
+const PUSH_MAX_STEPS: u32 = 8;
+/// The mass properties the engine reports must be the oracle's within AT-03-02's limit.
+const PUSH_MASS_REL: f64 = 1.0e-4;
+/// Scalar inertia must be rejected when the moments differ by more than this. Below it,
+/// a scalar is nearly right and the negative check claims nothing.
+const DISTINCT_MOMENTS: f64 = 0.01;
+/// The unscaled-gravity model must be rejected when the scale is this far from 1.
+const DISTINCT_SCALE: f64 = 1.0e-3;
+const PUSH_CASES_PER_SEED: usize = 100;
+
+/// The turning effect of a force at a point and of a torque: `L' = L + N h (r x F + T)`
+/// over a tick of `N` substeps (`push::turn_rule`; second test review, finding M2; the
+/// user's decision of 2026-12-10, `docs/DECISIONS.md` D-036). ACCEPTANCE.md states the
+/// rule for an impulse only, so both numbers are [PROPOSED in the Phase 3 plan fix run 3];
+/// no limit that existed is changed. All in ulp of the largest term:
+/// - `command`: AT-03-11's own 8, for the same reason ("a handful of multiplications and
+///   one matrix product per result"). What it has to hold: `r` is the difference of two
+///   stored positions, up to 2 ulp; the torque sum is stored as an `f32`, up to 1; and
+///   the engine keeps the inverse moments as `f32` where the test has the moments the
+///   engine reports, two roundings of one number, up to 2 ulp at the start of the tick
+///   and 2 at its end. 7 in the worst case.
+/// - `per_substep`: 5 more for every substep of the tick. A tick is more than one result:
+///   every substep stores the angular velocity and the orientation as `f32` again
+///   (`SNAPSHOT.md` 4), and the test computes the angular momentum from what is stored.
+///   Half a gap on each component of `w` is at most `2^-24` of `|w|`, 1 ulp of
+///   `I_max |w|`. Half a gap on each component of a unit quaternion is at most `2^-24` as
+///   a 4-vector, a turn of up to `2^-23` rad, which moves `I_world w` by up to twice that
+///   share of `I_max |w|`: 4 ulp.
+///
+/// The reference model (arithmetic in `f64`, every stored number an `f32`: D-033) is
+/// measured against these limits before the engine is called, for 1, 2, 4 and 8 substeps.
+const TURN_LIMITS: TurnLimits = TurnLimits {
+    command: PUSH_ULP,
+    per_substep: 5.0,
+};
+/// The wrong models of the turning effect, each with the share of the turns it applies to
+/// in which the rule must reject it, and whether it applies to a turn with a force, with
+/// a torque. In the turns that remain the wrong model is nearly right: the force points
+/// along its arm, the torque along the axis the body is turned about, or the body spins
+/// so fast that the command is lost in the rounding of its angular momentum. The shares
+/// were measured on the oracle's own models, never on the engine.
+const WRONG_TURN_MODELS: [(TurnModel, &str, f64, bool, bool); 4] = [
+    (
+        TurnModel::ForceAtCentre,
+        "a force at a point acts at the centre of mass: no r x F",
+        0.90,
+        true,
+        false,
+    ),
+    (
+        TurnModel::ArmFromOrigin,
+        "r taken from the body's origin, not from its centre of mass",
+        0.90,
+        true,
+        false,
+    ),
+    (
+        TurnModel::TorqueUnrotated,
+        "the inverse principal moments on the world torque, unrotated",
+        0.90,
+        true,
+        true,
+    ),
+    (
+        TurnModel::TorqueInBodyAxes,
+        "the torque read in the body's axes",
+        0.90,
+        false,
+        true,
+    ),
+];
+
+/// The wake rule (the user's decision of 2026-12-09, D-034): bodies for each seed, the
+/// ticks a body sleeps before the command, and the ticks compared after it. The rule for
+/// a disabled body (the user's decision of 2026-12-10, D-035) uses the first and the last
+/// of the three. They are counts of cases and of ticks, not tolerances: both tests
+/// compare bit for bit.
+const WAKE_CASES_PER_SEED: usize = 20;
+const WAKE_SLEEP_TICKS: u64 = 2;
+const WAKE_TICKS_AFTER: u64 = 3;
+
+/// AT-03-13: "8 ulp of v0 per step taken". Reason (ACCEPTANCE.md): "one division per step".
+const DAMPING_ULP_PER_STEP: f64 = 8.0;
+/// AT-03-13: "up to 600 steps".
+const DAMPING_MAX_STEPS: u32 = 600;
+/// AT-03-13: the explicit form "must be rejected for c h >= 0.01".
+const EXPLICIT_REJECTED_FROM: f64 = 0.01;
+const DAMPING_CASES_PER_SEED: usize = 100;
+
+// ---- Shared helpers ----------------------------------------------------------------------
+
+fn oracle_h(rate_hz: u32, substeps: u32) -> f64 {
+    f64::from(scenes::expected_h(scenes::tick_nanos(rate_hz), substeps))
+}
+
+fn ticks_for(seconds: f64, rate_hz: u32) -> usize {
+    (seconds * f64::from(rate_hz)).ceil() as usize
+}
+
+/// The exact `f64` of the nearest `f32`, component by component.
+fn rounded(v: V3) -> V3 {
+    v3_of(v3_to_f32(v))
+}
+
+fn run_scene(scene: &mut dyn scenes::Scene, ticks: usize) {
+    scenes::drive(scene, ticks as u64, &mut scenes::plain_step);
+}
+
+// ---- AT-03-01 ----------------------------------------------------------------------------
+
+struct FallSet {
+    cases: Vec<(FallParams, u32)>,
+    resolving: usize,
+}
+
+/// Draws cases until there are `FALL_CASES_PER_SEED` of them and `resolving_needed`
+/// resolving ones. Every case goes through the two models on the way.
+fn fall_set(seed: u64, rate_hz: u32, substeps: u32, resolving_needed: usize) -> FallSet {
+    let mut rng = Rng::new(seed, 0x0301_0000 + u64::from(rate_hz));
+    let mut set = FallSet {
+        cases: Vec::new(),
+        resolving: 0,
+    };
+    while set.cases.len() < FALL_CASES_PER_SEED || set.resolving < resolving_needed {
+        let index = set.cases.len();
+        assert!(
+            index < FALL_DRAW_LIMIT,
+            "{rate_hz} Hz, {substeps} substeps, seed {seed:#x}: {} resolving cases in {index}; the test cannot tell \
+             semi-implicit from explicit Euler at this step",
+            set.resolving
+        );
+        let p = scenes::gen_fall(&mut Draw::new(&mut rng, index));
+        let ticks = scenes::fall_ticks(&p, rate_hz);
+        let case = scenes::fall_case(&p, rate_hz, substeps, ticks);
+        let table = rigid::fall_table(&case);
+        if let Err(why) = rigid::fall_rule(&table, &rigid::fall_model_reference(&case)) {
+            panic!(
+                "the reference model (semi-implicit Euler in f32) fails the rule, {case:?}, seed {seed:#x}: {why}"
+            );
+        }
+        if rigid::fall_resolving(&table) {
+            set.resolving += 1;
+            assert!(
+                rigid::fall_rule(&table, &rigid::fall_model_explicit(&case)).is_err(),
+                "N-oracle: explicit Euler passes in a resolving case, {case:?}, seed {seed:#x}"
+            );
+        }
+        set.cases.push((p, ticks));
+    }
+    set
+}
+
+// Catches: explicit Euler and position updated before velocity (in resolving cases),
+// hidden damping, a hard-coded 1/60 step, and anything that moves the body sideways.
+// Negative check (N-oracle): explicit Euler must be rejected in every resolving case.
+#[test]
+fn at_03_01_free_fall_matches_the_integrator() {
+    for seed in seeds() {
+        println!(
+            "AT-03-01 models: seed {seed:#x}; share of resolving cases in the first {FALL_CASES_PER_SEED}"
+        );
+        for rate in FALL_RATES_HZ {
+            let shares: Vec<String> = CANDIDATE_SUBSTEPS
+                .iter()
+                .map(|&n| {
+                    format!(
+                        "{n} substeps {}%",
+                        fall_set(seed, rate, n, 0).resolving * 100 / FALL_CASES_PER_SEED
+                    )
+                })
+                .collect();
+            println!("  {rate:>3} Hz: {}", shares.join(", "));
+        }
+    }
+
+    let substeps = scenes::default_substeps();
+    for seed in seeds() {
+        for rate in FALL_RATES_HZ {
+            let set = fall_set(seed, rate, substeps, FALL_RESOLVING_PER_SEED);
+            println!(
+                "AT-03-01 engine: seed {seed:#x}, {rate} Hz, {substeps} substeps: {} cases, {} resolving",
+                set.cases.len(),
+                set.resolving
+            );
+            for (index, (p, ticks)) in set.cases.iter().enumerate() {
+                let mut scene = FallScene::new(p, rate, *ticks);
+                assert_eq!(
+                    scene.case.substeps, substeps,
+                    "a world made with no substep count has not the default"
+                );
+                run_scene(&mut scene, *ticks as usize);
+                if let Err(why) = scene.check() {
+                    panic!("case {index} at {rate} Hz, {p:?}, seed {seed:#x}: {why}");
+                }
+            }
+        }
+    }
+}
+
+// ---- AT-03-04 ----------------------------------------------------------------------------
+
+fn flip_cases(seed: u64, stream: u64) -> Vec<RotorSpec> {
+    let mut rng = Rng::new(seed, stream);
+    (0..FLIP_CASES_PER_SEED)
+        .map(|case| scenes::gen_flip(&mut Draw::new(&mut rng, case)))
+        .collect()
+}
+
+/// How many of AT-03-04's three rates the shrink check covers, from 60 Hz up.
+///
+/// The reference model keeps `f64` between steps and is held to all three: 60 to 120 Hz
+/// and 120 to 240 Hz. That shows the method's error shrinks with the step.
+///
+/// The engine is held to the first two, 60 to 120 Hz only (the user's decision of
+/// 2026-12-10, `docs/DECISIONS.md` D-036, option (a) of finding B1 of
+/// `docs/phases/phase-03/P03-test-REVIEW-2.md`). Reason: the engine stores its state as
+/// `f32` (`docs/spec/SNAPSHOT.md` 4). The method's error falls by four each time the step
+/// is halved; the rounding of the stored state does not fall, and it is paid once for
+/// every step, so at 240 Hz it is as large as the method's error or larger. Measured in
+/// the plan fix run 3 on the reference model with `f32` state (`rigid::run_stored_f32`),
+/// three seeds of 100 cases, largest error of a seed: 0.18% to 0.34% at 60 Hz, 0.07% to
+/// 0.09% at 120 Hz and 0.03% to 0.14% at 240 Hz, where the same model with `f64` between
+/// steps has 0.04% to 0.08% at 120 Hz and 0.01% to 0.02% at 240 Hz. A check from 120 to
+/// 240 Hz would compare a method error with a rounding floor. The words
+/// proposed for ACCEPTANCE.md section 1: "the error must shrink when the step is halved,
+/// until it reaches the rounding floor of the stored f32 state"
+/// (`docs/phases/phase-03/P03-accept.patch`).
+///
+/// No limit is changed by this: every case is still held to 2%, 1% and 0.5% at 60, 120
+/// and 240 Hz (`FLIP_TOL`), model and engine alike.
+const SHRINK_RATES_MODEL: usize = 3;
+const SHRINK_RATES_ENGINE: usize = 2;
+
+/// "The error must shrink when the step is halved" (ACCEPTANCE.md section 1, method
+/// bounds), on the largest error over a seed's cases: from each of the first `rates` of
+/// 60, 120 and 240 Hz to the next.
+fn assert_shrinks(what: &str, worst: [f64; 3], rates: usize, seed: u64) {
+    assert!(
+        (1..rates).all(|r| worst[r] < worst[r - 1]),
+        "{what}: the largest flip-interval error does not shrink with the step over the first {rates} rates: \
+         {:.4}% at 60 Hz, {:.4}% at 120 Hz, {:.4}% at 240 Hz; seed {seed:#x}",
+        100.0 * worst[0],
+        100.0 * worst[1],
+        100.0 * worst[2]
+    );
+}
+
+// Catches: no gyroscopic term (no flip at all), scalar inertia (no flip either), an
+// inertia tensor used in the wrong frame (another interval), and a method whose error
+// does not shrink with the step.
+// Negative check (N-oracle): a constant-angular-velocity model must be rejected.
+//
+// Why the cases cover only a part of AT-03-04's ranges (the user's decision of 2026-12-09,
+// docs/DECISIONS.md D-033). ACCEPTANCE.md gives `I2/I1` and `I3/I2` each as 1.3 to 2.5. The
+// principal moments of a solid body are sums of squares over its mass,
+// `I1 = sum m (y^2 + z^2)` and so on, so `I1 + I2 - I3 = 2 sum m z^2 >= 0`: the largest
+// moment is never more than the other two together. With the two ratios that reads
+// `I3/I2 <= 1 + I1/I2`. At `I2/I1 = 2.5` the largest possible `I3/I2` is 1.4, and at 1.3 it
+// is 1.77; the corner (2.5, 2.5) asks for `I3 = 6.25 I1` where no body can have more than
+// `3.5 I1`. The engine takes mass properties from shapes only, so the test draws `I2/I1`
+// from 1.3 to 2.5 and `I3/I2` from 1.3 up to that bound, held a little inside it so that the
+// box's thinnest side is at least 1/50 of its longest (`scenes::flip_ratio_limit`,
+// `scenes::gen_flip`). Every body that can exist in the ranges, down to that thinness, can
+// be drawn. No tolerance, rate or number of the test is changed by this.
+#[test]
+fn at_03_04_intermediate_axis_flip() {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        let cases = flip_cases(seed, 0x0304_0001);
+        let mut plan = Vec::new();
+        let (mut model_worst, mut stored_worst) = ([0.0f64; 3], [0.0f64; 3]);
+        let (mut shortest, mut longest, mut worst_rk4) = (f64::INFINITY, 0.0f64, 0.0f64);
+        for (index, spec) in cases.iter().enumerate() {
+            for (r, &rate) in FLIP_RATES_HZ.iter().enumerate() {
+                let (rotor, start) = scenes::rotor_of(spec, oracle_h(rate, 1), 1);
+                let want = rigid::flip_interval(rotor.moments, rotor.rates(&start));
+                if r == 0 {
+                    (shortest, longest) = (shortest.min(want), longest.max(want));
+                    // The second oracle: Euler's equations integrated by Runge-Kutta.
+                    let flips = rigid::rk4_flip_times(
+                        rotor.moments,
+                        rotor.rates(&start),
+                        FLIP_RUN_INTERVALS * want,
+                        RK4_STEP,
+                    );
+                    assert!(
+                        flips.len() > FLIP_INTERVALS,
+                        "oracle: RK4 finds {} sign changes, case {index}",
+                        flips.len()
+                    );
+                    for k in 0..FLIP_INTERVALS {
+                        worst_rk4 = worst_rk4.max(((flips[k + 1] - flips[k]) / want - 1.0).abs());
+                    }
+                }
+                let ticks = ticks_for(FLIP_RUN_INTERVALS * want, rate);
+                let states = rigid::run(&rotor, start, ticks, Model::Splitting);
+                match rigid::flip_rule(&rotor, &start, &states, FLIP_TOL[r], FLIP_INTERVALS) {
+                    Ok(error) => model_worst[r] = model_worst[r].max(error),
+                    Err(why) => panic!(
+                        "the reference model fails the rule, case {index} at {rate} Hz, seed {seed:#x}: {why}"
+                    ),
+                }
+                // The same model with its state kept as `f32` between steps, as an engine
+                // keeps it: the rule the engine is held to must accept it at every rate.
+                let stored = rigid::run_stored_f32(&rotor, start, ticks, Model::Splitting);
+                match rigid::flip_rule(&rotor, &start, &stored, FLIP_TOL[r], FLIP_INTERVALS) {
+                    Ok(error) => stored_worst[r] = stored_worst[r].max(error),
+                    Err(why) => panic!(
+                        "the reference model with f32 state fails the rule, case {index} at {rate} Hz, seed {seed:#x}: {why}"
+                    ),
+                }
+                let still = rigid::run(&rotor, start, ticks, Model::ConstantVelocity);
+                assert!(
+                    rigid::flip_rule(&rotor, &start, &still, FLIP_TOL[r], FLIP_INTERVALS).is_err(),
+                    "N-oracle: a constant angular velocity passes, case {index} at {rate} Hz, seed {seed:#x}"
+                );
+                plan.push((index, r, ticks));
+            }
+        }
+        println!(
+            "AT-03-04: seed {seed:#x}, {} cases, flip intervals from {shortest:.3} s to {longest:.3} s",
+            cases.len()
+        );
+        println!(
+            "  oracle: closed form against RK4, worst relative difference {worst_rk4:.1e} (limit {RK4_REL:.0e})"
+        );
+        println!(
+            "  reference model: worst interval error {:.4}% at 60 Hz, {:.4}% at 120 Hz, {:.4}% at 240 Hz",
+            100.0 * model_worst[0],
+            100.0 * model_worst[1],
+            100.0 * model_worst[2]
+        );
+        println!(
+            "  reference model with f32 state: worst interval error {:.4}% at 60 Hz, {:.4}% at 120 Hz, {:.4}% at 240 Hz",
+            100.0 * stored_worst[0],
+            100.0 * stored_worst[1],
+            100.0 * stored_worst[2]
+        );
+        assert!(
+            worst_rk4 <= RK4_REL,
+            "the closed form of MATH.md 3.4 disagrees with RK4; seed {seed:#x}"
+        );
+        assert_shrinks("reference model", model_worst, SHRINK_RATES_MODEL, seed);
+        assert_shrinks(
+            "reference model with f32 state",
+            stored_worst,
+            SHRINK_RATES_ENGINE,
+            seed,
+        );
+        all.push((seed, cases, plan));
+    }
+
+    for (seed, cases, plan) in all {
+        let mut worst = [0.0f64; 3];
+        for (index, r, ticks) in plan {
+            let rate = FLIP_RATES_HZ[r];
+            let mut scene = RotorScene::new(&cases[index], scenes::tick_nanos(rate), Some(1));
+            assert_eq!(
+                scene.rotor.substeps, 1,
+                "a world asked for one substep has another count"
+            );
+            run_scene(&mut scene, ticks);
+            match scene.check_flip(FLIP_TOL[r], FLIP_INTERVALS) {
+                Ok(error) => worst[r] = worst[r].max(error),
+                Err(why) => panic!(
+                    "case {index} at {rate} Hz, {:?}, seed {seed:#x}: {why}",
+                    cases[index]
+                ),
+            }
+        }
+        println!(
+            "AT-03-04: seed {seed:#x}, engine: worst interval error {:.4}% at 60 Hz, {:.4}% at 120 Hz, {:.4}% at 240 Hz",
+            100.0 * worst[0],
+            100.0 * worst[1],
+            100.0 * worst[2]
+        );
+        assert_shrinks("engine", worst, SHRINK_RATES_ENGINE, seed);
+    }
+}
+
+// ---- AT-03-03, the world-level part ------------------------------------------------------
+
+/// One substep for each tick, of 1 ms (the step of the helper test in `p03_math.rs`) and
+/// of 1/240 s.
+fn point_ticks() -> [u64; 2] {
+    [1_000_000, scenes::tick_nanos(240)]
+}
+
+/// An orientation as an engine stores it: rounded to `f32` and normalised again.
+fn stored_orientation(q: Q4) -> Q4 {
+    q4_of(q4_to_f32(q))
+}
+
+// Catches: the body-frame derivative used with a world-frame angular velocity on the path
+// that bodies with unequal moments take (MATH.md 3.3, the five turns), turns about the body
+// axes where the principal axes are tilted, a turn by half the angle, and an inertia
+// tensor that turns the body the wrong way round.
+// Negative checks (N-oracle): the three wrong models of `WRONG_POINT_MODELS` must be
+// rejected in the share of checks given there.
+//
+// Review finding m4. `at_03_03_body_point_moves_at_w_cross_r` in `p03_math.rs` turns
+// through `Quat::turned`, which is the path of a body with three equal moments only. Here
+// the bodies are those of AT-03-04: unequal moments, principal axes tilted against the
+// body's axes, an angular velocity along no principal axis.
+#[test]
+fn at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r() {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        let cases = flip_cases(seed, 0x0303_0008);
+        let mut rng = Rng::new(seed, 0x0303_0009);
+        let points: Vec<Vec<V3>> = cases
+            .iter()
+            .map(|_| {
+                (0..POINT_POINTS_PER_BODY)
+                    .map(|_| rounded(scale(rng.unit_vec(), rng.range(0.1, 2.0))))
+                    .collect()
+            })
+            .collect();
+        let mut rejected = [0usize; WRONG_POINT_MODELS.len()];
+        let mut checks = 0usize;
+        for (index, spec) in cases.iter().enumerate() {
+            for nanos in point_ticks() {
+                let h = f64::from(scenes::expected_h(nanos, 1));
+                let (rotor, start) = scenes::rotor_of(spec, h, 1);
+                let reference = stored_orientation(rigid::step(&rotor, start, Model::Splitting).q);
+                let wrong: Vec<Q4> = WRONG_POINT_MODELS
+                    .iter()
+                    .map(|(model, _, _)| stored_orientation(rigid::step(&rotor, start, *model).q))
+                    .collect();
+                for p in &points[index] {
+                    checks += 1;
+                    if let Err(why) =
+                        rigid::body_point_rule(&rotor, &start, reference, *p, &POINT_LIMITS)
+                    {
+                        panic!(
+                            "the reference model fails the rule, case {index} with a tick of {nanos} ns, seed \
+                             {seed:#x}: {why}"
+                        );
+                    }
+                    for (k, after) in wrong.iter().enumerate() {
+                        if rigid::body_point_rule(&rotor, &start, *after, *p, &POINT_LIMITS)
+                            .is_err()
+                        {
+                            rejected[k] += 1;
+                        }
+                    }
+                }
+            }
+        }
+        println!(
+            "AT-03-03 body point of an unequal body: seed {seed:#x}, {} bodies, {checks} checks; the reference \
+             model passes all",
+            cases.len()
+        );
+        for (k, (_, name, share)) in WRONG_POINT_MODELS.iter().enumerate() {
+            let got = rejected[k] as f64 / checks as f64;
+            println!(
+                "  N-oracle: {name}: rejected in {:.1}% of the checks (at least {:.0}% needed)",
+                100.0 * got,
+                100.0 * share
+            );
+            assert!(
+                got >= *share,
+                "N-oracle: the rule rejects the wrong model \"{name}\" in too few checks; seed {seed:#x}"
+            );
+        }
+        all.push((seed, cases, points));
+    }
+
+    for (seed, cases, points) in all {
+        for (index, spec) in cases.iter().enumerate() {
+            for nanos in point_ticks() {
+                let mut scene = RotorScene::new(spec, nanos, Some(1));
+                assert_eq!(
+                    scene.rotor.substeps, 1,
+                    "a world asked for one substep has another count"
+                );
+                // The orientation as the engine stores it, and the angular velocity as it
+                // was given: an engine that keeps another velocity is not excused.
+                let before = Spin {
+                    q: scene.spin_now().q,
+                    w: scene.start.w,
+                };
+                run_scene(&mut scene, 1);
+                let after = scene.states[0].q;
+                for p in &points[index] {
+                    if let Err(why) =
+                        rigid::body_point_rule(&scene.rotor, &before, after, *p, &POINT_LIMITS)
+                    {
+                        panic!(
+                            "case {index} with a tick of {nanos} ns, {:?}, seed {seed:#x}: {why}",
+                            cases[index]
+                        );
+                    }
+                }
+            }
+        }
+    }
+}
+
+// ---- AT-03-05 ----------------------------------------------------------------------------
+
+// Catches: explicit integration of the gyroscopic term (the energy grows), the implicit
+// rule (the energy is lost), an update that turns the body about its body axes when its
+// principal axes are tilted (the momentum's direction moves), and hidden angular damping.
+// Negative check (N-oracle): the explicit model, the implicit model and the body-axes
+// model must all be rejected.
+#[test]
+fn at_03_05_free_rotation_keeps_energy_and_momentum() {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        let mut cases = flip_cases(seed, 0x0305_0001);
+        let flips = cases.len();
+        let mut rng = Rng::new(seed, 0x0305_0002);
+        cases.extend(
+            (0..TOP_CASES_PER_SEED).map(|case| scenes::gen_top(&mut Draw::new(&mut rng, case))),
+        );
+
+        let mut plan = Vec::new();
+        let mut rejected = [[0usize; 3]; 3];
+        for (index, spec) in cases.iter().enumerate() {
+            let flipping = index < flips;
+            for (r, &rate) in FLIP_RATES_HZ.iter().enumerate() {
+                let (rotor, start) = scenes::rotor_of(spec, oracle_h(rate, 1), 1);
+                let seconds = if flipping {
+                    CONSERVATION_RUN_INTERVALS
+                        * rigid::flip_interval(rotor.moments, rotor.rates(&start))
+                } else {
+                    NO_FLIP_SECONDS
+                };
+                let ticks = ticks_for(seconds, rate);
+                let states = rigid::run(&rotor, start, ticks, Model::Splitting);
+                if let Err(why) = rigid::conservation_rule(&rotor, &start, &states, &CONSERVATION) {
+                    panic!(
+                        "the reference model fails the rule, case {index} at {rate} Hz, {spec:?}, seed {seed:#x}: {why}"
+                    );
+                }
+                if flipping {
+                    for (m, (model, _)) in WRONG_ROTATION_MODELS.iter().enumerate() {
+                        let states = rigid::run(&rotor, start, ticks, *model);
+                        if rigid::conservation_rule(&rotor, &start, &states, &CONSERVATION).is_err()
+                        {
+                            rejected[m][r] += 1;
+                        }
+                    }
+                }
+                plan.push((index, r, ticks));
+            }
+        }
+        println!(
+            "AT-03-05: seed {seed:#x}, {flips} flip cases and {} tops and spheres",
+            cases.len() - flips
+        );
+        for (m, (_, name)) in WRONG_ROTATION_MODELS.iter().enumerate() {
+            println!(
+                "  N-oracle: {name}: rejected in {} of {flips} flip cases at 60 Hz, {} at 120 Hz, {} at 240 Hz",
+                rejected[m][0], rejected[m][1], rejected[m][2]
+            );
+            for (r, rate) in FLIP_RATES_HZ.iter().enumerate() {
+                assert_eq!(
+                    rejected[m][r], flips,
+                    "N-oracle: {name} is not rejected in every flip case at {rate} Hz; seed {seed:#x}"
+                );
+            }
+        }
+        all.push((seed, cases, plan));
+    }
+
+    for (seed, cases, plan) in all {
+        for (index, r, ticks) in plan {
+            let rate = FLIP_RATES_HZ[r];
+            let mut scene = RotorScene::new(&cases[index], scenes::tick_nanos(rate), Some(1));
+            assert_eq!(
+                scene.rotor.substeps, 1,
+                "a world asked for one substep has another count"
+            );
+            run_scene(&mut scene, ticks);
+            if let Err(why) = scene.check_conservation(&CONSERVATION) {
+                panic!(
+                    "case {index} at {rate} Hz, {:?}, seed {seed:#x}: {why}",
+                    cases[index]
+                );
+            }
+        }
+    }
+}
+
+// ---- AT-03-06 ----------------------------------------------------------------------------
+
+// Catches: a quaternion that is not kept at length 1, an angle wrong by a factor (a lost
+// 1/2), a turn about a body axis in place of w. It does not catch a first-order update
+// with normalisation: that turns the same angle as the rule (ACCEPTANCE.md says so).
+// Negative check (N-oracle): a first-order update with no normalisation must be rejected
+// by the length rule, and a turn of half the angle by the angle rule.
+#[test]
+fn at_03_06_orientation_update_accuracy() {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0306_0001);
+        let mut cases: Vec<(RotorSpec, u32, u32)> = Vec::new();
+        for case in 0..ORIENTATION_CASES_PER_SEED {
+            let mut d = Draw::new(&mut rng, case);
+            let (rate, substeps) = STEP_COMBOS[d.int(0, STEP_COMBOS.len() as i64 - 1) as usize];
+            cases.push((scenes::gen_equal(&mut d), rate, substeps));
+        }
+        // The two corners that the rule above does not pair: the fastest spin with the
+        // coarsest step, and the slowest with the finest.
+        for (spin, (rate, substeps)) in [
+            (50.0, STEP_COMBOS[0]),
+            (0.1, STEP_COMBOS[STEP_COMBOS.len() - 1]),
+        ] {
+            let mut spec = scenes::gen_equal(&mut Draw::new(&mut rng, 1000));
+            spec.w0 = rounded(scale(unit(spec.w0), spin));
+            cases.push((spec, rate, substeps));
+        }
+
+        for (index, (spec, rate, substeps)) in cases.iter().enumerate() {
+            let (rotor, start) = scenes::rotor_of(spec, oracle_h(*rate, *substeps), *substeps);
+            assert!(
+                rotor.equal_moments(),
+                "the generator made a body with unequal moments, case {index}"
+            );
+            let judge = |model: Model| {
+                let turned: Vec<Q4> = rigid::run(&rotor, start, *rate as usize, model)
+                    .iter()
+                    .map(|s| s.q)
+                    .collect();
+                rigid::orientation_rule(
+                    start.w,
+                    rotor.h,
+                    rotor.substeps,
+                    start.q,
+                    &turned,
+                    &ORIENTATION,
+                )
+            };
+            if let Err(why) = judge(Model::Splitting) {
+                panic!(
+                    "the reference model fails the rule, case {index}, {spec:?}, seed {seed:#x}: {why}"
+                );
+            }
+            let by_length = judge(Model::FirstOrderNoNormalise)
+                .expect_err("N-oracle: an update with no normalisation passes");
+            assert!(
+                by_length.contains("quaternion length"),
+                "N-oracle: not the length rule that rejects it: {by_length}"
+            );
+            let by_angle =
+                judge(Model::HalfAngle).expect_err("N-oracle: a turn of half the angle passes");
+            assert!(
+                by_angle.contains("turned"),
+                "N-oracle: not the angle rule that rejects it: {by_angle}"
+            );
+        }
+        println!(
+            "AT-03-06: seed {seed:#x}, {} cases: the reference model passes; no normalisation is rejected by the length rule, half the angle by the angle rule",
+            cases.len()
+        );
+        all.push((seed, cases));
+    }
+
+    for (seed, cases) in all {
+        for (index, (spec, rate, substeps)) in cases.iter().enumerate() {
+            let mut scene = RotorScene::new(spec, scenes::tick_nanos(*rate), Some(*substeps));
+            assert_eq!(
+                scene.rotor.substeps, *substeps,
+                "a world asked for {substeps} substeps has another count"
+            );
+            run_scene(&mut scene, *rate as usize);
+            if let Err(why) = scene.check_orientation(&ORIENTATION) {
+                panic!(
+                    "case {index}, {rate} Hz with {substeps} substeps, {spec:?}, seed {seed:#x}: {why}"
+                );
+            }
+        }
+    }
+}
+
+// ---- AT-03-11 ----------------------------------------------------------------------------
+
+struct PushCase {
+    parts: Vec<Part>,
+    oracle: Principal,
+    start: Start,
+    impulse: V3,
+    /// Where the impulse acts, in world axes.
+    point: V3,
+    force: V3,
+    gravity: V3,
+    gravity_scale: f64,
+    tick_pick: u64,
+}
+
+/// A box with a mass at one end of AT-03-11's range, attached off-centre and turned.
+fn corner_box(rng: &mut Rng, sides: V3, density: f64) -> Vec<Part> {
+    let half = rounded(scale(sides, 0.5));
+    let pos = rounded(scale(rng.unit_vec(), 0.5 * sides[0]));
+    vec![Part {
+        geom: Geom::Box { half },
+        pos,
+        rot: mass::rot32(rng.quat()),
+        density,
+    }]
+}
+
+/// Mass 0.01 to 1e4 kg, any inertia from AT-03-02, an impulse at a random point, a
+/// gravity scale from -2 to 2.
+fn push_case(rng: &mut Rng, case: usize) -> PushCase {
+    let mut d = Draw::new(rng, case);
+    let speed = d.log_range(0.01, 10.0);
+    let gravity_scale = f64::from(d.range(-2.0, 2.0) as f32);
+    let g = d.range(1.0, 20.0);
+    let rng = d.rng();
+    let parts = match case {
+        // 0.1 m x 0.05 m x 0.02 m at 100 kg/m^3 is 0.01 kg; 2 m x 1 m x 1 m at 5000 is 1e4 kg.
+        0 => corner_box(rng, [0.1, 0.05, 0.02], 100.0),
+        1 => corner_box(rng, [2.0, 1.0, 1.0], 5000.0),
+        _ => loop {
+            let mut shape = Draw::new(rng, 1000);
+            let parts = if case.is_multiple_of(2) {
+                let (geom, density) = (
+                    mass::gen_any_geom(&mut shape),
+                    mass::gen_density(&mut shape),
+                );
+                let reach = mass::body_radius(&mass::single(geom.clone(), density), [0.0; 3]);
+                let pos = rounded(scale(shape.rng().unit_vec(), 0.5 * reach));
+                vec![Part {
+                    geom,
+                    pos,
+                    rot: mass::rot32(shape.rng().quat()),
+                    density,
+                }]
+            } else {
+                mass::gen_compound(&mut shape)
+            };
+            if (0.01..=1.0e4).contains(&mass::body_props(&parts).mass) {
+                break parts;
+            }
+        },
+    };
+    let oracle = mass::principal(&mass::body_props(&parts));
+    let far = if case % 4 < 2 { 1.0 } else { 20.0 };
+    let start = Start {
+        position: rounded(scale(rng.unit_vec(), rng.range(0.0, far))),
+        rotation: mass::rot32(rng.quat()),
+        linear_velocity: rounded(scale(rng.unit_vec(), rng.range(0.0, 5.0))),
+        angular_velocity: rounded(scale(rng.unit_vec(), rng.range(0.0, 2.0))),
+    };
+    let center = add(
+        start.position,
+        qrot(qnormalize(start.rotation), oracle.center),
+    );
+    let reach = mass::body_radius(&parts, oracle.center);
+    PushCase {
+        impulse: rounded(scale(rng.unit_vec(), speed * oracle.mass)),
+        point: rounded(add(
+            center,
+            scale(rng.unit_vec(), rng.range(0.1, 2.0) * reach),
+        )),
+        force: rounded(scale(
+            rng.unit_vec(),
+            rng.log_range(0.1, 100.0) * oracle.mass,
+        )),
+        gravity: rounded(scale(rng.unit_vec(), g)),
+        gravity_scale,
+        tick_pick: rng.next_u64(),
+        parts,
+        oracle,
+        start,
+    }
+}
+
+/// What an engine would store for the oracle's body: every number rounded to `f32`.
+fn stored_by_model(p: &Principal) -> Stored {
+    let s = stored_of(p);
+    Stored {
+        mass: f64::from(s.mass as f32),
+        center: rounded(s.center),
+        moments: rounded(s.moments),
+        axes: [rounded(s.axes[0]), rounded(s.axes[1]), rounded(s.axes[2])],
+    }
+}
+
+fn pose_of(world: &World, body: BodyHandle) -> Pose {
+    let s = world.body_state(body).expect("body_state");
+    Pose {
+        origin: scenes::v3(s.position),
+        q: scenes::q4(s.rotation),
+        v: scenes::v3(s.linear_velocity),
+        w: scenes::v3(s.angular_velocity),
+    }
+}
+
+fn push_ticks(case: &PushCase, substeps: u32) -> u32 {
+    1 + (case.tick_pick % u64::from((PUSH_MAX_STEPS / substeps).max(1))) as u32
+}
+
+/// The models of one case, for one tick rate and one substep count.
+fn check_push_models(case: &PushCase, rate: u32, substeps: u32, seed: u64) {
+    let stored = stored_by_model(&case.oracle);
+    let (h, ticks) = (oracle_h(rate, substeps), push_ticks(case, substeps));
+    let v0 = case.start.linear_velocity;
+    let by_force = push::force_model_reference(v0, case.force, stored.mass, h, substeps, ticks);
+    if let Err(why) = push::push_rule(
+        v0,
+        scale(case.force, 1.0 / stored.mass),
+        h,
+        substeps,
+        &by_force,
+        PUSH_ULP,
+    ) {
+        panic!(
+            "the reference model of a force fails the rule, {rate} Hz, {substeps} substeps, seed {seed:#x}: {why}"
+        );
+    }
+    let accel = scale(case.gravity, case.gravity_scale);
+    let by_gravity =
+        push::gravity_model_reference(v0, case.gravity, case.gravity_scale, h, substeps, ticks);
+    if let Err(why) = push::push_rule(v0, accel, h, substeps, &by_gravity, PUSH_ULP) {
+        panic!(
+            "the reference model of gravity fails the rule, {rate} Hz, {substeps} substeps, seed {seed:#x}: {why}"
+        );
+    }
+    if (case.gravity_scale - 1.0).abs() > DISTINCT_SCALE {
+        let unscaled = push::gravity_model_unscaled(v0, case.gravity, h, substeps, ticks);
+        assert!(
+            push::push_rule(v0, accel, h, substeps, &unscaled, PUSH_ULP).is_err(),
+            "N-oracle: gravity with the scale {} ignored passes; seed {seed:#x}",
+            case.gravity_scale
+        );
+    }
+}
+
+fn start_pose(case: &PushCase) -> Pose {
+    Pose {
+        origin: case.start.position,
+        q: case.start.rotation,
+        v: case.start.linear_velocity,
+        w: case.start.angular_velocity,
+    }
+}
+
+// Catches: local and world inertia mixed up, scalar inertia, an impulse applied at the
+// centre of mass only, a force that depends on the frame or lasts longer than its tick, a
+// gravity scale that is ignored or applied to the mass.
+// Negative check (N-oracle): `dw = (r x P) / I_scalar` must be rejected.
+#[test]
+fn at_03_11_forces_and_impulses() {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0311_0002);
+        let cases: Vec<PushCase> = (0..PUSH_CASES_PER_SEED)
+            .map(|case| push_case(&mut rng, case))
+            .collect();
+        let (mut distinct, mut at_centre_rejected) = (0usize, 0usize);
+        let (mut lightest, mut heaviest) = (f64::INFINITY, 0.0f64);
+        for (index, case) in cases.iter().enumerate() {
+            (lightest, heaviest) = (
+                lightest.min(case.oracle.mass),
+                heaviest.max(case.oracle.mass),
+            );
+            let (stored, before) = (stored_by_model(&case.oracle), start_pose(case));
+            let judge = |after: (V3, V3)| {
+                push::impulse_rule(&stored, &before, case.impulse, case.point, after, PUSH_ULP)
+            };
+            if let Err(why) = judge(push::impulse_model_reference(
+                &stored,
+                &before,
+                case.impulse,
+                case.point,
+            )) {
+                panic!(
+                    "the reference model of an impulse fails the rule, case {index}, seed {seed:#x}: {why}"
+                );
+            }
+            let m = stored.moments;
+            let (least, most) = (m[0].min(m[1]).min(m[2]), m[0].max(m[1]).max(m[2]));
+            if most > (1.0 + DISTINCT_MOMENTS) * least {
+                distinct += 1;
+                assert!(
+                    judge(push::impulse_model_scalar_inertia(
+                        &stored,
+                        &before,
+                        case.impulse,
+                        case.point
+                    ))
+                    .is_err(),
+                    "N-oracle: scalar inertia passes, case {index} with moments {m:?}, seed {seed:#x}"
+                );
+            }
+            if judge(push::impulse_model_at_centre(
+                &stored,
+                &before,
+                case.impulse,
+            ))
+            .is_err()
+            {
+                at_centre_rejected += 1;
+            }
+            for rate in scenes::DEFAULT_RATES_HZ {
+                for substeps in CANDIDATE_SUBSTEPS {
+                    check_push_models(case, rate, substeps, seed);
+                }
+            }
+        }
+        println!(
+            "AT-03-11: seed {seed:#x}, {} cases, mass from {lightest:.4} kg to {heaviest:.1} kg",
+            cases.len()
+        );
+        println!(
+            "  N-oracle: scalar inertia rejected in all {distinct} cases with moments more than 1% apart"
+        );
+        println!(
+            "  an impulse moved to the centre of mass is rejected in {at_centre_rejected} of {} cases",
+            cases.len()
+        );
+        assert!(
+            distinct * 2 > cases.len(),
+            "too few cases with distinct moments for the negative check to mean anything"
+        );
+        // Review finding m7: this model was counted and printed, and nothing was asked of
+        // the count. The impulses act at random points up to twice the body's reach from
+        // its centre, so the rule must tell the centre from the point in most cases.
+        assert!(
+            at_centre_rejected * 2 > cases.len(),
+            "N-oracle: an impulse moved to the centre of mass passes the rule in half of the cases or more; \
+             seed {seed:#x}"
+        );
+        all.push((seed, cases));
+    }
+
+    let substeps = scenes::default_substeps();
+    for (seed, cases) in &all {
+        for rate in scenes::DEFAULT_RATES_HZ {
+            for (index, case) in cases.iter().enumerate() {
+                if !CANDIDATE_SUBSTEPS.contains(&substeps) {
+                    check_push_models(case, rate, substeps, *seed);
+                }
+                let at = format!("case {index} at {rate} Hz, seed {seed:#x}");
+                let caps = scenes::capacities(2, 8, 8);
+                let ticks = push_ticks(case, substeps);
+
+                // An impulse: the velocities change at once, the pose does not.
+                let mut world = scenes::new_world(&scenes::config(
+                    scenes::tick_nanos(rate),
+                    None,
+                    [0.0; 3],
+                    caps,
+                ));
+                let body = scenes::spawn(&mut world, &case.parts, &case.start, &mut 1);
+                let reported = scenes::reported(&world, body);
+                let scale_c = norm(case.oracle.center)
+                    .max(mass::body_radius(&case.parts, case.oracle.center));
+                if let Err(why) =
+                    mass::compare(&reported, &case.oracle, PUSH_MASS_REL, scale_c, None)
+                {
+                    panic!(
+                        "{at}: the mass properties the engine reports are not the oracle's: {why}"
+                    );
+                }
+                let stored = stored_of(&reported);
+                let before = pose_of(&world, body);
+                world
+                    .apply_impulse(body, scenes::vec3(case.impulse), scenes::vec3(case.point))
+                    .expect("apply_impulse");
+                let after = pose_of(&world, body);
+                assert!(
+                    before.origin == after.origin && before.q == after.q,
+                    "{at}: an impulse moved the body"
+                );
+                if let Err(why) = push::impulse_rule(
+                    &stored,
+                    &before,
+                    case.impulse,
+                    case.point,
+                    (after.v, after.w),
+                    PUSH_ULP,
+                ) {
+                    panic!(
+                        "{at}, impulse {:?} at {:?}: {why}",
+                        case.impulse, case.point
+                    );
+                }
+
+                // A force at the centre of mass, given again before every tick.
+                let mut world = scenes::new_world(&scenes::config(
+                    scenes::tick_nanos(rate),
+                    None,
+                    [0.0; 3],
+                    caps,
+                ));
+                let body = scenes::spawn(&mut world, &case.parts, &case.start, &mut 1);
+                let v0 = pose_of(&world, body).v;
+                let mut speeds = Vec::new();
+                for _ in 0..ticks {
+                    let now = pose_of(&world, body);
+                    let center = push::world_center(&stored, now.origin, now.q);
+                    world
+                        .apply_force(body, scenes::vec3(case.force), scenes::vec3(center))
+                        .expect("apply_force");
+                    scenes::plain_step(&mut world);
+                    speeds.push(pose_of(&world, body).v);
+                }
+                let h = scenes::h_of(&world);
+                if let Err(why) = push::push_rule(
+                    v0,
+                    scale(case.force, 1.0 / stored.mass),
+                    h,
+                    substeps,
+                    &speeds,
+                    PUSH_ULP,
+                ) {
+                    panic!("{at}, force {:?}: {why}", case.force);
+                }
+
+                // Gravity with a gravity scale, set at creation or by the setter.
+                let mut world = scenes::new_world(&scenes::config(
+                    scenes::tick_nanos(rate),
+                    None,
+                    case.gravity,
+                    caps,
+                ));
+                let body = if index.is_multiple_of(2) {
+                    let desc = BodyDesc {
+                        gravity_scale: case.gravity_scale as f32,
+                        ..BodyDesc::default()
+                    };
+                    scenes::spawn_from(&mut world, desc, &case.parts, &case.start, &mut 1)
+                } else {
+                    let body = scenes::spawn(&mut world, &case.parts, &case.start, &mut 1);
+                    world
+                        .set_gravity_scale(body, case.gravity_scale as f32)
+                        .expect("set_gravity_scale");
+                    body
+                };
+                let v0 = pose_of(&world, body).v;
+                let mut speeds = Vec::new();
+                for _ in 0..ticks {
+                    scenes::plain_step(&mut world);
+                    speeds.push(pose_of(&world, body).v);
+                }
+                let accel = scale(case.gravity, case.gravity_scale);
+                if let Err(why) = push::push_rule(v0, accel, h, substeps, &speeds, PUSH_ULP) {
+                    panic!(
+                        "{at}, gravity {:?} with scale {}: {why}",
+                        case.gravity, case.gravity_scale
+                    );
+                }
+            }
+        }
+    }
+}
+
+// ---- AT-03-11: the turning effect of a force at a point and of a torque ------------------
+
+/// One thing a body is given for one tick, and whether the body is at rest before it.
+#[derive(Clone, Copy, Debug)]
+struct TurnCase {
+    turn: Turn,
+    at_rest: bool,
+}
+
+/// Four turns for every body of `push_case`: a force at a point, a torque, both at once,
+/// and a force at a point on the body at rest. Each has a point of its own, 0.1 to 2 times
+/// the body's reach from its centre of mass in a direction of its own, and its own
+/// directions of force and torque. The force gives the centre of mass 0.1 to 100 m/s^2;
+/// the torque would give a body of the largest moment 0.1 to 50 rad/s^2.
+fn turn_cases(rng: &mut Rng, case: &PushCase) -> Vec<TurnCase> {
+    let center = add(
+        case.start.position,
+        qrot(qnormalize(case.start.rotation), case.oracle.center),
+    );
+    let reach = mass::body_radius(&case.parts, case.oracle.center);
+    let m = case.oracle.moments;
+    let most = m[0].max(m[1]).max(m[2]);
+    (0..4)
+        .map(|kind| {
+            let point = rounded(add(
+                center,
+                scale(rng.unit_vec(), rng.range(0.1, 2.0) * reach),
+            ));
+            let force = rounded(scale(
+                rng.unit_vec(),
+                rng.log_range(0.1, 100.0) * case.oracle.mass,
+            ));
+            let torque = rounded(scale(rng.unit_vec(), rng.log_range(0.1, 50.0) * most));
+            TurnCase {
+                turn: Turn {
+                    force: if kind == 1 { [0.0; 3] } else { force },
+                    point,
+                    torque: if kind == 1 || kind == 2 {
+                        torque
+                    } else {
+                        [0.0; 3]
+                    },
+                },
+                at_rest: kind == 3,
+            }
+        })
+        .collect()
+}
+
+/// Where a turn starts: the case's start, or the same place at rest.
+fn turn_start(case: &PushCase, turn: &TurnCase) -> Start {
+    if turn.at_rest {
+        Start {
+            linear_velocity: [0.0; 3],
+            angular_velocity: [0.0; 3],
+            ..case.start
+        }
+    } else {
+        case.start
+    }
+}
+
+fn has(v: V3) -> bool {
+    v != [0.0; 3]
+}
+
+/// One model of one turn against the rule: the error in ulp of the largest term.
+fn judge_turn(
+    case: &PushCase,
+    t: &TurnCase,
+    rate: u32,
+    substeps: u32,
+    model: TurnModel,
+) -> Result<f64, String> {
+    let stored = stored_by_model(&case.oracle);
+    let start = turn_start(case, t);
+    let before = Pose {
+        origin: start.position,
+        q: start.rotation,
+        v: start.linear_velocity,
+        w: start.angular_velocity,
+    };
+    let h = oracle_h(rate, substeps);
+    let after = push::turn_model(&stored, &before, &t.turn, h, substeps, model);
+    push::turn_rule(&stored, &before, &t.turn, h, substeps, after, &TURN_LIMITS)
+}
+
+// Catches: a force at a point that only pushes the centre of mass (no `r x F`), `r` taken
+// from the body's origin, a torque applied with the inverse moments of the wrong frame, a
+// torque read in the body's axes, a force or torque that changes a velocity before the
+// step, and one that lasts longer than its tick.
+// Negative checks (N-oracle): the four wrong models of `WRONG_TURN_MODELS` must each be
+// rejected in the stated share of the turns they apply to.
+//
+// Second test review, finding M2: until this run the force of AT-03-11 was given at the
+// centre of mass and only the linear velocity was compared, so an engine that dropped the
+// lever arm or used the wrong frame for a torque passed every test. The user's decision
+// of 2026-12-10 (`docs/DECISIONS.md` D-036): "check the VALUE of the angular effect: a
+// force at a point gives r x F (several points and directions), and a torque is applied in
+// the stated frame." The stated frame is world axes, as for every vector of the API
+// (`ARCHITECTURE.md` 6).
+#[test]
+fn at_03_11_force_at_a_point_and_torque_turn_the_body() {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0311_0006);
+        let cases: Vec<(PushCase, Vec<TurnCase>)> = (0..PUSH_CASES_PER_SEED)
+            .map(|index| {
+                let case = push_case(&mut rng, index);
+                let turns = turn_cases(&mut rng, &case);
+                (case, turns)
+            })
+            .collect();
+        // For each wrong model: the turns it applies to, and those in which it is rejected.
+        let mut wrong = [(0usize, 0usize); WRONG_TURN_MODELS.len()];
+        let mut model_worst = [0.0f64; CANDIDATE_SUBSTEPS.len()];
+        for (index, (case, turns)) in cases.iter().enumerate() {
+            let stored = stored_by_model(&case.oracle);
+            let m = stored.moments;
+            let distinct =
+                m[0].max(m[1]).max(m[2]) > (1.0 + DISTINCT_MOMENTS) * m[0].min(m[1]).min(m[2]);
+            for (k, t) in turns.iter().enumerate() {
+                for rate in scenes::DEFAULT_RATES_HZ {
+                    for (s, &substeps) in CANDIDATE_SUBSTEPS.iter().enumerate() {
+                        let judge = |model: TurnModel| judge_turn(case, t, rate, substeps, model);
+                        match judge(TurnModel::Reference) {
+                            Ok(error) => model_worst[s] = model_worst[s].max(error),
+                            Err(why) => panic!(
+                                "the reference model of a turn fails the rule, case {index}, turn {k}, {rate} Hz, \
+                                 {substeps} substeps, seed {seed:#x}: {why}"
+                            ),
+                        }
+                        for (w, (model, _, _, with_force, with_torque)) in
+                            WRONG_TURN_MODELS.into_iter().enumerate()
+                        {
+                            let applies = match model {
+                                TurnModel::TorqueUnrotated => distinct,
+                                _ => {
+                                    (with_force && has(t.turn.force))
+                                        || (with_torque && has(t.turn.torque))
+                                }
+                            };
+                            if applies {
+                                wrong[w].0 += 1;
+                                wrong[w].1 += usize::from(judge(model).is_err());
+                            }
+                        }
+                    }
+                }
+            }
+        }
+        println!(
+            "AT-03-11 turning: seed {seed:#x}, {} bodies with {} turns each; reference model: worst error \
+             {:.2}, {:.2}, {:.2}, {:.2} ulp of the largest term at 1, 2, 4, 8 substeps (allowed {}, {}, {}, {})",
+            cases.len(),
+            cases[0].1.len(),
+            model_worst[0],
+            model_worst[1],
+            model_worst[2],
+            model_worst[3],
+            TURN_LIMITS.command + TURN_LIMITS.per_substep,
+            TURN_LIMITS.command + 2.0 * TURN_LIMITS.per_substep,
+            TURN_LIMITS.command + 4.0 * TURN_LIMITS.per_substep,
+            TURN_LIMITS.command + 8.0 * TURN_LIMITS.per_substep,
+        );
+        for ((model, what, share, _, _), (applies, rejected)) in
+            WRONG_TURN_MODELS.into_iter().zip(wrong)
+        {
+            println!("  N-oracle: {what}: rejected in {rejected} of {applies} checks");
+            assert!(
+                applies >= 100,
+                "too few turns for the wrong model {model:?} to mean anything: {applies}"
+            );
+            assert!(
+                rejected as f64 >= share * applies as f64,
+                "N-oracle: {what} passes too often: rejected in {rejected} of {applies} checks (at least {:.0}% \
+                 needed); seed {seed:#x}",
+                100.0 * share
+            );
+        }
+        all.push((seed, cases));
+    }
+
+    // The engine, at its default substep count and with one substep.
+    let default_substeps = scenes::default_substeps();
+    let counts: Vec<Option<u32>> = if default_substeps == 1 {
+        vec![None]
+    } else {
+        vec![None, Some(1)]
+    };
+    for (seed, cases) in &all {
+        if !CANDIDATE_SUBSTEPS.contains(&default_substeps) {
+            for (index, (case, turns)) in cases.iter().enumerate() {
+                for (k, t) in turns.iter().enumerate() {
+                    for rate in scenes::DEFAULT_RATES_HZ {
+                        if let Err(why) =
+                            judge_turn(case, t, rate, default_substeps, TurnModel::Reference)
+                        {
+                            panic!(
+                                "the reference model of a turn fails the rule, case {index}, turn {k}, {rate} Hz, \
+                                 {default_substeps} substeps, seed {seed:#x}: {why}"
+                            );
+                        }
+                    }
+                }
+            }
+        }
+        let mut worst = vec![0.0f64; counts.len()];
+        for rate in scenes::DEFAULT_RATES_HZ {
+            for (index, (case, turns)) in cases.iter().enumerate() {
+                for (k, t) in turns.iter().enumerate() {
+                    for (c, &asked) in counts.iter().enumerate() {
+                        let at = format!(
+                            "case {index}, turn {k} ({:?}) at {rate} Hz, substeps {asked:?}, seed {seed:#x}",
+                            t.turn
+                        );
+                        let mut world = scenes::new_world(&scenes::config(
+                            scenes::tick_nanos(rate),
+                            asked,
+                            [0.0; 3],
+                            scenes::capacities(2, 8, 8),
+                        ));
+                        let (h, substeps) = (scenes::h_of(&world), world.config().substeps);
+                        let body =
+                            scenes::spawn(&mut world, &case.parts, &turn_start(case, t), &mut 1);
+                        let reported = scenes::reported(&world, body);
+                        let scale_c = norm(case.oracle.center)
+                            .max(mass::body_radius(&case.parts, case.oracle.center));
+                        if let Err(why) =
+                            mass::compare(&reported, &case.oracle, PUSH_MASS_REL, scale_c, None)
+                        {
+                            panic!(
+                                "{at}: the mass properties the engine reports are not the oracle's: {why}"
+                            );
+                        }
+                        let stored = stored_of(&reported);
+                        let before = pose_of(&world, body);
+                        if has(t.turn.force) {
+                            world
+                                .apply_force(
+                                    body,
+                                    scenes::vec3(t.turn.force),
+                                    scenes::vec3(t.turn.point),
+                                )
+                                .expect("apply_force");
+                        }
+                        if has(t.turn.torque) {
+                            world
+                                .apply_torque(body, scenes::vec3(t.turn.torque))
+                                .expect("apply_torque");
+                        }
+                        let given = pose_of(&world, body);
+                        assert!(
+                            given.origin == before.origin
+                                && given.q == before.q
+                                && given.v == before.v
+                                && given.w == before.w,
+                            "{at}: a force or a torque changed the body before any step"
+                        );
+                        scenes::plain_step(&mut world);
+                        let after = pose_of(&world, body);
+                        match push::turn_rule(
+                            &stored,
+                            &before,
+                            &t.turn,
+                            h,
+                            substeps,
+                            (after.q, after.w),
+                            &TURN_LIMITS,
+                        ) {
+                            Ok(error) => worst[c] = worst[c].max(error),
+                            Err(why) => panic!("{at}: {why}"),
+                        }
+                        // The same force still pushes the centre of mass as if it acted there.
+                        if let Err(why) = push::push_rule(
+                            before.v,
+                            scale(t.turn.force, 1.0 / stored.mass),
+                            h,
+                            substeps,
+                            &[after.v],
+                            PUSH_ULP,
+                        ) {
+                            panic!("{at}: a force at a point: {why}");
+                        }
+                        // A force and a torque last one tick: the next tick is free motion.
+                        scenes::plain_step(&mut world);
+                        let later = pose_of(&world, body);
+                        let nothing = Turn {
+                            force: [0.0; 3],
+                            point: t.turn.point,
+                            torque: [0.0; 3],
+                        };
+                        if let Err(why) = push::turn_rule(
+                            &stored,
+                            &after,
+                            &nothing,
+                            h,
+                            substeps,
+                            (later.q, later.w),
+                            &TURN_LIMITS,
+                        ) {
+                            panic!(
+                                "{at}: in the tick after the command, with nothing given: {why}"
+                            );
+                        }
+                        assert!(
+                            later.v == after.v,
+                            "{at}: the velocity of the centre of mass changed in the tick after the command, \
+                             from {:?} to {:?}",
+                            after.v,
+                            later.v
+                        );
+                    }
+                }
+            }
+        }
+        println!(
+            "AT-03-11 turning: seed {seed:#x}, engine: worst error {worst:.2?} ulp of the largest term at \
+             substeps {counts:?} (default {default_substeps})"
+        );
+    }
+}
+
+// ---- AT-03-02 and AT-03-11: a part attached to or removed from a moving body --------------
+
+/// The velocity of the centre of mass after a shape is attached or removed, in ulp of the
+/// largest term (`push::recentre_rule`). [PROPOSED in the Phase 3 plan fix run 3:
+/// ACCEPTANCE.md has no line for the rule of `ARCHITECTURE.md` 6; second test review,
+/// finding m2.] AT-03-11's 8, for its reason: one rotation, one difference, one cross
+/// product and one sum.
+const RECENTRE_ULP: f64 = PUSH_ULP;
+/// The origin must stay, in ulp of the largest position involved. [PROPOSED, as above.]
+/// Reason: the origin is not stored. It is reported as `x_com - R(q) c`, rounded (half a
+/// gap), before and after, and between the two the new centre of mass is stored, rounded
+/// (half a gap): 1.5 in the worst case for the engine of D-033. An engine that rounds the
+/// centre `c` after it has used it adds half a gap twice: 2.5.
+const ORIGIN_ULP: f64 = 3.0;
+/// The wrong models of the rule, each of which must be rejected in at least this share of
+/// the checks. In the rest the wrong model is nearly right: the body turns about an axis
+/// along the shift of its centre, or hardly turns at all.
+const WRONG_RECENTRE_MODELS: [(RecentreModel, &str); 3] = [
+    (
+        RecentreModel::VelocityKept,
+        "the stored velocity kept for the new centre of mass",
+    ),
+    (
+        RecentreModel::ShiftReversed,
+        "the shift taken from the new centre to the old",
+    ),
+    (
+        RecentreModel::CentreKept,
+        "the centre of mass kept in the world, so the origin moves",
+    ),
+];
+const WRONG_RECENTRE_SHARE: f64 = 0.90;
+
+/// A body of `push_case` and one more part, placed clear of the body, that holds 1% to
+/// 99% of the mass of the two together: neither is lost in the other's rounding.
+struct PartCase {
+    case: PushCase,
+    extra: Part,
+    /// The body's parts and the extra one, and the oracle's mass properties of them.
+    all_parts: Vec<Part>,
+    both: Principal,
+}
+
+/// The length the error of a centre of mass is taken against, as in `p03_mass.rs`.
+fn center_scale(parts: &[Part], want: &Principal) -> f64 {
+    norm(want.center).max(mass::body_radius(parts, want.center))
+}
+
+fn part_case(rng: &mut Rng, index: usize) -> PartCase {
+    let case = push_case(rng, index);
+    let reach = mass::body_radius(&case.parts, [0.0; 3]);
+    loop {
+        let mut d = Draw::new(rng, 2000);
+        let (geom, density) = (mass::gen_any_geom(&mut d), mass::gen_density(&mut d));
+        let own = mass::body_radius(&mass::single(geom.clone(), density), [0.0; 3]);
+        let rng = d.rng();
+        let extra = Part {
+            geom,
+            pos: rounded(scale(rng.unit_vec(), rng.range(1.05, 2.0) * (reach + own))),
+            rot: mass::rot32(rng.quat()),
+            density,
+        };
+        let mut all_parts = case.parts.clone();
+        all_parts.push(extra.clone());
+        let both = mass::body_props(&all_parts);
+        if (0.01..=0.99).contains(&(1.0 - case.oracle.mass / both.mass)) {
+            return PartCase {
+                case,
+                extra,
+                all_parts,
+                both: mass::principal(&both),
+            };
+        }
+    }
+}
+
+/// What the engine reports for the body, which must be the oracle's (AT-03-02's limit).
+fn reported_as(
+    world: &World,
+    body: BodyHandle,
+    parts: &[Part],
+    want: &Principal,
+    at: &str,
+) -> Principal {
+    let got = scenes::reported(world, body);
+    if let Err(why) = mass::compare(&got, want, PUSH_MASS_REL, center_scale(parts, want), None) {
+        panic!("{at}: the mass properties the engine reports are not the oracle's: {why}");
+    }
+    got
+}
+
+// Catches: a `destroy_shape` that does nothing, or that takes the shape away and leaves
+// the mass, the centre or the inertia as they were; a `create_shape` on a moving body that
+// moves its origin, turns it, or changes how it moves; a shape handle that still works
+// after its shape is gone.
+// Negative checks (N-oracle): the three wrong models of `WRONG_RECENTRE_MODELS` must be
+// rejected; the rule of the mass properties must tell the body with its extra part from
+// the body alone, both ways, in every case.
+//
+// Second test review, findings m1 (`destroy_shape` was never called) and m2 (no test
+// reached the rule of `ARCHITECTURE.md` 6 for a shape attached to or removed from a moving
+// body). The other half of m1 is in `p03_mass.rs`: a part taken out of the middle of a
+// compound.
+#[test]
+fn at_03_02_a_part_attached_or_removed_keeps_the_motion() {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0311_0005);
+        let cases: Vec<PartCase> = (0..PUSH_CASES_PER_SEED)
+            .map(|index| part_case(&mut rng, index))
+            .collect();
+        let mut rejected = [0usize; WRONG_RECENTRE_MODELS.len()];
+        let (mut worst_v, mut worst_o) = (0.0f64, 0.0f64);
+        for (index, c) in cases.iter().enumerate() {
+            let (alone, both) = (&c.case.oracle, &c.both);
+            let (scale_alone, scale_both) = (
+                center_scale(&c.case.parts, alone),
+                center_scale(&c.all_parts, both),
+            );
+            assert!(
+                mass::compare(both, alone, PUSH_MASS_REL, scale_alone, None).is_err()
+                    && mass::compare(alone, both, PUSH_MASS_REL, scale_both, None).is_err(),
+                "N-oracle: the rule of the mass properties cannot tell the body with its extra part from the \
+                 body alone, case {index}, seed {seed:#x}"
+            );
+            // The two centres of mass in the body's frame, as an engine stores them.
+            let (c_alone, c_both) = (rounded(alone.center), rounded(both.center));
+            let start = start_pose(&c.case);
+            for (from, to) in [(c_alone, c_both), (c_both, c_alone)] {
+                let judge = |model: RecentreModel| {
+                    let (before, after) = push::recentre_model(&start, from, to, model);
+                    push::recentre_rule(&before, from, to, &after, RECENTRE_ULP, ORIGIN_ULP)
+                };
+                match judge(RecentreModel::Reference) {
+                    Ok((v, o)) => (worst_v, worst_o) = (worst_v.max(v), worst_o.max(o)),
+                    Err(why) => panic!(
+                        "the reference model of a part attached or removed fails the rule, case {index}, seed \
+                         {seed:#x}: {why}"
+                    ),
+                }
+                for (w, (model, _)) in WRONG_RECENTRE_MODELS.into_iter().enumerate() {
+                    rejected[w] += usize::from(judge(model).is_err());
+                }
+            }
+        }
+        println!(
+            "AT-03-02 part attached or removed: seed {seed:#x}, {} bodies; reference model: velocity within \
+             {worst_v:.2} ulp of the largest term (allowed {RECENTRE_ULP}), origin within {worst_o:.2} ulp \
+             (allowed {ORIGIN_ULP})",
+            cases.len()
+        );
+        for ((model, what), rejected) in WRONG_RECENTRE_MODELS.into_iter().zip(rejected) {
+            println!(
+                "  N-oracle: {what}: rejected in {rejected} of {} checks",
+                2 * cases.len()
+            );
+            assert!(
+                rejected as f64 >= WRONG_RECENTRE_SHARE * 2.0 * cases.len() as f64,
+                "N-oracle: {model:?} passes too often: rejected in {rejected} of {} checks; seed {seed:#x}",
+                2 * cases.len()
+            );
+        }
+        all.push((seed, cases));
+    }
+
+    for (seed, cases) in &all {
+        let (mut worst_v, mut worst_o) = (0.0f64, 0.0f64);
+        for (index, c) in cases.iter().enumerate() {
+            let at = format!("case {index}, seed {seed:#x}");
+            let mut world = scenes::new_world(&scenes::config(
+                scenes::tick_nanos(60),
+                None,
+                [0.0; 3],
+                scenes::capacities(2, 8, 8),
+            ));
+            let mut next_asset = 1;
+            let body = scenes::spawn(&mut world, &c.case.parts, &c.case.start, &mut next_asset);
+            let alone = reported_as(&world, body, &c.case.parts, &c.case.oracle, &at);
+            let before = pose_of(&world, body);
+
+            // One more part on the moving body.
+            let shape = scenes::attach(
+                &mut world,
+                body,
+                std::slice::from_ref(&c.extra),
+                &mut next_asset,
+            )[0];
+            let both = reported_as(
+                &world,
+                body,
+                &c.all_parts,
+                &c.both,
+                &format!("{at}, part attached"),
+            );
+            let attached = pose_of(&world, body);
+            match push::recentre_rule(
+                &before,
+                alone.center,
+                both.center,
+                &attached,
+                RECENTRE_ULP,
+                ORIGIN_ULP,
+            ) {
+                Ok((v, o)) => (worst_v, worst_o) = (worst_v.max(v), worst_o.max(o)),
+                Err(why) => panic!("{at}: after create_shape on the moving body: {why}"),
+            }
+
+            // And off again.
+            assert_eq!(
+                world.destroy_shape(shape),
+                Ok(()),
+                "{at}: destroy_shape of a live shape"
+            );
+            let rest = reported_as(
+                &world,
+                body,
+                &c.case.parts,
+                &c.case.oracle,
+                &format!("{at}, part destroyed"),
+            );
+            let removed = pose_of(&world, body);
+            match push::recentre_rule(
+                &attached,
+                both.center,
+                rest.center,
+                &removed,
+                RECENTRE_ULP,
+                ORIGIN_ULP,
+            ) {
+                Ok((v, o)) => (worst_v, worst_o) = (worst_v.max(v), worst_o.max(o)),
+                Err(why) => panic!("{at}: after destroy_shape on the moving body: {why}"),
+            }
+            assert_eq!(
+                world.destroy_shape(shape),
+                Err(PhysError::InvalidHandle),
+                "{at}: the handle of a destroyed shape was taken again"
+            );
+            assert!(
+                world.body_state(body).is_ok(),
+                "{at}: the body is gone with its shape"
+            );
+
+            // What is left moves with its own mass and inertia: AT-03-11's impulse rule.
+            world
+                .apply_impulse(
+                    body,
+                    scenes::vec3(c.case.impulse),
+                    scenes::vec3(c.case.point),
+                )
+                .expect("apply_impulse");
+            let after = pose_of(&world, body);
+            if let Err(why) = push::impulse_rule(
+                &stored_of(&rest),
+                &removed,
+                c.case.impulse,
+                c.case.point,
+                (after.v, after.w),
+                PUSH_ULP,
+            ) {
+                panic!("{at}: an impulse after the part was destroyed: {why}");
+            }
+        }
+        println!(
+            "AT-03-02 part attached or removed: seed {seed:#x}, engine: velocity within {worst_v:.2} ulp of the \
+             largest term, origin within {worst_o:.2} ulp"
+        );
+    }
+}
+
+// ---- AT-03-11: commands on bodies that sleep or cannot be pushed -------------------------
+
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+enum Command {
+    Force,
+    Torque,
+    Impulse,
+}
+
+const COMMANDS: [Command; 3] = [Command::Force, Command::Torque, Command::Impulse];
+
+/// The case's force at its point, the same vector as a torque, or the case's impulse at
+/// its point.
+fn give(
+    world: &mut World,
+    body: BodyHandle,
+    case: &PushCase,
+    command: Command,
+) -> Result<(), PhysError> {
+    let (force, point) = (scenes::vec3(case.force), scenes::vec3(case.point));
+    match command {
+        Command::Force => world.apply_force(body, force, point),
+        Command::Torque => world.apply_torque(body, force),
+        Command::Impulse => world.apply_impulse(body, scenes::vec3(case.impulse), point),
+    }
+}
+
+/// A world with no gravity and the case's body in it, of the given type.
+fn pushed_world(case: &PushCase, rate: u32, body_type: BodyType) -> (World, BodyHandle) {
+    let mut world = scenes::new_world(&scenes::config(
+        scenes::tick_nanos(rate),
+        None,
+        [0.0; 3],
+        scenes::capacities(2, 8, 8),
+    ));
+    let desc = BodyDesc {
+        body_type,
+        ..BodyDesc::default()
+    };
+    // A static body does not move, so it is given no velocity.
+    let start = if body_type == BodyType::Static {
+        Start {
+            linear_velocity: [0.0; 3],
+            angular_velocity: [0.0; 3],
+            ..case.start
+        }
+    } else {
+        case.start
+    };
+    let body = scenes::spawn_from(&mut world, desc, &case.parts, &start, &mut 1);
+    (world, body)
+}
+
+/// The case's dynamic body, put to sleep and stepped while it sleeps. A sleeping body is
+/// not integrated (`docs/DECISIONS.md` D-033, point 2): it has a velocity here, and it
+/// must be where it was.
+fn slept_world(case: &PushCase, rate: u32, at: &str) -> (World, BodyHandle) {
+    let (mut world, body) = pushed_world(case, rate, BodyType::Dynamic);
+    world.set_asleep(body, true).expect("set_asleep");
+    let asleep = world.body_state(body).expect("body_state");
+    assert!(asleep.asleep, "{at}: set_asleep(true) did not set the flag");
+    for _ in 0..WAKE_SLEEP_TICKS {
+        scenes::plain_step(&mut world);
+    }
+    assert!(
+        world.body_state(body).expect("body_state") == asleep,
+        "{at}: a sleeping body moved, changed its velocity or woke in {WAKE_SLEEP_TICKS} ticks without a command"
+    );
+    (world, body)
+}
+
+// Catches: a force, torque or impulse that a sleeping body swallows; one that clears the
+// flag and is then dropped; a flag that only the next step clears; a command on a sleeping
+// body that acts differently from the same command on the same body awake; and a force,
+// torque or impulse that moves or marks a static or kinematic body, or is refused there.
+// Negative checks: they compare worlds of the engine with each other (a body woken by
+// hand, with and without the command), so they need an engine; no model runs first.
+//
+// The user's decision of 2026-12-09 (`docs/DECISIONS.md` D-034): "a force, torque or
+// impulse on a SLEEPING dynamic body clears its sleep flag and acts (as Unity's AddForce
+// does). On static and kinematic bodies they are ignored and return Ok."
+#[test]
+fn at_03_11_force_torque_and_impulse_wake_a_sleeping_body() {
+    let substeps = scenes::default_substeps();
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0311_0003);
+        let cases: Vec<PushCase> = (0..WAKE_CASES_PER_SEED)
+            .map(|case| push_case(&mut rng, case))
+            .collect();
+        for (index, case) in cases.iter().enumerate() {
+            let rate = scenes::DEFAULT_RATES_HZ[index % 2];
+            for command in COMMANDS {
+                let at = format!("case {index} at {rate} Hz, {command:?}, seed {seed:#x}");
+
+                // The sleeper: asleep, then the command.
+                let (mut sleeper, body) = slept_world(case, rate, &at);
+                let reported = scenes::reported(&sleeper, body);
+                let scale_c = norm(case.oracle.center)
+                    .max(mass::body_radius(&case.parts, case.oracle.center));
+                if let Err(why) =
+                    mass::compare(&reported, &case.oracle, PUSH_MASS_REL, scale_c, None)
+                {
+                    panic!(
+                        "{at}: the mass properties the engine reports are not the oracle's: {why}"
+                    );
+                }
+                let stored = stored_of(&reported);
+                let before = pose_of(&sleeper, body);
+                assert_eq!(
+                    give(&mut sleeper, body, case, command),
+                    Ok(()),
+                    "{at}: the command on a sleeping body is not Ok"
+                );
+                assert!(
+                    !sleeper.body_state(body).expect("body_state").asleep,
+                    "{at}: the command did not clear the sleep flag at once"
+                );
+
+                // The twin: woken by hand, then the same command. The same state, bit for
+                // bit, at once and after every tick.
+                let (mut twin, twin_body) = slept_world(case, rate, &at);
+                twin.set_asleep(twin_body, false).expect("set_asleep");
+                // The control: woken by hand, no command. It must not be the same.
+                let (mut control, control_body) = slept_world(case, rate, &at);
+                control.set_asleep(control_body, false).expect("set_asleep");
+                assert_eq!(
+                    give(&mut twin, twin_body, case, command),
+                    Ok(()),
+                    "{at}: the command on an awake body is not Ok"
+                );
+                assert_eq!(
+                    scenes::hash_of(&sleeper),
+                    scenes::hash_of(&twin),
+                    "{at}: right after the command the sleeper is not the body that was woken by hand and given \
+                     the same command"
+                );
+                assert_ne!(
+                    scenes::hash_of(&sleeper),
+                    scenes::hash_of(&control),
+                    "{at}: right after the command the sleeper is the body that got no command: the command is \
+                     not in the state"
+                );
+
+                // An impulse acts in the call: the rule of AT-03-11.
+                let after = pose_of(&sleeper, body);
+                assert!(
+                    before.origin == after.origin && before.q == after.q,
+                    "{at}: the command moved the body before any step"
+                );
+                if command == Command::Impulse {
+                    if let Err(why) = push::impulse_rule(
+                        &stored,
+                        &before,
+                        case.impulse,
+                        case.point,
+                        (after.v, after.w),
+                        PUSH_ULP,
+                    ) {
+                        panic!("{at}: the impulse on the sleeping body: {why}");
+                    }
+                } else {
+                    assert!(
+                        before.v == after.v && before.w == after.w,
+                        "{at}: a force or torque changed a velocity before any step"
+                    );
+                }
+
+                for tick in 1..=WAKE_TICKS_AFTER {
+                    scenes::plain_step(&mut sleeper);
+                    scenes::plain_step(&mut twin);
+                    scenes::plain_step(&mut control);
+                    assert_eq!(
+                        scenes::hash_of(&sleeper),
+                        scenes::hash_of(&twin),
+                        "{at}: {tick} ticks after the command the sleeper differs from the body woken by hand"
+                    );
+                    assert_ne!(
+                        scenes::hash_of(&sleeper),
+                        scenes::hash_of(&control),
+                        "{at}: {tick} ticks after the command the sleeper is where the body with no command is"
+                    );
+                    if tick == 1 && command == Command::Force {
+                        // A force acts in every substep of the next tick: the rule of
+                        // AT-03-11, from the velocity the body slept with.
+                        let h = scenes::h_of(&sleeper);
+                        let speeds = [pose_of(&sleeper, body).v];
+                        if let Err(why) = push::push_rule(
+                            before.v,
+                            scale(case.force, 1.0 / stored.mass),
+                            h,
+                            substeps,
+                            &speeds,
+                            PUSH_ULP,
+                        ) {
+                            panic!("{at}: the force on the sleeping body: {why}");
+                        }
+                    }
+                }
+            }
+
+            // Static and kinematic bodies: every command is Ok and changes nothing, in the
+            // call and in the ticks after it.
+            for body_type in [BodyType::Static, BodyType::Kinematic] {
+                let at = format!("case {index} at {rate} Hz, a {body_type:?} body, seed {seed:#x}");
+                let (mut pushed, body) = pushed_world(case, rate, body_type);
+                let (mut left_alone, _) = pushed_world(case, rate, body_type);
+                assert_eq!(
+                    scenes::hash_of(&pushed),
+                    scenes::hash_of(&left_alone),
+                    "{at}: the same calls made two different worlds"
+                );
+                for command in COMMANDS {
+                    let (hash, bytes) = (scenes::hash_of(&pushed), scenes::image_of(&pushed));
+                    assert_eq!(
+                        give(&mut pushed, body, case, command),
+                        Ok(()),
+                        "{at}: {command:?} is not Ok"
+                    );
+                    assert!(
+                        scenes::hash_of(&pushed) == hash && scenes::image_of(&pushed) == bytes,
+                        "{at}: {command:?} changed the state; it must be ignored"
+                    );
+                }
+                for tick in 1..=WAKE_TICKS_AFTER {
+                    scenes::plain_step(&mut pushed);
+                    scenes::plain_step(&mut left_alone);
+                    assert_eq!(
+                        scenes::hash_of(&pushed),
+                        scenes::hash_of(&left_alone),
+                        "{at}: {tick} ticks later the body differs from one that got no command"
+                    );
+                }
+            }
+        }
+        println!(
+            "AT-03-11 wake: seed {seed:#x}: {} bodies; force, torque and impulse wake a sleeping body and act as \
+             on the same body awake; on static and kinematic bodies they are ignored",
+            cases.len()
+        );
+    }
+}
+
+/// The case's dynamic body, disabled; put to sleep first if `asleep` says so.
+fn disabled_world(case: &PushCase, rate: u32, asleep: bool) -> (World, BodyHandle) {
+    let (mut world, body) = pushed_world(case, rate, BodyType::Dynamic);
+    if asleep {
+        world.set_asleep(body, true).expect("set_asleep");
+    }
+    world.set_enabled(body, false).expect("set_enabled");
+    (world, body)
+}
+
+// Catches: a force, torque or impulse that a disabled body stores and gets back when it is
+// enabled again; one that changes its velocity, wakes it or enables it; one that is kept
+// somewhere outside the hashed state and acts later; and one that is refused.
+// Negative check: the same command on the same body while it is enabled must change the
+// state hash, so every case's command is one that leaves a trace where it is not ignored.
+// Like the wake test, this compares worlds of the engine with each other: it needs an
+// engine, and no model runs first.
+//
+// The user's decision of 2026-12-10 (`docs/DECISIONS.md` D-035): "a force on a disabled
+// body is ignored, as for static and kinematic; add a test." It is read here for the three
+// commands, as the rule for static and kinematic bodies names them (D-034), and for a
+// disabled body that sleeps as well: the command does not wake it. Both readings are the
+// user's own since 2026-12-10 (D-036): the rule "covers force, torque and impulse, and a
+// disabled body that is asleep stays asleep".
+#[test]
+fn at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored() {
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0311_0004);
+        let cases: Vec<PushCase> = (0..WAKE_CASES_PER_SEED)
+            .map(|case| push_case(&mut rng, case))
+            .collect();
+        for (index, case) in cases.iter().enumerate() {
+            let rate = scenes::DEFAULT_RATES_HZ[index % 2];
+            for asleep in [false, true] {
+                // The control: the same body, enabled, takes each command.
+                for command in COMMANDS {
+                    let at = format!(
+                        "case {index} at {rate} Hz, {command:?} on the enabled body (asleep: {asleep}), seed {seed:#x}"
+                    );
+                    let (mut enabled, body) = pushed_world(case, rate, BodyType::Dynamic);
+                    if asleep {
+                        enabled.set_asleep(body, true).expect("set_asleep");
+                    }
+                    let untouched = scenes::hash_of(&enabled);
+                    assert_eq!(
+                        give(&mut enabled, body, case, command),
+                        Ok(()),
+                        "{at}: the command is not Ok"
+                    );
+                    assert_ne!(
+                        scenes::hash_of(&enabled),
+                        untouched,
+                        "{at}: the command leaves no trace in the state, so this case cannot show that a disabled \
+                         body ignores it"
+                    );
+                }
+
+                // The disabled body gets all three commands. It is enabled again in the same
+                // tick (a command that was kept has had no step in which it could be
+                // cleared) or after some ticks.
+                for wait in [0, WAKE_TICKS_AFTER] {
+                    let at = format!(
+                        "case {index} at {rate} Hz, a disabled body (asleep: {asleep}), enabled again after {wait} \
+                         ticks, seed {seed:#x}"
+                    );
+                    let (mut pushed, body) = disabled_world(case, rate, asleep);
+                    let (mut left_alone, twin) = disabled_world(case, rate, asleep);
+                    assert_eq!(
+                        scenes::hash_of(&pushed),
+                        scenes::hash_of(&left_alone),
+                        "{at}: the same calls made two different worlds"
+                    );
+                    for command in COMMANDS {
+                        let (hash, bytes) = (scenes::hash_of(&pushed), scenes::image_of(&pushed));
+                        assert_eq!(
+                            give(&mut pushed, body, case, command),
+                            Ok(()),
+                            "{at}: {command:?} is not Ok"
+                        );
+                        assert!(
+                            scenes::hash_of(&pushed) == hash && scenes::image_of(&pushed) == bytes,
+                            "{at}: {command:?} changed the state; it must be ignored"
+                        );
+                    }
+                    for tick in 1..=wait {
+                        scenes::plain_step(&mut pushed);
+                        scenes::plain_step(&mut left_alone);
+                        assert_eq!(
+                            scenes::hash_of(&pushed),
+                            scenes::hash_of(&left_alone),
+                            "{at}: {tick} ticks later, still disabled, the body differs from one that got no command"
+                        );
+                    }
+                    pushed.set_enabled(body, true).expect("set_enabled");
+                    left_alone.set_enabled(twin, true).expect("set_enabled");
+                    assert_eq!(
+                        scenes::hash_of(&pushed),
+                        scenes::hash_of(&left_alone),
+                        "{at}: enabled again, the body differs from one that got no command"
+                    );
+                    for tick in 1..=WAKE_TICKS_AFTER {
+                        scenes::plain_step(&mut pushed);
+                        scenes::plain_step(&mut left_alone);
+                        assert_eq!(
+                            scenes::hash_of(&pushed),
+                            scenes::hash_of(&left_alone),
+                            "{at}: {tick} ticks after it was enabled again the body differs from one that got no \
+                             command: something of a command was kept"
+                        );
+                    }
+                }
+            }
+        }
+        println!(
+            "AT-03-11 disabled: seed {seed:#x}: {} bodies, awake and asleep; force, torque and impulse on a disabled \
+             body are ignored: in the call, while it stays disabled and after it is enabled again",
+            cases.len()
+        );
+    }
+}
+
+/// How a body is taken out of the simulation for a tick, and put back.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+enum Parked {
+    Asleep,
+    Disabled,
+}
+
+fn park(world: &mut World, body: BodyHandle, how: Parked, parked: bool) {
+    match how {
+        Parked::Asleep => world.set_asleep(body, parked).expect("set_asleep"),
+        Parked::Disabled => world.set_enabled(body, !parked).expect("set_enabled"),
+    }
+}
+
+// Catches: a force or a torque that waits on a body which is put to sleep or disabled
+// before the step, and acts in a later tick; one that is left in the state after its tick.
+// Negative check: the same command on the same body, not parked, must change the next
+// tick, so every case's command is one that acts where nothing stops it. Like the wake
+// test, this compares worlds of the engine with each other: no model runs first.
+//
+// Second test review, finding m6: "Not tested and not specified: a force given and then
+// the body disabled or put to sleep in the same tick." The rule is the one the API already
+// states for every force: it is "for the next tick" and "cleared at its end"
+// (`ARCHITECTURE.md` 5, stage 8). So the sums of a body that was not simulated in that tick
+// are cleared as well, and the force is lost with the tick it was for. What the test does
+// not pin: whether the force acts when the body is woken or enabled again before the step
+// (an open question of this run, `docs/DECISIONS.md` D-036).
+#[test]
+fn at_03_11_force_and_torque_do_not_outlive_their_tick() {
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0311_0007);
+        let cases: Vec<PushCase> = (0..WAKE_CASES_PER_SEED)
+            .map(|case| push_case(&mut rng, case))
+            .collect();
+        for (index, case) in cases.iter().enumerate() {
+            let rate = scenes::DEFAULT_RATES_HZ[index % 2];
+            for command in [Command::Force, Command::Torque] {
+                // The control: not parked, the command changes the next tick.
+                let at = format!("case {index} at {rate} Hz, {command:?}, seed {seed:#x}");
+                let (mut acted, body) = pushed_world(case, rate, BodyType::Dynamic);
+                let (mut free, _) = pushed_world(case, rate, BodyType::Dynamic);
+                assert_eq!(give(&mut acted, body, case, command), Ok(()), "{at}");
+                scenes::plain_step(&mut acted);
+                scenes::plain_step(&mut free);
+                assert_ne!(
+                    scenes::hash_of(&acted),
+                    scenes::hash_of(&free),
+                    "{at}: the command does not change the next tick of a body that is awake and enabled, so \
+                     this case cannot show that it is lost on a parked one"
+                );
+
+                for how in [Parked::Asleep, Parked::Disabled] {
+                    let at = format!("{at}, then {how:?} before the step");
+                    let (mut pushed, body) = pushed_world(case, rate, BodyType::Dynamic);
+                    let (mut left_alone, twin) = pushed_world(case, rate, BodyType::Dynamic);
+                    assert_eq!(give(&mut pushed, body, case, command), Ok(()), "{at}");
+                    park(&mut pushed, body, how, true);
+                    park(&mut left_alone, twin, how, true);
+                    let parked = pose_of(&pushed, body);
+                    scenes::plain_step(&mut pushed);
+                    scenes::plain_step(&mut left_alone);
+                    let after = pose_of(&pushed, body);
+                    assert!(
+                        after.origin == parked.origin
+                            && after.q == parked.q
+                            && after.v == parked.v
+                            && after.w == parked.w,
+                        "{at}: the body moved or changed a velocity in the tick it was parked for"
+                    );
+                    assert_eq!(
+                        scenes::hash_of(&pushed),
+                        scenes::hash_of(&left_alone),
+                        "{at}: after the tick the command was for, the body differs from one that got no \
+                         command: the force or torque sum was not cleared at the end of the tick"
+                    );
+                    park(&mut pushed, body, how, false);
+                    park(&mut left_alone, twin, how, false);
+                    for tick in 1..=WAKE_TICKS_AFTER {
+                        scenes::plain_step(&mut pushed);
+                        scenes::plain_step(&mut left_alone);
+                        assert_eq!(
+                            scenes::hash_of(&pushed),
+                            scenes::hash_of(&left_alone),
+                            "{at}: {tick} ticks after it was put back the body differs from one that got no \
+                             command: the command outlived its tick"
+                        );
+                    }
+                }
+            }
+        }
+        println!(
+            "AT-03-11 parked: seed {seed:#x}: {} bodies; a force or a torque on a body that is put to sleep or \
+             disabled before the step is gone after that tick and never acts",
+            cases.len()
+        );
+    }
+}
+
+/// `docs/spec/MATH.md` 1: `LINEAR_SLOP` is 2 mm and `SLEEP_SPEED` is 0.05 m/s. The wake
+/// test below changes a state by a tenth of each and by ten times each, far from the
+/// limits on both sides, so it does not depend on how the difference is measured (as a
+/// length or by its largest component).
+const LINEAR_SLOP_M: f64 = 2.0e-3;
+const SLEEP_SPEED_M_S: f64 = 0.05;
+const WAKE_FAR: f64 = 10.0;
+const WAKE_NEAR: f64 = 0.1;
+
+/// What `set_body_state` is given, next to the state the body has.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+enum Shift {
+    Nothing,
+    PositionNear,
+    PositionFar,
+    VelocityNear,
+    VelocityFar,
+}
+
+const SHIFTS: [Shift; 5] = [
+    Shift::Nothing,
+    Shift::PositionNear,
+    Shift::PositionFar,
+    Shift::VelocityNear,
+    Shift::VelocityFar,
+];
+
+// Catches: a `WakeMode::Auto` that never wakes (it is `Keep`), one that always wakes (it
+// is `Wake`), a `Keep` that wakes or puts to sleep, and a `Wake` that leaves a body asleep.
+// No model runs first: the expected flag is read off the rule, for each of 30 situations
+// per body.
+//
+// Second test review, finding m8: the replay inputs chose `WakeMode::Auto` at random and
+// no test had an expected value for it. The rule is `MATH.md` 12 and `NETCODE.md` 4:
+// `Wake` always wakes, `Keep` "never changes sleep state", `Auto` "wakes only if the new
+// state differs from the old by more than `LINEAR_SLOP` or `SLEEP_SPEED`". The rules by
+// which a body falls asleep on its own are Phase 9 (D-033); this is the explicit call.
+#[test]
+fn at_03_11_set_body_state_wakes_as_its_mode_says() {
+    use phys_world::WakeMode;
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0311_0008);
+        let cases: Vec<(PushCase, V3)> = (0..WAKE_CASES_PER_SEED)
+            .map(|case| (push_case(&mut rng, case), rng.unit_vec()))
+            .collect();
+        for (index, (case, direction)) in cases.iter().enumerate() {
+            for mode in [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto] {
+                for asleep in [false, true] {
+                    for shift in SHIFTS {
+                        let at = format!(
+                            "case {index}, {mode:?} on a body that is asleep: {asleep}, {shift:?}, seed {seed:#x}"
+                        );
+                        let (mut world, body) = pushed_world(case, 60, BodyType::Dynamic);
+                        world.set_asleep(body, asleep).expect("set_asleep");
+                        let old = world.body_state(body).expect("body_state");
+                        assert_eq!(old.asleep, asleep, "{at}: set_asleep did not set the flag");
+                        let mut new = old;
+                        let moved = |from, by: f64| {
+                            scenes::vec3(add(scenes::v3(from), scale(*direction, by)))
+                        };
+                        match shift {
+                            Shift::Nothing => {}
+                            Shift::PositionNear => {
+                                new.position = moved(old.position, WAKE_NEAR * LINEAR_SLOP_M)
+                            }
+                            Shift::PositionFar => {
+                                new.position = moved(old.position, WAKE_FAR * LINEAR_SLOP_M)
+                            }
+                            Shift::VelocityNear => {
+                                new.linear_velocity =
+                                    moved(old.linear_velocity, WAKE_NEAR * SLEEP_SPEED_M_S)
+                            }
+                            Shift::VelocityFar => {
+                                new.linear_velocity =
+                                    moved(old.linear_velocity, WAKE_FAR * SLEEP_SPEED_M_S)
+                            }
+                        }
+                        // The setter does not read `asleep`: the mode decides.
+                        new.asleep = !asleep;
+                        assert_eq!(
+                            world.set_body_state(body, &new, mode),
+                            Ok(()),
+                            "{at}: set_body_state refused a valid state"
+                        );
+                        let far = shift == Shift::PositionFar || shift == Shift::VelocityFar;
+                        let want = match mode {
+                            WakeMode::Wake => false,
+                            WakeMode::Keep => asleep,
+                            WakeMode::Auto => asleep && !far,
+                        };
+                        let got = world.body_state(body).expect("body_state");
+                        assert_eq!(
+                            got.asleep, want,
+                            "{at}: after the call the body's sleep flag is {}, and the rule says {want}",
+                            got.asleep
+                        );
+                        assert!(
+                            got.linear_velocity == new.linear_velocity
+                                && got.angular_velocity == new.angular_velocity,
+                            "{at}: the velocities read back are not the ones given"
+                        );
+                    }
+                }
+            }
+        }
+        println!(
+            "AT-03-11 wake modes: seed {seed:#x}: {} bodies, 30 situations each: Wake wakes, Keep keeps, Auto wakes \
+             a sleeping body moved by {WAKE_FAR} times LINEAR_SLOP or SLEEP_SPEED and not by {WAKE_NEAR} times",
+            cases.len()
+        );
+    }
+}
+
+// ---- AT-03-13 ----------------------------------------------------------------------------
+
+struct DampCase {
+    v0: V3,
+    w0: V3,
+    linear: f64,
+    angular: f64,
+    share: f64,
+    radius: f64,
+}
+
+/// Damping 0 to 10 per second, speed 0.1 to 10 m/s (and rad/s), up to 600 steps.
+fn damp_case(rng: &mut Rng, case: usize) -> DampCase {
+    let mut d = Draw::new(rng, case);
+    let linear = f64::from(d.range(0.0, 10.0) as f32);
+    let angular = f64::from(d.range(0.0, 10.0) as f32);
+    let speed = d.log_range(0.1, 10.0);
+    let spin = d.log_range(0.1, 10.0);
+    let share = d.range(0.0, 1.0);
+    let rng = d.rng();
+    DampCase {
+        v0: rounded(scale(rng.unit_vec(), speed)),
+        w0: rounded(scale(rng.unit_vec(), spin)),
+        linear,
+        angular,
+        share,
+        radius: f64::from(rng.range(0.1, 1.0) as f32),
+    }
+}
+
+fn damp_ticks(case: &DampCase, substeps: u32) -> u32 {
+    ((case.share * f64::from(DAMPING_MAX_STEPS / substeps)).round() as u32).max(1)
+}
+
+/// The models of one case; returns whether it is a case in which the explicit form must
+/// be, and was, rejected.
+fn check_damping_models(case: &DampCase, rate: u32, substeps: u32, seed: u64) -> bool {
+    let (h, ticks) = (oracle_h(rate, substeps), damp_ticks(case, substeps));
+    let mut claimed = false;
+    for (v0, c) in [(case.v0, case.linear), (case.w0, case.angular)] {
+        let reference = push::damping_model_reference(v0, c, h, substeps, ticks);
+        if let Err(why) = push::damping_rule(v0, c, h, substeps, &reference, DAMPING_ULP_PER_STEP) {
+            panic!(
+                "the reference model fails the rule, c = {c}, {rate} Hz, {substeps} substeps, seed {seed:#x}: {why}"
+            );
+        }
+        if c * h >= EXPLICIT_REJECTED_FROM {
+            claimed = true;
+            let explicit = push::damping_model_explicit(v0, c, h, substeps, ticks);
+            assert!(
+                push::damping_rule(v0, c, h, substeps, &explicit, DAMPING_ULP_PER_STEP).is_err(),
+                "N-oracle: v0 (1 - h c)^N passes with c h = {}; seed {seed:#x}",
+                c * h
+            );
+        }
+    }
+    claimed
+}
+
+// Catches: hidden damping (a default that is not 0, or a body that slows with c = 0), and
+// a damping formula other than the documented one (explicit, exponential, per tick in
+// place of per substep), for linear and for angular velocity.
+// Negative check (N-oracle): `v0 (1 - h c)^N` must be rejected for `c h >= 0.01`.
+#[test]
+fn at_03_13_damping_is_what_the_document_says() {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0313_0001);
+        let cases: Vec<DampCase> = (0..DAMPING_CASES_PER_SEED)
+            .map(|case| damp_case(&mut rng, case))
+            .collect();
+        println!("AT-03-13: seed {seed:#x}, {} cases", cases.len());
+        for rate in scenes::DEFAULT_RATES_HZ {
+            for substeps in CANDIDATE_SUBSTEPS {
+                let claimed = cases
+                    .iter()
+                    .filter(|case| check_damping_models(case, rate, substeps, seed))
+                    .count();
+                println!(
+                    "  N-oracle: {rate} Hz, {substeps} substeps: the explicit form is rejected in all {claimed} cases with c h >= 0.01"
+                );
+            }
+        }
+        all.push((seed, cases));
+    }
+
+    let defaults = BodyDesc::default();
+    assert!(
+        defaults.linear_damping == 0.0 && defaults.angular_damping == 0.0,
+        "default damping is ({}, {}), not 0",
+        defaults.linear_damping,
+        defaults.angular_damping
+    );
+    let substeps = scenes::default_substeps();
+    for (seed, cases) in &all {
+        for rate in scenes::DEFAULT_RATES_HZ {
+            let mut claimed = 0;
+            for (index, case) in cases.iter().enumerate() {
+                if check_damping_models(case, rate, substeps, *seed) {
+                    claimed += 1;
+                }
+                let caps = scenes::capacities(2, 2, 1);
+                let mut world = scenes::new_world(&scenes::config(
+                    scenes::tick_nanos(rate),
+                    None,
+                    [0.0; 3],
+                    caps,
+                ));
+                let parts = mass::single(
+                    Geom::Sphere {
+                        radius: case.radius,
+                    },
+                    1000.0,
+                );
+                let start = Start {
+                    position: [0.0; 3],
+                    rotation: IDENTITY_Q,
+                    linear_velocity: case.v0,
+                    angular_velocity: case.w0,
+                };
+                let (linear, angular) = (case.linear as f32, case.angular as f32);
+                let body = if index.is_multiple_of(2) {
+                    let desc = BodyDesc {
+                        linear_damping: linear,
+                        angular_damping: angular,
+                        ..BodyDesc::default()
+                    };
+                    scenes::spawn_from(&mut world, desc, &parts, &start, &mut 1)
+                } else {
+                    let body = scenes::spawn(&mut world, &parts, &start, &mut 1);
+                    world
+                        .set_damping(body, linear, angular)
+                        .expect("set_damping");
+                    body
+                };
+                let first = pose_of(&world, body);
+                let (mut linear_speeds, mut angular_speeds) = (Vec::new(), Vec::new());
+                for _ in 0..damp_ticks(case, substeps) {
+                    scenes::plain_step(&mut world);
+                    let now = pose_of(&world, body);
+                    linear_speeds.push(now.v);
+                    angular_speeds.push(now.w);
+                }
+                let h = scenes::h_of(&world);
+                let at = format!("case {index} at {rate} Hz, seed {seed:#x}");
+                if let Err(why) = push::damping_rule(
+                    first.v,
+                    case.linear,
+                    h,
+                    substeps,
+                    &linear_speeds,
+                    DAMPING_ULP_PER_STEP,
+                ) {
+                    panic!("{at}, linear damping {}: {why}", case.linear);
+                }
+                if let Err(why) = push::damping_rule(
+                    first.w,
+                    case.angular,
+                    h,
+                    substeps,
+                    &angular_speeds,
+                    DAMPING_ULP_PER_STEP,
+                ) {
+                    panic!("{at}, angular damping {}: {why}", case.angular);
+                }
+            }
+            assert!(
+                claimed > 0,
+                "at {rate} Hz with {substeps} substeps no case has c h >= 0.01; seed {seed:#x}"
+            );
+        }
+    }
+}
diff --git a/acceptance/tests/p03_state.rs b/acceptance/tests/p03_state.rs
new file mode 100644
index 0000000..5ce663a
--- /dev/null
+++ b/acceptance/tests/p03_state.rs
@@ -0,0 +1,2541 @@
+//! AT-03-07, AT-03-08 and AT-03-12: the fixed step, the state hash and the first
+//! snapshot, and bad numbers (gate items G3.5, G3.6, E4; BC-16).
+//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 3. The byte layout these tests read is
+//! `docs/spec/SNAPSHOT.md`.
+//!
+//! None of the three has a tolerance. AT-03-07: "Bit equality. Reason: the tick is fixed, so
+//! nothing may depend on the frame length." AT-03-08: "restore must give the same bits, or
+//! replay diverges." AT-03-12: "an invalid value is either refused or it is not."
+//!
+//! Added in the plan fix run of 2026-12-09 for the findings of
+//! `docs/phases/phase-03/P03-test-REVIEW.md` (`docs/DECISIONS.md` D-034):
+//! - `at_03_08_rollback_with_pending_forces_replays_bit_for_bit` (M3): a save taken while
+//!   a force and a torque wait for the next tick;
+//! - `at_03_08_image_layout_matches_snapshot_md` (m12): offsets, sizes, byte order and
+//!   the meaning of the fields of `SNAPSHOT.md` section 4. Its two tolerances are named
+//!   below (`LAYOUT_LIMITS`): AT-03-02's 1e-4 on the mass properties, which the image
+//!   stores, and the loader's 1e-3 on the length of a quaternion;
+//! - in `at_03_08_hash_covers_every_field_of_the_schema` (m8): every bit of a body's
+//!   `flags` is changed, not the enabled bit alone;
+//! - in `at_03_12_bad_numbers_are_refused` (m9): restitution outside `[0, 1]`, point sets
+//!   that have no hull, too many hull corners, and capacities.
+//!
+//! Added in the plan fix run 2 of 2026-12-10 (`docs/DECISIONS.md` D-035):
+//! - in `at_03_12_bad_numbers_are_refused`: a point set of more than 64 points whose hull
+//!   has 64 corners or fewer is taken, and the asset is the hull of all of its points.
+//!
+//! Added in the plan fix run 3 of 2026-12-10 for the findings of
+//! `docs/phases/phase-03/P03-test-REVIEW-2.md` (`docs/DECISIONS.md` D-036):
+//! - `at_03_12_non_finite_state_poisons_the_world` (M3): the body of the image stays at
+//!   the origin, inside the working range of 4 km; its velocity is `-f32::MAX` and its
+//!   gravity scale `f32::MAX`, so the first kick of the next step overflows. Run at four
+//!   tick rates and five substep settings;
+//! - in `at_03_08_hash_covers_every_field_of_the_schema` (m5): a static body made
+//!   kinematic in the image must be accepted by the loader;
+//! - the replay inputs of `support/p03_scenes.rs` destroy and attach shapes (m1).
+
+#[path = "support/p03.rs"]
+mod p03;
+
+use p03::host::{self, HostLoop};
+use p03::image;
+use p03::layout::{
+    self, ExpectBody, ExpectImage, ExpectMass, ExpectShape, ModelBody, ModelImage, ModelShape,
+    Wrong,
+};
+use p03::mass::{self, Geom, Part};
+use p03::num::{add, fnv1a, norm, q4_of, qrot, scale, v3_of, v3_to_f32};
+use p03::rng::{Draw, Rng, seeds};
+use p03::scenes::{self, FlightScene, Scene, StateScene};
+use phys_world::{
+    BodyDesc, BodyHandle, BodyState, BodyType, Capacities, CapacityKind, FieldKind, FixedStep,
+    Material, PhysError, Quat, RollbackSnapshot, ShapeDesc, ShapeKind, Vec3, WakeMode, World,
+    WorldConfig,
+};
+use std::collections::BTreeSet;
+
+// ---- Tolerances --------------------------------------------------------------------------
+
+/// The only tolerances of this file, both in `at_03_08_image_layout_matches_snapshot_md`,
+/// and neither is new:
+/// - `mass_rel`: the image stores what `create_shape` computed (inverse mass, inverse
+///   principal moments, the centre of mass in two fields). The limit is AT-03-02's for
+///   shapes with a closed form, 1e-4 relative; for the centre it is taken relative to the
+///   size of the body, as AT-03-02 takes it. A body of the layout world is a sphere, a box
+///   or a capsule, or a sphere and a capsule: all closed forms.
+/// - `quat_length`: the stored principal rotation is a unit quaternion "within 1e-3"
+///   (`NETCODE.md` 6, the loader's rule for every quaternion of an image).
+///
+/// Every other value of the image is compared to the bit.
+const LAYOUT_LIMITS: layout::Limits = layout::Limits {
+    mass_rel: 1.0e-4,
+    quat_length: 1.0e-3,
+};
+
+/// In `at_03_12_bad_numbers_are_refused`: a hull registered from more than 64 points must
+/// be the hull of all of them (the user's decision of 2026-12-10, D-035). The points hold
+/// the corners of a box, so the body's mass, centre and principal moments are compared
+/// with the box's closed form within AT-03-02's limit for a hull, 1e-4 relative. Reason
+/// (ACCEPTANCE.md, AT-03-02): "`f32` input vertices; about 200 terms". Not a new number.
+const DENSE_HULL_REL: f64 = 1.0e-4;
+
+// ---- Case counts and ranges --------------------------------------------------------------
+
+/// AT-03-08: "1 to 200 bodies; save tick T up to 300; K from 1 to 300 ticks after it".
+const REPLAY_MAX_BODIES: i64 = 200;
+const REPLAY_MAX_SAVE_TICK: i64 = 300;
+const REPLAY_MAX_TICKS: i64 = 300;
+const REPLAY_CASES_PER_SEED: usize = 100;
+/// The worlds whose every field is changed in turn, by body count, and the ticks they
+/// run first so that forces, changed properties and reused slots are in the image.
+const COVERAGE_BODIES: [usize; 3] = [1, 12, 60];
+const COVERAGE_TICKS: u64 = 20;
+/// The world of AT-03-12, "a world from AT-03-08".
+const REFUSAL_BODIES: usize = 20;
+const REFUSAL_TICKS: u64 = 10;
+
+// ---- AT-03-07 ----------------------------------------------------------------------------
+
+fn step_one(scene: &mut FlightScene) {
+    scenes::drive(scene, 1, &mut scenes::plain_step);
+}
+
+// Catches: `dt` taken from the frame time, substeps that depend on the frame rate, a
+// catch-up loop that runs different ticks after a dropped backlog, and a host helper that
+// does not follow the documented rule.
+// Negative check (N-oracle): a variable-`dt` loop must give different hashes.
+#[test]
+fn at_03_07_fixed_step_accumulator() {
+    for seed in seeds() {
+        let plain = host::model_plain(seed, scenes::FLIGHT_BODIES);
+        for kind in host::HOST_LOOPS {
+            if let Err(why) = host::loops_agree(
+                &plain,
+                &host::model_fixed(seed, scenes::FLIGHT_BODIES, kind),
+            ) {
+                panic!(
+                    "the reference model (whole fixed ticks) fails the rule, {kind:?}, seed {seed:#x}: {why}"
+                );
+            }
+            // At 1/60 s a frame is one tick, so the wrong model is right there.
+            if kind != HostLoop::Hz60 {
+                let wrong = host::model_variable(seed, scenes::FLIGHT_BODIES, kind);
+                assert!(
+                    host::loops_agree(&plain, &wrong).is_err(),
+                    "N-oracle: a variable-dt loop gives the plain run's hashes, {kind:?}, seed {seed:#x}"
+                );
+            }
+        }
+        println!(
+            "AT-03-07: seed {seed:#x}: fixed ticks agree on 4 host loops; variable dt is rejected on 3"
+        );
+    }
+
+    for seed in seeds() {
+        let mut scene = FlightScene::new(seed, 60);
+        assert_eq!(
+            scene.world().config().tick_nanos,
+            host::TICK_NANOS,
+            "the 60 Hz tick is not 16,666,667 ns"
+        );
+        let mut plain = vec![scene.hash()];
+        for _ in 0..host::LAST_TICK {
+            step_one(&mut scene);
+            plain.push(scene.hash());
+        }
+
+        for kind in host::HOST_LOOPS {
+            let mut scene = FlightScene::new(seed, 60);
+            assert_eq!(
+                scene.hash(),
+                plain[0],
+                "the same seed built another world; seed {seed:#x}"
+            );
+            let mut fixed = FixedStep::new(host::TICK_NANOS, host::MAX_TICKS_PER_FRAME)
+                .expect("FixedStep::new");
+            let mut own = host::OwnAccumulator::default();
+            let (mut run, mut dropped) = (Vec::new(), 0u64);
+            for (index, frame) in host::frames(kind).enumerate() {
+                let got = fixed.advance(frame);
+                let want = own.advance(frame);
+                assert_eq!(
+                    (got.run, got.dropped),
+                    want,
+                    "{kind:?}, frame {index} of {frame} ns: FixedStep says (run, dropped) other than the rule of KT-3 part A"
+                );
+                dropped += got.dropped;
+                for _ in 0..got.run {
+                    if scene.tick() < host::LAST_TICK {
+                        step_one(&mut scene);
+                        run.push((scene.tick(), scene.hash()));
+                    }
+                }
+                if scene.tick() >= host::LAST_TICK {
+                    break;
+                }
+            }
+            if let Err(why) = host::loops_agree(&plain, &run) {
+                panic!("{kind:?}, seed {seed:#x}: {why}");
+            }
+            if kind == HostLoop::Irregular {
+                assert!(dropped > 0, "the 250 ms frame dropped no backlog");
+            }
+        }
+        assert!(
+            FixedStep::new(0, host::MAX_TICKS_PER_FRAME).is_err(),
+            "FixedStep::new takes a tick of 0 ns"
+        );
+        assert!(
+            FixedStep::new(host::TICK_NANOS, 0).is_err(),
+            "FixedStep::new takes a limit of 0 ticks"
+        );
+    }
+}
+
+// ---- AT-03-08 ----------------------------------------------------------------------------
+
+// Catches: state left out of the in-process snapshot or of the portable image (the replay
+// diverges), a hash that is not the hash of the image's state bytes, a loader that changes
+// what it reads, and anything that depends on how a world was made (stepped or loaded).
+#[test]
+fn at_03_08_replay_after_restore_gives_the_same_hashes() {
+    // The test's own FNV-1a, against the published vectors of the algorithm (64 bits).
+    assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
+    assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
+    assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
+
+    for seed in seeds() {
+        println!("AT-03-08 replay: seed {seed:#x}, {REPLAY_CASES_PER_SEED} cases");
+        let mut rng = Rng::new(seed, 0x0308_0002);
+        for case in 0..REPLAY_CASES_PER_SEED {
+            let mut d = Draw::new(&mut rng, case);
+            let bodies = d.log_int(1, REPLAY_MAX_BODIES) as usize;
+            let save_tick = d.log_int(0, REPLAY_MAX_SAVE_TICK) as u64;
+            let ticks = d.log_int(1, REPLAY_MAX_TICKS) as u64;
+            let world_seed = d.rng().next_u64();
+            let rate = scenes::DEFAULT_RATES_HZ[case % 2];
+            let mut scene = StateScene::new(world_seed, bodies, rate);
+            if let Err(why) = scene.replay_check(save_tick, ticks) {
+                panic!(
+                    "case {case}: {bodies} bodies at {rate} Hz, saved at tick {save_tick}, replayed for {ticks} ticks, \
+                     seed {seed:#x}: {why}"
+                );
+            }
+        }
+    }
+}
+
+// ---- AT-03-08 with commands pending (review finding M3) ----------------------------------
+
+/// The tag of the body that is pushed right before the save. The host's own inputs never
+/// touch it, so it is dynamic, awake and enabled when it is pushed.
+const PENDING_TAG: u64 = 0x0308_F0CE_0000_0001;
+const PENDING_CASES_PER_SEED: usize = 12;
+const PENDING_MAX_BODIES: i64 = 60;
+const PENDING_MAX_SAVE_TICK: i64 = 40;
+const PENDING_MAX_TICKS: i64 = 40;
+
+/// What the procedure of the pending-command test needs from a world: the engine's, or a
+/// model's.
+trait Pending {
+    /// The host's commands of the coming tick, a function of the seed and the tick.
+    fn inputs(&mut self);
+    /// A force at a point and a torque on the pushed body, for the coming tick.
+    fn push(&mut self);
+    fn save(&mut self);
+    fn restore(&mut self);
+    fn step(&mut self);
+    fn hash(&self) -> u64;
+}
+
+/// The expected result of the pending-command test (`NETCODE.md` 2; `SNAPSHOT.md` 4, the
+/// fields `force` and `torque`): run to the save tick; give that tick's commands and the
+/// push; save; run `ticks` ticks; restore; run the same ticks; every hash equal, bit for
+/// bit. The commands of the first tick after the save are given before the save and not
+/// again: they are part of what was saved. Returns the hashes of the uninterrupted run.
+fn pending_rule(world: &mut dyn Pending, save_tick: u64, ticks: u64) -> Result<Vec<u64>, String> {
+    fn run(world: &mut dyn Pending, ticks: u64) -> Vec<u64> {
+        let mut hashes = Vec::new();
+        for tick in 0..ticks {
+            if tick > 0 {
+                world.inputs();
+            }
+            world.step();
+            hashes.push(world.hash());
+        }
+        hashes
+    }
+    for _ in 0..save_tick {
+        world.inputs();
+        world.step();
+    }
+    world.inputs();
+    world.push();
+    let saved = world.hash();
+    world.save();
+    let first = run(world, ticks);
+    world.restore();
+    if world.hash() != saved {
+        return Err("right after the restore the hash is not the saved one".into());
+    }
+    let second = run(world, ticks);
+    match (0..first.len()).find(|&t| first[t] != second[t]) {
+        Some(t) => Err(format!(
+            "the run after the restore differs from the uninterrupted run {} ticks after the save",
+            t + 1
+        )),
+        None => Ok(first),
+    }
+}
+
+/// What a model's snapshot leaves out.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+enum Dropped {
+    Nothing,
+    Force,
+    Torque,
+}
+
+/// A model of the part of a world that the pending-command test is about: bodies on a
+/// line, each with a position, a speed, an angle, a turning rate, and the force and torque
+/// that wait for the next tick (in this order). It is not the engine and it is not an
+/// oracle. It exists so that the procedure can be shown to accept a snapshot that keeps
+/// everything and to reject one that drops the waiting sums, before any engine is asked.
+struct PendingModel {
+    seed: u64,
+    tick: u64,
+    bodies: Vec<[f32; 6]>,
+    saved: Option<(u64, Vec<[f32; 6]>)>,
+    dropped: Dropped,
+    /// Whether the model's hash covers the waiting sums. With `false` the hash right after
+    /// a restore cannot tell that they are gone; only the ticks after it can.
+    hash_sees_pending: bool,
+}
+
+impl PendingModel {
+    const H: f32 = 1.0 / 60.0;
+
+    fn new(seed: u64, bodies: usize, dropped: Dropped, hash_sees_pending: bool) -> PendingModel {
+        let mut rng = Rng::new(seed, 0x0308_0004);
+        PendingModel {
+            seed,
+            tick: 0,
+            bodies: (0..bodies)
+                .map(|_| {
+                    [
+                        rng.range(-5.0, 5.0) as f32,
+                        rng.range(-5.0, 5.0) as f32,
+                        rng.range(-3.0, 3.0) as f32,
+                        rng.range(-5.0, 5.0) as f32,
+                        0.0,
+                        0.0,
+                    ]
+                })
+                .collect(),
+            saved: None,
+            dropped,
+            hash_sees_pending,
+        }
+    }
+}
+
+impl Pending for PendingModel {
+    fn inputs(&mut self) {
+        let mut rng = Rng::new(self.seed, 0x0308_2000_0000 + self.tick);
+        for _ in 0..rng.int(0, 3) {
+            let i = rng.int(0, self.bodies.len() as i64 - 1) as usize;
+            if rng.int(0, 1) == 0 {
+                self.bodies[i][4] += rng.range(-10.0, 10.0) as f32;
+            } else {
+                self.bodies[i][5] += rng.range(-1.0, 1.0) as f32;
+            }
+        }
+    }
+
+    fn push(&mut self) {
+        // Larger than everything the inputs of one tick can add, so the sums are not zero.
+        self.bodies[0][4] += 100.0;
+        self.bodies[0][5] += 10.0;
+    }
+
+    fn save(&mut self) {
+        let mut copy = self.bodies.clone();
+        for body in &mut copy {
+            match self.dropped {
+                Dropped::Nothing => {}
+                Dropped::Force => body[4] = 0.0,
+                Dropped::Torque => body[5] = 0.0,
+            }
+        }
+        self.saved = Some((self.tick, copy));
+    }
+
+    fn restore(&mut self) {
+        let (tick, bodies) = self.saved.clone().expect("restore before save");
+        self.tick = tick;
+        self.bodies = bodies;
+    }
+
+    fn step(&mut self) {
+        for b in &mut self.bodies {
+            b[1] += Self::H * b[4];
+            b[0] += Self::H * b[1];
+            b[3] += Self::H * b[5];
+            b[2] += Self::H * b[3];
+            b[4] = 0.0;
+            b[5] = 0.0;
+        }
+        self.tick += 1;
+    }
+
+    fn hash(&self) -> u64 {
+        let mut bytes = self.tick.to_le_bytes().to_vec();
+        let hashed = if self.hash_sees_pending { 6 } else { 4 };
+        for body in &self.bodies {
+            for x in &body[..hashed] {
+                bytes.extend(x.to_bits().to_le_bytes());
+            }
+        }
+        fnv1a(&bytes)
+    }
+}
+
+/// How the engine's world is brought back.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+enum Way {
+    Rollback,
+    Image,
+}
+
+/// The engine's world in the pending-command test.
+struct PendingEngine {
+    scene: StateScene,
+    pushed: BodyHandle,
+    force: Vec3,
+    /// From the pushed body's origin to the point the force acts at, world axes.
+    offset: [f64; 3],
+    torque: Vec3,
+    way: Way,
+    snapshot: RollbackSnapshot,
+    saved: Option<(scenes::Host, Vec<u8>)>,
+}
+
+/// Where the force and torque sums of the pushed body are in an image, by the test's own
+/// table of `SNAPSHOT.md` section 4.
+fn pending_at(bytes: &[u8]) -> (usize, usize) {
+    let fields = image::walk(bytes, &layout::SECTIONS)
+        .unwrap_or_else(|why| panic!("the layout of SNAPSHOT.md does not fit the image: {why}"));
+    let record = fields
+        .iter()
+        .find(|f| {
+            f.part == "bodies"
+                && f.name == "user_tag"
+                && image::read_u64(bytes, f.at) == PENDING_TAG
+        })
+        .expect("the pushed body is not in the image")
+        .record;
+    let at = |name: &str| {
+        fields
+            .iter()
+            .find(|f| f.part == "bodies" && f.record == record && f.name == name)
+            .unwrap_or_else(|| panic!("no field bodies.{name}"))
+            .at
+    };
+    (at("force"), at("torque"))
+}
+
+fn three(bytes: &[u8], at: usize) -> [f32; 3] {
+    [
+        image::read_f32(bytes, at),
+        image::read_f32(bytes, at + 4),
+        image::read_f32(bytes, at + 8),
+    ]
+}
+
+impl PendingEngine {
+    fn new(seed: u64, bodies: usize, rate: u32, way: Way, push: &PendingPush) -> PendingEngine {
+        let mut scene = StateScene::new(seed, bodies, rate);
+        let desc = BodyDesc {
+            body_type: BodyType::Dynamic,
+            position: v(0.0, 30.0, 0.0),
+            user_tag: PENDING_TAG,
+            ..BodyDesc::default()
+        };
+        let pushed = scene.world.create_body(&desc).expect("create_body");
+        scene
+            .world
+            .create_shape(pushed, &good_shape())
+            .expect("create_shape");
+        PendingEngine {
+            scene,
+            pushed,
+            force: scenes::vec3(push.force),
+            offset: push.offset,
+            torque: scenes::vec3(push.torque),
+            way,
+            snapshot: RollbackSnapshot::new(),
+            saved: None,
+        }
+    }
+}
+
+impl Pending for PendingEngine {
+    fn inputs(&mut self) {
+        self.scene.inputs();
+    }
+
+    fn push(&mut self) {
+        let world = &mut self.scene.world;
+        let state = world.body_state(self.pushed).expect("body_state");
+        assert!(!state.asleep, "the pushed body sleeps before the push");
+        let point = scenes::vec3(add(scenes::v3(state.position), self.offset));
+        world
+            .apply_force(self.pushed, self.force, point)
+            .expect("apply_force");
+        world
+            .apply_torque(self.pushed, self.torque)
+            .expect("apply_torque");
+    }
+
+    fn save(&mut self) {
+        let world = &self.scene.world;
+        let bytes = scenes::image_of(world);
+        assert_eq!(
+            image::independent_hash(&bytes),
+            Ok(scenes::hash_of(world)),
+            "with commands pending, state_hash() is not FNV-1a over sections 2 to 10 of the image"
+        );
+        let (at_force, at_torque) = pending_at(&bytes);
+        let (force, torque) = (three(&bytes, at_force), three(&bytes, at_torque));
+        assert!(
+            force.iter().any(|x| *x != 0.0) && torque.iter().any(|x| *x != 0.0),
+            "the image written with commands pending holds force {force:?} and torque {torque:?} for the pushed \
+             body: nothing waits for the next tick"
+        );
+        world
+            .save_rollback(&mut self.snapshot)
+            .expect("save_rollback");
+        self.saved = Some((self.scene.host.clone(), bytes));
+    }
+
+    fn restore(&mut self) {
+        let (host, bytes) = self.saved.clone().expect("restore before save");
+        match self.way {
+            Way::Rollback => self
+                .scene
+                .world
+                .restore_rollback(&self.snapshot)
+                .expect("restore_rollback"),
+            Way::Image => {
+                self.scene.world = World::read_image(&bytes, &self.scene.assets, &self.scene.caps)
+                    .expect("read_image of the saved image");
+            }
+        }
+        self.scene.host = host;
+        assert!(
+            scenes::image_of(&self.scene.world) == bytes,
+            "after the restore ({:?}) the image of the world is not the saved image",
+            self.way
+        );
+    }
+
+    fn step(&mut self) {
+        scenes::plain_step(&mut self.scene.world);
+    }
+
+    fn hash(&self) -> u64 {
+        scenes::hash_of(&self.scene.world)
+    }
+}
+
+/// The push of one case: 50 to 500 N at a point up to 1 m from the body's origin, and 5 to
+/// 50 N m. The pushed body is a sphere of about 524 kg and 52 kg m^2, so one substep of
+/// either changes a velocity by 2e-4 or more: thousands of `f32` gaps.
+struct PendingPush {
+    force: [f64; 3],
+    offset: [f64; 3],
+    torque: [f64; 3],
+}
+
+struct PendingCase {
+    bodies: usize,
+    save_tick: u64,
+    ticks: u64,
+    world_seed: u64,
+    rate: u32,
+    push: PendingPush,
+}
+
+fn pending_cases(seed: u64) -> Vec<PendingCase> {
+    let mut rng = Rng::new(seed, 0x0308_0003);
+    (0..PENDING_CASES_PER_SEED)
+        .map(|case| {
+            let mut d = Draw::new(&mut rng, case);
+            let bodies = d.log_int(1, PENDING_MAX_BODIES) as usize;
+            let save_tick = d.log_int(0, PENDING_MAX_SAVE_TICK) as u64;
+            let ticks = d.log_int(1, PENDING_MAX_TICKS) as u64;
+            let force = d.range(50.0, 500.0);
+            let torque = d.range(5.0, 50.0);
+            let reach = d.range(0.0, 1.0);
+            let rng = d.rng();
+            PendingCase {
+                bodies,
+                save_tick,
+                ticks,
+                world_seed: rng.next_u64(),
+                rate: scenes::DEFAULT_RATES_HZ[case % 2],
+                push: PendingPush {
+                    force: scale(rng.unit_vec(), force),
+                    offset: scale(rng.unit_vec(), reach),
+                    torque: scale(rng.unit_vec(), torque),
+                },
+            }
+        })
+        .collect()
+}
+
+// Catches: a rollback snapshot or an image that leaves out the force and torque sums, or
+// any other command that waits for the next tick; a restore that clears them; a hash that
+// does not cover them. A host that applies its forces and then saves (a Unity
+// `FixedUpdate` does) would lose them on every rollback.
+// Negative checks (N-oracle): the same procedure rejects a model whose snapshot drops the
+// force sum or the torque sum, also when the model's hash is blind to them. With the
+// engine: the saved image with the pushed body's force, or torque, set to zero gives
+// another hash after one tick, so the comparison would see the loss.
+//
+// Review finding M3: no test saved while a command was pending. Under choice f of D-033 a
+// force lasts one tick, so `force` and `torque` were zero at every save.
+#[test]
+fn at_03_08_rollback_with_pending_forces_replays_bit_for_bit() {
+    let mut all = Vec::new();
+    for seed in seeds() {
+        let cases = pending_cases(seed);
+        let mut rejected = 0usize;
+        for (index, case) in cases.iter().enumerate() {
+            for sees in [true, false] {
+                let mut right =
+                    PendingModel::new(case.world_seed, case.bodies, Dropped::Nothing, sees);
+                if let Err(why) = pending_rule(&mut right, case.save_tick, case.ticks) {
+                    panic!(
+                        "a model whose snapshot keeps everything fails the rule, case {index}, seed {seed:#x}: {why}"
+                    );
+                }
+                for dropped in [Dropped::Force, Dropped::Torque] {
+                    let mut wrong = PendingModel::new(case.world_seed, case.bodies, dropped, sees);
+                    let result = pending_rule(&mut wrong, case.save_tick, case.ticks);
+                    assert!(
+                        result.is_err(),
+                        "N-oracle: a model whose snapshot drops {dropped:?} passes the rule (hash sees the sums: \
+                         {sees}), case {index}, seed {seed:#x}"
+                    );
+                    rejected += 1;
+                }
+            }
+        }
+        println!(
+            "AT-03-08 pending commands: seed {seed:#x}, {} cases: a model snapshot that keeps the sums passes; \
+             N-oracle: one that drops the force or the torque sum is rejected in all {rejected} runs, also with a \
+             hash that does not cover them",
+            cases.len()
+        );
+        all.push((seed, cases));
+    }
+
+    for (seed, cases) in all {
+        for (index, case) in cases.iter().enumerate() {
+            let at = format!(
+                "case {index}: {} bodies at {} Hz, saved at tick {} with a force and a torque pending, {} ticks \
+                 after it, seed {seed:#x}",
+                case.bodies, case.rate, case.save_tick, case.ticks
+            );
+            for way in [Way::Rollback, Way::Image] {
+                let mut engine =
+                    PendingEngine::new(case.world_seed, case.bodies, case.rate, way, &case.push);
+                let first = pending_rule(&mut engine, case.save_tick, case.ticks)
+                    .unwrap_or_else(|why| panic!("{at}, restored through {way:?}: {why}"));
+                if way == Way::Image {
+                    continue;
+                }
+                // The control: what the comparison sees when a restore loses a sum.
+                let (_, saved) = engine.saved.clone().expect("the rule saved");
+                let (at_force, at_torque) = pending_at(&saved);
+                for (name, field) in [("force", at_force), ("torque", at_torque)] {
+                    let mut bytes = saved.clone();
+                    for i in 0..3 {
+                        image::write_f32(&mut bytes, field + 4 * i, 0.0);
+                    }
+                    let mut world = World::read_image(
+                        &bytes,
+                        &engine.scene.assets,
+                        &engine.scene.caps,
+                    )
+                    .unwrap_or_else(|e| {
+                        panic!(
+                            "{at}: the saved image with a {name} sum of zero is refused with {e:?}"
+                        )
+                    });
+                    scenes::plain_step(&mut world);
+                    assert_ne!(
+                        scenes::hash_of(&world),
+                        first[0],
+                        "{at}: without the pending {name} the next tick ends in the same state: the {name} does \
+                         not act, or the comparison cannot see its loss"
+                    );
+                }
+            }
+        }
+        println!(
+            "AT-03-08 pending commands: seed {seed:#x}: {} cases replay bit for bit through restore_rollback and \
+             through read_image; without the pending force or torque the first tick differs",
+            cases.len()
+        );
+    }
+}
+
+// Catches: a field that is saved and not hashed, or hashed and not restored; raw memory
+// hashed with padding (the hash would not be the FNV-1a of the image's state bytes); a
+// schema that leaves bytes of the image unnamed; a field of SNAPSHOT.md that is missing; a
+// loader that drops a bit of a body's flags (its type, enabled, asleep).
+// A new field that the schema names and the loader or the hash forgets fails here too.
+#[test]
+fn at_03_08_hash_covers_every_field_of_the_schema() {
+    // The two lists of this test name each field of SNAPSHOT.md section 4 once.
+    let listed: BTreeSet<(&str, &str)> = image::VALUE_FIELDS
+        .iter()
+        .chain(&image::LINK_FIELDS)
+        .copied()
+        .collect();
+    assert_eq!(
+        listed.len(),
+        image::VALUE_FIELDS.len() + image::LINK_FIELDS.len(),
+        "a field is listed twice"
+    );
+
+    for seed in seeds() {
+        let mut accepted: BTreeSet<(&str, &str)> = BTreeSet::new();
+        let (mut changes, mut refused) = (0usize, 0usize);
+        // The changes of a body's flags, as (which bit, accepted or not).
+        let mut flag_changes: Vec<(usize, bool)> = Vec::new();
+        // Static bodies whose type was changed to kinematic (second test review, finding
+        // m5): a loader that refuses every changed type bit must not pass.
+        let mut static_to_kinematic = 0usize;
+        for (n, &bodies) in COVERAGE_BODIES.iter().enumerate() {
+            let rate = scenes::DEFAULT_RATES_HZ[n % 2];
+            let mut scene = StateScene::new(seed.wrapping_add(n as u64), bodies, rate);
+            for _ in 0..COVERAGE_TICKS {
+                scene.inputs();
+                scenes::plain_step(&mut scene.world);
+            }
+            // Commands that wait for the next tick are state too.
+            scene.inputs();
+            let original = scenes::image_of(&scene.world);
+            let hash = scenes::hash_of(&scene.world);
+            assert_eq!(
+                image::independent_hash(&original),
+                Ok(hash),
+                "state_hash() is not FNV-1a over sections 2 to 10 of the image; seed {seed:#x}"
+            );
+
+            let schema = phys_world::image_schema();
+            let named: BTreeSet<(&str, &str)> = schema
+                .iter()
+                .flat_map(|section| section.parts.iter())
+                .flat_map(|part| part.fields.iter().map(move |field| (part.name, field.name)))
+                .collect();
+            for field in &listed {
+                assert!(
+                    named.contains(field),
+                    "the schema lacks {}.{} of SNAPSHOT.md section 4",
+                    field.0,
+                    field.1
+                );
+            }
+            let fields = image::walk(&original, schema).unwrap_or_else(|why| {
+                panic!("the schema does not describe the image, seed {seed:#x}: {why}")
+            });
+
+            for field in &fields {
+                let is_flags = field.part == "bodies" && field.name == "flags";
+                for variant in 0..image::variants(field) {
+                    let mut changed = original.clone();
+                    if !image::mutate(&mut changed, field, variant) {
+                        continue;
+                    }
+                    changes += 1;
+                    let what = if is_flags {
+                        format!(
+                            "bodies.flags of record {} (the bit \"{}\")",
+                            field.record,
+                            image::FLAG_BITS[variant].1
+                        )
+                    } else {
+                        format!("{}.{} of record {}", field.part, field.name, field.record)
+                    };
+                    // A static body made kinematic: types 0 and 1 of SNAPSHOT.md 4. Both
+                    // have inverse mass 0, so the changed image holds a possible body.
+                    let to_kinematic = is_flags
+                        && image::FLAG_BITS[variant].0 == 1
+                        && image::read_u32(&original, field.at) & 3 == 0;
+                    static_to_kinematic += usize::from(to_kinematic);
+                    match World::read_image(&changed, &scene.assets, &scene.caps) {
+                        Err(why) => {
+                            assert!(
+                                !to_kinematic,
+                                "{what}: the loader refused, with {why:?}, an image in which a static body is \
+                                 kinematic and nothing else differs; that is a possible body (NETCODE.md 6), so \
+                                 the type bit is not restored; seed {seed:#x}"
+                            );
+                            refused += 1;
+                            if is_flags {
+                                flag_changes.push((variant, false));
+                            }
+                        }
+                        Ok(world) => {
+                            assert_ne!(
+                                scenes::hash_of(&world),
+                                hash,
+                                "{what} was changed in the image and the loaded world has the old hash: the field \
+                                 is not restored or not hashed; seed {seed:#x}"
+                            );
+                            assert!(
+                                scenes::image_of(&world) == changed,
+                                "{what}: the loader did not keep the bytes it read; seed {seed:#x}"
+                            );
+                            if is_flags {
+                                flag_changes.push((variant, true));
+                            }
+                            // For the flags, only a bit that is valid on its own counts.
+                            if !is_flags || variant < image::FLAG_BITS_ACCEPTED {
+                                accepted.insert((field.part, field.name));
+                            }
+                        }
+                    }
+                }
+            }
+        }
+        println!(
+            "AT-03-08 coverage: seed {seed:#x}: {changes} one-field changes, {refused} refused by the loader, {} accepted",
+            changes - refused
+        );
+        for (variant, (bit, name)) in image::FLAG_BITS.iter().enumerate() {
+            let count = |accepted: bool| {
+                flag_changes
+                    .iter()
+                    .filter(|c| **c == (variant, accepted))
+                    .count()
+            };
+            let (taken, turned_down) = (count(true), count(false));
+            println!(
+                "  bodies.flags, bit {bit:#x} ({name}): {taken} changes accepted with another hash, {turned_down} refused"
+            );
+            assert!(
+                taken + turned_down > 0,
+                "no body's flag bit \"{name}\" was changed; seed {seed:#x}"
+            );
+            if variant < image::FLAG_BITS_ACCEPTED {
+                assert!(
+                    taken > 0,
+                    "no change of the flag bit \"{name}\" was accepted by the loader in any of the worlds; seed \
+                     {seed:#x}"
+                );
+            }
+        }
+        println!(
+            "  bodies.flags, type static changed to kinematic: {static_to_kinematic} changes, all accepted with \
+             another hash"
+        );
+        assert!(
+            static_to_kinematic > 0,
+            "no static body in any of the worlds had its type changed to kinematic; seed {seed:#x}"
+        );
+        for field in image::VALUE_FIELDS {
+            assert!(
+                accepted.contains(&field),
+                "no change of {}.{} was accepted by the loader in any of the worlds; seed {seed:#x}",
+                field.0,
+                field.1
+            );
+        }
+    }
+}
+
+// ---- AT-03-08: the layout of the image (review finding m12) ------------------------------
+
+const LAYOUT_HULL_ID: u64 = 0x0A55_E700_0000_0001;
+/// A tick of 16,666,667 ns as the image must hold it: little-endian (`SNAPSHOT.md` 1).
+const TICK_60_HZ_BYTES: [u8; 8] = [0x2B, 0x50, 0xFE, 0x00, 0x00, 0x00, 0x00, 0x00];
+/// The substep count of the layout worlds. Not the engine's default: the test knows it.
+const LAYOUT_SUBSTEPS: u32 = 3;
+
+#[derive(Clone, Debug)]
+struct LayoutShape {
+    /// `None`: the hull asset.
+    geom: Option<Geom>,
+    local_position: [f32; 3],
+    local_rotation: [f32; 4],
+    density: f32,
+    /// Static friction, kinetic friction, restitution.
+    material: [f32; 3],
+}
+
+#[derive(Clone, Debug)]
+struct LayoutBody {
+    tag: u64,
+    body_type: BodyType,
+    origin: [f32; 3],
+    rotation: [f32; 4],
+    linear_velocity: [f32; 3],
+    angular_velocity: [f32; 3],
+    gravity_scale: f32,
+    linear_damping: f32,
+    angular_damping: f32,
+    asleep: bool,
+    enabled: bool,
+    /// A force and the world point it acts at, given before the image is written.
+    force: Option<([f32; 3], [f32; 3])>,
+    torque: Option<[f32; 3]>,
+    shapes: Vec<LayoutShape>,
+    /// Made and destroyed again: its slot and its shapes' slots are free in the image.
+    destroyed: bool,
+}
+
+/// A world in which every field of `SNAPSHOT.md` section 4 holds a value the test chose.
+struct LayoutWorld {
+    tick_nanos: u64,
+    gravity: [f32; 3],
+    hull_points: Vec<[f32; 3]>,
+    /// In the order they are made.
+    bodies: Vec<LayoutBody>,
+}
+
+/// One of the 24 quaternions whose components are 0 and one ±1, or four ±1/2. Their
+/// length is exactly 1, so "unit length within 1e-3, then normalised" (`ARCHITECTURE.md`
+/// 6) leaves every bit, and the image can be compared to the bit.
+fn exact_rotation(rng: &mut Rng) -> [f32; 4] {
+    if rng.int(0, 2) == 0 {
+        let mut q = [0.0f32; 4];
+        q[rng.int(0, 3) as usize] = rng.sign() as f32;
+        q
+    } else {
+        [
+            0.5 * rng.sign() as f32,
+            0.5 * rng.sign() as f32,
+            0.5 * rng.sign() as f32,
+            0.5 * rng.sign() as f32,
+        ]
+    }
+}
+
+fn three_in(rng: &mut Rng, size: f64) -> [f32; 3] {
+    [
+        rng.range(-size, size) as f32,
+        rng.range(-size, size) as f32,
+        rng.range(-size, size) as f32,
+    ]
+}
+
+/// A shape of kind 0 (sphere), 1 (box), 2 (capsule) or 3 (the hull asset), 0.25 to 0.75 m
+/// from the body's origin, so that the centre of mass is not at the origin.
+fn layout_shape(rng: &mut Rng, kind: u32) -> LayoutShape {
+    let size = rng.range(0.1, 0.6) as f32;
+    let (a, b, c) = (
+        f64::from(size),
+        f64::from(size * 0.5),
+        f64::from(size * 0.75),
+    );
+    let geom = match kind {
+        0 => Some(Geom::Sphere { radius: a }),
+        1 => Some(Geom::Box { half: [a, b, c] }),
+        2 => Some(Geom::Capsule {
+            half_height: a,
+            radius: b,
+        }),
+        _ => None,
+    };
+    let static_friction = rng.range(0.25, 1.0) as f32;
+    let away = scale(rng.unit_vec(), rng.range(0.25, 0.75));
+    LayoutShape {
+        geom,
+        local_position: v3_to_f32(away),
+        local_rotation: exact_rotation(rng),
+        density: rng.range(200.0, 4000.0) as f32,
+        material: [
+            static_friction,
+            static_friction * 0.5,
+            rng.range(0.0, 1.0) as f32,
+        ],
+    }
+}
+
+fn layout_body(rng: &mut Rng, body_type: BodyType, moving: bool, kinds: &[u32]) -> LayoutBody {
+    LayoutBody {
+        tag: rng.next_u64() | 1,
+        body_type,
+        origin: three_in(rng, 20.0),
+        rotation: exact_rotation(rng),
+        linear_velocity: if moving { three_in(rng, 5.0) } else { [0.0; 3] },
+        angular_velocity: if moving { three_in(rng, 3.0) } else { [0.0; 3] },
+        gravity_scale: rng.range(-2.0, 2.0) as f32,
+        linear_damping: rng.range(0.0, 2.0) as f32,
+        angular_damping: rng.range(0.0, 2.0) as f32,
+        asleep: false,
+        enabled: true,
+        force: None,
+        torque: None,
+        shapes: kinds.iter().map(|&kind| layout_shape(rng, kind)).collect(),
+        destroyed: false,
+    }
+}
+
+/// Seven bodies, one of them destroyed again: a dynamic body with a torque pending; the
+/// destroyed one; a dynamic body of two shapes with a force pending; a static body with
+/// the hull; a kinematic body; a sleeping body; a disabled body.
+fn layout_world(seed: u64, rate_hz: u32) -> LayoutWorld {
+    let mut rng = Rng::new(seed, 0x0308_0005 + u64::from(rate_hz));
+    let rng = &mut rng;
+    let mut with_torque = layout_body(rng, BodyType::Dynamic, true, &[1]);
+    with_torque.torque = Some(three_in(rng, 30.0));
+    let mut destroyed = layout_body(rng, BodyType::Dynamic, true, &[0, 2]);
+    destroyed.destroyed = true;
+    let mut with_force = layout_body(rng, BodyType::Dynamic, true, &[0, 2]);
+    with_force.force = Some((three_in(rng, 50.0), three_in(rng, 20.0)));
+    let fixed = layout_body(rng, BodyType::Static, false, &[3]);
+    let moved = layout_body(rng, BodyType::Kinematic, true, &[0]);
+    let mut asleep = layout_body(rng, BodyType::Dynamic, true, &[2]);
+    asleep.asleep = true;
+    let mut disabled = layout_body(rng, BodyType::Dynamic, false, &[1]);
+    disabled.enabled = false;
+    LayoutWorld {
+        tick_nanos: scenes::tick_nanos(rate_hz),
+        gravity: [
+            rng.range(-1.0, 1.0) as f32,
+            rng.range(-20.0, -1.0) as f32,
+            rng.range(-1.0, 1.0) as f32,
+        ],
+        hull_points: (0..10)
+            .map(|_| {
+                [
+                    rng.range(-0.5, 0.5) as f32,
+                    rng.range(-0.4, 0.4) as f32,
+                    rng.range(-0.3, 0.3) as f32,
+                ]
+            })
+            .collect(),
+        bodies: vec![
+            with_torque,
+            destroyed,
+            with_force,
+            fixed,
+            moved,
+            asleep,
+            disabled,
+        ],
+    }
+}
+
+fn expect_shape(s: &LayoutShape) -> ExpectShape {
+    let (kind, size) = match &s.geom {
+        Some(Geom::Sphere { radius }) => (0, [*radius as f32, 0.0, 0.0]),
+        Some(Geom::Box { half }) => (1, v3_to_f32(*half)),
+        Some(Geom::Capsule {
+            half_height,
+            radius,
+        }) => (2, [*half_height as f32, *radius as f32, 0.0]),
+        Some(Geom::Hull { .. }) => unreachable!("the layout world names its hull by the asset"),
+        None => (3, [0.0; 3]),
+    };
+    ExpectShape {
+        kind,
+        hull_asset: s.geom.is_none().then_some(LAYOUT_HULL_ID),
+        size,
+        local_position: s.local_position,
+        local_rotation: s.local_rotation,
+        density: s.density,
+        static_friction: s.material[0],
+        kinetic_friction: s.material[1],
+        restitution: s.material[2],
+    }
+}
+
+/// What the image of the layout world must hold, from what the test gave and from the
+/// mass oracle of AT-03-02. Nothing here comes from the engine but the asset's content
+/// hash, which the test cannot know and only looks for at the place the document names.
+fn layout_expect(w: &LayoutWorld, hull_hash: u64, tick: u64) -> ExpectImage {
+    let bodies = w
+        .bodies
+        .iter()
+        .filter(|b| !b.destroyed)
+        .map(|b| {
+            let type_bits = match b.body_type {
+                BodyType::Static => 0,
+                BodyType::Kinematic => 1,
+                BodyType::Dynamic => 2,
+            };
+            let mass = (b.body_type == BodyType::Dynamic).then(|| {
+                let parts: Vec<Part> = b
+                    .shapes
+                    .iter()
+                    .map(|s| Part {
+                        geom: s
+                            .geom
+                            .clone()
+                            .expect("a dynamic body of the layout world has no hull"),
+                        pos: v3_of(s.local_position),
+                        rot: q4_of(s.local_rotation),
+                        density: f64::from(s.density),
+                    })
+                    .collect();
+                let p = mass::principal(&mass::body_props(&parts));
+                ExpectMass {
+                    // ARCHITECTURE.md 6: x_com = x_origin + R(q) c.
+                    position: add(v3_of(b.origin), qrot(q4_of(b.rotation), p.center)),
+                    center: p.center,
+                    mass: p.mass,
+                    moments: p.moments,
+                    size: mass::body_radius(&parts, p.center),
+                }
+            });
+            ExpectBody {
+                user_tag: b.tag,
+                flags: type_bits | if b.enabled { 4 } else { 0 } | if b.asleep { 8 } else { 0 },
+                orientation: b.rotation,
+                linear_velocity: b.linear_velocity,
+                angular_velocity: b.angular_velocity,
+                force: Some(b.force.map_or([0.0; 3], |f| f.0)),
+                // A force at a point adds r x F to the torque sum; not compared then.
+                torque: if b.force.is_some() {
+                    None
+                } else {
+                    Some(b.torque.unwrap_or([0.0; 3]))
+                },
+                gravity_scale: b.gravity_scale,
+                linear_damping: b.linear_damping,
+                angular_damping: b.angular_damping,
+                mass,
+                shapes: b.shapes.iter().map(expect_shape).collect(),
+            }
+        })
+        .collect();
+    ExpectImage {
+        tick,
+        tick_nanos: w.tick_nanos,
+        substeps: LAYOUT_SUBSTEPS,
+        gravity: w.gravity,
+        assets: vec![(LAYOUT_HULL_ID, hull_hash)],
+        bodies,
+        free_bodies: w.bodies.iter().filter(|b| b.destroyed).count(),
+        free_shapes: w
+            .bodies
+            .iter()
+            .filter(|b| b.destroyed)
+            .map(|b| b.shapes.len())
+            .sum(),
+    }
+}
+
+/// The layout world as an image that the test writes itself: slots in the order the
+/// bodies and shapes are made, a body's shapes linked in that order. Values that only an
+/// engine computes are filled from the oracle (inverse mass and moments, the centre of
+/// mass) or with any valid value (generations, the principal rotation).
+fn layout_model(w: &LayoutWorld, expect: &ExpectImage) -> ModelImage {
+    let (mut bodies, mut shapes) = (Vec::new(), Vec::new());
+    let (mut body_free, mut shape_free) = (Vec::new(), Vec::new());
+    let mut live = expect.bodies.iter();
+    for (slot, b) in w.bodies.iter().enumerate() {
+        let first = shapes.len() as u32;
+        if b.destroyed {
+            for k in 0..b.shapes.len() as u32 {
+                shape_free.push(first + k);
+                shapes.push(ModelShape::free(2));
+            }
+            body_free.push(slot as u32);
+            bodies.push(ModelBody::free(2));
+            continue;
+        }
+        let e = live.next().expect("one expected body for each live body");
+        for (k, s) in e.shapes.iter().enumerate() {
+            shapes.push(ModelShape {
+                generation: 1,
+                in_use: true,
+                kind: s.kind,
+                asset_slot: if s.hull_asset.is_some() {
+                    0
+                } else {
+                    layout::NONE
+                },
+                size: s.size,
+                local_position: s.local_position,
+                local_rotation: s.local_rotation,
+                density: s.density,
+                static_friction: s.static_friction,
+                kinetic_friction: s.kinetic_friction,
+                restitution: s.restitution,
+                body: slot as u32,
+                next_shape: if k + 1 < e.shapes.len() {
+                    first + k as u32 + 1
+                } else {
+                    layout::NONE
+                },
+            });
+        }
+        let (inverse_mass, inverse_inertia, position, center_of_mass) = match &e.mass {
+            Some(m) => (
+                (1.0 / m.mass) as f32,
+                [
+                    (1.0 / m.moments[0]) as f32,
+                    (1.0 / m.moments[1]) as f32,
+                    (1.0 / m.moments[2]) as f32,
+                ],
+                v3_to_f32(m.position),
+                v3_to_f32(m.center),
+            ),
+            None => (0.0, [0.0; 3], b.origin, [0.0; 3]),
+        };
+        bodies.push(ModelBody {
+            generation: 1,
+            in_use: true,
+            flags: e.flags,
+            first_shape: first,
+            user_tag: e.user_tag,
+            position,
+            orientation: e.orientation,
+            linear_velocity: e.linear_velocity,
+            angular_velocity: e.angular_velocity,
+            force: e.force.unwrap_or([0.0; 3]),
+            torque: e.torque.unwrap_or([1.0, 2.0, 3.0]),
+            inverse_mass,
+            inverse_inertia,
+            principal_rotation: [0.0, 0.0, 0.0, 1.0],
+            center_of_mass,
+            gravity_scale: e.gravity_scale,
+            linear_damping: e.linear_damping,
+            angular_damping: e.angular_damping,
+        });
+    }
+    ModelImage {
+        tick: expect.tick,
+        tick_nanos: expect.tick_nanos,
+        substeps: expect.substeps,
+        gravity: expect.gravity,
+        assets: expect.assets.clone(),
+        bodies,
+        body_free,
+        shapes,
+        shape_free,
+    }
+}
+
+fn quat_of(q: [f32; 4]) -> Quat {
+    Quat {
+        x: q[0],
+        y: q[1],
+        z: q[2],
+        w: q[3],
+    }
+}
+
+fn vec_of(a: [f32; 3]) -> Vec3 {
+    v(a[0], a[1], a[2])
+}
+
+/// The layout world in the engine, through the public API. Returns the hull's content
+/// hash as `register_hull` gave it.
+fn build_layout_world(w: &LayoutWorld) -> (World, u64) {
+    let mut world = scenes::new_world(&scenes::config(
+        w.tick_nanos,
+        Some(LAYOUT_SUBSTEPS),
+        v3_of(w.gravity),
+        scenes::capacities(8, 12, 2),
+    ));
+    let points: Vec<Vec3> = w.hull_points.iter().map(|p| vec_of(*p)).collect();
+    let hull_hash = world
+        .register_hull(LAYOUT_HULL_ID, &points)
+        .expect("register_hull");
+    let mut doomed = Vec::new();
+    for b in &w.bodies {
+        let desc = BodyDesc {
+            body_type: b.body_type,
+            position: vec_of(b.origin),
+            rotation: quat_of(b.rotation),
+            gravity_scale: b.gravity_scale,
+            linear_damping: b.linear_damping,
+            angular_damping: b.angular_damping,
+            user_tag: b.tag,
+            ..BodyDesc::default()
+        };
+        let body = world.create_body(&desc).expect("create_body");
+        for s in &b.shapes {
+            let mut desc = scenes::default_shape();
+            desc.kind = match &s.geom {
+                Some(Geom::Sphere { radius }) => ShapeKind::Sphere {
+                    radius: *radius as f32,
+                },
+                Some(Geom::Box { half }) => ShapeKind::Box {
+                    half_extents: scenes::vec3(*half),
+                },
+                Some(Geom::Capsule {
+                    half_height,
+                    radius,
+                }) => ShapeKind::Capsule {
+                    half_height: *half_height as f32,
+                    radius: *radius as f32,
+                },
+                Some(Geom::Hull { .. }) | None => ShapeKind::Hull {
+                    asset: LAYOUT_HULL_ID,
+                },
+            };
+            desc.local_position = vec_of(s.local_position);
+            desc.local_rotation = quat_of(s.local_rotation);
+            desc.density = s.density;
+            desc.material = scenes::material(s.material[0], s.material[1], s.material[2]);
+            world.create_shape(body, &desc).expect("create_shape");
+        }
+        // The velocities last, when the centre of mass is known (as `scenes::spawn_from`).
+        let mut state = world.body_state(body).expect("body_state");
+        state.linear_velocity = vec_of(b.linear_velocity);
+        state.angular_velocity = vec_of(b.angular_velocity);
+        world
+            .set_body_state(body, &state, WakeMode::Wake)
+            .expect("set_body_state");
+        if let Some((force, point)) = b.force {
+            world
+                .apply_force(body, vec_of(force), vec_of(point))
+                .expect("apply_force");
+        }
+        if let Some(torque) = b.torque {
+            world
+                .apply_torque(body, vec_of(torque))
+                .expect("apply_torque");
+        }
+        if b.asleep {
+            world.set_asleep(body, true).expect("set_asleep");
+        }
+        if !b.enabled {
+            world.set_enabled(body, false).expect("set_enabled");
+        }
+        if b.destroyed {
+            doomed.push(body);
+        }
+    }
+    for body in doomed {
+        world.destroy_body(body).expect("destroy_body");
+    }
+    (world, hull_hash)
+}
+
+// Catches: another layout under format version 1 (a body record in another order, a
+// record with a filler, big-endian numbers); `image_schema()` describing something other
+// than `SNAPSHOT.md` section 4; the body's origin stored where the document says "the
+// centre of mass"; force and torque sums in each other's place; a free slot that is not
+// zeros; links that are not slot numbers.
+// Negative checks (N-oracle): images that the test writes itself, wrong in each of those
+// ways, and wrong copies of the table, must all be rejected by the same two rules.
+//
+// Review finding m12. Before it, every test read the image through the engine's own
+// schema, so the bytes only had to agree with themselves.
+#[test]
+fn at_03_08_image_layout_matches_snapshot_md() {
+    // The test's own table: it tiles, and wrong copies of it are told apart.
+    let own = layout::describe(&layout::SECTIONS);
+    layout::tiles(&own).unwrap_or_else(|why| panic!("the test's table of SNAPSHOT.md: {why}"));
+    layout::compare(&own, &own).expect("the table against itself");
+    let body_part = own
+        .iter()
+        .position(|p| p.name == "bodies")
+        .expect("the part bodies");
+    let mut reordered = own.clone();
+    for f in &mut reordered[body_part].fields {
+        match f.0.as_str() {
+            "orientation" => f.2 = 24,
+            "position" => f.2 = 40,
+            _ => {}
+        }
+    }
+    reordered[body_part].fields.sort_by_key(|f| f.2);
+    let mut padded = own.clone();
+    padded[body_part].record_len = 160;
+    padded[body_part]
+        .fields
+        .push(("reserved".to_string(), FieldKind::U32, 156));
+    for (name, wrong) in [
+        ("orientation before position", &reordered),
+        ("a 160-byte body record with a filler", &padded),
+    ] {
+        layout::tiles(wrong).unwrap_or_else(|why| panic!("{name} should still tile: {why}"));
+        assert!(
+            layout::compare(&own, wrong).is_err(),
+            "N-oracle: a schema with {name} is taken for the layout of SNAPSHOT.md"
+        );
+    }
+    println!(
+        "AT-03-08 layout: the test's table tiles every record; N-oracle: a schema with the body record reordered, \
+         and one with a 160-byte body record, are rejected"
+    );
+
+    let mut all = Vec::new();
+    for seed in seeds() {
+        for rate in scenes::DEFAULT_RATES_HZ {
+            let w = layout_world(seed, rate);
+            // A hash and a tick that no engine gave: the model image is the test's own.
+            let expect = layout_expect(&w, 0x1122_3344_5566_7788, 0x0102_0304);
+            let model = layout_model(&w, &expect);
+            let right = layout::write_model(&model, Wrong::Nothing);
+            if let Err(why) = layout::check(&right, &expect, &LAYOUT_LIMITS) {
+                panic!(
+                    "an image written as SNAPSHOT.md says fails the rule, seed {seed:#x}: {why}"
+                );
+            }
+            assert!(
+                image::independent_hash(&right).is_ok(),
+                "the frame of the test's own image"
+            );
+            let mut wrong_images: Vec<(&str, Vec<u8>)> = vec![
+                (
+                    "big-endian numbers",
+                    layout::write_model(&model, Wrong::BigEndian),
+                ),
+                (
+                    "orientation before position",
+                    layout::write_model(&model, Wrong::OrientationBeforePosition),
+                ),
+                (
+                    "a 160-byte body record",
+                    layout::write_model(&model, Wrong::PaddedBodyRecord),
+                ),
+            ];
+            let mut origin = model.clone();
+            for (m, b) in origin.bodies.iter_mut().zip(&w.bodies) {
+                if m.in_use {
+                    m.position = b.origin;
+                }
+            }
+            wrong_images.push((
+                "the body's origin in place of the centre of mass",
+                layout::write_model(&origin, Wrong::Nothing),
+            ));
+            let mut swapped = model.clone();
+            for m in &mut swapped.bodies {
+                std::mem::swap(&mut m.force, &mut m.torque);
+            }
+            wrong_images.push((
+                "force and torque in each other's place",
+                layout::write_model(&swapped, Wrong::Nothing),
+            ));
+            let mut dirty = model.clone();
+            let free = dirty
+                .bodies
+                .iter_mut()
+                .find(|m| !m.in_use)
+                .expect("a free slot");
+            free.user_tag = 7;
+            wrong_images.push((
+                "a free slot that is not zeros",
+                layout::write_model(&dirty, Wrong::Nothing),
+            ));
+            let mut handles = model.clone();
+            for m in &mut handles.shapes {
+                if m.in_use {
+                    m.body += 1;
+                }
+            }
+            wrong_images.push((
+                "shape-to-body links that are not the slot numbers",
+                layout::write_model(&handles, Wrong::Nothing),
+            ));
+            for (name, bytes) in &wrong_images {
+                assert!(
+                    layout::check(bytes, &expect, &LAYOUT_LIMITS).is_err(),
+                    "N-oracle: an image with {name} passes the rule; seed {seed:#x}, {rate} Hz"
+                );
+            }
+            if rate == scenes::DEFAULT_RATES_HZ[0] {
+                println!(
+                    "AT-03-08 layout: seed {seed:#x}: the test's own image passes; N-oracle: {} wrong images are \
+                     rejected ({})",
+                    wrong_images.len(),
+                    wrong_images
+                        .iter()
+                        .map(|w| w.0)
+                        .collect::<Vec<_>>()
+                        .join("; ")
+                );
+            }
+            all.push((seed, rate, w));
+        }
+    }
+
+    // The engine's schema is the document's table.
+    if let Err(why) = layout::compare(&own, &layout::describe(phys_world::image_schema())) {
+        panic!("image_schema() is not the layout of SNAPSHOT.md section 4: {why}");
+    }
+    for (seed, rate, w) in all {
+        let (mut world, hull_hash) = build_layout_world(&w);
+        let bytes = scenes::image_of(&world);
+        let expect = layout_expect(&w, hull_hash, 0);
+        if let Err(why) = layout::check(&bytes, &expect, &LAYOUT_LIMITS) {
+            panic!("the image of the layout world, seed {seed:#x}, {rate} Hz: {why}");
+        }
+        if rate == 60 {
+            assert!(
+                bytes[image::HEADER_LEN + 8..image::HEADER_LEN + 16] == TICK_60_HZ_BYTES,
+                "tick_nanos of a 60 Hz world is not the bytes 2B 50 FE 00 00 00 00 00 at offset 8 of section 2"
+            );
+        }
+        // The tick counter is the first field of section 2, which starts at byte 304.
+        for _ in 0..3 {
+            scenes::plain_step(&mut world);
+        }
+        let after = scenes::image_of(&world);
+        assert_eq!(
+            after[image::HEADER_LEN..image::HEADER_LEN + 8],
+            3u64.to_le_bytes(),
+            "after 3 ticks the first 8 bytes of section 2 are not the tick 3, little-endian; seed {seed:#x}"
+        );
+    }
+}
+
+// ---- AT-03-12 ----------------------------------------------------------------------------
+
+const NON_FINITE: [(&str, f32); 3] = [
+    ("NaN", f32::NAN),
+    ("+infinity", f32::INFINITY),
+    ("-infinity", f32::NEG_INFINITY),
+];
+
+/// One float of an argument of type `T`, by name, with the way to set it.
+type Poke<T> = (String, Box<dyn Fn(&mut T, f32)>);
+
+fn scalar<T: 'static>(name: &str, set: fn(&mut T, f32)) -> Vec<Poke<T>> {
+    vec![(name.to_string(), Box::new(set))]
+}
+
+fn vector<T: 'static>(name: &str, get: fn(&mut T) -> &mut Vec3) -> Vec<Poke<T>> {
+    vec![
+        (
+            format!("{name}.x"),
+            Box::new(move |t: &mut T, v: f32| get(t).x = v),
+        ),
+        (
+            format!("{name}.y"),
+            Box::new(move |t: &mut T, v: f32| get(t).y = v),
+        ),
+        (
+            format!("{name}.z"),
+            Box::new(move |t: &mut T, v: f32| get(t).z = v),
+        ),
+    ]
+}
+
+fn rotation<T: 'static>(name: &str, get: fn(&mut T) -> &mut Quat) -> Vec<Poke<T>> {
+    vec![
+        (
+            format!("{name}.x"),
+            Box::new(move |t: &mut T, v: f32| get(t).x = v),
+        ),
+        (
+            format!("{name}.y"),
+            Box::new(move |t: &mut T, v: f32| get(t).y = v),
+        ),
+        (
+            format!("{name}.z"),
+            Box::new(move |t: &mut T, v: f32| get(t).z = v),
+        ),
+        (
+            format!("{name}.w"),
+            Box::new(move |t: &mut T, v: f32| get(t).w = v),
+        ),
+    ]
+}
+
+/// The call must fail with `InvalidArgument` and leave the hash and every byte of the
+/// image as they were.
+fn refused(world: &mut World, what: &str, call: &dyn Fn(&mut World) -> Result<(), PhysError>) {
+    let (hash, bytes) = (scenes::hash_of(world), scenes::image_of(world));
+    assert_eq!(
+        call(world),
+        Err(PhysError::InvalidArgument),
+        "{what}: not refused as an invalid argument"
+    );
+    assert_eq!(
+        scenes::hash_of(world),
+        hash,
+        "{what}: refused, and the hash changed"
+    );
+    assert!(
+        scenes::image_of(world) == bytes,
+        "{what}: refused, and the state changed"
+    );
+}
+
+/// Every float of the argument in turn as NaN, +infinity and -infinity; then the values
+/// that are out of range; then the valid argument, which must be taken (a call that
+/// refuses everything would pass the rest). Returns the number of refusals checked.
+fn check_call<T: Clone>(
+    world: &mut World,
+    name: &str,
+    good: &T,
+    pokes: &[Poke<T>],
+    out_of_range: &[(&str, T)],
+    call: &dyn Fn(&mut World, &T) -> Result<(), PhysError>,
+) -> usize {
+    let mut count = 0;
+    for (field, poke) in pokes {
+        for (label, bad) in NON_FINITE {
+            let mut argument = good.clone();
+            poke(&mut argument, bad);
+            refused(world, &format!("{name} with {field} = {label}"), &|w| {
+                call(w, &argument)
+            });
+            count += 1;
+        }
+    }
+    for (label, argument) in out_of_range {
+        refused(world, &format!("{name} with {label}"), &|w| {
+            call(w, argument)
+        });
+        count += 1;
+    }
+    assert_eq!(call(world, good), Ok(()), "{name} refuses valid arguments");
+    count
+}
+
+#[derive(Clone, Copy)]
+struct Pair {
+    a: Vec3,
+    b: Vec3,
+}
+
+fn v(x: f32, y: f32, z: f32) -> Vec3 {
+    Vec3 { x, y, z }
+}
+
+const ZERO_QUAT: Quat = Quat {
+    x: 0.0,
+    y: 0.0,
+    z: 0.0,
+    w: 0.0,
+};
+/// Twice the identity: its length is not 1 within 1e-3 (ARCHITECTURE.md section 6).
+const LONG_QUAT: Quat = Quat {
+    x: 0.0,
+    y: 0.0,
+    z: 0.0,
+    w: 2.0,
+};
+
+fn good_body() -> BodyDesc {
+    BodyDesc {
+        body_type: BodyType::Dynamic,
+        position: v(1.0, 2.0, 3.0),
+        rotation: Quat {
+            x: 0.5,
+            y: 0.5,
+            z: 0.5,
+            w: 0.5,
+        },
+        linear_velocity: v(0.5, -1.0, 2.0),
+        angular_velocity: v(1.0, 0.25, -0.5),
+        gravity_scale: 0.5,
+        linear_damping: 0.125,
+        angular_damping: 0.25,
+        ..BodyDesc::default()
+    }
+}
+
+fn good_shape() -> ShapeDesc {
+    // Every field that Phase 3 has is set; a later phase's fields keep their defaults.
+    let mut desc = scenes::default_shape();
+    desc.kind = ShapeKind::Sphere { radius: 0.5 };
+    desc.local_position = v(0.125, 0.0, -0.25);
+    desc.local_rotation = Quat {
+        x: 0.5,
+        y: -0.5,
+        z: 0.5,
+        w: 0.5,
+    };
+    desc.density = 1000.0;
+    desc.material = scenes::material(0.75, 0.5, 0.25);
+    desc
+}
+
+/// The sizes of every shape kind, each float in turn non-finite, negative and zero. A
+/// capsule's half height may be zero (that is a sphere), so only its other values are
+/// tried there.
+fn bad_shape_kinds() -> Vec<(String, ShapeKind)> {
+    let mut out = Vec::new();
+    let mut values: Vec<(&str, f32)> = NON_FINITE.to_vec();
+    values.extend([("a negative number", -1.0), ("zero", 0.0)]);
+    for (label, bad) in values {
+        out.push((
+            format!("a sphere's radius = {label}"),
+            ShapeKind::Sphere { radius: bad },
+        ));
+        for axis in 0..3 {
+            let mut half = [0.5f32, 0.25, 0.125];
+            half[axis] = bad;
+            let half_extents = v(half[0], half[1], half[2]);
+            out.push((
+                format!("a box's half extent {axis} = {label}"),
+                ShapeKind::Box { half_extents },
+            ));
+        }
+        out.push((
+            format!("a capsule's radius = {label}"),
+            ShapeKind::Capsule {
+                half_height: 0.5,
+                radius: bad,
+            },
+        ));
+        if bad != 0.0 {
+            out.push((
+                format!("a capsule's half height = {label}"),
+                ShapeKind::Capsule {
+                    half_height: bad,
+                    radius: 0.25,
+                },
+            ));
+        }
+    }
+    out
+}
+
+fn bad_materials() -> Vec<(&'static str, Material)> {
+    vec![
+        (
+            "negative static friction",
+            scenes::material(-0.25, 0.0, 0.25),
+        ),
+        (
+            "negative kinetic friction",
+            scenes::material(0.75, -0.25, 0.25),
+        ),
+        (
+            "kinetic friction above static friction",
+            scenes::material(0.5, 0.75, 0.25),
+        ),
+        // Restitution is a number from 0 to 1 (the user's order of 2026-12-09, D-034;
+        // ACCEPTANCE.md AT-08-07 has "restitution at most 1"). Review finding m9.
+        ("restitution below 0", scenes::material(0.75, 0.5, -0.25)),
+        ("restitution above 1", scenes::material(0.75, 0.5, 1.25)),
+    ]
+}
+
+/// 65 points of which each one is a corner of their convex hull: they lie on the bowl
+/// `z = (x^2 + y^2) / 2`, 13 by 5 of them, 0.25 m apart. Every coordinate is exact in
+/// `f32`. Between two neighbours the bowl is 7.8 mm below the straight line, so no honest
+/// hull builder can take a point for part of a face.
+fn bowl_points() -> Vec<Vec3> {
+    (0..65)
+        .map(|k| {
+            let (x, y) = (0.25 * (k % 13) as f32 - 1.5, 0.25 * (k / 13) as f32 - 0.5);
+            v(x, y, 0.5 * (x * x + y * y))
+        })
+        .collect()
+}
+
+/// 133 points whose hull has 8 corners: 125 points well inside the box of `corners` (a grid
+/// that stays 0.125 m or more from every face), and after them the 8 corners. Every
+/// coordinate is exact in `f32`. The points inside come first, so a builder that reads only
+/// the first 64 points gets a hull of an eighth of the volume.
+fn dense_box_points(corners: &[Vec3]) -> Vec<Vec3> {
+    let mut points: Vec<Vec3> = (0..125)
+        .map(|k| {
+            v(
+                0.25 + 0.125 * (k % 5) as f32,
+                0.25 + 0.125 * ((k / 5) % 5) as f32,
+                0.125 + 0.0625 * (k / 25) as f32,
+            )
+        })
+        .collect();
+    points.extend_from_slice(corners);
+    points
+}
+
+/// 128 points whose hull has 64 corners: the first 64 points of the bowl, each a corner,
+/// and before them 64 points inside their hull, each a corner moved half of the way to
+/// the mean of the 64 corners. The one nearest to the surface is 0.238 m inside the hull
+/// (computed once, outside the tests, from each of the 712 planes through three corners
+/// that have every other corner on one side), so no honest hull builder can take an inner
+/// point for a corner.
+fn bowl_with_inner_points() -> Vec<Vec3> {
+    let corners = &bowl_points()[..64];
+    let mean = |pick: fn(&Vec3) -> f32| corners.iter().map(pick).sum::<f32>() / 64.0;
+    let (cx, cy, cz) = (mean(|p| p.x), mean(|p| p.y), mean(|p| p.z));
+    let mut points: Vec<Vec3> = corners
+        .iter()
+        .map(|p| v(0.5 * (p.x + cx), 0.5 * (p.y + cy), 0.5 * (p.z + cz)))
+        .collect();
+    points.extend_from_slice(corners);
+    points
+}
+
+/// Point sets that have no convex hull with a volume, or too many corners. Review finding
+/// m9; `MATH.md` 4.3 ("Negative or zero volume is an error"), `ARCHITECTURE.md` 8 ("hull
+/// vertices (64)"). The sets in a plane and on a line are tilted against the axes, so a
+/// check of the bounding box alone does not find them; their coordinates are small
+/// multiples of 1/8, so the volume is zero exactly and not by rounding.
+fn bad_hulls(corners: &[Vec3]) -> Vec<(String, Vec<Vec3>)> {
+    let mut out: Vec<(String, Vec<Vec3>)> = (0..4)
+        .map(|n| (format!("{n} points"), corners[..n].to_vec()))
+        .collect();
+    out.push((
+        "65 points, each a corner of their hull".into(),
+        bowl_points(),
+    ));
+    out.push((
+        "8 different points in one plane".into(),
+        (0..8)
+            .map(|k| {
+                let (x, y) = (0.25 * k as f32, 0.125 * (k * k) as f32);
+                v(x, y, x + 2.0 * y)
+            })
+            .collect(),
+    ));
+    out.push((
+        "5 different points on one line".into(),
+        (0..5)
+            .map(|k| v(0.25 * k as f32, 0.5 * k as f32, -0.25 * k as f32))
+            .collect(),
+    ));
+    out.push(("8 points at one place".into(), vec![v(0.5, 0.25, -1.0); 8]));
+    out.push((
+        "3 different points, each of them twice".into(),
+        (0..6).map(|k| corners[k % 3]).collect(),
+    ));
+    out
+}
+
+// Catches: a NaN or an infinity stored silently, a setter that validates after it has
+// written, a zero or a long quaternion normalised into something, a mass that is not
+// positive, friction that is negative or larger moving than at rest, restitution outside
+// 0 to 1, a hull asset with no volume or with more corners than the format has room for,
+// a capacity above the format's limit, and a call that refuses valid arguments too: among
+// them a hull builder that counts the points it is given instead of the corners of their
+// hull, or that reads only the first 64 of them.
+#[test]
+fn at_03_12_bad_numbers_are_refused() {
+    for seed in seeds() {
+        for rate in scenes::DEFAULT_RATES_HZ {
+            let mut scene = StateScene::new(seed, REFUSAL_BODIES, rate);
+            for _ in 0..REFUSAL_TICKS {
+                scene.inputs();
+                scenes::plain_step(&mut scene.world);
+            }
+            let world = &mut scene.world;
+            let body = world
+                .create_body(&good_body())
+                .expect("create_body with valid arguments");
+            let shape = world
+                .create_shape(body, &good_shape())
+                .expect("create_shape with valid arguments");
+            let mut count = 0;
+
+            // create_body
+            let mut pokes = vector::<BodyDesc>("position", |d| &mut d.position);
+            pokes.extend(rotation::<BodyDesc>("rotation", |d| &mut d.rotation));
+            pokes.extend(vector::<BodyDesc>("linear_velocity", |d| {
+                &mut d.linear_velocity
+            }));
+            pokes.extend(vector::<BodyDesc>("angular_velocity", |d| {
+                &mut d.angular_velocity
+            }));
+            pokes.extend(scalar::<BodyDesc>("gravity_scale", |d, x| {
+                d.gravity_scale = x
+            }));
+            pokes.extend(scalar::<BodyDesc>("linear_damping", |d, x| {
+                d.linear_damping = x
+            }));
+            pokes.extend(scalar::<BodyDesc>("angular_damping", |d, x| {
+                d.angular_damping = x
+            }));
+            let out_of_range = [
+                (
+                    "a zero quaternion",
+                    BodyDesc {
+                        rotation: ZERO_QUAT,
+                        ..good_body()
+                    },
+                ),
+                (
+                    "a quaternion of length 2",
+                    BodyDesc {
+                        rotation: LONG_QUAT,
+                        ..good_body()
+                    },
+                ),
+                (
+                    "negative linear damping",
+                    BodyDesc {
+                        linear_damping: -1.0,
+                        ..good_body()
+                    },
+                ),
+                (
+                    "negative angular damping",
+                    BodyDesc {
+                        angular_damping: -1.0,
+                        ..good_body()
+                    },
+                ),
+            ];
+            count += check_call(
+                world,
+                "create_body",
+                &good_body(),
+                &pokes,
+                &out_of_range,
+                &|w, d| w.create_body(d).map(|_| ()),
+            );
+
+            // create_shape
+            let mut pokes = vector::<ShapeDesc>("local_position", |d| &mut d.local_position);
+            pokes.extend(rotation::<ShapeDesc>("local_rotation", |d| {
+                &mut d.local_rotation
+            }));
+            pokes.extend(scalar::<ShapeDesc>("density", |d, x| d.density = x));
+            pokes.extend(scalar::<ShapeDesc>("static_friction", |d, x| {
+                d.material.static_friction = x
+            }));
+            pokes.extend(scalar::<ShapeDesc>("kinetic_friction", |d, x| {
+                d.material.kinetic_friction = x
+            }));
+            pokes.extend(scalar::<ShapeDesc>("restitution", |d, x| {
+                d.material.restitution = x
+            }));
+            let kinds = bad_shape_kinds();
+            let mut out_of_range: Vec<(&str, ShapeDesc)> = kinds
+                .iter()
+                .map(|(label, kind)| {
+                    (
+                        label.as_str(),
+                        ShapeDesc {
+                            kind: *kind,
+                            ..good_shape()
+                        },
+                    )
+                })
+                .collect();
+            out_of_range.extend([
+                (
+                    "a zero quaternion",
+                    ShapeDesc {
+                        local_rotation: ZERO_QUAT,
+                        ..good_shape()
+                    },
+                ),
+                (
+                    "a quaternion of length 2",
+                    ShapeDesc {
+                        local_rotation: LONG_QUAT,
+                        ..good_shape()
+                    },
+                ),
+                (
+                    "negative density (negative mass)",
+                    ShapeDesc {
+                        density: -1000.0,
+                        ..good_shape()
+                    },
+                ),
+                (
+                    "zero density (no mass)",
+                    ShapeDesc {
+                        density: 0.0,
+                        ..good_shape()
+                    },
+                ),
+            ]);
+            for (label, material) in bad_materials() {
+                out_of_range.push((
+                    label,
+                    ShapeDesc {
+                        material,
+                        ..good_shape()
+                    },
+                ));
+            }
+            count += check_call(
+                world,
+                "create_shape",
+                &good_shape(),
+                &pokes,
+                &out_of_range,
+                &|w, d| w.create_shape(body, d).map(|_| ()),
+            );
+
+            // set_body_state
+            let state = world.body_state(body).expect("body_state");
+            let mut pokes = vector::<BodyState>("position", |s| &mut s.position);
+            pokes.extend(rotation::<BodyState>("rotation", |s| &mut s.rotation));
+            pokes.extend(vector::<BodyState>("linear_velocity", |s| {
+                &mut s.linear_velocity
+            }));
+            pokes.extend(vector::<BodyState>("angular_velocity", |s| {
+                &mut s.angular_velocity
+            }));
+            let out_of_range = [
+                (
+                    "a zero quaternion",
+                    BodyState {
+                        rotation: ZERO_QUAT,
+                        ..state
+                    },
+                ),
+                (
+                    "a quaternion of length 2",
+                    BodyState {
+                        rotation: LONG_QUAT,
+                        ..state
+                    },
+                ),
+            ];
+            for mode in [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto] {
+                count += check_call(
+                    world,
+                    "set_body_state",
+                    &state,
+                    &pokes,
+                    &out_of_range,
+                    &|w, s| w.set_body_state(body, s, mode),
+                );
+            }
+
+            // apply_force, apply_impulse, apply_torque
+            let push = Pair {
+                a: v(1.0, 2.0, 3.0),
+                b: v(0.5, 0.25, -0.5),
+            };
+            let mut pokes = vector::<Pair>("the vector", |p| &mut p.a);
+            pokes.extend(vector::<Pair>("the point", |p| &mut p.b));
+            count += check_call(world, "apply_force", &push, &pokes, &[], &|w, p| {
+                w.apply_force(body, p.a, p.b)
+            });
+            count += check_call(world, "apply_impulse", &push, &pokes, &[], &|w, p| {
+                w.apply_impulse(body, p.a, p.b)
+            });
+            count += check_call(world, "apply_torque", &push, &pokes[..3], &[], &|w, p| {
+                w.apply_torque(body, p.a)
+            });
+
+            // set_gravity_scale, set_damping
+            let numbers = Pair {
+                a: v(0.5, 0.25, 0.0),
+                b: v(0.0, 0.0, 0.0),
+            };
+            let pokes = scalar::<Pair>("the scale", |p, x| p.a.x = x);
+            count += check_call(
+                world,
+                "set_gravity_scale",
+                &numbers,
+                &pokes,
+                &[],
+                &|w, p| w.set_gravity_scale(body, p.a.x),
+            );
+            let mut pokes = scalar::<Pair>("linear damping", |p, x| p.a.x = x);
+            pokes.extend(scalar::<Pair>("angular damping", |p, x| p.a.y = x));
+            let out_of_range = [
+                (
+                    "negative linear damping",
+                    Pair {
+                        a: v(-1.0, 0.25, 0.0),
+                        ..numbers
+                    },
+                ),
+                (
+                    "negative angular damping",
+                    Pair {
+                        a: v(0.5, -1.0, 0.0),
+                        ..numbers
+                    },
+                ),
+            ];
+            count += check_call(
+                world,
+                "set_damping",
+                &numbers,
+                &pokes,
+                &out_of_range,
+                &|w, p| w.set_damping(body, p.a.x, p.a.y),
+            );
+
+            // set_shape_material
+            let material = scenes::material(0.75, 0.5, 0.25);
+            let mut pokes = scalar::<Material>("static_friction", |m, x| m.static_friction = x);
+            pokes.extend(scalar::<Material>("kinetic_friction", |m, x| {
+                m.kinetic_friction = x
+            }));
+            pokes.extend(scalar::<Material>("restitution", |m, x| m.restitution = x));
+            count += check_call(
+                world,
+                "set_shape_material",
+                &material,
+                &pokes,
+                &bad_materials(),
+                &|w, m| w.set_shape_material(shape, m),
+            );
+            // The two ends of the range of restitution are inside it.
+            for end in [0.0, 1.0] {
+                assert_eq!(
+                    world.set_shape_material(shape, &scenes::material(0.75, 0.5, end)),
+                    Ok(()),
+                    "set_shape_material refuses a restitution of {end}"
+                );
+            }
+
+            // register_hull: one coordinate of one point in turn.
+            let corners: Vec<Vec3> = (0..8)
+                .map(|k| {
+                    v(
+                        (k & 1) as f32,
+                        ((k >> 1) & 1) as f32,
+                        ((k >> 2) & 1) as f32 * 0.5,
+                    )
+                })
+                .collect();
+            for (label, bad) in NON_FINITE {
+                for axis in 0..3 {
+                    let mut points = corners.clone();
+                    match axis {
+                        0 => points[5].x = bad,
+                        1 => points[5].y = bad,
+                        _ => points[5].z = bad,
+                    }
+                    refused(
+                        world,
+                        &format!("register_hull with coordinate {axis} of a point = {label}"),
+                        &|w| w.register_hull(77, &points).map(|_| ()),
+                    );
+                    count += 1;
+                }
+            }
+            // register_hull: point sets with no hull, and one corner too many.
+            for (label, points) in bad_hulls(&corners) {
+                refused(world, &format!("register_hull with {label}"), &|w| {
+                    w.register_hull(77, &points).map(|_| ())
+                });
+                count += 1;
+            }
+            world
+                .register_hull(77, &corners)
+                .expect("register_hull with valid points");
+            // 64 corners are the most a hull can have, and they are taken.
+            world
+                .register_hull(78, &bowl_points()[..64])
+                .expect("register_hull with 64 points, each a corner of their hull");
+
+            // World::new: there is no world whose state could change.
+            let config = scenes::config(
+                scenes::tick_nanos(rate),
+                None,
+                [0.0, -9.81, 0.0],
+                scene.caps,
+            );
+            let mut bad_configs: Vec<(String, WorldConfig)> = Vec::new();
+            // More bodies or shapes than the formats have room for (ARCHITECTURE.md 8:
+            // 2^24 of each; "InvalidArgument; nothing changes and nothing is allocated").
+            // 2^24 itself is not tried: such a world would take gigabytes.
+            for over in [(1u32 << 24) + 1, u32::MAX] {
+                bad_configs.push((
+                    format!("room for {over} bodies"),
+                    WorldConfig {
+                        capacities: Capacities {
+                            bodies: over,
+                            ..scene.caps
+                        },
+                        ..config
+                    },
+                ));
+                bad_configs.push((
+                    format!("room for {over} shapes"),
+                    WorldConfig {
+                        capacities: Capacities {
+                            shapes: over,
+                            ..scene.caps
+                        },
+                        ..config
+                    },
+                ));
+            }
+            for (label, bad) in NON_FINITE {
+                for (axis, gravity) in [v(bad, -9.81, 0.0), v(0.0, bad, 0.0), v(0.0, -9.81, bad)]
+                    .into_iter()
+                    .enumerate()
+                {
+                    bad_configs.push((
+                        format!("gravity component {axis} = {label}"),
+                        WorldConfig { gravity, ..config },
+                    ));
+                }
+            }
+            bad_configs.push((
+                "a tick of 0 ns".into(),
+                WorldConfig {
+                    tick_nanos: 0,
+                    ..config
+                },
+            ));
+            bad_configs.push((
+                "0 substeps".into(),
+                WorldConfig {
+                    substeps: 0,
+                    ..config
+                },
+            ));
+            for (label, bad) in &bad_configs {
+                assert_eq!(
+                    World::new(bad).err(),
+                    Some(PhysError::InvalidArgument),
+                    "World::new with {label}: not refused as an invalid argument"
+                );
+                count += 1;
+            }
+            assert!(
+                World::new(&config).is_ok(),
+                "World::new refuses a valid configuration"
+            );
+
+            // Capacities of zero are valid: a world with no hull assets needs no room for
+            // them, and the same holds for bodies and shapes. [PROPOSED in the plan fix
+            // run, D-034: no document said.] The first create call then says what is
+            // missing, and nothing changes (ARCHITECTURE.md 8, first row).
+            let mut empty = World::new(&WorldConfig {
+                capacities: scenes::capacities(0, 0, 0),
+                ..config
+            })
+            .expect("World::new refuses capacities of zero");
+            let hash = scenes::hash_of(&empty);
+            assert_eq!(
+                empty.create_body(&good_body()).err(),
+                Some(PhysError::CapacityExceeded {
+                    kind: CapacityKind::Bodies,
+                    needed: 1
+                }),
+                "create_body in a world with room for no body"
+            );
+            assert_eq!(
+                empty.register_hull(77, &corners).err(),
+                Some(PhysError::CapacityExceeded {
+                    kind: CapacityKind::Assets,
+                    needed: 1
+                }),
+                "register_hull in a world with room for no asset"
+            );
+            assert_eq!(
+                scenes::hash_of(&empty),
+                hash,
+                "a create call that found no room changed the state"
+            );
+            let mut one = World::new(&WorldConfig {
+                capacities: scenes::capacities(1, 0, 0),
+                ..config
+            })
+            .expect("World::new refuses room for one body and no shape");
+            let lone = one
+                .create_body(&good_body())
+                .expect("create_body in a world with room for one body");
+            let hash = scenes::hash_of(&one);
+            assert_eq!(
+                one.create_shape(lone, &good_shape()).err(),
+                Some(PhysError::CapacityExceeded {
+                    kind: CapacityKind::Shapes,
+                    needed: 1
+                }),
+                "create_shape in a world with room for no shape"
+            );
+            assert!(
+                matches!(
+                    one.create_body(&good_body()),
+                    Err(PhysError::CapacityExceeded {
+                        kind: CapacityKind::Bodies,
+                        ..
+                    })
+                ),
+                "a second body in a world with room for one"
+            );
+            assert_eq!(
+                scenes::hash_of(&one),
+                hash,
+                "a create call that found no room changed the state"
+            );
+
+            // The 64 is counted on the corners of the hull, not on the points given (the
+            // user's decision of 2026-12-10, D-035: "count corners. A game developer passes
+            // a mesh's vertices, so counting input points would refuse most real meshes").
+            // 133 points whose hull has 8 corners and 128 points whose hull has 64 corners
+            // are taken. The scene's own world has room for no more assets, so they go
+            // into a new one.
+            let mut dense = World::new(&WorldConfig {
+                capacities: scenes::capacities(1, 1, 2),
+                ..config
+            })
+            .expect("World::new refuses room for one body, one shape and two assets");
+            dense
+                .register_hull(77, &dense_box_points(&corners))
+                .expect("register_hull with 133 points whose hull has 8 corners");
+            dense
+                .register_hull(78, &bowl_with_inner_points())
+                .expect("register_hull with 128 points whose hull has 64 corners");
+            // And the asset is the hull of all of the points. `corners` are the corners of
+            // the box from the origin to (1, 1, 0.5): its half sides are (0.5, 0.5, 0.25),
+            // and so is its centre.
+            let half = [0.5, 0.5, 0.25];
+            let mut hull_shape = good_shape();
+            hull_shape.kind = ShapeKind::Hull { asset: 77 };
+            hull_shape.local_position = v(0.0, 0.0, 0.0);
+            hull_shape.local_rotation = Quat::IDENTITY;
+            let boxed = dense
+                .create_body(&good_body())
+                .expect("create_body with valid arguments");
+            dense
+                .create_shape(boxed, &hull_shape)
+                .expect("create_shape with the hull of 133 points");
+            let want = mass::principal(&mass::Props {
+                center: half,
+                ..mass::box_props(half, f64::from(hull_shape.density))
+            });
+            if let Err(why) = mass::compare(
+                &scenes::reported(&dense, boxed),
+                &want,
+                DENSE_HULL_REL,
+                norm(half),
+                None,
+            ) {
+                panic!(
+                    "the hull of 133 points, 8 of them the corners of a box, is not that box: {why}; seed {seed:#x}"
+                );
+            }
+
+            println!(
+                "AT-03-12: seed {seed:#x}, {rate} Hz: {count} bad calls refused, state and hash unchanged"
+            );
+        }
+    }
+}
+
+/// The tick rates and substep counts of `at_03_12_non_finite_state_poisons_the_world`:
+/// the four rates of AT-03-01 (the rates a Phase 3 test steps at), each with the engine's
+/// default substep count and with 1, 2, 4 and 8. The image of the test must poison the
+/// world in its first step at every one of them (the user's decision of 2026-12-10,
+/// `docs/DECISIONS.md` D-036, finding M3 of the second test review).
+const POISON_RATES_HZ: [u32; 4] = [30, 60, 120, 240];
+const POISON_SUBSTEPS: [Option<u32>; 5] = [None, Some(1), Some(2), Some(4), Some(8)];
+/// D-016's working range: a body this near the origin is inside every world bound a later
+/// phase may enforce (`docs/STATUS.md`, Phase 4).
+const WORKING_RANGE_M: f64 = 4.0e3;
+/// The image of the test: the body's centre of mass at the origin, its velocity
+/// `(0, -f32::MAX, 0)` and its gravity scale `f32::MAX`. Every number is finite, so the
+/// loader takes it (`NETCODE.md` 6).
+const POISON_VELOCITY_Y: f32 = -f32::MAX;
+const POISON_GRAVITY_SCALE: f32 = f32::MAX;
+
+/// What the first kick of `MATH.md` 3.1, `v' = v + h (g s)`, makes of a velocity, written
+/// in every order of `f32` operations an engine may use, and once in `f64` rounded at the
+/// end (`docs/DECISIONS.md` D-033). No engine is involved.
+fn first_kick(v: f32, h: f32, g: f32, s: f32) -> [f32; 4] {
+    [
+        v + h * (g * s),
+        v + (h * g) * s,
+        v + (h * s) * g,
+        (f64::from(v) + f64::from(h) * (f64::from(g) * f64::from(s))) as f32,
+    ]
+}
+
+/// The model of the test's image, run before the engine is called: at every rate and
+/// substep count the first kick leaves no finite velocity, in every order of operations,
+/// while the body has not moved yet. The exact sum lies past the largest `f32` by far
+/// more than half a gap, so no rounding brings it back.
+///
+/// The control is the image this test used before (a huge velocity and nothing else),
+/// with the body at the origin: its velocity and its position stay finite in the first
+/// tick, which is why a velocity alone is not enough inside the working range.
+fn check_poison_model(rate: u32, substeps: u32) {
+    let h = scenes::expected_h(scenes::tick_nanos(rate), substeps);
+    let g = scenes::STATE_GRAVITY[1] as f32;
+    assert!(
+        scenes::STATE_GRAVITY[0] == 0.0 && scenes::STATE_GRAVITY[2] == 0.0 && g < 0.0,
+        "the model takes the gravity of the state world to point down the Y axis"
+    );
+    for (order, v) in first_kick(POISON_VELOCITY_Y, h, g, POISON_GRAVITY_SCALE)
+        .into_iter()
+        .enumerate()
+    {
+        assert!(
+            !v.is_finite(),
+            "model: at {rate} Hz with {substeps} substeps the first kick leaves the finite velocity {v:e} \
+             (order of operations {order})"
+        );
+    }
+    let exact = f64::from(POISON_VELOCITY_Y)
+        + f64::from(h) * f64::from(g) * f64::from(POISON_GRAVITY_SCALE);
+    // The largest f32 is 2^128 - 2^104; a sum at or past 2^128 - 2^103 rounds to infinity.
+    let rounds_to_infinity = (2.0f64).powi(128) - (2.0f64).powi(103);
+    assert!(
+        -exact >= rounds_to_infinity * (1.0 + 1.0e-3),
+        "model: at {rate} Hz with {substeps} substeps the exact first kick is {exact:e}, not past the largest f32 by a clear margin"
+    );
+    // The control: the same body with a gravity scale of 1.
+    for v in first_kick(POISON_VELOCITY_Y, h, g, 1.0) {
+        let mut y = 0.0f32;
+        for _ in 0..substeps {
+            y += h * v;
+        }
+        assert!(
+            v.is_finite() && y.is_finite(),
+            "N-oracle: at {rate} Hz with {substeps} substeps a huge velocity alone poisons a body at the origin \
+             in one tick (velocity {v:e}, position {y:e}); the control no longer shows why the gravity scale is needed"
+        );
+    }
+}
+
+// Catches: a loader that takes NaN or infinity; a step that carries on with a non-finite
+// state; a poisoned world that still steps, takes commands or gives a hash (a NaN in the
+// hash); a restore that does not bring the world back.
+//
+// The image that poisons the world keeps the body at the origin (second test review,
+// finding M3; the user's decision of 2026-12-10, D-036). The first image of this test put
+// the body at the largest `f32`, which a world bound refuses: the test would have had to
+// be unlocked in the phase that adds the bound. This one holds with a bound: the velocity
+// stops being finite in the first kick, before the body has moved.
+#[test]
+fn at_03_12_non_finite_state_poisons_the_world() {
+    const TAG: u64 = 0x0312_0BAD_F10A_7000;
+    // The models first, for every rate and every substep count named here; then the
+    // engine's default count, which is the first thing asked of the engine.
+    for rate in POISON_RATES_HZ {
+        for substeps in POISON_SUBSTEPS.into_iter().flatten() {
+            check_poison_model(rate, substeps);
+        }
+    }
+    let default_substeps = scenes::default_substeps();
+    for rate in POISON_RATES_HZ {
+        check_poison_model(rate, default_substeps);
+    }
+    for seed in seeds() {
+        for (rate, substeps) in POISON_RATES_HZ
+            .into_iter()
+            .flat_map(|rate| POISON_SUBSTEPS.map(|substeps| (rate, substeps)))
+        {
+            let at_step = format!("{rate} Hz, substeps {substeps:?}, seed {seed:#x}");
+            let mut scene = StateScene::with_substeps(seed, 8, rate, substeps);
+            let desc = BodyDesc {
+                body_type: BodyType::Dynamic,
+                user_tag: TAG,
+                ..BodyDesc::default()
+            };
+            let body = scene.world.create_body(&desc).expect("create_body");
+            scene
+                .world
+                .create_shape(body, &good_shape())
+                .expect("create_shape");
+            for _ in 0..5 {
+                scene.inputs();
+                scenes::plain_step(&mut scene.world);
+            }
+            let sane = scenes::image_of(&scene.world);
+            let fields = image::walk(&sane, phys_world::image_schema())
+                .unwrap_or_else(|why| panic!("the schema does not describe the image: {why}"));
+            let record = fields
+                .iter()
+                .find(|f| {
+                    f.part == "bodies"
+                        && f.name == "user_tag"
+                        && image::read_u64(&sane, f.at) == TAG
+                })
+                .expect("the tagged body is not in the image")
+                .record;
+            let at = |name: &str| {
+                fields
+                    .iter()
+                    .find(|f| f.part == "bodies" && f.record == record && f.name == name)
+                    .unwrap_or_else(|| panic!("no field bodies.{name}"))
+                    .at
+            };
+
+            // The loader refuses what is not finite (NETCODE.md 6, "Every float is finite").
+            for (label, bad) in NON_FINITE {
+                let mut bytes = sane.clone();
+                image::write_f32(&mut bytes, at("linear_velocity"), bad);
+                let loaded = World::read_image(&bytes, &scene.assets, &scene.caps);
+                assert!(
+                    matches!(loaded, Err(PhysError::BadImage { .. })),
+                    "an image with a velocity of {label} was not refused as a bad image; {at_step}"
+                );
+            }
+
+            // A huge and finite state is not the loader's to judge. The body's centre of
+            // mass is at the origin, it moves down at the largest f32, and its gravity
+            // scale is the largest f32: the first kick of the first substep takes the
+            // velocity past the largest f32 (`check_poison_model`).
+            let mut bytes = sane.clone();
+            for (i, y) in [0.0, POISON_VELOCITY_Y, 0.0].into_iter().enumerate() {
+                image::write_f32(&mut bytes, at("position") + 4 * i, 0.0);
+                image::write_f32(&mut bytes, at("linear_velocity") + 4 * i, y);
+            }
+            image::write_f32(&mut bytes, at("gravity_scale"), POISON_GRAVITY_SCALE);
+            let mut world = World::read_image(&bytes, &scene.assets, &scene.caps)
+                .unwrap_or_else(|e| panic!("an image with a huge and finite velocity and gravity scale, the body at the origin, was refused with {e:?}; {at_step}"));
+            let loaded = world
+                .body_state(body)
+                .expect("body_state of the loaded body");
+            let origin = norm(scenes::v3(loaded.position));
+            assert!(
+                origin <= WORKING_RANGE_M,
+                "the loaded body's origin is {origin} m from the world's; the image puts its centre of mass at \
+                 the origin; {at_step}"
+            );
+            assert_eq!(
+                loaded.linear_velocity.y.to_bits(),
+                POISON_VELOCITY_Y.to_bits(),
+                "the loaded body does not have the velocity of the image; {at_step}"
+            );
+            let loaded_hash = scenes::hash_of(&world);
+            let mut snapshot = RollbackSnapshot::new();
+            world
+                .save_rollback(&mut snapshot)
+                .expect("save_rollback of a healthy world");
+
+            assert_eq!(
+                world.step().err(),
+                Some(PhysError::NonFinite),
+                "the first step of a body at the origin with a velocity of -f32::MAX and a gravity scale of \
+                 f32::MAX; {at_step}"
+            );
+            assert_eq!(
+                world.step().err(),
+                Some(PhysError::WorldPoisoned),
+                "a poisoned world stepped again"
+            );
+            assert_eq!(
+                world.state_hash(),
+                Err(PhysError::WorldPoisoned),
+                "a poisoned world gave a hash"
+            );
+            assert_eq!(
+                world.set_gravity_scale(body, 1.0),
+                Err(PhysError::WorldPoisoned),
+                "a poisoned world took a setter"
+            );
+            assert_eq!(
+                world.create_body(&BodyDesc::default()).err(),
+                Some(PhysError::WorldPoisoned),
+                "a poisoned world took a create call"
+            );
+
+            world
+                .restore_rollback(&snapshot)
+                .expect("a poisoned world refuses the restore");
+            assert_eq!(
+                world.state_hash(),
+                Ok(loaded_hash),
+                "after the restore the hash is not the saved one"
+            );
+            // Restored means usable: the same state steps into the same wall, and the
+            // error is NonFinite again, not WorldPoisoned.
+            assert_eq!(
+                world.step().err(),
+                Some(PhysError::NonFinite),
+                "after the restore the world is still poisoned"
+            );
+        }
+    }
+}
diff --git a/acceptance/tests/support/p03.rs b/acceptance/tests/support/p03.rs
new file mode 100644
index 0000000..4369d77
--- /dev/null
+++ b/acceptance/tests/support/p03.rs
@@ -0,0 +1,50 @@
+//! Helpers and oracles of the Phase 3 acceptance tests (`docs/spec/ACCEPTANCE.md`
+//! section 1). A test file includes this file once:
+//!
+//! ```text
+//! #[path = "support/p03.rs"]
+//! mod p03;
+//! ```
+//!
+//! **Oracles** (`num`, `trig`, `mass`, `rigid`, `push`, `host`) are written from the
+//! mathematics and import nothing from the engine. **Helpers** (`image`, `scenes`) build worlds through
+//! the engine's public API and read the bytes it wrote; they compute no expected value.
+//! `det_inputs` makes the input sets of the math functions and `layout` holds the byte
+//! layout of `docs/spec/SNAPSHOT.md` as the test's own table; neither computes a physical
+//! value.
+//!
+//! Each test binary uses only part of this folder, so unused items are allowed here.
+
+#[allow(dead_code)]
+#[path = "p03_det_inputs.rs"]
+pub mod det_inputs;
+#[allow(dead_code)]
+#[path = "p03_host.rs"]
+pub mod host;
+#[allow(dead_code)]
+#[path = "p03_image.rs"]
+pub mod image;
+#[allow(dead_code)]
+#[path = "p03_layout.rs"]
+pub mod layout;
+#[allow(dead_code)]
+#[path = "p03_mass.rs"]
+pub mod mass;
+#[allow(dead_code)]
+#[path = "p03_num.rs"]
+pub mod num;
+#[allow(dead_code)]
+#[path = "p03_push.rs"]
+pub mod push;
+#[allow(dead_code)]
+#[path = "p03_rigid.rs"]
+pub mod rigid;
+#[allow(dead_code)]
+#[path = "p03_rng.rs"]
+pub mod rng;
+#[allow(dead_code)]
+#[path = "p03_scenes.rs"]
+pub mod scenes;
+#[allow(dead_code)]
+#[path = "p03_trig.rs"]
+pub mod trig;
diff --git a/acceptance/tests/support/p03_det_inputs.rs b/acceptance/tests/support/p03_det_inputs.rs
new file mode 100644
index 0000000..d4038ee
--- /dev/null
+++ b/acceptance/tests/support/p03_det_inputs.rs
@@ -0,0 +1,750 @@
+//! The seeded input sets of AT-03-03, one for each function of the engine's deterministic
+//! math module. Two tests use them: AT-03-03 (`p03_math.rs`) measures accuracy on them, and
+//! AT-03-09 (`p03_determinism.rs`) hashes the engine's output bits over them, so that the
+//! CI job compares the module between platforms (`docs/DECISIONS.md` D-034; review finding
+//! M2 of `docs/phases/phase-03/P03-test-REVIEW.md`).
+//!
+//! **Every input made here has the same bits on every platform.** That is what makes the
+//! output hashes comparable. So this file uses only the generator's integers, `+ - * /` on
+//! `f64` (correctly rounded on every target, `docs/spec/DETERMINISM.md` 3), casts and
+//! literal constants. It must never use `Rng::log_range` or any library function (`ln`,
+//! `exp`, `sin`, `powf`): their last bits differ between platforms.
+//!
+//! It uses nothing from the engine. For the finite inputs it is a helper and computes no
+//! expected value (the oracle of AT-03-03 is `p03_trig.rs`). For the edge inputs (kinds 2
+//! and 3 below) it is the oracle: `prescribed` is the rule of D-037, written out.
+//!
+//! **The domain of a function, and what it returns** (`ACCEPTANCE.md` AT-03-03; review
+//! finding m2; the user's decisions of 2026-12-10, `docs/DECISIONS.md` D-036 and D-037).
+//! There are three kinds of input:
+//! 1. **A finite input at which the function has a real value.** AT-03-03 measures its
+//!    2 ulp on these, and on nothing else.
+//!    - `sin, cos, sin_cos, tan, atan, exp`: every finite `f32`. `atan2`: every pair of
+//!      finite `f32`, both zeros in every combination included.
+//!    - `asin, acos`: `|x| <= 1`. `ln`: `x > 0`. `sqrt`: `x >= 0` (`-0.0` included).
+//!    - `min, max, clamp`: every finite `f32`; `clamp` with `lo <= hi`.
+//! 2. **An infinity, and a zero for `ln`, where IEEE 754 or the mathematical limit gives an
+//!    exact result.** These are inside the domain (D-037: "Infinity: NOT outside the
+//!    domain. Where IEEE 754 or the mathematical limit gives an exact result, det:: returns
+//!    it"). The result is prescribed bit for bit; `limit_value` has the list.
+//! 3. **Outside the domain: a NaN in any argument, and an input with no defined result**
+//!    (`sin`, `cos` and `tan` of an infinity; `asin(2)`; `ln(-1)`; `sqrt(-1)`; `clamp` with
+//!    `lo > hi`). There **every function returns the one NaN with the bits
+//!    `OUTSIDE_NAN_BITS`** (D-036: "every det:: function outside its domain returns one
+//!    fixed NaN bit pattern; the test checks the bits"; D-037: "Only a NaN input, or an
+//!    input with no defined result ..., returns the fixed NaN 0x7FC00000").
+//!
+//! `edge` below makes inputs of the kinds 2 and 3, `check_edge` compares all 32 bits of
+//! every result with the prescribed ones, and the "-edge" hash lines of AT-03-09 hash the
+//! raw bits, so a NaN with another sign or payload, or a zero with the other sign, is
+//! another line.
+
+use super::num::fnv1a;
+use super::rng::Rng;
+use super::trig;
+
+/// AT-03-03: "1e5 seeded inputs per function over its whole domain".
+pub const INPUTS_PER_FUNCTION: usize = 100_000;
+/// Seeded inputs outside the domain, for each function that has an outside.
+pub const OUTSIDE_PER_FUNCTION: usize = 1_000;
+
+pub const TINY: f32 = f32::MIN_POSITIVE; // the smallest normal number
+pub const SUB_MIN: f32 = 1.0e-45; // the smallest subnormal, 2^-149
+pub const SUB_MAX: f32 = 1.175_494_2e-38; // the largest subnormal
+
+/// The bits of the one NaN a function of the module returns outside its domain
+/// (`DETERMINISM.md` 4; D-036): sign 0, exponent all ones, the quiet bit, payload 0. It is
+/// the NaN that WebAssembly calls canonical, and a quiet NaN is what every target passes
+/// through a return unchanged. (The pattern was the plan fix run 3's proposal; the user's
+/// order of D-037 names it: "the fixed NaN 0x7FC00000".)
+pub const OUTSIDE_NAN_BITS: u32 = 0x7FC0_0000;
+
+/// That NaN. `f32::NAN` is not promised to have any particular bits.
+pub fn quiet_nan() -> f32 {
+    f32::from_bits(OUTSIDE_NAN_BITS)
+}
+
+/// NaNs as arguments: the one the module returns, and four with other bits (the sign set,
+/// a payload, a signalling one, every bit set). Whatever NaN goes in, the fixed one comes
+/// out: a function that hands its argument back fails on the last four.
+pub const NAN_INPUT_BITS: [u32; 5] = [
+    OUTSIDE_NAN_BITS,
+    0xFFC0_0000,
+    0x7FC0_0001,
+    0x7F80_0001,
+    0xFFFF_FFFF,
+];
+
+/// `pi/4`, `pi/2`, `3 pi/4` and `pi`, each rounded to the nearest `f32`: what `atan` and
+/// `atan2` return at an infinity (D-037: "correctly rounded"). AT-03-09 proves each of the
+/// four from the `f64` constant before it uses them (`check_edge_table` in
+/// `p03_determinism.rs`).
+pub const QUARTER_PI_BITS: u32 = 0x3F49_0FDB;
+pub const HALF_PI_BITS: u32 = 0x3FC9_0FDB;
+pub const THREE_QUARTER_PI_BITS: u32 = 0x4016_CBE4;
+pub const PI_BITS: u32 = 0x4049_0FDB;
+
+/// Whether the arguments are outside the domain of the function (kind 3 at the top of this
+/// file; `DETERMINISM.md` 4; D-037): a NaN in any place, or an input with no defined
+/// result. An infinity is outside only where the function has no result for it. `clamp`
+/// takes `(x, lo, hi)`.
+pub fn outside_domain(name: &str, args: &[f32]) -> bool {
+    if args.iter().any(|x| x.is_nan()) {
+        return true;
+    }
+    match name {
+        // No limit exists: IEEE 754 calls these invalid operations.
+        "sin" | "cos" | "sin_cos" | "tan" => args[0].is_infinite(),
+        "asin" | "acos" => args[0].abs() > 1.0,
+        // `-0.0 < 0.0` is false: `sqrt(-0.0)` is `-0.0` (kind 1) and `ln(-0.0)` is minus
+        // infinity (kind 2). Minus infinity is a negative number and is outside.
+        "ln" | "sqrt" => args[0] < 0.0,
+        "clamp" => args[1] > args[2],
+        // A NaN is all that is outside.
+        "atan" | "atan2" | "exp" | "min" | "max" => false,
+        other => panic!("not a function of the math module: {other}"),
+    }
+}
+
+/// `magnitude` with the sign bit of `sign`.
+fn with_sign_of(magnitude: f32, sign: f32) -> f32 {
+    if sign.is_sign_negative() {
+        -magnitude
+    } else {
+        magnitude
+    }
+}
+
+/// `atan2(y, x)` with an infinity among its arguments and no NaN, as IEEE 754 gives it
+/// (D-037: "atan2 per IEEE"). The list is the one ISO C states for implementations of
+/// IEC 60559, which is IEEE 754 (read on cppreference's page of `atan2` in the plan fix
+/// run 4; the text of IEEE 754 itself was not opened). Each result has the sign of `y`, a
+/// zero's sign included:
+/// - `y` infinite, `x` finite: `±pi/2`; `x` plus infinity: `±pi/4`; `x` minus infinity:
+///   `±3 pi/4`;
+/// - `y` finite, `x` plus infinity: `±0`; `x` minus infinity: `±pi`.
+fn atan2_at_infinity(y: f32, x: f32) -> f32 {
+    let magnitude = if y.is_infinite() {
+        if x == f32::INFINITY {
+            f32::from_bits(QUARTER_PI_BITS)
+        } else if x == f32::NEG_INFINITY {
+            f32::from_bits(THREE_QUARTER_PI_BITS)
+        } else {
+            f32::from_bits(HALF_PI_BITS)
+        }
+    } else if x == f32::INFINITY {
+        0.0
+    } else {
+        f32::from_bits(PI_BITS)
+    };
+    with_sign_of(magnitude, y)
+}
+
+/// The exact result for an input of kind 2 (the top of this file; D-037), and `None` for
+/// every other input:
+/// - `atan(±inf)` is `±pi/2` rounded to `f32`;
+/// - `exp(+inf)` is plus infinity and `exp(-inf)` is `+0`;
+/// - `ln(+inf)` is plus infinity, and `ln(+0)` and `ln(-0)` are minus infinity;
+/// - `sqrt(+inf)` is plus infinity;
+/// - `atan2` with an infinity: `atan2_at_infinity`;
+/// - `min`, `max` and `clamp` with an infinity: the one rule of `DETERMINISM.md` row 9, as
+///   for finite numbers. IEEE 754 orders an infinity like any other number, so the rule's
+///   comparison gives what IEEE 754 gives (D-037: "min/max/clamp with infinity per IEEE").
+pub fn limit_value(name: &str, args: &[f32]) -> Option<f32> {
+    if outside_domain(name, args) {
+        return None;
+    }
+    let infinite = args.iter().any(|x| x.is_infinite());
+    let x = args[0];
+    match name {
+        "atan" if infinite => Some(with_sign_of(f32::from_bits(HALF_PI_BITS), x)),
+        "exp" if infinite => Some(if x > 0.0 { f32::INFINITY } else { 0.0 }),
+        // Minus infinity is outside the domain of `ln` and of `sqrt`, so `x` is plus infinity.
+        "ln" | "sqrt" if infinite => Some(f32::INFINITY),
+        "ln" if x == 0.0 => Some(f32::NEG_INFINITY),
+        "atan2" if infinite => Some(atan2_at_infinity(args[0], args[1])),
+        "min" if infinite => Some(trig::min(args[0], args[1])),
+        "max" if infinite => Some(trig::max(args[0], args[1])),
+        "clamp" if infinite => Some(trig::clamp(args[0], args[1], args[2])),
+        _ => None,
+    }
+}
+
+/// The bits a function must return for an input of kind 2 or 3: the limit value's, or the
+/// fixed NaN's. `None` for an input of kind 1, where AT-03-03's 2 ulp are the rule.
+pub fn prescribed(name: &str, args: &[f32]) -> Option<u32> {
+    if outside_domain(name, args) {
+        Some(OUTSIDE_NAN_BITS)
+    } else {
+        limit_value(name, args).map(f32::to_bits)
+    }
+}
+
+/// Any finite `f32`, every exponent as likely as any other (random bits).
+pub fn any_finite(rng: &mut Rng) -> f32 {
+    loop {
+        let x = f32::from_bits(rng.next_u64() as u32);
+        if x.is_finite() {
+            return x;
+        }
+    }
+}
+
+/// Zero with both signs, subnormals, the smallest normal number.
+pub fn tiny_points() -> Vec<f32> {
+    vec![0.0, -0.0, SUB_MIN, -SUB_MIN, SUB_MAX, -SUB_MAX, TINY, -TINY]
+}
+
+/// Half of the inputs over the whole domain by random bits, half uniform in a range
+/// where the function does its ordinary work, plus the special points.
+fn inputs(
+    rng: &mut Rng,
+    special: &[f32],
+    lo: f64,
+    hi: f64,
+    in_domain: impl Fn(f32) -> bool,
+) -> Vec<f32> {
+    let mut xs: Vec<f32> = special.iter().copied().filter(|x| in_domain(*x)).collect();
+    assert_eq!(
+        xs.len(),
+        special.len(),
+        "a special point is outside the domain"
+    );
+    while xs.len() < special.len() + INPUTS_PER_FUNCTION {
+        let x = if xs.len().is_multiple_of(2) {
+            any_finite(rng)
+        } else {
+            rng.range(lo, hi) as f32
+        };
+        if in_domain(x) {
+            xs.push(x);
+        }
+    }
+    xs
+}
+
+/// The inputs of `sin`, `cos`, `sin_cos` and `tan`.
+pub fn trig(seed: u64) -> Vec<f32> {
+    let mut rng = Rng::new(seed, 0x0303_0001);
+    let half_pi = std::f32::consts::FRAC_PI_2;
+    let mut special = tiny_points();
+    special.extend([f32::MAX, -f32::MAX, 1.0, -1.0]);
+    for k in 1..=64 {
+        // Multiples of pi/2: the product rounded to f32, and its two neighbours.
+        let x = k as f32 * half_pi;
+        special.extend([
+            x,
+            -x,
+            f32::from_bits(x.to_bits() + 1),
+            f32::from_bits(x.to_bits() - 1),
+        ]);
+    }
+    for k in [100.0f64, 1.0e3, 1.0e4, 1.0e5, 1.0e6, 1.0e7] {
+        special.push((k * std::f64::consts::FRAC_PI_2) as f32);
+    }
+    inputs(&mut rng, &special, -30.0, 30.0, |_| true)
+}
+
+/// The inputs of the inverse functions, `exp`, `ln` and `sqrt`.
+pub struct Inverse {
+    /// `asin` and `acos`: `|x| <= 1`.
+    pub unit: Vec<f32>,
+    pub atan: Vec<f32>,
+    pub exp: Vec<f32>,
+    /// `x > 0`.
+    pub ln: Vec<f32>,
+    /// `x >= 0`.
+    pub sqrt: Vec<f32>,
+    /// `atan2`, as `(y, x)`.
+    pub pairs: Vec<(f32, f32)>,
+}
+
+pub fn inverse(seed: u64) -> Inverse {
+    let mut rng = Rng::new(seed, 0x0303_0002);
+    let below_one = f32::from_bits(1.0f32.to_bits() - 1);
+
+    let mut unit_special = tiny_points();
+    unit_special.extend([1.0, -1.0, 0.5, -0.5, below_one, -below_one]);
+    let unit = inputs(&mut rng, &unit_special, -1.0, 1.0, |x| x.abs() <= 1.0);
+
+    let mut atan_special = tiny_points();
+    atan_special.extend([1.0, -1.0, f32::MAX, -f32::MAX]);
+    let atan = inputs(&mut rng, &atan_special, -100.0, 100.0, |_| true);
+
+    // exp: the last argument that does not overflow is ln(f32::MAX) = 88.7228...; the
+    // result is subnormal below -87.3365 and zero below about -103.97.
+    let mut exp_special = tiny_points();
+    exp_special.extend([
+        1.0, -1.0, 88.72283, 88.72284, 88.7229, 89.0, -87.33654, -87.5, -103.0,
+    ]);
+    exp_special.extend([-103.97, -104.0, -150.0, f32::MAX, -f32::MAX]);
+    let exp = inputs(&mut rng, &exp_special, -104.0, 89.0, |_| true);
+
+    let positive_special = [
+        SUB_MIN,
+        SUB_MAX,
+        TINY,
+        1.0,
+        below_one,
+        2.0,
+        4.0,
+        std::f32::consts::E,
+        f32::MAX,
+    ];
+    let ln = inputs(&mut rng, &positive_special, 0.0, 100.0, |x| x > 0.0);
+    let mut sqrt_special = positive_special.to_vec();
+    sqrt_special.extend([0.0, -0.0]);
+    let sqrt = inputs(&mut rng, &sqrt_special, 0.0, 100.0, |x| x >= 0.0);
+
+    // atan2: both zeros in every combination, the axes, the diagonals, the extremes.
+    let mut pairs: Vec<(f32, f32)> = Vec::new();
+    let marks = [
+        0.0f32,
+        -0.0,
+        1.0,
+        -1.0,
+        SUB_MIN,
+        -SUB_MIN,
+        TINY,
+        -TINY,
+        f32::MAX,
+        -f32::MAX,
+    ];
+    for y in marks {
+        for x in marks {
+            pairs.push((y, x));
+        }
+    }
+    while pairs.len() < marks.len() * marks.len() + INPUTS_PER_FUNCTION {
+        pairs.push(if pairs.len().is_multiple_of(2) {
+            (any_finite(&mut rng), any_finite(&mut rng))
+        } else {
+            (
+                rng.range(-100.0, 100.0) as f32,
+                rng.range(-100.0, 100.0) as f32,
+            )
+        });
+    }
+    Inverse {
+        unit,
+        atan,
+        exp,
+        ln,
+        sqrt,
+        pairs,
+    }
+}
+
+/// The marks of `min`, `max` and `clamp`: the points where the one rule matters.
+const ORDER_MARKS: [f32; 12] = [
+    0.0,
+    -0.0,
+    1.0,
+    -1.0,
+    SUB_MIN,
+    -SUB_MIN,
+    TINY,
+    -TINY,
+    f32::MAX,
+    -f32::MAX,
+    2.5,
+    -2.5,
+];
+
+/// The inputs of `min` and `max` (the first two numbers) and of `clamp` (the third is
+/// clamped between the first two, put in order by the caller).
+pub fn triples(seed: u64) -> Vec<(f32, f32, f32)> {
+    let mut rng = Rng::new(seed, 0x0303_0003);
+    let marks = ORDER_MARKS;
+    let pick = |rng: &mut Rng, k: usize| {
+        if k.is_multiple_of(2) {
+            marks[rng.int(0, marks.len() as i64 - 1) as usize]
+        } else {
+            any_finite(rng)
+        }
+    };
+    let mut triples = Vec::new();
+    for a in marks {
+        for b in marks {
+            triples.push((a, b, a));
+        }
+    }
+    for k in 0..INPUTS_PER_FUNCTION {
+        triples.push((
+            pick(&mut rng, k),
+            pick(&mut rng, k / 2),
+            pick(&mut rng, k / 4),
+        ));
+    }
+    triples
+}
+
+/// The edge inputs: those of the kinds 2 and 3 at the top of this file. AT-03-03 does not
+/// measure them; AT-03-09 requires the prescribed bits for every one of them: an exact
+/// limit value, or the one fixed NaN.
+pub struct Edge {
+    /// For every function of one argument: the NaNs of `NAN_INPUT_BITS` and both infinities.
+    pub non_finite: Vec<f32>,
+    /// `asin` and `acos`: finite `|x| > 1`.
+    pub beyond_unit: Vec<f32>,
+    /// `ln`: both zeros (minus infinity) and negative numbers (the NaN).
+    pub not_positive: Vec<f32>,
+    /// `sqrt`: negative numbers (`-0.0` is an input of kind 1).
+    pub negative: Vec<f32>,
+    /// `atan2`, as `(y, x)`, and `min` and `max`: at least one argument is not finite.
+    pub pairs: Vec<(f32, f32)>,
+    /// `clamp(third, first, second)` as given: at least one number is not finite, or the
+    /// bounds are in the wrong order.
+    pub triples: Vec<(f32, f32, f32)>,
+}
+
+pub fn edge(seed: u64) -> Edge {
+    let mut rng = Rng::new(seed, 0x0303_0007);
+    let mut non_finite: Vec<f32> = NAN_INPUT_BITS.into_iter().map(f32::from_bits).collect();
+    non_finite.extend([f32::INFINITY, f32::NEG_INFINITY]);
+    let above_one = f32::from_bits(1.0f32.to_bits() + 1);
+
+    let mut beyond_unit = vec![above_one, -above_one, 2.0, -2.0, f32::MAX, -f32::MAX];
+    let mut negative = vec![-SUB_MIN, -SUB_MAX, -TINY, -1.0, -2.0, -f32::MAX];
+    while beyond_unit.len() < 6 + OUTSIDE_PER_FUNCTION {
+        let x = any_finite(&mut rng);
+        if x.abs() > 1.0 {
+            beyond_unit.push(x);
+        }
+    }
+    while negative.len() < 6 + OUTSIDE_PER_FUNCTION {
+        let x = any_finite(&mut rng);
+        if x < 0.0 {
+            negative.push(x);
+        }
+    }
+    let mut not_positive = vec![0.0, -0.0];
+    not_positive.extend(&negative);
+
+    // atan2 and the order functions: every mark against every non-finite value, both ways
+    // round, and the non-finite values against each other.
+    let marks = [0.0f32, -0.0, 1.0, -1.0, SUB_MIN, -TINY, f32::MAX, -f32::MAX];
+    let mut pairs = Vec::new();
+    for &bad in &non_finite {
+        for mark in marks {
+            pairs.push((bad, mark));
+            pairs.push((mark, bad));
+        }
+        for &other in &non_finite {
+            pairs.push((bad, other));
+        }
+    }
+    // clamp: each of those pairs as the two bounds, in the order given, so that a bound is
+    // a NaN, an infinity on the right side (no bound), or an infinity on the wrong side.
+    let mut triples = Vec::new();
+    for &(a, b) in &pairs {
+        for x in [
+            0.0f32,
+            -0.0,
+            1.0,
+            quiet_nan(),
+            f32::INFINITY,
+            f32::NEG_INFINITY,
+        ] {
+            triples.push((a, b, x));
+        }
+    }
+    // clamp with finite bounds in the right order and a value that is not finite.
+    for (lo, hi) in [
+        (-1.0f32, 1.0f32),
+        (0.0, 0.0),
+        (-0.0, 0.0),
+        (-f32::MAX, f32::MAX),
+    ] {
+        for &x in &non_finite {
+            triples.push((lo, hi, x));
+        }
+    }
+    // Seeded, for the limit values (D-037): one infinity and one finite number of any size,
+    // the infinity in each place and with each sign.
+    for k in 0..OUTSIDE_PER_FUNCTION {
+        let infinity = if k.is_multiple_of(2) {
+            f32::INFINITY
+        } else {
+            f32::NEG_INFINITY
+        };
+        let x = any_finite(&mut rng);
+        pairs.push(if (k / 2).is_multiple_of(2) {
+            (infinity, x)
+        } else {
+            (x, infinity)
+        });
+    }
+    // Seeded: clamp with its bounds in the right order and an infinity among the three
+    // numbers: no lower bound, no upper bound, neither, or an infinite value.
+    for k in 0..OUTSIDE_PER_FUNCTION {
+        let (a, b) = (any_finite(&mut rng), any_finite(&mut rng));
+        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
+        let x = any_finite(&mut rng);
+        triples.push(match k % 5 {
+            0 => (f32::NEG_INFINITY, hi, x),
+            1 => (lo, f32::INFINITY, x),
+            2 => (f32::NEG_INFINITY, f32::INFINITY, x),
+            3 => (lo, hi, f32::INFINITY),
+            _ => (lo, hi, f32::NEG_INFINITY),
+        });
+    }
+    // clamp with its bounds in the wrong order, finite numbers only.
+    for k in 0..OUTSIDE_PER_FUNCTION {
+        let (a, b) = (any_finite(&mut rng), any_finite(&mut rng));
+        if a == b {
+            continue;
+        }
+        let (hi, lo) = if a > b { (a, b) } else { (b, a) };
+        let x = if k.is_multiple_of(2) {
+            any_finite(&mut rng)
+        } else {
+            ORDER_MARKS[rng.int(0, ORDER_MARKS.len() as i64 - 1) as usize]
+        };
+        triples.push((hi, lo, x));
+    }
+    Edge {
+        non_finite,
+        beyond_unit,
+        not_positive,
+        negative,
+        pairs,
+        triples,
+    }
+}
+
+// ---------------------------------------------------------------- the hash lines of AT-03-09
+
+/// The fourteen functions of a deterministic math module: the engine's, or a model's.
+#[derive(Clone, Copy)]
+pub struct DetFns {
+    pub sin: fn(f32) -> f32,
+    pub cos: fn(f32) -> f32,
+    pub sin_cos: fn(f32) -> (f32, f32),
+    pub tan: fn(f32) -> f32,
+    pub asin: fn(f32) -> f32,
+    pub acos: fn(f32) -> f32,
+    pub atan: fn(f32) -> f32,
+    pub atan2: fn(f32, f32) -> f32,
+    pub exp: fn(f32) -> f32,
+    pub ln: fn(f32) -> f32,
+    pub sqrt: fn(f32) -> f32,
+    pub min: fn(f32, f32) -> f32,
+    pub max: fn(f32, f32) -> f32,
+    pub clamp: fn(f32, f32, f32) -> f32,
+}
+
+/// Fourteen functions, each on the inputs of AT-03-03 and on the edge inputs.
+pub const DET_LINES_PER_SEED: usize = 28;
+
+/// The fourteen names, in the order of the hash lines.
+pub const DET_NAMES: [&str; 14] = [
+    "sin", "cos", "sin_cos", "tan", "asin", "acos", "atan", "atan2", "exp", "ln", "sqrt", "min",
+    "max", "clamp",
+];
+
+/// The bits of a result as they are hashed: all 32 of them, a NaN's sign and payload
+/// included. Until the plan fix run 3 every NaN was hashed as one value; since the user's
+/// decision of 2026-12-10 (D-036) a function has one NaN to return, and another one is
+/// another result.
+fn result_bits(x: f32) -> [u8; 4] {
+    x.to_bits().to_le_bytes()
+}
+
+type OneFn = fn(f32) -> f32;
+type TwoFn = fn(f32, f32) -> f32;
+
+/// One result of a function for an edge input. `clamp` has `(x, lo, hi)`.
+pub struct EdgeResult {
+    pub name: &'static str,
+    pub args: Vec<f32>,
+    pub got: f32,
+    /// The bits the result must have (`prescribed`).
+    pub want: u32,
+}
+
+/// Every function on every input of `edge(seed)`, function by function in the order of
+/// `DET_NAMES`; `sin_cos` gives two results for each input, the sine first.
+pub fn edge_results(seed: u64, f: &DetFns) -> Vec<EdgeResult> {
+    let out = edge(seed);
+    let with = |more: &[f32]| -> Vec<f32> { out.non_finite.iter().chain(more).copied().collect() };
+    let (beyond_unit, not_positive, negative) = (
+        with(&out.beyond_unit),
+        with(&out.not_positive),
+        with(&out.negative),
+    );
+    let mut all = Vec::new();
+    let mut put = |name: &'static str, args: &[f32], got: f32| {
+        let Some(want) = prescribed(name, args) else {
+            panic!("an input of the edge set is a finite input of the domain of {name}: {args:?}");
+        };
+        all.push(EdgeResult {
+            name,
+            args: args.to_vec(),
+            got,
+            want,
+        });
+    };
+    let ones: [(&'static str, &[f32], OneFn); 9] = [
+        ("sin", &out.non_finite, f.sin),
+        ("cos", &out.non_finite, f.cos),
+        ("tan", &out.non_finite, f.tan),
+        ("asin", &beyond_unit, f.asin),
+        ("acos", &beyond_unit, f.acos),
+        ("atan", &out.non_finite, f.atan),
+        ("exp", &out.non_finite, f.exp),
+        ("ln", &not_positive, f.ln),
+        ("sqrt", &negative, f.sqrt),
+    ];
+    let twos: [(&'static str, TwoFn); 3] = [("atan2", f.atan2), ("min", f.min), ("max", f.max)];
+    for name in DET_NAMES {
+        if let Some((_, xs, g)) = ones.iter().find(|(n, _, _)| *n == name) {
+            for &x in xs.iter() {
+                put(name, &[x], g(x));
+            }
+        } else if let Some((_, g)) = twos.iter().find(|(n, _)| *n == name) {
+            for &(a, b) in &out.pairs {
+                put(name, &[a, b], g(a, b));
+            }
+        } else if name == "sin_cos" {
+            for &x in &out.non_finite {
+                let (s, c) = (f.sin_cos)(x);
+                put(name, &[x], s);
+                put(name, &[x], c);
+            }
+        } else {
+            for &(lo, hi, x) in &out.triples {
+                put(name, &[x, lo, hi], (f.clamp)(x, lo, hi));
+            }
+        }
+    }
+    all
+}
+
+/// How many results `check_edge` compared, by what was prescribed for them.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub struct EdgeCount {
+    /// Results outside a domain: the fixed NaN.
+    pub nan: usize,
+    /// Results at an infinity, or of `ln` at a zero: an exact limit value.
+    pub exact: usize,
+}
+
+/// The rules of D-036 and D-037 on the inputs of `edge(seed)`: every result has the bits
+/// that `prescribed` gives, all 32 of them. Returns how many results were compared, or
+/// the first that has other bits. The message begins with the function's name and its
+/// arguments, as in `atan2[inf, 1.0]`.
+pub fn check_edge(seed: u64, f: &DetFns) -> Result<EdgeCount, String> {
+    let results = edge_results(seed, f);
+    let mut count = EdgeCount { nan: 0, exact: 0 };
+    for r in &results {
+        if r.got.to_bits() != r.want {
+            let bits: Vec<String> = r
+                .args
+                .iter()
+                .map(|x| format!("{:#010x}", x.to_bits()))
+                .collect();
+            let rule = if r.want == OUTSIDE_NAN_BITS {
+                format!(
+                    "outside its domain a function returns the NaN with the bits {OUTSIDE_NAN_BITS:#010x}"
+                )
+            } else {
+                format!(
+                    "here IEEE 754 or the limit gives an exact result, {:?} with the bits {:#010x}, and the \
+                     function returns it",
+                    f32::from_bits(r.want),
+                    r.want
+                )
+            };
+            return Err(format!(
+                "{}{:?} (argument bits {}) returned {:?} with the bits {:#010x}; {rule}",
+                r.name,
+                r.args,
+                bits.join(", "),
+                r.got,
+                r.got.to_bits()
+            ));
+        }
+        if r.want == OUTSIDE_NAN_BITS {
+            count.nan += 1;
+        } else {
+            count.exact += 1;
+        }
+    }
+    Ok(count)
+}
+
+/// One line for each function over the inputs of AT-03-03 (the finite inputs of its
+/// domain), and one for each function over the edge inputs. The hash is the FNV-1a of the
+/// result bits, little-endian, in input order. Every line has " hash=" in it: that is the
+/// form the CI job `p03-hashes` reads (`docs/phases/phase-03/P03-ci.patch`).
+///
+/// The bounds of `clamp` inside the domain are put in order by the test's own `min` and
+/// `max`, which are comparisons and nothing else, so the inputs stay the same everywhere.
+pub fn det_lines(seed: u64, f: &DetFns) -> Vec<String> {
+    let one = |xs: &[f32], g: fn(f32) -> f32| -> Vec<u8> {
+        xs.iter().flat_map(|&x| result_bits(g(x))).collect()
+    };
+    let both = |xs: &[f32]| -> Vec<u8> {
+        xs.iter()
+            .flat_map(|&x| {
+                let (s, c) = (f.sin_cos)(x);
+                [result_bits(s), result_bits(c)].concat()
+            })
+            .collect()
+    };
+    let two = |pairs: &[(f32, f32)], g: fn(f32, f32) -> f32| -> Vec<u8> {
+        pairs
+            .iter()
+            .flat_map(|&(a, b)| result_bits(g(a, b)))
+            .collect()
+    };
+    let mut lines = Vec::new();
+    let mut push = |kind: &str, name: &str, inputs: usize, bytes: Vec<u8>| {
+        lines.push(format!(
+            "at-03-03-det{kind} seed={seed:#018x} fn={name} inputs={inputs} hash={:016x}",
+            fnv1a(&bytes)
+        ));
+    };
+
+    // Inside the domain: exactly the inputs AT-03-03 measures.
+    let xs = trig(seed);
+    push("", "sin", xs.len(), one(&xs, f.sin));
+    push("", "cos", xs.len(), one(&xs, f.cos));
+    push("", "sin_cos", xs.len(), both(&xs));
+    push("", "tan", xs.len(), one(&xs, f.tan));
+    let sets = inverse(seed);
+    push("", "asin", sets.unit.len(), one(&sets.unit, f.asin));
+    push("", "acos", sets.unit.len(), one(&sets.unit, f.acos));
+    push("", "atan", sets.atan.len(), one(&sets.atan, f.atan));
+    push("", "atan2", sets.pairs.len(), two(&sets.pairs, f.atan2));
+    push("", "exp", sets.exp.len(), one(&sets.exp, f.exp));
+    push("", "ln", sets.ln.len(), one(&sets.ln, f.ln));
+    push("", "sqrt", sets.sqrt.len(), one(&sets.sqrt, f.sqrt));
+    let ordered = triples(seed);
+    let firsts: Vec<(f32, f32)> = ordered.iter().map(|&(a, b, _)| (a, b)).collect();
+    push("", "min", firsts.len(), two(&firsts, f.min));
+    push("", "max", firsts.len(), two(&firsts, f.max));
+    let clamped: Vec<u8> = ordered
+        .iter()
+        .flat_map(|&(a, b, x)| {
+            result_bits((f.clamp)(x, super::trig::min(a, b), super::trig::max(b, a)))
+        })
+        .collect();
+    push("", "clamp", ordered.len(), clamped);
+
+    // The edge inputs: the raw bits of every result, a NaN's and a zero's sign included.
+    // `check_edge` says what they must be; these lines let the CI job compare them between
+    // platforms.
+    let results = edge_results(seed, f);
+    for name in DET_NAMES {
+        let bytes: Vec<u8> = results
+            .iter()
+            .filter(|r| r.name == name)
+            .flat_map(|r| result_bits(r.got))
+            .collect();
+        let per_input = if name == "sin_cos" { 8 } else { 4 };
+        push("-edge", name, bytes.len() / per_input, bytes);
+    }
+    lines
+}
diff --git a/acceptance/tests/support/p03_host.rs b/acceptance/tests/support/p03_host.rs
new file mode 100644
index 0000000..34fd55a
--- /dev/null
+++ b/acceptance/tests/support/p03_host.rs
@@ -0,0 +1,225 @@
+//! The host loops of `docs/spec/ACCEPTANCE.md` KT-3 part A, the test's own accumulator,
+//! and a model of bodies in free flight for AT-03-07's negative check. Nothing here comes
+//! from the engine.
+
+use super::num::fnv1a;
+use super::rng::Rng;
+
+/// KT-3 part A: "tick = 16,666,667 ns".
+pub const TICK_NANOS: u64 = 16_666_667;
+/// KT-3 part A: "at most 4 per frame".
+pub const MAX_TICKS_PER_FRAME: u32 = 4;
+/// AT-03-07 and KT-3 part A: "run to tick 600".
+pub const LAST_TICK: u64 = 600;
+
+/// The four host loops of KT-3 part A. The fifth run "just steps 600 times".
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum HostLoop {
+    /// Frames of 1/30 s.
+    Hz30,
+    /// Frames of 1/60 s.
+    Hz60,
+    /// Frames of 1/144 s.
+    Hz144,
+    /// "frame length in ms = 2 + (x mod 49), x from x' = (1103515245 x + 12345) mod 2^31,
+    /// start 12345, plus one 250 ms frame at frame 100".
+    Irregular,
+}
+
+pub const HOST_LOOPS: [HostLoop; 4] = [
+    HostLoop::Hz30,
+    HostLoop::Hz60,
+    HostLoop::Hz144,
+    HostLoop::Irregular,
+];
+
+/// Frame lengths in whole nanoseconds, one after another, without end.
+pub struct Frames {
+    kind: HostLoop,
+    index: u64,
+    x: u64,
+}
+
+pub fn frames(kind: HostLoop) -> Frames {
+    Frames {
+        kind,
+        index: 0,
+        x: 12345,
+    }
+}
+
+impl Iterator for Frames {
+    type Item = u64;
+
+    fn next(&mut self) -> Option<u64> {
+        let index = self.index;
+        self.index += 1;
+        Some(match self.kind {
+            HostLoop::Hz30 => 33_333_333,
+            HostLoop::Hz60 => 16_666_667,
+            HostLoop::Hz144 => 6_944_444,
+            // The long frame is extra: it takes no number from the sequence.
+            HostLoop::Irregular if index == 100 => 250_000_000,
+            HostLoop::Irregular => {
+                self.x = (1_103_515_245 * self.x + 12_345) % (1 << 31);
+                (2 + self.x % 49) * 1_000_000
+            }
+        })
+    }
+}
+
+/// The rule of KT-3 part A, written here from its text: "adds frame time in whole
+/// nanoseconds, runs whole ticks, at most 4 per frame, and drops the rest of a backlog".
+#[derive(Clone, Copy, Debug, Default)]
+pub struct OwnAccumulator {
+    nanos: u64,
+}
+
+impl OwnAccumulator {
+    /// Returns the ticks to run now and the whole ticks dropped.
+    pub fn advance(&mut self, frame_nanos: u64) -> (u32, u64) {
+        self.nanos += frame_nanos;
+        let owed = self.nanos / TICK_NANOS;
+        self.nanos -= owed * TICK_NANOS;
+        let run = owed.min(u64::from(MAX_TICKS_PER_FRAME));
+        (run as u32, owed - run)
+    }
+}
+
+/// The pass rule of AT-03-07: every hash of a run is the hash the plain run has at the
+/// same tick number, and the run reaches the last tick. `plain[k]` is the hash at tick
+/// `k`; `run` holds `(tick number, hash)` in the order the ticks were stepped.
+pub fn loops_agree(plain: &[u64], run: &[(u64, u64)]) -> Result<(), String> {
+    let mut expected_tick = 1;
+    for &(tick, hash) in run {
+        if tick != expected_tick {
+            return Err(format!("tick {tick} follows tick {}", expected_tick - 1));
+        }
+        expected_tick += 1;
+        if plain.get(tick as usize) != Some(&hash) {
+            return Err(format!(
+                "the hash at tick {tick} differs from the plain run's"
+            ));
+        }
+    }
+    if expected_tick as usize != plain.len() {
+        return Err(format!(
+            "the run ends at tick {}, the plain run at {}",
+            expected_tick - 1,
+            plain.len() - 1
+        ));
+    }
+    Ok(())
+}
+
+/// Points in free flight under gravity with a scripted force that depends on the step
+/// number alone, in `f32`. A model for the negative check, not a copy of any engine.
+pub struct FlightModel {
+    seed: u64,
+    steps: u64,
+    position: Vec<[f32; 3]>,
+    velocity: Vec<[f32; 3]>,
+}
+
+impl FlightModel {
+    pub fn new(seed: u64, bodies: usize) -> FlightModel {
+        let mut rng = Rng::new(seed, 0x0307_0002);
+        let mut triple = |size: f64| {
+            let v = rng.unit_vec();
+            [
+                (v[0] * size) as f32,
+                (v[1] * size) as f32,
+                (v[2] * size) as f32,
+            ]
+        };
+        let position = (0..bodies).map(|_| triple(20.0)).collect();
+        let velocity = (0..bodies).map(|_| triple(5.0)).collect();
+        FlightModel {
+            seed,
+            steps: 0,
+            position,
+            velocity,
+        }
+    }
+
+    /// One step of `dt` seconds: a kick, then a drift (`MATH.md` 3.2).
+    pub fn step(&mut self, dt: f32) {
+        let mut rng = Rng::new(self.seed, 0x0307_2000_0000 + self.steps);
+        let pushed = rng.int(0, self.position.len() as i64 - 1) as usize;
+        let push = rng.unit_vec();
+        for (i, (x, v)) in self.position.iter_mut().zip(&mut self.velocity).enumerate() {
+            for k in 0..3 {
+                let mut a = if k == 1 { -9.81f32 } else { 0.0 };
+                if i == pushed {
+                    a += 50.0 * push[k] as f32;
+                }
+                v[k] += dt * a;
+                x[k] += dt * v[k];
+            }
+        }
+        self.steps += 1;
+    }
+
+    pub fn steps(&self) -> u64 {
+        self.steps
+    }
+
+    pub fn hash(&self) -> u64 {
+        let mut bytes = Vec::with_capacity(8 + 24 * self.position.len());
+        bytes.extend_from_slice(&self.steps.to_le_bytes());
+        for triple in self.position.iter().chain(&self.velocity) {
+            for value in triple {
+                bytes.extend_from_slice(&value.to_bits().to_le_bytes());
+            }
+        }
+        fnv1a(&bytes)
+    }
+}
+
+/// The model stepped `LAST_TICK` times with the fixed tick: hashes at step 0 to 600.
+pub fn model_plain(seed: u64, bodies: usize) -> Vec<u64> {
+    let mut model = FlightModel::new(seed, bodies);
+    let dt = (TICK_NANOS as f64 / 1.0e9) as f32;
+    let mut hashes = vec![model.hash()];
+    for _ in 0..LAST_TICK {
+        model.step(dt);
+        hashes.push(model.hash());
+    }
+    hashes
+}
+
+/// The reference model: a host loop that runs whole fixed ticks through the accumulator.
+pub fn model_fixed(seed: u64, bodies: usize, kind: HostLoop) -> Vec<(u64, u64)> {
+    let mut model = FlightModel::new(seed, bodies);
+    let dt = (TICK_NANOS as f64 / 1.0e9) as f32;
+    let mut accumulator = OwnAccumulator::default();
+    let mut run = Vec::new();
+    for frame in frames(kind) {
+        let (ticks, _) = accumulator.advance(frame);
+        for _ in 0..ticks {
+            if model.steps() < LAST_TICK {
+                model.step(dt);
+                run.push((model.steps(), model.hash()));
+            }
+        }
+        if model.steps() >= LAST_TICK {
+            break;
+        }
+    }
+    run
+}
+
+/// The wrong model of AT-03-07's negative check: one step per frame, with the frame's
+/// length as `dt`.
+pub fn model_variable(seed: u64, bodies: usize, kind: HostLoop) -> Vec<(u64, u64)> {
+    let mut model = FlightModel::new(seed, bodies);
+    let mut run = Vec::new();
+    for frame in frames(kind) {
+        model.step((frame as f64 / 1.0e9) as f32);
+        run.push((model.steps(), model.hash()));
+        if model.steps() >= LAST_TICK {
+            break;
+        }
+    }
+    run
+}
diff --git a/acceptance/tests/support/p03_image.rs b/acceptance/tests/support/p03_image.rs
new file mode 100644
index 0000000..87b210c
--- /dev/null
+++ b/acceptance/tests/support/p03_image.rs
@@ -0,0 +1,398 @@
+//! A reader of the portable image, written from `docs/spec/SNAPSHOT.md` and not from the
+//! engine: the frame (section 2 of that document), a walk over the records with the
+//! engine's schema (section 3), and the one-field changes of AT-03-08 and AT-03-12.
+//!
+//! This is a helper, not an oracle: it computes no physical value. The hash it gives is
+//! the FNV-1a of `p03_num.rs` over bytes the engine wrote.
+
+use super::num::fnv1a;
+use phys_world::{FieldKind, SectionSchema};
+
+pub const HEADER_LEN: usize = 304;
+pub const MAGIC: [u8; 8] = *b"PHYSIMG\0";
+pub const END_MAGIC: [u8; 8] = *b"PHYSEND\0";
+pub const SECTIONS: usize = 11;
+
+pub fn read_u32(bytes: &[u8], at: usize) -> u32 {
+    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
+}
+
+pub fn read_u64(bytes: &[u8], at: usize) -> u64 {
+    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
+}
+
+pub fn read_f32(bytes: &[u8], at: usize) -> f32 {
+    f32::from_bits(read_u32(bytes, at))
+}
+
+pub fn write_u32(bytes: &mut [u8], at: usize, value: u32) {
+    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
+}
+
+pub fn write_u64(bytes: &mut [u8], at: usize, value: u64) {
+    bytes[at..at + 8].copy_from_slice(&value.to_le_bytes());
+}
+
+pub fn write_f32(bytes: &mut [u8], at: usize, value: f32) {
+    write_u32(bytes, at, value.to_bits());
+}
+
+/// Offset and length of sections 1 to 11 (index 0 is section 1).
+#[derive(Clone, Copy, Debug)]
+pub struct Frame {
+    pub sections: [(usize, usize); SECTIONS],
+}
+
+/// Checks the frame of `SNAPSHOT.md` section 2 and returns where the sections are.
+pub fn parse_frame(bytes: &[u8]) -> Result<Frame, String> {
+    if bytes.len() < HEADER_LEN + 16 {
+        return Err(format!(
+            "{} bytes is shorter than a header and an end marker",
+            bytes.len()
+        ));
+    }
+    if bytes[0..8] != MAGIC {
+        return Err("the magic is wrong".into());
+    }
+    if read_u32(bytes, 8) != 1 {
+        return Err(format!(
+            "image format version {}, expected 1",
+            read_u32(bytes, 8)
+        ));
+    }
+    if read_u32(bytes, 20) != 0 || read_u32(bytes, 36) != 0 {
+        return Err("flags or reserved word not zero".into());
+    }
+    if read_u64(bytes, 24) != bytes.len() as u64 {
+        return Err(format!(
+            "total length says {}, the image has {} bytes",
+            read_u64(bytes, 24),
+            bytes.len()
+        ));
+    }
+    if read_u32(bytes, 32) != SECTIONS as u32 {
+        return Err(format!(
+            "{} sections, expected {SECTIONS}",
+            read_u32(bytes, 32)
+        ));
+    }
+    let mut sections = [(0usize, 0usize); SECTIONS];
+    let mut next = 0u64;
+    for (i, slot) in sections.iter_mut().enumerate() {
+        let entry = 40 + 24 * i;
+        let (number, reserved) = (read_u32(bytes, entry), read_u32(bytes, entry + 4));
+        let (offset, length) = (read_u64(bytes, entry + 8), read_u64(bytes, entry + 16));
+        if number != i as u32 + 1 || reserved != 0 {
+            return Err(format!("section table entry {i} names section {number}"));
+        }
+        if offset != next || offset + length > bytes.len() as u64 {
+            return Err(format!(
+                "section {number} at {offset} with length {length} does not follow the one before"
+            ));
+        }
+        next = offset + length;
+        *slot = (offset as usize, length as usize);
+    }
+    if sections[0] != (0, HEADER_LEN) {
+        return Err(format!("the header section is {:?}", sections[0]));
+    }
+    let (end, end_len) = sections[SECTIONS - 1];
+    if end_len != 16 || end + 16 != bytes.len() || bytes[end..end + 8] != END_MAGIC {
+        return Err("the end marker is wrong".into());
+    }
+    if read_u64(bytes, end + 8) != bytes.len() as u64 {
+        return Err("the end marker's length is wrong".into());
+    }
+    Ok(Frame { sections })
+}
+
+/// The bytes the state hash runs over: sections 2 to 10.
+pub fn state_bytes<'a>(bytes: &'a [u8], frame: &Frame) -> &'a [u8] {
+    let start = frame.sections[1].0;
+    let (last, last_len) = frame.sections[9];
+    &bytes[start..last + last_len]
+}
+
+/// FNV-1a over sections 2 to 10: what `state_hash()` must be (`DETERMINISM.md` 5).
+pub fn independent_hash(bytes: &[u8]) -> Result<u64, String> {
+    let frame = parse_frame(bytes)?;
+    Ok(fnv1a(state_bytes(bytes, &frame)))
+}
+
+pub fn kind_len(kind: FieldKind) -> usize {
+    match kind {
+        FieldKind::U32 | FieldKind::F32 => 4,
+        FieldKind::U64 => 8,
+        FieldKind::Vec3 => 12,
+        FieldKind::Quat => 16,
+    }
+}
+
+/// One field of one record of an image.
+#[derive(Clone, Copy, Debug)]
+pub struct FieldAt {
+    pub section: u32,
+    pub part: &'static str,
+    pub record: usize,
+    pub name: &'static str,
+    pub kind: FieldKind,
+    /// Byte offset in the image.
+    pub at: usize,
+}
+
+/// Walks sections 2 to 10 with the schema and lists every field of every record. It is an
+/// error if the schema does not cover the sections exactly: sections 2 to 10 in order; the
+/// parts of a section end where the section ends; the fields of a part start at 0, follow
+/// each other with no gap and end at the record length; a part with no fields has record
+/// length 0 and count 0 (`SNAPSHOT.md` section 3).
+pub fn walk(bytes: &[u8], schema: &[SectionSchema]) -> Result<Vec<FieldAt>, String> {
+    let frame = parse_frame(bytes)?;
+    if schema.len() != 9 {
+        return Err(format!(
+            "the schema has {} sections, expected 9 (sections 2 to 10)",
+            schema.len()
+        ));
+    }
+    let mut out = Vec::new();
+    for (i, section) in schema.iter().enumerate() {
+        if section.id != i as u32 + 2 {
+            return Err(format!(
+                "schema entry {i} is section {}, expected {}",
+                section.id,
+                i + 2
+            ));
+        }
+        let (start, length) = frame.sections[i + 1];
+        let mut at = start;
+        for part in section.parts {
+            let mut fields: Vec<_> = part.fields.to_vec();
+            fields.sort_by_key(|f| f.offset);
+            let mut covered = 0usize;
+            for f in &fields {
+                if f.offset as usize != covered {
+                    return Err(format!(
+                        "{}.{}: field {} at {} leaves a gap or overlaps",
+                        section.name, part.name, f.name, f.offset
+                    ));
+                }
+                covered += kind_len(f.kind);
+            }
+            if covered != part.record_len as usize {
+                return Err(format!(
+                    "{}.{}: fields cover {covered} bytes of a {} byte record",
+                    section.name, part.name, part.record_len
+                ));
+            }
+            let count = if part.counted {
+                if at + 4 > start + length {
+                    return Err(format!(
+                        "{}.{}: no room for the count",
+                        section.name, part.name
+                    ));
+                }
+                let count = read_u32(bytes, at) as usize;
+                at += 4;
+                count
+            } else {
+                1
+            };
+            if fields.is_empty() && count != 0 {
+                return Err(format!(
+                    "{}.{}: {count} records of a part that has no fields",
+                    section.name, part.name
+                ));
+            }
+            if at + count * part.record_len as usize > start + length {
+                return Err(format!(
+                    "{}.{}: {count} records run past the section",
+                    section.name, part.name
+                ));
+            }
+            for record in 0..count {
+                for f in &fields {
+                    out.push(FieldAt {
+                        section: section.id,
+                        part: part.name,
+                        record,
+                        name: f.name,
+                        kind: f.kind,
+                        at: at + f.offset as usize,
+                    });
+                }
+                at += part.record_len as usize;
+            }
+        }
+        if at != start + length {
+            return Err(format!(
+                "section {} ({}): the schema ends at {at}, the section at {}",
+                section.id,
+                section.name,
+                start + length
+            ));
+        }
+    }
+    Ok(out)
+}
+
+/// The one-bit changes of a body's `flags`, in the order of `mutate`'s `variant`: the bit
+/// and its name (`SNAPSHOT.md` section 4: bits 0 and 1 are the type, bit 2 enabled, bit 3
+/// asleep). Review finding m8: the first text flipped the enabled bit only.
+pub const FLAG_BITS: [(u32, &str); 4] = [
+    (4, "enabled"),
+    (8, "asleep"),
+    (1, "type, bit 0"),
+    (2, "type, bit 1"),
+];
+/// The flag changes of which at least one must be accepted by the loader: a body that is
+/// enabled or not, and one that is asleep or not, is a valid state on its own. A changed
+/// type bit may be refused (a static body has inverse mass 0, `NETCODE.md` 6; type 3 does
+/// not exist), so it stands with the links: an error or another hash. One type change is
+/// always a possible body and must be accepted: a static body made kinematic, both with
+/// inverse mass 0 (second test review, finding m5; the coverage test of `p03_state.rs`
+/// asserts it for every static body).
+pub const FLAG_BITS_ACCEPTED: usize = 2;
+
+/// How many different one-field changes `mutate` has for this field.
+pub fn variants(field: &FieldAt) -> usize {
+    if field.part == "bodies" && field.name == "flags" {
+        FLAG_BITS.len()
+    } else {
+        1
+    }
+}
+
+/// Changes one field to another value that is valid on its own where one exists
+/// (`SNAPSHOT.md` section 5, check 4). Returns false if this record holds a value for
+/// which the rule has no other valid value (a kinetic friction of zero cannot go lower).
+/// `variant` is below `variants(field)`.
+///
+/// The rules, by kind and name:
+/// - `F32`: `kinetic_friction` is halved (it must stay at or below the static value);
+///   `restitution` moves by 0.25 inside `[0, 1]`; any other becomes `1.5 x + 0.25`, which
+///   keeps a value that must not be negative from becoming negative.
+/// - `Vec3`: `size` is multiplied by 1.5 (unused components stay zero); any other gets
+///   `(0.125, 0.25, 0.5)` added.
+/// - `Quat`: the conjugate, which has the same length to the last bit; the identity
+///   becomes a half turn about X.
+/// - `U32`: a body's `flags` has the bit of `FLAG_BITS[variant]` flipped; any other gets 1
+///   added.
+/// - `U64`: 1 is added.
+pub fn mutate(bytes: &mut [u8], field: &FieldAt, variant: usize) -> bool {
+    assert!(variant < variants(field), "no such change of this field");
+    let at = field.at;
+    match field.kind {
+        FieldKind::F32 => {
+            let x = read_f32(bytes, at);
+            let y = match field.name {
+                "kinetic_friction" => x * 0.5,
+                "restitution" => {
+                    if x < 0.5 {
+                        x + 0.25
+                    } else {
+                        x - 0.25
+                    }
+                }
+                _ => 1.5 * x + 0.25,
+            };
+            write_f32(bytes, at, y);
+            y.to_bits() != x.to_bits()
+        }
+        FieldKind::Vec3 => {
+            let mut changed = false;
+            for (i, add) in [0.125f32, 0.25, 0.5].into_iter().enumerate() {
+                let x = read_f32(bytes, at + 4 * i);
+                let y = if field.name == "size" {
+                    x * 1.5
+                } else {
+                    x + add
+                };
+                write_f32(bytes, at + 4 * i, y);
+                changed |= y.to_bits() != x.to_bits();
+            }
+            changed
+        }
+        FieldKind::Quat => {
+            let q: Vec<f32> = (0..4).map(|i| read_f32(bytes, at + 4 * i)).collect();
+            let new = if q[0] == 0.0 && q[1] == 0.0 && q[2] == 0.0 {
+                [1.0, 0.0, 0.0, 0.0]
+            } else {
+                [-q[0], -q[1], -q[2], q[3]]
+            };
+            for (i, v) in new.into_iter().enumerate() {
+                write_f32(bytes, at + 4 * i, v);
+            }
+            true
+        }
+        FieldKind::U32 => {
+            let x = read_u32(bytes, at);
+            write_u32(
+                bytes,
+                at,
+                if field.part == "bodies" && field.name == "flags" {
+                    x ^ FLAG_BITS[variant].0
+                } else {
+                    x.wrapping_add(1)
+                },
+            );
+            true
+        }
+        FieldKind::U64 => {
+            write_u64(bytes, at, read_u64(bytes, at).wrapping_add(1));
+            true
+        }
+    }
+}
+
+/// The fields of `SNAPSHOT.md` section 4 that can hold another valid value on their own:
+/// `(part, field)`. For each of them at least one change must be accepted by the loader.
+/// Every other field is a link, a count-like value or an asset reference; a change to one
+/// of those may be refused, and a refusal counts (`SNAPSHOT.md` section 5, check 4): the
+/// loader did not drop the field. What never passes is a loaded world with the old hash.
+pub const VALUE_FIELDS: [(&str, &str); 28] = [
+    ("world", "tick"),
+    ("world", "tick_nanos"),
+    ("world", "substeps"),
+    ("world", "gravity"),
+    ("bodies", "generation"),
+    ("bodies", "flags"),
+    ("bodies", "user_tag"),
+    ("bodies", "position"),
+    ("bodies", "orientation"),
+    ("bodies", "linear_velocity"),
+    ("bodies", "angular_velocity"),
+    ("bodies", "force"),
+    ("bodies", "torque"),
+    ("bodies", "inverse_mass"),
+    ("bodies", "inverse_inertia"),
+    ("bodies", "principal_rotation"),
+    ("bodies", "center_of_mass"),
+    ("bodies", "gravity_scale"),
+    ("bodies", "linear_damping"),
+    ("bodies", "angular_damping"),
+    ("shapes", "generation"),
+    ("shapes", "size"),
+    ("shapes", "local_position"),
+    ("shapes", "local_rotation"),
+    ("shapes", "density"),
+    ("shapes", "static_friction"),
+    ("shapes", "kinetic_friction"),
+    ("shapes", "restitution"),
+];
+
+/// The other fields of `SNAPSHOT.md` section 4. With `VALUE_FIELDS` this is every field
+/// of image format version 1, so a schema that lacks one of them fails AT-03-08.
+pub const LINK_FIELDS: [(&str, &str); 13] = [
+    ("assets", "id"),
+    ("assets", "content_hash"),
+    ("assets", "kind"),
+    ("bodies", "in_use"),
+    ("bodies", "first_shape"),
+    ("body_free", "slot"),
+    ("shapes", "in_use"),
+    ("shapes", "kind"),
+    ("shapes", "asset_slot"),
+    ("shapes", "body"),
+    ("shapes", "next_shape"),
+    ("shape_free", "slot"),
+    ("joint_free", "slot"),
+];
diff --git a/acceptance/tests/support/p03_layout.rs b/acceptance/tests/support/p03_layout.rs
new file mode 100644
index 0000000..b7fda73
--- /dev/null
+++ b/acceptance/tests/support/p03_layout.rs
@@ -0,0 +1,960 @@
+//! The byte layout of the portable image, format version 1, as the test's own table: written
+//! from `docs/spec/SNAPSHOT.md` sections 1, 2 and 4 and from nothing else. Review finding
+//! m12 of `docs/phases/phase-03/P03-test-REVIEW.md`: without it an engine with another
+//! layout under format version 1, or with the body's origin where the document says "the
+//! centre of mass", passed every test.
+//!
+//! Three things live here, and none of them uses the engine:
+//! - `SECTIONS`: offsets, kinds and record lengths, to compare with `image_schema()`;
+//! - `check`: reads an image at those offsets, little-endian, and compares the values with
+//!   what a test put into the world;
+//! - `write_model`: writes an image field after field in the order of the document's
+//!   tables, with no offset anywhere. The layout test gives its output to `check` before
+//!   it asks the engine: a right image must pass and wrong ones must fail (the N-oracles).
+//!   Because one side counts offsets and the other only appends, a slip in either shows.
+//!
+//! This is a helper, not an oracle: it computes no physical value.
+
+use super::image::{self, END_MAGIC, FieldAt, MAGIC};
+use phys_world::{FieldKind as K, FieldSchema, PartSchema, SectionSchema};
+
+const fn field(name: &'static str, kind: K, offset: u32) -> FieldSchema {
+    FieldSchema { name, kind, offset }
+}
+
+const fn part(
+    name: &'static str,
+    counted: bool,
+    record_len: u32,
+    fields: &'static [FieldSchema],
+) -> PartSchema {
+    PartSchema {
+        name,
+        counted,
+        record_len,
+        fields,
+    }
+}
+
+// SNAPSHOT.md section 4, table by table.
+const WORLD: &[FieldSchema] = &[
+    field("tick", K::U64, 0),
+    field("tick_nanos", K::U64, 8),
+    field("substeps", K::U32, 16),
+    field("gravity", K::Vec3, 20),
+];
+const ASSETS: &[FieldSchema] = &[
+    field("id", K::U64, 0),
+    field("content_hash", K::U64, 8),
+    field("kind", K::U32, 16),
+];
+const BODIES: &[FieldSchema] = &[
+    field("generation", K::U32, 0),
+    field("in_use", K::U32, 4),
+    field("flags", K::U32, 8),
+    field("first_shape", K::U32, 12),
+    field("user_tag", K::U64, 16),
+    field("position", K::Vec3, 24),
+    field("orientation", K::Quat, 36),
+    field("linear_velocity", K::Vec3, 52),
+    field("angular_velocity", K::Vec3, 64),
+    field("force", K::Vec3, 76),
+    field("torque", K::Vec3, 88),
+    field("inverse_mass", K::F32, 100),
+    field("inverse_inertia", K::Vec3, 104),
+    field("principal_rotation", K::Quat, 116),
+    field("center_of_mass", K::Vec3, 132),
+    field("gravity_scale", K::F32, 144),
+    field("linear_damping", K::F32, 148),
+    field("angular_damping", K::F32, 152),
+];
+const SLOT: &[FieldSchema] = &[field("slot", K::U32, 0)];
+const SHAPES: &[FieldSchema] = &[
+    field("generation", K::U32, 0),
+    field("in_use", K::U32, 4),
+    field("kind", K::U32, 8),
+    field("asset_slot", K::U32, 12),
+    field("size", K::Vec3, 16),
+    field("local_position", K::Vec3, 28),
+    field("local_rotation", K::Quat, 40),
+    field("density", K::F32, 56),
+    field("static_friction", K::F32, 60),
+    field("kinetic_friction", K::F32, 64),
+    field("restitution", K::F32, 68),
+    field("body", K::U32, 72),
+    field("next_shape", K::U32, 76),
+];
+
+/// Record lengths of SNAPSHOT.md section 4.
+pub const WORLD_LEN: u32 = 32;
+pub const ASSET_LEN: u32 = 20;
+pub const BODY_LEN: u32 = 156;
+pub const SHAPE_LEN: u32 = 80;
+pub const SLOT_LEN: u32 = 4;
+/// "or `0xFFFFFFFF` for none".
+pub const NONE: u32 = 0xFFFF_FFFF;
+
+/// Sections 2 to 10 of image format version 1.
+pub const SECTIONS: [SectionSchema; 9] = [
+    SectionSchema {
+        id: 2,
+        name: "world",
+        parts: &[part("world", false, WORLD_LEN, WORLD)],
+    },
+    SectionSchema {
+        id: 3,
+        name: "assets",
+        parts: &[part("assets", true, ASSET_LEN, ASSETS)],
+    },
+    SectionSchema {
+        id: 4,
+        name: "bodies",
+        parts: &[part("bodies", true, BODY_LEN, BODIES)],
+    },
+    SectionSchema {
+        id: 5,
+        name: "body_free",
+        parts: &[part("body_free", true, SLOT_LEN, SLOT)],
+    },
+    SectionSchema {
+        id: 6,
+        name: "shapes",
+        parts: &[part("shapes", true, SHAPE_LEN, SHAPES)],
+    },
+    SectionSchema {
+        id: 7,
+        name: "shape_free",
+        parts: &[part("shape_free", true, SLOT_LEN, SLOT)],
+    },
+    SectionSchema {
+        id: 8,
+        name: "joints",
+        parts: &[
+            part("joints", true, 0, &[]),
+            part("joint_free", true, SLOT_LEN, SLOT),
+        ],
+    },
+    SectionSchema {
+        id: 9,
+        name: "manifolds",
+        parts: &[part("manifolds", true, 0, &[])],
+    },
+    SectionSchema {
+        id: 10,
+        name: "events",
+        parts: &[part("events", true, 0, &[])],
+    },
+];
+
+// ---------------------------------------------------------------- comparing two schemas
+
+/// One part of a schema as owned data, so that a test can make wrong copies of it. The
+/// fields are sorted by offset: `SNAPSHOT.md` 3 fixes the offsets, not the order of the list.
+#[derive(Clone, Debug, PartialEq, Eq)]
+pub struct PartLayout {
+    pub section: u32,
+    pub section_name: String,
+    pub name: String,
+    pub counted: bool,
+    pub record_len: u32,
+    pub fields: Vec<(String, K, u32)>,
+}
+
+pub fn describe(schema: &[SectionSchema]) -> Vec<PartLayout> {
+    let mut out = Vec::new();
+    for section in schema {
+        for part in section.parts {
+            let mut fields: Vec<(String, K, u32)> = part
+                .fields
+                .iter()
+                .map(|f| (f.name.to_string(), f.kind, f.offset))
+                .collect();
+            fields.sort_by_key(|f| f.2);
+            out.push(PartLayout {
+                section: section.id,
+                section_name: section.name.to_string(),
+                name: part.name.to_string(),
+                counted: part.counted,
+                record_len: part.record_len,
+                fields,
+            });
+        }
+    }
+    out
+}
+
+/// The fields of every part start at 0, follow each other with no gap and end at the record
+/// length (`SNAPSHOT.md` 3). The same rule that `image::walk` applies to a real image.
+pub fn tiles(parts: &[PartLayout]) -> Result<(), String> {
+    for part in parts {
+        let mut covered = 0u32;
+        for (name, kind, offset) in &part.fields {
+            if *offset != covered {
+                return Err(format!(
+                    "{}.{name} at {offset} leaves a gap or overlaps",
+                    part.name
+                ));
+            }
+            covered += image::kind_len(*kind) as u32;
+        }
+        if covered != part.record_len {
+            return Err(format!(
+                "{}: fields cover {covered} bytes of a {} byte record",
+                part.name, part.record_len
+            ));
+        }
+    }
+    Ok(())
+}
+
+/// The pass rule of the layout test for a schema: `other` is `own`, part for part and
+/// field for field: section number and name, part name, counted or not, record length, and
+/// every field's name, kind and offset.
+pub fn compare(own: &[PartLayout], other: &[PartLayout]) -> Result<(), String> {
+    if own.len() != other.len() {
+        return Err(format!(
+            "{} parts, SNAPSHOT.md has {}",
+            other.len(),
+            own.len()
+        ));
+    }
+    for (a, b) in own.iter().zip(other) {
+        if (a.section, &a.section_name, &a.name, a.counted)
+            != (b.section, &b.section_name, &b.name, b.counted)
+        {
+            return Err(format!(
+                "part {}.{} of section {} (counted: {}) where SNAPSHOT.md has {}.{} of section {} (counted: {})",
+                b.section_name,
+                b.name,
+                b.section,
+                b.counted,
+                a.section_name,
+                a.name,
+                a.section,
+                a.counted
+            ));
+        }
+        if a.record_len != b.record_len {
+            return Err(format!(
+                "{}: a record of {} bytes, SNAPSHOT.md says {}",
+                a.name, b.record_len, a.record_len
+            ));
+        }
+        if a.fields.len() != b.fields.len() {
+            return Err(format!(
+                "{}: {} fields, SNAPSHOT.md has {}",
+                a.name,
+                b.fields.len(),
+                a.fields.len()
+            ));
+        }
+        for (fa, fb) in a.fields.iter().zip(&b.fields) {
+            if fa != fb {
+                return Err(format!(
+                    "{}: field {} ({:?}) at offset {}, SNAPSHOT.md has {} ({:?}) at offset {}",
+                    a.name, fb.0, fb.1, fb.2, fa.0, fa.1, fa.2
+                ));
+            }
+        }
+    }
+    Ok(())
+}
+
+// ---------------------------------------------------------------- a test-side image
+
+/// One body slot of a test-side image, every value as it will be stored.
+#[derive(Clone, Debug)]
+pub struct ModelBody {
+    pub generation: u32,
+    pub in_use: bool,
+    pub flags: u32,
+    pub first_shape: u32,
+    pub user_tag: u64,
+    pub position: [f32; 3],
+    pub orientation: [f32; 4],
+    pub linear_velocity: [f32; 3],
+    pub angular_velocity: [f32; 3],
+    pub force: [f32; 3],
+    pub torque: [f32; 3],
+    pub inverse_mass: f32,
+    pub inverse_inertia: [f32; 3],
+    pub principal_rotation: [f32; 4],
+    pub center_of_mass: [f32; 3],
+    pub gravity_scale: f32,
+    pub linear_damping: f32,
+    pub angular_damping: f32,
+}
+
+impl ModelBody {
+    /// A slot that is not in use: "every field after `in_use` equal to zero".
+    pub fn free(generation: u32) -> ModelBody {
+        ModelBody {
+            generation,
+            in_use: false,
+            flags: 0,
+            first_shape: 0,
+            user_tag: 0,
+            position: [0.0; 3],
+            orientation: [0.0; 4],
+            linear_velocity: [0.0; 3],
+            angular_velocity: [0.0; 3],
+            force: [0.0; 3],
+            torque: [0.0; 3],
+            inverse_mass: 0.0,
+            inverse_inertia: [0.0; 3],
+            principal_rotation: [0.0; 4],
+            center_of_mass: [0.0; 3],
+            gravity_scale: 0.0,
+            linear_damping: 0.0,
+            angular_damping: 0.0,
+        }
+    }
+}
+
+/// One shape slot of a test-side image.
+#[derive(Clone, Debug)]
+pub struct ModelShape {
+    pub generation: u32,
+    pub in_use: bool,
+    pub kind: u32,
+    pub asset_slot: u32,
+    pub size: [f32; 3],
+    pub local_position: [f32; 3],
+    pub local_rotation: [f32; 4],
+    pub density: f32,
+    pub static_friction: f32,
+    pub kinetic_friction: f32,
+    pub restitution: f32,
+    pub body: u32,
+    pub next_shape: u32,
+}
+
+impl ModelShape {
+    pub fn free(generation: u32) -> ModelShape {
+        ModelShape {
+            generation,
+            in_use: false,
+            kind: 0,
+            asset_slot: 0,
+            size: [0.0; 3],
+            local_position: [0.0; 3],
+            local_rotation: [0.0; 4],
+            density: 0.0,
+            static_friction: 0.0,
+            kinetic_friction: 0.0,
+            restitution: 0.0,
+            body: 0,
+            next_shape: 0,
+        }
+    }
+}
+
+/// A whole test-side image.
+#[derive(Clone, Debug)]
+pub struct ModelImage {
+    pub tick: u64,
+    pub tick_nanos: u64,
+    pub substeps: u32,
+    pub gravity: [f32; 3],
+    /// `(id, content hash)`; the kind is 0, a convex hull.
+    pub assets: Vec<(u64, u64)>,
+    pub bodies: Vec<ModelBody>,
+    pub body_free: Vec<u32>,
+    pub shapes: Vec<ModelShape>,
+    pub shape_free: Vec<u32>,
+}
+
+/// The ways `write_model` can write an image wrongly: the N-oracles of the layout test.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum Wrong {
+    /// As `SNAPSHOT.md` says.
+    Nothing,
+    /// Sections 2 to 10 with every number big-endian.
+    BigEndian,
+    /// The body record with `orientation` before `position`: the same 156 bytes, so the
+    /// fields still tile and only the values can tell.
+    OrientationBeforePosition,
+    /// The body record with four more bytes at its end, 160 bytes.
+    PaddedBodyRecord,
+}
+
+struct Out {
+    bytes: Vec<u8>,
+    big: bool,
+}
+
+impl Out {
+    fn u32(&mut self, x: u32) {
+        self.bytes.extend(if self.big {
+            x.to_be_bytes()
+        } else {
+            x.to_le_bytes()
+        });
+    }
+    fn u64(&mut self, x: u64) {
+        self.bytes.extend(if self.big {
+            x.to_be_bytes()
+        } else {
+            x.to_le_bytes()
+        });
+    }
+    fn f32(&mut self, x: f32) {
+        self.u32(x.to_bits());
+    }
+    fn floats(&mut self, xs: &[f32]) {
+        for &x in xs {
+            self.f32(x);
+        }
+    }
+}
+
+/// Writes the image field after field, in the order of the tables of `SNAPSHOT.md` 2 and 4.
+pub fn write_model(m: &ModelImage, wrong: Wrong) -> Vec<u8> {
+    let section = |fill: &dyn Fn(&mut Out)| {
+        let mut out = Out {
+            bytes: Vec::new(),
+            big: wrong == Wrong::BigEndian,
+        };
+        fill(&mut out);
+        out.bytes
+    };
+    let world = section(&|o| {
+        o.u64(m.tick);
+        o.u64(m.tick_nanos);
+        o.u32(m.substeps);
+        o.floats(&m.gravity);
+    });
+    let assets = section(&|o| {
+        o.u32(m.assets.len() as u32);
+        for &(id, hash) in &m.assets {
+            o.u64(id);
+            o.u64(hash);
+            o.u32(0);
+        }
+    });
+    let bodies = section(&|o| {
+        o.u32(m.bodies.len() as u32);
+        for b in &m.bodies {
+            o.u32(b.generation);
+            o.u32(u32::from(b.in_use));
+            o.u32(b.flags);
+            o.u32(b.first_shape);
+            o.u64(b.user_tag);
+            if wrong == Wrong::OrientationBeforePosition {
+                o.floats(&b.orientation);
+                o.floats(&b.position);
+            } else {
+                o.floats(&b.position);
+                o.floats(&b.orientation);
+            }
+            o.floats(&b.linear_velocity);
+            o.floats(&b.angular_velocity);
+            o.floats(&b.force);
+            o.floats(&b.torque);
+            o.f32(b.inverse_mass);
+            o.floats(&b.inverse_inertia);
+            o.floats(&b.principal_rotation);
+            o.floats(&b.center_of_mass);
+            o.f32(b.gravity_scale);
+            o.f32(b.linear_damping);
+            o.f32(b.angular_damping);
+            if wrong == Wrong::PaddedBodyRecord {
+                o.u32(0);
+            }
+        }
+    });
+    let slots = |list: &[u32]| {
+        section(&|o| {
+            o.u32(list.len() as u32);
+            for &slot in list {
+                o.u32(slot);
+            }
+        })
+    };
+    let shapes = section(&|o| {
+        o.u32(m.shapes.len() as u32);
+        for s in &m.shapes {
+            o.u32(s.generation);
+            o.u32(u32::from(s.in_use));
+            o.u32(s.kind);
+            o.u32(s.asset_slot);
+            o.floats(&s.size);
+            o.floats(&s.local_position);
+            o.floats(&s.local_rotation);
+            o.f32(s.density);
+            o.f32(s.static_friction);
+            o.f32(s.kinetic_friction);
+            o.f32(s.restitution);
+            o.u32(s.body);
+            o.u32(s.next_shape);
+        }
+    });
+    // Sections 8 to 10: counts of zero. Section 8 has two parts.
+    let empty = |parts: usize| section(&|o| (0..parts).for_each(|_| o.u32(0)));
+    let state: Vec<Vec<u8>> = vec![
+        world,
+        assets,
+        bodies,
+        slots(&m.body_free),
+        shapes,
+        slots(&m.shape_free),
+        empty(2),
+        empty(1),
+        empty(1),
+    ];
+
+    // The frame of SNAPSHOT.md section 2: always little-endian here.
+    let total = image::HEADER_LEN + state.iter().map(Vec::len).sum::<usize>() + 16;
+    let mut head = Out {
+        bytes: Vec::new(),
+        big: false,
+    };
+    head.bytes.extend(MAGIC);
+    head.u32(1); // image format version
+    head.u32(1); // determinism version
+    head.u32(1); // engine version
+    head.u32(0); // flags
+    head.u64(total as u64);
+    head.u32(image::SECTIONS as u32);
+    head.u32(0); // reserved
+    let mut entry = |number: u32, offset: usize, length: usize| {
+        head.u32(number);
+        head.u32(0);
+        head.u64(offset as u64);
+        head.u64(length as u64);
+    };
+    entry(1, 0, image::HEADER_LEN);
+    let mut at = image::HEADER_LEN;
+    for (i, bytes) in state.iter().enumerate() {
+        entry(i as u32 + 2, at, bytes.len());
+        at += bytes.len();
+    }
+    entry(11, at, 16);
+    assert_eq!(
+        head.bytes.len(),
+        image::HEADER_LEN,
+        "the header's own length"
+    );
+    let mut bytes = head.bytes;
+    for part in state {
+        bytes.extend(part);
+    }
+    bytes.extend(END_MAGIC);
+    bytes.extend((total as u64).to_le_bytes());
+    assert_eq!(bytes.len(), total);
+    bytes
+}
+
+// ---------------------------------------------------------------- what an image must hold
+
+/// A shape as the test gave it to `create_shape`.
+#[derive(Clone, Debug)]
+pub struct ExpectShape {
+    /// 0 sphere, 1 box, 2 capsule, 3 hull.
+    pub kind: u32,
+    /// For a hull: the asset's ID.
+    pub hull_asset: Option<u64>,
+    pub size: [f32; 3],
+    pub local_position: [f32; 3],
+    pub local_rotation: [f32; 4],
+    pub density: f32,
+    pub static_friction: f32,
+    pub kinetic_friction: f32,
+    pub restitution: f32,
+}
+
+/// The mass properties of a dynamic body by the oracle.
+#[derive(Clone, Debug)]
+pub struct ExpectMass {
+    /// The centre of mass in world axes: `origin + R(q) c`.
+    pub position: [f64; 3],
+    /// `c`: the centre of mass from the body's origin, body axes.
+    pub center: [f64; 3],
+    pub mass: f64,
+    /// Principal moments, ascending (`MATH.md` 4.5).
+    pub moments: [f64; 3],
+    /// The body's size, for the tolerance on lengths.
+    pub size: f64,
+}
+
+/// A body as the test made it.
+#[derive(Clone, Debug)]
+pub struct ExpectBody {
+    pub user_tag: u64,
+    /// Bits 0 and 1: type; bit 2: enabled; bit 3: asleep.
+    pub flags: u32,
+    pub orientation: [f32; 4],
+    pub linear_velocity: [f32; 3],
+    pub angular_velocity: [f32; 3],
+    /// The force sum for the next tick, to the bit. `None`: not compared.
+    pub force: Option<[f32; 3]>,
+    /// The torque sum for the next tick, to the bit. `None`: not compared (a force at a
+    /// point adds `r x F`, whose rounding no document fixes).
+    pub torque: Option<[f32; 3]>,
+    pub gravity_scale: f32,
+    pub linear_damping: f32,
+    pub angular_damping: f32,
+    /// `None` for a static or kinematic body: its inverse mass must be zero, and what its
+    /// `position` and `center_of_mass` hold is not compared (no document says).
+    pub mass: Option<ExpectMass>,
+    pub shapes: Vec<ExpectShape>,
+}
+
+#[derive(Clone, Debug)]
+pub struct ExpectImage {
+    pub tick: u64,
+    pub tick_nanos: u64,
+    pub substeps: u32,
+    pub gravity: [f32; 3],
+    pub assets: Vec<(u64, u64)>,
+    pub bodies: Vec<ExpectBody>,
+    /// Slots that were used and are free now.
+    pub free_bodies: usize,
+    pub free_shapes: usize,
+}
+
+/// The two tolerances of the image rule. The test file names them and gives the reasons.
+#[derive(Clone, Copy, Debug)]
+pub struct Limits {
+    /// Relative: mass and principal moments; and, times the size of the body, the centre
+    /// of mass in both of its fields.
+    pub mass_rel: f64,
+    /// How far the length of the stored principal rotation may be from 1.
+    pub quat_length: f64,
+}
+
+fn bits(xs: &[f32]) -> Vec<u32> {
+    xs.iter().map(|x| x.to_bits()).collect()
+}
+
+/// Reads at the offsets of `SECTIONS`.
+struct Reader<'a> {
+    bytes: &'a [u8],
+    fields: Vec<FieldAt>,
+}
+
+impl Reader<'_> {
+    fn at(&self, part: &str, record: usize, name: &str) -> Result<usize, String> {
+        self.fields
+            .iter()
+            .find(|f| f.part == part && f.record == record && f.name == name)
+            .map(|f| f.at)
+            .ok_or_else(|| format!("no {part}.{name} in record {record}"))
+    }
+    fn u32(&self, part: &str, record: usize, name: &str) -> Result<u32, String> {
+        Ok(image::read_u32(self.bytes, self.at(part, record, name)?))
+    }
+    fn u64(&self, part: &str, record: usize, name: &str) -> Result<u64, String> {
+        Ok(image::read_u64(self.bytes, self.at(part, record, name)?))
+    }
+    fn floats(&self, part: &str, record: usize, name: &str, n: usize) -> Result<Vec<f32>, String> {
+        let at = self.at(part, record, name)?;
+        Ok((0..n)
+            .map(|i| image::read_f32(self.bytes, at + 4 * i))
+            .collect())
+    }
+    fn count(&self, part: &str, name: &str) -> usize {
+        self.fields
+            .iter()
+            .filter(|f| f.part == part && f.name == name)
+            .count()
+    }
+    /// The floats must be these bits exactly.
+    fn same(&self, part: &str, record: usize, name: &str, want: &[f32]) -> Result<(), String> {
+        let got = self.floats(part, record, name, want.len())?;
+        if bits(&got) == bits(want) {
+            Ok(())
+        } else {
+            Err(format!(
+                "{part}.{name} of record {record} is {got:?}, expected {want:?}"
+            ))
+        }
+    }
+    fn same_u32(&self, part: &str, record: usize, name: &str, want: u32) -> Result<(), String> {
+        let got = self.u32(part, record, name)?;
+        if got == want {
+            Ok(())
+        } else {
+            Err(format!(
+                "{part}.{name} of record {record} is {got:#x}, expected {want:#x}"
+            ))
+        }
+    }
+}
+
+fn close(what: &str, got: f64, want: f64, allowed: f64) -> Result<(), String> {
+    if (got - want).abs() <= allowed {
+        Ok(())
+    } else {
+        Err(format!(
+            "{what} is {got:e}, expected {want:e} within {allowed:e}"
+        ))
+    }
+}
+
+/// The pass rule of the layout test for an image: the test's own table tiles it, and every
+/// value the test put into the world is at the offset, of the size and in the byte order
+/// that `SNAPSHOT.md` gives, with the meaning it gives (the centre of mass in `position`,
+/// links as slot numbers, free slots as zeros).
+pub fn check(bytes: &[u8], want: &ExpectImage, limits: &Limits) -> Result<(), String> {
+    let fields = image::walk(bytes, &SECTIONS)
+        .map_err(|why| format!("the layout of SNAPSHOT.md does not fit the image: {why}"))?;
+    let r = Reader { bytes, fields };
+
+    // Section 2.
+    if r.u64("world", 0, "tick")? != want.tick {
+        return Err(format!(
+            "world.tick is {}, expected {}",
+            r.u64("world", 0, "tick")?,
+            want.tick
+        ));
+    }
+    if r.u64("world", 0, "tick_nanos")? != want.tick_nanos {
+        return Err(format!(
+            "world.tick_nanos is {}, expected {}",
+            r.u64("world", 0, "tick_nanos")?,
+            want.tick_nanos
+        ));
+    }
+    r.same_u32("world", 0, "substeps", want.substeps)?;
+    r.same("world", 0, "gravity", &want.gravity)?;
+
+    // Section 3: every asset once, with its hash and kind 0.
+    let assets = r.count("assets", "id");
+    if assets != want.assets.len() {
+        return Err(format!(
+            "{assets} asset slots, expected {}",
+            want.assets.len()
+        ));
+    }
+    let mut asset_slot_of = Vec::new();
+    for &(id, hash) in &want.assets {
+        let slot = (0..assets)
+            .find(|&k| r.u64("assets", k, "id") == Ok(id))
+            .ok_or_else(|| format!("no asset slot holds the ID {id:#x}"))?;
+        if r.u64("assets", slot, "content_hash")? != hash {
+            return Err(format!("asset {id:#x}: another content hash"));
+        }
+        r.same_u32("assets", slot, "kind", 0)?;
+        asset_slot_of.push((id, slot as u32));
+    }
+
+    // Sections 4 and 5: the slots ever used, the free ones as zeros and on the free list.
+    let slots = r.count("bodies", "in_use");
+    if slots != want.bodies.len() + want.free_bodies {
+        return Err(format!(
+            "{slots} body slots, expected {} in use and {} free",
+            want.bodies.len(),
+            want.free_bodies
+        ));
+    }
+    let free_list: Vec<u32> = (0..r.count("body_free", "slot"))
+        .map(|k| r.u32("body_free", k, "slot"))
+        .collect::<Result<_, _>>()?;
+    let mut free_found = Vec::new();
+    for k in 0..slots {
+        if r.u32("bodies", k, "generation")? == 0 {
+            return Err(format!("body slot {k} has generation 0"));
+        }
+        match r.u32("bodies", k, "in_use")? {
+            1 => {}
+            0 => {
+                let start = r.at("bodies", k, "in_use")? + 4;
+                let end = r.at("bodies", k, "generation")? + BODY_LEN as usize;
+                if bytes[start..end].iter().any(|&b| b != 0) {
+                    return Err(format!("free body slot {k} is not zero after in_use"));
+                }
+                free_found.push(k as u32);
+            }
+            other => return Err(format!("body slot {k} has in_use = {other}")),
+        }
+    }
+    let mut listed = free_list.clone();
+    listed.sort_unstable();
+    if listed != free_found || free_found.len() != want.free_bodies {
+        return Err(format!(
+            "free body slots {free_found:?}, the free list holds {free_list:?}, expected {} free",
+            want.free_bodies
+        ));
+    }
+
+    // Sections 6 and 7, the same way.
+    let shape_slots = r.count("shapes", "in_use");
+    let shape_free: Vec<u32> = (0..r.count("shape_free", "slot"))
+        .map(|k| r.u32("shape_free", k, "slot"))
+        .collect::<Result<_, _>>()?;
+    let mut shapes_free_found = Vec::new();
+    for k in 0..shape_slots {
+        if r.u32("shapes", k, "generation")? == 0 {
+            return Err(format!("shape slot {k} has generation 0"));
+        }
+        if r.u32("shapes", k, "in_use")? == 0 {
+            let start = r.at("shapes", k, "in_use")? + 4;
+            let end = r.at("shapes", k, "generation")? + SHAPE_LEN as usize;
+            if bytes[start..end].iter().any(|&b| b != 0) {
+                return Err(format!("free shape slot {k} is not zero after in_use"));
+            }
+            shapes_free_found.push(k as u32);
+        }
+    }
+    let mut listed = shape_free.clone();
+    listed.sort_unstable();
+    let shapes_in_use: usize = want.bodies.iter().map(|b| b.shapes.len()).sum();
+    if listed != shapes_free_found
+        || shapes_free_found.len() != want.free_shapes
+        || shape_slots != shapes_in_use + want.free_shapes
+    {
+        return Err(format!(
+            "{shape_slots} shape slots with {shapes_free_found:?} free, the free list holds {shape_free:?}; \
+             expected {shapes_in_use} in use and {} free",
+            want.free_shapes
+        ));
+    }
+
+    // Every body, found by its tag.
+    for b in &want.bodies {
+        let k = (0..slots)
+            .find(|&k| {
+                r.u32("bodies", k, "in_use") == Ok(1)
+                    && r.u64("bodies", k, "user_tag") == Ok(b.user_tag)
+            })
+            .ok_or_else(|| format!("no body slot in use holds the tag {:#x}", b.user_tag))?;
+        let who = format!("the body with tag {:#x}", b.user_tag);
+        r.same_u32("bodies", k, "flags", b.flags)
+            .map_err(|why| format!("{who}: {why}"))?;
+        r.same("bodies", k, "orientation", &b.orientation)?;
+        r.same("bodies", k, "linear_velocity", &b.linear_velocity)?;
+        r.same("bodies", k, "angular_velocity", &b.angular_velocity)?;
+        if let Some(force) = &b.force {
+            r.same("bodies", k, "force", force)?;
+        }
+        if let Some(torque) = &b.torque {
+            r.same("bodies", k, "torque", torque)?;
+        }
+        r.same("bodies", k, "gravity_scale", &[b.gravity_scale])?;
+        r.same("bodies", k, "linear_damping", &[b.linear_damping])?;
+        r.same("bodies", k, "angular_damping", &[b.angular_damping])?;
+        let inverse_mass = f64::from(r.floats("bodies", k, "inverse_mass", 1)?[0]);
+        let inverse_inertia = r.floats("bodies", k, "inverse_inertia", 3)?;
+        match &b.mass {
+            None => {
+                // "0 for a static or kinematic body" (SNAPSHOT.md 4; NETCODE.md 6).
+                if inverse_mass != 0.0 {
+                    return Err(format!(
+                        "{who} is static or kinematic and has inverse mass {inverse_mass:e}"
+                    ));
+                }
+            }
+            Some(m) => {
+                close(
+                    &format!("{who}: 1 / inverse_mass"),
+                    1.0 / inverse_mass,
+                    m.mass,
+                    limits.mass_rel * m.mass,
+                )?;
+                // Ascending moments are descending inverse moments, in the same order.
+                for i in 0..3 {
+                    close(
+                        &format!("{who}: 1 / inverse_inertia[{i}]"),
+                        1.0 / f64::from(inverse_inertia[i]),
+                        m.moments[i],
+                        limits.mass_rel * m.moments[i],
+                    )?;
+                }
+                let position = r.floats("bodies", k, "position", 3)?;
+                let center = r.floats("bodies", k, "center_of_mass", 3)?;
+                for i in 0..3 {
+                    close(
+                        &format!("{who}: position[{i}] (the centre of mass, not the origin)"),
+                        f64::from(position[i]),
+                        m.position[i],
+                        limits.mass_rel * m.size,
+                    )?;
+                    close(
+                        &format!("{who}: center_of_mass[{i}]"),
+                        f64::from(center[i]),
+                        m.center[i],
+                        limits.mass_rel * m.size,
+                    )?;
+                }
+                let p = r.floats("bodies", k, "principal_rotation", 4)?;
+                let length = p.iter().map(|x| f64::from(*x).powi(2)).sum::<f64>().sqrt();
+                close(
+                    &format!("{who}: length of principal_rotation"),
+                    length,
+                    1.0,
+                    limits.quat_length,
+                )?;
+            }
+        }
+
+        // The body's shapes: the list from first_shape through next_shape.
+        let mut chain = Vec::new();
+        let mut next = r.u32("bodies", k, "first_shape")?;
+        while next != NONE {
+            if next as usize >= shape_slots || chain.contains(&next) {
+                return Err(format!(
+                    "{who}: its shape list leaves the slots or runs in a circle at {next}"
+                ));
+            }
+            chain.push(next);
+            next = r.u32("shapes", chain[chain.len() - 1] as usize, "next_shape")?;
+        }
+        if chain.len() != b.shapes.len() {
+            return Err(format!(
+                "{who}: {} shapes on its list, expected {}",
+                chain.len(),
+                b.shapes.len()
+            ));
+        }
+        let mut unmatched = chain.clone();
+        for s in &b.shapes {
+            let asset_slot = match s.hull_asset {
+                None => NONE,
+                Some(id) => {
+                    asset_slot_of
+                        .iter()
+                        .find(|a| a.0 == id)
+                        .ok_or_else(|| format!("{who}: its hull asset {id:#x} is not expected"))?
+                        .1
+                }
+            };
+            let fits = |slot: u32| -> Result<(), String> {
+                let j = slot as usize;
+                r.same_u32("shapes", j, "in_use", 1)?;
+                r.same_u32("shapes", j, "kind", s.kind)?;
+                r.same_u32("shapes", j, "asset_slot", asset_slot)?;
+                r.same("shapes", j, "size", &s.size)?;
+                r.same("shapes", j, "local_position", &s.local_position)?;
+                r.same("shapes", j, "local_rotation", &s.local_rotation)?;
+                r.same("shapes", j, "density", &[s.density])?;
+                r.same("shapes", j, "static_friction", &[s.static_friction])?;
+                r.same("shapes", j, "kinetic_friction", &[s.kinetic_friction])?;
+                r.same("shapes", j, "restitution", &[s.restitution])?;
+                r.same_u32("shapes", j, "body", k as u32)
+            };
+            let mut reasons = Vec::new();
+            let found = unmatched.iter().position(|&slot| match fits(slot) {
+                Ok(()) => true,
+                Err(why) => {
+                    reasons.push(why);
+                    false
+                }
+            });
+            match found {
+                Some(i) => {
+                    unmatched.remove(i);
+                }
+                None => {
+                    return Err(format!(
+                        "{who}: no shape on its list is the shape of kind {} at {:?}: {}",
+                        s.kind,
+                        s.local_position,
+                        reasons.join("; ")
+                    ));
+                }
+            }
+        }
+    }
+    Ok(())
+}
diff --git a/acceptance/tests/support/p03_mass.rs b/acceptance/tests/support/p03_mass.rs
new file mode 100644
index 0000000..538f8c7
--- /dev/null
+++ b/acceptance/tests/support/p03_mass.rs
@@ -0,0 +1,747 @@
+//! Oracles for mass properties (AT-03-02; also the bodies of AT-03-04, 05, 06, 11).
+//! Nothing here comes from the engine.
+//!
+//! Two oracles that share no formula:
+//! 1. **Exact integration in `f64`.** Sphere and box: textbook closed forms. Capsule: the
+//!    closed form of `docs/spec/MATH.md` 4.2, checked here against a slice integration
+//!    that uses only the capsule's outline. Convex hull: the hull is found by brute force
+//!    (every triple of points is a face if all other points lie on one side), then signed
+//!    tetrahedra are summed (M. Eberly, "Polyhedral Mass Properties (Revisited)", 2002,
+//!    gives the monomial integrals over a tetrahedron). Compound: the parts added with the
+//!    parallel-axis rule (`MATH.md` 4.4).
+//! 2. **Point sampling.** One million seeded points on a jittered grid in boxes around the
+//!    parts; mass, centre and second moments are plain sums over the points that fall
+//!    inside. No closed form, no tetrahedra, no parallel-axis rule.
+
+use super::num::*;
+use super::rng::{Draw, Rng};
+
+/// A shape in its own frame. Every number is the exact `f64` of an `f32`, so the engine
+/// can be given the same input bits.
+#[derive(Clone, Debug)]
+pub enum Geom {
+    Sphere {
+        radius: f64,
+    },
+    Box {
+        half: V3,
+    },
+    /// Along Y; the cylinder part is `2 * half_height` long.
+    Capsule {
+        half_height: f64,
+        radius: f64,
+    },
+    Hull {
+        points: Vec<V3>,
+    },
+}
+
+/// A shape attached to a body: geometry, local pose and density.
+#[derive(Clone, Debug)]
+pub struct Part {
+    pub geom: Geom,
+    pub pos: V3,
+    /// Unit length to `f32` accuracy; the oracle normalises it again in `f64`.
+    pub rot: Q4,
+    pub density: f64,
+}
+
+/// Mass, centre of mass and the inertia tensor about the centre, in one frame.
+#[derive(Clone, Copy, Debug)]
+pub struct Props {
+    pub mass: f64,
+    pub center: V3,
+    pub inertia: M3,
+}
+
+/// What a pass rule looks at: the form the engine reports (`MATH.md` 2.4).
+#[derive(Clone, Copy, Debug)]
+pub struct Principal {
+    pub mass: f64,
+    pub center: V3,
+    /// Ascending.
+    pub moments: V3,
+    /// Unit axes of the three moments, in the frame of `center`.
+    pub axes: [V3; 3],
+}
+
+pub fn principal(p: &Props) -> Principal {
+    let (moments, axes) = sym_eigen(p.inertia);
+    Principal {
+        mass: p.mass,
+        center: p.center,
+        moments,
+        axes,
+    }
+}
+
+const PI: f64 = std::f64::consts::PI;
+
+pub fn sphere_props(radius: f64, density: f64) -> Props {
+    let mass = density * 4.0 / 3.0 * PI * radius * radius * radius;
+    let i = 0.4 * mass * radius * radius;
+    Props {
+        mass,
+        center: [0.0; 3],
+        inertia: mat_diag([i, i, i]),
+    }
+}
+
+/// Full sides `a, b, c = 2 half`: `Ixx = m (b^2 + c^2) / 12`.
+pub fn box_props(half: V3, density: f64) -> Props {
+    let (a, b, c) = (2.0 * half[0], 2.0 * half[1], 2.0 * half[2]);
+    let mass = density * a * b * c;
+    let inertia = mat_diag([
+        mass * (b * b + c * c) / 12.0,
+        mass * (a * a + c * c) / 12.0,
+        mass * (a * a + b * b) / 12.0,
+    ]);
+    Props {
+        mass,
+        center: [0.0; 3],
+        inertia,
+    }
+}
+
+/// The closed form of `MATH.md` 4.2.
+pub fn capsule_props(half_height: f64, radius: f64, density: f64) -> Props {
+    let (l, r) = (2.0 * half_height, radius);
+    let mc = density * PI * r * r * l;
+    let mh = density * 2.0 / 3.0 * PI * r * r * r;
+    let iyy = mc * r * r / 2.0 + 2.0 * 0.4 * mh * r * r;
+    let ixx = mc * (r * r / 4.0 + l * l / 12.0)
+        + 2.0 * mh * (83.0 / 320.0 * r * r + (l / 2.0 + 3.0 * r / 8.0).powi(2));
+    Props {
+        mass: mc + 2.0 * mh,
+        center: [0.0; 3],
+        inertia: mat_diag([ixx, iyy, ixx]),
+    }
+}
+
+/// The same capsule from its outline alone: thin discs along Y, midpoint rule. A disc of
+/// radius `p` and thickness `dy` at height `y` has mass `density pi p^2 dy`, moment
+/// `p^2 / 2` per unit mass about Y and `p^2 / 4 + y^2` about X.
+pub fn capsule_props_by_slices(
+    half_height: f64,
+    radius: f64,
+    density: f64,
+    slices: usize,
+) -> Props {
+    let top = half_height + radius;
+    let dy = 2.0 * top / slices as f64;
+    let (mut mass, mut iyy, mut ixx) = (0.0, 0.0, 0.0);
+    for k in 0..slices {
+        let y = -top + (k as f64 + 0.5) * dy;
+        let beyond = (y.abs() - half_height).max(0.0);
+        let p2 = radius * radius - beyond * beyond;
+        let dm = density * PI * p2 * dy;
+        mass += dm;
+        iyy += dm * p2 / 2.0;
+        ixx += dm * (p2 / 4.0 + y * y);
+    }
+    Props {
+        mass,
+        center: [0.0; 3],
+        inertia: mat_diag([ixx, iyy, ixx]),
+    }
+}
+
+/// The faces of the convex hull of `points`, by brute force, each wound counter-clockwise
+/// seen from outside. Panics if the points are not in general position (four hull points
+/// in one plane): the test generators never make such a set, and a silent wrong hull
+/// would be worse than a stop.
+pub fn hull_triangles(points: &[V3]) -> Vec<[usize; 3]> {
+    let n = points.len();
+    assert!(n >= 4, "a hull needs at least four points");
+    let mut extent: f64 = 0.0;
+    for p in points {
+        extent = extent.max(norm(sub(*p, points[0])));
+    }
+    let mut faces = Vec::new();
+    for i in 0..n {
+        for j in i + 1..n {
+            for k in j + 1..n {
+                let (a, b, c) = (points[i], points[j], points[k]);
+                let normal = cross(sub(b, a), sub(c, a));
+                let eps = 1e-10 * norm(normal) * extent;
+                let (mut above, mut below, mut on_plane) = (false, false, false);
+                for (m, p) in points.iter().enumerate() {
+                    if m == i || m == j || m == k {
+                        continue;
+                    }
+                    let side = dot(sub(*p, a), normal);
+                    if side > eps {
+                        above = true;
+                    } else if side < -eps {
+                        below = true;
+                    } else {
+                        on_plane = true;
+                    }
+                    if above && below {
+                        break;
+                    }
+                }
+                if above && below {
+                    continue;
+                }
+                assert!(
+                    norm(normal) > 0.0 && !on_plane,
+                    "oracle: hull points not in general position"
+                );
+                // All other points are on one side. Outward is away from them.
+                faces.push(if above { [i, k, j] } else { [i, j, k] });
+            }
+        }
+    }
+    // A closed surface: every directed edge appears once, and its reverse once.
+    let mut edges: Vec<(usize, usize)> = Vec::new();
+    for f in &faces {
+        edges.extend([(f[0], f[1]), (f[1], f[2]), (f[2], f[0])]);
+    }
+    for &(u, v) in &edges {
+        assert_eq!(
+            edges.iter().filter(|&&e| e == (u, v)).count(),
+            1,
+            "oracle: hull is not a closed surface"
+        );
+        assert_eq!(
+            edges.iter().filter(|&&e| e == (v, u)).count(),
+            1,
+            "oracle: hull is not a closed surface"
+        );
+    }
+    faces
+}
+
+/// Mass properties of a closed triangle mesh by signed tetrahedra (`MATH.md` 4.3). The
+/// tetrahedra start at the first vertex, not at the origin, so that a small mesh far from
+/// the origin loses no digits. With `d = a . (b x c)` and `s = a + b + c`, the integrals
+/// over the tetrahedron `(0, a, b, c)` are: volume `d / 6`; of `x`: `d s / 24`; of
+/// `x x^T`: `d (s s^T + a a^T + b b^T + c c^T) / 120`.
+pub fn mesh_props(points: &[V3], triangles: &[[usize; 3]], density: f64) -> Props {
+    let origin = points[0];
+    let mut volume = 0.0;
+    let mut first = [0.0; 3];
+    let mut second = [[0.0; 3]; 3];
+    for t in triangles {
+        let (a, b, c) = (
+            sub(points[t[0]], origin),
+            sub(points[t[1]], origin),
+            sub(points[t[2]], origin),
+        );
+        let d = dot(a, cross(b, c));
+        let s = add(add(a, b), c);
+        volume += d / 6.0;
+        first = add(first, scale(s, d / 24.0));
+        for i in 0..3 {
+            for j in 0..3 {
+                second[i][j] += d / 120.0 * (s[i] * s[j] + a[i] * a[j] + b[i] * b[j] + c[i] * c[j]);
+            }
+        }
+    }
+    let mass = density * volume;
+    let local_center = scale(first, 1.0 / volume);
+    let trace = second[0][0] + second[1][1] + second[2][2];
+    let mut about_origin = mat_scale(second, -density);
+    for (i, row) in about_origin.iter_mut().enumerate() {
+        row[i] += density * trace;
+    }
+    let inertia = mat_add(
+        about_origin,
+        mat_scale(point_inertia(mass, local_center), -1.0),
+    );
+    Props {
+        mass,
+        center: add(local_center, origin),
+        inertia,
+    }
+}
+
+pub fn hull_props(points: &[V3], density: f64) -> Props {
+    mesh_props(points, &hull_triangles(points), density)
+}
+
+/// The part's properties in its own frame.
+pub fn geom_props(geom: &Geom, density: f64) -> Props {
+    match geom {
+        Geom::Sphere { radius } => sphere_props(*radius, density),
+        Geom::Box { half } => box_props(*half, density),
+        Geom::Capsule {
+            half_height,
+            radius,
+        } => capsule_props(*half_height, *radius, density),
+        Geom::Hull { points } => hull_props(points, density),
+    }
+}
+
+/// Oracle 1 for a body: every part turned into the body's frame and added with the
+/// parallel-axis rule (`MATH.md` 4.4).
+pub fn body_props(parts: &[Part]) -> Props {
+    let mut mass = 0.0;
+    let mut first = [0.0; 3];
+    let mut placed = Vec::new();
+    for part in parts {
+        let local = geom_props(&part.geom, part.density);
+        let r = qmat(qnormalize(part.rot));
+        let center = add(part.pos, mat_vec(r, local.center));
+        let inertia = mat_mul(mat_mul(r, local.inertia), mat_t(r));
+        mass += local.mass;
+        first = add(first, scale(center, local.mass));
+        placed.push((local.mass, center, inertia));
+    }
+    let center = scale(first, 1.0 / mass);
+    let mut inertia = [[0.0; 3]; 3];
+    for (m, c, i) in placed {
+        inertia = mat_add(inertia, mat_add(i, point_inertia(m, sub(c, center))));
+    }
+    Props {
+        mass,
+        center,
+        inertia,
+    }
+}
+
+/// The largest distance from `center` to any point of the body, to within the size of a
+/// part (an upper bound). The scale for "relative" errors of a centre.
+pub fn body_radius(parts: &[Part], center: V3) -> f64 {
+    let mut radius: f64 = 0.0;
+    for part in parts {
+        let r = qmat(qnormalize(part.rot));
+        let reach = match &part.geom {
+            Geom::Sphere { radius } => *radius,
+            Geom::Box { half } => norm(*half),
+            Geom::Capsule {
+                half_height,
+                radius,
+            } => half_height + radius,
+            Geom::Hull { points } => {
+                let mut far: f64 = 0.0;
+                for p in points {
+                    far = far.max(norm(sub(add(part.pos, mat_vec(r, *p)), center)));
+                }
+                radius = radius.max(far);
+                continue;
+            }
+        };
+        radius = radius.max(norm(sub(part.pos, center)) + reach);
+    }
+    radius
+}
+
+/// The number of sample points of oracle 2 (`docs/spec/ACCEPTANCE.md` AT-03-02).
+pub const SAMPLE_POINTS: usize = 1_000_000;
+
+/// Oracle 2: point sampling. Each part gets a box in a frame of its own (for a hull: the
+/// principal frame of its vertices, so that the box is tight) and an `n x n x n` jittered
+/// grid of points in it, at least `SAMPLE_POINTS` in all. A point counts if it is inside
+/// the part. The point's `x` and `y` are drawn once per grid column and its `z` once per
+/// cell; where the column's line is inside the part is found once per column.
+pub fn sampled_props(parts: &[Part], seed: u64) -> Props {
+    let mut rng = Rng::new(seed, 0x5A3D_11E5);
+    let mut n = 1usize;
+    while n * n * n * parts.len() < SAMPLE_POINTS {
+        n += 1;
+    }
+    let mut mass = 0.0;
+    let mut first = [0.0; 3];
+    let mut second = [[0.0; 3]; 3];
+    for part in parts {
+        // The sampling frame: body point = origin + basis (as columns) * u.
+        let rot = qmat(qnormalize(part.rot));
+        let (basis, origin, lo, hi, planes) = match &part.geom {
+            Geom::Sphere { radius } => (rot, part.pos, [-radius; 3], [*radius; 3], Vec::new()),
+            Geom::Box { half } => (rot, part.pos, scale(*half, -1.0), *half, Vec::new()),
+            Geom::Capsule {
+                half_height,
+                radius,
+            } => {
+                let top = half_height + radius;
+                (
+                    rot,
+                    part.pos,
+                    [-radius, -top, -radius],
+                    [*radius, top, *radius],
+                    Vec::new(),
+                )
+            }
+            Geom::Hull { points } => {
+                let mut mean = [0.0; 3];
+                for p in points {
+                    mean = add(mean, scale(*p, 1.0 / points.len() as f64));
+                }
+                let mut cov = [[0.0; 3]; 3];
+                for p in points {
+                    let d = sub(*p, mean);
+                    for i in 0..3 {
+                        for j in 0..3 {
+                            cov[i][j] += d[i] * d[j];
+                        }
+                    }
+                }
+                let (_, axes) = sym_eigen(cov);
+                let frame_t: M3 = [axes[0], axes[1], axes[2]]; // rows are the axes
+                let local: Vec<V3> = points
+                    .iter()
+                    .map(|p| mat_vec(frame_t, sub(*p, mean)))
+                    .collect();
+                let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
+                for u in &local {
+                    for i in 0..3 {
+                        lo[i] = lo[i].min(u[i]);
+                        hi[i] = hi[i].max(u[i]);
+                    }
+                }
+                let mut planes = Vec::new();
+                for t in hull_triangles(&local) {
+                    let normal =
+                        cross(sub(local[t[1]], local[t[0]]), sub(local[t[2]], local[t[0]]));
+                    planes.push((normal, dot(normal, local[t[0]])));
+                }
+                (
+                    mat_mul(rot, mat_t(frame_t)),
+                    add(part.pos, mat_vec(rot, mean)),
+                    lo,
+                    hi,
+                    planes,
+                )
+            }
+        };
+        let cell = [
+            (hi[0] - lo[0]) / n as f64,
+            (hi[1] - lo[1]) / n as f64,
+            (hi[2] - lo[2]) / n as f64,
+        ];
+        let (mut count, mut s1, mut s2) = (0u64, [0.0; 3], [[0.0; 3]; 3]);
+        for i in 0..n {
+            for j in 0..n {
+                let x = lo[0] + (i as f64 + rng.unit()) * cell[0];
+                let y = lo[1] + (j as f64 + rng.unit()) * cell[1];
+                // Where the line through (x, y) along z is inside the part.
+                let (mut z_lo, mut z_hi) = (lo[2], hi[2]);
+                match &part.geom {
+                    Geom::Sphere { radius } => {
+                        let d2 = radius * radius - x * x - y * y;
+                        (z_lo, z_hi) = if d2 >= 0.0 {
+                            (-d2.sqrt(), d2.sqrt())
+                        } else {
+                            (1.0, -1.0)
+                        };
+                    }
+                    Geom::Box { .. } => {}
+                    Geom::Capsule {
+                        half_height,
+                        radius,
+                    } => {
+                        let beyond = (y.abs() - half_height).max(0.0);
+                        let d2 = radius * radius - x * x - beyond * beyond;
+                        (z_lo, z_hi) = if d2 >= 0.0 {
+                            (-d2.sqrt(), d2.sqrt())
+                        } else {
+                            (1.0, -1.0)
+                        };
+                    }
+                    Geom::Hull { .. } => {
+                        for (normal, offset) in &planes {
+                            // Inside: normal . u <= offset.
+                            let rest = offset - normal[0] * x - normal[1] * y;
+                            if normal[2] > 0.0 {
+                                z_hi = z_hi.min(rest / normal[2]);
+                            } else if normal[2] < 0.0 {
+                                z_lo = z_lo.max(rest / normal[2]);
+                            } else if rest < 0.0 {
+                                (z_lo, z_hi) = (1.0, -1.0);
+                            }
+                        }
+                    }
+                }
+                for k in 0..n {
+                    let z = lo[2] + (k as f64 + rng.unit()) * cell[2];
+                    if z < z_lo || z > z_hi {
+                        continue;
+                    }
+                    let u = [x, y, z];
+                    count += 1;
+                    s1 = add(s1, u);
+                    for a in 0..3 {
+                        for b in 0..3 {
+                            s2[a][b] += u[a] * u[b];
+                        }
+                    }
+                }
+            }
+        }
+        assert!(count > 0, "oracle: no sample point fell inside a part");
+        let box_volume = (hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2]);
+        let part_mass = part.density * box_volume * count as f64 / (n * n * n) as f64;
+        let mean_u = scale(s1, 1.0 / count as f64);
+        let mean_uu = mat_scale(s2, 1.0 / count as f64);
+        // x = origin + B u, so E[x] = origin + B E[u] and
+        // E[x x^T] = origin origin^T + origin (B E[u])^T + (B E[u]) origin^T + B E[u u^T] B^T.
+        let bu = mat_vec(basis, mean_u);
+        let buu = mat_mul(mat_mul(basis, mean_uu), mat_t(basis));
+        mass += part_mass;
+        first = add(first, scale(add(origin, bu), part_mass));
+        for a in 0..3 {
+            for b in 0..3 {
+                second[a][b] += part_mass
+                    * (origin[a] * origin[b] + origin[a] * bu[b] + bu[a] * origin[b] + buu[a][b]);
+            }
+        }
+    }
+    let center = scale(first, 1.0 / mass);
+    let trace = second[0][0] + second[1][1] + second[2][2];
+    let mut about_origin = mat_scale(second, -1.0);
+    for (i, row) in about_origin.iter_mut().enumerate() {
+        row[i] += trace;
+    }
+    let inertia = mat_add(about_origin, mat_scale(point_inertia(mass, center), -1.0));
+    Props {
+        mass,
+        center,
+        inertia,
+    }
+}
+
+/// The pass rule of AT-03-02: mass, centre and the three principal moments within `rel`
+/// (relative), and, if `axis_tol` is given, each principal axis whose moment differs from
+/// both others by more than 1% within that angle, up to its sign. The centre's error is
+/// taken relative to `center_scale`.
+pub fn compare(
+    got: &Principal,
+    want: &Principal,
+    rel: f64,
+    center_scale: f64,
+    axis_tol: Option<f64>,
+) -> Result<(), String> {
+    if !within((got.mass - want.mass).abs(), rel * want.mass) {
+        return Err(format!(
+            "mass {} but the oracle has {}",
+            got.mass, want.mass
+        ));
+    }
+    let off = norm(sub(got.center, want.center));
+    if !within(off, rel * center_scale) {
+        return Err(format!(
+            "centre off by {off} m (allowed {} m)",
+            rel * center_scale
+        ));
+    }
+    for i in 0..3 {
+        if !within(
+            (got.moments[i] - want.moments[i]).abs(),
+            rel * want.moments[i],
+        ) {
+            return Err(format!(
+                "principal moments {:?} but the oracle has {:?}",
+                got.moments, want.moments
+            ));
+        }
+    }
+    if let Some(tol) = axis_tol {
+        for i in 0..3 {
+            let apart = |j: usize| {
+                (want.moments[i] - want.moments[j]).abs()
+                    > 0.01 * want.moments[i].max(want.moments[j])
+            };
+            if !(apart((i + 1) % 3) && apart((i + 2) % 3)) {
+                continue;
+            }
+            let c = dot(got.axes[i], want.axes[i]).abs().min(1.0);
+            let s = norm(cross(got.axes[i], want.axes[i]));
+            let angle = s.atan2(c);
+            if !within(angle, tol) {
+                return Err(format!(
+                    "principal axis {i} off by {angle} rad (allowed {tol})"
+                ));
+            }
+        }
+    }
+    Ok(())
+}
+
+/// The largest relative difference in mass and in the three principal moments: how far
+/// two oracles are apart. Centres and axes are compared by `compare`.
+pub fn spread(a: &Principal, b: &Principal) -> f64 {
+    let mut worst = (a.mass / b.mass - 1.0).abs();
+    for i in 0..3 {
+        worst = worst.max((a.moments[i] / b.moments[i] - 1.0).abs());
+    }
+    worst
+}
+
+/// The wrong model of AT-03-02's negative check: the body's axis-aligned bounding box as
+/// a solid box of the same density.
+pub fn bounding_box_model(points: &[V3], density: f64) -> Principal {
+    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
+    for p in points {
+        for i in 0..3 {
+            lo[i] = lo[i].min(p[i]);
+            hi[i] = hi[i].max(p[i]);
+        }
+    }
+    let mut props = box_props(scale(sub(hi, lo), 0.5), density);
+    props.center = scale(add(lo, hi), 0.5);
+    principal(&props)
+}
+
+/// The exact `f64` of the nearest `f32`.
+fn r32(x: f64) -> f64 {
+    f64::from(x as f32)
+}
+
+fn r32v(v: V3) -> V3 {
+    [r32(v[0]), r32(v[1]), r32(v[2])]
+}
+
+/// A rotation as the exact `f64` of a quaternion normalised in `f32`.
+pub fn rot32(q: Q4) -> Q4 {
+    q4_of(q4_to_f32(q))
+}
+
+/// AT-03-02's ranges: every full dimension from 0.02 m to 5 m, the longest at most 50
+/// times the shortest. Returns three full sides.
+pub const SIZE_MIN: f64 = 0.02;
+pub const SIZE_MAX: f64 = 5.0;
+pub const ASPECT_MAX: f64 = 50.0;
+pub const DENSITY_MIN: f64 = 100.0;
+pub const DENSITY_MAX: f64 = 5000.0;
+pub const HULL_OFFSET_MAX: f64 = 100.0;
+
+fn sides(d: &mut Draw) -> V3 {
+    let longest = d.log_range(SIZE_MIN, SIZE_MAX);
+    let floor = SIZE_MIN.max(longest / ASPECT_MAX);
+    let b = d.log_range(floor, longest);
+    let c = d.log_range(floor, longest);
+    [longest, b, c]
+}
+
+pub fn gen_sphere(d: &mut Draw) -> Geom {
+    Geom::Sphere {
+        radius: r32(d.log_range(SIZE_MIN, SIZE_MAX) / 2.0),
+    }
+}
+
+pub fn gen_box(d: &mut Draw) -> Geom {
+    let s = sides(d);
+    // Which axis is the long one is random.
+    let turn = d.rng().int(0, 2) as usize;
+    Geom::Box {
+        half: r32v([
+            s[turn] / 2.0,
+            s[(turn + 1) % 3] / 2.0,
+            s[(turn + 2) % 3] / 2.0,
+        ]),
+    }
+}
+
+/// Diameter from 0.02 m to 5 m; whole length from 1.02 to 50 diameters, at most 5 m.
+pub fn gen_capsule(d: &mut Draw) -> Geom {
+    let diameter = d.log_range(SIZE_MIN, SIZE_MAX / 1.02);
+    let length = (diameter * d.log_range(1.02, ASPECT_MAX)).min(SIZE_MAX);
+    Geom::Capsule {
+        half_height: r32((length - diameter) / 2.0),
+        radius: r32(diameter / 2.0),
+    }
+}
+
+/// 4 to 64 random points in a box with AT-03-02's sizes, turned by a random rotation and
+/// moved `offset` metres from the origin in a random direction.
+pub fn gen_hull(d: &mut Draw, offset: f64) -> Geom {
+    let count = d.int(4, 64) as usize;
+    let s = sides(d);
+    let rot = qmat(d.rng().quat());
+    let shift = scale(d.rng().unit_vec(), offset);
+    let mut points = Vec::with_capacity(count);
+    for _ in 0..count {
+        let rng = d.rng();
+        let p = [
+            rng.range(-0.5, 0.5) * s[0],
+            rng.range(-0.5, 0.5) * s[1],
+            rng.range(-0.5, 0.5) * s[2],
+        ];
+        points.push(r32v(add(mat_vec(rot, p), shift)));
+    }
+    Geom::Hull { points }
+}
+
+pub fn gen_density(d: &mut Draw) -> f64 {
+    r32(d.log_range(DENSITY_MIN, DENSITY_MAX))
+}
+
+/// A shape of a random kind at the body's origin, unturned.
+pub fn gen_any_geom(d: &mut Draw) -> Geom {
+    match d.rng().int(0, 3) {
+        0 => gen_sphere(d),
+        1 => gen_box(d),
+        2 => gen_capsule(d),
+        _ => gen_hull(d, 0.0),
+    }
+}
+
+fn reach(geom: &Geom) -> f64 {
+    match geom {
+        Geom::Sphere { radius } => *radius,
+        Geom::Box { half } => norm(*half),
+        Geom::Capsule {
+            half_height,
+            radius,
+        } => half_height + radius,
+        Geom::Hull { points } => points.iter().map(|p| norm(*p)).fold(0.0, f64::max),
+    }
+}
+
+/// A compound of 2 to 6 parts of random kinds, turned at random and placed so that their
+/// bounding spheres do not touch: "children overlap nowhere".
+pub fn gen_compound(d: &mut Draw) -> Vec<Part> {
+    let count = d.int(2, 6) as usize;
+    let mut parts: Vec<Part> = Vec::new();
+    let mut spheres: Vec<(V3, f64)> = Vec::new();
+    for _ in 0..count {
+        let geom = gen_any_geom(d);
+        let density = gen_density(d);
+        let rot = rot32(d.rng().quat());
+        let radius = reach(&geom);
+        let mut spread = radius;
+        let pos = loop {
+            let rng = d.rng();
+            let candidate = r32v(scale(rng.unit_vec(), rng.range(0.0, spread)));
+            if spheres
+                .iter()
+                .all(|(c, r)| norm(sub(candidate, *c)) > 1.05 * (r + radius))
+            {
+                break candidate;
+            }
+            spread = spread * 1.3 + 0.01;
+        };
+        spheres.push((pos, radius));
+        parts.push(Part {
+            geom,
+            pos,
+            rot,
+            density,
+        });
+    }
+    parts
+}
+
+/// One part at the body's origin, unturned.
+pub fn single(geom: Geom, density: f64) -> Vec<Part> {
+    vec![Part {
+        geom,
+        pos: [0.0; 3],
+        rot: IDENTITY_Q,
+        density,
+    }]
+}
+
+/// The volume of a body: its mass at density 1.
+pub fn volume(parts: &[Part]) -> f64 {
+    let unit: Vec<Part> = parts
+        .iter()
+        .map(|p| Part {
+            density: 1.0,
+            ..p.clone()
+        })
+        .collect();
+    body_props(&unit).mass
+}
diff --git a/acceptance/tests/support/p03_num.rs b/acceptance/tests/support/p03_num.rs
new file mode 100644
index 0000000..7d9a542
--- /dev/null
+++ b/acceptance/tests/support/p03_num.rs
@@ -0,0 +1,299 @@
+//! `f64` vectors, quaternions and matrices for the oracles, the `f32` gap `ulp`, and an
+//! FNV-1a of the test's own. Written from the definitions in `docs/spec/MATH.md` 1 and 2
+//! and `docs/spec/DETERMINISM.md` 5. Nothing here comes from the engine.
+
+pub type V3 = [f64; 3];
+/// A quaternion `x, y, z, w` with the Hamilton product (`MATH.md` 2.1).
+pub type Q4 = [f64; 4];
+/// A matrix as three rows.
+pub type M3 = [[f64; 3]; 3];
+
+pub const IDENTITY_Q: Q4 = [0.0, 0.0, 0.0, 1.0];
+
+/// True if `x` is at most `limit`. A NaN is within no limit, so a rule written with this
+/// fails on a NaN.
+pub fn within(x: f64, limit: f64) -> bool {
+    x <= limit
+}
+
+pub fn add(a: V3, b: V3) -> V3 {
+    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
+}
+
+pub fn sub(a: V3, b: V3) -> V3 {
+    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
+}
+
+pub fn scale(a: V3, s: f64) -> V3 {
+    [a[0] * s, a[1] * s, a[2] * s]
+}
+
+pub fn dot(a: V3, b: V3) -> f64 {
+    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
+}
+
+pub fn cross(a: V3, b: V3) -> V3 {
+    [
+        a[1] * b[2] - a[2] * b[1],
+        a[2] * b[0] - a[0] * b[2],
+        a[0] * b[1] - a[1] * b[0],
+    ]
+}
+
+pub fn norm(a: V3) -> f64 {
+    dot(a, a).sqrt()
+}
+
+pub fn unit(a: V3) -> V3 {
+    scale(a, 1.0 / norm(a))
+}
+
+/// The largest absolute component.
+pub fn max_abs(a: V3) -> f64 {
+    a[0].abs().max(a[1].abs()).max(a[2].abs())
+}
+
+/// Hamilton product `a * b`: the rotation `b` first, then `a`.
+pub fn qmul(a: Q4, b: Q4) -> Q4 {
+    [
+        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
+        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
+        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
+        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
+    ]
+}
+
+pub fn qconj(q: Q4) -> Q4 {
+    [-q[0], -q[1], -q[2], q[3]]
+}
+
+pub fn qlen(q: Q4) -> f64 {
+    (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt()
+}
+
+pub fn qnormalize(q: Q4) -> Q4 {
+    let n = qlen(q);
+    [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
+}
+
+/// The rotation matrix `R(q)` of a unit quaternion, as rows.
+pub fn qmat(q: Q4) -> M3 {
+    let [x, y, z, w] = q;
+    [
+        [
+            1.0 - 2.0 * (y * y + z * z),
+            2.0 * (x * y - w * z),
+            2.0 * (x * z + w * y),
+        ],
+        [
+            2.0 * (x * y + w * z),
+            1.0 - 2.0 * (x * x + z * z),
+            2.0 * (y * z - w * x),
+        ],
+        [
+            2.0 * (x * z - w * y),
+            2.0 * (y * z + w * x),
+            1.0 - 2.0 * (x * x + y * y),
+        ],
+    ]
+}
+
+/// `v' = q v q^-1` for a unit quaternion, through the product itself (not through `qmat`),
+/// so the two forms check each other in the tests.
+pub fn qrot(q: Q4, v: V3) -> V3 {
+    let p = qmul(qmul(q, [v[0], v[1], v[2], 0.0]), qconj(q));
+    [p[0], p[1], p[2]]
+}
+
+/// The rotation by the angle `|rv|` about `rv`.
+pub fn qexp(rv: V3) -> Q4 {
+    let angle = norm(rv);
+    if angle < 1e-300 {
+        return IDENTITY_Q;
+    }
+    let s = (0.5 * angle).sin() / angle;
+    [rv[0] * s, rv[1] * s, rv[2] * s, (0.5 * angle).cos()]
+}
+
+/// The rotation vector (axis times angle, angle in `[0, pi]`) of a unit quaternion.
+pub fn qlog(q: Q4) -> V3 {
+    let q = if q[3] < 0.0 {
+        [-q[0], -q[1], -q[2], -q[3]]
+    } else {
+        q
+    };
+    let s = norm([q[0], q[1], q[2]]);
+    if s < 1e-300 {
+        return [0.0, 0.0, 0.0];
+    }
+    let angle = 2.0 * s.atan2(q[3]);
+    scale([q[0], q[1], q[2]], angle / s)
+}
+
+/// The angle in `[0, pi]` of the rotation that takes orientation `a` to orientation `b`.
+pub fn qangle(a: Q4, b: Q4) -> f64 {
+    norm(qlog(qmul(b, qconj(a))))
+}
+
+pub fn mat_vec(m: M3, v: V3) -> V3 {
+    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
+}
+
+pub fn mat_t(m: M3) -> M3 {
+    [
+        [m[0][0], m[1][0], m[2][0]],
+        [m[0][1], m[1][1], m[2][1]],
+        [m[0][2], m[1][2], m[2][2]],
+    ]
+}
+
+pub fn mat_mul(a: M3, b: M3) -> M3 {
+    let bt = mat_t(b);
+    [
+        [dot(a[0], bt[0]), dot(a[0], bt[1]), dot(a[0], bt[2])],
+        [dot(a[1], bt[0]), dot(a[1], bt[1]), dot(a[1], bt[2])],
+        [dot(a[2], bt[0]), dot(a[2], bt[1]), dot(a[2], bt[2])],
+    ]
+}
+
+pub fn mat_add(a: M3, b: M3) -> M3 {
+    [add(a[0], b[0]), add(a[1], b[1]), add(a[2], b[2])]
+}
+
+pub fn mat_scale(a: M3, s: f64) -> M3 {
+    [scale(a[0], s), scale(a[1], s), scale(a[2], s)]
+}
+
+pub fn mat_diag(d: V3) -> M3 {
+    [[d[0], 0.0, 0.0], [0.0, d[1], 0.0], [0.0, 0.0, d[2]]]
+}
+
+/// `m (|d|^2 E - d d^T)`: the parallel-axis term for a point mass `m` at `d`
+/// (`MATH.md` 4.4).
+pub fn point_inertia(m: f64, d: V3) -> M3 {
+    let dd = dot(d, d);
+    [
+        [m * (dd - d[0] * d[0]), -m * d[0] * d[1], -m * d[0] * d[2]],
+        [-m * d[1] * d[0], m * (dd - d[1] * d[1]), -m * d[1] * d[2]],
+        [-m * d[2] * d[0], -m * d[2] * d[1], m * (dd - d[2] * d[2])],
+    ]
+}
+
+/// The eigenvalues of a symmetric matrix in ascending order, and the matching unit
+/// eigenvectors. Cyclic Jacobi rotations until the off-diagonal part is below 1e-30 of
+/// the matrix (Golub and Van Loan, "Matrix Computations", section 8.5). The oracle stops
+/// on the data; the engine may not (`MATH.md` 4.5), which is one of the things compared.
+pub fn sym_eigen(m: M3) -> (V3, [V3; 3]) {
+    let mut a = m;
+    let mut v: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
+    for _ in 0..100 {
+        let off = a[0][1] * a[0][1] + a[0][2] * a[0][2] + a[1][2] * a[1][2];
+        let all = a[0][0] * a[0][0] + a[1][1] * a[1][1] + a[2][2] * a[2][2] + 2.0 * off;
+        if off <= 1e-30 * all {
+            break;
+        }
+        for (p, q) in [(0usize, 1usize), (0, 2), (1, 2)] {
+            if a[p][q] == 0.0 {
+                continue;
+            }
+            let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
+            let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
+            let c = 1.0 / (t * t + 1.0).sqrt();
+            let s = t * c;
+            for row in &mut a {
+                let (akp, akq) = (row[p], row[q]);
+                row[p] = c * akp - s * akq;
+                row[q] = s * akp + c * akq;
+            }
+            for k in 0..3 {
+                let (apk, aqk) = (a[p][k], a[q][k]);
+                a[p][k] = c * apk - s * aqk;
+                a[q][k] = s * apk + c * aqk;
+            }
+            for row in &mut v {
+                let (vp, vq) = (row[p], row[q]);
+                row[p] = c * vp - s * vq;
+                row[q] = s * vp + c * vq;
+            }
+        }
+    }
+    let mut order = [0usize, 1, 2];
+    order.sort_by(|&i, &j| a[i][i].partial_cmp(&a[j][j]).unwrap());
+    let values = [
+        a[order[0]][order[0]],
+        a[order[1]][order[1]],
+        a[order[2]][order[2]],
+    ];
+    let column = |j: usize| [v[0][j], v[1][j], v[2][j]];
+    (
+        values,
+        [column(order[0]), column(order[1]), column(order[2])],
+    )
+}
+
+/// `2^e` as an exact `f64`, for `e` in the normal range.
+pub fn pow2(e: i32) -> f64 {
+    f64::from_bits(((e + 1023) as u64) << 52)
+}
+
+/// The gap between neighbouring `f32` values at size `|x|` (`ACCEPTANCE.md` section 1,
+/// "Rounding bounds"): `2^(floor(log2 |x|) - 23)`, and `2^-149` below `2^-126`. Read from
+/// the bits of `x`, so no logarithm is involved.
+pub fn ulp32(x: f64) -> f64 {
+    let x = x.abs();
+    assert!(x.is_finite(), "ulp32 of a value that is not finite");
+    if x < pow2(-126) {
+        return pow2(-149);
+    }
+    let exponent = ((x.to_bits() >> 52) & 0x7ff) as i32 - 1023;
+    pow2(exponent.min(127) - 23)
+}
+
+/// How far `got` is from the true value `want`, in `f32` gaps at the size of `want`
+/// (AT-03-03). An infinity must be matched exactly; a NaN from the engine is never close.
+pub fn ulp_error(got: f32, want: f64) -> f64 {
+    if got.is_nan() || want.is_nan() {
+        return f64::INFINITY;
+    }
+    let rounded = want as f32;
+    if rounded.is_infinite() || got.is_infinite() {
+        return if got == rounded { 0.0 } else { f64::INFINITY };
+    }
+    (f64::from(got) - want).abs() / ulp32(f64::from(rounded))
+}
+
+/// FNV-1a, 64 bits (`DETERMINISM.md` 5): start `0xcbf29ce484222325`; for each byte, XOR
+/// then multiply by `0x100000001b3`, wrapping. Source of the constants: Fowler, Noll and
+/// Vo, IETF draft "The FNV Non-Cryptographic Hash Algorithm".
+pub fn fnv1a(bytes: &[u8]) -> u64 {
+    let mut hash = 0xcbf2_9ce4_8422_2325u64;
+    for &byte in bytes {
+        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
+    }
+    hash
+}
+
+pub fn v3_of(v: [f32; 3]) -> V3 {
+    [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])]
+}
+
+pub fn v3_to_f32(v: V3) -> [f32; 3] {
+    [v[0] as f32, v[1] as f32, v[2] as f32]
+}
+
+pub fn q4_of(q: [f32; 4]) -> Q4 {
+    [
+        f64::from(q[0]),
+        f64::from(q[1]),
+        f64::from(q[2]),
+        f64::from(q[3]),
+    ]
+}
+
+/// A quaternion rounded to `f32` and normalised again in `f32`, so that what the test
+/// hands to the engine is unit length to the last bit an `f32` can give.
+pub fn q4_to_f32(q: Q4) -> [f32; 4] {
+    let r = [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32];
+    let n = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2] + r[3] * r[3]).sqrt();
+    [r[0] / n, r[1] / n, r[2] / n, r[3] / n]
+}
diff --git a/acceptance/tests/support/p03_push.rs b/acceptance/tests/support/p03_push.rs
new file mode 100644
index 0000000..e7ec723
--- /dev/null
+++ b/acceptance/tests/support/p03_push.rs
@@ -0,0 +1,650 @@
+//! Pass rules and models for AT-03-11 (forces and impulses) and AT-03-13 (damping).
+//! Written from Newton's second law for a rigid body and from `docs/spec/MATH.md` 3.5.
+//! Nothing here comes from the engine.
+//!
+//! As in `p03_rigid.rs`: a **pass rule** looks at a result and says yes or no; the
+//! **reference model** does the arithmetic in `f32`, the way an honest engine would, and
+//! the rule must accept it (or the tolerance cannot be met); a **wrong model** must be
+//! rejected. The models added in the plan fix run 3 (`turn_model`, `recentre_model`) do
+//! the arithmetic in `f64` and round every stored number to `f32`, which is what
+//! `docs/DECISIONS.md` D-033 fixes for the engine ("sums of products are computed in
+//! `f64` and rounded once").
+
+use super::mass::Principal;
+use super::num::*;
+use super::rigid::{self, Model, Rotor, Spin};
+
+/// The mass properties a body is said to have: by the engine (what it reports) or by a
+/// model (what it stores). Every number is the exact `f64` of an `f32`.
+#[derive(Clone, Copy, Debug)]
+pub struct Stored {
+    pub mass: f64,
+    /// Centre of mass in body axes.
+    pub center: V3,
+    /// Principal moments about the centre of mass.
+    pub moments: V3,
+    /// The rotation from principal axes to body axes, as a matrix.
+    pub axes: M3,
+}
+
+/// Origin, orientation, velocity of the centre of mass and angular velocity, world axes.
+#[derive(Clone, Copy, Debug)]
+pub struct Pose {
+    pub origin: V3,
+    pub q: Q4,
+    pub v: V3,
+    pub w: V3,
+}
+
+pub fn world_center(stored: &Stored, origin: V3, q: Q4) -> V3 {
+    add(origin, mat_vec(qmat(qnormalize(q)), stored.center))
+}
+
+/// `R Q D^-1 Q^T R^T`: the inverse inertia in world axes.
+pub fn inverse_inertia_world(stored: &Stored, q: Q4) -> M3 {
+    let a = mat_mul(qmat(qnormalize(q)), stored.axes);
+    let d = mat_diag([
+        1.0 / stored.moments[0],
+        1.0 / stored.moments[1],
+        1.0 / stored.moments[2],
+    ]);
+    mat_mul(a, mat_mul(d, mat_t(a)))
+}
+
+fn close(name: &str, i: usize, got: f64, want: f64, term: f64, ulps: f64) -> Result<(), String> {
+    let error = (got - want).abs() / ulp32(term);
+    if error <= ulps {
+        Ok(())
+    } else {
+        Err(format!(
+            "{name}[{i}] is {got:e}, expected {want:e}: off by {error:.2} ulp of the largest term {term:e} (allowed {ulps})"
+        ))
+    }
+}
+
+/// The pass rule of AT-03-11 for one impulse `P` at the world point `point`:
+/// `v' = v + P / m` and `w' = w + I_world^-1 (r x P)`, `r` from the centre of mass.
+///
+/// "The largest term" is, for a component of `v'`, the largest of `|v|`, `|P / m|` and
+/// `|v'|` in that component. For `w'` it is the largest of that component of `w` and
+/// `|P| L / I_min`, where `L` is the largest of `|point|`, `|centre of mass|` and `|r|`:
+/// `r` is a difference of two world positions, so it carries their rounding.
+pub fn impulse_rule(
+    stored: &Stored,
+    before: &Pose,
+    impulse: V3,
+    point: V3,
+    after: (V3, V3),
+    ulps: f64,
+) -> Result<(), String> {
+    let dv = scale(impulse, 1.0 / stored.mass);
+    for i in 0..3 {
+        let want = before.v[i] + dv[i];
+        let term = before.v[i].abs().max(dv[i].abs()).max(want.abs());
+        close("linear velocity", i, after.0[i], want, term, ulps)?;
+    }
+    let x = world_center(stored, before.origin, before.q);
+    let r = sub(point, x);
+    let dw = mat_vec(inverse_inertia_world(stored, before.q), cross(r, impulse));
+    let reach = norm(point).max(norm(x)).max(norm(r));
+    let least = stored.moments[0]
+        .min(stored.moments[1])
+        .min(stored.moments[2]);
+    let size = norm(impulse) * reach / least;
+    for i in 0..3 {
+        let want = before.w[i] + dw[i];
+        close(
+            "angular velocity",
+            i,
+            after.1[i],
+            want,
+            before.w[i].abs().max(size),
+            ulps,
+        )?;
+    }
+    Ok(())
+}
+
+type F3 = [f32; 3];
+type FM = [F3; 3];
+
+fn f3(v: V3) -> F3 {
+    [v[0] as f32, v[1] as f32, v[2] as f32]
+}
+
+fn d3(v: F3) -> V3 {
+    [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])]
+}
+
+fn fm(m: M3) -> FM {
+    [f3(m[0]), f3(m[1]), f3(m[2])]
+}
+
+fn cross32(a: F3, b: F3) -> F3 {
+    [
+        a[1] * b[2] - a[2] * b[1],
+        a[2] * b[0] - a[0] * b[2],
+        a[0] * b[1] - a[1] * b[0],
+    ]
+}
+
+fn mat_vec32(m: &FM, v: F3) -> F3 {
+    let row = |r: &F3| r[0] * v[0] + r[1] * v[1] + r[2] * v[2];
+    [row(&m[0]), row(&m[1]), row(&m[2])]
+}
+
+fn mat_t32(m: &FM) -> FM {
+    [
+        [m[0][0], m[1][0], m[2][0]],
+        [m[0][1], m[1][1], m[2][1]],
+        [m[0][2], m[1][2], m[2][2]],
+    ]
+}
+
+fn mat_mul32(a: &FM, b: &FM) -> FM {
+    let bt = mat_t32(b);
+    [
+        mat_vec32(&bt, a[0]),
+        mat_vec32(&bt, a[1]),
+        mat_vec32(&bt, a[2]),
+    ]
+}
+
+/// The rotation matrix of a unit quaternion, in `f32` arithmetic.
+fn qmat32(q: Q4) -> FM {
+    let (x, y, z, w) = (q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32);
+    [
+        [
+            1.0 - 2.0 * (y * y + z * z),
+            2.0 * (x * y - w * z),
+            2.0 * (x * z + w * y),
+        ],
+        [
+            2.0 * (x * y + w * z),
+            1.0 - 2.0 * (x * x + z * z),
+            2.0 * (y * z - w * x),
+        ],
+        [
+            2.0 * (x * z - w * y),
+            2.0 * (y * z + w * x),
+            1.0 - 2.0 * (x * x + y * y),
+        ],
+    ]
+}
+
+/// The reference model of an impulse: every operation in `f32`. Returns the new linear
+/// and angular velocity.
+pub fn impulse_model_reference(stored: &Stored, before: &Pose, impulse: V3, point: V3) -> (V3, V3) {
+    let (p, at) = (f3(impulse), f3(point));
+    let rot = qmat32(before.q);
+    let c = mat_vec32(&rot, f3(stored.center));
+    let o = f3(before.origin);
+    let x = [o[0] + c[0], o[1] + c[1], o[2] + c[2]];
+    let r = [at[0] - x[0], at[1] - x[1], at[2] - x[2]];
+    let torque = cross32(r, p);
+    let a = mat_mul32(&rot, &fm(stored.axes));
+    let in_axes = mat_vec32(&mat_t32(&a), torque);
+    let m = f3(stored.moments);
+    let dw = mat_vec32(
+        &a,
+        [
+            in_axes[0] * (1.0 / m[0]),
+            in_axes[1] * (1.0 / m[1]),
+            in_axes[2] * (1.0 / m[2]),
+        ],
+    );
+    let inverse_mass = 1.0 / stored.mass as f32;
+    let (v, w) = (f3(before.v), f3(before.w));
+    let v = [
+        v[0] + p[0] * inverse_mass,
+        v[1] + p[1] * inverse_mass,
+        v[2] + p[2] * inverse_mass,
+    ];
+    (d3(v), d3([w[0] + dw[0], w[1] + dw[1], w[2] + dw[2]]))
+}
+
+/// The wrong model of AT-03-11's negative check: `dw = (r x P) / I_scalar`, with the mean
+/// of the three moments as the scalar. Exact arithmetic otherwise.
+pub fn impulse_model_scalar_inertia(
+    stored: &Stored,
+    before: &Pose,
+    impulse: V3,
+    point: V3,
+) -> (V3, V3) {
+    let r = sub(point, world_center(stored, before.origin, before.q));
+    let mean = (stored.moments[0] + stored.moments[1] + stored.moments[2]) / 3.0;
+    let dw = scale(cross(r, impulse), 1.0 / mean);
+    (
+        add(before.v, scale(impulse, 1.0 / stored.mass)),
+        add(before.w, dw),
+    )
+}
+
+/// The wrong model named under "Catches" in AT-03-11: the impulse acts at the centre of
+/// mass, wherever it was applied.
+pub fn impulse_model_at_centre(stored: &Stored, before: &Pose, impulse: V3) -> (V3, V3) {
+    (add(before.v, scale(impulse, 1.0 / stored.mass)), before.w)
+}
+
+/// The pass rule of AT-03-11 for a constant acceleration `a` (a force over the mass, or
+/// gravity times the gravity scale): after `N` substeps, `v = v0 + N h a`. `speeds[k]` is
+/// the velocity after tick `k + 1`. The largest term of a component is the largest of
+/// `|v0|`, `|N h a|` and `|v|` in that component.
+pub fn push_rule(
+    v0: V3,
+    accel: V3,
+    h: f64,
+    substeps: u32,
+    speeds: &[V3],
+    ulps: f64,
+) -> Result<(), String> {
+    for (k, v) in speeds.iter().enumerate() {
+        let n = ((k + 1) * substeps as usize) as f64;
+        for i in 0..3 {
+            let dv = n * h * accel[i];
+            let want = v0[i] + dv;
+            let term = v0[i].abs().max(dv.abs()).max(want.abs());
+            close("velocity", i, v[i], want, term, ulps)
+                .map_err(|why| format!("tick {}: {why}", k + 1))?;
+        }
+    }
+    Ok(())
+}
+
+/// The reference model of a force: `v += h (F / m)` every substep, in `f32`.
+pub fn force_model_reference(
+    v0: V3,
+    force: V3,
+    mass: f64,
+    h: f64,
+    substeps: u32,
+    ticks: u32,
+) -> Vec<V3> {
+    let inverse_mass = 1.0 / mass as f32;
+    let (h, f, mut v) = (h as f32, f3(force), f3(v0));
+    let mut out = Vec::new();
+    for _ in 0..ticks {
+        for _ in 0..substeps {
+            for i in 0..3 {
+                v[i] += h * (f[i] * inverse_mass);
+            }
+        }
+        out.push(d3(v));
+    }
+    out
+}
+
+/// The reference model of gravity with a gravity scale: `v += h (g s)`, in `f32`.
+pub fn gravity_model_reference(
+    v0: V3,
+    g: V3,
+    s: f64,
+    h: f64,
+    substeps: u32,
+    ticks: u32,
+) -> Vec<V3> {
+    let (h, g, s, mut v) = (h as f32, f3(g), s as f32, f3(v0));
+    let mut out = Vec::new();
+    for _ in 0..ticks {
+        for _ in 0..substeps {
+            for i in 0..3 {
+                v[i] += h * (g[i] * s);
+            }
+        }
+        out.push(d3(v));
+    }
+    out
+}
+
+/// The wrong model for the gravity scale: the scale is ignored.
+pub fn gravity_model_unscaled(v0: V3, g: V3, h: f64, substeps: u32, ticks: u32) -> Vec<V3> {
+    (1..=ticks)
+        .map(|k| add(v0, scale(g, f64::from(k * substeps) * h)))
+        .collect()
+}
+
+// ---------------------------------------------------------------- the turning effect
+
+/// `R Q D Q^T R^T`: the inertia about the centre of mass in world axes.
+pub fn inertia_world(stored: &Stored, q: Q4) -> M3 {
+    let a = mat_mul(qmat(qnormalize(q)), stored.axes);
+    mat_mul(a, mat_mul(mat_diag(stored.moments), mat_t(a)))
+}
+
+/// The angular momentum about the centre of mass, in world axes: `I_world w`.
+pub fn angular_momentum(stored: &Stored, q: Q4, w: V3) -> V3 {
+    mat_vec(inertia_world(stored, q), w)
+}
+
+/// What a body is given for one tick: a force at a world point and a torque, both in
+/// world axes. Either may be zero.
+#[derive(Clone, Copy, Debug)]
+pub struct Turn {
+    pub force: V3,
+    pub point: V3,
+    pub torque: V3,
+}
+
+/// The limits of `turn_rule`, in ulp of the largest term: `command`, and `per_substep`
+/// more for every substep of the tick.
+#[derive(Clone, Copy, Debug)]
+pub struct TurnLimits {
+    pub command: f64,
+    pub per_substep: f64,
+}
+
+/// The pass rule for the turning effect of a force at a point and of a torque (second
+/// test review, finding M2; the user's decision of 2026-12-10, `docs/DECISIONS.md`
+/// D-036): over one tick of `N` substeps, with no angular damping,
+///
+/// `L' = L + N h (r x F + T)`
+///
+/// `L = I_world w` is the angular momentum about the centre of mass in world axes, `F`
+/// the force and `T` the torque in world axes, and `r` goes from the centre of mass to the
+/// point of the force at the time of the call. This is Euler's law for a rigid body, and
+/// it holds to rounding for the step of `docs/spec/MATH.md` 3.2 and 3.3 whatever the body
+/// does meanwhile: the kick adds `h I_world^-1 (r x F + T)` to `w`, which is `h (r x F +
+/// T)` to `L`, and the free rotation leaves `L` "exactly unchanged" (`MATH.md` 3.3). The
+/// force and torque sums are kept as one vector each for the tick (`SNAPSHOT.md` 4), so
+/// `r x F` is fixed at the call.
+///
+/// "The largest term" is the largest of `I_max |w|` before and after, `N h |F| L` and
+/// `N h |T|`, where `L` is the largest of `|point|`, `|centre of mass|` and `|r|` (as in
+/// `impulse_rule`: `r` is a difference of two world positions). Returns the largest error
+/// of a component, in ulp of that term.
+pub fn turn_rule(
+    stored: &Stored,
+    before: &Pose,
+    turn: &Turn,
+    h: f64,
+    substeps: u32,
+    after: (Q4, V3),
+    limits: &TurnLimits,
+) -> Result<f64, String> {
+    let x = world_center(stored, before.origin, before.q);
+    let r = sub(turn.point, x);
+    let n = f64::from(substeps);
+    let change = scale(add(cross(r, turn.force), turn.torque), n * h);
+    let l0 = angular_momentum(stored, before.q, before.w);
+    let l1 = angular_momentum(stored, after.0, after.1);
+    let most = stored.moments[0]
+        .max(stored.moments[1])
+        .max(stored.moments[2]);
+    let reach = norm(turn.point).max(norm(x)).max(norm(r));
+    let term = (most * norm(before.w))
+        .max(most * norm(after.1))
+        .max(n * h * norm(turn.force) * reach)
+        .max(n * h * norm(turn.torque));
+    let allowed = limits.command + limits.per_substep * n;
+    let mut worst = 0.0f64;
+    for i in 0..3 {
+        let want = l0[i] + change[i];
+        let error = (l1[i] - want).abs() / ulp32(term);
+        if !within(error, allowed) {
+            return Err(format!(
+                "angular momentum[{i}] is {:e} after the tick, expected {want:e} = {:e} + {substeps} h (r x F + T)[{i}]: \
+                 off by {error:.2} ulp of the largest term {term:e} (allowed {allowed})",
+                l1[i], l0[i]
+            ));
+        }
+        worst = worst.max(error);
+    }
+    Ok(worst)
+}
+
+/// How a model turns a body that is given a force at a point and a torque.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum TurnModel {
+    /// The reference: `MATH.md` 2.4, 3.2 and 3.3 with the state of `SNAPSHOT.md` 4.
+    Reference,
+    /// Wrong: the force acts at the centre of mass wherever it was applied, so there is
+    /// no `r x F` (the review's `fake_ignore_point`).
+    ForceAtCentre,
+    /// Wrong: `r` is taken from the body's origin, not from its centre of mass.
+    ArmFromOrigin,
+    /// Wrong: the inverse principal moments multiply the world torque as it stands, with
+    /// no rotation into the principal axes and back (the review's
+    /// `fake_torque_wrong_frame`).
+    TorqueUnrotated,
+    /// Wrong: the torque given to `apply_torque` is read as a vector in the body's axes.
+    TorqueInBodyAxes,
+}
+
+/// The state after one tick of a body that was given `turn`, by `model`.
+///
+/// The arithmetic of a step is done in `f64` and every stored number is an `f32`, as
+/// `docs/DECISIONS.md` D-033 has it for the engine: the centre of mass, the torque sum,
+/// the inverse principal moments (`SNAPSHOT.md` 4), and the orientation and the angular
+/// velocity after every substep. `stored` holds the body's mass properties as `f32`
+/// values. The free rotation is `rigid::step` with the splitting of `MATH.md` 3.3.
+pub fn turn_model(
+    stored: &Stored,
+    before: &Pose,
+    turn: &Turn,
+    h: f64,
+    substeps: u32,
+    model: TurnModel,
+) -> (Q4, V3) {
+    let r32 = |v: V3| d3(f3(v));
+    let q0 = qnormalize(before.q);
+    let center = r32(world_center(stored, before.origin, before.q));
+    let arm = match model {
+        TurnModel::ForceAtCentre => [0.0; 3],
+        TurnModel::ArmFromOrigin => sub(turn.point, before.origin),
+        _ => sub(turn.point, center),
+    };
+    let given = match model {
+        TurnModel::TorqueInBodyAxes => mat_vec(qmat(q0), turn.torque),
+        _ => turn.torque,
+    };
+    let torque = r32(add(cross(arm, turn.force), given));
+    let inverse = r32([
+        1.0 / stored.moments[0],
+        1.0 / stored.moments[1],
+        1.0 / stored.moments[2],
+    ]);
+    // The inertia in body axes, from what is stored: Q D Q^T.
+    let body_inertia = mat_mul(
+        stored.axes,
+        mat_mul(
+            mat_diag([1.0 / inverse[0], 1.0 / inverse[1], 1.0 / inverse[2]]),
+            mat_t(stored.axes),
+        ),
+    );
+    let rotor = Rotor::new(body_inertia, h, substeps);
+    let mut s = rigid::stored_f32(Spin { q: q0, w: before.w });
+    for _ in 0..substeps {
+        let kick = if model == TurnModel::TorqueUnrotated {
+            [
+                torque[0] * inverse[0],
+                torque[1] * inverse[1],
+                torque[2] * inverse[2],
+            ]
+        } else {
+            let a = mat_mul(qmat(qnormalize(s.q)), stored.axes);
+            let in_axes = mat_vec(mat_t(a), torque);
+            mat_vec(
+                a,
+                [
+                    in_axes[0] * inverse[0],
+                    in_axes[1] * inverse[1],
+                    in_axes[2] * inverse[2],
+                ],
+            )
+        };
+        s.w = add(s.w, scale(kick, h));
+        s = rigid::stored_f32(rigid::step(&rotor, s, Model::Splitting));
+    }
+    (s.q, s.w)
+}
+
+// ---------------------------------------------------------------- a part attached or removed
+
+/// The pass rule for a moving body whose centre of mass changes place in the body because
+/// a shape is attached or removed (`docs/spec/ARCHITECTURE.md` 6; second test review,
+/// findings m1 and m2): "The origin stays where it is, and the body keeps moving as it
+/// did: the velocity of the new centre of mass is `v + w x (x_com_new - x_com_old)`", with
+/// `x_com_new - x_com_old = R(q) (c_new - c_old)` for the centres `c` in the body's frame.
+/// Every point of the body keeps its velocity, so the rotation and the angular velocity
+/// are the same bits before and after.
+///
+/// - Velocity: within `ulps` of the largest term, which is the largest of `|v|` and
+///   `|w| L`; `L` is the largest of `|x_com_old|`, `|x_com_new|` and their distance. An
+///   engine that stores the centre of mass in world axes (`SNAPSHOT.md` 4) takes the
+///   shift as a difference of two world positions, so it carries their rounding, as `r`
+///   does in `impulse_rule`.
+/// - Origin: every component within `origin_ulps` of the largest of `|origin|`,
+///   `|x_com_old|` and `|x_com_new|`. The origin is not stored; it is `x_com - R(q) c`
+///   (`ARCHITECTURE.md` 6), so what is reported before and after comes from two stored
+///   centres of mass, each rounded once, and is rounded once more each time.
+///
+/// Returns the largest errors: of the velocity and of the origin, each in its own ulp.
+pub fn recentre_rule(
+    before: &Pose,
+    c_old: V3,
+    c_new: V3,
+    after: &Pose,
+    ulps: f64,
+    origin_ulps: f64,
+) -> Result<(f64, f64), String> {
+    if after.q != before.q || after.w != before.w {
+        return Err(format!(
+            "the rotation or the angular velocity changed: {:?}, {:?} before and {:?}, {:?} after",
+            before.q, before.w, after.q, after.w
+        ));
+    }
+    let r = qmat(qnormalize(before.q));
+    let (x_old, x_new) = (
+        add(before.origin, mat_vec(r, c_old)),
+        add(before.origin, mat_vec(r, c_new)),
+    );
+    let shift = sub(x_new, x_old);
+    let want = add(before.v, cross(before.w, shift));
+    let reach = norm(x_old).max(norm(x_new)).max(norm(shift));
+    let term = norm(before.v).max(norm(before.w) * reach);
+    let size = norm(before.origin).max(norm(x_old)).max(norm(x_new));
+    let (mut worst_v, mut worst_o) = (0.0f64, 0.0f64);
+    for i in 0..3 {
+        close("linear velocity", i, after.v[i], want[i], term, ulps)?;
+        close(
+            "origin",
+            i,
+            after.origin[i],
+            before.origin[i],
+            size,
+            origin_ulps,
+        )?;
+        worst_v = worst_v.max((after.v[i] - want[i]).abs() / ulp32(term));
+        worst_o = worst_o.max((after.origin[i] - before.origin[i]).abs() / ulp32(size));
+    }
+    Ok((worst_v, worst_o))
+}
+
+/// What a model does with the velocity when the centre of mass changes place in the body.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum RecentreModel {
+    /// The reference: `v + w x (x_com_new - x_com_old)`.
+    Reference,
+    /// Wrong: the number stored as the velocity is kept, so it becomes the velocity of
+    /// another point of the body and the body's motion changes.
+    VelocityKept,
+    /// Wrong: the shift is taken from the new centre to the old.
+    ShiftReversed,
+    /// Wrong: the centre of mass stays where it was in the world, so the origin moves.
+    CentreKept,
+}
+
+/// The body before and after its centre of mass moves from `c_old` to `c_new` in the body's
+/// frame, by `model`, as an engine reports them that stores the centre of mass in world
+/// axes as `f32` (`SNAPSHOT.md` 4) and computes in `f64` (D-033). `start` holds the origin
+/// the body was created at.
+pub fn recentre_model(start: &Pose, c_old: V3, c_new: V3, model: RecentreModel) -> (Pose, Pose) {
+    let r32 = |v: V3| d3(f3(v));
+    let r = qmat(qnormalize(start.q));
+    let x_old = r32(add(start.origin, mat_vec(r, c_old)));
+    let before = Pose {
+        origin: r32(sub(x_old, mat_vec(r, c_old))),
+        ..*start
+    };
+    let origin = sub(x_old, mat_vec(r, c_old));
+    let x_new = if model == RecentreModel::CentreKept {
+        x_old
+    } else {
+        r32(add(origin, mat_vec(r, c_new)))
+    };
+    let shift = sub(add(origin, mat_vec(r, c_new)), x_old);
+    let v = match model {
+        RecentreModel::VelocityKept => start.v,
+        RecentreModel::ShiftReversed => r32(sub(start.v, cross(start.w, shift))),
+        _ => r32(add(start.v, cross(start.w, shift))),
+    };
+    let after = Pose {
+        origin: r32(sub(x_new, mat_vec(r, c_new))),
+        v,
+        ..*start
+    };
+    (before, after)
+}
+
+/// Mass properties as the rules of this file take them: the principal axes as a matrix.
+pub fn stored_of(p: &Principal) -> Stored {
+    let a = p.axes;
+    Stored {
+        mass: p.mass,
+        center: p.center,
+        moments: p.moments,
+        axes: [
+            [a[0][0], a[1][0], a[2][0]],
+            [a[0][1], a[1][1], a[2][1]],
+            [a[0][2], a[1][2], a[2][2]],
+        ],
+    }
+}
+
+/// The pass rule of AT-03-13: after `N` substeps `v = v0 / (1 + h c)^N`, within
+/// `ulps_per_step` ulp of the speed `|v0|` for every step taken.
+pub fn damping_rule(
+    v0: V3,
+    c: f64,
+    h: f64,
+    substeps: u32,
+    speeds: &[V3],
+    ulps_per_step: f64,
+) -> Result<(), String> {
+    let unit = ulp32(norm(v0));
+    for (k, v) in speeds.iter().enumerate() {
+        let n = (k + 1) * substeps as usize;
+        let want = scale(v0, (1.0 + h * c).powi(-(n as i32)));
+        let allowed = ulps_per_step * n as f64 * unit;
+        let error = max_abs(sub(*v, want));
+        if !within(error, allowed) {
+            return Err(format!(
+                "tick {} ({n} steps): velocity {v:?}, expected {want:?}, off by {:.2} ulp of |v0| per step (allowed {ulps_per_step})",
+                k + 1,
+                error / (n as f64 * unit)
+            ));
+        }
+    }
+    Ok(())
+}
+
+/// The reference model of `MATH.md` 3.5: `v <- v / (1 + h c)` every substep, in `f32`.
+pub fn damping_model_reference(v0: V3, c: f64, h: f64, substeps: u32, ticks: u32) -> Vec<V3> {
+    let (h, c, mut v) = (h as f32, c as f32, f3(v0));
+    let mut out = Vec::new();
+    for _ in 0..ticks {
+        for _ in 0..substeps {
+            let divisor = 1.0 + h * c;
+            v = [v[0] / divisor, v[1] / divisor, v[2] / divisor];
+        }
+        out.push(d3(v));
+    }
+    out
+}
+
+/// The wrong model of AT-03-13's negative check: `v0 (1 - h c)^N`.
+pub fn damping_model_explicit(v0: V3, c: f64, h: f64, substeps: u32, ticks: u32) -> Vec<V3> {
+    (1..=ticks)
+        .map(|k| scale(v0, (1.0 - h * c).powi((k * substeps) as i32)))
+        .collect()
+}
diff --git a/acceptance/tests/support/p03_rigid.rs b/acceptance/tests/support/p03_rigid.rs
new file mode 100644
index 0000000..7551a0c
--- /dev/null
+++ b/acceptance/tests/support/p03_rigid.rs
@@ -0,0 +1,653 @@
+//! Oracles and models for the motion tests (AT-03-01, 04, 05, 06). `f64`, written from
+//! `docs/spec/MATH.md` 3. Nothing here comes from the engine.
+//!
+//! Three kinds of thing live here, and the tests keep them apart:
+//! - **closed forms** that give the expected value (free fall, the flip interval);
+//! - **pass rules**: functions that look at a trajectory and say yes or no. The engine's
+//!   trajectory and every model's trajectory go through the same function;
+//! - **models**: a reference model of the rule in `MATH.md` (the pass rule must accept it,
+//!   or the tolerance cannot be met) and deliberately wrong models (the pass rule must
+//!   reject them: the N-oracle checks of `docs/spec/ACCEPTANCE.md` section 1).
+
+use super::num::*;
+
+// ---------------------------------------------------------------- free fall (AT-03-01)
+
+/// One free-fall case. Every number is the exact `f64` of the `f32` the engine is given.
+#[derive(Clone, Copy, Debug)]
+pub struct FallCase {
+    pub g: f64,
+    pub v0: f64,
+    pub y0: f64,
+    /// The substep the engine steps with.
+    pub h: f64,
+    pub substeps: u32,
+    pub ticks: u32,
+}
+
+/// What the test knows after one tick.
+#[derive(Clone, Copy, Debug)]
+pub struct FallRow {
+    /// Substeps taken so far.
+    pub n: u64,
+    /// `y0 + v0 N h - g h^2 N (N + 1) / 2` (`MATH.md` 3.1).
+    pub y: f64,
+    /// `(N + 1) ulp(Ymax) + h N^2 ulp(Vmax)`, with the largest sizes on the path so far.
+    pub bound: f64,
+    /// `g h^2 N`: how far explicit Euler is from the formula.
+    pub euler_gap: f64,
+}
+
+pub fn fall_table(c: &FallCase) -> Vec<FallRow> {
+    let total = u64::from(c.ticks) * u64::from(c.substeps);
+    let (mut y_max, mut v_max) = (c.y0.abs(), c.v0.abs());
+    let mut rows = Vec::with_capacity(c.ticks as usize);
+    for n in 1..=total {
+        let nf = n as f64;
+        let y = c.y0 + c.v0 * nf * c.h - c.g * c.h * c.h * nf * (nf + 1.0) / 2.0;
+        let v = c.v0 - c.g * c.h * nf;
+        y_max = y_max.max(y.abs());
+        v_max = v_max.max(v.abs());
+        if n % u64::from(c.substeps) == 0 {
+            let bound = (nf + 1.0) * ulp32(y_max) + c.h * nf * nf * ulp32(v_max);
+            rows.push(FallRow {
+                n,
+                y,
+                bound,
+                euler_gap: c.g * c.h * c.h * nf,
+            });
+        }
+    }
+    rows
+}
+
+/// A case is resolving if after some tick explicit Euler is more than twice the bound
+/// away from the formula (AT-03-01).
+pub fn fall_resolving(table: &[FallRow]) -> bool {
+    table.iter().any(|row| row.euler_gap > 2.0 * row.bound)
+}
+
+/// The pass rule of AT-03-01: after every tick the height is within the bound.
+pub fn fall_rule(table: &[FallRow], heights: &[f64]) -> Result<(), String> {
+    if heights.len() != table.len() {
+        return Err(format!(
+            "{} heights for {} ticks",
+            heights.len(),
+            table.len()
+        ));
+    }
+    for (tick, (row, y)) in table.iter().zip(heights).enumerate() {
+        if !within((y - row.y).abs(), row.bound) {
+            return Err(format!(
+                "tick {}: y = {y}, formula {}, off by {:e} m, bound {:e} m",
+                tick + 1,
+                row.y,
+                (y - row.y).abs(),
+                row.bound
+            ));
+        }
+    }
+    Ok(())
+}
+
+/// Semi-implicit Euler in `f32`, the way `MATH.md` 3.1 writes it: the reference model.
+pub fn fall_model_reference(c: &FallCase) -> Vec<f64> {
+    let (g, h) = (c.g as f32, c.h as f32);
+    let (mut y, mut v) = (c.y0 as f32, c.v0 as f32);
+    let mut out = Vec::new();
+    for _ in 0..c.ticks {
+        for _ in 0..c.substeps {
+            v += h * -g;
+            y += h * v;
+        }
+        out.push(f64::from(y));
+    }
+    out
+}
+
+/// Explicit Euler (the position moves with the old velocity): the wrong model.
+pub fn fall_model_explicit(c: &FallCase) -> Vec<f64> {
+    let (g, h) = (c.g as f32, c.h as f32);
+    let (mut y, mut v) = (c.y0 as f32, c.v0 as f32);
+    let mut out = Vec::new();
+    for _ in 0..c.ticks {
+        for _ in 0..c.substeps {
+            y += h * v;
+            v += h * -g;
+        }
+        out.push(f64::from(y));
+    }
+    out
+}
+
+// ---------------------------------------------------------------- free rotation
+
+/// A free body: its inertia about the centre of mass in body axes, the principal moments
+/// (ascending) and unit principal axes in body axes, and the step.
+#[derive(Clone, Copy, Debug)]
+pub struct Rotor {
+    pub inertia: M3,
+    pub moments: V3,
+    pub axes: [V3; 3],
+    /// The substep, the exact `f64` of the engine's `f32`.
+    pub h: f64,
+    pub substeps: u32,
+}
+
+/// Orientation (body axes to world axes) and world angular velocity.
+#[derive(Clone, Copy, Debug)]
+pub struct Spin {
+    pub q: Q4,
+    pub w: V3,
+}
+
+impl Rotor {
+    pub fn new(inertia: M3, h: f64, substeps: u32) -> Rotor {
+        let (moments, mut axes) = sym_eigen(inertia);
+        // A right-handed triad.
+        if dot(cross(axes[0], axes[1]), axes[2]) < 0.0 {
+            axes[2] = scale(axes[2], -1.0);
+        }
+        Rotor {
+            inertia,
+            moments,
+            axes,
+            h,
+            substeps,
+        }
+    }
+
+    /// The angular velocity along the three principal axes.
+    pub fn rates(&self, s: &Spin) -> V3 {
+        let w_body = mat_vec(mat_t(qmat(s.q)), s.w);
+        [
+            dot(self.axes[0], w_body),
+            dot(self.axes[1], w_body),
+            dot(self.axes[2], w_body),
+        ]
+    }
+
+    /// World angular velocity from the principal components of the angular momentum.
+    fn spin_from(&self, q: Q4, p: V3) -> Spin {
+        let mut w_body = [0.0; 3];
+        for i in 0..3 {
+            w_body = add(w_body, scale(self.axes[i], p[i] / self.moments[i]));
+        }
+        Spin {
+            q,
+            w: mat_vec(qmat(q), w_body),
+        }
+    }
+
+    fn momentum_principal(&self, s: &Spin) -> V3 {
+        let r = self.rates(s);
+        [
+            self.moments[0] * r[0],
+            self.moments[1] * r[1],
+            self.moments[2] * r[2],
+        ]
+    }
+
+    /// Rotational energy `w . I w / 2`, from the tensor (no principal axes involved).
+    pub fn energy(&self, s: &Spin) -> f64 {
+        0.5 * dot(s.w, self.momentum_world(s))
+    }
+
+    /// World angular momentum `R I R^T w`.
+    pub fn momentum_world(&self, s: &Spin) -> V3 {
+        let r = qmat(s.q);
+        mat_vec(r, mat_vec(self.inertia, mat_vec(mat_t(r), s.w)))
+    }
+
+    pub fn equal_moments(&self) -> bool {
+        (self.moments[2] - self.moments[0]).abs() <= 1e-9 * self.moments[2]
+    }
+}
+
+/// Complete elliptic integral of the first kind, parameter `m = k^2`, by the
+/// arithmetic-geometric mean: `K(m) = pi / (2 agm(1, sqrt(1 - m)))` (Abramowitz and
+/// Stegun, "Handbook of Mathematical Functions", 17.6).
+pub fn elliptic_k(m: f64) -> f64 {
+    let (mut a, mut b) = (1.0, (1.0 - m).sqrt());
+    for _ in 0..60 {
+        (a, b) = ((a + b) / 2.0, (a * b).sqrt());
+    }
+    std::f64::consts::PI / (2.0 * a)
+}
+
+/// The time between two sign changes of the middle-axis angular velocity: half a period
+/// (`MATH.md` 3.4; Landau and Lifshitz, "Mechanics", section 37). `moments` ascending and
+/// distinct, `rates` along the principal axes.
+pub fn flip_interval(moments: V3, rates: V3) -> f64 {
+    let [i1, i2, i3] = moments;
+    let l2: f64 = (0..3).map(|i| (moments[i] * rates[i]).powi(2)).sum();
+    let e2: f64 = (0..3).map(|i| moments[i] * rates[i] * rates[i]).sum();
+    let period = if l2 > e2 * i2 {
+        let m = (i2 - i1) * (e2 * i3 - l2) / ((i3 - i2) * (l2 - e2 * i1));
+        4.0 * elliptic_k(m) * (i1 * i2 * i3 / ((i3 - i2) * (l2 - e2 * i1))).sqrt()
+    } else {
+        let m = (i3 - i2) * (l2 - e2 * i1) / ((i2 - i1) * (e2 * i3 - l2));
+        4.0 * elliptic_k(m) * (i1 * i2 * i3 / ((i2 - i1) * (e2 * i3 - l2))).sqrt()
+    };
+    period / 2.0
+}
+
+/// Euler's equations in principal axes, `I w_dot = (I w) x w`, by classical Runge-Kutta
+/// with step `dt`. Returns the times at which the middle rate changes sign. The second
+/// oracle for the flip interval (`ACCEPTANCE.md` section 1, "Reference integrators").
+pub fn rk4_flip_times(moments: V3, rates: V3, t_end: f64, dt: f64) -> Vec<f64> {
+    let rhs = |w: V3| {
+        let t = cross([moments[0] * w[0], moments[1] * w[1], moments[2] * w[2]], w);
+        [t[0] / moments[0], t[1] / moments[1], t[2] / moments[2]]
+    };
+    let (mut w, mut t, mut flips) = (rates, 0.0, Vec::new());
+    while t < t_end {
+        let k1 = rhs(w);
+        let k2 = rhs(add(w, scale(k1, dt / 2.0)));
+        let k3 = rhs(add(w, scale(k2, dt / 2.0)));
+        let k4 = rhs(add(w, scale(k3, dt)));
+        let next = add(
+            w,
+            scale(
+                add(add(k1, scale(k2, 2.0)), add(scale(k3, 2.0), k4)),
+                dt / 6.0,
+            ),
+        );
+        if w[1] * next[1] < 0.0 {
+            flips.push(t + dt * w[1] / (w[1] - next[1]));
+        }
+        (w, t) = (next, t + dt);
+    }
+    flips
+}
+
+/// The update rules a trajectory can be made with.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum Model {
+    /// `MATH.md` 3.3: five rational turns about the principal axes; one turn about `w` for
+    /// three equal moments. The reference.
+    Splitting,
+    /// The first text of `MATH.md` 3.3: the turns are about the body's axes, not its
+    /// principal axes. Wrong when the two differ (review finding R9).
+    SplittingBodyAxes,
+    /// Explicit Euler on the gyroscopic term, then the exact turn by the new velocity.
+    ExplicitEuler,
+    /// Implicit Euler with one Newton step (E. Catto, "Physics for Game Programmers:
+    /// Numerical Methods", GDC 2015), then the exact turn. `MATH.md` 3.3 gives the formula.
+    ImplicitOneNewton,
+    /// The angular velocity never changes: no gyroscopic term at all.
+    ConstantVelocity,
+    /// `q += h/2 (w, 0) q` and no normalisation.
+    FirstOrderNoNormalise,
+    /// The body turns by half the angle each step.
+    HalfAngle,
+    /// `q += h/2 q (w, 0)`, normalised: the body-frame form of the derivative, used with a
+    /// world-frame angular velocity (`MATH.md` 2.3 says why that is wrong).
+    RightMultiplied,
+}
+
+fn solve3(m: M3, b: V3) -> V3 {
+    let det = |a: M3| dot(a[0], cross(a[1], a[2]));
+    let d = det(m);
+    let mut out = [0.0; 3];
+    for k in 0..3 {
+        let mut mk = m;
+        for row in 0..3 {
+            mk[row][k] = b[row];
+        }
+        out[k] = det(mk) / d;
+    }
+    out
+}
+
+fn skew(v: V3) -> M3 {
+    [[0.0, -v[2], v[1]], [v[2], 0.0, -v[0]], [-v[1], v[0], 0.0]]
+}
+
+/// One substep of free rotation.
+pub fn step(rotor: &Rotor, s: Spin, model: Model) -> Spin {
+    let h = rotor.h;
+    let turn_world = |q: Q4, w: V3, time: f64| qnormalize(qmul(qexp(scale(w, time)), q));
+    match model {
+        Model::Splitting | Model::SplittingBodyAxes => {
+            if model == Model::Splitting && rotor.equal_moments() {
+                let t = scale(s.w, h / 2.0);
+                let turned = qmul([t[0], t[1], t[2], 1.0], s.q);
+                return Spin {
+                    q: qnormalize(turned),
+                    w: s.w,
+                };
+            }
+            let mut p = rotor.momentum_principal(&s);
+            let mut q = s.q;
+            for (i, part) in [(0usize, 0.5), (1, 0.5), (2, 1.0), (1, 0.5), (0, 0.5)] {
+                let t = part * h * p[i] / rotor.moments[i] / 2.0;
+                let (cos, sin) = ((1.0 - t * t) / (1.0 + t * t), 2.0 * t / (1.0 + t * t));
+                // P turns about axis i by minus the angle.
+                let (j, k) = ((i + 1) % 3, (i + 2) % 3);
+                (p[j], p[k]) = (p[j] * cos + p[k] * sin, -p[j] * sin + p[k] * cos);
+                // The body turns by plus the angle about its own principal axis i.
+                let axis = if model == Model::Splitting {
+                    rotor.axes[i]
+                } else {
+                    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]][i]
+                };
+                let n = (1.0 + t * t).sqrt();
+                q = qmul(
+                    q,
+                    [t * axis[0] / n, t * axis[1] / n, t * axis[2] / n, 1.0 / n],
+                );
+            }
+            rotor.spin_from(qnormalize(q), p)
+        }
+        Model::ExplicitEuler => {
+            let r = rotor.rates(&s);
+            let m = rotor.moments;
+            let torque = cross([m[0] * r[0], m[1] * r[1], m[2] * r[2]], r);
+            let r2 = [
+                r[0] + h * torque[0] / m[0],
+                r[1] + h * torque[1] / m[1],
+                r[2] + h * torque[2] / m[2],
+            ];
+            // A turn about `w` leaves `w` where it is, so the world velocity is `next.w`.
+            let next = rotor.spin_from(s.q, [m[0] * r2[0], m[1] * r2[1], m[2] * r2[2]]);
+            Spin {
+                q: turn_world(s.q, next.w, h),
+                w: next.w,
+            }
+        }
+        Model::ImplicitOneNewton => {
+            // f = h w x (I w); J = I + h (skew(w) I - skew(I w)); w <- w - J^-1 f.
+            let r = rotor.rates(&s);
+            let m = rotor.moments;
+            let lw = [m[0] * r[0], m[1] * r[1], m[2] * r[2]];
+            let f = scale(cross(r, lw), h);
+            let (sw, sl) = (skew(r), skew(lw));
+            let mut jac = [[0.0; 3]; 3];
+            for row in 0..3 {
+                for col in 0..3 {
+                    jac[row][col] = if row == col { m[col] } else { 0.0 }
+                        + h * (sw[row][col] * m[col] - sl[row][col]);
+                }
+            }
+            let r2 = sub(r, solve3(jac, f));
+            let next = rotor.spin_from(s.q, [m[0] * r2[0], m[1] * r2[1], m[2] * r2[2]]);
+            Spin {
+                q: turn_world(s.q, next.w, h),
+                w: next.w,
+            }
+        }
+        Model::ConstantVelocity => Spin {
+            q: turn_world(s.q, s.w, h),
+            w: s.w,
+        },
+        Model::FirstOrderNoNormalise => {
+            let d = qmul([s.w[0], s.w[1], s.w[2], 0.0], s.q);
+            let q = [
+                s.q[0] + 0.5 * h * d[0],
+                s.q[1] + 0.5 * h * d[1],
+                s.q[2] + 0.5 * h * d[2],
+                s.q[3] + 0.5 * h * d[3],
+            ];
+            Spin { q, w: s.w }
+        }
+        Model::HalfAngle => Spin {
+            q: turn_world(s.q, s.w, h / 2.0),
+            w: s.w,
+        },
+        Model::RightMultiplied => {
+            let d = qmul(s.q, [s.w[0], s.w[1], s.w[2], 0.0]);
+            let q = qnormalize([
+                s.q[0] + 0.5 * h * d[0],
+                s.q[1] + 0.5 * h * d[1],
+                s.q[2] + 0.5 * h * d[2],
+                s.q[3] + 0.5 * h * d[3],
+            ]);
+            Spin { q, w: s.w }
+        }
+    }
+}
+
+/// The limits of the world-level part of AT-03-03: "a rotation about a non-principal axis
+/// moves a body point at `w x r`".
+#[derive(Clone, Copy, Debug)]
+pub struct PointSpeedLimits {
+    /// The share of `|w x r|` allowed for each unit of `|w| h`: the chord of the turn
+    /// against its tangent.
+    pub share_per_wh: f64,
+    /// The multiple of `h |w_dot| |r|` allowed: the angular velocity of a body with unequal
+    /// moments changes during the step.
+    pub share_per_wdot_h: f64,
+    /// The rounding of the stored orientation: this many ulp of `|r|`, over `h`.
+    pub rounding_ulp: f64,
+}
+
+/// The size of the angular acceleration of a free body: Euler's equations in principal
+/// axes, `I w_dot = (I w) x w` (the same right-hand side as `rk4_flip_times`). A rotation
+/// does not change the size, so this is also its size in world axes.
+pub fn free_angular_acceleration(rotor: &Rotor, s: &Spin) -> f64 {
+    let (r, m) = (rotor.rates(s), rotor.moments);
+    let t = cross([m[0] * r[0], m[1] * r[1], m[2] * r[2]], r);
+    norm([t[0] / m[0], t[1] / m[1], t[2] / m[2]])
+}
+
+/// The pass rule of the world-level part of AT-03-03. Over one substep from the
+/// orientation `before.q` with the world angular velocity `before.w` to the orientation
+/// `after`, the body point `p` (body axes, from the centre of mass) moves at `w x r`:
+///
+/// `|(r1 - r0) / h - w x r0| <= a |w| h |w x r0| + b h |w_dot| |p| + c ulp(|p|) / h`
+///
+/// with `a`, `b` and `c` the three limits. The engine's orientations and every model's go
+/// through this function.
+pub fn body_point_rule(
+    rotor: &Rotor,
+    before: &Spin,
+    after: Q4,
+    p: V3,
+    limits: &PointSpeedLimits,
+) -> Result<(), String> {
+    let h = rotor.h;
+    let r0 = qrot(qnormalize(before.q), p);
+    let r1 = qrot(qnormalize(after), p);
+    let speed = scale(sub(r1, r0), 1.0 / h);
+    let want = cross(before.w, r0);
+    let allowed = limits.share_per_wh * norm(before.w) * h * norm(want)
+        + limits.share_per_wdot_h * h * free_angular_acceleration(rotor, before) * norm(p)
+        + limits.rounding_ulp * ulp32(norm(p)) / h;
+    let error = norm(sub(speed, want));
+    if within(error, allowed) {
+        Ok(())
+    } else {
+        Err(format!(
+            "the body point {p:?} moves at {speed:?}, w x r = {want:?}, off by {error:e} m/s (allowed {allowed:e})"
+        ))
+    }
+}
+
+/// The state after every tick, `ticks` of them.
+pub fn run(rotor: &Rotor, start: Spin, ticks: usize, model: Model) -> Vec<Spin> {
+    let mut s = start;
+    let mut out = Vec::with_capacity(ticks);
+    for _ in 0..ticks {
+        for _ in 0..rotor.substeps {
+            s = step(rotor, s, model);
+        }
+        out.push(s);
+    }
+    out
+}
+
+/// A state as an engine keeps it: every component rounded to the nearest `f32`
+/// (`docs/spec/SNAPSHOT.md` 4 stores the orientation and the angular velocity as `f32`).
+pub fn stored_f32(s: Spin) -> Spin {
+    Spin {
+        q: s.q.map(|x| f64::from(x as f32)),
+        w: s.w.map(|x| f64::from(x as f32)),
+    }
+}
+
+/// As `run`, with the state rounded to `f32` at the start and after every substep: the
+/// arithmetic of a step in `f64`, the state between steps in `f32`. No engine whose state
+/// is `f32` can do better than this, so a rule for the engine must accept it (second test
+/// review, finding B1: the model of `run` keeps `f64` between steps, and a rule that only
+/// that model can meet fails every honest engine).
+pub fn run_stored_f32(rotor: &Rotor, start: Spin, ticks: usize, model: Model) -> Vec<Spin> {
+    let mut s = stored_f32(start);
+    let mut out = Vec::with_capacity(ticks);
+    for _ in 0..ticks {
+        for _ in 0..rotor.substeps {
+            s = stored_f32(step(rotor, s, model));
+        }
+        out.push(s);
+    }
+    out
+}
+
+/// The times at which the middle-axis rate changes sign, by linear interpolation between
+/// ticks. `states[k]` is the state after tick `k + 1`.
+pub fn flip_times(rotor: &Rotor, start: &Spin, states: &[Spin]) -> Vec<f64> {
+    let tick = rotor.h * f64::from(rotor.substeps);
+    let mut before = rotor.rates(start)[1];
+    let mut flips = Vec::new();
+    for (k, s) in states.iter().enumerate() {
+        let after = rotor.rates(s)[1];
+        if before * after < 0.0 {
+            flips.push((k as f64 + before / (before - after)) * tick);
+        }
+        before = after;
+    }
+    flips
+}
+
+/// The pass rule of AT-03-04: the middle-axis rate changes sign at least `intervals + 1`
+/// times, and each of the first `intervals` times between sign changes is the closed form
+/// within `tol`. AT-03-04 asks for four intervals. Returns the largest error.
+pub fn flip_rule(
+    rotor: &Rotor,
+    start: &Spin,
+    states: &[Spin],
+    tol: f64,
+    intervals: usize,
+) -> Result<f64, String> {
+    let want = flip_interval(rotor.moments, rotor.rates(start));
+    let flips = flip_times(rotor, start, states);
+    if flips.len() < intervals + 1 {
+        return Err(format!(
+            "{} sign changes of the middle-axis rate; {} are needed",
+            flips.len(),
+            intervals + 1
+        ));
+    }
+    let mut worst: f64 = 0.0;
+    for k in 0..intervals {
+        let error = ((flips[k + 1] - flips[k]) - want).abs() / want;
+        worst = worst.max(error);
+        if !within(error, tol) {
+            return Err(format!(
+                "interval {} is {} s, closed form {want} s, off by {:.4}% (allowed {:.2}%)",
+                k + 1,
+                flips[k + 1] - flips[k],
+                100.0 * error,
+                100.0 * tol
+            ));
+        }
+    }
+    Ok(worst)
+}
+
+/// The limits of AT-03-05.
+#[derive(Clone, Copy, Debug)]
+pub struct ConservationLimits {
+    pub energy: f64,
+    pub momentum_size: f64,
+    pub momentum_angle: f64,
+}
+
+/// The pass rule of AT-03-05: at every tick the energy, the size of the world angular
+/// momentum and its direction are within the limits of their starting values.
+pub fn conservation_rule(
+    rotor: &Rotor,
+    start: &Spin,
+    states: &[Spin],
+    limits: &ConservationLimits,
+) -> Result<(), String> {
+    let e0 = rotor.energy(start);
+    let l0 = rotor.momentum_world(start);
+    for (k, s) in states.iter().enumerate() {
+        let e = rotor.energy(s);
+        if !within((e / e0 - 1.0).abs(), limits.energy) {
+            return Err(format!(
+                "tick {}: energy changed by {:.4}%",
+                k + 1,
+                100.0 * (e / e0 - 1.0)
+            ));
+        }
+        let l = rotor.momentum_world(s);
+        if !within((norm(l) / norm(l0) - 1.0).abs(), limits.momentum_size) {
+            return Err(format!(
+                "tick {}: size of the angular momentum changed by {:.4}%",
+                k + 1,
+                100.0 * (norm(l) / norm(l0) - 1.0)
+            ));
+        }
+        let angle = norm(cross(l, l0)).atan2(dot(l, l0));
+        if !within(angle, limits.momentum_angle) {
+            return Err(format!(
+                "tick {}: the angular momentum turned by {:.4} degrees",
+                k + 1,
+                angle.to_degrees()
+            ));
+        }
+    }
+    Ok(())
+}
+
+/// The limits of AT-03-06.
+#[derive(Clone, Copy, Debug)]
+pub struct OrientationLimits {
+    pub length: f64,
+    pub angle_share: f64,
+    pub angle_floor: f64,
+}
+
+/// The pass rule of AT-03-06 for a body with three equal moments and angular velocity
+/// `w`: every stored quaternion has length 1 within `limits.length`, and the rotation
+/// turned so far, summed tick by tick as a rotation vector so that whole turns are
+/// counted, differs from `w t` by at most `angle_share (|w| h)^2` of the angle `|w| t`
+/// plus `angle_floor`.
+pub fn orientation_rule(
+    w: V3,
+    h: f64,
+    substeps: u32,
+    start: Q4,
+    orientations: &[Q4],
+    limits: &OrientationLimits,
+) -> Result<(), String> {
+    let (length_tol, angle_share, angle_floor) =
+        (limits.length, limits.angle_share, limits.angle_floor);
+    let mut turned = [0.0; 3];
+    let mut before = start;
+    for (k, q) in orientations.iter().enumerate() {
+        if !within((qlen(*q) - 1.0).abs(), length_tol) {
+            return Err(format!("tick {}: quaternion length {}", k + 1, qlen(*q)));
+        }
+        turned = add(
+            turned,
+            qlog(qmul(qnormalize(*q), qconj(qnormalize(before)))),
+        );
+        before = *q;
+        let t = (k as f64 + 1.0) * h * f64::from(substeps);
+        let angle = norm(w) * t;
+        let allowed = angle_share * (norm(w) * h).powi(2) * angle + angle_floor;
+        let error = norm(sub(turned, scale(w, t)));
+        if !within(error, allowed) {
+            return Err(format!(
+                "tick {}: turned {:?} rad, expected {:?} rad, off by {error:e} rad (allowed {allowed:e})",
+                k + 1,
+                turned,
+                scale(w, t)
+            ));
+        }
+    }
+    Ok(())
+}
diff --git a/acceptance/tests/support/p03_rng.rs b/acceptance/tests/support/p03_rng.rs
new file mode 100644
index 0000000..59b7787
--- /dev/null
+++ b/acceptance/tests/support/p03_rng.rs
@@ -0,0 +1,186 @@
+//! The acceptance crate's own seeded generator (`docs/spec/ACCEPTANCE.md` section 1,
+//! "Ranges"). It is not the engine's and uses nothing from it.
+//!
+//! Algorithm: SplitMix64 (Steele, Lea and Flood, "Fast splittable pseudorandom number
+//! generators", OOPSLA 2014; the constants are the ones of that paper's `mix64`).
+
+/// The three fixed seeds every test runs. Arbitrary numbers, fixed here.
+pub const SEEDS: [u64; 3] = [
+    0x0003_5EED_0000_0001,
+    0x0003_5EED_0000_0002,
+    0x0003_5EED_0000_0003,
+];
+
+/// The fixed seeds, plus one more from the environment variable `PHYS_ACCEPT_SEED` if it is
+/// set (decimal, or hexadecimal with `0x`). The gate review sets it to a value that is in
+/// no file. A value that is not a number is an error, never silently ignored.
+pub fn seeds() -> Vec<u64> {
+    let mut all = SEEDS.to_vec();
+    if let Ok(text) = std::env::var("PHYS_ACCEPT_SEED") {
+        let text = text.trim();
+        let parsed = match text.strip_prefix("0x") {
+            Some(hex) => u64::from_str_radix(hex, 16),
+            None => text.parse::<u64>(),
+        };
+        match parsed {
+            Ok(seed) => all.push(seed),
+            Err(_) => panic!("PHYS_ACCEPT_SEED is not a number: {text:?}"),
+        }
+    }
+    all
+}
+
+/// One stream of numbers. `stream` keeps the tests of one seed apart.
+pub struct Rng {
+    state: u64,
+}
+
+impl Rng {
+    pub fn new(seed: u64, stream: u64) -> Rng {
+        let mut rng = Rng {
+            state: seed ^ stream.wrapping_mul(0xD6E8_FEB8_6659_FD93),
+        };
+        rng.next_u64();
+        rng
+    }
+
+    pub fn next_u64(&mut self) -> u64 {
+        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
+        let mut z = self.state;
+        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
+        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
+        z ^ (z >> 31)
+    }
+
+    /// Uniform in `[0, 1)`.
+    pub fn unit(&mut self) -> f64 {
+        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
+    }
+
+    /// Uniform in `[lo, hi)`.
+    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
+        lo + (hi - lo) * self.unit()
+    }
+
+    /// Uniform in the logarithm, for ranges that span decades. `0 < lo <= hi`.
+    pub fn log_range(&mut self, lo: f64, hi: f64) -> f64 {
+        (lo.ln() + (hi.ln() - lo.ln()) * self.unit())
+            .exp()
+            .clamp(lo, hi)
+    }
+
+    /// Uniform integer in `[lo, hi]`, both ends included.
+    pub fn int(&mut self, lo: i64, hi: i64) -> i64 {
+        lo + (self.next_u64() % ((hi - lo + 1) as u64)) as i64
+    }
+
+    /// An integer in `[lo, hi]`, uniform in the logarithm (small values are common).
+    pub fn log_int(&mut self, lo: i64, hi: i64) -> i64 {
+        let x = self.log_range(lo as f64 + 0.5, hi as f64 + 1.5) - 0.5;
+        (x.floor() as i64).clamp(lo, hi)
+    }
+
+    /// `-1.0` or `1.0`.
+    pub fn sign(&mut self) -> f64 {
+        if self.next_u64() & 1 == 0 { -1.0 } else { 1.0 }
+    }
+
+    /// A direction, uniform on the sphere (rejection from the cube).
+    pub fn unit_vec(&mut self) -> [f64; 3] {
+        loop {
+            let v = [
+                self.range(-1.0, 1.0),
+                self.range(-1.0, 1.0),
+                self.range(-1.0, 1.0),
+            ];
+            let n2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
+            if n2 > 1e-4 && n2 <= 1.0 {
+                let n = n2.sqrt();
+                return [v[0] / n, v[1] / n, v[2] / n];
+            }
+        }
+    }
+
+    /// A rotation, uniform over all rotations (rejection from the 4-cube), as `x, y, z, w`.
+    pub fn quat(&mut self) -> [f64; 4] {
+        loop {
+            let q = [
+                self.range(-1.0, 1.0),
+                self.range(-1.0, 1.0),
+                self.range(-1.0, 1.0),
+                self.range(-1.0, 1.0),
+            ];
+            let n2 = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
+            if n2 > 1e-4 && n2 <= 1.0 {
+                let n = n2.sqrt();
+                return [q[0] / n, q[1] / n, q[2] / n, q[3] / n];
+            }
+        }
+    }
+}
+
+/// Draws the parameters of case number `case`, with the corner values of every range
+/// always included (`ACCEPTANCE.md` section 1): case 0 takes the low end of every range,
+/// case 1 the high end, case `2 + 2 s` the low end of the range drawn `s`-th and case
+/// `3 + 2 s` its high end, with every other range random.
+pub struct Draw<'a> {
+    rng: &'a mut Rng,
+    case: usize,
+    slot: usize,
+}
+
+impl<'a> Draw<'a> {
+    pub fn new(rng: &'a mut Rng, case: usize) -> Draw<'a> {
+        Draw { rng, case, slot: 0 }
+    }
+
+    fn corner(&mut self) -> Option<bool> {
+        let slot = self.slot;
+        self.slot += 1;
+        match self.case {
+            0 => Some(false),
+            1 => Some(true),
+            c if c == 2 + 2 * slot => Some(false),
+            c if c == 3 + 2 * slot => Some(true),
+            _ => None,
+        }
+    }
+
+    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
+        match self.corner() {
+            Some(false) => lo,
+            Some(true) => hi,
+            None => self.rng.range(lo, hi),
+        }
+    }
+
+    pub fn log_range(&mut self, lo: f64, hi: f64) -> f64 {
+        match self.corner() {
+            Some(false) => lo,
+            Some(true) => hi,
+            None => self.rng.log_range(lo, hi),
+        }
+    }
+
+    pub fn int(&mut self, lo: i64, hi: i64) -> i64 {
+        match self.corner() {
+            Some(false) => lo,
+            Some(true) => hi,
+            None => self.rng.int(lo, hi),
+        }
+    }
+
+    pub fn log_int(&mut self, lo: i64, hi: i64) -> i64 {
+        match self.corner() {
+            Some(false) => lo,
+            Some(true) => hi,
+            None => self.rng.log_int(lo, hi),
+        }
+    }
+
+    /// The generator itself, for values that have no range with corners (directions,
+    /// rotations, signs).
+    pub fn rng(&mut self) -> &mut Rng {
+        self.rng
+    }
+}
diff --git a/acceptance/tests/support/p03_scenes.rs b/acceptance/tests/support/p03_scenes.rs
new file mode 100644
index 0000000..9a30bc9
--- /dev/null
+++ b/acceptance/tests/support/p03_scenes.rs
@@ -0,0 +1,1361 @@
+//! Worlds built through the engine's public API, shared by the Phase 3 tests: the scenes
+//! of AT-03-01, 04, 05, 06, 07, 08, 11 and 13, which AT-03-09 hashes and AT-03-10 counts
+//! allocations in.
+//!
+//! This is a helper, not an oracle. It builds, steps and reads. Every expected value comes
+//! from `p03_rigid.rs` and `p03_mass.rs`, which import nothing from the engine.
+
+use super::image;
+use super::mass::{self, Geom, Part, Principal};
+use super::num::*;
+use super::rigid::{self, ConservationLimits, FallCase, OrientationLimits, Rotor, Spin};
+use super::rng::{Draw, Rng};
+use phys_world::{
+    AssetId, AssetTable, BodyDesc, BodyHandle, BodyType, Capacities, Material, PhysError, Quat,
+    RollbackSnapshot, ShapeDesc, ShapeHandle, ShapeKind, Vec3, WakeMode, World, WorldConfig,
+};
+
+pub fn vec3(v: V3) -> Vec3 {
+    Vec3 {
+        x: v[0] as f32,
+        y: v[1] as f32,
+        z: v[2] as f32,
+    }
+}
+
+pub fn quat(q: Q4) -> Quat {
+    Quat {
+        x: q[0] as f32,
+        y: q[1] as f32,
+        z: q[2] as f32,
+        w: q[3] as f32,
+    }
+}
+
+pub fn v3(v: Vec3) -> V3 {
+    [f64::from(v.x), f64::from(v.y), f64::from(v.z)]
+}
+
+pub fn q4(q: Quat) -> Q4 {
+    [
+        f64::from(q.x),
+        f64::from(q.y),
+        f64::from(q.z),
+        f64::from(q.w),
+    ]
+}
+
+/// "Tests run at 60 Hz and 120 Hz ticks unless they list other rates" (`ACCEPTANCE.md`
+/// section 1). A test whose step is "defaults" runs at both.
+pub const DEFAULT_RATES_HZ: [u32; 2] = [60, 120];
+
+/// One tick of `1 / rate_hz` seconds in whole nanoseconds, rounded to nearest: 16,666,667
+/// at 60 Hz, as `docs/spec/ACCEPTANCE.md` KT-3 part A writes it.
+pub fn tick_nanos(rate_hz: u32) -> u64 {
+    (1_000_000_000 + u64::from(rate_hz) / 2) / u64::from(rate_hz)
+}
+
+/// The substep the engine must step with (`docs/DECISIONS.md` D-033): the tick in
+/// nanoseconds over `1e9 * substeps`, divided in `f64` and rounded to `f32`. Written here
+/// from the definition; `new_world` compares the engine's own value with it.
+pub fn expected_h(tick_nanos: u64, substeps: u32) -> f32 {
+    (tick_nanos as f64 / (1.0e9 * f64::from(substeps))) as f32
+}
+
+// Starting from the engine's defaults keeps these tests compiling when a later phase adds
+// a field. The helper functions avoid a struct literal that names every field.
+fn default_config() -> WorldConfig {
+    WorldConfig::default()
+}
+
+fn default_capacities() -> Capacities {
+    Capacities::default()
+}
+
+fn default_material() -> Material {
+    Material::default()
+}
+
+pub fn default_shape() -> ShapeDesc {
+    ShapeDesc::default()
+}
+
+/// The substep count a world gets when the test asks for none: "the engine default at the
+/// time" (`ACCEPTANCE.md` section 1). A test reads it here and never assumes one.
+pub fn default_substeps() -> u32 {
+    default_config().substeps
+}
+
+pub fn capacities(bodies: u32, shapes: u32, assets: u32) -> Capacities {
+    let mut caps = default_capacities();
+    caps.bodies = bodies;
+    caps.shapes = shapes;
+    caps.assets = assets;
+    caps
+}
+
+pub fn material(static_friction: f32, kinetic_friction: f32, restitution: f32) -> Material {
+    let mut m = default_material();
+    m.static_friction = static_friction;
+    m.kinetic_friction = kinetic_friction;
+    m.restitution = restitution;
+    m
+}
+
+/// A configuration with the engine's default substeps unless `substeps` is given.
+pub fn config(
+    tick_nanos: u64,
+    substeps: Option<u32>,
+    gravity: V3,
+    caps: Capacities,
+) -> WorldConfig {
+    let mut config = default_config();
+    config.tick_nanos = tick_nanos;
+    config.gravity = vec3(gravity);
+    config.capacities = caps;
+    if let Some(n) = substeps {
+        config.substeps = n;
+    }
+    config
+}
+
+/// Makes a world and checks that it steps with the substep the configuration defines:
+/// an engine with a hard-coded step fails here, in every test that steps.
+pub fn new_world(config: &WorldConfig) -> World {
+    let world = World::new(config).expect("World::new refused a valid configuration");
+    let substeps = world.config().substeps;
+    assert!(substeps >= 1, "the world reports {substeps} substeps");
+    let want = expected_h(config.tick_nanos, substeps);
+    let got = world.substep_seconds();
+    assert_eq!(
+        got.to_bits(),
+        want.to_bits(),
+        "substep_seconds() is {got:e}; tick {} ns over {substeps} substeps is {want:e}",
+        config.tick_nanos
+    );
+    world
+}
+
+/// The substep of a world as the exact `f64` of its `f32`.
+pub fn h_of(world: &World) -> f64 {
+    f64::from(world.substep_seconds())
+}
+
+pub fn shape_desc(part: &Part, asset: Option<AssetId>) -> ShapeDesc {
+    let kind = match &part.geom {
+        Geom::Sphere { radius } => ShapeKind::Sphere {
+            radius: *radius as f32,
+        },
+        Geom::Box { half } => ShapeKind::Box {
+            half_extents: vec3(*half),
+        },
+        Geom::Capsule {
+            half_height,
+            radius,
+        } => ShapeKind::Capsule {
+            half_height: *half_height as f32,
+            radius: *radius as f32,
+        },
+        Geom::Hull { .. } => ShapeKind::Hull {
+            asset: asset.expect("a hull part needs an asset"),
+        },
+    };
+    ShapeDesc {
+        kind,
+        local_position: vec3(part.pos),
+        local_rotation: quat(part.rot),
+        density: part.density as f32,
+        ..ShapeDesc::default()
+    }
+}
+
+/// Attaches the parts to a body. A hull part is registered first under the next asset ID.
+pub fn attach(
+    world: &mut World,
+    body: BodyHandle,
+    parts: &[Part],
+    next_asset: &mut AssetId,
+) -> Vec<ShapeHandle> {
+    let mut shapes = Vec::new();
+    for part in parts {
+        let asset = if let Geom::Hull { points } = &part.geom {
+            let id = *next_asset;
+            *next_asset += 1;
+            let points: Vec<Vec3> = points.iter().map(|p| vec3(*p)).collect();
+            world
+                .register_hull(id, &points)
+                .expect("register_hull refused a valid hull");
+            Some(id)
+        } else {
+            None
+        };
+        shapes.push(
+            world
+                .create_shape(body, &shape_desc(part, asset))
+                .expect("create_shape refused a valid shape"),
+        );
+    }
+    shapes
+}
+
+/// Where a body starts: its origin, rotation, the velocity of its centre of mass and its
+/// angular velocity, all in world axes.
+#[derive(Clone, Copy, Debug)]
+pub struct Start {
+    pub position: V3,
+    pub rotation: Q4,
+    pub linear_velocity: V3,
+    pub angular_velocity: V3,
+}
+
+/// Makes a dynamic body, attaches the parts, then sets the velocities. The velocities are
+/// set last, when the centre of mass is known, so that nothing depends on what a shape
+/// added later does to a velocity given earlier.
+pub fn spawn(
+    world: &mut World,
+    parts: &[Part],
+    start: &Start,
+    next_asset: &mut AssetId,
+) -> BodyHandle {
+    spawn_from(world, BodyDesc::default(), parts, start, next_asset)
+}
+
+/// As `spawn`, with the other fields of the body taken from `desc`.
+pub fn spawn_from(
+    world: &mut World,
+    mut desc: BodyDesc,
+    parts: &[Part],
+    start: &Start,
+    next_asset: &mut AssetId,
+) -> BodyHandle {
+    desc.position = vec3(start.position);
+    desc.rotation = quat(start.rotation);
+    let body = world
+        .create_body(&desc)
+        .expect("create_body refused a valid body");
+    attach(world, body, parts, next_asset);
+    let mut state = world.body_state(body).expect("body_state");
+    state.linear_velocity = vec3(start.linear_velocity);
+    state.angular_velocity = vec3(start.angular_velocity);
+    world
+        .set_body_state(body, &state, WakeMode::Wake)
+        .expect("set_body_state refused valid velocities");
+    body
+}
+
+/// The mass properties the engine reports for a body, with its principal axes as vectors.
+pub fn reported(world: &World, body: BodyHandle) -> Principal {
+    let m = world
+        .body_mass_properties(body)
+        .expect("body_mass_properties of a body with shapes");
+    let r = qmat(qnormalize(q4(m.principal_rotation)));
+    let axis = |j: usize| [r[0][j], r[1][j], r[2][j]];
+    Principal {
+        mass: f64::from(m.mass),
+        center: v3(m.center),
+        moments: v3(m.principal_moments),
+        axes: [axis(0), axis(1), axis(2)],
+    }
+}
+
+/// The portable image of a world, through the two calls a host makes: one with no room,
+/// which must say how much is needed, and one with exactly that much.
+pub fn image_of(world: &World) -> Vec<u8> {
+    let needed = match world.write_image(&mut []) {
+        Err(PhysError::BufferTooSmall { needed }) => needed as usize,
+        other => panic!("write_image into an empty buffer gave {other:?}, expected BufferTooSmall"),
+    };
+    let mut bytes = vec![0u8; needed];
+    let written = world
+        .write_image(&mut bytes)
+        .expect("write_image refused a buffer of the size it asked for");
+    assert_eq!(
+        written, needed,
+        "write_image wrote another length than it asked for"
+    );
+    bytes
+}
+
+pub fn hash_of(world: &World) -> u64 {
+    world.state_hash().expect("state_hash of a healthy world")
+}
+
+/// A world that a test steps: inputs before each tick, a look after it.
+pub trait Scene {
+    fn world(&mut self) -> &mut World;
+    fn before_tick(&mut self) {}
+    fn after_tick(&mut self) {}
+}
+
+pub fn plain_step(world: &mut World) {
+    world.step().expect("World::step failed on a valid world");
+}
+
+/// Runs `ticks` ticks. `stepper` makes the one call of `World::step()`; the tests that
+/// hash or count pass their own.
+pub fn drive(scene: &mut dyn Scene, ticks: u64, stepper: &mut dyn FnMut(&mut World)) {
+    for _ in 0..ticks {
+        scene.before_tick();
+        stepper(scene.world());
+        scene.after_tick();
+    }
+}
+
+// ---------------------------------------------------------------- AT-03-01
+
+/// The ranges of AT-03-01.
+#[derive(Clone, Copy, Debug)]
+pub struct FallParams {
+    pub g: f64,
+    pub v0: f64,
+    pub y0: f64,
+    pub x0: f64,
+    pub z0: f64,
+    pub seconds: f64,
+}
+
+fn r32(x: f64) -> f64 {
+    f64::from(x as f32)
+}
+
+fn r32v(v: V3) -> V3 {
+    [r32(v[0]), r32(v[1]), r32(v[2])]
+}
+
+/// g 1 to 20, v0 and y0 -10 to 10, up to 4 s. The shortest run is a quarter of a second.
+pub fn gen_fall(d: &mut Draw) -> FallParams {
+    let g = r32(d.range(1.0, 20.0));
+    let v0 = r32(d.range(-10.0, 10.0));
+    let y0 = r32(d.range(-10.0, 10.0));
+    let seconds = d.range(0.25, 4.0);
+    let rng = d.rng();
+    FallParams {
+        g,
+        v0,
+        y0,
+        x0: r32(rng.range(-10.0, 10.0)),
+        z0: r32(rng.range(-10.0, 10.0)),
+        seconds,
+    }
+}
+
+pub fn fall_ticks(p: &FallParams, rate_hz: u32) -> u32 {
+    ((p.seconds * f64::from(rate_hz)).round() as u32).max(1)
+}
+
+/// The case as the oracle sees it, for a given substep count.
+pub fn fall_case(p: &FallParams, rate_hz: u32, substeps: u32, ticks: u32) -> FallCase {
+    let h = f64::from(expected_h(tick_nanos(rate_hz), substeps));
+    FallCase {
+        g: p.g,
+        v0: p.v0,
+        y0: p.y0,
+        h,
+        substeps,
+        ticks,
+    }
+}
+
+/// One dynamic sphere falling, no contacts, damping at its default.
+pub struct FallScene {
+    world: World,
+    body: BodyHandle,
+    start: (u32, u32),
+    pub case: FallCase,
+    pub heights: Vec<f64>,
+    pub sideways: Option<String>,
+}
+
+impl FallScene {
+    pub fn new(p: &FallParams, rate_hz: u32, ticks: u32) -> FallScene {
+        let mut world = new_world(&config(
+            tick_nanos(rate_hz),
+            None,
+            [0.0, -p.g, 0.0],
+            capacities(4, 4, 1),
+        ));
+        let case = fall_case(p, rate_hz, world.config().substeps, ticks);
+        let parts = mass::single(Geom::Sphere { radius: 0.5 }, 1000.0);
+        let start = Start {
+            position: [p.x0, p.y0, p.z0],
+            rotation: IDENTITY_Q,
+            linear_velocity: [0.0, p.v0, 0.0],
+            angular_velocity: [0.0; 3],
+        };
+        let body = spawn(&mut world, &parts, &start, &mut 1);
+        let start = ((p.x0 as f32).to_bits(), (p.z0 as f32).to_bits());
+        FallScene {
+            world,
+            body,
+            start,
+            case,
+            heights: Vec::new(),
+            sideways: None,
+        }
+    }
+
+    /// AT-03-01's rule after every tick; and nothing may move the body sideways.
+    pub fn check(&self) -> Result<(), String> {
+        if let Some(problem) = &self.sideways {
+            return Err(problem.clone());
+        }
+        rigid::fall_rule(&rigid::fall_table(&self.case), &self.heights)
+    }
+}
+
+impl Scene for FallScene {
+    fn world(&mut self) -> &mut World {
+        &mut self.world
+    }
+
+    fn after_tick(&mut self) {
+        let state = self.world.body_state(self.body).expect("body_state");
+        self.heights.push(f64::from(state.position.y));
+        if (state.position.x.to_bits(), state.position.z.to_bits()) != self.start
+            && self.sideways.is_none()
+        {
+            self.sideways = Some(format!(
+                "tick {}: x and z are ({}, {}), and no force acts along them",
+                self.heights.len(),
+                state.position.x,
+                state.position.z
+            ));
+        }
+    }
+}
+
+// ---------------------------------------------------------------- AT-03-04, 05, 06
+
+/// A free body for the rotation tests: its parts, starting rotation and world angular
+/// velocity.
+#[derive(Clone, Debug)]
+pub struct RotorSpec {
+    pub parts: Vec<Part>,
+    pub q0: Q4,
+    pub w0: V3,
+}
+
+/// The thinnest side of an AT-03-04 box is at least this share of its longest.
+pub const FLIP_THINNEST: f64 = 1.0 / 50.0;
+
+/// The largest `I3 / I2` a solid body can have for a given `I2 / I1`. Principal moments
+/// obey `I1 + I2 >= I3` (the triangle rule for moments of inertia), so the square of
+/// ranges in AT-03-04 is not all reachable. This bound keeps a box's thinnest side at
+/// `FLIP_THINNEST` of its longest.
+pub fn flip_ratio_limit(r21: f64) -> f64 {
+    let k = FLIP_THINNEST * FLIP_THINNEST;
+    ((1.0 + k) + (1.0 - k) * r21) / ((1.0 + k) * r21)
+}
+
+/// AT-03-04: a box with `I2 / I1` from 1.3 to 2.5 and `I3 / I2` from 1.3 to the limit
+/// above, attached with a random local rotation, spun at 2 to 10 rad/s about its middle
+/// axis with 10% to 30% of that on each other axis.
+pub fn gen_flip(d: &mut Draw) -> RotorSpec {
+    let r21 = d.range(1.3, 2.5);
+    let r32 = d.range(1.3, flip_ratio_limit(r21).min(2.5));
+    let spin = d.range(2.0, 10.0);
+    let wobble1 = d.range(0.10, 0.30);
+    let wobble3 = d.range(0.10, 0.30);
+    let (i1, i2, i3) = (1.0, r21, r21 * r32);
+    // Full sides a > b > c with I1 = m (b^2 + c^2) / 12 and so on.
+    let sides = [
+        (i2 + i3 - i1).sqrt(),
+        (i1 + i3 - i2).sqrt(),
+        (i1 + i2 - i3).sqrt(),
+    ];
+    let rng = d.rng();
+    let longest_half = rng.range(0.1, 1.0);
+    let half = r32v(scale(sides, longest_half / sides[0]));
+    let local = mass::rot32(rng.quat());
+    let q0 = mass::rot32(rng.quat());
+    let rates = [
+        rng.sign() * wobble1 * spin,
+        spin,
+        rng.sign() * wobble3 * spin,
+    ];
+    let w_body = mat_vec(qmat(qnormalize(local)), rates);
+    let w0 = r32v(mat_vec(qmat(qnormalize(q0)), w_body));
+    let parts = vec![Part {
+        geom: Geom::Box { half },
+        pos: [0.0; 3],
+        rot: local,
+        density: 1000.0,
+    }];
+    RotorSpec { parts, q0, w0 }
+}
+
+/// AT-03-05's extra bodies: symmetric tops (a box with two equal sides, a capsule) and
+/// bodies with three equal moments (a sphere, a cube), spun at 2 to 10 rad/s about any
+/// axis.
+pub fn gen_top(d: &mut Draw) -> RotorSpec {
+    let spin = d.range(2.0, 10.0);
+    let shape = d.int(0, 3);
+    let rng = d.rng();
+    let size = rng.range(0.1, 1.0);
+    let other = size * rng.range(0.3, 0.9);
+    let geom = match shape {
+        0 => Geom::Box {
+            half: r32v([size, other, other]),
+        },
+        1 => Geom::Capsule {
+            half_height: r32(size),
+            radius: r32(other),
+        },
+        2 => Geom::Sphere { radius: r32(size) },
+        _ => Geom::Box {
+            half: r32v([size, size, size]),
+        },
+    };
+    let local = mass::rot32(rng.quat());
+    let q0 = mass::rot32(rng.quat());
+    let w0 = r32v(scale(rng.unit_vec(), spin));
+    RotorSpec {
+        parts: vec![Part {
+            geom,
+            pos: [0.0; 3],
+            rot: local,
+            density: 1000.0,
+        }],
+        q0,
+        w0,
+    }
+}
+
+/// AT-03-06: a sphere or a cube, angular velocity 0.1 to 50 rad/s about any axis.
+pub fn gen_equal(d: &mut Draw) -> RotorSpec {
+    let spin = d.log_range(0.1, 50.0);
+    let rng = d.rng();
+    let size = r32(rng.range(0.1, 1.0));
+    let geom = if rng.int(0, 1) == 0 {
+        Geom::Sphere { radius: size }
+    } else {
+        Geom::Box { half: [size; 3] }
+    };
+    let local = mass::rot32(rng.quat());
+    let q0 = mass::rot32(rng.quat());
+    let w0 = r32v(scale(rng.unit_vec(), spin));
+    RotorSpec {
+        parts: vec![Part {
+            geom,
+            pos: [0.0; 3],
+            rot: local,
+            density: 1000.0,
+        }],
+        q0,
+        w0,
+    }
+}
+
+/// The oracle's view of a rotor spec for a given step.
+pub fn rotor_of(spec: &RotorSpec, h: f64, substeps: u32) -> (Rotor, Spin) {
+    let rotor = Rotor::new(mass::body_props(&spec.parts).inertia, h, substeps);
+    (
+        rotor,
+        Spin {
+            q: qnormalize(spec.q0),
+            w: spec.w0,
+        },
+    )
+}
+
+/// One free body, no gravity.
+pub struct RotorScene {
+    world: World,
+    body: BodyHandle,
+    pub rotor: Rotor,
+    pub start: Spin,
+    pub states: Vec<Spin>,
+}
+
+impl RotorScene {
+    pub fn new(spec: &RotorSpec, tick_nanos: u64, substeps: Option<u32>) -> RotorScene {
+        let mut world = new_world(&config(tick_nanos, substeps, [0.0; 3], capacities(4, 4, 1)));
+        let (rotor, start) = rotor_of(spec, h_of(&world), world.config().substeps);
+        let begin = Start {
+            position: [0.0; 3],
+            rotation: spec.q0,
+            linear_velocity: [0.0; 3],
+            angular_velocity: spec.w0,
+        };
+        let body = spawn(&mut world, &spec.parts, &begin, &mut 1);
+        RotorScene {
+            world,
+            body,
+            rotor,
+            start,
+            states: Vec::new(),
+        }
+    }
+
+    pub fn tick_seconds(&self) -> f64 {
+        self.rotor.h * f64::from(self.rotor.substeps)
+    }
+
+    /// The body's orientation and angular velocity as the engine has them now.
+    pub fn spin_now(&self) -> Spin {
+        let state = self.world.body_state(self.body).expect("body_state");
+        Spin {
+            q: q4(state.rotation),
+            w: v3(state.angular_velocity),
+        }
+    }
+
+    pub fn check_flip(&self, tol: f64, intervals: usize) -> Result<f64, String> {
+        rigid::flip_rule(&self.rotor, &self.start, &self.states, tol, intervals)
+    }
+
+    pub fn check_conservation(&self, limits: &ConservationLimits) -> Result<(), String> {
+        rigid::conservation_rule(&self.rotor, &self.start, &self.states, limits)
+    }
+
+    pub fn check_orientation(&self, limits: &OrientationLimits) -> Result<(), String> {
+        let orientations: Vec<Q4> = self.states.iter().map(|s| s.q).collect();
+        rigid::orientation_rule(
+            self.start.w,
+            self.rotor.h,
+            self.rotor.substeps,
+            self.start.q,
+            &orientations,
+            limits,
+        )
+    }
+}
+
+impl Scene for RotorScene {
+    fn world(&mut self) -> &mut World {
+        &mut self.world
+    }
+
+    fn after_tick(&mut self) {
+        let now = self.spin_now();
+        self.states.push(now);
+    }
+}
+
+// ---------------------------------------------------------------- AT-03-07
+
+/// 50 bodies in free flight with forces that depend on the tick number alone.
+pub struct FlightScene {
+    world: World,
+    bodies: Vec<BodyHandle>,
+    /// Mass and reach of each body by the oracle, to give the scripted pushes a size that
+    /// suits the body: an acceleration of up to 50 m/s^2 and 20 rad/s^2.
+    sizes: Vec<(f64, f64)>,
+    seed: u64,
+}
+
+pub const FLIGHT_BODIES: usize = 50;
+
+impl FlightScene {
+    pub fn new(seed: u64, rate_hz: u32) -> FlightScene {
+        let mut rng = Rng::new(seed, 0x0307_0001);
+        let mut world = new_world(&config(
+            tick_nanos(rate_hz),
+            None,
+            [0.0, -9.81, 0.0],
+            capacities(64, 64, 1),
+        ));
+        let (mut bodies, mut sizes) = (Vec::new(), Vec::new());
+        for case in 0..FLIGHT_BODIES {
+            let mut d = Draw::new(&mut rng, case + 1000);
+            let geom = match d.rng().int(0, 2) {
+                0 => mass::gen_sphere(&mut d),
+                1 => mass::gen_box(&mut d),
+                _ => mass::gen_capsule(&mut d),
+            };
+            let density = mass::gen_density(&mut d);
+            let rng = d.rng();
+            let start = Start {
+                position: r32v(scale(rng.unit_vec(), rng.range(0.0, 20.0))),
+                rotation: mass::rot32(rng.quat()),
+                linear_velocity: r32v(scale(rng.unit_vec(), rng.range(0.0, 5.0))),
+                angular_velocity: r32v(scale(rng.unit_vec(), rng.range(0.0, 5.0))),
+            };
+            let parts = mass::single(geom, density);
+            let props = mass::body_props(&parts);
+            sizes.push((props.mass, mass::body_radius(&parts, props.center)));
+            bodies.push(spawn(&mut world, &parts, &start, &mut 1));
+        }
+        FlightScene {
+            world,
+            bodies,
+            sizes,
+            seed,
+        }
+    }
+
+    pub fn tick(&self) -> u64 {
+        self.world.tick()
+    }
+
+    pub fn hash(&self) -> u64 {
+        hash_of(&self.world)
+    }
+}
+
+impl Scene for FlightScene {
+    fn world(&mut self) -> &mut World {
+        &mut self.world
+    }
+
+    /// Eight forces and two torques, a function of the seed and the tick number only.
+    fn before_tick(&mut self) {
+        let mut rng = Rng::new(self.seed, 0x0307_1000_0000 + self.world.tick());
+        for k in 0..10 {
+            let index = rng.int(0, FLIGHT_BODIES as i64 - 1) as usize;
+            let (body, (mass, reach)) = (self.bodies[index], self.sizes[index]);
+            let direction = rng.unit_vec();
+            if k < 8 {
+                let force = vec3(scale(direction, mass * rng.range(0.0, 50.0)));
+                let at = self.world.body_state(body).expect("body_state").position;
+                self.world
+                    .apply_force(body, force, at)
+                    .expect("apply_force");
+            } else {
+                let torque = vec3(scale(
+                    direction,
+                    mass * reach * reach * rng.range(0.0, 20.0),
+                ));
+                self.world.apply_torque(body, torque).expect("apply_torque");
+            }
+        }
+    }
+}
+
+// ---------------------------------------------------------------- AT-03-08
+
+/// What the host must keep next to a snapshot: the handles it holds.
+#[derive(Clone, Debug)]
+pub struct Host {
+    pub bodies: Vec<BodyHandle>,
+    pub shapes: Vec<Vec<ShapeHandle>>,
+}
+
+/// A random world with forces, sleeping flags and changed properties.
+pub struct StateScene {
+    pub world: World,
+    pub host: Host,
+    pub seed: u64,
+    pub assets: AssetTable,
+    pub caps: Capacities,
+}
+
+const STATE_HULLS: u64 = 2;
+
+fn state_shape(rng: &mut Rng) -> ShapeDesc {
+    let size = rng.range(0.05, 1.0) as f32;
+    let other = size * rng.range(0.3, 1.0) as f32;
+    let kind = match rng.int(0, 3) {
+        0 => ShapeKind::Sphere { radius: size },
+        1 => ShapeKind::Box {
+            half_extents: Vec3 {
+                x: size,
+                y: other,
+                z: other,
+            },
+        },
+        2 => ShapeKind::Capsule {
+            half_height: size,
+            radius: other,
+        },
+        _ => ShapeKind::Hull {
+            asset: 1 + rng.next_u64() % STATE_HULLS,
+        },
+    };
+    let static_friction = rng.range(0.05, 1.2) as f32;
+    let mut desc = default_shape();
+    desc.kind = kind;
+    desc.local_position = vec3(scale(rng.unit_vec(), rng.range(0.0, 0.5)));
+    desc.local_rotation = quat(mass::rot32(rng.quat()));
+    desc.density = rng.range(100.0, 5000.0) as f32;
+    desc.material = material(
+        static_friction,
+        static_friction * rng.range(0.2, 1.0) as f32,
+        rng.range(0.05, 0.95) as f32,
+    );
+    desc
+}
+
+fn state_body(world: &mut World, host: &mut Host, rng: &mut Rng, slot: Option<usize>) {
+    let body_type = match rng.int(0, 9) {
+        0 => BodyType::Static,
+        1 => BodyType::Kinematic,
+        _ => BodyType::Dynamic,
+    };
+    let desc = BodyDesc {
+        body_type,
+        position: vec3(scale(rng.unit_vec(), rng.range(0.0, 20.0))),
+        rotation: quat(mass::rot32(rng.quat())),
+        gravity_scale: rng.range(-2.0, 2.0) as f32,
+        linear_damping: if rng.int(0, 1) == 0 {
+            0.0
+        } else {
+            rng.range(0.0, 2.0) as f32
+        },
+        angular_damping: if rng.int(0, 1) == 0 {
+            0.0
+        } else {
+            rng.range(0.0, 2.0) as f32
+        },
+        user_tag: rng.next_u64(),
+        ..BodyDesc::default()
+    };
+    let body = world.create_body(&desc).expect("create_body");
+    let mut shapes = Vec::new();
+    for _ in 0..rng.int(1, 2) {
+        shapes.push(
+            world
+                .create_shape(body, &state_shape(rng))
+                .expect("create_shape"),
+        );
+    }
+    let mut state = world.body_state(body).expect("body_state");
+    state.linear_velocity = vec3(scale(rng.unit_vec(), rng.range(0.0, 5.0)));
+    state.angular_velocity = vec3(scale(rng.unit_vec(), rng.range(0.0, 5.0)));
+    world
+        .set_body_state(body, &state, WakeMode::Wake)
+        .expect("set_body_state");
+    if rng.int(0, 7) == 0 {
+        world.set_asleep(body, true).expect("set_asleep");
+    }
+    if rng.int(0, 15) == 0 {
+        world.set_enabled(body, false).expect("set_enabled");
+    }
+    match slot {
+        Some(i) => {
+            host.bodies[i] = body;
+            host.shapes[i] = shapes;
+        }
+        None => {
+            host.bodies.push(body);
+            host.shapes.push(shapes);
+        }
+    }
+}
+
+fn hull_points(rng: &mut Rng, count: usize) -> Vec<Vec3> {
+    (0..count)
+        .map(|_| {
+            vec3([
+                rng.range(-0.5, 0.5),
+                rng.range(-0.4, 0.4),
+                rng.range(-0.3, 0.3),
+            ])
+        })
+        .collect()
+}
+
+/// The gravity of a `StateScene`'s world.
+pub const STATE_GRAVITY: V3 = [0.0, -9.81, 0.0];
+
+impl StateScene {
+    pub fn new(seed: u64, bodies: usize, rate_hz: u32) -> StateScene {
+        StateScene::with_substeps(seed, bodies, rate_hz, None)
+    }
+
+    /// As `new`, with the substep count given; `None` is the engine's default. The bodies
+    /// are the same for every count.
+    pub fn with_substeps(
+        seed: u64,
+        bodies: usize,
+        rate_hz: u32,
+        substeps: Option<u32>,
+    ) -> StateScene {
+        let mut rng = Rng::new(seed, 0x0308_0001);
+        let caps = capacities(
+            bodies as u32 + 8,
+            2 * bodies as u32 + 16,
+            STATE_HULLS as u32 + 2,
+        );
+        let mut world = new_world(&config(tick_nanos(rate_hz), substeps, STATE_GRAVITY, caps));
+        let mut assets = AssetTable::new(caps.assets).expect("AssetTable::new");
+        for id in 1..=STATE_HULLS {
+            let points = hull_points(&mut rng, 6 + 5 * id as usize);
+            let in_world = world.register_hull(id, &points).expect("register_hull");
+            let in_table = assets
+                .register_hull(id, &points)
+                .expect("AssetTable::register_hull");
+            assert_eq!(in_world, in_table, "one hull, two content hashes");
+        }
+        let mut host = Host {
+            bodies: Vec::new(),
+            shapes: Vec::new(),
+        };
+        for _ in 0..bodies {
+            state_body(&mut world, &mut host, &mut rng, None);
+        }
+        StateScene {
+            world,
+            host,
+            seed,
+            assets,
+            caps,
+        }
+    }
+
+    /// The commands of one tick: a function of the seed, the tick number and the handles
+    /// the host holds. Replaying them after a restore is "the same inputs".
+    pub fn inputs(&mut self) {
+        let tick = self.world.tick();
+        let mut rng = Rng::new(self.seed, 0x0308_1000_0000 + tick);
+        let world = &mut self.world;
+        for _ in 0..rng.int(0, 3) {
+            let i = rng.int(0, self.host.bodies.len() as i64 - 1) as usize;
+            let body = self.host.bodies[i];
+            // Sizes that keep the lightest body of this scene (about 0.05 kg) at speeds a
+            // game has: up to 10 N, 0.01 N m and 0.5 N s.
+            let push = scale(rng.unit_vec(), rng.range(0.0, 1.0));
+            match rng.int(0, 21) {
+                0..=3 => {
+                    let at = world.body_state(body).expect("body_state").position;
+                    world
+                        .apply_force(body, vec3(scale(push, 10.0)), at)
+                        .expect("apply_force");
+                }
+                4..=5 => world
+                    .apply_torque(body, vec3(scale(push, 0.01)))
+                    .expect("apply_torque"),
+                6..=7 => {
+                    let at = world.body_state(body).expect("body_state").position;
+                    world
+                        .apply_impulse(body, vec3(scale(push, 0.5)), at)
+                        .expect("apply_impulse");
+                }
+                8..=9 => world
+                    .set_gravity_scale(body, rng.range(-2.0, 2.0) as f32)
+                    .expect("set_gravity_scale"),
+                10..=11 => world
+                    .set_damping(body, rng.range(0.0, 2.0) as f32, rng.range(0.0, 2.0) as f32)
+                    .expect("set_damping"),
+                12..=13 => world
+                    .set_asleep(body, rng.int(0, 1) == 0)
+                    .expect("set_asleep"),
+                14 => world
+                    .set_enabled(body, rng.int(0, 3) != 0)
+                    .expect("set_enabled"),
+                15 => {
+                    let shape = self.host.shapes[i][0];
+                    let s = rng.range(0.05, 1.2) as f32;
+                    world
+                        .set_shape_material(
+                            shape,
+                            &material(s, s * 0.5, rng.range(0.0, 1.0) as f32),
+                        )
+                        .expect("set_shape_material");
+                }
+                16 => {
+                    let t = [BodyType::Static, BodyType::Kinematic, BodyType::Dynamic]
+                        [rng.int(0, 2) as usize];
+                    world.set_body_type(body, t).expect("set_body_type");
+                }
+                17..=18 => {
+                    let mut state = world.body_state(body).expect("body_state");
+                    state.position = vec3(scale(rng.unit_vec(), rng.range(0.0, 20.0)));
+                    state.rotation = quat(mass::rot32(rng.quat()));
+                    let mode =
+                        [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto][rng.int(0, 2) as usize];
+                    world
+                        .set_body_state(body, &state, mode)
+                        .expect("set_body_state");
+                }
+                // A shape comes or goes (second test review, finding m1: no input called
+                // `destroy_shape`). A body of this scene has one or two shapes at all
+                // times, which is what the capacities of `with_substeps` have room for:
+                // with two, one of them is destroyed; with one, another is attached.
+                19..=20 => {
+                    let shapes = &mut self.host.shapes[i];
+                    if shapes.len() > 1 {
+                        let gone = shapes.remove(rng.int(0, shapes.len() as i64 - 1) as usize);
+                        world.destroy_shape(gone).expect("destroy_shape");
+                    } else {
+                        shapes.push(
+                            world
+                                .create_shape(body, &state_shape(&mut rng))
+                                .expect("create_shape"),
+                        );
+                    }
+                }
+                _ => {
+                    world.destroy_body(body).expect("destroy_body");
+                    state_body(world, &mut self.host, &mut rng, Some(i));
+                }
+            }
+        }
+    }
+
+    /// AT-03-08's expected result, for this scene: save at tick `save_tick`, run `k`
+    /// ticks, hash; restore, replay the same inputs, hash; equal at every tick. Once
+    /// through the in-process snapshot and once through the portable image. Also: the
+    /// engine's hash is the test's own FNV-1a over sections 2 to 10 of the image, and an
+    /// image read and written again is the same bytes. Returns the hash after every tick
+    /// of the first run, from the scene's next tick to tick `save_tick + k`.
+    pub fn replay_check(&mut self, save_tick: u64, k: u64) -> Result<Vec<u64>, String> {
+        fn step_and_hash(scene: &mut StateScene, ticks: u64) -> Vec<u64> {
+            let mut hashes = Vec::new();
+            for _ in 0..ticks {
+                scene.inputs();
+                plain_step(&mut scene.world);
+                hashes.push(hash_of(&scene.world));
+            }
+            hashes
+        }
+        let mut all = step_and_hash(self, save_tick);
+        if self.world.tick() != save_tick {
+            return Err(format!(
+                "after {save_tick} ticks the world says tick {}",
+                self.world.tick()
+            ));
+        }
+        let saved_hash = hash_of(&self.world);
+        let saved_image = image_of(&self.world);
+        let own_hash = image::independent_hash(&saved_image)?;
+        if own_hash != saved_hash {
+            return Err(format!(
+                "state_hash() is {saved_hash:016x}; FNV-1a over sections 2 to 10 of the image is {own_hash:016x}"
+            ));
+        }
+        let mut snapshot = RollbackSnapshot::new();
+        self.world
+            .save_rollback(&mut snapshot)
+            .map_err(|e| format!("save_rollback: {e:?}"))?;
+        let saved_host = self.host.clone();
+        let first = step_and_hash(self, k);
+
+        self.world
+            .restore_rollback(&snapshot)
+            .map_err(|e| format!("restore_rollback: {e:?}"))?;
+        self.host = saved_host.clone();
+        if self.world.tick() != save_tick || hash_of(&self.world) != saved_hash {
+            return Err("after restore_rollback the tick or the hash is not the saved one".into());
+        }
+        let second = step_and_hash(self, k);
+        if let Some(t) = (0..first.len()).find(|&t| first[t] != second[t]) {
+            return Err(format!(
+                "replay after restore_rollback differs {} ticks after the save",
+                t + 1
+            ));
+        }
+
+        self.world = World::read_image(&saved_image, &self.assets, &self.caps)
+            .map_err(|e| format!("read_image: {e:?}"))?;
+        self.host = saved_host;
+        if self.world.tick() != save_tick || hash_of(&self.world) != saved_hash {
+            return Err("after read_image the tick or the hash is not the saved one".into());
+        }
+        if image_of(&self.world) != saved_image {
+            return Err("an image read and written again is not the same bytes".into());
+        }
+        let third = step_and_hash(self, k);
+        if let Some(t) = (0..first.len()).find(|&t| first[t] != third[t]) {
+            return Err(format!(
+                "replay after read_image differs {} ticks after the save",
+                t + 1
+            ));
+        }
+        all.extend(first);
+        Ok(all)
+    }
+}
+
+impl Scene for StateScene {
+    fn world(&mut self) -> &mut World {
+        &mut self.world
+    }
+
+    fn before_tick(&mut self) {
+        self.inputs();
+    }
+}
+
+// ---------------------------------------------------------------- AT-03-11, AT-03-13
+
+/// One body pushed by the same force every tick, with a gravity scale and damping set:
+/// the stepping of AT-03-11 and AT-03-13 as a scene, for AT-03-10.
+pub struct PushScene {
+    world: World,
+    body: BodyHandle,
+    force: Vec3,
+}
+
+impl PushScene {
+    pub fn new(seed: u64, rate_hz: u32) -> PushScene {
+        let mut rng = Rng::new(seed, 0x0311_0001);
+        let mut world = new_world(&config(
+            tick_nanos(rate_hz),
+            None,
+            [0.0, -9.81, 0.0],
+            capacities(4, 8, 8),
+        ));
+        let mut d = Draw::new(&mut rng, 1000);
+        let parts = mass::gen_compound(&mut d);
+        let start = Start {
+            position: [0.0, 5.0, 0.0],
+            rotation: mass::rot32(rng.quat()),
+            linear_velocity: [1.0, 2.0, 3.0],
+            angular_velocity: [0.5, -1.0, 2.0],
+        };
+        let body = spawn(&mut world, &parts, &start, &mut 1);
+        world
+            .set_gravity_scale(body, rng.range(-2.0, 2.0) as f32)
+            .expect("set_gravity_scale");
+        world
+            .set_damping(body, rng.range(0.0, 2.0) as f32, rng.range(0.0, 2.0) as f32)
+            .expect("set_damping");
+        PushScene {
+            world,
+            body,
+            force: vec3(scale(rng.unit_vec(), 50.0)),
+        }
+    }
+}
+
+impl Scene for PushScene {
+    fn world(&mut self) -> &mut World {
+        &mut self.world
+    }
+
+    fn before_tick(&mut self) {
+        let at = self
+            .world
+            .body_state(self.body)
+            .expect("body_state")
+            .position;
+        self.world
+            .apply_force(self.body, self.force, at)
+            .expect("apply_force");
+    }
+}
+
+// ---------------------------------------------------------------- AT-03-10
+
+/// What happens to the guests of a world between two steps.
+#[derive(Clone, Debug, PartialEq, Eq)]
+pub enum Change {
+    /// This many bodies come.
+    Come(usize),
+    /// Guests leave, one after the other. Each number is a place in the list of guests as
+    /// it is at that moment; the last guest of the list then takes the place.
+    Leave(Vec<usize>),
+    Stay,
+}
+
+/// The plan of AT-03-10's guests: bodies that a test adds to a scene's world and removes
+/// from it between steps, so that the number of bodies rises to what the world has room
+/// for and falls again (second test review, finding M1; the user's decision of
+/// 2026-12-10, `docs/DECISIONS.md` D-036). The plan is a function of the generator, the
+/// number of guests and the room alone. It uses no engine, so a model follows the same
+/// plan before the engine is called:
+/// - a full house empties down to a quarter of the room or less;
+/// - otherwise, 6 times in 10 one to four bodies come (never more than there is room
+///   for), 3 times in 10 one to three leave, and once in 10 nothing happens.
+pub fn guest_change(rng: &mut Rng, guests: usize, room: usize) -> Change {
+    let leave = |rng: &mut Rng, count: usize| {
+        Change::Leave(
+            (0..count)
+                .map(|gone| rng.int(0, (guests - gone) as i64 - 1) as usize)
+                .collect(),
+        )
+    };
+    if room == 0 {
+        return Change::Stay;
+    }
+    if guests == room {
+        let keep = rng.int(0, room as i64 / 4) as usize;
+        return leave(rng, guests - keep);
+    }
+    match rng.int(0, 9) {
+        0..=5 => Change::Come((rng.int(1, 4) as usize).min(room - guests)),
+        6..=8 if guests > 0 => {
+            let count = (rng.int(1, 3) as usize).min(guests);
+            leave(rng, count)
+        }
+        _ => Change::Stay,
+    }
+}
+
+/// The generator of a world's guest plan.
+pub fn guest_plan(seed: u64) -> Rng {
+    Rng::new(seed, 0x0310_0002)
+}
+
+/// The guests of one world: the plan, and the bodies it has made through the engine.
+pub struct Guests {
+    plan: Rng,
+    detail: Rng,
+    room: usize,
+    live: Vec<BodyHandle>,
+    /// How many times the world was full of guests.
+    pub full_houses: usize,
+}
+
+impl Guests {
+    pub fn new(seed: u64, room: usize) -> Guests {
+        Guests {
+            plan: guest_plan(seed),
+            detail: Rng::new(seed, 0x0310_0003),
+            room,
+            live: Vec::new(),
+            full_houses: 0,
+        }
+    }
+
+    /// One body with one shape: a sphere, a box or a capsule, dynamic 9 times in 10 and
+    /// kinematic otherwise, moving and turning.
+    fn come(&mut self, world: &mut World) {
+        let rng = &mut self.detail;
+        let desc = BodyDesc {
+            body_type: if rng.int(0, 9) == 0 {
+                BodyType::Kinematic
+            } else {
+                BodyType::Dynamic
+            },
+            position: vec3(scale(rng.unit_vec(), rng.range(0.0, 20.0))),
+            rotation: quat(mass::rot32(rng.quat())),
+            linear_velocity: vec3(scale(rng.unit_vec(), rng.range(0.0, 5.0))),
+            angular_velocity: vec3(scale(rng.unit_vec(), rng.range(0.0, 5.0))),
+            ..BodyDesc::default()
+        };
+        let body = world
+            .create_body(&desc)
+            .expect("create_body: the world has room for this guest");
+        let size = rng.range(0.05, 0.5) as f32;
+        let other = size * rng.range(0.3, 1.0) as f32;
+        let mut shape = default_shape();
+        shape.kind = match rng.int(0, 2) {
+            0 => ShapeKind::Sphere { radius: size },
+            1 => ShapeKind::Box {
+                half_extents: Vec3 {
+                    x: size,
+                    y: other,
+                    z: other,
+                },
+            },
+            _ => ShapeKind::Capsule {
+                half_height: size,
+                radius: other,
+            },
+        };
+        world
+            .create_shape(body, &shape)
+            .expect("create_shape: the world has room for this guest's shape");
+        self.live.push(body);
+    }
+
+    /// The change the plan has for this tick, made through the engine, and a small force
+    /// on one guest. Called between two steps, never inside one.
+    pub fn between_steps(&mut self, world: &mut World) {
+        match guest_change(&mut self.plan, self.live.len(), self.room) {
+            Change::Come(count) => {
+                for _ in 0..count {
+                    self.come(world);
+                }
+            }
+            Change::Leave(places) => {
+                for place in places {
+                    let body = self.live.swap_remove(place);
+                    world.destroy_body(body).expect("destroy_body of a guest");
+                }
+            }
+            Change::Stay => {}
+        }
+        if self.room > 0 && self.live.len() == self.room {
+            self.full_houses += 1;
+        }
+        if !self.live.is_empty() {
+            let rng = &mut self.detail;
+            let body = self.live[rng.int(0, self.live.len() as i64 - 1) as usize];
+            let at = world.body_state(body).expect("body_state").position;
+            world
+                .apply_force(body, vec3(scale(rng.unit_vec(), 0.01)), at)
+                .expect("apply_force on a guest");
+        }
+    }
+}
+
+/// An empty world with room for `CROWD_ROOM` bodies: every body in it is a guest.
+pub struct CrowdScene {
+    world: World,
+}
+
+/// Far more than any buffer of a few entries holds, so the number of bodies passes many
+/// doublings on its way up.
+pub const CROWD_ROOM: usize = 300;
+
+impl CrowdScene {
+    pub fn new(rate_hz: u32) -> CrowdScene {
+        CrowdScene {
+            world: new_world(&config(
+                tick_nanos(rate_hz),
+                None,
+                STATE_GRAVITY,
+                capacities(CROWD_ROOM as u32, CROWD_ROOM as u32, 1),
+            )),
+        }
+    }
+}
+
+impl Scene for CrowdScene {
+    fn world(&mut self) -> &mut World {
+        &mut self.world
+    }
+}
+
+/// The scenes of `stepping_scenes`, in its order: the name, the bodies the scene itself
+/// keeps at every tick, and how many guests (one body with one shape each) its world has
+/// room for besides. The room follows from the capacities each scene asks for: 4 bodies
+/// and 4 shapes for the one-body scenes; 64 and 64 for the 50 bodies of the flight; 8
+/// bodies and 16 shapes more than the state world can use; 4 bodies and 8 shapes for the
+/// push scene, whose body has up to 6 shapes.
+pub const STEPPING: [(&str, usize, usize); 8] = [
+    ("AT-03-01 free fall", 1, 3),
+    ("AT-03-04 flip", 1, 3),
+    ("AT-03-05 symmetric top", 1, 3),
+    ("AT-03-06 equal moments", 1, 3),
+    ("AT-03-07 flight", FLIGHT_BODIES, 14),
+    ("AT-03-08 state world", STEPPING_STATE_BODIES, 8),
+    ("AT-03-11 and AT-03-13 push", 1, 2),
+    ("AT-03-10 bodies come and go", 0, CROWD_ROOM),
+];
+const STEPPING_STATE_BODIES: usize = 50;
+
+/// One world from every scene of this phase that steps, built from `seed`
+/// (AT-03-10, "worlds from every scene of this phase"), and one that is empty until the
+/// test's guests come. The order and the names are `STEPPING`'s.
+pub fn stepping_scenes(seed: u64, rate_hz: u32) -> Vec<(&'static str, Box<dyn Scene>)> {
+    let mut rng = Rng::new(seed, 0x0310_0001);
+    let fall = gen_fall(&mut Draw::new(&mut rng, 1000));
+    let flip = gen_flip(&mut Draw::new(&mut rng, 1000));
+    let top = gen_top(&mut Draw::new(&mut rng, 1000));
+    let equal = gen_equal(&mut Draw::new(&mut rng, 1000));
+    vec![
+        (
+            "AT-03-01 free fall",
+            Box::new(FallScene::new(&fall, rate_hz, 0)),
+        ),
+        (
+            "AT-03-04 flip",
+            Box::new(RotorScene::new(&flip, tick_nanos(rate_hz), Some(1))),
+        ),
+        (
+            "AT-03-05 symmetric top",
+            Box::new(RotorScene::new(&top, tick_nanos(rate_hz), None)),
+        ),
+        (
+            "AT-03-06 equal moments",
+            Box::new(RotorScene::new(&equal, tick_nanos(rate_hz), None)),
+        ),
+        ("AT-03-07 flight", Box::new(FlightScene::new(seed, rate_hz))),
+        (
+            "AT-03-08 state world",
+            Box::new(StateScene::new(seed, STEPPING_STATE_BODIES, rate_hz)),
+        ),
+        (
+            "AT-03-11 and AT-03-13 push",
+            Box::new(PushScene::new(seed, rate_hz)),
+        ),
+        (
+            "AT-03-10 bodies come and go",
+            Box::new(CrowdScene::new(rate_hz)),
+        ),
+    ]
+}
diff --git a/acceptance/tests/support/p03_trig.rs b/acceptance/tests/support/p03_trig.rs
new file mode 100644
index 0000000..2dc7111
--- /dev/null
+++ b/acceptance/tests/support/p03_trig.rs
@@ -0,0 +1,371 @@
+//! The oracle for the deterministic math module (AT-03-03): the true value of each
+//! function as an `f64`, for an `f32` argument. Nothing here comes from the engine.
+//!
+//! `asin, acos, atan, atan2, exp, ln, sqrt` are the platform's `f64` functions. Their
+//! error is far below one `f32` gap (29 more bits), whatever the platform.
+//!
+//! `sin, cos, tan` of a large argument need the argument reduced by a multiple of pi/2
+//! with far more digits of pi than an `f64` has (at `x = 3e38` the multiple has 128 bits).
+//! A platform library may or may not do that well, so the oracle does it itself:
+//! pi is computed here to about 300 bits with Machin's formula
+//! `pi = 16 atan(1/5) - 4 atan(1/239)` (J. Machin, 1706; the series is Gregory's,
+//! `atan(1/n) = sum (-1)^k / ((2k+1) n^(2k+1))`) in 384-bit fixed-point integers, and the
+//! reduction is exact integer arithmetic. The platform's `f64` `sin` and `cos` are then
+//! used only on `[-pi/4, pi/4]`.
+
+use std::cmp::Ordering;
+use std::sync::OnceLock;
+
+const LIMBS: usize = 6;
+/// Fractional bits: five limbs. The sixth limb is the integer part.
+const FRAC: i32 = 320;
+/// Unsigned fixed point, least significant limb first.
+type Fix = [u64; LIMBS];
+
+const ZERO: Fix = [0; LIMBS];
+const ONE: Fix = [0, 0, 0, 0, 0, 1];
+
+fn fix_add(a: &Fix, b: &Fix) -> Fix {
+    let mut out = ZERO;
+    let mut carry = 0u128;
+    for i in 0..LIMBS {
+        let sum = u128::from(a[i]) + u128::from(b[i]) + carry;
+        out[i] = sum as u64;
+        carry = sum >> 64;
+    }
+    assert_eq!(carry, 0, "fixed-point overflow in the oracle");
+    out
+}
+
+/// `a - b` for `a >= b`.
+fn fix_sub(a: &Fix, b: &Fix) -> Fix {
+    let mut out = ZERO;
+    let mut borrow = false;
+    for i in 0..LIMBS {
+        let (d1, b1) = a[i].overflowing_sub(b[i]);
+        let (d2, b2) = d1.overflowing_sub(u64::from(borrow));
+        out[i] = d2;
+        borrow = b1 || b2;
+    }
+    assert!(
+        !borrow,
+        "fixed-point subtraction went negative in the oracle"
+    );
+    out
+}
+
+fn fix_cmp(a: &Fix, b: &Fix) -> Ordering {
+    for i in (0..LIMBS).rev() {
+        match a[i].cmp(&b[i]) {
+            Ordering::Equal => {}
+            other => return other,
+        }
+    }
+    Ordering::Equal
+}
+
+fn fix_mul_small(a: &Fix, m: u64) -> Fix {
+    let mut out = ZERO;
+    let mut carry = 0u128;
+    for i in 0..LIMBS {
+        let product = u128::from(a[i]) * u128::from(m) + carry;
+        out[i] = product as u64;
+        carry = product >> 64;
+    }
+    assert_eq!(carry, 0, "fixed-point overflow in the oracle");
+    out
+}
+
+fn fix_div_small(a: &Fix, d: u64) -> Fix {
+    let mut out = ZERO;
+    let mut rem = 0u128;
+    for i in (0..LIMBS).rev() {
+        let cur = (rem << 64) | u128::from(a[i]);
+        out[i] = (cur / u128::from(d)) as u64;
+        rem = cur % u128::from(d);
+    }
+    out
+}
+
+fn fix_shl(a: &Fix, bits: u32) -> Fix {
+    let (limbs, rest) = ((bits / 64) as usize, bits % 64);
+    let mut out = ZERO;
+    for i in (0..LIMBS).rev() {
+        if i < limbs {
+            continue;
+        }
+        let mut v = a[i - limbs] << rest;
+        if rest > 0 && i > limbs {
+            v |= a[i - limbs - 1] >> (64 - rest);
+        }
+        out[i] = v;
+    }
+    out
+}
+
+fn fix_shr1(a: &Fix) -> Fix {
+    let mut out = ZERO;
+    for i in 0..LIMBS {
+        out[i] = a[i] >> 1;
+        if i + 1 < LIMBS {
+            out[i] |= a[i + 1] << 63;
+        }
+    }
+    out
+}
+
+/// The value as an `f64`: the top 64 bits, then the conversion's rounding.
+fn fix_to_f64(a: &Fix) -> f64 {
+    let mut top = LIMBS;
+    while top > 0 && a[top - 1] == 0 {
+        top -= 1;
+    }
+    if top == 0 {
+        return 0.0;
+    }
+    let hi = a[top - 1];
+    let lz = hi.leading_zeros();
+    let mut mantissa = hi << lz;
+    if lz > 0 && top >= 2 {
+        mantissa |= a[top - 2] >> (64 - lz);
+    }
+    let exponent = 64 * (top as i32 - 1) - lz as i32 - FRAC;
+    (mantissa as f64) * super::num::pow2(exponent)
+}
+
+/// `atan(1/n)` by Gregory's series. Every term is cut off below `2^-320`.
+fn atan_inverse(n: u64) -> Fix {
+    let mut power = fix_div_small(&ONE, n);
+    let (mut plus, mut minus) = (ZERO, ZERO);
+    let mut k = 0u64;
+    loop {
+        let term = fix_div_small(&power, 2 * k + 1);
+        if term == ZERO {
+            break;
+        }
+        if k.is_multiple_of(2) {
+            plus = fix_add(&plus, &term);
+        } else {
+            minus = fix_add(&minus, &term);
+        }
+        power = fix_div_small(&power, n * n);
+        k += 1;
+    }
+    fix_sub(&plus, &minus)
+}
+
+struct Reducer {
+    two_pi: Fix,
+    half_pi: Fix,
+    quarter_pi: Fix,
+    /// `2^k mod 2 pi` for `k` from 0 to 127.
+    powers: Vec<Fix>,
+}
+
+fn reducer() -> &'static Reducer {
+    static REDUCER: OnceLock<Reducer> = OnceLock::new();
+    REDUCER.get_or_init(|| {
+        let pi = fix_sub(
+            &fix_mul_small(&atan_inverse(5), 16),
+            &fix_mul_small(&atan_inverse(239), 4),
+        );
+        // A second derivation must agree: the first 256 fractional bits of pi in
+        // hexadecimal, 3.243F6A88 85A308D3 13198A2E 03707344 A4093822 299F31D0 082EFA98
+        // EC4E6C89 (the digits every table of pi in base 16 begins with; they are also the
+        // first eight words of the Blowfish cipher's P-array, B. Schneier, 1993).
+        assert_eq!(pi[5], 3, "pi oracle: integer part");
+        assert_eq!(
+            pi[4], 0x243F_6A88_85A3_08D3,
+            "pi oracle: fractional bits 1 to 64"
+        );
+        assert_eq!(
+            pi[3], 0x1319_8A2E_0370_7344,
+            "pi oracle: fractional bits 65 to 128"
+        );
+        assert_eq!(
+            pi[2], 0xA409_3822_299F_31D0,
+            "pi oracle: fractional bits 129 to 192"
+        );
+        assert_eq!(
+            pi[1], 0x082E_FA98_EC4E_6C89,
+            "pi oracle: fractional bits 193 to 256"
+        );
+        let two_pi = fix_mul_small(&pi, 2);
+        let half_pi = fix_shr1(&pi);
+        let quarter_pi = fix_shr1(&half_pi);
+        let mut powers = Vec::with_capacity(128);
+        let mut p = ONE;
+        for _ in 0..128 {
+            powers.push(p);
+            p = fix_mul_small(&p, 2);
+            if fix_cmp(&p, &two_pi) != Ordering::Less {
+                p = fix_sub(&p, &two_pi);
+            }
+        }
+        Reducer {
+            two_pi,
+            half_pi,
+            quarter_pi,
+            powers,
+        }
+    })
+}
+
+/// For a finite `x > 0`: `(n, y)` with `x = n pi/2 + y` modulo `2 pi`, `n` in 0 to 4 and
+/// `|y| <= pi/4`. The error of `y` is below `2^-150` before it is rounded to `f64`.
+fn reduce(x: f32) -> (u32, f64) {
+    let red = reducer();
+    let bits = x.to_bits();
+    let raw_exponent = ((bits >> 23) & 0xff) as i32;
+    let fraction = u64::from(bits & 0x007f_ffff);
+    // x = mantissa * 2^exponent, exactly.
+    let (mantissa, exponent) = if raw_exponent == 0 {
+        (fraction, -149)
+    } else {
+        (fraction | 0x0080_0000, raw_exponent - 150)
+    };
+    let mut value = if exponent >= 0 {
+        fix_mul_small(&red.powers[exponent as usize], mantissa)
+    } else {
+        let mut m = ZERO;
+        m[0] = mantissa;
+        fix_shl(&m, (FRAC + exponent) as u32)
+    };
+    // value < 2^24 * 2 pi: take off 2 pi * 2^j from the top down.
+    for j in (0..=24).rev() {
+        let step = fix_shl(&red.two_pi, j);
+        if fix_cmp(&value, &step) != Ordering::Less {
+            value = fix_sub(&value, &step);
+        }
+    }
+    assert_eq!(fix_cmp(&value, &red.two_pi), Ordering::Less);
+    let mut n = 0u32;
+    while fix_cmp(&value, &red.half_pi) != Ordering::Less {
+        value = fix_sub(&value, &red.half_pi);
+        n += 1;
+    }
+    if fix_cmp(&value, &red.quarter_pi) == Ordering::Greater {
+        (n + 1, -fix_to_f64(&fix_sub(&red.half_pi, &value)))
+    } else {
+        (n, fix_to_f64(&value))
+    }
+}
+
+/// Below this size no multiple of pi/2 is taken off and the platform function is used
+/// on the argument itself.
+const DIRECT_BELOW: f32 = 0.5;
+
+pub fn sin(x: f32) -> f64 {
+    if x.abs() < DIRECT_BELOW {
+        return f64::from(x).sin();
+    }
+    let (n, y) = reduce(x.abs());
+    let value = match n & 3 {
+        0 => y.sin(),
+        1 => y.cos(),
+        2 => -y.sin(),
+        _ => -y.cos(),
+    };
+    if x < 0.0 { -value } else { value }
+}
+
+pub fn cos(x: f32) -> f64 {
+    if x.abs() < DIRECT_BELOW {
+        return f64::from(x).cos();
+    }
+    let (n, y) = reduce(x.abs());
+    match n & 3 {
+        0 => y.cos(),
+        1 => -y.sin(),
+        2 => -y.cos(),
+        _ => y.sin(),
+    }
+}
+
+pub fn tan(x: f32) -> f64 {
+    if x.abs() < DIRECT_BELOW {
+        return f64::from(x).tan();
+    }
+    let (n, y) = reduce(x.abs());
+    let value = if n & 1 == 0 {
+        y.sin() / y.cos()
+    } else {
+        -y.cos() / y.sin()
+    };
+    if x < 0.0 { -value } else { value }
+}
+
+pub fn asin(x: f32) -> f64 {
+    f64::from(x).asin()
+}
+
+pub fn acos(x: f32) -> f64 {
+    f64::from(x).acos()
+}
+
+pub fn atan(x: f32) -> f64 {
+    f64::from(x).atan()
+}
+
+pub fn atan2(y: f32, x: f32) -> f64 {
+    f64::from(y).atan2(f64::from(x))
+}
+
+pub fn exp(x: f32) -> f64 {
+    f64::from(x).exp()
+}
+
+pub fn ln(x: f32) -> f64 {
+    f64::from(x).ln()
+}
+
+pub fn sqrt(x: f32) -> f64 {
+    f64::from(x).sqrt()
+}
+
+/// The square root **rounded to `f32`**: what AT-03-03 compares `det::sqrt` with
+/// (`ACCEPTANCE.md`: "the correctly rounded value, computed in the support folder with
+/// `f64` and rounded to `f32`"; "`sqrt`: 0 ulp (IEEE)").
+///
+/// The `f64` root is rounded a second time here. That this gives the correctly rounded
+/// `f32` root is a known result for formats of 53 and 24 bits (53 >= 2 * 24 + 2); it is
+/// INFERENCE in this project, since no source for it was opened. The test does not rely on
+/// it: `sqrt_is_nearest` checks every value this function gives with exact arithmetic.
+pub fn sqrt_rounded(x: f32) -> f32 {
+    f64::from(x).sqrt() as f32
+}
+
+/// True if `root` is the `f32` nearest to the true square root of `x` (`x >= 0`, finite).
+/// Exact, with no trust in any library: the true root lies between the two midpoints from
+/// `root` to its neighbours exactly when `x` lies between their squares. A midpoint of two
+/// neighbouring `f32` has at most 25 significant bits, so its square has at most 50 and is
+/// exact in `f64`; so are both comparisons.
+pub fn sqrt_is_nearest(x: f32, root: f32) -> bool {
+    if x == 0.0 {
+        // IEEE 754: the root of a zero is that zero, with its sign.
+        return root.to_bits() == x.to_bits();
+    }
+    if !(root > 0.0 && root.is_finite()) {
+        return false;
+    }
+    let up = f64::from(f32::from_bits(root.to_bits() + 1));
+    let down = f64::from(f32::from_bits(root.to_bits() - 1));
+    let (r, x) = (f64::from(root), f64::from(x));
+    let (low, high) = ((r + down) / 2.0, (r + up) / 2.0);
+    low * low <= x && x <= high * high
+}
+
+/// The rule of `docs/spec/DETERMINISM.md` row 9, written out: `b` if `b < a`, else `a`.
+pub fn min(a: f32, b: f32) -> f32 {
+    if b < a { b } else { a }
+}
+
+/// `b` if `b > a`, else `a`.
+pub fn max(a: f32, b: f32) -> f32 {
+    if b > a { b } else { a }
+}
+
+/// `min(max(x, lo), hi)` with the two rules above.
+pub fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
+    min(max(x, lo), hi)
+}
diff --git a/crates/phys_collision/Cargo.toml b/crates/phys_collision/Cargo.toml
index b034973..3a21a04 100644
--- a/crates/phys_collision/Cargo.toml
+++ b/crates/phys_collision/Cargo.toml
@@ -1,15 +1,16 @@
 [package]
 name = "phys_collision"
-description = "Shapes, broad-phase, narrow-phase, manifolds, continuous collision and queries. Empty scaffold."
+description = "Shapes, broad-phase, narrow-phase, manifolds, continuous collision and queries. Phase 3: shape data and convex hull assets; no collision yet."
 version.workspace = true
 edition.workspace = true
 license.workspace = true
 publish.workspace = true
 
-# No dependencies yet: an empty crate uses none, and Cargo warns about a dependency that
-# is declared and not used. Each one is added with the first code that needs it.
+# Each dependency is added with the first code that needs it.
 # docs/spec/ARCHITECTURE.md section 1 allows: phys_math.
+# phys_math: the vector types, the mass properties and the hash (Phase 3, build step 6).
 [dependencies]
+phys_math = { path = "../phys_math" }
 
 # Clippy refuses `#[cfg(not(test))]` in this core crate: the code that the tests run is the
 # code that ships (CLAUDE.md, "Never" 8 and 15; docs/spec/ACCEPTANCE.md section 7;
diff --git a/crates/phys_collision/src/exact.rs b/crates/phys_collision/src/exact.rs
new file mode 100644
index 0000000..8c26eb4
--- /dev/null
+++ b/crates/phys_collision/src/exact.rs
@@ -0,0 +1,584 @@
+//! Exact answers to two questions about points with `f32` coordinates: on which side of
+//! the plane through three points does a fourth lie, and do three points lie on one line.
+//!
+//! The hull builder needs them exact. With rounded arithmetic a point that lies in the
+//! plane of a face is seen above it on one machine's order of operations and below it on
+//! another's, and an incremental hull built on such answers can end up not closed. With
+//! exact answers the hull is the same on every machine by construction
+//! (`docs/spec/DETERMINISM.md` row 27).
+//!
+//! How: an `f32` is an integer times a power of two, so the determinant of differences is
+//! an integer times a power of two as well, and its sign is the sign of that integer. The
+//! integer is computed in fixed-width two's complement arithmetic that is wide enough for
+//! every finite `f32` ([`Wide`]; the width is derived at [`Frame`]). Nothing is allocated.
+//!
+//! Before that, [`orient3d`] tries the same determinant in `f64` with a bound on its
+//! rounding error, and only goes to the integers if the value is inside the bound. The
+//! idea of such a filter in front of an exact evaluation is Shewchuk's ("Adaptive Precision
+//! Floating-Point Arithmetic and Fast Robust Geometric Predicates", 1997). His code is not
+//! used and his constants are not taken: the bound here is derived at [`FILTER`], and it is
+//! looser than his.
+
+use phys_math::Vec3;
+
+/// The number of 64-bit limbs of a [`Wide`]: enough for the widest case of [`Frame`].
+const LIMBS: usize = 14;
+
+/// The error bound of the `f64` determinant in [`orient3d`], as a share of its
+/// "permanent" (the same sum with every term made positive): `2^-49`, which is `16 u` with
+/// `u = 2^-53`, the largest relative error of one rounded `f64` operation.
+///
+/// Derivation. An `f32` is exact in `f64`. Each of the nine differences is rounded once.
+/// Each product of two of them is rounded once more, so it carries at most `(1 + u)^3`.
+/// The difference of two products is rounded, then multiplied by a third difference
+/// (rounded itself) and rounded: at most `(1 + u)^6` on each of the six terms. The two
+/// additions round twice more: `(1 + u)^8`. So the computed determinant is within
+/// `((1 + u)^8 - 1) P` of the true one, `P` being the true permanent. The computed
+/// permanent is rounded the same eight times, all terms positive, so it is at least
+/// `(1 - u)^8 P`. Together: the error is below `9 u` times the computed permanent. `16 u`
+/// leaves room, and being a power of two it multiplies without rounding.
+///
+/// No operation can underflow or overflow: a difference of two `f32` is zero or between
+/// `2^-149` and `2^129` in size, and a product of three is far inside the range of `f64`.
+const FILTER: f64 = 1.0 / 562_949_953_421_312.0;
+
+/// The sign of `(b - a) x (c - a) . (d - a)`: `1` if `d` lies on the side of the plane
+/// through `a, b, c` from which the three are seen counter-clockwise, `-1` if on the other
+/// side, `0` if the four points lie in one plane. Exact for finite coordinates.
+pub fn orient3d(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> i32 {
+    let origin = wide3(a);
+    let (u, v, w) = (
+        minus(wide3(b), origin),
+        minus(wide3(c), origin),
+        minus(wide3(d), origin),
+    );
+    let (p0, q0) = (u[1] * v[2], u[2] * v[1]);
+    let (p1, q1) = (u[2] * v[0], u[0] * v[2]);
+    let (p2, q2) = (u[0] * v[1], u[1] * v[0]);
+    let determinant = w[0] * (p0 - q0) + w[1] * (p1 - q1) + w[2] * (p2 - q2);
+    let permanent = w[0].abs() * (p0.abs() + q0.abs())
+        + w[1].abs() * (p1.abs() + q1.abs())
+        + w[2].abs() * (p2.abs() + q2.abs());
+    let bound = FILTER * permanent;
+    if determinant > bound {
+        return 1;
+    }
+    if -determinant > bound {
+        return -1;
+    }
+    orient3d_exact(a, b, c, d)
+}
+
+/// [`orient3d`] with no filter in front: always by integers.
+pub fn orient3d_exact(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> i32 {
+    let frame = Frame::of(&[a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z, d.x, d.y, d.z]);
+    let len = frame.len;
+    let origin = frame.point(a);
+    let u = frame.from(origin, b);
+    let v = frame.from(origin, c);
+    let w = frame.from(origin, d);
+    let normal = cross(&u, &v, len);
+    let sum = w[0]
+        .mul(&normal[0], len)
+        .add(&w[1].mul(&normal[1], len), len)
+        .add(&w[2].mul(&normal[2], len), len);
+    sum.sign(len)
+}
+
+/// Whether `a`, `b` and `c` lie on one line (or two of them are the same point). Exact for
+/// finite coordinates: `(b - a) x (c - a)` is zero in every component.
+pub fn collinear(a: Vec3, b: Vec3, c: Vec3) -> bool {
+    let frame = Frame::of(&[a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z]);
+    let len = frame.len;
+    let origin = frame.point(a);
+    let u = frame.from(origin, b);
+    let v = frame.from(origin, c);
+    cross(&u, &v, len).iter().all(|part| part.sign(len) == 0)
+}
+
+fn wide3(p: Vec3) -> [f64; 3] {
+    [f64::from(p.x), f64::from(p.y), f64::from(p.z)]
+}
+
+fn minus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
+    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
+}
+
+fn cross(u: &[Wide; 3], v: &[Wide; 3], len: usize) -> [Wide; 3] {
+    [
+        u[1].mul(&v[2], len).sub(&u[2].mul(&v[1], len), len),
+        u[2].mul(&v[0], len).sub(&u[0].mul(&v[2], len), len),
+        u[0].mul(&v[1], len).sub(&u[1].mul(&v[0], len), len),
+    ]
+}
+
+/// An `f32` as sign, integer and power of two: the value is
+/// `(-1)^negative * mantissa * 2^(shift - 149)`. The mantissa is below `2^24`. Meant for
+/// finite numbers; an infinity or a NaN comes out as some large number, and nothing panics.
+fn parts(x: f32) -> (bool, u64, u32) {
+    let bits = x.to_bits();
+    let negative = bits >> 31 == 1;
+    let field = (bits >> 23) & 0xff;
+    let fraction = u64::from(bits & 0x007f_ffff);
+    if field == 0 {
+        // Zero and the subnormal numbers: no hidden bit, the smallest power.
+        (negative, fraction, 0)
+    } else {
+        (negative, fraction | 0x0080_0000, field - 1)
+    }
+}
+
+/// The common scale of the coordinates of one question and the width its integers need.
+///
+/// Every coordinate is `mantissa * 2^shift` times one power of two that all of them share
+/// and that cannot change a sign. Taking the smallest shift out leaves integers below
+/// `2^(24 + span)`, `span` being the largest shift minus the smallest. Then a difference is
+/// below `2^(25 + span)`, a product of two below `2^(50 + 2 span)`, the difference of two
+/// such below `2^(51 + 2 span)`, that times a third difference below `2^(76 + 3 span)`,
+/// and the sum of three below `2^(78 + 3 span)`. With the sign that is `79 + 3 span` bits.
+/// `len` limbs hold `64 len` bits, and `len = (80 + 3 span) / 64 + 1`, rounded down, is
+/// enough. The span is at most 254 (the field of an `f32` is 8 bits), so `len` is at most
+/// 14: [`LIMBS`].
+///
+/// Two's complement arithmetic that drops what does not fit is exact as long as the true
+/// result fits, whatever the steps in between did, because it is arithmetic modulo
+/// `2^(64 len)`.
+#[derive(Clone, Copy)]
+struct Frame {
+    low: u32,
+    len: usize,
+}
+
+impl Frame {
+    fn of(values: &[f32]) -> Frame {
+        let (mut low, mut high) = (u32::MAX, 0u32);
+        for &x in values {
+            let (_, mantissa, shift) = parts(x);
+            if mantissa != 0 {
+                if shift < low {
+                    low = shift;
+                }
+                if shift > high {
+                    high = shift;
+                }
+            }
+        }
+        if low > high {
+            // Every value is zero.
+            low = 0;
+            high = 0;
+        }
+        let span = (high - low) as usize;
+        Frame {
+            low,
+            len: (80 + 3 * span) / 64 + 1,
+        }
+    }
+
+    fn number(&self, x: f32) -> Wide {
+        let (negative, mantissa, shift) = parts(x);
+        if mantissa == 0 {
+            return Wide::ZERO;
+        }
+        let at = shift - self.low;
+        let (limb, bit) = ((at / 64) as usize, at % 64);
+        let mut out = Wide::ZERO;
+        out.0[limb] = mantissa << bit;
+        if bit > 40 {
+            // The 24 bits run over into the next limb.
+            out.0[limb + 1] = mantissa >> (64 - bit);
+        }
+        if negative {
+            out = Wide::ZERO.sub(&out, self.len);
+        }
+        out
+    }
+
+    fn point(&self, p: Vec3) -> [Wide; 3] {
+        [self.number(p.x), self.number(p.y), self.number(p.z)]
+    }
+
+    /// `p - origin`.
+    fn from(&self, origin: [Wide; 3], p: Vec3) -> [Wide; 3] {
+        let p = self.point(p);
+        [
+            p[0].sub(&origin[0], self.len),
+            p[1].sub(&origin[1], self.len),
+            p[2].sub(&origin[2], self.len),
+        ]
+    }
+}
+
+/// A whole number in two's complement, least significant limb first. Only the first `len`
+/// limbs take part in an operation, `len` being the [`Frame`]'s; the rest stay zero.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+struct Wide([u64; LIMBS]);
+
+impl Wide {
+    const ZERO: Wide = Wide([0; LIMBS]);
+
+    fn add(&self, other: &Wide, len: usize) -> Wide {
+        let mut out = Wide::ZERO;
+        let mut carry = 0u128;
+        for ((sum, &a), &b) in out.0.iter_mut().zip(&self.0).zip(&other.0).take(len) {
+            let total = u128::from(a) + u128::from(b) + carry;
+            *sum = total as u64;
+            carry = total >> 64;
+        }
+        out
+    }
+
+    /// `self - other`, as `self + !other + 1`.
+    fn sub(&self, other: &Wide, len: usize) -> Wide {
+        let mut out = Wide::ZERO;
+        let mut carry = 1u128;
+        for ((sum, &a), &b) in out.0.iter_mut().zip(&self.0).zip(&other.0).take(len) {
+            let total = u128::from(a) + u128::from(!b) + carry;
+            *sum = total as u64;
+            carry = total >> 64;
+        }
+        out
+    }
+
+    /// The product modulo `2^(64 len)`: schoolbook, with the columns beyond `len` left out.
+    fn mul(&self, other: &Wide, len: usize) -> Wide {
+        let mut out = Wide::ZERO;
+        for (i, &a) in self.0.iter().enumerate().take(len) {
+            if a == 0 {
+                continue;
+            }
+            let mut carry = 0u128;
+            for (j, &b) in other.0.iter().enumerate().take(len - i) {
+                // At most (2^64 - 1)^2 + 2 (2^64 - 1) = 2^128 - 1: no overflow.
+                let total = u128::from(a) * u128::from(b) + u128::from(out.0[i + j]) + carry;
+                out.0[i + j] = total as u64;
+                carry = total >> 64;
+            }
+        }
+        out
+    }
+
+    fn sign(&self, len: usize) -> i32 {
+        if self.0.iter().take(len).all(|&limb| limb == 0) {
+            0
+        } else if self.0[len - 1] >> 63 == 1 {
+            -1
+        } else {
+            1
+        }
+    }
+}
+
+#[cfg(test)]
+mod tests {
+   
[CUT: the diff is longer than this file allows.]
````
