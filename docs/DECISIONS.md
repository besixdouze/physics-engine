# Decisions

Newest last. A decision is final only when "Approved" has a date.

## Template
### D-000: title
- Phase:
- Decision:
- Options considered:
- Why:
- Evidence:
- What would make us change it:
- Approved by user:

---

### D-001: Recommendation on the planned position: CHANGE
- Phase: 0
- Decision (proposed): **CHANGE.** In plain words:
  - **As a product that studios would adopt in place of what exists, the evidence says STOP.**
    The brief's requirement "a real reason to try it instead of what already exists" is
    **not met today**, and nothing found in Phase 0 shows how it will be met.
  - **The project can honestly continue as the other things the brief asks for:** a
    from-scratch engine you can explain, and a resume project. Neither depends on being unique.
  - **Its one candidate for public value is the network lab** (D-002, item 1). The lab measures
    any engine. It is a reason to use the lab, not a reason to choose this engine.

  What changes if you accept:
  1. Drop every claim of being first or unique on determinism, rollback, snapshots, replay,
     Unity bindings or co-op focus. Each exists today.
  2. Replace the position "co-op physics that is proven to behave under bad networks" with:
     **"A from-scratch co-op physics engine built in the open, and a public lab that measures
     how any engine, this one included, behaves for carrying, ropes and ragdolls under stated
     network conditions."**
  3. Run the tests that could end the "tool for developers" claim first, not last: the kill
     tests on other engines right after Phase 2, and a first small lab on an outside engine
     before this engine can run it (BRIEF_CHANGES.md BC-32, BC-33).
  4. Post the five questions at the end of this file and record the answers before Phase 1 is
     approved (BC-34).
  5. Keep README.md saying "learning and research engine" until a comparison is won or
     developers' answers show demand.
- Options considered:
  - **GO** as written. Rejected. BRIEF section 4 asks Phase 0 to say plainly if someone already
    offers the position. Photon Quantum sells synced co-op physics with ragdolls to Unity
    developers. Unity's own ECS stack has stateless, deterministic physics with predicted
    networking. Box3D covers the engine features and has Unity bindings. unified-box3d names
    co-op rollback as its purpose.
  - **STOP.** The right answer if adoption by studios were the only goal. Not recommended as the
    whole answer because two of the brief's goals, a from-scratch engine you can explain and a
    resume project, are untouched by the evidence.
  - **CHANGE to building the toolkit and the lab on Box3D or Rapier, with no engine of our own.**
    The fastest way to help developers, and what the product evidence points at. It conflicts
    with the [REQ] "from scratch". This is your decision to make, not mine. Point 3 above is the
    middle path: the lab starts on an outside engine anyway.
- Why:
  - Of the 24 sourced problems, 12 belong mainly to netcode, game code or integration, 3 are
    mixed, and 9 are engine-only. For at least 5 of those 9 an existing engine already has an
    answer (P09 to P12 and P20; PROBLEMS.md summary, COMPARISON.md section 3).
  - Two of the three candidate differentiators rest on things other engines already expose as
    ordinary APIs (D-002).
  - What I could not find is measured evidence: re-runnable numbers for several 3D engines in
    co-op scenarios under bad networks. Three searches aimed at it found neighbors but not that
    combination (COMPARISON.md section 5a). The gap is narrow, and it is not about the engine.
  - The model game shipped on Unity with simple netcode (PROBLEMS.md P01). Demand for a
    replacement physics engine in co-op games is unproven. It is not disproven either: a few
    Unity developers say they have outgrown built-in physics (P21).
- Evidence: `docs/research/PROBLEMS.md`, `docs/research/COMPARISON.md`, `docs/research/RESEARCH.md`
  sections 9 and 11, and the fresh-context review summarized in `docs/phases/phase-00/NOTES.md`.
- What would make us change it:
  - To **STOP as a tool for others** (it could go on as a private learning project): the kill
    tests show outside engines pass tests 2 and 3, **and** developers' answers show no wish to
    replace or bypass built-in physics.
  - To **the option of building on an existing engine**: you decide "from scratch" matters less
    than helping developers soon.
  - To **GO with a product claim**: this engine wins a pre-registered comparison in the lab, or
    developers' answers show real demand.
  - Recheck when the lab work starts: whether a public network lab for physics exists by then.
- Approved by user: pending

### D-002: At most three candidate differentiators, each with a test and a disproof
- Phase: 0
- Decision (proposed): the three candidates below, with their status after a desk check of
  other engines' public APIs. **One stands, one is weakened, one is expected to fall.** None is
  a claim until its test passes. Numbers marked [PROPOSED] are starting values to fix in Phase 1
  before any test is run, so they cannot be tuned afterwards.

**1. Re-runnable evidence under bad networks (the network lab). Status: stands, narrowly, and it
is about the lab, not the engine.**
- Claim to earn: "One command reproduces the numbers for two-player carry, rope and ragdoll at
  stated latency, jitter and loss, for this engine and for at least one outside engine."
- Two kinds of output, kept apart:
  - Deterministic results, which must be identical on every run of the same command: median and
    95th-percentile correction distance in meters, corrections per second, re-simulated tick
    counts, snapshot size in bytes.
  - Timings, which cannot repeat exactly: step time, save and restore time, re-simulation time
    per frame. Reported as the median of a stated number of runs, with the machine.
- What it can isolate. In a rollback setup with a deterministic engine, corrections come from
  wrong input guesses, so correction size measures the lab's netcode model, not the engine; the
  engine's numbers there are timings and snapshot size. In a host-authoritative setup,
  correction size does depend on how the engine reacts to applied states.
- Primary comparison, fixed in advance [PROPOSED]: host-authoritative two-player carry at 100 ms
  latency, 20 ms jitter and 2% loss, compared on 95th-percentile correction distance; and the
  time to re-simulate 8 ticks of the same scene.
- Disproved if: (a) an equivalent public, re-runnable lab already exists when the lab work
  starts (run a real search then and log the queries); or (b) on the primary comparison an
  outside engine is equal or better within a 10% margin [PROPOSED]. In case (b) the lab is
  still worth publishing, and the README must say that it shows no advantage for this engine.
- Known neighbors (COMPARISON.md section 5a): Colyseus ships an interactive netcode playground
  with latency sliders (closed source, one framework, no published measurements);
  netcode-workbench is an open netcode debugging console with simulated latency and loss (2D,
  dormant since 2021); Physics Arena compares engines' speed from one command. So the idea is
  not new. The part not found is the combination: measured numbers, several 3D engines, co-op
  scenarios.

**2. An awake stack stays put when the network gives it rounded states. Status: weakened.**
- Desk check: "set state without waking the body" is an ordinary call in Rapier and Jolt, and
  Box3D can set a body's sleep state directly. So the first version of this candidate (a
  sleeping stack is not disturbed) is no differentiator at all. What might remain is narrower.
- Claim to earn: "A settled stack that is awake does not pop, creep or gain speed when every
  body is repeatedly set to its own state rounded to network precision."
- Measurable test (G14.4, redefined): stacks of 10 and 20 boxes of 0.5 m, sleeping **disabled**,
  settled for 300 ticks at 60 Hz. Then for 600 ticks, every K ticks (K = 1 and K = 6), each
  body's position, rotation and velocities are replaced by its own values rounded to a wire
  precision of 1 mm, 0.001 in each quaternion component (then normalized) and 1 mm/s
  [PROPOSED]. Pass: every body stays within 2 mm of where an uncorrected run of the same engine
  has it (rounding alone accounts for up to 0.87 mm), the worst error in the last 100 ticks is
  no larger than in the first 100, and no body exceeds 0.05 m/s [PROPOSED].
- Disproved if: an outside engine passes the same procedure through its public API. On the
  evidence so far I expect parity. The problem is documented only for 2018 PhysX
  (PROBLEMS.md P06).

**3. Multi-player carry with stated limits. Status: expected to fall as an engine feature.**
- Desk check: force-limited motor joints exist in every engine compared, and "same result at
  any frame rate" is a property of a fixed step in the host code, not of the solver. So as an
  engine capability this is very likely already matched. What can remain is a packaged, tested
  toolkit feature with documented limits, which I did not find elsewhere.
- Claim to earn (as a toolkit feature): "1 to 4 players can carry, pull against each other and
  throw one object, with these measured limits."
- Measurable test (G13.1 to G13.3) [numbers PROPOSED]: the same per-tick inputs give the same
  state hash at 30, 60, 144 and irregular host frame rates; the measured grab force never
  exceeds the configured maximum by more than 1%; after all grab targets stop moving, the
  object's kinetic energy falls below 1% of its peak within 120 ticks and stays there for 600
  ticks, with grabbers cooperating and opposing; a held 0.5 m box pressed into a wall at
  maximum grab force overlaps it by at most 5 mm, measured by the independent checker.
- Disproved if: the same scenario built from an outside engine's standard joints and a fixed
  step passes the same checks. Then it is a sample, and the README must not present it as a
  reason to choose this engine. Evidence that the problem is real: three forum threads and one
  game's patch notes (PROBLEMS.md P02, P03, P04, P16), most of which are netcode or game-code
  problems.

- Rejected as differentiators because they exist elsewhere: cross-platform determinism,
  whole-state snapshots, hostile-snapshot validation, record and replay, big piles, CCD, debug
  drawing, "written in Rust" (COMPARISON.md section 3). They stay as requirements. One more row
  in that table was NOT FOUND elsewhere, a documented result when a capacity limit is full; it
  is too small to be a reason to choose an engine.
- Why these three: they are the rows where I found no existing offer, and each follows from
  sourced problems. After the desk check that is a thin basis, and D-001 says so.
- Evidence: COMPARISON.md section 3; PROBLEMS.md P02, P03, P04, P06, P14, P16, P17.
- What would make us change it: the kill tests in BC-32; a proper search at the start of the lab
  work; developers' answers that do not mention carrying or corrections at all.
- Approved by user: pending

### D-003: Machine, platforms and Unity version
- Phase: 0
- Decision: recorded from the answers you gave at the start of the Phase 0 session on
  2026-12-01.
  - Development and benchmark machine: this PC (AMD Ryzen 5 5600X, 6 cores and 12 threads; 32 GB
    RAM; NVIDIA RTX 3070 Ti; Windows 11 Home 64-bit).
  - Unity target: 6000.3 (6000.3.9f1 is installed; 6000.2.7f2 is also installed, not targeted).
  - Shipped, tested binaries: Windows x64 first. Linux x64 and Steam Deck stay in CI (build and
    matching-results check) and are promoted to tested builds when you have a Linux machine or a
    Deck. macOS is not a shipped target; its CI check stays.
  - Unreal 5.8 is installed but untested. No work is planned around Unreal before 1.0.
  - Phases are scoped by their gates, not by hours per week.
- Options considered: targeting Unity 6000.2 or both versions; shipping Linux or macOS builds
  from the start.
- Why: your choice.
- Evidence: detected with system queries at the start of the run; folder listing of the Unity
  Hub editor directory.
- What would make us change it: the Unity backend spike needing 6000.6.3f1 or newer
  (BRIEF_CHANGES.md BC-21); getting a Linux machine.
- Approved by user: your answers were given on 2026-12-01; this written record of them is
  pending your confirmation.

---

## Questions to post to developers of co-op games

Short and neutral. They do not mention this project or suggest an answer.

1. Which engine and networking library does your co-op game use, and how many players are in a
   session?
2. What was the last physics-related problem that cost you more than a day? What was the cause
   in the end?
3. Which machine simulates your physics objects (host, each object's owner, every player), and
   why did you choose that?
4. Have you ever considered replacing or bypassing your engine's built-in physics? What made you
   do it, or what stopped you?
5. If a physics library claimed to work well for co-op, what would you need to see before you
   tried it?

How to read the answers: question 4 bears on D-001 (is there any wish to replace built-in
physics). Questions 2 and 3 show whether the problems are engine problems. Question 5 tests
candidate 1 in D-002.
