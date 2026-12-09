# Status

- Current phase: 2 (workspace, tools, guardrails, kill tests). **The build run, the gate
  review (PASS) and the fix run on its findings are done.** There is no physics code.
  **What is left of Phase 2 is yours: apply and lock
  `docs/phases/phase-02/P02-fix.patch`, then your approval (E11).**
- Last run: Phase 2 **fix run** on `docs/phases/phase-02/P02-gate-REVIEW.md`, on your
  order of 2026-12-08, made on 2026-12-09. Its report is `docs/phases/phase-02/NOTES.md`.
  Earlier reports: the wrap-up run, `git show 962fa63:docs/phases/phase-02/NOTES.md`;
  part B, `git show edbe620:docs/phases/phase-02/NOTES.md`; part A,
  `git show e8c040c:docs/phases/phase-02/NOTES.md`.
- **The gate review** (`P02-gate-REVIEW.md`, commit 802351c) says **PASS**, with one major
  finding (F1) and three minor ones (F2 to F4). It read commit 962fa63. It did not see
  the fix run or its patch.
- **What the fix run did** (D-032; the evidence is in NOTES.md):
  - **One patch for five locked files: `docs/phases/phase-02/P02-fix.patch`. It is NOT
    APPLIED.** Until you apply it and lock, the gate has its old rules, and F1, F2 and
    the marker are open. What it holds:
    - F1 (a): a gate rule. Every dependency of a core crate must be another core crate
      of the workspace, as cargo itself lists them. Anything else is RED (D-016).
    - F1 (b): seven new banned types in the lint list (`RandomState` and `DefaultHasher`
      under both `std` paths; hashbrown's `HashMap`, `HashSet`, `DefaultHashBuilder`).
    - F2: the gate reads `#![forbid(unsafe_code)]` as a crate attribute at the top of
      `src/lib.rs`, not as text anywhere, and checks that the library is built from
      that file.
    - F3: one line in KT-3 of `ACCEPTANCE.md`: "Sleeping is **disabled**, as in KT-2".
      A clarification, not a tuning: the record is D-032, point 3, and BC-39.
    - The marker you ordered (question 5a of the wrap-up run): the gate itself now sees
      `not(test)` in the core crates' source.
    - The self-test grows from 81 to 113 checks.
  - **It was tested in clones outside the project.** `git apply --check` passes. The
    patched self-test gives 113/113. The review's hashbrown and RandomState case, GREEN
    before, now fails Clippy and the gate. The review's string-constant trick, GREEN
    before, is now RED. The project as it is raises nothing new.
  - **Not shown: a GREEN check of the patched project.** A lock is yours alone, and you
    chose "No lock in the clone". In the patched clone the check is RED with two lines,
    both about the missing lock: the gate script, and exactly the ten changed locked
    files. The first GREEN is step 7 of the patch, on your PC.
  - **F4 is fixed directly** (`tools/comparison/kt/judge.py`): rule 4 of KT-2 reads the
    reference runs too. All three engines were run again; the three `results/*.json`
    files are byte for byte the same.
  - **G2.5 is MET** (your statement, read back in the run with `gh`): CI run 48210162422
    passed on Windows, Linux and macOS, on commit 802351c. It replaces the waiver.
  - **The fix run's commit was pushed, as you ordered, and CI passed on it:** run
    48327205335, commit 7a45d03, all three systems, every step. That is the project
    with the unpatched gate; CI does not apply a patch file.
  - New limits found: the Clippy lint of D-030 does not see
    `#[cfg(not(any(test, ...)))]` (the new marker does); the new forbid check refuses
    four shapes of `lib.rs` that Rust accepts (NOTES.md, "Known limits").
  - **The guard refused four of my commands.** None was aimed at a locked file. Three
    were my mistake: a second `cd` in one command. Each time the run stopped and asked
    you. The rule is below.
- **Your decisions of 2026-12-08, recorded as D-031.** (Your order said "D-029". That
  number and D-030 were taken in part B, so the entry has the next free one.)
  1. **Path A: this project builds its own engine, from scratch** (D-001, D-006). Two
     conditions:
     - a) Before the Phase 8 plan run, the 20-cube stack of the Phase 1 model is
       investigated, with Box3D v0.1.0's measured 20-cube numbers as the minimum to
       reach. It is a **required item**: see "Reminders by phase", before Phase 8.
     - b) The grab-force rule of `MATH.md` 11.5 is the toolkit's headline feature: see
       "Reminders by phase", Phases 12 to 14.
  2. **The guard patch is applied and locked by you** (commit b974d15). That approves
     D-029.
  3. The copyright holder in both licence files is Andrés Moreau Sierra.
  4. The layout of `tools/comparison` is accepted as it is.
  5. G2.5 was waived for Phase 2 until you published the repository. **Replaced on
     2026-12-08 by D-032, point 6: G2.5 is MET.**
- **What the wrap-up run did besides:**
  - **The live guard test: one shell write to a locked file was tried, and the guard
    BLOCKED it.** The command was `cmd` copying a blank file over `docs/BRIEF.md`. The
    file's hash is the same before and after, and the gate check is GREEN. The guard's
    message is in NOTES.md.
  - The six questions that part B left open and your order did not answer: three are
    answered in NOTES.md, and three are yours (below, under "Waiting on").
  - G2.1 to G2.7 were checked again. The kill tests were run a third time on the three
    outside engines, with the same recorded numbers.
- **What part B produced** (unchanged; the details are in D-028, D-029, D-030 and
  `docs/phases/phase-02/G2.7-RESULTS.md`):
  - **G2.7: the kill tests KT-2 and KT-3 were run on Rapier 0.36.1, Jolt Physics v5.7.0 and
    Box3D v0.1.0. No outside engine passes KT-2, and none passes KT-3.** The code is in
    `tools/comparison`.
    - KT-2: all three fail on the 20-cube half. On the 10-cube half Rapier and Box3D pass at
      every grid point and Jolt at one.
    - KT-3: no standard joint passes the force limit (part B) and the energy check (part C)
      together. Every candidate passes part A.
    - **This engine's expected result, a model and not a run, stands next to them: KT-2 is
      expected to FAIL on the 20 cubes, by tipping** (D-023). The model passes KT-3 parts B
      and C. KT-3 part D and the 10-cube run under corrections are not modelled.
    - By ROADMAP G2.7 and D-002 no differentiator is removed. Nothing is shown for this
      engine either.
  - **The guard reads shell commands** (D-029; applied by you). In throwaway copies the
    guard before the patch blocked 0 of 100 shell commands that write a locked file, and
    the patched guard blocks 100 of 100. No guard that reads command text can catch a
    script that writes later; **the gate's lock check is the backstop.**
  - The Clippy lint `cfg_not_test = "deny"` is on in the five core crates (D-030).
  - D-027: D-026 approved; licence MIT OR Apache-2.0 in all eight packages (the acceptance
    package since your commit b974d15), with both licence files; the Phase 1 text-check
    script retired.
- **Gate items of Phase 2, as they stand** (the table with evidence is in NOTES.md):
  - G2.1 MET (the layout of `tools/comparison` is accepted, D-031). G2.6 MET.
  - G2.2 MET: 81/81 on this PC, 81/81 in your run, and the self-test passed in CI on all
    three systems. With the patch it has 113 checks (113/113 in a clone, on Windows).
  - G2.3 **MET**: the edit tool was refused in part A, and a live shell write was refused
    in the wrap-up run. The limit stays: some writes cannot be caught by any guard that
    reads command text, and the lock check finds those.
  - G2.4 **MET as worded.** The gaps beyond the wording that the review found (F1, F2)
    are closed by the patch, **which is not applied yet**.
  - G2.5 **MET** (D-032, point 6): CI run 48210162422, three systems, format, lint,
    tests in debug and release, the wasm32 build and the gate's self-test. There are no
    tests yet, and CI does not run `gate.py check`.
  - G2.7 **MET** (D-028). The review reproduced Box3D byte for byte. What it found (F3,
    F4) is handled: `G2.7-RESULTS.md` section 8, item 7, and the judge.
  - E1: `gate.py check --phase 2 --type fix` is **GREEN** on the project as it is. Lock
    code 9c3e12b8346d. **After you apply the patch, your outside copy of the gate script
    must be the patched one**, or its check and report are RED.
  - E9: **PASS** (the gate review). E11 (your approval) is next.
- Waiting on: you. **What is yours to do now, in the order I suggest:**
  1. **Read `docs/phases/phase-02/P02-fix.patch`**, above all block 4: it changes the
     gate script itself, and nobody but me has read it. Five questions about it are in
     NOTES.md (Q1 to Q5): dev- and build-dependencies RED; the four refused shapes of
     `lib.rs`; the marker's pattern; the words in brackets on the new line of KT-3;
     whether another model reads the patch first.
  2. **Apply it.** The steps are at the top of the patch file:
     `git apply --check`, `git apply`, the one-line copy of the lint list to the five
     crates, `python tools/gate/selftest.py` ("113/113 checks passed"), the patched
     `tools/gate/gate.py` in the place of your outside copy, the lock (ten CHANGED
     lines, "Locked 21 files and 0 acceptance tests"; the code I worked out is
     42a011a2a90b), `gate.py check --phase 2 --type fix` (GREEN), commit, push.
  3. **Your approval** (E11): tag and lock, following PROMPTS.md.
  4. **Still open from the wrap-up run** (D-031): which of Box3D's three grid points is
     "the minimum to reach"; the name in the appendix of `LICENSE-APACHE`; the number
     D-031.
  5. **Order the investigation of the 20-cube stack** when you want it. It must be done
     before the Phase 8 plan run. Nothing of it is done.
  Still yours from before:
  - Post the five developer questions at the end of `docs/DECISIONS.md` and bring back
    the answers, or the fact that nobody answered. (Open since Phase 0.)
- Open BLOCKED items: **none.** The fix run was stopped four times by the guard and went
  on each time on your answer (NOTES.md, "BLOCKED"). Parts A and B and the wrap-up run
  have none open.
  From Phase 1, unchanged: AT-10-08's upper speed bound for a box, a capsule and a hull
  (O-4) is PROVISIONAL by D-021, point 1, and Phase 8 has to set it.
- **Rules that came out of the runs so far** (they are not in CLAUDE.md):
  - If the guard blocks anything, the run stops and reports (D-024 for sub-agents; your
    orders of 2026-12-08 for the run itself). A block that your order asks for, as a test,
    is the exception: it is shown and the run goes on.
  - The guard refuses any shell command that contains the name of your trusted gate
    folder, or the words of the gate's owner-only commands after the gate script's name,
    even inside quoted text. Such a sentence is written with the edit tool, and a commit
    message goes through a file. **That folder's name is never put in any command, not
    even in a search pattern** (your rule).
  - **A locked file is never written by any means: not by cmd, PowerShell, copy or git.**
    If a step needs it, the run stops and gives you the exact command (your orders of
    2026-12-08).
  - A lock records every protected file as it is at that moment. Files named
    `clippy.toml`, everything under `acceptance/` and `.github/workflows/`, and
    `rust-toolchain.toml` are protected. After a lock, Claude Code cannot change them.
  - **The guard patch is in.** The guard also refuses some harmless shell commands that
    name a locked file (for example `sed -n` or `python -c` on one, `git stash`,
    `git checkout <branch>`). The list is in `docs/phases/phase-02/P02-guard.patch`. A
    refused run stops and reports BLOCKED. A locked file is read with the Read or Grep
    tool. What the wrap-up run used without a refusal: the gate's two scripts;
    `sha256sum`, `grep` and `wc` on locked files; the cargo commands; `git archive HEAD`
    piped to `tar` into a folder outside the project; `git checkout -- <paths>` with
    paths that are not locked.
  - **A shell command has at most one `cd`, and it is the first thing in the command**
    (the fix run; three of its four refusals). With a second `cd` the guard cannot know
    the folder, takes every name as the project's, and refuses: a clone's
    `tools/gate/selftest.py`, or `git apply` in a clone. The folder after `cd` is
    written out in full. Rust or C text with `/*` in it does not go into a command: it
    goes into a file, written with the Write tool.
  - **Work on locked files is done in a clone outside the project and comes back as a
    patch.** What the fix run used there without a refusal, each command with one
    `cd` into the clone: the clone's gate check and self-test; `git apply --check` and
    `git apply` with the patch's full path; `cp` of the lint list to the five crates;
    `git checkout -- <paths>`. The gate's owner-only commands are refused in every
    folder, a clone included: a lock in a clone is yours too.
  - **A patch that changes `tools/gate/gate.py` needs one more step from you:** the
    patched script goes in the place of your outside copy before you lock.
  - `cmake`, `ninja` and `cl` are reached through `vcvars64.bat`, called inside the same
    command. Your PATH is not changed. `tools/comparison/build_cpp.bat` does it.
- Approved phases: 0 (tag `phase-00-approved`; git shows the tag at commit 72022f8, and
  this file named 527368d before); 1 (tag `phase-01-approved` at commit fd8a4fb, "P01
  approved: brief patch, ACCEPTANCE.md locked"). Lock codes: 2981a3e5d9a2 at the end of
  Phase 1; 5912c359291d since the lock of commit 709545e; 125ec7d06695 since your lock of
  commit 822ad00; **9c3e12b8346d since your lock of commit b974d15** (printed by the
  check, and named in your order for the fix run). The lock after `P02-fix.patch` should
  print 42a011a2a90b: worked out with the gate's formula in the fix run, not printed by
  a lock.
- **Phase 1, in short.** Review 5 (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`):
  PASS with known limits. Your approvals of 2026-12-05 are in `docs/DECISIONS.md` (D-009
  to D-024; BC-36). You applied the brief patch and locked `docs/spec/ACCEPTANCE.md` on
  2026-12-08. The last Phase 1 report is `docs/phases/phase-01/NOTES.md`; this file as
  the approval run left it is `git show fd8a4fb:docs/STATUS.md`.
- **Your priorities** (D-006, set on 2026-12-02), in this order:
  1. Developer adoption: usable and fully functional for big indie co-op games, Unity first.
  2. The engine must be written from scratch.
  3. Your resume is not a goal. Plans are not made around your hours.
  The requirement that you can explain every part is dropped (D-008). Reviews carry that
  job. CLAUDE.md no longer states it (BC-37, applied in commit 709545e).
- **Where the project stands on them:**
  - As a product that studios would adopt, the case is **NOT SHOWN** (D-001). The kill
    tests have run (D-028): no outside engine passed, so neither differentiator candidate
    is removed, and nothing is shown. D-001 said in advance that the kill tests cannot by
    themselves turn NOT SHOWN into shown. Choosing Path A does not change the verdict
    either: it is a decision, not evidence. The developer answers are still missing.
  - **Path A is decided** (your decision of 2026-12-08, D-031): this project builds its
    own engine, as priority 2 requires. The Phase 1 specs describe Path A, so they are the
    ones that get built. Each of them has a section "Under Path B"; those sections are
    unused from now on and were not edited. **A Phase 3 plan run no longer waits for this
    decision.** It waits for the Phase 2 gate (E9 and E11).
  - **Three results of G2.7 that bear on this design** (details in `G2.7-RESULTS.md`,
    sections 6 and 9). Your two conditions answer them:
    1. Our own model fails KT-2's 20-cube run by falling over. The 20-cube stacks of
       Box3D and Rapier stand, and fail later, under the corrections. A model against
       engines proves nothing yet, but it is not in this design's favour. **Condition a:
       investigated before the Phase 8 plan run.**
    2. For the carry (KT-3) the model of this design passes the two parts that no outside
       joint passes together. The reason is one rule of `MATH.md` 11.5: at its limit, the
       grab's force points at the target. **Condition b: the toolkit's headline feature.**
    3. Rapier and Box3D rest 0.14 to 2.07 mm inside the wall in KT-3 part D, so the 5 mm
       is reachable. Both use a second, stiffer softness against static bodies (60 Hz
       against 30 Hz between moving bodies); `MATH.md` has one. **Condition a asks
       whether such a second softness fixes the stack.**
  - **The workspace compiles, and there is still no engine.** Every crate is empty. What
    has run for real is the toolchain, the lint list, the gate, the guard, and three
    outside engines. Every number about this engine comes from a Python model or from
    statics.

## PROVISIONAL items and known limits, each with the phase that settles it

"Settles" means: you decide it there and `docs/DECISIONS.md` records it. The roadmap is
locked and has no line for any of these. They live in this table, in the lists under
"Reminders by phase" below and in the decisions named.

Six rows of the known limits had no settling phase until 2026-12-08: K4, K5, K13, K14,
K15 and K16. D-025 (point c) gives each one a phase, with one line why, and you accepted
them as written the same day. Row K11 is unchanged, by your decision (D-025, point d).

**PROVISIONAL** (`docs/spec/ACCEPTANCE.md` section 1 has the table: three rows). Until
settled, each is measured and reported, and is neither a pass nor a failure.

| # | Item | What the models say | Decision | Phase that settles it |
|---|---|---|---|---|
| P1 | AT-10-08: the upper speed bound for a box, a capsule and a hull pushed by a fast kinematic plate (O-4) | 306 of 900 leave faster than the bound, by up to 2.20 m/s | D-021, point 1 | **Phase 8** sets it from the prototypes of gate G8.1. The test is first judged at the Phase 10 gate |
| P2 | AT-08-03: the stay cases at the corner of the stay range (O-1) | 3 of 240 fail at 60 Hz, 0 of 240 at 120 Hz | D-021, point 2 | **Phase 8**, before its own gate is reported |
| P3 | AT-08-03, at 60 Hz ticks only: the group of the tallest boxes on shallow slopes near the end of the stay range (O-1) | 5 of 950 stay cases fail at 60 Hz, all in the group (121 cases); 0 of 829 outside it; 0 of 950 at 120 Hz. Two of the five sit 0.003 and 0.006 inside the group's edges, so an engine may fail a judged case just outside it | D-023, point 2 | **Phase 8**, before its own gate is reported |

**Known limits.** Each test is judged as written; a failure is reported as a failure.

| # | Limit | Where it is written | Phase that settles it |
|---|---|---|---|
| K1 | O-5: AT-09-01, the stack of 15 cubes (gate G9.1), is **expected to FAIL** by tipping. A stack of 0.5 m cubes stands up to 12 cubes with contacts at 30 Hz | AT-09-01's note; D-023, point 3 | **Phase 9.** The Phase 8 prototypes show it first (scene 1 of the solver comparison) |
| K2 | KT-2's run with 20 cubes, and with it AT-14-04 (gate G14.4), is **expected to FAIL** at the settle check, by tipping | KT-2, "Expected result of this engine"; D-015; D-023, point 1 c | **Phase 9.** Phase 2 reported it first (D-028): G2.7 states this engine's expected result next to the outside engines'. All three outside engines fail the 20-cube run too; the stacks of Box3D and Rapier stand and fail under the corrections, where the model's stack falls over. **Before the Phase 8 plan run the cause is investigated** (your condition of 2026-12-08, D-031, point 1 a; the required item under "Reminders by phase") |
| K3 | KT-2's settle check with contacts at 20 Hz: the stack is still sinking at tick 60 (0.0117 m/s for 10 cubes, 0.037 m/s for 20), faster than the check's 0.01 m/s. 20 Hz is not a default | KT-2, "Why tick 60"; the start of Phase 9 in ACCEPTANCE.md | **Phase 9** (your order of 2026-12-05) |
| K4 | KT-2's settle check misses any movement that ends before tick 60: a slide or a lean, not only a deep sink. No kill test judges how deep a stack sinks | KT-2, "What the check still catches, and what it no longer does" | **Phase 2** (G2.7; D-025). KT-2's verdict feeds one decision, Path A or Path B, and that is where a pass that hides an early slide, lean or sink would mislead. G2.7 reports, next to each KT-2 verdict, how far each cube moved between tick 0 and tick 60 (measured, not judged), and you decide with that in view. **Reported** (D-028; `G2.7-RESULTS.md` section 4): no outside engine passed KT-2, so no pass hides anything; the seven 10-cube cells that pass moved 0.5 to 32 mm before tick 60 |
| K5 | KT-2's run with 10 cubes: its margins are one model's (16 mm from the settled pose and 48.8 mm from the start; review 5's model: 24.6 mm and 54.7 mm). With contacts at 60 Hz, not a default, the 10 cubes move near the 0.01 m/s limit (0.0095, 0.0110 and 0.0092 m/s in three models) | KT-2, "Expected result of this engine"; ACCEPTANCE.md section 10, item 21 | **Phase 8** (D-025). The prototypes of gate G8.1 are the first running code of this engine's contacts, and scene 1 of the solver comparison is this stack: they replace the model's margins with measured ones, and G8.1 fixes the contact frequency the margins depend on. Phase 2 (G2.7) showed the run on outside engines first: Rapier and Box3D pass the 10-cube run at every grid point (rule 1 at most 1.06 mm), Jolt at one of three (D-028) |
| K6 | D-011, free rotation by a splitting rule: approved "with caution". The literature for the method was not opened | D-011 | **Phase 3:** AT-03-06 checks it (your words) |
| K7 | D-016: `cbindgen` is under MPL-2.0. A build tool under that licence, or a header written by hand | D-016 | **Phase 5** decides the licence |
| K8 | D-017, continuous collision: the cost is not measured. At 60 Hz almost every body faster than 1.2 m/s is swept | D-017 | **Phase 10** measures it |
| K9 | D-018, friction at the limit: the cost is counted (166 arithmetic operations per pass for a point at the limit), not timed. The error table gives the largest of each sample, not a bound | D-018; `MATH.md` 9.1; benchmark row B9 | **Phase 8** times it (the prototypes of G8.1) |
| K10 | The contact softness and slop defaults (`MATH.md` 1 and 8.3) are [PROPOSED] | D-014; `MATH.md` 8.7 | **Phase 8:** the solver comparison decides them with the solver. Before its plan run, the investigation of D-031, point 1 a, says whether a second, stiffer softness for contacts with static bodies fixes the 20-cube stack; taking one would be a decision of its own |
| K11 | D-024's gap: the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no second read | D-024 | **Phases 2 and 3** test them in code |
| K12 | A body too slow to be swept is held by its contact rows only. That the rows hold it is INFERENCE; no model has a row and a sweep together | `MATH.md` 10.2 | **Phase 10** |
| K13 | A swept ball reports an impact speed above the ideal fall's. AT-13-07 has the derived bound, `v + (1 - 1/(2 n_sub)) g h_tick`; the fix you first preferred needs new snapshot state and was not taken | D-019 (approved 2026-12-05); `MATH.md` 9.6 | **Phase 13** (D-025). AT-13-07 is judged at that gate (G13.7) against the derived bound: the engine stays inside it, or you decide there on the fix that needs new snapshot state. Phase 10 builds the sweep and shows the number first |
| K14 | Soft contacts rest a few millimetres deep under load, and joints sag by the same formula. AT-09-01's 10 mm for 15 boxes (9.73 mm on paper), KT-3 part D's 5 mm and AT-12-02's 100:1 chain (14.9 mm against 20 mm) leave little room | `MATH.md` 8.3; "Results you should know", item 2, below | **Phase 8** (D-025). The depth follows from the contact softness (`MATH.md` 8.3), and the solver comparison of G8.1 decides the softness (K10); the three margins are computed there for each candidate softness. The gates of Phases 9, 12 and 14 then judge AT-09-01, AT-12-02 and KT-3 part D as written. Phase 2 ran KT-3 on outside engines (D-028): Rapier and Box3D rest 0.14 to 2.07 mm deep in part D, with a stiffer contact (60 Hz) against static bodies; Jolt rests up to 27 mm deep at half of its grid points |
| K15 | The model script's audit for checks that cannot fail (review 4, m5): 13 found and fixed and 12 partly vacuous fixed, against the review's 34 and 10 with no list. Review 5: fixed for every defect review 4 named; the count of 34 cannot be reconciled | `docs/phases/phase-01/NOTES.md`, "Known limits" | **Phase 3** (D-025). The Phase 3 plan run writes the first oracles of the acceptance tests anew from the formulas (`ACCEPTANCE.md` section 7), which checks the numbers of the script's sections A to D a second time. An oracle that disagrees with a number the script passed is the evidence for a second audit, and you decide there |
| K16 | Smaller gaps in tests, as fix runs 3 and 4 left them: a body that is turned and pushed by a kinematic plate is in no test; no test restores a snapshot between the two ticks in which a contact point turns kinetic; AT-08-06's ratio rule at one substep; AT-13-09's one kind of pull; AT-07-05's largest mesh | `docs/phases/phase-01/NOTES.md`, "Known limits" | **Phases 7, 8, 10 and 13** (D-025): the plan run of each gap's own phase names the gap in its PLAN.md before you lock that phase's tests. AT-07-05's largest mesh: Phase 7. AT-08-06's ratio rule at one substep, and the snapshot restored between the two ticks: Phase 8. The body turned and pushed by a plate: Phase 10. AT-13-09's one kind of pull: Phase 13. A new case changes the locked `ACCEPTANCE.md`, so it is your decision |
| K17 | Everything is a model: one box on four corner points, one sphere, one pushed body, one stack of cubes, in Python. There is no engine | every spec; `docs/phases/phase-01/NOTES.md` | **Phase 2** (the toolchain: pinned in part A; G2.7 on outside engines: run in part B, D-028); **Phase 3** on (this engine) |

## Reminders by phase

The marks "unreviewed (fix run ...)" that these lists carried are gone from this file:
reviews 3 and 4 read fix runs 2 to 5, review 5 read fix run 6, and you approved the
decisions behind them on 2026-12-05. What the approval run added is unreviewed.

- In Phase 2, after the fix run (the build run and the gate review are done):
  - **G2.7 is reported** (D-028; `docs/phases/phase-02/G2.7-RESULTS.md`). It has this
    engine's expected result next to the outside engines' results, as your decision of
    2026-12-04 asked (D-023, point 1 c): **expected to FAIL KT-2's run with 20 cubes, by
    tipping.** All three outside engines fail that run too, each in its own way. The
    decision between Path A and Path B had to take into account that our own design is
    expected to fail this run as well. **You decided Path A on 2026-12-08 with that in
    view** (D-031): its condition a is the required item before Phase 8, below.
  - It also has, next to each KT-2 verdict, how far each cube moved between tick 0 and
    tick 60 (D-025, row K4): 25 to 32 mm for the top cube of ten in Rapier and Box3D, 105
    to 106 mm for the top cube of twenty. Measured, not judged.
  - **To run the kill tests again** (a new release of an engine, or this engine once it
    exists): `tools/comparison/README.md` has the commands. The pass rules are in
    `tools/comparison/kt/judge.py`, once, for every engine; a harness for this engine
    would speak the same line protocol as the three that exist.
  - **Waiting for you:** the fix patch (apply and lock) and your approval (E11). The
    guard patch is in (D-029, approved). The gate review said PASS.
  - **KT-3 runs with sleeping disabled** on every engine, as KT-2 does. The three
    harnesses always did; the text says so once you apply block 1 of the fix patch
    (D-032, point 3; BC-39). AT-13-01 to AT-13-03 are KT-3 on this engine: the Phase 13
    plan run reads the new line with them.
  - **G2.5 is MET** (D-032, point 6). The repository is published privately on GitHub,
    and CI runs on every push: format, lint, tests in debug and release, the wasm32
    build and the gate's self-test, on Windows, Linux and macOS. **CI does not run
    `gate.py check`.** From Phase 3, gate item E5 asks that state hashes match on every
    CI platform; the platforms are there now.
  - **`ACCEPTANCE.md` section 7** says "no `cfg(test)` in core crates outside unit-test
    modules (lint in Phase 2)". Done for the `not(test)` half (D-030), and the gate gets
    its own marker for it with the fix patch (D-032, point 5). Two limits stay: no lint
    is known for a `#[cfg(test)]` item outside a test module, and the lint of D-030 does
    not see `#[cfg(not(any(test, ...)))]` (measured in the fix run; the marker does).
  - **From Phase 3, with the fix patch locked: a core crate may depend on core crates
    only, of any kind of dependency** (D-032, point 1 a). A plan run that wants proptest
    or another tool inside a core crate needs your decision first; `acceptance` is where
    proptest lives (D-016). **Each core `lib.rs` keeps its shape:** `//!` lines, a blank
    line, `#![forbid(unsafe_code)]`, and no block comment or `#![doc = "..."]` above it.
  - **D-024's gap:** the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no
    second read. Phases 2 and 3 test them in code; a plan run that builds on those
    sections should say so in its PLAN.md. Phase 2 built on `ARCHITECTURE.md` section 1
    and tested only this much of it: the crate names exist, and proptest's version and
    license are as its table says. The dependency direction is not tested yet, because
    no crate depends on another.
  - The tests found missing in Phase 1 (ACCEPTANCE.md section 6), and the five tests added
    in the fix run, have no gate number. If you want the gate to enforce them, the roadmap
    (locked) needs lines for them.
- In Phase 3: AT-03-06 checks the rotation rule of D-011, which you approved "with
  caution" (2026-12-05). Also for Phase 3:
  - Row K15 (D-025): the plan run's oracles check the numbers of the model script's
    sections A to D a second time. A disagreement is reported to you.
  - The plan run says how proptest is seeded and where it keeps failing cases. CLAUDE.md
    forbids unseeded randomness. By default proptest takes a new random seed for each
    run and writes failing cases to files next to the tests (INFERENCE, from memory: its
    documentation was not opened in part A).
  - The first code in the crates brings the first dependencies between them. That is
    when the direction of `ARCHITECTURE.md` section 1 is first tested (D-026, item 3).
- In Phase 7: the plan run names, in its PLAN.md, the gap of row K16 for AT-07-05's
  largest mesh (D-025).
- Before Phase 5: Unity 6000.6.3f1 is not installed, by your decision (D-007). On 6000.3
  alone the backend spike will most likely end in "registers but cannot be selected"
  (BRIEF_CHANGES.md BC-21, not decided). The question comes back then. Also in Phase 5:
  the `cbindgen` licence question of D-016 (your words of 2026-12-05: "cbindgen licence
  decided in Phase 5").
- **Before the Phase 8 plan run: REQUIRED, the 20-cube stack** (your condition of
  2026-12-08; D-031, point 1 a). The Phase 8 plan run does not start until this is done
  and reported to you. Nothing of it is done yet; you order it when you want it.
  1. **Find out why the Phase 1 model's 20-cube stack tips over.** The model (check script
     V of `docs/spec/check_spec_math.py`) has the 20 cubes 5.6 m from their settled pose
     at tick 300; by statics a stack of 0.5 m cubes stands up to 12 cubes at 30 Hz. The
     20-cube stacks of Box3D and Rapier stand (D-028).
  2. **Find out whether a second, stiffer contact softness for contacts with static bodies
     fixes it.** Rapier and Box3D use 60 Hz against static bodies and 30 Hz between moving
     ones (`G2.7-RESULTS.md` section 9). `MATH.md` has one softness, `CONTACT_HERTZ`.
  3. **The minimum to reach: Box3D v0.1.0's measured 20-cube numbers** (KT-2 as locked;
     `G2.7-RESULTS.md` section 4; the same values in three runs):

     | Grid point (`subStepCount`) | Settle | At the end of the settle: largest speed; distance from the settled pose | Rule 1, K = 1 / K = 6 | Rule 2, E_first to E_last, K = 1 / K = 6 | Rule 3, largest speed, K = 1 / K = 6 | Rules broken, K = 1 / K = 6 |
     | --- | --- | --- | --- | --- | --- | --- |
     | G0 (4, the default) | first try, 300 ticks | 0.0082 m/s; 6.28 mm | 14.87 mm / 409.14 mm | 12.22 to 7.85 mm / 8.82 to 409.14 mm | 0.0090 / 0.1106 m/s | 1 / 1, 2, 3 |
     | G1 (8) | first try, 300 ticks | 0.0033 m/s; 3.03 mm | 6.95 mm / 6.28 mm | 5.29 to 2.58 mm / 4.38 to 3.38 mm | 0.0053 / 0.0043 m/s | 1 / 1 |
     | G2 (16) | first try, 300 ticks | 0.0044 m/s; 2.70 mm | 9.55 mm / 8.76 mm | 6.99 to 2.77 mm / 6.02 to 3.57 mm | 0.0058 / 0.0052 m/s | 1 / 1 |

     KT-2's own limits, for comparison: at the end of the settle every cube below
     0.01 m/s and 0.01 rad/s and within 50 mm of its settled pose; rule 1 at most 2.0 mm;
     rule 2 `E_last <= E_first + 0.1 mm`; rule 3 no cube faster than 0.05 m/s. **Box3D fails KT-2 with
     these numbers. Reaching them is not passing KT-2**, and no limit of KT-2, AT-09-01 or
     AT-14-04 is changed. The known limits K1 and K2 stand.
  What your order leaves open, with my readings (D-031; **not confirmed by you**):
  - Which grid point is "the minimum". My reading: G0 is the floor (Box3D at its defaults
    against this engine at its defaults), and G1, Box3D's best, is reported next to it.
  - What can be compared before the plan run. This engine has no solver code before
    Phase 8, so the investigation works on a model. Today's model has the settle and no
    corrections. The settle columns can be compared as the model is. Rules 1 to 3 need the
    model extended by KT-2's correction procedure, or they wait for the Phase 8
    prototypes. The investigation says which it did, and the Phase 8 plan run carries the
    rest of the table into its PLAN.md as the minimum for the prototypes.
  - A second softness is not decided. It would change `MATH.md` 1 and 8.3 and perhaps the
    fixed value lists of 8.7 (D-014): a change of the solver's design, which needs your
    decision after the investigation has reported (CLAUDE.md "Never" 13).
  - Not to be assumed (INFERENCE; nothing was run for it): in a stack only the lowest cube
    touches a static body, so a second softness changes one interface of twenty. Box3D
    and Rapier have 30 Hz between moving bodies, as `MATH.md` has, and their stacks stand.
    The cause may be the model itself, or a part of the solver other than the softness.
- Before Phase 8: the contact softness and slop defaults (MATH.md 1 and 8.3) are
  [PROPOSED]. The solver comparison (MATH.md 8.7) decides them together with the solver.
  Its value lists and its 4 ms budget are fixed now (D-014, approved 2026-12-05). If you
  want other values, change them before Phase 8 starts, not after.
- **In Phase 8: settle the PROVISIONAL items** (your decisions of 2026-12-04, D-021 and
  D-023). The roadmap is locked and has no line for this, so the reminder lives here, in
  D-021 and in D-023. `docs/spec/ACCEPTANCE.md` section 1 has the table: three rows.
  1. **AT-10-08, the upper speed bound for a box, a capsule and a hull.** Phase 8 sets
     it from the prototypes of gate G8.1. For that the prototypes have to run
     AT-10-08's scene with those three shapes square on, as a measurement beside the
     comparison (no hurdle, not ranked). The Phase 8 plan run must write that down.
  2. **AT-08-03, the stay cases at the corner of the stay range** (`tan(theta) = 0.9
     mu_s`, `mu_k = 0.5 mu_s`, `b / c = 1.5 tan(theta)`). Left as a known limit (O-1).
     Phase 8 revisits them with the prototypes, before its own gate is reported: that
     gate runs AT-08-03. Only the corner itself is marked. A stay case near it is
     judged in full, and scene 5 of the solver comparison is not PROVISIONAL.
     Fix run 5: with the friction rule of D-022 the model fails 8 of 240 corner cases
     at 60 Hz and none at 120 Hz, and 3 of 710 judged cases off the corner at 60 Hz.
     Fix run 6: counted with the contact depth read as `MATH.md` 8.4 writes it, 3 of
     240 corner cases fail at 60 Hz and none at 120 Hz. This row was not changed by
     D-023; item 3 overlaps it.
  3. **AT-08-03, at 60 Hz ticks: the group of stay cases that fails in the model**
     (your decision of 2026-12-04, D-023, point 2): box height within 6% of the tallest
     allowed, slope under 19 degrees, `tan(theta) / mu_s` above 0.86. Counted as
     `MATH.md` 8.4 writes the contact depth, 5 of 950 modelled stay cases fail at
     60 Hz, all in this group, and 0 of 950 at 120 Hz. 121 of the 950 cases are in the
     group; outside it 0 of 829 fail. The same cases are judged at 120 Hz. Phase 8
     settles it with the prototypes, before its own gate is reported.
     Approval run: "within 6%" is "at least 0.94 of the tallest allowed height, the
     boundary included" (your yes of 2026-12-05), and `b` is the smaller side of a base
     that is not square. Two of the five failing cases sit 0.003 and 0.006 inside the
     group's edges (review 5, n3).
  Also for Phase 8, from the table above: the prototypes time the friction rule of
  D-018 (K9), and the solver comparison decides the contact softness (K10).
  By D-025 (accepted on 2026-12-08): the prototypes give measured margins for KT-2's run
  with 10 cubes (K5); the three margins of K14 are computed for each candidate softness;
  and the Phase 8 plan run names, in its PLAN.md, two gaps of K16 (AT-08-06's ratio rule
  at one substep; a snapshot restored between the two ticks in which a contact point
  turns kinetic).
  An item is settled when you have decided it and DECISIONS.md records it. Until then
  it is measured and reported, and it is neither a pass nor a failure.
- **In Phase 9: deal with the known limits** (your decisions of 2026-12-04, D-023, and
  of 2026-12-05 for item 3). This is the Phase 9 reminder list. The roadmap is locked and
  has no line for it, so it lives here, at the start of Phase 9 in
  `docs/spec/ACCEPTANCE.md` and in D-023. A known limit is not PROVISIONAL: the test is
  judged as written, and a failure is reported as a failure.
  1. **O-5: AT-09-01, the stack of 15 cubes (gate G9.1). The engine as `MATH.md`
     specifies it is expected to FAIL it, by tipping over.** In two models written apart
     from each other (the project's and review 4's) and by statics, a stack of 0.5 m
     cubes with `CONTACT_HERTZ` 30 stands up to 12 cubes; 13 and 15 fall. The cause is
     the soft contact (each interface is a soft hinge), not the friction rule. A stiffer
     contact alone does not pass the test in the models: at 45 Hz the 15 cubes stand and
     move 5.8 to 9.3 mm against the 2 mm; at 60 Hz they keep moving about 20 mm in every
     1,000 ticks. By your decision nothing was changed: not the contact softness, not a
     rule, not a number of the test. Phase 9 has to deal with it: either the solver and
     settings that gate G8.1 chooses do better than the models, or you decide what
     changes. Scene 1 of the solver comparison (`MATH.md` 8.7) is the same stack, so the
     Phase 8 prototypes will show it first.
  2. **KT-2's run with 20 cubes, and with it AT-14-04 (gate G14.4). Expected to FAIL at
     the settle check, by tipping,** for the same reason: 20 cubes are more than the 12
     that stand at 30 Hz. KT-2's settle check itself was changed by your decision (it
     measures from the settled pose, the centre at the end of tick 60, so the static
     sink is no longer counted); the tipping is not a matter of that check.
  3. **KT-2's settle check with contacts at 20 Hz** (review 5, n2; your order of
     2026-12-05). The stack is still sinking at the end of tick 60: at 0.0117 m/s for 10
     cubes and 0.037 m/s for 20 in review 5's model of the sink alone, and the same in
     the project's. That is faster than the check's own 0.01 m/s limit, and 4.1 mm and
     10.6 mm of the sink are still to come. 20 Hz is the softest value of the list in
     `MATH.md` 8.7 and not a default. The tick, 60, is approved and unchanged.
- In Phase 10: measure the cost of continuous collision (D-017; your words of 2026-12-05:
  "cost measured in Phase 10"). By D-025: Phase 10 builds the sweep and shows the impact
  speed of row K13 first, and its plan run names, in its PLAN.md, the gap of K16 for a
  body that is turned and pushed by a kinematic plate.
- **In Phases 12 to 14: the grab-force rule is the toolkit's headline feature** (your
  decision of 2026-12-08; D-031, point 1 b). The rule is one sentence of `MATH.md` 11.5:
  when the grab's force is over its limit, the joint applies exactly `F_max` along the
  direction of the spring and damper force, not along the solved impulse. It is what
  KT-3 tests.
  - Phase 12 (joints): `MATH.md` 11.5 puts the grab joint with the joints, and gate item
    G12.1 does not name it. The Phase 12 plan run says whether the grab joint is built
    there or in Phase 13. Phase 13 (the co-op toolkit): its gate judges AT-13-01 to
    AT-13-03, which are KT-3 parts A to D on this engine, built through `phys_toolkit`
    (G13.1 to G13.3). Phase 14 (netcode readiness): the network lab runs a two-player
    carry (G14.5). The plan run of each of the three phases names the rule in its PLAN.md.
  - What stands behind "headline" today: the Phase 1 model passes KT-3 part B (0.9997 to
    1.0000 of n x 400 N) and part C (at most 2.5e-3 J against 0.1 J), and no standard
    joint of Rapier, Jolt Physics or Box3D passes B and C together (D-028).
  - What does not: KT-3 part D (the cube pressed into a wall, 5 mm) is not modelled, and
    there is no engine. **`README.md` does not name the feature** until a passing test
    shows it (CLAUDE.md "Never" 18). To run KT-3 on this engine next to the three outside
    engines, a harness that speaks the line protocol of `tools/comparison` is enough.
- In Phase 13: AT-13-07 settles row K13 at gate G13.7; the plan run names, in its
  PLAN.md, the gap of K16 for AT-13-09's one kind of pull (D-025).
- Later (your list of 2026-12-02; not part of Phase 0 or 1):
  - P25: LEGO Voyagers as a numbered problem in PROBLEMS.md.
  - A proper assessment of Klotho (only its README was read).
  - A proper assessment of Photon's Quantum Friendslop sample (run it; read the remaining
    Quantum pages).

## What Phase 1 has produced

- The documents (all approved in their decisions on 2026-12-05; `ACCEPTANCE.md` is locked
  since commit fd8a4fb, and the others are not protected files):
  - `docs/spec/ARCHITECTURE.md`, `MATH.md`, `DETERMINISM.md`, `NETCODE.md`, `FFI.md`,
    `ACCEPTANCE.md`; `docs/benchmarks/BENCHMARKS.md` (a plan; every result says NOT RUN).
  - `docs/spec/ACCEPTANCE.md` has the two kill tests (section 2) and 93 tests (section 3):
    88 from the docs run and 5 added in the first fix run. No run since added or removed
    a test. It is **locked** (commit fd8a4fb). Its section 10 has the open points:
    item 13 (O-1), item 14 (O-2), item 17 (O-3 and O-4), item 20 (O-5) and item 21
    (KT-2). The end of its section 1 has the three PROVISIONAL rows.
  - `docs/spec/check_spec_math.py` and its saved output
    `docs/phases/phase-01/check_spec_math.out.txt`: 245 checks, all "ok", in a run
    with `--full` (fix run 6's; the approval run did not change the script and ran it
    without the flag, as ordered). Without the flag 206 of them run; that output is
    saved as `check_spec_math.quick.out.txt`.
    Plain Python models of the formulas. Not engine code. The checks compare the models
    with the numbers the documents print, so rewording one of 31 quoted sentences makes
    its check fail. `docs/phases/phase-01/check_spec_math_mutations.py` and its saved
    output `check_spec_math_mutations.out.txt` show each check that fix run 6 changed
    failing on purpose once (48 of 48).
    **Several of its "ok" lines state a failure of the specified engine in the model**
    (O-1, O-4, O-5, KT-2 with 20 cubes): "ok" there means the script reproduced the
    number the documents quote.
  - `docs/phases/phase-01/check_spec_docs.py` and its saved output
    `check_spec_docs.out.txt`: checks of the documents' text, one group per finding and
    per item of each run; the count is in NOTES.md. The approval run added the groups
    APPROVAL7, D24, BC36, WORDING7, STATUS7 and NOTES7 and changed the checks that
    pinned "not yet" (NOTES.md lists each). MARKS checks that every block a run changed
    carries that run's mark. SELF checks the script itself: no check may pass without
    reading a file as it is today.
    `check_spec_docs.numbers.txt` to `check_spec_docs.numbers7.txt` list every number
    that a test lost or gained since the docs run, since the text that review 2 read,
    and since the end of each fix run.
    **Since Phase 2 this script no longer runs to its end. That is expected, and the
    script was not edited.** It pins the documents as Phase 1 left them. Before part A
    of Phase 2 it printed 744 ok and 6 FAIL; all six came from your approval steps (the
    brief patch and the lock). After part A it prints 558 ok and 7 FAIL and then stops
    with an error in its group KT6, because it reads this file by its Phase 1 headings
    ("- Before Phase 2:"). The 7 are: the brief and CLAUDE.md are no longer what the fix
    runs left (your two patches); D-004 has its Phase 2 result; this file no longer
    counts D-015's differences. It is not a gate item.
    **The script is retired** (your decision of 2026-12-08, D-027, point 3). The file
    and its saved outputs stay where they are, unedited, as the record of Phase 1. No
    run executes it or adapts it any more. The model script
    `docs/spec/check_spec_math.py` is not retired.
  - `docs/phases/phase-01/DECISIONS-FOR-ANDREW.md`: D-009 to D-023 in plain language, as
    fix run 6 left it, with one line that all were answered with yes on 2026-12-05. A
    summary; `docs/DECISIONS.md` is right where the two differ.
  - `docs/phases/phase-01/P01-brief.patch`: the brief wording for BC-01 to BC-04 and
    BC-36, all accepted. **Applied by you** (commit fd8a4fb): `git apply --check
    --reverse` passes on it, so all four blocks are in `docs/BRIEF.md`.
  - `docs/phases/phase-01/P01-fresh-context-REVIEW.md`: the review of the first text.
    `P01-fresh-context-REVIEW-2.md`: the first fix run (FAIL).
    `P01-fresh-context-REVIEW-3.md`: fix runs 2 to 4 (FAIL).
    `P01-fresh-context-REVIEW-4.md`: fix runs 2 to 5 (FAIL).
    `P01-fresh-context-REVIEW-5.md`: fix run 6 (PASS with known limits).
- **Results you should know before reading the specs:**
  1. The rotation method Phase 0 named as the leading option (the implicit gyroscopic step)
     lost 30% of the rotation energy in 10 s at 60 Hz in a model. The specs use a
     different rule (D-011, approved with caution). The first fix run found that the
     first text of that rule was wrong for bodies whose principal axes are tilted, and
     corrected it.
  2. Soft contacts rest a few millimetres deep under load, by a formula (MATH.md 8.3).
     Joints sag by the same formula. The 15-box limit of 10 mm, the kill test's 5 mm and
     the 100:1 chain (14.9 mm against 20 mm) leave little room. This engine may fail them
     at first. That would be reported.
  3. Kill test KT-3 parts B and C, as first written, could not be passed by any correct
     engine (review R1). The grabbers now hold the cube at fixed "carry anchors". D-002's
     pass rule and its numbers are unchanged. The kill tests have no varied runs, and
     their numbers and rules were fixed before any engine result exists (D-015).
  4. The first fix run redesigned continuous collision (D-017) and changed friction to
     one 2x2 solve per contact point (D-018). D-017 has a cost that is not measured: at
     60 Hz almost every body moving faster than 1.2 m/s is swept.
  5. The friction rule at the limit was changed twice after reviews. Review 2 showed
     that D-018's first rule was wrong (a correct box failed AT-08-04 in 53 of 63 runs);
     review 3 showed that the three-branch rule that followed fails judged stay cases of
     AT-08-03. By your decision of 2026-12-04 (D-022) the rule is the exact Coulomb law
     for one contact point, by five Newton steps from a fixed start, with no exit that
     depends on the data. AT-08-04 passes all 63 modelled runs. A point at the limit
     costs 166 arithmetic operations per pass; that is counted and not timed.
  6. A swept ball reports an impact speed above the ideal fall's (review 2, N2). Your
     preferred fix (report the closing speed at the moment of the hit) was not taken: it
     needs new state in the snapshot and the hash. AT-13-07 has a derived upper bound
     instead, `v + (1 - 1/(2 n_sub)) g h_tick`, and an equality that pins the reported
     speed. You approved that choice on 2026-12-05 (D-019).
  7. **Four tests are expected to fail, in part or whole, with the engine as
     specified** (models and statics only). Two are PROVISIONAL and two are known
     limits:
     - AT-10-08 (O-4): a box, a capsule and a hull pushed by a fast kinematic plate
       leave faster than the plate. The upper speed bound is PROVISIONAL for those
       shapes (D-021).
     - AT-08-03 (O-1): it passes at 120 Hz in the model; at 60 Hz 5 of 950 stay cases
       fail, all of them very tall boxes on shallow slopes near the end of the stay
       range. That group is PROVISIONAL at 60 Hz (D-023), and the corner cases are
       PROVISIONAL by D-021. In the model nothing that fails is judged any more; an
       engine may still fail a judged case just outside the group.
     - AT-09-01 (O-5): the stack of 15 cubes falls over. Judged as written; a **known
       limit for Phase 9** (D-023, point 3).
     - KT-2's run with 20 cubes, and with it AT-14-04: expected to fail at the settle
       check, by tipping. Judged as written; a **known limit for Phase 9** (D-023,
       point 1 c). The run with 10 cubes settles in the model.
     No limit, range or number of the four tests was changed for this, except KT-2's
     settle reference, which you ordered.
  8. Friction has one flag of state per contact point (`MATH.md` 9.3, fix run 3). It is
     in the manifold record, both snapshot kinds and the hash.
- **Decisions.** Every entry of `docs/DECISIONS.md`, D-001 to D-024, has "Approved by
  user: yes" with a date. D-001 to D-008: 2026-12-01 and 2026-12-02. D-019 and D-020:
  your points on 2026-12-03. D-021, D-022 and D-023: your points on 2026-12-04. D-009
  to D-018, the choices the runs made inside D-019 to D-023, and D-024: 2026-12-05,
  recorded in the approval run. D-017 and D-018 are design changes; your yes is the one
  CLAUDE.md rule 13 asks for. The headings of D-009 to D-018 still say "(proposed)":
  they are the record of the day each was written, and the approval line under each
  entry is what counts (the file's first lines say so).
  Since Phase 1, all of 2026-12-08: **D-025** records your decisions of that day, and you
  accepted its point c (the six phases). **D-026** (the scaffold choices of part A) is
  approved (D-027, point 1). **D-027** opens part B. **D-028** is the record of the G2.7
  results. **D-029** (the guard reads shell commands) is approved: you applied the patch.
  **D-030** is the lint `cfg_not_test`. **D-031** records the decisions that close the
  build run: Path A with two conditions, the guard patch, the copyright holder, the
  layout of `tools/comparison`, G2.5 waived. **D-032** (the fix run) records your order on
  the gate review's findings F1 to F4, the gate marker for `cfg(not(test))`, and G2.5
  MET in place of the waiver. Choices that the runs made inside D-027 to D-032 and that
  you have not seen are named in each entry's approval line.
- **Locked files.** No Phase 1 run touched one. The two changes that waited for you are
  made: the brief patch (commit fd8a4fb), and CLAUDE.md line 4 together with the 8 lint
  entries (`docs/phases/phase-02/P02-locked-files.patch`, commit 709545e). The lock of
  commit 709545e holds 21 files and no tests. New in it: `rust-toolchain.toml`, the five
  `crates/<name>/clippy.toml`, `acceptance/Cargo.toml`, `acceptance/src/lib.rs` and
  `.github/workflows/ci.yml`. The five `clippy.toml` copies were changed after that
  lock, by the copy command you gave in the second half of part A, and your lock of
  commit 822ad00 took them in. **Your lock of commit b974d15 is the current one:** the
  same 21 files and no tests, with the patched guard, the self-test with 81 checks and
  the licence line of `acceptance/Cargo.toml` (lock code 9c3e12b8346d). No run wrote a
  locked file since. **One change waits for you:** `docs/phases/phase-02/P02-fix.patch`
  (the fix run, D-032) changes five locked files, and its copy step changes the five
  `crates/<name>/clippy.toml`: ten CHANGED lines at the next lock, and the same 21 files.
- The Phase 0 patch (`docs/phases/phase-00/P00-locked-files.patch`) is **applied and
  locked** (commit ae58d3d). Its header says so. The lint list in the locked file had
  66 methods then. It has 74 since commit 709545e.
- Still open in `docs/research/BRIEF_CHANGES.md`: BC-05 to BC-31 except BC-17 and BC-25,
  BC-33 (on hold) and BC-34. **BC-17 and BC-25 are decided** (your decision of
  2026-12-08; D-025, point b): BC-17 by D-013, which takes the split it proposes, and
  BC-25 by D-010, against its own proposal. The brief's text has no change for either.
  Applied: BC-01 to BC-04 and BC-36 (commit fd8a4fb), BC-37 and the 8 entries of BC-35
  (commit 709545e). **BC-38** (the brief still marks the licence [PROPOSED] in sections
  11 and 12) is decided by D-027 and not applied: no patch is written for it now, and it
  joins the next patch of the brief (the wrap-up run's answer). **BC-39** (KT-3:
  "Sleeping is disabled"; a change of `ACCEPTANCE.md`, ordered by you, D-032) is block 1
  of `P02-fix.patch` and not applied yet.
- Evidence that is not in the project: the first Phase 0 run's saved page copies and its
  reviewer's full report are in Windows temp folders (paths in
  `docs/phases/phase-00/P00-run-03-REVIEW.md`). The throwaway clones used to check
  `P01-brief.patch` are in a temp folder too; the scripts that made them are in
  `docs/phases/phase-01/logs/`, which git ignores. The throwaway copies and clones of
  Phase 2, part A, are in the session's temp folder; the scripts that made them and the
  saved outputs are in `docs/phases/phase-02/logs/`, which git ignores too. The clones of
  the fix run are in its session's temp folder; the probe files, the two scripts and the
  saved outputs are in `docs/phases/phase-02/logs/fix/`. Copy what you want to keep.

## The record of the fix runs, in short

Every number is from a Python model or from statics, not an engine.

- **Fix run 6** (D-023; its report: `git show 9d989b1:docs/phases/phase-01/NOTES.md`;
  read by review 5):
  - **KT-2's settle check measures each cube from its settled pose:** the cube's centre
    at the end of tick 60 of the settle, the same tick for every engine; at the end of
    the settle the centre must be within 0.05 m of it. The 0.05 m, the stack heights (10
    and 20) and every other number and rule of KT-2 and KT-3 are unchanged. The static
    sink that is no longer counted: 47.6 mm for 10 cubes and 150.4 mm for 20 with
    contacts at 30 Hz, 26.9 mm and 67.6 mm at 60 Hz. The change was made before any
    outside engine has been run.
  - **O-1 counted as `MATH.md` 8.4 writes the contact depth:** of the 950 stay cases of
    AT-08-03, 0 of 950 fail at 120 Hz and 5 of 950 at 60 Hz (fix run 5 counted 11 of
    950: its model read a box corner's depth with the rotation of the tick start). The
    group you described is PROVISIONAL at 60 Hz ticks. With the same reading AT-08-04's
    63 modelled runs still all pass (0.43 of the tolerance and 0.125 of the drift
    limit).
  - **O-5 became a known limit for Phase 9.** Nothing was changed for it.
  - **Review 4's minor findings.** m2: "condition number at most 7" holds for a contact
    point on or inside the box. m3: the error table of `MATH.md` 9.1 gives the largest
    of each sample. m4: "at most 15 mm with no row acting" holds for a swept body only.
    m5: every check of sections A to D and G to Q of the model script was judged on its
    code; 12 that could not fail are real now, 12 partly vacuous are fixed and 1 is
    removed. One wrong digit in `MATH.md` 8.4 was corrected (7.0 mm to 6.9 mm).
  - **The model script has a flag, `--full`.** Without it the script leaves out 39
    checks in 5 blocks (in sections R, T and U) and prints each block as NOT RUN.
- **Fix run 5** (D-022; its report: `git show c9349ca:docs/phases/phase-01/NOTES.md`):
  the friction rule at the limit became the exact Coulomb law for one contact point
  (`MATH.md` 9.1, D-018). Review 3's M1 and M2 were reproduced first. The stack case you
  ordered found O-5.
- **Fix run 4** (D-021; its report: `git show 34a57de:docs/phases/phase-01/NOTES.md`):
  AT-10-08's upper speed bound became PROVISIONAL for a box, a capsule and a hull; the
  corner cases of AT-08-03's stay range became PROVISIONAL; AT-08-01 got its near-side
  term; `ACCEPTANCE.md` section 1 got the table of PROVISIONAL items; the plain-language
  page was written.
- **Fix run 3** (D-020; its report: `git show 8453f1b:docs/phases/phase-01/NOTES.md`):
  AT-08-01's distance got its tick term on the far side; AT-08-03 states its start and a
  settling time; `MATH.md` 9.3 needs two tick starts above the speed, which adds one
  flag per contact point to the state; AT-10-08 says the pushed body is square on to the
  plate, and in a model a box, a capsule and a hull leave faster than the plate in 306
  of 900 cases (O-4).
