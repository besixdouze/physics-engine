# P00 run 03: review

Reviewer: Claude (Fable 5.2) inside Claude Code, 2026-12-01. I did not write these documents, but I
am the same model that did, and so was the run's own reviewer. Expect shared blind spots.

## 1. VERDICT: FIX

A small documents-only fix run, then the decisions are yours. The direction of D-001 holds up: drop
the "unique" claims, test other engines early, ask developers. Its wording ("the evidence says
STOP") goes further than the evidence, and the facts under the one differentiator that "stands"
contain two errors.

## 2. What this review rests on

| Kind | What |
|---|---|
| Ran myself | `gate.py check --phase 0 --type docs`: GREEN, lock code 3e932715ef82. `python -I docs/research/check_formulas.py`: output identical to RESEARCH.md section 17. `git log`, `git diff`, `git status`. |
| Re-opened on the web | 33 pages, about 110 statements that D-001 and D-002 lean on. A fetch tool read the pages for me. Three long pages (Jolt Architecture.md, two Photon Fusion pages) came back partly as summaries. |
| Read on this PC | The Phase 0 session's own log and its saved page copies, read only. This is how I know what the run opened and when. |
| Worked by hand | Free fall, sliding sphere, rolling incline, box incline, bounce percentages, head-on formulas, capsule constant, mirror rule, rollback table. All agree with the documents. |
| Not done | No engine was run. About 60 of the 91 links were not re-opened. No paper was opened. The Steam patch notes would not load for me. |

## 3. Script output (report sections 1 to 7)

- Lock code 3e932715ef82 equals the code you wrote down, the outside copy's saved code, and my own
  check run. The gate script matches the locked version and the report was run from outside the project.
- Verdict GREEN, no failures, nothing needing approval. Here it proves one thing: no locked file
  changed. No command applies to a docs phase and there are 0 locked tests, so there are no exit
  codes or test counts to check.
- Warning "NOTES.md has not changed since the last report": explained. Reports 01 (14:08), 02
  (21:23) and 03 (21:25) are three reports of the same commit 00bce6f. They differ only in the
  time, the list of earlier report files, and section 9. The three DIFF files are identical.
  NOTES.md says "run 01" for the same reason.
- The diff lists `.claude/settings.json` and `tools/gate/protected.lock.json`, which the agent's
  notes do not mention. They are your own setup commits (6b167f0 at 12:36, a97cc4d at 12:40;
  PROMPTS.md Part 1, steps 5 and 6), made before the Phase 0 session started at 12:46. The
  settings change is `python3` to `python` and nothing else.
- Working tree: only the nine untracked report files. Tracked documents equal commit 00bce6f.
- Session settings matched PROMPTS.md Part 3: Fable 5.2 at xhigh.

## 4. Gate criteria

| Item | Status | Evidence |
|---|---|---|
| G0.1 | MET | Strength labels present; U1 to U6 became P15 to P20; the run saved 168 page copies. My spot check matched the quotes in P01, P06, P08, P10, P11, P12, P14, P18, P21, P23, P24. Not checked by me: the patch notes in P02, P16, P22. |
| G0.2 | MET, with two gaps | Every engine in BRIEF section 4 has a primary source. Photon Quantum is thin (finding 5). Physics Arena is misdescribed (finding 1). |
| G0.3 | MET in form | Three candidates, each with a test and a disproof. The facts under candidate 1 need the fix (finding 1). Thresholds are the agent's own proposals. |
| G0.4 | MET | D-001, pending you. Wording: section 6. |
| G0.5 | MET | Five neutral questions. Not posted yet. |
| G0.6 | MET | BRIEF_CHANGES section 1 and BC-01 to BC-34. I re-ran the script and reworked the formulas. One optimistic number: finding 7. |
| G0.7 | MET | RESEARCH section 18 has a row for every PREWORK claim; two tests declared NOT RE-RUN. |
| E1 | MET | No RED. The one warning is explained in section 3. |
| E2 | Does not apply | No tests exist yet. |
| E3 | MET | Table in NOTES.md. |
| E4 to E7 | Do not apply | From phase 3, or no hot path. |
| E8 | MET | Known limits are listed. README says there is no engine and lists no capability. |
| E9 | Does not apply | Required from phase 2. The run's own reviewer was real (I read its report), but see finding 3. |
| E10 | NOT MET | Your section 9: "not yet". |
| E11 | Open | Yours. |

## 5. Findings, most serious first

**1. HIGH. Two neighbors of the planned lab are described wrongly, both in the direction that makes
the lab look newer.**
Where: COMPARISON.md section 2 ("Physics Arena"), section 3 row "Cross-engine comparison that anyone
can re-run", section 5a; DECISIONS.md D-002 item 1 "Known neighbors".
- Physics Arena. The documents say it runs Box3D, Jolt and Bepu and measures speed only. Its README
  lists 11 engines (box3d, joltphysics, bepuphysics2, rapier3d, avian3d, unity_physics, physx34,
  nvidia_physx34, nvidia_physx5, unreal_chaos, entasis) and has a verify option, on by default,
  that judges physical behavior and reports passes and failures.
- Colyseus Prediction Playground. The documents say its source is private and call it closed
  source. The page says of the playground: "The source is on GitHub." The sponsors-only sentence
  further down is about the separate premium demos.
- Both facts are in the run's own saved copies (`pages2/physics_arena_readme/text.txt` lines 88
  and 99; `pages2/colyseus_netcode/text.txt` line 442), fetched in the last nine minutes before
  the commit.
- Effect: candidate 1 may still stand, because neither neighbor publishes measurements under
  latency and loss. But the gap is smaller than written: an open latency-slider lab, plus an
  11-engine harness anyone can re-run that already judges physical behavior.

**2. HIGH. D-001 says "the evidence says STOP" where the evidence says "not shown".** See section 6.

**3. MEDIUM. The text you are asked to decide on was never reviewed.**
Where: NOTES.md "Fresh-context review"; the session log.
- Local times from the log: 12:46 session starts; 12:56 your answers arrive; 13:20 the first full
  draft goes to the reviewer; 13:48 the reviewer reports (the crash fell in between); 13:58:46 commit.
- In those last 10 minutes the fix pass rewrote D-001 and D-002, added Unity Physics and section 5a
  to COMPARISON.md, reclassified P06 and P11, ran more searches and opened 13 new pages. Nothing
  checked that text afterwards. Both errors in finding 1 are in it.
- NOTES.md reports the review honestly: 12 findings, none softened or dropped. But the reviewer
  rated G0.1, G0.2 and G0.3 as PARTLY at the time. The "MET" in NOTES.md is the author's own
  judgment of its own fixes.

**4. MEDIUM. "VERIFIED" in this run means "a matching sentence was found", not "the page was studied".**
Where: the session log; the reviewer's own "Could not check" list.
- The run downloaded pages with a script and searched the text with keyword filters, then read the
  matching lines. From your answers to the first full draft took about 25 minutes.
- That method is good at confirming a quote. It is weak at saying what a page does NOT contain and
  at describing a whole project. My spot check agrees: direct quotes were right almost everywhere,
  and the two real errors are whole-page descriptions.
- So treat every NOT FOUND, and every sentence of the form "X only does Y", as unverified. The
  search log is 13 queries, one pass each.

**5. MEDIUM. Photon Quantum is called "the nearest thing to the planned position" and was assessed
from one release post.**
Where: COMPARISON.md sections 2 and 6; NOTES.md G0.2 row.
- Its physics documentation loads. The overview says the engine is cross-platform and
  deterministic, covers 2D, 3D and 2.5D, and links pages for joints, CCD and shapes. Those pages
  were not read.
- Missing: what its 3D physics can and cannot do, and what adopting it costs a developer (for
  example whether game code must be written inside Quantum's own framework; its documentation has
  "Quantum ECS" and "Fixed Point" sections). Without that, "Photon already sells this outcome" is
  not a like-for-like comparison.

**6. MEDIUM. Borrowed speed numbers lost their conditions.**
- unified-box3d, 240 µs per step for 1,000 stacked boxes: its page does not say whether the boxes
  were awake. RESEARCH.md section 9 builds "about 30 times slower" and "cannot be advertised as
  fast" on it. Section 15, row 14 of the same file warns about exactly this trap.
- box3d-unity, 1.84 ms against 6.70 ms: Box3D with 16 worker threads and 4 sub-steps against PhysX
  at its defaults, in the editor. COMPARISON.md section 2 gives the numbers without that.
- NOTES.md line 3 and BC-02 say the 8 ms target "contradicts" rollback. The arithmetic is right
  and the word is too strong. 8 ms is a ceiling. The exact statement is: an engine that only just
  meets it cannot roll back a scene of 1,000 awake bodies.

**7. LOW to MEDIUM. The tunneling speed given is the optimistic one.**
Where: RESEARCH.md sections 7 and 17 ("can skip above (w + 2r) x Hz = 7.2 m/s").
- That is the speed above which a once-per-tick check can miss the wall completely. A body can be
  pushed out of the wrong side well below it: once its center is past the middle of the wall, the
  shortest way out is the far side. For the example that is about (r + w/2) x 60 = 3.6 m/s.
  This is my own derivation for a plain discrete check. It is not from a source and was not run.
- If Phase 1 takes 7.2 m/s as the edge of the "no CCD needed" range, the envelope starts out
  wrong by about a factor of two.

**8. LOW. Evidence that exists only in temp folders.**
The reviewer's full report, its table of 91 link results and all saved page copies are in the
Windows temp folder and the session log. None is in the project. The reviewer itself warns that
the folder can be wiped.

**9. LOW. Small things.**
- Forum dates were taken from the forum's raw text, which shows the last-edit time. The Unity
  staff "fixed in 6000.6.3f1" post is dated 2026-09-17 in the documents and September 15 on the
  page. The thread's first post is 2025-05-07 against May 2. Other forum dates may be off the same way.
- That staff post does not name the bug it says is fixed. Tying it to the backend-selection bug is
  an inference (a fair one: the community backend requires 6000.6.3f1). The bug thread itself was
  opened on 2026-10-05 and has no staff reply.
- Jolt "v5.7.0 (2026-11-14)": not visible on the page I got, and a discussion of 2026-11-28
  refers to v5.6.0. Check the releases page.
- box3d-unity: the README gives 0.8.x, not 0.8.4, and I saw ropes only in a contributor credit.
- Rapier C bindings "snapshot documentation": the README only says its reference covers snapshots.
- BC-07: "sliding needs tan(theta) > mu_k" holds only for a box that starts from rest. A pushed
  box can slide when tan(theta) < mu_k, and then `b/c > tan(theta)` does not cover tipping.
- "12 of 24 problems are netcode or game code" is the author's own sorting of its own list.
  Before the fix pass it was 11, 4 mixed, 9. Four of the 12 (P03, P06, P15, P19) have a stated
  engine part; counted as mixed it is 8, 7, 9. The list is not a sample of what developers suffer from.

**Checked and found right:** every formula; Rust's 33 "unspecified precision" methods and the
`min`, `max`, `clamp` zero rule; the clippy file banning 12 and 6 of them; the Rust 1.81 abort
change; the Fiedler article; "about 170 fetches" (168 saved copies); the D-003 questions were
really asked.

## 6. D-001: is "STOP as a product" supported?

Supported by pages the run opened, and that I re-opened:
- The engine-side features are not unique. Rapier's setters take a wake flag. Jolt's take an
  activation mode. Box3D's README lists cross-platform determinism, recording and replay, large
  piles and continuous collision. Unity Physics describes itself as deterministic and keeps no
  cached state. Quantum 3.1 adds a warm-started solver and synced ragdolls. Netcode for Entities
  re-runs physics for predicted ticks.
- So "no claim of being first or unique" is well supported. So is "run the kill tests first".

Not supported, or weaker than written:
1. "Studios would not adopt it" is the absence of evidence, not evidence. No developer has been
   asked. The five questions are not posted. D-001's own "Why" says demand is unproven and not
   disproven, and then its decision line says the evidence says STOP.
2. The STOP wording did not come from new evidence. It came from the run's reviewer, under the
   heading "My view". Same model, same documents.
3. Nothing was run. Candidates 2 and 3 are undercut by API pages only. The narrowed test 2 (an
   awake stack fed rounded states) is "Unknown" in COMPARISON.md section 3: nobody found has
   tested any engine for it.
4. Unequal standard. A competitor's README line counts as "already exists" (Box3D calls itself
   alpha; unified-box3d has 0 stars and says AI wrote it), while this engine's claims need tests.
   That is fair for "is the idea new?". It is not fair for "is the need already served?".
5. The evidence against the need is vendor marketing: two Photon case studies. The sentence about
   the studio being happy is Photon's own, as the document admits. Studios that failed get no case study.
6. D-001's "Why" lists only reasons against. The reasons for are in COMPARISON.md section 5 and
   did not reach the decision: R.E.P.O. still fixing grab and clipping bugs in November 2026 (P02,
   P16); Photon and Epic both saying re-simulation of built-in physics is expensive; Havok for
   Unity being withdrawn.
7. The lean is not all one way. The engine is judged strictly on desk evidence. The lab is judged
   kindly: its neighbors were understated (finding 1) and its novelty rests on thin searches.

My reading: the honest label is NOT SHOWN, not STOP. The evidence supports this much: no reason to
choose this engine has been demonstrated, the planned reasons fail on paper, and demand is
unknown. The practical recommendation is the same either way, so CHANGE is defensible.

## 7. Claims about other engines to verify yourself

| # | Claim | Used in | Where | My spot check |
|---|---|---|---|---|
| 1 | Rapier setters take a wake flag | D-002 item 2 | rapier.rs, rigid bodies guide | Confirmed |
| 2 | Jolt `SetPositionAndRotation` takes an activation mode | D-002 item 2 | Jolt `BodyInterface` page | Parameter confirmed. What its values do is not on that page |
| 3 | Box3D has `b3Body_SetAwake`; its transform setter has no flag | D-002 item 2 | `box3d.h` | Not checked |
| 4 | Box3D README features; author calls it alpha | D-001 | README, announcement post | Confirmed |
| 5 | Box3D has no public snapshot API; forks add one | D-001 | Box3D issue 134 | Confirmed (two forks, plus unified-box3d) |
| 6 | box3d-unity features and its PhysX benchmark | COMPARISON 2 | its README | Confirmed, with conditions (finding 6) |
| 7 | unified-box3d: rollback purpose, safe loading, 240/58/60 µs | D-001, RESEARCH 9 and 11 | its README | Confirmed. Awake or asleep: not stated |
| 8 | Rapier: determinism feature; C bindings with an ABI check | COMPARISON 2 | determinism page; `bindings/c/README.md` | Confirmed |
| 9 | Jolt: restore fails after bodies are added or removed; removal does not wake neighbors; contacts past the limit fall through | P10, P23, BRIEF 8.1 | `Architecture.md`; contact manager page | Confirmed, but `Architecture.md` reached me as a summary. Read it yourself |
| 10 | Jolt maintainer: unvalidated restore is intended | P11 | Jolt discussion 2265 | Confirmed |
| 11 | Quantum 3.1: warm-started solver, synced ragdolls | D-001 | Photon release post | Confirmed. Physics limits not assessed (finding 5) |
| 12 | R.E.P.O. studio struggled with client physics; was happy with PUN | P01, D-001 | Photon case study | Confirmed. The first is the studio, the second is Photon. No physics engine is named |
| 13 | Fusion: re-simulation is expensive; Unity physics not built for it | P14 | Fusion docs | Confirmed, via a summary |
| 14 | Unity Physics: deterministic, stateless, made for roll back | D-001 | Unity Physics design page | Confirmed. Cross-platform: not on the page |
| 15 | Netcode for Entities: predicted physics, CPU warning | D-001 | its physics page | Confirmed |
| 16 | Unity backend API: no guarantee; fixed in 6000.6.3f1; not selectable on 6000.3 | COMPARISON 4, BC-21 | two Unity forum threads | Confirmed in substance. Dates and the fix-to-bug link: finding 9. The "Staff" badge did not show in my fetch |
| 17 | Community PhysX 5 backend 0.3.0 needs 6000.6.3f1 | BC-01 | lge-ros2 README | Confirmed |
| 18 | Havok for GameObjects is off the roadmap | COMPARISON 2 and 4 | status thread, post 29 | Confirmed |
| 19 | Chaos resimulation: experimental, not optimized, overkill for co-op, no client authority | D-001, P14 | Epic forum tutorial thread | Confirmed (posts of Nov and Dec 2025). That the author works at Epic is not stated |
| 20 | Physics Arena: three engines, speed only | D-002 item 1 | its README | WRONG (finding 1) |
| 21 | Colyseus playground: closed source | D-002 item 1 | docs.colyseus.io/netcode | WRONG (finding 1) |
| 22 | netcode-workbench: open, 2D, dormant since 2021 | D-002 item 1 | its repository | Not checked |
| 23 | R.E.P.O. patch notes: grab strength varied with FPS; clipping fixes | P02, P16, P22 | Steam news | Could not open |
| 24 | Roadside Research shipped on Fusion's physics addon | "Evidence against" 2 | Photon blog | Not checked |
| 25 | Avian, Bepu, PhysX version, Anvil asset, FishNet thread, Unreal threads in P03 to P05, P15, P19 | various | | Not checked |

## 8. Fix run instructions (documents only)

Rules: fix only these items. For each one, first show the source text that proves the problem
(location and a short quote), then change the documents, then show the changed lines. Read each
page in full, without keyword filters, before you describe it. Do not change the recommendation to
please this review: if you still conclude the same after a fix, say so and why.

- **F1. Physics Arena.** Re-open its README. Correct COMPARISON.md sections 1 (item 3), 2, 3 and
  5a and DECISIONS.md D-002 item 1: the engines it runs, that it judges physical behavior, what it
  does not do (network conditions), and its license state.
- **F2. Colyseus.** Correct "private repository" and "closed source". Open the playground's public
  repository; record its license and whether it publishes measurements. Correct "Physics through
  Rapier" to what the page says.
- **F3. Candidate 1.** After F1 and F2, state in one sentence what is still not found, and its
  status. Log every query used. Apply the same standard you applied to candidates 2 and 3.
- **F4. D-001.** (a) Split it into three statements, each labeled with its kind of evidence:
  uniqueness (desk evidence), demand (unknown, nobody asked), kill tests (not run). (b) Replace
  "the evidence says STOP" with wording that says what is shown and what is not. (c) Put the
  reasons for (COMPARISON.md section 5 "For") next to the reasons against. (d) Say that the 12 of
  24 count is your own sorting of your own list, give the count with P03, P06, P15 and P19 as
  mixed, and say the list is not a sample. (e) Next to each competitor named in the rejection of
  GO, give its maturity in a few words.
- **F5. Photon Quantum.** Read its physics pages for joints, CCD and shapes, and the page that
  shows what game code must look like. Add to COMPARISON.md what its 3D physics offers, its stated
  limits, and what adoption requires. If a page will not load, name it.
- **F6. Numbers.** Mark unified-box3d's 240 µs as "awake or asleep not stated" wherever it is
  used, and soften what is built on it. Add the conditions to the box3d-unity benchmark. Replace
  "contradicts" in NOTES.md and BC-02 with the exact statement.
- **F7. Tunneling.** Add the wrong-side case to RESEARCH.md section 7. Check it with an
  [independent] test in `check_formulas.py`: a sphere stepped in discrete ticks against a slab,
  pushed out through the nearest face, over ranges of radius, thickness and tick rate. Report the
  speed at which it first leaves by the far side. If that disagrees with (r + w/2) x Hz, say so.
- **F8. Forum dates.** For each quoted forum post give the posting date as the page shows it. Say
  that the "fixed in" post does not name the bug.
- **F9. Small.** Jolt's latest release from its releases page; box3d-unity version and rope
  wording; Rapier C snapshot wording; the BC-07 sentence.
- **F10. Second review.** Finish with a fresh-context reviewer pass over the changed text only,
  and put its findings in NOTES.md in full.

## 9. What I have not seen

No file is missing: I read STATUS.md, README.md, PROMPTS.md, GUARDRAILS.md, `core-clippy.toml`,
`check_formulas.py`, the three reports and the evidence file from the project. What does not exist
yet, and would change the picture most: answers to the five developer questions, and one run of
test 2 or 3 on any outside engine.