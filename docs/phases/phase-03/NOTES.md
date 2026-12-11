# Phase 03 notes (written by Claude Code; rewritten every run)

- Run type: **build**, on your order of 2026-12-11 and your second message of that day.
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`).
  Effort setting: not known to me.
- Date: 2026-12-11. HEAD at the start: 3165ff2 ("P03 tests locked"). Lock code of the
  order: fd92968bc282. Lock code at the end, printed by the gate check: **c6ca78bcc4cf**
  (your second message had `<PASTE CODE>` where the code belongs, so I could not compare
  the two; please check that this is the code your lock printed).
- The report before this one (plan fix run 4):
  `git show ce98b54:docs/phases/phase-03/NOTES.md`. This file as it stood after step 12,
  with every step's commands and output: `git show da4f398:docs/phases/phase-03/NOTES.md`.

## Result in three lines

1. **All 31 locked Phase 3 tests pass, in debug and in release, on this PC and in CI on
   Windows, Linux and macOS; the state hashes of the three systems are identical** (CI
   run 48838042546, the first green one of Phase 3). No test, tolerance or locked file
   was changed, and the gate check says GREEN.
2. **One thing is NOT RUN: the four N-mutation trials of step 14** (BLOCKED B11). The
   guard refused the `robocopy` you had allowed, and I tried nothing else.
3. **Nineteen choices of mine wait for you (D-038, a to s; none approved but q).** The
   one you flagged: a dynamic body with no shape takes no force (b, below).

## Gate criteria and evidence

Commands, all on this PC (Windows 11, rustc 1.100.1): `cargo test --workspace --locked
--no-fail-fast` and the same with `--release`. The real output is under "Evidence". A
test name is a function in the file named, under `acceptance/tests/`.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G3.1 math against an independent oracle | `p03_math.rs`: `at_03_03_sin_cos_tan_within_2_ulp`, `at_03_03_inverse_exp_ln_sqrt_within_their_ulp`, `at_03_03_min_max_clamp_follow_the_one_rule`, `at_03_03_quaternion_and_matrix_helpers`, `at_03_03_body_point_moves_at_w_cross_r`. `p03_motion.rs`: `at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r`, `at_03_06_orientation_update_accuracy`, the six `at_03_11_*` tests. Measured: "What the tests measured", below | MET on this PC, debug and release |
| G3.2 mass properties of sphere, box, capsule, hull, compound | `p03_mass.rs`: `at_03_02_sphere_box_capsule_closed_forms`, `at_03_02_hull_and_compound_against_two_oracles`, `at_03_02_inward_winding_is_refused`, `at_03_02_compound_without_a_destroyed_part`. `p03_motion.rs`: `at_03_02_a_part_attached_or_removed_keeps_the_motion` | MET on this PC, debug and release |
| G3.3 free fall; convergence | `p03_motion.rs`: `at_03_01_free_fall_matches_the_integrator`, `at_03_06_orientation_update_accuracy` | MET on this PC, debug and release |
| G3.4 intermediate-axis flip; momentum and energy drift | `p03_motion.rs`: `at_03_04_intermediate_axis_flip`, `at_03_05_free_rotation_keeps_energy_and_momentum` | MET on this PC, debug and release |
| G3.5 fixed-step accumulator | `p03_state.rs`: `at_03_07_fixed_step_accumulator` | MET on this PC, debug and release |
| G3.6 state hash and first snapshot | `p03_state.rs`: `at_03_08_replay_after_restore_gives_the_same_hashes`, `at_03_08_hash_covers_every_field_of_the_schema`, `at_03_08_rollback_with_pending_forces_replays_bit_for_bit`, `at_03_08_image_layout_matches_snapshot_md` | MET on this PC, debug and release |
| G3.7 one math module; hashes equal across the CI platforms | One module: `crates/phys_math/src/det/`, and the lint (`cargo clippy --workspace --all-targets --locked -- -D warnings`, exit 0) refuses `std` math in the core crates. On one PC: `p03_determinism.rs`, `at_03_09_same_hashes_run_against_run`; the debug and release hash files are the same (`cmp`, below). Across platforms: the CI job `hashes`, run 48838042546: six files (Windows, Linux, macOS; debug and release), 661 lines each, identical | **MET for the three CI platforms.** wasm32: NOT RUN (row K18) |
| E1 the report of your outside gate has no RED | Yours to run. Mine: `python tools/gate/gate.py check --phase 3 --type build` says `VERDICT: GREEN` with no warning line | NOT RUN (yours) |
| E2 all earlier tests still pass in debug and release | The two commands above: every test of the workspace passes in both. No acceptance test existed before Phase 3. `python tools/gate/selftest.py`: NOT RUN by me on this PC; CI ran it on the three systems, `113/113 checks passed` on each (run 48838042546), and CI's debug and release test steps passed on all three | MET |
| E3 every criterion maps to a named test, command or section | This table | MET |
| E4 save, restore and replay covers every new piece of state | `at_03_08_hash_covers_every_field_of_the_schema` (every field of every record, through the loader), `at_03_08_replay_after_restore_gives_the_same_hashes` (both snapshot kinds), `at_03_08_rollback_with_pending_forces_replays_bit_for_bit`. In the engine one list of fields makes the image, the hash and the rollback snapshot (`crates/phys_world/src/snapshot.rs`), so a field cannot be in one and not in another. Limit: `SNAPSHOT.md` 5, "The limit, stated" | MET on this PC, debug and release |
| E5 hashes match on every CI platform; missing ones listed | The CI job `hashes` (your commit 2105d83). It names wasm32 as not run (row K18). Run 48838042546: `OK: 6 files, 661 lines each, identical line by line.` ("CI", at the end of this file) | **MET for Windows, Linux and macOS.** Missing platform, listed: wasm32 |
| E6 no heap allocation in `World::step()` | `p03_alloc.rs`: `at_03_10_no_heap_allocation_in_step`. It counts from the first step of a world, with bodies added and removed between steps | MET on this PC, debug and release |
| E7 hot-path changes have benchmarks with machine, command and raw output | `docs/benchmarks/BENCHMARKS.md` section 7; six raw files under `docs/benchmarks/raw/`; "Benchmarks", below | MET (one PC) |
| E8 known limits written down; README matches what exists | "Known limits", below; `docs/STATUS.md` rows K6, K11, K17 to K21; README.md, section "Built in phase 3, not yet through its gate": each item names its test | MET, with the deviation named below (the section's place) |
| E9 gate review in a new session | Yours to start | NOT RUN |
| E10 scenes | From Phase 4. There is no viewer | does not apply |
| E11 approval | Yours | NOT RUN |
| AT-03-12, AT-03-13 (no gate number) | `p03_state.rs`: `at_03_12_bad_numbers_are_refused`, `at_03_12_non_finite_state_poisons_the_world`. `p03_motion.rs`: `at_03_13_damping_is_what_the_document_says` | pass, debug and release |
| The four N-mutation trials (PLAN.md section 6; the gate review's, tried once by the build run) | A copy outside the project | **NOT RUN: BLOCKED B11** |

## Review findings handled (fix runs only)

Not a fix run.

## Progress, step by step

| Step | What | Commit |
|---|---|---|
| 1 | `Vec3`, `Quat`, `Mat3` (`phys_math::types`) | 068723f |
| 2 | `det::min`, `max`, `clamp`, `sqrt` | 1b77e56 (**wrong message**, "My slips") |
| 3 | `det::sin`, `cos`, `sin_cos`, `tan`: port of FreeBSD `msun` | 16090e2 |
| 4 | `det::asin`, `acos`, `atan`, `atan2`, `exp`, `ln`: port of FreeBSD `msun` | 947d522 |
| 5 | Mass properties (`phys_math::mass`): closed forms, a closed mesh by signed tetrahedra, the compound sum, the principal frame by 8 Jacobi sweeps | dccecd7 |
| 6 | `phys_collision`: shape data, hull assets (builder, content hash), exact side tests; `phys_math::fnv` | c1aebe9 |
| 7 | `phys_dynamics`: body records and the integrator | 4b39d1f |
| 8 to 11 | `phys_collision`: `ShapeRecord`. `phys_dynamics`: the wake measure. `phys_world`, all of it: commands, the step, schema, image, loader, hash, rollback, poison, `FixedStep` | ca8d88e, 1c1f279 |
| 12 | AT-03-10 and AT-03-09 passed on the code of 1c1f279 with no change. **The run stopped here and told you** | da4f398 (notes) |
| (yours) | `P03-ci.patch` applied and locked | 2105d83 |
| 13 | `tools/bench` (package `phys_bench`), then the first results in `BENCHMARKS.md` | c4ef6c2, 6a2cc0b |
| 14 | README, STATUS, the two spec paragraphs (`DETERMINISM.md` 4: where the math routines come from; `MATH.md` 3.3: the sources), this file. **Not the mutation trials** | the closing commit |

**Steps 8 to 11 are one piece of work in two commits, not four.** I wrote the world as
one piece and compiled it at the end, so I cannot show each step's tests turning green
on their own. The message of 1c1f279 lists the 25 tests.

## Evidence

Windows 11, rustc 1.100.1, 2026-12-11, at the end of the run, with the closing commit's
files in the working tree. Each command was run as written.

    $ cargo fmt --all --check                                             exit 0, no output
    $ cargo clippy --workspace --all-targets --locked -- -D warnings      exit 0
        Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s

    $ cargo test --workspace --locked --no-fail-fast                      exit 0 (debug)
    p03_alloc        test result: ok. 1 passed; 0 failed; 0 ignored; finished in 3.89s
    p03_determinism  test result: ok. 1 passed; 0 failed; 0 ignored; finished in 26.27s
    p03_mass         test result: ok. 4 passed; 0 failed; 0 ignored; finished in 24.55s
    p03_math         test result: ok. 5 passed; 0 failed; 0 ignored; finished in 3.42s
    p03_motion       test result: ok. 13 passed; 0 failed; 0 ignored; finished in 5.99s
    p03_state        test result: ok. 7 passed; 0 failed; 0 ignored; finished in 14.42s
    phys_bench       test result: ok. 8 passed; 0 failed; 0 ignored
    phys_collision   test result: ok. 22 passed; 0 failed; 0 ignored
    phys_dynamics    test result: ok. 26 passed; 0 failed; 0 ignored
    phys_math        test result: ok. 55 passed; 0 failed; 0 ignored
    phys_world       test result: ok. 65 passed; 0 failed; 0 ignored

    $ cargo test --workspace --locked --no-fail-fast --release            exit 0
    p03_alloc        test result: ok. 1 passed; 0 failed; 0 ignored; finished in 0.53s
    p03_determinism  test result: ok. 1 passed; 0 failed; 0 ignored; finished in 2.46s
    p03_mass         test result: ok. 4 passed; 0 failed; 0 ignored; finished in 6.65s
    p03_math         test result: ok. 5 passed; 0 failed; 0 ignored; finished in 0.23s
    p03_motion       test result: ok. 13 passed; 0 failed; 0 ignored; finished in 1.57s
    p03_state        test result: ok. 7 passed; 0 failed; 0 ignored; finished in 1.91s
    phys_bench 8, phys_collision 22, phys_dynamics 26, phys_math 55, phys_world 65: ok, 0 failed

(The lines are shortened: the name in front is the test file or the crate, and "0
measured; 0 filtered out" is cut. The crates with no test, the doc-test lines and the
acceptance crate's empty library each print "0 passed; 0 failed".) **31 of 31 locked
tests, in debug and in release.**

    $ cmp target/tmp/p03-hashes-windows-x86_64-debug.txt target/tmp/p03-hashes-windows-x86_64-release.txt
    exit 0, no output: the two files are the same, byte for byte
    $ wc -lc (the same two files)
       661  52142 target/tmp/p03-hashes-windows-x86_64-debug.txt
       661  52142 target/tmp/p03-hashes-windows-x86_64-release.txt

The gate check, run after the crash on commit 6a2cc0b with the two spec paragraphs
changed, and again on the closing commit's files:

    $ python tools/gate/gate.py check --phase 3 --type build
      running format: cargo fmt --all --check
      running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
      running workspace-tests: cargo test --workspace --locked --no-fail-fast
      running acceptance-debug: cargo test -p phys_acceptance --locked --no-fail-fast
      running acceptance-release: cargo test -p phys_acceptance --release --locked --no-fail-fast
      running core-metadata: cargo metadata --format-version 1 --no-deps

    VERDICT: GREEN
    Lock code: c6ca78bcc4cf

NOT RUN by me: `python tools/gate/selftest.py` (CI runs it); any system but Windows;
wasm32; the mutation trials (B11). **After the PC crash** I checked the repository
before going on: `git fsck` printed no error, the working tree was clean at 6a2cc0b, and
the 13 local commits were all there.

### What the tests measured (debug, three seeds, `--nocapture`; steps 1 to 4)

| Function | Worst error | Limit |
|---|---|---|
| `sin`, `cos`, `tan`, `sin_cos`, `asin`, `acos`, `atan`, `exp`, `ln` | 1.000 ulp | 2 |
| `atan2` | 1.388 ulp | 2 |
| `sqrt` | 0.000 ulp | 0 |
| `Quat * Quat`; `Mat3 * Mat3`; `Mat3::mul_vec3`; `Vec3::dot` | 1.999; 2.000; 1.998; 1.988 ulp | 4 |
| `Vec3::cross`; `Vec3::length`; `Quat::normalized` | 1.000; 0.500; 0.500 ulp | 4 |
| `Quat::rotate`; `to_mat3` then `mul_vec3`; `Quat::turned` | 1.000; 1.711; 0.250 ulp | 8 |

(1.000 means: the result was the `f32` next to the correctly rounded one at least once,
and never further.) Risk R13 of PLAN.md, little room on `rotate`, did not come true: the
test's own reference model measures 5.239 and 7.479 where the engine measures 1.000 and
1.711, because the engine divides by `|q|^2` as `MATH.md` 2.2 writes it.

### The port of the math routines

Source: `github.com/freebsd/freebsd-src`, `lib/msun/src`, pinned at the commit
`c8341e61540641af9bc591794387e679c0a93513`. VERIFIED: I downloaded each file at that
commit and ported from the downloaded text. Fourteen C files in four Rust files under
`crates/phys_math/src/det/` (`rem_pio2.rs`, `trig.rs`, `inverse.rs`, `exp_ln.rs`), each
with Sun's notice and the list of its sources. PLAN.md section 11 lists twelve files;
`s_cosf.c` and `s_tanf.c` are the two more. `DETERMINISM.md` 4 now has the list and what
differs from the source.

### How `phys_world` is made, in short

- **One list of fields** (`snapshot.rs`). A macro makes each record's row type, its
  schema table, its writer and its reader from one list. The image, the state hash, the
  rollback snapshot and `image_schema()` all come from it.
- **The state hash** is FNV-1a, 64 bits, over the same bytes the image has in sections 2
  to 10. A unit test writes the image and hashes those bytes by hand to show it.
- **The rollback snapshot** is those same bytes in a buffer it owns. It allocates while
  the buffer grows, on the first save, and never after.
- **The loader** (`state.rs`) reads untrusted bytes in the stages of `NETCODE.md` 6:
  frame, counts against the bytes and the caller's limits before any memory is taken,
  records, structure, and only then a new world. It checks canonical form by writing
  each record back and comparing bytes. A unit test flips every byte of a sample image
  three ways: every changed image is either refused, or loads and writes back bit for
  bit. (The one exception is the engine version in the header, which the loader does not
  judge, as `NETCODE.md` 5 says.)
- **The step** allocates nothing: the body and shape arrays are made in `World::new`.
- **Every command is all or nothing**: it works on a copy and stores it only if the
  result is finite.

## Deviations from the spec or plan

1. **The mutation trials of step 14 are not run** (B11).
2. **README.md.** PLAN.md step 14 says "README 'What exists today', each item with its
   test". The README's own rule says that section "lists only work that passed its phase
   gate", and Phase 3 has not. So what Phase 3 built is in a section of its own, "Built
   in phase 3, not yet through its gate", each item with its test. At approval the
   section's content moves up. The sentence about Windows, Linux and macOS was written
   after CI had shown it ("CI", below); the commit before said "nothing is claimed
   across systems yet".
3. **Your order says "in phys_math and phys_world"; PLAN.md puts step 6 in
   `phys_collision` and step 7 in `phys_dynamics`.** I followed PLAN.md. Your answer of
   2026-12-11: "following PLAN.md (phys_collision and phys_dynamics too) is correct".
4. **PLAN C9, "every array is sized in `World::new`": the asset list is not** (D-038 n).
   It grows when an asset is registered, never inside a step.
5. `Quat::rotate` and `Quat::to_mat3` divide by `|q|^2`; `Quat::turned` normalises in
   the same `f64` computation. Both are inside the documents' formulas for a unit
   quaternion; neither was needed to pass.
6. **`Cargo.lock` was edited by hand** (with the Edit tool) for the new dependencies
   between the crates and for the new package `phys_bench`, so that `--locked` could
   stay in every command. `cargo ... --locked` accepts the file.
7. **Steps 8 to 11 in two commits** (above). Your order asked for a commit after each
   step.
8. `tools/bench` also depends on `phys_math` and `phys_dynamics` (D-038 s), to time the
   `det::` functions and the integrator alone. `RollbackSnapshot::size_bytes()` is a new
   public call (D-038 r), so that the benchmark reports a snapshot's size from the
   engine and not from arithmetic.
9. Unit tests inside the core crates cannot call `std` math: the gate's lint list
   applies to their test code too. They use identities, integers and their own helpers.
10. The other choices of this run are D-038.

## BLOCKED

**B11 (open): the copy for the N-mutation trials was refused.**

- What: step 14 tries each N-mutation once "in a copy outside the project" (PLAN.md
  section 6). Your message of 2026-12-11 allowed the copy: "you may copy the project to
  a scratch folder outside it for them, using robocopy with /XD target .git, one
  command, no tar."
- The command (PowerShell, one command):
  `robocopy "D:\dev\physics-engine" "<scratch folder>\p03-mut" /E /XD target .git /NFL /NDL /NP /NJH`
  followed by a check of the exit code.
- The guard's answer, word for word: "BLOCKED by guard: 'robocopy' is used on
  D:\dev\physics-engine, a folder that holds protected files (name the files in full,
  not the folder). A shell command must not write a locked file, and the guard cannot
  tell this one from a command that does. Do not work around this with another command,
  a script or a copy. To read a locked file use the Read or Grep tool. If the file is
  wrong, or the guard is mistaken about this command, stop and report BLOCKED with your
  evidence. Only the user can unlock a file or change the guard."
- What happened: nothing was copied. The folder `p03-mut` does not exist. No project
  file and no locked file was touched. I tried no other copy command, no clone and no
  archive.
- Why it is not one of my slips: the command is the one you allowed. It only reads the
  project. The guard refuses it because it names the project folder, which holds
  protected files, and it cannot see which side is written.
- **What I did after it, and why.** I stopped and said so. Then your PC crashed, and you
  wrote "continue, my pc crashed". I read that as the order to finish everything that
  does not need the copy (the spec paragraphs, README, STATUS, this file, the final
  checks, the push and CI), and **not** as an answer about the copy. If you meant the
  run to wait at the refusal, that reading was wrong, and it is mine.
- Options, yours to choose:
  1. **You run the copy yourself**, in the session, with a line that starts with `!`
     (for example `! robocopy "D:\dev\physics-engine" "D:\dev\phase-03-evidence\build-mut" /E /XD target .git`),
     and tell me the folder. I then run the four trials there and add the results here.
  2. **You allow another way to get a copy**, by name: a `git clone` of the project
     into the scratch folder (STATUS, "Work on locked files is done in a clone outside
     the project", has used it before without a refusal).
  3. **The trials are left to the gate review**, which owns them (PLAN.md section 6).
     The review then starts cold on them; `docs/STATUS.md`, "For the Phase 3 gate
     review", says exactly what the build run meant to change for each.
  4. You change the guard so that `robocopy` with the project as its source is allowed.
- What I would do: 3 or 1. The trials check the tests, not the engine. The tests are
  locked, were reviewed twice, and were tried against 37 fake engines in the plan fix
  runs 3 and 4 (36 fail a test; the one that fails none is row K20). The gate review
  has to do the trials itself in any case.

**B2 is closed:** you applied `P03-ci.patch` and locked (commit 2105d83).

## My slips

1. **Commit 1b77e56 is step 2 and carries step 1's message.** The message file was not
   rewritten before the commit ran. The content is right: `crates/phys_math/src/det.rs`
   only. **Your order of 2026-12-11: "do NOT rewrite history. Leave it and note the
   wrong message in NOTES.md."** So it stays: read 1b77e56 as "P03 build step 2:
   `det::min`, `max`, `clamp`, `sqrt`". The message of 16090e2 says so too.
2. **One guard refusal that was my own slip:** I named a locked support file in a shell
   command with `sed` to read some lines. Refused; redone once with the Grep tool, by
   your rule; nothing was written.
3. In the summary of my first stop I listed the D-038 choices with the shapeless body
   first, so your "Flag a)" names the list's first item, which is **point b** of D-038.
   D-038's approval line says so.

## Known limits

1. **Nothing collides.** No broad-phase, no contacts, no joints, no sleeping rules (the
   sleep flag is stored and nothing sets it but a call). Phases 4 to 9.
2. **FLAGGED, D-038 b: a dynamic body with no shape has no mass. It falls under gravity
   and takes no force, torque or impulse** (the call returns `Ok` and stores nothing).
   Mass comes from the shapes' densities (D-033), and a body without a shape has none.
   **Your remark: "in Unity a Rigidbody with no collider still responds to forces with
   its set mass, so this may need an explicit mass in a later phase."** A Unity
   developer who creates the Rigidbody first and the colliders later, or uses a
   Rigidbody with no collider, would see `AddForce` do nothing. An explicit mass would
   be new state in the image and the hash. Not approved; row K21 of STATUS.
3. **Three systems, and one PC for the rest.** The tests and the hash comparison ran on
   this PC and on CI's Windows, Linux and macOS ("CI"). The benchmarks and the measured
   ulp tables are from this PC only. wasm32 is not run anywhere (row K18).
4. **A math module made of `std` calls would pass every test on one PC** (row K20). The
   module here calls none; the lint is what shows it, and the CI comparison.
5. **No world bound** (row K19): a body at any finite position loads and steps. Phase 4.
6. **The hull builder tests each point against every face so far.** Fine for a
   collision mesh; slow for 100,000 points. Not measured.
7. **Default capacities take 2,654,208 bytes** before any asset (8,192 bodies, 16,384
   shapes; a unit test holds the number). The asset list grows as assets are registered.
8. **The tick counter does not wrap.** At its end the step returns `Unsupported` (D-038
   i). At 60 Hz that is far beyond any session.
9. **The benchmarks are of bodies that do not touch.** They are a floor, not a
   prediction for a scene with contacts. Nothing was profiled or optimised.
10. **The rational turn of `MATH.md` 3.3 is this project's own variant** (row K6). The
    three tests pass; no paper I opened has it.

## Benchmarks

- Machine: AMD Ryzen 5 5600X (6 cores, 12 logical), 34,262,806,528 bytes of memory,
  Windows 11 Home 10.0.26300, power plan "High performance". rustc 1.100.1 (20ddd0171
  2026-11-25), release profile, no `RUSTFLAGS`, no cargo config file. One thread.
- Commit c4ef6c2, working tree clean. Same engine code as the tests.
- Command, once for each mode (`det`, `products`, `integrate`, `step`, `hash`,
  `snapshots`):
  `cargo run --release --locked -q -p phys_bench -- <mode> --out docs/benchmarks/raw/p03-2026-12-11-<mode>.csv`
- Raw output: the six files `docs/benchmarks/raw/p03-2026-12-11-*.csv`, written by the
  runner itself. Each has every one of the 5 runs and the median row.
- Tables and how to read them: `docs/benchmarks/BENCHMARKS.md` section 7.

Medians of 5 runs of 1,000 samples, after 100 warm-up samples:

| What | 100 bodies | 200 | 500 | 1,000 |
|---|---|---|---|---|
| `World::step`, 60 Hz, 4 substeps, all awake | 41.8 µs | 83.5 µs | 208.8 µs | 418.4 µs |
| `state_hash` | 22.1 µs | 44.2 µs | 110.4 µs | 220.8 µs |

At 1,000 bodies: `save_rollback` 53.0 µs for 252,088 bytes; `restore_rollback` 42.1 µs;
`write_image` 55.1 µs for 252,408 bytes; `read_image` 174.5 µs. No step was refused and
no tick took over 16.7 ms.

- **The cost of the `f64` sums of products (D-033, point 10; D-034 d): 1.35 to 2.05
  times a plain `f32` formula, 0.2 to 1.9 ns more per call.** The plain formulas are in
  the runner and are labelled as not engine code.
- The integrator alone: 122.9 ns for a body with unequal moments in one substep, 16.8
  ns with equal moments, 134.6 ns with a force and a torque.
- The `det::` functions against `std` (per call): `sin` of a small angle 3.10 against
  3.37 ns; `sin` up to 1e5 14.08 against 3.64; `sin` near 1e29 65.92 against 8.63;
  `atan2` 13.49 against 7.96; `exp` 4.68 against 1.67; `sqrt` 0.27 against 0.28.
- **What stands out:** the hash costs 0.876 ns per byte, about half of a step of the
  same world. FNV-1a reads one byte at a time. It is the hash `DETERMINISM.md` 5
  proposes; I changed nothing.
- NOT RUN: any other machine; a profile; rows of `BENCHMARKS.md` other than B5 and B6.

## Scenes to open

None. There is no viewer before Phase 4.

## What I am least sure about

1. **The reduction of large angles** (`rem_pio2.rs`). The source has two open-ended
   loops; my port gives each a bound so that no index can leave its array. I derived
   the bounds from the source's table sizes and did not prove them. AT-03-03 passes over
   its inputs, and `sin` near 1e29 is slow (above), which is where this code runs.
2. **The hull builder's `f64` filter.** The error bound (`2^-49` of the sum of the
   absolute terms) is my own derivation in the file. If it were too small, a side test
   could answer wrongly without going to the exact path. No test would show that except
   by an open hull.
3. **What the agreement of the three systems is worth.** They agree on 661 lines, and
   that is as far as the claim goes: the inputs are the test's (three seeds), the scenes
   have no contacts, and two of the three systems are x86_64. An input that the test
   does not draw could still differ; I know of none.
4. **The D-038 choices**, most of all: the shapeless body (b); a velocity given to a
   static body is checked and dropped (c); a push whose result is not finite is refused
   with `InvalidArgument` and does not poison the world (d); what `WakeMode::Auto`
   counts as a change (h); the snapshot's assets must be the world's first assets, slot
   for slot (l); the asset list grows lazily (n); a pending force is kept when the
   centre of mass moves (o).
5. **The FNV-1a test vectors** in `phys_math::fnv` are written from memory of the
   authors' list. UNVERIFIED: I did not open the list in this run. The locked layout
   test computes the hash with its own code and agrees.
6. **The benchmark's reading of rule 3** of `BENCHMARKS.md` ("awake bodies with every
   timing"): I record the smallest and largest awake count over a run's timed ticks,
   not one count per tick.
7. **The timings of `read_image`** spread more between runs than the others, and I do
   not know why. Nothing was profiled.
8. **Steps 8 to 11 were compiled once, at the end.** The tests pass, but no test of
   mine ran against a half-built world, so a mistake that two parts share would not
   have shown between steps.

## Questions for the user

1. **B11:** which option for the mutation trials?
2. **The lock code:** the gate prints c6ca78bcc4cf. Is that the code of your lock?
3. **README:** is a section of its own for Phase 3, below "What exists today", what you
   want until approval?
4. **D-038 r and s** came after your message: a public `RollbackSnapshot::size_bytes()`
   and two more dependencies of `tools/bench`. They go to the gate review with the
   other seventeen unless you say otherwise.

## Plain-language explanation

**The main idea.** Phase 3 builds the part of a physics engine that needs no collisions:
bodies that have a mass and a shape, fall, spin and are pushed, at a fixed timestep. The
hard requirement is that the same inputs give exactly the same bits every time, on every
machine, so that two players' games can stay in step and a game can rewind and replay.
Three things make that possible. First, the engine does not use the computer's own
`sin` and `cos`, which differ from system to system: it has its own, written in plain
arithmetic that every processor does the same way. Second, the whole state of the world
can be written out as bytes in one fixed order, and a short number computed from those
bytes (the state hash) tells two worlds apart: same hash, same state. Third, a snapshot
is those same bytes kept aside, so a restore puts back everything, also a push that was
waiting for the next step. The spinning is done with the real shape of the body (its
full inertia), which is why a thrown phone-shaped box flips over the way a real one
does.

**Three questions to check your understanding.**

1. Two PCs run the same scene with the same inputs and their hashes differ at tick 500.
   Name two different kinds of cause that this phase's design is meant to rule out, and
   say which check catches each.
2. Why does the rollback snapshot hold a force that was applied but not yet used? What
   would a player see if it did not?
3. A box is 1 by 2 by 4 metres and spins about its middle-length axis. A sphere spins
   about any axis. Which one needs the "full inertia" this phase built, and what would
   an engine with one number for inertia show instead?

## CI

**Run 48838042546 on commit 34447c1 (the push of 2026-12-11, 14 commits): success. All
four jobs passed. It is the first green CI run of Phase 3, and the first run of the job
`hashes`.**

    $ gh run view 48838042546 --json jobs       (name | status | conclusion)
    checks (ubuntu-latest) | completed | success
    checks (macos-latest) | completed | success
    checks (windows-latest) | completed | success
    state hashes equal on every platform | completed | success

- **Each of the three `checks` jobs ran every step, and every step passed:** Format,
  Lint, Tests (debug), Tests (release), Upload the state hashes, Build for wasm32, Gate
  self-test. The self-test printed `113/113 checks passed` on each system. No job was
  cancelled, so nothing had to be rerun.
- **The new job `hashes`** ("state hashes equal on every platform"), its own lines:

        present     p03-hashes-windows-x86_64-debug.txt  (52142 bytes)
        present     p03-hashes-windows-x86_64-release.txt  (52142 bytes)
        present     p03-hashes-linux-x86_64-debug.txt  (52142 bytes)
        present     p03-hashes-linux-x86_64-release.txt  (52142 bytes)
        present     p03-hashes-macos-aarch64-debug.txt  (52142 bytes)
        present     p03-hashes-macos-aarch64-release.txt  (52142 bytes)
        NOT RUN     wasm32, debug and release: built by the checks job, never run (no test runner in CI)
        identical   p03-hashes-linux-x86_64-release.txt  and  p03-hashes-linux-x86_64-debug.txt  (661 lines)
        identical   p03-hashes-macos-aarch64-debug.txt  and  p03-hashes-linux-x86_64-debug.txt  (661 lines)
        identical   p03-hashes-macos-aarch64-release.txt  and  p03-hashes-linux-x86_64-debug.txt  (661 lines)
        identical   p03-hashes-windows-x86_64-debug.txt  and  p03-hashes-linux-x86_64-debug.txt  (661 lines)
        identical   p03-hashes-windows-x86_64-release.txt  and  p03-hashes-linux-x86_64-debug.txt  (661 lines)
      OK: 6 files, 661 lines each, identical line by line.

- **One more check of mine:** I downloaded CI's four Linux and macOS files to the
  scratch folder and compared each with this PC's file (`cmp`): the same, byte for byte.
  So this PC, CI's Windows, CI's Linux (x86_64) and CI's macOS (arm64) agree on all 661
  lines, in debug and in release. The lines cover the results of the math module (28
  lines for each seed) and the scenes.
- **What this does not show:** wasm32 (not run anywhere; row K18); any processor or
  system outside these three; and the engine once it has contacts.
- **The patch itself worked as written**: it had never run on GitHub before (B2).
- The commit that records this result starts one more CI run. It changes documents
  only. Its result is in my closing message, not in this file.
