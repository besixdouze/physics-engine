# Rigid-body physics engine (name not chosen yet)

A 3D rigid-body physics engine, written from scratch in Rust, for developers of co-op games.
Unity comes first, Unreal later.

> **Status: planning. There is no engine yet.** Nothing under "Planned" works today.

## What exists today

The project brief, the roadmap, the development rules and the scripts that check each
development run. There is no engine code.

## Planned (not built)

- Spheres, boxes, capsules and convex hulls, plus static triangle meshes for levels
- A fixed-step simulation designed to give identical results from identical inputs, with the
  tested platforms listed
- Saving and restoring the physics state for rollback, and session record and replay
- Grab, carry, rope and ragdoll tools for co-op games
- A Unity package (Windows first) built on a C interface; Unreal later
- A desktop viewer and a smaller web preview

## What it will not do

It does not do networking or play audio, and it is not a game engine. It reports what happened in
the simulation. Your game decides what to send, show and play.

## Install and use

There is nothing to install yet. This section will be written with the first Unity version
(roadmap phase 11) and tested by following it in a new project.

## Rules for this file

- "What exists today" lists only work that passed its phase gate. Each engine capability names
  the test or benchmark that shows it.
- Known limits sit next to the claim they limit.
- No "never clips", "deterministic" or "fast" without a test and the conditions it covers.

## Working on the engine

| File | What it is |
|---|---|
| `docs/prompts/PROMPTS.md` | Setup, the run loop and the prompts |
| `docs/BRIEF.md` | What to build |
| `docs/ROADMAP.md` | Phases and gates |
| `docs/STATUS.md` | Where the project is now |
| `CLAUDE.md` | Rules Claude Code reads every session |

## License

MIT OR Apache-2.0, at your choice (decided on 2026-12-08). The texts are in `LICENSE-MIT`
and `LICENSE-APACHE`.
