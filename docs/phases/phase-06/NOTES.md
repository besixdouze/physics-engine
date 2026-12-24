# Phase 6 notes (written by Claude Code; rewritten every run)

- Run type: **plan** (2026-12-24). Your order: "Phase 6, PLAN run (narrow-phase for convex shapes)", D-055.
- Model and effort (as far as you know them): Claude Opus 5.6 (`claude-opus-5-6`), effort xhigh as you set
  it. No sub-agents. The conversation was carried on from summaries of itself more than once.
- HEAD at the start: 735e41d, the commit of the tag `phase-05-approved`, which exists here and on GitHub.
  Lock code: **2c8d89a605b3**.

## Result in three lines

1. **All seven items of the order are done.** 13 new tests; 11 fail at stubs with "not implemented", 2 try
   the oracles and pass. A right engine passes all 13; of 42 wrong ones 40 fail, and the other two are
   explained.
2. **Six things wait for your yes or no:** D-056 and the five points of D-057. The most important: AT-06-02's
   90% cover cannot be reached for some shapes by any engine with four points.
3. **The time budget is a goal and not shown to be reachable:** the narrow-phase may take 2.0 ms, and my
   best throwaway needs 4.3 ms for a mixed block of 1,000 bodies and 10.8 ms for boxes only.

## Gate criteria and evidence

This is a plan run, so no item of Phase 6 is met yet. PLAN.md section 10 names what will prove each.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G6.1 to G6.5 | the 13 tests; PLAN.md section 10 | NOT MET: signatures only |
| E1 outside gate | yours | NOT RUN |
| E2 earlier tests, debug and release | "The checks" below | see there |
| E3 criteria mapped | PLAN.md section 10 | mapped |
| E4 new state | none planned (PLAN.md 4.10) | nothing to save |
| E5 hashes on every platform | the files of Phases 3 to 5, "CI" below; `P06-ci-hashes.patch` later | debug: equal on all three; release: NOT RUN in CI |
| E6 no allocation | `p06_alloc`, at a stub | NOT MET |
| E7 benchmarks | the broad-phase profile, BENCHMARKS.md section 10 | done; B8 comes in the build run |
| E8 limits written, README true | PLAN.md section 5; STATUS.md K22 | done for a plan |
| E9 to E11 | later | NOT RUN |

### The order, item by item

| Item | Where | Commit |
|---|---|---|
| D-055 recorded; 1. housekeeping (m-a, m-c, m-d, m-e, section 7 of the review) | README.md, STATUS.md, FFI.md, the package README | f7a58a1 |
| 2. the broad-phase profile | BENCHMARKS.md section 10, raw files in `docs/benchmarks/raw/`, D-056 | cd3335d |
| 3. PLAN.md, the CI change | `PLAN.md`, `P06-ci.patch`, `P06-ci-hashes.patch`, `P06-accept.patch`, D-057, BC-60 to BC-62 | ea8b156 |
| 4. the acceptance tests | `acceptance/tests/p06_*.rs`, `support/p06_*.rs` | 51eece4, 7918a3e |
| 5. m-f | `P06-threads.patch` | ee3c292 |
| 6. signatures | `crates/phys_collision/src/narrow.rs` | f5b5939 |
| 7. the proof | PLAN.md section 15; `D:\dev\phase-06-evidence\plan\` (its README.md says what is what) | outside the project |

### The checks

All RUN on this PC on 2026-12-24, on commit ea8b156. After it only documents changed. Alone on its line:

    python tools/gate/gate.py check --phase 6 --type plan
    VERDICT: PLAN: REVIEW THE TESTS
      [approval] New protected files need your review: ... (six p06_*.rs, eight support/p06*.rs)
      [warn] Command 'acceptance-debug' failed with exit code 101 (can be expected in a plan run; read the output)
      [warn] Command 'acceptance-release' failed with exit code 101 (can be expected in a plan run; read the output)
      [warn] New test ... PASSES before implementation in ... (two tests, each in debug and in release)
      [warn] 52 code markers to read (see the marker list)
    Lock code: 2c8d89a605b3

**No RED.** Format, Clippy and the Unity tests pass. The warnings:
- The two tests that pass are `at_06_01_the_oracles_know_the_exact_answers` and
  `at_06_02_four_points_cannot_cover_every_polygon`. They call no engine code. They show that the oracles
  give known exact answers, and what four points can cover at most.
- 46 of the 52 markers were there before this run. The six new ones are the four stub bodies in `narrow.rs`
  and two comments that name them. The build run removes all six.

`check` prints no counts, so I ran the same commands once more by themselves:

| Command | Passed | Failed | Ignored |
|---|---|---|---|
| `cargo test --workspace --exclude phys_acceptance --locked --no-fail-fast` | 331 | 0 | 0 |
| `cargo test -p phys_acceptance --release --locked --no-fail-fast` | 87: all 85 earlier ones, 2 new | 11, all new | 0 |
| `cargo test -p phys_acceptance --locked --no-fail-fast` | 87: all 85 earlier ones, 2 new | 11, the same | 0 |

Every one of the 11 stops with "not implemented".

**CI, run 51657693137 on commit 113f05e: red, as a plan run with stubs has to be.**
- Windows, Linux and macOS all ran. On each exactly the 11 stub tests failed, in debug, and nothing else did.
- **Because of that each job stopped after the debug tests. NOT RUN in CI on this commit:** the release
  tests, the wasm32 build, the gate's self-test, the native library. I had first written that CI would be red
  on the 11 tests "and nothing else"; that was wrong, and it is corrected.
- The job `hashes` is red because the release files are missing. The debug files of Phases 3, 4 and 5 (661,
  391 and 169 lines) are identical on the three systems.
- `P06-ci.patch` changes this too: the release tests then run in a job of their own.

- **The four patches, RUN in a fresh clone:** they apply one after the other (threads, accept, ci,
  ci-hashes), and the result is the same, file by file, as the clone in which they were tested.
- **With `P06-threads.patch`, RUN in a clone:** the 31 unit tests of `phys_ffi` and all p05 tests pass, in
  debug and in release.
- **NOT RUN:** the changed CI workflow (only GitHub can), and the gate in a clone with the patches applied
  (that needs a lock, which only you make).

## Review findings handled

| Finding of `P05-gate-REVIEW-2.md` | What was done | Evidence |
|---|---|---|
| m-f, the thread test | `P06-threads.patch`, for you to apply | PLAN.md section 9: each half of the fault caught in 80 runs of 80, the right library refused in 0 of 80 |
| m-a, m-c, m-d, m-e, section 7 | the documents | f7a58a1; K22 to K25 |

## Deviations from the spec or plan

1. **Order of work.** Signatures and tests (6 and 4) came before PLAN.md (3), because the plan rests on what
   the tests and the throwaway showed.
2. **Two tests that the order does not name:** `p06_determinism.rs` and `p06_alloc.rs`, for the gate items E5
   and E6 (D-057, point 5).
3. **"Exactly from AT-06-01 to 06" has one exception:** the 90% cover (PLAN.md section 14, point 1). Four
   points cannot reach it for 594 of the 7,112 face contacts in the test. For these the test asks for 90% of
   the most that four points can cover, and prints their number. Other readings: section 14, points 2 to 6.
4. **`P06-threads.patch` also changes two files of the library** (`registry.rs`, `lib.rs`), because the new
   test cannot stop a thread at each step without it. The rule in them is the same.
5. Edits in scratch clones and in the evidence folder were made with scripts and shell copies. **In the
   project every file was written with Edit and Write,** except the raw profile files (`p06-2026-12-24-
   profile-*.csv` and the patch with the probes), which a program of mine wrote there.

## BLOCKED

None. The guard refused 14 commands. **All were my slips; none ran, and no file changed.** Each was dropped
or done again once in the allowed way.

| | What I sent | Then |
|---|---|---|
| 1 to 5 | five read-only shell commands that named a locked file (ACCEPTANCE.md twice, BRIEF.md twice, `support/p04_geom.rs`) | the Read tool |
| 6 | a copy of my new test files inside a clone, by a path that looks like the project's locked folder | dropped |
| 7, 8 | two scripts whose text named a protected path | the Edit tool |
| 9 | output sent to a path built from variables | plain names |
| 10 | an `awk` pattern on my own evidence file that was read as a path | Grep and Read |
| 11 | a script that read the gate's lock file | Grep |
| 12 | `git -C <clone> apply`, where the guard cannot see the folder | one `cd` into the clone, as STATUS.md describes |
| 13 | a search command that named ACCEPTANCE.md | Grep |
| 14 | test output counted with `awk` in files whose names were built from variables, the slip of 9 again | plain names, and Grep for the counts |

- **I told you something wrong about these.** I wrote that the commands on BRIEF.md "were sent before I had
  seen the first refusals". They came two batches later, when I had seen them.
- After refusal 6 a script of mine in the clone still held the same copy. I took it out when I saw it.
- Some read-only commands named locked test files and the guard let them through, for example a listing of
  `acceptance/tests/`. They changed nothing.

## Known limits

- The limits of the future functions: PLAN.md section 5, last paragraph.
- **K22 stays until you apply `P06-threads.patch`.**
- The tests met one right engine, and I wrote it.
- wasm32 is still not run (K18).

## Benchmarks

- The broad-phase profile: BENCHMARKS.md section 10 (machine, commands, raw files). The answers: the time is
  in the searches; they do get slower as bodies move, by 1.4 times at 1,000 bodies and 2.7 at 10,000, and
  then no more; the caches matter at 10,000 bodies and not at 1,000. The fix I propose is D-056.
- The time of the throwaway for each pair kind: PLAN.md section 6. It is a trial and no benchmark of the
  engine.

## Scenes to open

None in this run. The five scenes of the build run are in PLAN.md section 7.

## What I am least sure about

1. **The 2.0 ms for the narrow-phase.** Nobody knows yet how many pairs scene B1 has.
2. **Whether my rules for the points are the ones a solver wants.** This phase can show that points are right
   and stay the same, not that a stack stands on them. That is Phases 8 and 9.
3. **Whether a rule of the tests is too tight** for a right engine that works in another way. The margin of
   AT-06-02 is small: it asks for 95% of the IDs, and the throwaway keeps 97.4% in its worst group.
4. How much longer CI will take: 3 to 6 minutes is an inference.

## Questions for the user

PLAN.md section 0.1 has them in one table with my recommendations: D-056, and D-057 points 1 to 5. Two more
from the housekeeping are still open: the phase for K23 and K24 (proposed: 11), and whether you want K25.

## Plain-language explanation

**The idea.** The engine already finds bodies whose boxes are close. Phase 6 looks at the real shapes of such
a pair and answers: do they touch, how deep, in which direction, and at which points? A box on a floor needs
four points. With one it would spin on it like a top. Each point gets a number that says which corner or edge
made it. Next tick the same corner gets the same number, and later the solver can go on from the force it
found there before. Nothing pushes bodies apart yet; that is Phase 8.

**How the tests can be trusted.** They compare the engine with a second, slow and simple calculation that
shares no code with it. I then broke a working engine in 42 ways and looked at whether the tests notice.

Three questions to check your understanding:
1. Why is it not enough that the four points are in the right place, and why must their numbers stay the same?
2. A distance search gives up after 32 rounds. Why must the engine say so, and not answer "no contact"?
3. Two of the 42 broken engines passed. Why is one of them no problem, and what catches the other?

Answers: 1. The solver keeps the force of each point by its number; with new numbers it starts from zero in
every tick, and stacks shake. 2. Two bodies would silently fall through each other, and nobody could find out
why. 3. The first is only a different precision, and its answers are still right. The second gives slightly
different bits on one machine only; the comparison of hash files between Windows, Linux and macOS in CI
catches it.
