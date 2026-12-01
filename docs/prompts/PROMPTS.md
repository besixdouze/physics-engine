# Prompts and routine

## Part 1. One-time setup

You need Python 3.9+, git and Rust. On macOS and Linux you may need `python3` where this says `python`.

1. Unzip the kit. Open a terminal in the `physics-engine` folder.
2. `git init`, then `git add -A`, then `git commit -m "starter kit"`.
3. Next to the project (not inside it), make a folder named `gate-trusted` and copy
   `tools/gate/gate.py` into it.
4. `python tools/gate/selftest.py`. Every line must say PASS. If one fails, send me the output.
5. If your system has no `python3` command (common on Windows), change `python3` to `python` in
   `.claude/settings.json` now, and commit.
6. `python ../gate-trusted/gate.py lock --root .`
   Write the LOCK CODE down outside the project. Then commit.
7. Update Claude Code. The guard needs 2.1.295 or later; Fable 5.2 on Max needs 2.1.321 or later.
8. Start Claude Code inside the `physics-engine` folder. Run `/context all` and check that
   `CLAUDE.md` is listed under Memory files. Claude Code reads it by itself, so you never paste it.
   `README.md` is for people.

## Part 2. How every phase runs

    Phases 0 and 1 (documents):
      docs run -> report -> chat review -> fix runs -> you approve

    Phases 2, 17 and 18:
      build run -> report -> chat review -> fix runs -> gate review -> final report -> you approve

    Phases 3 to 16:
      plan run -> report -> chat review of the TESTS -> you lock them
      -> build run -> report -> chat review -> fix runs
      -> gate review (new session, other model) -> final report -> you check scenes -> you approve

Use a **new Claude Code session for every run**. The files carry the memory, not the chat.

### Making a report (you run this, not Claude Code)

    python ../gate-trusted/gate.py report --root . --phase 3 --type build --diff

`--type` is `docs`, `plan`, `build`, `fix` or `gate`. In `docs/phases/phase-NN/` you get
`PNN-run-MM-REPORT.md` and `PNN-run-MM-DIFF.md`. Fill in section 9, then upload both for review.

### After a chat review
Save the reply as `docs/phases/phase-NN/PNN-run-MM-REVIEW.md` (same numbers as the report).

### Locking approved tests (after reviewing a plan run)

    python ../gate-trusted/gate.py lock --root .
    git add -A
    git commit -m "P03 tests approved"

Read the list `lock` prints. Every line must be something you expected. Write down the new code.

### Approving a phase

    python ../gate-trusted/gate.py lock --root .
    git add -A
    git commit -m "P03 approved"
    git tag phase-03-approved

### Changing a locked file
If you accept a proposed change: edit it yourself, or run
`python ../gate-trusted/gate.py unlock <path> --root .`, let Claude Code make exactly that change,
review it, then `lock` again.

## Part 3. Model and effort

| Work | Model | Effort |
|---|---|---|
| Phases 0 to 16: docs, plan, build and fix runs | Fable 5.2 | xhigh |
| Phases 17 and 18 | Opus 5.5 | high |
| Gate reviews | A new session with the model that did NOT build it | xhigh |
| Fable limit used up | Opus 5.5 | xhigh. Do not lower the effort to save time on engine code |
| Report reviews in chat | The strongest model you have | high or more |
| Everyday questions | Sonnet 5.5 | default |

**Use `max` only** (one session, then go back):
1. a bug survived two fix runs;
2. a second look at the solver decision in phase 8;
3. a determinism mismatch you cannot locate.

`max` is not the default on purpose: Anthropic's guidance says it often adds little over `xhigh`
and can overthink. Leave ultracode off; these runs already add independent review.
If usage becomes the bottleneck, drop phases 2, 11 and 16 to `high` first.

**Limit resets** restore usage. They do not improve answers. Check Settings > Usage to see which
kind you have and when they expire. A used reset cannot be undone. Keep them for a long run that a
limit would interrupt.

---

## Prompt 0. Phase 0: research (paste into Claude Code)

You are the lead architect for my 3D rigid-body physics engine in Rust. It is a tool for game
developers, mainly for co-op games in Unity and later Unreal. It must solve real problems they have.

This is Phase 0, a docs run: research and problem validation. Write no engine code.

Read CLAUDE.md, README.md, all of docs/BRIEF.md, docs/ROADMAP.md, docs/research/PROBLEMS.md,
docs/research/PREWORK.md and docs/guardrails/GUARDRAILS.md. Look at
docs/references/potato-pile.png and read docs/references/ogc-video-transcript.txt. If you cannot
read a file, tell me. Do not guess. PREWORK.md is earlier chat research: treat each claim as
unverified until you have opened its source (gate G0.7).

The repository layout is fixed. Use these exact paths. Do not invent new top-level folders.

```
physics-engine/
├── CLAUDE.md                    rules Claude Code reads every session            [locked]
├── README.md                    for developers: what exists today and how to use it
├── LICENSE-MIT, LICENSE-APACHE  [PROPOSED]
├── Cargo.toml, Cargo.lock       Rust workspace (from phase 2)
├── rust-toolchain.toml          pinned toolchain (from phase 2)                  [locked]
├── .claude/settings.json        runs the file guard                              [locked]
├── .github/workflows/ci.yml     checks on each platform (from phase 2)           [locked]
├── crates/
│   ├── phys_math/               vectors, quaternions, matrices, AABB, mass, deterministic math  (core)
│   ├── phys_collision/          broad-phase, narrow-phase, manifolds, CCD, queries              (core)
│   ├── phys_dynamics/           bodies, solver, joints, islands, sleeping                       (core)
│   ├── phys_world/              public API, fixed step, events, snapshots, state hash           (core)
│   ├── phys_toolkit/            grab, carry, rope, ragdoll, character helper [PROPOSED]         (core)
│   ├── phys_ffi/                C ABI (cdylib)
│   └── phys_wasm/               browser bindings
├── acceptance/                  tests approved BEFORE the code is written        [locked]
│   ├── Cargo.toml               package phys_acceptance
│   ├── src/lib.rs               required by Cargo; stays almost empty
│   └── tests/
│       ├── pNN_name.rs          NN = phase number
│       └── support/             independent oracles and helpers, new files per phase
├── apps/
│   ├── sandbox_desktop/         debug viewer, test scenes, showcase
│   └── sandbox_web/             limited browser preview
├── integrations/
│   ├── unity/                   Unity package, C# wrapper, samples
│   └── unreal/                  after 1.0
├── tools/
│   ├── gate/                    gate.py, gate.json, selftest.py, lock file       [locked]
│   ├── guard/                   protect_files.py                                 [locked]
│   ├── bench/                   benchmark runner
│   ├── netlab/                  simulated latency, jitter and packet loss
│   └── comparison/              separate Cargo workspace; the only place other engines are allowed
└── docs/
    ├── README.md                map of this folder
    ├── BRIEF.md                 what to build                                    [locked]
    ├── ROADMAP.md               phases and gates                                 [locked]
    ├── STATUS.md                where the project is now
    ├── DECISIONS.md             every design choice and why
    ├── CHAT_HANDOFF.md          attach this when starting a new chat about the project
    ├── research/                PROBLEMS.md, PREWORK.md, RESEARCH.md, COMPARISON.md,
    │                            BRIEF_CHANGES.md
    ├── spec/                    ARCHITECTURE.md, MATH.md, DETERMINISM.md, NETCODE.md, FFI.md,
    │                            ACCEPTANCE.md [locked]
    ├── benchmarks/              BENCHMARKS.md and raw results
    ├── guardrails/              GUARDRAILS.md
    ├── prompts/                 PROMPTS.md
    ├── references/              potato-pile.png, ogc-video-transcript.txt
    └── phases/
        ├── _template/           PLAN.md, NOTES.md
        └── phase-NN/
            ├── PLAN.md                   what this phase will do
            ├── NOTES.md                  Claude Code's account of the latest run
            ├── PNN-run-MM-REPORT.md      the file I upload for review
            ├── PNN-run-MM-REVIEW.md      the review I save back here
            ├── PNN-run-MM-evidence.json  machine copy of the results
            ├── PNN-run-MM-DIFF.md        optional source diff
            ├── PNN-gate-REVIEW.md        findings of the gate review run
            └── logs/                     full command output (not committed)
```

Ask me your questions together, at the start. At minimum: my computer's specs and operating
system, the first target platforms, my Unity version, whether I have Unreal installed, and how
many hours a week I can give this.

How to work:
- Use primary sources. Mark each important claim VERIFIED (you opened the source), INFERENCE or
  UNVERIFIED. Never present memory or a search snippet as verified. If you cannot open a source,
  say so.
- Look for evidence against the project, not only for it. "Stop" or "change direction" is an
  acceptable result.
- Challenge my brief: contradictions, untestable requirements, wrong math, missing features.
  Rederive every formula in section 9 yourself. BRIEF.md is locked, so put proposed changes in
  docs/research/BRIEF_CHANGES.md with reasons.
- Explain key ideas in plain language as well as math.

Deliverables:
1. docs/research/PROBLEMS.md: re-open every link, correct or delete wrong items, search for more
   (including grabbing, carrying, ragdolls, ropes, moving platforms, large piles, tunneling,
   debugging physics, Unity and Unreal integration, rollback). Resolve the unsourced list. For each
   problem say whether a physics engine can solve it, or whether it belongs to netcode or game code.
2. docs/research/COMPARISON.md: my planned features against Rapier, Box3D, box3d-unity,
   unified-box3d, Jolt, PhysX, Unity Physics, Chaos, Photon Quantum, Avian and anything else
   relevant. Include license, Unity and Unreal support, maturity, and what is NOT unique. Check
   the current state of the Unity physics backend API.
3. docs/research/RESEARCH.md: integration and gyroscopic torque; mass properties; broad-phase; GJK,
   EPA, SAT, clipping, manifolds; triangle mesh internal edges; TGS Soft, sequential impulse with
   split impulse, XPBD, AVBD; CCD; islands and sleeping; big piles (capacity limits and what
   happens when they are full, memory, sleeping and waking); float determinism in Rust and wasm
   (check what Rust's own docs say about math function precision); rollback and snapshots; FFI
   safety for Unity and Unreal; instanced rendering; what OGC, IPC, Rigid IPC and Affine Body
   Dynamics guarantee, what they cost and what does not transfer to this engine.
   Include how AI-written physics code can look right while being wrong, with published evidence
   where it exists and your predictions labeled INFERENCE.
4. In docs/DECISIONS.md: at most three differentiators, each with a measurable test and the result
   that would disprove it, and a clear GO, CHANGE or STOP recommendation.
5. Five short, neutral questions I can post to developers of co-op games.

Before finishing, have a fresh-context reviewer subagent check your documents for unsupported
claims, dead links, math errors, contradictions and one-sided evidence. Fix what is real and list
what you did not fix. Update NOTES.md and STATUS.md, run
`python tools/gate/gate.py check --phase 0 --type docs`, commit, summarize, and STOP.

---

## Prompt 1. Phase 1: specifications

Phase 1, docs run. Follow CLAUDE.md. Read the approved Phase 0 documents and decisions. Write no
engine code.

Write in docs/spec/:
1. ARCHITECTURE.md: crates and dependency direction, data layout, step order, public API, handles,
   errors, capacity limits, rendering separation, rejected alternatives, open risks. Decide whether
   phys_toolkit exists as a separate crate.
2. MATH.md: every formula and algorithm with derivation, frame conventions, units, tolerances,
   degenerate cases and a source. Include the solver comparison plan with decision criteria fixed
   now, before any prototype.
3. DETERMINISM.md: every source of divergence, the rule that handles it and the test that detects it.
4. NETCODE.md: exact snapshot contents, static asset references, versioning, validation of
   untrusted bytes, support for rollback and for host-authoritative sync, what the engine never does.
5. FFI.md: ABI rules, panics, errors, lifetimes, threading, batching, coordinate conversion.
6. ACCEPTANCE.md: every test in BRIEF section 9, every gate criterion in ROADMAP.md, and any test
   you find missing. For each: ID, phase, setup, timestep, parameter RANGES, expected value with
   derivation or independent oracle, tolerance with reason, platforms, the wrong or faked
   implementation it catches, and a negative check. Say which tests could be passed by special
   casing and how the design prevents that.
Also docs/benchmarks/BENCHMARKS.md: a plan only, with no invented numbers.
Map every item in PROBLEMS.md to a feature and a test, or mark it out of scope with a reason.

Rederive the formulas independently and check the numbers with a small script (not engine code),
showing output. Use a fresh-context reviewer subagent. Then update NOTES.md, DECISIONS.md and
STATUS.md, run check, commit, list what I must decide, and STOP.

---

## Prompt 2. Phase 2: scaffold and prove the guardrails

Phase 2, build run. Follow CLAUDE.md. No physics code.

1. Create the Cargo workspace from BRIEF section 12: every core crate, phys_ffi (crate-type cdylib
   and rlib) and phys_wasm, empty and honest. Create other folders only when a phase needs them.
   Exclude tools/comparison from the workspace. Pin the toolchain in rust-toolchain.toml and commit
   Cargo.lock.
2. Copy tools/gate/core-clippy.toml unchanged into each core crate as clippy.toml, and put
   #![forbid(unsafe_code)] in each core lib.rs. If an approved decision conflicts, report BLOCKED.
3. Create the acceptance crate, package phys_acceptance: an almost empty src/lib.rs, and
   dev-dependencies on every core crate, phys_ffi and the approved property-testing crate, so later
   phases do not need to change locked files.
4. CI: format, lint and tests on Windows, Linux and macOS; build wasm32. Run the gate self-test too.
5. Prove the guardrails and show real output:
   a. python tools/gate/selftest.py
   b. With your file edit tool, try to add a blank line to docs/BRIEF.md. It MUST be blocked. If
      the edit succeeds, undo it and report BLOCKED: the guard is not working.
   c. In a throwaway copy outside the project, add a HashMap to a core crate; lint must fail.
6. Check .claude/settings.json against the current official hooks documentation. Report anything
   outdated. Do not edit it.
Update NOTES.md and STATUS.md, run check, commit, and STOP.

---

## Plan run (phases 3 to 16). Replace NN.

Phase NN, PLAN run. Follow CLAUDE.md. Read STATUS.md, ROADMAP.md (Phase NN and Every gate), the
specs, and the previous phase's notes and reviews.

1. Write docs/phases/phase-NN/PLAN.md: steps, design choices, risks, new dependencies with license
   and reason, which test proves each gate criterion, and anything unclear in the spec.
2. Write acceptance tests in acceptance/tests/pNN_*.rs from docs/spec/ACCEPTANCE.md. Put new
   helpers and oracles in new files under acceptance/tests/support/. An oracle must not call the
   engine code it checks. Every analytic test covers a range of parameters, including generated
   cases with a printed seed. Above each test, write what wrong or faked implementation it catches.
3. Add only the signatures needed to compile, each body unimplemented!().
4. Run `python tools/gate/gate.py check --phase NN --type plan`. New tests must compile and fail
   for the right reason. Old tests must pass. Explain any new test that already passes.
No implementation. If a locked file must change, report BLOCKED with the exact change.
Update NOTES.md and STATUS.md, commit, and STOP.

## Build run. Replace NN.

Phase NN, BUILD run. Follow CLAUDE.md. The locked tests are approved. Implement PLAN.md in small
steps, adding your own unit tests inside the crates. Do not change locked files, scope or
tolerances. If something cannot pass honestly, report BLOCKED with evidence and options; that is an
acceptable result. Never write code that depends on the particular values used in tests. Add the
viewer scenes the gate needs. Run benchmarks for hot paths and record machine, command and raw
output. Finish with NOTES.md (criterion to evidence table, limits, scenes, what you are least sure
about, a plain-language explanation and three questions to test my understanding), STATUS.md and
check. Commit and STOP.

## Build run for phases 17 and 18. Replace NN.

These phases have no separate plan run. Use this instead of the build run above.

Phase NN, BUILD run. Follow CLAUDE.md. Read STATUS.md, ROADMAP.md (Phase NN and Every gate), the
specs, and the previous phase's notes and reviews. First write docs/phases/phase-NN/PLAN.md: steps,
risks, new dependencies with license and reason, how each gate criterion will be proven, and
anything unclear in the spec. Then implement it in small steps with your own tests. Do not change
locked files, scope or tolerances. A criterion that needs me or other people stays open until I
give you real results; never invent them. If something cannot pass honestly, report BLOCKED with
evidence and options. Finish with NOTES.md (criterion to evidence table, limits, what you are least
sure about, a plain-language explanation and three questions to test my understanding), STATUS.md
and `python tools/gate/gate.py check --phase NN --type build`. Commit and STOP.

## Fix run. Replace NN and MM.

Phase NN, FIX run. Follow CLAUDE.md. Read docs/phases/phase-NN/PNN-run-MM-REVIEW.md.
Fix only those findings. For each one: first reproduce it with a failing test or command and show
the output, then fix it, then show it passing. If you think a finding is wrong, show evidence
instead of changing code. If a fix needs a locked file changed, report BLOCKED with the exact
change. In NOTES.md give a table: finding, what you did, evidence. Run check, commit, and STOP.

## Gate review run (new session, the other model). Replace NN.

Phase NN, GATE REVIEW run. You did not write this code. Do not edit source, tests or config.
Read CLAUDE.md, BRIEF.md, ROADMAP.md (Phase NN and Every gate), the specs, PLAN.md and NOTES.md.
Treat NOTES.md as claims.
1. Run `python tools/gate/gate.py check --phase NN --type gate` and show the result.
2. Read the diff since the last approved tag. Check every rule in BRIEF section 10.
3. In a throwaway copy outside the project: run each analytic behavior with values that appear in
   NO locked test (other masses, sizes, angles, speeds, seeds, far from the origin), compared with
   your own formula or oracle.
4. Look for code that only works for tested values.
5. In the copy, break each key feature on purpose and confirm its tests fail.
6. If cargo-mutants is installed, run it on the core files changed in this phase and report the
   surviving mutants that matter. If not, write NOT RUN.
7. Check that tests, benchmarks, sandbox and web use the same engine code.
Write docs/phases/phase-NN/PNN-gate-REVIEW.md. Report only what affects correctness or the
requirements, each with evidence. End with PASS, FAIL or BLOCKED. Do not call anything verified
that you did not run. Commit only that file, and STOP.

## Stuck bug (set effort to max for this session only)

Phase NN. This failure survived two fix runs: [paste it]. Do not change code yet. Give at least
three different root-cause hypotheses, design experiments that tell them apart, run them and show
the results. Then propose a fix backed by that evidence. Do not change locked files or tolerances.

---

## Part 4. The message to send to Claude chat with a report

Use a new chat for each review. A new chat has not seen your earlier files, so attach all of these
every time: `docs/CHAT_HANDOFF.md`, `docs/BRIEF.md`, `docs/ROADMAP.md`, the REPORT and the DIFF.
You can instead put the first three in a claude.ai Project and start each review there. If you do,
replace the copies whenever those files change.

> This is a run report from my Rust physics engine. The lock code I wrote down is: ________.
> Phase __, run type ______.
>
> Review it as a skeptic who did not build it.
> - Sections 1 to 7 are script output. Section 8 is the coding agent's claims. Section 9 is what I saw.
> - Check the lock code, verdict, every warning, every exit code and test count.
> - For each gate criterion of this phase and each "Every gate" item: MET (name the evidence),
>   NOT MET, or CAN'T TELL.
> - Read the tests and diff. For each important test, say how a wrong or faked implementation could
>   still pass it. Look for single fixed inputs, loose tolerances, expected values taken from the
>   engine, and special cases.
> - Look for stubs, hidden damping or clamps, scope changes and claims without output.
> - Assume nothing you cannot see. Tell me which extra file you need.
>
> Reply with one Markdown block I can save, containing: (1) VERDICT: APPROVE, FIX, NEED MORE
> EVIDENCE or MY DECISION NEEDED; (2) findings, most serious first, each with where you saw it;
> (3) if FIX, instructions Claude Code can follow. After the block, tell me what to check by eye,
> what correct looks like, and explain in plain language what I need to understand before approving.

A chat review sees only what you attach, and it does not run your code. It is one layer. The gate
review run, which does run the code, is another.
