# Phase 01 notes (written by Claude Code; rewritten every run)

- Run type: **fix** (fix run 2), for the findings N1 to N11 of
  `docs/phases/phase-01/P01-fresh-context-REVIEW-2.md` (verdict FAIL: 1 blocker, 1 major,
  9 minor). The report of the first fix run is in git:
  `git show fe78bcd:docs/phases/phase-01/NOTES.md`.
- Model and effort (as far as you know them): Fable 5.2 (`claude-fable-5-2`), effort xhigh.
- Date: 2026-12-03. The session was shortened into a summary more than once, so I worked
  from the files, the saved outputs and the commits.
- No engine code was written. Rust is not installed on this PC. **Clippy did not run.
  Nothing was compiled. No Rust test ran.** Everything "run" below is a Python script
  (Python 3.15.2, `python -I`).

## Result in three lines
1. All 11 findings have a fix in the documents, a check that shows the fault on the text
   review 2 read (commit fe78bcd) and a check that passes after. N1 is fixed the way you
   decided. For N2 I took the derived bound and **not** your preferred redefinition; the
   reason is in D-019 and in question 3.
2. **Three open points were found that no review named, and they are not fixed** (O-1,
   O-2, O-3, table below). O-1 matters most: near the edge of its stay range AT-08-03
   fails in the model, with the old friction rule and with the new one.
3. Nobody has reviewed this run. `gate.py check` says NEEDS YOUR APPROVAL, as before
   (`ACCEPTANCE.md` is protected and not locked). Lock code unchanged: 31e24c88135d.

## Gate criteria and evidence
"MET" means: the document exists and has the listed content, and where a review objected
there is a fix and a passing check. It does not mean a reviewer agreed. Nothing in this
phase is shown by a running engine.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G1.1 ARCHITECTURE.md and MATH.md with derivations, data layout, step order, API and rejected options | `docs/spec/ARCHITECTURE.md` (not edited in this run); `docs/spec/MATH.md` 2 to 16. Changed in this run: 8.7, 9.1 to 9.3, 9.6, 10.2 to 10.5, 12, 13.2 | MET as documents. The changes are unreviewed |
| G1.2 A solver comparison plan with decision criteria fixed in advance | `docs/spec/MATH.md` 8.7; D-014. This run changed no criterion; scene 5 was checked again with the new friction rule | MET, with one open point: 1 of 23 modelled stay cases of scene 5 fails with either friction rule (O-1) |
| G1.3 DETERMINISM.md lists every source of divergence and how each is handled or tested | `docs/spec/DETERMINISM.md` (not edited in this run) | MET as a list, as before |
| G1.4 NETCODE.md: snapshot contents, both networking models, what the engine will not do | `docs/spec/NETCODE.md` (not edited in this run). No fix of this run adds state: the friction rule and the joint condition use what is stored already | MET, as before |
| G1.5 FFI.md: ABI rules, panic and error handling, lifetimes, coordinate conversion | `docs/spec/FFI.md` (not edited in this run) | MET, as before |
| G1.6 ACCEPTANCE.md: every test in the required format with parameter ranges and a negative check | `docs/spec/ACCEPTANCE.md` 3 (93 tests, none added or removed); `check_spec_docs.py R8` still passes | MET in form. **Not met in substance for three tests:** AT-08-03 (O-1), AT-08-01 (O-2) and AT-10-08 (O-3) can fail a correct engine or are not fully defined. They are listed in its section 10 |
| G1.7 Every item in PROBLEMS.md maps to a feature and a test, or is out of scope | `docs/spec/ACCEPTANCE.md` 8 (not edited in this run) | MET, as before |
| G1.8 Benchmark plan with no invented numbers. A fresh-context review of all documents | `docs/benchmarks/BENCHMARKS.md` (not edited); reviews 1 and 2 | Plan: MET. Review 2 read the first fix run and said FAIL. **A fresh-context review of fix run 2: NOT RUN** |
| Your order: N1, N2, then N3 to N11 | The commits, under "Evidence" | MET |
| N1: reproduce 53 of 63, then 63 of 63 with AT-08-04's limits unchanged; AT-08-03 and scene 5 checked again | Row N1; script section R; `check_spec_docs.py N1` | MET for AT-08-04. AT-08-03 and scene 5: the sliding halves pass; the resting halves have O-1 |
| N1: 9.1 and D-018 rewritten, 2x2 solve kept below the limit, warm start consistent, zero or tiny slip decided deterministically | `MATH.md` 9.1, 9.2; D-018 point 1 | MET as text |
| N1: the check script tests the clamped case; no constant "1.000" line | Script section E: the table is computed; the basis check runs with the limit on (3,000 cases, all three branches) | MET |
| N2: choose one option, say which and why; reproduce 2,896 of 4,000, then 0 | Row N2; D-019; script section F | MET. Chosen: the derived bound |
| N3 to N11: reproduce, fix, show it passing | Rows N3 to N11 | MET. For N3 to N5, N9 and N11 "before" is a model or arithmetic and a text check; for N7, N8 and N10 the finding is about what the text says, so "before" is a failing text check (N8 also has an example in arithmetic) |
| Your decisions recorded with date; everything else "not yet approved" | D-019 (2026-12-03) | MET. D-019 marks as approved only your three points, and lists what I chose inside them as not approved |
| Commit after each finding or small group; table kept as the run went | 6 commits, under "Evidence" | MET |
| Changed text marked "unreviewed (fix run 2)" | `MATH.md` 14 marks, `ACCEPTANCE.md` 23, `DECISIONS.md` 13 (counted by grep) | MET for every block I changed, by my reading. No script checks that none was missed |
| No lock, report, unlock, G2.7 run; no edit of a locked file, BRIEF.md or README.md | `git diff --quiet b0e220a -- <locked files>`: exit 0; README.md: exit 0 (under "Evidence") | MET |
| No tolerance widened without a derivation; KT-2 and KT-3 not tuned | "Deviations" 4 and 5; `check_spec_docs.py N10`: "KT-2 and KT-3 are byte for byte what review 2 read, but for the one added paragraph on stiffness" | MET. One bound was widened, AT-13-07's upper one, with its derivation (N2) |
| Nothing claimed to have run in Rust | This file | MET |
| E1 Outside gate report has no RED | You run the report | NOT RUN (yours). My `check`: under "Evidence" |
| E3 Each criterion maps to a document section | This table | MET |
| E8 Known limits written down; README matches what exists | "Known limits" below. README.md is unchanged and lists no capability | MET |
| E11 I approve: tag and lock | Yours | NOT RUN |

E2, E4 to E7, E9 and E10 do not apply to a documents phase.

## Review findings handled (fix runs only)

Every model is plain Python in double precision (`docs/spec/check_spec_math.py`, sections
by letter). "Before" is a check that shows the fault on the text as the review read it
(commit fe78bcd), run before the fix.

| Finding | What I did | Evidence |
|---|---|---|
| N1 (blocker) | **Fixed as you decided (D-019): at the limit a sliding point's friction impulse is against its slip.** `MATH.md` 9.1 rewritten: the 2x2 solve is kept inside the limit; over it, a sliding point gets `mu j_n` against the slip; a point that is not sliding gets the limit along the solved vector, which is also the rule for a zero or tiny slip. "Slides" means sorted kinetic by 9.3 and slipping faster than `STATIC_FRICTION_SPEED`. 9.2 has the warm-start rule; 9.3 and 8.7 have a note. D-018 rewritten, not approved. AT-08-04's limits are unchanged; it and AT-08-10 got a negative check for the old rule. The script's fixed "1.000 / 1.000 / 1.000" line is now computed, and the basis check now runs with the limit on. **Three things you should know:** (1) a rule that opposes any slip, however small, lost static friction in the model, so the third branch is needed; (2) the review's option (b) was modelled too and does at least as well (question 2); (3) re-checking AT-08-03 found O-1 and O-2 below, which are open. | Before: the review's `friction_at0804.py`, unchanged: "9.1: 63 runs: fail AT-08-04 in 53". My own model, old rule: 54 of 63, error up to 16.58 times the tolerance. After, `python -I docs/spec/check_spec_math.py r`: "ok the rule of MATH 9.1 passes all 63 with AT-08-04's limits unchanged, under either reading of h: 63 of 63; largest error / tolerance 0.44". AT-08-03: 27 of 37 slide cases outside 2% before, 0 after; 0 of 43 stay cases move. Scene 5: sliding half 11 of 27 outside before, 0 after; resting half 1 of 23 outside before and after (O-1). `check_spec_docs.py N1`: 33 checks pass. Commit "P01 fix: N1". |
| N2 (major) | **Chosen: the wider bound, derived. Your preferred option was not taken; why is in D-019 and in question 3.** AT-13-07's approach speed must now lie between `v - 1.5 g h_tick` and `v + (1 - 1/(2 n_sub)) g h_tick` (0.875 `g h_tick` with 4 substeps). Derivation (`MATH.md` 9.6): a tick that is swept starts with the gap above `SPECULATIVE_MARGIN`, so below `v - g h / 2`; the swept ball keeps its end-of-tick velocity, `g h_tick` more. Written from the step scheme, not fitted: the model reaches 0.785 of the 0.875. AT-13-07 also got an equality (the reported speed is the ball's speed at the start of the landing tick, within `1e-5 v`) and one more negative check, so the wider bound cannot hide a wrong report. `MATH.md` 9.6, 10.4, 10.5 and 13.2 now say that the kept velocity is the end-of-tick one and what follows; 9.6's sentence "the impulse is within `2 m g h_tick`" is withdrawn (2.65 with the sweep; AT-13-07's own tolerance holds). Script F now models the margin and the sweep. D-017 has a note, no rule of it changed. **Why not the redefinition:** a speed read inside the landing tick is worse (3,880 of 4,000 above `v`); the speed at the true moment of the hit does keep the old bound in the model, and needs per-substep velocity records, a value carried to the next tick (new state in snapshot and hash) and a rule for spin and kinematic shapes. That is a change to D-017 and D-013, so it is yours first. | Before, script F with the review's seed: "60 Hz: swept before landing in 3551; approach speed minus sqrt(2 g H): from -0.961 to +0.787 g h_tick; above sqrt(2 g H) in 2896 of 4000" (120 Hz: 2318; 240 Hz: 1301: the review's three counts). After: "ok AT-13-07, new upper bound v + (1 - 1/(2 n_sub)) g h_tick: 0 drops above it, for 1, 2, 4 and 8 substeps: 0 of 12000 (the old bound `v`: 5330)"; "lower bound ... lowest -1.483 g h_tick"; impulse "largest 0.718" of its tolerance; AT-08-06 energy "at most 0.969". Option (ii): "0 of 4000 above; lowest -0.299 g h_tick". `check_spec_docs.py N2`: 23 checks pass. Commit "P01 fix: N2". |
| N3 (minor) | **Fixed: the copy rule of `MATH.md` 12 has the joint condition of 5.3.** A manifold that is not in the pair list is carried over only if no joint between the two bodies disables their collision. Stated with it, from rules that were already there: the manifold is dropped in the first tick after the joint exists, with an end event; that is "a contact removed", so stage 4 wakes both islands. Stated and not changed: making a joint is not by itself a wake reason. AT-09-03 got the case both ways (collision off and on) and a mutation. `ARCHITECTURE.md` stage 2 points to `MATH.md` 12 for the rule and was not edited. | Before, `python -I docs/spec/check_spec_math.py s`: "copy rule as review 2 read it: a manifold that is not allowed stays in the buffer in 300 of 300 worlds, for 15.0 ticks on average"; "ok N3 reproduced: without the joint condition a jointed sleeping pair's manifold is carried on for ever". After: "copy rule with the joint condition: in 0 worlds; the manifold is dropped once, with an end event, in 300 of 300". `check_spec_docs.py N3`: 5 checks pass, the first on the text of fe78bcd. |
| N4 (minor) | **Fixed: `MATH.md` 10.3 writes the loop out.** The test "`step >= bound (T - t)`: no hit in this tick" comes before the division, so `bound = 0` ends there with no special case and no division, and the end of the tick is a stated outcome. Nothing else in 10.3 changed. The script's `advance()` is now this loop (it had a guard for `bound <= 0` that the document did not have). | Before: "ok N4 reproduced: the loop as MATH 10.3 was written divides by zero for a sliding body (in f32: an infinite t, then NaN)". After: "ok N4: the loop as it is written now reports 'no hit' for 2,000 sliding bodies, with no division"; "for every other case the rewritten loop gives what the loop before gave (3,000 spinning boxes): same outcome and step count in 3000 of 3000; largest difference in t 0.0e+00 s". Section J's saved output is line for line what it was. `check_spec_docs.py N4`: 8 checks pass. |
| N5 (minor) | **Fixed: AT-10-09's rolling cases stay inside the spin envelope.** Rolling speed 3 to 25 m/s and a radius of at least `v / (50 rad/s)`; the sizes are said to be full extents. The sliding cases, Expected and Tolerance are unchanged. `MATH.md` 10.2 now says that `angle(q0, q1)` is at most pi (188 rad/s at 60 Hz), which is outside the envelope of 10.4 (INFERENCE). The rolling range got narrower (30 to 25 m/s): the largest ball allowed, radius 0.5 m, cannot roll faster inside 50 rad/s. That removes cases where nothing is promised; it is not a looser tolerance. | Before: "AT-10-09 as review 2 read it: up to 30 m/s with bodies from 0.05 m: 600 rad/s if 0.05 m is the radius, 1200 rad/s if it is the diameter"; "ok N5 reproduced: the rolling cases of AT-10-09 were up to 24 times outside the envelope's spin". After: "largest spin 50.0 rad/s; smallest radius 0.071 m" in 2,000 draws; every case still moves more than the sweep threshold. `check_spec_docs.py N5`: 7 checks pass. |
| N6 (minor) | **Fixed: AT-08-06 says "mean absolute error", the mean of the size of `E - e^2 g H`, in J/kg.** The ratio 0.35 to 0.65 is unchanged. The test now names the two other readings and says that both fail a correct ball. The second (each error divided by `e^2 g H` first) I found while fixing: it is what script F's older, sweepless check computes, and with the sweep it fails too, so the unit had to be stated as well. | Before, script F: "mean SIGNED error: 0.233, -0.438"; "ok N6 reproduced: read as a signed mean, AT-08-06's ratio rule (0.35 to 0.65) fails for a correct ball". After: "ok N6: read as the mean ABSOLUTE error, the ratio is inside 0.35 to 0.65 with the sweep: 0.424 to 0.557"; ten other sets of 500 heights: "0.409 to 0.550", 0 of 20 ratios outside (the relative form: 6 of 20 outside, 0.464 and 0.709 on the first set). `check_spec_docs.py N6`: 6 checks pass. Commit "P01 fix: N3 to N6". |
| N7 (minor) | **Fixed: AT-13-09's scene is written out.** Gravity off and no ground (as KT-3 part D); the wall's box and place; the body at rest, not rotated, its place given by the gap; the grab on position only, anchored at the centre of mass; the target on the wall's normal through the centre, set before the first tick; what the sizes are, the mass range, where D is measured from, 1,000 cases per tick rate. The force range, Tolerance and Negative check are unchanged. **The test now says what it does not cover:** an off-centre anchor, a turned body, a target off the normal, an angular grab, gravity. For the first two the script shows that the corner of the range leaves the envelope's 50 rad/s (150 and 67 rad/s; the second is a one-impulse estimate, INFERENCE). If you want any of them in, that is a new test and needs a model first (question 4). | Before, `check_spec_docs.py N7` on the text of fe78bcd: the setup had none of: gravity, centre of mass, rotated, normal, half extents. After: 12 checks pass. Script S: "ok N7: with the target 0.5 m or more away the first substep already asks for more than 300 N per kg ...: at least 386 N per kg asked for"; "52.1 mm and 13.0 mm" (the 52 mm of section J holds for the scene as written); "ok N7: both cases left out of AT-13-09 are outside the envelope's 50 rad/s at the corner of the range". |
| N8 (minor) | **Fixed: AT-10-08 gives the plate a size and the second body a place.** The plate's face is a 6 m square moving along its normal; the pushed body starts on the plate's axis; the second body is a 0.1 m sphere beside the column the face sweeps, level with a point the plate passes in the first two ticks; friction 0.5. The test now derives why the pushed body cannot reach the sphere (every push is along the normal and friction is at most half of it, so the centre stays in a cone; 0.94 m or more stay between the two) and checks that assumption itself: the measured distance must stay at least 2.67 m. Tolerance unchanged; Expected and Ranges only gained text. **Found on the way, not fixed: O-3 below.** | Before: the setup at fe78bcd names no size and no axis; script S: "a plate 0.2 m wide and a centred 1 m body: the body reaches 0.4 m past the plate's edge, so 80% of the clearances from 'the path' (1 mm to 0.5 m) are inside the body's own path". After: "scan 2.6736 m, formula 2.6736 m"; "2.67 m - 1.73 m = 0.94 m; the contact margin is 0.02 m". `check_spec_docs.py N8`: 11 checks pass. The cone argument is INFERENCE: no engine, and no model of a tumbling body. |
| N9 (minor) | **Fixed, both halves.** (1) The point sets of AT-07-05 are points on a 0.5 m sphere kept at least 0.15 rad apart, so each is at least 5.6 mm outside the hull of the others (derived from the cap around it). The test says it needs the hull builder's tolerance below that, and that no document fixes the tolerance yet. (2) The 2^24 + 1 triangle mesh is built on all four platforms. The size was no platform reason; I had none. If a host refuses the 201 MB, the case prints NOT RUN, is counted as not run, and is not a pass. Whether the CI's wasm host grants it is UNVERIFIED. Expected, Tolerance and Negative check are unchanged. | Before, script S: "no spacing rule, 256 points, 3 seeds: one point is at most 0.278 mm outside the hull of the others (an upper bound)"; "ok N9 reproduced". After: "drawn again when nearer than 0.15 rad: every point is at least 5.62 mm outside (the cap bound R (1 - cos 0.15) = 5.61 mm); at most 1055 draws for a set". `check_spec_docs.py N9`: 8 checks pass. Commit "P01 fix: N7 to N9". |
| N10 (minor) | **Fixed: the list of differences from D-002 is completed, in `ACCEPTANCE.md` section 2 and in D-015: nineteen items, twelve before.** The review named two gaps (KT-2's ground, friction and density; part A judged on the cube's state where D-002 says state hash). I then read section 2 against D-002's tests 2 and 3 line by line and listed four more: KT-2's procedure details (rounding function, quaternion sign, do-not-wake, the NaN rule, when the speed is read, the stable-stacking option); KT-3's scene values; part D's second pass rule (the centre never crosses the wall's face); the outcome "could not be built". AT-13-01 now also asks this engine for the same state hash across the five host loops, which is D-002's own wording. **No scene, number or pass rule of KT-2 or KT-3 was changed**; a check compares the two texts. The list may still have a gap; it says so. | Before, `check_spec_docs.py N10` on fe78bcd: 12 items; "density", "0.6" and "state hash" are not in the list. After: "ACCEPTANCE section 2 lists Diff-1 to Diff-19, in order"; "D-015 lists the same 19 differences"; "KT-2 and KT-3 are byte for byte what review 2 read, but for the one added paragraph on stiffness". 11 checks pass. |
| N11 (minor) | **Fixed: KT-3 has the spring as a stiffness.** For an engine whose constraint takes N/m and N s/m: `k = m (2 pi f)^2` = 19,739 N/m and `c = 2 z m (2 pi f)` = 1,257 N s/m for each grabber, with `m` = 20 kg, the cube's whole mass. That is the spring of this engine's grab joint (`MATH.md` 11.5) and the one the script's carry models already used, so no modelled number moves. Defaults apply only where a constraint has no spring setting of either kind; each run records the form used. Listed as Diff-19 and D-015 item 19, with the option not taken (`m / n` for each grabber). This is the only new text inside KT-3. It was written with no engine result in existence. | Before: KT-3 at fe78bcd has no "N/m" and no "stiffness". After, script S: "k = m (2 pi f)^2 = 19,739 N/m, c = 2 z m (2 pi f) = 1,257 N s/m, m = 20 kg for each grabber"; "ok N11: these are the values the carry models of sections O and P already used for each grabber". `check_spec_docs.py N11`: 5 checks pass. Commit "P01 fix: N10, N11". |

### Found in this run, not in the review, NOT fixed

| Id | What | Evidence | What could settle it (each is your decision) |
|---|---|---|---|
| O-1 | **AT-08-03's stay cases, and with them the resting half of scene 5's hurdle (`MATH.md` 8.7), fail in the model near the edge of the stay range.** (a) The test does not say how deep the box starts. Placed touching, it falls 2 mm through the slop with no friction, lands slipping, and `MATH.md` 9.3 sorts it as kinetic for good. (b) Started `LINEAR_SLOP` deep it stays in every random case I drew but one, and at the corner of the range (`tan = 0.9 mu_s`, `mu_k = 0.5 mu_s`) 16 of 60 slide away: the first tick has no stored impulse, a corner ends it slipping faster than `STATIC_FRICTION_SPEED`, and `mu_k` cannot stop the box. The old friction rule gives the same 16. | Script R: "28 of 43 move 1 mm or more, among them 11 of the 11 that have mu_k < tan(theta)" (touching); "16 of 60 slide away with MATH 9.1 now, 16 of 60 with the first rule (the same boxes)"; "after the FIRST tick, with nothing stored yet, a corner slips at up to 17.3 mm/s"; scene 5: "1 of 23 stay cases". | (1) Say in AT-08-03 that the box starts `LINEAR_SLOP` deep and gets a settling time before the 5 s. (2) Change 9.3 so that one tick above the speed does not make a point kinetic. (3) The review's option (b) for the limit: 5 of 60 instead of 16, and the scene 5 case holds. (4) Narrow the stay range. I recommend (1) with (2), after a model of (2). None is done. |
| O-2 | **AT-08-01 asks for the rolling distance within 2% with no term for the tick.** The slip ends at a tick boundary, up to one tick late, and the sphere rolls on meanwhile. | Script R: "here d is off by up to 11.0% (v0 2.85, mu 0.71). One tick of rolling is 43% of d at v0 1, mu 0.9, and 0.48% at v0 10, mu 0.1; it is under 2% only where mu / v0 is under 0.042 s/m". | Add one tick of rolling, `5 v0 h_tick / 7`, to the distance tolerance (it is derived, as the speed and time terms are), or measure `d` at the analytic time. Not done: no review named it, and a tolerance change needs your yes. |

| O-3 | **AT-10-08 does not say how the pushed body is turned, and its speed rule (0.98 of the plate's speed to the plate's plus 0.1 m/s, 30 ticks after first contact) comes from a one-dimensional model.** A body hit off its centre of mass turns. | Script S, a hand calculation: "A thin rod hit by the plate at one end, then at the other, and so on (each hit inelastic): its centre has 0.250, 0.625, 0.812, 0.906 of the plate's speed after hits 1 to 4". How many ticks the hits take, and what other shapes do, was not modelled. INFERENCE. | (1) Say that the body is not rotated and is hit centrally. (2) Judge the speed only when the body's spin is under a stated limit. (3) Model it and keep the rule. None is done. |

## Deviations from the spec or plan
1. **N2: your preferred option was not taken.** You allowed either. The redefinition
   needs new simulation state (one carried value per swept body, in the snapshot and the
   hash) and a rule for spin and kinematic shapes. That changes D-017 and D-013, and rule
   13 says such a change is asked first. The derived bound needs none of it.
2. **N1: the rule has three branches, one more than your sentence.** "Against the slip"
   for every point over the limit lost static friction in the model (19 of 43 resting
   boxes slid). So a point that is not sliding keeps the limit along the solved vector.
   "Sliding" uses `MATH.md` 9.3's sorting and `STATIC_FRICTION_SPEED`: no new constant,
   no new state. D-018 point 1 says this and is not approved.
3. **Requirements added beyond the findings** (none loosens anything): AT-13-07 also
   checks the reported speed against the ball's own velocity; AT-10-08 checks the
   distance between its two bodies; AT-13-01 asks this engine for the same state hash;
   AT-09-03 has the joint case both ways.
4. **The one bound that got wider:** AT-13-07's upper bound, from `v` to
   `v + (1 - 1/(2 n_sub)) g h_tick`, derived in `MATH.md` 9.6. Its lower bound and its
   impulse tolerance are unchanged. Two model numbers quoted in its reason (1.498, 1.94)
   were replaced by the sweep model's (1.483, 2.65); they are evidence, not limits
   (`check_spec_docs.numbers2.txt`).
5. **A range that got narrower:** AT-10-09's rolling cases, 30 to 25 m/s (N5). The cases
   removed are outside the envelope, where nothing is promised.
6. **KT-2 and KT-3:** one paragraph was added to KT-3 (the spring as a stiffness, N11).
   No scene, number or pass rule changed. No engine result exists.
7. **My own model gives 54 of 63 for N1's "before", the review's script 53.** The
   differing run is the cube at 1 m/s, mu 0.9, 90 degrees. I ran the review's script
   unchanged first and got its 53.
8. **The script's advancement loop changed** (N4), so every section that uses it was run
   again. Section J's saved output is line for line what it was.
9. `check_spec_docs.py R22` reads the first fix run's NOTES from git (fe78bcd), because
   this file was rewritten. The checks themselves are unchanged.
10. **A fault of mine in a check, found and corrected:** in commit fc5048c the "before"
    check of N8 held a stray control character in its pattern, so it could not fail. It
    is corrected in b1257c8 and passes for the right reason.
11. `ARCHITECTURE.md`, `NETCODE.md`, `DETERMINISM.md`, `FFI.md` and `BENCHMARKS.md` were
    not edited. For N3, `ARCHITECTURE.md`'s stage 2 row points to `MATH.md` 12 for the
    rule.

## BLOCKED
None. `gate.py check` was run alone in its command each time.

## Known limits
- **Everything is a model.** One box on four corner points, one sphere, one ball in one
  dimension, in Python doubles. No stack, no pile and no joint was modelled with the new
  friction rule.
- **Branch 2 of the friction rule** (`MATH.md` 9.1, "known limit"): for a point far over
  the limit on a very uneven `K_t` it does not land on the exact direction of the
  one-point law. The review's option (b) does.
- **AT-08-06's ratio rule holds at the default 4 substeps and not at 1** in the model
  (script F: 0.589 and 0.783 at 1 substep; 0.434 and 0.533 at 4). The test runs at the
  default substeps. A changed default would need the rule checked again.
- **AT-13-09** covers a centred, straight pull on a body that is not rotated. It says so.
- **AT-07-05's largest mesh** may be NOT RUN on a host that refuses 201 MB.
- **The list of differences from D-002** (nineteen) was made by reading; it can have a
  gap.
- O-1, O-2 and O-3 above.
- Nothing is stubbed: there is no engine code.

## Benchmarks
NOT RUN. No engine exists.

## Scenes to open
None. Phase 1 is documents only.

## What I am least sure about
1. **Whether the friction rule you chose is the right one to keep.** It passes every
   model I ran. So does option (b), with less sideways drift (0.10 against 0.29 of the
   limit) and fewer lost boxes in O-1 (5 of 60 against 16). I did not model stacks.
2. **O-1.** I do not know whether a real engine shows it: it depends on the first tick
   of a box that is placed, which the test does not define.
3. **N8's argument** that the pushed body stays in a cone. It assumes every contact
   normal on the plate's face is exactly the face's normal. The new distance check in
   the test would show if that is wrong.
4. **N3's consequence.** I wrote that the dropped manifold wakes both islands, from the
   existing rule "a contact removed". You may want a joint's creation to wake them
   outright instead.
5. **N7's two exclusions.** The 67 rad/s is a one-impulse estimate.
6. **N2's derivation** is one-dimensional and needs `SPECULATIVE_MARGIN >= g h^2 / 8`
   (true at 60 Hz and above with the defaults; the script checks it).

## Questions for the user
1. **O-1:** which way do you want it settled (table above)? I recommend saying in
   AT-08-03 that the box starts `LINEAR_SLOP` deep and settles first, and modelling a
   change to 9.3 so that one tick above the speed does not make a point kinetic.
2. **N1:** keep rule (a) as written, or see the review's option (b), the exact one-point
   law, written out as a proposal? It costs a root search per sliding point and pass.
3. **N2:** do you want the redefinition built into the specs as a proposal (per-substep
   velocity records, one carried value per swept body in the snapshot and hash)? In the
   one-dimensional model it keeps AT-13-07's old bound: 0 of 4,000 above `v`.
4. **N7:** should a second test yank a body by an off-centre grab, or a turned body,
   next to a wall? Both leave the envelope at the corner of AT-13-09's range, so the
   test would need its own, smaller range and a model first.
5. **O-2:** may AT-08-01's distance tolerance get one tick of rolling,
   `5 v0 h_tick / 7`? It is derived the way the speed and time terms are.
6. **O-3:** which way for AT-10-08 (table above)?
7. **N3:** is "the dropped manifold wakes both islands" what you want, or should making
   a joint wake its bodies?
8. **N9:** is "NOT RUN, reported" acceptable for the largest mesh on a host without the
   memory, or must the gate refuse such a run?
9. Do you want a fresh-context review of fix run 2 before you lock `ACCEPTANCE.md`? I
   recommend it.

## Plain-language explanation
A contact can only push back with friction up to a limit: the friction coefficient times
how hard the surfaces are pressed together. Inside the limit the solver gives the exact
impulse that stops the slip. The first fix run then handled "over the limit" by
shrinking that exact impulse to the limit. That keeps a direction which belongs to a
point that stops, and a sliding box drifted sideways and stopped late. Now a point that
is sliding gets the limit straight against the way it slides, which is what sliding
friction does. A point that is at rest and only a little over the limit keeps the old
direction, because "against the slip" of a point that barely moves is noise, and resting
boxes started to creep.

The second large finding: a fast ball is stopped just above the ground by the sweep and
keeps the velocity it had at the end of that tick, which includes gravity it has not yet
"fallen through". So the engine's ball lands a little faster than an ideal ball. The
test now allows exactly that much, by a formula, and also checks that the reported speed
is the ball's real speed.

Three questions to check the picture:
1. Why does a box at rest on a slope need a different rule at the friction limit than a
   box that slides?
2. A ball dropped from 2 m is swept in its landing tick. Why can its reported impact
   speed be above `sqrt(2 g H)`, and by how much at most with 4 substeps?
3. Two sleeping boxes touch, and a joint with collision off is made between them. What
   happens to their stored contact in the next tick, and why must both wake?

## Evidence

Commits of this run (`git log --oneline fe78bcd..HEAD`, before the last commit):

    b1257c8 P01 fix: N10, N11: the list of differences from D-002 completed (19); KT-3's spring as a stiffness
    fc5048c P01 fix: N7 to N9: the scenes of AT-13-09, AT-10-08 and AT-07-05 written out
    997eaad P01 fix: N3 to N6: joint condition in the copy rule, the advancement loop written out, rolling spin, mean absolute error
    33c1da5 P01 fix: N2: AT-13-07 upper bound derived from the step scheme; the drop model has the sweep
    b47a258 P01 fix: N1: friction at the limit opposes the slip (D-019); checks run with the limit on

The last commit holds this file, STATUS.md and the saved outputs.

The model script (about 3 minutes):

    > python -I docs/spec/check_spec_math.py > docs/phases/phase-01/check_spec_math.out.txt
    exit 0; last line "ALL CHECKS PASSED"; 171 lines "ok", 0 lines "FAIL"

The text checks (R1 to R22: 149 checks; N1 to N11: 129; NOTES: 17; 295 in all):

    > python -I docs/phases/phase-01/check_spec_docs.py > docs/phases/phase-01/check_spec_docs.out.txt
    exit 0; last line "ALL TEXT CHECKS PASSED"; 295 lines "ok", 0 lines "FAIL"

Locked files, BRIEF.md and README.md:

    > git diff --quiet b0e220a -- docs/BRIEF.md docs/ROADMAP.md tools/gate tools/guard .claude CLAUDE.md .gitattributes acceptance; echo "exit $?"
    exit 0
    > git diff --quiet b0e220a -- README.md; echo "exit $?"
    exit 0

FINAL GATE CHECK OF FIX RUN 2. Run alone, before this file's last edit and again after
it, with the same output both times:

    > python tools/gate/gate.py check --phase 1 --type fix
    VERDICT: NEEDS YOUR APPROVAL
      [approval] New protected files need your review: docs/spec/ACCEPTANCE.md
    Lock code: 31e24c88135d

No RED. The approval line is expected: `ACCEPTANCE.md` is protected and you have not
locked it. I did not run `lock`, `unlock` or `report`.

NOT RUN: anything in Rust (not installed); Clippy; G2.7; the outside gate report; a
fresh-context review of this run.

## Files changed in fix run 2
`git diff --stat fe78bcd` lists them:

- `docs/spec/MATH.md`: 8.7, 9.1, 9.2, 9.3, 9.6, 10.2, 10.3, 10.4, 10.5, 12, 13.2
- `docs/spec/ACCEPTANCE.md`: the head; section 2 (the statement, Diff-13 to Diff-19, one
  paragraph in KT-3); AT-07-05, AT-08-01, AT-08-03, AT-08-04, AT-08-06, AT-08-10,
  AT-09-03, AT-10-08, AT-10-09, AT-13-01, AT-13-07, AT-13-09; section 10 items 13 to 19
- `docs/spec/check_spec_math.py`: sections E, F and J changed; sections R and S new
- `docs/DECISIONS.md`: D-015 (items 13 to 19), D-017 (a note), D-018 (point 1), D-019 (new)
- `docs/STATUS.md`
- `docs/phases/phase-01/NOTES.md` (this file)
- `docs/phases/phase-01/check_spec_docs.py`: groups N1 to N11 and NOTES; NUMBERS2
- `docs/phases/phase-01/check_spec_math.out.txt`, `check_spec_docs.out.txt`,
  `check_spec_docs.numbers.txt`: saved outputs, written again
- `docs/phases/phase-01/check_spec_docs.numbers2.txt`: new; numbers each test lost or
  gained since fe78bcd

## Still unfixed
- **O-1:** AT-08-03's stay cases, and the resting half of scene 5's hurdle.
- **O-2:** AT-08-01's 2% on the rolling distance.
- **O-3:** AT-10-08's pushed body: orientation not stated, speed rule not modelled for a
  body that turns.
- **The known limit of branch 2** of the friction rule (`MATH.md` 9.1).
- **N2's redefinition** (your preferred option): not built; question 3.
- From before this run, unchanged: the locked-file changes that wait for you
  (`P01-brief.patch`, CLAUDE.md line 4), D-009 to D-018 not approved, `ACCEPTANCE.md`
  not locked, Rust not installed.
