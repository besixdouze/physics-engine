# Phase 01 notes (written by Claude Code; rewritten every run)

**This file is being written as fix run 2 goes.** A row that says "not started" is not
done. The report of the first fix run is in git:
`git show fe78bcd:docs/phases/phase-01/NOTES.md`.

- Run type: **fix** (fix run 2), for the findings N1 to N11 of
  `docs/phases/phase-01/P01-fresh-context-REVIEW-2.md` (verdict FAIL: 1 blocker, 1 major,
  9 minor).
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`), effort xhigh.
- Date: 2026-12-03. The session was shortened into a summary more than once, so I worked
  from the files, the saved outputs and the commits.
- No engine code was written. Rust is not installed on this PC. **Clippy did not run.
  Nothing was compiled. No Rust test ran.** Everything "run" below is a Python script.

## Review findings handled (fix runs only)

Every model is plain Python in double precision (`docs/spec/check_spec_math.py`, sections
by letter). "Before" is a check that shows the fault on the text as the review read it
(commit fe78bcd), run before the fix.

| Finding | What I did | Evidence |
|---|---|---|
| N1 (blocker) | **Fixed as you decided (D-019): at the limit a sliding point's friction impulse is against its slip.** `MATH.md` 9.1 rewritten: the 2x2 solve is kept inside the limit; over it, a sliding point gets `mu j_n` against the slip; a point that is not sliding gets the limit along the solved vector, which is also the rule for a zero or tiny slip. "Slides" means sorted kinetic by 9.3 and slipping faster than `STATIC_FRICTION_SPEED`. 9.2 has the warm-start rule; 9.3 and 8.7 have a note. D-018 rewritten, not approved. AT-08-04's limits are unchanged; it and AT-08-10 got a negative check for the old rule. The script's fixed "1.000 / 1.000 / 1.000" line is now computed, and the basis check now runs with the limit on. **Three things you should know:** (1) a rule that opposes any slip, however small, lost static friction in the model, so the third branch is needed; (2) the review's option (b) was modelled too and does at least as well (question 2); (3) re-checking AT-08-03 found O-1 and O-2 below, which are open. | Before: the review's `friction_at0804.py`, unchanged: "9.1: 63 runs: fail AT-08-04 in 53". My own model, old rule: 54 of 63, error up to 16.58 times the tolerance. After, `python -I docs/spec/check_spec_math.py r`: "ok the rule of MATH 9.1 passes all 63 with AT-08-04's limits unchanged, under either reading of h: 63 of 63; largest error / tolerance 0.44". AT-08-03: 27 of 37 slide cases outside 2% before, 0 after; 0 of 43 stay cases move. Scene 5: sliding half 11 of 27 outside before, 0 after; resting half 1 of 23 outside before and after (O-1). `check_spec_docs.py N1`: 33 checks pass. Commit "P01 fix: N1". |
| N2 (major) | **Chosen: the wider bound, derived. Your preferred option was not taken; why is in D-019 and in question 3.** AT-13-07's approach speed must now lie between `v - 1.5 g h_tick` and `v + (1 - 1/(2 n_sub)) g h_tick` (0.875 `g h_tick` with 4 substeps). Derivation (`MATH.md` 9.6): a tick that is swept starts with the gap above `SPECULATIVE_MARGIN`, so below `v - g h / 2`; the swept ball keeps its end-of-tick velocity, `g h_tick` more. Written from the step scheme, not fitted: the model reaches 0.785 of the 0.875. AT-13-07 also got an equality (the reported speed is the ball's speed at the start of the landing tick, within `1e-5 v`) and one more negative check, so the wider bound cannot hide a wrong report. `MATH.md` 9.6, 10.4, 10.5 and 13.2 now say that the kept velocity is the end-of-tick one and what follows; 9.6's sentence "the impulse is within `2 m g h_tick`" is withdrawn (2.65 with the sweep; AT-13-07's own tolerance holds). Script F now models the margin and the sweep. D-017 has a note, no rule of it changed. **Why not the redefinition:** a speed read inside the landing tick is worse (3,880 of 4,000 above `v`); the speed at the true moment of the hit does keep the old bound in the model, and needs per-substep velocity records, a value carried to the next tick (new state in snapshot and hash) and a rule for spin and kinematic shapes. That is a change to D-017 and D-013, so it is yours first. | Before, script F with the review's seed: "60 Hz: swept before landing in 3551; approach speed minus sqrt(2 g H): from -0.961 to +0.787 g h_tick; above sqrt(2 g H) in 2896 of 4000" (120 Hz: 2318; 240 Hz: 1301: the review's three counts). After: "ok AT-13-07, new upper bound v + (1 - 1/(2 n_sub)) g h_tick: 0 drops above it, for 1, 2, 4 and 8 substeps: 0 of 12000 (the old bound `v`: 5330)"; "lower bound ... lowest -1.483 g h_tick"; impulse "largest 0.718" of its tolerance; AT-08-06 energy "at most 0.969". Option (ii): "0 of 4000 above; lowest -0.299 g h_tick". `check_spec_docs.py N2`: 23 checks pass. Commit "P01 fix: N2". |
| N3 (minor) | **Fixed: the copy rule of `MATH.md` 12 has the joint condition of 5.3.** A manifold that is not in the pair list is carried over only if no joint between the two bodies disables their collision. Stated with it, from rules that were already there: the manifold is dropped in the first tick after the joint exists, with an end event; that is "a contact removed", so stage 4 wakes both islands. Stated and not changed: making a joint is not by itself a wake reason. AT-09-03 got the case both ways (collision off and on) and a mutation. `ARCHITECTURE.md` stage 2 points to `MATH.md` 12 for the rule and was not edited. | Before, `python -I docs/spec/check_spec_math.py s`: "copy rule as review 2 read it: a manifold that is not allowed stays in the buffer in 300 of 300 worlds, for 15.0 ticks on average"; "ok N3 reproduced: without the joint condition a jointed sleeping pair's manifold is carried on for ever". After: "copy rule with the joint condition: in 0 worlds; the manifold is dropped once, with an end event, in 300 of 300". `check_spec_docs.py N3`: 5 checks pass, the first on the text of fe78bcd. |
| N4 (minor) | **Fixed: `MATH.md` 10.3 writes the loop out.** The test "`step >= bound (T - t)`: no hit in this tick" comes before the division, so `bound = 0` ends there with no special case and no division, and the end of the tick is a stated outcome. Nothing else in 10.3 changed. The script's `advance()` is now this loop (it had a guard for `bound <= 0` that the document did not have). | Before: "ok N4 reproduced: the loop as MATH 10.3 was written divides by zero for a sliding body (in f32: an infinite t, then NaN)". After: "ok N4: the loop as it is written now reports 'no hit' for 2,000 sliding bodies, with no division"; "for every other case the rewritten loop gives what the loop before gave (3,000 spinning boxes): same outcome and step count in 3000 of 3000; largest difference in t 0.0e+00 s". Section J's saved output is line for line what it was. `check_spec_docs.py N4`: 8 checks pass. |
| N5 (minor) | **Fixed: AT-10-09's rolling cases stay inside the spin envelope.** Rolling speed 3 to 25 m/s and a radius of at least `v / (50 rad/s)`; the sizes are said to be full extents. The sliding cases, Expected and Tolerance are unchanged. `MATH.md` 10.2 now says that `angle(q0, q1)` is at most pi (188 rad/s at 60 Hz), which is outside the envelope of 10.4 (INFERENCE). The rolling range got narrower (30 to 25 m/s): the largest ball allowed, radius 0.5 m, cannot roll faster inside 50 rad/s. That removes cases where nothing is promised; it is not a looser tolerance. | Before: "AT-10-09 as review 2 read it: up to 30 m/s with bodies from 0.05 m: 600 rad/s if 0.05 m is the radius, 1200 rad/s if it is the diameter"; "ok N5 reproduced: the rolling cases of AT-10-09 were up to 24 times outside the envelope's spin". After: "largest spin 50.0 rad/s; smallest radius 0.071 m" in 2,000 draws; every case still moves more than the sweep threshold. `check_spec_docs.py N5`: 7 checks pass. |
| N6 (minor) | **Fixed: AT-08-06 says "mean absolute error", the mean of `|E - e^2 g H|` in J/kg.** The ratio 0.35 to 0.65 is unchanged. The test now names the two other readings and says that both fail a correct ball. The second (each error divided by `e^2 g H` first) I found while fixing: it is what script F's older, sweepless check computes, and with the sweep it fails too, so the unit had to be stated as well. | Before, script F: "mean SIGNED error: 0.233, -0.438"; "ok N6 reproduced: read as a signed mean, AT-08-06's ratio rule (0.35 to 0.65) fails for a correct ball". After: "ok N6: read as the mean ABSOLUTE error, the ratio is inside 0.35 to 0.65 with the sweep: 0.424 to 0.557"; ten other sets of 500 heights: "0.409 to 0.550", 0 of 20 ratios outside (the relative form: 6 of 20 outside, 0.464 and 0.709 on the first set). `check_spec_docs.py N6`: 6 checks pass. Commit "P01 fix: N3 to N6". |
| N7 | not started | |
| N8 | not started | |
| N9 | not started | |
| N10 | not started | |
| N11 | not started | |

### Found in this run, not in the review, NOT fixed

| Id | What | Evidence | What could settle it (each is your decision) |
|---|---|---|---|
| O-1 | **AT-08-03's stay cases, and with them the resting half of scene 5's hurdle (`MATH.md` 8.7), fail in the model near the edge of the stay range.** (a) The test does not say how deep the box starts. Placed touching, it falls 2 mm through the slop with no friction, lands slipping, and `MATH.md` 9.3 sorts it as kinetic for good. (b) Started `LINEAR_SLOP` deep it stays in every random case I drew but one, and at the corner of the range (`tan = 0.9 mu_s`, `mu_k = 0.5 mu_s`) 16 of 60 slide away: the first tick has no stored impulse, a corner ends it slipping faster than `STATIC_FRICTION_SPEED`, and `mu_k` cannot stop the box. The old friction rule gives the same 16. | Script R: "28 of 43 move 1 mm or more, among them 11 of the 11 that have mu_k < tan(theta)" (touching); "16 of 60 slide away with MATH 9.1 now, 16 of 60 with the first rule (the same boxes)"; "after the FIRST tick, with nothing stored yet, a corner slips at up to 17.3 mm/s"; scene 5: "1 of 23 stay cases". | (1) Say in AT-08-03 that the box starts `LINEAR_SLOP` deep and gets a settling time before the 5 s. (2) Change 9.3 so that one tick above the speed does not make a point kinetic. (3) The review's option (b) for the limit: 5 of 60 instead of 16, and the scene 5 case holds. (4) Narrow the stay range. I recommend (1) with (2), after a model of (2). None is done. |
| O-2 | **AT-08-01 asks for the rolling distance within 2% with no term for the tick.** The slip ends at a tick boundary, up to one tick late, and the sphere rolls on meanwhile. | Script R: "here d is off by up to 11.0% (v0 2.85, mu 0.71). One tick of rolling is 43% of d at v0 1, mu 0.9, and 0.48% at v0 10, mu 0.1; it is under 2% only where mu / v0 is under 0.042 s/m". | Add one tick of rolling, `5 v0 h_tick / 7`, to the distance tolerance (it is derived, as the speed and time terms are), or measure `d` at the analytic time. Not done: no review named it, and a tolerance change needs your yes. |

## Result in three lines
(written at the end of the run)

## Gate criteria and evidence
(written at the end of the run)

## Deviations from the plan, and why
(written at the end of the run)

## BLOCKED items (evidence and options)
None so far.

## Known limits and anything stubbed
(written at the end of the run)

## Benchmarks (median, p99, max, body count)
None. No engine exists.

## Scenes to open, and what to try in each
None. Phase 1 is documents only.

## What I am least sure about
(written at the end of the run)

## Questions for the user
1. O-1: which way do you want it settled (table above)?
2. N1: the review's option (b), the exact one-point law, passes every model that the rule
   you chose passes, with less sideways drift and fewer lost boxes in O-1. It costs a
   root search per sliding point and pass. Do you want to keep (a), or see (b) written
   out as a proposal?

3. N2: I took the derived bound. Do you want the redefinition built into the specs as a
   proposal (per-substep velocity records, one carried value per swept body in the
   snapshot and hash, the event and 9.6 reading that value)? In the one-dimensional model
   it keeps AT-13-07's old bound: 0 of 4,000 above `v`.

## Plain-language explanation
(written at the end of the run)
