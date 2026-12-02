# Status

- Current phase: 0
- Last run: Phase 0 fix run, finished 2026-12-01 (evening), for the review
  `docs/phases/phase-00/P00-run-03-REVIEW.md`. Before it: Phase 0 docs run 01, the same day.
- Next run type: none planned. Phase 0 waits for your decisions and your approval. After that:
  the Phase 1 docs run.
- Approved phases: none
- Decided by you on 2026-12-01 (recorded in `docs/DECISIONS.md`):
  - D-003 confirmed (machine, Unity 6000.3, platforms).
  - D-004: the extended lint list is accepted. **Not applied:** the file is locked.
  - D-005: BC-32 accepted (kill tests on outside engines in Phase 2). **Not applied:**
    `docs/ROADMAP.md` is locked. BC-33 is on hold.
  - You will post the five developer questions.
- Waiting on: you.
  1. Make a new report with your outside copy of the gate (type `docs`), then have it reviewed
     or approve it yourself.
  2. Decide D-001. Recommendation: still CHANGE. As a product the case is **not shown**
     (uniqueness fails on paper; demand is unknown; no kill test has been run). Continue as a
     learning and resume engine with no "unique" claims. Read first: Photon ships a playable
     sample game of exactly this genre, "Quantum Friendslop" (COMPARISON.md section 2).
  3. Decide D-002. After the fix run: two candidates are weakened and one is expected to fall.
     For the network lab every part exists in public; only a published measurement was not
     found. For carrying, a one-holder version exists as Photon's sample; several holders of
     one object was not found.
  4. Apply the two accepted changes to locked files yourself (or unlock each for one run), then
     lock again and write down the new lock code:
     - `tools/gate/core-clippy.toml`: the exact text is in `docs/research/BRIEF_CHANGES.md`,
       BC-35. It is untested, and its `allow-invalid` fields are my addition, not part of the
       list you accepted (D-004).
     - `docs/ROADMAP.md`: the exact line for G2.7 is in `docs/DECISIONS.md`, D-005.
  5. Decide BC-33 (a first small lab on an outside engine). You put it on hold until the lab's
     neighbors were corrected. They were corrected twice in the fix run, the second time after
     its own second review (COMPARISON.md section 5a; note under BC-33).
  6. Decide the other proposals in `docs/research/BRIEF_CHANGES.md`. BC-01 to BC-04 fix things
     that are wrong in the brief today. BC-34 would make the developer answers a gate item of
     Phase 1.
  7. Post the five developer questions at the end of `docs/DECISIONS.md` and bring back the
     answers, or the fact that nobody answered.
  8. Gate item E10: section 9 of your run 03 report says you cannot yet explain the phase's
     main idea. The plain-language part of `docs/phases/phase-00/NOTES.md` is written for that.
- **Unreviewed text.** The fix run ended with a second review, as asked. That review found 15
  things, and I corrected them after checking each against its source. Nobody has reviewed
  those last corrections. They are marked "(second review)" in the documents and listed in
  `docs/phases/phase-00/NOTES.md`.
- Open BLOCKED items: none
- Before Phase 1 is approved: fix the numbers in D-002 tests 2 and 3. They are still [PROPOSED],
  and the kill tests you accepted (G2.7) must not be tuned after seeing results.
- Before Phase 2: install Rust on this PC (`rustc` and `cargo` were not found on 2026-12-01).
  Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet.
- Before the Phase 5 Unity backend spike: install Unity 6000.6.3f1 or newer next to 6000.3
  (BRIEF_CHANGES.md BC-21).
- File outside the listed layout: `docs/research/check_formulas.py` (formula checks; it now
  also holds the tunneling check). Keep, move or delete as you prefer.
- Evidence that is not in the project: the first run's saved page copies and its reviewer's full
  report are in Windows temp folders (paths in the run 03 review). Copy them somewhere safe if
  you want to keep them.
