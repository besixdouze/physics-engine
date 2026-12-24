# Phase 6 plan: narrow-phase for convex shapes

- Run type: plan (2026-12-24), on your order (D-055). Model: Claude Opus 5.6. Lock code 2c8d89a605b3.
- **Status: nothing in it is built.** The functions exist as signatures with the body `unimplemented!()`.
  D-056 and the five points of D-057 wait for your yes or no.
- Labels: RUN means I ran it in this run and saw the output. NOT RUN means I did not. VERIFIED,
  INFERENCE and UNVERIFIED are for claims about sources (section 17).
- "The throwaway" is the engine I wrote outside the project to try the tests (section 15). It is not in
  the repository. "Wrong engine N" is a row of the table in section 15.

## 0. What you decide, what the review must check, and your steps

### 0.1 For you to decide

| | Question | Recommended | If no |
|---|---|---|---|
| D-056 | Build the broad-phase trees again every 10 ticks? | A, yes, as step 10 | the time budget of section 6 does not close: 8.7 ms instead of 7.8 |
| D-057, 1 | AT-06-02 asks for 90% cover, which four points cannot always give. Accept the added rule? | yes | no engine can pass AT-06-02 as it is written |
| D-057, 2 | Change four rules and one constant of `MATH.md` that fail its own tests? | yes | the build run cannot pass the tests |
| D-057, 3 | The step calls the narrow-phase from Phase 8 on, not now? | yes | time and state in every step, for contacts that nothing uses yet |
| D-057, 4 | `overlap` with capsules and hulls in this phase; `World::shape_cast` and `World::closest_point` in Phase 10? | yes, both | the first stays `Unsupported`; the other two are in no phase of the roadmap |
| D-057, 5 | Two tests beyond AT-06-01 to 06, for E5 and E6? | yes | nothing shows E5 and E6 in this phase |

### 0.2 What the review must check hardest

1. **The one place where a test asks for less than the text of the spec:** the 90% cover (section 14,
   point 1). The test counts these pairs: 594 of 7,112 face contacts (RUN).
2. **The rules I changed** (4.4 to 4.8). Each has a wrong engine that follows the old text and fails.
3. **The oracles** in `acceptance/tests/support/p06_*.rs`. They share no code and no method with the engine.
   They were tried against cases with known answers, and only against engines that I wrote.
4. **The tests have met one right engine.** One that works in another way could meet a rule that is too
   tight. The rules beyond the spec's words are in section 14, points 2 to 6.
5. **The time** (section 6). The throwaway does not reach the budget, and I say so there.
6. **`P06-threads.patch` touches the library too** (`registry.rs`): it makes a type a parameter, so that the
   test can stop a thread at every step.

### 0.3 Your steps, after the test review

In your own terminal, in the project folder, with a clean `git status`. Each patch has its own header.

1. Apply `P06-threads.patch`, `P06-accept.patch` (only with a yes to D-057, 1) and `P06-ci.patch`. They
   were applied together, in this order, to a fresh clone (RUN).
2. Lock. By my count it must take **110 files** (95 today) and **99 tests** (85 today). NEW: the six files
   `acceptance/tests/p06_*.rs`, the eight `acceptance/tests/support/p06_*.rs`, and
   `acceptance/tests/support/p05_orders.rs`. CHANGED: `acceptance/tests/p05_threads.rs`,
   `.github/workflows/ci.yml`, `docs/spec/ACCEPTANCE.md`. **No line may say REMOVED or TEST REMOVED.**
3. **Not yet:** `P06-ci-hashes.patch`. It is for after step 8 of the build run.

With a yes to D-057, 4 a short plan fix run comes before the build run. It writes the test for `overlap`
and the patch of the locked test that pins `Unsupported`, together with what the review finds.

## 1. Goal, and what Phase 6 builds and does not

`docs/ROADMAP.md`: "Goal: correct contacts between spheres, boxes, capsules and hulls."

**Built:** four pure functions in `phys_collision`: `distance`, `penetration`, `contact`, `cast`, for all ten
pairs. The faces and edges of a hull, worked out when the asset is built. A read-only call for the viewer,
`World::debug_contacts`, and five scenes. Benchmark B8. With your yes: `overlap` for capsules and hulls, and
the repair of the trees.

**Not built:** no solver, so **bodies still pass through each other after this phase**. No stored contacts,
no warm starting, no contact events (Phase 8 and later). No meshes and no compounds (Phase 7). No sweep
inside the step (Phase 10). Nothing new in the C interface.

## 2. Steps

One commit each. After each step the workspace builds, all earlier tests pass, and the named p06 tests pass.

| Step | What | It is done when |
|---|---|---|
| 1 | Faces and edges of a hull and a box (4.2) | own unit tests: Euler's formula, every edge has two faces, slivers merged, the content hash unchanged |
| 2 | Closed forms of round shapes, GJK, `distance` (4.1, 4.3) | `at_06_05_closest_points` |
| 3 | `penetration`: SAT and the round shapes that cut in (4.4) | own unit tests against the oracle's formulas; `p06_pairs` gets past its depth part |
| 4 | `contact` for pairs with a sphere or a capsule (4.5, 4.6) | own unit tests: one or two points, IDs |
| 5 | `contact` for boxes and hulls: face, clipping, IDs (4.5, 4.6) | own unit tests |
| 6 | Reduction to four points (4.7) | all of `p06_manifolds` and `p06_pairs` |
| 7 | `cast` (4.8) | `p06_casts` and `p06_limits` |
| 8 | All 13 tests in debug and release; the hash files are written | `p06_determinism`, `p06_alloc`. **Then the run tells you that `P06-ci-hashes.patch` can go in** |
| 9 | `overlap` for capsules and hulls, only with a yes to D-057, 4 | the test of the plan fix run |
| 10 | D-056, only with your yes | pairs of every tick the same as before; benchmarks before and after |
| 11 | `World::debug_contacts`, scenes S8 to S12 (section 7) | own tests in the viewer; its output shown |
| 12 | Speed: the box path and the other changes of section 6; B8 | all 13 tests again; the table of section 6 filled in |
| 13 | `MATH.md` 1, 5.4, 6.4 to 6.7 and 14, ARCHITECTURE.md 5 to 7, README.md, FFI.md; the N-mutations; close | gate check, NOTES.md, STATUS.md |

- README.md and FFI.md name the thread test of `P06-threads.patch` in step 13.
- A step that turns out wrong is reported, not worked around. A test that seems wrong is BLOCKED.

## 3. Signatures

In `crates/phys_collision/src/narrow.rs`, committed in this run (f5b5939).

| Function | Gives | Section of `MATH.md` |
|---|---|---|
| `distance(a, b, hulls, hits)` | status, distance, a closest point of each shape in its own frame, rounds used | 6.3 |
| `penetration(a, b, hulls, hits)` | the least depth and its direction, or `None` if apart | 6.4 |
| `contact(a, b, margin, hulls, hits)` | normal, 0 to 4 points with gap and ID, a mark if a search hit its limit | 6.1 to 6.9 |
| `cast(a, motion, b, hulls, hits)` | hit, miss or limit; the fraction; the normal | 10.3, 14 |

- `Posed` is a shape with a `Frame`; the frame's origin is in `f64`. `LimitHits` counts for the caller.
- A hull slot without an asset gives `NoAsset`, as the queries of Phase 4 do.
- Limits: `MAX_CONTACT_POINTS` 4, `GJK_MAX_ITER` 32, `TOI_MAX_ITER` 20.
- Step 11 adds to `phys_world`: `debug_contacts(&self, out: &mut [DebugContact]) -> Result<usize, _>`, in the
  form of `debug_pairs`: sorted by pair key, `BufferTooSmall` with the number needed, no change of state.

## 4. Design choices

### 4.1 Frames and precision (`MATH.md` 6.10)

- State is `f32`, results are `f32`, **the arithmetic inside a pair is `f64`**, in the frame of the first
  shape. The bounds and queries of Phase 4 do the same. Only `+ - * /` and `sqrt`, in one fixed order.
- The origins are subtracted in `f64` before anything else. So a pair at 4,000 m is the same small numbers
  as a pair at the origin. World coordinates in `f32` fail (wrong engine 4).
- A stored rotation has length 1 only to 6e-8. `Frame` divides by the length, as in Phase 4.
- Results are in the frame of the shape they lie on, and they are rounded once, at the end.

### 4.2 Faces and edges of a hull

- The asset stores triangles. SAT and clipping need flat faces. Two triangles become one face if the far
  corner of **either** lies in the plane of the other, to 4e-7 of the size. Not of both: the plane of a
  sliver triangle is made of rounding, and its neighbour's is not.
- Worked out once in the constructor. It is derived data: `content_hash` and the image do not change. The
  asset gets larger; `ARCHITECTURE.md` says about 1.3 kB today, and step 1 measures it.
- A face that is only its first triangle fails (wrong engine 5).

### 4.3 GJK (6.3)

- As `MATH.md` has it, for the cores: a point, a segment or the corners. The radius is taken off at the end.
- Ties go to the lowest corner. The progress test uses 1e-12 instead of 1e-6, because the sums are `f64`.
  1e-6 passes the tests too (wrong engine 10), so this is a choice and not a finding.
- Below a distance of 1e-7 m the direction between two points is made of rounding. Then the direction comes
  from the axes of 4.4.

### 4.4 SAT (6.4)

- Faces of A, faces of B, and pairs of edges that pass the Gauss-map test: the arcs of the two edges cross
  on the unit sphere, and in the same half. The rule is from [Gregorius 2013] (VERIFIED). `MATH.md` 6.4
  names [Gregorius 2015] for it, and that talk only refers to the one of 2013. Step 13 corrects this. The
  sample code of the talk is "All rights reserved"; none of it is copied.
- **`PARALLEL_EPS` becomes 1e-12.** With the 1e-6 of `MATH.md` 1, two long boxes that are turned by 9e-4 rad
  get a depth that is wrong by up to **3.05 mm**, in 1,409 of 2,000 pairs; at 3e-4 rad by 1.02 mm. With
  1e-12 no error was found (RUN; wrong engine 9).
- `penetration` gives the least depth over all axes, exactly. `contact` may prefer a face by what 6.4
  allows: 5% of the depth plus 0.1 mm.

### 4.5 The normal and the face that is clipped (6.4, 6.5)

- **Which face of the other shape.** 6.5 says "the face of the other shape most against it". On a hull that
  can be a face that does not touch (wrong engine 16). New rule: from the corner that is lowest along the
  normal, take the edge that rises least, and of its two faces the one most against the normal.
- **A normal that leans by less than 1 degree from a face's normal** gets that face's points. Otherwise a box
  that leans by 0.05 degree stands on one point (wrong engine 17).
- For a gap below about 0.1 mm the normal comes from the features and not from the two closest points.

### 4.6 Clipping, IDs and buffers (6.5, 6.7)

- The incident face is clipped by the sides of the reference face. Points up to `margin` are kept. A corner
  that is outside a side by less than 1e-6 m counts as inside.
- **IDs do not name the reference face.** 6.7 builds an ID from the incident feature and the reference side.
  When the other shape becomes the reference, every ID changes although nothing moved (wrong engine 26). New
  rule, 32 bits: a corner of A, a corner of B, or the crossing of an edge of A with an edge of B, whichever
  shape was clipped. Sphere and capsule pairs have fixed IDs.
- **The same between ticks and after a restore.** An ID is a function of the two poses and shapes and of
  nothing else. There is no counter and no memory of the last tick. So a restored world gets the same IDs as
  the one that went on. AT-06-02 moves pairs by up to 1 mm and 0.1 degree and asks for 95% of the IDs. The
  least of the throwaway in nine groups each: faces 98.7%, edge on face 97.8%, edge on edge 97.4% (RUN).
- **Known weakness:** two equal boxes exactly on top of each other have corners of both at one place. The
  last bit decides which one names the point. Phase 8 or 9 has to look at it when impulses are kept.
- **Buffers** are arrays of fixed size on the stack. Two faces of at most 64 corners cross in at most 128
  points, and there is room for 128. So no point can be dropped for lack of room.

### 4.7 Reduction to four points (6.6)

- The order of 6.6 (deepest, farthest, largest triangle, most area) leaves less than 90% where 90% is
  possible (wrong engine 21).
- New rule: of all choices of four points, one of them as deep as any to within 1e-4 m, take the first by ID
  whose area is within 2% of the largest, and never below 90% of the whole polygon where 90% is possible.
  The 2% keeps the same points while a body moves a little. If the deepest points lie on one edge, both ends
  of that edge are kept.
- Cost: four nested loops, up to 128 points. Eight points, the most for two boxes, are 70 choices. Large
  hull faces are rare and slow; step 12 measures them.

### 4.8 Casts (10.3, 14)

- Conservative advancement: the distance between two convex shapes on a straight path is convex in time, so
  its tangent never passes the first touch. No fixed steps (wrong engine 36).
- **A query cast stops at 1e-5 m, not at the 5 mm of `TOI_TARGET_GAP`.** With 5 mm the time of touch of a
  short cast is wrong by more than AT-06-05 allows (wrong engine 28). The 5 mm stay for the sweep of Phase
  10, where they have a purpose.
- Near a tangent touch the steps become short. So before it stops, the cast looks 5e-4 of the motion ahead:
  if the shapes overlap there, the hit is proven.

### 4.9 When a search reaches its limit (6.9)

| Where | What the caller gets |
|---|---|
| `distance` | status `IterationLimit`. The points are points of the two shapes, so the distance is never too small, and may be too large. `hits.distance` goes up |
| `penetration` | the depth from the axes, which needs no search; `limit_hit` if a search inside stopped |
| `contact` | **points all the same**, made from the last result, with `limit_hit`. Never "no contact" |
| `cast` | status `IterationLimit` and a fraction up to which the shapes do not touch. `hits.cast` goes up |

It does happen. In 1,002,000 pairs of AT-06-03 the throwaway's distance search stopped at 32 rounds in
24,868, all built for that, and the cast at 20 rounds in 131,580 tangent touches (RUN). Random pairs need at
most 25 rounds. From Phase 8 the counts go into the `StepReport`.

### 4.10 State: none

**Nothing enters the image, the hash or the snapshot, and the versions stay 3.** The four functions are pure.
The step does not call them in this phase. The manifolds with their impulses come in Phase 8, and that phase
adds them to all three in the same run (CLAUDE.md, "Determinism").

## 5. The hard cases

Each is made on purpose in `support/p06_shapes.rs`, 30 pairs for each of the ten pair kinds and each seed.

| Case | What goes wrong | What the plan does | What fails if it is not done |
|---|---|---|---|
| Parallel edges | the cross product is rounding, or the axis is skipped and the depth is wrong by millimetres | 4.4: 1e-12 in `f64` | wrong engines 7, 8, 9 |
| Just touching | the direction between two equal points is noise; "apart" or "overlapping" flips | 4.3, 4.5: the normal from the features; distance 0 is `Overlapping` with depth 0 | 23, 31 |
| One inside the other | GJK has no direction; a depth towards the middle is too large | 4.4: SAT gives the nearest way out | 30, 35 |
| Needles (50 to 1) | slivers; nearly parallel long edges | 4.2, 4.4 | 1, 2, 5, 9 |
| Flat plates (50 to 1) | the thin side is missed; four points nearly on a line | 4.5, 4.7 | 16, 18, 20 |
| Size ratio up to 1,000 | the small shape is lost in the rounding of the large one | 4.1; tolerances in proportion to the size | 11 |
| 4,000 m from the origin | one `f32` step is 0.24 mm there | 4.1 | 4 |

**Limits that I state (G6.4):** sizes from 5 mm to 5 m, a ratio up to 1,000, an aspect up to 50, up to 4,000 m
from the origin. Beyond these the functions still end and still mark what did not converge (AT-06-03, also
with subnormal sizes), and nothing says how exact the answer is. The text allows 4 `ulp` at 4,000 m, about 1
mm; a model in `f32` world coordinates passes most pairs of boxes there and fails 14 to 20 of 1,000 (RUN).

## 6. Time budget

The goal, `docs/BRIEF.md` 8: "1,000 awake bodies within 8 ms per 60 Hz tick on my machine". Scene B1, a pile
in a tilting container, comes in Phase 9, so its number of pairs is **not known today**.

| Part of the step | Budget, 1 thread | Where from |
|---|---|---|
| Broad-phase | 1.4 ms | measured with D-056: 0.90 to 1.43 ms (section 10 of BENCHMARKS.md). **Without D-056: up to 2.3** |
| **Narrow-phase** | **2.0 ms** | what is left |
| Solver | 4.0 ms | `MATH.md` 8.7: "The budget is **4 ms** for the solve stage" |
| The rest | 0.4 ms | the whole step of Phase 3 took 0.42 ms |
| Together | 7.8 ms | without D-056: 8.7 ms, over the goal |

**What I measured** (RUN; this PC, a Ryzen 5 5600X; release, one thread; a dense block of 10 x 10 x 10 bodies
of about 0.5 m, where a body has up to 26 neighbours; `pair_times.txt`, `pair_times_fast.txt`):

| Block of 1,000 | Pairs | Touching or near | Throwaway | With five cheap changes |
|---|---|---|---|---|
| boxes tilted by up to 0.5 degree | 10,476 | 10,476 | 23.4 ms | **10.8 ms** (1.03 µs a pair) |
| boxes turned at random | 13,363 | 5,427 | 16.9 ms | 6.7 ms |
| spheres | 10,476 | 2,700 | 5.2 ms | 0.7 ms |
| capsules | 8,011 | 85 | 4.1 ms | 0.6 ms |
| hulls of 16 corners | 10,451 | 510 | 19.3 ms | 8.4 ms |
| hulls of 32 corners | 10,475 | 1,499 | 80.5 ms | 55 ms |
| hulls of 64 corners | 10,476 | 2,412 | 343 ms | **270 ms** |
| all four kinds, hulls of 16 | 10,628 | 1,511 | 9.8 ms | 4.3 ms |

The faster version passes all 13 tests (RUN). The five changes: a ball around each shape that only says
"farther than the margin" and is never used as the shape; the distance search before the axes; nine edge
directions for two boxes instead of 144 pairs; small buffers for boxes; small buffers for up to 16 corners.

**So the 2.0 ms are a goal, and nothing shows yet that they can be reached.** The mixed block needs twice as
much, the block of boxes five times. That block is harsher than a pile: in a loose heap a body may touch 6
to 12 others, which is 3,000 to 6,000 touching pairs (INFERENCE).

What the build run does, in this order, and every version has to pass all 13 tests:
1. The five changes above.
2. Each shape's rotation matrix once a tick and not once a pair. The frames cost 0.3 µs a pair today.
3. Clipping two boxes as a rectangle against a rectangle, in two dimensions.
4. For hulls: search the edges only near the closest features.

What it must never do for speed: fewer points, a bounding volume as a shape, a skipped axis, a shorter limit.

**When the run has to stop and tell you:**
- The mixed block takes more than 4 ms after step 12. Then the solver's 4 ms are in doubt before Phase 8.
- A touching pair of 64-corner hulls takes more than 20 µs. Today it is about 110 µs. D-012 names this case
  as a reason to change the method: "SAT on 64-vertex hulls being too slow in Phase 6 profiles". Until then:
  hulls of 16 corners or fewer are the ones to use for many moving bodies.

SIMD and threads belong to Phase 15 and are not counted here.

## 7. Scenes for you to open (E10)

New scenes of the viewer, S8 to S12. A contact point is a dot, its normal a short line, its ID a colour.
**Bodies pass through each other in all of them. That is right in this phase.** The scenes use bodies without
gravity and kinematic bodies that move by themselves, and the dots come from `World::debug_contacts`.

| Scene | What to do | Correct | Wrong |
|---|---|---|---|
| **S8 Every pair** | Watch. Ten pairs in a row, one for each combination. The right shape of each moves slowly into the left one and out again. | Dots appear shortly before the shapes meet and lie on their surfaces. Every line points from the left shape to the right one. A sphere has one dot, a lying capsule two, a box on a box four. | Dots in the air or deep inside; a line that jumps to the other side; a pair that never gets a dot. |
| **S9 A box tilts on a floor** | Watch. The box rocks from its face to an edge, to a corner and back. The button turns it by 45 degrees. | Four dots on the face, two on the edge, one on the corner. While the box rocks slowly a dot keeps its colour. | Dots that change colour while the box hardly moves; three or one on a flat face; flicker between four and two. |
| **S10 Far away** | Compare the left half and the right half. The left scene is at the origin, the right one is the same 4,000 m away. | Both look the same. | Dots on the right that tremble or stand beside the surface. |
| **S11 Hard shapes** | Go through them with the button: two crossed needles, two plates, a 5 mm box on a 5 m box, a small box inside a large one, two boxes with parallel edges, a six-sided hull on a floor. | Dots where the two shapes are nearest to each other. In the small-in-large case the line shows the shortest way out. The six-sided hull has four dots, and two corners of the hexagon have none. | No dots; a line along a needle instead of across it; a way out through the far side. |
| **S12 Casts** | Move the arrow with the keys. A shape is cast along it. | A pale copy stands where the shape first touches, and a line shows the normal. Along a thin wall there is no gap in the hits. | A copy inside the wall, or behind it, or none although the path crosses it. |

Each scene has its texts "todo", "right" and "wrong" in the viewer, like S1 to S7.

## 8. CI

`P06-ci.patch` (your order of 2026-12-16, D-046) and `P06-ci-hashes.patch` (E5, after step 8). Both only
after the test review.

| | Windows | Linux | macOS |
|---|---|---|---|
| The last run, 51597709607 on 1dc09f4 (2026-12-24, second try) | 25:21 | 19:39 | 21:29 |
| of it debug tests / release tests | 970 s / 416 s | 766 s / 339 s | 931 s / 274 s |

- Earlier runs on Windows: 23.5, 36:11 and 37:59 minutes. The limit is 60.
- **What the new tests add:** on this PC with 4 of its 12 processors 187 s in debug and 23 s in release (RUN,
  with the throwaway); with all 12 about 82 s and 11 s. On GitHub about 3 to 6 minutes for both (INFERENCE).
- **The change:** the debug and the release tests of a system become two jobs that run at the same time, each
  with 60 minutes. Nothing is left out: **no test, no case count and no tolerance changes.** The longest job
  is then the debug one on Windows, about 18.5 minutes plus the new tests.
- The jobs `machines` and `hashes` know the six names. If a name is in no run, `machines` is red.
- RUN: the two Python programs of the workflow on 11 made-up cases, for each of the two patches. NOT RUN: the
  workflow, which only GitHub can.
- The cost: macOS needs two machines, so "no machine" may come more often.
- **Until the build run CI is red,** on the 11 new tests that stop at a stub. In today's workflow that ends
  each job after the debug tests: the release tests, the wasm32 build, the gate's self-test and the native
  library are skipped, and the job `hashes` is red because the release files are missing (seen in run
  51657693137). With `P06-ci.patch` the release job runs whatever the debug job does.

## 9. Finding m-f: the thread test (`P06-threads.patch`)

Two tests for two questions. `at_05_02_every_order_of_calls` runs the library's own registry under two and
three scripted threads **in every order of their steps**, so a fault shows every time.
`at_05_02_busy_only_from_the_same_world` keeps its name and rule and makes a fixed number of calls with real
threads. Neither reads the clock or the number of processors. No new dependency.

All RUN in a clone. "First half" and "second half" are the two halves of finding M1, each put back.

| Library | Every order: failed | Real threads: failed on 1 / 2 / 3 / 12 processors |
|---|---|---|
| right | 0 of 80 | 0 / 0 / 0 / 0 of 10 each |
| first half put back | **80 of 80** | 0 / 10 / 10 / 10 of 10 each |
| second half put back | **80 of 80** | 0 / 0 / 0 / 2 of 10 each |

- The last column shows why real threads alone are not enough: they rarely meet at the right moment.
- Orders tried: 1,584 for two makers, 70 for a dead handle, 160 for two callers, 6,303 with a third thread.
- Time: both tests 7.5 s in debug and 4.3 s in release; on one processor up to 23 s.
- With the patch the 31 unit tests of `phys_ffi` and all p05 tests pass, debug and release (RUN).

## 10. Gate items

| Item | What proves it |
|---|---|
| G6.1 every pair against an oracle, with the degenerate cases | `p06_pairs::at_06_01_every_pair_against_the_oracle`, `at_06_01_the_oracles_know_the_exact_answers`, `at_06_06_swapped_and_moved_together` |
| G6.2 multi-point manifolds, stable IDs | `p06_manifolds`: `at_06_02_the_points_cover_the_contact`, `at_06_02_ids_come_back_after_a_small_move`, `at_06_02_an_id_that_comes_back_is_the_same_point`, `at_06_02_four_points_cannot_cover_every_polygon`; scene S9 |
| G6.3 non-convergence is found and handled; no endless loops | `p06_limits::at_06_03_what_does_not_converge_says_so` |
| G6.4 far away and large ratios, limits stated | `p06_pairs::at_06_04_far_from_the_origin`; the case `Ratio` of AT-06-01; section 5; scenes S10, S11 |
| G6.5 casts and closest points | `p06_casts::at_06_05_casts`, `at_06_05_closest_points`; scene S12 |
| E1 your outside gate | yours, after the gate review |
| E2 earlier tests, debug and release | `gate.py check --phase 6 --type build`, and CI |
| E3 every criterion mapped | this table, and NOTES.md of the build run |
| E4 new state saved and restored | none is added (4.10). The replay tests of Phases 3 to 5 pass unchanged. That an ID needs no memory: `p06_determinism` |
| E5 hashes on every platform | `p06_determinism::at_03_09_same_hashes_run_against_run_on_the_pairs_of_phase_6`, with `P06-ci-hashes.patch`. **Missing: wasm32** (K18) |
| E6 no heap | `p06_alloc::e6_the_narrow_phase_allocates_nothing`; the step's own tests of Phases 3 to 5 |
| E7 benchmarks | B8 and the table of section 6; D-056 before and after |
| E8 limits written, README true | section 5; STATUS.md; README.md in step 13 |
| E9 gate review | Claude Fable 5.2 (D-055) |
| E10 scenes | S8 to S12, yours |
| E11 approval | yours |

## 11. The tests

13 tests in 6 files, committed in this run (51eece4, 7918a3e). Above each stands which fake it catches.

| File | Tests | Cases for each run | N-oracle in the test |
|---|---|---|---|
| `p06_pairs.rs` | 4 | 10 pair kinds x 12 cases x 30 pairs x 3 seeds = 10,800; far: 1, 100, 1,000, 4,000 m | bounding spheres; world coordinates in `f32` |
| `p06_manifolds.rs` | 4 | 1,000 pairs for each of 3 kinds, 3 ways to touch and 3 seeds | one, two and three points; IDs by depth or by place |
| `p06_limits.rs` | 1 | 1,002,000 pairs under a guard that watches the time | the set must reach the limit |
| `p06_casts.rs` | 2 | 10,200 casts and 10,200 closest points for each of 10 pair kinds | 20 fixed steps; bounding spheres |
| `p06_determinism.rs` | 1 | pairs of every kind, two runs, a file with 193 lines | shapes one `f32` further along change the hash of every function |
| `p06_alloc.rs` | 1 | every function, every pair kind | the counter sees an allocation made on purpose |

- **At the stubs 11 fail, each with "not implemented"; 2 pass**, because they try the oracles only (RUN).
- A seed from `PHYS_ACCEPT_SEED` comes on top of the three fixed ones. 60 other seeds on the four files of
  AT-06: 0 of 240 runs failed (RUN; one later change of the throwaway was tried on the fixed seeds only).
- The oracles are in `f64`, share no code with the engine, and use other methods: least depth over all face
  and edge directions without pruning, distance by features, first touch by golden section and bisection.

## 12. Dependencies

None. No crate is added, to the engine or to the tests.

## 13. Risks

1. **Time** (section 6): the largest. The budget is not shown to be reachable.
2. **Hulls with many corners** are far too slow for piles. D-012 may come back to you.
3. **IDs of exactly aligned equal boxes** (4.6). A stack of cubes is that case. It matters from Phase 8 on.
4. **Contacts judged one by one can be right and a stack still shake.** Nothing in this phase can show that;
   the first stacks are in Phases 8 and 9.
5. **One machine may use a fused multiply-add.** Then hashes differ between systems. No test on one computer
   sees it (wrong engine 42). The comparison in CI does: 10 of 193 lines differ (RUN).
6. **The tests were passed by engines of one author.** See 0.2, point 4.

## 14. What is unclear in the specs

The first six are BC-60 to BC-62 in `docs/research/BRIEF_CHANGES.md`; their words are in `P06-accept.patch`.

1. AT-06-02: "face contacts give 3 or 4 points whose convex hull covers at least 90% of the true contact
   polygon's area". Four corners cover at most 66.7% of a regular hexagon, 72.4% of a pentagon, 70.7% of an
   octagon. **Read:** 90% wherever four points can reach it, else 90% of the most they can.
2. AT-06-01: "sizes 0.02 to 5 m" and "size ratio up to 1e3". 5 / 0.02 is 250. **Read:** down to 5 mm in the
   case of the ratio.
3. AT-06-01: "depth within 1e-4 relative + 2e-5 m", and `MATH.md` 6.4: "Face axes are preferred over an edge
   axis unless the edge axis is better by more than 5% of the depth plus 0.1 mm". One number cannot be both.
   **Read:** the first for `penetration`, the second for `contact`.
4. AT-06-02: "face on face, edge on face and edge on edge". The 90% is an area, and an edge has none.
   **Read:** 90% of the length of the edge that lies on the other shape. This rule is mine.
5. AT-06-05: "the cast stops at a small target gap". How small? **Read:** 2e-5 m.
6. AT-06-03 "1e6 random and adversarial pairs", AT-06-05 "1e4 random casts and closest-point queries per
   pair". For each seed or together? **Read:** together over the three seeds.
7. `MATH.md` 6.5: "the face of the other shape most against it". See 4.5.
8. `MATH.md` 6.6: "In this order: the deepest point; the point farthest from it; ...". See 4.7.
9. `MATH.md` 6.7: "the crossing of incident edge `i` with reference side plane `j`". See 4.6.
10. `docs/spec/ARCHITECTURE.md` 7 on `overlap`: "`Unsupported` until Phase 6", and on the others:
    "`shape_cast` and `closest_point` come later." No phase of the roadmap names them. D-057, 4.

Beyond the words of the spec the tests also ask: that the normal of a cast parts the two shapes at the touch;
that an ID that comes back is the same point. In one place they ask for less than one may read into the text:
AT-06-06 compares the points of a swapped or moved pair one by one only where the oracle says that there is
one set of points to choose (4,249 pairs, RUN). Elsewhere it compares depth and normal, and each point is held
to the rules of AT-06-01. A cast that misses by less than the target gap is counted and not judged, as the
text says.

## 15. The proof: one right engine and 42 wrong ones

RUN in a clone at `D:\dev\phase-06-evidence\plan\` (its README.md says what each file is; the raw result is
`wrong_result.txt`). The right one passes all 13 tests, debug and release, and both write the same hash file.
**Of the 42 wrong ones 40 fail.** Numbers in the last column: tests that failed in that file.

| N | The fault | Failed in |
|---|---|---|
| 1 | bounding spheres as shapes | pairs 3, manifolds 3, limits 1, casts 2, determinism 1, alloc 1 |
| 2 | a hull replaced by its bounding box | pairs 3, manifolds 1, limits 1, casts 2, determinism 1 |
| 3 | a capsule replaced by its bounding box | pairs 3, limits 1, casts 2, determinism 1 |
| 4 | world coordinates in `f32` | pairs 1, limits 1, casts 2 |
| 5 | a face of a hull is only its first triangle | pairs 3, manifolds 2 |
| 6 | the faces of the second shape forgotten | pairs 3, manifolds 1, limits 1, casts 1, determinism 1 |
| 7 | no edge-edge axis at all | pairs 3, manifolds 2, limits 1, casts 1, determinism 1 |
| 8 | one edge of the first shape forgotten | pairs 3, manifolds 1, limits 1, casts 1, determinism 1 |
| 9 | `PARALLEL_EPS` 1e-6, as `MATH.md` 1 says | pairs 3 |
| **10** | `GJK_REL_EPS` 1e-6, as `MATH.md` 1 says | **passes.** Not a fault: the answers stay inside every tolerance |
| 11 | a loose distance search (1e-2) | pairs 3, manifolds 1, limits 1, casts 2, determinism 1 |
| 12 | a distance search without a limit | limits 1 |
| 13 | a search that did not converge says "separated", with no flag and no count | limits 1 |
| 14 | a flag without a count | limits 1 |
| 15 | "no contact" at the iteration limit, no flag | limits 1 |
| 16 | the incident face of `MATH.md` 6.5 to the letter | pairs 3, manifolds 1 |
| 17 | no face for a normal that leans by less than a degree | pairs 1, manifolds 2 |
| 18 | one point where four are needed | pairs 1, manifolds 3, alloc 1 |
| 19 | three points at most | pairs 3, manifolds 1, alloc 1 |
| 20 | the first four points, not the best | pairs 3, manifolds 1 |
| 21 | the reduction order of `MATH.md` 6.6 to the letter | manifolds 1 |
| 22 | the point on B given in the frame of A | pairs 3, manifolds 1 |
| 23 | a negative gap while the shapes are apart | pairs 3, manifolds 1 |
| 24 | IDs from the order of the array | manifolds 1 |
| 25 | a flipped normal | pairs 3, manifolds 1, limits 1 |
| 26 | IDs that name the reference face, as `MATH.md` 6.7 | manifolds 1 |
| 27 | a cast that did not converge says "miss", with no flag and no count | limits 1 |
| 28 | a cast that stops at the 5 mm of `MATH.md` 1 | casts 1 |
| 29 | a normal not turned back for one swapped pair of kinds | pairs 1, limits 1 |
| 30 | the depth towards the other shape's middle | pairs 3, limits 1, determinism 1 |
| 31 | a slop of 1 mm in the depth | pairs 3, limits 1, determinism 1 |
| 32 | the points not swapped back in a swapped pair | pairs 1 |
| 33 | the pair margin ignored | pairs 3, manifolds 2, limits 1 |
| 34 | points beyond the pair margin | pairs 3 |
| 35 | nothing where one core is inside the other | pairs 3, limits 1 |
| 36 | a cast with 20 fixed steps | limits 1, casts 1, determinism 1 |
| 37 | "no contact" at the iteration limit, with the flag | limits 1 |
| 38 | the motion of a cast in the frame of the shape | casts 1 |
| 39 | the incident face not clipped at the sides | pairs 3, manifolds 3 |
| 40 | a buffer on the heap in every contact | alloc 1 |
| 41 | a search that starts where the last one ended | determinism 1 |
| **42** | a fused multiply-add, on this machine only | **passes here.** 10 of 193 lines of its hash file differ, so the comparison in CI is what sees it (NOT RUN there) |

Not tried: two faults at once; a fault that shows only in some release build of another compiler.

## 16. What this run did not do

- No implementation. The throwaway is not a proposal for the code, and the build run must not copy it: it
  was written to pass the tests, not to be read.
- The CI workflow, the scenes and `World::debug_contacts` were not tried.
- Scene B1 does not exist, so the budget rests on a block of bodies that I chose.
- No test for `overlap` with capsules and hulls (D-057, 4).

## 17. Sources

| Source | Used for | Label |
|---|---|---|
| [Gregorius 2013] D. Gregorius, talk on the separating axis test between convex polyhedra, GDC 2013, slides (`media.steampowered.com/apps/valve/2013/DGregorius_GDC2013.zip`) | the Gauss-map test (4.4) | VERIFIED: opened in this run. "All rights reserved": nothing copied |
| [Gregorius 2015] D. Gregorius, talk on robust contact creation for physics simulations, GDC 2015 (`media.steampowered.com/apps/valve/2015/DirkGregorius_Contacts.pdf`) | clipping, merged faces, preference for faces, reduction by area | VERIFIED: opened in this run. For the Gauss-map test it says "Please refer to my GDC 2013 presentation for details!" |
| E. Catto, "Computing Distance", GDC 2010 | GJK | VERIFIED in Phase 0, not opened again |
| `docs/spec/MATH.md` 6, 10.1, 10.3, 14; its check script Q | everything else | in the repository |
