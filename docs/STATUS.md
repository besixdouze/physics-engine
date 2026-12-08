# Status

> **STOP NOTICE (2026-12-08). Read this first. Everything below it is out of date.**
>
> - **Current phase: 2. Last run: Phase 2 build run, part A (scaffold and guardrails).
>   It STOPPED before its end and committed nothing.** Its report is
>   `docs/phases/phase-02/NOTES.md`.
> - **Open BLOCKED items: two.**
>   1. The guard refused one shell command of the run (not the test of Prompt 2, step
>      5 b). The command was read-only and its search pattern contained the name of your
>      trusted gate folder: my mistake. Nothing ran and I did not retry. By your rule
>      for that run ("if the guard blocks anything other than the BRIEF test in 5b, stop
>      and report") the run stopped there. **Waiting on you: may it continue?**
>   2. This PC has no MSVC linker (`link.exe`). `cargo clippy --workspace` and
>      `cargo test --workspace` fail. Gate item G2.1 is NOT MET. Yours to decide:
>      install the C++ build tools, or another way (NOTES.md, BLOCKED 2).
> - **On disk, not committed:** `rust-toolchain.toml` (Rust 1.100.1), the workspace of
>   seven empty crates and the empty `acceptance` package, `Cargo.lock`,
>   `.github/workflows/ci.yml` (never run), `docs/phases/phase-02/P02-locked-files.patch`
>   (not applied; for you), D-025 and D-026 in `docs/DECISIONS.md`, the edits of
>   `docs/research/BRIEF_CHANGES.md`.
> - **Not done:** the rest of this file was not rewritten. It is the Phase 1 approval
>   run's text and is wrong where it says "Current phase: 1", "ready for you to lock",
>   "Open BLOCKED items: none", "Rust is not installed", "none is locked", and where it
>   lists the lock, the brief patch and BC-37 as waiting for you. The six known-limit rows
>   of your order's item 0 c (K4, K5, K13, K14, K15, K16) have their phases in D-025 only;
>   the table below is unchanged. The gate check was NOT RUN.
> - As your order of 2026-12-08 states it (not checked by the run): Phase 1 is approved
>   and tagged `phase-01-approved`; the lock code is 2981a3e5d9a2. The run started at
>   commit fd8a4fb ("P01 approved: brief patch, ACCEPTANCE.md locked").

- Current phase: 1 (architecture, math and acceptance specs; documents only).
  **Phase 1 is ready for you to lock.**
- Last run: Phase 1 **approval run** (a small docs run), on your order dated 2026-12-05.
  It ran on 2026-12-07 by this PC's clock; every approval is recorded with your date,
  2026-12-05. It recorded your approvals, wrote D-024, added wording for review 5's
  minor findings n1 to n4 and brought this file up to date. **It changed no number,
  range, limit or rule of any test.** It locked nothing, edited no locked file and ran no
  gate command but `check`. Its report is `docs/phases/phase-01/NOTES.md`.
  The runs before it: the docs run and the first fix run (2026-12-02); review 2 and fix
  runs 2 and 3 (2026-12-03); fix run 4, review 3, fix run 5 and review 4 (2026-12-04);
  fix run 6 (2026-12-04 and 2026-12-05, on D-023); review 5 (2026-12-05).
- **Review 5** (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`): **PASS with known
  limits.** No blocker and no major finding. It rebuilt KT-2's stack and AT-08-03's box in
  models of its own and got fix run 6's numbers. Five minor findings: n1 to n4 are
  wording and are closed in the text by the approval run; n5 (the sub-agent's patch) is
  answered by D-024.
- **What the approval run recorded** (each line is in `docs/DECISIONS.md` with the date
  2026-12-05):
  - **Approved:** D-009; D-010; D-011, "with caution: AT-03-06 in Phase 3 checks it";
    D-012; D-013; D-014; D-015 with its twenty-one differences from D-002's text; D-016,
    "cbindgen licence decided in Phase 5"; D-017, "cost measured in Phase 10"; D-018 in
    full.
  - **Approved:** every choice the runs made inside D-019 to D-023. Among them: the
    derived impact-speed bound of AT-13-07 (D-019), tick 60 for KT-2's settled pose and
    the three readings of the O-1 group (D-023).
  - **BC-36 accepted.** `docs/research/BRIEF_CHANGES.md` and the header of
    `docs/phases/phase-01/P01-brief.patch` say so. The patch's diff is byte for byte what
    it was, and it still fits `docs/BRIEF.md` (`git apply --check`). **Not applied:** the
    brief is locked and applying it is yours.
  - **D-024 (yours):** gate item G1.8 is met by the series of fresh-context reviews 1 to
    5. The gap you stated: the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no
    second read; Phases 2 and 3 test them in code. The sub-agent's patch of fix run 6 is
    accepted. From now on, if the guard blocks a sub-agent, the run stops and reports.
  - **Wording only, for review 5's n1 to n4** (`docs/spec/ACCEPTANCE.md`; each added
    piece is marked "unreviewed (approval run)", and nothing was taken out):
    - n1: KT-2 says that its settle check misses any movement that ends before tick 60,
      a slide or a lean as well as a deep sink.
    - n2: KT-2 says that with contacts at 20 Hz the stack is still sinking at tick 60
      (0.0117 m/s for 10 cubes, 0.037 m/s for 20), faster than the 0.01 m/s limit. A
      known limit for Phase 9.
    - n3: AT-08-03 says that `b` is the smaller side of a base that is not square, as
      the models used it, and that the failing cases C[94] and D2[15] sit 0.003 and
      0.006 inside the group's edges.
    - n4: KT-2 says that the margins of its 10-cube run (16 mm, 48.8 mm) come from one
      model, and gives review 5's numbers next to them (24.6 mm, 54.7 mm).
- Waiting on: you. **What is yours to do now, in the order I suggest** (gate items E1
  and E11):
  1. **Lock `docs/spec/ACCEPTANCE.md`** with your outside copy of the gate. It is
     protected and **not locked**; `gate.py check` says "NEEDS YOUR APPROVAL" until it
     is. **G2.7 must not run before this file is locked.**
  2. **Apply `docs/phases/phase-01/P01-brief.patch`**, all four blocks, and lock again.
     Its first lines say how, and what the lock step must print. The lock code changes.
  3. **BC-37** is still proposed, and your order did not name it: `CLAUDE.md` line 4
     still says "The user must be able to explain every part of it." If you accept it,
     it is a one-line edit by hand before the same lock. Until then CLAUDE.md and D-008
     disagree, and Claude Code follows D-008.
  4. **Make the report** with your outside copy of the gate (phase 1; gate item E1).
     The gate's DIFF file leaves out `docs/phases/`, so attach the patch file, NOTES.md
     and the check scripts yourself if a reviewer should see them.
  5. **Approve Phase 1:** lock, commit "P01 approved", tag `phase-01-approved`
     (`docs/prompts/PROMPTS.md`, Part 2, "Approving a phase").
  Not needed for the lock, still yours:
  - README.md (gate item E8). Review 5: it claims nothing that does not exist, and by
    its own rule it lists only work that passed its phase gate. A line for the Phase 1
    specs can follow the approval, if you want one. It was not edited.
  - Post the five developer questions at the end of `docs/DECISIONS.md` and bring back
    the answers, or the fact that nobody answered. (Open since Phase 0.)
  - The questions in `docs/phases/phase-01/NOTES.md`.
- Open BLOCKED items: **none.** The guard stopped nothing in the approval run. The two
  things it stopped in fix run 6 are answered: applying the sub-agent's patch is accepted
  (D-024), and **from now on a run stops and reports when the guard blocks a sub-agent.**
  A command that only carries the words of the gate's lock command inside text is still
  refused by the guard; such a sentence is written with the edit tool. The one BLOCKED
  item of fix run 3 (AT-10-08's upper speed bound for a box, a capsule and a hull: O-4)
  is PROVISIONAL by D-021, point 1, and Phase 8 has to set it.
- **Gate items of Phase 1, as they stand** (the table with evidence is in NOTES.md):
  - G1.1 to G1.7: the documents exist with the listed content. Review 5 rated G1.2 MET
    and G1.6 MET in form, and could not tell for the documents it was not ordered to
    read (G1.1, G1.3, G1.4, G1.5, G1.7).
  - G1.8: **met by your decision D-024**, with the gap stated there.
  - E3: met. E8: met (review 5), and the two gaps it found in KT-2's text are closed.
  - E1 and E11: **yours.** Your yes to the decisions is recorded. Nothing is locked,
    reported or tagged yet.
- Approved phases: 0 (commit 527368d, tag `phase-00-approved`). Lock code at the start and
  at the end of every Phase 1 run so far, the approval run included: 31e24c88135d.
- **Your priorities** (D-006, set on 2026-12-02), in this order:
  1. Developer adoption: usable and fully functional for big indie co-op games, Unity first.
  2. The engine must be written from scratch.
  3. Your resume is not a goal. Plans are not made around your hours.
  The requirement that you can explain every part is dropped (D-008). Reviews carry that job.
- **Where the project stands on them:**
  - As a product that studios would adopt, the case is **NOT SHOWN** (D-001). It stays that
    until the kill tests have run (gate G2.7, in Phase 2).
  - **Path A** (own engine) or **Path B** (build on Box3D or Rapier) is **open** until the
    G2.7 results (D-001, D-006). The Phase 1 specs describe Path A. Each document has a
    section "Under Path B" that says which parts would be unused.
  - Nothing has been compiled or run. No engine code exists. Rust is not installed on this
    PC, so Clippy has never run on the lint list. Every number in the specs that is not a
    formula comes from a Python model or from statics.

## PROVISIONAL items and known limits, each with the phase that settles it

"Settles" means: you decide it there and `docs/DECISIONS.md` records it. The roadmap is
locked and has no line for any of these. They live in this table, in the lists under
"Reminders by phase" below and in the decisions named.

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
| K4 | KT-2's settle check misses any movement that ends before tick 60: a slide or a lean, not only a deep sink. No kill test judges how deep a stack sinks | KT-2, "What the check still catches, and what it no longer does" | None. It comes with a reference taken at a fixed tick, which you ordered and approved (D-023) |
| K5 | KT-2's run with 10 cubes: its margins are one model's (16 mm from the settled pose and 48.8 mm from the start; review 5's model: 24.6 mm and 54.7 mm). With contacts at 60 Hz, not a default, the 10 cubes move near the 0.01 m/s limit (0.0095, 0.0110 and 0.0092 m/s in three models) | KT-2, "Expected result of this engine"; ACCEPTANCE.md section 10, item 21 | No decision names one. An engine shows it first in Phase 2 (G2.7, outside engines) and in Phase 8 (prototypes) |
| K6 | D-011, free rotation by a splitting rule: approved "with caution". The literature for the method was not opened | D-011 | **Phase 3:** AT-03-06 checks it (your words) |
| K7 | D-016: `cbindgen` is under MPL-2.0. A build tool under that licence, or a header written by hand | D-016 | **Phase 5** decides the licence |
| K8 | D-017, continuous collision: the cost is not measured. At 60 Hz almost every body faster than 1.2 m/s is swept | D-017 | **Phase 10** measures it |
| K9 | D-018, friction at the limit: the cost is counted (166 arithmetic operations per pass for a point at the limit), not timed. The error table gives the largest of each sample, not a bound | D-018; `MATH.md` 9.1; benchmark row B9 | **Phase 8** times it (the prototypes of G8.1) |
| K10 | The contact softness and slop defaults (`MATH.md` 1 and 8.3) are [PROPOSED] | D-014; `MATH.md` 8.7 | **Phase 8:** the solver comparison decides them with the solver |
| K11 | D-024's gap: the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no second read | D-024 | **Phases 2 and 3** test them in code |
| K12 | A body too slow to be swept is held by its contact rows only. That the rows hold it is INFERENCE; no model has a row and a sweep together | `MATH.md` 10.2 | **Phase 10** |
| K13 | A swept ball reports an impact speed above the ideal fall's. AT-13-07 has the derived bound, `v + (1 - 1/(2 n_sub)) g h_tick`; the fix you first preferred needs new snapshot state and was not taken | D-019 (approved 2026-12-05); `MATH.md` 9.6 | None planned. AT-13-07 runs at the Phase 13 gate |
| K14 | Soft contacts rest a few millimetres deep under load, and joints sag by the same formula. AT-09-01's 10 mm for 15 boxes (9.73 mm on paper), KT-3 part D's 5 mm and AT-12-02's 100:1 chain (14.9 mm against 20 mm) leave little room | `MATH.md` 8.3; "Results you should know", item 2, below | The gates that run them: **Phase 2** (KT-3, outside engines), **Phases 9, 12 and 14** |
| K15 | The model script's audit for checks that cannot fail (review 4, m5): 13 found and fixed and 12 partly vacuous fixed, against the review's 34 and 10 with no list. Review 5: fixed for every defect review 4 named; the count of 34 cannot be reconciled | NOTES.md, "Known limits" | None. Another fix run only if you order one |
| K16 | Smaller gaps in tests, as fix runs 3 and 4 left them: a body that is turned and pushed by a kinematic plate is in no test; no test restores a snapshot between the two ticks in which a contact point turns kinetic; AT-08-06's ratio rule at one substep; AT-13-09's one kind of pull; AT-07-05's largest mesh | NOTES.md, "Known limits" | No phase is named for any of them |
| K17 | Everything is a model: one box on four corner points, one sphere, one pushed body, one stack of cubes, in Python. There is no engine | every spec; NOTES.md | **Phase 2** (toolchain; G2.7 on outside engines); **Phase 3** on (this engine) |

## Reminders by phase

The marks "unreviewed (fix run ...)" that these lists carried are gone from this file:
reviews 3 and 4 read fix runs 2 to 5, review 5 read fix run 6, and you approved the
decisions behind them on 2026-12-05. What the approval run added is unreviewed.

- Before Phase 2:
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
  - **Install Rust on this PC and pin the toolchain** (`rustc` and `cargo` were not found
    on 2026-12-02). Pinned means a `rust-toolchain.toml` with an exact version, so that
    every run and every reviewer builds with the same compiler.
  - **Add the 8 deferred lint entries** (`gamma`, `ln_gamma`, `erf`, `erfc`, for `f32`
    and `f64`). Once the toolchain is pinned, the run tests whether Clippy takes them,
    with or without `allow-invalid`, and brings you the result. The entries go into the
    locked lint file `tools/gate/core-clippy.toml`, so the change itself is yours to
    make or to unlock. No roadmap item and no prompt says this, so it lives here (D-004).
  - Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet. Name it when you start
    the Phase 2 runs, or point to this line.
  - **D-024's gap:** the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no
    second read. Phases 2 and 3 test them in code; a plan run that builds on those
    sections should say so in its PLAN.md.
  - The tests found missing in Phase 1 (ACCEPTANCE.md section 6), and the five tests added
    in the fix run, have no gate number. If you want the gate to enforce them, the roadmap
    (locked) needs lines for them.
- In Phase 3: AT-03-06 checks the rotation rule of D-011, which you approved "with
  caution" (2026-12-05).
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
  "cost measured in Phase 10").
- Later (your list of 2026-12-02; not part of Phase 0 or 1):
  - P25: LEGO Voyagers as a numbered problem in PROBLEMS.md.
  - A proper assessment of Klotho (only its README was read).
  - A proper assessment of Photon's Quantum Friendslop sample (run it; read the remaining
    Quantum pages).

## What Phase 1 has produced

- The documents (all approved in their decisions on 2026-12-05; none is locked yet):
  - `docs/spec/ARCHITECTURE.md`, `MATH.md`, `DETERMINISM.md`, `NETCODE.md`, `FFI.md`,
    `ACCEPTANCE.md`; `docs/benchmarks/BENCHMARKS.md` (a plan; every result says NOT RUN).
  - `docs/spec/ACCEPTANCE.md` has the two kill tests (section 2) and 93 tests (section 3):
    88 from the docs run and 5 added in the first fix run. No run since added or removed
    a test. It is protected and **not locked**. Its section 10 has the open points:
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
  - `docs/phases/phase-01/DECISIONS-FOR-ANDREW.md`: D-009 to D-023 in plain language, as
    fix run 6 left it, with one line that all were answered with yes on 2026-12-05. A
    summary; `docs/DECISIONS.md` is right where the two differ.
  - `docs/phases/phase-01/P01-brief.patch`: the brief wording for BC-01 to BC-04 and
    BC-36, all accepted. **Not applied.**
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
- **Locked files: none was touched,** in any Phase 1 run. Changes that wait for you to
  make by hand:
  - `docs/BRIEF.md`: apply `docs/phases/phase-01/P01-brief.patch` (all four blocks are
    accepted now; its first lines say how), then lock again. The lock code changes.
  - `CLAUDE.md` line 4 still says "The user must be able to explain every part of it."
    (BC-37, proposed, no patch). Until you change it, CLAUDE.md and D-008 disagree, and
    Claude Code follows D-008.
- The Phase 0 patch (`docs/phases/phase-00/P00-locked-files.patch`) is **applied and
  locked** (commit ae58d3d). Its header says so. The lint list in the locked file has
  66 entries.
- Still open in `docs/research/BRIEF_CHANGES.md`: BC-05 to BC-31, BC-33 (on hold) and
  BC-34; BC-37 is proposed. BC-36 is accepted (2026-12-05) and not applied. Two of the
  open items are decided in substance by decisions you approved on 2026-12-05, and the
  brief's own text has no change for them: BC-25 (D-010 takes the option the brief
  allows and Phase 0 did not suggest) and BC-17 (D-013 takes the split it proposes).
  Whether the brief should say so is a question in NOTES.md.
- Evidence that is not in the project: the first Phase 0 run's saved page copies and its
  reviewer's full report are in Windows temp folders (paths in
  `docs/phases/phase-00/P00-run-03-REVIEW.md`). The throwaway clones used to check
  `P01-brief.patch` are in a temp folder too; the scripts that made them are in
  `docs/phases/phase-01/logs/`, which git ignores. Copy what you want to keep.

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
