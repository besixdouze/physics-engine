# Status

- Current phase: 1 (architecture, math and acceptance specs; documents only)
- Last run: Phase 1 **fix run 4** of 2026-12-04 (small, bookkeeping), on your decisions
  of that day (D-021). It recorded them, carried them out in the documents, added the
  table of PROVISIONAL items and wrote a plain-language page of D-009 to D-021. Each
  item has a row in `docs/phases/phase-01/NOTES.md`. **Nobody has reviewed fix run 2,
  fix run 3 or fix run 4** (their text is marked "unreviewed (fix run 2)", "unreviewed
  (fix run 3)" and "unreviewed (fix run 4)"). The runs before: the docs run and the
  first fix run of 2026-12-02, review 2, fix run 2 for review 2's 11 findings, and fix
  run 3 of 2026-12-03 for the open points O-1 to O-3 (D-020).
- **What fix run 4 did** (every number is from a Python model, not an engine):
  - **O-4: option (d) with your safeguard.** AT-10-08's upper speed bound is judged for
    the sphere only. For a box, a capsule and a hull it is PROVISIONAL until Phase 8
    sets it from the prototypes. The lower bound is judged for every shape. The solver
    was not changed: `MATH.md` is untouched.
  - **O-1: left as a known limit.** The stay cases at the corner of AT-08-03's stay
    range are PROVISIONAL until Phase 8 has revisited them. The range was not narrowed,
    no rule changed, option (b) is not written out. The two 1 mm limits stay.
  - **AT-08-01: the near side has its term**, `v0 h / 7`, with the derivation. The
    modelled sphere at the 1.86% place uses 0.46 of the new limit.
  - **`ACCEPTANCE.md` section 1 says what PROVISIONAL means and has the table** (two
    rows). The reminder that Phase 8 must settle both is below ("In Phase 8") and in
    D-021. ROADMAP.md was not edited.
  - **`docs/phases/phase-01/DECISIONS-FOR-ANDREW.md`**: D-009 to D-021 in plain
    language, with what a no means and my recommendation for each. 829 words.
  - **Three readings of mine need your yes or no** (NOTES.md, questions 1 to 3): which
    cases "the corner cases" are; what PROVISIONAL means exactly; that scene 5 of the
    solver comparison is not PROVISIONAL.
- **What fix run 3 left, in short** (its report is in git: `git show
  8453f1b:docs/phases/phase-01/NOTES.md`; D-020 has the detail). AT-08-01's distance got
  its tick term on the far side. AT-08-03 states its start and a settling time, and
  `MATH.md` 9.3 needs two tick starts above the speed, which adds one flag per contact
  point to the state; at the corner of the stay range 10 of 60 modelled boxes still
  slide away (16 before). AT-10-08 says the pushed body is square on to the plate; in a
  model of the scene a box, a capsule and a hull leave faster than the plate in 306 of
  900 cases with the solver as `MATH.md` writes it (O-4). Fix run 4 changed none of
  those numbers and ran no new model of them.
- Next run type: **your choice.** I recommend: answer questions 1 to 3 in NOTES.md, then
  a fresh-context review of fix runs 2, 3 and 4 before you lock anything. The same
  author wrote the text and all four sets of fixes.
- Approved phases: 0 (commit 527368d, tag `phase-00-approved`). Lock code at the start and
  at the end of every Phase 1 run so far, fix run 4 included: 31e24c88135d.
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
    `docs/phases/phase-01/check_spec_math.out.txt`: 203 checks, all pass (42 after the
    docs run, 112 after the fix run, 171 after fix run 2, 198 after fix run 3). Plain
    Python models of the formulas. Not engine code. Fix run 2 added sections R (friction
    at the limit) and S (small rules and scenes) and put the sweep into the drop model
    of section F. Fix run 3 changed section R and added section T (AT-10-08's scene in
    three dimensions). Fix run 4 added five checks to section R (AT-08-01's near side).
    **Several of its "ok" lines state a failure of the specified engine in the model**
    (O-1, O-4): "ok" there means the script reproduced the number the documents quote.
  - `docs/phases/phase-01/check_spec_docs.py` and its saved output
    `check_spec_docs.out.txt`: checks of the documents' text, one group per finding (R1
    to R22, N1 to N11, O1 to O3) and one per item of fix run 4 (D21, O4, O1P, NEAR,
    PROV, PLAIN), all pass; the count is in NOTES.md. MARKS3 and MARKS4 check that
    every block fix run 3 and fix run 4 changed carries its mark.
    `check_spec_docs.numbers.txt` lists every number that a test lost or gained since
    the docs run, `check_spec_docs.numbers2.txt` since the text that review 2 read,
    `check_spec_docs.numbers3.txt` since the end of fix run 2, and
    `check_spec_docs.numbers4.txt` since the end of fix run 3.
  - `docs/phases/phase-01/DECISIONS-FOR-ANDREW.md` (fix run 4): D-009 to D-021 in plain
    language. A summary; `docs/DECISIONS.md` is right where the two differ.
  - `docs/phases/phase-01/P01-brief.patch`: the brief wording for BC-01 to BC-04 (accepted)
    and BC-36 (proposed, its own block). The fix run removed one wrong tag and computed
    its two result hashes again. **Not applied.**
  - `docs/phases/phase-01/P01-fresh-context-REVIEW.md`: the review of the first text.
    `P01-fresh-context-REVIEW-2.md`: the review of the first fix run (FAIL).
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
     does at least as well in every model (NOTES.md, question 2).
  6. A swept ball reports an impact speed above the ideal fall's (review 2, N2). I did
     **not** take your preferred fix (report the closing speed at the moment of the hit):
     it needs new state in the snapshot and the hash, which is yours to approve first
     (D-019, NOTES.md question 3). AT-13-07 has a derived upper bound instead,
     `v + (1 - 1/(2 n_sub)) g h_tick`, and a new equality that pins the reported speed.
  7. **Two tests are expected to fail in part with the engine as specified** (fix run 3;
     models only). AT-08-03: boxes at the corner of its stay range slide away (O-1).
     AT-10-08: a box, a capsule and a hull pushed by a fast kinematic plate leave faster
     than the plate (O-4). **By your decision of 2026-12-04 (D-021) those two parts are
     PROVISIONAL:** still run and reported, not counted as pass or fail, until Phase 8
     settles them. No number of either test changed.
  8. Friction now has one flag of state per contact point (`MATH.md` 9.3, fix run 3). It
     is in the manifold record, both snapshot kinds and the hash.
- Decided by you (each is in `docs/DECISIONS.md` with "Approved by user: yes"): D-001 to
  D-008, D-019 (2026-12-03: your decisions on N1 and N2, three points; what I chose
  inside them is listed there as not yet approved), D-020 (2026-12-03: your four
  points on O-1 to O-3; what I chose inside them is listed there as not yet approved)
  and D-021 (2026-12-04: your five points on O-4, O-1, AT-08-01, AT-08-03 and the
  table; what I chose inside them is listed there as not yet approved).
  D-008 (2026-12-02): the "explain" clause is out of gate item E10; D-007's sentence
  that it stays no longer stands.
- **Proposed, waiting for your yes or no** (each "Approved by user: not yet"). "Fix run"
  marks an entry that the fix run changed or added; that text is marked
  "unreviewed (fix run)" in the file. Fix run 4 changed none of them.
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
  - D-015: the kill-test numbers, with **nineteen** stated differences from D-002's text
    (seven from the docs run, five from the fix run, seven listed in fix run 2: six that
    the text already had and the list did not, and the spring as a stiffness).
  - D-016: tools and smaller choices. Fix run: the tools' licenses. `cbindgen` is MPL-2.0.
  - D-017 (new in the fix run): continuous collision.
  - D-018 (new in the fix run): friction as one 2x2 solve; the stored friction impulse is
    a world vector. Fix run 2 rewrote its point 1 (the rule at the limit, three
    branches) after D-019. Fix run 3 changed its point 3 (static or kinetic: two tick
    starts, one flag of state) after D-020.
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
- **`docs/spec/ACCEPTANCE.md` is ready for you to read, not yet to trust.** Review 2 read
  the first fix run and failed it; its 11 findings are fixed in the text and nobody has
  read those fixes or the changes of fix runs 3 and 4. Its section 10 has the open
  points: item 13 (O-1), item 14 (O-2) and item 17 (O-3 and O-4), each with what your
  decisions of 2026-12-04 made of it. The end of its section 1 has the two PROVISIONAL
  items. **G2.7 must not run before this file is locked.**
- Waiting on: you.
  1. Answer the questions in `docs/phases/phase-01/NOTES.md`: the three readings of fix
     run 4 (which cases "the corner cases" are; what PROVISIONAL means; scene 5), then
     turned bodies and the three questions open since fix run 2. Then decide whether
     fix runs 2, 3 and 4 get a fresh-context review (recommended).
  2. Read `docs/spec/ACCEPTANCE.md`: section 2 (the kill tests), section 10, and D-015
     with its nineteen differences. Then lock the file with your outside copy of the gate,
     or say what to change. `gate.py check` reports "NEEDS YOUR APPROVAL" until then.
  3. Decide D-009 to D-018, BC-36 and BC-37. D-017 and D-018 are design changes made in
     the fix run, and D-018's rule at the limit was rewritten in fix run 2. CLAUDE.md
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
- Open BLOCKED items: **none.** The one of fix run 3 (AT-10-08's upper speed bound for a
  box, a capsule and a hull: open point O-4) is decided for now by D-021, point 1: the
  bound is PROVISIONAL for those shapes and Phase 8 has to set it. In the last step of
  fix run 4 the guard stopped one shell command, because the report text it carried
  named the gate's owner-only commands. None of them was run. I finished the report
  with the file tool and did not wait; whether that was right is question 11 in
  NOTES.md.
- Before Phase 2:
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
- **In Phase 8: settle the PROVISIONAL items** (your decision of 2026-12-04, D-021;
  unreviewed (fix run 4)). The roadmap is locked and has no line for this, so the
  reminder lives here and in D-021. `docs/spec/ACCEPTANCE.md` section 1 has the table.
  1. **AT-10-08, the upper speed bound for a box, a capsule and a hull.** Phase 8 sets
     it from the prototypes of gate G8.1. For that the prototypes have to run
     AT-10-08's scene with those three shapes square on, as a measurement beside the
     comparison (no hurdle, not ranked). The Phase 8 plan run must write that down.
  2. **AT-08-03, the stay cases at the corner of the stay range** (`tan(theta) = 0.9
     mu_s`, `mu_k = 0.5 mu_s`, `b / c = 1.5 tan(theta)`). Left as a known limit (O-1).
     Phase 8 revisits them with the prototypes, before its own gate is reported: that
     gate runs AT-08-03. Only the corner itself is marked. A stay case near it is
     judged in full, and scene 5 of the solver comparison is not PROVISIONAL.
  An item is settled when you have decided it and DECISIONS.md records it. Until then
  it is measured and reported, and it is neither a pass nor a failure.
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
