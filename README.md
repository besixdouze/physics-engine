# Rigid-body physics engine (name not chosen yet)

A 3D rigid-body physics engine, written from scratch in Rust, for developers of co-op games.
Unity comes first, Unreal later.

> **Status: early. Bodies move, and nothing collides yet.** There is no Unity package and
> nothing to install. Nothing under "Planned" works today.

## What exists today

The project brief, the roadmap, the development rules, the pinned toolchain, the lint list,
CI on Windows, Linux and macOS, and the scripts that check each development run (roadmap
phases 0 to 2, approved).

## Built in phase 3, not yet through its gate

Phase 3 is built and its tests pass. A second reviewer has reviewed it
(`docs/phases/phase-03/P03-gate-REVIEW.md`) and its findings were fixed on 2026-12-13. Its
approval has not happened, so it is listed here and not above.

Every item names the test that shows it, and says what that test measures.
- A name that starts with `at_` is a locked acceptance test in `acceptance/tests/`. Run
  them with `cargo test -p phys_acceptance --locked` (and the same with `--release`).
- A name with a crate in front of it is a unit test inside that crate. Run those with
  `cargo test -p <crate> --locked`.
- Every test draws its inputs from fixed seeds. A limit below holds for those inputs.

**There is no collision detection.** Bodies pass through each other and through the ground.
There are no contacts, no joints and no sleeping rules. What exists is the layer under them:

- **Math types** `Vec3`, `Quat`, `Mat3` (crate `phys_math`), measured in units in the last
  place of an `f32` (`at_03_03_quaternion_and_matrix_helpers`):
  - a result that is a sum of products (quaternion times quaternion, matrix times matrix,
    matrix times vector, `dot`, `cross`): within 4 units of **the largest term of its sum**;
  - a vector rotated by a unit quaternion: within 8 units of the vector's largest
    component; a quaternion turned by an angular velocity: within 8 units of 1;
  - a length and a normalised quaternion: within 4 units of the result.
  - **Limit:** where the terms of a sum cancel, the result can be many units in the last
    place away from the exact value: 8 to 32,768 in the unit test `phys_math`
    `types::tests::a_dot_product_that_cancels_is_the_f64_sum_rounded_once`.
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
    the error `Unsupported` and changes nothing (unit test `phys_world`
    `world::tests::a_push_on_a_dynamic_body_with_no_mass_is_refused_and_stores_nothing`).
  - Damping (`at_03_13_damping_is_what_the_document_says`).
  - A kinematic body moves at the velocity it was given, and gravity and damping do not
    act on it; a static body does not move. **No locked test checks these two yet.** The
    unit tests `phys_dynamics`
    `integrate::tests::a_kinematic_body_moves_at_the_velocity_it_has` and `phys_world`
    `world::tests::a_step_is_semi_implicit_free_fall_for_what_is_simulated` do.
- **A fixed-step helper** (`FixedStep`) that turns frame times into whole ticks. Over 600
  ticks, every tick gives the same state hash at 30, 60 and 144 frames per second and with
  uneven frames (`at_03_07_fixed_step_accumulator`).
- **Saving and restoring the state**: a state hash, a portable image of the world, and a
  snapshot for rollback. A world that is restored and stepped again gives the same hashes as
  the first time (`at_03_08_replay_after_restore_gives_the_same_hashes`,
  `at_03_08_rollback_with_pending_forces_replays_bit_for_bit`,
  `at_03_08_hash_covers_every_field_of_the_schema`). A rollback restore also removes the
  shape assets (convex hulls) registered after the save, so the hash after it is the hash
  at the save; the game registers such an asset again if it still needs it (unit test
  `phys_world` `state::tests::a_restore_removes_the_assets_registered_after_the_save`).
- **Same input, same bits, on the systems that were compared.** The test
  `at_03_09_same_hashes_run_against_run` writes 661 lines of hashes over math results and
  scene states. The CI job `hashes` compares the files of Windows (x86_64), Linux (x86_64)
  and macOS (arm64), each in a debug and a release build: all six were identical in CI run
  48838042546, on commit 34447c1. The engine's code has changed since then (the fixes of
  2026-12-13); `docs/STATUS.md` records the CI run of the newest commit. **Limits:** these
  are scenes without contacts and the inputs the test draws; wasm32 is built and never
  run; no other system or processor was compared.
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

**Measured on one PC** (`docs/benchmarks/BENCHMARKS.md`, section 7; Ryzen 5 5600X, one
thread, release build; on 2026-12-11, at commit c4ef6c2): a step of 1,000 moving bodies
with four substeps takes 0.42 ms (median). At 1,000 bodies, saving a rollback snapshot
takes 0.053 ms and restoring one 0.042 ms, for 252,088 bytes; the state hash takes
0.22 ms. These bodies do not collide, so the numbers say nothing about a scene with
contacts. The restore has changed since the measurement (it now also removes assets
registered after the save) and was not measured again.

## Planned (not built)

- Collision between spheres, boxes, capsules and convex hulls, plus static triangle meshes
  for levels
- Contacts, friction, stacking, joints, sleeping, fast-moving bodies
- A mass set directly on a body, with or without shapes (as Unity's `Rigidbody.mass`).
  Today a body's mass comes only from its shapes and their densities
- Identical results from identical inputs across the tested platforms, with the platforms
  listed
- Session record and replay
- Grab, carry, rope and ragdoll tools for co-op games
- A Unity package (Windows first) built on a C interface; Unreal later
- A desktop viewer and a smaller web preview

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
