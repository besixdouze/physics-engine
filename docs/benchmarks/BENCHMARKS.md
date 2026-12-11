# Benchmark plan

Phase 1, written 2026-12-02 as a plan with no results. **Since Phase 3 (2026-12-11) it
has its first results: section 7.** Every other result cell still says NOT RUN. A number
appears in this file only together with the command that produced it and a link to its
raw output.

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
| B5 | Snapshots at the same four body counts | save time, restore time and size in bytes, for the in-process snapshot and the portable image separately | phase 3 (first), phase 14 | **Phase 3: section 7.2** (bodies in free flight; no contacts, joints or events exist yet). Phase 14: NOT RUN |
| B6 | State hash at the same counts | time per hash | phase 3 | **Phase 3: section 7.3** |
| B7 | Broad-phase alone: 10,000 moving boxes, sizes 0.1 to 10 m | time to produce the sorted pair list; pairs | phase 4 | NOT RUN |
| B8 | Narrow-phase per pair kind, random poses | time per pair for each of the 10 pairs and for mesh triangles | phase 6, phase 7 | NOT RUN |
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
| No heap allocation in `World::step()` | BRIEF section 8, E6 | Phase 3: the test `at_03_10_no_heap_allocation_in_step` (`acceptance/tests/p03_alloc.rs`) passes in debug and in release. It is a test, not a timing, and it covers the step as it is in Phase 3: no collision and no solver |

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
