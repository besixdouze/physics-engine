# Proposed changes to BRIEF.md and ROADMAP.md

Phase 0, 2026-12-01. Both files are locked. Nothing here has been applied. Each item says what is
wrong or missing, the evidence, and the exact change I propose. You decide.

Evidence files: `PROBLEMS.md`, `COMPARISON.md`, `RESEARCH.md` in this folder. "R" plus a number
means a section of RESEARCH.md.

Priority: **A** = wrong or contradictory today; **B** = untestable as written or missing
something the research shows is needed; **C** = wording.

## 1. Formulas in BRIEF section 9, rederived

I rederived each one by hand. R17 has the numeric output and says which checks are independent
(they integrate the motion) and which only evaluate the formula. A fresh-context reviewer
rederived them separately and found no error.

| Formula in the brief | Result | Note |
|---|---|---|
| Free fall, semi-implicit Euler: `y_N = y0 + v0 N h - g h^2 N (N+1) / 2` | Correct | See BC-05 for two wording fixes |
| Gap to the exact answer `g h t / 2`, about 8.2 cm at 60 Hz after 1 s | Correct: 0.08175 m with g = 9.81 | The gap holds for any `v0`, not only `v0 = 0` |
| Sliding sphere ends at `v = 5 v0 / 7` at `t = 2 v0 / (7 mu g)` | Correct | Extra oracles: distance `12 v0^2 / (49 mu g)`; 2/7 of the energy is lost |
| Rolling down an incline `a = 5 g sin(theta) / 7`, valid when `mu >= 2 tan(theta) / 7` | Correct | The `mu` is static friction. BC-06 |
| Box stays when `tan(theta) < static mu`; sliding `a = g (sin(theta) - mu_k cos(theta))` | Correct for a block that cannot tip | A tall box tips first. BC-07 |
| Rebound height `e^2` times drop height | Correct in continuous time | In discrete time the error depends on step and height. BC-08 |
| Equal spheres, `e = 1`, exchange velocities | Correct | General formula in BC-09 |
| Coulomb cone `|jt| <= mu jn` | Correct | Per-axis clamping allows up to 1.414 times too much friction force |
| 48 bytes x 20,000 = 960,000 bytes (PREWORK) | Correct | 0.96 MB decimal, 0.916 MiB binary |

No formula in section 9 is wrong. Five are incomplete as test definitions.

## 2. Things that are wrong or contradictory today (priority A)

### BC-01. Section 4: the community Unity backend is no longer "only a stub"
- Evidence: its README on 2026-12-01 describes version 0.3.0 running bodies, joints,
  articulations and queries on PhysX 5.6.1, on Unity 6000.6.3f1 or newer (COMPARISON.md 4).
- Change: replace "a community project's PhysX backend is only a stub" with "a community project
  runs PhysX 5 as a backend on Unity 6000.6.3f1 or newer, with listed gaps". Keep the selection
  bug note and add: "staff say it is fixed in 6000.6.3f1 and 6000.7 betas; a fix for 6000.3 was
  still pending on 2026-09-17".

### BC-02. Section 8 against section 5.4: the performance target rules out rollback
- The brief's target is 1,000 awake bodies within 8 ms per tick. Rollback re-plays several ticks
  inside one frame. At 8 ms per tick, even 5 ticks back cost 48 ms; a frame is 16.7 ms (R11).
- Change: keep the 8 ms target for host-authoritative scenes and add a second, separate target
  for rollback, for example: "[PROPOSED] a two-player carry scene with 200 awake bodies steps in
  0.5 ms or less, so that 10 re-played ticks fit in 5.5 ms plus save and restore". Also state in
  section 5.4 that rollback is for small active scenes.
- Where those numbers come from: 0.5 ms follows from wanting 10 ticks back inside about a third
  of a frame. "200 awake bodies" is my guess at one busy co-op room; it has no source. It works
  out to 2.5 µs per body, three times stricter than the main target's 8 µs per body. Phase 1
  should replace both with numbers taken from the phase 8 prototypes.

### BC-03. Section 4: the list of what already exists is missing six things
- Evidence in COMPARISON.md: Rapier ships C bindings with snapshots and a C# example; box3d-unity
  is at 0.8.4 with replay and a collision debugger; three forks or ports add rollback snapshots
  to Box3D; Photon Fusion networks Unity's own physics three ways; Quantum 3.1 added synced
  ragdolls; Havok for Unity is being withdrawn.
- Change: add them to section 4 and extend the closing sentence to: "Determinism, rollback,
  replay, Unity bindings, a C ABI from Rust and validated snapshots are NOT unique."

### BC-04. Section 4: the candidate position needs rewording
- See `docs/DECISIONS.md` D-001. The proposed text replaces "co-op physics that is proven to
  behave under bad networks" with a position built on measured, re-runnable evidence and an
  honest comparison with other engines.

## 3. Requirements that cannot be tested as written (priority B)

### BC-05. Free fall
- Change "With v0 = 0 it differs from ... by g h t / 2" to "For any v0 the simulated height is
  lower than `y0 + v0 t - g t^2 / 2` by `g h t / 2`". Add: "The formula assumes gravity is
  applied to velocity before the position update and that no damping is active."

### BC-06. Rolling incline
- Say "static friction `mu_s >= 2 tan(theta) / 7`". Add the slipping case as a second test: when
  `mu < 2 tan(theta) / 7`, `a = g (sin(theta) - mu_k cos(theta))` and angular acceleration
  `5 mu_k g cos(theta) / (2 r)`.

### BC-07. Box on incline
- Add the two no-tipping conditions (base `b` along the slope, height `c`): at rest the box does
  not tip while `tan(theta) < b / c`; while sliding it does not tip while `mu_k < b / c`.
  (`b / c > tan(theta)` covers both, because sliding needs `tan(theta) > mu_k`, but it is
  stricter than necessary.) State which coefficient applies when, and the speed below which the
  engine treats a contact as static.

### BC-08. Bounce
- "Close to" needs a number. One tick of timing error changes the impact speed by up to `g h`,
  which is about 10% of the rebound height for a 0.5 m drop at 60 Hz and 2% for 10 m (R17).
  Speculative contacts and any restitution speed threshold add to it.
- Change: "Sphere, no spin. Rebound energy per unit mass (`v^2 / 2 + g y` just after the bounce)
  equals `e^2 g H` within a tolerance derived from `g h`, the speculative margin and the
  restitution threshold; the tolerance must shrink when `h` is halved."

### BC-09. Head-on spheres
- Generalize: for masses `m1, m2`, speeds `u1, u2` and restitution `e`,
  `v1 = (m1 u1 + m2 u2 - m2 e (u1 - u2)) / (m1 + m2)` and
  `v2 = (m1 u1 + m2 u2 + m1 e (u1 - u2)) / (m1 + m2)`. Test over ranges of all five.

### BC-10. Intermediate axis
- "Flips periodically" has no single period: it runs from 6.9 s to 16.4 s for one body as the
  starting wobble shrinks from 0.1 to 0.0001 rad/s (R17).
- Change: "For stated inertias, spin and perturbation, the sign of the middle-axis angular
  velocity flips, and the flip period matches an independent high-accuracy integration within a
  stated tolerance. Energy and angular momentum drift stay within stated bounds. With the
  gyroscopic term disabled the test must fail."

### BC-11. Friction isotropy
- Add the oracle `d = v0^2 / (2 mu g)` and require directions that are not axis-aligned,
  including 45 degrees, where per-axis clamping gives 41% too much friction force and a sliding
  distance 29% too short.

### BC-12. Frame-rate independence
- Say what is compared: "the state hash at the same tick number". When the catch-up limit drops
  wall-clock time, the tick sequence must be unchanged; only fewer ticks happen per second.

### BC-13. Momentum
- Say the conditions: no gravity, no static or kinematic bodies in contact, no user forces. Then
  linear momentum is conserved to rounding. Angular momentum needs a stated bound, because the
  gyroscopic step and overlap correction both change it slightly (R1).

### BC-14. Section 1, "Objects do not clip ... in ordinary play"
- Define "ordinary play" as: inside the documented CCD envelope and with no capacity limit
  exceeded. Otherwise it contradicts section 9's own rule against "never clips".

### BC-15. Section 1 wording that needs a measure
- "Stable with large piles" and "no crashes": point to G9.4 and the soak test, with numbers.
- "No unnecessary draw calls": define as "draw calls per pass equal the number of distinct mesh
  and material groups visible".
- "A real reason to try it": point to the differentiator tests in DECISIONS.md D-002.

## 4. Things the research says are missing (priority B)

### BC-16. Section 6: NaN rule
- Rust and WebAssembly both leave NaN sign and payload unspecified (R10). Add: "A NaN in
  simulation state is an error reported by status code. It is never hashed or snapshotted as
  valid state."

### BC-17. Section 6: two snapshot formats
- Add: "(1) An in-process rollback snapshot, optimized for copy speed, never accepted from
  outside. (2) A portable, versioned image for late join, replay and bug reports; the rule about
  untrusted bytes applies to this one." Reason: R11; unified-box3d does this split. Its plain
  memory copy saves 1,000 boxes in 58 µs, where the original Box3D's serializer takes 105 µs in
  the same test.

### BC-18. Section 6: divergence sources to add to the list
- History-dependent containers (broad-phase tree order; Box3D issue 186), floating-point
  denormal flags, and the Rust methods `powi`, `hypot`, `to_degrees`, `to_radians`, which the
  standard library documents as unspecified precision (R10).
- `min`, `max` and `clamp`: Rust documents that they may return either `+0.0` or `-0.0` when
  both are candidates. The brief lists "signed zero" already; name these three methods, because
  a solver calls them constantly.
- Wording: "same engine build" should read "same engine source version and configuration, built
  with the pinned toolchain for each platform". One binary cannot run on four platforms.

### BC-19. Section 7: limits of "never abort the host editor"
- Add the cases a catch cannot stop: a build configured to abort on panic (forbid it for the
  library), stack overflow (bound recursion), and allocation failure (preallocate; report
  capacity). R12.

### BC-20. Section 7: ABI rules found from other Unity bindings
- "No struct passed or returned by value in exported functions" (Burst cannot call those; R12).
- "`u8`, not `bool`, across the boundary." "A unique symbol prefix, for platforms that link
  statically."

### BC-21. Section 7 and ROADMAP phase 5: the backend spike needs a newer Unity
- Target Unity is 6000.3 (your answer). Unity staff said the fix that lets a third-party backend
  be selected had landed in 6000.6.3f1 and was pending for 6000.3 (COMPARISON.md 4).
- Change G5.3 to: "Spike on 6000.3 and, if it cannot select a backend there, on 6000.6.3f1 or
  newer installed alongside." And add to section 7: "The package must work without the backend
  API, through its own components. The backend is an optional extra."

### BC-22. Section 5.2: contact end events
- A long-time Unity user's complaint: built-in 3D physics does not send "exit" events when an
  object is disabled or changes layer, which breaks scripts (post of 2025-05-05 in
  https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988,
  VERIFIED). Add: "An end event is sent when a contact ends for any reason, including removal,
  disabling or a filter change."

### BC-23. Section 5.4: corrections with quantized state
- Networks send rounded numbers. Fiedler's PhysX work shows rounding alone caused pops and
  jitter (PROBLEMS.md P06). Add to the correction requirement: "including states quantized to a
  stated wire precision".

### BC-24. Section 5.2 and G13.6: characters on moving platforms
- G13.6 says "if specified". The evidence is real (PROBLEMS.md P19). Change to "specified", with
  one defined update order for platforms and characters.

### BC-25. Section 8.1: capacity policy
- Proposed default for Phase 1 to confirm (R9): creation past a limit is refused with an error;
  contacts past a limit are dropped in a fixed, documented order, the step completes, and the
  status reports how many and the capacity needed; buffers may grow only between steps.

### BC-26. ROADMAP: compare against other engines as each feature lands
- Today `tools/comparison` first matters in phase 14. Each differentiator in D-002 is disproved
  by an existing engine passing the same test. Change: every phase that builds a differentiator
  feature also runs the same scenario on at least one outside engine in `tools/comparison`, and
  reports the result even when the outside engine wins.

### BC-32. ROADMAP: run the kill tests on other engines before writing this engine
- The disproof tests for differentiators 2 and 3 (D-002) need only **other** engines. They can
  run before any engine code exists here. Desk evidence already suggests both will be disproved
  (COMPARISON.md section 3).
- Change: add to Phase 2 (or as a short phase between 2 and 3): "[G2.7] In `tools/comparison`,
  run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt.
  Record pass or fail with numbers in DECISIONS.md. A pass by an outside engine removes that
  differentiator." This costs days, and it can save building toward a claim that is already
  false.

### BC-33. ROADMAP: bring a first network lab forward
- The lab is the one differentiator that survives the desk check, and it is engine-agnostic.
  Today it arrives in phase 14 of 18.
- Change: after BC-32, build a minimal lab (one carry scenario, fixed latency and loss, host
  authority only) on an outside engine. This engine joins the lab when it can run the scenario.
  Then the project has a public, useful result early, whatever happens to the engine.

### BC-34. ROADMAP: developer answers before Phase 1 is approved
- D-001 asks for the five questions to be posted before Phase 1 approval. That is a new gate
  item. Change: add "[G1.9] The answers to the five developer questions, or the fact that nobody
  answered, are recorded in DECISIONS.md and D-001 is re-confirmed."

## 5. Smaller items (priority C)

- **BC-27.** Section 5.6.4 says not to assume 2D solver results transfer to 3D. The author of
  that source says solver algorithms do not differ substantially between 2D and 3D (R6). Keep
  the caution; add his statement so Phase 8 does not re-argue it.
- **BC-28.** Section 7 says Unreal is "normally in centimeters". The Epic page I opened confirms
  left-handed and Z up but does not state the unit. Mark as to be verified before Unreal work.
- **BC-29.** Section 2: add that four of the six OGC authors list only the University of Utah,
  since the video title credits NVIDIA alone.
- **BC-30.** Features with no problem ID and no [REQ] behind them (section 3 says to ask):
  rolling and spinning resistance (5.2), "broadcast radius" (5.3), deformable denting (5.3,
  after 1.0). Keep, cut, or tie each to a requirement.
- **BC-31.** Section 7 cites a test with rustc 1.97.0 and section 14 lists pinned stable Rust as
  a tool. Rust is not installed on this PC today. Phase 2 needs it.

## 6. Contradictions found, in one list
1. Performance target against rollback support (BC-02).
2. "Do not clip in ordinary play" against "never claim penetration-free" (BC-14).
3. "Everything in the snapshot" against the cost of rollback: the more state, the slower the
   copy; other engines are moving to less state (R6, R11). Resolved by BC-17.
4. "Easy Unity package" against "runs under Unity's own Rigidbody components": the second is an
   unstable C++ protocol (BC-21).
5. "A real reason to try it instead of what already exists" against "from scratch": what already
   exists is now strong (COMPARISON.md). This one is not a wording fix. See D-001.

## 7. What I did not find wrong
Sections 6 (fixed timestep, determinism warnings), 8.1 (simulation and drawing are separate), 10
(anti-faking rules) and 11 (dependencies) held up against every source I opened.
