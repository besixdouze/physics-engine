# Phase 01 notes (written by Claude Code; rewritten every run)

- Run type: **fix** (fix run 4, small, bookkeeping), on the user's decisions of 2026-12-04
  (D-021). No review named them. The report of fix run 3 is in git:
  `git show 8453f1b:docs/phases/phase-01/NOTES.md`.
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`). The session
  reports a reasoning effort of 80; I do not know its name for that level.
- Date: 2026-12-04.
- **This file is being written as fix run 4 goes.** The table below is kept up to date
  with each commit. The other sections are written in the run's last step.
- No engine code was written. Rust is not installed on this PC. **Clippy did not run.
  Nothing was compiled. No Rust test ran.** Everything "run" below is a Python script
  (`python -I`).

## Review findings handled (fix runs only)

These are not review findings. They are the items of the user's order for this run.

| Finding | What I did | Evidence |
|---|---|---|
| D-021 | The user's five points of 2026-12-04 are recorded in `docs/DECISIONS.md` as D-021, in the user's words, with the reminder that Phase 8 must settle the two PROVISIONAL items. Nothing else was approved: D-009 to D-018 still say "not yet". D-001 to D-020 are character for character what fix run 3 left. | `python -I docs/phases/phase-01/check_spec_docs.py D21`: "TEXT CHECKS OF D21 PASSED" (15 lines "ok"). Commit "P01 fix: D-021". |
| O-4 | **Option (d) with the safeguard, as you ordered.** AT-10-08's upper speed bound (the plate's speed plus 0.1 m/s) is judged for the sphere only. For the box, the capsule and the hull it is PROVISIONAL: the test has a line "- PROVISIONAL" that says what is reported meanwhile and that Phase 8 must set the bound from the prototypes of gate G8.1. The lower bound (0.98) is judged for all four shapes. Neither number changed. **The solver was not changed:** `MATH.md` and the other spec files are character for character what fix run 3 left. `ACCEPTANCE.md` section 1 has a new part that says what PROVISIONAL means, with the table (this row first). Section 10 item 17, D-021 and `STATUS.md` ("In Phase 8") carry the reminder; ROADMAP.md was not edited. | `python -I docs/phases/phase-01/check_spec_docs.py O4`: "TEXT CHECKS OF O4 PASSED", among them "AT-10-08: 'Tolerance' has only gained text: without the note after the rule and the last paragraph it is word for word what fix run 3 left" and "the solver and the rest of the specs are not changed: docs/spec/MATH.md is character for character what fix run 3 left". Nothing was run in a model for this item. Commit "P01 fix: O-4". |
| O-1 | not started | |
| AT-08-01 | not started | |
| AT-08-03 | not started | |
| PROVISIONAL table | not started | |
| DECISIONS-FOR-ANDREW.md | not started | |
| Marks and check scripts | Started with the first commit: `check_spec_docs.py` has the group MARKS4 (every block that differs from fix run 3's text carries "unreviewed (fix run 4)"). MARKS3 and NOTES3 now read fix run 3's text in git (8453f1b), because this run changes what they looked at. | not finished |
