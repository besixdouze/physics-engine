# Phase 01 notes (written by Claude Code; rewritten every run)

- Run type: **fix** (fix run 3), for the three open points O-1 to O-3 that fix run 2 found
  and left open, on the user's decisions of 2026-12-03 (D-020). The report of fix run 2 is
  in git: `git show 136140d:docs/phases/phase-01/NOTES.md`.
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`), effort high.
- Date: 2026-12-03.
- **This file is being written as fix run 3 goes.** The table below is kept up to date
  with each commit. Every other section is written in the last step of the run.
- No engine code was written. Rust is not installed on this PC. **Nothing was compiled
  and no Rust test ran.** Everything "run" below is a Python script (Python 3.15.2,
  `python -I`).

## Review findings handled (fix runs only)

These are not review findings: no review named them. Fix run 2 found them. Every model is
plain Python in double precision (`docs/spec/check_spec_math.py`).

| Finding | What I did | Evidence |
|---|---|---|
| O-1 | **Both changes you ordered are written. 0 of 60 was NOT reached: 10 of 60 at the corner of the stay range, where it was 16. O-1 stays open.** (1) AT-08-03 states the start (created at rest, `LINEAR_SLOP` inside the surface) and that the first 0.5 s are settling. The stay rule is now: less than 1 mm from the placing during the settling, and less than 1 mm during the 5 s after it. No limit was widened; the settling got the same 1 mm as its own limit (my choice; cost stated in the test: up to 2 mm after 5.5 s, where it was 1 mm after 5 s). (2) `MATH.md` 9.3: a point is kinetic only if its slip is above `STATIC_FRICTION_SPEED` at this tick start and was above it at the last one. **This adds state:** one flag per contact point, in the manifold, the snapshot and the hash (`NETCODE.md` 3 row 9, `ARCHITECTURE.md` 4.1 and stage 2, note in D-013). **Why 0 cannot be reached by 9.3 alone:** with no point ever sorted kinetic, 3 of 60 boxes still slide away on static friction, through the third branch of `MATH.md` 9.1. My sentence in fix run 2 that the cause is in 9.3 alone was wrong, and is corrected in 9.1, 9.3, D-018 and ACCEPTANCE section 10. **Option (b), offered and not adopted:** 1 of 60 at the corner; on four sets of 60 boxes 8 of 240 at 60 Hz and 0 of 240 at 120 Hz, against 33 and 8 with rule (a). Rule (a) stays, as you decided. Scene 5 and AT-08-04 were checked again. | Before, `python -I docs/spec/check_spec_math.py r`: "ok O-1 reproduced: at the corner of AT-08-03's stay range the modelled box slides away, the same boxes with either rule: 16 of 60". After: "ok O-1 after fix run 3: the change to 9.3 lowers the count and does NOT reach 0 with MATH 9.1: 10 of 60 fail, and 10 of them slide away for good; 16 before"; "33 of 240 fail at 60 Hz (32 slide away), 8 of 240 at 120 Hz (6)"; "no point ever kinetic: 8 (3), of 60"; option (b): "1 of 60", "8 of 240 fail at 60 Hz (5 slide away)", "0 + 0 + 0 + 0 = 0 of 240" at 120 Hz. In range: "MATH 9.1 now: stay: 0 of 43 move 1 mm or more (largest 0.429 mm in the settling, 0.014 mm in the 5 s after it); slide: 0 of 37 outside 2%". AT-08-04: "largest error / tolerance 0.44 now and 0.44 then; largest drift / (0.5% of d) 0.29 now and 0.29 then". Scene 5: "case [44] before, [44] now; with option (b): 0 of 23". `check_spec_docs.py O1`. Commit "P01 fix: O-1". |
| O-2 | not started | |
| O-3 | not started | |
