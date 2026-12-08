# Status

- Current phase: 2 (workspace, tools, guardrails, kill tests). **Part A of the build run
  (scaffold and guardrails) is done. Part B (gate item G2.7: the kill tests on outside
  engines) has not started.** There is no physics code.
- Last run: Phase 2 **build run, part A**, on your two orders of 2026-12-08. It ran in two
  halves. The first half stopped on a guard block, as your order said it must. The second
  half finished the run after you had installed the C++ build tools, applied the patch for
  the locked files and locked. Its report is `docs/phases/phase-02/NOTES.md`.
- **What part A produced:**
  - The toolchain is pinned: Rust 1.100.1 in `rust-toolchain.toml`, with rustfmt, clippy
    and the target `wasm32-unknown-unknown`.
  - A Cargo workspace of eight empty packages: the five core crates (`phys_math`,
    `phys_collision`, `phys_dynamics`, `phys_world`, `phys_toolkit`), `phys_ffi`,
    `phys_wasm`, and `acceptance` (package `phys_acceptance`). Every crate is one doc
    comment that says it is empty. `Cargo.lock` is committed. `tools/comparison` is
    excluded and does not exist yet.
  - Each core crate has a copy of the lint list (4 banned types, 74 banned methods) and
    forbids `unsafe` code.
  - `.github/workflows/ci.yml`: written, never run.
  - On this PC, on the final state, all four pass: `cargo fmt --check`,
    `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
    (debug and release; there are no tests yet), and the wasm32 build of `phys_wasm`.
  - Guardrails shown to work: the gate's self-test passes 37 of 37; the guard blocked an
    edit of the locked brief; a HashMap in a core crate of a throwaway copy fails lint,
    in each of the five; each of the 70 entries of the list that can be called on the
    pinned compiler fails lint when used, and all 78 where the 8 unstable methods are
    forced on.
- **Gate items of Phase 2, as they stand** (the table with evidence is in NOTES.md):
  - G2.1 MET. G2.2 MET for my run on this PC (yours is yours). G2.3 MET. G2.4 MET.
    G2.6 MET.
  - G2.5 **NOT MET: written, not run.** The project has no git remote. Missing: a GitHub
    repository, a push (yours) and a first run.
  - G2.7 **not started** (part B).
  - E1: the gate check is **RED** for one reason; see the next point. E9 (the gate review
    by another model) and E11 (your approval) come after part B.
- **`gate.py check --phase 2 --type build` is RED: "Locked files were modified"**, for
  the five files `crates/<name>/clippy.toml`. The cause: your lock of commit 709545e
  recorded them with the old list (66 methods). They were then brought to the new list by
  the copy command you gave, which the run executed as you typed it. They are
  byte-identical to the locked `tools/gate/core-clippy.toml` now. **The RED goes away when
  you lock again.** Nothing else is red: format, lint and tests pass inside the check.
  The lock code the check prints: 5912c359291d.
- Waiting on: you. **What is yours to do now, in the order I suggest:**
  1. **Lock again** with your outside copy of the gate, so that the lock records the five
     copies of the lint list as they are now. The lock code changes.
  2. **Order part B** (G2.7) when you want it. Prompt 2 has no step for it: name it in the
     order, or point to "In Phase 2, part B" under "Reminders by phase" below.
  3. **G2.5:** create the GitHub repository and push, if CI is to run. Public or private
     is yours.
  4. **Answer D-026** (the scaffold choices) and the open questions in NOTES.md. Three of
     them concern files you have locked: the proptest features, the CI steps, and the
     lint that `ACCEPTANCE.md` section 7 expects from Phase 2 and that does not exist.
  Still yours from before:
  - Post the five developer questions at the end of `docs/DECISIONS.md` and bring back
    the answers, or the fact that nobody answered. (Open since Phase 0.)
- Open BLOCKED items: **none.** Three came up in part A, and all three are closed:
  1. The guard refused one shell command of the first half: a read-only command whose
     search pattern contained the name of your trusted gate folder. My mistake. Nothing
     ran, and the run stopped. **Your rule since then: that name is never put in any
     command, not even in a search pattern.**
  2. This PC had no MSVC linker. Closed by your install of the Visual Studio Build Tools
     ("Desktop development with C++").
  3. The five copies of the lint list were locked with their old content, so the run could
     not copy the new list into them. Closed by the copy command you gave. The lock is
     still to be renewed (above).
  From Phase 1, unchanged: AT-10-08's upper speed bound for a box, a capsule and a hull
  (O-4) is PROVISIONAL by D-021, point 1, and Phase 8 has to set it.
- **Rules that came out of the runs so far** (they are not in CLAUDE.md):
  - If the guard blocks anything, the run stops and reports (D-024 for sub-agents; your
    orders of 2026-12-08 for the run itself).
  - The guard refuses any shell command that contains the name of your trusted gate
    folder, or the words of the gate's owner-only commands after the gate script's name,
    even inside quoted text. Such a sentence is written with the edit tool, and a commit
    message goes through a file.
  - A lock records every protected file as it is at that moment. Files named
    `clippy.toml`, everything under `acceptance/` and `.github/workflows/`, and
    `rust-toolchain.toml` are protected. After a lock, Claude Code cannot change them.
- Approved phases: 0 (tag `phase-00-approved`; git shows the tag at commit 72022f8, and
  this file named 527368d before); 1 (tag `phase-01-approved` at commit fd8a4fb, "P01
  approved: brief patch, ACCEPTANCE.md locked"). Lock codes: 2981a3e5d9a2 at the end of
  Phase 1 (your order of 2026-12-08); 5912c359291d since the lock of commit 709545e.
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
  - As a product that studios would adopt, the case is **NOT SHOWN** (D-001). It stays that
    until the kill tests have run (gate G2.7, part B of Phase 2).
  - **Path A** (own engine) or **Path B** (build on Box3D or Rapier) is **open** until the
    G2.7 results (D-001, D-006). The Phase 1 specs describe Path A. Each document has a
    section "Under Path B" that says which parts would be unused.
  - **The workspace compiles, and there is still no engine.** Every crate is empty. What
    has run for real is the toolchain, the lint list, the gate and the guard. Every
    number in the specs that is not a formula comes from a Python model or from statics.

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
| K2 | KT-2's run with 20 cubes, and with it AT-14-04 (gate G14.4), is **expected to FAIL** at the settle check, by tipping | KT-2, "Expected result of this engine"; D-015; D-023, point 1 c | **Phase 9.** Phase 2 reports it first: G2.7 states this engine's expected result next to the outside engines' |
| K3 | KT-2's settle check with contacts at 20 Hz: the stack is still sinking at tick 60 (0.0117 m/s for 10 cubes, 0.037 m/s for 20), faster than the check's 0.01 m/s. 20 Hz is not a default | KT-2, "Why tick 60"; the start of Phase 9 in ACCEPTANCE.md | **Phase 9** (your order of 2026-12-05) |
| K4 | KT-2's settle check misses any movement that ends before tick 60: a slide or a lean, not only a deep sink. No kill test judges how deep a stack sinks | KT-2, "What the check still catches, and what it no longer does" | **Phase 2** (G2.7; D-025). KT-2's verdict feeds one decision, Path A or Path B, and that is where a pass that hides an early slide, lean or sink would mislead. G2.7 reports, next to each KT-2 verdict, how far each cube moved between tick 0 and tick 60 (measured, not judged), and you decide with that in view |
| K5 | KT-2's run with 10 cubes: its margins are one model's (16 mm from the settled pose and 48.8 mm from the start; review 5's model: 24.6 mm and 54.7 mm). With contacts at 60 Hz, not a default, the 10 cubes move near the 0.01 m/s limit (0.0095, 0.0110 and 0.0092 m/s in three models) | KT-2, "Expected result of this engine"; ACCEPTANCE.md section 10, item 21 | **Phase 8** (D-025). The prototypes of gate G8.1 are the first running code of this engine's contacts, and scene 1 of the solver comparison is this stack: they replace the model's margins with measured ones, and G8.1 fixes the contact frequency the margins depend on. Phase 2 (G2.7) shows the run on outside engines first |
| K6 | D-011, free rotation by a splitting rule: approved "with caution". The literature for the method was not opened | D-011 | **Phase 3:** AT-03-06 checks it (your words) |
| K7 | D-016: `cbindgen` is under MPL-2.0. A build tool under that licence, or a header written by hand | D-016 | **Phase 5** decides the licence |
| K8 | D-017, continuous collision: the cost is not measured. At 60 Hz almost every body faster than 1.2 m/s is swept | D-017 | **Phase 10** measures it |
| K9 | D-018, friction at the limit: the cost is counted (166 arithmetic operations per pass for a point at the limit), not timed. The error table gives the largest of each sample, not a bound | D-018; `MATH.md` 9.1; benchmark row B9 | **Phase 8** times it (the prototypes of G8.1) |
| K10 | The contact softness and slop defaults (`MATH.md` 1 and 8.3) are [PROPOSED] | D-014; `MATH.md` 8.7 | **Phase 8:** the solver comparison decides them with the solver |
| K11 | D-024's gap: the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no second read | D-024 | **Phases 2 and 3** test them in code |
| K12 | A body too slow to be swept is held by its contact rows only. That the rows hold it is INFERENCE; no model has a row and a sweep together | `MATH.md` 10.2 | **Phase 10** |
| K13 | A swept ball reports an impact speed above the ideal fall's. AT-13-07 has the derived bound, `v + (1 - 1/(2 n_sub)) g h_tick`; the fix you first preferred needs new snapshot state and was not taken | D-019 (approved 2026-12-05); `MATH.md` 9.6 | **Phase 13** (D-025). AT-13-07 is judged at that gate (G13.7) against the derived bound: the engine stays inside it, or you decide there on the fix that needs new snapshot state. Phase 10 builds the sweep and shows the number first |
| K14 | Soft contacts rest a few millimetres deep under load, and joints sag by the same formula. AT-09-01's 10 mm for 15 boxes (9.73 mm on paper), KT-3 part D's 5 mm and AT-12-02's 100:1 chain (14.9 mm against 20 mm) leave little room | `MATH.md` 8.3; "Results you should know", item 2, below | **Phase 8** (D-025). The depth follows from the contact softness (`MATH.md` 8.3), and the solver comparison of G8.1 decides the softness (K10); the three margins are computed there for each candidate softness. The gates of Phases 9, 12 and 14 then judge AT-09-01, AT-12-02 and KT-3 part D as written. Phase 2 runs KT-3 on outside engines |
| K15 | The model script's audit for checks that cannot fail (review 4, m5): 13 found and fixed and 12 partly vacuous fixed, against the review's 34 and 10 with no list. Review 5: fixed for every defect review 4 named; the count of 34 cannot be reconciled | `docs/phases/phase-01/NOTES.md`, "Known limits" | **Phase 3** (D-025). The Phase 3 plan run writes the first oracles of the acceptance tests anew from the formulas (`ACCEPTANCE.md` section 7), which checks the numbers of the script's sections A to D a second time. An oracle that disagrees with a number the script passed is the evidence for a second audit, and you decide there |
| K16 | Smaller gaps in tests, as fix runs 3 and 4 left them: a body that is turned and pushed by a kinematic plate is in no test; no test restores a snapshot between the two ticks in which a contact point turns kinetic; AT-08-06's ratio rule at one substep; AT-13-09's one kind of pull; AT-07-05's largest mesh | `docs/phases/phase-01/NOTES.md`, "Known limits" | **Phases 7, 8, 10 and 13** (D-025): the plan run of each gap's own phase names the gap in its PLAN.md before you lock that phase's tests. AT-07-05's largest mesh: Phase 7. AT-08-06's ratio rule at one substep, and the snapshot restored between the two ticks: Phase 8. The body turned and pushed by a plate: Phase 10. AT-13-09's one kind of pull: Phase 13. A new case changes the locked `ACCEPTANCE.md`, so it is your decision |
| K17 | Everything is a model: one box on four corner points, one sphere, one pushed body, one stack of cubes, in Python. There is no engine | every spec; `docs/phases/phase-01/NOTES.md` | **Phase 2** (the toolchain: pinned in part A; G2.7 on outside engines: part B); **Phase 3** on (this engine) |

## Reminders by phase

The marks "unreviewed (fix run ...)" that these lists carried are gone from this file:
reviews 3 and 4 read fix runs 2 to 5, review 5 read fix run 6, and you approved the
decisions behind them on 2026-12-05. What the approval run added is unreviewed.

- In Phase 2, part B (gate item G2.7; part A is done):
  - **G2.7 must report this engine's expected result next to the outside engines'
    results** (your decision of 2026-12-04, D-023, point 1 c; repeated in your order of
    2026-12-05).
    **The engine as `MATH.md` specifies it is expected to FAIL KT-2's run with 20 cubes,
    by tipping over at the settle check** (review 4's model and statics: a stack of
    0.5 m cubes stands up to 12 cubes with contacts at 30 Hz and up to 19 at 60 Hz; the
    project's model, check script V, agrees; in review 5's model the 20 cubes tip at
    every contact frequency of the list). The run with 10 cubes settles in the model.
    It is a known limit for Phase 9. **The G2.7 decision between Path A and Path B must
    take into account that our own design is expected to fail this run too.**
  - **G2.7 also reports, next to each KT-2 verdict, how far each cube moved between tick
    0 and tick 60** (D-025, row K4; accepted on 2026-12-08). A measurement; not judged.
  - Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7. Name it in the order for
    part B, or point to this line.
  - **Tools for G2.7.** Rapier needs only Rust. Box3D or Jolt need a C or C++ toolchain
    ("if a C toolchain is available", ROADMAP G2.7). The Visual Studio Build Tools are
    installed since 2026-12-08, with the C++ tools, a Windows SDK and the CMake
    component. `cmake`, `ninja` and `cl` are **not on PATH** in an ordinary shell
    (checked on 2026-12-08, after the install); they are reached through the Build
    Tools' own command prompt. Part B has to say how it calls them, or you put them on
    PATH.
  - `tools/comparison` does not exist yet. It is a separate Cargo workspace, the only
    place where other physics engines may appear (BRIEF section 11). The main workspace
    excludes it already.
  - **Done in part A:** Rust is installed and pinned (1.100.1). The 8 deferred lint
    entries (`gamma`, `ln_gamma`, `erf`, `erfc`, for `f32` and `f64`) were tested, put
    into the locked list by you, and copied into the five core crates (D-004, D-025).
  - **Not done, and the locked spec expects it from Phase 2:** `ACCEPTANCE.md` section 7
    says "no `cfg(test)` in core crates outside unit-test modules (lint in Phase 2)".
    Prompt 2 has no step for it, and no such lint exists. Question in NOTES.md.
  - **D-024's gap:** the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no
    second read. Phases 2 and 3 test them in code; a plan run that builds on those
    sections should say so in its PLAN.md. Part A built on `ARCHITECTURE.md` section 1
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
  Since Phase 1: **D-025** (2026-12-08) records your decisions of that day, and you
  accepted its point c (the six phases) the same day. **D-026** (the scaffold choices of
  Phase 2, part A) is **proposed and not answered.**
- **Locked files.** No Phase 1 run touched one. The two changes that waited for you are
  made: the brief patch (commit fd8a4fb), and CLAUDE.md line 4 together with the 8 lint
  entries (`docs/phases/phase-02/P02-locked-files.patch`, commit 709545e). The lock of
  commit 709545e holds 21 files and no tests. New in it: `rust-toolchain.toml`, the five
  `crates/<name>/clippy.toml`, `acceptance/Cargo.toml`, `acceptance/src/lib.rs` and
  `.github/workflows/ci.yml`. **The five `clippy.toml` copies were changed after that
  lock,** by the copy command you gave in the second half of part A; they wait for your
  next lock (see the top of this file).
- The Phase 0 patch (`docs/phases/phase-00/P00-locked-files.patch`) is **applied and
  locked** (commit ae58d3d). Its header says so. The lint list in the locked file had
  66 methods then. It has 74 since commit 709545e.
- Still open in `docs/research/BRIEF_CHANGES.md`: BC-05 to BC-31 except BC-17 and BC-25,
  BC-33 (on hold) and BC-34. **BC-17 and BC-25 are decided** (your decision of
  2026-12-08; D-025, point b): BC-17 by D-013, which takes the split it proposes, and
  BC-25 by D-010, against its own proposal. The brief's text has no change for either.
  Applied: BC-01 to BC-04 and BC-36 (commit fd8a4fb), BC-37 and the 8 entries of BC-35
  (commit 709545e).
- Evidence that is not in the project: the first Phase 0 run's saved page copies and its
  reviewer's full report are in Windows temp folders (paths in
  `docs/phases/phase-00/P00-run-03-REVIEW.md`). The throwaway clones used to check
  `P01-brief.patch` are in a temp folder too; the scripts that made them are in
  `docs/phases/phase-01/logs/`, which git ignores. The throwaway copies and clones of
  Phase 2, part A, are in the session's temp folder; the scripts that made them and the
  saved outputs are in `docs/phases/phase-02/logs/`, which git ignores too. Copy what you
  want to keep.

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
