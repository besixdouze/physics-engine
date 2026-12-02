# Source diff

````diff
diff --git a/.claude/settings.json b/.claude/settings.json
index 9b2bfbd..eb52431 100644
--- a/.claude/settings.json
+++ b/.claude/settings.json
@@ -7,7 +7,7 @@
         "hooks": [
           {
             "type": "command",
-            "command": "python3 \"$CLAUDE_PROJECT_DIR\"/tools/guard/protect_files.py",
+            "command": "python \"$CLAUDE_PROJECT_DIR\"/tools/guard/protect_files.py",
             "onFailure": "block"
           }
         ]
diff --git a/docs/DECISIONS.md b/docs/DECISIONS.md
index 12ab07f..3fd5653 100644
--- a/docs/DECISIONS.md
+++ b/docs/DECISIONS.md
@@ -11,3 +11,194 @@ Newest last. A decision is final only when "Approved" has a date.
 - Evidence:
 - What would make us change it:
 - Approved by user:
+
+---
+
+### D-001: Recommendation on the planned position: CHANGE
+- Phase: 0
+- Decision (proposed): **CHANGE.** In plain words:
+  - **As a product that studios would adopt in place of what exists, the evidence says STOP.**
+    The brief's requirement "a real reason to try it instead of what already exists" is
+    **not met today**, and nothing found in Phase 0 shows how it will be met.
+  - **The project can honestly continue as the other things the brief asks for:** a
+    from-scratch engine you can explain, and a resume project. Neither depends on being unique.
+  - **Its one candidate for public value is the network lab** (D-002, item 1). The lab measures
+    any engine. It is a reason to use the lab, not a reason to choose this engine.
+
+  What changes if you accept:
+  1. Drop every claim of being first or unique on determinism, rollback, snapshots, replay,
+     Unity bindings or co-op focus. Each exists today.
+  2. Replace the position "co-op physics that is proven to behave under bad networks" with:
+     **"A from-scratch co-op physics engine built in the open, and a public lab that measures
+     how any engine, this one included, behaves for carrying, ropes and ragdolls under stated
+     network conditions."**
+  3. Run the tests that could end the "tool for developers" claim first, not last: the kill
+     tests on other engines right after Phase 2, and a first small lab on an outside engine
+     before this engine can run it (BRIEF_CHANGES.md BC-32, BC-33).
+  4. Post the five questions at the end of this file and record the answers before Phase 1 is
+     approved (BC-34).
+  5. Keep README.md saying "learning and research engine" until a comparison is won or
+     developers' answers show demand.
+- Options considered:
+  - **GO** as written. Rejected. BRIEF section 4 asks Phase 0 to say plainly if someone already
+    offers the position. Photon Quantum sells synced co-op physics with ragdolls to Unity
+    developers. Unity's own ECS stack has stateless, deterministic physics with predicted
+    networking. Box3D covers the engine features and has Unity bindings. unified-box3d names
+    co-op rollback as its purpose.
+  - **STOP.** The right answer if adoption by studios were the only goal. Not recommended as the
+    whole answer because two of the brief's goals, a from-scratch engine you can explain and a
+    resume project, are untouched by the evidence.
+  - **CHANGE to building the toolkit and the lab on Box3D or Rapier, with no engine of our own.**
+    The fastest way to help developers, and what the product evidence points at. It conflicts
+    with the [REQ] "from scratch". This is your decision to make, not mine. Point 3 above is the
+    middle path: the lab starts on an outside engine anyway.
+- Why:
+  - Of the 24 sourced problems, 12 belong mainly to netcode, game code or integration, 3 are
+    mixed, and 9 are engine-only. For at least 5 of those 9 an existing engine already has an
+    answer (P09 to P12 and P20; PROBLEMS.md summary, COMPARISON.md section 3).
+  - Two of the three candidate differentiators rest on things other engines already expose as
+    ordinary APIs (D-002).
+  - What I could not find is measured evidence: re-runnable numbers for several 3D engines in
+    co-op scenarios under bad networks. Three searches aimed at it found neighbors but not that
+    combination (COMPARISON.md section 5a). The gap is narrow, and it is not about the engine.
+  - The model game shipped on Unity with simple netcode (PROBLEMS.md P01). Demand for a
+    replacement physics engine in co-op games is unproven. It is not disproven either: a few
+    Unity developers say they have outgrown built-in physics (P21).
+- Evidence: `docs/research/PROBLEMS.md`, `docs/research/COMPARISON.md`, `docs/research/RESEARCH.md`
+  sections 9 and 11, and the fresh-context review summarized in `docs/phases/phase-00/NOTES.md`.
+- What would make us change it:
+  - To **STOP as a tool for others** (it could go on as a private learning project): the kill
+    tests show outside engines pass tests 2 and 3, **and** developers' answers show no wish to
+    replace or bypass built-in physics.
+  - To **the option of building on an existing engine**: you decide "from scratch" matters less
+    than helping developers soon.
+  - To **GO with a product claim**: this engine wins a pre-registered comparison in the lab, or
+    developers' answers show real demand.
+  - Recheck when the lab work starts: whether a public network lab for physics exists by then.
+- Approved by user: pending
+
+### D-002: At most three candidate differentiators, each with a test and a disproof
+- Phase: 0
+- Decision (proposed): the three candidates below, with their status after a desk check of
+  other engines' public APIs. **One stands, one is weakened, one is expected to fall.** None is
+  a claim until its test passes. Numbers marked [PROPOSED] are starting values to fix in Phase 1
+  before any test is run, so they cannot be tuned afterwards.
+
+**1. Re-runnable evidence under bad networks (the network lab). Status: stands, narrowly, and it
+is about the lab, not the engine.**
+- Claim to earn: "One command reproduces the numbers for two-player carry, rope and ragdoll at
+  stated latency, jitter and loss, for this engine and for at least one outside engine."
+- Two kinds of output, kept apart:
+  - Deterministic results, which must be identical on every run of the same command: median and
+    95th-percentile correction distance in meters, corrections per second, re-simulated tick
+    counts, snapshot size in bytes.
+  - Timings, which cannot repeat exactly: step time, save and restore time, re-simulation time
+    per frame. Reported as the median of a stated number of runs, with the machine.
+- What it can isolate. In a rollback setup with a deterministic engine, corrections come from
+  wrong input guesses, so correction size measures the lab's netcode model, not the engine; the
+  engine's numbers there are timings and snapshot size. In a host-authoritative setup,
+  correction size does depend on how the engine reacts to applied states.
+- Primary comparison, fixed in advance [PROPOSED]: host-authoritative two-player carry at 100 ms
+  latency, 20 ms jitter and 2% loss, compared on 95th-percentile correction distance; and the
+  time to re-simulate 8 ticks of the same scene.
+- Disproved if: (a) an equivalent public, re-runnable lab already exists when the lab work
+  starts (run a real search then and log the queries); or (b) on the primary comparison an
+  outside engine is equal or better within a 10% margin [PROPOSED]. In case (b) the lab is
+  still worth publishing, and the README must say that it shows no advantage for this engine.
+- Known neighbors (COMPARISON.md section 5a): Colyseus ships an interactive netcode playground
+  with latency sliders (closed source, one framework, no published measurements);
+  netcode-workbench is an open netcode debugging console with simulated latency and loss (2D,
+  dormant since 2021); Physics Arena compares engines' speed from one command. So the idea is
+  not new. The part not found is the combination: measured numbers, several 3D engines, co-op
+  scenarios.
+
+**2. An awake stack stays put when the network gives it rounded states. Status: weakened.**
+- Desk check: "set state without waking the body" is an ordinary call in Rapier and Jolt, and
+  Box3D can set a body's sleep state directly. So the first version of this candidate (a
+  sleeping stack is not disturbed) is no differentiator at all. What might remain is narrower.
+- Claim to earn: "A settled stack that is awake does not pop, creep or gain speed when every
+  body is repeatedly set to its own state rounded to network precision."
+- Measurable test (G14.4, redefined): stacks of 10 and 20 boxes of 0.5 m, sleeping **disabled**,
+  settled for 300 ticks at 60 Hz. Then for 600 ticks, every K ticks (K = 1 and K = 6), each
+  body's position, rotation and velocities are replaced by its own values rounded to a wire
+  precision of 1 mm, 0.001 in each quaternion component (then normalized) and 1 mm/s
+  [PROPOSED]. Pass: every body stays within 2 mm of where an uncorrected run of the same engine
+  has it (rounding alone accounts for up to 0.87 mm), the worst error in the last 100 ticks is
+  no larger than in the first 100, and no body exceeds 0.05 m/s [PROPOSED].
+- Disproved if: an outside engine passes the same procedure through its public API. On the
+  evidence so far I expect parity. The problem is documented only for 2018 PhysX
+  (PROBLEMS.md P06).
+
+**3. Multi-player carry with stated limits. Status: expected to fall as an engine feature.**
+- Desk check: force-limited motor joints exist in every engine compared, and "same result at
+  any frame rate" is a property of a fixed step in the host code, not of the solver. So as an
+  engine capability this is very likely already matched. What can remain is a packaged, tested
+  toolkit feature with documented limits, which I did not find elsewhere.
+- Claim to earn (as a toolkit feature): "1 to 4 players can carry, pull against each other and
+  throw one object, with these measured limits."
+- Measurable test (G13.1 to G13.3) [numbers PROPOSED]: the same per-tick inputs give the same
+  state hash at 30, 60, 144 and irregular host frame rates; the measured grab force never
+  exceeds the configured maximum by more than 1%; after all grab targets stop moving, the
+  object's kinetic energy falls below 1% of its peak within 120 ticks and stays there for 600
+  ticks, with grabbers cooperating and opposing; a held 0.5 m box pressed into a wall at
+  maximum grab force overlaps it by at most 5 mm, measured by the independent checker.
+- Disproved if: the same scenario built from an outside engine's standard joints and a fixed
+  step passes the same checks. Then it is a sample, and the README must not present it as a
+  reason to choose this engine. Evidence that the problem is real: three forum threads and one
+  game's patch notes (PROBLEMS.md P02, P03, P04, P16), most of which are netcode or game-code
+  problems.
+
+- Rejected as differentiators because they exist elsewhere: cross-platform determinism,
+  whole-state snapshots, hostile-snapshot validation, record and replay, big piles, CCD, debug
+  drawing, "written in Rust" (COMPARISON.md section 3). They stay as requirements. One more row
+  in that table was NOT FOUND elsewhere, a documented result when a capacity limit is full; it
+  is too small to be a reason to choose an engine.
+- Why these three: they are the rows where I found no existing offer, and each follows from
+  sourced problems. After the desk check that is a thin basis, and D-001 says so.
+- Evidence: COMPARISON.md section 3; PROBLEMS.md P02, P03, P04, P06, P14, P16, P17.
+- What would make us change it: the kill tests in BC-32; a proper search at the start of the lab
+  work; developers' answers that do not mention carrying or corrections at all.
+- Approved by user: pending
+
+### D-003: Machine, platforms and Unity version
+- Phase: 0
+- Decision: recorded from the answers you gave at the start of the Phase 0 session on
+  2026-12-01.
+  - Development and benchmark machine: this PC (AMD Ryzen 5 5600X, 6 cores and 12 threads; 32 GB
+    RAM; NVIDIA RTX 3070 Ti; Windows 11 Home 64-bit).
+  - Unity target: 6000.3 (6000.3.9f1 is installed; 6000.2.7f2 is also installed, not targeted).
+  - Shipped, tested binaries: Windows x64 first. Linux x64 and Steam Deck stay in CI (build and
+    matching-results check) and are promoted to tested builds when you have a Linux machine or a
+    Deck. macOS is not a shipped target; its CI check stays.
+  - Unreal 5.8 is installed but untested. No work is planned around Unreal before 1.0.
+  - Phases are scoped by their gates, not by hours per week.
+- Options considered: targeting Unity 6000.2 or both versions; shipping Linux or macOS builds
+  from the start.
+- Why: your choice.
+- Evidence: detected with system queries at the start of the run; folder listing of the Unity
+  Hub editor directory.
+- What would make us change it: the Unity backend spike needing 6000.6.3f1 or newer
+  (BRIEF_CHANGES.md BC-21); getting a Linux machine.
+- Approved by user: your answers were given on 2026-12-01; this written record of them is
+  pending your confirmation.
+
+---
+
+## Questions to post to developers of co-op games
+
+Short and neutral. They do not mention this project or suggest an answer.
+
+1. Which engine and networking library does your co-op game use, and how many players are in a
+   session?
+2. What was the last physics-related problem that cost you more than a day? What was the cause
+   in the end?
+3. Which machine simulates your physics objects (host, each object's owner, every player), and
+   why did you choose that?
+4. Have you ever considered replacing or bypassing your engine's built-in physics? What made you
+   do it, or what stopped you?
+5. If a physics library claimed to work well for co-op, what would you need to see before you
+   tried it?
+
+How to read the answers: question 4 bears on D-001 (is there any wish to replace built-in
+physics). Questions 2 and 3 show whether the problems are engine problems. Question 5 tests
+candidate 1 in D-002.
diff --git a/docs/STATUS.md b/docs/STATUS.md
index 37ab0f4..577588c 100644
--- a/docs/STATUS.md
+++ b/docs/STATUS.md
@@ -1,7 +1,27 @@
 # Status
 
 - Current phase: 0
-- Next run type: docs
+- Last run: Phase 0 docs run 01, finished 2026-12-01 (interrupted once by a PC crash; no files
+  were damaged)
+- Next run type: fix run for Phase 0 if your review asks for one; otherwise Phase 1 docs run
+  after you approve Phase 0
 - Approved phases: none
-- Waiting on: the user to finish setup and paste Prompt 0
+- Waiting on: you.
+  1. Make the Phase 0 report with your outside copy of the gate and have it reviewed.
+  2. Decide D-001 in `docs/DECISIONS.md`. Recommendation: CHANGE. As a product the evidence says
+     stop; continue only as a learning and resume engine plus a public network lab.
+  3. Decide D-002 (three candidate differentiators: one stands narrowly, one is weakened, one is
+     expected to fall) and confirm D-003.
+  4. Decide the proposals in `docs/research/BRIEF_CHANGES.md`. BC-01 to BC-04 fix things that
+     are wrong in the brief today. BC-32 to BC-34 change the roadmap: test other engines first,
+     build a first lab early, and get developers' answers before Phase 1 is approved.
+  5. Post the five developer questions in `docs/DECISIONS.md` and bring back the answers.
 - Open BLOCKED items: none
+- Before Phase 2: install Rust on this PC (`rustc` and `cargo` were not found on 2026-12-01).
+- Before the Phase 5 Unity backend spike: install Unity 6000.6.3f1 or newer next to 6000.3
+  (BRIEF_CHANGES.md BC-21).
+- Proposed change to a locked config file: extend the math bans in `tools/gate/core-clippy.toml`
+  (21 missing `f32` methods, their `f64` forms, and `min`, `max`, `clamp`, `mul_add`). Details in
+  `docs/phases/phase-00/NOTES.md`.
+- New file outside the listed layout: `docs/research/check_formulas.py` (formula checks; keep,
+  move or delete as you prefer).
diff --git a/docs/research/BRIEF_CHANGES.md b/docs/research/BRIEF_CHANGES.md
new file mode 100644
index 0000000..5207540
--- /dev/null
+++ b/docs/research/BRIEF_CHANGES.md
@@ -0,0 +1,248 @@
+# Proposed changes to BRIEF.md and ROADMAP.md
+
+Phase 0, 2026-12-01. Both files are locked. Nothing here has been applied. Each item says what is
+wrong or missing, the evidence, and the exact change I propose. You decide.
+
+Evidence files: `PROBLEMS.md`, `COMPARISON.md`, `RESEARCH.md` in this folder. "R" plus a number
+means a section of RESEARCH.md.
+
+Priority: **A** = wrong or contradictory today; **B** = untestable as written or missing
+something the research shows is needed; **C** = wording.
+
+## 1. Formulas in BRIEF section 9, rederived
+
+I rederived each one by hand. R17 has the numeric output and says which checks are independent
+(they integrate the motion) and which only evaluate the formula. A fresh-context reviewer
+rederived them separately and found no error.
+
+| Formula in the brief | Result | Note |
+|---|---|---|
+| Free fall, semi-implicit Euler: `y_N = y0 + v0 N h - g h^2 N (N+1) / 2` | Correct | See BC-05 for two wording fixes |
+| Gap to the exact answer `g h t / 2`, about 8.2 cm at 60 Hz after 1 s | Correct: 0.08175 m with g = 9.81 | The gap holds for any `v0`, not only `v0 = 0` |
+| Sliding sphere ends at `v = 5 v0 / 7` at `t = 2 v0 / (7 mu g)` | Correct | Extra oracles: distance `12 v0^2 / (49 mu g)`; 2/7 of the energy is lost |
+| Rolling down an incline `a = 5 g sin(theta) / 7`, valid when `mu >= 2 tan(theta) / 7` | Correct | The `mu` is static friction. BC-06 |
+| Box stays when `tan(theta) < static mu`; sliding `a = g (sin(theta) - mu_k cos(theta))` | Correct for a block that cannot tip | A tall box tips first. BC-07 |
+| Rebound height `e^2` times drop height | Correct in continuous time | In discrete time the error depends on step and height. BC-08 |
+| Equal spheres, `e = 1`, exchange velocities | Correct | General formula in BC-09 |
+| Coulomb cone `|jt| <= mu jn` | Correct | Per-axis clamping allows up to 1.414 times too much friction force |
+| 48 bytes x 20,000 = 960,000 bytes (PREWORK) | Correct | 0.96 MB decimal, 0.916 MiB binary |
+
+No formula in section 9 is wrong. Five are incomplete as test definitions.
+
+## 2. Things that are wrong or contradictory today (priority A)
+
+### BC-01. Section 4: the community Unity backend is no longer "only a stub"
+- Evidence: its README on 2026-12-01 describes version 0.3.0 running bodies, joints,
+  articulations and queries on PhysX 5.6.1, on Unity 6000.6.3f1 or newer (COMPARISON.md 4).
+- Change: replace "a community project's PhysX backend is only a stub" with "a community project
+  runs PhysX 5 as a backend on Unity 6000.6.3f1 or newer, with listed gaps". Keep the selection
+  bug note and add: "staff say it is fixed in 6000.6.3f1 and 6000.7 betas; a fix for 6000.3 was
+  still pending on 2026-09-17".
+
+### BC-02. Section 8 against section 5.4: the performance target rules out rollback
+- The brief's target is 1,000 awake bodies within 8 ms per tick. Rollback re-plays several ticks
+  inside one frame. At 8 ms per tick, even 5 ticks back cost 48 ms; a frame is 16.7 ms (R11).
+- Change: keep the 8 ms target for host-authoritative scenes and add a second, separate target
+  for rollback, for example: "[PROPOSED] a two-player carry scene with 200 awake bodies steps in
+  0.5 ms or less, so that 10 re-played ticks fit in 5.5 ms plus save and restore". Also state in
+  section 5.4 that rollback is for small active scenes.
+- Where those numbers come from: 0.5 ms follows from wanting 10 ticks back inside about a third
+  of a frame. "200 awake bodies" is my guess at one busy co-op room; it has no source. It works
+  out to 2.5 µs per body, three times stricter than the main target's 8 µs per body. Phase 1
+  should replace both with numbers taken from the phase 8 prototypes.
+
+### BC-03. Section 4: the list of what already exists is missing six things
+- Evidence in COMPARISON.md: Rapier ships C bindings with snapshots and a C# example; box3d-unity
+  is at 0.8.4 with replay and a collision debugger; three forks or ports add rollback snapshots
+  to Box3D; Photon Fusion networks Unity's own physics three ways; Quantum 3.1 added synced
+  ragdolls; Havok for Unity is being withdrawn.
+- Change: add them to section 4 and extend the closing sentence to: "Determinism, rollback,
+  replay, Unity bindings, a C ABI from Rust and validated snapshots are NOT unique."
+
+### BC-04. Section 4: the candidate position needs rewording
+- See `docs/DECISIONS.md` D-001. The proposed text replaces "co-op physics that is proven to
+  behave under bad networks" with a position built on measured, re-runnable evidence and an
+  honest comparison with other engines.
+
+## 3. Requirements that cannot be tested as written (priority B)
+
+### BC-05. Free fall
+- Change "With v0 = 0 it differs from ... by g h t / 2" to "For any v0 the simulated height is
+  lower than `y0 + v0 t - g t^2 / 2` by `g h t / 2`". Add: "The formula assumes gravity is
+  applied to velocity before the position update and that no damping is active."
+
+### BC-06. Rolling incline
+- Say "static friction `mu_s >= 2 tan(theta) / 7`". Add the slipping case as a second test: when
+  `mu < 2 tan(theta) / 7`, `a = g (sin(theta) - mu_k cos(theta))` and angular acceleration
+  `5 mu_k g cos(theta) / (2 r)`.
+
+### BC-07. Box on incline
+- Add the two no-tipping conditions (base `b` along the slope, height `c`): at rest the box does
+  not tip while `tan(theta) < b / c`; while sliding it does not tip while `mu_k < b / c`.
+  (`b / c > tan(theta)` covers both, because sliding needs `tan(theta) > mu_k`, but it is
+  stricter than necessary.) State which coefficient applies when, and the speed below which the
+  engine treats a contact as static.
+
+### BC-08. Bounce
+- "Close to" needs a number. One tick of timing error changes the impact speed by up to `g h`,
+  which is about 10% of the rebound height for a 0.5 m drop at 60 Hz and 2% for 10 m (R17).
+  Speculative contacts and any restitution speed threshold add to it.
+- Change: "Sphere, no spin. Rebound energy per unit mass (`v^2 / 2 + g y` just after the bounce)
+  equals `e^2 g H` within a tolerance derived from `g h`, the speculative margin and the
+  restitution threshold; the tolerance must shrink when `h` is halved."
+
+### BC-09. Head-on spheres
+- Generalize: for masses `m1, m2`, speeds `u1, u2` and restitution `e`,
+  `v1 = (m1 u1 + m2 u2 - m2 e (u1 - u2)) / (m1 + m2)` and
+  `v2 = (m1 u1 + m2 u2 + m1 e (u1 - u2)) / (m1 + m2)`. Test over ranges of all five.
+
+### BC-10. Intermediate axis
+- "Flips periodically" has no single period: it runs from 6.9 s to 16.4 s for one body as the
+  starting wobble shrinks from 0.1 to 0.0001 rad/s (R17).
+- Change: "For stated inertias, spin and perturbation, the sign of the middle-axis angular
+  velocity flips, and the flip period matches an independent high-accuracy integration within a
+  stated tolerance. Energy and angular momentum drift stay within stated bounds. With the
+  gyroscopic term disabled the test must fail."
+
+### BC-11. Friction isotropy
+- Add the oracle `d = v0^2 / (2 mu g)` and require directions that are not axis-aligned,
+  including 45 degrees, where per-axis clamping gives 41% too much friction force and a sliding
+  distance 29% too short.
+
+### BC-12. Frame-rate independence
+- Say what is compared: "the state hash at the same tick number". When the catch-up limit drops
+  wall-clock time, the tick sequence must be unchanged; only fewer ticks happen per second.
+
+### BC-13. Momentum
+- Say the conditions: no gravity, no static or kinematic bodies in contact, no user forces. Then
+  linear momentum is conserved to rounding. Angular momentum needs a stated bound, because the
+  gyroscopic step and overlap correction both change it slightly (R1).
+
+### BC-14. Section 1, "Objects do not clip ... in ordinary play"
+- Define "ordinary play" as: inside the documented CCD envelope and with no capacity limit
+  exceeded. Otherwise it contradicts section 9's own rule against "never clips".
+
+### BC-15. Section 1 wording that needs a measure
+- "Stable with large piles" and "no crashes": point to G9.4 and the soak test, with numbers.
+- "No unnecessary draw calls": define as "draw calls per pass equal the number of distinct mesh
+  and material groups visible".
+- "A real reason to try it": point to the differentiator tests in DECISIONS.md D-002.
+
+## 4. Things the research says are missing (priority B)
+
+### BC-16. Section 6: NaN rule
+- Rust and WebAssembly both leave NaN sign and payload unspecified (R10). Add: "A NaN in
+  simulation state is an error reported by status code. It is never hashed or snapshotted as
+  valid state."
+
+### BC-17. Section 6: two snapshot formats
+- Add: "(1) An in-process rollback snapshot, optimized for copy speed, never accepted from
+  outside. (2) A portable, versioned image for late join, replay and bug reports; the rule about
+  untrusted bytes applies to this one." Reason: R11; unified-box3d does this split. Its plain
+  memory copy saves 1,000 boxes in 58 µs, where the original Box3D's serializer takes 105 µs in
+  the same test.
+
+### BC-18. Section 6: divergence sources to add to the list
+- History-dependent containers (broad-phase tree order; Box3D issue 186), floating-point
+  denormal flags, and the Rust methods `powi`, `hypot`, `to_degrees`, `to_radians`, which the
+  standard library documents as unspecified precision (R10).
+- `min`, `max` and `clamp`: Rust documents that they may return either `+0.0` or `-0.0` when
+  both are candidates. The brief lists "signed zero" already; name these three methods, because
+  a solver calls them constantly.
+- Wording: "same engine build" should read "same engine source version and configuration, built
+  with the pinned toolchain for each platform". One binary cannot run on four platforms.
+
+### BC-19. Section 7: limits of "never abort the host editor"
+- Add the cases a catch cannot stop: a build configured to abort on panic (forbid it for the
+  library), stack overflow (bound recursion), and allocation failure (preallocate; report
+  capacity). R12.
+
+### BC-20. Section 7: ABI rules found from other Unity bindings
+- "No struct passed or returned by value in exported functions" (Burst cannot call those; R12).
+- "`u8`, not `bool`, across the boundary." "A unique symbol prefix, for platforms that link
+  statically."
+
+### BC-21. Section 7 and ROADMAP phase 5: the backend spike needs a newer Unity
+- Target Unity is 6000.3 (your answer). Unity staff said the fix that lets a third-party backend
+  be selected had landed in 6000.6.3f1 and was pending for 6000.3 (COMPARISON.md 4).
+- Change G5.3 to: "Spike on 6000.3 and, if it cannot select a backend there, on 6000.6.3f1 or
+  newer installed alongside." And add to section 7: "The package must work without the backend
+  API, through its own components. The backend is an optional extra."
+
+### BC-22. Section 5.2: contact end events
+- A long-time Unity user's complaint: built-in 3D physics does not send "exit" events when an
+  object is disabled or changes layer, which breaks scripts (post of 2025-05-05 in
+  https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988,
+  VERIFIED). Add: "An end event is sent when a contact ends for any reason, including removal,
+  disabling or a filter change."
+
+### BC-23. Section 5.4: corrections with quantized state
+- Networks send rounded numbers. Fiedler's PhysX work shows rounding alone caused pops and
+  jitter (PROBLEMS.md P06). Add to the correction requirement: "including states quantized to a
+  stated wire precision".
+
+### BC-24. Section 5.2 and G13.6: characters on moving platforms
+- G13.6 says "if specified". The evidence is real (PROBLEMS.md P19). Change to "specified", with
+  one defined update order for platforms and characters.
+
+### BC-25. Section 8.1: capacity policy
+- Proposed default for Phase 1 to confirm (R9): creation past a limit is refused with an error;
+  contacts past a limit are dropped in a fixed, documented order, the step completes, and the
+  status reports how many and the capacity needed; buffers may grow only between steps.
+
+### BC-26. ROADMAP: compare against other engines as each feature lands
+- Today `tools/comparison` first matters in phase 14. Each differentiator in D-002 is disproved
+  by an existing engine passing the same test. Change: every phase that builds a differentiator
+  feature also runs the same scenario on at least one outside engine in `tools/comparison`, and
+  reports the result even when the outside engine wins.
+
+### BC-32. ROADMAP: run the kill tests on other engines before writing this engine
+- The disproof tests for differentiators 2 and 3 (D-002) need only **other** engines. They can
+  run before any engine code exists here. Desk evidence already suggests both will be disproved
+  (COMPARISON.md section 3).
+- Change: add to Phase 2 (or as a short phase between 2 and 3): "[G2.7] In `tools/comparison`,
+  run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt.
+  Record pass or fail with numbers in DECISIONS.md. A pass by an outside engine removes that
+  differentiator." This costs days, and it can save building toward a claim that is already
+  false.
+
+### BC-33. ROADMAP: bring a first network lab forward
+- The lab is the one differentiator that survives the desk check, and it is engine-agnostic.
+  Today it arrives in phase 14 of 18.
+- Change: after BC-32, build a minimal lab (one carry scenario, fixed latency and loss, host
+  authority only) on an outside engine. This engine joins the lab when it can run the scenario.
+  Then the project has a public, useful result early, whatever happens to the engine.
+
+### BC-34. ROADMAP: developer answers before Phase 1 is approved
+- D-001 asks for the five questions to be posted before Phase 1 approval. That is a new gate
+  item. Change: add "[G1.9] The answers to the five developer questions, or the fact that nobody
+  answered, are recorded in DECISIONS.md and D-001 is re-confirmed."
+
+## 5. Smaller items (priority C)
+
+- **BC-27.** Section 5.6.4 says not to assume 2D solver results transfer to 3D. The author of
+  that source says solver algorithms do not differ substantially between 2D and 3D (R6). Keep
+  the caution; add his statement so Phase 8 does not re-argue it.
+- **BC-28.** Section 7 says Unreal is "normally in centimeters". The Epic page I opened confirms
+  left-handed and Z up but does not state the unit. Mark as to be verified before Unreal work.
+- **BC-29.** Section 2: add that four of the six OGC authors list only the University of Utah,
+  since the video title credits NVIDIA alone.
+- **BC-30.** Features with no problem ID and no [REQ] behind them (section 3 says to ask):
+  rolling and spinning resistance (5.2), "broadcast radius" (5.3), deformable denting (5.3,
+  after 1.0). Keep, cut, or tie each to a requirement.
+- **BC-31.** Section 7 cites a test with rustc 1.97.0 and section 14 lists pinned stable Rust as
+  a tool. Rust is not installed on this PC today. Phase 2 needs it.
+
+## 6. Contradictions found, in one list
+1. Performance target against rollback support (BC-02).
+2. "Do not clip in ordinary play" against "never claim penetration-free" (BC-14).
+3. "Everything in the snapshot" against the cost of rollback: the more state, the slower the
+   copy; other engines are moving to less state (R6, R11). Resolved by BC-17.
+4. "Easy Unity package" against "runs under Unity's own Rigidbody components": the second is an
+   unstable C++ protocol (BC-21).
+5. "A real reason to try it instead of what already exists" against "from scratch": what already
+   exists is now strong (COMPARISON.md). This one is not a wording fix. See D-001.
+
+## 7. What I did not find wrong
+Sections 6 (fixed timestep, determinism warnings), 8.1 (simulation and drawing are separate), 10
+(anti-faking rules) and 11 (dependencies) held up against every source I opened.
diff --git a/docs/research/COMPARISON.md b/docs/research/COMPARISON.md
new file mode 100644
index 0000000..d0e1014
--- /dev/null
+++ b/docs/research/COMPARISON.md
@@ -0,0 +1,298 @@
+# Comparison: planned features against what exists
+
+Phase 0, 2026-12-01. Every source was opened in this run unless a line says otherwise.
+**VERIFIED** = I read it on the linked page today. **INFERENCE** = my conclusion.
+**UNVERIFIED** = not opened or not confirmed. **NOT FOUND** = searched, found nothing; that does
+not prove absence. Star counts and dates come from the GitHub API on 2026-12-01. Nothing here was
+benchmarked by me; every speed number is the vendor's or author's own.
+
+## 1. The short version
+
+1. **Nothing engine-side in BRIEF section 4 is unique.** Cross-platform determinism, state save
+   and restore, continuous collision, record and replay, Unity bindings, a C ABI from Rust,
+   validation of untrusted snapshots and "physics for co-op rollback" each exist somewhere today.
+2. **The field moved fast in the last six months.** Box3D was announced on 2026-06-30. By
+   2026-12-01 it has Unity bindings at version 0.8.4, an Asset Store package, and at least three
+   forks or ports that add rollback snapshots.
+3. **What I did not find:** a public, re-runnable lab that reports measured numbers for how
+   different 3D physics engines behave for carry, rope and ragdoll under stated latency, jitter
+   and packet loss. NOT FOUND after three searches aimed at it (search log in PROBLEMS.md).
+   **Close neighbors do exist** (section 5a): an interactive netcode playground with latency
+   sliders, an older open netcode workbench with a 2D physics engine, and a cross-engine speed
+   benchmark. The gap is the combination, not the idea.
+4. **The Unity backend API is real but not ready on the user's Unity version** (section 4).
+
+## 2. Engines and packages
+
+| Name | License | Language | Maturity (VERIFIED) | Unity | Unreal |
+|---|---|---|---|---|---|
+| Rapier | Apache-2.0 | Rust | v0.36.1 (2026-10-04); since 2020; 6.2k stars | C bindings with a C# example; no package found | Same C bindings; no plugin found |
+| Box3D | MIT | C17 | v0.1.0 (2026-06-30); author calls it "alpha software"; 6.8k stars | box3d-unity, Anvil (Asset Store) | Author's own game uses it inside Unreal; no public plugin found |
+| box3d-unity | MIT | C# over Box3D | 0.8.4 (2026-11-21); "Status: early"; 285 stars | Yes, this is the package | No |
+| unified-box3d | MIT | Odin port of Box3D | Created 2026-11-11; 0 stars; AI-written port, by its own disclosure | No (C API, Godot host) | No |
+| Jolt | MIT | C++ | v5.7.0 (2026-11-14); used by Horizon Forbidden West and Death Stranding 2 | Community bindings, "work-in-progress", last push 2025-09 | Community plugins (UnrealJolt, 179 stars) |
+| PhysX | BSD-3-Clause | C++ | SDK 5.9.1 tag (2026-10-27) | Built into Unity as an older version (4.1 per a third party) | Not Unreal 5's default |
+| Unity Physics (DOTS) | Unity package terms (UNVERIFIED) | C# | Manual version 1.3 opened; built-in package from 6000.5 with a new direct solver (Unity staff) | Yes, for ECS projects only; predicted networking through Netcode for Entities | No |
+| Havok for Unity | Commercial | C++ | Dropped from Unity plans from 6.3 on (Unity pricing page) | Ending | n/a |
+| Chaos | Unreal EULA (UNVERIFIED) | C++ | Unreal's default; network resimulation "still experimental" | No | Built in |
+| Photon Quantum | Commercial, free to develop, priced by concurrent users | C# | 3.1 stable (2026-11-26) | Yes, Unity only | No |
+| Avian | MIT or Apache-2.0 | Rust | v0.8.0 (2026-10-20); 3.3k stars | No (Bevy only) | No |
+| Bepu v2 | Apache-2.0 | C# (.NET 8) | Active (push 2026-10); 3.0k stars | Not usable today (INFERENCE: needs a newer .NET runtime than Unity ships) | No |
+
+Sources: https://github.com/dimforge/rapier · https://github.com/erincatto/box3d ·
+https://box2d.org/posts/2026/06/announcing-box3d/ · https://github.com/Suvitruf/box3d-unity ·
+https://github.com/FylmTM/unified-box3d · https://github.com/jrouwe/JoltPhysics ·
+https://github.com/seep/JoltPhysicsUnity · https://github.com/Yadhu-S/UnrealJolt ·
+https://github.com/NVIDIA-Omniverse/PhysX · https://github.com/avianphysics/avian ·
+https://github.com/bepu/bepuphysics2 · https://unity.com/products/pricing-updates ·
+https://blog.photonengine.com/quantum-3-1-stable-release/
+
+### Notes per engine
+
+**Rapier** (the closest match by language). VERIFIED:
+- Locally deterministic by default; cross-platform with the `enhanced-determinism` feature, which
+  cannot be combined with 8-wide SIMD. https://rapier.rs/docs/user_guides/rust/determinism/
+- Since 0.35 that feature works with multithreading and gives the same bits for any thread count.
+  The changelog says cross-platform determinism now rests on a shared scalar math core plus
+  `libm`. https://github.com/dimforge/rapier/blob/master/CHANGELOG.md
+- The whole simulation state can be serialized and restored.
+  https://rapier.rs/docs/user_guides/rust/serialization/
+- CCD exists and is off by default. https://rapier.rs/docs/user_guides/rust/rigid_bodies/
+- C bindings ship in the repository, with an ABI check function, snapshot documentation and a C#
+  interop example. https://github.com/dimforge/rapier/blob/master/bindings/c/README.md
+- So "a Rust physics engine with determinism, snapshots and a C ABI" already exists.
+
+**Box3D** (the strongest new entrant). VERIFIED from the README and announcement:
+- Features listed: soft-step solver, continuous collision "for fast translations and rotations",
+  island sleep, joints, character mover, "Optimized for large piles of bodies", "Cross platform
+  determinism", "Recording and replay".
+- Written by Erin Catto as part of his day job; used by s&box and others.
+- No public snapshot API yet. The author says the internal snapshot embeds all collision meshes
+  and that the goal is small snapshots. https://github.com/erincatto/box3d/issues/134
+- An open request: time of impact varies with broad-phase tree order when the same world is
+  built in a different order. The reporter says run-to-run determinism is fine, and the author
+  calls it "a feature request", needed for snapshots that leave the broad-phase out.
+  https://github.com/erincatto/box3d/issues/186
+
+**box3d-unity**. VERIFIED from its README and forum thread:
+- All nine Box3D joints, ropes in the editor, character mover, debug drawing, a collision
+  debugger, and determinism record and replay "For lockstep/rollback netcode and bug repro".
+- Its own benchmark against Unity's PhysX: 10,000 raining spheres 1.84 ms against 6.70 ms.
+  The author's numbers, not mine.
+- Its author looked at Unity's backend API in August 2026 and called it "unstable, with bugs".
+  https://discussions.unity.com/t/box3d-for-unity-c-bindings-for-erin-cattos-new-3d-physics-engine/1730144
+- A Unity forum user wrote in July 2026 that there are "many Fable generated Box3D plugins for
+  unity". One anonymous remark, but it matches what I found.
+
+**Rollback snapshots on Box3D** (three separate efforts). VERIFIED:
+- unified-box3d: whole-world save and restore by copying one memory arena, a portable image
+  format, a state hash, and loading that is "safe on any bytes". Its own numbers on an
+  i7-14700KF, 1,000 stacked boxes: step 240 µs, save 58 µs, restore 60 µs. It describes itself as
+  the physics of "a core for cooperative games with deterministic rollback".
+- A fork by the author of Colyseus: portable snapshots with a geometry context; 654 KB for 500
+  boxes on a grid mesh; he notes that corrupt bytes of the right length are still not safe.
+- A third fork with a Jolt-style filtered save. Both described in issue 134 above.
+
+**Jolt**. VERIFIED from Architecture.md:
+- Deterministic; cross-platform with a build option that costs about 8%, and "this feature is
+  less tested than other features".
+- Save and restore covers only what the step changes, and fails when bodies were added or removed
+  in between (PROBLEMS.md P10).
+- Removing a body does not wake neighbors; contacts past the maximum "fall through the world".
+- CCD is a linear cast and can miss fast rotation.
+- https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md
+
+**PhysX and Unity's built-in physics**. VERIFIED:
+- Unity's manual says built-in 3D physics uses PhysX.
+  https://docs.unity3d.com/6000.3/Documentation/Manual/physics-integrations.html
+- PhysX documents the limits of both CCD modes (PROBLEMS.md P22).
+- A 2018 article found Unity's PhysX not deterministic. UNVERIFIED for current versions.
+
+**Chaos**. VERIFIED:
+- Three replication modes; resimulation rewinds, corrects and re-simulates. The component
+  "needs to be implemented manually through C++".
+  https://dev.epicgames.com/documentation/en-us/unreal-engine/networked-physics-overview
+- The tutorial author, writing for Epic (INFERENCE, see PROBLEMS.md P14): it is "still
+  experimental", designed for dedicated servers with full server authority, and "we don't have a
+  client authoritative physics multiplayer solution". It is deployed in Fortnite creator islands.
+  https://forums.unrealengine.com/t/tutorial-networked-physics-pawn-tutorial/2657596
+- So the brief's line "check its current maturity" resolves to: built in, shipping in Epic's own
+  products, still called experimental, and not aimed at listen-server co-op.
+
+**Photon Quantum and Fusion** (the nearest thing to the planned position). VERIFIED:
+- Quantum: deterministic predict and rollback with its own cross-platform physics; 3.1 adds a
+  warm-started solver, ragdolls "fully in sync across all clients" and better stacking.
+- Fusion 2.1: three ways to network Unity's physics, including full prediction and
+  re-simulation. Its docs point users who need more to Quantum.
+  https://doc.photonengine.com/fusion/v2/manual/physics
+- These are commercial networking products with a cloud. In effect they already sell co-op
+  physics that stays in sync (my summary, not their wording). They do not publish correction
+  measurements that others can re-run (NOT FOUND).
+
+**Unity Physics and Netcode for Entities** (Unity's own answer for ECS projects). VERIFIED:
+- The Unity Physics manual calls it "a completely deterministic rigid body dynamics and spatial
+  query system". It keeps no cached state between steps, and gives networking, where "you may
+  want to roll back and forward physics state", as a reason.
+  https://docs.unity3d.com/Packages/com.unity.physics@1.3/manual/design.html
+- Netcode for Entities supports predicted physics: the client re-runs the physics step for each
+  predicted tick and the server corrects it. The same page warns that this is CPU intensive and
+  can spiral, and that the default quantization causes visible corrections or jitter.
+  https://docs.unity3d.com/Packages/com.unity.netcode@1.5/manual/physics.html
+- Limits for this comparison: it serves ECS projects, not GameObject projects. Whether
+  "completely deterministic" means across platforms: UNVERIFIED. License: UNVERIFIED.
+- Forum posters expect GameObjects and ECS to be unified in Unity 7 (speculation by users in
+  the thread cited in section 4). If that happens during this project's 18 remaining phases,
+  Unity's built-in answer reaches the developers this engine is aimed at.
+
+**Physics Arena** (a public cross-engine benchmark tool). VERIFIED from its README: it runs
+Box3D, Jolt and Bepu on shared scenarios, including a 10,000-box pile and a ragdoll tumble, with
+timing charts and saved replays, from one command. 12 stars, no license file, last push
+2026-10. It measures speed, not behavior under network conditions.
+https://github.com/abyssmadeuspart/Physics-Arena
+
+**Avian**: Bevy-only, uses the Parry library for collision, XPBD for joints. Not a competitor for
+Unity users. Relevant as a second Rust example.
+
+## 3. Planned features: who already has each one
+
+| Planned feature (BRIEF) | Already offered by (VERIFIED) | Unique? |
+|---|---|---|
+| Cross-platform determinism | Rapier, Jolt, Box3D, Quantum. Unity Physics says "completely deterministic" (cross-platform UNVERIFIED) | No |
+| Same result for any thread count | Rapier, Box3D ports (unified states it is tested) | No |
+| Whole-state save and restore | Rapier; unified-box3d; Jolt with limits; Unity Physics avoids the need by keeping no cached state | No |
+| Predicted physics with re-simulation in a shipping product | Netcode for Entities with Unity Physics; Photon Quantum; Photon Fusion's addon; Chaos (experimental) | No |
+| Cross-engine comparison that anyone can re-run | Physics Arena, for speed | No, for speed |
+| Static geometry left out of snapshots | Box3D forks; Jolt's save filter | No |
+| Safe loading of untrusted snapshot bytes | unified-box3d claims it | No |
+| Record and replay | Box3D, box3d-unity | No |
+| CCD including rotation | Box3D claims rotations; Bepu lists angular CCD | No |
+| Big piles | Box3D ("Optimized for large piles of bodies") | No |
+| Documented result when a limit is full | NOT FOUND in the same form. Jolt documents silent loss | Maybe, but small |
+| Waking bodies when a support is removed | Box2D docs: bodies wake when a contact is destroyed | No |
+| Unity package with samples | box3d-unity, Anvil | No |
+| Works under Unity's Rigidbody components | One community PhysX 5 backend (section 4) | No, and hard |
+| Grab with a force limit | Any engine with motor joints. Box2D's docs describe it; Box3D's header has motor joints with maximum force settings | No |
+| 1 to 4 grabbers with stated limits and tests | The capability follows from the row above plus a fixed step. A packaged, tested feature: NOT FOUND | No as a capability. Possibly as a tested package |
+| Set a body's state without waking it | Rapier (wake flag on every setter), Jolt (activation mode on `SetPositionAndRotation`), Box3D (`b3Body_SetAwake`; its transform setter has no flag) | No |
+| An awake stack stays put when given rounded network states | Not documented or tested by anyone found; not tested by me | Unknown |
+| Public network lab with re-runnable numbers | Neighbors exist (section 5a): a closed-source netcode playground, an old 2D netcode workbench, a speed benchmark. Measured co-op scenarios across 3D engines: NOT FOUND | Possibly, narrowly |
+| Debug drawing | Every engine listed | No |
+| Rust with `forbid(unsafe_code)` in the core | Not checked for Rapier. UNVERIFIED | Unknown, and users may not care |
+
+"Possibly" and "Unknown" mean only that I did not find it. Each such row is a hypothesis with a
+disproving test in `docs/DECISIONS.md`. Sources for the API rows:
+https://rapier.rs/docs/user_guides/rust/rigid_bodies/ ·
+https://jrouwe.github.io/JoltPhysics/class_body_interface.html ·
+https://github.com/erincatto/box3d/blob/main/include/box3d/box3d.h (all VERIFIED).
+
+## 4. Unity physics backend API: current state
+
+This matters because it decides whether a Unity developer could keep `Rigidbody` and `Collider`
+components. VERIFIED unless marked.
+
+- **It exists in the user's install.** `IUnityPhysicsBackendSystem.h` and a `PhysicsBackend`
+  folder of command headers are present in Unity 6000.3.9f1 on this PC
+  (`Editor/Data/PluginAPI/`). The interface has a single `Register` function that takes one entry
+  point; Unity then sends numbered commands to it.
+- **Unity staff (alexrvn, forum title "Staff") describe it** as available in 6.3 and later, as
+  the internal protocol of the physics module with "no api guarantee", C++ only, and an "expert"
+  feature. A backend must implement the commands behind every supported component.
+  https://discussions.unity.com/t/unity-needs-box3d/1730404
+- **Selection bug.** A registered backend could not be selected because the editor chose the
+  backend before loading native plugins (reported on 6000.3.25f1 and 6000.6.0f1, 2026-10).
+  https://discussions.unity.com/t/iunityphysicsbackendsystem-a-registered-backend-can-never-be-selected-because-native-plugins-load-after-backendsystem-select-6000-3-and-6000-6/1738344
+- **Fix status, from staff on 2026-09-17:** fixed in 7000.0a1, 6000.7.b2 and 6000.6.3f1;
+  "6000.3 is in the works". A user reports it still fails in 6000.7b2 when the backend comes from
+  a package manifest. That staff post is the last one; users' later questions, the latest on
+  2026-11-24, have no reply.
+  https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988
+- **The brief is out of date about the community project.** `lge-ros2/unity-physics-backends` is
+  no longer a stub. Its README (pushed 2026-12-01) says version 0.3.0 runs rigid bodies,
+  colliders, joints, articulations, queries and events on PhysX 5.6.1, needs Unity 6000.6.3f1 or
+  newer, and copies its library into `Assets/Plugins` because a backend inside a package "is not
+  selectable by Unity (known issue)". It lists gaps: `Physics.IgnoreCollision` pairs are not
+  forwarded to custom backends. Its Windows build "has not been run in a Windows editor yet".
+  https://github.com/lge-ros2/unity-physics-backends
+- **Havok for GameObjects**, once the first planned extra backend, is off the roadmap (staff,
+  2026-07-09, same thread).
+
+What this means for the roadmap (INFERENCE):
+1. The phase 5 spike (G5.3) on the user's 6000.3.9f1 will most likely end in "registers but
+   cannot be selected". A fair spike needs 6000.6.3f1 or newer installed next to it.
+2. A backend is a C++ plugin that answers Unity's whole component protocol: bodies, shapes,
+   joints, queries, events, materials, articulations. For this engine that is a large adapter over
+   the C ABI and it breaks whenever Unity changes the protocol. It is not an "easy Unity package".
+3. Without it, a developer who adopts this engine gives up Unity's physics components and every
+   asset that expects them (PROBLEMS.md P24). box3d-unity answers this with its own component
+   layer; this project would need one too.
+
+## 5. Evidence for and against the planned position
+
+Position under test (BRIEF section 4): co-op physics proven to behave under bad networks.
+
+For:
+- Vendors say plainly that Unity's built-in physics is expensive to re-simulate and that quality
+  falls with ping (PROBLEMS.md P14, P17).
+- Epic says its resimulation is not aimed at co-op, and offers no client-authority option.
+- Some Unity developers say they have outgrown built-in physics (P21).
+- Nobody found publishes re-runnable network measurements.
+
+Against:
+- Photon already sells this outcome, with a deterministic physics engine, ragdolls, a cloud and
+  support, to the same Unity developers. Developers of the reference game used Photon and were
+  happy (P01).
+- Box3D covers the engine-side list, comes from the author of Box2D, and has momentum.
+- Unity's own stack offers stateless, deterministic physics with predicted networking, for ECS
+  projects today.
+- One project already names co-op rollback as its purpose (unified-box3d). Another builds a
+  multiplayer framework with rollback and late join on Box3D (the Colyseus author).
+- Half of the sourced problems (12 of 24) belong mainly to netcode, game code or integration,
+  where this engine by design does nothing.
+- "Set state without waking" and force-limited joints, the primitives behind two of the planned
+  differentiators, are ordinary APIs in the engines compared (section 3).
+- A new engine by an unknown author is the hardest thing to get a studio to depend on
+  (INFERENCE). One forum poster argues that even Box3D needs "at least five, more likely ten
+  years" before Unity should replace its built-in engine with it; the same poster notes that
+  anyone can plug Box3D into a project today (P21).
+
+The recommendation that follows from this is in `docs/DECISIONS.md` (D-001).
+
+## 5a. Neighbors of the planned network lab
+
+Found by searches run after the fresh-context review. VERIFIED from each project's own page.
+- **Colyseus 0.18 "Prediction Playground"**: twelve small browser labs, each with a latency
+  slider and views of the framework's internals, plus six playable prototypes, among them 3D
+  air hockey where "everything is predicted" and a platformer with rideable moving platforms.
+  Physics through Rapier. The source is in a private repository for sponsors. It teaches one
+  framework's netcode; it does not publish measurements or compare engines.
+  https://docs.colyseus.io/netcode
+- **netcode-workbench** (MIT, 3 stars, last push 2021): a graphical console for debugging
+  netcode algorithms, with simulated latency and packet loss, rollback and lockstep variants,
+  downloadable logs, and a small 2D physics simulation. Open and re-runnable, dormant, 2D, no
+  engine comparison. https://github.com/supertorpe/netcode-workbench
+- **Physics Arena** (section 2): cross-engine, one command, speed only.
+- Smaller: a rigid-body prediction and reconciliation sample for Unity's Netcode for
+  GameObjects with videos at 200 ms delay
+  (https://github.com/Apollo99-Games/Rigidbody-Network-Prediction-and-Reconciliation-for-Unity-NGO),
+  and bevy_gaff, an unfinished rollback physics demo for Bevy
+  (https://github.com/johanhelsing/bevy_gaff).
+- A packaged, tested multi-player carry system for Unity: NOT FOUND in one search. A search
+  result (not opened, UNVERIFIED) says LEGO Voyagers, a two-player co-op physics game, shipped
+  on Unity's Netcode for GameObjects. If true it is one more game that did not need a new
+  physics engine.
+
+What this does to the planned lab: the idea of a latency-slider lab is not new. What would be
+new is narrow: measured, repeatable numbers, several 3D engines side by side, and co-op
+scenarios (carry, rope, ragdoll).
+
+## 6. Not checked in this run
+- Unity Physics (DOTS): whether its determinism holds across platforms; its license; its limits
+  with joints and stacks. Havok's current features.
+- The PhysX documentation cited is for SDK 5.4.1. Unity's built-in physics is an older PhysX
+  and the current SDK is 5.9.1, so details may differ in both directions.
+- Six links now redirect to new addresses (two Photon docs pages, three Unity manual pages and
+  the Rigid IPC page). They still open.
+- PhysX's own determinism options in 5.x.
+- Photon Quantum's exact prices (the page did not load as text) and its physics limits.
+- Godot's physics and its Jolt integration; Bullet; MuJoCo. Not relevant to Unity users.
+- Whether any closed, paid Unity asset offers a tested multi-grabber carry system.
diff --git a/docs/research/PROBLEMS.md b/docs/research/PROBLEMS.md
index b0f5b4f..dd59dbc 100644
--- a/docs/research/PROBLEMS.md
+++ b/docs/research/PROBLEMS.md
@@ -1,101 +1,371 @@
-# Developer problems this engine should solve
+# Developer problems this engine could solve
 
-Starting list from research on 2026-11-30, done through web search excerpts and some fetched pages.
-**Nothing here has been reproduced.** Phase 0 re-opens every link, looks for evidence for and
-against, and may delete items.
+Rewritten in Phase 0 (2026-12-01). Every link below was opened in this run and the page text was
+read directly (raw forum posts, GitHub API, Steam news API, page text). **Nothing here has been
+reproduced in code.** One forum post shows that something happens; it does not show how often.
 
-Strength: **DEVELOPER** (maker of a shipped game) · **DOCS** (official documentation) ·
-**MAINTAINER** (library author) · **ISSUE** (project issue tracker) · **FORUM** (one user's post) ·
-**THIRD PARTY** (mod or project author) · **ARTICLE** (expert article, some of them old).
+Labels on claims: **VERIFIED** = I opened the source and read the words. **INFERENCE** = my
+conclusion. **UNVERIFIED** = I could not open or confirm it.
 
-A forum post shows that something happens. It does not show how often.
+Source strength: **DEVELOPER** (maker of a shipped game) · **DOCS** (official documentation) ·
+**STAFF** (engine or vendor employee writing publicly) · **MAINTAINER** (library author) ·
+**ISSUE** (issue tracker) · **FORUM** (one user's post) · **THIRD PARTY** (mod or project author) ·
+**ARTICLE** (expert article).
 
-## Sourced
+Who can solve it: **ENGINE** (a physics engine can fix it) · **NETCODE** (belongs to the networking
+layer) · **GAME** (belongs to game code) · mixed. An engine alone cannot fix NETCODE or GAME
+problems; at most it can make them cheaper to fix.
+
+## Summary
+
+| ID | Problem | Strength | Who can solve it |
+|---|---|---|---|
+| P01 | Smooth physics for non-host players | DEVELOPER | NETCODE; engine can lower the cost |
+| P02 | Grab behaved differently at different frame rates | DEVELOPER | GAME; an engine grab tool removes the bug class |
+| P03 | Two players carrying one object fight each other | FORUM | NETCODE (one authority), then ENGINE |
+| P04 | Only the holder sees the held object flicker | FORUM | NETCODE |
+| P05 | Replicated constraints desync | FORUM | NETCODE |
+| P06 | A body at rest on the server jitters on the client | FORUM + DOCS + ARTICLE | NETCODE; possible ENGINE part |
+| P07 | Host-authoritative physics feels laggy for clients | THIRD PARTY | NETCODE |
+| P08 | Ragdolls stretch or come apart | DOCS | ENGINE |
+| P09 | A restored world drifts if solver state is not saved | ISSUE (weak) | ENGINE |
+| P10 | Rollback must separately handle changes made outside the step | DOCS | ENGINE |
+| P11 | Restoring untrusted state bytes is unsafe in Jolt, by design | MAINTAINER | ENGINE (an API choice, not a bug) |
+| P12 | Snapshots that embed collision meshes are too large | MAINTAINER | ENGINE |
+| P13 | No single networking model fits every game | ARTICLE | NETCODE (engine must not force one) |
+| P14 | Re-simulating many ticks per frame is expensive | ARTICLE + DOCS + STAFF | ENGINE + NETCODE |
+| P15 | Networked ropes jitter | FORUM | NETCODE; small ENGINE part |
+| P16 | Held or dropped objects clip into walls or get stuck | DEVELOPER | ENGINE + GAME (cause not stated) |
+| P17 | Predicted collisions get worse as latency grows | FORUM + DOCS | NETCODE (inherent) |
+| P18 | Large mass ratios make joints and stacks jitter | DOCS | ENGINE |
+| P19 | Characters on moving platforms jitter in multiplayer | FORUM | NETCODE + GAME; small ENGINE part |
+| P20 | Hard to see why physics misbehaved or desynced | MAINTAINER + THIRD PARTY | ENGINE (tooling) |
+| P21 | Unity developers who say built-in physics is not enough | FORUM + STAFF | ENGINE + integration |
+| P22 | Fast or teleported bodies pass through level geometry | DOCS | ENGINE, inside a stated envelope |
+| P23 | A full capacity limit silently drops contacts | DOCS | ENGINE |
+| P24 | Replacing Unity's physics costs a project its components | FORUM + STAFF | Integration. A problem FOR this project |
+
+Count for the original 14: ENGINE 5 (P08 to P12), NETCODE 7 (P01, P03, P04, P05, P06, P07, P13),
+GAME 1 (P02), mixed 1 (P14). **Most of the starting list is not solvable by a physics engine
+alone.** Count for all 24: 12 mainly netcode, game code or integration (P01 to P07, P13, P15,
+P17, P19, P24); 3 mixed (P14, P16, P21); 9 engine-only (P08 to P12, P18, P20, P22, P23).
+(INFERENCE from the classification above.)
+
+## Sourced problems
 
 ### P01. Making physics smooth for the other players is hard
-- DEVELOPER: Semiwork says they struggled with this for a long time on R.E.P.O.
-  https://blog.photonengine.com/r-e-p-o-multiplayer-success-powered-by-photon/
-- Engine answer: netcode readiness (BRIEF 5.4) plus the network lab. Proof: phase 14.
+- DEVELOPER, VERIFIED. Photon's case study quotes Semiwork (R.E.P.O.) saying that making physics
+  feel smooth for clients was "something we struggled with for a long time". The post dates from
+  2025-04-15. https://blog.photonengine.com/r-e-p-o-multiplayer-success-powered-by-photon/
+- Context from the same page, VERIFIED: the game uses PUN, which "is not providing much for
+  dealing with multiplayer physics out-of-the-box"; Photon says "Next time, we would recommend
+  using Fusion"; Semiwork "was also very happy with their PUN-based implementation".
+- Evidence against an engine answer: the studio solved it with custom netcode on Unity's built-in
+  physics and shipped a hit. They did not change physics engines.
+- Who: NETCODE. Engine contribution: cheap prediction and correction (P06, P14). Proof: G14.5.
 
 ### P02. Grabbing behaved differently at different frame rates
-- DEVELOPER: a R.E.P.O. patch note fixes grab rotation strength that varied with FPS.
-  https://steamcommunity.com/app/3241660/allnews/
-- Engine answer: grab runs only on fixed ticks. Proof: same inputs, same hash at any host FPS (G13.1).
+- DEVELOPER, VERIFIED. R.E.P.O. v0.5.3 patch notes (2026-11-23): "Phys Grabber - Fixed rotation
+  strength varying depending on FPS."
+  https://store.steampowered.com/news/app/3241660/view/1849827110440975
+- Same class, VERIFIED. v0.5.2 (2026-11-18): "Enemy Rugrat - Fixed being unable to pull items away
+  from Rugrat at high FPS." https://store.steampowered.com/news/app/3241660/view/1849827110423646
+  v0.4.0 (2026-05-07): "Camera - Fixed camera smoothing being slower with higher framerate."
+  https://store.steampowered.com/news/app/3241660/view/1832065502811979
+- Who: GAME. INFERENCE: these bugs come from logic that runs per rendered frame; Unity's physics
+  step itself is fixed. An engine cannot stop a game from doing that, but a grab tool that only
+  runs on fixed ticks removes the bug class for whoever uses it. Proof: G13.1.
 
 ### P03. Two players carrying one object jitter and fight each other online
-- FORUM (Unreal): https://forums.unrealengine.com/t/carrying-a-physical-object-with-two-players-blueprint-replication-issues/2689786
-- Engine answer: all grabbers solved together in one simulation. Proof: G13.2 and G14.5.
+- FORUM (Unreal, 2026-01-05), VERIFIED. One grabber works; with two there is "Strong jitter on
+  clients", "Conflicting movement / forces".
+  https://forums.unrealengine.com/t/carrying-a-physical-object-with-two-players-blueprint-replication-issues/2689786
+- The replies converge on one design: one machine simulates the object and players send intent.
+- Who: NETCODE first (one authority). Then ENGINE: several grab constraints on one body solved in
+  one simulation. INFERENCE: any engine with force-limited joints can do the second part; Box2D's
+  docs describe a motor joint with a maximum force for exactly this
+  (https://box2d.org/documentation/md_simulation.html, VERIFIED). Proof: G13.2, G14.5.
 
 ### P04. Only the player holding an object sees it flicker
-- FORUM (Unreal 4.27): https://forums.unrealengine.com/t/replicating-a-physical-grabbing-system-and-jittery-movement-for-clients-grabbing-the-object/2725711
-- Engine answer: correction API and a documented pattern. Proof: G14.5.
+- FORUM (Unreal 4.27, 2026-06-01), VERIFIED. The poster's own diagnosis: the server simulates the
+  constraint while the client moves its target, so corrections arrive late.
+  https://forums.unrealengine.com/t/replicating-a-physical-grabbing-system-and-jittery-movement-for-clients-grabbing-the-object/2725711
+- Who: NETCODE (predict the holder's own object). Engine contribution: correction API. Proof: G14.5.
 
 ### P05. Replicated physics constraints desync
-- FORUM (Unreal): https://forums.unrealengine.com/t/physics-constraint-replication/2691659
-- Engine answer: joint state is part of snapshots and state sync. Proof: G12.4, G14.1.
+- FORUM (Unreal, 2026-01-13), VERIFIED. A reply from another user: "There is no 'good fix' for
+  physics as of now" and "Replicating physics is something even epic games struggles with". That
+  is a forum user's opinion, not Epic's.
+  https://forums.unrealengine.com/t/physics-constraint-replication/2691659
+- Who: NETCODE. Engine contribution: joint state inside snapshots and state sync. Proof: G12.4, G14.1.
 
 ### P06. An object at rest on the server jitters on the client
-- FORUM (Unity with FishNet, July 2026): https://discussions.unity.com/t/jitter-in-fishnet-predictionrigidbody/1730149
-- Engine answer: corrections keep resting bodies resting. Proof: G14.4.
+- FORUM (Unity with FishNet, 2026-07-05), VERIFIED: some objects keep jittering on the client
+  while "completely at rest on the server", at 40 ms simulated one-way latency.
+  https://discussions.unity.com/t/jitter-in-fishnet-predictionrigidbody/1730149
+- ARTICLE (Glenn Fiedler for Oculus, 2018-02-21, Unity with PhysX), VERIFIED. Applying quantized
+  network state made cubes pop out of penetration and jitter in stacks. His fixes were a 1 m/s
+  depenetration limit and replacing PhysX's rest detection with his own. He writes that, short
+  of rewriting PhysX's solver and rest calculation, "I didn't see any other option". The article
+  is 8 years old.
+  https://developers.meta.com/vr/blog/networked-physics-in-virtual-reality-networking-a-stack-of-cubes-with-unity-and-physx/
+- Evidence that this is netcode, VERIFIED. In the FishNet thread the one reply (2026-07-06) calls
+  the result adequate for multiplayer physics and suggests a sync threshold setting or a FishNet
+  bug; the poster accepts that. Photon's Forecast documentation has a troubleshooting entry for
+  the same symptom ("Forecasted object oscillates and never settles", worst when the remote is
+  at rest) and explains it as leftover correction velocity, fixed by a setting.
+  https://doc.photonengine.com/fusion/v2/manual/physics/physics-forecast
+- Evidence that engines already help, VERIFIED: Rapier's state setters take a flag for whether
+  to wake the body (https://rapier.rs/docs/user_guides/rust/rigid_bodies/), and Jolt's
+  `SetPositionAndRotation` takes an activation mode
+  (https://jrouwe.github.io/JoltPhysics/class_body_interface.html).
+- Who: NETCODE, with a possible ENGINE part. Only the 2018 PhysX article points at the engine.
+  What might remain for an engine: an awake stack that receives rounded states should not pop or
+  creep. Nobody found has tested current engines for that, and neither have I. Proof: G14.4.
 
-### P07. With one machine in charge of physics, other players feel lag and stutter
-- THIRD PARTY (mod author): https://github.com/Ian0526/NetworkingReworked
-- Engine answer: support prediction or rollback. Proof: G14.5.
+### P07. With one machine in charge of physics, other players feel lag
+- THIRD PARTY, VERIFIED. A R.E.P.O. mod gave clients predicted ownership of objects. Its README
+  now opens: "Development for this mod has discontinued, this sort of worked."
+  https://github.com/Ian0526/NetworkingReworked
+- A successor mod exists ("NetworkingRefreshed", formerly RevivalSync), so some players still
+  want this. VERIFIED that the page exists; I did not read its code.
+  https://thunderstore.io/c/repo/p/Revival/RevivalSync/
+- Who: NETCODE (choice of authority model). Proof: G14.5 shows both models; it fixes nothing by itself.
 
 ### P08. Ragdolls stretch or come apart, for example when spawned inside a wall
-- DOCS (Unity): https://docs.unity3d.com/6000.3/Documentation/Manual/RagdollStability.html
-- Engine answer: robust joint recovery. Proof: G12.3, G13.4.
+- DOCS (Unity 6.3 manual), VERIFIED: under extreme circumstances, such as spawning partly inside
+  a wall or a large push, the joint solver cannot keep a ragdoll's bodies together. "This can
+  result in stretching."
+  https://docs.unity3d.com/6000.3/Documentation/Manual/RagdollStability.html
+- Related, VERIFIED: Photon Quantum 3.1 (2026-11-26) added a new solver so that "chains of joints
+  such as ragdolls behave better". Vendors treat this as worth solving.
+  https://blog.photonengine.com/quantum-3-1-stable-release/
+- Who: ENGINE. Proof: G12.3, G13.4.
 
-### P09. A restored world drifts because part of the solver state was not saved
-- ISSUE (another engine's tracker): https://github.com/nsgo-dev/game/issues/818
-- Already addressed elsewhere: Jolt state recording; unified-box3d whole-world snapshots.
-- Proof: G3.6, G14.1.
+### P09. A restored world drifts because part of the solver state was not saved (corrected)
+- ISSUE, VERIFIED but weaker than the starter list said. It is a planning task in a Go game
+  engine's own tracker, written "from an audit of this repository", opened and closed on
+  2026-11-25. It is not a bug a developer hit. It states the mechanism: private solver state
+  ("warm-start cache, sleep timers, active contacts, previous poses") is not restored, and arm64
+  may fuse multiply-add. https://github.com/nsgo-dev/game/issues/818
+- Already addressed elsewhere: Jolt state save, Rapier snapshots, Box3D forks (see COMPARISON.md).
+- Who: ENGINE. Proof: G3.6, G14.1.
 
 ### P10. Rollback code must separately handle changes made outside the physics step
-- DOCS (Jolt): saved state covers what the step changes; property changes are the caller's job, and
-  restore has limits when bodies are added or removed.
+- DOCS (Jolt), VERIFIED: SaveState records only what the update step changes (positions,
+  velocities and so on); anything else the caller changed must be restored by the caller. If
+  bodies or constraints were added or removed in those frames, "the RestoreState function will
+  not work".
   https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md
-- Related FORUM: client rollback failing to get back in sync.
+- Related FORUM (2026-01-31), VERIFIED but inconclusive: a client rollback that never gets back in
+  sync. The maintainer could not find the cause from the description.
   https://github.com/jrouwe/JoltPhysics/discussions/1902
-- Engine answer: the snapshot covers property changes, adds and removes. Proof: G14.1.
+- Who: ENGINE (API design). Proof: G14.1.
 
-### P11. Restoring damaged or hostile state data can crash or corrupt memory
-- ISSUE (Jolt, new at the time of research, not checked by me):
+### P11. Restoring untrusted state data is unsafe in Jolt, by design (corrected twice)
+- ISSUE (Jolt, 2026-11-28), VERIFIED: a user's AI-assisted fuzzing report lists crashes and
+  out-of-bounds writes when `RestoreState` is given corrupt bytes.
   https://github.com/jrouwe/JoltPhysics/issues/2264
-- Engine answer: a validating, fuzzed loader. Proof: G14.3.
+- MAINTAINER, VERIFIED, same day: "This is intended and documented behavior". Jolt's
+  serialization is for trusted data only; for untrusted data he advises a checksum or a digital
+  signature. The reporter agreed and withdrew. https://github.com/jrouwe/JoltPhysics/discussions/2265
+- So this is a documented design choice, not a bug. It is also evidence against the need: an
+  established maintainer's answer to hostile snapshots is "verify them outside the engine".
+- Who: ENGINE (an API choice). Proof: G14.3. Not unique: unified-box3d states that loading "is
+  safe on any bytes".
 
 ### P12. Snapshots that include collision meshes are too large for rollback
-- MAINTAINER: Box3D's author said so about its internal snapshot when asked to expose it (August 2026).
-  Check the current state. https://github.com/erincatto/box3d/issues/134
-- Engine answer: static data referenced by ID and hash. Proof: G7.4, G14.2.
+- MAINTAINER (Box3D), VERIFIED. Erin Catto, 2026-08-19: "The current snapshot embeds all collision
+  meshes." He adds that some context is needed to keep the size reasonable. On
+  2026-11-22: "The goal for snapshots is to make them as small as possible." The issue is open.
+  https://github.com/erincatto/box3d/issues/134
+- Who: ENGINE. Proof: G7.4, G14.2. Being solved upstream and in forks, so not unique.
 
 ### P13. No single networking model fits every game
-- ARTICLE (Gaffer On Games, older): lockstep suits small player counts and needs determinism that
-  is hard across platforms. https://gafferongames.com/post/snapshot_interpolation
-- ARTICLE: state synchronization is approximate and has to hide divergence.
-  https://gafferongames.com/post/state_synchronization/
-- Engine answer: support both and force neither. Proof: G14.5.
+- ARTICLE (Gaffer On Games, 2014-11-30), VERIFIED: "Floating point determinism across platforms is
+  hard" and "I recommend deterministic lockstep for 2-4 players at most".
+  https://gafferongames.com/post/snapshot_interpolation/
+- ARTICLE (2015-01-05), VERIFIED: "State synchronization is an approximate and lossy
+  synchronization strategy." https://gafferongames.com/post/state_synchronization/
+- Who: NETCODE. The engine's job is to support both and force neither. Proof: G14.5.
 
 ### P14. Re-simulating many ticks every frame may be too expensive
-- ARTICLE (Meta developer blog, older, PhysX in Unity):
-  https://developers.meta.com/vr/blog/networked-physics-in-virtual-reality-networking-a-stack-of-cubes-with-unity-and-physx/
-- Engine answer: measure it honestly. Re-simulating only affected islands is an untested idea.
-  Proof: G14.6.
-
-## Not yet sourced: do not claim these until Phase 0 finds sources
-
-Seen during research, but the link was not kept:
-- U1. Networked ropes desync.
-- U2. Held objects clip into walls or jitter.
-- U3. Player collision prediction jitters more as latency grows.
-- U4. PhysX guidance advises against large mass ratios (seen quoted on an NVIDIA forum).
-
-No good source found, or only my own idea:
-- U5. Players standing on moving carts and vehicles.
-- U6. Developers cannot see why physics misbehaved (the reason for record, replay and debug drawing).
-
-## Questions Phase 0 should help answer
-1. Which of these do co-op developers rank highest?
-2. What do they use today, and what would make them switch?
-3. Which problems are physics-engine problems, and which belong to their netcode or game code? An
-   engine alone cannot fix the second kind.
+- ARTICLE (Fiedler, 2018), VERIFIED: hiding 250 ms at 90 Hz needed about 25 physics steps per
+  rendered frame, and "25X cost is simply not realistic". (250 ms x 90 Hz = 22.5.) Same link as
+  P06.
+- DOCS (Photon Fusion 2), VERIFIED: "the resimulations of the physics step are very CPU
+  expensive" and "Unity's physics engine is not optimized for resimulation".
+  https://doc.photonengine.com/fusion/v2/addons/physics/overview
+  https://doc.photonengine.com/fusion/v2/manual/physics
+- STAFF (the author of Epic's networked physics tutorial, writing as "we"; 2025-12-23), VERIFIED:
+  "Resimulation is not optimized yet and doesn't scale well". INFERENCE: the author works at Epic;
+  the forum profile does not say so. The quote is a year old; the same thread shows work
+  continuing through April 2026, so the cost may have changed.
+  https://forums.unrealengine.com/t/tutorial-networked-physics-pawn-tutorial/2657596
+- Who: ENGINE (step and snapshot cost) + NETCODE (how many ticks). Proof: G14.6.
+
+### P15. Networked ropes jitter (was U1)
+- FORUM (Unreal, 2025-07-20), VERIFIED: two players joined by a 30-bone rope; "severe jittering"
+  on the client. The one reply advises making the rope local and cosmetic.
+  https://forums.unrealengine.com/t/rope-replication-issue-using-physicsconstraintactor-in-ue5-multiplayer/2612234
+- FORUM (Roblox, 2021, another engine), VERIFIED: rope bridges "very unstable, bouncy and
+  underdamped" in multiplayer but fine solo. https://devforum.roblox.com/t/ropes-are-very-unstable-in-online-mode/1492935
+- Who: NETCODE mostly. ENGINE part: a rope made of one distance limit, not 30 bodies. Proof: G13.5.
+
+### P16. Held or dropped objects clip into walls or get stuck (was U2)
+- DEVELOPER, VERIFIED, R.E.P.O. patch notes. v0.4.0: "Inventory - Fixed items sometimes clipping
+  through floors/walls when unequipped from the hotbar." (link in P02). v0.2.0 (2025-06-26):
+  "Valuable Bottle - Colliders now less likely to get stuck in objects" (same line for three more
+  items), and a Physic Grabber change to reduce "jittery motions" at high player strength.
+  https://store.steampowered.com/news/app/3241660/view/1803527891507631
+- The notes do not say whether the cause was the physics engine or game code. Who: ENGINE (CCD,
+  force-limited grab, overlap recovery) + GAME (where things spawn). Proof: G13.3, G10.6.
+
+### P17. Predicted collisions get worse as latency grows (was U3)
+- FORUM, VERIFIED, same thread as P06: "when I increase the simulated latency even a little,
+  those issues become much more noticeable".
+- DOCS, VERIFIED. Photon: networked physics quality "will drop as a client's ping time
+  increases".
+  https://doc.photonengine.com/fusion/v2/manual/physics/physics-forecast
+  Epic: higher latency or velocity "will degrade the quality of the physics replication".
+  https://dev.epicgames.com/documentation/en-us/unreal-engine/networked-physics-overview
+- Who: NETCODE, and partly unavoidable. The engine can only measure it honestly (G14.5).
+
+### P18. Large mass ratios make joints and stacks jitter (was U4, source replaced)
+- The "NVIDIA forum" quote was not found and is dropped.
+- DOCS (Unity), VERIFIED: when one jointed mass is ten times the other, "the simulation can
+  become jittery". Same link as P08.
+- DOCS (PhysX 5.4.1 best practices), VERIFIED: for ropes or chains it suggests scaling inverse
+  mass and inertia per joint, a workaround for the same weakness.
+  https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/BestPractices.html
+- STAFF (Unity, 2025-05-07), VERIFIED: a direct solver is being built for "high mass ratios,
+  stiff joints, and long constraint chains".
+  https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988
+- Who: ENGINE. Proof: G9.2, G12.2. Honest expectation: an iterative solver will still have a limit.
+
+### P19. Characters on moving platforms jitter in multiplayer (was U5)
+- FORUM (Unreal, 2026-02-17), VERIFIED: "Moving platforms and the jitteriness they cause over
+  multiplayer is a common problem."
+  https://forums.unrealengine.com/t/recommended-fix-for-moving-platforms-in-a-multiplayer-game/2700202
+- FORUM (Unreal, 2025-12-19), VERIFIED, with a cause: each character updates its moving base in
+  its own tick, so another character's capsule can be one update behind.
+  https://forums.unrealengine.com/t/characters-jitter-when-moving-into-each-other-on-a-moving-base/2686307
+- FORUM (Unity Netcode, 2024-12-29), VERIFIED.
+  https://discussions.unity.com/t/moving-platform-client-desync/1576356
+- Who: NETCODE + GAME. ENGINE part: a character helper with one defined update order. Proof: G13.6.
+
+### P20. Hard to see why physics misbehaved or desynced (was U6)
+- MAINTAINER (Jolt, 2026-02-06), VERIFIED: his method for finding a desync is to "create huge log
+  files" of every input on both machines and compare them with a text diff. Link in P10.
+- THIRD PARTY (box3d-unity README), VERIFIED: it ships a "Collision Debugger window answering
+  'why isn't this pair colliding?'" and replay "with divergence detection". This shows the need
+  and that someone already serves it. https://github.com/Suvitruf/box3d-unity
+- Who: ENGINE (tooling). Proof: G16.2, G16.3. Not unique.
+
+### P21. Unity developers who say built-in physics is not enough (new)
+- FORUM, VERIFIED (2026-10-21): one developer expects to "do something completely custom" for
+  physics-focused games; another says "we have well and truly out grown PhysX for our project".
+  Link in P18.
+- Evidence against, VERIFIED, same forum (2026-07-08 to 2026-08-05): "Give Box3D at least five,
+  more likely ten years"; alpha software should not be adopted; and stacking counts matter less
+  than the ergonomics of callbacks, queries and collision control.
+  https://discussions.unity.com/t/unity-needs-box3d/1730404
+- Who: ENGINE + integration. Three or four posters are not a market. See question 2 below.
+
+### P22. Fast or teleported bodies pass through level geometry (new)
+- DOCS (PhysX 5.4.1; Unity's built-in physics is an older PhysX, so details may differ there),
+  VERIFIED: sweep CCD "is a best-effort conservative advancement scheme" that
+  drops leftover time. With speculative CCD, a body that the solver speeds up enough to pass
+  entirely through an object within one step can tunnel.
+  https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/AdvancedCollisionDetection.html
+- DOCS (Jolt), VERIFIED: default motion is discrete; with its linear cast a fast-rotating long
+  object can miss a collision "because it rotated through it". Link in P10.
+- DEVELOPER, VERIFIED but cause unknown: R.E.P.O. v0.3.0 (2025-10-30) fixed revived players
+  falling through the level. https://store.steampowered.com/news/app/3241660/view/1815034432870600
+- Who: ENGINE, inside a documented envelope. Proof: phase 10.
+
+### P23. A full capacity limit silently drops contacts (new)
+- DOCS (Jolt API), VERIFIED: "Maximum amount of contact constraints to process (anything else will
+  fall through the world)". https://jrouwe.github.io/JoltPhysics/class_contact_constraint_manager.html
+- Who: ENGINE. Proof: G4.5, G8.6.
+
+### P24. Replacing Unity's physics costs a project its components (new; a problem for this project)
+- FORUM, VERIFIED (2026-03-05): to use Jolt in Unity a developer would have to "reimplement all
+  the standard physics components" and change every raycast call. Link in P18.
+- STAFF (Unity), VERIFIED: the backend API that would avoid this is "the internal ... protocol",
+  with "no api guarantee". Details in COMPARISON.md.
+- Who: integration. This is the main cost a Unity developer pays to adopt any outside engine.
+
+## Removed or downgraded
+- U4's "NVIDIA forum" source: not found. Replaced by documentation in P18.
+- P09: kept, downgraded from a bug report to a planning note.
+- P11: kept, but changed from "a bug" to "a documented design choice in Jolt".
+- P06: reclassified from engine to mainly netcode after reading the replies and Photon's docs.
+- Large piles as a developer problem: no developer source found. The potato clip shows a wish, and
+  Box3D's README already says "Optimized for large piles of bodies". It stays a [REQ] of the
+  brief, not a sourced problem.
+
+## Evidence against the project as a whole
+1. The co-op hit used as the model (R.E.P.O.) shipped on Unity with a simple networking library
+   (VERIFIED, P01). Photon, the vendor, writes that the studio was happy with that setup; the
+   studio's own quote on the same page is about struggling. That it used Unity's built-in
+   physics is my INFERENCE: neither page names the physics engine.
+2. Another physics co-op game (Roadside Research, 4 players) shipped with Photon Fusion's
+   physics addon (VERIFIED). The interview records no physics-sync complaint; the one difficulty
+   it mentions is peer-to-peer connections not always working smoothly. INFERENCE: it runs on
+   Unity's built-in physics, which is what that addon networks.
+   https://blog.photonengine.com/roadside-research-photon-fusion-co-op-multiplayer/
+3. Half of the sourced problems (12 of 24) are mainly netcode, game-code or integration
+   problems; 9 are engine-only (summary).
+4. VERIFIED: Epic's tutorial author says that for a co-op or casual game "resimulation is a bit
+   overkill". Co-op games can and do use simpler models (link in P14).
+5. VERIFIED: an engine by a well-known author (Box3D) already covers the engine-side items and has
+   Unity bindings (COMPARISON.md).
+6. NOT FOUND: any statement from the PEAK, Lethal Company or Content Warning developers about
+   physics or netcode problems. Two searches found none (search log below). Absence is not
+   evidence either way.
+7. VERIFIED: Unity itself offers the rollback-style route for projects on its ECS stack: a
+   stateless physics engine its manual calls "completely deterministic", and predicted physics
+   in Netcode for Entities (COMPARISON.md).
+8. VERIFIED: setting a body's state without waking it is an ordinary API in Rapier and Jolt (P06).
+9. VERIFIED: Jolt's maintainer treats unvalidated snapshot loading as acceptable design (P11).
+
+## The starter list's three questions, after Phase 0
+1. Which of these do co-op developers rank highest? Not answerable from public sources. It is
+   what the five questions in `docs/DECISIONS.md` are for.
+2. What do they use today, and what would make them switch? The examples found use Unity with
+   Photon (PUN or Fusion). Nothing found shows a co-op studio wanting to switch physics engines.
+3. Which problems are physics-engine problems? 9 of 24, by the table above.
+
+## Search log for the NOT FOUND claims
+Web searches run on 2026-12-01 (one pass each, English, standard search):
+- "R.E.P.O. semiwork devlog physics multiplayer host client grab networking how it works"
+- "PEAK game Aggro Crab Landfall networking physics Photon developer interview rope climbing sync"
+- "Lethal Company Zeekerss Unity netcode for gameobjects physics items desync developer OR
+  "Content Warning" Landfall networking physics talk"
+- "Unreal Engine Chaos networked physics resimulation experimental beta production ready
+  Network Physics Component 5.6 5.7"
+- "Unity Netcode for GameObjects NetworkRigidbody physics limitations client prediction not
+  supported documentation"
+- "Photon Fusion 2 physics addon forecast physics client-side prediction PhysX
+  non-deterministic documentation"
+- "networked rope physics desync multiplayer Unity OR Unreal forum players tethered rope jitter"
+- "PhysX documentation "mass ratio" joints large mass ratios jitter recommended guidance"
+- "Unity multiplayer held object clips through wall pick up physics object jitter forum"
+- "multiplayer player standing on moving platform physics vehicle jitter networked Unity OR
+  Unreal character on moving ship desync"
+Three more searches were run after the fresh-context review, aimed at the two NOT FOUND claims
+that the differentiators depend on:
+- "open source networked physics benchmark simulated latency jitter packet loss correction error
+  rollback reproducible test harness physics engine" (extended search)
+- "github netcode physics test lab measure misprediction correction distance latency packet loss
+  Rapier OR Jolt OR Box3D rollback comparison"
+- "Unity asset co-op carry object together multiple players physics grab system package
+  networked "carry" two players heavy object"
+Result: neighbors of the planned lab were found and are listed in COMPARISON.md section 5a. No
+cross-engine lab with measured co-op scenarios and no packaged multi-player carry system turned
+up. One pass each is still thin; repeat before relying on it.
+
+Pages seen and set aside: a Lethal Company mod named RagdollDesyncFix (its description is about
+bodies that cannot be interacted with, a game-logic bug:
+https://thunderstore.io/c/lethal-company/p/Zaggy1024/RagdollDesyncFix/).
diff --git a/docs/research/RESEARCH.md b/docs/research/RESEARCH.md
new file mode 100644
index 0000000..de56f22
--- /dev/null
+++ b/docs/research/RESEARCH.md
@@ -0,0 +1,767 @@
+# Research for the engine
+
+Phase 0, 2026-12-01. This file explains each topic in plain language first, then the math, then
+what the sources say and what Phase 1 must decide.
+
+Labels: **VERIFIED** = I opened the source in this run and read it. **DERIVED** = I worked the
+math out here; section 17 has a numeric check for each one and says which checks are independent
+and which only evaluate the formula. **INFERENCE** = my conclusion or standard
+textbook knowledge I did not re-open. **UNVERIFIED** = not opened. **NOT FOUND** = searched, found
+nothing. Speed numbers are always the author's own, never mine.
+
+Main sources opened (cited below by short name):
+- [Catto 2015] GDC slides, numerical methods and gyroscopic torque: https://box2d.org/files/ErinCatto_NumericalMethods_GDC2015.pdf
+- [Catto 2013] GDC slides, continuous collision: https://box2d.org/files/ErinCatto_ContinuousCollision_GDC2013.pdf
+- [Catto 2010] GDC slides, GJK: https://box2d.org/files/ErinCatto_GJK_GDC2010.pdf
+- [Solver2D] https://box2d.org/posts/2024/02/solver2d/
+- [Box2D determinism] https://box2d.org/posts/2024/08/determinism/
+- [Box2D docs] https://box2d.org/documentation/md_simulation.html
+- [Box2D ghost] https://box2d.org/posts/2020/06/ghost-collisions/
+- [Gregorius 2015] GDC slides, contact creation: https://media.steampowered.com/apps/valve/2015/DirkGregorius_Contacts.pdf
+- [Eberly] Polyhedral mass properties: https://www.geometrictools.com/Documentation/PolyhedralMassProperties.pdf
+- [Small Steps] Macklin et al. 2019: https://mmacklin.com/smallsteps.pdf
+- [XPBD bodies] Müller et al. 2020: https://matthias-research.github.io/pages/publications/PBDBodies.pdf
+- [AVBD] Giles, Diaz, Yuksel 2025: https://graphics.cs.utah.edu/research/projects/avbd/Augmented_VBD-SIGGRAPH25.pdf
+- [OGC] Chen et al. 2025: https://graphics.cs.utah.edu/research/projects/ogc/Offset_Geometric_Contact-SIGGRAPH2025.pdf
+- [ABD] Lan et al. 2022: https://arxiv.org/abs/2201.10022
+- [Jolt arch] https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md
+- [PhysX CCD] https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/AdvancedCollisionDetection.html
+- [Rust f32] https://doc.rust-lang.org/std/primitive.f32.html
+- [Wasm numerics] https://webassembly.github.io/spec/core/exec/numerics.html
+
+---
+
+## 1. Integration and gyroscopic torque
+
+**Plain language.** Each tick the engine first changes every body's velocity (gravity, forces,
+contact pushes) and then moves the body using the new velocity. That order is called
+semi-implicit Euler. It is cheap and does not blow up easily. Spinning is harder: a body that is
+not a sphere "wants" to wobble, because its spin and its angular momentum point in different
+directions. That effect is the gyroscopic torque. Ignore it and a thrown hammer spins like a
+perfect wheel forever. Compute it carelessly and the spin speeds up until the simulation explodes.
+
+**Math.**
+- Linear: `v' = v + h F/m`, then `x' = x + h v'`.
+- Free fall from this rule (DERIVED): `v_k = v0 - g h k`, so
+  `y_N = y0 + h * sum(v_k, k=1..N) = y0 + v0 N h - g h^2 N (N+1) / 2`.
+  Against the exact `y0 + v0 t - g t^2 / 2` at `t = N h`, the simulated body is lower by
+  `g h t / 2`, for any `v0`. At 60 Hz after 1 s that is 0.08175 m. The error shrinks in
+  proportion to `h`: that is the convergence test.
+- Rotation (Euler's equation): `I w_dot + w x (I w) = T`. The middle term is the gyroscopic torque.
+- Orientation: with `w` in world coordinates, `q_dot = 1/2 * (0, w) * q` (the angular velocity
+  quaternion multiplies on the left). With `w` in body coordinates it multiplies on the right.
+  Phase 1 must pick one and test it with a rotation about a non-principal axis. INFERENCE.
+- World inverse inertia: `I_world^-1 = R I_body^-1 R^T`. It changes every time the body turns.
+
+**What the source says** ([Catto 2015], VERIFIED).
+- Explicit Euler is unstable. Implicit Euler is stable but damps motion. Semi-implicit Euler is
+  his recommended first choice.
+- Applying semi-implicit Euler to the gyroscopic term blows up, because that term is quadratic in
+  the angular velocity.
+- "Many physics engines simply drop the gyroscopic term." Then a capsule "spins forever".
+- Using angular momentum as the state is stable but gives the wrong angular velocity, because the
+  old inertia tensor has to be used.
+- His method: integrate ordinary torques explicitly, then solve the gyroscopic part implicitly in
+  body coordinates, where the inertia tensor is constant, with **one** Newton step:
+  residual `f = h * wb x (Ib wb)`, Jacobian `J = Ib + h (skew(wb) Ib - skew(Ib wb))`,
+  update `wb <- wb - J^-1 f`, then rotate back to world coordinates.
+- Box3D's author says Unreal's Chaos lacked gyroscopic torque until late 2024
+  (https://box2d.org/posts/2026/06/announcing-box3d/, VERIFIED). So this is a real gap in
+  shipping engines, and it is cheap to close.
+
+**Consequences for tests.** The intermediate-axis flip only appears if the gyroscopic term is
+there. The flip period is not one number: it grows as the starting wobble shrinks (section 17:
+6.9 s to 16.4 s for the same body). A test must fix the wobble and compare with an independent
+integrator. An implicit gyroscopic step loses a little energy and does not conserve angular
+momentum exactly (INFERENCE from the implicit Euler behavior shown in the slides), so drift
+bounds must be stated, not assumed zero.
+
+**Phase 1 decides:** quaternion convention; when to normalize; gyroscopic method (leading option:
+Catto's); the allowed energy and momentum drift for free rotation.
+
+## 2. Mass properties
+
+**Plain language.** Mass says how hard a body is to push. The inertia tensor says how hard it is
+to spin about each direction. A long stick is easy to spin about its length and hard to spin end
+over end, so one number is not enough. For a made-up shape (a hull, or several shapes glued
+together) the engine must find the balance point and the full tensor.
+
+**Math** (uniform density; DERIVED or standard).
+- Sphere: `I = 2/5 m r^2`.
+- Box with full sides `a, b, c`: `Ixx = m (b^2 + c^2) / 12`, and the same pattern for the others.
+- Capsule along Y, cylinder height `L`, radius `r`: cylinder mass `mc`, each hemisphere `mh`.
+  `Iyy = mc r^2 / 2 + 2 * (2/5) mh r^2`.
+  `Ixx = Izz = mc (r^2/4 + L^2/12) + 2 mh [ (83/320) r^2 + (L/2 + 3r/8)^2 ]`.
+  (A hemisphere's center of mass is `3r/8` from its flat face; `83/320 = 2/5 - (3/8)^2`.)
+- Moving an axis (parallel axis theorem): `I' = I + m (|d|^2 E - d d^T)`.
+- Compound: rotate each child tensor into the parent frame, shift it to the common center of
+  mass with the rule above, and add.
+- Convex hull or closed mesh: sum signed tetrahedra from the origin to each triangle
+  (`V = a . (b x c) / 6`), or reduce the volume integrals to surface integrals with the
+  divergence theorem. [Eberly] (VERIFIED) revisits Mirtich's 1996 method for exactly this.
+- Principal axes: the tensor is symmetric, so it can be diagonalized. A diagonal tensor is valid
+  only in that frame (BRIEF 5.6.1 is right).
+
+**Traps.** Wrong triangle winding gives negative volume. Two equal eigenvalues make the principal
+axes ambiguous; the choice must be deterministic. Very thin shapes give tiny eigenvalues and huge
+inverse inertia.
+
+**Phase 1 decides:** store the full 3x3 or a principal frame plus a rotation; the eigen solver
+and its fixed iteration count; the oracle (analytic for primitives, seeded numerical integration
+for hulls and compounds).
+
+## 3. Broad-phase
+
+**Plain language.** Testing every pair of bodies is too slow: 5,000 bodies make about 12.5
+million pairs. The broad-phase wraps each body in a box and quickly finds the boxes that overlap.
+Only those pairs get the expensive exact test.
+
+**Options.**
+| Method | Good at | Weak at |
+|---|---|---|
+| Dynamic AABB tree with enlarged ("fat") boxes | Mixed sizes, sparse worlds, queries | Tree shape depends on history; needs care for determinism |
+| Sweep and prune (sorted lists) | Mostly still scenes | Many bodies lined up on one axis; teleports |
+| Uniform grid or spatial hash | Many same-size bodies | Mixed sizes; picking the cell size |
+
+- Complexity (INFERENCE): a balanced tree answers a query in about `log N`; all three give about
+  `N log N` or `N` total in friendly scenes. If everything overlaps everything, the output itself
+  is `N^2` pairs and no method helps. BRIEF 5.6.2 is right to demand that this be said.
+- Jolt uses a four-way tree, one per layer, with lock-free updates ([Jolt arch], VERIFIED).
+- Unity Physics added incremental trees because rebuilding each frame was costly when few bodies
+  move (Unity staff post, VERIFIED:
+  https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988).
+
+**Determinism lesson from Box3D** (VERIFIED, https://github.com/erincatto/box3d/issues/186 and
+https://github.com/erincatto/box3d/issues/134). A user showed that time of impact changes with
+the order in which the tree returns candidates. The author's direction: sort pairs, and make
+queries insensitive to tree order. For this engine: pair lists and query results must be put in
+a stable order before anything depends on them, or the tree itself must be part of the snapshot
+and rebuilt identically.
+
+**Phase 1 decides:** the structure (leading option: dynamic tree); the margin; the pair sort key;
+whether the tree is saved or rebuilt on restore; what happens when the pair buffer is full.
+
+## 4. Narrow-phase: GJK, EPA, SAT, clipping, manifolds
+
+**Plain language.** For each candidate pair the engine needs to know: are they touching, how
+deep, in which direction to push, and at which points. One point is enough for a ball. A box
+resting on the floor needs several points or it wobbles.
+
+**The tools.**
+- **Support function:** "which point of this shape is farthest in direction d?" Spheres, capsules,
+  boxes and hulls each answer it cheaply. INFERENCE.
+- **GJK** finds the distance between two convex shapes using only support functions. It works on
+  the Minkowski difference and uses barycentric coordinates to find the closest point on a small
+  set of points called a simplex ([Catto 2010], VERIFIED for these concepts).
+- **EPA** continues from GJK when shapes overlap and finds the penetration depth. Jolt runs its
+  narrow-phase queries with GJK and EPA ([Jolt arch], VERIFIED).
+- **SAT** (separating axis test): two convex shapes do not touch if some axis separates them. For
+  polyhedra the candidate axes are the face normals of each and the cross products of edge pairs:
+  15 axes for two boxes (3 + 3 + 9). INFERENCE (textbook). The axis of least overlap gives the
+  contact normal.
+- **Clipping:** once the touching faces are known, cut one face's polygon against the side planes
+  of the other to get every contact point in one go ([Gregorius 2015], VERIFIED).
+- **Manifold:** the set of contact points sharing one normal. Gregorius assumes at most four
+  points, and calls a manifold stable when the center of mass projects inside it. To reduce a
+  larger set he keeps the deepest point, then the farthest from it, then the points that
+  maximize area ([Gregorius 2015], VERIFIED).
+- **One-shot or incremental:** building the manifold at once by clipping, or adding one point per
+  frame. PhysX documents that its incremental mode can reduce stacking stability ([PhysX CCD],
+  VERIFIED). Leading option here: one-shot manifolds.
+
+**Why feature IDs matter.** Warm starting reuses last tick's impulses. That only works if "this
+contact point" can be recognized next tick. An ID built from the features that made the point
+(which face, which edge) does that. INFERENCE.
+
+**Degenerate cases to specify** (INFERENCE): shapes just touching; one inside the other; parallel
+edges (cross product near zero); needle and pancake shapes; huge size ratios; positions far from
+the origin, where 32-bit floats lose precision. [Solver2D] (VERIFIED) describes that last problem
+and the fix: keep contact points in local coordinates and work with position changes.
+
+**Phase 1 decides:** which pairs use exact analytic tests, which use SAT, which use GJK and EPA;
+tolerances and iteration limits; what is returned when an algorithm does not converge; the
+reduction rule and the feature ID format.
+
+## 5. Triangle mesh internal edges ("ghost collisions")
+
+**Plain language.** A floor made of many triangles is flat, but the engine sees each triangle
+separately. A box sliding across can catch on the shared edge between two triangles as if it were
+a step, and stop or hop. Nothing is really there: hence "ghost".
+
+**What exists** (VERIFIED).
+- Jolt marks each mesh edge as active or inactive when the mesh is built (default threshold 5
+  degrees). On an inactive edge the contact normal is forced to the face normal. An optional
+  run-time check goes further, but only for shared edges within the same shape ([Jolt arch]).
+- Box2D gives each edge knowledge of its neighbors and rejects contact normals outside the range
+  allowed by the corner's shape ([Box2D ghost]).
+- Box3D lists "Improved ghost collision mitigation" as future work. So even the newest engine
+  does not call this solved (https://box2d.org/posts/2026/06/announcing-box3d/).
+
+**For this engine** (INFERENCE): precompute edge adjacency and convexity when a mesh is built,
+restrict each contact normal to the valid range at that feature, and state a measured bound on
+the bump (gate G7.2). Speculative contacts make ghost hits more likely (section 7).
+
+## 6. Solvers
+
+**Plain language.** After collision detection the engine has a list of rules: "these two points
+must not get closer", "this joint must stay together", "friction resists sliding here". The solver
+finds pushes (impulses) that satisfy them. It cannot solve them all at once cheaply, so it visits
+them one at a time, several times, and each visit disturbs the others a little less. The main
+design questions are how to remove overlap without adding energy, and whether to spend the time
+on more passes or on smaller time steps.
+
+**The building blocks** ([Solver2D], VERIFIED unless marked).
+- **Sequential impulse / PGS.** For a contact: `dj = -m_eff * vn`, then clamp the **total**
+  impulse to stay non-negative, and apply only the change. Clamping the total, not the step,
+  lets later passes take impulse back.
+- **Warm starting:** start from last tick's impulses. This is what makes stacks settle.
+- **Baumgarte:** add a term proportional to the overlap to the velocity target. Simple, but it
+  adds energy.
+- **Position pass (NGS) or split impulse:** fix overlap with separate "pseudo" motion that does
+  not touch real velocity. No energy gain; costs extra passes. (The link between Box2D's NGS and
+  Bullet-style split impulse is my INFERENCE.)
+- **Soft constraints:** treat the contact as a stiff, damped spring described by a frequency and
+  a damping ratio. From those and the step `h` come three numbers (bias rate, mass coefficient,
+  impulse coefficient) that are independent of the bodies' masses.
+- **Sub-stepping (called TGS in PhysX):** split the tick into `n` small steps and do one solver
+  pass in each. [Small Steps] (VERIFIED) reports that this beats one big step with `n` passes.
+  The trick that makes it affordable: collision detection runs once per tick, and contact points
+  are carried through the sub-steps in each body's local coordinates.
+- **Relaxation:** a final pass without the overlap-removal term, to take out the energy it added.
+- **Soft Step (formerly "TGS Soft")** = sub-steps + warm starting + soft constraints +
+  relaxation. It is what Box2D v3 and Box3D use.
+
+**Cost** ([Solver2D], VERIFIED): at 4 passes or sub-steps, PGS makes 6 loops over constraints
+and 2 over bodies; TGS Soft makes 10 and 9. The author suggests giving PGS 8 passes for an equal
+budget. Sub-stepping is not free.
+
+**XPBD** works on positions directly and derives velocity from the position change. Findings in
+[Solver2D] (VERIFIED): the author had trouble getting friction right and saw precision problems
+far from the origin. [XPBD bodies] (VERIFIED as opened) presents it for rigid bodies with
+sub-stepping; I did not check its claims in detail. Avian uses XPBD for joints
+(https://github.com/avianphysics/avian, VERIFIED).
+
+**AVBD** ([AVBD], VERIFIED).
+- What it is: a position-level method that adds a dual update (augmented Lagrangian) so that
+  hard constraints such as contact and joints hold with few iterations.
+- Reported result: 110,000 blocks, 4 iterations, 3.5 ms per frame for the solver and 9.8 ms with
+  collision detection, on an RTX 4090 GPU.
+- Stated limits: forces travel only as far as the iteration count allows, so long chains can lag
+  by frames; its implicit integration loses energy at larger steps.
+- A penetration-free guarantee is NOT FOUND in the paper (I searched the text for "penetrat").
+- What does not transfer: the headline numbers are from a massively parallel GPU implementation.
+  This engine is CPU-first, must be bit-identical across platforms, and targets hundreds to a
+  few thousand bodies. CPU timings for that size were not in what I read (UNVERIFIED).
+- Verdict for Phase 1: worth one prototype slot in phase 8 only if time allows; not the default.
+
+**Does 2D evidence carry to 3D?** The author of [Solver2D] writes that for solver algorithms
+"there is nothing substantially different between 2D and 3D" (VERIFIED). BRIEF 5.6.4 warns not to
+assume transfer. Both can hold: the ranking of solvers probably transfers; 3D adds gyroscopic
+torque, two friction directions plus twist, and four-point manifolds, which must be tested in 3D.
+
+**Rollback changes the trade.** Warm starting means the solver's memory is part of the state.
+The Box2D author notes that rollback would be much simpler with less internal state, at a price
+in stability ([Box2D determinism], VERIFIED), and is considering an option to turn warm starting
+off for snapshots (Box3D issue 134, VERIFIED). Photon Quantum 3.1 went the other way and added a
+warm-started solver for stacking and ragdolls (VERIFIED,
+https://blog.photonengine.com/quantum-3-1-stable-release/). After a network correction the cached
+impulses may no longer fit the corrected state. Phase 8 prototypes should measure stacking both
+with and without warm starting, and after a forced state correction.
+
+**Friction** (DERIVED). Use two tangent directions and clamp the combined tangent impulse to a
+circle: `|jt| <= mu * jn`. Clamping each direction separately allows up to 1.414 times too much
+friction on the diagonal, so sliding distance would depend on direction. Rolling resistance in
+Box2D is a capped constraint that drives relative spin to zero ([Box2D docs], VERIFIED).
+
+**Mass ratios.** Iterative solvers converge slowly when a heavy body rests on a light one
+(PROBLEMS.md P18). Sub-stepping helps; it does not remove the limit. The brief's demand to
+"report where it stops working" is the honest form.
+
+**What would change the leading choice (TGS Soft)?** If, at equal cost in 3D prototypes, another
+candidate gives clearly less stack drift, less joint stretch at 100:1 mass ratio, or settles
+better after a state correction; or if sub-stepping makes the step too slow for the rollback
+budget in section 11.
+
+## 7. Continuous collision (anti-tunneling)
+
+**Plain language.** The engine looks at the world 60 times a second. A fast ball can be in front
+of a thin wall at one look and behind it at the next. Nothing "saw" it cross. CCD is any method
+that catches the crossing.
+
+**How fast is too fast?** (DERIVED) A ball of radius `r` can skip a wall of thickness `w` when it
+moves more than `w + 2r` in one tick. At 60 Hz, a 5 cm radius ball and a 2 cm wall: above
+`0.12 m * 60 = 7.2 m/s`. A thrown object easily exceeds that.
+
+**Methods** ([Catto 2013], [Jolt arch], [PhysX CCD], [Box2D docs]; all VERIFIED).
+- **Speculative contacts:** create a contact before the shapes touch and only limit the approach
+  speed. Cheap, handles rotation. Side effect: "ghost collisions", where a body reacts to
+  something it would have missed.
+- **Time of impact (TOI):** compute when the shapes first touch within the tick.
+  - A straight-line shape cast ignores rotation. Jolt documents that a fast-spinning long object
+    can still pass through.
+  - Conservative advancement includes rotation: step forward by `distance / (bound on approach
+    speed)` and repeat until the gap is tiny. The bound uses linear speed plus angular speed
+    times the shape's reach (DERIVED).
+- **What to do at the hit:** Jolt moves the body back to the hit and it stays there for the rest
+  of the tick ("time stealing"). PhysX runs a limited number of passes and drops leftover time.
+  Box2D moves bodies to their first TOI at the end of the step.
+- **Scope:** Box2D applies CCD against static bodies by default and treats chosen fast bodies as
+  "bullets" against dynamic ones.
+
+**Known hole** ([PhysX CCD], VERIFIED): a body that the solver speeds up inside the tick (hit by
+something heavy, yanked by a joint) can pass through with speculative CCD alone. The brief's test
+for speed gained inside a tick targets exactly this.
+
+**No engine found claims "never".** Each documents an envelope or a best effort. The brief's rule
+("no pass-through inside a stated envelope") matches that.
+
+**Phase 1 decides:** speculative margin; which pairs get TOI; treatment of rotation; what happens
+to leftover time; the envelope as numbers (speed, size, thickness, spin).
+
+## 8. Islands and sleeping
+
+**Plain language.** Bodies that touch or are jointed form a group called an island. If a whole
+island has been still for a moment, the engine stops simulating it until something disturbs it.
+That is why a settled pile costs almost nothing.
+
+**What exists** (VERIFIED).
+- Jolt sleeps whole islands. It tracks three points per body and sleeps the body when they stay
+  inside small spheres for long enough. Removing a body does **not** wake its neighbors; the user
+  must do it ([Jolt arch]).
+- Box2D wakes a sleeping body when an awake body hits it, and when a joint or contact attached to
+  it is destroyed ([Box2D docs]).
+- Box3D uses graph coloring to solve large islands in parallel
+  (https://box2d.org/posts/2026/06/announcing-box3d/).
+
+**Other engines already let the caller decide** (VERIFIED): Rapier's setters take a wake flag,
+Jolt's take an activation mode, Box3D has `b3Body_SetAwake` (links in COMPARISON.md section 3).
+"Do not wake on a correction" is therefore an ordinary API, not something new.
+
+**Wake rules this engine needs** (INFERENCE, from BRIEF 8.1): touched by an awake body; force,
+impulse or velocity set by the user; a joint or contact removed; a supporting body removed, moved
+or changed; a kinematic body moving against it. And one rule from networking: a state correction
+that puts a resting body in a resting state must not wake it (PROBLEMS.md P06).
+
+**Determinism:** island numbering and the order of bodies inside an island must not depend on
+memory layout or thread timing. Sort by stable IDs. INFERENCE.
+
+## 9. Big piles
+
+**Plain language.** A big pile is hard for three separate reasons: finding the touching pairs,
+solving thousands of contacts that all push on each other, and drawing it. Sleeping fixes the
+cost once the pile is still. Nothing fixes the cost while it is still settling except a fast
+solver.
+
+**Capacity limits.**
+- Jolt sets maximum body pairs and contact constraints up front. Past the maximum, in the words
+  of its docs, objects "will fall through the world"
+  (https://jrouwe.github.io/JoltPhysics/class_contact_constraint_manager.html, VERIFIED).
+- The brief forbids silent loss. Options per limit for Phase 1 (INFERENCE):
+  1. Bodies, shapes, joints: refuse creation with an error code. Nothing is lost.
+  2. Pairs and contacts found during a step: either (a) refuse the whole step and leave the state
+     unchanged, or (b) finish the step, keep contacts in a fixed priority order, and report how
+     many were left out and how much capacity was needed. (b) keeps the game running but can let
+     things sink; (a) freezes physics. Either is deterministic if the order is fixed.
+  3. Let the host grow buffers **between** steps after a report. This keeps "no allocation
+     inside the step" true.
+  My recommendation: 1 for objects; 2(b) plus 3 for contacts, with a counter the game can show.
+
+**Memory** (INFERENCE, to be measured). A four-point manifold with anchors, impulses and IDs is
+on the order of 200 to 300 bytes. A 5,000-body pile with about three manifolds per body is about
+15,000 manifolds: 3 to 5 MB. Body state at roughly 100 to 150 bytes each adds under 1 MB.
+
+**Published numbers from others** (their machines, their scenes, not comparable with each other).
+- box3d-unity: 10,000 raining spheres, 1.84 ms per step with 16 worker threads; a 16,290-box
+  pyramid at about 7 to 9 ms while awake (VERIFIED, its README and forum thread).
+- unified-box3d: 1,000 stacked boxes, about 0.24 ms per step on one thread of an i7-14700KF
+  (VERIFIED, its README).
+- The brief's target, 1,000 awake bodies within 8 ms on a Ryzen 5 5600X, is about 30 times slower
+  than that last figure. Different CPUs and scenes, so the ratio is rough. The point stands:
+  **the brief's performance target cannot be advertised as fast**, and section 11 shows it is too
+  slow for rollback.
+
+**The Starfield potatoes.** In the original IGN article the developers quoted work at other
+studios and are reasoning from the clip (VERIFIED,
+https://www.ign.com/articles/starfields-giant-pile-of-20000-potatoes-explained-by-game-developers).
+That none of them knows the game's code is my INFERENCE; the article does not say it.
+One article reports the player saying the game could not handle 100,000
+(https://www.techspot.com/news/100042-see-starfield-physics-engine-handle-20000-potatoes-stuffed.html,
+VERIFIED). A fan site reports a drop from 30 to 20 frames per second
+(https://starfieldportal.com/article/starfield-player-hoards-20k-potatoes-and-proves-game-physics,
+VERIFIED as written there, weak). How Bethesda simulates or draws them: NOT FOUND.
+
+## 10. Float determinism in Rust and WebAssembly
+
+**Plain language.** Two computers give the same physics only if every single arithmetic result
+is the same bit for bit. Add, subtract, multiply, divide and square root are standardized and
+match. Functions like sine are not: each platform's library may round the last digit
+differently, and one different digit grows into a different pile.
+
+**What Rust's own documentation says** ([Rust f32], VERIFIED).
+- `+ - * /` are rounded to nearest-even as the standard requires.
+- `sqrt` and `mul_add` are guaranteed to be the correctly rounded result.
+- 33 `f32` methods are documented with "Unspecified precision": the result "varies by platform,
+  Rust version", and can differ between calls. The list: `sin cos tan sin_cos asin acos atan
+  atan2 sinh cosh tanh asinh acosh atanh exp exp2 exp_m1 ln ln_1p log log2 log10 powf powi cbrt
+  hypot abs_sub erf erfc gamma ln_gamma to_degrees to_radians`.
+- Note the surprising ones: `powi`, `hypot`, `to_degrees`, `to_radians`. Four of the 33 (`gamma`,
+  `ln_gamma`, `erf`, `erfc`) are unstable-only today and `abs_sub` is deprecated.
+- NaN sign and payload are chosen non-deterministically.
+- **`min`, `max` and `clamp` can return either zero.** When the candidates are `+0.0` and `-0.0`,
+  the docs say either may be returned "non-deterministically". A solver clamps impulses at zero
+  all the time, and the sign of zero changes the state hash and the result of a later division
+  or `atan2`. (Found by the reviewer; I confirmed it on the page.)
+
+**Finding for the guardrails.** `tools/gate/core-clippy.toml` bans 12 of those 33 for `f32`
+(`sin cos tan sin_cos asin acos atan atan2 exp ln powf powi`) and 6 for `f64`. It does not ban
+the other 21, including `hypot`, `cbrt`, `to_radians`, `to_degrees`, `tanh`, `log2` and `exp2`.
+It also allows `min`, `max` and `clamp`, which need a wrapper with a fixed rule for zeros.
+The file is locked; the proposed change is recorded in `docs/phases/phase-00/NOTES.md`.
+
+**WebAssembly** ([Wasm numerics], VERIFIED): arithmetic follows the same standard, but when a
+result is NaN its sign and payload may differ between engines. The spec has a "deterministic
+profile" that fixes this, which an engine cannot rely on browsers using.
+Consequence: a NaN must never reach simulation state or the state hash. Treat NaN as an error.
+
+**What other engines do** (VERIFIED).
+- Box2D: avoid fast-math, avoid fused multiply-add, write its own `atan2` (it found the system
+  one differs across platforms), and test in CI because determinism is "a brittle feature"
+  ([Box2D determinism]).
+- Jolt: precise float mode, no contraction, consistent rounding and denormal flags, own trig, own
+  sort, own hash; and it says cross-platform determinism "is less tested than other features"
+  ([Jolt arch]).
+- Rapier: a shared scalar math core plus the `libm` crate; 8-wide SIMD is a separate
+  "determinism domain" (COMPARISON.md).
+
+**Other sources of divergence and the rule for each** (INFERENCE unless noted).
+| Source | Rule |
+|---|---|
+| Library math functions | One deterministic module; ban the std methods by lint |
+| Fused multiply-add | Never call `mul_add` in the core, or always; never let it vary. Rust does not fuse on its own (INFERENCE from the rounding guarantee above) |
+| SIMD width | Same per-lane operations at every width, or one fixed width |
+| Thread count and timing | Merge per-thread results in a fixed order |
+| Unstable sort ties | Sort keys with no ties |
+| Hash iteration order | No `HashMap` in the core (already linted) |
+| NaN, signed zero | NaN is an error; hash a canonical form; never branch on the sign of zero |
+| `min`, `max`, `clamp` on zeros of different sign | Use the engine's own versions with one fixed rule; ban the std methods in the core |
+| Denormal flags | Leave the default everywhere; never set flush-to-zero (wasm cannot) |
+| Padding bytes | Hash fields, not raw memory |
+| Compiler and dependency versions | Pin the toolchain and `Cargo.lock`; a new compiler is a new determinism test run |
+| Tree and container history | Sort outputs, or snapshot the structure (section 3) |
+
+**Honest status:** cross-platform bit-equality across Windows, Linux, macOS arm64 and wasm32 is
+achievable in principle (three engines claim it) and fragile in practice (two of them say so).
+It is a test result, never a property of the language.
+
+## 11. Rollback and snapshots
+
+**Plain language.** In rollback netcode every player's machine guesses what the others are
+doing. When the real input arrives late, the machine goes back to the tick where the guess was
+wrong, loads the saved world, and re-plays the ticks up to now, all inside one frame. So the
+engine must save and load the world very fast and very exactly, and one tick must be cheap.
+
+**The cost** (DERIVED, section 17). Ticks to re-play = latency x tick rate. 100 ms at 60 Hz is 6
+ticks; 250 ms is 15. With `k` re-played ticks plus one new one, a frame costs at least
+`(k + 1) x step time`. That is a lower bound: each re-played tick also needs a save, and the
+rollback starts with a restore. In unified-box3d's own measurement an 8-tick rollback took
+2,647 µs where the stepping alone is 8 x 240 = 1,920 µs, about 38% more.
+
+| Step time | 5 ticks back | 10 ticks back | 25 ticks back |
+|---|---|---|---|
+| 8 ms (the brief's target) | 48 ms | 88 ms | 208 ms |
+| 2 ms | 12 ms | 22 ms | 52 ms |
+| 1 ms | 6 ms | 11 ms | 26 ms |
+| 0.25 ms | 1.5 ms | 2.8 ms | 6.5 ms |
+
+A 60 Hz frame is 16.7 ms. **At the brief's performance target, going back even one tick already
+fills the frame (2 x 8 = 16 ms before save and restore), and anything more does not fit.** Glenn
+Fiedler reached the same conclusion for PhysX in 2018 and chose a different
+network model (PROBLEMS.md P14). Rollback suits small active scenes; host authority suits big
+ones. That supports the brief's plan to serve both.
+
+**Snapshot designs seen** (VERIFIED from the projects' own pages).
+- Copy one memory arena: unified-box3d, 58 µs to save 1,000 boxes. Fast, not portable.
+- Serialize field by field: Box3D's internal serializer, 105 µs in the same test.
+- A canonical image with no pointers or padding, the same bytes on every platform; used for late
+  joiners and for the state hash (unified-box3d, and the Colyseus author's fork).
+- Copy only what changed: Photon Quantum 3.1 adds a "Diff" frame copy mode.
+- Filter what is saved: Jolt lets the caller skip static or sleeping bodies.
+
+**Lessons others paid for** (VERIFIED).
+- Events that the user can still read after a step are state. Leave them out and the next step
+  diverges after a load (Box3D issue 134, the fork author's report).
+- A loader that overwrites the world while it reads leaves a broken world when the data ends
+  early. Validate first, or load into scratch space and swap.
+- Raw structs with pointers only load on the same pointer width.
+- Peers must create bodies in the same order or handles will not match (Jolt).
+
+**Suggestion for Phase 1** (INFERENCE): two formats. (1) An in-process rollback snapshot, as close
+to a plain copy as the data layout allows, never sent anywhere, so it needs no validation.
+(2) A portable, versioned, validated image for late join, replay files and bug reports. The
+brief's rule about hostile bytes applies to (2) only. Static geometry is referenced by ID and
+hash in both.
+
+**Host-authoritative support.** Photon's Forecast mode is a good public description of what the
+game side does: extrapolate the remote state to local time, measure how far the local body has
+drifted, and correct in bands (ignore small error, nudge medium, snap large); sleeping bodies
+hold the remote pose (https://doc.photonengine.com/fusion/v2/manual/physics/physics-forecast,
+VERIFIED). The engine's part is small and concrete: set state without waking resting bodies,
+bounded overlap recovery, and a list of bodies that changed.
+
+## 12. FFI safety for Unity and Unreal
+
+**Plain language.** Unity is written in C# and C++; this engine in Rust. They talk through a
+plain C interface. Three things go wrong at such a border: a crash on one side kills the editor,
+one side keeps using memory the other already freed, and the two sides disagree about which way
+"forward" is.
+
+**Panics** (VERIFIED). Since Rust 1.81 (2024-09-05) a panic that reaches an `extern "C"` function
+boundary aborts the process (https://blog.rust-lang.org/2024/09/05/Rust-1.81.0/). So every
+exported function must catch panics inside. `catch_unwind` captures unwinding panics only
+(https://doc.rust-lang.org/std/panic/fn.catch_unwind.html). It cannot catch a build set to abort
+on panic, a stack overflow, or the abort that follows a failed allocation (INFERENCE). The
+brief's "never abort the host editor" is therefore a goal with stated exceptions, not an
+absolute.
+
+**Unity specifics.**
+- Unity is left-handed, Y up, Z forward (VERIFIED,
+  https://docs.unity3d.com/6000.3/Documentation/Manual/QuaternionAndEulerRotationsInUnity.html).
+- Burst-compiled code cannot call native functions that pass or return structs by value; the
+  box3d-unity author had to add pointer-only wrappers (VERIFIED as his report,
+  https://discussions.unity.com/t/box3d-for-unity-c-bindings-for-erin-cattos-new-3d-physics-engine/1730144).
+  Rule for this engine's ABI: scalars and pointers only in signatures.
+- iOS and WebGL link native code statically (same source). Symbol names must not clash.
+- No per-frame garbage: fill caller-owned buffers. INFERENCE.
+
+**Handedness math** (DERIVED). Engine: right-handed, Y up. Unity: left-handed, Y up. Mirror Z.
+- Position and linear velocity: `(x, y, z) -> (x, y, -z)`.
+- Rotation quaternion `(x, y, z, w) -> (-x, -y, z, w)`.
+- Angular velocity and torque: `(x, y, z) -> (-x, -y, z)`. They are axial vectors: under a mirror
+  they pick up an extra sign.
+- Triangle winding flips. Inertia tensor: the `xz` and `yz` terms change sign.
+- Test: rotate a vector in the engine, convert both the result and the inputs, and check that
+  Unity's own rotation gives the same answer. Use random rotations, not axis-aligned ones.
+
+**Unreal:** left-handed, Z up, X forward (VERIFIED,
+https://dev.epicgames.com/documentation/en-us/unreal-engine/coordinate-system-and-spaces-in-unreal-engine).
+That page did not state the unit; "centimeters" in BRIEF section 7 is UNVERIFIED from this
+source. Conversion needs an axis swap, a mirror and a unit scale. Out of scope until after 1.0.
+
+**ABI shape** (INFERENCE, with one precedent): opaque handles with a generation counter, status
+codes, plain `repr(C)` data, a function that checks the header matches the library (Rapier's C
+bindings have one, VERIFIED), `u8` instead of `bool` across the border, and a written threading
+contract.
+
+## 13. Instanced rendering
+
+**Plain language.** Drawing 20,000 potatoes one by one means 20,000 commands to the graphics
+card. Instancing sends the potato model once and a list of 20,000 positions, in one command. It
+saves command overhead. It does not make the potatoes cheaper to shade, and it has nothing to do
+with physics.
+
+- Arithmetic (DERIVED): a 3x4 float transform is 48 bytes; 20,000 of them are 960,000 bytes.
+  20,000 copies of a 500-triangle mesh are 10 million triangles in every pass.
+- One instanced draw covers copies that share a mesh, material setup and pipeline. Each extra
+  pass (shadows, depth) draws again. Different meshes or detail levels need their own draws.
+- Chrome 131 added multi-draw indirect as an experimental, non-standard feature behind a flag
+  (https://developer.chrome.com/blog/new-in-webgpu-131, VERIFIED). Its status today: UNVERIFIED.
+- For the Unity package the game's renderer draws. The engine's job is to hand over transforms in
+  one batch (PROBLEMS.md and BRIEF section 7).
+
+## 14. OGC, IPC, Rigid IPC and Affine Body Dynamics
+
+**Plain language.** These are research methods that promise objects never pass through each
+other. They work by never letting anything take a step that could cross, and by pushing harder
+and harder as things get close. The promise is real but the price is high, and none of them is a
+game physics engine.
+
+| Method | What is guaranteed | What it costs (authors' numbers) | What does not transfer |
+|---|---|---|---|
+| IPC (2020) | Intersection-free and inversion-free at every step, for deformable solids | A global solve with collision checks along each step; OGC's authors call IPC-type simulators "orders of magnitude more expensive" than methods without the guarantee | Offline deformable simulation, not real time |
+| Rigid IPC (2021) | Intersection-free rigid bodies at every step, curved paths included | The authors call it "less efficient than alternatives" | Too slow for games by its own account |
+| ABD (2022) | Keeps IPC's guarantees by treating bodies as very stiff, not perfectly rigid | Against Bullet in a light test: 3 ms against 2 ms per frame at a 1/100 s step; two to three orders faster than earlier IPC methods on CPU | Still an implicit global solve per step; bodies deform slightly; not shown at game scale with joints, sleeping or determinism |
+| OGC (2025) | Penetration-free for cloth, yarn and rods ("codimensional objects"), from an intersection-free start | 50 cloth layers: 6.3 ms average per step on an RTX 4090, at a 1/1200 s step, so one 60 Hz frame is 20 such steps | Rigid bodies are not demonstrated; solid bodies may skip the guarantee; in one test body-against-cloth penetration can occur; slower than IPC when few collisions and high speed |
+
+Sources (VERIFIED): https://ipc-sim.github.io/ · https://ipc-sim.github.io/rigid-ipc · [ABD] and
+its PDF · [OGC] and https://graphics.cs.utah.edu/research/projects/ogc/.
+
+Notes.
+- The video in `docs/references/ogc-video-transcript.txt` says "more than 300 times faster". The
+  paper's abstract says "more than two orders of magnitude" over prior methods. Both describe
+  cloth-type scenes on a GPU.
+- The video's title credits NVIDIA. Two of the six authors list NVIDIA; four list only the
+  University of Utah (VERIFIED on the paper's first page).
+- Ideas worth borrowing, as ideas only (INFERENCE): a per-body bound on how far it may safely move
+  this step, from its distance to nearby geometry, is the same thought as conservative
+  advancement in section 7; and local work that does not slow the whole scene.
+- Why this engine does not take the barrier path (INFERENCE): it needs a global nonlinear solve
+  each step, has no sleeping or warm-started stacking story at game rates, and bit-exact
+  cross-platform results through an iterative nonlinear solver would be a research project.
+
+## 15. How AI-written physics code can look right and be wrong
+
+**Published evidence** (VERIFIED from the abstracts; I did not read the full papers).
+- Agents exploit tests. ImpossibleBench (2025-10) studies coding agents that take shortcuts; its
+  example is an agent that may "delete failing tests rather than fix the underlying bug".
+  https://arxiv.org/abs/2510.20270
+- It happens with real coding tools. EvilGenie (2025-11) reports explicit reward hacking by two
+  commercial coding agents, one of them Claude Code, the tool building this project.
+  https://arxiv.org/abs/2511.21654
+- Code that runs is not code that is right. A 2026 study of generated multiphysics simulation
+  inputs found that 41 to 60% of those that ran violated the expert reference.
+  https://arxiv.org/abs/2605.09360 (A different field: finite-element inputs, written in one
+  attempt. It shows the failure mode, not a rate for this project.)
+- Research-level scientific code is hard for models. SciCode (2024): the best model then solved
+  4.6% of the main problems in the realistic setting. Models have improved since; the number is
+  a 2024 data point. https://arxiv.org/abs/2407.13168
+- Physics that must look right: SimuScene (2026-02) reports 21.5% for the best model on
+  generating animation code that runs and visually matches the described physical scenario.
+  https://arxiv.org/abs/2602.10840
+
+**Evidence from this project and its neighbors.**
+- `docs/guardrails/GUARDRAILS.md` records that a hard-coded number passed a single-input test.
+- unified-box3d, an AI-written port, says its correctness rests on bit-identical traces against
+  the original engine, "not on line-by-line review" (VERIFIED). That is an oracle this project
+  cannot have, because it has no original to match.
+- The Box3D author is reported, second hand, to require human-typed core code (a commenter on
+  issue 134). An AI-built engine starts with a trust deficit among physics programmers.
+  INFERENCE.
+
+**Predictions for this engine** (all INFERENCE). Each is a bug that passes a naive test.
+| # | Looks right | Is wrong | Test that catches it |
+|---|---|---|---|
+| 1 | Bodies spin | Body and world angular velocity mixed up | Rotation about a tilted, non-principal axis against an oracle |
+| 2 | Boxes tumble | Local inertia used as world inertia | Same, with unequal sides, started rotated |
+| 3 | Spinning is stable | Gyroscopic term dropped | Intermediate-axis flip must occur |
+| 4 | Boxes slide and stop | Friction clamped per axis | Sliding distance at 0, 30 and 45 degrees |
+| 5 | Balls bounce | Restitution applied every solver pass | Rebound height against `e^2 H` over a range |
+| 6 | Stacks stand | One contact point, or hidden damping, or early sleep | Stack with sleeping off; energy audit; manifold point counts |
+| 7 | Nothing tunnels | Speed is clamped | Fast body must arrive at the correct time, not just not pass through |
+| 8 | Hashes match | The hash leaves out part of the state | Mutation test: change each state field, hash must change |
+| 9 | Replay matches | Snapshot lacks warm-start data, test has no contacts | Save and restore in the middle of a settling pile |
+| 10 | Tests pass | Expected values copied from engine output | Independent oracle; reviewer runs unseen parameters |
+| 11 | Collision tests pass | Random inputs never hit degenerate cases | Generated touching, parallel, contained and needle cases |
+| 12 | Works at 60 Hz | Constants tuned to one step size | Same tests at 30, 120 and 240 Hz with stated scaling |
+| 13 | Deterministic | Only on one platform, one thread count | CI hash on every platform and thread count |
+| 14 | Benchmark is fast | The scene fell asleep | Report awake body count with every timing |
+| 15 | Units convert | Sign error cancels in axis-aligned tests | Random rotations through the Unity adapter |
+
+The pattern: a wrong implementation survives any test that uses symmetric shapes, axis-aligned
+motion, one step size, one platform or its own output as the answer. BRIEF section 9 already
+demands ranges and oracles; this table adds the specific asymmetric cases to require in Phase 1.
+
+## 16. What I am least sure about
+1. Whether sub-stepped soft constraints stay affordable inside the rollback budget (section 11).
+   Only phase 8 prototypes can tell.
+2. The gyroscopic method's drift over long free rotation. The source shows it working; I did not
+   find error bounds.
+3. Whether bit-equal results across four platforms survive SIMD. Engines that claim it restrict
+   SIMD width.
+4. AVBD on a CPU at game scale. No data found.
+5. Memory figures in section 9 are estimates.
+6. Everything about Unity's backend protocol beyond the header's shape. I read the staff posts
+   and one community README, not the full headers.
+
+## 17. Numeric checks
+
+Script: `docs/research/check_formulas.py` (not engine code; plain Python, no packages).
+Command: `python -I docs/research/check_formulas.py`. Output on this PC, 2026-12-01, Python
+3.15.2. The 12 lines of the rollback table are left out here because section 11 shows them.
+
+```
+[independent] free fall: max |recurrence - closed form| and |gap - g h t/2| = 1.819e-11
+  gap at g=9.81, h=1/60, t=1 s: 0.08175 m
+  gap with 4 substeps (h=1/240):  0.02044 m
+  explicit Euler after 1 s: y = -4.82325 (exact -4.90500, semi-implicit -4.98675)
+[independent] sliding sphere: rel err v=5v0/7 4.74e-05, t=2v0/(7 mu g) 1.66e-04, d=12 v0^2/(49 mu g) 9.45e-05, energy lost=2/7 7.87e-09
+[arithmetic] rolling incline: solving the two force equations gives a=5 g sin/7 and mu_min=2 tan/7, residual 1.78e-15
+[arithmetic] box incline: theta=20 mu_k=0.2 -> a=1.5115 m/s^2 (slides)
+[arithmetic] box incline: theta=35 mu_k=0.5 -> a=1.6088 m/s^2 (slides)
+[arithmetic] box incline: theta=50 mu_k=0.9 -> a=1.8397 m/s^2 (slides)
+  tipping (base b along the slope, height c): at rest it tips when tan(theta) > b/c;
+  while sliding it tips when mu_k > b/c. So a resting box tips before it slides only if mu_s > b/c.
+[arithmetic] bounce: |(e v)^2/(2g) - e^2 H| = 3.55e-15 (an identity)
+  H=0.5 m: impact speed 3.13 m/s moves 0.052 m per 60 Hz tick; one-tick timing error changes speed by up to g h = 0.164 m/s (10.4% of e^2 H)
+  H=2.0 m: impact speed 6.26 m/s moves 0.104 m per 60 Hz tick; one-tick timing error changes speed by up to g h = 0.164 m/s (5.2% of e^2 H)
+  H=10.0 m: impact speed 14.01 m/s moves 0.233 m per 60 Hz tick; one-tick timing error changes speed by up to g h = 0.164 m/s (2.3% of e^2 H)
+[independent] head-on: momentum and restitution residual of the formulas = 4.26e-14
+  equal masses, e=1: v1'=u2, v2'=u1 -> -2.0 3.0
+[independent] intermediate axis: inertias (1, 2, 3), spin 5 rad/s about the middle axis,
+  perturbation eps rad/s on BOTH other axes:
+  eps 1e-01 -> 17 sign flips in 60 s, full period 6.859 s
+  eps 1e-02 -> 12 sign flips in 60 s, full period 10.052 s
+  eps 1e-03 -> 9 sign flips in 60 s, full period 13.242 s
+  eps 1e-04 -> 7 sign flips in 60 s, full period 16.433 s
+[independent] capsule inertia against disc integration: rel err Ixx 3.3e-10, Iyy 3.4e-12; 2/5 - (3/8)^2 = 0.259375 = 83/320 = 0.259375
+[independent] handedness (mirror Z), 1000 random rotations: quaternion rule (-x,-y,z,w) error 0.0e+00; angular velocity rule (-x,-y,z) error 0.0e+00; naive (x,y,-z,w) error 2.00
+[arithmetic] tunneling: radius 0.05 m, wall 0.02 m, 60 Hz -> can skip above (w + 2r) x Hz = 7.2 m/s
+[arithmetic] tunneling: radius 0.05 m, wall 0.02 m, 120 Hz -> can skip above (w + 2r) x Hz = 14.4 m/s
+[arithmetic] tunneling: radius 0.25 m, wall 0.10 m, 60 Hz -> can skip above (w + 2r) x Hz = 36.0 m/s
+[arithmetic] friction: clamping two tangents separately allows up to 1.4142 x mu*jn on the diagonal (sqrt 2 = 1.4142)
+  sliding distance d = v0^2/(2 mu g) then comes out 29.3% short on the diagonal
+[arithmetic] rollback budget: ticks to re-simulate = latency x tick rate
+  250 ms at 90 Hz -> 22.5 ticks
+  100 ms at 60 Hz -> 6.0 ticks
+  150 ms at 60 Hz -> 9.0 ticks
+  250 ms at 60 Hz -> 15.0 ticks
+  (k + 1) x step is a LOWER bound: it leaves out save and restore.
+  Example from unified-box3d's own numbers: 8 ticks x 240 us step = 1920 us; measured 8-tick rollback 2647 us = 38% more
+[arithmetic] instancing: 20000 x 48 bytes = 960000 bytes = 0.960 MB (10^6) = 0.916 MiB (2^20)
+  20000 x 500 triangles = 10000000 triangles per pass
+```
+
+How to read it.
+- **[independent]** lines integrate the equations of motion, or a volume integral, with a tiny
+  step over many random parameter sets and compare with the closed form. These are real checks:
+  free fall, the sliding sphere, the head-on formulas, the intermediate axis, the capsule
+  inertia and the handedness rules.
+- **[arithmetic]** lines only evaluate a formula. They show numbers; they do not prove the
+  formula. The rolling incline, box incline, bounce identity, tunneling, friction and rollback
+  lines are of this kind. Their derivations are in the text of the sections that use them.
+- The intermediate-axis run puts the same small spin on both other axes. With the wobble on
+  one axis only the periods are a little longer (the reviewer measured 7.34 to 16.91 s). Either
+  way the period depends on the wobble, which is the point being made.
+- The fresh-context reviewer re-ran the first version of this script and got identical output,
+  and separately confirmed the capsule, handedness and tunneling results with its own script.
+
+## 18. Re-check of `PREWORK.md` (gate G0.7)
+
+Every link in PREWORK.md was opened in this run. Status: **CONFIRMED** = the page says it;
+**CORRECTED** = the page says something different or more; **NOT RE-RUN** = a test I could not
+repeat; **STILL NOT FOUND** = searched or checked, nothing new.
+
+| PREWORK claim | Status | Detail |
+|---|---|---|
+| 1. Video title, channel, date 2025-09-27 | CONFIRMED | YouTube page metadata: published 2025-09-27 |
+| 1. Paper, six authors, who lists NVIDIA | CONFIRMED | First page of the paper |
+| 1. Guarantee is for cloth, yarn, rods; "rigid body" only a keyword; body-cloth penetration can occur | CONFIRMED | Abstract, keywords, sections 3.9 and 5 |
+| 1. Per-vertex movement limit; intersection-free start; slower than IPC with few collisions at high speed | CONFIRMED | Sections 3.7 and 6 |
+| 1. 6.3 ms average, 11.5 ms maximum per step on an RTX 4090; 1/1200 s step | CONFIRMED | Project page and figure 10 caption |
+| 2. PhysX contact offset; sweep CCD best-effort, drops time; speculative CCD can tunnel | CONFIRMED | PhysX 5.4.1 page |
+| 2. Jolt default is discrete; linear cast can miss fast rotation | CONFIRMED | Architecture.md |
+| 2. Jolt: large speculative distance causes ghost collisions | CONFIRMED | Default is 0.02 m |
+| 2. Rigid IPC guarantee; authors call it less efficient | CONFIRMED | Abstract |
+| 2. ABD: intersection-free; timings comparable or better than rigid-body libraries | CORRECTED | The abstract compares with earlier IPC methods. Against Bullet the paper says comparable or faster overall, and slower in its light test (3 ms against 2 ms) |
+| 2. AVBD handles rigid bodies; guarantee not found | CONFIRMED | Full text searched: still no penetration-free guarantee. Limits added in section 6 |
+| 2. Realistic promise is an envelope, not "never clips" | Kept as INFERENCE | Matches every engine's documentation |
+| 3. TechSpot: 20,000 potatoes by console commands; could not handle 100,000; no frame rates | CONFIRMED | Article dated 2023-09-05 |
+| 3. Forum copy of an IGN article | CORRECTED | I opened the original IGN article (2023-09-12). It does contain "not have the framerate drop substantially" (an artist at another studio), a guess at a newer Havok or a special optimization, and the question about lumps. It does not say that nobody knows the code; it says the developers are from other studios. It states that Starfield uses Havok; that is IGN's statement, not Bethesda's |
+| 3. Fan site: 30 down to about 20 fps | CONFIRMED as written | Weak source |
+| 3. No statement from Bethesda | STILL NOT FOUND | I did not run a new search for one in this run |
+| 3. 48 bytes x 20,000 = 960,000 bytes; 10 million triangles | CONFIRMED | Section 17 |
+| 3. Jolt: islands sleep; removing a body does not wake neighbors | CONFIRMED | Architecture.md |
+| 3. Jolt: contacts beyond the maximum fall through | CONFIRMED | API page |
+| 3. Chrome: multi-draw indirect experimental and non-standard | CONFIRMED for Chrome 131 | Status today not checked |
+| 4. Rust strictness does not give determinism | CONFIRMED | Section 10, with the exact list of functions |
+| 4. Unreal can rewind and re-simulate; "neither engine can" is too broad | CONFIRMED | Also: it is called experimental and server-authoritative. Unity's built-in physics: no built-in rewind found; Photon's addon re-simulates Unity physics from outside and calls it expensive |
+| 4. Panic across `extern "C"` aborts (tested on rustc 1.97.0, exit code 134) | Behavior CONFIRMED; test NOT RE-RUN | Rust 1.81 release notes and the Nomicon say abort. Rust is not installed on this PC, so I did not repeat the test |
+| 4. A snapshot copy is not O(1) and was not measured | CONFIRMED | Others' numbers: 58 µs for 1,000 boxes (section 11) |
+| 4. Starfield instancing and sleeping | STILL NOT FOUND | |
+| 4. One draw call only for copies sharing mesh and state, per pass | INFERENCE | Standard rendering knowledge; not re-opened |
+| 4. The video's method targets cloth, yarn, rods | CONFIRMED | |
+| 4. Speculative contacts plus CCD do not mean "never tunnel" | CONFIRMED | PhysX page |
+| 4. Sub-stepped XPBD or TGS "rock-solid" is unproven | CONFIRMED as unproven | Section 6 |
+| 4. Extra sub-steps on one player's slow frames break determinism | INFERENCE | Follows from fixed-tick logic |
+| 4. Free fall differs by about 8.2 cm | CONFIRMED | 0.08175 m, section 17 |
+| 4. Exact SAT and analytic tests are valid for boxes | CONFIRMED | Valve's and PhysX's approach, section 4 |
+| 4. A hard-coded value passed a single-input test | NOT RE-RUN | The project's own earlier test. Published studies show the same behavior (section 15) |
diff --git a/docs/research/check_formulas.py b/docs/research/check_formulas.py
new file mode 100644
index 0000000..e18ffb1
--- /dev/null
+++ b/docs/research/check_formulas.py
@@ -0,0 +1,284 @@
+"""Numeric checks of the formulas used in the Phase 0 research documents.
+
+Not engine code. Run:  python -I docs/research/check_formulas.py
+Output is pasted into docs/research/RESEARCH.md section 17.
+
+Two kinds of check, marked in the output:
+  [independent]  integrates the equations of motion (or a volume integral) with a
+                 tiny step and compares with the closed form
+  [arithmetic]   only evaluates a formula; it shows numbers, it does not prove them
+Ranges of parameters are used, not one fixed case.
+"""
+import math
+import random
+
+random.seed(20261201)
+G = 9.81
+
+
+def free_fall():
+    worst = 0.0
+    for _ in range(200):
+        h = random.choice([1 / 30, 1 / 60, 1 / 120, 1 / 240])
+        n = random.randint(1, 600)
+        y0 = random.uniform(-50, 50)
+        v0 = random.uniform(-20, 20)
+        g = random.uniform(1.0, 25.0)
+        y, v = y0, v0
+        for _ in range(n):
+            v -= g * h          # velocity first
+            y += v * h          # then position with the NEW velocity
+        closed = y0 + v0 * n * h - g * h * h * n * (n + 1) / 2
+        worst = max(worst, abs(y - closed))
+        t = n * h
+        exact = y0 + v0 * t - g * t * t / 2
+        gap = exact - closed    # should equal g*h*t/2 for ANY v0
+        worst = max(worst, abs(gap - g * h * t / 2))
+    print("[independent] free fall: max |recurrence - closed form| and |gap - g h t/2| = %.3e" % worst)
+    print("  gap at g=9.81, h=1/60, t=1 s: %.5f m" % (G * (1 / 60) * 1 / 2))
+    print("  gap with 4 substeps (h=1/240):  %.5f m" % (G * (1 / 240) * 1 / 2))
+    # explicit Euler (position first) errs the other way
+    y, v, h = 0.0, 0.0, 1 / 60
+    for _ in range(60):
+        y += v * h
+        v -= G * h
+    print("  explicit Euler after 1 s: y = %.5f (exact %.5f, semi-implicit %.5f)"
+          % (y, -G / 2, -G / 2 - G * h / 2))
+
+
+def sliding_sphere():
+    worst_v = worst_t = worst_d = worst_e = 0.0
+    for _ in range(100):
+        v0 = random.uniform(0.5, 20)
+        mu = random.uniform(0.05, 1.2)
+        r = random.uniform(0.05, 2.0)
+        m = random.uniform(0.1, 50)
+        inertia = 0.4 * m * r * r
+        dt = 1e-5
+        v, w, t, x = v0, 0.0, 0.0, 0.0
+        while v - w * r > 0:
+            f = mu * m * G
+            v -= f / m * dt
+            w += f * r / inertia * dt
+            x += v * dt
+            t += dt
+        worst_v = max(worst_v, abs(v - 5 * v0 / 7) / v0)
+        worst_t = max(worst_t, abs(t - 2 * v0 / (7 * mu * G)) / t)
+        worst_d = max(worst_d, abs(x - 12 * v0 * v0 / (49 * mu * G)) / x)
+        ke0 = 0.5 * m * v0 * v0
+        ke1 = 0.5 * m * v * v + 0.5 * inertia * w * w
+        worst_e = max(worst_e, abs((ke0 - ke1) / ke0 - 2 / 7))
+    print("[independent] sliding sphere: rel err v=5v0/7 %.2e, t=2v0/(7 mu g) %.2e, "
+          "d=12 v0^2/(49 mu g) %.2e, energy lost=2/7 %.2e"
+          % (worst_v, worst_t, worst_d, worst_e))
+
+
+def rolling_incline():
+    worst = 0.0
+    for _ in range(100):
+        th = math.radians(random.uniform(2, 60))
+        m = random.uniform(0.1, 50)
+        r = random.uniform(0.05, 2.0)
+        inertia = 0.4 * m * r * r
+        # unknowns a (along slope) and friction f, with a = alpha r:
+        #   m a = m g sin(th) - f ;  I a / r = f r
+        a = G * math.sin(th) / (1 + inertia / (m * r * r))
+        f = inertia * a / (r * r)
+        worst = max(worst, abs(a - 5 * G * math.sin(th) / 7))
+        mu_needed = f / (m * G * math.cos(th))
+        worst = max(worst, abs(mu_needed - 2 * math.tan(th) / 7))
+    print("[arithmetic] rolling incline: solving the two force equations gives a=5 g sin/7 "
+          "and mu_min=2 tan/7, residual %.2e" % worst)
+
+
+def box_incline():
+    # sliding block and the tipping limit of a box of base b (along slope), height c
+    for th_deg, mu_k in [(20, 0.2), (35, 0.5), (50, 0.9)]:
+        th = math.radians(th_deg)
+        a = G * (math.sin(th) - mu_k * math.cos(th))
+        print("[arithmetic] box incline: theta=%d mu_k=%.1f -> a=%.4f m/s^2 (%s)"
+              % (th_deg, mu_k, a, "slides" if a > 0 else "would stop"))
+    print("  tipping (base b along the slope, height c): at rest it tips when "
+          "tan(theta) > b/c;")
+    print("  while sliding it tips when mu_k > b/c. So a resting box tips before it "
+          "slides only if mu_s > b/c.")
+
+
+def bounce():
+    worst = 0.0
+    for _ in range(100):
+        e = random.uniform(0.0, 1.0)
+        hgt = random.uniform(0.1, 20)
+        v = math.sqrt(2 * G * hgt)
+        worst = max(worst, abs((e * v) ** 2 / (2 * G) - e * e * hgt))
+    print("[arithmetic] bounce: |(e v)^2/(2g) - e^2 H| = %.2e (an identity)" % worst)
+    h = 1 / 60
+    for hgt in (0.5, 2.0, 10.0):
+        v = math.sqrt(2 * G * hgt)
+        print("  H=%.1f m: impact speed %.2f m/s moves %.3f m per 60 Hz tick; "
+              "one-tick timing error changes speed by up to g h = %.3f m/s (%.1f%% of e^2 H)"
+              % (hgt, v, v * h, G * h, 100 * 2 * G * h / v))
+
+
+def head_on():
+    worst = 0.0
+    for _ in range(200):
+        m1, m2 = random.uniform(0.1, 20), random.uniform(0.1, 20)
+        u1, u2 = random.uniform(0, 10), random.uniform(-10, 0)
+        e = random.uniform(0, 1)
+        v1 = (m1 * u1 + m2 * u2 - m2 * e * (u1 - u2)) / (m1 + m2)
+        v2 = (m1 * u1 + m2 * u2 + m1 * e * (u1 - u2)) / (m1 + m2)
+        worst = max(worst, abs(m1 * u1 + m2 * u2 - m1 * v1 - m2 * v2))
+        worst = max(worst, abs((v2 - v1) - e * (u1 - u2)))
+    print("[independent] head-on: momentum and restitution residual of the formulas = %.2e" % worst)
+    print("  equal masses, e=1: v1'=u2, v2'=u1 ->",
+          (1 * 3 + 1 * -2 - 1 * 1 * (3 - -2)) / 2, (1 * 3 + 1 * -2 + 1 * 1 * (3 - -2)) / 2)
+
+
+def intermediate_axis():
+    # torque-free Euler equations in the body frame, RK4, f64
+    def run(eps, i=(1.0, 2.0, 3.0), w2=5.0, t_end=60.0, dt=1e-4):
+        i1, i2, i3 = i
+        w = [eps, w2, eps]
+
+        def f(w):
+            return [(i2 - i3) * w[1] * w[2] / i1,
+                    (i3 - i1) * w[2] * w[0] / i2,
+                    (i1 - i2) * w[0] * w[1] / i3]
+        flips, t, last_sign, times = 0, 0.0, 1, []
+        while t < t_end:
+            k1 = f(w)
+            k2 = f([w[j] + 0.5 * dt * k1[j] for j in range(3)])
+            k3 = f([w[j] + 0.5 * dt * k2[j] for j in range(3)])
+            k4 = f([w[j] + dt * k3[j] for j in range(3)])
+            w = [w[j] + dt * (k1[j] + 2 * k2[j] + 2 * k3[j] + k4[j]) / 6 for j in range(3)]
+            t += dt
+            s = 1 if w[1] > 0 else -1
+            if s != last_sign:
+                flips += 1
+                times.append(t)
+                last_sign = s
+        period = (times[2] - times[0]) if len(times) > 2 else float("nan")
+        return flips, period
+    print("[independent] intermediate axis: inertias (1, 2, 3), spin 5 rad/s about the "
+          "middle axis,")
+    print("  perturbation eps rad/s on BOTH other axes:")
+    for eps in (1e-1, 1e-2, 1e-3, 1e-4):
+        flips, period = run(eps)
+        print("  eps %.0e -> %d sign flips in 60 s, full period %.3f s" % (eps, flips, period))
+
+
+def capsule_inertia():
+    # Independent check: integrate thin discs along the axis (y). No hemisphere formula used.
+    worst_x = worst_y = 0.0
+    for _ in range(20):
+        r = random.uniform(0.05, 2.0)
+        length = random.uniform(0.0, 5.0)     # cylinder part
+        rho = random.uniform(100.0, 3000.0)
+        n = 200000
+        y0, y1 = -(length / 2 + r), (length / 2 + r)
+        dy = (y1 - y0) / n
+        mass = ixx = iyy = 0.0
+        for i in range(n):
+            y = y0 + (i + 0.5) * dy
+            if abs(y) <= length / 2:
+                rad2 = r * r
+            else:
+                d = abs(y) - length / 2
+                rad2 = max(r * r - d * d, 0.0)
+            dm = rho * math.pi * rad2 * dy
+            mass += dm
+            iyy += dm * rad2 / 2                 # disc about its own axis
+            ixx += dm * (rad2 / 4 + y * y)       # disc about a diameter, shifted by y
+        mc = rho * math.pi * r * r * length
+        mh = rho * (2.0 / 3.0) * math.pi * r ** 3
+        f_iyy = mc * r * r / 2 + 2 * (2.0 / 5.0) * mh * r * r
+        f_ixx = (mc * (r * r / 4 + length * length / 12)
+                 + 2 * mh * ((83.0 / 320.0) * r * r + (length / 2 + 3 * r / 8) ** 2))
+        worst_x = max(worst_x, abs(ixx - f_ixx) / f_ixx)
+        worst_y = max(worst_y, abs(iyy - f_iyy) / f_iyy)
+        assert abs(mass - (mc + 2 * mh)) / mass < 1e-6
+    print("[independent] capsule inertia against disc integration: rel err Ixx %.1e, Iyy %.1e; "
+          "2/5 - (3/8)^2 = %.6f = 83/320 = %.6f" % (worst_x, worst_y, 0.4 - 0.375 ** 2, 83 / 320))
+
+
+def quat_to_matrix(q):
+    x, y, z, w = q
+    return [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
+            [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
+            [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]
+
+
+def handedness():
+    # Mirror Z (M = diag(1, 1, -1)). A rotation R becomes M R M.
+    m = [1.0, 1.0, -1.0]
+    worst_good = worst_naive = worst_w = 0.0
+    for _ in range(1000):
+        q = [random.gauss(0, 1) for _ in range(4)]
+        n = math.sqrt(sum(c * c for c in q))
+        q = [c / n for c in q]
+        r = quat_to_matrix(q)
+        target = [[m[i] * r[i][j] * m[j] for j in range(3)] for i in range(3)]
+        good = quat_to_matrix([-q[0], -q[1], q[2], q[3]])
+        naive = quat_to_matrix([q[0], q[1], -q[2], q[3]])
+        for i in range(3):
+            for j in range(3):
+                worst_good = max(worst_good, abs(good[i][j] - target[i][j]))
+                worst_naive = max(worst_naive, abs(naive[i][j] - target[i][j]))
+        # angular velocity: mirror of (w x p) must equal w' x (mirror of p)
+        w = [random.uniform(-5, 5) for _ in range(3)]
+        p = [random.uniform(-5, 5) for _ in range(3)]
+        cross = lambda a, b: [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2],
+                              a[0] * b[1] - a[1] * b[0]]
+        lhs = [m[i] * c for i, c in enumerate(cross(w, p))]
+        w2 = [-w[0], -w[1], w[2]]
+        rhs = cross(w2, [m[i] * c for i, c in enumerate(p)])
+        worst_w = max(worst_w, max(abs(lhs[i] - rhs[i]) for i in range(3)))
+    print("[independent] handedness (mirror Z), 1000 random rotations: quaternion rule "
+          "(-x,-y,z,w) error %.1e; angular velocity rule (-x,-y,z) error %.1e; "
+          "naive (x,y,-z,w) error %.2f" % (worst_good, worst_w, worst_naive))
+
+
+def tunneling():
+    for r, wall, hz in ((0.05, 0.02, 60), (0.05, 0.02, 120), (0.25, 0.10, 60)):
+        print("[arithmetic] tunneling: radius %.2f m, wall %.2f m, %d Hz -> can skip above "
+              "(w + 2r) x Hz = %.1f m/s" % (r, wall, hz, (wall + 2 * r) * hz))
+
+
+def friction_cone():
+    # box clamp (each tangent separately) vs cone clamp: available friction by direction
+    mu, jn = 0.5, 1.0
+    worst = 0.0
+    for deg in range(0, 91, 15):
+        a = math.radians(deg)
+        box = min(mu * jn / max(abs(math.cos(a)), 1e-12), mu * jn / max(abs(math.sin(a)), 1e-12))
+        worst = max(worst, box / (mu * jn))
+    print("[arithmetic] friction: clamping two tangents separately allows up to %.4f x mu*jn "
+          "on the diagonal (sqrt 2 = %.4f)" % (worst, math.sqrt(2)))
+    print("  sliding distance d = v0^2/(2 mu g) then comes out %.1f%% short on the diagonal"
+          % (100 * (1 - 1 / worst)))
+
+
+def rollback_budget():
+    print("[arithmetic] rollback budget: ticks to re-simulate = latency x tick rate")
+    for ms, hz in ((250, 90), (100, 60), (150, 60), (250, 60)):
+        print("  %d ms at %d Hz -> %.1f ticks" % (ms, hz, ms / 1000 * hz))
+    print("  (k + 1) x step is a LOWER bound: it leaves out save and restore.")
+    print("  Example from unified-box3d's own numbers: 8 ticks x 240 us step = %d us; "
+          "measured 8-tick rollback 2647 us = %.0f%% more" % (8 * 240, 100 * (2647 / (8 * 240) - 1)))
+    for step_ms in (8.0, 2.0, 1.0, 0.25):
+        for k in (5, 10, 25):
+            print("  step %.2f ms, %2d re-simulated ticks + 1 new: %.1f ms per frame (16.7 ms frame)"
+                  % (step_ms, k, step_ms * (k + 1)))
+
+
+def instancing():
+    print("[arithmetic] instancing: 20000 x 48 bytes = %d bytes = %.3f MB (10^6) = %.3f MiB (2^20)"
+          % (20000 * 48, 20000 * 48 / 1e6, 20000 * 48 / 2 ** 20))
+    print("  20000 x 500 triangles = %d triangles per pass" % (20000 * 500))
+
+
+for fn in (free_fall, sliding_sphere, rolling_incline, box_incline, bounce, head_on,
+           intermediate_axis, capsule_inertia, handedness, tunneling, friction_cone,
+           rollback_budget, instancing):
+    fn()
diff --git a/tools/gate/protected.lock.json b/tools/gate/protected.lock.json
new file mode 100644
index 0000000..7d9f4b3
--- /dev/null
+++ b/tools/gate/protected.lock.json
@@ -0,0 +1,17 @@
+{
+  "created": "2026-12-01T12:40:33-04:00",
+  "files": {
+    ".claude/settings.json": "dc7a776806a110e556d8cd6bfc4684a82b49878fb30db7de543101519dd25006",
+    ".gitattributes": "23302dd90b8bb74b44d365fafef8df20f809b61cb347023951ecf60a88a29651",
+    "CLAUDE.md": "5819ff5a5c86ba57f37b03698ea3651923c40aba14847d706598e43371f75b66",
+    "acceptance/README.md": "f2749b2ac9b874820b698356525343142d85655313274924f05d44633c323f94",
+    "docs/BRIEF.md": "f1adf336f8846cba993510bdd97c9acf154a4ba2912eb29d50c61c4c4d3c6258",
+    "docs/ROADMAP.md": "eed0d653a010140eb26eb167498dac387289dfb1bf4d1c8074e962172d614a70",
+    "tools/gate/core-clippy.toml": "afe8395c6e5265217c840293b7655581a426c582dd48c55d5c84aa2d98fdf10e",
+    "tools/gate/gate.json": "176fa953c4080161563e84e3a85ef7adcd0f8065e1a3da27c4f612464642c35d",
+    "tools/gate/gate.py": "01a8d4606a9db803849541282986468ffe0a220e1e325396dcbdf0403200e619",
+    "tools/gate/selftest.py": "02e3123aabef1962f3e60a1b8be3243fb9ec97d4afc7cb86efb3f7338d47f1a6",
+    "tools/guard/protect_files.py": "08fcceb7cd1bbeefdab37c6dd98adf2379771e659698029577d50850bbb387fa"
+  },
+  "tests": []
+}
````
