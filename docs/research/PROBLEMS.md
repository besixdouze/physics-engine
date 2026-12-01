# Developer problems this engine should solve

Starting list from research on 2026-11-30, done through web search excerpts and some fetched pages.
**Nothing here has been reproduced.** Phase 0 re-opens every link, looks for evidence for and
against, and may delete items.

Strength: **DEVELOPER** (maker of a shipped game) · **DOCS** (official documentation) ·
**MAINTAINER** (library author) · **ISSUE** (project issue tracker) · **FORUM** (one user's post) ·
**THIRD PARTY** (mod or project author) · **ARTICLE** (expert article, some of them old).

A forum post shows that something happens. It does not show how often.

## Sourced

### P01. Making physics smooth for the other players is hard
- DEVELOPER: Semiwork says they struggled with this for a long time on R.E.P.O.
  https://blog.photonengine.com/r-e-p-o-multiplayer-success-powered-by-photon/
- Engine answer: netcode readiness (BRIEF 5.4) plus the network lab. Proof: phase 14.

### P02. Grabbing behaved differently at different frame rates
- DEVELOPER: a R.E.P.O. patch note fixes grab rotation strength that varied with FPS.
  https://steamcommunity.com/app/3241660/allnews/
- Engine answer: grab runs only on fixed ticks. Proof: same inputs, same hash at any host FPS (G13.1).

### P03. Two players carrying one object jitter and fight each other online
- FORUM (Unreal): https://forums.unrealengine.com/t/carrying-a-physical-object-with-two-players-blueprint-replication-issues/2689786
- Engine answer: all grabbers solved together in one simulation. Proof: G13.2 and G14.5.

### P04. Only the player holding an object sees it flicker
- FORUM (Unreal 4.27): https://forums.unrealengine.com/t/replicating-a-physical-grabbing-system-and-jittery-movement-for-clients-grabbing-the-object/2725711
- Engine answer: correction API and a documented pattern. Proof: G14.5.

### P05. Replicated physics constraints desync
- FORUM (Unreal): https://forums.unrealengine.com/t/physics-constraint-replication/2691659
- Engine answer: joint state is part of snapshots and state sync. Proof: G12.4, G14.1.

### P06. An object at rest on the server jitters on the client
- FORUM (Unity with FishNet, July 2026): https://discussions.unity.com/t/jitter-in-fishnet-predictionrigidbody/1730149
- Engine answer: corrections keep resting bodies resting. Proof: G14.4.

### P07. With one machine in charge of physics, other players feel lag and stutter
- THIRD PARTY (mod author): https://github.com/Ian0526/NetworkingReworked
- Engine answer: support prediction or rollback. Proof: G14.5.

### P08. Ragdolls stretch or come apart, for example when spawned inside a wall
- DOCS (Unity): https://docs.unity3d.com/6000.3/Documentation/Manual/RagdollStability.html
- Engine answer: robust joint recovery. Proof: G12.3, G13.4.

### P09. A restored world drifts because part of the solver state was not saved
- ISSUE (another engine's tracker): https://github.com/nsgo-dev/game/issues/818
- Already addressed elsewhere: Jolt state recording; unified-box3d whole-world snapshots.
- Proof: G3.6, G14.1.

### P10. Rollback code must separately handle changes made outside the physics step
- DOCS (Jolt): saved state covers what the step changes; property changes are the caller's job, and
  restore has limits when bodies are added or removed.
  https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md
- Related FORUM: client rollback failing to get back in sync.
  https://github.com/jrouwe/JoltPhysics/discussions/1902
- Engine answer: the snapshot covers property changes, adds and removes. Proof: G14.1.

### P11. Restoring damaged or hostile state data can crash or corrupt memory
- ISSUE (Jolt, new at the time of research, not checked by me):
  https://github.com/jrouwe/JoltPhysics/issues/2264
- Engine answer: a validating, fuzzed loader. Proof: G14.3.

### P12. Snapshots that include collision meshes are too large for rollback
- MAINTAINER: Box3D's author said so about its internal snapshot when asked to expose it (August 2026).
  Check the current state. https://github.com/erincatto/box3d/issues/134
- Engine answer: static data referenced by ID and hash. Proof: G7.4, G14.2.

### P13. No single networking model fits every game
- ARTICLE (Gaffer On Games, older): lockstep suits small player counts and needs determinism that
  is hard across platforms. https://gafferongames.com/post/snapshot_interpolation
- ARTICLE: state synchronization is approximate and has to hide divergence.
  https://gafferongames.com/post/state_synchronization/
- Engine answer: support both and force neither. Proof: G14.5.

### P14. Re-simulating many ticks every frame may be too expensive
- ARTICLE (Meta developer blog, older, PhysX in Unity):
  https://developers.meta.com/vr/blog/networked-physics-in-virtual-reality-networking-a-stack-of-cubes-with-unity-and-physx/
- Engine answer: measure it honestly. Re-simulating only affected islands is an untested idea.
  Proof: G14.6.

## Not yet sourced: do not claim these until Phase 0 finds sources

Seen during research, but the link was not kept:
- U1. Networked ropes desync.
- U2. Held objects clip into walls or jitter.
- U3. Player collision prediction jitters more as latency grows.
- U4. PhysX guidance advises against large mass ratios (seen quoted on an NVIDIA forum).

No good source found, or only my own idea:
- U5. Players standing on moving carts and vehicles.
- U6. Developers cannot see why physics misbehaved (the reason for record, replay and debug drawing).

## Questions Phase 0 should help answer
1. Which of these do co-op developers rank highest?
2. What do they use today, and what would make them switch?
3. Which problems are physics-engine problems, and which belong to their netcode or game code? An
   engine alone cannot fix the second kind.
