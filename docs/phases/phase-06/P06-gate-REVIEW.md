# Phase 6 gate review

**State of this file: IN PROGRESS.** It is saved and pushed often because the PC can crash. A part
that says NOT YET is not done; the verdict comes last.

- Reviewer: a session that did not build Phase 6. The build is by another session.
- Date: 2026-12-28. Reviewed commit: `3dd3062` (the lock commit) with `af00ea1` on top (D-061,
  documents only).
- Lock code at the start: `74591cdeb2cd`, 112 files, 107 tests. It is what the order says.
- No engine code, no test and no locked file was changed. Faults and debug prints were made in a
  `git clone` outside the project (`D:\dev\phase-06-evidence\gate-review\clone`), which is restored
  after each.
- Every number below was measured in this run unless it says otherwise. Outputs are kept in
  `D:\dev\phase-06-evidence\gate-review\` (outside the repository; the file names are given).

## 0. Before the review

| What | Command | Result |
| --- | --- | --- |
| Lock code | `python tools/gate/gate.py check --phase 1 --type docs` | `VERDICT: GREEN`, `Lock code: 74591cdeb2cd` |
| Files and tests in the lock record | counted with the search tool | 112 files, 107 tests |
| Work tree | `git status` | clean, HEAD `3dd3062` |
| D-061 | `docs/DECISIONS.md`, rows K26 and K27 of `docs/STATUS.md` | written, commit `af00ea1`, pushed |

## 1. The oracle of this review (item 2 of the order)

It is in `D:\dev\phase-06-evidence\gate-review\oracle` (a crate of its own, outside the project;
it calls the four public functions of `phys_collision` and nothing else of the engine). It shares
no code and no method with `acceptance/tests/support/` or with `narrow/oracle.rs`:

- A shape is a core of corners (1 for a sphere, 2 for a capsule, 8 for a box, the corners of the
  asset for a hull) and a radius. The faces of a hull are found by trying every three corners.
- Distance of two cores that are apart: the least over every corner against every triangle and
  every edge against every edge, in `f64`. Depth of two cores that overlap: the least overlap over
  every face normal and every cross product of two edges.
- The oracle proves itself (`gate_oracle selftest`): 20 answers known by hand; 420 hulls are
  closed surfaces (Euler); for 36,268 pairs that are apart the two closest points and the best
  two planes agree to 3.2e-8 of the size (so the distance is neither more nor less); for 1,236
  pairs that overlap none of 3,000 directions each is less deep than the least.
- Contacts are judged by what must hold, not by a second clipping: every point on both surfaces,
  its two places opposite along the normal, the deepest point as deep as the pair, no two points
  with one ID, nothing beyond the margin, and for flush faces the rule of AT-06-02 (90% of the
  shared area, or of the most that four of its corners can cover) with the shared polygon cut in
  `f64` and every four corners tried.
- A cast is judged by the gap along the motion, which is a convex function of the time: thirds
  find its least value, halves find the first touch.

Pairs are made hard on purpose: needles and plates (aspect 100 to 1,000), nearly parallel faces
and edges (turned by 1e-9 to 1e-2 rad, or by nothing), equal shapes on each other and at one
place, sizes from 1 mm to 100 m against each other (hulls from 0.2 mm), corner on corner, gaps of
exactly 0, of +-1e-10 to 1e-6 m, at the margin +-1e-7 to 1e-3 m, and a quarter of them up to
4,000 m from the origin. One pair in eight is plain.

### 1.1 Distance, depth, direction and contact points: 2,000,000 pairs

`gate_oracle static 0x6a7e0006 62500 10` and `gate_oracle static 0xd1ce5eed 62500 10`: 62,500
pairs for each of the 16 ordered pairs of kinds, twice (`static-1.txt`, `static-2.txt`). Of each
million: 125,008 plain, 125,008 needles, 125,008 plates, 125,008 nearly parallel, 124,992 equal
shapes on each other, 218,736 of 1 mm against 100 m, 124,992 corner on corner, 31,248 at one
place; about 168,000 apart, 532,000 within the margin and 300,000 overlapping.

| What is checked | Run 1 | Run 2 |
| --- | --- | --- |
| Distance or depth off by more than AT-06-01 allows (1e-4 relative + 2e-5 m + 4 `f32` steps far out), sizes of the acceptance tests | 0 | 0 |
| The same, every other size | 0 | 0 |
| Largest error, as a share of what is allowed: acceptance sizes; other sizes | 0.0012; 0.012 | 0.0006; 0.754 |
| `Separated` / `Overlapping` against the truth | 0 | 0 |
| Closest points not on the shapes, or not the distance apart | 0 | 0 |
| No penetration where they overlap; a penetration where they are apart | 0; 0 | 0; 0 |
| Direction of the penetration is not a least one | 0 | 0 |
| Contact: points beyond the margin, or none inside it | 0 | 0 |
| Contact: a point off a surface, or its two places not opposite | 0 | 0 |
| Contact: a point deeper than the shapes are along the normal | 0 | 0 |
| Contact: two points with one ID | 0 | 0 |
| Flush faces judged by the rule of AT-06-02; least share of what it asks (must be 0.9) | 11,753; 1.0002 | 11,731; 1.0004 |
| No point as deep as the pair (by more than the engine's rule of 5% + 0.1 mm, + 0.1 mm) | 0; short by at most 9.99e-5 m | 0; 9.69e-5 m |
| Refused, or a search at its limit, or `IterationLimit` | 0 | 0 |
| EPA fell back to the axes (counted in `fallback`, K30) | 18 | 22 |
| **Contact normal of two shapes that are apart: more than 0.5 degrees from the one direction** | 0 | **2** |
| **Apart, and along the contact normal the shapes overlap by more than 0.1% of the smaller one** | **84** | **103** |
| The same share, at most, in the sizes of the acceptance tests | 7.25e-5 | 8.2e-5 |

The 189 pairs of the last three rows are finding F1. Every one of them has sizes more than
10,000 to 1 and a gap under 1e-6 m. In the sizes that the acceptance tests draw from
(about 750,000 pairs in each run) there is none.

### 1.2 Casts: 560,000

`gate_oracle casts 0xca570006 20000 10` and `gate_oracle casts 0x7e57ca57 15000 10`
(`casts-1.txt`, `casts-2.txt`): 70,000 of each of eight sorts: plain; a 0.2 mm shape thrown
100 m; needles and plates; face on face; a graze; a motion that ends just before the touch;
overlapping at the start; 1 mm against 100 m. Most are aimed so that the farthest points of the
two meet (often corner on corner). 400,320 hits, 125,767 misses, 33,708 too near a touch to judge.

| What is checked | Both runs |
| --- | --- |
| EARLY: a hit more than 1e-5 of the motion before the first touch | 0 (at most 6.2e-6 of the motion, 5.96e-6 m) |
| A hit, and they never touch; a miss, and they go deeper than 2e-5 m | 0; 0 |
| Overlapping at the start: not a hit at 0, or the normal is no way out | 0 |
| Refused | 0 |
| A round shape in the pair: normal more than 0.5 degrees from the one direction | 0 of 278,919 (at most 0.087 degrees) |
| `IterationLimit` | 205, **all in "0.2 mm thrown 100 m"** (0.29% of that sort); each counted in `LimitHits::cast`; none after the first touch |
| **LATE: a hit after the first touch** | **3** (8.2e-8 m, 1.55e-6 m and 2.54e-5 m deep at the time that was said) |
| **At the first touch the shapes overlap along the normal by more than 0.1% of the smaller one** | **149**: 102 in "0.2 mm thrown 100 m", 44 in "1 mm against 100 m", 3 in "needles and plates"; **0 of 210,000 plain, face-on-face and grazing casts** |

The last two rows are finding F1 again. The three late casts:
`gate_oracle onecast 0xca570006 15 4327`, `gate_oracle onecast 0xca570006 5 15154`,
`gate_oracle onecast 0x7e57ca57 13 10815` (a 1 mm hull against a box of 16 x 42 x 47 m: 2.54e-5 m
deep, where AT-06-05 says "never late").

## 2. Gate check (item 12, first part)

`python tools/gate/gate.py check --phase 6 --type build`, alone, Unity closed, on the clean lock
commit:

```
  running format: cargo fmt --all --check
  running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
  running workspace-tests: cargo test --workspace --exclude phys_acceptance --locked --no-fail-fast
  running acceptance-debug: cargo test -p phys_acceptance --locked --no-fail-fast
  running acceptance-release: cargo test -p phys_acceptance --release --locked --no-fail-fast
  running unity-tests: python -P integrations/unity/run_tests.py
  running core-metadata: cargo metadata --format-version 1 --no-deps

VERDICT: GREEN
  [warn] 47 code markers to read (see the marker list)
Lock code: 74591cdeb2cd
```

**CI on the lock commit `3dd3062`** (run 52377940427): all eight jobs succeeded: `checks` on
macos-latest, ubuntu-latest and windows-latest, each in debug and in release (the three debug
jobs also build for wasm32 and upload the hash files), "every system got a machine", and "state
hashes equal on every platform that ran". Its comparison says
`OK, p06-hashes: 6 files, 193 lines each, identical line by line` (linux-x86_64, macos-aarch64,
windows-x86_64, each debug and release; also p03: 661 lines, p04: 391, p05: 169), and
`NOT RUN wasm32, debug and release: built by the checks job, never run (no test runner in CI)`.
The macOS debug job did not get a machine at first and was started again by the workflow's own
rerun (run 52382107246); it then passed.

Self-test of the gate, the wasm32 build here, the last gate check: NOT YET.

## 3. Findings so far (to be ranked at the end)

**F1. The search for the closest points can stop without its proof and still say "apart".**
`narrow/closest.rs`, `search`: when the next simplex is not nearer than the last one
(`dot(next.nearest, next.nearest) >= square`), the loop ends with `Ended::Apart`. `Apart` means
proven everywhere else (`look` in `cast.rs` trusts its distance and its direction; `solid_contact`
takes its direction as the contact normal; `distance` says `Separated`). But this exit is taken
without `square - ahead <= GJK_REL_EPS * square`. Measured with a debug print in the clone: on
the two pairs below the search left by this exit with `(square - ahead) / square` of 285 and of
2.2e9, where the proof needs 1e-12. Nothing is counted in `LimitHits`, and `MATH.md` 6.3 does not
name this exit ("stops when the support point makes no progress, when the simplex contains the
origin, or after `GJK_MAX_ITER`"), while 6.9 promises that what does not converge is flagged and
counted.

- A cast inside the sizes of the acceptance tests, two needle hulls (half lengths 0.34 m and
  3.3 m, aspect over 100, so outside the "aspect up to 50" of `MATH.md` 6.10):
  `gate_oracle onecast 0xca570006 15 5482`. The time is right (4e-10 of the motion early). The
  normal is 57 degrees from the direction in which the shapes meet, and along it the shapes
  overlap by 3.5 cm at the touch. Round 3 had the right direction at a gap of 6.6e-9 m; round 4
  looked at a gap of 1.6e-11 m, the search stalled there, and its direction replaced the good one.
  This is the hole in D-060: "go on to the touch" takes the direction of the last round, and the
  last round is the one where the search is most likely to stall.
- A contact, 0.6 mm hull at a 12.9 m hull, 3.3e-7 m apart:
  `gate_oracle one 0xd1ce5eed 15 3429`. `distance` says 5.18e-7 m (true: 3.28e-7 m),
  `Separated`, 7 rounds; the contact normal is 30 degrees off and the shapes overlap by
  0.147 mm along it, a quarter of the small shape.
- How often: 189 contacts of 2,000,000 hard pairs and 149 + 3 casts of 560,000 hard casts
  (sections 1.1 and 1.2). None in the sizes, aspects and ratios that `MATH.md` 6.10 states
  (aspect up to 50, ratio up to 1e3); none in 210,000 plain, face-on-face and grazing casts.
- What a game would see: a tiny piece of debris (under 1 mm) on a very large hull or box gets a
  contact normal that is degrees off for a tick; a sweep of a very thin or very small shape
  reports the right time with a wrong normal, so the body would be pushed or slid the wrong way
  after a time of impact. Rare, but silent.
- A one-line repair was tried in the clone and is **not** enough: ending this exit as
  `Ended::AtTheLimit`. Casts: late 2 -> 0, the worst overlap along the normal 0.98 -> 2.4e-3 of
  the smaller shape. But `IterationLimit` in casts went from 102 to 191 of 320,000 (24 of them in
  plain casts), the contact normals did not change (103 of 1,000,000 as before, because
  `cores_within` hands the same points on), and 8,060 searches were counted at the limit with
  2,044 `IterationLimit` answers of `distance`, where there were none.
- The smallest repair that is right: a third ending for "stalled" (the distance is an upper bound,
  the direction is not proven). `look` then keeps the direction of the last proven round and
  takes its gap from the two planes (as it already does for a search at its limit), and
  `solid_contact` takes the direction from the separating axes (`polytopes(..).least()`) for such
  a pair. Unit tests: the two pairs above, and the property "along the normal the shapes do not
  overlap by more than 1e-3 of the smaller shape" over sizes of 1 mm to 100 m.

## 4. What Phase 8 will need (item 5)

`gate_oracle stability` (`stability.txt`): a box (1.0 x 0.6 x 0.8 m), a hull (a prism of eight
sides, 0.9 m wide) and a capsule (lying) on a floor box of 10 m, 1 mm deep in it, 2,000 small
steps of each motion; then the box and the hull on a shape equal to themselves. `contact` with the
margin 0.02 m at each step, compared with the step before. No solver.

On a floor (33 runs):

| Motion | Box | Hull | Capsule |
| --- | --- | --- | --- |
| At rest; with noise of 1e-6 and of 1e-4 (m and rad) in the pose; at depth 0 | 4 points, **0** changes | 4 points, **0** changes | 2 points, **0** changes |
| Slides 0.5 mm a step | 0 | 0 | 0 |
| Slides over the edge of the floor | IDs change in 3 steps of 1,999 (4 -> 3 points once) | 7 steps | 2 steps |
| Spins 0.05 degrees a step | 0 | 0 | 0 |
| Rocks +-0.5 degrees | 0 | 40 steps: one point of four moves to another corner each time the lean changes side | 0 |
| Rocks +-0.02 degrees | 0 | 0 | 0 |
| Tilts from 0 to 45 degrees over an edge | 1 step (4 -> 2 points when the far edge leaves the margin) | 4 steps | 1 step |
| Tilts over a corner | 3 steps (4 -> 2 -> 1) | 9 steps | 1 step |

In all 33 runs: **the normal never turned by more than 0.14 degrees between two steps and never
flipped; no point with the same ID jumped (beyond what the body moved); the depth of the deepest
point never jumped (at most 4.3e-5 m); no step had no point.**

On an equal shape (K29), 2,000 steps each:

| Pose of the upper one | Box: steps in which IDs change | Hull: steps in which IDs change; a point at a new place |
| --- | --- | --- |
| Exactly on it, no noise | 0 | 0; 0 |
| Exactly on it, noise 1e-6 | **1,766 of 1,999** (the places stay within 4.5e-6 m) | **1,746**; **929** |
| Exactly on it, noise 1e-4 | **1,697** (places within 0.33 mm) | **1,864**; **1,030** |
| Turned by 45 degrees about the vertical, noise 1e-6 | 0 | **1,745**; **931** (an octagon turned by 45 degrees is on itself again) |
| Turned by 0.01, 0.5 or 10 degrees, noise 1e-6 or 1e-4 | 0 | 0; 0 |
| Shifted by 5 cm and 3 cm, noise 1e-4 | 0 | 0; 0 |
| Shifted by 1 mm, noise 1e-4 | 0 | **1,068**; **969** |
| Slides across it, 0.2 mm a step | 2 | 6; 3 |
| Spins on it, 0.05 degrees a step | 3 | 7; 5 |

**Said plainly, what could make a stack shake:**

1. **Equal shapes set exactly on each other, which is how games build stacks and pillars.** The
   name of a point says whose corner it is. When a corner of the upper face and a corner of the
   lower face are at one place, a micrometre of solver noise decides which of the two is "inside"
   and so which name the point gets; it also decides which of two equally deep faces is the
   reference. In nine ticks of ten the names change though nothing moved. A solver that starts
   each tick from the impulses of the same names would start from zero in nine ticks of ten:
   the stack sinks and trembles. For boxes the places do not move (under 5 micrometres), so
   **Phase 8 must match old and new points by name first and by place second** (the nearest old
   point within about a millimetre in the frame of the body); measured here, that finds every
   point of the box again.
2. **A face with more than four corners on an equal face** (the hull above). Which four of the
   eight corners stay is decided by the same noise, and in about half of the ticks a point is at
   another corner, 0.3 m away. Matching by place does not help there. Phase 8 needs a rule for
   it (prefer the four of the last tick while they are still corners of the shared face, which
   needs the last contact as an input and a decision, since Phase 6 keeps nothing between ticks),
   or it must show with a stack of prisms that the lost impulses do not matter.
3. Not a risk, measured: on a larger floor nothing changes at rest, with noise, while sliding,
   spinning or rocking by 0.02 degrees. Normals do not flip. Depths do not jump.
4. Small: at the edge of a floor and when a tilt lifts a side out of the margin, the count goes
   4 -> 3 -> 2 once each; the remaining points keep their names.
5. From F1: a body under 1 mm on a body over 10 m can get a normal that is degrees off for a tick.

K29 in `STATUS.md` says that equal boxes "can change the names of their points". That is true and
too mild: it is nearly every tick.

## 5. Determinism and state (item 6)

- **Debug against release, run against run** (`gate_oracle bits 0xb1750001 20000`, built with
  `cargo build` and with `cargo build --release`): all four functions on 320,000 hard pairs and
  casts, every bit of every answer into one FNV-1a hash. Release twice and debug once give
  `3ecb0f9e7def152d`. (`bits-release-1.txt`, `bits-release-2.txt`, `bits-debug.txt`.)
- Across systems: the CI of the lock commit compares the Phase 6 hash files of three systems in
  debug and release: identical (section 2). wasm32 is built, not run.
- Save and restore around a rebuild: AT-06-07 (`p06_rebuild`) passed with every one of the new
  seeds (section 6). What it does not compare is said in "What was not checked".

Tree order and faults against it: NOT YET (item 4).

## 6. Seeds (item 3)

NOT YET written (64 new seeds, release, the six files; running).

## 7. Limits (item 7)

- **Any `f32`** (`gate_oracle fuzz 0xf0220001 4000000` and `fuzz 0xddb175 6000000`,
  `fuzz.txt`): 10,000,000 inputs, all four functions on each (40,000,000 calls). A quarter are
  shapes, poses, motions and margins of wholly random bits; a quarter have one number in six
  replaced by NaN, infinities, the largest, the smallest and denormal numbers; a quarter have one
  number in twenty of random bits; a quarter have frames whose public `f64` numbers were set by
  hand. **No panic. No call took memory from the heap** (a counting allocator around every call).
  No distance search went past 32 rounds and no cast past 20. 24,324,618 refusals were counted in
  `bad_input`, 5,282 searches at the limit in `distance`, 6,005 casts in `cast`, 64,507 fall backs.
- With every pose given as `f32` through `Frame::new` (7,500,000 inputs): **no answer that is
  not a number**, no distance below zero, no normal that is not of length 1, no fraction outside
  0 to 1, never more than four points.
- **F2 (minor). A frame whose numbers are set by hand is not checked as a rotation.** `Frame`
  has public `origin` and `rows` in `f64`. `has_numbers` asks only that they are finite. With
  `rows` such as 1e300 or 3e154 (and the two origins near each other) 84,353 answers of 2,500,000
  such inputs were `Separated` with the distance `inf`, a contact with `count: 1` and a normal of
  `inf`, or a cast with `IterationLimit` and `NaN` for the fraction, where `MATH.md` 6.11 says
  "never a contact". The world builds every frame with `Frame::new` and cannot reach this.
  Smallest repair: make the two fields private (the tests of the crate use `frame.origin = ..`,
  so they need a setter), or refuse rows whose squares do not sum to 1.
- Bounded by reading: the distance search counts its rounds to `GJK_MAX_ITER` 32; the expanding
  polytope to `EPA_MAX_ITER` 96 and to the room of its fixed arrays; the cast to `TOI_MAX_ITER`
  20, and each of its rounds makes at most two searches; clipping and reduction loop over fixed
  arrays.
- Every limit counted? The limit of the distance search, the cast and the fall back are. **The
  stall of F1 is an ending that is neither proven nor counted.** `World::debug_contacts` and
  `World::overlap` make a `LimitHits` of their own and drop it: a contact still carries its
  `limit_hit`, and an overlap whose search stopped at the limit puts the shape into the set
  (nothing is left out), but the host cannot learn how often. Phase 8, which brings contacts into
  the step, has to put these counters into the step report (BRIEF 8.1).

## 8. Pictures (item 10)

`target/release/sandbox_desktop.exe --picture <scene> <file> <ticks>` (the viewer's own command,
no window), files in `pictures/`:

| Scene | Ticks | What the picture shows |
| --- | --- | --- |
| S8 Every pair | 150, 205, 300 | At 150 the shapes are still 10 cm apart: no dots, "contacts / points now 0 / 0", right. At 205 (1 cm before the touch) and at 300 (deepest): 10 contacts, 22 points = 1+1+1+1+4+2+4+2+2+4 as the text of the scene says; every dot on the surface of the grey shape, every line from the left shape to the right one; the same colours at 205 and 300. |
| S9 A box tilts | 150, 420 | On an edge: two dots, both lines upright. On a corner: one dot, upright, the colour of one of the two. |
| S10 Far away | 150 | The two halves (at the origin and 3,990 m away) show the same 14 points at the same places in the same colours. |
| S11 Hard shapes | 150 | Pair 1 of 6, two needles 5 mm apart: one dot where they cross, the line from one to the other and not along a needle. |
| S12 Casts along an arrow | 150 | The pale copy stands at the thin wall, the normal points back along the arrow, "81 of 81 casts meet something", the white balls before the wall make a straight line without a gap. |

The window (F8 to F12): NOT YET.

## 9. Slips of this run

1. One shell command named locked files (`wc -l` on files of `acceptance/tests`). It was not
   refused and wrote nothing, but the rule is that no shell command names a locked file. Since
   then they are read with the Read and Grep tools only.
2. One shell command had two `cd`: into the scratch clone for `git checkout -- crates` there, then
   into the project for a test. The guard refused it ("'git checkout' can rewrite working files,
   and the text does not show that no locked file is among them"). Nothing was written. The
   checkout was aimed at the scratch clone, not at the project. It was redone the right way once
   (one `cd`, `git -C` for the clone) and the run went on, as the rule for a refusal by one's own
   slip says. NOTES.md belongs to the build run and is not rewritten by a review, so the slip is
   recorded here.

## 10. Everything else

NOT YET: items 1, 3, 4, 8, 9, 11 and the rest of 12; the gate items; the ranking of the findings;
what was not checked; the judgement of the build.
