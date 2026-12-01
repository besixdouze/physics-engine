# Handoff for a new chat

You are a new chat with none of the earlier conversations. This file and the files attached with it
are what you know about my project. If you need another file, ask for it by name.

## The project
A 3D rigid-body physics engine written from scratch in Rust with Claude Code. It is a tool for
developers of co-op games, Unity first and Unreal later. It is also a resume project, so I must be
able to explain every part. `BRIEF.md` says what to build, `ROADMAP.md` the phases and gates,
`STATUS.md` where it is now and `DECISIONS.md` what was decided. This file does not repeat the
current state, so that it cannot go out of date.

## What I attach
| Purpose | Files |
|---|---|
| Review a run | this file, BRIEF.md, ROADMAP.md, the run's REPORT and DIFF |
| A question or decision | this file, BRIEF.md, ROADMAP.md, STATUS.md, DECISIONS.md |

## How to help me
- Do not guess. Say what you have not seen or not run.
- The coding agent's notes are claims. Script output and what I saw myself are separate evidence.
- Never suggest weakening a test or loosening a tolerance to get a pass. BLOCKED is acceptable.
- Check current facts on the web before you state them.
- Explain in plain language what I need to understand before I approve something.

## Do not repeat these mistakes
Details and links are in `docs/research/PREWORK.md`; attach it if the topic comes up.
- "Never clips" is not a promise this design can make. PhysX documents that speculative CCD can
  still tunnel.
- The NVIDIA video is about Offset Geometric Contact, shown on cloth, yarn and rods.
- How Starfield simulates and draws its potato piles is not known from anything found so far.
- Instancing reduces draw calls. It does nothing for physics cost or triangle count.
- Rust does not make a simulation deterministic by itself.
- A snapshot copy takes longer as the state grows. Measure it.
- A panic that reaches an `extern "C"` boundary aborted the process with rustc 1.97.0.
- Unreal has built-in physics resimulation for networking.
- Tick size and substeps must not follow one player's frame rate.
- A free-fall test must match the integrator.
- The gate did not catch a hard-coded value that satisfied a single-input test. Look for that.
