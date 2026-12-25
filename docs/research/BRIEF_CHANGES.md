# Proposed changes to BRIEF.md and ROADMAP.md

Phase 0, 2026-12-01. Both files are locked. Each item says what is wrong or missing, the
evidence, and the exact change I propose. You decide. When this file was written, none of it
was in the locked files. The list below says what is in them now.

**Status on 2026-12-02, after Phase 0 was approved** (updated in the Phase 1 docs run;
decisions are in `docs/DECISIONS.md`, D-004, D-005 and D-008; the line on BC-36 was
updated in the Phase 1 approval run of 2026-12-05):
- BC-01 to BC-04: **accepted.** BRIEF.md is locked and still has the old text. Their exact
  wording for the brief is written: `docs/phases/phase-01/P01-brief.patch`, for the user to
  apply by hand. Section 9 says what had to be settled for each.
- BC-32: **accepted, applied and locked.** It is gate item G2.7 in Phase 2. The user applied
  `docs/phases/phase-00/P00-locked-files.patch` on 2026-12-02 (commit ae58d3d).
- BC-33: **on hold** by the user until the BC-32 results and the first developer answers are
  in. Read the note under BC-33 first: the lab is no longer "the one differentiator that
  survives".
- BC-34: **not decided.** The user will post the five questions.
- BC-35 (section 8): **accepted, applied and locked**, with 66 entries (33 for each float
  type), by the same patch. The 8 entries for `gamma`, `ln_gamma`, `erf` and `erfc` are
  deferred to Phase 2, when the pinned toolchain exists.
- BC-36 (section 9): the brief still has "[REQ] It is a resume project. I must be able to
  explain how every part works." The user's priorities say the resume is not a goal (D-006),
  and on 2026-12-02 the user dropped the "explain" requirement too (D-008). **Accepted by
  the user on 2026-12-05** (recorded in the approval run; `docs/DECISIONS.md`, D-005):
  remove the whole line and add a line of priorities. BRIEF.md is locked and still has the
  old line. The exact wording is block 1 of `docs/phases/phase-01/P01-brief.patch`, for
  the user to apply by hand together with BC-01 to BC-04.
- BC-37 (new, section 9): `CLAUDE.md` line 4 still states the "explain" requirement.
  **Accepted by the user on 2026-12-08** (`docs/DECISIONS.md`, D-025, point a), and
  **applied and locked by the user the same day** (commit 709545e): the sentence is gone
  from CLAUDE.md. The change was the first block of
  `docs/phases/phase-02/P02-locked-files.patch`.
- BC-38 (new, section 9): the licence is **decided by the user on 2026-12-08** (MIT OR
  Apache-2.0; `docs/DECISIONS.md`, D-027). The brief still marks it [PROPOSED] in
  sections 11 and 12. No patch is written for the brief.
- BC-05 to BC-31: not decided, **except BC-17 and BC-25, which are decided** (the user,
  2026-12-08; D-025, point b): BC-17 by D-013, BC-25 by D-010. Phase 1 writes its
  specifications as if the brief were unchanged on the others, and says so where one of them
  matters.
- **Added in the Phase 2 build run, part A (2026-12-08). What changed since the lines above
  were written:**
  - BC-01 to BC-04 and BC-36 are **applied and locked**. The user applied
    `docs/phases/phase-01/P01-brief.patch` on 2026-12-08 (commit fd8a4fb, "P01 approved").
    `git apply --check --reverse` of that patch passes, so all four blocks are in
    `docs/BRIEF.md`. Where a line above says that BRIEF.md "still has the old text" or
    "the old line", it is the record of its day.
  - BC-35's 8 deferred entries were tested with the pinned toolchain (Rust 1.100.1,
    Clippy 0.1.100): Clippy accepts them with no error and no warning. They are the second
    block of `docs/phases/phase-02/P02-locked-files.patch`. **Applied and locked by the
    user on 2026-12-08** (commit 709545e): the lint list has 74 methods, and the five
    copies in the core crates are identical to it. D-025, point e.
- Wording corrected in the fix run of 2026-12-01: BC-01, BC-02, BC-07 and item 1 of section 6.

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
  bug note and add: "a staff post of 2026-09-15 says the load-order problem is fixed in
  6000.6.3f1 and the 6000.7 betas, and that 6000.3 is in the works". (Corrected in the fix run:
  the first version gave 2026-09-17, the date the post was edited. The fix run also first
  called the link between that post and the selection bug an inference; after its second
  review I read the post it replies to, and the link is direct. COMPARISON.md section 4.)

### BC-02. Section 8 and section 5.4: meeting the performance target is not enough for rollback
- The brief's target is 1,000 awake bodies within 8 ms per tick. Rollback re-plays several ticks
  inside one frame. At 8 ms per tick, even 5 ticks back cost 48 ms; a frame is 16.7 ms (R11).
- Corrected in the fix run: the first version called this a contradiction in the brief. It is
  not one. 8 ms is a ceiling, and an engine may be faster. The exact statement is: an engine
  that only just meets the target can roll back at most one tick of a scene of 1,000 awake
  bodies (2 x 8 = 16 ms of a 16.7 ms frame, before save and restore), so the brief needs a
  second target if it wants rollback to be testable.
- This item stays in section 2 so that the numbering of the first run stays readable. By the
  priority scale at the top it is now a B item (something is missing), not an A item (wrong or
  contradictory).
- Change: keep the 8 ms target for host-authoritative scenes and add a second, separate target
  for rollback, for example: "[PROPOSED] a two-player carry scene with 200 awake bodies steps in
  0.5 ms or less, so that 10 re-played ticks and the new one take 5.5 ms plus save and restore".
  (Wording corrected after the fix run's second review: 5.5 ms is 11 ticks.) Also state in
  section 5.4 that rollback is for small active scenes.
- Where those numbers come from: 0.5 ms follows from wanting 10 ticks back inside about a third
  of a frame. "200 awake bodies" is my guess at one busy co-op room; it has no source. It works
  out to 2.5 µs per body, three times stricter than the main target's 8 µs per body. Phase 1
  should replace both with numbers taken from the phase 8 prototypes.

### BC-03. Section 4: the list of what already exists is missing six things
- Evidence in COMPARISON.md: Rapier ships C bindings with a C# example (their README says the
  API reference covers snapshots; Rapier's own snapshot support is documented separately);
  box3d-unity
  is at 0.8.4 with replay and a collision debugger; three forks or ports add rollback snapshots
  to Box3D; Photon Fusion networks Unity's own physics three ways; Quantum 3.1 added synced
  ragdolls; Havok for Unity is being withdrawn.
- Added after the fix run's second review: Quantum also ships a sample game of this genre
  ("Quantum Friendslop"), and Klotho is an open-source rollback framework with its own physics
  for Unity. Both belong in the brief's list if it is updated.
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
  (For a box that starts from rest, `b / c > tan(theta)` covers both, because it only starts to
  slide when `tan(theta) > mu_s >= mu_k`; it is stricter than necessary. A box that is pushed
  can slide while `tan(theta) < mu_k`, and then `b / c > tan(theta)` is not enough: check
  `mu_k < b / c` directly. Corrected in the fix run.) State which coefficient applies when, and
  the speed below which the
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
- **Decided (the user, 2026-12-08; `docs/DECISIONS.md` D-025, point b): by D-013.** D-013
  takes the split this item proposes (an in-process rollback snapshot and a portable,
  versioned image), and the user approved D-013 on 2026-12-05. The design is in
  `docs/spec/NETCODE.md`. The brief's own text was not changed for this item: the user's
  order names no brief change, and the sentence above is not in `docs/BRIEF.md`.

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
- Answered for the spike on 2026-12-16 (D-049, point 6): you install 6000.6.3f1, and the spike runs
  in both versions. `ROADMAP.md` and the brief keep their words.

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
- **Phase 1 did not confirm this (2026-12-02).** `docs/spec/ARCHITECTURE.md` section 8
  proposes the other option BRIEF 8.1 allows: a full pair or contact buffer refuses the step
  with the state unchanged, and nothing is ever dropped. The reasons are there and in
  DECISIONS.md D-010. It waits for the user's decision.
- **Decided (the user, 2026-12-08; `docs/DECISIONS.md` D-025, point b): by D-010, against
  this item's proposal.** D-010 is the rule: a full pair or contact buffer refuses the step
  with the world unchanged, and nothing is dropped. The user approved D-010 on 2026-12-05.
  The default proposed in the first bullet above (drop contacts in a fixed order and finish
  the step) is **not** taken. The sentence "It waits for the user's decision" is the record
  of 2026-12-02. The brief's own text was not changed: BRIEF section 8.1 lets Phase 1
  choose "per limit" between the two, and D-010 is that choice.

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
- Decided by the user on 2026-12-02: inside Phase 2, as G2.7.

### BC-33. ROADMAP: bring a first network lab forward
- The lab is the one differentiator that survives the desk check, and it is engine-agnostic.
  Today it arrives in phase 14 of 18.
- **Corrected in the fix run: the sentence above is no longer true.** D-002 now rates the lab
  "weakened". Every part of it exists in public: a real 3D engine in a carry demo under
  simulated latency, jitter and loss (Lightyear); automated checks that read correction sizes
  under simulated latency (the Colyseus playground); many engines on shared scenes with
  physical checks (Physics Arena). What was not found is anyone publishing the measurements.
  A minimal lab would therefore be a smaller and less novel piece of work than this item
  assumed, and part of it could be learned from those projects. Whether that makes it more
  worth doing early or less is the decision this item asks for.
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
1. Performance target and rollback support (BC-02). Corrected in the fix run: not a
   contradiction, but a gap. The target alone does not make rollback possible. (Left in this
   list so the numbering of the first run stays readable.)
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

## 8. Accepted change to a locked config file

### BC-35. `tools/gate/core-clippy.toml`: the exact text (accepted; applied and locked on 2026-12-02)
- The user accepted the extended ban list on 2026-12-01 (DECISIONS.md D-004). The file is
  locked, so Claude Code did not edit it. The user applied the patch file
  `docs/phases/phase-00/P00-locked-files.patch` by hand on 2026-12-02 (commit ae58d3d) and
  locked again. The locked file's hash is `45cc81a4...`, the value the patch predicted.
  (The first version of this item said "or unlock it for one run". That does not work for
  this file: the guard blocks Claude Code's file tools on everything under `tools/gate/`,
  whether or not the file is in the lock.)
- Decided by the user on 2026-12-02, in two steps:
  1. "The allow-invalid fields stay out until Phase 2." Claude Code read this as "keep every
     entry and drop only the field", wrote a text with 74 entries (commit 0f30684) and asked
     whether that reading was right.
  2. It was not. The user's answer: remove the entries for `gamma`, `ln_gamma`, `erf` and
     `erfc`, for both `f32` and `f64`. Those 8 entries are **deferred to Phase 2, when the
     pinned toolchain exists.** The list becomes 66 entries.
  The text below has 66 entries. It is the same text the patch file produces (checked by
  script; `docs/phases/phase-00/NOTES.md`, "Evidence").
- What changes: the `disallowed-types` block is unchanged. The `disallowed-methods` block grows
  from 18 entries to 66: 33 for `f32` and the same 33 for `f64`. Each 33 is made of:
  - 29 of the 33 methods Rust documents with unspecified precision (the other 4 are the
    deferred ones);
  - `min`, `max`, `clamp` and `mul_add`.
  The number 33 appears twice by coincidence: 33 methods carry Rust's note, and 29 + 4 is
  also 33.
- Deferred to Phase 2: `gamma`, `ln_gamma`, `erf` and `erfc`, for both types (8 entries).
  - Why they wait: the four exist only in unstable Rust today. Clippy's documentation says a
    listed path that does not exist is an error unless the entry sets `allow-invalid = true`.
    Whether the pinned Clippy takes these names, with or without that field, can be tested
    only when the pinned toolchain exists.
    https://doc.rust-lang.org/clippy/lint_configuration.html#disallowed-methods
  - What Phase 2 has to do: test the 8 entries with the pinned toolchain and bring the result
    to the user. Adding them is one more change to this locked file, so it needs the user.
    Nothing in the roadmap or in Prompt 2 says this yet. STATUS.md carries it under "Before
    Phase 2".
  - What is unprotected until then. INFERENCE, not tested: nothing, as long as the pinned
    toolchain is a stable release, because stable Rust refuses to compile a call to an
    unstable method. A gap opens if the pin is a nightly build, or when Rust makes one of the
    four stable and the pin moves to that version. The entries must be in before either.
- NOT TESTED. Rust is not installed on this PC, so nothing was compiled. To check in Phase 2
  with the pinned toolchain (gate G2.4):
  1. That Clippy accepts the 66 entries below.
  2. The 8 deferred entries, as described above.
  3. That a call such as `a.min(b)` on an `f32` is really reported, including when the method is
     passed as a value (for example to `fold`).
- The core will need its own `min`, `max` and `clamp` with one fixed rule for zeros. They must be
  written with comparisons, not by calling the banned methods.

```toml
# Copy this file, unchanged, to every core crate as clippy.toml.
# The gate fails if a copy is missing or different.
disallowed-types = [
  { path = "std::collections::HashMap", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
  { path = "std::collections::HashSet", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
  { path = "std::time::Instant", reason = "simulation must not read the clock" },
  { path = "std::time::SystemTime", reason = "simulation must not read the clock" },
]
disallowed-methods = [
  { path = "f32::powi", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::powf", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::exp", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::exp2", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::ln", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::log", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::log2", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::log10", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::abs_sub", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::cbrt", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::hypot", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::sin", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::cos", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::tan", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::asin", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::acos", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::atan", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::atan2", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::sin_cos", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::exp_m1", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::ln_1p", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::sinh", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::cosh", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::tanh", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::asinh", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::acosh", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::atanh", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::to_degrees", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::to_radians", reason = "route math through the deterministic math module in phys_math" },
  { path = "f32::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
  { path = "f32::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
  { path = "f32::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
  { path = "f32::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
  { path = "f64::powi", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::powf", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::exp", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::exp2", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::ln", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::log", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::log2", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::log10", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::abs_sub", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::cbrt", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::hypot", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::sin", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::cos", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::tan", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::asin", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::acos", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::atan", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::atan2", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::sin_cos", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::exp_m1", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::ln_1p", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::sinh", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::cosh", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::tanh", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::asinh", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::acosh", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::atanh", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::to_degrees", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::to_radians", reason = "route math through the deterministic math module in phys_math" },
  { path = "f64::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
  { path = "f64::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
  { path = "f64::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
  { path = "f64::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
]
```

## 9. After the user's decisions of 2026-12-02

### Accepted brief changes: what is still missing before they can be applied

The user accepted BC-01 to BC-04 on the condition that Claude Code had read them in full. It
had. Read in full on 2026-12-02, in the session that recorded the decisions: this whole file;
all of BRIEF.md; COMPARISON.md (cited by BC-01 and BC-03); RESEARCH.md section 11 (cited by
BC-02); DECISIONS.md D-001 (cited by BC-04). The web sources behind those documents were not
opened again that day.

In Phase 0 no patch was written for these four: the user asked then for a patch for BC-35 and
G2.7 only. Each needed exact wording for the brief first.

**Decided by the user on 2026-12-02:** the brief wording for BC-01 to BC-04 and BC-36 goes in a
second patch at the start of Phase 1. **That patch is written:**
`docs/phases/phase-01/P01-brief.patch`. Its first lines give the old and the new text of every
item and say how each point in the table below was settled. BRIEF.md itself is unchanged
until the user applies the patch.

| Item | Exact brief text exists? | What reading it in full turned up |
|---|---|---|
| BC-01 | Yes: a phrase to replace and a sentence to add | Replaced word for word, the brief's "Not proven:" would introduce a project that does run. The lead-in needs a new word |
| BC-02 | Partly: one sentence, offered "for example", with two placeholder numbers | Its last sentence asks Phase 1 to take the numbers from the phase 8 prototypes. Phase 1 comes first, so the numbers stay [PROPOSED] until phase 8. The item itself says it is now priority B, not A |
| BC-03 | No: a list of eight things, without bullet text or links | Two phrases are looser than the corrected facts in COMPARISON.md. "box3d-unity is at 0.8.4": the newest tag is v0.8.4, its README says 0.8.x, and it has no releases. "Havok for Unity is being withdrawn": it is dropped from Unity's plans from 6.3 on, it is a package for ECS projects, and the Havok backend for GameObject projects is off the roadmap. The brief text should take its wording and links from COMPARISON.md sections 2 and 4 |
| BC-04 | No: it points to DECISIONS.md D-001, point 2 of "What changes if you accept" | That position sentence was accepted with D-001. Path A or Path B is decided after the BC-32 results (D-001), so this part of the brief may change again then |

### BC-36. Section 1: the resume goal, the "explain" requirement and the order of priorities (accepted on 2026-12-05; not applied yet)
- **Accepted by the user on 2026-12-05** ("BC-36 accepted"; recorded in the Phase 1
  approval run; `docs/DECISIONS.md`, D-005). What is accepted is the change below, word
  for word: it is block 1 of `docs/phases/phase-01/P01-brief.patch`. The alternative at
  the end of this item was not taken. BRIEF.md is locked, so the user applies the patch
  and locks again. The lines below are as they were written while the item was a
  proposal.
- What is wrong: section 1 of the brief has "[REQ] It is a resume project. I must be able to
  explain how every part works." Both halves are out of date:
  - On 2026-12-02 the user set priorities (DECISIONS.md D-006): developer adoption first,
    written from scratch second, and "my resume is not a goal".
  - Later that day the user dropped the "explain" requirement (DECISIONS.md D-008): "Reviews,
    not me, carry that job."
- Why this is a proposal: the user asked for these decisions to be recorded in DECISIONS.md.
  The brief was not named, and it is locked. The user said to mark this item "proposed"
  until deciding.
- Change, exact text (rewritten in the Phase 1 run of 2026-12-02 to fit D-008). Remove the
  line
  `- [REQ] It is a resume project. I must be able to explain how every part works.`
  and add one line directly under the heading `## 1. Goals`, followed by an empty line:
  `Priorities when goals compete (DECISIONS.md D-006): first, developer adoption (usable and fully functional for big indie co-op games, Unity first); second, written from scratch.`
- The version of this item written in Phase 0 kept the second half of the old line, as
  "[REQ] I must be able to explain how every part works", because the user had confirmed it
  that day. D-008 withdrew that.
- An alternative the user may prefer to plain removal. It is not in the patch, because the
  user has not stated it as a requirement: replace the line with
  `- [REQ] Every part is documented well enough for an independent review to check it.`
- Where it is: `docs/phases/phase-01/P01-brief.patch`, as its own block of the diff, so it
  can be left out. The patch's first lines say how.
- `docs/CHAT_HANDOFF.md` had the same clauses. That file is not locked. "It is also a resume
  project, so ..." was removed on 2026-12-02 in Phase 0, and "I must be able to explain every
  part" on 2026-12-02 in the Phase 1 run.

### BC-37. `CLAUDE.md` line 4: the "explain" requirement (accepted and applied on 2026-12-08)
- **Accepted by the user on 2026-12-08** ("BC-37 accepted"; `docs/DECISIONS.md` D-025,
  point a). The change is the one given below, word for word: the sentence goes and nothing
  takes its place. It was the first block of `docs/phases/phase-02/P02-locked-files.patch`,
  written in the Phase 2 build run, part A. **The user applied the patch and locked
  (commit 709545e);** Claude Code did not edit the file. CLAUDE.md now has the hash the
  patch's header predicted. The lines below are as they were written while the item was a
  proposal.
- What is wrong: `CLAUDE.md` says, under its title: "The user must be able to explain every
  part of it." The user dropped that requirement on 2026-12-02 (DECISIONS.md D-008).
  CLAUDE.md is locked, and Claude Code reads it at the start of every session.
- Change, exact text. Remove that sentence, so that the paragraph under the title reads:
  `A from-scratch 3D rigid-body engine for developers of co-op games (Unity first, Unreal later).`
- Not in any patch: the user asked for a patch against `docs/BRIEF.md` only. If the user
  accepts this, it is a one-line edit by hand, followed by a new lock.
- Until then: CLAUDE.md and D-008 disagree on this sentence. Claude Code follows D-008, the
  later statement, and does nothing that the sentence alone would require.

### BC-38. Sections 11 and 12: the licence is decided (the user's decision of 2026-12-08; the brief's text is not changed)
- **Decided by the user on 2026-12-08:** "Licence MIT OR Apache-2.0 (set it in every
  Cargo.toml and add both licence files)" (`docs/DECISIONS.md` D-027, point 2). Written in
  the Phase 2 build run, part B.
- What the brief still says: section 11, "[PROPOSED] License the engine MIT OR Apache-2.0.";
  section 12, in the layout, "LICENSE-MIT, LICENSE-APACHE  [PROPOSED]".
- Change, exact text, if the user wants the brief to follow: remove the mark "[PROPOSED] "
  from the line in section 11, and the mark "[PROPOSED]" after the two file names in
  section 12. Nothing else.
- Not in any patch: the order names none, and BRIEF.md is locked. Until it is changed, the
  brief and D-027 differ in these two marks only, and D-027 is the later statement. The two
  files exist, and the manifests carry the field (`acceptance/Cargo.toml` after the user
  applies block 3 of `docs/phases/phase-02/P02-guard.patch`).
- Added in the Phase 2 wrap-up run (2026-12-08): the user applied block 3 (commit
  b974d15), so all eight manifests carry the field, and named the copyright holder
  (`docs/DECISIONS.md` D-031, point 3). **No patch for the brief is written now** (the
  run's answer to its own question; the user can ask for one at any time): nothing reads
  the two marks, D-027 is the statement that counts, and a patch of the brief costs the
  user an unlock, an apply and a new lock. The two marks join the next patch of the
  brief.

### BC-39. `docs/spec/ACCEPTANCE.md`, KT-3: "Sleeping is disabled" (the user's order of 2026-12-08; in a patch, not applied)
- **Ordered by the user** (`docs/DECISIONS.md` D-032, finding F3 of
  `docs/phases/phase-02/P02-gate-REVIEW.md`): "add one line to KT-3 in ACCEPTANCE.md:
  sleeping is off, as in KT-2." This is a change of the acceptance document, not of the
  brief; it is listed here because this file is where changes to locked documents are
  explained (CLAUDE.md). Written in the Phase 2 fix run (2026-12-09).
- What is wrong: KT-2 says "Sleeping is **disabled**". KT-3 names sleeping nowhere and
  says "Body settings not named here (linear and angular damping, speed limits) stay at
  the engine's defaults". All three harnesses of `tools/comparison` ran KT-3 with
  sleeping disabled, and `G2.7-RESULTS.md` did not say so. Read literally, KT-3 lets a
  cube fall asleep: an engine at its defaults could then pass part C with a cube that
  does not move (the review's section 6.3: several part C cases read exactly 0 J on
  Box3D and Rapier with sleeping allowed).
- Change, exact text. In KT-3, at the end of its first paragraph ("Common to all four
  parts"), after the line that ends "from their standard joints. 60 Hz ticks.", one new
  line:
  `Sleeping is **disabled**, as in KT-2 (added after the G2.7 runs, which ran this way; D-032).`
  Nothing else: no number, no rule and no other word of KT-3.
- **A clarification, not a tuning.** The kill tests' numbers and rules were fixed before
  any engine result existed (D-015). This line is added after the results were seen, so
  the record says what it could and could not have changed:
  - The G2.7 results (D-028) were already seen when the line was ordered.
  - The runs behind those results already had sleeping disabled in KT-3. The line
    describes them. No result of `G2.7-RESULTS.md` changes.
  - The gate review ran KT-3 on Box3D and Rapier with sleeping at the engine's default:
    both still FAIL. Jolt was not run that way.
  - The words in brackets on the new line say when it was added and why.
- For this engine: AT-13-01 to AT-13-03 are KT-3 on this engine (G13.1 to G13.3). I did
  not check how each of them takes KT-3's setup over; the Phase 13 plan run reads the new
  line with them (INFERENCE that it applies to them).
- In a patch: block 1 of `docs/phases/phase-02/P02-fix.patch`. `ACCEPTANCE.md` is locked;
  the user applies the patch and locks. **Not applied yet.**

### BC-40 to BC-48. `docs/spec/ACCEPTANCE.md`, Phase 3 tests: wording after the two test reviews (BC-40 to BC-44 proposed in the Phase 3 plan fix run of 2026-12-09; BC-45 to BC-48 added in the plan fix run 3 of 2026-12-10; BC-40 to BC-45 in `P03-accept.patch`, BC-46 to BC-48 in `P03-accept-more.patch`; not applied)

These five items come from `docs/phases/phase-03/P03-test-REVIEW.md` and the user's order
of 2026-12-09 (`docs/DECISIONS.md` D-034). `ACCEPTANCE.md` is locked, so nothing in it
was changed. **No test depends on any of them being applied:** each test already does
what the proposed words say, and says so in its own comments. The items only make the
locked text say what is tested. The line numbers are those of the file as it is locked
today. If the user wants them, the next run writes them as one patch.

**The user's decision of 2026-12-10 (D-035): "BC-40 to BC-44: not now; bundle them into
the patch at Phase 3 approval."** No patch is written for them until then. The plan fix
run 2 of that day added words to BC-41 and BC-43 for the two rules the user decided (a
disabled body; a hull's corners), and a note to BC-43 on what the locked words require.

**The user's order of the same day for the plan fix run 3 (D-036): the patch is written
now, "for me to apply at approval".** BC-40 to BC-44 and the new BC-45 are in
`docs/phases/phase-03/P03-accept.patch`. **Not applied:** the file is locked, and the
user applies the patch at Phase 3 approval. What the run 3 changed in the items:
- BC-43 is rewritten: the image that poisons a world keeps the body at the origin (the
  user's decision on finding M3 of `docs/phases/phase-03/P03-test-REVIEW-2.md`). The
  words about Phase 4 are gone, because no unlock is needed.
- BC-44 has the one NaN of D-036 and says where std math is caught on one computer
  (review 2, m3 and m4). BC-42 has the static body made kinematic (m5).
- BC-40's optional sentence is not in the patch.
- BC-46 to BC-48 are new proposals of the run that the user did not order. They are in a
  second file, `docs/phases/phase-03/P03-accept-more.patch`, which applies on top of
  the first.
Both patches were applied in a clone of commit 3d7b39f outside the project: `git apply
--check` and `git apply` pass, and the patched file has the sha256 written at the top of
each patch.

**The user's decision of the same day for the plan fix run 4 (D-037): an infinity is not
outside a function's domain.** `P03-accept.patch` is rewritten in three places, all in
BC-40 and BC-44 (each item below has the new words under "Rewritten in the plan fix run
4"). `P03-accept-more.patch` is "not applied; keep it for the Phase 3 gate review to
judge" (the user's words); no word of it changed, and it was moved onto the rewritten
first patch (checksums and line numbers). Both were applied again in a clone of commit
65894e6 outside the project: `git apply --check` and `git apply` pass, and the patched
file has the sha256 written at the top of each patch (`0da9e6c6...5157` after the first,
`7e1e04df...5d6e` after the second).

### BC-40. AT-03-03: which value "2 ulp" is measured from, what "its whole domain" is, and what the test catches (proposed)
- What is wrong (review findings m1, m2, m5, m3 and m4):
  - Line 696 has "Expected: the correctly rounded value, computed in the support folder
    with `f64` and rounded to `f32`", and line 700 "at most 2 ulp". `DETERMINISM.md` 4
    says "within 2 ulp of the true value". The two differ by up to half an ulp.
  - Line 694 has "over its whole domain" and does not say whether a NaN, an infinity or
    `ln(0)` belong to it.
  - Line 703 has "Catches: ... std math called directly". It does not, where the
    platform's library is accurate (RUN in the fix run: a module made of `std` calls
    passes all five tests of AT-03-03 on this PC, with at most 1.000 ulp).
  - Line 701 gives 4 ulp for quaternion products and no number for the other helpers,
    and lines 697 to 699 give none for the body point.
- Change, exact text.
  - In "Ranges", after "over its whole domain": ` (every finite `f32` at which the
    function has a real value; `DETERMINISM.md` 4 has the list)`.
  - In "Tolerance", in place of "at most 2 ulp. `sqrt`: 0 ulp (IEEE).":
    `at most 2 ulp from the true value and from the true value rounded to `f32` (the
    first implies the second). `sqrt`: 0 ulp from the root rounded to `f32` (IEEE).`
  - In "Catches", in place of "std math called directly":
    `a `sqrt` that is not the language's. Std math called directly is caught by AT-03-09
    and by the lint (G2.4), not here: an accurate platform library passes this test.`
  - Optional, if the user wants the plan's numbers in the spec: after "Quaternion
    products: 4 ulp of the largest term." the sentence `[PROPOSED] The same for matrix
    products, `dot` and `cross`; 8 ulp for two products in a row (`rotate`, `to_mat3`
    then `mul_vec3`, the turn of `MATH.md` 3.3); 4 ulp of the result for `normalized`
    and `length`. A body point of a body the engine steps: `|w| h` of the speed, plus
    `h |w_dot| |r|`, plus 32 ulp of `|r|` divided by `h`.`
- Why these numbers are not a loosening: the 2, 0, 4 and 8 are the plan's and the
  spec's. What is new is the body-point limit of the stepped body, a check that did not
  exist before (m4).
- In a patch (plan fix run 3, D-036): the three changes of "Ranges", "Tolerance" and
  "Catches" are in `P03-accept.patch`. The optional sentence is in no patch. Review 2,
  finding m3, measured the reason for the new "Catches" again: a math module made of
  `std` calls passes every test on one computer; the lint of G2.4 refuses it (RUN in the
  run 3: Clippy names each of the fake's nine `std` calls as a disallowed method).
- **Rewritten in the plan fix run 4 (the user's decision of 2026-12-10, D-037:
  "Infinity: NOT outside the domain").** The bracket of "Ranges" said that the domain is
  the finite inputs. An infinity is in the domain where IEEE 754 or the limit gives an
  exact result, so the bracket now says where the 2 ulp are measured. Exact text, in
  place of the first change above: after "over its whole domain": ` (measured at every
  finite `f32` at which the function has a real value; at an infinity the result is
  exact and AT-03-09 compares it; `DETERMINISM.md` 4 has the list)`. The changes of
  "Tolerance" and "Catches" are as they were. In `P03-accept.patch`.

### BC-41. AT-03-11: the range of `N`, and the wake rule (proposed)
- What is wrong (review finding m6; the user's decision on choice f): lines 816 to 819
  have "a force `F` for `N` steps gives `v0 + N h F / m`" with "Tolerance: 8 ulp of the
  largest term". No range is given for `N`, and every substep rounds the velocity once
  more, so 8 ulp cannot hold for any `N`. Nothing says what a force does to a sleeping,
  a static or a kinematic body.
- Change, exact text.
  - In "Ranges", at the end: `; `N` from 1 to 8 substeps`.
  - In "Expected", at the end: ` A force, a torque or an impulse on a sleeping dynamic
    body clears its sleep flag and acts as on the same body awake. On a static or a
    kinematic body, and on a disabled body of any type, each is ignored and returns `Ok`
    (D-034, D-035).` (The words about a disabled body were added on 2026-12-10 for the
    user's decision of that day.)
- The tests: `PUSH_MAX_STEPS = 8` in `acceptance/tests/p03_motion.rs`, as the plan
  proposed it; `at_03_11_force_torque_and_impulse_wake_a_sleeping_body`;
  `at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored` (D-035).
- **The range of `N` is needed for the rule to be true** (review 2, finding m7): the
  reviewer's own honest model breaks the 8 ulp from 16 steps on, in 357 of 400 runs.
  Until this item is applied the locked text has a rule with no range.
- In a patch (plan fix run 3, D-036): both changes are in `P03-accept.patch`, with
  "(D-034, D-035, D-036)" at the end. The user confirmed on 2026-12-10 that the rule
  for a disabled body "covers force, torque and impulse, and a disabled body that is
  asleep stays asleep".

### BC-42. AT-03-08: a refusal counts for links; commands pending at the save; the layout (proposed)
- What is wrong (review findings m8, M3 and m12): lines 780 to 782 have "for every field
  of the state listed in `NETCODE.md` 3, changing only that field changes the hash". A
  changed link, count, asset reference or type bit usually makes an image that the
  loader must refuse, so the hash cannot be asked for. Nothing says that a save may
  hold commands that have not acted yet, and nothing ties the bytes to `SNAPSHOT.md`.
- Change, exact text.
  - After "changing only that field changes the hash": ` (a changed link, count, asset
    reference or type bit may be refused by the loader instead)`.
  - In "Expected", after "The same through the portable image and the in-process
    snapshot.": ` The same when a force and a torque were applied before the save and
    have not acted yet. The image has the byte layout of `SNAPSHOT.md` 4.`
- The tests: `at_03_08_rollback_with_pending_forces_replays_bit_for_bit` and
  `at_03_08_image_layout_matches_snapshot_md` in `acceptance/tests/p03_state.rs`.
- **Added in the plan fix run 3 (review 2, finding m5; D-036, a choice of the run):**
  the bracket ends with `; a static body made kinematic may not`. A static and a
  kinematic body both have an inverse mass of zero, so the image with that one type bit
  changed is a possible one (`NETCODE.md` 6: "Flag combinations are possible ones"), and
  a loader that refuses every changed type bit would pass the test for the wrong
  reason. `at_03_08_hash_covers_every_field_of_the_schema` now requires the loader to
  take that image, and requires at least one such case for each seed.
- In a patch (plan fix run 3): `P03-accept.patch`.

### BC-43. AT-03-12: "a huge velocity", and the list of out-of-range values (rewritten in the plan fix run 3 of 2026-12-10; in `P03-accept.patch`; not applied)
- What is wrong (first review, findings M1 and m9; second review, finding M3; the user's
  decision of 2026-12-10, D-036):
  - Lines 828 to 831 have "a test-only snapshot image with a huge velocity ... reports
    `NonFinite` on the next step". A velocity of `f32::MAX` alone gives a finite position
    after one step (`h v` is about 1e36). The words do not say what else the image
    holds.
  - Lines 826 and 827 list "negative mass, zero quaternion, negative friction,
    `mu_k > mu_s`". The test also tries restitution outside 0 to 1, hulls with too
    few points, no volume or too many corners, and capacities above the format's limit.
- Change, exact text.
  - In place of "with a huge velocity, loaded through the normal loader) reports
    `NonFinite` on the next step and refuses": `with a huge velocity and gravity scale
    on a body at the origin, `linear_velocity.y = -f32::MAX` and
    `gravity_scale = f32::MAX`, loaded through the normal loader) reports `NonFinite` on
    the next step, at 30, 60, 120 and 240 Hz with the default substep count and with 1,
    2, 4 and 8, and refuses`.
  - In "Ranges", in place of "`mu_k > mu_s`)": ``mu_k > mu_s`, restitution outside 0 to
    1, a hull with fewer than 4 points, with no volume or with more than 64 corners
    (counted on the corners of the hull, whatever the number of points given), a
    capacity above the format's limit)`. (The words in brackets about the corners were
    added on 2026-12-10 for the user's decision of that day, D-035.)
- **Why this image** (the second review found it; D-036 has the numbers). The first kick
  of the first substep is `v' = v + h g s` (`MATH.md` 3.1). With `v = -f32::MAX`,
  `g = -9.81 m/s^2` and `s = f32::MAX` the sum is past the largest `f32` in every order
  of the operations, in `f32` and in `f64` rounded once, at every `h` from 1/30 s down
  to 1/1920 s, while the body has not moved. Every number in the image is finite, so
  the loader takes it (`NETCODE.md` 6), and the body is at the origin, so a world bound
  of a later phase takes it too. The test runs that model before the engine, with a
  control: the same image with a gravity scale of 1 stays finite for the whole tick.
- **History.** Until the plan fix run 3 this item proposed "a huge velocity and position
  (Phase 3 has no world bound)", the test put the body at `f32::MAX`, and an unlock of
  the test was planned for Phase 4. The plan fix run 2 had looked for a state inside
  4 km that a velocity alone poisons (D-035, point 7) and found none; it did not try the
  gravity scale. The second review did. The planned unlock is removed from STATUS.md.
- What is still open and is not this item's: **nothing bounds `gravity_scale`.**
  `set_gravity_scale` takes any finite number, so a game can poison its own world with
  one call. Whether the setter should have a range is a question of D-036.

### BC-44. AT-03-09: the math module's own hash lines; wasm32 (proposed)
- What is wrong (review findings M2 and m11): line 789 has "Setup: the scenes of
  AT-03-01, 04, 05 and 08 run for 600 ticks". None of those scenes calls a function of
  the math module except `sqrt`, so the title's "One deterministic math module" and line
  797's "Catches: std math" were not tested by anything. Line 793 has "identical on all
  four platforms"; CI has no runner for wasm32.
- Change, exact text.
  - In "Setup", after "run for 600 ticks": `, and every function of the math module over
    the seeded inputs of AT-03-03 and over inputs outside its domain, one hash line for
    each`.
  - In "Expected", at the end: ` wasm32 is built in CI and not run there until a test
    runner for it exists; it is listed by name.`
- The test: `at_03_09_same_hashes_run_against_run` in
  `acceptance/tests/p03_determinism.rs`; the inputs are `support/p03_det_inputs.rs`.
- **Added in the plan fix run 3** (the user's decision of 2026-12-10, D-036: "every
  det:: function outside its domain returns one fixed NaN bit pattern; the test checks
  the bits"; review 2, findings m3 and m4). Two more changes, exact text:
  - In "Expected", after "listed by name in the job's output.": ` Outside its domain
    every function of the math module returns the one NaN with the bits `0x7FC00000`
    (`DETERMINISM.md` 4), and the test compares the bits.` **Which bits is the run's
    choice** (D-036, choice a); the user decided that there is one pattern.
  - In "Catches", in place of "std math,": `std math (through the comparison between
    platforms; on one computer it is the lint of G2.4 that refuses it),`. Reason: a
    module of `std` calls with the NaN rule in front of them passes every test on this
    PC (RUN in the run 3, debug and release), as the second review found.
- In a patch (plan fix run 3): `P03-accept.patch`, all four changes of this item.
- **Rewritten in the plan fix run 4 (the user's decision of 2026-12-10, D-037).** Two of
  the four changes have new words, exact text:
  - In "Setup", after "run for 600 ticks": `, and every function of the math module over
    the seeded inputs of AT-03-03 and over NaNs, the infinities and inputs outside its
    domain, one hash line for each`.
  - In "Expected", after "listed by name in the job's output.": ` Outside its domain (a
    NaN argument, or an input with no defined result) every function of the math module
    returns the one NaN with the bits `0x7FC00000`. At an infinity, and for `ln` at zero,
    it returns the exact result that IEEE 754 or the mathematical limit gives, where
    there is one (`DETERMINISM.md` 4). The test compares the bits of both.`
  The bits are no longer the run's choice alone: the user's order of D-037 names
  "the fixed NaN 0x7FC00000". The table of exact results is in `DETERMINISM.md` 4. The
  test: `check_edge` and `prescribed` in `acceptance/tests/support/p03_det_inputs.rs`.
  In `P03-accept.patch`.

### BC-45. Section 1, "Method bounds": the error shrinks until the rounding floor (the user's sentence of 2026-12-10; in `P03-accept.patch`; not applied)
- What is wrong (review 2, finding B1, a blocker): line 161 has "the error must shrink
  when the step is halved". For AT-03-04 an honest engine with `f32` state does not do
  that from 120 to 240 Hz: the method's error falls by four, the rounding of the stored
  state is paid once for every step and does not fall. The reviewer's baseline engine
  has 0.1792%, 0.0493% and 0.0594% at 60, 120 and 240 Hz in one seed, every case inside
  its limit, and the test failed it on the shrink check.
- Change, exact text (the user's words, D-036): in place of "and the error must shrink
  when the step is halved.": `and the error must shrink when the step is halved, until
  it reaches the rounding floor of the stored `f32` state.`
- The user's decision (option (a) of the review): "The engine's shrink check runs from 60
  to 120 Hz only; the per-case limits apply at all three rates; the reference model's
  shrink check stays at all three."
- The test: `at_03_04_intermediate_axis_flip` in `acceptance/tests/p03_motion.rs`
  (`SHRINK_RATES_MODEL = 3`, `SHRINK_RATES_ENGINE = 2`). No limit changed: 2%, 1% and
  0.5% hold for every case at the three rates.
- Measured in the run 3 on the test's reference model with `f32` state, largest error of
  a seed of 100 cases: 0.18% to 0.34% at 60 Hz, 0.07% to 0.09% at 120 Hz, 0.03% to 0.14%
  at 240 Hz. With `f64` between steps: 0.04% to 0.08% at 120 Hz, 0.01% to 0.02% at
  240 Hz. In one seed of three the model with `f32` state grows from 120 to 240 Hz
  (0.0856% to 0.1363%), as the baseline engine does in another (0.0493% to 0.0594%).

### BC-46. AT-03-10: the first step and bodies that come and go (proposed by the plan fix run 3; in `P03-accept-more.patch`; NOT ordered by the user; not applied)
- What is wrong (review 2, finding M1; the user's decision, D-036: "the measured scenes
  add and remove bodies between steps, the first step is measured too, and a buffer held
  by the world or behind a lazy static that grows inside step() must fail"): line 801
  has "10 warm-up ticks, then 1,000 measured", and line 808 "Catches: a hidden `Vec`
  growth". A buffer that the first step makes, or that grows only when the number of
  bodies grows, allocates in the warm-up ticks or never in a world of constant size, and
  passed.
- Change, exact text.
  - In "Setup", after "then 1,000 measured.": ` The warm-up ticks are counted too and
    held to the same zero, the first step of a world included: a world is ready when it
    is created. Between steps bodies are created and destroyed, so that their number
    rises to the world's capacity, falls and rises again.`
  - In "Catches", in place of "a hidden `Vec` growth.": `a hidden `Vec` growth, also of a
    buffer that is made by the first step, that grows only when the number of bodies
    does, or that sits behind a lazy static.`
- The test already does this (`acceptance/tests/p03_alloc.rs`); the words only make the
  locked text say so. "A world is ready when it is created" is the run's reading of
  CLAUDE.md "Never" 11, "after warm-up" (D-036, choice i).

### BC-47. AT-03-11: the angular effect of a force and a torque; one tick; the wake modes (proposed by the plan fix run 3; in `P03-accept-more.patch`; NOT ordered by the user; not applied)
- What is wrong (review 2, findings M2, m6 and m8; the user's decision on M2, D-036:
  "check the VALUE of the angular effect: a force at a point gives r x F (several points
  and directions), and a torque is applied in the stated frame"): lines 816 and 817 give
  the angular rule for an impulse only. Nothing says in which axes a force and a torque
  are given, how long they last, or what `set_body_state` does to the sleep flag.
- Change, exact text.
  - In "Expected", at the end: ` A force `F` at a point and a torque `T`, both in world
    axes, change the angular momentum about the centre of mass by `N h (r x F + T)` over
    a tick of `N` substeps, `r` from the centre of mass to the point at the time of the
    call (Euler's law for a rigid body). A force or a torque is cleared at the end of its
    tick on every body, simulated or not. `set_body_state` wakes a body as its mode says
    (`MATH.md` 12).`
  - In "Tolerance", at the end: ` [PROPOSED] For the angular momentum over a tick: 8 ulp
    of the largest term and 5 more for each substep. Reason: every substep stores the
    orientation and the angular velocity as `f32` again.`
  - In "Catches", at the end: `, a force at a point with no `r x F`, a torque applied in
    the wrong frame`.
- **Why the limit is not a loosening.** The check did not exist. The 8 is AT-03-11's
  own; the 5 for each substep are for what a tick of several substeps adds (1 ulp for
  the stored angular velocity and 4 for the stored orientation, derived in the comment
  of `TURN_LIMITS` in `p03_motion.rs`). The test's reference model with `f32` state
  measures at most 1.50, 2.24, 3.04 and 4.68 ulp at 1, 2, 4 and 8 substeps, where 13,
  18, 28 and 48 are allowed, and the reviewer's baseline engine at most 1.24 ulp at 1
  substep and 3.06 ulp at 4, where 13 and 28 are allowed: **the limit is 8 to 10 times
  wider than what was measured.** It was derived as a worst case and not fitted to a
  measurement. The user may want it tighter; then it is a number to set before the
  lock.
- The tests: `at_03_11_force_at_a_point_and_torque_turn_the_body`,
  `at_03_11_force_and_torque_do_not_outlive_their_tick` and
  `at_03_11_set_body_state_wakes_as_its_mode_says` in `acceptance/tests/p03_motion.rs`.

### BC-48. AT-03-02: mass properties after `destroy_shape`; a shape on a moving body (proposed by the plan fix run 3; in `P03-accept-more.patch`; NOT ordered by the user; not applied)
- What is wrong (review 2, findings m1 and m2; the user's decision, D-036: "All minor
  findings, including a test that calls destroy_shape and catches a do-nothing
  version"): line 676 has "no stepping (values at creation)". No test called
  `destroy_shape`, and the rule of `ARCHITECTURE.md` 6 for a shape attached to or removed
  from a moving body was [PROPOSED] and in no test.
- Change, exact text.
  - In "Expected", at the end: ` After `destroy_shape` a body has the mass properties of
    the shapes that are left. A shape attached to or removed from a moving body leaves
    its origin, its rotation and its angular velocity as they were, and the velocity of
    the new centre of mass is `v + w x (x_com_new - x_com_old)` (`ARCHITECTURE.md` 6).`
  - In "Tolerance", at the end: ` [PROPOSED] After a shape is attached or removed: the
    velocity within 8 ulp of the largest term, the origin within 3 ulp of the largest
    position involved.`
  - In "Catches", at the end: `, a `destroy_shape` that does nothing`.
- **The two limits are new, for a check that did not exist.** Measured: the test's
  reference model is within 0.93 ulp for the velocity and 1.00 ulp for the origin, and
  the reviewer's baseline engine within 0.91 and 1.00.
- **This makes a [PROPOSED] rule a tested one.** The review offered two ways: a test, or
  to leave the rule untested and say so in PLAN.md. The run wrote the test, because the
  user ordered all minor findings fixed. The rule itself (the origin stays; every point
  of the body keeps its velocity) is still marked [PROPOSED] in `ARCHITECTURE.md` 6 and
  is asked back in D-036. **Decided since: "ARCHITECTURE.md 6 shape rule: decided as
  written; remove [PROPOSED]" (the user, 2026-12-10, D-037).** The mark is removed there.
  The two limits of this item are still [PROPOSED], and the item stays in
  `P03-accept-more.patch` for the Phase 3 gate review to judge (D-037).
- The tests: `at_03_02_compound_without_a_destroyed_part` in
  `acceptance/tests/p03_mass.rs`; `at_03_02_a_part_attached_or_removed_keeps_the_motion`
  in `acceptance/tests/p03_motion.rs`.

### BC-49 to BC-55. `docs/spec/ACCEPTANCE.md`: tests of the Phase 4 plan (two patches in `docs/phases/phase-04/`; both applied by the user on 2026-12-15, commit 1ebd516; D-044)

The paragraphs below were written before the user applied the patches and are kept as they
were.

**Plan fix run 2 (2026-12-15), on the user's order after the test review (D-043):** BC-49,
BC-50 and BC-51 changed, and BC-53 to BC-55 are new. All six are in `P04-accept.patch`. The
texts below are the patch's, to the word. BC-52 is as it was.

**The user's order of 2026-12-14 (`docs/DECISIONS.md` D-042, point 9):** "BC-49 to BC-51:
write them as docs/phases/phase-04/P04-accept.patch for ACCEPTANCE.md; I apply it when the
Phase 4 tests are locked." That patch holds the exact text of the three below. **BC-52 is
added by the plan fix run and is not named in the order:** one sentence of AT-04-04 that
the user's limit for pairs (D-042, point 5) changes. It is a file of its own,
`P04-accept-more.patch`. The rules of BC-50 and BC-51 are the user's
decisions now (D-042, points 2 to 4). The paragraph that follows is the plan run's, kept
as written.

`ACCEPTANCE.md` is locked, so nothing in it was changed. The tests exist in
`acceptance/tests/p04_*.rs` and are not locked. Each quotes the document that states its
rule, so **no test depends on these lines being applied**; the lines make the locked text
say what is tested. BC-49 is the user's order (`docs/DECISIONS.md` D-039 and D-040: "New
locked tests owed from Phase 3 go into Phase 4's test files (no unlock)"; `docs/STATUS.md`:
"Each needs its line in `ACCEPTANCE.md` (a proposal in `docs/research/BRIEF_CHANGES.md`
first)"). BC-50 and BC-51 hold rules that are the plan run's proposals
(`docs/DECISIONS.md` D-041): **if the user decides a rule otherwise, the item and its
test change.** If the user wants the lines, the next run writes them as one patch in a
clone outside the project.

### BC-49. Phase 3: four tests the gate review found missing, AT-03-14 to AT-03-17 (in `P04-accept.patch`)
- What is wrong (`docs/phases/phase-03/P03-gate-REVIEW.md`, findings m1, m2 and m3, and
  the four rules of D-039): the review's mutations M16 (gravity and damping on kinematic
  bodies), M08b (`dot` summed in `f32`) and M13 (free lists first in, first out) pass all
  31 locked tests, and the four rules of D-039 have unit tests only.
- Change, exact text: after AT-03-13, add:

  ```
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
  ```
- The tests, all in `acceptance/tests/p04_owed.rs`: `at_03_14_kinematic_motion`;
  `at_03_15_sums_of_products_are_rounded_once`; `at_03_16_free_lists_are_stacks`;
  `at_03_17_restore_removes_later_assets`, `at_03_17_push_on_a_body_with_no_mass`,
  `at_03_17_hull_shape_of_a_missing_asset`,
  `at_03_17_loader_refuses_a_push_on_a_body_that_takes_none`.
- **They pass today** (RUN, 2026-12-14, debug and release): the code they hold in place is
  Phase 3's. Each runs its wrong models first.
- **One tolerance is new: AT-03-14's `(N + 1) ulp(Xmax)`.** It is AT-03-01's own bound with
  one term left out, so it is tighter than the bound the user approved, not wider.
- No table of gate items in `ACCEPTANCE.md` needs a new row: these are Phase 3 rules
  (G3.3, G3.1, G3.6) with tests in a Phase 4 file.

### BC-50. Phase 4: AT-04-06, query arguments (in `P04-accept.patch`; the rules are accepted: D-042, points 3 and 4)
- What is wrong: AT-04-03 compares valid queries with brute force. No test says what a
  query does with a ray that is not valid, with a buffer that is too small, with a query
  volume the engine cannot test yet, or with a disabled or sleeping body. BRIEF 8.1:
  "[REQ] No silent loss."
- Change, exact text: after AT-04-05 (BC-51), add:

  ```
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
    position that is not finite; a rotation of length 2. An output buffer one short of the
    hits. The filter by body type, and one body left out.
  - Expected: a ray whose direction is not of length 1 within 1e-3, or with a number that
    is not finite, or with a negative length, returns `InvalidArgument`; so does a query
    volume with a size that is not positive or a rotation that is not a unit quaternion.
    A buffer that is too small returns `BufferTooSmall` with the number of hits. A
    capsule or a hull as a query volume returns `Unsupported` until the narrow-phase
    exists. A disabled body is never found; a sleeping one is found like an awake one. A
    ray that starts inside a shape hits it at t = 0 with the normal against the ray. No
    query changes the world.
  - Tolerance: AT-04-03's for the distances and the normals. Reason: the same. For a ray
    that starts inside a shape the distance is 0 and the point is its origin, exactly.
  - Catches: a NaN that reaches the tree walk; a direction used without being normalised;
    hits left out when the buffer is full; a query volume replaced by its box or its
    ball; a disabled body that answers queries; a ray from inside a shape that misses it,
    finds its far side or has the normal of a face.
  - Negative check: N-oracle: each refused query is asked again with the one bad number
    made good and must then return the hits the brute-force oracle gives.
  ```
- The test: `at_04_06_query_arguments` in `acceptance/tests/p04_queries.rs`.
- **Added on the user's order of 2026-12-15 (D-043, point 4; finding m7):** "a ray that
  starts inside a shape hits it at t = 0 with the normal against the ray". The rule was in
  the documentation of `RayHit` and in PLAN.md C9, and the test held it, with no line here.
  The four rays from inside are new in the test.
- The rules were proposals of the plan run (D-041) and are accepted (D-042, points 3 and
  4: "accepted (capsule/hull overlap Unsupported until Phase 6)"). `ARCHITECTURE.md` 6
  gave `ray_cast` and `overlap` plain return values with no error; they are a `Result`.

### BC-51. Phase 4: AT-04-05, the world bound (in `P04-accept.patch`; the user's decisions D-034 and D-042, point 2)
- What is wrong: the user decided on 2026-12-09 that the bound "is enforced from the phase
  that adds the broad-phase" (D-034; known limit K19 in `docs/STATUS.md`). No test names
  the bound.
- **Changed in the plan fix run by the user's answer** (D-042, point 2): "any image the
  engine writes, its loader must accept. The loader accepts bodies outside the bound and
  counts them like step does; it refuses only non-finite values and the other BadImage
  cases." The plan run's text had the loader refuse a position outside.
- Change, exact text: after AT-04-04, add:

  ```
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
  ```
- The tests, in `acceptance/tests/p04_bound.rs`:
  `at_04_05_commands_refuse_a_position_outside_the_bound`,
  `at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it`,
  `at_04_05_the_loader_takes_every_image_the_engine_writes`,
  `at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched`,
  `at_04_05_pairs_with_bodies_far_outside_the_bound`.
- `ARCHITECTURE.md` 4.2 and `NETCODE.md` 6 say the same since the plan fix run (neither is
  locked). `ROADMAP.md` has no gate item for the bound; whether it gets one is the user's
  to say.
- `World::out_of_range_bodies` is the plan fix run's reading of "counts them like step
  does" (D-042, point 2) and not the user's words.

### BC-52. Phase 4: AT-04-04, the fixed limit holds for pairs too (added by the plan fix run; in `P04-accept-more.patch`; accepted and applied by the user on 2026-12-15, D-044)
- What is wrong: the user decided "a fixed upper limit of 2^24 like bodies, with the
  documented status when exceeded" for pairs (D-042, point 5). AT-04-04 names bodies and
  shapes only: "A `WorldConfig`, or a `reserve`, that asks for more than 2^24 bodies or
  more than 2^24 shapes returns `InvalidArgument`". `ARCHITECTURE.md` 8 has the limit
  since the plan fix run.
- Change, exact text. In AT-04-04, "Expected", in place of `that asks for more than 2^24
  bodies or more than 2^24 shapes returns `InvalidArgument``: `that asks for more than
  2^24 bodies, more than 2^24 shapes or more than 2^24 pairs returns `InvalidArgument``.
- It adds a check and takes none away.
- The test: `at_04_04_a_request_above_the_limit_allocates_nothing` in
  `acceptance/tests/p04_reserve.rs`.
- **No rule is proposed for `at_03_08_the_image_holds_the_enlarged_boxes`**
  (`acceptance/tests/p04_image.rs`): `ACCEPTANCE.md` section 5 asks for it in E4,
  "AT-03-08's schema-driven coverage, extended by each phase's own restore test". Its case
  count is in BC-55.

### BC-53. Phase 4: AT-04-03, the normal of a ray hit (in `P04-accept.patch`; the user's order D-043, point 2)
- What is wrong (`docs/phases/phase-04/P04-test-REVIEW.md`, M2): the text names the hit shape
  and the distance. The test held the normal to length 1 and "against the ray" only, so an
  engine that always returns the direction against the ray passed every test.
- Change, exact text. In AT-04-03, at the end of "Expected", add:

  ```
    The normal of a hit is the shape's outward surface normal at the hit point; at an edge
    or a corner, that of any face that meets there; for a ray that starts inside the shape,
    the direction against the ray (AT-04-06).
  ```

  After "the oracle in `f64`." in "Tolerance", add:

  ```
    A shape whose surface the ray or the volume only touches, within
    that tolerance of the shape's size, may be reported or not. Normal: the length of the
    difference of the two unit vectors is within 1e-3; on a surface of radius `r` within
    1e-3 + `e / r`, where `e` is the distance the hit point may be off. Reason: 1e-3 is the
    engine's own rule for a unit vector, an `f32` normal is a thousand times better, and the
    normal of a round surface turns by `e / r` over the distance `e`.
  ```

  In "Catches", after "order from tree layout": `; a normal that is always the direction
  against the ray, points inwards or is not turned with the body.` At the end of "Negative
  check", add:

  ```
    N-oracle: so must a normal that is always the direction against the ray, one that points
    inwards, one that is not turned with the body, and one from the middle of the shape.
  ```
- The sentence about a shape that is only touched is not a new rule: the test has had it
  since the plan run (PLAN.md section 11, U8), and no line said so.
- The size of the tolerance is the run's choice (D-043, point 2).
- The test: `at_04_03_rays_equal_brute_force` in `acceptance/tests/p04_queries.rs`; the rule
  is `check_normal` in `acceptance/tests/support/p04_query.rs`.

### BC-54. Phase 4: AT-04-04, many pairs at once (in `P04-accept.patch`; the user's order D-043, point 1)
- What is wrong (`P04-test-REVIEW.md`, M1): the buffer was always exactly one pair short, so
  "the number needed" was always the capacity plus one. An engine that reports that number
  and has not counted passed every test.
- Change, exact text. In AT-04-04, "Ranges", in place of `65,536; 3 seeds.`:

  ```
    65,536; 3 seeds, and 100 cases of each capacity for each seed. For pairs, as many cases
    again in which the last body adds many pairs at once, so that the number needed is more
    than the capacity plus one.
  ```

  At the end of "Negative check", add: `N-oracle: "the capacity plus one" must be the wrong
  number in every case with many pairs at once.`
- The test: `at_04_04_pair_capacity` in `acceptance/tests/p04_capacity.rs`.

### BC-55. The number of cases, where it is under 100 for each seed (in `P04-accept.patch`; the user's order D-043, point 3)
- What is wrong (`P04-test-REVIEW.md`, m1): section 1 asks for "at least 100 cases per seed
  unless it says otherwise". Several Phase 4 tests ran fewer, and no text said so.
- Change. Where 100 cases cost little the tests now run 100 (AT-03-14, AT-03-17, AT-04-04,
  AT-04-05), and the texts of BC-49, BC-51 and BC-54 say it. The others get their real count
  and the reason at the end of "Ranges". Exact text:
  - AT-03-08: `Cases of the part that Phase 4 adds (the enlarged boxes in the image): 2
    scenes for each seed, of 10 and of 100 shapes, 60 ticks with commands between them. That
    is fewer than the 100 of section 1, because the case there is a changed image and not a
    scene: about 400 changed images for each seed.`
  - AT-03-09: `Cases in Phase 4: the 5 scenes of AT-04-01 for each seed, 300 ticks, each run
    twice. Fewer than the 100 of section 1, because the two runs are compared after every
    tick: 1,500 comparisons for each seed.`
  - AT-03-10: `Cases in Phase 4: the 5 scenes of AT-04-01 for each seed. Fewer than the 100
    of section 1, because every step is counted on its own: 1,010 in each scene, 5,050 for
    each seed.`
  - AT-04-01: `Cases: 5 scenes for each seed, the first of 10 and the second of 2,000 shapes,
    and one scene built by hand at 60 and 120 Hz (260 ticks). Fewer than the 100 of section
    1, because the case is a tick and not a scene: the pair list of every tick is compared,
    so 1,500 lists for each seed; and the oracle tests every pair of up to 2,000 shapes at
    every tick, so 100 scenes would cost twenty times as much for more of the same. For each
    seed the scenes must hold pairs of two shapes of which one is at least 1,000 times as
    large as the other, pairs that only `SPECULATIVE_MARGIN` gives and pairs that only a
    motion box gives.`
  - AT-04-02: `Cases: the 5 scenes of AT-04-01 for each seed, each with its own two ticks.
    Fewer than the 100 of section 1, because a scene is run four times for up to 600 ticks
    (without a break, after each kind of snapshot, after the rebuild) and compared after
    every tick.`
  - AT-04-03: `Cases: the 5 scenes of AT-04-01 for each seed, queried at 20 moments of their
    300 ticks. Fewer than the 100 of section 1, because the case is a query and not a scene:
    50,000 rays and 50,000 volumes for each seed, each against every shape.`
  - AT-03-16 and AT-04-06: in their texts, BC-49 and BC-50.
- The last sentence of AT-04-01's text writes down what the test asserts about its own
  scenes; the pairs of very different sizes are new there (finding m8).

## From the Phase 5 plan run (2026-12-16)

The exact text of all three is `docs/phases/phase-05/P05-accept.patch`, for
`docs/spec/ACCEPTANCE.md`. Not approved yet. The tests are written to the new text.

### BC-56. Phase 5: AT-05-01, AT-05-02 and AT-05-03, what their texts leave open
- What is wrong:
  - AT-05-01 gives "1e4 random rotations, vectors and angular velocities" for the conversion
    functions and no range for the way through the C interface or for the Unity scene. Its
    Unity tolerance, 1e-5 over a tilted spin, cannot be met at every speed: the engine's turn
    falls short by `(w h)^2 / 12` of the angle (`MATH.md` 3.3), and over one second that is
    more than 1e-5 rad from 1.9 rad/s on (from the formula, with 240 substeps; a first version
    of the test with faster spins failed on a right engine, RUN).
  - AT-05-02 says "the same as a C program in CI on the three native platforms". The pinned
    toolchain has no C compiler, and AT-16-01 brings a C++ program later.
  - AT-05-03 has its negative check on the Rust side only. `docs/spec/FFI.md` section 15 names
    Unity's threads as the thing it is least sure about.
- Change: AT-05-01 says the cases of the two new parts, that the spins of the Unity scene go up
  to 1.04 rad/s and why, and that the state hash of a Unity world equals that of an engine world
  with converted numbers, in Rust and in the Unity scene (without this a library that converts
  nothing passes the Unity scene: RUN). **The tolerances stay.** AT-05-02: a Rust program that declares the C
  functions and structs for itself; every bad handle goes to every call that takes one. AT-05-03:
  the 10,000 quiet steps also on Unity's main thread, a managed thread and a job's thread.
- The tests: `acceptance/tests/p05_convert.rs`, `p05_errors.rs`, `p05_float_env.rs`; in
  `integrations/unity/com.physics-engine.unity/Tests/`: `TiltedSpinTests.cs`,
  `PanicAndHandleTests.cs`, `LayoutTests.cs`, `FloatEnvironmentTests.cs`.

### BC-57. Phase 5: a new test AT-05-04, a mass that the host sets
- What is wrong: known limit K21. `docs/STATUS.md` asks the Phase 5 plan for the rule and "the
  locked test"; ACCEPTANCE.md has none.
- Change: AT-05-04, after AT-05-03. The rule is in `docs/phases/phase-05/PLAN.md` section 6, with
  what was measured in Unity 6000.3.9f1.
- The tests: the five of `acceptance/tests/p05_mass.rs`;
  `AT_05_04_TheMassOfTheComponentIsTheMassOfTheBody` in `TiltedSpinTests.cs`. They need
  `P05-locked.patch` too: the set mass is state, so the image gets format version 3, which the
  locked helpers of Phases 3 and 4 do not know.

### BC-58. Phase 5: a new test AT-05-05, a system without memory
- What is wrong: finding m10 of the Phase 3 gate review. A world with huge capacities ends the
  process when there is no memory (RUN: exit code 0xc0000409), and no test says otherwise.
  `docs/spec/FFI.md` section 4 promises an error, `CapacityExceeded`, which tells a host to ask
  for more.
- Change: AT-05-05, after AT-05-04: the new code 15, `OutOfMemory`; everything else stays what it
  was. Outside ACCEPTANCE.md: the sentence of `FFI.md` 4 and the table of `ARCHITECTURE.md` 7.
- The tests: the three of `acceptance/tests/p05_memory.rs` (four since BC-59).

### BC-59. Phase 5: what the test review changes in AT-05-01, 02 and 05, and in the gate
- Your order of 2026-12-16 (D-049), on `docs/phases/phase-05/P05-test-REVIEW.md`. **Nothing is
  loosened:** no tolerance, range or case count went down, and no test went away.
- What was wrong, and the change:
  - M1: a C# layer that works out the motion by itself passed every Unity test. AT-05-01 gets a
    second Unity scene without a solution in closed form; its expected values are the library's own,
    from a second world that the test drives without the package. With it, the refusal of a tick that
    is not Unity's (m8).
  - M2: a small allocation that ended the process inside `phys_world_create` passed every test.
    AT-05-05 refuses every request inside the create calls of the C interface; `reserve` of assets is
    tested too (m9).
  - M3: a body of a destroyed world was taken by the next world in its place. AT-05-02: refused by
    every later world, always; no handle is given twice. With it, the order of the checks (m4).
  - M4: the gate did not run the Unity tests. `tools/gate/gate.json` gets the command
    `unity-tests`, from phase 5 on, and wider patterns for tests that are left out (m11).
- The patches: `P05-accept.patch` (the texts), `P05-tests.patch` (the locked Rust tests),
  `P05-gate-config.patch`. The Unity tests and `run_tests.py` are not locked yet and were edited.
- The tests: three new ones in Rust (`at_05_02_two_faults_in_one_call`,
  `at_05_02_handles_of_destroyed_worlds`, `at_05_05_the_c_interface_without_memory`) and three in
  Unity (`AT_05_01_ThePushedSceneMovesAsTheLibrarySays`, `AT_05_01_ATickThatIsNotUnitysIsRefused`,
  `AT_05_02_HandlesOfADestroyedWorldAreRefusedInItsPlace`); more cases in six files.

### BC-60. Phase 6: AT-06-02 asks for a cover that four points cannot always give (PROPOSED, 2026-12-24)
- What is wrong. `docs/spec/ACCEPTANCE.md`, AT-06-02: "face contacts give 3 or 4 points whose convex
  hull covers at least 90% of the true contact polygon's area", with the reason "four points cannot
  cover every polygon exactly". For some polygons they cannot cover 90% either. The most that four
  corners can cover: 0.667 of a regular hexagon, 0.724 of a pentagon, 0.707 of an octagon
  (`at_06_02_four_points_cannot_cover_every_polygon`, by trying every four corners). Two boxes
  already meet in polygons of up to eight corners. In the test's own random pairs it is 5 to 12% of
  the face contacts. So **no engine that keeps to four points can pass the text as it stands.**
- Change: after "(the oracle clips in `f64`)" add: "; where no four corners of that polygon can cover
  90% of it, at least 90% of the most that four of them can cover, one of them as deep as any".
- **The 90% stays wherever four points can reach it.** The test takes it literally there, and prints
  how many pairs are judged by the second rule.
- Options: A. as proposed. B. A lower figure for all (0.6): it would let a worse choice pass where a
  good one exists, so it loosens the test. C. More than four points: against the brief, 5.6.3
  ("reduced to at most 4 points").
- Recommended: A. The patch: `docs/phases/phase-06/P06-accept.patch`.

### BC-61. Phase 6: five places in AT-06-01, 02 and 05 where the text can be read in two ways (PROPOSED, 2026-12-24)
- What is unclear, and how the tests read it. None of these readings makes a tolerance wider or a
  range or a count smaller than the text says.
  1. AT-06-01: "sizes 0.02 to 5 m" beside "size ratio up to 1e3". 5 / 0.02 is 250. Read: in the case
     "size ratio" one shape is as small as 5 mm, so that 1e3 is reached; everywhere else 0.02 to 5 m.
  2. AT-06-01: "depth within 1e-4 relative + 2e-5 m" beside `docs/spec/MATH.md` 6.4, which prefers a
     face "unless the edge axis is better by more than 5% of the depth plus 0.1 mm". Both cannot hold
     for one number. Read: `penetration` returns the least depth and is held to AT-06-01; the points
     of `contact` may be measured along a direction that is worse by at most what 6.4 allows.
  3. AT-06-02: "face on face, edge on face and edge on edge", but the 90% is about an area, and an edge
     on a face has none. Read: the points that lie within 1e-4 m of the contact's level must span 90%
     of the length of the edge that lies there. This is a rule of mine beside the text.
  4. AT-06-03 ("1e6 random and adversarial pairs") and AT-06-05 ("1e4 random casts and closest-point
     queries per pair"): read as totals over the three fixed seeds. The seed from `PHYS_ACCEPT_SEED`
     comes on top.
  5. AT-06-05: "The cast stops at a small target gap" and a cast that misses "by less than that target
     gap" is counted and not judged. The text does not say how small. Read: 2e-5 m, the length that
     AT-06-01 allows a distance to be wrong by. With the 5 mm of `MATH.md` section 1 the touch of a
     short cast is wrong by more than "1e-3 of the cast length" (wrong engine 28, RUN).
- Change: the readings go into the text of the three tests. The same patch.

### BC-62. Phase 6: AT-05-02 says nothing of two calls at once (PROPOSED, 2026-12-24)
- What is wrong. Since the Phase 5 fix run two locked tests of AT-05-02 are about calls that meet
  (`p05_errors.rs`, `p05_threads.rs`), and finding m-f was about one of them. ACCEPTANCE.md names
  neither, so nothing says what they have to show.
- Change: under "Ranges" and "Expected" of AT-05-02 one sentence each: two or three threads in every
  order of their steps, without the clock; `Busy` only if another call used that same world at some
  moment of the call. The same patch.

**BC-60 to BC-62: accepted by the user on 2026-12-24** (`docs/DECISIONS.md` D-058, points 2 and 5). Two
corrections to BC-61 after the test review: its first sentence is wrong. Readings 2 and 4 do ask for less
than the text can be read to ask (finding F11), and the header of the patch now names them beside BC-60.
Reading 5 stays for casts that miss; for casts that hit, BC-63 replaces it.

### BC-63. Phase 6: AT-06-01 to 06-06 say what the user decided on the test review, and AT-06-07 is new (2026-12-24)
- Why: D-058. The text of `docs/spec/ACCEPTANCE.md` has to ask for what the tests ask.
- Change, all in `docs/phases/phase-06/P06-accept.patch`:
  1. AT-06-05: a hit is never late, and early by at most 1e-5 of the way (F1). The old text allowed
     1e-3 both ways. Half of the pairs in the other order of kinds (F4). Casts of length zero (F8).
  2. AT-06-03: "the engine's own counter" is that of the distance search (F1). Bad numbers are
     refused by name and counted (F9).
  3. AT-06-02: leaning faces, 0.06 to 10 degrees (F5); (hull, box) beside (box, hull) (F4).
  4. AT-06-01: a capsule with no cylinder part is the sphere, bit for bit (F8).
  5. AT-06-06: casts the other way round; IDs name the same places in both orders (F4). The run's own
     number: up to 2% of the points may break the ID rule [PROPOSED].
  6. AT-06-07, new: saves around a rebuild of the trees (F10).
- **No tolerance gets wider and no count smaller by this entry.**

### BC-64. Phase 6: AT-04-03 and AT-04-06 for capsules and hulls as query volumes (2026-12-24)
- Why: D-042, point 4, left them `Unsupported` "until Phase 6"; D-057, point 4, and D-058 lift it. The
  locked test `at_04_06_query_arguments` asks for `Unsupported`, so the build run could not do what the
  decision says without breaking it.
- Change: `docs/phases/phase-06/P06-queries.patch` (the locked test) and two places in
  `P06-accept.patch` (the texts). A new test, `acceptance/tests/p06_queries.rs`, asks 10,000 capsules
  and hulls in each scene of AT-04-01 and compares with the exact distance and depth.
- The order of refusals is the run's choice: a bad number before a missing asset, as `create_shape` has
  it.
