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
diff --git a/docs/CHAT_HANDOFF.md b/docs/CHAT_HANDOFF.md
index ee29674..15f4439 100644
--- a/docs/CHAT_HANDOFF.md
+++ b/docs/CHAT_HANDOFF.md
@@ -5,8 +5,8 @@ are what you know about my project. If you need another file, ask for it by name
 
 ## The project
 A 3D rigid-body physics engine written from scratch in Rust with Claude Code. It is a tool for
-developers of co-op games, Unity first and Unreal later. It is also a resume project, so I must be
-able to explain every part. `BRIEF.md` says what to build, `ROADMAP.md` the phases and gates,
+developers of co-op games, Unity first and Unreal later. I must be able to explain every part.
+`BRIEF.md` says what to build, `ROADMAP.md` the phases and gates,
 `STATUS.md` where it is now and `DECISIONS.md` what was decided. This file does not repeat the
 current state, so that it cannot go out of date.
 
diff --git a/docs/DECISIONS.md b/docs/DECISIONS.md
index 12ab07f..187cd89 100644
--- a/docs/DECISIONS.md
+++ b/docs/DECISIONS.md
@@ -11,3 +11,553 @@ Newest last. A decision is final only when "Approved" has a date.
 - Evidence:
 - What would make us change it:
 - Approved by user:
+
+---
+
+### D-001: Recommendation on the planned position: CHANGE
+- Phase: 0
+- Decision: **CHANGE.** Reworded in the fix run of 2026-12-01. The recommendation
+  itself did not change (see "After the fix run" below). In plain words:
+  - **As a product that studios would adopt in place of what exists: NOT SHOWN.** The brief's
+    requirement "a real reason to try it instead of what already exists" is **not met today**,
+    and nothing found in Phase 0 shows how it will be met. That verdict rests on three separate
+    statements. They are not equally strong, so each one names its kind of evidence:
+    1. **Uniqueness: fails on paper.** Kind of evidence: desk evidence. Pages were read; nothing
+       was run. Every engine-side feature the brief planned to stand on is offered or claimed
+       by someone else (COMPARISON.md section 3). Photon even ships a playable sample game of
+       exactly this genre, with grab, carry, throw, ragdolls and jointed props (Quantum
+       Friendslop; found by the second review). This is well supported as an answer to "is the
+       idea new?". It says less about "is the need already served?", because several of those
+       offers are young or are a different kind of product (see the options below).
+    2. **Demand: unknown.** Kind of evidence: nobody was asked; a few public accounts exist,
+       they cut both ways, and none of them is about choosing a physics engine. The five
+       questions at the end of this file are not posted yet. What the accounts say, exactly:
+       - Three shipped physics co-op games were found (R.E.P.O., Roadside Research, LEGO
+         Voyagers). None is reported to have changed physics engine. The source names the
+         engine only for LEGO Voyagers; for the other two it is an inference.
+       - The LEGO Voyagers programmers say they did not chase perfect determinism and advise
+         against forcing it where a game does not need it. But they added online play when the
+         game was essentially finished, so the engine was never a choice for them.
+       - The author of Epic's networked physics tutorial says resimulation is overkill for a
+         co-op or casual game "at the moment", speaking of Unreal's own system.
+       - The same accounts say physics made networking hard (R.E.P.O., LEGO Voyagers), and that
+         physics alone was not reliable for fast objects (LEGO Voyagers). R.E.P.O.'s patch notes
+         show grab bugs fixed as late as November 2026, which PROBLEMS.md sorts as game code.
+       - All of these accounts are hosted by vendors, and games that failed do not get written
+         up.
+    3. **Kill tests: not run.** Candidates 2 and 3 in D-002 are undercut by other engines' API
+       pages only. Whether an awake stack survives rounded network states has not been tested
+       on any engine by anyone found.
+  - **The project can honestly continue as the other things the brief asks for:** a
+    from-scratch engine you can explain, and a resume project. Neither depends on being unique.
+  - **Its one candidate for public value is the network lab** (D-002, item 1). The lab measures
+    any engine. It is a reason to use the lab, not a reason to choose this engine. After the
+    fix run its novelty is narrower than first written: every part of it exists somewhere in
+    public, and only the combination was not found.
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
+     before this engine can run it (BRIEF_CHANGES.md BC-32, BC-33). On 2026-12-01 the user
+     accepted BC-32 and put BC-33 on hold (D-005).
+  4. Post the five questions at the end of this file and record the answers before Phase 1 is
+     approved (BC-34). The user will post them (said on 2026-12-01).
+  5. Keep README.md saying "learning and research engine" until a comparison is won or
+     developers' answers show demand.
+- Options considered:
+  - **GO** as written. Rejected. BRIEF section 4 asks Phase 0 to say plainly if someone already
+    offers the position. Those who offer it, or part of it, each with its maturity and its kind
+    (added in the fix run):
+    - Photon Quantum sells synced co-op physics with ragdolls to Unity developers. Commercial,
+      3.1 stable. It is a whole simulation framework: the game's logic is written inside it, in
+      fixed point, and runs through Photon's cloud. Its 3D moving bodies are spheres, boxes,
+      capsules and compounds (COMPARISON.md section 2). It comes with a downloadable sample
+      game of this exact genre, "Quantum Friendslop": up to 6 players, grab, carry and throw,
+      ragdolls, a rope bridge. In that sample one player at a time holds a prop (found by the
+      second review).
+    - Unity's own ECS stack has stateless physics that its manual calls deterministic, with
+      predicted networking. For ECS projects only. Whether the determinism holds across
+      platforms is UNVERIFIED.
+    - Box3D covers the engine features on paper and has Unity bindings. Its author calls it
+      alpha software; it is at v0.1.0 and has no public snapshot API yet. Its Unity package
+      calls its own status early (0.8.x).
+    - unified-box3d names co-op rollback as its purpose. Created 2026-11-11, 0 stars, written
+      by AI by its own disclosure.
+    - Klotho (found in the fix run) is an open-source deterministic rollback framework with its
+      own physics for Unity and Godot. 89 stars. Only its README was read.
+    None of these is the same kind of thing as the planned library with a Unity package. That
+    does not rescue GO: the requirement is a shown reason to choose this engine, and there is
+    none yet.
+  - **STOP.** The right answer if adoption by studios were the only goal. Not recommended as the
+    whole answer because two of the brief's goals, a from-scratch engine you can explain and a
+    resume project, are untouched by the evidence.
+  - **CHANGE to building the toolkit and the lab on Box3D or Rapier, with no engine of our own.**
+    The fastest way to help developers, and what the product evidence points at. It conflicts
+    with the [REQ] "from scratch". This is your decision to make, not mine. Point 3 above is the
+    middle path: the lab starts on an outside engine anyway.
+- Why. Reasons against a product claim:
+  - Uniqueness fails on paper (statement 1 above).
+  - Two of the three candidate differentiators rest on things other engines already expose as
+    ordinary APIs, and the third is a combination of parts that each exist (D-002).
+  - Three shipped physics co-op games were found. None is reported to have changed physics
+    engine (PROBLEMS.md P01 and "Evidence against" items 1, 2 and 10). For the one team that
+    describes its choice, the engine was never open to change.
+  - A developer starting such a game on Unity can begin from Photon's Friendslop sample today
+    ("Evidence against" item 11).
+  - Adopting any outside engine costs a Unity project its physics components (P24).
+  - A new engine by an unknown author is the hardest thing to get a studio to depend on
+    (INFERENCE).
+- Reasons for. (The first version of this decision listed none. They were in COMPARISON.md
+  section 5 and did not reach the decision.)
+  - Vendors say plainly that re-simulating Unity's built-in physics is expensive and that
+    quality falls with latency (P14, P17).
+  - The LEGO Voyagers team says fast objects could not be left to the physics engine, and
+    R.E.P.O.'s patch notes show clipping bugs fixed in May 2026 (P16). The causes may be game
+    code; the sources do not say. (R.E.P.O.'s grab bugs of November 2026 are sorted as game
+    code in P02, so they are not counted here.)
+  - A few Unity developers say they have outgrown built-in physics (P21). Unity dropped its
+    plan for a Havok backend for GameObject projects, so no second built-in engine is coming
+    for them. (Weak: nothing those projects could use today was taken away.)
+  - The nearest offers are young or differ in kind (options above). A physics library with full
+    snapshots and a Unity package for GameObject projects was not found in one piece: Rapier
+    has the snapshots and no Unity package; Jolt has save and restore with limits and
+    community Unity bindings that call themselves work in progress; box3d-unity has the
+    package, and Box3D has no public snapshot API yet. That gap exists on paper only, it is
+    closing, and nobody has said they want it filled (all INFERENCE from the tables in
+    COMPARISON.md).
+  The list is short and each item is weak. (After the second review one item was removed from
+  it: "nobody publishes re-runnable network measurements" is a reason for the lab, not for
+  this engine.)
+- About the count of problems. "Of the 24 sourced problems, 12 belong mainly to netcode, game
+  code or integration, 3 are mixed, and 9 are engine-only" is my own sorting of my own list.
+  Before the first run's reviewer had P06 moved it was 11, 4 and 9. Four of the 12 (P03, P06,
+  P15, P19) have a stated engine part; with those counted as mixed the split is 8, 7 and 9. The
+  list is what one day of searching found. It is not a sample of what developers suffer from,
+  so none of these numbers says how common anything is. What does hold: for at least 5 of the 9
+  engine-only problems an existing engine already has an answer (P09 to P12 and P20).
+- After the fix run (2026-12-01): **the recommendation is still CHANGE.** The review of run 03
+  said the words "the evidence says STOP" went past the evidence, and asked that the
+  recommendation not be changed just to please it. What I conclude after reading the sources
+  again in full:
+  - The review is right about the wording. "STOP as a product" was not a finding. It was the
+    opinion of the first run's reviewer (its finding 3, under the heading "My view"), copied
+    into the decision line. Nothing read at that time showed that studios would refuse such an
+    engine. The decision line now says NOT SHOWN and keeps the three statements apart.
+  - Demand stays "unknown". In the first draft of this fix I wrote that one interview (LEGO
+    Voyagers) made it "lean against". The fix run's second reviewer showed that this went past
+    the source: the team retrofitted online play into a finished game, so they never chose an
+    engine, and their advice is about how much synchronization a casual game needs. I checked
+    the interview again and agree. Statement 2 now says what each account says and no more.
+  - What did get stronger is statement 1. The second review found Photon's Friendslop sample: a
+    working, networked game of this exact genre that any Unity developer can download.
+  - CHANGE still follows, for four reasons. The uniqueness claims cannot stand. The product
+    case is not shown. The brief's other goals (from scratch, explainable, a resume project)
+    are not touched by any of this evidence. And two cheap sources of evidence are now agreed
+    to come early: the kill tests (BC-32, accepted but not yet written into the locked
+    roadmap) and the five developer questions (to be posted by the user).
+  - What those two can and cannot do: the kill tests can only remove candidates 2 and 3 or
+    leave them alive; the developer answers are the only thing in sight that bears on demand.
+    Neither can by itself turn "not shown" into "shown".
+  - Not GO, because the [REQ] is unmet. Not STOP, because the evidence bears on one of the
+    brief's goals only, and even there it is "not shown".
+- Evidence: `docs/research/PROBLEMS.md`, `docs/research/COMPARISON.md`, `docs/research/RESEARCH.md`
+  sections 9 and 11, the first run's fresh-context review (summarized in the run 03 report,
+  section 8), the review `docs/phases/phase-00/P00-run-03-REVIEW.md`, and the fix-run table in
+  `docs/phases/phase-00/NOTES.md`.
+- What would make us change it:
+  - To **STOP as a tool for others** (it could go on as a private learning project): the kill
+    tests show outside engines pass tests 2 and 3, **and** developers' answers show no wish to
+    replace or bypass built-in physics.
+  - To **the option of building on an existing engine**: you decide "from scratch" matters less
+    than helping developers soon.
+  - To **GO with a product claim**: this engine wins a pre-registered comparison in the lab, or
+    developers' answers show real demand.
+  - Recheck when the lab work starts: whether a public network lab for physics exists by then.
+- Approved by user: yes, 2026-12-02. Accepted as written ("I accept CHANGE as written"). The
+  text above is as it was accepted; only the label "Decision (proposed)" became "Decision".
+  Recorded with the approval, as the user stated it:
+  - The product verdict stays **NOT SHOWN** until the kill tests have run (BC-32, gate G2.7).
+  - **"From scratch" is a requirement.** Claude Code must not drop it on its own.
+  - **Path A** (this project's own engine) or **Path B** (build on Box3D or Rapier) is decided
+    by the user after the BC-32 results.
+  - The user's priorities are in D-006.
+- Notes at approval. These are Claude Code's reading on 2026-12-02. They are not part of what
+  the user accepted, and the user has not confirmed them:
+  - Until that decision the work follows Path A: "from scratch" is a requirement, and the next
+    two phases specify and scaffold this project's own engine.
+  - The order of events matters. Phase 1 writes the full specification of an own engine before
+    G2.7 runs in Phase 2. If Path B were chosen then, the collision and solver parts of that
+    specification would go unused.
+  - What the kill tests can do is stated under "After the fix run": they can remove candidates
+    2 and 3 of D-002 or leave them alive, and they cannot by themselves turn NOT SHOWN into
+    shown. So "until the kill tests have run" names the next time the verdict is looked at. It
+    does not promise that the verdict changes then. The developer answers are still the only
+    thing in sight that bears on demand.
+  - Three sentences above give "a resume project" as a reason to continue: the bullet "The
+    project can honestly continue...", the STOP option, and the bullet "CHANGE still
+    follows..." under "After the fix run". D-006 removes that goal. The sentences stay as
+    accepted; read them without that part. What then carries CHANGE over STOP is the
+    from-scratch requirement, the wish to be able to explain the engine, and the fact that the
+    product case is untested, not refuted.
+  - The one goal this decision's evidence does bear on, adoption by developers, is now the
+    user's first priority. For that goal the verdict is NOT SHOWN.
+  - Point 5 of "What changes if you accept" says to keep README.md saying "learning and
+    research engine". README.md has never used those words. It says there is no engine yet,
+    and it makes no claim of being first or unique. README.md was not changed. Asked about
+    this, the user decided later on 2026-12-02: leave README.md alone (D-007). That last
+    sentence is the user's decision. The rest of these notes is still Claude Code's reading.
+
+### D-002: At most three candidate differentiators, each with a test and a disproof
+- Phase: 0
+- Decision: the three candidates below, with their status after a desk check of
+  other engines' public APIs and, for candidate 1, of the public tools nearest to it.
+  **After the fix run: two are weakened and one is expected to fall. None stands untouched.**
+  (The first version said "one stands".) None is a claim until its test passes. Numbers marked
+  [PROPOSED] are starting values to fix in Phase 1 before any test is run, so they cannot be
+  tuned afterwards.
+
+**1. Re-runnable evidence under bad networks (the network lab). Status: weakened (changed in the
+fix run). Every part of it exists in public; only the published measurement was not found. It
+is about the lab, not the engine.**
+- Why the status changed. Candidates 2 and 3 were judged by one question: do the parts already
+  exist elsewhere? The first run did not put that question to candidate 1 with the same care,
+  and it described two of the nearest tools wrongly (COMPARISON.md section 5a). The fix run's
+  own second review then found the neighbors closer still. Asked properly, the answer is the
+  same kind as for candidate 3: the parts exist, and a tested whole was not found. "Weakened"
+  may be generous.
+- What is still not found, in one sentence (rewritten after the second review): anyone who
+  **publishes** repeatable correction measurements for a physics engine under simulated
+  latency, jitter and loss, for one engine or for several, or for the engines Unity developers
+  use (ten searches, PROBLEMS.md search log).
+- What is no longer part of what is missing: running a real 3D physics engine in a carry scene
+  under simulated latency, jitter and loss (an open Bevy project does it by default), and
+  reading correction sizes in an automated check under simulated latency (the Colyseus
+  playground does it for toy simulations).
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
+  starts (run a real search then and log the queries; ten queries by 2026-12-01 found
+  none); or (b) on the primary comparison an
+  outside engine is equal or better within a 10% margin [PROPOSED]. In case (b) the lab is
+  still worth publishing, and the README must say that it shows no advantage for this engine.
+- Known neighbors (COMPARISON.md section 5a; corrected in the fix run, each page read in full):
+  - Colyseus ships an interactive netcode playground with latency controls. Its source is
+    public under the MIT license. Its automated checks run under simulated latency and read
+    and print correction sizes, inside pass or fail checks, for tiny purpose-built simulations.
+    It covers one framework and publishes no table of results. (The first version called it
+    closed source. That was wrong. The fix run then said its checks give pass or fail only.
+    That was wrong too.)
+  - Lightyear, an open networking library for the Bevy engine, has a carry demo on the Avian 3D
+    physics engine, and every example client runs under a simulated link by default: 100 ms
+    latency, 15 ms jitter and 2% loss, halved per direction. Those are close to the conditions
+    proposed above. It publishes no measurements. (The fix run described it from its README
+    only and missed this.)
+  - Physics Arena runs 11 engines on shared scenes from one command, and judges their physical
+    behavior as well as timing them. It simulates no network and has no license. (The first
+    version said three engines and speed only. That was wrong.)
+  - One more cross-engine speed benchmark exists, by the author of Colyseus, and a benchmark of
+    Unity netcode libraries.
+  - One developer has shown Jolt with prediction and rollback at 300 ms of simulated latency,
+    as a video with source and no measurements.
+  - netcode-workbench is an open netcode debugging console with simulated latency and loss (2D,
+    dormant since 2021; not re-read in the fix run).
+  So neither the idea nor any of its parts is new. What was not found is anyone publishing the
+  measurements.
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
+- Added after the second review: a packaged, networked grab, carry and throw already exists as
+  a sample, in Photon's Quantum Friendslop (COMPARISON.md section 2). There one player at a
+  time holds a prop. So what can remain is narrower again: **several players holding one
+  object**, with stated limits and tests. That was not found, in one search.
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
+- Why these three: in the first run they were the rows where I found no existing offer, and
+  each follows from sourced problems. That no longer holds as written: for every one of them an
+  existing offer covers most of it, and what is left is a narrow remainder (a published
+  measurement; an awake stack under rounded states; several holders of one object). D-001 says
+  so.
+- Evidence: COMPARISON.md section 3; PROBLEMS.md P02, P03, P04, P06, P14, P16, P17.
+- What would make us change it: the kill tests in BC-32; a proper search at the start of the lab
+  work; developers' answers that do not mention carrying or corrections at all.
+- Approved by user: yes, 2026-12-02. Accepted as written; only the label "Decision (proposed)"
+  became "Decision". The numbers marked [PROPOSED] stay proposals: Phase 1 fixes them before
+  any test runs (D-005).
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
+- Approved by user: yes, 2026-12-01. The answers were given at the start of the Phase 0 session,
+  and the user confirmed this written record the same day ("D-003 confirmed", fix-run request).
+  Accepted as written again on 2026-12-02.
+
+### D-004: Extend the math bans in the core lint list
+- Phase: 0 (takes effect in Phase 2, when the core crates are created)
+- Decision: in the core crates, ban for both `f32` and `f64` all 33 methods that Rust documents
+  with unspecified precision, and also `min`, `max`, `clamp` and `mul_add`. Their replacements
+  live in the deterministic math module.
+  **Changed by the user on 2026-12-02:** four of the 33 (`gamma`, `ln_gamma`, `erf`, `erfc`)
+  are deferred to Phase 2, when the pinned toolchain exists. The list to apply now has 66
+  entries, 33 for each type: 29 of those 33 methods, plus `min`, `max`, `clamp` and `mul_add`.
+  (Two different 33s: 33 methods carry Rust's note, and 29 + 4 is also 33.)
+- Options considered: keep the current list (12 methods for `f32`, 6 for `f64`); ban only the
+  methods likely to be used; ban them all.
+- Why: any of the 33 can give a different last bit on another platform or Rust version.
+  `min`, `max` and `clamp` may return either `+0.0` or `-0.0` when both are candidates, and a
+  solver clamps at zero constantly. `mul_add` is exactly rounded but gives a different result
+  from a separate multiply and add, so the core must use one form only. Several of the missing
+  ones (`hypot`, `to_radians`, `powi`, `min`, `max`) are easy to reach for.
+- Evidence: Rust's `f32` page, read in full during the review of run 03 (33 methods carry the
+  note; the zero rule is stated for `min`, `max` and `clamp`; `sqrt` and `mul_add` are
+  guaranteed exactly rounded). `tools/gate/core-clippy.toml` as locked bans 12 and 6.
+- What is not known. Nothing was compiled: Rust is not installed on this PC. Clippy's
+  documentation says a listed path that does not exist is an error unless the entry sets
+  `allow-invalid`. Four of the 33 (`gamma`, `ln_gamma`, `erf`, `erfc`) are unstable-only today,
+  so the first proposed text set that flag on those entries. On 2026-12-02 the user took those
+  entries out of the list until Phase 2 (next point). Whether Clippy accepts the 66 entries,
+  and whether it takes the deferred ones with or without the flag, must be tested in Phase 2
+  with the pinned toolchain (gate G2.4).
+- What the user accepted, what I added and what I got wrong. The list accepted on 2026-12-01
+  is the one proposed in the first run's notes: all 33 for both types, plus `min`, `max`,
+  `clamp` and `mul_add` for both types. The `allow-invalid` field on the entries for the four
+  unstable-only names was my addition in the fix run and was not part of that proposal. On
+  2026-12-02 the user decided in two steps:
+  1. "The allow-invalid fields stay out until Phase 2." Claude Code read this as: every entry
+     stays and only the field goes. It wrote a text with 74 entries (commit 0f30684) and asked
+     whether that reading was right.
+  2. The reading was wrong. The user's answer: "Remove the 8 entries (gamma, ln_gamma, erf,
+     erfc for f32 and f64) from the patch and from the BC-35 text: the list becomes 66
+     entries." They are "deferred to Phase 2, when the pinned toolchain exists".
+  The text to apply therefore has 66 entries and no `allow-invalid` field.
+- What the deferral leaves to do (Claude Code's reading, not confirmed by the user):
+  - Phase 2 tests the 8 deferred entries with the pinned toolchain and brings the result to
+    the user. Adding them is one more change to this locked file. No roadmap item and no
+    prompt says so yet. STATUS.md carries it under "Before Phase 2".
+  - INFERENCE, not tested: while the pinned toolchain is a stable release, the four methods
+    cannot be called at all, because stable Rust refuses to compile a call to an unstable
+    method. Then no ban is missing in practice. A gap opens if the pin is a nightly build, or
+    when Rust makes one of the four stable and the pin moves to that version.
+- Status: **accepted, not applied.** The user said on 2026-12-02 not to apply it now. The file
+  is locked and Claude Code did not touch it. The exact change is in
+  `docs/phases/phase-00/P00-locked-files.patch` (second version, 66 entries), and
+  `docs/research/BRIEF_CHANGES.md` (BC-35) shows the same text. The user applies it through
+  the unlock steps and then locks again. It has to be in place before the Phase 2 build run,
+  which copies this file into every core crate.
+- What would make us change it: Phase 2 finds that Clippy rejects an entry; or the solver needs
+  one of these methods and no deterministic replacement can be written.
+- Approved by user: yes. The list on 2026-12-01 ("Accept the clippy ban list"). On 2026-12-02:
+  "lint list accepted. Do NOT apply it now; the allow-invalid fields stay out until Phase 2."
+  Later the same day: the 8 entries for the four unstable-only names are removed and deferred
+  to Phase 2 (quoted above).
+
+### D-005: Roadmap and brief changes from Phase 0: kill tests first (accepted), early lab (on hold)
+- Phase: 0
+- Decision (the user's, as of 2026-12-02):
+  - **BC-32 accepted, placed inside Phase 2** as gate item G2.7. Before this engine has any
+    physics code, run the disproof tests for D-002 candidates 2 and 3 on outside engines in
+    `tools/comparison`.
+  - **BC-33 on hold** until the BC-32 results and the first developer answers are in. (Before
+    2026-12-02 it was on hold until findings F1 to F3 of the run 03 review were fixed. They
+    were fixed, and the lab's neighbors were corrected once more after the fix run's own
+    second review: COMPARISON.md section 5a; D-002 item 1. That last round of corrections has
+    not been reviewed by anyone.)
+  - **BC-34 not decided.** The user will post the five developer questions. Point 4 of D-001
+    still asks for the answers to be recorded before Phase 1 is approved; BC-34 would make
+    that a gate item in the roadmap.
+  - **BC-01 to BC-04 accepted**, on the condition that Claude Code had read them in full. It
+    had, on 2026-12-02. What was read, and what the reading turned up, is in BRIEF_CHANGES.md
+    section 9. Not applied: BRIEF.md is locked, and the exact wording for the brief is not
+    written yet. It goes in a second patch at the start of Phase 1 (D-007).
+  - **BC-35 accepted** (it is the text for D-004). It reaches the locked file only through the
+    unlock steps that the user runs.
+  - BC-05 to BC-31: not decided.
+  - BC-36 (the resume line in the brief): proposed. Its wording goes in the same second patch
+    (D-007). The user approves it, or not, when that patch is written.
+- Options considered: leave the roadmap as it is (first comparison in phase 14); BC-32 only;
+  BC-32 and BC-33 together.
+- Why: the kill tests need only other engines, cost days, and can remove two of the three
+  candidates before any work is spent building toward them. The lab's novelty changed in the
+  fix run (it is now a combination of existing parts), so its place in the roadmap deserves a
+  separate decision with the corrected facts.
+- Evidence: `docs/research/BRIEF_CHANGES.md` BC-32 to BC-34; D-002.
+- Status: **nothing is applied.** `docs/ROADMAP.md`, `docs/BRIEF.md` and
+  `tools/gate/core-clippy.toml` are locked and Claude Code did not touch them. The exact
+  changes for G2.7 and BC-35 are in `docs/phases/phase-00/P00-locked-files.patch`, written for
+  the user to apply. BC-32 offered two places for the new item; the user chose Phase 2. The
+  line the patch adds after G2.6 is:
+  ``- [G2.7] In `tools/comparison`, run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt. Record pass or fail with numbers in DECISIONS.md. A pass by an outside engine removes that differentiator.``
+  (Before 2026-12-02 this entry printed the line without the backticks around the folder name.
+  The patch has BC-32's wording, with them, like the other paths in the roadmap.)
+  Two things follow from G2.7:
+  1. The numbers in D-002 tests 2 and 3 are still [PROPOSED]. Phase 1 must fix them before G2.7
+     runs, or the tests could be tuned after seeing results.
+  2. Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet.
+- What would make us change it: the developer answers show no interest in carrying or in
+  corrections at all (then the two tests measure something nobody asked for); or Phase 1 cannot
+  define the tests precisely enough to be fair to outside engines.
+- Approved by user: yes. BC-32 on 2026-12-01. Its place inside Phase 2, BC-01 to BC-04 and
+  BC-35 on 2026-12-02. BC-33: on hold. BC-34: not decided.
+
+### D-006: The user's priorities
+- Phase: 0
+- Decision: the user set these priorities on 2026-12-02, in this order.
+  1. **Developer adoption.** Usable and fully functional for big indie co-op games, Unity
+     first.
+  2. **The engine must be written from scratch.**
+  3. **The user's resume is not a goal.** Plans are not made around the user's hours.
+- Options considered: none. This is the user's statement, recorded as given.
+- Why: the user's choice.
+- What it changes, and what it leaves alone:
+  - BRIEF.md section 1 still says "[REQ] It is a resume project." The brief is locked, so the
+    change is proposed as BC-36 in BRIEF_CHANGES.md. Until the user applies it, the brief and
+    this decision disagree on that line, and this decision is the later statement.
+  - D-001 gives "a resume project" as a reason to continue in three places. See the notes at
+    its approval.
+  - STATUS.md no longer describes the way forward as "a learning and resume engine", and
+    `docs/CHAT_HANDOFF.md` no longer calls the project a resume project.
+  - "Plans are not made around hours" was already the rule: D-003 says phases are scoped by
+    their gates.
+  - Left alone: the requirement that the user can explain every part (CLAUDE.md, and the
+    second half of the same line in the brief). Confirmed by the user later on 2026-12-02:
+    "The requirement that I can explain every part stays."
+- What the user should see next to these priorities (Claude Code's reading, not confirmed):
+  - Priority 1 is the goal for which D-001's verdict is NOT SHOWN. Nothing gathered in Phase 0
+    supports it yet. The first evidence that can bear on it is the kill tests (G2.7) and the
+    developer answers.
+  - Priorities 1 and 2 can pull apart. D-001 names building on an existing engine as the
+    fastest way to help developers, and priority 2 rules that out. The user settles this after
+    the BC-32 results (Path A or Path B, D-001). Until then priority 2 stands as a requirement.
+  - "Big" and "fully functional" have no number or test attached yet. BRIEF section 3 counts a
+    problem as solved only when a named test shows it. Phase 1 has to turn both words into
+    testable statements, or ask.
+- Evidence: the user's request for this run, 2026-12-02.
+- What would make us change it: the user.
+- Approved by user: yes, 2026-12-02 (the user's own statement).
+
+### D-007: Small decisions that close Phase 0
+- Phase: 0
+- Decision (the user's, 2026-12-02):
+  - `docs/research/check_formulas.py` stays where it is. BRIEF section 12 lists only documents
+    under `docs/research/`; the user keeps the script there anyway.
+  - Unity 6000.6.3f1 is not installed now.
+  - Later, not in Phase 0: LEGO Voyagers as a numbered problem (P25); a proper assessment of
+    Klotho; a proper assessment of Photon's Quantum Friendslop sample. STATUS.md lists them.
+  - README.md is left as it is. (Point 5 of D-001 says to keep it saying "learning and
+    research engine". It has never said that, and it is not changed to say it.)
+  - The exact brief wording for BC-01 to BC-04 and BC-36 goes in a second patch at the start
+    of Phase 1.
+  - The requirement that the user can explain every part stays (see D-006).
+- Options considered: move or delete the script; install the newer Unity now; do the three
+  items in Phase 0; add "learning and research engine" to the README; write the second patch
+  now.
+- Why: the user's choice.
+- What follows:
+  - The Phase 1 docs run has the second patch as its first piece of work. Prompt 1 in
+    `docs/prompts/PROMPTS.md` has no step for it; STATUS.md carries it as an open item. Until
+    the user applies that patch, BRIEF.md still has the text that BC-01 to BC-04 replace, and
+    still says "It is a resume project".
+  - The phase 5 backend spike (G5.3) on Unity 6000.3 alone will most likely end in "registers
+    but cannot be selected" (COMPARISON.md section 4; INFERENCE). BC-21, which would add the
+    newer version to that gate item, is not decided. The question comes back before Phase 5.
+  - Until the three later items are done, the comparison keeps the gaps that COMPARISON.md
+    section 6 lists for Quantum and Klotho.
+- Evidence: questions 8 to 10 of the fix run's notes (commit 5ca752f; the same notes are
+  section 8 of `docs/phases/phase-00/P00-run-04-REPORT.md`). For the last three points:
+  questions 2 and 3 of the Phase 0 notes as committed in 0f30684, and the user's answers to
+  them the same day.
+- What would make us change it: Phase 5 coming up (for Unity); the user asking for the three
+  items.
+- Approved by user: yes, 2026-12-02.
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
diff --git a/docs/ROADMAP.md b/docs/ROADMAP.md
index 575ca41..468f37b 100644
--- a/docs/ROADMAP.md
+++ b/docs/ROADMAP.md
@@ -57,6 +57,7 @@ Goal: an empty project where cheating is already visible.
 - [G2.4] Each core crate has the required clippy.toml and forbids unsafe code; a HashMap added in a throwaway copy fails lint.
 - [G2.5] CI runs format, lint and tests on Windows, Linux and macOS and builds wasm32, or says what is unavailable.
 - [G2.6] `acceptance/Cargo.toml` already lists every core crate and phys_ffi as dev-dependencies.
+- [G2.7] In `tools/comparison`, run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt. Record pass or fail with numbers in DECISIONS.md. A pass by an outside engine removes that differentiator.
 
 ## Phase 3 — Math, mass properties, bodies, integration, state
 Goal: single bodies move correctly and identically everywhere.
diff --git a/docs/STATUS.md b/docs/STATUS.md
index 37ab0f4..0f45daf 100644
--- a/docs/STATUS.md
+++ b/docs/STATUS.md
@@ -1,7 +1,100 @@
 # Status
 
 - Current phase: 0
-- Next run type: docs
+- Last run: Phase 0 docs run of 2026-12-02, in two steps. Step 1 recorded your decisions and
+  wrote the patch for the locked files (commit 0f30684). Step 2 applied your answers to its
+  three questions: the lint list went from 74 entries to 66, and the patch was made again.
+  Before it: the fix run of 2026-12-01 (evening) for
+  `docs/phases/phase-00/P00-run-03-REVIEW.md`.
+- Next run type: none planned. Phase 0 waits for your approval. After that: the Phase 1 docs
+  run, which starts with the second patch (see "Open for the start of Phase 1").
 - Approved phases: none
-- Waiting on: the user to finish setup and paste Prompt 0
+- **Your priorities** (D-006, set on 2026-12-02), in this order:
+  1. Developer adoption: usable and fully functional for big indie co-op games, Unity first.
+  2. The engine must be written from scratch.
+  3. Your resume is not a goal. Plans are not made around your hours.
+- **Where the project stands on them:**
+  - As a product that studios would adopt, the case is **NOT SHOWN** (D-001). It stays that
+    until the kill tests have run (gate G2.7, in Phase 2). This is priority 1, and nothing
+    gathered in Phase 0 supports it yet.
+  - "From scratch" is a requirement. Claude Code does not drop it on its own.
+  - **Path A** (own engine) or **Path B** (build on Box3D or Rapier): you decide after the
+    BC-32 results. Until then the work follows Path A. Note the order: Phase 1 specifies an
+    own engine before those results exist.
+- Decided by you. Each is in `docs/DECISIONS.md` with "Approved by user: yes":
+  - D-001: CHANGE, accepted as written (2026-12-02).
+  - D-002: the three candidate differentiators, accepted as written (2026-12-02). Their
+    numbers are still [PROPOSED].
+  - D-003: machine, Unity 6000.3, platforms (2026-12-01, and again 2026-12-02).
+  - D-004: the extended lint list (BC-35), with 66 entries. Not to be applied now. The 8
+    entries for `gamma`, `ln_gamma`, `erf` and `erfc` are deferred to Phase 2, when the pinned
+    toolchain exists.
+  - D-005: BC-32 accepted and placed inside Phase 2 as G2.7. BC-33 on hold until the BC-32
+    results and the first developer answers. BC-34 not decided. BC-01 to BC-04 accepted; I
+    read them in full first (BRIEF_CHANGES.md section 9).
+  - D-006: the priorities above. The requirement that you can explain every part stays.
+  - D-007: `docs/research/check_formulas.py` stays where it is. Unity 6000.6.3f1: not now.
+    README.md is left as it is. The brief wording for BC-01 to BC-04 and BC-36 goes in a
+    second patch at the start of Phase 1.
+- **Not applied.** These files are locked and I did not touch them:
+  - `docs/ROADMAP.md` (the G2.7 line) and `tools/gate/core-clippy.toml` (the lint list, from
+    18 entries to 66): the exact change is `docs/phases/phase-00/P00-locked-files.patch`. Its
+    first lines say how to apply it and what was checked. This is its second version. If you
+    saved a copy of the first one (74 entries, commit 0f30684), do not apply that copy.
+    NOT TESTED: whether Clippy accepts the list (no Rust on this PC).
+  - `docs/BRIEF.md`: BC-01 to BC-04 are accepted, and their exact wording for the brief is
+    not written yet. The brief also still says "It is a resume project" (BC-36, proposed).
+    Both wait for the second patch.
+- **Open for the start of Phase 1: the second patch.** It will hold the exact brief wording
+  for BC-01 to BC-04 and BC-36 (your decision of 2026-12-02). It is not written yet.
+  - What each item still needs is in `docs/research/BRIEF_CHANGES.md`, section 9.
+  - Prompt 1 in `docs/prompts/PROMPTS.md` has no step for it. Name it when you start the
+    Phase 1 run, or point to this line.
+  - You apply it the same way as the first patch, and the lock code changes again.
+- Waiting on: you.
+  1. Make a new report with your outside copy of the gate (type `docs`), then have it
+     reviewed or approve it yourself. The gate's DIFF file leaves out `docs/phases/`, so
+     attach the patch file yourself if the reviewer should see it. Make the report before you
+     apply the patch, or after you have locked again: in between, the gate is RED.
+  2. Read the patch file, apply it and lock again. The steps are in its first lines. One thing
+     to know first: unlocking `core-clippy.toml` does not let Claude Code edit it, because the
+     guard blocks everything under `tools/gate/`. Applying the patch by hand needs no unlock.
+     The roadmap line should be in before the Phase 1 run, the lint list before the Phase 2
+     build run.
+  3. Post the five developer questions at the end of `docs/DECISIONS.md` and bring back the
+     answers, or the fact that nobody answered.
+  4. Gate item E10: your run 04 report says "skipped" for explaining the phase's main idea.
+     The plain-language part of NOTES.md is written for that.
+  5. Approve Phase 0 (lock, commit, tag: `docs/prompts/PROMPTS.md`, Part 2), or say what is
+     missing.
+- **Unreviewed text.** Two layers, and no independent review has looked at either:
+  - The fix run of 2026-12-01 ended with a second review that found 15 things. I corrected
+    them after checking each against its source. Those corrections are marked "(second
+    review)" in the documents.
+  - Everything written on 2026-12-02, in both steps: the approval lines and notes in D-001 to
+    D-005, the new D-006 and D-007, the changes in BRIEF_CHANGES.md (with the 66-entry lint
+    text), both versions of the patch file, this file and NOTES.md.
+  The full list is in NOTES.md.
+- Later (your list of 2026-12-02; not part of Phase 0):
+  - P25: LEGO Voyagers as a numbered problem in PROBLEMS.md.
+  - A proper assessment of Klotho (only its README was read).
+  - A proper assessment of Photon's Quantum Friendslop sample (run it; read the remaining
+    Quantum pages).
+- Still open in `docs/research/BRIEF_CHANGES.md`: BC-05 to BC-31, BC-33 (on hold) and BC-34.
+  BC-36 is proposed and waits for the second patch.
 - Open BLOCKED items: none
+- Before Phase 1 is approved: fix the numbers in D-002 tests 2 and 3. They are still
+  [PROPOSED], and the kill tests (G2.7) must not be tuned after seeing results.
+- Before Phase 2:
+  - Install Rust on this PC (`rustc` and `cargo` were not found on 2026-12-02).
+  - Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet.
+  - **The 8 deferred lint entries** (`gamma`, `ln_gamma`, `erf`, `erfc`, for `f32` and `f64`).
+    Once the toolchain is pinned, test whether Clippy takes them, with or without
+    `allow-invalid`, and bring the result to you. Adding them is one more change to the
+    locked lint file. No roadmap item and no prompt says this, so it lives here (D-004).
+- Before Phase 5: Unity 6000.6.3f1 is not installed, by your decision (D-007). On 6000.3 alone
+  the backend spike will most likely end in "registers but cannot be selected"
+  (BRIEF_CHANGES.md BC-21, not decided). The question comes back then.
+- Evidence that is not in the project: the first run's saved page copies and its reviewer's
+  full report are in Windows temp folders (paths in the run 03 review). Copy them somewhere
+  safe if you want to keep them.
diff --git a/docs/research/BRIEF_CHANGES.md b/docs/research/BRIEF_CHANGES.md
new file mode 100644
index 0000000..834d08d
--- /dev/null
+++ b/docs/research/BRIEF_CHANGES.md
@@ -0,0 +1,470 @@
+# Proposed changes to BRIEF.md and ROADMAP.md
+
+Phase 0, 2026-12-01. Both files are locked. Nothing here has been applied. Each item says what is
+wrong or missing, the evidence, and the exact change I propose. You decide.
+
+**Status after the user's decisions of 2026-12-02** (recorded in `docs/DECISIONS.md`, D-004 and
+D-005):
+- BC-01 to BC-04: **accepted.** Not applied: BRIEF.md is locked. Their exact wording for the
+  brief is not written yet. Section 9 says what is missing for each. The wording goes in a
+  second patch at the start of Phase 1 (the user, 2026-12-02).
+- BC-32: **accepted**, placed inside Phase 2 as G2.7. Not applied: ROADMAP.md is locked. The
+  exact change is in `docs/phases/phase-00/P00-locked-files.patch`.
+- BC-33: **on hold** by the user until the BC-32 results and the first developer answers are
+  in. Read the note under BC-33 first: the lab is no longer "the one differentiator that
+  survives".
+- BC-34: **not decided.** The user will post the five questions.
+- BC-35 (section 8): **accepted**, with 66 entries. The 8 entries for `gamma`, `ln_gamma`,
+  `erf` and `erfc` are deferred to Phase 2, when the pinned toolchain exists. Not applied: the
+  file is locked. The exact change is in the same patch file, for the user to apply.
+- BC-36 (new, section 9): the brief still calls the project a resume project, and the user's
+  priorities say that is not a goal. **Proposed.** On 2026-12-02 the user sent its wording to
+  the same second patch as BC-01 to BC-04 and confirmed that "I must be able to explain every
+  part" stays a requirement. Not applied.
+- BC-05 to BC-31: not decided.
+- Wording corrected in the fix run of 2026-12-01: BC-01, BC-02, BC-07 and item 1 of section 6.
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
+  bug note and add: "a staff post of 2026-09-15 says the load-order problem is fixed in
+  6000.6.3f1 and the 6000.7 betas, and that 6000.3 is in the works". (Corrected in the fix run:
+  the first version gave 2026-09-17, the date the post was edited. The fix run also first
+  called the link between that post and the selection bug an inference; after its second
+  review I read the post it replies to, and the link is direct. COMPARISON.md section 4.)
+
+### BC-02. Section 8 and section 5.4: meeting the performance target is not enough for rollback
+- The brief's target is 1,000 awake bodies within 8 ms per tick. Rollback re-plays several ticks
+  inside one frame. At 8 ms per tick, even 5 ticks back cost 48 ms; a frame is 16.7 ms (R11).
+- Corrected in the fix run: the first version called this a contradiction in the brief. It is
+  not one. 8 ms is a ceiling, and an engine may be faster. The exact statement is: an engine
+  that only just meets the target can roll back at most one tick of a scene of 1,000 awake
+  bodies (2 x 8 = 16 ms of a 16.7 ms frame, before save and restore), so the brief needs a
+  second target if it wants rollback to be testable.
+- This item stays in section 2 so that the numbering of the first run stays readable. By the
+  priority scale at the top it is now a B item (something is missing), not an A item (wrong or
+  contradictory).
+- Change: keep the 8 ms target for host-authoritative scenes and add a second, separate target
+  for rollback, for example: "[PROPOSED] a two-player carry scene with 200 awake bodies steps in
+  0.5 ms or less, so that 10 re-played ticks and the new one take 5.5 ms plus save and restore".
+  (Wording corrected after the fix run's second review: 5.5 ms is 11 ticks.) Also state in
+  section 5.4 that rollback is for small active scenes.
+- Where those numbers come from: 0.5 ms follows from wanting 10 ticks back inside about a third
+  of a frame. "200 awake bodies" is my guess at one busy co-op room; it has no source. It works
+  out to 2.5 µs per body, three times stricter than the main target's 8 µs per body. Phase 1
+  should replace both with numbers taken from the phase 8 prototypes.
+
+### BC-03. Section 4: the list of what already exists is missing six things
+- Evidence in COMPARISON.md: Rapier ships C bindings with a C# example (their README says the
+  API reference covers snapshots; Rapier's own snapshot support is documented separately);
+  box3d-unity
+  is at 0.8.4 with replay and a collision debugger; three forks or ports add rollback snapshots
+  to Box3D; Photon Fusion networks Unity's own physics three ways; Quantum 3.1 added synced
+  ragdolls; Havok for Unity is being withdrawn.
+- Added after the fix run's second review: Quantum also ships a sample game of this genre
+  ("Quantum Friendslop"), and Klotho is an open-source rollback framework with its own physics
+  for Unity. Both belong in the brief's list if it is updated.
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
+  (For a box that starts from rest, `b / c > tan(theta)` covers both, because it only starts to
+  slide when `tan(theta) > mu_s >= mu_k`; it is stricter than necessary. A box that is pushed
+  can slide while `tan(theta) < mu_k`, and then `b / c > tan(theta)` is not enough: check
+  `mu_k < b / c` directly. Corrected in the fix run.) State which coefficient applies when, and
+  the speed below which the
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
+- Decided by the user on 2026-12-02: inside Phase 2, as G2.7.
+
+### BC-33. ROADMAP: bring a first network lab forward
+- The lab is the one differentiator that survives the desk check, and it is engine-agnostic.
+  Today it arrives in phase 14 of 18.
+- **Corrected in the fix run: the sentence above is no longer true.** D-002 now rates the lab
+  "weakened". Every part of it exists in public: a real 3D engine in a carry demo under
+  simulated latency, jitter and loss (Lightyear); automated checks that read correction sizes
+  under simulated latency (the Colyseus playground); many engines on shared scenes with
+  physical checks (Physics Arena). What was not found is anyone publishing the measurements.
+  A minimal lab would therefore be a smaller and less novel piece of work than this item
+  assumed, and part of it could be learned from those projects. Whether that makes it more
+  worth doing early or less is the decision this item asks for.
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
+1. Performance target and rollback support (BC-02). Corrected in the fix run: not a
+   contradiction, but a gap. The target alone does not make rollback possible. (Left in this
+   list so the numbering of the first run stays readable.)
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
+
+## 8. Accepted change to a locked config file
+
+### BC-35. `tools/gate/core-clippy.toml`: the exact text (accepted, not applied)
+- The user accepted the extended ban list on 2026-12-01 (DECISIONS.md D-004). The file is
+  locked, so Claude Code did not edit it. To apply: use the patch file
+  `docs/phases/phase-00/P00-locked-files.patch` (its first lines say how), then lock again and
+  write down the new lock code. (The first version of this item said "or unlock it for one
+  run". That does not work for this file: the guard blocks Claude Code's file tools on
+  everything under `tools/gate/`, whether or not the file is in the lock.)
+- Decided by the user on 2026-12-02, in two steps:
+  1. "The allow-invalid fields stay out until Phase 2." Claude Code read this as "keep every
+     entry and drop only the field", wrote a text with 74 entries (commit 0f30684) and asked
+     whether that reading was right.
+  2. It was not. The user's answer: remove the entries for `gamma`, `ln_gamma`, `erf` and
+     `erfc`, for both `f32` and `f64`. Those 8 entries are **deferred to Phase 2, when the
+     pinned toolchain exists.** The list becomes 66 entries.
+  The text below has 66 entries. It is the same text the patch file produces (checked by
+  script; `docs/phases/phase-00/NOTES.md`, "Evidence").
+- What changes: the `disallowed-types` block is unchanged. The `disallowed-methods` block grows
+  from 18 entries to 66: 33 for `f32` and the same 33 for `f64`. Each 33 is made of:
+  - 29 of the 33 methods Rust documents with unspecified precision (the other 4 are the
+    deferred ones);
+  - `min`, `max`, `clamp` and `mul_add`.
+  The number 33 appears twice by coincidence: 33 methods carry Rust's note, and 29 + 4 is
+  also 33.
+- Deferred to Phase 2: `gamma`, `ln_gamma`, `erf` and `erfc`, for both types (8 entries).
+  - Why they wait: the four exist only in unstable Rust today. Clippy's documentation says a
+    listed path that does not exist is an error unless the entry sets `allow-invalid = true`.
+    Whether the pinned Clippy takes these names, with or without that field, can be tested
+    only when the pinned toolchain exists.
+    https://doc.rust-lang.org/clippy/lint_configuration.html#disallowed-methods
+  - What Phase 2 has to do: test the 8 entries with the pinned toolchain and bring the result
+    to the user. Adding them is one more change to this locked file, so it needs the user.
+    Nothing in the roadmap or in Prompt 2 says this yet. STATUS.md carries it under "Before
+    Phase 2".
+  - What is unprotected until then. INFERENCE, not tested: nothing, as long as the pinned
+    toolchain is a stable release, because stable Rust refuses to compile a call to an
+    unstable method. A gap opens if the pin is a nightly build, or when Rust makes one of the
+    four stable and the pin moves to that version. The entries must be in before either.
+- NOT TESTED. Rust is not installed on this PC, so nothing was compiled. To check in Phase 2
+  with the pinned toolchain (gate G2.4):
+  1. That Clippy accepts the 66 entries below.
+  2. The 8 deferred entries, as described above.
+  3. That a call such as `a.min(b)` on an `f32` is really reported, including when the method is
+     passed as a value (for example to `fold`).
+- The core will need its own `min`, `max` and `clamp` with one fixed rule for zeros. They must be
+  written with comparisons, not by calling the banned methods.
+
+```toml
+# Copy this file, unchanged, to every core crate as clippy.toml.
+# The gate fails if a copy is missing or different.
+disallowed-types = [
+  { path = "std::collections::HashMap", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "std::collections::HashSet", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "std::time::Instant", reason = "simulation must not read the clock" },
+  { path = "std::time::SystemTime", reason = "simulation must not read the clock" },
+]
+disallowed-methods = [
+  { path = "f32::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::hypot", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+  { path = "f64::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::hypot", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+]
+```
+
+## 9. After the user's decisions of 2026-12-02
+
+### Accepted brief changes: what is still missing before they can be applied
+
+The user accepted BC-01 to BC-04 on the condition that Claude Code had read them in full. It
+had. Read in full on 2026-12-02, in the session that recorded the decisions: this whole file;
+all of BRIEF.md; COMPARISON.md (cited by BC-01 and BC-03); RESEARCH.md section 11 (cited by
+BC-02); DECISIONS.md D-001 (cited by BC-04). The web sources behind those documents were not
+opened again that day.
+
+None of the four is applied, and no patch was written for them: the user asked for a patch for
+BC-35 and G2.7. Before they can be applied, each needs exact wording for the brief.
+
+**Decided by the user on 2026-12-02:** the brief wording for BC-01 to BC-04 and BC-36 goes in a
+second patch at the start of Phase 1. The table below is the list of what that patch still has
+to settle.
+
+| Item | Exact brief text exists? | What reading it in full turned up |
+|---|---|---|
+| BC-01 | Yes: a phrase to replace and a sentence to add | Replaced word for word, the brief's "Not proven:" would introduce a project that does run. The lead-in needs a new word |
+| BC-02 | Partly: one sentence, offered "for example", with two placeholder numbers | Its last sentence asks Phase 1 to take the numbers from the phase 8 prototypes. Phase 1 comes first, so the numbers stay [PROPOSED] until phase 8. The item itself says it is now priority B, not A |
+| BC-03 | No: a list of eight things, without bullet text or links | Two phrases are looser than the corrected facts in COMPARISON.md. "box3d-unity is at 0.8.4": the newest tag is v0.8.4, its README says 0.8.x, and it has no releases. "Havok for Unity is being withdrawn": it is dropped from Unity's plans from 6.3 on, it is a package for ECS projects, and the Havok backend for GameObject projects is off the roadmap. The brief text should take its wording and links from COMPARISON.md sections 2 and 4 |
+| BC-04 | No: it points to DECISIONS.md D-001, point 2 of "What changes if you accept" | That position sentence was accepted with D-001. Path A or Path B is decided after the BC-32 results (D-001), so this part of the brief may change again then |
+
+### BC-36. Section 1: the resume goal and the order of priorities (new; proposed, not applied)
+- What is wrong: section 1 of the brief has "[REQ] It is a resume project. I must be able to
+  explain how every part works." On 2026-12-02 the user set priorities (DECISIONS.md D-006):
+  developer adoption first, written from scratch second, and "my resume is not a goal".
+- Why this is a proposal: the user asked for the priorities to be recorded in DECISIONS.md and
+  STATUS.md. The brief was not named, and it is locked.
+- Change, exact text. Replace that line with:
+  `- [REQ] I must be able to explain how every part works.`
+  And add one line directly under the heading `## 1. Goals`, followed by an empty line:
+  `Priorities when goals compete (DECISIONS.md D-006): first, developer adoption (usable and fully functional for big indie co-op games, Unity first); second, written from scratch.`
+- Why the second half of the old line stays: CLAUDE.md states it on its own ("The user must be
+  able to explain every part of it"), and the user confirmed it on 2026-12-02: "The
+  requirement that I can explain every part stays."
+- Where it goes: into the second patch at the start of Phase 1, with BC-01 to BC-04 (the user,
+  2026-12-02). The user did not say "accepted" for this item in so many words. The patch is
+  where the user sees the exact text and approves it or not.
+- `docs/CHAT_HANDOFF.md` had the same clause ("It is also a resume project, so ..."). That file
+  is not locked. It was changed on 2026-12-02.
diff --git a/docs/research/COMPARISON.md b/docs/research/COMPARISON.md
new file mode 100644
index 0000000..89756db
--- /dev/null
+++ b/docs/research/COMPARISON.md
@@ -0,0 +1,566 @@
+# Comparison: planned features against what exists
+
+Phase 0, 2026-12-01. Every source was opened in this run unless a line says otherwise.
+**VERIFIED** = I read it on the linked page today. **INFERENCE** = my conclusion.
+**UNVERIFIED** = not opened or not confirmed. **NOT FOUND** = searched, found nothing; that does
+not prove absence. Star counts and dates come from the GitHub API on 2026-12-01. Nothing here was
+benchmarked by me; every speed number is the vendor's or author's own.
+
+**Corrected in the Phase 0 fix run (2026-12-01, evening)**, after the review in
+`docs/phases/phase-00/P00-run-03-REVIEW.md`: sections 1 (item 3), 2 (box3d-unity, unified-box3d,
+Rapier C bindings, Photon Quantum, Physics Arena, Klotho), 3 (two rows), 4 (dates), 5 and 5a.
+Every page named in those corrections was read in full, top to bottom, with no keyword filter.
+In the first run "VERIFIED" often meant only that a matching sentence was found in a downloaded
+copy. That is enough for a quote and not enough to describe a whole project, which is how the
+two errors corrected in section 5a happened.
+
+**Corrected again after the fix run's own second review** (same evening; its findings are in
+`docs/phases/phase-00/NOTES.md`). The second reviewer found that the fix run still described
+three neighbors of the lab as further away than they are, and missed a Photon sample game of
+exactly this project's genre. I checked each point against the source before changing the text.
+Places changed after that review are marked "(second review)". **Those places have not been
+reviewed by anyone.**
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
+   and packet loss. NOT FOUND after ten searches aimed at it (two in the first run, eight in
+   the fix run; search log in PROBLEMS.md) and after reading the closest results in full.
+   **Close neighbors exist, and they are closer than the first version of this file said**
+   (section 5a; second review):
+   - an open-source netcode playground with latency controls, whose automated checks read and
+     print correction sizes under simulated latency, for toy simulations;
+   - an open networking library whose examples, among them a carry demo on a real 3D physics
+     engine, run under simulated latency, jitter and loss by default (Lightyear);
+   - a harness that runs 11 engines on shared scenes and judges physical behavior as well as
+     speed, with no network;
+   - one more cross-engine speed benchmark, a benchmark of netcode libraries, and an older open
+     netcode workbench in 2D.
+   What none of them does is **publish** repeatable correction measurements for a physics
+   engine under bad network conditions. Every part of the idea exists; the published
+   measurement was not found.
+4. **The Unity backend API is real but not ready on the user's Unity version** (section 4).
+5. **Photon ships a playable sample game of exactly this genre** (second review): "Quantum
+   Friendslop", a physics-heavy co-op game for up to 6 players with grab, carry and throw,
+   draggable ragdolls and jointed props, downloadable as a Unity project (section 2).
+
+## 2. Engines and packages
+
+| Name | License | Language | Maturity (VERIFIED) | Unity | Unreal |
+|---|---|---|---|---|---|
+| Rapier | Apache-2.0 | Rust | v0.36.1 (2026-10-04); since 2020; 6.2k stars | C bindings with a C# example; no package found | Same C bindings; no plugin found |
+| Box3D | MIT | C17 | v0.1.0 (2026-06-30); author calls it "alpha software"; 6.8k stars | box3d-unity, Anvil (Asset Store) | Author's own game uses it inside Unreal; no public plugin found |
+| box3d-unity | MIT | C# over Box3D | Latest tag v0.8.4 (GitHub API; its date 2026-11-21 is from the first run); README calls its status early and gives 0.8.x; no GitHub releases; 285 stars | Yes, this is the package | No |
+| unified-box3d | MIT | Odin port of Box3D | Created 2026-11-11; 0 stars; AI-written port, by its own disclosure | No (C API, Godot host) | No |
+| Jolt | MIT | C++ | v5.7.0 (2026-11-14); used by Horizon Forbidden West and Death Stranding 2 | Community bindings, "work-in-progress", last push 2025-09 | Community plugins (UnrealJolt, 179 stars) |
+| PhysX | BSD-3-Clause | C++ | SDK 5.9.1 tag (2026-10-27) | Built into Unity as an older version (4.1 per a third party) | Not Unreal 5's default |
+| Unity Physics (DOTS) | Unity package terms (UNVERIFIED) | C# | Manual version 1.3 opened; built-in package from 6000.5 with a new direct solver (Unity staff) | Yes, for ECS projects only; predicted networking through Netcode for Entities | No |
+| Havok for Unity | Commercial | C++ | Dropped from Unity plans from 6.3 on (Unity pricing page) | Ending | n/a |
+| Chaos | Unreal EULA (UNVERIFIED) | C++ | Unreal's default; network resimulation "still experimental" | No | Built in |
+| Photon Quantum | Commercial, free to develop, priced by concurrent users | C# | 3.1 stable (2026-11-26). A whole simulation framework, not a physics library (notes below) | Yes, Unity only | No |
+| Klotho | Apache-2.0 | C# | Created 2026-04-24; 89 stars; pushed 2026-12-01. A whole simulation framework with its own fixed-point physics. Found in the fix run; README only | Yes (Unity 2022.3 or newer; also Godot) | No |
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
+- C bindings ship in the repository, with an ABI check function and a C# interop example. The
+  README says its generated API reference covers snapshots; I did not generate or read that
+  reference, so "the C bindings document snapshots" is the README's statement, not something I
+  saw. (README read in full in the fix run.)
+  https://github.com/dimforge/rapier/blob/master/bindings/c/README.md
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
+**box3d-unity**. VERIFIED from its README (read in full in the fix run) and forum thread:
+- All nine Box3D joints, character mover, debug drawing, a collision debugger, and determinism
+  record and replay "For lockstep/rollback netcode and bug repro". Also an experimental component
+  layer that mirrors Unity's Rigidbody and Collider model, and an experimental ECS integration.
+  Ropes are not in its feature list: the only mention is a contributor credited with a rope
+  editor workflow. (The first version of this file said "ropes in the editor".)
+- Its own benchmark against Unity's PhysX: 10,000 raining spheres 1.84 ms against 6.70 ms.
+  The author's numbers, not mine. Conditions, from the README: Box3D with 16 worker threads and
+  4 sub-steps, PhysX at its defaults, both in the Unity editor, machine not stated. In the same
+  table PhysX is ahead on a grid of 930 joints (0.54 ms against 0.71 ms).
+- Its author looked at Unity's backend API and called it "unstable, with bugs" (post 15,
+  2026-08-04).
+  https://discussions.unity.com/t/box3d-for-unity-c-bindings-for-erin-cattos-new-3d-physics-engine/1730144
+- A Unity forum user wrote that there are "many Fable generated Box3D plugins for unity" (post 2
+  of the "Unity NEEDS Box3D" thread, 2026-07-08; link in section 4). One anonymous remark, but
+  it matches what I found.
+
+**Rollback snapshots on Box3D** (three separate efforts). VERIFIED:
+- unified-box3d: whole-world save and restore by copying one memory arena, a portable image
+  format, a state hash, and loading that is "safe on any bytes". Its own numbers on an
+  i7-14700KF, 1,000 stacked boxes, one worker: step 240 µs, save 58 µs, restore 60 µs. Its
+  README does not say whether the boxes were awake during the measurement (read in full in the
+  fix run). It describes itself as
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
+- These are commercial networking products with a cloud. They do not publish correction
+  measurements that others can re-run (NOT FOUND).
+
+**What Quantum's own documentation says** (added in the fix run; the Quantum 3 intro, four
+physics manual pages and the pricing page were read in full on 2026-12-01). VERIFIED:
+- What it is: a deterministic ECS framework for multiplayer games made with Unity, for up to 128
+  players. The developer writes the game's simulation as separate C# code inside Quantum's own
+  ECS, declares game state in Quantum's own definition language, and uses fixed-point numbers
+  (`FP`, `FPVector3`). Unity only shows the result. The developer writes no networking code.
+  https://doc.photonengine.com/quantum/v3/quantum-intro
+- Its server part runs on Photon's servers. Pricing is by concurrent users: free while
+  developing (20 users) and for one launched app up to 100 users; 500 users cost 125 US dollars
+  a month, 1,000 cost 250 and 2,000 cost 500. https://www.photonengine.com/quantum/pricing
+- 3D shapes for moving bodies: sphere, box, capsule, and compounds of those. No convex hull is
+  listed for moving bodies. Static colliders have their own page, which I did not read.
+  https://doc.photonengine.com/quantum/v3/manual/physics/collider-body ·
+  https://doc.photonengine.com/quantum/v3/manual/physics/shape-config
+- Joints: hinge (angle limits, a motor with a torque limit), spring, distance (the page names
+  ropes as a use), and a 3D character joint with twist and swing limits for ragdolls. Page last
+  updated 2026-11-18. https://doc.photonengine.com/quantum/v3/manual/physics/joints
+- CCD: speculative, switched on per body. Its stated limit, under "Known Limitations": one CCD
+  pass per tick, with the rest of the tick integrated without it, so tunnelling can happen with
+  very fast bodies in dense scenes. The same page calls the physics engine stateless.
+  https://doc.photonengine.com/quantum/v3/manual/physics/ccd
+- **The "Quantum Friendslop" game sample** (second review: the fix run missed it, although it is
+  listed under "Game Samples" in the menu of every Quantum page above. Overview and architecture
+  pages read in full; nothing downloaded or run). VERIFIED:
+  - A physics-heavy co-op game for up to 6 players in first person, playable in a browser and
+    downloadable as a Unity project. Overview page last updated 2026-11-20.
+  - Players grab, carry and throw props and knocked-down characters. Characters fall as
+    ragdolls that others can grab by any limb and drag. The ragdolls are simulated in Quantum
+    and in sync on all clients.
+  - Props built from joints: a door on a hinge, a rope bridge of planks on spring joints, a
+    wrecking ball on a chain. Stacked objects.
+  - How grab works there: the held body follows a point in front of the player by having its
+    velocity set each tick, with a distance joint as a leash. **Only one player can hold a
+    loose prop**; a prop someone else holds cannot be grabbed, though a carried ragdoll can be
+    taken away.
+  - Two workarounds it documents: the bridge planks get an enlarged inertia shape for
+    stability, and a system keeps all planks awake together so the bridge does not ripple as
+    single planks fall asleep.
+  https://doc.photonengine.com/quantum/v3/game-samples/friendslop/overview ·
+  https://doc.photonengine.com/quantum/v3/game-samples/friendslop/architecture
+- Not read: static colliders, the character controller, performance, settings, queries, the
+  ragdoll set-up page, the 3.1 notes, and the other game samples.
+
+What this means for the comparison (INFERENCE; reworked after the second review):
+- Quantum sells the outcome this project's position names: co-op physics that stays in sync,
+  with ragdolls, a cloud and support (my summary, not their wording). With the Friendslop
+  sample it also gives developers a working starting point for this exact genre: grab, carry,
+  throw, ragdolls and rope-like props, already networked.
+- It is a different kind of product. Adopting it means writing the game's simulation inside
+  Quantum and running through Photon's cloud. This project plans a physics library behind a C
+  interface that does no networking. A studio with a Unity game built on Rigidbody components
+  cannot drop either one in: Quantum needs the game logic moved, and this engine needs the
+  physics components replaced (PROBLEMS.md P24). For a developer starting a new co-op game,
+  that difference in kind matters much less, and Quantum is the more complete offer today.
+- Differences on paper from the brief's list: no convex hull for moving bodies; CCD is
+  speculative only (the brief also plans time-of-impact tests); and the sample has one holder
+  per prop where the brief wants 1 to 4. All three are read from documentation, not tested, and
+  none is a reason to choose this engine until this engine exists and is measured. (An earlier
+  wording counted Quantum's documented CCD limit against it. Every engine in RESEARCH.md section
+  7 documents one, and this engine will too.)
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
+**Physics Arena** (a public cross-engine comparison tool). **Corrected in the fix run**; README
+read in full on 2026-12-01. VERIFIED:
+- It runs **11 engines** in its default set: Box3D, Jolt, Bepu, Rapier, Avian, Unity Physics
+  (DOTS), two builds of PhysX 3.4, PhysX 5, Unreal Chaos, and one named Entasis. The first
+  version of this file named only the first three.
+- It records step timing **and judges physical behavior**. A verify option, on by default,
+  collects and assesses what the README calls physical quality; each result folder holds
+  expected values, measured observations and outcomes. Its latest published results
+  (2026-10-05, 11 engines at 60 Hz, one Intel Core i7-13700K) give counts of physical passes
+  and failures for two of the four result sets, both stack scenes. The default pile scene and a
+  second pyramid set were published with verification off and are marked unverified, and in
+  the verified pyramid run most repeats were skipped (second review). The first version of this
+  file said it measures speed only.
+- Seven scenes: two with 10,000 boxes, a spatial query trace, a ragdoll tumbling down stairs,
+  two pyramids, and a ray tracing scene. No carry scene and no rope.
+- It ships as a Windows x64 application with the engines included. One command runs a scene.
+- Nothing in it simulates a network: no latency, jitter or loss, and no state corrections.
+- GitHub reports no license for the repository, so its code cannot be reused without asking the
+  author. 12 stars; created 2026-07-02; last push 2026-10-05.
+https://github.com/abyssmadeuspart/Physics-Arena
+
+**Klotho** (found by a fix-run search; README read in full; not assessed further). VERIFIED from
+its README and the GitHub API: an open-source deterministic multiplayer framework for Unity and
+Godot. It has fixed-point math, its own physics (broad-phase, narrow-phase, swept CCD, a
+constraint solver, joints), an ECS, rollback with client prediction, a server-driven mode,
+replay and a sync test. Its README lists co-op shooters and co-op roguelikes among the genres it
+suits. Like Quantum it replaces the game's simulation; it is not a physics library. I did not
+check how complete its 3D physics is, and I did not run it. https://github.com/xpTURN/Klotho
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
+| Cross-engine comparison that anyone can re-run | Physics Arena (11 engines; step timing plus pass or fail checks of physical behavior); js-headless-physics-benchmarks (9 engines for JavaScript and WebAssembly; speed). Neither simulates a network | No |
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
+| 1 to 4 grabbers with stated limits and tests | The capability follows from the row above plus a fixed step. Packaged grab, carry and throw with ONE holder per object exists as a networked sample (Photon's Quantum Friendslop, section 2; second review). Several players holding one object, with stated limits and tests: NOT FOUND in one search | No as a capability, and no for one holder. Possibly for several holders, as a tested package |
+| Set a body's state without waking it | Rapier (wake flag on every setter), Jolt (activation mode on `SetPositionAndRotation`), Box3D (`b3Body_SetAwake`; its transform setter has no flag) | No |
+| An awake stack stays put when given rounded network states | Not documented or tested by anyone found; not tested by me | Unknown |
+| Public network lab with re-runnable numbers | Neighbors exist (section 5a; second review): an open-source netcode playground whose checks print correction sizes under simulated latency for toy simulations; a networking library whose carry demo runs a real 3D engine under simulated latency, jitter and loss; an old 2D netcode workbench; cross-engine harnesses with no network. PUBLISHED, repeatable correction measurements for a physics engine under bad network conditions: NOT FOUND in ten searches | Only the published measurement; every other part exists |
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
+  the internal protocol of the physics module with "no api guarantee", and an "expert" feature
+  (posts 7 and 9, 2026-07-09). That it is a C++ plugin with headers is from his post 31 in the
+  status thread below, the same day. A backend must implement the commands behind every
+  supported component. The "Staff" title was confirmed in the fix run from the forum's own data
+  for each post.
+  https://discussions.unity.com/t/unity-needs-box3d/1730404
+- **Selection bug.** A registered backend could not be selected because the editor chose the
+  backend before loading native plugins (reported on 6000.3.25f1 and 6000.6.0f1; thread opened
+  2026-10-05). The thread has four posts and no reply from staff.
+  https://discussions.unity.com/t/iunityphysicsbackendsystem-a-registered-backend-can-never-be-selected-because-native-plugins-load-after-backendsystem-select-6000-3-and-6000-6/1738344
+- **Fix status.** A staff post of **2026-09-15** (post 36; edited 2026-09-17, which is the date
+  the first version of this file gave) says "this is fixed" in 7000.0a1, 6000.7.b2 and
+  6000.6.3f1, with 6000.3 "in the works". The post is a direct reply to post 33 (2026-08-21), in
+  which a user asks how to get a custom backend loaded before the editor applies the selected
+  backend, because otherwise the backend reverts to none. The reply goes on to explain that in
+  the editor modules initialize before native plugins. So the fix is for the load-order problem
+  that the bug thread above describes. (Second review: the fix run first wrote that the post
+  does not name the bug and called the link an inference. That was too cautious; I had read the
+  post without the post it answers. Both posts are now read from the forum's own data.)
+  Note the order: the bug thread above was opened three weeks after this post, on versions
+  older than the fix. A user reports it still fails in 6000.7b2 when the backend comes from
+  a package manifest. That staff post is the last one; users' later questions, the latest on
+  2026-11-24, have no reply.
+  https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988
+- **Forum dates in this file.** In the first run, dates were read from the forums' raw text,
+  which shows the time of the last edit. In the fix run the posting date of every quoted Unity,
+  Unreal and Roblox forum post was read from the forum's own data. Three dates were wrong and
+  are corrected: the post above, the first post of the status thread (PROBLEMS.md P18), and one
+  Unreal thread (PROBLEMS.md P19). The others were right.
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
+- The author of Epic's networked physics tutorial says its resimulation is not aimed at co-op,
+  and that Unreal offers no client-authority option.
+- Some Unity developers say they have outgrown built-in physics (P21).
+- Nobody found publishes re-runnable network measurements.
+- Added in the fix run: R.E.P.O.'s patch notes show grab bugs fixed as late as November 2026
+  (P02) and clipping bugs in May 2026 (P16). The cause is not stated in them.
+- Added in the fix run: the developers of LEGO Voyagers, a shipped two-player physics co-op
+  game, say the physics-driven design made networking harder, and that fast objects could not be
+  left to the physics engine (section 5a).
+- Added in the fix run, corrected after the second review: Unity dropped its plan for a Havok
+  backend for GameObject projects (section 4), so no second built-in engine is coming for them.
+  Havok Physics for Unity itself is a package for ECS projects that builds on Unity Physics
+  (its manual says so), so its withdrawal takes nothing away from GameObject projects. This is
+  a weak reason at best.
+
+Against:
+- Photon already sells this outcome, with a deterministic physics engine, ragdolls, a cloud and
+  support, to the same Unity developers. It sells it as a whole simulation framework, not as a
+  physics library: the game's logic has to be written inside Quantum (section 2). Photon writes
+  that the developers of the reference game were happy with their Photon-based setup; the
+  studio's own quote on that page is about struggling (P01).
+- Box3D covers the engine-side list on paper, comes from the author of Box2D, and has momentum.
+  Its author calls it alpha software, it is at v0.1.0, and it has no public snapshot API yet.
+- Unity's own stack offers stateless, deterministic physics with predicted networking, for ECS
+  projects today.
+- One project already names co-op rollback as its purpose (unified-box3d: created 2026-11-11,
+  0 stars, written by AI by its own disclosure). Another builds a multiplayer framework with
+  rollback and late join on a Box3D fork (the Colyseus author, who says he is not proposing the
+  fork as a pull request).
+- Added after the second review: Photon ships a playable, downloadable sample game of exactly
+  this genre, with grab, carry and throw, draggable ragdolls and jointed props, already
+  networked (Quantum Friendslop, section 2). A developer starting a co-op physics game on Unity
+  can begin from it today.
+- Added in the fix run: an open-source deterministic rollback framework with its own fixed-point
+  physics exists for Unity and Godot (Klotho, section 2; README only, 89 stars).
+- Added in the fix run, reworded after the second review: the LEGO Voyagers team shipped a
+  physics co-op game on Unity's PhysX with Netcode for GameObjects. They say they did not chase
+  perfect determinism, and advise others not to force it where it is not needed (section 5a).
+  Limits of this as evidence: online play was added when the game was nearly finished, so the
+  choice of physics engine was never open; and the statements are about how much
+  synchronization a casual game needs, not about adopting an engine. With R.E.P.O. and Roadside
+  Research that makes three shipped physics co-op games found, none of which is reported to
+  have changed physics engine. All three accounts are hosted by a vendor of the tools they name.
+- Half of the sourced problems (12 of 24) belong mainly to netcode, game code or integration,
+  where this engine by design does nothing. (This is my own sorting of my own list and not a
+  sample; with four borderline items counted as mixed it is 8 of 24. See the note under the
+  summary in PROBLEMS.md.)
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
+Rewritten in the fix run. The first version was written from keyword-filtered copies of two
+pages a few minutes before the commit, and got both wrong. Every page named below, except
+netcode-workbench and the two "smaller" items, was read in full on 2026-12-01. VERIFIED from each
+project's own page unless marked.
+- **Colyseus 0.18 Prediction Playground.** Twelve small labs, each isolating one netcode idea,
+  each with a latency control and views of the framework's internals. **Its source is public**
+  under the MIT license (https://github.com/colyseus/prediction-playground; created 2026-07-13;
+  2 stars). The first version of this file called it private. The sentence about a private
+  repository on the Colyseus page is about six separate premium demos (among them 3D air hockey
+  and a platformer with rideable moving platforms), whose source is for sponsors.
+  - The playground's README describes headless probes that check its claims from end to end
+    under simulated latency, for example whether aimed shots register at 250 ms with lag
+    compensation on and off.
+  - Second review: the probes do measure. `scripts/probe-reconcile.mjs` (read in full) runs a
+    lab at 200 ms of simulated latency, reads the drift average, the number of corrections and
+    the largest correction from the lab's telemetry, and prints them beside each pass or fail
+    line. So correction size is measured and printed, for a toy simulation. No table of results
+    is published.
+  - Second review: the fix run repeated the README's statement that a stand-alone clone does
+    not install until Colyseus 0.18 is published. The README is out of date on that: the
+    repository's `package.json` depends on published 0.18 packages, and the Colyseus page links
+    a live playground. I did not run the install.
+  - Limits for this comparison: the labs are tiny top-down simulations written for the purpose;
+    it teaches one framework's netcode; it compares no physics engines.
+  - The Colyseus netcode page names Rapier and one other engine only as examples of engines
+    that can sit behind its prediction API. The first version of this file said "Physics
+    through Rapier", which the page does not say.
+  https://docs.colyseus.io/netcode
+- **netcode-workbench** (MIT, 3 stars, last push 2021): a graphical console for debugging
+  netcode algorithms, with simulated latency and packet loss, rollback and lockstep variants,
+  downloadable logs, and a small 2D physics simulation. Open and re-runnable, dormant, 2D, no
+  engine comparison. https://github.com/supertorpe/netcode-workbench
+- **Physics Arena** (section 2): 11 engines, one command, step timing plus pass or fail checks of
+  physical behavior. No network. No license.
+- **js-headless-physics-benchmarks** (MIT, by the author of Colyseus; found in the fix run):
+  nine engines for JavaScript and WebAssembly, among them Box3D, Rapier, Jolt, PhysX and Havok,
+  timed on ten scenes in Node from one command, with a published results page. It measures the
+  cost of stepping and of work around the step. No network. Its README warns that solver effort
+  is not made equal between engines, so a faster step can partly mean less work done.
+  https://github.com/endel/js-headless-physics-benchmarks
+- **unity-netcode-benchmark** (found in the fix run): compares Unity netcode libraries (Fusion,
+  Netick, FishNet, Mirror, Netcode for GameObjects, Mirage) on bandwidth and server CPU. It
+  compares netcode libraries, not physics engines. Its README mentions no physics scenes and no
+  bad-network conditions; its results are from 2023 and 2024.
+  https://github.com/StinkySteak/unity-netcode-benchmark
+- **A Jolt prediction and rollback showcase** (found in the fix run): one developer's side
+  project, shown as a video at 300 ms of simulated latency, with the source published later. A
+  demonstration with no measurements. https://github.com/jrouwe/JoltPhysics/discussions/1057
+- **Lightyear** (found in the fix run; described too weakly there, corrected after the second
+  review). A networking library for the Bevy engine, in Rust, with client prediction and
+  rollback and an integration with the Avian physics engine. 1,243 stars. Bevy only.
+  - One of its examples is titled as a carry demo: server-authoritative physics with objects
+    that players carry (`examples/timeline_switch/README.md`, read in full). Its `Cargo.toml`
+    enables Avian in 3D.
+  - Every example client gets a simulated link by default
+    (`examples/common/src/cli.rs`, line 212). The preset it uses is defined in
+    `crates/io/link/src/conditioner.rs` as 100 ms latency, 15 ms jitter and 2% loss, halved per
+    direction. That is close to the conditions D-002 proposes for its primary comparison.
+  - So an open project already runs a real 3D physics engine under simulated latency, jitter
+    and loss in a carry scene. It publishes no measurements, and its README reports none.
+  - I read the demo's README and `Cargo.toml` in full, and looked up the preset and its use in
+    the other two files. I did not build or run anything.
+  https://github.com/cBournhonesque/lightyear
+- Smaller: a rigid-body prediction and reconciliation sample for Unity's Netcode for
+  GameObjects with videos at 200 ms delay
+  (https://github.com/Apollo99-Games/Rigidbody-Network-Prediction-and-Reconciliation-for-Unity-NGO),
+  and bevy_gaff, an unfinished rollback physics demo for Bevy
+  (https://github.com/johanhelsing/bevy_gaff).
+- A packaged carry system for Unity (corrected after the second review). Grab, carry and throw
+  with one holder per object exists as a networked sample: Photon's Quantum Friendslop (section
+  2). **Several players holding one object**, packaged and tested: NOT FOUND in one search (the
+  first run's; the fix run ran no search aimed at it, although it first said it had).
+- **LEGO Voyagers** (was UNVERIFIED; now VERIFIED, read in full in the fix run). An interview on
+  Unity's blog, dated 2026-02-26, with the lead programmer and a programmer of this two-player
+  physics co-op game, released 2025-09-15.
+  - They added online play late in development, when by their own account the game was
+    essentially finished, on Unity's Netcode for GameObjects and Relay. The article names NVIDIA
+    PhysX; that this is Unity's built-in physics is a fair inference. This is the first source
+    found that names the physics engine of a shipped co-op game. Because online play was a
+    retrofit, the choice of physics engine was never open to them.
+  - They say they did not chase perfect determinism: each client simulated physics locally and
+    objects were nudged toward network updates.
+  - For fast cases such as catapults they say physics alone was not reliable, so they used fixed
+    trajectories and switched PhysX back on after landing.
+  - Their hardest system was the brick attachment system, which they solved with host validation.
+  - They say the physics-driven design made networking harder, and they advise others not to
+    force full determinism where a game does not need it.
+  - Read in both directions: the problem is real for a shipped game, and the team handled it in
+    netcode and game code. What it does not show: anything about whether a studio would adopt a
+    different physics engine, since that choice was not open (second review). It is an
+    interview hosted by Unity, the vendor of the tools it names.
+  https://unity.com/blog/light-brick-studio-lego-voyagers
+
+What this does to the planned lab (rewritten after the second review): every part of the idea
+exists somewhere in public.
+- Latency controls with automated checks that read correction sizes exist, for toy simulations
+  (the Colyseus playground).
+- A real 3D physics engine running a carry scene under simulated latency, jitter and loss
+  exists (Lightyear's carry demo, on Avian).
+- Running many engines on shared scenes from one command and judging their physical behavior
+  exists (Physics Arena).
+**What was not found**, in ten searches and the pages above: anyone who **publishes** repeatable
+correction measurements for a physics engine under bad network conditions, for one engine or
+for several, or for the engines Unity developers actually use. That is much narrower than the
+first version of this section said. It is still a NOT FOUND, which does not prove absence.
+
+## 6. Not checked in this run
+- Unity Physics (DOTS): whether its determinism holds across platforms; its license; its limits
+  with joints and stacks. Havok's current features.
+- The PhysX documentation cited is for SDK 5.4.1. Unity's built-in physics is an older PhysX
+  and the current SDK is 5.9.1, so details may differ in both directions.
+- Six links now redirect to new addresses (two Photon docs pages, three Unity manual pages and
+  the Rigid IPC page). They still open.
+- PhysX's own determinism options in 5.x.
+- Photon Quantum: its prices and its pages on joints, CCD and shapes were read in the fix run
+  (section 2), and the Friendslop sample's overview and architecture pages after the second
+  review. Still not read: static colliders, the character controller, performance, settings,
+  queries, the ragdoll set-up page, the 3.1 notes and the other game samples. Nothing of
+  Quantum was run, and the Friendslop project was not downloaded.
+- Lightyear: after the second review I read the carry demo's README and `Cargo.toml` in full,
+  and, as targeted look-ups, the preset definitions in `conditioner.rs` and the lines of
+  `cli.rs` that use them. Nothing was built or run, and its other examples were not opened.
+- Klotho: only its README was read. How complete its 3D physics is, and whether any shipped
+  game uses it, is not known.
+- Not opened in the fix run although the searches listed them: two forum threads on rollback
+  cost, a student report hosted by WPI, three small Rust physics crates with rollback or
+  determinism features, and the game-engine pull requests that benchmark Rapier, Jolt and PhysX
+  (PROBLEMS.md search log).
+- Godot's physics and its Jolt integration; Bullet; MuJoCo. Not relevant to Unity users.
+- Whether any closed, paid Unity asset offers a tested multi-grabber carry system.
diff --git a/docs/research/PROBLEMS.md b/docs/research/PROBLEMS.md
index b0f5b4f..a8eb004 100644
--- a/docs/research/PROBLEMS.md
+++ b/docs/research/PROBLEMS.md
@@ -1,101 +1,457 @@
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
+**How far these counts can be trusted** (added in the fix run):
+- The sorting is mine. Before the first run's reviewer had P06 moved, the split was 11, 4 and 9.
+- Four of the 12 "mainly netcode" problems have an engine part stated in their own entry (P03,
+  P06, P15, P19). Counted as mixed, the split is 8 mainly netcode or game code, 7 mixed and 9
+  engine-only.
+- The list is what one day of searching found, starting from a list written before Phase 0. It
+  is not a sample of what developers suffer from. The counts say how this list is made up. They
+  do not say how common any problem is.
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
+- STAFF (Unity, posted 2025-05-02 and edited 2025-05-07; the first run gave the edit date),
+  VERIFIED: a direct solver is being built for "high mass ratios,
+  stiff joints, and long constraint chains".
+  https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988
+- Who: ENGINE. Proof: G9.2, G12.2. Honest expectation: an iterative solver will still have a limit.
+
+### P19. Characters on moving platforms jitter in multiplayer (was U5)
+- FORUM (Unreal, 2026-02-17), VERIFIED: "Moving platforms and the jitteriness they cause over
+  multiplayer is a common problem."
+  https://forums.unrealengine.com/t/recommended-fix-for-moving-platforms-in-a-multiplayer-game/2700202
+- FORUM (Unreal; thread opened 2025-11-14, replies up to 2025-11-19. The first run gave
+  2025-12-19, which is the date every post in the thread was last edited), VERIFIED, with a
+  cause: each character updates its moving base in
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
+   problems; 9 are engine-only (summary). This is my own sorting of my own list and not a
+   sample; see the note under the summary.
+4. VERIFIED: Epic's tutorial author says that for a co-op or casual game "resimulation is a bit
+   overkill" at the moment (post 22, 2025-11-29; the words "at the moment" were dropped in the
+   first version). He is speaking of Unreal's own resimulation, which is built for dedicated
+   servers. Co-op games can and do use simpler models (link in P14).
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
+10. VERIFIED (added in the fix run; DEVELOPER, in an interview hosted by Unity, read in full):
+    the programmers of LEGO Voyagers, a two-player physics co-op game released 2025-09-15, added
+    online play on Unity's Netcode for GameObjects with PhysX (the article names NVIDIA PhysX;
+    that it is Unity's built-in physics is a fair inference). They did this when the game was
+    essentially finished, so the physics engine was never a choice for them, and this account
+    says nothing about whether a studio would adopt another engine. They say they did
+    not chase perfect determinism, let each client simulate locally and nudged objects toward network
+    updates, and replaced physics with fixed trajectories for fast cases such as catapults.
+    They advise others not to force full determinism in a casual co-op game. This is the first
+    source found that names the physics engine of a shipped co-op game. It also counts as
+    evidence FOR a problem: they say the physics-driven design made networking harder, and that
+    physics alone was not reliable for the fast cases.
+    https://unity.com/blog/light-brick-studio-lego-voyagers
+11. VERIFIED (found by the fix run's second review; overview and architecture pages read in
+    full): Photon ships "Quantum Friendslop", a sample game for its Quantum framework. It is a
+    physics-heavy co-op game for up to 6 players with grab, carry and throw of props and of
+    knocked-down characters, ragdolls that can be dragged by any limb, a rope bridge, a
+    wrecking ball on a chain and stacked objects, all deterministic and in sync, playable in a
+    browser and downloadable as a Unity project. It is the planned position of this project,
+    already built as a starting point for developers, on someone else's engine. Limits: one
+    player at a time holds a prop; it is a sample, not a shipped game; nothing was run by me.
+    https://doc.photonengine.com/quantum/v3/game-samples/friendslop/overview
+
+## The starter list's three questions, after Phase 0
+1. Which of these do co-op developers rank highest? Not answerable from public sources. It is
+   what the five questions in `docs/DECISIONS.md` are for.
+2. What do they use today, and what would make them switch? The examples found use Unity with
+   Photon (PUN or Fusion) or with Unity's own Netcode for GameObjects (LEGO Voyagers, added in
+   the fix run). Nothing found shows a co-op studio wanting to switch physics engines.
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
+**Fix run, 2026-12-01 (evening).** Eight more searches, all aimed at the claim that no public
+lab measures physics engines under bad networks. "Extended" is the search tool's thorough mode.
+1. "open source benchmark compare physics engines under network latency packet loss correction
+   error rollback Rapier Jolt Box3D reproducible" (extended)
+2. "networked physics test harness simulated latency jitter packet loss measure misprediction
+   correction distance rigid body github" (extended)
+3. "rollback netcode physics resimulation cost benchmark snapshot restore ticks per frame
+   measured results 3D physics engine"
+4. "Unity netcode libraries comparison benchmark rigidbody physics sync latency packet loss test
+   Fusion FishNet Mirror Netcode for GameObjects"
+5. "lightyear bevy avian physics client prediction rollback link conditioner latency jitter
+   packet loss example"
+6. "evaluation client-side prediction server reconciliation rigid body physics correction
+   magnitude latency packet loss paper measurement study" (extended)
+7. "co-op two players carry object networked physics test scenario latency packet loss measured
+   results rope ragdoll benchmark"
+8. ""networked physics" benchmark OR "test suite" OR "lab" deterministic physics engines
+   determinism cross-platform comparison rollback open source 2026"
+
+Opened and read in full because of these searches (described in COMPARISON.md sections 2 and
+5a): the Jolt prediction and rollback showcase (discussion 1057); js-headless-physics-benchmarks;
+unity-netcode-benchmark; the LEGO Voyagers interview; Klotho; Lightyear.
+
+Listed by the searches and NOT opened: two gamedev.net threads on rollback and replay cost; a
+write-up of the Mortal Kombat rollback talk; a Godot netfox discussion; a student report hosted
+by WPI; a Scientific Reports paper on latency in a three-user VR task (about people, not
+engines); three small Rust crates with rollback or determinism features (oxiphysics,
+alice-physics, amari); pull requests in one game-engine project that time Rapier, Jolt and PhysX;
+the Godot Rapier team's speed comparison of Rapier, Jolt, Box3D and Godot Physics; several
+general network impairment tools. From their titles and search summaries none measures a
+physics engine under network conditions, but that is a judgment from summaries (UNVERIFIED).
+
+Result of the fix run: still NOT FOUND, now after ten searches aimed at the lab (two in the
+first run, eight in the fix run). The neighbors are closer than the first run said, and closer
+again than the fix run first wrote (COMPARISON.md section 5a). The searches are in English only
+and one pass each. Repeat them when the lab work starts.
+
+Corrections after the fix run's own second review:
+- The count. The fix run first wrote "eleven searches". Of the first run's three later
+  searches only two were aimed at the lab; the third was aimed at a Unity carry package.
+- The carry package has had one search aimed at it, not two. Fix-run query 7 was about measured
+  carry scenarios, not about a package.
+- Query 5 named Lightyear's simulated link. The fix run then described Lightyear from its README
+  alone and left that out. Its carry demo and link presets are now read (COMPARISON.md 5a).
+- Not found by any search, but by the second reviewer looking at Photon's documentation menu:
+  the Quantum Friendslop sample ("Evidence against" item 11). A search for the genre name in
+  vendors' sample lists would have found it. That kind of search was not run for other vendors.
+
+Pages seen and set aside: a Lethal Company mod named RagdollDesyncFix (its description is about
+bodies that cannot be interacted with, a game-logic bug:
+https://thunderstore.io/c/lethal-company/p/Zaggy1024/RagdollDesyncFix/).
diff --git a/docs/research/RESEARCH.md b/docs/research/RESEARCH.md
new file mode 100644
index 0000000..85fff81
--- /dev/null
+++ b/docs/research/RESEARCH.md
@@ -0,0 +1,810 @@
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
+**How fast is too fast?** (DERIVED; corrected in the fix run.) There are two speeds, and the
+lower one is the one that matters.
+- **Leaving by the far side.** A plain once-per-tick check that finds an overlap pushes the ball
+  out the shortest way. Once the ball's center is past the middle of the wall, the shortest way
+  out is the far side. A ball that starts a tick touching the wall gets there when it moves more
+  than `r + w/2` in one tick. At 60 Hz, a 5 cm radius ball and a 2 cm wall:
+  `0.06 m * 60 = 3.6 m/s`.
+- **Missing the wall completely.** It can happen that no tick sees an overlap at all once the
+  ball moves more than `w + 2r` in one tick: `0.12 m * 60 = 7.2 m/s` for the same ball and wall.
+- The first version of this section gave only 7.2 m/s. That number is optimistic by a factor of
+  exactly two, for every radius and thickness, because `w + 2r = 2 (r + w/2)`. Between 3.6 and
+  7.2 m/s the wall is "detected" and the ball can still end up behind it.
+- "Can", not "will": it depends on where in its travel the ball is when a tick starts. Above
+  the first speed, a ball ends on the far side for the starting positions in the last
+  `d - (r + w/2)` of one tick's travel `d`. At 5 m/s in the example that is about 28% of
+  starting positions. (Wording corrected after the fix run's second review.)
+- Both speeds are checked by a simulation in section 17 (30 random cases, found by bisection, no
+  formula used). The model is a ball against a slab with no contact memory and no speculative
+  margin. An engine that keeps last tick's contact normal, or uses a margin, does better; how much
+  better is for Phase 1 to state and Phase 10 to measure.
+- A thrown object easily exceeds both speeds.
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
+  pyramid at about 7 to 9 ms while awake (VERIFIED, its README and forum thread). Conditions of
+  the 1.84 ms figure, from the README read in full in the fix run: Box3D ran 4 sub-steps, PhysX
+  ran at its defaults (6.70 ms), both in the Unity editor, machine not stated. In the same table
+  PhysX is ahead on a grid of 930 joints (0.54 ms against 0.71 ms).
+- unified-box3d: 1,000 stacked boxes, about 0.24 ms per step with one worker on an i7-14700KF
+  (VERIFIED, its README). **The README does not say whether those boxes are awake during the
+  measurement** (read in full in the fix run; it describes the scene only as boxes stacked on a
+  ground, in the "Performance" section above its rollback table). Section
+  15, row 14 warns about exactly this: a benchmark looks fast when the scene has fallen asleep.
+- The brief's target is 1,000 awake bodies within 8 ms on a Ryzen 5 5600X. If the 1,000 boxes
+  above were awake, the target would be about 30 times slower per body. Because that is not
+  stated, and the CPUs and scenes differ, the ratio is not a finding. What can be said: the 8 ms
+  target is a ceiling to stay under, not a number to advertise, and nothing can be said about
+  "fast" until this engine and another are measured on the same scene with the awake body count
+  reported. Section 11 shows that meeting the target exactly is not enough for rollback.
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
+2,647 µs where the stepping alone is 8 x 240 = 1,920 µs, about 38% more. (Its README does not
+say whether the boxes were awake. The extra 727 µs is copying, which costs the same whatever
+the bodies do. So if the measured scene was asleep, an awake scene would step more slowly and
+the same copying would be a smaller share than 38%. Corrected after the fix run's second
+review; the fix run first wrote that the 38% depends less on this than the 240 µs does, which
+was wrong.)
+
+| Step time | 5 ticks back | 10 ticks back | 25 ticks back |
+|---|---|---|---|
+| 8 ms (the brief's target) | 48 ms | 88 ms | 208 ms |
+| 2 ms | 12 ms | 22 ms | 52 ms |
+| 1 ms | 6 ms | 11 ms | 26 ms |
+| 0.25 ms | 1.5 ms | 2.8 ms | 6.5 ms |
+
+A 60 Hz frame is 16.7 ms. **For an engine that only just meets the brief's 8 ms target with
+1,000 awake bodies, going back even one tick already fills the frame (2 x 8 = 16 ms before save
+and restore), and anything more does not fit.** The target is a ceiling, so this is not a
+contradiction inside the brief; it means the target alone does not make rollback possible. Glenn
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
+[arithmetic] tunneling: radius 0.05 m, wall 0.02 m, 60 Hz -> can skip above (w + 2r) x Hz = 7.2 m/s; can leave by the far side above (r + w/2) x Hz = 3.6 m/s
+[arithmetic] tunneling: radius 0.05 m, wall 0.02 m, 120 Hz -> can skip above (w + 2r) x Hz = 14.4 m/s; can leave by the far side above (r + w/2) x Hz = 7.2 m/s
+[arithmetic] tunneling: radius 0.25 m, wall 0.10 m, 60 Hz -> can skip above (w + 2r) x Hz = 36.0 m/s; can leave by the far side above (r + w/2) x Hz = 18.0 m/s
+[independent] wall, plain discrete check, pushed out through the nearest face (30 random cases: radius 0.02-0.5 m, wall 0.01-0.3 m, 30-240 Hz):
+  lowest speed that ends on the FAR side, against (r + w/2) x Hz: worst relative difference 7.3e-12
+  lowest speed that misses the wall completely, against (w + 2r) x Hz: worst relative difference 3.6e-12
+  example: radius 0.05 m, wall 0.02 m, 60 Hz -> far side from 3.60 m/s, complete miss from 7.20 m/s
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
+- Added in the fix run: the **[independent] wall** lines. They step a ball toward a slab in whole
+  ticks, push it out through the nearest face when it overlaps, and find by bisection the lowest
+  speed at which some starting position ends on the far side, and the lowest at which no tick
+  sees the wall at all. Every other line of the output is unchanged from the first run (checked
+  with a file comparison). Its limits: one dimension, a ball and a flat slab, no contact memory,
+  no speculative margin, no solver.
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
index 0000000..4798781
--- /dev/null
+++ b/docs/research/check_formulas.py
@@ -0,0 +1,337 @@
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
+              "(w + 2r) x Hz = %.1f m/s; can leave by the far side above (r + w/2) x Hz = %.1f m/s"
+              % (r, wall, hz, (wall + 2 * r) * hz, (r + wall / 2) * hz))
+
+
+def wall_wrong_side():
+    # Independent check of the two tunneling speeds. A sphere is stepped in whole ticks toward
+    # a slab (faces at x = 0 and x = w). An overlap is resolved the plain discrete way: the
+    # sphere is pushed out through the NEAREST face, with no memory of where it came from.
+    # The speeds are found by bisection on the simulated outcome; no threshold formula is used.
+    def outcome(r, w, hz, v, start_gap):
+        h = 1.0 / hz
+        x = -r - start_gap                  # centre; x = -r means touching the front face
+        for _ in range(4):
+            x += v * h
+            if x <= -r:
+                continue                    # not at the wall yet
+            if x >= w + r:
+                return "missed"             # no tick ever saw an overlap
+            return "front" if x < w / 2 else "far"
+        return "front"
+
+    def lowest_speed(r, w, hz, bad):
+        # lowest speed at which SOME starting gap (0 to one tick of travel) ends in `bad`
+        def any_bad(v):
+            step = v / hz
+            return any(outcome(r, w, hz, v, step * i / 500.0) in bad for i in range(501))
+        lo, hi = 0.0, 4.0 * (w + 2 * r) * hz
+        for _ in range(40):
+            mid = (lo + hi) / 2
+            if any_bad(mid):
+                hi = mid
+            else:
+                lo = mid
+        return hi
+
+    worst_far = worst_miss = 0.0
+    for _ in range(30):
+        r = random.uniform(0.02, 0.5)
+        w = random.uniform(0.01, 0.3)
+        hz = random.choice([30, 60, 120, 240])
+        v_far = lowest_speed(r, w, hz, ("far", "missed"))
+        v_miss = lowest_speed(r, w, hz, ("missed",))
+        worst_far = max(worst_far, abs(v_far - (r + w / 2) * hz) / v_far)
+        worst_miss = max(worst_miss, abs(v_miss - (w + 2 * r) * hz) / v_miss)
+    print("[independent] wall, plain discrete check, pushed out through the nearest face "
+          "(30 random cases: radius 0.02-0.5 m, wall 0.01-0.3 m, 30-240 Hz):")
+    print("  lowest speed that ends on the FAR side, against (r + w/2) x Hz: "
+          "worst relative difference %.1e" % worst_far)
+    print("  lowest speed that misses the wall completely, against (w + 2r) x Hz: "
+          "worst relative difference %.1e" % worst_miss)
+    print("  example: radius 0.05 m, wall 0.02 m, 60 Hz -> far side from %.2f m/s, "
+          "complete miss from %.2f m/s"
+          % (lowest_speed(0.05, 0.02, 60, ("far", "missed")),
+             lowest_speed(0.05, 0.02, 60, ("missed",))))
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
+           intermediate_axis, capsule_inertia, handedness, tunneling, wall_wrong_side,
+           friction_cone, rollback_budget, instancing):
+    fn()
diff --git a/tools/gate/core-clippy.toml b/tools/gate/core-clippy.toml
index 010443f..86827d0 100644
--- a/tools/gate/core-clippy.toml
+++ b/tools/gate/core-clippy.toml
@@ -7,22 +7,70 @@ disallowed-types = [
   { path = "std::time::SystemTime", reason = "simulation must not read the clock" },
 ]
 disallowed-methods = [
+  { path = "f32::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::hypot", reason = "route math through the deterministic math module in phys_math" },
   { path = "f32::sin", reason = "route math through the deterministic math module in phys_math" },
   { path = "f32::cos", reason = "route math through the deterministic math module in phys_math" },
   { path = "f32::tan", reason = "route math through the deterministic math module in phys_math" },
-  { path = "f32::sin_cos", reason = "route math through the deterministic math module in phys_math" },
   { path = "f32::asin", reason = "route math through the deterministic math module in phys_math" },
   { path = "f32::acos", reason = "route math through the deterministic math module in phys_math" },
   { path = "f32::atan", reason = "route math through the deterministic math module in phys_math" },
   { path = "f32::atan2", reason = "route math through the deterministic math module in phys_math" },
-  { path = "f32::exp", reason = "route math through the deterministic math module in phys_math" },
-  { path = "f32::ln", reason = "route math through the deterministic math module in phys_math" },
-  { path = "f32::powf", reason = "route math through the deterministic math module in phys_math" },
-  { path = "f32::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+  { path = "f64::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::hypot", reason = "route math through the deterministic math module in phys_math" },
   { path = "f64::sin", reason = "route math through the deterministic math module in phys_math" },
   { path = "f64::cos", reason = "route math through the deterministic math module in phys_math" },
-  { path = "f64::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asin", reason = "route math through the deterministic math module in phys_math" },
   { path = "f64::acos", reason = "route math through the deterministic math module in phys_math" },
-  { path = "f64::powf", reason = "route math through the deterministic math module in phys_math" },
-  { path = "f64::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
 ]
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
