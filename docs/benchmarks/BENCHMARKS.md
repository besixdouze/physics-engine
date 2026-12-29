# Benchmark plan

Phase 1, written 2026-12-02 as a plan with no results. **Since Phase 3 (2026-12-11) it
has its first results: section 7. Phase 4 (2026-12-15 and 16) is section 8. Phase 5
(2026-12-23), the C interface, is section 9. A profile of the broad-phase (2026-12-24) is
section 10. The contact stage of two other engines (2026-12-24) is section 11. The
broad-phase with its trees arranged anew (2026-12-28) is section 12, and the narrow-phase
of this engine (2026-12-28) is section 13.** Every other result cell still says NOT RUN.
A number appears in this file only together with the command that produced it and a link to
its raw output.

## 1. Rules for every benchmark

1. **Same engine code** as the tests, the sandbox and the Unity package. Release build.
   No benchmark-only switches (CLAUDE.md rule 8).
2. **Recorded with every result:** CPU, memory, operating system, Rust version, build
   profile and flags, thread count, commit, determinism version, the exact command, and
   the path of the raw output under `docs/benchmarks/raw/`.
3. **Awake bodies are reported with every timing.** A scene that has fallen asleep looks
   fast and proves nothing (RESEARCH.md section 9). Timed scenes run with sleeping
   disabled unless the row says otherwise, and the awake count is printed per sample.
4. **What is reported:** median and 99th percentile step time over at least 1,000 ticks
   after 100 warm-up ticks, the worst single tick, and the count of ticks over 16.7 ms.
   Never a mean alone.
5. **A step that was refused** for capacity is counted and shown, not left out.
6. **Timings do not repeat exactly.** Each is the median of 5 runs, and the spread is
   shown.
7. **Other engines** are measured only in `tools/comparison`, on the same scene
   definition, same machine, with their version and settings stated. Agreement or a
   faster number is evidence, not proof (BRIEF section 11). Their published numbers are
   never mixed with ours in one table.
8. **Profile before optimising** (G15.1). Each optimisation has before and after numbers
   and unchanged hashes (G15.2).

Machine for all rows unless stated: yours (D-003: Ryzen 5 5600X, Windows 11).
Tool [PROPOSED]: `criterion` for micro-benchmarks; `tools/bench` (a plain runner that
writes CSV) for whole scenes. **Phase 3:** `tools/bench` exists (package `phys_bench`).
It has no third-party crate (`docs/DECISIONS.md` D-033, point 15), so `criterion` is not
used yet and the small functions are timed by the same runner, in passes of 8,192 calls.

## 2. Scenes and measurements

| ID | Scene | What is measured | First run in | Result |
|---|---|---|---|---|
| B1 | 1,000 mixed bodies kept awake: a pile in a slowly tilting container, sleeping disabled | step time (median, p99, worst), per-stage breakdown, manifolds | phase 9; again phase 15 | NOT RUN |
| B2 | 5,000-body pile settling (AT-09-04 scene) | step time while awake, step time asleep, memory in use, peak manifolds | phase 9 | NOT RUN |
| B3 | 200 awake bodies: a co-op room (stack, ragdoll, carried box, rope) | step time | phase 9; phase 14 | NOT RUN |
| B4 | Re-simulation: restore, then 5, 10 and 25 ticks, at 100, 200, 500 and 1,000 awake bodies | total time per rollback; share spent on save and restore | phase 14 (G14.6) | NOT RUN |
| B5 | Snapshots at the same four body counts | save time, restore time and size in bytes, for the in-process snapshot and the portable image separately | phase 3 (first), phase 14 | **Phase 3: section 7.2** (bodies in free flight; no contacts, joints or events exist yet). **Phase 4: section 8.4.** Phase 14: NOT RUN |
| B6 | State hash at the same counts | time per hash | phase 3 | **Phase 3: section 7.3. Phase 4: section 8.5** |
| B7 | Broad-phase alone: 10,000 moving boxes, sizes 0.1 to 10 m | time to produce the sorted pair list; pairs | phase 4 | **Phase 4: section 8.1; Phase 6: section 12 (21.6 ms where it was 128).** The whole step is timed, with and without the shapes: the engine has no call for the broad-phase alone |
| B8 | Narrow-phase per pair kind, random poses | time per pair for each of the 10 pairs and for mesh triangles | phase 6, phase 7 | **Phase 6: section 13**, the 10 pairs. Mesh triangles, phase 7: NOT RUN |
| B9 | Solver prototypes on scene B1 (`MATH.md` 8.7, scene 9) | median step time per candidate (this sets the equal-cost budget). Added in fix run 6 (gate item G1.8; unreviewed (fix run 6)): also the share of the step spent in the friction rule at the limit (`MATH.md` 9.1: five Newton steps, 166 operations per pass, counted by the check script and never timed) | phase 8 (G8.1) | NOT RUN |
| B10 | Continuous collision: 100 fast bodies in a room | sweep time per tick; sweeps; iteration-limit hits | phase 10 | NOT RUN |
| B11 | The C interface: copy 5,000 body states; set 1,000 states | time per call; managed allocation per frame in Unity | phase 11 (G11.4) | NOT RUN |
| B12 | Loading a portable image, with validation | time against size; time for rejected images | phase 14 | NOT RUN |
| B13 | Thread scaling on B1 and B2 with 1, 2, 4, 6 and 12 threads | step time; hashes equal across counts | phase 15 | NOT RUN |
| B14 | B1, B2 and B3 on Rapier and, if a C toolchain is available, Box3D or Jolt | the same measurements, their settings stated | when `tools/comparison` exists (phase 2 on) | NOT RUN |
| B15 | Kill tests KT-2 and KT-3 (`ACCEPTANCE.md` 2) | not a timing: pass or fail with the listed values. Added in fix run 6 (the user's decision of 2026-12-04, D-023, point 1 c; unreviewed (fix run 6)): the G2.7 report states this engine's expected result next to each outside engine's result. For KT-2 with 20 cubes that expected result is a FAIL by tipping (`ACCEPTANCE.md` section 2, KT-2); it comes from models and statics and is not a measurement | phase 2 (G2.7) | NOT RUN |

## 3. Goals to report as met or missed (G15.4)

These are goals from BRIEF section 8 and BRIEF_CHANGES.md. None is a claim.

| Goal | Source | Status |
|---|---|---|
| 1,000 awake bodies within 8 ms per 60 Hz tick on your machine (scene B1) | BRIEF section 8 [PROPOSED] | NOT RUN |
| 5,000-body pile settles; step time awake and asleep and memory reported (B2) | BRIEF section 8, G9.4 | NOT RUN |
| Rollback goal: 200 awake bodies in 0.5 ms per tick (B3) | BC-02 [PROPOSED placeholder; replaced by the phase 8 prototype numbers]. In `P01-brief.patch`, not yet in the brief | NOT RUN |
| No heap allocation in `World::step()` | BRIEF section 8, E6 | Phase 3: the test `at_03_10_no_heap_allocation_in_step` (`acceptance/tests/p03_alloc.rs`) passes in debug and in release. It is a test, not a timing, and it covers the step as it is in Phase 3: no collision and no solver. Phase 4: `at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4` (`acceptance/tests/p04_alloc.rs`) passes in debug and in release: the step with its broad-phase, while the host creates, destroys and moves bodies between the steps. It counts `World::step()` only, not the queries, and there is still no narrow-phase and no solver |

Reminder of the arithmetic (RESEARCH.md section 11, not a measurement): a rollback of `k`
ticks costs at least `(k + 1)` steps. An engine that only just meets 8 ms can roll back
at most one tick inside a 16.7 ms frame (2 x 8 = 16 ms, before the cost of save and
restore) and not two (24 ms). That is why B3 and B4 exist next to B1. (The first text said
it could not roll back at all, against BRIEF_CHANGES.md BC-02; corrected in the fix run
for review finding R21.)

## 4. What these benchmarks will not show

- That the engine is "fast". Only how it does on these scenes on one machine.
- Anything about networks. B4 and B5 are costs on one machine; the netlab (G14.5) measures
  corrections.
- Anything about drawing. Draw calls and frame time belong to the viewer (phases 4, 17).

## 5. Layout arithmetic that is not a benchmark

`docs/spec/check_spec_math.py`, section N, adds up the field lists of `NETCODE.md`
section 3: 156 bytes per body, 128 per shape, 264 per four-point manifold (248 before the
fix run, when the stored tangent impulse grew from two numbers to three). It is a sum of
field sizes I wrote down, with an assumed three manifolds per body for the totals. B2 and B5 replace it with measurements.

Phase 3 (section 7.2) measured the first of them: the image of 1,000 bodies with 1,200
shapes holds 252,088 bytes of state. That is 156 bytes for each body, as the sum above
says, and 80 bytes for each shape (`docs/spec/SNAPSHOT.md` 4), not the 128 of the Phase 1
sum. Manifolds do not exist yet.

## 6. Under Path B (build on Box3D or Rapier)

All rows stay, and they would measure the chosen engine plus this project's layer. B8, B9
and B13 lose their purpose (no narrow-phase, solver or threading of our own to tune). B14
becomes the main table.

## 7. Results: Phase 3 (2026-12-11)

**What these numbers are.** One machine, one day, bodies in free flight. The engine has
no collision, no solver and no sleeping yet, so nothing here says how fast a game scene
will be. They are the first measurements of the paths Phase 3 added, taken so that later
phases have something to compare with. Nothing was optimised.

- Machine: AMD Ryzen 5 5600X (6 cores, 12 logical), 34,262,806,528 bytes of memory,
  Windows 11 Home 10.0.26300, power plan "High performance".
- Build: rustc 1.100.1 (20ddd0171 2026-11-25), `cargo` release profile with its
  defaults, no `RUSTFLAGS`, no cargo config file. One thread.
- Commit: c4ef6c2, working tree clean. Image format version 1, determinism version 1.
- Command, once for each mode (`det`, `products`, `integrate`, `step`, `hash`,
  `snapshots`), with the machine facts above passed as `--note` texts:
  `cargo run --release --locked -q -p phys_bench -- <mode> --out docs/benchmarks/raw/p03-2026-12-11-<mode>.csv`
- Raw output: `docs/benchmarks/raw/p03-2026-12-11-<mode>.csv`, six files. Each holds its
  own notes, one row for each of the 5 runs, and one row "median-of-5".
- Every timing: 100 calls that are not timed, then 1,000 samples timed one by one, 5
  runs. Below, "median" is the median of the 5 run medians, "spread" is the smallest and
  the largest of those 5, "p99" is the median of the 5 runs' 99th percentiles, and
  "worst" is the worst single sample of all 5,000.
- The clock counts in steps of 100 ns on this machine.
- Other programs were running on the PC (an editor, this session). The worst samples
  show it; the medians hardly move between runs.

**The scene** of 7.1 to 7.3 (`build_scene` in `tools/bench/src/main.rs`): dynamic bodies
with seeded places, rotations and velocities; a sphere, a box, a capsule and a convex
hull in turn; every fifth body has a second shape; every third has damping; 60 Hz, 4
substeps, gravity on. Before every tick, outside the timing, every tenth body gets a
force off its centre and a torque. Every body is awake in every tick.

### 7.1 `World::step` (not a row of section 2; PLAN.md, step 13)

Raw: `raw/p03-2026-12-11-step.csv`. Times in microseconds.

| Bodies | Awake (min to max) | Median | Spread | p99 | Worst | Ticks over 16.7 ms | Refused steps | ns for one body in one substep |
|---|---|---|---|---|---|---|---|---|
| 100 | 100 to 100 | 41.8 | 41.8 to 41.8 | 52.2 | 802.4 | 0 of 5,000 | 0 | 104.5 |
| 200 | 200 to 200 | 83.5 | 83.5 to 83.5 | 97.6 | 272.1 | 0 of 5,000 | 0 | 104.4 |
| 500 | 500 to 500 | 208.8 | 208.8 to 208.9 | 270.7 | 500.3 | 0 of 5,000 | 0 | 104.4 |
| 1,000 | 1,000 to 1,000 | 418.4 | 418.1 to 422.0 | 515.4 | 1,179.7 | 0 of 5,000 | 0 | 104.6 |

The integrator alone (`phys_dynamics::integrate`, 1,024 bodies in a pass, one substep;
raw: `raw/p03-2026-12-11-integrate.csv`):

| Bodies of the pass | ns for one body in one substep (median) | Pass: median, spread, p99, worst (microseconds) |
|---|---|---|
| Free flight, three unequal moments | 122.9 | 125.8; 125.8 to 125.8; 157.3; 286.7 |
| Free flight, three equal moments (spheres) | 16.8 | 17.2; 17.2 to 17.2; 27.2; 99.2 |
| A force, a torque and damping; three unequal moments | 134.6 | 137.8; 137.8 to 137.9; 174.6; 300.5 |

What it says: the time grows in step with the body count, and almost all of it is the
free rotation of a body with unequal moments (`MATH.md` 3.3: five turns, computed in
`f64`). A sphere costs a seventh of that.

### 7.2 Row B5: snapshots

Raw: `raw/p03-2026-12-11-snapshots.csv`. The world is the scene after 100 ticks. Times in
microseconds. "Bytes" is what the call writes or reads.

| Call | Bodies | Bytes | Median | Spread | p99 | Worst |
|---|---|---|---|---|---|---|
| `save_rollback` (in-process) | 100 | 25,288 | 5.0 | 5.0 to 5.0 | 6.7 | 74.8 |
| | 200 | 50,488 | 10.6 | 10.5 to 10.6 | 14.2 | 170.0 |
| | 500 | 126,088 | 25.5 | 25.5 to 26.0 | 38.1 | 141.6 |
| | 1,000 | 252,088 | 53.0 | 52.9 to 53.5 | 80.2 | 232.2 |
| `restore_rollback` (in-process) | 100 | 25,288 | 4.3 | 4.3 to 4.4 | 6.0 | 60.1 |
| | 200 | 50,488 | 8.4 | 8.4 to 8.5 | 12.5 | 78.1 |
| | 500 | 126,088 | 21.0 | 21.0 to 21.1 | 29.8 | 116.7 |
| | 1,000 | 252,088 | 42.1 | 42.1 to 42.3 | 67.6 | 185.9 |
| `write_image` (portable) | 100 | 25,608 | 5.4 | 5.4 to 5.5 | 6.5 | 71.0 |
| | 200 | 50,808 | 10.9 | 10.9 to 11.0 | 15.2 | 142.2 |
| | 500 | 126,408 | 27.7 | 27.7 to 27.8 | 43.8 | 474.5 |
| | 1,000 | 252,408 | 55.1 | 55.0 to 55.1 | 84.4 | 169.0 |
| `read_image` (portable, with every check, into a new world) | 100 | 25,608 | 17.9 | 17.8 to 18.4 | 30.8 | 139.7 |
| | 200 | 50,808 | 35.1 | 35.0 to 47.8 | 62.8 | 235.0 |
| | 500 | 126,408 | 86.8 | 86.7 to 87.3 | 153.8 | 251.2 |
| | 1,000 | 252,408 | 174.5 | 174.1 to 256.8 | 296.1 | 928.7 |

- The in-process snapshot holds the same bytes as sections 2 to 10 of the image
  (`docs/DECISIONS.md` D-038 k), so it is 320 bytes smaller than the image: the image's
  header and end.
- At 1,000 bodies a save and a restore together take 95 microseconds, against 418 for
  one step. Section 3 has the arithmetic of a rollback; these are its first two terms
  for a world with no contacts.
- `read_image` allocates a new world in every call; the other three allocate nothing
  once the buffers have their size. Two of its run medians were slower than the rest
  (the spread at 200 and at 1,000 bodies); the cause was not looked for.
- The runner checked at every count that a restore after 3 more ticks gives the saved
  hash, and that the world loaded from the image has the saved hash.

### 7.3 Row B6: the state hash

Raw: `raw/p03-2026-12-11-hash.csv`. `World::state_hash()` of the same worlds. Times in
microseconds.

| Bodies | Bytes hashed | Median | Spread | p99 | Worst | ns for one byte |
|---|---|---|---|---|---|---|
| 100 | 25,288 | 22.1 | 22.1 to 22.1 | 24.4 | 115.8 | 0.874 |
| 200 | 50,488 | 44.2 | 44.2 to 44.2 | 55.0 | 153.3 | 0.875 |
| 500 | 126,088 | 110.4 | 110.4 to 110.4 | 132.1 | 582.7 | 0.876 |
| 1,000 | 252,088 | 220.8 | 220.8 to 221.0 | 276.0 | 535.6 | 0.876 |

What it says: **the hash is the slowest thing measured here for its size.** At 1,000
bodies one hash takes 221 microseconds, which is more than half of a step (418) and four
times a save (53). FNV-1a takes one byte at a time (`docs/spec/DETERMINISM.md` 5 names
the function). A game that hashes every tick pays this every tick. Not optimised, and
not profiled: this is the one number of Phase 3 I would look at first in Phase 15.

### 7.4 The `det::` functions (not a row of section 2; the Phase 3 build order)

Raw: `raw/p03-2026-12-11-det.csv`. One sample is a pass of 8,192 calls over seeded
inputs; the table gives the median time for one call in nanoseconds. "std" is the `f32`
method of the Rust standard library on this machine, timed for comparison only: the
engine never calls it, and its results differ between platforms.

| Function, inputs | `det::` | std |
|---|---|---|
| `sin`, \|x\| up to 3.2 | 3.10 | 3.37 |
| `sin`, \|x\| up to 1e5 | 14.08 | 3.64 |
| `sin`, x from 1e29 to 1e30 | 65.92 | 8.63 |
| `cos`, \|x\| up to 3.2 | 3.11 | 3.06 |
| `cos`, \|x\| up to 1e5 | 14.16 | 3.43 |
| `tan`, \|x\| up to 3.2 | 2.61 | 3.53 |
| `tan`, \|x\| up to 1e5 | 7.83 | 3.92 |
| `sin_cos`, \|x\| up to 3.2 | 8.30 | 6.34 |
| `sin_cos`, \|x\| up to 1e5 | 14.82 | 6.92 |
| `asin`, \|x\| up to 1 | 3.78 | 4.11 |
| `acos`, \|x\| up to 1 | 3.46 | 3.76 |
| `atan`, \|x\| up to 10 | 4.14 | 4.05 |
| `atan2`, both up to 10 | 13.49 | 7.96 |
| `exp`, \|x\| up to 20 | 4.68 | 1.67 |
| `ln`, x from 1e-3 to 1e3 | 4.08 | 2.43 |
| `sqrt`, x from 1e-3 to 1e3 | 0.27 | 0.28 |
| `min`, both up to 10 | 0.20 | 0.13 |
| `max`, both up to 10 | 0.20 | 0.13 |
| `clamp`, low below 0 below high | 1.66 | 0.44 |

- These are times in a loop over independent inputs. The processor works on several
  calls at once and the compiler may use vector instructions, so one call inside a longer
  computation can cost more.
- For angles of a turn or so, `det::sin`, `cos` and `tan` cost what the library's cost.
  For large arguments they cost 2 to 8 times as much. Why was not profiled. No Phase 3
  code calls them: the integrator uses the rational turn of `MATH.md` 3.3 and no
  trigonometry.
- `sin_cos` costs more than `sin` and `cos` one after the other at small angles (8.30
  against 3.10 + 3.11). It is correct and it is not yet worth calling for speed.
- The 5 medians of every `det::` row lie within 8% of each other (`acos` is the widest).
  Three std rows were wider (`sin` up to 1e5, `sin` from 1e29, `atan2`); the raw file
  has them.

### 7.5 Sums of products in `f64` against plain `f32` (D-033, point 10)

Raw: `raw/p03-2026-12-11-products.csv`. The engine computes a sum of products of `f32`
numbers in `f64` and rounds once. "Plain `f32`" is the same formula with every sum in
`f32`; it is written in the runner for this comparison only and is not engine code.
Median time for one call in nanoseconds, in passes of 8,192 calls.

| Formula | Engine (`f64` sums) | Plain `f32` | Engine over plain |
|---|---|---|---|
| `Vec3::dot` | 0.891 | 0.659 | 1.35 |
| `Vec3::cross` | 1.123 | 0.708 | 1.59 |
| `Vec3::length` | 0.977 | 0.476 | 2.05 |
| `Quat * Quat` | 2.393 | 1.355 | 1.77 |
| `Quat::rotate` | 3.992 | 2.246 | 1.78 |
| `Quat::turned` | 4.211 | 2.344 | 1.80 |
| `Mat3::mul_vec3` | 2.087 | 1.318 | 1.58 |
| `Mat3 * Mat3` | 4.260 | 2.612 | 1.63 |

- **The cost: 1.35 to 2.05 times the plain formula, which is 0.2 to 1.9 ns more for one
  call** in these loops (the note on loops in 7.4 holds here too).
- What it buys is in `docs/DECISIONS.md` D-033, point 10: a plain `f32` quaternion
  product can be 5.5 ulp off, and AT-03-03 allows 4.
- **Not measured: what the `f64` arithmetic costs in a whole step.** The integrator
  computes in `f64` throughout and there is no `f32` integrator to compare it with.
  Writing one would be a second copy of engine code. For scale: one body in one substep
  takes 123 ns (7.1), and the eight formulas above take 0.9 to 4.3 ns each.

### 7.6 Not run

- B1 to B4 and B7 to B15: their phases have not come.
- Any machine but this one; any build with other flags.
- A profile. No number above was explained by measurement; where a reason is given, it
  is marked as not profiled.
- The per-stage breakdown of a step: the Phase 3 step has one stage that does work.

## 8. Results: Phase 4 (2026-12-15 and 2026-12-16)

**In short.** The step now finds the candidate pairs and keeps the boxes, and that costs
more than the motion itself. For 1,000 bodies the step of the Phase 3 scene takes 4.6 times
as long as in Phase 3, and saving and restoring a rollback snapshot 1.3 times as long each.
At 10,000 overlapping boxes one step takes 110 ms, which is far over the 16.7 ms of a tick.
Nothing was optimised. There is still no contact, no solver and no sleeping, so none of this
says how fast a game scene will be.

- Machine, build, clock and counting: as in section 7 (the raw files hold them again).
  Image format version 2, determinism version 2.
- Commit: ad3b1a8. The runs of 2026-12-15 began with a clean working tree. The mode
  `pairs` was run again on 2026-12-16, because a closed session had ended its first run;
  no tracked file was changed then, and the files of the viewer lay untracked beside it,
  not compiled.
- Command, once for each mode (`step`, `snapshots`, `hash`, `refit`, `queries`, `pairs`),
  with the machine facts as `--note` texts:
  `cargo run --release --locked -q -p phys_bench -- <mode> --out docs/benchmarks/raw/p04-<date>-<mode>.csv`
- Raw output: `raw/p04-2026-12-15-{step,snapshots,hash,refit,queries}.csv` and
  `raw/p04-2026-12-16-pairs.csv`.
- **The mode `snapshots` was run a second time, on commit 8b0428b** (clean working tree,
  2026-12-16): `raw/p04-2026-12-16-snapshots.csv`. Until that commit a restore built the
  trees anew; now it copies them. Section 8.4 shows both runs. The commit changed
  nothing that a step, a hash or a query runs, so those were not measured again.

### 8.1 Row B7: the broad-phase on boxes that overlap

Raw: `raw/p04-2026-12-16-pairs.csv`. Cubes with sides from 0.1 to 10 m (uniform in the
logarithm) in a room of 51.2 cubic metres for each body, up to 2 m/s on each axis and
1 rad/s, passing through each other; every 60 ticks the host turns the velocities round.
Every shape has about 14 to 19 pairs. Times in microseconds.

| What | Bodies | Pairs in a tick | Median | Spread | p99 | Worst | Ticks over 16.7 ms |
|---|---|---|---|---|---|---|---|
| `World::step` | 100 | 680 to 741 | 86.1 | 84.5 to 91.2 | 122.4 | 349.9 | 0 of 5,000 |
| | 1,000 | 8,149 to 8,380 | 2,241.2 | 2,238.0 to 2,256.5 | 2,689.6 | 2,981.6 | 0 of 5,000 |
| | 10,000 | 92,432 to 93,380 | 110,027 | 108,318 to 113,422 | 153,674 | 334,488 | **5,000 of 5,000** |
| `World::step`, the same bodies without shapes | 100 | 0 | 7.7 | 7.7 to 7.8 | 11.2 | 29.5 | 0 of 5,000 |
| | 1,000 | 0 | 77.4 | 77.4 to 77.4 | 96.8 | 163.1 | 0 of 5,000 |
| | 10,000 | 0 | 800.7 | 798.8 to 808.3 | 1,225.3 | 1,895.3 | 0 of 5,000 |
| `World::rebuild_broadphase` | 100 | | 18.6 | 18.6 to 18.7 | 27.3 | 68.7 | 0 of 5,000 |
| | 1,000 | | 497.4 | 496.6 to 501.0 | 681.7 | 1,288.4 | 0 of 5,000 |
| | 10,000 | | 6,673.4 | 6,620.0 to 7,340.7 | 9,348.7 | 20,016.8 | 1 of 5,000 |

- **The difference between the first two rows is what the shapes cost:** finding and
  sorting the pairs, and keeping the boxes. It is 0.8 microseconds for one body at 100
  bodies, 2.2 at 1,000 and 10.9 at 10,000. `MATH.md` 5.1 expects a search to grow with the
  logarithm of the count; this grows faster.
- **The scene is dense on purpose** (the row asks for sizes 0.1 to 10 m). The goal of
  section 3, 8 ms for 1,000 awake bodies, is for another scene; here the pairs alone
  would take 2.2 ms of it.
- **Why it grows so fast, as far as I know.** A probe outside the project, on the same
  kind of scene, counted how many tree nodes one search looks at. In a tree that was just
  built: about 60 of 199 nodes at 100 bodies, 150 to 210 of 1,999 at 1,000, 260 to 370 of
  19,999 at 10,000, to find 9 to 16 shapes. After some hundred ticks of motion: about 280
  at 1,000 and 840 to 970 at 10,000. So the tree gets worse as the bodies move: a shape
  that leaves its box is put back where it costs least then, and nothing repairs the rest.
  The probe is not engine code and its numbers have no raw file here; take them as a hint
  for Phase 15, not as a result. The processor's caches were not looked at.

### 8.2 What the boxes cost by themselves

Raw: `raw/p04-2026-12-15-refit.csv`. Cubes of 0.5 m in a grid, 3 m apart, all with the
same velocity and no spin: there are no pairs. One sample is one `World::step`.
Times in microseconds.

| Bodies | Without shapes | Cubes at rest (0 m/s) | 1 m/s | 20 m/s |
|---|---|---|---|---|
| 100 | 4.4 | 17.6 | 20.1 | 32.0 |
| 1,000 | 43.6 | 291.3 | 266.5 | 526.1 |
| 10,000 | 441.6 | 3,159.9 | 3,094.3 | 6,711.2 |

- At 0 m/s no shape leaves its box: the tick computes every box, changes none, and asks the
  tree once for each shape. That is about 0.25 microseconds for one cube at 1,000.
- At 20 m/s every shape leaves its box in every tick and is put into the tree again: about
  twice as much.
- At 1,000 bodies the cubes at rest are slower than those at 1 m/s. Not explained.

### 8.3 The queries

Raw: `raw/p04-2026-12-15-queries.csv`. Spheres, boxes, capsules and hulls in turn, every
fifth body with a second shape, in a room of 8 cubic metres for each body. Rays start in
the room in any direction and are 50 m long; the sphere has a radius of 1 m, the box has
sides of 2 m. Seeded inputs, passes of 256 queries. Median time for one query in
nanoseconds; in brackets the results of the 256 queries together.

| Query | 100 bodies, 120 shapes | 1,000 bodies, 1,200 shapes | 10,000 bodies, 12,000 shapes |
|---|---|---|---|
| `World::ray_cast` | 504 (54) | 2,356 (94) | 11,201 (161) |
| `World::ray_cast_all` | 530 (65) | 2,575 (132) | 14,196 (316) |
| `World::overlap`, sphere | 482 (321) | 1,223 (345) | 4,776 (381) |
| `World::overlap`, box | 1,177 (561) | 2,236 (631) | 6,711 (696) |

A thousand rays into the world of 1,000 bodies take about 2.4 ms. The rays are tested
against the real shapes, not against their boxes.

### 8.4 The Phase 3 scene again: `World::step`, and row B5

Raw: `raw/p04-2026-12-15-step.csv` and `raw/p04-2026-12-16-snapshots.csv`. The scene is the
one of section 7, so the bodies are the same; the step now does more. Times in
microseconds.

| `World::step`, bodies | Median | Spread | p99 | Worst | Phase 3 median | Times as long |
|---|---|---|---|---|---|---|
| 100 | 105.1 | 99.2 to 121.0 | 168.1 | 12,188.6 | 41.8 | 2.5 |
| 200 | 229.4 | 228.0 to 235.9 | 328.4 | 408.1 | 83.5 | 2.7 |
| 500 | 822.5 | 821.0 to 835.7 | 1,013.6 | 1,200.9 | 208.8 | 3.9 |
| 1,000 | 1,914.7 | 1,912.5 to 1,933.0 | 2,306.4 | 5,150.5 | 418.4 | 4.6 |

All bodies were awake in every tick, no step was refused, and no tick was over 16.7 ms. The
worst sample at 100 bodies (12 ms) is one sample of 5,000; its cause was not looked for.

| Call | Bodies | Bytes | Median | Spread | p99 | Worst | Phase 3 median |
|---|---|---|---|---|---|---|---|
| `save_rollback` | 100 | 38,208 | 5.8 | 5.8 to 5.9 | 10.8 | 58.7 | 5.0 |
| | 200 | 76,368 | 11.7 | 11.7 to 11.8 | 18.6 | 59.2 | 10.6 |
| | 500 | 190,848 | 33.2 | 33.2 to 33.3 | 50.1 | 113.9 | 25.5 |
| | 1,000 | 381,648 | 68.2 | 68.1 to 68.5 | 96.8 | 165.5 | 53.0 |
| `restore_rollback` | 100 | 38,208 | 5.5 | 5.5 to 5.5 | 8.5 | 27.5 | 4.3 |
| | 200 | 76,368 | 10.9 | 10.9 to 10.9 | 15.1 | 37.2 | 8.4 |
| | 500 | 190,848 | 27.3 | 27.2 to 27.3 | 41.9 | 86.6 | 21.0 |
| | 1,000 | 381,648 | 54.8 | 54.7 to 55.3 | 75.5 | 142.4 | 42.1 |
| `write_image` | 100 | 28,488 | 6.0 | 5.9 to 6.0 | 10.1 | 58.2 | 5.4 |
| | 200 | 56,568 | 12.0 | 12.0 to 12.0 | 17.5 | 110.8 | 10.9 |
| | 500 | 140,808 | 30.1 | 30.0 to 30.1 | 50.8 | 144.2 | 27.7 |
| | 1,000 | 281,208 | 60.0 | 60.0 to 60.1 | 98.8 | 213.0 | 55.1 |
| `read_image` | 100 | 28,488 | 49.9 | 44.5 to 56.8 | 88.6 | 229.9 | 17.9 |
| | 200 | 56,568 | 98.3 | 98.0 to 98.4 | 185.3 | 439.9 | 35.1 |
| | 500 | 140,808 | 322.6 | 319.3 to 333.3 | 570.9 | 913.7 | 86.8 |
| | 1,000 | 281,208 | 860.0 | 844.8 to 862.3 | 1,203.2 | 1,568.8 | 174.5 |

- The table is the second run (commit 8b0428b). The first run (ad3b1a8,
  `raw/p04-2026-12-15-snapshots.csv`) measured a restore that built the two trees anew:

  | `restore_rollback`, bodies | Median, trees built (ad3b1a8) | Median, trees copied (8b0428b) |
  |---|---|---|
  | 100 | 28.9 | 5.5 |
  | 200 | 62.6 | 10.9 |
  | 500 | 235.3 | 27.3 |
  | 1,000 | 637.1 | 54.8 |

  The first run followed PLAN.md of Phase 4 as it stood then ("in no snapshot").
  `NETCODE.md` 2 ("copied to save a rebuild") and AT-14-07 ("tree copied") say the other
  thing, and the code follows them (`docs/DECISIONS.md` D-045, point 1; approved in D-046,
  and PLAN.md is corrected). The copy costs bytes: 381,648 and not
  280,888 at 1,000 bodies, and a save takes 68.2 microseconds and not 56.5.
- At 1,000 bodies a save and a restore take 0.12 ms together (Phase 3: 0.095 ms), at 200
  bodies 0.023 ms.
- **The portable image still has its trees built at the load:** nothing derived comes from
  outside. That is most of what makes `read_image` 3 to 5 times slower than in Phase 3
  (8.1 has the time of a rebuild alone; not profiled).
- A shape's record grew by 24 bytes, its enlarged box: 28,800 bytes for the 1,200 shapes.

### 8.5 Row B6: the state hash

Raw: `raw/p04-2026-12-15-hash.csv`. Times in microseconds.

| Bodies | Bytes hashed | Median | Spread | p99 | Worst | Phase 3 median |
|---|---|---|---|---|---|---|
| 100 | 28,168 | 24.6 | 24.6 to 24.6 | 30.7 | 64.2 | 22.1 |
| 200 | 56,248 | 49.1 | 49.0 to 49.1 | 61.3 | 174.1 | 44.2 |
| 500 | 140,488 | 122.5 | 122.5 to 122.5 | 153.1 | 267.2 | 110.4 |
| 1,000 | 280,888 | 245.0 | 244.9 to 245.0 | 306.2 | 518.3 | 220.8 |

The same 0.87 ns for one byte; there are more bytes.

### 8.6 Not run

- The broad-phase alone, and any breakdown of the step by stage: the engine has no call for
  it, and none was made for a benchmark.
- A profile. Where a reason is given above, it is not measured with a profiler.
- B1 to B4 and B8 to B15; any machine but this one; the viewer's drawing.

## 9. Results: Phase 5 (2026-12-23)

**In short.** A step through the C interface takes as long as the Rust call: from 100 to 1,000
bodies the two medians differ by less than the runs of one of them differ among themselves.
What the interface adds to one call is about 16 ns, measured on a world with no body. Reading
every body with `phys_bodies_copy_states` takes about 14 ns a body, as much as reading them
with the Rust calls, in the engine's axes and in Unity's. **None of this is Unity:** the C
functions were called from Rust inside one program. The step, the snapshots and the hash of
the earlier phases were measured again (9.4): the step takes 0.4% more than in Phase 4, a
save of a rollback snapshot of 1,000 bodies 62.4 microseconds where it took 68.2.

- Machine, build, clock and counting: as in section 7 (the raw file holds them again; Windows
  names itself "Windows 11 Home Single Language 10.0.26300" there). Image format version 3,
  determinism version 3.
- Commit: 763192b, clean working tree when the run began.
- Command, with the machine facts as `--note` texts:
  `cargo run --release --locked -q -p phys_bench -- ffi --out docs/benchmarks/raw/p05-2026-12-23-ffi.csv`
- Raw output: `raw/p05-2026-12-23-ffi.csv`.
- **The scene is not the one of sections 7 and 8.4**, so the times here are not to be set
  beside those. It is made twice from the same seeded numbers, once with the Rust calls and
  once with the C calls: dynamic bodies in free flight, a sphere, a box and a capsule in turn
  (ABI 1.0 has no hull), every fifth with a second shape, every fourth with damping; 60 Hz, 4
  substeps, gravity on. Before every tick, outside the timing, every tenth body gets an impulse
  off its centre (ABI 1.0 has no force call); through the C interface the places for it come
  from one `phys_bodies_copy_states`.
- **The two are the same world.** After the 1,100 ticks of every run the state hash of the Rust
  world and of the world behind the C interface were compared: 20 comparisons, none different.
  For 9.3 a third world, told in Unity's axes, was compared too: 8 comparisons, none different.
  The unit test `the_ffi_scene_is_the_same_world_through_the_rust_calls_and_the_c_calls` of
  `tools/bench` holds the same for a smaller scene.
- The functions are linked into the benchmark program from the crate `phys_ffi`: the same code
  as in `phys_ffi.dll`, called as a C caller calls it, but not through a DLL and not from C#.

### 9.1 A step: the Rust call and the C interface

Times in microseconds. All bodies were awake in every tick, no step was refused, and no tick
was over 16.7 ms.

| Bodies | Call | Median | Spread | p99 | Worst |
|---|---|---|---|---|---|
| 100 | `World::step` | 91.3 | 90.6 to 92.0 | 145.6 | 243.6 |
| | `phys_world_step` | 91.6 | 90.9 to 92.9 | 152.9 | 289.0 |
| 200 | `World::step` | 234.2 | 230.3 to 236.4 | 330.1 | 482.5 |
| | `phys_world_step` | 230.7 | 230.2 to 239.0 | 325.8 | 453.8 |
| 500 | `World::step` | 792.8 | 791.4 to 802.1 | 938.5 | 10,595.9 |
| | `phys_world_step` | 789.9 | 788.8 to 792.8 | 909.5 | 1,082.6 |
| 1,000 | `World::step` | 1,764.4 | 1,758.4 to 1,767.7 | 2,100.9 | 2,320.7 |
| | `phys_world_step` | 1,762.3 | 1,759.2 to 1,770.5 | 2,103.4 | 2,418.7 |

The medians of the two calls are 0.3, 3.5, 2.9 and 2.1 microseconds apart, three times with
the C interface as the faster one, and in every row the spreads of the two overlap. So the
table shows no difference. The worst sample at 500 bodies (10.6 ms) is one sample of 5,000;
its cause was not looked for.

### 9.2 What one call costs

A world with no body is stepped 256 times in one sample, because one call is far below the
clock's steps of 100 ns. Times in nanoseconds for one step.

| Call | Median | Spread | p99 |
|---|---|---|---|
| `World::step` of a world with no body | 9.0 | 9.0 to 9.0 | 16.8 |
| `phys_world_step` of a world with no body | 24.6 | 24.2 to 24.6 | 31.6 |

The difference, 15.6 ns, is what the C interface does around the engine's step: it finds the
world by its handle and takes it, looks at the thread's float settings (six small sums and
products), sets up the catching of a panic, and fills the report. It was not taken apart
further.

### 9.3 Reading every body

One sample is 16 readings of every body, after 100 pushed ticks. Through the C interface a
reading is one `phys_bodies_copy_states` into a buffer of 64 bytes a body; in Rust it is
`World::body_at` for every slot, kept in a list. The first three number columns are one
reading in microseconds, the last is nanoseconds for one body.

| Bodies | Reading | Median | Spread | p99 | For one body |
|---|---|---|---|---|---|
| 100 | `World::body_at`, every slot | 1.46 | 1.46 to 1.46 | 1.60 | 14.6 |
| | `phys_bodies_copy_states`, the engine's axes | 1.36 | 1.36 to 1.36 | 1.51 | 13.6 |
| | `phys_bodies_copy_states`, Unity's axes | 1.39 | 1.38 to 1.39 | 1.68 | 13.9 |
| 200 | `World::body_at`, every slot | 2.94 | 2.94 to 2.95 | 3.31 | 14.7 |
| | `phys_bodies_copy_states`, the engine's axes | 2.76 | 2.75 to 2.76 | 3.22 | 13.8 |
| | `phys_bodies_copy_states`, Unity's axes | 2.81 | 2.81 to 2.82 | 3.28 | 14.1 |
| 500 | `World::body_at`, every slot | 7.39 | 7.38 to 7.41 | 8.85 | 14.8 |
| | `phys_bodies_copy_states`, the engine's axes | 7.01 | 7.01 to 7.03 | 8.76 | 14.0 |
| | `phys_bodies_copy_states`, Unity's axes | 7.14 | 7.14 to 7.16 | 8.91 | 14.3 |
| 1,000 | `World::body_at`, every slot | 14.76 | 14.75 to 14.80 | 17.07 | 14.8 |
| | `phys_bodies_copy_states`, the engine's axes | 14.21 | 14.21 to 14.22 | 17.13 | 14.2 |
| | `phys_bodies_copy_states`, Unity's axes | 14.34 | 14.33 to 14.34 | 16.89 | 14.3 |

- Reading 1,000 bodies takes 14 microseconds, under one hundredth of their step (9.1).
- Unity's axes cost 0.1 to 0.3 ns a body more than the engine's: the conversion changes signs
  and nothing else.
- The one C call is a little faster than the loop of Rust calls. Why was not looked for; the
  two do not write the same record.

### 9.4 The Phase 3 scene again: the step, the snapshots and the hash

Phase 5 changed three things under these numbers: a body's record has four bytes more (the
mass the host set); `save_rollback` asks for all its room first and then writes into exactly
that room; every call that takes memory asks for it in a way that can be refused. So the
three modes of section 8.4 and 8.5 were run again, with the scene of section 7.

- Commit: 2b2b7dd, clean working tree when the runs began (2026-12-23; no source file differs
  from 763192b). Command, once for each mode (`step`, `snapshots`, `hash`), with the machine
  facts as `--note` texts:
  `cargo run --release --locked -q -p phys_bench -- <mode> --out docs/benchmarks/raw/p05-2026-12-23-<mode>.csv`
- Raw output: `raw/p05-2026-12-23-{step,snapshots,hash}.csv`. Times in microseconds.

| `World::step`, bodies | Median | Spread | p99 | Worst | Phase 4 median |
|---|---|---|---|---|---|
| 100 | 96.1 | 95.8 to 96.4 | 154.3 | 288.4 | 105.1 |
| 200 | 230.3 | 228.8 to 231.7 | 326.8 | 439.2 | 229.4 |
| 500 | 826.2 | 825.5 to 826.6 | 1,007.3 | 1,194.8 | 822.5 |
| 1,000 | 1,923.0 | 1,919.2 to 1,923.5 | 2,298.4 | 2,729.0 | 1,914.7 |

All bodies were awake in every tick, no step was refused, and no tick was over 16.7 ms. From
200 bodies on the step takes 0.4% more than in Phase 4. Whether that is the code or the day
was not looked into: the five runs of one command differ by 0.1% to 1.3% among themselves.
The 100 bodies of Phase 4 had a spread of 99.2 to 121.0, so that row says nothing.

| Call | Bodies | Bytes | Median | Spread | p99 | Worst | Phase 4 median |
|---|---|---|---|---|---|---|---|
| `save_rollback` | 100 | 38,608 | 6.1 | 6.0 to 6.1 | 6.2 | 93.1 | 5.8 |
| | 200 | 77,168 | 12.3 | 12.3 to 12.3 | 17.2 | 135.7 | 11.7 |
| | 500 | 192,848 | 31.1 | 31.1 to 31.1 | 39.5 | 98.1 | 33.2 |
| | 1,000 | 385,648 | 62.4 | 62.4 to 62.7 | 79.5 | 179.2 | 68.2 |
| `restore_rollback` | 100 | 38,608 | 5.4 | 5.4 to 5.4 | 5.6 | 66.6 | 5.5 |
| | 200 | 77,168 | 10.8 | 10.7 to 10.8 | 15.1 | 78.9 | 10.9 |
| | 500 | 192,848 | 26.9 | 26.8 to 26.9 | 40.0 | 168.8 | 27.3 |
| | 1,000 | 385,648 | 54.7 | 54.7 to 54.9 | 78.4 | 144.8 | 54.8 |
| `write_image` | 100 | 28,888 | 6.1 | 6.1 to 6.1 | 6.2 | 42.3 | 6.0 |
| | 200 | 57,368 | 12.1 | 12.1 to 19.9 | 21.5 | 188.7 | 12.0 |
| | 500 | 142,808 | 30.1 | 30.1 to 30.1 | 45.5 | 147.8 | 30.1 |
| | 1,000 | 285,208 | 60.6 | 60.6 to 60.7 | 84.1 | 206.8 | 60.0 |
| `read_image` | 100 | 28,888 | 51.4 | 44.8 to 56.5 | 68.9 | 238.3 | 49.9 |
| | 200 | 57,368 | 99.9 | 92.9 to 100.0 | 171.4 | 378.5 | 98.3 |
| | 500 | 142,808 | 328.1 | 325.6 to 330.0 | 463.5 | 795.1 | 322.6 |
| | 1,000 | 285,208 | 802.0 | 800.5 to 806.8 | 1,042.0 | 1,325.8 | 860.0 |

| `state_hash`, bodies | Bytes hashed | Median | Spread | p99 | Worst | Phase 4 median |
|---|---|---|---|---|---|---|
| 100 | 28,568 | 24.9 | 24.9 to 24.9 | 30.4 | 96.2 | 24.6 |
| 200 | 57,048 | 49.7 | 49.7 to 49.7 | 62.2 | 317.7 | 49.1 |
| 500 | 142,488 | 124.2 | 124.2 to 124.2 | 155.9 | 292.9 | 122.5 |
| 1,000 | 284,888 | 248.4 | 248.4 to 248.5 | 310.6 | 412.5 | 245.0 |

- **Four bytes more for a body** in every count of bytes: 4,000 at 1,000 bodies, which is
  1.0% of a rollback snapshot and 1.4% of an image and of the hashed bytes.
- **The rollback calls.** A save of 1,000 bodies takes 62.4 microseconds where it took 68.2,
  and of 500 bodies 31.1 where it took 33.2. Why it is faster was not measured; what changed
  is that the state is written into room of exactly its length and no longer into a list
  that checks its room at every write. At 100 and 200 bodies a save takes 5% more than in
  Phase 4 (0.3 and 0.6 microseconds); not looked into. A restore takes what it took.
- **The image.** Writing takes up to 0.6 microseconds more (1% at 1,000 bodies). Reading
  takes from 3% more (100 bodies, where the five runs spread from 44.8 to 56.5) to 7% less
  (1,000 bodies); not looked into.
- **The hash:** 1.2% to 1.4% more time for 1.4% more bytes, the same 0.87 ns for one byte.

### 9.5 Not run

- **A call from C#**, in the Unity editor or in a player: what Unity's own call into a native
  library costs is in none of these numbers, and neither is the writing of the Transforms. The
  frame time of a Unity scene was not measured.
- The same functions through `phys_ffi.dll`.
- The other functions of the interface one by one (`phys_body_create`, `phys_shape_create`,
  `phys_body_apply_impulse`, `phys_body_set_mass`, `phys_world_state_hash`, the destroy calls).
- The modes `refit`, `queries` and `pairs` of section 8: what they run was not changed in
  Phase 5 but for where the trees ask for their memory, which is outside the timed calls.
- More than 1,000 bodies; a profile; any machine but this one.

## 10. The broad-phase profile before Phase 6 (2026-12-24)

Ordered on 2026-12-16 (D-046; finding m4 of the Phase 4 gate review). It explains where the time
of section 8 goes. **Nothing in the engine was changed.**

**In short.**
1. **Where the time goes** depends on the scene. With 1,000 bodies that fly apart and overlap
   nothing, putting moved boxes back into the trees is the largest part (41%), then the searches
   (28%). With 1,000 bodies that overlap (8,232 pairs), the searches are 81%. At 10,000 they are
   95%. Sorting never takes more than 8%.
2. **Searches do get slower as bodies move, and then stop getting slower.** They reach their level
   within the first 30 to 200 ticks and stay there up to tick 10,000. Against a tree the engine
   builds new at that moment, a search looks at 1.4 times as many boxes at 1,000 bodies and 2.7
   times as many at 10,000 (medians). In the dense grid ("packed") nothing gets worse.
   **The larger loss was not on the list: a new tree is not good either.** It is built by putting
   in one shape after another in slot order, and needs 1.5 to 2.5 times the boxes of a tree that is
   cut in halves from the top.
3. **The caches matter at 10,000 bodies and not at 1,000.** At 1,000 the tree has 82 to 98 kB and
   fits into the 512 kB of the second cache; other places in memory for the same nodes change the
   time by less than the runs differ among themselves. At 10,000 it has 820 kB: a node costs 9.6 to
   10.0 ns where it cost 5 to 8, and asking neighbours one after another takes a third off the time.
   Most of the growth for one body is more nodes, not slower ones.

- Machine, system, compiler and every command: in the head of each raw file
  (`raw/p06-2026-12-24-profile-*.csv`). One thread. Commit f7a58a1.
- **How it was measured.** The core may not read a clock, so the probes are in a clone outside the
  project (`raw/p06-2026-12-24-profile-probes.patch`): the processor's time stamp counter around
  each part of `World::step`, and counters in the walks. **The clone is the same engine:** after
  every scene its state hash equals that of the engine without probes, and the medians of the whole
  step differ by at most 6.4% (`profile-plain.csv` and `profile-split.csv`, taken one after the
  other).
- **Scenes.** "Spread" is the scene of the mode `step` (100 m room, four shape kinds, up to 5 m/s
  on each axis). "Crowd" is row B7 (cubes with sides from 0.1 to 10 m). "Packed" is new: cubes of
  0.5 m in a grid 0.52 m apart, which has about as many near neighbours as a pile; nothing
  collides, so it is **not** a pile. "Walls" means that a body that leaves the room is sent back,
  so that long runs keep their density.

### 10.1 The parts of a step

Medians in microseconds; 5 runs of 1,000 ticks after 100 (at 10,000 bodies 3 runs of 100 after 40,
fewer than rule 4 of section 1 asks, because one tick takes 0.11 s).

| Part | spread, 1,000 | crowd, 1,000 | packed, 1,000 | crowd, 10,000 |
|---|---|---|---|---|
| whole step | 1,962 | 2,306 | 967 | 107,670 |
| searches | 559 (28%) | 1,872 (81%) | 701 (73%) | 102,427 (95%) |
| sorting the pairs | 0.02 | 63 (3%) | 78 (8%) | 859 (1%) |
| new boxes for moved shapes | 138 (7%) | 110 (5%) | 89 (9%) | 1,091 (1%) |
| putting them back into the trees | 812 (41%) | 164 (7%) | 9 (1%) | 1,944 (2%) |
| moving the bodies | 414 (21%) | 68 (3%) | 68 (7%) | 684 (1%) |
| all the rest | 11 | 11 | 11 | 132 |
| pairs in a tick | 3 | 8,232 | 10,476 | 92,564 |
| boxes put back in a tick | 1,200 of 1,200 | 220 of 1,000 | 9 of 1,000 | 2,286 of 10,000 |

In "spread" every box is put back in every tick: at these speeds a body moves farther in a tick
than the 0.1 m its box has to spare.

### 10.2 Searches against the age of the tree

Boxes looked at for one search: median over the seeds (8 seeds, at 10,000 bodies 4). These are
counts, so they do not depend on the clock. "New" is what `rebuild_broadphase` gives at that
moment; "halved" is a tree cut in halves from the top. All three found the same shapes every time.

| Ticks since the tree was built | crowd 1,000: aged / new / halved | crowd 10,000 | packed 1,000 | spread, 1,200 shapes |
|---|---|---|---|---|
| 0 | 196 / 196 / 109 | 455 / 455 / 150 | 110 / 110 / 110 | 56 / 56 / 24 |
| 30 | 233 / 182 / 117 | 817 / 492 / 160 | 123 / 137 / 112 | 72 / 58 / 24 |
| 100 | 248 / 189 / 118 | 749 / 556 / 162 | 124 / 121 / 112 | 67 / 64 / 24 |
| 300 | 252 / 174 / 118 | 1,030 / 333 / 162 | 126 / 129 / 112 | 103 / 58 / 24 |
| 1,000 | 256 / 184 / 118 | (600:) 1,094 / 385 / 162 | 126 / 128 / 112 | 94 / 54 / 24 |
| 10,000 | 248 / 173 / 118 | NOT RUN | (3,000:) 126 / 128 / 112 | 73 / 55 / 24 |

- The spread between seeds is wide: from tick 100 on, "aged" over "new" is 0.94 to 1.92 (crowd
  1,000), 0.72 to 3.65 (crowd 10,000) and 0.36 to 3.74 (spread). A tree can get better by luck.
- The time follows the count: 4.9 to 6.8 ns for one box at 1,000 bodies whatever the age, 9.2 to
  10.2 ns at 10,000 (`profile-age.csv`, one seed).
- So of the 2.2 to 10.9 microseconds for one body between 1,000 and 10,000 bodies (section 8), the
  number of boxes grows about 4 times and the cost of one about 1.5 times.

### 10.3 What a repair would cost and give

Tried in the clone, **not built**. Every policy depends on the tick number only, and **every one
gave the same pairs in every tick as no repair** (a checksum over all pair lists): the pairs are a
function of the boxes, and the shape of a tree is not state (`MATH.md` 5.3).

| Policy | spread: step with the repair | crowd 1,000 | packed | crowd 10,000 (two runs) | cost of one repair at 1,000 |
|---|---|---|---|---|---|
| none | 1,595 | 2,271 | 957 | 50,049 and 50,058 | 0 |
| the engine's rebuild every 60 ticks | 1,470 | 1,968 | 1,120 | 92,368 and 81,851 | 510 to 690 |
| halving every 60 ticks | 1,132 | 1,814 | 904 | 45,119 and 45,098 | 190 to 240 |
| **halving every 10 ticks** | **1,130** | **1,427** | **903** | **25,613 and 28,484** | 190 to 225 |
| halving every tick | 1,321 | 1,411 | 1,079 | 24,412 and 24,584 | 180 to 220 |
| a 64th of the leaves put in again every tick | 1,702 | 2,206 | 840 | 108,641 and 110,149 | 10 to 12 |

Microseconds, medians of the second half of 1,200 ticks (at 10,000 bodies of 80 ticks, so the trees
there are younger than in 10.2 and the gain is smaller than it would be later). Two more policies
are in the raw file. The engine's rebuild makes 10,000 bodies slower, and so does putting leaves in
again: what is weak is the insertion itself.

The proposal that follows from this is **D-056** in `docs/DECISIONS.md`; it is the user's to decide.

### 10.4 Not run

- A scene with contacts: there are none before Phase 8. A pile that rests moves few boxes, so it
  should look like "packed" (INFERENCE).
- More than 600 ticks at 10,000 bodies. More than one seed for the timings.
- Hardware counters for cache misses: no tool for them is on this PC. The third answer comes from
  laying out the same tree in three orders, not from counted misses.
- Any other machine.

## 11. The contact stage of Rapier and Box3D, for the budget of Phase 6 (2026-12-24)

Ordered on 2026-12-24 (D-058). The question: is a budget of 2.0 ms for the narrow-phase realistic?

**In short. No, not in the way this engine is to work.**
1. **With nothing kept between ticks (D-058, point 6) neither engine reaches 2.0 ms for the mixed block.**
   Rapier, the faster one, needs 3.65 ms (median; 2.90 at best). Box3D needs 7.96 (6.89).
2. **Neither reaches 0.35 microseconds for a pair of boxes.** Rapier needs 0.71 (0.63 at best).
3. **20 microseconds for a pair of 64-corner hulls are realistic.** Rapier needs 4.4, and the trial engine
   of the test review, with GJK and EPA, 8.4. The separating axes need 127.
4. **Below 2 ms the two engines come only by not testing most pairs again.** With their default settings a
   pair that has moved by less than 5 cm since its last full test keeps its old points. The mixed block
   then takes 1.0 to 1.7 ms where the bodies creep at 0.1 m/s, and 2.9 to 3.6 ms at 1 m/s.

What follows for the budget is the user's to decide: PLAN.md of Phase 6, section 6.

### 11.1 How it was measured

- **Same bodies for all:** the blocks of 10 x 10 x 10 bodies of about 0.5 m from PLAN.md of Phase 6,
  section 6, written to files by `tools/comparison/contacts/blocks.py`. It reproduces the plan run's
  number of pairs for all eight blocks and stops if it does not.
- **Same machine** (section 1), one thread, release builds. Rapier 0.36.1 with Parry 0.31.1, rustc 1.100.1;
  Box3D v0.1.0, commit 8441b4a, its own Release options, MSVC. These are the versions pinned in
  `tools/comparison`. Its README has the four commands; the head of the raw file has the last one:
  [`raw/p06-2026-12-24-contacts.csv`](raw/p06-2026-12-24-contacts.csv).
- Five rounds; in each every program runs on every block, in another order each round. 40 passes a round.
- **The PC was not quiet.** Other programs used 0.5 to 9.7 of its 12 processors, 4.6 in the median (last
  column of the raw file). So each number is given twice: **the median of the rounds, and in brackets the
  least time of all passes**, which is nearest to a quiet PC. Rule 6 of section 1 is met, rule 4 is not:
  these are functions on fixed poses, not a scene of 1,000 ticks.
- **"Ours" is no engine yet.** The three columns are throwaways that pass the tests of Phase 6: A finds the
  depth of every pair with the separating axes (the plan run's); B uses GJK and EPA (the reviewer's); C is
  A with five cheap changes, at the rules of the plan run. None is the mix that D-058 asks for.

### 11.2 Nothing kept: the same work as ours

One call of each engine's own function for a pair, for every pair of the block, with empty caches. Whole
block in ms, median (least):

| Block | Pairs | Rapier | Box3D | Ours, A | Ours, B | Ours, C |
|---|---|---|---|---|---|---|
| boxes, tilted by up to 0.5 degree | 10,476 | 7.54 (6.65) | 17.70 (14.40) | 29.72 (24.61) | 33.32 (28.21) | 14.11 (10.97) |
| **mixed, hulls of 16 corners** | 10,628 | **3.65 (2.90)** | **7.96 (6.89)** | 11.29 (9.91) | 9.49 (7.90) | **5.45 (4.46)** |
| hulls, 16 corners | 10,451 | 3.74 (3.12) | 25.63 (23.11) | 22.33 (19.25) | 12.67 (10.62) | 10.02 (8.63) |
| hulls, 32 corners | 10,475 | 6.89 (5.83) | 130.56 (117.27) | 93.17 (81.83) | 20.85 (17.92) | 62.02 (56.01) |
| hulls, 64 corners | 10,476 | 13.20 (11.51) | **not timed** | 389.65 (347.95) | 39.09 (35.00) | 313.16 (284.50) |

Only the pairs that get a contact point (closer than the margin of 2 cm), microseconds for one, median:

| Block | Such pairs | Rapier | Box3D | Ours, A | Ours, B | Ours, C | Budget |
|---|---|---|---|---|---|---|---|
| boxes | 10,476 | **0.71** | 1.64 | 3.04 | 3.15 | 1.24 | 0.35 |
| mixed | 1,511 | 1.11 | 3.03 | 2.59 | 2.05 | 2.26 | |
| hulls, 16 corners | 510 | 1.85 | 16.96 | 13.59 | 3.45 | 13.89 | |
| hulls, 32 corners | 1,499 | 2.66 | 57.31 | 38.97 | 5.13 | 38.35 | |
| hulls, 64 corners | 2,412 | **4.43** | not timed | 127.32 | 8.45 | 124.35 | 20 |

**Box3D could not be timed with 64-corner hulls.** It refuses all 20 of them: "hull final half edge count of
372 exceeds limit of 255". No number stands in its place.

**A second sitting with a trial that has the mix of D-058** (B, but the axes for two boxes): three rounds, other
programs at 0.6 to 9.1 processors, 3.1 in the median;
[`raw/p06-2026-12-24-contacts-mix.csv`](raw/p06-2026-12-24-contacts-mix.csv). Median (least):

| | Rapier | Box3D | Ours, B | Ours, the mix |
|---|---|---|---|---|
| mixed block, ms | 2.95 (2.86) | 7.03 (6.93) | 8.08 (7.78) | 9.63 (9.23) |
| one pair of boxes, microseconds | 0.65 (0.63) | 1.58 (1.34) | 2.72 (2.63) | 7.82 (7.70) |
| one pair of 64-corner hulls, microseconds | 3.75 (3.58) | not timed | 7.28 (7.00) | 7.23 (7.06) |

The mix is slow with boxes because this trial goes through all 144 pairs of their edges. The closed form with
15 axes that D-058 asks for is not written, and none of the five cheap changes is in it. So the row of the
hulls says something about the method, and the row of the boxes does not.

**B and the mix were timed before a small repair** of 2026-12-25: each round of their distance search now also
makes its direction square to the side or the triangle (PLAN.md of Phase 6, 15.1; `MATH.md` 6.3). That adds one
cross product and a few multiplications to a round. **All three of our trials were timed before a second one**, in
the reduction to four points (`MATH.md` 6.6, rule 2): a few more comparisons where a pair has more than four
points. NOT timed again.

### 11.3 As the two engines really work: data kept from tick to tick

Their own world, their own timer around the contact stage. The bodies swing by at most 2 cm, at up to 0.1
m/s ("slow") or 1 m/s ("fast"). "Reuse off" switches off that a pair which has hardly moved is not tested
again; **the other data stay**, because neither engine lets them be switched off here. ms, median (least):

| Block | Rapier, reuse off, slow / fast | Rapier, default, slow / fast | Box3D, reuse off, slow / fast | Box3D, default, slow / fast |
|---|---|---|---|---|
| boxes | 11.67 (7.96) / 13.47 (9.16) | 1.78 (0.90) / 4.83 (2.35) | 8.72 (5.63) / 14.93 (10.48) | 1.95 (0.93) / 6.00 (3.44) |
| **mixed** | 5.90 (3.56) / 6.35 (3.89) | **1.66 (0.59) / 3.57 (1.93)** | 3.69 (2.97) / 5.46 (4.62) | **0.95 (0.59) / 2.94 (2.22)** |
| hulls, 16 corners | 6.09 (3.81) / 6.27 (4.06) | 1.85 (0.59) / 3.90 (2.37) | 3.10 (2.40) / 7.86 (6.24) | 0.99 (0.60) / 3.18 (2.08) |
| hulls, 32 corners | 10.39 (7.11) / 11.39 (8.30) | 2.46 (0.86) / 5.30 (3.55) | 12.79 (10.55) / 50.95 (44.32) | 2.61 (0.86) / 16.21 (11.03) |
| hulls, 64 corners | 15.82 (11.96) / 17.80 (13.49) | 2.48 (1.05) / 7.10 (4.46) | not timed | not timed |

- Box3D counts what it did not test again: 97% of the slow box pairs and 76% of the fast ones, 91% and 40%
  of the mixed block. Rapier does not say.
- **This is the best case for reuse:** no body moves by more than the 5 cm in all. In a pile that falls the
  time lies between "reuse off" and "default" (INFERENCE).
- Ours has no row here, because it keeps nothing.

### 11.4 What differs between the engines

| | Rapier 0.36.1 | Box3D 0.1.0 | Ours |
|---|---|---|---|
| Numbers inside a pair | `f32` | `f32` | `f64` |
| SIMD written by hand in the functions for a pair | none found (features `simd8` and `parallel` off, the default) | none found; its SIMD header serves the tree, meshes and height fields | none |
| Kept from tick to tick | points, start direction, and whole pairs that hardly moved | last axis, start corners, and whole pairs that hardly moved | nothing (D-058, point 6) |
| Two boxes | separating axes, a function of its own | a box is a hull | separating axes in closed form |
| Hulls | GJK and EPA, then the faces | separating axes | A and C: separating axes; B: GJK and EPA |
| Points for a pair with a hull of 16 | 4.6 on average; four at most reach the solver | 3.2, at most four | 1.8, at most four |
| Points for two tilted boxes | 4.3 | 3.9 | 3.9 |
| Contact margin | 2 cm | 2 cm | 2 cm |
| Pairs in 11.3 | from its own boxes: 8,539 in the mixed block | from its own tree: 9,790 | 10,628 |

- What the compiler makes of plain code with SIMD instructions was not looked at, for any of the three.
- **How right their answers are was not measured.** Neither had to pass the tests of Phase 6. Box3D gives no
  point to 108 of the 1,511 pairs of the mixed block that have one with Rapier and with ours; why was not
  looked into.
- Labels: the table is VERIFIED in the sources of the pinned versions and in the raw file.

### 11.5 Not run

- Jolt, which was not asked for. PhysX and Unity Physics are not in `tools/comparison`.
- A quiet PC. A second machine. More than one thread, SIMD features, or a build for one processor only.
- A real pile. There is none before Phase 9.

## 12. The trees arranged anew in every tenth tick (2026-12-28)

Step 10 of Phase 6 (D-056, `MATH.md` 5.3): at the start of stage 1, when 10 divides the tick, both trees are
cut in halves again. No pair, no hash and no answer changes; the tests of Phases 3 to 5 write the same bytes.

**In short.**
1. **Crowded worlds are much faster:** 10,000 overlapping boxes 6.0 times (128 to 21.6 ms), 1,000 of them 1.6
   times. 10,000 are still over the 16.7 ms of a tick.
2. **Queries are 1.1 to 5.6 times as fast,** the more the more shapes there are.
3. **Small worlds whose bodies fly apart are slower:** a step takes 12% longer with 100 bodies (12
   microseconds) and 7% longer with 200 (17 microseconds). From 500 bodies on it is faster.

- Before: commit a077ea5. After: commit 8fd810b, built in a clone with a clean working tree. The same commands and
  scenes as in section 8 (modes `step`, `queries`, `pairs`). Machine, compiler and the whole command are in the
  head of each raw file: `raw/p06-2026-12-28-{step,queries,pairs}-{before,after}-trees.csv`.
- One thread, 5 runs of 1,000 ticks or passes. Times are medians; "spread" is the least and the largest median of
  the five runs. The PC was in use by other programs. The first "after" run of `step` and `queries` had two
  speeds in it (500 bodies: 710 and 850 microseconds), so these two were run again while I did nothing else; the
  first ones are not kept.

| `World::step`, microseconds | Bodies | Before (spread) | After (spread) | After / before |
|---|---|---|---|---|
| bodies that fly apart (the scene of section 7) | 100 | 98.4 (97.3 to 99.1) | 110.5 (109.9 to 112.3) | **1.12** |
| | 200 | 235.4 (233.5 to 236.7) | 252.0 (251.2 to 253.4) | **1.07** |
| | 500 | 851.1 (840.7 to 861.6) | 687.2 (684.7 to 694.4) | 0.81 |
| | 1,000 | 1,981.0 (1,971.5 to 1,986.3) | 1,451.8 (1,448.8 to 1,460.0) | 0.73 |
| boxes that overlap (row B7) | 100 | 86.2 (85.8 to 86.5) | 83.5 (82.9 to 85.7) | 0.97 |
| | 1,000 | 2,376.9 (2,338.7 to 2,418.7) | 1,456.5 (1,391.9 to 1,528.7) | 0.61 |
| | 10,000 | 128,391.7 (126,554 to 133,196) | 21,565.2 (21,246 to 22,335) | 0.17 |

Ticks over 16.7 ms at 10,000 overlapping boxes: 5,000 of 5,000 before, 4,755 of 5,000 after.

| One query, nanoseconds | 100 bodies | 1,000 bodies | 10,000 bodies |
|---|---|---|---|
| `World::ray_cast` | 519 to 396 | 2,448 to 1,037 | 12,357 to 2,267 |
| `World::ray_cast_all` | 538 to 416 | 2,661 to 1,159 | 15,847 to 2,988 |
| `World::overlap`, sphere | 488 to 427 | 1,255 to 646 | 5,421 to 970 |
| `World::overlap`, box | 1,214 to 1,060 | 2,276 to 1,531 | 7,406 to 2,091 |

| `World::rebuild_broadphase`, microseconds | Before | After |
|---|---|---|
| 100 / 1,000 / 10,000 bodies | 18.5 / 510.1 / 6,743.7 | 14.8 / 304.1 / 4,089.8 |

- **Why the small worlds lose.** In the scene of section 7 every box is put back into its tree in every tick (10.1).
  INFERENCE, not profiled: putting a box into a tree cut in halves takes longer than into one that grew by
  insertion, and with 100 bodies the searches are too small a part to win it back. Three more rounds of both
  programs in turn gave the same picture (100 bodies: 97 and 112, 200: 231 and 254). **Nothing was tuned for it:**
  every tenth tick, for every world, is what D-056 decided.
- 10.3 foretold 25.6 to 28.5 ms for 10,000 boxes, 1.43 for 1,000 and 1.13 for the scene of section 7. It was 21.6,
  1.46 and 1.45. The last one is worse than foretold; why was not looked into.
- NOT RUN: `snapshots`, `hash` and `refit` (what they time was not changed, but a load of an image builds its trees
  the new way), the C interface, more than 10,000 bodies, another machine.

## 13. The narrow-phase of this engine (2026-12-28)

Step 12 of Phase 6: `phys_collision::contact`, the function the step will call from Phase 8 on, before and after
the changes of PLAN.md section 6. **No change altered a contact:** a scratch program compared all four functions
of the narrow-phase with the engine of step 11, bit by bit, on the 14,400 pairs of AT-06-01, on all blocks and
on 2,000,000 random pairs after each round of changes. (One difference is on purpose: a contact *without* points
has the normal zero.)

**In short.**
1. **Two of the three limits of D-058, point 7, are missed: OVER BUDGET.** The mixed block takes 2.37 ms and not
   2.0, a pair of boxes 0.92 microseconds and not 0.35. A pair of 64-corner hulls takes 5.6 and may take 20.
2. The mixed block takes less than half of what it took before step 12, and less than Rapier's 3.65 ms. A pair of
   boxes takes 1.3 times as long as with Rapier, a pair of 64-corner hulls 1.3 times by the medians and 1.5 times
   by the least times.
3. The other two engines do not meet the first two limits either, if they test every pair in every tick as this one
   does (11.2). Below 2 ms they come by keeping the points of pairs that hardly moved, and D-058, point 6, keeps
   nothing.

| Median (least) | Limit | Before | **After** | Rapier (11.2) | Box3D (11.2) |
|---|---|---|---|---|---|
| **mixed block**, 10,628 pairs, ms | **2.0** | 6.20 (4.75) | **2.37 (2.21)** | 3.65 (2.90) | 7.96 (6.89) |
| its 1,511 pairs with points, each, microseconds | | 1.39 (1.32) | 1.13 (1.08) | 1.11 | 3.03 |
| block of boxes, 10,476 pairs, ms | | 12.69 (11.92) | 9.07 (8.70) | 7.54 (6.65) | 17.70 (14.40) |
| **one pair of boxes** with points, microseconds | **0.35** | 1.27 (1.15) | **0.92 (0.83)** | 0.71 (0.63) | 1.64 (1.36) |
| block of 64-corner hulls, 10,476 pairs, ms | | 27.57 (26.02) | 15.66 (13.52) | 13.20 (11.51) | not timed |
| **one pair of 64-corner hulls** with points, microseconds | **20** | 8.23 (7.56) | **5.65 (5.38)** | 4.43 (3.6) | not timed |

| Part of the mixed block | Pairs | Before, ms | After, ms |
|---|---|---|---|
| 50 bodies | 308 | 0.128 (0.122) | 0.063 (0.061) |
| 200 bodies | 1,758 | 0.756 (0.668) | 0.311 (0.286) |
| 1,000 bodies | 10,628 | 4.98 (4.65) | 2.39 (2.19) |

The last row and the first row of the table above time the same pairs. Their difference is the PC.

**How it was measured.** `phys_bench contacts --blocks <folder>`, on the files of section 11, one thread, release,
nothing kept from pair to pair. A row is timed in 5 runs of 40 passes and gives the median of the 5 medians. The
first sitting had runs in it that were twice as slow as others (the PC has other programs on it). So, by a rule
fixed before the next numbers were seen: **three sittings of both programs in turns, all kept; the value is the
median of the three, and in brackets the least time of all passes.** Machine, compiler and command are in the head
of each raw file: `raw/p06-2026-12-28-contacts-{before,after}-step-12{,-2,-3}.csv`. After: commit 2e88ff9. Before: the
engine of commit 408b44e with this mode of the bench on top of it. The mode was tidied once after that program
was built (how two names are put together); what it times is the same.

**The columns of Rapier and Box3D are from another sitting,** of 2026-12-24, on a busier PC. The least times
compare better than the medians. What differs between the engines is in 11.4: above all, they work in `f32` and
this one in `f64`.

**Row B8, each two kinds of the mixed block** in random poses, hulls of 16 corners, nanoseconds for one pair:

| Pair | All pairs whose boxes are near | Of these, those with points |
|---|---|---|
| sphere, sphere | 74 (73) | 74 (73) |
| sphere, box | 57 (55) | 246 (243) |
| sphere, capsule | 46 (45) | 112 (79) |
| sphere, hull | 81 (53) | 236 (234) |
| box, box | 278 (268) | 547 (534) |
| box, capsule | 104 (81) | 466 (457) |
| box, hull | 1,371 (1,033) | 2,981 (2,858) |
| capsule, capsule | 76 (74) | 100 (67), 3 pairs only |
| capsule, hull | 49 (42) | 282 (264), 11 pairs only |
| hull, hull | 647 (403) | 1,632 (1,626), 31 pairs only |

**What the frames cost.** The function takes ready frames, one for each shape and tick. Making 1,000 of them
takes 0.015 ms (0.010); that is not in the times above.

**Where the time goes.** From the rows by kind, least times: the pairs of a box and a hull take 65% of the mixed
block, and the 410 of them with points alone 58%. Inside a pair (a scratch program on the same code, not in the
repository):
- *box and hull, two points or more, 3.1 microseconds:* the distance search 11%, the expanding polytope 54%, the
  faces, the shared polygon and the reduction 35%;
- *two boxes, two points or more, 0.77 microseconds:* the fifteen axes 15%, the faces, the polygon and the
  reduction 85%;
- *a pair without points:* 54 nanoseconds on average. Most leave at the ball around each shape.

**What was done,** in the order of PLAN.md section 6, and what was not:
- A ball around each shape that only says "farther than the margin"; leaving `contact` as soon as one direction
  proves the gap; the axes of two boxes in closed form, with nine edge directions; small buffers first.
- The rotation of a shape once a tick: the function takes it ready made.
- The clipping is done in two dimensions for all shapes. A way of its own for two rectangles was NOT WRITTEN.
- The farthest corner of a hull: all corners, four at a time, in plain code that the compiler makes vector
  instructions of. Walking along the edges was NOT TRIED.

**Not run:** hulls of 16 and 32 corners as whole blocks; meshes (Phase 7); a real pile (Phase 9); a quiet PC; another
machine; more than one thread.

### 13.1 After the repair of M1 (2026-12-29)

Where the search for the closest points has no proof, it runs again with 32 digits (D-062; `MATH.md` 6.3). Before:
commit 852fad8, the code of the gate review. After: commit 6da4831. The three limits are those of D-061, point 2, by
the least time. **All three hold.**

| Median (least) | Limit, least | Before | **After** | Least time |
|---|---|---|---|---|
| **mixed block**, 10,628 pairs, ms | **2.5** | 2.281 (2.168) | **2.274 (2.188)** | +0.9% |
| **one pair of boxes** with points, microseconds | **1.0** | 0.872 (0.831) | **0.860 (0.824)** | -0.9% |
| **one pair of 64-corner hulls** with points, microseconds | **7** | 6.118 (5.304) | **5.609 (5.318)** | +0.3% |

**How it was measured:** as in section 13, on the same block files, three sittings of both programs in turns, all kept,
median of the three and the least time of all passes. Raw files: `raw/p06-2026-12-29-contacts-{before,after}-m1{,-2,-3}.csv`.
Five sittings of both programs just before, not in the repository, gave the same: mixed 2.193 ms after and 2.168
before, 0.826 and 0.833, 5.319 and 5.293 microseconds. The PC was not empty: some medians are 1.6 times the least time.

**The cheapest pairs got slower, by about 10 nanoseconds each:** two spheres 84 instead of 74, two capsules 84 instead of
73, a sphere and a capsule with points 89 instead of 79, a box and a capsule with points 491 instead of 458 (least
times). None of the first three has a search at all. Why was not looked into; the other rows changed by less than 4%.

**How often the second search runs, and what one costs** (a scratch program that counts, not in the repository):

| | Searches | Second searches | One of them |
|---|---|---|---|
| mixed block | 2,385 | 1 (a box and a capsule) | 5 rounds, 4 to 6 microseconds |
| block of hulls of 16 corners | 2,697 | 1 | 8 rounds, 20 microseconds, the only one and so with cold caches |
| boxes; boxes turned; hulls of 32; hulls of 64 | 1,698; 883; 2,700; 2,700 | 0 | |
| spheres; capsules | 0 | 0 | |
| the pairs of AT-06-01 | 42,731 | 180 (0.4%) | 7 rounds, 11 microseconds on average, all processors busy |
| the six test files of Phase 6 | 3,528,371 | 7,540 (0.2%) | 7 rounds, 14 microseconds on average, all processors busy |

INFERENCE, not measured: if all 2,385 searches of the mixed block had to run again, at 11 microseconds each, the block
would take about 28 ms and not 2.2. No block comes near that; a real pile is Phase 9.
