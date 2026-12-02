# P00 run 03: DOCS report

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

- Time: 2026-12-01T21:25:15-04:00
- System: Windows-11-10.0.26200-SP0
- Tools: rustc: not available; cargo: not available; Python 3.15.2
- Commit: 00bce6fb8d145703ae114e3468dfb3fe23d33961 (branch main)
- Compared against: d9d6a5c4ebce316c0c3e6a21b4f39ae77ab24fce
- **Lock code: 3e932715ef82** (must equal the code you wrote down)
- Code saved by the outside copy: 3e932715ef82 (matches)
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
?? docs/phases/phase-00/P00-run-01-DIFF.md
?? docs/phases/phase-00/P00-run-01-REPORT.md
?? docs/phases/phase-00/P00-run-01-evidence.json
?? docs/phases/phase-00/P00-run-02-DIFF.md
?? docs/phases/phase-00/P00-run-02-REPORT.md
?? docs/phases/phase-00/P00-run-02-evidence.json
```

Diff summary against the comparison point:
```
 .claude/settings.json           |   2 +-
 docs/DECISIONS.md               | 191 ++++++++++
 docs/STATUS.md                  |  24 +-
 docs/phases/phase-00/NOTES.md   | 242 +++++++++++++
 docs/research/BRIEF_CHANGES.md  | 248 +++++++++++++
 docs/research/COMPARISON.md     | 298 ++++++++++++++++
 docs/research/PROBLEMS.md       | 408 +++++++++++++++++----
 docs/research/RESEARCH.md       | 767 ++++++++++++++++++++++++++++++++++++++++
 docs/research/check_formulas.py | 284 +++++++++++++++
 tools/gate/protected.lock.json  |  17 +
 10 files changed, 2409 insertions(+), 72 deletions(-)
```

## 6. Full text of new or changed acceptance tests and specs

None.

## 7. Command output (excerpts; full logs are in this phase's logs folder)

## 8. Agent notes (CLAIMS, not checked by the script)

````markdown
# Phase 00 notes (written by Claude Code; rewritten every run)

- Run type: docs (run 01)
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`). The effort setting
  is not visible to me.
- Date: 2026-12-01. The PC crashed once during the run, after the documents were drafted and
  before the review finished. Nothing was lost (see "After the crash").

## Result in three lines
1. Recommendation: **CHANGE** (D-001). As a product for studios the evidence says stop; the
   project can continue as a from-scratch learning and resume engine plus a public network lab.
2. All 39 distinct links in BRIEF, PROBLEMS and PREWORK were opened. Seven starter claims were
   corrected or downgraded, the unsourced list became sourced problems P15 to P20, and four more
   problems were added.
3. No formula in BRIEF section 9 is wrong. Five are incomplete as tests, and the brief's
   performance target contradicts its rollback support. 34 proposed changes are written up.

## Gate criteria and evidence
| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G0.1 Every source in PROBLEMS.md re-opened and labeled; unsourced items resolved or kept marked | `docs/research/PROBLEMS.md`: P01 to P14 re-opened; U1 to U6 became P15 to P20; "Removed or downgraded" section; search log | MET |
| G0.2 COMPARISON.md uses primary sources and covers every engine and package in BRIEF section 4 | `docs/research/COMPARISON.md` sections 2 to 5a | MET, with gaps listed in its section 6 (Unity Physics cross-platform claim and license; Quantum read from its blog only) |
| G0.3 At most three differentiators, each with a measurable test and a disproof | `docs/DECISIONS.md` D-002. Thresholds are [PROPOSED] starting values, to be fixed in Phase 1 | MET in form. In substance: one stands narrowly, one is weakened, one is expected to fall |
| G0.4 Go, change or stop recommendation in DECISIONS.md | D-001: CHANGE | MET (awaiting your decision) |
| G0.5 Five short questions for co-op developers | End of `docs/DECISIONS.md` | MET |
| G0.6 Brief challenged: every formula rederived; changes in BRIEF_CHANGES.md | `docs/research/BRIEF_CHANGES.md` section 1 and BC-01 to BC-34; `docs/research/check_formulas.py`; output in RESEARCH.md section 17 | MET |
| G0.7 Every claim and link in PREWORK.md re-opened, then confirmed, corrected or marked unverified | RESEARCH.md section 18 | MET; two earlier tests could not be re-run (see Known limits) |
| E1 Outside gate report has no RED | You run `report` | NOT RUN (yours to run) |
| E3 Each criterion maps to a document section | This table | MET |
| E8 Known limits written down; README matches what exists | "Known limits" below; README unchanged (see Deviations) | MET |
| E10 I can explain the main idea | "Plain-language explanation" below | For you to judge |

## Fresh-context review (required by the Phase 0 prompt)
A separate reviewer with no prior context read the five documents, re-opened sources, checked
every link and rederived the math. It was interrupted by the crash and resumed from its saved
progress. It edited nothing. Its totals: 91 links checked, none dead; about 110 VERIFIED claims
checked against live sources; no math errors; 12 findings.

I checked each finding against the source myself before acting on it.

| # | Severity | Finding | Real? | What I did |
|---|---|---|---|---|
| 1 | HIGH | Differentiators 2 and 3 are undercut by other engines' public APIs: Rapier and Jolt can set state without waking a body; force-limited joints are everywhere | Yes. Confirmed on Rapier's guide, Jolt's API page and Box3D's header | Corrected COMPARISON section 3; rewrote D-002 with a status per candidate; redefined test 2 on an awake stack with stated precision; proposed kill tests before engine code (BC-32) |
| 2 | HIGH | Unity Physics (DOTS) was not assessed although the brief requires it | Yes | Opened its design page and the Netcode for Entities physics page; added both to COMPARISON sections 2, 3 and 5 and to PROBLEMS "Evidence against" |
| 3 | HIGH | CHANGE only partly follows from the evidence; say plainly that as a product it is STOP | Yes | Rewrote D-001: STOP as a product, continue only as a learning and resume engine plus the lab; added BC-32 to BC-34 to bring the deciding tests forward |
| 4 | MEDIUM | P11: the Jolt maintainer's answer is public and says the behavior is intended | Yes. Read discussion 2265 | Rewrote P11 as a documented design choice; added it as evidence against |
| 5 | MEDIUM | P06 is called "the clearest engine-side problem" but its 2026 source points at netcode | Yes | Reclassified P06 as mainly netcode; cited the thread's reply and Photon's troubleshooting entry; recounted the totals |
| 6 | MEDIUM | D-002 tests were not measurable or falsifiable as written | Yes | Split deterministic results from timings; fixed a primary comparison and margin; gave test 2 a precision and bounds; replaced "energy does not grow" with a settling test |
| 7 | MEDIUM | Missed divergence source: Rust's `min`, `max`, `clamp` may return either zero | Yes. Confirmed on the Rust page | Added to RESEARCH section 10, BC-18 and the lint proposal below |
| 8 | MEDIUM | Several VERIFIED labels covered inferred or re-attributed content | Yes, all seven cases | Relabeled or reworded each (built-in physics is an inference; "happy" is Photon's sentence; Roadside; IGN; the Box3D forum quote; the Colyseus fork; Box3D issue 186) |
| 9 | MEDIUM | NOT FOUND claims had no search log; some seen pages were uncited | Yes | Added a search log to PROBLEMS.md; ran three more searches aimed at the lab and the carry package; found and recorded neighbors (COMPARISON section 5a); cited Physics Arena and the successor R.E.P.O. mod; set aside the Lethal Company mod with a reason |
| 10 | MEDIUM | "DERIVED ... checked in section 17" was not true for three formulas; three checks only restate a formula; the script was not in the repo | Yes | Added independent checks for capsule inertia and handedness and the tunneling arithmetic; labeled each line [independent] or [arithmetic]; stated the perturbation; committed the script as `docs/research/check_formulas.py` |
| 11 | LOW | Dated Epic quotes and PhysX doc version presented as current | Yes | Added dates and version caveats |
| 12 | LOW | Fourteen small errors (BC-17 wording, BC-31 section number, counts, tipping condition, "41%", cost model, and others) | Yes | Fixed each one |

**Not fixed, or only partly:**
- Finding 1 asked to record the result of reading the three engines' APIs. Done as a desk check.
  No engine was run: Rust is not installed and this is a documents phase. That is what BC-32
  proposes.
- Finding 2: Unity Physics' cross-platform determinism and its license are still UNVERIFIED.
- Finding 3: I kept the label CHANGE and did not switch it to STOP. Reason: two of the brief's
  goals (from scratch and explainable; resume project) are not touched by the evidence. The
  decision text now states the product verdict without softening. You choose.
- Finding 6: the thresholds in D-002 are my starting proposals. Nothing has validated them.
- Finding 9: the new searches are one pass each. The NOT FOUND claims remain weak.
- Finding 11: the reviewer says a post of 2026-04-07 lists new controls for resimulation cost in
  Unreal 5.7 and 5.8. I did not confirm that detail; I added only a caveat that the cost may
  have changed.
- Six links redirect to new addresses. They open, so I left them.
- The reviewer could not check, and neither did I: Photon Quantum's docs and prices, the Anvil
  Asset Store page's details, the two Box3D fork repositories' code, and whether R.E.P.O. really
  uses Unity's built-in physics.

## After the crash
Checked on restart: all 32 project files scanned for truncation, NUL bytes and invalid UTF-8
(none flagged); `git fsck` clean; the gate check GREEN with the same lock code as before the
crash, so no locked file changed. The uncommitted documents were complete. The reviewer's saved
link results and page copies were intact and were reused.

## Review findings handled (fix runs only)
Not a fix run.

## Deviations from the spec or plan
1. **How pages were opened.** I fetched each URL directly and read the page text (raw forum
   posts, GitHub API JSON, PDF text): about 170 fetches. One page (the Meta developer blog)
   refused the direct fetch and was read in the built-in browser.
2. **Quotations are short on purpose.** Sources are paraphrased with brief quoted phrases and a
   link, not reproduced at length.
3. **Where things were put.** The five developer questions are at the end of DECISIONS.md. The
   PREWORK re-check is section 18 of RESEARCH.md. No folders were added.
4. **One file was added that the layout does not list:** `docs/research/check_formulas.py`, the
   formula check script, because the reviewer rightly asked that it be kept. It is plain
   Python, not engine code. Delete or move it if you prefer; say where such scripts should live.
5. **README.md was not changed.** Its own rule says "What exists today" lists only work that
   passed its phase gate. Phase 0 is not approved yet.
6. **I read your machine's hardware and installed Unity and Unreal versions** with system
   queries so that you only had to confirm them. I also looked inside the Unity 6000.3.9f1
   install folder to confirm that the physics backend header exists there.

## BLOCKED
None.

## Proposed change to a locked config file (your decision)
File: `tools/gate/core-clippy.toml` (locked; I did not touch it).
- Rust's documentation marks 33 `f32` methods as "Unspecified precision" (not the same on every
  platform or Rust version). The file bans 12 of them for `f32` and 6 for `f64`.
- Not banned today, for `f32`: `to_degrees to_radians abs_sub acosh asinh atanh cbrt cosh erf
  erfc exp2 exp_m1 gamma hypot ln_1p ln_gamma log log10 log2 sinh tanh` (21). Four of these
  (`gamma ln_gamma erf erfc`) are unstable-only today and `abs_sub` is deprecated.
- Not banned today, for `f64`: everything except `sin cos atan2 acos powf powi`.
- Also documented as non-deterministic: `min`, `max` and `clamp` may return either `+0.0` or
  `-0.0` when both are candidates.
- Proposed: ban all 33 for both types; ban `min`, `max`, `clamp` and `mul_add` for both types in
  the core, with replacements in the deterministic math module (`mul_add` is exact, but gives a
  different result from a separate multiply and add, so the core must use one form only).
- Why it matters: `hypot`, `to_radians`, `powi`, `min` and `max` are easy to reach for and would
  pass the current lint while breaking cross-platform equality.
- Source: https://doc.rust-lang.org/std/primitive.f32.html (opened 2026-12-01).

## Known limits
- Nothing was reproduced in code. Every speed number in the documents is someone else's.
- No outside engine was run. The desk check of their APIs is not a test.
- Not opened, or opened without readable text: Dirk Gregorius's 2013 SAT slides (404); NVIDIA's
  Omniverse articulation guide (403); Epic's Chaos Mover page and Chrome's feature-status page
  (script-only pages); Photon Quantum's price list.
- Not checked: Unity Physics (DOTS) cross-platform determinism and license; PhysX 5 determinism
  options; today's status of WebGPU multi-draw indirect; whether Unreal's unit is centimeters
  (the page I opened did not say).
- Two PREWORK tests were not repeated: the `extern "C"` panic test (Rust is not installed here;
  the behavior is confirmed by Rust's release notes) and the hard-coded-value gate test.
- No statement was found from the PEAK, Lethal Company or Content Warning developers about
  physics or netcode. Two searches only.
- Forum evidence is thin by nature: most problems rest on one to three posts.
- Papers in RESEARCH.md section 15 were read at abstract level only.
- That R.E.P.O. and Roadside Research run on Unity's built-in physics is an inference.

## Benchmarks
NOT RUN. This is a documents phase; there is no engine code to measure.

## Scenes to open
None in this phase.

## What I am least sure about
1. Whether anything is left of differentiators 2 and 3 once other engines are actually run. I
   expect not much. BC-32 would settle it in days.
2. Whether the network lab is really unoccupied ground. Neighbors exist; the searches were thin.
3. How much real demand exists for replacing Unity's physics in co-op games. The evidence is a
   handful of forum posts on each side. The five questions are the cheapest way to find out.
4. The Unity backend API. Staff posts and one community project describe it; I read only the
   top of the header. Phase 5 may find more blockers.
5. Whether sub-stepped solving fits inside a rollback budget (RESEARCH.md sections 6 and 11).

## Questions for the user
1. D-001: do you accept CHANGE as worded (stop as a product; continue as a learning and resume
   engine plus a public lab)? Or STOP, or build the toolkit and lab on an existing engine?
2. D-002: do you accept the three candidates with their current status and disproof conditions?
3. BC-32 to BC-34: do you want the kill tests on other engines, a first lab on an outside
   engine, and the developer answers, before more engine phases? These change ROADMAP.md.
4. Other BRIEF_CHANGES.md proposals: which do you accept? BC-01 to BC-04 are the ones that make
   the brief wrong today.
5. The clippy list change above: accept, change or reject?
6. Will you install Unity 6000.6.3f1 or newer for the phase 5 backend spike, or limit the spike
   to 6000.3 with a likely "cannot select backend" result?
7. Please confirm D-003 (machine, Unity 6000.3, platforms) as recorded.
8. `docs/research/check_formulas.py`: keep it there, move it or delete it?
9. BC-30: keep or cut rolling resistance, "broadcast radius" and denting, which trace to no
   problem?

## Plain-language explanation
The main idea of this phase: before building anything, check whether the thing you plan to build
is needed and whether someone already built it.

What I found: a physics engine does three jobs. It finds what touches, it works out how things
push on each other, and it moves them. Almost every special feature in the brief (same result on
every computer, saving and reloading the world for online play, fast objects not passing through
walls, a Unity package) has been built by others, several of them in the last six months. Most
of the problems co-op developers describe in public are not in those three jobs at all: they
come from the network layer deciding which computer is in charge, or from game code that runs
once per drawn frame, not once per physics tick.

Even the three things I first thought were open turned out weaker when an independent reviewer
checked other engines' manuals: they already let you correct an object without waking it, and
they already have the joint needed to carry things. What is left is narrow: nobody seems to
publish measured, repeatable numbers for how carried objects, ropes and ragdolls behave on
different 3D engines when the connection is bad. That is a measuring tool, not an engine.

So the honest summary is: as a product to replace what studios use, the evidence says stop. As
an engine you build to understand every part, with a public measuring lab beside it, the project
still makes sense, as long as it stops claiming to do things no one else does.

Three questions to check your understanding:
1. Two players carry a sofa and it jitters for the player who is not the host. Is that most
   likely a physics-engine problem, a netcode problem or a game-code problem, and why?
2. The brief aims for 1,000 moving bodies in 8 ms per tick. Why does that rule out rollback for
   that scene, and what would the tick time have to be for 10 re-played ticks to fit in a
   16.7 ms frame?
3. Rust's `f32::sin` can give a slightly different last digit on two computers. Why does one
   different digit matter to a pile of 1,000 boxes, and which five operations are safe?

(Answers: 1. Netcode: the host is in charge and the other player sees late corrections; an
engine can only make prediction cheaper. 2. Ten old ticks plus one new one is 11 x 8 = 88 ms;
it needs about 1.5 ms per tick or less, before counting save and restore. 3. Contacts amplify
tiny differences until objects end up in different places; add, subtract, multiply, divide and
square root are exactly specified.)

## Evidence: commands and real output
1. Gate check, run after the last edit to the research documents:
```
> python tools/gate/gate.py check --phase 0 --type docs
exit code: 0

VERDICT: GREEN
Lock code: 3e932715ef82
```
The same verdict and lock code were printed before the crash and directly after restart.

2. Formula checks: `python -I docs/research/check_formulas.py`. Full output is in
`docs/research/RESEARCH.md` section 17 (all checks agree with the closed forms).

3. File integrity after the crash:
```
> git fsck --no-dangling
(no output: no errors)
> scan of every tracked and new file for missing files, empty files, NUL bytes, invalid UTF-8
files scanned 32 flagged 0
```

4. Links: the reviewer requested all 91 URLs in the five documents; none is dead. Three needed
a retry or browser-like headers (the Meta blog, and two GitHub pages that answered 503 once).

5. The guard hook fired once, on a false alarm. While writing this section through a shell
command, the command's text contained the gate script's name next to the name of the
user-only reporting subcommand, and the guard blocked the whole command:
```
BLOCKED by guard: 'lock', 'unlock' and 'report' are run only by the user. Use 'gate.py check'.
```
I did not run, or try to run, any of those three subcommands at any point. I then wrote this
section with the file edit tool. It shows the guard works on this machine inside Claude Code,
at least for that rule.

NOT RUN: `cargo` commands (no Rust code exists and Rust is not installed); the gate's reporting
subcommand (yours to run); any outside physics engine.
````

## 9. My observations (fill in before uploading)

- Scenes I opened: none, because it's a docs phase
- What looked or felt wrong: nothing
- Can I explain this phase's main idea in my own words?: not yet
