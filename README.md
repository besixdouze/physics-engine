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

Phase 3 is built and its tests pass. Its review by a second reviewer and its approval have
not happened, so it is listed here and not above. Every item names the test that shows it;
the tests are in `acceptance/tests/`. Run them with `cargo test -p phys_acceptance --locked`
(and the same with `--release`).

**There is no collision detection.** Bodies pass through each other and through the ground.
There are no contacts, no joints and no sleeping rules. What exists is the layer under them:

- **Math types** `Vec3`, `Quat`, `Mat3` (crate `phys_math`). Results stay within 4 units in
  the last place of the exact value, 8 for rotating a vector
  (`at_03_03_quaternion_and_matrix_helpers`).
- **One math module for the simulation** (`phys_math::det`): `sin`, `cos`, `tan`, `asin`,
  `acos`, `atan`, `atan2`, `exp`, `ln`, `sqrt`, `min`, `max`, `clamp`, written in plain Rust
  so that it does not call the platform's math library. Within 2 units in the last place of
  an independent reference (`at_03_03_sin_cos_tan_within_2_ulp`,
  `at_03_03_inverse_exp_ln_sqrt_within_their_ulp`,
  `at_03_03_min_max_clamp_follow_the_one_rule`).
- **Mass, centre of mass and the full inertia tensor** of a sphere, a box, a capsule, a
  convex hull and a body made of several shapes, from each shape's density
  (`at_03_02_sphere_box_capsule_closed_forms`,
  `at_03_02_hull_and_compound_against_two_oracles`,
  `at_03_02_compound_without_a_destroyed_part`). A convex hull has at most 64 corners.
- **Bodies that move** (crate `phys_world`): static, kinematic and dynamic bodies under
  gravity, forces, torques, impulses and damping, at a fixed timestep.
  - Free fall (`at_03_01_free_fall_matches_the_integrator`).
  - Free rotation with the full inertia tensor, so a spinning body tumbles as a real one
    does (`at_03_04_intermediate_axis_flip`,
    `at_03_05_free_rotation_keeps_energy_and_momentum`,
    `at_03_06_orientation_update_accuracy`).
  - Forces, torques and impulses (`at_03_11_forces_and_impulses`,
    `at_03_11_force_at_a_point_and_torque_turn_the_body`).
  - Damping (`at_03_13_damping_is_what_the_document_says`).
- **A fixed-step helper** (`FixedStep`) that turns frame times into whole ticks. The same
  ticks give the same state hash at 30, 60 and 144 frames per second and with uneven frames
  (`at_03_07_fixed_step_accumulator`).
- **Saving and restoring the state**: a state hash, a portable image of the world, and a
  snapshot for rollback. A world that is restored and stepped again gives the same hashes as
  the first time (`at_03_08_replay_after_restore_gives_the_same_hashes`,
  `at_03_08_rollback_with_pending_forces_replays_bit_for_bit`,
  `at_03_08_hash_covers_every_field_of_the_schema`).
- **Same input, same bits, on the systems that were compared.** The test
  `at_03_09_same_hashes_run_against_run` writes 661 lines of hashes over math results and
  scene states. The CI job `hashes` compares the files of Windows (x86_64), Linux (x86_64)
  and macOS (arm64), each in a debug and a release build: all six were identical in CI run
  48838042546. **Limits:** these are scenes without contacts and the inputs the test draws;
  wasm32 is built and never run; no other system or processor was compared.
- **Bad input is refused, not stored.** A value that is not a number, a negative radius, a
  hull turned inside out: the call returns an error and the world is unchanged
  (`at_03_12_bad_numbers_are_refused`, `at_03_02_inward_winding_is_refused`). A step whose
  result leaves the range of numbers stops the world with an error instead of going on with
  broken values (`at_03_12_non_finite_state_poisons_the_world`).
- **No memory is allocated inside a step**, from the first step of a world on
  (`at_03_10_no_heap_allocation_in_step`).

**Measured on one PC** (`docs/benchmarks/BENCHMARKS.md`, section 7; Ryzen 5 5600X, one
thread, release build): a step of 1,000 moving bodies with four substeps takes 0.42 ms
(median). At 1,000 bodies, saving a rollback snapshot takes 0.053 ms and restoring one
0.042 ms, for 252,088 bytes; the state hash takes 0.22 ms. These bodies do not collide, so
the numbers say nothing about a scene with contacts.

## Planned (not built)

- Collision between spheres, boxes, capsules and convex hulls, plus static triangle meshes
  for levels
- Contacts, friction, stacking, joints, sleeping, fast-moving bodies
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
