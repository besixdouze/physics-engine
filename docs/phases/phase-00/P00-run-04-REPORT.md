# P00 run 04: DOCS report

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

- Time: 2026-12-01T23:50:34-04:00
- System: Windows-11-10.0.26200-SP0
- Tools: rustc: not available; cargo: not available; Python 3.15.2
- Commit: 5ca752f1737cef6a487d737cda82a016415771b6 (branch main)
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
?? docs/phases/phase-00/P00-run-03-DIFF.md
?? docs/phases/phase-00/P00-run-03-REPORT.md
?? docs/phases/phase-00/P00-run-03-REVIEW.md
?? docs/phases/phase-00/P00-run-03-evidence.json
```

Diff summary against the comparison point:
```
 .claude/settings.json           |   2 +-
 docs/DECISIONS.md               | 401 ++++++++++++++++++++
 docs/STATUS.md                  |  54 ++-
 docs/phases/phase-00/NOTES.md   | 455 ++++++++++++++++++++++
 docs/research/BRIEF_CHANGES.md  | 398 ++++++++++++++++++++
 docs/research/COMPARISON.md     | 566 ++++++++++++++++++++++++++++
 docs/research/PROBLEMS.md       | 494 ++++++++++++++++++++----
 docs/research/RESEARCH.md       | 810 ++++++++++++++++++++++++++++++++++++++++
 docs/research/check_formulas.py | 337 +++++++++++++++++
 tools/gate/protected.lock.json  |  17 +
 10 files changed, 3462 insertions(+), 72 deletions(-)
```

## 6. Full text of new or changed acceptance tests and specs

None.

## 7. Command output (excerpts; full logs are in this phase's logs folder)

## 8. Agent notes (CLAIMS, not checked by the script)

````markdown
# Phase 00 notes (written by Claude Code; rewritten every run)

- Run type: fix, for `docs/phases/phase-00/P00-run-03-REVIEW.md` (items F1 to F10 of its section 8)
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`). The effort setting
  is not visible to me.
- Date: 2026-12-01, evening. The notes of the first run (docs run 01) are kept in section 8 of
  the run 03 report.

## Result in three lines
1. All ten fix items are handled. Then the fix run's own second review (F10) found 15 more
   things, two of them serious. I checked each against its source and corrected them. **Those
   last corrections have not been reviewed by anyone.**
2. The recommendation in D-001 is still **CHANGE**. Its product verdict now reads "not shown",
   split into three statements. The evidence against a product claim got stronger during this
   run: Photon ships a playable sample game of exactly this genre. D-002 candidate 1 (the lab)
   went from "stands, narrowly" to "weakened".
3. Your decisions are recorded (D-003, D-004, D-005). Two of them change locked files. I did not
   touch those files; the exact text is ready for you to apply.

## Gate criteria and evidence
| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G0.1 Every source in PROBLEMS.md re-opened and labeled; unsourced items resolved or kept marked | `docs/research/PROBLEMS.md`. Fix run: P18 and P19 dates corrected; "Evidence against" items 4 and 10 qualified, items 10 and 11 added; search log extended | MET. The Steam patch notes (P02, P16, P22) would not render for me; the second reviewer read them through Steam's news data and confirmed them |
| G0.2 COMPARISON.md uses primary sources and covers every engine and package in BRIEF section 4 | `docs/research/COMPARISON.md` sections 2 to 5a. Fix run: Photon Quantum from its own manual, including its Friendslop sample; Physics Arena corrected | MET. Gaps listed in its section 6 |
| G0.3 At most three differentiators, each with a measurable test and a disproof | `docs/DECISIONS.md` D-002. Fix run: the facts under candidates 1 and 3 corrected, status of 1 changed | MET in form. In substance: two weakened, one expected to fall. Thresholds are still [PROPOSED] |
| G0.4 Go, change or stop recommendation in DECISIONS.md | D-001: CHANGE, reworded | MET (awaiting your decision) |
| G0.5 Five short questions for co-op developers | End of `docs/DECISIONS.md`; you will post them | MET |
| G0.6 Brief challenged: every formula rederived; changes in BRIEF_CHANGES.md | `docs/research/BRIEF_CHANGES.md`; `docs/research/check_formulas.py`; RESEARCH.md section 17. Fix run: tunneling check added, BC-02 and BC-07 wording corrected, BC-35 added | MET |
| G0.7 Every claim and link in PREWORK.md re-opened, then confirmed, corrected or marked unverified | RESEARCH.md section 18 (not changed in the fix run) | MET; two earlier tests could not be re-run |
| E1 Outside gate report has no RED | You run the report | NOT RUN (yours to run). My `check`: see "Evidence" |
| E3 Each criterion maps to a document section | This table | MET |
| E8 Known limits written down; README matches what exists | "Known limits" below; README unchanged, it lists no capability | MET |
| E10 I can explain the main idea | "Plain-language explanation" below | NOT MET by your own note in the run 03 report; for you to judge again |

## Review findings handled (fix runs only)
"Location" means where the source says it. I give locations and my own words, not long quotes.
Every page named was read in full in the built-in browser, top to bottom, with no keyword filter,
unless a line says "looked up".

| Finding | What was done | Evidence |
|---|---|---|
| **F1 Physics Arena** described as three engines, speed only | Corrected COMPARISON.md section 1 item 3, section 2 ("Physics Arena"), section 3 (row "Cross-engine comparison that anyone can re-run"), section 5a, and DECISIONS.md D-002 item 1. After the second review: the wording about pass and fail counts narrowed | Its README: under "Arguments", the list of engine IDs in the default release set has 11 names; the `--verify` row says it collects and assesses physical quality and is on by default; "Latest Release results" (October 5, 2026) gives pass and failure counts for two of four result sets; "Current public case slugs" lists 7 scenes. Nothing in the README mentions a network. GitHub API: license field empty, 12 stars, created 2026-07-02, pushed 2026-10-05 |
| **F2 Colyseus playground** called closed source | Corrected COMPARISON.md section 5a and section 3 (row "Public network lab"), and D-002 item 1. Opened the public repository. After the second review: probes and install limit corrected | Colyseus netcode page, section "Runnable reference": its last sentence says the source is on GitHub and links to `colyseus/prediction-playground`. The sponsors-only sentence stands under "Premium demos". Rapier appears only as an example engine in the table of primitives. Repository (GitHub API): public, MIT, created 2026-07-13, 2 stars. `scripts/probe-reconcile.mjs`: runs at 200 ms simulated latency and prints the correction count and the largest correction. `package.json`: depends on published 0.18 packages |
| **F3 Candidate 1** restated with the same standard as 2 and 3 | D-002 item 1: status "weakened", with the reason, a one-sentence statement of what is still not found (rewritten after the second review), and corrected neighbors. Eight new searches logged in PROBLEMS.md, with pages opened and pages not opened | Still not found after ten searches aimed at it: anyone who publishes repeatable correction measurements for a physics engine under simulated latency, jitter and loss. Neighbors read: js-headless-physics-benchmarks, unity-netcode-benchmark, a Jolt rollback showcase, Lightyear (COMPARISON.md section 5a) |
| **F4 D-001** wording went past the evidence | (a) Three statements, each with its kind of evidence. (b) "the evidence says STOP" replaced by "NOT SHOWN". (c) A "Reasons for" list next to the reasons against. (d) The 12 of 24 count marked as my own sorting, with the 8, 7, 9 alternative and "not a sample"; same note in PROBLEMS.md and COMPARISON.md section 5. (e) Maturity and kind for each competitor in the rejection of GO. A paragraph "After the fix run" says why the recommendation stays CHANGE. After the second review: statement 2 changed from "leans against" back to "unknown", and the "Reasons for" list trimmed | DECISIONS.md D-001. Origin of the old wording: the first run's reviewer report, finding 3, under "My view" (extracted from the session log during the review of run 03) |
| **F5 Photon Quantum** assessed from one release post | Read the Quantum 3 intro, the manual pages for joints, CCD, shape configuration and collider and body components, and the pricing page. After the second review: also the Friendslop sample's overview and architecture pages. COMPARISON.md sections 1, 2, 3, 5, 5a and 6 | Intro page: a deterministic ECS framework; game simulation written in its own ECS in C#; server part on Photon's servers. Collider page, "Supported shapes for dynamics": sphere, box, capsule, compound in 3D. Joints page: hinge, spring, distance, 3D character joint. CCD page, "Known Limitations". Pricing page: plans by concurrent users. Friendslop overview, "Features"; architecture page, "Grab and Kick" (one holder per loose prop) and "Physics Joints" |
| **F6 Numbers** without their conditions | unified-box3d: marked "awake or asleep not stated" in COMPARISON.md section 2 and RESEARCH.md sections 9 and 11; the "30 times slower" conclusion softened to a conditional. box3d-unity: conditions added in COMPARISON.md section 2 and RESEARCH.md section 9. "Contradicts": reworded in BRIEF_CHANGES.md (BC-02; section 6 item 1) and RESEARCH.md section 11 | unified-box3d README, "Performance": the rollback table is introduced with the scene described as boxes stacked on a ground, one or four workers, nothing about sleep. box3d-unity README, "Performance": the line above the table gives editor, same machine, 4 sub-steps against PhysX defaults; the column header gives 16 workers; the fourth row has PhysX ahead |
| **F7 Tunneling** speed was the optimistic one | RESEARCH.md section 7 rewritten with both speeds. New function `wall_wrong_side` in `docs/research/check_formulas.py`; output in RESEARCH.md section 17 | The simulation agrees with `(r + w/2) x Hz` for leaving by the far side and `(w + 2r) x Hz` for a complete miss: worst relative difference 7.3e-12 and 3.6e-12 over 30 random cases. Example: 3.60 m/s and 7.20 m/s. All other output lines unchanged (see "Evidence") |
| **F8 Forum dates** were edit dates | Read the posting date of every quoted Unity, Unreal and Roblox forum post from the forums' own data. Three were wrong and are corrected: COMPARISON.md section 4 and BRIEF_CHANGES.md BC-01 (staff post, 2026-09-15, not 09-17); PROBLEMS.md P18 (2025-05-02, not 05-07); PROBLEMS.md P19 (thread opened 2025-11-14, not 2025-12-19) | Table "Forum posting dates" below. **The review's second half of F8 was wrong**, and so was my first fix: the "fixed in" post is a direct reply to a post that describes the load-order problem, so the link to the selection bug is direct (see second review, finding 4) |
| **F9 Small things** | Jolt: **no change; the review's doubt was wrong.** box3d-unity: table row and notes reworded. Rapier C bindings: reworded. BC-07: sentence corrected | Jolt, GitHub API releases: v5.7.0 published 2026-11-14, as the document said. box3d-unity, GitHub API: no releases; newest tag v0.8.4; README says 0.8.x; ropes only in a contributor credit. Rapier C README: one sentence says the generated reference covers snapshots |
| **F10 Second review** | A fresh-context reviewer checked the changed text only. Its findings are below in full, with what I did about each | "Second review" below |

### Forum posting dates (F8)
Read from each forum's own data on 2026-12-01. "Edited" is the last-edit time, which is what the
forums' raw text shows and what the first run used.

| Where it is cited | Post | Posted | Edited | In the documents before |
|---|---|---|---|---|
| PROBLEMS P18; RESEARCH 3 | Unity status thread, post 1 (staff) | 2025-05-02 | 2025-05-07 | 2025-05-07, wrong |
| BRIEF_CHANGES BC-22 | same thread, post 5 | 2025-05-05 | same day | right |
| PROBLEMS P24 | same thread, post 26 | 2026-03-05 | same day | right |
| COMPARISON 2 and 4 | same thread, post 29 (staff, Havok) | 2026-07-09 | same day | right |
| COMPARISON 4 | same thread, post 33 (the question post 36 answers) | 2026-08-21 | same day | not cited before |
| COMPARISON 4; BC-01 | same thread, post 36 (staff, "fixed in") | 2026-09-15 | 2026-09-17 | 2026-09-17, wrong |
| PROBLEMS P21 | same thread, posts 42 and 43 | 2026-10-21 | same day | right |
| COMPARISON 4 | same thread, last post (45) | 2026-11-24 | same day | right |
| PROBLEMS P21; COMPARISON 5 | "Unity NEEDS Box3D", post 3 | 2026-07-08 | same day | right |
| COMPARISON 4 | same thread, posts 7 and 9 (staff) | 2026-07-09 | same day | no date given before |
| COMPARISON 2 | same thread, post 2 | 2026-07-08 | same day | "July 2026", right |
| COMPARISON 4 | backend selection bug thread, post 1 | 2026-10-05 | 2026-10-09 | "2026-10", right |
| COMPARISON 2 | box3d-unity thread, post 15 | 2026-08-04 | same day | "August 2026", right |
| PROBLEMS P06 | FishNet thread, posts 1 and 2 | 2026-07-05, 2026-07-06 | same days | right |
| PROBLEMS P19 | Unity moving platform thread, post 1 | 2024-12-29 | same day | right |
| PROBLEMS P03 | Unreal carry thread, post 1 | 2026-01-05 | same day | right |
| PROBLEMS P04 | Unreal grab thread, post 1 | 2026-06-01 | same day | right |
| PROBLEMS P05 | Unreal constraint thread, post 2 | 2026-01-13 | same day | right |
| PROBLEMS P15 | Unreal rope thread, post 1 | 2025-07-20 | same day | right |
| PROBLEMS P19 | Unreal moving platform fix thread, post 1 | 2026-02-17 | same day | right |
| PROBLEMS P19 | Unreal moving base thread, posts 1 to 5 | 2025-11-14 to 2025-11-19 | all 2025-12-19 | 2025-12-19, wrong |
| PROBLEMS P15 | Roblox rope thread, post 1 | 2021-10-03 | same day | "2021", right |

The same data confirms the "Staff" title on the Unity staff posts, which the review could not see.

## Second review (F10)
A reviewer with none of this session's context read the changed text, opened the sources itself
and edited nothing. Its summary: most corrections check out; the corrected text still
understated the lab's nearest neighbors in three places and missed one directly relevant Photon
page; D-001's "leans against" went past its source; none of this flips CHANGE.

Its findings, in its own order and close to its own words, then what I did. I checked every one
against the source myself before changing anything. **All 15 were real.**

**1. HIGH. Photon's "Quantum Friendslop" sample is missing from the Quantum assessment.**
Quantum's docs include a downloadable, browser-playable game sample for exactly the brief's
genre. The fix-run text says the Quantum pages were read in full, yet it does not mention the
sample and does not list game samples under "Not read". The overview (last updated 2026-11-20)
describes a physics-heavy co-op game for up to 6 players with grab, carry and throw of props and
knocked-down characters, deterministic ragdolls draggable by any limb, stacked objects and joint
props. The architecture page has a Grab system, a rope bridge on spring joints and a wrecking
ball on a chain. The entry sits under "Game Samples" in the left navigation of every Quantum
page the fix run cites. What it does not show: the sample lets only one player hold a loose
prop, so it does not refute "multi-grabber carry of one object not found". Nothing was run.
- What I did: read the overview and the architecture page in full; both say what the reviewer
  reports. Added the sample to COMPARISON.md sections 1 (item 5), 2, 3 (row "1 to 4 grabbers"),
  5 ("Against"), 5a (carry bullet) and 6; to DECISIONS.md D-001 (statement 1, the GO list, the
  reasons against) and D-002 item 3; to PROBLEMS.md "Evidence against" item 11; and a note in
  BRIEF_CHANGES.md BC-03. The other game samples are now listed as not read.

**2. HIGH. Three neighbors of the lab are still described as further away than they are.**
- Lightyear was described from its README only. Its repository has a carry demo on Avian 3D
  (`examples/timeline_switch`), gives every example client a simulated link, and defines that
  preset as 100 ms latency, 15 ms jitter and 2% loss. So an open project (1,243 stars) already
  puts a real 3D engine under simulated latency, jitter and loss in a carry scene. It publishes
  no numbers. Fix-run search 5 named the link conditioner, but the write-up dropped it.
- The Colyseus probes were described as "pass or fail, not measured correction sizes". One
  probe script runs at 200 ms simulated latency, reads the drift average, the correction count
  and the largest correction, and prints them beside each check. No results table is published.
- The Colyseus install limit is stale: `package.json` depends on published 0.18 packages, and
  the netcode page links a live playground. The reviewer did not run the install.
- Effect: what is left is published, repeatable correction measurements, across several
  engines, for engines Unity developers use. "Weakened" is justified and, if anything, generous.
  Do not call F1 to F3 "fixed" or BC-33 "ready" until this is in.
- What I did: read the carry demo's README and `Cargo.toml` in full; looked up the preset in
  `crates/io/link/src/conditioner.rs` (the "average" preset: 100 ms, 15 ms, 2% loss; `half()`
  divides them by two) and its use at line 212 of `examples/common/src/cli.rs`; read
  `probe-reconcile.mjs` and `package.json` in full. All as reported. Corrected COMPARISON.md
  sections 1 (item 3), 3 (row "Public network lab"), 5a and 6; DECISIONS.md D-002 item 1 (status
  line, the sentence, the neighbor list) and D-005; the BRIEF_CHANGES.md header and a note
  under BC-33.

**3. MEDIUM. D-001 statement 2 ("leans against") and its justification go past the source.**
The text said LEGO Voyagers is direct evidence that a team "did not want determinism". The
interview is weaker and narrower: the programmer says "We didn't chase perfect determinism"
(Unity blog, 2026-02-26); the advice is conditional; online play was added when the game was
essentially finished, so engine choice was never open; and for fast cases they switched to
fixed trajectories because plain physics was unreliable. The statements are about how much sync
a casual game needs, not about adopting an engine. The Epic tutorial author's remark says
resimulation is overkill "at the moment" and ties that to its dedicated-server design; the
documents dropped the qualifier. "Stayed on Unity's physics and solved their problems" implies a
considered choice and a solved problem; neither is sourced.
- What I did: I had read the interview in full and the reviewer's reading is the accurate one.
  Statement 2 is now "Demand: unknown" and lists what each account says and no more. The
  "After the fix run" paragraph says plainly that my first draft over-read the interview.
  PROBLEMS.md "Evidence against" items 4 and 10, and COMPARISON.md sections 5 and 5a, carry the
  qualifiers.

**4. MEDIUM. The "post does not name the bug" correction is over-hedged, and BC-21 contradicts
BC-01.** Post 36 is a reply to post 33 (2026-08-21), which asks how to load a custom backend
before the editor applies the selected backend. Post 36 answers that this is fixed in the three
versions, then explains the load order. The link is strong, not a loose inference.
- What I did: read posts 33 to 36 from the forum's own data: post 36 is marked as a reply to
  post 33, and both say what the reviewer reports. Reworded COMPARISON.md section 4 and
  BRIEF_CHANGES.md BC-01. BC-21 already stated the link as fact and now agrees with them. This
  also means item F8 of the run 03 review was wrong on this point.

**5. MEDIUM. Leftovers that contradict the corrections.** BC-33 still called the lab the one
differentiator that survives; BC-02 was still filed as a contradiction; BC-03 still said Rapier
ships C bindings "with snapshots" as fact; COMPARISON.md section 5 still gave "12 of 24" without
the caveat; D-002's "Why these three" no longer fit item 1.
- What I did: added a correction under BC-33; a priority note in BC-02 and section 6; reworded
  BC-03; added the caveat in COMPARISON.md section 5; rewrote "Why these three".

**6. MEDIUM. The search counts do not add up.** Two of the first run's three later searches
were aimed at the lab and one at a carry package; the fix run added eight aimed at the lab. So
the lab has ten, not eleven, and the carry package has one, not two.
- What I did: checked the search log; the reviewer is right. Changed "eleven" to "ten" in
  COMPARISON.md (sections 1, 3, 5a) and DECISIONS.md D-002 (twice), corrected the carry count in
  COMPARISON.md 5a and D-002 item 3, and explained the correction in the PROBLEMS.md search log.

**7. MEDIUM. "Reasons for" leans optimistic in places.** Havok Physics for Unity is an ECS
package, so its withdrawal removes nothing a GameObject project could use. The gap bullet
omitted Jolt, which has save and restore with limits and community Unity bindings. "box3d-unity
waits for a snapshot API upstream" is an inference. "Nobody publishes re-runnable network
measurements" is a reason for the lab, not the engine. The R.E.P.O. grab fix is used as a reason
for, while PROBLEMS.md P02 sorts it as game code.
- What I did: opened the Havok Physics for Unity manual page; it says the package is for
  Unity's ECS and builds on Unity Physics. Rewrote the Havok item as weak, added Jolt, labeled
  the gap bullet as inference, removed the measurements item from the list, and took the
  R.E.P.O. grab bugs out of it (DECISIONS.md D-001; COMPARISON.md section 5 "For").

**8. LOW. Physics Arena is slightly over-corrected.** Pass and fail counts are given for two
result sets; the default scene was published with verification off, and in the verified pyramid
run most repeats were skipped.
- What I did: matches the README I read. Reworded in COMPARISON.md section 2.

**9. LOW. Quantum "narrower in two places" is not like for like.** Counting a documented CCD
limit against Quantum is unfair: every engine documents one.
- What I did: now "speculative CCD only", with a sentence saying why the earlier wording was
  unfair (COMPARISON.md section 2).

**10. LOW. RESEARCH.md section 11, the parenthetical about the 38%.** It said the 38% depends on
awake or asleep less than the 240 µs does. It does not: the copying overhead is fixed, so its
share falls as stepping time rises.
- What I did: corrected.

**11. LOW. RESEARCH.md section 7 wording.** The factor of two is exact for every radius and
thickness. "No tick sees an overlap" and "still ends up behind it" should say "can": at 5 m/s in
the example about 28% of start positions do.
- What I did: corrected; I re-did the 28% (0.0233 m of 0.0833 m).

**12. LOW. BC-02 arithmetic wording.** "10 re-played ticks fit in 5.5 ms" counts the new tick;
"cannot roll back" is slightly strong, since one tick back is 16 ms of a 16.7 ms frame.
- What I did: corrected both in BRIEF_CHANGES.md BC-02.

**13. LOW. D-001 "After the fix run", fourth reason.** "Tests now scheduled" and "settle the
product question" run ahead of the facts: BC-32 is accepted but not in the locked roadmap, and
the kill tests can only remove candidates 2 and 3 or leave them alive.
- What I did: reworded, and added what the two tests can and cannot do.

**14. LOW. "Two more cross-engine speed benchmarks".** One of the two compares netcode
libraries, not physics engines, and "no physics scenes" is an inference from its README.
- What I did: corrected in COMPARISON.md sections 1 and 5a and in D-002.

**15. LOW. D-004 and D-005 scope.** Neither claims a locked file was changed. D-005 places G2.7
"under Phase 2" while BC-32 offered two places. D-005's "they are fixed, ready" was the author
grading its own fix. The reviewer cannot confirm, from the repository, that the user's
acceptance covered `mul_add`, the full `f64` list and `allow-invalid`, or the quoted approvals.
- What I did: D-005 now says the placement is yours and carries the caveat. D-004 now says that
  the list you accepted is the one in the first run's notes (which includes `mul_add` and both
  types) and that `allow-invalid` is my addition. Your approvals were given in the chat request
  for this run; they are quoted in D-003 to D-005 for you to confirm.

**What the second reviewer checked and found correct** (condensed): Physics Arena (11 engines,
verify option, seven scenes, no network, license, dates); Colyseus (public MIT source, the
sponsors-only sentence, twelve labs, probes, Rapier as an example only); every statement in the
new Photon Quantum section, including all five prices; the LEGO Voyagers facts; unified-box3d's
numbers and that awake or asleep is not stated; box3d-unity's status, tag, benchmark conditions
and rope wording; the Rapier C README; Klotho; the other neighbors; every forum date in the
table above that it sampled; the R.E.P.O. patch notes for v0.5.3, v0.5.2 and v0.4.0 (through
Steam's news data); Jolt v5.7.0 and Box3D v0.1.0; the Clippy field and all 74 entries of BC-35
against Rust's `f32` and `f64` pages; its own derivation of both tunneling speeds, that
`wall_wrong_side` does not assume its answer, and that the script output matches RESEARCH.md
section 17 line for line; BC-07; that "NOT SHOWN" and the three-way split are supported, that
the account of where "STOP" came from matches the run 03 report, and that CHANGE still follows;
that "weakened" is justified.

**What it could not check** (condensed): the Unity forum data directly (its fetch was refused,
so it read those threads through a summarizing tool; I read them directly in the browser);
Rust's pages end to end (parsed by script); the Friendslop architecture page in full (I read it
in full); nothing was built or run; BC-35 was not compiled; your approvals are not in the
repository. Not opened by it: netcode-workbench, the Roblox thread, the two "smaller" items in
COMPARISON.md 5a, the Photon case studies, Fusion docs, Unity Physics and Netcode for Entities
pages, the community backend README, the Quantum 3.1 post, Jolt's `Architecture.md`, Box3D issue
186, and the unchanged rows for PhysX, Avian and Bepu.

### Text changed after the second review (reviewed by nobody)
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
- BRIEF_CHANGES.md: the BC-33 line in the status list; BC-01; BC-02 (two bullets and one phrase);
  BC-03; the note under BC-33; section 6 item 1.
- PROBLEMS.md: "Evidence against" items 4, 10 and 11; the end of the search log.
- RESEARCH.md: three bullets in section 7; one parenthetical in section 11.
- STATUS.md.

## Your decisions, as recorded
- D-003: confirmed.
- D-004: the lint list is accepted. Exact new file text: BRIEF_CHANGES.md BC-35 (74 method
  entries). Not applied. The `allow-invalid` fields are my addition.
- D-005: BC-32 accepted, with the exact line for ROADMAP.md. Not applied. BC-33 on hold; its
  condition (F1 to F3 done) is met, with the caveat above. The five questions: you post them.

## Deviations from the spec or plan
1. **This run happened in the same session that wrote the review.** PROMPTS.md asks for a new
   session for every run. So the one who found the problems also fixed them. The second review
   was the independent check, and it earned its place: it found two serious things I had missed.
2. **Corrections were made after the second review and were not reviewed again.** Section 8 of
   the review asked to finish with a second review. I stopped there on purpose: each further
   round of fixes would again produce unreviewed text. The list above shows exactly what is
   unreviewed.
3. **Things added that F1 to F10 did not list**, because the searches or the second reviewer
   found them and leaving them out would have been one-sided: the Quantum Friendslop sample;
   Klotho; the LEGO Voyagers interview; six more neighbors of the lab.
4. **Three points of the run 03 review were wrong, and one of its sentences was a slip:**
   - Jolt v5.7.0 (2026-11-14) is correct. Nothing changed.
   - box3d-unity 0.8.4 is a real tag. Only the wording changed.
   - The "fixed in" staff post does refer to the load-order bug (second review, finding 4).
   - The review says R.E.P.O. was "still fixing grab and clipping bugs in November 2026". The
     grab fixes are from November 2026 (P02); the clipping fixes are from May 2026 and June 2025
     (P16). The saved review file is yours and I did not edit it.
5. **How pages were read.** In the built-in browser, in full. Nothing was downloaded to disk.
   GitHub repository data and forum post dates were read from those sites' own data pages. Two
   Lightyear source files were looked up for specific lines, not read whole; the documents say
   so.
6. **BC-35 is in BRIEF_CHANGES.md, not here.** CLAUDE.md allows NOTES.md for config proposals,
   but NOTES.md is rewritten every run and the text would be lost.

## BLOCKED
None. Two accepted changes need locked files (`tools/gate/core-clippy.toml`, `docs/ROADMAP.md`).
I did not try to edit them. The exact text is in BRIEF_CHANGES.md BC-35 and DECISIONS.md D-005.

## Known limits
- Nothing was run on any physics engine, and no sample was downloaded. Every statement about
  another engine or tool is from its documentation, README or source text.
- The lint list in BC-35 is NOT TESTED: Rust is not installed on this PC.
- Photon Quantum: eight pages read. Not read: static colliders, character controller,
  performance, settings, queries, the ragdoll set-up page, the 3.1 notes, the other game samples.
- I missed the Friendslop sample although its name was in the menu of every Quantum page I read.
  I did not look through the sample lists of other vendors (Unity, Epic, Photon Fusion) for the
  same kind of thing. That is an open gap in the comparison.
- Klotho: README only. Lightyear: one README, one `Cargo.toml` and two look-ups.
- The eight new searches are in English, one pass each. About twelve results were judged from
  their titles and summaries and not opened (PROBLEMS.md search log).
- The tunneling check is one-dimensional: a ball, a flat slab, no contact memory, no margin.
- Whether the 1,000 boxes in unified-box3d's benchmark were awake is still unknown.
- Still UNVERIFIED from the first run: Unity Physics (DOTS) cross-platform determinism and
  license; that R.E.P.O. and Roadside Research use Unity's built-in physics.
- GitHub issue and discussion dates were not re-checked; the edit-date problem is known only
  for the forums.

## Benchmarks
NOT RUN. This is a documents phase; there is no engine code to measure.

## Scenes to open
None in this phase.

## What I am least sure about
1. What else was missed the way the Friendslop sample was. Two reviews each found things the
   run before them had read past. A third would probably find more.
2. Whether a lab is still worth building. Every part exists; nobody was found publishing the
   measurements. That could mean an opening, or that few people want the numbers. Question 5
   of the developer questions is the cheapest test.
3. How much weight the three shipped games deserve. They are few, vendor-hosted, and none of
   them describes a choice of physics engine.
4. How complete the 3D physics of Quantum and Klotho really is. I read what they say, not what
   they do.
5. Whether Clippy accepts every entry in BC-35.

## Questions for the user
1. D-001: do you accept CHANGE as now worded (as a product: not shown)?
2. D-002: do you accept the three candidates with their new status (two weakened, one expected
   to fall)?
3. BC-33: build a first small lab on an outside engine early, or not? My suggestion: decide
   after the first developer answers and the BC-32 results, because both are cheap and both come
   first anyway. It is your call.
4. BC-32 placement: inside Phase 2, or as a short phase between 2 and 3?
5. BC-34: should the developer answers be a gate item of Phase 1?
6. The other proposals in BRIEF_CHANGES.md: which do you accept? BC-01 to BC-04 are the ones
   that make the brief wrong today.
7. D-004: are the `allow-invalid` fields in BC-35 acceptable, or should those eight entries be
   left out until Phase 2 can test them?
8. Should LEGO Voyagers become a numbered problem (P25), and should Klotho and the Friendslop
   sample get a proper assessment (run the sample, read the remaining Quantum pages)? All three
   were outside this fix run.
9. `docs/research/check_formulas.py`: keep it there, move it or delete it? (Open from run 01.)
10. Unity 6000.6.3f1 for the Phase 5 spike: install it or not? (Open from run 01.)

## Plain-language explanation
The main idea of this phase: before building anything, check whether the thing you plan to build
is needed and whether someone already built it.

What the fix run changed in that picture:
- There are three kinds of claim in these documents, and they are not equally strong. "This page
  says X" was checked well. "Nobody offers X" depends on how hard one looked. "Developers do not
  want X" was never checked, because nobody was asked.
- The first run mixed these up in one place that matters. It wrote "the evidence says stop" when
  the evidence said "nobody has shown a reason to choose this engine". The first is a finding.
  The second is an empty space where a finding would go.
- "Nobody offers X" turned out to be the weak kind every time someone looked harder. The first
  run thought the lab idea was nearly unique. The fix run found an 11-engine comparison tool and
  an open netcode test lab. The second review found an open project that already runs a real 3D
  engine in a carry demo under simulated lag, and a Photon sample game that is the brief's own
  genre: grab, carry, throw, ragdolls, a rope bridge, already networked.
- So what is left? An engine you build to understand every part, with no claim to be unique.
  Two cheap tests that tell you early whether any claim survives: run other engines first, and
  ask developers. And three narrow things nobody was found doing: publishing measured numbers
  for physics under a bad network; showing that a stack stays still when fed rounded network
  states; and letting several players carry one object with tested limits.

Three questions to check your understanding:
1. Why is "no evidence that studios want this" not the same as "evidence that studios do not
   want this"? What would turn one into the other?
2. The planned lab went from "stands" to "weakened" in one evening without any new invention
   appearing in the world. What changed, and what does that tell you about the other "not
   found" lines in these documents?
3. A ball of radius 5 cm meets a wall 2 cm thick at 60 ticks per second. At 5 m/s a simple
   engine "sees" the wall. Why can the ball still end up behind it?

(Answers: 1. The first only says nobody looked or nobody was asked; asking developers, or
finding that an outside engine passes your tests, is what makes it evidence. 2. Only the amount
of looking changed: each harder look found closer neighbors. So every "not found" here means
"not found yet, after a short search", and should be re-checked before anything is built on it.
3. In one tick the ball moves 8.3 cm, so its center can go from in front of the wall to past the
wall's middle; a simple check then pushes it out the nearest way, which is the far side. That
can start at 3.6 m/s, half the 7.2 m/s at which the wall can be missed completely.)

## Evidence: commands and real output
1. Gate check, run after the last edit to the research documents, and once more after this
section was written (same result both times):
```
> python tools/gate/gate.py check --phase 0 --type docs

VERDICT: GREEN
Lock code: 3e932715ef82
gate exit=0
```

2. Formula script, `python -I docs/research/check_formulas.py`: exit 0, run three times in the
fix run with identical output. Compared by file comparison with the output saved before any
change (during the review of run 03): 10 lines differ and nothing else.
```
< [arithmetic] tunneling: radius 0.05 m, wall 0.02 m, 60 Hz -> can skip above (w + 2r) x Hz = 7.2 m/s
< [arithmetic] tunneling: radius 0.05 m, wall 0.02 m, 120 Hz -> can skip above (w + 2r) x Hz = 14.4 m/s
< [arithmetic] tunneling: radius 0.25 m, wall 0.10 m, 60 Hz -> can skip above (w + 2r) x Hz = 36.0 m/s
---
> [arithmetic] tunneling: radius 0.05 m, wall 0.02 m, 60 Hz -> can skip above (w + 2r) x Hz = 7.2 m/s; can leave by the far side above (r + w/2) x Hz = 3.6 m/s
> [arithmetic] tunneling: radius 0.05 m, wall 0.02 m, 120 Hz -> can skip above (w + 2r) x Hz = 14.4 m/s; can leave by the far side above (r + w/2) x Hz = 7.2 m/s
> [arithmetic] tunneling: radius 0.25 m, wall 0.10 m, 60 Hz -> can skip above (w + 2r) x Hz = 36.0 m/s; can leave by the far side above (r + w/2) x Hz = 18.0 m/s
> [independent] wall, plain discrete check, pushed out through the nearest face (30 random cases: radius 0.02-0.5 m, wall 0.01-0.3 m, 30-240 Hz):
>   lowest speed that ends on the FAR side, against (r + w/2) x Hz: worst relative difference 7.3e-12
>   lowest speed that misses the wall completely, against (w + 2r) x Hz: worst relative difference 3.6e-12
>   example: radius 0.05 m, wall 0.02 m, 60 Hz -> far side from 3.60 m/s, complete miss from 7.20 m/s
```
The second reviewer notes that the two "worst relative difference" values are the resolution of
the bisection, so the agreement is exact by construction for this simple model. That is a fair
description of how shallow the check is.

3. Whitespace check:
```
> git diff --check
diff-check exit=0
```

4. What changed, and that no locked file is among it:
```
> git diff --stat
 docs/DECISIONS.md               | 286 ++++++++++++++++++---
 docs/STATUS.md                  |  66 +++--
 docs/phases/phase-00/NOTES.md   | 556 +++++++++++++++++++++++++---------------
 docs/research/BRIEF_CHANGES.md  | 166 +++++++++++-
 docs/research/COMPARISON.md     | 374 +++++++++++++++++++++++----
 docs/research/PROBLEMS.md       |  96 ++++++-
 docs/research/RESEARCH.md       |  75 ++++--
 docs/research/check_formulas.py |  59 ++++-
 8 files changed, 1336 insertions(+), 342 deletions(-)
```
(Counted before this evidence section was filled in, so the NOTES.md numbers are slightly
higher in the commit.) Your run reports and the saved review are untracked files of yours; I
left them out of the commit.

5. Clippy's documentation for `disallowed-methods`, read on 2026-12-01: it lists the fields
`path`, `reason`, `replacement` and `allow-invalid`, and describes the last one as ignoring an
entry whose path does not exist instead of raising an error.

NOT RUN: `cargo` commands (no Rust code exists and Rust is not installed); the lint list in
BC-35; any physics engine, sample or demo; the gate's reporting subcommand (yours to run); a
third review of the text changed after the second review.
````

## 9. My observations (fill in before uploading)

- Scenes I opened: none, docs phase
- What looked or felt wrong: nothing
- Can I explain this phase's main idea in my own words?: skipped
