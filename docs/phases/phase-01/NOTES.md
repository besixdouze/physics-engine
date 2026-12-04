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
| O-1 | **Left as a known limit, as you ordered.** AT-08-03 has a line "- PROVISIONAL" for the stay cases at the corner of its stay range, and the table in `ACCEPTANCE.md` section 1 has the row (Phase 8 revisits it). **Not changed:** the stay range (the test's Setup, Ranges and Expected are word for word what fix run 3 left), `MATH.md` 9.1 to 9.3 (no rule), and D-018 (option (b) is not written out). **My reading of "the corner cases":** the stay cases with all three of `tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s` and `b / c = 1.5 tan(theta)`, at any slope and base. A stay case near the corner is judged in full. Scene 5 of the solver comparison is not made PROVISIONAL ("do not change any rule"). Both are stated in the test, in section 10 item 13 and in D-021, and both are questions below. | `python -I docs/phases/phase-01/check_spec_docs.py O1P`: "TEXT CHECKS OF O1P PASSED", among them "AT-08-03: 'Ranges' is word for word what fix run 3 left (the range is not narrowed)", "no rule is changed: MATH 9.1 to 9.3 are character for character what fix run 3 left" and "option (b) is not written out: D-018 is character for character what fix run 3 left and still names (b) as not taken". Nothing was run in a model for this item: the counts (10 of 60; 33 of 240; 8 of 240) are fix run 3's. Commit "P01 fix: O-1". |
| AT-08-01 | not started | |
| AT-08-03 | **The two 1 mm limits are kept as written.** The rule is unchanged. The test's Tolerance has one more sentence: you decided it (D-021, point 4), and the stricter option of D-020 is not taken. | `check_spec_docs.py O1P`: "AT-08-03: the two 1 mm limits are kept as written: 'Tolerance' is fix run 3's text word for word, plus the one sentence that says the user decided it". Same commit as O-1. |
| PROVISIONAL table | not started | |
| DECISIONS-FOR-ANDREW.md | not started | |
| Marks and check scripts | Started with the first commit: `check_spec_docs.py` has the group MARKS4 (every block that differs from fix run 3's text carries "unreviewed (fix run 4)"). MARKS3 and NOTES3 now read fix run 3's text in git (8453f1b), because this run changes what they looked at. | not finished |
