# Phase 01 notes (written by Claude Code; rewritten every run)

- Run type: **fix**, for `docs/phases/phase-01/P01-fresh-context-REVIEW.md` (22 findings).
  The run before it was the Phase 1 docs run of the same day, which stopped at a usage limit.
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`). I do not know
  the effort setting of this session.
- Date: 2026-12-02. The same session as the docs run. Its earlier part was shortened into a
  summary, so I work from the files and the saved outputs.
- No engine code was written. Rust is not installed on this PC. **Clippy did not run.
  Nothing was compiled. No Rust test ran.** Everything "run" below is a Python script.
- **This file is being rewritten as the fix run goes.** The table "Review findings handled"
  is current after every commit. The sections after it are still the docs run's text until
  the last step of this run.

## Result in three lines
1. The six documents in `docs/spec/` and the benchmark plan are written, and the four
   housekeeping items are done. The numbers of the two kill tests are fixed in
   `docs/spec/ACCEPTANCE.md` section 2. No engine had been run on those scenes.
2. A check script (plain Python, 42 checks, all pass) rederives the formulas. It produced two
   results that change what Phase 0 expected: the rotation method Phase 0 favoured loses a
   lot of energy, and soft contacts sink deeper under load than two of the limits allow for
   comfortably. Both are written up as proposals (D-011) and as risks, not hidden.
3. **The run is not finished.** The fresh-context review found 22 things, one of them a
   blocker in kill test KT-3. I confirmed the main ones. None is fixed: my usage limit ended
   the run. **Do not lock `docs/spec/ACCEPTANCE.md` yet.**

## Gate criteria and evidence
"MET" here means: the document exists and has the listed content. Whether the content is
right is for your review. Nothing in this phase is shown by a running program except the
check script.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G1.1 ARCHITECTURE.md and MATH.md with derivations, data layout, step order, API and rejected options | `docs/spec/ARCHITECTURE.md` 1 (crates), 4 (layout), 5 (step order), 6 (API), 10 (rejected); `docs/spec/MATH.md` 2 to 15 (derivations), 16 (methods not used) | MET |
| G1.2 A solver comparison plan with decision criteria fixed in advance | `docs/spec/MATH.md` 8.7; DECISIONS.md D-014 | NOT MET per review R10: each candidate's own parameters can still be tuned afterwards |
| G1.3 DETERMINISM.md lists every source of divergence and how each is handled or tested | `docs/spec/DETERMINISM.md` 2 (32 rows: source, rule, test) | MET as a list. "Every" cannot be proved; section 9 says which rows I trust least |
| G1.4 NETCODE.md: snapshot contents, both networking models, what the engine will not do | `docs/spec/NETCODE.md` 3 (contents), 7 and 8 (the two models), 9 (never does) | MET |
| G1.5 FFI.md: ABI rules, panic and error handling, lifetimes, coordinate conversion | `docs/spec/FFI.md` 1, 4, 3, 2, 9 | MET. The Unreal conversion is marked UNVERIFIED there |
| G1.6 ACCEPTANCE.md: every test in the required format with parameter ranges and a negative check | `docs/spec/ACCEPTANCE.md` 3 (88 tests, AT-03-01 to AT-17-02), 2 (KT-2, KT-3), 4 and 5 (gate items that are not tests) | NOT MET: 69 of 88 tests lack a negative check, and KT-2 and KT-3 have none (review R8) |
| G1.7 Every item in PROBLEMS.md maps to a feature and a test, or is out of scope | `docs/spec/ACCEPTANCE.md` 8 (P01 to P24) | MET |
| G1.8 Benchmark plan with no invented numbers. A fresh-context review of all documents | `docs/benchmarks/BENCHMARKS.md` (every result cell says NOT RUN); review: see "Fresh-context review" below | Plan: MET. Review: it ran; its 22 findings are not fixed |
| Prompt 1: decide whether `phys_toolkit` is a separate crate | `docs/spec/ARCHITECTURE.md` 1.1; D-009 | MET as a proposal: yes, separate, and it keeps no state |
| Prompt 1: rederive the formulas and check the numbers with a script | `docs/spec/check_spec_math.py`; output `docs/phases/phase-01/check_spec_math.out.txt` | MET. 42 checks pass. See "Evidence" |
| Your item: Path A or B stays open; say what is unused under B | A section "Under Path B" in each of the seven documents (MATH 17, ARCHITECTURE 12, DETERMINISM 8, NETCODE 10, FFI 14, ACCEPTANCE 9, BENCHMARKS 6) | MET |
| Housekeeping 1: D-008 recorded; D-007 changed | `docs/DECISIONS.md` D-008; notes in D-004 to D-007 | MET |
| Housekeeping 2: stale header of the Phase 0 patch | `docs/phases/phase-00/P00-locked-files.patch`, first lines. The diff part is unchanged byte for byte | MET |
| Housekeeping 3: second patch for BC-01 to BC-04 and BC-36 | `docs/phases/phase-01/P01-brief.patch`. BC-36 is its own block, marked PROPOSED | MET. **Not applied.** You apply it by hand |
| Housekeeping 4: D-002 tests 2 and 3 fixed before any result | `docs/spec/ACCEPTANCE.md` 2; D-015 | NOT MET: written, but KT-3 part C has a blocker (review R1) and the section is incomplete (R11). Do not lock |
| E1 Outside gate report has no RED | You run the report | NOT RUN (yours). My `check`: see "Evidence" |
| E3 Each criterion maps to a document section | This table | MET |
| E8 Known limits written down; README matches what exists | "Known limits" below. README.md is unchanged and lists no capability | MET |
| E11 I approve: tag and lock | Yours | NOT RUN |

E2, E4 to E7, E9 and E10 do not apply to a documents phase.

## Review findings handled (fix runs only)
Two scripts carry the evidence. Both are plain Python and neither is engine code.
- `docs/spec/check_spec_math.py`: models and formulas. A letter after it runs one section.
- `docs/phases/phase-01/check_spec_docs.py`: checks of the documents' text. A finding's
  number after it runs that finding's checks.

"Before" is the output that shows the finding. "After" is the output once fixed.
**Everything changed in this run is unreviewed.**

| Finding | What was done | Evidence |
|---|---|---|
| R1 (blocker) | KT-3 parts B and C now use **carry anchors**: one grabber at the centre, two on a line through the centre, three or four on top corners. The pass rule and its numbers are unchanged. `ACCEPTANCE.md` section 2 says why. | Before: `python -I docs/spec/check_spec_math.py o` prints, for the first text, `n=1: ... = 42.94 J (limit 0.1 J)` and `n=2: ... = 10.24 J`. After: `ok with the fixed anchors every part C case settles below 0.1 J in the continuous model: largest 3.62e-03 J`; `python -I docs/phases/phase-01/check_spec_docs.py R1`: 3 ok. A model of the scene, not an engine |
| R2 | `MATH.md` 11.5 now gives the grab joint as formulas: an implicit spring and damper against the body's mass, once per substep; when the force is over the limit, exactly `F_max` **along the spring-damper force**, not along the solved impulse. It is not accumulated, not warm started, and takes no part in the relax pass (11.1 names the exception). `ACCEPTANCE.md` KT-3 says what counts as a grabber on an outside engine, and that force code written by the tester does not. **A first form of my fix was wrong and is withdrawn:** scaling the solved impulse down to the limit kept an 8.95 J swing in the model, and a check I had written failed on it. I changed the rule, not the check; the withdrawn form stays in the script as case (b). | Before: `python -I docs/spec/check_spec_math.py o`: `(a) soft row solved with the 3x3 matrix, accumulated impulse clamped as a vector: window KE 459.0 J`; `... check_spec_docs.py R2`: 6 FAIL. After: `(c) ... the full force along the error (the rule): 0.0166 J`, `the continuous model of the same scene: 0.0036 J`; `check_spec_docs.py R2`: 6 ok. Model evidence, as the review's was. No engine |
| R3 | `MATH.md` 10 is rewritten. **(a) Start in contact:** a pair that has a manifold at the start of the tick is left to its contact rows; the sweep is a backstop in three steps (centre sphere; end pose tested against the shape moved back by the new constant `TOI_ALLOWED_OVERLAP` = 15 mm; an advance of the full shape only if that test fails). **(b) Boxes:** stage 6 now refits before it sweeps (`ARCHITECTURE.md` 5, `MATH.md` 5.2). **(c) Kinematic bodies:** a pair with a moving kinematic body gets a contact margin of 20 mm plus that body's travel in the tick (`reach_K`), found through scratch motion boxes at stage 1 (`MATH.md` 5.3); a body the sweep stops against a kinematic shape is carried with it. Two tests added: AT-10-08 (kinematic body at up to 20 m/s) and AT-10-09 (a swept body in contact keeps its motion). All of this is my own design, recorded as **D-017 (not approved)**. **Found while doing it:** the first text enlarged the *tight* box, so two shapes 20 mm apart were not guaranteed to be a pair; 5.2 now uses a reach box and AT-04-01 checks it. **Not modelled:** a fast body against a moving kinematic shape, bullets, and meshes (the mesh-triangle rule is INFERENCE and leaves a slit at concave seams; `MATH.md` 18 item 4). **A model of mine was wrong first:** my first kinematic model left out the warm start of `MATH.md` 8.5 and showed 14 mm of overlap; with the spec's order it shows 0.00 mm. I changed the model to follow the spec, not the check. | Before: `python -I docs/phases/phase-01/check_spec_docs.py R3`: 10 FAIL. `python -I docs/spec/check_spec_math.py j` with the first text's rules: `1899 of 2000 are swept and all of those are frozen` (a); `deepest 301 mm; beyond the centre in 201 of 3000` (c). After: text checks 10 ok. Same script, fixed rules: `none of them is stopped ... largest share of a tick lost: 0.000`; in contact with no row acting, `deepest 14.95 mm` (limit 15 mm), `with only a centre sphere ... 1378 mm`; kinematic `deepest 0.00 mm`, `slowest 1.0000 of the plate's speed` |
| R4 | The sweep threshold is now `min(SPECULATIVE_MARGIN, 0.5 r_min)`: a body that is not swept moves at most 20 mm, so it can reach only shapes it already has a contact row with. The envelope and its 20 mm claim keep their numbers; `MATH.md` 10.4 has a table of how each case is bounded and three stated cases where only "no centre crosses" holds. AT-10-01 got a negative check for the band. **Cost, not measured:** almost every moving body is now swept (above 1.2 m/s at 60 Hz); `MATH.md` 10.5 (c) and D-017 say so. I did not choose the review's first option (a margin that grows with speed) because it makes ghost contacts as long as a tick's travel; that is INFERENCE, not modelled. | Before: `check_spec_docs.py R4`: 5 FAIL. `check_spec_math.py j`: `half-extent 0.5 m at 14.9 m/s: moves 248.3 mm ... First text: not swept, ends 227.3 mm inside` (also 102.3 and 27.3 mm, the review's numbers); in AT-10-01's ranges `13 of 5125; deepest 163 mm`. After: text checks 5 ok; `Fixed rule: swept, ends 2.50 mm outside` for all three; `every one ends outside the plane: smallest gap 2.51 mm` |
| R5 | `MATH.md` 12 now says that the manifolds of sleeping pairs are **carried over**: in stage 2's walk a last-tick manifold whose key is not in the pair list is copied unchanged (anchors and impulses) when both shapes still exist, the filter allows the pair and neither body is awake and dynamic or a moving kinematic one; otherwise it is dropped with its end event. They count toward the manifold capacity and sit in the manifold section of the snapshot, so they are hashed (`NETCODE.md` 3, row 9). **A wake inside a tick adds no pairs:** the woken island is solved in the same tick with its carried manifolds and stored impulses; stage 4 finds it by walking carried manifolds and joints. `ARCHITECTURE.md` stages 2 and 4 and `MATH.md` 5.3 say the same. AT-09-03 got two expectations and a negative check. **Known gap, written down and not fixed:** a sleeping body moved more than the slop with `Keep` keeps manifolds that no longer fit until it wakes. | The finding is about what the text says, so the reproduction is the text. Before: `check_spec_docs.py R5`: 6 FAIL; in commit 88ed84c the words "carried over" occur 0 times in `MATH.md` (`grep -c`), while line 792 says `manifolds and their impulses are kept` and 5.3 needs `at least one body is dynamic and awake`. After: 6 ok. **No model was run:** nothing here is numeric except AT-09-03's new 0.02 m/s, whose reason is `g h_tick` = 0.16 m/s |
| R6 | The bounce tolerance of AT-08-06 is now written with the tick: `e^2 (1.5 g h_tick sqrt(2 g H) + (g h_tick)^2) + g * LINEAR_SLOP`. The 25 mm term is gone; "no bounce at all" is a negative check. `ACCEPTANCE.md` section 1 defines `h_tick`. AT-08-07 draws only closing speeds of 2 m/s or more and travel per tick of at most `0.4 r`. AT-13-07: impulse within 2% + `2 m g h_tick`, approach speed between `v - 1.5 g h_tick` and `v`. `MATH.md` 9.6 says the same. The check script has a bounce model with substeps (section F). **This widens AT-08-06's first term** (tick in place of substep) **and AT-13-07's impulse bound**, because the first limits could not be met by the engine the spec describes; **it narrows AT-08-06's added term** from `g` x 25 mm to `g` x 2 mm. You decide whether that is right. | Before: `python -I docs/spec/check_spec_math.py f`: `first text (tolerance written with the SUBSTEP h), the 971 cases with 4 substeps: 732 outside; with its extra g * 0.025 m: 108 outside`; `corner e = 0.2, H = 0.5 m ... first text's tolerance ...: 0.2530 J/kg` against an expected 0.1962; `drops of 0.1 to 0.2 m at 60 Hz: the impulse is off by up to 9.6%`. `... check_spec_docs.py R6`: 8 FAIL. After: `fixed text (tolerance written with the TICK): 0 of 4000 outside; largest error/tolerance 0.989`; `no bounce at all is outside the fixed tolerance at every corner of the ranges: smallest error/tolerance 3.8`; `impulse ... largest error/bound 0.631`; `check_spec_docs.py R6`: 8 ok |
| R7 | The changed-body set is taken out of the state. `NETCODE.md` 3: it is no longer a snapshot section, the hash runs over sections 2 to 10, and a paragraph says what the set is now (host-side bookkeeping, one bit per body slot, cleared by the read, not in either snapshot kind, every body in use marked after a restore). `DETERMINISM.md` 1 and 5, `ARCHITECTURE.md` 6 and `FFI.md` 6 say the same. AT-14-04 compares the hashes of a run that reads the list every tick with one that never does. Of the review's three options I took the first; the other two (a clear command in the input stream, a per-tick list) would also work and change the API more. | The reproduction is the text. Before: `check_spec_docs.py R7`: 5 FAIL; in commit 88ed84c `NETCODE.md` line 45 reads `The state hash runs over sections 2 to 11` and line 59 is the row `11, Changed-body set` (`grep -n`), and `DETERMINISM.md` line 18 says `Reads do not count`. After: 5 ok. **No model was run** |
| R8 | All 88 tests of `ACCEPTANCE.md` section 3 now have the seven fields as labeled lines (setup, step and platforms, ranges, expected, tolerance, catches, negative check). KT-2 and KT-3 each got "Catches" and "Negative check". The kill tests' pass rules were written out in Python and tried on made-up traces (check script, new section P). **What is new text:** every field a test lacked. Where a test had no ranges or no tolerance reason, I chose them; all are proposals. No range or limit of the first text was changed in this step (later findings change some, each with its own row). **Found while doing it:** AT-08-10 said a "scalar inertia" change must fail the two sphere tests, but a sphere's inertia is one number, so it could not. It now names `m r^2` for the sphere tests and a one-number tensor for AT-03-04 and AT-08-08. The tipping case of AT-08-03 is unchanged here and is checked under R15. | Before: `python -I docs/phases/phase-01/check_spec_docs.py R8`: `FAIL every test has a 'Negative check:' line: 73 of 88 without it` (7 field checks and KT-2, KT-3 all FAIL; `9 CHECK(S) FAILED`). After: the same command: 9 ok, `TEXT CHECKS OF R8 PASSED`. `... check_spec_docs.py NUMBERS` (saved: `check_spec_docs.numbers.txt`): `tests that lost a number since 2ebaf62: 1 of 88` (AT-07-01, "20k" now written "20,000"); it also lists every new number per test. `python -I docs/spec/check_spec_math.py p`: KT-2's rule accepts rounding alone and rejects a pop, a creep, a fast cube and a NaN, each by its own rule; part B's rule rejects no limit (90.3 times) and a per-axis limit (1.414 times) |
| R9 | `MATH.md` 3.3: the update is now `q <- q * q_p * (t e_i, 1) * q_p^-1` (and the cheaper equal form is given). AT-03-04 and AT-03-05 use bodies whose principal axes are tilted against the body frame; AT-03-05's negative check includes the first text's update. D-011 records it. The reviewer was right: the docs run's model had only `q_p` = identity. | Before: `python -I docs/spec/check_spec_math.py c`: `first text, q <- q * (t e_i, 1): world L changes by up to 1.880 of its size, direction by 140.0 degrees`; `check_spec_docs.py R9`: 3 FAIL. After: `fixed text ...: 2.9e-14 of its size`; `ok and the motion is the same whatever q_p is ...: largest difference 1.1e-16`; `check_spec_docs.py R9`: 3 ok |
| R10 | `MATH.md` 8.7 is rewritten on the five points of the finding. (1) Each candidate's own settings are fixed now: one tuned setting each, with exactly four listed values (Soft Step: contact frequency 20, 30, 45, 60 Hz; sequential impulse: share of overlap removed per tick 0.1, 0.2, 0.4, 0.8; XPBD: compliance 0, 1e-8, 1e-7, 1e-6 m/N), one value chosen for all scenes by a fixed rule, all 12 result sets reported. (2) The cost budget is absolute: 4 ms for the solve stage on the 1,000-body scene (half of the BRIEF's 8 ms goal); Soft Step no longer sets it and can fail it. (3) Every ranked measure is lower-is-better; scene 6 counts cases outside the tolerance. (4) Scene 8 has one ranked measure. (5) The tie rule no longer gives Soft Step a 10% margin, and the text says what happens if Soft Step is out. D-014 is updated, marked unreviewed (fix run), still not approved. **The value lists and the 4 ms are my own choices; two of the three source notes are UNVERIFIED (from memory).** **Not fixable by rule, and said so in 8.7:** how well each prototype is written. | The reproduction is the text. Before: `check_spec_docs.py R10`: 9 FAIL (the first text had `Soft Step at 4 substeps sets the budget` and `within 10% of the best, Soft Step is chosen`). After: 9 ok. `check_spec_math.py g` (arithmetic only): `20 Hz: 19.39 mm, 30 Hz: 9.73 mm, 45 Hz: 5.44 mm, 60 Hz: 3.93 mm` against the 10 mm hurdle, so the review's point that the default has no room (0.27 mm) is confirmed and is now written next to the hurdle |
| R11 | `ACCEPTANCE.md` section 2 now: names D-015 and lists all twelve differences from D-002 (the seven, and five from this run); says the kill tests have **no varied runs** (the varied scenes are this engine's own tests, each with its ranges: AT-09-01 n 8 to 15, AT-09-04, AT-13-01 to 03, AT-14-04); says which settings the grid multiplies (every solver count) and what happens when a setting is missing; says when KT-2 reads a centre; gives KT-3 part A's two target paths as formulas; adds an **opposing case to part B** (two grabbers pull apart, one is removed, the other's force is measured in the next ticks). D-015 has the same list. **A check I wrote failed first:** I had claimed that a grab with no limit shows a small net force while two pull against each other. In the model it shows 1,211 N. The claim was wrong; the check now uses a grab whose limit is 10% too high, which is the case the review described. | Before: `python -I docs/phases/phase-01/check_spec_docs.py R11`: 10 FAIL (`section 2 names D-015` ... `0 listed`). After: 10 ok. `python -I docs/spec/check_spec_math.py o`: `ok opposing case: a correct grab shows 90% to 101% of 400 N after the release`; `ok a grab whose limit is 10% too high passes the total-force rule while both pull ... and is caught after the release: while both pull 0.405 of 800 N; after the release 1.100 of 400 N`; `ok the varied carry scenes can be passed too ... part C at most 0.032 of the limit`. `... check_spec_math.py g`: `n=8: 5.87 mm, n=15: 9.73 mm, n=18: 11.39 mm` |
| R12 | `MATH.md` 8.3 now says joints sag by the same formula, and its table has three joint rows (second joint of a 10-body chain at 10:1, 100:1 and 1,000:1). The text says what that leaves of AT-12-02's limits, and that KT-3 part D sits at 4.25 mm of 5 mm before anything moves. `MATH.md` 18 item 2 and AT-12-02's tolerance line carry the numbers. No limit was changed. The largest sag is at the **second** joint (k = 2/m under 108 m g: 14.91 mm). The review's 15.0 mm is 109 m g with k = 2/m, which no joint of the chain has; the difference is 0.1 mm. | Before: `check_spec_docs.py R12`: 4 FAIL. After: 4 ok. `check_spec_math.py g`: `last body 100 times heavier: largest sag 14.91 mm (joint 2 from the top)`, 2.48 mm at 10 times, 139.15 mm at 1000 times. A one-dimensional chain model in the order of `MATH.md` 8.5: `every joint settles at the sag the formula gives: worst relative difference 1.8e-15` |
| R13 | `MATH.md` 8.4 has a new rule for round shapes: the stored anchor of a sphere, or of a capsule's round part, is its centre, and the radius is added along the normal, so a ball's rotation cannot turn the anchor away from the contact. The risk is stated with the numbers. AT-08-02 got an expectation (the centre's distance from the incline varies by less than 0.5 mm) and a negative check. The rule is my own; `MATH.md` 18 item 7 lists it. **The size of the fall is the review's estimate, not a result of mine.** The review's fourth number (12.4 mm) is 12.24 mm by its own formula. I first copied 12.4 into a check, the check failed, and I corrected my check and the text. | Before: `check_spec_docs.py R13`: 3 FAIL. After: 3 ok. `check_spec_math.py g`: `the row reads a gap that is not there: 0.78 mm, 3.11 mm, 6.95 mm, 12.24 mm after substeps 1 to 4` (arithmetic only) |
| R14 | `MATH.md` 3.3: a body with three equal moments takes **one** rational turn about `w` (a rule change, in D-011); the cost and accuracy bullets and 4.6 no longer claim "the same result" or "does not depend on which axes". AT-03-06: it now also checks the quaternion's length (1e-6), says plainly that it does **not** catch a first-order update with normalisation, and has negative checks that can fail (the first one, "remove the normalisation", could not). The hard-coded pass of the check script (R15, line 183) became a real check here. | Before: `python -I docs/spec/check_spec_math.py c`: `spin about axis 1: five turns 0.2305% ... axis 3: five turns 0.9108%`; `check_spec_docs.py R14`: 5 FAIL. After: `one turn about w 0.9108%` on all four axes; `ok one rational turn about w gives the same error for every axis, (w h)^2 / 12 to within 2%`; `ok so AT-03-06 cannot catch a first-order update with normalisation`; `... check_spec_math.py b`: `ok first-order + normalize turns 2 atan(theta/2) per step (the angle is read from the step's own quaternion): largest difference 2.2e-16 rad`; `check_spec_docs.py R14`: 5 ok |
| R15 | Each point of the finding. (1) The hard-coded pass became a real check earlier in this run (with R9); the script has none now. (2) Section A's second check compares the stepped result with the exact parabola, not two closed forms. (3) Tipping: section E tests the rule (a box as 1,600 point masses) and integrates the pivot equation, which `MATH.md` 9.8 now gives. **This showed that AT-08-03's tipping case could not be passed in part of its ranges**, so its cases are drawn only where the pivot equation reaches 0.5 rad/s within 1 s; the 0.5 rad/s and the 2 s are unchanged. (4) Section G computes a cube corner's `k` (4/m) from the formula of `MATH.md` 8.1 and runs four coupled corner rows. (5) Section J's print was fixed with R3, and it has bodies that start in contact. (6) The two loose quotes are corrected to the script's output. **My own first tipping model was wrong:** it kept integrating after the box had fallen over and counted those cases as slow (215 of 720, with a negative "slowest" speed). Corrected: 116 of 720. | Before: `check_spec_docs.py R15`: 6 FAIL and 1 ok (the hard-coded pass was already gone). After: 7 ok. `check_spec_math.py e`: `gravity turns it over its lower edge exactly when tan(theta) > b/c: 0 of 400 disagree`; `116 of 720; slowest 0.025 rad/s; 5 degrees with a 2 m base is a 28.6 m box at 0.025 rad/s`. `... g`: `k m = 4.000000`; four coupled rows `worst relative difference 2.4e-15`. `... a`: `worst difference 1.4e-11 m` |
| R16 | Five parts. (1) AT-10-02: the momentum change is now defined (two bodies meeting through their centres: `m1 m2 (1 + e) (u1 - u2) / (m1 + m2)`), with masses, restitution and a box that moves at -5 to 5 m/s. (2) AT-10-06: the heavy body is now a bullet; the test also requires that its centre never passes the resting body's centre, and that the hit happens (a twin run without the wall must give AT-10-02's momentum change). (3) The Phase 10 envelope paragraph has the missing line "a bullet against a dynamic body moving up to 5 m/s"; AT-10-04 reads the limits of AT-10-01, AT-10-02 and AT-10-08. (4) The kinematic 20 m/s test already exists as AT-10-08 (added under R3). (5) New test AT-13-09, a grab yank next to a thin wall. **Found while doing it, and it limits the new test:** a grab is limited in force, so it adds little speed per tick, and a pull that lasts sinks the body into the wall by the soft contact's rest depth. AT-13-09 therefore covers force limits of 20 to 300 N per kg, and states that above about 640 N per kg the rest depth alone passes 20 mm. That limit is also written into `MATH.md` 10.4. **New numbers, all proposals:** every range I added to AT-10-02; restitution 0 to 0.5 in AT-10-06; all of AT-13-09. **Not modelled:** a bullet pressing a pinned body against a wall (the second new rule of AT-10-06 rests on step 1 of `MATH.md` 10.2, on paper). **My own errors:** I first wrote that 250 N per kg is enough for AT-13-09's mutation, and wrote a check that could not fail; the script showed 13 to 22 mm, so the text now says 300 N per kg at 60 Hz and the check is a real one. | Before: `python -I docs/phases/phase-01/check_spec_docs.py R16`: 9 of 10 FAIL. `python -I docs/spec/check_spec_math.py j` (model of AT-10-06's first text, one dimension, 20,000 cases): the heavy body's centre passes the resting body's centre or never touches it in 752; it is more than 20 mm deep before any row exists in 81.5%. After: R16: 11 ok. Script J: with the bullet flag the sweep leaves a gap of at least 2.50 mm in every one of those cases; the formula keeps momentum and gives `e` times the approach speed (residual 2.6e-15); a grab at 300 N per kg moves a resting body 52.1 mm in one 60 Hz tick, rest depth 8.44 mm plus slop |
| R17 | `ACCEPTANCE.md` section 1 now has two oracles where it had one. The **overlap checker** says whether two shapes overlap and how deep; the text now says it gives no distance. The new **distance oracle** gives separation and closest points for shapes that are apart, from every vertex against every face and every edge against every edge (centre or axis against every face for a sphere or capsule against a hull). It uses no separating axis and no support function. AT-06-01 and AT-06-05 name which oracle gives what. AT-06-01 also says which engine function is compared with the distance (the distance function of `MATH.md` 6.3) and what the contact function must do when shapes are apart. AT-07-02's expected values for the sphere and the capsule are now formulas (constant speed `v0` when launched rolling, constant height); the flat-box run is kept as a second comparison. Section 7 now says what the checker and the engine share (the separating-axis idea for overlapping polytopes) and what they do not. **Found while doing it:** AT-06-05's first-touch oracle ("bisection on the overlap checker") cannot work on a long cast past a thin shape, because both ends are apart. It now uses the least distance along the cast, which is a convex function of time. **New rules, unreviewed:** in AT-06-05 a cast that misses by less than the cast's target gap is counted but not judged; in AT-06-01 a case within the tolerance of the pair margin is not used for the "no point" rule. | Before: `... check_spec_docs.py R17`: 8 of 8 FAIL. `python -I docs/spec/check_spec_math.py q` (new section): on 1,500 pairs of boxes that are apart, the checker's largest separation is below the distance by more than AT-06-01's tolerance in 684 (527 of 563 vertex-edge cases, 157 of 158 vertex-vertex, 0 of 779 vertex-face and edge-edge; smallest ratio 0.736). After: R17: 8 ok. Script Q: the distance oracle equals alternating projections to 6.7e-16 m on those pairs and on 1,226 segments against a box; the cast oracle finds t = 0.369400000 for a ball cast 100 m past a 2 cm plate, where both ends are apart; the midpoint test of convexity holds on 300 casts (8.9e-16 m) |
| R18 | AT-03-01 now compares after every tick, and says where it can tell this integrator from explicit Euler: a case is "resolving" if after some tick the difference `g h^2 N` is more than twice the rounding bound. Every seed must hold at least 100 resolving cases at every tick rate. The claims "catches explicit Euler" and the negative check are made for resolving cases only. The rounding bound itself is unchanged, and no range changed. Also stated: `h` in the formula is the `f32` value the engine steps with. | Before: `... check_spec_docs.py R18`: 4 of 4 FAIL. `python -I docs/spec/check_spec_math.py a`: the review's case gives bound 0.1465 m, `g h t / 2` = 0.0417 m, difference to explicit Euler 0.0833 m (the review's three numbers); looking only at the end of the run, 41.5% of 2,000 cases resolve at a 1/240 tick. After: R18: 4 ok. Script A: looking after every tick, 100%, 100%, 100% and 99.05% resolve at ticks 1/30 to 1/240 |
| R19 | `MATH.md` 9.1: the two tangent directions of a point are now solved together with a 2x2 matrix and clamped as one vector. 9.2: the friction impulse kept for the warm start is now a world vector (three numbers), projected on the new tangents each tick. With both, the sentence the review objected to is true; the text says what still depends on an order (the order of points, as for every row). `ARCHITECTURE.md` 4.1 and `NETCODE.md` 3 store the world vector; the manifold record in the layout arithmetic grows from 248 to 264 bytes. **This is a solver and snapshot change, so it is recorded as D-018, not approved.** The option not taken (keep two rows, withdraw the sentence) is in D-018 as the fallback. **No acceptance test was added:** no test today moves a normal across the basis switch; listed under known limits. | Before: `python -I docs/phases/phase-01/check_spec_docs.py R19`: 6 of 7 FAIL. `python -I docs/spec/check_spec_math.py e` (model of one contact point of a box, 1,000 random cases, no clamp): two rows in turn give an impulse that changes with the basis by 18.7% in the median case after one pass, and by 783.7%, 154.7% and 14.8% in the worst case after 1, 4 and 16 passes; a stored pair turns by up to 179.1 degrees when the normal crosses the switch. After: R19: 7 ok. Script E: the 2x2 solve changes by 7.3e-15; the projected world vector turns by at most 0.00014 degrees, which is what the normal turned. Script N: 264 bytes per four-point manifold, 5.38 MB for the 5,000-body example |
| R20 | AT-04-04 now also covers the shape capacity and a request for more than 2^24 bodies or shapes. New test AT-07-05: asset capacity, a hull of 65 vertices, a mesh of 2^24 + 1 triangles. New test AT-12-06: joint capacity. `ARCHITECTURE.md` section 8 said the creation limits return "`InvalidArgument` or `CapacityExceeded`"; it now says `InvalidArgument`, so the tests have one expected value. **Open limit, stated in the test:** the mesh of 2^24 + 1 triangles is built on the three native platforms only (201 MB of indices); on wasm32 that one case is not run. The three new or widened tests have no gate item of their own (the roadmap is locked); section 6 lists them. | Before: `... check_spec_docs.py R20`: 6 of 6 FAIL. After: 6 ok. There is nothing to compute for this finding; the evidence is the text |
| R21 | Seven items. (1) The five spec files now cite D-001 and D-006 for "Path A or B is open" (D-005 only places the kill tests). (2) `docs/benchmarks/BENCHMARKS.md`: "at most one tick" of rollback at 8 ms, as BC-02 says (2 x 8 = 16 ms of 16.7 ms). (3) `ARCHITECTURE.md` 8 now describes the helper as `FFI.md` 6 does: it reserves what was asked plus 50%. (4) The manifold field lists of `ARCHITECTURE.md` 4.1 and `NETCODE.md` 3 are now the same list, and it is the one check script N adds up. I kept "approach speed at tick start" in the snapshot, as NETCODE had it. It is written and read inside one tick, so it may not need to be state; I did not remove it in a fix run (question below). (5) `NETCODE.md` 2 defines "layout signature": engine and determinism version; capacities are not part of it, so `reserve` does not change it. This is a new definition and a proposal; no test covers a restore across a `reserve` yet. (6) Licenses of `criterion`, `cargo-fuzz`, `cbindgen` and `proptest` are listed in `ARCHITECTURE.md` 1 and D-016. `cbindgen` is MPL-2.0, the only tool that is not MIT or Apache-2.0: your decision. (7) `P01-brief.patch`: the tag "[PROPOSED]" is removed from the one new line that also said "accepted"; both result hashes were computed again. The locked `docs/BRIEF.md` was not touched. | Before: `... check_spec_docs.py R21`: 14 of 14 FAIL. After: 14 ok. Licenses: VERIFIED, the `license` field of the newest version in the crates.io registry (`https://crates.io/api/v1/crates/<name>`), read on 2026-12-02: proptest 1.12.0 MIT OR Apache-2.0; criterion 0.8.2 Apache-2.0 OR MIT; cargo-fuzz 0.13.2 MIT OR Apache-2.0; cbindgen 0.29.4 MPL-2.0. Patch: applied to scratch copies outside the project; hashed as the gate does (CRLF read as LF). The method gives the old header's two hashes for the old patch (758ad815...6a57, 793041e5...db49). New: 43db1838...ff7d with all four blocks, 9dbff858...ca7e without block 1. `git apply --check docs/phases/phase-01/P01-brief.patch` against the project prints nothing; `docs/BRIEF.md` is still f1adf336...6258. **My own error:** I first hashed the raw bytes of the scratch copies, which Git had written with CRLF line ends, and got other numbers; the check against the old patch showed it |
| R22 | not started | |

## Fresh-context review (text of the docs run; the table above replaces its status column)
The reviewer was a subagent with no knowledge of this session. It edited nothing. Its full
report is `docs/phases/phase-01/P01-fresh-context-REVIEW.md`.

**It found 22 things: 1 blocker, 10 major, 11 minor. None is fixed. My usage limit ended the
run while I was checking them.** "Confirmed" below means I re-ran the reviewer's script or
checked the lines myself. "Not checked" means I only read the finding.

| # | Level | Finding, in one line | My check |
|---|---|---|---|
| R1 | blocker | KT-3 part C: with one or two point grabbers in mid-air the cube keeps swinging (48.7 J and 10.7 J against a 0.1 J limit), so no correct engine can pass | Confirmed: re-ran the model; the physics is a pendulum |
| R2 | major | MATH 11.5: direction of a saturated grab force not specified; one reading is unstable when two grabbers oppose (457 J in a model) | Confirmed that the model output is as quoted |
| R3 | major | CCD: a swept body already touching is put back at its start every tick; the sweep reads boxes not yet refit; no mechanism for fast kinematic bodies | Confirmed by reading MATH 10.2 to 10.4 |
| R4 | major | CCD: a body just under the sweep threshold can end up to 227 mm inside a wall; the 20 mm claim fails for bodies over about 8 cm | Arithmetic agrees |
| R5 | major | Sleeping pairs are not in the pair set, so their manifolds are dropped at the first tick asleep | Confirmed by reading MATH 5.3 and 12 |
| R6 | major | Bounce tests: the tolerance uses the substep, the rule samples at the tick; the added `g * 0.025 m` lets a ball that does not bounce pass in one corner | Arithmetic agrees |
| R7 | major | The changed-body set is hashed and is cleared by a read, so two peers that poll at different times get different hashes | Confirmed by reading NETCODE 3 |
| R8 | major | 69 of 88 tests have no negative check; 61 no "catches"; KT-2 and KT-3 have none. Gate G1.6 asks for both | Confirmed: re-ran the count |
| R9 | major | MATH 3.3: the rotation update leaves out the principal-frame rotation; wrong for hulls and compounds | Formula read; agrees. Not re-run |
| R10 | major | Solver comparison: each candidate's own parameters are still free, and it is anchored on Soft Step | Agrees with MATH 8.7 as written |
| R11 | major | Kill tests not complete: differences from D-002 not listed in the file; undefined varied runs; missing details in KT-2 and KT-3 part A | Confirmed by reading section 2 |
| R12 to R21 | minor | joints sag by the same formula as contacts; rolling-sphere anchor risk; two wrong claims about spheres in 3.3; one hard-coded pass in the check script; weak oracles; gaps in phase 10 tests; cross-document slips | Not checked, except R15 (the hard-coded line exists) and R21 (two of the slips) |
| R22 | minor | placeholders in NOTES.md and STATUS.md | Fixed in this text |

What the reviewer found correct is at the end of its report: the check script's output, the
formulas it re-derived, five sources it opened, both patches and the housekeeping.

**My plan for the fixes, not started:** move the grabbers of KT-3 parts B and C so that no
undamped swing exists (one at the centre; two on a line through the centre) and keep
D-002's rule; state the grab force as a spring and damper along the error, clamped in size;
put every test into the full format; scale the contact margin with speed and state the
start-in-contact rule; carry sleeping manifolds; take the changed-body set out of the hash;
fix 3.3 and add such bodies to the script. Each is a new proposal and none has been reviewed.

## Deviations from the spec or plan
1. **The check script sits in `docs/spec/`.** BRIEF section 12 lists only documents there.
   Phase 0's script was kept next to the research it checks (D-007), so I did the same.
   Its saved output is `docs/phases/phase-01/check_spec_math.out.txt` (the `logs/` folder
   next to it is ignored by git, so the output is not in there). Say so if you want either
   moved (D-016).
2. **Four places where the specs depart from Phase 0 or from the brief's wording.** Each is a
   proposal with its own decision entry, and each needs your yes:
   - Rotation: a splitting rule in place of the implicit gyroscopic step that Phase 0 named
     as the leading option (D-011).
   - Full buffers: refuse the step with the world unchanged, in place of BC-25's "drop
     contacts in a fixed order and report" (D-010).
   - EPA is specified as "assessed, not used". BRIEF 5.6.3 lists EPA among the things to
     specify (D-012).
   - The broad-phase tree's shape and the islands are derived data and are not in the
     snapshot. BRIEF section 6 lists "broad-phase state" and "islands" (D-013). What the
     tree is built from is in the snapshot.
3. **The kill tests differ from D-002's text in seven points** (D-015 lists them). The two
   that change a pass rule: KT-2's creep rule allows 0.1 mm of noise, and KT-3 part C uses
   a fixed 0.1 J in place of "1% of its peak".
4. **A first guess in the check script was wrong and I withdrew it.** I had written the
   expectation "the flip-interval error stays below 1.0 x (spin x step)^2" before running.
   It failed (ratio 7.9). The cause is real: the time between flips grows like the
   logarithm of 1 over the wobble, so a small wobble magnifies any error. I did not move
   the bound until it passed. I removed the claim, limited the test to wobbles of 10% and
   more, and gave AT-03-04 a limit per tick rate (2%, 1%, 0.5%) that the model meets with
   room. The script keeps a comment saying this happened.
5. **Changed without being named by you:**
   - `docs/CHAT_HANDOFF.md`: the sentence "I must be able to explain every part." is
     removed, to match D-008.
   - `docs/research/BRIEF_CHANGES.md`: BC-36 rewritten to fit D-008; new BC-37 (CLAUDE.md
     line 4 still states the "explain" requirement; proposed, no patch); a note at BC-25
     that Phase 1 proposes the other option; the status list.
   - `docs/research/RESEARCH.md`: one dated note. `docs/phases/phase-00/NOTES.md`: a note
     at the top saying what changed after that run. The text below it is left as history.
   - Notes inside D-002, D-004, D-005, D-006 and D-007 that point to D-008 and D-015.
     Approved text was not reworded.
6. **CLAUDE.md line 4 and D-008 disagree** ("The user must be able to explain every part of
   it"). CLAUDE.md is locked. I followed D-008, your later statement (BC-37).
7. **The template's last section** ("three questions to check the user's understanding") is
   kept, since the template is what I was told to follow. D-008 dropped the requirement
   behind it. Skip it if you like.

## BLOCKED
None. The run is unfinished, which is different: the fixes are known work, not a block.

## Known limits
- **Nothing here is tested by an engine.** Every limit in ACCEPTANCE.md is a formula, a
  model result or a product judgement. The first real evidence is Phase 2 (G2.7) and
  Phase 3.
- **The check script is a model, not the engine.** It uses Python floats (64-bit). The
  engine will use 32-bit floats. Where that matters the script says so.
- **Sources not opened in this run.** The papers behind the splitting rule (McLachlan 1993,
  Reich 1994, Hairer, Lubich and Wanner) are named from memory and marked UNVERIFIED in
  MATH.md 3.3. The derivation and the model stand without them. The links in
  `P01-brief.patch` are the ones Phase 0 opened; they were not opened again.
- **The Unreal coordinate conversion** in FFI.md 9 is UNVERIFIED (no Unreal source was
  opened). Unity's is checked by arithmetic in the script, not in Unity.
- **The solver is not chosen** and cannot be before Phase 8. MATH.md 8 specifies what all
  three candidates share and the plan to choose.
- **Many numbers are [PROPOSED]**: the tolerance table in MATH.md 1, the CCD envelope, the
  limits of phases 10, 12 and 13, the capacity defaults.
- **Clippy and the lint list are untested** on this PC. The 8 deferred entries are still
  not in the locked file (reminder below).
- The specs are long (about 2,700 lines without the script). I expect mistakes that one
  review did not find.

## Benchmarks
NOT RUN. No engine exists. `docs/benchmarks/BENCHMARKS.md` is a plan and holds no result.
The byte counts in its section 5 are sums of field sizes from NETCODE.md section 3, added
up by the check script (section N). They are arithmetic, not measurements.

## Scenes to open
None. A documents run has no scenes.

## What I am least sure about
1. **Whether this engine can meet its own contact limits.** A soft contact under a steady
   load rests at depth `(load / effective mass) / omega^2`, with `omega = 2 pi x contact
   hertz` (MATH.md 8.3). At the contact stiffness Box2D ships (30 Hz), the
   lowest box-on-box contact of the 15-box stack sits 7.7 mm deep and the 1,600 N wall
   press 2.25 mm, before the 2 mm slop. The limits are 10 mm (AT-09-01) and 5 mm (KT-3
   part D). They may need stiffer contacts (60 Hz), and stiffer contacts cost stability.
   The script checks the formula, not a stack.
2. **The splitting rule inside a contact solver.** The model shows it is far better for a
   free body. Nobody, including me, has run it with contacts, and I did not open the
   literature. If it misbehaves, AT-03-04 and AT-03-05 need new limits from you.
3. **Refusing a step when a buffer is full** (D-010). It is clean for determinism. A host
   that mishandles the error freezes. I do not know which failure real users would rather
   have.
4. **KT-3 as a fair test for outside engines.** The settings grid has three settings that I
   believe every candidate has. An expert in Box3D, Jolt or Rapier might know a setting
   that changes the result. Nothing was run to find out.
5. **The f32 working range of 4 km** and the tolerances that depend on it. They come from
   float spacing arithmetic, not from a scene.
6. **"Every source of divergence"** in DETERMINISM.md. The list is what I know and what
   Phase 0 found. A thirty-third source would not surprise me.

## Questions for the user
**First: do you want a fix run for the 22 review findings before you decide anything
below?** I recommend it. Several decisions (D-011, D-014, D-015) will change with the fixes.

Decisions (each is "Approved by user: not yet" in `docs/DECISIONS.md`):
1. **D-015 and the lock.** Read ACCEPTANCE.md section 2 and the seven differences from
   D-002. Then lock the file, or say what to change. Until it is locked the kill-test
   numbers are not final, and G2.7 must not run.
2. **D-010:** refuse the step when a buffer is full (changes BC-25), or keep drop-and-report?
3. **D-011:** the splitting rule for rotation, or the implicit step with new limits for
   AT-03-04 and AT-03-05?
4. **D-012:** no EPA. Agreed?
5. **D-013:** tree shape and islands derived, not in the snapshot. Agreed?
6. **D-009, D-014, D-016:** the toolkit crate, the solver comparison criteria, the tools and
   smaller choices.
7. **`P01-brief.patch`:** apply all four blocks, or leave out block 1 (BC-36)? And BC-36's
   alternative wording?
8. **BC-37:** remove the "explain" sentence from CLAUDE.md line 4?
9. **The tests I found missing** (ACCEPTANCE.md section 6) have no gate number. Do you want
   roadmap lines for them? That is a change to a locked file.
10. **Where the check script lives** (deviation 1).

Reminders you asked for or that have no other home:
- **The 8 deferred lint entries** (`gamma`, `ln_gamma`, `erf`, `erfc`, for `f32` and `f64`):
  add them to `tools/gate/core-clippy.toml` when the toolchain is pinned in Phase 2, after
  testing whether Clippy accepts them. It is one more change to a locked file.
- Install Rust before Phase 2. Prompt 2 has no step for G2.7 yet.
- The five developer questions at the end of DECISIONS.md are not posted yet, as far as
  the files show.

## Plain-language explanation
**The main idea of this phase.** Before any code exists, write down what the engine must
do in a form that can be checked later without trusting the engine. So every test says
where its expected number comes from: a formula worked out on paper, or a slow, simple
second program that shares nothing with the engine. And the two tests that decide whether
this project should exist at all (the kill tests) get their numbers now, before anyone has
seen a result, so they cannot be bent afterwards.

Three things the specs settle that are easy to say:
- **One tick is a fixed list of stages**, and the first two only look, they do not change
  the world. That is why a tick that runs out of room can stop with nothing changed.
- **Everything the next tick depends on is in the snapshot**, and things that can be
  rebuilt (the search tree, the islands) are rebuilt, not saved. Two machines with the same
  snapshot then give the same next tick, whatever happened to them before.
- **Contacts are soft springs, and soft springs sag.** How far is a formula, and the limits
  in the tests have to be honest about it.

Three questions (optional since D-008):
1. Why must the kill-test numbers be fixed before an engine is run on those scenes?
2. Why does refusing a full step keep two players in sync when dropping contacts might not?
3. A 15-box stack with soft contacts sits a few millimetres into the ground even when it is
   perfectly still. Why is that not a bug, and what would make it one?

## Evidence
Commands and their real output. All were run on 2026-12-02 on this PC.

**Gate check before any edit:**
```
> python tools/gate/gate.py check --phase 1 --type docs
VERDICT: GREEN
  [warn] NOTES.md for this phase is missing.
Lock code: 31e24c88135d
gate exit=0
```

**Gate check at the end of the run:**
```
> python tools/gate/gate.py check --phase 1 --type docs
VERDICT: NEEDS YOUR APPROVAL
  [approval] New protected files need your review: docs/spec/ACCEPTANCE.md
Lock code: 31e24c88135d
gate exit=0
```

**No Rust on this PC:**
```
> rustc --version; cargo --version
/usr/bin/bash: line 7: rustc: command not found
/usr/bin/bash: line 7: cargo: command not found
```

**Housekeeping 2: the Phase 0 patch is applied and the hashes are the real ones.**
```
> git apply --check --reverse docs/phases/phase-00/P00-locked-files.patch
exit=0
> git apply --check docs/phases/phase-00/P00-locked-files.patch
error: patch failed: docs/ROADMAP.md:57
error: docs/ROADMAP.md: patch does not apply
error: patch failed: tools/gate/core-clippy.toml:7
error: tools/gate/core-clippy.toml: patch does not apply
exit=1
> grep -c 'path = "f' tools/gate/core-clippy.toml
66
> sha256 with CR bytes removed (the way gate.py hashes)
f1adf336f8846cba993510bdd97c9acf154a4ba2912eb29d50c61c4c4d3c6258 docs/BRIEF.md
bb8c13b9a6df6c28339d218868b8babd9aeff7860c466bb9053d34580ee9e6a8 docs/ROADMAP.md
45cc81a4a1064ab6967bed12a451e07726638805e7fb6a6c7c5478f93fca98d2 tools/gate/core-clippy.toml
```
`docs/ROADMAP.md` at commit 527368d (Phase 0 approval) hashed to `940f2f0f...`; at 72022f8
and today to `bb8c13b9...`. `core-clippy.toml` is `45cc81a4...` at ae58d3d, 527368d and
72022f8. The reverse check passes and the forward check fails, which is what "already
applied" looks like. The diff part of the patch file has sha256 `6a264dcf83eb9402...`
before and after the header was rewritten.

**Housekeeping 3: the brief patch fits, and no locked file was touched.**
```
> git apply --check --verbose docs/phases/phase-01/P01-brief.patch      (changes nothing)
Checking patch docs/BRIEF.md...
exit=0
> git apply --numstat docs/phases/phase-01/P01-brief.patch
52	16	docs/BRIEF.md
> git diff --quiet HEAD -- docs/BRIEF.md docs/ROADMAP.md tools/gate tools/guard .claude CLAUDE.md .gitattributes acceptance
exit=0
```
Earlier in the session, in throwaway clones of the repository outside the project (the
scripts are in the ignored folder `docs/phases/phase-01/logs/`):
```
clone 2: git apply --check --verbose  ->  "Checking patch docs/BRIEF.md..."  exit 0
         git apply --numstat          ->  52 16 docs/BRIEF.md ; git apply exit 0
copy without block 1: 17 lines removed (the "@@ -10,13" line and the 16 after it)
clone 3: git apply --verbose          ->  hunks placed at 58 (offset -2), 150, 254 ; exit 0
         git apply --numstat          ->  49 15 docs/BRIEF.md
verify_brief_patch.py:
  CR bytes 0 | LF 219 | header lines 96 | blocks 4
  with all four blocks    758ad815b7b4052330e7abc9314d5763c329133d6b01d9541b80c85f67d36a57
  without block 1         793041e5e567de08e9d4d09fcc39cb12dbf73f664095efc13108bc9a5f33db49
  project BRIEF.md today  f1adf336f8846cba993510bdd97c9acf154a4ba2912eb29d50c61c4c4d3c6258
```

**The check script.**
```
> python -I docs/spec/check_spec_math.py > docs/phases/phase-01/check_spec_math.out.txt
exit=0        (Python 3.15.2; about 15 seconds)
> last line of the output
ALL CHECKS PASSED
> count of "ok" lines: 42 ; count of "FAIL": 0
```
Run a second time later in the session into a temp file: the same as the saved file (a diff
after removing CR bytes shows nothing). The reviewer ran it too and got the same output.
One of the 42 checks is a hard-coded pass (review R15), so 41 are real.
The lines that matter most, copied from that file:
```
      inertias (1,2,3), spin 5 rad/s, perturbation 10%:
        implicit Euler, one Newton step (Catto)   60 Hz: energy  30.2982%   |L| -16.05502%   direction  3.1333 deg   flip interval  0.454%
        implicit Euler, one Newton step (Catto)  240 Hz: energy   9.1467%   |L|  -4.58982%   direction  0.5169 deg   flip interval  0.114%
        explicit, |L| restored (as Jolt does)     60 Hz: energy   0.3713%   |L|  -0.00000%   direction  1.4979 deg   flip interval  5.422%
        explicit, |L| restored (as Jolt does)    240 Hz: energy   0.1458%   |L|  -0.00000%   direction  0.2151 deg   flip interval  1.323%
        splitting, sin and cos                    60 Hz: energy   0.0047%   |L|  +0.00000%   direction  0.0000 deg   flip interval  0.026%
        splitting, sin and cos                   240 Hz: energy   0.0003%   |L|  +0.00000%   direction  0.0000 deg   flip interval  0.002%
        splitting, rational rotations             60 Hz: energy   0.0045%   |L|  +0.00000%   direction  0.0000 deg   flip interval  0.045%
        splitting, rational rotations            240 Hz: energy   0.0003%   |L|  +0.00000%   direction  0.0000 deg   flip interval  0.003%
    proposed rule over 90 random bodies (inertia ratios 1.3-2.5, spin 2-10 rad/s, perturbation 10-30%), 30 per rate:
       60 Hz: largest energy change 0.0931%, largest flip-interval error 0.463%
      120 Hz: largest energy change 0.0390%, largest flip-interval error 0.110%
      240 Hz: largest energy change 0.0066%, largest flip-interval error 0.023%
    implicit rule, 40 random bodies from the same ranges: 60 Hz: energy change up to 56.4%, flip-interval error up to 1.00%; 240 Hz: energy change up to 24.2%, flip-interval error up to 0.50%
    ok   steady overlap = a_load / (2 pi f)^2: worst relative difference 4.7e-15 over 40 random cases
    one box on the ground: 30 Hz -> 0.28 mm, 60 Hz -> 0.07 mm, 120 Hz -> 0.02 mm
    bottom of a 15-box stack, effective mass m: 30 Hz -> 4.14 mm, 60 Hz -> 1.04 mm, 120 Hz -> 0.26 mm
    box pair under 14 boxes, effective mass m/2: 30 Hz -> 7.73 mm, 60 Hz -> 1.93 mm, 120 Hz -> 0.48 mm
    grab press, 1600 N on 20 kg: 30 Hz -> 2.25 mm, 60 Hz -> 0.56 mm, 120 Hz -> 0.14 mm
```

**NOT RUN, and why:**
- `cargo clippy`, `cargo build`, `cargo test`: no Rust on this PC, and there is no code.
- `gate.py report`, `lock`, `unlock`: only you run them.
- Any outside engine on the kill-test scenes: that is G2.7 in Phase 2.
- The web links in the brief patch and the papers named in MATH.md 3.3: not opened in
  this run.
