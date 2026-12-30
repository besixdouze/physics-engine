# Phase 6 gate review 2: the fix run

- Reviewer: Claude Fable 5.2 (`claude-fable-5-2`), 2026-12-29. The fix run is by another model (Claude
  Opus 5.6). I have nothing of its sessions but the repository. The first gate review
  (`P06-gate-REVIEW.md`) was written by the same model as this one, in another session.
- Reviewed: the commits `852fad8..3d89c1b` (the fix run, D-062). Lock code `74591cdeb2cd`, 112 files, 107
  tests, as the order says (gate check at the start: `VERDICT: GREEN`, `Lock code: 74591cdeb2cd`).
- Project files changed by this run: this file; `docs/DECISIONS.md` (D-063, as ordered, before the review);
  `docs/STATUS.md` (its head, row K31 by D-063, the new row K32, the capsules in the list for Phase 9, and the
  advice for the Phase 7 plan run); and one sentence of `README.md`, which said "no one has reviewed the repair
  yet" and would have been untrue with this file in the repository. No engine code, no test and no locked
  file. `P06-wide.patch` stays unapplied.
  Faults, counters and the patch were put into `git clone`s outside the project.
- Every number below was measured in this run unless it says otherwise. Outputs are kept in
  `D:\dev\phase-06-evidence\gate-review-2\` (outside the repository; file names are given).
- CI runs on the last commit of this run, which holds this file. So its jobs are not in here: they are in the
  closing message of the run. Everything else of the order is in this file. **The verdict below is given
  without CI.** If a job of CI fails, the closing message says so, and E5 is then not met until that is
  looked at.

## Verdict: PASS with known limits

**M1 is repaired.** I found no way out of either search that is not a proof, a touch or a counted limit.
All 107 locked tests and 410 workspace tests pass in debug and release, 20 new seeds give no failure, the
three speed limits hold, and the gate check is GREEN (section 9).

- On 12,000,000 pairs of my own, made to be what the fix run did not try (thinner than 1 to 1,000, equal
  shapes a hair apart, needles that cross), judged by two oracles that do not share a line: **no distance
  above the true one, no "apart" for shapes that touch, no touch for shapes that are apart by more than 1e-11
  of their size.** The same pairs on the code before the fix run: 1,216 distances too large (up to 15,000,000
  times the gap) and 59 "apart" for shapes that touch, in the first third of them.
- The second search ended at its limit in **one pair of 12,000,000**, and said so (`IterationLimit`, counted).
- Old and new code give the same bits wherever the first search has its proof: 7,040,000 answers compared, 36,831
  differ, **all of them** in a pair whose first search asked for the second.
- The double-double arithmetic is within its proven bounds on 240,000 cases against exact fractions, and gives
  the same bits on x86-64 and on wasm32.
- m1, m2, m4 and m6 are repaired. m3 and m5 are in the Phase 8 list, complete.

**Known limits** (yours by D-063, and one more to decide):
- K31, as D-063 says: the false touches of some nanometres and the two crossing capsules.
- **New, small, in code older than the fix run (n3, K32):** `penetration` and `contact` of two boxes whose
  edges cross at less than 1e-6 rad say that the boxes touch when they are up to 1.3 micrometres apart (boxes
  of up to 10 m; 1.5e-7 of the size of the pair). `distance` is right for the same pairs. It is not from the
  search, and it is written nowhere. **It is yours to decide:** 1.5e-7 of the size is more than an `f32`
  position can say (6e-8), and D-063 names "a false touch that a game can see (larger than an `f32` position
  can say)" as what would make you look again. This one is of another kind and in another place than the
  false touches of K31, and it is far inside what AT-06-01 allows (2e-5 m) for the sizes of the tests. I rank
  it minor.

Three minor findings (n1 to n3), no major one, no blocker. Not closed by this review, and yours alone: E1 (your
outside gate), E10 (the scenes) and E11 (your approval).

## Gate items

| Item | Result | My evidence |
|---|---|---|
| G6.1 every pair against an independent oracle: distance, depth, normal, degenerate cases | **MET** | Section 3: 12,000,000 new hard pairs and 2,000,000 with the seeds of the first review, two oracles. No wrong status, no distance above the true one |
| G6.2 several points for faces and edges, stable IDs | **MET** in the stated sizes | Not changed by the fix run: the bits are the same wherever the first search has its proof (section 5). Beyond 1 to 1,000 my oracle flags contact points of needles (section 3, an observation outside the stated sizes) |
| G6.3 what does not converge is found and handled; no endless loops | **MET** | Sections 1 and 3: every ending is a proof, a touch or a counted limit. The one pair whose second search ran 32 rounds said `IterationLimit`. No test holds that ending (n1) |
| G6.4 far from the origin and large ratios, limits stated | **MET**, with one limit that is not stated (n3) | `MATH.md` 6.10 and K31 state what the fix run measured. Section 3 agrees with them |
| G6.5 casts and closest points against the oracle | **MET** | Section 3: 3,840,000 new hard casts and 640,000 with the seeds of the first review: 0 late, 0 early, 0 hits of shapes that never touch, 0 wrong normals; the casts at their limit all said so |
| E2 earlier tests, debug and release | **MET** | Section 9: 107 acceptance and 410 workspace tests pass in debug and in release, 0 fail; the gate check is GREEN |
| E3 every criterion mapped to a test | **MET** | The table in NOTES.md of the fix run |
| E4 save, restore and replay cover new state | **MET** | The fix run adds no state: the second search keeps nothing between calls (`narrow/again.rs` has no `static`, no field outside its function). `at_06_07_saved_around_a_rebuild` passes (section 9) |
| E5 hashes on every CI platform, missing ones listed | **NOT RUN** when this file was written | CI runs on the last commit of this run; its jobs are in the closing message. The fix run's own CI is in its closing message, which I do not have. On this PC the Phase 6 hash file is the same for old and new code, 193 lines (section 5), and the arithmetic gives the same bits on wasm32 (section 2) |
| E6 no heap in the step | **MET** | `e6_the_narrow_phase_allocates_nothing` reaches the second search (section 6, "who asks") and passes; `again.rs` and `twofold.rs` hold arrays only |
| E7 benchmarks with machine, command, raw output | **MET** | `BENCHMARKS.md` 13.1 has them, with six raw files. Measured again (section 9): 2.197 ms of 2.5, 0.827 microseconds of 1.0, 5.364 of 7, least times of three sittings |
| E8 known limits written, README true | **MET**, but for n3 | m1 is repaired (section 8). K31 and `MATH.md` 6.10 state the limits of the fix run. n3 is one more, older, to write down |
| E9 gate review by another model says PASS | **MET** if you take "PASS with known limits" for it | this file |
| E10 you opened the scenes | NOT RUN | yours. The fix run changed no scene; I opened none |

## Findings, ranked

### Blocker

None.

### Major

None.

### Minor

- **n1. No test holds the ending of the second search at its limit, nor two of its tie rules.** Fault F4 (the
  second search says "apart" where it stops at 32 rounds) passes the 300 unit tests of three crates, all 107 locked
  tests, and AT-06-08 of the patch. With it the pair below says `Separated` after 32 rounds, no
  flag, no count: M1 again, in one pair of 12,000,000. Fault F9 (of two parts of a simplex that are as near, the
  later one) passes everything too.
  *The pair* (`runs3`, seed 0x2b5ea501, kinds 5, pair 38239): two equal boxes, half sides `0x3b324559 0x3f94fd67
  0x3b324559` (2.72 mm, 1.16 m, 2.72 mm). A at the origin, not turned. B at `Frame::place` of
  (`0x3f7648ab20a7b48c`, 0, `0xbf7648ab20a7b48c`) with the rotation xyzw `0x3eaa53f5 0x00000000 0xbeaa53f5
  0xbf61e60d`. Edge on edge, 1.348e-11 m apart. `distance` gives `IterationLimit`, 32 rounds, and
  `hits.distance` goes up by one.
  *Smallest repair:* one unit test in `narrow/again/tests.rs` with this pair: `distance` says `IterationLimit`
  and counts it, `contact` has `limit_hit`. And the locked test that m3 asks of Phase 8 takes a pair whose
  **second** search stops, not only one whose first does.
- **n2. The unit test of the arithmetic cannot see a sum that loses its low parts.** Fault T2 (`Add` drops
  `t.low`) passes every test, also `twofold::tests::the_operations_keep_their_bounds`: the low parts in that
  test are whole numbers below `2^52`, so the sum of two of them is exact and the part that the fault drops is
  always 0. With the fault a sum is off by up to 5.9e20 times `2^-106`
  of the result (the bound is 3). The engine's answers barely show it: on 3,000,000 of my pairs no answer was
  wrong, and 6 searches ended at the limit instead of 3.
  *Smallest repair:* in that test, operands whose low part has all 53 bits (the product of two random numbers,
  made by the engine's own `product`), and the sum checked against whole numbers of 128 bits or against the
  three-term sum.
- **n3. Two boxes whose edges cross at a very small angle: `penetration` and `contact` say they touch when they
  are apart** (section 1, "the closed form of two boxes"). The closed form of `narrow/axes.rs` leaves out a
  pair of edges whose sine is below 1e-6, and for two boxes `penetration` and `contact` ask it before any
  search. If only the direction square to both edges parts the boxes, they are said to overlap. Measured on
  600,000 pairs made for it, three seeds (`edges-runs`; half sides of 5 cm to 5 m, an edge of each box across
  an edge of the other at 1e-9 to 1e-3 rad, the truth by the judge with 32 digits): of the 299,828 pairs with
  a sine below 1e-6, **37,378 are said to touch though they are apart**, by up to **1.29e-6 m (1.5e-7 of the
  size of the pair)**; `penetration` gives a depth of up to 1.7e-6 m, a contact point is up to 1.3e-6 m below
  zero. Of the 300,172 pairs with a larger sine: 2, both just above 1e-6, by 4.4e-10 m (5e-11 of the size),
  which is the scale of K31. `distance` says `Separated` with the right gap for every pair: 0 of 600,000
  wrong. The error is at most the sine times the length of the edge from the crossing to its end, so 1e-6 of
  the edge (reasoned, not proven): inside the 2e-5 m of AT-06-01 for the sizes of the tests, and outside it
  for an edge longer than 20 m.
  This is the code of the build run; the fix run did not change it (`git diff 852fad8 3d89c1b` of `axes.rs`
  adds tests only), and my first review did not see it. K31 and D-063 say "up to 11 nm"; this is a
  hundred times that, in another place.
  *Smallest repair:* one sentence in `MATH.md` 6.4 and 6.10, if you take it as a known limit (it is far below
  the 0.1 mm that the preference for faces already allows a contact). `STATUS.md` has it as row K32 since this
  run. The repair in code
  would be: where the closed form says "touching" with a depth below 1e-6 of the size and left out a pair
  of edges, ask the search, which has the proof. That is a change of `cores.rs` for a plan to decide, not
  for this review.

## 1. M1: every way out (item 1)

Read in full: `narrow/closest.rs`, `narrow/again.rs`, `narrow/again/tests.rs`, `twofold.rs`, `cores.rs`,
the callers in `narrow.rs`, `MATH.md` 6.3, 6.9 and 6.10, D-062, NOTES.md.

**The first search** (`closest.rs`, `search`), every `return` and `break`:

| Way out | What it is | Proof, touch or limit |
|---|---|---|
| `beyond(...)` before the loop and inside it | one direction along which the cores are farther apart than the caller asked | a proof: the farthest corner along that direction. `enough` is the margin and the radii and 1e-8 of the size (`narrow.rs`, `SURE`), rounding is 1e-15 of the size. With `enough` infinite it never fires (`inf * square` is never below a number) |
| `square <= touch2` | the nearest point of the simplex is within 1e-12 of the size of the origin | a touch |
| `rounds == GJK_MAX_ITER` | | the limit, counted in `closest_within` |
| `square - ahead <= GJK_REL_EPS * square` | | the proof |
| `simplex.has(&corner)` | no proof and nothing new | **now** `search_again` |
| `simplex.with(corner)` is `None` | the tetrahedron holds the origin, by `f64` signs | a touch; no proof (K31, the false touches) |
| the next simplex is no nearer | | **now** `search_again` |

**The second search** (`again.rs`, `search_to`): `square.rounded() <= touch * touch` (a touch, by 32 digits),
`rounds == GJK_MAX_ITER` (the limit; `search` returns what `search_again` gives, and `closest_within` counts
it), the proof with 32 digits, and the tetrahedron that holds the origin (a touch, by signs of 32 digits).
There is no fifth. It never says `Beyond`, which is right: it then has points, and no caller needs less.

**The closed forms for round shapes** (`closest.rs`, `round`): two points, a point and a segment, two
segments, in `f64`, no search and no proof. "Apart" is said by the length of the vector alone. Measured
against the judge with 32 digits: section 3, 430,000 pairs of two capsules that are apart: the direction is
within 1e-6 rad of the judge's in every one, the distance is never too large.

**The closed form of two boxes** (`axes.rs`, `boxes`; `cores.rs`): this is where I found n3. It is no way
out of a search, and it is older than the fix run. `distance` does not use it.

**The questions of the order:**
- *Can the second search go round in a circle?* Yes: it has no check for a corner it already has. Then it
  runs to 32 rounds and says so. Seen in 1 pair of 12,000,000 (n1): of 234,420 second searches in the four
  first-seed runs, 3 ended at the limit, all for that one pair; its distance was 1e-6 of the gap too large.
- *Can it say "touching" for shapes that are clearly apart?* Not seen: of 11,519,122 pairs that the second
  judge has a proof for, 2 were said to touch above 1.01e-12 of their size (both 2.0e-13 m apart, 1.04e-12 of
  the size) and none above 1e-11. By reading (INFERENCE): the touch by distance cannot be false by more than
  rounding of 32 digits. The touch by the tetrahedron needs a wrong sign of a volume, so a tetrahedron flatter
  than 1e-31 of its size cubed; the corner that makes it is off the plane of the triangle by more than 1e-12
  of the gap, so this needs a sliver thinner than 1e-10 and a gap below 1e-9 of the size at once. My pairs of
  equal shapes turned by 1e-6 to 1e-30 rad are there, and show none.
- *Does it use `f64` where it needs all digits?* No. Corners, the farthest corner (every corner is asked,
  with the products in 32 digits), signs, shares and the nearest point are all `Twofold`. `f64` is used for
  the first direction (the same as in `closest.rs`), for the two thresholds, and at the very end. Fault F8
  (the corners rounded to `f64`) changes no answer on 3,000,000 pairs that I could measure, so even that would
  be within every tolerance; it is not needed.
- *The branch for a tetrahedron with no volume* (`whole` exactly 0, every face asked): fault F5 turns it
  round and passes every test, 3,000,000 of my pairs and 480,000 flat pairs. INFERENCE: it cannot be reached
  after a triangle with a height, because the new corner is then off its plane. It does no harm.

**One thing in the documents:** `MATH.md` 6.3 still opens with "the sub-simplex choice done by exact sign
tests". In the first search the signs are `f64`; the paragraph "What has no second search" below it says so.
Not a finding.

## 2. The double-double arithmetic (item 2)

A program of my own (`dd\`) takes `twofold.rs` as it is, by its path, and prints the bits of every result;
`dd\check.py` computes the same with Python's exact fractions and compares. 240,000 cases, with operands of
these kinds: middle sizes, large and very large, small and very small, down into the denormals, sums that
cancel to the last bits, cross products of nearly parallel vectors, and `a*c - b*c` with `b` one bit from `a`
(what the sign of a nearly flat tetrahedron is made of).

| Operation | Bound of the source | Worst seen, in units of `2^-106` of the result |
|---|---|---|
| `sum`, `product` (of two `f64`) | exact | exact in every case inside the stated range |
| `+`, `-` | 3 | 2.0 |
| `*` | 7 | 3.77 |
| `/` | 16 | 4.27 |
| `times` (by an `f64`) | 1.5 | 1.473 |
| `dot`, `cross` | (sums of the above) | 3.5 |
| the sign of a nearly cancelling sum | | 14,427 signs judged, 0 wrong |

- No result left the form `high = nearest f64 of high + low`; no NaN, no infinity.
- **Outside the stated range** (products below 1e-290, denormal low parts) the product is not exact, as the
  header of the file says. INFERENCE: the engine cannot get there: sizes are `f32`, at most 3.4e38, and no
  term has more than three of them (I count three in the volume of a tetrahedron), so 1e-135 to 4e115.
- The formulas match Joldes, Muller and Popescu 2017, algorithms 6 (`+`), 7 (`times`), 10 (`*`) and 17 (`/`),
  which I read against the code (VERIFIED for these four; Dekker 1971 and Shewchuk 1997 I did not open again).
- **The same on every platform?** The two files have no `mul_add` and no function of a library; Rust does
  not join a product and a sum by itself; no build file sets a target feature (searched). RUN: the same
  program built for `wasm32-unknown-unknown` and run in Node 24 gives the same digest of all result bits as
  the native one: `0dc6b1886b06f95b` (seed 1, 2,000 cases of every operation in every range) and
  `a1c3288ce0c57066` (seed 20261229, 200,000 cases), each on both. Linux and macOS: only through CI, whose
  hashed test `at_03_09_same_hashes_run_against_run_on_the_pairs_of_phase_6` does reach the second search
  (section 6).
- With fault T2 in the file, the same check finds it at once (n2); no test of the project does.

## 3. My oracle, new seeds, what the fix run did not try (item 3)

The oracle of the first review (`gate-review\oracle`, brute force over corners, edges and faces in `f64`,
with a proof from both sides) with four aims: 0 the plain mix of the first review; 1 shapes thinner than 1
to 1,000 (to 1 to 100,000); 2 equal shapes a hair apart (the same shape twice, the second on a face, an edge or a
corner of the first, 1e-13 m to 1e-5 m away, turned like the first, by quarter turns, or by 1e-30 to 1e-6
rad); 3 needles whose long axes cross at 1e-7 rad to a right angle, 1e-12 m to 2 cm apart. Seeds 0x2b5ea501, 0x2b5ea502, 0x2b5ea503 for pairs and 0x2bca5701, 0x2bca5702, 0x2bca5703 for
casts; 1,000,000 pairs and 320,000 casts a run, all 16 ordered pairs of kinds.

Where `f64` is too coarse for a proof of my own, a **second judge** decides: the oracle of `P06-wide.patch`
(32 digits), taken into my program as it is. So that file is checked too (section 7).

**Pairs, 12,000,000, the reviewed code** (`runs3`, `runs4`):

| | Result |
|---|---|
| judged by the second judge | 11,519,122; without its proof: 1 (section 7) |
| `Separated` with a distance above the true one | **0** |
| `Separated`, and they touch | **0** |
| said to touch, apart by more than 1.01e-12 / 1e-11 / 1e-10 of the size | 2 / 0 / 0 |
| a distance below the true one | at most 1.2e-11 of the size; none over 1e-9 |
| searches at their limit | 3, one pair (n1); flagged and counted |
| the two oracles against each other, where mine has a proof (0.84 to 0.98 million pairs a run) | 0 or 1 pair a run beyond what `f64` allows, by 1.2e-14 m at the most |

**The same pairs on the code before the fix run** (first seed of each aim, 4,000,000 pairs, `runs4\old-*`):
distance above the true one in 30, 88, 1,058 and 40 pairs (aims 0 to 3; up to 0.41, 473, 15,270,000 and
4.4e-6 times the gap), and "apart" for shapes that touch in 0, 15, 44 and 0. So the pairs do reach M1, and the
repair holds on them.

**The seeds of the first review on the reviewed code** (2,000,000 pairs, 640,000 casts): the 6 contacts and
the 9 + 3 casts of M1 are gone; 0 searches of pairs at the limit; casts at the limit 102 and 128, all flagged.

**Casts, 3,840,000 new ones** (`runs\casts-aim*`): 0 late, 0 more than 1e-5 of the motion early (the most
1.7e-6), 0 hits of shapes that never touch, 0 misses of shapes that go deeper than 2e-5 m, 0 normals wrong.
At the limit and flagged: 385 in aim 0, 1 in aim 1, 0 in aim 2, 6 in aim 3. The casts were judged by my own
oracle only, not by the second judge.

**How often the second search is asked for** (first seed of each aim, three answers a pair): aim 0: 25,430
times; aim 1: 17,083; aim 2: 61,145; aim 3: 130,762. It ends with the proof in all but 41: 38 touches by the
tetrahedron (35 in aim 1, 3 in aim 2) and the 3 at the limit.

**K31, measured again:**
- *The false touches:* with my pairs the most is 1.04e-12 of the size. With the generator of the patch and
  its tolerance made tighter in a clone (section 7) they are there as K31 says: at 1e-11 of the size 2 or 3
  pairs of 400,000 and one cast fail in every run (the first: a pair 3.0e-9 m apart said to overlap, a cast
  that hits where the shapes stay 1.2e-9 m apart).
- *The two crossing capsules:* **not seen again.** Of 430,000 pairs of two capsules that are apart and have a
  contact, none has a normal more than 1e-6 rad from the direction of the second judge (whose own proof
  leaves 1.4e-6 open). The pair of K31 has axes that cross within 1e-11 of the size; I made none such.
  **A slip of mine:** my first measure of this said "up to 4e-5 rad in 13 to 16 pairs a seed". That was my
  measure, not the engine: it took the direction square to both axes as the truth for pairs whose closest
  point is the end of an axis. The number above is the corrected one (`runs5`).

**Observations outside the stated sizes, not findings:**
- Thinner than 1 to 1,000 (aim 1), contacts of flush faces: in about 500 of 1,000,000 pairs the points cover
  less than 90% of the shared area, and in 1 to 3 a point is off the surface by more than the 0.1 mm that
  AT-06-02 allows (a box of 2.357 m by 0.064 mm by 0.064 mm on a needle hull: 4.8 mm). `MATH.md` 6.10 states
  1 to 1,000 as the thinnest. The manifold code is not part of the fix run; old and new give the same bits
  there (section 5).
- Equal boxes a hair apart, and some needles: `contact` takes a face normal where an edge direction is
  nearer by up to 1.2e-7 m. That is the preference for faces of `MATH.md` 6.4 (0.1 mm).

## 4. Flat shapes with no thickness (item 4): advice, not a finding

Only in a scratch clone (`clone-probe`): a kind of core for any points (`Core::Flat`, with `corner`,
`corner_count` and `support` as a hull has them), so that both searches run on it as they are. A triangle
with `f32` corners, as a mesh would hold it, against a point (a sphere), a segment (a capsule), a box and
another triangle; six ways to lie (any way apart; over the inside and parallel to the plane; in the plane
beside it; made to touch; crossing; a flat floor with nothing turned); gaps of 1e-13 to 1 of the size of the
triangle; both orders. 7,200,000 pairs, three seeds (`flat-runs`). The truth is my brute force with its
proof, or the way the pair was made.

- **Both searches are right on them.** No search at its limit; no "apart" for shapes that meet or cross; no
  distance off by more than 1e-9 of the size. The second search alone (asked for every pair): 0 false touches.
  The first search: 1 false touch in 7,200,000 (6.6e-13 m apart). About 12,400 pairs a seed had no proof of my
  `f64` oracle and are not judged.
- **Two triangles in one plane** make a set `A - B` with no volume at all. Both searches handle it: every
  face of the flat tetrahedron is asked. (No test of the project holds that branch: fault F5.)
- **The second search is asked for often:** in 237,000 of 2,400,000 pairs of a seed, 10%. It is the pairs
  that matter for a floor: a shape over the inside of a triangle that is turned in the world, or beside it in
  its plane. By the gap, of all pairs that are apart: about a third up to 1e-6 of the size; a tenth at 1e-5;
  1% at 1e-4; almost none above. For a floor that is not turned (exact numbers): none. It needs 2.6 to 5.5
  rounds on average, 11 at the most. (INFERENCE, not counted apart: a point or a segment, so a sphere or a
  capsule, asks rarely, because its core stays a radius away.)
- One second search costs 4 to 20 microseconds (`BENCHMARKS.md` 13.1, not measured by me), against 1 to 3 for
  a whole pair of boxes or a box and a hull.

## 5. The same bits (item 5)

Three programs on the same pairs (`bits\`): the code before the fix run (`af00ea1`, whose `crates` and
`acceptance` are those of `852fad8`: the diff is empty), the reviewed code, and the reviewed code with
counters that say whether the second search was asked for. Every answer as its bits: `distance`,
`penetration`, `contact` with two margins and in the other order; `cast` both ways. Seed 0xb2b17502, the four
aims of section 3, all 16 pairs of kinds.

| | Answers | Second search asked for | Differ old to new | Differ without the second search |
|---|---|---|---|---|
| pairs, 1,280,000 | 6,400,000 | 124,844 | 36,589 | **0** |
| casts, 320,000 | 640,000 | 24,708 | 242 | **0** |

- Of the answers for which the second search was asked, 88,255 and 24,466 have the same bits as before: the
  old search was right there, without its proof.
- The counters change no bit: 0 differences between the reviewed code with and without them.
- The hash file of `at_03_09_same_hashes_run_against_run_on_the_pairs_of_phase_6` (release, this PC) is the
  same for old and new code, 193 lines, `diff` prints nothing. So "no hash changed" holds for Phase 6, though
  that test asks for the second search.

## 6. Faults of my own (item 6)

Each fault was put into a clone with the editor, run, and taken out. The short run: the unit tests of
`phys_collision`, `phys_world` and `phys_math` (300 pass without a fault), the six Phase 6 files with pairs
and casts (`p06_casts`, `_limits`, `_manifolds`, `_pairs`, `_queries`, `_rebuild`: 19 locked tests), and
AT-06-08 of the patch (3 tests). All in release.

| Fault | Unit tests | The six locked files | AT-06-08 (not applied) |
|---|---|---|---|
| F1 `least_far`: of equal corners the higher one | **fails** `again::tests::of_equally_far_corners_the_lowest_one_is_taken_here_too` | pass | pass |
| F2 the proof of the second search at 1e-6 | **fails** `apart_is_always_proven`, `no_hit_is_late_and_its_normal_is_that_of_the_touch` | pass | **2 of 3 fail** |
| F3 the touch of the second search at 1e-9 of the size | **fails** `apart_is_always_proven`, `cast::tests::the_normal_parts_the_shapes_at_the_touch` | pass | pass |
| F3b the same at 1e-7 | **6 fail** | pass | **2 of 3 fail** |
| **F4** the limit of the second search says "apart" | pass | pass | pass |
| **F5** a tetrahedron with no volume holds the origin | pass | pass | pass |
| **F6** the height of a triangle made square once, not twice | pass | pass | pass |
| F7 `LINE` 1e-20 instead of 1e-56 | **fails** `no_hit_is_late_and_its_normal_is_that_of_the_touch` | pass | pass |
| **F8** the corners of the second search rounded to `f64` | pass | pass | pass |
| **F9** `nearer`: of two as near, the later | pass | pass | pass |
| F10 the shares of a segment swapped | **fails** `apart_is_always_proven` | **5 fail**: `at_06_01_every_pair_against_the_oracle`, `at_06_03_what_does_not_converge_says_so`, `at_06_04_far_from_the_origin`, `at_06_05_closest_points`, `at_06_06_swapped_and_moved_together` | pass |
| F12 the point on a segment made square once | **fails** `apart_is_always_proven`, `no_hit_is_late...` | pass | pass |
| T1 `product` drops `a1*b2` | **15 fail** | **4 fail**: `at_06_05_a_cast_of_no_length`, `at_06_05_casts`, `at_06_05_closest_points`, `at_06_06_a_cast_with_the_shapes_swapped` | **2 of 3 fail** |
| **T2** `+` drops a low part | pass | pass | pass |
| T3 `/` without the low parts | **4 fail**, with `twofold::tests::the_operations_keep_their_bounds` | pass | **1 of 3 fails** |
| T4 `times` without `low * y` | **4 fail** | pass | pass |
| **T6** `is_above_zero` with `>=` | pass | pass | pass |
| T7 `*` drops `low * high` | **11 fail** | **2 fail**: `at_06_05_a_cast_of_no_length`, `at_06_05_closest_points` | **1 of 3 fails** |

**18 faults; 11 fail a unit test, 3 of these a locked test too; 7 pass everything in the short run:** F4, F5,
F6, F8, F9, T2, T6. **All 107 locked tests** and the 3 of the patch, release, with each of the seven
(`faults\all-*`): 110 pass, 0 fail, seven times.

What the seven do to the answers, with my oracle (3,000,000 pairs each: aims 2, 1 and 3, `faults\oracle-*`):
- F4: the three searches at the limit become `Separated` with 32 rounds and no flag. **n1.**
- T2: 6 searches at the limit instead of 3, no wrong answer. **n2.**
- F5, F6, T6: no answer changes. F8: no wrong answer, and 0 searches at the limit instead of 3. F9: not run
  through the oracle; it chooses among parts that are as near.
- So F6 says that the second making square of a triangle's height (`MATH.md` 6.3, "twice") is not needed by
  any pair I have. It costs little, in a path that is rare.

**Who asks for the second search at all?** With a panic in its first line (in the clone, behind an
environment variable): 16 of the 107 locked tests reach it (`faults\who-asks.txt`): `at_03_09_same_hashes_
run_against_run_on_the_pairs_of_phase_6`, `at_04_03_overlaps_of_capsules_and_hulls_equal_brute_force`, 13 of
the tests of AT-06-01 to AT-06-06, and `e6_the_narrow_phase_allocates_nothing`. The locked tests catch only
the gross faults in it (F10, T1, T7): they judge with 2e-5 m. The unit tests of the fix run carry the weight,
and they are not locked.

**The faults of the first review that passed everything (m4, m3), on the reviewed code:** o01 (ties to the
higher corner in `pair.rs`) now fails `pair::tests::of_equally_far_corners_the_lowest_one_is_taken` and the
one in `again`; o15 (`axes.rs`, `<=`) fails `axes::tests::of_equal_axes_the_first_one_is_taken`; o18
(`debug_contacts` drops a flagged contact) fails
`contacts::tests::a_contact_whose_search_stopped_at_its_limit_is_there_and_says_so`.

## 7. `P06-wide.patch` (item 7)

It stays unapplied. In clones: `git apply --check` and `git apply` are clean on `d04da4b` and on the code
before the fix run.

- **Is its oracle right?** Yes, as far as two independent oracles can say: on 11,519,122 of my pairs it
  agrees with my own proofs wherever I have one (0 or 1 pair a run differ, by 1.2e-14 m at the most).
- **Is it independent?** In the search and the arithmetic: yes. It is its own search (every subset of the
  simplex, by Gram and Schmidt), its own double-double (`Long`, Dekker's formulas written again), its own
  farthest corner, and it answers only with a proof from both sides. It takes the pose from the engine's
  `Frame` (`to_world`, `turn`): if a frame were wrong, both would be wrong together. The frames are held by
  the tests of Phase 3 and by AT-06-01, so this is no finding.
- **It can find no proof:** 1 pair of 12,000,000 (seed 0x2b5ea502, kinds 15, pair 52604, aim 2: two equal
  hulls on each other, 1.1463e-12 m apart, turned by 1e-34). It panics after 200 rounds. The engine says
  `Separated` 1.1463048e-12 in 4 rounds, and my oracle proves that. In the test this would be a failure, never
  a wrong pass, and the test draws no equal shapes.
- **Does it really fail on the old code?** Yes. With its three fixed seeds on the code before the fix run:
  2 of 3 tests fail, **212 pairs and 83 casts** of 300,000 each, the numbers the patch gives. With three new
  seeds (290001, 290002, 290003; 100,000 more each): 78, 71 and 71 more pairs, 27, 35 and 28 more casts.
  Its negative checks run on that code too: every distance that the test moves is refused (265,542 of
  265,542), and 177,983 of 275,590 normals that it tips.
- **Does it pass on the reviewed code with new seeds?** Yes: 7 of 7 (290011 to 290017).
- **Are the three tolerances fair?** I made each tighter through an environment variable, in the clone only,
  7 new seeds each (`faults\tolerances.txt`, `tolerances-2.txt`):

  | Tolerance | In the patch | Still 7 of 7 | Fails |
  |---|---|---|---|
  | `TOUCHING` (said to touch, of the size) | 6e-8 | 1e-9 | 1e-10: 3 runs of 7, one pair each; 1e-11: every run |
  | `LESS` (a distance below the true one, of the size) | 1e-8 | 1e-9 | 1e-10: 2 runs of 7; 1e-11: every run |
  | `OF_THE_SMALL` and `OF_THE_LARGE` (overlap along a direction; the larger of the two counts) | 1e-3 and 4e-6 | each alone ten times tighter | both ten times tighter (1e-4 and 4e-7): every run, 2 pairs |

  **No reason against them.** `LESS` and the pair for the overlap are within ten times of the worst the engine
  does. `TOUCHING` is 60 times wider than it has to be; it is set by what an `f32` position can say, which is
  a reason of its own. A note only: fault F3 (a touch 1,000 times too wide) passes AT-06-08 and fails two unit
  tests. With `TOUCHING` at 2e-9 the locked test would hold more of it.
- **What it does not draw:** equal shapes, edges that are nearly parallel, triangles. It asks `distance`,
  `contact` and `cast`, not `penetration`; so it would not see n3 even with such pairs (`distance` is right
  there, and the face normal of the contact parts the boxes within its tolerance).

## 8. m1, m2, m4, m6; m3 and m5 (item 8)

- **m1, fixed** (commit `e2d4d4f`). `README.md` says that the review did not pass and names the repair; its
  times are those of D-061 (2.5 ms, 1.0 and 7 microseconds); it names the three CI systems; "apart is only
  said with a proof" names its unit tests. `MATH.md` 6.3 names the ways out, and says there is no fourth; 6.9
  has the second search in its first row; 6.10 has what holds beyond the test sizes and the four limits.
  `ARCHITECTURE.md` row 2 has the nearest old point. D-061 names commit `3dd3062` for the missing patch file.
  I read the diff; I did not run each sentence of `README.md` against its test again.
- **m2, fixed** (commit `b8d9ad2`). `Frame`'s `origin` and `rows` are `pub(crate)`, there is a reader
  `origin()`, a `compile_fail,E0616` doc test holds it, and `phys_world/src/query.rs` uses the reader. My own
  oracle no longer compiles against the fields, which is how I noticed.
- **m4, fixed** (commit `c44eff7`), as far as unit tests can: the three faults above (o01, o15, o18) now fail
  one each. They are unit tests, not locked ones; the first review said so of the others too.
- **m6, fixed** (same commit): `narrow/expand.rs` names Jolt Physics, its copyright line and the MIT licence
  beside the sentence.
- **m3 and m5 in the Phase 8 list** (`STATUS.md`, "For the Phase 8 plan run"): both are there with what the
  first review asked: the four counts into the `StepReport`, what `overlap` and `debug_contacts` do with
  theirs, a locked test with a pair at the limit; and `debug_contacts` and overlaps by capsule and hull in
  AT-06-07 or a new test. **Complete.** One addition from this review: n1, a pair whose second search stops.

## 9. All tests, new seeds, speed, gate check, CI (item 9)

All in the project itself, on `3d89c1b` with the documents of this run on top (`git diff 3d89c1b HEAD --stat`:
`docs/DECISIONS.md` and this file). Outputs in `item9\`.

| What | Command | Result |
|---|---|---|
| all tests, release | `cargo test --workspace --release --locked --no-fail-fast` | **517 pass, 0 fail**: 107 acceptance tests, 410 others |
| all tests, debug | `cargo test --workspace --locked --no-fail-fast` | **517 pass, 0 fail**: 107 and 410 |
| 20 new seeds, release | `PHYS_ACCEPT_SEED=<seed> cargo test -p phys_acceptance --release --locked --no-fail-fast --test p06_casts --test p06_limits --test p06_manifolds --test p06_pairs --test p06_queries --test p06_rebuild`, seeds 630001 to 630020 | **20 of 20: 19 tests each, 380 test runs, 0 failures.** Each run takes the three fixed seeds and the new one |
| AT-06-08 of the patch, 7 new seeds, in a clone | section 7 | 7 of 7 pass |

**The three limits of D-061, point 2, by the least time.** `cargo run --release --locked -q -p phys_bench --
contacts --blocks D:/dev/phase-06-evidence/gate-review/blocks --out <file>`, three sittings one after the
other, nothing else of mine running, Unity closed (`item9\contacts-{1,2,3}.csv`, with machine and command in
their heads):

| | Limit, least | Sitting 1, median (least) | Sitting 2 | Sitting 3 |
|---|---|---|---|---|
| mixed block, 10,628 pairs, ms | **2.5** | 2.223 (2.197) | 2.233 (2.203) | 2.231 (2.202) |
| one pair of boxes with points, microseconds | **1.0** | 0.844 (0.828) | 0.843 (0.827) | 0.844 (0.828) |
| one pair of 64-corner hulls with points, microseconds | **7** | 5.482 (5.414) | 5.424 (5.364) | 5.436 (5.370) |

**All three hold:** 2.197 ms, 0.827 and 5.364 microseconds. `BENCHMARKS.md` 13.1 has 2.188, 0.824 and 5.318;
the difference is the PC.

**The gate check,** alone on its line, Unity closed, no other program of mine running, with this file and
`STATUS.md` changed and not yet committed. Written after it, and so not in the tree that it checked: the
last sentences of these two files and the one sentence of `README.md`. All three are documents; the check
runs format, clippy, tests, the Unity tests and the scans of code and locked files.

```
$ python tools/gate/gate.py check --phase 6 --type gate
  running format: cargo fmt --all --check
  running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
  running workspace-tests: cargo test --workspace --exclude phys_acceptance --locked --no-fail-fast
  running acceptance-debug: cargo test -p phys_acceptance --locked --no-fail-fast
  running acceptance-release: cargo test -p phys_acceptance --release --locked --no-fail-fast
  running unity-tests: python -P integrations/unity/run_tests.py
  running core-metadata: cargo metadata --format-version 1 --no-deps

VERDICT: GREEN
  [warn] 48 code markers to read (see the marker list)
Lock code: 74591cdeb2cd
```

- The same at the start of the run, before D-063: `VERDICT: GREEN`, 48 markers, `Lock code: 74591cdeb2cd`.
- **The warning:** 48 markers, one more than in the first review (47). The fix run added one line that the
  gate's text scan counts (`env::var`): `std::env::var("PHYS_WIDE_CASES")` in the unit tests of
  `narrow/again/tests.rs`, which says how many cases the wide unit tests draw (4,000 without it). It is test
  code; no engine code reads the environment (`git diff 852fad8 3d89c1b -- crates`, searched for the five
  texts of the gate's warning rules: this line and no other). I cannot read the gate's own list (`report` is
  yours).
- **CI:** it runs on the last commit of this run, which is the commit of this file. Its jobs are in the
  closing message of the run, not here.

## 10. What I did not check

- Casts against the second judge (32 digits). They were judged by my own oracle, whose proofs are `f64`.
- The largest false touch and the capsule pair of K31 as numbers of my own (section 3 says what I saw).
- The whole engine on wasm32: only the arithmetic ran there. Linux and macOS: only through CI.
- Why the cheapest pairs are 10 ns slower (accepted by D-063).
- The scenes, Unity, the outside gate (E1, E10, E11 are yours). The Unity tests ran inside the gate check
  only.
- The gate's list of the 48 markers: I named the one the fix run added from the diff, not from the list.
- The fix run's own CI: I have no record of it. The CI of this run's last commit covers the same code.
- Every sentence of `README.md` against its test (m1 was read as a diff).
- Dekker 1971 and Shewchuk 1997 against the code; I read the four algorithms of 2017.
- The unit tests of the other crates and the debug build with a fault in (the faults ran in release: the unit
  tests of three crates, and all acceptance tests for the seven that pass).
- Whether n3 has a twin for a box and a hull or two hulls: by reading it has none (they ask the search first,
  `cores.rs`), and I ran no trial of it.

## 11. Advice for the Phase 7 plan

1. **Both searches work on triangles as they are** (section 4). What a triangle needs is a core with
   `corner`, `corner_count` and `support`; the second search asks every corner, which for three is nothing.
2. **Put the count of second searches into the benchmark of Phase 7, and a limit on it.** A box or a hull
   that hovers within 1e-6 of its size over a turned triangle asks for it in a third of the pairs, at 4 to 20
   microseconds each. A resting shape overlaps a little and does not ask; a floor that is not turned does not
   either. The block to measure is a pile that settles on a turned mesh.
3. **A unit test for two triangles in one plane** (apart, touching, overlapping): the branch for a
   tetrahedron with no volume is used there and no test holds it (F5).
4. **When AT-06-08 goes in with the tests of Phase 7** (D-062): add equal shapes and nearly parallel edges
   to what it draws, decide what a pair without a proof of its oracle is (today: a panic), and consider
   `TOUCHING` 2e-9.
5. **n1 and n2 are two unit tests**; they fit into the first build run that touches `phys_collision`.
6. **n3:** decide before triangles come whether two boxes should ask the search where the closed form left
   out a pair of edges. A box on the long edge of another box, both nearly level, is that pair.

## 12. Slips of mine, and what the guard refused

**Refused by the guard, each redone once the right way:**
1. A shell command that wrote `Cargo.toml` of a scratch program of mine with `cat >`. Redone with the Write
   tool.
2. A shell command that changed files of a scratch clone through Python (it named `lib.rs`). Redone with the
   Edit tool.
3. A command with a second `cd` before `git apply` in a clone. Nothing ran. Redone as two commands, each with
   one `cd`.

**Not refused, and still slips:**
- An early read-only `git diff --stat` that named `acceptance`, `.github`, `tools`, `rust-toolchain.toml`,
  `Cargo.lock` and `Cargo.toml` in a shell command; and later a `git diff` that named the folders `crates`
  and `acceptance`. Read-only, but the rule is Grep and Read for locked files.
- Before the first refusal I copied and changed `Cargo.toml` and `Cargo.lock` of my own scratch oracle, and
  several of my scratch sources, through the shell. All outside the project. Since then every scratch file is
  changed with Edit and Write only.
- D-063 was written, committed and pushed after I had counted the lock record (112 files, 107 tests) but
  before the gate check had printed the lock code. It printed `74591cdeb2cd` minutes later.
- My first measure of the crossing capsules was wrong (section 3).
- My first `EXACT` threshold counted one pair at 1.0102e-12 of the size as a false touch above 1e-12; the
  count now takes off what `f64` does to the two positions.

## 13. What I am least sure about

- **n3 is measured, its bound is reasoned.** "At most the sine times the edge" is from the geometry of two
  crossing edges, and the largest I saw (1.29e-6 m with edges up to 10 m) fits it. I did not prove it.
- **That nothing is left in the second search** rests on 12,000,000 pairs and on reading. The one pair at the
  limit shows that the rare cases are rare, not that there are none of another kind.
- **The cost of the second search on triangles** (section 4): the rate is from pairs that I made, not from a
  scene. Phase 7 has to measure it.
- The two oracles share me as the reader of both. They do not share code.
