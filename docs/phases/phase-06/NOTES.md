# Phase 6 notes (written by Claude Code; rewritten every run)

- Run type: **fix**, after the gate review (2026-12-29). Your order: "Phase 6, FIX run after the gate review", D-062.
- Model and effort (as far as you know them): Claude Opus 5.6 (`claude-opus-5-6`), effort as you set it. The run
  went over more than one session; each was carried on from a summary of itself.
- HEAD at the start: 852fad8. Lock code: **74591cdeb2cd**, 112 files, 107 tests, as your order says (the gate's own
  output). No locked file was changed.
- The report of the build run: `git show 852fad8:docs/phases/phase-06/NOTES.md`.
- Outputs of everything below: `D:\dev\phase-06-evidence\fix-2\` (outside the repository).

## Result in three lines

1. **M1 is repaired.** Where the search for the closest points has no proof, it runs again from the start with 32
   digits. The 6 contacts, 9 casts and 3 late casts of the review are gone, with its seeds and with new ones.
2. **m1, m2, m4 and m6 are repaired; m3 and m5 are in the Phase 8 list.** All 107 locked tests pass. No hash of any
   phase changed. The three speed limits hold; the mixed block is 0.9% slower.
3. **Two small things are new and not repaired,** because no finding names them: a few pairs that are nanometres apart
   are said to touch, and two long crossing capsules had a direction 1e-5 rad off. Both were there before (questions 1
   and 2).

## Findings handled

| Finding | State | Evidence |
|---|---|---|
| **M1** an ending without a proof says "apart" | **FIXED** | `narrow/again.rs`, `twofold.rs`; commit 749e8c3. "M1" below |
| m1 documents that are not true, or say too little | **FIXED** | commit e2d4d4f: `README.md`; `MATH.md` 6.3, 6.9, 6.10, 14; `ARCHITECTURE.md` step row 2; `STATUS.md` K27, K29, K31; D-061 names commit 3dd3062 |
| m2 a frame set by hand is not checked | **FIXED** | commit b8d9ad2: `origin` and `rows` are closed to the crate, `Frame::origin()` reads. No locked test needed them. A doc test that must not compile holds it |
| m3 the world drops the counters | **MOVED** to Phase 8 | `STATUS.md`, "For the Phase 8 plan run, from the gate review", point 1 |
| m4 tie rules and o18 are held by no test | **FIXED** | commit c44eff7. o01 fails two new unit tests, o15 one, o18 one (table below) |
| m5 AT-06-07 compares too little | **MOVED** to Phase 8 | the same list, point 2. Points 3 and 4 of it are points 1 and 2 of the review's section 5, with the prism |
| m6 Jolt's licence is not named at the quote | **FIXED** | commit c44eff7: the head of `narrow/expand.rs`. The licence file was opened (VERIFIED 2026-12-29) |

**A note on m4.** Your order names `MATH.md` 6.2 and 6.6. The rule that o15 breaks, ties between equal axes, stands in
6.4. The tie rule of 6.6 (which four points) had a unit test already, `the_choice_is_the_best_of_all_choices`. I put a
fault of my own into it and the test fails.

### M1

**What was done.** Both endings without a proof start the same search again, in numbers of two `f64`. It ends with the
proof, with a touch, or at the limit of 32 rounds, which is flagged and counted in `LimitHits::distance` as before.
`LimitHits` has no new field. `MATH.md` 6.3 describes it. The proof is the same 1e-12: the point of a triangle is made
as exact as the one on a segment, so the 1e-10 that you allowed is not needed. The three papers were opened (Dekker
1971, Shewchuk 1997, Joldes, Muller and Popescu 2017); Knuth's book was not, his sum is taken from Shewchuk's paper.

**The review's oracle, unchanged, with its seeds and a new one of each kind:**

| | Before (the review) | After | New seed |
|---|---|---|---|
| Contacts: normal more than 0.5 degrees off | 2 and 4 of 1,000,000 | **0 and 0** | **0** of 1,000,000 |
| Casts: normal parts nothing | 4 and 5 (9 in all) of 560,000 | **0 and 0** | **0** of 320,000 |
| Casts: late | 2 and 1 | **0 and 0** | **0** |
| Worst overlap along the normal of a hit, of the smaller shape | 98% and 45% | 0.30% and 0.31% | 0.54% |
| Casts at the limit of 20 rounds, counted | 102 and 103 | 102 and 103 | 129 |

What its other checks still show after the repair, none of it from these endings: 122 of 3,000,000 contacts and 103 of
880,000 casts in which the small shape is out by more than 0.1% of its size and by less than 4e-6 of the large one
(`MATH.md` 6.10, sizes of 10,000 to 1); 7 contacts whose direction it finds more than 0.0002 degrees off (I looked at 6
of them with 32 digits: the engine is right and the oracle's own `f64` truth is off; the seventh, seed 0xd1ce5eed, I did
not look at); and one pair of capsules, question 2.

**Pairs whose first search has its proof give the same bits.** Old and new search in one program: 42,731 searches in all
pairs of AT-06-01, 3,528,371 in the six p06 files, and all eight blocks of the benchmark folder. **0 differ.** The second
search ran 180, 7,540 and 2 times.

**The unit tests** (`narrow/again/tests.rs`, `again/named.rs`), each shown to fail on the old code:

| Faults put back, in scratch clones | The review's pairs, by name | 4,000 + 4,000 cases (every test run) | 300,000 + 300,000 cases |
|---|---|---|---|
| none | 0 of 6 contacts, 0 of 12 casts fail | 0 | **0** |
| both old endings (the old code) | 6 of 6, 12 of 12 | 152 pairs, 6 casts | 11,927 pairs, 238 casts |
| only "the next simplex is no nearer" | 6 of 6, 12 of 12 | 147, 3 | 11,572, 157 |
| only "the simplex has this corner" | 0 of 6, 1 of 12 | 5, 3 | 355, 81 |

The full number was run with the final code and gave no failure, and so did 1,000,000 of each: 972,166 pairs apart,
all with their proof, 943,267 hits, 0 late, 124 casts at their limit and counted. The long run is
`PHYS_WIDE_CASES=300000`. The arithmetic itself (`twofold.rs`, three tests) is held against exact whole numbers. The old
code has no such arithmetic, so "fails on the old code" means nothing for these three.

**`P06-wide.patch` (AT-06-08), not applied.** Pairs and casts again, as an acceptance test with an oracle of its own that
proves each of its answers. In fresh clones: it applies; **3 of 3 pass** on this code, debug and release, with 15 other
seeds too; **2 of 3 fail** on 852fad8 and with each old ending alone. Three of its tolerances are [PROPOSED]: please look at
them before you lock it. They are at the head of the file.

### m4

| Fault | Fails now |
|---|---|
| o01 the last of equally far corners is taken (6.2) | `pair::tests::of_equally_far_corners_the_lowest_one_is_taken`, `again::tests::of_equally_far_corners_the_lowest_one_is_taken_here_too` |
| o15 the last of equal axes is taken (6.4) | `axes::tests::of_equal_axes_the_first_one_is_taken` |
| o18 `debug_contacts` leaves out flagged contacts | `contacts::tests::a_contact_whose_search_stopped_at_its_limit_is_there_and_says_so` (`phys_world`) |

## Gate criteria and evidence

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G6.1 every pair against an oracle | the four tests of `p06_pairs` named in the plan: pass. The review's oracle, 3,000,000 pairs | **MET** |
| G6.2 several points, stable IDs | the five of `p06_manifolds`, `at_06_06_ids_name_the_same_places_in_both_orders`: pass | **MET** |
| G6.3 what does not converge is found and handled | the two of `p06_limits`: pass. The unit tests of M1 above. Every `Separated` has its proof now | **MET**; the reviewer said NOT MET before the repair and has not seen it |
| G6.4 far away and large ratios, limits stated | `at_06_04_far_from_the_origin`; `MATH.md` 6.10 has the measured limits now | **MET** |
| G6.5 casts and closest points | the four of `p06_casts`: pass. The review's oracle, 880,000 casts | **MET** |
| E1 your outside gate | yours | **NOT RUN** |
| E2 earlier tests, debug and release | "The checks" below; gate check GREEN. CI: the closing message, because it runs on the last commit | MET on this PC |
| E3 every criterion mapped | this table | MET |
| E4 new state saved and restored | no state was added | MET |
| E5 hashes on every platform | the same 193 lines as before this run, debug and release. CI: the closing message | MET on this PC; wasm32 is not run (K18) |
| E6 no heap in the step | `p06_alloc::e6_the_narrow_phase_allocates_nothing` and the step's own tests: pass | MET |
| E7 benchmarks | `BENCHMARKS.md` 13.1, six raw files | MET |
| E8 limits written, README true | `MATH.md` 6.10, `STATUS.md` K29 and K31, `README.md` | MET, for you and the reviewer to judge |
| E9 gate review by another model says PASS | it said FAIL for M1 and the documents; nobody but me has looked since | **NOT MET** |
| E10 you opened the scenes | S8 to S12 on 2026-12-28, your word (D-062, point 3; of S11 the first pair only) | **MET** |
| E11 approval | yours | NOT RUN |

### The checks

| Check | Result |
|---|---|
| acceptance tests, release | 107 of 107 pass |
| acceptance tests, debug | 107 of 107 pass |
| all other workspace tests | 410 of 410 pass, in debug and in release (397 before this run; the 13 new ones are for M1, m2 and m4) |
| 20 new seeds, 620600 to 620619, on `p06_casts`, `_limits`, `_manifolds`, `_pairs`, `_queries`, `_rebuild`, release | 120 runs of a program, 380 of 380 tests pass |
| hashes, debug against release | the same bytes in all four families (Phases 3 to 6; 193 lines for Phase 6), in my own runs and in those of the gate check |
| **did the Phase 6 hashes change?** | **No.** The 193 lines are the same bytes as those that the code of 852fad8 writes; so are the files of phases 3, 4 and 5. So there are no pairs to name: in none of the pairs of `p06_determinism` does the second search change an answer |
| S8 to S12 with `--picture`, eight pictures | the review's and mine are the same bytes for S8 (tick 300), S9, S10, S11 and S12. S8 at ticks 150 and 205 differs from the review's in the printed time of a step only; the code of 852fad8 writes the same bytes as mine |
| no heap | `e6_the_narrow_phase_allocates_nothing` and the tests of the step (`p03_alloc`, `p04_alloc`, `p05` in the runs above) |
| format, clippy with warnings as errors | clean |
| wasm32 | `phys_wasm` (debug and release), `phys_collision`, `phys_world`, `phys_math` build. Nothing runs there (K18) |
| gate check, `python tools/gate/gate.py check --phase 6 --type fix`, Unity closed, on 6272a15 | **`VERDICT: GREEN`**, `[warn] 48 code markers to read`, `Lock code: 74591cdeb2cd`. It runs format, clippy, the workspace tests, the acceptance tests in debug and release, and the Unity tests |
| CI | on the last commit: the closing message. The commits before it have `[skip ci]` |

**The 48th marker is new and mine** (47 in the build run): "behaves differently under test", for
`env::var("PHYS_WIDE_CASES")` in `narrow/again/tests.rs`. It is in a test module only; no engine code reads it. It makes the
two wide unit tests longer. It cannot make them easy: with much fewer than 4,000 cases they fail, because each asks for
more than 3,000 pairs apart or hits.

After the gate check only this file and `STATUS.md` changed.

## Speed

Three limits of D-061, least time, three sittings of the old and the new code in turns (`BENCHMARKS.md` 13.1):

| | Limit | Before | After |
|---|---|---|---|
| mixed block | 2.5 ms | 2.168 | **2.188** (+0.9%) |
| a touching pair of boxes | 1.0 µs | 0.831 | **0.824** |
| a touching pair of 64-corner hulls | 7 µs | 5.304 | **5.318** (+0.3%) |

**How often the second search runs:** once in the 2,385 searches of the mixed block (a box and a capsule, 5 rounds, 4 to
6 µs), once in the 2,697 of the block of 16-corner hulls (8 rounds, 20 µs with cold caches), never in the blocks of boxes,
turned boxes, and hulls of 32 and 64 corners. Spheres and capsules search nothing. Over the p06 files it takes 7 rounds
and 14 µs on average with all processors busy. **Pairs of spheres and capsules take about 10 ns more than before**, 14%,
though they never search. I did not look into why.

## Deviations from the order

1. The normal test run has 4,000 pairs and 4,000 casts; the full 300,000 of each were run once (your order allows it).
2. `P06-wide.patch` calls a pair right to "touch" up to 6e-8 of its size, not 1e-12 (question 1). Without that it
   fails with some seeds, by nanometres, on the old and the new code alike.
3. The raw files of the speed runs were written into `docs/benchmarks/raw/` by the benchmark itself, as in the build run.

## BLOCKED

Nothing.

## Known limits

- **New in the documents, measured in this run** (`MATH.md` 6.10, K31): a 0.2 mm shape thrown 100 m stops at the limit in
  3 casts of 1,000 and says so; with sizes of 10,000 to 1 the small shape can be out by up to 0.9% of its size along a
  right direction; false touches of up to 11 nm; crossing long capsules.
- K29 has the review's numbers: equal boxes on each other change the names of their points in 88% of the ticks at 1e-6 m
  a tick, and an eight-sided face moves a point to another corner in half of them.
- Bodies still pass through each other. The world has no cast of its own. What the build run listed stays true.

## Scenes to open

You have seen S8 to S12, and their pictures have not changed. If you want to see the rest of S11:
`cargo run --release --locked -p sandbox_desktop -- s11`, then X for each of the other five pairs. What is right and wrong
stands on the right of the window.

## Refused commands

Each was my own slip, nothing ran and nothing was written. Each was done once the right way.
1. `pdftotext` with a pattern for `.txt` files in my folder of papers: read as a protected name. Done with full names.
2. `sed` on the roadmap, to read it. Done with the Grep tool.
3. A script for scratch clones that named a bare `lib.rs`. Done with the Edit tool.
4. `git checkout` in a scratch clone. Not done; a new clone was made of the older commit.
5. `cp` with a variable in the path. Done with the names written out.
6. `python` that read a locked test support file. The numbers were read with the Read tool and typed with the Edit tool.
7. `git apply` of `P06-wide.patch` in two scratch clones in one command, with several `cd` and a variable for the folder.
   Done with one `cd` into each clone, as "Rules that came out of the runs" has it.
8. Output sent to a file whose name was made of variables. Done with full names and without the redirect.
9. A `grep` pattern with a backslash. Done with the Grep tool.

The harness once refused an `rm -rf` in my scratch folder, of a folder that did not exist. It was left out.

## What went wrong on the way

1. **My own judges were wrong several times, and the engine was right each time:** a graze called a wrong miss; grazing hits not judged; the
   distance of a touching pair read as a gap; and in the new acceptance test an oracle that asked for more digits near
   a touch than 32-digit numbers have, and later went round in a circle at a corner of a triangle (seed 411001).
2. I first wrote that no pair in 1,000,000 is said to touch at more than 7e-12 of its size. More pairs, made for that
   question, show up to 1.6e-10. `MATH.md` and K31 are corrected.
3. I took a leftover of the review's check 21 for rounding of the engine's proof. It is the oracle's own `f64` truth.
4. The first draft of this report said that all 7 leftovers were looked at. The files show 6. The numbers of
   the review's oracle, of the comparison of bits and of the speed were then held against the output files again. The
   output of the faults and of the long unit test runs had not been kept, so those ran again, with the same numbers
   (`checks\` in the evidence folder).

## What I am least sure about

1. **Shapes with no thickness.** The second search was tried down to 1 to 1,000. Triangles come in Phase 7.
2. **The false touches.** I followed one of them to its reason, the signs of a nearly flat tetrahedron. That the others
   have the same reason is INFERENCE.
3. **What the second search costs in a real pile.** The blocks need it once at the most. A pile is Phase 9.
4. **The three tolerances of AT-06-08.** I chose them from the arithmetic and from your numbers, but I had seen the
   engine's answers before I wrote the first of them down.

## Questions for the user

1. **False touches.** About 3 of 100,000 pairs that are nanometres apart are said to touch, 7.3 nm at the most (11 nm in a
   cast), where `MATH.md` 14 means 1e-12 of the size. The old code does the same. Options: (a) leave it as a stated limit:
   no `f32` position is that exact, so no game can see it; (b) let the second search confirm a touch whose tetrahedron is
   nearly flat: exact, but it changes the bits of some touching pairs, and its time was not measured. I recommend a.
2. **Two long, thin capsules whose axes cross** within 9e-11 m got a direction 1e-5 rad off, 0.23 mm of depth, in one pair
   of 3,000,000. Leave it as a stated limit until Phase 9 has poles? I recommend yes.
3. **Does the reviewer look at this run before you approve** (E9 asks for a PASS), or do you decide it yourself?
4. Yours to do: the outside gate (E1), approval (E11), and the three tolerances of `P06-wide.patch` before Phase 7 locks it.

## Plain-language explanation

To find how far two shapes are apart, the engine walks from corner to corner and stops when it can prove that no other
corner is nearer. A computer keeps about 16 digits of a number. If a shape is a needle, or a gap is a millionth of the
shape's size, those digits are used up before the proof is there. The old code then stopped and said "apart" as if it had
the proof, and now and then the direction was badly wrong. Now it notices, and does the same walk once more with 32
digits, which is slower and almost never needed. If even that did not end, it would say so.

1. Why is the second search not used for every pair?
2. Why is "I stopped, and I do not know" a better answer than a wrong direction?
3. Why must pairs that had their proof before give exactly the same bits as before?
