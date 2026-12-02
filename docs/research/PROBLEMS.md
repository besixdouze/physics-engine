# Developer problems this engine could solve

Rewritten in Phase 0 (2026-12-01). Every link below was opened in this run and the page text was
read directly (raw forum posts, GitHub API, Steam news API, page text). **Nothing here has been
reproduced in code.** One forum post shows that something happens; it does not show how often.

Labels on claims: **VERIFIED** = I opened the source and read the words. **INFERENCE** = my
conclusion. **UNVERIFIED** = I could not open or confirm it.

Source strength: **DEVELOPER** (maker of a shipped game) · **DOCS** (official documentation) ·
**STAFF** (engine or vendor employee writing publicly) · **MAINTAINER** (library author) ·
**ISSUE** (issue tracker) · **FORUM** (one user's post) · **THIRD PARTY** (mod or project author) ·
**ARTICLE** (expert article).

Who can solve it: **ENGINE** (a physics engine can fix it) · **NETCODE** (belongs to the networking
layer) · **GAME** (belongs to game code) · mixed. An engine alone cannot fix NETCODE or GAME
problems; at most it can make them cheaper to fix.

## Summary

| ID | Problem | Strength | Who can solve it |
|---|---|---|---|
| P01 | Smooth physics for non-host players | DEVELOPER | NETCODE; engine can lower the cost |
| P02 | Grab behaved differently at different frame rates | DEVELOPER | GAME; an engine grab tool removes the bug class |
| P03 | Two players carrying one object fight each other | FORUM | NETCODE (one authority), then ENGINE |
| P04 | Only the holder sees the held object flicker | FORUM | NETCODE |
| P05 | Replicated constraints desync | FORUM | NETCODE |
| P06 | A body at rest on the server jitters on the client | FORUM + DOCS + ARTICLE | NETCODE; possible ENGINE part |
| P07 | Host-authoritative physics feels laggy for clients | THIRD PARTY | NETCODE |
| P08 | Ragdolls stretch or come apart | DOCS | ENGINE |
| P09 | A restored world drifts if solver state is not saved | ISSUE (weak) | ENGINE |
| P10 | Rollback must separately handle changes made outside the step | DOCS | ENGINE |
| P11 | Restoring untrusted state bytes is unsafe in Jolt, by design | MAINTAINER | ENGINE (an API choice, not a bug) |
| P12 | Snapshots that embed collision meshes are too large | MAINTAINER | ENGINE |
| P13 | No single networking model fits every game | ARTICLE | NETCODE (engine must not force one) |
| P14 | Re-simulating many ticks per frame is expensive | ARTICLE + DOCS + STAFF | ENGINE + NETCODE |
| P15 | Networked ropes jitter | FORUM | NETCODE; small ENGINE part |
| P16 | Held or dropped objects clip into walls or get stuck | DEVELOPER | ENGINE + GAME (cause not stated) |
| P17 | Predicted collisions get worse as latency grows | FORUM + DOCS | NETCODE (inherent) |
| P18 | Large mass ratios make joints and stacks jitter | DOCS | ENGINE |
| P19 | Characters on moving platforms jitter in multiplayer | FORUM | NETCODE + GAME; small ENGINE part |
| P20 | Hard to see why physics misbehaved or desynced | MAINTAINER + THIRD PARTY | ENGINE (tooling) |
| P21 | Unity developers who say built-in physics is not enough | FORUM + STAFF | ENGINE + integration |
| P22 | Fast or teleported bodies pass through level geometry | DOCS | ENGINE, inside a stated envelope |
| P23 | A full capacity limit silently drops contacts | DOCS | ENGINE |
| P24 | Replacing Unity's physics costs a project its components | FORUM + STAFF | Integration. A problem FOR this project |

Count for the original 14: ENGINE 5 (P08 to P12), NETCODE 7 (P01, P03, P04, P05, P06, P07, P13),
GAME 1 (P02), mixed 1 (P14). **Most of the starting list is not solvable by a physics engine
alone.** Count for all 24: 12 mainly netcode, game code or integration (P01 to P07, P13, P15,
P17, P19, P24); 3 mixed (P14, P16, P21); 9 engine-only (P08 to P12, P18, P20, P22, P23).
(INFERENCE from the classification above.)

**How far these counts can be trusted** (added in the fix run):
- The sorting is mine. Before the first run's reviewer had P06 moved, the split was 11, 4 and 9.
- Four of the 12 "mainly netcode" problems have an engine part stated in their own entry (P03,
  P06, P15, P19). Counted as mixed, the split is 8 mainly netcode or game code, 7 mixed and 9
  engine-only.
- The list is what one day of searching found, starting from a list written before Phase 0. It
  is not a sample of what developers suffer from. The counts say how this list is made up. They
  do not say how common any problem is.

## Sourced problems

### P01. Making physics smooth for the other players is hard
- DEVELOPER, VERIFIED. Photon's case study quotes Semiwork (R.E.P.O.) saying that making physics
  feel smooth for clients was "something we struggled with for a long time". The post dates from
  2025-04-15. https://blog.photonengine.com/r-e-p-o-multiplayer-success-powered-by-photon/
- Context from the same page, VERIFIED: the game uses PUN, which "is not providing much for
  dealing with multiplayer physics out-of-the-box"; Photon says "Next time, we would recommend
  using Fusion"; Semiwork "was also very happy with their PUN-based implementation".
- Evidence against an engine answer: the studio solved it with custom netcode on Unity's built-in
  physics and shipped a hit. They did not change physics engines.
- Who: NETCODE. Engine contribution: cheap prediction and correction (P06, P14). Proof: G14.5.

### P02. Grabbing behaved differently at different frame rates
- DEVELOPER, VERIFIED. R.E.P.O. v0.5.3 patch notes (2026-11-23): "Phys Grabber - Fixed rotation
  strength varying depending on FPS."
  https://store.steampowered.com/news/app/3241660/view/1849827110440975
- Same class, VERIFIED. v0.5.2 (2026-11-18): "Enemy Rugrat - Fixed being unable to pull items away
  from Rugrat at high FPS." https://store.steampowered.com/news/app/3241660/view/1849827110423646
  v0.4.0 (2026-05-07): "Camera - Fixed camera smoothing being slower with higher framerate."
  https://store.steampowered.com/news/app/3241660/view/1832065502811979
- Who: GAME. INFERENCE: these bugs come from logic that runs per rendered frame; Unity's physics
  step itself is fixed. An engine cannot stop a game from doing that, but a grab tool that only
  runs on fixed ticks removes the bug class for whoever uses it. Proof: G13.1.

### P03. Two players carrying one object jitter and fight each other online
- FORUM (Unreal, 2026-01-05), VERIFIED. One grabber works; with two there is "Strong jitter on
  clients", "Conflicting movement / forces".
  https://forums.unrealengine.com/t/carrying-a-physical-object-with-two-players-blueprint-replication-issues/2689786
- The replies converge on one design: one machine simulates the object and players send intent.
- Who: NETCODE first (one authority). Then ENGINE: several grab constraints on one body solved in
  one simulation. INFERENCE: any engine with force-limited joints can do the second part; Box2D's
  docs describe a motor joint with a maximum force for exactly this
  (https://box2d.org/documentation/md_simulation.html, VERIFIED). Proof: G13.2, G14.5.

### P04. Only the player holding an object sees it flicker
- FORUM (Unreal 4.27, 2026-06-01), VERIFIED. The poster's own diagnosis: the server simulates the
  constraint while the client moves its target, so corrections arrive late.
  https://forums.unrealengine.com/t/replicating-a-physical-grabbing-system-and-jittery-movement-for-clients-grabbing-the-object/2725711
- Who: NETCODE (predict the holder's own object). Engine contribution: correction API. Proof: G14.5.

### P05. Replicated physics constraints desync
- FORUM (Unreal, 2026-01-13), VERIFIED. A reply from another user: "There is no 'good fix' for
  physics as of now" and "Replicating physics is something even epic games struggles with". That
  is a forum user's opinion, not Epic's.
  https://forums.unrealengine.com/t/physics-constraint-replication/2691659
- Who: NETCODE. Engine contribution: joint state inside snapshots and state sync. Proof: G12.4, G14.1.

### P06. An object at rest on the server jitters on the client
- FORUM (Unity with FishNet, 2026-07-05), VERIFIED: some objects keep jittering on the client
  while "completely at rest on the server", at 40 ms simulated one-way latency.
  https://discussions.unity.com/t/jitter-in-fishnet-predictionrigidbody/1730149
- ARTICLE (Glenn Fiedler for Oculus, 2018-02-21, Unity with PhysX), VERIFIED. Applying quantized
  network state made cubes pop out of penetration and jitter in stacks. His fixes were a 1 m/s
  depenetration limit and replacing PhysX's rest detection with his own. He writes that, short
  of rewriting PhysX's solver and rest calculation, "I didn't see any other option". The article
  is 8 years old.
  https://developers.meta.com/vr/blog/networked-physics-in-virtual-reality-networking-a-stack-of-cubes-with-unity-and-physx/
- Evidence that this is netcode, VERIFIED. In the FishNet thread the one reply (2026-07-06) calls
  the result adequate for multiplayer physics and suggests a sync threshold setting or a FishNet
  bug; the poster accepts that. Photon's Forecast documentation has a troubleshooting entry for
  the same symptom ("Forecasted object oscillates and never settles", worst when the remote is
  at rest) and explains it as leftover correction velocity, fixed by a setting.
  https://doc.photonengine.com/fusion/v2/manual/physics/physics-forecast
- Evidence that engines already help, VERIFIED: Rapier's state setters take a flag for whether
  to wake the body (https://rapier.rs/docs/user_guides/rust/rigid_bodies/), and Jolt's
  `SetPositionAndRotation` takes an activation mode
  (https://jrouwe.github.io/JoltPhysics/class_body_interface.html).
- Who: NETCODE, with a possible ENGINE part. Only the 2018 PhysX article points at the engine.
  What might remain for an engine: an awake stack that receives rounded states should not pop or
  creep. Nobody found has tested current engines for that, and neither have I. Proof: G14.4.

### P07. With one machine in charge of physics, other players feel lag
- THIRD PARTY, VERIFIED. A R.E.P.O. mod gave clients predicted ownership of objects. Its README
  now opens: "Development for this mod has discontinued, this sort of worked."
  https://github.com/Ian0526/NetworkingReworked
- A successor mod exists ("NetworkingRefreshed", formerly RevivalSync), so some players still
  want this. VERIFIED that the page exists; I did not read its code.
  https://thunderstore.io/c/repo/p/Revival/RevivalSync/
- Who: NETCODE (choice of authority model). Proof: G14.5 shows both models; it fixes nothing by itself.

### P08. Ragdolls stretch or come apart, for example when spawned inside a wall
- DOCS (Unity 6.3 manual), VERIFIED: under extreme circumstances, such as spawning partly inside
  a wall or a large push, the joint solver cannot keep a ragdoll's bodies together. "This can
  result in stretching."
  https://docs.unity3d.com/6000.3/Documentation/Manual/RagdollStability.html
- Related, VERIFIED: Photon Quantum 3.1 (2026-11-26) added a new solver so that "chains of joints
  such as ragdolls behave better". Vendors treat this as worth solving.
  https://blog.photonengine.com/quantum-3-1-stable-release/
- Who: ENGINE. Proof: G12.3, G13.4.

### P09. A restored world drifts because part of the solver state was not saved (corrected)
- ISSUE, VERIFIED but weaker than the starter list said. It is a planning task in a Go game
  engine's own tracker, written "from an audit of this repository", opened and closed on
  2026-11-25. It is not a bug a developer hit. It states the mechanism: private solver state
  ("warm-start cache, sleep timers, active contacts, previous poses") is not restored, and arm64
  may fuse multiply-add. https://github.com/nsgo-dev/game/issues/818
- Already addressed elsewhere: Jolt state save, Rapier snapshots, Box3D forks (see COMPARISON.md).
- Who: ENGINE. Proof: G3.6, G14.1.

### P10. Rollback code must separately handle changes made outside the physics step
- DOCS (Jolt), VERIFIED: SaveState records only what the update step changes (positions,
  velocities and so on); anything else the caller changed must be restored by the caller. If
  bodies or constraints were added or removed in those frames, "the RestoreState function will
  not work".
  https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md
- Related FORUM (2026-01-31), VERIFIED but inconclusive: a client rollback that never gets back in
  sync. The maintainer could not find the cause from the description.
  https://github.com/jrouwe/JoltPhysics/discussions/1902
- Who: ENGINE (API design). Proof: G14.1.

### P11. Restoring untrusted state data is unsafe in Jolt, by design (corrected twice)
- ISSUE (Jolt, 2026-11-28), VERIFIED: a user's AI-assisted fuzzing report lists crashes and
  out-of-bounds writes when `RestoreState` is given corrupt bytes.
  https://github.com/jrouwe/JoltPhysics/issues/2264
- MAINTAINER, VERIFIED, same day: "This is intended and documented behavior". Jolt's
  serialization is for trusted data only; for untrusted data he advises a checksum or a digital
  signature. The reporter agreed and withdrew. https://github.com/jrouwe/JoltPhysics/discussions/2265
- So this is a documented design choice, not a bug. It is also evidence against the need: an
  established maintainer's answer to hostile snapshots is "verify them outside the engine".
- Who: ENGINE (an API choice). Proof: G14.3. Not unique: unified-box3d states that loading "is
  safe on any bytes".

### P12. Snapshots that include collision meshes are too large for rollback
- MAINTAINER (Box3D), VERIFIED. Erin Catto, 2026-08-19: "The current snapshot embeds all collision
  meshes." He adds that some context is needed to keep the size reasonable. On
  2026-11-22: "The goal for snapshots is to make them as small as possible." The issue is open.
  https://github.com/erincatto/box3d/issues/134
- Who: ENGINE. Proof: G7.4, G14.2. Being solved upstream and in forks, so not unique.

### P13. No single networking model fits every game
- ARTICLE (Gaffer On Games, 2014-11-30), VERIFIED: "Floating point determinism across platforms is
  hard" and "I recommend deterministic lockstep for 2-4 players at most".
  https://gafferongames.com/post/snapshot_interpolation/
- ARTICLE (2015-01-05), VERIFIED: "State synchronization is an approximate and lossy
  synchronization strategy." https://gafferongames.com/post/state_synchronization/
- Who: NETCODE. The engine's job is to support both and force neither. Proof: G14.5.

### P14. Re-simulating many ticks every frame may be too expensive
- ARTICLE (Fiedler, 2018), VERIFIED: hiding 250 ms at 90 Hz needed about 25 physics steps per
  rendered frame, and "25X cost is simply not realistic". (250 ms x 90 Hz = 22.5.) Same link as
  P06.
- DOCS (Photon Fusion 2), VERIFIED: "the resimulations of the physics step are very CPU
  expensive" and "Unity's physics engine is not optimized for resimulation".
  https://doc.photonengine.com/fusion/v2/addons/physics/overview
  https://doc.photonengine.com/fusion/v2/manual/physics
- STAFF (the author of Epic's networked physics tutorial, writing as "we"; 2025-12-23), VERIFIED:
  "Resimulation is not optimized yet and doesn't scale well". INFERENCE: the author works at Epic;
  the forum profile does not say so. The quote is a year old; the same thread shows work
  continuing through April 2026, so the cost may have changed.
  https://forums.unrealengine.com/t/tutorial-networked-physics-pawn-tutorial/2657596
- Who: ENGINE (step and snapshot cost) + NETCODE (how many ticks). Proof: G14.6.

### P15. Networked ropes jitter (was U1)
- FORUM (Unreal, 2025-07-20), VERIFIED: two players joined by a 30-bone rope; "severe jittering"
  on the client. The one reply advises making the rope local and cosmetic.
  https://forums.unrealengine.com/t/rope-replication-issue-using-physicsconstraintactor-in-ue5-multiplayer/2612234
- FORUM (Roblox, 2021, another engine), VERIFIED: rope bridges "very unstable, bouncy and
  underdamped" in multiplayer but fine solo. https://devforum.roblox.com/t/ropes-are-very-unstable-in-online-mode/1492935
- Who: NETCODE mostly. ENGINE part: a rope made of one distance limit, not 30 bodies. Proof: G13.5.

### P16. Held or dropped objects clip into walls or get stuck (was U2)
- DEVELOPER, VERIFIED, R.E.P.O. patch notes. v0.4.0: "Inventory - Fixed items sometimes clipping
  through floors/walls when unequipped from the hotbar." (link in P02). v0.2.0 (2025-06-26):
  "Valuable Bottle - Colliders now less likely to get stuck in objects" (same line for three more
  items), and a Physic Grabber change to reduce "jittery motions" at high player strength.
  https://store.steampowered.com/news/app/3241660/view/1803527891507631
- The notes do not say whether the cause was the physics engine or game code. Who: ENGINE (CCD,
  force-limited grab, overlap recovery) + GAME (where things spawn). Proof: G13.3, G10.6.

### P17. Predicted collisions get worse as latency grows (was U3)
- FORUM, VERIFIED, same thread as P06: "when I increase the simulated latency even a little,
  those issues become much more noticeable".
- DOCS, VERIFIED. Photon: networked physics quality "will drop as a client's ping time
  increases".
  https://doc.photonengine.com/fusion/v2/manual/physics/physics-forecast
  Epic: higher latency or velocity "will degrade the quality of the physics replication".
  https://dev.epicgames.com/documentation/en-us/unreal-engine/networked-physics-overview
- Who: NETCODE, and partly unavoidable. The engine can only measure it honestly (G14.5).

### P18. Large mass ratios make joints and stacks jitter (was U4, source replaced)
- The "NVIDIA forum" quote was not found and is dropped.
- DOCS (Unity), VERIFIED: when one jointed mass is ten times the other, "the simulation can
  become jittery". Same link as P08.
- DOCS (PhysX 5.4.1 best practices), VERIFIED: for ropes or chains it suggests scaling inverse
  mass and inertia per joint, a workaround for the same weakness.
  https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/BestPractices.html
- STAFF (Unity, posted 2025-05-02 and edited 2025-05-07; the first run gave the edit date),
  VERIFIED: a direct solver is being built for "high mass ratios,
  stiff joints, and long constraint chains".
  https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988
- Who: ENGINE. Proof: G9.2, G12.2. Honest expectation: an iterative solver will still have a limit.

### P19. Characters on moving platforms jitter in multiplayer (was U5)
- FORUM (Unreal, 2026-02-17), VERIFIED: "Moving platforms and the jitteriness they cause over
  multiplayer is a common problem."
  https://forums.unrealengine.com/t/recommended-fix-for-moving-platforms-in-a-multiplayer-game/2700202
- FORUM (Unreal; thread opened 2025-11-14, replies up to 2025-11-19. The first run gave
  2025-12-19, which is the date every post in the thread was last edited), VERIFIED, with a
  cause: each character updates its moving base in
  its own tick, so another character's capsule can be one update behind.
  https://forums.unrealengine.com/t/characters-jitter-when-moving-into-each-other-on-a-moving-base/2686307
- FORUM (Unity Netcode, 2024-12-29), VERIFIED.
  https://discussions.unity.com/t/moving-platform-client-desync/1576356
- Who: NETCODE + GAME. ENGINE part: a character helper with one defined update order. Proof: G13.6.

### P20. Hard to see why physics misbehaved or desynced (was U6)
- MAINTAINER (Jolt, 2026-02-06), VERIFIED: his method for finding a desync is to "create huge log
  files" of every input on both machines and compare them with a text diff. Link in P10.
- THIRD PARTY (box3d-unity README), VERIFIED: it ships a "Collision Debugger window answering
  'why isn't this pair colliding?'" and replay "with divergence detection". This shows the need
  and that someone already serves it. https://github.com/Suvitruf/box3d-unity
- Who: ENGINE (tooling). Proof: G16.2, G16.3. Not unique.

### P21. Unity developers who say built-in physics is not enough (new)
- FORUM, VERIFIED (2026-10-21): one developer expects to "do something completely custom" for
  physics-focused games; another says "we have well and truly out grown PhysX for our project".
  Link in P18.
- Evidence against, VERIFIED, same forum (2026-07-08 to 2026-08-05): "Give Box3D at least five,
  more likely ten years"; alpha software should not be adopted; and stacking counts matter less
  than the ergonomics of callbacks, queries and collision control.
  https://discussions.unity.com/t/unity-needs-box3d/1730404
- Who: ENGINE + integration. Three or four posters are not a market. See question 2 below.

### P22. Fast or teleported bodies pass through level geometry (new)
- DOCS (PhysX 5.4.1; Unity's built-in physics is an older PhysX, so details may differ there),
  VERIFIED: sweep CCD "is a best-effort conservative advancement scheme" that
  drops leftover time. With speculative CCD, a body that the solver speeds up enough to pass
  entirely through an object within one step can tunnel.
  https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/AdvancedCollisionDetection.html
- DOCS (Jolt), VERIFIED: default motion is discrete; with its linear cast a fast-rotating long
  object can miss a collision "because it rotated through it". Link in P10.
- DEVELOPER, VERIFIED but cause unknown: R.E.P.O. v0.3.0 (2025-10-30) fixed revived players
  falling through the level. https://store.steampowered.com/news/app/3241660/view/1815034432870600
- Who: ENGINE, inside a documented envelope. Proof: phase 10.

### P23. A full capacity limit silently drops contacts (new)
- DOCS (Jolt API), VERIFIED: "Maximum amount of contact constraints to process (anything else will
  fall through the world)". https://jrouwe.github.io/JoltPhysics/class_contact_constraint_manager.html
- Who: ENGINE. Proof: G4.5, G8.6.

### P24. Replacing Unity's physics costs a project its components (new; a problem for this project)
- FORUM, VERIFIED (2026-03-05): to use Jolt in Unity a developer would have to "reimplement all
  the standard physics components" and change every raycast call. Link in P18.
- STAFF (Unity), VERIFIED: the backend API that would avoid this is "the internal ... protocol",
  with "no api guarantee". Details in COMPARISON.md.
- Who: integration. This is the main cost a Unity developer pays to adopt any outside engine.

## Removed or downgraded
- U4's "NVIDIA forum" source: not found. Replaced by documentation in P18.
- P09: kept, downgraded from a bug report to a planning note.
- P11: kept, but changed from "a bug" to "a documented design choice in Jolt".
- P06: reclassified from engine to mainly netcode after reading the replies and Photon's docs.
- Large piles as a developer problem: no developer source found. The potato clip shows a wish, and
  Box3D's README already says "Optimized for large piles of bodies". It stays a [REQ] of the
  brief, not a sourced problem.

## Evidence against the project as a whole
1. The co-op hit used as the model (R.E.P.O.) shipped on Unity with a simple networking library
   (VERIFIED, P01). Photon, the vendor, writes that the studio was happy with that setup; the
   studio's own quote on the same page is about struggling. That it used Unity's built-in
   physics is my INFERENCE: neither page names the physics engine.
2. Another physics co-op game (Roadside Research, 4 players) shipped with Photon Fusion's
   physics addon (VERIFIED). The interview records no physics-sync complaint; the one difficulty
   it mentions is peer-to-peer connections not always working smoothly. INFERENCE: it runs on
   Unity's built-in physics, which is what that addon networks.
   https://blog.photonengine.com/roadside-research-photon-fusion-co-op-multiplayer/
3. Half of the sourced problems (12 of 24) are mainly netcode, game-code or integration
   problems; 9 are engine-only (summary). This is my own sorting of my own list and not a
   sample; see the note under the summary.
4. VERIFIED: Epic's tutorial author says that for a co-op or casual game "resimulation is a bit
   overkill" at the moment (post 22, 2025-11-29; the words "at the moment" were dropped in the
   first version). He is speaking of Unreal's own resimulation, which is built for dedicated
   servers. Co-op games can and do use simpler models (link in P14).
5. VERIFIED: an engine by a well-known author (Box3D) already covers the engine-side items and has
   Unity bindings (COMPARISON.md).
6. NOT FOUND: any statement from the PEAK, Lethal Company or Content Warning developers about
   physics or netcode problems. Two searches found none (search log below). Absence is not
   evidence either way.
7. VERIFIED: Unity itself offers the rollback-style route for projects on its ECS stack: a
   stateless physics engine its manual calls "completely deterministic", and predicted physics
   in Netcode for Entities (COMPARISON.md).
8. VERIFIED: setting a body's state without waking it is an ordinary API in Rapier and Jolt (P06).
9. VERIFIED: Jolt's maintainer treats unvalidated snapshot loading as acceptable design (P11).
10. VERIFIED (added in the fix run; DEVELOPER, in an interview hosted by Unity, read in full):
    the programmers of LEGO Voyagers, a two-player physics co-op game released 2025-09-15, added
    online play on Unity's Netcode for GameObjects with PhysX (the article names NVIDIA PhysX;
    that it is Unity's built-in physics is a fair inference). They did this when the game was
    essentially finished, so the physics engine was never a choice for them, and this account
    says nothing about whether a studio would adopt another engine. They say they did
    not chase perfect determinism, let each client simulate locally and nudged objects toward network
    updates, and replaced physics with fixed trajectories for fast cases such as catapults.
    They advise others not to force full determinism in a casual co-op game. This is the first
    source found that names the physics engine of a shipped co-op game. It also counts as
    evidence FOR a problem: they say the physics-driven design made networking harder, and that
    physics alone was not reliable for the fast cases.
    https://unity.com/blog/light-brick-studio-lego-voyagers
11. VERIFIED (found by the fix run's second review; overview and architecture pages read in
    full): Photon ships "Quantum Friendslop", a sample game for its Quantum framework. It is a
    physics-heavy co-op game for up to 6 players with grab, carry and throw of props and of
    knocked-down characters, ragdolls that can be dragged by any limb, a rope bridge, a
    wrecking ball on a chain and stacked objects, all deterministic and in sync, playable in a
    browser and downloadable as a Unity project. It is the planned position of this project,
    already built as a starting point for developers, on someone else's engine. Limits: one
    player at a time holds a prop; it is a sample, not a shipped game; nothing was run by me.
    https://doc.photonengine.com/quantum/v3/game-samples/friendslop/overview

## The starter list's three questions, after Phase 0
1. Which of these do co-op developers rank highest? Not answerable from public sources. It is
   what the five questions in `docs/DECISIONS.md` are for.
2. What do they use today, and what would make them switch? The examples found use Unity with
   Photon (PUN or Fusion) or with Unity's own Netcode for GameObjects (LEGO Voyagers, added in
   the fix run). Nothing found shows a co-op studio wanting to switch physics engines.
3. Which problems are physics-engine problems? 9 of 24, by the table above.

## Search log for the NOT FOUND claims
Web searches run on 2026-12-01 (one pass each, English, standard search):
- "R.E.P.O. semiwork devlog physics multiplayer host client grab networking how it works"
- "PEAK game Aggro Crab Landfall networking physics Photon developer interview rope climbing sync"
- "Lethal Company Zeekerss Unity netcode for gameobjects physics items desync developer OR
  "Content Warning" Landfall networking physics talk"
- "Unreal Engine Chaos networked physics resimulation experimental beta production ready
  Network Physics Component 5.6 5.7"
- "Unity Netcode for GameObjects NetworkRigidbody physics limitations client prediction not
  supported documentation"
- "Photon Fusion 2 physics addon forecast physics client-side prediction PhysX
  non-deterministic documentation"
- "networked rope physics desync multiplayer Unity OR Unreal forum players tethered rope jitter"
- "PhysX documentation "mass ratio" joints large mass ratios jitter recommended guidance"
- "Unity multiplayer held object clips through wall pick up physics object jitter forum"
- "multiplayer player standing on moving platform physics vehicle jitter networked Unity OR
  Unreal character on moving ship desync"
Three more searches were run after the fresh-context review, aimed at the two NOT FOUND claims
that the differentiators depend on:
- "open source networked physics benchmark simulated latency jitter packet loss correction error
  rollback reproducible test harness physics engine" (extended search)
- "github netcode physics test lab measure misprediction correction distance latency packet loss
  Rapier OR Jolt OR Box3D rollback comparison"
- "Unity asset co-op carry object together multiple players physics grab system package
  networked "carry" two players heavy object"
Result: neighbors of the planned lab were found and are listed in COMPARISON.md section 5a. No
cross-engine lab with measured co-op scenarios and no packaged multi-player carry system turned
up. One pass each is still thin; repeat before relying on it.

**Fix run, 2026-12-01 (evening).** Eight more searches, all aimed at the claim that no public
lab measures physics engines under bad networks. "Extended" is the search tool's thorough mode.
1. "open source benchmark compare physics engines under network latency packet loss correction
   error rollback Rapier Jolt Box3D reproducible" (extended)
2. "networked physics test harness simulated latency jitter packet loss measure misprediction
   correction distance rigid body github" (extended)
3. "rollback netcode physics resimulation cost benchmark snapshot restore ticks per frame
   measured results 3D physics engine"
4. "Unity netcode libraries comparison benchmark rigidbody physics sync latency packet loss test
   Fusion FishNet Mirror Netcode for GameObjects"
5. "lightyear bevy avian physics client prediction rollback link conditioner latency jitter
   packet loss example"
6. "evaluation client-side prediction server reconciliation rigid body physics correction
   magnitude latency packet loss paper measurement study" (extended)
7. "co-op two players carry object networked physics test scenario latency packet loss measured
   results rope ragdoll benchmark"
8. ""networked physics" benchmark OR "test suite" OR "lab" deterministic physics engines
   determinism cross-platform comparison rollback open source 2026"

Opened and read in full because of these searches (described in COMPARISON.md sections 2 and
5a): the Jolt prediction and rollback showcase (discussion 1057); js-headless-physics-benchmarks;
unity-netcode-benchmark; the LEGO Voyagers interview; Klotho; Lightyear.

Listed by the searches and NOT opened: two gamedev.net threads on rollback and replay cost; a
write-up of the Mortal Kombat rollback talk; a Godot netfox discussion; a student report hosted
by WPI; a Scientific Reports paper on latency in a three-user VR task (about people, not
engines); three small Rust crates with rollback or determinism features (oxiphysics,
alice-physics, amari); pull requests in one game-engine project that time Rapier, Jolt and PhysX;
the Godot Rapier team's speed comparison of Rapier, Jolt, Box3D and Godot Physics; several
general network impairment tools. From their titles and search summaries none measures a
physics engine under network conditions, but that is a judgment from summaries (UNVERIFIED).

Result of the fix run: still NOT FOUND, now after ten searches aimed at the lab (two in the
first run, eight in the fix run). The neighbors are closer than the first run said, and closer
again than the fix run first wrote (COMPARISON.md section 5a). The searches are in English only
and one pass each. Repeat them when the lab work starts.

Corrections after the fix run's own second review:
- The count. The fix run first wrote "eleven searches". Of the first run's three later
  searches only two were aimed at the lab; the third was aimed at a Unity carry package.
- The carry package has had one search aimed at it, not two. Fix-run query 7 was about measured
  carry scenarios, not about a package.
- Query 5 named Lightyear's simulated link. The fix run then described Lightyear from its README
  alone and left that out. Its carry demo and link presets are now read (COMPARISON.md 5a).
- Not found by any search, but by the second reviewer looking at Photon's documentation menu:
  the Quantum Friendslop sample ("Evidence against" item 11). A search for the genre name in
  vendors' sample lists would have found it. That kind of search was not run for other vendors.

Pages seen and set aside: a Lethal Company mod named RagdollDesyncFix (its description is about
bodies that cannot be interacted with, a game-logic bug:
https://thunderstore.io/c/lethal-company/p/Zaggy1024/RagdollDesyncFix/).
