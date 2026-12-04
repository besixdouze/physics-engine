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
