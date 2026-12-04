# Phase 01 notes (written by Claude Code; rewritten every run)

- Run type: **fix** (fix run 5), on `docs/phases/phase-01/P01-fresh-context-REVIEW-3.md`
  (verdict FAIL: M1, M2, m1 to m5) and the user's decisions of 2026-12-04 (D-022). The
  report of fix run 4 is in git: `git show 34a57de:docs/phases/phase-01/NOTES.md`.
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`). The session
  reports a reasoning effort of 80; I do not know its name for that level.
- Date: 2026-12-04.
- No engine code was written. Rust is not installed on this PC. **Clippy did not run.
  Nothing was compiled. No Rust test ran.** Everything "run" below is a Python script
  (Python 3.15.2, `python -I`).

**THIS FILE IS BEING WRITTEN AS THE RUN GOES.** It is rewritten from the template in the
last step. Until then the table below is the running record, one row per finished item.

## Review findings handled (fix runs only)

| Finding | What I did | Evidence |
|---|---|---|
| D-022 | The user's five points of 2026-12-04 are recorded in `docs/DECISIONS.md` as D-022, in the user's words, with what they replace in D-019, D-020 and D-021. Nothing else was approved. | `docs/DECISIONS.md`, D-022. Commit "P01 fix: D-022". |
| M1 and M2, reproduced first | Before any rule was changed, check script R got four new checks that run the review's probes on `MATH.md` 9.1 to 9.3 as fix run 4 left them. M1: scene 5's case [44] moves 15.479 mm in the settling and 4864.203 mm after it at 60 Hz (27.847 mm and 5045.323 mm at 120 Hz); 6 of 40 stay cases with `tan / mu_s` in [0.85, 0.9) fail at 60 Hz and 6 of 40 at 120 Hz, with `mu_k` from 0.75 to 0.98 of `mu_s`; 0 of 40 in each of the two bands below. M2: branch 3 against the exact one-point law on the review's 2,000 box points: up to 10.98, 31.69 and 37.69 degrees off. All are the review's numbers to the last digit. | `python -I docs/spec/check_spec_math.py r` at this commit: "CHECKS OF SECTION(S) R PASSED", 44 lines "ok" (40 before), among them "ok   M1 reproduced: 6 of 40 stay cases with tan / mu_s in [0.85, 0.9) fail at 60 Hz and 6 of 40 at 120 Hz; none fails in the two bands below". Commit "P01 fix: M1 and M2 reproduced". |
| M1 and M2, the rule in the model (D-022, point 1) | The check script has the user's rule: over the limit, the exact Coulomb law for one point, by 5 Newton steps from a fixed start with no early exit (`friction_law`, rule name `spec`). The rule of fix runs 2 to 4 is kept as `run4`, so N1, O-1, M1 and M2 stay reproducible; section R runs it and says so. New section U: the table of the error after 0 to 8 steps against a bisection, in double and in single precision; the largest condition number of `K_t` for boxes (at most 7, derived), tetrahedra and capsules; AT-08-04's 63 runs; AT-08-03's 80 cases; scene 5; the review's 40 cases; the dense sweep of 950 stay cases at 60 and 120 Hz; resting stacks. **The sweep does not show 0 failures: 11 of 950 at 60 Hz (8 of 240 at the corner, 3 of 710 off it), 0 of 950 at 120 Hz. And a 15-cube stack does not rest in the model, with either rule (new open point O-5).** Two of my own first checks failed and were fixed before this commit: a finite difference with too coarse a step; and a claim that `L = 0` always gives a zero impulse, which is false where `|j*|^2` rounds to zero. That end is now pinned as it is and stated as a known limit. | `python -I docs/spec/check_spec_math.py e`, `r`, `t`, `u` at this commit: each ends "CHECKS OF SECTION(S) ... PASSED"; U has 32 lines "ok", R 44. U prints "TOTAL: 11 of 950 fail at 60 Hz (6 of them still move after the settling: they slide away); 0 of 950 fail at 120 Hz." Commit "P01 fix: check script: the rule at the limit". The whole script is run at the end of the run. |
