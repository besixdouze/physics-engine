# Status

- Current phase: 1 (architecture, math and acceptance specs; documents only)
- Last run: Phase 1 docs run of 2026-12-02. It did four housekeeping items first (D-008, the
  stale header of the Phase 0 patch, the second patch for the brief, the kill-test numbers),
  then wrote the six documents in `docs/spec/` and `docs/benchmarks/BENCHMARKS.md`.
  Details: `docs/phases/phase-01/NOTES.md`.
- Next run type: **fix**, for `docs/phases/phase-01/P01-fresh-context-REVIEW.md`. The
  Phase 1 docs run stopped at a usage limit before fixing what its review found.
- Approved phases: 0 (commit 527368d, tag `phase-00-approved`). Lock code at the start of
  this run: 31e24c88135d.
- **Your priorities** (D-006, set on 2026-12-02), in this order:
  1. Developer adoption: usable and fully functional for big indie co-op games, Unity first.
  2. The engine must be written from scratch.
  3. Your resume is not a goal. Plans are not made around your hours.
  The requirement that you can explain every part is dropped (D-008). Reviews carry that job.
- **Where the project stands on them:**
  - As a product that studios would adopt, the case is **NOT SHOWN** (D-001). It stays that
    until the kill tests have run (gate G2.7, in Phase 2).
  - **Path A** (own engine) or **Path B** (build on Box3D or Rapier) is **open** until the
    G2.7 results. The Phase 1 specs describe Path A. Each document has a section "Under
    Path B" that says which parts would be unused.
  - Nothing has been compiled or run. No engine code exists. Rust is not installed on this
    PC, so Clippy has never run on the lint list.
- **What Phase 1 produced** (all unreviewed by you; all proposals until you approve):
  - `docs/spec/ARCHITECTURE.md`, `MATH.md`, `DETERMINISM.md`, `NETCODE.md`, `FFI.md`,
    `ACCEPTANCE.md`; `docs/benchmarks/BENCHMARKS.md` (a plan; every result says NOT RUN).
  - `docs/spec/check_spec_math.py` and its saved output
    `docs/phases/phase-01/check_spec_math.out.txt`: 42 checks, all pass. Plain Python, not
    engine code.
  - `docs/phases/phase-01/P01-brief.patch`: the brief wording for BC-01 to BC-04 (accepted)
    and BC-36 (proposed, its own block). **Not applied.**
  - `docs/phases/phase-01/P01-fresh-context-REVIEW.md`: the fresh-context review. 22
    findings (1 blocker, 10 major, 11 minor). **None is fixed.**
- **Two results of this run that you should know before reading the specs:**
  1. The rotation method Phase 0 named as the leading option (the implicit gyroscopic step)
     lost 30% of the rotation energy in 10 s at 60 Hz in a model. The specs propose a
     different rule (D-011).
  2. Soft contacts rest a few millimetres deep under load, by a formula (MATH.md 8.3). The
     15-box limit of 10 mm and the kill test's 5 mm are reachable only with small slop or
     stiffer contacts. This engine may fail them at first. That would be reported.
- Decided by you (each is in `docs/DECISIONS.md` with "Approved by user: yes"): D-001 to
  D-008. D-008 (2026-12-02): the "explain" clause is out of gate item E10; D-007's sentence
  that it stays no longer stands.
- **Proposed in this run, waiting for your yes or no** (each "Approved by user: not yet"):
  - D-009: `phys_toolkit` is a separate crate and keeps no state.
  - D-010: a full pair or contact buffer refuses the step with the world unchanged.
    **This reverses BC-25's suggestion** (drop contacts in a fixed order and report).
  - D-011: free rotation by a splitting rule, not the implicit gyroscopic step.
  - D-012: narrow-phase without EPA (the brief lists EPA among things to specify).
  - D-013: two snapshot formats; the tree's shape and the islands are derived, not saved.
  - D-014: the solver comparison criteria, fixed before any prototype.
  - D-015: the kill-test numbers, with seven stated differences from D-002's text.
  - D-016: tools and smaller choices (proptest, cargo-fuzz, cbindgen, own math module, f32
    and a 4 km range, where the check script lives).
- **Locked files: none was touched.** Two changes wait for you to make by hand:
  - `docs/BRIEF.md`: apply `docs/phases/phase-01/P01-brief.patch` (its first lines say how,
    and how to leave out BC-36), then lock again. The lock code changes.
  - `CLAUDE.md` line 4 still says "The user must be able to explain every part of it."
    (BC-37, proposed, no patch). Until you change it, CLAUDE.md and D-008 disagree, and
    Claude Code follows D-008.
- The Phase 0 patch (`docs/phases/phase-00/P00-locked-files.patch`) is **applied and
  locked** (commit ae58d3d). Its header now says so. The lint list in the locked file has
  66 entries.
- **Unfinished, and it matters:** kill test KT-3 part C cannot be passed by a correct engine
  as written (review R1), and 69 of 88 tests lack a negative check (R8). Gate items G1.2
  and G1.6 are NOT MET. **Do not lock `docs/spec/ACCEPTANCE.md` and do not run G2.7 until
  a fix run has dealt with the review.** Item 1 below waits for that.
- Waiting on: you.
  1. Read `docs/spec/ACCEPTANCE.md`, section 2 first (the kill tests), and D-015. Then lock
     the file with your outside copy of the gate, or say what to change. `gate.py check`
     reports it as "protected and not yet locked" until then. **G2.7 must not run before
     this file is locked.**
  2. Decide D-009 to D-016, BC-36 and BC-37.
  3. Apply `P01-brief.patch` and lock again.
  4. Make a report with your outside copy of the gate (type `docs`, phase 1), and have the
     run reviewed or approve it yourself. The gate's DIFF file leaves out `docs/phases/`,
     so attach the patch file and NOTES.md yourself if the reviewer should see them.
  5. Post the five developer questions at the end of `docs/DECISIONS.md` and bring back the
     answers, or the fact that nobody answered. (Open since Phase 0.)
  6. Approve Phase 1 (lock, commit, tag: `docs/prompts/PROMPTS.md`, Part 2), or say what is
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
  - The tests found missing in Phase 1 (ACCEPTANCE.md section 6) have no gate number. If
    you want the gate to enforce them, the roadmap (locked) needs lines for them.
- Before Phase 5: Unity 6000.6.3f1 is not installed, by your decision (D-007). On 6000.3
  alone the backend spike will most likely end in "registers but cannot be selected"
  (BRIEF_CHANGES.md BC-21, not decided). The question comes back then.
- Before Phase 8: the contact softness and slop defaults (MATH.md 1 and 8.3) are
  [PROPOSED]. The solver comparison (MATH.md 8.7) decides them together with the solver.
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
