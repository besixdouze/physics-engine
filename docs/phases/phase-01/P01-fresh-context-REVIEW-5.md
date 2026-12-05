# Phase 1: fresh-context review 5 of fix run 6 (documents only; final narrow review)

- Date: 2026-12-05. Reviewer: Claude Opus 5.5 (`claude-opus-5-5`), in a new session. I did
  not write these documents. I edited no file but this one, and I used no sub-agent.
- Text under review: `git diff d6301cc..HEAD -- docs` (fix run 6, ending at `9d989b1`: 15
  files, +4,772 and -1,020 lines). I also read review 4 (`P01-fresh-context-REVIEW-4.md`),
  D-015, D-021 and D-023, `ACCEPTANCE.md` section 1 (the PROVISIONAL table), KT-2, KT-3,
  AT-08-03, AT-08-04, AT-09-01 and AT-14-04, the ROADMAP's Phase 1 gate and "Every gate",
  README.md, and the claims of NOTES.md.
- Method: every number I call VERIFIED comes from a command I ran in this session. I wrote
  my own models of KT-2's stack and of AT-08-03's box from `MATH.md` and `ACCEPTANCE.md`,
  without opening the project's model of the same thing first. Their full text is in
  Appendix A and their raw output in Appendix B. I ran the project's scripts only in a
  throwaway `git clone` at `9d989b1` in my scratch folder.
- Labels: VERIFIED (I ran it or opened the source), INFERENCE (my reasoning, not run),
  UNVERIFIED (from memory or from someone else), NOT RUN.

**Verdict: PASS with known limits.** I found no blocker and no major finding. Fix run 6
does what D-023 ordered, and its numbers hold up in models I wrote myself:

- KT-2's static sink: 47.6, 150.4, 26.9 and 67.6 mm.
- The sink left at tick 60: 0.46, 0.004, 0.88 and 0.40 mm.
- The O-1 recount: 121 cases in the group, the same 5 of 950 failing at 60 Hz, 0 of 829
  outside the group, 0 of 950 at 120 Hz.
- AT-08-04's margins: 0.432 and 0.125.
- The corrected digit of `MATH.md` 8.4: 6.949 mm.

KT-3 is unchanged character for character. KT-2's only changed rule is the settle
reference. Review 4's M1 and m1 to m4 are fixed. m5 is fixed for every defect review 4
named, but its count of 34 cannot be reconciled, because review 4 gave no list.

There are five minor findings. Three are spec text, one is a model check, and one is
process. None changes a number or a rule.

This verdict does **not** meet gate item G1.8 on its own. G1.8 asks for a review of all
documents, and this review was ordered narrow (section 8).

## 1. Gate check (step 1)

```
$ python -I tools/gate/gate.py check --phase 1 --type fix
VERDICT: NEEDS YOUR APPROVAL
  [approval] New protected files need your review: docs/spec/ACCEPTANCE.md
Lock code: 31e24c88135d
EXIT=0
```

VERIFIED. No RED. I did not run `report`, `lock` or `unlock`.

## 2. Findings, ranked

No blocker and no major finding. All five are minor. Each says whether the spec text, a
test, a model or the process is at fault.

### n1 (minor; spec text): KT-2 says the new settle check misses only a deep sink; it misses any movement that ends before tick 60

- **Where:** `docs/spec/ACCEPTANCE.md:374-379` ("What is no longer caught: a stack that
  sinks deep in the first second and then lies still"). `docs/phases/phase-01/NOTES.md:314-316`
  says the same.
- **What the rule does** (INFERENCE from `ACCEPTANCE.md:333-339`): the reference is each
  centre at the end of tick 60. Any displacement finished by tick 60 is absorbed into the
  reference, whatever its direction. That includes a slide, a lean, or a top cube pushed
  sideways that then holds.
- **Evidence** (VERIFIED; `review5_kt2_shift.py`): I took one settled trace of my own
  model (10 cubes, contacts at 45 Hz). I added a sideways shift of every centre that
  reaches 60 mm at tick 50 and then stays.

  ```
  rule of D-023 (from the pose at tick 60): settled; largest distance 2.4 mm, speed 0.0031 m/s, 0.0009 rad/s
  rule up to fix run 5 (from the start): DID NOT SETTLE; largest distance 76.2 mm, speed 0.0031 m/s, 0.0009 rad/s
  ```

- **How much it matters:** little in practice (VERIFIED, `review5_kt2_blind.py`). I
  pushed the top cube sideways in ticks 10 to 15 or 40 to 45, in eight runs at 45 and
  60 Hz contacts.
  - In my soft-contact model the push set off a sway that lasted past tick 60.
  - In 3 runs (60 Hz, pushes in ticks 10 to 15) both rules fail the stack on speed: 0.054
    to 0.064 m/s at tick 600. After a push this stiff stack keeps moving.
  - In 3 runs the new rule fails the stack and the old rule would have passed it at the
    retry. These are the two pushes of 1.2 m g at 45 Hz (58.8 and 89.5 mm from the pose
    at tick 60; 44.2 and 45.5 mm from the start) and the push in ticks 40 to 45 at 60 Hz
    (89.7 mm; 39.4 mm and 0.0090 m/s). In each the stack had swayed back toward where it
    started, so here the new rule is the stricter one.
  - In 2 runs (45 Hz, pushes of 1.0 and 1.1 m g) both rules pass the stack.
  - Among these eight pushed runs, the new rule never passed one that the old rule
    failed. The gap is in the text: KT-2 tells the user less than the rule gives up.
- **Not a test error:** the user ordered a fixed-tick reference (D-023, point 1 a), and
  this is a property of that order. One sentence in KT-2 and in NOTES.md, "Known limits",
  would close it: "...a stack that sinks, slides or leans in the first 60 ticks and then
  lies still".

### n2 (minor; spec text, partly disclosed): at 20 Hz, the softest contact of `MATH.md` 8.7, tick 60 is not past the sink

- **Where:** `ACCEPTANCE.md:350` ("It happens once, in the first second, and then the stack
  lies still") and `:363` ("The sink has to be over"). The 20 Hz case is at `:369-371` and
  in section 10, item 21 (a) (`:2926-2930`). There the text gives the 10.6 mm that is left,
  but not how fast the stack still sinks.
- **Evidence** (VERIFIED). My one-dimensional model of the sink alone runs at 60 Hz ticks,
  4 substeps, as in KT-2's scene (`review5_kt2.py`, part 2):

  | n | contact | sink (model = statics) | left at tick 60 | top cube's speed at tick 60 |
  |---|---|---|---|---|
  | 10 | 20 Hz | 82.12 mm | 4.058 mm | **0.0117 m/s** |
  | 10 | 30 Hz | 47.61 mm | 0.461 mm | 0.0020 m/s |
  | 10 | 45 Hz | 32.27 mm | 0.030 mm | 0.0002 m/s |
  | 10 | 60 Hz | 26.90 mm | 0.004 mm | 0.0001 m/s |
  | 20 | 20 Hz | 288.49 mm | 10.604 mm | **0.0367 m/s** |
  | 20 | 30 Hz | 150.44 mm | 0.883 mm | 0.0046 m/s |
  | 20 | 45 Hz | 89.08 mm | 0.032 mm | 0.0001 m/s |
  | 20 | 60 Hz | 67.61 mm | 0.397 mm | 0.0069 m/s |

  - At 20 Hz the stack still sinks at tick 60, faster than KT-2's own 0.01 m/s.
  - At 30, 45 and 60 Hz tick 60 is past the sink: under 0.9 mm left (2% of the 50 mm), and
    slower than 0.01 m/s.
- **Model side:** the project's check of this case (`docs/spec/check_spec_math.py:5477`)
  prints only the depth left at 20 Hz and not the speed.
- **Why minor:** 20 Hz is not a default. The user's order asked for a reason at 30 Hz,
  which is met. The 10.6 mm still leaves 39 mm, and a stack of 20, or even of 10, tips at
  20 Hz anyway (section 3). The disclosure is two sentences short: say that at 20 Hz the
  sink is not over at tick 60, with the speed.

### n3 (minor; spec text): the O-1 group's height edge rests on a base `b` that AT-08-03 does not define for a box that is not square, and two failing cases sit very close to the group's edges

- **Where:**
  - `ACCEPTANCE.md:1241` (Ranges: "base `b` 0.2 to 2 m"; one `b`).
  - `ACCEPTANCE.md:182` and `:1355-1358` (the group: `c` at least 0.94 of
    `b / (1.5 max(tan(theta), mu_k))`).
  - The model draws two base sides and uses the smaller (`check_spec_math.py:4873-4880`,
    `in_o1_group`; `incline_cases` docstring).
- **What is unclear:** AT-08-03 does not say whether the base is square. If it may not be,
  the text does not say which side is `b`. A test author who takes the longer side gets a
  taller "tallest allowed" height, so fewer cases fall in the group. This is older than fix
  run 6, but the new group's boundary now depends on it.
- **The edges are tight** (VERIFIED; `review5_incline.py`, my own model of the same 950
  cases):

  ```
  fails: C[94] in group True: after 0.027 mm, settling 1.137 mm; height 0.94298 of the tallest; slope 6.40 deg; tan/mu_s 0.9000; mu_k/mu_s 0.527
  fails: D2[15] in group True: after 0.014 mm, settling 1.091 mm; height 1.00000 of the tallest; slope 5.36 deg; tan/mu_s 0.8659; mu_k/mu_s 0.553
  ```

  - C[94] is 0.003 inside the height edge (0.94298 against 0.94).
  - If "within 6%" is read the other way, as "the tallest allowed is at most 1.06 times
    the height" (`c >= 0.9434` of the tallest), C[94] falls outside the group. It is then
    a judged case that fails in the model.
  - D2[15] is 0.006 inside the edge of `tan / mu_s` (0.8659 against 0.86).
- **What is already disclosed:** D-023 (`DECISIONS.md:1858-1864`) gives the 0.943 and lists
  "at least 0.94, the boundary included" as the run's own reading, waiting for the user.
  STATUS.md says an engine may fail a judged case just outside the group.
- **What is not disclosed:** that the other reading of "within 6%" would leave a failing
  modelled case judged, and that `b` is undefined for a box that is not square.
- **Fix:** say "a square base" or "`b` the smaller base side" in AT-08-03's Ranges, and add
  a sentence to the user's question 2 (a) in NOTES.md.

### n4 (minor; model check): the n = 10 run's margins in KT-2 are one model's numbers, and an independent model moves them by 6 to 8 mm

- **Where:**
  - `ACCEPTANCE.md:387-391`: "In the same model the run with 10 cubes settles at the first
    try: 16 mm from the settled pose at tick 300, with 48.8 mm from the start, 1.2 mm
    inside the limit as it stood".
  - The check at `check_spec_math.py:5512` requires `0.048 < far < 0.050` from the start,
    so it pins the project model's own lean.
- **Evidence** (VERIFIED; `review5_kt2.py`, part 3): my 3D model of KT-2's scene.

  | Model | from the settled pose | from the start | old rule |
  |---|---|---|---|
  | mine (10 cubes, 30 Hz contacts) | 24.6 mm | 54.7 mm | would have failed |
  | the project's | 16.3 mm | 48.75 mm | passed |
  | review 4's | not given | 48.76 mm | passed |

  - The conclusion holds in all three models: the run settles under the new rule.
  - "1.2 mm inside the limit as it stood" is a property of one model. The pinned check
    would fail on a model that leans 2 mm more.
- **Why minor:** KT-2 says "in the same model" (the project's), so the sentence is true as
  written. The pin is the kind STATUS.md describes ("ok" means the number was reproduced).
  It should not be read as a margin of the design.

### n5 (minor; process): the guard stopped the sub-agent, and the run then applied the sub-agent's patch itself

- **Where:** `NOTES.md:280-296` (BLOCKED, item 2), deviations 2 and 9 (`NOTES.md:219`
  and `:262`). `CLAUDE.md:49-51`:
  "If ... the guard stops you: stop, write BLOCKED in NOTES.md with evidence and options,
  and wait. Do not work around a block."
- **What happened** (from NOTES.md; VERIFIED where marked):
  - The guard refused every edit by the m5 sub-agent, because its worktree stood under
    `.claude/`.
  - The run wrote BLOCKED, then applied the patch in the main checkout without waiting.
  - It later removed the worktree with git's commands.
  - VERIFIED: `docs/spec/check_spec_math.py` is not among the 11 files of
    `tools/gate/protected.lock.json`.
  - VERIFIED: `git diff d6301cc..HEAD -- . ':!docs'` is empty, so `.claude/settings.json`,
    the guard, the gate and CLAUDE.md are unchanged.
  - VERIFIED: `git worktree list` shows the main checkout only. `.claude/worktrees/` is
    left as an empty folder.
- **Why minor:** the block was on a folder, not on the file. The run disclosed it fully and
  asked the user (question 3). I reproduced the change's own evidence: 48 of 48 mutations
  (section 5). Still, CLAUDE.md says "wait", and the run did not. The user's order for this
  review ("Do not use sub-agents in worktrees") suggests the user has answered 3 (b). 3 (c)
  is still open.

### Not findings: what fix run 6 got right (VERIFIED unless marked)

- KT-3 is character for character the text at `d6301cc`. In KT-2 the only removed lines
  are the old "Settle" bullet (section 3).
- In all of `ACCEPTANCE.md`, `git diff` removes eight lines. Four are the old "Settle"
  bullet. The other four (the D-021 table row and three sentences) come back with text
  added at their end and nothing taken out. I compared the row column by column.
- No test lost a number (`check_spec_docs.numbers6.txt`: "0 of 93").
- O-4's model (`push_run`, section T) already reads the separation from the current pose
  with 8.4's row. So review 4's m1 never touched the 306 of 900.
- The three PROVISIONAL rows match D-021 points 1 and 2 and D-023 point 2. There are
  exactly three "- PROVISIONAL" lines (`ACCEPTANCE.md:1326, 1352, 2005`), and no other
  test gained a "reported, not judged" item.
- `ACCEPTANCE.md` section 1 runs every test at 60 and at 120 Hz ticks, so "judged at
  120 Hz" has runs to apply to.

## 3. KT-2's settle rule (step 2)

My own models (Appendix A), from `MATH.md` 8.1 to 8.6, 9.1 and 9.2, and KT-2's scene:

- **Statics:** `n^2 g / w^2 + n LINEAR_SLOP`. I also summed it one interface at a time: the
  ground at `k = 4/m` carries `n m g`; interface `i` at `k = 8/m` carries `(n - i) m g`.
- **A 1D model of the sink alone:** one soft row per interface and Soft Step, at 60 Hz and
  30 Hz ticks.
- **A 3D model:** four corner points per interface, rebuilt each tick, with the reference
  face turning with the lower cube; separation from the current pose; friction 9.1 at the
  limit by bisection; warm start every substep; one solve pass and one relax pass.

**The static sink numbers** (VERIFIED, part 1):

| n | 20 Hz | 30 Hz | 45 Hz | 60 Hz |
|---|---|---|---|---|
| 10 | 82.1 | **47.6** | 32.3 | **26.9** |
| 20 | 288.5 | **150.4** | 89.1 | **67.6** |

The bold numbers are the ones KT-2, D-015, D-023 and STATUS.md print. The 1D model comes to
rest at the statics to 0.01 mm in every case at 60 Hz ticks.

**Tick 60 is past the sink at 30, 45 and 60 Hz; not at 20 Hz** (n2). The residuals KT-2
prints, 0.46, 0.004, 0.88 and 0.40 mm, are mine to the digit (0.461, 0.004, 0.883, 0.397).
So are 11.9 mm at tick 30 and 0.0046 m/s at tick 60 for 20 cubes at 30 Hz. The decay
(0.883 mm at tick 60, 0.0049 mm at tick 120) gives 0.42 per 10 ticks, as printed.

**At 30 Hz ticks** (asked by the order; KT-2 itself runs at 60 Hz ticks), part 2 of my
output:

- At 20 and 30 Hz contacts, tick 60 (2 s) leaves at most 1.84 mm, at under 0.004 m/s.
- At 45 and 60 Hz contacts with 4 substeps (120 Hz), my 1D chain of 20 does not come to
  rest within the 600 ticks. At tick 60 it moves at 0.81 and 0.44 m/s. At tick 600 its
  top cube stands 29.05 and 113.55 mm down, where statics give 89.08 and 67.61 mm. The
  chain of 10 at 60 Hz still moves at 0.057 m/s at tick 60.
- This agrees with the INFERENCE at `MATH.md:464` that 60 Hz "needs substeps of 240 Hz
  or faster to stay stable".
- It is not a finding against fix run 6, but Phase 8 should know it.

**The rule still catches a stack that tips, creeps or still moves** (VERIFIED, parts 3 and
4, 60 Hz ticks). The block below is an excerpt with columns cut; the full lines are in
Appendix B:

```
as KT-2    n=10 20 Hz contacts ... t300 new:NOT 383.8mm ... first try did not, retry did not   (tips)
as KT-2    n=10 30 Hz contacts ... t300 new:settled 24.6mm old:NOT 54.7mm |v|0.0004 ... first try settled
as KT-2    n=10 45 Hz contacts ... t300 new:settled 2.4mm  old:settled 34.2mm ... first try settled
as KT-2    n=10 60 Hz contacts ... t300 new:settled 9.6mm |v|0.0092 |w|0.0079 | t600 new:NOT 13.0mm |v|0.0111
as KT-2    n=20 20/30/45/60 Hz contacts: did not settle at the first try or at the retry (tips; 16.9 m, 1.45 m, 0.16 m, 0.19 m at tick 300)
push t100-106  n=10 30 Hz: t300 new:NOT 40.3mm |v|0.0135; t600 new:NOT 99.4mm   (a slide after tick 60: caught)
push t280-300  n=10 30 Hz: t300 new:NOT 168.1mm |v|0.7826                        (still moving at the end: caught)
```

- **Tipping:** 20 cubes tip at every listed frequency. That agrees with KT-2's expected
  failure and with the statics of review 4: 12 at 30 Hz, 19 at 60 Hz, and from section 10
  item 20, 9 at 20 Hz and 15 at 45 Hz.
- **Creep at a steady speed:** the change does not matter (INFERENCE). Any creep at
  0.01 m/s or more fails on speed, and a slower one moves at most 40 mm in the 240 ticks
  after tick 60 (50 mm in 300 ticks before), so the 0.05 m catches it in neither form.
- **Decelerating motion:** only what happens after tick 60 is judged. n1 covers what that
  gives up.
- **10 cubes at 60 Hz:** they pass at the first try only on speed, 0.0092 m/s against 0.01.
  The project's model gives 0.0095 m/s and review 4's 0.0110. `ACCEPTANCE.md` section 10,
  item 21 (c) already says this run "could end as 'did not settle' on the speed limit".

**No other KT-2 or KT-3 number or rule changed** (VERIFIED; a diff of each section between
`d6301cc` and HEAD):

- KT-3: 153 lines and 153 lines, no difference.
- KT-2: the four lines of the old "Settle" bullet were removed. The new bullet keeps 300
  and 600 ticks, one retry, 0.01 m/s, 0.01 rad/s and 0.05 m, and changes only the
  reference ("its settled pose", "the end of tick 60"). It adds the reason, the sink, why
  tick 60, what is and is not caught, and the expected result.
- The scene, the reference run, the corrected run, the rounding, the four pass rules, the
  grid and the negative check are unchanged.

**D-015 and D-023 list the change and say it came first:**

- D-015 has item 21 (`DECISIONS.md:891`), under a heading that says "before any engine
  result".
- D-023 has "Made before any outside engine has been run" (`DECISIONS.md:1817`), as does
  KT-2 (`ACCEPTANCE.md:342`).
- Section 2's statement block has Diff-21.
- STATUS.md has the line the user ordered, "G2.7 must report this engine's expected result
  next to the outside engines' results" (`STATUS.md:303`).

## 4. The PROVISIONAL rows and the O-1 recount (step 3)

**The three rows match D-021 and D-023** (VERIFIED, read side by side):

| Row | Decision | Matches |
|---|---|---|
| 1, AT-10-08 | D-021 point 1: upper bound PROVISIONAL for a box, a capsule and a hull; lower bound kept; the sphere judged on both | yes; this row's text is unchanged in fix run 6 |
| 2, AT-08-03 corner | D-021 point 2: the corner cases, at any slope and base | yes. Columns 1 to 3 and 5 to 6 unchanged; column 4 (the reason) only gained a sentence at its end (VERIFIED by a column-by-column comparison) |
| 3, AT-08-03 group | D-023 point 2: "60 Hz, box height within 6% of the tallest allowed, slope under 19 degrees, tan/mu_s above 0.86" | yes, with the run's disclosed reading of "within 6%" (n3) |

No other test is marked, and fix run 6 added no "reported, not judged" item elsewhere.

**My own count of the O-1 group** (VERIFIED, `review5_incline.py`):

- **Cases:** the project's 950, drawn by its own seeded generators (`incline_band`,
  `incline_cases`), which I loaded from the clone.
- **Dynamics:** my own code, with the contact depth read as `MATH.md` 8.4 writes it:
  separation from the current pose each substep, rigid speculative row for `s > 0`, soft
  row `bias_rate (s + LINEAR_SLOP)` for `s <= 0`.
- **Friction:** `MATH.md` 9.1 at the limit, by bisection, and 9.3's sorting with its
  stored flag.
- **Settling and measure:** a 0.5 s settling and 5 s after it, distances in 3D.

```
in the group of D-023 point 2: 121 ; by row: {... 'C': 3, 'D2': 11, 'E2': 11, 'E3': 9, 'K7': 20, 'K11': 22, 'K12': 20, 'K13': 25}
60 Hz: 5 of 950 fail (2 slide on after the settling); in the group 5, outside it 0; ...
   fails: C[94], D2[15], K11[32], K12[24], K13[28]
120 Hz: 0 of 950 fail (0 slide on after the settling); in the group 0, outside it 0; ...
```

- 121 in the group: yes. 5 failing: yes, the same five that review 4 names and the
  project's check pins. 2 slide away (K11[32], K13[28]); the other three move 1.075 to
  1.137 mm in the settling and hold.
- 0 of 829 outside the group: yes. 0 of 950 at 120 Hz: yes.
- My model was written apart from the project's, and the counts agree case for case. The
  margins are thin: three of the five fail by under 0.14 mm. An engine may land on either
  side.

## 5. Review 4's findings (step 4)

| Finding | Status | Evidence |
|---|---|---|
| M1 (KT-2 at n = 20) | **FIXED as the user decided** | Section 3: the sink is no longer counted (my models: 0.004 to 0.88 mm left at tick 60 at 30 and 60 Hz). The expected failure by tipping is written in KT-2, D-015, AT-14-04, STATUS.md and the start of Phase 9, with the G2.7 line. Two minor text gaps remain (n1, n2) |
| m1 (the model departed from 8.4) | **FIXED** | `READ_84` in the script; the documents now give 5 of 950. My independent model gives the same 5 (section 4). Review 4's nit on `tall < 1.07` is gone: `in_o1_group` uses 0.94 |
| m2 (kappa <= 7 needs the point on or inside) | **FIXED** | `MATH.md` 9.1 now says "for a contact point on or inside the box", gives about 41 outside, and under 1e-4 degrees. My own sample (`review5_kappa.py`, 3,000 boxes each): 6.87 with the point on the box; 39.48 with a corner 20 mm out on boxes of 1 to 5 cm; 11.06 on 4 to 20 cm; 7.48 on 20 cm to 1 m. The text's "about 41" (41.09, review 4's 41.55) is a sample maximum, as it says |
| m3 (sample maxima called "the error that is left") | **FIXED** | The table now says "the largest value in N = 4,000 samples" (N = 1,500 in single precision). A second table has 20,000 samples and review 4's 7.50 degrees |
| m4 (15 mm with no row acting) | **FIXED** | `MATH.md` 10.2, the 10.4 table and 10.5 (d) restrict it to a swept body. The project's functions reproduce 19.17 and 23.33 mm (saved output section J) |
| m5 (checks that cannot fail) | **FIXED for every defect review 4 named; the count of 34 CANNOT be reconciled** | Defects: `max()` dropping a NaN (now `worst_of`); the names at 157, 391 and 433; the copied print at 2424 (now a check); the check that compared a model with itself (removed). 12 checks made real and 12 partly vacuous checks fixed, each shown failing by the mutation script (reproduced below). My own sample of the 62 that the run kept as real (line numbers of the run's table, at `07c13e2`): B 214 and 215, D 751, 770, 774 and 793, G 1486 and 1506, K's five, O's KT-3 checks. Each compares against an independent computation (finite differences, slice integration, an implicit step solved directly, RK4) or against a document's number. None cannot fail. The run's own list of what it did not do (other running maxima can still drop a NaN; 62 checks not judged a second time) is accurate |

**The three scripts, re-run in the throwaway clone** (VERIFIED):

| Script | Run time here | Result | Against the saved output |
|---|---|---|---|
| `check_spec_docs.py` | 6.9 s | exit 0; 670 ok; "ALL TEXT CHECKS PASSED" | `diff --strip-trailing-cr` exit 0: identical |
| `check_spec_math_mutations.py` | 182 s (182.6 s wall) | exit 0; "48 of 48 mutations make their check fail; 30 different checks are named"; "EVERY NAMED CHECK WAS SHOWN TO FAIL" | identical except the run time in the last line (182 s here, 141 s saved), which is expected: four scripts shared the CPU |
| `check_spec_math.py` (no flag) | 216.5 s wall | exit 0; 206 ok; "ALL CHECKS THAT RUN WITHOUT --full PASSED (39 checks NOT RUN)" | identical to `check_spec_math.quick.out.txt` |
| `check_spec_math.py --full` | 25 min 23 s wall, beside the other runs | exit 0; 245 ok; "ALL CHECKS PASSED" | `diff --strip-trailing-cr` against `check_spec_math.out.txt` exit 0: identical |

The clone's `git status --short` was empty after each run. Under 5 minutes without the flag:
yes, 216 s here with three other scripts running beside it.

## 6. The digit of `MATH.md` 8.4 and the AT-08-04 / D-018 margins (step 5)

- **The digit** (INFERENCE, hand arithmetic; the saved output agrees). `r = 0.1` m,
  `v = 3` m/s, so `w = 30` rad/s, and `h = 1/240` s, so `w h = 0.125` rad.
  - `0.1 (1 - cos 0.125) = 0.780` mm.
  - `0.1 (1 - cos 0.25) = 3.109` mm.
  - `0.1 (1 - cos 0.375) = 0.1 x 0.069492 = 6.949` mm.
  - `0.1 (1 - cos 0.5) = 12.242` mm.

  So 0.78, 3.1, **6.9**, 12.2 mm is right, and 7.0 was wrong. The saved model output prints
  "formula 0.7802, 3.1088, 6.9492, 12.2417 mm; MATH.md prints 0.78, 3.1, 6.9, 12.2 mm".
  "143 to 214 rad/s, which is 0.6 to 0.9 rad per substep": 143/240 = 0.60, 214/240 = 0.89.
  Right.
- **AT-08-04's margins** (VERIFIED, `review5_at0804.py`, my own box model on the 63 runs as
  the project and review 2 define them):

  ```
  AT-08-04, 63 runs, reviewer's model: 0 fail; largest distance error 0.432 of the tolerance; largest sideways drift 0.125 of its limit
  ```

  The project's saved output: "0.432; largest drift / (0.5% of d) 0.125". AT-08-04's note,
  D-018's note, `MATH.md` 9.1 and STATUS.md all print 0.43 and 0.125, and give fix run 5's
  0.44 and 0.095 as the old reading's. The arithmetic and the labels are right. The
  tolerance itself, 1% plus `v0 h` with `h` the substep, is unchanged.

## 7. README.md against E8 (step 6)

README.md was not changed in fix run 6 (VERIFIED: empty diff outside `docs`). Its last
commit is the starter kit. What it claims:

> **Status: planning. There is no engine yet.** Nothing under "Planned" works today. (line 6)
>
> The project brief, the roadmap, the development rules and the scripts that check each
> development run. There is no engine code. (lines 10-11)

- Every claim is true (VERIFIED): `git ls-files` has no `.rs` file and no `Cargo.toml`, and
  the gate scripts exist (`tools/gate/gate.py`, `selftest.py`, `tools/guard/protect_files.py`).
- Every capability is under "Planned (not built)". None is claimed. "Identical results" is
  planned and "designed to", not claimed.
- README does not mention the Phase 1 specifications. By its own rule (line 35: "lists only
  work that passed its phase gate") it should not until Phase 1 is approved.
- **README claims nothing that does not exist.**

## 8. Gate items (step 7)

PROVISIONAL is read as `ACCEPTANCE.md` section 1 defines it. This review read only fix
run 6's diff and the sections named in the order, so most items can only be rated for that
text.

| Item | Rating | Reason |
|---|---|---|
| G1.1 ARCHITECTURE and MATH with derivations | **CANNOT TELL** | Fix run 6's changes to `MATH.md` (8.4's digit, 9.1 for m2, m3 and O-1, 9.3, 10.2, 10.4, 10.5) are right where I checked them (sections 5 and 6). I did not read ARCHITECTURE.md or the rest of MATH.md |
| G1.2 Solver comparison plan, criteria fixed in advance | **MET** for the text I checked | No hunk of the `MATH.md` diff touches 8.7 (VERIFIED). Review 4 rated it MET |
| G1.3 DETERMINISM.md | **CANNOT TELL** | Not changed in fix run 6; not read |
| G1.4 NETCODE.md | **CANNOT TELL** | Not changed; not read. Review 4's MET covered changed text only |
| G1.5 FFI.md | **CANNOT TELL** | Not changed; not read |
| G1.6 ACCEPTANCE: format, ranges, negative check | **MET in form** | The text checks pass (670). No test lost a number. The only rule change is KT-2's settle reference, on the user's order. In substance four expected failures are recorded: AT-08-03 at 60 Hz (PROVISIONAL), AT-10-08's upper bound (PROVISIONAL), AT-09-01 and KT-2 with 20 cubes with AT-14-04 (known limits, judged) |
| G1.7 PROBLEMS.md mapped | **CANNOT TELL** | Not read |
| G1.8 Benchmark plan; a fresh-context review of all documents | **NOT MET** | The plan's half holds for what I read: the result and goal cells say NOT RUN (20 times in `BENCHMARKS.md`), and fix run 6's two added sentences (B9, B15) carry no measured number. The review's half is missing: no review has read every document. This one was ordered narrow, and it lists what it did not read (section 9). **Only the user can supply it:** order a full review, or decide that the series of reviews is enough and have DECISIONS.md record it |
| E1 Outside gate report, no RED | **CANNOT TELL** | Only the user runs `report`. The in-repo `check` has no RED |
| E3 Criteria mapped in NOTES.md | **MET** | NOTES.md, "Gate criteria and evidence" |
| E8 Known limits written down; README matches what exists | **MET**, with n1 and n2 as text gaps | The limits are in NOTES.md "Known limits", STATUS.md "In Phase 8" and "In Phase 9", and in each test. Review 4's reason for NOT MET (KT-2's limit unrecorded) is fixed. README.md claims nothing that does not exist, and lists no capability. Whether README should mention the specs after approval is the user's choice, not a requirement of E8 |
| E11 Your approval | **NOT MET** | **Only the user:** yes or no on D-009 to D-018 and on the run's choices inside D-019 to D-023 (among them the tick, 60, and the three readings of the O-1 group); D-015's twenty-one differences; the lock of `ACCEPTANCE.md`; the outside report; the approval steps of PROMPTS.md |
| E2, E4 to E7, E9, E10 | N/A | Documents phase |

## 9. What I did not check

- **Documents not read:**
  - ARCHITECTURE.md, DETERMINISM.md, NETCODE.md, FFI.md, BRIEF.md and PROBLEMS.md.
  - The plain-language page, and the diff of `DECISIONS-FOR-ANDREW.md`.
  - `MATH.md` outside 1, 8.1 to 8.6, the start of 8.7, 9.1 to 9.3 and fix run 6's hunks.
  - BENCHMARKS.md beyond its two tables.
  - NOTES.md after line 410 (the plain-language part and the evidence lists), except where
    I checked a claim.
- **`check_spec_docs.py`:** I re-ran it. I did not audit its checks, including the 1,010
  changed lines of fix run 6.
- **`check_spec_math.py`:**
  - I read section V in full, U6's code around the group, `in_o1_group`, `incline_run`,
    `at0804_runs`, `push_run`'s docstring, and parts of sections B, D, G, K and O.
  - I did not read `stack_run` or `contact_run`, or the rest of the script's 1,088 changed
    lines.
  - Of the 62 checks the run kept as real I opened about 15.
- **Not modelled by me:**
  - AT-08-03's slide and tip cases, and its other start depths.
  - AT-10-08 (O-4); AT-09-01's own run of 15 cubes for 1,000 ticks; scene 5.
  - KT-2's corrected runs and pass rules 1 to 4.
  - Single precision.
- **Where my models simplify:**
  - Friction at the limit is solved by bisection, not by the five Newton steps of 9.1.
    Review 4 found the two equal to rounding for box points; I did not re-check that.
  - The incline model has no gyroscopic term.
  - The stack model keeps an interface's four corners without clipping them to the
    reference face.
  - Neither model runs the restitution pass of 9.6.
- **Any outside engine.** None was run, for KT-2 or anything else.
- **The guard and gate code**, beyond `check`.

## 10. What I am least sure about

- **My models share the project's structure:** bodies on four fixed corner points, per point
  the normal row and then friction, one solve and one relax pass. Their agreement guards
  against coding errors, not against a reading of 8.5 that all three models share.
- **The O-1 margins are thin.** Three of the five failures are 1.075 to 1.137 mm against a
  1 mm limit. An engine's count could be 3 or 8 without anything being wrong in the text.
  The group may then be too narrow or too wide (n3).
- **How fast a 20-cube stack tips is model-dependent:** 1.45 m at tick 300 in my model,
  5.6 m in the project's. Only "it tips" is robust.
- **n5 is a judgment about CLAUDE.md's intent.** I rate it minor because the protected
  thing was a folder created by the tooling and not the file. The user may read "Do not
  work around a block" more strictly.

## Verdict

**PASS with known limits.** No blocker, no major finding. Five minor findings:

- n1: spec text; KT-2's "no longer caught" names only the sink.
- n2: spec text; tick 60 is not past the sink at 20 Hz.
- n3: spec text; `b` is undefined for a box that is not square, and the group's edges are
  tight.
- n4: model check; the n = 10 margins are one model's.
- n5: process; the run applied the sub-agent's patch after the guard stopped it.

None of them changes a number or a rule. Each closes with a sentence in the text, or with
the user's answer to a question NOTES.md already asks. Gate items G1.8 and E11 stay NOT MET,
and only the user can supply them.

## Appendix A: my scripts, in full

They were written in my scratch folder and run with `python -I`. `review5_incline.py`
loads the project's model script from the throwaway clone, only to draw the same cases
(`incline_band`, `incline_cases`). `review5_at0804.py` builds its 63 runs itself and uses
only `review5_incline.py`'s box model. `review5_incline.py` is given as it stood
after one refactor (an initial velocity and a stop speed added for AT-08-04). The 950-case
run at 60 Hz was made again after the refactor, and its output is identical (Appendix B).

### `review5_stack.py`

```python
# review5_stack.py: the reviewer's own model of KT-2's stack (review 5, step 2).
# Written from MATH.md 8.1 to 8.6, 9.1, 9.2 and ACCEPTANCE.md KT-2, not from check_spec_math.py
# (its section V was not opened before these numbers were taken).
# n cubes of side 0.5 m, density 1000 (125 kg), friction 0.6 (mu_s = mu_k, so 9.3's sorting does not matter),
# restitution 0, gravity 9.81, static ground plane y = 0, cubes touching, no rotation, no gap. Sleeping off.
# Soft Step as MATH 8.5: per substep integrate velocities, warm start (stored impulses, every substep), one solve
# pass with bias (8.4: rigid speculative row for s > 0, soft row bias_rate (s + LINEAR_SLOP) clamped by
# PUSH_OUT_SPEED for s <= 0), integrate positions, one relax pass (rigid, no bias; the speculative term s/h kept,
# Box2D's way). Per point: the normal row, then friction (9.1: one 2x2 solve; at the limit the exact one-point law,
# here by bisection in double, not by 5 Newton steps; review 4 found the two equal to rounding for box points).
# Separation from the CURRENT poses each substep (8.4 as written); lever arms, normal, k and K_t from the
# tick-start pose (prepare). Manifold rebuilt each tick: reference face = the lower body's face most along the
# line to the upper body, incident face = the upper cube's face most against it, its 4 corners kept if closer
# than SPECULATIVE_MARGIN (not clipped to the reference face: a simplification, exact while the faces overlap).
# The warm start of a point is matched by (pair, corner); the friction impulse is stored as a world vector (9.2).
# Double precision. Not an engine.
import math
import sys
import time

G = 9.81
SLOP = 0.002
PUSH = 3.0
ZETA = 10.0
MARGIN = 0.02
MU = 0.6
SIDE = 0.5
HS = SIDE / 2
MASS = 1000.0 * SIDE ** 3
INV_M = 1.0 / MASS
INV_I = 6.0 / (MASS * SIDE * SIDE)      # a cube's inertia is m s^2 / 6 about every axis: no gyroscopic term


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def rot(q):
    w, x, y, z = q
    return ((1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)),
            (2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)),
            (2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)))


def mv(R, p):
    return (R[0][0] * p[0] + R[0][1] * p[1] + R[0][2] * p[2],
            R[1][0] * p[0] + R[1][1] * p[1] + R[1][2] * p[2],
            R[2][0] * p[0] + R[2][1] * p[1] + R[2][2] * p[2])


def mtv(R, p):
    return (R[0][0] * p[0] + R[1][0] * p[1] + R[2][0] * p[2],
            R[0][1] * p[0] + R[1][1] * p[1] + R[2][1] * p[2],
            R[0][2] * p[0] + R[1][2] * p[1] + R[2][2] * p[2])


def qmul(a, b):
    aw, ax, ay, az = a
    bw, bx, by, bz = b
    return (aw * bw - ax * bx - ay * by - az * bz, aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw)


def qexp_step(q, om, h):
    """q <- exp(h om / 2) q, the exact turn for a constant angular velocity (an isotropic body has no gyroscopic term)."""
    ang = h * math.sqrt(dot(om, om))
    if ang < 1e-300:
        return q
    s = math.sin(ang / 2) / (ang / h)
    d = (math.cos(ang / 2), om[0] * s, om[1] * s, om[2] * s)
    r = qmul(d, q)
    nrm = math.sqrt(dot(r[1:], r[1:]) + r[0] * r[0])
    return (r[0] / nrm, r[1] / nrm, r[2] / nrm, r[3] / nrm)


def tangents(n):
    """MATH 9.2."""
    if abs(n[0]) >= 0.57735:
        t = (n[1], -n[0], 0.0)
    else:
        t = (0.0, n[2], -n[1])
    l = math.sqrt(dot(t, t))
    t1 = (t[0] / l, t[1] / l, t[2] / l)
    return t1, cross(n, t1)


def soft(hz, h):
    w = 2 * math.pi * hz
    a1 = 2 * ZETA + h * w
    a2 = h * w * a1
    a3 = 1 / (1 + a2)
    return w / a1, a2 * a3, a3


def exact_limit(K, jstar, L):
    """9.1 at the limit: the j with |j| = L and (K + a I) j = K j*, a >= 0. Bisection in a (|j(a)| falls as a rises)."""
    if L <= 0.0:
        return (0.0, 0.0)
    y0 = K[0][0] * jstar[0] + K[0][1] * jstar[1]
    y1 = K[1][0] * jstar[0] + K[1][1] * jstar[1]
    lo, hi = 0.0, math.hypot(y0, y1) / L + 1e-300
    for _ in range(80):
        a = 0.5 * (lo + hi)
        m00, m01, m11 = K[0][0] + a, K[0][1], K[1][1] + a
        det = m00 * m11 - m01 * m01
        j0 = (m11 * y0 - m01 * y1) / det
        j1 = (m00 * y1 - m01 * y0) / det
        if j0 * j0 + j1 * j1 > L * L:
            lo = a
        else:
            hi = a
    a = hi
    m00, m01, m11 = K[0][0] + a, K[0][1], K[1][1] + a
    det = m00 * m11 - m01 * m01
    j0 = (m11 * y0 - m01 * y1) / det
    j1 = (m00 * y1 - m01 * y0) / det
    f = L / math.hypot(j0, j1)
    return (j0 * f, j1 * f)


class Stack:
    def __init__(self, n, hz, tick_hz=60.0, n_sub=4, push_top=None):
        self.n = n
        self.h = 1.0 / tick_hz / n_sub
        self.n_sub = n_sub
        self.soft = soft(hz, self.h)
        # body 0 is the static ground (its top face at y = 0); bodies 1..n are the cubes
        self.x = [(0.0, -0.5, 0.0)] + [(0.0, HS + SIDE * i, 0.0) for i in range(n)]
        self.q = [(1.0, 0.0, 0.0, 0.0)] * (n + 1)
        self.v = [(0.0, 0.0, 0.0)] * (n + 1)
        self.om = [(0.0, 0.0, 0.0)] * (n + 1)
        self.im = [0.0] + [INV_M] * n
        self.ii = [0.0] + [INV_I] * n
        self.store = {}          # (pair, corner) -> (j_n, world friction vector)
        self.push_top = push_top  # optional (first tick, last tick, force vector) on the top cube: a test input
        self.tick = 0

    # ------------------------------------------------------------------ manifold (prepare, from tick-start poses)
    def prepare(self):
        pts = []
        for b in range(1, self.n + 1):
            a = b - 1
            RB = rot(self.q[b])
            xb = self.x[b]
            if a == 0:
                nrm = (0.0, 1.0, 0.0)
                plane_pt = (0.0, 0.0, 0.0)
                RA = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
                xa = (0.0, 0.0, 0.0)  # the ground's anchors are world points (it never moves)
            else:
                RA = rot(self.q[a])
                xa = self.x[a]
                d = (xb[0] - xa[0], xb[1] - xa[1], xb[2] - xa[2])
                best = None
                for k in range(3):
                    col = (RA[0][k], RA[1][k], RA[2][k])
                    for sg in (1.0, -1.0):
                        val = sg * dot(col, d)
                        if best is None or val > best[0]:
                            best = (val, (sg * col[0], sg * col[1], sg * col[2]))
                nrm = best[1]
                plane_pt = (xa[0] + HS * nrm[0], xa[1] + HS * nrm[1], xa[2] + HS * nrm[2])
            # incident face of b: its face most against nrm
            best = None
            for k in range(3):
                col = (RB[0][k], RB[1][k], RB[2][k])
                for sg in (1.0, -1.0):
                    val = sg * dot(col, nrm)
                    if best is None or val < best[0]:
                        best = (val, k, sg)
            _, kf, sgf = best
            corners = []
            for s1 in (-1.0, 1.0):
                for s2 in (-1.0, 1.0):
                    c = [0.0, 0.0, 0.0]
                    c[kf] = sgf * HS
                    o = [i for i in range(3) if i != kf]
                    c[o[0]] = s1 * HS
                    c[o[1]] = s2 * HS
                    corners.append(((kf, sgf, s1, s2), tuple(c)))
            t1, t2 = tangents(nrm)
            ima, iia, imb, iib = self.im[a], self.ii[a], self.im[b], self.ii[b]
            for key, cb in corners:
                p = mv(RB, cb)
                p = (p[0] + xb[0], p[1] + xb[1], p[2] + xb[2])
                s0 = dot(nrm, (p[0] - plane_pt[0], p[1] - plane_pt[1], p[2] - plane_pt[2]))
                if s0 >= MARGIN:
                    continue
                pa = (p[0] - s0 * nrm[0], p[1] - s0 * nrm[1], p[2] - s0 * nrm[2])
                ra = (pa[0] - xa[0], pa[1] - xa[1], pa[2] - xa[2]) if a else (0.0, 0.0, 0.0)
                rb = (p[0] - xb[0], p[1] - xb[1], p[2] - xb[2])
                ra_body = mtv(RA, ra) if a else pa
                rb_body = cb
                ran, rbn = cross(ra, nrm), cross(rb, nrm)
                kn = ima + imb + iia * dot(ran, ran) + iib * dot(rbn, rbn)
                ra1, ra2, rb1, rb2 = cross(ra, t1), cross(ra, t2), cross(rb, t1), cross(rb, t2)
                k11 = ima + imb + iia * dot(ra1, ra1) + iib * dot(rb1, rb1)
                k22 = ima + imb + iia * dot(ra2, ra2) + iib * dot(rb2, rb2)
                k12 = iia * dot(ra1, ra2) + iib * dot(rb1, rb2)
                det = k11 * k22 - k12 * k12
                Kt = ((k11, k12), (k12, k22))
                Kti = ((k22 / det, -k12 / det), (-k12 / det, k11 / det))
                jn, Jt = self.store.get((b, key), (0.0, (0.0, 0.0, 0.0)))
                pts.append({"a": a, "b": b, "key": key, "n": nrm, "t1": t1, "t2": t2, "ra": ra, "rb": rb,
                            "ra_body": ra_body, "rb_body": rb_body, "kn": kn, "Kt": Kt, "Kti": Kti,
                            "jn": jn, "j1": dot(Jt, t1), "j2": dot(Jt, t2)})
        self.pts = pts

    # ------------------------------------------------------------------ helpers
    def apply(self, p, P):
        a, b = p["a"], p["b"]
        if a:
            va, oa = self.v[a], self.om[a]
            c = cross(p["ra"], P)
            self.v[a] = (va[0] - INV_M * P[0], va[1] - INV_M * P[1], va[2] - INV_M * P[2])
            self.om[a] = (oa[0] - INV_I * c[0], oa[1] - INV_I * c[1], oa[2] - INV_I * c[2])
        vb, ob = self.v[b], self.om[b]
        c = cross(p["rb"], P)
        self.v[b] = (vb[0] + INV_M * P[0], vb[1] + INV_M * P[1], vb[2] + INV_M * P[2])
        self.om[b] = (ob[0] + INV_I * c[0], ob[1] + INV_I * c[1], ob[2] + INV_I * c[2])

    def vrel(self, p):
        a, b = p["a"], p["b"]
        ob, vb = self.om[b], self.v[b]
        wb = cross(ob, p["rb"])
        r = (vb[0] + wb[0], vb[1] + wb[1], vb[2] + wb[2])
        if a:
            oa, va = self.om[a], self.v[a]
            wa = cross(oa, p["ra"])
            r = (r[0] - va[0] - wa[0], r[1] - va[1] - wa[1], r[2] - va[2] - wa[2])
        return r

    def separation(self, p):
        a, b = p["a"], p["b"]
        pb = mv(rot(self.q[b]), p["rb_body"])
        pb = (pb[0] + self.x[b][0], pb[1] + self.x[b][1], pb[2] + self.x[b][2])
        if a:
            pa = mv(rot(self.q[a]), p["ra_body"])
            pa = (pa[0] + self.x[a][0], pa[1] + self.x[a][1], pa[2] + self.x[a][2])
        else:
            pa = p["ra_body"]
        return dot(p["n"], (pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]))

    def solve(self, use_bias):
        h = self.h
        bias_rate, ms_soft, is_soft = self.soft
        for p in self.pts:
            n = p["n"]
            s = self.separation(p)
            vr = self.vrel(p)
            vn = dot(n, vr)
            if s > 0:
                bias, ms, isc = s / h, 1.0, 0.0
            elif use_bias:
                bias, ms, isc = max(bias_rate * (s + SLOP), -PUSH), ms_soft, is_soft
            else:
                bias, ms, isc = 0.0, 1.0, 0.0
            dj = -ms / p["kn"] * (vn + bias) - isc * p["jn"]
            new = max(p["jn"] + dj, 0.0)
            dj = new - p["jn"]
            p["jn"] = new
            if dj:
                self.apply(p, (dj * n[0], dj * n[1], dj * n[2]))
            # friction, 9.1
            vr = self.vrel(p)
            t1, t2 = p["t1"], p["t2"]
            s1, s2 = dot(vr, t1), dot(vr, t2)
            Ki = p["Kti"]
            js1 = p["j1"] - (Ki[0][0] * s1 + Ki[0][1] * s2)
            js2 = p["j2"] - (Ki[1][0] * s1 + Ki[1][1] * s2)
            L = MU * p["jn"]
            if js1 * js1 + js2 * js2 <= L * L:
                n1, n2 = js1, js2
            else:
                n1, n2 = exact_limit(p["Kt"], (js1, js2), L)
            d1, d2 = n1 - p["j1"], n2 - p["j2"]
            p["j1"], p["j2"] = n1, n2
            if d1 or d2:
                self.apply(p, (d1 * t1[0] + d2 * t2[0], d1 * t1[1] + d2 * t2[1], d1 * t1[2] + d2 * t2[2]))

    def step(self):
        self.tick += 1
        self.prepare()
        h = self.h
        for _ in range(self.n_sub):
            for i in range(1, self.n + 1):
                v = self.v[i]
                fy = -G * h
                fx = fz = 0.0
                if self.push_top and i == self.n and self.push_top[0] <= self.tick <= self.push_top[1]:
                    F = self.push_top[2]
                    fx, fy, fz = fx + F[0] * INV_M * h, fy + F[1] * INV_M * h, fz + F[2] * INV_M * h
                self.v[i] = (v[0] + fx, v[1] + fy, v[2] + fz)
            for p in self.pts:      # warm start, every substep (8.5)
                jn = p["jn"]
                n, t1, t2 = p["n"], p["t1"], p["t2"]
                P = (jn * n[0] + p["j1"] * t1[0] + p["j2"] * t2[0], jn * n[1] + p["j1"] * t1[1] + p["j2"] * t2[1],
                     jn * n[2] + p["j1"] * t1[2] + p["j2"] * t2[2])
                self.apply(p, P)
            self.solve(True)
            for i in range(1, self.n + 1):
                x, v = self.x[i], self.v[i]
                self.x[i] = (x[0] + h * v[0], x[1] + h * v[1], x[2] + h * v[2])
                self.q[i] = qexp_step(self.q[i], self.om[i], h)
            self.solve(False)
        self.store = {}
        for p in self.pts:
            t1, t2 = p["t1"], p["t2"]
            self.store[(p["b"], p["key"])] = (p["jn"], (p["j1"] * t1[0] + p["j2"] * t2[0],
                                                         p["j1"] * t1[1] + p["j2"] * t2[1],
                                                         p["j1"] * t1[2] + p["j2"] * t2[2]))


def dist(a, b):
    return math.sqrt((a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2)


def settle_verdict(start, settled, end_x, end_v, end_om, from_settled=True):
    """KT-2's settle rule at one end tick: every cube below 0.01 m/s and 0.01 rad/s and within 0.05 m of its reference."""
    ref = settled if from_settled else start
    d = max(dist(end_x[i], ref[i]) for i in range(len(ref)))
    sp = max(math.sqrt(dot(v, v)) for v in end_v)
    so = max(math.sqrt(dot(o, o)) for o in end_om)
    return (d <= 0.05 and sp < 0.01 and so < 0.01), d, sp, so


def run(n, hz, tick_hz=60.0, ticks=600, n_sub=4, push_top=None, trace=False):
    st = Stack(n, hz, tick_hz, n_sub, push_top)
    start = [st.x[i] for i in range(1, n + 1)]
    rec = {}
    tops = []
    for t in range(1, ticks + 1):
        st.step()
        tops.append(st.x[n])
        if t in (60, 300, 600) or trace:
            rec[t] = ([st.x[i] for i in range(1, n + 1)], [st.v[i] for i in range(1, n + 1)],
                      [st.om[i] for i in range(1, n + 1)])
    return start, rec, tops
```

### `review5_kt2.py`

```python
# review5_kt2.py: KT-2's new settle rule (D-023 point 1) on the reviewer's own models (review 5, step 2).
#   part 1: statics of the sink, from MATH 8.3 (depth = F k / w^2, plus LINEAR_SLOP per contact row)
#   part 2: a one-dimensional model of the sink alone (one soft row per interface, k = 1/m_a + 1/m_b, Soft Step)
#   part 3: review5_stack.py (3D, four corners per interface) at every contact frequency of MATH 8.7
#   part 4: does the rule still catch a stack that creeps, tips or still moves? and what does it no longer catch?
# Usage: python -I review5_kt2.py [part ...]
import math
import sys
import time
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # -I drops the script's folder; this one is mine
import review5_stack as S

G, SLOP, ZETA, PUSH = 9.81, 0.002, 10.0, 3.0
HZ_LIST = (20, 30, 45, 60)          # MATH 8.7, candidate S, the tuned contact frequency
parts = set(sys.argv[1:]) or {"1", "2", "3", "4"}


def statics(n, hz):
    w = 2 * math.pi * hz
    return n * n * G / (w * w) + n * SLOP


if "1" in parts:
    print("part 1: statics, sink of the top cube = n^2 g / w^2 + n LINEAR_SLOP (mm)")
    print("   n   " + "".join("%8d Hz" % hz for hz in HZ_LIST))
    for n in (10, 20):
        print("  %2d   " % n + "".join("%11.1f" % (1000 * statics(n, hz)) for hz in HZ_LIST))
    # the per-interface sum, written out, as a cross-check of the closed form
    for n in (10, 20):
        for hz in (30, 60):
            w = 2 * math.pi * hz
            tot = n * G / w ** 2 + SLOP + sum(2 * (n - i) * G / w ** 2 + SLOP for i in range(1, n))
            print("  sum over interfaces, n=%d, %d Hz: %.2f mm (closed form %.2f mm)" % (n, hz, 1000 * tot, 1000 * statics(n, hz)))


def sink1d(n, hz, tick_hz, n_sub=4, ticks=600):
    """1D: bodies 1..n of mass 1 (the depth does not depend on mass), rows i = 0..n-1 between body i and i+1
    (body 0 the ground). Soft Step: gravity, warm start, soft solve, positions, rigid relax."""
    h = 1.0 / tick_hz / n_sub
    w = 2 * math.pi * hz
    a1 = 2 * ZETA + h * w
    a2 = h * w * a1
    a3 = 1 / (1 + a2)
    br, ms_, is_ = w / a1, a2 * a3, a3
    y = [0.0] * (n + 1)         # displacement of each cube from where it was placed (ground fixed)
    v = [0.0] * (n + 1)
    j = [0.0] * n
    im = [0.0] + [1.0] * n
    out = {}
    for t in range(1, ticks + 1):
        for _ in range(n_sub):
            for i in range(1, n + 1):
                v[i] -= G * h
            for r in range(n):
                v[r] -= im[r] * j[r]
                v[r + 1] += im[r + 1] * j[r]
            for use_bias in (True, False):
                if not use_bias:
                    for i in range(1, n + 1):
                        y[i] += h * v[i]
                for r in range(n):
                    k = im[r] + im[r + 1]
                    s = y[r + 1] - y[r]              # placed touching: the separation is the change in the gap
                    vc = v[r + 1] - v[r]
                    if s > 0:
                        b, m1, m2 = s / h, 1.0, 0.0
                    elif use_bias:
                        b, m1, m2 = max(br * (s + SLOP), -PUSH), ms_, is_
                    else:
                        b, m1, m2 = 0.0, 1.0, 0.0
                    dj = -m1 / k * (vc + b) - m2 * j[r]
                    new = max(j[r] + dj, 0.0)
                    dj = new - j[r]
                    j[r] = new
                    v[r] -= im[r] * dj
                    v[r + 1] += im[r + 1] * dj
        out[t] = (y[n], v[n], max(abs(x) for x in v))
    return out


if "2" in parts:
    print("\npart 2: 1D model of the sink alone; the top cube: sink at the end (tick 600), what is left at tick 60, speed at tick 60")
    print("  tick rate  n   contact   sink@600 mm  statics mm   left@60 mm  left@30 mm  left@120 mm  |v|@60 m/s   from tick 60 to 300 mm")
    for tick_hz in (60, 30):
        for n in (10, 20):
            for hz in HZ_LIST:
                o = sink1d(n, hz, tick_hz)
                end = -o[600][0]
                left = lambda t: (-o[600][0]) - (-o[t][0])
                print("  %5d Hz  %2d  %4d Hz   %10.2f   %10.2f   %10.3f  %10.2f  %11.4f  %10.5f   %10.3f" % (
                    tick_hz, n, hz, 1000 * end, 1000 * statics(n, hz), 1000 * left(60), 1000 * left(30), 1000 * left(120),
                    abs(o[60][1]), 1000 * abs(o[300][0] - o[60][0])))


def show(tag, n, hz, tick_hz, start, rec, tops):
    x60 = rec[60][0]
    out = []
    for T in (300, 600):
        xs, vs, oms = rec[T]
        ok_new, d_new, sp, so = S.settle_verdict(start, x60, xs, vs, oms, True)
        ok_old, d_old, _, _ = S.settle_verdict(start, x60, xs, vs, oms, False)
        out.append((T, ok_new, d_new, ok_old, d_old, sp, so))
    lat = max(math.hypot(x[0], x[2]) for x in rec[600][0])
    sink60 = -(rec[60][0][-1][1] - start[-1][1])
    res = []
    for T, okn, dn, oko, do, sp, so in out:
        res.append("t%d new:%s %.1fmm old:%s %.1fmm |v|%.4f |w|%.4f" % (T, "settled" if okn else "NOT", 1000 * dn,
                                                                       "settled" if oko else "NOT", 1000 * do, sp, so))
    print("  %-10s n=%2d %2d Hz contacts, %d Hz ticks: top sank %.2f mm by tick 60 (statics %.2f); %s; first try %s, retry %s; largest sideways at 600: %.1f mm" % (
        tag, n, hz, tick_hz, 1000 * sink60, 1000 * statics(n, hz), " | ".join(res),
        "settled" if out[0][1] else "did not", "settled" if out[1][1] else "did not", 1000 * lat))
    return out


if "3" in parts:
    print("\npart 3: 3D model (review5_stack.py), KT-2's scene, 4 substeps, 600 ticks; rule of D-023 (new) and the old rule")
    for tick_hz in (60,):
        for n in (10, 20):
            for hz in HZ_LIST:
                t0 = time.time()
                start, rec, tops = S.run(n, hz, tick_hz, 600)
                show("as KT-2", n, hz, tick_hz, start, rec, tops)
                sys.stdout.flush()

if "4" in parts:
    print("\npart 4: what the rule catches. 10 cubes, 30 Hz contacts, 60 Hz ticks (the run that settles in part 3)")
    # (a) a slide after tick 60: a sideways force of 1.4 m g on the top cube in ticks 100 to 106 (it slides, then friction stops it)
    F = (1.4 * S.MASS * G, 0.0, 0.0)
    for tag, push in (("push t100-106", (100, 106, F)), ("push t30-36", (30, 36, F)), ("push t280-300", (280, 300, (0.75 * S.MASS * G, 0, 0)))):
        start, rec, tops = S.run(10, 30, 60.0, 600, push_top=push)
        show(tag, 10, 30, 60.0, start, rec, tops)
        sys.stdout.flush()
```

### `review5_kt2_blind.py`

```python
# review5_kt2_blind.py: motion that ends before tick 60 (review 5, step 2). A sideways push on the top cube early in
# the settle, on review5_stack.py's model; the new rule (from the pose at tick 60) against the old (from the start).
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import review5_stack as S

G = S.G
for hz in (45, 60):
    for f, t0, t1 in ((1.0, 10, 15), (1.1, 10, 15), (1.2, 10, 15), (1.2, 40, 45)):
        F = (f * S.MASS * G, 0.0, 0.0)
        start, rec, tops = S.run(10, hz, 60.0, 600, push_top=(t0, t1, F))
        x60 = rec[60][0]
        top60 = x60[-1]
        moved60 = math.hypot(top60[0] - start[-1][0], top60[2] - start[-1][2])
        line = []
        for T in (300, 600):
            xs, vs, oms = rec[T]
            okn, dn, sp, so = S.settle_verdict(start, x60, xs, vs, oms, True)
            oko, do, _, _ = S.settle_verdict(start, x60, xs, vs, oms, False)
            line.append("t%d new %s %.1f mm, old %s %.1f mm, |v| %.4f" % (T, "settled" if okn else "NOT", 1000 * dn, "settled" if oko else "NOT", 1000 * do, sp))
        print("10 cubes, %d Hz contacts, push %.1f m g on the top cube in ticks %d-%d: top cube %.1f mm sideways by tick 60; %s" % (hz, f, t0, t1, 1000 * moved60, "; ".join(line)))
        sys.stdout.flush()
```

### `review5_kt2_shift.py`

```python
# review5_kt2_shift.py: the settle rule on one trace of review5_stack.py (10 cubes, 45 Hz contacts, 60 Hz ticks, which
# settles) with a made-up sideways move added: every cube shifted along x by s(t) = 60 mm * min(t, 50) / 50, so the
# move is over at tick 50 and the stack then lies as still as the model's. Speeds are the model's own (the shift's
# speed is zero after tick 50). The rule of D-023 (from the pose at tick 60) and the rule up to fix run 5 (from the start).
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import review5_stack as S
start, rec, _ = S.run(10, 45, 60.0, 300)
def shifted(xs, t):
    d = 0.060 * min(t, 50) / 50
    return [(x[0] + d, x[1], x[2]) for x in xs]
x60 = shifted(rec[60][0], 60)
xs, vs, oms = rec[300]
xs = shifted(xs, 300)
for name, sett in (("rule of D-023 (from the pose at tick 60)", True), ("rule up to fix run 5 (from the start)", False)):
    ok, d, sp, so = S.settle_verdict(start, x60, xs, vs, oms, sett)
    print("%s: %s; largest distance %.1f mm, speed %.4f m/s, %.4f rad/s" % (name, "settled" if ok else "DID NOT SETTLE", 1000 * d, sp, so))
```

### `review5_incline.py`

```python
# review5_incline.py: the reviewer's own model of AT-08-03's stay cases (review 5, step 3).
# Written from MATH.md 8.1 to 8.6, 9.1 to 9.3 and ACCEPTANCE.md AT-08-03 (Setup: at rest, base parallel, LINEAR_SLOP
# deep; stay rule: under 1 mm in the 0.5 s settling and under 1 mm in the 5 s after it, distances in 3D).
# Only the CASE LIST is taken from the project (its seeded generators incline_band / incline_cases, loaded from a
# throwaway clone); no function of the project's model is called for a result.
# One box on its four bottom corners against the static plane y = 0; the incline is the gravity vector turned
# (case = (kind, theta, mu_s, mu_k, half extents, yaw), as the project's cases are written).
# Contact as MATH 8.4 writes it: the separation from the CURRENT pose each substep; s > 0 rigid speculative (bias s/h);
# s <= 0 soft, bias max(bias_rate (s + LINEAR_SLOP), -PUSH_OUT_SPEED). Normal n, lever arms, k and K_t from the
# tick-start pose. Per point: normal row, then friction (9.1; at the limit the exact one-point law by bisection).
# 9.3: each point sorted once per tick from its slip speed at the tick start and its stored flag.
# Warm start every substep; one solve and one relax pass (relax: rigid, no bias, speculative term kept) per substep.
# The box's inertia is the full diagonal one, turned to world at the tick start; no gyroscopic term (the box is at
# rest or nearly so; a simplification). Double precision. Not an engine.
import importlib.util
import math
import os
import random
import sys
import time

G = 9.81
SLOP = 0.002
PUSH = 3.0
ZETA = 10.0
HERTZ = 30.0
MARGIN = 0.02
STATIC_SPEED = 0.01


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def rot(q):
    w, x, y, z = q
    return ((1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)),
            (2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)),
            (2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)))


def mv(R, p):
    return (R[0][0] * p[0] + R[0][1] * p[1] + R[0][2] * p[2],
            R[1][0] * p[0] + R[1][1] * p[1] + R[1][2] * p[2],
            R[2][0] * p[0] + R[2][1] * p[1] + R[2][2] * p[2])


def qstep(q, om, h):
    ang = h * math.sqrt(dot(om, om))
    if ang < 1e-300:
        return q
    s = math.sin(ang / 2) / (ang / h)
    dw, dx, dy, dz = math.cos(ang / 2), om[0] * s, om[1] * s, om[2] * s
    w, x, y, z = q
    r = (dw * w - dx * x - dy * y - dz * z, dw * x + dx * w + dy * z - dz * y,
         dw * y - dx * z + dy * w + dz * x, dw * z + dx * y - dy * x + dz * w)
    l = math.sqrt(r[0] ** 2 + r[1] ** 2 + r[2] ** 2 + r[3] ** 2)
    return (r[0] / l, r[1] / l, r[2] / l, r[3] / l)


def soft(hz, h):
    w = 2 * math.pi * hz
    a1 = 2 * ZETA + h * w
    a2 = h * w * a1
    a3 = 1 / (1 + a2)
    return w / a1, a2 * a3, a3


def exact_limit(K, js, L):
    if L <= 0.0:
        return (0.0, 0.0)
    y0 = K[0] * js[0] + K[1] * js[1]
    y1 = K[1] * js[0] + K[2] * js[1]
    lo, hi = 0.0, math.hypot(y0, y1) / L + 1e-300
    for _ in range(90):
        a = 0.5 * (lo + hi)
        m00, m11 = K[0] + a, K[2] + a
        det = m00 * m11 - K[1] * K[1]
        j0, j1 = (m11 * y0 - K[1] * y1) / det, (m00 * y1 - K[1] * y0) / det
        if j0 * j0 + j1 * j1 > L * L:
            lo = a
        else:
            hi = a
    m00, m11 = K[0] + hi, K[2] + hi
    det = m00 * m11 - K[1] * K[1]
    j0, j1 = (m11 * y0 - K[1] * y1) / det, (m00 * y1 - K[1] * y0) / det
    f = L / math.hypot(j0, j1)
    return (j0 * f, j1 * f)


def stay_run(case, tick_hz, n_sub=4, start_depth=SLOP, settle=0.5, after=5.0):
    """Returns (largest move after the settling, largest move in the settling), in metres, 3D distances."""
    _, th, mu_s, mu_k, half, yaw = case
    grav = (G * math.sin(th) * math.cos(yaw), -G * math.cos(th), G * math.sin(th) * math.sin(yaw))
    n_settle = int(round(settle * tick_hz))
    places = box_run(half, mu_s, mu_k, grav, (0.0, 0.0, 0.0), tick_hz, n_settle + int(round(after * tick_hz)), n_sub, start_depth)
    d = lambda a, b: math.sqrt((a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2)
    p0, p1 = places[0], places[n_settle]
    return max(d(p, p1) for p in places[n_settle:]), max(d(p, p0) for p in places[:n_settle + 1])


def box_run(half, mu_s, mu_k, grav, v_init, tick_hz, n_total, n_sub=4, start_depth=SLOP, stop_speed=None):
    """The box's centre at the start and after each tick. stop_speed: end after the first tick whose end speed is below it."""
    hx, hy, hz = half
    m = 1000.0 * 8 * hx * hy * hz
    im = 1.0 / m
    Ib = (m / 3 * (hy * hy + hz * hz), m / 3 * (hx * hx + hz * hz), m / 3 * (hx * hx + hy * hy))
    iIb = (1 / Ib[0], 1 / Ib[1], 1 / Ib[2])
    h = 1.0 / tick_hz / n_sub
    br, ms_soft, is_soft = soft(HERTZ, h)
    x = (0.0, hy - start_depth, 0.0)
    q = (1.0, 0.0, 0.0, 0.0)
    v = tuple(v_init)
    om = (0.0, 0.0, 0.0)
    n = (0.0, 1.0, 0.0)
    t1 = (0.0, 0.0, -1.0)            # MATH 9.2 for n = +y: |n.x| < 0.57735, t1 = normalize(0, n.z, -n.y)
    t2 = cross(n, t1)
    corners = [(sx * hx, -hy, sz * hz) for sx in (-1.0, 1.0) for sz in (-1.0, 1.0)]
    store = {}                         # corner -> (j_n, world friction vector, slipped flag)
    places = [x]
    for tick in range(n_total):
        R = rot(q)
        # world inverse inertia, R diag(iIb) R^T
        Iw = [[sum(R[i][k] * iIb[k] * R[j][k] for k in range(3)) for j in range(3)] for i in range(3)]
        pts = []
        for ci, cb in enumerate(corners):
            r = mv(R, cb)
            p = (x[0] + r[0], x[1] + r[1], x[2] + r[2])
            if p[1] >= MARGIN:
                continue
            rn, r1, r2 = cross(r, n), cross(r, t1), cross(r, t2)
            Irn, Ir1, Ir2 = mv(Iw, rn), mv(Iw, r1), mv(Iw, r2)
            kn = im + dot(rn, Irn)
            K = (im + dot(r1, Ir1), dot(r1, Ir2), im + dot(r2, Ir2))
            det = K[0] * K[2] - K[1] * K[1]
            Ki = (K[2] / det, -K[1] / det, K[0] / det)
            jn, Jt, slipped = store.get(ci, (0.0, (0.0, 0.0, 0.0), False))
            new = ci not in store
            # 9.3: the slip speed at this tick start, read from state
            wr = cross(om, r)
            vp = (v[0] + wr[0], v[1] + wr[1], v[2] + wr[2])
            vt = math.hypot(dot(vp, t1), dot(vp, t2))
            above = vt > STATIC_SPEED
            kinetic = above and (slipped or new)
            pts.append([ci, cb, r, rn, r1, r2, Irn, Ir1, Ir2, kn, K, Ki, jn, dot(Jt, t1), dot(Jt, t2),
                        mu_k if kinetic else mu_s, above])
        for _ in range(n_sub):
            v = (v[0] + grav[0] * h, v[1] + grav[1] * h, v[2] + grav[2] * h)
            for P in pts:                                    # warm start
                jn, j1, j2 = P[12], P[13], P[14]
                F = (jn * n[0] + j1 * t1[0] + j2 * t2[0], jn * n[1] + j1 * t1[1] + j2 * t2[1], jn * n[2] + j1 * t1[2] + j2 * t2[2])
                Ir = mv(Iw, cross(P[2], F))
                v = (v[0] + im * F[0], v[1] + im * F[1], v[2] + im * F[2])
                om = (om[0] + Ir[0], om[1] + Ir[1], om[2] + Ir[2])
            for use_bias in (True, False):
                if not use_bias:
                    x = (x[0] + h * v[0], x[1] + h * v[1], x[2] + h * v[2])
                    q = qstep(q, om, h)
                    Rc = rot(q)
                for P in pts:
                    r = P[2]
                    # separation from the current pose (8.4); in the solve pass the pose is the substep start's
                    rc = mv(Rc, P[1]) if not use_bias else mv(rot(q), P[1])
                    s = x[1] + rc[1]
                    wr = cross(om, r)
                    vn = v[1] + wr[1]
                    if s > 0:
                        bias, ms, isc = s / h, 1.0, 0.0
                    elif use_bias:
                        bias, ms, isc = max(br * (s + SLOP), -PUSH), ms_soft, is_soft
                    else:
                        bias, ms, isc = 0.0, 1.0, 0.0
                    dj = -ms / P[9] * (vn + bias) - isc * P[12]
                    nj = max(P[12] + dj, 0.0)
                    dj = nj - P[12]
                    P[12] = nj
                    if dj:
                        v = (v[0], v[1] + im * dj, v[2])
                        Irn = P[6]
                        om = (om[0] + dj * Irn[0], om[1] + dj * Irn[1], om[2] + dj * Irn[2])
                    # friction 9.1
                    wr = cross(om, r)
                    vp = (v[0] + wr[0], v[1] + wr[1], v[2] + wr[2])
                    s1, s2 = dot(vp, t1), dot(vp, t2)
                    Ki = P[11]
                    js1 = P[13] - (Ki[0] * s1 + Ki[1] * s2)
                    js2 = P[14] - (Ki[1] * s1 + Ki[2] * s2)
                    L = P[15] * P[12]
                    if js1 * js1 + js2 * js2 <= L * L:
                        n1, n2 = js1, js2
                    else:
                        n1, n2 = exact_limit(P[10], (js1, js2), L)
                    d1, d2 = n1 - P[13], n2 - P[14]
                    P[13], P[14] = n1, n2
                    if d1 or d2:
                        Fv = (d1 * t1[0] + d2 * t2[0], d1 * t1[1] + d2 * t2[1], d1 * t1[2] + d2 * t2[2])
                        v = (v[0] + im * Fv[0], v[1] + im * Fv[1], v[2] + im * Fv[2])
                        I1, I2 = P[7], P[8]
                        om = (om[0] + d1 * I1[0] + d2 * I2[0], om[1] + d1 * I1[1] + d2 * I2[1], om[2] + d1 * I1[2] + d2 * I2[2])
        store = {}
        for P in pts:
            store[P[0]] = (P[12], (P[13] * t1[0] + P[14] * t2[0], P[13] * t1[1] + P[14] * t2[1], P[13] * t1[2] + P[14] * t2[2]), P[16])
        places.append(x)
        if stop_speed is not None and math.sqrt(dot(v, v)) < stop_speed:
            break
    return places


def load_project(path):
    spec = importlib.util.spec_from_file_location("project_check_spec_math", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def in_group(c):
    """D-023 point 2 as ACCEPTANCE.md section 1 writes it: c >= 0.94 b / (1.5 max(tan, mu_k)), b the smaller base side
    (as the project's cases are drawn); slope under 19 degrees; tan / mu_s above 0.86."""
    tan = math.tan(c[1])
    tallest = 2 * min(c[4][0], c[4][2]) / (1.5 * max(tan, c[3]))
    return 2 * c[4][1] >= 0.94 * tallest and math.degrees(c[1]) < 19.0 and tan / c[2] > 0.86


if __name__ == "__main__":
    proj = load_project(sys.argv[1])
    rates = [int(a) for a in sys.argv[2:]] or [60, 120]
    strata = [("A", proj.incline_band(random.Random(2201), 150, 0.2, 0.9)),
              ("B", proj.incline_band(random.Random(2202), 200, 0.85, 0.9)),
              ("C", proj.incline_band(random.Random(2203), 100, 0.9, 0.9)),
              ("D1", proj.incline_band(random.Random(2204), 40, 0.85, 0.9, kinetic=(0.5, 0.5))),
              ("D2", proj.incline_band(random.Random(2205), 40, 0.85, 0.9, room=(1.0, 1.0))),
              ("E1", proj.incline_band(random.Random(2206), 40, 0.9, 0.9, kinetic=(0.5, 0.5))),
              ("E2", proj.incline_band(random.Random(2207), 40, 0.9, 0.9, room=(1.0, 1.0))),
              ("E3", proj.incline_band(random.Random(2208), 40, 0.85, 0.9, kinetic=(0.5, 0.5), room=(1.0, 1.0))),
              ("F", proj.incline_band(random.Random(2209), 60, 0.2, 0.85, room=(1.0, 1.0)))]
    strata += [("K%d" % s, proj.incline_cases(random.Random(s), 60, edge=True)) for s in (7, 11, 12, 13)]
    allc = [(k, i, c) for k, cs in strata for i, c in enumerate(cs)]
    print("review5_incline.py, Python", sys.version.split()[0], "; cases:", len(allc), "; stay cases:", sum(c[0] == "stay" for _, _, c in allc))
    grp = [(k, i) for k, i, c in allc if in_group(c)]
    print("in the group of D-023 point 2:", len(grp), "; by row:", {k: sum(1 for kk, _ in grp if kk == k) for k, _ in strata})
    # boundary: how near the group's three edges are the cases, and which side
    for hz in rates:
        t0 = time.time()
        fails = []
        worst = (0.0, 0.0)
        for k, i, c in allc:
            a, d = stay_run(c, hz)
            worst = (max(worst[0], a), max(worst[1], d))
            if a >= 1e-3 or d >= 1e-3:
                tan = math.tan(c[1])
                share = 2 * c[4][1] / (2 * min(c[4][0], c[4][2]) / (1.5 * max(tan, c[3])))
                fails.append((k, i, a, d, in_group(c), share, math.degrees(c[1]), tan / c[2], c[3] / c[2]))
        inside = sum(1 for f in fails if f[4])
        print("%d Hz: %d of %d fail (%d slide on after the settling); in the group %d, outside it %d; largest move after %.3f mm, in the settling %.3f mm; %.0f s" % (
            hz, len(fails), len(allc), sum(f[2] >= 1e-3 for f in fails), inside, len(fails) - inside, 1000 * worst[0], 1000 * worst[1], time.time() - t0))
        for f in fails:
            print("   fails: %s[%d] in group %s: after %.3f mm, settling %.3f mm; height %.5f of the tallest; slope %.2f deg; tan/mu_s %.4f; mu_k/mu_s %.3f" % (
                f[0], f[1], f[4], 1000 * f[2], 1000 * f[3], f[5], f[6], f[7], f[8]))
        sys.stdout.flush()
```

### `review5_at0804.py`

```python
# review5_at0804.py: AT-08-04's 63 modelled runs on the reviewer's own box model (review 5, step 5).
# The 63 runs as review 2 and the project define them (three boxes that cannot tip; (v0, mu) = (1, 0.9), (5, 0.5),
# (10, 0.1); directions 0 to 90 degrees in steps of 15); the box starts LINEAR_SLOP deep with velocity v0 along the
# direction; the run ends after the first tick whose end speed is below 1e-3 m/s. AT-08-04: d = v0^2 / (2 mu g)
# within 1% + v0 h (h the substep, 1/240 s), sideways drift under 0.5% of d. 60 Hz ticks, 4 substeps.
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import review5_incline as R
g = 9.81
worst_e = worst_side = 0.0
fails = 0
for half in ((0.25, 0.25, 0.25), (0.5, 0.1, 0.25), (1.0, 0.1, 0.2)):
    for v0, mu in ((1.0, 0.9), (5.0, 0.5), (10.0, 0.1)):
        ref = v0 * v0 / (2 * mu * g)
        for deg in range(0, 91, 15):
            ux, uz = math.cos(math.radians(deg)), math.sin(math.radians(deg))
            pl = R.box_run(half, mu, mu, (0.0, -g, 0.0), (v0 * ux, 0.0, v0 * uz), 60, 20000, stop_speed=1e-3)
            dx, dz = pl[-1][0] - pl[0][0], pl[-1][2] - pl[0][2]
            along, side = dx * ux + dz * uz, -dx * uz + dz * ux
            e = abs(along - ref) / (0.01 * ref + v0 / 240)
            es = abs(side) / (0.005 * abs(along))
            fails += e > 1 or es > 1
            worst_e, worst_side = max(worst_e, e), max(worst_side, es)
print("AT-08-04, 63 runs, reviewer's model: %d fail; largest distance error %.3f of the tolerance; largest sideways drift %.3f of its limit" % (fails, worst_e, worst_side))
```

### `review5_kappa.py`

```python
# review5_kappa.py: condition number of the 3x3 point matrix K = 1/m I + [r]x^T I^-1 [r]x of one uniform box (against a
# static body) for a corner moved `out` metres out of a face (review 5, step 4, finding m2). Eigenvalues of the symmetric
# 3x3 by the closed trigonometric form. Sides drawn uniformly in the stated range, 3,000 boxes, any corner, any of the
# three faces at that corner.
import math, random, sys

def eig3(a):
    (a11, a12, a13), (_, a22, a23), (_, _, a33) = a
    p1 = a12 * a12 + a13 * a13 + a23 * a23
    q = (a11 + a22 + a33) / 3
    p2 = (a11 - q) ** 2 + (a22 - q) ** 2 + (a33 - q) ** 2 + 2 * p1
    p = math.sqrt(p2 / 6)
    if p == 0:
        return (q, q, q)
    b = [[(a[i][j] - (q if i == j else 0)) / p for j in range(3)] for i in range(3)]
    r = (b[0][0] * (b[1][1] * b[2][2] - b[1][2] * b[2][1]) - b[0][1] * (b[1][0] * b[2][2] - b[1][2] * b[2][0])
         + b[0][2] * (b[1][0] * b[2][1] - b[1][1] * b[2][0])) / 2
    phi = math.acos(max(-1.0, min(1.0, r))) / 3
    e1 = q + 2 * p * math.cos(phi)
    e3 = q + 2 * p * math.cos(phi + 2 * math.pi / 3)
    return (e1, 3 * q - e1 - e3, e3)

def kappa(h, r):
    m = 1000.0 * 8 * h[0] * h[1] * h[2]
    I = (m * (h[1] ** 2 + h[2] ** 2) / 3, m * (h[0] ** 2 + h[2] ** 2) / 3, m * (h[0] ** 2 + h[1] ** 2) / 3)
    X = ((0, -r[2], r[1]), (r[2], 0, -r[0]), (-r[1], r[0], 0))      # [r]x
    K = [[(1 / m if i == j else 0.0) + sum(X[k][i] * X[k][j] / I[k] for k in range(3)) for j in range(3)] for i in range(3)]
    e = eig3(K)
    return max(e) / min(e)

rng = random.Random(5)
for lo, hi in ((0.01, 0.05), (0.04, 0.20), (0.20, 1.00)):
    row = []
    for out in (0.0, 0.002, 0.010, 0.020):
        worst = 0.0
        for _ in range(3000):
            h = [rng.uniform(lo, hi) / 2 for _ in range(3)]
            r = [h[i] * rng.choice((-1, 1)) for i in range(3)]
            f = rng.randrange(3)
            r[f] += math.copysign(out, r[f])
            worst = max(worst, kappa(h, r))
        row.append("%g mm: %.2f" % (1000 * out, worst))
    print("sides %g to %g m: largest kappa of K, corner moved out of a face by " % (lo, hi) + "; ".join(row))
```

## Appendix B: raw output of my runs

Each was run with `python -I` in my scratch folder on 2026-12-05 (Python 3.15.2). Run times differ between runs because other scripts shared the CPU.

### `python -I review5_kt2.py 1 2`

```
part 1: statics, sink of the top cube = n^2 g / w^2 + n LINEAR_SLOP (mm)
   n         20 Hz      30 Hz      45 Hz      60 Hz
  10          82.1       47.6       32.3       26.9
  20         288.5      150.4       89.1       67.6
  sum over interfaces, n=10, 30 Hz: 47.61 mm (closed form 47.61 mm)
  sum over interfaces, n=10, 60 Hz: 26.90 mm (closed form 26.90 mm)
  sum over interfaces, n=20, 30 Hz: 150.44 mm (closed form 150.44 mm)
  sum over interfaces, n=20, 60 Hz: 67.61 mm (closed form 67.61 mm)

part 2: 1D model of the sink alone; the top cube: sink at the end (tick 600), what is left at tick 60, speed at tick 60
  tick rate  n   contact   sink@600 mm  statics mm   left@60 mm  left@30 mm  left@120 mm  |v|@60 m/s   from tick 60 to 300 mm
     60 Hz  10    20 Hz        82.12        82.12        4.058       18.16       0.2049     0.01169        4.058
     60 Hz  10    30 Hz        47.61        47.61        0.461        4.56       0.0048     0.00204        0.461
     60 Hz  10    45 Hz        32.27        32.27        0.030        0.95       0.0000     0.00020        0.030
     60 Hz  10    60 Hz        26.90        26.90        0.004        0.32       0.0000     0.00006        0.004
     60 Hz  20    20 Hz       288.49       288.49       10.604       60.50       0.3282     0.03670       10.604
     60 Hz  20    30 Hz       150.44       150.44        0.883       11.90       0.0049     0.00457        0.883
     60 Hz  20    45 Hz        89.08        89.08        0.032        1.84       0.0000     0.00007        0.032
     60 Hz  20    60 Hz        67.61        67.61        0.397        2.91       0.0105     0.00690        0.397
     30 Hz  10    20 Hz        82.12        82.12        0.151        3.19       0.0003     0.00045        0.151
     30 Hz  10    30 Hz        47.61        47.61        0.005        0.57      -0.0000     0.00011        0.005
     30 Hz  10    45 Hz        32.27        32.27       -0.244        0.66       0.0033     0.00334        0.244
     30 Hz  10    60 Hz        26.90        26.90       -3.723       -2.16       0.4346     0.05663        3.755
     30 Hz  20    20 Hz       288.49       288.49        0.258        7.48       0.0003     0.00085        0.258
     30 Hz  20    30 Hz       150.44       150.44        1.842       12.35       0.0449     0.00351        1.842
     30 Hz  20    45 Hz        29.05        89.08      -72.263      -17.18    -109.8536     0.80794       45.699
     30 Hz  20    60 Hz       113.55        67.61      132.119      154.69      69.9369     0.44274       89.669
```

### `python -I review5_kt2.py 3 4`

```

part 3: 3D model (review5_stack.py), KT-2's scene, 4 substeps, 600 ticks; rule of D-023 (new) and the old rule
  as KT-2    n=10 20 Hz contacts, 60 Hz ticks: top sank 77.09 mm by tick 60 (statics 82.12); t300 new:NOT 383.8mm old:NOT 387.4mm |v|0.2417 |w|0.0689 | t600 new:NOT 42377.8mm old:NOT 42449.6mm |v|28.2415 |w|3.5785; first try did not, retry did not; largest sideways at 600: 11751.6 mm
  as KT-2    n=10 30 Hz contacts, 60 Hz ticks: top sank 47.17 mm by tick 60 (statics 47.61); t300 new:settled 24.6mm old:NOT 54.7mm |v|0.0004 |w|0.0001 | t600 new:settled 27.6mm old:NOT 56.2mm |v|0.0002 |w|0.0001; first try settled, retry settled; largest sideways at 600: 29.7 mm
  as KT-2    n=10 45 Hz contacts, 60 Hz ticks: top sank 32.31 mm by tick 60 (statics 32.27); t300 new:settled 2.4mm old:settled 34.2mm |v|0.0031 |w|0.0009 | t600 new:settled 2.3mm old:settled 34.2mm |v|0.0001 |w|0.0000; first try settled, retry settled; largest sideways at 600: 11.2 mm
  as KT-2    n=10 60 Hz contacts, 60 Hz ticks: top sank 27.01 mm by tick 60 (statics 26.90); t300 new:settled 9.6mm old:settled 29.1mm |v|0.0092 |w|0.0079 | t600 new:NOT 13.0mm old:NOT 28.0mm |v|0.0111 |w|0.0120; first try settled, retry did not; largest sideways at 600: 7.6 mm
  as KT-2    n=20 20 Hz contacts, 60 Hz ticks: top sank 277.40 mm by tick 60 (statics 288.49); t300 new:NOT 16910.0mm old:NOT 17187.4mm |v|17.5623 |w|3.6779 | t600 new:NOT 226235.6mm old:NOT 226516.1mm |v|66.4689 |w|3.6779; first try did not, retry did not; largest sideways at 600: 25030.6 mm
  as KT-2    n=20 30 Hz contacts, 60 Hz ticks: top sank 148.82 mm by tick 60 (statics 150.44); t300 new:NOT 1453.1mm old:NOT 1512.7mm |v|1.5752 |w|0.2295 | t600 new:NOT 94314.7mm old:NOT 94468.4mm |v|42.4240 |w|2.1210; first try did not, retry did not; largest sideways at 600: 22412.9 mm
  as KT-2    n=20 45 Hz contacts, 60 Hz ticks: top sank 89.15 mm by tick 60 (statics 89.08); t300 new:NOT 158.7mm old:NOT 203.2mm |v|0.1336 |w|0.0196 | t600 new:NOT 17144.6mm old:NOT 17230.6mm |v|16.7248 |w|3.3387; first try did not, retry did not; largest sideways at 600: 9681.4 mm
  as KT-2    n=20 60 Hz contacts, 60 Hz ticks: top sank 67.30 mm by tick 60 (statics 67.61); t300 new:NOT 192.9mm old:NOT 187.4mm |v|0.1527 |w|0.1283 | t600 new:NOT 5277.4mm old:NOT 5282.8mm |v|6.2325 |w|1.6630; first try did not, retry did not; largest sideways at 600: 4947.3 mm

part 4: what the rule catches. 10 cubes, 30 Hz contacts, 60 Hz ticks (the run that settles in part 3)
  push t100-106 n=10 30 Hz contacts, 60 Hz ticks: top sank 47.17 mm by tick 60 (statics 47.61); t300 new:NOT 40.3mm old:NOT 63.9mm |v|0.0135 |w|0.0043 | t600 new:NOT 99.4mm old:NOT 113.1mm |v|0.0043 |w|0.0013; first try did not, retry did not; largest sideways at 600: 102.2 mm
  push t30-36 n=10 30 Hz contacts, 60 Hz ticks: top sank 54.08 mm by tick 60 (statics 47.61); t300 new:NOT 149.9mm old:NOT 101.1mm |v|0.0497 |w|0.0142 | t600 new:NOT 141.4mm old:NOT 109.3mm |v|0.0022 |w|0.0006; first try did not, retry did not; largest sideways at 600: 98.0 mm
  push t280-300 n=10 30 Hz contacts, 60 Hz ticks: top sank 47.17 mm by tick 60 (statics 47.61); t300 new:NOT 168.1mm old:NOT 178.5mm |v|0.7826 |w|0.2037 | t600 new:NOT 29456.8mm old:NOT 29501.7mm |v|23.2504 |w|2.6327; first try did not, retry did not; largest sideways at 600: 10907.8 mm
```

### `python -I review5_kt2_blind.py`

```
10 cubes, 45 Hz contacts, push 1.0 m g on the top cube in ticks 10-15: top cube 61.7 mm sideways by tick 60; t300 new settled 42.7 mm, old settled 37.9 mm, |v| 0.0091; t600 new settled 47.0 mm, old settled 35.9 mm, |v| 0.0002
10 cubes, 45 Hz contacts, push 1.1 m g on the top cube in ticks 10-15: top cube 74.1 mm sideways by tick 60; t300 new settled 48.0 mm, old settled 41.9 mm, |v| 0.0098; t600 new NOT 52.7 mm, old settled 39.1 mm, |v| 0.0002
10 cubes, 45 Hz contacts, push 1.2 m g on the top cube in ticks 10-15: top cube 88.6 mm sideways by tick 60; t300 new NOT 53.6 mm, old NOT 47.9 mm, |v| 0.0104; t600 new NOT 58.8 mm, old settled 44.2 mm, |v| 0.0002
10 cubes, 45 Hz contacts, push 1.2 m g on the top cube in ticks 40-45: top cube 121.0 mm sideways by tick 60; t300 new NOT 85.4 mm, old NOT 48.4 mm, |v| 0.0210; t600 new NOT 89.5 mm, old settled 45.5 mm, |v| 0.0010
10 cubes, 60 Hz contacts, push 1.0 m g on the top cube in ticks 10-15: top cube 14.7 mm sideways by tick 60; t300 new NOT 15.2 mm, old NOT 32.0 mm, |v| 0.0651; t600 new NOT 18.4 mm, old NOT 29.8 mm, |v| 0.0535
10 cubes, 60 Hz contacts, push 1.1 m g on the top cube in ticks 10-15: top cube 13.8 mm sideways by tick 60; t300 new NOT 13.3 mm, old NOT 35.6 mm, |v| 0.0751; t600 new NOT 14.9 mm, old NOT 33.4 mm, |v| 0.0639
10 cubes, 60 Hz contacts, push 1.2 m g on the top cube in ticks 10-15: top cube 24.1 mm sideways by tick 60; t300 new NOT 8.5 mm, old NOT 42.0 mm, |v| 0.0760; t600 new NOT 8.4 mm, old NOT 38.9 mm, |v| 0.0573
10 cubes, 60 Hz contacts, push 1.2 m g on the top cube in ticks 40-45: top cube 118.4 mm sideways by tick 60; t300 new NOT 80.3 mm, old NOT 46.9 mm, |v| 0.0742; t600 new NOT 89.7 mm, old settled 39.4 mm, |v| 0.0090
```

### `python -I review5_kt2_shift.py`

```
rule of D-023 (from the pose at tick 60): settled; largest distance 2.4 mm, speed 0.0031 m/s, 0.0009 rad/s
rule up to fix run 5 (from the start): DID NOT SETTLE; largest distance 76.2 mm, speed 0.0031 m/s, 0.0009 rad/s
```

### `python -I review5_incline.py <clone>/docs/spec/check_spec_math.py 60 120` (before the refactor)

```
review5_incline.py, Python 3.15.2 ; cases: 950 ; stay cases: 950
in the group of D-023 point 2: 121 ; by row: {'A': 0, 'B': 0, 'C': 3, 'D1': 0, 'D2': 11, 'E1': 0, 'E2': 11, 'E3': 9, 'F': 0, 'K7': 20, 'K11': 22, 'K12': 20, 'K13': 25}
60 Hz: 5 of 950 fail (2 slide on after the settling); in the group 5, outside it 0; largest move after 14503.674 mm, in the settling 113.137 mm; 52 s
   fails: C[94] in group True: after 0.027 mm, settling 1.137 mm; height 0.94298 of the tallest; slope 6.40 deg; tan/mu_s 0.9000; mu_k/mu_s 0.527
   fails: D2[15] in group True: after 0.014 mm, settling 1.091 mm; height 1.00000 of the tallest; slope 5.36 deg; tan/mu_s 0.8659; mu_k/mu_s 0.553
   fails: K11[32] in group True: after 14503.674 mm, settling 113.137 mm; height 1.00000 of the tallest; slope 12.89 deg; tan/mu_s 0.9000; mu_k/mu_s 0.500
   fails: K12[24] in group True: after 0.013 mm, settling 1.075 mm; height 1.00000 of the tallest; slope 6.80 deg; tan/mu_s 0.9000; mu_k/mu_s 0.500
   fails: K13[28] in group True: after 5957.371 mm, settling 46.924 mm; height 1.00000 of the tallest; slope 5.26 deg; tan/mu_s 0.9000; mu_k/mu_s 0.500
120 Hz: 0 of 950 fail (0 slide on after the settling); in the group 0, outside it 0; largest move after 0.062 mm, in the settling 0.574 mm; 102 s
```

### `python -I review5_incline.py <clone>/docs/spec/check_spec_math.py 60` (after the refactor; the same lines but for the run time)

```
review5_incline.py, Python 3.15.2 ; cases: 950 ; stay cases: 950
in the group of D-023 point 2: 121 ; by row: {'A': 0, 'B': 0, 'C': 3, 'D1': 0, 'D2': 11, 'E1': 0, 'E2': 11, 'E3': 9, 'F': 0, 'K7': 20, 'K11': 22, 'K12': 20, 'K13': 25}
60 Hz: 5 of 950 fail (2 slide on after the settling); in the group 5, outside it 0; largest move after 14503.674 mm, in the settling 113.137 mm; 51 s
   fails: C[94] in group True: after 0.027 mm, settling 1.137 mm; height 0.94298 of the tallest; slope 6.40 deg; tan/mu_s 0.9000; mu_k/mu_s 0.527
   fails: D2[15] in group True: after 0.014 mm, settling 1.091 mm; height 1.00000 of the tallest; slope 5.36 deg; tan/mu_s 0.8659; mu_k/mu_s 0.553
   fails: K11[32] in group True: after 14503.674 mm, settling 113.137 mm; height 1.00000 of the tallest; slope 12.89 deg; tan/mu_s 0.9000; mu_k/mu_s 0.500
   fails: K12[24] in group True: after 0.013 mm, settling 1.075 mm; height 1.00000 of the tallest; slope 6.80 deg; tan/mu_s 0.9000; mu_k/mu_s 0.500
   fails: K13[28] in group True: after 5957.371 mm, settling 46.924 mm; height 1.00000 of the tallest; slope 5.26 deg; tan/mu_s 0.9000; mu_k/mu_s 0.500
```

### `python -I review5_at0804.py`

```
AT-08-04, 63 runs, reviewer's model: 0 fail; largest distance error 0.432 of the tolerance; largest sideways drift 0.125 of its limit
```

### `python -I review5_kappa.py`

```
sides 0.01 to 0.05 m: largest kappa of K, corner moved out of a face by 0 mm: 6.87; 2 mm: 8.25; 10 mm: 18.05; 20 mm: 39.48
sides 0.04 to 0.2 m: largest kappa of K, corner moved out of a face by 0 mm: 6.86; 2 mm: 7.15; 10 mm: 8.68; 20 mm: 11.06
sides 0.2 to 1 m: largest kappa of K, corner moved out of a face by 0 mm: 6.87; 2 mm: 6.91; 10 mm: 7.16; 20 mm: 7.48
```

