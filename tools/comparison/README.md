# tools/comparison: outside engines on this project's tests and scenes

This folder runs the two kill tests of `docs/spec/ACCEPTANCE.md` section 2 (KT-2 and KT-3) on
other physics engines. It answers gate G2.7 of `docs/ROADMAP.md`. Results:
`docs/phases/phase-02/G2.7-RESULTS.md` and `docs/DECISIONS.md` D-028.

Since Phase 6 it also times the contact stage of Rapier and Box3D: see "The contact stage" below.
Results: `docs/benchmarks/BENCHMARKS.md` section 11.

It is **not** part of the engine. The root `Cargo.toml` excludes it, so no physics library
reaches the engine's workspace or its `Cargo.lock` (CLAUDE.md, "Never" 16). Nothing here is
used by the engine's tests.

## What is where

| Path | What it is |
| --- | --- |
| `kt/judge.py` | The pass rules of KT-2 and KT-3, once, for every engine. Its negative checks give the rules made-up traces that must be rejected. |
| `kt/driver.py` | The scenes, the inputs per tick, the rounding of KT-2 and the host loops of KT-3 part A. |
| `kt/run.py` | Runs both tests on one engine and prints every measured value. |
| `kt/summary.py` | Makes the tables of the results file from `results/*.json`. |
| `kt/extra.py` | One run outside the kill test's grid, labelled and not counted: KT-2 on Rapier with its solver iterations alone at 8 and 12. |
| `contacts/blocks.py` | Writes the blocks of 1,000 bodies of `docs/phases/phase-06/PLAN.md` section 6 as files. Stops if its pairs are not those of the plan run. |
| `contacts/run.py` | Times the contact stage of Rapier and Box3D on these files, in rounds, and writes one raw file. |
| `rapier/` | Harness for Rapier: its own Cargo workspace, `rapier3d = "=0.36.1"` from crates.io. `src/main.rs`: the kill tests. `src/bin/contacts.rs`: the times. |
| `jolt/` | Harness for Jolt Physics, release tag `v5.7.0` (commit `cf16769bb0ede9c45d57d06068ff0689e9702f5c`). |
| `box3d/` | Harness for Box3D, release tag `v0.1.0` (commit `8441b4a06d6d09dcfb0b0f704df4d847d1437b92`). `main.c`: the kill tests. `contacts.c`: the times. |
| `build_cpp.bat` | Builds the Jolt or the Box3D harness with the Visual Studio Build Tools. |
| `results/` | The report (`.txt`) and the numbers (`.json`) of the last run of each engine. |
| `target/` | Not in git: the two engines' sources, the C and C++ builds, logs. |

A harness is a thin shell. It builds bodies and joints through the engine's public API, steps,
and prints states as raw float bit patterns. It applies no force and no impulse of its own, and
it holds no scene and no rule. All three harnesses read the same commands.

## Run it

```
rem 1. engine sources (once)
git clone --depth 1 --branch v5.7.0 https://github.com/jrouwe/JoltPhysics tools/comparison/target/src/JoltPhysics
git clone https://github.com/erincatto/box3d tools/comparison/target/src/box3d
git -C tools/comparison/target/src/box3d checkout v0.1.0

rem 2. build (cmake, ninja and cl come from vcvars64.bat, called inside build_cpp.bat)
cargo build --release --manifest-path tools/comparison/rapier/Cargo.toml
tools\comparison\build_cpp.bat jolt
tools\comparison\build_cpp.bat box3d

rem 3. run
python -I tools/comparison/kt/judge.py
python -I tools/comparison/kt/run.py rapier
python -I tools/comparison/kt/run.py jolt
python -I tools/comparison/kt/run.py box3d
python -I tools/comparison/kt/extra.py
python -I tools/comparison/kt/summary.py
```

`build_cpp.bat` finds `vcvars64.bat` under the Visual Studio Build Tools and calls it in its
own `cmd` process, so the shell's PATH is not changed. From Git Bash, call the batch file by
its full Windows path: `cmd //c "$(cygpath -w "$PWD/tools/comparison/build_cpp.bat")" jolt`.

`run.py` runs the pass rules' negative checks first. If one fails, it runs no engine and
records nothing. Each run rewrites `results/<engine>.txt` and `results/<engine>.json`.

## The contact stage

```
cargo build --release --features timers --manifest-path tools/comparison/rapier/Cargo.toml
tools\comparison\build_cpp.bat box3d
python -I tools/comparison/contacts/blocks.py tools/comparison/target/blocks
python -I tools/comparison/contacts/run.py <raw file.csv> --rounds 5
```

The feature `timers` switches Rapier's own timers on (`rapier3d/profiler`). Without it the kill-test
harness is built, as in Phase 2. What each way of timing means is at the head of `contacts.rs` and
`contacts.c`. Jolt is not timed: it was not asked for.

## The harness commands

One command per line on stdin. Only `info`, `world`, `get` and `force` answer, with one line.

| Command | Meaning |
| --- | --- |
| `info` | Engine, version, and the defaults the harness leaves alone. |
| `world gx gy gz mult slop ccd candidate mode` | A new, empty world. `mult`: every solver count times 1, 2 or 4. `slop`: `default` or metres. `ccd`: `default`, `off` or `on`. `candidate`: which of the engine's constraints is the grabber. `mode`: `anchor` or `kinematic`. The Rapier harness also takes one more word, `iters=N`, used by `kt/extra.py` only. |
| `static hx hy hz px py pz friction restitution` | A static box. |
| `cube id side mass px py pz friction restitution` | A dynamic cube, sleeping disabled. |
| `step` | One tick of 1/60 s. |
| `get` | Every cube's position, rotation (x y z w), linear and angular velocity, as hex `f32` bits. |
| `set id p(3) q(4) v(3) w(3)` | Writes a cube's state, with the engine's "do not wake" option where it has one. |
| `grab gid cube ax ay az tx ty tz` | A grabber from the cube's local point `a` to the world target `t`. |
| `target gid tx ty tz` | Moves the grabber's world end. |
| `release gid` | Removes the grabber. |
| `force gid` | The joint force the engine reports, if it reports one. |

## Tick numbers

The state "at tick k" is the state after k steps. An input "at tick k" is applied to the state
at tick k, before the step that leads to tick k + 1.
