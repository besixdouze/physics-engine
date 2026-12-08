# P01 run 01: DOCS report

Sections 1 to 7 are written by gate.py. Section 8 is Claude Code's own account: claims, not evidence. Section 9 is yours.

## 1. Verdict

**GREEN**

GREEN means the automatic checks passed. It does not mean the phase passed.

Failures:
- none

Needs approval:
- none

Warnings:
- none

## 2. Identity

- Time: 2026-12-08T10:36:41-04:00
- System: Windows-11-10.0.26300-SP0
- Tools: rustc: not available; cargo: not available; Python 3.15.2
- Commit: fd8a4fb9f8040291c156e3dcde9dfe0062e5f3f6 (branch main)
- Compared against: phase-00-approved
- **Lock code: 2981a3e5d9a2** (must equal the code you wrote down)
- Code saved by the outside copy: 2981a3e5d9a2 (matches)
- Gate script matches the locked version: yes
- Gate script run from inside the project: no

## 3. Gate criteria (copied from the roadmap)

```markdown
## Every gate
- [E1] The report from my outside copy of the gate has no RED. Warnings are explained.
- [E2] All earlier tests still pass in debug and release.
- [E3] Every criterion of the phase maps to a named test, command or document section in NOTES.md.
- [E4] From phase 3: the save, restore and replay test covers every new piece of state.
- [E5] From phase 3: state hashes match on every CI platform. Missing platforms are listed.
- [E6] From phase 3: no heap allocation in `World::step()`.
- [E7] Hot-path changes have benchmarks with machine, command and raw output.
- [E8] Known limits are written down. README.md matches what exists, and each capability it lists names a passing test or benchmark.
- [E9] A gate review in a new session by another model says PASS (code phases, 2 onward).
- [E10] From phase 4: I opened the listed scenes.
- [E11] I approve: tag and lock, following PROMPTS.md.

## Phase 1 — Architecture, math and acceptance specs (documents only)
Goal: everything is specified before any code exists.
- [G1.1] ARCHITECTURE.md and MATH.md with derivations, data layout, step order, API and rejected options.
- [G1.2] A solver comparison plan with decision criteria fixed in advance.
- [G1.3] DETERMINISM.md lists every source of divergence and how each is handled or tested.
- [G1.4] NETCODE.md: snapshot contents, both networking models, and what the engine will not do.
- [G1.5] FFI.md: ABI rules, panic and error handling, lifetimes, coordinate conversion.
- [G1.6] ACCEPTANCE.md: every test in the required format with parameter ranges and a negative check.
- [G1.7] Every item in PROBLEMS.md maps to a feature and a test, or is explicitly out of scope.
- [G1.8] Benchmark plan with no invented numbers. A fresh-context review of all documents.
```

## 4. Automatic checks

| Command | Exit | Seconds | Passed | Failed | Ignored | Filtered |
|---|---|---|---|---|---|---|
| (no commands apply to this phase) | | | | | | |

- Locked acceptance tests: 0
- New acceptance tests not yet locked: none
- Locked files modified: none
- Locked files deleted: none
- New protected files: none
- Forbidden crates: none
- Core crate rule problems: none

Code markers (a text scan: it can miss things and can flag harmless lines):

```
none
```

## 5. What changed

Uncommitted:
```
(clean)
```

Diff summary against the comparison point:
```
 docs/BRIEF.md                                      |   68 +-
 docs/CHAT_HANDOFF.md                               |    2 +-
 docs/DECISIONS.md                                  | 1622 +++++-
 docs/STATUS.md                                     |  492 +-
 docs/benchmarks/BENCHMARKS.md                      |   91 +
 docs/phases/phase-00/NOTES.md                      |   11 +
 docs/phases/phase-00/P00-locked-files.patch        |  105 +-
 docs/phases/phase-01/DECISIONS-FOR-ANDREW.md       |   87 +
 docs/phases/phase-01/NOTES.md                      |  473 ++
 docs/phases/phase-01/P01-brief.patch               |  233 +
 docs/phases/phase-01/P01-fresh-context-REVIEW-2.md |  832 +++
 docs/phases/phase-01/P01-fresh-context-REVIEW-3.md |  629 +++
 docs/phases/phase-01/P01-fresh-context-REVIEW-4.md | 2229 ++++++++
 docs/phases/phase-01/P01-fresh-context-REVIEW-5.md | 1495 ++++++
 docs/phases/phase-01/P01-fresh-context-REVIEW.md   |  168 +
 docs/phases/phase-01/check_spec_docs.numbers.txt   |   74 +
 docs/phases/phase-01/check_spec_docs.numbers2.txt  |   17 +
 docs/phases/phase-01/check_spec_docs.numbers3.txt  |    8 +
 docs/phases/phase-01/check_spec_docs.numbers4.txt  |    9 +
 docs/phases/phase-01/check_spec_docs.numbers5.txt  |   10 +
 docs/phases/phase-01/check_spec_docs.numbers6.txt  |    9 +
 docs/phases/phase-01/check_spec_docs.numbers7.txt  |    6 +
 docs/phases/phase-01/check_spec_docs.out.txt       |  880 ++++
 docs/phases/phase-01/check_spec_docs.py            | 3009 +++++++++++
 docs/phases/phase-01/check_spec_math.out.txt       |  946 ++++
 docs/phases/phase-01/check_spec_math.quick.out.txt |  777 +++
 .../phase-01/check_spec_math_mutations.out.txt     |  110 +
 docs/phases/phase-01/check_spec_math_mutations.py  |  252 +
 docs/research/BRIEF_CHANGES.md                     |  128 +-
 docs/research/RESEARCH.md                          |    3 +
 docs/spec/ACCEPTANCE.md                            | 3027 +++++++++++
 docs/spec/ARCHITECTURE.md                          |  386 ++
 docs/spec/DETERMINISM.md                           |  156 +
 docs/spec/FFI.md                                   |  279 +
 docs/spec/MATH.md                                  | 1667 ++++++
 docs/spec/NETCODE.md                               |  250 +
 docs/spec/check_spec_math.py                       | 5566 ++++++++++++++++++++
 tools/gate/protected.lock.json                     |    5 +-
 38 files changed, 25878 insertions(+), 233 deletions(-)
```

## 6. Full text of new or changed acceptance tests and specs

None.

## 7. Command output (excerpts; full logs are in this phase's logs folder)

## 8. Agent notes (CLAIMS, not checked by the script)

````markdown
# Phase 01 notes (written by Claude Code; rewritten every run)

- Run type: **docs** (the approval run; small), on your order dated 2026-12-05. It
  records your approvals, writes D-024, adds wording for the minor findings n1 to n4 of
  the fifth fresh-context review (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`:
  PASS with known limits) and brings `docs/STATUS.md` up to date. The report of fix run
  6 is in git: `git show 9d989b1:docs/phases/phase-01/NOTES.md`.
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`). The session
  reports a reasoning effort of 80; I do not know its name for that level. No sub-agent
  was used.
- Date: **the run took place on 2026-12-07 by this PC's clock.** Your order says
  "today's date (2026-12-05)", so every approval is recorded with 2026-12-05, as
  ordered. The date 2026-12-07 stands only in this file and in `docs/STATUS.md`.
  Question 1.
- No engine code was written. Rust is not installed on this PC. **Clippy did not run.
  Nothing was compiled. No Rust test ran.** Everything "run" below is a Python script
  (Python 3.15.2, `python -I`) or a git command.
- What this run wrote in the spec is marked "unreviewed (approval run)". Each approval
  line it wrote in `docs/DECISIONS.md` says "recorded in the approval run".

## Result in three lines
1. **Your approvals are recorded, each with the date 2026-12-05:** D-009 to D-018 (with
   your three additions; D-018 in full) and every choice the runs made inside D-019 to
   D-023. **BC-36 is accepted** in `BRIEF_CHANGES.md` and in the patch's header; the
   patch's diff is byte for byte unchanged. **D-024 is written** in your words.
2. **Wording for review 5's n1 to n4 is in `ACCEPTANCE.md`, and no number or rule
   changed:** the file only gained lines, and the seven fields of all 93 tests are word
   for word what fix run 6 left. STATUS.md says that Phase 1 is ready for you to lock
   and lists every PROVISIONAL item and known limit with the phase that settles it.
3. **All three scripts pass** (model script without `--full`: 206 checks; mutations: 48
   of 48; text checks: 750 ok lines). `ACCEPTANCE.md` is **not locked**, so
   `gate.py check` says NEEDS YOUR APPROVAL, as before. Lock code: 31e24c88135d.

## Gate criteria and evidence
"MET" means: the document exists and has the listed content, and where a review or your
order asked for a change there is one and a passing check. Nothing in this phase is
shown by a running engine. Review 5's own rating is given for each gate item.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G1.1 ARCHITECTURE.md and MATH.md with derivations, data layout, step order, API and rejected options | Neither file was edited in this run (`check_spec_docs.py WORDING7`) | MET as documents, as before. Review 5: CANNOT TELL (it was not ordered to read ARCHITECTURE.md or the rest of MATH.md); fix run 6's changes to MATH.md are "right where I checked them" |
| G1.2 A solver comparison plan with decision criteria fixed in advance | `docs/spec/MATH.md` 8.7 (not edited) | MET as a plan (review 5: MET for the text it checked). The model still says that Soft Step fails scene 1's hurdle (O-5) |
| G1.3 DETERMINISM.md lists every source of divergence and how each is handled or tested | `docs/spec/DETERMINISM.md` (not edited) | MET as a list, as before. Review 5: CANNOT TELL (not read) |
| G1.4 NETCODE.md: snapshot contents, both networking models, what the engine will not do | `docs/spec/NETCODE.md` (not edited) | MET as a document, as before. Review 5: CANNOT TELL (not read). D-024's gap names this file |
| G1.5 FFI.md: ABI rules, panic and error handling, lifetimes, coordinate conversion | `docs/spec/FFI.md` (not edited) | MET, as before. Review 5: CANNOT TELL (not read) |
| G1.6 ACCEPTANCE.md: every test in the required format with parameter ranges and a negative check | `docs/spec/ACCEPTANCE.md` 3 (93 tests, none added or removed; this run changed no field of any test: `WORDING7`); `check_spec_docs.py R8` still passes | MET in form (review 5: MET in form). In substance the models say an engine built to the spec fails four things, and all four are written down: AT-08-03 at 60 Hz and AT-10-08's upper speed bound (PROVISIONAL), AT-09-01 and KT-2 with 20 cubes with AT-14-04 (known limits) |
| G1.7 Every item in PROBLEMS.md maps to a feature and a test, or is out of scope | `docs/spec/ACCEPTANCE.md` 8 (not edited) | MET, as before. Review 5: CANNOT TELL (not read) |
| G1.8 Benchmark plan with no invented numbers. A fresh-context review of all documents | `docs/DECISIONS.md` D-024; `check_spec_docs.py D24, GATE6`; `docs/benchmarks/BENCHMARKS.md` (not edited) | **MET by your decision (D-024)**, and not by a review of all documents: review 5 rates the item NOT MET because "no review has read every document". The plan's half holds (every result cell says NOT RUN). The gap you stated: the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no second read; Phases 2 and 3 test them in code. What the review files say of those edits is in D-024 and in question 2 |
| Item 1: approvals recorded with 2026-12-05 for D-009 to D-018 (three additions; D-018 in full) and every choice inside D-019 to D-023; BC-36 accepted in BRIEF_CHANGES.md and the patch's header; the patch's content unchanged | Rows "Item 1" below; `check_spec_docs.py APPROVAL7, BC36` | MET |
| Item 2: D-024 recorded | `docs/DECISIONS.md` D-024; `check_spec_docs.py D24` | MET |
| Item 3: review 5's n1 to n4, wording only, no number or rule changes | Rows n1 to n4 below; `check_spec_docs.py WORDING7, KEEP6`; `check_spec_docs.numbers7.txt` | MET. Nobody has reviewed the wording |
| Item 4: STATUS.md: ready for lock; every PROVISIONAL item and known limit with its phase; the Phase 2 reminders | `docs/STATUS.md`; `check_spec_docs.py STATUS7` | MET. Which limits count as "every" is my list (question 6) |
| Item 5: both check scripts (the model script without `--full`) and the text checks, all pass | "Evidence" | MET: exit code 0 three times |
| Do not lock; no `gate.py` report, lock or unlock; no edit of a locked file or of BRIEF.md | Under "Evidence": the locked files are what fix run 6 left | MET. None of the three commands was run. The guard stopped nothing |
| E1 Outside gate report has no RED | You run the report | NOT RUN (yours). My `check`: at the end of this file |
| E3 Each criterion maps to a document section | This table | MET (review 5: MET) |
| E8 Known limits are written down. README.md matches what exists | "Known limits" and "Still unfixed" below; the table in `docs/STATUS.md`; `check_spec_docs.py GATE6, STATUS7` | MET (review 5: "MET, with n1 and n2 as text gaps"; both gaps are closed in KT-2's text by this run, unreviewed). README.md was not edited: review 5 finds that it "claims nothing that does not exist" |
| E11 I approve: tag and lock | Yours | **NOT MET.** Your yes to the decisions is recorded. Only you can do the rest: lock `ACCEPTANCE.md`, apply the brief patch and lock again, make the outside gate report, and the three approval steps of PROMPTS.md |

E2, E4 to E7, E9 and E10 do not apply to a documents phase.

## Review findings handled (fix runs only)
This was not a fix run. Your order named four findings of review 5 to be closed by
wording and decided the fifth. None needed a model change; n2's two speeds were
reproduced with the project's own model before they were written down.

| Finding | What I did | Evidence |
|---|---|---|
| Item 1 (the approvals) | In `docs/DECISIONS.md` the approval line of D-009 to D-018 reads "Approved by user: yes, 2026-12-05 (recorded in the approval run)". Your additions are on the lines of D-011 ("with caution: AT-03-06 in Phase 3 checks it"), D-016 ("cbindgen licence decided in Phase 5") and D-017 ("cost measured in Phase 10"). D-015's line says that it covers all twenty-one differences and becomes final when you lock `ACCEPTANCE.md`. D-018's says "in full" and keeps the date of the rule at the limit (2026-12-04, D-022). In D-019 to D-023 the approval line of its day is kept word for word, and after it stands your yes of 2026-12-05 for every choice the run made inside the entry; it names the derived impact-speed bound (D-019), tick 60 and the three readings of the O-1 group (D-023). **Nothing else in the file changed:** with the approval paragraphs taken back and D-024 taken out, the file is fix run 6's, character for character. The headings of D-009 to D-018 still say "(proposed)": they are the record of their day (question 5). | `check_spec_docs.py APPROVAL7`: 17 ok lines. |
| Item 1 (BC-36) | `docs/research/BRIEF_CHANGES.md`: the status list, BC-36's heading and a first line under it say "accepted on 2026-12-05", not applied. `docs/phases/phase-01/P01-brief.patch`: the title, a paragraph of its own, the list of blocks and the part "BC-36" say so. **The diff was not touched:** from its first "diff" line on the file has the same sha256 as at HEAD, and `git apply --check` still passes. D-005's approval line gained one sentence. `docs/BRIEF.md` was not touched. BC-37 was not named in your order and stays proposed (question 3). | `check_spec_docs.py BC36`: 7 ok lines. "Evidence": the two hashes. |
| Item 2 (D-024) | D-024 has your two points in your words, the options, and a note of mine on what the review files and git say. **That note does not match your gap word for word, and says so:** review 2 rates NETCODE.md "Read in full. No finding" after the first fix run, and review 3 rates it "MET (changed text only)" for fix run 3's additions; ARCHITECTURE.md was read in its changed parts only. So part of those edits did get a second read. Your gap is the wider reading and is the one recorded (question 2). The rule for the guard is in D-024 and in STATUS.md: if the guard blocks a sub-agent, the run stops and reports. | `check_spec_docs.py D24`: 9 ok lines, one of them against `git log` of the two files. |
| n1 | KT-2, bullet "Settle", under "What the check still catches, and what it no longer does": a marked note says that the check misses any movement that ends before tick 60, in any direction, a slide or a lean as well as a deep sink, and that this comes with a reference taken at a fixed tick. The sentence fix run 6 wrote is still there. The rule is unchanged. | `check_spec_docs.py WORDING7` ("n1: ..."). |
| n2 | **Reproduced first** with the project's own model of the sink alone (check script V's functions, called from a scratch file; the script was not changed): at the end of tick 60 a stack of 10 cubes with contacts at 20 Hz still moves at 0.0117 m/s and one of 20 at 0.0367 m/s. Those are review 5's two numbers. KT-2, under "Why tick 60": a marked note gives both speeds, says that they are faster than the check's own 0.01 m/s, that 20 Hz is not a default, and that this is a known limit for Phase 9. The start of Phase 9 in `ACCEPTANCE.md` names it as a third known limit, and STATUS.md has it as item 3 of the Phase 9 list. The tick, 60, is unchanged. | "Evidence": the four lines of the reproduction. `check_spec_docs.py WORDING7` ("n2: ...", "n2 as a known limit ..."). |
| n3 | AT-08-03 has a new bullet after its Ranges line, "Which side is `b`": if the base is not square, `b` is the smaller side, wherever the test writes `b`; that is how the models used it (`incline_cases`, `incline_band` and `in_o1_group` of the model script, and review 5's model). The Ranges field itself is unchanged. The second PROVISIONAL bullet has a marked note: case C[94] has 0.94298 of the tallest height, 0.003 inside the edge at 0.94, and case D2[15] has `tan(theta) / mu_s` 0.8659, 0.006 inside the edge at 0.86; which reading of "within 6%" stands (yours of 2026-12-05) and what the other would do to C[94]; and that an engine may fail a judged case just outside the group. Review 5 names exactly these two cases, so "the other one" of your order is D2[15]. | `check_spec_docs.py WORDING7` ("n3, which side is `b`: ...", "n3, the edges: ..."), `KEEP6`. |
| n4 | KT-2, under "Expected result of this engine": a marked note says that the margins of the 10-cube run (16 mm from the settled pose, 48.8 mm from the start) come from one model, the project's; that review 5's model gives 24.6 mm and 54.7 mm, with which the rule up to fix run 5 would have failed the run; that review 4's gives 48.76 mm from the start; and that the run settles by the rule as it stands in all three. Section 10, item 21 has the same. | `check_spec_docs.py WORDING7` ("n4: ..."). |
| n5 | Decided by you: D-024, point 2. Nothing was changed in the model script. | `check_spec_docs.py D24`. |
| Brought up to date (no finding) | `docs/STATUS.md` (item 4); the first lines of `ACCEPTANCE.md`, a marked item under the table of its section 5, and a marked note in its section 10, item 21; two lines of `DECISIONS-FOR-ANDREW.md`; the text checks (deviation 2). | `python -I docs/phases/phase-01/check_spec_docs.py`: 750 ok lines, "ALL TEXT CHECKS PASSED". |

## Deviations from the spec or plan
1. **The date.** The PC's clock says 2026-12-07; your order says today is 2026-12-05.
   I recorded the approvals with your date, as ordered, and say here when the run took
   place. No file but this one and STATUS.md has the later date.
2. **Text checks that earlier runs wrote were changed where the text they quote
   changed.** They are my checks of the documents, not acceptance tests. Until this run
   they required "not yet approved"; your approval makes that text untrue. Fourteen
   groups, each check changed to require the new state instead of dropped:
   - R10, R19, N1, N2, O1, O3: each had one check that required "Approved by user: not
     yet" (or "**Not yet approved:**") in D-013, D-014, D-017 or D-018. Each now
     requires the approval line of 2026-12-05 and that "not yet" is gone.
   - N10: the count of the differences (twenty-one) was looked for in two sentences
     that this run rewrote (D-015's approval line; STATUS.md). It is looked for in the
     sentences that stand there now.
   - D21, D22, D23: the checks "approves the user's points and nothing the run chose"
     still require the approval line of their day, and now also the yes of 2026-12-05
     after it. D21's check "D-009 to D-017 each say not yet" requires the approval for
     all nine. D22's check on D-018's line requires "in full" with the older date for
     the rule at the limit. The comparisons of `DECISIONS.md` with fix run 4's and fix
     run 5's text (D21, D23) are made with the approval run's paragraphs taken back; a
     new check (APPROVAL7) requires that, taken back, the file is fix run 6's text
     character for character.
   - PLAIN: the page is kept as what you were asked. An entry it shows as waiting had
     to be "not approved" in `DECISIONS.md`; it now has to be approved with 2026-12-05.
     A new check requires that the page is fix run 6's text but for two lines.
   - GATE6: its checks on STATUS.md ("Waiting on: you") and on this file's gate table
     required "NOT MET" and "Only you" for G1.8, E8 and E11. They now require what
     stands: G1.8 met by D-024 and not by a review, E8 met as review 5 rated it, E11
     not met.
   - KEEP6: its comparison of AT-08-03 with fix run 5's text takes out the two pieces
     of wording of this run first; WORDING7 checks those pieces.
   - MARKS: one more comparison, with fix run 6's text, and this run's mark counts in
     the four older ones.
   Group NOTES6 (it checked fix run 6's report, which this file replaces) gave way to
   NOTES7, as NOTES5 gave way to NOTES6. New groups: APPROVAL7, D24, BC36, WORDING7,
   STATUS7, NOTES7. No acceptance test, tolerance or range was touched by any of this.
   Twelve of the new and changed checks were shown failing on purpose, each with one
   wrong text fed to it in memory (no file was changed); the list is under "Evidence".
3. **`DECISIONS-FOR-ANDREW.md` got two changed lines**, which your order does not name:
   its first line and its last say that all was answered with yes on 2026-12-05. Left
   alone, the page would still ask. Its entries are as fix run 6 wrote them, so it
   still reads "what happens on a no" for decisions that have a yes. 897 words.
4. **`ACCEPTANCE.md` got more than the four findings' notes:** a paragraph in its first
   lines, a marked item under the table of section 5 (what stands for G1.8, E8 and E11
   after D-024), a paragraph at the start of Phase 9 (the known limit at 20 Hz) and a
   note in section 10, item 21. All are added text and marked. The sentences of fix run
   6 that these make stale ("**The tick, 60, is my choice.**", "only the user can order
   the review") are still there, as the record of their day, with the new text after
   them. Taking sentences out would have been more than "wording only" lets me judge.
5. **D-005's approval line gained a sentence on BC-36.** Your order names
   `BRIEF_CHANGES.md` and the patch's header; D-005 is where `DECISIONS.md` keeps the
   state of the brief changes, and it called BC-36 "proposed" nowhere on that line.
6. **The saved listing `check_spec_docs.numbers7.txt`** was added, as earlier runs added
   theirs.
7. **The model script ran without `--full`, as ordered.** So its 39 slow checks were
   NOT RUN in this run. The saved output with the flag (245 checks) is fix run 6's. The
   script was not changed, and its output without the flag is byte for byte the saved
   one, so I left both saved outputs as they are.

## BLOCKED
None. The guard stopped nothing in this run. No sub-agent was used.

The two things the guard stopped in fix run 6 are answered by D-024 for the sub-agent.
The other, a shell command that only carried the words of the gate's lock command
inside text, was not named in your order: such a sentence is still written with the
edit tool, and I did that here.

## Known limits
`docs/STATUS.md` has the table with the phase that settles each (P1 to P3, K1 to K17).
- **Everything is a model.** One box on four corner points, one sphere, one pushed body
  against a plane, one stack of cubes, in Python. There is no engine.
- **PROVISIONAL, for Phase 8 to settle** (the three rows of `ACCEPTANCE.md` section 1):
  - AT-10-08's upper speed bound for a box, a capsule and a hull (O-4; 306 of 900
    above it in the model).
  - AT-08-03's stay cases at the corner of the stay range (D-021; O-1).
  - AT-08-03 at 60 Hz ticks: the group of D-023 (O-1). It holds 121 of the 950
    modelled cases, of which 5 fail. Two of the five sit 0.003 and 0.006 inside its
    edges, so an engine may fail a judged case just outside it.
- **Known limits for Phase 9** (your decisions; judged as written, not PROVISIONAL):
  - **O-5:** AT-09-01's stack of 15 cubes is expected to FAIL by tipping.
  - **KT-2's run with 20 cubes, and with it AT-14-04,** is expected to FAIL by tipping.
    **The G2.7 decision must take into account that our own design is expected to fail
    this run too.**
  - **KT-2's settle check with contacts at 20 Hz** (new in this run; review 5, n2): the
    stack is still sinking at tick 60, at 0.0117 m/s for 10 cubes and 0.037 m/s for 20,
    faster than the check's 0.01 m/s. 20 Hz is not a default.
- **KT-2's settle check misses any movement that ends before tick 60** (n1): a slide or
  a lean as well as a deep sink. No kill test judges how deep a stack sinks.
- **KT-2's 10-cube margins are one model's** (n4): 16 mm and 48.8 mm here, 24.6 mm and
  54.7 mm in review 5's model. With contacts at 60 Hz the 10 cubes move near the speed
  limit (0.0095, 0.0110 and 0.0092 m/s in three models).
- **Approved with something left for a later phase:** D-011 with caution (AT-03-06 in
  Phase 3 checks it; the literature for the method was not opened); D-016 (the
  `cbindgen` licence, MPL-2.0, is decided in Phase 5); D-017 (its cost is measured in
  Phase 10); D-018 (its cost is counted, not timed; Phase 8's prototypes time it).
- **D-024's gap:** the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no second
  read of the whole files; Phases 2 and 3 test them in code.
- **The approval covers text that reviews failed and fix runs then changed.** Reviews 3
  and 4 read fix runs 2 to 5, review 5 read fix run 6. Nobody has read this run's
  wording.
- **`--full`: NOT RUN in this run.** A run without the flag does not run 39 checks.
  Only fix run 6's run with the flag supports the saved output of 245 checks.
- **The text checks were written by the author of the text they check.**
- **The plain-language page** still reads as a question for D-009 to D-018; two lines
  say that it was answered.
- **As before:** the m5 count against review 4's (below); the friction rule's error
  table gives sample maxima; a body too slow to be swept is held by its rows only
  (INFERENCE until Phase 10); O-2 and O-3 as fix runs 3 and 4 left them; a body that is
  turned and pushed by a kinematic plate is in no test; no test restores a snapshot
  between the two ticks in which a point turns kinetic; AT-08-06's ratio rule at one
  substep, AT-13-09's one kind of pull and AT-07-05's largest mesh.
- Nothing is stubbed: there is no engine code.

## Benchmarks
NOT RUN. No engine exists. The run times in this file are those of Python check
scripts, not of an engine.

## Scenes to open
None. Phase 1 is documents only.

## What I am least sure about
1. **Whether my reading of "every choice inside D-019 to D-023" is as wide as you meant
   it.** I recorded your yes for everything those entries list as chosen by the run,
   and for the texts that carry the points out. You named three choices; the entries
   hold more (for example in D-021 what PROVISIONAL means, in D-022 my reading of
   "STOP", in D-020 the options I took for O-1 to O-3).
2. **D-024's gap against the review files.** Your words say the ARCHITECTURE and NETCODE
   edits of fix runs 1 and 3 "had no second read". Review 2 says it read NETCODE.md in
   full after fix run 1, and review 3 read fix run 3's additions to it. I recorded your
   words and put what the files say under them. If you meant something narrower, the
   entry's note is where to look.
3. **Leaving stale sentences in `ACCEPTANCE.md`** (deviation 4), each with newer text
   after it. A reader who stops at "**The tick, 60, is my choice.**" misses that you
   approved it. Removing them is a rewording that I did not take on myself.
4. **The headings of D-009 to D-018 still say "(proposed)".** D-001's did change at its
   approval. I left them, so that the entries differ from fix run 6's text in their
   approval lines only and a check can show that.
5. **The table of known limits in STATUS.md is my selection.** K1 to K3, K6 to K8 and
   K11 come from your decisions. K4, K5, K9, K10 and K12 to K17 are what the earlier
   reports list; for several no phase is named, and the table says so.
6. **The new text checks were written in this run by the author of the text.** Twelve
   were shown failing on purpose; the others were not.
7. **Review 5's two speeds at 20 Hz** are from a model of the sink alone. In KT-2's own
   scene 10 cubes with contacts at 20 Hz tip over in review 5's 3D model ("tips"; the
   statics of `ACCEPTANCE.md` section 10, item 20 let 9 cubes stand at 20 Hz), so the
   sink is not what fails that run. KT-2's note says "model of the sink alone"; it
   does not say this. You ordered the sentence as it stands.

## Questions for the user
1. **The date.** Is 2026-12-05 the date you want on the approvals, with the run itself
   on 2026-12-07? If not, it is one search and replace in `DECISIONS.md`.
2. **D-024's gap.** The review files show that part of the ARCHITECTURE and NETCODE
   edits did get a second read (review 2: NETCODE.md "Read in full" after fix run 1;
   review 3: fix run 3's additions, "changed text only"). Should the gap stay as you
   worded it? I kept your words.
3. **BC-37** (`CLAUDE.md` line 4 still says "The user must be able to explain every part
   of it."). Your order accepted BC-36 and did not name BC-37. Accept it too? It is a
   one-line edit by hand before the next lock. Until then CLAUDE.md and D-008 disagree.
4. **BC-25 and BC-17** are still "not decided" in `BRIEF_CHANGES.md`. D-010 and D-013,
   which you approved, decide the design on both (D-010 against BC-25's suggestion,
   D-013 with BC-17's). Should the brief changes be marked decided, and should the
   brief get a line for them?
5. **The headings of D-009 to D-018** say "(proposed)". Change them to match the
   approval lines, as D-001's was changed, or leave them as the record of their day?
6. **The known-limits table in STATUS.md:** is that the list you meant by "every
   PROVISIONAL item and known limit"? Six rows have no phase that settles them.
7. **README.md** (gate item E8): a line that the Phase 1 specs exist, after you approve
   the phase? Review 5 says it should not have one before.
8. **Still open from earlier runs:** the guard and a command that only carries text;
   whether sub-agents may work in a worktree under `.claude/worktrees/`; the m5 count
   against review 4's (another fix run only if you order one); a roadmap line for
   "Phase 8 settles the PROVISIONAL items" and for Phase 9's known limits; a test for a
   turned body pushed by a kinematic plate; the five developer questions at the end of
   `DECISIONS.md`.

## Plain-language explanation
Phase 1 produced documents: how the engine is to be built, the math, and the tests it
must pass. Five outside reviews read them. Four found faults, and six fix runs
corrected them. The fifth review passed the result, with limits that are written down.

This run did the paperwork of your approval. Every decision that was waiting now says
"yes" with your date. One decision is new, D-024: the roadmap asks for one review that
reads every document, and no single review did that; you decided that the five
together are enough, and named the part that was read least (two documents that were
edited after the first review). The code of Phases 2 and 3 will exercise that part.

The run also added sentences to the test document where the last review said the text
claimed too little or too much. Example: the stack test takes a picture of the stack
after one second and measures drift from that picture. The text said this no longer
catches a stack that sinks deep. In fact it no longer catches anything that happens in
the first second and then stops, also a slide or a lean. No number and no rule was
changed; a check compares every test's fields with the earlier text to show it.

Nothing is locked yet. The lock is yours, and it is what makes the kill-test numbers
final before any outside engine is run against them.

Three questions to check the picture:
1. Why does it matter that the kill-test numbers are locked before the outside engines
   are run?
2. D-024 says the roadmap's review item is met "by the series of reviews". What is the
   gap it names, and which later work is meant to cover it?
3. A known limit and a PROVISIONAL item are both things the engine is expected to fail.
   How is each one judged when its test runs?

## Evidence
All commands were run in `D:\dev\physics-engine` with Python 3.15.2 on 2026-12-07 (the
PC's clock). The model script and the mutation script were run twice: once after the
wording was in `ACCEPTANCE.md`, and once more after the last change to that file (the
marked item in section 5). The second runs are the ones quoted. `MATH.md`,
`DETERMINISM.md` and both scripts were not changed in this run.

**The model script without the flag** (`python -I docs/spec/check_spec_math.py`): exit
code 0, 163 s (the first run of this session: 165 s), 206 checks, all ok, 0 FAIL, 39 NOT
RUN in 5 blocks. It started at 22:58:35; the three input files and both scripts had the
same sha256 after the run as before it. Its output is byte for
byte the saved `docs/phases/phase-01/check_spec_math.quick.out.txt` (`diff` finds no
difference). Its last line:

```
ALL CHECKS THAT RUN WITHOUT --full PASSED (39 checks NOT RUN)
```

**The model script with `--full`: NOT RUN in this run** (your order: without `--full`).
The saved output `docs/phases/phase-01/check_spec_math.out.txt` is fix run 6's run with
the flag: 245 checks, all ok.

**The mutations** (`python -I docs/phases/phase-01/check_spec_math_mutations.py`): exit
code 0. Against the saved `check_spec_math_mutations.out.txt` only the run time in the
last line but one differs (134 s; the saved run: 141 s; 135 s by the shell's clock). Its
last lines:

```
48 of 48 mutations make their check fail; 30 different checks are named; run time 134 s
EVERY NAMED CHECK WAS SHOWN TO FAIL
```

**The text checks** (`python -I docs/phases/phase-01/check_spec_docs.py`, saved as
`docs/phases/phase-01/check_spec_docs.out.txt`): exit code 0, 750 ok lines, 0 FAIL. Its
last line:

```
ALL TEXT CHECKS PASSED
```

**n2 reproduced with the project's model** (a scratch file that imports
`docs/spec/check_spec_math.py` and calls `kt2_stack(n, hertz, 300, column=True)`; the
script was not changed):

```
$ python -I docs/phases/phase-01/logs/approval-run/sink20.py docs/spec/check_spec_math.py
the project's sink-alone model, 60 Hz ticks; the speed of the fastest cube at the end of tick 60, and what is left of the sink:
  n = 10, contact at 20 Hz: statics   82.12 mm; sunk at tick 60:   78.06 mm; left after tick 60:  4.061 mm; speed at tick 60: 0.0117 m/s; faster than 0.01 m/s
  n = 10, contact at 30 Hz: statics   47.61 mm; sunk at tick 60:   47.15 mm; left after tick 60:  0.462 mm; speed at tick 60: 0.0020 m/s; slower than 0.01 m/s
  n = 20, contact at 20 Hz: statics  288.49 mm; sunk at tick 60:  277.88 mm; left after tick 60: 10.606 mm; speed at tick 60: 0.0367 m/s; faster than 0.01 m/s
  n = 20, contact at 30 Hz: statics  150.44 mm; sunk at tick 60:  149.56 mm; left after tick 60:  0.884 mm; speed at tick 60: 0.0046 m/s; slower than 0.01 m/s
```

**The patch's content** (the file from its first "diff" line on, at HEAD and now):

```
$ git show HEAD:docs/phases/phase-01/P01-brief.patch | sed -n '/^diff /,$p' | sha256sum
f09292c03514edc43bb669c84a155c75901128b43e4c70d85e3f8971f9784334 *-
$ sed -n '/^diff /,$p' docs/phases/phase-01/P01-brief.patch | sha256sum
f09292c03514edc43bb669c84a155c75901128b43e4c70d85e3f8971f9784334 *-
$ git apply --check docs/phases/phase-01/P01-brief.patch; echo $?
0
```

**Every number a test lost or gained since fix run 6** (`python -I
docs/phases/phase-01/check_spec_docs.py NUMBERS7`, saved as
`docs/phases/phase-01/check_spec_docs.numbers7.txt`). No test lost a number. The new
ones are all in AT-08-03's two added pieces:

```
NUMBERS7
    AT-08-03: new since 9d989b1: 0.003 0.006 0.8659 0.94298 0.9434 1.06 15 94
    tests that lost a number since 9d989b1: 0 of 93; tests with a new number: 1
```

**New and changed text checks shown failing on purpose** (a scratch file that loads
the text-check script, replaces its `read()` for one file with one wrong text, and
runs the group; no file was changed; each line names the wrong text and the check
that then printed FAIL; its real output):

```
$ python -I docs/phases/phase-01/logs/approval-run/show_failing.py docs/phases/phase-01/check_spec_docs.py
with the files as they are, failing checks per group: APPROVAL7 0, D24 0, BC36 0, WORDING7 0, STATUS7 0
APPROVAL7: D-012's approval line put back to "not yet" -> FAIL "D-009, D-012, D-013 and D-014: the approval line is ..." (4 of the group's checks fail)
APPROVAL7: one word changed above D-013's approval line -> FAIL "DECISIONS.md is character for character what fix run 6 left ..." (1 of the group's checks fail)
APPROVAL7: D-016's addition taken out -> FAIL "D-016: approved on 2026-12-05, with these words ..." (1 of the group's checks fail)
APPROVAL7: "2026-12-07" written into D-024 -> FAIL "the approvals carry the user's date ..." (1 of the group's checks fail)
D24: "stop and report" changed to "report" in the user's words -> FAIL "D-024 has the user's words on the sub-agent's patch and the guard ..." (1 of the group's checks fail)
D24: one commit taken out of D-024's list -> FAIL "the gap, against git ..." (1 of the group's checks fail)
BC36: one character changed in the patch's diff -> FAIL "the patch's content was not changed ..." (1 of the group's checks fail)
BC36: "PROPOSED" put back on the header's line for block 1 -> FAIL "no line of the header calls BC-36 proposed ..." (2 of the group's checks fail)
WORDING7: AT-08-03's tolerance changed from 1 mm to 2 mm -> FAIL "no number or rule of a test changed ..." (3 of the group's checks fail)
WORDING7: one line of KT-3 taken out -> FAIL "ACCEPTANCE.md only gained lines ..." (2 of the group's checks fail)
WORDING7: 0.0117 changed to 0.0107 in KT-2's note -> FAIL "n2: KT-2 says that with contacts at 20 Hz ..." (1 of the group's checks fail)
STATUS7: row K3 taken out of STATUS.md's table -> FAIL "the table lists the known limits ..." (2 of the group's checks fail)
12 of 12 wrong texts make the named check fail
```

**Locked files, the brief and README.md** (against the end of fix run 6):

```
$ git diff --quiet 9d989b1 -- tools/gate tools/guard .claude CLAUDE.md .gitattributes acceptance docs/BRIEF.md docs/ROADMAP.md; echo $?
0
$ git diff --quiet 9d989b1 -- README.md docs/spec/MATH.md docs/spec/ARCHITECTURE.md docs/spec/DETERMINISM.md docs/spec/NETCODE.md docs/spec/FFI.md docs/spec/check_spec_math.py docs/benchmarks; echo $?
0
```

The two scratch files are copied to `docs/phases/phase-01/logs/approval-run/`, a folder
git ignores (as the scratch scripts of earlier runs are). They change no file.

## Carried over from fix run 6's report
`NOTES.md` is rewritten every run. Three things of fix run 6's report are still checked
against this file by the text checks (group MINOR6), because your order of 2026-12-04
said to list them in NOTES.md. They are unchanged; the full tables are in
`git show 9d989b1:docs/phases/phase-01/NOTES.md`.

### The m5 audit of the model script (review 4, finding m5)
Of the 89 checks of sections A to D and G to Q: 62 were real and are unchanged, 12 could
not fail and are real now, 1 was removed, 12 were partly vacuous and are fixed, and 2
are review 4's finding m4 and were rewritten for it. **My count is not review 4's.** The
review says 45 real, 34 that cannot fail and 10 partly vacuous. The review gives no
list. Review 5: "FIXED for every defect review 4 named; the count of 34 CANNOT be
reconciled".

### Checks removed in fix run 6
- Section C, "no gyroscopic term -> no flip" (line 423 at commit 07c13e2). Its model
  keeps the angular velocity constant, and a constant has no sign change, so the check
  compared a model with itself and could not fail. The line of output is still
  printed. Nothing else was removed from the model script.

### The flag `--full`
Without the flag the model script leaves out 39 checks in 5 blocks: in section R the
history of the box runs with the rules of fix runs 2 to 4 (26 checks); in section T the
cause of O-4 (2 checks); in section U the start depth of AT-08-03's Setup (1 check), the
dense sweep of 950 cases (8 checks) and the secondary stack runs (2 checks). **Run times
on this PC:** without `--full`: 163 s (206 checks); with `--full`: 1,400 s (245 checks).
The first is this run's. The second is fix run 6's: `--full`: NOT RUN in this run.

## Files changed in the approval run
Against the end of fix run 6 (`9d989b1`). Review 5's own file,
`P01-fresh-context-REVIEW-5.md`, was added by its own commit and not changed.
- `docs/DECISIONS.md`: the approval lines of D-009 to D-023; one sentence on D-005's
  approval line (BC-36); D-024 is new.
- `docs/research/BRIEF_CHANGES.md`: BC-36 accepted, in three places.
- `docs/phases/phase-01/P01-brief.patch`: the header only.
- `docs/spec/ACCEPTANCE.md`: the first lines; KT-2's bullet "Settle" (three notes);
  AT-08-03 (a bullet and a note); the start of Phase 9; section 5 (one item under the
  table); section 10, item 21 (a note). Added text only.
- `docs/STATUS.md`: rewritten.
- `docs/phases/phase-01/DECISIONS-FOR-ANDREW.md`: two lines.
- `docs/phases/phase-01/check_spec_docs.py`: the groups of this run; the changes of
  deviation 2.
- `docs/phases/phase-01/check_spec_docs.out.txt`: the saved output of the text checks.
- `docs/phases/phase-01/check_spec_docs.numbers7.txt`: new; every number a test lost or
  gained since fix run 6.
- `docs/phases/phase-01/NOTES.md`: this file.

Not changed: every locked file, `docs/BRIEF.md`, `docs/ROADMAP.md`, `README.md`,
`CLAUDE.md`, `tools/`, `MATH.md`, `ARCHITECTURE.md`, `DETERMINISM.md`, `NETCODE.md`,
`FFI.md`, `BENCHMARKS.md`, the model script, the mutation script and their three saved
outputs.

## Still unfixed
Each as a known limit.
- **KT-2 with 20 cubes, and AT-14-04:** expected to FAIL by tipping. A known limit for
  Phase 9.
- **O-5, AT-09-01:** expected to FAIL. A known limit for Phase 9.
- **KT-2's settle check with contacts at 20 Hz:** the stack is still sinking at tick 60.
  A known limit for Phase 9.
- **O-1:** 5 of 950 modelled stay cases of AT-08-03 fail at 60 Hz. PROVISIONAL (the
  corner cases by D-021, the group by D-023), for Phase 8. The cause is not found.
- **O-4:** AT-10-08's upper speed bound for a box, a capsule and a hull. PROVISIONAL by
  D-021, for Phase 8.
- **O-2 and O-3** as fix runs 3 and 4 left them.
- **D-024's gap:** the ARCHITECTURE and NETCODE edits of fix runs 1 and 3; for Phases 2
  and 3.
- **BC-37** is proposed and not decided. `CLAUDE.md` line 4 and D-008 disagree.
- **The brief patch is not applied.** `docs/BRIEF.md` still has the line BC-36 removes.
- **m5:** 13 checks that could not fail and 12 partly vacuous found and fixed; the
  review's 34 cannot be reconciled.
- **Nobody has reviewed** the wording of this run.
- `docs/spec/ACCEPTANCE.md` is not locked. Gate items E1 and E11 are yours. G2.7 has
  not run and must not run before the lock.

FINAL GATE CHECK OF THE APPROVAL RUN (`python -I tools/gate/gate.py check --phase 1 --type docs`):

```
VERDICT: NEEDS YOUR APPROVAL
  [approval] New protected files need your review: docs/spec/ACCEPTANCE.md
Lock code: 31e24c88135d
```
````

## 9. My observations (fill in before uploading)

- Scenes I opened: none
- What looked or felt wrong: none
- Can I explain this phase's main idea in my own words?: not yet
