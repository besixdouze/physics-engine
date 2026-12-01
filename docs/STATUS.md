# Status

- Current phase: 0
- Last run: Phase 0 docs run 01, finished 2026-12-01 (interrupted once by a PC crash; no files
  were damaged)
- Next run type: fix run for Phase 0 if your review asks for one; otherwise Phase 1 docs run
  after you approve Phase 0
- Approved phases: none
- Waiting on: you.
  1. Make the Phase 0 report with your outside copy of the gate and have it reviewed.
  2. Decide D-001 in `docs/DECISIONS.md`. Recommendation: CHANGE. As a product the evidence says
     stop; continue only as a learning and resume engine plus a public network lab.
  3. Decide D-002 (three candidate differentiators: one stands narrowly, one is weakened, one is
     expected to fall) and confirm D-003.
  4. Decide the proposals in `docs/research/BRIEF_CHANGES.md`. BC-01 to BC-04 fix things that
     are wrong in the brief today. BC-32 to BC-34 change the roadmap: test other engines first,
     build a first lab early, and get developers' answers before Phase 1 is approved.
  5. Post the five developer questions in `docs/DECISIONS.md` and bring back the answers.
- Open BLOCKED items: none
- Before Phase 2: install Rust on this PC (`rustc` and `cargo` were not found on 2026-12-01).
- Before the Phase 5 Unity backend spike: install Unity 6000.6.3f1 or newer next to 6000.3
  (BRIEF_CHANGES.md BC-21).
- Proposed change to a locked config file: extend the math bans in `tools/gate/core-clippy.toml`
  (21 missing `f32` methods, their `f64` forms, and `min`, `max`, `clamp`, `mul_add`). Details in
  `docs/phases/phase-00/NOTES.md`.
- New file outside the listed layout: `docs/research/check_formulas.py` (formula checks; keep,
  move or delete as you prefer).
