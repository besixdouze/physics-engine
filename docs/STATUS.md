# Status

- Current phase: 1 (architecture, math and acceptance specs; documents only)
- Last run: Phase 1 **fix run 6** of 2026-12-04 and 2026-12-05, the last one before
  you lock, on your decisions of 2026-12-04 (D-023) about the fourth fresh-context review
  (`P01-fresh-context-REVIEW-4.md`: FAIL, one major finding, M1, and five minor ones,
  m1 to m5; gate items G1.8, E8 and E11 rated NOT MET). Each item has a row in
  `docs/phases/phase-01/NOTES.md`. **Nobody has reviewed fix run 6** (its text is
  marked "unreviewed (fix run 6)"). Review 4 read fix runs 2 to 5 and failed them on
  M1; it lists what it did not read. The runs before: the docs run and the first fix
  run of 2026-12-02, review 2, fix run 2 for its 11 findings, fix run 3 of 2026-12-03
  (D-020), fix run 4 of 2026-12-04 (D-021), review 3, fix run 5 (D-022) and review 4.
- **What fix run 6 did** (every number is from a Python model or from statics, not an
  engine; unreviewed (fix run 6)):
  - **KT-2's settle check measures each cube from its settled pose** (your point 1;
    review 4, M1): the settled pose is the cube's centre at the end of tick 60 of the
    settle, the same tick for every engine, and at the end of the settle the centre
    must be within 0.05 m of it. The 0.05 m, the stack heights (10 and 20) and every
    other number and rule of KT-2 and KT-3 are unchanged. The static sink that is no
    longer counted: 47.6 mm for 10 cubes and 150.4 mm for 20 with contacts at 30 Hz,
    26.9 mm and 67.6 mm at 60 Hz. The change was made before any outside engine has
    been run. **The tick, 60, is my choice and waits for your yes.**
  - **This engine is expected to FAIL KT-2's run with 20 cubes, by tipping.** That is
    written in KT-2, D-015, AT-14-04 and below ("Before Phase 2", "In Phase 9").
  - **O-1 counted as `MATH.md` 8.4 writes the contact depth** (your point 2; review 4,
    m1): of the 950 stay cases of AT-08-03, 0 of 950 fail at 120 Hz and 5 of 950 at
    60 Hz (fix run 5 counted 11 of 950: its model read a box corner's depth with the
    rotation of the tick start). **The group you described is PROVISIONAL at 60 Hz
    ticks**: the third row of the table in `ACCEPTANCE.md` section 1. 121 of the 950
    modelled cases are in the group and 5 of them fail; outside it 0 of 829 fail.
    Nothing else became PROVISIONAL. With the same reading AT-08-04's 63 modelled
    runs still all pass (0.43 of the tolerance and 0.125 of the drift limit; 0.44 and
    0.095 before); AT-08-04's notes say so, and its limits are unchanged.
  - **O-5, the stack of 15 cubes of AT-09-01, is a known limit for Phase 9** (your
    point 3). Nothing was changed for it.
  - **Review 4's minor findings** (your point 4). m2: "condition number at most 7"
    holds for a contact point on or inside the box; with a corner 20 mm outside a face
    the model measures about 41, and the friction direction then changes by under
    1e-4 degrees. m3: the error table of `MATH.md` 9.1 says that each entry is the
    largest in N samples, with N, and has review 4's 7.50 degrees. m4: "at most 15 mm
    with no row acting" holds for a swept body only; `MATH.md` 10.2 says what holds
    for a slower one. m5: every check of sections A to D and G to Q of the model
    script was judged on its code. 12 that could not fail are real now, 12 that were
    partly vacuous are fixed and 1 is removed. Each changed check was shown failing on
    purpose once (48 of 48 mutations). **My count is not review 4's**: I found 13 that
    could not fail and 12 partly vacuous, the review says 34 and 10 and gives no list
    (NOTES.md has every verdict). The work found one wrong digit in `MATH.md` 8.4 (a
    gap printed as 7.0 mm that the formula gives as 6.9 mm); it is corrected and the
    rule is unchanged.
  - **The model script has a flag, `--full`** (your point 4). Without it the script
    leaves out 39 checks in 5 blocks (in sections R, T and U), prints each block as
    NOT RUN, and takes 166 s on this PC (two earlier runs: 216 and 280 s). With it
    the script takes 1,400 s (1,817 s in a run the night before). The saved output
    is a run with the flag; the output without it is saved as
    `check_spec_math.quick.out.txt`.
  - **G1.8, E8 and E11** (your point 5): `ACCEPTANCE.md` section 5 has a table that
    says what each requires and who can do it. **None of the three is met by this
    run; each needs you.** The list is under "Waiting on: you" below.
  - **No limit was widened and no case was removed from a range.** The one rule that
    changed is KT-2's settle reference, on your order.
- **What fix run 5 did, in short** (D-022; its report: `git show
  c9349ca:docs/phases/phase-01/NOTES.md`): the friction rule at the limit is the exact
  Coulomb law for one contact point, solved by five Newton steps from a fixed start,
  with no exit that depends on the data (`MATH.md` 9.1, D-018). A point at the limit
  costs 166 arithmetic operations per pass, 1,328 per tick; that is counted by the
  check script and not timed. Review 3's M1 and M2 were reproduced first. AT-08-04's
  63 runs pass and scene 5 of the solver comparison is cleared, in the model. The
  stack case you ordered found O-5.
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
- Next run type: **your choice.** You called fix run 6 the last one before locking. What
  is open is yours: the questions in NOTES.md (the tick, 60; my three readings inside
  your group for O-1), the yes or no on the decisions, and the lock. A fresh-context
  review of fix run 6 is what gate item G1.8 asks for; the same author wrote the text
  and all six sets of fixes.
- Approved phases: 0 (commit 527368d, tag `phase-00-approved`). Lock code at the start and
  at the end of every Phase 1 run so far, fix run 6 included: 31e24c88135d.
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
    `docs/phases/phase-01/check_spec_math.out.txt`: 245 checks, all "ok", in a run
    with `--full`. Without the flag 206 of them run.
    Plain Python models of the formulas. Not engine code. Sections R and S are from
    fix run 2 (friction at the limit; small rules and scenes), T from fix run 3
    (AT-10-08's scene in three dimensions), U from fix run 5 (the friction rule of
    D-022: the error it leaves, its cost, the dense sweep, the stack). Fix run 6 added
    section V (KT-2's static sink and settle rule), made section U read the contact
    depth as `MATH.md` 8.4 writes it, reproduced review 4's m1 to m4, and put the slow
    sweeps behind `--full`. It also judged every check of sections A to D and G to Q
    (review 4, m5): the ones that could not fail now compare the model with the
    numbers the documents print, so rewording one of 31 quoted sentences makes its
    check fail. `docs/phases/phase-01/check_spec_math_mutations.py` and its saved
    output `check_spec_math_mutations.out.txt` show each changed check failing on
    purpose once.
    **Several of its "ok" lines state a failure of the specified engine in the model**
    (O-1, O-4, O-5, KT-2 with 20 cubes): "ok" there means the script reproduced the
    number the documents quote.
  - `docs/phases/phase-01/check_spec_docs.py` and its saved output
    `check_spec_docs.out.txt`: checks of the documents' text, one group per finding (R1
    to R22, N1 to N11, O1 to O3), one per item of fix run 4 (D21, O4, O1P, NEAR, PROV,
    PLAIN), of fix run 5 (D22, RULE5, SWEEP5, T5, MINOR5, KEEP5) and of fix run 6 (D23,
    KT6, PROV6, LIMITS6, MINOR6, GATE6, KEEP6, NOTES6), all pass; the count is in
    NOTES.md. MARKS checks that every block fix runs 3 to 6 changed carries its mark.
    SELF checks the script itself: no check may pass without reading a file as it is
    today.
    `check_spec_docs.numbers.txt` to `check_spec_docs.numbers6.txt` list every number
    that a test lost or gained since the docs run, since the text that review 2 read,
    and since the end of fix runs 2, 3, 4 and 5.
  - `docs/phases/phase-01/DECISIONS-FOR-ANDREW.md` (fix run 4; brought up to date in
    fix runs 5 and 6): D-009 to D-023 in plain language. A summary; `docs/DECISIONS.md`
    is right where the two differ.
  - `docs/phases/phase-01/P01-brief.patch`: the brief wording for BC-01 to BC-04 (accepted)
    and BC-36 (proposed, its own block). The fix run removed one wrong tag and computed
    its two result hashes again. **Not applied.**
  - `docs/phases/phase-01/P01-fresh-context-REVIEW.md`: the review of the first text.
    `P01-fresh-context-REVIEW-2.md`: the review of the first fix run (FAIL).
    `P01-fresh-context-REVIEW-3.md`: the review of fix runs 2 to 4 (FAIL).
    `P01-fresh-context-REVIEW-4.md`: the review of fix runs 2 to 5 (FAIL).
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
  7. **Four tests are expected to fail, in part or whole, with the engine as
     specified** (models and statics only; rewritten in fix run 6, unreviewed (fix run
     6)). Two are PROVISIONAL and two are known limits:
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
  8. Friction now has one flag of state per contact point (`MATH.md` 9.3, fix run 3). It
     is in the manifold record, both snapshot kinds and the hash.
- Decided by you (each is in `docs/DECISIONS.md` with "Approved by user: yes"): D-001 to
  D-008, D-019 (2026-12-03: your decisions on N1 and N2, three points; what I chose
  inside them is listed there as not yet approved), D-020 (2026-12-03: your four
  points on O-1 to O-3; what I chose inside them is listed there as not yet approved)
  D-021 (2026-12-04: your five points on O-4, O-1, AT-08-01, AT-08-03 and the
  table; what I chose inside them is listed there as not yet approved),
  D-022 (2026-12-04: your five points on review 3's findings; what I chose inside them
  is listed there as not yet approved) and D-023 (2026-12-04: your five points on
  review 4's findings, on O-1 and O-5 and on gate items G1.8, E8 and E11; what I chose
  inside them is listed there as not yet approved: the tick, 60, and three readings
  of the group for O-1).
  D-008 (2026-12-02): the "explain" clause is out of gate item E10; D-007's sentence
  that it stays no longer stands.
- **Proposed, waiting for your yes or no** (each "Approved by user: not yet"). "Fix run"
  marks an entry that the fix run changed or added; that text is marked
  "unreviewed (fix run)" in the file. Fix run 4 changed none of them. Fix run 5
  rewrote point 1 of D-018 on your order, added item 20 to D-015 and added a note
  each to D-014 and D-017. Fix run 6 added item 21 to D-015 (KT-2's settle reference,
  your order) with this engine's expected result in KT-2, and notes to D-018.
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
  - D-015: the kill-test numbers, with **twenty-one** stated differences from D-002's
    text (seven from the docs run, five from the fix run, seven listed in fix run 2: six
    that the text already had and the list did not, and the spring as a stiffness; one
    in fix run 5; one in fix run 6, which changes a rule on your order: KT-2's settle
    check measures from the settled pose).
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
- **`docs/spec/ACCEPTANCE.md` is ready for you to read and to lock or send back; it is
  not reviewed.** Review 4 read fix runs 2 to 5 and failed them on M1 (KT-2). Its
  findings are fixed in the text on your decisions (D-023); nobody has read fix run 6.
  Section 10 has the open points: item 13 (O-1), item 14 (O-2), item 17 (O-3 and O-4),
  item 20 (O-5) and item 21 (KT-2). The end of its section 1 has the three PROVISIONAL
  rows. **G2.7 must not run before this file is locked.**
- Waiting on: you.
  1. **Gate item E11 (your approval), in the order I suggest:**
     - Answer the questions in `docs/phases/phase-01/NOTES.md`: the tick of KT-2's
       settled pose (60, or 120); my three readings inside your group for O-1; my
       count for m5 against the review's; what the guard should do with a command
       that only carries text, and with a sub-agent's worktree under `.claude/`.
     - Say yes or no to D-009 to D-018, and to what the runs chose inside D-019 to
       D-023 (each is listed in its entry as "chosen by me"). D-017 and D-018 are
       design changes; CLAUDE.md rule 13 says such a change needs your yes. The page
       `docs/phases/phase-01/DECISIONS-FOR-ANDREW.md` is written for this step. Also
       BC-36 and BC-37.
     - Read `docs/spec/ACCEPTANCE.md`: section 1 (the three PROVISIONAL rows), section
       2 (the kill tests), section 10, and D-015 with its twenty-one differences.
       Then lock the file with your outside copy of the gate, or say what to change.
       `gate.py check` reports "NEEDS YOUR APPROVAL" until then.
     - Apply `P01-brief.patch` and lock again.
     - Make a report with your outside copy of the gate (phase 1; gate item E1). The
       gate's DIFF file leaves out `docs/phases/`, so attach the patch file, NOTES.md
       and the check scripts yourself if a reviewer should see them.
     - Approve Phase 1 (lock, commit, tag: `docs/prompts/PROMPTS.md`, Part 2,
       "Approving a phase"), or say what is missing.
  2. **Gate item G1.8 (a fresh-context review of all documents).** Only you can order
     it, and a fix run cannot review its own text. Review 4's verdict is FAIL, so as
     it reads the item, G1.8 is not met until a review does not say FAIL. No review so
     far has read every document in full. If you lock without one, that is your call
     to make; say so, and DECISIONS.md records it.
  3. **Gate item E8 (known limits; README.md).** The limits are written down (NOTES.md,
     "Known limits"; the lists "In Phase 8" and "In Phase 9" below). README.md was not
     edited, as you ordered. It lists no engine capability and says there is no engine
     yet. Say whether it should change before approval.
  4. Post the five developer questions at the end of `docs/DECISIONS.md` and bring back
     the answers, or the fact that nobody answered. (Open since Phase 0.)
- Open BLOCKED items: **none.** In fix run 6 the guard stopped two things, and neither
  was worked around inside its block (NOTES.md, "BLOCKED", with two questions for you).
  One command of mine only carried the words of the lock command inside text for a
  document; nothing was run and the sentence was written with the edit tool. And every
  edit of the sub-agent that audited the model script for m5 was refused, because its
  git worktree stood under `.claude/`, which the guard protects; it stopped, committed
  nothing and left its change as a patch, which I read in full and applied to the
  model script in the main checkout, where the file is not locked.
  The one BLOCKED item of fix run 3 (AT-10-08's upper speed bound for a box, a capsule
  and a hull: O-4) is decided for now by D-021, point 1: the bound is PROVISIONAL for
  those shapes and Phase 8 has to set it.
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
