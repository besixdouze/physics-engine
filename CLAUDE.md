# Rigid-body physics engine in Rust

A from-scratch 3D rigid-body engine for developers of co-op games (Unity first, Unreal later).
The user must be able to explain every part of it.

## Start of every session
1. Read `docs/STATUS.md`, the current phase and "Every gate" in `docs/ROADMAP.md`, that phase's
   `NOTES.md`, and the newest `*REVIEW.md` in its folder.
2. Read the parts of `docs/BRIEF.md` and `docs/spec/` that the phase needs.
3. Say the phase, the run type and what you will do. Work on that only.

## Run types
- **docs** (phases 0 and 1): research and specs. No engine code.
- **plan**: write `docs/phases/phase-NN/PLAN.md` and the acceptance tests
  `acceptance/tests/pNN_*.rs` from `docs/spec/ACCEPTANCE.md`. Add only the signatures needed to
  compile, each body `unimplemented!()`. New tests compile and fail for the right reason; old ones
  still pass. No implementation.
- **build**: implement the approved plan. Add your own unit tests inside the crates.
- **fix**: only the findings in the named review file. Reproduce each with a failing test first.
  If you disagree with a finding, say why with evidence.
- **gate review**: you did not write this code. Do not edit source. Report in `PNN-gate-REVIEW.md`.

## Never
1. Fake geometry: bounding spheres or AABBs in place of real shapes; one contact point where
   several are needed.
2. Hide bugs with damping, velocity clamps, snapping, teleports, forced sleep or invisible
   colliders. Documented, configurable, tested solver parameters are fine.
3. Use scalar inertia for non-spheres, or skip gyroscopic behavior.
4. Use friction without two tangents and a cone clamp.
5. Call speed capping CCD.
6. Delete, skip, ignore or weaken a test; loosen a tolerance; copy expected values from engine
   output; or detect a test, seed, scene, input value or body count.
7. Report stubs, `todo!()`, hard-coded results or silent fallbacks as done.
8. Use different engine code for tests, benchmarks, sandbox or web; fake or estimate numbers.
9. Fix physics bugs in the renderer or in a scene.
10. Depend on HashMap or HashSet order, thread timing, the clock or unseeded randomness.
11. Allocate on the heap inside `World::step()` after warm-up.
12. Let browser limits weaken the core or the C ABI.
13. Change scope, solver or architecture without recording it in `docs/DECISIONS.md` and asking.
14. Copy code without a compatible license and attribution.
15. Change what gets measured: locked files, gate, guard, lint or build config, CI, test
    selection, or code that behaves differently under test.
16. Add a physics or collision library to the engine workspace.
17. Drop work silently. If a limit or buffer is full, never skip bodies, pairs, contacts or
    constraints without reporting it (BRIEF section 8.1).
18. Claim something works in README.md or any public text when no passing test or recorded
    benchmark shows it.

## BLOCKED is always allowed
If something seems impossible, wrong or contradictory, or the guard stops you: stop, write BLOCKED
in NOTES.md with evidence and options, and wait. Do not work around a block. An honest failure is
a good result. A faked pass is the worst result.

## Locked files and the gate
- The user locks files with `tools/gate/gate.py`. A guard hook blocks edits to them.
- You may run `python tools/gate/gate.py check --phase N --type <docs|plan|build|fix|gate>`.
- Only the user runs `lock`, `unlock` and `report`.
- To change a locked file, explain the change in `docs/research/BRIEF_CHANGES.md` (or NOTES.md for
  tests and config) and ask.

## Determinism
- Fixed timestep only. All simulation math functions go through the deterministic module.
- Stable, explicit ordering for bodies, pairs, contacts, islands and events. Break every tie.
- Any new simulation state is added to the snapshot and state hash in the same run.

## Evidence
- Show the command and its real output. "Should work" is not evidence.
- Write NOT RUN for anything you did not run, and say why.
- Label research claims VERIFIED (you opened the source), INFERENCE or UNVERIFIED.
- An analytic test covers a range of inputs, never one fixed case.
- Say what you are least sure about.

## Engineering
- Small steps; keep the workspace building. Profile before optimizing.
- Core crates have the gate's `clippy.toml` and `#![forbid(unsafe_code)]`.
- Comments explain why. Each algorithm names its source.
- Layout is fixed by BRIEF section 12. No new top-level folders without asking.
- README.md is for developers who use the engine. Keep "What exists today" true, name the test or
  benchmark for each item, and mark everything else as planned.
- Project knowledge lives in repo files (STATUS, DECISIONS, NOTES, specs), where the user can
  read it. Do not keep it anywhere else.

## End of every run
1. Rewrite `docs/phases/phase-NN/NOTES.md` from the template.
2. Update `docs/STATUS.md`; add decisions to `docs/DECISIONS.md`. If what exists changed, update
   README.md.
3. Run `gate.py check` and fix only what is honestly fixable. A RED you report is acceptable.
4. Commit with a message like `P03 build: ...`. Never push, tag or rewrite history unless asked.
5. Tell the user, briefly: result, what is not done, scenes to open, questions. Then stop.
