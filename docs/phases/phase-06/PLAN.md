# Phase 6 plan: narrow-phase for convex shapes

- Run types: plan (2026-12-24, D-055), test review (`P06-test-REVIEW.md`: FAIL, fourteen findings), plan
  fix (2026-12-24, on your order; this text). Model of the plan and the fix: Claude Opus 5.6. Lock code
  2c8d89a605b3.
- **Status: nothing in it is built.** The functions exist as signatures with the body `unimplemented!()`.
  All questions of the plan run are decided: **D-058**.
- Labels: RUN means the plan run or the fix run ran it and saw the output. NOT RUN means neither did.
  VERIFIED, INFERENCE and UNVERIFIED are for claims about sources (section 17).
- "The planner's engine" and "the reviewer's engine" are the two throwaways outside the project with which
  the tests were tried (section 15). The first finds depths with separating axes, the second with closest
  points and EPA. Both follow the rules of D-058 now, and a third, made from the second, has the exact mix of
  D-058, point 6. "Wrong engine N" is a row of a table in section 15.

## 0. What was decided, what a second look must check, and your steps

### 0.1 Decided (D-058)

| | Question | Your answer |
|---|---|---|
| D-056 | Arrange the broad-phase trees anew every 10 ticks? | yes, option A, with other words: it changes no box, the tick number alone starts it, nothing reads the shape of a tree |
| D-057, 1 | AT-06-02 asks for 90% cover, which four points cannot always give | yes: 90% wherever four points can reach it |
| D-057, 2 | Four rules and one constant of `MATH.md` that fail its own tests | yes, without the 2% clause of the reduction and without the fourth kind of ID |
| D-057, 3 | The step calls the narrow-phase from Phase 8 on, not now | yes |
| D-057, 4 | `overlap` with capsules and hulls in this phase; `World::shape_cast` and `World::closest_point` in Phase 10 | yes, both |
| D-057, 5 | Two tests beyond AT-06-01 to 06, for E5 and E6 | yes |
| D-012 | How to find the depth of two polytopes | replaced: a closed form for two boxes, EPA with a hull, the axes where EPA fails (4.4) |
| F14 | When the build run is over budget | section 6: 2.0 ms, 0.35 µs, 20 µs. It then finishes its documents and leaves the decision to you |

### 0.2 What a second look must check hardest

1. **The three places where a test asks for less than the text of the spec** (the header of
   `P06-accept.patch` names them): the 90% cover (594 of 7,112 face contacts, RUN), an ID that is found
   again (95%), and the points of a swapped pair where more than one choice is right.
2. **What the fix run chose where D-058 left it open.** The list is at the end of D-058.
3. **The oracles** in `acceptance/tests/support/p06_*.rs`. They share no code and no method with the engine.
   They were tried against cases with known answers and against three engines of two authors.
4. **The time** (section 6). No engine I know of reaches the budget in this way of working, and I say so
   there.
5. **`P06-threads.patch` touches the library too** (`registry.rs`): it makes a type a parameter, so that the
   test can stop a thread at every step.

### 0.3 Your steps

In your own terminal, in the project folder, with a clean `git status`. Each patch has its own header.

1. Apply, in this order: `P06-threads.patch`, `P06-queries.patch`, `P06-ci.patch`, `P06-accept.patch`. The
   four and the fifth of point 3 were applied together to a fresh clone (RUN).
2. Lock. By my count it must take **112 files** (95 today) and **107 tests** (85 today).
   - CHANGED, four: `.github/workflows/ci.yml`, `acceptance/tests/p04_queries.rs`,
     `acceptance/tests/p05_threads.rs`, `docs/spec/ACCEPTANCE.md`.
   - NEW, seventeen: `acceptance/tests/p06_alloc.rs`, `p06_casts.rs`, `p06_determinism.rs`,
     `p06_limits.rs`, `p06_manifolds.rs`, `p06_pairs.rs`, `p06_queries.rs`, `p06_rebuild.rs`; and in
     `acceptance/tests/support/`: `p05_orders.rs`, `p06.rs`, `p06_distance.rs`, `p06_engine.rs`,
     `p06_hard.rs`, `p06_judge.rs`, `p06_overlap.rs`, `p06_region.rs`, `p06_shapes.rs`.
   - **No line may say REMOVED or TEST REMOVED.**
3. **Not yet:** `P06-ci-hashes.patch`. It is for after step 8 of the build run, and needs `P06-ci.patch`.

From the lock to step 9 of the build run `at_04_06_query_arguments` is red too: `P06-queries.patch` lets it
ask for the answer that step 9 brings.

## 1. Goal, and what Phase 6 builds and does not

`docs/ROADMAP.md`: "Goal: correct contacts between spheres, boxes, capsules and hulls."

**Built:** four pure functions in `phys_collision`: `distance`, `penetration`, `contact`, `cast`, for all ten
pairs. The faces and edges of a hull, worked out when the asset is built. A read-only call for the viewer,
`World::debug_contacts`, and five scenes. Benchmark B8. `overlap` for capsules and hulls, and the repair of
the trees (D-056).

**Not built:** no solver, so **bodies still pass through each other after this phase**. No stored contacts,
no warm starting, no contact events (Phase 8 and later). No meshes and no compounds (Phase 7). No sweep
inside the step (Phase 10). Nothing new in the C interface.

## 2. Steps

One commit each. After each step the workspace builds, all earlier tests pass, and the named p06 tests pass.

| Step | What | It is done when |
|---|---|---|
| 1 | Faces and edges of a hull and a box (4.2) | own unit tests: Euler's formula, every edge has two faces, slivers merged, the content hash unchanged |
| 2 | The refusal of bad numbers (4.11); closed forms of round shapes, GJK, `distance` (4.1, 4.3) | `at_06_05_closest_points`; `at_06_03_bad_numbers_are_refused` gets past its `distance` part |
| 3a | The separating axes: two boxes in closed form; every axis with a hull (4.4) | own unit tests against the oracle's formulas |
| 3b | EPA with its limit, its own check and the counted fall back; `penetration` (4.4) | own unit tests: EPA against the separating axes on 10,000 pairs or more of each kind with a hull, hard cases included; a pair made for each of the three ways to fall back, and the count |
| 4 | `contact` for pairs with a sphere or a capsule (4.5, 4.6) | own unit tests: one or two points, IDs; `at_06_01_a_capsule_with_no_cylinder_is_a_sphere` |
| 5 | `contact` for boxes and hulls: face, clipping, IDs (4.5, 4.6) | own unit tests |
| 6 | Reduction to four points (4.7) | all of `p06_manifolds` and `p06_pairs` |
| 7 | `cast` (4.8) | `p06_casts` and `p06_limits` |
| 8 | The tests of steps 2 to 7 in debug and release; the hash files are written | `p06_determinism`, `p06_alloc`. **Then the run tells you that `P06-ci-hashes.patch` can go in** |
| 9 | `overlap` for capsules and hulls (4.12). The core's own test in `crates/phys_world/src/query/tests.rs` that pins `Unsupported` for them asks for the answer instead: your yes to D-057, point 4 | `p06_queries`; `at_04_06_query_arguments` as `P06-queries.patch` leaves it |
| 10 | D-056: the trees arranged anew (4.13) | `p06_rebuild` still passes; own unit test: a world made from an image has the same tree, node for node, as the one that went on, after the first tick that arranges them; pairs, boxes, queries and hashes of the Phase 4 scenes the same as before; benchmarks before and after |
| 11 | `World::debug_contacts`, scenes S8 to S12 (section 7) | own tests in the viewer; its output shown |
| 12 | Speed: the changes of section 6; B8 | all 21 tests of Phase 6 again; the table of section 6 filled in; the three limits of section 6 |
| 13 | What the code taught about `MATH.md` 1, 5.4, 6 and 14 and ARCHITECTURE.md 5 to 7; README.md, FFI.md; the N-mutations; close | gate check, NOTES.md, STATUS.md |

- README.md and FFI.md name the thread test of `P06-threads.patch` in step 13.
- Step 3b opens the source of EPA first (section 17). `MATH.md` 6.8 has the method.
- Step 10 needs its own test because no result shows the arrangement of a tree, and none may (D-058, point
  1). `p06_rebuild` looks at it through the one window there is, a buffer that is too small. That shows a
  counter, and it does not show a builder that breaks ties by node number (section 15).
- A step that turns out wrong is reported, not worked around. A test that seems wrong is BLOCKED.

## 3. Signatures

In `crates/phys_collision/src/narrow.rs` (f5b5939, changed by the fix run in f9230f3).

| Function | Gives | Section of `MATH.md` |
|---|---|---|
| `distance(a, b, hulls, hits)` | status, distance, a closest point of each shape in its own frame, rounds used | 6.3 |
| `penetration(a, b, hulls, hits)` | the least depth and its direction, or `None` if apart | 6.4, 6.8 |
| `contact(a, b, margin, hulls, hits)` | normal, 0 to 4 points with gap and ID, a mark if a search hit its limit | 6.1 to 6.11 |
| `cast(a, motion, b, hulls, hits)` | hit, miss or limit; the fraction; the normal | 14 |

- `Posed` is a shape with a `Frame`; the frame's origin is in `f64`.
- Each returns a `Result`. `PairError::BadInput`: a number that no pair has (4.11). `PairError::NoAsset`: a
  hull slot without an asset, as the queries of Phase 4 do. If both are wrong, `BadInput`.
- `LimitHits` counts for the caller: `distance` and `cast` (a search at its limit), `fallback` (EPA gave the
  pair to the separating axes), `bad_input` (refused).
- Limits: `MAX_CONTACT_POINTS` 4, `GJK_MAX_ITER` 32, `TOI_MAX_ITER` 20, `CAST_LEFT` 1e-5. `EPA_MAX_ITER` is a
  private number of step 3b.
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

### 4.4 The depth and its direction (6.4, 6.8; D-058, which replaces D-012)

| Pair | Method |
|---|---|
| two boxes | the 15 separating axes in closed form, from the two rotation matrices |
| two polytopes that overlap, one of them a hull | GJK says that they overlap; EPA gives the depth and the direction |
| the same, if EPA reaches its limit, fails its own check or finds no tetrahedron | every separating axis, counted in `LimitHits::fallback` |
| a capsule whose axis cuts into a box or a hull | the separating axes of a segment and a polytope |

- **Why not the axes for hulls:** a touching pair of 64-corner hulls takes 110 to 115 µs with them and 5 µs
  with closest points and EPA (RUN, both engines; section 6).
- **EPA cannot be wrong in silence.** The depth along the direction it found is measured again from the two
  shapes. If it is not the depth that was reported, the pair goes to the axes. A depth along any direction
  is never less than the least one; so a direction that is only nearly right gives a depth that is a little
  too large, and the rule for the end of the search bounds that by 1e-11 of the size.
- **No state is kept between ticks:** no last axis, no last polytope. Rapier and Box3D do keep such data
  (section 6), and that is the larger part of their speed.
- **With a hull, all axes:** faces of A, faces of B, and pairs of edges that pass the Gauss-map test: the
  arcs of the two edges cross on the unit sphere, and in the same half. The rule is from [Gregorius 2013]
  (VERIFIED). The sample code of the talk is "All rights reserved"; none of it is copied.
- **`PARALLEL_EPS` is 1e-12.** With 1e-6 two long boxes that are turned by 9e-4 rad get a depth that is wrong
  by up to **3.05 mm**, in 1,409 of 2,000 pairs; at 3e-4 rad by 1.02 mm. With 1e-12 no error was found (RUN;
  wrong engine 9).
- `penetration` gives the least depth over all directions, exactly. `contact` may prefer a face by what 6.4
  allows: 5% of the depth plus 0.1 mm.
- **Not tried:** the closed form of two boxes and EPA in one engine. The planner's engine has the axes for
  every pair, the reviewer's has closest points and EPA for every pair with a polytope.

### 4.5 The normal and the face that is clipped (6.4, 6.5)

- **Which face of the other shape.** 6.5 says "the face of the other shape most against it". On a hull that
  can be a face that does not touch (wrong engine 16). New rule: from the corner that is lowest along the
  normal, take the edge that rises least, and of its two faces the one most against the normal.
- **A normal that leans by less than 1 degree from a face's normal** gets that face's points. Otherwise a box
  that leans by 0.05 degree stands on one point (wrong engine 17). The 1 degree is [PROPOSED], and Phase 8
  settles it on stacks (D-058, point 4).
- **The contact of two leaning faces is the corners inside the margin** (D-058, point 4). A corner above the
  margin is left out, and no point is made on the line where the gap equals the margin. So a box that leans
  by some degrees stands on two points, or one, until its far corners come near.
- For a gap below about 0.1 mm the normal comes from the features and not from the two closest points.

### 4.6 Clipping, IDs and buffers (6.5, 6.7)

- The incident face is clipped by the sides of the reference face. Points up to `margin` are kept. A corner
  that is outside a side by less than 1e-6 m counts as inside.
- **IDs do not name the reference face.** 6.7 builds an ID from the incident feature and the reference side.
  When the other shape becomes the reference, every ID changes although nothing moved (wrong engine 26). New
  rule, 32 bits, **three kinds**: a corner of A, a corner of B, or the crossing of an edge of A with an edge
  of B, whichever shape was clipped. Sphere and capsule pairs have fixed IDs. The fourth kind of the plan run
  (a place between two sides that are not next to each other) is gone: such a point is the corner nearest to
  it (D-058, F7; `MATH.md` 6.7).
- **In the other order of the two shapes** the numbers may differ, and they name the same places: two points
  with one ID in the one order have one ID in the other (D-058, F4; AT-06-06).
- **The same between ticks and after a restore.** An ID is a function of the two poses and shapes and of
  nothing else. There is no counter and no memory of the last tick. So a restored world gets the same IDs as
  the one that went on. AT-06-02 moves pairs by up to 1 mm and 0.1 degree and asks for 95% of the IDs. The
  least of the throwaway in nine groups each: faces 98.7%, edge on face 97.8%, edge on edge 97.4% (RUN).
- **Known weakness:** two equal boxes exactly on top of each other have corners of both at one place. The
  last bit decides which one names the point. Your rule for Phase 8 (D-058, point 11): a point whose ID is
  not found takes the impulse of the nearest old point of that pair, and this case is one of its scenes.
- **Buffers** are arrays of fixed size on the stack. Two faces of at most 64 corners cross in at most 128
  points, and there is room for 128. So no point can be dropped for lack of room.

### 4.7 Reduction to four points (6.6)

- The order of 6.6 (deepest, farthest, largest triangle, most area) leaves less than 90% where 90% is
  possible (wrong engine 21).
- New rule: of all choices of four points, one of them as deep as any to within 1e-4 m, take the one with the
  largest area; equal areas go to the lowest IDs. If the points level with the deepest lie on one line, both
  ends of that line are kept, unless they are nearer than 0.1 mm to each other. `MATH.md` 6.6 says what "level"
  is and which two points are the ends.
- The plan run let the choice stay with one that was up to 2% smaller. That clause is gone (D-058, F6). What
  it costs: more IDs change while a body moves a little. AT-06-02 still finds at least 95% of them again
  with both engines (RUN).
- Cost: four nested loops, up to 128 points. Eight points, the most for two boxes, are 70 choices. Large
  hull faces are rare and slow; step 12 measures them.

### 4.8 Casts (10.3, 14)

- Conservative advancement: the distance between two convex shapes on a straight path is convex in time, so
  its tangent never passes the first touch. No fixed steps (wrong engine 36).
- **A query cast stops by the part of the motion that is left** (D-058, point 3): a hit is reported when at
  most `CAST_LEFT`, 1e-5 of the motion, is left before the touch, and a look at the end of that part shows
  that the shapes do touch there. So it is early by at most 1 mm in a cast of 100 m, and **a reported hit is
  never late**: the fraction is rounded down. The 5 mm of `TOI_TARGET_GAP` make the time of touch of a short
  cast wrong by more than AT-06-05 allows (wrong engine 28); they stay for the sweep of Phase 10.
- The look ahead has a purpose: a small part that is left does not prove a touch, for example where a corner
  passes close by a corner (wrong engine 142 in section 15).
- A cast of length zero is a hit at 0 if the shapes overlap, else a miss. A capsule with half height 0
  behaves exactly like a sphere (D-058, F8; `MATH.md` 14 and 6.1).

### 4.9 When a search reaches its limit (6.9)

| Where | What the caller gets |
|---|---|
| `distance` | status `IterationLimit`. The points are points of the two shapes, so the distance is never too small, and may be too large. `hits.distance` goes up |
| EPA inside `penetration` and `contact` | the depth from the separating axes. No mark, because the answer is not worse; `hits.fallback` goes up |
| `penetration` | `limit_hit` if a distance search inside stopped |
| `contact` | **points all the same**, made from the last result, with `limit_hit`. Never "no contact" |
| `cast` | status `IterationLimit` and a fraction up to which the shapes do not touch. `hits.cast` goes up |

It does happen. In 1,002,000 pairs of AT-06-03 the throwaway's distance search stopped at 32 rounds in
24,868, all built for that, and the cast at 20 rounds in 131,580 tangent touches (RUN). Random pairs need at
most 25 rounds. From Phase 8 the counts go into the `StepReport`.

### 4.10 State: none

**Nothing enters the image, the hash or the snapshot, and the versions stay 3.** The four functions are pure.
The step does not call them in this phase. The manifolds with their impulses come in Phase 8, and that phase
adds them to all three in the same run (CLAUDE.md, "Determinism").

### 4.11 Numbers that are refused (D-058, F9; `MATH.md` 6.11)

- NaN, an infinity, a rotation of length zero, a size that is none, a margin below zero, and a pair that
  reaches over more than an `f32` holds: the answer is `BadInput`, and `hits.bad_input` goes up by one.
  **Never a panic, never "apart", never a contact** (wrong engines 109 and 110).
- `World` never passes such numbers on (AT-03-10). This is the second lock, for whoever calls the four
  functions directly.

### 4.12 `overlap` with capsules and hulls (D-057, point 4; `MATH.md` 14)

- The volume that asks may be any of the four kinds. For a sphere or a box the rules of Phase 4 stay. For a
  capsule or a hull a shape is in the set if `distance` says `Overlapping`; no depth is needed. **A shape
  for which the search stops at its limit is in the set**: what is not known is not left out in silence.
- `at_04_06_query_arguments` is locked and asks for `Unsupported` today. `P06-queries.patch` changes that.

### 4.13 The trees, arranged anew (D-056 as D-058 has it; `MATH.md` 5.3)

- At the start of a step whose tick number is divisible by 10 the leaves of both trees are cut in halves, by
  the centres of their boxes, again and again. **No box changes.** The tick number alone starts it, so it
  needs no new state: a restored world does it in the same ticks as the one that went on.
- A step that is refused in such a tick leaves the trees cut, and nothing that can be asked is different.
- **Nothing reads the arrangement as a result:** no order of pairs or of query answers, no node number, no
  size of a tree (wrong rebuilds 1 to 8 in section 15).

## 5. The hard cases

Each is made on purpose in `support/p06_shapes.rs`, 30 pairs for each of the ten pair kinds and each seed.

| Case | What goes wrong | What the plan does | What fails if it is not done |
|---|---|---|---|
| Parallel edges | the cross product is rounding, or the axis is skipped and the depth is wrong by millimetres | 4.4: 1e-12 in `f64` | wrong engines 7, 8, 9 |
| Just touching | the direction between two equal points is noise; "apart" or "overlapping" flips | 4.3, 4.5: the normal from the features; distance 0 is `Overlapping` with depth 0 | 23, 31 |
| One inside the other | GJK has no direction; a depth towards the middle is too large | 4.4: EPA, or the axes for two boxes and as the fall back, give the nearest way out | 30, 35 |
| Faces that lean by 0.06 to 10 degrees (`p06_manifolds`) | one point where a box still stands on an edge or on four corners | 4.5: every corner inside the margin | 17, 133, 134, 135 |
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

**What the plan run measured** (RUN; this PC, a Ryzen 5 5600X; release, one thread; a dense block of 10 x 10 x
10 bodies of about 0.5 m, where a body has up to 26 neighbours; `pair_times.txt`, `pair_times_fast.txt`). Both
throwaways use the separating axes for every pair, the method that D-058 replaces for hulls:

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

The five changes: a ball around each shape that only says "farther than the margin" and is never used as the
shape; the distance search before the axes; nine edge directions for two boxes instead of 144 pairs; small
buffers for boxes; small buffers for up to 16 corners.

**What two finished engines need for the same bodies** (RUN in the fix run, all in one sitting on a PC that
was busy with other programs, so the numbers of ours are higher than in the table above; median, in brackets
the least time; BENCHMARKS.md section 11 has all of it and what differs between the engines):

| Nothing kept between ticks | Rapier 0.36.1 | Box3D 0.1.0 | Best trial of ours | Your limit (F14) |
|---|---|---|---|---|
| the mixed block | 3.65 ms (2.90) | 7.96 ms (6.89) | 5.45 ms (4.46), axes with the five changes | **2.0 ms** |
| one pair of boxes that touch or are near | 0.71 µs (0.63) | 1.64 µs (1.36) | 1.24 µs (1.05), the same | **0.35 µs** |
| one such pair of 64-corner hulls | 4.4 µs (3.6) | refuses these hulls | 8.5 µs (7.5), GJK and EPA | **20 µs** |

**So, plainly:**
- **2.0 ms and 0.35 µs are not realistic in this way of working.** Rapier, in `f32`, needs 1.5 to 1.8 times
  the one and 1.8 to 2 times the other. I expect the build run to end OVER BUDGET on both. The mix of D-058
  should start between 4 and 5.5 ms for the mixed block (INFERENCE; nobody has built it).
- **20 µs is realistic.** That is what the change of method brings: 127 µs with the separating axes, 8.5 with
  EPA.
- **Rapier and Box3D get below 2 ms by not testing a pair again that moved by less than 5 cm.** For the mixed
  block that gives 1.0 to 1.7 ms with slow bodies and 2.9 to 3.6 ms with fast ones. D-058, point 6, says "No
  state is kept between ticks", so this is not open to the build run. If you want it one day: what is kept
  is then state, goes into the snapshot and the hash, and points that were not computed again are up to 5 cm
  out of date.
- The block of boxes is harsher than a pile: in a loose heap a body may touch 6 to 12 others, which is 3,000
  to 6,000 touching pairs (INFERENCE).

**What the build run does in step 12,** in this order; every version has to pass all 21 tests of Phase 6:
1. The five changes above, as far as the method still has a use for them.
2. Each shape's rotation matrix once a tick and not once a pair. The frames cost 0.3 µs a pair in the trial.
3. Clipping two boxes as a rectangle against a rectangle, in two dimensions.
4. For hulls: the corner of a hull that is farthest in a direction by walking along its edges, where that is
   faster than looking at all corners.

What it must never do for speed: fewer points, a bounding volume as a shape, a skipped axis, a shorter limit,
or anything kept from the last tick.

**OVER BUDGET (your rule, D-058, point 7).** The build run is over budget if, after step 12,
- the mixed block takes more than **2.0 ms**, or
- a touching pair of boxes takes more than **0.35 µs**, or
- a touching pair of 64-corner hulls takes more than **20 µs**.

It then finishes its documents, writes OVER BUDGET at the top of its report and leaves the decision to you. It
does not stop earlier for it, and it does not try a fourth way of its own. The times are the medians of 5 runs
on a PC as quiet as it can be, with the least times beside them.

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
- **What the new tests add:** on this PC with 4 of its 12 processors 302 s in debug and 42 s in release (RUN
  with a trial engine; the plan run's 13 tests took 187 s and 23 s). On GitHub about 6 to 10 minutes for both
  (INFERENCE).
- **The change:** the debug and the release tests of a system become two jobs that run at the same time, each
  with 60 minutes. Nothing is left out: **no test, no case count and no tolerance changes.** The longest job
  is then the debug one on Windows, about 18.5 minutes plus the new tests.
- The jobs `machines` and `hashes` know the six names. If a name is in no run, `machines` is red.
- RUN: the two Python programs of the workflow on 11 made-up cases, for each of the two patches. NOT RUN: the
  workflow, which only GitHub can.
- The cost: macOS needs two machines, so "no machine" may come more often.
- **Until the build run CI is red,** on the 18 new tests that stop at a stub, and from your lock on also on
  `at_04_06_query_arguments`. In today's workflow that ends each job after the debug tests: the release
  tests, the wasm32 build, the gate's self-test and the native library are skipped, and the job `hashes` is
  red because the release files are missing (seen in run 51657693137). With `P06-ci.patch` the release job
  runs whatever the debug job does.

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
| G6.1 every pair against an oracle, with the degenerate cases | `p06_pairs::at_06_01_every_pair_against_the_oracle`, `at_06_01_the_oracles_know_the_exact_answers`, `at_06_01_a_capsule_with_no_cylinder_is_a_sphere`, `at_06_06_swapped_and_moved_together` |
| G6.2 multi-point manifolds, stable IDs | `p06_manifolds`: `at_06_02_the_points_cover_the_contact`, `at_06_02_leaning_faces_keep_their_corners`, `at_06_02_ids_come_back_after_a_small_move`, `at_06_02_an_id_that_comes_back_is_the_same_point`, `at_06_02_four_points_cannot_cover_every_polygon`; `p06_pairs::at_06_06_ids_name_the_same_places_in_both_orders`; scene S9 |
| G6.3 non-convergence is found and handled; no endless loops | `p06_limits::at_06_03_what_does_not_converge_says_so`, `at_06_03_bad_numbers_are_refused`; the own tests of step 3b for EPA and its fall back |
| G6.4 far away and large ratios, limits stated | `p06_pairs::at_06_04_far_from_the_origin`; the case `Ratio` of AT-06-01; section 5; scenes S10, S11 |
| G6.5 casts and closest points | `p06_casts::at_06_05_casts`, `at_06_05_closest_points`, `at_06_05_a_cast_of_no_length`, `at_06_06_a_cast_with_the_shapes_swapped`; scene S12 |
| Not a gate item: `overlap` with capsules and hulls (D-057, 4) | `p06_queries::at_04_03_overlaps_of_capsules_and_hulls_equal_brute_force`, `p04_queries::at_04_06_query_arguments` with `P06-queries.patch` |
| Not a gate item: the trees arranged anew (D-056) | `p06_rebuild::at_06_07_saved_around_a_rebuild`, `p04_pairs` (AT-04-01, AT-04-02), the own test of step 10 |
| E1 your outside gate | yours, after the gate review |
| E2 earlier tests, debug and release | `gate.py check --phase 6 --type build`, and CI |
| E3 every criterion mapped | this table, and NOTES.md of the build run |
| E4 new state saved and restored | none is added (4.10). The replay tests of Phases 3 to 5 pass unchanged. That an ID needs no memory: `p06_determinism`. That D-056 adds none: `p06_rebuild` |
| E5 hashes on every platform | `p06_determinism::at_03_09_same_hashes_run_against_run_on_the_pairs_of_phase_6`, with `P06-ci-hashes.patch`. **Missing: wasm32** (K18) |
| E6 no heap | `p06_alloc::e6_the_narrow_phase_allocates_nothing`; the step's own tests of Phases 3 to 5 |
| E7 benchmarks | B8 and the table of section 6; D-056 before and after |
| E8 limits written, README true | section 5; STATUS.md; README.md in step 13 |
| E9 gate review | Claude Fable 5.2 (D-055). It should set many seeds of its own and not one: five real faults showed with one seed of forty each (15.1) |
| E10 scenes | S8 to S12, yours |
| E11 approval | yours |

## 11. The tests

21 tests in 8 files. Above each stands which fake it catches. **Bold: new in the fix run.**

| File | Tests | Cases for each run | N-oracle in the test |
|---|---|---|---|
| `p06_pairs.rs` | 4 + **2** | 10 pair kinds x 12 cases x 30 pairs x 3 seeds = 10,800; far: 1, 100, 1,000, 4,000 m; **the IDs of all pairs in both orders; capsules with no cylinder** | bounding spheres; world coordinates in `f32`; **a normal not turned back; IDs by their place in the array; a cylinder of a hundredth of the radius** |
| `p06_manifolds.rs` | 4 + **1** | 1,000 pairs for each of 4 kinds (**(hull, box) too**), 3 ways to touch and 3 seeds; **1,000 leaning pairs for each of 4 kinds and 3 seeds** | one, two and three points; IDs by depth or by place; **only the deepest point; all but the highest corner** |
| `p06_limits.rs` | 1 + **1** | 1,002,000 pairs under a guard that watches the time; **28,416 calls with bad numbers** | the set must reach the limit; **the same calls with good numbers are answered** |
| `p06_casts.rs` | 2 + **2** | 10,200 casts and 10,200 closest points for each of 10 pair kinds, **half of them with the kinds in the other order**; **1,080 swapped casts and 720 casts of no length for each** | 20 fixed steps; bounding spheres; **hits said too late or too early; a normal not turned back; always a hit, always a miss** |
| **`p06_queries.rs`** | **1** | 5 scenes x 3 seeds x 10,000 volumes, half capsules and half hulls | the volume as a box, as a ball, and not turned |
| **`p06_rebuild.rs`** | **1** | saves at ticks 9, 10, 11, 19, 20 and 21, as rollback snapshot and as image, 4 scenes, up to tick 45 | trees arranged anew at the load; a tick that is missing |
| `p06_determinism.rs` | 1 | pairs of every kind, two runs, a file with 193 lines | shapes one `f32` further along change the hash of every function |
| `p06_alloc.rs` | 1 | every function, every pair kind | the counter sees an allocation made on purpose |

- **At the stubs 18 fail, each with "not implemented"; 3 pass:** two try the oracles only, and
  `at_06_07_saved_around_a_rebuild` passes on today's engine, as you asked.
- A seed from `PHYS_ACCEPT_SEED` comes on top of the three fixed ones. What other seeds did to right engines:
  section 15.1.
- The oracles are in `f64`, share no code with the engine, and use other methods: least depth over all face
  and edge directions without pruning, distance by features, first touch by golden section and bisection.

## 12. Dependencies

None. No crate is added, to the engine or to the tests.

## 13. Risks

1. **Time** (section 6): the largest. The budget is not shown to be reachable.
2. **EPA with its fall back is new for this project.** It is the reviewer's code in both trial engines that
   have it. Its limit, its own check and its counter are the build run's to get right (step 3b).
3. **IDs of exactly aligned equal boxes** (4.6). A stack of cubes is that case. It matters from Phase 8 on,
   and D-058, point 11, says what Phase 8 does about it.
4. **Contacts judged one by one can be right and a stack still shake.** Nothing in this phase can show that;
   the first stacks are in Phases 8 and 9.
5. **One machine may use a fused multiply-add.** Then hashes differ between systems. No test on one computer
   sees it (wrong engine 42). The comparison in CI does: 10 of 193 lines differ (RUN).
6. **The tests were passed by engines of two authors, both of them models of the same family.** See 0.2.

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
5. AT-06-05: "the cast stops at a small target gap". How small? The plan run read 2e-5 m. **Settled by D-058,
   point 3:** not a gap but the part of the motion that is left, 1e-5 of it.
6. AT-06-03 "1e6 random and adversarial pairs", AT-06-05 "1e4 random casts and closest-point queries per
   pair". For each seed or together? **Read:** together over the three seeds.
7. `MATH.md` 6.5: "the face of the other shape most against it". See 4.5.
8. `MATH.md` 6.6: "In this order: the deepest point; the point farthest from it; ...". See 4.7.
9. `MATH.md` 6.7: "the crossing of incident edge `i` with reference side plane `j`". See 4.6.
10. `docs/spec/ARCHITECTURE.md` 7 on `overlap`: "`Unsupported` until Phase 6", and on the others:
    "`shape_cast` and `closest_point` come later." No phase of the roadmap names them. D-057, 4.

All ten are settled: 1 to 6 by the patch of ACCEPTANCE.md, 7 to 10 in the documents themselves (D-058).

Beyond the words of the spec the tests also ask: that the normal of a cast parts the two shapes at the touch;
that an ID that comes back is the same point. In one place they ask for less than one may read into the text:
AT-06-06 compares the points of a swapped or moved pair one by one only where the oracle says that there is
one set of points to choose (4,249 pairs, RUN). Elsewhere it compares depth and normal, and each point is held
to the rules of AT-06-01. A cast that misses by less than the target gap is counted and not judged, as the
text says.

## 15. The proof: three right engines and 111 others

RUN on 2026-12-24 and 25 in `D:\dev\phase-06-evidence\fix-1\` (its README.md says what each file is). Every program was
built from the project's own test files, plus `p04_queries.rs` as `P06-queries.patch` leaves it. Raw results:
`result-x.txt`, `result-w.txt`, `out\`. All of 15.1 to 15.4 ran again on 2026-12-25, after the repairs that 15.1
names. The proof of the plan run, on the tests as they were then, is in `D:\dev\phase-06-evidence\plan\`.

### 15.1 The right ones pass

| Engine | How it finds the depth | All 21 tests, and `p04_queries` patched |
|---|---|---|
| the planner's | the separating axes for every pair | pass, debug and release |
| the reviewer's | GJK and EPA for every pair with a polytope, the axes as the counted fall back | pass, debug and release |
| the mix of D-058, point 6, made from the reviewer's | the axes for two boxes and for a capsule's segment, EPA with a hull | pass, debug and release |

`p06_rebuild` ran on these three, which arrange no tree anew, and on a clone with D-056 built in: pass.

**Other seeds found seven things that the fixed ones did not.** The gate review sets a seed that is in no file
(`PHYS_ACCEPT_SEED`), and a right engine has to pass with it. So the test files that draw their cases ran with
other seeds on each of the three engines (`seeds.py`), and again after each repair. Seeds 1 to 16 found the
first three below (`out\seeds-first.txt`), 17 to 22 the next two (`out\seeds-second.txt`), and 40 the last two
(`out\seeds-third.txt`).

| Seed | Failed | Whose fault | Repair |
|---|---|---|---|
| 629598 | the swapped casts, reviewer's engine and the mix | **the engine's.** Its distance search was 7 nm off between boxes that nearly touch, and a slow cast stopped 2.7e-5 of its motion early; 1e-5 is allowed. The first touch in exact fractions (`exact_boxes.py`) agrees with the test and with the planner's engine | the direction of the search, `MATH.md` 6.3 |
| 734327 | the swapped pairs, the same two | **the engine's.** The two points of capsules side by side were on the axis of the first one, 0.6 mm apart in the two orders | `MATH.md` 6.1 |
| 1572159 | `p06_queries`, all three | **the test's, and mine.** It asks that in every scene more than 500 of 5,000 volumes of a kind have a shape in them. In a scene of ten shapes, which has none left for part of the run, there were 481. **Any right engine would have failed** | while fewer than one volume in five has a shape in it, the next is put on one. The 500 and the 10,000 stay |
| 2200533 | `p06_rebuild`, all three | **the test's, and mine.** Its negative check leaves out the commands of one tick and asks for another result. The three commands of that tick happened to change nothing | the first command of a tick now always moves a body. The check asks for the same as before |
| 2305262 | the pairs 1,000 m away, reviewer's engine and the mix | **the engine's.** Two capsules at 40 degrees counted as side by side; one of their two points was 5 mm outside | a limit on the lean, `MATH.md` 6.1 |
| 4190384 | the leaning faces, all three | **the text's, and mine** (`MATH.md` 6.6, rule 2, from the plan run). An "edge" of 5 thousandths of a millimetre was kept as one that lies, and a corner 26 mm away was given up | shorter than 0.1 mm is no edge |
| 4190384 | the cover, the planner's engine | **the text's, and mine**, the same rule. With the deepest point in the middle of three on a line, "the deepest and the farthest" gave up the other end of the edge that lay | the two that are farthest from each other |

What was wrong in an engine or in the text is now in the lists below: 144 to 147 in 15.4, 43 in 15.3. Of the
tests only the two places named here were touched: no rule, tolerance or number that a test asks for.

**After the last repair: no failure with 70 other seeds** (RUN). Exactly what ran:
- seeds 1 to 40, all three engines, `p06_manifolds` and `p06_pairs`, the two files that the last repair touches
  (`out\seeds-a.txt`). The other four files that draw their cases had passed with these seeds just before it
  (`out\seeds-third.txt`) and did not run with them again;
- seeds 41 to 70, the planner's engine and the mix, all six files (`out\seeds-b.txt`). NOT RUN with the reviewer's.

Seven finds in 40 seeds say that three fixed seeds and one of the reviewer's are few.

### 15.2 The seven that passed the test review

In the reviewer's engine. Alone, each fails, and what the test says names the fault:

| N | The fault | Failed in | The test says |
|---|---|---|---|
| 102 | IDs are array places when the first shape is the later kind | pairs 2, manifolds 1 | (Hull, Box): "IDs come back on other points" |
| 108 | a cast of zero length is a hit | casts 1 | "they are apart, and nothing moves", and the answer is a hit |
| 109 | a NaN in the input: panic | limits 1 | the panic itself |
| 110 | an infinity in the input: "far apart", no flag | limits 1 | "the first shape has a place with inf: distance says Ok" |
| 123 | a capsule with half height 0 never touches | pairs 1 | the capsule and "the sphere" give different answers |
| 132 | the casts of 102's order hit a tenth early, normal the wrong way round | pairs 1, casts 3 | "the oracle says At(0.0856), the answer is Some(0.0771)" |
| 135 | faces that lean by 1 to 5 degrees give one point, the same in both orders | manifolds 1 | "a corner with a gap of 0.0081 is 0.196 outside the points" |

**All seven built in together, with no switch in the program: 8 tests fail in the same four files** (pairs 2,
manifolds 2, limits 1, casts 3). Six of the seven show in what the tests say. 110 does not: the test of bad
numbers ends at the panic of 109, before it asks for infinity. Without 109 it does show (15.4, last line).

### 15.3 The plan run's 42, again, and one new one

In the planner's engine. **40 of the 42 fail.** The last column counts the tests that failed in each file. New here:
43, which this engine really had (15.1).

| N | The fault | Failed in |
|---|---|---|
| 1 | bounding spheres as shapes | pairs 4, manifolds 4, limits 1, casts 4, determinism 1, alloc 1, queries 1, p04_queries 1 |
| 2 | a hull replaced by its bounding box | pairs 3, manifolds 2, limits 1, casts 4, determinism 1, queries 1 |
| 3 | a capsule replaced by its bounding box | pairs 4, limits 1, casts 4, determinism 1, queries 1 |
| 4 | world coordinates in `f32` | pairs 1, limits 1, casts 3, queries 1 |
| 5 | a face of a hull is only its first triangle | pairs 3, manifolds 3 |
| 6 | the faces of the second shape forgotten | pairs 4, manifolds 2, limits 1, casts 3, determinism 1 |
| 7 | no edge-edge axis at all | pairs 3, manifolds 2, limits 1, casts 3, determinism 1 |
| 8 | one edge of the first shape forgotten | pairs 3, manifolds 1, limits 1, casts 3, determinism 1 |
| 9 | `PARALLEL_EPS` 1e-6, as before D-057 | pairs 3, casts 1 |
| 10 | `GJK_REL_EPS` 1e-6, as before D-058 | casts 2. It passed before. Its hits are up to 2e-5 of the motion late, and "never late" is a rule now |
| 11 | a loose distance search (1e-2) | pairs 3, manifolds 1, limits 1, casts 4, determinism 1, queries 1 |
| 12 | a distance search without a limit | limits 1 |
| 13 | a search that did not converge says "separated", with no flag and no count | limits 1 |
| 14 | a flag without a count | limits 1 |
| 15 | "no contact" at the iteration limit, no flag | limits 1 |
| 16 | the incident face of the old `MATH.md` 6.5 | pairs 3, manifolds 1 |
| 17 | no face for a normal that leans by less than a degree | pairs 1, manifolds 3 |
| 18 | one point where four are needed | pairs 1, manifolds 4, alloc 1 |
| 19 | three points at most | pairs 3, manifolds 2, alloc 1 |
| 20 | the first four points, not the best | pairs 3, manifolds 2 |
| 21 | the reduction order of the old `MATH.md` 6.6 | manifolds 2 |
| 22 | the point on B given in the frame of A | pairs 4, manifolds 2 |
| 23 | a negative gap while the shapes are apart | pairs 3, manifolds 2 |
| 24 | IDs from the order of the array | pairs 1, manifolds 1 |
| 25 | a flipped normal | pairs 3, manifolds 2, limits 1 |
| 26 | IDs that name the reference face, as the old `MATH.md` 6.7 | manifolds 1 |
| **27** | a cast that did not converge says "miss", with no flag and no count | **passes**, see 15.6 |
| 28 | a cast that stops at the 5 mm of `TOI_TARGET_GAP` | casts 3 |
| 29 | a normal not turned back for one swapped pair of kinds | pairs 2, limits 1 |
| 30 | the depth towards the other shape's middle | pairs 3, limits 1, determinism 1 |
| 31 | a slop of 1 mm in the depth | pairs 3, limits 1, determinism 1 |
| 32 | the points not swapped back in a swapped pair | pairs 3, manifolds 2 |
| 33 | the pair margin ignored | pairs 3, manifolds 3, limits 2 |
| 34 | points beyond the pair margin | pairs 3, manifolds 1, limits 1 |
| 35 | nothing where one core is inside the other | pairs 3, limits 1 |
| 36 | a cast with 20 fixed steps | casts 3, determinism 1 |
| 37 | "no contact" at the iteration limit, with the flag | limits 1 |
| 38 | the motion of a cast in the frame of the shape | casts 2 |
| 39 | the incident face not clipped at the sides | pairs 3, manifolds 4 |
| 40 | a buffer on the heap in every contact | alloc 1 |
| 41 | a search that starts where the last one ended | pairs 1, determinism 1 |
| **42** | a fused multiply-add, on this machine only | **passes here**, see 15.6 |
| **43** | of an edge that lies: the deepest point and the farthest level one, at any length | **passes** with the fixed seeds; manifolds 2 with the seed 4190384 |

### 15.4 The review's list, again, and ten new ones

In the reviewer's engine. 124 was withdrawn by the review. New here: 136, 137, 138, 141, 142, 143, and 144 to 147,
which this engine really had (15.1).

| N | The fault | Failed in |
|---|---|---|
| 101 | the kinds in the other order are answered as (B, A) | pairs 3, manifolds 2, limits 1, casts 1 |
| 103 | IDs are array places when the first shape is the earlier kind | pairs 2, manifolds 1 |
| 104 | a resting box gets four points or two by the last bit of the pose | pairs 1, manifolds 1 |
| 105 | the normal is off by 2 degrees near 45 degrees | pairs 3, manifolds 2, limits 1 |
| 106 | only the first 32 corners of a hull are read | pairs 3, manifolds 2, limits 1, casts 4 |
| 107 | a cast that starts overlapping is a miss | pairs 1, casts 3 |
| 111 | a lying capsule gets one point when the polytope is A | pairs 2 |
| 112 | a gap above zero is given as 0 | pairs 3, manifolds 2 |
| 113 | the point on B is the point on A | pairs 4, manifolds 2 |
| 114 | every ID is 0 | pairs 1, manifolds 2 |
| 116 | the counter goes up in every call | limits 2, casts 1 |
| 117 | the distance search gives up after 6 rounds, and says so | pairs 3, manifolds 3, casts 4, determinism 1, queries 1 |
| 118 | the normal of a cast is its motion | casts 3 |
| 119 | a cast that passes within 1 mm is a hit | casts 3 |
| 120 | a face with more than four corners: only the first four | manifolds 2 |
| 121 | every thousandth call is one `f32` step off | pairs 3 or 4 (by the order of the threads), determinism 1 |
| 122 | the margin that the caller gives is not read | pairs 3 |
| 125 | every answer is flagged and counted | limits 2, casts 1, queries 1, p04_queries 1 |
| 127 | two shapes smaller than 1e-20 m are "far apart" | limits 1 |
| 130 | an ID does not say whose corner it is | pairs 1, manifolds 1 |
| 131 | a cast whose moving shape is the later kind never hits | pairs 1, casts 3, determinism 1 |
| 133, 134 | faces that lean by 0.1 or 1 to 5 degrees give one point | pairs 1, manifolds 1 each; the review called it luck, now the leaning group sees it |
| **136** | a cast takes a gap below 1e-6 m for a hit without the look ahead | **passes**, see 15.6 |
| 137 | a cast that gives up says "miss", with no flag and no count (27, in this engine) | limits 1 |
| 138 | a hit is reported late by `CAST_LEFT` | limits 1, casts 2 |
| 141 | bad numbers are refused and not counted | limits 1 |
| 142 | a cast with no look ahead at all | casts 2 |
| **143** | EPA falls back to the axes and does not count it | **passes**, see 15.6 |
| **144** | the distance search takes its direction from the sum of far corners | **passes** with the fixed seeds; casts 1 with the seed 629598 |
| **145** | the two points of capsules side by side are both on the axis of the first | **passes** with the fixed seeds; pairs 1 with the seed 734327 |
| **146** | two capsules count as side by side at any angle if they share a stretch | **passes** with the fixed seeds; pairs 1 with the seed 2305262 |
| **147** | an edge that lies may be as short as rounding | **passes** with the fixed seeds; manifolds 1 with the seed 4190384 |
| 51 | the reduction order of the old `MATH.md` 6.6 | manifolds 3 |
| 52 | the incident face of the old `MATH.md` 6.5 | manifolds 1 |
| 53 | the IDs of the old `MATH.md` 6.7 | pairs 1, manifolds 2 |
| 55 | a cast that stops at 5 mm | casts 3 |
| 57 | only the very deepest point may stay | manifolds 1 |
| 58 | no rule for a normal that leans by less than 1 degree | manifolds 2 |
| 59 | a lying edge may give one end | manifolds 1 |
| 60, 63, 64 | three other rules for the face of the other shape | manifolds 1, 2, 2 |
| 62 | variant: faces "lie on each other" below 0.1 degree, not 1 | manifolds 1: 63% cover. It passed before |
| 65 | variant: a cast with a stricter stop and no look ahead | casts 2: it gives up in ordinary casts. It passed before |
| **61, 66, 67** | variants: 5 degrees, 5 degrees and 0.1 degree for the angles of 1 degree | **pass**, see 15.6 |

Two and more at once: 104 + 105, 106 + 114, 107 + 108, 109 + 110, 65 + 102 + 108 + 110. **All fail.** A test stops at
the first fault it meets, so of 109 + 110 only 109 is named; in the last one 110 is what fails `p06_limits`.

### 15.5 Wrong rebuilds and wrong overlaps

`p06_rebuild` against the clone with D-056:

| N | The fault | |
|---|---|---|
| 1, 2 | a counter of its own; the same, cleared by a restore | fails: "something else than the tick number changes them" |
| 3 | refused steps count too | fails, the same |
| 4 | a counter that a snapshot holds and an image does not | fails: "arranged in other ticks" |
| 5 | the rebuild makes every box anew | fails: "a box changed" |
| **6** | the builder breaks ties by node number | **passes**, see 15.6 |
| 7 | equal distances of a query stay in the order of the tree | fails: `["queries"]` differ |
| 8 | a measure of how good the trees are starts it | fails, as 1 |

`p06_queries` against five wrong overlaps: the box around the volume; a capsule as a ball; the rotation
forgotten; hull against capsule left out; the set in the order of the tree. All five fail.

### 15.6 What passes, and why

| N | Why it passes | What catches it |
|---|---|---|
| 27 | the planner's cast never reaches its limit in the 1,002,000 pairs of AT-06-03 (`cast_flags` and `tangent_flags` are 0), so the wrong line never runs | the same fault where it does run, 137, fails. The reviewer's cast reaches its limit 99,842 times |
| 42 | on one machine both runs are fused alike | the comparison of the hash files in CI: 10 of 193 lines differed (RUN in the plan run; NOT RUN in CI) |
| 136 | a gap of a thousandth of a millimetre is far below what AT-06-05 judges | nothing, and it is harmless. Without that limit it is 142, and fails |
| **143** | the answer after a fall back is as good, so nobody outside can know that there was one | **no acceptance test.** Step 3b's own unit tests, which make a pair for each way to fall back and read the count. The gate review has to look at them |
| **43, 144, 145, 146, 147** | the pair that shows them is rare: one seed of the first 40 each. Two are small: a slow cast 2.7e-5 of its motion early (144), two points 0.6 mm to the side (145). 146 is a point 5 mm outside a shape, 43 and 147 leave a part of the contact without a point | other seeds, and `MATH.md` 6.1, 6.3 and 6.6, which now say how it is done right. **The gate review should set many seeds and not one** (15.1) |
| rebuild 6 | no answer is different, only the arrangement, and nothing may look at that | step 10's own unit test |
| 61, 66, 67 | not faults: they are the 1 degree that is [PROPOSED] until Phase 8. With 5 degrees and with 0.1 every corner that AT-06-02 asks for is still there | Phase 8 settles the angle |

Not tried: a fault that shows only in some release build of another compiler; the machine code of other systems.

## 16. What this run did not do

- No implementation. The throwaways are not a proposal for the code, and the build run must not copy them:
  they were written to pass the tests, not to be read.
- The CI workflow, the scenes and `World::debug_contacts` were not tried.
- Scene B1 does not exist, so the budget rests on a block of bodies that I chose.
- The closed form with 15 axes for two boxes was not written. The engine with the mix of D-058 works the same
  axes out from all edges.
- The text of the source for EPA was not opened (section 17).

## 17. Sources

| Source | Used for | Label |
|---|---|---|
| [Gregorius 2013] D. Gregorius, talk on the separating axis test between convex polyhedra, GDC 2013, slides (`media.steampowered.com/apps/valve/2013/DGregorius_GDC2013.zip`) | the Gauss-map test (4.4) | VERIFIED: opened in this run. "All rights reserved": nothing copied |
| [Gregorius 2015] D. Gregorius, talk on robust contact creation for physics simulations, GDC 2015 (`media.steampowered.com/apps/valve/2015/DirkGregorius_Contacts.pdf`) | clipping, merged faces, preference for faces, reduction by area | VERIFIED: opened in this run. For the Gauss-map test it says "Please refer to my GDC 2013 presentation for details!" |
| E. Catto, "Computing Distance", GDC 2010 | GJK | VERIFIED in Phase 0, not opened again |
| G. van den Bergen, "Proximity Queries and Penetration Depth Computation on 3D Game Objects", GDC 2001 | EPA (4.4) | **UNVERIFIED**: the text could not be opened in the fix run, and not in the build run either (2026-12-27: the site sent an empty page) |
| Jolt Physics, documentation of the class `EPAPenetrationDepth` (`jrouwe.github.io/JoltPhysics/class_e_p_a_penetration_depth.html`) | EPA, in place of the text above (added by the build run, step 3b) | VERIFIED: opened on 2026-12-27. It names the text of 2001 as its origin, and one step in which it departs from it (MATH.md 6.8). Nothing copied |
| The sources of parry3d 0.31.1, rapier3d 0.36.1 and Box3D v0.1.0 | what these engines keep between ticks (section 6) | VERIFIED: read in the fix run. Nothing copied |
| `docs/spec/MATH.md` 6, 10.1, 10.3, 14; its check script Q | everything else | in the repository |
