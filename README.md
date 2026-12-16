# Rigid-body physics engine (name not chosen yet)

A 3D rigid-body physics engine, written from scratch in Rust, for developers of co-op games.
Unity comes first, Unreal later.

> **Status: early. Bodies move, the engine finds which ones are near each other, and nothing
> collides yet.** There is nothing to install: the Unity package in `integrations/unity` is an
> outline, and every call in it fails. Nothing under "Planned" works today.

Every item below names the test that shows it, and says what that test measures.
- A name that starts with `at_` is a locked acceptance test in `acceptance/tests/`. Run
  them with `cargo test -p phys_acceptance --locked` (and the same with `--release`).
- A name with a crate in front of it is a unit test inside that crate. Run those with
  `cargo test -p <crate> --locked`.
- Every test draws its inputs from fixed seeds. A limit below holds for those inputs.

**Nothing collides.** Bodies pass through each other and through the ground. There are no
contacts, no joints and no sleeping rules. What exists is the layer under them.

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
  **Limit:** a body's mass comes only from its shapes. A mass set directly on a body is
  planned (see "Planned").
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
    no shape has no mass. Gravity moves it; a force, a torque or an impulse on it returns
    the error `Unsupported` and changes nothing (`at_03_17_push_on_a_body_with_no_mass`).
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
  **Limit:** a pair says "may touch". Nothing looks at whether the two shapes do, and
  nothing pushes them apart.
- **Queries.** `ray_cast` (the nearest hit), `ray_cast_all` (every hit, sorted) and `overlap`
  (every shape that a sphere or a box touches) test the real shapes: spheres, boxes, capsules
  and convex hulls. Compared with a test of every shape in double precision
  (`at_04_03_rays_equal_brute_force`, `at_04_03_overlaps_equal_brute_force`). A wrong
  argument is an error and not an empty answer (`at_04_06_query_arguments`). **Limits:** a
  ray that starts inside a shape hits it at distance 0; a capsule or a hull as the volume of
  an `overlap` is refused (`Unsupported`).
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
  the items above. It draws what the engine says and has no physics of its own. Its unit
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
  With 1,000 such boxes it takes 2.2 ms. Nothing is optimised yet.
- At 1,000 bodies, saving a rollback snapshot takes 0.068 ms and restoring one 0.055 ms, for
  381,648 bytes; the state hash takes 0.25 ms. One ray into that many bodies takes 0.0024 ms.

Nothing collides in these scenes, so the numbers say nothing about a scene with contacts.

## Planned (not built)

- Collision between spheres, boxes, capsules and convex hulls, plus static triangle meshes
  for levels
- Contacts, friction, stacking, joints, sleeping, fast-moving bodies
- A mass set directly on a body, with or without shapes (as Unity's `Rigidbody.mass`).
  Today a body's mass comes only from its shapes and their densities
- An error instead of the end of the program when the computer has no memory for a world with
  very large limits. Today such a `World::new` ends the program
- Identical results from identical inputs across the tested platforms, with the platforms
  listed
- Session record and replay
- Grab, carry, rope and ragdoll tools for co-op games
- A Unity package (Windows first) built on a C interface; Unreal later. The outline of both and
  their tests are in the repository (`crates/phys_ffi`, `integrations/unity`); the bodies of
  the functions are not written
- A small web preview

## What it will not do

It does not do networking or play audio, and it is not a game engine. It reports what happened in
the simulation. Your game decides what to send, show and play.

## Install and use

There is nothing to install yet. The Rust crates are not published. This section will be
written with the first Unity version (roadmap phase 11) and tested by following it in a new
project.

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
