# Phase 01 notes (written by Claude Code; rewritten every run)

## FIX RUN 6: NOT FINISHED (stopped on 2026-12-04, the session's usage limit was reached)

Everything below this section is still fix run 5's report. This section is the state of
fix run 6 (review 4, `P01-fresh-context-REVIEW-4.md`; your decisions D-023). Marked text
is "unreviewed (fix run 6)". No engine code; Rust is not installed; nothing compiled.

| Item | State | Evidence |
|---|---|---|
| D-023 recorded | done, commit 92a1fab | `docs/DECISIONS.md` D-023 |
| 3. O-5 known limit for Phase 9 | done, committed | AT-09-01's note; start of Phase 9 and section 10 item 20 of `ACCEPTANCE.md`; STATUS "In Phase 9". Nothing else changed |
| 1. KT-2 (M1) | done, committed; **the tick, 60, is my choice and waits for your yes** | KT-2 "Settle", Diff-21, D-015 item 21, AT-14-04's note, section 10 item 21; check script V: `python -I docs/spec/check_spec_math.py v` printed "CHECKS OF SECTION(S) V PASSED" (9 checks, 15 s). Static sink of the top cube: 47.6 and 150.4 mm (10 and 20 cubes, 30 Hz), 26.9 and 67.6 mm (60 Hz); from the pose at tick 60 the same stacks are within 0.9 mm. 20 cubes at 30 Hz: 5.6 m from the settled pose at tick 300, "did not settle" by tipping (expected FAIL) |
| 2. O-1 PROVISIONAL group | done, committed. **Three readings inside it are mine and wait for your yes** (D-023: "within 6%" as at least 0.94 of the tallest height; the same cases are judged at 120 Hz; the older corner row left as it was) | The model reads the contact as `MATH.md` 8.4 writes it (`READ_84`); section U counts with it. `python -I docs/spec/check_spec_math.py --full u`: "CHECKS OF SECTION(S) U PASSED", 36 ok lines, 929 s. 5 of 950 fail at 60 Hz (C[94], D2[15], K11[32], K12[24], K13[28]; 2 slide away), 0 of 950 at 120 Hz; the four readings give 11, 5, 5 and 1 (review 4's table). 121 of the 950 are in the group, all 5 failing cases among them; outside it 0 of 829 fail. `ACCEPTANCE.md` section 1 (third row), AT-08-03 (second PROVISIONAL line), Phase 8's start, section 10 item 13; `MATH.md` 9.1 and 9.3; D-018, D-022, D-023; STATUS "In Phase 8". The flag `--full` and the split of sections R, T and U came with this commit, because section U6 needs them |
| 4. m2 and m3 | done, committed (one commit: both are in `MATH.md` 9.1 and share their notes) | m2: "at most 7" now reads "for a contact point on or inside the box"; with a corner 20 mm outside a face the condition number reaches 41.09 on boxes of 1 to 5 cm (review 4: 41.55), where five steps leave at most 2.0e-5 degrees. m3: the table's entries are labelled "the largest in N = 4,000 samples" (1,500 in single precision); a second table gives the same column in 20,000 samples and review 4's own, with its 7.5 degrees. Check script U1 and U3: "m2 reproduced", "m3 reproduced" (19 ok lines in U1 to U3) |
| 4. m4 | done, committed | Reproduced with the project's own functions: a cube of half extent 0.05 m at 2.3 m/s and 120 Hz that starts touching is not swept and ends 19.17 mm deep; the same cube at 1.1 m/s and 60 Hz, 5 mm deep at the start, ends 23.33 mm deep (review 4's two numbers). The two checks of section J now say "pairs that ARE SWEPT"; two new checks hold the reproduction and the band that is not swept (41 of 4,000 over 15 mm, deepest 19.23 mm). `MATH.md` 10.2, the table of 10.4 and 10.5 (d) say that the 14.95 mm is the largest in 4,000 samples and that a body too slow to be swept is held by its rows only. `python -I docs/spec/check_spec_math.py j`: "CHECKS OF SECTION(S) J PASSED", 22 ok lines |
| 4. m5 | **NOT DONE in this tree.** A sub-agent was auditing sections A to D and G to Q in a separate git worktree under `.claude/worktrees/`; its work is not merged and not checked by me | |
| 4. `--full` | done, committed. **The run without the flag takes 216 s here (measured with other jobs running): under 5 minutes.** The run with it: see the end of this run's report | Without `--full` the script runs 205 checks and leaves out 41 in 5 blocks, each printed as NOT RUN where it stands and listed again at the end: section R, the history of the box runs with the rules of fix runs 2 to 4 (27 checks, about 11 minutes); section T, the cause of O-4 (2 checks); section U, the start depth of AT-08-03 (1 check), the dense sweep of 950 cases at both rates and with all four readings (9 checks, about 12 minutes; without the flag the 121 cases of the group are run at 60 Hz) and the secondary stacks (2 checks). The last line then reads "ALL CHECKS THAT RUN WITHOUT --full PASSED (41 checks NOT RUN)". The saved output is a run with `--full`. Counts are before the m5 audit is merged |
| 5. G1.8, E8, E11 | done, committed. **None of the three is met by this run: each needs you** | `ACCEPTANCE.md` section 5, the table "What G1.8, E8 and E11 require, written out"; D-023, "Point 5, carried out". Fixed in documents: the benchmark plan's rows B9 and B15 (one sentence each), and KT-2's expected failure is a written known limit (item 1). Only you: order a fresh-context review that reads all documents (G1.8); say whether README.md should change (E8; I was told not to edit it); the yes or no on D-009 to D-018 and on what the runs chose inside D-019 to D-023, reading D-015's twenty-one differences, locking `ACCEPTANCE.md`, the outside gate report, and the three approval steps of PROMPTS.md (E11) |
| Text checks, saved outputs, gate check | **NOT DONE / NOT RUN.** `check_spec_docs.py` fails now (unknown mark, D-023, the count "twenty" in D-015); `check_spec_math.out.txt` does not have section V | |

Known wrinkle in the commits: D-023's lines on how point 3 was carried out, and the
unused `sep` parameter of the model script (part of item 2), ride in the item 1 commit.
What I am least sure about so far: the choice of tick 60 (D-023 lists tick 120 as the
other choice), and that the model of the sink alone has one contact point per interface.

- Run type: **fix** (fix run 5), on the third fresh-context review
  (`docs/phases/phase-01/P01-fresh-context-REVIEW-3.md`: FAIL, findings M1, M2 and m1 to
  m5) and on the user's decisions of 2026-12-04 about it (D-022). The report of fix run
  4 is in git: `git show 34a57de:docs/phases/phase-01/NOTES.md`.
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`). The session
  reports a reasoning effort of 80; I do not know its name for that level.
- Date: 2026-12-04.
- No engine code was written. Rust is not installed on this PC. **Clippy did not run.
  Nothing was compiled. No Rust test ran.** Everything "run" below is a Python script
  (Python 3.15.2, `python -I`).

## Result in three lines
1. **The friction rule at the limit is replaced, as you ordered** (`MATH.md` 9.1, D-018):
   the exact Coulomb law for one contact point, by five Newton steps from a fixed start,
   with no exit that depends on the data. Review 3's M1 and M2 were reproduced first, on
   the rule as fix run 4 left it. With the new rule the review's 40 cases hold, scene 5
   is cleared and AT-08-04 passes all 63 runs, all in the model.
2. **STOP, as point 3 of your order says: the dense sweep is not clean.** Of 950 stay
   cases of AT-08-03, 0 of 950 fail at 120 Hz and 11 of 950 fail at 60 Hz (8 of 240 at
   the corner, 3 of 710 off it; 6 of the 11 slide away for good). So the PROVISIONAL
   mark of the corner cases and its row stand, nothing was made PROVISIONAL, no range
   was narrowed and no limit was widened. The stack case you ordered found a new open
   point, O-5: AT-09-01's stack of 15 cubes falls over in the model. I changed nothing
   for it.
3. **The five minor findings are fixed, each in its own commit** (I read your STOP as
   covering the PROVISIONAL decision only: question 1). **Nobody has reviewed this
   run.** `gate.py check` says NEEDS YOUR APPROVAL, as before (`ACCEPTANCE.md` is protected and
   not locked). Lock code: 31e24c88135d.

## Gate criteria and evidence
"MET" means: the document exists and has the listed content, and where a review or your
order asked for a change there is one and a passing check. It does not mean a reviewer
agreed. Nothing in this phase is shown by a running engine.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G1.1 ARCHITECTURE.md and MATH.md with derivations, data layout, step order, API and rejected options | `docs/spec/MATH.md` 9.1 (rewritten: the rule, where it comes from, why Newton's method cannot pass the root, why five steps, `kappa <= 7` for a box, the error that is left, the cost), 9.2, 9.3, 8.3, 8.6, 8.7, 10.1, 10.4 and the table of constants (one new row); `check_spec_docs.py RULE5, KEEP5`. `ARCHITECTURE.md` was not edited | MET as documents. Everything fix runs 1 to 5 changed is unreviewed |
| G1.2 A solver comparison plan with decision criteria fixed in advance | `docs/spec/MATH.md` 8.7; D-014 (a note was added; no candidate, value list, budget, ranking rule or hurdle changed: `check_spec_docs.py D21`, "D-014, D-017 and D-020 have only gained text") | MET as a plan. Scene 5 is cleared in the model. **New: the model says Soft Step fails scene 1's hurdle with every value of its list that was run (O-5)** |
| G1.3 DETERMINISM.md lists every source of divergence and how each is handled or tested | `docs/spec/DETERMINISM.md` (not edited: `KEEP5`). The new rule uses `+ - * /` and the square root only, takes the same steps for every input and adds no state (`MATH.md` 9.1) | MET as a list, as before |
| G1.4 NETCODE.md: snapshot contents, both networking models, what the engine will not do | `docs/spec/NETCODE.md` (not edited: `git diff --quiet 34a57de -- docs/spec/NETCODE.md`, exit 0) | MET as a document, as before |
| G1.5 FFI.md: ABI rules, panic and error handling, lifetimes, coordinate conversion | `docs/spec/FFI.md` (not edited: `KEEP5`) | MET, as before |
| G1.6 ACCEPTANCE.md: every test in the required format with parameter ranges and a negative check | `docs/spec/ACCEPTANCE.md` 3 (93 tests, none added or removed, four changed: `KEEP5`); `check_spec_docs.py R8` still passes | MET in form. In substance: **Not everything the model fails is PROVISIONAL.** Fix run 4 wrote in this row that the parts the model fails are PROVISIONAL (your words for it: "everything the model fails is PROVISIONAL"). That was false then: review 3 showed judged stay cases off the corner failing (M1). It is false now in another way. PROVISIONAL are two things: the corner cases of AT-08-03 (the model: 8 of 240 fail at 60 Hz) and AT-10-08's upper speed bound for a box, a capsule and a hull (306 of 900 above it). **Judged, and failing in the model:** 3 of 710 stay cases of AT-08-03 off the corner, at 60 Hz; and AT-09-01's stack of 15 cubes, which falls over (O-5) |
| G1.7 Every item in PROBLEMS.md maps to a feature and a test, or is out of scope | `docs/spec/ACCEPTANCE.md` 8 (not edited: sections 4 to 9 are what fix run 4 left) | MET, as before |
| G1.8 Benchmark plan with no invented numbers. A fresh-context review of all documents | `docs/benchmarks/BENCHMARKS.md` (not edited: `KEEP5`); reviews 1, 2 and 3 | Plan: MET. Review 3 read fix runs 2 to 4: FAIL. **A fresh-context review of this run: NOT RUN** |
| Your order: record the decisions as D-022, dated 2026-12-04, all else still "not yet approved" | Row D-022; `check_spec_docs.py D22, D21` | MET. D-018's approval line names the one thing in it that D-022 decides (deviation 6) |
| M1 and M2: option (c). The exact one-point law by a root search with a fixed number of iterations and a fixed start, no data-dependent exit. State the count and why it is enough, the worst remaining error, the cost per sliding point. Rewrite D-018, 9.1, 9.3 and the tests that rest on them | Rows "M1 and M2, ..."; script section U; `check_spec_docs.py RULE5, N1` | MET |
| Reproduce M1 first (6 of 40; scene 5 case [44]); a dense sweep of the whole stay range (at least 500 cases, the band, the corner, `mu_k` 0.5 to 1.0, 60 and 120 Hz); AT-08-04's 63 runs; a resting stack. No limit widened, no case removed | Rows "M1 and M2, reproduced first", "Points 2 and 3", "A resting stack"; script sections R and U; `check_spec_docs.py SWEEP5, KEEP5` | MET as work: reproduced; 950 cases at both rates; 63 runs pass; stacks of 8 and 10 rest. **The sweep's result: 0 of 950 at 120 Hz, 11 of 950 at 60 Hz** |
| If the sweep shows 0 failures, remove the PROVISIONAL mark and row. If not, STOP and report the numbers; make nothing PROVISIONAL; narrow no range | Row "Points 2 and 3"; `check_spec_docs.py KEEP5` | **The second branch: stopped and reported.** The mark and the row stand; nothing else is PROVISIONAL; every Ranges and Tolerance field is what fix run 4 left but for m1's `<=` and one paragraph of model numbers in AT-10-08 |
| Minor findings: fix all five | Rows m1 to m5; `check_spec_docs.py MINOR5, SELF, N10` | MET, with limits: m3 took 37 checks out and did not make them real; m4 did not audit sections A to D and G to Q of the model script |
| NOTES.md's G1.6 claim is false; correct it | The G1.6 row above; D-022, point 4; `check_spec_docs.py NOTES5` | MET |
| Commit after each item; update NOTES.md as you go | 12 commits and the last one, under "Evidence"; the table of findings grew with each | MET. The reproduction, the rule in the model, the rule in the documents, and the tests with the sweep are four commits of the one item M1 and M2. One commit after m4 holds what belongs to no single finding: point 4 of D-022 written out, the count of the rule's cost, the plain-language page and STATUS.md |
| Mark changed text "unreviewed (fix run 5)" | `check_spec_docs.py MARKS` | MET. While I worked the mark check found 12 blocks of `MATH.md` 9.1 and two places in `ACCEPTANCE.md` section 2 without the mark; they have it now |
| Do not lock ACCEPTANCE.md; no `gate.py report`, `lock` or `unlock`; no G2.7; no edit of a locked file, BRIEF.md or README.md | `git diff --quiet b0e220a -- <locked files>`: exit 0; README.md: exit 0; `check_spec_docs.py KEEP5`: "docs/BRIEF.md is character for character what fix run 4 left" (the same for ROADMAP.md, README.md, CLAUDE.md, tools/gate/gate.py). Under "Evidence" | MET. None of the three commands was run. The guard stopped no command in this run |
| Do not tune KT-2 or KT-3 | `check_spec_docs.py PROV`: "KT-2 and KT-3 are character for character what fix run 3 left"; `KEEP5`: every row of the table of constants is what fix run 4 left | MET. Diff-20 names a sentence that was already there. O-5 touches KT-2's scene, and nothing was changed for it |
| Claim nothing about Rust | This file | MET |
| E1 Outside gate report has no RED | You run the report | NOT RUN (yours). My `check`: under "Evidence" |
| E3 Each criterion maps to a document section | This table | MET |
| E8 Known limits written down; README matches what exists | "Known limits" and "Still unfixed" below. README.md is unchanged and lists no capability | MET |
| E11 I approve: tag and lock | Yours | NOT RUN |

E2, E4 to E7, E9 and E10 do not apply to a documents phase.

## Review findings handled (fix runs only)
Each row was added with the commit that did the work.

| Finding | What I did | Evidence |
|---|---|---|
| D-022 | The user's five points of 2026-12-04 are recorded in `docs/DECISIONS.md` as D-022, in the user's words, with what they replace in D-019, D-020 and D-021. Nothing else was approved. | `docs/DECISIONS.md`, D-022. Commit "P01 fix: D-022". |
| M1 and M2, reproduced first | Before any rule was changed, check script R got four new checks that run the review's probes on `MATH.md` 9.1 to 9.3 as fix run 4 left them. M1: scene 5's case [44] moves 15.479 mm in the settling and 4864.203 mm after it at 60 Hz (27.847 mm and 5045.323 mm at 120 Hz); 6 of 40 stay cases with `tan / mu_s` in [0.85, 0.9) fail at 60 Hz and 6 of 40 at 120 Hz, with `mu_k` from 0.75 to 0.98 of `mu_s`; 0 of 40 in each of the two bands below. M2: branch 3 against the exact one-point law on the review's 2,000 box points: up to 10.98, 31.69 and 37.69 degrees off. All are the review's numbers to the last digit. | `python -I docs/spec/check_spec_math.py r` at this commit: "CHECKS OF SECTION(S) R PASSED", 44 lines "ok" (40 before), among them "ok   M1 reproduced: 6 of 40 stay cases with tan / mu_s in [0.85, 0.9) fail at 60 Hz and 6 of 40 at 120 Hz; none fails in the two bands below". Commit "P01 fix: M1 and M2 reproduced". |
| M1 and M2, the rule in the model (D-022, point 1) | The check script has the user's rule: over the limit, the exact Coulomb law for one point, by 5 Newton steps from a fixed start with no early exit (`friction_law`, rule name `spec`). The rule of fix runs 2 to 4 is kept as `run4`, so N1, O-1, M1 and M2 stay reproducible; section R runs it and says so. New section U: the table of the error after 0 to 8 steps against a bisection, in double and in single precision; the largest condition number of `K_t` for boxes (at most 7, derived), tetrahedra and capsules; AT-08-04's 63 runs; AT-08-03's 80 cases; scene 5; the review's 40 cases; the dense sweep of 950 stay cases at 60 and 120 Hz; resting stacks. **The sweep does not show 0 failures: 11 of 950 at 60 Hz (8 of 240 at the corner, 3 of 710 off it), 0 of 950 at 120 Hz. And a 15-cube stack does not rest in the model, with either rule (new open point O-5).** Two of my own first checks failed and were fixed before this commit: a finite difference with too coarse a step; and a claim that `L = 0` always gives a zero impulse, which is false where `|j*|^2` rounds to zero. That end is now pinned as it is and stated as a known limit. | `python -I docs/spec/check_spec_math.py e`, `r`, `t`, `u` at this commit: each ends "CHECKS OF SECTION(S) ... PASSED"; U has 32 lines "ok", R 44. U prints "TOTAL: 11 of 950 fail at 60 Hz (6 of them still move after the settling: they slide away); 0 of 950 fail at 120 Hz." Commit "P01 fix: check script: the rule at the limit". The whole script is run at the end of the run. |
| M1 and M2, the rule in the documents (D-022, point 1) | `MATH.md` 9.1 is rewritten: inside the limit `j_t <- j*`; over it the impulse of size `L` that opposes the slip it leaves, `(K_t + a I) j = K_t j*`, solved by five Newton steps on `1 / |w(c)| = 1` from the fixed start `c = 0` (`FRICTION_NEWTON_STEPS = 5`, in the table of section 1). The text has, as ordered: the count and why it is enough (a box's `K_t` has a condition number of at most 7, derived; five steps are exact to rounding there in double and in single precision); the worst remaining error (the table: 1e-13 degrees at 7, 7e-10 at 16, 1e-6 at 30, 0.004 at 100, 0.98 at 1,000, 4.3 at 10,000, 5.9 at 1,000,000); the cost per sliding point (166 operations per pass, 1,328 per tick, where the old rule used under a dozen; counted, not measured). Also: the proof that Newton cannot pass the root; the two ends of the number range as a known limit; what the models show; and that O-1 is not solved. 9.2 and 9.3 were reworded where they described the old branches, and 9.3 got the result after fix run 5. D-018 was rewritten as a whole. D-022 says how point 1 was carried out and what I chose inside it (Newton, the division by `|j*|`, the count five, the scaling at the end): proposals, "not yet". | `docs/spec/MATH.md` 9.1 to 9.3 and section 1; `docs/DECISIONS.md` D-018 and D-022. Every number is from `python -I docs/spec/check_spec_math.py e u` (previous commit). Commit "P01 fix: MATH 9.1". |
| Points 2 and 3 of D-022: the sweep, AT-08-04, the tests that rest on the rule; **STOP** | **The dense sweep does not show 0 failures, so I took the second branch of the order: the PROVISIONAL mark of AT-08-03's corner cases and its row in the table stand as the user set them; nothing was made PROVISIONAL; no range was narrowed, no limit widened, no case removed.** The numbers, all from the model (check script U; no engine), 950 stay cases, each at 60 and 120 Hz: row A, 150 random over the whole range: 0 and 0. B, 200 random in the band `tan / mu_s` 0.85 to 0.9: 0 and 0. C, 100 on the face `tan = 0.9 mu_s`: 1 at 60 Hz (1.195 mm in the settling, then holds), 0 at 120. D1, 40 on the face `mu_k = 0.5 mu_s` in the band: 0 and 0. D2, 40 on the face of the tallest boxes in the band: 2 at 60 Hz (one slides away, 4.9 m; one moves 1.147 mm and holds), 0 at 120. E1, E2, E3, 40 on each edge: 0 and 0. F, 60 tallest boxes below the band: 0 and 0. Corner, 4 sets of 60: 1, 2, 1 and 4 at 60 Hz (8 of 240, 5 slide away), 0 of 240 at 120 Hz. **Total: 11 of 950 at 60 Hz, 6 sliding away; 0 of 950 at 120 Hz.** With the rule of fix run 4 the same rows: B 17 of 200, C 17 of 100, D2 3 of 40, corner 33 of 240. With no point ever sorted kinetic, 6 of 240 corner boxes fail and none slides away. AT-08-04's 63 runs: 0 fail (0.44 of the tolerance; drift 0.095 of its limit). The tests' text: AT-08-03's open point is rewritten with these numbers and its PROVISIONAL line says why it stands; AT-08-04 and AT-08-10 name the new rule (no limit changed); scene 5 of `MATH.md` 8.7 is cleared in the model (0 of 23, 0 of 27; case [44] moves 0.306 mm and 0.010 mm); D-014 has a note. Check script T, the model of AT-10-08, uses 9.1, so its numbers moved: 108 + 109 + 89 = 306 of 900 (107 + 109 + 90), up to 2.20 m/s (2.15), spin up to 32.3 rad/s (18.8); the documents say so where they quote it. **My reading of "STOP"**: stop at this decision and report; I did not read it as leaving the minor findings undone. It is recorded in D-022 as mine. | `python -I docs/spec/check_spec_math.py u`: "TOTAL: 11 of 950 fail at 60 Hz (6 of them still move after the settling: they slide away); 0 of 950 fail at 120 Hz." and "ok   AT-08-04: the rule passes all 63 runs with the limits unchanged, under either reading of h". `docs/spec/ACCEPTANCE.md` section 1 (table), AT-08-03, AT-08-04, AT-08-10, AT-10-08, section 10 items 13 and 17; `docs/spec/MATH.md` 8.6, 8.7, 10.1; `docs/DECISIONS.md` D-014, D-017, D-020, D-022. Commit "P01 fix: the tests that rest on 9.1". |
| A resting stack (D-022, point 2); **new open point O-5** | The user ordered a resting stack case. The check script got a model of KT-2's and AT-09-01's scene (`stack_run`: n cubes, four corner points per interface, the rows of `MATH.md` 8.4 in the order of 8.5, 60 Hz, 4 substeps, `CONTACT_HERTZ` 30, the cubes placed touching, 600 ticks of settling and then 1,000 ticks). With the new rule: 8 cubes move 0.0000 mm in the 1,000 ticks and are 5.9 mm deep; 10 cubes 0.108 mm and 7.19 mm (0.109 mm and 7.19 mm with the rule of fix run 4). So the rule holds a resting stack, and friction is at the limit in fewer than 1 solve in 1,000 there. **But 12 cubes creep 15.0 mm, and 13 and 15 cubes fall over (1.8 m and 2.5 m of movement, 44 and 50 mm of overlap), with either friction rule. AT-09-01's own scene has 15 cubes.** A statics estimate that is apart from the model (`stack_stable`: each interface a hinge whose springs have the stiffness of `MATH.md` 8.3) puts the tallest stable stack of 0.5 m cubes at 9, 12, 15 and 19 for contact frequencies of 20, 30, 45 and 60 Hz. With the contact frequency at 45 and 60 Hz the 15 cubes do not fall in the model and still move 5.81 and 20.43 mm, more than the 2 mm; the estimate does not explain that. **I changed nothing for it**: it is not one of the review's findings, a change of `CONTACT_HERTZ` or of the solver needs the user, and KT-2 was not touched. It is recorded as O-5 where a reader of the stack's numbers will meet it. The model is mine, of this run, and nobody has reviewed it; it never rebuilds the manifold and keeps the normal vertical when the cubes lean. | `python -I docs/spec/check_spec_math.py u`, part U7: "ok   NOT met in this model: AT-09-01's own scene, n = 15, falls over with the rule AND with the rule of fix run 4 (more than 1 m in the 1,000 ticks, more than 40 mm deep). OPEN, O-5: 2531 mm and 50.4 mm with the rule; 2504 mm and 46.2 mm with the rule of fix run 4". `docs/spec/ACCEPTANCE.md` section 10, items 15 and 20; `docs/spec/MATH.md` 8.3 and 8.7 (scene 1); `docs/DECISIONS.md` D-014 and D-022. Commit "P01 fix: O-5". |
| m1 | AT-08-03's stay range now reads `tan(theta) <= 0.9 mu_s`. It read `< 0.9 mu_s`, which to the letter left out the value `= 0.9 mu_s` at which the PROVISIONAL corner is defined, while section 1 has every test include the corner values of its ranges. **This way round is my choice** (the other way would have been to keep `<` and reword the corner as a limit that is never reached, which would make the PROVISIONAL cases an empty set). No case was taken out and no limit changed. What it means, stated in the test: a stay case with `tan = 0.9 mu_s` that is not at the corner of all three ranges is a judged case; in the model 1 of 100 such cases fails at 60 Hz (row C of the sweep). The slide range `> 1.1 mu_s` was not touched; nothing is defined at its end value. The check script's wording of the range follows. | `docs/spec/ACCEPTANCE.md`, AT-08-03, "Ranges". The docs script checks that the field is fix run 3's text but for `<=` and the note (group MINOR, written with m3). Commit "P01 fix: m1". |
| m2 | `MATH.md` 9.3, "What it costs a slide that starts from rest", now has the half it left out: from fix run 3 to fix run 4 a point that was over the limit and not yet kinetic ran on the third branch of 9.1 for that tick, so its impulse was not against its slip either (up to 22 degrees off for a cube's corner, up to 48.6 for the most uneven box). With 9.1 as it is now there is no such branch: in those ticks the point gets the exact impulse of size `mu_s j_n`, so the two-tick rule costs the larger coefficient for one tick and nothing in the direction. The 0 of 37 slide cases hold with the new rule too. | `docs/spec/MATH.md` 9.3. `python -I docs/spec/check_spec_math.py u`: "slide: 0 of 37 outside 2% (largest 0.0003%)"; the angles are the 0-steps column of U's table (22.02 and 48.59 degrees). Commit "P01 fix: m2". |
| m5 | The addition to D-002 that no item named is now on both lists: Diff-20 in `ACCEPTANCE.md` section 2 and item 20 in D-015. It is the sentence "Body settings not named here (linear and angular damping, speed limits) stay at the engine's defaults and are recorded." **The count is twenty now**, in D-015 ("Read the twenty differences before you lock the file"), in `docs/STATUS.md` and on the plain-language page. The sentence itself, and every scene, number and pass rule of KT-2 and KT-3, are unchanged: the item names the sentence and alters nothing. Section 2 now says that the list had a gap and can have another. | `git show b0e220a:docs/spec/ACCEPTANCE.md \| grep -c "Body settings not named here"` gives 0 and the same at `fe78bcd` gives 1 (run by me in this run). The docs script checks that both lists have twenty items in the same order and that KT-2 and KT-3 are character for character what fix run 3 left (written with m3). Commit "P01 fix: m5". |
| m4 | `check_spec_math.py`, the checks that could not fail. I read every check the review names and every other check of sections E, F, R, S and T that my own audit had listed, and decided each on its code. **The review's nine:** line 3338 (the lag, `0.0 <= lag` on a running maximum): the smallest lag is tracked now, so "not ahead of it" is tested (0.793 to 0.995 of `v0 h / 7`). Lines 3356 and 3374 (they repeat or follow from the check at 3348): lines of output now, not checks. Line 3252 ("slides while it does" was never tested; `ACCEPTANCE.md` said it of every box): **the claim was false and is corrected**. Measured along the incline, 0 to 31 of 43 boxes placed at a wrong depth move 1 mm or more with the rule of fix run 4 and 0 to 30 with the rule as it is; every box moves 1 mm or more in three dimensions because sinking alone is that much. A new check tests it, section U runs the scan with the rule as it is, and AT-08-03's Setup has the corrected sentence. Line 1363 (`>=` by construction): output. Line 3512 and its two neighbours (the radius is drawn from `v / 50` up; constants): output. Line 3592 (points are drawn again until the condition holds): the cap bound is now held against an upper estimate of the distance made another way (6.88 mm against 5.61 mm). Line 3596 (a formula against itself): the documents' two rounded numbers now go into the equation of motion (RK4) and are held against a critically damped 5 Hz spring; a 4 Hz spring and a damping ratio of 0.7 fail it. Line 1285 (a pin on three counts): the finding is a check of its own now, and the pin says that it is a pin. **From my own audit, more of the same kind.** Made real by running the model in place of arithmetic: the two "no bounce" checks and the `sqrt(e)` negative check of section F. Turned into lines of output (16 in all with the review's): E, "against the slip" for the old rule and the per-axis clamp (by construction of those rules); F, the margin condition (two constants) and N2's option (i); R, the three AT-08-01 lines; S, N5 (3), N7 (4) and N8 (2), all arithmetic on numbers written into the line. **Looked at and kept, because they can fail:** the residual checks of the bisection (old lines 3044, 3046), the algebra checks against a separately written solve (899, 1304, 1428, 3369), the reproductions that run an old rule or loop (3001, 3085, 3474), coverage guards (989), and the model results; several of them hold a conjunct that follows from another one (1240, 1347, 3194, 3202, 3275), which I left. **Known limit:** sections A to D and G to Q were not audited by the review or by me. | `python -I docs/spec/check_spec_math.py e f s`: "CHECKS OF SECTION(S) E F S PASSED", 52 ok. `... r`: "CHECKS OF SECTION(S) R PASSED", 42 ok (44 before: 3 became output, 1 is new). `... u`: "CHECKS OF SECTION(S) U PASSED", 33 ok (1 new). Lines: "the derivation's second step: ... from 0.793 to 0.995 of v0 h / 7"; "O-1, second part, corrected in fix run 5: ... 1 mm deep: 7 and 0 of 43; touching: 25 and 3 of 43; 1 mm above the surface: 31 and 8 of 43"; "the start depth with the rule: ... 0 to 30 of 43; up to 8 never stop; largest move in the settling 273 mm". `ACCEPTANCE.md` AT-08-03, Setup. Commit "P01 fix: m4". The docs script's lines that quote the changed output are updated with m3. |
| The cost of the rule, counted by the script (D-022, point 1); point 4 of D-022 written out; the page and STATUS.md | Three things that belong to no single finding of the review. **The cost:** you asked for the cost per sliding point, and I had counted it by hand from the lines of `MATH.md` 9.1. With finding m4 in mind I had the model script count it: section U runs the rule on numbers that count their operations (`Counted`, `friction_law_ops`). Inside the limit: 7 multiplications and 5 additions and subtractions, 12 operations and one comparison per pass. Over the limit, in addition: 96 multiplications, 52 additions and subtractions, 12 divisions and 6 square roots, 166 per pass, 1,328 per tick at 8 passes, and the same count for every input. The count by hand was right. `MATH.md` 9.1, D-018 and D-022 now say who counted; nothing is timed. **D-022, point 4:** how each of m1 to m5 and the correction of the G1.6 claim was carried out, what I chose, and where I do not agree with the review. D-022's approval line says what it does to D-018's. **Brought up to date:** `DECISIONS-FOR-ANDREW.md` (D-009 to D-022, 898 words; not ordered in this run, but left alone it would describe a rule that no longer stands), `STATUS.md`, and the first lines of `ACCEPTANCE.md`. The blocks of `MATH.md` 9.1 that had no mark of their own have one (found by the mark check of m3). | `python -I docs/spec/check_spec_math.py` (the whole script, saved as `docs/phases/phase-01/check_spec_math.out.txt`): 228 ok lines, "ALL CHECKS PASSED"; "ok   the cost of the rule, counted by running it on numbers that count their operations: ... inside: 7 multiplications and 5 additions and subtractions; over, in addition: 96 + 52 + 12 + 6 = 166 per pass, 1,328 per tick at 8 passes (96 divisions, 48 square roots). Counted, not timed". `docs/DECISIONS.md` D-018 and D-022; `docs/spec/MATH.md` 9.1. Commit "P01 fix: D-022 point 4 written out". |
| m3 | `check_spec_docs.py`, the checks that could not fail. **Reproduced first:** with every file as it is today read as empty text, 61 of the script's 560 ok lines still printed ok, in the review's seven groups (R22 6, NOTES 17, MARKS3 10, NOTES3 21, PLAIN 1, MARKS4 5, NOTES4 1). **Found by a data-flow pass over the script's own text:** 37 `check()` calls whose condition uses no file as it is today (the review counted 25): 36 read only git history, one only constants. **All 37 were taken out** (they are listed under "Known limits"), with three comparisons between two old texts that sat inside a loop of group N1. I did not make them real: what they checked was the state of old text, and old text cannot change. The groups NOTES (fix run 2's report), NOTES3, NOTES4, MARKS3 and MARKS4 are gone with them; they were about reports that each run rewrites and about marks of earlier runs. **In their place:** MARKS compares each marked file with the end of fix runs 2, 3 and 4 and, unlike before, sees a place where lines were only taken out; NOTES5 checks this file. **The script now checks itself (group SELF):** the data-flow pass must find nothing, and with every file read as empty text no check of the other groups may print ok. **Checks that D-022 made untrue** ("MATH 9.1 to 9.3 are what fix run 3 left", "option (b) is not written out", "nineteen differences" and the like, in N1, N10, O1, O4, O1P, D21, PROV and PLAIN) were replaced by checks of what stands now. **New groups for this run:** D22 (your words, the approvals), RULE5 (9.1's table against the model's, cell by cell; the cost against the model's count), SWEEP5 (the sweep's numbers in nine places against the saved output), T5 (script T's numbers where the documents give them for the new rule), MINOR5, KEEP5 (what was not changed: tolerances, ranges, the PROVISIONAL table, the constants, the locked files). **Where I do not agree with the review, with the evidence:** it names three checks as reading only constants (lines 322, 820 and 878 of the script it read). Line 820 does. Line 322 reads today's tests through a helper inside the function (`has()`), and line 878 reads today's `MATH.md` through `same()`; emptying the files makes both fail (they are not among the 61). Both were kept. | Before: the probe on the script of fix run 4 (`34a57de`) printed "ok lines: 61" for empty files and 560 with the files. Now: `python -I docs/phases/phase-01/check_spec_docs.py`: 552 ok lines, "ALL TEXT CHECKS PASSED"; group SELF: "ok   every check() of this script has a condition that uses a file as it is today (data-flow pass over the script's own text)" and "ok   with every current file read as empty text, no check of the other 50 groups prints ok (review 3 found 61 such lines): 0 lines". Commit "P01 fix: m3". |

### Found in this run, NOT fixed
- **O-1 is not closed.** With the new rule 11 of 950 modelled stay cases of AT-08-03
  still fail at 60 Hz: 8 of 240 at the corner (PROVISIONAL) and 3 of 710 off it
  (judged). All are boxes within 6% of the tallest the range allows, on slopes under 19
  degrees, with `tan / mu_s` above 0.86. With no point ever sorted kinetic no corner
  box slides away, so the direction at the limit is no longer a cause; what is left is
  the first ticks of a very tall box at 60 Hz and the sorting of `MATH.md` 9.3. As you
  ordered, nothing was done about it. Question 2.
- **O-5, new.** AT-09-01's stack of 15 cubes does not rest in a model of the solver as
  `MATH.md` writes it: 10 cubes rest, 12 creep 15 mm, 13 and 15 fall over, with the new
  friction rule and with the old one alike. With `CONTACT_HERTZ` at 45 and 60 in place
  of 30 the 15 cubes stand and still move 5.8 and 20.4 mm, more than the test's 2 mm.
  The model is mine and unreviewed. Nothing was changed. `ACCEPTANCE.md` section 10,
  item 20. Question 3.
- **O-4** is as open as it was (PROVISIONAL by D-021). Its model uses 9.1, so its
  numbers moved with the rule: 108 + 109 + 89 = 306 of 900 above the bound, by up to
  2.20 m/s (it was 107 + 109 + 90 and 2.15).

## Deviations from the spec or plan
1. **My reading of your STOP.** Point 3 says: if the sweep is not clean, "STOP and report
   the numbers; do not make anything PROVISIONAL yourself and do not narrow ranges." I
   read it as: stop at that decision, change nothing about PROVISIONAL or the ranges,
   and report. I did not read it as: leave point 4 undone. So the five minor findings
   were fixed after it. If you meant the whole run to stop, each of m1 to m5 is its own
   commit and can be taken back alone. Recorded in D-022 as mine.
2. **m1: I chose `<=`.** The other way, keeping `<` and rewording the corner, would
   have left the PROVISIONAL corner cases a set with nothing in it. It means that a stay
   case with `tan(theta) = 0.9 mu_s` that is not at the corner is judged; in the model 1
   of 100 such cases fails at 60 Hz.
3. **m3: I removed checks and did not make them real** (your order allows either). The
   reproductions of earlier findings on the texts they were found in are no longer run.
4. **m4 went beyond the review's nine.** I read every check of sections E, F, R, S and T
   of the model script and changed 15 more of the same kind. One of the review's nine
   was a claim that nothing tested ("the box slides while it sinks"). Tested, it is
   not true of every box (0 to 30 of 43 slide, by depth), so `ACCEPTANCE.md` AT-08-03,
   Setup, has a corrected sentence. No limit or range of the test changed.
5. **One check that no finding asked for.** The cost of the new rule was first counted
   by hand. The model script now counts it by running the rule on numbers that count
   their operations (section U). The count came out the same: 166 per pass.
6. **D-018's approval line.** You said "all else still not yet approved". D-018's rule
   at the limit is now your own order, so its line says "yes, 2026-12-04 (D-022, point
   1)" for that one thing and "not yet" for how it is written out and for points 2 and
   3. If you want the line to read "not yet" and nothing else, say so.
7. **`DECISIONS-FOR-ANDREW.md` was brought up to date**, which this run's order does not
   name. Left alone it would describe a friction rule that no longer stands. It now
   covers D-009 to D-022 in 898 words.
8. **`STATUS.md`'s reminder for Phase 8 names O-5**, marked as mine. O-5 is not a
   PROVISIONAL item.
9. **The saved listing `check_spec_docs.numbers5.txt`** (every number a test lost or
   gained since fix run 4) was added, as earlier runs added theirs.

## BLOCKED
None. The run stopped at point 3 of D-022 because the sweep is not clean; that is the
stop you ordered, with its numbers above, and not a block. The guard stopped no command
in this run. The one BLOCKED item of fix run 3 (O-4) is decided for now by D-021.

## Known limits
- **Everything is a model.** One box on four corner points, one sphere, one pushed body
  against a plane, one stack of cubes on four corner points per interface, in Python.
  No engine exists.
- **The new rule is exact only where `K_t` is not too uneven.** Five steps are exact to
  rounding for every box (a condition number of at most 7) and leave 7e-10 degrees at
  16; the sampled tetrahedra and capsules are under 16. Above that more is left: 1e-6
  degrees at 30, 0.004 at 100, 0.98 at 1,000, 4.3 at 10,000, 5.9 at 1,000,000. A
  compound body or an inertia given by hand has no bound. The size of the impulse is
  `L` in every case.
- **The two ends of the number range.** With `|j*|` so small that its square rounds to
  zero the rule returns `j*` and not an impulse inside `L`; with `|j*|` so large that
  its square overflows it has no finite result (`MATH.md` 9.1; the model pins both).
- **The cost is counted, not timed.** 166 operations per pass for a point at the limit,
  1,328 per tick. "About 1 microsecond per tick per point" is INFERENCE.
- **O-1, O-4 and O-5** as under "Found in this run, NOT fixed".
- **The sweep is 950 cases of one model.** It does not prove that no other stay case
  fails. Its rows are listed in D-022.
- **The stack model** never rebuilds a manifold and keeps the contact normal vertical
  when the cubes lean. Nobody has reviewed it.
- **m4, not audited:** sections A to D and G to Q of `check_spec_math.py`. Neither the
  review nor I read them for checks that cannot fail.
- **m4, lines of output that were checks** (16; they hold by construction or are
  arithmetic on numbers written into the line, so they are printed and no longer
  counted): section E, "against the slip" for the rule of fix runs 2 to 4, and the
  per-axis clamp's 1.414; section F, the margin condition, and N2's option (i);
  section R, three lines on AT-08-01's near side; section S, N5 (3 lines), N7 (4) and
  N8 (2).
- **m4, kept although a conjunct follows from another one:** five checks of sections F
  and R. The check as a whole can fail.
- **m3, the 37 checks taken out of `check_spec_docs.py`** (each read only git history,
  or only constants, and so could not fail on today's text):
  - R22 (4): "NOTES (first fix run, at fe78bcd) has a row for each gate item G1.1 to
    G1.7"; "NOTES shows the output of the final gate check of this run"; "NOTES is the
    fix run's report, and complete"; "NOTES has a filled row for each finding R1 to
    R22".
  - N3 to N11 (9), one each: "N3 reproduced on the text review 2 read: ..." and the
    same for N4, N5, N6, N7, N8, N9, N10 and N11.
  - NOTES, the group on fix run 2's report (7): "NOTES is fix run 2's report"; "NOTES has a filled row for N1" to N11
    (one call); "NOTES is complete: ..."; "NOTES shows the output of the final gate
    check of fix run 2"; "NOTES has a row for each gate item G1.1 to G1.7"; "NOTES
    lists what this run found and did not fix (O-1, O-2, O-3)"; "NOTES has the list of
    changed files and what is still unfixed".
  - O1, O2, O3 (4): "O-1 reproduced on fix run 2's text (136140d): ..."; "O-2
    reproduced on fix run 2's text (136140d): ..."; "the near-side numbers are the
    formula's: ..." (constants only); "O-3 reproduced on fix run 2's text (136140d):
    ...".
  - NOTES3 (9): "NOTES is fix run 3's report"; "NOTES has a filled row for O-1" to O-3
    (one call); "NOTES is complete: ..."; "NOTES has the template's section ..." (one
    call); "NOTES shows the output of the final gate check of fix run 3"; "NOTES has a
    row for each gate item G1.1 to G1.8"; "NOTES lists what this run found and did not
    fix (O-4), and says what is blocked"; "NOTES has the list of changed files, and
    what is still unfixed, each written as a known limit"; "NOTES claims nothing about
    Rust".
  - O4, O1P, NEAR (4): "O-4 as fix run 3 left it (8453f1b): ..."; "O-1 as fix run 3
    left it (8453f1b): ..."; "the near side as fix run 3 left it (8453f1b): ...";
    "AT-08-01: the speed and time limits are the ones fix run 3's text had".
  They are in the script's history: `git show 34a57de:docs/phases/phase-01/check_spec_docs.py`.
- **m3, also gone:** the other checks of the groups MARKS3, MARKS4 and NOTES4 (they
  were about fix run 3's and fix run 4's marks and report), and the checks that D-022
  made untrue. MARKS and NOTES5 and the new groups stand in their place.
- **m3, what the self-check cannot see.** The data-flow pass takes every name bound from
  a file to depend on that file, so it can miss a check that cannot fail. The empty-file
  probe finds a check that passes on empty text; it does not find one that passes on
  any text that is not empty.
- **The text checks were written by the author of the text they check.**
- **The plain-language page** has 898 words: more than one page at a normal print size.
- **As before:** a body that is turned and pushed by a kinematic plate is in no test;
  script T has no sweep; no test restores a snapshot between the two ticks in which a
  point turns kinetic; AT-08-06's ratio rule at one substep, AT-13-09's one kind of pull
  and AT-07-05's largest mesh.
- Nothing is stubbed: there is no engine code.

## Benchmarks
NOT RUN. No engine exists.

## Scenes to open
None. Phase 1 is documents only.

## What I am least sure about
1. **Whether my reading of STOP is yours** (deviation 1).
2. **The stack model behind O-5.** It is the first model of a stack in this project,
   one author's, simplified, and unreviewed. A statics estimate made apart from it
   agrees on where 30 Hz stacks fall, and does not explain the creep at 45 and 60 Hz.
3. **What is left of O-1.** That the direction at the limit is no longer a cause rests
   on one experiment (no point ever sorted kinetic: no corner box slides away, 6 of 240
   still move 1.0 to 1.6 mm in the settling). I did not try to fix what is left.
4. **Bodies that are not boxes.** `kappa <= 7` is derived for a box. For tetrahedra and
   capsules it is sampled, not derived. No test with another shape was checked for how
   uneven its `K_t` is.
5. **The cost in time.** The count is a machine's; the microseconds are a guess.
6. **Whether I judged "cannot fail" rightly** in the model script, check by check, and
   whether sections A to D and G to Q hold more of them.
7. **Whether the corrected Setup sentence of AT-08-03 says too much.** Its numbers
   depend on how the normal row is read (0 to 30 of 43 slide with one reading, 0 to 7
   with the other); the sentence gives the wider span.
8. **Whether the plain-language page is fair to each decision.**

## Questions for the user
1. **STOP:** did you mean "stop at the PROVISIONAL decision" (what I did) or "stop the
   run"? If the second, say which of m1 to m5 to take back.
2. **O-1, the cases that still fail at 60 Hz in the model** (8 of 240 at the corner, 3
   of 710 off it). The choices as I see them: (a) leave everything, and expect the Phase
   8 gate to report failures of AT-08-03 for a few very tall boxes at 60 Hz unless an
   engine does better than the model; (b) mark more cases PROVISIONAL, which needs your
   description of them; (c) a fix run on what is left of the cause (the first ticks of
   a very tall box, the sorting of `MATH.md` 9.3). I recommend (a) until a reviewer has
   read this run.
3. **O-5, the stack of 15.** Do you want the stack model reviewed first (I recommend
   it), or a fix run on the contact softness? A change of `CONTACT_HERTZ` or of the
   value lists of D-014 is yours to order.
4. **D-018 as written out:** five steps (four would do for boxes), 166 operations per
   pass for a point at the limit. Yes or no?
5. **m1:** is `tan(theta) <= 0.9 mu_s` the reading you want?
6. **m3:** is it right that the 37 checks are gone and not rewritten?
7. **D-018's approval line** (deviation 6): as it is, or plain "not yet"?
8. **Do you want a fresh-context review of fix runs 2 to 5** before you lock
   `ACCEPTANCE.md`? I recommend it. The same author wrote the text and all five sets of
   fixes.
9. **Still open from fix run 4** (its NOTES, questions 2, 4, 5, 7, 8, 9 and 11): what
   PROVISIONAL means ("a result inside the limit is no pass either"); whether a marked
   heading is enough for the blocks under it; the length of the plain-language page
   (now 898 words); a roadmap line for "Phase 8 settles the PROVISIONAL items"; a test
   for a turned body pushed by a kinematic plate; N7, N3 and N9; what I should do when
   the guard stops a command that only carries text. Its questions 1 and 3 (which cases
   "the corner cases" are; scene 5) were overtaken by review 3 and D-022, and its
   question 6 by this run's changes to `MATH.md`.

## Plain-language explanation
A sliding box is held back by friction. Friction has a largest size (the grip), and when
a contact point slides, the engine must push with exactly that size against the motion.
The catch: the push itself changes the motion. So "against the motion" has to mean
against the motion that is left after the push, and that is an equation, not a formula.
The old rule took a shortcut and aimed along a direction it already had. For the corner
of a cube that is up to 22 degrees off. Boxes on slopes close to the steepest one they
should hold crept away, and review 3 found them.

The new rule solves the equation. It boils down to one unknown number, and the rule
finds it by repeating the same small piece of arithmetic five times. Always five, never
"until it is good enough", so that two computers do exactly the same sums and get the
same result. For a box, five rounds give the exact answer down to rounding.

It fixed nearly everything it was meant to fix: the review's failing cases hold, and at
120 steps a second none of 950 test boxes fails. At 60 steps a second 11 of the 950
still fail, all of them very tall boxes on gentle slopes. Their cause is no longer the
direction of friction. You had said: if it is not clean, stop. So the corner cases stay
"measured, not judged", and nothing else was changed.

The stack test you asked for found something else. A stack of 15 boxes on soft contacts
tips over in the model, with the old rule and the new one alike.

Three questions to check the picture:
1. Why does the rule always take five rounds, even where two would be enough?
2. The sweep has 0 failures at 120 steps a second and 11 at 60. Why did that leave the
   corner cases PROVISIONAL, and which of the 11 would count as failed tests?
3. The stack of 15 falls with the old friction rule as well. What does that tell you
   about whether the new rule is the cause?

## Evidence
All commands were run in `D:\dev\physics-engine` on 2026-12-04 with Python 3.15.2.

**The model script, whole** (`python -I docs/spec/check_spec_math.py`, saved as
`docs/phases/phase-01/check_spec_math.out.txt`): 228 ok lines, 0 FAIL. Its last lines:

```
    ok   the worst error the 5 steps leave in the stack runs is rounding, the falling stacks included: 7.2e-14 degrees; kappa at most 5.50

ALL CHECKS PASSED
```

Lines of it that this report quotes:

```
ok   M1 reproduced: scene 5's case [44] is a stay case inside every range of AT-08-03, not at the corner, and it slides away at 60 and at 120 Hz: the review's numbers: 15.479 mm and 4864.203 mm at 60 Hz, 27.847 mm and 5045.323 mm at 120 Hz
ok   M1 reproduced: 6 of 40 stay cases with tan / mu_s in [0.85, 0.9) fail at 60 Hz and 6 of 40 at 120 Hz; none fails in the two bands below: the failing cases have mu_k from 0.75 to 0.98 of mu_s: none is near the corner value 0.5
ok   M2 reproduced: branch 3 is NOT where the exact law ends. For a box point it is off by up to 11 degrees at |j*| under 2 L and by up to 38 further over: the review's numbers: 30 points up to 10.98 degrees, 167 up to 31.69, 1801 up to 37.69. MATH 9.1 said 'branch 3 is where branch 2 ends'; that holds only at |j*| = L or where K_t is a multiple of the identity
ok   5 steps: the direction is exact to rounding for every K_t a box can have, within 1e-9 degrees up to kappa 16 and within 1e-5 up to 30: kappa 7: 1.0e-13; 10: 2.5e-13; 16: 6.8e-10; 30: 9.7e-07 degrees
ok   the cost of the rule, counted by running it on numbers that count their operations: inside the limit 12 per pass and one comparison; over the limit 166 more per pass (96 multiplications, 52 additions and subtractions, 12 divisions, 6 square roots), which is 1,328 per tick at 8 passes; the count does not depend on the data (no branch but the one comparison): inside: 7 multiplications and 5 additions and subtractions; over, in addition: 96 + 52 + 12 + 6 = 166 per pass, 1,328 per tick at 8 passes (96 divisions, 48 square roots). Counted, not timed
ok   a box's K_t has a condition number of at most 7 (MATH 9.1 derives the bound; the sample comes close to it and stays under): 6.9941
ok   AT-08-04: the rule passes all 63 runs with the limits unchanged, under either reading of h: largest error / tolerance 0.44; largest drift / limit 0.095 (the rule of fix run 4: 0.44 and 0.29)
ok   scene 5: both halves of the hurdle are cleared in this model, and case [44] of M1 stays at 60 and at 120 Hz
ok   M1's own cases: 0 of 40 fail at 60 Hz and 0 of 40 at 120 Hz with the rule
ok   the start depth with the rule: placed LINEAR_SLOP deep every stay case stays. At the three other depths every case moves 1 mm or more by sinking alone, some slide along the incline as well, never all of them, and some never stop: 1 mm or more along the incline in 0 to 30 of 43; up to 8 never stop; largest move in the settling 273 mm
ok   dense sweep, 120 Hz: no case fails, at the corner or off it: 0 of 950
ok   dense sweep, 60 Hz: NOT 0 FAILURES. 3 of 710 fail off the corner (1 of 100 on the face tan = 0.9 mu_s, 2 of 40 on the face base / height at its limit, 0 of 570 in the other rows) and 8 of 240 at the corner; 6 of the 11 slide away for good: off the corner 3 of 710, at the corner 8 of 240, sliding away 6
ok   what the 11 failing cases share: 60 Hz; a box within 6% of the tallest the test allows; a slope under 19 degrees; tan / mu_s above 0.86: base / height at most 1.060 of its limit; slope at most 18.1 degrees; tan / mu_s at least 0.8659; mu_k / mu_s from 0.500 to 0.923
ok   a resting stack inside AT-09-01's limits, n = 8 and n = 10: it rests with the rule; friction is at the limit in fewer than 1 solve in 1,000, and the rule of fix run 4 gives the same stack to 0.01 mm: n = 10: moves 0.1082 mm in the 1,000 ticks (0.1094 with the rule of fix run 4), 7.191 mm deep
ok   NOT met in this model: AT-09-01's own scene, n = 15, falls over with the rule AND with the rule of fix run 4 (more than 1 m in the 1,000 ticks, more than 40 mm deep). OPEN, O-5: 2531 mm and 50.4 mm with the rule; 2504 mm and 46.2 mm with the rule of fix run 4
ok   the derivation's second step: at that tick every sphere is behind the analytic path, by at most v0 h / 7 (h the substep), and none is ahead of it: from 0.793 to 0.995 of v0 h / 7
ok   O-1, second part, corrected in fix run 5: NOT every such box slides. Along the incline some of them move 1 mm or more, never all of them; placed LINEAR_SLOP deep none does: 1 mm or more along the incline: 1 mm deep: 7 and 0 of 43; touching: 25 and 3 of 43; 1 mm above the surface: 31 and 8 of 43
TOTAL: 11 of 950 fail at 60 Hz (6 of them still move after the settling: they slide away); 0 of 950 fail at 120 Hz.
```

**The text checks** (`python -I docs/phases/phase-01/check_spec_docs.py`, saved as
`docs/phases/phase-01/check_spec_docs.out.txt`): 552 ok lines, 0 FAIL. Its last lines:

```
ok   every check() of this script has a condition that uses a file as it is today (data-flow pass over the script's own text)
ok   with every current file read as empty text, no check of the other 50 groups prints ok (review 3 found 61 such lines): 0 lines

ALL TEXT CHECKS PASSED
```

**m3, the reproduction** (the script of fix run 4, `git show 34a57de:docs/phases/phase-01/check_spec_docs.py`,
run by a probe that makes `read()` return empty text for every file as it is today):

```
ok lines: 61  FAIL lines: 41
R22: 6 ok, 0 FAIL
NOTES: 17 ok, 0 FAIL
MARKS3: 10 ok, 0 FAIL
NOTES3: 21 ok, 0 FAIL
PLAIN: 1 ok, 10 FAIL
MARKS4: 5 ok, 0 FAIL
NOTES4: 1 ok, 25 FAIL
```

(Every other group printed no ok line; most stop at the first text they cannot find.
The saved output of fix run 4 has 560 ok lines: `git show
34a57de:docs/phases/phase-01/check_spec_docs.out.txt`.)

**Every number a test lost or gained since fix run 4** (`python -I
docs/phases/phase-01/check_spec_docs.py NUMBERS5`, saved as
`docs/phases/phase-01/check_spec_docs.numbers5.txt`). The one number that is gone,
AT-08-03's 16, was a model count in the note on its open point ("where 16 did before"),
not a limit or a range:

```
    AT-08-03: GONE since 34a57de: 16
    AT-08-03: new since 34a57de: 0.85 1.0 1.2 100 11 19 220 273 30 31 350 40 6 710 950
    AT-08-04: new since 34a57de: 0.095 0.29 0.44 4
    AT-08-10: new since 34a57de: 5 9.1
    AT-10-08: new since 34a57de: 108 2.20 225 32.3 400 5 89
    tests that lost a number since 34a57de: 1 of 93; tests with a new number: 4
```

**Locked files and README.md:**

```
$ git diff --quiet b0e220a -- tools/gate tools/guard .claude CLAUDE.md .gitattributes acceptance docs/BRIEF.md docs/ROADMAP.md; echo $?
0
$ git diff --quiet b0e220a -- README.md; echo $?
0
$ git status --short -- <the same paths> README.md
(no output)
```

**Commits of this run** (`git log --oneline 34a57de..HEAD`; the last commit, which holds
this file, is not in the list; the oldest line is review 3's own commit, not this run's):

```
29a52db P01 fix: m3: text checks: every check that read no file as it is today is taken out; the script now checks itself; groups for fix run 5
3d03207 P01 fix: D-022 point 4 written out; the cost of the rule counted by the check script; the plain-language page and STATUS.md brought up to date
418d7a6 P01 fix: m4: check script: checks that could not fail are real checks now or are lines of output; "slides while it sinks" corrected
a45beed P01 fix: m5: the addition to D-002 that no item named is Diff-20 and item 20 of D-015; the count is twenty
385ba22 P01 fix: m2: MATH 9.3's cost note includes the ticks a point spent on the old third branch
dec0605 P01 fix: m1: AT-08-03's stay range reads tan(theta) <= 0.9 mu_s, so the corner value at which the PROVISIONAL cases are defined is inside it
80ba0aa P01 fix: O-5, a new open point: the 15-box stack of AT-09-01 does not rest in a model (found by the resting stack case of D-022, point 2)
4e17315 P01 fix: the tests that rest on 9.1 (AT-08-03, AT-08-04, AT-08-10, scene 5); the dense sweep is not clean, so the PROVISIONAL mark and row stay (D-022, points 2 and 3)
d31a3a8 P01 fix: MATH 9.1: at the limit the exact one-point Coulomb law by five Newton steps (D-022, M1 and M2); D-018 rewritten
a3fc034 P01 fix: check script: the rule at the limit is the exact one-point law by five Newton steps (D-022); section U
22e247d P01 fix: M1 and M2 reproduced in check script R on the rule as fix run 4 left it, before any change
735fdd5 P01 fix: D-022: the user's decisions of 2026-12-04 on review 3's findings M1, M2 and m1 to m5 recorded
2a58e02 P01 review: fresh-context review 3 of fix runs 2 to 4 (FAIL)
```

## Files changed in fix run 5
Against the end of fix run 4 (`34a57de`). Review 3's own file,
`P01-fresh-context-REVIEW-3.md`, was added by its own commit and not changed.
- `docs/DECISIONS.md`: D-022 is new. D-018 is rewritten (point 1, the evidence, the
  options, the approval line). D-015 has item 20. D-014, D-017 and D-020 each have a
  note.
- `docs/spec/MATH.md`: 9.1 rewritten; 9.2 and 9.3 reworded where they described the old
  branches, and 9.3's cost note completed (m2); 8.3, 8.6 and 8.7 have O-5 and scene 5;
  10.1 and 10.4 have script T's new numbers; one new constant, `FRICTION_NEWTON_STEPS`.
- `docs/spec/ACCEPTANCE.md`: the first lines; section 1 (a note in each row of the
  PROVISIONAL table); section 2 (Diff-20); AT-08-03 (Setup, Ranges, the open point, the
  PROVISIONAL line), AT-08-04 (Catches), AT-08-10 (Expected), AT-10-08 (one paragraph
  of model numbers); section 10 (items 13, 15 and 17; item 20 is new).
- `docs/spec/check_spec_math.py`: the rule `spec` is the new law and the old one is kept
  as `run4`; section R reproduces M1 and M2; section U is new; the checks of m4.
- `docs/phases/phase-01/check_spec_docs.py`: m3, and the groups of this run.
- `docs/phases/phase-01/check_spec_math.out.txt`, `docs/phases/phase-01/check_spec_docs.out.txt`:
  the saved outputs of the two scripts.
- `docs/phases/phase-01/check_spec_docs.numbers5.txt`: new; every number a test lost or
  gained since fix run 4.
- `docs/phases/phase-01/DECISIONS-FOR-ANDREW.md`: D-009 to D-022.
- `docs/phases/phase-01/NOTES.md`: this file.
- `docs/STATUS.md`.

Not changed: every locked file, `docs/BRIEF.md`, `docs/ROADMAP.md`, `README.md`,
`CLAUDE.md`, `tools/`, `ARCHITECTURE.md`, `DETERMINISM.md`, `NETCODE.md`, `FFI.md`,
`BENCHMARKS.md`.

## Still unfixed
Each as a known limit.
- **O-1.** With the rule of D-022, 11 of 950 modelled stay cases of AT-08-03 fail at 60
  Hz: 8 of 240 at the corner, which are PROVISIONAL by D-021, and 3 of 710 off it, which
  are judged. 0 of 950 fail at 120 Hz. Nothing was done about it, as ordered.
- **O-5.** AT-09-01's stack of 15 cubes does not rest in the model. Judged, not
  PROVISIONAL, not decided.
- **O-4.** AT-10-08's upper speed bound for a box, a capsule and a hull: PROVISIONAL by
  D-021; 306 of 900 above it in the model.
- **O-2 and O-3** as fix runs 3 and 4 left them.
- **The rule's own limits:** the error above a condition number of 30, and the two ends
  of the number range.
- **The check scripts:** sections A to D and G to Q of the model script were not audited
  for checks that cannot fail; 37 text checks were removed and not replaced one for one.
- **Nobody has reviewed** fix run 5, and nobody has reviewed the fixes of fix runs 2 to
  4 that review 3 did not fault.
- `docs/spec/ACCEPTANCE.md` is not locked. D-009 to D-018 are not approved. G2.7 has not
  run and must not run before the lock.

FINAL GATE CHECK OF FIX RUN 5 (`python -I tools/gate/gate.py check --phase 1 --type fix`):

```

VERDICT: NEEDS YOUR APPROVAL
  [approval] New protected files need your review: docs/spec/ACCEPTANCE.md
Lock code: 31e24c88135d
```
