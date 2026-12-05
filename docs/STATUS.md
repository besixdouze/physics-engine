# Status

- **FIX RUN 6 IS NOT FINISHED (2026-12-04; the session's usage limit was reached).**
  Done and committed: D-023 (your decisions, recorded); item 3 (O-5, a known limit for
  Phase 9); item 1 (KT-2's settle check measured from the settled pose, tick 60; the
  expected failure with 20 cubes written down). **Not done:** item 2 (the O-1 group as
  PROVISIONAL; the model can already read the contact depth as MATH 8.4 writes it and
  gives 5 of 950 at 60 Hz and 0 of 950 at 120 Hz, but section U6 and the documents
  still quote 11 of 950), item 4 (m2, m3, m4, m5, `--full`), item 5 (G1.8, E8, E11),
  the update of the text-check script (it reports FAIL lines now: it does not know the
  mark "unreviewed (fix run 6)" or D-023), the saved outputs, the full NOTES.md and the
  gate check (NOT RUN after these commits). The rest of this file below is fix run 5's
  status with the fix run 6 parts added where they belong. Details:
  `docs/phases/phase-01/NOTES.md`, first section.

- Current phase: 1 (architecture, math and acceptance specs; documents only)
- Last run: Phase 1 **fix run 5** of 2026-12-04, on your decisions of that day (D-022)
  about the third fresh-context review (`P01-fresh-context-REVIEW-3.md`: FAIL, two
  major findings, M1 and M2, and five minor ones, m1 to m5). Each item has a row in
  `docs/phases/phase-01/NOTES.md`. **Nobody has reviewed fix run 2, fix run 3, fix run
  4 or fix run 5** (their text is marked "unreviewed (fix run 2)" to "unreviewed (fix
  run 5)"; review 3 read fix runs 2 to 4 and failed them). The runs before: the docs
  run and the first fix run of 2026-12-02, review 2, fix run 2 for its 11 findings,
  fix run 3 of 2026-12-03 for the open points O-1 to O-3 (D-020), fix run 4 of
  2026-12-04 on D-021, and review 3.
- **What fix run 5 did** (every number is from a Python model, not an engine;
  unreviewed (fix run 5)):
  - **The friction rule at the limit is replaced, as you ordered** (`MATH.md` 9.1,
    D-018): the exact Coulomb law for one contact point, solved by five Newton steps
    from a fixed start, with no exit that depends on the data. For every box five
    steps are exact to rounding. A point at the limit costs 166 arithmetic operations
    per pass, 1,328 per tick, where the old rule used under a dozen per pass; that is
    counted by the check script and not timed.
  - **Review 3's M1 and M2 were reproduced first,** on the rule as fix run 4 left it: 6
    of 40 stay cases in the band 0.85 to 0.9 fail, and scene 5's case [44] slides away.
  - **The dense sweep is not clean, so I stopped there, as you ordered.** 950 stay
    cases of AT-08-03: 0 of 950 fail at 120 Hz and 11 of 950 at 60 Hz (8 of 240 at the
    corner, 3 of 710 off it; 6 of the 11 slide away for good). The PROVISIONAL mark of
    the corner cases and its row stand. Nothing was made PROVISIONAL, no range was
    narrowed and no limit was widened. AT-08-04's 63 runs pass. Scene 5 of the solver
    comparison is cleared in the model.
  - **A new open point, O-5, found by the stack case you ordered and not acted on:**
    in a model, AT-09-01's stack of 15 cubes falls over, with the new friction rule and
    with the old one alike. 10 cubes rest, 12 creep, 13 fall. `ACCEPTANCE.md` section
    10, item 20.
  - **The five minor findings are fixed** (m1 to m5), each in its own commit. I read
    your STOP as covering the PROVISIONAL decision only. If that is wrong, say so
    (NOTES.md, question 1); each of those commits can be taken back alone.
- **What the earlier fix runs left, in short.** Fix run 3 (D-020; its report:
  `git show 8453f1b:docs/phases/phase-01/NOTES.md`): AT-08-01's distance got its tick
  term on the far side; AT-08-03 states its start and a settling time; `MATH.md` 9.3
  needs two tick starts above the speed, which adds one flag per contact point to the
  state; AT-10-08 says the pushed body is square on to the plate, and in a model a
  box, a capsule and a hull leave faster than the plate in 306 of 900 cases (O-4). Fix
  run 4 (D-021; its report: `git show 34a57de:docs/phases/phase-01/NOTES.md`):
  AT-10-08's upper speed bound is PROVISIONAL for a box, a capsule and a hull; the
  corner cases of AT-08-03's stay range are PROVISIONAL; AT-08-01 has its near-side
  term; `ACCEPTANCE.md` section 1 has the table of PROVISIONAL items; the
  plain-language page was written.
- Next run type: **your choice.** I recommend: answer the questions in NOTES.md (what to
  do about the cases of AT-08-03 that still fail at 60 Hz, O-5, and my reading of your
  STOP), then a fresh-context review of fix runs 2 to 5 before you lock anything. The
  same author wrote the text and all five sets of fixes.
- Approved phases: 0 (commit 527368d, tag `phase-00-approved`). Lock code at the start and
  at the end of every Phase 1 run so far, fix run 5 included: 31e24c88135d.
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
    PC, so Clippy has never run on the lint list.
- **What Phase 1 has produced** (all proposals until you approve; everything the fix runs
  changed is unreviewed):
  - `docs/spec/ARCHITECTURE.md`, `MATH.md`, `DETERMINISM.md`, `NETCODE.md`, `FFI.md`,
    `ACCEPTANCE.md`; `docs/benchmarks/BENCHMARKS.md` (a plan; every result says NOT RUN).
  - `docs/spec/ACCEPTANCE.md` has the two kill tests (section 2) and 93 tests (section 3):
    88 from the docs run and 5 added in the fix run. Fix run 2 added no test and removed
    none. It is protected and **not locked**.
  - `docs/spec/check_spec_math.py` and its saved output
    `docs/phases/phase-01/check_spec_math.out.txt`: 228 checks, all pass (42 after the
    docs run, 112 after the fix run, 171 after fix run 2, 198 after fix run 3, 203
    after fix run 4). Plain Python models of the formulas. Not engine code. Fix run 2
    added sections R (friction at the limit) and S (small rules and scenes) and put the
    sweep into the drop model of section F. Fix run 3 changed section R and added
    section T (AT-10-08's scene in three dimensions). Fix run 4 added five checks to
    section R (AT-08-01's near side). Fix run 5 added section U (the new friction
    rule: the error it leaves, its cost, the dense sweep, the stack), reproduced review
    3's M1 and M2 in section R, and made the checks that could not fail into real
    checks or into lines of output (finding m4; sections A to D and G to Q were not
    audited for that).
    **Several of its "ok" lines state a failure of the specified engine in the model**
    (O-1, O-4, O-5): "ok" there means the script reproduced the number the documents
    quote.
  - `docs/phases/phase-01/check_spec_docs.py` and its saved output
    `check_spec_docs.out.txt`: checks of the documents' text, one group per finding (R1
    to R22, N1 to N11, O1 to O3), one per item of fix run 4 (D21, O4, O1P, NEAR, PROV,
    PLAIN) and of fix run 5 (D22, RULE5, SWEEP5, T5, MINOR5, KEEP5, NOTES5), all pass; the
    count is in NOTES.md. MARKS checks that every block fix runs 3, 4 and 5 changed
    carries its mark. SELF checks the script itself (finding m3): no check may pass
    without reading a file as it is today; 37 that did were removed, and they are
    listed in NOTES.md as a limit.
    `check_spec_docs.numbers.txt` lists every number that a test lost or gained since
    the docs run, `check_spec_docs.numbers2.txt` since the text that review 2 read,
    `check_spec_docs.numbers3.txt` since the end of fix run 2,
    `check_spec_docs.numbers4.txt` since the end of fix run 3, and
    `check_spec_docs.numbers5.txt` since the end of fix run 4.
  - `docs/phases/phase-01/DECISIONS-FOR-ANDREW.md` (fix run 4; brought up to date in
    fix run 5): D-009 to D-022 in plain language. A summary; `docs/DECISIONS.md` is
    right where the two differ.
  - `docs/phases/phase-01/P01-brief.patch`: the brief wording for BC-01 to BC-04 (accepted)
    and BC-36 (proposed, its own block). The fix run removed one wrong tag and computed
    its two result hashes again. **Not applied.**
  - `docs/phases/phase-01/P01-fresh-context-REVIEW.md`: the review of the first text.
    `P01-fresh-context-REVIEW-2.md`: the review of the first fix run (FAIL).
    `P01-fresh-context-REVIEW-3.md`: the review of fix runs 2 to 4 (FAIL).
- **Results you should know before reading the specs:**
  1. The rotation method Phase 0 named as the leading option (the implicit gyroscopic step)
     lost 30% of the rotation energy in 10 s at 60 Hz in a model. The specs propose a
     different rule (D-011). The fix run found that the first text of that rule was wrong
     for bodies whose principal axes are tilted, and corrected it.
  2. Soft contacts rest a few millimetres deep under load, by a formula (MATH.md 8.3).
     Joints sag by the same formula. The 15-box limit of 10 mm, the kill test's 5 mm and
     the 100:1 chain (14.9 mm against 20 mm) leave little room. This engine may fail them
     at first. That would be reported.
  3. Kill test KT-3 parts B and C, as first written, could not be passed by any correct
     engine (review R1). The grabbers now hold the cube at fixed "carry anchors". D-002's
     pass rule and its numbers are unchanged. The kill tests have no varied runs, and
     their numbers and rules were fixed before any engine result exists (D-015).
  4. The fix run redesigned continuous collision (D-017) and changed friction to one 2x2
     solve per contact point (D-018). D-017 has a cost that is not measured: at 60 Hz
     almost every body moving faster than 1.2 m/s is swept.
  5. Review 2 showed that D-018's rule at the friction limit was wrong: a correct box
     failed AT-08-04 in 53 of 63 runs. By your decision (D-019) a sliding point now gets
     its friction against its slip. In the model all 63 runs pass with the test's limits
     unchanged. The rule needed a third branch for points that are not sliding, or
     static friction was lost; and the review's other option (the exact one-point law)
     does at least as well in every model. **Review 3 then showed that the
     three-branch rule fails judged stay cases of AT-08-03 (M1) and that its third
     branch is not where the exact law ends (M2). By your decision of 2026-12-04
     (D-022) the rule at the limit is now that other option, the exact one-point
     law, by five Newton steps.** AT-08-04 still passes all 63 modelled runs.
  6. A swept ball reports an impact speed above the ideal fall's (review 2, N2). I did
     **not** take your preferred fix (report the closing speed at the moment of the hit):
     it needs new state in the snapshot and the hash, which is yours to approve first
     (D-019, NOTES.md question 3). AT-13-07 has a derived upper bound instead,
     `v + (1 - 1/(2 n_sub)) g h_tick`, and a new equality that pins the reported speed.
  7. **Three tests are expected to fail in part with the engine as specified** (models
     only). AT-10-08: a box, a capsule and a hull pushed by a fast kinematic plate
     leave faster than the plate (O-4); PROVISIONAL by your decision D-021. AT-08-03
     (O-1): with the friction rule of D-022 it passes at 120 Hz in the model, and at
     60 Hz a few of the tallest boxes near the end of the stay range still fail: 8 of
     240 at the corner, which are PROVISIONAL by D-021, and 3 of 710 off the corner,
     which are judged. **So not everything the model fails is PROVISIONAL.** AT-09-01
     (O-5, new in fix run 5): the stack of 15 cubes does not rest; it is judged. By
     your decision of 2026-12-04 (D-023, point 3; unreviewed (fix run 6)) it is a
     **known limit for Phase 9**: nothing was changed for it, and the list "In Phase
     9" below has it. No number of any of the three tests changed.
  8. Friction now has one flag of state per contact point (`MATH.md` 9.3, fix run 3). It
     is in the manifold record, both snapshot kinds and the hash.
- Decided by you (each is in `docs/DECISIONS.md` with "Approved by user: yes"): D-001 to
  D-008, D-019 (2026-12-03: your decisions on N1 and N2, three points; what I chose
  inside them is listed there as not yet approved), D-020 (2026-12-03: your four
  points on O-1 to O-3; what I chose inside them is listed there as not yet approved)
  D-021 (2026-12-04: your five points on O-4, O-1, AT-08-01, AT-08-03 and the
  table; what I chose inside them is listed there as not yet approved) and
  D-022 (2026-12-04: your five points on review 3's findings; what I chose inside them
  is listed there as not yet approved).
  D-008 (2026-12-02): the "explain" clause is out of gate item E10; D-007's sentence
  that it stays no longer stands.
- **Proposed, waiting for your yes or no** (each "Approved by user: not yet"). "Fix run"
  marks an entry that the fix run changed or added; that text is marked
  "unreviewed (fix run)" in the file. Fix run 4 changed none of them. Fix run 5
  rewrote point 1 of D-018 on your order, added item 20 to D-015 and added a note
  each to D-014 and D-017.
  `docs/phases/phase-01/DECISIONS-FOR-ANDREW.md` says for each, in plain language, what
  it decides, what a no means and what I recommend:
  - D-009: `phys_toolkit` is a separate crate and keeps no state.
  - D-010: a full pair or contact buffer refuses the step with the world unchanged.
    **This reverses BC-25's suggestion** (drop contacts in a fixed order and report).
    Fix run: a note (sleeping manifolds count toward capacity; fixed limits return
    `InvalidArgument`).
  - D-011: free rotation by a splitting rule, not the implicit gyroscopic step. Fix run:
    the orientation update, and one turn for bodies with three equal moments.
  - D-012: narrow-phase without EPA (the brief lists EPA among things to specify).
  - D-013: two snapshot formats; the tree's shape and the islands are derived, not saved.
    Fix run: a note (what the state holds changed in four places).
  - D-014: the solver comparison criteria, fixed before any prototype. Fix run: each
    candidate's own settings, a fixed 4 ms budget, the ranking and the tie rule.
  - D-015: the kill-test numbers, with **twenty** stated differences from D-002's text
    (seven from the docs run, five from the fix run, seven listed in fix run 2: six that
    the text already had and the list did not, and the spring as a stiffness).
  - D-016: tools and smaller choices. Fix run: the tools' licenses. `cbindgen` is MPL-2.0.
  - D-017 (new in the fix run): continuous collision.
  - D-018 (new in the fix run): friction as one 2x2 solve; the stored friction impulse is
    a world vector. Fix run 2 rewrote its point 1 (the rule at the limit, three
    branches) after D-019. Fix run 3 changed its point 3 (static or kinetic: two tick
    starts, one flag of state) after D-020. Fix run 5 rewrote point 1 again after
    D-022: the exact law for one point. The law is your decision; how it is written
    out (five Newton steps) waits for your yes.
- **Locked files: none was touched,** in the docs run or in the fix run. Changes that wait
  for you to make by hand:
  - `docs/BRIEF.md`: apply `docs/phases/phase-01/P01-brief.patch` (its first lines say how,
    and how to leave out BC-36), then lock again. The lock code changes.
  - `CLAUDE.md` line 4 still says "The user must be able to explain every part of it."
    (BC-37, proposed, no patch). Until you change it, CLAUDE.md and D-008 disagree, and
    Claude Code follows D-008.
- The Phase 0 patch (`docs/phases/phase-00/P00-locked-files.patch`) is **applied and
  locked** (commit ae58d3d). Its header says so. The lint list in the locked file has
  66 entries.
- **`docs/spec/ACCEPTANCE.md` is ready for you to read, not yet to trust.** Review 3 read
  fix runs 2 to 4 and failed them. Its findings are fixed in the text, except that the
  corner cases stay PROVISIONAL as you ordered when the sweep is not clean; nobody has
  read fix run 5. Section 10 has the open points: item 13 (O-1, with the sweep), item
  14 (O-2), item 17 (O-3 and O-4) and item 20 (O-5, new). The end of its section 1 has
  the two PROVISIONAL items. **G2.7 must not run before this file is locked.**
- Waiting on: you.
  1. Answer the questions in `docs/phases/phase-01/NOTES.md`: my reading of your STOP;
     what to do about the stay cases of AT-08-03 that still fail at 60 Hz in the model;
     O-5 (the stack of 15); the five steps and their cost; then the questions that are
     open since the earlier fix runs. Then decide whether fix runs 2 to 5 get a
     fresh-context review (recommended).
  2. Read `docs/spec/ACCEPTANCE.md`: section 2 (the kill tests), section 10, and D-015
     with its twenty differences. Then lock the file with your outside copy of the gate,
     or say what to change. `gate.py check` reports "NEEDS YOUR APPROVAL" until then.
  3. Decide D-009 to D-018, BC-36 and BC-37. D-017 and D-018 are design changes made in
     the fix run; D-018's rule at the limit was rewritten in fix run 2 and, on your
     order, in fix run 5. CLAUDE.md
     rule 13 says such a change needs your yes. The plain-language page
     `docs/phases/phase-01/DECISIONS-FOR-ANDREW.md` is written for this step.
  4. Apply `P01-brief.patch` and lock again.
  5. Make a report with your outside copy of the gate (phase 1), and have the run reviewed
     or approve it yourself. The gate's DIFF file leaves out `docs/phases/`, so attach the
     patch file, NOTES.md and the check script there yourself if the reviewer should see
     them.
  6. Post the five developer questions at the end of `docs/DECISIONS.md` and bring back the
     answers, or the fact that nobody answered. (Open since Phase 0.)
  7. Approve Phase 1 (lock, commit, tag: `docs/prompts/PROMPTS.md`, Part 2), or say what is
     missing.
- Open BLOCKED items: **none.** Fix run 5 stopped at point 3 of D-022, as that point
  orders when the sweep is not clean. That is the ordered stop, with its numbers in
  NOTES.md; it is not a block. The one BLOCKED item of fix run 3 (AT-10-08's upper
  speed bound for a box, a capsule and a hull: O-4) is decided for now by D-021, point
  1: the bound is PROVISIONAL for those shapes and Phase 8 has to set it.
- Before Phase 2:
  - **G2.7 must report this engine's expected result next to the outside engines'
    results** (your decision of 2026-12-04, D-023, point 1 c; unreviewed (fix run 6)).
    **The engine as `MATH.md` specifies it is expected to FAIL KT-2's run with 20 cubes,
    by tipping over at the settle check** (review 4's model and statics: a stack of
    0.5 m cubes stands up to 12 cubes with contacts at 30 Hz and up to 19 at 60 Hz; the
    project's model, check script V, agrees). The run with 10 cubes settles in the
    model. It is a known limit for Phase 9. **The G2.7 decision between Path A and Path
    B must take into account that our own design is expected to fail this run too.**
  - Install Rust on this PC (`rustc` and `cargo` were not found on 2026-12-02).
  - Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet. Name it when you start
    the Phase 2 runs, or point to this line.
  - **The 8 deferred lint entries** (`gamma`, `ln_gamma`, `erf`, `erfc`, for `f32` and
    `f64`). Once the toolchain is pinned, test whether Clippy takes them, with or without
    `allow-invalid`, and bring the result to you. Adding them is one more change to the
    locked lint file `tools/gate/core-clippy.toml`. No roadmap item and no prompt says
    this, so it lives here (D-004).
  - The tests found missing in Phase 1 (ACCEPTANCE.md section 6), and the five tests added
    in the fix run, have no gate number. If you want the gate to enforce them, the roadmap
    (locked) needs lines for them.
- Before Phase 5: Unity 6000.6.3f1 is not installed, by your decision (D-007). On 6000.3
  alone the backend spike will most likely end in "registers but cannot be selected"
  (BRIEF_CHANGES.md BC-21, not decided). The question comes back then.
- Before Phase 8: the contact softness and slop defaults (MATH.md 1 and 8.3) are
  [PROPOSED]. The solver comparison (MATH.md 8.7) decides them together with the solver.
  Its value lists and its 4 ms budget are fixed now (D-014). If you want other values,
  change them before Phase 8 starts, not after.
- **In Phase 8: settle the PROVISIONAL items** (your decisions of 2026-12-04, D-021 and
  D-023; unreviewed (fix run 4) and, for item 3, unreviewed (fix run 6)). The roadmap is
  locked and has no line for this, so the reminder lives here, in D-021 and in D-023.
  `docs/spec/ACCEPTANCE.md` section 1 has the table: three rows.
  1. **AT-10-08, the upper speed bound for a box, a capsule and a hull.** Phase 8 sets
     it from the prototypes of gate G8.1. For that the prototypes have to run
     AT-10-08's scene with those three shapes square on, as a measurement beside the
     comparison (no hurdle, not ranked). The Phase 8 plan run must write that down.
  2. **AT-08-03, the stay cases at the corner of the stay range** (`tan(theta) = 0.9
     mu_s`, `mu_k = 0.5 mu_s`, `b / c = 1.5 tan(theta)`). Left as a known limit (O-1).
     Phase 8 revisits them with the prototypes, before its own gate is reported: that
     gate runs AT-08-03. Only the corner itself is marked. A stay case near it is
     judged in full, and scene 5 of the solver comparison is not PROVISIONAL.
     Fix run 5 (unreviewed (fix run 5)): with the friction rule of D-022 the model
     fails 8 of 240 corner cases at 60 Hz and none at 120 Hz, and 3 of 710 judged
     cases off the corner at 60 Hz.
     Fix run 6 (unreviewed (fix run 6)): counted with the contact depth read as
     `MATH.md` 8.4 writes it, 3 of 240 corner cases fail at 60 Hz and none at 120 Hz.
     This row was not changed by D-023; item 3 overlaps it.
  3. **AT-08-03, at 60 Hz ticks: the group of stay cases that fails in the model**
     (your decision of 2026-12-04, D-023, point 2; unreviewed (fix run 6)): box height
     within 6% of the tallest allowed, slope under 19 degrees, `tan(theta) / mu_s`
     above 0.86. Counted as `MATH.md` 8.4 writes the contact depth, 5 of 950 modelled
     stay cases fail at 60 Hz, all in this group, and 0 of 950 at 120 Hz. 121 of the
     950 cases are in the group; outside it 0 of 829 fail. The same cases are judged
     at 120 Hz. Phase 8 settles it with the prototypes, before its own gate is
     reported.
  An item is settled when you have decided it and DECISIONS.md records it. Until then
  it is measured and reported, and it is neither a pass nor a failure.
- **In Phase 9: deal with the known limits** (your decisions of 2026-12-04, D-023;
  unreviewed (fix run 6)). This is the Phase 9 reminder list. The roadmap is locked and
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
- Later (your list of 2026-12-02; not part of Phase 0 or 1):
  - P25: LEGO Voyagers as a numbered problem in PROBLEMS.md.
  - A proper assessment of Klotho (only its README was read).
  - A proper assessment of Photon's Quantum Friendslop sample (run it; read the remaining
    Quantum pages).
- Still open in `docs/research/BRIEF_CHANGES.md`: BC-05 to BC-31, BC-33 (on hold) and BC-34.
  Phase 1 took positions on several of them inside the specs (for example BC-17 and
  BC-25); none is decided until you say so. BC-36 and BC-37 are proposed.
- Evidence that is not in the project: the first Phase 0 run's saved page copies and its
  reviewer's full report are in Windows temp folders (paths in
  `docs/phases/phase-00/P00-run-03-REVIEW.md`). The throwaway clones used to check
  `P01-brief.patch` are in a temp folder too; the scripts that made them are in
  `docs/phases/phase-01/logs/`, which git ignores. Copy what you want to keep.
