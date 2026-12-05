# Benchmark plan

Phase 1, written 2026-12-02. **This is a plan. It contains no results.** No engine code
exists and Rust is not installed on this PC. Every result cell below says NOT RUN. A
number appears in this file only together with the command that produced it and a link to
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
writes CSV) for whole scenes.

## 2. Scenes and measurements

| ID | Scene | What is measured | First run in | Result |
|---|---|---|---|---|
| B1 | 1,000 mixed bodies kept awake: a pile in a slowly tilting container, sleeping disabled | step time (median, p99, worst), per-stage breakdown, manifolds | phase 9; again phase 15 | NOT RUN |
| B2 | 5,000-body pile settling (AT-09-04 scene) | step time while awake, step time asleep, memory in use, peak manifolds | phase 9 | NOT RUN |
| B3 | 200 awake bodies: a co-op room (stack, ragdoll, carried box, rope) | step time | phase 9; phase 14 | NOT RUN |
| B4 | Re-simulation: restore, then 5, 10 and 25 ticks, at 100, 200, 500 and 1,000 awake bodies | total time per rollback; share spent on save and restore | phase 14 (G14.6) | NOT RUN |
| B5 | Snapshots at the same four body counts | save time, restore time and size in bytes, for the in-process snapshot and the portable image separately | phase 3 (first), phase 14 | NOT RUN |
| B6 | State hash at the same counts | time per hash | phase 3 | NOT RUN |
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
| No heap allocation in `World::step()` | BRIEF section 8, E6 | NOT RUN (it is a test, AT-03-10, not a timing) |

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

## 6. Under Path B (build on Box3D or Rapier)

All rows stay, and they would measure the chosen engine plus this project's layer. B8, B9
and B13 lose their purpose (no narrow-phase, solver or threading of our own to tune). B14
becomes the main table.
