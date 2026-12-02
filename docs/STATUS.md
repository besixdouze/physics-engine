# Status

- Current phase: 0
- Last run: Phase 0 docs run of 2026-12-02, in two steps. Step 1 recorded your decisions and
  wrote the patch for the locked files (commit 0f30684). Step 2 applied your answers to its
  three questions: the lint list went from 74 entries to 66, and the patch was made again.
  Before it: the fix run of 2026-12-01 (evening) for
  `docs/phases/phase-00/P00-run-03-REVIEW.md`.
- Next run type: none planned. Phase 0 waits for your approval. After that: the Phase 1 docs
  run, which starts with the second patch (see "Open for the start of Phase 1").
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
  - D-004: the extended lint list (BC-35), with 66 entries. Not to be applied now. The 8
    entries for `gamma`, `ln_gamma`, `erf` and `erfc` are deferred to Phase 2, when the pinned
    toolchain exists.
  - D-005: BC-32 accepted and placed inside Phase 2 as G2.7. BC-33 on hold until the BC-32
    results and the first developer answers. BC-34 not decided. BC-01 to BC-04 accepted; I
    read them in full first (BRIEF_CHANGES.md section 9).
  - D-006: the priorities above. The requirement that you can explain every part stays.
  - D-007: `docs/research/check_formulas.py` stays where it is. Unity 6000.6.3f1: not now.
    README.md is left as it is. The brief wording for BC-01 to BC-04 and BC-36 goes in a
    second patch at the start of Phase 1.
- **Not applied.** These files are locked and I did not touch them:
  - `docs/ROADMAP.md` (the G2.7 line) and `tools/gate/core-clippy.toml` (the lint list, from
    18 entries to 66): the exact change is `docs/phases/phase-00/P00-locked-files.patch`. Its
    first lines say how to apply it and what was checked. This is its second version. If you
    saved a copy of the first one (74 entries, commit 0f30684), do not apply that copy.
    NOT TESTED: whether Clippy accepts the list (no Rust on this PC).
  - `docs/BRIEF.md`: BC-01 to BC-04 are accepted, and their exact wording for the brief is
    not written yet. The brief also still says "It is a resume project" (BC-36, proposed).
    Both wait for the second patch.
- **Open for the start of Phase 1: the second patch.** It will hold the exact brief wording
  for BC-01 to BC-04 and BC-36 (your decision of 2026-12-02). It is not written yet.
  - What each item still needs is in `docs/research/BRIEF_CHANGES.md`, section 9.
  - Prompt 1 in `docs/prompts/PROMPTS.md` has no step for it. Name it when you start the
    Phase 1 run, or point to this line.
  - You apply it the same way as the first patch, and the lock code changes again.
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
  3. Post the five developer questions at the end of `docs/DECISIONS.md` and bring back the
     answers, or the fact that nobody answered.
  4. Gate item E10: your run 04 report says "skipped" for explaining the phase's main idea.
     The plain-language part of NOTES.md is written for that.
  5. Approve Phase 0 (lock, commit, tag: `docs/prompts/PROMPTS.md`, Part 2), or say what is
     missing.
- **Unreviewed text.** Two layers, and no independent review has looked at either:
  - The fix run of 2026-12-01 ended with a second review that found 15 things. I corrected
    them after checking each against its source. Those corrections are marked "(second
    review)" in the documents.
  - Everything written on 2026-12-02, in both steps: the approval lines and notes in D-001 to
    D-005, the new D-006 and D-007, the changes in BRIEF_CHANGES.md (with the 66-entry lint
    text), both versions of the patch file, this file and NOTES.md.
  The full list is in NOTES.md.
- Later (your list of 2026-12-02; not part of Phase 0):
  - P25: LEGO Voyagers as a numbered problem in PROBLEMS.md.
  - A proper assessment of Klotho (only its README was read).
  - A proper assessment of Photon's Quantum Friendslop sample (run it; read the remaining
    Quantum pages).
- Still open in `docs/research/BRIEF_CHANGES.md`: BC-05 to BC-31, BC-33 (on hold) and BC-34.
  BC-36 is proposed and waits for the second patch.
- Open BLOCKED items: none
- Before Phase 1 is approved: fix the numbers in D-002 tests 2 and 3. They are still
  [PROPOSED], and the kill tests (G2.7) must not be tuned after seeing results.
- Before Phase 2:
  - Install Rust on this PC (`rustc` and `cargo` were not found on 2026-12-02).
  - Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet.
  - **The 8 deferred lint entries** (`gamma`, `ln_gamma`, `erf`, `erfc`, for `f32` and `f64`).
    Once the toolchain is pinned, test whether Clippy takes them, with or without
    `allow-invalid`, and bring the result to you. Adding them is one more change to the
    locked lint file. No roadmap item and no prompt says this, so it lives here (D-004).
- Before Phase 5: Unity 6000.6.3f1 is not installed, by your decision (D-007). On 6000.3 alone
  the backend spike will most likely end in "registers but cannot be selected"
  (BRIEF_CHANGES.md BC-21, not decided). The question comes back then.
- Evidence that is not in the project: the first run's saved page copies and its reviewer's
  full report are in Windows temp folders (paths in the run 03 review). Copy them somewhere
  safe if you want to keep them.
