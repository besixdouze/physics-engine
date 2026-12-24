# Phase 5: the spike on Unity's physics backend API (G5.3)

Written by Claude Code in the Phase 5 build run, 2026-12-23. The plan is `PLAN.md` section 10; the
editors are those of D-050. Everything here was RUN on this PC unless a line says INFERENCE or NOT
RUN. The spike's files are outside the repository, in `D:\dev\phase-05-evidence\build\spike\`.
**No header of Unity's is in this repository**, and none was copied anywhere: the plugin is
compiled against the headers where Unity installed them.

## 1. The answer in short

The question (roadmap): "can a minimal native backend be registered and selected, what must it
implement, which versions work."

| Editor | Registered | Selected in the editor | Selected in the built Windows player | The result by the plan's rule |
|---|---|---|---|---|
| 6000.3.9f1 | yes | **no**: "unable to find SDK integration", in every arrangement | **no**: the player never selects at all | **No-go**: it registers and cannot be selected |
| 6000.7.1f1 | yes | **yes**, when the plugin has "load on startup" on (not at the first start after a fresh import) | **yes**, shipping and development build | **No go yet**: selected, but the size figure is at its limit and the list of commands is not complete (section 7) |

- What I expected in the plan was right for 6000.3.9f1: the editor chooses its backend before it
  loads native plugins.
- In 6000.7.1f1 that is changed: the log says "Selected backend (deferred post-plugins)".
- A backend that answers nothing is not harmless there: Unity runs on, says "Could not create
  Rigidbody actor" for the body, and **reports a ray hit with a distance that nobody wrote**
  (section 6).
- The go or no-go for each version is D-052 in `docs/DECISIONS.md`, accepted on 2026-12-23 (D-054).

## 2. The editors and the headers that were read

| Editor | Changeset | `Editor/Data/PluginAPI/IUnityPhysicsBackendSystem.h`, SHA-256 | That file and the 27 of `PhysicsBackend/`, joined in the order of their names, SHA-256 | Lines in the 27 |
|---|---|---|---|---|
| 6000.3.9f1 | 7a9955a4f2fa | f663cf90c25e4096801bc7adec1eb4203558084ea87c3634d3af6edc099e8af9 | 6242ac53babcc85a20574a77c2ce5f25161c621fc9e45847ad3127386b3061df | 4,646 |
| 6000.7.1f1 | d6f3d73be958 | 8e11f6a510013558ab96d6fa3122cd531adbf26345a04bf2db8aa9e6494720ea | 872e39558e9530f41365c1f243738de4e9d184dd984629b3a8fa9ec86e9e02e3 | 5,319 |

The first row's hashes are the plan's, read again and the same. **All 27 files differ between the
two versions.** Both editors have Windows player support with Mono. `TestProject` was never opened
with 6000.7.1f1.

A command is a number: a family in bits 26 to 29 and a place in the family's list. The counts, read
from `PhysicsBackend/PhysicsCommands.h` of each editor by `tools/names.py` (which reads the
installed file and copies nothing):

| Family | 6000.3.9f1 | 6000.7.1f1 |
|---|---|---|
| 1 SDK | 16 | 16 |
| 2 World | 23 | 23 |
| 3 Body | 49 | 53 |
| 4 Shape | 32 | 32 |
| 5 Query | 13 | 13 |
| 6 Joint | 29 | 29 |
| 7 Articulation | 94 | 96 |
| all | 256 | 262 |

Family 8 is named `kInternalReservedMask0` in 6000.3.9f1 and `kPhysXExtensionMask` in 6000.7.1f1.
No command of family 6, 7 or 8 came in any run.

## 3. What the spike is made of

All under `D:\dev\phase-05-evidence\build\spike\`:

| File | What it is |
|---|---|
| `plugin\spike_backend.cpp` | the plugin, one C++ file of 176 lines (141 without blank and comment lines) |
| `plugin\build.bat <editor version>` | compiles it with `cl` against that editor's installed headers |
| `plugin\out\<version>\p05_spike_backend.dll` | the plugin built for each editor |
| `unity\Assets\Editor\Spike.cs`, `unity\Assets\SpikeRun.cs` | the scripts, the same in both projects |
| `proj-6000.3.9f1\`, `proj-6000.7.1f1\` | one empty project for each editor (only the physics module) |
| `logs\` | Unity's log and the plugin's log of every run; the names are in the tables below |
| `tools\names.py`, `tools\count_lines.py` | give the logged numbers their names; count source lines |

**The plugin** registers a backend with the id 0x50303553 (the letters "P05S"; 1345336659 as the
number in `DynamicsManager.asset`), the name "P05Spike" and the feature `DynamicsSupport`. It
answers two commands: `SDK::GetIntegrationInfo` (without it nothing can be listed) and
`SDK::InitializeSdk` (with "true"). **Every other command gets "not handled"** and one line in the
plugin's log with its family, its number and how often it has come.

Two builds of the plugin were used. The second differs only in what it logs (the process id at the
start of every line and the process's command line once), added when two processes of 6000.7.1f1
wrote into one log:

| | `spike_backend.cpp` | DLL for 6000.3.9f1 | DLL for 6000.7.1f1 | Used for |
|---|---|---|---|---|
| first | 9e57740a83504b9dd50ce600678886075c8433f9f1b41b3db31936e509a03739 | c018ff79727b167fbd0ce23327ad9026548fd367c0a7e71fb1b53c2209d2689f | f5e99cc82c4bc0a965376d6b1502c6c63b2e25e22f4345e16a3caa3d798a5683 | every run in 6000.3.9f1; in 6000.7.1f1 the runs `2-list` to `4a-start` |
| second | 548be74318e6a6732fd9a1a5eebf0820fced915214ce6a472bd8681a03e44244 | 50a39672b9fe1712546442ed5ae09407f6eb07ad6645f50036408816ab176751 | 3522a160f0b497e4df398650ac39da088a654cd0248e9dc775522cc6f52b3386 | in 6000.7.1f1 every run from `4a-start2` on |

**Every editor run** is
`Unity.exe -batchmode -nographics -projectPath <the spike's project> -executeMethod Spike.<Name> -quit -logFile logs\<run>.log`,
with the plugin's log named by the environment variable `P05_SPIKE_LOG`. Every run ended with exit
code 0, but for the one named in section 9.

## 4. Steps 1 to 5 in 6000.3.9f1

| # | Run (`logs\6000.3.9f1-…`) | What the logs say |
|---|---|---|
| 1 | `1-list` | The plugin loads at its first call from C#. Its log: "IUnityPhysicsBackendSystem: there", `Register returned true`, then one command, `SDK::GetIntegrationInfo`. |
| 2 | `2-list` | "P05SPIKE list: GetIntegrationInfos gives 3 integrations, 256 bytes each": 0xdecafbad "None", 0xf2b8ea05 "PhysX", 0x50303553 "P05Spike". Unity itself: "[Physics::Module] Selected backend." "Name: PhysX" "Id: 0xf2b8ea05" "SDK Version: 4.1.2". **It is listed.** |
| 3 | `3a-select`, `3b-start` | `m_CurrentBackendId: 1345336659` is in `ProjectSettings/DynamicsManager.asset`. At the next start, line 122: "[Physics::Module] BackendSystem::Select was unable to find SDK integration with ID: -633095824. Falling back to Null backend implementation." then "Selected backend." "Name: None" "Id: 0xdecafbad". (The number in Unity's sentence is not the id that was set; it is quoted as printed.) |
| 4 | `4a-preload`, `4a-start` (plugin in `Assets/Plugins/x86_64`, "load on startup" on) | The same sentence at line 122, and only **after** it, at line 130: "Preloading 1 native plugins for Editor in 0.60 ms." The editor chooses first and loads plugins second. |
| 4 | `4b-preload`, `4b-start` (plugin in a package, `Packages/com.p05.spike`, "load on startup" on) | The same: line 122 the sentence, line 130 "Preloading 1 native plugins for Editor in 0.72 ms." |
| 5 | `5a-build`, `5b-Player` (Mono, x86_64) | "Build Finished, Result: Success"; the plugin is in `Build\SpikePlayer_Data\Plugins\x86_64\`. The player's log has "[Physics::Module] Initialized fallback backend." "Id: 0xdecafbad" and **no "Selected backend" line at all**. The plugin saw one command (`GetIntegrationInfo`). Exit code 0. |
| 5 | `5c-build`, `5c-Player`; `5d-builddev`, `5d-PlayerDev` (a development build, to get more log) | The same in both. The script asks Unity which backend it runs with: "P05SPIKE run: the backend Unity runs with: id 0xdecafbad, name \"None\"". File version of the players' `UnityPlayer.dll` and `SpikePlayer.exe`: product version "6000.3.9f1 (7a9955a4f2fa)", file version 6000.3.9.8034645. |

**6000.3.9f1: registered, listed, and not selectable, in the editor and in the player.** Steps 6
and 7 need a selected backend and have nothing to run on here.

## 5. Steps 1 to 5 in 6000.7.1f1

| # | Run (`logs\6000.7.1f1-…`) | What the logs say |
|---|---|---|
| 1, 2 | `2-list` | The plugin loads and registers. "GetIntegrationInfos gives 3 integrations, **312 bytes each**": "None", "PhysX", "P05Spike". Unity: "[Physics::Module] Selected backend (deferred post-plugins)." "Name: PhysX". |
| 3 | `3a-select`, `3b-start` (plugin loaded only at its first call) | Line 140: "[Physics::Module] BackendSystem::Select was unable to find SDK integration with ID: -636051072. Falling back to Null backend implementation." "Selected backend (deferred post-plugins)." "Name: None". |
| 4 | `4a-preload`, `4a-start`, `4a-start2` (plugin in `Assets/Plugins/x86_64`, "load on startup" on) | **Selected.** Lines 140 to 145: "[Physics::Module] Selected backend (deferred post-plugins)." "Name: P05Spike" "Id: 0x50303553" "SDK Version: 0.0.0" "Integration Version: 0.0.1" "Threading Mode: Multi-Threaded". The script: "the backend Unity runs with: id 0x50303553, name \"P05Spike\"". At the end: "Cleanup current backend." "Id: 0x50303553". |
| 4 | `4b-start`, `4b-start2` (plugin moved into a package, `Packages/com.p05.spike`, "load on startup" on) | First start after the move: "unable to find SDK integration … Falling back", "Name: None". **Second start: selected**, the same six lines as above. |
| 4 | `4c-fresh1`, `4c-fresh2` (the project's `Library` folder moved away, so that Unity imports everything anew) | First start: "unable to find …", "Name: None". **Second start: "Name: P05Spike".** |
| 5 | `5c-build`, `5c-Player` (Mono, x86_64; built with the plugin in `Assets/Plugins`) | "Build Finished, Result: Success." The player's log, at its first start: "Initialize engine version: 6000.7.1f1 (d6f3d73be958)", then "[Physics::Module] Selected backend (deferred post-plugins)." "Name: P05Spike" "Id: 0x50303553"; "P05SPIKE run: Unity 6000.7.1f1, WindowsPlayer, development build: False"; "the backend Unity runs with: id 0x50303553, name \"P05Spike\"". Exit code 0. |
| 5 | `5d-builddev`, `5d-PlayerDev` | The same, with "development build: True". |

What follows from the three rows of step 4 (the first sentence RUN, the second INFERENCE): the
editor of 6000.7.1f1 selects the plugin's backend only if the plugin was already imported with
"load on startup" when the editor starts. So **the first start of the editor on a fresh copy of a
project runs with the "None" backend**, with one line in the log and nothing else; from the
second start on it is ours. The built player does not have this: it selected at its first start.

Each editor start also starts a helper process of Unity's ("AssetImportWorkerHW0" in its command
line), which loads the plugin too and sends the same 11 start commands (21 calls in all).

## 6. Step 6: one falling body, one collider, one ray in each tick (6000.7.1f1)

The script makes a floor (`BoxCollider`), a ball at y = 3 (`SphereCollider`, then `Rigidbody`) and
calls `Physics.Raycast` straight down from y = 10 in every `FixedUpdate`, for 120 ticks. Runs:
`6a-Player` (the shipping player, with `P05_SPIKE_SCENE=1`) and `6c-editor` (play mode in the
editor, `Spike.Play`).

**The commands, in the order of their first coming** (`python tools\names.py 6000.7.1f1 <log>`):

| # | Command | Player `6a`: times | Editor `6c`: times | When (INFERENCE from the order and the counts, not traced call by call) |
|---|---|---|---|---|
| 1 | `SDK::GetIntegrationInfo` | 1 | 1 | at `Register` |
| 2 | `SDK::InitializeSdk` | 1 | 1 | when the backend is selected |
| 3 | `SDK::SetErrorVerbosityLevel` | 4 | 6 | start |
| 4 | `World::CreateWorld` | 1 | 1 | start |
| 5 | `World::SetScratchBufferChunkCount` | 4 | 6 | start |
| 6 | `World::SetGravity` | 3 | 5 | start |
| 7 | `World::SetBounceThreshold` | 3 | 5 | start |
| 8 | `SDK::GetDefaultMaterial` | 6 | 9 | start, and for each collider |
| 9 | `SDK::SetMaterialConfiguration` | 2 | 5 | start |
| 10 | `SDK::SetMaterialCombineModes` | 2 | 5 | start |
| 11 | `SDK::SetImprovedPatchFrictionEnabledGlobal` | 2 | 5 | start |
| 12 | `Shape::CleanupIgnoredColliders` | 2 | 9 | start (editor), and at the end |
| 13 | `Shape::CreateShape` | 4 | 4 | the two colliders |
| 14 | `World::CreateBody` | 6 | 6 | the two colliders and the `Rigidbody` |
| 15 | `Body::AttachShape` | 4 | 4 | the two colliders |
| 16 | `Shape::GetFilterData` | 8 | 8 | the two colliders |
| 17 | `Shape::SetFilterData` | 8 | 8 | the two colliders |
| 18 | `Shape::SetContactOffset` | 4 | 4 | the two colliders |
| 19 | `World::GetLastSimulationStats` | 0 | 120 | once a tick, in the editor and in a development player (`5d`: 120), not in the shipping player |
| 20 | `Query::RayCast` | 120 | 120 | once a tick |
| 21 | `SDK::ShutdownSdk` | 1 | 1 | end |
| | all | 186 | 333 | |

**`World::Simulate` never came**, in 120 ticks of the player and of the editor, and no command
that reads a body's pose. With a world and a body that were never made (their creation was "not
handled"), Unity does not ask to step them.

**What Unity does when every command is "not handled":**

- **It runs on.** Player and editor go through all 120 ticks and end with exit code 0. There is
  no fall back to PhysX and no line that says a command was not handled.
- **One kind of error line**, twice, when the `Rigidbody` is added: "Could not create Rigidbody
  actor. Are you using too many Colliders or Rigidbodies in your scene?"
  (`Modules\Physics\Rigidbody.cpp` line 187). Nothing is said for the two colliders.
- **The body does not exist for the script:** `Rigidbody.position.y` reads 0 (the object was put at
  y = 3) and the velocity 0, in every tick.
- **The ray cast returns "hit" with a distance nobody wrote.** In the player: "tick 1: … the ray
  hit nothing", "tick 2: … the ray hit at distance 6.908401E-43", and from tick 3 on "the ray hit
  at distance 2.368194E-43"; in the editor "5.058687E-43", "4.591214E-41", "1.079E-43". These are not distances: they are whatever was in
  the memory of the answer (INFERENCE from the values; the plugin writes nothing there). So Unity
  does not look at "not handled" for a ray cast, and a backend that leaves a query unanswered gives
  a game wrong hits without any error.

## 7. Step 7: what a body, a collider and a ray cast need, and the size figure

**The list is a lower bound.** It is the 21 commands of section 6: what Unity sends *until* a
creation is refused. What Unity would send to a world and a body that exist cannot be seen with a
plugin that answers nothing, and the plan fixes the plugin so (step 1). By the names in the header
(INFERENCE, not seen in any log) a working backend must answer at least `World::Simulate`, a read
of the pose (`Body::GetPose`), and the destroying of what it made (`World::DestroyBody`,
`Shape::DestroyShape`, `World::DestroyWorld`).

| Command (seen) | What it asks (INFERENCE from the name and the header's comments, but for the first two) | This engine |
|---|---|---|
| `SDK::GetIntegrationInfo`, `SDK::InitializeSdk`, `SDK::ShutdownSdk` | id, name, features; start; end | nothing to do in the engine (the spike's plugin answers the first two) |
| `SDK::SetErrorVerbosityLevel` | how much the backend logs | no such setting; can be taken and ignored |
| `World::CreateWorld` | a world | has it: `phys_world_create` (AT-05-01) |
| `World::SetScratchBufferChunkCount` | PhysX's scratch memory | not planned; can be taken and ignored |
| `World::SetGravity` | gravity, after the world is made | gravity is set when the world is made (`PhysWorldDesc.gravity`); **no call changes it later**, in Rust or in C |
| `World::SetBounceThreshold` | the speed below which nothing bounces | **not built** (no contact solver yet; roadmap Phase 8) |
| `SDK::GetDefaultMaterial`, `SDK::SetMaterialConfiguration`, `SDK::SetMaterialCombineModes` | materials as objects of their own, and how two are combined | friction and restitution are numbers on a shape (`PhysShapeDesc`), stored and not yet used; combine rules are planned (BRIEF line 132), **not built** |
| `SDK::SetImprovedPatchFrictionEnabledGlobal` | a switch of PhysX's friction model | not planned; can be taken and ignored |
| `Shape::CreateShape`, `Body::AttachShape` | a shape, then its body | has it, as one call: `phys_shape_create` makes a shape on a body (sphere, box, capsule; a hull is `Unsupported` in ABI 1.0) |
| `World::CreateBody` | a body; also sent for a collider without a `Rigidbody` | has it: `phys_body_create` (static, kinematic, dynamic) |
| `Shape::GetFilterData`, `Shape::SetFilterData`, `Shape::CleanupIgnoredColliders` | collision layers, and pairs that ignore each other | planned (BRIEF line 134: "Collision layers and filters"), **not built** |
| `Shape::SetContactOffset` | PhysX's contact offset | no such number today; whether the narrow-phase of Phase 6 gets one is not decided |
| `World::GetLastSimulationStats` | counts of the last step, for the editor's statistics | `PhysStepReport` has the counts this engine has |
| `Query::RayCast` | a ray cast | has it in Rust (`World::ray_cast`, Phase 4); **not in the C interface 1.0**, which has no query call |

Nothing on this list is an articulation, a joint or a command of PhysX's extension family. Some
are PhysX's own tuning (scratch buffer, patch friction, contact offset): an adapter can take them
and do nothing, and what a game then loses is not known.

**The size figure**, with the rule fixed in the plan before the spike (D-049 d, `PLAN.md` section
10), counted by `tools\count_lines.py` at commit dc3c111 (the core crates and `phys_ffi` have not
changed since):

- `E` = source lines of `phys_math` (1,607), `phys_collision` (1,528), `phys_dynamics` (387) and
  `phys_world` (3,321): **6,843**. `E / 4` = **1,710.75**.
- `phys_ffi` as built: 930 source lines in 14 functions, **66.4 lines a function**.
- The spike's plugin: 141 source lines.
- With the 21 commands that were seen: `A` = 21 x 66.4 + 141 = **1,536**. That is inside the
  limit, by 174 lines: room for **two more commands, not three** (23 commands give 1,669; 24 give
  1,735).
- With the five more that a working backend must answer by the header's names (INFERENCE): 26
  commands, `A` = **1,868**, over the limit by 157 lines.

So the figure is **not shown to hold**: it holds only for a list that is known to be too short.

How the lines are counted, since the plan's 6,652 had no written rule: not blank, not only a
comment, no item under `#[cfg(test)]`, no file that is a test module (three files). At the plan's
commit this rule gives 6,641, and 6,649 if helper items under `#[cfg(test)]` outside a test module
are left in; the plan said 6,652. **I could not get the plan's exact number**; the difference is 3
to 11 lines and changes nothing above. (My first version of the script counted the three test
files as source and gave 9,007; that number was wrong and is used nowhere.)

## 8. Go or no-go, for each version

The plan's rule: go needs all three of (1) selected in the editor **and** in the built Windows
player on a version you are willing to use, (2) `A <= E / 4`, (3) nothing on the list of step 7
that this engine does not plan. "A step that could not be done is NOT RUN, and then there is no
go."

- **6000.3.9f1: no-go.** It registers and cannot be selected, in the editor (three arrangements)
  and in the player (shipping and development). This is the version `TestProject` and the Unity
  tests are on.
- **6000.7.1f1: no go yet, by the rule.** (1) holds, if you are willing to use Unity 6.7, with
  the two conditions of section 5 ("load on startup", and not at the first start after a fresh
  import). (3) holds for what was seen: nothing asked is outside the brief, though seven of the 21
  ask for things that are planned and not built (the bounce threshold; the three about materials
  and how they combine; the two about filter data; the ignored pairs), and one for a call the
  engine lacks (gravity after creation).
  (2) is not shown: it holds for the 21 commands seen and fails with the five that must come
  after them. Step 7's list could be made only as far as a plugin that answers nothing lets Unity
  go.

What would settle it, if you want it settled (not done: it is past the seven steps): a plugin
that answers `CreateWorld`, `CreateBody` and `CreateShape` with handles of its own, so that Unity
goes on to step and to read; the log then holds the whole list for this scene. My advice is to do
that not now but in Phase 11 (Unity alpha 0.1, after the contact solver of Phase 8), because
until then a backend of ours could not hold a ball on a floor in any case, and to keep the
package of this phase, which needs none of this (`FFI.md` 10).

## 9. What was not run, and the limits of what was

- **NOT RUN: the file version of the 6000.7.1f1 players.** The one PowerShell line that would have
  read it was refused by the guard (it read a path in it as a protected name), and I dropped it
  under D-051 point 2. The build is named by the player's own log instead: "Initialize engine
  version: 6000.7.1f1 (d6f3d73be958)".
- **NOT RUN: an IL2CPP player**, any platform but Windows x86_64, an editor with a window (every
  run was `-batchmode -nographics`), and any other version of Unity. Unity 6.6 (the plan's
  6000.6.3f1) is not installed; D-050 put 6000.7.1f1 in its place.
- **NOT RUN: the 6000.7.1f1 player built with the plugin in a package.** Both players were built
  while the plugin was in `Assets/Plugins`.
- **Not looked at:** on which thread each command comes ("Threading Mode: Multi-Threaded" is all
  the log says), and what the 312 bytes of an integration's record hold beyond the id, the name
  and the description.
- **One run did not end by itself**, by a fault of my script and not of Unity: the first play-mode
  run in the 6000.7.1f1 editor (`6b-editor`). That editor enters play mode without loading the
  scripts anew, so my watcher was never started; the scene ran to tick 30,060 until I stopped the
  process (the one I had started) by its id. Its logs are kept; the run was repeated with the
  watcher fixed (`6c-editor`), and that one ended by itself with exit code 0.
- The spike says nothing about speed, about correctness of any physics, or about how much work
  the 241 commands that never came would be.

## 10. What I am least sure about

1. **The size figure's list.** 21 is what was seen; 26 is my reading of names in a header. The
   true number for this small scene could be higher than 26: a `Rigidbody` that exists is likely
   asked for its mass, its damping, its flags and its velocity as well.
2. **Why the first start after an import fails.** I saw it three times (`3b`, `4b-start`,
   `4c-fresh1`) and explain it by the order of import and preload; I did not look for Unity's own
   word on it.
3. **Whether 6000.7.1f1 behaves like this in an editor with a window**, and whether later 6.7
   patches keep it. The headers say they are "subject to rapid change", and all 27 changed between
   the two versions I read.
