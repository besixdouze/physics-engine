# Rigid-body physics engine (name not chosen yet)

A 3D rigid-body physics engine, written from scratch in Rust, for developers of co-op games.
Unity comes first, Unreal later.

> **Status: early. Bodies move, and the engine can say where two of them touch, but nothing pushes
> them apart: bodies still pass through each other.** A first Unity package moves such bodies in the
> Unity editor on Windows. It is a check of the way from Rust into Unity, not something to make a
> game with. Nothing under "Planned" works today.

Every item below names the test that shows it, and says what that test measures.
- A name that starts with `at_` or `e6_` is a locked acceptance test in `acceptance/tests/`.
  Run them with `cargo test -p phys_acceptance --locked` (and the same with `--release`).
- A name with a crate in front of it is a unit test inside that crate. Run those with
  `cargo test -p <crate> --locked`.
- A name that starts with `AT_` is a locked test that runs inside the Unity editor
  (`integrations/unity/com.physics-engine.unity/Tests/`). The package's own README says how
  to run them.
- Every test draws its inputs from fixed seeds. A limit below holds for those inputs.

**Bodies still pass through each other** and through the ground. The contact points of two shapes
can be asked for (see "Built in phase 6"), but no step uses them. There are no joints and no
sleeping rules. What exists is the layer under them.

## What exists today

The project brief, the roadmap, the development rules, the pinned toolchain, the lint list,
CI on Windows, Linux and macOS, and the scripts that check each development run (roadmap
phases 0 to 2, approved). And the engine code of phase 3 (reviewed by a second reviewer,
approved on 2026-12-13):

- **Math types** `Vec3`, `Quat`, `Mat3` (crate `phys_math`), measured in units in the last
  place of an `f32` (`at_03_03_quaternion_and_matrix_helpers`):
  - a result that is a sum of products (quaternion times quaternion, matrix times matrix,
    matrix times vector, `dot`, `cross`): within 4 units of **the largest term of its sum**;
  - a vector rotated by a unit quaternion: within 8 units of the vector's largest
    component; a quaternion turned by an angular velocity: within 8 units of 1;
  - a length and a normalised quaternion: within 4 units of the result.
  - **Limit:** where the terms of a sum cancel, the result can be many units in the last
    place away from the exact value: 8 to 32,768 in the unit test `phys_math`
    `types::tests::a_dot_product_that_cancels_is_the_f64_sum_rounded_once`. The sum is
    made in double precision and rounded once (`at_03_15_sums_of_products_are_rounded_once`).
- **One math module for the simulation** (`phys_math::det`): `sin`, `cos`, `tan`, `asin`,
  `acos`, `atan`, `atan2`, `exp`, `ln`, `sqrt`, `min`, `max`, `clamp`.
  - Written with `+ - * /` and bit operations, plus the language's `sqrt`. The lint list
    that every development run is checked with refuses the standard library's other math
    functions in the engine's core crates.
  - `sin` to `ln`: within 2 units in the last place of the true value, which the test
    computes in double precision, at 100,000 seeded inputs over each function's domain
    for each seed (`at_03_03_sin_cos_tan_within_2_ulp`,
    `at_03_03_inverse_exp_ln_sqrt_within_their_ulp`). `sqrt` is the correctly rounded root
    (the second of these tests).
  - `min`, `max` and `clamp` follow one written rule for zeros of either sign and for
    values that are not numbers (`at_03_03_min_max_clamp_follow_the_one_rule`).
- **Mass, centre of mass and the full inertia tensor** of a sphere, a box, a capsule, a
  convex hull and a body made of several shapes, from each shape's density. The mass, the
  centre and the three principal moments are within 1 part in 10,000 of a double-precision
  reference, and a principal axis within 0.01 rad where its moment differs from the other
  two by more than 1% (`at_03_02_sphere_box_capsule_closed_forms`,
  `at_03_02_hull_and_compound_against_two_oracles`,
  `at_03_02_compound_without_a_destroyed_part`). A convex hull has at most 64 corners,
  counted on the hull and not on the points given (`at_03_12_bad_numbers_are_refused`).
  A mass can also be set directly on a body: see phase 5 below.
- **Bodies that move** (crate `phys_world`), at a fixed timestep.
  - Free fall follows the formula of the integrator (semi-implicit Euler) at 30, 60, 120
    and 240 ticks per second (`at_03_01_free_fall_matches_the_integrator`). **Limit:**
    that formula is below the exact parabola by `g h t / 2`, with `h` the length of a
    substep: about 2 cm after 1 s at 60 ticks per second with four substeps
    (`docs/spec/MATH.md` 3.1).
  - Free rotation with the full inertia tensor. A body spun about its middle axis flips
    over when a double-precision reference says, within 2% of the interval at 60 ticks per
    second, 1% at 120 and 0.5% at 240, each with one substep
    (`at_03_04_intermediate_axis_flip`). A free body
    keeps its energy within 0.5% and its angular momentum within 0.1% in size and 0.1
    degree in direction (`at_03_05_free_rotation_keeps_energy_and_momentum`). The angle
    turned in a step of `h` seconds at `w` radians per second is off by at most
    `(w h)^2 / 10` of itself plus 0.0001 rad (`at_03_06_orientation_update_accuracy`).
  - Forces, torques and impulses on dynamic bodies (`at_03_11_forces_and_impulses`,
    `at_03_11_force_at_a_point_and_torque_turn_the_body`). **Limit:** a dynamic body with
    no shape and no mass set on it has no mass. Gravity moves it; a force, a torque or an
    impulse on it returns the error `Unsupported` and changes nothing
    (`at_03_17_push_on_a_body_with_no_mass`).
  - Damping (`at_03_13_damping_is_what_the_document_says`).
  - A kinematic body moves at the velocity it was given, and gravity and damping do not
    act on it; a static body does not move (`at_03_14_kinematic_motion`).
- **A fixed-step helper** (`FixedStep`) that turns frame times into whole ticks. Over 600
  ticks, every tick gives the same state hash at 30, 60 and 144 frames per second and with
  uneven frames (`at_03_07_fixed_step_accumulator`).
- **Saving and restoring the state**: a state hash, a portable image of the world, and a
  snapshot for rollback. A world that is restored and stepped again gives the same hashes as
  the first time (`at_03_08_replay_after_restore_gives_the_same_hashes`,
  `at_03_08_rollback_with_pending_forces_replays_bit_for_bit`,
  `at_03_08_hash_covers_every_field_of_the_schema`). A rollback restore also removes the
  shape assets (convex hulls) registered after the save, so the hash after it is the hash
  at the save; the game registers such an asset again if it still needs it
  (`at_03_17_restore_removes_later_assets`).
- **Same input, same bits, on the systems that were compared.** The test
  `at_03_09_same_hashes_run_against_run` writes 661 lines of hashes over math results and
  scene states. The CI job `hashes` compares the files of Windows (x86_64), Linux (x86_64)
  and macOS (arm64), each in a debug and a release build: all six were identical in CI run
  49707210632, on commit 3ebc934. **Limits:** these are scenes without contacts and the
  inputs the test draws; wasm32 is built and never run; no other system or processor was
  compared.
- **Bad input is refused, not stored.** A value that is not a number, a negative radius, a
  point set with no volume: the call returns an error and the world's state hash is
  unchanged (`at_03_12_bad_numbers_are_refused`). The function that computes the mass of a
  closed triangle mesh refuses a mesh whose triangles face inward
  (`at_03_02_inward_winding_is_refused`). A step whose result leaves the range of numbers
  stops the world with an error instead of going on with broken values
  (`at_03_12_non_finite_state_poisons_the_world`).
- **No memory is allocated inside a step**, from the first step of a world on, over 1,010
  ticks of worlds whose bodies are added and removed between steps
  (`at_03_10_no_heap_allocation_in_step`).

And from phase 4 (reviewed by a second reviewer, approved on 2026-12-16):

- **Candidate pairs.** Every step finds the pairs of shapes whose enlarged boxes overlap, in
  a fixed order. Compared with a test of every two shapes over 300 ticks, with 10 to 2,000
  shapes from 0.01 to 100 m in one scene: no pair is missing, and no pair is there without a
  reason (`at_04_01_pairs_equal_brute_force`). The list is the same after a restore and
  after the search trees are built again (`at_04_02_pair_order_restore_and_rebuild`).
  **Limit:** a pair says "may touch", not "touch", and nothing pushes the two apart.
- **Queries.** `ray_cast` (the nearest hit), `ray_cast_all` (every hit, sorted) and `overlap`
  (every shape that a volume touches) test the real shapes: spheres, boxes, capsules
  and convex hulls. The volume of an `overlap` is a ball or a box; a capsule or a hull too since
  phase 6, which is not approved yet. Compared with a test of every shape in double
  precision (`at_04_03_rays_equal_brute_force`, `at_04_03_overlaps_equal_brute_force`,
  `at_04_03_overlaps_of_capsules_and_hulls_equal_brute_force`). A wrong
  argument is an error and not an empty answer (`at_04_06_query_arguments`). **Limit:** a
  ray that starts inside a shape hits it at distance 0.
- **Full means an error, never a lost body or pair.** At the limit for bodies or shapes the
  create call fails; at the limit for pairs the step is refused, the world does not change,
  and the error has the number that is needed. `reserve` raises a limit between two steps
  (`at_04_04_body_capacity`, `at_04_04_shape_capacity`, `at_04_04_pair_capacity`,
  `at_04_04_a_request_above_the_limit_allocates_nothing`).
- **A world bound** of 4,000 m from the origin on each axis. A command that puts a body
  outside is refused. A body that flies out is counted in the report of the step and goes on
  (`at_04_05_commands_refuse_a_position_outside_the_bound`,
  `at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched`).
- **The two promises of phase 3 hold for these scenes too:** the same hashes of state and
  pairs on the three systems of CI, debug and release
  (`at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4`; six files of 391 lines
  identical in CI run 49707210632, on commit 3ebc934), and no memory allocated inside a step
  (`at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4`).
- **A desktop viewer for debugging** (`apps/sandbox_desktop`), with seven scenes that show
  the items above, and five more since phase 6. It draws what the engine says and has no physics of its own. Its unit
  tests run every scene without a window: `cargo test -p sandbox_desktop --locked`.
  **Limit:** its window was opened on one Windows PC only.

  ```
  cargo run --release --locked -p sandbox_desktop -- --list
  cargo run --release --locked -p sandbox_desktop -- s1
  ```

**Measured on one PC** (`docs/benchmarks/BENCHMARKS.md`, section 8; Ryzen 5 5600X, one
thread, release build; 2026-12-15 and 16, commits ad3b1a8 and 8b0428b), all medians:
- A step of 1,000 moving bodies with four substeps takes 1.9 ms. Before the engine looked for
  pairs it was 0.42 ms.
- **A step of 10,000 boxes that all overlap others takes 110 ms**, far too long for a game.
  With 1,000 such boxes it takes 2.2 ms. (With the code of phase 6 it is 21.6 and 1.5 ms: see
  "Built in phase 6".)
- At 1,000 bodies, saving a rollback snapshot takes 0.068 ms and restoring one 0.055 ms, for
  381,648 bytes; the state hash takes 0.25 ms. One ray into that many bodies takes 0.0024 ms.

Nothing collides in these scenes, so the numbers say nothing about a scene with contacts.

And from phase 5 (reviewed twice by a second reviewer, approved on 2026-12-24). The first review
found two faults, a false `Busy` and worlds that were lost when Unity loaded the scripts anew; the
second read and tried the fixes and passed them. The Rust tests run on the three systems of CI, the
Unity tests in the Unity editor 6000.3.9f1 on one Windows PC only. Still nothing collides.

- **A mass set directly on a body**, with or without shapes, as Unity's `Rigidbody.mass`
  (`BodyMass::Total`, `World::set_body_mass`). With shapes, the shapes say where the mass
  is: their centre of mass, and their inertia scaled to the set mass
  (`at_05_04_a_set_mass_with_shapes`). Without a shape, the centre is the body's origin and
  the inertia is 1 kg m^2 about each axis, as Unity gives a `Rigidbody` without a collider;
  a push on such a body acts (`at_05_04_a_set_mass_without_a_shape`). `BodyMass::Total`
  with a mass that is zero, negative, not a number, or too small to have a finite inverse is
  refused and changes nothing, and a set mass is kept while the body is static or kinematic
  (`at_05_04_what_is_refused_and_what_is_kept`). It is part of the state hash, the image and
  the rollback snapshot (`at_05_04_the_set_mass_is_state`). **The image has format version
  3 for it; an image of version 2 is no longer loaded.**
- **No memory is an error, not the end of the program.** Every call that takes memory asks
  for it first and returns `OutOfMemory` when the system says no: a new world, `reserve`,
  loading an image, saving a rollback snapshot, registering a convex hull
  (`at_05_05_a_world_without_memory`, `at_05_05_images_snapshots_and_hulls_without_memory`,
  `at_05_05_huge_worlds`). **Limit:** the tests refuse memory with an allocator of their own.
  A system that hands out memory it does not have (Linux does by default) says yes and ends
  the program later, at the first write; nothing here can change that.
- **A C interface** (crate `phys_ffi`, 14 functions, version 1.0): make and destroy a world,
  step it, make and destroy bodies and shapes (sphere, box, capsule), set a mass, push a
  body with an impulse, read every body's position, rotation and velocities in one call,
  the state hash, the last error.
  - **A caller in Unity's axes** (left-handed) gets the mirror picture of the same world,
    bit for bit: positions, rotations and both velocities
    (`at_05_01_the_conversion_functions`,
    `at_05_01_a_unity_world_is_the_mirror_of_an_engine_world`).
  - **A wrong handle is refused**, not followed: zero, a random number, the wrong kind, a
    handle of another world, of a destroyed body or of a destroyed world
    (`at_05_02_bad_handles`, `at_05_02_handles_of_destroyed_worlds`). A wrong argument is an
    error and changes nothing (`at_05_02_bad_arguments`, `at_05_02_two_faults_in_one_call`).
  - **A panic inside the library becomes an error code.** The program that called goes on;
    that one world answers `WorldPoisoned` from then on and other worlds are untouched
    (`at_05_02_forced_panic`). **Limit:** no test reaches the guards of the two calls that make
    and destroy a world.
  - A full world, and the 65th world of a process, are errors that say what was full
    (`at_05_02_room_and_the_last_error`, `at_05_02_every_world_there_is`). A second call
    into a world while one is running returns `Busy` (`at_05_02_two_calls_at_once`), and nothing
    else does: the library's own list of worlds runs under two and three scripted threads in every
    order of their steps (`at_05_02_every_order_of_calls`), and real threads that make, step and
    destroy worlds of their own never get it (`at_05_02_busy_only_from_the_same_world`).
    **Limits:** real threads rarely meet at the right moment, so of the two only the first is
    strong evidence. And two threads that make worlds at the same moment can meet at the last free
    place of the 64: one can be told `CapacityExceeded` although the place is free again a moment
    later (`docs/spec/FFI.md` 5).
  - The answers a host reads are held too: the type and the enabled bit of a copied state
    (`at_05_02_the_flags_of_a_copied_state`), and the step's count of bodies outside the world
    bound (`at_05_02_the_report_counts_the_bodies_out_of_range`). **Limit:** the asleep bit and the
    count of used-up slots are held by a unit test only (`phys_ffi`
    `a_sleeping_body_and_a_retired_slot_are_reported`).
  - **A thread with other float settings is refused** (another rounding mode, flush to
    zero, denormals are zero) by every call that would change a world, because its results
    would differ from other computers' (`at_05_03_float_environment`).
  - The mass set through C is the mass set in Rust; a mass of 0 there means "from the
    shapes" (`at_05_04_the_c_interface_sets_the_same_mass`). No memory is an error there
    too (`at_05_05_the_c_interface_without_memory`). The calls that destroy, read or step ask for
    no memory at all (`at_05_05_calls_that_take_no_memory`), and a destroyed world gives back
    every byte it took (`at_05_05_a_destroyed_world_gives_its_memory_back`).
  - **The calls of every frame allocate nothing:** the step and the reading of all bodies
    (`e6_the_calls_of_every_frame_allocate_nothing`).
  - **Limits:** no convex hull (the call answers `Unsupported`), no force or torque (one
    impulse call), no queries, no snapshots, no call that moves a body to a new place. The
    handles are good in one process only. There is no C header file yet.
- **The same hashes for scenes driven through the C interface in Unity's axes**, with masses
  that change, pushes, and bodies that come and go: twice in one run, and in a debug and a
  release build (`at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_5`). The CI job
  `hashes` compares the files of Windows (x86_64), Linux (x86_64) and macOS (arm64): six files of
  169 lines, identical in CI run 51479544111, on commit a43fa6b. **Limit:** wasm32 is built and
  never run.
- **A Unity package** (`integrations/unity/com.physics-engine.unity`): two components, a world
  and a body, and a thin C# layer with no physics in it. Its README has what it does, how to
  try it, and its limits. Twelve tests in the Unity editor:
  - A scene is moved by the native library, and tilted bodies spin as Unity's own maths says
    (`AT_05_01_ASceneOfTiltedSpinsFollowsUnitysOwnMaths`,
    `AT_05_01_ThePushedSceneMovesAsTheLibrarySays`,
    `AT_05_01_ATickThatIsNotUnitysIsRefused`).
  - A forced panic is one error in the Console and the editor goes on; bad handles are
    refused; the C# structs have the library's byte layout
    (`AT_05_02_AForcedPanicIsAnErrorAndTheEditorGoesOn`, `AT_05_02_BadHandlesAreRefused`,
    `AT_05_02_HandlesOfADestroyedWorldAreRefusedInItsPlace`,
    `AT_05_02_TheVersionAndTheLayoutOfEveryStruct`).
  - 10,000 steps give the same state on Unity's main thread, a managed thread and a job
    worker thread (`AT_05_03_TenThousandStepsOnEachKindOfUnityThread`). The mass of the
    component is the mass of the body (`AT_05_04_TheMassOfTheComponentIsTheMassOfTheBody`).
  - When Unity loads the scripts anew while the game plays, every native world is freed and the
    scene goes on, 72 times in a row
    (`AT_05_02_AScriptReloadFreesEveryWorldAndTheSceneGoesOn`,
    `AT_05_02_AScriptReloadFreesTheWorldsOfComponentsThatAreOff`). **Limit:** the motion is lost:
    the bodies start again from their Transforms with their start velocities, and the Console
    says so once for each reload. A world component that was never active gives no world
    (`AT_05_02_AWorldComponentThatWasNeverActiveGivesNoWorld`).
  - **Limits:** the Unity editor 6000.3.9f1 on Windows x64 and nothing else. **No built
    player was tested**, with Mono or IL2CPP. The native library is not in the repository;
    a script builds it. Unity's own physics (`Rigidbody`, colliders, `Physics.Raycast`) does
    not see these bodies.
- **Not built, and looked into:** whether the engine could sit behind Unity's own `Rigidbody`
  and colliders, as a physics backend. A throwaway plugin outside this repository was
  registered in two editors. Unity 6000.3.9f1 lists it and cannot select it. Unity 6000.7.1f1
  selects it in the editor and in a built Windows player, and then sends commands that this
  engine cannot answer yet. The report is `docs/phases/phase-05/SPIKE.md`.

**Measured on the same PC** (`docs/benchmarks/BENCHMARKS.md`, section 9; 2026-12-23, commit
763192b), all medians, with the C functions called from Rust inside one program:
- A step through the C interface takes as long as the Rust call, from 100 to 1,000 bodies
  (1.76 ms at 1,000 in this benchmark's scene). One call costs about 16 ns more than the
  Rust call.
- Reading all 1,000 bodies in one call takes 0.014 ms.
- **A call from C# was not measured**, and neither was a frame of a Unity scene.
- The numbers of the list above, measured again with this phase's code (section 9.4, commit
  2b2b7dd), at 1,000 bodies: the step 1.9 ms, the state hash 0.25 ms, restoring a rollback
  snapshot 0.055 ms, saving one 0.062 ms. A snapshot is 385,648 bytes now, 4 more for a body.

## Built in phase 6, not approved yet

Built on 2026-12-27 and 28. A second reviewer examined it on 2026-12-28 and did not pass it: a search for the
closest points could stop without its proof and still say "apart", in 6 of 2,000,000 hard pairs and 12
of 560,000 hard casts, with a wrong direction or a hit that was late. That is repaired (2026-12-29). The
reviewer examined the repair on the same day and passed it with known limits and three minor findings
(`docs/phases/phase-06/P06-gate-REVIEW-2.md`). The phase is not approved yet. All 107 acceptance tests pass on the three
systems of CI (Windows x86_64, Linux x86_64, macOS arm64), debug and release, in CI run 52377940427 on commit
3dd3062, before the repair, and on one Windows PC after it.
**It says where two shapes touch. Nothing uses it yet: bodies still pass through each other.**

- **Four functions for every two of sphere, box, capsule and convex hull** (crate
  `phys_collision`): `distance`, `penetration`, `contact` and `cast`. They work on the shapes
  themselves, never on a ball or a box in place of one. Compared with a slow, separate
  double-precision method on 10,800 pairs from 5 mm to 5 m, among them pairs that just touch, one
  shape inside the other, needles, thin plates and sizes up to 1 to 1,000: distance and depth
  within 0.01% plus 0.02 mm, the direction within half a degree
  (`at_06_01_every_pair_against_the_oracle`). The same holds up to 4,000 m from the origin, plus
  four steps of an `f32` there, about 1 mm (`at_06_04_far_from_the_origin`).
  - **"Apart" is only said with a proof.** Where rounding hides it, the search runs once more with twice the
    digits. Held by unit tests of `phys_collision` with boxes, hulls and capsules of 0.3 mm to 100 m against
    each other, as thin as 1 to 1,000 (`apart_is_always_proven`,
    `the_contacts_that_the_review_names_have_their_proof`). **Limit:** a few pairs that are some nanometres apart are
    said to touch.
- **Up to four contact points for a pair**, each with its place on both shapes, the gap there, and a
  number that says which corner or edges made it. Where two faces lie on each other the points
  cover at least 90% of what four corners can cover (`at_06_02_the_points_cover_the_contact`,
  `at_06_02_leaning_faces_keep_their_corners`), and after a move of less than 1 mm and 0.1 degree at
  least 95% of the numbers come back (`at_06_02_ids_come_back_after_a_small_move`).
  - **Limits:** two parallel edges that touch have one point and not two. A capsule at a box or a
    hull has two points at most. With the two shapes in the other order the numbers are others,
    and up to 2% of the points of a pair of kinds may then be told apart in another way
    (`at_06_06_ids_name_the_same_places_in_both_orders`).
- **A cast of a moving shape**, which finds thin walls too: the first touch is never said to be
  late, and early by at most 0.001% of the way, 1 mm for 100 m (`at_06_05_casts`; 10,200 casts for
  each two kinds). It also gives the direction in which the two meet (unit tests
  `the_normal_parts_the_shapes_at_the_touch` and `no_hit_is_late_and_its_normal_is_that_of_the_touch`; the
  second also with needles, plates and sizes from 0.3 mm to 100 m). **Limits:** the shape does not turn on
  its way, and there is no world query for it yet. A shape of 0.2 mm that is thrown 100 m stops at the limit of
  the search in about 3 casts of 1,000; the answer then says so.
- **A search that does not end says so.** Each search has a limit of rounds; at the limit the answer
  is marked and counted, in a set of 1,002,000 hard pairs (`at_06_03_what_does_not_converge_says_so`), and
  `World::debug_contacts` keeps the contact with its mark (`phys_world`
  `a_contact_whose_search_stopped_at_its_limit_is_there_and_says_so`). **Limit:** a world does not count such
  searches yet; only the four functions do.
  Numbers that no shape has are refused by name (`at_06_03_bad_numbers_are_refused`).
- **No memory and nothing remembered:** the four functions allocate nothing
  (`e6_the_narrow_phase_allocates_nothing`) and give the same bits in two runs
  (`at_03_09_same_hashes_run_against_run_on_the_pairs_of_phase_6`), in a debug and a release build, and
  on the three systems of CI: six files of 193 lines, identical in CI run 52377940427, on commit 3dd3062.
  **Limit:** wasm32 is built and never run.
- **`World::debug_contacts`** gives the contacts of a world as it stands now, for looking at
  (`phys_world` `contacts::tests`). It takes memory while it runs and is not for every frame.
- **The search trees are built anew in every tenth step**, so crowded worlds stay fast. No answer
  depends on it, also not after a restore (`at_06_07_saved_around_a_rebuild`).
- **Five more scenes in the viewer**, S8 to S12: contact points for every two kinds, a box that is
  tipped, the same pairs near and far from the origin, hard shapes, and casts
  (`cargo run --release --locked -p sandbox_desktop -- s8`, and so on to `s12`).

**Measured on the same PC** (`docs/benchmarks/BENCHMARKS.md`, sections 12 and 13; one thread,
release build), medians:
- The contacts of 1,000 bodies of all four kinds, packed so densely that 10,628 pairs are near each
  other, take 2.4 ms. A pair of boxes that touch takes 0.92 microseconds, a pair of hulls with 64 corners
  5.65. This was planned to be faster for the first two (2.0 ms and 0.35 microseconds). Since 2026-12-28 the
  measured speed is accepted, and these limits hold against getting slower, by the least time on this PC:
  2.5 ms, 1.0 and 7 microseconds. Measured by it on 2026-12-29: 2.19 ms, 0.82 and 5.32 microseconds (section
  13.1).
- A step of 10,000 boxes that all overlap others takes 21.6 ms where it was 128 before, still too
  long for a game; with 1,000 such boxes 1.5 ms. With 100 bodies that fly apart a step takes 12%
  longer than before, with 200 bodies 7%.

## Planned (not built)

- Contacts that act: bodies that push each other apart, friction, stacking, joints, sleeping,
  fast-moving bodies
- Static triangle meshes for levels
- Identical results from identical inputs across the tested platforms, with the platforms
  listed
- Session record and replay
- Grab, carry, rope and ragdoll tools for co-op games
- The rest of the C interface (queries, forces, snapshots, events, convex hulls, a header
  file), a Unity package that a game can use, built players, other systems than Windows;
  Unreal later
- A small web preview

## What it will not do

It does not do networking or play audio, and it is not a game engine. It reports what happened in
the simulation. Your game decides what to send, show and play.

## Install and use

There is nothing to install yet. The Rust crates are not published. This section will be
written with the first Unity version (roadmap phase 11) and tested by following it in a new
project.

For a look at the phase 5 package in the Unity editor, on Windows: the steps are in
`integrations/unity/com.physics-engine.unity/README.md`, with two scenes to open. They were
followed by the build run without a window; nobody new to the project has followed them yet.

## Rules for this file

- "What exists today" lists only work that passed its phase gate. Each engine capability names
  the test or benchmark that shows it.
- Known limits sit next to the claim they limit.
- No "never clips", "deterministic" or "fast" without a test and the conditions it covers.

## Working on the engine

| File | What it is |
|---|---|
| `docs/prompts/PROMPTS.md` | Setup, the run loop and the prompts |
| `docs/BRIEF.md` | What to build |
| `docs/ROADMAP.md` | Phases and gates |
| `docs/STATUS.md` | Where the project is now |
| `CLAUDE.md` | Rules Claude Code reads every session |

## License

MIT OR Apache-2.0, at your choice (decided on 2026-12-08). The texts are in `LICENSE-MIT`
and `LICENSE-APACHE`.
