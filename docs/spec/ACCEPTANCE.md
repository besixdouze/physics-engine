# Acceptance tests

Phase 1, written 2026-12-02. **Status: proposed. Nothing here is final until you lock this file.**
**Do not lock it yet.** The fresh-context review found a blocker in section 2 (KT-3 part C)
and 69 tests without all required fields: `docs/phases/phase-01/P01-fresh-context-REVIEW.md`.
After the lock, a change to a test, range or tolerance needs your approval (BRIEF section 10).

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
assumes one.

**Ranges.** Every analytic test draws its cases from the stated ranges with a seeded generator
in `acceptance/tests/support/` (the acceptance crate's own generator, not the engine's). Each
test runs at least 3 fixed seeds and at least 100 cases per seed unless it says otherwise. If
the environment variable `PHYS_ACCEPT_SEED` is set, each test runs one more seed taken from
it. The gate review sets it to a value that is in no file. Corner values of every range are
always included.

**Independent oracles.** They live in `acceptance/tests/support/`, use `f64`, and may not call
engine code. Three are used by many tests:
- **Overlap checker.** Reads shapes and poses through the public API. Spheres and capsules:
  closed forms. Convex polytopes: brute-force separating-axis test over every face normal and
  every edge pair. Returns the overlap depth (0 when apart). It is slow on purpose.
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
  number per step size, and the error must shrink when the step is halved.

**Units.** SI, radians, right-handed, Y up (`MATH.md` 1).

## 2. The two kill tests (gate G2.7; D-002 tests 2 and 3)

These are the numbers D-002 left [PROPOSED]. They are fixed here, **before any result exists**.

> **Statement.** On 2026-12-02, when this section was written, no engine had been run on
> these scenes by me: not this engine (there is none) and no other. `tools/comparison` does
> not exist yet. The numbers below become final when you lock this file. After that they are
> not changed in the light of results. If a number turns out to be badly chosen, the result
> is reported with the number as it stands, and a change is proposed for a later, separately
> labeled run.

**Who must pass what.**
- An **outside engine** passes a kill test if **any one** point of that test's settings grid
  passes **every** part of it. One passing engine removes the differentiator (ROADMAP G2.7).
- **This engine**, when it exists, must pass at its shipped defaults (AT-13-01 to AT-13-03,
  AT-14-04). That is stricter on purpose.
- Every run records: engine and version, settings, machine, and all the measured values
  listed, pass or fail. A scene that an engine cannot build through its public API is
  recorded as "could not be built", with the reason. That is not a pass and not a fail.

### KT-2. An awake stack under rounded network states (D-002 test 2)

- **Scene.** Static ground: a box with half extents (10, 0.5, 10) m whose top face is at
  y = 0. `n` cubes of side 0.5 m, density 1000 kg/m^3 (125 kg each), stacked on the y axis:
  centre of cube `i` at (0, 0.25 + 0.5 i, 0), no rotation, no gap. Friction 0.6 (static and
  kinetic the same where an engine has both), restitution 0. Gravity (0, -9.81, 0).
  `n` is 10 and 20. Sleeping is **disabled**.
- **Step.** 60 Hz ticks. Substeps and iterations come from the settings grid.
- **Settle.** 300 ticks. Then every cube must have linear speed below 0.01 m/s, angular speed
  below 0.01 rad/s, and its centre within 0.05 m of where it started. If not, the whole run
  is repeated once with 600 settle ticks. If it still does not hold, the result is "did not
  settle", which is a fail for that grid point.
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
- **Settings grid for outside engines:** (G0) defaults; (G1) twice the default solver
  iterations or substeps; (G2) four times. If the engine documents an option for stable
  stacking, each point runs with it on, and the result names the option and links its page.
- **What it cannot show.** Passing means the engine tolerates rounded corrections on a
  stack. It says nothing about a real network.

### KT-3. Several players carrying one object (D-002 test 3)

Common to all four parts: one cube of side 0.5 m and mass 20 kg (inertia `m s^2 / 6` =
0.8333 kg m^2), friction 0.6, restitution 0. A **grabber** is one constraint that pulls a
point fixed on the cube toward a target point in the world, with its force limited to
**400 N**. Where the engine's constraint takes spring settings, they are 5 Hz and damping
ratio 1. Otherwise its defaults are used and recorded. Outside engines build the grabber
from their standard joints. 60 Hz ticks.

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
- **Settings grid for outside engines:** solver iterations or substeps (default, x2, x4);
  allowed penetration or contact slop (default, 1 mm); continuous collision (off, on).
  Twelve points. **One** point must pass A, B, C and D together.

## 3. Tests by phase

Phases 0 to 2 have no engine tests. Their gate items are in section 4.

### Phase 3. Math, mass, bodies, integration, state

**AT-03-01. Free fall matches the integrator** (G3.3)
- Setup: one dynamic sphere, no contacts, damping 0, gravity (0, -g, 0).
- Ranges: g 1 to 20; v0 -10 to 10 m/s; y0 -10 to 10 m; tick 1/30, 1/60, 1/120, 1/240;
  total time up to 4 s.
- Expected: `y_N = y0 + v0 N h - g h^2 N (N+1) / 2` with `N` and `h` counting substeps
  (`MATH.md` 3.1; check script section A).
- Tolerance: `(N + 1) ulp(Ymax) + h N^2 ulp(Vmax)`, where `Ymax` and `Vmax` are the largest
  sizes on the path. Reason: one rounding per addition, worst case.
- Convergence: at t = 2 s the gap to `y0 + v0 t - g t^2 / 2` equals `g h t / 2` within the
  same tolerance, so it halves when `h` halves.
- Catches: explicit Euler (gap 0 or `g h t`), position updated before velocity, hidden
  damping, a hard-coded 1/60.
- Negative check: N-oracle with an explicit-Euler model; N-mutation: swap the two updates.

**AT-03-02. Mass properties** (G3.2)
- Setup: sphere, box, capsule, convex hull, compound of 2 to 6 children.
- Ranges: sizes 0.02 to 5 m; aspect ratios up to 50; density 100 to 5000; hulls of 4 to 64
  random points, rotated and moved up to 100 m from the origin; compound children overlap
  nowhere.
- Expected: sphere `2/5 m r^2`; box `m (b^2 + c^2) / 12`; capsule formulas of `MATH.md` 4.2;
  hull and compound against the support folder's own signed-tetrahedron integration in
  `f64`, plus a seeded point-sampling check (1e6 points) as a second, cruder oracle.
- Tolerance: mass, centre and principal moments within 1e-4 relative of the `f64` oracle
  (`f32` input vertices; about 200 terms); within 1% of the sampling oracle (its own noise).
  Principal axes compared only when the moments differ by more than 1%.
- Catches: scalar inertia, a diagonal tensor in a non-principal frame, missing parallel-axis
  shift, wrong winding.
- Negative check: N-oracle with the bounding-box tensor for a hull; a mesh with inward
  winding must be refused with an error, not accepted with negative mass.

**AT-03-03. Deterministic math module against an oracle** (G3.1)
- Functions: `sin, cos, sin_cos, tan, asin, acos, atan, atan2, exp, ln, sqrt` and the
  engine's own `min, max, clamp`, plus quaternion and matrix helpers.
- Ranges: 1e5 seeded inputs per function over its whole domain, plus the special points
  (0, -0, the ends of the domain, multiples of pi/2, subnormals).
- Expected: the correctly rounded value, computed in the support folder with `f64` and
  rounded to `f32`.
- Tolerance: at most 2 ulp. `sqrt`: 0 ulp (IEEE). `min, max, clamp`: exact, with the fixed
  rule for zeros (`DETERMINISM.md` rule 9). Quaternion products: 4 ulp of the largest term.
- Also: rotating a vector by `q` gives `R(q) v`; `q` then `-q` give the same rotation; a
  rotation about a non-principal axis moves a body point at `w x r` (`MATH.md` 2.3; check
  script section B).
- Catches: body-frame and world-frame conventions mixed up; std math called directly.
- Negative check: N-oracle with the right-multiplied quaternion derivative.

**AT-03-04. Intermediate-axis flip** (G3.4)
- Setup: one free body, no gravity, principal inertias `I1 < I2 < I3`, spun about axis 2.
- Ranges: `I2/I1` and `I3/I2` 1.3 to 2.5; spin 2 to 10 rad/s; starting spin on the other two
  axes 10% to 30% of it; tick 1/60, 1/120, 1/240 with one substep; random body orientation.
- Expected: the middle-axis angular velocity changes sign. The time between sign changes is
  the closed form of `MATH.md` 3.4 (an elliptic integral, checked against RK4 to 3e-12 in
  the check script, section C).
- Tolerance [PROPOSED]: 2% at 60 Hz, 1% at 120 Hz, 0.5% at 240 Hz, over the first four
  intervals. Reason: a timing error of 2% of a 1.5 to 4 s flip is under 0.1 s. The Python
  model of the proposed rule gives at most 0.46%, 0.11% and 0.023%.
- Why the perturbation is 10% or more: the interval grows like the logarithm of one over
  the perturbation, so smaller ones magnify any error without limit.
- Catches: no gyroscopic term (no flip at all), scalar inertia, wrong frame.
- Negative check: N-oracle with a constant-angular-velocity model (0 flips).

**AT-03-05. Free rotation keeps energy and angular momentum** (G3.4)
- Setup and ranges: as AT-03-04, plus symmetric tops and spheres; run 4.2 flip intervals,
  or 10 s where there is no flip.
- Expected: rotational energy `w . I w / 2` and the world angular momentum vector constant.
- Tolerance [PROPOSED]: energy within 0.5% of its start at every tick; momentum size within
  0.1%; momentum direction within 0.1 degree. Reason: the proposed rule keeps the momentum
  vector exactly (rounding only) and its energy error is bounded, not growing. The model
  gives 0.093% and 8e-14. The limits leave room for `f32` over about 2,500 steps.
- Catches: explicit integration of the gyroscopic term (energy doubles in 15 s in the
  model); the implicit rule (loses up to 56% of the energy in this range in the model).
- Negative check: N-oracle with the explicit-Euler model and with the implicit model. Both
  must be rejected.
- **If the implicit rule is chosen after all** (`MATH.md` 3.3 says what would cause that),
  this test cannot pass, and its limits have to be set again by you before Phase 3's plan.

**AT-03-06. Orientation update accuracy** (G3.1, G3.3)
- Setup: a sphere and a body with equal inertias, constant angular velocity.
- Ranges: |w| 0.1 to 50 rad/s, any axis; `h` from 1/60 to 1/480; 1 s.
- Expected: the rotation `exp(w t)`.
- Tolerance: angle error at most `(w h)^2 / 10` of the angle turned, plus 1e-4 rad. Reason:
  the rule's rational sub-rotations turn `2 atan(a/2)` for an intended `a` (`MATH.md` 3.3);
  the model gives `(w h)^2 / 12`.
- Catches: unnormalised quaternions, a first-order update presented as exact.
- Negative check: N-mutation: remove the normalisation.

**AT-03-07. Fixed-step accumulator** (G3.5)
- Setup: 50 bodies in free flight with scripted forces indexed by tick number.
- Host loops: exactly those of KT-3 part A.
- Expected: the state hash at every tick number is identical across all loops. A backlog
  beyond 4 ticks per frame is dropped: later frames run fewer ticks, never different ones.
- Tolerance: none. Bit equality.
- Catches: `dt` taken from the frame time, frame-rate dependent substeps.
- Negative check: N-oracle: a variable-`dt` loop in the support folder must give different
  hashes.

**AT-03-08. State hash and first snapshot** (G3.6, E4)
- Setup: random worlds of 1 to 200 bodies with forces, sleeping flags, changed properties.
- Expected: save at tick T, run K ticks (K 1 to 300), hash; restore, replay the same
  inputs, hash; equal. The same through the portable image and the in-process snapshot.
- Hash coverage: for every field of the state listed in `NETCODE.md` 3, changing only that
  field changes the hash. The list of fields is read from the snapshot schema, so a new
  field without hash coverage fails the test.
- Tolerance: none.
- Catches: state left out of the snapshot or the hash; raw memory hashed with padding.
- Negative check: N-mutation: drop one field from the snapshot writer.

**AT-03-09. One deterministic math module; same hashes everywhere** (G3.7, E5)
- Setup: the scenes of AT-03-01, 04, 05 and 08 run for 600 ticks; each platform writes its
  hashes to a file; a CI job compares the files.
- Expected: identical on all four platforms, and identical between debug and release
  builds. Missing platforms are listed by name in the job's output.
- Catches: std math, fused multiply-add, platform differences.
- Negative check: N-mutation: call `f32::sin` once (the lint must also refuse it: G2.4).

**AT-03-10. No heap allocation in `World::step()`** (E6)
- Setup: a counting global allocator in the test binary; worlds from every scene of this
  phase; 10 warm-up ticks, then 1,000 measured.
- Expected: 0 allocations, 0 frees, 0 reallocations inside `step`.
- Catches: a hidden `Vec` growth. Negative check: N-oracle: a step wrapper that allocates
  once must be counted.

**AT-03-11. Forces and impulses** (G3.1)
- Ranges: mass 0.01 to 1e4 kg; any inertia from AT-03-02; impulse at a random point.
- Expected: `dv = P / m`, `dw = I_world^-1 (r x P)`; a force `F` for `N` steps gives
  `v0 + N h F / m`; gravity scale `s` gives `g s`.
- Tolerance: 8 ulp of the largest term.
- Catches: local and world inertia mixed up, impulse applied at the centre only.
- Negative check: N-oracle with `dw = (r x P) / I_scalar`.

**AT-03-12. Bad numbers are refused** (BC-16; found missing)
- Every public setter is called with NaN, +-infinity and out-of-range values (negative
  mass, zero quaternion). Expected: an error code, state unchanged, hash unchanged.
- A world forced into a non-finite state (a test-only snapshot image with a huge velocity,
  loaded through the normal loader) reports `NonFinite` on the next step and refuses
  further steps until restored. No NaN ever reaches the hash.

**AT-03-13. Damping is what the document says** (found missing; BRIEF rule 10.2)
- Default damping is 0: AT-03-01 and AT-03-05 already fail if it is not.
- With damping `c` set: `v_N = v0 / (1 + h c)^N` within 8 ulp per step, c from 0 to 10.

### Phase 4. Broad-phase, queries, viewer

**AT-04-01. Pairs equal brute force** (G4.1)
- Setup: 10 to 2,000 moving shapes; sizes from 0.01 to 100 m in one scene (ratio 1e4);
  bodies teleported, created and removed during the run; 300 ticks.
- Expected: at every tick the engine's pair list, as a set, contains every pair whose exact
  AABBs overlap (brute-force oracle) and nothing whose enlarged AABBs do not.
- Catches: a missed pair after a fast move, a stale enlarged box, a tree that loses leaves.
- Negative check: N-mutation: skip the refit of moved shapes.

**AT-04-02. Pair order is deterministic** (G4.2)
- The list is in ascending key order (`MATH.md` 5.3) at every tick.
- Restore at tick T (both snapshot kinds) and continue: the lists and hashes equal the
  uninterrupted run.
- Rebuild the tree from scratch at a random tick (a public `rebuild_broadphase()` call):
  hashes for the next 300 ticks do not change.
- Catches: results that depend on tree history or insertion order.

**AT-04-03. Ray and overlap queries equal brute force** (G4.3)
- 1e4 random rays and 1e4 random query boxes and spheres per scene of AT-04-01.
- Expected: the same hit shape, distance within 1e-4 relative + 1e-5 m, the same set for
  overlap queries; results in the documented order (distance, then shape index).
- Catches: early exit that skips the nearest hit; order from tree layout.

**AT-04-04. Body and pair capacity** (G4.5)
- Create bodies one past the capacity: the call returns `CapacityExceeded`, nothing changes.
- Fill a scene until the pair buffer is one short, then step: the step returns
  `CapacityExceeded` with the kind and the number needed; the state hash is unchanged;
  after `reserve` with that number the same step succeeds and equals a run that had the
  larger capacity from the start.
- Catches: silent dropping; a partial step. Negative check: N-mutation: truncate the pair
  list instead of refusing.

### Phase 5. Early Unity checks (your machine, Unity 6000.3)

**AT-05-01. Coordinate round trips** (G5.1)
- Pure Rust part (CI): for 1e4 random rotations, vectors and angular velocities the Unity
  mapping of `FFI.md` 9 satisfies "convert, then rotate in Unity's convention = rotate, then
  convert", and converting there and back is the identity bit for bit.
- Unity part: a scene driven by the library; a body with a known tilted spin; the C#
  test compares `Transform.position`, `rotation` and the reported angular velocity with
  values computed by Unity's own `Quaternion` maths. Tolerance 1e-5.
- Catches: the naive `(x, y, -z, w)` rotation rule (wrong by up to the full vector, check
  script section K); angular velocity treated as an ordinary vector.

**AT-05-02. Panic and bad handles** (G5.2)
- `phys_debug_force_panic` returns the `Panic` code; the editor is still running; the world
  reports `WorldPoisoned` afterwards and another world still works.
- Null, stale, wrong-kind and random handles return `InvalidHandle`. Never a crash.

**AT-05-03. Floating-point environment probe** (found missing)
- The library is called from a thread with flush-to-zero set and with another rounding
  mode: the step returns `FpEnvironment` (`DETERMINISM.md` rule 12). CI, native only.

### Phase 6. Narrow-phase for convex shapes

**AT-06-01. Every shape pair against the oracle** (G6.1)
- Pairs: all 10 of sphere, box, capsule, hull.
- Ranges: sizes 0.02 to 5 m; relative poses from clearly apart to deeply overlapping; the
  special cases of BRIEF section 9 are generated on purpose: just touching, one inside the
  other, parallel edges, needles and flat plates (aspect 50), size ratio up to 1e3.
- Expected: separation when apart, depth and normal when overlapping, from the overlap
  checker.
- Tolerance: distance and depth within 1e-4 relative + 2e-5 m; normal within 0.5 degree
  where the minimum is unique (the oracle says when it is not; then any minimising normal
  is accepted and the depth must still match).
- Catches: bounding spheres or AABBs used as the shape; a normal pointing the wrong way.
- Negative check: N-oracle with a bounding-sphere model.

**AT-06-02. Manifolds and feature IDs** (G6.2)
- Face on face, edge on face, edge on edge, for boxes and hulls, in random poses.
- Expected: face contacts give 3 or 4 points whose convex hull covers at least 90% of the
  true contact polygon's area (the oracle clips in `f64`); every point is within 1e-4 m of
  both surfaces' contact region; point count never above 4.
- Stability: move the pair by less than 1 mm and 0.1 degree: the same feature IDs come back
  for at least 95% of the points.
- Catches: one point where four are needed (CLAUDE.md rule 1); IDs from array position.
- Negative check: N-mutation: keep only the deepest point: this test and AT-09-01 fail.

**AT-06-03. Non-convergence is detected** (G6.3)
- 1e6 random and adversarial pairs (near-degenerate, huge ratios, subnormal sizes).
- Expected: every call returns within the documented iteration limit; a result that did
  not converge is flagged and counted; no panic; no endless loop (wall-clock guard).
- Catches: `loop {}` without a limit; a silent "no contact" on failure.

**AT-06-04. Far from the origin and large ratios** (G6.4)
- The scenes of AT-06-01 moved to 1, 100, 1,000 and 4,000 m from the origin.
- Expected: the same results within `4 ulp(distance from origin)` + the AT-06-01 tolerance.
- The limit is stated, not hidden: at 4,000 m one `f32` step is 0.24 mm.

**AT-06-05. Shape casts and closest points** (G6.5)
- 1e4 random casts and closest-point queries per shape pair.
- Expected: time of first touch from the oracle (bisection on the overlap checker in `f64`)
  within 1e-3 of the cast length; closest points within 1e-4 relative + 2e-5 m.

**AT-06-06. Symmetry and frame independence** (found missing)
- For every pair: swapping A and B gives the opposite normal and the same depth and points;
  moving both shapes by the same rigid motion changes nothing beyond rounding.

### Phase 7. Static meshes and compounds

**AT-07-01. Mesh collision against the oracle** (G7.1)
- Meshes: flat grid, ramp, stairs, a room with a corridor, random terrain of 2 to 20k
  triangles. Shapes: sphere, box, capsule, hull.
- Expected: per-triangle results equal the convex oracle on that triangle.

**AT-07-02. No bump on a seam** (G7.2)
- Setup: a flat floor of triangles with seams in every direction; a box, a sphere and a
  capsule slide or roll over it. Ranges: speed 0.5 to 20 m/s; direction any; friction 0 to
  1; triangle size 0.05 to 5 m.
- Expected: the motion on one large flat box (the same engine, the same step), and for the
  sliding box the oracle `v(t) = v0 - mu g t`.
- Tolerance [PROPOSED]: height of the centre never differs by more than 1 mm; speed along
  the path never differs by more than 1% of `v0`; no spin appears on the sliding box
  (below 0.01 rad/s).
- Catches: per-triangle normals at inner edges. Negative check: N-mutation: turn the edge
  rule off.

**AT-07-03. Compounds** (G7.3): contacts of a compound equal the union of its children's
(oracle per child); mass properties as AT-03-02.

**AT-07-04. Assets by ID and content hash** (G7.4)
- A snapshot that references a mesh loads only when the same ID and hash are registered.
  Missing: `AssetMissing`. Same ID, one vertex changed: `AssetMismatch`. World unchanged in
  both cases.

### Phase 8. Solver, friction, bouncing

Gate G8.1 (choose the solver from prototypes) is in section 4.

**AT-08-01. Sliding sphere starts to roll** (G8.2)
- Ranges: v0 1 to 10 m/s; mu 0.1 to 0.9; r 0.05 to 0.5 m; direction any; restitution 0;
  rolling resistance off.
- Expected: rolls without slipping at `v = 5 v0 / 7`, at `t = 2 v0 / (7 mu g)`, after
  `d = 12 v0^2 / (49 mu g)` (check script section E).
- Tolerance: v within 1% + `mu g h`; t within 2 ticks; d within 2%. Reason: friction acts
  in whole steps.
- Catches: scalar or missing inertia, friction with no torque.

**AT-08-02. Sphere on an incline** (G8.2; BC-06)
- Ranges: slope 5 to 50 degrees; r 0.05 to 0.5 m.
- No slip (static mu at least 1.3 times `2 tan(theta) / 7`): `a = 5 g sin(theta) / 7`.
- Slipping (kinetic mu 0.2 to 0.8 times that): `a = g (sin - mu_k cos)` and angular
  acceleration `5 mu_k g cos / (2 r)`.
- Tolerance: 1%, measured between 0.5 s and 2 s.

**AT-08-03. Box on an incline** (G8.2; BC-07)
- Ranges: slope 5 to 50 degrees; base `b` 0.2 to 2 m, height `c` with `b / c` at least 1.5
  times both `tan(theta)` and `mu_k` (so it does not tip).
- Stays when `tan(theta) < 0.9 mu_s`: moves less than 1 mm in 5 s.
- Slides when `tan(theta) > 1.1 mu_s`: `a = g (sin - mu_k cos)` within 2%.
- Tipping (found missing): with `b / c < 0.8 tan(theta)` and high friction the box tips
  over: its angular speed passes 0.5 rad/s within 2 s.

**AT-08-04. Friction is the same in every direction** (G8.2; BC-11)
- A box slides on flat ground. Ranges: v0 1 to 10; mu 0.1 to 0.9; direction 0 to 360
  degrees in 15 degree steps and random; ground and box rotated by random yaw.
- Expected: `d = v0^2 / (2 mu g)`, a straight path.
- Tolerance: d within 1% + `v0 h`; sideways drift under 0.5% of d.
- Catches: per-axis clamping (stops 29% short at 45 degrees; check script section E).
- Negative check: N-oracle with a per-axis friction model.

**AT-08-05. Friction stays inside the cone** (G8.3)
- Every scene of this phase, every contact point, every tick: `|j_t| <= mu j_n (1 + 1e-5)`,
  read through the debug contact view.

**AT-08-06. Bounce** (G8.2; BC-08)
- A sphere, no spin, dropped from H. Ranges: H 0.5 to 10 m; e 0.2 to 1; tick 1/60 to 1/240.
- Expected: energy per unit mass just after the bounce (`v^2 / 2 + g y`) is `e^2 g H`.
- Tolerance: `e^2 (1.5 g h sqrt(2 g H) + (g h)^2) + g * 0.025 m`. Reason: the impact is
  noticed up to one step early or late, which changes the impact speed by up to `g h`; the
  last term covers contact slop and speculative margin (2 mm + 20 mm proposed). In the
  check script two models of impact timing stay inside the first part in 6,000 runs
  (largest ratio 0.994), and a rebound of `sqrt(e) v` falls outside it 6 to 28 times over.
- The mean error over 500 heights must halve when `h` halves (ratio 0.35 to 0.65).

**AT-08-07. Head-on collision, any masses** (G8.2; BC-09)
- Ranges: masses 0.1 to 100 kg; speeds 0 to 20 m/s; e 0 to 1; no gravity; equal and
  unequal radii.
- Expected: the two formulas of `MATH.md` 9.7; with equal masses and e = 1 the spheres
  exchange velocities.
- Tolerance: 1e-3 of the closing speed (one solver pass leaves a residual; restitution uses
  the speed before the solve).

**AT-08-08. Momentum** (G8.2; BC-13)
- Setup: 2 to 50 bodies of all shapes collide; no gravity, no static or kinematic body, no
  user force.
- Expected: linear momentum constant within 16 ulp of the largest term per tick.
  Angular momentum about the origin constant within 1e-3 of its largest size over 600
  ticks. Reason: contact impulses are equal and opposite at one point, so they add no
  angular momentum; what remains is position correction and rounding.

**AT-08-09. Rolling and spinning resistance** (G8.4)
- Off (default): a sphere rolling on flat ground at 0.5 to 5 m/s loses less than 0.1% of
  its speed in 10 s.
- On: it stops after `7 v0^2 / (10 mu_r g)` within 3% (needs static mu at least
  `5 mu_r / 7`); a sphere spinning in place stops after `I w0 / (mu_s rho m g)` within 3%.

**AT-08-10. Negative checks for this phase** (G8.5)
- N-mutations, each in a throwaway copy, each must fail the named test: tangent 2 removed
  (AT-08-04); cone clamp replaced by a box (AT-08-04, 05); scalar inertia (AT-08-01, 02);
  manifold cut to one point (AT-06-02, AT-09-01); restitution applied to resting contacts
  (AT-08-14).

**AT-08-11. Contact capacity** (G8.6): as AT-04-04 for the manifold buffer, with a pile
that grows until it overflows.

**AT-08-12. Material combine rules** (found missing)
- Every pair of the four combine modes, values 0 to 1.5: the pair value is the documented
  one (`MATH.md` 9.4), checked through the slide distance of AT-08-04 and the bounce of
  AT-08-06.

**AT-08-13. Overlap is pushed apart at a bounded speed** (BRIEF 8.1; found missing)
- Two bodies are created overlapping by 1% to 90% of their size; shapes of all kinds.
- Expected: they separate; no body ever moves faster than the documented push-out speed
  (3 m/s proposed) + `g t`; kinetic energy after separation below `m (3 m/s)^2 / 2`.
- Catches: unbounded position correction ("launch").

**AT-08-14. Resting contact does not bounce** (found missing)
- A box with e = 1 at rest on the ground for 600 ticks never moves faster than 0.02 m/s.

**AT-08-15. Contact events** (BRIEF 5.2; BC-22; found missing)
- Begin, stay and end arrive in the documented order (`MATH.md` 13.1), once each. An end
  event is sent when a contact ends for any reason: separation, body removed, body
  disabled, filter changed. Two runs give byte-identical event lists.

**AT-08-16. Filters, triggers and kinematic bodies** (found missing)
- Filtered pairs produce no contact and no event. Triggers report overlap and apply no
  impulse. A kinematic body pushes dynamic bodies and is not moved by them.

### Phase 9. Islands, sleeping, stacks, piles

**AT-09-01. 15-box stack** (G9.1)
- Setup: as KT-2 with n = 15. Settle 600 ticks. Then 1,000 ticks.
- Expected [PROPOSED]: no box centre moves more than 2 mm during the 1,000 ticks; overlap
  never above 10 mm (overlap checker); no NaN. With sleeping off and on. With sleeping on,
  the stack is asleep by tick 600 and then does not move at all.
- Why 10 mm: 2% of the box. `MATH.md` 8.3 shows a soft contact under the weight of 14 boxes
  rests about `28 g / w^2` deep: 7.7 mm at 30 Hz softness, 1.9 mm at 60 Hz. The solver
  defaults have to be chosen to meet 10 mm. It is not derived from them.
- Catches: one-point manifolds, no warm starting, forced sleep (sleeping off must pass too).

**AT-09-02. High mass ratio stacks** (G9.2)
- A heavy box on a light one; ratios 1, 10, 100, 1,000; and a 10-box stack with the
  heaviest on top.
- Must pass [PROPOSED]: at 10:1, the limits of AT-09-01. At 100:1: no NaN, speeds below
  0.05 m/s after 600 ticks, overlap at most 50 mm (10% of the light box).
- Reported: the first ratio at which each limit is broken, and the overlap at every ratio.

**AT-09-03. Wake rules** (G9.3)
- A sleeping stack of 2 to 15 boxes. Remove the bottom box, or move it, or shrink it, or
  change its filter: every box above is awake within one tick and falls (after 30 ticks
  each has dropped by `g t^2 / 2` within 10%).
- Also: an awake body touching a sleeping one wakes its whole island; a force, impulse or
  velocity set by the user wakes; a joint removed wakes both sides; a moving kinematic
  body wakes what it touches.
- Catches: Jolt's documented rule (removal does not wake neighbours).

**AT-09-04. 5,000-body pile** (G9.4)
- 5,000 mixed bodies (spheres, boxes, capsules, hulls; 0.1 to 0.5 m) dropped into a box
  container over 10 s; run until asleep or 60 s.
- Expected: no NaN; no body outside the container; no body faster than 30 m/s at any tick
  (free fall from the spawn height gives 14 m/s); once settled, overlap at most 20 mm
  [PROPOSED]; the pile is asleep at the end.
- Measured and reported separately: step time while awake, step time asleep, memory.
  No pass limit on time here (that is G15.4).

**AT-09-05. Sleep and warm-start state survive save and restore** (G9.5)
- Save while part of a pile is asleep and part awake; restore; replay: hashes equal. Wake
  the restored sleeping stack: its first-tick speeds equal the uninterrupted run's.

**AT-09-06. Soak and fuzz** (BRIEF section 9; found missing as a named test)
- Random create, destroy, set-state, force and query calls for 1e6 ticks in total on small
  worlds, with capacity errors answered by `reserve`: no panic, no NaN, no endless loop,
  memory in use does not grow after warm-up.

### Phase 10. Continuous collision

The envelope [PROPOSED] (`MATH.md` 10.4): body thickness at least 5 cm in every direction;
linear speed up to 100 m/s; spin up to 50 rad/s; against static shapes and meshes of any
thickness, including a single triangle; against kinematic bodies moving up to 20 m/s;
against dynamic bodies only when one of the two is marked as a bullet.

**Pass-through** means: at the end of some tick the body's centre is on the far side of the
surface it started in front of, or its overlap with a static shape exceeds 20 mm.

**AT-10-01. Matrix against static shapes and meshes** (G10.1)
- Ranges: speed 1 to 100 m/s; body size 0.05 to 1 m (spheres, boxes, capsules, hulls);
  wall thickness 0 (triangle) to 0.5 m; angle 0 to 85 degrees from the normal; spin 0 to
  50 rad/s; start distance random within one tick of travel; 60 and 120 Hz.
- Expected: 0 pass-throughs in at least 1e5 cases.
- Catches: speed capping (the body must also arrive at the wall when physics says:
  arrival tick within 1 of `distance / speed`), discrete-only detection.
- Negative check: N-oracle: a discrete-only model must tunnel in the same matrix (the
  check script gives 3.6 m/s as the first failing speed for a 5 cm ball and a 2 cm wall).

**AT-10-02. Fast dynamic against dynamic** (G10.2): a bullet body at 10 to 100 m/s against
a free box of 0.1 to 1 m: it hits (the box's momentum changes by the oracle's amount within
5%) in every case.

**AT-10-03. Ghost-contact side effects** (G10.3)
- A body flies past a corner or over a ledge with a clearance of 1 to 50 mm, never
  touching. Expected: its speed changes by less than 1% and its path bends by less than
  0.5 degree when the clearance is above the speculative margin (20 mm); below it, the
  deviation is measured and reported with a bound of 5% [PROPOSED].

**AT-10-04. The envelope is documented** (G10.4): the README section exists and each number
in it is the range limit of AT-10-01. Cases outside it (speed 200 m/s, 1 cm bodies) are
run and their pass-through rate is reported, with no pass limit.

**AT-10-05. Nothing depends on frame rate** (G10.5): AT-10-01's scenes under the host loops
of KT-3 part A: identical hashes.

**AT-10-06. Speed gained inside a tick** (G10.6)
- A resting 0.1 to 0.5 m body sits 1 to 20 mm from a 1 cm static wall. A body 10 to 100
  times heavier hits it at 5 to 50 m/s toward the wall.
- Expected: 0 pass-throughs.

**AT-10-07. Fast rotation** (BRIEF section 9)
- A 2 m by 5 cm bar spinning at 10 to 50 rad/s is moved slowly toward a thin wall and
  toward a 5 cm post. Expected: it never ends a tick with the post or wall on the other
  side of the bar (the checker tracks which side each end is on); contact begins within
  one tick of the oracle's first-touch time.
- Catches: a straight-line cast that ignores rotation.

### Phase 11. Unity alpha (your machine)

**AT-11-01. ABI version and header** (G11.1): `phys_abi_version()` equals the constant in
the generated C header; a host compiled against another version gets `VersionMismatch`
from `phys_world_create`.

**AT-11-02. Batched transforms, no per-frame garbage** (G11.4): a C# test steps 1,000
bodies for 600 frames and reads all transforms with one call per frame;
`GC.GetAllocatedBytesForCurrentThread()` does not change after warm-up. You confirm the
same in the Unity profiler.

### Phase 12. Joints

**AT-12-01. Joint behaviour** (G12.1)
- Ball-socket and hinge pendulums: period `4 sqrt(L_eff / g) K(sin^2(theta0 / 2))`,
  `L_eff = I_pivot / (m d)` (`MATH.md` 11.6; check script section M). Ranges: length 0.2 to
  3 m; start angle 5 to 150 degrees; rod, box and sphere bobs. Tolerance: 1% at 60 Hz with
  default substeps, and the error shrinks with the step; amplitude loss under 2% per swing.
- Distance joint: length error under 1 mm while a 1 to 50 kg body swings.
- Cone and twist limits: the angle never passes the limit by more than 1 degree.
- Motor: reaches the target speed; torque never above its limit (measured from angular
  acceleration, as in KT-3 part B).
- Break force: the joint breaks in the tick after the reaction first exceeds the limit,
  not before; a break event is sent once.

**AT-12-02. Joint error under load** (G12.2)
- A chain of 10 bodies with a heavy last body; ratios 1, 10, 100, 1,000.
- Must pass [PROPOSED]: anchor separation at most 5 mm at 10:1 and 20 mm at 100:1 after
  2 s, with no growth over the next 10 s. Reported: every ratio, and the first that fails.

**AT-12-03. Ragdoll spawned overlapping a wall** (G12.3)
- A 15-body ragdoll created with 10% to 80% of its volume inside a static wall, in 200
  random poses.
- Expected [PROPOSED]: no body faster than 5 m/s at any tick (push-out 3 m/s + fall); joint
  error back under 5 mm within 2 s; ends on one side of the wall, at rest.

**AT-12-04. Joint state survives save and restore** (G12.4): as AT-03-08 with every joint
type, mid-swing, at a limit, with a motor running, and one tick before a break.

**AT-12-05. Joint yank next to a thin wall** (G12.5): a 0.1 to 0.5 m body 1 to 20 mm from
a 1 cm wall is jointed to a body that is thrown at 5 to 30 m/s toward the wall's far side.
Expected: 0 pass-throughs.

### Phase 13. Co-op toolkit

**AT-13-01** (G13.1): KT-3 part A on this engine at shipped defaults.
**AT-13-02** (G13.2): KT-3 parts B and C on this engine at shipped defaults. The engine's
own reported joint force must also stay within the limit in the opposing cases.
**AT-13-03** (G13.3): KT-3 part D on this engine at shipped defaults, plus: the overlap in
ticks 0 to 119 never exceeds 20 mm [PROPOSED].

**AT-13-04. Ragdoll dragged through a doorway** (G13.4): the AT-12-03 ragdoll is pulled by
one hand through a 0.8 m doorway at 1 to 4 m/s with a 400 N grab. Expected [PROPOSED]:
joint error never above 20 mm, back under 5 mm within 1 s of stopping; no pass-through of
the wall.

**AT-13-05. Rope** (G13.5): two bodies joined by a rope of length L (0.5 to 10 m). The
distance never exceeds L by more than 5 mm at mass ratios up to 10:1; a slack rope applies
no force (free-fall oracle); limits beyond 10:1 are measured and stated.

**AT-13-06. Character move-and-slide, with moving platforms** (G13.6; BC-24 proposes
"specified", and this file specifies it)
- Walking into a wall at any angle slides along it with the tangential speed kept within
  1%; slopes up to the limit are climbed, steeper ones are not; the capsule never overlaps
  static geometry by more than 1 mm (overlap checker).
- On a platform moving at up to 5 m/s or turning at up to 1 rad/s the character keeps its
  place on the platform within 1 mm per tick with no input, in the one update order of
  `MATH.md` 15.

**AT-13-07. Impact events** (G13.7): dropping bodies from 0.1 to 10 m gives one impact
event per impact, with the impulse within 2% of `m (1 + e) v` and the approach speed within
`g h`; a body at rest for 600 ticks produces none; two runs give the same list in the same
order.

**AT-13-08. The toolkit keeps no state** (G13.8)
- Every toolkit feature is driven for 300 ticks; then the world is saved, **all toolkit
  objects are dropped and rebuilt from the handles**, the world is restored, and the run
  continues: hashes equal the uninterrupted run. A source check also confirms that
  `phys_toolkit` has no `static`, no interior mutability and no field that is not a handle
  or a constant setting.

### Phase 14. Netcode readiness

**AT-14-01. Save, restore, replay over random histories** (G14.1): as AT-03-08 with every
feature; bodies, shapes and joints added and removed; properties changed; 1,000 histories
of up to 2,000 ticks.

**AT-14-02. Static assets are not copied** (G14.2): a world with a 100k-triangle mesh and
1,000 bodies: the snapshot's size does not change when the mesh grows tenfold. Sizes of
both snapshot kinds are measured and recorded for the benchmark scenes.

**AT-14-03. Hostile bytes** (G14.3)
- Fuzzing of the portable loader (`NETCODE.md` 6): random bytes; valid images with 1 to 64
  bytes flipped, truncated, extended, and with every count and length field set to its
  extremes. Expected: an error or a valid world. Never a panic, a hang, or an allocation
  larger than the stated bound. After an error the old world is unchanged (hash).
- At least 1e7 cases per gate; the in-tree seeded fuzzer runs 1e5 in normal CI.

**AT-14-04. Corrections** (G14.4)
- KT-2 on this engine at shipped defaults.
- A sleeping stack set to its own state with `WakeMode::Keep` stays asleep and its hash
  does not change; the same with rounded states: it stays asleep, and every body is within
  0.866 mm of where it was.
- A changed-bodies list names exactly the bodies whose state was set or that woke.

**AT-14-05. The network lab re-runs** (G14.5): `tools/netlab` is run twice with one
command; every deterministic output (D-002: correction distances, counts, snapshot bytes)
is byte-identical between the runs. Bad results are in the output too. No pass limit on the
values.

**AT-14-06. Cost of re-simulating** (G14.6): measured for 5, 10 and 25 ticks at the body
counts of `BENCHMARKS.md`. Reported. If it does not fit a 60 Hz frame, the report says so.

**AT-14-07. The two snapshot kinds agree** (found missing): restoring from the portable
image (tree rebuilt) and from the in-process snapshot (tree copied) gives the same hashes
for 600 ticks.

### Phases 15 to 18

**AT-15-01** (G15.2): the hash files of AT-03-09 and of every later scene are unchanged by
each optimisation commit, or the change carries a new determinism version that you approved.
**AT-15-02** (G15.3): 1, 2, 4, 8 and 16 threads give identical hashes on the scenes of
AT-09-04 and AT-14-01.
**AT-16-01** (G16.1): every exported function is called with null pointers, short buffers,
wrong strides, stale handles and from two threads at once: an error code each time. A C++
program that includes the header is built and run in CI on the three native platforms.
**AT-16-02** (G16.2): a recorded session of every sample scene replays bit-exact from the
file, on another platform too.
**AT-16-03** (G16.4): every error code has a message and a README entry; every capacity in
`ARCHITECTURE.md` 8 is reported by `phys_world_get_capacity`.
**AT-17-01** (G17.2): one shared scene gives the same hash natively and in wasm32, run in
a headless browser in CI.
**AT-17-02** (G17.3): no file under `crates/phys_math`, `phys_collision`, `phys_dynamics`,
`phys_world`, `phys_toolkit` or `phys_ffi` contains `target_arch = "wasm32"` or a web
feature flag; the ABI header is unchanged by the web work (diff).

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

## 6. Tests I found missing from BRIEF section 9 and the roadmap

AT-03-06, AT-03-12, AT-03-13, AT-05-03, AT-06-06, the tipping case of AT-08-03, AT-08-12 to
AT-08-16, AT-09-06 as a named test, AT-14-07, and the tree-rebuild part of AT-04-02.
Each says "found missing" where it is defined. None has a gate number of its own. If you
want them enforced by the gate, they need roadmap lines (a locked file).

## 7. Tests that special casing could pass, and what prevents it

| Risk | Tests exposed | What prevents it |
|---|---|---|
| Return a hard-coded number for a fixed input | every analytic test | ranges, 3 seeds, and one seed the reviewer picks (section 1) |
| Detect the test scene (body count 15, cube 0.5 m, 5,000 bodies) | AT-09-01, AT-09-04, KT-2, KT-3 | these scenes are fixed by BRIEF and D-002, so each also runs with n, size and mass varied (n 12 to 18; size 0.3 to 0.8 m) under the same limits; cargo-mutants and the gate review read the diff for constants |
| Sleep everything to pass a stability test | AT-09-01, KT-2 | both run with sleeping disabled |
| Damp or clamp velocity to pass energy and blow-up tests | AT-13-02, AT-12-03, AT-08-13 | AT-03-01, 05 and AT-08-09 fail with any hidden damping; AT-10-01 checks arrival time, so a speed cap fails |
| Copy expected values from the engine | all | every expected value above is a formula or a support-folder oracle in `f64`; no golden numbers. Hash tests compare run against run, never against a stored hash |
| Different code under test | all | acceptance tests link the same crates as the sandbox and FFI (G2.6); no `cfg(test)` in core crates outside unit-test modules (lint in Phase 2) |
| Weak oracle sharing a bug with the engine | AT-06-01, AT-07-01 | the overlap checker is brute force and shares no algorithm with the engine's narrow-phase |
| Pass determinism by doing nothing | AT-03-09, AT-15-02 | each hashed scene must also pass its physical test in the same run |
| Capacity test passed by a huge hidden buffer | AT-04-04, AT-08-11 | the tests read the capacity through the API and fill to exactly one past it |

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
| P16 | Held objects clip into walls | force-limited grab, CCD, overlap recovery | AT-13-03, AT-10-06, AT-12-05 |
| P17 | Predicted collisions worsen with latency | none can fix it | measured only: AT-14-05 |
| P18 | Large mass ratios jitter | substeps, soft constraints | AT-09-02, AT-12-02, limits reported |
| P19 | Characters on moving platforms | character helper, one update order | AT-13-06. Network part: out of scope |
| P20 | Hard to see why physics misbehaved | record and replay, debug drawing | AT-16-02, G16.3 |
| P21 | Built-in Unity physics not enough | the Unity package as a whole | G11.2, G11.6, G18.1 (people, not a test) |
| P22 | Fast bodies pass through geometry | TOI sweep inside a stated envelope | AT-10-01 to AT-10-07. Teleported bodies: overlap recovery, AT-08-13 |
| P23 | Full capacity drops contacts silently | refuse and report | AT-04-04, AT-08-11 |
| P24 | Replacing Unity physics costs components | own components; backend API only if G5.3 says go | G5.3, G11.5. Not solved by a test; stated as a cost in the README |

## 9. Under Path B (build on Box3D or Rapier)

Path A or B is still open until the G2.7 results (D-005). If you choose B:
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
