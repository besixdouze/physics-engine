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
- Status: **accepted, not applied.** The user said on 2026-12-02 not to apply it now. The file
  is locked and Claude Code did not touch it. The exact change is in
  `docs/phases/phase-00/P00-locked-files.patch` (second version, 66 entries), and
  `docs/research/BRIEF_CHANGES.md` (BC-35) shows the same text. The user applies it through
  the unlock steps and then locks again. It has to be in place before the Phase 2 build run,
  which copies this file into every core crate.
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
    section 9. Not applied: BRIEF.md is locked, and the exact wording for the brief is not
    written yet. It goes in a second patch at the start of Phase 1 (D-007).
  - **BC-35 accepted** (it is the text for D-004). It reaches the locked file only through the
    unlock steps that the user runs.
  - BC-05 to BC-31: not decided.
  - BC-36 (the resume line in the brief): proposed. Its wording goes in the same second patch
    (D-007). The user approves it, or not, when that patch is written.
- Options considered: leave the roadmap as it is (first comparison in phase 14); BC-32 only;
  BC-32 and BC-33 together.
- Why: the kill tests need only other engines, cost days, and can remove two of the three
  candidates before any work is spent building toward them. The lab's novelty changed in the
  fix run (it is now a combination of existing parts), so its place in the roadmap deserves a
  separate decision with the corrected facts.
- Evidence: `docs/research/BRIEF_CHANGES.md` BC-32 to BC-34; D-002.
- Status: **nothing is applied.** `docs/ROADMAP.md`, `docs/BRIEF.md` and
  `tools/gate/core-clippy.toml` are locked and Claude Code did not touch them. The exact
  changes for G2.7 and BC-35 are in `docs/phases/phase-00/P00-locked-files.patch`, written for
  the user to apply. BC-32 offered two places for the new item; the user chose Phase 2. The
  line the patch adds after G2.6 is:
  ``- [G2.7] In `tools/comparison`, run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt. Record pass or fail with numbers in DECISIONS.md. A pass by an outside engine removes that differentiator.``
  (Before 2026-12-02 this entry printed the line without the backticks around the folder name.
  The patch has BC-32's wording, with them, like the other paths in the roadmap.)
  Two things follow from G2.7:
  1. The numbers in D-002 tests 2 and 3 are still [PROPOSED]. Phase 1 must fix them before G2.7
     runs, or the tests could be tuned after seeing results.
  2. Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet.
- What would make us change it: the developer answers show no interest in carrying or in
  corrections at all (then the two tests measure something nobody asked for); or Phase 1 cannot
  define the tests precisely enough to be fair to outside engines.
- Approved by user: yes. BC-32 on 2026-12-01. Its place inside Phase 2, BC-01 to BC-04 and
  BC-35 on 2026-12-02. BC-33: on hold. BC-34: not decided.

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
  - Left alone: the requirement that the user can explain every part (CLAUDE.md, and the
    second half of the same line in the brief). Confirmed by the user later on 2026-12-02:
    "The requirement that I can explain every part stays."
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
    of Phase 1.
  - The requirement that the user can explain every part stays (see D-006).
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
- Approved by user: yes, 2026-12-02.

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
