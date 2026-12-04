# Phase 01 notes (written by Claude Code; rewritten every run)

- Run type: **fix** (fix run 3), for the three open points O-1 to O-3 that fix run 2 found
  and left open, on the user's decisions of 2026-12-03 (D-020). No review named them. The
  report of fix run 2 is in git: `git show 136140d:docs/phases/phase-01/NOTES.md`.
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`). The session
  reports a reasoning effort of 80; I do not know its name for that level.
- Date: 2026-12-03; it ended a few minutes after midnight. The session was shortened into
  a summary at least twice, so part of it was done from the files, the saved outputs and
  the commits.
- No engine code was written. Rust is not installed on this PC. **Clippy did not run.
  Nothing was compiled. No Rust test ran.** Everything "run" below is a Python script
  (Python 3.15.2, `python -I`).

## Result in three lines
1. **O-2 is fixed as ordered. O-1 and O-3 got the changes you ordered, and for both the
   model says the engine as specified still fails the test in part.** O-1: 10 of 60 boxes
   at the corner of AT-08-03's stay range still slide away (16 before); 0 was not
   reached, and no limit was widened. Option (b) gives 1 of 60 and is offered, not
   adopted.
2. **O-3 is half done and half BLOCKED, and it found a new open point, O-4.** AT-10-08
   now says how the pushed body is turned (square on; no new number). Its speed rule,
   checked in a three-dimensional model of the scene, holds for the sphere. For a box, a
   capsule and a hull hit square on, the solver as `MATH.md` writes it leaves the body
   faster than the plate in 306 of 900 cases. I did not widen the rule, did not take the
   shapes out of it and did not change the solver. That is yours to decide.
3. Nobody has reviewed this run. `gate.py check` says NEEDS YOUR APPROVAL, as before
   (`ACCEPTANCE.md` is protected and not locked). Lock code: 31e24c88135d.

## Gate criteria and evidence
"MET" means: the document exists and has the listed content, and where a review or an
open point objected there is a change and a passing check. It does not mean a reviewer
agreed. Nothing in this phase is shown by a running engine.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G1.1 ARCHITECTURE.md and MATH.md with derivations, data layout, step order, API and rejected options | `docs/spec/ARCHITECTURE.md` (4.1 and stage 2 changed: the slip flag); `docs/spec/MATH.md` (changed in this run: 8.6 a note, 8.7 a note, 9.1 two bullets, 9.3 rewritten, 10.1 and 10.4 a note each) | MET as documents. The changes are unreviewed |
| G1.2 A solver comparison plan with decision criteria fixed in advance | `docs/spec/MATH.md` 8.7; D-014. No criterion, value list or hurdle value changed. Scene 5 was checked again | MET, with two open points: 1 of 23 modelled stay cases of scene 5 still fails (O-1); and the model says one pass per substep, which the plan fixes for Soft Step, fails AT-10-08 for three shapes (O-4) |
| G1.3 DETERMINISM.md lists every source of divergence and how each is handled or tested | `docs/spec/DETERMINISM.md` (not edited in this run) | MET as a list, as before |
| G1.4 NETCODE.md: snapshot contents, both networking models, what the engine will not do | `docs/spec/NETCODE.md` 3, row 9: the slip flag of `MATH.md` 9.3 is in the manifold section, so it is saved and hashed. This run **adds state** | MET as a document. No test restores a snapshot between the two ticks in which a point turns kinetic |
| G1.5 FFI.md: ABI rules, panic and error handling, lifetimes, coordinate conversion | `docs/spec/FFI.md` (not edited in this run) | MET, as before |
| G1.6 ACCEPTANCE.md: every test in the required format with parameter ranges and a negative check | `docs/spec/ACCEPTANCE.md` 3 (93 tests, none added or removed); `check_spec_docs.py R8` still passes | MET in form. **In substance:** AT-08-01 is now defined and passes in the model (one small thing left, question 3). **AT-08-03 and AT-10-08 are defined, and the model says the engine as specified fails each in part** (O-1; O-4). They are in its section 10, items 13, 14 and 17 |
| G1.7 Every item in PROBLEMS.md maps to a feature and a test, or is out of scope | `docs/spec/ACCEPTANCE.md` 8 (not edited in this run) | MET, as before |
| G1.8 Benchmark plan with no invented numbers. A fresh-context review of all documents | `docs/benchmarks/BENCHMARKS.md` (not edited); reviews 1 and 2 | Plan: MET. **A fresh-context review of fix run 2 and of this run: NOT RUN** |
| Your order: fix only O-1, O-2 and O-3 | The three rows below; "Deviations" 7 and 11 list what else was touched | MET, with three small additions that I name there |
| O-1: reproduce 16 of 60, then show 0 of 60; scene 5 and AT-08-04 checked again; no limit widened; if 0 cannot be reached, say so with numbers and offer option (b) without adopting it | Row O-1; script section R; `check_spec_docs.py O1` | **0 of 60: NOT MET (10 of 60).** The rest: MET |
| Rule (a) stays; the N2 redefinition is not written into the specs | `check_spec_docs.py O1`: "rule (a) stays: the rule of MATH 9.1 is character for character what fix run 2 left"; "the N2 redefinition is not written into the specs" | MET |
| O-2: one derived tick term with the derivation; reproduce the 11% first | Row O-2; script section R; `check_spec_docs.py O2` | MET |
| O-3: the option with the fewest new numbers, which and why; the speed rule replaced by one that is checked in a model of the scene | Row O-3; script section T; `check_spec_docs.py O3` | The option: MET. **The rule: NOT MET for three of four shapes.** The model does not support the rule's upper bound for them and I did not write one that it does support (see BLOCKED) |
| The minor things NOTES listed as left open, only if small | "Deviations" 11 | One done (a script check of the marks). The others are your decisions or are not small |
| Your decisions recorded with the date; everything else "not yet approved" | D-020 (2026-12-03) | MET |
| Commit after each finding; the table kept as the run went | 3 commits and the last one, under "Evidence" | MET. The model script is one file: see "Deviations" 8 |
| Changed text marked "unreviewed (fix run 3)" | `check_spec_docs.py MARKS3` compares every block with fix run 2's text | MET, and now by a script |
| No lock, report, unlock, G2.7 run; no edit of a locked file, BRIEF.md or README.md; KT-2 and KT-3 not tuned | `git diff --quiet b0e220a -- <locked files>`: exit 0; README.md: exit 0; `check_spec_docs.py N10`: "KT-2 and KT-3 are byte for byte what review 2 read, but for the one added paragraph on stiffness" (that paragraph is fix run 2's). All three under "Evidence" | MET |
| Nothing claimed to have run in Rust | This file | MET |
| E1 Outside gate report has no RED | You run the report | NOT RUN (yours). My `check`: under "Evidence" |
| E3 Each criterion maps to a document section | This table | MET |
| E8 Known limits written down; README matches what exists | "Known limits" and "Still unfixed" below. README.md is unchanged and lists no capability | MET |
| E11 I approve: tag and lock | Yours | NOT RUN |

E2, E4 to E7, E9 and E10 do not apply to a documents phase.

## Review findings handled (fix runs only)

These are not review findings: no review named them. Fix run 2 found them. Every model is
plain Python in double precision (`docs/spec/check_spec_math.py`, sections by letter).
"Before" is a check that shows the fault with the text as fix run 2 left it (commit
136140d).

| Finding | What I did | Evidence |
|---|---|---|
| O-1 | **Both changes you ordered are written. 0 of 60 was NOT reached: 10 of 60 at the corner of the stay range, where it was 16. O-1 stays open.** (1) AT-08-03 states the start (created at rest, `LINEAR_SLOP` inside the surface) and that the first 0.5 s are settling. The stay rule is now: less than 1 mm from the placing during the settling, and less than 1 mm during the 5 s after it. No limit was widened; the settling got the same 1 mm as its own limit (my choice; cost stated in the test: up to 2 mm after 5.5 s, where it was 1 mm after 5 s). (2) `MATH.md` 9.3: a point is kinetic only if its slip is above `STATIC_FRICTION_SPEED` at this tick start and was above it at the last one. **This adds state:** one flag per contact point, in the manifold, the snapshot and the hash (`NETCODE.md` 3 row 9, `ARCHITECTURE.md` 4.1 and stage 2, note in D-013). **Why 0 cannot be reached by 9.3 alone:** with no point ever sorted kinetic, 3 of 60 boxes still slide away on static friction, through the third branch of `MATH.md` 9.1. My sentence in fix run 2 that the cause is in 9.3 alone was wrong, and is corrected in 9.1, 9.3, D-018 and ACCEPTANCE section 10. **Option (b), offered and not adopted:** 1 of 60 at the corner; on four sets of 60 boxes 8 of 240 at 60 Hz and 0 of 240 at 120 Hz, against 33 and 8 with rule (a). Rule (a) stays, as you decided. Scene 5 and AT-08-04 were checked again. | Before, `python -I docs/spec/check_spec_math.py r`: "ok O-1 reproduced: at the corner of AT-08-03's stay range the modelled box slides away, the same boxes with either rule: 16 of 60". After: "ok O-1 after fix run 3: the change to 9.3 lowers the count and does NOT reach 0 with MATH 9.1: 10 of 60 fail, and 10 of them slide away for good; 16 before"; "33 of 240 fail at 60 Hz (32 slide away), 8 of 240 at 120 Hz (6)"; "no point ever kinetic: 8 (3), of 60"; option (b): "1 of 60", "8 of 240 fail at 60 Hz (5 slide away)", "0 + 0 + 0 + 0 = 0 of 240" at 120 Hz. In range: "MATH 9.1 now: stay: 0 of 43 move 1 mm or more (largest 0.429 mm in the settling, 0.014 mm in the 5 s after it); slide: 0 of 37 outside 2%". AT-08-04: "largest error / tolerance 0.44 now and 0.44 then; largest drift / (0.5% of d) 0.29 now and 0.29 then". Scene 5: "case [44] before, [44] now; with option (b): 0 of 23". `check_spec_docs.py O1`. Commit "P01 fix: O-1". |
| O-2 | **Fixed as you ordered: one derived tick term, on the far side.** AT-08-01 now asks for `d` between `d - 2%` and `d + 2% + 5 v0 h_tick / 7`. Derivation, in the test: the place is read at the end of the first tick that finds the slip gone; that is less than one tick after `2 v0 / (7 mu g)` and never before it; the sphere rolls at `5 v0 / 7` meanwhile. The 2%, the speed limit and the time limit are unchanged. Stated in the test: where `mu / v0` is large the far side is wide (up to 45% beyond `d` at `v0` 1, `mu` 0.9), and there the speed limit carries the test. **Found on the way, not changed (question 3):** the near side. The step scheme leaves the sphere `v0 h / 7` behind the analytic path, which is 2.08% of `d` at one place in the ranges (`v0` 1.03, `mu` 0.9); the model is 1.86% short there, so it passes with little room. A second term would close it; you ordered one. | Before, `python -I docs/spec/check_spec_math.py r`: "ok O-2 reproduced: a correct sphere misses AT-08-01's 2% on d in part of the test's range: 11.0%"; "ok O-2 reproduced on the whole range: ... 128 of 308 at 60 Hz (worst 36.2%), 65 of 308 at 120 Hz (worst 17.0%)". After: "ok the derivation's first step: the slip is seen to end less than one tick after 2 v0 / (7 mu g), and never before it: 0.006 to 0.997 ticks late"; "ok O-2 fixed: every sphere is between d - 2% and d + 2% + 5 v0 h_tick / 7 (one tick of rolling, on the far side only): far side: at most 0.87 of the tolerance; near side: at most 0.19 of the 2%"; "ok the near side at its worst ...: still inside the 2%: v0 1.0299, mu 0.9: 1.86% short of d. The bound v0 h / 7 is 2.08% of d there". `check_spec_docs.py O2`. Commit "P01 fix: O-2". |
| O-3 | **The option is chosen and written. The rule's upper bound for three shapes is BLOCKED.** (1) **The option: the first of the three ways. AT-10-08 says how the pushed body is turned: square on to the plate** (box: edges along the axes; capsule: its axis parallel to the face; hull: the hull of two centred rectangles). It needs no new number. A spin limit is a new number, and spin does not tell the cases apart (bodies hit square on spin at up to 18.8 rad/s in the model). Keeping the rule for any orientation fails: 210 of 389 boxes turned at random are outside it. **A turned body is now in no test.** (2) **The speed rule was checked in a model of the scene (script T: three dimensions, the rows of `MATH.md` 8.4 in the order of 8.5 with one pass per substep, friction by 9.1 to 9.3, the pass of 9.6, the margin of 10.1; no sweep).** Sphere: holds, 1.000000 of the plate's speed. Lower bound (0.98): holds for every shape, lowest 0.9998. **Upper bound (the plate's speed + 0.1 m/s), box, capsule and hull: 306 of 900 outside, by up to 2.15 m/s.** With the solve run to the end and no restitution pass for this pair the rule holds, so the rule fits the scene and the solver as written misses it. **I left the rule's two numbers as they were.** The test also got a definition of "first contact", and the spin is reported. `MATH.md` 8.6, 10.1 and 10.4 and D-017 have a note; no rule of the solver or of D-017 changed. | Before, `python -I docs/spec/check_spec_math.py t`: "ok O-3 reproduced in a model of the scene: a box that is hit off its centre of mass does not have the plate's speed 30 ticks later: 210 of 389 outside the rule that came from the one-dimensional model". After: "ok square on, the sphere (one contact point): the speed rule holds in the model of the scene, as it did in one dimension: 0 of 300 outside; share 1.000000 to 1.000000; no spin; no overlap"; "ok square on, every shape: the LOWER bound ... holds ...: lowest share 0.9998 in 1200 cases"; "ok square on, box, capsule and hull: the UPPER bound (the plate's speed + 0.1 m/s) is NOT met with the solver as MATH 8.5, 8.6 and 9.6 write it. OPEN (O-4): outside in 107 + 109 + 90 = 306 of 900, by up to 2.15 m/s (up to 1.156 of the plate's speed); they spin at up to 18.8 rad/s although they are hit square on"; "ok the speed rule is right for this scene: with the solve run to the end and no restitution pass at e = 0, every body has the plate's speed: 0 of 120 outside". `check_spec_docs.py O3`. Commit "P01 fix: O-3". |

### Found in this run, NOT fixed

| Id | What | Evidence | What could settle it (each is your decision) |
|---|---|---|---|
| O-4 | **For a box, a capsule and a hull that a fast kinematic plate hits square on, the model says the solver as `MATH.md` 8.5, 8.6 and 9.6 write it does not give the plate's speed.** The body leaves faster than the plate and spinning. Two causes in the model. (1) The warm start applies the stored impulse again in every substep; after a hard push that impulse is large, and one pass over the manifold's points does not take all of it back. (2) The pass of 9.6 is run for a pair with restitution 0; it then stops a point that has not touched yet, and it goes through the points once. A sphere has one point and shows neither. | Script T: "outside in 107 + 109 + 90 = 306 of 900, by up to 2.15 m/s"; with the plate at 1 to 2 m/s "outside in 3 + 2 + 5; up to 1.190 of the plate's speed"; "one pass and no pass of 9.6: 107 of 300; 16 passes with the pass of 9.6: 11 of 300; both as MATH has them: 97 of 300"; "64 solve and relax passes per substep, and no pass of 9.6 for this pair (restitution 0): outside in 0 of 120; at most 0.017 m/s above the plate's speed". A model, no engine, no sweep. | (a) Change the solver: more passes per substep, and no pass of 9.6 where restitution is 0. That touches `MATH.md` 8.6 and 9.6 and the settings D-014 fixes for the comparison. (b) Keep the solver; write the upper bound for the sphere only and report the other shapes. (c) Keep the solver; give the other shapes a derived, much weaker bound (at most twice the plate's speed). (d) Change nothing and let Phase 8's prototypes show whether a real engine does it. Until you choose, (d) is what the documents say. |
| The row of `MATH.md` 8.4 between touching and `LINEAR_SLOP` deep | **The box model of script R does not read 8.4 word for word there**, and review 2's script does not either: both let a point close freely until it is `LINEAR_SLOP` deep. 8.4 says the rigid row ends at touching. | Script R, cross-check: with 8.4 word for word AT-08-04 is 0 of 63 outside, the in-range cases of AT-08-03 pass, scene 5 loses the same one case, and the corner is 13 of 60 before and 8 of 60 now. Script T was run both ways too. | Nothing has to change: no result depends on it in kind. If you want the models to follow 8.4 by default, say so; the counts quoted in the documents would move a little (16 to 13, 10 to 8). |
| AT-08-01, the near side of `d` | The step scheme leaves the sphere `v0 h / 7` behind the analytic path. That is 2.08% of `d` at one place in the ranges. | Script R: "the near side at its worst ...: still inside the 2%: v0 1.0299, mu 0.9: 1.86% short of d. The bound v0 h / 7 is 2.08% of d there". | A second term, `v0 h / 7` on the near side. You ordered one term. |

## Deviations from the spec or plan
1. **O-1: "show 0 of 60" was not reached.** 10 of 60 with rule (a); the reason and the
   numbers are in row O-1. You said what to do in that case, and I did that.
2. **O-1: the settling has a limit of its own**, the same 1 mm. You said "settles first".
   Without a limit a box could slide any distance in its first 0.5 s and pass. The cost
   is stated in the test: up to 2 mm from the placing after 5.5 s, where it was 1 mm
   after 5 s. The stricter form (1 mm from the placing over the whole 5.5 s) is in D-020;
   the model passes it too.
3. **O-1 adds simulation state**: one flag per contact point. Fix run 2's rule added
   none. It is in the manifold record, both snapshot kinds and the hash, in this run, as
   the determinism rule asks. The layout arithmetic keeps 264 bytes for a manifold by
   counting the four flags as bits of the point-count word. That is a plan, not a
   measurement.
4. **Scene 5 of `MATH.md` 8.7 takes AT-08-03's start and settling with it** (note in
   D-014). No hurdle value changed. If you read "creep in 5 s" another way, say so
   before Phase 8.
5. **O-2: the term is on the far side only.** The derivation gives it one sign.
6. **O-3: the speed rule's numbers are unchanged, although you asked for a rule that is
   checked in a model of the scene.** The check was made. It supports the rule for the
   sphere and its lower bound for every shape, and not its upper bound for three shapes.
   Writing a rule that the model does support there would have meant widening the bound
   or dropping the shapes. I did neither (see BLOCKED).
7. **Added beyond the three points, each small and each named in the test:** AT-08-03 got
   one negative check (a box that slides in the settling); AT-10-08 got a definition of
   "first contact" and reports the spin; `MATH.md` 8.6, 10.1 and 10.4 and D-013, D-014,
   D-017 and D-018 got notes.
8. **The model script is one file, so two commits hold a model whose text came one
   commit later:** the O-1 commit holds the sphere model of O-2, and the O-2 commit holds
   section T of O-3. Each commit message says so. **The last commit is not only the
   report:** it also holds one more check in section T (the cases that end a tick more
   than 15 mm deep are swept bodies), the sentences that cite it, the marks that MARKS3
   found missing in `MATH.md` 9.3, and the saved outputs run again.
9. **Eight checks of `check_spec_docs.py` about fix run 2's text now read that text in
   git (136140d)**, because this run changed what they looked at, on your decisions: in
   N1, "MATH 9.1 ... adds no state", "MATH 9.3 ... is not stored", three fields "word
   for word what review 2 read" (AT-08-03's Expected and Tolerance, AT-08-01's
   Tolerance), and "section 10 lists O-1, O-2 as open"; in N8, AT-10-08's tolerance
   "word for word" and "O-3 is in section 10". The
   group NOTES reads fix run 2's report there too, as R22 does for the first fix run's.
   No check was removed. What the texts say now is checked in O1, O2, O3 and NOTES3.
10. **A sentence of mine in fix run 2 was wrong:** "the cause is in 9.3, not in point 1"
    (D-018; the same in `MATH.md` 9.1 and ACCEPTANCE section 10). With no point ever
    sorted kinetic, 3 of 60 corner boxes still slide away. Corrected in all three places.
11. **The minor things fix run 2's NOTES listed as left open.** Done, because it is
    small: a script check that every changed block carries the mark (fix run 2 said of
    its marks "no script checks that none was missed"). It found five blocks of
    `MATH.md` 9.3 without a mark, which now have one, and a line of my note in 8.6 that
    began with "0. " and would have been shown as a list item. **Not done, because each
    is your decision and not a fix:** the off-centre yank test (question 6); whether a
    new joint wakes its bodies (question 7); whether NOT RUN is acceptable for the
    largest mesh (question 8).
    **Not done, because it is not small:** the known limit of branch 2 of the friction
    rule; AT-08-06's ratio rule at one substep; a test that restores a snapshot across
    `reserve`.
12. `DETERMINISM.md`, `FFI.md` and `BENCHMARKS.md` were not edited.

## BLOCKED
**Part of O-3: the upper bound of AT-10-08's speed rule for a box, a capsule and a
hull.** `gate.py check` did not stop me; this is a contradiction I will not work around.

- What: you asked me to replace the speed rule with one that is checked in a model of
  the scene. For three of the four shapes the model says the rule's upper bound (the
  plate's speed + 0.1 m/s) is not met by the solver as `MATH.md` writes it.
- Evidence: script T, rows O-3 and O-4 above. 306 of 900 outside, by up to 2.15 m/s.
  With the solve run to the end and no restitution pass at restitution 0: 0 of 120
  outside. So the rule describes the scene correctly and the specified solver misses it.
- Why I stopped: the only rules the model supports for those shapes are a wider bound
  or no bound. CLAUDE.md rule 6 forbids loosening a tolerance or weakening a test, and
  rule 13 forbids changing the solver without asking. The other way out is to change
  the solver's defaults.
- What the documents say now: the rule is unchanged, for all four shapes. AT-10-08, its
  section 10 item 17, `MATH.md` 8.6 and D-020 each say that the model predicts a
  failure. Nothing was widened, narrowed or tuned.
- Options: (a) to (d) in row O-4.
- What you must decide: which of them. I recommend (d) now and (a) as a question for
  Phase 8, because the comparison of 8.7 is where the pass count is decided and a
  model in Python is weak evidence for changing a solver.

## Known limits
- **Everything is a model.** One box on four corner points, one sphere, one ball in one
  dimension, one pushed body against a plane, in Python doubles. No stack, no pile and
  no joint was modelled.
- **AT-08-03 near the corner of its stay range**: the model says the engine as specified
  fails it (O-1).
- **AT-10-08 for a box, a capsule and a hull**: the model says the engine as specified
  fails its speed rule in about a third of the cases (O-4).
- **A body that is turned and pushed by a kinematic plate is in no test.**
- **Script T has no sweep.** 1 of 1,200 square-on cases and 11 of 400 turned boxes go
  deeper than `TOI_ALLOWED_OVERLAP` (15 mm) at a tick end, the deepest 175.7 mm. In each
  of the 12 the body moves 40 mm or more in that tick, so in an engine it is a swept
  body there (`MATH.md` 10.2). What the sweep then does was not modelled. The model
  also fixes each point's lever arm and matrix at the tick start.
- **The slip flag of `MATH.md` 9.3** is covered by AT-03-08's field comparison. No test
  restores a snapshot between the two ticks in which a point turns kinetic.
- **AT-08-01**: where `mu / v0` is large the far side of the distance limit is wide (up
  to 45% beyond `d`), so there the speed limit carries the test. The near side has
  little room at one place (question 3). The test has no number for "the slip is gone".
- **Branch 2 of the friction rule** (`MATH.md` 9.1, "known limit"), as before.
- **AT-08-06's ratio rule** holds at the default 4 substeps and not at 1, as before.
- **AT-13-09** covers a centred, straight pull on a body that is not rotated, as before.
- **AT-07-05's largest mesh** may be NOT RUN on a host that refuses 201 MB, as before.
- Nothing is stubbed: there is no engine code.

## Benchmarks
NOT RUN. No engine exists.

## Scenes to open
None. Phase 1 is documents only.

## What I am least sure about
1. **Whether a real engine shows O-4.** The model is my reading of `MATH.md` 8.4 to 8.6
   and 9.6: lever arms and point matrices fixed at the tick start, the stored impulse
   applied whole at each substep, one pass in point order. Box2D v3 is said to skip its
   restitution pass where restitution is 0 (UNVERIFIED, from memory); `MATH.md` 9.6 does
   not say that. I checked the model three ways: a sphere agrees with the
   one-dimensional model to six digits; with 64 passes a body leaves at the plate's
   speed; the capsule's inertia agrees with a numeric integral.
2. **Why branch 3 of `MATH.md` 9.1 does not hold the corner boxes** (O-1). I showed that
   it does not, with no point kinetic. I did not find the mechanism.
3. **Which reading of the row between touching and `LINEAR_SLOP` deep an engine will
   have** (table above). The counts depend on it a little, the conclusions do not.
4. **Whether a settling with its own 1 mm is what you meant** by "settles first".
5. **The new-point rule of 9.3** (a new point is sorted by its slip alone). A point whose
   feature ID changes while its body rests is "new", and it is at rest, so it is static.
   A point that is new and already slipping is kinetic at once. I did not model a
   contact whose feature IDs flicker.
6. **The near side of AT-08-01** holds by 7% of the 2% at its worst place in the model.

## Questions for the user
1. **O-4 (BLOCKED):** which of (a) to (d) in row O-4?
2. **O-1:** it is still open. Do you want option (b) written out as a proposal (1 of 60
   at the corner; 8 of 240 against 33 at 60 Hz; 0 of 240 at 120 Hz), or the stay range
   of AT-08-03 narrowed, or the corner left as a known failure until Phase 8?
3. **O-2:** may the near side of AT-08-01's distance get `v0 h / 7`?
4. **AT-08-03:** two limits of 1 mm (settling; the 5 s after it), as written, or one
   limit from the placing over the whole 5.5 s?
5. **A turned body pushed by a kinematic plate:** do you want a test for it? It needs
   its own rule and a model with the sweep.
6. **N7 (open since fix run 2):** should a second test yank a body by an off-centre
   grab, or a turned body, next to a wall?
7. **N3 (open since fix run 2):** is "the dropped manifold wakes both islands" what you
   want, or should making a joint wake its bodies?
8. **N9 (open since fix run 2):** is "NOT RUN, reported" acceptable for the largest mesh
   on a host without the memory?
9. Do you want a fresh-context review of fix runs 2 and 3 before you lock
   `ACCEPTANCE.md`? I recommend it. The same author wrote the text and all three sets
   of fixes.

## Plain-language explanation
A box that rests on a slope is held by static friction. The engine decides once per
tick whether each contact point is "sliding", and a sliding point gets the weaker,
kinetic friction. Before this run one tick of fast slip was enough to call a point
sliding. A box that had just been placed could slip that fast for one tick while its
contact settled, was then given the weaker friction, and slid away. Now a point must be
seen slipping fast at two tick starts in a row. That saved some of the boxes at the
steepest allowed slope and not all: a few slide even when no point is ever called
sliding, so part of the fault is in how the friction limit is applied at rest.

The sphere test compared a distance with a formula to within 2%, but the test can only
look at the sphere at tick ends, up to one tick after the moment the formula means, and
the sphere rolls on in that time. The test now allows exactly that much more distance.

The plate test pushed a body with a fast plate that nothing can stop and expected the
body to leave at the plate's speed. That was worked out for a ball. I built the scene
in three dimensions. A ball does leave at the plate's speed. In that model a box that
is hit flat leaves faster than the plate, and spinning, in about a third of the cases,
because the solver goes through its four contact points only once per substep and so
never quite agrees with itself. No engine exists yet to say whether a real one does it.

Three questions to check the picture:
1. A box is placed at rest on a slope it should stay on. Why could one tick of slip
   make it slide away for good before this run, and what does the engine now remember
   for each contact point to prevent that?
2. A sphere stops slipping 0.4 ticks after a tick end. At which moment does the test
   read its place, and how much farther than `d` can that be?
3. A plate hits a box flat on, and the box leaves 10% faster than the plate. Which two
   parts of the solver cause that in the model, and why does a ball not show it?

## Evidence

Commits of this run (`git log --oneline 136140d..HEAD`, before the last commit):

    84b5bf9 P01 fix: O-3: AT-10-08 says the pushed body is square on; its speed rule checked in a 3D model; new open point O-4
    3334331 P01 fix: O-2: AT-08-01's rolling distance gets one derived tick term, on the far side
    94c7688 P01 fix: O-1: AT-08-03 states its start and a settling time; MATH 9.3 needs two tick starts above the speed; 10 of 60, not 0

The last commit holds this file, STATUS.md, the saved outputs, the checks MARKS3 and
NOTES3, and what "Deviations" 8 lists.

The model script (about 9 minutes):

    > python -I docs/spec/check_spec_math.py > docs/phases/phase-01/check_spec_math.out.txt
    exit 0; last line "ALL CHECKS PASSED"; 198 lines "ok", 0 lines "FAIL"

The text checks (R1 to R22, N1 to N11 and NOTES as before; O1, O2, O3, MARKS3 and NOTES3
are new):

    > python -I docs/phases/phase-01/check_spec_docs.py > docs/phases/phase-01/check_spec_docs.out.txt
    exit 0; last line "ALL TEXT CHECKS PASSED"; 405 lines "ok", 0 lines "FAIL"

Three lines of it that the table above cites:

    ok   KT-2 and KT-3 are byte for byte what review 2 read, but for the one added paragraph on stiffness: 14718 characters
    ok   rule (a) stays: the rule of MATH 9.1 is character for character what fix run 2 left
    ok   the N2 redefinition is not written into the specs: MATH 9.6 and 13.2 and AT-13-07 are character for character what fix run 2 left

The numbers each test lost or gained since fix run 2 (a report, not a check):

    > python -I docs/phases/phase-01/check_spec_docs.py NUMBERS3 > docs/phases/phase-01/check_spec_docs.numbers3.txt
    check_spec_docs.py: text checks for the Phase 1 fix run

    NUMBERS3
        AT-08-01: new since 136140d: 0.006 0.08 0.477 0.48 0.87 0.874 0.997 1.03 1.86 120 128 17.0 1e-6 2.08 2026 3 300 308 36.2 43 45 60 65 8
        AT-08-03: new since 136140d: 0 0.014 0.26 0.43 10 120 16 2026 240 275 3 33 43 5.5 60 8 9 9.3
        AT-10-08: new since 136140d: 0.017 0.9998 1,200 1.000000 1.156 10 10.1 107 109 11 16 17 18.8 2.15 2026 210 300 389 450 64 8 8.5 8.6 9.1 9.3 9.6 90
        tests that lost a number since 136140d: 0 of 93; tests with a new number: 3

Locked files, BRIEF.md and README.md:

    > git diff --quiet b0e220a -- docs/BRIEF.md docs/ROADMAP.md tools/gate tools/guard .claude CLAUDE.md .gitattributes acceptance; echo "exit $?"
    exit 0
    > git diff --quiet b0e220a -- README.md; echo "exit $?"
    exit 0

FINAL GATE CHECK OF FIX RUN 3. Run alone, before this file was written and again after
its last edit, with the same output both times:

    > python tools/gate/gate.py check --phase 1 --type fix

    VERDICT: NEEDS YOUR APPROVAL
      [approval] New protected files need your review: docs/spec/ACCEPTANCE.md
    Lock code: 31e24c88135d

No RED. The approval line is expected: `ACCEPTANCE.md` is protected and you have not
locked it. I did not run `lock`, `unlock` or `report`.

NOT RUN: anything in Rust (not installed); Clippy; G2.7; the outside gate report; a
fresh-context review of fix run 2 or of this run.

## Files changed in fix run 3
`git diff --stat 136140d` lists them:

- `docs/spec/MATH.md`: 8.6 (a note), 8.7 (a note on scene 5), 9.1 (two bullets), 9.3
  (rewritten), 10.1 (a note), 10.4 (one table row)
- `docs/spec/ACCEPTANCE.md`: AT-08-01 (Tolerance), AT-08-03 (Setup, Expected, Tolerance,
  Negative check, the open note), AT-10-08 (Setup, Expected, Tolerance); section 10
  items 13, 14 and 17
- `docs/spec/ARCHITECTURE.md`: 4.1 (the manifold row, the layout note), 5 (stage 2)
- `docs/spec/NETCODE.md`: 3 (row 9, the size note)
- `docs/spec/check_spec_math.py`: section R changed (the sorting of 9.3, the settling,
  O-1's counts, the cross-check, the sphere runs of O-2); section T new; section N one
  label
- `docs/DECISIONS.md`: D-020 (new); notes in D-013, D-014, D-017 and D-018
- `docs/STATUS.md`
- `docs/phases/phase-01/NOTES.md` (this file)
- `docs/phases/phase-01/check_spec_docs.py`: groups O1, O2, O3, MARKS3 and NOTES3;
  NUMBERS3; eight checks of N1 and N8 and the group NOTES read fix run 2's text in git
- `docs/phases/phase-01/check_spec_math.out.txt`, `check_spec_docs.out.txt`: saved
  outputs, written again
- `docs/phases/phase-01/check_spec_docs.numbers3.txt`: new

## Still unfixed
Each is a known limit until you decide it.

- **Known limit, O-1:** at the corner of AT-08-03's stay range 10 of 60 modelled boxes
  slide away (33 of 240 on four sets at 60 Hz, 8 of 240 at 120 Hz), and 1 of 23 stay
  cases of scene 5. The engine as specified is expected to fail AT-08-03 there.
- **Known limit, O-4 (BLOCKED part of O-3):** a box, a capsule and a hull hit square on
  by a fast kinematic plate leave faster than the plate in 306 of 900 modelled cases.
  The engine as specified is expected to fail AT-10-08's speed rule for them.
- **Known limit, turned bodies:** AT-10-08 no longer covers a body that is turned, and
  no other test does.
- **Known limit, AT-08-01's near side:** at one place in the ranges the modelled sphere
  is 1.86% short of `d`, against a limit of 2%; the derived bound there is 2.08%.
- **Known limit, the slop band:** the row of `MATH.md` 8.4 between touching and
  `LINEAR_SLOP` deep can be read in two ways, and both scripts were run both ways. For
  script R the documents quote the reading that review 2's script used (16, then 10 of
  60; word for word: 13, then 8). For script T they quote 8.4 word for word (107, 109
  and 90 of 300; the other reading: 34, 38 and 27 of 100).
- **Known limit of branch 2** of the friction rule (`MATH.md` 9.1), unchanged.
- **N2's redefinition** (your preferred option in fix run 2): not built, as you ordered.
- From before this run, unchanged: the locked-file changes that wait for you
  (`P01-brief.patch`, CLAUDE.md line 4), D-009 to D-018 not approved, `ACCEPTANCE.md`
  not locked, Rust not installed.
