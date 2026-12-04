# Phase 1: fresh-context review 3 (documents only)

Reviewer: Claude Opus 5.5, 2026-12-04, in a new session. I did not write these documents.
Scope: everything that changed in `docs/` from `fe78bcd` (the text review 2 read) to
`34a57de` (the end of fix run 4). That is fix runs 2, 3 and 4. I also read the parts of
the specs, decisions and notes that the review request named.
Run type: gate review. I edited no file except this one.

Labels:
- VERIFIED: I ran it or opened the source myself.
- INFERENCE: my reasoning from what I ran or read.
- UNVERIFIED: someone else's claim that I did not check.

No engine exists. Every physics number here comes from a Python model: the project's
models (`docs/spec/check_spec_math.py`) or my own (appendix B). None of them is an engine.

**Verdict: FAIL.** There are two major findings and no blocker. Both concern friction on
an incline: AT-08-03 and MATH 9.1. Before you approve the lock that the gate asks for on
`docs/spec/ACCEPTANCE.md`, read M1.

---

## 1. Gate check (step 1)

```
$ python -I tools/gate/gate.py check --phase 1 --type fix
VERDICT: NEEDS YOUR APPROVAL
  [approval] New protected files need your review: docs/spec/ACCEPTANCE.md
Lock code: 31e24c88135d
exit=0
```

There is no RED. I did not run report, lock or unlock.

Other checks, VERIFIED (`git diff --quiet`, exit 0 means no change):

| What I compared | Result |
|---|---|
| Locked files since `b0e220a` (BRIEF, ROADMAP, `tools/gate`, `tools/guard`, `.claude`, CLAUDE.md, `.gitattributes`, `acceptance/`) | exit 0, unchanged |
| README.md since `b0e220a` | exit 0, unchanged |
| MATH, ARCHITECTURE, NETCODE, DETERMINISM, FFI and benchmarks since `8453f1b` | exit 0: fix run 4 did not touch them |
| ACCEPTANCE.md test count, at `fe78bcd` and now | 93 and 93 |
| ACCEPTANCE section 8 at `fe78bcd` and now | identical (md5 `30ddafbcf6d33992a9bc675b81135b8f` both times) |

---

## 2. Findings, ranked

### M1. MAJOR. AT-08-03: the PROVISIONAL mark covers only the exact corner, and the project's own model fails judged stay cases near the edge of the stay range, at every `mu_k`

**What the documents say.**
- ACCEPTANCE.md lines 1129–1142 make PROVISIONAL only "the stay cases with all three of
  `tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s` and `b / c = 1.5 tan(theta)`". Every other
  stay case "is judged in full, however near the corner it is".
- Line 1123 says "In the model the random stay cases of these ranges hold: 0 of 43
  fail".
- Line 1127 says the engine as specified "fails this test near that corner".
- D-021 (DECISIONS.md lines 1393–1402) and section 10 item 13 (ACCEPTANCE.md lines
  2421–2425) admit that the model "has not mapped how far from the corner a box still
  slides away". They say a judged case near the corner "could" fail.
- NOTES.md line 41 (row G1.6) goes further: "For AT-08-03 and AT-10-08 the parts that the
  model says the engine as specified fails are PROVISIONAL by your decision."

**What the project's model says when it is asked.** VERIFIED: I ran it. I loaded
`check_spec_math.py` from a throwaway clone at `34a57de`. Rule `"spec"` is MATH 9.1 to
9.3 as written. The scripts are in appendix A.

1. **Scene 5's case [44] is a judged AT-08-03 stay case, and the specified engine fails
   it in the model.** MATH 8.7 (line 605) describes it as `tan = 0.90 mu_s`. That is
   rounded: the case is inside the stay range and not at the corner.
   ```
   kind stay; slope 47.8510 deg; tan/mu_s = 0.895837 (stay range: < 0.9); mu_k/mu_s = 0.852887 (range 0.5 to 1; corner 0.5)
   b/c = 2.5784; 1.5 max(tan, mu_k) = 1.6572; ratio 1.5559 (range: >= 1; corner: = 1 with tan)
   MATH 9.1-9.3 as written ('spec'): move in the settling 15.479 mm, in the 5 s after 4864.203 mm -> FAILS AT-08-03's stay rule
   same at 120 Hz: settling 27.847 mm, after 5045.323 mm -> FAILS
   ```
   Every parameter is inside AT-08-03's ranges (ACCEPTANCE.md lines 1084–1086), so the
   test judges this case. The documents report it only as scene 5's hurdle (MATH 8.7;
   D-021, line 1406). They never say that AT-08-03 itself fails on it.

2. **The failures form a band along `tan(theta) -> 0.9 mu_s`, at any `mu_k`.** I drew
   cases exactly as `incline_cases` does (lines 2910–2932), with `tan / mu_s` limited to
   one band:
   ```
   tan/mu_s in [0.85, 0.9): 6 of 40 stay cases fail AT-08-03's stay rule at 60 Hz; tan/mu_s 0.884 mu_k/mu_s 0.78 moved 12452.5 mm; tan/mu_s 0.888 mu_k/mu_s 0.98 moved 3.0 mm; tan/mu_s 0.898 mu_k/mu_s 0.91 moved 61.8 mm; tan/mu_s 0.881 mu_k/mu_s 0.75 moved 14886.7 mm; tan/mu_s 0.888 mu_k/mu_s 0.80 moved 5386.9 mm; tan/mu_s 0.890 mu_k/mu_s 0.83 moved 5082.6 mm
   tan/mu_s in [0.8, 0.85): 0 of 40 stay cases fail AT-08-03's stay rule at 60 Hz
   tan/mu_s in [0.2, 0.8): 0 of 40 stay cases fail AT-08-03's stay rule at 60 Hz
   rule spec  at  60 Hz: 6 of 40 stay cases with tan/mu_s in [0.85, 0.9) fail AT-08-03's stay rule
   rule spec  at 120 Hz: 6 of 40 stay cases with tan/mu_s in [0.85, 0.9) fail AT-08-03's stay rule
   rule exact at  60 Hz: 0 of 40 stay cases with tan/mu_s in [0.85, 0.9) fail AT-08-03's stay rule
   ```
   - The failing cases have `mu_k` from 0.75 to 0.98 of `mu_s`. None is near the corner
     value `mu_k = 0.5 mu_s`.
   - At 120 Hz the count does not drop.
   - Option (b) of D-018 (`exact`, not adopted) holds all 40.

3. **Why "0 of 43" misleads.** The 43 cases have only one case in that band:
   ```
   the 80 in-range cases (seed 803): 43 stay cases; tan/mu_s >= 0.85: 1; >= 0.88: 1; largest 0.8941
   scene 5 (seed 5): 23 stay cases; tan/mu_s >= 0.85: 3; >= 0.88: 2; largest 0.8988
   ```
   Across both samples, 1 of the 4 cases in the band fails, and that is case [44].

**Why it matters.** This affects correctness and the requirements.
- ACCEPTANCE.md now contains a judged test that the engine, as MATH specifies it, is
  predicted to fail in this model. The failure is in about 1 of 7 cases in the band
  `0.85 <= tan/mu_s < 0.9`. Because the drawing rule puts about 1 in 14 stay draws in
  that band, roughly 1% of all random stay cases fail.
- The PROVISIONAL mark covers a set that random drawing never reaches. Only the
  deliberate corner draw reaches it.
- Three statements are wrong or misleading:
  - NOTES.md's G1.6 claim (quoted above) is false.
  - ACCEPTANCE.md line 1123 ("0 of 43") misleads.
  - Line 1127 ("near that corner") places the failure in the wrong spot. The model's
    failures run along the whole `tan = 0.9 mu_s` face, not only near the corner.
- The gate is asking you to approve locking ACCEPTANCE.md with this unresolved.

**Not my decision.** Three ways to settle it:
- (a) Confirm the exact-corner reading. Record that the Phase 8 gate is then expected to
  fail AT-08-03 on the solver as specified.
- (b) Extend PROVISIONAL to a band. That needs a number. You ruled out narrowing the
  range; this would leave the range unjudged rather than narrow it, and that is yours to
  decide.
- (c) Change MATH 9.1's third branch (see M2).

D-021 already lists "only cases exactly at the corner" as a reading for you to confirm.
The new information here is that the model, when asked, answers the question D-021 left
open, and the answer is against that reading.

### M2. MAJOR. MATH 9.1: the derivation that "branch 3 is where branch 2 ends" holds only at `|j*| = L` or for a point whose `K_t` is a multiple of the identity. For a box corner it is wrong.

**What MATH 9.1 says** (lines 682–689): the direction when the slip is zero or tiny "is
therefore `j*`". Then: "This is also what the exact law gives (DERIVED ...): ... As the
slip left goes to zero, `a` goes to zero and `j` goes to `j*`. So branch 3 is where
branch 2 ends, not a second law."

**What is wrong.** Branch 3 is chosen on the slip at the start, `s`. The exact law's `a`
depends on the slip **left** after the impulse, which is `K_t (j - j*)`. On branch 3,
`|j*| > L`. Since `|j| = L`, the slip left is at least `|j*| - L` (scaled by `K_t`), and
that is not zero. So `a > 0`, and the exact law solves `(K_t + a I) j = K_t j*`. When
`K_t = k I` this gives `j` parallel to `j*`, and branch 3 is exact. That is the case for
a sphere's contact point. A box corner's `K_t` is not a multiple of the identity: for a
cube corner, `K_t m = [[4, -1.5], [-1.5, 4]]`. There the two differ, and they differ more
the further `|j*|` is over `L`. (DERIVED by me; checked numerically.)

VERIFIED: my script, appendix B, part 1. I sampled 2,000 random box points, each against
the exact law solved by bisection:
```
branch 3 (L j*/|j*|) against the exact law, |j*|/L in (1.1, 2.0]: 30 points, median 1.85 deg, largest 10.98 deg
branch 3 (L j*/|j*|) against the exact law, |j*|/L in (2.0, 10.0]: 167 points, median 5.85 deg, largest 31.69 deg
branch 3 (L j*/|j*|) against the exact law, |j*|/L in (10.0, 100.0]: 1801 points, median 7.48 deg, largest 37.69 deg
```

**Why it matters.**
- G1.1 asks for derivations, and this one is false as stated.
- It is also the open question the documents leave about O-1. MATH line 831 says: "Why
  branch 3 does not hold them was not found in this run". MATH line 724 says that with
  no point ever sorted kinetic, "3 of 60 boxes still slide away, on branch 3 alone".
- INFERENCE: branch 3 leaves a slip that friction does not oppose at an anisotropic
  corner. Near `tan = 0.9 mu_s` there is little spare friction, so that slip can build
  up until 9.3 sorts the point kinetic. Then `mu_k < tan` cannot stop the box. M1's
  numbers fit this: the same model and the same cases give 6 of 40 with branch 3 and
  0 of 40 with the exact law. I did not isolate the mechanism further.
- The branch chosen for a sliding point (branch 2, review 2's N1) is correct. See
  section 7, part 1.

### m1. MINOR. The corner value of the stay range is outside the stay range as written

- Ranges (ACCEPTANCE.md line 1085): "Stay cases: `tan(theta) < 0.9 mu_s`". That is a
  strict inequality.
- Section 1 (lines 56–61): "Corner values of every range are always included".
- PROVISIONAL (line 1131) defines its cases by `tan(theta) = 0.9 mu_s`.

Read literally, a stay case at `tan = 0.9 mu_s` does not exist, so the PROVISIONAL set is
empty. Read with the corner rule, the test draws exactly that value. The text should say
which reading applies. This text has stood since fix run 2; fix run 4 made it matter.

### m2. MINOR. MATH 9.3's cost statement leaves out half of what the two-tick rule costs

- MATH lines 811–816 ("What it costs a slide that starts from rest") give only the speed
  lost to one more tick of `mu_s`.
- In those first ticks, a point that is over the limit and not yet kinetic runs on
  branch 3 (see M2), not on branch 2. So for that tick its impulse is not opposed to the
  slip either.
- The text should say so. The slide-case numbers it quotes (0 of 37) are not affected.
  INFERENCE from 9.1 and 9.3 as written.

### m3. MINOR. `check_spec_docs.py`: about 1 in 9 of its 560 ok lines cannot fail on today's text, and its mark checks cannot see deletions

VERIFIED, by `probe_docs_checks.py` and `probe_docs_ast2.py` (in the scratchpad; method
below).
- **61 of the 560 ok lines still print ok when every current file reads as empty text.**
  By group:
  - R22: 6 lines.
  - NOTES: 17 lines. These read fix run 2's NOTES at `136140d`.
  - NOTES3: 21 lines. These read fix run 3's NOTES at `8453f1b`.
  - MARKS3: 10 lines. MARKS4: 5 lines. PLAIN: 1 line. NOTES4: 1 line.

  A static data-flow pass finds 22 `check()` calls that read only git history and 3 that
  read only constants (the `r20` check at line 322, the `o2` check at line 820, the `o3`
  check at line 878). These lines are honest records of earlier runs. They are still
  counted in the "560 ok" that NOTES.md cites as evidence for this run.
- **MARKS3 and MARKS4 pass on emptied files.** `changed_blocks` (lines 905–915) counts
  only `replace` and `insert` opcodes. A deleted block is never "changed", so a run that
  only deletes text is never asked for a mark. Fix run 4 deleted the paragraph "The near
  side has no term" (NOTES.md item 8) and replaced it. The replacement carries a mark, so
  nothing is unmarked today. The check still could not have caught a pure deletion.
- **NEAR, line 1140.** The label is "the speed and time limits are the ones fix run 3's
  text had", but the condition reads only `tol3`, fix run 3's text. The check at line
  1138 already covers the current text, so this one adds nothing.

### m4. MINOR. `check_spec_math.py`: some checks added in fix runs 2 to 4 hold by construction or repeat another check

A sub-agent audited sections E, F, R, S and T. I re-read the lines below myself
(VERIFIED by reading). The rest of its list is UNVERIFIED by me.

| Line | Run | Why it cannot fail on its own |
|---|---|---|
| 3338 | 4 | `0.0 <= lag`: `lag` starts at 0.0 (line 3318) and is a running maximum. "Not ahead of it" is not tested. |
| 3356 | 4 | `bound > 0.02 > short` repeats two conditions of the check at line 3348. |
| 3374 | 4 | `short < 0.02 + bound` follows from `short < 0.02` at line 3348. This is the "re-checked as ordered" check of D-021 point 3. |
| 3252 | 3 | It counts moves in three dimensions (`incline_run`'s docstring, line 2939), so sinking alone counts. Its detail text "slides while it does" is not tested. ACCEPTANCE line 1081 repeats that claim. |
| 1363 | 2 | `late_over > counts[60][0]`: the "at row" speed is at least the approach speed, so `>=` holds by construction. |
| 3512, 3592 | 2 | They hold by construction: `r >= v / 50` is drawn that way, and points are rejected inside the 0.15 rad cap. |
| 3596 | 2 | It compares a formula with the constants written out from the same formula. |
| 1285 | 2 | It pins the exact counts `(2896, 2318, 1301)` from review 2's output. It can fail, but only for a different seed or a different order of draws. |

My own rederivations (section 7) back up the physics of AT-08-01 and of the
impact-speed bound. So this finding is about how much the 203 ok lines prove, not about
those formulas.

### m5. MINOR (pre-existing since fix run 1). An addition to D-002 that D-015's list does not name

- Kill-test section 2, ACCEPTANCE.md line 343: "Body settings not named here (linear and
  angular damping, speed limits) stay at the engine's defaults and are recorded."
- This sentence is absent at `b0e220a` and present at `fe78bcd` (VERIFIED: `grep -c`
  gives 0 and 1).
- No Diff-n names it. It decides whether an outside engine runs KT-2 with its default
  damping, which can help a stack pass the creep rule.
- D-015 presents its list as complete.

---

## 3. Review 2's findings and the open points (step 2)

| Item | Verdict | Evidence |
|---|---|---|
| N1 (BLOCKER in review 2) | **FIXED** for what it found (sliding points) | Branch 2 opposes the slip: 0.00 deg off `-x`, where the old rule was 20.56 deg off (section 7, part 1). Scene 5's slide cases: 0 outside (saved model output). The non-sliding branch is the new M2. |
| N2 | **FIXED** | MATH 9.6 has the derived bound and AT-13-07 the `(1 - 1/(2n))` term. My own drop model: 0 of 24,000 drops at or above it, 0 at or below -1.5 (section 7, part 3). |
| N3 | **FIXED** | MATH 12, lines 1197–1198: the joint condition (a per-joint flag, default no). |
| N4 | **FIXED** | MATH 10.3, line 1027: `if step >= bound (T - t): no hit (bound = 0 ends here)` is tested before the division. |
| N5 | **FIXED** | ACCEPTANCE lines 1738–1739: the radius is at least `v / (50 rad/s)`. |
| N6 | **FIXED** | ACCEPTANCE line 1188: "mean **absolute** error". |
| N7 | **FIXED** | AT-13-09's scene has its values (wall, grab, target). The NUMBERS2 listing shows the new numbers. |
| N8 | **FIXED** | ACCEPTANCE lines 1604–1610: the second body, its size and its place beside the plate's path. |
| N9 | **FIXED** | AT-07-05: the spacing rule, and the platform reason for wasm32 (lines 933 and 946). |
| N10 | **FIXED** | Diff-13 to Diff-19 in section 2 and D-015. m5 is an older gap. |
| N11 | **FIXED** | Diff-19 and the conversion: `k = 20 (10 pi)^2 = 19,739 N/m`, `c = 2 * 20 * 10 pi = 1,257 N s/m`. I checked the arithmetic by hand. It matches MATH 11.5 (spring against the body's mass). |
| O-1 | **PARTLY** | The start depth, the settling and the two-tick rule of 9.3 are stated, and the corner is PROVISIONAL as ordered. The failing region the model shows is judged and described as "0 of 43" (M1). The cause is open (M2). |
| O-2 | **FIXED** | AT-08-01 now has both terms. My model: 0 outside over 8 configurations of 1,004 spheres each (section 7, part 2). |
| O-3 | **FIXED as decided** | AT-10-08 is now square-on (D-020), and the turned bodies are in no test. That follows the decision. |
| O-4 | **NOT FIXED: deferred, as D-021 orders** | The upper bound for box, capsule and hull is PROVISIONAL. The lower bound is judged for all four shapes. The Phase 8 reminder is in D-021 and STATUS.md. Saved model output: 306 of 900 outside, lowest share 0.9998. The order was carried out correctly. |

---

## 4. The check scripts, re-run in a throwaway copy (step 3)

I made a throwaway clone at `34a57de` in the session scratchpad, outside the project.
The clone was clean before and after.

```
$ cd <scratchpad>/clone && python -I docs/phases/phase-01/check_spec_docs.py > ../out/docs.out.txt
  ... ALL TEXT CHECKS PASSED        (560 lines "ok", 0 "FAIL")
$ cd <scratchpad>/clone && time python -I docs/spec/check_spec_math.py > ../out/math.out.txt
  real 8m48.591s; exit=0             (203 lines "ok", 0 "FAIL")
```

| Output | Compared with the saved copy in `docs/phases/phase-01/` | Result |
|---|---|---|
| `check_spec_math.out.txt` | `diff --strip-trailing-cr -q` | identical except line endings |
| `check_spec_docs.out.txt` | same | identical except line endings |
| `check_spec_docs.numbers4.txt` | same | identical except line endings |
| `check_spec_docs.numbers.txt`, `numbers2`, `numbers3` | same | **differ.** The saved copies are from earlier runs (numbers2 was last committed at `136140d`). These are listings, not checks, so it does not matter. |

Checks that cannot fail are listed in m3 and m4. Method for m3:
- I loaded the script from the clone and replaced its `read()` so that every current
  file reads as `""`. I ran each group and caught its exception, so that one group
  could not stop the others.
- I also ran a static pass over each `check()` condition to see whether it reads today's
  files, git history only, or constants only.

---

## 5. PROVISIONAL (step 4)

- **Nothing else is marked PROVISIONAL.** Section 1's table has two rows: AT-10-08's
  upper bound for box, capsule and hull, and AT-08-03's corner stay cases. Each test has
  its "- PROVISIONAL" line (ACCEPTANCE lines 1129 and 1706), and there is no other such
  line. The lower-case word does not appear in `docs/spec`, `docs/benchmarks`,
  DECISIONS.md or STATUS.md (VERIFIED by grep).
- **AT-10-08: it hides nothing beyond D-021.** The mark covers exactly the upper bound
  for three shapes. The sphere's upper bound and every shape's lower bound are still
  judged.
  - In the model, the specified solver puts 306 of 900 square-on cases above the upper
    bound and none below the lower bound.
  - A correct engine could fail the unjudged bound for real physical reasons: the hit
    is square on, but a box, capsule or hull still picks up spin. The document says so.
  - Not checked: pass-throughs. Script T has no sweep and reports no pass-through count.
- **AT-08-03: it hides less than the known failure, not more.** See M1. The mark covers
  no case beyond what D-021 says. But a correct reading of the model shows judged cases
  that the specified engine fails. A case that a physically correct friction law fails
  in the model: none. Option (b) holds 40 of 40 in the band and 23 of 23 in scene 5.
- **Section 1's rules** (lines 115–139) keep the cases drawn and run and the results
  reported. A result inside the limit is no pass. The settling phase must decide the
  item. Only the user marks an item. I found nothing in them that unjudges more than the
  table says.

---

## 6. D-015's nineteen differences and the kill-test numbers (step 5)

- **Changes since `fe78bcd`:** additions only (VERIFIED: `diff` of section 2, 0 lines
  removed, 58 added). The additions are the fix run 2 note, Diff-13 to Diff-19 and
  KT-3's stiffness form.
- **Changes since `b0e220a`** (the text review 1 read): 12 lines removed, all between
  `b0e220a` and `fe78bcd`. They are:
  - the anchor corners (Diff-8);
  - the opposing case (Diff-10);
  - the target paths (Diff-11);
  - the settings grid (Diff-12).

  No KT-2 or KT-3 number or pass rule changed except as D-015 lists, apart from m5.
- **Chosen after a result?** No engine has been run on these scenes. The repository has
  no engine code, and README.md line 11 says so. Diff-8 was chosen after a model showed
  that the first text's corners could not pass on a correct engine. That is a model of a
  correct engine, not a result, and the text says so.
- Diff-13 to Diff-18 restate what the section already said. Diff-19's values follow from
  the spring's definition (N11 above).
- I judge each difference justified by the reason it gives. INFERENCE: I did not test
  KT-2 or KT-3 scenes myself.

---

## 7. Three rederivations from the changed text (step 6)

All three use my own script (appendix B). It is written from MATH.md and ACCEPTANCE.md,
not from `check_spec_math.py`.

```
$ python -I review3_rederive.py
(1) MATH 9.1, the three branches at the friction limit
    cube corner (a, -a, a) on the ground, basis of 9.2 t1=(0.0, 0.0, -1.0), t2=(-1.0, 0.0, 0.0): K_t m = [[4.000, -1.500], [-1.500, 4.000]]
    slip +x: old rule (scale j*) points 20.56 deg off -x, cos 0.9363; branch 2 (against the slip) points 0.00e+00 deg off -x
    exact law, 2,000 random points and limits: |j| = L and a = |slip left| / L to 2.9e-14 (relative); j opposes the slip it leaves to 1.5e-06 deg
    branch 2 with the exact impulse stored returns it: largest difference 1.7e-14 of L (9.1 says 2e-14)
    branch 3 (L j*/|j*|) against the exact law, |j*|/L in (1.0, 1.01]: 1 points, median 0.09 deg, largest 0.09 deg
    branch 3 (L j*/|j*|) against the exact law, |j*|/L in (1.01, 1.1]: 1 points, median 0.48 deg, largest 0.48 deg
    branch 3 (L j*/|j*|) against the exact law, |j*|/L in (1.1, 2.0]: 30 points, median 1.85 deg, largest 10.98 deg
    branch 3 (L j*/|j*|) against the exact law, |j*|/L in (2.0, 10.0]: 167 points, median 5.85 deg, largest 31.69 deg
    branch 3 (L j*/|j*|) against the exact law, |j*|/L in (10.0, 100.0]: 1801 points, median 7.48 deg, largest 37.69 deg
    basis: 3,000 random points, two bases each (9.2's and one turned at random), branches taken {1: 175, 2: 1432, 3: 1393}: same world impulse to 7.5e-15

(2) AT-08-01: the place read is between d - v0 h / 7 and d + 5 v0 h_tick / 7 (before the 2%)
    1 substep(s),  60 Hz, 1004 spheres: short of d by at most 0.976 of v0 h/7; beyond d by at most 0.799 of 5 v0 h_tick/7; outside the two terms: 0 short, 0 beyond; lag = closed form to 7.6e-15 of v0 t
    1 substep(s), 120 Hz, 1004 spheres: short of d by at most 0.996 of v0 h/7; beyond d by at most 0.799 of 5 v0 h_tick/7; outside the two terms: 0 short, 0 beyond; lag = closed form to 9.8e-15 of v0 t
    2 substep(s),  60 Hz, 1004 spheres: short of d by at most 0.982 of v0 h/7; beyond d by at most 0.900 of 5 v0 h_tick/7; outside the two terms: 0 short, 0 beyond; lag = closed form to 8.8e-15 of v0 t
    2 substep(s), 120 Hz, 1004 spheres: short of d by at most 0.994 of v0 h/7; beyond d by at most 0.898 of 5 v0 h_tick/7; outside the two terms: 0 short, 0 beyond; lag = closed form to 3.1e-14 of v0 t
    4 substep(s),  60 Hz, 1004 spheres: short of d by at most 0.970 of v0 h/7; beyond d by at most 0.950 of 5 v0 h_tick/7; outside the two terms: 0 short, 0 beyond; lag = closed form to 3.1e-14 of v0 t
    4 substep(s), 120 Hz, 1004 spheres: short of d by at most 0.996 of v0 h/7; beyond d by at most 0.950 of 5 v0 h_tick/7; outside the two terms: 0 short, 0 beyond; lag = closed form to 5.0e-14 of v0 t
    8 substep(s),  60 Hz, 1004 spheres: short of d by at most 0.952 of v0 h/7; beyond d by at most 0.974 of 5 v0 h_tick/7; outside the two terms: 0 short, 0 beyond; lag = closed form to 4.7e-14 of v0 t
    8 substep(s), 120 Hz, 1004 spheres: short of d by at most 0.912 of v0 h/7; beyond d by at most 0.975 of 5 v0 h_tick/7; outside the two terms: 0 short, 0 beyond; lag = closed form to 1.1e-13 of v0 t
    numbers quoted in the test: v0 at the tick-end place 1.0301 m/s, mu/v0 0.8737 s/m; v0 h/7 there 2.083% of d (4 substeps); near term at v0 1, mu 0.9: 2.146% (4 substeps), 8.584% (1 substep); one tick of rolling there 41.7% of d; 2% + near term there 4.08%

(3) MATH 9.6 / AT-13-07: approach speed between sqrt(2gH) - 1.5 g h_tick and sqrt(2gH) + (1 - 1/(2 n)) g h_tick
    identity (v + g h/2)^2 = 2 g (H - gap) + (g h/2)^2 after every substep of a free fall from rest: to 6.0e-15
    the condition SPECULATIVE_MARGIN >= g h^2 / 8: g h^2/8 = 1.36 mm at 30 Hz, one substep (MATH says 1.4 mm); 0.34 mm at 60 Hz, one substep
     30 Hz, 1 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -0.791 to +0.457; bound 0.500: 0 of 1500 at or above it, 0 at or below -1.5
     30 Hz, 2 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -0.609 to +0.702; bound 0.750: 0 of 1500 at or above it, 0 at or below -1.5
     30 Hz, 4 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -0.453 to +0.827; bound 0.875: 0 of 1500 at or above it, 0 at or below -1.5
     30 Hz, 8 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -0.481 to +0.892; bound 0.938: 0 of 1500 at or above it, 0 at or below -1.5
     60 Hz, 1 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -1.169 to +0.403; bound 0.500: 0 of 1500 at or above it, 0 at or below -1.5
     60 Hz, 2 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -0.961 to +0.663; bound 0.750: 0 of 1500 at or above it, 0 at or below -1.5
     60 Hz, 4 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -0.891 to +0.777; bound 0.875: 0 of 1500 at or above it, 0 at or below -1.5
     60 Hz, 8 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -0.734 to +0.849; bound 0.938: 0 of 1500 at or above it, 0 at or below -1.5
    120 Hz, 1 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -1.471 to +0.310; bound 0.500: 0 of 1500 at or above it, 0 at or below -1.5
    120 Hz, 2 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -1.170 to +0.566; bound 0.750: 0 of 1500 at or above it, 0 at or below -1.5
    120 Hz, 4 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -1.098 to +0.693; bound 0.875: 0 of 1500 at or above it, 0 at or below -1.5
    120 Hz, 8 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -1.031 to +0.757; bound 0.938: 0 of 1500 at or above it, 0 at or below -1.5
    240 Hz, 1 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -1.485 to +0.139; bound 0.500: 0 of 1500 at or above it, 0 at or below -1.5
    240 Hz, 2 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -1.249 to +0.406; bound 0.750: 0 of 1500 at or above it, 0 at or below -1.5
    240 Hz, 4 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -1.125 to +0.522; bound 0.875: 0 of 1500 at or above it, 0 at or below -1.5
    240 Hz, 8 substep(s): (approach - sqrt(2gH)) / (g h_tick) from -1.057 to +0.576; bound 0.938: 0 of 1500 at or above it, 0 at or below -1.5
```

Reading:
- **(1)** The numbers quoted in 9.1 are right: 20.56 deg, cos 0.9363, and the stored
  impulse returned to 2e-14. All three branches give the same world impulse in any basis.
  The exception is the sentence that branch 3 is the exact law: M2.
- **(2)** The near-side term `v0 h / 7` and the far-side term `5 v0 h_tick / 7` hold over
  the ranges at 1, 2, 4 and 8 substeps.
  - The lag where the slip ends matches my closed form
    `(mu g / 2)(h t* - delta (h - delta))` to 1e-13. Here `delta` is how far `t*` lies
    past the last whole substep.
  - At `delta = 0` it is the test's `v0 h / 7` exactly, and it is never larger.
  - The test's quoted numbers match: 1.0301 m/s, 0.874 s/m, 2.08%, 2.15%, 8.6%, 41.7%
    and 4.08%.
- **(3)** The identity behind the derivation holds to 6e-15. No drop reaches the upper
  bound at any rate or substep count; the closest is +0.892 against 0.938. None reaches
  the lower bound -1.5. The condition `SPECULATIVE_MARGIN >= g h^2 / 8` holds at 30 Hz
  with one substep (1.36 mm).
- My drop model is one-dimensional and has a rigid speculative row. Its sweep is
  simplified: a straight path, a 0.25 m ball, and the body keeps its end-of-tick velocity
  (MATH 10.4).

---

## 8. Gate items (step 7)

| Item | Status | Reason |
|---|---|---|
| G1.1 ARCHITECTURE and MATH with derivations, ... | **NOT MET** | MATH 9.1's derivation of branch 3 is false as stated (M2). The rest of MATH's changed text that I rederived holds (section 7). I did not re-read ARCHITECTURE.md in full. |
| G1.2 Solver comparison plan, criteria fixed in advance | **MET** | VERIFIED by `diff` against `fe78bcd`. MATH 8.7 lost 2 lines and gained 19: the shared friction rule now names 9.1 to 9.3, and the rest are notes on scene 5. D-014 gained 8 lines and lost none. No hurdle, value list, budget or ranking rule changed (MATH lines 620–621). The model predicts Soft Step fails scene 5. That is a result, not a change of criteria. |
| G1.3 DETERMINISM.md | **CANNOT TELL** | Unchanged since `fe78bcd` (VERIFIED). I did not re-read it. The new state, the kinetic flag of 9.3, is in NETCODE row 9 and the hash. I did not check whether DETERMINISM needs a line for it. |
| G1.4 NETCODE.md | **MET** (changed text only) | The fix-run-3 additions (the kinetic flag in the snapshot and hash) agree with MATH 9.3 and ARCHITECTURE. I did not re-read the whole file. |
| G1.5 FFI.md | **CANNOT TELL** | Unchanged since `fe78bcd`. I did not re-read it. |
| G1.6 ACCEPTANCE: format, ranges, negative check | **MET in form; NOTES' claim in substance is false** | 93 tests, none added or removed. The format checks pass. NOTES row G1.6 says what the model fails is PROVISIONAL, and M1 shows it is not. |
| G1.7 PROBLEMS.md mapped | **CANNOT TELL** | ACCEPTANCE section 8 is byte-identical to `fe78bcd`. I did not redo the mapping. |
| G1.8 Benchmark plan; fresh-context review | **NOT MET** | Benchmarks unchanged since `fe78bcd`; I did not check them. This review is the fresh-context review, and its verdict is FAIL. |
| E1 Outside gate report, no RED | **CANNOT TELL** | Only you run the outside report. In-repo `check` shows no RED, and NEEDS YOUR APPROVAL for ACCEPTANCE.md. |
| E2 Earlier tests pass | N/A | No code. `acceptance/` is unchanged since `b0e220a`. |
| E3 Criteria mapped in NOTES | **MET** | NOTES.md lines 34–49. |
| E4–E7, E10 | N/A | Code phases. |
| E8 Known limits, README | **PARTLY** | README claims nothing (VERIFIED, lines 8–11). The O-1 known limit is understated (M1). |
| E9 | N/A | Code phases; G1.8 covers this phase. |
| E11 Your approval | **NOT MET** | D-009 to D-018 are "not yet". D-021's readings wait for your confirmation. |

---

## 9. What I did not check

- I did not read BRIEF.md, ARCHITECTURE.md, DETERMINISM.md, FFI.md and
  `docs/benchmarks/BENCHMARKS.md` in full. Only the changed parts and the parts the
  request named.
- G1.7's mapping (ACCEPTANCE section 8), and whether BENCHMARKS.md has invented numbers.
- KT-2 and KT-3 scenes, including KT-3 part D and the stacks. I modelled none of them.
- Pass-throughs in AT-10-08: script T has no sweep.
- `check_spec_math.py` sections other than E, F, R, S and T, for checks that cannot fail.
  Inside E, F, R, S and T, only the lines named in m4 were checked by me.
- AT-08-03 at other seeds, at more than 40 cases per band, or with other `b / c` or
  slopes inside the band. I ran 3 bands of 40 cases at 60 Hz, plus one band at 120 Hz and
  with option (b).
- The rest of the 93 tests beyond the changed text.
- DECISIONS-FOR-ANDREW.md: read, and consistent with DECISIONS.md where I compared them
  (D-018, D-021). I did not compare it line by line.

## 10. What I am least sure about

- **Whether the project's box model is close enough to the engine as specified near the
  edge.** It has four corner points, the rows of 8.4 in the order of 8.5, and a
  shifted speculative row. M1 is "the project's model fails", not "the engine fails".
  Option (b) holds the same cases in the same model, so the friction law, not the model's
  contact, is the likely difference. That is INFERENCE.
- **What you meant by "the corner cases".** If you meant the exact corner, M1 is a
  finding about the documents' claims and the known limit. It is not about following
  your order.
- **The rank of M2.** "Friction against the motion" (D-019) is approved, and branch 3 is
  a design choice. What is false is the derivation offered for it. I ranked it MAJOR
  because the documents leave O-1's cause open, and this is my best candidate for it.
- The simplifications of my drop model (section 7, part 3).

---

## Appendix A: the probes for M1 (run against the throwaway clone; scratchpad)

`probe_case44.py`:
```python
import importlib.util, math, os, random, sys, contextlib, io
spec = importlib.util.spec_from_file_location("csm", os.path.join(sys.argv[1], "docs/spec/check_spec_math.py"))
m = importlib.util.module_from_spec(spec)
with contextlib.redirect_stdout(io.StringIO()):
    spec.loader.exec_module(m)
c = m.incline_cases(random.Random(5), 50)[44]
kind, th, mu_s, mu_k, half, yaw = c
tan = math.tan(th)
b, height = 2 * min(half[0], half[2]), 2 * half[1]
print(f"kind {kind}; slope {math.degrees(th):.4f} deg; tan/mu_s = {tan / mu_s:.6f} (stay range: < 0.9); mu_k/mu_s = {mu_k / mu_s:.6f} (range 0.5 to 1; corner 0.5)")
print(f"b/c = {b / height:.4f}; 1.5 max(tan, mu_k) = {1.5 * max(tan, mu_k):.4f}; ratio {b / height / (1.5 * max(tan, mu_k)):.4f} (range: >= 1; corner: = 1 with tan)")
after, during = m.incline_run(c, "spec")
print(f"MATH 9.1-9.3 as written ('spec'): move in the settling {1000 * during:.3f} mm, in the 5 s after {1000 * after:.3f} mm -> "
      f"{'FAILS' if max(after, during) >= 1e-3 else 'passes'} AT-08-03's stay rule")
after, during = m.incline_run(c, "spec", hz=120)
print(f"same at 120 Hz: settling {1000 * during:.3f} mm, after {1000 * after:.3f} mm -> {'FAILS' if max(after, during) >= 1e-3 else 'passes'}")
```

`probe_edge_band.py` draws cases as `incline_cases` does, with `tan / mu_s` limited to a
band. `probe_edge_band2.py` reruns the first band, with seed `Random(850)`, at 120 Hz and
with rule `"exact"`.
```python
def cases(rng, n, lo, hi):
    out = []
    for _ in range(n):
        th = math.radians(rng.uniform(5, 50)); tan = math.tan(th)
        mu_s = tan / rng.uniform(lo, hi); mu_k = mu_s * rng.uniform(0.5, 1.0)
        b1, b2 = rng.uniform(0.2, 2.0), rng.uniform(0.2, 2.0)
        height = min(b1, b2) / (1.5 * max(tan, mu_k) * rng.uniform(1.0, 4.0))
        out.append(("stay", th, mu_s, mu_k, (b1 / 2, height / 2, b2 / 2), rng.uniform(0, 2 * math.pi)))
    return out
for lo, hi, n in ((0.85, 0.9, 40), (0.8, 0.85, 40), (0.2, 0.8, 40)):
    fails = [c for c in cases(random.Random(int(lo * 1000)), n, lo, hi) if max(m.incline_run(c, "spec")) >= 1e-3]
    # printed: count, and tan/mu_s, mu_k/mu_s and the largest move of each failing case
```
(The module is loaded as in `probe_case44.py`. A stay case fails when the larger of its
two moves is 1 mm or more, which is AT-08-03's rule.)

## Appendix B: `review3_rederive.py` (my rederivations; section 7)

```python
import math, random
G = 9.81
def dot(a, b): return sum(x * y for x, y in zip(a, b))
def cross(a, b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def add(a, b): return tuple(x + y for x, y in zip(a, b))
def sub(a, b): return tuple(x - y for x, y in zip(a, b))
def mul(s, a): return tuple(s * x for x in a)
def norm(a): return math.sqrt(dot(a, a))
def unit(a): n = norm(a); return mul(1.0 / n, a)
def matvec(M, v): return tuple(dot(r, v) for r in M)
def inv2(M):
    (a, b), (c, d) = M; det = a * d - b * c
    return ((d / det, -b / det), (-c / det, a / det))
def mv2(M, v): return (M[0][0]*v[0] + M[0][1]*v[1], M[1][0]*v[0] + M[1][1]*v[1])
def n2(v): return math.hypot(v[0], v[1])

def point_matrix(m, Iinv, r):      # K e = e/m + (I^-1 (r x e)) x r  (MATH 11.2, one body against static ground)
    cols = [add(mul(1.0 / m, e), cross(matvec(Iinv, cross(r, e)), r)) for e in ((1, 0, 0), (0, 1, 0), (0, 0, 1))]
    return tuple(tuple(cols[j][i] for j in range(3)) for i in range(3))
def basis_92(n):                   # MATH 9.2
    t1 = unit((n[1], -n[0], 0.0)) if abs(n[0]) >= 0.57735 else unit((0.0, n[2], -n[1]))
    return t1, cross(n, t1)
def kt_of(K, t1, t2):
    return ((dot(t1, matvec(K, t1)), dot(t1, matvec(K, t2))), (dot(t2, matvec(K, t1)), dot(t2, matvec(K, t2))))
def branch(jt, s, Kt, L, slides):  # MATH 9.1 as written now
    Ki = inv2(Kt); ks = mv2(Ki, s); js = (jt[0] - ks[0], jt[1] - ks[1])
    if n2(js) <= L: return js, 1
    if slides: return (-L * s[0] / n2(s), -L * s[1] / n2(s)), 2
    return (L * js[0] / n2(js), L * js[1] / n2(js)), 3
def exact_law(Kt, js, L):          # (K_t + a I) j = K_t j*, |j| = L; bisection on a
    kjs = mv2(Kt, js)
    def j_of(a): return mv2(inv2(((Kt[0][0] + a, Kt[0][1]), (Kt[1][0], Kt[1][1] + a))), kjs)
    lo, hi = 0.0, 1.0
    while n2(j_of(hi)) > L: hi *= 2.0
    for _ in range(200):
        mid = 0.5 * (lo + hi)
        if n2(j_of(mid)) > L: lo = mid
        else: hi = mid
    return j_of(hi), hi
def angle_deg(a, b):
    return math.degrees(math.acos(max(-1.0, min(1.0, (a[0]*b[0] + a[1]*b[1]) / (n2(a) * n2(b))))))

def part1():
    m, a = 43.12, 0.8535; I = m * (2 * a) ** 2 / 6.0
    Iinv = ((1 / I, 0, 0), (0, 1 / I, 0), (0, 0, 1 / I))
    K = point_matrix(m, Iinv, (a, -a, a)); t1, t2 = basis_92((0.0, 1.0, 0.0)); Kt = kt_of(K, t1, t2)
    s = (dot((1.0, 0, 0), t1), dot((1.0, 0, 0), t2))
    old, _ = branch((0.0, 0.0), (100 * s[0], 100 * s[1]), Kt, 1.0, slides=False)
    new, b = branch((0.0, 0.0), (100 * s[0], 100 * s[1]), Kt, 1.0, slides=True)
    # ... prints the angles of old and new against -x in world space
    rng = random.Random(3); rows = []
    for _ in range(2000):          # random box points: mass 0.1-100 kg, sides 0.05-2 m, r inside the box, random normal
        m = rng.uniform(0.1, 100.0); ext = [rng.uniform(0.05, 2.0) for _ in range(3)]
        Ib = (m / 12 * (ext[1]**2 + ext[2]**2), m / 12 * (ext[0]**2 + ext[2]**2), m / 12 * (ext[0]**2 + ext[1]**2))
        Iinv = ((1 / Ib[0], 0, 0), (0, 1 / Ib[1], 0), (0, 0, 1 / Ib[2]))
        r = tuple(rng.uniform(-0.5, 0.5) * e for e in ext); n = unit(tuple(rng.gauss(0, 1) for _ in range(3)))
        Kt = kt_of(point_matrix(m, Iinv, r), *basis_92(n))
        js = (rng.gauss(0, 1), rng.gauss(0, 1)); L = n2(js) / rng.uniform(1.0001, 100.0)
        j, alpha = exact_law(Kt, js, L)
        # checks: |j| = L; alpha = |K_t (j - j*)| / L; j opposes K_t (j - j*); branch 2 fed s = K_t (j - j*) returns j
        rows.append((n2(js) / L, angle_deg((L * js[0] / n2(js), L * js[1] / n2(js)), j)))   # branch 3 vs exact
    # ... prints rows binned by |j*|/L; then 3,000 random points in two bases (9.2's and one turned) for all branches

def sphere_slide(v0, mu, hz, nsub):  # MATH 8.5 per substep: friction impulse first, then the move
    h = 1.0 / hz / nsub; v, w_r, x, t, k = v0, 0.0, 0.0, 0.0, 0
    while True:
        dj = min((v - w_r) / 3.5, mu * G * h)       # K = 7/(2m) for a solid sphere's contact point
        v -= dj; w_r += 2.5 * dj; x += v * h; t += h; k += 1
        if k % nsub == 0 and abs(v - w_r) <= 1e-9 * v0: return x, v, t
def part2():                         # 8 corners + 1000 random (v0 1-10, mu 0.1-0.9) per (nsub, hz)
    # d = 12 v0^2 / (49 mu g), t* = 2 v0 / (7 mu g); counts x < d - v0 h/7 and x > d + 5 v0 h_tick/7;
    # compares (d + 5 v0/7 (t - t*)) - x with (mu g / 2)(h t* - delta (h - delta)), delta = t* - floor(t*/h) h
    ...

def drop(H, hz, nsub, margin=0.020, gap=0.005):
    h = 1.0 / hz / nsub; y, v = H, 0.0
    for _ in range(10 ** 6):
        row = y <= margin; v_start, y0 = v, y; hit = False
        for _ in range(nsub):
            v += G * h
            if row and v > y / h: v = y / h; hit = True
            y -= v * h
        if row and hit: return v_start                       # speed at the start of the landing tick (13.2)
        travel = y0 - y
        if not row and travel > min(margin, 0.125):          # swept tick (10.2); 10.3's loop on the straight path
            step = y0 - gap / 2
            if step < travel: y = y0 - step                  # hit: put there, END-of-tick velocity kept (10.4)
    raise RuntimeError("no landing")
def part3():                         # rates 30/60/120/240 Hz x 1/2/4/8 substeps, 1500 drops H 0.1-10 m, Random(29)
    # q = (drop(H) - sqrt(2 g H)) / (g / hz); counts q >= 1 - 1/(2 nsub) and q <= -1.5
    ...
```
This copy is condensed. The `...` and the `# checks:` and `# compares` comments stand
for loops, checks and prints that are written out in the full file. The full file, 255
lines, is `review3_rederive.py` in this session's scratchpad. It is not in the
repository, because this review may add only this file. The scratchpad can be cleared,
so to keep the script, it has to be copied out.

---

## Verdict: FAIL

Two major findings:
- **M1:** AT-08-03 judges stay cases that the project's own model says the specified
  engine fails, and NOTES.md claims the opposite.
- **M2:** MATH 9.1's derivation of its third branch is false for box corners.

Neither needs a rule changed by me. Both need your decision (M1: (a), (b) or (c)) and a
fix run before `docs/spec/ACCEPTANCE.md` is locked.

Review 2's eleven findings are fixed. O-2 and O-3 are fixed. O-4 is deferred as you
ordered. O-1 is only partly settled.
