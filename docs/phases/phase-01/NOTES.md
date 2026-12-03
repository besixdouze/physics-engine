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
| N2 (major) | not started | |
| N3 | not started | |
| N4 | not started | |
| N5 | not started | |
| N6 | not started | |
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

## Plain-language explanation
(written at the end of the run)
