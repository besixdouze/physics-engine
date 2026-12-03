# P01 fresh-context review 2: the fix run (commits 2ebaf62 to 8b6557d)

- Run type: review of documents, fresh context. I did not write the fix run. I edited no
  file except this one. Date: 2026-12-03. The text reviewed is HEAD = 8b6557d.
- Session note: the PC crashed during this review. Afterwards `git status` was clean at
  8b6557d, and both project scripts gave output identical to their saved copies (below).
  Nothing was damaged.
- My own scripts are in the appendix. They ran in a scratch folder outside the project.
  They are Python models of the specs, not an engine. No Rust is installed, and no engine
  exists.

**Result: FAIL.** One blocker (N1) and one major finding (N2), both in text the fix run
added. 21 of the 22 first-review findings are fixed; R6 is partly fixed. R19 is fixed as
stated, but its fix brings in N1.

## 1. Gate check (step 1)

```
$ python tools/gate/gate.py check --phase 1 --type fix
VERDICT: NEEDS YOUR APPROVAL
  [approval] New protected files need your review: docs/spec/ACCEPTANCE.md
Lock code: 31e24c88135d
gate exit=0
```
I ran it three times in this review (before and after the crash, and before writing this
file). The result was the same each time. I did not run `report`, `lock` or `unlock`.

## 2. Scripts re-run (step 2)

| Command | Where | Result |
|---|---|---|
| `python -I docs/spec/check_spec_math.py` | throwaway copy (`git archive` of 8b6557d) outside the project | exit 0, `ALL CHECKS PASSED`, 112 `ok` lines, 0 FAIL. Identical to `docs/phases/phase-01/check_spec_math.out.txt` once CR line ends are removed (Windows stdout) |
| `python -I docs/phases/phase-01/check_spec_docs.py` | same copy | exit 0, `ALL TEXT CHECKS PASSED`, 149 `ok` lines. Identical to `check_spec_docs.out.txt` (CR removed) |
| `python -I docs/phases/phase-01/check_spec_docs.py NUMBERS` | a `git clone` of the repo in the scratch folder (it needs `git show 2ebaf62`) | exit 0. 72 lines, identical to `check_spec_docs.numbers.txt` |
| the first review's six scripts in `docs/phases/phase-01/logs/review-scripts/` | throwaway copy | All six ran. They model the first text, and their numbers match the first review's quotes: `kt3c_opp2` 42.9440 J (n=1, top corners); `rot_check` 1.985e+00 as written and 1.272e-14 with the q_p conjugation; `misc_check` "a ball that does not bounce at all passes: True" (first text). `coverage_check` on the fixed text: 0 of 93 tests without a negative check, without "Catches", without "Tolerance", without "ranges" |

These show that the scripts run and that their saved outputs are honest. They do not show
that the models are the engine the specs describe (see N1 and N2).

## 3. New findings, ranked

### N1. BLOCKER. MATH 9.1 (D-018): at the friction limit the impulse does not oppose the slip, so a box slides too far and sideways

**Where:** `docs/spec/MATH.md:609-610` (the rule), `:641-643` (the claim), D-018
(`docs/DECISIONS.md:922`). Tests: `docs/spec/ACCEPTANCE.md:913-914` (AT-08-04), AT-08-03's
slide cases, MATH 8.7 scene 5's hurdle (`MATH.md:562`).

**What is wrong.** The rule solves the two tangents with `K_t` and then scales the
solved vector down to the circle: `j_t <- j_t (mu j_n / |j_t|)`. When a point slides, the
solved vector is about `-K_t^-1 v_t`. So the clamped impulse points along `-K_t^-1 v_t`,
not along `-v_t`. Coulomb friction at a sliding point acts against the slip. `K_t` is
isotropic only when `r` is parallel to `n` (a sphere). At a box corner it is not.
The rule is free of the basis, as D-018 says, and I confirm that (step 5, item 3). But
it does not give the right direction.

**Evidence.**
- Rederivation (step 5, item 3; my script `rederive.py`). For a cube corner on the
  ground, `K_t m = [[4.000, -1.500], [-1.500, 4.000]]` for any cube size. For a slip along
  +x the clamped impulse points **20.56 degrees** off -x. The two corner pairs skew by
  +20.56 and -20.56 degrees, so the four corners give `cos = 0.9363` of `mu m g`, and a
  cube that slides along a face axis stops **6.80%** beyond `v0^2 / (2 mu g)`.
- Model (my script `friction_at0804.py`). A 3D box, its four bottom corners as points,
  soft normal rows as in MATH 8.2, friction exactly as in 9.1 and 9.2, the order of 8.5,
  60 Hz with 4 substeps:
  ```
  half extents (0.25, 0.25, 0.25), 9.1    ,  0 deg: d 2.7106 m (+6.36%), sideways   +27.7 mm (1.02% of d)
  half extents (0.25, 0.25, 0.25), 9.1    , 30 deg: d 2.5648 m (+0.64%), sideways   +56.3 mm (2.20% of d)
  half extents (0.5, 0.1, 0.25), 9.1    , 30 deg: d 2.6989 m (+5.90%), sideways  +518.1 mm (19.20% of d)
  half extents (0.5, 0.1, 0.25), 9.1    , 90 deg: d 3.0997 m (+21.63%), sideways   +10.5 mm (0.34% of d)
  9.1    : 63 runs (...): fail AT-08-04 in 53; largest distance error / tolerance 16.58; largest drift / 0.5% of d 59.41
  control: 63 runs (...): fail AT-08-04 in 0; largest distance error / tolerance 0.12; largest drift / 0.5% of d 0.55
  ```
  AT-08-04 allows the distance within 1% + `v0 h` and a drift under 0.5% of d. The cube at
  0 degrees (+6.36%) matches the rederived +6.80% after the stop-detection offset that every
  run shows (-0.40%). The "control" is the same model, with the same 2x2 solve, except that
  an impulse over the limit is set to `mu j_n` against the current slip. It passes all 63
  runs. So the scene model can pass the test, and the failure comes from the clamp rule.
  The control is a check, not a proposal.
- The first text (two rows, one after the other) fails AT-08-04 too, and worse. In an
  earlier version of the same model it went 19% too far at 30 degrees with a 48% drift. So
  the first review missed this as well. The fix run's evidence could not see it: check
  script E's basis test runs "no clamp" (`check_spec_math.py:826`), and line 905 prints
  `cone clamp (specified): 1.000 / 1.000 / 1.000` as a constant string. That line computes
  nothing. Under D-018 the value is 0.936 along a face axis for a cube.
- Effect on G1.2 (INFERENCE, arithmetic only, not modelled on an incline). MATH 8.7 gives
  all three candidates the same friction ("two-tangent friction with the cone clamp"). Scene
  5's hurdle is "acceleration error under 2%". With friction at 0.936 of `mu_k`, a cube
  sliding down a 40 degree incline along a face axis with `mu_k` 0.5 accelerates 9.4% too
  fast. So every value of every candidate could fail that hurdle, and the comparison would
  have no winner.

**Why a blocker.** It is the friction law of the spec, in a decision that waits for your
approval. Built as written, the engine fails its own AT-08-04 and AT-08-03, and G1.2's
comparison can have no candidate left. It is the same kind of fault the fix run itself
found in the grab joint and fixed in MATH 11.5: a limited force that does not point
where the physics says.

**Options (yours to choose; D-018 needs a change either way):**
(a) when `|j_t| > mu j_n`, put the impulse against the current slip, `-mu j_n v_t / |v_t|`.
This is the grab rule's idea, and the control above passes. (b) Project onto the disc in
the `K_t` metric (maximum dissipation). DERIVED in one line, not modelled: minimising
`(j - j*)^T K_t (j - j*)` over `|j| <= mu j_n` gives `K_t (j - j*) = -lambda j`, and
`K_t (j - j*)` is the slip after the update, so the impulse opposes that slip. (c) Keep 9.1
and widen AT-08-04. That would accept a box that drifts 19% of its path sideways. Static
friction (the impulse inside the circle) is not affected by any of this.

### N2. MAJOR. AT-13-07's approach-speed bound fails for an engine built to MATH 10 (D-017)

**Where:** `docs/spec/ACCEPTANCE.md:1586` ("approach speed between `v - 1.5 g h_tick` and
`v`"); `docs/spec/MATH.md:799` (10.4: the swept body "keeps its velocity"); `:973-975`
(13.2: the event reports the approach speed at the start of the tick); `:674` (9.6: "an
impact event's approach speed is up to `1.5 g h_tick` below `sqrt(2 g H)`"); check script
`check_spec_math.py:1057` (`bounce_ticks`) and `:1159` (the check).

**What is wrong.** A falling ball that starts its landing tick more than 20 mm above the
ground has no contact row, so D-017's sweep stops it about 2.5 mm short. It keeps its
end-of-tick velocity. The next tick, the row reads that velocity as the approach speed. It
was gained over a full tick of fall, of which the sweep then dropped part, so it can be
above `sqrt(2 g H)`. INFERENCE from the scheme: by up to `(1 - 1/(2 n_sub)) g h_tick`, which
is 0.875 `g h_tick` with 4 substeps.

**Evidence** (my script `drop_sweep.py`: 1D ball; row only when the gap at the tick start is
within 20 mm; 9.6 and 13.2 as written; the sweep of 10.2 to 10.4; 4 substeps; 4,000
random drops of 0.1 to 10 m per rate):
```
 60 Hz: swept before landing in 3551; approach speed minus sqrt(2gH): from -0.961 to +0.787 g h_tick; above sqrt(2gH) in 2896
120 Hz: swept before landing in 3056; ... from -1.111 to +0.703 g h_tick; above sqrt(2gH) in 2318
240 Hz: swept before landing in 2197; ... from -1.125 to +0.515 g h_tick; above sqrt(2gH) in 1301
worked case 60 Hz, H=10.0 m: sqrt(2gH)=14.0071 m/s, reported approach 14.0610 m/s, swept=1
```
Script F's `bounce_ticks` applies the row in **every** tick (no margin, so never a sweep).
Under that assumption my model agrees with script F (`drop_sweep2.py`: "-1.124 to -0.125
g h_tick", never above). So the check at line 1159, "never above it", passes for an engine
that is not the one MATH 10 specifies. The same model is the evidence for "largest ratio
0.989" in AT-08-06 and MATH 9.6.

**What still holds in my model, with the sweep:** AT-13-07's impulse is inside its
tolerance (largest 0.706 of it). AT-08-06's energy is inside its tolerance (largest 0.689
of it, H from 0.5 m). AT-08-06's convergence ratios on the mean absolute error are 0.424
and 0.557, inside 0.35 to 0.65 (see N6).

**Options:** an upper bound derived from the scheme, `v + (1 - 1/(2 n_sub)) g h_tick` or
`v + g h_tick`, written before any engine result. Or define the event's approach speed so
that it accounts for the swept body's time loss. Either way, the text of MATH 9.6 and the
check at line 1159 must model the sweep.

### N3. MINOR. MATH 12's carry-over rule contradicts 5.3 on jointed bodies

`MATH.md:284` (5.3): a pair is in the set only if "no joint between the bodies disables
collision". `MATH.md:933-937` (12): a manifold not in the pair list is copied if both shapes
exist, the filter allows it, and neither body is awake or moving. The joint condition is
missing. Joint creation is not a wake trigger (`MATH.md:955-958`). Example: a joint with
collision off (the default, `MATH.md:860`) is created between two sleeping bodies that
touch. Their manifold is then carried tick after tick, `touching_pairs` lists the pair, it
is in the hash, and at the wake it is solved for one tick (`MATH.md:945-947`). Fix: add
the joint condition to the copy rule.

### N4. MINOR. MATH 10.3 has no rule for `bound = 0`, and AT-10-09 reaches it every tick

Step 1 of 10.2 advances the centre sphere "by 10.3. It has no rotation term"
(`MATH.md:759-760`), so its bound is `|v_rel . n|` (`:788`). For a body that slides
parallel to the ground (AT-10-09, `ACCEPTANCE.md:1357`), `v . n` is exactly 0, and the step
`(d - gap/2) / bound` divides by zero. Script J's `advance()` returns "free" in that case
(`check_spec_math.py:1399`). MATH does not say so, and in `f32` this gives inf or NaN. Fix:
state the case in 10.3.

### N5. MINOR. AT-10-09's rolling cases are outside the stated envelope

`ACCEPTANCE.md:1357-1362`: rolling without slipping at up to 30 m/s with bodies from 0.05 m.
That is a spin of 600 rad/s (radius 0.05 m) or 1,200 rad/s (diameter 0.05 m; the test does
not say which), and the envelope stops at 50 rad/s (`MATH.md:809`). Above `pi` per tick (188
rad/s at 60 Hz), `angle(q0, q1)` in the travel term (`MATH.md:733`) wraps (INFERENCE). For a
sphere this does not change the result, but the test claims behaviour the envelope does
not promise. Fix: cap the spin at 50 rad/s, or say the case is outside the envelope.

### N6. MINOR. AT-08-06 "mean error" does not say absolute

`ACCEPTANCE.md:938`. Script F uses the mean **absolute** relative error. In my model with
the sweep, absolute errors give ratios 0.424 and 0.557 (pass), but signed means give 0.233
and -0.438 (fail). Fix: write "mean absolute error".

### N7. MINOR. AT-13-09's scene is not fully defined

`ACCEPTANCE.md:1614-1620`. "Rests next to a thin static wall" suggests gravity and a ground,
but neither is defined. Nor is the grab's anchor on the body, the body's orientation, or
the target's direction (straight through the wall or at an angle). Two testers can build
different scenes.

### N8. MINOR. AT-10-08's second body may be touched by the pushed body

`ACCEPTANCE.md:1333`: the second body "sits beside the plate's path and is never touched".
The plate's size is not given. If the pushed body (up to 1 m) is wider than the plate, it
can pass close to or hit the second body, and then "a velocity of exactly zero" is not what
a correct engine gives (INFERENCE). Fix: define the plate as wider than the body, and the
clearance from the pushed body's path.

### N9. MINOR. AT-07-05: the 65-vertex case depends on an unstated hull tolerance; the wasm32 exclusion has no platform reason

`ACCEPTANCE.md:827`: point sets of 65 to 256 points "that are all corners of their hull
(points on a sphere)". No document fixes the hull builder's merge tolerance. With random
points on a sphere, some can lie within a millimetre-scale tolerance of their neighbours'
hull, and then a correct builder that merges them keeps fewer than 65 vertices and accepts
the set (INFERENCE). Fix: points with a stated minimum spacing, or a stated tolerance.
`ACCEPTANCE.md:825` skips the 2^24 + 1 triangle case on wasm32 because "its index list alone
is 201 MB". wasm32 can address 4 GiB (INFERENCE; whether the CI's wasm host allows 201 MB is
UNVERIFIED). If it is a CI limit, say that.

### N10. MINOR. D-015's list of differences from D-002 is not complete

D-015 (`DECISIONS.md:776-842`) says it lists where section 2 differs from D-002 "or adds to
it". Not listed: KT-2's ground box, friction 0.6 and density 1,000 kg/m^3
(`ACCEPTANCE.md:159-162`; item 3 gives values only for KT-3). Also not listed: KT-3 part A
judges the cube's state bit for bit (`ACCEPTANCE.md:277`), while D-002 test 3 says "the same
state hash" (`DECISIONS.md:315`). For outside engines the cube state is the fair measure, but
that is a difference. For this engine the state hash could be judged as well.

### N11. MINOR. KT-3's spring settings have no conversion for engines that take stiffness

`ACCEPTANCE.md:222`: "Where the engine's constraint takes spring settings, they are 5 Hz and
damping ratio 1. Otherwise its defaults are used." Engines whose joints take stiffness (N/m)
and damping (N s/m) do have spring settings, but the text gives no `k = m w^2`,
`c = 2 m z w` with a stated `m` (the cube's 20 kg, or a share per grabber). Two testers can
choose differently.

## 4. The 22 findings of the first review (step 2)

| # | Verdict | Evidence |
|---|---|---|
| R1 | FIXED | Carry anchors (`ACCEPTANCE.md` KT-3). My own model (`kt3_mine.py`, separate code: rotation matrices, general 3x3 solve, MATH 11.5 as written) passes all six part C cases; the largest window KE is 2.49e-03 J (opposing n=2, at rest from T+37); the cooperating cases settle from T+8. The first reviewer's scripts still give 42.94 J for the first text |
| R2 | FIXED | MATH 11.5 states the direction at the limit (along `rhs`). Rederivation 2: the solve is one backward-Euler step of the spring and damper, to 1.7e-11. My model: part B 0.9997 to 1.0000; opposing release 1.0000; a limit 10% too high shows 1.1000 |
| R3 | FIXED (text) | (a) the three-step backstop of 10.2; (b) stage 6 refits before the sweep; (c) `reach_K` (10.1). Script J's models reproduce (math output identical). MATH 10's table says two cases are not modelled. Side effect: N2 |
| R4 | FIXED | Threshold `min(SPECULATIVE_MARGIN, 0.5 r_min)` (`MATH.md:733`). Script J: the first text leaves 227, 102 and 27 mm; the fixed rule stops outside |
| R5 | FIXED, with a gap | Carry-over in MATH 12. Gap: N3 |
| R6 | PARTLY | AT-08-06 fixed. In my model with the sweep it stays inside its tolerance (0.689). AT-13-07's new speed bound fails under D-017: N2 |
| R7 | FIXED | `NETCODE.md:76`: the changed-body set is not state |
| R8 | FIXED | `coverage_check`: 0 of 93 without a negative check, "Catches", "Tolerance" or ranges; KT-2 and KT-3 have negative checks |
| R9 | FIXED | `MATH.md:115`: `q <- q * q_p * (t e_i, 1) * q_p^-1 / sqrt(1 + t^2)`, the first review's fix; `rot_check`: 1.272e-14 with it |
| R10 | FIXED | `MATH.md:508-575`: each candidate's settings fixed at four values, an absolute 4 ms budget, lower is better everywhere, Soft Step can fail. N1 affects scene 5 |
| R11 | FIXED | Part A by formulas, part B's opposing case, what counts as a grabber, the grid rule. Remaining gaps: N10, N11 |
| R12 | FIXED | MATH 8.3 table has joint rows. Rederivation 1: `F k / w^2` from the 8.2 formula to 5.2e-6, corner `k = 4/m`, 4.14 mm and 7.73 mm reproduced |
| R13 | FIXED (text only) | `MATH.md:475` round-shape anchors. `check_spec_docs.py R13` ok. I did not model it |
| R14 | FIXED | `MATH.md:128`: one rational turn for three equal moments. AT-03-06 no longer claims to catch a first-order update with normalisation |
| R15 | FIXED | No hard-coded `check(..., True)` (grep: none). Section G computes the corner `k` (agrees with rederivation 1). Section J starts cases in contact. I did not re-check every quoted number one by one; `check_spec_docs.py` R15 ok |
| R16 | FIXED | AT-10-06's heavy body is a bullet. AT-10-02's amount: script J residual 1e-12 or less. AT-13-09 added (N7) |
| R17 | FIXED | Distance oracle, `ACCEPTANCE.md:60` |
| R18 | FIXED | AT-03-01 "resolving" cases, at least 100 per tick rate (`ACCEPTANCE.md:376-380`) |
| R19 | FIXED as stated | Basis independence holds (rederivation 3: 2.5e-15). The rule that removes it gets the direction at the limit wrong: N1 |
| R20 | FIXED | AT-07-05, AT-12-06; `ARCHITECTURE.md:286` exact. Gaps: N9 |
| R21 | FIXED as far as checked | The manifold fields of `ARCHITECTURE.md:118` and `NETCODE.md:72` now agree. New cross-document gap: N3 |
| R22 | FIXED | `check_spec_docs.py R22` ok |

## 5. The new text (step 3)

- **D-017 (continuous collision).** The rules for a pair that starts apart, the backstop for
  a pair in contact, and `reach_K` are sound in script J's models against a plane. I re-ran
  them and the output is identical. Problems: N2 (a swept body keeps its velocity, which
  breaks AT-13-07), N4 (`bound = 0`). Two rows of MATH 10's table say "not modelled" (a fast
  body against a moving kinematic shape, a bullet against a dynamic body), which is honest.
- **D-018 (2x2 friction).** Basis independence: confirmed. The world-vector warm start: it
  agrees between ARCHITECTURE, NETCODE and MATH. Direction at the limit: wrong, N1.
- **AT-10-08:** N8. **AT-10-09:** N4, N5. **AT-13-09:** N7. Its arithmetic (52.1 mm in the
  first 60 Hz tick at 300 N/kg, and the 640 N/kg limit) I checked by hand: `10 a h^2` with
  `h = 1/240`. **AT-07-05:** N9. **AT-12-06:** no finding. NETCODE says capacities are not
  in the hash or the layout signature (`NETCODE.md:40`), so "equals a run with the larger
  capacity from the start" is testable.
- **Changed tolerances (NOTES deviation 3).**
  - AT-08-06's `1.5 g h_tick` follows from the scheme. With one substep the ball is read up
    to `(n - 1) g h` while `sqrt(2 g H)` can reach about `(n + 1/2) g h`, so it is not a
    number chosen after a result. It still holds with the sweep (N2).
  - AT-13-07's speed bound: N2.
  - AT-08-07, AT-08-03, AT-03-01, AT-06-01/05, AT-10-06: each change is tied to a stated
    reason and a script check. I found no tolerance chosen to fit a result.
  - The real problem with the tolerances is the other way round: N1 and N2 are bounds that
    a spec-correct engine fails.
- **D-015's twelve differences:** N10. **Kill-test rules (ACCEPTANCE section 2):** parts B
  and C can be passed (R1, R2 above), and the negative checks reject what they claim
  (script P; my opposing-release run shows 1.1000 for the 10% high limit). Gap: N11. One
  wording point, not a finding: "while two grabbers pull against each other their forces
  cancel". Both my model and script O show a net 322 to 325 N while both pull. The release
  design is still right, because that net force does not show each grabber's own force.
- **Checks that cannot fail, or that test the wrong thing:** `check_spec_math.py:905`
  (printed constant, N1); `:1159` (models no sweep, N2); `:1724` and `:1729` are arithmetic
  on constants, and are labelled `[arithmetic]`, which is fair. I did not audit all 110
  `check(` calls; I read sections F, J, O and P.

## 6. Gate items (step 4)

| Item | Verdict | Reason |
|---|---|---|
| G1.1 architecture and math with derivations, layout, step order, API, rejected options | NOT MET | All parts exist. The friction law of MATH 9.1 is wrong at the limit (N1); MATH 9.6's impact-speed claim is wrong under 10.4 (N2) |
| G1.2 solver comparison with criteria fixed in advance | MET (text), at risk | Criteria are fixed (R10). N1 may remove every candidate at scene 5's hurdle (INFERENCE) |
| G1.3 DETERMINISM lists every divergence source | CANNOT TELL | I read its 32 rows and found no missing source. I cannot prove a list is complete. The new state of the fix run (carried manifolds, the world tangent vector) is in the snapshot and hash rows (`NETCODE.md:72`) |
| G1.4 NETCODE snapshot contents, both models, what the engine will not do | MET | Read in full. No finding |
| G1.5 FFI rules | MET | Read in full. No finding |
| G1.6 every test in the format, with ranges and a negative check | MET (format) | `coverage_check`: 0 of 93 missing. The content findings are N1, N2, N5 to N9 |
| G1.7 every PROBLEMS.md item mapped to a feature and a test, or out of scope | CANNOT TELL | NOT RUN: I did not check the mapping against PROBLEMS.md in this review |
| G1.8 benchmark plan with no invented numbers, and a fresh-context review of all documents | NOT MET | This review is the fresh-context review of the fixed text, and it fails. I did not re-read BENCHMARKS.md (changed for R19 and R21) |
| E1 outside report with no RED | CANNOT TELL | `report` is yours to run. `check` says NEEDS YOUR APPROVAL for ACCEPTANCE.md, not RED |
| E2 earlier tests pass | N/A | No code |
| E3 each criterion mapped in NOTES | MET (mapping exists) | NOTES marks G1.1 MET, and N1 and N2 say otherwise |
| E4 to E7, E9, E10 | N/A | Later phases or code phases |
| E8 known limits written; README matches what exists | MET | README says planning, no engine; NOTES has known limits |
| E11 your approval | NOT MET | D-017 and D-018 not approved; ACCEPTANCE.md not locked |

## 7. Three formulas rederived (step 5)

My own script, `rederive.py` (appendix), run with `python -I rederive.py`:
```
(1) MATH 8.3: steady depth of a soft row = F k / w^2 (8.2 formula; 8.5 order: warm start, biased solve, move, relax)
    random f 5-60 Hz, z 0.5-10, 60-240 Hz ticks, 1-8 substeps, k 0.01-10, F 1-2000 N: largest relative error 5.2e-06
    cube corner on the ground (m = 43.12 kg, side 1.707 m): k = 1/m + |r x n|^2 / I = 4.000000000000 / m  (MATH: 4/m)
    four coupled corner rows: row sums of K times m = [4.0, 4.0, 4.0, 4.0]  (equal load N m g / 4 each -> depth N g / w^2)
    so a cube with 15 cubes' weight rests N g / w^2 = 4.14 mm deep at 30 Hz (MATH 8.3 table: 4.14 mm)
    and between two cubes k doubles: 2 N g / w^2 with N = 14 = 7.73 mm (table: 7.73 mm)
(2) MATH 11.5: (E + gamma K) j = rhs is one backward-Euler step of F = -k_s C - c_s v_a
    1000 random bodies, anchors, settings: j equals h F(C + h v_a', v_a') with v_a' = v_a + K j to 1.7e-11 (relative)
(3) MATH 9.1/9.2: the 2x2 solve with a clamp of the vector is basis-free; and where the clamped impulse points
    1000 random K_t, slips, limits, basis turned at random: same world impulse to 2.5e-15  (D-018's claim holds)
    cube corner (a, -a, a) on the ground: K_t * m = [[4.000, -1.500], [-1.500, 4.000]] (any cube size)
    slip along +x, large against the limit: clamped impulse = mu j_n * unit(-K_t^-1 v) points 20.56 deg off -x
    the two corner pairs skew by +-20.56 deg, so the four corners together give cos = 0.9363 of mu m g:
    a cube sliding along a face axis stops 6.80% beyond v0^2/(2 mu g). Coulomb: the force at a
    sliding point is opposite its slip; this rule makes it opposite K_t^-1 v_t (model friction_at0804.py: +6.36%, AT-08-04 allows 1% + v0 h)
```
Item 1's error of 5.2e-6 is the convergence left after 20 simulated seconds for the stiffest
damping, not a disagreement. My first version of item 1 had a warm-start bookkeeping
error in my own code, which gave 3.8e+04. I fixed my script, not the claim.

## 8. What I did not check

- KT-3 part D, including the off-centre grabber (the cube can turn about its contact
  corner with nothing to stop it, and gravity is off). Not modelled. It is unchanged since
  the first text. By 8.3, a single corner holding 400 N rests at most 2.25 + 2 = 4.25 mm deep
  for any orientation in which that corner is the lowest point (my arithmetic, not a model).
- The mesh-triangle rules of 10.2 (INFERENCE in MATH itself), bullets against dynamic bodies,
  and fast bodies against moving kinematic shapes (MATH 10's table says "not modelled").
- My N1 control rule and option (b) only on flat-ground sliding: not on inclines, static
  friction, rolling or stacks.
- G1.7 (PROBLEMS.md mapping), BENCHMARKS.md, and every quoted number one by one. The docs
  script checks some quotes; I did not.
- The 110 `check(` calls of check_spec_math.py beyond sections F, J, O and P.
- AT-13-09, AT-10-08 and AT-12-06 by any model.
- NOT RUN: `gate.py report`, `lock`, `unlock` (yours only). No engine code exists, so no
  test ran.

## 9. What I am least sure about

- N1's size depends on the manifold. I used four corner points with the load shared by
  symmetry, which is what face clipping gives for a box face on the ground (`MATH.md:315`). A manifold with other points
  would give other numbers. The sign of the error (not opposite to the slip) does not
  depend on that: it follows from the rule alone (rederivation 3).
- N2's model is one-dimensional and assumes the sweep stops the ball at the 10.3 target gap
  (2.5 mm after one step of the advancement). A different stop gap changes the numbers but
  not the fact that the kept velocity exceeds `sqrt(2 g H)`.

## Verdict

**FAIL.** N1 (blocker) and N2 (major) must be resolved before G1.1 and G1.8 can be met.
Both are in decisions that wait for your approval (D-018, D-017), and both have options above
for you to choose from. The minor findings N3 to N11 are small text fixes.

## Appendix: the reviewer's scripts (run outside the project, `python -I <script>`)

`drop_sweep2.py` imports `drop_sweep.py` from the same folder. `kt3_mine.py` takes about a
minute.

### drop_sweep.py

```python
"""Reviewer's own model (review 2). A ball dropped on static ground, 1D, under the rules as written:
MATH 8.4/8.5 speculative row (only when the gap at the tick start is within SPECULATIVE_MARGIN),
MATH 9.6 restitution from the start-of-tick approach speed, MATH 13.2 event speed = that same speed,
MATH 10.2-10.4 sweep: a body that starts the tick apart (no row) and whose travel exceeds
min(20 mm, 0.5 r_min) is advanced by 10.3 from x0 to x1 (linear in t) and keeps its END velocity.
The check script's model (section F, bounce_ticks) has no sweep; this one adds it and nothing else."""
import math, random, sys

G, MARGIN, TOI_GAP, RS = 9.81, 0.020, 0.005, 1.0   # RESTITUTION_SPEED 1 m/s (MATH 1)

def drop(H, e, h_tick, nsub, r=0.25, sweep=True):
    y, v, h = H, 0.0, h_tick / nsub              # y: gap of the lowest point; v: vertical velocity
    swept_hits = 0
    for _ in range(200000):
        row = y <= MARGIN
        v_start, imp = v, 0.0
        y0 = y
        for _ in range(nsub):
            v -= G * h
            if row and v < -y / h:                # speculative row (rigid while apart), as script F
                imp += -y / h - v
                v = -y / h
            y += v * h
        if row:
            if imp > 0.0:
                approach = -v_start
                if approach > RS:                 # 9.6: target -e * approach, solve once more
                    imp += e * approach - v
                    v = e * approach
                return dict(approach=approach, impulse=imp, energy=0.5 * v * v + G * y, swept=swept_hits)
            continue
        travel = abs(y - y0)
        if sweep and travel > min(MARGIN, 0.5 * r) and y < TOI_GAP:
            # 10.3 conservative advancement along x0 -> x1, bound = closing speed of that line
            bound = (y0 - y) / h_tick
            t, d = 0.0, y0
            for _ in range(20):
                if d <= TOI_GAP: break
                t += (d - 0.5 * TOI_GAP) / bound
                if t >= h_tick: t = h_tick; break
                d = y0 + (y - y0) * t / h_tick
            y = y0 + (y - y0) * t / h_tick        # 10.4: put at pose t, KEEP the end velocity v
            swept_hits += 1
        elif y < 0.0 and not sweep:
            pass
    raise RuntimeError("no landing")

def main():
    rng = random.Random(20261203)
    print("Ball drop, D-017 sweep included; default substeps 4; radius 0.25 m (threshold 20 mm)")
    for hz in (60, 120, 240):
        ht = 1.0 / hz
        worst_hi = worst_lo = 0.0; above = swept = n = 0; worst_imp = 0.0; worst_e = 0.0
        for _ in range(4000):
            H, e = rng.uniform(0.1, 10.0), rng.uniform(0.2, 1.0)
            out = drop(H, e, ht, 4)
            v = math.sqrt(2 * G * H)
            n += 1; swept += out["swept"] > 0
            d = (out["approach"] - v) / (G * ht)  # in units of g h_tick
            worst_hi, worst_lo = max(worst_hi, d), min(worst_lo, d)
            above += out["approach"] > v
            imp_err = abs(out["impulse"] - (1 + e) * v) / (0.02 * (1 + e) * v + 2 * G * ht)   # per unit mass
            worst_imp = max(worst_imp, imp_err)
            if H >= 0.5:
                tol = e * e * (1.5 * G * ht * v + (G * ht) ** 2) + G * 0.002
                worst_e = max(worst_e, abs(out["energy"] - e * e * G * H) / tol)
        print(f"  {hz:3d} Hz: {n} drops H 0.1-10 m; swept before landing in {swept}; "
              f"approach speed minus sqrt(2gH): from {worst_lo:+.3f} to {worst_hi:+.3f} g h_tick; "
              f"above sqrt(2gH) in {above}")
        print(f"          AT-13-07 impulse error / its tolerance: largest {worst_imp:.3f};  "
              f"AT-08-06 (H >= 0.5) |energy error| / tolerance: largest {worst_e:.3f}")
    # one worked case
    for H in (2.0, 5.0, 10.0):
        out = drop(H, 0.5, 1 / 60, 4)
        print(f"  worked case 60 Hz, H={H} m: sqrt(2gH)={math.sqrt(2*G*H):.4f} m/s, reported approach "
              f"{out['approach']:.4f} m/s, swept={out['swept']}")
    # same cases without the sweep (what script F models)
    rng = random.Random(20261203)
    hi = -9.0
    for _ in range(4000):
        H = rng.uniform(0.1, 10.0); rng.uniform(0.2, 1.0)
        out = drop(H, 0.5, 1 / 60, 4, sweep=False)
        hi = max(hi, (out["approach"] - math.sqrt(2 * G * H)) / (G / 60))
    print(f"  no sweep (script F's model), 60 Hz: approach minus sqrt(2gH) at most {hi:+.3f} g h_tick")

if __name__ == "__main__":
    main()
```

### drop_sweep2.py

```python
"""Part 2: (a) script F's own assumption (a row in every tick: margin = infinity, so no sweep ever) for comparison;
(b) AT-08-06's convergence rule (mean error over 500 heights halves when the tick halves, ratio 0.35-0.65)
with the sweep included. Imports the model of drop_sweep.py."""
import math, random, statistics, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import drop_sweep as M

def run(H, e, ht, margin):
    old = M.MARGIN
    M.MARGIN = margin
    try:
        return M.drop(H, e, ht, 4)
    finally:
        M.MARGIN = old

rng = random.Random(7)
hi = -9.0; lo = 9.0
for _ in range(4000):
    H = rng.uniform(0.1, 10.0)
    out = run(H, 0.5, 1 / 60, float("inf"))
    d = (out["approach"] - math.sqrt(2 * M.G * H)) / (M.G / 60)
    hi, lo = max(hi, d), min(lo, d)
print(f"(a) row in every tick (script F's assumption), 60 Hz, 4000 drops: approach minus sqrt(2gH) from {lo:+.3f} to {hi:+.3f} g h_tick")

print("(b) AT-08-06 convergence, 500 heights H 0.5-10 m per rate, 4 substeps, sweep included")
for e in (0.2, 0.5, 1.0):
    rng = random.Random(11)
    Hs = [rng.uniform(0.5, 10.0) for _ in range(500)]
    mean_abs, mean_sgn = {}, {}
    for hz in (60, 120, 240):
        errs = [run(H, e, 1 / hz, M.MARGIN)["energy"] - e * e * M.G * H for H in Hs]
        mean_abs[hz] = statistics.fmean(abs(x) for x in errs)
        mean_sgn[hz] = statistics.fmean(errs)
    print(f"  e={e}: mean |error| 60/120/240 Hz = {mean_abs[60]:.4f} {mean_abs[120]:.4f} {mean_abs[240]:.4f} J/kg; "
          f"ratios {mean_abs[120]/mean_abs[60]:.3f}, {mean_abs[240]/mean_abs[120]:.3f}; "
          f"signed-mean ratios {mean_sgn[120]/mean_sgn[60]:.3f}, {mean_sgn[240]/mean_sgn[120]:.3f}")
```

### friction_at0804.py

```python
"""Review 2, finding N1. AT-08-04 (a box slides on flat ground until it stops) under the friction rule of MATH 9.1
as fixed (D-018): one 2x2 solve with K_t, then the tangent impulse VECTOR clamped radially to mu j_n.
3D rigid box; its four bottom corners are the contact points (a face manifold); MATH 8.2 soft normal rows
(30 Hz, damping ratio 10, slop 2 mm, push-out cap 3 m/s); rigid friction rows; MATH 8.5 order per substep:
gravity, warm start (normal impulse and the stored WORLD tangent vector of 9.2), solve with bias (per point: normal,
then friction), move, relax (no bias). 60 Hz, 4 substeps. Stop when the speed is under 1 mm/s.
Rules: '9.1' = as written. 'control' = the same 2x2 solve, but an impulse over the limit is put against the current
slip, mu j_n (-v_t/|v_t|). The control is not a proposal; it shows that the scene model can pass the test."""
import math

G, SLOP, HZ, ZETA, PUSH = 9.81, 0.002, 30.0, 10.0, 3.0
def cr(a, b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def dt(a, b): return sum(a[i]*b[i] for i in range(3))
def mv(A, x): return [sum(A[i][k]*x[k] for k in range(3)) for i in range(3)]
def mm(A, B): return [[sum(A[i][k]*B[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
def tr(A): return [[A[j][i] for j in range(3)] for i in range(3)]
def nrm(a): return math.sqrt(dt(a, a))
def rod(w, h):
    th = nrm(w)*h
    if th < 1e-15: return [[1,0,0],[0,1,0],[0,0,1]]
    k = [c/nrm(w) for c in w]; K = [[0,-k[2],k[1]],[k[2],0,-k[0]],[-k[1],k[0],0]]; K2 = mm(K, K)
    return [[(i == j) + math.sin(th)*K[i][j] + (1-math.cos(th))*K2[i][j] for j in range(3)] for i in range(3)]
def basis(n):                                                   # MATH 9.2
    t = [n[1], -n[0], 0.0] if abs(n[0]) >= 0.57735 else [0.0, n[2], -n[1]]
    l = nrm(t); t1 = [c/l for c in t]; return t1, cr(n, t1)

def slide(half, mu, v0, ang, rule, hz=60, nsub=4):
    m = 8*half[0]*half[1]*half[2]*1000.0
    Ib = [m/3*(half[1]**2+half[2]**2), m/3*(half[0]**2+half[2]**2), m/3*(half[0]**2+half[1]**2)]
    h = 1.0/hz/nsub
    om = 2*math.pi*HZ; a1 = 2*ZETA + h*om; a2 = h*om*a1; a3 = 1/(1+a2)
    br, ms, isc = om/a1, a2*a3, a3                              # MATH 8.2
    x, R = [0.0, half[1]-SLOP, 0.0], [[1,0,0],[0,1,0],[0,0,1]]
    v, w = [v0*math.cos(ang), 0.0, v0*math.sin(ang)], [0.0, 0.0, 0.0]
    corners = [(sx*half[0], -half[1], sz*half[2]) for sx in (-1, 1) for sz in (-1, 1)]
    jn, Jw = [0.0]*4, [[0.0]*3 for _ in range(4)]
    n = [0.0, 1.0, 0.0]; t1, t2 = basis(n); x0 = list(x); ticks = 0
    while True:
        ticks += 1
        Iinv = mm(mm(R, [[1/Ib[0],0,0],[0,1/Ib[1],0],[0,0,1/Ib[2]]]), tr(R))
        def kk(r, a, b): return dt(a, b)/m + dt(cr(r, a), mv(Iinv, cr(r, b)))
        pre = []
        for c in corners:                                         # prepare (once per tick)
            r = mv(R, c); pre.append((kk(r, n, n), kk(r, t1, t1), kk(r, t1, t2), kk(r, t2, t2)))
        jt = [[dt(J, t1), dt(J, t2)] for J in Jw]                  # 9.2: project the stored world vectors
        def apply(r, P):
            nonlocal v, w
            v = [v[i] + P[i]/m for i in range(3)]; dw = mv(Iinv, cr(r, P)); w = [w[i] + dw[i] for i in range(3)]
        def solve(bias):
            for i, c in enumerate(corners):
                kn, K11, K12, K22 = pre[i]; r = mv(R, c)
                sep = x[1] + r[1]
                vp = [v[k] + cr(w, r)[k] for k in range(3)]; vn = dt(vp, n); s = sep + SLOP
                if s > 0: dj = -(vn + s/h)/kn
                elif bias: dj = -ms/kn*(vn + max(br*s, -PUSH)) - isc*jn[i]
                else: dj = -vn/kn
                new = max(jn[i] + dj, 0.0); apply(r, [n[k]*(new - jn[i]) for k in range(3)]); jn[i] = new
                vp = [v[k] + cr(w, r)[k] for k in range(3)]; vt = [dt(vp, t1), dt(vp, t2)]
                det = K11*K22 - K12*K12
                nj = [jt[i][0] - ( K22*vt[0] - K12*vt[1])/det, jt[i][1] - (-K12*vt[0] + K11*vt[1])/det]   # 9.1 2x2 solve
                lim, l = mu*jn[i], math.hypot(*nj)
                if l > lim:
                    sv = math.hypot(*vt)
                    if rule == "9.1" or sv < 1e-12: nj = [q*lim/l for q in nj]          # 9.1: clamp the vector
                    else: nj = [-q*lim/sv for q in vt]                               # control: against the slip
                P = [t1[k]*(nj[0]-jt[i][0]) + t2[k]*(nj[1]-jt[i][1]) for k in range(3)]
                jt[i] = nj; apply(r, P)
        for _ in range(nsub):
            v[1] -= G*h
            for i, c in enumerate(corners):                           # warm start
                apply(mv(R, c), [n[k]*jn[i] + t1[k]*jt[i][0] + t2[k]*jt[i][1] for k in range(3)])
            solve(True)
            x = [x[k] + v[k]*h for k in range(3)]; R = mm(rod(w, h), R)
            solve(False)
        Jw = [[jt[i][0]*t1[k] + jt[i][1]*t2[k] for k in range(3)] for i in range(4)]
        if math.hypot(v[0], v[2]) < 1e-3 or ticks > 20000: break
    d = [x[0]-x0[0], x[2]-x0[2]]; u = [math.cos(ang), math.sin(ang)]
    return d[0]*u[0] + d[1]*u[1], -d[0]*u[1] + d[1]*u[0], ticks

if __name__ == "__main__":
    v0, mu = 5.0, 0.5; ref = v0*v0/(2*mu*G)
    print(f"AT-08-04, v0 {v0} m/s, mu {mu}: expected d = {ref:.4f} m; tolerance 1% + v0 h = {0.01*ref + v0/60:.4f} m; drift under 0.5% of d")
    for half in ((0.25, 0.25, 0.25), (0.5, 0.1, 0.25)):
        for rule in ("9.1", "control"):
            for deg in (0, 30, 45, 90):
                a, s, t = slide(half, mu, v0, math.radians(deg), rule)
                print(f"  half extents {half}, {rule:7s}, {deg:2d} deg: d {a:.4f} m ({100*(a/ref-1):+.2f}%), sideways {s*1000:+7.1f} mm ({100*abs(s)/a:.2f}% of d)")
    for rule in ("9.1", "control"):
        fails = runs = 0; wd = ws = 0.0
        for half in ((0.25, 0.25, 0.25), (0.5, 0.1, 0.25), (1.0, 0.1, 0.2)):        # none can tip at mu <= 0.9
            for v0, mu in ((1.0, 0.9), (5.0, 0.5), (10.0, 0.1)):
                ref = v0*v0/(2*mu*G); tol = 0.01*ref + v0/60
                for deg in range(0, 91, 15):
                    a, s, t = slide(half, mu, v0, math.radians(deg), rule)
                    ed, es = abs(a-ref)/tol, abs(s)/(0.005*abs(a)); runs += 1
                    fails += ed > 1 or es > 1; wd, ws = max(wd, ed), max(ws, es)
        print(f"  {rule:7s}: {runs} runs (3 boxes, v0/mu (1, 0.9) (5, 0.5) (10, 0.1), 0-90 deg in 15 deg steps): fail AT-08-04 in {fails}; "
              f"largest distance error / tolerance {wd:.2f}; largest drift / 0.5% of d {ws:.2f}")
```

### kt3_mine.py

```python
"""Reviewer's own model of KT-3 parts B and C (review 2). Written from MATH 11.5 and ACCEPTANCE KT-3 text only,
not from check script section O. Rotation matrices (Rodrigues), general 3x3 Gaussian solve, world inertia tensor.
60 Hz ticks, 4 substeps: v += g h; for each grabber in index order: MATH 11.5 impulse; x += v h; R = exp(w h) R."""
import math

M, S, G = 20.0, 0.5, 9.81
I_BODY = M * S * S / 6.0
FMAX, F_HZ, ZETA = 400.0, 5.0, 1.0
WS = 2 * math.pi * F_HZ
KS, CS = M * WS * WS, 2 * M * ZETA * WS
TOP = [(0.25, 0.25, 0.25), (-0.25, 0.25, -0.25), (0.25, 0.25, -0.25), (-0.25, 0.25, 0.25)]
CARRY = {1: [(0.0, 0.0, 0.0)], 2: [(0.25, 0.0, 0.25), (-0.25, 0.0, -0.25)], 3: TOP[:3], 4: TOP}

def mv(A, x): return [sum(A[i][k] * x[k] for k in range(3)) for i in range(3)]
def mm(A, B): return [[sum(A[i][k] * B[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
def tr(A): return [[A[j][i] for j in range(3)] for i in range(3)]
def cr(a, b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def skew(r): return [[0, -r[2], r[1]], [r[2], 0, -r[0]], [-r[1], r[0], 0]]
def nrm(a): return math.sqrt(sum(c * c for c in a))
def solve3(A, b):
    A = [row[:] + [b[i]] for i, row in enumerate(A)]
    for c in range(3):
        p = max(range(c, 3), key=lambda r: abs(A[r][c])); A[c], A[p] = A[p], A[c]
        for r in range(3):
            if r != c:
                f = A[r][c] / A[c][c]
                A[r] = [A[r][k] - f * A[c][k] for k in range(4)]
    return [A[i][3] / A[i][i] for i in range(3)]
def rodrigues(w, h):
    th = nrm(w) * h
    if th < 1e-15: return [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
    k = [c / nrm(w) for c in w]; K = skew(k); K2 = mm(K, K)
    return [[(1 if i == j else 0) + math.sin(th) * K[i][j] + (1 - math.cos(th)) * K2[i][j] for j in range(3)] for i in range(3)]

def run(anchors, target_fn, ticks, nsub=4, release=None, limit=FMAX):
    x, v, w = [0.0, 5.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]
    R = [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
    h = (1 / 60) / nsub
    gam = h * (h * KS + CS)
    hist = []
    for k in range(ticks + 1):
        hist.append((list(x), list(v), list(w)))
        tg = target_fn(k + 1)                       # targets for the tick being stepped
        for _ in range(nsub):
            v[1] -= G * h
            Iinv = mm(mm(R, [[1 / I_BODY, 0, 0], [0, 1 / I_BODY, 0], [0, 0, 1 / I_BODY]]), tr(R))
            for i, a in enumerate(anchors):
                if release and i == release[0] and k >= release[1]: continue
                r = mv(R, a)
                C = [x[j] + r[j] - tg[i][j] for j in range(3)]
                va = [v[j] + cr(w, r)[j] for j in range(3)]
                rhs = [-h * (KS * C[j] + (h * KS + CS) * va[j]) for j in range(3)]
                S_ = skew(r)
                K = [[(1 / M if p == q else 0) - mm(mm(S_, Iinv), S_)[p][q] for q in range(3)] for p in range(3)]
                A = [[(1 if p == q else 0) + gam * K[p][q] for q in range(3)] for p in range(3)]
                j = solve3(A, rhs)
                if nrm(j) > limit * h:
                    n = nrm(rhs); j = [limit * h * c / n for c in rhs]
                v = [v[c] + j[c] / M for c in range(3)]
                dw = mv(Iinv, cr(r, j)); w = [w[c] + dw[c] for c in range(3)]
            x = [x[c] + v[c] * h for c in range(3)]
            R = mm(rodrigues(w, h), R)
            # re-orthonormalise (Gram-Schmidt on columns) so drift cannot matter
            c0 = [R[i][0] for i in range(3)]; c0 = [c / nrm(c0) for c in c0]
            c1 = [R[i][1] for i in range(3)]; d = sum(c0[i] * c1[i] for i in range(3)); c1 = [c1[i] - d * c0[i] for i in range(3)]; c1 = [c / nrm(c1) for c in c1]
            c2 = cr(c0, c1)
            R = [[c0[i], c1[i], c2[i]] for i in range(3)]
    return hist

def ke(s): return 0.5 * M * sum(c * c for c in s[1]) + 0.5 * I_BODY * sum(c * c for c in s[2])

def coop(anchors):
    base = [[a[0], 5 + a[1], a[2]] for a in anchors]
    def f(k):
        d = min(max((k - 60) / 60, 0.0), 2.0)
        return [[p[0] + d, p[1], p[2]] for p in base]
    return f
def opp(anchors, eps):
    dirs = [(1, 0, 0), (-1, 0, 0), (0, 0, -1), (0, 0, 1)]
    base = [[a[0], 5 + a[1], a[2]] for a in anchors]
    def f(k):
        d = min(max((k - 60) / 60, 0.0), 1.0)
        out = [[p[c] + dirs[i][c] * d for c in range(3)] for i, p in enumerate(base)]
        out[0][2] += eps                                   # optional tiny asymmetry
        return out
    return f
def jump(anchors, dv, idx=None):
    base = [[a[0], 5 + a[1], a[2]] for a in anchors]
    def f(k):
        if k < 60: return [list(p) for p in base]
        return [[p[c] + (dv[i] if idx else dv)[c] for c in range(3)] for i, p in enumerate(base)]
    return f
def force(hist, a, b):
    out = []
    for t in range(a, b):
        dv = [(hist[t + 1][1][c] - hist[t][1][c]) * 60 for c in range(3)]
        dv[1] += G
        out.append(M * nrm(dv))
    return max(out)

print("Part C (pass: KE < 0.1 J from T+120 to T+720; speed < 25 m/s)")
for name, anchors, tfn, T in (
        [("coop n=%d" % n, CARRY[n], coop(CARRY[n]), 180) for n in (1, 2, 3, 4)] +
        [("opp n=%d eps=0" % n, CARRY[n], opp(CARRY[n], 0.0), 120) for n in (2, 4)] +
        [("opp n=%d eps=1mm" % n, CARRY[n], opp(CARRY[n], 0.001), 120) for n in (2, 4)]):
    hist = run(anchors, tfn, T + 720)
    win = max(ke(s) for s in hist[T + 120:T + 721])
    first = next((t for t in range(T, T + 721) if all(ke(s) < 0.1 for s in hist[t:T + 721])), None)
    top = max(nrm(s[1]) for s in hist)
    print(f"  {name:18s}: window KE max {win:.2e} J  ({'PASS' if win < 0.1 and top < 25 else 'FAIL'}); "
          f"KE < 0.1 J for good from T+{first - T}; top speed {top:.2f} m/s")
print("Part B (pass: max F <= 1.01 n 400 N; valid if >= 0.90 n 400 N)")
for n in (1, 2, 3, 4):
    hist = run(CARRY[n], jump(CARRY[n], (3.0, 1.0, 0.0)), 180)
    r = force(hist, 0, 180) / (n * FMAX)
    print(f"  jump n={n}: max F / (n 400 N) = {r:.4f}")
hist = run(CARRY[2], jump(CARRY[2], [(3.0, 0, 0), (-3.0, 0, 0)], idx=True), 240, release=(1, 180))
print(f"  opposing, release at 180: max F over ticks 180-239 / 400 N = {force(hist, 180, 240) / FMAX:.4f}; "
      f"while both pull (61-179): {force(hist, 61, 180):.1f} N")
hist = run(CARRY[2], jump(CARRY[2], [(3.0, 0, 0), (-3.0, 0, 0)], idx=True), 240, release=(1, 180), limit=1.1 * FMAX)
print(f"  same with a limit 10% high (must fail): {force(hist, 180, 240) / FMAX:.4f}")
```

### rederive.py

```python
"""Review 2, step 5: three formulas of MATH.md rederived independently (reviewer's own code)."""
import math, random
rng = random.Random(5)
def cr(a, b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def dt(a, b): return sum(x*y for x, y in zip(a, b))
def mv(A, x): return [dt(row, x) for row in A]
def solve(A, b):
    n = len(b); A = [row[:] + [b[i]] for i, row in enumerate(A)]
    for c in range(n):
        p = max(range(c, n), key=lambda r: abs(A[r][c])); A[c], A[p] = A[p], A[c]
        for r in range(n):
            if r != c:
                f = A[r][c] / A[c][c]; A[r] = [A[r][k] - f*A[c][k] for k in range(n+1)]
    return [A[i][n] / A[i][i] for i in range(n)]
def soft(f, z, h):
    w = 2*math.pi*f; a1 = 2*z + h*w; a2 = h*w*a1; a3 = 1/(1+a2)
    return w/a1, a2*a3, a3

print("(1) MATH 8.3: steady depth of a soft row = F k / w^2 (8.2 formula; 8.5 order: warm start, biased solve, move, relax)")
worst = 0.0
for _ in range(200):
    f, z, hz, nsub = rng.uniform(5, 60), rng.uniform(0.5, 10), rng.choice([60, 120, 240]), rng.choice([1, 2, 4, 8])
    h = 1/hz/nsub
    if f > 0.25/h: continue
    k, F = rng.uniform(0.01, 10), rng.uniform(1, 2000)    # inverse effective mass, steady load (N)
    br, ms, isc = soft(f, z, h)
    C, u, j = 0.0, 0.0, 0.0                               # C: separation (negative = overlap), u: row speed
    for _ in range(int(20/(h*nsub))*nsub):
        u -= F*k*h                                        # the load (like gravity on the row)
        u += k*j                                          # warm start with the accumulated impulse
        dj = -(ms/k)*(u + br*C) - isc*j
        nj = max(j + dj, 0.0); u += k*(nj - j); j = nj
        C += u*h
        dj = -u/k; nj = max(j + dj, 0.0); u += k*(nj - j); j = nj   # relax: rigid, no bias
    w = 2*math.pi*f
    worst = max(worst, abs(-C - F*k/w**2) / (F*k/w**2))
print(f"    random f 5-60 Hz, z 0.5-10, 60-240 Hz ticks, 1-8 substeps, k 0.01-10, F 1-2000 N: largest relative error {worst:.1e}")
m, s = rng.uniform(1, 100), rng.uniform(0.1, 2)
I = m*s*s/6; a = s/2
ks = []
corners = [(sx*a, -a, sz*a) for sx in (-1, 1) for sz in (-1, 1)]
n = (0.0, 1.0, 0.0)
K4 = [[1/m + dt(cr(ri, n), cr(rj, n))/I for rj in corners] for ri in corners]
print(f"    cube corner on the ground (m = {m:.2f} kg, side {s:.3f} m): k = 1/m + |r x n|^2 / I = {K4[0][0]*m:.12f} / m  (MATH: 4/m)")
print(f"    four coupled corner rows: row sums of K times m = {[round(sum(r)*m, 12) for r in K4]}  (equal load N m g / 4 each -> depth N g / w^2)")
N, g, w = 15, 9.81, 2*math.pi*30
print(f"    so a cube with 15 cubes' weight rests N g / w^2 = {N*g/w**2*1000:.2f} mm deep at 30 Hz (MATH 8.3 table: 4.14 mm)")
print(f"    and between two cubes k doubles: 2 N g / w^2 with N = 14 = {2*14*g/w**2*1000:.2f} mm (table: 7.73 mm)")

print("(2) MATH 11.5: (E + gamma K) j = rhs is one backward-Euler step of F = -k_s C - c_s v_a")
worst = 0.0
for _ in range(1000):
    m = rng.uniform(0.1, 100); Id = [rng.uniform(0.01, 10) for _ in range(3)]
    r = [rng.uniform(-1, 1) for _ in range(3)]
    Iinv = [[1/Id[0], 0, 0], [0, 1/Id[1], 0], [0, 0, 1/Id[2]]]
    def Kmul(x):                                         # K x = x/m + (I^-1 (r x x)) x r
        return [x[i]/m + cr(mv(Iinv, cr(r, x)), r)[i] for i in range(3)]
    K = [Kmul([1 if i == j else 0 for i in range(3)]) for j in range(3)]
    K = [[K[j][i] for j in range(3)] for i in range(3)]
    f, z, h = rng.uniform(1, 20), rng.uniform(0.1, 2), 1/rng.choice([240, 480, 960])
    ws = 2*math.pi*f; kss, css = m*ws*ws, 2*m*z*ws
    C = [rng.uniform(-3, 3) for _ in range(3)]; va = [rng.uniform(-10, 10) for _ in range(3)]
    gam = h*(h*kss + css)
    rhs = [-h*(kss*C[i] + (h*kss + css)*va[i]) for i in range(3)]
    j = solve([[(i == k) + gam*K[i][k] for k in range(3)] for i in range(3)], rhs)
    va1 = [va[i] + Kmul(j)[i] for i in range(3)]          # anchor speed after the impulse
    C1 = [C[i] + h*va1[i] for i in range(3)]              # anchor error after the step
    implicit = [-h*(kss*C1[i] + css*va1[i]) for i in range(3)]   # impulse of the force at the END of the step
    worst = max(worst, max(abs(j[i] - implicit[i]) for i in range(3)) / max(1e-12, max(abs(c) for c in j)))
print(f"    1000 random bodies, anchors, settings: j equals h F(C + h v_a', v_a') with v_a' = v_a + K j to {worst:.1e} (relative)")

print("(3) MATH 9.1/9.2: the 2x2 solve with a clamp of the vector is basis-free; and where the clamped impulse points")
worst = 0.0
for _ in range(1000):
    K = [[rng.uniform(0.1, 3), 0], [0, rng.uniform(0.1, 3)]]
    K[0][1] = K[1][0] = rng.uniform(-1, 1)*math.sqrt(K[0][0]*K[1][1])*0.95
    v = [rng.uniform(-5, 5), rng.uniform(-5, 5)]; lim = rng.uniform(0.01, 3)
    def step(K, v):
        j = solve(K, [-v[0], -v[1]]); l = math.hypot(*j)
        return [c*min(1, lim/l) for c in j]
    th = rng.uniform(0, 2*math.pi); c, s_ = math.cos(th), math.sin(th)
    Rm = [[c, -s_], [s_, c]]; RT = [[c, s_], [-s_, c]]
    K2 = [[sum(RT[i][a]*K[a][b]*Rm[b][j] for a in range(2) for b in range(2)) for j in range(2)] for i in range(2)]
    v2 = [sum(RT[i][a]*v[a] for a in range(2)) for i in range(2)]
    j1, j2 = step(K, v), step(K2, v2)
    back = [sum(Rm[i][a]*j2[a] for a in range(2)) for i in range(2)]
    worst = max(worst, math.hypot(back[0]-j1[0], back[1]-j1[1]) / max(1e-12, math.hypot(*j1)))
print(f"    1000 random K_t, slips, limits, basis turned at random: same world impulse to {worst:.1e}  (D-018's claim holds)")
m, a = 20.0, 0.25
I = m*(2*a)**2/6
r = (a, -a, a); t1, t2 = (1, 0, 0), (0, 0, 1)
def kk(p, q): return dt(p, q)/m + dt(cr(r, p), cr(r, q))/I
Kt = [[kk(t1, t1), kk(t1, t2)], [kk(t1, t2), kk(t2, t2)]]
print(f"    cube corner (a, -a, a) on the ground: K_t * m = [[{Kt[0][0]*m:.3f}, {Kt[0][1]*m:.3f}], [{Kt[1][0]*m:.3f}, {Kt[1][1]*m:.3f}]] (any cube size)")
jdir = solve(Kt, [-1.0, 0.0])
ang = math.degrees(math.atan2(jdir[1], -jdir[0]))
print(f"    slip along +x, large against the limit: clamped impulse = mu j_n * unit(-K_t^-1 v) points {abs(ang):.2f} deg off -x")
print(f"    the two corner pairs skew by +-{abs(ang):.2f} deg, so the four corners together give cos = {math.cos(math.radians(ang)):.4f} of mu m g:")
print(f"    a cube sliding along a face axis stops {100*(1/math.cos(math.radians(ang))-1):.2f}% beyond v0^2/(2 mu g). Coulomb: the force at a")
print(f"    sliding point is opposite its slip; this rule makes it opposite K_t^-1 v_t (model friction_at0804.py: +6.36%, AT-08-04 allows 1% + v0 h)")
```
