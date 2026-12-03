# Status

- Current phase: 1 (architecture, math and acceptance specs; documents only)
- Last run: Phase 1 **fix run** of 2026-12-02, for the 22 findings of
  `docs/phases/phase-01/P01-fresh-context-REVIEW.md` (1 blocker, 10 major, 11 minor). Each
  finding has a change in the documents, a script output from before and one from after,
  and a row in `docs/phases/phase-01/NOTES.md`. **Nobody has reviewed the fixes.** The run
  before it was the Phase 1 docs run of the same day.
- Next run type: **your choice.** I recommend a fresh-context review of the fixed
  documents before you lock anything (NOTES.md, question 1). The fix run changed a lot of
  text, and the same author wrote the first text and the fixes.
- Approved phases: 0 (commit 527368d, tag `phase-00-approved`). Lock code at the start and
  at the end of the fix run: 31e24c88135d.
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
- **What Phase 1 has produced** (all proposals until you approve; everything the fix run
  changed is unreviewed):
  - `docs/spec/ARCHITECTURE.md`, `MATH.md`, `DETERMINISM.md`, `NETCODE.md`, `FFI.md`,
    `ACCEPTANCE.md`; `docs/benchmarks/BENCHMARKS.md` (a plan; every result says NOT RUN).
  - `docs/spec/ACCEPTANCE.md` has the two kill tests (section 2) and 93 tests (section 3):
    88 from the docs run and 5 added in the fix run. It is protected and **not locked**.
  - `docs/spec/check_spec_math.py` and its saved output
    `docs/phases/phase-01/check_spec_math.out.txt`: 112 checks, all pass (42 after the
    docs run). Plain Python models of the formulas. Not engine code.
  - `docs/phases/phase-01/check_spec_docs.py` (new in the fix run) and its saved output
    `check_spec_docs.out.txt`: 149 checks of the documents' text, one group per finding,
    all pass. `check_spec_docs.numbers.txt` lists every number that a test lost or gained
    in the fix run.
  - `docs/phases/phase-01/P01-brief.patch`: the brief wording for BC-01 to BC-04 (accepted)
    and BC-36 (proposed, its own block). The fix run removed one wrong tag and computed
    its two result hashes again. **Not applied.**
  - `docs/phases/phase-01/P01-fresh-context-REVIEW.md`: the review of the first text.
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
     solve per contact point (D-018). Both are new design decisions that no review has
     seen. D-017 has a cost that is not measured: at 60 Hz almost every body moving faster
     than 1.2 m/s is swept.
- Decided by you (each is in `docs/DECISIONS.md` with "Approved by user: yes"): D-001 to
  D-008. D-008 (2026-12-02): the "explain" clause is out of gate item E10; D-007's sentence
  that it stays no longer stands.
- **Proposed, waiting for your yes or no** (each "Approved by user: not yet"). "Fix run"
  marks an entry that the fix run changed or added; that text is marked
  "unreviewed (fix run)" in the file:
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
    a world vector.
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
- **`docs/spec/ACCEPTANCE.md` is ready for you to read, not yet to trust.** The blocker
  (R1) and the missing negative checks (R8) are fixed in the text. No second review has
  read the fixes. **G2.7 must not run before this file is locked.**
- Waiting on: you.
  1. Decide whether the fixed documents get a fresh-context review first (recommended).
  2. Read `docs/spec/ACCEPTANCE.md`: section 2 (the kill tests), section 10, and D-015
     with its nineteen differences. Then lock the file with your outside copy of the gate,
     or say what to change. `gate.py check` reports "NEEDS YOUR APPROVAL" until then.
  3. Decide D-009 to D-018, BC-36 and BC-37. D-017 and D-018 are design changes made in
     the fix run. CLAUDE.md rule 13 says such a change needs your yes.
  4. Apply `P01-brief.patch` and lock again.
  5. Make a report with your outside copy of the gate (phase 1), and have the run reviewed
     or approve it yourself. The gate's DIFF file leaves out `docs/phases/`, so attach the
     patch file, NOTES.md and the check script there yourself if the reviewer should see
     them.
  6. Post the five developer questions at the end of `docs/DECISIONS.md` and bring back the
     answers, or the fact that nobody answered. (Open since Phase 0.)
  7. Approve Phase 1 (lock, commit, tag: `docs/prompts/PROMPTS.md`, Part 2), or say what is
     missing.
- Open BLOCKED items: none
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
