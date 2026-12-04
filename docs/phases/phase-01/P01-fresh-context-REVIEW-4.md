# Phase 1: fresh-context review 4 of fix runs 2 to 5 (documents only)

- Date: 2026-12-04. Reviewer: Claude Opus 5.5, in a new session. I did not write these
  documents, and I edited no file but this one.
- Text under review: `git diff 2a58e02..c9349ca -- docs` (fix run 5: 11 files, +3,763 and
  -1,322 lines), and what fix runs 2 to 4 changed that review 3 marked "not checked", as
  far as the order's steps reach it.
- Method: every number below that I call VERIFIED comes from a command I ran in this session.
  My own scripts are in Appendix A in full. Their raw output is in Appendix B. I wrote the
  three models (friction rule, box on an incline, cube stack) from `MATH.md` and
  `ACCEPTANCE.md`, not from `check_spec_math.py`. I ran the project's two check scripts only
  in a throwaway clone. A sub-agent read sections A to D and G to Q of the model script for
  step 5. Its results are marked as its own, apart from the lines I re-read or re-ran.
- Labels: VERIFIED (I ran it or opened the source), INFERENCE (my reasoning, not run),
  UNVERIFIED (from memory or from someone else), NOT RUN.

**Verdict: FAIL.** Fix run 5's own work holds up. The new friction rule is the exact
one-point law to rounding for every box point, and the documents report O-1 and O-5
honestly. The FAIL rests on one new major finding, M1: **KT-2, a kill test whose numbers
are about to be locked, cannot be passed at n = 20 by an engine built to `MATH.md`.** Its
settle rule allows 50 mm of movement. The rest depth and slop of `MATH.md` 8.3 alone sink
the top cube 150 mm at 30 Hz and 68 mm at 60 Hz, and the stack also buckles. No document
says so.

## 1. Gate check (step 1)

```
$ python -I tools/gate/gate.py check --phase 1 --type fix
VERDICT: NEEDS YOUR APPROVAL
  [approval] New protected files need your review: docs/spec/ACCEPTANCE.md
Lock code: 31e24c88135d
exit=0
```

VERIFIED. No RED. I did not run `report`, `lock` or `unlock`.

## 2. Findings, ranked

Each finding says whether the spec, the test or the model is wrong.

### M1 (major; the spec and a test disagree): KT-2 at n = 20 cannot settle for an engine built to `MATH.md`

- **Where:**
  - `docs/spec/ACCEPTANCE.md:284` (`n` is 10 and 20).
  - `ACCEPTANCE.md:286-289`: after 300 settle ticks (else 600), every cube's centre must be
    "within 0.05 m of where it started", or the run "did not settle", which is a fail.
  - The settle check is a Phase 1 addition to D-002 (Diff-2, `ACCEPTANCE.md` section 2).
  - `docs/spec/MATH.md:428`: `depth = F k / w^2`. The table at `MATH.md:443-451` says
    `LINEAR_SLOP` adds to every contact row.
- **The arithmetic** (INFERENCE from `MATH.md` 8.3; my statics in `review4_stack.py`):
  - A corner on the ground has `k = 4/m`; a corner between two cubes has `k = 8/m` (`MATH.md`
    8.3, and the project's check G).
  - The ground carries `n m g`, and interface `i` carries `(n - i) m g`, so the depths are
    `n g / w^2` and `2 (n - i) g / w^2`. Each interface also rests `LINEAR_SLOP` deep.
  - Summed, the top cube of an `n`-cube stack sinks `n^2 g / w^2 + n LINEAR_SLOP`. This
    matches the table: 15 cubes give 4.14 mm at the ground and 7.73 mm at the lowest pair at
    30 Hz.

  | n | `CONTACT_HERTZ` | sink of the top cube | KT-2's settle limit |
  |---|---|---|---|
  | 10 | 30 Hz | 27.6 + 20 = 47.6 mm | 50 mm |
  | 20 | 30 Hz | 110.4 + 40 = 150.4 mm | 50 mm |
  | 20 | 60 Hz | 27.6 + 40 = 67.6 mm | 50 mm |

  - For n = 20 the slop alone uses 40 of the 50 mm. Raising the solver counts (KT-2's grid
    G1 and G2) changes neither `w` nor the slop.
- **The stack also buckles.** By the same statics, a stack of 0.5 m cubes is stable up to 12
  cubes at 30 Hz and 19 at 60 Hz. This matches the project's `stack_stable` and O-5.
- **My dynamic model** (`review4_kt2.py`, KT-2's settle rule; VERIFIED):

  ```
  n = 10, 30 Hz, after 300 settle ticks: largest centre distance from its start 48.76 mm (limit 50), largest speed 0.0002 m/s (limit 0.01): settled
  n = 20, 30 Hz, after 300 settle ticks: largest centre distance from its start 6067.84 mm (limit 50), largest speed 7.0949 m/s (limit 0.01): not settled
  n = 20, 60 Hz, after 300 settle ticks: largest centre distance from its start 286.13 mm (limit 50), largest speed 0.2221 m/s (limit 0.01): not settled
  n = 20, 60 Hz, after 600 settle ticks: largest centre distance from its start 8194.56 mm (limit 50), largest speed 9.3542 m/s (limit 0.01): not settled
  ```

  - n = 10 at the default 30 Hz settles with 1.24 mm to spare.
  - n = 10 at 60 Hz did not settle in the model: it is 0.0110 m/s against 0.01 m/s, the
    persistent motion at 60 Hz described in section 6. 60 Hz is not the default.
- **Not recorded anywhere** (VERIFIED by search):
  - O-5 (`ACCEPTANCE.md:2631-2655`, `MATH.md:467-470`, 8.7 scene 1) names AT-09-01 and
    scene 1.
  - `NOTES.md:56` says only "O-5 touches KT-2's scene".
  - `grep` over `docs` for "20 boxes", "20 cubes", "n = 20" and "within 0.05 m" finds KT-2's
    own text and D-002/D-015, and nothing that checks the settle rule against the rest depth.
  - No check of either script computes it.
- **Why it matters:** KT-2 is D-002's kill test 2 (G14.4). D-015 fixes its numbers before any
  result exists. `ACCEPTANCE.md` is waiting for your approval to be locked (step 1). As
  written, this engine fails KT-2 at n = 20 for a reason unrelated to what KT-2 tests
  (rounded network states).
- **Not decided by me:** both "the test is wrong" (the 0.05 m settle tolerance, a Phase 1
  addition) and "the spec is wrong" (softness and slop too large for a 20-cube stack) are
  possible. It is your decision, before the lock.
- UNVERIFIED, from memory: outside engines also keep a slop per contact, so the same
  arithmetic may stop them from settling a 20-cube stack within 0.05 m. That would bear on
  KT-2's "Disproved if". I did not check any outside engine.

### m1 (minor; the model is wrong): the dense sweep's 11 of 950 come from a model that departs from `MATH.md` 8.4 twice

- **Where:**
  - `docs/spec/check_spec_math.py:2972-2973` and `:3002`. `arm(c)` is `mat_vec(rot, c)`,
    where `rot` is the rotation at the start of the tick. The separation is
    `s = x[1] + r[1] + R_SLOP` with that arm.
  - `MATH.md:472-474` says that "each substep the separation is recomputed from the current
    poses".
  - `check_spec_math.py:2913`: the sweep runs with the default `row="shifted"`. The script's
    own docstring (`:2932-2938`) calls the reading of 8.4 word for word `math84`.
  - The text calls this model "the rows of 8.4 in the order of 8.5" (`MATH.md:895-896`).
    The numbers stand in `MATH.md:907-919`, `ACCEPTANCE.md:1168-1191`, NOTES.md and
    STATUS.md.
  - The project's own `stack_run` docstring says its separation is "recomputed from the
    current poses in every substep (MATH 8.4)". So the two models of the same script differ
    here.
- **Evidence** (VERIFIED; `review4_incline.py`, the project's 950 cases, which my generator
  reproduces exactly):

  | separation | normal row | 60 Hz: fail (slide away) | off the corner | at the corner | 120 Hz |
  |---|---|---|---|---|---|
  | tick-start rotation (the project's model) | shifted (its default) | **11 (6)**, the project's 11 case for case and to the 0.001 mm | 3 | 8 | 0 |
  | tick-start rotation | 8.4 word for word | 5 (3) | 2 | 3 | 0 |
  | **current poses (8.4)** | **8.4 word for word** | **5 (2)** | 2: C[94], D2[15] | 3: K11[32], K12[24], K13[28] | 0 |
  | current poses | shifted | 1 (1) | 0 | 1 | 0 |

  - So with 8.4 as written, the sweep has 5 failures, not 11, and 2 of 710 judged cases, not
    3.
- **What does not change:** it is still not 0. The PROVISIONAL row still stands under D-022
  point 3. Every failure in every variant is in the NOTES.md group (section 5).
- **What does change:** the counts in five documents describe this one model, not the spec.
  - Which cases fail depends on choices the spec fixes (the separation) or leaves to reading
    (the row inside the slop).
  - So one model's count is not a reliable test of the user's condition "0 failures".
- **Related nit:** `check_spec_math.py:4799-4805` pins the sweep to its own counts
  (`off[60] == 3`, `cor[60] == 8`, `away_all[60] == 6`) and prints "ok" under the name "NOT
  0 FAILURES". STATUS.md:85-86 says such lines reproduce numbers. But the pin also locks in
  the departure above.
  - `:4806` tests `tall < 1.07` under the name "within 6%". The data pass either way:
    1.0605.

### m2 (minor; the spec text is wrong): "kappa <= 7 for every box contact point" needs the anchor on or inside the box

- **Where:** `MATH.md:793-802`.
- **Evidence** (VERIFIED; `review4_friction.py` part d):
  - The derivation holds when `|r_i| <= h_i`. I re-derived it, and a hill-climb over box
    shape and point peaks at 7.000000.
  - `MATH.md` 8.4 stores "anchors in each body's frame". 6.5 keeps clipped points up to the
    pair's margin above the reference face. I found no sentence that puts each body's anchor
    on its own surface (INFERENCE from the text I read; see section 9).
  - A corner moved outside the face:

  | out of the face | boxes 1-5 cm | 4-20 cm | 20-100 cm |
  |---|---|---|---|
  | 2 mm | 8.22 | 7.17 | 6.90 |
  | 10 mm | 18.29 | 8.64 | 7.15 |
  | 20 mm (`SPECULATIVE_MARGIN`) | 41.55 | 10.93 | 7.48 |

  - At kappa 41.5 five steps leave at most 1.7e-5 degrees (double, 4,000 solves;
    `review4_friction3.py`). So nothing physical changes.
  - A speculative point usually carries `j_n = 0` and so `L = 0` (INFERENCE).
- **Fix:** the word "every" should say "with the anchor on or inside the box".

### m3 (minor; the spec text): the five-step table gives sample maxima as "the error that is left"

- **Where:** `MATH.md:756-775` and `:809-811`.
- **Evidence:** with the table's own sampling and a 60-digit reference I get (VERIFIED,
  `review4_friction2.py`):

  | kappa | 16 | 30 | 100 | 1,000 | 10,000 | 1,000,000 |
  |---|---|---|---|---|---|---|
  | five steps, the table | 6.8e-10 | 9.7e-7 | 4.0e-3 | 0.979 | 4.29 | 5.89 |
  | five steps, my rerun | 6.84e-10 | 1.08e-6 | 3.84e-3 | 1.04 | 4.04 | 7.50 |

  - Up to kappa 100 they agree. Beyond it the maxima move with the sample.
  - 9.1 says such `K_t` need a compound body or a hand-given inertia, so this is text
    precision only.
- **Also:** "`c` never fell" (`MATH.md:749-751`) holds to rounding. In 4,000 box points the
  largest fall is 5.1e-16 of the scale of `ell K_t + c I` (`review4_friction2.py`). A test
  relative to `c` itself flags 118 of 2,000, because `c` can be tiny beside `ell K_t`.

### m4 (minor; the check is wrong, and so is a sentence of `MATH.md` 10.2): "the overlap is at most `TOI_ALLOWED_OVERLAP` with no row acting" is false within the checks' own ranges

- **Where:** `check_spec_math.py:1890` and `:1948`, and `MATH.md:1236-1240` ("4,000 boxes in
  contact ... no row acting at all: deepest 14.95 mm").
- **What happens:** a body that moves no more than `min(SPECULATIVE_MARGIN, 0.5 r_min)` in a
  tick is not swept (`sweep_fixed`, `:1721`).
- **Evidence:** a cube of half extent 0.05 m is inside both checks' ranges (0.025 to 0.5 m).
  I called the project's own functions in the clone (VERIFIED):

  ```
  L1890 setting: half 0.05, 2.3 m/s, 120 Hz, start gap 0.0: travel 19.17 mm, stop t/h 1.000, end depth 19.17 mm (limit 15)
  L1948 setting: half 0.05, 1.1 m/s, 60 Hz, lowest corner -5 mm: travel 18.33 mm, stop t/h 1.000, end depth 23.33 mm
  ```

  - Both checks pass because uniform speeds from 1 to 100 m/s seldom land in that slow
    band.
- **In an engine** the rows own such a pair (`MATH.md:1217-1219`), so the spec's design may
  be fine (INFERENCE).
- **The text is wrong:** the quoted 14.95 mm is a sample maximum, not a bound, and the
  sentence names conditions under which it is exceeded.
- The sub-agent found this. I reproduced it. It is not fix run 5's text.

### m5 (minor; checks that cannot fail): sections A to D and G to Q of the model script

NOTES.md:51, 79 and 159 say these sections were not audited. The sub-agent's audit (section
6) counts 89 checks there: 45 real, 34 that cannot fail, and 10 partly vacuous. "228 checks,
all pass" (STATUS.md:74) counts them all. Three more defects are in the same sections:

- `max()` drops a NaN that comes second. VERIFIED: `max(0.1, nan) = 0.1`.
  `check_spec_math.py:532` (`by_hz[hz][1] = max(by_hz[hz][1], ferr)`) feeds the AT-03-04
  check at `:539`, so a rule that never flipped would pass it.
- Some names do not match their conditions: `:157` "above" means below; `:391` "each case"
  compares two worst cases; `:433` "without bound" tests "doubles within 60 s".
- `:2424` prints numbers copied from an earlier run.

### Not findings: what fix run 5 got right (VERIFIED unless marked)

- **The new rule is the exact one-point Coulomb law to rounding for boxes.** Details are in
  section 4.
- **Review 3's M1 is fixed in my model.**
  - Its 40 band cases (seed 850) with fix run 4's rule: 6 of 40 fail at 60 Hz and 6 of 40 at
    120 Hz. That reproduces review 3 in a model I wrote.
  - With the new rule: 0 of 40 at both rates.
- **Review 3's M2 is fixed.** The derivation at `MATH.md:725-754` holds:
  - `(K_t + a I) j = K_t j*` from the slip left;
  - `1/|w(c)|` is concave and rising;
  - Newton from `c = 0` does not pass the root.

  I re-derived it (INFERENCE), and the runs agree to rounding.
- **KT-2 and KT-3 did not change.** D-015 has item 20 (section 7).
- **The PROVISIONAL table still has exactly the two rows that ACCEPTANCE section 1 allows.**
  Fix run 5 added notes to them and no row (diff of section 1, `2a58e02..HEAD`).
- **The solver comparison criteria did not change.** `MATH.md` 8.7 gained 30 lines and lost
  none (diff). No hurdle changed.

## 3. The check scripts, re-run in a throwaway clone (step 5, part 2)

- **Clone:** `git clone` at `c9349ca` in the scratchpad (VERIFIED).
- **Docs script.** `python -I docs/phases/phase-01/check_spec_docs.py` took 4 s. Its output
  is identical to `docs/phases/phase-01/check_spec_docs.out.txt` (`diff --strip-trailing-cr`
  exit 0): 552 ok, 0 FAIL, ending "ALL TEXT CHECKS PASSED". The clone was clean afterwards.
- **Model script.** `python -I docs/spec/check_spec_math.py` ran for 1,216 s with exit 0 and
  empty stderr. Its output is identical to `docs/phases/phase-01/check_spec_math.out.txt`
  (`diff` exit 0): 228 `ok` lines, ending "ALL CHECKS PASSED". `git status --short` in the
  clone printed nothing afterwards.

## 4. The friction rule (step 2): my own script, `review4_friction.py`

**The reference.** For a `K_t`, a `j*` and an `L` with `|j*| > L`, I solve
`(K_t + a I) j = K_t j*` with `|j| = L` by 230 bisections on `a` in 60-digit `decimal`
arithmetic. I wrote the rule from the text of `MATH.md:684-702`: step 1 in closed form, four
Newton steps, no exit. It also runs in a version where every operation is rounded to `f32`.

**(a) and (b): the two ranges** (VERIFIED). I drew 2,000 box contact points:

- half the time a single box against a static body, and half the time a pair of boxes with
  one turned at random;
- half extents from 1 cm to 1 m, points on the surface, half of them corners;
- a random normal, the basis of 9.2, `L` from 1e-3 to 1e3, and `|j*| / L` from `1 + 1e-6` to
  `1e6`.

The sampled kappa ran from 1.016 to 6.809. I also drew 500 synthetic `K_t` with kappa
log-uniform from 7 to 1,000.

| range | largest angle error, double | largest angle error, f32 | largest abs(abs(j)/L - 1), double | the same, f32 | 0 steps, for scale |
|---|---|---|---|---|---|
| box points, kappa 1 to 7 (2,000) | 4.03e-14 deg | 1.41e-5 deg | 2.6e-16 | 1.4e-7 | 43.84 deg |
| kappa 7 to 1,000 (500) | 5.92e-3 deg | 5.90e-3 deg | 2.6e-16 | 1.6e-7 | 85.41 deg |

By kappa, in double precision:

| kappa from | 1 | 2 | 4 | 7 | 30 | 100 | 300 to 1,000 |
|---|---|---|---|---|---|---|---|
| largest angle error | 1.8e-14 | 2.1e-14 | 4.0e-14 | 1.2e-9 | 1.4e-5 | 3.2e-5 | 5.9e-3 |

With 500 points few land near the worst direction at kappa 1,000. With 4,000 solves at
exactly kappa 1,000, I get 1.04 degrees (m3).

**(c) No data-dependent exit, any basis, no division by zero** (VERIFIED):

- **No exit.** The text has a fixed "4 times" and "No test ends the steps early"
  (`MATH.md:693, 698`). My implementation has no exit either.
- **Any basis.** I took 3,000 random points (a box `K` turned at random, a random normal, a
  slip, a stored impulse and `L`). Each ran in the basis of 9.2 and in that basis turned by a
  random 15 to 75 degrees about `n`. 1,969 were over the limit, 1,031 inside, and 0 took
  different branches. The largest difference of the world impulse over `L` was 1.8e-15 over
  the limit and 1.6e-15 inside.
- **Divisions.** I ran 2,700 runs at the ends of the range in double precision: kappa 1 to
  1e6, `K_t` scaled 1e-12 to 1e12, `L` from 0 to 1e6, `|j*| / L` from `1 + 2^-52` to 1e30.
  - There were 0 divisions by zero and 0 non-finite results. The smallest divisor on the
    limit branch was 2.4e-36, a product scale, not a zero.
  - In f32 (kappa to 30, scale 1e-6 to 1e3, `L` from 0 to 1e4): 256 runs, 0 and 0.
- **One ulp over the limit.** The branch is "limit", `ell = 1 - 2.2e-16`, `c` after step 1
  is 5.6e-16 to 1.1e-15, and `abs(j)/L - 1` is at most 2.2e-16.
- **What the text already reports.** 9.1's "known limit" (`MATH.md:846-858`) names the two
  ends where `|j*|^2` underflows or overflows. I did not test past them.

**(d) kappa** (VERIFIED, unless marked):

- **The derivation.** For a uniform box and a point `r` with `|r_i| <= h_i`:
  - `(r x e)_x^2 <= (r_y^2 + r_z^2)(e_y^2 + e_z^2) <= (h_y^2 + h_z^2)(e_y^2 + e_z^2)`.
  - Divided by `I_x = m (h_y^2 + h_z^2) / 3`, that gives `(3/m)(e_y^2 + e_z^2)`. The sum of
    the three terms is `(3/m)(2 |e|^2) = 6/m`.
  - So `1/m <= e.K e <= 7/m`.
  - For a pair, `K_A + K_B` has its eigenvalues between `1/m_A + 1/m_B` and
    `7/m_A + 7/m_B`.
  - `K_t` is a 2x2 compression of `K`, so its kappa is at most kappa of `K` (Cauchy
    interlacing).
  - So kappa <= 7 holds for every box point on or inside the box. I re-derived this
    (INFERENCE, a proof).
- **Sampled.** 20,000 single boxes: 6.9996. 5,000 pairs: 6.9926. A hill-climb on shape and
  point (20 starts of 3,000 steps): 7.000000. Outside the box it can exceed 7 (m2).
- **Capsules: no.** The limit is 6, at a side point at the end of a long cylinder:
  - Along the tangent normal to both the axis and `r`: `1/m + (l/2)^2/(m l^2/12) + rad^2/(m rad^2/2) = 6/m`.
  - Along the axis: `-> 1/m`.
  - My sweep of length over radius from 0 to 1e4 gives 5.9993. My capsule inertia formulas
    agree with Monte Carlo to 0.3%.
- **Tetrahedra: yes, up to 16.** 8,000 random tetrahedra give 16.000, and a hill-climb gives
  16.000. The needle limit at a pyramid's apex is `1 + (3/4)^2 / (3/80) = 16`.
- **Hulls: yes, at least 16.** A tetrahedron is a hull. Frustums and oblique pyramids of 3
  to 8 sides give 15.989 at random and 16.000 hill-climbed.
  - A crude upper bound for any convex hull: a convex body lies inside the ellipsoid
    `x^T Sigma^-1 x <= n (n + 2) = 15` of its own covariance. That result is from memory,
    UNVERIFIED. With it, each rotational term is at most `15 (1 - e_i^2) / m`, so kappa <=
    31 (INFERENCE).
  - At kappa 31, five steps leave 1.6e-6 degrees (`review4_friction3.py`).
- **Compound bodies and hand-given inertia: unbounded,** as `MATH.md:809-812` says.

## 5. AT-08-03's dense sweep (step 3): my own model, `review4_incline.py`

**The model** (written from `MATH.md` 8.2, 8.4, 8.5, 9.1 to 9.3 and AT-08-03):

- One box on its four bottom corners on the static plane. The incline is gravity turned by
  the slope, at a random yaw.
- 60 Hz or 120 Hz ticks, 4 substeps, the soft row of 8.2, `CONTACT_HERTZ` 30, ratio 10,
  `LINEAR_SLOP` 2 mm, `PUSH_OUT_SPEED` 3 m/s.
- `K`, `K_t` and `K_t^-1` in the prepare step. The 9.3 sorting is two tick starts in a row;
  a new point is sorted by its slip alone.
- Per point: the normal row, then friction with `L = mu j_n`.
- Per substep: gravity, warm start, solve, move, relax with rigid rows. The separation comes
  from the **current** pose (8.4).
- The box is placed `LINEAR_SLOP` deep. A case fails if the centre moves 1 mm or more in the
  0.5 s of settling or in the 5 s after it.
- Double precision.

**The cases.** I wrote the case generator from the order's description and the draw order
of the project's `incline_band` and `incline_cases`. Its seeds give the project's 950 cases
exactly (VERIFIED: "cases equal: True; count 950"; the same check on review 3's band, seed
850).

**A known result first.** Review 3's band with fix run 4's rule: 6 of 40 fail at 60 Hz and 6
of 40 at 120 Hz in my model. Review 3 reported 6 and 6.

**The results** (VERIFIED; Appendix B, `incline.txt` and `incline_tick.txt`):

| run | 60 Hz: fail of 950 (slide away) | 120 Hz |
|---|---|---|
| the project's cases, **8.4 word for word, current poses** | **5 (2)**: C[94], D2[15], K11[32], K12[24], K13[28] | 0 |
| the same, the "shifted" row | 1 (1): K11[32] | 0 |
| the same, 8.4 row, all normal rows of a pass first and then all friction rows (sensitivity, not the spec's order) | 3 (1) | 0 |
| the project's cases, tick-start rotation and "shifted" row (the project's choices) | 11 (6): the project's 11, with its numbers | 0 |
| 950 fresh cases of the same rows (seeds 9101-9109, corner 9201-9204), 8.4 row | 3 (2): E2[12] (judged; slides 18.7 m), K9201[27], K9201[46] | 0 |
| the same fresh cases, "shifted" row | 3 (3) | 0 |
| the project's 240 corner cases, no point ever kinetic (not in 9.3) | 2 of 240, 0 slide away (1.075 and 1.388 mm in the settling) | not run |

**Are the failures exactly the NOTES group** (60 Hz; a box within 6% of the tallest allowed;
slope under 19 degrees; `tan / mu_s` above 0.86)? **Yes, in every run.** No failure lies
outside it.

- Over all runs, the failures lie in:
  - base/height at most 1.0605 of its limit (the box at least 94.3% of the tallest allowed);
  - slope at most 18.14 degrees;
  - `tan / mu_s` at least 0.8659;
  - 60 Hz only.
- My script printed "OUTSIDE" for C[94]. That comes from my own strict cut of 1.06 on the
  base/height ratio. By height, the reading of "within 6% of the tallest", C[94] is 5.7%
  below the tallest, so it is inside.
- My 5 failures with 8.4 as written are a subset of the project's 11.

**What it means** (INFERENCE):

- Both models agree that an engine built to the spec passes the stay cases at 120 Hz and
  fails a few of the tallest boxes near `tan = 0.9 mu_s` at 60 Hz.
- In three of the four readings, some failures are judged, not at the corner: C[94] and
  D2[15] with 8.4 as written, and E2[12] in the fresh cases.
- The boxes that slide away were sorted kinetic for about 328 ticks with `mu_k < tan`. With
  no point ever kinetic, none slides away.
- So the sorting of 9.3, triggered by the settling of a very tall box, is the cause of the
  slide-aways. The project's text says the same (`ACCEPTANCE.md` section 10, item 13).
- The count itself depends on the model (m1).

## 6. O-5, the 15-cube stack (step 4)

**Is `stack_run` a fair model of `MATH.md` 8 and 9?** Mostly yes. I read
`check_spec_math.py:4345-4461` (VERIFIED by reading).

- **What it has:**
  - warm start every substep; one solve pass with bias and one relax pass with rigid rows;
  - 4 substeps at 60 Hz; `LINEAR_SLOP` 2 mm;
  - `CONTACT_HERTZ` 30 and ratio 10 (or a given frequency); `PUSH_OUT_SPEED`;
  - 9.3's sorting and 9.1's rule;
  - the separation from the current poses;
  - the fixed order of 8.5 (interfaces from the ground up, then corners);
  - cubes placed touching, as KT-2 places them.
- **What it leaves out:**
  - **Sleeping.** This does not matter for the verdict: AT-09-01 must pass with sleeping off,
    and KT-2 disables it.
  - **Rebuilding the manifold, and a normal that turns with a leaning cube.** My model turns
    the normal with the lower cube and gets the same thresholds, so this does not matter.
  - **The 9.6 pass.** INFERENCE: small for a resting stack at restitution 0. NOT RUN.
  - **f32.**
  - **The 8.4 row word for word.** Its default is "shifted". Mine is 8.4 word for word, with
    the same thresholds.

**My own model** (`review4_stack.py`): n cubes of 0.5 m, density 1000, `mu` 0.6, the same
tick, 8.4's row word for word, and the normal of each interface following the lower cube. The
results (VERIFIED; the move is the largest centre move in ticks 600 to 1,599):

| n | contact frequency | move (limit 2 mm) | deepest (limit 10 mm) | the project's numbers |
|---|---|---|---|---|
| 8 | 30 Hz | 0.000 mm | 5.97 mm | 0.0000 mm, 5.9 mm |
| 10 | 30 Hz | 0.168 mm | 7.30 mm | 0.108 mm, 7.19 mm |
| 12 | 30 Hz | 18.86 mm | 8.79 mm | 15.0 mm |
| 13 | 30 Hz | falls (986 m; stopped at tick 1,332) | 382 mm | falls |
| 15 | 30 Hz | falls (899 m; stopped at tick 1,176) | 141 mm | falls, 2,531 mm, 50.4 mm |
| 15 | 30 Hz, normal fixed at +y as in `stack_run` | 2,557 mm | 51.1 mm | 2,531 mm, 50.4 mm |
| 15 | 45 Hz | 9.30 mm | 5.86 mm | 5.81 mm |
| 15 | 60 Hz | 23.92 mm | 4.41 mm | 20.43 mm |
| 19 | 60 Hz | 116.8 mm | 5.32 mm | not given |
| 20 | 60 Hz | falls (1,008 m) | 380 mm | not given |

- **Statics** (my own soft-hinge energy and an LDL^T test, written apart from the project's
  `stack_stable`). The tallest stable stack:
  - 0.5 m cubes: 9, 12, 15 and 19 at 20, 30, 45 and 60 Hz, as the project has.
  - 0.3 m cubes: 7, 10, 13 and 16.
  - 0.8 m cubes: 10, 14, 18 and 22.
  - Density cancels.
- **Longer runs** (`review4_stack2.py`; largest move per 1,000-tick window):
  - 15 cubes at 45 Hz: 9.30, 2.25, 0.34, 0.036 mm. It settles, but too slowly for the window.
  - 12 cubes at 30 Hz: 18.86, 0.18, 0.003, 0.000 mm.
  - 15 cubes at 60 Hz: 23.9, 20.5, 20.8, 20.8 mm. The top cube moves off the axis by 16.0,
    16.4, 18.3, 22.5 and 27.8 mm: it does not settle.
  - With a damping ratio of 1 in place of 10, 15 cubes at 60 Hz still move 19.5 mm.
- **Is a correct engine built to the spec expected to fail AT-09-01? Yes** (INFERENCE, from
  two independently written models and a statics estimate that agree):
  - At the default 30 Hz the 15 cubes fall.
  - AT-09-01's varied runs (n 8 to 15, side 0.3 to 0.8 m) include stacks above the stable
    height: 0.3 m cubes above 10, and 0.5 m cubes above 12.
- **What in the spec causes it:**
  1. **The soft contact of `MATH.md` 8.2 and 8.3.** Each point's stiffness is
     `m_eff w^2`. It comes from the effective mass and not from the load. So each interface
     is a hinge of stiffness `m w^2 a^2` at the ground and half that between cubes, and it
     does not grow with the weight above it. Gravity's toppling term grows with the height
     of the stack.
  2. **`CONTACT_HERTZ` = 30 Hz** (`MATH.md` section 1 and 8.6) puts the limit at 12 cubes of
     0.5 m. **`LINEAR_SLOP` per interface** adds to the sink (M1).
  3. **The fixed order of 8.5 seeds the lean** (INFERENCE). The scene is symmetric, yet
     stable stacks end with the top cube 8.5 mm (n = 8) and 12.6 mm (n = 10) off the axis.
     Nothing else in the model breaks the symmetry.
  4. **Below the limit, the 2 mm window starting at tick 600 is too early** for a stack near
     its limit: at 45 Hz the motion dies away over about 3,000 ticks.
  5. **At 60 Hz the motion does not die away.** Neither model explains this. INFERENCE: 60 Hz
     with 240 Hz substeps is `w h = pi/2`. Box2D caps the contact frequency at a quarter of
     the substep rate, which `MATH.md:464-465` also notes as UNVERIFIED. This may be an
     artefact at that edge.
- **The project's text** (item 20, `MATH.md` 8.7 scene 1) says this too, except for the
  60 Hz and 45 Hz long-run behaviour and for KT-2 (M1).

## 7. Kill tests and D-015 (step 6)

- **KT-2 and KT-3 are byte-identical across the three commits** (VERIFIED). I took the text
  from "### KT-2" to the end of KT-3 at `2a58e02` (review 3), `34a57de` (end of fix run 4)
  and HEAD: 212 lines each, `diff` exit 0 both times. **No number or pass rule changed.**
- **Section 2 outside KT-2 and KT-3 changed in three places** (VERIFIED by `diff`):
  - a header note;
  - Diff-20;
  - the closing sentence ("It can still have a gap: review 3 found one, Diff-20").
- **D-015** (`DECISIONS.md` from line 807; VERIFIED by `diff` against `2a58e02`):
  - It gained item 20, the sentence "Body settings not named here (linear and angular
    damping, speed limits) stay at the engine's defaults and are recorded."
  - It gained the line "Item 20 shows that the reading missed a sentence".
  - "nineteen" became "twenty".
- **Its claim about the sentence's origin is true.** It says the sentence "is absent at
  `b0e220a` and present at `fe78bcd`". `git show ... | grep -c` gives 0 and 1.
  `git log -S` puts it in `be11a1d` ("P01 fix: R2 and R11, grab force rule and complete
  kill-test text"), a commit of the first fix run.

## 8. Gate items (step 7)

PROVISIONAL is read as `ACCEPTANCE.md` section 1 defines it. The table still has its two rows
and no more (section 2, "Not findings").

| Item | Rating | Reason |
|---|---|---|
| G1.1 ARCHITECTURE and MATH with derivations | **CANNOT TELL** | Better than at review 3: the 9.1 derivation is now right (section 4; review 3's NOT MET rested on its M2). Minor text errors remain (m2, m3, m4). I did not re-read ARCHITECTURE.md (unchanged since review 3: not in the diff). |
| G1.2 Solver comparison plan, criteria fixed in advance | **MET** | `MATH.md` 8.7 gained 30 lines and lost none since `2a58e02` (VERIFIED by `diff`). No hurdle, value list or ranking rule changed. |
| G1.3 DETERMINISM.md | **CANNOT TELL** | Not changed in fix run 5 (VERIFIED: not in the diff). I did not re-read it. The new rule adds no state and has no data-dependent exit (section 4). |
| G1.4 NETCODE.md | **MET** (changed text only; carried from review 3) | Not changed in fix run 5 (VERIFIED). The new rule needs no new snapshot field (it is a pure function of `j_t`, `s`, `K_t` and `L`; INFERENCE from the text). |
| G1.5 FFI.md | **CANNOT TELL** | Not read. |
| G1.6 ACCEPTANCE: format, ranges, negative check | **MET in form** | The docs script passes 552 checks (VERIFIED). In substance, three tests are predicted by models to fail for an engine built to the spec: AT-08-03 at 60 Hz (O-1, recorded), AT-09-01 (O-5, recorded) and KT-2 at n = 20 (M1, **not recorded**). |
| G1.7 PROBLEMS.md mapped | **CANNOT TELL** | `ACCEPTANCE.md` section 8 is identical to `2a58e02` (VERIFIED). I did not redo the mapping. |
| G1.8 Benchmark plan; fresh-context review | **NOT MET** | This review's verdict is FAIL. I did not check BENCHMARKS.md (not changed in fix run 5). 9.1's cost is counted and its time is marked as INFERENCE, not a measurement. |
| E1 Outside gate report, no RED | **CANNOT TELL** | Only you run the report. The in-repo `check` shows no RED and NEEDS YOUR APPROVAL for `ACCEPTANCE.md`. |
| E2 Earlier tests pass | N/A | No code. Fix run 5 changed only the 11 files under `docs` (VERIFIED by `git diff --stat`). |
| E3 Criteria mapped in NOTES | **MET** | NOTES.md's "Gate criteria and evidence" and the table of the order's points (lines 32 to 80) maps each item to a command or a section. |
| E4 to E7, E9, E10 | N/A | Code phases. |
| E8 Known limits written down; README | **NOT MET** | O-1, O-4 and O-5 are written down. M1 is a known limit of a kill test that is not. README.md is unchanged (not in the diff). |
| E11 Your approval | **NOT MET** | D-018 to D-022 wait for you. D-015 says "Read the twenty differences before you lock the file". |

## 9. What I did not check

- **Documents not read in full:** BRIEF.md, ARCHITECTURE.md, DETERMINISM.md, NETCODE.md,
  FFI.md, BENCHMARKS.md, PROBLEMS.md, DECISIONS-FOR-ANDREW.md and the plain-language page. I
  did not do the G1.7 mapping.
- **`MATH.md` 6.5 and 6.10** I read only in part. So I cannot say where each body's anchor of
  a contact point lies, the premise of m2.
- **`check_spec_math.py` beyond the parts I used:**
  - sections E, F, R, S and T (review 3 and fix run 5 covered them);
  - section U, beyond U6 (`:4760-4812`) and `stack_run` and `contact_run`;
  - fix run 5's claim that m3 took out 37 checks;
  - section U, for checks that cannot fail.
- **The sub-agent's verdicts on the 89 checks of sections A to D and G to Q** are its own
  reading. I re-read lines 167, 1514, 1522, 1610, 1631, 1632, 2079 and 2093 and agree. I
  re-ran 1890 and 1948 (m4) and Python's `max()` with a NaN. The other verdicts are
  UNVERIFIED by me.
- **`check_spec_docs.py`:** I re-ran it. I did not audit its checks.
- **NOT RUN in my own models:**
  - AT-08-03's slide and tip cases, and its other start depths;
  - AT-08-04's 63 runs, AT-08-01, AT-08-10, AT-10-08 (O-4) and scene 5 (0 of 23 and 0 of
    27). The project's script reran them and matched its saved output; that is all I know.
- **The cost count of 9.1** (166 operations per pass). My count of a plain implementation has
  the same 12 divisions and 6 square roots, and 104 multiplications and 56 additions in
  place of 96 and 52. The difference is implementation detail (for example, `ell K_12`
  squared once). I did not check it further.
- **Single precision in the incline and stack models.**
- **Any outside engine,** for KT-2 or anything else.
- **Hulls other than frustums, pyramids and tetrahedra,** for kappa.

## 10. What I am least sure about

- **M1 rests on 8.3's rest depth plus one `LINEAR_SLOP` per interface.** `MATH.md`'s own
  table, the project's check G and my dynamic model agree on it: 48.76 mm for 10 cubes
  against 47.6 mm of statics, the rest being the lean.
  - An engine that reads 8.4's row differently inside the slop would rest about the same
    depth, because both readings agree below `-LINEAR_SLOP` (the project's docstring and my
    runs).
  - But an engine is not a model.
- **The 60 Hz stack motion** may be an artefact of `w h = pi/2`. That case is not the default.
- **My incline and stack models share the project's structure:** one or more bodies on four
  fixed corner points, per point the normal row and then friction. Their agreement guards
  against coding errors, not against a misreading of 8.5 that we share.
- **The convex-hull bound of 31** uses a containment result I quote from memory.

## Appendix A: my scripts, in full

All of them are in the scratchpad of this session, not in the repository. Each is listed
with its command:

- `python -I review4_friction.py 4 c`, then `... 4 ab` and `... 4 d`;
- `python -I review4_friction2.py`;
- `python -I review4_friction3.py`;
- `python -I review4_incline.py m1`;
- `python -I review4_incline.py project math84 point`, the same with `shifted point` and
  with `math84 rows`;
- `python -I review4_incline.py own math84` and `... own shifted`;
- `python -I review4_incline.py never`;
- `R4_SEP=tick python -I review4_incline.py project shifted point` and the same with
  `math84 point`;
- `python -I review4_stack.py <n>:<hertz>:<y|n> ...`;
- `python -I review4_stack2.py <n> <hertz> <ratio> <ticks>`;
- `python -I review4_kt2.py <n> <hertz>`.

The generator check (Appendix B) loads the project's script from the clone, only to compare
the cases.

### `review4_friction.py`

```python
# review4_friction.py: the reviewer's own check of MATH 9.1 as fix run 5 wrote it (review 4, part 2).
# Written from MATH.md 9.1 (lines 684-702) and from the physics, not from docs/spec/check_spec_math.py.
# Reference: the exact one-point Coulomb law solved by bisection in 60-digit decimal arithmetic.
import math, random, struct, sys
from decimal import Decimal, getcontext

getcontext().prec = 60
SEED = int(sys.argv[1]) if len(sys.argv) > 1 else 4


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]


class F:
    """A number whose every operation is rounded to IEEE binary32 (round to nearest)."""
    __slots__ = ("v",)

    def __init__(self, v): self.v = f32(float(v))
    @staticmethod
    def o(x): return x.v if isinstance(x, F) else float(x)
    def __add__(s, x): return F(s.v + F.o(x))
    __radd__ = __add__
    def __sub__(s, x): return F(s.v - F.o(x))
    def __rsub__(s, x): return F(F.o(x) - s.v)
    def __mul__(s, x): return F(s.v * F.o(x))
    __rmul__ = __mul__
    def __truediv__(s, x): return F(s.v / F.o(x))
    def __rtruediv__(s, x): return F(F.o(x) / s.v)
    def __neg__(s): return F(-s.v)
    def __le__(s, x): return s.v <= F.o(x)
    def __float__(s): return s.v


def sqrt64(x): return math.sqrt(x)
def sqrt32(x): return F(math.sqrt(x.v))


# ---------------------------------------------------------------- the rule, as MATH 9.1 writes it
def rule_91(jt, s, K, L, steps=5, sqrt=sqrt64, divisions=None):
    """K = (k11, k12, k22). Steps: c from 0 by the closed-form step 1, then steps-1 Newton steps, no exit.
    divisions: a list that receives every divisor, to see whether any is zero."""
    k11, k12, k22 = K
    def div(a, b):
        if divisions is not None:
            divisions.append(float(b))
        return a / b
    det = k11 * k22 - k12 * k12
    i11, i12, i22 = div(k22, det), div(-k12, det), div(k11, det)      # K_t^-1 (the prepare step)
    js0 = jt[0] - (i11 * s[0] + i12 * s[1])                              # j* = j_t - K_t^-1 s
    js1 = jt[1] - (i12 * s[0] + i22 * s[1])
    if js0 * js0 + js1 * js1 <= L * L:
        return (js0, js1), "stick", None
    size = sqrt(js0 * js0 + js1 * js1)
    u0, u1, ell = div(js0, size), div(js1, size), div(L, size)          # u = j*/|j*|, ell = L/|j*|
    e0, e1 = k11 * u0 + k12 * u1, k12 * u0 + k22 * u1                    # e = K_t u
    q = u0 * (i11 * u0 + i12 * u1) + u1 * (i12 * u0 + i22 * u1)          # u . K_t^-1 u
    c = div(1 - ell, q)                                                  # step 1, from c = 0
    cs = [c]
    for _ in range(steps - 1):                                           # steps 2..steps: no exit
        m11, m12, m22 = ell * k11 + c, ell * k12, ell * k22 + c
        dm = m11 * m22 - m12 * m12
        w0, w1 = div(m22 * e0 - m12 * e1, dm), div(m11 * e1 - m12 * e0, dm)   # w = (ell K_t + c I)^-1 e
        nw2 = w0 * w0 + w1 * w1
        nw = sqrt(nw2)
        y0, y1 = div(m22 * w0 - m12 * w1, dm), div(m11 * w1 - m12 * w0, dm)   # (ell K_t + c I)^-1 w
        c = c + div((nw - 1) * nw2, w0 * y0 + w1 * y1)
        cs.append(c)
    m11, m12, m22 = ell * k11 + c, ell * k12, ell * k22 + c
    dm = m11 * m22 - m12 * m12
    w0, w1 = div(m22 * e0 - m12 * e1, dm), div(m11 * e1 - m12 * e0, dm)
    nw = sqrt(w0 * w0 + w1 * w1)
    return (div(L * w0, nw), div(L * w1, nw)), "limit", cs


# ---------------------------------------------------------------- the reference: exact law, bisection in Decimal
def exact_ref(K, js, L):
    """(K + a I) j = K j*, a >= 0, |j| = L. Returns (j as Decimals, a)."""
    k11, k12, k22 = (Decimal(x) for x in K)
    j0, j1 = Decimal(js[0]), Decimal(js[1])
    LL = Decimal(L) * Decimal(L)
    p0, p1 = k11 * j0 + k12 * j1, k12 * j0 + k22 * j1
    def j_of(a):
        m11, m22 = k11 + a, k22 + a
        d = m11 * m22 - k12 * k12
        return (m22 * p0 - k12 * p1) / d, (m11 * p1 - k12 * p0) / d
    lo, hi = Decimal(0), max(k11, k22)
    while sum(x * x for x in j_of(hi)) > LL:
        hi *= 2
    for _ in range(230):
        mid = (lo + hi) / 2
        jj = j_of(mid)
        if jj[0] * jj[0] + jj[1] * jj[1] > LL:
            lo = mid
        else:
            hi = mid
    return j_of((lo + hi) / 2), (lo + hi) / 2


def angle_deg(a, b):
    """Angle between two 2-vectors, the cross and dot products taken exactly in Decimal."""
    a0, a1, b0, b1 = (x if isinstance(x, Decimal) else Decimal(float(x)) for x in (a[0], a[1], b[0], b[1]))
    cr, dt = a0 * b1 - a1 * b0, a0 * b0 + a1 * b1
    return math.degrees(math.atan2(abs(float(cr)), float(dt)))


def size_err(j, L):
    s = (Decimal(float(j[0])) ** 2 + Decimal(float(j[1])) ** 2).sqrt()
    return abs(float(s / Decimal(L) - 1))


# ---------------------------------------------------------------- bodies: point matrices
def cross(a, b): return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
def dot(a, b): return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
def unit(a): n = math.sqrt(dot(a, a)); return (a[0] / n, a[1] / n, a[2] / n)
def rand_unit(rng):
    while True:
        v = (rng.gauss(0, 1), rng.gauss(0, 1), rng.gauss(0, 1))
        if dot(v, v) > 1e-12:
            return unit(v)


def inv3(M):
    a, b, c = M[0]; d, e, f = M[1]; g, h, i = M[2]
    A, B, C = e * i - f * h, -(d * i - f * g), d * h - e * g
    det = a * A + b * B + c * C
    return ((A / det, -(b * i - c * h) / det, (b * f - c * e) / det),
            (B / det, (a * i - c * g) / det, -(a * f - c * d) / det),
            (C / det, -(a * h - b * g) / det, (a * e - b * d) / det))


def point_K(m, Iinv, r):
    """3x3 K with e.K f = e.f/m + (r x e).I^-1 (r x f) (MATH 8.1, one body)."""
    E = ((1.0, 0, 0), (0, 1.0, 0), (0, 0, 1.0))
    rx = [cross(r, e) for e in E]
    Ir = [tuple(dot(Iinv[k], rx[j]) for k in range(3)) for j in range(3)]
    return tuple(tuple((1.0 / m if i == j else 0.0) + dot(rx[i], Ir[j]) for j in range(3)) for i in range(3))


def kappa3(K):
    """Condition number of a symmetric positive definite 3x3, by Jacobi rotations."""
    a = [list(r) for r in K]
    for _ in range(60):
        off = max(abs(a[0][1]), abs(a[0][2]), abs(a[1][2]))
        if off < 1e-300:
            break
        for p, q in ((0, 1), (0, 2), (1, 2)):
            if abs(a[p][q]) < 1e-300:
                continue
            th = 0.5 * math.atan2(2 * a[p][q], a[q][q] - a[p][p])
            c, s = math.cos(th), math.sin(th)
            for k in range(3):
                akp, akq = a[k][p], a[k][q]
                a[k][p], a[k][q] = c * akp - s * akq, s * akp + c * akq
            for k in range(3):
                apk, aqk = a[p][k], a[q][k]
                a[p][k], a[q][k] = c * apk - s * aqk, s * apk + c * aqk
    ev = sorted(a[i][i] for i in range(3))
    return ev[2] / ev[0]


def basis_92(n):
    t1 = unit((n[1], -n[0], 0.0)) if abs(n[0]) >= 0.57735 else unit((0.0, n[2], -n[1]))
    return t1, cross(n, t1)


def kt_of(K, t1, t2):
    Kt1, Kt2 = tuple(dot(K[i], t1) for i in range(3)), tuple(dot(K[i], t2) for i in range(3))
    return (dot(t1, Kt1), dot(t1, Kt2), dot(t2, Kt2))


def kappa2(K):
    a, b, d = K
    tr, dd = a + d, math.sqrt((a - d) ** 2 + 4 * b * b)
    return (tr + dd) / (tr - dd)


def rand_rot(rng):
    q = [rng.gauss(0, 1) for _ in range(4)]
    n = math.sqrt(sum(x * x for x in q)); x, y, z, w = (v / n for v in q)
    return ((1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)),
            (2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)),
            (2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)))


def rotK(R, K):  # R K R^T
    RK = [[sum(R[i][k] * K[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
    return tuple(tuple(sum(RK[i][k] * R[j][k] for k in range(3)) for j in range(3)) for i in range(3))


def box_point(rng, out=0.0):
    """A random uniform box (half sides 0.01 to 1 m, density 1000), a random point on its surface (half the time a corner),
    pushed `out` metres outward along the face normal. Returns (K in box axes, the face normal)."""
    h = [10 ** rng.uniform(-2, 0) for _ in range(3)]
    m = 8 * h[0] * h[1] * h[2] * 1000.0
    I = (m / 3 * (h[1] ** 2 + h[2] ** 2), m / 3 * (h[0] ** 2 + h[2] ** 2), m / 3 * (h[0] ** 2 + h[1] ** 2))
    Iinv = ((1 / I[0], 0, 0), (0, 1 / I[1], 0), (0, 0, 1 / I[2]))
    ax = rng.randrange(3); sg = rng.choice((-1, 1))
    if rng.random() < 0.5:
        r = [rng.choice((-1, 1)) * h[k] for k in range(3)]
    else:
        r = [rng.uniform(-h[k], h[k]) for k in range(3)]
    r[ax] = sg * (h[ax] + out)
    nrm = [0.0, 0.0, 0.0]; nrm[ax] = float(sg)
    return point_K(m, Iinv, tuple(r)), tuple(nrm)


def lin_rand(rng, lo, hi): return 10 ** rng.uniform(math.log10(lo), math.log10(hi))


# ---------------------------------------------------------------- (a), (b): the two ranges
def part_ab():
    rng = random.Random(SEED)
    rows = {"box points, kappa 1 to 7 (2,000)": [], "synthetic K_t, kappa 7 to 1,000 (500)": []}
    kap_box = []
    n = 0
    while n < 2000:
        if n % 2 == 0:                                       # one box against a static body, any normal
            K, _ = box_point(rng)
        else:                                                # two boxes, B turned at random
            KA, _ = box_point(rng); KB, _ = box_point(rng)
            KB = rotK(rand_rot(rng), KB)
            K = tuple(tuple(KA[i][j] + KB[i][j] for j in range(3)) for i in range(3))
        nn = rand_unit(rng)
        t1, t2 = basis_92(nn)
        Kt = kt_of(K, t1, t2)
        kap_box.append(kappa2(Kt))
        rows["box points, kappa 1 to 7 (2,000)"].append(Kt)
        n += 1
    for _ in range(500):
        kap = lin_rand(rng, 7.0, 1000.0); th = rng.uniform(0, math.pi); f = lin_rand(rng, 1e-3, 1e3)
        c, s = math.cos(th), math.sin(th)
        rows["synthetic K_t, kappa 7 to 1,000 (500)"].append((f * (c * c + s * s / kap), f * c * s * (1 - 1 / kap), f * (s * s + c * c / kap)))
    print(f"(a)(b) box K_t sampled: kappa from {min(kap_box):.4f} to {max(kap_box):.4f}")
    for name, Ks in rows.items():
        worst = {"a64": 0.0, "s64": 0.0, "a32": 0.0, "s32": 0.0, "a0": 0.0}
        bins = {}
        mono_bad = passed = 0
        for K in Ks:
            L = lin_rand(rng, 1e-3, 1e3)
            ratio = 1.0 + (lin_rand(rng, 1e-6, 0.1) if rng.random() < 1 / 3 else lin_rand(rng, 1e-3, 1e6))
            ph = rng.uniform(0, 2 * math.pi)
            js = (L * ratio * math.cos(ph), L * ratio * math.sin(ph))
            ref, a = exact_ref(K, js, L)
            got, br, cs = rule_91(js, (0.0, 0.0), K, L)
            assert br == "limit"
            ang = angle_deg(got, ref)
            worst["a64"] = max(worst["a64"], ang); worst["s64"] = max(worst["s64"], size_err(got, L))
            worst["a0"] = max(worst["a0"], angle_deg(js, ref))
            kap = kappa2(K)
            key = (1 if kap < 2 else 2 if kap < 4 else 4 if kap <= 7.0000001 else 7 if kap < 30 else 30 if kap < 100 else 100 if kap < 300 else 300)
            bins[key] = max(bins.get(key, 0.0), ang)
            # Newton from the left: c rises and never passes the root (c_root = a * ell)
            ell = L / math.hypot(*js)
            c_root = float(a) * ell
            passed += any(c > c_root * (1 + 1e-12) + 1e-300 for c in cs)
            mono_bad += any(b < a_ * (1 - 1e-12) for a_, b in zip(cs, cs[1:]))
            # single precision
            K32 = tuple(F(x) for x in K)
            js32 = (F(js[0]), F(js[1]))
            got32, br32, _ = rule_91(js32, (F(0.0), F(0.0)), K32, F(L), sqrt=sqrt32)
            if br32 == "limit":
                ref32, _ = exact_ref(tuple(float(x) for x in K32), (float(js32[0]), float(js32[1])), float(F(L)))
                worst["a32"] = max(worst["a32"], angle_deg(got32, ref32))
                worst["s32"] = max(worst["s32"], size_err(got32, float(F(L))))
        print(f"  {name}: largest angle error {worst['a64']:.2e} deg (double), {worst['a32']:.2e} deg (single); "
              f"largest | |j|/L - 1 | {worst['s64']:.1e} (double), {worst['s32']:.1e} (single); 0 steps (L j*/|j*|) up to {worst['a0']:.2f} deg")
        print("     largest angle error (double) by kappa bin: " + ", ".join(f"[{k}..): {v:.1e}" for k, v in sorted(bins.items())))
        print(f"     samples where c fell between steps: {mono_bad}; where an iterate passed the root: {passed}")


# ---------------------------------------------------------------- (c) basis, exit, divisions
def part_c():
    rng = random.Random(SEED + 1)
    worst = 0.0; worst_inside = 0.0; n_lim = n_in = 0
    for _ in range(3000):
        K, _ = box_point(rng)
        K = rotK(rand_rot(rng), K)
        nn = rand_unit(rng)
        t1, t2 = basis_92(nn)
        th = math.radians(rng.uniform(15, 75))
        c, s = math.cos(th), math.sin(th)
        u1 = tuple(c * t1[k] + s * t2[k] for k in range(3)); u2 = cross(nn, u1)
        vel = rand_unit(rng); J = rand_unit(rng)                     # a slip velocity and a stored impulse, world
        mag_v, mag_j = lin_rand(rng, 1e-4, 10), lin_rand(rng, 1e-3, 10)
        vel = tuple(mag_v * x for x in vel); J = tuple(mag_j * x for x in J)
        L = lin_rand(rng, 1e-3, 10)
        outs = []
        for a1, a2 in ((t1, t2), (u1, u2)):
            Kt = kt_of(K, a1, a2)
            got, br, _ = rule_91((dot(J, a1), dot(J, a2)), (dot(vel, a1), dot(vel, a2)), Kt, L)
            outs.append((tuple(got[0] * a1[k] + got[1] * a2[k] for k in range(3)), br))
        d = math.sqrt(dot(*(tuple(outs[0][0][k] - outs[1][0][k] for k in range(3)),) * 2))
        scale = max(L, math.sqrt(dot(outs[0][0], outs[0][0])))
        if outs[0][1] == "limit" and outs[1][1] == "limit":
            n_lim += 1; worst = max(worst, d / scale)
        elif outs[0][1] == outs[1][1] == "stick":
            n_in += 1; worst_inside = max(worst_inside, d / scale)
    print(f"(c) basis: 3,000 points, the basis of 9.2 against it turned by 15 to 75 deg about n: {n_lim} over the limit, {n_in} inside, "
          f"{3000 - n_lim - n_in} took different branches; largest world difference / L: over {worst:.1e}, inside {worst_inside:.1e}")
    # divisions: is any divisor zero or not finite, at the ends of the range?
    smallest = math.inf; bad = 0; cases = 0; nonfinite = 0
    for kap in (1.0, 2.2, 7.0, 1e3, 1e6):
        for f in (1e-12, 1e-6, 1.0, 1e6, 1e12):
            for L in (0.0, 1e-300, 1e-30, 1e-6, 1.0, 1e6):
                for ratio in (1.0 + 2 ** -52, 1.0 + 1e-12, 1.0 + 1e-6, 2.0, 1e6, 1e30):
                    for th in (0.0, 0.3, 1.2):
                        c, s = math.cos(th), math.sin(th)
                        K = (f * (c * c + s * s / kap), f * c * s * (1 - 1 / kap), f * (s * s + c * c / kap))
                        L_ = L if L > 0 else 0.0
                        mag = (L_ if L_ > 0 else 1.0) * ratio
                        js = (mag * 0.6, mag * 0.8)
                        divs = []
                        try:
                            got, br, _ = rule_91(js, (0.0, 0.0), K, L_, divisions=divs)
                            cases += 1
                            nonfinite += not (math.isfinite(got[0]) and math.isfinite(got[1]))
                            if br == "limit":
                                smallest = min(smallest, min(abs(x) for x in divs))
                        except ZeroDivisionError:
                            bad += 1
    print(f"    divisions at the ends of the range (double; kappa 1 to 1e6, K_t scale 1e-12 to 1e12, L 0 to 1e6, |j*|/L from 1 + 2^-52 to 1e30): "
          f"{cases} runs, {bad} divisions by zero, {nonfinite} non-finite results; smallest |divisor| on the limit branch {smallest:.1e}")
    # single precision at the ends of the physical range
    bad32 = nf32 = cases32 = 0
    for kap in (1.0, 2.2, 7.0, 30.0):
        for f in (1e-6, 1e-3, 1.0, 1e3):
            for L in (0.0, 1e-6, 1.0, 1e4):
                for ratio in (1.0 + 2 ** -22, 1.0 + 1e-6, 2.0, 1e6):
                    c, s = math.cos(0.7), math.sin(0.7)
                    K = tuple(F(x) for x in (f * (c * c + s * s / kap), f * c * s * (1 - 1 / kap), f * (s * s + c * c / kap)))
                    mag = (L if L > 0 else 1.0) * ratio
                    try:
                        got, br, _ = rule_91((F(mag * 0.6), F(mag * 0.8)), (F(0.0), F(0.0)), K, F(L), sqrt=sqrt32)
                        cases32 += 1
                        nf32 += not (math.isfinite(float(got[0])) and math.isfinite(float(got[1])))
                    except ZeroDivisionError:
                        bad32 += 1
    print(f"    the same in single precision (kappa to 30, K_t scale 1e-6 to 1e3, L 0 to 1e4): {cases32} runs, {bad32} divisions by zero, {nf32} non-finite")
    # a direct look: what the rule does when ell rounds to 1 or above it
    K = (4.0, -1.5, 4.0)
    for L in (1.0, 3.0, 7.0):
        for js in ((L * (1 + 2 ** -52), 0.0), (L * 0.6 * (1 + 2 ** -52), L * 0.8 * (1 + 2 ** -52))):
            got, br, cs = rule_91(js, (0.0, 0.0), K, L)
            ell = L / math.sqrt(js[0] ** 2 + js[1] ** 2)
            print(f"    |j*| one ulp above L = {L}: branch {br}, ell = 1 - {1 - ell:.1e}, c after step 1 = {cs[0] if cs else None}, |j|/L - 1 = {math.hypot(*got) / L - 1:.1e}")


# ---------------------------------------------------------------- (d) the bound of 7, and other shapes
def cap_props(rad, cyl):
    """Uniform capsule, radius rad, cylinder length cyl along z. Returns (mass, I_perp, I_axial) at the centre, density 1."""
    mc = math.pi * rad * rad * cyl
    mh = 2.0 / 3.0 * math.pi * rad ** 3                     # one hemisphere
    I_ax = mc * rad * rad / 2 + 2 * (2.0 / 5.0) * mh * rad * rad
    d = cyl / 2 + 3 * rad / 8                                # hemisphere centroid from the capsule centre
    I_h_own = (2.0 / 5.0) * mh * rad * rad - mh * (3 * rad / 8) ** 2
    I_perp = mc * (rad * rad / 4 + cyl * cyl / 12) + 2 * (I_h_own + mh * d * d)
    return mc + 2 * mh, I_perp, I_ax


def cap_check_mc(rad, cyl, n=400000, seed=9):
    """Monte Carlo of cap_props, to check the formulas."""
    rng = random.Random(seed)
    zr = cyl / 2 + rad
    s = cnt = sxx = szz = 0
    for _ in range(n):
        x, y, z = rng.uniform(-rad, rad), rng.uniform(-rad, rad), rng.uniform(-zr, zr)
        zc = max(-cyl / 2, min(cyl / 2, z))
        if x * x + y * y + (z - zc) ** 2 <= rad * rad:
            cnt += 1; sxx += y * y + z * z; szz += x * x + y * y
    vol = (2 * rad) ** 2 * 2 * zr * cnt / n
    return vol, sxx / cnt * vol, szz / cnt * vol


def tet_props(vs):
    """Uniform tetrahedron: (mass, centroid, inertia tensor about the centroid), density 1."""
    v0 = vs[0]
    a, b, c = (tuple(v[k] - v0[k] for k in range(3)) for v in vs[1:])
    V = abs(dot(a, cross(b, c))) / 6.0
    cen = tuple(sum(v[k] for v in vs) / 4 for k in range(3))
    rel = [tuple(v[k] - cen[k] for k in range(3)) for v in vs]
    s = tuple(sum(r[k] for r in rel) for k in range(3))        # zero
    C = [[V / 20.0 * (sum(r[i] * r[j] for r in rel) + s[i] * s[j]) for j in range(3)] for i in range(3)]
    tr = C[0][0] + C[1][1] + C[2][2]
    I = tuple(tuple((tr if i == j else 0.0) - C[i][j] for j in range(3)) for i in range(3))
    return V, cen, I


def tet_kappa(vs):
    m, cen, I = tet_props(vs)
    if m < 1e-12:
        return 0.0
    Iinv = inv3(I)
    return max(kappa3(point_K(m, Iinv, tuple(v[k] - cen[k] for k in range(3)))) for v in vs)


def frustum_props(base, top, H):
    """Hull of a convex polygon `base` at z = 0 and the polygon `top` at z = H (top = scaled, shifted base), as tetrahedra
    from an inner point. Returns (mass, centroid, inertia about the centroid, vertices)."""
    verts = [(x, y, 0.0) for x, y in base] + [(x, y, H) for x, y in top]
    nb = len(base)
    inner = tuple(sum(v[k] for v in verts) / len(verts) for k in range(3))
    faces = [[(i, 0) for i in range(nb)], [(i, 1) for i in range(nb)]]
    tets = []
    def P(i, lvl): return verts[i + nb * lvl]
    for i in range(1, nb - 1):
        tets.append((inner, P(0, 0), P(i, 0), P(i + 1, 0)))
        tets.append((inner, P(0, 1), P(i, 1), P(i + 1, 1)))
    for i in range(nb):
        j = (i + 1) % nb
        tets.append((inner, P(i, 0), P(j, 0), P(j, 1)))
        tets.append((inner, P(i, 0), P(j, 1), P(i, 1)))
    M = 0.0; S1 = [0.0] * 3; S2 = [[0.0] * 3 for _ in range(3)]
    for t in tets:
        a, b, c = (tuple(v[k] - t[0][k] for k in range(3)) for v in t[1:])
        V = abs(dot(a, cross(b, c))) / 6.0
        if V == 0:
            continue
        s = tuple(sum(v[k] for v in t) for k in range(3))
        M += V
        for k in range(3):
            S1[k] += V * s[k] / 4
        for i in range(3):
            for j in range(3):
                S2[i][j] += V / 20.0 * (sum(v[i] * v[j] for v in t) + s[i] * s[j])
    cen = tuple(S1[k] / M for k in range(3))
    C = [[S2[i][j] - M * cen[i] * cen[j] for j in range(3)] for i in range(3)]
    tr = C[0][0] + C[1][1] + C[2][2]
    I = tuple(tuple((tr if i == j else 0.0) - C[i][j] for j in range(3)) for i in range(3))
    return M, cen, I, verts


def part_d():
    rng = random.Random(SEED + 2)
    # boxes: the bound, sampled, single and two-box; and with the point outside the box (speculative or deep points)
    top = 0.0
    for _ in range(20000):
        K, _ = box_point(rng)
        top = max(top, kappa3(K))
    top2 = 0.0
    for _ in range(5000):
        KA, _ = box_point(rng); KB, _ = box_point(rng)
        KB = rotK(rand_rot(rng), KB)
        top2 = max(top2, kappa3(tuple(tuple(KA[i][j] + KB[i][j] for j in range(3)) for i in range(3))))
    print(f"(d) boxes, any normal (kappa of the 3x3 K is the most any K_t of it can have): one box 20,000 points: {top:.4f}; two boxes 5,000: {top2:.4f}")
    # adversarial: hill-climb on the box shape and the point to push kappa up
    best = 0.0
    for start in range(20):
        h = [10 ** rng.uniform(-2, 0) for _ in range(3)]
        f = [rng.uniform(-1, 1) for _ in range(3)]
        def val(h, f):
            m = 8 * h[0] * h[1] * h[2]
            I = (m / 3 * (h[1] ** 2 + h[2] ** 2), m / 3 * (h[0] ** 2 + h[2] ** 2), m / 3 * (h[0] ** 2 + h[1] ** 2))
            r = tuple(max(-1, min(1, f[k])) * h[k] for k in range(3))
            return kappa3(point_K(m, ((1 / I[0], 0, 0), (0, 1 / I[1], 0), (0, 0, 1 / I[2])), r))
        cur = val(h, f)
        for it in range(3000):
            h2 = [max(1e-4, x * math.exp(rng.gauss(0, 0.1))) for x in h]
            f2 = [max(-1, min(1, x + rng.gauss(0, 0.05))) for x in f]
            v = val(h2, f2)
            if v > cur:
                h, f, cur = h2, f2, v
        best = max(best, cur)
    print(f"    boxes, hill-climbing shape and point (20 starts x 3,000 steps): largest kappa {best:.6f} (the bound is 7)")
    # points outside the box: the spec keeps a speculative point up to SPECULATIVE_MARGIN = 20 mm from the reference face
    # (MATH 6.5) and stores one point relative to both centres (6.10); a deep point lies inside.
    for out in (0.002, 0.010, 0.020):
        for side in (0.05, 0.2, 1.0):
            worst = 0.0
            for _ in range(3000):
                h = [side / 2 * rng.uniform(0.2, 1.0) for _ in range(3)]
                m = 8 * h[0] * h[1] * h[2] * 1000.0
                I = (m / 3 * (h[1] ** 2 + h[2] ** 2), m / 3 * (h[0] ** 2 + h[2] ** 2), m / 3 * (h[0] ** 2 + h[1] ** 2))
                ax = rng.randrange(3)
                r = [rng.choice((-1, 1)) * h[k] for k in range(3)]
                r[ax] += math.copysign(out, r[ax])
                worst = max(worst, kappa3(point_K(m, ((1 / I[0], 0, 0), (0, 1 / I[1], 0), (0, 0, 1 / I[2])), tuple(r))))
            print(f"    a box corner {1000 * out:4.0f} mm outside the face, boxes with sides {side / 5:.2f} to {side:.2f} m: largest kappa {worst:.3f}")
    # capsules
    for rad, cyl in ((0.1, 0.4), (0.05, 2.0)):
        m, Ip, Ia = cap_props(rad, cyl); mm, Ipm, Iam = cap_check_mc(rad, cyl)
        print(f"    capsule formulas against Monte Carlo (rad {rad}, cyl {cyl}): mass {m:.5f}/{mm:.5f}, I_perp {Ip:.4e}/{Ipm:.4e}, I_axial {Ia:.4e}/{Iam:.4e}")
    best_any = best_true = 0.0; arg = None
    for aspect in [0.0] + [10 ** (k / 20) for k in range(-40, 81)]:
        rad = 1.0; cyl = aspect * rad
        m, Ip, Ia = cap_props(rad, cyl)
        Iinv = ((1 / Ip, 0, 0), (0, 1 / Ip, 0), (0, 0, 1 / Ia))
        pts = []
        for z in [cyl / 2 * k / 20 for k in range(21)]:
            pts.append(((rad, 0.0, z), (1.0, 0.0, 0.0)))
        for ang in [math.pi / 2 * k / 30 for k in range(31)]:
            nrm = (math.cos(ang), 0.0, math.sin(ang))
            pts.append(((rad * nrm[0], 0.0, cyl / 2 + rad * nrm[2]), nrm))
        for r, nrm in pts:
            K = point_K(m, Iinv, r)
            ka = kappa3(K)
            t1, t2 = basis_92(nrm)
            kt = kappa2(kt_of(K, t1, t2))
            if ka > best_any:
                best_any, arg = ka, (aspect, r)
            best_true = max(best_true, kt)
    print(f"    capsules (cylinder length / radius 0 to 1e4, points on the side and the caps): largest kappa of K {best_any:.4f} "
          f"(at length/radius {arg[0]:.3g}); of K_t with the surface normal {best_true:.4f}")
    # tetrahedra: random, then hill-climbing
    best_r = 0.0
    for _ in range(8000):
        sc = [10 ** rng.uniform(-2, 0) for _ in range(3)]
        vs = [tuple(rng.uniform(-1, 1) * sc[k] for k in range(3)) for _ in range(4)]
        best_r = max(best_r, tet_kappa(vs))
    best_h = 0.0
    for start in range(12):
        vs = [rand_unit(rng) for _ in range(4)]
        cur = tet_kappa(vs)
        step = 0.2
        for it in range(2500):
            vs2 = [tuple(v[k] + rng.gauss(0, step) for k in range(3)) for v in vs]
            v2 = tet_kappa(vs2)
            if v2 > cur:
                vs, cur = vs2, v2
            if it % 500 == 499:
                step *= 0.5
        best_h = max(best_h, cur)
    # the needle limit, analytically: apex of a pyramid of height H: axial variance 3 H^2 / 80, apex 3H/4 from the centroid
    print(f"    tetrahedra: 8,000 random {best_r:.3f}; hill-climbing (12 starts) {best_h:.3f}; the needle limit at the apex is 1 + (3/4)^2 / (3/80) = {1 + (0.75 ** 2) / (3 / 80):.1f}")
    # hulls: frustums and oblique pyramids (hull of two parallel similar polygons), random and hill-climbed
    def hull_kappa(params):
        nb, rad_b, scale, ox, oy, H, sx = params
        base = [(sx * rad_b * math.cos(2 * math.pi * i / nb), rad_b * math.sin(2 * math.pi * i / nb)) for i in range(nb)]
        topp = [(scale * x + ox, scale * y + oy) for x, y in base]
        if scale < 1e-6:
            return 0.0
        M, cen, I, verts = frustum_props(base, topp, H)
        if M < 1e-12:
            return 0.0
        Iinv = inv3(I)
        return max(kappa3(point_K(M, Iinv, tuple(v[k] - cen[k] for k in range(3)))) for v in verts)
    best_f = 0.0; argf = None
    for _ in range(3000):
        p = (rng.choice((3, 4, 5, 6, 8)), 1.0, lin_rand(rng, 1e-3, 1.0), rng.uniform(-3, 3), rng.uniform(-3, 3), lin_rand(rng, 0.01, 100), lin_rand(rng, 0.01, 1.0))
        v = hull_kappa(p)
        if v > best_f:
            best_f, argf = v, p
    p = list(argf); cur = best_f
    for it in range(3000):
        q = list(p)
        q[2] = max(1e-6, min(1.0, q[2] * math.exp(rng.gauss(0, 0.2)))); q[3] += rng.gauss(0, 0.3); q[4] += rng.gauss(0, 0.3)
        q[5] = max(1e-3, q[5] * math.exp(rng.gauss(0, 0.2))); q[6] = max(1e-3, min(1.0, q[6] * math.exp(rng.gauss(0, 0.2))))
        v = hull_kappa(tuple(q))
        if v > cur:
            p, cur = q, v
    print(f"    hulls (frustums and oblique pyramids of 3 to 8 sides): random 3,000 {best_f:.3f}; hill-climbed {cur:.3f} "
          f"(top/base scale {p[2]:.2e}, offset ({p[3]:.2f}, {p[4]:.2f}), height {p[5]:.3g}, base stretch {p[6]:.3g})")


if __name__ == "__main__":
    which = sys.argv[2] if len(sys.argv) > 2 else "abcd"
    if "a" in which or "b" in which:
        part_ab()
    if "c" in which:
        part_c()
    if "d" in which:
        part_d()
```

### `review4_friction2.py`

```python
# review4_friction2.py: two follow-ups to review4_friction.py (review 4, part 2).
# (1) monotone convergence of c, with a tolerance on the scale of the matrix ell K_t + c I (rounding of c is absolute
#     on that scale, so a relative test on a small c flags rounding);
# (2) the table of MATH 9.1, the five-step column, rerun with the table's own sampling (4,000 per kappa).
import math, random, sys
sys.path.insert(0, ".")
from review4_friction import rule_91, exact_ref, angle_deg, kappa2, lin_rand, box_point, rand_unit, basis_92, kt_of, rotK, rand_rot

rng = random.Random(41)
fall = passed = 0; worst_fall = worst_pass = 0.0; N = 0
for i in range(4000):
    if i % 2 == 0:
        K, _ = box_point(rng)
    else:
        KA, _ = box_point(rng); KB, _ = box_point(rng); KB = rotK(rand_rot(rng), KB)
        K = tuple(tuple(KA[a][b] + KB[a][b] for b in range(3)) for a in range(3))
    t1, t2 = basis_92(rand_unit(rng))
    Kt = kt_of(K, t1, t2)
    L = lin_rand(rng, 1e-3, 1e3)
    ratio = 1.0 + (lin_rand(rng, 1e-6, 0.1) if rng.random() < 1 / 3 else lin_rand(rng, 1e-3, 1e6))
    ph = rng.uniform(0, 2 * math.pi)
    js = (L * ratio * math.cos(ph), L * ratio * math.sin(ph))
    _, a = exact_ref(Kt, js, L)
    got, br, cs = rule_91(js, (0.0, 0.0), Kt, L)
    ell = L / math.hypot(*js)
    scale = ell * (Kt[0] + Kt[2]) + cs[-1]                  # the size of the diagonal of ell K_t + c I
    c_root = float(a) * ell
    N += 1
    for c0, c1 in zip(cs, cs[1:]):
        if c1 < c0:
            worst_fall = max(worst_fall, (c0 - c1) / scale)
    for c in cs:
        if c > c_root:
            worst_pass = max(worst_pass, (c - c_root) / scale)
    fall += any(c1 < c0 - 1e-13 * scale for c0, c1 in zip(cs, cs[1:]))
    passed += any(c > c_root + 1e-13 * scale for c in cs)
print(f"(1) {N} box points (kappa <= 7): c fell by more than 1e-13 of the matrix scale in {fall}; passed the root by more than that in {passed}; "
      f"largest fall {worst_fall:.1e}, largest overshoot {worst_pass:.1e} of the matrix scale (double precision has 1.1e-16)")

# (2) the table: kappa fixed, any turn, K_t scale 1e-3..1e3, L 1e-3..1e3, |j*|/L = 1 + 10^U(-3, 6), any direction
print("(2) MATH 9.1's table, five-step column, rerun with its sampling (4,000 solves per row; reference: bisection in 60 digits)")
for kap, doc in ((7.0, "rounding"), (16.0, "6.8e-10"), (30.0, "9.7e-7"), (100.0, "4.0e-3"), (1000.0, "0.979"), (1e4, "4.29"), (1e6, "5.89")):
    r2 = random.Random(int(kap) + 3)
    worst = 0.0; worst0 = 0.0; arg = None
    for _ in range(4000):
        th = r2.uniform(0, math.pi); f = 10 ** r2.uniform(-3, 3)
        c, s = math.cos(th), math.sin(th)
        Kt = (f * (c * c + s * s / kap), f * c * s * (1 - 1 / kap), f * (s * s + c * c / kap))
        L = 10 ** r2.uniform(-3, 3)
        ratio = 1.0 + 10 ** r2.uniform(-3, 6); ph = r2.uniform(0, 2 * math.pi)
        js = (L * ratio * math.cos(ph), L * ratio * math.sin(ph))
        ref, _ = exact_ref(Kt, js, L)
        got, _, _ = rule_91(js, (0.0, 0.0), Kt, L)
        ang = angle_deg(got, ref)
        if ang > worst:
            worst, arg = ang, ratio
        worst0 = max(worst0, angle_deg(js, ref))
    print(f"    kappa {kap:<9g}: 5 steps {worst:.2e} deg (MATH 9.1 says {doc}; worst at |j*|/L = {arg:.3g}); 0 steps {worst0:.1f} deg")
```

### `review4_friction3.py`

```python
# review4_friction3.py: the five-step error at the condition numbers found for box points outside the box (review 4, 2(d)),
# with the sampling of MATH 9.1's table (4,000 solves per row; reference: bisection in 60 digits).
import math, random, sys
sys.path.insert(0, ".")
from review4_friction import rule_91, exact_ref, angle_deg
for kap in (8.2, 18.3, 31.0, 41.5):
    r2 = random.Random(int(kap * 10) + 7); worst = 0.0
    for _ in range(4000):
        th = r2.uniform(0, math.pi); f = 10 ** r2.uniform(-3, 3); c, s = math.cos(th), math.sin(th)
        Kt = (f * (c * c + s * s / kap), f * c * s * (1 - 1 / kap), f * (s * s + c * c / kap))
        L = 10 ** r2.uniform(-3, 3); ratio = 1.0 + 10 ** r2.uniform(-3, 6); ph = r2.uniform(0, 2 * math.pi)
        js = (L * ratio * math.cos(ph), L * ratio * math.sin(ph))
        ref, _ = exact_ref(Kt, js, L); got, _, _ = rule_91(js, (0.0, 0.0), Kt, L)
        worst = max(worst, angle_deg(got, ref))
    print(f"kappa {kap:5.1f}: five steps leave at most {worst:.1e} degrees (double, 4,000 solves)")
```

### `review4_incline.py`

```python
# review4_incline.py: the reviewer's own model of AT-08-03's stay cases (review 4, part 3).
# Written from MATH.md 8.2, 8.4, 8.5, 9.1, 9.2, 9.3 and ACCEPTANCE.md AT-08-03, not from check_spec_math.py.
# One box on its four bottom corners against the static plane y = 0; the incline is the gravity vector turned
# (the same physics as a turned plane). Double precision. Not an engine.
#
# Where this model differs from the project's contact_run on purpose (both are readings of the spec):
#  - the separation of 8.4 uses the CURRENT rotation of the anchor in every substep (8.4: "recomputed from the
#    current poses"); the project's model rotates the anchor by the tick-start rotation;
#  - the normal row is MATH 8.4 word for word by default (rigid speculative only for s > 0, soft for s <= 0 with
#    bias_rate (s + LINEAR_SLOP)); the project's default is its "shifted" reading. Both are run.
# What it shares with the project's model, because the spec says so or leaves no other reading: the four corners as the
# manifold; K, K_t and K_t^-1 per point in the prepare step from the tick-start pose; per point the normal row and then
# friction with L = mu j_n "as the normal row just left it"; warm start each substep; relax pass with rigid rows, and
# the speculative term kept there (Box2D's way; 8.5 says "no bias", see the report).
import math, random, sys, os, time
from multiprocessing import Pool

G = 9.81
SLOP, HERTZ, ZETA, PUSH, SFS = 0.002, 30.0, 10.0, 3.0, 0.01     # MATH 1
NSUB, NEWTON = 4, 5                                              # MATH 8.6, 9.1
SEP = os.environ.get("R4_SEP", "current")                        # "current": 8.4's current poses; "tick": tick-start rotation


def soft(hertz, zeta, h):                                        # MATH 8.2
    w = 2.0 * math.pi * hertz
    a1 = 2.0 * zeta + h * w
    a2 = h * w * a1
    a3 = 1.0 / (1.0 + a2)
    return w / a1, a2 * a3, a3


def fric_spec(jt0, jt1, s0, s1, k11, k12, k22, i11, i12, i22, L, kin):
    """MATH 9.1 from fix run 5: inside the limit j*; over it the exact one-point law by 5 Newton steps."""
    js0 = jt0 - (i11 * s0 + i12 * s1)
    js1 = jt1 - (i12 * s0 + i22 * s1)
    n2 = js0 * js0 + js1 * js1
    if n2 <= L * L:
        return js0, js1
    size = math.sqrt(n2)
    u0, u1, ell = js0 / size, js1 / size, L / size
    e0, e1 = k11 * u0 + k12 * u1, k12 * u0 + k22 * u1
    c = (1.0 - ell) / (u0 * (i11 * u0 + i12 * u1) + u1 * (i12 * u0 + i22 * u1))
    a11, a12, a22 = ell * k11, ell * k12, ell * k22
    for _ in range(NEWTON - 1):
        m11, m22 = a11 + c, a22 + c
        dm = m11 * m22 - a12 * a12
        w0, w1 = (m22 * e0 - a12 * e1) / dm, (m11 * e1 - a12 * e0) / dm
        nw2 = w0 * w0 + w1 * w1
        y0, y1 = (m22 * w0 - a12 * w1) / dm, (m11 * w1 - a12 * w0) / dm
        c += (math.sqrt(nw2) - 1.0) * nw2 / (w0 * y0 + w1 * y1)
    m11, m22 = a11 + c, a22 + c
    dm = m11 * m22 - a12 * a12
    w0, w1 = (m22 * e0 - a12 * e1) / dm, (m11 * e1 - a12 * e0) / dm
    g = L / math.sqrt(w0 * w0 + w1 * w1)
    return g * w0, g * w1


def fric_run4(jt0, jt1, s0, s1, k11, k12, k22, i11, i12, i22, L, kin):
    """MATH 9.1 as fix runs 2 to 4 had it (three branches), to check this model against review 3's M1."""
    js0 = jt0 - (i11 * s0 + i12 * s1)
    js1 = jt1 - (i12 * s0 + i22 * s1)
    n2 = js0 * js0 + js1 * js1
    if n2 <= L * L:
        return js0, js1
    slip = math.hypot(s0, s1)
    if kin and slip > SFS:
        return -L * s0 / slip, -L * s1 / slip
    size = math.sqrt(n2)
    return L * js0 / size, L * js1 / size


def qmat(q):
    x, y, z, w = q
    return ((1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)),
            (2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)),
            (2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)))


def qstep(q, w, h):
    """q <- exp(w h) q, w in world axes, then normalised."""
    ang = math.sqrt(w[0] ** 2 + w[1] ** 2 + w[2] ** 2) * h
    if ang < 1e-300:
        return q
    s = math.sin(ang / 2) / (ang / h)
    a = (w[0] * s, w[1] * s, w[2] * s, math.cos(ang / 2))
    bx, by, bz, bw = q
    ax, ay, az, aw = a
    r = (aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
         aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz)
    n = math.sqrt(sum(c * c for c in r))
    return tuple(c / n for c in r)


def run_case(case, hz, row="math84", order="point", rule="spec", sorting=2, settle=0.5, hold=5.0):
    """AT-08-03 stay case. Returns (largest move from the placing during the settling, largest move from the end of the
    settling during the hold, speed at the end, ticks in which any point was kinetic)."""
    _, th, mu_s, mu_k, half, yaw = case
    fric = fric_spec if rule == "spec" else fric_run4
    hx, hy, hzz = half
    m = 8.0 * hx * hy * hzz * 1000.0
    Ib = (m / 3 * (hy * hy + hzz * hzz), m / 3 * (hx * hx + hzz * hzz), m / 3 * (hx * hx + hy * hy))
    gv = (G * math.sin(th) * math.cos(yaw), -G * math.cos(th), G * math.sin(th) * math.sin(yaw))
    anchors = [(sx * hx, -hy, sz * hzz) for sx in (-1.0, 1.0) for sz in (-1.0, 1.0)]
    x = [0.0, hy - SLOP, 0.0]                                    # LINEAR_SLOP deep, base parallel, at rest
    q = (0.0, 0.0, 0.0, 1.0)
    v = [0.0, 0.0, 0.0]
    w = [0.0, 0.0, 0.0]
    h = 1.0 / hz / NSUB
    brate, mscale, iscale = soft(HERTZ, ZETA, h)
    # n = +y; MATH 9.2: |n.x| < 0.57735, so t1 = normalize(0, n.z, -n.y) = (0, 0, -1), t2 = n x t1 = (-1, 0, 0)
    jn = [0.0] * 4
    Jw = [(0.0, 0.0, 0.0)] * 4                                   # stored friction impulse, a world vector (9.2)
    slipped = [None] * 4                                         # 9.3's flag; None: the point is new
    n_set, n_hold = int(round(settle * hz)), int(round(hold * hz))
    places = [tuple(x)]
    kin_ticks = 0
    for tick in range(n_set + n_hold):
        R = qmat(q)
        # world inverse inertia R diag(1/I) R^T, for this tick (prepare)
        Ii = [[sum(R[i][k] * R[j][k] / Ib[k] for k in range(3)) for j in range(3)] for i in range(3)]
        arms, pre, mus, kins = [], [], [], []
        for a in anchors:
            r = (R[0][0] * a[0] + R[0][1] * a[1] + R[0][2] * a[2], R[1][0] * a[0] + R[1][1] * a[1] + R[1][2] * a[2],
                 R[2][0] * a[0] + R[2][1] * a[1] + R[2][2] * a[2])
            arms.append(r)
            # r x e for e = n (0,1,0), t1 (0,0,-1), t2 (-1,0,0)
            rn = (-r[2], 0.0, r[0])
            r1 = (-r[1], r[0], 0.0)
            r2 = (0.0, -r[2], r[1])
            def kk(p, s_):
                return sum(p[i] * sum(Ii[i][j] * s_[j] for j in range(3)) for i in range(3))
            kn = 1.0 / m + kk(rn, rn)
            k11, k12, k22 = 1.0 / m + kk(r1, r1), kk(r1, r2), 1.0 / m + kk(r2, r2)
            det = k11 * k22 - k12 * k12
            pre.append((kn, k11, k12, k22, k22 / det, -k12 / det, k11 / det, rn, r1, r2))
        for i, r in enumerate(arms):                              # MATH 9.3, once per tick from the state
            vp = (v[0] + w[1] * r[2] - w[2] * r[1], v[1] + w[2] * r[0] - w[0] * r[2], v[2] + w[0] * r[1] - w[1] * r[0])
            above = math.hypot(vp[0], vp[2]) > SFS
            if sorting == 2:
                kin = above and (slipped[i] is None or slipped[i])
            elif sorting == "never":
                kin = False
            else:
                kin = above
            slipped[i] = above
            kins.append(kin)
            mus.append(mu_k if kin else mu_s)
        kin_ticks += any(kins)
        jt = [(-J[2], -J[0]) for J in Jw]                         # project on t1 = -z, t2 = -x

        def apply(i, P):
            r = arms[i]
            v[0] += P[0] / m; v[1] += P[1] / m; v[2] += P[2] / m
            tq = (r[1] * P[2] - r[2] * P[1], r[2] * P[0] - r[0] * P[2], r[0] * P[1] - r[1] * P[0])
            for a_ in range(3):
                w[a_] += Ii[a_][0] * tq[0] + Ii[a_][1] * tq[1] + Ii[a_][2] * tq[2]

        def seps():
            Rc = qmat(q) if SEP == "current" else R               # R4_SEP=tick: the tick-start rotation (the project's model)
            return [x[1] + Rc[1][0] * a[0] + Rc[1][1] * a[1] + Rc[1][2] * a[2] for a in anchors]

        def normal(i, s, bias):
            kn = pre[i][0]
            r = arms[i]
            vn = v[1] + w[2] * r[0] - w[0] * r[2]
            if row == "math84":
                if s > 0.0:
                    dj = -(vn + s / h) / kn                       # speculative, rigid (kept in the relax pass)
                elif bias:
                    dj = -mscale / kn * (vn + max(brate * (s + SLOP), -PUSH)) - iscale * jn[i]
                else:
                    dj = -vn / kn
            else:                                                # the project's "shifted" reading
                sp = s + SLOP
                if sp > 0.0:
                    dj = -(vn + sp / h) / kn
                elif bias:
                    dj = -mscale / kn * (vn + max(brate * sp, -PUSH)) - iscale * jn[i]
                else:
                    dj = -vn / kn
            new = max(jn[i] + dj, 0.0)
            apply(i, (0.0, new - jn[i], 0.0))
            jn[i] = new

        def friction(i):
            r = arms[i]
            vx = v[0] + w[1] * r[2] - w[2] * r[1]
            vz = v[2] + w[0] * r[1] - w[1] * r[0]
            _, k11, k12, k22, i11, i12, i22 = pre[i][:7]
            n0, n1 = fric(jt[i][0], jt[i][1], -vz, -vx, k11, k12, k22, i11, i12, i22, mus[i] * jn[i], kins[i])
            d0, d1 = n0 - jt[i][0], n1 - jt[i][1]
            apply(i, (-d1, 0.0, -d0))                             # d0 t1 + d1 t2
            jt[i] = (n0, n1)

        def solve(bias):
            s = seps()
            if order == "point":
                for i in range(4):
                    normal(i, s[i], bias)
                    friction(i)
            else:
                for i in range(4):
                    normal(i, s[i], bias)
                for i in range(4):
                    friction(i)

        for _ in range(NSUB):
            v[0] += gv[0] * h; v[1] += gv[1] * h; v[2] += gv[2] * h
            for i in range(4):                                    # warm start
                apply(i, (-jt[i][1], jn[i], -jt[i][0]))
            solve(True)
            x[0] += v[0] * h; x[1] += v[1] * h; x[2] += v[2] * h
            q = qstep(q, w, h)
            solve(False)
        Jw = [(-jt[i][1], 0.0, -jt[i][0]) for i in range(4)]
        places.append(tuple(x))

    def dist(a, b): return math.sqrt((a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2)
    during = max(dist(p, places[0]) for p in places[:n_set + 1])
    after = max(dist(p, places[n_set]) for p in places[n_set:])
    return during, after, math.sqrt(v[0] ** 2 + v[1] ** 2 + v[2] ** 2), kin_ticks


# ---------------------------------------------------------------- the cases
def band(rng, count, lo, hi, kinetic=(0.5, 1.0), room=(1.0, 4.0)):
    """Stay cases drawn as the project's sweep draws them (same draws, same order), so its seeds give its cases."""
    out = []
    for _ in range(count):
        th = math.radians(rng.uniform(5, 50)); tan = math.tan(th)
        mu_s = tan / rng.uniform(lo, hi)
        mu_k = mu_s * rng.uniform(*kinetic)
        b1, b2 = rng.uniform(0.2, 2.0), rng.uniform(0.2, 2.0)
        c = min(b1, b2) / (1.5 * max(tan, mu_k) * rng.uniform(*room))
        out.append(("stay", th, mu_s, mu_k, (b1 / 2, c / 2, b2 / 2), rng.uniform(0, 2 * math.pi)))
    return out


def corner(rng, count):
    out = []
    for _ in range(count):
        th = math.radians(rng.uniform(5, 50)); tan = math.tan(th)
        mu_s, mu_k = tan / 0.9, 0.5 * tan / 0.9
        b1, b2 = rng.uniform(0.2, 2.0), rng.uniform(0.2, 2.0)
        c = min(b1, b2) / (1.5 * max(tan, mu_k))
        out.append(("stay", th, mu_s, mu_k, (b1 / 2, c / 2, b2 / 2), rng.uniform(0, 2 * math.pi)))
    return out


def strata(seed0):
    """The nine rows and the corner of the project's sweep (check_spec_math.py U6). seed0 = 2201 and corner seeds
    7, 11, 12, 13 give the project's cases; other seeds give fresh cases of the same rows."""
    rows = [("A", band(random.Random(seed0), 150, 0.2, 0.9)),
            ("B", band(random.Random(seed0 + 1), 200, 0.85, 0.9)),
            ("C", band(random.Random(seed0 + 2), 100, 0.9, 0.9)),
            ("D1", band(random.Random(seed0 + 3), 40, 0.85, 0.9, kinetic=(0.5, 0.5))),
            ("D2", band(random.Random(seed0 + 4), 40, 0.85, 0.9, room=(1.0, 1.0))),
            ("E1", band(random.Random(seed0 + 5), 40, 0.9, 0.9, kinetic=(0.5, 0.5))),
            ("E2", band(random.Random(seed0 + 6), 40, 0.9, 0.9, room=(1.0, 1.0))),
            ("E3", band(random.Random(seed0 + 7), 40, 0.85, 0.9, kinetic=(0.5, 0.5), room=(1.0, 1.0))),
            ("F", band(random.Random(seed0 + 8), 60, 0.2, 0.85, room=(1.0, 1.0)))]
    return rows


def corners(seeds):
    return [("K%d" % s, corner(random.Random(s), 60)) for s in seeds]


def describe(c):
    _, th, mu_s, mu_k, half, _ = c
    tan = math.tan(th)
    room = 2 * min(half[0], half[2]) / (2 * half[1]) / (1.5 * max(tan, mu_k))
    return math.degrees(th), tan / mu_s, mu_k / mu_s, room


def job(args):
    key, idx, case, hz, row, order, rule, sorting = args
    return key, idx, hz, run_case(case, hz, row=row, order=order, rule=rule, sorting=sorting)


def sweep(rows, rates, row="math84", order="point", rule="spec", sorting=2, procs=11):
    jobs = [(k, i, c, hz, row, order, rule, sorting) for k, cs in rows for i, c in enumerate(cs) for hz in rates]
    with Pool(procs) as p:
        res = p.map(job, jobs, chunksize=4)
    return res


def report(label, rows, res, rates):
    cases = {(k, i): c for k, cs in rows for i, c in enumerate(cs)}
    n = sum(len(cs) for _, cs in rows)
    print(f"\n== {label}: {n} stay cases")
    for hz in rates:
        fails = [(k, i, r) for k, i, h_, r in res if h_ == hz and (r[0] >= 1e-3 or r[1] >= 1e-3)]
        away = [f for f in fails if f[2][1] >= 1e-3]
        per = {}
        for k, i, r in fails:
            per[k] = per.get(k, 0) + 1
        big = max(max(r[0], r[1]) for k, i, h_, r in res if h_ == hz)
        print(f"   {hz:3d} Hz: {len(fails)} of {n} fail ({len(away)} still move 1 mm or more after the settling); by row: "
              + (", ".join(f"{k} {v}" for k, v in sorted(per.items())) or "none") + f"; largest move {1000 * big:.3f} mm")
        for k, i, r in sorted(fails):
            sl, ts, kk, room = describe(cases[(k, i)])
            inside = hz == 60 and room <= 1.06 + 1e-9 and sl < 19.0 and ts > 0.86
            print(f"      {k}[{i}] slope {sl:5.2f} deg, tan/mu_s {ts:.4f}, mu_k/mu_s {kk:.3f}, base/height {room:.4f} of its limit: "
                  f"{1000 * r[0]:.3f} mm in the settling, {1000 * r[1]:.3f} mm after, end speed {r[2]:.2e} m/s, kinetic ticks {r[3]}"
                  f"  [{'inside' if inside else 'OUTSIDE'} the NOTES.md group]")


if __name__ == "__main__":
    what = sys.argv[1]
    t0 = time.time()
    if what == "time":
        c = strata(2201)[0][1][0]
        for hz in (60, 120):
            t = time.time(); r = run_case(c, hz); print(hz, r, f"{time.time() - t:.2f} s")
    elif what == "m1":            # review 3's band, seed 850, with the old rule and with the new one: is this model like theirs?
        rows = [("M1", band(random.Random(850), 40, 0.85, 0.9))]
        for rule in ("run4", "spec"):
            res = sweep(rows, (60, 120), rule=rule)
            report(f"review 3's 40 band cases (seed 850), rule {rule}, row math84", rows, res, (60, 120))
            res = sweep(rows, (60,), rule=rule, row="shifted")
            report(f"review 3's 40 band cases (seed 850), rule {rule}, row shifted", rows, res, (60,))
    elif what == "project":       # the project's 950 cases
        rows = strata(2201) + corners((7, 11, 12, 13))
        row = sys.argv[2] if len(sys.argv) > 2 else "math84"
        order = sys.argv[3] if len(sys.argv) > 3 else "point"
        res = sweep(rows, (60, 120), row=row, order=order)
        report(f"the project's 950 cases (seeds 2201-2209; corner 7, 11, 12, 13), row {row}, order {order}", rows, res, (60, 120))
    elif what == "own":           # 950 fresh cases of the same rows
        rows = strata(9101) + corners((9201, 9202, 9203, 9204))
        row = sys.argv[2] if len(sys.argv) > 2 else "math84"
        res = sweep(rows, (60, 120), row=row)
        report(f"950 fresh cases of the same rows (seeds 9101-9109; corner 9201-9204), row {row}", rows, res, (60, 120))
    elif what == "never":         # the corner with no point ever kinetic (the project's claim in MATH 9.3)
        rows = corners((7, 11, 12, 13))
        res = sweep(rows, (60,), sorting="never")
        report("the project's 240 corner cases, no point ever sorted kinetic", rows, res, (60,))
    print(f"\n({time.time() - t0:.0f} s)")
```

### `review4_gencheck.py`

```python
# review4_gencheck.py: do review4_incline.py's case generators give the project's cases? (review 4, part 3)
# Loads the project's script from the throwaway clone only to compare the drawn cases.
import importlib.util, random, sys
sys.path.insert(0, ".")
spec = importlib.util.spec_from_file_location("csm", "clone/docs/spec/check_spec_math.py")
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
import review4_incline as r
theirs = [("A", m.incline_band(random.Random(2201), 150, 0.2, 0.9)), ("B", m.incline_band(random.Random(2202), 200, 0.85, 0.9)),
 ("C", m.incline_band(random.Random(2203), 100, 0.9, 0.9)), ("D1", m.incline_band(random.Random(2204), 40, 0.85, 0.9, kinetic=(0.5, 0.5))),
 ("D2", m.incline_band(random.Random(2205), 40, 0.85, 0.9, room=(1.0, 1.0))), ("E1", m.incline_band(random.Random(2206), 40, 0.9, 0.9, kinetic=(0.5, 0.5))),
 ("E2", m.incline_band(random.Random(2207), 40, 0.9, 0.9, room=(1.0, 1.0))), ("E3", m.incline_band(random.Random(2208), 40, 0.85, 0.9, kinetic=(0.5, 0.5), room=(1.0, 1.0))),
 ("F", m.incline_band(random.Random(2209), 60, 0.2, 0.85, room=(1.0, 1.0)))] + [("K%d" % s, m.incline_cases(random.Random(s), 60, edge=True)) for s in (7, 11, 12, 13)]
mine = r.strata(2201) + r.corners((7, 11, 12, 13))
print("rows equal:", [k for k, _ in theirs] == [k for k, _ in mine], "; cases equal:", all(a == b for (_, x), (_, y) in zip(theirs, mine) for a, b in zip(x, y)), "; count", sum(len(c) for _, c in mine))
print("M1 band equal:", m.incline_band(random.Random(850), 40, 0.85, 0.9) == r.band(random.Random(850), 40, 0.85, 0.9))
```

### `review4_stack.py`

```python
# review4_stack.py: the reviewer's own model of AT-09-01's stack (review 4, part 4).
# Written from MATH.md 8.1 to 8.6, 9.1 to 9.3 and ACCEPTANCE.md KT-2 / AT-09-01, not from check_spec_math.py.
# n cubes of side s, density 1000, friction 0.6 (static and kinetic), placed touching on the static plane y = 0.
# 60 Hz ticks, 4 substeps, soft contacts (CONTACT_HERTZ, ratio 10), LINEAR_SLOP 2 mm, PUSH_OUT_SPEED 3 m/s, warm start,
# one solve pass and one relax pass per substep, friction by 9.1 (5 Newton steps) with 9.3's two-tick sorting.
# Sleeping off (AT-09-01 must pass with sleeping off). Double precision. Not an engine.
# Where it differs from the project's stack_run on purpose: the contact normal of an interface is the lower cube's
# top-face normal, turning with that cube (the reference face of 6.5), and the tangent basis follows it by 9.2; the
# ground's normal is +y. Like the project's model, the four corner anchors are kept (the manifold is not clipped again).
import math, sys, time

G = 9.81
SLOP, ZETA, PUSH, SFS = 0.002, 10.0, 3.0, 0.01
NSUB, NEWTON = 4, 5


def soft(hertz, zeta, h):
    w = 2.0 * math.pi * hertz
    a1 = 2.0 * zeta + h * w
    a2 = h * w * a1
    a3 = 1.0 / (1.0 + a2)
    return w / a1, a2 * a3, a3


def fric(jt0, jt1, s0, s1, k11, k12, k22, L):
    det = k11 * k22 - k12 * k12
    i11, i12, i22 = k22 / det, -k12 / det, k11 / det
    js0, js1 = jt0 - (i11 * s0 + i12 * s1), jt1 - (i12 * s0 + i22 * s1)
    n2 = js0 * js0 + js1 * js1
    if n2 <= L * L:
        return js0, js1, 0
    size = math.sqrt(n2)
    u0, u1, ell = js0 / size, js1 / size, L / size
    e0, e1 = k11 * u0 + k12 * u1, k12 * u0 + k22 * u1
    c = (1.0 - ell) / (u0 * (i11 * u0 + i12 * u1) + u1 * (i12 * u0 + i22 * u1))
    a11, a12, a22 = ell * k11, ell * k12, ell * k22
    for _ in range(NEWTON - 1):
        m11, m22 = a11 + c, a22 + c
        dm = m11 * m22 - a12 * a12
        w0, w1 = (m22 * e0 - a12 * e1) / dm, (m11 * e1 - a12 * e0) / dm
        nw2 = w0 * w0 + w1 * w1
        y0, y1 = (m22 * w0 - a12 * w1) / dm, (m11 * w1 - a12 * w0) / dm
        c += (math.sqrt(nw2) - 1.0) * nw2 / (w0 * y0 + w1 * y1)
    m11, m22 = a11 + c, a22 + c
    dm = m11 * m22 - a12 * a12
    w0, w1 = (m22 * e0 - a12 * e1) / dm, (m11 * e1 - a12 * e0) / dm
    g = L / math.sqrt(w0 * w0 + w1 * w1)
    return g * w0, g * w1, 1


def cross(a, b): return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
def dot(a, b): return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
def unit(a): n = math.sqrt(dot(a, a)); return (a[0] / n, a[1] / n, a[2] / n)


def basis_92(n):
    t1 = unit((n[1], -n[0], 0.0)) if abs(n[0]) >= 0.57735 else unit((0.0, n[2], -n[1]))
    return t1, cross(n, t1)


def qmat(q):
    x, y, z, w = q
    return ((1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)),
            (2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)),
            (2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)))


def mv(R, a): return (R[0][0] * a[0] + R[0][1] * a[1] + R[0][2] * a[2], R[1][0] * a[0] + R[1][1] * a[1] + R[1][2] * a[2],
                      R[2][0] * a[0] + R[2][1] * a[1] + R[2][2] * a[2])


def qstep(q, w, h):
    ang = math.sqrt(dot(w, w)) * h
    if ang < 1e-300:
        return q
    s = math.sin(ang / 2) / (ang / h)
    ax, ay, az, aw = w[0] * s, w[1] * s, w[2] * s, math.cos(ang / 2)
    bx, by, bz, bw = q
    r = (aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
         aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz)
    n = math.sqrt(sum(c * c for c in r))
    return tuple(c / n for c in r)


def stack(n, side=0.5, hertz=30.0, mu=0.6, ticks=1600, hz=60, follow_normal=True):
    a = side / 2
    m = 1000.0 * side ** 3
    inv_m, inv_i = 1.0 / m, 6.0 / (m * side * side)            # a cube's inertia is m s^2 / 6 about any axis
    h = 1.0 / hz / NSUB
    brate, mscale, iscale = soft(hertz, ZETA, h)
    x = [[0.0, a + side * i, 0.0] for i in range(n)]           # touching, no gap (KT-2)
    q = [(0.0, 0.0, 0.0, 1.0) for _ in range(n)]
    v = [[0.0, 0.0, 0.0] for _ in range(n)]
    w = [[0.0, 0.0, 0.0] for _ in range(n)]
    corners = [(cx, cz) for cx in (-a, a) for cz in (-a, a)]
    pts = [(b, cx, cz) for b in range(n) for cx, cz in corners]   # interface b: cube b-1 (ground if b = 0) below cube b
    P = len(pts)
    jn = [0.0] * P
    Jw = [(0.0, 0.0, 0.0)] * P
    slipped = [None] * P
    hist, deep_hist = [], []

    def vel(b, r):
        return (v[b][0] + w[b][1] * r[2] - w[b][2] * r[1], v[b][1] + w[b][2] * r[0] - w[b][0] * r[2], v[b][2] + w[b][0] * r[1] - w[b][1] * r[0])

    def push(b, r, p, sg):
        v[b][0] += sg * p[0] * inv_m; v[b][1] += sg * p[1] * inv_m; v[b][2] += sg * p[2] * inv_m
        t = cross(r, p)
        w[b][0] += sg * t[0] * inv_i; w[b][1] += sg * t[1] * inv_i; w[b][2] += sg * t[2] * inv_i

    for tick in range(ticks):
        R = [qmat(qq) for qq in q]
        geo = []
        for k, (b, cx, cz) in enumerate(pts):
            rb = mv(R[b], (cx, -a, cz))
            ra = mv(R[b - 1], (cx, a, cz)) if b > 0 else None
            nrm = mv(R[b - 1], (0.0, 1.0, 0.0)) if (b > 0 and follow_normal) else (0.0, 1.0, 0.0)
            t1, t2 = basis_92(nrm)
            def kk(e, f):
                val = dot(e, f) * inv_m + dot(cross(rb, e), cross(rb, f)) * inv_i
                if ra is not None:
                    val += dot(e, f) * inv_m + dot(cross(ra, e), cross(ra, f)) * inv_i
                return val
            geo.append((rb, ra, nrm, t1, t2, kk(nrm, nrm), kk(t1, t1), kk(t1, t2), kk(t2, t2)))
        mus, kins = [], []
        for k, (b, cx, cz) in enumerate(pts):
            rb, ra, nrm, t1, t2 = geo[k][:5]
            rel = vel(b, rb) if ra is None else tuple(p_ - q_ for p_, q_ in zip(vel(b, rb), vel(b - 1, ra)))
            tv = (rel[0] - dot(rel, nrm) * nrm[0], rel[1] - dot(rel, nrm) * nrm[1], rel[2] - dot(rel, nrm) * nrm[2])
            above = math.sqrt(dot(tv, tv)) > SFS
            kin = above and (slipped[k] is None or slipped[k])
            slipped[k] = above
            kins.append(kin)
            mus.append(mu)                                       # mu_s = mu_k = 0.6 (KT-2)
        jt = [(dot(Jw[k], geo[k][3]), dot(Jw[k], geo[k][4])) for k in range(P)]

        def apply(k, p):
            b = pts[k][0]
            rb, ra = geo[k][0], geo[k][1]
            push(b, rb, p, 1.0)
            if ra is not None:
                push(b - 1, ra, p, -1.0)

        def seps():
            Rc = [qmat(qq) for qq in q]
            out = []
            for k, (b, cx, cz) in enumerate(pts):
                nrm = geo[k][2]
                top = tuple(x[b][i] + mv(Rc[b], (cx, -a, cz))[i] for i in range(3))
                if b == 0:
                    out.append(top[1])
                else:
                    low = tuple(x[b - 1][i] + mv(Rc[b - 1], (cx, a, cz))[i] for i in range(3))
                    out.append(dot(nrm, tuple(top[i] - low[i] for i in range(3))))
            return out

        def solve(bias, s):
            for k in range(P):
                b = pts[k][0]
                rb, ra, nrm, t1, t2, kn, k11, k12, k22 = geo[k]
                rel = vel(b, rb) if ra is None else tuple(p_ - q_ for p_, q_ in zip(vel(b, rb), vel(b - 1, ra)))
                vn = dot(rel, nrm)
                sk = s[k]
                if sk > 0.0:
                    dj = -(vn + sk / h) / kn                     # speculative, rigid
                elif bias:
                    dj = -mscale / kn * (vn + max(brate * (sk + SLOP), -PUSH)) - iscale * jn[k]
                else:
                    dj = -vn / kn
                new = max(jn[k] + dj, 0.0)
                apply(k, tuple(nrm[i] * (new - jn[k]) for i in range(3)))
                jn[k] = new
                rel = vel(b, rb) if ra is None else tuple(p_ - q_ for p_, q_ in zip(vel(b, rb), vel(b - 1, ra)))
                n0, n1, _ = fric(jt[k][0], jt[k][1], dot(rel, t1), dot(rel, t2), k11, k12, k22, mus[k] * jn[k])
                d0, d1 = n0 - jt[k][0], n1 - jt[k][1]
                apply(k, tuple(t1[i] * d0 + t2[i] * d1 for i in range(3)))
                jt[k] = (n0, n1)

        for _ in range(NSUB):
            for b in range(n):
                v[b][1] -= G * h
            for k in range(P):
                nrm, t1, t2 = geo[k][2], geo[k][3], geo[k][4]
                apply(k, tuple(nrm[i] * jn[k] + t1[i] * jt[k][0] + t2[i] * jt[k][1] for i in range(3)))
            solve(True, seps())
            for b in range(n):
                for i in range(3):
                    x[b][i] += v[b][i] * h
                q[b] = qstep(q[b], w[b], h)
            solve(False, seps())
        Jw = [tuple(geo[k][3][i] * jt[k][0] + geo[k][4][i] * jt[k][1] for i in range(3)) for k in range(P)]
        hist.append([tuple(xx) for xx in x])
        deep_hist.append(-min(seps()))
        if max(abs(xx[1]) for xx in x) > 1e3 or any(math.isnan(xx[0]) for xx in x):
            break
    return hist, deep_hist


def judge(hist, deep_hist, settle=600):
    n = len(hist[0])
    if len(hist) <= settle:
        return float("inf"), max(deep_hist), float("inf")
    ref = hist[settle - 1]
    move = max(math.dist(hist[k][b], ref[b]) for k in range(settle, len(hist)) for b in range(n))
    lean = math.hypot(hist[-1][-1][0], hist[-1][-1][2])
    return move, max(deep_hist), lean


# ---------------------------------------------------------------- statics (derived here, apart from the dynamic model)
def tallest_stable(hertz, side=0.5, g=G):
    """Each soft contact row is a linear spring of stiffness w^2 / k in steady state (MATH 8.3: depth = F k / w^2).
    A cube corner has k = 4/m against the ground and 8/m between two cubes (MATH 8.3), so an interface of four corners
    at +-a resists a relative lean by K = 4 (m/4) w^2 a^2 = m w^2 a^2 (ground) or m w^2 a^2 / 2 (between cubes), per
    radian, about its centre (friction holds the corners sideways). Gravity: cube i's centre drops by
    s phi_j^2 / 2 for each cube j below it and s phi_i^2 / 4 for its own lean, so the energy is
    1/2 sum K_i (phi_i - phi_{i-1})^2 - (m g s / 2) sum_i (n - i - 1/2) phi_i^2. Stable while this is positive
    definite: Sylvester's test by an LDL^T elimination. Returns the largest stable n."""
    w2, a = (2 * math.pi * hertz) ** 2, side / 2
    for n in range(1, 200):
        Kg, Kb = w2 * a * a, w2 * a * a / 2                    # per unit mass
        A = [[0.0] * n for _ in range(n)]
        for i in range(n):
            k = Kg if i == 0 else Kb
            A[i][i] += k
            if i > 0:
                A[i - 1][i - 1] += k; A[i][i - 1] -= k; A[i - 1][i] -= k
            A[i][i] -= g * side * (n - i - 0.5)
        ok = True
        for i in range(n):                                     # tridiagonal LDL^T
            if i > 0:
                A[i][i] -= A[i][i - 1] ** 2 / A[i - 1][i - 1]
            if A[i][i] <= 0:
                ok = False
                break
        if not ok:
            return n - 1
    return 199


if __name__ == "__main__":
    print("statics: tallest stable stack (cubes as rigid bodies, interfaces as the soft hinges of MATH 8.3):")
    for side in (0.3, 0.5, 0.8):
        print(f"   side {side} m: " + ", ".join(f"{hz:.0f} Hz -> {tallest_stable(hz, side)}" for hz in (20.0, 30.0, 45.0, 60.0)))
    runs = [(int(a_), float(b_), a_c == "y") for a_, b_, a_c in (r.split(":") for r in sys.argv[1:])]
    for n, hertz, follow in runs:
        t0 = time.time()
        hist, deep = stack(n, hertz=hertz, follow_normal=follow)
        move, d, lean = judge(hist, deep)
        print(f"n = {n:2d}, {hertz:.0f} Hz, normal {'follows the lower cube' if follow else 'fixed +y'}: largest centre move in ticks 600-1599 "
              f"{1000 * move:.3f} mm (limit 2), deepest overlap {1000 * d:.3f} mm (limit 10), top cube {1000 * lean:.3f} mm off the axis at the end, "
              f"{len(hist)} ticks run ({time.time() - t0:.0f} s)")
```

### `review4_stack2.py`

```python
# review4_stack2.py: does the 15-cube stack at 45 and 60 Hz stop moving if given longer, and what does the damping
# ratio do? (review 4, part 4; uses review4_stack.py's model unchanged apart from the module constant ZETA)
import sys, math
sys.path.insert(0, ".")
import review4_stack as S

n, hertz, zeta, ticks = int(sys.argv[1]), float(sys.argv[2]), float(sys.argv[3]), int(sys.argv[4])
S.ZETA = zeta
hist, deep = S.stack(n, hertz=hertz, ticks=ticks)
out = []
for lo in range(600, len(hist), 1000):
    hi = min(lo + 1000, len(hist))
    ref = hist[lo - 1]
    mv = max(math.dist(hist[k][b], ref[b]) for k in range(lo, hi) for b in range(n))
    out.append(f"{lo}-{hi - 1}: {1000 * mv:.3f}")
lean = [math.hypot(hist[k][-1][0], hist[k][-1][2]) * 1000 for k in (599, 1599, 2599, 3599, 4599) if k < len(hist)]
print(f"n = {n}, {hertz:.0f} Hz, ratio {zeta}: largest centre move (mm) per 1,000-tick window: " + "; ".join(out)
      + f" | top cube off the axis at ticks 600, 1600, ...: " + ", ".join(f"{x:.2f}" for x in lean) + f" mm | deepest {1000 * max(deep):.2f} mm")
```

### `review4_kt2.py`

```python
# review4_kt2.py: KT-2's settle rule on review4_stack.py's model (review 4, part 4).
# KT-2: n = 10 and 20 cubes of 0.5 m, 60 Hz; after 300 settle ticks (else 600) every cube slower than 0.01 m/s and
# its centre within 0.05 m of where it started; otherwise "did not settle", a fail. Speeds here are from the centres of two
# ticks in a row (a model; the engine reads its own velocities). Angular speed is not read here.
import sys, math
sys.path.insert(0, ".")
import review4_stack as S

n, hertz = int(sys.argv[1]), float(sys.argv[2])
hist, deep = S.stack(n, hertz=hertz, ticks=601)
start = [(0.0, 0.25 + 0.5 * i, 0.0) for i in range(n)]
for t in (300, 600):
    if t >= len(hist):
        print(f"n = {n}, {hertz:.0f} Hz: the model stopped at tick {len(hist)} (the stack fell)"); break
    far = max(math.dist(hist[t - 1][b], start[b]) for b in range(n))
    speed = max(math.dist(hist[t - 1][b], hist[t - 2][b]) * 60 for b in range(n))
    ok = far <= 0.05 and speed < 0.01
    print(f"n = {n}, {hertz:.0f} Hz, after {t} settle ticks: largest centre distance from its start {1000 * far:.2f} mm (limit 50), "
          f"largest speed {speed:.4f} m/s (limit 0.01): {'settled' if ok else 'not settled'}")
```

### `review4_ccd.py`

```python
# review4_ccd.py: the sub-agent's two counterexamples to check_spec_math.py lines 1890 and 1948, on the project's own
# functions (review 4, part 5). Loads the project's script from the throwaway clone.
import importlib.util
spec = importlib.util.spec_from_file_location("csm", "clone/docs/spec/check_spec_math.py")
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
print("SPEC_MARGIN", m.SPEC_MARGIN, "TOI_OVERLAP", m.TOI_OVERLAP, "TOI_GAP", m.TOI_GAP)
for half, speed, hz, start in ((0.05, 2.3, 120, 0.0), (0.05, 2.39, 120, 0.0), (0.025, 2.3, 120, 0.0)):
    h = 1.0 / hz; hx = (half, half, half); q = (0.0, 0.0, 0.0, 1.0); v = (0.0, -speed, 0.0); w = (0.0, 0.0, 0.0)
    gap0 = m.box_gap(hx, q, (0.0, 0.0, 0.0), v, w); x = (0.0, start - gap0(0.0), 0.0); gap = m.box_gap(hx, q, x, v, w)
    travel = speed * h; t = m.sweep_fixed(gap, travel, half, abs(v[1]), h, True, x[1], v[1])
    print(f"L1890 setting: half {half}, {speed} m/s, {hz} Hz, start gap {start}: travel {travel*1000:.2f} mm, stop t/h {t/h:.3f}, end depth {-gap(t)*1000:.2f} mm (limit {m.TOI_OVERLAP*1000:.0f})")
for half, speed, start in ((0.05, 1.1, -0.005), (0.025, 1.1, -0.005)):
    h = 1.0 / 60; hx = (half, half, half); q = (0.0, 0.0, 0.0, 1.0); v = (0.0, -speed, 0.0); w = (0.0, 0.0, 0.0)
    gap0 = m.box_gap(hx, q, (0.0, 0.0, 0.0), v, w); x = (0.0, start - gap0(0.0), 0.0); gap = m.box_gap(hx, q, x, v, w)
    travel = speed * h; t = m.sweep_fixed(gap, travel, half, abs(v[1]), h, True, x[1], v[1])
    print(f"L1948 setting: half {half}, {speed} m/s, 60 Hz, lowest corner {start*1000:.0f} mm: travel {travel*1000:.2f} mm, stop t/h {t/h:.3f}, end depth {-gap(t)*1000:.2f} mm")
nan = float("nan"); print("max(0.1, nan) =", max(0.1, nan), "; max(nan, 0.1) =", max(nan, 0.1))
```

`review4_incline.py` got its `R4_SEP` switch (two lines) after the first sweeps had run. With the switch unset the code path is the old one: the rerun of `m1` below gives the same lines as before the change.

## Appendix B: raw output of my runs

### `friction_c.txt`

```
(c) basis: 3,000 points, the basis of 9.2 against it turned by 15 to 75 deg about n: 1969 over the limit, 1031 inside, 0 took different branches; largest world difference / L: over 1.8e-15, inside 1.6e-15
    divisions at the ends of the range (double; kappa 1 to 1e6, K_t scale 1e-12 to 1e12, L 0 to 1e6, |j*|/L from 1 + 2^-52 to 1e30): 2700 runs, 0 divisions by zero, 0 non-finite results; smallest |divisor| on the limit branch 2.4e-36
    the same in single precision (kappa to 30, K_t scale 1e-6 to 1e3, L 0 to 1e4): 256 runs, 0 divisions by zero, 0 non-finite
    |j*| one ulp above L = 1.0: branch limit, ell = 1 - 2.2e-16, c after step 1 = 7.632783294297951e-16, |j|/L - 1 = 0.0e+00
    |j*| one ulp above L = 1.0: branch limit, ell = 1 - 2.2e-16, c after step 1 = 5.612340657572023e-16, |j|/L - 1 = 0.0e+00
    |j*| one ulp above L = 3.0: branch limit, ell = 1 - 3.3e-16, c after step 1 = 1.1449174941446927e-15, |j|/L - 1 = 0.0e+00
    |j*| one ulp above L = 3.0: branch limit, ell = 1 - 3.3e-16, c after step 1 = 8.418510986358036e-16, |j|/L - 1 = 0.0e+00
    |j*| one ulp above L = 7.0: branch limit, ell = 1 - 2.2e-16, c after step 1 = 7.632783294297951e-16, |j|/L - 1 = 0.0e+00
    |j*| one ulp above L = 7.0: branch limit, ell = 1 - 2.2e-16, c after step 1 = 5.612340657572023e-16, |j|/L - 1 = 2.2e-16
```

### `friction_ab.txt`

```
(a)(b) box K_t sampled: kappa from 1.0164 to 6.8088
  box points, kappa 1 to 7 (2,000): largest angle error 4.03e-14 deg (double), 1.41e-05 deg (single); largest | |j|/L - 1 | 2.6e-16 (double), 1.4e-07 (single); 0 steps (L j*/|j*|) up to 43.84 deg
     largest angle error (double) by kappa bin: [1..): 1.8e-14, [2..): 2.1e-14, [4..): 4.0e-14
     samples where c fell between steps: 118; where an iterate passed the root: 121
  synthetic K_t, kappa 7 to 1,000 (500): largest angle error 5.92e-03 deg (double), 5.90e-03 deg (single); largest | |j|/L - 1 | 2.6e-16 (double), 1.6e-07 (single); 0 steps (L j*/|j*|) up to 85.41 deg
     largest angle error (double) by kappa bin: [7..): 1.2e-09, [30..): 1.4e-05, [100..): 3.2e-05, [300..): 5.9e-03
     samples where c fell between steps: 75; where an iterate passed the root: 70

real	0m5.607s
user	0m0.015s
sys	0m0.030s
```

### `friction_d.txt`

```
(d) boxes, any normal (kappa of the 3x3 K is the most any K_t of it can have): one box 20,000 points: 6.9996; two boxes 5,000: 6.9926
    boxes, hill-climbing shape and point (20 starts x 3,000 steps): largest kappa 7.000000 (the bound is 7)
    a box corner    2 mm outside the face, boxes with sides 0.01 to 0.05 m: largest kappa 8.220
    a box corner    2 mm outside the face, boxes with sides 0.04 to 0.20 m: largest kappa 7.165
    a box corner    2 mm outside the face, boxes with sides 0.20 to 1.00 m: largest kappa 6.904
    a box corner   10 mm outside the face, boxes with sides 0.01 to 0.05 m: largest kappa 18.293
    a box corner   10 mm outside the face, boxes with sides 0.04 to 0.20 m: largest kappa 8.639
    a box corner   10 mm outside the face, boxes with sides 0.20 to 1.00 m: largest kappa 7.148
    a box corner   20 mm outside the face, boxes with sides 0.01 to 0.05 m: largest kappa 41.545
    a box corner   20 mm outside the face, boxes with sides 0.04 to 0.20 m: largest kappa 10.934
    a box corner   20 mm outside the face, boxes with sides 0.20 to 1.00 m: largest kappa 7.475
    capsule formulas against Monte Carlo (rad 0.1, cyl 0.4): mass 0.01676/0.01676, I_perp 4.4611e-04/4.4702e-04, I_axial 7.9587e-05/7.9693e-05
    capsule formulas against Monte Carlo (rad 0.05, cyl 2.0): mass 0.01623/0.01624, I_perp 5.7896e-03/5.8003e-03, I_axial 2.0159e-05/2.0186e-05
    capsules (cylinder length / radius 0 to 1e4, points on the side and the caps): largest kappa of K 5.9993 (at length/radius 1e+04); of K_t with the surface normal 5.9993
    tetrahedra: 8,000 random 16.000; hill-climbing (12 starts) 16.000; the needle limit at the apex is 1 + (3/4)^2 / (3/80) = 16.0
    hulls (frustums and oblique pyramids of 3 to 8 sides): random 3,000 15.989; hill-climbed 16.000 (top/base scale 6.17e-03, offset (-4.52, -3.23), height 0.00121, base stretch 0.983)

real	0m19.050s
user	0m0.000s
sys	0m0.015s
```

### `friction2.txt`

```
(1) 4000 box points (kappa <= 7): c fell by more than 1e-13 of the matrix scale in 0; passed the root by more than that in 0; largest fall 5.1e-16, largest overshoot 5.1e-16 of the matrix scale (double precision has 1.1e-16)
(2) MATH 9.1's table, five-step column, rerun with its sampling (4,000 solves per row; reference: bisection in 60 digits)
    kappa 7        : 5 steps 4.68e-14 deg (MATH 9.1 says rounding; worst at |j*|/L = 1); 0 steps 48.6 deg
    kappa 16       : 5 steps 6.84e-10 deg (MATH 9.1 says 6.8e-10; worst at |j*|/L = 1.85); 0 steps 61.9 deg
    kappa 30       : 5 steps 1.08e-06 deg (MATH 9.1 says 9.7e-7; worst at |j*|/L = 2.03); 0 steps 69.3 deg
    kappa 100      : 5 steps 3.84e-03 deg (MATH 9.1 says 4.0e-3; worst at |j*|/L = 1.79); 0 steps 78.6 deg
    kappa 1000     : 5 steps 1.04e+00 deg (MATH 9.1 says 0.979; worst at |j*|/L = 2.54); 0 steps 86.4 deg
    kappa 10000    : 5 steps 4.04e+00 deg (MATH 9.1 says 4.29; worst at |j*|/L = 4.93); 0 steps 88.9 deg
    kappa 1e+06    : 5 steps 7.50e+00 deg (MATH 9.1 says 5.89; worst at |j*|/L = 6.69); 0 steps 89.9 deg
```

### `friction3.txt`

```
kappa   8.2: five steps leave at most 7.1e-14 degrees (double, 4,000 solves)
kappa  18.3: five steps leave at most 3.7e-09 degrees (double, 4,000 solves)
kappa  31.0: five steps leave at most 1.6e-06 degrees (double, 4,000 solves)
kappa  41.5: five steps leave at most 1.7e-05 degrees (double, 4,000 solves)
```

### `gencheck.txt`

```
rows equal: True ; cases equal: True ; count 950
M1 band equal: True
```

### `incline_m1.txt`

```

== review 3's 40 band cases (seed 850), rule run4, row math84: 40 stay cases
    60 Hz: 6 of 40 fail (5 still move 1 mm or more after the settling); by row: M1 6; largest move 14886.726 mm
      M1[8] slope 43.95 deg, tan/mu_s 0.8843, mu_k/mu_s 0.775, base/height 2.6023 of its limit: 92.390 mm in the settling, 12451.123 mm after, end speed 4.59e+00 m/s, kinetic ticks 327  [OUTSIDE the NOTES.md group]
      M1[15] slope 47.15 deg, tan/mu_s 0.8882, mu_k/mu_s 0.981, base/height 3.6157 of its limit: 2.962 mm in the settling, 0.011 mm after, end speed 1.14e-16 m/s, kinetic ticks 5  [OUTSIDE the NOTES.md group]
      M1[24] slope 26.58 deg, tan/mu_s 0.8980, mu_k/mu_s 0.910, base/height 3.9148 of its limit: 6.088 mm in the settling, 60.852 mm after, end speed 1.14e-02 m/s, kinetic ticks 319  [OUTSIDE the NOTES.md group]
      M1[26] slope 44.08 deg, tan/mu_s 0.8811, mu_k/mu_s 0.748, base/height 3.8709 of its limit: 82.015 mm in the settling, 14886.726 mm after, end speed 5.54e+00 m/s, kinetic ticks 323  [OUTSIDE the NOTES.md group]
      M1[36] slope 26.66 deg, tan/mu_s 0.8878, mu_k/mu_s 0.802, base/height 3.6823 of its limit: 3.585 mm in the settling, 5386.926 mm after, end speed 2.14e+00 m/s, kinetic ticks 302  [OUTSIDE the NOTES.md group]
      M1[38] slope 34.29 deg, tan/mu_s 0.8897, mu_k/mu_s 0.835, base/height 1.2764 of its limit: 39.380 mm in the settling, 5060.624 mm after, end speed 1.86e+00 m/s, kinetic ticks 327  [OUTSIDE the NOTES.md group]
   120 Hz: 6 of 40 fail (6 still move 1 mm or more after the settling); by row: M1 6; largest move 14913.775 mm
      M1[8] slope 43.95 deg, tan/mu_s 0.8843, mu_k/mu_s 0.775, base/height 2.6023 of its limit: 91.255 mm in the settling, 12439.522 mm after, end speed 4.58e+00 m/s, kinetic ticks 654  [OUTSIDE the NOTES.md group]
      M1[15] slope 47.15 deg, tan/mu_s 0.8882, mu_k/mu_s 0.981, base/height 3.6157 of its limit: 4.855 mm in the settling, 47.994 mm after, end speed 9.06e-03 m/s, kinetic ticks 323  [OUTSIDE the NOTES.md group]
      M1[24] slope 26.58 deg, tan/mu_s 0.8980, mu_k/mu_s 0.910, base/height 3.9148 of its limit: 5.547 mm in the settling, 52.601 mm after, end speed 1.07e-02 m/s, kinetic ticks 651  [OUTSIDE the NOTES.md group]
      M1[26] slope 44.08 deg, tan/mu_s 0.8811, mu_k/mu_s 0.748, base/height 3.8709 of its limit: 84.139 mm in the settling, 14913.775 mm after, end speed 5.55e+00 m/s, kinetic ticks 648  [OUTSIDE the NOTES.md group]
      M1[36] slope 26.66 deg, tan/mu_s 0.8878, mu_k/mu_s 0.802, base/height 3.6823 of its limit: 4.820 mm in the settling, 5506.114 mm after, end speed 2.16e+00 m/s, kinetic ticks 610  [OUTSIDE the NOTES.md group]
      M1[38] slope 34.29 deg, tan/mu_s 0.8897, mu_k/mu_s 0.835, base/height 1.2764 of its limit: 36.988 mm in the settling, 5035.507 mm after, end speed 1.86e+00 m/s, kinetic ticks 652  [OUTSIDE the NOTES.md group]

== review 3's 40 band cases (seed 850), rule run4, row shifted: 40 stay cases
    60 Hz: 6 of 40 fail (5 still move 1 mm or more after the settling); by row: M1 6; largest move 14576.857 mm
      M1[8] slope 43.95 deg, tan/mu_s 0.8843, mu_k/mu_s 0.775, base/height 2.6023 of its limit: 93.734 mm in the settling, 12465.342 mm after, end speed 4.59e+00 m/s, kinetic ticks 327  [OUTSIDE the NOTES.md group]
      M1[15] slope 47.15 deg, tan/mu_s 0.8882, mu_k/mu_s 0.981, base/height 3.6157 of its limit: 2.962 mm in the settling, 0.011 mm after, end speed 1.14e-16 m/s, kinetic ticks 5  [OUTSIDE the NOTES.md group]
      M1[24] slope 26.58 deg, tan/mu_s 0.8980, mu_k/mu_s 0.910, base/height 3.9148 of its limit: 5.827 mm in the settling, 61.154 mm after, end speed 1.08e-02 m/s, kinetic ticks 318  [OUTSIDE the NOTES.md group]
      M1[26] slope 44.08 deg, tan/mu_s 0.8811, mu_k/mu_s 0.748, base/height 3.8709 of its limit: 59.389 mm in the settling, 14576.857 mm after, end speed 5.48e+00 m/s, kinetic ticks 320  [OUTSIDE the NOTES.md group]
      M1[36] slope 26.66 deg, tan/mu_s 0.8878, mu_k/mu_s 0.802, base/height 3.6823 of its limit: 3.585 mm in the settling, 5386.926 mm after, end speed 2.14e+00 m/s, kinetic ticks 302  [OUTSIDE the NOTES.md group]
      M1[38] slope 34.29 deg, tan/mu_s 0.8897, mu_k/mu_s 0.835, base/height 1.2764 of its limit: 38.952 mm in the settling, 5056.632 mm after, end speed 1.86e+00 m/s, kinetic ticks 326  [OUTSIDE the NOTES.md group]

== review 3's 40 band cases (seed 850), rule spec, row math84: 40 stay cases
    60 Hz: 0 of 40 fail (0 still move 1 mm or more after the settling); by row: none; largest move 0.402 mm
   120 Hz: 0 of 40 fail (0 still move 1 mm or more after the settling); by row: none; largest move 0.398 mm

== review 3's 40 band cases (seed 850), rule spec, row shifted: 40 stay cases
    60 Hz: 0 of 40 fail (0 still move 1 mm or more after the settling); by row: none; largest move 0.402 mm

(6 s)
```

### `incline.txt`

```

== the project's 950 cases (seeds 2201-2209; corner 7, 11, 12, 13), row math84, order point: 950 stay cases
    60 Hz: 5 of 950 fail (2 still move 1 mm or more after the settling); by row: C 1, D2 1, K11 1, K12 1, K13 1; largest move 14503.674 mm
      C[94] slope  6.40 deg, tan/mu_s 0.9000, mu_k/mu_s 0.527, base/height 1.0605 of its limit: 1.137 mm in the settling, 0.027 mm after, end speed 1.24e-14 m/s, kinetic ticks 0  [OUTSIDE the NOTES.md group]
      D2[15] slope  5.36 deg, tan/mu_s 0.8659, mu_k/mu_s 0.553, base/height 1.0000 of its limit: 1.091 mm in the settling, 0.014 mm after, end speed 5.28e-15 m/s, kinetic ticks 0  [inside the NOTES.md group]
      K11[32] slope 12.89 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 113.137 mm in the settling, 14503.674 mm after, end speed 5.33e+00 m/s, kinetic ticks 328  [inside the NOTES.md group]
      K12[24] slope  6.80 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 1.075 mm in the settling, 0.013 mm after, end speed 7.83e-15 m/s, kinetic ticks 0  [inside the NOTES.md group]
      K13[28] slope  5.26 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 46.924 mm in the settling, 5957.371 mm after, end speed 2.19e+00 m/s, kinetic ticks 327  [inside the NOTES.md group]
   120 Hz: 0 of 950 fail (0 still move 1 mm or more after the settling); by row: none; largest move 0.574 mm

(31 s)

== the project's 950 cases (seeds 2201-2209; corner 7, 11, 12, 13), row shifted, order point: 950 stay cases
    60 Hz: 1 of 950 fail (1 still move 1 mm or more after the settling); by row: K11 1; largest move 14347.470 mm
      K11[32] slope 12.89 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 99.433 mm in the settling, 14347.470 mm after, end speed 5.30e+00 m/s, kinetic ticks 328  [inside the NOTES.md group]
   120 Hz: 0 of 950 fail (0 still move 1 mm or more after the settling); by row: none; largest move 0.573 mm

(31 s)

== the project's 950 cases (seeds 2201-2209; corner 7, 11, 12, 13), row math84, order rows: 950 stay cases
    60 Hz: 3 of 950 fail (1 still move 1 mm or more after the settling); by row: D2 1, K12 1, K13 1; largest move 5955.043 mm
      D2[15] slope  5.36 deg, tan/mu_s 0.8659, mu_k/mu_s 0.553, base/height 1.0000 of its limit: 1.004 mm in the settling, 0.013 mm after, end speed 5.27e-15 m/s, kinetic ticks 0  [inside the NOTES.md group]
      K12[24] slope  6.80 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 1.014 mm in the settling, 0.013 mm after, end speed 7.63e-15 m/s, kinetic ticks 0  [inside the NOTES.md group]
      K13[28] slope  5.26 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 46.692 mm in the settling, 5955.043 mm after, end speed 2.19e+00 m/s, kinetic ticks 327  [inside the NOTES.md group]
   120 Hz: 0 of 950 fail (0 still move 1 mm or more after the settling); by row: none; largest move 0.551 mm

(31 s)

== 950 fresh cases of the same rows (seeds 9101-9109; corner 9201-9204), row math84: 950 stay cases
    60 Hz: 3 of 950 fail (2 still move 1 mm or more after the settling); by row: E2 1, K9201 2; largest move 18722.604 mm
      E2[12] slope 18.14 deg, tan/mu_s 0.9000, mu_k/mu_s 0.511, base/height 1.0000 of its limit: 106.997 mm in the settling, 18722.604 mm after, end speed 7.04e+00 m/s, kinetic ticks 328  [inside the NOTES.md group]
      K9201[27] slope  8.93 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 1.298 mm in the settling, 0.037 mm after, end speed 1.41e-14 m/s, kinetic ticks 0  [inside the NOTES.md group]
      K9201[46] slope 13.05 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 80.115 mm in the settling, 14153.850 mm after, end speed 5.29e+00 m/s, kinetic ticks 328  [inside the NOTES.md group]
   120 Hz: 0 of 950 fail (0 still move 1 mm or more after the settling); by row: none; largest move 0.664 mm

(34 s)

== 950 fresh cases of the same rows (seeds 9101-9109; corner 9201-9204), row shifted: 950 stay cases
    60 Hz: 3 of 950 fail (3 still move 1 mm or more after the settling); by row: E2 1, K9201 2; largest move 18719.040 mm
      E2[12] slope 18.14 deg, tan/mu_s 0.9000, mu_k/mu_s 0.511, base/height 1.0000 of its limit: 106.427 mm in the settling, 18719.040 mm after, end speed 7.04e+00 m/s, kinetic ticks 328  [inside the NOTES.md group]
      K9201[27] slope  8.93 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 68.314 mm in the settling, 9958.788 mm after, end speed 3.68e+00 m/s, kinetic ticks 328  [inside the NOTES.md group]
      K9201[46] slope 13.05 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 79.911 mm in the settling, 14153.924 mm after, end speed 5.29e+00 m/s, kinetic ticks 328  [inside the NOTES.md group]
   120 Hz: 0 of 950 fail (0 still move 1 mm or more after the settling); by row: none; largest move 0.643 mm

(41 s)

== the project's 240 corner cases, no point ever sorted kinetic: 240 stay cases
    60 Hz: 2 of 240 fail (0 still move 1 mm or more after the settling); by row: K12 1, K13 1; largest move 1.388 mm
      K12[24] slope  6.80 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 1.075 mm in the settling, 0.013 mm after, end speed 7.83e-15 m/s, kinetic ticks 0  [inside the NOTES.md group]
      K13[28] slope  5.26 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 1.388 mm in the settling, 0.015 mm after, end speed 1.87e-15 m/s, kinetic ticks 0  [inside the NOTES.md group]

(3 s)
```

### `incline_tick.txt`

```

== the project's 950 cases (seeds 2201-2209; corner 7, 11, 12, 13), row shifted, order point: 950 stay cases
    60 Hz: 11 of 950 fail (6 still move 1 mm or more after the settling); by row: C 1, D2 2, K11 2, K12 1, K13 4, K7 1; largest move 19800.728 mm
      C[94] slope  6.40 deg, tan/mu_s 0.9000, mu_k/mu_s 0.527, base/height 1.0605 of its limit: 1.195 mm in the settling, 0.036 mm after, end speed 8.78e-15 m/s, kinetic ticks 0  [OUTSIDE the NOTES.md group]
      D2[15] slope  5.36 deg, tan/mu_s 0.8659, mu_k/mu_s 0.553, base/height 1.0000 of its limit: 39.748 mm in the settling, 4946.714 mm after, end speed 1.82e+00 m/s, kinetic ticks 327  [inside the NOTES.md group]
      D2[38] slope  5.67 deg, tan/mu_s 0.8738, mu_k/mu_s 0.923, base/height 1.0000 of its limit: 1.147 mm in the settling, 0.025 mm after, end speed 1.86e-14 m/s, kinetic ticks 0  [inside the NOTES.md group]
      K11[22] slope  9.51 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 70.737 mm in the settling, 10581.509 mm after, end speed 3.92e+00 m/s, kinetic ticks 328  [inside the NOTES.md group]
      K11[32] slope 12.89 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 112.524 mm in the settling, 14496.882 mm after, end speed 5.33e+00 m/s, kinetic ticks 328  [inside the NOTES.md group]
      K12[24] slope  6.80 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 1.181 mm in the settling, 0.025 mm after, end speed 8.88e-15 m/s, kinetic ticks 0  [inside the NOTES.md group]
      K13[28] slope  5.26 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 47.352 mm in the settling, 5962.025 mm after, end speed 2.19e+00 m/s, kinetic ticks 327  [inside the NOTES.md group]
      K13[42] slope  5.22 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 45.014 mm in the settling, 5901.807 mm after, end speed 2.17e+00 m/s, kinetic ticks 327  [inside the NOTES.md group]
      K13[49] slope  7.34 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 1.018 mm in the settling, 0.041 mm after, end speed 1.16e-14 m/s, kinetic ticks 0  [inside the NOTES.md group]
      K13[52] slope 18.07 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 127.176 mm in the settling, 19800.728 mm after, end speed 7.34e+00 m/s, kinetic ticks 328  [inside the NOTES.md group]
      K7[38] slope  6.04 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 1.009 mm in the settling, 0.015 mm after, end speed 9.90e-15 m/s, kinetic ticks 0  [inside the NOTES.md group]
   120 Hz: 0 of 950 fail (0 still move 1 mm or more after the settling); by row: none; largest move 0.583 mm

(25 s)

== the project's 950 cases (seeds 2201-2209; corner 7, 11, 12, 13), row math84, order point: 950 stay cases
    60 Hz: 5 of 950 fail (3 still move 1 mm or more after the settling); by row: C 1, D2 1, K11 1, K12 1, K13 1; largest move 14491.188 mm
      C[94] slope  6.40 deg, tan/mu_s 0.9000, mu_k/mu_s 0.527, base/height 1.0605 of its limit: 1.155 mm in the settling, 0.025 mm after, end speed 3.09e-15 m/s, kinetic ticks 0  [OUTSIDE the NOTES.md group]
      D2[15] slope  5.36 deg, tan/mu_s 0.8659, mu_k/mu_s 0.553, base/height 1.0000 of its limit: 25.714 mm in the settling, 4676.325 mm after, end speed 1.76e+00 m/s, kinetic ticks 327  [inside the NOTES.md group]
      K11[32] slope 12.89 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 111.992 mm in the settling, 14491.188 mm after, end speed 5.33e+00 m/s, kinetic ticks 328  [inside the NOTES.md group]
      K12[24] slope  6.80 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 1.090 mm in the settling, 0.012 mm after, end speed 5.73e-15 m/s, kinetic ticks 0  [inside the NOTES.md group]
      K13[28] slope  5.26 deg, tan/mu_s 0.9000, mu_k/mu_s 0.500, base/height 1.0000 of its limit: 47.004 mm in the settling, 5958.198 mm after, end speed 2.19e+00 m/s, kinetic ticks 327  [inside the NOTES.md group]
   120 Hz: 0 of 950 fail (0 still move 1 mm or more after the settling); by row: none; largest move 0.575 mm

(26 s)
```

### `statics.txt`

```
statics: tallest stable stack (cubes as rigid bodies, interfaces as the soft hinges of MATH 8.3):
   side 0.3 m: 20 Hz -> 7, 30 Hz -> 10, 45 Hz -> 13, 60 Hz -> 16
   side 0.5 m: 20 Hz -> 9, 30 Hz -> 12, 45 Hz -> 15, 60 Hz -> 19
   side 0.8 m: 20 Hz -> 10, 30 Hz -> 14, 45 Hz -> 18, 60 Hz -> 22
```

### `stack.txt`

```
n =  8, 30 Hz, normal follows the lower cube: largest centre move in ticks 600-1599 0.000 mm (limit 2), deepest overlap 5.966 mm (limit 10), top cube 8.473 mm off the axis at the end, 1600 ticks run (10 s)
n = 12, 30 Hz, normal follows the lower cube: largest centre move in ticks 600-1599 18.859 mm (limit 2), deepest overlap 8.786 mm (limit 10), top cube 17.182 mm off the axis at the end, 1600 ticks run (22 s)
n = 10, 30 Hz, normal follows the lower cube: largest centre move in ticks 600-1599 0.168 mm (limit 2), deepest overlap 7.296 mm (limit 10), top cube 12.587 mm off the axis at the end, 1600 ticks run (22 s)
n = 15, 30 Hz, normal follows the lower cube: largest centre move in ticks 600-1599 898899.383 mm (limit 2), deepest overlap 140.997 mm (limit 10), top cube 59964.004 mm off the axis at the end, 1176 ticks run (25 s)
n = 13, 30 Hz, normal follows the lower cube: largest centre move in ticks 600-1599 986449.048 mm (limit 2), deepest overlap 382.388 mm (limit 10), top cube 57089.066 mm off the axis at the end, 1332 ticks run (30 s)
n = 15, 45 Hz, normal follows the lower cube: largest centre move in ticks 600-1599 9.299 mm (limit 2), deepest overlap 5.856 mm (limit 10), top cube 17.216 mm off the axis at the end, 1600 ticks run (33 s)
n = 15, 60 Hz, normal follows the lower cube: largest centre move in ticks 600-1599 23.922 mm (limit 2), deepest overlap 4.405 mm (limit 10), top cube 16.396 mm off the axis at the end, 1600 ticks run (31 s)
n = 12, 30 Hz, normal fixed +y: largest centre move in ticks 600-1599 18.352 mm (limit 2), deepest overlap 8.776 mm (limit 10), top cube 16.942 mm off the axis at the end, 1600 ticks run (24 s)
n = 15, 30 Hz, normal fixed +y: largest centre move in ticks 600-1599 2556.658 mm (limit 2), deepest overlap 51.101 mm (limit 10), top cube 8445.494 mm off the axis at the end, 1600 ticks run (26 s)
n = 13, 30 Hz, normal fixed +y: largest centre move in ticks 600-1599 2014.480 mm (limit 2), deepest overlap 43.011 mm (limit 10), top cube 5826.602 mm off the axis at the end, 1600 ticks run (24 s)
n = 19, 60 Hz, normal follows the lower cube: largest centre move in ticks 600-1599 116.759 mm (limit 2), deepest overlap 5.320 mm (limit 10), top cube 41.836 mm off the axis at the end, 1600 ticks run (28 s)
n = 20, 60 Hz, normal follows the lower cube: largest centre move in ticks 600-1599 1008417.255 mm (limit 2), deepest overlap 380.074 mm (limit 10), top cube 69894.513 mm off the axis at the end, 1411 ticks run (27 s)
```

### `stack2.txt`

```
n = 15, 30 Hz, ratio 1.0: largest centre move (mm) per 1,000-tick window: 600-1178: 901511.457 | top cube off the axis at ticks 600, 1600, ...: 19954.12 mm | deepest 54.13 mm
n = 15, 60 Hz, ratio 1.0: largest centre move (mm) per 1,000-tick window: 600-1599: 19.509 | top cube off the axis at ticks 600, 1600, ...: 19.42, 19.09 mm | deepest 6.04 mm
n = 10, 30 Hz, ratio 10.0: largest centre move (mm) per 1,000-tick window: 600-1599: 0.168; 1600-2599: 0.000; 2600-3599: 0.000; 3600-4599: 0.000 | top cube off the axis at ticks 600, 1600, ...: 12.48, 12.59, 12.59, 12.59, 12.59 mm | deepest 7.30 mm
n = 12, 30 Hz, ratio 10.0: largest centre move (mm) per 1,000-tick window: 600-1599: 18.859; 1600-2599: 0.183; 2600-3599: 0.003; 3600-4599: 0.000 | top cube off the axis at ticks 600, 1600, ...: 2.40, 17.18, 17.36, 17.36, 17.36 mm | deepest 8.79 mm
n = 15, 45 Hz, ratio 10.0: largest centre move (mm) per 1,000-tick window: 600-1599: 9.299; 1600-2599: 2.246; 2600-3599: 0.338; 3600-4599: 0.036 | top cube off the axis at ticks 600, 1600, ...: 13.66, 17.22, 15.61, 15.84, 15.82 mm | deepest 5.86 mm
n = 15, 60 Hz, ratio 10.0: largest centre move (mm) per 1,000-tick window: 600-1599: 23.922; 1600-2599: 20.534; 2600-3599: 20.845; 3600-4599: 20.838 | top cube off the axis at ticks 600, 1600, ...: 15.96, 16.40, 18.32, 22.51, 27.84 mm | deepest 4.41 mm
```

### `kt2.txt`

```
n = 10, 30 Hz, after 300 settle ticks: largest centre distance from its start 48.76 mm (limit 50), largest speed 0.0002 m/s (limit 0.01): settled
n = 10, 30 Hz, after 600 settle ticks: largest centre distance from its start 49.22 mm (limit 50), largest speed 0.0002 m/s (limit 0.01): settled
n = 10, 60 Hz, after 300 settle ticks: largest centre distance from its start 28.64 mm (limit 50), largest speed 0.0110 m/s (limit 0.01): not settled
n = 10, 60 Hz, after 600 settle ticks: largest centre distance from its start 27.65 mm (limit 50), largest speed 0.0114 m/s (limit 0.01): not settled
n = 20, 60 Hz, after 300 settle ticks: largest centre distance from its start 286.13 mm (limit 50), largest speed 0.2221 m/s (limit 0.01): not settled
n = 20, 60 Hz, after 600 settle ticks: largest centre distance from its start 8194.56 mm (limit 50), largest speed 9.3542 m/s (limit 0.01): not settled
n = 20, 30 Hz, after 300 settle ticks: largest centre distance from its start 6067.84 mm (limit 50), largest speed 7.0949 m/s (limit 0.01): not settled
n = 20, 30 Hz, after 600 settle ticks: largest centre distance from its start 155574.84 mm (limit 50), largest speed 54.7351 m/s (limit 0.01): not settled
```

### `ccd.txt`

```
SPEC_MARGIN 0.02 TOI_OVERLAP 0.015 TOI_GAP 0.005
L1890 setting: half 0.05, 2.3 m/s, 120 Hz, start gap 0.0: travel 19.17 mm, stop t/h 1.000, end depth 19.17 mm (limit 15)
L1890 setting: half 0.05, 2.39 m/s, 120 Hz, start gap 0.0: travel 19.92 mm, stop t/h 1.000, end depth 19.92 mm (limit 15)
L1890 setting: half 0.025, 2.3 m/s, 120 Hz, start gap 0.0: travel 19.17 mm, stop t/h 0.652, end depth 12.50 mm (limit 15)
L1948 setting: half 0.05, 1.1 m/s, 60 Hz, lowest corner -5 mm: travel 18.33 mm, stop t/h 1.000, end depth 23.33 mm
L1948 setting: half 0.025, 1.1 m/s, 60 Hz, lowest corner -5 mm: travel 18.33 mm, stop t/h 0.409, end depth 12.50 mm
max(0.1, nan) = 0.1 ; max(nan, 0.1) = nan
```

## Verdict: FAIL

**What fix run 5 got right** (VERIFIED in my own scripts):

- **The friction rule.**
  - `MATH.md` 9.1's rule now gives the exact one-point Coulomb impulse for every box point,
    to 4e-14 degrees in double and 1.4e-5 degrees in f32.
  - It does not depend on the tangent basis, has no data-dependent exit and divides by no
    zero in 2,700 runs at the ends of the range.
  - Review 3's M1 and M2 are fixed.
- **Its reports.**
  - KT-2 and KT-3 are unchanged, and D-015 names the twentieth difference.
  - The PROVISIONAL table has its two rows and no more.
  - O-1 and O-5 are reported honestly. Two models I wrote myself reproduce them: 0 of 950 at
    120 Hz; 1 to 11 of 950 at 60 Hz, depending on the reading, every failure in the NOTES
    group. The 15-cube stack falls at 30 Hz and still moves at 45 and 60 Hz.

**Why FAIL.**

- **M1.** KT-2 at n = 20 cannot meet its own settle rule for an engine built to `MATH.md`.
  The rest depth and slop of 8.3 alone sink the top cube 150 mm at 30 Hz and 68 mm at 60 Hz,
  against 50 mm. The stack also buckles above 12 cubes at 30 Hz and above 19 at 60 Hz.
  KT-2's numbers are about to be locked, and no document says this.
- **Gate items not met:** E8 (that known limit is not written down) and G1.8 (this review).
- **Minor findings:**
  - m1: the sweep's count comes from a model that departs from 8.4; with 8.4 as written it is
    5 of 950, not 11.
  - m2 and m3: the precision of two sentences of 9.1.
  - m4: a false bound in `MATH.md` 10.2 and two checks of section J.
  - m5: 34 checks that cannot fail in sections A to D and G to Q.

**For you to decide, before `ACCEPTANCE.md` is locked:**

1. KT-2 at n = 20 (M1). One of these:
   - change the settle tolerance, or measure it from the settled pose;
   - change the stack heights;
   - or record that this engine is expected to fail that run.
2. O-1 and O-5, which stay open.
