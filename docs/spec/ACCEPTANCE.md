# Acceptance tests

Phase 1, written 2026-12-02. **Status: proposed. Nothing here is final until you lock this file.**
A fix run on the same day changed this file for the 22 findings of
`docs/phases/phase-01/P01-fresh-context-REVIEW.md`. The table in
`docs/phases/phase-01/NOTES.md` says what was done for each. **Nobody has reviewed the text
changed in the fix run**, and the fix run did not lock this file. Read section 2 (the kill
tests), decision D-015 and section 10 before you lock it. When to lock is your decision.
After the lock, a change to a test, range or tolerance needs your approval (BRIEF section 10).

**Fix run 2 (2026-12-03)** changed this file again, for the 11 findings (N1 to N11) of
`docs/phases/phase-01/P01-fresh-context-REVIEW-2.md`. Every such change is marked
"fix run 2" where it stands, and **nobody has reviewed it** ("unreviewed (fix run 2)").
Fix run 2 did not lock this file. It also found three open points that no review named
and that are not fixed: section 10, items 13, 14 and 17.

**Fix run 4 (2026-12-04)** changed this file on the user's decisions of that day (D-021),
after fix run 3 (2026-12-03) had changed AT-08-01, AT-08-03, AT-10-08 and section 10 on
the decisions of D-020. Every change of fix run 4 is marked "unreviewed (fix run 4)"
where it stands, or stands under a heading that is, and **nobody has reviewed it**. Fix
run 4 did not lock this file. What it changed: AT-08-01's distance has a second derived
term, on the near side. **Two things are marked PROVISIONAL and are not judged until
Phase 8 has settled them:** the upper speed bound of AT-10-08 for a box, a capsule and a
hull, and the stay cases at the corner of AT-08-03's stay range. Section 1 ends with
what PROVISIONAL means and a table of every such item. A gate counts them neither as
failures nor as passes.

**Fix run 5 (2026-12-04)** changed this file on the user's decisions of that day (D-022),
after a third fresh-context review (`docs/phases/phase-01/P01-fresh-context-REVIEW-3.md`:
FAIL, findings M1, M2 and m1 to m5). Every change of fix run 5 is marked "unreviewed
(fix run 5)" where it stands, and **nobody has reviewed it**. Fix run 5 did not lock this
file. What it changed: the friction rule at the limit in `MATH.md` 9.1 was replaced on
the user's order, and AT-08-03, AT-08-04 and AT-08-10 now name the new rule; AT-08-03's
stay range reads `tan(theta) <= 0.9 mu_s`, so that its corner value is inside it; the
list of differences from D-002 has a twentieth item. **No limit was widened and no case
was taken out of a range.** The user had ordered a dense sweep of AT-08-03's stay range
and made the removal of the corner's PROVISIONAL mark depend on 0 failures. The sweep
shows 11 of 950 at 60 Hz and 0 of 950 at 120 Hz in the model (section 10, item 13). So
both PROVISIONAL items stand as the user set them, and nothing was added to them. Two
things in section 10 are for the user to decide: item 13 (O-1, with the sweep's numbers)
and item 20 (O-5, new: the 15-box stack of AT-09-01 does not rest in a model).

**Fix run 6 (2026-12-04 and 2026-12-05)** changed this file on the user's decisions of
2026-12-04 (D-023), after a fourth fresh-context review (`docs/phases/phase-01/P01-fresh-context-REVIEW-4.md`:
FAIL, findings M1 and m1 to m5). Every change of fix run 6 is marked "unreviewed (fix run
6)" where it stands, and **nobody has reviewed it**. Fix run 6 did not lock this file.
What it changed: (1) **KT-2's settle check measures each cube from its settled pose, its
centre at the end of tick 60 of the settle, and no longer from its start pose.** The 0.05
m limit and every other number of KT-2 and KT-3 are as they were. This is the one limit
the user allowed to be widened. It was changed before any engine, this one or another,
had been run on the scene (section 2; Diff-21). (2) **Three known limits are written
down, and nothing was changed for them:** this engine as `MATH.md` specifies it is
expected to FAIL KT-2 with 20 cubes by tipping, and so AT-14-04, which runs KT-2; and
it is expected to fail AT-09-01, the stack of 15 (O-5). All are for Phase 9. (3) **A third
PROVISIONAL item:** AT-08-03's stay cases in one group, at 60 Hz ticks only (section 1,
the table's third row; O-1). The model, read as `MATH.md` 8.4 writes the contact depth,
has 5 of 950 stay cases failing at 60 Hz, all in that group, and 0 of 950 at 120 Hz.
Nothing else became PROVISIONAL. (4) Section 10 has the corrections of review 4's minor
findings where they touch this file (item 15). (5) AT-08-04's notes give two numbers of
its 63 modelled runs as the check script counts them now (the same finding m1); its
limits are as they were. **No other limit was widened, and no case was taken out of a
range.**

**Approval run (2026-12-05).** The user approved D-009 to D-018 and every choice the
runs had made inside D-019 to D-023: tick 60 for KT-2's settled pose and the three
readings of AT-08-03's group among them. The user also decided how gate item G1.8 is
met (D-024). `docs/DECISIONS.md` has each line. A fifth fresh-context review had read
fix run 6 (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`: PASS with known
limits, five minor findings). The approval run changed wording only, for its findings
n1 to n4: three notes in KT-2's bullet "Settle", a bullet and a note in AT-08-03, and
one paragraph each at the start of Phase 9, in section 5 and in section 10, item 21.
**No number, range, limit or rule of any test changed, and no sentence was taken out.**
Each added piece is marked "unreviewed (approval run)": nobody has reviewed it. The
approval run did not lock this file. The words "nobody has reviewed it" in the four
paragraphs above are the record of the day each was written; D-024 has the reviews that
came after.

No engine code exists. No test in this file has been run on any engine, this one or another.
Rust is not installed on this PC.

Every number marked [PROPOSED] is a requirement I chose and gave a reason for. None is a
measurement. Numbers that come out of the check script are from small Python models of the
formulas in `MATH.md`, in double precision. They show that a tolerance is reachable. They are
never the expected value of a test: that is always a formula or an independent oracle.

Contents: 1 rules for every test; 2 the two kill tests (G2.7); 3 tests by phase;
4 gate items that are not automated tests; 5 "Every gate" E1 to E11; 6 tests I found missing;
7 special casing; 8 the PROBLEMS.md map; 9 under Path B; 10 what I am least sure about.

## 1. Rules for every test

**Format.** Each test has: ID, phase and gate, setup, step, parameter ranges, expected value,
tolerance and its reason, what wrong or faked implementation it catches, and a negative check.
Platforms are "all four" (Windows x86_64, Linux x86_64, macOS arm64, wasm32; D-003) unless the
test says otherwise. Tests that need Unity run on your machine and say so.

**Step.** "Tick" is one call of `World::step()`. Tests run at 60 Hz and 120 Hz ticks (BRIEF
section 6) unless they list other rates. `h` is the step the integrator really uses: the tick
divided by the number of substeps. The substep count is the engine default at the time (4 is
the proposal in `MATH.md` 8.6; the solver is chosen at gate G8.1). A test that depends on `h`
reads the substep count from the world configuration and puts it in the formula. It never
assumes one. `h_tick` is the tick itself. A value that the engine reads once per tick (the
approach speed for a bounce or an impact event, `MATH.md` 9.6 and 13.2) has `h_tick` in its
tolerance, not `h` (fix run, review finding R6).

**Ranges.** Every analytic test draws its cases from the stated ranges with a seeded generator
in `acceptance/tests/support/` (the acceptance crate's own generator, not the engine's). Each
test runs at least 3 fixed seeds and at least 100 cases per seed unless it says otherwise. If
the environment variable `PHYS_ACCEPT_SEED` is set, each test runs one more seed taken from
it. The gate review sets it to a value that is in no file. Corner values of every range are
always included.

**Independent oracles.** They live in `acceptance/tests/support/`, use `f64`, and may not call
engine code. Four are used by many tests:
- **Overlap checker.** Reads shapes and poses through the public API. It says whether two
  shapes overlap and, if they do, gives the depth and the direction of least depth. Two
  polytopes: a brute-force separating-axis test over every face normal and every edge pair,
  with nothing pruned. A sphere is a point with a radius and a capsule a segment with a
  radius. Against a polytope: if the point or the segment is outside it, the depth is the
  radius minus the distance oracle's distance; if it is inside or cuts in, the depth is the
  radius plus the least depth over every face normal (for a segment also its direction
  crossed with every edge). Two spheres or capsules: closed forms. It is slow on purpose.
  **It gives no distance** (fix run, review finding R17; unreviewed). Its largest
  separation over those axes is smaller than the distance whenever the closest features
  are two vertices, or a vertex and an edge. In check script Q, 684 of 1,500 pairs of
  boxes would fail AT-06-01's tolerance if that value were used as the expected distance.
- **Distance oracle** (added in the fix run for review finding R17; unreviewed). For two
  shapes that the overlap checker calls apart: the separation and the two closest points.
  It uses no separating axis and no support function, so it shares no method with the
  engine's GJK. A face is a closed flat polygon and an edge a closed segment. Two
  polytopes: the least of every vertex of one to every face of the other (both ways) and
  every edge of one to every edge of the other. A sphere or a capsule against a polytope:
  the centre, or the axis segment to every face (a segment against a polygon is 0 if it
  crosses it, else the least of its two ends to the polygon and the segment to each
  side), with the radius taken off at the end. Two spheres or capsules: closed forms. When
  the closest pair is not unique (parallel faces or edges) the oracle says so, and a test
  then compares the distance only. Check script Q builds this oracle for boxes and
  compares it with another method (alternating projections): equal to 1e-15 m on 1,500
  pairs of boxes and on 1,226 segments against a box.
  **First touch of a straight cast.** While one convex shape moves along a straight line
  without turning, its distance to another is a convex function of the time (check script
  Q: midpoint test on 300 casts). The oracle finds the least distance by golden-section
  search. If that is 0, bisection between the start and that time gives the first touch.
  It does not bisect on "do they overlap" over the whole cast, as the first text said: a
  long cast past a thin shape is apart at both ends.
- **Brute-force pair finder.** All pairs, exact AABB test.
- **Reference integrators.** RK4 in `f64` with a small step, for free rotation and pendulums.

**Negative checks.** A test that cannot fail proves nothing. Two kinds are used:
- **N-oracle** (runs in CI every time): the test's own pass rule is given a deliberately wrong
  model written in the support folder (for example a rotation update with no gyroscopic term)
  and must reject it.
- **N-mutation** (gate review, in a throwaway copy): the named change is made to the engine
  and the named test must fail. `cargo-mutants` covers the rest (BRIEF section 14). The engine
  never contains a switch that exists only to make a test fail (CLAUDE.md rule 15).

**Tolerances** are named constants in the test file with the reason next to them
(`acceptance/README.md`). Two kinds appear below:
- **Rounding bounds.** `ulp(x)` is the gap between neighbouring `f32` values at size `x`.
- **Method bounds.** Where the integrator has a known error order, the tolerance is a stated
  number per step size, and the error must shrink when the step is halved, until it reaches
  the rounding floor of the stored `f32` state.

**Units.** SI, radians, right-handed, Y up (`MATH.md` 1).

### PROVISIONAL limits and cases (fix run 4; the user's decisions of 2026-12-04, D-021; unreviewed (fix run 4))

A limit, or a set of cases, that is marked PROVISIONAL stays in its test and is not
final. A later phase, named in the table below, sets it or revisits it. Until that phase
has settled it:

- The cases are drawn and run like every other case, in every run of the test.
- What is measured is reported: in the test's output, and under "Known limits" in the
  NOTES.md of the phase that runs it, with the number of cases outside the limit and the
  largest value.
- A result outside a PROVISIONAL limit, or a PROVISIONAL case that fails, is **not a
  failure** of the test or of a gate. A result inside it is **not a pass** either:
  nothing may be claimed from it (CLAUDE.md rule 18).
- Everything else in the same test is judged as written. The mark takes no case out of a
  range and changes no number.
- The phase in the last column **must settle** the item: the user decides the final limit
  or rule, `docs/DECISIONS.md` records it, and the mark is removed from the test and from
  this table. If that phase's gate is reported while the item is still marked, the report
  names it as not settled. It does not pass over it.
- Only the user makes an item PROVISIONAL. A run that marked a failing test PROVISIONAL
  on its own would be weakening a test (CLAUDE.md rule 6).

PROVISIONAL is not [PROPOSED]. A [PROPOSED] number is one I chose and gave a reason for,
and it is judged. A test that has a PROVISIONAL item says so in a line of its own,
"- PROVISIONAL". This table lists every one of them. (Fix run 6, the user's decision
D-023, point 2; unreviewed (fix run 6): the table has three rows. The third is new.)

| Test, and the gate that runs it | Case | What is not judged until it is settled | Reason | Phase that settles it |
|---|---|---|---|---|
| AT-10-08 (G10.4, Phase 10) | The pushed body is a box, a capsule or a hull | The upper speed bound, the plate's speed plus 0.1 m/s. The lower bound and every other rule of the test are judged for these shapes, and both bounds are judged for the sphere | In a model of the scene the solver as `MATH.md` 8.5, 8.6 and 9.6 write it leaves 306 of 900 such bodies above the bound, by up to 2.15 m/s (open point O-4; with the friction rule of fix run 5 the same model gives 306 of 900 and up to 2.20 m/s: unreviewed (fix run 5)). A model is not an engine. The user decided not to change the solver and not to widen the bound on that evidence (D-021, point 1) | **Phase 8.** It sets the bound from the prototypes of gate G8.1 |
| AT-08-03 (G8.2, Phase 8) | Stay cases at the corner of the stay range: all three of `tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s` and `b / c = 1.5 tan(theta)`, at any slope and base | The stay rule for these cases: less than 1 mm in the settling and less than 1 mm in the 5 s after it. Every other stay case is judged, however near the corner it is, and so are the slide and the tip cases | In a model 10 of 60 such boxes slide away at 60 Hz with friction as `MATH.md` 9.1 to 9.3 write it (33 of 240 on four sets; 8 of 240 at 120 Hz; open point O-1). The user left the corner as a known limit: the range is not narrowed, no rule is changed and option (b) is not written out (D-021, point 2). Fix run 5 (unreviewed (fix run 5)): those counts are for the friction rule of fix runs 2 to 4. On 2026-12-04 the user had the rule at the limit replaced by option (b) (D-022, point 1). With `MATH.md` 9.1 as it is now the model gives 8 of 240 such boxes at 60 Hz (5 slide away) and 0 of 240 at 120 Hz. D-022, point 3, has this row removed only if a dense sweep shows 0 failures; it shows 11 of 950 at 60 Hz, so the row stands as the user wrote it. Fix run 6 (unreviewed (fix run 6)): counted with the contact depth read as `MATH.md` 8.4 writes it (review 4, finding m1), 3 of 240 such boxes fail at 60 Hz (2 slide away) and 0 of 240 at 120 Hz. This row was not changed by D-023; the row below overlaps it | **Phase 8.** It revisits the corner with the prototypes of gate G8.1, before its own gate is reported |
| AT-08-03 (G8.2, Phase 8) | **At 60 Hz ticks only:** stay cases with all three of: the box's height `c` at least 0.94 of the tallest height the stay range allows for it, `b / (1.5 max(tan(theta), mu_k))` ("within 6% of the tallest allowed"); a slope under 19 degrees; `tan(theta) / mu_s` above 0.86 | The stay rule for these cases in runs at 60 Hz ticks: less than 1 mm in the settling and less than 1 mm in the 5 s after it. The same cases are judged in runs at 120 Hz ticks. Every stay case outside the group is judged at both rates, and so are the slide and the tip cases | Added in fix run 6 (the user's decision of 2026-12-04, D-023, point 2; unreviewed (fix run 6)). In a model, with the contact depth read as `MATH.md` 8.4 writes it, 5 of 950 stay cases fail at 60 Hz and 0 of 950 at 120 Hz (open point O-1). All 5 are in this group; 121 of the 950 modelled cases are in the group, and outside it 0 of 829 fail. 2 of the 5 slide away; 3 move 1.0 to 1.2 mm in the settling and then hold. A model is not an engine. The user marked exactly this group and nothing else (D-023, point 2). No range was narrowed and no limit widened | **Phase 8.** It settles the group with the prototypes of gate G8.1, before its own gate is reported |

## 2. The two kill tests (gate G2.7; D-002 tests 2 and 3)

These are the numbers D-002 left [PROPOSED]. They are fixed here, **before any result exists**.

> **Statement.** On 2026-12-02, when this section was written, no engine had been run on
> these scenes by me: not this engine (there is none) and no other. `tools/comparison` does
> not exist yet. The numbers below become final when you lock this file. After that they are
> not changed in the light of results. If a number turns out to be badly chosen, the result
> is reported with the number as it stands, and a change is proposed for a later, separately
> labeled run.
>
> **Changed in the fix run of the same day, still before any result exists.** A
> fresh-context review found faults in this section (findings R1, R2, R8 and R11 of
> `docs/phases/phase-01/P01-fresh-context-REVIEW.md`). The fixes come from that review and
> from models of the scenes in the check script (sections O and P), which are Python and
> not an engine. No engine, this one or another, has been run on these scenes. What
> changed is marked "fix run" where it stands, and is listed as Diff-8 to Diff-12 below.
>
> **Changed in fix run 2 (2026-12-03), still before any result exists.** A second
> fresh-context review (`docs/phases/phase-01/P01-fresh-context-REVIEW-2.md`, findings N10
> and N11) found that the list of differences below was not complete, and that the spring
> settings had no form for engines that take a stiffness. The list now has Diff-13 to
> Diff-19, and KT-3 has the conversion. **No scene, number or pass rule of KT-2 or KT-3
> was changed in fix run 2**: Diff-13 to Diff-18 only name what this section already
> said, and Diff-19 fills a gap with values that follow from the definition of the
> spring. No engine, this one or another, has been run on these scenes.
>
> **Changed in fix run 5 (2026-12-04), still before any result exists
> (unreviewed (fix run 5)).** A third fresh-context review
> (`docs/phases/phase-01/P01-fresh-context-REVIEW-3.md`, finding m5) found one more
> addition to D-002 that the list did not name. The list now has Diff-20. **No scene,
> number, pass rule or sentence of KT-2 or KT-3 was changed in fix run 5**: Diff-20 names
> a sentence that has stood in this section since the first fix run.
>
> **Changed in fix run 6 (2026-12-04), still before any result exists
> (unreviewed (fix run 6)).** A fourth fresh-context review
> (`docs/phases/phase-01/P01-fresh-context-REVIEW-4.md`, finding M1) showed that KT-2's
> run with 20 cubes could not pass its settle check on an engine with soft contacts, even
> with a stack that stands still: the check measured each cube from where it started, and
> the stack's own sink under its weight is larger than the 0.05 m. By the user's decision
> of that day (D-023, point 1) the settle check now measures each cube from its **settled
> pose**, its centre at the end of tick 60. **This is the one rule of KT-2 that changed.
> The 0.05 m is unchanged, the stack heights stay 10 and 20, and no other scene, number,
> pass rule or sentence of KT-2 or KT-3 was changed in fix run 6.** The list now has
> Diff-21. KT-2 also says now what this engine is expected to do in it. No engine, this
> one or another, has been run on these scenes, and G2.7 has not run.

**Who must pass what.**
- An **outside engine** passes a kill test if **any one** point of that test's settings grid
  passes **every** part of it. One passing engine removes the differentiator (ROADMAP G2.7).
- **This engine**, when it exists, must pass at its shipped defaults (AT-13-01 to AT-13-03,
  AT-14-04). That is stricter on purpose. Added in fix run 6 (D-023, point 1 c;
  unreviewed (fix run 6)): as `MATH.md` specifies it, it is **expected to fail KT-2's run
  with 20 cubes**. KT-2 says why, under "Expected result of this engine".
- Every run records: engine and version, settings, machine, and all the measured values
  listed, pass or fail. A scene that an engine cannot build through its public API is
  recorded as "could not be built", with the reason. That is not a pass and not a fail.

**The scenes are fixed, with no varied runs.** A kill test is exactly the scenes written in
this section, for every engine. This engine's own tests add varied scenes, so that it
cannot special-case these: the ranges are in AT-09-01, AT-13-01 to AT-13-03 and AT-14-04.

**Where this section differs from D-002's text, or adds to it.** The same list is in
`docs/DECISIONS.md` D-015. Read it before you lock this file.
- Diff-1. KT-2 creep rule: "last 100 ticks no larger than the first 100" became "no larger
  than the first 100 plus 0.1 mm".
- Diff-2. KT-2: angular velocity is rounded to 0.001 rad/s (D-002 gave no unit); a settle
  check with one retry; a repeatability check; the orientation error is reported and not
  judged.
- Diff-3. KT-3: the cube is 20 kg and each grabber is limited to 400 N, at 5 Hz and
  damping ratio 1 (D-002 gave no values).
- Diff-4. KT-3 part B: the force is measured from outside, as mass times acceleration, and
  a run in which the limit is never reached is "invalid".
- Diff-5. KT-3 part C: one fixed threshold, 0.1 J, in place of "1% of its peak"; and a
  25 m/s speed guard.
- Diff-6. KT-3 part D: the 5 mm applies from tick 120 on. The impact before that is
  reported and not judged for outside engines.
- Diff-7. Outside engines get a fixed settings grid, and one grid point must pass every
  part. This engine must pass at its shipped defaults.
- Diff-8 (fix run, R1). KT-3 parts B and C: where the grabbers hold the cube (the carry
  anchors). D-002 does not say. With the first text's top corners, one or two grabbers
  could not pass part C on a correct engine.
- Diff-9 (fix run, R2 and R11). What counts as a grabber on an outside engine. Force code
  written by the tester does not.
- Diff-10 (fix run, R11). KT-3 part B has an opposing case. D-002 asks for the force limit
  "cooperating and opposing"; the first text measured the cooperating case only.
- Diff-11 (fix run, R11). KT-3 part A: both target paths are given by formulas.
- Diff-12 (fix run, R11). KT-2: when a centre is read; which settings the grid multiplies;
  what happens when an engine lacks a grid setting.
- Diff-13 (fix run 2, N10; unreviewed (fix run 2)). KT-2's scene values. D-002 says
  "stacks of 10 and 20 boxes of 0.5 m" and no more. Added here: the ground, a box with
  half extents (10, 0.5, 10) m; density 1,000 kg/m^3, so 125 kg a cube; friction 0.6;
  restitution 0; gravity 9.81 m/s^2; the cubes on one axis, not rotated, with no gap.
- Diff-14 (fix run 2, N10). KT-3 part A is judged on the cube's state, bit for bit:
  position, rotation, both velocities. D-002 says "the same state hash". An outside
  engine has no state hash that could be compared, so the cube's state is the measure
  for every engine. This engine must give the same state hash as well (AT-13-01).
- Diff-15 (fix run 2, N10). KT-2's procedure, written out where D-002 has one sentence:
  the rounding function `floor(x / q + 0.5) * q` in `f64`; a quaternion with `w < 0` is
  negated before it is rounded; the write uses the engine's "do not wake" option where
  it has one; pass rule 4 (no NaN, no infinite value); the speed of rule 3 is the linear
  speed, read after the step and before the correction; an outside engine's documented
  option for stable stacking is turned on.
- Diff-16 (fix run 2, N10). KT-3's scene values, none of which D-002 gives: friction 0.6
  and restitution 0. Part A: the ground, the script (grabbers attach at ticks 30 and
  150, release at 400, 600 ticks), the five host loops, at most 4 ticks a frame with the
  rest of a backlog dropped. Part B: no ground, the cube at rest at (0, 5, 0), a jump of
  (+3, +1, 0) m at tick 60, 180 ticks, 1 to 4 grabbers. Part C: targets at 1 m/s for 120
  ticks, the opposing patterns for 2 and 4 grabbers, the formula for the kinetic energy.
  Part D: gravity off, the wall, the 0.25 m gap, the three grabber cases, targets 2 m
  beyond, 600 ticks, the overlap read at the cube's 8 corners.
- Diff-17 (fix run 2, N10). KT-3 part D has a second pass rule: the cube's centre never
  has x > 1.0, so it never crosses the wall's face. D-002 gives the 5 mm only.
- Diff-18 (fix run 2, N10). A third outcome for outside engines: a scene that cannot be
  built through the public API is "could not be built", which is not a pass and not a
  fail. D-002 knows pass and fail.
- Diff-19 (fix run 2, N11). KT-3's spring for engines that take a stiffness and a damping
  coefficient: `k = m (2 pi f)^2` = 19,739 N/m and `c = 2 z m (2 pi f)` = 1,257 N s/m
  for each grabber, with `m` the cube's 20 kg. D-002 gives no spring values (Diff-3).
- Diff-20 (fix run 5, review 3 finding m5; unreviewed (fix run 5)). "Body settings not
  named here (linear and angular damping, speed limits) stay at the engine's defaults
  and are recorded." The sentence stands under "What counts as a grabber" in KT-3.
  D-002 says nothing about such settings. KT-2's settings grid starts from "(G0)
  defaults" and names no body setting either, so an outside engine runs both kill tests
  with its default damping. It matters: default damping can help a stack pass KT-2's
  creep rule. The sentence is as old as the first fix run; this item names it and
  changes nothing.
- Diff-21 (fix run 6, review 4 finding M1; the user's decision D-023, point 1; unreviewed
  (fix run 6)). KT-2's settle check measures each cube's centre from its **settled
  pose**, the centre at the end of tick 60 of the settle. Until fix run 5 it measured
  from where the cube started. D-002 has no settle check; Diff-2 added one, and this item
  changes its reference. The 0.05 m, the two speed limits, the 300 and 600 ticks and the
  one retry are unchanged. **Unlike Diff-13 to Diff-20 this item changes a rule.** It was
  made before any engine was run on the scene.

I read this section against D-002's tests 2 and 3 line by line in fix run 2 to make the
list. It can still have a gap: review 3 found one, Diff-20 (added in fix run 5;
unreviewed (fix run 5)). Diff-21 is not a gap that was found: it is a rule that was
changed in fix run 6 (unreviewed (fix run 6)). What you lock is this section's text, not
the list.

### KT-2. An awake stack under rounded network states (D-002 test 2)

- **Scene.** Static ground: a box with half extents (10, 0.5, 10) m whose top face is at
  y = 0. `n` cubes of side 0.5 m, density 1000 kg/m^3 (125 kg each), stacked on the y axis:
  centre of cube `i` at (0, 0.25 + 0.5 i, 0), no rotation, no gap. Friction 0.6 (static and
  kinetic the same where an engine has both), restitution 0. Gravity (0, -9.81, 0).
  `n` is 10 and 20. Sleeping is **disabled**.
- **Step.** 60 Hz ticks. Substeps and iterations come from the settings grid.
- **Settle.** 300 ticks. A cube's **settled pose** is its centre at the end of tick 60 of
  the settle: the same tick for every engine and every grid point. At the end of the 300
  ticks every cube must have linear speed below 0.01 m/s, angular speed below 0.01 rad/s,
  and its centre within 0.05 m of its settled pose. If not, the whole run is repeated
  once with 600 settle ticks; the settled pose is again the centre at the end of tick 60,
  and the three limits are read at the end of the 600 ticks. If it still does not hold,
  the result is "did not settle", which is a fail for that grid point.
  - **Changed in fix run 6** (the user's decision of 2026-12-04, D-023, point 1; review
    4, finding M1; unreviewed (fix run 6)). Until fix run 5 the centre had to be within
    0.05 m "of where it started". **Made before any outside engine has been run**: on
    2026-12-04 no engine, this one or another, had been run on this scene, and G2.7 had
    not run. Nothing else in KT-2 changed: not the 0.05 m, not the two speed limits, not
    the 300 and 600 ticks, not the one retry, not the stack heights.
  - **Why.** Soft contacts sink under load by design (`MATH.md` 8.2 and 8.4). A soft
    contact row is a spring: under a steady force `F` it rests `F k / w^2` deep, and
    `LINEAR_SLOP` deeper (`MATH.md` 8.3). In a stack the sinks add up: the top cube of
    `n` cubes ends `n^2 g / w^2 + n LINEAR_SLOP` below where it was placed, at any cube
    size and mass. That is the **static sink**. It happens once, in the first second,
    and then the stack lies still. KT-2 is about drift and falling under corrections. It
    is not about the static sink. The check as it stood counted the static sink
    against the 0.05 m, so it measured how soft the contacts are.
  - **The static sink** of the top cube, from statics, and reproduced by a model of the
    sink alone (check script V; `w = 2 pi` times the contact frequency; `MATH.md` has 30
    Hz as its default, and 60 Hz is the stiffest value of the solver comparison's list
    in `MATH.md` 8.7 and is not a default): **10 cubes: 47.6 mm at 30 Hz, 26.9 mm at
    60 Hz. 20 cubes: 150.4 mm at 30 Hz, 67.6 mm at 60 Hz.** So measured from the start
    a stack of 20 that sinks and then lies perfectly still "did not settle" at either
    value, and a stack of 10 at 30 Hz had 2.4 mm of the 50 mm left for everything
    else. Measured from the settled pose the same four stacks are within 0.9 mm
    (0.46, 0.004, 0.88 and 0.40 mm): the static sink is no longer counted.
  - **Why tick 60.** The sink has to be over, and enough ticks have to be left in which
    a drift can show. In the model of the sink alone, a stack of 20 with contacts at 30
    Hz has sunk 149.56 mm of its 150.44 mm at the end of tick 60. It has 0.88 mm left and
    moves at 0.0046 m/s, below this check's own 0.01 m/s; what is left falls to about
    0.42 of itself every 10 ticks (11.9 mm at tick 30, 0.16 mm at tick 80). At 60 Hz
    0.40 mm is left at tick 60. What is left after tick 60 still counts against the
    0.05 m: for these stacks it is under 2% of it. With the softest contact of the
    list in `MATH.md` 8.7, 20 Hz, the stack sinks 288 mm and has 10.6 mm left at tick
    60. A later tick would leave fewer ticks for a drift to show: 240 are left in the
    first try and 540 in the retry. The tick is a fixed number in this text. It is not
    read from an engine and not chosen for one.
    (Approval run, 2026-12-05; review 5, finding n2; wording only; unreviewed (approval
    run). With contacts at 20 Hz the sink is not over at tick 60. The stack is still
    sinking then: at 0.0117 m/s for 10 cubes and 0.037 m/s for 20 in review 5's model
    of the sink alone, faster than this check's own 0.01 m/s limit. The project's
    model of the sink alone gives the same two speeds. So "it happens once, in the
    first second" above holds for contacts at 30 Hz and stiffer, and not at 20 Hz.
    20 Hz is not a default. This is a known limit for Phase 9. The tick, 60, was
    approved by the user on 2026-12-05 (D-023) and is unchanged.)
  - **What the check still catches, and what it no longer does.** A stack that leans,
    creeps or falls after tick 60 is caught as before, and so is one that is still
    moving at the end. What is no longer caught: a stack that sinks deep in the first
    second and then lies still. KT-2 judges no depth. For this engine AT-09-01 limits
    the overlap of a resting stack to 10 mm. For an outside engine no kill test limits
    the static sink of a stack.
    (Approval run, 2026-12-05; review 5, finding n1; wording only; unreviewed (approval
    run). "A stack that sinks deep" names too little. The settled pose is taken at
    the end of tick 60, so the check misses any movement that ends before tick 60, in
    any direction: a stack that slides or leans in the first 60 ticks and then lies
    still is "settled", not only one that sinks deep. That comes with a reference
    taken at a fixed tick, which the user ordered (D-023, point 1 a). The rule is
    unchanged.)
  - **Expected result of this engine** (D-023, point 1 c). **The engine as `MATH.md`
    specifies it is expected to FAIL KT-2's run with 20 cubes, at this settle check, by
    tipping over.** Not by sinking: by review 4's statics and its model, a stack of 0.5 m
    cubes with contacts at 30 Hz stands up to 12 cubes, and up to 19 at 60 Hz; each
    interface is a soft hinge, and a tall stack buckles (the note in AT-09-01 says
    more). In the project's model (check script V) the 20 cubes are 5.6 m from their
    settled pose at tick 300, and the retry fails as well; with contacts at 60 Hz they
    tip more slowly (0.24 m at tick 300, 7 m at tick 600). In the same model the run
    with 10 cubes settles at the first try: 16 mm from the settled pose at tick 300,
    with 48.8 mm from the start, 1.2 mm inside the limit as it stood. Whether the 10
    cubes then pass rules 1 to 4 under corrections is not modelled. All of this is
    from models and statics; no engine exists.
    (Approval run, 2026-12-05; review 5, finding n4; wording only; unreviewed (approval
    run). The margins of the 10-cube run, 16 mm and 48.8 mm, come from one model, the
    project's. Review 5's own model of the same run gives 24.6 mm from the settled
    pose and 54.7 mm from the start, so there the rule as it stood up to fix run 5
    would have failed the run. Review 4's model gives 48.76 mm from the start. Review
    5 finds that the run settles by the rule as it stands now in all three models.
    The 1.2 mm is a property of one model and not a margin of the design.)
    **This is a known limit for Phase 9** (section 3, the paragraph at the start of
    Phase 9). It is judged as written, here and in AT-14-04, and it is not PROVISIONAL.
    **The G2.7 decision between Path A and Path B must take into account that our own
    design is expected to fail this run too:** an outside engine that fails KT-2 with
    20 cubes fails where this design is expected to fail as well, so that failure
    alone does not show that this engine would do better. G2.7 must report this
    engine's expected result next to the outside engines' results (`docs/STATUS.md`,
    "Before Phase 2").
- **Reference run.** 600 more ticks with no corrections. Record every cube's centre at every
  tick. Run it twice. If the two runs differ by more than 0.1 mm anywhere, the engine is
  recorded as "not repeatable in one process" and the comparison uses the first run.
- **Corrected run.** Same scene, same settle. Then for 600 ticks, after every `K`-th step,
  each cube's state is read, rounded and written back through the engine's public API, with
  the "do not wake" option where the API has one. `K` is 1 and 6.
- **Rounding** (done in `f64`, then stored): `round(x, q) = floor(x / q + 0.5) * q`.
  Position: q = 0.001 m per component. Rotation: if `w < 0` negate the quaternion; round
  each component with q = 0.001; normalise. Linear velocity: q = 0.001 m/s. Angular velocity:
  q = 0.001 rad/s.
- **Pass**, for all four runs (n = 10 and 20, K = 1 and 6):
  1. At every tick, every cube's centre is within **2.0 mm** of the reference run.
     A centre is read after the step, and after that tick's correction if the tick has
     one: the state a player would be shown (fix run, R11).
     Reason: rounding alone moves a centre by up to 0.866 mm (check script, section H), so
     2 mm allows about 1.1 mm of response. More than that is a visible pop.
  2. No creep: `E_last <= E_first + 0.1 mm`, where `E_first` is the largest distance in
     ticks 1 to 100 and `E_last` the largest in ticks 501 to 600.
     **Changed from D-002**, which said "no larger than". Two windows of a noisy bounded
     value differ by chance, so an exact "no larger" fails without any creep. 0.1 mm is a
     tenth of the rounding step. Strike the allowance if you want D-002's exact words.
  3. No cube is faster than **0.05 m/s** at any tick (read after the step, before the
     correction).
  4. No value is NaN or infinite.
- **Reported, not pass or fail:** the largest angle between corrected and reference
  orientation. Rounding alone gives up to 0.002 rad (check script, section H).
- **Settings grid for outside engines:** (G0) defaults; (G1) every solver count the engine
  has (substeps, velocity iterations, position iterations) at twice its default; (G2) at
  four times (fix run, R11: the first text said "iterations or substeps" and did not say
  which). If the engine documents an option for stable stacking, each point runs with it
  on, and the result names the option and links its page.
- **What it cannot show.** Passing means the engine tolerates rounded corrections on a
  stack. It says nothing about a real network.
- **Catches.** An engine that wakes or re-settles the stack at every correction (a pop:
  rule 1 or 3). Stored contact state that a state write throws away, so that the stack
  sinks a little at each correction (creep: rule 2). A correction fought by the velocity
  left from before it (rule 3). On this engine also forced sleep, because sleeping is
  disabled here.
- **Negative check** (N-oracle; added in the fix run, review finding R8). The pass rule is
  code in `tools/comparison`. Before any engine is run it is given made-up traces, built
  on a made-up reference: the stack at rest with each centre off its place by up to 0.5 mm
  per axis. It must reject the reference with one cube moved 3 mm to the side for ten
  ticks (rule 1); with one cube drifting 0.002 mm per tick (rule 2 alone: 0.2 mm in the
  first window, 1.2 mm in the last); with one cube at 0.06 m/s for one tick (rule 3); with
  one NaN (rule 4). It must accept the reference with every centre rounded to 1 mm and
  nothing else changed. If it does not, the rule's code is wrong and no result is
  recorded with it. The rule as written here does this (check script, section P).

### KT-3. Several players carrying one object (D-002 test 3)

Common to all four parts: one cube of side 0.5 m and mass 20 kg (inertia `m s^2 / 6` =
0.8333 kg m^2), friction 0.6, restitution 0. A **grabber** is one constraint that pulls a
point fixed on the cube toward a target point in the world, with its force limited to
**400 N**. Where the engine's constraint takes spring settings, they are 5 Hz and damping
ratio 1. Otherwise its defaults are used and recorded. Outside engines build the grabber
from their standard joints. 60 Hz ticks.
Sleeping is **disabled**, as in KT-2 (added after the G2.7 runs, which ran this way; D-032).

**Spring settings as a stiffness** (fix run 2, review 2 finding N11; unreviewed (fix run
2)). "Spring settings" above means a frequency and a damping ratio. Where an engine's
constraint takes a stiffness and a damping coefficient instead, they are, for each
grabber,

    k = m (2 pi f)^2   = 20 * 31.416^2    = 19,739 N/m
    c = 2 z m (2 pi f) = 2 * 20 * 31.416  =  1,257 N s/m

with `m` = 20 kg, the cube's whole mass, however many grabbers hold it. This is the
spring that this engine's grab joint has at 5 Hz and ratio 1 (`MATH.md` 11.5: stiffness
and damping against the body's mass), and the one every model of the check script used
(sections O, P and S). Only a constraint with no spring setting of either kind runs at
its defaults. Each run records which form the engine took and the values that were set.
The numbers follow from the definition. They were not chosen after a result: there is
none.

**What counts as a grabber on an outside engine** (fix run; R2 and R11). Any constraint,
joint or motor of the engine's public API that
(a) acts between one point fixed on the cube and one point fixed in the world, or on a
static or kinematic body that the test moves to the target each tick;
(b) acts on position only, with no angular part; and
(c) has a setting for its largest force, or its largest impulse per step, which is set to
400 N (or to 400 N times the step).
If an engine has several such constraints, each is a candidate. Every candidate is run on
the whole grid and every result is recorded. The engine passes KT-3 if one candidate
passes at one grid point. Force code written by the tester (forces or impulses applied
through the API each tick) is not a grabber: the test is about what the engine's own
constraints do. Body settings not named here (linear and angular damping, speed limits)
stay at the engine's defaults and are recorded. This engine's grabber is the grab joint
of `MATH.md` 11.5.

Anchor points, in the cube's own frame:
- **Top corners**, in this fixed order: T1 (0.25, 0.25, 0.25), T2 (-0.25, 0.25, -0.25),
  T3 (0.25, 0.25, -0.25), T4 (-0.25, 0.25, 0.25). Part A uses T1 and T2.
- **Carry anchors**, used by parts B and C, by number of grabbers:
  n = 1: the centre (0, 0, 0). n = 2: (0.25, 0, 0.25) and (-0.25, 0, -0.25).
  n = 3: T1, T2, T3. n = 4: T1 to T4.
- **Why the carry anchors differ for one and two grabbers** (changed in the fix run; review
  finding R1). A grabber holds a point. It does not hold the cube's rotation. A cube
  hanging from one off-centre point is a pendulum, and a cube held at two points can swing
  about the line through them. Nothing in a correct engine damps those swings, so part C's
  rule (the cube comes to rest) could not be passed by correct physics: a model of the
  first text kept 43 J with one top-corner grabber and 10 J with two, for ever (check
  script, section O). With the anchor at the centre, or with two anchors on a line through
  the centre, gravity has no lever and every motion that the targets can excite is damped
  by the grabbers. Three or four top corners hold every motion already.

- **Part A. Same inputs, same state at any host frame rate.**
  - Scene: ground as in KT-2; the cube rests on it; gravity on.
  - Inputs are a function of the tick number only: tick 30, grabber 1 attaches at T1 and its
    target rises to height 1.5 m in 60 ticks, then moves on a horizontal circle of radius
    1 m with period 2 s; tick 150, grabber 2 attaches at T2 and its target circles grabber
    1's target at 2 rad/s, 0.7 m away; tick 400, both release; run to tick 600.
  - The same, exactly (fix run, R11). The cube starts centred at (0, 0.25, 0), so T1 is at
    (0.25, 0.5, 0.25). `k` is the tick number. Target 1, from tick 30 to 400:
    `p1(k) = (0.25, 0.5 + (k - 30) / 60, 0.25)` for k from 30 to 90, and
    `p1(k) = (-0.75 + cos(a), 1.5, 0.25 + sin(a))` with `a = 2 pi (k - 90) / 120` after
    that. Target 2, from tick 150 to 400: `p2(k) = p1(k) + 0.7 (cos(b), 0, sin(b))` with
    `b = 2 (k - 150) / 60`. Target 2 does not start at its anchor; the grabber's force
    limit deals with the jump. The targets are computed in `f64`, and every host loop
    passes the same values for the same tick number.
  - Host loops: frames of 1/30 s, 1/60 s, 1/144 s, and an irregular sequence (frame length
    in ms = 2 + (x mod 49), x from `x' = (1103515245 x + 12345) mod 2^31`, start 12345,
    plus one 250 ms frame at frame 100). The loop adds frame time in whole nanoseconds
    (tick = 16,666,667 ns), runs whole ticks, at most 4 per frame, and drops the rest of a
    backlog.
  - Pass: at every tick number from 0 to 600 the cube's position, rotation and both
    velocities are bit-identical across the four loops and a fifth run that just steps 600
    times.
  - Expected to pass on any engine with a fixed step. D-002 already says so.
- **Part B. The force limit holds.**
  - Scene: no ground. The cube starts at rest at (0, 5, 0), gravity on, held by `n` grabbers
    at the carry anchors, whose targets are their anchors' starting points. At tick 60 every target jumps by
    (+3, +1, 0) m. Run to tick 180. `n` = 1, 2, 3, 4.
  - Measured from outside: `F(t) = m * |(v(t+1) - v(t)) / tick - g|`, the total grab force
    averaged over one tick.
  - Pass: `max F <= 1.01 * n * 400 N`. The 1% is D-002's.
  - Validity: `max F >= 0.90 * n * 400 N`. Otherwise the limit was never reached and the
    result is "invalid", not "pass". (A 5 Hz spring 3 m from its target asks for about
    60 kN on 20 kg, so the limit is reached.)
  - **Opposing case** (fix run, R11). Two grabbers at the carry anchors, start as above.
    At tick 60 target 1 jumps by (+3, 0, 0) m and target 2 by (-3, 0, 0) m. At tick 180
    grabber 2 is removed. Run to tick 240. `F(t)` is measured as above for ticks 180 to
    239. Pass: `max F <= 1.01 * 400 N`. Validity: `max F >= 0.90 * 400 N`.
    Reason: while two grabbers pull against each other their forces cancel, and nothing
    measured from outside shows them. The tick after one lets go shows what the other was
    applying. In the check script (section O) a grabber whose limit is 10% too high stays
    under the total-force rule while both pull, and shows 1.10 times the limit after the
    release; a correct one shows 1.00. Where an engine reports a joint force, it is
    recorded for ticks 60 to 179 as well, and is not part of the pass rule.
- **Part C. No energy blow-up, cooperating and opposing.**
  - Start as part B: held at rest for 60 ticks.
  - Cooperating, n = 1 to 4: every target moves +x at 1 m/s for 120 ticks, then stops.
  - Opposing, n = 2: target 1 moves toward +x and target 2 toward -x, at 1 m/s each, for 60
    ticks, then both stop. Opposing, n = 4: targets 1 and 2 as before, and at the same time
    target 3 moves toward -z and target 4 toward +z at 1 m/s.
    (No anchor lies on its pull line, so the pulls also twist the cube. That is intended.)
  - `KE = m |v|^2 / 2 + (m s^2 / 6) |w|^2 / 2`. Let `T` be the tick the targets stop.
  - Pass: `KE < 0.1 J` at every tick from `T + 120` to `T + 720`, and the cube's speed never
    exceeds 25 m/s at any tick. 0.1 J is 1% of the 10 J the cube has at 1 m/s, which is
    D-002's "1% of its peak" for the cooperating case, used as one fixed number so the
    opposing cases (where the cube hardly moves) are judged the same way. 25 m/s: four
    grabbers at 400 N cannot take 20 kg past `sqrt(2 * 80 * 3)` = 21.9 m/s within 3 m.
  - That a correct engine can pass was checked with a model of the scene, not with an
    engine (check script, section O: a rigid cube and force-limited spring-dampers,
    integrated in double precision). With the carry anchors its kinetic energy is under
    0.1 J from tick T + 10 on in the cooperating cases and from T + 40 on in the opposing
    ones. The rule and its numbers (0.1 J, T + 120 to T + 720, 25 m/s) are the first
    text's. Only the anchors changed.
- **Part D. Pressed into a wall at maximum force.**
  - Scene: gravity off. Static wall: a box with half extents (0.1, 2, 2) m centred at
    (1.1, 0, 0), so its near face is the plane x = 1.0. The cube starts at rest centred at
    (0.5, 0, 0), no rotation: a 0.25 m gap.
  - Three cases: one grabber at the cube's centre; one grabber at (-0.25, 0.25, 0.25); four
    grabbers at (-0.25, +-0.25, +-0.25). Each target is its anchor's starting point moved by
    (+2, 0, 0): behind the wall, so the grabber pulls at its limit for the whole run.
    600 ticks.
  - Measured by the independent checker at every tick: `overlap = max(0, max over the
    cube's 8 corners of (x - 1.0))`.
  - Pass: `overlap <= 5 mm` at every tick from 120 on, and the cube's centre never has
    x > 1.0. The 5 mm is D-002's.
  - Reported, not pass or fail: the largest overlap in ticks 0 to 119 (the impact; the cube
    arrives at 3.2 m/s with one grabber and 6.3 m/s with four, check script section I).
- **Settings grid for outside engines:** every solver count, as in KT-2 (default, x2, x4);
  allowed penetration or contact slop (default, 1 mm); continuous collision (off, on).
  Twelve points. **One** point must pass A, B, C and D together. If an engine has no such
  setting, the grid has only the points that exist for it, and the missing setting is
  recorded (fix run, R11).
- **Catches.** Part A: a step that depends on the frame length. Part B: a grab that is a
  position snap or a spring with no limit, or a limit applied to each axis on its own.
  Part C: grabbers that feed energy into the body when they pull against each other.
  Part D: a grab that drives the body into geometry.
- **Negative check** (N-oracle; added in the fix run, review finding R8). The pass rules
  are code in `tools/comparison`. Before any engine is run they are given traces that
  must be rejected. Part A: two runs that differ in one bit at one tick. Part B: the scene
  model of the check script with no force limit, and with the limit applied per axis
  (section P: 90 times and 1.414 times the limit); in the opposing case, the model with a
  limit 10% too high (section O: 1.10 after the release). Part C: the model with the first
  text's anchors (43 J and 10 J) and the model whose limited force does not point at the
  target (459 J; section O). Part D: a trace that rests 6 mm inside the wall, and one
  whose centre crosses the plane x = 1.0. They must accept the model with the carry
  anchors in parts B and C (section O). If they do not, the rules' code is wrong and no
  result is recorded with it.

## 3. Tests by phase

Phases 0 to 2 have no engine tests. Their gate items are in section 4.

### Phase 3. Math, mass, bodies, integration, state

**AT-03-01. Free fall matches the integrator** (G3.3)
- Setup: one dynamic sphere, no contacts, damping 0, gravity (0, -g, 0).
- Step and platforms: ticks 1/30, 1/60, 1/120 and 1/240 with the default substeps; all four.
- Ranges: g 1 to 20; v0 -10 to 10 m/s; y0 -10 to 10 m; total time up to 4 s.
- Expected: after every tick, `y_N = y0 + v0 N h - g h^2 N (N+1) / 2` with `N` and `h`
  counting substeps (`MATH.md` 3.1; check script section A). `h` is the `f32` value the
  engine steps with. Said another way: the body is `g h t / 2` below the parabola
  `y0 + v0 t - g t^2 / 2`, so that gap halves when `h` halves. Explicit Euler is above
  the parabola by the same amount, so it differs from the formula by `g h^2 N`.
- Tolerance: `(N + 1) ulp(Ymax) + h N^2 ulp(Vmax)`, where `Ymax` and `Vmax` are the largest
  sizes on the path up to step `N`. Reason: one rounding per addition, worst case.
  **Where the test can tell the two integrators apart (fix run, review finding R18;
  unreviewed).** The bound grows faster than the difference to explicit Euler. At the end
  of a long run with a fine step it is the larger of the two: tick 1/240, 4 s, g = 20:
  bound 0.1465 m, difference 0.0833 m. A comparison at the end of the run alone catches
  nothing there. So the comparison is made after every tick, and a case is called
  **resolving** if after some tick `g h^2 N` is more than twice the bound at that `N`.
  Check script A, 2,000 cases per tick rate over these ranges: looking only at the end of
  the run, 100%, 100%, 94.0% and 41.5% of the cases resolve at ticks 1/30, 1/60, 1/120 and
  1/240; looking after every tick, 100%, 100%, 100% and 99.0%. Every seed must hold at
  least 100 resolving cases at every tick rate; the generator draws more cases until it
  does. The claims about explicit Euler below are made for resolving cases only. The
  bound itself is unchanged.
- Catches: in resolving cases: explicit Euler, and position updated before velocity (the
  same thing). In every case: hidden damping and a hard-coded 1/60, once their effect is
  larger than the bound.
- Negative check: N-oracle with an explicit-Euler model: it must be rejected in every
  resolving case. N-mutation: swap the two updates.

**AT-03-02. Mass properties** (G3.2)
- Setup: sphere, box, capsule, convex hull, compound of 2 to 6 children.
- Step and platforms: no stepping (values at creation); all four.
- Ranges: sizes 0.02 to 5 m; aspect ratios up to 50; density 100 to 5000; hulls of 4 to 64
  random points, rotated and moved up to 100 m from the origin; compound children overlap
  nowhere.
- Expected: sphere `2/5 m r^2`; box `m (b^2 + c^2) / 12`; capsule formulas of `MATH.md` 4.2;
  hull and compound against the support folder's own signed-tetrahedron integration in
  `f64`, plus a seeded point-sampling check (1e6 points) as a second, cruder oracle.
  After `destroy_shape` a body has the mass properties of the shapes that are left. A
  shape attached to or removed from a moving body leaves its origin, its rotation and its
  angular velocity as they were, and the velocity of the new centre of mass is
  `v + w x (x_com_new - x_com_old)` (`ARCHITECTURE.md` 6).
- Tolerance: mass, centre and principal moments within 1e-4 relative of the `f64` oracle
  (`f32` input vertices; about 200 terms); within 1% of the sampling oracle (its own noise).
  Principal axes compared only when the moments differ by more than 1%. [PROPOSED] After a
  shape is attached or removed: the velocity within 8 ulp of the largest term, the origin
  within 3 ulp of the largest position involved.
- Catches: scalar inertia, a diagonal tensor in a non-principal frame, missing parallel-axis
  shift, wrong winding, a `destroy_shape` that does nothing.
- Negative check: N-oracle with the bounding-box tensor for a hull; a mesh with inward
  winding must be refused with an error, not accepted with negative mass.

**AT-03-03. Deterministic math module against an oracle** (G3.1)
- Setup: the functions `sin, cos, sin_cos, tan, asin, acos, atan, atan2, exp, ln, sqrt`, the
  engine's own `min, max, clamp`, and the quaternion and matrix helpers, called directly.
- Step and platforms: no stepping; all four.
- Ranges: 1e5 seeded inputs per function over its whole domain (measured at every finite
  `f32` at which the function has a real value; at an infinity the result is exact and
  AT-03-09 compares it; `DETERMINISM.md` 4 has the list), plus the special points
  (0, -0, the ends of the domain, multiples of pi/2, subnormals).
- Expected: the correctly rounded value, computed in the support folder with `f64` and
  rounded to `f32`. Also: rotating a vector by `q` gives `R(q) v`; `q` and `-q` give the
  same rotation; a rotation about a non-principal axis moves a body point at `w x r`
  (`MATH.md` 2.3; check script section B).
- Tolerance: at most 2 ulp from the true value and from the true value rounded to `f32` (the
  first implies the second). `sqrt`: 0 ulp from the root rounded to `f32` (IEEE).
  `min, max, clamp`: exact, with the fixed
  rule for zeros (`DETERMINISM.md` rule 9). Quaternion products: 4 ulp of the largest term.
  Reason: 2 ulp is what a short polynomial in `f32` can keep without extended precision.
- Catches: body-frame and world-frame conventions mixed up; a `sqrt` that is not the
  language's. Std math called directly is caught by AT-03-09 and by the lint (G2.4), not
  here: an accurate platform library passes this test.
- Negative check: N-oracle with the right-multiplied quaternion derivative.

**AT-03-04. Intermediate-axis flip** (G3.4)
- Setup: one free body, no gravity, principal inertias `I1 < I2 < I3`, spun about axis 2.
  Its principal axes are turned against its body frame by a random rotation (the shape is
  attached with a rotated local pose), so `q_p` is not the identity (fix run, R9).
- Step and platforms: ticks 1/60, 1/120 and 1/240 with one substep; all four.
- Ranges: `I2/I1` and `I3/I2` 1.3 to 2.5; spin 2 to 10 rad/s; starting spin on the other two
  axes 10% to 30% of it; random body orientation. The perturbation is 10% or more because
  the interval grows like the logarithm of one over the perturbation, so smaller ones
  magnify any error without limit.
- Expected: the middle-axis angular velocity changes sign. The time between sign changes is
  the closed form of `MATH.md` 3.4 (an elliptic integral, checked against RK4 to 3e-12 in
  the check script, section C).
- Tolerance: [PROPOSED] 2% at 60 Hz, 1% at 120 Hz, 0.5% at 240 Hz, over the first four
  intervals. Reason: a timing error of 2% of a 1.5 to 4 s flip is under 0.1 s. The Python
  model of the proposed rule gives at most 0.46%, 0.11% and 0.023%.
- Catches: no gyroscopic term (no flip at all), scalar inertia, wrong frame.
- Negative check: N-oracle with a constant-angular-velocity model (0 flips).

**AT-03-05. Free rotation keeps energy and angular momentum** (G3.4)
- Setup: as AT-03-04, plus symmetric tops and spheres.
- Step and platforms: as AT-03-04.
- Ranges: as AT-03-04; each case runs 4.2 flip intervals, or 10 s where there is no flip.
- Expected: rotational energy `w . I w / 2` and the world angular momentum vector constant
  (no torque acts: a conservation law, not a model result).
- Tolerance: [PROPOSED] energy within 0.5% of its start at every tick; momentum size within
  0.1%; momentum direction within 0.1 degree. Reason: the proposed rule keeps the momentum
  vector exactly (rounding only) and its energy error is bounded, not growing. The model
  gives 0.093% and 8e-14. The limits leave room for `f32` over about 2,500 steps.
- Catches: explicit integration of the gyroscopic term (energy doubles in 15 s in the
  model); the implicit rule (loses up to 56% of the energy in this range in the model);
  an update that turns the body about its body axes when its principal axes are tilted
  (the momentum's direction moves by up to 140 degrees in the model).
- Negative check: N-oracle with the explicit-Euler model, with the implicit model, and
  with the first text's update for tilted principal axes (fix run, R9). All three must be
  rejected.
- **If the implicit rule is chosen after all** (`MATH.md` 3.3 says what would cause that),
  this test cannot pass, and its limits have to be set again by you before Phase 3's plan.

**AT-03-06. Orientation update accuracy** (G3.1, G3.3; found missing)
- Setup: a sphere and a body with equal inertias, constant angular velocity, no torque.
- Step and platforms: `h` from 1/60 to 1/480; all four.
- Ranges: |w| 0.1 to 50 rad/s, any axis; 1 s.
- Expected: the rotation `exp(w t)`; the stored quaternion has length 1.
- Tolerance: angle error at most `(w h)^2 / 10` of the angle turned, plus 1e-4 rad; length
  within 1e-6. Reason: a body with three equal moments takes one rational turn per step,
  `2 atan(a/2)` for an intended `a` (`MATH.md` 3.3); the model gives `(w h)^2 / 12` about
  every axis.
- Catches: a quaternion that is not kept at length 1; an angle wrong by a factor (a lost
  1/2); a turn about a body axis in place of `w`. It does **not** catch a first-order
  update with normalisation: that turns the same angle as the rule (check script B and C;
  fix run, R14). Nothing in this file asks for the exact exponential.
- Negative check: N-oracle with a first-order update that is not normalised (the length
  rule rejects it: the length reaches 122 after 1 s at 50 rad/s in the model) and with a
  turn of half the angle (the angle rule rejects it). The first text's check, "remove the
  normalisation", could not fail this test: the rule's turn has length 1 by construction.

**AT-03-07. Fixed-step accumulator** (G3.5)
- Setup: 50 bodies in free flight with scripted forces indexed by tick number.
- Step and platforms: 60 Hz ticks driven by five host loops; all four.
- Ranges: the host loops of KT-3 part A (1/30 s, 1/60 s, 1/144 s, the irregular sequence,
  and plain stepping); 3 seeds for the forces.
- Expected: the state hash at every tick number is identical across all loops. A backlog
  beyond 4 ticks per frame is dropped: later frames run fewer ticks, never different ones.
- Tolerance: none. Bit equality. Reason: the tick is fixed, so nothing may depend on the
  frame length.
- Catches: `dt` taken from the frame time, frame-rate dependent substeps.
- Negative check: N-oracle: a variable-`dt` loop in the support folder must give different
  hashes.

**AT-03-08. State hash and first snapshot** (G3.6, E4)
- Setup: random worlds with forces, sleeping flags and changed properties.
- Step and platforms: defaults (section 1); all four.
- Ranges: 1 to 200 bodies; save tick T up to 300; K from 1 to 300 ticks after it.
  Cases of the part that Phase 4 adds (the enlarged boxes in the image): 2 scenes for each
  seed, of 10 and of 100 shapes, 60 ticks with commands between them. That is fewer than
  the 100 of section 1, because the case there is a changed image and not a scene: about
  400 changed images for each seed.
- Expected: save at tick T, run K ticks, hash; restore, replay the same inputs, hash; equal.
  The same through the portable image and the in-process snapshot. The same when a force
  and a torque were applied before the save and have not acted yet. The image has the byte
  layout of `SNAPSHOT.md` 4. Hash coverage: for
  every field of the state listed in `NETCODE.md` 3, changing only that field changes the
  hash (a changed link, count, asset reference or type bit may be refused by the loader
  instead; a static body made kinematic may not). The list of fields is read from the
  snapshot schema, so a new field without hash coverage fails the test.
- Tolerance: none. Reason: restore must give the same bits, or replay diverges.
- Catches: state left out of the snapshot or the hash; raw memory hashed with padding.
- Negative check: N-mutation: drop one field from the snapshot writer.

**AT-03-09. One deterministic math module; same hashes everywhere** (G3.7, E5)
- Setup: the scenes of AT-03-01, 04, 05 and 08 run for 600 ticks, and every function of the
  math module over the seeded inputs of AT-03-03 and over NaNs, the infinities and inputs
  outside its domain, one hash line for each; each platform writes its
  hashes to a file; a CI job compares the files.
- Step and platforms: 60 Hz; all four, each in debug and in release.
- Ranges: those of the named tests, 3 seeds each.
  Cases in Phase 4: the 5 scenes of AT-04-01 for each seed, 300 ticks, each run twice.
  Fewer than the 100 of section 1, because the two runs are compared after every tick:
  1,500 comparisons for each seed.
- Expected: identical on all four platforms, and identical between debug and release
  builds. Missing platforms are listed by name in the job's output. Outside its domain (a
  NaN argument, or an input with no defined result) every function of the math module
  returns the one NaN with the bits `0x7FC00000`. At an infinity, and for `ln` at zero, it
  returns the exact result that IEEE 754 or the mathematical limit gives, where there is
  one (`DETERMINISM.md` 4). The test compares the bits of both. wasm32 is built in CI and
  not run there until a test runner for it exists; it is listed by name.
- Tolerance: none. Reason: this is the determinism claim itself. Hashes are compared run
  against run and never against a stored value.
- Catches: std math (through the comparison between platforms; on one computer it is the
  lint of G2.4 that refuses it), fused multiply-add, platform differences.
- Negative check: N-mutation: call `f32::sin` once (the lint must also refuse it: G2.4).

**AT-03-10. No heap allocation in `World::step()`** (E6)
- Setup: a counting global allocator in the test binary; 10 warm-up ticks, then 1,000
  measured. The warm-up ticks are counted too and held to the same zero, the first step of
  a world included: a world is ready when it is created. Between steps bodies are created
  and destroyed, so that their number rises to the world's capacity, falls and rises again.
- Step and platforms: defaults; the three native platforms (wasm32 has its own allocator
  and is counted the same way where the test harness allows; otherwise listed as not run).
- Ranges: worlds from every scene of this phase. Each later phase adds its scenes.
  Cases in Phase 4: the 5 scenes of AT-04-01 for each seed. Fewer than the 100 of section
  1, because every step is counted on its own: 1,010 in each scene, 5,050 for each seed.
- Expected: 0 allocations, 0 frees, 0 reallocations inside `step`.
- Tolerance: none. Reason: the requirement is zero (BRIEF section 8).
- Catches: a hidden `Vec` growth, also of a buffer that is made by the first step, that
  grows only when the number of bodies does, or that sits behind a lazy static.
- Negative check: N-oracle: a step wrapper that allocates once must be counted.

**AT-03-11. Forces and impulses** (G3.1)
- Setup: one free body, no contacts; gravity on only for the gravity-scale case.
- Step and platforms: defaults; all four.
- Ranges: mass 0.01 to 1e4 kg; any inertia from AT-03-02; impulse at a random point;
  gravity scale -2 to 2; `N` from 1 to 8 substeps.
- Expected: `dv = P / m`, `dw = I_world^-1 (r x P)`; a force `F` for `N` steps gives
  `v0 + N h F / m`; gravity scale `s` gives `g s` (Newton's second law for a rigid body).
  A force, a torque or an impulse on a sleeping dynamic body clears its sleep flag and acts
  as on the same body awake. On a static or a kinematic body, and on a disabled body of any
  type, each is ignored and returns `Ok` (D-034, D-035, D-036).
  A force `F` at a point and a torque `T`, both in world axes, change the angular momentum
  about the centre of mass by `N h (r x F + T)` over a tick of `N` substeps, `r` from the
  centre of mass to the point at the time of the call (Euler's law for a rigid body). A
  force or a torque is cleared at the end of its tick on every body, simulated or not.
  `set_body_state` wakes a body as its mode says (`MATH.md` 12).
- Tolerance: 8 ulp of the largest term. Reason: a handful of multiplications and one
  matrix product per result. [PROPOSED] For the angular momentum over a tick: 8 ulp of the
  largest term and 5 more for each substep. Reason: every substep stores the orientation
  and the angular velocity as `f32` again.
- Catches: local and world inertia mixed up, impulse applied at the centre only, a force
  at a point with no `r x F`, a torque applied in the wrong frame.
- Negative check: N-oracle with `dw = (r x P) / I_scalar`.

**AT-03-12. Bad numbers are refused** (BC-16; found missing)
- Setup: a world from AT-03-08; every public setter and create call.
- Step and platforms: defaults; all four.
- Ranges: each argument in turn set to NaN, +infinity, -infinity and its out-of-range
  values (negative mass, zero quaternion, negative friction, `mu_k > mu_s`, restitution
  outside 0 to 1, a hull with fewer than 4 points, with no volume or with more than 64
  corners (counted on the corners of the hull, whatever the number of points given), a
  capacity above the format's limit).
- Expected: an error code; state unchanged; hash unchanged. A world forced into a
  non-finite state (a test-only snapshot image with a huge velocity and gravity scale on a
  body at the origin, `linear_velocity.y = -f32::MAX` and `gravity_scale = f32::MAX`, loaded
  through the normal loader) reports `NonFinite` on the next step, at 30, 60, 120 and
  240 Hz with the default substep count and with 1, 2, 4 and 8, and refuses further steps
  until restored. No NaN ever reaches the hash.
- Tolerance: none. Reason: an invalid value is either refused or it is not.
- Catches: a NaN stored silently; a setter that validates after it has written.
- Negative check: N-mutation: remove the validation from one setter; the test must fail
  for that setter.

**AT-03-13. Damping is what the document says** (found missing; BRIEF rule 10.2)
- Setup: one free body, no gravity, no contacts.
- Step and platforms: defaults; all four.
- Ranges: damping `c` 0 to 10 per second; v0 0.1 to 10 m/s; up to 600 steps.
- Expected: default damping is 0 (AT-03-01 and AT-03-05 already fail if it is not). With
  `c` set: `v_N = v0 / (1 + h c)^N` (`MATH.md` 3.5).
- Tolerance: 8 ulp of `v0` per step taken. Reason: one division per step.
- Catches: hidden damping; a different damping formula from the documented one.
- Negative check: N-oracle with `v0 (1 - h c)^N` must be rejected for `c h >= 0.01`.

**AT-03-14. Kinematic motion** (found missing by the Phase 3 gate review, m1)
- Setup: a kinematic body with a linear and an angular velocity, a gravity scale and a
  damping; a static body and a dynamic body in the same world; gravity on.
- Step and platforms: 60 and 120 Hz; all four.
- Ranges: speed 1 to 20 m/s; g 1 to 20 m/s^2; 0.25 to 4 s; start within 10 m of the
  origin; damping 0.1 to 2 per second; gravity scale 0.5 to 2; angular speed 0 to
  10 rad/s. 100 cases for each seed, each at both rates.
- Expected: after every tick the kinematic body is at `x0 + v t`, and its velocities are
  the ones it was given, bit for bit. Its orientation is within AT-03-06's limits. The
  static body does not move.
- Tolerance: `(N + 1) ulp(Xmax)` after `N` substeps. Reason: AT-03-01's bound without
  its velocity term; a kinematic body's velocity is never written, so what is left is
  one rounding of the position in every substep.
- Catches: gravity or damping acting on a kinematic body; a velocity that the step
  rewrites; a static body that drifts.
- Negative check: N-oracle with gravity on the kinematic body, and one with its
  damping, must each be rejected in every case.

**AT-03-15. Sums of products are rounded once** (found missing, m2; D-033, point 10)
- Setup: `Vec3::dot`, `Vec3::cross`, `Vec3::length`, `Mat3 * Vec3`, `Quat * Quat`, with
  inputs that are whole numbers of at most 13 bits times a power of two.
- Step and platforms: no stepping; all four.
- Ranges: 2,000 cases for each helper and seed; cases whose large products cancel, and
  cases with no plan.
- Expected: the exact value of the sum of products, rounded once to `f32`.
- Tolerance: none. Reason: every product and every sum of the inputs is exact in `f64`.
- Catches: a helper that sums its products in `f32`.
- Negative check: N-oracle with every product and sum in `f32` must give another result
  in at least a quarter of the cancelling cases.
- Not covered: `Quat::rotate` and `Quat::to_mat3`, which are not one sum of products of
  their inputs; AT-03-03 holds them to its own bound.

**AT-03-16. The free lists are stacks** (found missing, m3; `ARCHITECTURE.md` 3)
- Setup: a world with room for 24 bodies and shapes; bodies with one shape or none are
  created and destroyed in a random order; the world is saved and restored twice on the
  way.
- Step and platforms: defaults; all four.
- Ranges: one history for each seed, of 600 creates and destroys. Fewer than the 100 of
  section 1, because the case is one create or destroy, judged by itself; what can be
  wrong in a free list needs a long history and not many short ones.
- Expected: every handle has the index and the generation of a model of
  `ARCHITECTURE.md` 3: destroying pushes the index, creating pops the last one pushed or
  takes the next unused index; generation 0 is never issued; a restore brings the lists
  back.
- Tolerance: none. Reason: handles are whole numbers.
- Catches: a free list used first in, first out; a lowest-free-index rule; a generation
  that is not bumped; a free list that a restore does not bring back.
- Negative check: N-oracle: a first-in-first-out model must disagree at some step.

**AT-03-17. The rules of D-039** (found missing by the Phase 3 gate review)
- Setup: small worlds; 100 cases for each rule and seed.
- Step and platforms: defaults; all four.
- Ranges: random bodies, shapes, forces and assets.
- Expected: (1) a rollback restore removes the assets registered after the save, and
  the state hash is the hash at the save. (2) A force, a torque or an impulse on a
  dynamic, enabled body with no mass returns `Unsupported`; nothing is stored and the
  body is not woken; a number that is not finite is refused first. (3) `create_shape`
  with a hull whose asset is not registered returns `AssetMissing` and changes nothing.
  (4) The loader refuses a force or a torque sum on a static or a kinematic body with
  `BadImage` at the field.
- Tolerance: none. Reason: refused means unchanged, bit for bit.
- Catches: a restore that keeps a later asset; a push that reports success on a body
  that cannot take it; a shape stored with an asset slot that does not exist; a loader
  that takes a force on a body that takes none.
- Negative check: N-oracle, for each rule: the same call in the valid case next to it
  (the asset registered, the body with a shape, the same field of a dynamic body) must
  succeed and change the image.

### Phase 4. Broad-phase, queries, viewer

**AT-04-01. Pairs equal brute force** (G4.1)
- Setup: moving shapes of mixed kinds, kinematic bodies among them; bodies teleported,
  created and removed during the run; 300 ticks.
- Step and platforms: defaults; all four.
- Ranges: 10 to 2,000 shapes; sizes from 0.01 to 100 m in one scene (ratio 1e4); kinematic
  bodies at up to 20 m/s.
  Cases: 5 scenes for each seed, the first of 10 and the second of 2,000 shapes, and one
  scene built by hand at 60 and 120 Hz (260 ticks). Fewer than the 100 of section 1,
  because the case is a tick and not a scene: the pair list of every tick is compared, so
  1,500 lists for each seed; and the oracle tests every pair of up to 2,000 shapes at
  every tick, so 100 scenes would cost twenty times as much for more of the same. For each
  seed the scenes must hold pairs of two shapes of which one is at least 1,000 times as
  large as the other, pairs that only `SPECULATIVE_MARGIN` gives and pairs that only a
  motion box gives.
- Expected: at every tick the engine's pair list, as a set, contains every pair whose
  reach boxes overlap (the exact AABBs grown by `SPECULATIVE_MARGIN`; brute-force oracle),
  and every pair that a moving kinematic shape's motion box makes with a reach box
  (`MATH.md` 5.3). It contains nothing else than pairs whose enlarged AABBs overlap or
  that a motion box gives.
- Tolerance: none. Reason: it is a comparison of sets.
- Catches: a missed pair after a fast move, a stale enlarged box, a tree that loses
  leaves, a pair inside the contact margin that is not reported, a fast kinematic body
  whose pairs come a tick late.
- Negative check: N-mutation: skip the refit of moved shapes. N-mutation: enlarge the
  tight box where the reach box is asked for; two shapes 15 mm apart must then be missing
  from the list in some tick. (The second expectation, the kinematic one and this
  mutation were added in the fix run with review finding R3; unreviewed.)

**AT-04-02. Pair order is deterministic** (G4.2)
- Setup: the scenes of AT-04-01.
- Step and platforms: defaults; all four.
- Ranges: restore tick and rebuild tick random in 1 to 300; 3 seeds.
  Cases: the 5 scenes of AT-04-01 for each seed, each with its own two ticks. Fewer than
  the 100 of section 1, because a scene is run four times for up to 600 ticks (without a
  break, after each kind of snapshot, after the rebuild) and compared after every tick.
- Expected: the list is in ascending key order (`MATH.md` 5.3) at every tick. Restore at
  tick T (both snapshot kinds) and continue: the lists and hashes equal the uninterrupted
  run. Rebuild the tree from scratch at a random tick (a public `rebuild_broadphase()`
  call; this part was found missing): hashes for the next 300 ticks do not change.
- Tolerance: none. Reason: order is part of the determinism rule.
- Catches: results that depend on tree history or insertion order.
- Negative check: N-mutation: emit pairs in tree order (skip the sort); the rebuild part
  must fail.

**AT-04-03. Ray and overlap queries equal brute force** (G4.3)
- Setup: the scenes of AT-04-01, queried between ticks.
- Step and platforms: defaults; all four.
- Ranges: 1e4 random rays and 1e4 random query boxes and spheres per scene; from Phase 6
  also 1e4 random query capsules and hulls (their oracle: the distance and overlap checkers).
  Cases: the 5 scenes of AT-04-01 for each seed, queried at 20 moments of their 300 ticks.
  Fewer than the 100 of section 1, because the case is a query and not a scene: 50,000
  rays and 50,000 volumes for each seed, each against every shape.
- Expected: the same hit shape and distance as a brute-force test of every shape; the same
  set for overlap queries; results in the documented order (distance, then shape index).
  The normal of a hit is the shape's outward surface normal at the hit point; at an edge
  or a corner, that of any face that meets there; for a ray that starts inside the shape,
  the direction against the ray (AT-04-06).
- Tolerance: distance within 1e-4 relative + 1e-5 m. Reason: the engine works in `f32` and
  the oracle in `f64`. A shape whose surface the ray or the volume only touches, within
  that tolerance of the shape's size, may be reported or not. Normal: the length of the
  difference of the two unit vectors is within 1e-3; on a surface of radius `r` within
  1e-3 + `e / r`, where `e` is the distance the hit point may be off. Reason: 1e-3 is the
  engine's own rule for a unit vector, an `f32` normal is a thousand times better, and the
  normal of a round surface turns by `e / r` over the distance `e`.
- Catches: early exit that skips the nearest hit; order from tree layout; a normal that is
  always the direction against the ray, points inwards or is not turned with the body.
- Negative check: N-oracle: a query that returns the first hit it finds must be rejected.
  N-oracle: so must a normal that is always the direction against the ray, one that points
  inwards, one that is not turned with the body, and one from the middle of the shape.

**AT-04-04. Body, shape and pair capacity** (G4.5)
- Setup: a world with small capacities.
- Step and platforms: defaults; all four.
- Ranges: body capacity 16 to 4,096, shape capacity 16 to 8,192 and pair capacity 16 to
  65,536; 3 seeds, and 100 cases of each capacity for each seed. For pairs, as many cases
  again in which the last body adds many pairs at once, so that the number needed is more
  than the capacity plus one.
- Expected: creating one body past the capacity returns `CapacityExceeded` and changes
  nothing. With the pair buffer one short, the step returns `CapacityExceeded` with the
  kind and the number needed; the state hash is unchanged; after `reserve` with that
  number the same step succeeds and equals a run that had the larger capacity from the
  start. Added in the fix run for review finding R20 (unreviewed): adding one shape past
  the shape capacity returns `CapacityExceeded` with the kind and the number needed, the
  body it was meant for keeps exactly the shapes it had, and the state hash is unchanged.
  A `WorldConfig`, or a `reserve`, that asks for more than 2^24 bodies, more than 2^24
  shapes or more than 2^24 pairs returns `InvalidArgument`, allocates nothing and changes
  nothing (`ARCHITECTURE.md` 8: no `reserve` can ever meet such a request).
- Tolerance: none. Reason: refused means unchanged, bit for bit.
- Catches: silent dropping; a partial step; a body left with half of its shapes; an index
  that wraps at 24 bits.
- Negative check: N-mutation: truncate the pair list instead of refusing. N-mutation:
  return success for the shape past the capacity without storing it. N-oracle: "the
  capacity plus one" must be the wrong number in every case with many pairs at once.

**AT-04-05. The world bound** (D-034; found missing)
- Setup: bodies of the three types at, inside and outside the working range of
  `ARCHITECTURE.md` 4.2; bodies that leave it during a run; images of such worlds, and
  images whose positions were changed; a broad-phase scene with bodies far outside.
- Step and platforms: 60 and 120 Hz; all four.
- Ranges: positions on each face of the cube of 4,000 m, and outside it from the first
  `f32` beyond 4,000 m to `f32::MAX`, on each axis and side; leaving speeds up to
  1e30 m/s; a centre of mass 1 to 10 m from the body's origin, with the two on different
  sides of a face. 100 cases for each seed. The broad-phase scene is one, built by hand,
  at both rates, compared at each of its 120 ticks and not once for each seed: what
  matters there is how far a body is, and the scene has one at 100 km, one at 1,000 km and
  one at 1e30 m.
- Expected: a position is inside if every coordinate of the body's stored position, its
  centre of mass, is within 4,000 m of zero, 4,000 m included; where the body's origin is
  does not matter. `create_body` and `set_body_state` refuse a position outside with
  `InvalidArgument` and change nothing. A body that leaves during a step moves on by
  the rules of `MATH.md` 3: it is not stopped, clamped, put to sleep or disabled. The
  step succeeds, and `StepReport` counts, after every tick, the bodies in use, enabled
  or not, whose position is outside. **The loader accepts every image the engine
  writes** and has no bound: it takes a body outside as it is, and the loaded world
  counts it like the step does (`World::out_of_range_bodies`). It refuses a position
  that is not finite with `BadImage` at the field. With bodies far outside, the pair
  list is still the brute-force finder's (AT-04-01). The check for a state that is not
  finite comes first (AT-03-12).
- Tolerance: none for the answers of the commands and the loader, and none for the
  pairs. For the positions of the leaving bodies: AT-03-01's bound. For the count: it
  may differ from the formula's only for a body that is within that bound of a face,
  and it always equals the number of stored positions that are outside.
- Catches: no bound; a bound that is a ball; a bound without its own edge; a bound or a
  count on the body's origin; a body stopped or clamped at the bound; a count that leaves
  out kinematic or disabled bodies or that is kept from tick to tick and not corrected; a
  loader that refuses a world the engine saved, or takes it and does not count; a
  broad-phase that fails when one body is far away.
- Negative check: N-oracle: the same calls with the coordinate on the face must be
  taken and store the position bit for bit. N-oracle: models that clamp, stop, count
  nothing, count the face, count the leaving tick only, skip kinematic bodies or count
  by distance must each be rejected.

**AT-04-06. Query arguments** (G4.3, G4.5; found missing in the Phase 4 plan run)
- Setup: a row of five bodies 10 m apart: a static box, a kinematic sphere, a dynamic
  sphere, a sleeping dynamic sphere and a disabled one.
- Step and platforms: no stepping; all four.
- Ranges: a list of fixed cases, run once and not for each seed, in place of the 100 of
  section 1: each case is one rule next to its limit, and random numbers would add no
  rule. Rays: a direction of length 0, 0.99 and 1.01 (refused) and 0.9995 and 1.0005
  (taken); a NaN in the direction; an infinite origin; a length that is negative, infinite
  or NaN; a length of 0 (taken: a point); four rays that start inside the box and inside
  two of the spheres. Volumes: a radius of 0, negative or NaN; a box with a side of 0; a
  position that is not finite; a rotation of length 2. The same for a capsule and a hull;
  a rod of each kind, 12 m long, at five places; a half height that is negative, NaN or 0
  (taken: a ball); a hull that is not registered. An output buffer one short of the
  hits. The filter by body type, and one body left out.
- Expected: a ray whose direction is not of length 1 within 1e-3, or with a number that
  is not finite, or with a negative length, returns `InvalidArgument`; so does a query
  volume with a size that is not positive or a rotation that is not a unit quaternion.
  A buffer that is too small returns `BufferTooSmall` with the number of hits. A
  capsule and a hull are query volumes like the other two (`Unsupported` until the
  narrow-phase of Phase 6 existed); a hull that is not registered returns `AssetMissing`, but
  a bad number is reported first. A disabled body is never found; a sleeping one is found
  like an awake one. A ray that starts inside a shape hits it at t = 0 with the normal
  against the ray. No query changes the world.
- Tolerance: AT-04-03's for the distances and the normals. Reason: the same. For a ray
  that starts inside a shape the distance is 0 and the point is its origin, exactly.
- Catches: a NaN that reaches the tree walk; a direction used without being normalised;
  hits left out when the buffer is full; a query volume replaced by its box or its
  ball; a disabled body that answers queries; a ray from inside a shape that misses it,
  finds its far side or has the normal of a face.
- Negative check: N-oracle: each refused query is asked again with the one bad number
  made good and must then return the hits the brute-force oracle gives.

### Phase 5. Early Unity checks (your machine, Unity 6000.3)

**AT-05-01. Coordinate round trips** (G5.1)
- Setup: a pure Rust part (CI) that calls the conversion functions of `FFI.md` 9, and a
  Unity part: a scene driven by the library with a body in a known tilted spin, compared
  by a C# test with values computed by Unity's own `Quaternion` maths.
- Step and platforms: Rust part: no stepping, all four. Unity part: 60 Hz, your machine
  (Windows x86_64, Unity 6000.3).
- Ranges: 1e4 random rotations, vectors and angular velocities. The whole way through the C
  interface: for each seed, at 60 and 120 Hz, one world of 300 bodies and 60 ticks; fewer
  than the 100 cases of section 1, because the case there is a body and a tick. Unity part:
  64 balls whose centre of mass is away from the body's origin, 60 ticks, spins up to
  1.04 rad/s. The spins are slow because the expected values are the exact motion: the
  engine's own turn falls short by `(w h)^2 / 12` of the angle (`MATH.md` 3.3), which at
  faster spins is more than 1e-5; AT-03-04 is the test of that error. A second Unity scene
  has no solution in closed form: 24 boxes with three different moments, under gravity and
  damping, 120 ticks, two pushes off the centre in every tick and a new mass in every third.
  Half of the pushes and masses go to the library past the C# package.
- Expected: "convert, then rotate in Unity's convention" equals "rotate, then convert";
  converting there and back is the identity. A world that is given Unity's numbers has the
  same state hash, after every tick, as a world that is given the converted numbers, and
  what it reports is their mirror (both parts). In Unity: `Transform.position`, `rotation`
  and the reported angular velocity equal the computed ones (check script section K). In the
  second scene the expected values are the library's own, from a world with the engine's
  axes that the test makes and steps through the C interface without the package: the same
  commands and the same number of ticks. After every tick the state hashes are equal, every
  state the package reports is the mirror of that world's, and the Transforms show it. A
  world whose tick is more than 1,000 ns away from Unity's fixed step is refused.
- Tolerance: there and back: bit for bit. Commuting rule: 4 ulp. Unity part: 1e-5; in the
  second scene the reported states bit for bit. Reason: the mapping only changes signs and
  order; Unity's own maths is `f32`.
- Catches: the naive `(x, y, -z, w)` rotation rule (wrong by up to the full vector); angular
  velocity treated as an ordinary vector; a C# layer that works out the motion itself, by
  formula or by an integrator of its own.
- Negative check: N-oracle with the naive rule must be rejected; so must the closed form of
  a free motion in the second scene.

**AT-05-02. Panic and bad handles** (G5.2)
- Setup: two worlds in one process, called through the C interface.
- Step and platforms: your machine in the Unity editor; the same in CI on the three native
  platforms, from a Rust program that declares the C functions and structs for itself. (A
  C++ program comes with AT-16-01.)
- Ranges: handles that are null, stale (destroyed), of the wrong kind, from the other
  world, and 1e4 random 64-bit values, for each seed, given to every call that takes a
  handle. Handles of a destroyed world, in the world that took its place: with 63 other
  worlds alive, so that the place is used again at once, 120 rounds for each seed with
  bodies and shapes that come and go, then 70,000 worlds in one place, then three worlds one
  after the other whose one slot is used 70,000 times (more than 16 bits can count, both
  ways). Calls with two faults, along the documented order of the checks. Calls that meet:
  two and three threads that make, use and end worlds, in every order of their steps, and
  six real threads with a fixed number of calls; neither goes by the clock.
- Expected: `phys_debug_force_panic` returns the `Panic` code; the editor is still running;
  that world reports `WorldPoisoned` afterwards and the other world still works. Every bad
  handle returns `InvalidHandle`. A handle of a destroyed world is refused by every later
  world of the process, however many there were; no handle is ever given twice. Of two
  faults the one that is checked first is reported. `Busy` only if another call used that
  same world at some moment of the call. Never a crash.
- Tolerance: none. Reason: a crash or a wrong code is a failure outright.
- Catches: a panic that crosses the C boundary; an index used without a check; a body of a
  destroyed world that is taken for a body of the next one.
- Negative check: N-mutation: remove the panic guard from one export in a throwaway copy;
  the test process then aborts, which the harness records as a failure.

**AT-05-03. Floating-point environment probe** (found missing)
- Setup: a thread that changes its float settings, then calls the library.
- Step and platforms: 60 Hz; the three native platforms (wasm32 has no such settings).
- Ranges: flush-to-zero on; denormals-are-zero on; each of the three other rounding modes.
- Expected: the step returns `FpEnvironment` (`DETERMINISM.md` rule 12) and the state hash
  is unchanged.
- Tolerance: none.
- Catches: results that silently differ under a host's float settings.
- Negative check: with the default settings the probe must not fire in 10,000 steps, and
  neither in the Unity editor, on its main thread, on a managed thread and on the thread of
  a job; N-mutation: remove the probe, and the test fails because the step runs.

**AT-05-04. A mass that the host sets** (known limit K21; found missing)
- Setup: bodies whose mass is set as Unity's `Rigidbody.mass` is, at creation and later,
  before and after their shapes are attached; bodies with a set mass and no shape.
- Step and platforms: 60 Hz; all four. In Unity: the mass of the component is the mass of
  the body (state hash against a world made by hand).
- Ranges: masses 0.01 to 10,000 kg, log-uniform; the shapes and compounds of AT-03-02;
  impulses 1e-3 to 1e3 N s at points up to 5 m from the centre; 100 cases for each seed.
- Expected: the mass is the one that was set; the centre of mass is that of the shapes; the
  inertia is that of the shapes times (the set mass / the mass of the shapes), so the
  densities only say how the shapes share the mass. With no shape the centre is the body's
  origin and the three moments are 1 kg m^2, as measured in Unity 6000.3.9f1. The mass
  stays set when shapes come and go and while the body is static or kinematic, until it is
  given back to the densities. It is in the image, the rollback snapshot and the state hash.
  A mass that is not positive and finite, or whose inverse is not finite, is
  `InvalidArgument` and nothing changes. The C interface gives the same state.
- Tolerance: mass, centre and moments: AT-03-02's. An impulse: AT-03-11's. Refusals and
  state: none. Reason: the same rules on the same numbers.
- Catches: a heavy box that keeps a light one's inertia; a mass that is lost when a shape is
  attached, when a world is loaded or when a snapshot is restored; a body with a mass and no
  shape that takes no push; a bad mass that is pulled to a smallest value without a word; a
  C layer that puts the mass in another field.
- Negative check: N-oracle: the rule gives the numbers measured in Unity for three bodies of
  box colliders; a model that sets the mass and leaves the inertia, one that gives every
  shape the same share and one that does not use the densities must each be rejected in at
  least 9 of 10 cases where they differ from the rule.

**AT-05-05. A system without memory** (finding m10 of the Phase 3 gate review)
- Setup: an allocator that refuses. Each part runs in a process of its own, because a
  refusal that nobody handles ends the process.
- Step and platforms: no stepping; the three native platforms.
- Ranges: `World::new`, `reserve` of every kind, reading an image, building a hull, adding
  it to a table, saving a rollback snapshot: the k-th request for memory is refused, alone
  and with all after it, for every k until the call gets all it asks for; 100 cases for each
  seed. The same, for every request however small, inside the calls of the C interface that
  make something: `phys_world_create`, `phys_body_create`, `phys_shape_create`; and in
  `phys_body_set_mass` and `phys_body_apply_impulse`. Worlds of 2^23 and 2^24 bodies, shapes
  or pairs with at most 64 MiB in one piece, also through the C interface. `reserve` of
  assets may ask for nothing, because the asset list takes its room later (`ARCHITECTURE.md`
  4.1).
- Expected: `OutOfMemory`, code 15. The process goes on; the world, the table or the
  snapshot is what it was; `capacity` says what it said; the same call succeeds later.
  Through the C interface: the out-handle is not written, the state hash is the same, the
  last error says 15, and after 128 refused worlds all 64 can still be made.
- Tolerance: none.
- Catches: today's end of the process; a capacity that is raised before the room is there; a
  save that leaves half a snapshot; a refusal that is ignored; a small request of the C
  layer itself (a box, a message) that ends the process; a place in the registry lost by a
  refused world.
- Negative check: N-oracle: each call that makes a world does ask for memory, and succeeds
  when it gets it.

### Phase 6. Narrow-phase for convex shapes

**AT-06-01. Every shape pair against the oracle** (G6.1)
- Setup: all 10 pairs of sphere, box, capsule and hull, called as pure functions.
- Step and platforms: no stepping; all four.
- Ranges: sizes 0.02 to 5 m; relative poses from clearly apart to deeply overlapping; the
  special cases of BRIEF section 9 are generated on purpose: just touching, one inside the
  other, parallel edges, needles and flat plates (aspect 50), size ratio up to 1e3 (there
  the small shape is down to 5 mm). A capsule with no cylinder part (half height 0), against
  every kind and in both orders: the four functions answer bit for bit as for the sphere.
- Expected: overlapping: depth and normal from the overlap checker, for the function that
  returns the least depth; the points of the contact function may lie along a face whose
  depth is worse by at most what `MATH.md` 6.4 allows. Apart (fix run, review
  finding R17; unreviewed; the first text took the separation from the overlap checker,
  which gives none): the engine's distance function (`MATH.md` 6.3, the one behind
  closest-point queries and sweeps) returns the distance oracle's separation. The contact
  function returns no point when that separation is larger than the pair margin
  (`MATH.md` 10.1), and never a point with a negative gap while the shapes are apart.
- Tolerance: distance and depth within 1e-4 relative + 2e-5 m; normal within 0.5 degree
  where the minimum is unique (the oracle says when it is not; then any minimising normal
  is accepted and the depth must still match). Reason: `f32` against `f64` at these sizes.
  A case whose separation is within that tolerance of the pair margin is not used for the
  "no point" rule.
- Catches: bounding spheres or AABBs used as the shape; a normal pointing the wrong way.
- Negative check: N-oracle with a bounding-sphere model.

**AT-06-02. Manifolds and feature IDs** (G6.2)
- Setup: face on face, edge on face and edge on edge, for boxes and hulls, a box and a hull
  in both orders; and a face that leans on a larger one.
- Step and platforms: no stepping; all four.
- Ranges: sizes as AT-06-01; random poses; for the stability part, the pair is moved by
  less than 1 mm and 0.1 degree. Leaning faces: 0.06 to 10 degrees, at least 1,000 pairs per
  seed.
- Expected: face contacts give 3 or 4 points whose convex hull covers at least 90% of the
  true contact polygon's area (the oracle clips in `f64`); where no four corners of that
  polygon can cover 90% of it (a regular hexagon: 67%, an octagon: 71%), at least 90% of the
  most that four of them can cover, one of them as deep as any. An edge on a face: the points
  level with it, within 1e-4 m, span at least 90% of the length that lies there. Two faces
  that lean: the contact is the corners inside the margin (`MATH.md` 6.5); the deepest corner
  is always one of the points, and every corner inside the margin by more than 1e-4 m lies
  inside the hull of the points, unless four points cannot do it. Every point is within 1e-4 m
  of both surfaces' contact region; point count never above 4. Stability: after the small
  move the same feature IDs come back for at least 95% of the points.
- Tolerance: the 90%, 1e-4 m and 95% above [PROPOSED]. Reason: four points cannot cover
  every polygon exactly; 1e-4 m is `f32` rounding at these sizes; an ID may change when a
  clip edge is crossed.
- Catches: one point where four are needed (CLAUDE.md rule 1); IDs from array position.
- Negative check: N-mutation: keep only the deepest point: this test and AT-09-01 fail.

**AT-06-03. Non-convergence is detected** (G6.3)
- Setup: the narrow-phase functions called directly, under a wall-clock guard.
- Step and platforms: no stepping; all four.
- Ranges: 1e6 random and adversarial pairs (near-degenerate, huge size ratios, subnormal
  sizes), the fixed seeds together. And numbers that no shape and no pose has, in each of the
  two shapes: NaN, infinity, a size of 0 or below, a rotation of zero; a margin or a motion
  that is NaN, infinite or, for the margin, negative.
- Expected: every call returns within the documented iteration limit; a result that did
  not converge is flagged and counted; no panic; no endless loop. A bad number is refused by
  name and counted (`MATH.md` 6.11): never a panic, "far apart" or a contact.
- Tolerance: none. The limits are counts.
- Catches: `loop {}` without a limit; a silent "no contact" on failure.
- Negative check: the set must contain cases that reach the limit (the engine's own counter
  is above zero: that of the distance search; no cast has to reach its own limit), or the
  test fails as too easy. N-mutation: return "no contact" at the limit; the count check must
  fail.

**AT-06-04. Far from the origin and large ratios** (G6.4)
- Setup: the scenes of AT-06-01, moved away from the origin.
- Step and platforms: no stepping; all four.
- Ranges: 1, 100, 1,000 and 4,000 m from the origin.
- Expected: the same results as at the origin.
- Tolerance: `4 ulp(distance from origin)` + the AT-06-01 tolerance. Reason: the limit is
  stated, not hidden: at 4,000 m one `f32` step is 0.24 mm.
- Catches: contact maths done in world coordinates, which loses the small digits far out.
- Negative check: N-oracle: a model that subtracts world coordinates in `f32` must fail at
  4,000 m.

**AT-06-05. Shape casts and closest points** (G6.5)
- Setup: every shape pair, queried as pure functions.
- Step and platforms: no stepping; all four.
- Ranges: 1e4 random casts and closest-point queries per pair, the fixed seeds together,
  half of them with the two kinds in the other order; sizes as AT-06-01; cast lengths 0.01 to
  100 m, and casts of length zero.
- Expected: (fix run, review finding R17; unreviewed) closest points and separation from
  the distance oracle. Time of first touch from the oracle's cast rule (section 1): the
  least distance along the cast, then the first time the distance is 0. A cast of length zero
  is a hit at 0 if the shapes overlap, else a miss.
- Tolerance: first touch never reported late, and early by at most 1e-5 of the cast length,
  1 mm for 100 m (`MATH.md` 14; the first text allowed 1e-3 both ways); closest points within
  1e-4 relative + 2e-5 m; where the oracle says the closest pair is not unique, only the
  distance is compared. Reason: the cast stops when this part of its way is left, not at exact
  contact. A cast that misses by less than 2e-5 m may be reported as a hit or as a miss; the
  test counts these cases and does not judge them.
- Catches: a cast that steps in fixed increments and jumps over thin shapes.
- Negative check: N-oracle: a cast model with 20 fixed steps must be rejected.

**AT-06-06. Symmetry and frame independence** (found missing)
- Setup: every pair of AT-06-01, evaluated twice.
- Step and platforms: no stepping; all four.
- Ranges: as AT-06-01; the common rigid motion is a random rotation and a shift up to 10 m.
- Expected: swapping A and B gives the opposite normal and the same depth and points; so does
  a cast in which the other shape moves the other way: the same part of the motion, the
  opposite normal. The feature IDs name the same places in both orders: two points with one
  ID in the one order have one ID in the other. The numbers themselves may differ. Moving
  both shapes by the same rigid motion changes nothing.
- Tolerance: 4 ulp of the largest coordinate, plus the AT-06-01 tolerance. Reason: only
  rounding may differ. IDs: up to 2% of the points of a pair of kinds may break the rule
  [PROPOSED]. Reason: where a corner lies on an edge to the last bit, the point there is the
  corner in the one order and the crossing in the other.
- Catches: a code path for (A, B) that differs from (B, A); dependence on world axes.
- Negative check: N-mutation: flip the normal in one pair kind's swapped path.

**AT-06-07. Saves around a rebuild of the trees** (D-056, D-058; found missing by the test
review, F10)
- Setup: worlds with balls, boxes and commands in every tick, among them four equal balls and a
  kinematic ball that creeps. Trees are rebuilt inside the step when 10 divides the tick.
- Step and platforms: 60 Hz; all four.
- Ranges: saves at ticks 9, 10, 11, 19, 20 and 21, as a rollback snapshot and as an image, 45
  ticks a run. 4 scenes for each seed; fewer than the 100 of section 1, because the case is a
  tick of a save and not a scene: 24 of them for each seed, each gone on from in five ways.
- Expected: the save is restored into the world that went on, into another world, into one whose
  first step is then refused, into one whose host calls `rebuild_broadphase()`, or is read from an
  image. The run that goes on from there has after every tick the same report, state hash,
  pairs, boxes and query answers as the run that went on. A rollback snapshot also brings back
  the order of the trees. A rebuild changes no box.
- Tolerance: none. Reason: the trees are no result.
- Catches: a rebuild that goes by a counter of its own, by the number of steps that were tried
  or by how good a tree is; one that makes boxes anew; an answer in the order of a tree.
- Negative check: N-oracle: neighbouring ticks must differ, and a run that leaves out one
  tick's commands must be refused. The trees must be seen to differ after an image.

### Phase 7. Static meshes and compounds

**AT-07-01. Mesh collision against the oracle** (G7.1)
- Setup: meshes: a flat grid, a ramp, stairs, a room with a corridor, random terrain.
  Shapes: sphere, box, capsule, hull.
- Step and platforms: no stepping; all four.
- Ranges: 2 to 20,000 triangles; triangle size 0.05 to 5 m; shape sizes as AT-06-01.
- Expected: per-triangle results equal the convex oracle on that triangle.
- Tolerance: as AT-06-01. Reason: a triangle is a convex shape like the others.
- Catches: a mesh replaced by its bounding box or by a height field; missed triangles in
  the mesh's tree.
- Negative check: N-oracle: a model that tests only the triangle nearest the shape's
  centre must be rejected.

**AT-07-02. No bump on a seam** (G7.2)
- Setup: a flat floor of triangles with seams in every direction; a box, a sphere and a
  capsule slide or roll over it.
- Step and platforms: defaults; all four.
- Ranges: speed 0.5 to 20 m/s; direction any; friction 0 to 1; triangle size 0.05 to 5 m.
- Expected: (fix run, review finding R17; unreviewed: the first text compared the sphere
  and the capsule only with the same engine on a flat box) a formula for each body. The
  sliding box: `v(t) = v0 - mu g t` until it stops. The sphere and the capsule are
  launched rolling without slipping (spin `v0 / r`; the capsule about its own axis, moving
  across it), so their speed stays constant at `v0` for any friction. For all three the
  height of the centre stays constant. The run on one large flat box (the same engine,
  the same step) is kept as a second comparison.
- Tolerance: [PROPOSED] after the first 0.5 s the height of the centre varies by less than
  1 mm over the run, and never differs by more than 1 mm from the flat-box run; speed
  along the path never differs by more than 1% of `v0` from the formula, nor from the
  flat-box run; no spin appears on the sliding box (below 0.01 rad/s). Reason: a bump
  that a player could see or feel is larger than this. The numbers are those of the first
  text; what they are compared with is new.
- Catches: per-triangle normals at inner edges.
- Negative check: N-mutation: turn the edge rule off.

**AT-07-03. Compounds** (G7.3)
- Setup: a body with 2 to 6 child shapes against every shape kind.
- Step and platforms: no stepping for the contact part; defaults for a 300-tick drop; all
  four.
- Ranges: children as AT-03-02; poses as AT-06-01.
- Expected: the contacts of the compound equal the union of its children's (oracle per
  child); mass properties as AT-03-02.
- Tolerance: as AT-06-01 and AT-03-02.
- Catches: a compound collided as its convex hull or bounding box; a child left out.
- Negative check: N-oracle: the convex hull of the children in place of the compound must
  be rejected (an L-shaped compound has an empty corner).

**AT-07-04. Assets by ID and content hash** (G7.4)
- Setup: a world that references a mesh asset; its portable image.
- Step and platforms: no stepping; all four.
- Ranges: meshes of 2 to 100,000 triangles; the changed copy differs in one vertex by one
  `f32` step.
- Expected: the image loads only when the same ID and hash are registered. Missing:
  `AssetMissing`. Same ID, one vertex changed: `AssetMismatch`. The world is unchanged in
  both cases.
- Tolerance: none.
- Catches: a snapshot that silently binds to different geometry.
- Negative check: N-mutation: compare the ID only; the changed-vertex case must fail.

**AT-07-05. Asset capacity and creation limits** (BRIEF section 9, "push each limit";
`ARCHITECTURE.md` 8; added in the fix run for review finding R20; unreviewed; no gate item
of its own)
- Setup: a world with a small asset capacity; hull and mesh data built by the test.
- Step and platforms: no stepping; all four. The mesh of 2^24 + 1 triangles is built on
  all four platforms (changed in fix run 2, review 2 finding N9; unreviewed (fix run 2)).
  Its index list is 201 MB, and the test allocates it, not the engine. The first text
  left wasm32 out because of that size. That was not a platform reason: wasm32 can
  address 4 GiB (INFERENCE; whether the CI's wasm host grants 201 MB is UNVERIFIED). If
  a host refuses the allocation, the test prints "NOT RUN: the host gave no memory for
  the index list" for that one case, the summary counts it as not run, and it is not a
  pass. That would be a limit of the CI host, and it is reported as one.
- Ranges: asset capacity 1 to 64; hulls of 4 to 64 points; point sets of 65 to 256 points
  that are all corners of their hull (points on a sphere); 3 seeds.
  **Which points** (fix run 2, N9; unreviewed (fix run 2)): on a sphere of radius 0.5 m,
  drawn at random, and a point is drawn again when it is nearer than 0.15 rad, seen from
  the centre, to one already kept. Every point is then at least `R (1 - cos 0.15)` =
  5.6 mm outside the hull of all the others, because the others lie beyond the cap around
  it (DERIVED; check script S: 5.62 mm for 64, 65, 128 and 256 points, 3 seeds, at most
  1,055 draws). The 64-point set that must be accepted is drawn the same way. No
  document fixes the hull builder's merge tolerance yet; Phase 7 does. This test needs
  it below 5.6 mm at this size (1.1% of the radius). If Phase 7 chooses a larger one,
  the spacing here changes with it, in a labeled run. With no spacing rule a point of
  256 random ones lay 0.28 mm or less outside the hull of the others (script S), so a
  correct builder with a tolerance of a millimetre could keep fewer than 65 vertices
  and accept the set.
- Expected: registering one asset past the asset capacity returns `CapacityExceeded` with
  the kind and the number needed and changes nothing: the number of assets in use and the
  hash of every registered ID are the same. After `reserve` with that number the same
  call succeeds. A point set whose hull has 65 vertices or more returns `InvalidArgument`;
  64 is accepted. A mesh of 2^24 + 1 triangles returns `InvalidArgument`. In each refused
  case nothing is registered.
- Tolerance: none. Reason: refused means unchanged.
- Catches: an asset table that grows by itself or drops an entry; a hull cut down to 64
  vertices without saying so (the shape would not be the one the game gave); a triangle
  index that wraps at 24 bits.
- Negative check: N-mutation: keep the first 64 points of a hull instead of refusing. The
  65-point case must fail.

### Phase 8. Solver, friction, bouncing

Gate G8.1 (choose the solver from prototypes) is in section 4.

**Phase 8 must settle the PROVISIONAL items (fix run 4; the user's decisions of
2026-12-04, D-021; unreviewed (fix run 4)).** The table at the end of section 1 lists
them, and both name this phase: the stay cases at the corner of AT-08-03's stay range,
below, and the upper speed bound of AT-10-08 for a box, a capsule and a hull, which is a
Phase 10 test and is easy to miss from here. The prototypes of gate G8.1 give the
numbers, the user decides, and `docs/DECISIONS.md` records it. The roadmap is locked and
has no line for this; the reminder is also in `docs/STATUS.md` and in D-021.

**A third PROVISIONAL item, added in fix run 6 (the user's decision of 2026-12-04, D-023,
point 2; unreviewed (fix run 6)).** The table now has three rows, and the third names
this phase as well: a group of AT-08-03's stay cases, in runs at 60 Hz ticks (the tallest
boxes on shallow slopes near the end of the stay range; the test below defines it). Phase
8 must settle it like the other two. The reminder is also in `docs/STATUS.md` and in
D-023.

**AT-08-01. Sliding sphere starts to roll** (G8.2)
- Setup: a sphere set sliding on flat static ground with no spin; gravity 9.81.
- Step and platforms: defaults (section 1); all four.
- Ranges: v0 1 to 10 m/s; mu 0.1 to 0.9; r 0.05 to 0.5 m; direction any; restitution 0;
  rolling resistance off.
- Expected: rolls without slipping at `v = 5 v0 / 7`, at `t = 2 v0 / (7 mu g)`, after
  `d = 12 v0^2 / (49 mu g)` (check script section E).
- Tolerance: v within 1% + `mu g h`; t within 2 ticks; `d` between `d - 2% - v0 h / 7`
  and `d + 2% + 5 v0 h_tick / 7`. Reason: friction acts in whole steps.
  **The tick term on `d` (fix run 3, open point O-2; the user's decision of 2026-12-03,
  D-020; unreviewed (fix run 3)).** Before, this read "d within 2%": `v` and `t` each had
  a term for the step and `d` had none. DERIVED:
  1. While it slides, the sphere slows at `mu g` and the slip of its contact point
     shrinks at `7 mu g / 2`. The slip ends at `t* = 2 v0 / (7 mu g)`, after the distance
     `d`. From then on the sphere rolls at `5 v0 / 7`.
  2. The test reads the sphere at tick ends only. The place is read at the end of the
     first tick that finds the slip gone. That is at `t* + tau` with `0 <= tau < h_tick`:
     never before `t*`, and less than one tick after it.
  3. During `tau` the sphere rolls on at `5 v0 / 7`. So the place that is read is up to
     `5 v0 h_tick / 7` beyond `d`, and for this reason never short of it. Hence this
     term is on the far side only.
  Its size at 60 Hz is `0.477 mu / v0` of `d` (`v0` in m/s): 43% at `v0` 1, `mu` 0.9 and
  0.48% at `v0` 10, `mu` 0.1. Check script R (one sphere on one contact point; the 8
  corners of the ranges and 300 random cases, at 60 and at 120 Hz): with no term a
  correct sphere is outside the 2% in 128 of 308 cases at 60 Hz (worst 36.2%) and in 65
  of 308 at 120 Hz (worst 17.0%); the slip is seen to end 0.006 to 0.997 ticks after
  `t*`; with the term every sphere is inside, the far side at most 0.87 of its limit.
  **What the term costs, stated:** where `mu / v0` is large the far side is wide (up to
  45% beyond `d` at `v0` 1, `mu` 0.9), so there this limit shows little. The negative
  checks below are caught by the speed limit, which did not change.
  **The step term on the near side (fix run 4; the user's decision of 2026-12-04, D-021,
  point 3; unreviewed (fix run 4)).** Until fix run 4 the near side was `d - 2%` with no
  term, and this field said that a second term "was not ordered and is not added".
  DERIVED:
  1. In one step the solver first takes `mu g h` off the sphere's speed and then moves
     the sphere with the new speed (`MATH.md` 8.5: the solve comes before "integrate
     positions"). `h` is the substep (section 1).
  2. After `n` steps of sliding the sphere has covered the sum of `(v0 - k mu g h) h`
     for `k` from 1 to `n`. With `t = n h` that is `v0 t - mu g t^2 / 2 - mu g h t / 2`.
     The analytic path is `v0 t - mu g t^2 / 2`, so the sphere is `mu g h t / 2` behind
     it.
  3. The lag grows only while the sphere slides: a sphere that rolls keeps its speed,
     and a constant speed is stepped exactly. It slides for `t* = 2 v0 / (7 mu g)`, so
     the lag ends at `mu g h t* / 2 = v0 h / 7`, or a little less where the slip ends
     inside a step.
  4. The place is read at `t* + tau` with `tau >= 0` (step 2 of the tick term), where
     the analytic path is at `d` or beyond it. So the place that is read is at most
     `v0 h / 7` short of `d` for this reason, and never beyond it. Hence this term is
     on the near side only.
  Its size is `h / (5 h_tick)` of the tick term: a twentieth at 4 substeps. At 60 Hz and
  4 substeps it is `0.0238 mu / v0` of `d` (`v0` in m/s): 2.15% at `v0` 1, `mu` 0.9 and
  0.024% at `v0` 10, `mu` 0.1. Why it was needed: at the largest `mu / v0` in these
  ranges at which the slip can end right at a tick end (0.874 s/m: `v0` 1.03, `mu` 0.9,
  at 60 Hz) nothing is added on the far side and the lag is 2.08% of `d`, more than the
  2% alone. A sphere that shows all of it was outside the limit by 0.08% of `d`. Check
  script R: the sum of step 2 and its closed form agree to rounding; the modelled
  sphere is 1.86% short at that place, the limit there is now 4.08% of `d`, and the
  sphere uses 0.46 of it; over the 308 cases at 60 and at 120 Hz the near side is at
  most 0.15 of its limit, and the far side 0.87 as before.
  **What this term costs, stated:** the near side is wider by up to 2.15% of `d` at
  60 Hz and 4 substeps, and by up to 8.6% with one substep, where `h` is the whole
  tick. It is not as wide as the far side: a sphere that stops one tick of rolling
  short of `d` at that place is 41.7% short and is still rejected.
  "The slip is gone" has no number in this test. In the model it is a slip speed under
  `1e-6 v0`: the stick branch of `MATH.md` 9.1 takes the slip out whole, so it is zero
  but for rounding.
- Catches: a wrong or missing inertia, friction with no torque.
- Negative check: N-oracle with a hoop's inertia `m r^2` (it gives `v = v0 / 2`) and with a
  friction model that applies no torque (the sphere stops). Both must be rejected.

**AT-08-02. Sphere on an incline** (G8.2; BC-06)
- Setup: a sphere released at rest on a static incline; gravity 9.81.
- Step and platforms: defaults; all four.
- Ranges: slope `theta` 5 to 50 degrees; r 0.05 to 0.5 m. No-slip cases: static mu at least
  1.3 times `2 tan(theta) / 7`. Slipping cases: kinetic mu 0.2 to 0.8 times
  `2 tan(theta) / 7`, and static mu equal to the kinetic value.
- Expected: no slip: `a = 5 g sin(theta) / 7`. Slipping: `a = g (sin - mu_k cos)` and
  angular acceleration `5 mu_k g cos / (2 r)` (`MATH.md` 9.8). Added in the fix run
  (review finding R13; unreviewed): in the same window the distance of the sphere's centre
  from the incline stays constant.
- Tolerance: 1%, measured between 0.5 s and 2 s. Reason: for a constant force the speed
  gained per step is exact, so what is left is the solver's own error; the window skips
  the first 0.5 s, while the contact settles. [PROPOSED] The distance varies by less than
  0.5 mm. Reason: nothing changes the load on a rolling ball, so its rest depth is
  constant; a contact anchor fixed on the ball's surface reads a gap of up to 12 mm in
  one tick at 3 m/s (`MATH.md` 8.4), and a ball that carries no load for a tick falls
  `g h_tick^2 / 2` = 1.4 mm.
- Catches: friction with no torque (`a = g sin`, 40% high); a hoop's inertia (`a = g sin / 2`,
  30% low); a sphere that slips when it should grip; a rolling ball that hops because its
  contact anchor turned away with it.
- Negative check: N-oracle with `a = g sin / 2` and with `a = g sin`. Both must be rejected.
  N-mutation: store a sphere's contact anchor as a point of its surface fixed in the body.
  The distance rule must then fail for the faster cases.

**AT-08-03. Box on an incline** (G8.2; BC-07)
- Setup: a box placed at rest, face down, on a static incline; gravity 9.81. Three kinds of
  case: it stays, it slides, it tips.
  **The start, stated in fix run 3 (open point O-1; the user's decision of 2026-12-03,
  D-020; unreviewed (fix run 3)).** The box is created with zero velocity, its base
  parallel to the incline and `LINEAR_SLOP` (2 mm) inside the surface. At that depth the
  soft row of `MATH.md` 8.4 has no bias, so the box is neither dropped onto the incline
  nor pushed out of it. In a stay case and in a slide case the first 0.5 s are
  **settling**: the same 0.5 s that AT-08-02's window skips. Why the depth has to be
  stated (check scripts R and U, a model): placed touching, 1 mm deep or 1 mm above the
  surface, the box sinks to its rest depth. That alone moves every one of 43 modelled
  stay cases by 1 mm or more. Some of the boxes also slide while they sink: along the
  incline 0 to 30 of the 43 move 1 mm or more, depending on the depth and on how the
  normal row is read; the largest move in the settling is 273 mm, and up to 8 of the 43
  never stop.
  (Corrected in fix run 5, review 3 finding m4; unreviewed (fix run 5). This read "the
  box sinks to its rest depth and slides while it sinks", of every box, with "by up to
  275 mm" and "up to 9 of the 43". The count behind it was in three dimensions, so
  sinking alone counted, and nothing tested the sliding. The numbers above are for
  `MATH.md` 9.1 as it is now; with the rule of fix run 4 they were 0 to 31, 275 mm and
  9.)
- Step and platforms: defaults; all four.
- Ranges: slope 5 to 50 degrees; base `b` 0.2 to 2 m, height `c` with `b / c` at least 1.5
  times both `tan(theta)` and `mu_k` (so it does not tip). Stay cases: `tan(theta) <= 0.9
  mu_s`. Slide cases: `tan(theta) > 1.1 mu_s`. `mu_k` is 0.5 to 1 times `mu_s`.
  (Fix run 5, review 3 finding m1; unreviewed (fix run 5). The stay range read
  `tan(theta) < 0.9 mu_s`. Read to the letter, that left the value `tan(theta) = 0.9
  mu_s` outside the range, while section 1 has every test include the corner values of
  its ranges and the PROVISIONAL line below is defined at that value. The value belongs
  to the range: a stay case may have `tan(theta) = 0.9 mu_s`, and section 1 has it
  drawn. No case was taken out and no limit changed. Cases with that value which are
  not at the corner of all three ranges are judged like every other stay case.)
  Tipping cases (found missing): `b / c` from 0.3 to 0.8 times `tan(theta)` and high
  friction, drawn only where the pivot equation of `MATH.md` 9.8 reaches 0.5 rad/s within
  1 s. (Changed in the fix run, review finding R15, unreviewed: as first written a
  correct box could not pass in part of the ranges. At 5 degrees with a 2 m base the box
  is 28.6 m tall and reaches 0.025 rad/s in 2 s; 116 of 720 grid cases were like that.
  482 of the 720 qualify under the new rule. The 0.5 rad/s and the 2 s are unchanged.)
- Which side is `b` (approval run, 2026-12-05; review 5, finding n3; wording only;
  unreviewed (approval run)): the Ranges line does not say that the base is square, and
  it need not be. If the two sides of the base differ, **`b` is the smaller one**,
  wherever this test writes `b`: in `b / c` of the Ranges line, at the corner
  (`b / c = 1.5 tan(theta)`) and in the tallest allowed height
  `b / (1.5 max(tan(theta), mu_k))` of the group below. That is how the models behind
  every count in this test used it. The project's check script draws each side of the
  base on its own from 0.2 to 2 m, turns the box by any angle about the incline's
  normal, and takes the smaller side for the height (`incline_cases`, `incline_band`,
  `in_o1_group`); review 5's model ran the same cases with the same rule. A test that
  took the longer side would allow a taller box and would put other cases in the
  group. No range changed: this states what the Ranges line left open.
- Expected: stays: during the settling the box's centre of mass moves less than 1 mm from
  where it was placed, and during the 5 s after the settling less than 1 mm from where
  it was when the settling ended. A move is the distance between the two places of the
  centre of mass, in any direction. Slides: `a = g (sin - mu_k cos)`, measured between
  0.5 s and 2 s. Tips: the box tips over: its angular speed passes 0.5 rad/s within 2 s
  of the start. (Fix run 3; unreviewed (fix run 3). Before, the stay rule read "moves
  less than 1 mm in 5 s", from the placing, and `a` had no window.)
- Tolerance: the 1 mm above, for the settling and again for the 5 s after it; `a` within
  2%. Reason: settling into the soft contact moves a box by a fraction of a millimetre
  (`MATH.md` 8.3), and a box that creeps moves far more in 5 s; 2% as in AT-08-02, with
  one more percent for the four contact points.
  Fix run 3 (unreviewed (fix run 3)): the settling has a limit of its own because a box
  could otherwise slide any distance in its first 0.5 s and then pass. It is the same
  1 mm and not a new number. **What "settles first" costs, stated:** a box can now be up
  to 2 mm from its placing after 5.5 s, where the text before allowed 1 mm after 5 s. In
  the model the 43 random stay cases move at most 0.43 mm in the settling and 0.014 mm
  in the 5 s after it. With the test as it was they moved at most 0.26 mm along the
  incline in 5 s. So the model does not need the second millimetre; a rule with one 1 mm
  from the placing over the whole 5.5 s is the stricter option and is in D-020.
  Decided in fix run 4 (the user, 2026-12-04, D-021, point 4; unreviewed (fix run 4)):
  the two 1 mm limits stay as written. The stricter option is not taken.
- Catches: no static friction (the box creeps); one coefficient used for both; a box that
  cannot tip because its normal force always acts at the centre.
- Negative check: N-oracle with a kinetic-only friction model (the stay cases with
  `mu_k < tan(theta)` then slide) and with a point-mass model (it never tips). Both must be
  rejected. Added in fix run 3 (unreviewed (fix run 3)): N-oracle with a box that slides
  5 mm down the incline in its first 0.5 s and then does not move. It must be rejected,
  by the limit on the settling.
- Open after fix run 3, and still open after fix run 5 (rewritten in fix run 5;
  unreviewed (fix run 5)): O-1, section 10 item 13. All numbers are from a model, check
  scripts R and U; no engine.
  With the friction rule of fix runs 2 to 4: 0 of 43 random stay cases failed; at the
  corner of the stay range (`tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s`,
  `b / c = 1.5 tan(theta)`) 10 of 60 boxes slid away at 60 Hz, 33 of 240 on four sets,
  8 of 240 at 120 Hz; and review 3 found what those 43 cases had missed: 6 of 40 stay
  cases with `tan(theta)` from 0.85 to 0.9 of `mu_s` failed at 60 Hz and 6 of 40 at
  120 Hz, at any `mu_k` (finding M1).
  With `MATH.md` 9.1 as the user had it rewritten on 2026-12-04 (D-022): the review's
  40 cases all hold, at both rates. The dense sweep the user ordered, 950 stay cases,
  each at 60 Hz and at 120 Hz: **at 120 Hz 0 of 950 fail; at 60 Hz 11 of 950 fail.** By
  where they are: 0 of 350 random cases over the whole range and over the band 0.85 to
  0.9; 1 of 100 with `tan(theta) = 0.9 mu_s`; 2 of 40 with the box as tall as the range
  allows (`b / c` at its limit) and `tan(theta)` from 0.85 to 0.9 of `mu_s`; 0 of 220
  on the other face, on the three edges and with the tallest box below the band; 8 of
  240 at the corner. Six of the 11 slide away for good. The other five move 1.0 to
  1.2 mm in the settling and then hold. Every failing box is within 6% of the tallest
  the range allows and stands on a slope under 19 degrees.
  **No limit of this test was widened and no case was removed to hide that.** As this
  test and `MATH.md` 9.1 to 9.3 stand, the model says the engine as specified passes
  this test at 120 Hz and fails it at 60 Hz for a few of the tallest boxes near the end
  of the stay range: at the corner, where the line below applies, and in 3 of 710
  modelled cases off the corner, which are judged.
  **Counted again in fix run 6 (review 4, finding m1; the user's decision of 2026-12-04,
  D-023, point 2; unreviewed (fix run 6)).** The model behind the paragraph above read
  a box corner's depth with the rotation the box had at the start of the tick.
  `MATH.md` 8.4 says "each substep the separation is recomputed from the current
  poses". Review 4 found the difference; the model now reads the depth as 8.4 writes
  it. The same 950 cases then give: **at 120 Hz 0 of 950 fail; at 60 Hz 5 of 950
  fail.** By where they are: 1 of 100 with `tan(theta) = 0.9 mu_s`; 1 of 40 with the
  box as tall as the range allows and `tan(theta)` from 0.85 to 0.9 of `mu_s`; 3 of
  240 at the corner; 0 of 570 in the other rows. Two of the 5 slide away for good; the
  other three move 1.0 to 1.2 mm in the settling and then hold. The 11 of 950 above
  was the older reading's count; with it the same model still gives 11. Neither
  count is an engine's.
  The 5 share what the user's group names: 60 Hz ticks, a height of at least 0.94 of
  the tallest the range allows, a slope under 19 degrees and `tan(theta) / mu_s` above
  0.86. Of the 950 modelled cases 121 are in that group. Outside it 0 of 829 fail at
  60 Hz. The second PROVISIONAL line below marks the group. **No limit of this test
  was widened and no case was taken out of a range.**
- PROVISIONAL (fix run 4; the user's decision of 2026-12-04, D-021, point 2; unreviewed
  (fix run 4)): **the stay cases at the corner of the stay range.** These are the stay
  cases with all three of `tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s` and
  `b / c = 1.5 tan(theta)`, at any slope and base: each of the three at the limit of
  its range. It is the corner the model was run at, and section 1 has every test
  include the corner values of its ranges. For these cases the stay rule is measured
  and reported: how many move 1 mm or more in the settling or in the 5 s after it, and
  the largest move. Such a box is not a failure of this test, and a corner box that
  stays is not a pass that anything is claimed from (section 1, "PROVISIONAL limits and
  cases"). The corner is left as a **known limit** (O-1): in the model 10 of 60 such
  boxes slide away at 60 Hz. **Not changed in fix run 4, as the user ordered then:** the
  stay range is not narrowed, so every other stay case is judged in full, however near
  the corner it is; no rule of `MATH.md` 9.1 to 9.3 changed; option (b) of D-018 is not
  written out.
  (Fix run 5; the user's decision of 2026-12-04, D-022; unreviewed (fix run 5). The
  last two points of that order were replaced by the user: the rule at the limit of
  `MATH.md` 9.1 is now option (b) of D-018, written out with a fixed number of steps.
  The stay range is still not narrowed. With the new rule 8 of 240 corner boxes fail
  at 60 Hz in the model, 5 of them sliding away, and 0 of 240 at 120 Hz. The user's
  condition for removing this line and the row in section 1 was a dense sweep with 0
  failures. The sweep shows 11 of 950 at 60 Hz. So this line and the row stand, and
  fix run 5 marked nothing else PROVISIONAL.)
  **Phase 8 revisits it** with the prototypes of gate G8.1 and the solver it chooses.
  The user then decides whether the corner cases are judged, and by which rule;
  DECISIONS.md records it, and this line and the row in section 1 are removed. This
  test is run at the Phase 8 gate, so that has to happen before that gate is reported.
- PROVISIONAL (fix run 6; the user's decision of 2026-12-04, D-023, point 2; unreviewed
  (fix run 6)): **at 60 Hz ticks, the stay cases of the group that fails in the model.**
  A stay case is in the group if all three hold:
  1. its height `c` is at least 0.94 of the tallest height the stay range allows for
     it. The Ranges line asks for `b / c` at least 1.5 times both `tan(theta)` and
     `mu_k`, so the tallest allowed height is `b / (1.5 max(tan(theta), mu_k))`. This
     is "box height within 6% of the tallest allowed";
  2. its slope is under 19 degrees;
  3. `tan(theta) / mu_s` is above 0.86.
  In a run at 60 Hz ticks the stay rule is measured and reported for these cases: how
  many move 1 mm or more in the settling or in the 5 s after it, and the largest move.
  Such a box is not a failure of this test, and one that stays is not a pass that
  anything is claimed from (section 1, "PROVISIONAL limits and cases"). **In a run at
  120 Hz ticks the same cases are judged in full.** Every stay case outside the group
  is judged at both rates, however near the group it is.
  Why this group: it is where the model fails, counted with the contact depth read as
  `MATH.md` 8.4 writes it: 5 of 950 stay cases at 60 Hz, all 5 in the group, 0 of 829
  outside it, 0 of 950 at 120 Hz (check script U). The three numbers of the group
  (6%, 19 degrees, 0.86) are the user's. They were read off the failing cases of the
  model; they are not derived. The group is wider than the cases that fail: 121 of
  the 950 modelled cases are in it and 116 of those stay.
  (Approval run, 2026-12-05; review 5, finding n3; wording only; unreviewed (approval
  run). Two of the five failing cases sit at the group's edges. Case C[94] has a
  height of 0.94298 of the tallest allowed: 0.003 inside the edge at 0.94. Case D2[15]
  has `tan(theta) / mu_s` = 0.8659: 0.006 inside the edge at 0.86. The names are the
  model script's, a row of its sweep and an index in it (check script U). "Within 6%"
  stands as "at least 0.94 of the tallest allowed height, the boundary included"; the
  user approved that reading on 2026-12-05 (D-023). Read the other way, as "the
  tallest allowed is at most 1.06 times the height" (`c` at least 0.9434 of the
  tallest), C[94] would be outside the group: a judged case that fails in the model.
  With edges this close, an engine may fail a judged case just outside the group.
  That would be reported as a failure.)
  It overlaps the line above. A corner case with a slope under 19 degrees is in both
  at 60 Hz. A corner case on a steeper slope, or in a run at 120 Hz, is PROVISIONAL
  by the line above only; D-023 did not change that line. In the model no such case
  fails any more (0 of 240 corner boxes at 120 Hz; at 60 Hz the 3 that fail have
  slopes under 13 degrees).
  **Phase 8 settles it** with the prototypes of gate G8.1 and the solver it chooses:
  the user decides whether these cases are judged at 60 Hz, and by which rule;
  DECISIONS.md records it, and this line and its row in section 1 are removed. This
  test is run at the Phase 8 gate, so that has to happen before that gate is reported.
  Nothing else in this test is PROVISIONAL.

**AT-08-04. Friction is the same in every direction** (G8.2; BC-11)
- Setup: a box slides on flat ground from speed v0 until it stops; ground and box are
  rotated by a random yaw.
- Step and platforms: defaults; all four.
- Ranges: v0 1 to 10 m/s; mu 0.1 to 0.9; direction 0 to 360 degrees in 15 degree steps and
  random.
- Expected: `d = v0^2 / (2 mu g)`, a straight path.
- Tolerance: d within 1% + `v0 h`; sideways drift under 0.5% of d. Reason: the stop is
  noticed in whole steps, which is up to `v0 h` of travel; friction opposes the velocity,
  so a steady drift to one side is an error.
- Catches: per-axis clamping (stops 29% short at 45 degrees; check script section E).
  Added in fix run 2 (review 2, finding N1; unreviewed (fix run 2)): an impulse at the
  limit that does not oppose the slip. The rule of D-018 as first written (the solved
  vector scaled to the limit) lets a cube slide 6.4% too far along a face axis and a thin
  box drift 19% of its path sideways at 30 degrees (check script R: 54 of 63 modelled
  runs outside these limits; 0 of 63 with the rule of fix runs 2 to 4). The limits above
  are unchanged.
  Fix run 5 (the user's decision D-022; unreviewed (fix run 5)): `MATH.md` 9.1 now has
  the exact law for one point at the limit, the impulse that opposes the slip it leaves.
  The same 63 runs in check script U: 0 outside these limits, largest distance error
  0.44 of the tolerance, largest sideways drift 0.095 of its limit (0.29 with the rule
  of fix runs 2 to 4). What this test catches is unchanged, and so are its limits.
  Fix run 6 (review 4, finding m1; unreviewed (fix run 6)): those two numbers were
  counted with a box corner's depth read with the rotation of the tick start. Read as
  `MATH.md` 8.4 writes it, the same 63 runs give 0 outside these limits, largest
  distance error 0.43 of the tolerance, largest sideways drift 0.125 of its limit. The
  limits are unchanged.
- Negative check: N-oracle with a per-axis friction model. Added in fix run 2 (unreviewed
  (fix run 2)): N-oracle with the model that scales the solved vector to the limit, at
  5 m/s with `mu` 0.5: a cube of 0.5 m sliding along a face axis (`d` 6.4% long) and a
  box of 1 x 0.2 x 0.5 m sliding at 30 degrees to its long side (19% of `d` sideways).
  Both must be rejected.

**AT-08-05. Friction stays inside the cone** (G8.3)
- Setup: every scene of this phase; every contact point at every tick, read through the
  debug contact view.
- Step and platforms: those of each scene; all four.
- Ranges: those of each scene.
- Expected: `|j_t| <= mu j_n` at every point (`MATH.md` 9.1).
- Tolerance: a factor `(1 + 1e-5)` on the right-hand side. Reason: the clamp scales a
  vector in `f32`; 1e-5 is about 100 ulp.
- Catches: a box clamp (up to 1.414 times the limit on a diagonal); no clamp.
- Negative check: N-oracle: contact records from a per-axis clamp model must be rejected.
  The run must also contain points at the edge of the cone (within 1% of it), or the test
  fails as too easy.

**AT-08-06. Bounce** (G8.2; BC-08)
- Setup: a sphere, no spin, dropped from height H onto static ground.
- Step and platforms: tick 1/60 to 1/240, default substeps; all four.
- Ranges: H 0.5 to 10 m; e 0.2 to 1; 500 heights per tick rate for the convergence part.
- Expected: energy per unit mass just after the bounce (`v^2 / 2 + g y`) is `e^2 g H`.
  The mean **absolute** error, the mean of `|E - e^2 g H|` in J/kg over the 500 heights,
  must halve when the tick halves (ratio 0.35 to 0.65). ("Absolute", and the unit, added
  in fix run 2, review 2 finding N6; unreviewed (fix run 2). A swept ball lands too fast
  and a ball caught by its contact row too slow, so the errors have both signs. In the
  check script with the sweep, a correct ball gives 0.424 and 0.557 for this mean, and
  0.409 to 0.550 over ten other sets of heights. The signed mean gives 0.233 and -0.438.
  The mean of the errors divided by `e^2 g H` gives 0.464 and 0.709. Both of those fail
  a correct ball, so neither is what this test means.)
- Tolerance: `e^2 (1.5 g h_tick sqrt(2 g H) + (g h_tick)^2) + g * LINEAR_SLOP`
  (changed in the fix run, review finding R6). Reason: the engine reads the approach
  speed at the start of the tick in which the ball lands (`MATH.md` 9.6), up to
  `1.5 h_tick` before the true impact, so that speed is up to `1.5 g h_tick` too low.
  The last term is the height error of a ball resting inside the contact slop (2 mm
  proposed). In the check script a model of the rule with 1, 2, 4 and 8 substeps stays
  inside the first part in 4,000 runs (largest ratio 0.989). (Fix run 2, review 2 finding
  N2, unreviewed (fix run 2): that model had a contact row in every tick. With the margin
  and the sweep of `MATH.md` 10 in the model, a swept ball lands up to `0.875 g h_tick`
  FASTER than `sqrt(2 g H)`; the error then has the other sign and is still inside the
  first part, largest ratio 0.969 in 11,498 runs. The tolerance is unchanged.) The first
  text wrote the
  tolerance with the substep, which the spec'd engine fails, and added `g` times 25 mm,
  which let a ball that does not bounce pass at e = 0.2 and H = 0.5 m.
- Catches: restitution taken from the speed after the solve; a wrong power of `e`; no
  bounce at all.
- Negative check: N-oracle with a rebound of `sqrt(e) v` (in the check script it falls
  outside the first part of the tolerance 6 to 28 times over), and with a ball that does
  not bounce (outside the whole tolerance at least 3.8 times over at every corner of the
  ranges).

**AT-08-07. Head-on collision, any masses** (G8.2; BC-09)
- Setup: two spheres approach each other on one line; no gravity.
- Step and platforms: defaults; all four.
- Ranges: masses 0.1 to 100 kg; speeds 0 to 20 m/s; e 0 to 1; equal and unequal radii,
  0.05 to 1 m. Two limits on the draw (fix run, review finding R6): the closing speed at
  least 2 m/s, twice `RESTITUTION_SPEED`, because slower impacts do not bounce by design
  (AT-08-14); and each sphere's travel per tick at most `0.4 r`, so that the pair meets
  inside the discrete envelope without being marked as bullets.
- Expected: the two formulas of `MATH.md` 9.7; with equal masses and e = 1 the spheres
  exchange velocities.
- Tolerance: 1e-3 of the closing speed. Reason: one solver pass leaves a residual;
  restitution uses the speed before the solve.
- Catches: restitution applied to each body's own speed; a response that ignores the
  masses; momentum not kept.
- Negative check: N-oracle with the equal-mass rule used for unequal masses. It must be
  rejected whenever the masses differ by more than 1%.

**AT-08-08. Momentum** (G8.2; BC-13)
- Setup: 2 to 50 bodies of all shapes collide; no gravity, no static or kinematic body, no
  user force. The test adds up the momentum itself, from the public state and from the
  mass properties of AT-03-02's oracle.
- Step and platforms: defaults; all four.
- Ranges: 2 to 50 bodies; masses 0.1 to 100 kg; speeds up to 10 m/s; 600 ticks.
- Expected: linear momentum constant; angular momentum about the origin constant.
- Tolerance: linear: within 16 ulp of the largest term per tick. Angular: within 1e-3 of
  its largest size over 600 ticks. Reason: contact impulses are equal and opposite at one
  point, so they add no angular momentum; what remains is position correction and rounding.
- Catches: an impulse applied at two different points; a correction that adds momentum; an
  inertia that is not the body's own.
- Negative check: N-oracle: the same sums over a trace in which one body of each pair
  received 0.1% more impulse than the other. It must be rejected.

**AT-08-09. Rolling and spinning resistance** (G8.4)
- Setup: a sphere on flat ground. (a) It rolls without slipping at v0. (b) It spins in
  place about the vertical at w0.
- Step and platforms: defaults; all four.
- Ranges: v0 0.5 to 5 m/s; r 0.05 to 0.5 m; `mu_r` 0.02 to 0.2 with static mu at least
  `5 mu_r / 7`; w0 1 to 50 rad/s; `rho` 0.005 to 0.05 m.
- Expected: off (default): the rolling sphere loses less than 0.1% of its speed in 10 s.
  On: it stops after `7 v0^2 / (10 mu_r g)`; the spinning sphere stops after
  `I w0 / (mu_s rho m g)` (`MATH.md` 9.5).
- Tolerance: the 0.1% above; both stopping values within 3%. Reason: nothing takes energy
  from a sphere rolling on a flat plane, so 0.1% is room for rounding only; the resistance
  is an impulse limit applied in whole steps, and the stop is noticed up to a step late.
- Catches: hidden damping (the off case); resistance that is on by default; resistance
  modelled as damping in proportion to speed.
- Negative check: N-oracle: a model with velocity damping of 0.001 per second fails the
  off case (it loses 1% in 10 s); a model that decays in proportion to speed fails the on
  case.

**AT-08-10. Negative checks for this phase** (G8.5)
- Setup: a throwaway copy of the engine at the gate review; one change at a time
  (N-mutations).
- Step and platforms: those of each named test; one native platform is enough.
- Ranges: those of each named test.
- Expected: each change must fail the named test: tangent 2 removed (AT-08-04); cone clamp
  replaced by a box (AT-08-04, 05); the impulse of a point at the limit put along the
  solved vector `j*`, that is, the Newton steps of `MATH.md` 9.1 left out
  (AT-08-04; added in fix run 2, unreviewed (fix run 2); worded for the rule of fix
  run 5, unreviewed (fix run 5): it read "branch 3 of `MATH.md` 9.1 used in place of
  branch 2", and 9.1 has no such branches now. The mutated engine is the same one: its
  impulse at the limit is `L j* / |j*|`); the sphere's inertia replaced by `m r^2`
  (AT-08-01, 02) and a box's tensor replaced by one number (AT-03-04, AT-08-08); manifold
  cut to one point (AT-06-02, AT-09-01); restitution applied to resting contacts
  (AT-08-14).
- Tolerance: none. A test fails or it does not.
- Catches: tests that cannot fail.
- Negative check: this test is the negative check of the others. Its own control: the
  unchanged copy passes every named test in the same session, or a failure shows nothing.

**AT-08-11. Contact capacity** (G8.6)
- Setup: a world with a small manifold buffer and a pile that grows until it overflows.
- Step and platforms: defaults; all four.
- Ranges: manifold capacity 16 to 65,536; 3 seeds.
- Expected: as AT-04-04 for the manifold buffer: the step that would overflow returns
  `CapacityExceeded` with the kind and the number needed; the state hash is unchanged;
  after `reserve` with that number the same step succeeds and equals a run that had the
  larger capacity from the start.
- Tolerance: none. Reason: refused means unchanged, bit for bit.
- Catches: contacts dropped silently (PROBLEMS.md P23); a partial step.
- Negative check: N-mutation: drop the manifolds that do not fit.

**AT-08-12. Material combine rules** (found missing)
- Setup: the slide of AT-08-04 and the bounce of AT-08-06, with a different material on
  each of the two bodies.
- Step and platforms: defaults; all four.
- Ranges: every pair of the four combine modes, in both orders; values 0 to 1.5
  (restitution at most 1). A friction pair value of 0 is checked as "no speed lost in 2 s".
- Expected: the pair value is the documented one (`MATH.md` 9.4), checked through the slide
  distance of AT-08-04 and the bounce of AT-08-06.
- Tolerance: those of AT-08-04 and AT-08-06.
- Catches: one combine rule for everything; the priority order reversed; a result that
  depends on which body is A.
- Negative check: N-oracle with "always average". It must be rejected in every case where
  the documented value differs from the average by more than 5%, and there must be at
  least 100 such cases.

**AT-08-13. Overlap is pushed apart at a bounded speed** (BRIEF 8.1; found missing)
- Setup: two bodies are created overlapping; gravity on.
- Step and platforms: defaults; all four.
- Ranges: overlap 1% to 90% of their size; shapes of all kinds.
- Expected: they separate; no body ever moves faster than the documented push-out speed
  (3 m/s proposed) + `g t`; kinetic energy after separation below `m (3 m/s)^2 / 2`.
- Tolerance: none beyond the limits above. Reason: the push-out speed is a documented
  solver setting (`MATH.md` 8.4), so the limit is the setting itself.
- Catches: unbounded position correction ("launch").
- Negative check: N-oracle: a model that removes the whole overlap in one tick must be
  rejected for every overlap above 5 cm (3 m/s for one tick at 60 Hz).

**AT-08-14. Resting contact does not bounce** (found missing)
- Setup: a box with e = 1 at rest on the ground.
- Step and platforms: defaults; all four.
- Ranges: 600 ticks. The case is fixed: the smallest approach speed is the hard one.
- Expected: the box stays at rest.
- Tolerance: it never moves faster than 0.02 m/s. Reason: a resting contact approaches at
  about `g h`, far below `RESTITUTION_SPEED` (1 m/s), so no bounce may be applied; what
  remains is the soft contact settling.
- Catches: restitution applied to resting contacts.
- Negative check: N-mutation (AT-08-10): apply restitution at every approach speed.
  N-oracle: a model that reflects the `g h` approach each tick must be rejected.

**AT-08-15. Contact events** (BRIEF 5.2; BC-22; found missing)
- Setup: scenes in which contacts begin, last and end for each reason: separation, body
  removed, body disabled, filter changed.
- Step and platforms: defaults; all four.
- Ranges: 2 to 50 bodies; 600 ticks; 3 seeds.
- Expected: begin, stay and end arrive in the documented order (`MATH.md` 13.1), once
  each. An end event is sent when a contact ends for any reason. Two runs give
  byte-identical event lists.
- Tolerance: none. Counts and order are exact.
- Catches: a missing end event when a body is removed; a second begin without an end
  between; order taken from a hash map.
- Negative check: N-oracle: event lists with one end event removed, and with two events
  swapped, must be rejected. N-mutation: send no end event on body removal.

**AT-08-16. Filters, triggers and kinematic bodies** (found missing)
- Setup: three small scenes: a filtered pair that crosses; a body that falls through a
  trigger; a kinematic body that moves into dynamic bodies.
- Step and platforms: defaults; all four.
- Ranges: speeds 0.5 to 10 m/s; sizes 0.1 to 1 m; all shape kinds.
- Expected: filtered pairs produce no contact and no event. Triggers report overlap and
  apply no impulse. A kinematic body pushes dynamic bodies and is not moved by them.
- Tolerance: the filtered and the trigger body follow the free-flight formula within
  AT-03-01's tolerance; the kinematic body is at `x0 + v t` within 4 ulp per tick. Reason:
  nothing may act on them.
- Catches: a trigger that pushes; a filter that stops the impulse and still sends events;
  a kinematic body slowed by what it hits.
- Negative check: N-mutation: treat a trigger as a solid shape. N-oracle: a kinematic body
  given a finite mass must be rejected.

### Phase 9. Islands, sleeping, stacks, piles

**Known limits that Phase 9 has to deal with (the user's decisions of 2026-12-04, D-023,
points 1 c and 3; unreviewed (fix run 6)).** In models, an engine built to `MATH.md` at
its defaults does not keep a tall stack of cubes standing: a stack of 0.5 m cubes stands
up to 12 cubes with `CONTACT_HERTZ` 30 (up to 19 at 60 Hz). Two tests run into that. Both
are judged as written, and neither is PROVISIONAL. The first is **AT-09-01, the stack of
15 cubes (O-5)**: expected to fail by tipping; the note is in the test, below. The second
is **KT-2's run with 20 cubes** (section 2), and with it AT-14-04, which runs KT-2 on
this engine: expected to fail at the settle step, by tipping. The roadmap is locked and
has no line for this. The reminder is also in `docs/STATUS.md` ("In Phase 9") and in
D-023. No contact softness and no rule of `MATH.md` was changed for either.

**A third known limit for Phase 9, named in the approval run (2026-12-05; review 5,
finding n2; unreviewed (approval run)).** KT-2's settle check takes each cube's settled
pose at the end of tick 60. With contacts at 20 Hz, the softest value of the list in
`MATH.md` 8.7, a stack is still sinking at tick 60, faster than the check's 0.01 m/s
(0.0117 m/s for 10 cubes and 0.037 m/s for 20 in review 5's model of the sink alone).
20 Hz is not this engine's default. KT-2 says so under "Why tick 60". The tick and the
check are unchanged.

**AT-09-01. 15-box stack** (G9.1)
- Setup: as KT-2 with n = 15. Settle 600 ticks. Then 1,000 ticks. With sleeping off and on.
- Step and platforms: defaults; all four.
- Ranges: the scene is fixed by the brief (15 cubes of 0.5 m). Varied runs, so that the
  scene cannot be special-cased: n 8 to 15; cube side 0.3 to 0.8 m; density 200 to
  5,000 kg/m^3; the same limits in millimetres. n stops at 15 because the limit does: a
  soft contact's rest depth grows with the number of boxes above it and does not depend
  on their size or mass (`MATH.md` 8.3; check script section G: 9.73 mm at n = 15 and
  11.39 mm at n = 18 with the proposed defaults).
- Expected: [PROPOSED] no box centre moves more than 2 mm during the 1,000 ticks; overlap
  never above 10 mm (overlap checker); no NaN. With sleeping on, the stack is asleep by
  tick 600 and then does not move at all.
- Tolerance: the 2 mm and 10 mm above. Why 10 mm: 2% of the box. `MATH.md` 8.3 shows a soft
  contact under the weight of 14 boxes rests about `28 g / w^2` deep: 7.7 mm at 30 Hz
  softness, 1.9 mm at 60 Hz. The solver defaults have to be chosen to meet 10 mm. It is
  not derived from them. Why 2 mm: a settled stack has no reason to move; 2 mm is under
  what a player sees as drift.
- Catches: one-point manifolds, no warm starting, forced sleep (sleeping off must pass too).
- Negative check: N-mutation: manifold cut to one point (AT-08-10). N-oracle: a trace that
  creeps 3 mm in the 1,000 ticks and a trace that rests 12 mm deep must be rejected.
- Known limit for Phase 9 (the user's decision of 2026-12-04, D-023, point 3; unreviewed
  (fix run 6)): **O-5. The engine as `MATH.md` specifies it is expected to FAIL this
  test.** All of this is from models and statics; no engine exists.
  - What the models say. With `CONTACT_HERTZ` 30 a stack of 0.5 m cubes stands up to 12
    cubes and tips over above that; this test's own scene has 15. Two models written
    apart from each other agree (check script U, `stack_run`; review 4's
    `review4_stack.py`), and so does a statics estimate: 10 cubes rest, 12 creep 15 to
    19 mm in the 1,000 ticks, 13 and 15 fall over.
  - Why. A soft contact point is a spring whose stiffness comes from the mass at the
    point and not from the load on it (`MATH.md` 8.2 and 8.3). So each interface is a
    soft hinge, the hinges do not get stiffer with the weight above them, and a tall
    stack buckles. The friction rule is not the cause.
  - The varied runs go past the stable height as well. By review 4's statics the tallest
    stable stack at 30 Hz is 10 cubes of 0.3 m, 12 of 0.5 m and 14 of 0.8 m; density
    drops out. The ranges here go to 15 cubes at every side.
  - A stiffer contact alone does not pass it in the models. At 45 Hz the 15 cubes stand
    and move 5.8 to 9.3 mm in the 1,000 ticks, against the 2 mm; in review 4's longer
    run they come to rest later (0.04 mm in the fourth 1,000 ticks). At 60 Hz they
    move about 20 mm in every 1,000 ticks and do not come to rest; neither model
    explains that. `MATH.md` has neither value as a default.
  - What was NOT done, as the user ordered: the contact softness is unchanged and so is
    every rule of `MATH.md`. No limit, range or number of this test changed, and no
    case was taken out.
  - **This test is judged as written. It is not on the table of section 1.** A failure at gate G9.1 is
    a failure and is reported as one. Phase 9 has to deal with it: either the solver
    and settings that gate G8.1 chooses do better than these models, or the user
    decides what changes. Scene 1 of `MATH.md` 8.7 is the same stack, so the
    prototypes of Phase 8 will show it first. KT-2's stack of 20 cubes tips for the
    same reason (section 2, KT-2).

**AT-09-02. High mass ratio stacks** (G9.2)
- Setup: a heavy box on a light one, on the ground of KT-2; and a 10-box stack with the
  heaviest on top. 600 ticks.
- Step and platforms: defaults; all four.
- Ranges: mass ratios 1, 10, 100, 1,000.
- Expected: [PROPOSED] must pass at 10:1: the limits of AT-09-01. At 100:1: no NaN, speeds
  below 0.05 m/s after 600 ticks, overlap at most 50 mm (10% of the light box).
  Reported: the first ratio at which each limit is broken, and the overlap at every ratio.
- Tolerance: the limits above. Reason: a soft contact rests deeper in proportion to its
  load (`MATH.md` 8.3), so the limit at 100:1 is wider, and 1,000:1 is reported and not
  required.
- Catches: a solver that explodes, sinks without limit or returns NaN at large ratios.
- Negative check: N-oracle: traces with one NaN, with a speed of 0.1 m/s left at the end,
  and with 60 mm of overlap. Each must be rejected.

**AT-09-03. Wake rules** (G9.3)
- Setup: a sleeping stack of boxes. Remove the bottom box, or move it, or shrink it, or
  change its filter. Also: an awake body touches a sleeping one; the user applies a force,
  an impulse or a velocity; a joint is removed; a moving kinematic body touches a sleeper.
- Step and platforms: defaults; all four.
- Ranges: 2 to 15 boxes.
- Expected: every box above is awake within one tick and falls (after 30 ticks each has
  dropped by `g t^2 / 2`, or it has landed again). An awake body touching a sleeping one
  wakes its whole island; a force, impulse or velocity set by the user wakes; a joint
  removed wakes both sides; a moving kinematic body wakes what it touches.
  Added in the fix run (review finding R5; unreviewed): when the stack falls asleep no
  contact end event is sent and `touching_pairs` lists the same pairs as before. A
  sleeping stack woken by the user's wake call and stepped once has every box's speed
  under 0.02 m/s at the end of that tick.
  Added in fix run 2 (review 2, finding N3; unreviewed (fix run 2)): a joint with
  collision off (the default) is made between two boxes of the sleeping stack that touch.
  After the next tick that pair has had one contact end event, `touching_pairs` no longer
  lists it, and both boxes are awake. With collision on, nothing changes: no event, the
  pair is still listed, the stack still sleeps.
- Tolerance: the drop within 10%. Reason: the integrator's own gap from `g t^2 / 2` is one
  part in 30 after 30 ticks, and waking one tick late is two parts in 30. [PROPOSED] The
  0.02 m/s. Reason: a box that has no contact in its first awake tick gains
  `g h_tick` = 0.16 m/s, eight times the limit. Whether the limit also catches lost
  stored impulses is not known; AT-09-05 covers those bit for bit.
- Catches: Jolt's documented rule (removal does not wake neighbours); manifolds of
  sleeping pairs that are dropped, so that sleep sends end events and a woken island is
  solved for one tick without its contacts (review R5).
- Negative check: N-mutation: do not wake the neighbours of a removed body. The stack then
  hangs in the air and the drop rule fails. N-mutation: drop the manifolds of pairs that
  are not in the pair list. Falling asleep must then send end events, and the woken
  boxes must reach about 0.16 m/s in their first tick. Added in fix run 2 (unreviewed (fix
  run 2)): N-mutation: carry a manifold over without asking whether a joint disables the
  pair (`MATH.md` 12 as it was). The jointed pair must then stay in `touching_pairs`.

**AT-09-04. 5,000-body pile** (G9.4)
- Setup: 5,000 mixed bodies dropped into a box container over 10 s; run until asleep or
  60 s.
- Step and platforms: 60 Hz; all four.
- Ranges: spheres, boxes, capsules, hulls; 0.1 to 0.5 m; 3 seeds, one pile each; and one
  more pile per seed with a body count drawn from 3,000 to 4,999.
- Expected: no NaN; no body outside the container; the pile is asleep at the end.
  Measured and reported separately: step time while awake, step time asleep, memory. No
  pass limit on time here (that is G15.4).
- Tolerance: [PROPOSED] no body faster than 30 m/s at any tick; once settled, overlap at
  most 20 mm. Reason: free fall from the spawn height gives 14 m/s, so 30 m/s is twice
  what gravity can give; 20 mm is a product judgement (section 10).
- Catches: a pile that explodes, leaks through the container or never comes to rest.
- Negative check: N-oracle: traces with one body at 40 m/s, with one body outside the
  container, and with 25 mm of overlap after settling. Each must be rejected.

**AT-09-05. Sleep and warm-start state survive save and restore** (G9.5)
- Setup: a pile with one part asleep and one part awake. Save; restore; replay.
- Step and platforms: defaults; all four.
- Ranges: 50 to 500 bodies; save tick random; both snapshot kinds; 3 seeds.
- Expected: hashes equal. Wake the restored sleeping stack: its first-tick speeds equal
  the uninterrupted run's.
- Tolerance: none. Bit equality.
- Catches: sleep timers, manifolds or stored impulses left out of the snapshot.
- Negative check: N-mutation: leave the stored contact impulses out of the snapshot
  writer. The first-tick speeds then differ.

**AT-09-06. Soak and fuzz** (BRIEF section 9; found missing as a named test)
- Setup: random create, destroy, set-state, force and query calls on small worlds, with
  capacity errors answered by `reserve`. The fuzzer keeps its own list of live handles
  and checks every returned code against it.
- Step and platforms: defaults; all four.
- Ranges: 1e6 ticks in total; worlds of 1 to 200 bodies; the call mix comes from the seed.
- Expected: no panic, no NaN, no endless loop, memory in use does not grow after warm-up.
- Tolerance: none.
- Catches: crashes on call orders no other test uses; leaks; use of a stale handle.
- Negative check: the run must reach every kind of call and every error code at least
  once, or it fails as too easy. N-mutation: accept stale handles; the fuzzer's own list
  must then disagree.

### Phase 10. Continuous collision

The envelope [PROPOSED] (`MATH.md` 10.4): body thickness at least 5 cm in every direction;
linear speed up to 100 m/s; spin up to 50 rad/s; against static shapes and meshes of any
thickness, including a single triangle; against kinematic bodies moving up to 20 m/s;
against a dynamic body only when one of the two is marked as a bullet: a bullet against a
dynamic body moving up to 5 m/s (this last limit was missing here; fix run, review finding
R16).

**Pass-through** means: at the end of some tick the body's centre is on the far side of the
surface it started in front of, or its overlap with a static shape exceeds 20 mm.

**AT-10-01. Matrix against static shapes and meshes** (G10.1)
- Setup: one body is launched at a static wall or mesh.
- Step and platforms: 60 and 120 Hz; all four.
- Ranges: speed 1 to 100 m/s; body size 0.05 to 1 m (spheres, boxes, capsules, hulls);
  wall thickness 0 (triangle) to 0.5 m; angle 0 to 85 degrees from the normal; spin 0 to
  50 rad/s; start distance random within one tick of travel; at least 1e5 cases.
- Expected: 0 pass-throughs. The body also arrives at the wall when physics says: arrival
  tick within 1 of `distance / speed`.
- Tolerance: none on pass-throughs. One tick on arrival. Reason: a swept body can lose up
  to one tick of travel at a hit (`MATH.md` 10.5).
- Catches: speed capping (the arrival rule), discrete-only detection, a sweep threshold
  that leaves a band of speeds with neither a contact row nor a sweep (review R4).
- Negative check: N-oracle: a discrete-only model must tunnel in the same matrix (the
  check script gives 3.6 m/s as the first failing speed for a 5 cm ball and a 2 cm wall).
  N-mutation: sweep a body only when it moves more than `0.5 r_min` in a tick (the first
  text's rule). A 1 m cube at 14.9 m/s that starts a tick 21 mm from the wall must then
  end it 227 mm inside (check script J; the model finds 13 such cases in 5,125).

**AT-10-02. Fast dynamic against dynamic** (G10.2)
- Setup: a bullet body (a sphere) is fired at a free box, along the normal of one of its
  faces and through its centre of mass, so the box does not start to spin; no gravity.
  The whole scene is turned by a random rotation.
- Step and platforms: 60 and 120 Hz; all four.
- Ranges: bullet speed `u1` 10 to 100 m/s; box 0.1 to 1 m. Added in the fix run (review
  finding R16; unreviewed): bullet 0.05 to 0.3 m; masses `m1` (bullet) 0.1 to 10 kg and
  `m2` (box) 0.1 to 50 kg; restitution `e` 0 to 1; the box moves along the same line at
  `u2` from -5 to 5 m/s (toward the bullet or away from it; 5 m/s is the envelope's
  limit).
- Expected: it hits in every case. The first text did not define by how much the box's
  momentum must change. It is the amount for two bodies that meet through their centres:
  the box's momentum along the line changes by `m1 m2 (1 + e) (u1 - u2) / (m1 + m2)`, and
  the bullet's by the opposite amount (check script J).
- Tolerance: within 5%. Reason: [PROPOSED] the hit is spread over two ticks (the sweep
  stops the bullet 5 mm short, the rows and the bounce act in the next tick) and a soft
  row leaves a small error; a bullet that passes through changes the box's momentum by
  nothing, which is an error of 100%.
- Catches: a bullet flag that does nothing (the bullet passes through and the box's
  momentum does not change).
- Negative check: N-oracle: a discrete-only model, in which the bullet passes through the
  small boxes, must be rejected.

**AT-10-03. Ghost-contact side effects** (G10.3)
- Setup: a body flies past a corner or over a ledge, never touching.
- Step and platforms: 60 and 120 Hz; all four.
- Ranges: clearance 1 to 50 mm; the bodies and speeds of AT-10-01.
- Expected: the body's free path (a straight line, or the free-fall formula).
- Tolerance: [PROPOSED] its speed changes by less than 1% and its path bends by less than
  0.5 degree when the clearance is above the speculative margin (20 mm); below it, the
  deviation is measured and reported with a bound of 5%. Reason: a speculative row may
  act only when the approach in one step would close the gap, which cannot happen on a
  path that clears the corner by more than the margin.
- Catches: speculative rows that act like touching contacts; an oversized margin.
- Negative check: N-mutation: remove the gap term from the speculative row, so that it
  stops any approach inside the margin. The body is then deflected at the corner.

**AT-10-04. The envelope is documented** (G10.4)
- Setup: a script reads the README's section on continuous collision and the range limits
  in the test files of AT-10-01, AT-10-02 and AT-10-08. Cases outside the envelope are
  also run.
- Step and platforms: 60 and 120 Hz; all four.
- Ranges: outside cases: speed 200 m/s, 1 cm bodies.
- Expected: the README section exists and each number in it is a range limit of one of
  those tests: AT-10-01 for static shapes and meshes (thickness, speed, spin), AT-10-08
  for kinematic bodies (20 m/s), AT-10-02 for a bullet against a moving dynamic body
  (5 m/s). The first text read AT-10-01 only (fix run, review finding R16). The outside
  cases are run and their pass-through rate is reported, with no pass limit.
- Tolerance: none. The numbers are compared as written.
- Catches: a README that promises more than is tested (CLAUDE.md rule 18).
- Negative check: N-mutation: change one number in a copy of the README. The comparison
  must fail.

**AT-10-05. Nothing depends on frame rate** (G10.5)
- Setup: AT-10-01's scenes under the host loops of KT-3 part A.
- Step and platforms: 60 Hz ticks; all four.
- Ranges: 100 cases of AT-10-01 per seed; the five host loops.
- Expected: identical hashes at every tick number.
- Tolerance: none. Bit equality.
- Catches: a sweep or a substep count that depends on the frame length.
- Negative check: N-oracle: a variable-`dt` loop in the support folder must give different
  hashes (as AT-03-07).

**AT-10-06. Speed gained inside a tick** (G10.6)
- Setup: a resting body sits next to a thin static wall. A heavier body, marked as a
  bullet, hits it toward the wall, face to face and through both centres. The bullet mark
  was added in the fix run (review finding R16; unreviewed). Without it nothing sweeps the
  heavy body against the resting one. In the check script's model of the first text
  (section J) its centre passes the resting body's centre, or it never touches it, in 752
  of 20,000 cases, and "0 pass-throughs" is then true without a hit.
- Step and platforms: 60 and 120 Hz; all four.
- Ranges: resting body 0.1 to 0.5 m, 1 to 20 mm from a 1 cm wall; the other body 10 to 100
  times heavier, at 5 to 50 m/s; restitution 0 (the default) to 0.5.
- Expected: 0 pass-throughs of the resting body through the wall. Added in the fix run
  (unreviewed): the heavy body's centre never passes the resting body's centre; and the
  hit happens: in a twin run without the wall the resting body's momentum changes by the
  amount of AT-10-02's formula.
- Tolerance: none on the pass-throughs and on the order of the centres. The twin run:
  AT-10-02's 5%.
- Catches: a sweep decided from the speed at the start of the tick, when the body was
  still at rest.
- Negative check: N-mutation: decide the sweep from the start-of-tick velocity. The
  resting body must then pass through the wall in some cases.

**AT-10-07. Fast rotation** (BRIEF section 9)
- Setup: a spinning bar is moved slowly toward a thin wall and toward a post.
- Step and platforms: 60 and 120 Hz; all four.
- Ranges: bar 2 m by 5 cm; spin 10 to 50 rad/s; post 5 cm.
- Expected: it never ends a tick with the post or wall on the other side of the bar (the
  checker tracks which side each end is on); contact begins at the oracle's first-touch
  time.
- Tolerance: within one tick of the first-touch time. Reason: `MATH.md` 10.5 (a).
- Catches: a straight-line cast that ignores rotation.
- Negative check: N-oracle: a sweep model that uses the linear motion only. The bar's end
  moves up to 0.83 m per tick, so it must be seen to pass the post.

**AT-10-08. A fast kinematic body** (G10.4, the envelope's kinematic line; `MATH.md` 10.1)
- Setup: a kinematic plate moves at a constant velocity toward a body that rests with no
  gravity and nothing behind it. A second body sits beside the plate's path and is never
  touched. (Added in the fix run for review findings R3 and R16; unreviewed.)
  **Written out in fix run 2 (review 2, finding N8; unreviewed (fix run 2)).** The plate
  is a box 0.1 m thick whose face is a square of side 6 m. The face's normal and the
  plate's velocity are +x, and the plate does not turn. The pushed body starts with its
  centre of mass on the plate's axis, the line through the middle of the face along +x.
  The second body is a sphere of radius 0.1 m and 1 kg: dynamic, awake, at rest. Along x
  its centre lies between the plate's face and the pushed body's centre of mass as they
  start, so the plate passes it in the first two ticks. Sideways it lies outside the
  square column that the face sweeps, by its clearance: the smallest distance between
  the sphere and that column. Friction is 0.5 on all three bodies.
  **Why the pushed body cannot reach the sphere** (INFERENCE; arithmetic in check script
  S). The face is flat, so every push on the body is along +x, and friction is at most
  0.5 of the push (`MATH.md` 9.1). So the body's sideways speed is never above half its
  forward speed, and its centre of mass stays inside a cone of slope 0.5 that opens
  forward from where it started. The sphere is behind that start and 3 m or more from
  the axis. The centre of mass therefore stays at least 2.67 m from the sphere, and no
  point of a body that fits in a 1 m cube is farther than 1.73 m from its centre of
  mass: 0.94 m or more stay between the two. This holds for any orientation of the
  pushed body. (Fix run 2's text ended here with "This test does not say what that
  orientation is". From fix run 3 on it does: the next paragraph.)
  **How the pushed body is turned, stated in fix run 3 (open point O-3; the user's
  decision of 2026-12-03, D-020; unreviewed (fix run 3)).** The pushed body is **square
  on** to the plate and is not turned in any other way. Sphere: nothing to state. Box:
  its edges are along the world axes, so one face is parallel to the plate's face.
  Capsule: its axis is along z, parallel to the plate's face, so it meets the plate
  along its side. Hull: the convex hull of two rectangles with sides along y and z, one
  in each of two planes of constant x, both centred on the plate's axis; the one nearer
  the plate is the face that meets it. Every extent is drawn from "Ranges". With the centre
  of mass on the plate's axis, the part of the body that meets the plate is centred on
  the push. Of the three ways fix run 2 listed, this is the one that needs no new
  number. A limit on the body's spin would be a new number, and the model shows that
  spin does not tell the cases apart. Keeping the speed rule for every orientation does
  not hold: in check script T a box turned at random is outside it in 210 of 389
  modelled cases. **A body that is turned is not in this test** (section 10, item 17).
- Step and platforms: 60 and 120 Hz; all four.
- Ranges: plate speed 1 to 20 m/s; body 0.05 to 1 m (sphere, box, capsule, hull), 0.1 to
  100 kg; start distance random within two ticks of the plate's travel; restitution 0;
  the second body's clearance from the path 1 mm to 0.5 m; at least 1e4 cases.
  (Fix run 2, N8: the sizes are full extents, so every body fits in a 1 m cube; "the
  path" is the column of the setup.)
- Expected: 0 pass-throughs (the definition above; the surface is the plate's face).
  30 ticks after first contact the body is ahead of the plate, and its speed along the
  plate's normal is the plate's speed. The second body, when its clearance is above
  20 mm plus the plate's travel in one tick, keeps a velocity of exactly zero. Closer
  than that, its largest speed is measured and reported with no limit.
  Added in fix run 2 (N8; unreviewed (fix run 2)): over the whole run the distance
  between the pushed body's centre of mass and the sphere, measured by the test from the
  recorded poses, is at least 2.67 m. Less means the body got more sideways impulse than
  friction allows, and then the sphere's rule shows nothing.
  Added in fix run 3 (O-3; unreviewed (fix run 3)): First contact is the first tick at
  whose end the pushed body's velocity is not zero. The body starts at rest and nothing
  else acts on it, so that is the first tick in which the plate pushed it. The term had
  no definition before, and it needs one: the row of `MATH.md` 10.1 pushes the body
  before the two touch, and a point that was pushed in one substep can end the tick
  with no stored impulse. The pushed body's spin 30 ticks after first contact is
  measured and reported, with no limit.
- Tolerance: none on pass-throughs. [PROPOSED] The speed is at least 0.98 of the plate's
  and at most the plate's plus 0.1 m/s. (From fix run 4 on, unreviewed (fix run 4): the
  "at most" is judged for the sphere only. For the box, the capsule and the hull it is
  PROVISIONAL: the last paragraph of this field and the line after it.)
  Reason: with restitution 0 and a pusher of
  unlimited mass the body can only take the plate's speed. A body that is hit square on
  also does not turn: after the hit every point of the part that touches moves with the
  plate. More than the plate's speed means the pair overlapped and was pushed out, or a
  stored impulse was applied twice.
  **The rule checked in a model of the scene (fix run 3, open point O-3; the user's
  decision D-020; unreviewed (fix run 3)).** Until fix run 3 this reason cited "the
  check script's one-dimensional model gives 1.0000". Check script T now has the scene
  in three dimensions: the rows of `MATH.md` 8.4 in the order of 8.5 with one pass per
  substep (8.6), friction 0.5 by 9.1 to 9.3, the pass of 9.6, the margin of 10.1; no
  sweep; 300 cases of each shape, square on, at 60 and 120 Hz. What it shows:
  - Sphere (one contact point): 0 of 300 outside the rule. 1.000000 of the plate's
    speed, no spin, no overlap, as in one dimension.
  - The lower bound, every shape: it holds. The lowest speed is 0.9998 of the plate's
    (lowest 0.9998 in 1,200 cases), and the body is ahead of the plate.
  - **The upper bound, box, capsule and hull: the model does NOT support it for the
    solver as `MATH.md` writes it.** 107, 109 and 90 of 300 are more than 0.1 m/s above
    the plate's speed, by up to 2.15 m/s (1.156 of the plate's speed), and they spin at
    up to 18.8 rad/s although they are hit square on. With the plate at 1 to 2 m/s it
    is 10 of 450: the excess is a share of the plate's speed.
  - Why, in the model: with 64 solve and relax passes per substep and no pass of 9.6
    for this pair, 0 of 120 are outside and none is more than 0.017 m/s above the
    plate's speed. So the rule is right for the scene, and the miss is the solver's:
    one pass per substep does not take back all of the stored impulse that 8.5 applies
    again in each substep (107 of 300 with one pass and no pass of 9.6), and the pass
    of 9.6 is run for a pair with restitution 0 (11 of 300 with 16 passes and that
    pass).
  **The rule was not widened, and no shape was taken out of it.** Either would make
  the test pass by changing the test. As this test and `MATH.md` 8.5, 8.6 and 9.6
  stand, the model says the engine as specified fails this rule for about a third of
  the boxes, capsules and hulls. That is the new open point O-4 (section 10, item 17),
  and it is the user's to settle. A model is not an engine: Phase 8's prototypes will
  show whether a real one does this.
  **The model run again in fix run 5 (unreviewed (fix run 5)).** Check script T uses the
  friction rule of `MATH.md` 9.1, which the user had replaced on 2026-12-04 (D-022). The
  numbers above are fix run 3's, with the friction rule of that run. With the rule as it
  is now the same model gives: sphere 0 of 300; box, capsule and hull 108, 109 and 89 of
  300 above the upper bound (306 of 900), by up to 2.20 m/s (1.156 of the plate's
  speed), with spin up to 32.3 rad/s; the lower bound holds for every shape; 109 of 300
  with one pass and no pass of 9.6, 11 of 300 with 16 passes and that pass; a box turned
  at random is outside the rule in 225 of 400 cases. Nothing of this test changed in fix
  run 5. O-4 is as open as it was, and the friction rule is not its cause.
  **Which shapes each bound is judged for (fix run 4; the user's decision of 2026-12-04,
  D-021, point 1: option (d) with a safeguard; unreviewed (fix run 4)).** The lower
  bound, 0.98 of the plate's speed, is judged for all four shapes. The upper bound, the
  plate's speed plus 0.1 m/s, is judged for the sphere only. For the box, the capsule
  and the hull the upper bound is **PROVISIONAL**. Neither number changed, and no rule
  of the solver changed: `MATH.md` is what fix run 3 left. So the paragraph before this
  one is fix run 3's and still describes the model; what it calls open is decided for
  now, and Phase 8 has to finish it.
- PROVISIONAL (fix run 4; the user's decision of 2026-12-04, D-021, point 1; unreviewed
  (fix run 4)): **the upper speed bound for the box, the capsule and the hull.** Until
  Phase 8 has set it, the test measures how far above the plate's speed each of these
  bodies is 30 ticks after first contact, and reports for each of the three shapes the
  number of cases above the plate's speed plus 0.1 m/s and the largest excess. A value
  above the bound is not a failure of this test, and a value below it is not a pass
  that anything is claimed from (section 1, "PROVISIONAL limits and cases"). Everything
  else is judged for these shapes as for the sphere: 0 pass-throughs, ahead of the
  plate, the lower bound, the 2.67 m, the second body. Reason: in the model the solver
  as `MATH.md` 8.5, 8.6 and 9.6 write it leaves 306 of 900 such bodies above the bound;
  a model is not an engine; and the user decided not to change the solver and not to
  widen the bound on that evidence. **Phase 8 must settle it:** from the prototypes of
  gate G8.1 it sets the final upper bound for these three shapes, or keeps this one;
  the user decides, DECISIONS.md records it, and this line and the row in section 1
  are then removed. This test is run at the Phase 10 gate, so the bound is final before
  the test is first judged.
- Catches: a kinematic body that passes through slow bodies because only the slow body's
  own motion decides the sweep (review R3 c); a pair margin that ignores a kinematic
  body's speed; a margin so long that it moves bodies the plate never reaches.
- Negative check: N-mutation: remove `reach_K` from the pair margin. A plate at 20 m/s
  must then end ticks up to about 0.3 m inside the body, and beyond the centre of the
  small ones (check script J: 301 mm; 201 of 3,000 cases).

**AT-10-09. A swept body in contact keeps its motion** (G10.1, G10.3; `MATH.md` 10.2)
- Setup: a body slides without friction, or a ball rolls without slipping (friction 0.5,
  started with the matching spin), on flat ground: one box, and a flat mesh of many
  triangles. It starts at its rest depth. (Added in the fix run for review finding R3;
  unreviewed.)
- Step and platforms: 60 and 120 Hz; all four.
- Ranges: speed 3 to 30 m/s, so every case moves more than the sweep threshold in a tick;
  body 0.05 to 1 m (sphere, box, capsule, hull); triangles 0.1 to 2 m; 2 s; 1,000 cases.
  **Rolling cases** (changed in fix run 2, review 2 finding N5; unreviewed (fix run 2)):
  speed 3 to 25 m/s, and the ball's radius is at least `v / (50 rad/s)`, so that its spin
  `v / r` stays inside the envelope of `MATH.md` 10.4 (50 rad/s). The sizes above are
  full extents, so the largest ball has a radius of 0.5 m and can roll at 25 m/s. As
  first written a ball of 0.05 m could roll at 30 m/s: 1,200 rad/s, 24 times the
  envelope, where nothing is promised. The sliding cases are unchanged.
- Expected: the distance covered after 2 s is `v t`: no force acts along the ground. The
  sweep counter shows the body was swept in every tick, so the test is about swept
  bodies.
- Tolerance: [PROPOSED] 0.5% of the distance. Reason: only rounding acts along the ground.
  A body that is put back at its start pose in every tick covers nothing, and one that
  is stopped at a seam loses up to a tick each time.
- Catches: a sweep that stops a body already in contact (review R3 a); a sweep that stops
  a body at the flat seams of a mesh.
- Negative check: N-mutation: remove the "already in contact" case of `MATH.md` 10.2, so
  the full shape is advanced against a shape it touches. The body must then stay where it
  started (check script J: 1,899 of 2,000 sliding boxes).

### Phase 11. Unity alpha (your machine)

**AT-11-01. ABI version and header** (G11.1)
- Setup: the built library and the generated C header; and a host compiled against a
  header whose version constant differs.
- Step and platforms: no stepping; the three native platforms in CI, and Unity on your
  machine.
- Ranges: the other version is one lower, one higher, 0 and the largest value.
- Expected: `phys_abi_version()` equals the constant in the generated C header; a host
  compiled against another version gets `VersionMismatch` from `phys_world_create`.
- Tolerance: none.
- Catches: a header and a library that have drifted apart; a create call that does not
  compare versions.
- Negative check: N-mutation: remove the version comparison from `phys_world_create`.

**AT-11-02. Batched transforms, no per-frame garbage** (G11.4)
- Setup: a C# test steps 1,000 bodies for 600 frames and reads all transforms with one call
  per frame.
- Step and platforms: 60 Hz; your machine (Windows x86_64, Unity 6000.3).
- Ranges: the case is fixed (1,000 bodies, 600 frames); the bodies' start states are
  random.
- Expected: `GC.GetAllocatedBytesForCurrentThread()` does not change after warm-up. You
  confirm the same in the Unity profiler.
- Tolerance: none. 0 bytes.
- Catches: one call across the boundary per body; arrays allocated every frame.
- Negative check: N-oracle: a C# loop that allocates one array per frame must move the
  counter.

### Phase 12. Joints

**AT-12-01. Joint behaviour** (G12.1)
- Setup: five parts. (a) Ball-socket and hinge pendulums. (b) A distance joint with a
  swinging body. (c) Cone and twist limits driven against the limit. (d) A motor. (e) A
  joint loaded past its break force.
- Step and platforms: 60 Hz with default substeps, and 120 Hz for the convergence part;
  all four.
- Ranges: length 0.2 to 3 m; start angle 5 to 150 degrees; rod, box and sphere bobs; the
  distance joint's body 1 to 50 kg.
- Expected: (a) period `4 sqrt(L_eff / g) K(sin^2(theta0 / 2))`, `L_eff = I_pivot / (m d)`
  (`MATH.md` 11.6; check script section M). (b) The length is kept. (c) The angle stays
  inside the limit. (d) The motor reaches the target speed; its torque is never above its
  limit (measured from angular acceleration, as in KT-3 part B). (e) The joint breaks in
  the tick after the reaction first exceeds the limit, not before; a break event is sent
  once.
- Tolerance: (a) 1% at 60 Hz with default substeps, and the error shrinks with the step;
  amplitude loss under 2% per swing. (b) Length error under 1 mm. (c) The angle never
  passes the limit by more than 1 degree. Reason: joint rows are soft and then relaxed
  (`MATH.md` 11.1), so a small error is expected and a growing one is not.
- Catches: a joint that drifts apart; stabilisation that eats the swing; a motor above its
  torque limit; a break that fires early or twice.
- Negative check: N-oracle: the small-angle period `2 pi sqrt(L / g)` must be rejected
  above 30 degrees (at 150 degrees the true period is 1.762 times it), and a point-mass
  length in place of `L_eff` must be rejected for rod and box bobs.

**AT-12-02. Joint error under load** (G12.2)
- Setup: a chain of 10 bodies hanging from a fixed point, with a heavy last body.
- Step and platforms: defaults; all four.
- Ranges: mass ratios 1, 10, 100, 1,000.
- Expected: [PROPOSED] must pass: anchor separation at most 5 mm at 10:1 and 20 mm at
  100:1 after 2 s, with no growth over the next 10 s. Reported: every ratio, and the
  first that fails.
- Tolerance: the limits above. They are product judgements (section 10). What they leave
  (fix run, review finding R12): at the proposed joint softness of 60 Hz the sag alone is
  2.48 mm at 10:1 and 14.91 mm at 100:1, before motion and lever arms; at 1,000:1 it is
  139 mm (`MATH.md` 8.3; check script G). The limits are not changed.
- Catches: joints that stretch without limit under load.
- Negative check: N-oracle: a trace that stretches by 1 mm per second must be rejected by
  the no-growth rule.

**AT-12-03. Ragdoll spawned overlapping a wall** (G12.3)
- Setup: a 15-body ragdoll is created partly inside a static wall.
- Step and platforms: defaults; all four.
- Ranges: 10% to 80% of its volume inside the wall; 200 random poses.
- Expected: [PROPOSED] it ends on one side of the wall, at rest; joint error back under
  5 mm within 2 s.
- Tolerance: [PROPOSED] no body faster than 5 m/s at any tick. Reason: push-out 3 m/s +
  fall.
- Catches: unbounded push-out; a ragdoll that explodes or is left across the wall.
- Negative check: N-oracle: a model that removes the whole overlap in one tick must be
  rejected in the deep cases (it moves a body at more than 5 m/s).

**AT-12-04. Joint state survives save and restore** (G12.4)
- Setup: as AT-03-08 with every joint type, saved mid-swing, at a limit, with a motor
  running, and one tick before a break.
- Step and platforms: defaults; all four.
- Ranges: those of AT-03-08; the pendulums of AT-12-01.
- Expected: after restore and replay the hashes equal the uninterrupted run's.
- Tolerance: none. Bit equality.
- Catches: stored joint impulses, motor state or break bookkeeping left out of the
  snapshot.
- Negative check: N-mutation: leave the joints' stored impulses out of the snapshot
  writer.

**AT-12-05. Joint yank next to a thin wall** (G12.5)
- Setup: a body next to a thin static wall is jointed to a second body, which is thrown
  toward the wall's far side.
- Step and platforms: 60 and 120 Hz; all four.
- Ranges: a 0.1 to 0.5 m body 1 to 20 mm from a 1 cm wall; throw speed 5 to 30 m/s.
- Expected: 0 pass-throughs.
- Tolerance: none.
- Catches: speed that a joint adds inside a tick, with the sweep decided at its start.
- Negative check: N-mutation: decide the sweep from the start-of-tick velocity (as
  AT-10-06).

**AT-12-06. Joint capacity** (BRIEF section 9, "push each limit"; `ARCHITECTURE.md` 8;
added in the fix run for review finding R20; unreviewed; no gate item of its own)
- Setup: a world with a small joint capacity and bodies to connect.
- Step and platforms: defaults; all four.
- Ranges: joint capacity 1 to 1,024; every joint kind of `MATH.md` 11, the grab joint
  included; 3 seeds.
- Expected: creating one joint past the capacity returns `CapacityExceeded` with the kind
  and the number needed and changes nothing: the state hash is the same, and the next 60
  ticks equal those of a twin world in which the call was never made. After `reserve`
  with that number the same call succeeds, and the run equals one that had the larger
  capacity from the start.
- Tolerance: none. Reason: refused means unchanged, bit for bit.
- Catches: a joint dropped without a word; a joint written half-way (one body's list has
  it and the other's does not).
- Negative check: N-mutation: return success without storing the joint.

### Phase 13. Co-op toolkit

**AT-13-01. Carry: same state at any frame rate** (G13.1)
- Setup: KT-3 part A on this engine at shipped defaults, built through `phys_toolkit`.
- Step and platforms: 60 Hz ticks under the five host loops; all four.
- Ranges: the scene is fixed by D-002. Varied runs: cube side 0.3 to 0.8 m; mass 5 to
  40 kg; circle radius 0.5 to 1.5 m; the same rule.
- Expected: KT-3 part A's pass rule. And for this engine (fix run 2, review 2 finding
  N10; unreviewed (fix run 2)): the state hash of the whole world (`DETERMINISM.md` 5) is
  the same at every tick number from 0 to 600 in all five runs. Those are D-002's own
  words for this test; KT-3 judges the cube's state because an outside engine has no
  such hash (Diff-14).
- Tolerance: none. Bit equality.
- Catches: as KT-3 part A (section 2).
- Negative check: as KT-3 (section 2).

**AT-13-02. Carry: force limit and no energy blow-up** (G13.2)
- Setup: KT-3 parts B and C on this engine at shipped defaults.
- Step and platforms: 60 Hz; all four.
- Ranges: the scenes are fixed by D-002. Varied runs: cube side `s` 0.3 to 0.8 m, with the
  anchors scaled by `s / 0.5`; mass `m` 5 to 40 kg; force limit 20 N per kg of `m` (the
  fixed scene's ratio); part C's limit becomes 1% of `m (1 m/s)^2 / 2`. The model of the
  check script passes these too (section O).
- Expected: the pass rules of KT-3 parts B and C. The engine's own reported joint force
  must also stay within the limit in the opposing cases.
- Tolerance: those of KT-3 parts B and C.
- Catches: as KT-3 parts B and C (section 2).
- Negative check: as KT-3 (section 2).

**AT-13-03. Carry: pressed into a wall** (G13.3)
- Setup: KT-3 part D on this engine at shipped defaults.
- Step and platforms: 60 Hz; all four.
- Ranges: the scene is fixed by D-002. Varied runs: cube side 0.3 to 0.8 m, starting with
  the same 0.25 m gap; mass `m` 5 to 40 kg; force limit 20 N per kg of `m`; the same
  limits in millimetres (the rest depth of a soft contact depends on force over mass:
  `MATH.md` 8.3).
- Expected: KT-3 part D's pass rule.
- Tolerance: that of KT-3 part D, plus: [PROPOSED] the overlap in ticks 0 to 119 never
  exceeds 20 mm. Reason: the impact is not judged by the kill test; a product needs a
  limit there too (section 10).
- Catches: as KT-3 part D (section 2).
- Negative check: as KT-3 (section 2).

**AT-13-04. Ragdoll dragged through a doorway** (G13.4)
- Setup: the AT-12-03 ragdoll is pulled by one hand through a doorway in a static wall.
- Step and platforms: defaults; all four.
- Ranges: a 0.8 m doorway; pull speed 1 to 4 m/s; a 400 N grab; start poses random.
- Expected: [PROPOSED] no pass-through of the wall; joint error back under 5 mm within 1 s
  of stopping.
- Tolerance: [PROPOSED] joint error never above 20 mm. It is a product judgement
  (section 10).
- Catches: ragdolls that stretch (PROBLEMS.md P08); limbs pulled through the door frame.
- Negative check: N-oracle: a trace with a joint error of 25 mm, and a trace with one
  limb's centre on the far side of the wall, must be rejected.

**AT-13-05. Rope** (G13.5)
- Setup: two bodies joined by a rope of length L (one distance limit, `MATH.md` 11.4).
- Step and platforms: defaults; all four.
- Ranges: L 0.5 to 10 m; mass ratios up to 10:1 must pass; limits beyond 10:1 are measured
  and stated.
- Expected: the distance never exceeds L; a slack rope applies no force (free-fall
  oracle).
- Tolerance: the distance exceeds L by no more than 5 mm; the slack part within AT-03-01's
  tolerance. Reason: a rope is one soft row (`MATH.md` 11.1).
- Catches: a rope that pushes like a rod; a rope that stretches.
- Negative check: N-oracle: a rod model (a distance held from both sides) must be rejected
  by the slack part.

**AT-13-06. Character move-and-slide, with moving platforms** (G13.6; BC-24 proposes
"specified", and this file specifies it)
- Setup: a character capsule driven by `character_move`. (a) Walls and slopes. (b) Moving
  and turning platforms, with no input.
- Step and platforms: defaults; all four.
- Ranges: walking into a wall at any angle; slopes on both sides of the limit; a platform
  moving at up to 5 m/s or turning at up to 1 rad/s.
- Expected: (a) the character slides along the wall with its tangential speed kept; slopes
  up to the limit are climbed, steeper ones are not. (b) The character keeps its place on
  the platform, in the one update order of `MATH.md` 15.
- Tolerance: tangential speed within 1%; the capsule never overlaps static geometry by
  more than 1 mm (overlap checker); its place on the platform within 1 mm per tick.
  Reason: 1 mm is the helper's skin (`MATH.md` 15).
- Catches: a character that sticks to walls; one that slides off a platform
  (PROBLEMS.md P19); an update order that changes.
- Negative check: N-oracle: a model that takes the platform's motion one tick late must be
  rejected (it lags by 83 mm at 5 m/s); a model that stops at a wall must be rejected by
  the tangential-speed rule.

**AT-13-07. Impact events** (G13.7)
- Setup: bodies are dropped on the ground; one body lies at rest.
- Step and platforms: defaults; all four.
- Ranges: drop height 0.1 to 10 m.
- Expected: one impact event per impact, with the impulse `m (1 + e) v` and the approach
  speed `v = sqrt(2 g H)`; a body at rest for 600 ticks produces none; two runs give the
  same list in the same order.
- Tolerance: impulse within 2% + `2 m g h_tick`; approach speed between `v - 1.5 g h_tick`
  and `v + (1 - 1/(2 n_sub)) g h_tick`, which is `v + 0.875 g h_tick` with the default
  4 substeps (the lower bound and the impulse: changed in the fix run, review finding R6;
  the upper bound: changed in fix run 2, review 2 finding N2, unreviewed (fix run 2); it
  was `v`). Reason: both are read for the tick in which the body lands, and the speed at
  that tick's start is up to `1.5 g h_tick` below `v`. The first text's flat 2% cannot
  hold for low drops: 9.6% off at 0.1 to 0.2 m and 60 Hz in the model.
  **Why the upper bound is not `v`** (derived from the step scheme, not fitted to a
  result; `MATH.md` 9.6 has the derivation, check script F the model). A ball that starts
  a tick more than `SPECULATIVE_MARGIN` above the ground has no contact row, so the sweep
  stops it short of the ground and it keeps its end-of-tick velocity (`MATH.md` 10.4).
  That velocity is one whole tick of gravity above the speed at the tick's start, and the
  speed at the start was below `v - g h / 2` (`h` the substep). So the landing tick
  starts below `v + g h_tick - g h / 2`. With the bound `v` the model of the engine as
  specified failed in 2,896 of 4,000 drops at 60 Hz (the review's count, reproduced); with
  this bound in 0 of 12,000 (1, 2, 4 and 8 substeps; 60, 120 and 240 Hz). The bound has
  little slack: the model reaches 0.785 of the 0.875. With the sweep in the model the
  impulse is off by up to `2.65 m g h_tick` and stays inside its tolerance (0.72 of it).
  Added in fix run 2 [PROPOSED; unreviewed (fix run 2)], so that the wider bound cannot
  hide a wrong report: the event's approach speed equals the ball's downward speed at the
  start of the landing tick (its velocity read through the API at the end of the tick
  before), within `1e-5 v`. Reason: that is the definition in `MATH.md` 13.2, and for a
  ball with no spin on flat ground only `f32` rounding separates the two.
- Catches: events from resting contacts; two events for one impact; an impulse that
  leaves out the bounce.
- Negative check: N-oracle: a model that reports `m v` as the impulse must be rejected for
  every e above 0.05; a model that sends an event on every tick of a resting contact must
  be rejected. Added in fix run 2 (unreviewed (fix run 2)): a model that reports the speed
  with which the ball enters the substep of its first contact impulse (up to
  `1.04 g h_tick` above `v` at 60 Hz in the check script) must be rejected, by the upper
  bound or by the equality.

**AT-13-08. The toolkit keeps no state** (G13.8)
- Setup: every toolkit feature is driven for 300 ticks; then the world is saved, **all
  toolkit objects are dropped and rebuilt from the handles**, the world is restored, and
  the run continues.
- Step and platforms: defaults; all four.
- Ranges: every toolkit feature; save tick random in 1 to 300; 3 seeds.
- Expected: hashes equal the uninterrupted run. A source check also confirms that
  `phys_toolkit` has no `static`, no interior mutability and no field that is not a handle
  or a constant setting.
- Tolerance: none. Bit equality.
- Catches: state hidden in the toolkit, which a snapshot would miss.
- Negative check: N-mutation: keep the last grab target in a field of the toolkit object.
  Both the hash part and the source check must fail.

**AT-13-09. Grab yank next to a thin wall** (BRIEF section 9, "yanked by a joint or
grab"; added in the fix run for review finding R16; unreviewed; no gate item of its own)
- Setup: a body held by one grab joint (`MATH.md` 11.5) rests next to a thin static wall.
  The grab's target jumps to a point on the far side of the wall and stays there.
  **Written out in fix run 2 (review 2, finding N7; unreviewed (fix run 2)).** Gravity is
  off and there is no ground, as in KT-3 part D; "rests" means "is at rest". The wall is
  a static box with half extents (0.005, 2, 2) m centred at (0.005, 0, 0): 1 cm thick,
  its near face the plane x = 0. The body is dynamic, awake, at rest (both velocities
  zero) and not rotated: a box's faces are parallel to the wall's, a capsule's axis is the
  y axis. Its centre of mass is on the x axis at x < 0, where the smallest distance
  between the body and the wall's near face is the gap. The grab joint acts on position
  only and is anchored at the body's centre of mass. Before the first tick its target is
  set to (D, 0, 0) and stays there: straight through the wall, on the wall's normal
  through the body's centre.
- Step and platforms: 60 and 120 Hz, 120 ticks; all four.
- Ranges: a 0.1 to 0.5 m body (sphere, box, capsule) 1 to 50 mm from a 1 cm wall; the
  target 0.5 to 3 m beyond the wall; grab frequency and damping at their defaults; force
  limit 20 to 300 N per kg of the body [PROPOSED]. (Fix run 2, N7: the sizes are full
  extents: a sphere's diameter, each side of a box, a capsule's diameter and its whole
  length, the length at least the diameter. Mass 0.1 to 100 kg. The gap is the 1 to
  50 mm. D, the 0.5 to 3 m, is measured from the plane x = 0. At least 1,000 cases at
  each tick rate.) Reason for the upper end: a grab is
  limited in force, so it cannot add speed the way a rigid joint can. At 300 N per kg a
  body at rest moves 52 mm in its first 60 Hz tick (check script J), which is beyond the
  20 mm contact margin, so the sweep is needed. And a pull that lasts presses the body
  into the wall by the soft contact's rest depth, `F / (m w^2)` (`MATH.md` 8.3): 8.4 mm
  at 300 N per kg, plus the 2 mm slop. **Outside the envelope, stated (BRIEF section 9
  asks for it):** above about 640 N per kg that rest depth alone passes 20 mm. No sweep
  can change that. It is a property of soft contacts at 30 Hz, and a game that needs
  stronger grabs must raise the contact frequency or accept the overlap.
  **Not covered, stated (fix run 2, N7; unreviewed (fix run 2)):** (a) gravity, a ground
  and friction. (b) An anchor away from the centre of mass. The centre gets the same
  pull and the body spins as well: a 0.1 m cube held at the middle of a face under 300 N
  per kg gains about 150 rad/s in one 60 Hz tick, three times the envelope's 50 rad/s
  (check script S). (c) A body that is turned so that a corner hits first: a 0.1 m cube
  that arrives at 5.5 m/s can leave one inelastic hit at up to 67 rad/s, also outside
  the envelope (INFERENCE, a one-impulse estimate; check script S). (d) A target off the
  wall's normal. (e) A grab with an angular part. KT-3 part D and AT-13-03 press a cube
  into a wall with an off-centre grab, at 20 N per kg and from a 0.25 m gap.
- Expected: 0 pass-throughs (the definition at the head of Phase 10). And the pull is
  real: in a twin run without the wall the body's centre crosses the wall's plane (the
  plane x = 0).
- Tolerance: none.
- Catches: speed that a grab adds inside a tick, with the sweep decided at its start; a
  grab that sets the body's position.
- Negative check: N-mutation: decide the sweep from the start-of-tick velocity (as
  AT-10-06). At 60 Hz a body that starts 21 to 30 mm from the wall under a limit of 300 N
  per kg must then end its first tick 22 to 31 mm past the wall's face (check script J).

### Phase 14. Netcode readiness

**AT-14-01. Save, restore, replay over random histories** (G14.1)
- Setup: as AT-03-08 with every feature; bodies, shapes and joints added and removed;
  properties changed.
- Step and platforms: defaults; all four.
- Ranges: 1,000 histories of up to 2,000 ticks.
- Expected: after restore and replay the hashes equal the uninterrupted run's.
- Tolerance: none. Bit equality.
- Catches: any state outside the snapshot; a restore that depends on what the world held
  before.
- Negative check: N-mutation: drop one field from the snapshot writer (as AT-03-08).

**AT-14-02. Static assets are not copied** (G14.2)
- Setup: a world with a 100k-triangle mesh and 1,000 bodies.
- Step and platforms: no stepping for the size part; all four.
- Ranges: the mesh at 100k triangles and at ten times that; both snapshot kinds.
- Expected: the snapshot's size does not change when the mesh grows tenfold. Sizes of both
  snapshot kinds are measured and recorded for the benchmark scenes.
- Tolerance: none. The two sizes are equal to the byte.
- Catches: mesh data copied into every snapshot (PROBLEMS.md P12).
- Negative check: N-oracle: a snapshot writer in the support folder that appends the mesh
  must be rejected.

**AT-14-03. Hostile bytes** (G14.3)
- Setup: fuzzing of the portable loader (`NETCODE.md` 6).
- Step and platforms: no stepping; all four.
- Ranges: random bytes; valid images with 1 to 64 bytes flipped, truncated, extended, and
  with every count and length field set to its extremes. At least 1e7 cases per gate; the
  in-tree seeded fuzzer runs 1e5 in normal CI.
- Expected: an error or a valid world. Never a panic, a hang, or an allocation larger than
  the stated bound. After an error the old world is unchanged (hash).
- Tolerance: none.
- Catches: a loader that trusts a count or a length; a half-loaded world left behind.
- Negative check: N-mutation: remove the bound check on one count field. The fuzzer must
  find it within the gate's cases.

**AT-14-04. Corrections** (G14.4)
- Setup: KT-2 on this engine at shipped defaults. Also a sleeping stack whose states are
  set to themselves, and then to their rounded values, with `WakeMode::Keep`.
- Step and platforms: 60 Hz; all four.
- Ranges: KT-2's scenes; varied runs of KT-2 with n 5 to 20 and cube side 0.3 to 0.8 m
  under the same limits; sleeping stacks of 2 to 15 boxes.
- Expected: KT-2's pass rule. The sleeping stack set to its own state stays asleep and its
  hash does not change; with rounded states it stays asleep. A changed-bodies list names
  exactly the bodies whose state was set or that woke. Added in the fix run (review
  finding R7; unreviewed): two runs of the same input stream, one that reads the
  changed-bodies list every tick and one that never reads it, have equal hashes at every
  tick; after a restore the list names every body in use.
- Tolerance: those of KT-2. With rounded states every body is within 0.866 mm of where it
  was. Reason: that is the largest move rounding to 1 mm can make (check script,
  section H).
- Catches: as KT-2; a correction that wakes a resting stack (PROBLEMS.md P06); a hash that
  depends on when the host reads the changed-bodies list (review R7).
- Negative check: as KT-2 (section 2). N-mutation: wake on every state write. The sleeping
  part must fail. N-mutation: put the changed-body bits into the hashed bytes. The two
  runs' hashes must then differ.
- Known limit for Phase 9 (the user's decision of 2026-12-04, D-023, point 1; unreviewed
  (fix run 6)). KT-2's settle check changed in fix run 6: it measures each cube from its
  settled pose, the centre at the end of tick 60. This test uses KT-2's procedure and so
  uses the changed check; nothing in this test's own text changed. **The engine as
  `MATH.md` specifies it is expected to FAIL this test in KT-2's run with 20 cubes, by
  tipping** (section 2, KT-2, "Expected result of this engine"). The varied runs go past
  the stable height as well: by review 4's statics a stack with contacts at 30 Hz stands
  up to 10 cubes of 0.3 m, 12 of 0.5 m and 14 of 0.8 m, and the ranges here go to 20
  cubes at every side. From models and statics; no engine exists. The test is judged as
  written and is not on the table of section 1: a failure at gate G14.4 is a failure. Phase 9 has to
  deal with the cause first (the paragraph at the start of Phase 9).

**AT-14-05. The network lab re-runs** (G14.5)
- Setup: `tools/netlab` is run twice with one command.
- Step and platforms: 60 Hz; one native platform.
- Ranges: the lab's own scenes and network settings (D-002).
- Expected: every deterministic output (D-002: correction distances, counts, snapshot
  bytes) is byte-identical between the runs. Bad results are in the output too. No pass
  limit on the values.
- Tolerance: none. Byte equality.
- Catches: results that cannot be repeated; a report that leaves out the bad runs.
- Negative check: N-mutation: seed the lab's latency model from the clock. The two runs
  must then differ.

**AT-14-06. Cost of re-simulating** (G14.6)
- Setup: restore and re-run a number of ticks, timed as `BENCHMARKS.md` says.
- Step and platforms: 60 Hz; the benchmark machine.
- Ranges: 5, 10 and 25 ticks at the body counts of `BENCHMARKS.md`.
- Expected: measured and reported. If it does not fit a 60 Hz frame, the report says so.
- Tolerance: none. There is no pass limit; the test fails only if a number is missing.
- Catches: a rollback claim with no measurement behind it (CLAUDE.md rule 18).
- Negative check: the same run with a sleep of 5 ms added to each step in the harness
  must report at least 5 ms more per tick, which shows the timer measures the step.

**AT-14-07. The two snapshot kinds agree** (found missing)
- Setup: one world restored twice: from the portable image (tree rebuilt) and from the
  in-process snapshot (tree copied).
- Step and platforms: defaults; all four.
- Ranges: the worlds of AT-14-01; 3 seeds.
- Expected: the same hashes for 600 ticks.
- Tolerance: none. Bit equality.
- Catches: results that depend on the shape of the broad-phase tree.
- Negative check: N-mutation: emit pairs in tree order (as AT-04-02).

### Phases 15 to 18

**AT-15-01. Optimisation keeps the hashes** (G15.2)
- Setup: the hash files of AT-03-09 and of every later scene, before and after each
  optimisation commit.
- Step and platforms: 60 Hz; all four.
- Ranges: every hashed scene.
- Expected: the files are unchanged by each optimisation commit, or the change carries a
  new determinism version that you approved.
- Tolerance: none.
- Catches: an optimisation that changes results without saying so.
- Negative check: N-mutation: reorder one sum in the solver. The files must differ.

**AT-15-02. Any thread count** (G15.3)
- Setup: the scenes of AT-09-04 and AT-14-01.
- Step and platforms: 60 Hz; the three native platforms.
- Ranges: 1, 2, 4, 8 and 16 threads.
- Expected: identical hashes.
- Tolerance: none.
- Catches: results that depend on thread timing or on how work is split.
- Negative check: N-mutation: add up the islands' results in the order the threads
  finish.

**AT-16-01. Misuse of the C interface** (G16.1)
- Setup: every exported function is called wrongly. A C++ program that includes the header
  is built and run in CI.
- Step and platforms: no stepping; the three native platforms.
- Ranges: null pointers, short buffers, wrong strides, stale handles, and calls from two
  threads at once.
- Expected: an error code each time.
- Tolerance: none.
- Catches: an export that trusts its caller; a header that C++ cannot include.
- Negative check: N-mutation: remove the null check from one export. The run must crash
  or report it.

**AT-16-02. Record and replay** (G16.2)
- Setup: a recorded session of every sample scene is replayed from the file.
- Step and platforms: 60 Hz; all four, and a file recorded on one platform is replayed on
  another.
- Ranges: every sample scene; 600 ticks each.
- Expected: the replay is bit-exact.
- Tolerance: none.
- Catches: input left out of the recording; a replay that depends on the machine.
- Negative check: N-oracle: a recording with one input removed must give different
  hashes.

**AT-16-03. Errors and capacities are documented** (G16.4)
- Setup: a script reads the error codes from the header, the messages from the library,
  the README, and the capacities from `phys_world_get_capacity`.
- Step and platforms: no stepping; one native platform.
- Ranges: every error code; every capacity in `ARCHITECTURE.md` 8.
- Expected: every error code has a message and a README entry; every capacity in
  `ARCHITECTURE.md` 8 is reported by `phys_world_get_capacity`.
- Tolerance: none.
- Catches: an error code nobody explained; a limit the host cannot read.
- Negative check: N-mutation: add an error code with no README entry. The script must
  fail.

**AT-17-01. Native and web agree** (G17.2)
- Setup: one shared scene, run natively and in wasm32 in a headless browser in CI.
- Step and platforms: 60 Hz; one native platform and wasm32.
- Ranges: the scenes of AT-03-09; 600 ticks.
- Expected: the same hash.
- Tolerance: none.
- Catches: a web build that takes another code path.
- Negative check: N-mutation: call the browser's `Math.sin` in the web build.

**AT-17-02. The web work does not touch the core** (G17.3)
- Setup: a source check over the core crates, and a diff of the ABI header.
- Step and platforms: no stepping; CI.
- Ranges: every file under `crates/phys_math`, `phys_collision`, `phys_dynamics`,
  `phys_world`, `phys_toolkit` and `phys_ffi`.
- Expected: no file contains `target_arch = "wasm32"` or a web feature flag; the ABI
  header is unchanged by the web work (diff).
- Tolerance: none.
- Catches: browser limits that weaken the core or the C ABI (CLAUDE.md rule 12).
- Negative check: N-mutation: add one `cfg(target_arch = "wasm32")` line to a core crate.
  The check must fail.

## 4. Gate items that are not automated tests

| Gate | Evidence |
|---|---|
| G0.1 to G0.7 | Phase 0 documents (approved, tag `phase-00-approved`) |
| G1.1 | `ARCHITECTURE.md` (crates, layout, step order, API, rejected options); `MATH.md` |
| G1.2 | `MATH.md` 8.7, the solver comparison plan |
| G1.3 | `DETERMINISM.md` |
| G1.4 | `NETCODE.md` |
| G1.5 | `FFI.md` |
| G1.6 | this file |
| G1.7 | section 8 of this file |
| G1.8 | `docs/benchmarks/BENCHMARKS.md`; the review in `docs/phases/phase-01/NOTES.md` |
| G2.1 | layout check in the gate; `cargo fmt --check`, `cargo clippy`, `cargo test` |
| G2.2 | `python tools/gate/selftest.py` (you run it) |
| G2.3 | the guard blocks a real edit attempt; shown in NOTES.md |
| G2.4 | a HashMap added in a throwaway copy fails lint; command and output in NOTES.md |
| G2.5 | CI run links for the three systems and the wasm32 build |
| G2.6 | `acceptance/Cargo.toml` |
| G2.7 | KT-2 and KT-3 results in DECISIONS.md |
| G4.4 | viewer checklist; `cargo tree -p sandbox_desktop` shows no physics code of its own; E10 |
| G5.3 | spike report and go or no-go in DECISIONS.md |
| G8.1 | prototype numbers in DECISIONS.md, against `MATH.md` 8.7 |
| G11.2 | you install it in a fresh Unity project from the README alone |
| G11.3, G11.5 | sample scenes listed for E10; the coexistence section of the Unity README |
| G11.6, G18.1 | recorded feedback, or the recorded absence of it |
| G15.1, G15.4 | profiles and the met-or-missed table in `BENCHMARKS.md` |
| G16.3, G16.5, G16.6 | debug-draw checklist; docs; the platform table with tested status |
| G17.1 | showcase checklist with live draw calls, body counts and physics time |
| G18.2 to G18.4 | license list (`cargo deny` or equal), version policy, claim-to-test table, release notes |

## 5. "Every gate" E1 to E11

| Item | How it is checked |
|---|---|
| E1 | your outside copy of `gate.py report` |
| E2 | `cargo test --workspace` and `cargo test --workspace --release`, all earlier `pNN_*.rs` |
| E3 | the criteria table in each phase's NOTES.md names a test from this file or a command |
| E4 | AT-03-08's schema-driven coverage, extended by each phase's own restore test (AT-09-05, AT-12-04, AT-13-08, AT-14-01) |
| E5 | AT-03-09's CI hash comparison, with each phase's scenes added |
| E6 | AT-03-10, with each phase's scenes added |
| E7 | `BENCHMARKS.md` and raw output files under `docs/benchmarks/` |
| E8 | "Known limits" in NOTES.md; the README's "What exists today" names a test per line |
| E9 | `PNN-gate-REVIEW.md` |
| E10 | the "Scenes to open" list in NOTES.md, from phase 4 |
| E11 | your approval, tag and lock |

### What G1.8, E8 and E11 require, written out (unreviewed (fix run 6))

Fix run 6; the user's decision D-023, point 5; review 4 rated the three NOT MET
(unreviewed (fix run 6)). The roadmap's words are quoted.
`docs/phases/phase-01/NOTES.md` says for each what fix run 6 did and what is left.

| Item | The roadmap's words | What it takes | Who can do it |
|---|---|---|---|
| G1.8 | "Benchmark plan with no invented numbers. A fresh-context review of all documents." | (a) Every result cell of `docs/benchmarks/BENCHMARKS.md` says NOT RUN until a number comes with its command and raw output; every other number there is a scene size, a goal with its source, or arithmetic that the text itself calls "not a measurement" or "not a benchmark" (the cost of a rollback in steps; the byte sums and the operation count of the check script). (b) A review of the Phase 1 documents by a session that did not write them, saved as `P01-fresh-context-REVIEW-N.md`. Review 4 read it as: the newest such review must not say FAIL. No review so far has read every document in full; each lists what it did not read | (a) a document: the 15 result cells and the 4 goal cells say NOT RUN, and the text check counts them; I read the plan again in fix run 6 and found no measured or estimated time in it. (b) only the user can order the review, and only a reviewer can write it. A fix run cannot review its own text |
| E8 | "Known limits are written down. README.md matches what exists, and each capability it lists names a passing test or benchmark." | (a) Every limit that a model, a review or the design itself has shown is written where the claim it limits stands, and listed in NOTES.md, "Known limits". (b) README.md's "What exists today" is true. (c) Each engine capability it lists names a passing test or benchmark | (a) a document: the list is in NOTES.md and `docs/STATUS.md`. (b) and (c): README.md lists no engine capability today, and there is no engine. Fix run 6 was told not to edit README.md. Whether it needs a line for Phase 1's documents after approval is the user's to say |
| E11 | "I approve: tag and lock, following PROMPTS.md." | The user's yes or no on every decision that waits (D-009 to D-018, and what the runs chose inside D-019 to D-023), the twenty-one differences of D-015 read, the outside gate report with no RED (E1), then the three steps that `docs/prompts/PROMPTS.md` lists under "Approving a phase": the lock, the commit "P01 approved" and the tag `phase-01-approved` | only the user. A document can only list what waits; NOTES.md has the list |

- **After the approval run (2026-12-05; unreviewed (approval run)).** The table above is
  as fix run 6 wrote it. Since then:
  - **G1.8.** A fifth fresh-context review read fix run 6
    (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`: PASS with known limits). It
    was ordered narrow and rated G1.8 NOT MET on its own. On 2026-12-05 the user decided
    that G1.8 is met by the series of reviews 1 to 5, and stated the gap that leaves
    (D-024).
  - **E8.** Review 5 rated it MET, with two gaps in KT-2's text (its findings n1 and
    n2). KT-2 now has both, in marked notes. README.md is unchanged.
  - **E11.** The user's yes to D-009 to D-018 and to the choices inside D-019 to D-023
    is recorded in `docs/DECISIONS.md`, dated 2026-12-05. Still the user's to do: the
    lock of this file, the outside gate report (E1), and the steps of
    `docs/prompts/PROMPTS.md`, "Approving a phase".

## 6. Tests I found missing from BRIEF section 9 and the roadmap

AT-03-06, AT-03-12, AT-03-13, AT-05-03, AT-06-06, the tipping case of AT-08-03, AT-08-12 to
AT-08-16, AT-09-06 as a named test, AT-14-07, and the tree-rebuild part of AT-04-02.
Added in the fix run (unreviewed): AT-07-05 and AT-12-06 (review finding R20), AT-13-09
(R16), AT-10-08 and AT-10-09 (R3).
Each says "found missing" where it is defined. None has a gate number of its own. If you
want them enforced by the gate, they need roadmap lines (a locked file).

## 7. Tests that special casing could pass, and what prevents it

| Risk | Tests exposed | What prevents it |
|---|---|---|
| Return a hard-coded number for a fixed input | every analytic test | ranges, 3 seeds, and one seed the reviewer picks (section 1) |
| Detect the test scene (body count 15, cube 0.5 m, 5,000 bodies) | AT-09-01, AT-09-04, AT-13-01 to AT-13-03, AT-14-04 | these scenes are fixed by BRIEF and D-002, so this engine's tests also run them varied; each test states its own varied ranges and limits. The kill tests of section 2 have no varied runs. cargo-mutants and the gate review read the diff for constants |
| Sleep everything to pass a stability test | AT-09-01, KT-2 | both run with sleeping disabled |
| Damp or clamp velocity to pass energy and blow-up tests | AT-13-02, AT-12-03, AT-08-13 | AT-03-01, 05 and AT-08-09 fail with any hidden damping; AT-10-01 checks arrival time, so a speed cap fails |
| Copy expected values from the engine | all | every expected value above is a formula or a support-folder oracle in `f64`; no golden numbers. Hash tests compare run against run, never against a stored hash |
| Different code under test | all | acceptance tests link the same crates as the sandbox and FFI (G2.6); no `cfg(test)` in core crates outside unit-test modules (lint in Phase 2) |
| Weak oracle sharing a bug with the engine | AT-06-01, AT-06-05, AT-07-01 | the oracles share no code with the engine: they are written from the definitions, in `f64`, in the support folder. One method is shared (review finding R17): for two overlapping polytopes the overlap checker and the engine both use a separating-axis test. The checker tries every axis and has no pruning, no preferred-axis rule and no clipping, so a mistake in those parts of the engine is caught; a mistake in the idea itself would not be. For shapes that are apart, the distance oracle uses no separating axis and no support function, so the engine's GJK is tested by a different method |
| Pass determinism by doing nothing | AT-03-09, AT-15-02 | each hashed scene must also pass its physical test in the same run |
| Capacity test passed by a huge hidden buffer | AT-04-04, AT-07-05, AT-08-11, AT-12-06 | the tests read the capacity through the API and fill to exactly one past it |

## 8. Every item in PROBLEMS.md

"Feature" is what the engine provides. "Test" is what shows it. Items marked NETCODE or
GAME there are not solved by an engine; the engine's part is listed.

| ID | Problem | Feature | Test or scope |
|---|---|---|---|
| P01 | Smooth physics for other players | cheap step, snapshots, correction API | AT-14-04, AT-14-05, AT-14-06. Smoothing itself: out of scope (netcode and rendering) |
| P02 | Grab differs by frame rate | fixed tick; grab is a joint inside the world | AT-13-01, AT-03-07 |
| P03 | Two carriers fight | force-limited grab joints, 1 to 4 holders | AT-13-02, AT-14-05 |
| P04 | Holder sees flicker | correction API, changed-body list | AT-14-04, AT-14-05. Predicting the holder: out of scope (netcode) |
| P05 | Replicated constraints desync | joint state in snapshots | AT-12-04, AT-14-01 |
| P06 | Resting object jitters on the client | set state without waking; rounded corrections | AT-14-04 (KT-2) |
| P07 | One machine in charge feels laggy | both models supported | AT-14-05 shows both. Fixing lag: out of scope |
| P08 | Ragdolls stretch or explode | bounded push-out, joint limits | AT-12-03, AT-13-04 |
| P09 | Restored world drifts | complete snapshots | AT-03-08, AT-14-01 |
| P10 | Changes outside the step | commands are part of the input stream; state set through one API | AT-14-01 |
| P11 | Untrusted state is unsafe | validated portable image | AT-14-03 |
| P12 | Snapshots with meshes too large | assets by ID and hash | AT-07-04, AT-14-02 |
| P13 | No one networking model | rollback and host-authoritative support | AT-14-05 |
| P14 | Re-simulation too expensive | measured cost; small-scene rollback goal | AT-14-06, `BENCHMARKS.md` |
| P15 | Networked ropes jitter | rope as one distance limit | AT-13-05. Network part: out of scope |
| P16 | Held objects clip into walls | force-limited grab, CCD, overlap recovery | AT-13-03, AT-13-09, AT-10-06, AT-12-05 |
| P17 | Predicted collisions worsen with latency | none can fix it | measured only: AT-14-05 |
| P18 | Large mass ratios jitter | substeps, soft constraints | AT-09-02, AT-12-02, limits reported |
| P19 | Characters on moving platforms | character helper, one update order | AT-13-06. Network part: out of scope |
| P20 | Hard to see why physics misbehaved | record and replay, debug drawing | AT-16-02, G16.3 |
| P21 | Built-in Unity physics not enough | the Unity package as a whole | G11.2, G11.6, G18.1 (people, not a test) |
| P22 | Fast bodies pass through geometry | TOI sweep inside a stated envelope | AT-10-01 to AT-10-09. Teleported bodies: overlap recovery, AT-08-13 |
| P23 | Full capacity drops contacts silently | refuse and report | AT-04-04, AT-07-05, AT-08-11, AT-12-06 |
| P24 | Replacing Unity physics costs components | own components; backend API only if G5.3 says go | G5.3, G11.5. Not solved by a test; stated as a cost in the README |

## 9. Under Path B (build on Box3D or Rapier)

Path A or B is still open until the G2.7 results (D-001 and D-006; the first text cited
D-005, which only places the kill tests). If you choose B:
- **Still used:** KT-2 and KT-3; phase 13 (toolkit) and phase 14 (netcode) tests, run
  against the outside engine through the toolkit; AT-05-xx, AT-11-xx, AT-16-xx (the Unity
  and ABI work); AT-03-07 (fixed step); the oracles and the overlap checker.
- **Unused:** phases 3, 4, 6, 7, 8, 9, 10 and 12 as tests of this project's own code. Some
  would become a conformance check of the chosen engine, with its failures reported and
  not fixable here.
- **Changes meaning:** determinism tests would test someone else's guarantee.

## 10. What I am least sure about

1. **AT-09-01's 10 mm and KT-3 part D's 5 mm.** A soft contact rests deeper under load by a
   known amount (`MATH.md` 8.3). With the softness Box2D ships (30 Hz) the 15-box stack
   sits 7.7 mm deep at its lowest box-on-box contact before any slop, and the wall press
   2.25 mm. The limits are reachable only with small slop (2 mm) or stiffer contacts.
   This engine may fail its own limit at first. That would be reported, not hidden.
2. **AT-03-04 and 05 assume the splitting rule for rotation.** It came out of this run's
   check script, not out of Phase 0. If it turns out to work badly with contacts, those
   two limits must be set again by you.
3. **The [PROPOSED] limits in phases 10, 12 and 13** (20 mm, 5 mm, 5 m/s and so on) are
   product judgements with reasons, not derivations.
4. **KT-3 part C's fixed 0.1 J** replaces "1% of peak" for the opposing cases. It is in the
   spirit of D-002 and it is not its literal text.
5. **Whether one settings grid is fair to every outside engine.** It names the three
   settings I know all of them have. An engine expert might pass with a setting I left out.

Added in the fix run (unreviewed):

6. **The fixes themselves.** Section 2 was rewritten in the fix run, every test of
   section 3 got new text (the fields it lacked), and five tests are new (AT-07-05,
   AT-10-08, AT-10-09, AT-12-06, AT-13-09). The same author wrote the first text and the
   fixes. Seven times in the fix run a rule, a model or a check of mine was wrong before
   it was right (rows R2, R3, R11, R13, R15, R16 and R21 of the table in NOTES.md).
7. **KT-3 part C, two grabbers pulling against each other.** The result depends on how an
   engine's joint behaves at its force limit. A correct outside engine could fail there.
   That is what D-002's rule says, and it would be reported as such (D-015).
8. **Tolerances that the fix run changed.** AT-08-06's first term is now written with the
   tick, which widens it; its added term shrank from `g` x 25 mm to `g` x 2 mm. AT-13-07's
   impulse bound is wider. AT-08-03's tipping cases are drawn from a smaller part of the
   ranges. Each has its reason in the test. Each is still my choice.
9. **Phase 10.** The sweep rules behind AT-10-01 to AT-10-09 are my own design (D-017, not
   approved). The models are a spinning box against a plane and scenes in one dimension.
   Not modelled: a bullet pressing a pinned body, a fast body against a moving kinematic
   shape, and meshes.
10. **AT-13-09** covers grab force limits of 20 to 300 N per kg. Above about 640 N per kg a
    lasting pull sinks the body more than 20 mm by the soft contact's rest depth alone
    (`MATH.md` 10.4). The test does not cover that range. That is a stated limit of the
    engine as specified.
11. **The distance oracle** (section 1) is specified here and modelled for boxes in the
    check script. The real one is Phase 6 work and has to be checked again there. The
    segment-to-segment routine in the model is written from memory of a textbook
    (UNVERIFIED) and checked against a second method.
12. **No test moves a contact normal across the tangent-basis switch** (`MATH.md` 9.2,
    D-018). The model in the check script covers it. An acceptance test does not.

Added in fix run 2 (unreviewed (fix run 2)):

13. **O-1, still open after fix run 3: the stay cases of AT-08-03 at the corner of their
    range (and one case of scene 5 of `MATH.md` 8.7).** (Rewritten in fix run 3;
    unreviewed (fix run 3). All numbers are from check script R: a model of one box on
    four corner points, no engine.) Fix run 2 found two things. (a) The test said "placed
    at rest" and not how deep: placed touching, 28 of 43 modelled stay cases moved 1 mm
    or more. (b) Started `LINEAR_SLOP` deep all 43 stayed, but at the corner of the range
    (`tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s`) 16 of 60 slid away: a corner ended the
    first tick slipping at up to 17 mm/s, `MATH.md` 9.3 sorted it as kinetic, and `mu_k`
    could not stop the box. **What fix run 3 did, on the user's decision (D-020):**
    AT-08-03 now states the start and a settling time, which settles (a); and 9.3 now
    needs two tick starts in a row above `STATIC_FRICTION_SPEED` before a point is
    kinetic. **What that reached: 10 of 60, not 0.** On four sets of 60 corner boxes: 33
    of 240 at 60 Hz, 8 of 240 at 120 Hz. With no point ever sorted kinetic, 3 of 60 still
    slide away on static friction alone, so no change to 9.3 can reach 0: part of the
    cause is the third branch of `MATH.md` 9.1. Fix run 2's sentence here, that the
    friction rule at the limit changes the count "and not the cause", was wrong. In the
    middle of the range nothing fails: 0 of 43. No limit was widened. **The option that
    does better in the model, offered and not adopted:** the review's option (b) for the
    limit (the exact one-point law, D-018). With the same 9.3 and the same settling: 1 of
    60 (1.009 mm in the settling, then it holds), on the four sets 8 of 240 at 60 Hz with
    5 sliding away, and 0 of 240 at 120 Hz. So (b) does not reach 0 at 60 Hz either. It
    is the user's choice: rule (a) of D-019 stays until then.
    **O-1 after fix run 4: left as a known limit (the user, 2026-12-04, D-021, point 2;
    unreviewed (fix run 4)).** The stay cases at that corner are PROVISIONAL: measured
    and reported, not judged, until Phase 8 has revisited them (section 1, the table).
    The stay range was not narrowed, no rule changed and option (b) is not written out.
    The two 1 mm limits stay as written (D-021, point 4). What stays uncertain: only
    the corner itself is marked. The model has not mapped how far from the corner a box
    still slides away (0 of 43 random cases in the range fail, 10 of 60 at the corner).
    A judged case close to the corner could therefore fail in an engine; that would be
    a failure of the test and would be reported as one. And scene 5 of `MATH.md` 8.7
    is not PROVISIONAL: its hurdle is judged as D-014 fixes it, and the model still
    says that Soft Step fails it on one stay case.
    **O-1 after fix run 5: the rule at the limit was replaced, the count fell, and it
    is still not 0 (the user's decision of 2026-12-04, D-022; unreviewed (fix run 5)).**
    Review 3 mapped what the paragraph above called uncertain. With the rule of fix
    runs 2 to 4, judged stay cases failed well away from the corner: 6 of 40 with
    `tan(theta)` from 0.85 to 0.9 of `mu_s`, at any `mu_k` (M1), because the third
    branch of that rule was not the exact law for a box corner (M2). The user had
    `MATH.md` 9.1 rewritten with the exact law for one point, solved by a fixed number
    of Newton steps (five; D-018), and ordered a dense sweep with the condition "0
    failures" for removing the corner's PROVISIONAL mark. **The sweep, 950 stay cases
    in check script U: 0 of 950 fail at 120 Hz; 11 of 950 fail at 60 Hz.** 0 of 350
    random cases (whole range, and the band 0.85 to 0.9); 1 of 100 on the face
    `tan(theta) = 0.9 mu_s`; 2 of 40 on the face where the box is as tall as the range
    allows; 0 of 220 in the other rows; 8 of 240 at the corner (33 with the old rule).
    Six of the 11 slide away; five move 1.0 to 1.2 mm in the settling and then hold.
    Scene 5 of `MATH.md` 8.7 is cleared in the model: 0 of 23 and 0 of 27. **What is
    left of the cause:** with no point ever sorted kinetic, no corner box slides away
    (6 of 240 still move 1.0 to 1.6 mm in the settling). So the direction at the limit
    is no longer a cause. What is left is the first ticks of a very tall box at 60 Hz
    and the sorting of `MATH.md` 9.3. **As ordered, nothing was done about it:** the
    PROVISIONAL mark and its row stand, nothing else was marked, no range was narrowed
    and no limit widened. The 3 failing cases off the corner are judged cases. It is
    the user's to decide. The numbers by row are in `docs/phases/phase-01/NOTES.md`.
    **O-1 after fix run 6: counted as `MATH.md` 8.4 writes the depth, and the failing
    group made PROVISIONAL (the user's decision of 2026-12-04, D-023, point 2;
    unreviewed (fix run 6)).** Review 4 (finding m1) found that the model read a box
    corner's depth with the rotation of the tick start, where 8.4 says "from the
    current poses". Read as 8.4 writes it, the same sweep gives **5 of 950 at 60 Hz
    (2 slide away) and 0 of 950 at 120 Hz**: 2 of 710 off the corner and 3 of 240 at
    it. The count depends on that reading and on how the normal row is read inside
    the slop band: the four combinations give 11, 5, 5 and 1 of 950. So the count is
    a property of the first ticks of a very tall box, and it is sensitive. The user
    marked the failing group PROVISIONAL at 60 Hz ticks (section 1, the third row;
    AT-08-03, the second PROVISIONAL line): height within 6% of the tallest allowed,
    slope under 19 degrees, `tan(theta) / mu_s` above 0.86. What stays uncertain:
    (a) the three numbers of the group were read off the model's five failing cases.
    An engine may fail a judged case just outside the group; that would be a failure
    of the test and would be reported as one. (b) The group is wider than the
    failures: 121 of the 950 modelled cases are in it, and 116 of them stay. (c) The
    older corner row was not changed and now covers cases that no longer fail in the
    model; whether to narrow it is a question in NOTES.md. (d) Scene 5 of `MATH.md`
    8.7 is not PROVISIONAL and is cleared in the model with either reading.
14. **O-2, fixed in fix run 3 with one thing left: AT-08-01's `d` has a term for the
    tick.** (Rewritten in fix run 3; unreviewed (fix run 3).) Fix run 2 found that the
    slip ends at a tick boundary, up to one tick after the analytic time, and the sphere
    rolls on meanwhile. One tick of rolling is `0.477 mu / v0` of `d` (with `v0` in
    m/s): 43% at `v0` 1, `mu` 0.9; 0.5% at `v0` 10, `mu` 0.1; under 2% only where
    `mu / v0` is under 0.042 s/m. In the model a correct sphere was off by 11.0%, and
    128 of 308 were outside the 2% at 60 Hz. On the user's decision (D-020) the far side
    of the limit now has that one term, `5 v0 h_tick / 7`, with its derivation in the
    test, and every modelled sphere is inside. **Left:** the near side has no term. The
    sphere is behind the analytic path by up to `v0 h / 7`, which is 2.08% of `d` at one
    place in the ranges; the model is 1.86% short there. A second, smaller term would
    close it and is the user's to decide. And where `mu / v0` is large the far side is
    wide, so the distance limit shows little there; the speed limit carries the
    negative checks.
    **O-2 after fix run 4: the near side has its term (the user, 2026-12-04, D-021,
    point 3; unreviewed (fix run 4)).** The near side of the limit is now
    `d - 2% - v0 h / 7`, with the derivation in the test: one step takes the friction
    off the speed before it moves the sphere, so a sliding sphere ends up to `v0 h / 7`
    behind the analytic path. In the model the sphere at the 1.86% place uses 0.46 of
    the new limit, which is 4.08% of `d` there. What stays as it was: where `mu / v0`
    is large the far side is wide, and the speed limit carries the negative checks.
    New with this term: it grows with the substep, so with one substep it is 8.6% of
    `d` at `v0` 1, `mu` 0.9.
15. **Friction at the limit for a point that is only a little over it** (`MATH.md` 9.1,
    "known limit of branch 2"). The boxes and the sphere of AT-08-01, 03 and 04 pass
    through that range in the model and stay inside their limits. No test looks at it
    alone, and stacks were not modelled with the new rule.
    **After fix run 5 (unreviewed (fix run 5)): that limit is gone with the branch.**
    The rule of `MATH.md` 9.1 is now the exact law for one point, and a point a little
    over the limit gets the exact impulse in one application. What is uncertain now is
    different: (a) five Newton steps are exact to rounding for a box and for the single
    bodies that were sampled, and leave an error for a body whose `K_t` is far more
    uneven (0.004 degrees at a condition number of 100, 1 degree at 1,000; the table
    in `MATH.md` 9.1), and the tests with shapes other than boxes and spheres were not
    checked for how uneven their `K_t` is; (b) its cost, 166 operations per pass for
    each point at the limit, is counted and not measured; (c) stacks were modelled with
    it only up to what item 20 says.
    (Fix run 6, review 4 findings m2 and m3; unreviewed (fix run 6). Two corrections
    to (a). "Exact to rounding for a box" holds for a contact point on or inside the
    box; a point up to `SPECULATIVE_MARGIN` outside a small box has a `K_t` up to
    about 41 uneven, where five steps leave under 1e-4 degrees. And the errors quoted
    are the largest in 4,000 samples, not bounds: the largest found at a condition
    number of 1,000 is 1.09 degrees, and at 1,000,000 it is 7.5 degrees.)
16. **AT-13-07's upper bound is wider than it was, and your preferred option was not
    taken** (review 2, finding N2; D-019). The bound is derived, and the test now also
    checks the reported speed against the ball's own velocity. What the event reports
    after a sweep stop is the velocity the ball really carries in the engine, which is up
    to `0.875 g h_tick` (0.14 m/s at 60 Hz) above the speed of the ideal fall. Reporting
    "the closing speed at the moment of the hit" instead keeps the old bound in the model,
    and needs new state; it is question 3 in NOTES.md.
17. **O-3 after fix run 3: AT-10-08 says how the pushed body is turned, and its speed
    rule was checked in a model of the scene. The check found a new open point, O-4.**
    (Rewritten in fix run 3; unreviewed (fix run 3). Numbers from check script T, a
    model in three dimensions, no engine, no sweep.) Fix run 2 found that the test did
    not say how the body is turned and that its speed rule came from a one-dimensional
    model. On the user's decision (D-020) the body is now square on to the plate, which
    of the three ways listed then is the one that needs no new number. **A turned body
    is in no test:** in the model 210 of 389 boxes turned at random are outside the
    speed rule, and in 11 of 400 the box is more than 15 mm inside the plate at a tick
    end (at most 175.7 mm). The model has no sweep. In each of those cases the body
    moves 40 mm or more in that tick, so in an engine it is a swept body there
    (`MATH.md` 10.2); what the sweep then does was not modelled. A test for turned
    bodies would need its own rule and a model with the sweep.
    **O-4, open: for a box, a capsule and a hull hit square on, the model says the
    solver as `MATH.md` 8.5, 8.6 and 9.6 write it does not give the plate's speed.**
    Outside the rule's upper bound (the plate's speed + 0.1 m/s) in 107 + 109 + 90 =
    306 of 900 cases, by up to 2.15 m/s, with spin up to 18.8 rad/s. The sphere holds
    (0 of 300) and so does the lower bound (lowest 0.9998). Two causes in the model:
    one solve pass per substep, and the pass of 9.6 run for a pair with restitution 0.
    With the solve run to the end and without that pass the rule holds (0 of 120). The
    rule's two numbers are unchanged. Ways to settle it, and none is adopted:
    (a) change the solver's defaults or the rule of 9.6 (more passes; no pass of 9.6
    where restitution is 0), which is a change to D-014's fixed settings and to the
    solver; (b) keep the solver and write the upper bound for the sphere only, with the
    other shapes measured and reported; (c) keep the solver and give the other shapes a
    derived, much weaker bound (no speed gained in the plate's frame: at most twice the
    plate's speed); (d) leave the test as it is and let Phase 8's prototypes show
    whether a real engine does this. Until one is chosen, (d) is what the documents say.
    **O-4 after fix run 4: the user chose (d) with a safeguard (2026-12-04, D-021,
    point 1; unreviewed (fix run 4)).** The upper bound stays for the sphere. For the
    box, the capsule and the hull it is PROVISIONAL: measured and reported, not judged,
    until Phase 8 sets it from the prototypes of gate G8.1 (section 1, the table). The
    lower bound is judged for every shape. The solver was not changed and neither
    number of the rule changed. What stays uncertain: whether a real engine shows the
    excess at all, and so whether Phase 8 will keep the 0.1 m/s or need another bound.
    **O-4 after fix run 5 (unreviewed (fix run 5)): unchanged.** The model uses the
    friction rule of `MATH.md` 9.1. With the rule of fix run 5 it gives 108 + 109 + 89 =
    306 of 900 above the bound, by up to 2.20 m/s, with spin up to 32.3 rad/s; a box
    turned at random is outside the rule in 225 of 400 cases and more than 15 mm inside
    the plate at a tick end in 12 of 400 (at most 175.0 mm). The counts above are fix
    run 3's. The friction rule is not the cause.
18. **AT-13-09 covers one kind of yank** (finding N7): a pull through the centre of mass,
    straight at the wall, on a body that is not rotated, with no gravity. The test says
    what it leaves out and why two of those cases are outside the envelope. No test
    yanks a body by an off-centre grab next to a wall.
19. **AT-07-05's largest mesh may be reported NOT RUN on a host that refuses 201 MB**
    (finding N9). That is a limit of the host, and the test prints it. Whether the CI's
    wasm host grants the memory is UNVERIFIED.
20. **O-5, new in fix run 5 and open: the 15-box stack of AT-09-01 does not rest in a
    model of the solver as `MATH.md` writes it** (unreviewed (fix run 5); check script
    U, `stack_run`: cubes on four corner points per interface, the rows of 8.4 in the
    order of 8.5, 60 Hz, 4 substeps, `CONTACT_HERTZ` 30; double precision; no engine).
    The user ordered a resting stack case for the new friction rule. Stacks of 8 and
    10 cubes of 0.5 m rest inside this test's limits (10 cubes: 0.11 mm of movement
    in the 1,000 ticks, 7.2 mm deep), with the new rule and with the old one alike.
    **12 cubes creep 15 mm in the 1,000 ticks. 13 and 15 cubes fall over**, with
    either friction rule: more than 1 m of movement and more than 40 mm of overlap.
    The friction rule is not the cause. INFERENCE, from a statics estimate that is
    apart from the model: a soft contact point is a spring whose stiffness comes from
    the mass at the point and not from the load (`MATH.md` 8.3), so each interface is
    a soft hinge, and a stack of 0.5 m cubes buckles above 12 cubes at 30 Hz and above
    19 at 60 Hz. With the contact frequency at 45 and at 60 Hz in place of 30, which
    `MATH.md` does not have, the 15 cubes do not fall in the model, and they still move
    5.8 mm and 20.4 mm in the 1,000 ticks, more than this test's 2 mm; the estimate
    does not explain that. Item 1 above and AT-09-01's ranges knew how deep the stack
    rests at 30 Hz (9.73 mm at n = 15, check script G). They did not ask whether it
    stands. AT-09-01's varied runs go down to cubes of 0.3 m, which buckle sooner by
    the same estimate (above 10 cubes at 30 Hz). **Nothing was changed for it:** no
    limit, no range, no solver setting, and KT-2 was not touched. It was found by a
    model that this run wrote and that nobody has reviewed; the model leaves out what
    `stack_run` lists (the manifold is never rebuilt, the normal stays vertical when
    the cubes lean, no sleeping). It bears on scene 1 of `MATH.md` 8.7 and on the
    choice of `CONTACT_HERTZ`. It is the user's to decide what to do with it.
    **O-5 after fix run 6: a known limit for Phase 9 (the user's decision of
    2026-12-04, D-023, point 3; unreviewed (fix run 6)).** Review 4 built the stack
    again in a model of its own and got the same picture: at 30 Hz 12 cubes stand and
    13 fall, and its statics give 9, 12, 15 and 19 cubes at 20, 30, 45 and 60 Hz. The
    user decided: no change to the contact softness or to any rule; the limit is
    written in AT-09-01's notes, in `docs/STATUS.md` and at the start of Phase 9. The
    test is judged as written and is not PROVISIONAL. What stays uncertain: both
    models leave out what `stack_run` lists, so an engine may stand taller or shorter
    than 12 cubes; and neither model explains why 15 cubes at 60 Hz keep moving 20 mm
    in every 1,000 ticks.
21. **KT-2's settle check after fix run 6** (the user's decision of 2026-12-04, D-023,
    point 1; unreviewed (fix run 6)). Three things. (a) **The tick, 60, is my choice.**
    It rests on a model of the sink alone (one contact point under the centres at each
    interface; check script V) with contacts as `MATH.md` writes them. An outside
    engine's stack may sink more slowly than that; what it still sinks after tick 60
    counts against its 0.05 m. With the softest contact of the list in `MATH.md` 8.7
    that is 10.6 mm in the model. (b) **No kill test judges how deep a stack sinks
    any more.** That is what the user ordered, and it is said in KT-2. (c) **The
    expected failure with 20 cubes comes from models and statics,** the project's and
    review 4's. They agree with each other and are not an engine. In the same models
    the run with 10 cubes is not safe at every setting: with contacts at 60 Hz, which
    is not a default, the 10 cubes keep moving near the check's 0.01 m/s (0.0095 m/s
    at tick 300 in the project's model, 0.0110 m/s in review 4's), so that run could
    end as "did not settle" on the speed limit.
    **After the approval run (2026-12-05; unreviewed (approval run)).** The user
    approved the tick, 60 (D-023), so (a) is no longer only my choice. Review 5 (PASS
    with known limits) built the stack in models of its own and added three things,
    which KT-2 now says in marked notes. The check misses any movement that ends
    before tick 60: a slide or a lean as well as a sink (n1). With contacts at 20 Hz
    the stack is still sinking at tick 60, at 0.0117 m/s for 10 cubes and 0.037 m/s
    for 20, so the 10.6 mm of (a) is not all there is to say there; a known limit for
    Phase 9 (n2). And the margins of the 10-cube run (16 mm, 48.8 mm) are one
    model's: review 5's model gives 24.6 mm and 54.7 mm (n4).
