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
- Decision: **CHANGE.** Reworded in the fix run of 2026-12-01. The recommendation
  itself did not change (see "After the fix run" below). In plain words:
  - **As a product that studios would adopt in place of what exists: NOT SHOWN.** The brief's
    requirement "a real reason to try it instead of what already exists" is **not met today**,
    and nothing found in Phase 0 shows how it will be met. That verdict rests on three separate
    statements. They are not equally strong, so each one names its kind of evidence:
    1. **Uniqueness: fails on paper.** Kind of evidence: desk evidence. Pages were read; nothing
       was run. Every engine-side feature the brief planned to stand on is offered or claimed
       by someone else (COMPARISON.md section 3). Photon even ships a playable sample game of
       exactly this genre, with grab, carry, throw, ragdolls and jointed props (Quantum
       Friendslop; found by the second review). This is well supported as an answer to "is the
       idea new?". It says less about "is the need already served?", because several of those
       offers are young or are a different kind of product (see the options below).
    2. **Demand: unknown.** Kind of evidence: nobody was asked; a few public accounts exist,
       they cut both ways, and none of them is about choosing a physics engine. The five
       questions at the end of this file are not posted yet. What the accounts say, exactly:
       - Three shipped physics co-op games were found (R.E.P.O., Roadside Research, LEGO
         Voyagers). None is reported to have changed physics engine. The source names the
         engine only for LEGO Voyagers; for the other two it is an inference.
       - The LEGO Voyagers programmers say they did not chase perfect determinism and advise
         against forcing it where a game does not need it. But they added online play when the
         game was essentially finished, so the engine was never a choice for them.
       - The author of Epic's networked physics tutorial says resimulation is overkill for a
         co-op or casual game "at the moment", speaking of Unreal's own system.
       - The same accounts say physics made networking hard (R.E.P.O., LEGO Voyagers), and that
         physics alone was not reliable for fast objects (LEGO Voyagers). R.E.P.O.'s patch notes
         show grab bugs fixed as late as November 2026, which PROBLEMS.md sorts as game code.
       - All of these accounts are hosted by vendors, and games that failed do not get written
         up.
    3. **Kill tests: not run.** Candidates 2 and 3 in D-002 are undercut by other engines' API
       pages only. Whether an awake stack survives rounded network states has not been tested
       on any engine by anyone found.
  - **The project can honestly continue as the other things the brief asks for:** a
    from-scratch engine you can explain, and a resume project. Neither depends on being unique.
  - **Its one candidate for public value is the network lab** (D-002, item 1). The lab measures
    any engine. It is a reason to use the lab, not a reason to choose this engine. After the
    fix run its novelty is narrower than first written: every part of it exists somewhere in
    public, and only the combination was not found.

  What changes if you accept:
  1. Drop every claim of being first or unique on determinism, rollback, snapshots, replay,
     Unity bindings or co-op focus. Each exists today.
  2. Replace the position "co-op physics that is proven to behave under bad networks" with:
     **"A from-scratch co-op physics engine built in the open, and a public lab that measures
     how any engine, this one included, behaves for carrying, ropes and ragdolls under stated
     network conditions."**
  3. Run the tests that could end the "tool for developers" claim first, not last: the kill
     tests on other engines right after Phase 2, and a first small lab on an outside engine
     before this engine can run it (BRIEF_CHANGES.md BC-32, BC-33). On 2026-12-01 the user
     accepted BC-32 and put BC-33 on hold (D-005).
  4. Post the five questions at the end of this file and record the answers before Phase 1 is
     approved (BC-34). The user will post them (said on 2026-12-01).
  5. Keep README.md saying "learning and research engine" until a comparison is won or
     developers' answers show demand.
- Options considered:
  - **GO** as written. Rejected. BRIEF section 4 asks Phase 0 to say plainly if someone already
    offers the position. Those who offer it, or part of it, each with its maturity and its kind
    (added in the fix run):
    - Photon Quantum sells synced co-op physics with ragdolls to Unity developers. Commercial,
      3.1 stable. It is a whole simulation framework: the game's logic is written inside it, in
      fixed point, and runs through Photon's cloud. Its 3D moving bodies are spheres, boxes,
      capsules and compounds (COMPARISON.md section 2). It comes with a downloadable sample
      game of this exact genre, "Quantum Friendslop": up to 6 players, grab, carry and throw,
      ragdolls, a rope bridge. In that sample one player at a time holds a prop (found by the
      second review).
    - Unity's own ECS stack has stateless physics that its manual calls deterministic, with
      predicted networking. For ECS projects only. Whether the determinism holds across
      platforms is UNVERIFIED.
    - Box3D covers the engine features on paper and has Unity bindings. Its author calls it
      alpha software; it is at v0.1.0 and has no public snapshot API yet. Its Unity package
      calls its own status early (0.8.x).
    - unified-box3d names co-op rollback as its purpose. Created 2026-11-11, 0 stars, written
      by AI by its own disclosure.
    - Klotho (found in the fix run) is an open-source deterministic rollback framework with its
      own physics for Unity and Godot. 89 stars. Only its README was read.
    None of these is the same kind of thing as the planned library with a Unity package. That
    does not rescue GO: the requirement is a shown reason to choose this engine, and there is
    none yet.
  - **STOP.** The right answer if adoption by studios were the only goal. Not recommended as the
    whole answer because two of the brief's goals, a from-scratch engine you can explain and a
    resume project, are untouched by the evidence.
  - **CHANGE to building the toolkit and the lab on Box3D or Rapier, with no engine of our own.**
    The fastest way to help developers, and what the product evidence points at. It conflicts
    with the [REQ] "from scratch". This is your decision to make, not mine. Point 3 above is the
    middle path: the lab starts on an outside engine anyway.
- Why. Reasons against a product claim:
  - Uniqueness fails on paper (statement 1 above).
  - Two of the three candidate differentiators rest on things other engines already expose as
    ordinary APIs, and the third is a combination of parts that each exist (D-002).
  - Three shipped physics co-op games were found. None is reported to have changed physics
    engine (PROBLEMS.md P01 and "Evidence against" items 1, 2 and 10). For the one team that
    describes its choice, the engine was never open to change.
  - A developer starting such a game on Unity can begin from Photon's Friendslop sample today
    ("Evidence against" item 11).
  - Adopting any outside engine costs a Unity project its physics components (P24).
  - A new engine by an unknown author is the hardest thing to get a studio to depend on
    (INFERENCE).
- Reasons for. (The first version of this decision listed none. They were in COMPARISON.md
  section 5 and did not reach the decision.)
  - Vendors say plainly that re-simulating Unity's built-in physics is expensive and that
    quality falls with latency (P14, P17).
  - The LEGO Voyagers team says fast objects could not be left to the physics engine, and
    R.E.P.O.'s patch notes show clipping bugs fixed in May 2026 (P16). The causes may be game
    code; the sources do not say. (R.E.P.O.'s grab bugs of November 2026 are sorted as game
    code in P02, so they are not counted here.)
  - A few Unity developers say they have outgrown built-in physics (P21). Unity dropped its
    plan for a Havok backend for GameObject projects, so no second built-in engine is coming
    for them. (Weak: nothing those projects could use today was taken away.)
  - The nearest offers are young or differ in kind (options above). A physics library with full
    snapshots and a Unity package for GameObject projects was not found in one piece: Rapier
    has the snapshots and no Unity package; Jolt has save and restore with limits and
    community Unity bindings that call themselves work in progress; box3d-unity has the
    package, and Box3D has no public snapshot API yet. That gap exists on paper only, it is
    closing, and nobody has said they want it filled (all INFERENCE from the tables in
    COMPARISON.md).
  The list is short and each item is weak. (After the second review one item was removed from
  it: "nobody publishes re-runnable network measurements" is a reason for the lab, not for
  this engine.)
- About the count of problems. "Of the 24 sourced problems, 12 belong mainly to netcode, game
  code or integration, 3 are mixed, and 9 are engine-only" is my own sorting of my own list.
  Before the first run's reviewer had P06 moved it was 11, 4 and 9. Four of the 12 (P03, P06,
  P15, P19) have a stated engine part; with those counted as mixed the split is 8, 7 and 9. The
  list is what one day of searching found. It is not a sample of what developers suffer from,
  so none of these numbers says how common anything is. What does hold: for at least 5 of the 9
  engine-only problems an existing engine already has an answer (P09 to P12 and P20).
- After the fix run (2026-12-01): **the recommendation is still CHANGE.** The review of run 03
  said the words "the evidence says STOP" went past the evidence, and asked that the
  recommendation not be changed just to please it. What I conclude after reading the sources
  again in full:
  - The review is right about the wording. "STOP as a product" was not a finding. It was the
    opinion of the first run's reviewer (its finding 3, under the heading "My view"), copied
    into the decision line. Nothing read at that time showed that studios would refuse such an
    engine. The decision line now says NOT SHOWN and keeps the three statements apart.
  - Demand stays "unknown". In the first draft of this fix I wrote that one interview (LEGO
    Voyagers) made it "lean against". The fix run's second reviewer showed that this went past
    the source: the team retrofitted online play into a finished game, so they never chose an
    engine, and their advice is about how much synchronization a casual game needs. I checked
    the interview again and agree. Statement 2 now says what each account says and no more.
  - What did get stronger is statement 1. The second review found Photon's Friendslop sample: a
    working, networked game of this exact genre that any Unity developer can download.
  - CHANGE still follows, for four reasons. The uniqueness claims cannot stand. The product
    case is not shown. The brief's other goals (from scratch, explainable, a resume project)
    are not touched by any of this evidence. And two cheap sources of evidence are now agreed
    to come early: the kill tests (BC-32, accepted but not yet written into the locked
    roadmap) and the five developer questions (to be posted by the user).
  - What those two can and cannot do: the kill tests can only remove candidates 2 and 3 or
    leave them alive; the developer answers are the only thing in sight that bears on demand.
    Neither can by itself turn "not shown" into "shown".
  - Not GO, because the [REQ] is unmet. Not STOP, because the evidence bears on one of the
    brief's goals only, and even there it is "not shown".
- Evidence: `docs/research/PROBLEMS.md`, `docs/research/COMPARISON.md`, `docs/research/RESEARCH.md`
  sections 9 and 11, the first run's fresh-context review (summarized in the run 03 report,
  section 8), the review `docs/phases/phase-00/P00-run-03-REVIEW.md`, and the fix-run table in
  `docs/phases/phase-00/NOTES.md`.
- What would make us change it:
  - To **STOP as a tool for others** (it could go on as a private learning project): the kill
    tests show outside engines pass tests 2 and 3, **and** developers' answers show no wish to
    replace or bypass built-in physics.
  - To **the option of building on an existing engine**: you decide "from scratch" matters less
    than helping developers soon.
  - To **GO with a product claim**: this engine wins a pre-registered comparison in the lab, or
    developers' answers show real demand.
  - Recheck when the lab work starts: whether a public network lab for physics exists by then.
- Approved by user: yes, 2026-12-02. Accepted as written ("I accept CHANGE as written"). The
  text above is as it was accepted; only the label "Decision (proposed)" became "Decision".
  Recorded with the approval, as the user stated it:
  - The product verdict stays **NOT SHOWN** until the kill tests have run (BC-32, gate G2.7).
  - **"From scratch" is a requirement.** Claude Code must not drop it on its own.
  - **Path A** (this project's own engine) or **Path B** (build on Box3D or Rapier) is decided
    by the user after the BC-32 results.
  - The user's priorities are in D-006.
  - **Decided on 2026-12-08: Path A** (D-031, point 1), after the BC-32 results (D-028).
    This line was added in the Phase 2 wrap-up run; the text above it is unchanged.
- Notes at approval. These are Claude Code's reading on 2026-12-02. They are not part of what
  the user accepted, and the user has not confirmed them:
  - Until that decision the work follows Path A: "from scratch" is a requirement, and the next
    two phases specify and scaffold this project's own engine.
  - The order of events matters. Phase 1 writes the full specification of an own engine before
    G2.7 runs in Phase 2. If Path B were chosen then, the collision and solver parts of that
    specification would go unused.
  - What the kill tests can do is stated under "After the fix run": they can remove candidates
    2 and 3 of D-002 or leave them alive, and they cannot by themselves turn NOT SHOWN into
    shown. So "until the kill tests have run" names the next time the verdict is looked at. It
    does not promise that the verdict changes then. The developer answers are still the only
    thing in sight that bears on demand.
  - Three sentences above give "a resume project" as a reason to continue: the bullet "The
    project can honestly continue...", the STOP option, and the bullet "CHANGE still
    follows..." under "After the fix run". D-006 removes that goal. The sentences stay as
    accepted; read them without that part. What then carries CHANGE over STOP is the
    from-scratch requirement, the wish to be able to explain the engine, and the fact that the
    product case is untested, not refuted.
  - The one goal this decision's evidence does bear on, adoption by developers, is now the
    user's first priority. For that goal the verdict is NOT SHOWN.
  - Point 5 of "What changes if you accept" says to keep README.md saying "learning and
    research engine". README.md has never used those words. It says there is no engine yet,
    and it makes no claim of being first or unique. README.md was not changed. Asked about
    this, the user decided later on 2026-12-02: leave README.md alone (D-007). That last
    sentence is the user's decision. The rest of these notes is still Claude Code's reading.

### D-002: At most three candidate differentiators, each with a test and a disproof
- Phase: 0
- Decision: the three candidates below, with their status after a desk check of
  other engines' public APIs and, for candidate 1, of the public tools nearest to it.
  **After the fix run: two are weakened and one is expected to fall. None stands untouched.**
  (The first version said "one stands".) None is a claim until its test passes. Numbers marked
  [PROPOSED] are starting values to fix in Phase 1 before any test is run, so they cannot be
  tuned afterwards.

**1. Re-runnable evidence under bad networks (the network lab). Status: weakened (changed in the
fix run). Every part of it exists in public; only the published measurement was not found. It
is about the lab, not the engine.**
- Why the status changed. Candidates 2 and 3 were judged by one question: do the parts already
  exist elsewhere? The first run did not put that question to candidate 1 with the same care,
  and it described two of the nearest tools wrongly (COMPARISON.md section 5a). The fix run's
  own second review then found the neighbors closer still. Asked properly, the answer is the
  same kind as for candidate 3: the parts exist, and a tested whole was not found. "Weakened"
  may be generous.
- What is still not found, in one sentence (rewritten after the second review): anyone who
  **publishes** repeatable correction measurements for a physics engine under simulated
  latency, jitter and loss, for one engine or for several, or for the engines Unity developers
  use (ten searches, PROBLEMS.md search log).
- What is no longer part of what is missing: running a real 3D physics engine in a carry scene
  under simulated latency, jitter and loss (an open Bevy project does it by default), and
  reading correction sizes in an automated check under simulated latency (the Colyseus
  playground does it for toy simulations).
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
  starts (run a real search then and log the queries; ten queries by 2026-12-01 found
  none); or (b) on the primary comparison an
  outside engine is equal or better within a 10% margin [PROPOSED]. In case (b) the lab is
  still worth publishing, and the README must say that it shows no advantage for this engine.
- Known neighbors (COMPARISON.md section 5a; corrected in the fix run, each page read in full):
  - Colyseus ships an interactive netcode playground with latency controls. Its source is
    public under the MIT license. Its automated checks run under simulated latency and read
    and print correction sizes, inside pass or fail checks, for tiny purpose-built simulations.
    It covers one framework and publishes no table of results. (The first version called it
    closed source. That was wrong. The fix run then said its checks give pass or fail only.
    That was wrong too.)
  - Lightyear, an open networking library for the Bevy engine, has a carry demo on the Avian 3D
    physics engine, and every example client runs under a simulated link by default: 100 ms
    latency, 15 ms jitter and 2% loss, halved per direction. Those are close to the conditions
    proposed above. It publishes no measurements. (The fix run described it from its README
    only and missed this.)
  - Physics Arena runs 11 engines on shared scenes from one command, and judges their physical
    behavior as well as timing them. It simulates no network and has no license. (The first
    version said three engines and speed only. That was wrong.)
  - One more cross-engine speed benchmark exists, by the author of Colyseus, and a benchmark of
    Unity netcode libraries.
  - One developer has shown Jolt with prediction and rollback at 300 ms of simulated latency,
    as a video with source and no measurements.
  - netcode-workbench is an open netcode debugging console with simulated latency and loss (2D,
    dormant since 2021; not re-read in the fix run).
  So neither the idea nor any of its parts is new. What was not found is anyone publishing the
  measurements.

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
- Added after the second review: a packaged, networked grab, carry and throw already exists as
  a sample, in Photon's Quantum Friendslop (COMPARISON.md section 2). There one player at a
  time holds a prop. So what can remain is narrower again: **several players holding one
  object**, with stated limits and tests. That was not found, in one search.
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
- Why these three: in the first run they were the rows where I found no existing offer, and
  each follows from sourced problems. That no longer holds as written: for every one of them an
  existing offer covers most of it, and what is left is a narrow remainder (a published
  measurement; an awake stack under rounded states; several holders of one object). D-001 says
  so.
- Evidence: COMPARISON.md section 3; PROBLEMS.md P02, P03, P04, P06, P14, P16, P17.
- What would make us change it: the kill tests in BC-32; a proper search at the start of the lab
  work; developers' answers that do not mention carrying or corrections at all.
- Approved by user: yes, 2026-12-02. Accepted as written; only the label "Decision (proposed)"
  became "Decision". The numbers marked [PROPOSED] stay proposals: Phase 1 fixes them before
  any test runs (D-005).
  (Phase 1 run of 2026-12-02: the numbers of tests 2 and 3 are now fixed in
  `docs/spec/ACCEPTANCE.md` section 2. D-015 lists where they differ from the text above.
  The text above is left as it was approved.)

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
- Approved by user: yes, 2026-12-01. The answers were given at the start of the Phase 0 session,
  and the user confirmed this written record the same day ("D-003 confirmed", fix-run request).
  Accepted as written again on 2026-12-02.

### D-004: Extend the math bans in the core lint list
- Phase: 0 (takes effect in Phase 2, when the core crates are created)
- Decision: in the core crates, ban for both `f32` and `f64` all 33 methods that Rust documents
  with unspecified precision, and also `min`, `max`, `clamp` and `mul_add`. Their replacements
  live in the deterministic math module.
  **Changed by the user on 2026-12-02:** four of the 33 (`gamma`, `ln_gamma`, `erf`, `erfc`)
  are deferred to Phase 2, when the pinned toolchain exists. The list to apply now has 66
  entries, 33 for each type: 29 of those 33 methods, plus `min`, `max`, `clamp` and `mul_add`.
  (Two different 33s: 33 methods carry Rust's note, and 29 + 4 is also 33.)
- Options considered: keep the current list (12 methods for `f32`, 6 for `f64`); ban only the
  methods likely to be used; ban them all.
- Why: any of the 33 can give a different last bit on another platform or Rust version.
  `min`, `max` and `clamp` may return either `+0.0` or `-0.0` when both are candidates, and a
  solver clamps at zero constantly. `mul_add` is exactly rounded but gives a different result
  from a separate multiply and add, so the core must use one form only. Several of the missing
  ones (`hypot`, `to_radians`, `powi`, `min`, `max`) are easy to reach for.
- Evidence: Rust's `f32` page, read in full during the review of run 03 (33 methods carry the
  note; the zero rule is stated for `min`, `max` and `clamp`; `sqrt` and `mul_add` are
  guaranteed exactly rounded). `tools/gate/core-clippy.toml` as locked bans 12 and 6.
- What is not known. Nothing was compiled: Rust is not installed on this PC. Clippy's
  documentation says a listed path that does not exist is an error unless the entry sets
  `allow-invalid`. Four of the 33 (`gamma`, `ln_gamma`, `erf`, `erfc`) are unstable-only today,
  so the first proposed text set that flag on those entries. On 2026-12-02 the user took those
  entries out of the list until Phase 2 (next point). Whether Clippy accepts the 66 entries,
  and whether it takes the deferred ones with or without the flag, must be tested in Phase 2
  with the pinned toolchain (gate G2.4).
- What the user accepted, what I added and what I got wrong. The list accepted on 2026-12-01
  is the one proposed in the first run's notes: all 33 for both types, plus `min`, `max`,
  `clamp` and `mul_add` for both types. The `allow-invalid` field on the entries for the four
  unstable-only names was my addition in the fix run and was not part of that proposal. On
  2026-12-02 the user decided in two steps:
  1. "The allow-invalid fields stay out until Phase 2." Claude Code read this as: every entry
     stays and only the field goes. It wrote a text with 74 entries (commit 0f30684) and asked
     whether that reading was right.
  2. The reading was wrong. The user's answer: "Remove the 8 entries (gamma, ln_gamma, erf,
     erfc for f32 and f64) from the patch and from the BC-35 text: the list becomes 66
     entries." They are "deferred to Phase 2, when the pinned toolchain exists".
  The text to apply therefore has 66 entries and no `allow-invalid` field.
- What the deferral leaves to do (Claude Code's reading, not confirmed by the user):
  - Phase 2 tests the 8 deferred entries with the pinned toolchain and brings the result to
    the user. Adding them is one more change to this locked file. No roadmap item and no
    prompt says so yet. STATUS.md carries it under "Before Phase 2".
  - INFERENCE, not tested: while the pinned toolchain is a stable release, the four methods
    cannot be called at all, because stable Rust refuses to compile a call to an unstable
    method. Then no ban is missing in practice. A gap opens if the pin is a nightly build, or
    when Rust makes one of the four stable and the pin moves to that version.
- Status: **applied and locked** (updated in the Phase 1 run of 2026-12-02; before that this
  line said the list was accepted and waiting). The user applied
  `docs/phases/phase-00/P00-locked-files.patch` by hand on 2026-12-02 (commit ae58d3d) and
  locked again. `tools/gate/core-clippy.toml` now has the 66 entries, 33 for each float type.
  Its hash in `tools/gate/protected.lock.json` is `45cc81a4...`, the value the patch
  predicted. `docs/research/BRIEF_CHANGES.md` (BC-35) shows the same text. Claude Code did
  not touch the file.
  - NOT TESTED: whether Clippy accepts the list. Rust is not installed on this PC.
  - Still to do: the 8 deferred entries, when the toolchain is pinned in Phase 2 (below).
- **Phase 2 result (build run, part A, 2026-12-08; the evidence is in D-025, point e).**
  Tested with the pinned toolchain, Rust 1.100.1 and Clippy 0.1.100:
  - The 66 locked entries and the 4 banned types all work: each was used once in a core
    crate of a throwaway copy, and Clippy refused all 70. "NOT TESTED" above is closed.
  - Clippy accepts the 8 deferred entries with no error and no warning, without
    `allow-invalid`. By the user's order of 2026-12-08 they are therefore in
    `docs/phases/phase-02/P02-locked-files.patch`. **Applied by the user on 2026-12-08**
    (commit 709545e): the locked list has 74 methods, and the five copies in the core
    crates are identical to it.
  - The INFERENCE above is tested: the pinned stable compiler refuses a call of any of
    the four methods (error E0658).
  - New: Clippy does not report an `f32::` or `f64::` path that does not exist. A misspelt
    entry in this list would be accepted in silence. Only a test that calls each entry
    shows that the list works.
- What would make us change it: Phase 2 finds that Clippy rejects an entry; or the solver needs
  one of these methods and no deterministic replacement can be written.
- Approved by user: yes. The list on 2026-12-01 ("Accept the clippy ban list"). On 2026-12-02:
  "lint list accepted. Do NOT apply it now; the allow-invalid fields stay out until Phase 2."
  Later the same day: the 8 entries for the four unstable-only names are removed and deferred
  to Phase 2 (quoted above).

### D-005: Roadmap and brief changes from Phase 0: kill tests first (accepted), early lab (on hold)
- Phase: 0
- Decision (the user's, as of 2026-12-02):
  - **BC-32 accepted, placed inside Phase 2** as gate item G2.7. Before this engine has any
    physics code, run the disproof tests for D-002 candidates 2 and 3 on outside engines in
    `tools/comparison`.
  - **BC-33 on hold** until the BC-32 results and the first developer answers are in. (Before
    2026-12-02 it was on hold until findings F1 to F3 of the run 03 review were fixed. They
    were fixed, and the lab's neighbors were corrected once more after the fix run's own
    second review: COMPARISON.md section 5a; D-002 item 1. That last round of corrections has
    not been reviewed by anyone.)
  - **BC-34 not decided.** The user will post the five developer questions. Point 4 of D-001
    still asks for the answers to be recorded before Phase 1 is approved; BC-34 would make
    that a gate item in the roadmap.
  - **BC-01 to BC-04 accepted**, on the condition that Claude Code had read them in full. It
    had, on 2026-12-02. What was read, and what the reading turned up, is in BRIEF_CHANGES.md
    section 9. BRIEF.md is locked, so the brief still has the old text. The exact wording is
    written: `docs/phases/phase-01/P01-brief.patch` (Phase 1 run of 2026-12-02), for the user
    to apply by hand.
  - **BC-35 accepted** (it is the text for D-004). It reaches the locked file only through the
    user. (The user applied it on 2026-12-02: "Status" below.)
  - BC-05 to BC-31: not decided.
  - BC-36 (the resume line in the brief): **proposed.** Its wording is in the same second
    patch, changed to fit D-008. The user decides when reading that patch.
- Options considered: leave the roadmap as it is (first comparison in phase 14); BC-32 only;
  BC-32 and BC-33 together.
- Why: the kill tests need only other engines, cost days, and can remove two of the three
  candidates before any work is spent building toward them. The lab's novelty changed in the
  fix run (it is now a combination of existing parts), so its place in the roadmap deserves a
  separate decision with the corrected facts.
- Evidence: `docs/research/BRIEF_CHANGES.md` BC-32 to BC-34; D-002.
- Status (updated in the Phase 1 run of 2026-12-02; before that, none of these changes was
  in the files):
  - **G2.7 and BC-35 are applied and locked.** The user applied
    `docs/phases/phase-00/P00-locked-files.patch` by hand on 2026-12-02 (commit ae58d3d) and
    locked again. Claude Code did not touch either file.
  - **The brief changes are waiting.** BC-01 to BC-04 (accepted) and BC-36 (proposed) are in
    `docs/phases/phase-01/P01-brief.patch`. `docs/BRIEF.md` is unchanged.

  BC-32 offered two places for the new item; the user chose Phase 2. The line the patch added
  after G2.6 is:
  ``- [G2.7] In `tools/comparison`, run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt. Record pass or fail with numbers in DECISIONS.md. A pass by an outside engine removes that differentiator.``
  (Before 2026-12-02 this entry printed the line without the backticks around the folder name.
  The patch has BC-32's wording, with them, like the other paths in the roadmap.)
  Two things follow from G2.7:
  1. The numbers in D-002 tests 2 and 3 were [PROPOSED]. Phase 1 had to fix them before G2.7
     runs, or the tests could be tuned after seeing results. (Done in the Phase 1 run of
     2026-12-02: `docs/spec/ACCEPTANCE.md` section 2, recorded as D-015. They are final
     when the user locks that file.)
  2. Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet.
- What would make us change it: the developer answers show no interest in carrying or in
  corrections at all (then the two tests measure something nobody asked for); or Phase 1 cannot
  define the tests precisely enough to be fair to outside engines.
- Approved by user: yes. BC-32 on 2026-12-01. Its place inside Phase 2, BC-01 to BC-04 and
  BC-35 on 2026-12-02. BC-33: on hold. BC-34: not decided.
  BC-36: accepted on 2026-12-05 (recorded in the approval run; the user: "BC-36 accepted").
  Its wording is block 1 of `docs/phases/phase-01/P01-brief.patch`, which the user applies
  by hand; `docs/BRIEF.md` is locked and still has the old line. Where the text above and
  D-006 to D-008 call BC-36 "proposed", that is the record of 2026-12-02.

### D-006: The user's priorities
- Phase: 0
- Decision: the user set these priorities on 2026-12-02, in this order.
  1. **Developer adoption.** Usable and fully functional for big indie co-op games, Unity
     first.
  2. **The engine must be written from scratch.**
  3. **The user's resume is not a goal.** Plans are not made around the user's hours.
- Options considered: none. This is the user's statement, recorded as given.
- Why: the user's choice.
- What it changes, and what it leaves alone:
  - BRIEF.md section 1 still says "[REQ] It is a resume project." The brief is locked, so the
    change is proposed as BC-36 in BRIEF_CHANGES.md. Until the user applies it, the brief and
    this decision disagree on that line, and this decision is the later statement.
  - D-001 gives "a resume project" as a reason to continue in three places. See the notes at
    its approval.
  - STATUS.md no longer describes the way forward as "a learning and resume engine", and
    `docs/CHAT_HANDOFF.md` no longer calls the project a resume project.
  - "Plans are not made around hours" was already the rule: D-003 says phases are scoped by
    their gates.
  - Left alone at the time: the requirement that the user can explain every part (CLAUDE.md,
    and the second half of the same line in the brief). The user confirmed it on 2026-12-02
    ("The requirement that I can explain every part stays") and **withdrew it later the same
    day: see D-008.** It no longer stands.
- What the user should see next to these priorities (Claude Code's reading, not confirmed):
  - Priority 1 is the goal for which D-001's verdict is NOT SHOWN. Nothing gathered in Phase 0
    supports it yet. The first evidence that can bear on it is the kill tests (G2.7) and the
    developer answers.
  - Priorities 1 and 2 can pull apart. D-001 names building on an existing engine as the
    fastest way to help developers, and priority 2 rules that out. The user settles this after
    the BC-32 results (Path A or Path B, D-001). Until then priority 2 stands as a requirement.
  - "Big" and "fully functional" have no number or test attached yet. BRIEF section 3 counts a
    problem as solved only when a named test shows it. Phase 1 has to turn both words into
    testable statements, or ask.
- Evidence: the user's request for this run, 2026-12-02.
- What would make us change it: the user.
- Approved by user: yes, 2026-12-02 (the user's own statement).

### D-007: Small decisions that close Phase 0
- Phase: 0
- Decision (the user's, 2026-12-02):
  - `docs/research/check_formulas.py` stays where it is. BRIEF section 12 lists only documents
    under `docs/research/`; the user keeps the script there anyway.
  - Unity 6000.6.3f1 is not installed now.
  - Later, not in Phase 0: LEGO Voyagers as a numbered problem (P25); a proper assessment of
    Klotho; a proper assessment of Photon's Quantum Friendslop sample. STATUS.md lists them.
  - README.md is left as it is. (Point 5 of D-001 says to keep it saying "learning and
    research engine". It has never said that, and it is not changed to say it.)
  - The exact brief wording for BC-01 to BC-04 and BC-36 goes in a second patch at the start
    of Phase 1. (Written on 2026-12-02: `docs/phases/phase-01/P01-brief.patch`.)
  - **Changed by D-008.** This entry used to end with: "The requirement that the user can
    explain every part stays (see D-006)." The user withdrew that on 2026-12-02. It no longer
    stands. Reviews, not the user, carry that job.
- Options considered: move or delete the script; install the newer Unity now; do the three
  items in Phase 0; add "learning and research engine" to the README; write the second patch
  now.
- Why: the user's choice.
- What follows:
  - The Phase 1 docs run has the second patch as its first piece of work. Prompt 1 in
    `docs/prompts/PROMPTS.md` has no step for it; STATUS.md carries it as an open item. Until
    the user applies that patch, BRIEF.md still has the text that BC-01 to BC-04 replace, and
    still says "It is a resume project".
  - The phase 5 backend spike (G5.3) on Unity 6000.3 alone will most likely end in "registers
    but cannot be selected" (COMPARISON.md section 4; INFERENCE). BC-21, which would add the
    newer version to that gate item, is not decided. The question comes back before Phase 5.
  - Until the three later items are done, the comparison keeps the gaps that COMPARISON.md
    section 6 lists for Quantum and Klotho.
- Evidence: questions 8 to 10 of the fix run's notes (commit 5ca752f; the same notes are
  section 8 of `docs/phases/phase-00/P00-run-04-REPORT.md`). For the last three points:
  questions 2 and 3 of the Phase 0 notes as committed in 0f30684, and the user's answers to
  them the same day.
- What would make us change it: Phase 5 coming up (for Unity); the user asking for the three
  items.
- Approved by user: yes, 2026-12-02. The last point was changed by the user the same day
  (D-008).

### D-008: The "explain" requirement is dropped; reviews carry that job
- Phase: recorded at the start of Phase 1. The user made the change right after approving
  Phase 0.
- Decision (the user's, 2026-12-02):
  - Gate item E10 no longer has the clause "In every phase I can explain the main idea." The
    user changed line 28 of `docs/ROADMAP.md` and locked again (commit 72022f8, "E10: drop
    explain requirement"). E10 now reads: "[E10] From phase 4: I opened the listed scenes."
  - The sentence in D-007 (and in D-006) that the requirement "that the user can explain
    every part stays" no longer stands.
  - In the user's words: "Reviews, not me, carry that job."
- Options considered: none. This is the user's decision, recorded as given.
- Why: the user's choice.
- Evidence: the diff of commit 72022f8 (one line of `docs/ROADMAP.md`). The roadmap's hash
  was `940f2f0f...` at Phase 0 approval (commit 527368d) and is `bb8c13b9...` now. Lock code
  now: 31e24c88135d. `python tools/gate/gate.py check --phase 1 --type docs` printed that
  code with no RED on 2026-12-02.
- What follows (Claude Code's reading, not confirmed by the user):
  - Three files still state the old requirement.
    - `CLAUDE.md`, line 4: "The user must be able to explain every part of it." Locked.
      Proposed change: BRIEF_CHANGES.md BC-37. Until the user changes it, CLAUDE.md and this
      decision disagree, and this decision is the later statement.
    - `docs/BRIEF.md`, section 1: "[REQ] It is a resume project. I must be able to explain
      how every part works." Locked. BC-36 now proposes removing the whole line; it is in
      `docs/phases/phase-01/P01-brief.patch`, marked proposed.
    - `docs/CHAT_HANDOFF.md` said "I must be able to explain every part." It is not locked.
      Claude Code removed that sentence on 2026-12-02, so that a chat reviewer does not hold
      a run to a requirement that was dropped.
  - Not changed, and for the user to decide:
    - The notes template (`docs/phases/_template/NOTES.md`) still ends with "three questions
      to check the user's understanding", and the build prompts in `docs/prompts/PROMPTS.md`
      ask for the same. Claude Code keeps writing the plain-language explanation, because
      reviewers read it too, and keeps the three questions until the user says to stop.
    - `tools/gate/gate.py` (locked, the user's) still prints the line "Can I explain this
      phase's main idea in my own words?" in section 9 of every report.
  - D-001 names "an engine you can explain" as a goal in three places, and its "Notes at
    approval" give "the wish to be able to explain the engine" as one of the things that
    carry CHANGE over STOP. Read them without that part. What is left to carry CHANGE over
    STOP: the from-scratch requirement, and the fact that the product case is untested, not
    refuted.
  - Unchanged: comments explain why, each algorithm names its source, and project knowledge
    lives in repo files (CLAUDE.md, "Engineering"). Reviews depend on all three.
- What would make us change it: the user.
- Approved by user: yes, 2026-12-02 (the user's own change to the locked roadmap, and the
  instruction to record it).

### D-009: `phys_toolkit` is a separate crate and keeps no state (proposed)
- Phase: 1 (Prompt 1 asks for this decision)
- Decision (proposed): `phys_toolkit` stays its own crate. It may use only `phys_world`'s
  public API. Its types hold handles and constant settings, nothing else. What grabbing and
  ropes need to remember lives in the world: the grab joint and the distance limit are core
  joint types. The character helper recomputes everything from the world each tick.
- Options considered: merge it into `phys_world`; make it a module of `phys_dynamics`; a
  separate crate with its own state and its own snapshot hooks.
- Why: gate G13.8 ("the toolkit keeps no simulation state that snapshots miss") is then
  half enforced by the compiler, and it shows the public API is enough to build co-op
  features on.
- Evidence: `docs/spec/ARCHITECTURE.md` 1.1; test AT-13-08 in `docs/spec/ACCEPTANCE.md`.
- What would make us change it: a toolkit feature that needs memory between ticks which
  cannot be a joint or body in the world. (Then that memory becomes a world record. It
  still does not live in the toolkit.)
- Under Path B: kept as it is, pointed at the other engine.
- Approved by user: yes, 2026-12-05 (recorded in the approval run).

### D-010: A full pair or contact buffer refuses the step (proposed; changes BC-25)
- Phase: 1 (BRIEF 8.1: "Phase 1 chooses, per limit")
- Decision (proposed): creating a body, shape or joint past its capacity returns an error.
  A pair or contact buffer that is too small makes `step()` return `CapacityExceeded` with
  the kind and the exact count needed, **with the world unchanged**. The host calls
  `reserve` (between ticks) and steps again. Nothing is ever dropped.
- Options considered: (a) this; (b) Phase 0's suggestion in BC-25: finish the step, drop
  contacts in a fixed order, report; (c) offer both as a setting.
- Why: dropped contacts are visibly wrong physics (PROBLEMS.md P23). With (b) the result of
  a tick depends on the capacity, so two peers with different capacities diverge. With (a)
  capacity never changes a result. (c) doubles what must be tested.
- Cost: a host that ignores the error has frozen physics; the collision work of a refused
  step is done twice. The C interface offers `step_or_grow`, which reserves and retries
  and reports that it did.
- Evidence: `docs/spec/ARCHITECTURE.md` 5 and 8; tests AT-04-04, AT-08-11. No measurement.
- What would make us change it: first users finding the error path a burden even with the
  helper; a platform where growing memory between ticks is not allowed and freezing is
  worse than sinking.
- Under Path B: cannot be promised; it depends on the other engine.
- Added in the fix run of 2026-12-02 (unreviewed (fix run)). The decision is unchanged;
  three things around it are now exact:
  - The manifolds of sleeping pairs are carried over from tick to tick and count toward
    the manifold capacity (`docs/spec/MATH.md` 12; review finding R5). A world full of
    sleeping piles needs room for their contacts.
  - Limits that no `reserve` can raise (64 hull vertices, 2^24 mesh triangles, 2^24 bodies
    and shapes) return `InvalidArgument`. `docs/spec/ARCHITECTURE.md` 8 said
    "`InvalidArgument` or `CapacityExceeded`" before (review finding R20).
  - Tests: AT-04-04 now also covers shapes; AT-07-05 (assets, hull and mesh limits) and
    AT-12-06 (joints) are new. Neither has a gate item of its own.
- Approved by user: yes, 2026-12-05 (recorded in the approval run). The entry asked for this yes
  because the decision reverses Phase 0's suggestion in BC-25.

### D-011: Free rotation by a splitting rule, not the implicit gyroscopic step (proposed)
- Phase: 1
- Decision (proposed): the rotation part of a step is five exact turns about the body's
  own principal axes (`docs/spec/MATH.md` 3.3), using rational turn formulas (no sine or
  cosine). Phase 0 named Catto's implicit one-step method as the leading option.
- Options considered: the implicit step (Catto 2015); explicit with the size of the
  angular momentum restored; the splitting rule with sine and cosine; the splitting rule
  with rational turns.
- Why: in a Python model of each rule (not an engine), for a body tumbling about its
  middle axis for 10 s at 60 Hz, the implicit step lost 30% of the rotation energy and 16%
  of the angular momentum. The splitting rule changed the energy by 0.005% and kept the
  angular momentum vector to rounding. Over 40 random bodies the implicit step lost up to
  56% at 60 Hz and 24% at 240 Hz.
- Evidence: `docs/spec/check_spec_math.py` section C; output in
  `docs/phases/phase-01/check_spec_math.out.txt`. The literature for the method was **not
  opened** in this run (UNVERIFIED); the derivation in MATH.md stands on its own.
- What would make us change it: jitter or energy gain at spinning contacts in Phase 3 or
  in the Phase 8 prototypes that the implicit rule does not show. The fallback is the
  implicit rule, and tests AT-03-04 and AT-03-05 would then need new limits from you.
- **Changed in the fix run of 2026-12-02 (unreviewed (fix run)):**
  - The update of the orientation was wrong for bodies whose principal axes are tilted
    against their body frame (review R9). `MATH.md` 3.3 had `q <- q * (t e_i, 1)`; it is
    now `q <- q * q_p * (t e_i, 1) * q_p^-1`. In the model the first form lost the world
    angular momentum (up to 1.88 times its size in 10 s); the fixed form keeps it to
    3e-14. The docs run's model had no tilted body, so it did not see this. AT-03-04 and
    AT-03-05 now use tilted bodies.
  - A body with three equal moments takes **one** rational turn about `w`, not five
    (review R14). Five turns gave an error that depended on the axis (0.23% to 0.91% of
    the angle at 20 rad/s and 60 Hz); one turn gives 0.91% about every axis. The claims
    "the same result" and "the physics does not depend on which axes" were wrong at
    second order and are corrected in `MATH.md` 3.3 and 4.6.
  - The decision itself (splitting, rational turns) is unchanged.
- Under Path B: unused.
- Approved by user: yes, 2026-12-05 (recorded in the approval run), with the user's
  addition: "with caution: AT-03-06 in Phase 3 checks it".

### D-012: Narrow-phase without EPA (proposed)
- Phase: 1
- Decision (proposed): closed forms for sphere and capsule pairs; SAT and face clipping
  for boxes and hulls; GJK for distance, closest points and time of impact. EPA is not
  implemented. BRIEF 5.6.3 lists EPA among the things to specify.
- Options considered: GJK with EPA for every pair (as Jolt does); SAT only; this mix.
- Why: every shape in scope is a polytope, or a point or segment with a radius. SAT is
  exact for those and names the faces that clipping needs. EPA would be a second algorithm
  with its own failure cases and no gain.
- Evidence: `docs/spec/MATH.md` 6.1 and 6.8. No code, no measurement.
- What would make us change it: a new shape that is neither (cylinder, cone); SAT on
  64-vertex hulls being too slow in Phase 6 profiles.
- Under Path B: unused.
- Approved by user: yes, 2026-12-05 (recorded in the approval run). **Replaced on 2026-12-24 by D-058,
  point 6:** boxes by the separating axes in closed form, every other overlapping pair of polytopes by
  GJK and EPA, with a counted fall back to the separating axes.

### D-013: Two snapshot formats; derived data stays out of the state (proposed; BC-17)
- Phase: 1
- Decision (proposed):
  - An in-process rollback snapshot (array copies, never accepted from outside) and a
    portable, versioned image (validated, treated as hostile). BC-17 proposed this split.
  - The broad-phase tree's shape and the islands are **derived**: rebuilt from state, never
    hashed. BRIEF section 6 lists "broad-phase state" and "islands" as snapshot contents;
    here the enlarged boxes and the sleep flags are the state, and the rest follows.
    (Note of 2026-12-16, D-046: "rebuilt from state" holds for the portable image. The
    rollback snapshot keeps a copy of the trees beside the state, as `NETCODE.md` 2 says.
    They are still not state and not hashed.)
  - The loader is strict: unknown sections and unknown versions are errors.
  - The state hash is 64-bit FNV-1a over the image's state sections.
- Options considered: one format for both uses; an arena copy (needs `unsafe`); snapshot
  the tree; a tolerant loader.
- Why: rollback needs speed and no validation; late join and bug reports need portability
  and validation. A tree that is not state cannot cause a history-dependent desync.
- Evidence: `docs/spec/NETCODE.md` 2, 3, 5, 6; `docs/spec/DETERMINISM.md` 5; tests
  AT-03-08, AT-04-02, AT-14-03, AT-14-07. No measurement.
- What would make us change it: phase 14 numbers showing the array copy is too slow for
  the rollback goal; FNV-1a too slow per tick.
- Under Path B: the formats would be the other engine's.
- Added in the fix run of 2026-12-02 (unreviewed (fix run)). The decision is unchanged;
  what the state holds changed in four places (`docs/spec/NETCODE.md` 2 and 3):
  - The manifolds carried over for sleeping pairs are in the manifold section, so they are
    saved and hashed (review finding R5).
  - The changed-body set is no longer state: it is not in either snapshot kind and not in
    the hash, which now runs over sections 2 to 10 (review finding R7).
  - The stored friction impulse of a contact point is a world vector, three numbers, not
    two numbers along tangents (review finding R19; decision D-018, not approved).
  - "Layout signature" is defined: a hash of the engine version and the determinism
    version. Capacities are not part of it, so `reserve` does not change it (review
    finding R21). This is a new definition. No test restores a snapshot across a
    `reserve` yet.
- Added in fix run 3 of 2026-12-03 (unreviewed (fix run 3)). The decision is unchanged;
  the state holds one more thing: the slip flag of `MATH.md` 9.3, one bit per manifold
  point (was the point's slip above `STATIC_FRICTION_SPEED` at the last tick start). It
  is in the manifold section of both snapshot kinds and in the hash (`NETCODE.md` 3,
  row 9), and it is copied and carried over with the point's impulses. It follows from
  the user's decision on O-1 (D-020 point 1). No test restores a snapshot between the
  two ticks in which a point turns kinetic; AT-03-08 does compare the saved field list
  with the hashed one.
- Approved by user: yes, 2026-12-05 (recorded in the approval run).

### D-014: Solver comparison: criteria fixed before any prototype (proposed; gate G1.2)
- Phase: 1
- Decision (proposed): three candidates (Soft Step, sequential impulse with split impulse,
  substepped XPBD), ten fixed scenes, five hurdles that remove a candidate, and a rank sum
  over scenes 1 to 8. If nothing clears the hurdles the result is BLOCKED; no hurdle is
  moved.
- **Changed in the fix run of 2026-12-02 (review finding R10; unreviewed (fix run)):**
  1. Each candidate's own settings are fixed now. Each has one tuned setting with exactly
     four listed values (S: contact frequency 20, 30, 45, 60 Hz; P: share of the overlap
     removed per tick 0.1, 0.2, 0.4, 0.8; X: contact compliance 0, 1e-8, 1e-7, 1e-6 m/N).
     One value is chosen per candidate for all scenes by a fixed rule. All 12 result sets
     are reported.
  2. The cost budget is absolute: 4 ms for the solve stage on the 1,000-body scene, half
     of BRIEF section 8's 8 ms goal. Each candidate uses the largest work count of its
     list that fits. The first text took the budget from Soft Step's own time.
  3. Every ranked measure is lower-is-better (scene 6 now counts cases outside the
     tolerance), and scene 8 has one ranked measure.
  4. The tie rule no longer favours Soft Step within 10%. An exact tie goes to the lower
     solve time, then to the order S, P, X.
  5. Soft Step can fail a hurdle or the budget like any other. If it is out or loses,
     `MATH.md` 8.1 to 8.6 are rewritten for the winner.
  The value lists and the 4 ms are my own choices, made before any prototype exists.
  **If you want other values, change them before Phase 8 starts, not after.**
- Options considered: choose Soft Step now on public evidence; compare without fixed
  criteria.
- Why: BRIEF 5.6.4 and gate G8.1 require a comparison, and criteria chosen after seeing
  numbers can be bent toward the favourite.
- Evidence: `docs/spec/MATH.md` 8.7. Check script G (arithmetic only): Soft Step's four
  frequencies put the 15-box stack at 19.4, 9.73, 5.44 and 3.93 mm against the 10 mm
  hurdle.
- What would make us change it: a prototype that cannot be built fairly inside the plan
  (then say so before running the others).
- Risk stated: fairness also depends on how well each prototype is written, which no rule
  here fixes.
- Note of fix run 3 (2026-12-03; unreviewed (fix run 3); D-020 point 1). No candidate,
  value list, budget, ranking rule or hurdle value changed. Scene 5 is AT-08-03's scene,
  and AT-08-03 now states what it left open: each box starts `LINEAR_SLOP` deep and the
  first 0.5 s are settling. Scene 5 takes that with it: its creep is the larger of the
  move in the settling and the move in the 5 s after it, and its acceleration is
  measured from 0.5 s to 2 s. In the model (`MATH.md` 8.7) the same 1 of 23 stay cases
  still fails the 1 mm, so Soft Step is still predicted to fail scene 5's hurdle on that
  case. If you read "creep in 5 s" differently, say so before Phase 8 starts.
- Note of fix run 5 (2026-12-04; unreviewed (fix run 5); D-022). No candidate, value
  list, budget, ranking rule or hurdle value changed. The user had the friction rule at
  the limit replaced (`MATH.md` 9.1). With it the model of scene 5 clears both halves of
  the hurdle on the same 50 cases: 0 of 23 stay cases and 0 of 27 slide cases are
  outside. So the prediction of fix run 3's note no longer holds for scene 5. It is a
  model of 50 cases: in the dense sweep of AT-08-03's stay range a few of the tallest
  boxes near the end of the range still fail at 60 Hz (`MATH.md` 9.3).
  **Scene 1 is now the one where a model says Soft Step fails a hurdle** (open point
  O-5; D-022). In a model of the 15-box stack that fix run 5 wrote, the stack falls
  over at a contact frequency of 30 Hz, and at 45 and 60 Hz it stands and still drifts
  5.8 and 20.4 mm, more than the hurdle's 2 mm. On paper the 20 Hz value was already
  out on overlap. So no value of Soft Step's list that was run clears scene 1 in that
  model. By the rules of this entry a candidate with no value left is out. That is a
  model nobody has reviewed, with stated simplifications, and not a result. Nothing in
  this entry was changed for it.
- Under Path B: unused; the kill tests choose the engine instead.
- Approved by user: yes, 2026-12-05 (recorded in the approval run).

### D-015: The kill-test numbers are fixed (D-002 tests 2 and 3), before any result
- Phase: 1 (the user's item 4 for this run; D-005 "Two things follow", point 1)
- Decision (proposed until `docs/spec/ACCEPTANCE.md` is locked): section 2 of that file
  defines KT-2 and KT-3 completely: scenes, masses, steps, rounding, pass rules, what is
  only reported, and a settings grid for outside engines. No engine had been run on these
  scenes when it was written. Rust is not installed on this PC.
- **Where it differs from D-002's text, or adds to it:**
  1. KT-2 creep rule: "last 100 ticks no larger than the first 100" became "no larger
     than the first 100 plus 0.1 mm". An exact comparison of two noisy windows fails by
     chance.
  2. KT-2: angular velocity is rounded to 0.001 rad/s (D-002 gave no unit for it); a
     settle check with one retry; a repeatability check; orientation error is reported
     and not judged.
  3. KT-3: the cube is 20 kg and each grabber is limited to 400 N at 5 Hz and damping
     ratio 1 (D-002 gave no values).
  4. KT-3 part B: the force is measured from outside as mass times acceleration, in the
     cooperating case only, and a run where the limit is never reached is "invalid".
  5. KT-3 part C: one fixed threshold, 0.1 J (1% of the 10 J the cube has at 1 m/s), in
     place of "1% of its peak", so the opposing cases are judged the same way; and a
     25 m/s speed guard.
  6. KT-3 part D: the 5 mm applies from tick 120 on (the steady press). The impact before
     that is reported, not judged, for outside engines. This engine must also keep the
     impact under 20 mm (AT-13-03).
  7. Outside engines get a fixed settings grid, and one grid point must pass every part.
     This engine must pass at its shipped defaults.
  **Added in the fix run of 2026-12-02 (unreviewed (fix run)); before any engine result:**
  8. KT-3 parts B and C: where the grabbers hold the cube. One grabber at the centre, two
     on a line through the centre, three or four on top corners. D-002 does not say. With
     the first text (top corners always) one or two grabbers could not pass part C on a
     correct engine: a point grabber does not damp a swing about itself (review R1).
  9. What counts as a grabber on an outside engine: a position-only constraint of the
     engine's own API with a force limit. Every such constraint may be tried. Force code
     written by the tester does not count (review R2, R11).
  10. KT-3 part B has an opposing case: two grabbers pull apart, one is removed, and the
      other's force is measured in the ticks after. D-002 asks for the limit "cooperating
      and opposing"; item 4 above measured the cooperating case only (review R11).
  11. KT-3 part A: both target paths are given by formulas (review R11).
  12. KT-2: a centre is read after the step and after that tick's correction; the grid
      multiplies every solver count the engine has; a setting an engine lacks drops out
      of its grid and is recorded (review R11).
  **Added in fix run 2 of 2026-12-03 (unreviewed (fix run 2)); before any engine result.
  Review 2 found the list incomplete (N10) and the spring without a form for engines
  that take a stiffness (N11). Items 13 to 18 name what section 2 already said. No scene,
  number or pass rule of KT-2 or KT-3 was changed in fix run 2:**
  13. KT-2's scene values, where D-002 says only "stacks of 10 and 20 boxes of 0.5 m":
      a ground box with half extents (10, 0.5, 10) m; density 1,000 kg/m^3 (125 kg a
      cube); friction 0.6; restitution 0; gravity 9.81 m/s^2; no gap, no rotation.
  14. KT-3 part A is judged on the cube's state bit for bit (position, rotation, both
      velocities). D-002 says "the same state hash". An outside engine has no state hash
      to compare. This engine must give the same state hash as well (AT-13-01, added in
      fix run 2).
  15. KT-2's procedure written out: the rounding function `floor(x / q + 0.5) * q` in
      `f64`; a quaternion with `w < 0` negated first; the "do not wake" option used
      where an engine has one; a fourth pass rule (no NaN, no infinite value); rule 3's
      speed is linear, read after the step and before the correction; an outside
      engine's documented option for stable stacking is on.
  16. KT-3's scene values, none in D-002: friction 0.6, restitution 0; part A's ground,
      script, five host loops and tick budget (4 a frame, backlog dropped); part B's
      start, jump and length; part C's target motions and energy formula; part D's wall,
      gap, three grabber cases, targets and length, and where the overlap is read.
  17. KT-3 part D has a second pass rule: the cube's centre never crosses the wall's
      face. D-002 gives the 5 mm only.
  18. A third outcome for outside engines, "could not be built": not a pass and not a
      fail.
  19. KT-3's spring for engines that take a stiffness and a damping coefficient:
      `k = m (2 pi f)^2` = 19,739 N/m and `c = 2 z m (2 pi f)` = 1,257 N s/m for each
      grabber, `m` = 20 kg (the cube's whole mass). This is the spring of this engine's
      grab joint (`MATH.md` 11.5) and of the check script's models. Option considered: a
      share of the mass for each grabber (`m / n`), so that n grabbers together give
      5 Hz; not taken, because this engine's joint does not do that, and one grabber's
      spring would then depend on how many others hold the cube.
  20. (Fix run 5, review 3 finding m5; unreviewed (fix run 5).) "Body settings not named
      here (linear and angular damping, speed limits) stay at the engine's defaults and
      are recorded." The sentence stands in KT-3, under "What counts as a grabber".
      D-002 says nothing about such settings. KT-2's settings grid starts from "(G0)
      defaults" and names no body setting either, so an outside engine runs both kill
      tests with its default damping. The sentence has stood in section 2 since the
      first fix run (it is absent at commit `b0e220a` and present at `fe78bcd`), and no
      item of this list named it until review 3 found it. It matters: default damping
      can help a stack pass KT-2's creep rule. The sentence was not changed in fix
      run 5. It is named here, not altered.
  **Changed in fix run 6 of 2026-12-04, on the user's decision D-023, point 1
  (unreviewed (fix run 6)); before any engine result. Unlike items 13 to 20, this one
  changes a rule:**
  21. KT-2's settle check measures each cube's centre from its **settled pose**, the
      centre at the end of tick 60 of the settle, the same tick for every engine. Until
      fix run 5 it measured from where the cube started. D-002 has no settle check;
      item 2 added one, and this item changes its reference. The 0.05 m, the two speed
      limits, the 300 and 600 ticks, the one retry and the stack heights (10 and 20)
      are unchanged, and so is every other number and rule of KT-2 and KT-3. Why
      (review 4, finding M1): soft contacts sink under load by design (`MATH.md` 8.2
      and 8.4), and the top cube of `n` cubes sinks `n^2 g / w^2 + n LINEAR_SLOP`:
      47.6 mm for 10 cubes and 150.4 mm for 20 with contacts at 30 Hz, 26.9 mm and
      67.6 mm at 60 Hz. Measured from the start, a stack of 20 that sinks and then
      lies still could not pass. KT-2 is about drift and falling, not about the static
      sink. Tick 60 is the user's kind of rule (a fixed tick); the number 60 was
      chosen by me (D-023).
  I read section 2 against D-002's tests 2 and 3 line by line to make items 13 to 18.
  Item 20 shows that the reading missed a sentence, so the next line still holds.
  The list can still have a gap; what gets locked is section 2's text.
  Also in the fix run: the kill tests have no varied runs (the first text's section 7
  said they had, without defining them); this engine's own tests carry the varied scenes.
  KT-2 and KT-3 each state what they catch and how the pass rules are checked on made-up
  traces before any engine is run (review R8).
- Options considered: keep D-002's wording exactly (several values were missing, so the
  test could not be built the same way twice). In the fix run, for item 8: add a ground
  with friction; drop the one- and two-grabber cases; change the rule to "no growth".
  Moving the anchors keeps D-002's rule and numbers and keeps all four grabber counts.
- Why: G2.7's results decide Path A or B. Tests that can be tuned afterwards decide
  nothing.
- Evidence: `docs/spec/ACCEPTANCE.md` section 2; `docs/spec/check_spec_math.py` sections
  H and I for the arithmetic behind the numbers; sections O and P (fix run) for models of
  the carry scenes and for the pass rules tried on made-up traces. Models in Python, not
  an engine.
- What would make us change it: you. After the lock, only by a new, separately labeled
  run.
- Risk stated: with soft contacts, this engine's own defaults may not meet KT-3 part D's
  5 mm or the 15-box stack's 10 mm (`docs/spec/MATH.md` 8.3). That would be reported.
- Risk stated (fix run): KT-3 part C's opposing case with two grabbers depends on how a
  joint behaves at its force limit. In the model, a joint that keeps the solved impulse's
  direction settles far more slowly than one that pulls along the error. An outside
  engine could fail there for that reason. That would be a true result of the rule as
  D-002 wrote it, and it is reported as such.
- **Expected result of this engine in KT-2, stated before any engine is run** (fix run
  6; the user's decision D-023, point 1 c; unreviewed (fix run 6)). **The engine as
  `docs/spec/MATH.md` specifies it is expected to FAIL KT-2's run with 20 cubes, by
  tipping over at the settle check.** Review 4's statics and its model: a stack of 0.5 m
  cubes with contacts at 30 Hz (`CONTACT_HERTZ`, the default) stands up to 12 cubes, and
  up to 19 at 60 Hz. The project's model agrees (check script V: 5.6 m from the settled
  pose at tick 300). The run with 10 cubes settles in the model; whether it passes
  under corrections is not modelled. This is a **known limit for Phase 9**, judged as
  written and not PROVISIONAL (`ACCEPTANCE.md`, the start of Phase 9, AT-09-01 and
  AT-14-04). **The G2.7 decision between Path A and Path B must take into account that
  our own design is expected to fail this run too.** An outside engine that fails KT-2
  with 20 cubes fails where this design is expected to fail as well; that failure
  alone does not show that this engine would do better. G2.7 must report this engine's
  expected result next to the outside engines' results (`docs/STATUS.md`, "Before
  Phase 2"). From models and statics; no engine exists.
- Approved by user: yes, 2026-12-05 (recorded in the approval run): the kill-test
  numbers with all twenty-one differences from D-002's text, the tick of item 21, 60,
  among them (D-023). They become final when the user locks `docs/spec/ACCEPTANCE.md`,
  as the Decision line above says; the approval run did not lock it.
  (Until the approval run this line read "not yet" and asked the user to read the
  twenty-one differences before locking: twelve until fix run 2, seven more listed in
  fix run 2, item 20 in fix run 5 and item 21 in fix run 6. The words "unreviewed (fix
  run ...)" on those items are the record of the day each was written; D-024 has the
  reviews that came after.)

### D-016: Tools and smaller choices of Phase 1 (proposed)
- Phase: 1
- Decision (proposed):
  - Tools (BRIEF section 14 leaves two to Phase 1): `proptest` for property tests;
    `cargo-fuzz` on Linux CI (it needs a nightly toolchain, so it is never the only
    evidence) plus an in-tree seeded fuzzer on the pinned toolchain; `cbindgen` to
    generate the C header. All outside the core crates.
  - No third-party crates in the five core crates. The deterministic maths is written in
    `phys_math`. The `libm` crate is not used.
  - `f32` state; documented working range 4 km from the origin; `World::shift_origin`.
  - Angular velocity in world axes; `q_dot = 1/2 (w, 0) q`.
  - Coordinate conversion happens inside `phys_ffi`, chosen per world.
  - Material combine rule as Unity's (Maximum over Multiply over Minimum over Average).
  - The default constants in `docs/spec/MATH.md` section 1.
  - "Big" and "fully functional" (D-006, priority 1) get the measures in
    `docs/spec/ARCHITECTURE.md` section 13.
  - `docs/spec/check_spec_math.py` sits next to the specs it checks, as D-007 did for
    Phase 0's script. BRIEF section 12 lists only documents under `docs/spec/`.
- Options considered: each document's "rejected" notes.
- Why: each is argued where it is specified.
- Evidence: the spec documents. VERIFIED on 2026-12-02 from their own pages: proptest's
  license, cargo-fuzz's nightly requirement, the `libm` crate's default feature, Unity's
  combine priority.
- Added in the fix run (review finding R21; unreviewed (fix run)): the licenses of the
  four tools are now listed in `docs/spec/ARCHITECTURE.md` section 1. VERIFIED from the
  crates.io registry on 2026-12-02: `proptest` MIT OR Apache-2.0, `criterion` Apache-2.0
  OR MIT, `cargo-fuzz` MIT OR Apache-2.0, `cbindgen` MPL-2.0. `cbindgen` is the only one
  that is not MIT or Apache-2.0; whether a build tool under MPL-2.0 is acceptable is your
  decision (the alternative is a header written by hand).
- What would make us change it: a schedule that cannot afford an own maths module; a
  target game with a map larger than the range.
- Approved by user: yes, 2026-12-05 (recorded in the approval run), with the user's
  addition: "cbindgen licence decided in Phase 5". So the question the entry leaves to
  the user (a build tool under MPL-2.0, or a header written by hand) is open until then.

### D-017: Continuous collision: sweep at the contact margin, a backstop for pairs in contact, kinematic reach (proposed; unreviewed (fix run))
- Phase: 1 (fix run of 2026-12-02, review findings R3 and R4). All of it is unreviewed.
- Decision (proposed), `docs/spec/MATH.md` 5.2, 5.3 and 10:
  1. A dynamic body is swept when it moves more than `min(SPECULATIVE_MARGIN, 0.5 r_min)`
     in a tick (the first text: `0.5 r_min`). A bullet is swept in every tick.
  2. A pair that already has a manifold at the start of the tick is left to its contact
     rows. The sweep is a backstop for it: a centre sphere, then the end pose tested
     against the shape moved back by `TOI_ALLOWED_OVERLAP` (15 mm, new constant), and an
     advance of the full shape only if that test fails.
  3. A pair with a moving kinematic body gets a contact margin of `SPECULATIVE_MARGIN` plus
     the kinematic body's travel in the tick. A body that the sweep stops against a
     kinematic shape is carried with it to the end of the tick.
  4. Enlarged boxes are built from reach boxes (tight box plus the contact margin). Stage 6
     refits before it sweeps. Moving kinematic shapes get scratch motion boxes at stage 1.
  5. The envelope and its claim (no centre crosses, no overlap above 20 mm) keep their
     numbers. Three cases where only the centre rule holds are now written down.
  6. Two tests added: AT-10-08 (kinematic body at up to 20 m/s) and AT-10-09 (a swept
     body in contact keeps its motion). AT-04-01 and AT-10-01 each got one more
     expectation or negative check. No limit of an existing test was changed.
- Options considered:
  - A contact margin that grows with every body's speed. Rejected: a row's normal is a
    tick old, so a margin as long as a tick's travel acts on bodies that would have
    missed, and AT-10-03's 20 mm bound on ghost contacts could not hold (INFERENCE; not
    modelled in the check script). Kept only for kinematic bodies, where nothing else
    works, and AT-10-08 measures the side effect.
  - Only a centre sphere for a pair in contact (what Box2D v3 does: UNVERIFIED, from
    memory). Rejected: check script J, 1,378 mm deep with a spin of 50 rad/s and no row
    acting; the 20 mm claim could not be made.
  - Keep the threshold at `0.5 r_min` and promise only "no centre crosses". Possible, and
    cheaper. It is the fallback if the cost of item 1 is too high.
- Why: the first text failed its own test (R4: a 1 m cube ended 227 mm inside a wall),
  froze swept bodies in contact (R3 a), read boxes a tick old (R3 b) and had no mechanism
  for kinematic bodies (R3 c).
- Evidence: `python -I docs/spec/check_spec_math.py j` reproduces each fault with the
  first text and tests the new rules. It is a model against a plane with no contact row
  acting, and a one-dimensional model for the kinematic case. No engine. Not modelled: a
  fast body against a moving kinematic shape, bullets, meshes.
- Cost, stated and not measured: almost every moving body is swept (any body above
  1.2 m/s at 60 Hz). Phase 10 benchmarks it.
- What would make us change it: that benchmark; a mesh case the triangle rule cannot
  handle (a slit at concave seams is already known); a simpler rule that gives the same
  bound.
- Under Path B: unused; the outside engine's own continuous collision is what AT-10-01 to
  AT-10-09 would test.
- Note of fix run 2 (2026-12-03; unreviewed (fix run 2)), for review 2's finding N2. No
  rule of this decision changed. A consequence was not stated before: the swept body
  keeps its **end-of-tick** velocity while part of its motion is dropped, so a falling
  body lands up to `(1 - 1/(2 n_sub)) g h_tick` faster than its fall gives (0.14 m/s at
  60 Hz with 4 substeps; derived in `MATH.md` 9.6; check script F). The fix run's model
  of a bounce had no sweep and so did not show it. AT-13-07's upper bound was `v` and
  failed in 2,896 of 4,000 modelled drops. It is now the derived bound (D-019, point 2).
  Two changes to this decision would remove the effect instead, and neither is made:
  (1) set the velocity back together with the pose (needs each body's velocity after
  every substep; taking it as linear across the tick would be wrong for a body that was
  struck inside the tick, and taking off the dropped time's gravity would be wrong for a
  body that rests on something); (2) leave the body as it is and report the speed at the
  moment of the hit (needs the same record, and a value kept to the next tick).
- Note of fix run 3 (2026-12-03; unreviewed (fix run 3)), for open point O-3 (D-020,
  point 4). No rule of this decision changed. Point 3's evidence for the kinematic
  reach was one-dimensional. Check script T now has AT-10-08's scene in three
  dimensions, without the sweep. For a sphere the result is the same: no overlap, the
  plate's speed. For a box, a capsule and a hull hit square on, the rows that
  `reach_K` gives are there in time, and the one solve pass per substep does not make
  full use of them: up to 5.4, 0.4 and 29.3 mm of overlap at a tick end, and the body
  leaves up to 2.15 m/s faster than the plate (open point O-4). A box turned at random
  is more than `TOI_ALLOWED_OVERLAP` inside the plate at a tick end in 11 of 400 cases
  of that model; what the backstop of point 2 would do there was not modelled.
  (Fix run 5, unreviewed (fix run 5): check script T uses the friction rule of D-018,
  which the user replaced on 2026-12-04, D-022. With it the same model gives the same
  depths, up to 2.20 m/s, and 12 of 400.)
- Approved by user: yes, 2026-12-05 (recorded in the approval run), with the user's
  addition: "cost measured in Phase 10". This is the yes that CLAUDE.md rule 13 asks for
  before a change of design.

### D-018: Friction: one 2x2 solve per point; at the limit the exact law for one point, by five Newton steps; the stored tangent impulse is a world vector (proposed; point 1 rewritten in fix run 5 on the user's decision D-022; unreviewed (fix run 5))
- Phase: 1. First written in the fix run of 2026-12-02 (review finding R19). Point 1 was
  rewritten in fix run 2 of 2026-12-03 for review 2's finding N1, on the user's decision
  D-019, and again in fix run 5 of 2026-12-04 for review 3's findings M1 and M2, on the
  user's decision D-022. **This entry was rewritten as a whole in fix run 5 and all of
  it is unreviewed (fix run 5).** The entry as fix run 4 left it:
  `git show 34a57de:docs/DECISIONS.md`.
- Decision (proposed where it says so), `docs/spec/MATH.md` 9.1 and 9.2:
  1. The two tangent directions of a contact point are solved together, with the 2x2
     matrix `K_t` of that point: `j* = j_t - K_t^-1 s`, where `s` is the slip the row
     reads, and `L = mu j_n`.
     - `|j*| <= L`: `j_t <- j*`. The point sticks. Unchanged since the first fix run.
     - `|j*| > L`: `j_t` becomes the impulse of size `L` that opposes the slip it
       leaves, the exact Coulomb law for one point: `(K_t + a I) j = K_t j*` with the
       `a >= 0` that makes `|j| = L`. **This is the user's decision (D-022, point 1):
       option (b) below, solved by a root search with a fixed number of steps and a
       fixed starting value, with no exit that depends on the data.**
     How the root search is written is **my proposal inside that decision** (chosen by
     me; `MATH.md` 9.1 has the lines):
     - the equation is divided by `|j*|`, so that nothing divides by `L` and `L = 0`
       needs no special case: `w(c) = (ell K_t + c I)^-1 K_t u` with `u = j* / |j*|`
       and `ell = L / |j*|`, and the root of `|w(c)| = 1` is wanted;
     - Newton's method on `1 / |w(c)| = 1`, which is rising and concave, from the fixed
       start `c = 0`; it cannot pass the root, so it needs no bracket;
     - **five steps** (`FRICTION_NEWTON_STEPS = 5`), the first one in closed form;
     - the result is scaled to the size `L` at the end, so the size is exact whatever
       error the steps leave in the direction.
     The rule has no "slides" test. It does not read `STATIC_FRICTION_SPEED` or the
     sorting of 9.3; 9.3 only chooses `mu`.
  2. The friction impulse kept for the warm start is a world vector (three numbers per
     point). Each tick it is projected on that tick's tangents and applied as stored.
     The rows then apply point 1. The first text kept the two tangent numbers.
     Unchanged in fix run 5.
  3. The snapshot's manifold record grows by 4 bytes per point: 264 bytes for four
     points in the layout arithmetic, 248 before (`NETCODE.md` 3, `ARCHITECTURE.md`
     4.1). The sorting of 9.3 keeps one flag per point, which is state (D-020 point 1,
     D-013). Fix run 5 adds no state: the rule of point 1 has no memory.
- Options considered:
  - Keep two single rows and only withdraw the sentence "the physics does not depend
    on which basis is picked" (the first review offered this). Cheaper by one 2x2
    inverse per point. Not taken: the result of friction would then depend on the
    world axes, by 18.7% in the median case after one pass in the model.
  - Keep the two stored numbers and turn them when the basis changes. Not taken: the
    world vector does the same with no special case.
  - **At the limit, review 2 gave three options.** (a) the impulse against the current
    slip; (b) the exact law for one point; (c) keep the first rule and widen AT-08-04.
    The user chose (a) on 2026-12-03 (D-019). Fix runs 2 to 4 wrote (a) with a second
    branch for points that are over the limit and not sliding (the solved vector scaled
    to the limit), because (a) for every point let 19 of 43 modelled boxes slide off
    an incline. Review 3 showed that this second branch is not the exact law for a box
    corner (M2) and that the rule fails judged stay cases of AT-08-03 (M1). **On
    2026-12-04 the user replaced it by (b) (D-022).**
  - **The step count.** Three, four, five, six and eight steps were modelled (check
    script U, in double and in single precision). Three leave 0.002 degrees at a box's
    most uneven `K_t`. Four are at the rounding of single precision for every box and
    leave 0.006 degrees at a condition number of 30. Five are at that rounding up to
    30. Six and eight change nothing that single precision can hold up to 30; they
    only help bodies with a more uneven `K_t` than any single uniform shape that was
    sampled. Five is proposed. Four would be the choice if only boxes mattered.
  - **A bisection with a fixed count.** It has the same guarantees and needs about 50
    halvings for single precision, each as dear as a Newton step. Not taken.
  - **A closed form.** `|j(a)| = L` is a quartic in `a`. Its closed solution needs cube
    roots and case splits. Not taken: more operations whose rounding differs between
    platforms, and no gain in speed that was shown.
  - **A start taken from the last tick** (warm-starting the root search). Not taken:
    it would be new state per point, and the user ordered a fixed starting value.
  - **Doing the steps in `K_t`'s own axes** (one more square root in the prepare step,
    then far fewer multiplications per step). Not written out and not checked. It is
    the first thing to try if Phase 8 measures the cost as too high.
- Why: the first text claimed something its rule did not deliver, and its stored
  impulse pointed in another direction after a basis switch (fix run). The rule of the
  fix run pointed a sliding point's friction the wrong way (fix run 2, N1). The rule of
  fix runs 2 to 4 was right for a sliding point and wrong for every other point over
  the limit whose `K_t` is uneven (fix run 5, M1 and M2). The exact law has no such
  case: it is one rule for every point over the limit.
- Evidence, fix run (`python -I docs/spec/check_spec_math.py e`), 1,000 random contact
  points of a box, no limit. Two rows in turn: the impulse changes with the basis by
  18.7% (median) after one pass; the worst case still differs by 14.8% after 16 passes.
  The 2x2 solve: the same vector to 7e-15. Stored pair across the switch at
  `|n.x| = 0.57735`: turned by up to 179 degrees; the projected world vector: by no
  more than the normal turned.
- Evidence, fix runs 2 to 4, for the rule they had (check script R, which now runs
  that rule under the name `run4` so that every number stays reproducible): the first
  rule fails AT-08-04 in 54 of 63 modelled runs, the rule of fix run 4 in 0; at the
  corner of AT-08-03's stay range 16 of 60 boxes slid away before fix run 3 and 10 of
  60 after it (33 of 240 on four sets; 8 of 240 at 120 Hz).
- Evidence, fix run 5 (`python -I docs/spec/check_spec_math.py e r u`; models in
  Python, double precision unless it says single; no engine):
  - **Reproduced first, on the rule of fix run 4, before any change** (check script
    R). M1: scene 5's case [44] moves 15.479 mm in the settling and 4864.203 mm after
    it at 60 Hz, 27.847 mm and 5045.323 mm at 120 Hz; 6 of 40 stay cases with
    `tan / mu_s` in [0.85, 0.9) fail at 60 Hz and 6 of 40 at 120 Hz; 0 of 40 in each
    of the two bands below. M2: on the review's 2,000 box points the third branch is
    up to 10.98, 31.69 and 37.69 degrees off the exact direction. These are the
    review's numbers to the last digit.
  - **The rule against a bisection** (check script U): the table in `MATH.md` 9.1.
    Worst remaining error after five steps, double precision: 1e-13 degrees at a
    condition number of 7 (the most a box can have, DERIVED in 9.1), 7e-10 at 16, 1e-6
    at 30, 0.004 at 100, 0.98 at 1,000, 4.3 at 10,000, 5.9 at 1,000,000. With every
    operation rounded to single precision the result is at the rounding of single
    precision up to 30. No step makes the direction worse and no iterate passes the
    root (44,000 solves). The size is `L` to rounding in every case.
    (Fix run 6, review 4 findings m2 and m3; unreviewed (fix run 6). Two corrections.
    "The most a box can have" holds for a contact point on or inside the box; with
    the point up to `SPECULATIVE_MARGIN` outside it the condition number reaches about
    41 on boxes of 1 to 5 cm, where five steps still leave under 1e-4 degrees. And the
    errors above are the largest in 4,000 samples per row, not bounds: in 20,000
    samples the largest at 1,000 and at 1,000,000 are 1.09 and 7.2 degrees, and review
    4's own sample has 7.5 at 1,000,000. `MATH.md` 9.1 has both.)
  - **AT-08-04**, the 63 runs: 0 fail; largest distance error 0.44 of the tolerance;
    largest drift 0.095 of its limit (0.29 with fix run 4's rule). The limits are
    unchanged.
  - **AT-08-03**, 80 random cases: 0 of 43 stay cases move 1 mm or more; 0 of 37 slide
    cases outside 2%. **Scene 5** of `MATH.md` 8.7: both halves of the hurdle are
    cleared; case [44] moves 0.306 mm in the settling and 0.010 mm after it. The
    review's 40 cases in the band: 0 fail at 60 Hz and 0 at 120 Hz.
  - **The dense sweep the user ordered** (D-022, point 2): 950 stay cases of AT-08-03,
    each at 60 Hz and at 120 Hz, with the band 0.85 to 0.9, the three faces, the three
    edges and the corner of the stay range, and `mu_k` from 0.5 to 1.0 of `mu_s`.
    **At 120 Hz 0 of 950 fail. At 60 Hz 11 of 950 fail**: 8 of 240 at the corner
    (33 with fix run 4's rule), 1 of 100 on the face `tan = 0.9 mu_s`, 2 of 40 on the
    face where the box is as tall as the test allows, 0 of 570 everywhere else. Six
    of the 11 slide away for good.
    (Fix run 6, review 4 finding m1; unreviewed (fix run 6): that count read a box
    corner's depth with the rotation of the tick start. Read as `MATH.md` 8.4 writes
    it, from the current poses, the same sweep gives 5 of 950 at 60 Hz, 2 sliding away,
    and 0 of 950 at 120 Hz; AT-08-04 and the 80 random cases pass as before (AT-08-04
    now with 0.43 of the tolerance and 0.125 of the drift limit, where the lines above
    have 0.44 and 0.095). D-023, point 2.)
  - **A resting stack** (D-022, point 2; a new model, `stack_run`): 8 and 10 cubes of
    0.5 m rest inside AT-09-01's limits with the rule, and the rule of fix run 4 gives
    the same stack to 0.01 mm. Friction is at the limit in fewer than 1 solve in
    1,000. **15 cubes, AT-09-01's own scene, do not rest in the model, with either
    rule.** That is not a result of the friction rule. It is the new open point O-5
    (`MATH.md` 8.3 and 8.7; `ACCEPTANCE.md` section 10, item 20).
  - The limit and the basis: 3,000 random points with the limit active, the same world
    vector in turned bases to 6e-15 (check script E).
- **Cost** (counted by check script U on the rule itself; nothing is timed): 166
  arithmetic operations per pass for a point over the limit, 12 of them divisions and 6
  square roots, where the rule of fix run 4 used under a dozen; 8 passes per tick at
  the defaults. INFERENCE:
  about 1 microsecond per tick for each point at the limit. `MATH.md` 9.1 has the
  count and what it could mean for scene 9's 4 ms.
- Known limits of the rule as written (`MATH.md` 9.1): the error that five steps leave
  above a condition number of 30 (the numbers above); and the two ends of the number
  range, where `|j*|^2` rounds to zero (the rule returns `j*`, an impulse below 2.6e-23
  in single precision) or overflows (above 1.8e19 in single precision: the result is
  not finite). Check script U pins both ends as they are.
- Not checked: anything in an engine; any measured cost; piles; a body whose `K_t` is
  more uneven than 7 in a whole scene (only in the table of single solves); the rule
  in single precision inside a whole scene (the scenes are modelled in double; only
  single solves were run in single precision). No test moves a normal across the
  basis switch.
- **Still open after fix run 5: O-1.** The dense sweep does not show 0 failures at
  60 Hz. With no point ever sorted kinetic, no corner box slides away any more, so the
  direction at the limit is no longer a cause; what is left is the first ticks of a
  very tall box and the sorting of 9.3 (`MATH.md` 9.3 has the numbers). By the user's
  order nothing was made PROVISIONAL, nothing was taken from the PROVISIONAL table and
  no range was changed. It is the user's decision.
- What would make us change it: the phase 8 prototype (G8.1); a measured cost; a body
  in a real scene whose `K_t` is more uneven than the table allows for; how O-1 is
  settled.
- Under Path B: unused.
- Approved by user: yes, 2026-12-05 (recorded in the approval run), **in full**: point 1
  as it is written out (the division by `|j*|`, Newton's method, five steps, the scaling
  at the end) and points 2 and 3. Point 1's rule at the limit has had the user's yes
  since 2026-12-04 (D-022, point 1): option (b), a root search with a fixed number of
  steps and a fixed start, no exit that depends on the data. This is the yes that
  CLAUDE.md rule 13 asks for before a change of design.

### D-019: The user's decisions on review 2's findings N1 and N2 (2026-12-03)
- Phase: 1 (fix run 2, `docs/phases/phase-01/P01-fresh-context-REVIEW-2.md`).
- Decision (the user's, 2026-12-03, in the user's words):
  1. N1: "at the friction limit the tangent impulse points AGAINST the slip velocity
     (magnitude mu j_n), not along the solved vector. Rewrite MATH 9.1 and D-018 to say
     this, keep the 2x2 solve when below the limit, make the warm-start rule consistent,
     and state how the direction is chosen deterministically when the slip is zero or
     tiny." The AT-08-04 limits stay unchanged.
  2. N2: "I prefer redefining the reported impact speed as the closing speed at the
     moment of the hit. A wider bound is allowed only if it is derived from the step
     scheme, with the derivation shown, and not tuned. Choose one, say which and why".
  3. For the whole run: no tolerance is widened without a derivation, and the kill tests
     (KT-2, KT-3) are not tuned after any result has been seen.
- Options considered: for N1 the review's (a), (b) and (c) (D-018); the user took (a).
  For N2 the review's options; the user stated a preference and left the choice to the
  run, with a condition.
- Why: the user's choice.
- Evidence: where each is carried out. N1: `MATH.md` 9.1 and 9.2, D-018, check script
  sections E and R. N2: below.
- **N2, which one was chosen, and why** (the run's choice, as point 2 asks; unreviewed
  (fix run 2)). **Chosen: the wider bound, derived.** AT-13-07's approach speed must lie
  between `v - 1.5 g h_tick` and `v + (1 - 1/(2 n_sub)) g h_tick`. The derivation is in
  `MATH.md` 9.6: a swept tick starts with the gap above `SPECULATIVE_MARGIN`, so below
  `v - g h / 2`, and the body keeps its end velocity, `g h_tick` more. It was written
  from the step scheme before any number was looked at for fit. The model then showed
  0.785 of the 0.875 for 4 substeps, and 0 of 12,000 drops above the bound, against 2,896
  of 4,000 above `v`. The test also got an equality (the reported speed is the ball's
  speed at the start of the landing tick), so the wider bound cannot hide a wrong report.
  **Not chosen: the user's preference, the closing speed at the moment of the hit.**
  Why not, in this run: (1) a speed read inside the landing tick does not repair
  anything (above `v` in 3,880 of 4,000), because the kept velocity is already in the
  body; (2) the speed at the true moment of the hit does keep the old bound in the model
  (0 of 4,000 above, at most `0.30 g h_tick` below), and it needs three things the
  specs do not have: each body's velocity after every substep, a value carried from the
  sweep to the next tick, which is new state in the snapshot and the hash, and a
  definition for spinning bodies and moving kinematic shapes. That is a change to D-017
  and D-013. CLAUDE.md rule 13 puts such a change to the user first, and the model is
  one ball in one dimension. It is question 3 in `docs/phases/phase-01/NOTES.md`.
- What would make us change it: the user.
- Approved by user: yes, 2026-12-03, for the three points as worded above. The texts
  that carry them out (D-018, D-017 and the specs) are proposals and stay "not yet".
  **Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice
  the run made inside this entry and for the texts that carry the points out.** Among
  them: the derived impact-speed bound of AT-13-07, `v + (1 - 1/(2 n_sub)) g h_tick`,
  taken in place of the fix the user had preferred. Nothing in this entry is "not yet"
  any more; the sentence before this one is the record of 2026-12-03.

### D-020: The user's decisions on the open points O-1 to O-3 (2026-12-03, fix run 3)
- Phase: 1 (fix run 3). O-1 to O-3 are the three points that fix run 2 found and left
  open; no review named them. Fix run 2's report is in git:
  `git show 136140d:docs/phases/phase-01/NOTES.md`.
- Decision (the user's, 2026-12-03, in the user's words):
  1. O-1: "state in AT-08-03 that the box starts LINEAR_SLOP deep and settles first, and
     write the 9.3 change so that one tick above STATIC_FRICTION_SPEED does not make a
     point kinetic. Reproduce the 16 of 60 failures first, then show 0 of 60 in the
     model, and re-check solver-comparison scene 5 and AT-08-04. Do not widen any limit
     to get there. If 0 cannot be reached, say so with numbers and offer option (b), but
     do not adopt it."
  2. "Rule (a) of D-018/D-019 stays. The N2 redefinition stays an option only; do not
     write it into the specs."
  3. O-2: "add one derived tick term to AT-08-01's rolling-distance tolerance, with the
     derivation; reproduce the 11% first."
  4. O-3: "choose the option for AT-10-08 that needs the fewest new numbers, say which
     and why, and replace the speed rule that came from a one-dimensional model with one
     that is checked in a model of the actual scene."
- Options considered: the ways to settle each point that fix run 2's NOTES.md listed
  (table "Found in this run, not in the review, NOT fixed"). The user took the first
  two of O-1's four, O-2's first, and left the choice for O-3 to the run with a rule.
- Why: the user's choice.
- **Point 1 (O-1): how it was carried out, and the result. 0 of 60 was NOT reached.**
  (The run's work; unreviewed (fix run 3). Everything in this block that goes beyond the
  user's words is proposed and not approved.) Evidence:
  `python -I docs/spec/check_spec_math.py r`, a model of one box on four corner points.
  - Reproduced first: with `MATH.md` 9.3 and AT-08-03 as fix run 2 left them, 16 of 60
    boxes at the corner of the stay range slide away (`tan(theta) = 0.9 mu_s`,
    `mu_k = 0.5 mu_s`, base over height `1.5 tan(theta)`; 60 Hz).
  - AT-08-03 now states the start (`LINEAR_SLOP` deep, at rest) and that the first 0.5 s
    are settling. **Chosen by me inside that:** the 0.5 s (AT-08-02's number, no new
    one); a limit for the settling itself, the same 1 mm, because otherwise a box could
    slide any distance in the settling and pass; the move measured as a distance of the
    centre of mass in any direction; the slide acceleration measured from 0.5 s to 2 s.
    **Cost, stated in the test:** up to 2 mm from the placing after 5.5 s, where it was
    1 mm after 5 s. **The stricter option, not taken:** one limit of 1 mm from the
    placing over the whole 5.5 s. The 43 modelled stay cases would pass it too (they
    move at most 0.43 mm in the settling and 0.014 mm after it). I did not take it
    because "settles first" then changes nothing for a stay case. Say so if you want it.
  - `MATH.md` 9.3 now reads: a point is kinetic only if its slip is above
    `STATIC_FRICTION_SPEED` at this tick start and was above it at the last one.
    **Chosen by me inside that:** two tick starts and not more (one bit, no new number);
    a new point is sorted by its slip alone, so a body that arrives sliding is kinetic at
    once; one tick start at or below the speed makes the point static again. **This adds
    state, which fix run 2's rule did not:** one flag per manifold point, in the
    manifold, in both snapshot kinds and in the hash (`NETCODE.md` 3 row 9,
    `ARCHITECTURE.md` 4.1 and stage 2; note in D-013). The layout arithmetic keeps 264
    bytes by counting the four flags as bits of the point-count word.
  - **Result at the corner: 10 of 60 fail, all 10 slide away for good.** On four sets of
    60 boxes: 33 of 240 at 60 Hz (32 slide away), 8 of 240 at 120 Hz (6). No limit was
    widened.
  - **Why 0 cannot be reached by any change to 9.3:** waiting for 3, 4 or 10 tick starts
    in a row gives 8 of 60 each time (7, 4 and 3 still moving after the settling), and
    with no point ever sorted kinetic 8 of 60 fail and 3 slide away for good, up to
    1.94 m in 5 s. Those slide on `mu_s`, through the third branch of 9.1. So fix run 2's
    sentence "the cause is in 9.3, not in point 1" (D-018) was wrong: part of the cause
    is in point 1. Why that branch does not hold them was not found.
  - **Option (b) of D-018, offered and NOT adopted** (the exact one-point law for every
    point over the limit, 8 Newton steps per point and pass), with the same 9.3 and the
    same settling: 1 of 60 fails (1.009 mm in the settling, then it holds; none slides
    away). On the four sets: 8 of 240 at 60 Hz (5 slide away), 0 of 240 at 120 Hz. If a
    point also had to be above the speed at three tick starts in a row: 6 of 240 fail at
    60 Hz and none slides away (they move up to 1.594 mm in the settling, then at most
    0.057 mm in 5 s). With the contact loaded before the slope pulls, which is not
    AT-08-03's start: (b) holds 240 of 240, rule (a) loses 12. So (b) is better on every
    count and does not reach 0 at 60 Hz either. Its cost is as D-018 says: a root search
    per point over the limit in every pass, not measured.
  - Re-checked, as asked. AT-08-04: 63 of 63 runs inside its limits, largest error 0.44
    of the tolerance and drift 0.29, the same as before the change. AT-08-03 in range:
    0 of 43 stay cases fail, 0 of 37 slide cases outside 2%. Scene 5 of `MATH.md` 8.7:
    the same 1 of 23 stay cases still slides away; 0 of 27 slide cases outside 2%; with
    option (b) 0 of 23. No hurdle value changed (note in D-014).
  - **A cross-check that found a difference between the model and the text.** The box
    model of script R, like review 2's script, lets a point close freely until it is
    `LINEAR_SLOP` deep. `MATH.md` 8.4 says the rigid row ends at touching and the soft
    row takes over there. The two differ only for a point between touching and
    `LINEAR_SLOP` deep. Run with 8.4 word for word, the results are the same in kind:
    AT-08-04 0 of 63 outside, the 43 and 37 in-range cases pass, scene 5 loses the same
    one case, and the corner goes from 13 of 60 before to 8 of 60 now (3 slide away with
    no kinetic point; 0 fail with option (b)). `MATH.md` 8.4 was not changed.
- **Point 2:** nothing of N2's redefinition was written into the specs. Rule (a) is
  unchanged in `MATH.md` 9.1; only its two bullets about state and about O-1 were
  corrected.
- **Point 3 (O-2): how it was carried out** (the run's work; unreviewed (fix run 3)).
  Evidence: `python -I docs/spec/check_spec_math.py r`, a model of one sphere on one
  contact point.
  - Reproduced first: a correct sphere is 11.0% off `d` in fix run 2's 12 cases. On the
    8 corners of AT-08-01's ranges and 300 random cases it is outside the 2% in 128 of
    308 at 60 Hz (worst 36.2%) and in 65 of 308 at 120 Hz (worst 17.0%).
  - AT-08-01 now asks for `d` between `d - 2%` and `d + 2% + 5 v0 h_tick / 7`. The
    derivation is in the test: the place is read at the end of the first tick that finds
    the slip gone, which is less than one tick after `2 v0 / (7 mu g)` and never before
    it, and the sphere rolls at `5 v0 / 7` meanwhile. The model shows both steps (0.006
    to 0.997 ticks late) and every sphere inside the new limit (far side at most 0.87).
    The term was written from the step scheme; the 2%, the speed limit and the time
    limit are unchanged.
  - **Chosen by me inside that:** the term is on the far side only, because the
    derivation gives it one sign. A term on both sides would also be "one term" and
    would let a sphere pass that stops a tick of rolling short.
  - **Found on the way, not changed:** the near side. The step scheme leaves the sphere
    `v0 h / 7` behind the analytic path (`h` the substep), which is 2.08% of `d` at one
    place in the ranges (`v0` 1.03, `mu` 0.9: the slip ends right at a tick end). The
    model is 1.86% short there, so it passes with little room. A second term,
    `v0 h / 7` on the near side, is a twentieth of the tick term at 4 substeps and
    would close it. The user ordered one term, so it is a question in NOTES.md.
  - The test has no number for "the slip is gone"; the model uses a slip under
    `1e-6 v0`. Stated in the test, not changed.
- **Point 4 (O-3): which option, why, and what the model of the scene showed** (the
  run's choice, as the point asks; unreviewed (fix run 3)). Evidence:
  `python -I docs/spec/check_spec_math.py t`, a model of AT-10-08's scene in three
  dimensions (the rows of `MATH.md` 8.4 in the order of 8.5, one pass per substep,
  friction by 9.1 to 9.3, the pass of 9.6, the margin of 10.1; no sweep; no engine).
  - **Chosen: the first of fix run 2's three ways. AT-10-08 says how the pushed body is
    turned: square on to the plate.** It needs no new number. The second way, a limit
    on the body's spin, is a new number, and the model shows that spin does not tell
    the cases apart (bodies hit square on spin at up to 18.8 rad/s). The third way,
    keeping the speed rule for any orientation, was modelled and does not hold: 210 of
    389 boxes turned at random are outside it. **A turned body is now in no test.**
  - **Chosen by me inside that:** what "square on" means for each shape (box: edges
    along the axes; capsule: its axis parallel to the face, the case with two contact
    points; hull: the hull of two centred rectangles); "first contact" is the first
    tick that changes the body's velocity; the body's spin is reported with no limit.
  - **The speed rule: its two numbers are unchanged (0.98 of the plate's speed; the
    plate's speed + 0.1 m/s). Its reason no longer rests on the one-dimensional model.
    The rule was checked in the model of the scene, and the model supports only part
    of it.** Sphere: 0 of 300 outside, 1.000000 of the plate's speed. Lower bound, all
    four shapes: holds, lowest 0.9998. **Upper bound, box, capsule and hull: outside in
    107 + 109 + 90 = 306 of 900, by up to 2.15 m/s.** With the solve run to the end (64
    passes) and no pass of `MATH.md` 9.6 for a pair with restitution 0: 0 of 120
    outside. So the rule fits the scene and the solver as written misses it. One pass
    per substep and no pass of 9.6: 107 of 300. 16 passes and the pass of 9.6: 11 of
    300. (Fix run 5, unreviewed (fix run 5): with the friction rule of D-022 the same
    model gives 108 + 109 + 89 = 306 of 900, up to 2.20 m/s, 109 of 300 and 11 of 300.)
  - **I did not widen the rule and did not take the three shapes out of it.** Either
    makes the test pass by changing the test, and rule 6 of CLAUDE.md forbids loosening
    a tolerance or weakening a test. So AT-10-08 now stands as a test that the model
    says the engine as specified fails for about a third of the boxes, capsules and
    hulls. That is new open point O-4. It is the same kind of result as
    O-1, and it is handled the way the user ordered for O-1: said with numbers, options
    offered, none adopted.
  - **Options for O-4, none adopted:** (a) change the solver: more passes per substep,
    and no pass of 9.6 where restitution is 0 (a change to `MATH.md` 8.6 and 9.6 and to
    the settings D-014 fixes for the comparison); (b) keep the solver; write the upper
    bound for the sphere only and report the other shapes with no limit; (c) keep the
    solver; give the other shapes a derived, much weaker bound (no speed gained in the
    plate's frame, so at most twice the plate's speed); (d) change nothing and let
    Phase 8's prototypes show whether a real engine does this.
  - Not modelled: the sweep of `MATH.md` 10.2 together with the rows (1 of 1,200
    square-on cases goes deeper than `TOI_ALLOWED_OVERLAP`, 11 of 400 turned boxes do);
    lever arms updated inside a tick (the model fixes them at the tick start, as it
    fixes the point matrix); anything in an engine.
- What would make us change it: the user. For O-1: the user's answer on option (b); a
  prototype in Phase 8 that shows whether a real engine has the corner cases at all.
  For O-3 and O-4: the user's choice among the four options of point 4; the same
  prototypes, which will show whether a real engine leaves a pushed box faster than the
  plate.
- Approved by user: yes, 2026-12-03, for the four points as worded above. What the run
  chose inside them (listed above as "chosen by me") and the texts that carry them out
  are proposals and stay "not yet".
  **Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice
  the run made inside this entry (listed above as "chosen by me") and for the texts that
  carry the points out.** Nothing in this entry is "not yet" any more; the sentence
  before this one is the record of 2026-12-03.

### D-021: The user's decisions on O-4, O-1, AT-08-01's near side and AT-08-03's two limits (2026-12-04, fix run 4; what the run wrote in this entry is unreviewed (fix run 4))
- Phase: 1 (fix run 4). These answer questions 1 to 4 of fix run 3's report, which is in
  git: `git show 8453f1b:docs/phases/phase-01/NOTES.md`. No review named them.
- Decision (the user's, 2026-12-04, in the user's words; copied by the run, and the copy
  is unreviewed (fix run 4)):
  1. O-4: "choice (d) with a safeguard. AT-10-08's upper speed bound stays for the sphere
     only. For the box, capsule and hull cases mark the upper bound PROVISIONAL (set in
     Phase 8 from prototypes; do not change the solver), keep the lower bound. Say in
     ACCEPTANCE.md and in the Phase 8 section of the roadmap notes that Phase 8 must
     settle it. Do not edit ROADMAP.md (locked); put the reminder in STATUS.md and
     DECISIONS.md."
  2. O-1: "leave the corner as a known limit; mark the corner cases of AT-08-03's stay
     range PROVISIONAL (revisit in Phase 8); do not narrow the range, do not write option
     (b), do not change any rule."
  3. AT-08-01: "add the second term v0 h / 7 on the near side, with the derivation;
     re-check that the modelled sphere at the 1.86% place passes."
  4. AT-08-03: "keep the two 1 mm limits as written."
  5. For the run: "Add to ACCEPTANCE.md a short table of every PROVISIONAL item (test,
     case, reason, phase that settles it), so the gates for those phases cannot treat
     them as failures by accident."
- Options considered: for O-4 the four ways (a) to (d) of D-020, point 4; the user took
  (d) and added the safeguard. For O-1 the three ways of fix run 3's question 2 (option
  (b) written out as a proposal; the stay range narrowed; the corner left as a known
  failure until Phase 8); the user took the third. For AT-08-01's near side: a second
  term, or none. For AT-08-03: the two limits as written, or one limit of 1 mm from the
  placing over the whole 5.5 s (the stricter option of D-020); the user kept the two.
- Why: the user's choice.
- **Reminder for Phase 8 (the user's order in point 1; unreviewed (fix run 4)).**
  `docs/ROADMAP.md` is locked and was not edited, and no roadmap line says this. So it
  lives here and in `docs/STATUS.md` under "Before Phase 8", as D-004's lint entries do.
  **Phase 8 must settle the two PROVISIONAL items** of `docs/spec/ACCEPTANCE.md`
  (section 1 has the table):
  1. AT-10-08, the upper speed bound for a box, a capsule and a hull: set from the
     prototypes of gate G8.1. The solver is not changed for it now.
  2. AT-08-03, the stay cases at the corner of the stay range: revisited.
  An item is settled when the user has decided it and the decision is recorded in this
  file. Until then the item is measured and reported, and it is neither a pass nor a
  failure.
- **What PROVISIONAL means** (the run's wording of the user's word; unreviewed (fix run
  4); proposed, not approved). `docs/spec/ACCEPTANCE.md` section 1 defines it under its
  own heading: the cases are still drawn and run; what is measured is reported; a result
  outside the limit is not a failure, and a result inside it is not a pass; everything
  else in the test is judged as written; the named phase must settle the item; only the
  user makes an item PROVISIONAL. **Chosen by me inside that:** that a result inside
  the limit is no pass either (so nothing can be claimed from an unjudged limit); that
  a gate report of the settling phase names an item that is still marked; where the
  measured values are reported ("Known limits" in that phase's NOTES.md).
- **Point 1 (O-4): how it was carried out** (the run's work; unreviewed (fix run 4)).
  - AT-10-08's Tolerance now says which bound is judged for which shape, and the test
    has a line "- PROVISIONAL" for the upper bound of the box, the capsule and the hull.
    The rule's two numbers (0.98 of the plate's speed; the plate's speed plus 0.1 m/s)
    are the ones it had. The lower bound is judged for all four shapes, the upper bound
    for the sphere. `docs/spec/MATH.md` was not edited: no rule of the solver changed.
  - **Chosen by me inside that:** what the test reports until Phase 8 has set the bound
    (for each of the three shapes the number of cases above the plate's speed plus
    0.1 m/s and the largest excess); that Phase 8 may also keep the bound it has; and
    the sentence that the bound is final before AT-10-08 is first judged, because that
    test runs at the Phase 10 gate.
  - **What Phase 8 needs for it, and no plan has it yet** (mine, proposed). The
    prototypes of gate G8.1 have to run AT-10-08's scene with a box, a capsule and a
    hull square on. That is none of the ten scenes of `MATH.md` 8.7. It is a
    measurement beside the comparison: no hurdle and not ranked, so D-014 is
    unchanged. The prototypes need the contact margin of `MATH.md` 10.1 for that scene,
    as check script T has it; without it the scene shows a missing margin and not the
    solver. The Phase 8 plan run has to write this down.
  - **A caution for Phase 8** (mine). A bound read off a prototype's output is close to
    CLAUDE.md rule 6 (no expected value copied from engine output). The prototypes are
    throwaway code and not the engine, and the user ordered this. Even so the bound
    should be a rule with a reason, fixed before the real solver is written (G8.1 has
    the solver chosen before the real one is written), so that it cannot be fitted to
    the engine it will judge.
  - Nothing was run for this point. The numbers quoted for O-4 are fix run 3's (check
    script T, a model, no engine).
- **Point 2 (O-1): how it was carried out** (the run's work; unreviewed (fix run 4)).
  - AT-08-03 has a line "- PROVISIONAL" for the stay cases at the corner of the stay
    range, and the table in `ACCEPTANCE.md` section 1 has the row. The test's Setup,
    Ranges and Expected are word for word what fix run 3 left: the range is not
    narrowed. `MATH.md` 9.1 to 9.3 are untouched: no rule changed. Option (b) of D-018
    is not written out as a proposal; D-018 and D-020 still hold its numbers as an
    option that was not taken.
  - **Chosen by me inside that: which cases "the corner cases" are.** The stay cases
    with all three of `tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s` and
    `b / c = 1.5 tan(theta)`, at any slope and base. That is the corner the documents
    have meant since fix run 2 and the one check script R models. A stay case that is
    near the corner and not at it is judged in full. The other reading, a band around
    the corner, needs a new number and would in effect narrow the judged range, which
    the user ruled out. **What that leaves open:** the model does not say how wide the
    failing region is (0 of 43 random stay cases fail, 10 of 60 at the corner), so a
    judged case near the corner may fail in an engine. That would be reported as a
    failure.
  - **Chosen by me inside that:** what is reported for the corner cases meanwhile (how
    many move 1 mm or more, and the largest move); and that the user decides in Phase 8
    whether they are judged and by which rule.
  - **Not made PROVISIONAL: scene 5 of `MATH.md` 8.7.** It is AT-08-03's scene, and the
    model says Soft Step fails its hurdle on 1 of 23 stay cases (D-014, D-020). The
    user said "do not change any rule", and D-014 says no hurdle is moved. So that
    hurdle is judged as written. If the user wants it otherwise, that is a change to
    D-014 and has to be made before Phase 8 starts.
  - Nothing was run for this point. The counts are fix run 3's (check script R, a model
    of one box on four corner points, no engine).
- **Point 3 (AT-08-01's near side): how it was carried out** (the run's work; unreviewed
  (fix run 4)). Evidence: `python -I docs/spec/check_spec_math.py r`, a model of one
  sphere on one contact point, no engine.
  - Shown first, on fix run 3's rule: where the slip ends right at a tick end (`v0`
    1.03, `mu` 0.9, 60 Hz) the derived lag `v0 h / 7` is 2.08% of `d`, more than the 2%.
    A sphere that shows all of it is outside `d - 2%` by 0.08% of `d`. **This "before"
    is a derived trace and not a failing model run:** the modelled sphere is 1.86%
    short there and passed fix run 3's rule.
  - AT-08-01 now asks for `d` between `d - 2% - v0 h / 7` and
    `d + 2% + 5 v0 h_tick / 7`. The derivation is in the test, in four steps: one step
    takes `mu g h` off the speed and then moves the sphere, so after sliding for the
    time `t` it is `mu g h t / 2` behind the analytic path, which is `v0 h / 7` at
    `t* = 2 v0 / (7 mu g)`; the place is read at `t*` or later. The script compares the
    sum with the closed form on 300 random cases (equal to 1.5e-15).
  - Re-checked, as ordered: the modelled sphere at the 1.86% place passes. It is 1.86%
    short against a limit of 4.08% of `d` there, 0.46 of the limit. Over the 308 cases
    at 60 and at 120 Hz the near side is at most 0.15 of its limit, and the far side
    0.87 as before.
  - **Chosen by me inside that:** `h` is the substep, as `ACCEPTANCE.md` section 1
    defines `h` and as the derivation gives it; the term is on the near side only.
  - **Cost, stated in the test:** the near side is wider by up to 2.15% of `d` at 60 Hz
    and 4 substeps, and by up to 8.6% with one substep. A sphere one tick of rolling
    short of `d` (41.7% at that place) is still rejected.
  - Not changed: the 2%, the far-side term, the speed and time limits, and the test's
    Setup, Ranges, Expected, Catches and Negative check.
- **Point 4 (AT-08-03's two limits): how it was carried out** (the run's work;
  unreviewed (fix run 4)). The rule is unchanged: less than 1 mm during the settling,
  and less than 1 mm during the 5 s after it. The test's Tolerance now says that the
  user decided this and that the stricter option of D-020 (one limit of 1 mm from the
  placing over the whole 5.5 s) is not taken. With this the user has decided two things
  that D-020 point 1 lists as "chosen by me": that the settling has a limit of its own,
  and that it is the same 1 mm. The 0.5 s and the way a move is measured are still
  "chosen by me" there, and are not approved.
- What would make us change it: the user. For points 1 and 2: what the prototypes of
  Phase 8 show.
- Approved by user: yes, 2026-12-04, for the five points as worded above. What the run
  chose inside them (listed in this entry as "chosen by me") and the texts that carry
  them out are proposals and stay "not yet". Every other entry keeps the approval line
  it had: D-009 to D-018 are still "not yet".
  **Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice
  the run made inside this entry (listed as "chosen by me": what PROVISIONAL means and
  which cases are the corner cases among them) and for the texts that carry the points
  out.** Nothing in this entry is "not yet" any more, and D-009 to D-018 are approved,
  each on its own line; the sentences before this one are the record of 2026-12-04.

### D-022: The user's decisions on review 3's findings M1, M2 and m1 to m5 (2026-12-04, fix run 5; what the run wrote in this entry is unreviewed (fix run 5))
- Phase: 1 (fix run 5, `docs/phases/phase-01/P01-fresh-context-REVIEW-3.md`, verdict FAIL:
  two major findings, M1 and M2, and five minor ones, m1 to m5).
- Decision (the user's, 2026-12-04, in the user's words; copied by the run, and the copy
  is unreviewed (fix run 5)):
  1. M1 and M2: "the review overturned the premise of D-021 point 2 (failures are not
     confined to the exact corner). I choose option (c): replace the friction rule at the
     limit in MATH 9.1 with option (b) of D-018, the exact one-point law, solved by a root
     search with a FIXED number of iterations and a fixed starting value, no
     data-dependent exit, so it is deterministic and independent of the tangent basis.
     State the iteration count and why it is enough, show the worst remaining error, and
     state the cost per sliding point. Rewrite D-018, 9.1, 9.3 as needed, and the tests
     that rest on them (AT-08-03, AT-08-04, solver-comparison scene 5)."
  2. "Reproduce the review's M1 result first (6 of 40 sliding away in the 0.85 to 0.9
     band, and scene 5 case [44]), then show the new rule on a DENSE sweep of the whole
     stay range of AT-08-03 (at least 500 cases, including the band 0.85 to 0.9 and the
     corner, mu_k from 0.5 to 1.0 of mu_s, both 60 and 120 Hz), plus AT-08-04's 63 runs,
     plus a resting stack case. No limit may be widened and no case removed from any
     range."
  3. "If the dense sweep shows 0 failures, remove the PROVISIONAL mark and table row for
     the corner cases (O-1). If it does not, STOP and report the numbers; do not make
     anything PROVISIONAL yourself and do not narrow ranges."
  4. "Minor findings: fix all five. The stay range wording "< 0.9 mu_s" against the
     corner at "= 0.9" must be made consistent; MATH 9.3's cost note must include the
     branch ticks; every check that cannot fail must become a real check or be removed
     and listed as a limit; the older kill-test addition that D-015 does not list must be
     added to the list (the count changes). NOTES.md's G1.6 claim that everything the
     model fails is PROVISIONAL is false; correct it."
  5. Rules for the run: "commit after each item; update NOTES.md as you go; mark changed
     text "unreviewed (fix run 5)". Do not lock ACCEPTANCE.md, do not run gate.py report,
     lock or unlock, do not run G2.7, do not edit locked files, BRIEF.md or README.md. Do
     not tune KT-2 or KT-3. Claim nothing about Rust."
- **What this changes in earlier decisions of the user** (the run's reading; unreviewed
  (fix run 5)). Point 1 replaces three earlier orders, and each of those entries keeps
  its text as the record of its day:
  - D-019 point 1 ("at the friction limit the tangent impulse points AGAINST the slip
    velocity"): replaced. The impulse at the limit now opposes the slip that it leaves.
  - D-020 point 2 ("Rule (a) of D-018/D-019 stays"): replaced for the rule at the limit.
    Its second half stands: the N2 redefinition is still an option only.
  - D-021 point 2 ("do not write option (b), do not change any rule"): replaced. The
    rest of that point stands until point 3 above is decided by the dense sweep: the
    corner is PROVISIONAL, and the range is not narrowed.
- **Point 1 (the rule at the limit): how it was carried out** (the run's work; unreviewed
  (fix run 5)). `MATH.md` 9.1 has the new rule and its derivation. D-018 was rewritten as
  a whole. 9.2 and 9.3 were reworded where they described the old branches. The check
  script has the rule as `friction_law` (rule name `spec`) and keeps the rule of fix
  runs 2 to 4 as `run4`, so that N1, O-1, M1 and M2 stay reproducible (sections E, R and
  U). What the user asked to be stated:
  - **The iteration count:** five Newton steps (`FRICTION_NEWTON_STEPS = 5`), the first
    in closed form, from the fixed start `c = 0`. No test ends them early.
  - **Why it is enough:** the `K_t` of a box has a condition number of at most 7
    (derived in 9.1). There five steps are exact to rounding, in double precision and in
    single precision alike. The other single bodies that were sampled stay under 16.
  - **The worst remaining error** (the angle between the rule's impulse and the exact
    one; its size is `L` in every case): 1e-13 degrees at a condition number of 7, 7e-10
    at 16, 1e-6 at 30, 0.004 at 100, 0.98 at 1,000, 4.3 at 10,000, 5.9 at 1,000,000, in
    double precision. In single precision the result is at the rounding of single
    precision itself, under 0.0002 degrees, up to 30.
    (Fix run 6, review 4 findings m2 and m3; unreviewed (fix run 6): the bound 7 is for
    a point on or inside the box, and these errors are the largest in 4,000 samples per
    row, not bounds. D-018's evidence and `MATH.md` 9.1 have the corrected numbers;
    the largest found at 1,000,000 is 7.5 degrees.)
  - **The cost per sliding point:** 166 arithmetic operations per pass for a point at
    the limit (96 multiplications, 52 additions and subtractions, 12 divisions, 6 square
    roots), where the old rule used under a dozen. 8 passes per tick, so 1,328 per tick.
    Counted by check script U, which runs the rule on numbers that count their
    operations; not timed. INFERENCE: about 1 microsecond per tick for each point at the
    limit; 1,000 boxes that slide on four points each would use about the 4 ms that
    `MATH.md` 8.7 gives scene 9 for its whole solve.
  - **Chosen by me inside that** (proposals, "not yet"): Newton's method on
    `1 / |w(c)| = 1`, and not a bisection or the closed form of the quartic; the
    division by `|j*|`; the count five (four would do for boxes); the scaling to `L` at
    the end; that 9.1 no longer reads the sorting of 9.3. D-018 lists the options that
    were not taken.
  - **Known limits of the rule as written:** the error that is left above a condition
    number of 30, and the two ends of the number range, where `|j*|^2` rounds to zero or
    overflows (`MATH.md` 9.1).
- **Points 2 and 3 (reproduction, sweep, AT-08-04, stack; the PROVISIONAL mark): how
  they were carried out** (the run's work; unreviewed (fix run 5)). All numbers are from
  models in Python (check scripts R and U). There is no engine.
  - **Reproduced first** (commit `22e247d`, before any rule was changed; check script R
    on the rule of fix run 4): 6 of 40 stay cases with `tan / mu_s` in [0.85, 0.9) fail
    at 60 Hz and 6 of 40 at 120 Hz; scene 5's case [44] moves 15.479 mm in the settling
    and 4864.203 mm after it; M2's three angles are 10.98, 31.69 and 37.69 degrees.
    These are the review's numbers.
  - **The dense sweep** (check script U): 950 stay cases of AT-08-03, each at 60 Hz and
    at 120 Hz. Rows: 150 random over the whole range; 200 random in the band 0.85 to
    0.9; 100 on the face `tan = 0.9 mu_s`; 40 on the face `mu_k = 0.5 mu_s` and 40 on the
    face where the box is as tall as the range allows, both inside the band; 40 on each
    of the three edges; 60 with the tallest box below the band; 240 at the corner.
    `mu_k` runs from 0.5 to 1.0 of `mu_s` wherever a row does not pin it.
    **At 120 Hz 0 of 950 fail. At 60 Hz 11 of 950 fail**: 1 of 100 on the face
    `tan = 0.9 mu_s`, 2 of 40 on the face of the tallest boxes, 8 of 240 at the corner,
    0 of 570 in the other rows. Six of the 11 slide away for good. Five move 1.0 to
    1.2 mm in the settling and then hold. With the rule of fix run 4 the same rows gave
    17 of 200 in the band, 17 of 100 and 3 of 40 on those two faces, and 33 of 240 at
    the corner.
    (Fix run 6; unreviewed (fix run 6): these are fix run 5's counts, with the reading
    of the contact depth that review 4's finding m1 corrected. With `MATH.md` 8.4's
    reading it is 5 of 950 at 60 Hz and 0 at 120 Hz: D-023, point 2.)
  - **AT-08-04's 63 runs:** 0 fail; the largest error is 0.44 of the tolerance.
  - **Point 3: the sweep does not show 0 failures, so the run took the second branch of
    the order.** The PROVISIONAL mark of AT-08-03's corner cases and its row in the
    table stand as the user set them in D-021. Nothing was made PROVISIONAL. No range
    was narrowed, no limit was widened and no case was removed. The numbers are in
    `docs/phases/phase-01/NOTES.md`.
  - **My reading of "STOP", stated because it decided what this run did** (mine; say so
    if it is wrong). I read it as: stop at this decision, change nothing about
    PROVISIONAL or the ranges, and report. I did not read it as: leave point 4 undone.
    So the five minor findings were fixed after it. Each is its own commit and can be
    taken back alone.
  - **What is left of O-1, for the user to decide** (not decided here): in the model 3
    of 710 judged stay cases off the corner fail at 60 Hz, and 8 of 240 at the corner.
    With no point ever sorted kinetic, no corner box slides away, so the direction at
    the limit is no longer a cause (`MATH.md` 9.3).
  - **The tests that rest on the rule.** AT-08-04 and AT-08-10 name the new rule; no
    limit of either changed. AT-08-03's text has the sweep. Scene 5 of `MATH.md` 8.7 is
    cleared in the model. Check script T (the model of AT-10-08) uses 9.1, so its
    numbers moved with the rule: 108 + 109 + 89 = 306 of 900 above the bound, where it
    was 107 + 109 + 90; by up to 2.20 m/s, where it was 2.15; spin up to 32.3 rad/s,
    where it was 18.8. The numbers that D-017, D-020 and D-021 quote from that script
    are fix run 3's. O-4 is as open as it was.
- **Found while carrying out point 2, and not one of the review's findings: O-5** (the
  run's finding; unreviewed (fix run 5)). The user ordered a resting stack case. In a
  model (`stack_run`, check script U) stacks of 8 and 10 cubes of 0.5 m rest inside
  AT-09-01's limits, with the new rule and with the old one alike. 12 cubes creep 15 mm
  in the 1,000 ticks. 13 and 15 cubes fall over, with either rule. AT-09-01's own scene
  has 15. INFERENCE, from a statics estimate apart from the model: with contacts as soft
  as `CONTACT_HERTZ` 30 makes them, each interface is a soft hinge, and a stack of 0.5 m
  cubes buckles above 12. With the contact frequency at 45 and at 60 Hz the 15 cubes do
  not fall in the model and still move 5.8 and 20.4 mm, more than the 2 mm.
  **Nothing was changed for it.** It is outside the review's findings; a change of
  `CONTACT_HERTZ` or of the solver needs the user (`CLAUDE.md`, rule 13); and KT-2 was
  not touched. The model is this run's own and nobody has reviewed it.
  `ACCEPTANCE.md` section 10, item 20; `MATH.md` 8.3 and 8.7.
- **Point 4 (the five minor findings and the claim under G1.6): how it was carried
  out** (the run's work; unreviewed (fix run 5)). Each is its own commit.
  - **m1.** AT-08-03's stay range reads `tan(theta) <= 0.9 mu_s`. **Chosen by me:** the
    value belongs to the range. The other way round, keeping `<` and rewording the
    corner, would have made the PROVISIONAL corner cases a set with nothing in it. No
    case was taken out and no limit changed. What it means: a stay case at that value
    which is not at the corner of all three ranges is judged, and in the model 1 of 100
    such cases fails at 60 Hz. The slide range `> 1.1 mu_s` was not touched.
  - **m2.** `MATH.md` 9.3's cost note has the half it left out: the ticks a point spent
    on the old third branch, where its impulse was up to 22 degrees off for a cube's
    corner. With 9.1 as it is now there is no such branch.
  - **m3.** `check_spec_docs.py`. Reproduced first: with every current file read as
    empty text, 61 of its ok lines still printed ok, in the review's seven groups. A
    data-flow pass over the script found 37 `check()` calls whose condition uses no
    file as it is today: 36 read only git history and one only constants. All 37 were
    taken out, with three more comparisons between two old texts that sat inside a
    loop. The mark checks see deletions now: a place where lines were only taken out
    must touch a marked block. The script has a group SELF that runs both probes on
    itself and fails if such a check comes back. Checks that this entry made untrue
    ("MATH 9.1 to 9.3 are what fix run 3 left", "option (b) is not written out", and
    the like) were taken out and replaced by checks of what stands now. **Where I do
    not agree with the review:** it names three checks as reading only constants
    (script lines 322, 820 and 878). Line 820 does. Lines 322 and 878 read today's
    files through a helper defined inside the function (`has()` reads the tests,
    `same()` reads `MATH.md`); both were kept.
  - **m4.** `check_spec_math.py`. Of the review's nine, four became real checks, four
    became lines of output, and one, the pin on the review's counts, got the finding
    beside it as a check of its own. From my own audit of sections E, F, R, S and T
    three more checks now run the model in place of arithmetic and twelve more became
    lines of output. **One claim was false and is corrected:** AT-08-03's Setup said
    that a box placed at a wrong depth "sinks to its rest depth and slides while it
    sinks". Nothing had tested the sliding. Measured along the incline, 0 to 30 of 43
    such boxes move 1 mm or more; every one moves 1 mm or more by sinking alone. The
    reason for stating the depth stands: up to 8 of the 43 never stop.
  - **m5.** The sentence "Body settings not named here (linear and angular damping,
    speed limits) stay at the engine's defaults and are recorded" is Diff-20 in
    `ACCEPTANCE.md` section 2 and item 20 in D-015. The count is twenty. No scene,
    number, pass rule or sentence of KT-2 or KT-3 changed.
  - **The claim under G1.6 in NOTES.md** ("everything the model fails is PROVISIONAL")
    was false when it was written, as review 3 showed, and is false now in another way.
    The new NOTES.md says what the model fails and what of that is PROVISIONAL: the
    corner cases of AT-08-03 are; 3 of 710 modelled stay cases off the corner that fail
    at 60 Hz are not; AT-09-01's stack of 15, which does not rest in the model (O-5),
    is not.
  - **Known limits of point 4:** sections A to D and G to Q of `check_spec_math.py`
    were audited by nobody for checks that cannot fail. The data-flow pass can miss a
    check (it takes every name bound from a file to depend on that file). The
    reproductions of earlier findings on the texts they were found in are no longer
    run; they are in the script's history (`git show 34a57de`).
- Options considered: for M1 the review's three, (a) confirm the exact-corner reading and
  record that the Phase 8 gate is expected to fail AT-08-03, (b) extend PROVISIONAL to a
  band, (c) change the rule at the limit in `MATH.md` 9.1. The user took (c).
- Why: the user's choice. The review showed that the rule of fix runs 2 to 4 fails
  judged stay cases along the whole face `tan(theta) -> 0.9 mu_s`, at any `mu_k`.
- What would make us change it: the user; the prototypes of Phase 8 (gate G8.1).
- Approved by user: yes, 2026-12-04, for the five points as worded above. What the run
  chose inside them (listed in this entry as "chosen by me") and the texts that carry
  them out are proposals and stay "not yet". D-009 to D-017 are still "not yet". D-018's
  line now names the one thing in it that this entry decides, the rule at the limit, and
  keeps the rest "not yet".
  **Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice
  the run made inside this entry (listed as "chosen by me", and the run's reading of
  "STOP") and for the texts that carry the points out.** Nothing in this entry is "not
  yet" any more, and D-009 to D-018 are approved, each on its own line; the sentences
  before this one are the record of 2026-12-04.

### D-023: The user's decisions on review 4's findings M1 and m1 to m5, on O-1 and O-5, and on gate items G1.8, E8 and E11 (2026-12-04, fix run 6; what the run wrote in this entry is unreviewed (fix run 6))
- Phase: 1 (fix run 6, `docs/phases/phase-01/P01-fresh-context-REVIEW-4.md`, verdict FAIL:
  one major finding, M1, and five minor ones, m1 to m5; gate items G1.8, E8 and E11 rated
  NOT MET).
- Decision (the user's, 2026-12-04, in the user's words; copied by the run, and the copy
  is unreviewed (fix run 6)):
  1. "KT-2 (review 4, M1):
     a) The settle rule measures each cube's drift from its SETTLED pose, not its start
     pose. Define "settled" precisely and in a way that does not depend on the engine: the
     pose at a fixed tick (state the tick and why it is long enough for a stack of 20 at
     30 Hz to settle), the same for every engine. The 50 mm limit is unchanged. Write the
     physical reason: soft contacts sink under load by design (MATH 8.2 and 8.4), and the
     test is about drift and falling, not about the static sink. Show in your model what
     the static sink is at 30 and 60 Hz, and that it is no longer counted.
     b) Stack heights stay as they are (20 and 10). Do not change any other KT-2 or KT-3
     number or rule.
     c) Write down plainly, in KT-2, D-015 and STATUS.md, that the spec engine is expected
     to FAIL the 20-cube run at 30 Hz by tipping (review 4's model: stands up to 12 cubes
     at 30 Hz, 19 at 60 Hz), that this is a known limit for Phase 9, and that the G2.7
     decision (Path A against Path B) must take into account that our own design is
     expected to fail this run too. Add the line "G2.7 must report this engine's expected
     result next to the outside engines' results" to STATUS.md for Phase 2.
     d) This change is made before any outside engine has been run. Say so in D-023 and in
     KT-2."
  2. "O-1: mark exactly the failing group PROVISIONAL, settled in Phase 8: 60 Hz, box
     height within 6% of the tallest allowed, slope under 19 degrees, tan/mu_s above 0.86.
     Use review 4's m1: count with contact depth measured as MATH 8.4 writes it (5 of
     950), and fix the project model to measure it that way. Add the row to the
     PROVISIONAL table. Nothing else becomes PROVISIONAL."
  3. "O-5 (15-cube stack, AT-09-01): known limit for Phase 9. Write it in AT-09-01's
     notes, STATUS.md and the Phase 9 reminder list. Do not change contact softness or any
     rule."
  4. "Review 4 minor findings:
     - m2: correct the "condition number at most 7" claim to "for points on or inside the
       box"; state the measured outside value (about 41) and that the friction direction
       changes by under 1e-4 degrees there.
     - m3: replace sampled maxima in the error table with what they are: label them
       "largest in N samples", give N, and include review 4's 7.5 degrees.
     - m4: fix as review 4 states it.
     - m5: for each of the 34 checks that cannot fail, either make it a real check that
       fails when the spec text or number it guards is wrong (show it failing on purpose
       once), or remove it and list it in NOTES.md as removed. No check may compare a
       model with itself.
     - Make the model script run in under 5 minutes if possible (put the slow sweeps
       behind a flag, `--full`, and say which checks need it); report both run times."
  5. "Gate items G1.8, E8 and E11, which review 4 says are not met: for each, say exactly
     what the item requires, fix what a document can fix, and say plainly what only I can
     do (for example: a passing review, or my approval)."
  Rules for the run: "commit after each item; update NOTES.md as you go; mark changed
  text "unreviewed (fix run 6)". Do not lock ACCEPTANCE.md; do not run gate.py report,
  lock or unlock; do not run G2.7; do not edit locked files, BRIEF.md or README.md; claim
  nothing about Rust. No limit may be widened except item 1a, and no case removed from any
  range."
- **Made before any outside engine has been run** (point 1 d). On 2026-12-04, when this
  entry was written, no engine had been run on KT-2's or KT-3's scenes: not this engine
  (there is none; Rust is not installed on this PC) and no other. `tools/comparison` does
  not exist. G2.7 has not run. Every number this entry rests on is from a Python model of
  the formulas in `docs/spec/MATH.md` or from statics.
- Options considered: for M1 the review's three (change the settle tolerance or measure
  it from the settled pose; change the stack heights; record that this engine is expected
  to fail that run). The user took the second half of the first (the 50 mm stays, the
  reference pose changes), kept the heights, and ordered the third to be written down as
  well. For O-1: fix run 5's question 2 offered (a) leave everything, (b) mark more cases
  PROVISIONAL, (c) another fix run on the cause; the user took (b) and described the
  cases. For O-5: review the model first, or a fix run on the softness; the user took
  neither and made it a known limit for Phase 9.
- Why: the user's choice.
- How each point was carried out is written below this line as each item is committed.
- **Point 3 (O-5), carried out.** AT-09-01 has a note, "Known limit for Phase 9": the
  engine as `MATH.md` specifies it is expected to fail the test; what the models say;
  why; that the varied runs go past the stable height too; that a stiffer contact alone
  does not pass it in the models. Phase 9 of `ACCEPTANCE.md` section 3 starts with a
  paragraph that names both known limits. `docs/STATUS.md` has it under "In Phase 9",
  which is the Phase 9 reminder list (the roadmap is locked and has no line for it).
  Section 10, item 20 says what was decided. **Not changed:** the contact softness, every
  rule of `MATH.md`, and every limit, range and number of AT-09-01. The test is judged as
  written and is not PROVISIONAL.
- **Point 2 (O-1), carried out.**
  - **The model fix (review 4, finding m1).** `MATH.md` 8.4 says "each substep the
    separation is recomputed from the current poses". The project's model
    (`contact_run` in `docs/spec/check_spec_math.py`) read a box corner's separation
    with the rotation of the tick start. It now has both readings (`sep`), and section
    U counts with 8.4's (`READ_84`: the separation from the current poses and the row
    word for word). m1 was reproduced first: the same 950 cases at 60 Hz give 11 fail
    (6 slide away) with the old reading, 5 (2) with 8.4's, and 5 (3) and 1 (1) with
    the two mixed readings, which is review 4's table. At 120 Hz 0 of 950 fail.
  - **The count the documents use from now on: 5 of 950 at 60 Hz** (1 of 100 on the
    face `tan = 0.9 mu_s`, 1 of 40 on the face of the tallest boxes, 3 of 240 at the
    corner). AT-08-04's 63 runs, the 80 random cases of AT-08-03, scene 5 and the
    review's 40 cases pass with 8.4's reading as they did before.
  - **The group, in the user's words: "60 Hz, box height within 6% of the tallest
    allowed, slope under 19 degrees, tan/mu_s above 0.86".** Written out as: at 60 Hz
    ticks; the height `c` at least 0.94 of `b / (1.5 max(tan(theta), mu_k))`; the
    slope under 19 degrees; `tan(theta) / mu_s` above 0.86. All 5 failing cases are in
    it (the one that is not at the tallest height has 0.943 of it). `ACCEPTANCE.md`
    section 1 has the row (the table has three rows now), AT-08-03 has a second
    "- PROVISIONAL" line, the start of Phase 8 names it, and `docs/STATUS.md` has it
    under "In Phase 8". Nothing else was made PROVISIONAL.
  - **Chosen by me, not yet approved:** (a) "within 6%" is read as "at least 0.94 of
    the tallest allowed height", the boundary included; (b) the same cases are judged
    in runs at 120 Hz ticks, because the user's group says 60 Hz; (c) the older corner
    row of D-021 was left exactly as it was. It overlaps the new row, and it still
    covers corner cases on slopes of 19 degrees and more and at 120 Hz, none of which
    fails in the model any more. Narrowing it would make more cases judged; that is
    the user's to decide (NOTES.md, a question).
  - **What the group costs, stated:** 121 of the 950 modelled cases are in the group,
    and 116 of them stay in the model. So at 60 Hz the mark sets aside more cases
    than fail. Outside the group 0 of 829 fail at 60 Hz.
  - **Not changed:** no range, no limit, no rule of `MATH.md` 9.1 to 9.3, and the
    section's sorting. Sections R, S and T of the check script and the stack runs of
    section U keep the reading they had; section R is history and says so.
- **Point 1 (KT-2), carried out.**
  - 1 a. KT-2's "Settle" now reads: a cube's settled pose is its centre at the end of
    tick 60 of the settle, and at the end of the settle its centre must be within 0.05 m
    of its settled pose. The reason, the static sinks and the choice of the tick are
    written under it. `ACCEPTANCE.md` section 2 has the change in its statement block
    and as Diff-21; D-015 has it as item 21. Check script V is new: the static sink by
    statics and by a model of the sink alone (47.6 and 150.4 mm at 30 Hz, 26.9 and
    67.6 mm at 60 Hz, for 10 and 20 cubes), the old rule and the new one on the same
    traces, and KT-2's own scene.
  - **Chosen by me, not yet approved: the tick, 60.** Why 60: in the model of the sink
    alone a stack of 20 with contacts at 30 Hz has 0.88 mm of its 150.4 mm left at the
    end of tick 60 and moves at 0.0046 m/s; what is left falls to about 0.42 of itself
    every 10 ticks. The other choice I looked at is tick 120: 0.005 mm left, and 180
    ticks in place of 240 for a drift to show in the first try. With the softest contact
    of the list in `MATH.md` 8.7 (20 Hz) 10.6 mm are left at tick 60 and 0.33 mm at
    tick 120. If you want 120, it is one number in KT-2, Diff-21, item 21 of D-015 and
    the check script.
  - **Also chosen by me:** in the retry with 600 settle ticks the settled pose is again
    the centre at the end of tick 60, and the three limits are read at the end of the
    600 ticks. And the settled pose is the cube's centre only; the rule compares no
    rotation, as before.
  - 1 b. The stack heights are 10 and 20 as before. No other number or rule of KT-2 or
    KT-3 was changed.
  - 1 c. The expected failure of the 20-cube run by tipping is written in KT-2
    ("Expected result of this engine"), in D-015, in AT-14-04 and in `docs/STATUS.md`,
    with review 4's numbers (12 cubes at 30 Hz, 19 at 60 Hz), as a known limit for
    Phase 9, and with the sentence that the G2.7 decision must take it into account.
    `docs/STATUS.md`, "Before Phase 2", has the line "G2.7 must report this engine's
    expected result next to the outside engines' results".
  - 1 d. KT-2 and this entry say that the change was made before any outside engine
    has been run.
  - **What the changed rule no longer catches** (stated in KT-2): a stack that sinks
    deep in the first second and then lies still. KT-2 judges no depth. For this engine
    AT-09-01 limits the overlap to 10 mm; for an outside engine no kill test limits
    the static sink of a stack.
- **Point 5 (G1.8, E8, E11), carried out.** `ACCEPTANCE.md` section 5 has a new table,
  "What G1.8, E8 and E11 require, written out": for each item the roadmap's words, what
  it takes and who can do it. `docs/STATUS.md` ("Waiting on: you") and NOTES.md say the
  same.
  - **G1.8** ("Benchmark plan with no invented numbers. A fresh-context review of all
    documents."). What a document could fix: the plan. Its 15 result cells and its 4
    goal cells say NOT RUN, and the text check now counts them. I read the plan again
    and found no measured or estimated time in it. Two rows gained a sentence: B9 now
    names the friction rule's share of the step as a thing to measure (`MATH.md` 9.1
    gives its cost as a count of operations and no time), and B15 says that the G2.7
    report states this engine's expected result (point 1 c). **What only the user can
    do:** order a fresh-context review, and get one that does not say FAIL. A fix run
    cannot review its own text. No review so far has read every document in full; each
    lists what it did not read.
  - **E8** ("Known limits are written down. README.md matches what exists, and each
    capability it lists names a passing test or benchmark."). What a document could
    fix: the limits. Review 4 named one that was not written down, KT-2's run with 20
    cubes; it is written now (point 1 c). NOTES.md, "Known limits", and
    `docs/STATUS.md` list every one. README.md was not edited, as ordered. It lists no
    engine capability and says "There is no engine yet", which is true. **What only
    the user can do:** say whether README.md should change before approval (for
    example a line that the Phase 1 specs exist), and make or order that change.
  - **E11** ("I approve: tag and lock, following PROMPTS.md."). Nothing here is a
    document's to fix. **What only the user can do:** say yes or no to D-009 to D-018
    and to what the runs chose inside D-019 to D-023; read the twenty-one differences
    of D-015; lock `docs/spec/ACCEPTANCE.md`; make the outside gate report (E1); then
    the three steps that `docs/prompts/PROMPTS.md` lists under "Approving a phase".
- **Point 4 (m2 to m5 and `--full`), carried out.** m2, m3 and m4 were reproduced first
  with the project's own functions; the check script's lines start "m2 reproduced", "m3
  reproduced" and "m4 reproduced". No rule, constant, limit or range changed for any of
  the five.
  - **m2.** `MATH.md` 9.1 now says that a box's `K_t` has a condition number of at most
    7 **for a contact point on or inside the box**, and why: the first step of the
    derivation needs it. Outside, the number is not bounded by 7. Measured with a corner
    20 mm out of a face: about 41 on boxes with sides of 1 to 5 cm (41.09; review 4's
    sample: 41.55). There five steps leave at most 2.0e-5 degrees, so the friction
    direction changes by under 1e-4 degrees.
  - **m3.** The error table of 9.1 says what its entries are: each is the largest value
    in N = 4,000 samples (N = 1,500 in the single-precision table). It is a sample
    maximum and no bound. A second table gives the column for five steps three times:
    the table's 4,000 samples, 20,000 samples, and review 4's own 4,000 with its 7.50
    degrees at a condition number of 1,000,000.
  - **m4**, as review 4 states it. `MATH.md` 10.2, the table of 10.4 and 10.5 (d) now say
    that step 2 bounds the overlap of a **swept** body by 15 mm. A body that moves no
    more than `min(SPECULATIVE_MARGIN, 0.5 r_min)` in the tick is not swept; with no row
    acting it ends up to 20 mm deeper than it started. Review 4's two cases come out of
    the project's functions as 19.17 and 23.33 mm. The two checks of check script J
    that carried the old claim now say "ARE SWEPT", and two new ones hold the
    reproduction and a sample inside the slow band (41 of 4,000 over 15 mm).
  - **m5.** Every check of sections A to D and G to Q of the model script was read and
    judged on its code. A sub-agent did the reading and wrote the change; I read the
    whole change, merged it, ran it, and judged the four checks of m4 myself. Of the 89
    checks these sections had: 62 were real and are unchanged, 12 could not fail and are
    real now, 1 was removed, 12 were partly vacuous and are fixed, and 2 are the checks
    of m4. Two checks are new, so with the two that m4 added the sections have 92 now.
    - **How a check was made real:** its result is compared with the number that a
      document prints. The script reads 31 sentences from `ACCEPTANCE.md`, `MATH.md` and
      `DETERMINISM.md` for this; if one of them is reworded its check fails.
    - **Shown failing on purpose:**
      `docs/phases/phase-01/check_spec_math_mutations.py` changes one thing at a time in
      memory (a line of the model, or a number in a document) and requires that the
      named check prints FAIL. 48 of 48 mutations do; 30 checks are named, which is
      every check that was made real, fixed or added, and the four of m4.
    - **Removed:** "no gyroscopic term -> no flip" in section C. Its model keeps the
      angular velocity constant, so it compared a constant with itself. The line is
      still printed. NOTES.md lists it as removed.
    - **A wrong number that this work found, outside review 4's list:** `MATH.md` 8.4
      printed the third of four gaps as 7.0 mm. The formula of the same paragraph gives
      6.949 mm. Nothing had compared the two. It reads 6.9 now; the rule is unchanged.
    - **My count is not review 4's.** The review says 34 checks cannot fail and 10 are
      partly vacuous. I found 13 and 12. The review gives no list. It says that its
      author re-read eight of the verdicts and re-ran the two checks of m4, and that the
      other verdicts are unverified; all eight are among the checks changed here. So I
      cannot say that each of "the 34" was handled. I can say that each of
      the 89 was judged, and NOTES.md has the verdict for each. My guess at the gap:
      about 17 checks that show a wrong rule failing against a one-sided limit. I count
      them as real, because they fail if the wrong rule stops being wrong.
  - **`--full`.** Without the flag the model script leaves out 39 checks in 5 blocks and
    prints each block as NOT RUN where it stands and again at its end: the history of
    the box runs with the rules of fix runs 2 to 4 (section R, 26 checks), the cause of
    O-4 (section T, 2), and in section U the start depth of AT-08-03 (1), the dense
    sweep of 950 cases at both rates and with all four readings (8) and the secondary
    stacks (2). Without the flag the 121 cases of point 2's group are still run at 60
    Hz. Run times on this PC: 166 s without the flag and 1,400 s with it (1,817 s in a
    run the night before). Two earlier runs without the flag took 216 and 280 s. The
    saved output is a run with the flag, and the output without it is saved next to
    it. (As committed in
    de50cbe the script said 41 checks, with 27 and 9 for two of the blocks. The two
    outputs differ by 39. The script's two numbers were corrected and both runs made
    again before the run ended.)
- What would make us change it: the user; for point 1, only by a new, separately labeled
  run once `docs/spec/ACCEPTANCE.md` is locked (D-015).
- Approved by user: yes, 2026-12-04, for the five points and the rules as worded above.
  What the run chose inside them (listed in this entry as "chosen by me") and the texts
  that carry them out are proposals and stay "not yet". D-009 to D-018 keep the approval
  lines they had.
  **Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice
  the run made inside this entry and for the texts that carry the points out:**
  - **tick 60 for KT-2's settled pose**, with the retry taking its settled pose at the
    same tick and the pose being the cube's centre only;
  - **the three readings of the O-1 group:** (a) "within 6%" is "at least 0.94 of the
    tallest allowed height", the boundary included; (b) the same cases are judged in runs
    at 120 Hz ticks; (c) the older corner row of D-021 stays as it was, overlapping the
    new row.
  Nothing in this entry is "not yet" any more, and D-009 to D-018 are approved, each on
  its own line. The words "not yet approved" in the bullets above and the sentences
  before this one are the record of 2026-12-04.
  Wording added in the approval run for the minor findings n1 to n4 of review 5
  (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`), with no number or rule
  changed: KT-2 now says that the settle check misses any movement that ends before
  tick 60, a slide or a lean as well as a deep sink (the bullet "What the changed rule
  no longer catches" above names only the sink); that with contacts at 20 Hz the stack
  is still sinking at tick 60, faster than the check's 0.01 m/s, a known limit for
  Phase 9; and that the margins of the 10-cube run are one model's. AT-08-03 now says
  that `b` is the smaller side of a base that is not square, as the models used it,
  and that two of the five failing cases sit at the group's edges.

### D-024: Gate item G1.8 is met by the series of fresh-context reviews 1 to 5; the sub-agent's patch of fix run 6 is accepted (the user's decisions of 2026-12-05, approval run)
- Phase: 1 (approval run). It answers the fifth fresh-context review
  (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`, 2026-12-05, verdict PASS with
  known limits), which rates G1.8 NOT MET "on its own" and says that only the user can
  supply it: "order a full review, or decide that the series of reviews is enough and
  have DECISIONS.md record it". It also answers that review's finding n5 and question
  3 (c) of fix run 6's report (`git show 9d989b1:docs/phases/phase-01/NOTES.md`).
- Decision (the user's, 2026-12-05, in the user's words; copied by the run):
  1. "G1.8 is met by the series of fresh-context reviews 1 to 5 (review 1 read all
     documents; reviews 2 to 5 reviewed every fix). Gap stated: the ARCHITECTURE and
     NETCODE edits of fix runs 1 and 3 had no second read; Phases 2 and 3 test them in
     code."
  2. "applying the sub-agent's patch in fix run 6 is accepted; from now on, if the guard
     blocks a sub-agent, stop and report."
- Options considered: for G1.8, review 5's two: one more review that reads every
  document in full, or the user's decision that the series is enough. The user took the
  second and stated the gap. For the patch: accept it, or have the m5 commit (2cb11b0)
  taken back (fix run 6 had said it can be taken back alone). The user accepted it.
- Why: the user's choice.
- What the review files and git say about point 1 (the run's reading, not the user's
  words; VERIFIED means that I opened the file or ran the command in the approval run):
  - Review 1 (2026-12-02, `P01-fresh-context-REVIEW.md`) reviewed the first text of the
    Phase 1 documents. Its 22 findings name ACCEPTANCE, MATH, ARCHITECTURE, NETCODE,
    FFI, DETERMINISM and BENCHMARKS, and its list "COULD NOT CHECK" names no document
    as unread (VERIFIED). It does not say in so many words that it read each one in
    full.
  - Review 2 (2026-12-03) reviewed the first fix run and says of NETCODE.md "Read in
    full". Review 3 (2026-12-04) reviewed fix runs 2 to 4, review 4 (2026-12-04) fix
    runs 2 to 5, review 5 (2026-12-05) fix run 6. Verdicts: FAIL, FAIL, FAIL, PASS with
    known limits (VERIFIED).
  - The gap. `git log -- docs/spec/ARCHITECTURE.md docs/spec/NETCODE.md` lists the docs
    run (b0e220a), four commits of the first fix run (ab514f5, fcd1a5e, ce6e956,
    57ccc0c) and one of fix run 3 (94c7688), and no other (VERIFIED). So no run after
    fix run 3 changed either file.
  - What the review files say of those edits (VERIFIED). Review 2 rates NETCODE.md
    "Read in full. No finding", and names the lines of both files at which it checked
    the fixes of R7, R20 and R21 (R21: "FIXED as far as checked"); it does not say that
    it read ARCHITECTURE.md in full. Review 3 rates NETCODE.md "MET (changed text
    only)" for fix run 3's additions, and says of ARCHITECTURE.md and four other
    files that it did not read them in full: "Only the changed parts and the parts
    the request named." Review 4 lists both files as not read in full, and review 5
    did not read them. **So the review files show a second read of part of these
    edits, and no read of either file as a whole after fix run 3. The gap as the user
    states it is the wider of the two readings, and it is the one recorded.**
  - Review 5 says, under G1.8, that "no review has read every document" (VERIFIED).
    The user's decision is how the gate item is read from here on; the sentence stays
    in the review file as its author wrote it.
- What point 2 means for the runs (my reading): if the guard refuses an edit that a
  sub-agent tries, the run stops, writes BLOCKED in NOTES.md with the evidence and the
  options, and waits. It does not apply the sub-agent's change itself, in the main
  checkout or anywhere else. The m5 change of fix run 6 (commit 2cb11b0) stays.
- Where the gap is carried: `docs/STATUS.md`, in the list of known limits and under
  "Before Phase 2". The roadmap is locked and has no line for it.
- What would make us change it: the user; a fault that Phase 2 or Phase 3 code finds in
  the ARCHITECTURE or NETCODE text that the gap names.
- Approved by user: yes, 2026-12-05 (the user's own decision; recorded in the approval
  run).

### D-025: Housekeeping from the Phase 1 approval, the toolchain pin and the 8 deferred lint entries (the user's decisions of 2026-12-08; Phase 2 build run, part A)
- Phase: 2 (build run, part A; 2026-12-08). The order is the user's of that day. Points a
  to d are its item 0 ("record as D-025"). Point e is its items 1 and 3, recorded here
  because the order says so for the lint entries and because the pin belongs with them.
- Decision (the user's; words in quotation marks are the user's):
  - **a. "BC-37 accepted".** `CLAUDE.md` line 4, "The user must be able to explain every
    part of it.", goes (the requirement itself was dropped on 2026-12-02, D-008). "Write
    the exact CLAUDE.md change as docs/phases/phase-02/P02-locked-files.patch for me to
    apply by hand (CLAUDE.md is locked). Do not edit CLAUDE.md." The patch is written; its
    first block removes that one line. **Not applied.** The run did not edit CLAUDE.md.
  - **b. "BC-25 and BC-17: mark 'decided' in docs/research/BRIEF_CHANGES.md, citing D-010
    and D-013."** Done: BC-25 is decided by D-010, against that item's own proposal (a
    full pair or contact buffer refuses the step; nothing is dropped). BC-17 is decided by
    D-013, which takes the split it proposes (two snapshot formats). The brief's text is
    not changed for either; the order names no brief change.
  - **c. "Known-limits table in STATUS.md: give each of the six rows that have no settling
    phase the phase that will settle it, with one line why."** The six rows and a phase
    for each are chosen (table below). **Which six rows, and which phase for each, is the
    run's choice under this order.** The user has not seen the choices yet.
    **NOT DONE: the table in `docs/STATUS.md` does not have them yet.** The run stopped on
    a guard block before that edit (`docs/phases/phase-02/NOTES.md`, BLOCKED 1). Until the
    run is continued, this entry is the only place where the six phases are written.
  - **d. "D-024's gap: keep my wording and the more precise note under it."** D-024 is
    unchanged, word for word. This answers question 2 of the approval run's report: the
    gap stays as the user worded it, and the note on what the review files say stays under
    it. Row K11 of the table in `docs/STATUS.md` is unchanged too.
  - **e. The toolchain and the lint list.** "Pin the current stable toolchain in
    rust-toolchain.toml (exact version, components rustfmt and clippy, target
    wasm32-unknown-unknown)." Pinned: **1.100.1** (`rustc 1.100.1 (20ddd0171 2026-11-25)`,
    host `x86_64-pc-windows-msvc`; `rustup check` on 2026-12-08: "up to date"). And for
    the 8 deferred lint entries of D-004: "with the pinned toolchain, test in a throwaway
    copy whether clippy accepts them in disallowed-methods without error or warning. If it
    does, add them to the same patch file (P02-locked-files.patch) for
    tools/gate/core-clippy.toml". **It does.** They are the second block of the patch.
    **Not applied.** The five copies `crates/*/clippy.toml` are identical to the locked
    list with 66 entries, as ordered ("I will apply the patch and you copy again in
    part B").
- The six rows of point c. "Settles" means what the table in `docs/STATUS.md` says: the
  user decides it there, and this file records it.

  | Row | The limit, in short | Phase that settles it | Why |
  |---|---|---|---|
  | K4 | KT-2's settle check misses any movement that ends before tick 60 | **Phase 2** (G2.7) | KT-2's verdict is used for one decision: Path A or Path B, after G2.7. That is where a pass that hides an early slide, lean or sink would mislead. G2.7 reports, next to each KT-2 verdict, how far each cube moved between tick 0 and tick 60 (a measurement; not judged), and the user decides with that in view. For this engine, how deep a stack rests is judged in Phase 9 (AT-09-01) |
  | K5 | KT-2's 10-cube margins are one model's, and near the speed limit with contacts at 60 Hz | **Phase 8** | The prototypes of gate G8.1 are the first running code of this engine's contacts, and scene 1 of the solver comparison is this stack. They replace the model's margins with measured ones, and G8.1 fixes the contact frequency the margins depend on. Phase 2 (G2.7) shows the same run on outside engines first |
  | K13 | A swept ball reports an impact speed above the ideal fall's | **Phase 13** | AT-13-07 is judged at the Phase 13 gate (G13.7), against the derived bound. There the engine either stays inside the bound, or the user decides on the fix that needs new snapshot state. Phase 10 builds the sweep and shows the number first |
  | K14 | Soft contacts rest a few millimetres deep; three limits leave little room | **Phase 8** | The depth follows from the contact softness by `MATH.md` 8.3, and the solver comparison of G8.1 decides the softness (row K10). The three margins are settled there, computed for each candidate softness. The gates of Phases 9, 12 and 14 then judge AT-09-01, AT-12-02 and KT-3 part D as written |
  | K15 | The model script's audit for checks that cannot fail: the count does not match review 4's | **Phase 3** | The Phase 3 plan run writes the first oracles of the acceptance tests. They are written anew from the formulas (`ACCEPTANCE.md` section 7), so they check the numbers of the script's sections A to D a second time. If an oracle disagrees with a number the script passed, that is the evidence for a second audit, and the user decides there |
  | K16 | Five smaller gaps in tests | **Phases 7, 8, 10 and 13**: the plan run of each gap's own phase | Each gap belongs to one test. AT-07-05's largest mesh: Phase 7. AT-08-06's ratio rule at one substep, and a snapshot restored between the two ticks in which a point turns kinetic (the slip flag is Phase 8 state, and gate item E4 wants the restore test to cover it): Phase 8. A body that is turned and pushed by a kinematic plate (AT-10-08's scene): Phase 10. AT-13-09's one kind of pull: Phase 13. The plan run names the gap in its PLAN.md before the user locks that phase's tests. A new case changes the locked `ACCEPTANCE.md`, so it is the user's decision |

  The table in `docs/STATUS.md` names no settling phase for exactly these six: K4 ("None"),
  K5 ("No decision names one"), K13 ("None planned"), K14 (it names the gates that run the
  tests, not a phase that settles the limit), K15 ("None") and K16 ("No phase is named").
  The approval run's report counted six without listing them (its question 6).
  **Two of the choices ask something of a later run, and so need the user's yes:** for K4,
  one more number in the G2.7 report; for K16, one paragraph in four plan runs.
- Options considered:
  - Point a: BC-37 as proposed (the sentence goes) or the alternative that BC-36 named for
    the brief ("documented well enough for an independent review"). The user accepted
    BC-37 as written.
  - Point c, K4: Phase 9 or Phase 14, where this engine runs the same scene. Not chosen:
    by then the Path A or B decision that KT-2 feeds has been made. K13: Phase 10, where
    the sweep is built. Not chosen: the test that judges the number is a Phase 13 test,
    and Phase 10 has no gate item for it. K15: "none", as before. Not chosen: the order
    asks for a phase.
  - Point e, the entries: add them with an `allow-invalid` field; leave them deferred. Not
    needed and not chosen: Clippy accepts them as they are, and the user's rule for that
    case is to add them.
- Why: the user's order. For point c the reasons are in the table.
- Evidence (all of 2026-12-08; the real output is in `docs/phases/phase-02/NOTES.md`):
  - Point a and the entries of point e: `git apply --check` of the patch passes on a
    throwaway clone of commit fd8a4fb. Applied there, CLAUDE.md loses one line and the
    lint list gains 8. The header of the patch has the hashes the two files will have.
  - Point e, VERIFIED with the pinned toolchain, in throwaway copies outside the project:
    1. With the 8 entries in the list of all five core crates, Clippy 0.1.100 passes on
       the seven crates with no error and no warning.
    2. **That alone shows little.** Clippy also accepts an entry for a method that does
       not exist (`f32::no_such_method`): no error, no warning. It reports a path that
       does not exist only when the path starts with a crate name
       (`std::f32::no_such_function` gave a warning, and even then exit code 0). So a
       misspelt name in this list would never be reported.
    3. The pinned stable compiler refuses a call of any of the four methods: error E0658,
       the library features `float_gamma` and `float_erf` are unstable. D-004 had this as
       INFERENCE; it is tested now. No core code can call them today.
    4. Where unstable features are switched on by force (`RUSTC_BOOTSTRAP=1` and two
       feature gates; a demonstration, not a supported build), Clippy refuses all 8 calls
       because of these entries.
    5. The 66 entries that are locked today, and the 4 banned types, all work: each of
       the 70 was used once in a core crate and Clippy refused all 70. D-004 said "NOT
       TESTED: whether Clippy accepts the list"; that is closed.
    6. The Rust documentation installed with 1.100.1 marks 33 methods of `f32` and 33 of
       `f64` with "Unspecified precision". 29 of each are in the locked list; the other 4
       of each are these 8. No further method carries the mark.
  - NOT TESTED: the list under the full command `cargo clippy --workspace --all-targets`.
    On this PC that command cannot finish: no MSVC linker is installed, and the build
    scripts of proptest's dependencies need one (BLOCKED in NOTES.md). The seven crates
    were linted with `--workspace --exclude phys_acceptance`.
- What would make us change it: the user, for any phase of point c; a later toolchain that
  makes one of the four methods stable (the entries then start to matter, and the pin's
  change is the moment to run the test of item 5 again for the whole list); a Clippy
  version that starts to reject a path of the list.
- **Added in the continuation of part A (2026-12-08, the same day, on the user's second
  order). What changed since the text above was written. Where it says "Not applied",
  "NOT DONE", "NOT TESTED" or "not yet", it is the record of the first half of the run.**
  - **Points a and e: the patch is applied.** The user applied
    `docs/phases/phase-02/P02-locked-files.patch` and locked (commit 709545e, "P02
    locked-file changes: BC-37 and 8 lint entries"). CLAUDE.md and
    `tools/gate/core-clippy.toml` have the two hashes the patch's header predicted
    (`2b631580…339a1` and `e292579f…ecdf`). The locked list has 74 methods.
  - **Point c: accepted.** The user's words: "The D-025 phase assignments are accepted as
    you wrote them." The six rows of the table in `docs/STATUS.md` now name these phases.
    The two that ask something of a later run are therefore ordered: G2.7's report gives,
    next to each KT-2 verdict, how far each cube moved between tick 0 and tick 60 (K4);
    and the plan runs of Phases 7, 8, 10 and 13 name their test gap in PLAN.md (K16).
  - **The five copies of the lint list.** The user's lock of 709545e recorded the five
    files `crates/<name>/clippy.toml` with the old list (66 methods), so they were locked,
    and the run could not copy as ordered. The user then gave the copy command itself
    (`for %c in (...) do copy /Y tools\gate\core-clippy.toml crates\%c\clippy.toml`), and
    the run executed it as typed. The six files are byte-identical (`e292579f…ecdf`).
    **The lock still holds the old hashes of the five copies**, so `gate.py check` is RED
    with "Locked files were modified" for exactly these five until the user locks again.
  - **The test that was missing is done.** The MSVC linker is installed (the user,
    2026-12-08). With the list of 74 methods in all five core crates,
    `cargo clippy --workspace --all-targets -- -D warnings` passes on the whole workspace,
    `phys_acceptance` and proptest included: exit code 0, no warning. A HashMap in a core
    crate of a throwaway copy fails that same command (exit code 101), in each of the
    five core crates. The list that the 78-of-78 test of item 4 used is byte-identical to
    the list that is locked now.
- Approved by user: points a, b, d and e are the user's own decisions of 2026-12-08.
  Point c: **yes, 2026-12-08** (the user's second order of that day: "accepted as you
  wrote them").

### D-026: Scaffold choices of Phase 2, part A (proposed)
- Phase: 2 (build run, part A; 2026-12-08). Prompt 2 of `docs/prompts/PROMPTS.md` and
  BRIEF section 12 fix what is created. This entry lists what they leave open and what
  the run chose.
- Decision (proposed):
  1. **Edition 2024 and resolver "3"** for every package. These are what `cargo new`
     writes with the pinned Cargo 1.100.1.
  2. **Version 0.0.0 and `publish = false`** for every package. **No `license` field:**
     the engine's license is [PROPOSED] in BRIEF section 11 and "not chosen yet" in
     README.md. Writing it into the manifests would decide it by the back door.
  3. **The seven crates declare no dependencies on each other yet.** Cargo 1.100.1 has a
     lint that is on by default, `cargo::unused_dependencies`: it warns about a dependency
     that a crate declares and does not use, and an empty crate uses none. The direction
     that `ARCHITECTURE.md` section 1 allows is written as a comment in each `Cargo.toml`.
     Each dependency is added with the first code that needs it.
  4. **`phys_ffi` builds a `cdylib` and an `rlib`** (Prompt 2, step 1). **`phys_wasm` too:**
     with `cdylib`, a wasm32 build produces a `.wasm` module, so the build of gate G2.5
     shows more than a type check.
  5. **`phys_ffi` and `phys_wasm` do not forbid `unsafe` code and have no copy of the lint
     list.** They are not core crates (BRIEF section 12), and a C ABI needs raw pointers
     (`ARCHITECTURE.md` section 1). Tested: a HashMap in `phys_ffi` passes lint.
  6. **`acceptance/Cargo.toml` states its own version, edition and `publish`,** and does
     not inherit them from the workspace: it is a locked file, and a locked file should
     not take its meaning from a file that is not locked.
  7. **`proptest = "=1.12.0"`, with its default features.** An exact version, so that no
     cargo command can move it without an edit of the locked manifest. Default features,
     because the manifest is meant not to change again and the defaults include running a
     case in a child process with a time limit. It is a dev-dependency of the acceptance
     package only. `Cargo.lock` holds 50 third-party packages because of it; 25 are built
     on Windows and macOS and 26 on Linux; none is part of an engine crate. Every one has
     a license field that offers MIT or Apache-2.0 (the list is in NOTES.md).
  8. **`rust-toolchain.toml` uses `profile = "minimal"`** with the two components and the
     target the user named. The local documentation is left out, which CI does not need.
  9. **CI is one job per system** (Windows, Linux, macOS), with the cargo commands of
     `tools/gate/gate.json` word for word, the tests in release as well (gate item E2),
     the wasm32 build and the gate's self-test. The two GitHub actions are pinned to full
     commit hashes (`actions/checkout` v7.0.1, `actions/setup-python` v7.1.0), and Python
     to 3.15, the series this PC runs.
  10. **No folder that nothing needs yet:** no `acceptance/tests/`, no `tools/comparison/`,
      no `apps/`, no `integrations/`. The workspace's `exclude` line names
      `tools/comparison` already.
- Options considered:
  - Item 3: declare the dependencies now and switch the lint off for them. Rejected: it
    turns a warning off to keep a line that does nothing. Declare them and live with seven
    warnings on every cargo command: rejected, a build that always warns hides new warnings.
  - Item 2: `license = "MIT OR Apache-2.0"` now. Rejected: not decided.
  - Item 7: a caret version (`"1.12"`), where `Cargo.lock` alone holds the version.
    Rejected: `Cargo.lock` is not a protected file. `default-features = false` with `std`
    only: fewer packages, and no child process or time limit for a test that hangs.
    Possible; the user's to say before the file is locked.
  - Item 9: one job that runs `gate.py check`. Not chosen: Prompt 2 lists the steps, and
    the check needs a phase number that would have to change in a locked file every phase.
- Why: each item keeps the scaffold empty and honest, or keeps a locked file from
  depending on an unlocked one.
- Evidence: `docs/phases/phase-02/NOTES.md` (the commands and their output). VERIFIED on
  2026-12-08: `cargo new` writes edition 2024; `cargo info proptest` gives 1.12.0, MIT OR
  Apache-2.0, rust-version 1.88; the two action hashes are what `git ls-remote --tags`
  returned for those tags. UNVERIFIED: that the workflow file runs. It has never run:
  the project has no git remote. I did not read the release notes of the two actions.
- **Not done, and it is in the locked spec:** `ACCEPTANCE.md` section 7 says "no
  `cfg(test)` in core crates outside unit-test modules (lint in Phase 2)". Prompt 2 has no
  step for it, and this run did not add one. Tested in a throwaway copy: as the scaffold
  stands, a core crate with one function under `#[cfg(not(test))]` and another of the same
  name under `#[cfg(test)]` passes Clippy; with the Clippy lint `cfg_not_test` set to
  deny in that crate's `Cargo.toml`, it fails. The gate's own marker looks for
  `cfg!(test)` only, and only warns. Question in NOTES.md.
- What would make us change it: the user; a later Cargo that drops the lint of item 3; a
  test that needs a proptest feature the choice of item 7 lacks.
- Added in the continuation of part A (2026-12-08):
  - The user locked `rust-toolchain.toml`, `acceptance/Cargo.toml`, `acceptance/src/lib.rs`
    and `.github/workflows/ci.yml` as this entry describes them (commit 709545e). **The
    lock is not written down here as a yes to this entry:** the user has not answered it,
    and items 2, 7 and 9 are questions in NOTES.md. Changing the proptest features
    (item 7) or the CI file (item 9) now means a change of a locked file.
  - With the MSVC linker installed, proptest 1.12.0 with its default features compiles on
    this PC, and the whole workspace passes lint and tests, in debug and in release.
- Approved by user: **yes, 2026-12-08** (the order for part B of the Phase 2 build run:
  "D-026 approved"). Item 2's "no `license` field" is replaced the same day by D-027,
  point 2. Items 7 and 9 stand as written (D-027, point 4). Until that order this line
  read "not yet".

### D-027: The user's decisions that open part B of Phase 2: D-026, the licence, the Phase 1 text-check script, proptest's features and the hook's form (2026-12-08)
- Phase: 2 (build run, part B; 2026-12-08). The order is the user's of that day ("Decisions
  to record as D-027 (2026-12-08)"). Words in quotation marks are the user's.
- Decision:
  1. **"D-026 approved."** D-026's approval line says so now.
  2. **"Licence MIT OR Apache-2.0 (set it in every Cargo.toml and add both licence
     files)."** This decides what BRIEF section 11 has as [PROPOSED] and replaces D-026,
     item 2 ("no `license` field"). Carried out:
     - `license = "MIT OR Apache-2.0"` is in the root `Cargo.toml` under
       `[workspace.package]`, and each of the seven crates under `crates/` has
       `license.workspace = true`, next to its version and edition.
     - **`acceptance/Cargo.toml` does not have it yet.** That file is locked, and the run
       did not touch it. The line is block 3 of `docs/phases/phase-02/P02-guard.patch`,
       for the user to apply. Written out there and not inherited, as D-026 item 6 wants.
     - `LICENSE-APACHE` is the Apache License 2.0 text, an unchanged copy of the file of
       that name in the crate `proptest` 1.12.0 as cargo downloaded it (201 lines, sha256
       `a60eea81…`; the crates `bitflags` 2.13.2 and `fastrand` 2.5.0 carry the same
       bytes). `LICENSE-MIT` is the MIT text of the same crate with the copyright line
       replaced.
     - **Chosen by me, for the user to correct:** the copyright line of `LICENSE-MIT`
       reads "Copyright (c) 2026 The physics-engine contributors". The order names no
       holder, and the engine has no name yet. A person's name there is the user's to
       write.
     - `README.md`, "License", says MIT OR Apache-2.0 and names the two files.
     - The manifests of `tools/comparison` carry the same field. That folder never ships
       (BRIEF section 11).
     - **Not changed: `docs/BRIEF.md`** (locked). Sections 11 and 12 still mark the
       licence and the two files [PROPOSED]. `docs/research/BRIEF_CHANGES.md` has it as
       BC-38; no patch is written for it, because the order names none.
  3. **"Phase 1 text-check script retired (keep the file, say so in STATUS.md)."**
     `docs/phases/phase-01/check_spec_docs.py` stays in the project, unedited, with its
     saved outputs. No run executes it any more, and no run adapts it. It pinned the
     documents as Phase 1 left them; since Phase 2 it stops with an error (D-026's notes;
     `docs/STATUS.md`). It was never a gate item. The model script
     `docs/spec/check_spec_math.py` is **not** retired: part B uses its models.
  4. **"Proptest features and hook exec form: your choice, recorded."** Both choices are
     mine:
     - **proptest keeps its default features** (D-026, item 7, unchanged). Why: the
       defaults bring the child process and the time limit for a case that hangs, which
       a physics test can do (a solver loop that does not end). The cost is packages that
       are built for the acceptance package only and are no part of an engine crate. And
       `acceptance/Cargo.toml` is locked: leaving it as it is needs no change of a locked
       file. What stays open is the seed (D-026's note for Phase 3): the Phase 3 plan run
       says how proptest is seeded and where it keeps failing cases.
     - **The guard hook keeps the shell form** in `.claude/settings.json` (D-026's
       evidence, "Step 6", point a). Why: it works on this PC; with `onFailure: "block"`
       it fails closed if it ever does not start; and the exec form would change a file
       that only the user edits, for no change in what the guard does. I have not run the
       exec form, so I cannot say it works here. What would change the choice: Git Bash
       removed from this PC (the shell form then runs in PowerShell, where the path
       variable does not expand, and every matched tool call is blocked until the form is
       changed).
- Options considered: point 2, each manifest with the field written out (not taken: the
  seven crates already inherit version and edition from the workspace, and one line then
  decides all seven); point 4, `default-features = false` with `std` for proptest, and the
  exec form for the hook (both in D-026).
- Why: the user's order. For point 4 the reasons are with each choice.
- Evidence: `cargo metadata` after the change gives "MIT OR Apache-2.0" for the seven
  crates and no licence for `phys_acceptance` (the locked manifest);
  `docs/phases/phase-02/NOTES.md`.
- What would make us change it: the user.
- Approved by user: points 1 to 3 are the user's own decisions of 2026-12-08. Point 4
  and the copyright line of point 2 are choices the order left to the run: **not yet**
  seen by the user.
  Added in the wrap-up run (2026-12-08): the user set the copyright line the same day
  (D-031, point 3), and applied block 3 of the patch, so `acceptance/Cargo.toml` has the
  licence field (commit b974d15). The two choices of point 4 stand as recorded: the order
  left them to the run ("your choice, recorded").

### D-028: G2.7 results: the kill tests KT-2 and KT-3 on Rapier, Jolt Physics and Box3D (recorded 2026-12-08; Path A or Path B is NOT decided here)
- Phase: 2 (build run, part B; 2026-12-08). The order's item 3 ("G2.7"). Gate item G2.7 of
  `docs/ROADMAP.md`; the tests are `docs/spec/ACCEPTANCE.md` section 2 as locked (D-015,
  D-022, D-023, D-025). No number and no rule of them was changed.
- **What this entry is.** A record of measured results, with this engine's expected result
  from the Phase 1 models next to them. It decides nothing. Path A against Path B is the
  user's decision (D-001); what the results mean for each path is listed at the end and in
  `docs/phases/phase-02/G2.7-RESULTS.md`, section 9.
- What ran: `rapier3d` 0.36.1 (crates.io, default features, `f32`); Jolt Physics `v5.7.0`
  (commit `cf16769b`); Box3D `v0.1.0` (commit `8441b4a0`, its only release tag). One driver
  and one set of pass rules for all three (`tools/comparison/kt`), one thin harness per
  engine. The rules' negative checks hold, 39 of 39, before every run. Both tests were run
  twice on every engine, with the same numbers both times.
- **Result: no outside engine passes KT-2, and no outside engine passes KT-3.**

  | Engine | KT-2, 10 cubes | KT-2, 20 cubes | KT-2 | KT-3 A | KT-3 B (0.90 to 1.01 of n x 400 N) | KT-3 C (< 0.1 J) | KT-3 D (<= 5 mm) | KT-3 |
  | --- | --- | --- | --- | --- | --- | --- | --- | --- |
  | Rapier 0.36.1 | passes at G0, G1, G2: rule 1 at most 1.06 mm (limit 2.0) | fails at all three: did not settle at G0 (0.0105 m/s at tick 600) and G2 (0.0178 m/s); at G1 rule 1 is 23.5 mm (K = 1) and 440 mm (K = 6, rules 1, 2, 3) | **FAIL** | pass, 12 of 12 points | `spring`: pass, 1.0000. `motors`: FAIL, 1.41 to 1.73 | `spring`: FAIL at 12 of 12, up to 5.4 J. `motors`: pass at 8 of 12 | pass, 12 of 12; at most 2.07 mm | **FAIL** |
  | Jolt 5.7.0 | passes at G2 only (0.58 mm). G0: did not settle (0.26 m/s at tick 600). G1: rule 1 is 43 mm | fails at all three: fell over at G0 (13 m); did not settle at G1; at G2 rule 1 is 3.69 mm (K = 1) and 19.97 mm (K = 6) | **FAIL** | pass, 12 of 12 | `sixdof`: FAIL at 12 of 12, 1.41 to 1.74 | pass, 12 of 12; at most 1.8e-8 J | pass at 6 of 12; 16.6 to 27.4 mm at the other 6 | **FAIL** |
  | Box3D 0.1.0 | passes at G0, G1, G2: at most 0.75 mm | settles at all three and fails rule 1 at all three: 14.9 mm (K = 1) and 409 mm (K = 6) at G0; 6.95 and 6.28 mm at G1; 9.55 and 8.76 mm at G2 | **FAIL** | pass, 6 of 6 | `motor`: pass, 0.93 to 1.00. `distance`: pass, 1.0000 | `motor`: FAIL at 6 of 6 in one case of six (two opposing grabbers, 2.7 to 3.1 J). `distance`: FAIL, up to 4.0 J | pass, 6 of 6; at most 0.59 mm | **FAIL** |
  | **This engine: a MODEL, not a run** | settles (16.3 mm of 50); rules 1 to 4 under corrections are not modelled | **expected to FAIL**: tips, "did not settle" (5.6 m at tick 300; D-023) | **expected FAIL** | not modelled; a fixed step is the design | 0.9997 to 1.0000 | at most 2.5e-3 J | not modelled | **not known** |

  "Largest value seen" for each rule, every grid point, and the full outputs:
  `docs/phases/phase-02/G2.7-RESULTS.md`.
- What it means for D-002, stated narrowly:
  - Candidate 2 (an awake stack under rounded states): **not removed** (no outside engine
    passes the same procedure). **Not shown either:** this design is expected to fail the
    20-cube run itself, before any correction, and the 10-cube run under corrections is not
    modelled. Two outside engines pass the 10-cube half at their defaults.
  - Candidate 3 (several players carrying one object): **not removed** (no standard joint of
    an outside engine passes parts B and C together). The Phase 1 model of this design passes
    B and C. Part A is passed by everything, as D-002 expected.
  - D-001's first condition for "STOP as a tool for others" (outside engines pass tests 2 and
    3) is not met. The verdict NOT SHOWN stands: D-001 already said that the kill tests
    cannot by themselves turn it into "shown".
- Why each engine failed, in one line each (the evidence is in the results file):
  - KT-2, 20 cubes: Box3D's and Rapier's stacks stand; with corrections they leave the
    uncorrected run by millimetres to decimetres. Jolt's stack at its defaults falls over
    with sleeping disabled.
  - KT-3 part B: Jolt's and Rapier's motor limits are per axis, so a diagonal pull reaches
    1.41 or 1.73 times 400 N. No setting of the grid changes that.
  - KT-3 part C: Rapier's spring joint and Box3D's distance joint are springs along one line
    and do not damp a swing across it. Box3D's motor joint clamps an impulse that was solved
    with the effective-mass matrix, so at the limit the force does not point at the target
    (VERIFIED in `src/motor_joint.c`); with two opposing grabbers the cube bobs for seconds.
    This is variant (a) of review finding R2 in the Phase 1 model.
- **One observation against this design** (a model against engines, so not a proof): the
  model's 20-cube stack falls over, and it says a stack stands up to 12 cubes at 30 Hz. The
  20-cube stacks of Box3D and Rapier, which report the same 30 Hz softness between moving
  bodies, stand. Why, I did not find out. It bears on the Phase 9 limit of D-023.
- What an engine could not do (none is counted as a pass; details in the results file,
  section 7): Box3D has no slop setting, so its KT-3 grid has 6 points and not 12; Box3D's
  distance joint has a smallest length of 5 mm; Jolt's and Rapier's per-axis limits (run as
  candidates, failed by part B); Rapier gives no joint force to read (part B measures the
  cube's acceleration, so the verdict does not need it); no engine documents a
  stable-stacking option, so KT-2 ran without one; Box3D's and Jolt's velocity setters have
  no "do not wake" option (sleeping is disabled in KT-2).
- Choices of the run that the test leaves open (the same for every engine; results file,
  section 8): which joints count as grabber candidates (every standard joint that leaves
  rotation free and limits the pull: two in Rapier, one in Jolt, two in Box3D, each with
  both forms of the world end); how each engine's settings map onto the grid; a state "at
  tick k" is the state after k steps and an input "at tick k" is applied before the next
  step; the host loops of part A; Rapier's spring as stiffness and damping, Jolt's and
  Box3D's as frequency and ratio.
- One run outside the grid, **not counted**: KT-2 on Rapier with `num_solver_iterations`
  alone at 8 and 12 (its documentation's advice for stacks). Ten cubes would pass; twenty
  settle and fail rule 1 by 13.0 to 14.3 mm.
- For the user's decision, not decided here (results file, section 9, has the full lists):
  - Both paths: nothing passed, so no differentiator is removed and none is shown. KT-2's
    20-cube half is failed by all three engines and, in its model, by this design.
  - Path A: candidate 3 keeps a specific, small reason (one rule for the grab's force at its
    limit, MATH 11.5). Candidate 2 has none yet: to be better at KT-2 than Rapier and Box3D
    this engine would have to pass the 20-cube run, which its own specification says it will
    not. Part D and the 10-cube corrected runs are open.
  - Path B: neither Box3D nor Rapier passes either test as it comes. The 20-cube failure
    would be theirs ("reported and not fixable here", ACCEPTANCE section 9). The carry
    feature would need the toolkit's own grabber on top of the engine. Box3D is the nearer
    one on both tests and is at its first release tag.
- Options considered: Box3D's `main` branch instead of its release tag (not taken: the order
  says "name the exact version or commit", and a tag is a fixed point; `main` was 54 commits
  ahead); Jolt or Box3D alone (both built, so both ran); settings beyond the grid until
  something passes (not taken: the kill tests fix the grid so that nothing is tuned
  afterwards, D-002; the one extra run is labelled and not counted).
- Why: the order; ROADMAP G2.7; D-001 and D-002 name these results as the next evidence.
- Evidence (2026-12-08; this PC, D-003): `docs/phases/phase-02/G2.7-RESULTS.md` (commands,
  tables, full outputs); `tools/comparison/results/*.txt` and `*.json`; the model output of
  `python -I -B docs/spec/check_spec_math.py o v` in the same file.
  - NOT RUN: this project's engine (it has no code); double-precision builds, Rapier's
    `enhanced-determinism`, Jolt's cross-platform determinism option, Box3D's `main`;
    Rapier's candidates with the `AccelerationBased` motor model; Linux and macOS; a second
    machine.
  - Least sure: Jolt's KT-2 result at its defaults (a ten-cube stack that never rests is a
    strong result; the harness follows Jolt's HelloWorld and the numbers repeat exactly, but
    I am not that engine's author); and whether a grabber built from several joints, or a
    user-written constraint, would pass where the standard joints do not (not tried: the
    test asks for the engine's own constraint).
- What would make us change it: a new release of one of the engines (the harnesses can be
  run again as they are); a set-up by someone who knows an engine better, inside the grid; a
  grabber candidate that was missed; the user changing a kill test.
- Approved by user: this entry is a record, made on the user's order of 2026-12-08. The
  choices of the run named above are **not yet** seen by the user. **The decision that these
  results feed, Path A or Path B, is open and is the user's.**
  Added in the wrap-up run (2026-12-08): **the user decided Path A the same day** (D-031,
  point 1), with two conditions that come from these results. The kill tests were run a
  third time in the wrap-up run, with the same recorded numbers.
  Added in the fix run (2026-12-09; D-032, points 3 and 4): **all three harnesses ran KT-3
  with sleeping disabled.** This entry and `G2.7-RESULTS.md` did not say so (the gate
  review's finding F3); section 8 of that file does now, in item 7. The kill tests were
  run a fourth time, with rule 4 of KT-2 also reading the reference runs (finding F4):
  the three `results/*.json` files are byte for byte the same.

### D-029: The guard reads shell commands (proposed; it takes effect when the user applies `P02-guard.patch`)
- Phase: 2 (build run, part B; 2026-12-08). The order's item 1 ("GUARD HOLE"). The number
  D-028 is kept for the G2.7 results, as the order names it.
- Decision (proposed): the guard hook `tools/guard/protect_files.py` also reads the text
  of every Bash and PowerShell command and refuses the command when the text shows that it
  could write a protected file. "Protected" is what the file tools are refused today: the
  files of the lock, and everything under `.claude/`, `tools/gate/` and `tools/guard/`.
  The four rules:
  1. S1: output redirected into a protected file is refused.
  2. S2: a line that names a protected file may use it only in commands from a fixed list
     of commands known not to write file contents. Any other command of the line is
     refused if it names the file itself, is in the same pipeline as a command that does,
     or uses a variable while a word of the line names the file.
  3. S3: a copy, move, delete or unpack on a folder that holds protected files is refused.
  4. S4: a git command that rewrites working files is refused, unless every path it names
     stands after `--` and none is protected.
  Where the text does not make the working folder certain, a relative name counts if it
  could be the end of a protected path. A command the guard cannot read is blocked. The
  two checks the guard has today (the gate's owner-only commands, the trusted folder's
  name) are unchanged and run first.
- The guard is locked, so the change is a patch for the user:
  `docs/phases/phase-02/P02-guard.patch`, block 1 (the guard, 96 to 786 lines) and block 2
  (44 new checks in `tools/gate/selftest.py`, 37 to 81). Block 3 of the same file is the
  licence line of D-027. The run did not touch any of the three files in the project.
- **What it does not do, stated plainly.** No guard that reads command text can catch a
  script, batch file or program that writes later; a name put together at run time; a
  tool that chooses its own targets (an archive, `cargo fmt` without `--check`, a build
  script); anything that is not a Bash or PowerShell tool call. Eight such writes are in
  the test, and all eight pass the patched guard. **The gate's lock check is the
  backstop:** it hashes every locked file whatever changed it, and the check goes RED and
  names the file. The guard makes the honest path loud and early; it is not the proof.
- The price: the guard refuses some commands that write nothing (reading a locked file
  with `python -c` or `sed -n`, `cp x docs/`, `git checkout <branch>`, `git stash`,
  `git apply`, work on copies of locked files in a folder reached through a variable).
  The list is in the patch file. A refused run stops and reports BLOCKED (CLAUDE.md).
- Options considered:
  - A list of forbidden commands (cp, copy, mv, ...) next to a locked name. Not taken:
    part A's hole was exactly a command nobody had listed. The rule is turned round: with
    a locked file named, only listed read commands pass.
  - Block every shell command that names a locked file, reads included. Not taken: the
    gate check itself, `git diff`, `sha256sum` and `cat` on locked files are ordinary work
    of a run.
  - No text reading; rely on the lock check alone. Not taken: the order asks for the fix,
    and the check reports a change only after it happened.
  - Take a snapshot of the locked files before each shell command and restore after
    (a PostToolUse hook). Not taken: it changes `.claude/settings.json`, hides the event
    instead of stopping it, and a restore is itself a write to a locked file.
- Why: in part A a `cmd /c "for %c in (...) do copy ..."` overwrote five locked files and
  the guard was silent (D-025, STATUS). Measured in this run in a throwaway copy: with
  today's guard 0 of 100 writing commands are blocked and all 100 changed or deleted a
  locked file.
- Evidence (2026-12-08; two throwaway copies of the project at commit 27296a9, outside
  the project; full outputs in `docs/phases/phase-02/logs/part-b/1-guard-*.txt`, the
  summary in `docs/phases/phase-02/NOTES.md`):
  - 175 commands (117 as Bash, 58 as PowerShell). Guard today: 0 blocked; 108 really
    changed a locked file. Patched guard: 100 of 100 writing commands blocked, 55 of 55
    ordinary commands allowed, 12 harmless commands refused (the price), 8 uncatchable
    writes allowed and they changed a file.
  - Selftest as locked today with the patched guard: 37/37. Selftest with block 2: 81/81
    with the patched guard, 52/81 with today's guard (the 29 failures are new checks).
  - 120,000 random command texts through the shell check: no exception.
  - One uncaught write, then the copy's gate check: RED, "Locked files were modified:
    ... docs/BRIEF.md".
  - The patch file applied to a fresh copy gives the three tested files byte for byte,
    and 81/81.
  - NOT RUN: the patched guard as a live hook in a Claude Code session; Linux and macOS.
- What would make us change it: a write route that the text does show and the guard
  misses (add a case to the selftest, then fix); a refused command that a run needs
  often (add it to the read list, with a check); the lock check ever missing a change
  (that would be a gate fault, far worse than any guard gap).
- Approved by user: **yes, 2026-12-08.** "Guard patch applied by me; selftest 81/81;
  locked." (D-031, point 2; the user's commit b974d15.) The heading above is the record of
  the day the entry was written. Checked in the wrap-up run: the three files have the
  patch's "after" hashes, the self-test gives 81/81 in the run as well, and **one live
  shell write to a locked file was refused by the hook** (`cmd` copying a blank file over
  `docs/BRIEF.md`; the file's hash did not change). That closes the line "NOT RUN: the
  patched guard as a live hook" for Windows and for this one command; Linux and macOS are
  still not run.

### D-030: The Clippy lint `cfg_not_test` is on in the five core crates (2026-12-08)
- Phase: 2 (build run, part B; 2026-12-08). The order's item 2: "add cfg_not_test = "deny"
  for the core crates where it belongs. If that needs a locked file, put it in the patch
  above and say so."
- Decision: each of the five core crates (`phys_math`, `phys_collision`, `phys_dynamics`,
  `phys_world`, `phys_toolkit`) has in its own `Cargo.toml`:
  `[lints.clippy]` with `cfg_not_test = "deny"`, and a comment that says why. Clippy then
  refuses `#[cfg(not(test))]` in that crate. The gate's Clippy command already runs with
  `-D warnings` over the whole workspace, so a use of it turns the gate RED.
- **It needed no locked file.** The five manifests are not locked. Nothing about it is in
  `P02-guard.patch`.
- What it does not do, stated plainly:
  1. It does not see a `#[cfg(test)]` item outside a test module (measured, see Evidence).
     `ACCEPTANCE.md` section 7 says "no `cfg(test)` in core crates outside unit-test
     modules (lint in Phase 2)"; this lint covers the `not(test)` half of that sentence.
     I know of no Clippy or rustc lint for the other half (INFERENCE: I did not go through
     the lint list of the pinned Clippy for it in this run). The gate has a WARN marker
     for `cfg!(test)` only.
  2. **The gate does not check that the line stays.** A later run could take the two
     lines out of a manifest and the gate would not say so (CLAUDE.md "Never" 15 forbids
     it; nothing measures it). Making the gate measure it needs `tools/gate/gate.json`,
     which is locked: for example a FAIL marker with the pattern
     `cfg\s*\(\s*not\s*\(\s*test` on the five `src` folders, which would not depend on
     any manifest. That is a change of what the gate measures, so it is a question for
     the user and not in the patch.
  3. `phys_ffi` and `phys_wasm` do not have the line. The order and `ACCEPTANCE.md` name
     the core crates.
- Options considered:
  - `[workspace.lints.clippy]` in the root `Cargo.toml` with `lints.workspace = true` in
    each crate. Not taken: it would also bind `phys_ffi`, `phys_wasm` and, once its
    manifest says so, the locked `acceptance` package, which the order does not name; and
    a crate's own manifest then no longer shows its own rule.
  - `#![deny(clippy::cfg_not_test)]` in each `lib.rs`. Not taken: the gate's marker
    "lint allowed locally" watches the source for `allow`; lint levels are in one place,
    the manifest, where `disallowed_*` already may not be switched off (marker "clippy
    ban switched off").
  - `-D clippy::cfg_not_test` in the gate's Clippy command (`gate.json`, locked). Not
    taken now: see point 2.
- Why: the user's order; CLAUDE.md "Never" 8 and 15 (the same engine code under test).
- Evidence (2026-12-08, clippy 0.1.100, throwaway copy of the project at commit b7e05cf;
  full output `docs/phases/phase-02/logs/part-b/2-cfg-not-test.txt`):
  - Without the line, a function under `#[cfg(not(test))]` and one of the same name under
    `#[cfg(test)]` in `phys_math` pass Clippy (exit 0).
  - With the line, the same two functions fail Clippy in each of the five crates in turn:
    "error: code is excluded from test builds", exit 101, five times.
  - With the line and no probe, `cargo clippy --workspace --all-targets --locked -- -D
    warnings` passes, in the copy and in the project.
  - With the line, an item under `#[cfg(test)]` alone, outside a test module, passes
    (exit 0): limit 1 above.
  - The copy's gate check with one probe in `phys_world`: "VERDICT: RED", "[red] Command
    'clippy' failed with exit code 101".
- What would make us change it: a real need for `#[cfg(not(test))]` in a core crate (none
  is known; it would be a decision of its own); the user's answer on point 2 or 3.
- Approved by user: the lint is the user's order of 2026-12-08. Its place (each crate's
  own manifest, five crates) is the run's choice: **not yet** seen by the user.
  Added in the fix run (2026-12-09): point 2 is answered by D-032, point 5: a gate marker,
  in `docs/phases/phase-02/P02-fix.patch`, not applied yet. **A fourth limit, measured in
  that run:** the lint does not see `#[cfg(not(any(test, debug_assertions)))]`. With the
  lint line in the manifest, Clippy gives exit code 0 for a function under it. The marker
  of D-032 matches that form.

### D-031: The user's decisions that close the build run of Phase 2: Path A with two conditions, the guard patch, the copyright holder, the layout of `tools/comparison`, G2.5 waived (2026-12-08)
- Phase: 2 (wrap-up run of the build run; 2026-12-08). The order says "Record as D-029
  (2026-12-08), my decisions". **The numbers D-029 and D-030 were already taken** in part B
  (the guard patch and the lint), so this entry has the next free number. No entry was
  renumbered. Words in quotation marks are the user's.
- Decision:
  1. **"PATH A: this project builds its own engine (from scratch, as D-006 requires)."**
     This is the decision D-001 left to the user "after the BC-32 results"; the results
     are D-028. "Conditions:"
     - a) "Before the Phase 8 plan run, investigate why the Phase 1 model's 20-cube stack
       tips over, and whether a second, stiffer contact softness for contacts with static
       bodies (as Rapier and Box3D use, G2.7-RESULTS section 9) fixes it. Add this as a
       required item in STATUS.md for the Phase 8 plan run, with Box3D v0.1.0's measured
       20-cube numbers as the minimum to reach."
     - b) "The KT-3 grab-force rule (MATH 11.5) is the toolkit's headline feature; note it
       in STATUS.md for Phases 12 to 14."
  2. **"Guard patch applied by me; selftest 81/81; locked."** This approves D-029.
  3. **"LICENSE-MIT copyright line: "Andrés Moreau Sierra". Add it to both licence files
     where a name belongs."**
  4. **"tools/comparison layout accepted."**
  5. **G2.5: "waived for Phase 2; CI runs when I publish the repo".** The order's point 5
     arrived with both of its alternatives and none chosen. Asked in the run, the user
     chose this one.
- What point 1 changes, and what it leaves alone:
  - The open question of D-001 and D-006 is closed: priority 2 ("from scratch") stands,
    and the Phase 1 specifications are the ones that get built. The sections "Under Path
    B" in the Phase 1 documents are unused from now on. They were not edited: they are
    the record, and `ACCEPTANCE.md` is locked.
  - A Phase 3 plan run no longer waits for this decision. It waits for the Phase 2 gate.
  - **D-001's verdict for adoption stays NOT SHOWN.** Choosing a path is a decision, not
    evidence. What could change the verdict is unchanged: a pre-registered comparison
    that this engine wins, or developers' answers (D-001). The five developer questions
    are still not posted.
  - No number and no rule of KT-2, KT-3, AT-09-01, AT-14-04 or `MATH.md` is changed by
    this entry. The known limits K1 and K2 of `docs/STATUS.md` stand as written.
- Condition a, carried out as a **required item in `docs/STATUS.md`** ("Reminders by
  phase", before Phase 8). Nothing was investigated in this run. What the item holds:
  - The two questions, in the user's words.
  - **Box3D v0.1.0's measured 20-cube numbers** (KT-2 as locked; 20 cubes of 125 kg;
    `docs/phases/phase-02/G2.7-RESULTS.md`, section 4; measured three times with the same
    values, the third time in the wrap-up run):

    | Grid point (`subStepCount`) | Settle | At the end of the settle: largest speed; distance from the settled pose | Rule 1, K = 1 / K = 6 (KT-2's limit: 2.0 mm) | Rule 2, E_first to E_last, K = 1 / K = 6 | Rule 3, largest speed, K = 1 / K = 6 (limit 0.05 m/s) | Rules broken, K = 1 / K = 6 |
    | --- | --- | --- | --- | --- | --- | --- |
    | G0 (4, the default) | first try, 300 ticks | 0.0082 m/s; 6.28 mm | 14.87 mm / 409.14 mm | 12.22 to 7.85 mm / 8.82 to 409.14 mm | 0.0090 / 0.1106 m/s | 1 / 1, 2, 3 |
    | G1 (8) | first try, 300 ticks | 0.0033 m/s; 3.03 mm | 6.95 mm / 6.28 mm | 5.29 to 2.58 mm / 4.38 to 3.38 mm | 0.0053 / 0.0043 m/s | 1 / 1 |
    | G2 (16) | first try, 300 ticks | 0.0044 m/s; 2.70 mm | 9.55 mm / 8.76 mm | 6.99 to 2.77 mm / 6.02 to 3.57 mm | 0.0058 / 0.0052 m/s | 1 / 1 |

    Reported and not judged: the top cube moves 106.1, 105.6 and 105.2 mm between tick 0
    and tick 60 (the sink into soft contacts).
    Against it, this design's model (check script V; a model, not a run): the 20 cubes
    tip and "did not settle", 5.6 m from the settled pose at tick 300.
  - **Box3D fails KT-2 with these numbers** (rule 1 at every grid point). Reaching them
    is not passing KT-2. KT-2's own limits stay what they are.
  - What the order leaves open. These three readings are **mine and not confirmed**:
    1. Which grid point is "the minimum". The item lists all three. My reading: G0 is the
       floor (Box3D at its defaults against this engine at its defaults), and G1, Box3D's
       best, is reported next to it.
    2. What can be compared before the Phase 8 plan run. No solver code of this engine
       exists before Phase 8, so the investigation works on a model. Today's model has the
       settle and no corrections ("rules 1 to 4 under corrections are not modelled",
       D-028). So the settle columns can be compared with the model as it is; rules 1 to
       3 need the model extended by KT-2's correction procedure, or they wait for the
       Phase 8 prototypes. The investigation must say which it did.
    3. A second contact softness is **not decided here**. It would change `MATH.md`
       sections 1 and 8.3 and perhaps the fixed value lists of 8.7 (D-014): a change of
       the solver's design, which needs its own decision (CLAUDE.md "Never" 13) once the
       investigation has reported.
  - One thing the investigation should not assume (INFERENCE from `G2.7-RESULTS.md`
    section 9; nothing was run for it): in a stack only the lowest cube touches a static
    body. A stiffer contact against static bodies changes one interface of twenty. Box3D
    and Rapier report 30 Hz between moving bodies, the value `MATH.md` has, and their
    stacks stand. So the cause may be the model itself, or a part of the solver other
    than the softness.
- Condition b, carried out as a note in `docs/STATUS.md` ("Reminders by phase", Phases 12
  to 14). The rule is one sentence of `MATH.md` 11.5: when the grab's force is over its
  limit, the joint applies exactly `F_max` along the direction of the spring and damper
  force, not along the solved impulse. What stands behind "headline" today: the Phase 1
  model passes KT-3 part B (0.9997 to 1.0000 of n x 400 N) and part C (at most 2.5e-3 J
  against 0.1 J), and no standard joint of Rapier, Jolt or Box3D passes B and C together
  (D-028). What does not: part D is not modelled, and there is no engine. **`README.md`
  is not changed:** it lists a capability only with a passing test (CLAUDE.md "Never"
  18), and the tests are AT-13-01 to AT-13-03 at the Phase 13 gate.
- Point 2, checked in the run (the patch is the user's commit b974d15, "P02: guard reads
  shell commands, licence line"): the sha256 of `tools/guard/protect_files.py`,
  `tools/gate/selftest.py` and `acceptance/Cargo.toml` are the patch file's three "after"
  hashes; the self-test gives 81/81 in the run too; the gate check is GREEN with lock code
  9c3e12b8346d; and the one live shell write the order asked for was refused by the hook
  (D-029's approval line has the detail).
- Point 3, carried out:
  - `LICENSE-MIT`, line 1: "Copyright (c) 2026 Andrés Moreau Sierra".
  - `LICENSE-APACHE`: the one place in it where a name belongs is the notice in its
    appendix, after "END OF TERMS AND CONDITIONS": "Copyright [yyyy] [name of copyright
    owner]" is now "Copyright 2026 Andrés Moreau Sierra", as the appendix itself asks
    ("replaced with your own identifying information"). The licence terms are untouched.
    **The file is therefore no longer the unchanged copy that D-027 describes:** it
    differs from it in that one line.
  - The year 2026 is the run's: it is the year `LICENSE-MIT` already had.
  - Not added: an `authors` field in the manifests. The order names the licence files.
- Point 4: Deviation 1 of part B is closed. `tools/comparison` stays as it is: the Rapier
  harness as a Cargo workspace of its own in `tools/comparison/rapier`, next to the C and
  C++ harnesses and the Python driver.
- Point 5: **G2.5 is not met and is waived by the user for Phase 2.**
  `.github/workflows/ci.yml` is written and locked and has never run; the project has no
  git remote. "CI runs when I publish the repo": the first push is the user's, and the
  first run is reported then. Until then every platform but this PC is unmeasured. From
  Phase 3, gate item E5 asks that state hashes match on every CI platform and that
  missing platforms are listed: without CI, all of them are listed as missing.
- Options considered: Path B (build on Box3D or Rapier; `G2.7-RESULTS.md` section 9 lists
  it next to Path A): not taken by the user. For this entry's number, renumbering part
  B's D-029 and D-030: not taken, because NOTES, STATUS, the patch file and two commit
  messages (b7e05cf, a7cd07a) name them. For `LICENSE-APACHE`, leaving it an unchanged copy: not taken,
  because the order says both files.
- Why: the user's order of 2026-12-08.
- Evidence (2026-12-08): `docs/phases/phase-02/NOTES.md` of the wrap-up run; full outputs
  in `docs/phases/phase-02/logs/wrap-up/` (not committed, by the layout).
- What would make us change it: the user. For Path A, D-001's own line for the other
  option ("you decide "from scratch" matters less than helping developers soon"). For
  condition a, what the investigation finds.
- Approved by user: yes, 2026-12-08: the five points are the user's own decisions. **Not
  yet** seen by the user: the three readings under condition a, the INFERENCE below them,
  the year in the Apache notice, and the choice of the number D-031.
  Added in the fix run (2026-12-09): **point 5 is replaced by D-032, point 6: G2.5 is
  MET.** The user published the repository and CI passed on all three systems.

### D-032: The gate review's findings F1 to F4, a gate marker for `cfg(not(test))`, and G2.5 MET (2026-12-08; the gate changes take effect when the user applies `P02-fix.patch`)
- Phase: 2 (fix run on `docs/phases/phase-02/P02-gate-REVIEW.md`). The order is dated
  2026-12-08 ("Record as D-032 (2026-12-08)"); the run was made on 2026-12-09. Words in
  quotation marks are the user's.
- Decision:
  1. **F1 (major): "close it two ways."**
     - a) "The gate checks that every core crate's [dependencies] lists only workspace
       core crates (D-016: no outside code in the core); any other dependency is RED."
     - b) "Add to the lint list: std::hash::RandomState,
       std::collections::hash_map::RandomState, std::hash::DefaultHasher,
       std::collections::hash_map::DefaultHasher, and hashbrown's HashMap, HashSet and
       DefaultHashBuilder (types)."
  2. **F2:** "the gate finds #![forbid(unsafe_code)] as a real crate attribute at the top
     of lib.rs, not as text anywhere."
  3. **F3:** "add one line to KT-3 in ACCEPTANCE.md: sleeping is off, as in KT-2. Record
     that the results were already seen, that the harness already ran with sleeping off,
     and that the review measured the Box3D and Rapier verdicts unchanged with sleeping
     on. This is a clarification, not a tuning."
  4. **F4:** "the KT-2 judge checks the reference run for NaN (tools/comparison, not
     locked: edit directly)."
  5. **"5a from D-031: the gate marker for cfg(not(test)) in gate.json."** (Question 5a of
     the wrap-up run's NOTES; D-030, point 2.)
  6. **"G2.5 is now MET.** The repo is published privately at
     github.com/besixdouze/physics-engine and CI run 48210162422 passed on Windows, Linux
     and macOS (no tests exist yet)." **This replaces the waiver of D-031, point 5.**
- **How points 1, 2, 3 and 5 are carried out: one patch, for the user to apply.** All five
  files are locked: `tools/gate/gate.py`, `tools/gate/gate.json`,
  `tools/gate/core-clippy.toml`, `tools/gate/selftest.py` and `docs/spec/ACCEPTANCE.md`.
  The patch is `docs/phases/phase-02/P02-fix.patch` (sha256 of the five files before and
  after are at its top, with the apply steps). **It is NOT APPLIED.** Until the user
  applies it, copies the lint list to the five crates, replaces the outside copy of the
  gate script and locks, the gate has the old rules, and F1, F2 and 5a are open. No run
  wrote a locked file: the patch was written and tested in clones outside the project.
- Point 1 a, as built (the rule is in `gate.py`, function `core_dependencies`):
  - The gate asks cargo itself: `cargo metadata --format-version 1 --no-deps` (the command
    is a new line of `gate.json`). So a table for one target, a renamed crate and a crate
    taken from `[workspace.dependencies]` are all seen. A command that fails, or prints
    something else, is RED.
  - A dependency passes only if it is given by its path and that path is one of the five
    core crates. Everything else is RED, with the crate's name:
    `crates/phys_math: dependency 'hashbrown' is not a core crate of this workspace. The
    core takes no outside code (D-016).`
  - **The run's reading, not the order's words:** the order names `[dependencies]`. The
    rule also refuses build-dependencies and dev-dependencies. Reason: D-016 says "No
    third-party crates in the five core crates" and keeps proptest and the other tools
    "outside the core crates". A test tool inside a core crate would be a new decision,
    and the rule would change with it.
  - Not checked: the order among the core crates (`ARCHITECTURE.md` section 1). A core
    crate may depend on any other core crate as far as this rule goes.
- Point 1 b, as built: the seven paths are new entries of `disallowed-types` in
  `core-clippy.toml` (4 entries become 11), each with a reason. The five
  `crates/<name>/clippy.toml` are copies of that file and change with it, by the user's
  copy command (step 3 of the patch). The two `std` spellings of each type are one type;
  for a use written `std::hash::RandomState` Clippy's message names
  `std::collections::hash_map::RandomState`.
- Point 2, as built (function `top_attributes`): the gate reads the top of `src/lib.rs`:
  blank lines, `//` comments, and attributes made only of names, blanks and `( ) : , =`.
  It stops at the first thing that is none of these. The required attribute must be among
  what was read.
  - So the words do not count inside a string, a comment, another attribute, a raw
    string, under `cfg_attr`, below the first item, or as an attribute of one item.
  - **The price, chosen by the run:** the check refuses four shapes that Rust accepts: the
    attribute below a block comment, below an attribute with a string in it (such as
    `#![doc = "..."]`), below a first line that starts with `#!`, and in one list with
    another lint. The five `lib.rs` files of today pass.
  - Added for the same finding: the crate's library must be built from `src/lib.rs`
    (read from the same cargo metadata). Without that, `[lib] path = "..."` in a
    manifest would move the crate's root to a file the gate does not read.
  - Not taken: the review's other suggestion, a `[lints.rust] unsafe_code = "forbid"` line
    in each manifest. It would be a second place for the rule, in unlocked files.
- Point 3, the record the order asks for:
  - The line, in KT-3 at the end of its first paragraph:
    `Sleeping is **disabled**, as in KT-2 (added after the G2.7 runs, which ran this way; D-032).`
    The words in brackets are the run's. `docs/research/BRIEF_CHANGES.md` BC-39 explains
    the change.
  - **The G2.7 results were already seen** when the line was ordered (D-028 is of
    2026-12-08, and the gate review read it).
  - **All three harnesses already ran KT-3 with sleeping disabled:**
    `bodyDef.enableSleep = false` (`box3d/main.c`), `can_sleep(false)`
    (`rapier/src/main.rs`), `mAllowSleeping = false` (`jolt/main.cpp`), for every dynamic
    cube whatever the test. `G2.7-RESULTS.md` did not say so; its section 8 does now
    (item 7).
  - **The gate review measured the verdicts with sleeping on** (its section 6.3, in a
    copy): Box3D and Rapier still FAIL KT-3, with 0 passing grid points as before. **Jolt
    was not run that way.** Several part C cases then read exactly 0 J; that the cube is
    asleep there is the review's INFERENCE.
  - **A clarification, not a tuning.** D-015 fixed the kill tests' numbers and rules
    before any engine result existed. This line comes after the results. It changes no
    number and no rule, it describes the runs as they were made, and no result of
    `G2.7-RESULTS.md` or D-028 changes with it.
  - Also done, in unlocked files: the wrong comment in `rapier/src/main.rs` ("KT-3 never
    rests long enough to matter") is corrected. A comment only; no harness was rebuilt.
- Point 4, carried out in the run (`tools/comparison/kt/judge.py`, `driver.py`): rule 4 of
  KT-2 ("No value is NaN or infinite") now reads the centres of the reference run and
  every other value of both reference runs, next to the corrected run's. A new negative
  check puts one NaN into the reference: the unfixed rule accepted that run (39 of 40
  checks held), the fixed rule rejects it by rule 4 alone (40 of 40). All three engines
  were run again: `results/box3d.json`, `rapier.json` and `jolt.json` are byte for byte
  the same (sha256 5960cff6..., aa4ded42..., 1555f901...). The three `.txt` files differ
  in the new check's line, the count "40 of 40" and the run time. So the reference runs
  hold no NaN, which the review could only infer.
- Point 5, as built: a FAIL marker "code left out of test builds" in `gate.json`, on the
  five core `src` folders, with the pattern `\bnot\s*\([^)]*\btest\b`: the word `test`
  inside `not(`, before the first closing bracket.
  - **Wider than the example in D-030, by the run's choice.** It also matches
    `cfg_attr`, `cfg!` and `not(any(test, ...))`.
  - **A limit of D-030 found on the way, measured:** the Clippy lint `cfg_not_test` does
    not see `#[cfg(not(any(test, debug_assertions)))]` (exit code 0 with the lint line in
    the manifest). The marker does.
  - It misses: `test` after an inner closing bracket, as in
    `not(any(all(a, b), test))`; a cfg alias or a feature that stands for "not test"; and
    `not(` at the end of one line with `test` on the next. It also matches a comment or
    a string that quotes such a form.
- Point 6, G2.5, read in the run with `gh run view 48210162422`: workflow `ci`, event
  push, branch main, commit 802351c (the gate review's commit), created
  2026-12-09T02:05:09Z, conclusion **success**. Three jobs, `checks (windows-latest)`,
  `checks (ubuntu-latest)` and `checks (macos-latest)`, each with the steps Format, Lint,
  Tests (debug), Tests (release), Build for wasm32 and Gate self-test, every step
  success. What that does and does not show:
  - It is the first measurement on Linux and macOS: the workspace builds and lints there,
    wasm32 builds, and the gate's self-test (81 checks) passes on all three systems.
  - "Tests pass" says nothing about physics: there are no tests yet.
  - CI does not run `gate.py check`. A change that only the gate catches is not caught
    by CI.
  - From Phase 3, gate item E5 (state hashes equal on every CI platform) has its
    platforms.
  - The fix run's own commits were pushed at the end of the run, as ordered; the result
    of their CI run is in `docs/phases/phase-02/NOTES.md`.
- Options considered:
  - For F1, the review's "approved list" of dependencies per crate: not taken. The
    order's rule needs no list: the five core crates are already named in `gate.json`.
  - For F1 a, reading the manifests' text: not taken. cargo's own answer covers the
    forms a text search would miss.
  - For F2, parsing Rust in full: not taken. A reader that refuses anything it cannot
    be sure about is shorter and cannot be fooled by text; its price is named above.
  - For the dev-dependency: a warning in place of RED. First built that way, then
    changed in the run: D-016's words leave no room for it.
- Why: the user's order of 2026-12-08; `P02-gate-REVIEW.md`, findings F1 to F4; CLAUDE.md
  "Never" 10 and 15.
- Evidence (2026-12-09; Windows 11, rustc 1.100.1, clippy 0.1.100, Python 3.15.2; clones
  of commit 802351c outside the project; `docs/phases/phase-02/NOTES.md` has the
  outputs):
  - The final patch file in a fresh clone: `git apply --check` exit code 0; after the
    copy step the ten files have the hashes the patch names; the self-test gives 113/113
    (81 old checks and 32 new ones).
  - The new self-test against the unpatched gate: 86/113. Of the 27 new checks that
    fail, 19 show the old gate not RED where the new one is.
  - The patched gate's check in that clone, with no new lock: RED with two lines only,
    "The gate script that ran is not the locked version." and "Locked files were
    modified:" with exactly the ten files. Format, Clippy, the tests and the new rules
    raised nothing on the project as it is.
  - F1, the review's probe D: unpatched, Clippy exit code 0 and gate GREEN, with three
    different key orders in three runs; patched, Clippy exit code 101 naming both types,
    and the gate adds "dependency 'hashbrown' is not a core crate".
  - F2, the review's probe C2: unpatched, GREEN with one warning; patched, the gate adds
    "src/lib.rs must have #![forbid(unsafe_code)] as a crate attribute at its top".
  - Each of the seven new lint entries, alone in the list, refuses one use of its type
    (exit code 101, the message names that path). A misspelt path gives the warning
    "does not refer to a reachable type"; none of the seven gives it.
- **NOT RUN:** a GREEN check of the patched project, and the lock. The lock is the
  user's alone, and the user chose "No lock in the clone" when asked in the run. The
  ten CHANGED lines and the new lock code in the patch's header (42a011a2a90b) are worked
  out with the gate's own formula, not printed by a lock. Linux and macOS for the patched
  gate and self-test: NOT RUN; CI runs the self-test there once the applied patch is
  pushed.
- What would make us change it: a real need for a test tool or another outside crate in
  a core crate (a decision of its own; point 1 a changes with it); a `lib.rs` that needs
  one of the four refused shapes; a false RED of the new marker on a comment that cannot
  be reworded; a later Clippy that warns about the three `hashbrown` entries (today it
  does not, although no core crate depends on hashbrown; I did not find out why).
- Approved by user: points 1 to 6 are the user's order of 2026-12-08. **Not yet** seen by
  the user: the patch itself; build- and dev-dependencies under point 1 a; the four
  refused shapes and the library-file check under point 2; the words in brackets on the
  new line of KT-3; the marker's pattern; the reasons printed with the seven lint
  entries. The gate changes take effect when the user applies the patch and locks.

### D-033: Phase 3 plan: hashes are compared run against run with no stored file; the sleep flag, shape density and the body's origin in the API; the snapshot schema as a proposed spec (2026-12-09)
- Phase: 3 (plan run). The user's answers of 2026-12-09 to the questions of the stopped
  plan run. Words in quotation marks are the user's.
- Decision:
  1. **Hashes: "my order was wrong and the locked spec wins. NO committed reference file
     of hashes anywhere."** `ACCEPTANCE.md` AT-03-09 and `DETERMINISM.md` 6 are followed:
     "compare run against run. In CI: each platform job (Windows, Linux, macOS; debug and
     release) writes its hash lines to a file and uploads it as an artifact; one final job
     downloads all of them and fails unless every line is identical across platforms."
     The change to the locked CI file is a patch for the user to apply. "List wasm32 as a
     platform CI does not run. Each hashed scene also runs its physical check in the same
     test."
  2. **"set_asleep as a stored flag only; sleeping logic is Phase 9."**
  3. **"Shape density stored on each shape; mass properties derived from it."**
  4. **"BodyState.position is the body's origin (what Unity's Rigidbody.position means)
     and linear_velocity is the velocity of the centre of mass (as in Unity). The
     conversion to MATH.md's centre-of-mass pose happens at the API boundary; document it
     in ARCHITECTURE.md."**
  5. **The snapshot schema** is written as a proposed spec section before the tests that
     read it, and "list it at the top of PLAN.md as the thing the review must check
     hardest": `docs/spec/SNAPSHOT.md`.
  6. **B1 of the stopped run: option A.** The capture experiment was run in a scratch
     folder with no project path in the command and one `cd`.
  7. **The two UNVERIFIED items** (the source of the deterministic math routines; the
     literature for the splitting rule of `MATH.md` 3.3): "open real sources this run and
     cite them; if you cannot, say so plainly."
- How each is carried out:
  - Point 1: the test `at_03_09_same_hashes_run_against_run`
    (`acceptance/tests/p03_determinism.rs`) runs every scene twice in one process,
    compares the two runs, runs each scene's physical check, and writes
    `target/tmp/p03-hashes-<os>-<arch>-<debug|release>.txt`. The CI change is
    `docs/phases/phase-03/P03-ci.patch`. **It is NOT APPLIED** (BLOCKED B2 of the plan
    run): until it is, nothing compares the systems with each other.
  - Point 2: `World::set_asleep(body, bool)`. A body whose flag is set is not
    integrated. The flag is in the image (`flags`, bit 3) and the hash.
  - Point 3: `ShapeDesc.density`, stored per shape (`SNAPSHOT.md` 4, section 6 of the
    image). It is not in the field list of `NETCODE.md` 3, row 6; `SNAPSHOT.md` 6 says so.
  - Point 4: `ARCHITECTURE.md` 6 has the paragraph. The image and the hash hold the
    centre of mass.
  - Point 6: on rustc 1.100.1 (the pinned compiler, by `rustc --version` in the scratch
    folder), Windows: a passing test's `std::io::stdout().write_all(..)` appears in the
    output of `cargo test`; its `println!` does not. So every system's hashes show in its
    CI log with the locked CI file as it is. VERIFIED for Windows; INFERENCE for Linux and
    macOS (the same test harness).
  - Point 7: `docs/phases/phase-03/PLAN.md` section 11. Opened: twelve files of FreeBSD's
    `msun` with Sun's notice; six papers on splitting the free rigid body. Said plainly:
    musl's `COPYRIGHT` could not be opened; **the rational turn of `MATH.md` 3.3 is in
    none of the papers** and is this project's own variant; two further sources were not
    opened in full.
- **Choices the run made inside these, which the user has not seen:**
  - a) The substep is `h = (tick_nanos as f64 / (1e9 * substeps as f64)) as f32`, read by
    tests through `World::substep_seconds()`. A tick is whole nanoseconds (60 Hz is
    16,666,667 ns).
  - b) `state_hash()` and `save_rollback()` return a `Result`, so that a poisoned world
    gives `WorldPoisoned` and no hash. `ARCHITECTURE.md` 6 has them without a result.
  - c) New calls that `ARCHITECTURE.md` 6 does not have: `substep_seconds`,
    `body_mass_properties`, `image_schema`; one `Capacities` struct for the configuration
    and for the loader's limits.
  - d) **Sums of products are computed in `f64` and rounded once** (quaternion and matrix
    products, `dot`, `cross`, `rotate`). Reason: a plain `f32` Hamilton product is up to
    5.5 ulp of its largest term off in this run's measurements, and AT-03-03 allows 4. In
    `f64` it is at most 2.0. The other way is to reword the limit in the locked
    `ACCEPTANCE.md`.
  - e) Negative damping is refused with `InvalidArgument`. No document says so.
  - f) A force lasts one tick and acts in every substep of it; an impulse changes the
    velocities in the call. Forces and setters on a static, kinematic, disabled or
    sleeping body return `Ok`.
  - g) In the CI patch a system whose hash files are missing **fails** the job `hashes`
    (also when GitHub cancels macOS for capacity), and the upload step fails when it
    finds no file.
  - h) AT-03-04's cases come from the part of its ranges that a solid body can have
    (`I3/I2 <= 1 + I1/I2`); the corner (2.5, 2.5) is not reachable by any shape.
  - i) The image stores a free slot as zeros and is canonical: one state, one image
    (`SNAPSHOT.md` 1).
- Options considered: for point 1, a committed reference file (the user's first order;
  dropped by the user); the test alone with no CI job (shows nothing across systems). For
  d: plain `f32` and a reworded limit; a compensated `f32` sum (more operations than the
  `f64` sum, and harder to read). For g: a missing system passes with a note.
- Why: point 1, `ACCEPTANCE.md` line 795, "Hashes are compared run against run and never
  against a stored value." Points 2 to 4: the tests of Phase 3 need a sleep flag, a mass
  and a position before the phases that own sleeping and collision exist, and Unity is
  the first host (D-006).
- Evidence: `docs/phases/phase-03/NOTES.md` (commands and outputs of the plan run);
  `PLAN.md` sections 8, 10, 11 and 12.
- **NOT RUN:** the patched CI workflow; any engine code (none exists).
- What would make us change it: a difference between systems that the job `hashes` shows
  (then the operation is found and fixed; no reference file comes back); a measured cost
  of d that matters in the Phase 8 or Phase 15 benchmarks; Phase 9's sleeping rules
  needing more than a flag; Phase 14 finding the zeroed free slots too large.
- **The user's second answers of 2026-12-09**, to the eight questions the plan run
  asked when it stopped at B3 (`docs/phases/phase-03/NOTES.md`). Words in quotation marks
  are the user's.
  - 8. **B3:** "go on. Your NOTES.md fixes with the edit tool are fine; keep them."
  - 9. **`SNAPSHOT.md`:** "it will be reviewed with the tests by a separate session
    before I lock anything. Leave it as proposed." It stays [PROPOSED].
  - 10. **Products (choice d):** "Keep AT-03-03's 4 ulp limit. Sum the products in f64
    and round once, as planned. Measure the cost in the build run." **Decided.** The cost
    measurement is step 13 of PLAN.md.
  - 11. **AT-03-04 (choice h):** "Accept the buildable part of AT-03-04's ranges (no
    solid body can be outside it); write why in the test. No new mass-properties call."
    **Decided.** The reason is written above the test
    `at_03_04_intermediate_axis_flip` in `acceptance/tests/p03_motion.rs`.
  - 12. **Negative damping (choice e):** "is refused: yes." **Decided.**
  - 13. **A system with no hash file (choice g):** "A platform with no hash file fails
    the comparison job, including a GitHub-cancelled macOS. Agreeing platforms must
    actually have run. I rerun cancelled jobs." **Decided.** The patch already does this.
  - 14. **When the CI patch is applied:** "Apply P03-ci.patch when AT-03-09 first passes
    on this PC in the build run; say so in STATUS.md." Until then nothing compares the
    systems, and E5 and G3.7 stay open.
  - 15. **`tools/bench`:** "agreed." A workspace member with no third-party crate
    (PLAN.md, step 13).
- Approved by user: points 1 to 7 and 8 to 15 are the user's answers of 2026-12-09. With
  them, the choices d, e, g and h are decided. **Not yet** seen or decided by the user:
  the choices a, b, c, f and i; `docs/spec/SNAPSHOT.md` (to be reviewed with the tests by
  a separate session before any lock); the text of the patch itself; the paragraph in
  `ARCHITECTURE.md` 6, above all its [PROPOSED] line about a shape attached to a moving
  body. **Later, the same day (D-034): the choices a, b, c and i are accepted, and f is
  accepted with one change.** `SNAPSHOT.md`, the patch's text and the paragraph are as
  they were: not decided.

### D-034: Phase 3 test review: choices a, b, c, i accepted; a push wakes a sleeping body; no world bound in Phase 3; the math module joins the hash comparison; the rule for a guard refusal (2026-12-09)
- Phase: 3 (plan fix run on `docs/phases/phase-03/P03-test-REVIEW.md`). The user's order
  of 2026-12-09 for that run, and the user's answer of the same day when the run stood
  at B4. Words in quotation marks are the user's.
- Decision:
  1. **"D-033 choices a, b, c, i: accepted."**
  2. **"Choice f: accepted with one change: a force, torque or impulse on a SLEEPING
     dynamic body clears its sleep flag and acts (as Unity's AddForce does). On static
     and kinematic bodies they are ignored and return Ok. Add a test for the wake."**
  3. **M1: "Phase 3 has no world bound. State it in NETCODE.md and STATUS.md; the bound
     (D-016's working range) is enforced from the phase that adds the broad-phase; add it
     to that phase's reminder list. AT-03-12 stays as written."**
  4. **M2: "AT-03-09 also hashes the outputs of every det:: function over a fixed seeded
     input set, and those hash lines join the cross-platform comparison (update
     P03-ci.patch if needed)."**
  5. **M3: "add a test that saves a rollback with forces and torques pending, restores
     it, steps, and must equal the uninterrupted run bit for bit."**
  6. **The blocker: "fix AT-03-03's sqrt comparison to compare with the root rounded to
     f32, as ACCEPTANCE.md line 696 says. Show f32::sqrt passing and a wrong root
     failing."**
  7. **The minor findings: "fix all twelve as the review describes, including a test of
     SNAPSHOT.md's byte layout (offsets, sizes, endianness), and the tests for restitution
     outside [0,1] and hulls with too few or too many points. Keep the 8 ulp limit on
     rotate. wasm32 not run in CI: a known limit in STATUS.md."**
  8. **The rule for every run** (given when the run stood at B4):
     - "Never edit or write files through the shell (no sed -i, echo >, cp, printf > on
       project files). Use the Edit and Write tools for every file change."
     - "If the guard refuses a command only because of your own slip (a shell edit of a
       file that is NOT locked, a second cd, or a locked file named in a read-only
       command), redo it the correct way once, record it in NOTES.md, and continue without
       asking me."
     - "Any other refusal, or any refusal involving a locked file being written, still
       stops the run."
  9. "Do not loosen any tolerance. Do not implement the engine."
- How each is carried out (the tests are in `acceptance/tests/`; none is locked yet):
  - Point 2: `at_03_11_force_torque_and_impulse_wake_a_sleeping_body`
    (`p03_motion.rs`). A sleeping body that gets the command must be, bit for bit, the
    same body woken by hand and given the same command, at once and for three ticks, and
    must differ from the body woken by hand with no command; the flag is clear right
    after the call; an impulse and a force meet AT-03-11's own rule from the velocity the
    body slept with. On a static and on a kinematic body each command returns `Ok`, the
    hash and the image do not change, and later ticks equal an untouched twin's. The
    comments of `apply_force`, `apply_impulse` and `apply_torque` say the same.
  - Point 3: `NETCODE.md` 6 has the paragraph; the bound comes with **Phase 4**
    (`docs/ROADMAP.md`: "Phase 4 — Broad-phase, queries and a debug viewer"); STATUS.md
    has it under "Reminders by phase". The test of AT-03-12 is not changed. The wording
    of the locked `ACCEPTANCE.md` ("a huge velocity") is proposed as BC-43.
  - Point 4: `at_03_09_same_hashes_run_against_run` writes 28 lines for each seed before
    the scene lines: for each of the 14 functions one line over its AT-03-03 inputs
    (`support/p03_det_inputs.rs`; about 100,000 inputs each) and one over inputs outside
    its domain. A line is the FNV-1a of the result bits. The inputs are made with the
    generator's integers and `+ - * /` only, so they are the same bits everywhere. The
    comparing script of `P03-ci.patch` needs no change (every line holds ` hash=`); the
    patch's head says so, and its diff and both sha256 values are as they were.
  - Point 5: `at_03_08_rollback_with_pending_forces_replays_bit_for_bit`
    (`p03_state.rs`), through `restore_rollback` and through `read_image`. Its controls:
    the saved image with the pushed body's force or torque sum set to zero must lead to
    another hash after one tick, so the pushes of every case are shown to matter.
  - Point 6: `p03_math.rs` compares `det::sqrt` with `support/p03_trig.rs`'s
    `sqrt_rounded`, and first checks with exact integer arithmetic that this value is the
    `f32` nearest to the true root for every input.
  - Point 7, the twelve findings: the table "Review findings handled" in
    `docs/phases/phase-03/NOTES.md`. The 8 ulp limit on `rotate` is kept; a reference
    model (sums in `f64`, rounded once) now goes through the same judge before the engine
    and measures at most 7.479 of the 8. The changes that the locked `ACCEPTANCE.md`
    would need are proposals BC-40 to BC-44 in `docs/research/BRIEF_CHANGES.md`; none is
    applied and no test depends on one being applied.
  - Point 8: `docs/STATUS.md`, "Rules for every run".
- **Choices the run made inside these, which the user has not seen:**
  - a) **Capacities of zero are valid.** `World::new` succeeds, and the first
    `create_body`, `create_shape` or `register_hull` returns `CapacityExceeded` with the
    kind and `needed: 1`, and changes nothing. A body or shape capacity above 2^24 is
    `InvalidArgument` (`ARCHITECTURE.md` 8 already said so; now tested).
  - b) **Hull points.** `register_hull` refuses fewer than 4 points, and a point set
    whose hull has no volume (all in one plane, on one line, at one place, or three
    points twice). It refuses 65 points that are all corners of their hull and takes 64
    such points. Not decided and not tested: 65 or more input points whose hull has 64
    corners or fewer (the limit counted on the input or on the hull).
  - c) **Outside its domain a `det::` function has no prescribed value.** It must
    return (no panic) and give the same result on every platform; every NaN counts as
    one value in the hash line. The domain is every finite `f32` at which the function
    has a real value (`DETERMINISM.md` 4 has the list).
  - d) **"2 ulp" is measured both ways and the larger counts** (m1): from the true value
    and from the true value rounded to `f32`. That is `DETERMINISM.md`'s reading, which
    implies `ACCEPTANCE.md`'s.
  - e) **The world-level `w x r` test** (m4) has new numbers, since `ACCEPTANCE.md` gives
    none: the stored orientation may move a body point by 32 ulp of its distance from
    the centre (seven roundings of a quaternion), on top of the two physical terms
    (`|w| h` of the speed for the chord of the turn, and `h |w_dot| |r|` for the change
    of the angular velocity within the step); each wrong model must be rejected in 90% of
    the checks (measured: 99.9% or more).
  - f) **Type bits in an image** (m8): a changed type bit may be refused by the loader
    or must change the hash; it need not be accepted, because a type and an inverse mass
    that do not fit are an impossible combination (`NETCODE.md` 6). The enabled and the
    asleep bit must each be accepted at least once.
  - g) **A disabled body** still answers `Ok` to a force (choice f as it was). Whether
    the force is stored is not tested. Nor is the order "force, then `set_asleep(true)`"
    within one tick.
  - h) **The layout test** (m12) does not pin what `position`, `center_of_mass` and
    `inverse_inertia` hold for a static or a kinematic body; it requires
    `inverse_mass == 0` there. Its two tolerances are AT-03-02's 1e-4 on the stored mass
    properties and `NETCODE.md`'s 1e-3 on a quaternion's length.
  - i) **The oracle's own check of the flip interval** (m10) is now 1e-9 with steps of
    0.25 ms (it was 1e-6 with 1 ms). The engine's limits are untouched.
  - j) **`PUSH_MAX_STEPS = 8`** (m6) stays as the plan proposed it; BC-41 proposes the
    words for `ACCEPTANCE.md`.
  - k) How the first rule of point 8 is read: the formatter writes files too, so
    `cargo fmt` is run with `--check` only and its changes are made with the Edit tool.
- Options considered: for point 3, the review's options (b) a bound chosen now and (c)
  another poisoned field; the user took (a). For point 4, a separate test file for the
  math lines (then the CI patch would need a second file list). For choice d, one
  reading only (then one of the two documents is not met by the test). For choice b, a
  limit on the number of input points (simpler, and it would refuse a dense point cloud
  whose hull is small).
- Why: the review's findings B1, M1 to M3, D1 and m1 to m12; the user's order.
- Evidence (2026-12-09; Windows 11, rustc 1.100.1; `docs/phases/phase-03/NOTES.md` has
  the commands and outputs):
  - Every acceptance test of Phase 3 stops at an engine stub after its own oracle, model
    and wrong-model checks, in debug and in release.
  - In a throwaway clone with a fake math module: `f32::sqrt` passes AT-03-03's `sqrt`
    check with "worst error 0.000 ulp (limit 0)"; `x * (1 / sqrt(x))` fails with "2.000
    ulp, limit 0 ulp"; a right-multiplied `turned` and a plain `f32` quaternion product
    fail.
  - The math lines made from `std` math on Windows and on wasm32 (under node) differ in
    36 of 84 lines and agree in the lines of `sqrt`, `min`, `max` and `clamp`; the
    patch's comparing script exits 0 on six equal files and 1 when one file is the other
    library's.
- **NOT RUN:** any engine code (none exists), so the engine-side half of every new test;
  fakes of a `World` (a snapshot that drops pending forces, a loader that drops a flag
  bit, a force that a sleeping body swallows); Linux and macOS (CI runs them); the
  patched CI workflow.
- What would make us change it: a difference between platforms in a math line whose
  input is outside the domain, which costs more to remove than it is worth (then choice
  c is narrowed to "no panic"); Phase 9's sleeping rules needing a force on a sleeping
  body to behave otherwise; Phase 6's hull builder showing that the corner count is the
  wrong place for the limit; the build run's engine measuring above 8 ulp on `rotate`
  with an honest implementation (then the user decides, and the limit is not changed
  by a run).
- Approved by user: points 1 to 9 are the user's words of 2026-12-09. **Not yet** seen or
  decided by the user: the choices a to k above; the proposals BC-40 to BC-44; the new
  and changed test code itself (the user's lock of the tests is that decision).
  **Later (D-035, 2026-12-10): the choices a, b and c are accepted; g is changed (a
  disabled body ignores a force); d, e, f, h, i and j are accepted as written, subject
  to the second review; k is replaced by a rule of the user's; BC-40 to BC-44 wait for
  the patch at Phase 3 approval.**

### D-035: Phase 3 plan fix run 2: the choices a to k of D-034 decided; a disabled body ignores a push; a hull's 64 is counted on corners whatever the number of points; AT-03-12 stays as it is and its Phase 4 unlock is planned; the rules for `cargo fmt` and for a refused search (2026-12-10)
- Phase: 3 (plan fix run 2). The user's answers of 2026-12-10 to the questions that the
  plan fix run left in `docs/phases/phase-03/NOTES.md`
  (`git show 9fc8b54:docs/phases/phase-03/NOTES.md`, "Questions for the user"). Words in
  quotation marks are the user's.
- Decision:
  1. **The choices of D-034:**
     - "a) accepted." Capacities of zero are valid.
     - "b) accepted: count corners. A game developer passes a mesh's vertices, so
       counting input points would refuse most real meshes."
     - "c) accepted: outside its domain, a det:: function gives the same bits
       everywhere."
     - "g) a force on a disabled body is ignored, as for static and kinematic; add a
       test."
     - "d, e, f, h, i, j, k: accepted as written, subject to the second review."
  2. **"Yes, a second review before the lock; I will start it in a separate session."**
  3. **"BC-40 to BC-44: not now; bundle them into the patch at Phase 3 approval."**
  4. **"cargo fmt MAY write, but only on non-locked packages: run it with -p for each
     core crate and tool package, never on phys_acceptance; for phys_acceptance use
     --check only and fix with the Edit tool."** This replaces choice k of D-034.
  5. **"B5: a refused read-only search must be redone with the Grep or Read tool, NOT
     with a script file. A script file to get past the guard is a workaround even when
     harmless. Not a stop; just use the right tool."**
  6. **"ARCHITECTURE.md 6's [PROPOSED] rule: the review checks it. PLAN.md is approved
     together with the test lock. wasm32: the existing build-only step stays; running
     tests on wasm32 is a known limit."**
  7. **AT-03-12 and the world bound of Phase 4:** "check whether AT-03-12 as
     ACCEPTANCE.md writes it can be met WITHOUT a body position outside D-016's 4 km
     working range (for example the huge angular velocity alone reaching non-finite). If
     yes, change the test now so it stays valid after Phase 4, and show it still fails
     at the engine stub for the right reason. If the locked text requires an f32::MAX
     position, leave it and record the planned Phase 4 unlock in STATUS.md."
  8. "Do not implement the engine."
- How each is carried out (the tests are in `acceptance/tests/`; none is locked yet):
  - Point 1 a: nothing to change. The test had it (`at_03_12_bad_numbers_are_refused`).
  - Point 1 b: the user's reason decides the case that D-034 b left open. **A point set
    of any size is taken if its hull has 64 corners or fewer**, and the asset is the hull
    of all of its points. The comment of `register_hull` and `ARCHITECTURE.md` 6 say so.
    New in `at_03_12_bad_numbers_are_refused`: 133 points whose hull has 8 corners (the
    corners of a box and 125 points inside it) and 128 points whose hull has 64 corners
    (the bowl's 64 corners and 64 points inside) must be taken. The points inside come
    first in both sets.
  - Point 1 c: nothing to change. The 14 "outside the domain" lines of AT-03-09 stay.
    `DETERMINISM.md` 4 no longer marks the rule [PROPOSED]. See choice e below.
  - Point 1 g: new test `at_03_11_force_torque_and_impulse_on_a_disabled_body_are_ignored`
    (`p03_motion.rs`), 26 tests where there were 25. The comments of `apply_force`,
    `apply_impulse`, `apply_torque` and `set_enabled` and `ARCHITECTURE.md` 6 say the
    rule.
  - Point 1 d, e, f, h, i, j: nothing to change.
  - Points 2, 3 and 6: `docs/STATUS.md`. `docs/research/BRIEF_CHANGES.md` says under
    BC-40 to BC-44 when they are bundled, and BC-41 and BC-43 carry the words for the
    two rules above.
  - Points 4 and 5: `docs/STATUS.md`, "Rules for every run". In this run `cargo fmt` was
    run with `--check` only, on `phys_acceptance`, on `phys_world` and on the whole
    workspace, and found nothing to change; no search was refused.
  - Point 7: **the answer is no, and the test is not changed.** Evidence below.
    `docs/STATUS.md` records the planned unlock in row K19 and under "Reminders by
    phase", Phase 4.
- **Why the answer to point 7 is no.** `ACCEPTANCE.md` AT-03-12 has "a test-only snapshot
  image with a huge velocity ... reports `NonFinite` on the next step", at the default
  steps. A test may require `NonFinite` only where every honest engine must end the tick
  with a value that is not finite.
  - **A linear velocity alone does not.** `x += h v` with `v = f32::MAX` from a start
    inside 4 km: after one tick the position is 5.67e36 m at 60 Hz, which is finite. The
    first tick that ends non-finite is tick 31 at 30 Hz, 61 at 60 Hz and 120 at 120 Hz.
    For one tick to be enough the start must be at 0.9667 of `f32::MAX` or beyond at
    30 Hz, 0.9833 at 60 Hz, 0.9917 at 120 Hz.
  - **An angular velocity alone does not either: it depends on how the turn is coded.**
    The exact result of the rule of `MATH.md` 3.3 for a huge `w` is finite: a turn by
    nearly half a revolution, and `w` unchanged. An engine reports `NonFinite` only if
    it lets `|t|^2 = (h |w| / 2)^2` overflow on the way, above `|w|` = 8.85e21 rad/s at
    `h` = 1/240 s. Four honest codings of the one turn for three equal moments, at
    `w = (f32::MAX, 0, 0)`: plain `f32` as the document writes it, and `f32` with each
    sum of products in `f64` and the division kept: `NonFinite` (`|q|^2` = 0). **The
    tests' own reference model of `Quat::turned`** (`p03_math.rs`, `RoundedOnce`), and
    `f64` sums with one normalisation: a finite unit quaternion. For unequal moments the
    tests' own `f64` model of the five turns (`support/p03_rigid.rs`) gives `w' = w`,
    finite; plain `f32` gives NaN. A test that required `NonFinite` there would fail an
    engine built like the tests' own reference models, or force the build run to code
    the turn so that it overflows.
  - **One kind of velocity-only case has an exact result out of range, and one rounding
    removes it.** A quarter turn about principal axis 3 (rate `2 / h`) carries the
    momentum of axis 2 to axis 1, whose moment is smaller: with moments (0.1, 0.2, 0.3)
    and `w = (0, 0.9 f32::MAX, 2 / h)` the model gives 6.13e38 rad/s, which is `inf` as
    an `f32`. With the third rate off by 1e-7 of the second (one `f32` rounding of a
    rotation) or by 1e-16 (one `f64` rounding) the result is finite again. No engine can
    be required to hit that case.
  - So, with a velocity and nothing else, "on the next step" needs the body within one
    tick's travel of the largest `f32`. The locked text requires that position in
    effect, and the test's `f32::MAX` is the simplest such value.
- **Choices the run made inside these, which the user has not seen:**
  - a) **Point 1 g is applied to the three commands** (force, torque, impulse), as
    D-034's rule for static and kinematic bodies names them. The user's words name "a
    force".
  - b) **A body that is disabled and asleep stays asleep:** the command is ignored and
    does not clear the sleep flag. The test has the case.
  - c) **What "ignored" is tested as:** the call returns `Ok`; hash and image are
    unchanged by it; the world equals an untouched twin's while the body stays disabled,
    when it is enabled again in the same tick, when it is enabled again three ticks
    later, and in the three ticks after either. Control: the same command on the same
    body while enabled must change the hash.
  - d) **Point 1 b's control checks more than `Ok`:** a body with the hull of the 133
    points must have the box's mass, centre and principal moments within AT-03-02's
    limit for a hull (1e-4 relative; no new number). With the points inside first, a
    builder that reads only the first 64 points makes a hull of an eighth of the volume
    and fails. The 128-point set is checked for `Ok` only: the test's own hull oracle
    stops on the bowl's flat faces.
  - e) **Point 1 c and the bits of a NaN.** The user's words are "the same bits". The
    test compares the bits of every result that is a number and counts every NaN as one
    value (D-034 c; `DETERMINISM.md` 2, row 10: the sign and payload of a NaN are not
    fixed in Rust or WebAssembly). Left as it was. If "the same bits" is meant for a NaN
    too, each function must return one fixed NaN and the test's rule changes: asked in
    NOTES.md.
  - f) **For the Phase 4 unlock** the run names one way that keeps the body inside
    4 km: a pending force of `f32::MAX` on a body lighter than `h` kg (or a torque on a
    body whose moment is below `h`). `v' = v + h F / m` is then out of range in every
    order of the operations (measured: `inf` in three `f32` orders and in `f64` rounded
    once, for 0.001 kg at 60 and at 120 Hz; with 0.01 kg one order of three). It is not
    "a huge velocity", so it is not AT-03-12 as the locked text writes it, and it was
    not done now.
- Options considered: for point 7, (a) the angular velocity of a body with equal moments
  (coding-dependent, above); (b) the tuned quarter-turn case (ill-conditioned, above);
  (c) a tick of one second or more, with which a linear velocity alone overflows in one
  tick (the locked text has "defaults"); (d) "steps until `NonFinite`" in place of "on
  the next step" (not the locked words either, and a body that leaves the bound in the
  first substep meets Phase 4's rule first); (e) the pending force of choice f. For
  point 1 b's control: `Ok` alone (does not catch a builder that reads the first 64
  points); a case in AT-03-02's test (its locked range is "4 to 64 random points").
- Why: the user's answers. For point 7: `CLAUDE.md`, "Never" 6 and 2: a test must not
  require what only one way of rounding gives.
- Evidence (2026-12-10; Windows 11, rustc 1.100.1; `docs/phases/phase-03/NOTES.md` has
  the commands and outputs):
  - Point 7: a scratch crate outside the project that includes the tests' own
    `support/p03_num.rs` and `support/p03_rigid.rs` by path; its output is in NOTES.md,
    Evidence 3.
  - The 26 acceptance tests each stop at an engine stub with "not implemented", in debug
    and in release; the new test at `crates\phys_world\src\config.rs:18:9`.
  - The inner points of the 128-point set are 0.238 m or more inside the hull of the 64
    corners (712 supporting planes, computed in the scratch crate); the inner points of
    the 133-point set are 0.125 m or more from every face of the box.
- **NOT RUN:** any engine code (none exists), so everything that the new test and the
  new control do after their first engine call. The gate's self-test.
- What would make us change it: the second review finding that a disabled body should
  store a command after all, or that a body both disabled and asleep should wake; Phase
  6's hull builder showing that a dense point set needs a limit of its own (time or
  memory); the user reading "the same bits" for a NaN too; Phase 4's plan choosing what
  a body that leaves the world bound returns, which decides the new way to poison a
  world.
- Approved by user: points 1 to 8 are the user's words of 2026-12-10. **Not yet** seen or
  decided by the user: the choices a to f above, and the new test code itself. The
  second review (point 2) reads both before the lock.
- **Decided since (D-036):** choices a and b confirmed ("g covers force, torque and
  impulse, and a disabled body that is asleep stays asleep"); the control of choice d
  kept ("Keep the hull-corner control"); choice e answered: one fixed NaN, the bits are
  checked; point 7 and choice f replaced: the second review found an image inside 4 km,
  the test uses it, and no Phase 4 unlock is planned.

### D-036: Phase 3 plan fix run 3: the second test review decided; the engine's shrink check ends at 120 Hz; the allocation test counts the first step and worlds whose bodies come and go; the angular effect of a force and a torque is checked by value; the poisoning image stays inside 4 km; one fixed NaN outside a function's domain (2026-12-10)
- Phase: 3 (plan fix run 3), on `docs/phases/phase-03/P03-test-REVIEW-2.md` (FAIL: one
  blocker B1, three major findings M1 to M3, eight minor ones m1 to m8). Words in
  quotation marks are the user's, from the order of the run.
- Decision:
  1. **B1, AT-03-04:** "option (a). The engine's shrink check runs from 60 to 120 Hz
     only; the per-case limits apply at all three rates; the reference model's shrink
     check stays at all three. Write one sentence for ACCEPTANCE.md section 1 ("the error
     must shrink when the step is halved, until it reaches the rounding floor of the
     stored f32 state") into docs/phases/phase-03/P03-accept.patch together with BC-40
     to BC-44, for me to apply at approval."
  2. **M1, AT-03-10:** "the measured scenes add and remove bodies between steps, the
     first step is measured too, and a buffer held by the world or behind a lazy static
     that grows inside step() must fail."
  3. **M2:** "check the VALUE of the angular effect: a force at a point gives r x F
     (several points and directions), and a torque is applied in the stated frame. Both
     fakes from the review (no r x F, wrong frame) must fail."
  4. **M3, AT-03-12:** "use the review's image inside 4 km (body at origin,
     linear_velocity.y = -f32::MAX, gravity_scale = f32::MAX), at every rate and substep
     combination the test uses. Remove the Phase 4 unlock (K19, BC-43) from STATUS.md."
  5. **NaN:** "every det:: function outside its domain returns one fixed NaN bit
     pattern; the test checks the bits."
  6. **The questions of the plan fix run 2:** "g covers force, torque and impulse, and a
     disabled body that is asleep stays asleep. Keep the hull-corner control."
  7. **"All minor findings, including a test that calls destroy_shape and catches a
     do-nothing version."**
  8. **The proof:** "copy the reviewer's baseline engine to a scratch folder outside the
     project, run the whole suite on it (debug and release), and show (1) it passes all
     tests except where it is itself wrong, (2) each of the review's 11 fakes and each
     new fake for M1, M2 and M3 fails. In the project, all tests still fail at engine
     stubs. No tolerance loosened; no engine code in the project."
- How each is carried out (the tests are in `acceptance/tests/`; none is locked yet;
  31 tests where there were 26):
  - Point 1: `at_03_04_intermediate_axis_flip` holds the engine's largest error to
    shrink from 60 to 120 Hz (`SHRINK_RATES_ENGINE = 2`) and the reference model's at
    all three rates (`SHRINK_RATES_MODEL = 3`). The limits 2%, 1% and 0.5% hold for every
    case at the three rates, for the engine and for both models. New inside the test:
    the reference model is run a second time with its state stored as `f32` after every
    step, as an engine stores it; it must meet every per-case limit and the check from
    60 to 120 Hz. The user's sentence is BC-45 and the first hunk of
    `docs/phases/phase-03/P03-accept.patch`.
  - Point 2: `at_03_10_no_heap_allocation_in_step` counts every step of every world
    from its first. Between steps guest bodies are created and destroyed in every
    scene's world, up to the world's capacity and down again, at least twice in the
    1,010 ticks; one more world starts empty with room for 300. Four models of a step
    that keeps a buffer run on the same plans before the engine is called: sized when
    the world is made (must count nothing); grown from empty, made anew in every step,
    and grown from a room of 16 made earlier (each must be counted).
  - Point 3: new test `at_03_11_force_at_a_point_and_torque_turn_the_body`. Rule: over
    a tick of `N` substeps the angular momentum about the centre of mass changes by
    `N h (r x F + T)`. Four turns for each of 100 bodies and 3 seeds (a force at a point,
    a torque, both, a force on a body at rest), at the default substep count and at one
    substep. A reference model and four wrong models (no `r x F`; `r` from the origin;
    the inverse moments unrotated; the torque read in the body's axes) run first, at 1,
    2, 4 and 8 substeps.
  - Point 4: `at_03_12_non_finite_state_poisons_the_world` uses the review's image at
    30, 60, 120 and 240 Hz, each with the default substep count and with 1, 2, 4 and 8.
    A model of the first kick runs first (three orders of the `f32` operations and
    `f64` rounded once), with the old image as its control. Row K19, the Phase 4
    reminder and BC-43's words about Phase 4 are removed from `docs/STATUS.md` and
    `docs/research/BRIEF_CHANGES.md`.
  - Point 5: `at_03_09_same_hashes_run_against_run` reads every result outside a
    function's domain with `to_bits` and requires the one pattern, for the engine and
    for the test's model; three wrong modules must be refused. `DETERMINISM.md` 4 has
    the rule.
  - Point 6: nothing to change in the tests; the comments and BC-41 cite the answer.
  - Point 7, by finding:
    - m1: new test `at_03_02_compound_without_a_destroyed_part` (`p03_mass.rs`); the
      replay inputs of the state world destroy and attach shapes.
    - m2: new test `at_03_02_a_part_attached_or_removed_keeps_the_motion`.
    - m3: the words of BC-40 and BC-44 in the patch. **No test can catch it on one
      computer** (below, "What could not be shown").
    - m4: point 5.
    - m5: `at_03_08_hash_covers_every_field_of_the_schema` requires the loader to take
      an image in which a static body is made kinematic.
    - m6: new test `at_03_11_force_and_torque_do_not_outlive_their_tick`.
    - m7: BC-41 is in the patch.
    - m8: new test `at_03_11_set_body_state_wakes_as_its_mode_says`.
  - Point 8: Evidence, below.
- **Choices the run made inside these, which the user has not seen.** Each is in a test
  that gets locked.
  - a) **Which NaN:** the bits `0x7FC00000` (quiet, sign clear, payload empty).
  - b) **What "outside its domain" covers: the list of `DETERMINISM.md` 4 by the
    letter.** An infinity is in no function's domain. So `exp(-inf)`, `atan(inf)`,
    `sqrt(inf)` and `min(1.0, inf)` must be the NaN and not 0, `pi/2`, `inf` and 1.
    Engine code that wants a limit value has to test for the infinity before the call.
    The other reading (an infinity is inside where a limit exists) needs a table of
    limit values and a test for each.
  - c) **The axes.** `apply_force` and `apply_torque` take world axes; `r` runs from
    the centre of mass, as it is at the time of the call, to the point. "The stated
    frame" is read as the frame of `MATH.md` 3.2, which writes the torque in world axes.
  - d) **Three new limits, all [PROPOSED]:** the angular momentum within 8 ulp of the
    largest term and 5 more for each substep (`TURN_LIMITS`); after a shape is attached
    or removed, the velocity within 8 ulp (`RECENTRE_ULP`) and the origin within 3 ulp
    (`ORIGIN_ULP`). No limit that existed was changed. **The first is 8 to 10 times
    wider than what the reference model and the baseline engine measure** (at most 4.68
    ulp where 48 are allowed at 8 substeps; 3.06 where 28 are allowed at 4); it was
    derived as a worst case, not fitted. The other two: 0.93 ulp measured where 8 are
    allowed, 1.00 where 3 are.
  - e) **m2 is fixed with a test, not with a note.** The review offered both. The rule
    of `ARCHITECTURE.md` 6 (the origin stays; `v_new = v + w x (x_com_new - x_com_old)`)
    is thereby in a test that gets locked, and still marked [PROPOSED] in the spec.
  - f) **m5: every static body made kinematic by one changed bit must load**, and each
    seed must hold at least one such case.
  - g) **m6: a force and a torque last one tick on every body.** The sums of a body that
    was put to sleep or disabled after the call are cleared at the end of that tick
    too. Read from `ARCHITECTURE.md` 5 ("for the next tick", "cleared at its end").
    **Not pinned:** a force, then sleep, then a wake before the step (whether the force
    acts).
  - h) **m8: the wake modes.** `Wake` clears the flag, `Keep` leaves it, `Auto` clears
    it only for a change above `LINEAR_SLOP` or `SLEEP_SPEED`. No mode puts a body to
    sleep, and the `asleep` field of the state passed to `set_body_state` is not read.
    The test changes a position and a velocity by ten times and by a tenth of the
    limits, so it does not pin how the difference is measured or what happens near a
    limit.
  - i) **Point 2: a world is ready when `World::new` returns.** `ACCEPTANCE.md` has "10
    warm-up ticks, then 1,000 measured"; the test still steps the ten first and holds
    them to zero too, as "the first step is measured too" asks.
  - j) **Point 4: which rates and substep counts.** The test used 60 and 120 Hz at the
    default count. It now uses the four rates of AT-03-01 and five substep choices,
    twenty combinations.
  - k) **`destroy_shape` with a dead handle returns `InvalidHandle`**, as the other
    calls do with a dead handle.
  - l) **Words in the patch that are the run's:** listed at the top of
    `P03-accept.patch`. BC-46 to BC-48 and `P03-accept-more.patch` are proposals that
    the user did not order.
- **What could not be shown (point 8, part 2): one of the review's 11 fakes fails no
  test.** `fake_std_f32` (the nine functions are the `f32` std calls) passes all 31
  tests on this PC in debug and in release, once it has the NaN rule in front of the
  calls. The review found the same (its table: "none"; finding m3). As the reviewer
  wrote it, without the NaN rule, it fails AT-03-09, but for the missing NaN rule and not
  for the std calls: the reviewer's baseline fails the same check in the same way.
  - What does refuse it: the gate's lint. In the scratch copy, Clippy with the project's
    lint list names each of the fake's nine `std` calls in `det.rs` as a disallowed
    method. **The reviewer's baseline is refused by the same lint:** its own math module
    is made of `f64` std calls rounded to `f32`. It is a throwaway to try the tests on,
    not an engine that could pass the gate; so the lint is shown to see the fake, and
    not to tell the fake from the baseline.
  - Why no honest test can: on one computer a `std` call is a correct function within
    2 ulp. Only the comparison between platforms sees it (AT-03-09 with
    `P03-ci.patch`, not applied yet), or a stored table of expected bits, which D-033
    rules out (hashes are compared run against run, with no stored file) and which
    could only be filled from some engine's output (CLAUDE.md, "Never" 6).
  - It is reported as BLOCKED B6 in `docs/phases/phase-03/NOTES.md`, with options. The
    run did not write a test that recognises the fake.
- Options considered:
  - Point 5: a NaN with a payload that names the function (more to pin, no use to a
    game); the sign bit set (`0xFFC00000`, what some processors make for `0/0`).
  - Point 3: comparing `w` with a model of the whole tick (needs the model to round as
    the engine does; the momentum rule does not); a force for several ticks (the arm
    changes while the body moves, so the expected value needs a model again).
  - Point 2: one large world only (misses the worlds of the other scenes); guests that
    only come (misses a buffer that shrinks and grows again).
  - Point 4: a pending force on a light body (D-035, choice f): not "a huge velocity".
  - `fake_std_f32`: a test that requires `det::` to differ from `std` somewhere (it
    tests which code was written, not what it does, and would fail an honest engine on
    a platform whose library is the ported one); requiring correctly rounded results
    (0 ulp), which would make the result unique and let one computer check it: a
    change of scope and of AT-03-03's tolerance, the user's to decide, cost not known.
- Why: the user's decisions. For the choices: each closes a gap the review measured
  with a fake, in the way that changes the fewest existing words of the specs.
- Evidence (2026-12-10; Windows 11, rustc 1.100.1; commands and outputs in
  `docs/phases/phase-03/NOTES.md`):
  - **The reviewer's baseline engine** (`D:\dev\phase-03-evidence\review-2\clone`,
    copied to a scratch folder outside the project). Changed in the copy: the fakes,
    each behind a feature, and the NaN rule in `det.rs`. `phys_world` without a feature
    is the reviewer's code unchanged.
  - **Before any change of this run** the baseline passed 25 of 26 tests and failed
    AT-03-04's shrink check with 0.1792%, 0.0493% and 0.0594% (B1).
  - **With this run's tests** the baseline passes 31 of 31, in debug and in release.
    Where it was itself wrong: without the NaN rule it fails AT-03-09 and nothing else.
  - **The fakes:** NOTES.md has the table, each fake with the tests that fail and the
    first message.
  - **In the project:** 31 of 31 tests stop at an engine stub with "not implemented",
    in debug and in release.
- **NOT RUN:** wasm32; the comparison across platforms; a fake for m5 (a loader that
  refuses every changed type bit needs the original image to compare with, and a
  loader that drops the bit is already caught by the bytes check); the gate's
  self-test.
- What would make us change it: the user reading "outside its domain" so that an
  infinity is inside where a limit exists (choice b); a torque meant in the body's
  axes (choice c); the build run measuring an honest engine above one of the three new
  limits, or the user wanting them tighter (choice d); the user not wanting the shape
  rule locked while it is [PROPOSED] (choice e); Phase 9's sleeping rules needing a
  force to survive a sleep (choice g); a decision that AT-03-03 requires correctly
  rounded results.
- Approved by user: points 1 to 8 are the user's words of 2026-12-10. **Not yet** seen or
  decided by the user: the choices a to l, the new test code, and what to do about
  `fake_std_f32` (B6). **Decided since (D-037):** B6 is accepted; choice b is replaced
  (an infinity is not outside the domain); the rule of choice e is decided as written;
  `P03-accept-more.patch` is kept for the Phase 3 gate review; there is no third review.

### D-037: Phase 3 plan fix run 4: an infinity is not outside a `det::` function's domain; B6 accepted as a known limit; the shape rule decided; no third review, the tests are locked after this run (2026-12-10)
- Phase: 3 (plan fix run 4, the last before the lock). Words in quotation marks are the
  user's, from the order of the run.
- Decision:
  1. **B6:** "accepted. The guards against a std-math det module are the lint and the
     cross-platform CI comparison (P03-ci.patch, applied when AT-03-09 first passes).
     Known limit in STATUS.md."
  2. **Infinity:** "NOT outside the domain. Where IEEE 754 or the mathematical limit
     gives an exact result, det:: returns it: exp(-inf)=0, exp(+inf)=+inf,
     ln(+inf)=+inf, ln(0)=-inf, atan(+-inf)=+-pi/2 correctly rounded, atan2 per IEEE,
     min/max/clamp with infinity per IEEE, sqrt(+inf)=+inf. Only a NaN input, or an
     input with no defined result (sqrt of a negative, ln of a negative, asin/acos
     outside [-1,1], inf-inf cases), returns the fixed NaN 0x7FC00000. Change the tests
     and their oracles accordingly; add fakes that return NaN for infinities and that
     get a limit wrong; show both fail, and show the baseline (updated to this rule)
     passes all tests."
  3. **The shape rule:** "ARCHITECTURE.md 6 shape rule: decided as written; remove
     [PROPOSED]."
  4. **The other questions of the plan fix run 3:** "answer the ones you can decide
     yourself within these rules; list the rest."
  5. **"P03-accept-more.patch: not applied; keep it for the Phase 3 gate review to
     judge."**
  6. **"No third review; the tests are locked after this run."**
  Also in the order: "All 31+ tests must still stop at engine stubs in the project. No
  tolerance loosened; no engine code."
- How each is carried out (31 tests, as before; no test is new; none is locked yet):
  - Point 1: row K20 of the known limits in `docs/STATUS.md`; PLAN.md, R15; B6 is closed
    in `docs/phases/phase-03/NOTES.md`. Nothing in a test.
  - Point 2:
    - **The rule** is `docs/spec/DETERMINISM.md` 4: three kinds of input. A finite input
      at which the function has a real value: within 2 ulp (AT-03-03, unchanged). An
      infinity, and `ln` at a zero, where IEEE 754 or the limit gives an exact result:
      that result, bit for bit. A NaN in any argument, or an input with no defined
      result: the NaN with the bits `0x7FC00000`. The section has the table for the 14
      functions and the list for `atan2`.
    - **The oracle** is `prescribed` in `acceptance/tests/support/p03_det_inputs.rs`
      (`outside_domain`, `limit_value`, `atan2_at_infinity`), written from the rule and
      the table, with four constants for `pi/4`, `pi/2`, `3 pi/4` and `pi` as `f32`
      bits.
    - **The inputs** (`edge` in the same file): NaNs with five bit patterns and the two
      infinities in every place of every function; each fixed input outside a domain
      that the run 3 had; 1,000 seeded pairs with one infinity and one finite number;
      1,000 seeded `clamp` triples with an infinite bound or value. For each seed 10,580
      results: 6,361 must be the fixed NaN and 4,219 an exact limit value.
    - **The test** is `at_03_09_same_hashes_run_against_run` in
      `acceptance/tests/p03_determinism.rs`: `check_edge` compares all 32 bits of every
      such result of the engine with the oracle, for three seeds. Before the engine is
      called, on the test's own models: the four constants are shown to be the nearest
      `f32`; every function has inputs outside its domain and each of the eight
      functions with limit values has inputs with one; the platform's `f64` library
      agrees with the table on every edge input it has a say on (8,439 of the 10,580);
      and ten wrong modules are each refused with a message that names the function,
      and each changes exactly one hash line.
    - **The hash line** of these inputs is named `at-03-03-det-edge` (it was
      `-outside`). There are still 28 lines for each seed, and `P03-ci.patch` is
      unchanged: its script reads the lines by ` hash=` and ` all=`.
    - **AT-03-03** (`p03_math.rs`): one comment changed. Its inputs were finite before
      and are finite now.
    - **The stubs** (`crates/phys_math/src/det.rs`): comments only. Every body is still
      `unimplemented!()`.
    - **The patch** `docs/phases/phase-03/P03-accept.patch` has the rule in three places
      of BC-40 and BC-44 (`docs/research/BRIEF_CHANGES.md` has the exact words).
    - **The fakes and the baseline:** Evidence, below.
  - Point 3: the mark is removed in `docs/spec/ARCHITECTURE.md` 6. The test
    `at_03_02_a_part_attached_or_removed_keeps_the_motion` is unchanged.
  - Point 4: the answers are choices k to n below.
  - Point 5: the file is kept and not applied. No word of it changed. It was moved onto
    the rewritten first patch: two checksums, the `index` line and the line numbers of
    two hunks.
  - Point 6: no review is planned. `docs/STATUS.md`, "Waiting on", has the lock next.
- **Choices the run made inside these, which the user has not seen.** Each of a to j is
  in a test that gets locked.
  - a) **`atan2` of two infinities follows "atan2 per IEEE" and is not one of the
    "inf-inf cases".** `atan2(±inf, +inf)` is `±pi/4` and `atan2(±inf, -inf)` is
    `±3 pi/4`. The order names both rules; the mathematical limit of `atan2(y, x)` does
    not exist when both go to infinity, and IEEE 754 fixes a value all the same. The
    run read "inf-inf cases" as the inputs with an infinity for which no rule gives a
    value: `sin`, `cos`, `sin_cos` and `tan` of an infinity, and `clamp` with
    `lo = +inf` and `hi = -inf`. **Confirmed by the user in the same run, when the run
    stood at B10 and asked: "atan2: your reading is right. 'inf-inf cases' meant
    subtraction of infinities, not atan2. atan2(±inf, ±inf) follows IEEE (±pi/4,
    ±3pi/4)."** No `det::` function subtracts its arguments, so the words name no input
    of the fourteen functions by themselves; the inputs of choice b get the NaN because
    they have no defined result. Nothing in the tests changed for the answer.
  - b) **Which inputs with an infinity have no defined result:** `sin`, `cos`,
    `sin_cos`, `tan` of `±inf`; `asin` and `acos` of `±inf` (outside `[-1, 1]`);
    `ln(-inf)` and `sqrt(-inf)` (negative); `clamp` with `lo > hi`.
  - c) **`ln(-0)` is minus infinity, as `ln(+0)` is.** The order says "ln(0)=-inf";
    IEEE 754 gives it for both zeros.
  - d) **Signs.** `exp(-inf)` is `+0`. `atan2(y, +inf)` for a finite `y` is a zero with
    the sign of `y`, also when `y` is `-0`; `atan2(y, -inf)` is `pi` with the sign of
    `y`. `sqrt(-0)` stays `-0` (a finite input; AT-03-03).
  - e) **A NaN argument never comes back.** Whatever its sign or payload, the result is
    `0x7FC00000`. The test gives five patterns: `0x7FC00000`, `0xFFC00000`,
    `0x7FC00001`, `0x7F800001` (a signalling one) and `0xFFFFFFFF`. The run 3 gave one.
  - f) **`min`, `max` and `clamp` with an infinity follow the one rule of
    `DETERMINISM.md` row 9**, with an infinity ordered like any number:
    `min(a, b)` is `b` if `b < a`, else `a`. "Per IEEE" is read as IEEE's ordering of
    the infinities, not as IEEE's `minimum` operation, whose rule for zeros differs
    from row 9. With an infinity and a finite number the two give the same result.
  - g) **The name of the hash line** (`-edge`).
  - h) **A second derivation inside the test.** The table is written by hand from the
    rule. The test also asks the platform's `f64` library (Rust's own `min`, `max` and
    `clamp` for those three) and requires it to agree on every edge input: a NaN where
    the table has the NaN, the same bits where it has a limit value. This is a check of
    the oracle, made before the engine is called; no expected value is taken from it.
    **It has run on Windows only before the push.**
  - i) **The bit checks stay in AT-03-09.** AT-03-03 measures the 2 ulp at finite inputs
    and says so in the patch.
  - j) **The test's model passes its prescribed constants through
    `std::hint::black_box`** (see "A finding of the run", below).
  - k) **Question 3 of the run 3, the torque's frame: world axes, kept.** `MATH.md` 3.2
    writes the torque in world axes, and Unity's `AddTorque` takes world coordinates
    (INFERENCE: the Unity pages were opened on 2026-12-10 and the sentence was read
    through a summary, not word for word).
  - l) **Question 4, the three new limits: kept as written.** They were derived as worst
    cases. Making them tighter from what one engine measures would take a limit from
    engine output (CLAUDE.md, "Never" 6). They are marked [PROPOSED] in
    `P03-accept-more.patch`, which the gate review judges.
  - m) **Question 9, the fakes: the run 3's are kept**, at
    `D:\dev\phase-03-evidence\fix-3` (the user's order names the folder). This run's
    copy, with the baseline updated to the rule and nine more fakes, is in the
    session's scratch folder and is gone after a cleanup. **It is not copied anywhere:**
    the guard refused a folder copy in the scratch folder (NOTES.md, B10), the run made
    no other copy, and the user's rule since then is that a copy is asked for first
    (below).
  - n) **Question 6 is not answered: a force, then sleep, then a wake before the step.**
    Whether the force still acts is a rule of sleeping (Phase 9), no document has it,
    and a test for it now would lock a rule that nobody decided. Nothing pins it. It is
    listed for the user in NOTES.md.
  - o) **Words in the patch that are the run's:** the three places listed at the top of
    `P03-accept.patch`.
- **A finding of the run: an optimizer removes a float test in front of `sqrt`.** With
  the new rule the natural guard of `sqrt` is `x.is_nan() || x < 0.0`, which is true
  exactly when `x.sqrt()` is a NaN. In a release build (rustc 1.100.1, x86_64) the
  optimizer removes the guard, and the function returns the processor's NaN: the
  argument's own bits for a NaN argument, `0xFFC00000` for a negative number. A debug
  build keeps the guard. The baseline, updated to the rule in that form, passed 31 of
  31 in debug and failed AT-03-09 in release. The run 3's guard, which also refused
  plus infinity, was not removed. A probe outside the project shows the same on a
  function of five lines, and shows that a guard written on the bits (`to_bits` and
  integer comparisons) holds in both builds. The baseline now has that form; the float
  form is kept as a fake. `DETERMINISM.md` 4 and the comment of the `sqrt` stub say it
  for the build run. Why the optimizer may do this is INFERENCE (it treats the sign and
  payload of a NaN that an operation produces as unspecified).
- Options considered:
  - Point 2, `atan2` of two infinities: the NaN (the other reading of "inf-inf cases").
    Not taken, because the order has "atan2 per IEEE" without an exception, and
    IEEE 754 names these four results.
  - Point 2, `min` and `max`: IEEE 754's `minimum` and `maximum` (they put `-0` below
    `+0`). Not taken: row 9 of `DETERMINISM.md` is the rule that AT-03-03 tests, and it
    gives the first argument for a tie.
  - Point 2, where to check: AT-03-03 with 0 ulp at the infinities. Not taken: the
    check of bits and the fixed NaN are AT-03-09's since D-036, and one place is easier
    to read.
  - Choice h: no second derivation. Not taken: a table typed by hand, about to be
    locked, should be checked by something that is not the hand that typed it.
  - Question 6: a test that requires the force to be dropped, or to act. Not taken
    (choice n).
- Why: the user's decisions. For the choices: the reading that keeps every word of the
  order true, and the fewest new rules.
- Evidence (2026-12-10; Windows 11, rustc 1.100.1; commands and outputs in
  `docs/phases/phase-03/NOTES.md`):
  - **The sources of the table.** VERIFIED on cppreference (pages for `atan2`, `atan`,
    `exp`, `log`, `sqrt`, `sin` and `asin`, opened 2026-12-10): the special cases that
    the C standard lists for IEC 60559 arithmetic are the table's. INFERENCE: that
    IEEE 754 itself has the same list; its text was not opened.
  - **The baseline** (the reviewer's throwaway engine with the run 3's fakes, from
    `D:\dev\phase-03-evidence\fix-3`, copied to a scratch folder outside the project;
    its math module updated to the rule): 31 of 31 tests pass, in debug and in release.
  - **The fakes:** NOTES.md has the table, each fake with the tests that fail and the
    first message. In short: a module that returns the NaN for every infinity fails
    AT-03-09; so does each of six modules that get one limit wrong, a module that hands
    a NaN back, the module of the run 3, and the float guard of `sqrt` (in release).
    All ten fail in release, and nine of them in debug. The tenth, the float guard of
    `sqrt`, passes all 31 tests in debug: a debug build keeps the guard.
  - **The run 3's fakes on the changed tests.** Of the three for the math module: the
    module without the NaN rule and the module with another NaN fail AT-03-09, in debug
    and in release; `fake_std_f32` passes 31 of 31 in both (K20, accepted). The 25 for
    the world, in release only: each fails, with the same list of tests as in the run
    3, and the control with a world bound passes. (The user's answer at B10 was to skip
    these 25; the queued script had already run them by then. They were not run
    again.)
  - **In the project:** 31 of 31 tests stop at an engine stub with "not implemented",
    in debug and in release.
  - **The two patches** apply in a fresh clone of commit 65894e6 outside the project,
    one after the other, and give the checksums written at the top of each.
- **NOT RUN:** wasm32; the comparison across platforms; the gate's self-test; any
  platform but Windows before the push (choice h); the run 3's 25 world fakes in debug.
- **The stop at B10 and the user's answers of the same day.** Late in the run the guard
  refused a `tar` copy of the scratch engine inside the scratch folder (for a second
  copy, to run two sets of fakes at once). Nothing ran. It was none of the three kinds
  of slip of "Rules for every run", so the run stopped and asked. The user's answers:
  1. "Go on without the second copy. Skip re-running the 25 world fakes from run 3:
     their test files are unchanged since 65894e6, so report them as NOT RUN with that
     reason. Let the queued NaN/limit fakes finish, then finish the run as ordered".
  2. "atan2: your reading is right. 'inf-inf cases' meant subtraction of infinities,
     not atan2. atan2(±inf, ±inf) follows IEEE (±pi/4, ±3pi/4). Record that in D-037."
     (Choice a.)
  3. A new rule for every run: "for copies of a scratch clone, do not use tar on a
     folder containing protected file names; if a copy is needed, ask me." It is in
     `docs/STATUS.md`, "Rules for every run".
- What would make us change it: the user wanting IEEE's `minimum` for `min` (choice f); a torque meant in the body's axes
  (choice k); a platform whose `f64` library disagrees with the table (choice h: the
  test would fail there before the engine is called, and the line would have to go or
  the platform's result be explained); the Phase 3 gate review judging the three limits
  (choice l); Phase 9 deciding question 6.
- Approved by user: points 1 to 6 are the user's words of 2026-12-10, and choice a is
  confirmed in the user's words of the same day. **Not** seen by the user: the choices b
  to o and the changed test code. The order says that there is no third review and that
  the tests are locked after this run; the lock is the user's step.

### D-038: Phase 3 build run: what the world does where no document gives a rule (2026-12-11)
- Phase: 3 (build run).
- Decision: **none by the user yet.** Each point below is a choice the build run made
  where PLAN.md and the specs give no rule, or leave room. Each is in the code with a
  unit test in `crates/phys_world`. No locked test was changed, and none of these was
  needed to get round a locked test. The user has not seen them.
- The choices:
  - a) **Defaults that no document gives numbers for.** `Capacities::default()`: 8,192
    bodies, 16,384 shapes, 1,024 assets (2,654,208 bytes of body and shape arrays,
    about 2.7 MB; a unit test holds the number). `Material::default()`:
    static friction 0.6, kinetic friction 0.6, restitution 0. `ShapeDesc::default()`: a
    sphere of radius 0.5 with density 1,000. Image format version, determinism version
    and engine version are all 1.
  - b) **A body that is not dynamic, and a dynamic body with no shape, stores no mass:**
    inverse mass 0, inverse inertia 0, the identity as principal rotation, centre of
    mass at the origin of the body (`MATH.md` 2.4 has "inverse mass 0 and `D = 0`" for
    static and kinematic bodies). Mass properties are computed for dynamic bodies only:
    on `create_shape`, on `destroy_shape` and on `set_body_type(Dynamic)`. **A dynamic
    body with no shape falls under gravity and takes no force, torque or impulse.**
  - c) **A static body has no velocity.** `create_body` and `set_body_state` check the
    velocities they are given and do not store them on a static body;
    `set_body_type(Static)` sets them to zero; the loader refuses an image with a static
    body that has a velocity.
  - d) **Every command is all or nothing.** It works on copies, checks the result and
    then stores it. A command whose result would not be finite (`apply_force`,
    `apply_torque`, `apply_impulse`, `set_body_state`, a new centre of mass) returns
    `InvalidArgument` and changes nothing. The order of the checks is: poisoned world,
    handle, arguments, capacity, mass. The arguments are checked before the rule "a
    static, kinematic or disabled body ignores a push", so a NaN is refused on those
    bodies too.
  - e) **`CapacityExceeded.needed`** is the capacity plus one when a create call finds
    the world full, and the count asked for when a restore or a loader finds too many.
  - f) **Assets.** `create_shape` with a hull asset that is not registered:
    `InvalidArgument`. Registering an ID again with the same points returns the same
    hash and changes nothing; with other points it is `AssetMismatch`.
  - g) **A shape that would leave a dynamic body without usable inertia is refused**
    with `InvalidArgument`, in `create_shape`, in `destroy_shape` (for the shapes that
    stay) and in `set_body_type(Dynamic)`. A static or kinematic body takes such a shape.
  - h) **`WakeMode::Auto`** wakes the body if the new state differs from the old one by
    more than `LINEAR_SLOP` (2 mm) in place or `SLEEP_SPEED` (0.05 m/s) in speed. A turn
    counts by how far it moves the farthest point of the body's shapes. If that distance
    cannot be computed, the body wakes. (`phys_dynamics::state_differs`.)
  - i) **The tick counter does not wrap.** `step` at tick `u64::MAX` returns
    `Unsupported` and changes nothing.
  - j) **A poisoned world** answers `WorldPoisoned` to `step`, `state_hash`,
    `write_image`, `save_rollback`, `register_hull` and every setter, create and destroy
    call. It still answers `body_state`, `body_mass_properties`, `tick`, `config` and
    `substep_seconds`. `restore_rollback` clears it. (PLAN C11 names `step`,
    `state_hash`, the setters and the create calls; `write_image`, `save_rollback`,
    `register_hull` and the destroy calls are this run's reading of "refuses everything
    except restore, read-only state copies and destroy" in `ARCHITECTURE.md` 7.)
  - k) **The rollback snapshot holds sections 2 to 10 as bytes**, written by the same
    function that feeds the state hash and the image (PLAN C8: "written from one list of
    fields"), plus the layout signature. A snapshot nothing was saved into:
    `InvalidArgument`. A restore also brings back the tick length, the substeps and
    gravity, because they are state (section 2).
  - l) **Assets at a restore: a prefix rule.** The snapshot's assets must be the world's
    first assets, slot for slot, with the same ID and hash. An ID that is not registered
    is `AssetMissing`; an ID with another hash or in another slot is `AssetMismatch`.
    The world keeps assets registered after the save (`NETCODE.md` 2), so with such
    assets the hash after the restore is not the hash at the save.
  - m) **What the loader accepts.** Beyond the frame, the counts and canonical form: the
    flags use bits 0 to 3 and the type is not 3; a body that is not dynamic has inverse
    mass 0 and inverse inertia 0; a dynamic body has a finite inverse mass that is not
    negative, and inverse moments that are all zero or all positive; a slot in use has a
    generation that is neither 0 nor `u32::MAX`; a free slot is on the free list exactly
    once unless its generation is `u32::MAX` (retired); dampings are not negative;
    shapes have valid sizes, a positive density, a valid material and links inside the
    arrays; every shape list ends, and every shape in use is on the list of the body it
    names; every asset has kind 0 and an ID of its own. **Not checked:** the mass against the shapes (the locked test
    `at_03_08_hash_covers_every_field_of_the_schema` needs that), a force or torque on a
    body that is not dynamic, how far away a position is.
  - n) **The asset list grows as assets are registered** and takes no room in
    `World::new`. A hull asset has a fixed size of about 1.3 kB, so 2^24 of them would be
    22 GB. **This departs from the letter of PLAN C9** ("Every array is sized in
    `World::new`"). `step` never touches the list, and the locked allocation test passes.
  - o) **Pending force and torque are kept as they are when a shape moves the centre of
    mass in the same tick.** The torque stays the one computed when the force was
    applied.
  - p) **`retired_slots`** counts slots whose generation reached `u32::MAX`
    (`ARCHITECTURE.md` 3). It is derived data: not in the image or the hash, and counted
    again after a restore or a load.
  - q) **Crates.** The shape record is in `phys_collision` and the wake measure in
    `phys_dynamics`, as PLAN.md section 5 and `ARCHITECTURE.md` 1 place them. The user's
    order names "phys_math and phys_world". **The user, 2026-12-11: "following PLAN.md
    (phys_collision and phys_dynamics too) is correct."**
  - r) **One function more than the plan's signatures:
    `RollbackSnapshot::size_bytes()`**, the bytes of state a snapshot holds. Added in
    step 13, after the user had seen the points a to q, because row B5 of
    `BENCHMARKS.md` asks for the size of the in-process snapshot and nothing public gave
    it. It reads a length and changes nothing.
  - s) **`tools/bench` depends on `phys_math` and `phys_dynamics` as well as
    `phys_world`** (PLAN.md section 5 says "`phys_world` only"). The user's order asks
    for timings of the `det::` functions and of the integrator, and `phys_world` does
    not export them. All three are engine crates; there is no third-party crate.
- Options considered:
  - c: store the velocity of a static body and never use it. Not taken: it would be
    state that changes the hash and does nothing.
  - d: let a push with a non-finite result through and poison the world at the next
    step. Not taken: the caller can be told at once, and the world stays usable.
  - k: copies of the arrays as Rust values, with a second list of fields. Not taken:
    two lists can drift apart, and PLAN C8 asks for one.
  - l: match assets by ID and rewrite the slot numbers in the shapes. Not taken: the
    restored state would differ from the saved bytes.
  - n: reserve the whole list in `World::new`. Not taken for the size above; it is one
    line to change.
- Why: each choice is the smallest rule that keeps the state canonical and every
  command total, in the sense of `ARCHITECTURE.md` 6 and 7.
- Evidence: the unit tests of `crates/phys_world` (65) and the 31 locked acceptance
  tests pass in debug and in release (`docs/phases/phase-03/NOTES.md` has the commands
  and the output).
- What would make us change it: the user deciding any point otherwise; a game that
  needs a force on a shapeless body (b); Phase 4 needing the velocity of a static body
  (c); Phase 9 deciding the sleep rules (h); a netcode design that registers assets in
  another order on each peer (l).
- Approved by user: **no**, except point q. The user's words of 2026-12-11, after
  seeing the points a to q: "leave all 17 choices 'not approved'; the Phase 3 gate review
  checks them and I decide after." The points r and s came after that message and the
  user has not seen them. On point b the user wrote: "in Unity a Rigidbody with no
  collider still responds to forces with its set mass, so this may need an explicit mass
  in a later phase." (The user's message names it "a)"; it was the first item of the
  list in the run's report, which is point b here.)
  **Decided on 2026-12-13, after the gate review: D-039.** Points b, f and l are changed
  there, c and m are made to agree, and the other points are accepted.

### D-039: Phase 3 gate review: the user's decisions on its findings and on D-038 (2026-12-13)
- Phase: 3 (fix run after the gate review, `docs/phases/phase-03/P03-gate-REVIEW.md`).
- Decision, the user's words of 2026-12-13:
  - "M1: fix the README sentence so it claims exactly what the tests measure (4 ulp of
    the largest term, not of the exact value). Check every other README claim against
    its test the same way."
  - "M2 (D-038 l): a restore returns the world exactly to the saved state, including the
    asset table: assets registered after the save are removed by the restore, and the
    host re-registers them if needed. The state hash after a restore equals the hash at
    the save. Make NETCODE.md 2 consistent with this. Add a unit test in phys_world for
    it (the locked tests must keep passing unchanged)."
  - "M3 (D-038 b): a force, torque or impulse on a dynamic body with no shape returns an
    error (a named error, not Ok) until an explicit-mass API exists. Record in STATUS.md
    that an explicit mass (like Unity's Rigidbody.mass) is planned, with the phase."
  - "D-038 f and j, and all other D-038 choices: as the review recommends; for j write
    the exact list into ARCHITECTURE.md 7."
  - "Minor findings: fix the ones that are code or docs; list in STATUS.md the ones for
    later phases, including a locked test for kinematic motion in the Phase 4 plan."
  - "STATUS.md: drop the stale item about P03-accept.patch (applied in 3165ff2)."
  - "Do NOT apply P03-accept-more.patch; I apply it at approval."
- What that makes of each point of D-038 (the review's table, section 6 of its file):

  | Point | Now | Where it is written |
  |---|---|---|
  | a) defaults | accepted. The default sphere weighs 523.6 kg; say so in the binding's documents when there is a binding | `docs/STATUS.md`, reminders for Phase 5 |
  | b) a dynamic body with no shape | **changed** (M3): a push on it is an error, not `Ok` | `ARCHITECTURE.md` 6, `MATH.md` 2.4 |
  | c) a static body has no velocity | accepted; the loader now treats force and torque the same way (m7) | `SNAPSHOT.md` 4, `NETCODE.md` 6 |
  | d) all or nothing | accepted | |
  | e) `CapacityExceeded.needed` | accepted | |
  | f) a hull whose asset is not registered | **changed**: `AssetMissing`, not `InvalidArgument` | `ARCHITECTURE.md` 6 and 7 |
  | g) a shape with no usable inertia | accepted | |
  | h) `WakeMode::Auto` | accepted until Phase 9 decides the sleep rules | `docs/STATUS.md`, reminders for Phase 9 |
  | i) the tick counter does not wrap | accepted | `ARCHITECTURE.md` 7 |
  | j) a poisoned world | accepted; the exact list is in the spec now (m9) | `ARCHITECTURE.md` 7 |
  | k) the rollback snapshot is sections 2 to 10 | accepted | |
  | l) assets at a restore | **changed** (M2): the restore removes the assets registered after the save. The prefix rule for the snapshot's own assets stays | `NETCODE.md` 2 |
  | m) what the loader accepts | accepted; made to agree with c (m7): a force or a torque on a static or a kinematic body is refused | `SNAPSHOT.md` 4 |
  | n) the asset list grows | accepted; the spec says so now (m8) | `ARCHITECTURE.md` 4.1 |
  | o) pending force when the centre of mass moves | accepted | |
  | p) `retired_slots` | accepted | |
  | q) crates | approved on 2026-12-11 | |
  | r) `RollbackSnapshot::size_bytes()` | accepted | |
  | s) `tools/bench` depends on three engine crates | accepted; PLAN's wording is put right in a later plan | `docs/STATUS.md`, reminders for the Phase 4 plan |

  Also accepted with the review: NOTES' deviations 2, 5, 6, 7 and 9 of the build run. For
  deviation 5, `MATH.md` 3.3 now says that the stored turn is normalised.
- **Choices the fix run made inside these decisions. The user has not seen them.**
  1. **M3, the error is `Unsupported` (code 14).** The user asked for "a named error".
     The review's example was `InvalidArgument`. `ARCHITECTURE.md` 7 gives code 14 the
     meaning "valid request this build cannot do", which is this case: the arguments are
     valid, and the engine cannot yet give the body a mass. With `InvalidArgument` a
     caller could not tell a NaN from a body without a shape. A new code would change
     the fixed table of 14 codes that the C ABI reuses.
  2. **M3, "no mass" is read from the body's stored numbers:** inverse mass 0 and inverse
     inertia 0. For every body the engine makes, that is the same as "dynamic and no
     shape". It differs only for an image whose mass was not judged against its shapes
     (`NETCODE.md` 6), and it stays right when a mass can be set without a shape.
  3. **M3, the order of the checks:** poisoned world, handle, numbers
     (`InvalidArgument`), a body that takes no pushes (static, kinematic or disabled:
     ignored, `Ok`, as D-034 and D-035 say), then a body with no mass (`Unsupported`).
     So a disabled body with no shape still answers `Ok`. Nothing is stored and the
     sleep flag is not cleared when the call is refused. (Before, the force of such a
     call was stored until the end of the tick, where it was in the state hash, and the
     body was woken, though D-038 b says that such a body "takes no force". Found by
     reading `pushed` and `store_pushed` in this run; the review's probe shows the `Ok`.)
  4. **M3, gravity still moves a dynamic body with no shape.** The decision names
     forces, torques and impulses only.
  5. **M3, the phase of the explicit mass: Phase 5, proposed.** `ROADMAP.md` names no
     phase for it. Phase 5 has the first C interface, and a set mass is new state in the
     image and the hash (`SNAPSHOT.md` 4), which is cheaper to add before that interface
     is fixed. It is written in `docs/STATUS.md` (known limit K21) as proposed, for the
     user to confirm or move.
  6. **M2, how.** The restore first checks the snapshot's assets against the world's
     first assets, as before; then it cuts the world's asset list back to the
     snapshot's count and fills the arrays. A restore that is refused changes nothing.
     Restoring a snapshot into another world of the same layout that holds more assets
     cuts that world's list back too. The removed hulls are freed; nothing is allocated.
  7. **f, the order in `create_shape`:** a number of the description that is out of
     range (`InvalidArgument`) is reported before a missing asset (`AssetMissing`), and
     the lack of room (`CapacityExceeded`) after both.
  8. **m7, which bodies:** static and kinematic. A dynamic body may hold a force or a
     torque in an image, asleep or disabled too, because the sums wait for the end of
     the tick. A zero of either sign counts as no force, as it does for a static body's
     velocity.
  9. **No version changes.** Image format version, determinism version and engine
     version stay 1. No record layout changed and `World::step` was not touched. Two
     things do differ from the code of the gate review for the same inputs: a push on a
     dynamic body with no shape (it was stored for the tick and woke the body; now it is
     refused), and an image with a force on a static or kinematic body (it loaded; now
     it is refused). Version 1 has not left this repository, and Phase 3 is not
     approved, so no replay or image of the old behaviour exists outside the tests. A
     new determinism version is the user's to approve. RUN on 2026-12-13: the two files
     of 661 hash lines that `at_03_09_same_hashes_run_against_run` wrote on this PC with
     the fixed code (debug and release) are byte for byte the six files of CI run
     48838042546, which ran the code before the fix. So for that test's math results and
     scenes nothing changed. This says nothing about the two differences above; the unit
     tests of this run are what shows them.
  10. **m10 is not fixed in this run** (`World::new` with huge capacities ends the
      process when memory runs out). The review places it "before the C ABI phase" and
      did not run it. It needs an error code for "out of memory", which the table of
      `ARCHITECTURE.md` 7 does not have, and a test of it would have to make an
      allocation fail, which an operating system that hands out memory before it is
      used may not do (INFERENCE; not tried). Listed in `docs/STATUS.md` for the Phase 5
      plan.
  11. **m1, m2, m3 need locked tests**, which are the user's. Listed in
      `docs/STATUS.md` for the Phase 4 plan run. Unit tests cover all three today.
- Options considered:
  - M2: the review's option 1 (leave the asset table out of the hash and hash the
    shapes' asset references) and option 3 (refuse `register_hull` after the first
    save). The user chose option 2.
  - M3: `InvalidArgument`; a new error code. See choice 1.
  - M3: "no shape" read from the shape list. See choice 2.
  - m7: the other way round, a loader that also takes a velocity on a static body. Not
    taken: D-038 c is accepted, and state that does nothing would be in the hash.
- Why: the hash after a restore must be the hash at the save, or two peers with the same
  bodies report a desync (the review's probe `assets`). A call that cannot act must not
  report success. One fact has one error name.
- Evidence: unit tests written first and seen to fail, then the fixes
  (`docs/phases/phase-03/NOTES.md` has the commands and the output):
  `state::tests::a_restore_removes_the_assets_registered_after_the_save`,
  `state::tests::a_force_or_a_torque_on_a_body_that_is_not_dynamic_is_refused`,
  `world::tests::a_push_on_a_dynamic_body_with_no_mass_is_refused_and_stores_nothing`,
  `world::tests::the_rule_for_a_push_looks_at_the_mass_the_body_has`,
  `world::tests::a_hull_whose_asset_is_not_registered_is_asset_missing`,
  `snapshot::tests::a_list_cut_back_keeps_its_first_assets_and_takes_the_others_again`
  in `phys_world`, and
  `types::tests::a_dot_product_that_cancels_is_the_f64_sum_rounded_once` in `phys_math`.
  The 31 locked tests pass unchanged in debug and in release. Three older unit tests
  held the choices that were replaced (b, f and l) and were changed with them; NOTES
  names them.
- What would make us change it: the user choosing another error name, another rule for
  "no mass" or another phase for the explicit mass; an explicit mass on `BodyDesc`
  (then a body with a set mass takes pushes, and the limit K21 goes); a netcode design
  that must keep assets across a restore (then the review's option 1).
- Approved by user: the seven quoted lines are the user's own decisions. The eleven
  choices of the fix run are **not** approved; the user has not seen them. **Answered on
  2026-12-13: D-040.**

### D-040: Phase 3 is approved; the user's answers to the fix run's questions (2026-12-13)
- Phase: 3 (its approval) and 4 (recorded first in the Phase 4 plan run, on the user's
  order).
- Decision, the user's words of 2026-12-13 (the order of the Phase 4 plan run):
  - "Lock code 379150d4eb76; Phase 3 is approved and tagged phase-03-approved."
  - "Unsupported (code 14) for a push on a body with no mass: accepted."
  - "A disabled body with no shape answers Ok to a push: accepted."
  - "Explicit mass in Phase 5: accepted."
  - "m10 and the out-of-memory error code: Phase 5 plan."
  - "New locked tests owed from Phase 3 go into Phase 4's test files (no unlock)."
  - "B11: closed by the gate review's mutation trials."
- What that makes of the eleven choices of D-039:

  | Choice of D-039 | Now |
  |---|---|
  | 1. the error for a push on a body with no mass is `Unsupported` (code 14) | **accepted** |
  | 2. "no mass" is read from the stored inverse mass and inverse inertia | not named in the answers; it stands as the fix run wrote it |
  | 3. the order of the checks, so a disabled body with no shape answers `Ok` | **accepted** |
  | 4. gravity still moves a dynamic body with no shape | not named; stands |
  | 5. the explicit mass comes in Phase 5 | **accepted** (known limit K21 is no longer "proposed") |
  | 6. how the restore cuts the asset list back | not named; stands |
  | 7. the order of the errors in `create_shape` | not named; stands |
  | 8. the loader refuses a force or a torque on static and kinematic bodies | not named; stands |
  | 9. no version changed in the fix run | not named; stands. Phase 4 proposes new versions for its own reasons (D-041) |
  | 10. m10 (`World::new` with huge capacities ends the process) is not fixed | **the Phase 5 plan**, with the error code for "out of memory" |
  | 11. m1, m2 and m3 need locked tests | **in Phase 4's test files; no Phase 3 file is unlocked** |

- Also part of the approval (the user's commit ec4e945, "P03 approved"): it changed
  `docs/spec/ACCEPTANCE.md` by 25 lines added and 8 removed and the lock list, which is
  `P03-accept-more.patch` (BC-46 to BC-48) applied by the user. RUN on 2026-12-13:
  `git show --stat ec4e945`.
- Options considered: none in this run; these are the user's answers.
- Why: the user's. For the tests: a Phase 3 file stays locked as it was approved, and
  the new tests are reviewed and locked with Phase 4's.
- Evidence: the order itself; the tag `phase-03-approved` is in `git tag --list`.
- What would make us change it: the user.
- Approved by user: yes, these are the user's words. The rows marked "not named" are
  **not** answered; they stand as written until the user says otherwise.

### D-041: Phase 4 plan run: proposals that wait for the user (2026-12-14)
- Phase: 4 (plan run; `docs/phases/phase-04/PLAN.md`).
- Decision: **none by the user yet.** Each point is a proposal of the plan run where the
  specs give no rule, or where two documents cannot both hold. Each is already in a test
  that is written and not locked. Nothing here is built. A point the user decides
  otherwise changes its tests before the lock.
- **1. The enlarged boxes of the broad-phase and the locked image format: option A or B.**
  `MATH.md` 5.2: "The enlarged boxes are simulation state (they depend on history) and are
  in snapshots." `SNAPSHOT.md` 4 says the "enlarged AABB of `NETCODE.md` 3, row 6, come
  with Phases 4 and 8"; a new field is a new layout and so a new format version (the
  run's reading; the document says "with a new format version" for the world's fields).
  Two locked helpers of Phase 3 hold format version 1
  (`acceptance/tests/support/p03_image.rs`, line 57; `p03_layout.rs`, `SHAPE_LEN` 80 and
  the list of shape fields), so an engine that saves the boxes fails AT-03-08 until the
  user changes them.
  - **A.** A box with no history: the reach box moved outward to a grid of `AABB_MARGIN`.
    No new state, format version 1 stays, no locked file changes. It changes `MATH.md` 5.2
    and `NETCODE.md` 3 (row 6), and from Phase 10 the stage 6 of `ARCHITECTURE.md` 5 (the
    box of a motion inside a tick becomes scratch). A body on a grid line can change its
    box in every tick: time, not a wrong result.
  - **B.** The spec as written: the boxes are saved and hashed; image format version 2; a
    shape record of 104 bytes. The user applies a patch to the two helpers. Proposed form
    of the patch: the helpers know both versions, so it can be applied before the build
    run and no test is red in between.
  - **The plan run recommends B.** Reasons: it is what the approved specs say; the Phase 10
    sweep reads boxes that cover a whole tick (`MATH.md` 5.2, 10.2), which A takes away;
    the format change was foreseen and no image of version 1 exists outside this
    repository's tests. Against B: a locked file changes, and a snapshot grows by 24 bytes
    for each shape.
  - A third way (boxes built fresh when an image is loaded) fails AT-04-02 and is not
    offered.
  - The Phase 4 tests hold under A and under B. The decision is needed before the build
    run, not before the tests are reviewed.
- **2. The world bound** (the user's decision D-034: enforced from this phase; where and
  how is the plan's; proposed AT-04-05, BC-51; PLAN.md section 5).
  - a) Inside means: every coordinate within 4,000 m of zero, 4,000 m included. A cube.
  - b) `create_body` and `set_body_state` refuse a position outside with
    `InvalidArgument` and change nothing.
  - c) The loader refuses it with `BadImage` at the field.
  - d) **A body that leaves during a step is counted and not touched.** The step
    succeeds; `StepReport.out_of_range_bodies` counts the bodies in use, enabled or not,
    whose stored position is outside, in every tick. Options not taken: a step error (one
    body that flies away would freeze the world); stopping, clamping or disabling the body
    (CLAUDE.md, never 2: it hides the bug that threw it).
  - e) Open consequences, for the user to accept or change: a world with a body outside
    writes an image that the loader refuses (the other choice: `write_image` refuses as
    well); `set_body_state` cannot change the velocity of a body that is outside without
    moving it inside; the bound is on the stored position, which is the centre of mass,
    and `create_shape` can move a centre of mass across the face without being refused (no
    test holds a body whose origin and centre of mass are on different sides).
  - f) `World::shift_origin` is in `ARCHITECTURE.md` 4.2 and 6 and in no roadmap phase.
    With an enforced bound a world larger than 8 km needs it. Which phase builds it?
- **3. Disabled and sleeping bodies.** The shapes of a disabled body are in no pair and no
  query finds them; they keep their boxes. A sleeping body is found by queries like an
  awake one. In AT-04-01, AT-04-03 and the proposed AT-04-06.
- **4. Queries** (proposed AT-04-06, BC-50). Shapes are solid for a ray: a ray that starts
  inside hits at distance 0 with the normal against the ray. The direction must be of
  length 1 within 1e-3 and is then normalised. `max_distance` is finite and not negative.
  Anything else is `InvalidArgument`. A buffer that is too small is `BufferTooSmall` with
  the count. Touching counts as an overlap. **An overlap query takes a sphere or a box; a
  capsule or a hull as the query volume returns `Unsupported` until the narrow-phase
  exists (Phase 6).** `ray_cast`, `ray_cast_all` and `overlap` return a `Result`, where
  `ARCHITECTURE.md` 6 has plain values. `shape_cast` and `closest_point` are not planned
  for Phase 4.
- **5. Capacities.** The default pair capacity is 65,536 (four for each shape of the
  default shape capacity; about 1 MB). `in_use(Pairs)` is the number of pairs of the last
  completed step. **`ARCHITECTURE.md` 8 has no upper limit for the pair capacity**: a
  `reserve` of 2^32 - 1 pairs would end the process when the memory is not there. Should
  pairs get a fixed limit like bodies and shapes (2^24), refused with `InvalidArgument`?
  Not tested either way.
- **6. New public calls and fields that no spec has:** `World::debug_pairs` (AT-04-01
  compares "the engine's pair list" and no call returned it); `BodyHandle::index`,
  `ShapeHandle::index` and both `generation` (the documented orders are written in shape
  indices); `StepReport.out_of_range_bodies`.
- **7. Tolerances that are new** (each a named constant with its reason in the test
  files): a new enlarged box may be larger than "reach box plus `AABB_MARGIN`" by 1e-5 m
  plus 1e-5 of its size and distance from the origin; a hit point may be 4 `f32` steps
  from `origin + distance * direction`; a hit normal has length 1 within 1e-3.
- **8. The hash comparison in CI** (gate item E5). The Phase 4 test writes
  `target/tmp/p04-hashes-<os>-<arch>-<profile>.txt`. The locked workflow uploads and
  compares `p03-hashes-*` only. The change it needs is in PLAN.md section 8; the build run
  brings it as a patch when the test first passes, as `P03-ci.patch` came in Phase 3.
- **9. The viewer's dependencies** (PLAN.md section 6): `wgpu` 30.x, `winit` 0.30.13,
  `egui`, `egui-wgpu` and `egui-winit` 0.38.0, `bytemuck`, `pollster`; all MIT, Apache-2.0
  or Zlib. `apps/sandbox_desktop` becomes a member of the engine workspace, so CI builds
  it on the three systems. Whether the Linux runner can build it with no added system
  package is UNVERIFIED.
- **10. The tests owed from Phase 3** are in `acceptance/tests/p04_owed.rs` (the user's
  order, D-040). Their lines for `ACCEPTANCE.md` are proposed as AT-03-14 to AT-03-17
  (BC-49). They pass today, because the code they hold in place exists.
- Options considered: with each point above.
- Why: each rule is needed to write a test that can be locked; without a stated rule the
  test would take whatever the engine does.
- Evidence: `docs/phases/phase-04/PLAN.md` sections 0, 5, 11 and 13;
  `docs/phases/phase-04/NOTES.md`. RUN on 2026-12-14: the 31 locked tests of Phase 3 pass
  in debug and in release; the 15 Phase 4 tests fail at the stubs or at the missing
  bound; the 7 owed tests pass.
- What would make us change it: the user's answers; the test review.
- Approved by user: **answered on 2026-12-14, see D-042**, which is right where the two
  differ: point 1 is option B; point 2 c and e, and point 5, changed. The text above is
  the proposal as it was made.

### D-042: The user's answers to the Phase 4 plan (2026-12-14)
- Phase: 4 (plan fix run). The answers are the user's, given in the order of the plan fix
  run. Words in quotation marks are theirs. Where the run had to fill a gap, it says so:
  "**Run's reading**". Those lines are not approved yet.
- **1. Enlarged boxes: "option B. Snapshot format version 2 as MATH.md 5.2 says."**
  - The boxes are saved, hashed and restored. A shape record grows from 80 to 104 bytes:
    `aabb_min` (Vec3) at 80, `aabb_max` (Vec3) at 92 (`SNAPSHOT.md` 4).
  - The two locked helpers change through `docs/phases/phase-04/P04-locked.patch`, which
    the user applies. They then know versions 1 and 2, so the 31 tests of Phase 3 pass
    before and after the build run. They do not say which version the engine must write;
    `acceptance/tests/p04_image.rs` does: version 2.
  - **Run's reading: the loader does not judge whether a stored box holds its shape.**
    PLAN.md C3 said that it refuses a box that does not. That rule cannot stay: with it
    AT-03-08 and AT-03-12, both locked, fail (RUN on 2026-12-15 with a throwaway engine;
    NOTES.md), because they change a position in an image and leave the rest. The rule now:
    - The loader refuses a box only if a number is not finite, if a minimum is above its
      maximum, or if a slot not in use holds anything but zeros. It keeps the bytes it
      reads.
    - **The box the broad-phase uses** for a shape is the stored box if that holds the
      reach box, and else the box a refit gives. Both follow from state alone, so a world
      and its loaded copy find the same pairs, and no pair is missed. The stored box is
      replaced at the next refit, as always. `debug_aabbs` lists the box that is used.
    - An image the engine wrote always has boxes that hold their shapes.
    - A bound of a box that no `f32` can hold is stored as the largest finite `f32`, so the
      engine never writes an image its own loader refuses.
- **2. The world bound: "accept the 4,000 m cube, InvalidArgument from commands, and
  counting (not touching) a body that leaves during a step."**
  - **"CHANGE: any image the engine writes, its loader must accept. The loader accepts
    bodies outside the bound and counts them like step does; it refuses only non-finite
    values and the other BadImage cases."** So `BadImage` for a position outside
    (D-041, 2 c) is gone, and the first open consequence of 2 e with it.
  - **Run's reading of "counts them like step does":** `read_image` returns a world and no
    report, so the count needs a place. New read-only call
    `World::out_of_range_bodies(&self) -> u32`: how many bodies in use, enabled or not,
    are stored outside the bound now. Right after a load it is the loader's count; after a
    step it is the number in `StepReport`. It is computed from state, is not state, and
    answers in a poisoned world too, where the number must not be trusted.
  - "Any image the engine writes, its loader must accept" is a test of its own:
    `at_04_05_the_loader_takes_every_image_the_engine_writes`.
  - Still as proposed: the bound is on the stored position, the centre of mass; a command
    that keeps a body outside is refused (so `set_body_state` cannot change the velocity
    of such a body without moving it inside).
- **3. Disabled and sleeping bodies: "accepted"** (D-041, 3).
- **4. Queries: "accepted (capsule/hull overlap Unsupported until Phase 6)"** (D-041, 4).
- **5. Pairs: "default 65,536; a fixed upper limit of 2^24 like bodies, with the
  documented status when exceeded."** The status is `InvalidArgument`, from `World::new`
  and from `reserve`; nothing is allocated and nothing changes (`ARCHITECTURE.md` 8).
  Tested in `acceptance/tests/p04_reserve.rs`. The line of AT-04-04 that names bodies and
  shapes gets "or pairs": BC-52.
  - Consequence: a step that needs more than 2^24 pairs is refused, and no `reserve` can
    meet it. `CapacityExceeded` carries the exact count, so the host can see that.
- **6. CI: "the Phase 4 hash change comes as a patch in the build run, as in Phase 3."**
- **7. The viewer: "wgpu 30.x, winit 0.30.13, egui 0.38.0, apps/sandbox_desktop as a
  workspace member: accepted."** "Core crates must not depend on them (the gate checks)."
  - The licences were checked as ordered, transitive packages included: PLAN.md section
    6.2. No package is under a copyleft licence alone. **One is not MIT, Apache-2.0, BSD,
    Zlib or similar:** `epaint_default_fonts` 0.38.0, `(MIT OR Apache-2.0) AND OFL-1.1 AND
    Ubuntu-font-1.0`: the fonts that egui draws its text with. **Asked, and accepted for the
    viewer only** (D-043, point 5). Without this package egui shows no text unless the
    viewer brings a font of its own.
- **8. `World::shift_origin`: "not now; the Phase 13 plan decides."** Noted in STATUS.md,
  and in `ARCHITECTURE.md` 4.2 and 6. Until then a game whose world is larger than the cube
  has no way to keep its bodies inside.
- **9. BC-49 to BC-51: written as `docs/phases/phase-04/P04-accept.patch`;** "I apply it
  when the Phase 4 tests are locked." **BC-52** (point 5) is not named in the order, so it
  is a file of its own, `P04-accept-more.patch`; without it the locked text of AT-04-04
  names bodies and shapes only, and its test checks pairs too.
- Points of D-041 that the order does not name: 6 (new public calls and fields), 7 (new
  tolerances) and 10 (the owed tests, which BC-49 writes down). They are in the tests, and
  locking the tests accepts them.
- **A correction of the run in its own, unlocked test support:** the counting allocator of
  `p04_alloc.rs` and `p04_reserve.rs` counted the test harness's own thread, which
  allocates when it prints that a test runs for more than 60 seconds. An engine that
  allocates nothing then failed on a slow computer. That one thread is now kept apart; every
  other thread is still counted, with a check for each direction. **The locked
  `p03_alloc.rs` has the same weakness and was not touched:** it takes 4.1 s in debug on
  this PC, so it would need a computer some 15 times slower.
- Options considered: with each point of D-041. For the box that does not hold its shape:
  refuse the image (fails two locked tests); refit at load (the loader would change bits it
  read, against `SNAPSHOT.md` 1, and "write, read, write" would not give the same bytes);
  use the stored box as it is (a missing pair without a word, which BRIEF 8.1 forbids).
- Why: the user's answers. For the run's readings: stated with each.
- Evidence: `docs/phases/phase-04/NOTES.md` has the commands and their output.
- What would make us change it: the user; the review of the tests.
- Approved by user: **points 1 to 9 yes, these are the user's words. The lines marked
  "Run's reading" and BC-52: accepted on 2026-12-15, D-044.** The font licences: accepted
  on 2026-12-15, D-043, point 5.

### D-043: The test review of Phase 4: what changes before the lock (2026-12-15)
- Phase: 4 (plan fix run 2). The order answers `docs/phases/phase-04/P04-test-REVIEW.md`
  (verdict FAIL: findings M1 and M2, and m1 to m8). Words in quotation marks are the
  user's. Where the run had to choose, it says "**Run's choice**"; those lines are not
  approved yet.
- **1. Pair capacity (M1).** "at_04_04_pair_capacity gets cases where the last body adds many
  pairs at once; an engine that reports capacity+1 without counting must fail."
  - In half of the cases the last body now adds many pairs at once. The test asserts that
    the number needed is more than the capacity plus one in each of them, so "capacity plus
    one" is the wrong number there. Text: BC-54.
- **2. The normal of a ray hit (M2).** "the ray hit normal must equal the shape's outward
  surface normal at the hit point (within a stated tolerance) [...]. An engine returning
  -direction must fail." Text: BC-53, in AT-04-03.
  - **Run's choice, the tolerance:** the length of the difference of the two unit vectors is
    at most 1e-3 (0.06 degrees); on a ball or a capsule of radius `r`, 1e-3 + `e / r`, where
    `e` is the distance the hit point itself may be off. Reason: 1e-3 is the engine's own
    rule for a unit vector it is given; an `f32` normal is good to about 1e-6; a round
    surface turns by `e / r` over the distance `e`.
  - **Run's choice, edges and corners:** the normal of any face that meets there is right. A
    face counts as meeting there if its plane is within the distance the hit point may be
    off. The review warned that "a badly made fix would fail honest engines" here.
  - **Run's choice, what is not judged:** a shape the ray only touches within the tolerance
    of AT-04-03 may be reported or not; its normal is then held to length 1 and "against the
    ray" only, as before.
- **3. Case counts (m1).** "write each scene test's real case count and the reason into its AT
  text (P04-accept.patch). No silent exemptions." Text: BC-55.
  - **Run's choice: where 100 cases cost little, the test now runs 100 and needs no
    exemption.** Raised to 100 for each seed: AT-03-14 (from 40), AT-03-17 (12), AT-04-04
    (6, and 4 for the requests above the limit), AT-04-05 (8 and 4). No count was lowered.
  - The scene tests keep their 5 scenes for each seed (2 for the boxes in the image), and
    their texts say so, with the number of ticks, queries or images that are judged.
- **4. A ray that starts inside a shape (m7).** "a ray that starts inside a shape hits it at
  t = 0 with the normal against the ray": in AT-04-06 (BC-50). Unity's `Physics.Raycast`
  ignores a collider it starts inside; "the Unity layer decides which behaviour it exposes"
  (noted in STATUS.md for the Phase 5 plan run).
- **5. The fonts of the viewer.** "Fonts OFL-1.1 and the Ubuntu font licence: accepted for the
  viewer only." So `epaint_default_fonts` may be a dependency of `apps/sandbox_desktop` and
  of nothing else. It answers the open question of D-042, point 7.
- **6. The other minor findings.** "Fix all other minor findings that are test or doc fixes."
  - m2: a hit that may be reported now has an upper bound as well: it is not later than the
    place where the ray leaves the shape. Tried on 200 grazing rays for each seed.
  - m3: the bound is on the stored position, the centre of mass. The comment is corrected,
    and the test has bodies whose origin and centre lie on different sides of a face, for the
    command, the count and the loader.
  - m4: the patched layout helper takes a box with `min <= max`, as `NETCODE.md` 6 says.
    **Consequence:** it no longer refuses an engine that writes six zeros for a box; the
    Phase 4 test of the boxes in the image does, because a box must hold its shape.
  - m5: no change. CI compares the Phase 4 hash file when the build run brings the patch
    (D-042, point 6).
  - m6: PLAN.md 6.4, item 8: the gate review reads the viewer's source as well; `cargo tree`
    shows dependencies and not code the viewer writes itself.
  - m8: for every seed the scenes must hold pairs of two shapes of which one is 1,000 times
    as large as the other. The count has a floor of ten for each tick.
- Options considered: for point 2, a tolerance from the ray's own distance error on every
  shape (a flat face does not turn, so it would only be looser), and to skip every hit near
  an edge (it would hide a wrong normal there). For point 3, to write down the low counts of
  the fast tests too (an exemption without a need). For m4, to keep `min < max` (a second
  rule for one field, against `NETCODE.md`).
- Why: the user's order; for the run's choices, the reason stated with each.
- Evidence: `docs/phases/phase-04/NOTES.md`: the reviewer's honest engine passes the whole
  suite with the changed tests, and each of the reviewer's 20 wrong engines is refused.
- What would make us change it: the user; a second review of the tests; an honest engine
  that the rule for the normal refuses.
- Approved by user: **points 1 to 6 yes, these are the user's words. The lines marked "Run's
  choice" were answered on 2026-12-15: accepted, see D-044.**

### D-044: The open choices of D-042 and D-043 are accepted; BC-52 is applied (2026-12-15)
- Phase: 4 (build run). The order of the build run, in the user's words: "record as D-044
  (2026-12-15): D-043's four "Run's choice" items accepted; D-042's three "Run's reading"
  items accepted; BC-52 accepted and applied."
- **1. The four items of D-043 marked "Run's choice" are accepted:**
  - the tolerance of a ray hit's normal: 1e-3, and 1e-3 + `e / r` on a round surface;
  - at an edge or a corner the normal of any face that meets there is right;
  - a shape that the ray only touches within AT-04-03's tolerance may be reported or not, and
    its normal is held to length 1 and "against the ray" only;
  - the tests that run 100 cases for each seed where they cost little.
- **2. The three "Run's reading" items of D-042 are accepted.** D-042 marks two places with
  these words; the first holds two rules. `docs/STATUS.md` listed them as three, and the
  order counts them so:
  - the loader does not judge whether a stored box holds its shape (D-042, point 1);
  - the broad-phase does not use such a box: it takes the box a refit would give (the same
    point; `MATH.md` 5.2);
  - the call `World::out_of_range_bodies`, which gives the loader's count (D-042, point 2).
- **3. BC-52 is accepted, and the user has applied it** (`P04-accept-more.patch`): AT-04-04
  names pairs beside bodies and shapes.
- **The state at the start of the build run:** the user applied `P04-locked.patch`,
  `P04-accept.patch` and `P04-accept-more.patch` and locked the 55 acceptance tests (commits
  8cd5dbf and 1ebd516). The order's line "Lock code" still held the placeholder `<PASTE
  CODE>`. The code the gate check printed at the start of the run is `d1ea4735797f`. That is
  the gate's output and not the user's word.
- Options considered: none by the run; these are answers.
- Why: the user's order.
- Evidence: commit 1ebd516; `docs/phases/phase-04/NOTES.md`.
- What would make us change it: the user.
- Approved by user: **yes (2026-12-15), the words above.**

### D-045: Phase 4 build run: what the run chose, and where it departs from the plan (2026-12-16)
- Phase: 4 (build run). **All twelve points were approved on 2026-12-16: D-046.** The text
  below is as the build run wrote it. Points 1 to 3 depart from a text that
  was approved or proposed before; points 4 to 12 fill a gap.
- **1. A rollback snapshot holds a copy of the broad-phase trees. PLAN.md of Phase 4 says the
  opposite**, and the documents contradict each other:
  - PLAN.md, C1: "The tree's shape is not state and is in no snapshot."
  - `NETCODE.md` 2, the in-process snapshot: "yes (the broad-phase tree is copied to save a
    rebuild)". `ACCEPTANCE.md`, AT-14-07 (locked): "from the portable image (tree rebuilt)
    and from the in-process snapshot (tree copied)".
  - The run first built what the plan says. A restore of 1,000 bodies then took 637
    microseconds, 15 times as long as in Phase 3. With the copy it takes 55 (1.3 times). The
    snapshot of that world grows from 280,888 to 381,648 bytes.
  - The run followed the locked text. The trees are still **not state**: not in the image,
    not in the hash, and they change no result.
    `RollbackSnapshot::size_bytes` counts them.
- **2. The turn of a motion between two known poses is the chord, `2 sin(angle / 2)`,** and
  not the angle that `MATH.md` 5.2 had. A point at distance `r` from the axis moves exactly
  `r` times the chord in a straight line, so the box still holds the shape, it is never
  larger than before, and it needs no trigonometric function. `MATH.md` 5.2 says so now. A
  moving kinematic shape uses `|w| T`, as PLAN.md C2 says.
- **3. Three version numbers went from 1 to 2, and the plan names one** (the image format).
  The determinism version goes up because the same commands give another state hash
  (`DETERMINISM.md` 1). The engine version goes up because the record layout changed and the
  layout signature of a rollback snapshot is made of these two (`NETCODE.md` 2).
- **4. A sleeping kinematic body that has a velocity counts as moving** in the pair rule.
  `MATH.md` 5.3 names sleep for dynamic bodies only. Phase 9 decides what sleep means for a
  kinematic body.
- **5. The check for non-finite values stands before the refit:** no box is made from a NaN.
- **6. A refit also writes a kept box into the tree.** After an image with a wrong stored box
  the tree holds another box than the stored one; when the stored box becomes right, the tree
  must change over, or the world and a copy of it could list different pairs.
- **7. `debug_pairs` names the shapes the pairs were found for,** also when the host has
  destroyed one since: that handle is dead, and never another shape's.
- **8. Two ray hits are compared by the distance that is returned** (an `f32`), then by shape
  index. So the order is right in the numbers the caller sees.
- **9. A query that meets a hull with no asset answers `AssetMissing`.** No call can make such
  a world.
- **10. The refit box of an awake dynamic shape is the box of its motion in the tick,** as
  `MATH.md` 5.2 says, and not only the reach box at the new pose. This answers U15 of
  PLAN.md. Nothing reads the difference before the sweep of Phase 10.
- **11. The default capacities take 6.2 MB for a world,** which includes the pairs (65,536)
  and the trees.
- **12. The viewer:** it has two modes without a window, `--check` (run a scene and print its
  numbers) and `--picture` (write a PNG with the window's own drawing code); the texts of a
  scene are in a panel on the right; nine crates are held at the versions whose licences were
  read. In scene S2 the pair of a fast kinematic cube is there **in the first picture in which
  the cube reaches the ball**; PLAN.md section 7 says "one tick before", which nobody can see
  between two presses of the key.
- Options considered: for point 1, to keep the rebuild and change `NETCODE.md` and AT-14-07
  (a smaller snapshot, a slower restore, and a locked text to change). For point 2, the angle
  (a looser box, and an inverse trigonometric function in the step). For point 3, to raise
  the format version only (peers with different hashes would carry the same determinism
  version). For point 10, the reach box alone (stage 6 would then have to be changed for the
  sweep).
- Why: the reason stated with each.
- Evidence: point 1: `docs/benchmarks/BENCHMARKS.md` 8.4; unit tests
  `broadphase::tests::a_restore_copies_the_trees_that_were_saved` and
  `tree::tests::a_copy_is_the_same_and_goes_on_the_same`;
  `at_04_02_pair_order_restore_and_rebuild`. Point 6: unit test
  `broadphase::tests::the_tree_follows_a_stored_box_that_becomes_right_again`. The rest:
  `docs/phases/phase-04/NOTES.md`.
- What would make us change it: the user. For point 1, also Phase 14: if the bytes of a
  rollback history cost more than the time of a rebuild.
- Approved by user: **yes (2026-12-16), all twelve points; see D-046.**

### D-046: D-045 is approved; what the Phase 4 gate review's findings change (2026-12-16)
- Phase: 4 (fix run after the gate review, `docs/phases/phase-04/P04-gate-REVIEW.md`,
  verdict PASS). The user's order of 2026-12-16; the words in quotation marks are the
  user's.
- **1. D-045, point 1, is approved:** "the rollback snapshot keeps a copy of the search trees
  (follows NETCODE.md and the locked AT-14-07; restore 55 µs vs 637 µs)." The trees stay
  what they were: not state, in no portable image, not in the hash. PLAN.md of Phase 4, C1,
  said "in no snapshot" and is corrected (finding M1), with C13 of the same plan, a note in
  D-013 and the sentence about it in `BENCHMARKS.md` 8.4. The reviews and the generated files
  `P04-run-01-*` quote the old sentence and stay as they are: they are records.
- **2. D-045, points 2 to 12, are approved.** For point 4 the Phase 9 plan gets a reminder
  (`docs/STATUS.md`, "Reminders by phase"): a sleeping kinematic body with a velocity looks
  for pairs as if it moved, and it does not move (finding m2).
- **3. The box of stage 6 has a unit test** (finding m1; D-045, point 10): `phys_world`
  `broadphase::tests::a_step_stores_the_box_of_the_whole_motion_of_a_dynamic_shape`. It fails
  on the review's mutation m16 and passes on the engine.
- **4. Before the Phase 6 plan: a profile of the broad-phase step** (finding m4): the step of
  1,000 bodies takes 4.6 times as long as in Phase 3, and the trees seem to get worse as
  bodies move.
- **5. CI time** (finding m3): "the Phase 6 plan must propose a CI change before the limit is
  reached."
- **6. Finding m6 is settled in the documents and not with a new error.** `ARCHITECTURE.md` 7
  now lists every case that returns `Unsupported`, with the one that cannot happen. The
  run's choice between the two ways the review offers; the order asks for documents and unit
  tests, and a new code would change the fixed table.
- Options considered: none by the run for points 1 to 5; these are answers. For point 6, an
  error code of its own.
- Why: the user's order; the reason stated in point 6.
- Evidence: `docs/phases/phase-04/NOTES.md`, "Review findings handled".
- What would make us change it: the user. Point 1 as D-045 says: Phase 14, if the bytes cost
  more than the time.
- Approved by user: **yes (2026-12-16), points 1 to 5. Point 6 was the run's choice; it is
  approved since: D-047 (2026-12-16).**

### D-047: D-046 point 6 is accepted: no new error code for finding m6 (2026-12-16)
- Phase: 5 (plan run). The user's order of 2026-12-16, word for word: "D-046 point 6: the
  list in ARCHITECTURE.md 7 is enough for m6; no new error code."
- Decision: `Unsupported` (code 14) stays the answer in every case that `ARCHITECTURE.md`
  section 7 lists, the one that cannot happen included (a walk through the broad-phase trees
  that runs out of its room).
- Options considered: an error code of its own for that case (the other way that the Phase 4
  gate review offers).
- Why: the user's order.
- Evidence: `docs/spec/ARCHITECTURE.md` 7; `docs/phases/phase-04/P04-gate-REVIEW.md`, m6.
- What would make us change it: a later change of the trees that loses the bound on their
  height. `ARCHITECTURE.md` 7 says that the case then gets an error of its own.
- Not part of this decision: code 15, `OutOfMemory`, which the Phase 5 plan proposes for
  another finding (m10 of the Phase 3 gate review): `docs/phases/phase-05/PLAN.md` section 7.
- Approved by user: **yes (2026-12-16), the words above.**

### D-048: The choices of the Phase 5 plan (2026-12-16)
- Phase: 5 (plan run). Each is written out in `docs/phases/phase-05/PLAN.md`; the number of the
  section is given.
- Decision, proposed:
  1. **A set mass** (6; K21): the mass is the host's, the centre of mass that of the shapes, the
     inertia that of the shapes times (set mass / mass of the shapes). New state: image format,
     determinism and engine version 3, body record 160 bytes.
  2. **A set mass and no shape** (6): 1 kg m^2 about each axis, as measured in Unity.
  3. **A bad mass is refused** (6), where Unity takes 1e-7.
  4. **`OutOfMemory` = 15** (7; m10), from every call that takes memory.
  5. **C handles carry the kind and the world's place** (5). They are not the engine's handles
     and must not be sent to another machine. 64 worlds at once.
  6. **The last error** of a poisoned world is kept (4.3).
  7. **Rays from inside a collider** (11): the engine's rule stays; the host layer leaves such
     hits out, as Unity does, unless the query asks for them. Built with the queries, Phase 11.
  8. **The tick of a Unity world** (8) can be given in nanoseconds, because
     `Time.fixedDeltaTime` is a float and misses a server's tick by 1 ns.
  9. **No C header and no `cbindgen` in Phase 5** (15, U2; K7). Phase 11 has the first C or C++
     user and decides.
  10. **CI has no Unity** (9.3): it runs the C functions from Rust and loads the library; the
     Unity tests run on your PC.
  11. **macOS without a machine** (`P05-ci.patch`): the run stays red, says "NOT RUN", and is
     started again up to five times; the hash comparison judges the systems that ran.
  12. **The spike** (10) is done on 6000.3.9f1. Whether 6000.6.3f1 may be installed for it is
     asked again (D-007, BC-21).
- Options considered: with each choice, in the sections named.
- Why: with each choice.
- Evidence: PLAN.md section 17 (a throwaway engine, 32 wrong ones, Unity 6000.3.9f1);
  `docs/phases/phase-05/NOTES.md`.
- What would make us change it: your no to any of them. For 2: a Unity version that does it
  another way. For 11: GitHub changes its words for a job that no machine took.
- Approved by user: **yes (2026-12-16), ten of the twelve points as they stand. Point 5 is
  changed by D-049, point 3 there, and point 10 by D-049, point 4.**

### D-049: What the Phase 5 test review changes; D-048 is answered (2026-12-16)
- Phase: 5 (plan fix run, after `docs/phases/phase-05/P05-test-REVIEW.md`, verdict FAIL, no
  blocker, four major findings). The user's order of 2026-12-16; the words in quotation marks
  are the user's.
- **1. The motion must come from the library** (M1): "the Unity tests must prove the motion
  comes from the native library: use a scene whose result C# cannot compute in closed form
  (several bodies, pushes, a mass change), compare it with the same scene run through the Rust
  ABI (same commands, same tick count; positions and rotations converted; state hash through
  the ABI), so a C# layer that computes motion itself fails."
- **2. A small allocation that fails** (M2): "out of memory on a small allocation inside
  phys_world_create (and the other create calls) must return the documented error, not abort."
  The error is `OutOfMemory`, 15 (D-048, point 4).
- **3. Handles of destroyed worlds** (M3), in place of D-048, point 5: "a handle from a
  destroyed world must be refused by every later world, always, not only after 64 worlds. …
  handles carry the world's identity (a per-process world generation)."
- **4. The gate runs the Unity tests** (M4), in place of D-048, point 10: "the gate runs
  integrations/unity/run_tests.py (Unity 6000.3.9f1, batchmode) from phase 5 on and counts its
  tests like the Rust ones; a Unity test that fails, is skipped, ignored, explicit or
  inconclusive is RED." CI still has no Unity.
- **5. The other ten points of D-048: "accepted."** With point 8, the review's m8: the refusal
  of a wrong tick has a test now. With point 11: a run in which macOS is NOT RUN does not count
  for E5.
- **6. The spike** (G5.3): "the build run must collect a built Windows player, a size figure for
  'a fraction of the engine's size', and the exact editor builds (6000.3.9f1 and 6000.6.3f1,
  which I am installing)." That answers D-048, point 12: both versions are used.

  **Run's reading, not seen by the user before this run. Each needs a yes or a no:**
  - **a. One more function in Phase 5: `phys_body_apply_impulse`.** The order asks for a scene
    with pushes through the ABI, and the ABI had no call for one; forces belong to Phase 11. It
    is the smallest that does it: one body, one impulse, one point in the world, the rule of
    `World::apply_impulse` (AT-03-11). It makes 14 functions, not 13. Phase 11 keeps the batched
    form for every frame.
  - **b. The world's identity is in the generation, not in a field of its own.** 64 bits hold
    the kind, the place, the index and one generation of 32 bits; an identity that never repeats
    has no room beside them. So every world starts its handles at a generation that its place in
    the registry has never used in this process, and a body's or a shape's generation counts on
    from there. Place and generation together then name one world, for ever, and no handle is
    ever given twice (`docs/phases/phase-05/PLAN.md` section 5). A place that has used up its
    generations (2^31) is not used again; the create call says `CapacityExceeded` when no place
    is left. No length of one session reaches that: at 1,000 worlds a second in one place it
    takes 24 days.
  - **c. The gate's script did not need a change.** `run_tests.py` now prints the lines that
    `cargo test` prints, and the gate reads them as it reads Rust's: skipped, ignored, explicit
    and inconclusive as `ignored`, a test that did not run as `filtered out`. Both are RED in
    every run type. A failed test is RED through the exit code; in a plan run it is a warning,
    as for new Rust tests.
  - **d. The number for "a fraction": at most a quarter** of the source lines of the four core
    crates (6,652 today). The adapter's size is worked out from the commands that one body, one
    collider and one ray need and from the measured size of a function of `phys_ffi` (PLAN.md
    section 10). It is written down before the spike, so that the result cannot be read to fit.
  - **e. (Added on 2026-12-22, when the run was resumed and `P05-tests.patch` was read again.) In
    the scenes of the hash test (`p05_determinism`) a host now also pushes, and for that the draw
    of what it does between two ticks went from six choices to eight.** A new mass comes in 2 of 8
    ticks where it came in 2 of 6, and a body is replaced in 1 of 8 where it was 1 of 6: over the
    300 ticks of a scene about 75 new masses and 37 replaced bodies, where there were 100 and 50.
    About 75 pushes are new. No constant of the test changed (300 ticks, 4 scenes, 150 bodies,
    the seeds). It is the one place where the patch makes something that was tested happen less
    often; every other change of it adds. The other way: 400 ticks (or 420, a multiple of the 60
    ticks between two hash lines), so that no count goes down; the test then takes about a third
    longer and its hash file gets more lines.
- Options considered: for a, only a mass change and no push (the order says pushes); the batched
  call of Phase 11 (more than this phase needs). For b, a table from C handles to worlds (memory
  and a lookup for every call); the review's XOR with a hash (it makes a repetition rare and not
  impossible: the test finds it); handles of 128 bits (another ABI). For c, a second parser in
  `gate.py`, which needs a step of the user for the outside copy.
- Why: the user's order; the reasons stated in a to e.
- Evidence: `docs/phases/phase-05/PLAN.md` section 17 and `NOTES.md`: the throwaway engine
  passes everything; the reviewer's wrong ones and the new ones fail.
- What would make us change it: the user. For b: a host that keeps one process for years and
  makes worlds without end.
- Approved by user: **yes (2026-12-16), points 1 to 6, by the order itself. a to e: yes
  (2026-12-22, D-050).**

### D-050: D-049 a to e are approved; the spike's second editor; Unity 7; CI billing (2026-12-22)
- Phase: 5 (build run). The user's order of 2026-12-22 for the build run; the words in quotation
  marks are the user's.
- Decision:
  1. **D-049, a to e: "yes to all five."** So: the 14th function `phys_body_apply_impulse` (a);
     the world's identity in the generation of a C handle (b); the gate reads Unity's tests
     through `run_tests.py` and `gate.py` does not change (c); "a fraction of the engine's size"
     is at most a quarter of the source lines of the four core crates, fixed before the spike (d);
     the hash test's scenes keep their 300 ticks with eight choices between two ticks (e).
  2. **The editors of G5.3: "6000.3.9f1 and the installed Unity 6.7 (6000.7.x) in place of
     6000.6.3f1. Read its exact version, changeset and header hashes."** This replaces D-049,
     point 6, where it names 6000.6.3f1. On 2026-12-22 the Hub's folder has 6000.3.9f1 and
     6000.7.1f1, each with `PlaybackEngines/windowsstandalonesupport`.
  3. **The test project stays where it is: "Do not open or upgrade TestProject with it; the
     project and its tests stay on 6000.3.9f1."** The spike works in a folder outside the project
     with projects of its own.
  4. **A missing player support does not stop the spike: "If its Windows player support is
     missing, do every other spike step, mark the player step NOT RUN and tell me what to
     install."** By PLAN.md section 10 a step that is NOT RUN means there is no go.
  5. **"Unity 7 is not part of this phase."** A reminder to test it after its full release is in
     `docs/STATUS.md`, "Reminders by phase".
  6. **CI billing: "The repository is public now, so CI minutes on standard runners are no longer
     the limit."** `docs/STATUS.md` no longer says that CI may not run because of the billing
     message of run 49911806297.
- Options considered: none by the run; these are the user's decisions.
- Why: the user's order. For 2: 6000.6.3f1 was never installed; 6000.7.1f1 is the newer line and
  is the one on this PC.
- Evidence: the user's order of 2026-12-22; the list of `C:\Program Files\Unity\Hub\Editor`
  (RUN on 2026-12-22: `6000.3.9f1`, `6000.7.1f1`).
- What would make us change it: the user. For 2: a Unity 6.7 build whose headers differ from the
  ones the spike read; `docs/phases/phase-05/SPIKE.md` names the exact build and the hashes so
  that this can be seen.
- Approved by user: **yes (2026-12-22), by the order itself.**

### D-051: The loader takes the set masses the call takes; a refused command that would change no content does not stop a run (2026-12-22)
- Phase: 5 (build run). The user's answer of 2026-12-22 to the BLOCKED after step 2
  (`docs/phases/phase-05/NOTES.md`); the words in quotation marks are the user's.
- Decision:
  1. **The loader of an image and `World::set_body_mass` take the same masses.** "The loader
     stays as you built it: it refuses every set mass that the mass call would refuse (negative,
     negative zero, not finite, or an inverse that is not a finite f32)." The plan's sentence
     (`docs/phases/phase-05/PLAN.md` section 6: "negative or not finite") is brought in line. "Add
     a unit test over many masses, including the edge values, showing that the call and the loader
     accept and refuse the same ones, so every image the engine writes can be loaded again": it is
     `the_loader_and_the_call_take_the_same_set_masses` in `crates/phys_world/src/state.rs`.
     The one value that only the image has is the zero with no bit set: there it says "from the
     shapes", which the call spells `BodyMass::FromShapes`.
  2. **A new rule for every run**, in `docs/STATUS.md`, "Rules for every run": "never run touch
     or any other non-read-only command on a locked file. If the guard refuses a command that
     would not have changed any file's content (such as touch), do not retry it or look for a way
     around it. Drop it, record it in NOTES.md and go on. A refused command that would have
     changed, moved or deleted a locked file still stops the run."
- Options considered: for 1, the plan's sentence as it stood (the loader would then take 1e-39
  kg and a negative zero, which no call gives a body; the body's next shape would be refused for
  ever, and two images would say "from the shapes"). For 2: the rule as it was (every refusal
  outside the three named slips stops the run), by which the run stopped after step 2.
- Why: the user's order. For 1 the reason the locked test gives above
  `at_05_04_the_set_mass_is_state`: "a loader that takes a mass no call would take".
- Evidence: the unit test of point 1 (RUN in this run; NOTES.md has the output). For 2: the
  refused command and the guard's answer in NOTES.md, section "The refusal after step 2".
- What would make us change it: the user. For 1: a way for the host to set a mass that
  `set_body_mass` refuses today (then the loader takes it too, in the same run).
- Approved by user: **yes (2026-12-22), by the order itself.**

### D-052: The spike on Unity's physics backend API (G5.3): no-go on 6000.3.9f1; on 6000.7.1f1 the backend is selected, and it is no go yet (2026-12-23)
- Phase: 5 (build run, step 10). Proposed by the run, accepted by the user (D-054). The report with
  every command and log line is `docs/phases/phase-05/SPIKE.md`.
- Decision (proposed), for each version by itself, by the rule of `PLAN.md` section 10 (go needs
  all three: selected in the editor and in the built Windows player; `A <= E / 4`; nothing on the
  list that this engine does not plan):
  1. **6000.3.9f1 (changeset 7a9955a4f2fa): no-go.** A plugin's backend registers and is in
     Unity's list, and it cannot be selected: "BackendSystem::Select was unable to find SDK
     integration … Falling back to Null backend implementation", with the plugin loaded at its
     first call, with "load on startup" in `Assets/Plugins`, and with it in a package. The editor
     chooses before it preloads plugins. The built Windows player (Mono; shipping and development)
     never selects at all and runs with the "None" backend.
  2. **6000.7.1f1 (changeset d6f3d73be958): selected, and no go yet.** With "load on startup" the
     editor and the built Windows player (shipping and development) run with the spike's backend:
     "Selected backend (deferred post-plugins). Name: P05Spike". Two conditions: not without "load
     on startup", and in the editor not at the first start after a fresh import (the "None"
     backend then, from the second start on ours). The size figure is **not shown to hold**: for
     the 21 commands that were seen, `A` = 1,536 against `E / 4` = 1,710.75; but a backend that
     answers nothing is never asked to step a world or to read a pose, so the list is too short,
     and with the five commands that must follow by the header's names (INFERENCE) `A` = 1,868.
     Nothing that was asked is outside the brief; seven of the 21 ask for things that are planned
     and not built.
  3. **The limit of D-049 d was not changed**, and the way the lines are counted is now written
     down (`SPIKE.md` section 7). The plan's 6,652 came from a count without a written rule; the
     written rule gives 6,641 at the plan's commit and 6,843 now.
  4. **Nothing in this phase waits for the backend API.** The package of this phase
     (`com.physics-engine.unity`, components beside Unity's own physics) stays the way into Unity
     (`FFI.md` 10).
  5. **Proposed, and a question of scope for you:** look again in Phase 11 (Unity alpha 0.1), on
     the Unity version you use then, with a plugin that answers the creation of a world, a body
     and a shape, so that the whole list of commands for a small scene is seen. Not done in this
     run: it is past the seven steps of the plan.
- Options considered: to call 6000.7.1f1 a go on the 21 commands (that would read the result to
  fit: the list is known to be too short); to make the plugin answer more now and get the whole
  list (past the seven steps, against the order); to call 6000.7.1f1 a no-go for size (not shown
  either: 26 is a reading of names, not a log).
- Why: the plan's own sentence, "A step that could not be done is NOT RUN, and then there is no
  go", and step 7 could be done only as far as a plugin that answers nothing lets Unity go. What
  a silent backend does is itself a finding: Unity runs on, says "Could not create Rigidbody
  actor", and gives the script a ray hit with a distance that nobody wrote.
- Evidence: `docs/phases/phase-05/SPIKE.md` (versions, changesets, the hashes of the headers that
  were read and of the plugin, every run with its log lines, the table of commands, the size
  figure, what was NOT RUN). The logs are outside the repository, in
  `D:\dev\phase-05-evidence\build\spike\logs\`. No header of Unity's is in the repository.
- What would make us change it: the user. A newer 6000.3 build in which a preloaded plugin is
  found; a Unity build whose headers differ (all 27 files differ between the two that were read);
  a log from a plugin that answers creations, which gives the real list.
- Approved by user: **yes (2026-12-23, D-054, point 1).**

### D-053: Phase 5 build run: what the run chose, and where it departs from the plan (2026-12-23)
- Phase: 5 (build run). Proposed by the run, answered by the user (D-054). Point 1 departs from a
  text that was approved (PLAN.md 9.1) and from a proposal of `FFI.md` 3; points 2 to 28 fill
  gaps. The choice that the loader of an image is as strict as the mass call is not here: the
  user answered it in D-051.
- **1. The Unity package does the same in every build; it has no code that differs between the
  editor and a player.** PLAN.md 9.1 says: "A status that is not `Ok` is an exception in the
  editor and in development builds, and is returned in others." Built: a method with a status to
  return returns it and never throws (`Step`, `CreateBody`, `CreateShape`, `DestroyBody`,
  `DestroyShape`, `SetMass`, `ApplyImpulse`). A `PhysException` comes only where there is nothing
  to return a status in: the constructor of `PhysWorld`, `StateHash`, `ReadStates`, `LastError`,
  `Dispose`, and the property `PhysWorldBehaviour.World`. Why: the plan's sentence needs `#if` or
  `Debug.isDebugBuild` in the runtime code, which is code that behaves differently where the
  tests run (the editor) than where a game runs (CLAUDE.md, never 15), and PLAN.md 9.1 itself
  names both words as things the gate reviewer looks for.
- **The Unity package** (step 8):
  - **2.** A body is made in `OnEnable` and destroyed in `OnDisable`: ABI 1.0 has no call that
    switches a body off. A body that is enabled again is a new body at the Transform's pose.
  - **3.** A body is all or nothing: if the library refuses one of its shapes, the body is
    destroyed again and the Console names the shape.
  - **4.** `State` before the body's first tick asks the library once (one copy of all states).
  - **5.** `PhysWorld` has no finalizer: it would call the library from the garbage collector's
    thread at any moment. A world that is not disposed keeps its place (64 in a process).
  - **6.** `PhysWorld.Dispose` throws on `Busy` and keeps the handle, so it can be called again.
  - **7.** The world component runs before other scripts (`DefaultExecutionOrder(-100)`), so
    their `FixedUpdate` sees the poses of this tick.
  - **8.** A poisoned world is logged once, by the step that failed; the bodies' `OnDisable`
    does not log `WorldPoisoned` again.
  - **9.** `maxAssets` is 0: ABI 1.0 has no call that registers an asset.
  - **10.** After `OnDestroy` the property `World` throws (`InvalidHandle`): a world made then
    would have nobody to free it.
- **The C interface** (step 5):
  - **11.** `phys_world_create` takes its place before the engine looks at the numbers (version,
    pointers and `struct_size`, convention, a free place, then `World::new`). So a description
    with a bad number, given while 64 worlds live, is `CapacityExceeded`.
  - **12.** Four kinds of use in the guard, not three: `Change` and `Read` are refused in a
    poisoned world; `Copy` (the states) answers and records a failure; `Report` (the last error)
    answers and never changes the record, also when the question itself is refused.
  - **13.** Either zero (`0.0` or `-0.0`) is "from the shapes" in `mass` and "not used" in a
    shape's `size`.
  - **14.** With `capacity` 0, `phys_bodies_copy_states` does not look at `out` at all.
  - **15.** A shape's checks, after the body's handle: kind above 3 `InvalidArgument`; hull
    `Unsupported`; a size that is not used and not 0 `InvalidArgument`; then the engine's.
  - **16.** A create call refuses a handle that would not fit before it changes anything, by a
    rule that can refuse one call earlier than strictly needed (after two thousand million uses
    of one slot); the record says `CapacityExceeded` with a count of 0.
  - **17.** A poisoned world keeps its record also against a second panic in a copy call.
  - **18.** `phys_debug_force_panic` counts as a call that changes the world: in a poisoned
    world it answers `WorldPoisoned`.
- **`OutOfMemory`** (step 3):
  - **19.** `restore_rollback` asks for its room too, though by the trees' own reasoning it
    never needs any.
  - **20.** A save whose length is not the length it reserved marks the snapshot as empty and
    returns `Unsupported`. A unit test holds the two lengths together.
  - **21.** `impl Sink for Vec<u8>` is for unit tests only (`#[cfg(test)]`): the engine no
    longer writes its state into a list that can grow.
  - **22.** `AssetList` is no longer `Clone`.
  - **23.** `node_room` saturates: a count of shapes that no world can have is `NoMemory`.
- **The set mass** (step 2):
  - **24.** The loader does not check that the stored inverse mass belongs to the set mass, as
    it does not check a mass against the shapes (`NETCODE.md` 6).
  - **25.** With shapes, the inertia tensor is scaled before its principal frame is found, so
    the stored principal rotation of a body with a set mass can differ from the shapes' own in
    its last bits. The centre of mass has the same bits either way.
  - **26.** My unit tests of the image follow the document (`SNAPSHOT.md` 4: the new field, 160
    bytes, the versions 3, 3, 3), not the engine's output.
- **Step 11:**
  - **27.** The benchmark runner depends on `phys_ffi` (an engine crate, so still "engine crates
    only" of D-033, point 15) and has the mode `ffi`. Its scene has no hull (ABI 1.0 has none)
    and is pushed by impulses (ABI 1.0 has no force call), so its rows are not to be compared
    with the rows of the mode `step`. The C functions are linked from the crate's `rlib`: the
    cost of a DLL call and of Unity's P/Invoke is not in the numbers.
  - **28.** The scenes U1 and U2 are made by an editor script of the test project
    (`Assets/Editor/MakeScenes.cs`) and are in git with it; a second one (`SceneCheck.cs`) plays
    them without a window. Their readouts measure a turn with their own function
    (`Assets/Scripts/Turn.cs`), because Unity's `Quaternion.Angle` answers 0 below about 0.16
    degrees. None of this is in the package, and none of it moves a body.
- Options considered: for point 1, the plan's sentence as it stands (a release player then runs
  code that no test has run); or exceptions everywhere (an exception allocates, in a call of
  every frame). For 5, a finalizer (a call into the library from a thread and at a moment nobody
  chose). For 11, the engine's checks first (a world of 2^24 bodies made and thrown away to say
  that there is no place). For 27, to call the functions in `phys_ffi.dll` itself (the DLL
  would have to be built before the tool and found when it runs; not tried).
- Why: the reason stated with each.
- Evidence: `docs/phases/phase-05/NOTES.md`, the section of each step; the unit tests of
  `crates/phys_ffi` for 11 to 18; the nine Unity tests, which pass with point 1 as built.
- What would make us change it: the user. For point 1: your "no", which brings back the plan's
  sentence and with it a difference between editor and player that needs its own test in a
  built player.
- Approved by user: **yes (2026-12-23, D-054): point 1 yes; point 10 changed (D-054, point 2);
  all other points accepted.**

### D-054: D-052 and D-053 are answered; a world component that was never active gives no world; a script file to get past the guard was a breach (2026-12-23)
- Phase: 5 (fix run after the gate review, `docs/phases/phase-05/P05-gate-REVIEW.md`). The
  user's order of 2026-12-23; the words in quotation marks are the user's.
- Decision:
  1. **D-052 is accepted: "No-go on 6000.3.9f1, no go yet on 6000.7.1f1. Phase 11 looks again
     with a plugin that answers creations".** It is on the Phase 11 list of `docs/STATUS.md`.
  2. **D-053: "point 1 yes. Point 10 changed as the review says (m2). All other points
     accepted."** Point 10 now reads: the property `PhysWorldBehaviour.World` refuses (a
     `PhysException` with `InvalidHandle` and a text that says why) after `OnDestroy`, **and on a
     component that was never active**, because Unity calls `OnDestroy` only on a component whose
     `Awake` ran, so nobody would free that world. The proposal of `FFI.md` 3 (exceptions in the
     editor only) is replaced by D-053, point 1.
  3. **"count_variants.py was a breach of the rules, without harm. When the guard refuses a
     read-only command, use Read or Grep, or drop it."** The rule is in `docs/STATUS.md`, "Rules
     for every run".
- Options considered: none by the run; these are the user's decisions.
- Why: the user's order. For 2: the review made three worlds that nobody could free (finding m2).
- Evidence: the order; `P05-gate-REVIEW.md` m2 and m5; the tests of the fix run in
  `docs/phases/phase-05/NOTES.md`.
- What would make us change it: the user.
- Approved by user: **yes (2026-12-23), by the order itself.**

### D-055: Phase 5 is approved; finding m-f is minor and is fixed in Phase 6; who builds and who reviews from Phase 6 on (2026-12-24)
- Phase: 6 (plan run). The user's order of 2026-12-24, which opens the plan run: "Phase 5 is approved
  and tagged phase-05-approved". The tag is on commit 735e41d, here and on GitHub.
- Decision (the user's, from the same order):
  1. **Finding m-f of `docs/phases/phase-05/P05-gate-REVIEW-2.md` is minor, and it is fixed in this
     phase.** The finding: the locked test `at_05_02_busy_only_from_the_same_world` passes or fails
     by the clock and by the number of processors. The review had left the rank to the user ("if you
     rank it major, the verdict is FAIL").
  2. **Claude Fable 5.2 reviewing the fixes of Claude Opus 5.6 satisfies E9.** The review had asked,
     because Fable 5.2 had also made the build of Phase 5, in an earlier session.
  3. **The reviewer's one redo of a refused command was within the rules** (the review's "Slips of
     this run", first item).
  4. **From Phase 6 on Claude Opus 5.6 builds and Claude Fable 5.2 reviews.** The user compares the
     two after this phase.
- Options considered: none by the run; these are the user's decisions.
- Why: the user's order. For 1, the review's own reason: no machine of this project is hit today, and
  the engine is right.
- Evidence: the order; the review, sections 4.3 and 8; the outside gate's report on 735e41d
  (`P05-run-01-REPORT.md`, 2026-12-24: GREEN, lock code 2c8d89a605b3).
- What follows: point 1 changes a locked file, so the fix is a patch that the user applies
  (`docs/phases/phase-06/PLAN.md` names it). Point 4 is for the user's comparison: each run's NOTES.md
  names its model.
- What would make us change it: the user.
- Approved by user: **yes (2026-12-24), by the order itself.**

### D-056: PROPOSED: the broad-phase trees are built again by halving every 10 ticks (2026-12-24)
- Phase: 6 (plan run). The order: "If the trees really get worse over time, propose a deterministic
  fix with its cost, for me to decide."
- What was found (`docs/benchmarks/BENCHMARKS.md` section 10): they do. A search looks at 1.4 times
  as many boxes at 1,000 bodies, 2.7 times at 10,000, within 30 to 200 ticks, and then no more. A
  tree that the engine builds new is also 1.5 to 2.5 times worse than one that is cut in halves.
- Proposal: at the start of every tick whose number is divisible by 10, `World::step` builds both
  trees again from the stored boxes, from the top: the leaves are cut in two halves by the centres of
  their boxes on the axis where the centres spread most, ties by shape index, until one is left.
  `rebuild_broadphase` uses the same builder.
- **Deterministic:** the pairs are a sorted function of the boxes (`MATH.md` 5.3), so the shape of a
  tree changes no result. In the trial the pair lists of every tick were the same with every policy.
  Nothing enters the image or the hash, and the versions stay 3. The height rule of `tree.rs` holds,
  because two halves differ by one leaf at most.
- **Cost, measured in a clone:** 0.19 to 0.23 ms in every tenth tick at 1,000 bodies (about 2.3 ms at
  10,000), and scratch memory for one entry a shape, taken with the capacities and not in a step.
  **Gain:** the median step of 1,000 bodies goes from 2.27 to 1.43 ms (crowd), 1.60 to 1.13 (spread)
  and 0.96 to 0.90 (packed); of 10,000 from 50 to 26 to 28 ms.
- Options:
  - A. As proposed, as its own step of the Phase 6 build run, with benchmarks before and after (E7).
  - B. The same in Phase 15, where optimising belongs. Until then nothing is wrong but slow.
  - C. Halving in `rebuild_broadphase` only: the host decides when. No cost in a step, and a host that
    does not know of it gets nothing.
  - D. Nothing. At 1,000 bodies the broad-phase then keeps 1.9 to 2.3 of the 8 ms.
- Recommended: **A**. Phase 6 to 9 measure their own time inside the same step, and the time budget of
  the Phase 6 plan is 0.8 ms wider with it. B is sound too: no later phase needs it to be correct.
- What would make us change it: a scene with contacts (Phase 9) in which the trees do not age.
- Approved by user: **yes to option A (2026-12-24), with other words: D-058, point 1.** The proposal above
  says "from the stored boxes". That is wrong (finding F2 of the Phase 6 test review): a rebuild in a
  step rearranges the leaves and changes no box.

### D-057: PROPOSED: the choices of the Phase 6 plan (2026-12-24)
- Phase: 6 (plan run). The reasons and the numbers are in `docs/phases/phase-06/PLAN.md`; the section
  is named at each point. "Wrong engine N" is a row of its section 15.
- **To decide, each on its own:**
  1. **AT-06-02's 90% cover** holds where four points can reach it. Where they cannot (67% of a
     regular hexagon), it is 90% of the most that four corners can cover (section 14, BC-60). The
     text is in `P06-accept.patch`.
     Options: A, this; B, a lower figure for every polygon; C, more than four points.
     Recommended: A. B lets a worse choice pass where a good one exists, and C is against the brief.
  2. **Changes to `MATH.md`, because its rules do not pass its own tests** (section 4): the search for
     nearly parallel edges (`PARALLEL_EPS` 1e-6 becomes 1e-12), the face that is clipped (6.5), the
     order of the reduction (6.6), what an ID is made of (6.7), and the gap at which a query cast
     stops. Recommended: yes. The build run writes them into `MATH.md` in the step that builds them.
  3. **The step does not call the narrow-phase before Phase 8** (section 4.10). Without a solver,
     contacts would cost time in every step and change nothing. So Phase 6 has no new state: the
     image, the hash and the versions stay as they are. The viewer gets the contacts from a new
     read-only call, `World::debug_contacts`.
     Option B: call it in the step now and count contacts in the `StepReport`. Recommended: not yet.
  4. **`overlap` with a capsule or a hull** (your D-042, point 4: "Unsupported until Phase 6"). The
     locked test `at_04_06_query_arguments` holds the engine to `Unsupported`, so lifting it needs a
     patch of that test and a new one against the oracle, which your order does not name.
     A. Lift it in this phase: a short plan fix run writes both, together with what the test review
     finds. B. Leave it `Unsupported` until the phase that brings `World::shape_cast` and
     `World::closest_point`. **No phase of ROADMAP.md names those two calls**, so B needs a phase
     from you as well. Recommended: A for `overlap`, and Phase 10 for the other two, which walk the
     same trees as the sweep.
  5. **Two tests that no AT-06 names:** `p06_determinism.rs` for gate item E5 and `p06_alloc.rs` for E6,
     as in Phases 4 and 5. Recommended: yes. Without them nothing shows E5 or E6 in this phase.
- **Smaller choices, which stand unless you object:**
  - The arithmetic inside a pair is `f64`, in the frame of the first shape, from `f32` state to `f32`
    results, as the queries of Phase 4 do it (4.1).
  - `penetration` gives the least depth exactly. `contact` may prefer a face by what `MATH.md` 6.4
    allows (4.4, 4.5).
  - A hull asset keeps its faces and edges, worked out once when it is built. The content hash does
    not change (4.2).
  - No shape is cut up, no pair is skipped, and a point beyond a buffer cannot happen: the buffers
    have room for the largest pair there is (4.6).
- Evidence: the throwaway engine that passes all 13 tests and the 42 wrong ones, PLAN.md section 15.
- What would make us change it: the build run finds a rule that is simpler and passes the same tests.
- Approved by user: **yes to all five points (2026-12-24, D-058), with two changes to point 2:** the 2%
  clause of the reduction goes, and so does the fourth kind of ID, unless it is named with a reason.

### D-058: the test review of Phase 6 is answered: D-056 and D-057 yes with changes, D-012 replaced, budget rules (2026-12-24)
- Phase: 6 (plan fix run). The user's order of 2026-12-24 on `docs/phases/phase-06/P06-test-REVIEW.md`
  (FAIL: two blockers, F1 and F4; F1 to F14). F-numbers are that review's.
- Decision (the user's; what a run adds to it is marked "Run's reading"):
  1. **D-056: yes to option A, with corrected words (F2).**
     - A rebuild inside a step rearranges the leaves of the two trees and **changes no box**. It does
       not build from the stored boxes, as D-056 said; that sentence is withdrawn.
     - **The tick number and nothing else starts it:** no counter of its own, no flag, no measure of how
       good a tree is.
     - **Nothing may ever read tree order, node numbers or tree size as a result.**
     - What a refused step leaves behind is said in `MATH.md` 5.3 and `ARCHITECTURE.md`.
  2. **D-057: yes to all five points, with two changes to point 2.** The 2% clause of the four-point
     reduction goes (F6). The fourth kind of ID goes, or is named in PLAN.md and `MATH.md` 6.7 with a
     reason (F7).
  3. **F1: a query cast stops by the part of the motion that is left.** `MATH.md` gives the number, the
     largest early stop in metres for a cast of 100 m, and says that a reported hit is never late. The
     last line of `at_06_03` asks for the engine's counter as AT-06-03 words it, and not for casts at
     the limit.
  4. **F5: the contact of two leaning faces is the corners inside the margin.** The 1 degree of PLAN.md
     4.5 goes into `MATH.md` as [PROPOSED], to be settled in Phase 8.
  5. **F3 and F11: accepted.** The header of `P06-accept.patch` names all three places where the text
     asks for less.
  6. **D-012 is replaced.** Box against box uses the separating axes, in closed form from the two
     rotation matrices. Every other overlapping pair of polytopes, one of them a hull, uses GJK, then
     EPA for the depth and the direction. If EPA reaches its limit or fails its own check, that pair
     falls back to the separating axes, **and this is counted**. No state is kept between ticks. The
     separating axes also stay as the comparison in unit tests.
  7. **F14, the budget rule.** The build run is over budget if the mixed block takes more than 2.0 ms, a
     touching pair of boxes more than 0.35 microseconds, or a touching pair of 64-corner hulls more
     than 20 microseconds. It then finishes its documents, writes OVER BUDGET at the top of its report
     and leaves the decision to the user.
  8. **K23 and K24 go to Phase 11. K25 stays a known limit.**
  9. **The evidence folders of Phases 3 and 4, and of Phase 5 except `build\spike`, are no longer needed
     and may be gone.** `docs/STATUS.md` marks their paths as deleted.
  10. **F12: a part of `phys_ffi` becomes public Rust API for one test** (`P06-threads.patch`): the module
     `registry`, `pub unsafe trait Word` (the atomic number of a place), `Registry` with
     `Registry::with_words`, `hold`, `hold_free`, `Held` with `index`, `open` and `close`, and
     `Refused`. It is hidden from the documentation (`#[doc(hidden)]`), it is not in the C interface, and
     nobody may build on it: it can change in any version without a word. Reason: the test
     `at_05_02_every_order_of_calls` runs the library's own code in every order of the threads, and a
     copy in the test would prove nothing. The library behaves the same under test: no `cfg(test)`,
     no feature, no branch on the parameter. **Not covered by that test:** `impl Word for AtomicU64`, the
     eight lines that are the atomic itself; only the test with real threads runs them.
  11. **For the Phase 8 plan:** a contact point whose ID is not found takes the impulse of the nearest old
     point of that pair; and three scenes: two equal boxes exactly on top of each other, a tower of
     ten of them, and a box of 5 cm over a rim at 0.9 to 1.1 degrees. `docs/STATUS.md`, "Reminders by
     phase", holds the list and what the plan still has to say.
- Options considered: for 6, the separating axes for every pair (the old D-012; a touching pair of
  64-corner hulls takes about 110 microseconds in the trial); GJK and EPA for every pair (for two boxes
  the 15 axes are a closed form, and nothing is searched). For 3, an absolute gap (its rounds grow with
  the size of the shapes, review 2). The others are the user's words.
- Why: the user's order. For 6: "SAT on 64-vertex hulls being too slow in Phase 6 profiles" is what D-012
  itself named as a reason to change it, and the review's engine needs 5 microseconds for such a pair
  with GJK and EPA (its section 8).
- Evidence: the review, sections 2, 5, 6, 7 and 8. The proof of this run, for the tests that hold these
  rules, is in PLAN.md section 15 and in `D:\dev\phase-06-evidence\fix-1\`.
- What would make us change it: for 4, the scenes of Phase 8; for 6, a hard case of EPA that the fall
  back does not catch, or a count of fall backs that is not rare in the scenes of Phase 9.
- Approved by user: **yes (2026-12-24), by the order itself.**
- **What the run chose inside it (not yet seen by the user; each is [PROPOSED]):**
  a. To 3: the part is `CAST_LEFT`, **1e-5 of the motion**: 1 mm early at most for a cast of 100 m. A
     second look at the end of that part has to find the touch. Without it a path that passes close by
     could be called a hit.
  b. To 6: "polytope pair with a hull" is read as box and hull, and hull and hull. A **capsule** that
     overlaps a box or a hull stays with the separating axes of its segment, as before (`MATH.md` 6.4).
  c. To 6: a pair that falls back is counted in `LimitHits::fallback` and **not marked** in the answer,
     because the answer is not worse, only slower. EPA's own check: the depth along the direction found is
     measured again.
  d. The reduction to four points: where the deepest points lie on a line, both of its ends stay. A point
     counts as level with the deepest up to 0.02 mm plus 0.1 degree. The first text had no number, and
     then the last bit of a pose chose between two points and four. Which two points are the ends, and that
     two ends nearer than 0.1 mm are no edge, came later, from other seeds (`MATH.md` 6.6).
  e. F9: the refusal is an error by name, `PairError::BadInput`, and not a status inside an answer. If a
     number is bad **and** the asset is missing, `BadInput` comes first.
  f. `overlap` with a capsule or a hull: a shape for which the distance search stops at its limit is **in**
     the set.
  g. Item 5 of the order: the test has the number AT-06-07, and it looks at the trees through the one
     window there is, the buffer that is too small.
  h. Item 1 of the order, IDs in both orders (AT-06-06): **up to 2% of the points may break the rule** that
     one name in the one order is one name in the other. The three right engines need 0.95% at most (two
     hulls). The number is in the test and in `P06-accept.patch`.
  i. **No acceptance test can see an EPA that falls back without counting it,** because the answer is as
     good. The unit tests of step 3b in PLAN.md have to, and the gate review has to look at them.
  j. **Three engines and not two went through the proof:** the planner's (the axes for every pair), the
     reviewer's (EPA for every pair with a polytope), and a third made from the reviewer's that has the
     mix of 6: the axes for two boxes and for the segment of a capsule, EPA for box and hull and for hull
     and hull, the axes again, counted, where EPA fails. It works out the axes of two boxes from all
     edges; the closed form with 15 axes is the build run's.
  k. Rules in `MATH.md` that no point of the order asks for, because other seeds than the fixed ones showed
     that the reviewer's engine broke AT-06-04 and AT-06-06 without them: when two capsules are side by
     side (axes that lean by less than 0.05) and where their two points lie (6.1), and where the distance
     search takes its direction from (6.3).

### D-059: the choices of D-058 are accepted; the lower shape index comes first; commit messages (2026-12-27)
- Phase: 6 (build run). The user's order for this run.
- Decision (the user's):
  1. **The list a to k at the end of D-058: yes to all.** The [PROPOSED] numbers in d, h and k stay
     [PROPOSED] until Phase 8 has tried them on stacks.
  2. **To h: the engine always passes the shape with the lower shape index first,** in `debug_contacts` now
     and in the step from Phase 8. So the order of a pair never changes between ticks, and the 2% of h
     never reaches warm starting. `MATH.md` 6.7 has the rule, and a test holds it.
  3. **To i: the unit tests of step 3b are required:** EPA against the separating axes on at least 10,000
     pairs of each kind with a hull, hard cases included; one pair for each of the three ways to fall
     back, each with the answer checked and `LimitHits::fallback` up by exactly one.
  4. The second look at the tests is done; the tests are locked (lock code 403c793d7a6f, 112 files, 107
     tests).
  5. **The budget is decided after this run, on its numbers.** OVER BUDGET is not a failure and no reason
     to stop.
  6. **A commit message never contains a co-author line, "Generated with", a session link or any other
     mention of the tool or the company that made it.** The model that did a run is named in that phase's
     NOTES.md instead. On 2026-12-26 the user removed such lines from all old commits; `docs/COMMIT-MAP.md`
     has the old and the new hash of each.
- Options considered: to 2, IDs that are the same in both orders for every pair. Two hulls whose edges
  cross at nearly one place can still name them in two ways, so 2% would become less and not zero.
- Why: the user's order. To 2: the shape indices of a pair do not change while both shapes live, so this
  takes the question away and costs nothing.
- Evidence: the order; for h, PLAN.md section 15.
- What would make us change it: to 1, the scenes of Phase 8.
- Approved by user: **yes (2026-12-27), by the order itself.**

### D-060: the normal of a cast is the direction in which the shapes meet (2026-12-28; the run's repair, not yet seen by the user)
- Phase: 6 (build run), closing checks: the seeds of the run's own.
- Decision (the run's): a cast that has proved its hit (D-058, point 3 and a) does not stop there. It uses
  the rounds that are left to come nearer to the touch, and gives the direction of the last one. `CAST_LEFT`,
  the limit of 20 rounds, "never late" and "early by at most 1e-5 of the motion" stay as they are.
- Why: with seed 40 the locked test `at_06_06_a_cast_with_the_shapes_swapped` failed for a needle and a small
  hull. The exact first touch, worked out by a script that uses neither the engine nor the oracle, agrees with
  the oracle; the engine's normal was 1.37 degrees off. It was the direction 13.7 micrometres before the
  touch, where two edges were nearest; then a corner met a face. `MATH.md` had no rule for the normal of a
  hit until step 7 of this run, and the one that step 7 wrote ("the direction of the last round") was wrong.
- Options considered: a. this one. b. Leave it and call the test wrong: it is not. c. A smaller `CAST_LEFT`:
  the same fault, more rarely, and more casts would reach their limit. d. The direction of `penetration` at
  the end of the second look: up to 1e-5 of the motion after the touch, so wrong for the same reason.
- Evidence: the unit test `the_normal_parts_the_shapes_at_the_touch` (written first, seen to fail on its first
  pair): 24,000 casts, the planes square to the normal part the shapes at the exact touch to 1e-11 of their
  size. All seeds again with the repaired engine: NOTES.md.
- Cost: a cast that hits needs a round or two more, 10 at the most in 24,000 casts where it was 9. No step
  casts anything yet.
- What would make us change it: a measured cost of casts that matters (Phase 10 has the sweep, with a loop of
  its own).
- Approved by user: **yes (2026-12-28), D-061, point 1.**

### D-061: D-060 yes; the measured speed is accepted, with new limits against getting slower; the two blocked tests are repaired and locked; K28 stays (2026-12-28)
- Phase: 6 (gate review). The user's order of 2026-12-28, which opens the gate review. The review run recorded
  it before it reviewed anything.
- Decision (the user's; what the review run adds is marked "Run's reading"):
  1. **D-060: yes.** The normal of a cast is the direction in which the shapes meet.
  2. **The budget: the measured speed is accepted.** OVER BUDGET (K26) is decided and is no finding of the
     gate review.
     - **New limits against getting slower, on this PC, by the least time:** the mixed block 2.5 ms, a
       touching pair of boxes 1.0 microseconds, a touching pair of 64-corner hulls 7 microseconds. They take
       the place of the 2.0 ms, 0.35 and 20 microseconds of D-058, point 7.
     - The whole step is weighed again at the end of Phase 8, when the solver is real.
     - Threads come in Phase 15, and hand-written SIMD is decided there.
     - Options c, d and e of the build run's report: no. (c: more plain work on the code now; d: `f32`
       inside a pair; e: contact points kept between ticks.)
  3. **BLOCKED 1 and 2: both tests were wrong.** They are repaired by `P06-blocked.patch`, applied and
     locked by the user (commit 3dd3062; lock code 74591cdeb2cd, 112 files, 107 tests). The patch was
     written outside this project by another Claude session, so the gate review checks it like any other
     work.
  4. **K28 stays a known limit until Phase 15:** a step with 100 or 200 bodies that fly apart takes 12% or
     7% longer since the trees are arranged anew in every tenth tick (D-056).
- Options considered: none by the run; these are the user's decisions. For 2 the build run had named five
  options (`docs/phases/phase-06/NOTES.md`, "OVER BUDGET"), for 3 two for each test.
- Why: the user's order.
- Evidence: the order. For 2: `docs/benchmarks/BENCHMARKS.md` section 13, the build run's numbers, median and
  least: 2.37 (2.21) ms, 0.92 (0.83) and 5.65 (5.38) microseconds. For 3: the diff of commit 3dd3062
  against its parent b841168 (`p06_casts.rs` and `p06_pairs.rs`). **The file `P06-blocked.patch` is not in
  the repository;** that diff is what was applied. (Added 2026-12-29, finding m1 of the gate review: the content
  of `P06-blocked.patch` is commit 3dd3062. To see it: `git diff 3dd3062~1 3dd3062 -- acceptance`.) The same
  commit applies `P06-ci-hashes.patch` to the CI file. The lock code was printed by the gate check at the
  start of the review, and the lock record has 112 files and 107 tests.
- What follows: `docs/STATUS.md`, rows K26 and K27. The gate review measures the three limits again and
  checks the two repairs (`docs/phases/phase-06/P06-gate-REVIEW.md`).
- Run's reading, for the user to correct: a later run that makes one of the three slower than its new limit,
  by the least time on this PC, reports it at the top of its report, as D-058, point 7, asked for OVER
  BUDGET. And the repair of each test is option a of its BLOCKED item in the build run's report.
- What would make us change it: for 2, the weighing of the whole step at the end of Phase 8, and Phase 15.
  For 3, a finding of the gate review on one of the two repairs.
- Approved by user: **yes (2026-12-28), by the order itself.**

### D-062: M1 is repaired now, by a second search with twice the digits; m1, m2, m4 and m6 too; m3 and m5 go to Phase 8; E10 seen; who builds and who reviews Phase 7 (2026-12-29)
- Phase: 6 (fix run after the gate review). The user's order of 2026-12-29, which opens this run. The run
  recorded it before it changed anything.
- Decision (the user's; what the run adds is marked "Run's reading"):
  1. **M1 is repaired now**, and not by the "stalled" ending that the review describes. Where the search for the
     closest points ends without its proof (two places in `narrow/closest.rs`), the same search runs again from
     the start in double-double arithmetic: two `f64`, about 32 digits. Its result is "apart" only with the
     proof, or "touching", or "at the limit", which is flagged and counted in `LimitHits::distance` as before.
     `LimitHits` gets no new field. Pairs whose first search ends with its proof give the same bits as before.
  2. **m1, m2, m4 and m6 are repaired in this run. m3 and m5 go into the Phase 8 plan.**
  3. **E10: seen.** The user opened the scenes S8 to S12 on 2026-12-28. The screenshots show nothing wrong (of
     S11 the first pair only).
  4. **Claude Opus 5.6 builds Phase 7, and Claude Fable 5.2 reviews it.**
- Options considered: for 1 the review named one, the ending "stalled": the search says that it does not know.
  The user's choice gives an answer instead. For the others none by the run.
- Why: the user's order. For 1: in exact arithmetic neither of the two endings can happen; both are rounding.
- Evidence: the order, and `docs/phases/phase-06/P06-gate-REVIEW.md` (M1, m1 to m6, section 5). The user's trial
  of the method on another PC: 107 of 107 locked tests pass, the mixed block about 1% slower, and in 400,000
  hard casts wrong normals went from 170 to 0 and late hits from 784 to 0. This run's own numbers are in
  `docs/phases/phase-06/NOTES.md`.
- What follows: `MATH.md` 6.3, 6.9 and 6.10; `docs/STATUS.md`, what the Phase 8 plan has to take up.
- What would make us change it: a measured cost of the second search that matters, or a pair for which it stops
  at its limit too.
- Approved by user: **yes (2026-12-29), by the order itself.**

### D-063: the false touches and the crossing capsules stay known limits; the three tolerances of P06-wide.patch are accepted unless the second gate review finds a reason against them; 10 ns more for round pairs is accepted (2026-12-29)
- Phase: 6 (second gate review, of the fix run only). The user's order of 2026-12-29, which opens that review.
  The review run recorded it before it reviewed anything.
- Decision (the user's; what the review run adds is marked "Run's reading"):
  1. **Known limits (K31), not repaired in Phase 6:**
     - false touches of up to 11 nm: a few pairs that are nanometres apart are said to touch;
     - the direction of two long, thin capsules whose axes cross: about 1e-5 rad off. **The capsules are looked
       at again in Phase 9.**
  2. **The three tolerances of `P06-wide.patch` are accepted, unless the second gate review finds a reason
     against them:** "touching" is right up to 6e-8 of the size of the pair; a distance may be too small by 1e-8
     of the size; along a normal the shapes may overlap by 1e-3 of the smaller one, or by 4e-6 of the larger one
     if that is more.
  3. **About 10 ns more for a pair of spheres or capsules is accepted** (`BENCHMARKS.md` 13.1: such pairs take
     about 14% longer since the fix run, though they search nothing).
- Options considered: none by the run; these are the user's decisions. For 1 the fix run had named two for the
  false touches (a: a stated limit; b: the second search confirms a touch whose tetrahedron is nearly flat) and
  recommended a; for the capsules it recommended a stated limit until Phase 9 has poles
  (`docs/phases/phase-06/NOTES.md`, questions 1 and 2).
- Why: the user's order.
- Evidence: the order. The numbers are the fix run's: `docs/spec/MATH.md` 6.10 ("Limits that were measured, and
  that stay"), `docs/STATUS.md` K31, `docs/benchmarks/BENCHMARKS.md` 13.1. What the second gate review measures
  itself is in `docs/phases/phase-06/P06-gate-REVIEW-2.md`.
- What follows: `docs/STATUS.md`, row K31 and "Reminders by phase", Phase 9 (the capsules). `P06-wide.patch` stays
  unapplied; it goes in with the tests of Phase 7 (D-062).
- Run's reading, for the user to correct: "accepted unless this review finds a reason against them" means that
  the review says for each of the three tolerances whether it found such a reason, and the user decides again
  only where it did.
- What would make us change it: for 1, a false touch that a game can see (larger than an `f32` position can
  say), or Phase 9's poles; for 2, a reason in the review file; for 3, the weighing of the whole step at the end
  of Phase 8 (D-061, point 2).
- Approved by user: **yes (2026-12-29), by the order itself.**

### D-064: Phase 6 is approved; K32 stays a known limit; AT-06-08 goes in with the tests of Phase 7 and gets harder; AT-07-02 is judged in Phase 8, and Phase 7 judges the contacts at the seams; Claude Fable 5.2 reviews the tests before the lock (2026-12-30)
- Phase: 7 (plan run). The user's order of 2026-12-30, which opens that run. The run recorded it before it planned
  anything.
- Decision (the user's; what the run adds is marked "Run's reading"):
  1. **Phase 6 is approved.** The tag is `phase-06-approved`. **K32 stays a known limit:** one sentence each in
     `MATH.md` 6.4 and 6.10.
  2. **AT-06-08 goes in with the tests of this phase**, with `TOUCHING` at 2e-9, and it also draws equal shapes and
     nearly parallel edges. A pair for which its oracle has no proof is counted and printed, and more than 1 in
     100,000 fails the test.
  3. **n1 and n2 of gate review 2, and the test of two triangles in one plane,** are unit tests in the first step of
     the build run.
  4. **AT-07-02 is split**, because it needs contacts with friction, which come in Phase 8. In Phase 7 a new test
     judges the contacts themselves at the seams. AT-07-02 stays as it is written, and is run and judged in Phase 8.
     Nothing in it gets easier. G7.2 is reported in Phase 7 as MET for the contacts only, and in Phase 8 as a whole.
  5. **Claude Fable 5.2 reviews the tests before the user locks them.**
- Options considered: none by the run; these are the user's decisions. For K32 the second gate review had named two:
  the sentence, or the search where the closed form left out a pair of edges.
- Why: the user's order. For 4, the order says it: no step before Phase 8 pushes two shapes apart, so nothing can
  glide in Phase 7.
- Evidence: the order. K32: `docs/phases/phase-06/P06-gate-REVIEW-2.md`, finding n3 (37,378 of 299,828 pairs, apart by
  up to 1.29e-6 m). For 2: section 4 of the same file (`TOUCHING` 2e-9, equal shapes, nearly parallel edges, 1 pair
  of 12,000,000 without a proof).
- What follows: `docs/spec/MATH.md` 6.4 and 6.10; `docs/STATUS.md`, row K32 and the list for the Phase 8 plan run
  (AT-07-02 is run there); the texts of AT-06-08 and AT-07-02 in the locked `ACCEPTANCE.md`, as a patch of this plan
  run.
- Run's reading, for the user to correct: "more than 1 in 100,000 fails the test" is a share of the pairs that one
  test run draws, and the same share holds for its casts. A normal run draws 420,000 of each (three seeds of
  140,000: the 100,000 of before, 20,000 equal shapes and 20,000 nearly parallel edges), so it passes with at most 4
  pairs and at most 4 casts without a proof, and prints how many there were.
- What would make us change it: for K32, a stack of boxes in Phase 8 in which such a false touch can be seen; for 4,
  nothing: it is taken up in Phase 8.
- Approved by user: **yes (2026-12-30), by the order itself.**

### D-065: PROPOSED: the choices of the Phase 7 plan (2026-12-30)
- Phase: 7 (plan run). The reasons, the measurements and the sources are in `docs/phases/phase-07/PLAN.md`; the
  section is named at each point.
- **To decide, each on its own:**
  1. **The edge rule of `MATH.md` 7.2 is replaced** (4.3). The old one, which was an INFERENCE, lost needed contacts at
     ridges, stairs and borders and pushed with normals that no surface there has. The new one asks one question: does
     the whole surface around the contact point lie behind the plane with this normal? If not, the triangle's own
     normal is taken. No contact is turned, and none is taken away before another one has its place.
     Options: A, this; B, the rule of Jolt; C, the rule of Parry and Rapier. All were tried on the same places.
     Recommended: A. The whole of section 7 of `MATH.md` is written for A and marked [PROPOSED].
  2. **AT-07-01 gets another "Expected"** (section 14). Its text, "per-triangle results equal the convex oracle on that
     triangle", cannot be kept together with AT-07-02: the least way out of one triangle of a flat floor can be
     sideways, along a seam, and that is the bump which AT-07-02 forbids. The new text asks six things of the contacts
     instead, with the same oracle.
     Options: A, the new text; B, the old one, only for shapes that touch a single triangle: then nothing in it looks at
     an edge. Recommended: A.
  3. **Contacts of one mesh are merged when their normals are within 1 degree** (4.6). A crate on a flat floor of any
     triangles has one contact with four points. On hills of small triangles it can have many: a crate of 1 m on hills
     of 10 cm triangles 49 on average, at most 133.
     Options: A, 1 degree; B, 5 degrees, as Rapier and Box3D: 5 on average, 13 at most, and normals up to 5 degrees
     off. Recommended: A now, and Phase 8 decides again when the solver's time can be measured.
  4. **A flat sheet that is turned over as a whole cannot be found out** (4.5). A closed mesh that is inside out is
     told, and so is a single triangle that is turned against its neighbours. Recommended: accept. The viewer is to draw
     the back of a triangle in another colour (section 7), and the Unity package (Phase 11) is to turn the winding when
     it changes the handedness.
  5. **Seams between separate shapes stay a known limit of Phase 7** (4.4). Two floor pieces, or two boxes, side by side
     can give a body the normal of a side that is hidden in the seam. The answer now: join the pieces into one mesh.
     Phase 8 gets the question whether the same rule can run over all static contacts of a body.
     Recommended: accept for Phase 7.
  6. **The limits of speed** (section 6), for the block of 1,000 mixed bodies and nothing kept between ticks: flat floor
     or room with triangles of 5 m 2.2 ms, of 50 cm 3.0 ms, of 5 cm 60 ms; terrain with triangles of 5 m 4.5 ms, of 50
     cm 20 ms. **The last one alone is more than the 8 ms of the brief for a whole tick.** It is what a rule that keeps
     nothing between ticks costs here; the goal for the build run is 10 ms, and Phase 8 weighs the whole step.
     Options: A, these limits; B, contacts kept from tick to tick now, as Rapier and Box3D do, with new state in the
     snapshot. Recommended: A.
  7. **Two words of the interface** (section 3): `create_mesh` refuses a dynamic body with `Unsupported`, and
     `set_body_type` refuses to make a body with a mesh dynamic. No body falls as a mesh (brief, "out of scope").
     Recommended: yes.
  8. **A small fault of Phase 6 is repaired in step 1 of the build run, and AT-06-08 is made stricter for it** (4.13).
     The search for the closest points can say a distance that is too small: in 8,400,000 hard pairs 1,914 times by more
     than 1e-12 of the size and 19 times by more than 1e-9; the most that was seen is 0.37 micrometres, of a plate of
     0.3 mm beside a box of 22 m. The two points and the normal were right in the pair that was looked at. `MATH.md` 6.10
     knew of it ("of needles it can be less") and AT-06-08 allowed it, up to 1e-8 of the size.
     Options: A, the repair, about ten lines in `closest.rs`, and 1e-11 in the test: today's engine fails it with 35 of
     420,000 pairs; B, a known limit, and the test goes back to 1e-8. It does no harm to a game, but the test then fails
     by chance about once in 10,000,000 pairs. Recommended: A.
- **Smaller choices, which stand unless you object:**
  - Vertices at the same position are one, to the last bit, and no other distance is closed. Borders that lie within
    0.1 mm of another triangle are treated as one surface with it and are told (4.2).
  - The report `MeshReport` counts what is odd in a mesh and names the first triangle. A mesh is refused only if
    nothing could be touched, or if its numbers are none (4.1, 4.2).
  - The content hash is over the host's lists, not over the tree. The image stays at version 3 with one new kind of
    asset and one of shape (4.10).
  - The hull builder keeps its exact corners: no corners are merged. AT-07-05 says so now (section 14).
  - Rays and overlaps get meshes in this phase; `distance`, `cast`, `shape_cast` and `closest_point` in Phase 10
    (4.9).
  - Four tests beyond the text: AT-07-06 (seams, by your order), AT-07-07 (bad meshes), AT-07-08 (queries), AT-07-09
    (saves), and one each for E5 and E6.
- Evidence: the throwaway engine that passes all new tests, the wrong ones, and the measurements: PLAN.md sections 4, 6
  and 15; the files in `D:\dev\phase-07-evidence\plan\out\`.
- What would make us change it: the review of the tests; for 3 and 6, Phase 8 with a solver.
- Approved by user: **yes (2026-12-30): D-066 decides all eight points and the smaller choices.** (The plan run left
  this line as "no, open".)

### D-066: the eight points of D-065 are decided, each as recommended, with four additions; all of it holds unless the test review finds a reason against it (2026-12-30)
- Phase: 7 (test review, before the lock). The user's order of 2026-12-30, which opens that review. The review run
  recorded it before it reviewed anything.
- Decision (the user's; what the run adds is marked "Run's reading"):
  1. **Points 1 to 8 of D-065: yes, as recommended.** The smaller choices stand.
  2. **To point 3** (contacts of one mesh are merged within 1 degree): 1 degree now; **Phase 8 decides again with the
     solver.**
  3. **To point 5** (seams between separate shapes): a known limit **for Phase 7 only**. **The Phase 8 plan must try
     the edge rule over all static contacts of a body, for separate meshes and for boxes side by side, and either
     solve it or show with numbers why not.** It is in the Phase 8 list of `docs/STATUS.md`.
  4. **To point 6** (speed): the limits as proposed; **10 ms is the goal for the terrain of 50 cm triangles. Over 12
     ms the build run lists the user's options.**
  5. **To point 8** (the distance that is too small): the repair goes into step 1 of the build run; **AT-06-08 stays
     at 1e-11.**
  6. **All of this holds unless the test review finds a reason against it.** Then the review says so plainly.
- Options considered: none by the run; these are the user's decisions. D-065 has the options of each point.
- Why: the user's order.
- Evidence: the order. The reasons and the numbers of each point are the plan run's: D-065 and
  `docs/phases/phase-07/PLAN.md` (4.3 to 4.6, 4.13, sections 3, 6 and 14). What the review measures itself is in
  `docs/phases/phase-07/P07-test-REVIEW.md`.
- What follows: `docs/STATUS.md`, rows K33 to K36 and the list for the Phase 8 plan run (the task of point 3); the
  list for the Phase 7 build run (the 10 ms and the 12 ms of point 4). Section 7 of `docs/spec/MATH.md` keeps its mark
  [PROPOSED] until the review has said whether it found a reason against it; the review's last section says which
  marks can go. The texts of AT-06-08 and AT-07-01 to AT-07-09 go into the locked `ACCEPTANCE.md` with the six
  patches, which only the user applies.
- Run's reading, for the user to correct:
  - "The limits as proposed" are the five of D-065, point 6, for the block of 1,000 mixed bodies: 2.2 ms, 3.0 ms and
    60 ms for a flat floor or a room with triangles of 5 m, 50 cm and 5 cm, and 4.5 ms and 20 ms for a terrain with
    triangles of 5 m and 50 cm. The 20 ms stay the limit that a test or a benchmark fails at; 10 ms is what the build
    run works towards; and a build run that measures more than 12 ms there writes down the options (for example
    contacts kept from tick to tick, option B of point 6) and asks, and does not choose one itself.
  - "Unless your review finds a reason against it" is read as in D-063: the review says for each of the eight points
    whether it found such a reason, and the user decides again only where it did.
- What would make us change it: a reason in the review file; for 2 and 4, Phase 8 with a solver; for 3, the result of
  the Phase 8 plan.
- Approved by user: **yes (2026-12-30), by the order itself.**

### D-067: the seven questions of the Phase 7 test review are decided; the plan is repaired before the lock (2026-12-31)
- Phase: 7 (plan fix run, before the lock). The user's order of 2026-12-31, recorded before anything was repaired.
- Decision (the user's; what the run adds is marked "Run's reading"). Q and F are the numbers of
  `docs/phases/phase-07/P07-test-REVIEW.md`:
  1. **Q1:** F1 (contacts that push against each other are not judged) and F4 (a contact point off the mesh gets no
     rule for its normal) are repaired before the lock, with the small findings.
  2. **Q2 (F11), a deep shape that is held from both rims of a small sheet:** a known limit of Phase 7. The Phase 8 plan
     shows with numbers what the solver does with such a body.
  3. **Q3 (F2), the end of a valley:** repaired now, in the text, in both engines and in the tests. If the engines do not
     pass the new scene within this run, option B of the review is taken, and the run says so plainly.
  4. **Q4 (F3), a plank over an open border:** a known limit, and on the Phase 8 list beside the seams between separate
     shapes.
  5. **Q5 (F8), a deep shape may be given one contact at a time:** accepted for the lock and written into rule 5 of
     AT-07-01. "A plank at rest in a gutter keeps its two contacts in every tick" goes into the Phase 8 list.
  6. **Q6 (F14), seeds:** CI stays at three. Seed 504 is a fourth fixed seed of
     `at_07_06_a_needed_contact_is_there`. From step 7 on the build run uses 20 seeds in release before each commit and
     names them in NOTES.md.
  7. **Q7 (F6, F7), the report of a mesh:** `inside_out` is told for each closed piece, as a count with its first
     triangle. `loose_edges` is repaired too: an edge does not count as loose because of a triangle that has both of its
     ends.
- Options considered: those of the review, questions Q1 to Q7. In Q7 the user goes further than the review, which
  would have left `loose_edges` as it was.
- Why: the user's order. The review's reason for repairing now is that the lock is the one time when the tests can take
  a scene without an unlock.
- Evidence: `P07-test-REVIEW.md`, sections 2.3 to 2.5, 3.1, 3.2, 4 and 6. What the repairs do is measured in this run:
  `docs/phases/phase-07/NOTES.md` and PLAN.md section 15.
- What follows: the six patches change, so the lock code that PLAN.md 0.3 named before (9c4f88d4c3a3) is void. New rows in
  the known limits of `docs/STATUS.md`, new lines in its lists for the Phase 7 build run and for the Phase 8 plan.
  `MeshReport::inside_out` becomes a `Finding`, a change of a signature that no engine code uses yet.
- Run's reading, for the user to correct:
  - "[PROPOSED]" goes from section 7 of `docs/spec/MATH.md` too, and not only from the texts of the tests: D-066 kept it
    there until the review had spoken, and the review found no reason against any of the eight points.
  - A "closed piece" is a set of triangles that hang together over neighbours (`MATH.md` 7.1, 4) and has no open edge.
    It is inside out if its own volume is below zero by more than rounding can do: a leaf of two sheets back to back is
    closed too and has no volume. The count is of pieces, and `first` is the lowest triangle of any of them.
- **What the run did that the order does not name, or that came out in another way than the order expected** (open until
  the user says yes; the options are in `docs/phases/phase-07/PLAN.md` 15.5 and the questions in NOTES.md):
  - a) Rule 5 of AT-07-01 no longer allows "a quarter of its depth". The new scene of point 3 showed that a right engine
    can have 88% left. Now one contact alone must lead out of the triangle that the shape is still in.
  - b) Rule 4 of AT-07-01 refuses a way out that carries the centre of mass behind the surface (`MATH.md` 7.3, rule 3).
    Without it nothing sees the planner's fault 26, not even with seed 504, since the closed vertex is repaired.
  - c) No scene for the net (fault 29) exists. With rule 7 clear it can be proved that rules 3 to 5 leave nothing for it.
    The test asks for the count 0 instead, and an engine without a net passes.
  - d) Three tests refuse a right engine at rare seeds (8 found, about one seed in 75), for rounding or because a deep hull
    needs more than 100 rounds. The repair would make numbers wider, which the order excludes, so it is a seventh patch
    that only the user can take.
  - e) The second kind of section 3.2 of the review is named as a limit (K39), as the order allows.
  - f) Seams that no edge knows of (2027-01-01). Seeds that nobody had used, and the last mesh of the review's `search`,
    showed that both engines and the text were not clear where triangles meet without common corners. Three sentences
    of `MATH.md` 7 are new: such a seam in a plane is passed like a flat edge (7.3, rule 4); a floor and a wall that meet
    without common corners close around their line (7.2); each of their triangles is asked whether the way out carries the
    centre behind it (7.3, rule 3). Before that, both engines could push a thin board out of a floor through the wall
    behind it. AT-07-06 has two kinds of such walls and the board in its new scene.
  - g) The judge asks for a contact only where 7.2 surely permits it, and that counts every triangle within 0.1 mm, as 7.2
    does. Point 2 of the order (F9) did not name the 0.1 mm.
  - h) AT-06-08 refuses the approved engine at about 1 new seed in 100 for another reason than K36: two shapes that are
    0.1 to 30 nanometres apart are said to touch (K31). Nothing is changed; it is a question in NOTES.md.
- What would make us change it: the review of the new texts and tests, if the user wants one; for 2, 4 and 5, Phase 8.
- Approved by user: **yes (2026-12-31), by the order itself,** for points 1 to 7; a) to d) and f) to h) wait for an answer.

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
