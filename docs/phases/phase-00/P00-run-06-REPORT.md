# P00 run 06: DOCS report

Sections 1 to 7 are written by gate.py. Section 8 is Claude Code's own account: claims, not evidence. Section 9 is yours.

## 1. Verdict

**GREEN**

GREEN means the automatic checks passed. It does not mean the phase passed.

Failures:
- none

Needs approval:
- none

Warnings:
- NOTES.md has not changed since the last report. It may be stale.

## 2. Identity

- Time: 2026-12-02T11:25:39-04:00
- System: Windows-11-10.0.26200-SP0
- Tools: rustc: not available; cargo: not available; Python 3.15.2
- Commit: ae58d3d5fd90fe930661d17c49e76e2004a82d6e (branch main)
- Compared against: d9d6a5c4ebce316c0c3e6a21b4f39ae77ab24fce
- **Lock code: b23f9b0b3368** (must equal the code you wrote down)
- Code saved by the outside copy: b23f9b0b3368 (matches)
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
- [E10] From phase 4: I opened the listed scenes. In every phase I can explain the main idea.
- [E11] I approve: tag and lock, following PROMPTS.md.

## Phase 0 — Research and problem validation (documents only)
Goal: decide whether the planned position solves real problems that are still open.
- [G0.1] Every source in PROBLEMS.md re-opened and labeled by strength; unsourced items resolved or kept marked.
- [G0.2] COMPARISON.md uses primary sources and covers every engine and package in BRIEF section 4.
- [G0.3] At most three differentiators, each with a measurable test and what result would disprove it.
- [G0.4] A go, change or stop recommendation on the position, in DECISIONS.md.
- [G0.5] Five short questions I can ask developers of co-op games.
- [G0.6] Brief challenged: every formula rederived; proposed changes in BRIEF_CHANGES.md.
- [G0.7] Every claim and link in PREWORK.md is re-opened, then confirmed, corrected or marked unverified.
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
 .claude/settings.json                         |    2 +-
 docs/CHAT_HANDOFF.md                          |    4 +-
 docs/DECISIONS.md                             |  550 ++++
 docs/ROADMAP.md                               |    1 +
 docs/STATUS.md                                |   97 +-
 docs/phases/phase-00/NOTES.md                 |  427 +++
 docs/phases/phase-00/P00-locked-files.patch   |  169 ++
 docs/phases/phase-00/P00-run-01-DIFF.md       | 2339 ++++++++++++++++
 docs/phases/phase-00/P00-run-01-REPORT.md     |  358 +++
 docs/phases/phase-00/P00-run-01-evidence.json |   19 +
 docs/phases/phase-00/P00-run-02-DIFF.md       | 2339 ++++++++++++++++
 docs/phases/phase-00/P00-run-02-REPORT.md     |  360 +++
 docs/phases/phase-00/P00-run-02-evidence.json |   21 +
 docs/phases/phase-00/P00-run-03-DIFF.md       | 2339 ++++++++++++++++
 docs/phases/phase-00/P00-run-03-REPORT.md     |  363 +++
 docs/phases/phase-00/P00-run-03-REVIEW.md     |  270 ++
 docs/phases/phase-00/P00-run-03-evidence.json |   21 +
 docs/phases/phase-00/P00-run-04-DIFF.md       | 3179 ++++++++++++++++++++++
 docs/phases/phase-00/P00-run-04-REPORT.md     |  580 ++++
 docs/phases/phase-00/P00-run-04-evidence.json |   19 +
 docs/phases/phase-00/P00-run-05-DIFF.md       | 3553 +++++++++++++++++++++++++
 docs/phases/phase-00/P00-run-05-REPORT.md     |  561 ++++
 docs/phases/phase-00/P00-run-05-evidence.json |   24 +
 docs/research/BRIEF_CHANGES.md                |  470 ++++
 docs/research/COMPARISON.md                   |  566 ++++
 docs/research/PROBLEMS.md                     |  494 +++-
 docs/research/RESEARCH.md                     |  810 ++++++
 docs/research/check_formulas.py               |  337 +++
 tools/gate/core-clippy.toml                   |   64 +-
 tools/gate/protected.lock.json                |   17 +
 30 files changed, 20271 insertions(+), 82 deletions(-)
```

## 6. Full text of new or changed acceptance tests and specs

None.

## 7. Command output (excerpts; full logs are in this phase's logs folder)

## 8. Agent notes (CLAIMS, not checked by the script)

````markdown
# Phase 00 notes (written by Claude Code; rewritten every run)

- Run type: docs. A closing run in two steps. No research was done and no web source was
  opened in either step.
  - Step 1 (commit 0f30684) recorded your decisions of 2026-12-02 and wrote the patch for the
    locked files. It ended with three questions.
  - Step 2 (this text) applies your answers to those questions. The lint list went from 74
    entries to 66, and the patch was made again.
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`), effort xhigh (set
  at the start of the session).
- Date: 2026-12-02. Both steps are one session, not the session that did the fix run. Before
  step 2 the earlier part of the session was shortened into a summary, so for step 2 I read
  the files again and did not work from memory.
- The fix run's notes are no longer in this file: its table of findings F1 to F10, the second
  review in full, and the table of forum dates. They are in commit 5ca752f and in section 8 of
  `docs/phases/phase-00/P00-run-04-REPORT.md`.

## Result in three lines
1. Your three answers are applied. The lint list now has 66 entries: the 8 entries for
   `gamma`, `ln_gamma`, `erf` and `erfc` are out of the patch and out of the BC-35 text, and
   both say they are deferred to Phase 2. README.md is untouched. The second patch (brief
   wording) is an open item in STATUS.md for the start of Phase 1.
2. The patch was made again and checked in a fresh copy of the repository:
   `docs/phases/phase-00/P00-locked-files.patch`. It fits, and applying it there changes only
   the two files. It is not applied in the project. I touched no locked file.
3. **No independent review has looked at the text changed after the fix run's second review,
   or at anything written in this run.** The list is under "Text with no independent review".

## Gate criteria and evidence
G0.1 to G0.7 were not re-examined in this run. Their status is the fix run's, and the evidence
behind it is in that run's notes (commit 5ca752f).

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G0.1 Every source in PROBLEMS.md re-opened and labeled; unsourced items resolved or kept marked | `docs/research/PROBLEMS.md` | MET (fix run; unchanged) |
| G0.2 COMPARISON.md uses primary sources and covers every engine and package in BRIEF section 4 | `docs/research/COMPARISON.md` sections 2 to 5a; gaps in its section 6 | MET (fix run; unchanged). Three items are put off to later by you: P25, Klotho, the Friendslop sample |
| G0.3 At most three differentiators, each with a measurable test and a disproof | `docs/DECISIONS.md` D-002, approved 2026-12-02 | MET in form. In substance: two weakened, one expected to fall. Thresholds still [PROPOSED] |
| G0.4 Go, change or stop recommendation in DECISIONS.md | D-001: CHANGE, approved 2026-12-02 as written | MET |
| G0.5 Five short questions for co-op developers | End of `docs/DECISIONS.md` | MET. Not posted yet; you post them |
| G0.6 Brief challenged: every formula rederived; changes in BRIEF_CHANGES.md | `docs/research/BRIEF_CHANGES.md`; `docs/research/check_formulas.py` (kept, D-007) | MET. Decided so far: BC-01 to BC-04, BC-32, BC-35. Open: BC-05 to BC-31, BC-33, BC-34. BC-36 is proposed and waits for the second patch |
| G0.7 Every claim and link in PREWORK.md re-opened, then confirmed, corrected or marked unverified | RESEARCH.md section 18 | MET (first run; unchanged) |
| E1 Outside gate report has no RED | You run the report | NOT RUN (yours to run). My `check`: GREEN, see "Evidence" |
| E3 Each criterion maps to a document section | This table | MET |
| E8 Known limits written down; README matches what exists | "Known limits" below. README.md is unchanged and lists no capability | MET |
| E10 I can explain the main idea | "Plain-language explanation" below | NOT MET by your own note: section 9 of your run 04 report says "skipped". For you to judge |
| E11 I approve: tag and lock | Yours | NOT RUN |

## Review findings handled (fix runs only)
Not a fix run. No review file was named for this run.

## What you decided and where it is recorded
| You said | Recorded in | Note |
|---|---|---|
| Priorities: adoption first; from scratch; resume not a goal; no planning around hours | DECISIONS.md D-006; STATUS.md | The brief still says "It is a resume project" (locked). Proposed as BC-36 |
| D-001: CHANGE accepted as written; verdict stays NOT SHOWN until the kill tests run; "from scratch" is a requirement; Path A or B after the BC-32 results | D-001, "Approved by user" | Body unchanged except the label "Decision (proposed)". My own reading is kept apart under "Notes at approval" |
| D-002 and D-003 accepted as written | Their "Approved by user" lines | D-002: the same label change |
| D-004: list accepted; not applied now; `allow-invalid` fields out until Phase 2 | D-004; BRIEF_CHANGES.md BC-35; the patch | Step 1 read this wrongly. Next row |
| Step 2: remove the 8 entries for `gamma`, `ln_gamma`, `erf`, `erfc`; the list becomes 66; they are deferred to Phase 2, when the pinned toolchain exists | D-004; BRIEF_CHANGES.md BC-35 (text and status list); the patch (its first lines); STATUS.md ("Before Phase 2") | Done |
| D-005: BC-32 accepted, inside Phase 2 | D-005; BC-32; the patch (G2.7) | |
| BC-33 on hold until the BC-32 results and the first developer answers | D-005; BRIEF_CHANGES.md status list | |
| BC-34 stays undecided | D-005 | |
| BC-01 to BC-04 accepted if I had read them in full | D-005; BRIEF_CHANGES.md section 9 | **I had.** See below |
| BC-35 accepted, applied only through your unlock steps | D-004, D-005; the patch | Not applied |
| `check_formulas.py`: keep. Unity 6000.6.3f1: not now. P25, Klotho, Friendslop: later | D-007; STATUS.md ("Later") | |
| Step 2: leave README alone | D-007; a sentence in D-001's notes | README.md is unchanged |
| Step 2: brief wording for BC-01 to BC-04 and BC-36 goes in a second patch at the start of Phase 1; add it to STATUS.md as an open item | D-007; D-005; STATUS.md ("Open for the start of Phase 1"); BRIEF_CHANGES.md status list and section 9 | Not written yet, as decided |
| Step 2: the requirement that you can explain every part stays | D-006; D-007; BRIEF_CHANGES.md BC-36 | |

**BC-01 to BC-04: what I read.** In step 1, before recording the acceptance: all of
BRIEF_CHANGES.md; all of BRIEF.md; all of COMPARISON.md (BC-01 and BC-03 cite it); RESEARCH.md
section 11 (BC-02 cites it); D-001 (BC-04 cites it). I did not open the web sources behind those
documents again. Reading them in full turned up four things, none of which changes what they
propose (table in BRIEF_CHANGES.md section 9):
- BC-01, applied word for word, leaves the brief's "Not proven:" in front of a project that
  does run.
- BC-02 asks Phase 1 to take numbers from the phase 8 prototypes. Phase 1 comes first.
- BC-03 has two phrases that are looser than the corrected facts in COMPARISON.md (the
  box3d-unity version, and what happened to Havok).
- BC-04 has no text of its own. It points to the position sentence in D-001.

## The patch file
`docs/phases/phase-00/P00-locked-files.patch`, second version. Its first lines explain it; git
ignores them. If you saved a copy of the first version (74 entries), do not apply that copy.
- `docs/ROADMAP.md`: one new line, [G2.7], after [G2.6]. BC-32's wording. Same as in the first
  version.
- `tools/gate/core-clippy.toml`: 18 banned methods become 66. That is 33 for `f32` and the
  same 33 for `f64`: 29 of the 33 methods Rust documents with unspecified precision, plus
  `min`, `max`, `clamp` and `mul_add`. No `allow-invalid` field. The four banned types are
  unchanged.
- Not in it, deferred to Phase 2: the entries for `gamma`, `ln_gamma`, `erf` and `erfc`, for
  both types (8 entries). The patch says so in its first lines.
- Some lines show as removed (`f32`: `sin_cos`, `exp`, `ln`, `powf`, `powi`; `f64`: `atan2`,
  `powf`, `powi`). Those entries only move to a new place in the list. No ban is dropped.
- How it was made: in a throwaway copy of the repository outside the project. The lint list
  was produced by a script from the BC-35 text, not typed again. The script also compared the
  BC-35 text with the one committed in step 1: exactly the 8 deferred lines are gone, and
  every other line is unchanged and in the same order.
- What you need to know before applying:
  - Unlocking `core-clippy.toml` does not let Claude Code edit it. The guard blocks everything
    under `tools/gate/`, whether or not the file is in the lock (`tools/gate/gate.json`,
    "always_blocked"; `tools/guard/protect_files.py`, line 88). Applying the patch by hand
    needs no unlock. `docs/ROADMAP.md` is different: unlocked, Claude Code could edit it.
  - Between applying and locking again, the gate is RED. That is expected.
  - The gate's DIFF file leaves out `docs/phases/`, so a reviewer sees the patch only if you
    attach it. The same lint text is in BRIEF_CHANGES.md BC-35, and the G2.7 line is in D-005,
    and both of those are in the DIFF.

## Deviations from the spec or plan
1. **No fresh-context review at the end.** Prompt 0 asks a docs run to finish with one. You
   asked for the decisions to be recorded and for the run to stop, and to say that the text is
   unreviewed. So none was run, in either step.
2. **Step 1 read one of your sentences wrongly.** "The allow-invalid fields stay out until
   Phase 2" meant the entries. I kept the 8 entries and removed only the field, and the first
   patch had 74 entries. I asked, you corrected it, and step 2 fixed it. D-004 records the
   wrong reading as wrong.
3. **Counts that still say 74 or 8, on purpose:**
   - "74" where the text tells this history: D-004, BC-35, the first lines of the patch,
     STATUS.md and this file.
   - "8" for the deferred entries.
   - "56 8" in the evidence below: git's count of added and removed lines. That 8 is the
     eight entries that move (five for `f32`, three for `f64`). It is a different eight.
   - Your own records of earlier runs still say 74: `P00-run-04-REPORT.md` and
     `P00-run-04-DIFF.md`. I did not touch them.
4. **Things I changed that you did not name:**
   - Step 1: `docs/CHAT_HANDOFF.md` ("It is also a resume project, so I must be able to
     explain every part" became "I must be able to explain every part"); the label "Decision
     (proposed)" became "Decision" in D-001 and D-002; the title of D-005 now says "Roadmap
     and brief changes"; new section 9 in BRIEF_CHANGES.md, with BC-36 (a proposal).
   - Step 2: the "Decision" line of D-004 has a new sentence, "Changed by the user on
     2026-12-02", so that the entry does not still promise all 33 methods.
   - Step 2: D-004 and BC-35 have a short note on what the deferral leaves to do. It is
     labeled as my reading, and one sentence in it is labeled INFERENCE.
   - Step 2: STATUS.md has a reminder under "Before Phase 2" for the 8 deferred entries.
     Nothing in the roadmap or the prompts would bring them back otherwise.
   - Step 2: the heading of BC-36 says "proposed, not applied" where it said "proposed, not
     decided". See the question below.
5. **Things I did not do, by your decision:** no patch for BRIEF.md now (it comes at the start
   of Phase 1); README.md is unchanged.
6. **"Notes at approval" in D-001 and "What the user should see" in D-006 are my reading**, not
   your words. They are labeled so. Strike what you disagree with.
7. `docs/phases/phase-00/logs/` (not committed) holds the two scripts that built and checked
   the patch, in their step 2 versions: `make_edits.py` and `verify_patch.py`.

## BLOCKED
None. Three locked files have accepted changes waiting: `docs/ROADMAP.md` and
`tools/gate/core-clippy.toml` (patch ready) and `docs/BRIEF.md` (second patch, start of
Phase 1). I did not try to edit any of them.

## Known limits
- This run verified nothing about the outside world. Every statement about another engine or
  tool is as the fix run left it.
- The lint list is NOT TESTED. `rustc` and `cargo` are still not installed (checked today).
  Whether Clippy accepts the 66 entries is unknown until Phase 2.
- The 8 deferred entries have no gate item. One line in STATUS.md ("Before Phase 2") is all
  that brings them back.
- Until those entries are in, the lint list does not name `gamma`, `ln_gamma`, `erf` or
  `erfc`. INFERENCE, not tested: on a stable toolchain that leaves no hole, because stable
  Rust refuses to compile a call to an unstable method. It would leave one on a nightly
  toolchain, or once Rust makes one of the four stable and the pin moves to that version.
- The patch fits the files as locked today (lock code 3e932715ef82). If either locked file
  changes first, the patch must be made again.
- Carried over from the fix run, still true:
  - Nothing was run on any physics engine, and no sample was downloaded.
  - Photon Quantum: eight pages read. Not read: static colliders, character controller,
    performance, settings, queries, the ragdoll set-up page, the 3.1 notes, the other game
    samples. The sample lists of other vendors (Unity, Epic, Photon Fusion) were not looked
    through for something like the Friendslop sample.
  - Klotho: README only. Lightyear: one README, one `Cargo.toml` and two look-ups.
  - The searches are in English, one pass each. About twelve results were judged from titles
    and summaries and not opened.
  - The tunneling check is one-dimensional: a ball, a flat slab, no contact memory, no margin.
  - Whether the 1,000 boxes in unified-box3d's benchmark were awake is unknown.
  - UNVERIFIED: Unity Physics (DOTS) cross-platform determinism and license; that R.E.P.O. and
    Roadside Research use Unity's built-in physics.
  - GitHub issue and discussion dates were not re-checked.

## Benchmarks
NOT RUN. This is a documents phase; there is no engine code to measure.

## Scenes to open
None in this phase.

## What I am least sure about
1. Whether Clippy takes the list. Nothing was compiled.
2. My other readings of your words. One was wrong in step 1. The ones still standing are
   labeled as mine: "Notes at approval" in D-001, "What the user should see" in D-006, and
   "What the deferral leaves to do" in D-004.
3. My notes on what your priorities do to the reasoning in D-001. The decision was written
   when the resume was a goal and adoption was one goal among several. I left its text alone
   and wrote what I think follows. That is the part of this run most in need of your eye.
4. What else was missed the way the Friendslop sample was. Two reviews each found things the
   run before them had read past, and the last corrections were never reviewed.

## Questions for the user
Your answers to the three questions of step 1 are recorded in the table above. One new, small
question:
1. **BC-36** (the resume line in the brief). You sent its wording to the second patch and
   confirmed that "I must be able to explain every part" stays. You did not say "accepted",
   so I left it at "proposed". Mark it accepted now, or decide when you see the second patch?

## Plain-language explanation
The main idea of this phase has not changed: before building anything, check whether the thing
you plan to build is needed and whether someone already built it.

What this run adds is the record of what you decided to do with the answer.
- **What you want most is what Phase 0 could not show.** Your first priority is that
  developers adopt the engine. Phase 0 found no shown reason for them to choose it: most of
  what the brief planned to stand on exists elsewhere, and nobody was asked. "Not shown" means
  an empty space where a finding would go. It does not mean "shown to be false".
- **Your second priority limits how the first can be reached.** The quickest way to help
  developers would be to build the co-op tools on an engine that exists. You require an engine
  written from scratch. You have not dropped that. You have set a date for looking at it
  again: after the kill tests.
- **What the kill tests are.** Two narrow claims are left that might be special about this
  engine: a stack that stays still when it is fed rounded network states, and several players
  carrying one object within tested limits. The kill tests run those two checks on other
  people's engines first. If another engine passes, that claim is gone before any work is
  spent on it.
- **Why a patch file.** Some files are locked so that I cannot change what gets measured. When
  such a file has to change, I write the exact change down, you read it, and you apply it.
- **Why four method names wait.** The lint list tells Clippy which methods the core may not
  call. Clippy's documentation says that naming a method which does not exist is an error.
  `gamma`, `ln_gamma`, `erf` and `erfc` exist only in unstable Rust, so the toolchain you pin
  may not know them. Nobody can test that before the toolchain is chosen and installed, so
  those entries wait for Phase 2.

Three questions to check your understanding:
1. The kill tests run on other engines. What are the two possible results for each test, and
   why can neither result by itself show that developers will adopt this engine?
2. Phase 1 writes the specification of an own engine. The kill tests run in Phase 2. What is
   at risk in that order if you later choose Path B, and why can the kill tests still not run
   before Phase 1?
3. Rust's documentation marks 33 float methods as having unspecified precision. The new lint
   list has 33 entries for each float type, and yet it does not ban all 33 of those methods.
   How do both fit, and what do `min`, `max`, `clamp` and `mul_add` have to do with it?

(Answers: 1. Either an outside engine passes, and that claim is no reason to choose this
engine, or it fails, and the claim stays alive as something this engine still has to earn with
its own test. Neither says whether anyone wants it: that is demand, and only developers'
answers bear on it. 2. If Path B is chosen, the collision and solver parts of the Phase 1
specification are not used. The tests cannot run earlier because their pass and fail numbers
are still proposals, and they must be fixed in Phase 1 first, so that nobody can tune them
after seeing results. 3. Four of the 33 are deferred to Phase 2, which leaves 29. `min`, `max`,
`clamp` and `mul_add` are added, which makes 33 again for each type and 66 for both. `min`,
`max` and `clamp` may return either `+0.0` or `-0.0`, and `mul_add` is exact but gives a
different result from a separate multiply and add. Any of these can make two machines disagree
in the last bit, so the core must use its own versions.)

## Text with no independent review
**From the fix run, changed after its second review** (list copied from that run's notes):
- COMPARISON.md: the second note under the title; section 1 items 3 and 5; section 2 (the
  Friendslop bullets, "What this means for the comparison", one sentence in "Physics Arena");
  section 3 (rows "1 to 4 grabbers" and "Public network lab"); section 4 ("Fix status");
  section 5 (the Havok bullet in "For"; the Friendslop, LEGO Voyagers and "12 of 24" bullets in
  "Against"); section 5a (two Colyseus bullets, unity-netcode-benchmark, Lightyear, the carry
  bullet, two LEGO Voyagers bullets, the closing paragraph); section 6 (Quantum, Lightyear).
- DECISIONS.md: D-001 statements 1 and 2, the Quantum bullet in the GO list, two bullets in the
  reasons against, the "Reasons for" list, and the "After the fix run" paragraph; D-002 item 1
  (status line, "Why the status changed", the sentence, the neighbor list, the query count),
  item 3 (one added bullet) and "Why these three"; D-004 (one added bullet); D-005 (two
  sentences).
- BRIEF_CHANGES.md: the BC-33 line in the old status list; BC-01; BC-02 (two bullets and one
  phrase); BC-03; the note under BC-33; section 6 item 1.
- PROBLEMS.md: "Evidence against" items 4, 10 and 11; the end of the search log.
- RESEARCH.md: three bullets in section 7; one parenthetical in section 11.

You accepted D-001 and D-002 as written, so the unreviewed parts of those two entries are now
part of approved decisions.

**From this run, step 1 (commit 0f30684):**
- DECISIONS.md: the "Approved by user" lines of D-001 to D-005; "Notes at approval" in D-001;
  the changed points of D-004; the decision list and "Status" of D-005; all of D-006 and
  D-007.
- BRIEF_CHANGES.md: the status list at the top; one line under BC-32; the introduction of
  BC-35; all of section 9, with BC-36.
- `docs/CHAT_HANDOFF.md` (one sentence).

**From this run, step 2:**
- DECISIONS.md: in D-004, the sentence added to "Decision", then "What is not known", "What
  the user accepted, what I added and what I got wrong", "What the deferral leaves to do",
  "Status" and the approval line; one sentence in D-001's notes; two bullets in D-005; one
  bullet in D-006; three bullets, "Options considered", "What follows" and "Evidence" in
  D-007.
- BRIEF_CHANGES.md: three items of the status list; the introduction of BC-35 from "Decided by
  the user" down to the text block; the text block (66 entries); one paragraph and two
  bullets in section 9; the heading of BC-36.
- `docs/phases/phase-00/P00-locked-files.patch`, second version. Scripts checked it; no person
  or second model has read it.
- STATUS.md and this file.

## Evidence: commands and real output
`<copy>` and `<copy 2>` stand for two fresh clones of this repository in a temporary folder
outside the project. Both were made from commit 0f30684, whose locked files are the ones in
the project. `<patch>` is `docs/phases/phase-00/P00-locked-files.patch` in the project.

1. Gate check, run after the last edit to the other documents and again after this file was
written. Both times:
```
> python tools/gate/gate.py check --phase 0 --type docs
VERDICT: GREEN
Lock code: 3e932715ef82
gate exit=0
```

2. The two files built in `<copy>` by `make_edits.py`, from the BC-35 text as it now stands:
```
clippy list
  BC-35 block committed in 0f30684: 74 methods; BC-35 block now: 66 methods
  lines taken out of that block: 8
    f32::gamma f32::ln_gamma f32::erf f32::erfc f64::gamma f64::ln_gamma f64::erf f64::erfc
  every other line unchanged and in the same order: True
  'allow-invalid' appears in the new text: 0 times
  comment lines kept: True
  disallowed-types unchanged: True (4 entries)
  disallowed-methods: 18 in the locked file, 66 after
  duplicates after: 0
  every method banned in the locked file is still banned: True
  f32 entries: 33, f64 entries: 33, same names for both: True
  of the 33: 29 'unspecified precision' names + 4 of min/max/clamp/mul_add
  names in RESEARCH.md's list of 'unspecified precision' methods: 33
  the 29 are that list minus gamma, ln_gamma, erf, erfc: True
  deferred names absent for both types: True
  keys used in method entries: ['path', 'reason']
  every entry has a reason: True
roadmap
  inserted after line 59 (G2.6); lines 193 -> 194
  G2.7 line length: 230 characters
sha256, computed the way gate.py does
  tools/gate/core-clippy.toml
    now  : afe8395c6e5265217c840293b7655581a426c582dd48c55d5c84aa2d98fdf10e
    after: 45cc81a4a1064ab6967bed12a451e07726638805e7fb6a6c7c5478f93fca98d2
  docs/ROADMAP.md
    now  : eed0d653a010140eb26eb167498dac387289dfb1bf4d1c8074e962172d614a70
    after: 940f2f0f99fa54e6117c5cfab222a736379d2398da6c5e3be7c3761b0317eb0b
make_edits exit=0
> git -C <copy> status --short
 M docs/ROADMAP.md
 M tools/gate/core-clippy.toml
```
The two "now" values are the ones in `tools/gate/protected.lock.json`. The diff part of the
patch is `git -C <copy> diff`, unedited.

3. The patch checked and then applied in `<copy 2>`, which had no changes before:
```
> git -C <copy 2> apply --check --verbose <patch>
Checking patch docs/ROADMAP.md...
Checking patch tools/gate/core-clippy.toml...
copy apply-check exit=0
> git -C <copy 2> apply --numstat <patch>
1	0	docs/ROADMAP.md
56	8	tools/gate/core-clippy.toml
> git -C <copy 2> apply <patch>
copy apply exit=0
> git -C <copy 2> status --short
 M docs/ROADMAP.md
 M tools/gate/core-clippy.toml
> python -I verify_patch.py <project> <copy 2>
docs/ROADMAP.md: hash after applying matches make_edits.py; project file still as locked: True
tools/gate/core-clippy.toml: hash after applying matches make_edits.py; project file still as locked: True
both hashes are printed in the patch header: True
patched lint file parses as TOML: 4 types, 66 methods, 33 f32, 33 f64, 'allow-invalid' appears 0 times
deferred names (gamma, ln_gamma, erf, erfc) in the patched lint file: 0
deferred names in the diff part of the patch: 0
BC-35 text block in BRIEF_CHANGES.md is identical to the patched file: True
roadmap: 1 line added; lines not in the locked roadmap: 1
  - [G2.7] In `tools/comparison`, run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt. Record pass or fail with numbers in DECISIONS.md. A pass by an outside engine removes that differentiator.
  it sits between: - [G2.6]  ... and an empty line before '## Phase 3'
ALL CHECKS PASSED
verify exit=0
```

4. The same check against the project itself. `--check` reads only and changes nothing. After
it, no locked file differs from the last commit:
```
> git apply --check --verbose docs/phases/phase-00/P00-locked-files.patch
Checking patch docs/ROADMAP.md...
Checking patch tools/gate/core-clippy.toml...
project apply-check exit=0
> git diff --quiet HEAD -- docs/BRIEF.md docs/ROADMAP.md tools/gate tools/guard .claude CLAUDE.md .gitattributes acceptance
locked-paths diff exit=0
```

5. Line endings, counted byte by byte by a small script (CR is the Windows extra byte):
```
0 CR, 169 LF, ends with LF: True  phases/phase-00/P00-locked-files.patch
0 CR, 76 LF, ends with LF: True  tools/gate/core-clippy.toml        (in <copy 2>, patched)
0 CR, 194 LF, ends with LF: True  pe-verify2/docs/ROADMAP.md         (in <copy 2>, patched)
0 CR, 28 LF, ends with LF: True  tools/gate/core-clippy.toml        (in the project, locked)
0 CR, 193 LF, ends with LF: True  docs/ROADMAP.md                    (in the project, locked)
```
The notes in brackets are mine; the script printed the rest. 76 lines is 66 entries plus the
10 other lines of the file. 28 is 18 plus the same 10.

6. Whitespace:
```
> git diff --check
diff-check exit=0
> git diff --no-index --check /dev/null docs/phases/phase-00/P00-locked-files.patch
docs/phases/phase-00/P00-locked-files.patch:84: trailing whitespace.
```
Line 84 of the patch is the empty roadmap line after G2.7. In a patch an unchanged empty line
is written as one space, so this warning cannot be removed without breaking the patch.

7. What changed since commit 0f30684, before this file was written:
```
> git diff --stat
 docs/DECISIONS.md                           | 80 +++++++++++++++++++--------
 docs/STATUS.md                              | 60 ++++++++++++--------
 docs/phases/phase-00/P00-locked-files.patch | 59 +++++++++++---------
 docs/research/BRIEF_CHANGES.md              | 85 ++++++++++++++++++-----------
 4 files changed, 181 insertions(+), 103 deletions(-)
```
Your run reports and the saved review are untracked files of yours. I left them out of the
commit, as before.

8. Rust is still not installed:
```
> rustc --version
/usr/bin/bash: line 4: rustc: command not found
> cargo --version
/usr/bin/bash: line 4: cargo: command not found
```

NOT RUN: any `cargo` command; Clippy on the new lint list; any physics engine, sample or demo;
the gate's reporting, locking and unlocking subcommands (yours to run); applying the patch to
the project; an independent review of this run's text or of the text changed after the fix
run's second review.
````

## 9. My observations (fill in before uploading)

- Scenes I opened: none 
- What looked or felt wrong: none
- Can I explain this phase's main idea in my own words?: No. I waived E10 for phase 0 on purpose.
