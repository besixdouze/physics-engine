# Phase 7 notes (written by Claude Code; rewritten every run)

- Run type: **plan, fix run** (2026-12-31 and 2027-01-01). Your order: "Phase 7, PLAN FIX run (findings of the test
  review)", D-067.
- Model and effort (as far as you know them): Claude Opus 5.6 (`claude-opus-5-6`), effort as you set it. No sub-agents. The
  conversation was carried on from summaries of itself more than once. The power failed once; nothing was damaged.
- HEAD at the start: 2b894e8. Lock code: **74591cdeb2cd** (112 files, 107 tests), the one you named.

## Result in three lines

1. **The plan is ready for your lock.** Both blockers (F1, F4) and every other finding of the test review are repaired, or are
   limits as you decided. Two right engines by two authors pass all 138 tests, and the new ones with 20 unused seeds each.
2. **97 of 104 wrong engines are refused,** 1, 3, 37, 26 and 32 among them. Seven pass; a player would notice one of them, and
   that one is on the Phase 8 list by your decision. One demand of your order could not be met: fault 29 has no scene.
3. **One thing that nobody had seen:** where a floor and a wall have no corners in common, as in most levels, both right
   engines could push a thin board out of the floor through the wall. Text, engines and tests are repaired.

## Gate criteria and evidence

This is a plan, so no item of Phase 7 is met yet. PLAN.md section 10 names what will prove each.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G7.1 mesh collision against the oracle | AT-07-01 in `P07-4-contacts.patch` | NOT MET: signatures only |
| G7.2 no bump on a seam | AT-07-06 now, for the contacts only; AT-07-02 in Phase 8 (D-064) | NOT MET |
| G7.3 compounds | AT-07-03 in `P07-6-compound.patch` | NOT MET |
| G7.4 static data by ID and hash | AT-07-04, AT-07-09 in `P07-5-assets.patch` | NOT MET |
| E1 outside gate | yours | NOT RUN |
| E2 earlier tests, debug and release | "The checks" below | see there |
| E3 criteria mapped | PLAN.md section 10 | mapped |
| E4 new state | AT-07-09 | NOT MET |
| E5 hashes on every platform | `P07-ci-hashes.patch`, for after step 9 of the build run | NOT MET |
| E6 no allocation | `p07_alloc.rs` | NOT MET |
| E7 benchmarks | step 11 of the build run | NOT RUN. The repaired engines were not timed either |
| E8 limits written, README true | STATUS.md K31, K37 to K39; README.md is unchanged, because what exists is | done for a plan |
| E9 to E11 | later | NOT RUN |

### The order, item by item

| Item | What came of it | Where |
|---|---|---|
| D-067 recorded first | Q1 to Q7, and a) to h), what the run did that the order does not name | commit 1051999; DECISIONS.md |
| 1. F1 and F4 | repaired as the review tried them | `P07-2-judge.patch` |
| 2. F9 | `gaps` asks a triangle only where 7.2 surely permits the way. The half degree is in rule 4 only | `is_permitted` in the same patch |
| 3. F2 | the two rules of 7.3 are written, both engines repaired, `search` and `needle` refuse nothing. New scene: the end of a valley. The stick over the border and the one under the rim: K38 and K39 | `MATH.md` 7.2, 7.3; `P07-4-contacts.patch` |
| 3. the scene for the net | **does not exist, and it can be shown why:** with rule 7 clear, rules 3 to 5 leave the net nothing to do. The tests ask that its count stays 0 | `MATH.md` 7.3, rule 7; AT-07-06 |
| 4. F11 | counted and printed. **No limit for the count:** over 40 seeds the right engines held 14 and 13 shapes, and the same two with the fault 15 and 14 | AT-07-01, rule 5; K37 |
| 5. F5 | the numbers stand in rules 4 to 6; the extra degree only between different normals; wrong engine 37 fails; the turned normal fails rule 4 | `P07-2-judge.patch`, `P07-6-compound.patch` |
| 6. F6, F7, F17 | definitions, texts, `own_report`, and the three tests you named | PLAN.md 4.2; `mesh.rs`, `world.rs` (texts and one signature); `P07-4-contacts.patch` |
| 7. F12, F13, F15, F16 | done | the patches; STATUS.md, list for the build run |
| 8. F10 | no "[PROPOSED]" of D-065 is left | `MATH.md` 7, the patches |
| 9. the 23 unclear places | each answered | the list is PLAN.md 15.6 |
| 10. PLAN.md | limits, 4.2, steps, counts, Phase 8 list | PLAN.md; STATUS.md |
| The proof | below | PLAN.md 15.4 |

### The checks

All RUN on 2027-01-01, on this PC, with the patches as they are in the project.

- **The patches** apply in order in a fresh clone; the tree is the one that was tested (the same git tree, f54d6c2).
  1 CHANGED, 19 NEW; 131 files, 138 tests. Format and Clippy are clean. On today's empty bodies 24 of the 31 new tests fail:
  23 at "not implemented", one at the known fault of 4.13. 7 pass (PLAN.md section 11 names them).
- **Both repaired engines, all 138 tests, release:** 138 of 138 and 138 of 138 (planner's, reviewer's).
- **The same in debug:** 138 of 138 and 138 of 138.
- **The 31 new tests with the seeds 3021 to 3040,** which no run had used, release: 20 of 20 and 20 of 20.
- **The review's searches:** six meshes of 20,000 places and 81,219 needles on each engine: nothing refused.
- **Wrong engines:** planner's 61 of 64 refused, reviewer's 36 of 40. Which pass and why: PLAN.md 15.4.
- **The new tests take in debug** 7 minutes with the planner's engine and 14 with the reviewer's (release: 39 and 72 s). Other
  programs were busy on the PC, so these are rather too long than too short.
- **The gate check,** `python tools/gate/gate.py check --phase 7 --type plan`, on commit a7422a0, Unity closed:
  **`VERDICT: RED`, lock code 74591cdeb2cd.** Its one red line: "The plan run added no acceptance tests named p07_*." You
  expected it. One warning: 63 code markers to read, the `unimplemented!()` of the signatures among them. Format, Clippy,
  the unit tests, the 107 acceptance tests in debug and release and the Unity tests passed.
- **CI of the last push:** the closing message of this run.

## Review findings handled (fix runs only)

| Finding | State |
|---|---|
| F1, F4 | repaired |
| F2 | repaired; one rare rest is a limit (K39) |
| F3 | known limit K38, on the Phase 8 list (your decision) |
| F5, F6, F7, F9, F10, F12, F13, F15, F16, F17 | repaired |
| F8 | accepted and written into rule 5; on the Phase 8 list (your decision) |
| F11 | known limit K37, counted and printed (your decision) |
| F14 | three seeds in CI, 504 as a fourth of one test, 20 seeds before each commit from step 7 on (your decision) |

**What the run found itself,** mostly with seeds that nobody had used: a dozen kinds of faults, in both engines, in the judge
and in the text. PLAN.md 15.4 lists them by seed. Each is a trap for the build run.

## Deviations from the spec or plan

1. **The gate check stays RED for one reason,** as you expected: no `p07_*` test is in the tree.
2. **Fault 29 does not fail.** You asked for a scene; there is none (above).
3. **Two rules of the judge are new without your order.** "A quarter of its depth" in rule 5 is replaced, because the new scene
   showed that a right engine can have 88% left; and a way out may not carry the centre of mass behind the surface, because
   nothing else sees the faults 26 and 32. PLAN.md 15.5; questions 1 and 2.
4. **AT-07-06 has more than you ordered:** three kinds of wall and a board that stands before them.
5. **Two rare faults of the planner's engine are not repaired** (seeds 2809 and 2831, flat floors). The reviewer's engine passes
   both, so the tests are right there.
6. **Some of my proof runs were stopped** because the PC was short of memory (other programs). Each was run again from where it
   stopped; none of the numbers here comes from a run that was cut off.

## BLOCKED

None. The guard refused six commands. **All were my slips, none named or touched a locked file of the project, and nothing was
written.** Each was done again once in the allowed way.

| | What I sent | Then |
|---|---|---|
| 1 | a loop over all folders after a `cd` | the folders written out |
| 2 | a loop that named ACCEPTANCE.md in a read-only `git diff` of scratch clones | the Read tool |
| 3, 4 | `git apply` in a scratch clone with the name of the patch, or of the clone, in a variable | the names written out; the Edit tool |
| 5 | `git apply` after a second `cd` | two commands |
| 6 | a script and a loop with a file name in a variable in one command | separate commands |

Slips that the guard did not refuse: one test part was added to a scratch copy through a heredoc; a `.rej` file in a scratch
clone that I had made was removed. In the project every file was written with Edit and Write.

## Known limits

New: **K37** (a deep body can be held from two sides), **K38** (a plank over an open border is let go at once), **K39** (a box
within a millimetre of the open end of a gutter can get a contact that is up to 1 cm too deep). Changed: **K31** (false touches
of up to 30 nanometres, question 5).

## Benchmarks

None in this run. The repaired rules cost more at open borders, where the tree is asked for what else is there; how much:
NOT RUN. Step 11 of the build run measures.

## Scenes to open

None yet. Step 10 of the build run makes S13 to S17.

## What I am least sure about

1. **How many rare faults are still there.** New seeds found something in every round until the last. In the last rounds
   the reviewer's engine passed 150 of 150 seeds of the seams and the planner's 168 of 170. The build run writes all this again.
2. **Solid pieces that stand on a floor inside one mesh.** The new rule looks at other triangles only at open borders. At the
   lower edge of a closed crate that stands on a floor of the same mesh it does not, and no test has such a level.
3. **The judge, both repairs and the text were changed by one hand in one run.** A mistake in my reading would be in all of
   them. The review is the only look from outside, and it saw the first version.
4. **Whether contacts that are right one by one are enough for a stack that stands still.** Only Phase 8 can show it.

## Questions for the user

1. **The new rule in the place of "a quarter of its depth"** (rule 5 of AT-07-01)? A: keep it, as in the patches. B: the quarter
   comes back, and the end of a valley gets a limit of its own. *I recommend A:* it is stricter everywhere else.
2. **The check that a way out does not carry the centre of mass behind the surface** (rule 4)? *I recommend yes.* Without it the
   faults 26 and 32 pass, and a player would see a board go through a wall.
3. **Fault 29 without a scene, the count held at 0?** *I recommend yes.* The other way is a test inside the crate that breaks a
   rule on purpose; the build run may add it.
4. **The seventh patch** (`P07-7-rounding.patch`: a right engine is refused at 8 new seeds, for rounding or for more than 100
   rounds)? It makes three numbers wider, which you had excluded. *I recommend yes.* Without it about one commit in four of the
   build run meets such a seed.
5. **AT-06-08 refuses the approved engine at about 1 new seed in 100,** because two shapes 0.1 to 30 nanometres apart are said to
   touch. A: the build run tries to repair it in step 1, beside K36. B: the limit in the test gets wider. *I recommend A,* and B
   only if A shows that it cannot be done.
6. **A second look by another model before the lock?** PLAN.md 0.2 says where. It costs one short run. *I recommend it for the
   judge and for `MATH.md` 7.2 and 7.3 only,* because of point 3 above. If you want to go on, the proof is strong enough to lock.

## Plain-language explanation

**The main idea.** Before we build the part that lets things stand on a level, we write the exam for it. This run repaired the
exam. An exam is good if a right engine passes and a wrong one fails. So we let two right engines take it, written by two
different authors, and 104 engines that are broken on purpose. The right ones pass. 97 of the broken ones are caught, and for
the seven others we know why, and that only one of them would be seen in a game.

**What was hard.** The corners. In the middle of a floor everything is simple. Where a floor meets a wall, a thin board that has
sunk in a little has several ways out, and the shortest can be the wrong one: back through the wall. In many levels the floor and
the wall only touch and do not share their corners, so the engine does not know that they belong together. Now the rule says: look at
everything that lies at this spot, not only at the triangles that are joined to it.

**Three questions to check yourself:**
1. Why do we need engines that are broken on purpose? (An exam that everybody passes says nothing. Each broken engine shows
   whether one kind of mistake is caught.)
2. Why did new random numbers find mistakes in engines that had passed everything? (Each number makes other levels and poses. Some
   mistakes need a rare one, such as a board that is two thousandths of a millimetre over an edge.)
3. Why is the shortest way out not always the right one? (It can lead through a wall, and behind the wall nothing holds the
   thing any more.)
