# Status

- Current phase: 0
- Last run: Phase 0 docs run of 2026-12-02. It records your decisions and prepares the patch
  for the locked files. Before it: the fix run of 2026-12-01 (evening) for
  `docs/phases/phase-00/P00-run-03-REVIEW.md`.
- Next run type: none planned. Phase 0 waits for your approval. After that: the Phase 1 docs
  run.
- Approved phases: none
- **Your priorities** (D-006, set on 2026-12-02), in this order:
  1. Developer adoption: usable and fully functional for big indie co-op games, Unity first.
  2. The engine must be written from scratch.
  3. Your resume is not a goal. Plans are not made around your hours.
- **Where the project stands on them:**
  - As a product that studios would adopt, the case is **NOT SHOWN** (D-001). It stays that
    until the kill tests have run (gate G2.7, in Phase 2). This is priority 1, and nothing
    gathered in Phase 0 supports it yet.
  - "From scratch" is a requirement. Claude Code does not drop it on its own.
  - **Path A** (own engine) or **Path B** (build on Box3D or Rapier): you decide after the
    BC-32 results. Until then the work follows Path A. Note the order: Phase 1 specifies an
    own engine before those results exist.
- Decided by you. Each is in `docs/DECISIONS.md` with "Approved by user: yes":
  - D-001: CHANGE, accepted as written (2026-12-02).
  - D-002: the three candidate differentiators, accepted as written (2026-12-02). Their
    numbers are still [PROPOSED].
  - D-003: machine, Unity 6000.3, platforms (2026-12-01, and again 2026-12-02).
  - D-004: the extended lint list (BC-35). Not to be applied now. The `allow-invalid` fields
    stay out until Phase 2.
  - D-005: BC-32 accepted and placed inside Phase 2 as G2.7. BC-33 on hold until the BC-32
    results and the first developer answers. BC-34 not decided. BC-01 to BC-04 accepted; I
    read them in full first (BRIEF_CHANGES.md section 9).
  - D-006: the priorities above.
  - D-007: `docs/research/check_formulas.py` stays where it is. Unity 6000.6.3f1: not now.
- **Not applied.** These files are locked and I did not touch them:
  - `docs/ROADMAP.md` (the G2.7 line) and `tools/gate/core-clippy.toml` (the lint list): the
    exact change is `docs/phases/phase-00/P00-locked-files.patch`. Its first lines say how to
    apply it and what was checked. NOT TESTED: whether Clippy accepts the list (no Rust on
    this PC).
  - `docs/BRIEF.md`: BC-01 to BC-04 are accepted, and their exact wording for the brief is
    not written yet. The brief also still says "It is a resume project" (BC-36, proposed).
- Waiting on: you.
  1. Make a new report with your outside copy of the gate (type `docs`), then have it
     reviewed or approve it yourself. The gate's DIFF file leaves out `docs/phases/`, so
     attach the patch file yourself if the reviewer should see it. Make the report before you
     apply the patch, or after you have locked again: in between, the gate is RED.
  2. Read the patch file, apply it and lock again. The steps are in its first lines. One thing
     to know first: unlocking `core-clippy.toml` does not let Claude Code edit it, because the
     guard blocks everything under `tools/gate/`. Applying the patch by hand needs no unlock.
     The roadmap line should be in before the Phase 1 run, the lint list before the Phase 2
     build run.
  3. Answer the three questions in `docs/phases/phase-00/NOTES.md`: how I read "the
     allow-invalid fields stay out"; what README.md should say; and when the brief text for
     BC-01 to BC-04 and BC-36 should be written.
  4. Post the five developer questions at the end of `docs/DECISIONS.md` and bring back the
     answers, or the fact that nobody answered.
  5. Gate item E10: your run 04 report says "skipped" for explaining the phase's main idea.
     The plain-language part of NOTES.md is written for that.
  6. Approve Phase 0 (lock, commit, tag: `docs/prompts/PROMPTS.md`, Part 2), or say what is
     missing.
- **Unreviewed text.** Two layers, and no independent review has looked at either:
  - The fix run of 2026-12-01 ended with a second review that found 15 things. I corrected
    them after checking each against its source. Those corrections are marked "(second
    review)" in the documents.
  - Everything written on 2026-12-02: the approval lines and notes in D-001 to D-005, the new
    D-006 and D-007, the changes in BRIEF_CHANGES.md, the patch file, this file and NOTES.md.
  The full list is in NOTES.md.
- Later (your list of 2026-12-02; not part of Phase 0):
  - P25: LEGO Voyagers as a numbered problem in PROBLEMS.md.
  - A proper assessment of Klotho (only its README was read).
  - A proper assessment of Photon's Quantum Friendslop sample (run it; read the remaining
    Quantum pages).
- Still open in `docs/research/BRIEF_CHANGES.md`: BC-05 to BC-31, BC-33 (on hold), BC-34 and
  BC-36.
- Open BLOCKED items: none
- Before Phase 1 is approved: fix the numbers in D-002 tests 2 and 3. They are still
  [PROPOSED], and the kill tests (G2.7) must not be tuned after seeing results.
- Before Phase 2: install Rust on this PC (`rustc` and `cargo` were not found on 2026-12-02).
  Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet.
- Before Phase 5: Unity 6000.6.3f1 is not installed, by your decision (D-007). On 6000.3 alone
  the backend spike will most likely end in "registers but cannot be selected"
  (BRIEF_CHANGES.md BC-21, not decided). The question comes back then.
- Evidence that is not in the project: the first run's saved page copies and its reviewer's
  full report are in Windows temp folders (paths in the run 03 review). Copy them somewhere
  safe if you want to keep them.
