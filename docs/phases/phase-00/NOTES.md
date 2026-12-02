# Phase 00 notes (written by Claude Code; rewritten every run)

- Run type: docs. A closing run: it records the user's decisions of 2026-12-02 and prepares the
  patch for the locked files. No research was done and no web source was opened.
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`), effort xhigh (set
  at the start of the session).
- Date: 2026-12-02. A new session, not the one that did the fix run.
- The fix run's notes are no longer in this file: its table of findings F1 to F10, the second
  review in full, and the table of forum dates. They are in commit 5ca752f and in section 8 of
  `docs/phases/phase-00/P00-run-04-REPORT.md`.

## Result in three lines
1. Your decisions are recorded. D-001 to D-005 carry "Approved by user: yes" with dates. Two
   entries are new: D-006 (your priorities) and D-007 (the small decisions).
2. The patch for the two locked files is written and checked:
   `docs/phases/phase-00/P00-locked-files.patch`. It is not applied. I touched no locked file.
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
| G0.6 Brief challenged: every formula rederived; changes in BRIEF_CHANGES.md | `docs/research/BRIEF_CHANGES.md`; `docs/research/check_formulas.py` (kept, D-007) | MET. Decided so far: BC-01 to BC-04, BC-32, BC-35. Open: BC-05 to BC-31, BC-33, BC-34, BC-36 |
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
| D-004: list accepted; not applied now; `allow-invalid` fields out until Phase 2 | D-004; BRIEF_CHANGES.md BC-35; the patch | Question 1 below |
| D-005: BC-32 accepted, inside Phase 2 | D-005; BC-32; the patch (G2.7) | |
| BC-33 on hold until the BC-32 results and the first developer answers | D-005; BRIEF_CHANGES.md status list | |
| BC-34 stays undecided | D-005 | |
| BC-01 to BC-04 accepted if I had read them in full | D-005; BRIEF_CHANGES.md section 9 | **I had.** See below |
| BC-35 accepted, applied only through your unlock steps | D-004, D-005; the patch | Not applied |
| `check_formulas.py`: keep. Unity 6000.6.3f1: not now. P25, Klotho, Friendslop: later | D-007; STATUS.md ("Later") | |

**BC-01 to BC-04: what I read.** In this session, before recording the acceptance: all of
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
`docs/phases/phase-00/P00-locked-files.patch`. Its first lines explain it; git ignores them.
- `docs/ROADMAP.md`: one new line, [G2.7], after [G2.6]. BC-32's wording.
- `tools/gate/core-clippy.toml`: 18 banned methods become 74. No `allow-invalid` field. The
  four banned types are unchanged. Eight lines show as removed because those entries move; no
  ban is dropped.
- How it was made: in a throwaway copy of the repository outside the project. The new lint
  list was produced by a script from the BC-35 text, not typed again.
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
   unreviewed. So none was run.
2. **Things I changed that you did not name:**
   - `docs/CHAT_HANDOFF.md`: "It is also a resume project, so I must be able to explain every
     part" became "I must be able to explain every part". The file is not locked.
   - The label "Decision (proposed)" became "Decision" in D-001 and D-002.
   - The title of D-005 now says "Roadmap and brief changes", because you put BC-01 to BC-04
     under it.
   - The BC-35 text block in BRIEF_CHANGES.md lost the `allow-invalid` field on eight entries,
     so that it shows the text you accepted.
   - New in BRIEF_CHANGES.md: section 9, with BC-36 (a proposal).
3. **Things I did not do that you might expect:**
   - No patch for BRIEF.md. BC-01 to BC-04 are accepted, and the brief is locked, but you
     named BC-35 and G2.7 for the patch, and three of the four have no exact brief text yet.
     Question 3 below.
   - README.md is unchanged. Question 2 below.
4. **"Notes at approval" in D-001 and "What the user should see" in D-006 are my reading**, not
   your words. They are labeled so. Strike what you disagree with.
5. `docs/phases/phase-00/logs/` (not committed) now holds the two scripts that built and
   checked the patch: `make_edits.py` and `verify_patch.py`.

## BLOCKED
None. Three locked files have accepted changes waiting: `docs/ROADMAP.md` and
`tools/gate/core-clippy.toml` (patch ready) and `docs/BRIEF.md` (no exact text yet). I did not
try to edit any of them.

## Known limits
- This run verified nothing about the outside world. Every statement about another engine or
  tool is as the fix run left it.
- The lint list is NOT TESTED. `rustc` and `cargo` are still not installed (checked today).
  Whether Clippy accepts the four names that exist only in unstable Rust without the
  `allow-invalid` field is unknown until Phase 2.
- The patch fits the files as they are at commit 5ca752f. If either locked file changes first,
  the patch must be made again.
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
1. Whether I read "the allow-invalid fields stay out until Phase 2" as you meant it
   (question 1).
2. Whether Clippy takes the list. Nothing was compiled.
3. My notes on what your priorities do to the reasoning in D-001. The decision was written
   when the resume was a goal and adoption was one goal among several. I left its text alone
   and wrote what I think follows. That is the part of this run most in need of your eye.
4. What else was missed the way the Friendslop sample was. Two reviews each found things the
   run before them had read past, and the last corrections were never reviewed.

## Questions for the user
1. **The lint list.** I kept all 74 entries and removed only the `allow-invalid` field from
   the eight entries for `gamma`, `ln_gamma`, `erf` and `erfc`. Is that what you meant? If
   those eight entries should stay out too until Phase 2, the patch has to lose eight lines,
   and I will make it again.
2. **README.md.** Point 5 of D-001 says to keep the README saying "learning and research
   engine". It has never said that: it says there is no engine yet and claims nothing. With
   adoption as your first priority, I left it as it is. Keep it so, or add those words?
3. **The brief.** BC-01 to BC-04 are accepted and BC-36 (the resume line) is proposed. Do you
   want their exact wording as a second patch now, or together with the brief changes still
   open (BC-05 to BC-31), for example at the start of Phase 1? And for BC-36: does "I must be
   able to explain how every part works" stay a requirement? I assumed yes.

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

Three questions to check your understanding:
1. The kill tests run on other engines. What are the two possible results for each test, and
   why can neither result by itself show that developers will adopt this engine?
2. Phase 1 writes the specification of an own engine. The kill tests run in Phase 2. What is
   at risk in that order if you later choose Path B, and why can the kill tests still not run
   before Phase 1?
3. Rust's documentation marks 33 float methods as having unspecified precision. Why does the
   new lint list have 74 entries, and what do `min`, `max`, `clamp` and `mul_add` have to do
   with it?

(Answers: 1. Either an outside engine passes, and that claim is no reason to choose this
engine, or it fails, and the claim stays alive as something this engine still has to earn with
its own test. Neither says whether anyone wants it: that is demand, and only developers'
answers bear on it. 2. If Path B is chosen, the collision and solver parts of the Phase 1
specification are not used. The tests cannot run earlier because their pass and fail numbers
are still proposals, and they must be fixed in Phase 1 first, so that nobody can tune them
after seeing results. 3. 33 methods for `f32` and the same 33 for `f64` make 66. Four more per
type make 74. `min`, `max` and `clamp` may return either `+0.0` or `-0.0`, and `mul_add` is
exact but gives a different result from a separate multiply and add. Any of these can make two
machines disagree in the last bit, so the core must use its own versions.)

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

**From this run (2026-12-02):**
- DECISIONS.md: the "Approved by user" lines of D-001 to D-005; "Notes at approval" in D-001;
  the changed points of D-004 ("What is not known", "What the user accepted", "Status"); the
  decision list and "Status" of D-005; all of D-006 and D-007.
- BRIEF_CHANGES.md: the status list at the top; one line under BC-32; the introduction of
  BC-35 and its text block (eight fields removed); all of section 9, with BC-36.
- `docs/phases/phase-00/P00-locked-files.patch`. Scripts checked it; no person or second model
  has read it.
- `docs/CHAT_HANDOFF.md` (one sentence), STATUS.md and this file.

## Evidence: commands and real output
1. Gate check, run after the last edit to the other documents and again after this file was
written. The first run still carried the warning "NOTES.md has not changed since the last
report", because this file was not rewritten yet. The second:
```
> python tools/gate/gate.py check --phase 0 --type docs

VERDICT: GREEN
Lock code: 3e932715ef82
gate exit=0
```

2. The patch against the real, locked files (a check only; it changes nothing), and what git
reads in it:
```
> git apply --check --verbose docs/phases/phase-00/P00-locked-files.patch
Checking patch docs/ROADMAP.md...
Checking patch tools/gate/core-clippy.toml...
apply-check exit=0
> git apply --numstat docs/phases/phase-00/P00-locked-files.patch
1	0	docs/ROADMAP.md
64	8	tools/gate/core-clippy.toml
```

3. The patch applied in a second throwaway copy outside the project, then checked by
`verify_patch.py`:
```
apply exit=0
 M docs/ROADMAP.md
 M tools/gate/core-clippy.toml
docs/ROADMAP.md: hash after applying matches the patch header; project file still as locked: True
tools/gate/core-clippy.toml: hash after applying matches the patch header; project file still as locked: True
both hashes are printed in the patch file: True
patched lint file parses as TOML: 4 types, 74 methods, 37 f32, 37 f64, 'allow-invalid' appears 0 times
BC-35 text block in BRIEF_CHANGES.md is identical to the patched file: True
roadmap: 1 line added; lines not in the locked roadmap: 1
  - [G2.7] In `tools/comparison`, run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt. Record pass or fail with numbers in DECISIONS.md. A pass by an outside engine removes that differentiator.
  it sits between: - [G2.6]  ... and an empty line before '## Phase 3'
ALL CHECKS PASSED
verify exit=0
```

4. The new lint list against the locked one, from `make_edits.py`:
```
clippy list
  allow-invalid fields removed from the BC-35 block: 8
  comment lines kept: True
  disallowed-types unchanged: True (4 entries)
  disallowed-methods: 18 before, 74 after
  duplicates after: 0
  every method banned before is still banned: True
  f32 entries: 37, f64 entries: 37, same names for both: True
  of the 37: 33 'unspecified precision' names + 4 of min/max/clamp/mul_add
  unstable-only names present for both types: True
  keys used in method entries: ['path', 'reason']
  every entry has a reason: True
sha256, computed the way gate.py does
  tools/gate/core-clippy.toml
    now  : afe8395c6e5265217c840293b7655581a426c582dd48c55d5c84aa2d98fdf10e
    after: e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf
  docs/ROADMAP.md
    now  : eed0d653a010140eb26eb167498dac387289dfb1bf4d1c8074e962172d614a70
    after: 940f2f0f99fa54e6117c5cfab222a736379d2398da6c5e3be7c3761b0317eb0b
```
The two "now" values are the ones in `tools/gate/protected.lock.json`.

5. No locked file differs from the last commit, and what did change (before this file was
written):
```
> git diff --quiet HEAD -- docs/BRIEF.md docs/ROADMAP.md tools/gate tools/guard .claude CLAUDE.md .gitattributes acceptance
locked-paths diff exit=0
> git diff --stat
 docs/CHAT_HANDOFF.md           |   4 +-
 docs/DECISIONS.md              | 179 +++++++++++++++++++++++++++++++++--------
 docs/STATUS.md                 | 125 +++++++++++++++++-----------
 docs/research/BRIEF_CHANGES.md |  99 +++++++++++++++++------
 4 files changed, 300 insertions(+), 107 deletions(-)
```
Your run reports and the saved review are untracked files of yours. I left them out of the
commit, as the fix run did.

6. Whitespace:
```
> git diff --check
diff-check exit=0
> git diff --no-index --check /dev/null docs/phases/phase-00/P00-locked-files.patch
docs/phases/phase-00/P00-locked-files.patch:69: trailing whitespace.
```
Line 69 of the patch is the empty roadmap line after G2.7. In a patch an unchanged empty line
is written as one space, so this warning cannot be removed without breaking the patch.

7. Rust is still not installed:
```
> rustc --version
/usr/bin/bash: line 1: rustc: command not found
> cargo --version
/usr/bin/bash: line 1: cargo: command not found
```

NOT RUN: any `cargo` command; Clippy on the new lint list; any physics engine, sample or demo;
the gate's reporting, locking and unlocking subcommands (yours to run); applying the patch to
the project; an independent review of this run's text or of the text changed after the fix
run's second review.
