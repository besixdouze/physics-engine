# Physics Engine for Unity (`com.physics-engine.unity`)

The Unity side of the rigid-body engine of this repository: a native library (`phys_ffi`, written
in Rust) and a thin C# layer that calls it. The package name is a placeholder.

> **Status: an early check, not a product.** Bodies fall, spin and take pushes. **They do not
> collide**: they pass through each other and through everything else. There are no joints, no
> queries and no sleeping. Tested in the Unity editor 6000.3.9f1 on Windows x64 and nowhere else.

## What works today, and the test that shows it

The tests are in `Tests/` and run in the editor. `python integrations/unity/run_tests.py` (from
the root of the repository) builds the library, copies it into the package and runs all twelve.

| What | Test |
|---|---|
| A scene is moved by the native library: a component makes a world, components make bodies from their Transforms, the world steps once in every `FixedUpdate`, and the Transforms show what the library reports. Tilted bodies spin as Unity's own maths says, in Unity's left-handed axes | `AT_05_01_ASceneOfTiltedSpinsFollowsUnitysOwnMaths` |
| Nothing of the motion is worked out in C#: after every tick the package's world has the same state hash as a second world that the test drives itself, and every Transform shows that state | `AT_05_01_ThePushedSceneMovesAsTheLibrarySays` |
| A world whose tick is not Unity's fixed step is not made | `AT_05_01_ATickThatIsNotUnitysIsRefused` |
| A panic inside the library is an error status and not the end of the editor; that world is stopped ("poisoned") and others go on | `AT_05_02_AForcedPanicIsAnErrorAndTheEditorGoesOn` |
| A handle that is zero, random, of the wrong kind, of another world, or of a world or body that was destroyed is refused with `InvalidHandle` | `AT_05_02_BadHandlesAreRefused`, `AT_05_02_HandlesOfADestroyedWorldAreRefusedInItsPlace` |
| The C# structs have the byte layout of the library's | `AT_05_02_TheVersionAndTheLayoutOfEveryStruct` |
| 10,000 steps give the same state on Unity's main thread, on a managed thread and on a job worker thread | `AT_05_03_TenThousandStepsOnEachKindOfUnityThread` |
| The mass of the component is the mass of the body | `AT_05_04_TheMassOfTheComponentIsTheMassOfTheBody` |
| Scripts that are loaded anew while the game plays free every native world of the package, 72 times in a row, and the scene goes on **with new bodies** (see "When scripts are compiled while the game plays") | `AT_05_02_AScriptReloadFreesEveryWorldAndTheSceneGoesOn`, `AT_05_02_AScriptReloadFreesTheWorldsOfComponentsThatAreOff` |
| A world component that was never active gives no world, and says why | `AT_05_02_AWorldComponentThatWasNeverActiveGivesNoWorld` |

## What is not tested

- **A built player**, with Mono or with IL2CPP. Every test runs in the editor.
- Any platform but Windows x64, any Unity version but 6000.3.9f1. The library is built for
  Windows x64 only (`Plugins/x86_64/phys_ffi.dll`).
- A reload of the scripts while another thread is in a call on a world. The package tries 2,000
  times, a millisecond or more apart, so it waits **at least** two seconds for the call to end (on
  Windows it can be much longer), and otherwise says in the Console that the world was not freed.
- Play mode with "Reload Domain" switched off in the project settings: no test of the package runs
  so. A reviewer tried it by hand, and the worlds of the components were freed when Play ended. **A
  `PhysWorld` that a script of yours made and never disposed is not:** it keeps its place until the
  next reload of the scripts, and a process has 64 places.
- Burst-compiled callers.
- More bodies than the tests use (24), and how long a frame takes. The only timing is of the
  library alone, called from Rust (`docs/benchmarks/BENCHMARKS.md`, section 9): there a step of
  1,000 bodies through the C functions takes as long as without them, and reading all of them
  takes 0.014 ms. What a call from C# adds was not measured.

## Install (for a look, on Windows)

1. Unity 6000.3.9f1, and Rust as `rust-toolchain.toml` of the repository names it.
2. Run `python integrations/unity/run_tests.py`. It builds `phys_ffi` in release and copies
   `phys_ffi.dll` into `Plugins/x86_64/` of this package. **The library is not in git**, so the
   package does nothing before this step.
3. Open `integrations/unity/TestProject` (it has two scenes, see below). It takes this package
   by a `file:` line in its `Packages/manifest.json`; a project of your own can do the same.
   Only `TestProject` was tried.

**One editor at a time.** The test script starts its own editor on `TestProject`: close that
project in the Unity window before you run the script.

## The two components

**Physics Engine / World** (`PhysWorldBehaviour`). One native world. It is made in `Awake` (or
earlier, when a body asks for it) and freed in `OnDestroy`. In every `FixedUpdate` it makes one
step, reads every body in one call and writes position and rotation to the Transforms.

| Field | Meaning |
|---|---|
| `gravity` | m/s², default (0, -9.81, 0) |
| `tickNanos` | the tick in nanoseconds. 0: `Time.fixedDeltaTime` rounded to a nanosecond. Peers of one game must use the same number, so a networked game sets it: `1f / 60f` is 16,666,668 ns where 60 Hz written as nanoseconds is 16,666,667. A value more than 1,000 ns away from `Time.fixedDeltaTime` is refused and the world is not made |
| `substeps` | parts of a tick, default 4 |
| `maxBodies`, `maxShapes`, `maxPairs` | room that is taken when the world is made. A body or shape beyond it is refused; nothing is dropped silently |

Do not change `Time.fixedDeltaTime` while a world lives: the world keeps the tick it was made
with and would run at another speed than the game.

**Physics Engine / Body** (`PhysBodyBehaviour`). One body, made in `OnEnable` from the
Transform's position and rotation and from its fields, destroyed in `OnDisable`. A body that is
enabled again is a new body, at the Transform's pose of that moment.

| Field | Meaning |
|---|---|
| `world` | the world component. Without it the body is not made, and the Console says so |
| `bodyType` | `Dynamic`, `Kinematic` or `Static` |
| `mass` | kilograms, default 1. See "Mass" |
| `linearVelocity`, `angularVelocity` | the start velocities, in m/s and **radians** per second |
| `gravityScale`, `linearDamping`, `angularDamping` | defaults 1, 0, 0. (Unity's `Rigidbody` starts with an angular damping of 0.05) |
| `shapes` | sphere: radius in `size.x`. Box: half extents. Capsule: half height in `size.x`, radius in `size.y`, along the shape's Y axis. A number the kind does not use must be 0 |

- **The scale of a Transform is not used.** Sizes are metres as written in the list.
- **A new entry of `shapes` in the inspector starts with every number 0, also its rotation
  (0, 0, 0, 0), which is no rotation.** Set the rotation to (0, 0, 0, 1), give it a size and a
  density above 0. A shape the library refuses means the body is not made; the Console names
  the shape.
- After the body is made, the library owns the pose. A Transform you move by hand is put back
  at the next tick. (A call that sets a body's pose is not in this version.)
- `Handle`, `State` (position, rotation, both velocities, as the library reported them after
  the last tick) and `SetMass` are the body's API. A push: `world.World.ApplyImpulse(body.Handle,
  impulse, point)`, in kg m/s at a point of the world.
- **Unity's own physics does not see these bodies,** and they do not see it: a `Rigidbody`, a
  collider and `Physics.Raycast` know nothing of them.

### When scripts are compiled while the game plays

The editor then loads all scripts anew. **The motion does not survive that.** The package frees
its native worlds, each world component makes a new one, and **every body starts again from its
Transform as it is at that moment, with the velocities and the mass in its fields** (the start
velocities, not the ones it had). The Console gets one warning for each such reload, whatever the
number of bodies. A world component that is switched off at that moment has no world, and its
`Status` is `InvalidHandle`, until something asks for the world: when the component is switched on,
or right after the reload if a body of it is on (its world is then there again and `Status` is
`Ok`, although the component itself is still off). A `PhysWorld` that a script of yours made is
freed too: make it again. A world made through `Native` directly is yours alone: nobody frees it.
Only the editor loads scripts anew, so none of this happens in a built game.

### When a component has no world

`PhysWorldBehaviour.World` throws a `PhysException` with `InvalidHandle` on a component that was
never active, because Unity calls `OnDestroy` only on a component that was active once, so nobody
would free that world. Activate its GameObject first. It throws too after the component was
destroyed. In both cases `Status` is not `Ok`. (Outside play mode Unity calls neither `Awake` nor
`OnDestroy`: a world that an editor script takes from a component there is freed at the next
reload of the scripts. Pressing Play is such a reload only while "Reload Domain" is on.)

## Mass

- **The component's default is 1 kg, as `Rigidbody`'s.** The shapes then only say where the
  mass is: the centre of mass and the inertia are those of the shapes, scaled to that mass. A
  body with a mass and no shape has its centre at its origin and an inertia of 1 kg m² about
  each axis, as Unity gives a `Rigidbody` without a collider.
- **`mass` = 0 means "from the shapes"**: each shape weighs its volume times its density, which
  is the engine's own default. A sphere of radius 0.5 m at a density of 1000 kg/m³ then weighs
  523.6 kg, not 1.
- **A bad mass is refused.** A negative mass, one that is not a number, or one so small that
  its inverse is not a finite number (below about 3e-39 kg): the body is not made, or
  `SetMass` returns `InvalidArgument` and changes nothing. Unity turns a mass of 0 or less into
  1e-7 without a word; this package does not.
- A dynamic body with no shape and `mass` 0 has no mass: gravity moves it, and a push on it is
  refused (`Unsupported`).

## Errors

Every native call returns a `PhysStatus`; `Ok` is 0. **The package behaves the same in the
editor and in a player:**

- a method with a status to return returns it and never throws: `Step`, `CreateBody`,
  `CreateShape`, `DestroyBody`, `DestroyShape`, `SetMass`, `ApplyImpulse`;
- a `PhysException` that carries the status comes only where there is nothing to return it in:
  `new PhysWorld(...)`, `StateHash()`, `ReadStates()`, `LastError(...)`, `Dispose()`, and the
  property `PhysWorldBehaviour.World` while there can be no world;
- when a step fails, the world component writes **one** error to the Console, keeps the status
  in `Status` and steps no more. Its bodies stand still.

After `Panic` or `NonFinite` a world is poisoned: it answers `WorldPoisoned` to everything but
reading the states, reading the last error and being destroyed. Destroy the world's GameObject
and make a new one. `LastError` has the text of the panic.

## Handles

The `ulong` handles of this package are **good in one process only**. They say which world they
belong to, so the same body has another handle on another computer and after a restart.
**Never send a handle to a peer, save it, or put it into a hash.** To name a body across
computers use an id of your own (`PhysBodyDesc.userTag` carries one when you make bodies through
`PhysWorld` yourself; the body component sets it to 0).

## Threads

One call at a time for each world: a second call at the same moment returns `Busy` and does
nothing. Different worlds can be used from different threads. Two threads that **make** worlds at the
same moment can meet at the last free place of the 64: one of them gets `CapacityExceeded` although
the other's attempt then fails and the place is free again. Try again. A thread whose float settings are
not the default ones (rounding mode, flush to zero, denormals are zero) gets `FpEnvironment`
from every call that would change a world, because its results would differ from other
computers'.

## The two scenes of the test project

`integrations/unity/TestProject/Assets/Scenes`, made by `Assets/Editor/MakeScenes.cs`. They are
for the eye; the tests above do the measuring. In both, gravity is off and nothing collides: the
cubes hang in the air and spin.

**How far they were tried.** The build run of Phase 5 played both in the editor **without a
window** (`Assets/Editor/SceneCheck.cs`, which presses the button of U2 by calling its method)
and read the numbers quoted below from the log. Nobody had looked at the picture or clicked the
button with a mouse when this was written.

### Before the first time

1. Install **Unity 6000.3.9f1** with the Unity Hub (Installs, Install Editor; if the Hub does not
   offer this version, take it from Unity's download archive). Use this version and no other.
2. Install Rust and Python 3. In the root of the repository run
   `python integrations/unity/run_tests.py` and wait for the line `UNITY TESTS: PASSED` (several
   minutes; no Unity window may have this project open meanwhile). This builds the native library
   and puts it into the package. Without this step there is no native library and the scenes do
   not work.
3. In the Unity Hub: Add, "Add project from disk", and choose the folder
   `integrations/unity/TestProject` of the repository. Open it with 6000.3.9f1. If the Hub offers
   to open it with another version or to upgrade it, say no. The first opening takes some
   minutes.

### U1, tilted spins

1. In the Project window: `Assets`, `Scenes`, double-click **`U1_TiltedSpins`**.
2. Press the Play button at the top of the editor and look at the Game view.
3. You see four rows of two cubes. **Left, blue: bodies of this library. Right, orange: Unity's
   own `Rigidbody` cubes** with the same tilt and the same spin. (The colours come with Play;
   before it all cubes have the same pale colour.) Every cube has a red stick out of one face
   and a white stick out of another. Row 1 spins about the upward axis, row 2 about the axis to
   the right, row 3 about the axis into the screen, row 4 about an axis that is none of these.
4. **Correct:** in every row the two cubes turn the same way at the same speed, and their red
   and white sticks point the same way at every moment. The text at the top gives the
   difference of each row in degrees: about 0.005 after five seconds and about 0.03 after thirty.
   Its last line ends with a green "CORRECT so far". The Console (Window, General, Console) gets
   two white lines, "U1 after 250 ticks …" and "U1 after 1500 ticks …".
5. **Wrong:** a left cube turns the other way round, turns like the mirror picture of its
   neighbour, stands still, or runs ahead of or behind its neighbour; a red "WRONG" in the text;
   a red line in the Console that names "Physics Engine".
6. **Not wrong:** the difference grows slowly, by about 0.02 degrees in 1,000 ticks (20
   seconds). At that rate it passes the 2 degrees that the text allows after about half an hour
   (worked out from the rate, not waited for), and the text then says WRONG. It is the size of
   the known error of this engine's rotation step: a cube turns too little by about
   `(w h)^2 / 12` of its angle, with `w` the spin in radians per second and `h` a quarter of a
   tick (`docs/spec/MATH.md`, "Accuracy of the angle"). For the 2 rad/s of rows 1 to 3 that is
   0.029 degrees after 1,500 ticks, and for row 4 it is 0.033: the numbers the text shows. The
   fault this scene is for, a wrong axis or a mirrored turn, shows in the first second and is
   tens of degrees.
7. Press Play again to stop.

### U2, a forced panic

1. Open **`U2_ForcedPanic`** in the same folder and press Play.
2. You see two columns of three spinning cubes. **Left, blue: world A. Right, green: world B.**
   Each is a world of its own in the native library. At the top is a button, "Force a panic in
   world A".
3. Open the Console (Window, General, Console) and press its Clear button.
4. Click the button in the Game view once.
5. **Correct:** the left cubes stand still at once and stay still. The right cubes turn on. The
   text says "status of world A: WorldPoisoned. status of world B: Ok.", "The last call returned
   Panic (12)", "world A turned by 0.000 degrees", and a green "CORRECT so far". The Console has
   **exactly one red line**: "Physics Engine: phys_world_step returned WorldPoisoned (last error
   of the world: Panic, "phys_debug_force_panic: the panic that the host asked for"). The world
   of 'World A' steps no more." It also has two white lines that start with "U2:". The editor
   keeps running.
6. Click the button a second time. **Correct:** nothing changes; one more white line, "U2: press
   2: phys_debug_force_panic on world A returned WorldPoisoned (4)"; no new red line.
7. **Wrong:** the editor closes or freezes; the right cubes stop too; the left cubes turn on; no
   red line at all; or a new red line in every tick.
8. Press Play again to stop.

A red line that names `UnityEditor.Search.SearchDatabase` ("ArgumentOutOfRangeException") is the
editor's own. It came once in each run without a window, before the scene began to move, and has
nothing to do with the scene.
