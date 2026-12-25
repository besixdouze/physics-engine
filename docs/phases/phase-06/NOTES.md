# Phase 6 notes (written by Claude Code; rewritten every run)

- Run type: **plan fix** (2026-12-24 and 25). Your order: "Phase 6, PLAN FIX run (test review findings)", D-058.
- Model and effort (as far as you know them): Claude Opus 5.6 (`claude-opus-5-6`), effort as you set it. No
  sub-agents. The conversation was carried on from summaries of itself more than once, and the session was
  cut off once, during a check that then ran again.
- HEAD at the start: 33c1d77. Lock code: **2c8d89a605b3**.
- The report of the plan run: `git show 6d3a973:docs/phases/phase-06/NOTES.md`.

## Result in three lines

1. **All ten items of the order are done, and the proof holds.** 21 tests in 8 files. Three right engines pass
   all of them in debug and release; the seven faults that passed the review fail, alone and built in together.
2. **2.0 ms for the narrow-phase is not realistic with nothing kept between ticks.** On the same bodies Rapier
   needs 3.0 to 3.7 ms and Box3D 7.0 to 8.0. Expect the build run to report OVER BUDGET; you decide then.
3. **Next is yours:** a second look at the tests by another model, four patches, the lock (PLAN.md 0.3).

## Gate criteria and evidence

This is still a plan, so no item of Phase 6 is met yet. PLAN.md section 10 names what will prove each.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G6.1 to G6.5 | the 21 tests; PLAN.md section 10 | NOT MET: signatures only |
| E1 outside gate | yours | NOT RUN |
| E2 earlier tests, debug and release | "The checks" below | see there |
| E3 criteria mapped | PLAN.md section 10 | mapped |
| E4 new state | none planned; `p06_rebuild` passes on today's engine | nothing to save |
| E5 hashes on every platform | the files of Phases 3 to 5, "CI" below; `P06-ci-hashes.patch` later | see there |
| E6 no allocation | `p06_alloc`, at a stub | NOT MET |
| E7 benchmarks | BENCHMARKS.md section 11 (Rapier and Box3D) | done; B8 comes in the build run |
| E8 limits written, README true | PLAN.md section 5; STATUS.md K22 to K25 | done for a plan |
| E9 to E11 | later | NOT RUN |

### The order, item by item

| Item | Where | Commit |
|---|---|---|
| D-058 recorded, the deleted evidence folders marked | DECISIONS.md, STATUS.md | 7d9b8a5 |
| 1. F4, 2. F5, 3. F8, 4. F9, and F1 | `narrow.rs` (signatures), `p06_pairs`, `p06_manifolds`, `p06_casts`, `p06_limits`, MATH.md, ARCHITECTURE.md | f9230f3, 784ea37, 2db5285 |
| 5. F10, saves around a rebuild | `p06_rebuild.rs` | d360dc7, da0c368 |
| 6. `overlap` with capsules and hulls | `p06_queries.rs`, `P06-queries.patch` | 72085d6, 0aac3ce |
| 7. F12, F13; F11; 8. for Phase 8 | D-058 points 10 and 11, `P06-ci.patch`, `P06-accept.patch`, STATUS.md | 163ec9e |
| 9. speed of Rapier and Box3D | BENCHMARKS.md section 11, `tools/comparison`, raw files | 1862963, 403d765 |
| 10. PLAN.md | `PLAN.md`, the list at the end of D-058 | b4f26bc, 403d765 |
| The proof | PLAN.md section 15; `D:\dev\phase-06-evidence\fix-1\` (its README.md says what is what) | 403d765, 0aac3ce, da0c368, 4655862 |

### The checks

RUN on 2026-12-25 on c2a2683; after it only this file, STATUS.md and one note in BENCHMARKS.md changed.
- **The gate check**, `python tools/gate/gate.py check --phase 6 --type plan`: **`VERDICT: PLAN: REVIEW THE TESTS`, no
  RED, lock code 2c8d89a605b3.** Unity was closed.
  - It asks you to review the 16 new files. That is the lock.
  - It warns of three new tests that pass before the implementation. Two try the oracles and one is
    `at_06_07_saved_around_a_rebuild`, which has to pass today. PLAN.md section 11 says so.
  - It warns that both acceptance commands failed: the 18 tests below. And of 52 code markers to read.
- **Workspace tests:** 331 passed, 0 failed.
- **Acceptance tests, debug and release alike:** 88 passed (all 85 earlier ones and 3 new), 18 failed, the same in
  both. 17 stop at `not implemented` in `narrow.rs`; `p06_queries` stops at `Unsupported`, which is what today's
  engine answers to `overlap` with a capsule.
- **CI:** every commit of this run but the last says `[skip ci]`. The result of the last one is in the closing message.
  18 red tests are expected on each system. The workflow of today then stops the job, so its later steps do not run.
- **The five patches, RUN in a fresh clone of 4655862, taken from GitHub:** threads, queries, ci, accept, then ci-hashes. All apply.
  The files that changed and the new ones are those of PLAN.md section 0.3.
- **NOT RUN:** the changed CI workflow (only GitHub can); the gate in a clone with the patches (that needs a
  lock, which only you make); wasm32 (K18).

### Other seeds: what they found

The gate review sets a seed that is in no file. So I ran other seeds on the three right engines. They found seven
things; PLAN.md 15.1 has the table. All are repaired, and **after the last repair 70 seeds gave no failure.** Forty of
them ran again only in the two files that this repair touches; PLAN.md 15.1 says exactly what ran.
- **Two were in my own new tests**, `p06_queries` and `p06_rebuild`. Both asked for something that chance can deny, so
  a right engine could have failed at the gate by bad luck. The numbers they ask for are the same as before.
- **Two were in a rule that I wrote in the plan run**, MATH.md 6.6: which points are the ends of an edge that lies. All
  right engines followed it, so all were wrong with it.
- **Three were in the reviewer's engine**, which had passed everything until then: a distance search that stops 7
  nm too early, contact points that depend on which capsule comes first, and leaning capsules taken as side by
  side. MATH.md 6.1 and 6.3 now say how it is done right.
- **What this means for the gate review: one seed is too few.** Seeds take about a minute each on this PC.
- After the repairs both fault lists and all right engines ran again.

## Review findings handled

I disagree with none of them.

| Finding of `P06-test-REVIEW.md` | What was done | Evidence |
|---|---|---|
| F1, blocker: a cast that stops early | it stops by the part of the motion that is left (1e-5), never late; the last line of AT-06-03 asks for the counter | wrong engines 28, 55, 119, 138, 142 fail |
| F4, blocker: the other order of kinds | half of the casts, swapped casts, IDs in both orders, (hull, box) | 102 and 132 fail |
| F2: words of D-056 | D-058 point 1, MATH.md 5.3, ARCHITECTURE.md 5 | documents |
| F3, F11 | accepted; the header of `P06-accept.patch` names all three places | the patch |
| F5: leaning faces | a new group, 1,000 pairs per kind and seed; the 1 degree is [PROPOSED] until Phase 8 | 133, 134, 135 fail |
| F6 | the 2% clause is gone | right engines keep 95% of the IDs without it |
| F7 | the fourth kind of ID is gone | MATH.md 6.7 |
| F8 | casts of no length, capsules with no cylinder | 108 and 123 fail |
| F9 | `PairError::BadInput`, counted | 109, 110, 141 fail |
| F10 | AT-06-07 | passes today; rebuilds with a counter of their own fail |
| F12, F13 | D-058 point 10; the note where `checks` is defined | the CI patch |
| F14 | PLAN.md section 6 | your three limits |

## Deviations from the spec or plan

1. **What I chose where D-058 left it open: the list a to k at the end of D-058. You have not approved any of it.**
   The weightiest: b (a capsule against a box or hull stays with the separating axes), c (a fall back of EPA is
   counted, and not marked in the answer), h (up to 2% of the points may break the ID rule of the two orders).
2. **A third right engine** that you did not order: it has the exact mix of methods of D-058, point 6.
3. Ten more faults of my own: 137, 138, 141, 142, 143, and 144 to 147 and 43 from the seeds.
4. In the project every file was written with Edit and Write, except the two raw timing files and the
   `Cargo.lock` of the Rapier programs, which programs wrote. In the evidence folder I also used scripts.

## BLOCKED

None. The guard refused twelve commands. **All were my slips; none ran, and no locked file changed.** Each was
dropped or done again once in the allowed way.

| | What I sent | Then |
|---|---|---|
| 1 | a copy of `rust-toolchain.toml` into a scratch folder | dropped |
| 2 | shell output into a `Cargo.toml` of a scratch folder | the Write tool |
| 3, 4, 6 | read-only commands that named locked files (`p04_pairs.rs`, `support/p04_scene.rs`, `support/p03_rng.rs`) | Read and Grep |
| 5 | clone, `cd` and `git apply` in one command, with a second `cd` | two commands |
| 7 | a read-only command on a `Cargo.toml` of a downloaded crate | the Read tool |
| 8 | a script that named the gate's lock file | Grep and Read |
| 9 | an `awk` pattern on my own evidence file that was read as a path | Grep |
| 10 | a read-only command that named ACCEPTANCE.md | the Read tool |
| 11 | copies of two result files in my evidence folder, with the names built from a variable | plain names |
| 12 | a test run with a listing of the gate's folder at its end | the same without the listing |

3, 4, 6, 8, 10 and 12 are the same slip six times. The rule is in STATUS.md, and I knew it.

## Known limits

- **No acceptance test can see an EPA that falls back in silence** (wrong engine 143). The unit tests of step 3b have
  to, and the gate review has to look at them.
- Five real but rare faults (43, 144 to 147) pass the three fixed seeds. Other seeds find them.
- K22 stays until you apply `P06-threads.patch`. K23 and K24 are for Phase 11. K25 stays.
- From your lock to step 9 of the build run `at_04_06_query_arguments` is red too.

## Benchmarks

BENCHMARKS.md section 11: machine, commands, raw files, what differs between the engines.
- The PC was not quiet: other programs used 0.5 to 9.7 of its 12 processors. So each number is given twice, as the
  median and as the least.
- **Box3D could not be timed with hulls of 64 corners.** It refuses them, and no number stands in its place.
- Our three trial engines were not timed again after the repairs of 2026-12-25 (NOT RUN).

## Scenes to open

None in this run. The five scenes of the build run are in PLAN.md section 7.

## What I am least sure about

1. **Fairness to an engine of a third kind.** All right engines come from two authors, and the tests and the engines
   grew together. The seeds showed that this matters.
2. The 2% of AT-06-06 for IDs. The right engines need up to 0.95%.
3. The silent fall back (143): only unit tests stand against it.
4. The source for EPA was not opened. Step 3b has to.
5. CI time after the patch, 6 to 10 minutes, is an inference.

## Questions for the user

1. The list a to k at the end of D-058: yes to all, or which not?
2. Who takes the second look at the tests?
3. No answer needed now: if the build run is over budget, a larger budget, or data kept between ticks as Rapier and
   Box3D do? PLAN.md section 6 says what each costs.

## Plain-language explanation

**The idea.** The tests of this phase are an exam for code that does not exist yet. The review showed that seven
broken engines could pass it, so this run made it harder. I then sat 111 broken engines down to it. Thirteen pass:
three are no faults but other settings, one is harmless, five are so rare that only other random cases find them,
and four are caught by something else than these tests. Three right engines pass, which shows that the exam can be passed.

**The speed.** Rapier and Box3D are fast because they do not look again at a pair that hardly moved. They keep
what they found before. We chose to keep nothing, because in a co-op game all kept data must be saved and sent
to players who join. That choice costs time, and now there is a number for it.

Three questions to check your understanding:
1. A cast may report a hit a little early, but never late. Why?
2. Why does the tick number alone start the rebuild of the trees, and not a counter?
3. Rapier takes 1.7 ms in its normal setting. Why does that not show that our 2.0 ms can be reached?

Answers: 1. Early by a millimetre is a small gap; late means that the shapes are already inside each other. 2. Two
computers that load the same save must do the same thing in the same tick. A counter of its own could differ
between them, the tick number cannot. 3. In that setting it skips most pairs, with data from the tick before. We
keep none, so the fair number is the one without it, 3.0 to 3.7 ms.
