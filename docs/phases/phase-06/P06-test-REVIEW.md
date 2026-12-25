# Phase 6 test review (before the tests are locked)

- Run type: **gate review of the tests** (2026-12-24). Reviewer: Claude Fable 5.2 (`claude-fable-5-2`).
  I did not write the tests, the plan or the planner's engine. I edited nothing in the project but
  this file.
- HEAD at the start: 578c49f. Lock code named in the order: 2c8d89a605b3.
- Evidence folder: `D:\dev\phase-06-evidence\review-1\` (my engine, my wrong engines, raw output).
- This file was saved as the work went on. It is finished.
- Read: STATUS.md (top, K-table, rules for every run), ROADMAP Phase 6 and "Every gate",
  ACCEPTANCE.md section 1 and AT-06-01 to 06, MATH.md 1, 5, 6, 10.1 to 10.3, 14, BRIEF 5.6 and 9,
  PLAN.md, NOTES.md, D-012, D-055 to D-057, the six test files and the support files (two of
  them not in full, see "Not checked"), `honest_narrow.rs` of the plan folder (only after my
  own engine was frozen).

## Verdict

**FAIL: do not lock the tests as they are.** Two blockers, F1 and F4. Both are small to mend,
no engine has to change for either, and D-057 point 4 already foresees a short plan fix run
"together with what the test review finds". After that run I expect a PASS.

The tests are good. What speaks for them:

- The gate check is as ordered: 11 new tests stop at the stubs, all earlier tests pass (1).
- **A second engine, written from the specs with other methods (GJK and EPA for the depth, two
  faces cut against each other, another choice of four points, another stop for the cast),
  passes 12 of the 13 tests.** On the way there the tests caught every real fault it had, ten
  kinds of them, and the test was right each time (2).
- **The 95% and the 90% hold for the second engine with the same room:** IDs back 98.8, 98.1
  and 98.1% at least (planner's engine: 98.7, 97.8, 97.4%); cover at least 0.901 in both (2).
- Three oracles derived again by other methods, one of them the depth of two hulls: no
  disagreement in 2,127 depth pairs, 1,766 casts and 4,500 face pairs (4).
- 35 wrong engines of my own that the plan did not try: 28 are caught (6).
- The four patches apply; the machine code of the library is the same before and after
  `P06-threads.patch`; no CI test is lost and no missing system came out green in 40 made-up
  cases, but for one that the workflow cannot reach (9).

What speaks against locking today:

- **A right engine fails one line of one test (F1).**
- **One engine with seven real faults at once passes all 13 tests (F4, F5, F8, F9; section 6).**

## Findings, ranked

"Whose": test wrong, spec wrong (`ACCEPTANCE.md` or `MATH.md`), or plan wrong (PLAN.md, a
decision, a patch). Evidence is in the section named.

| # | Rank | Whose | Finding | Way out |
|---|---|---|---|---|
| **F1** | **blocker** | test wrong (harder than its AT text); spec silent | The last line of `at_06_03_what_does_not_converge_says_so` (`p06_limits.rs:544`) wants casts at the limit as well as distance searches. AT-06-03 says "the engine's own counter is above zero". In the whole set only casts of equal spheres that touch in passing can get there, and only with an absolute stop gap: the planner's engine reaches the limit in 226 of 430 of them, none below a radius of 256 m; mine in 0 of 430, so it fails this line and nothing else (`cast_flags: 0, tangent_flags: 0`; all 1,002,000 pairs pass every other check). A **worse** cast passes the line (the plan's wrong engine "stops at 5 mm"; my 119, "a cast that passes within 1 mm is a hit"), and so does a merely stricter one (rule 65). The line rewards one stop rule, not a right answer. Sections 2, 3, 6, 10 | The line asks for the distance counter, or the sum, as the AT text does; every cast at the limit must still be flagged, which the test checks already. And `MATH.md` says which stop the cast has (D-057 point 2) |
| **F4** | **blocker** | test wrong and AT text wrong (easier than "every shape pair", and than what AT-06-06 says it catches: "a code path for (A, B) that differs from (B, A)") | The engine is only ever asked with the kinds in one order (sphere, box, capsule, hull: the first not after the second) in AT-06-01, 02, 04 and 05. AT-06-06 swaps distance, depth and contact points; it compares no IDs and swaps no cast. So 6 of the 16 ordered kind pairs never see a cast, and IDs are only seen for (box, box), (box, hull), (hull, hull). **Passing: IDs by array place when a hull is A and a box is B (102); every cast in the other order a tenth early with the normal the wrong way round (132).** Sections 3, 6 | AT-06-05: half of the casts with the kinds in the other order (the counts stay). AT-06-06: the cast swapped too (B moved the other way: the same part of the motion, the opposite normal), and the IDs of the swapped pair name the same places. AT-06-02: the ID tests also for (hull, box). One sentence each in the AT texts |
| **F5** | major | test wrong (a range is missing); spec silent | No test makes two faces that lean against each other by between 0.06 degree (0.16 after the small move) and 10 degrees. **Passing: one point where four are needed for every pair of faces that lean by 1 to 5 degrees (135), which is CLAUDE.md rule 1.** 133 and 134 are caught by luck. The 1 degree of PLAN 4.5 can be 0.1 or 5 degrees (66, 67). And in that range the test's own polygon and both engines mean different things (R4, section 5.4a), so the range cannot be added before somebody says what the contact of leaning faces is. Sections 5.4, 5.4a, 6 | Decide it (I would take: the corners inside the margin, as both engines do), write it into `MATH.md` 6.6 and AT-06-02, and add a leaning group that counts the points and asks for the deepest. If you lock without it, AT-06-02 should say that leaning faces are not tested in Phase 6 |
| **F2** | major | plan wrong (D-056) | D-056 says the trees are built "from the stored boxes" and that `rebuild_broadphase` uses the same builder. The trial rearranged the leaves and kept their boxes; to the letter, the sentence loses pairs (a run: 0 pairs where there are 2). The trial also never ran the rule itself: it halved from outside `step`, on its own counter, and compared one checksum of pair keys. Section 7 | Correct the words before the yes: a rebuild in a step changes no box; the tick number and nothing else starts it |
| **F10** | major | a test is missing | No test restores at a tick just before a rebuild (the restore ticks today: 1, 300, 225, 67, 190), and none compares queries after a restore. A build step 10 with a counter of its own could pass everything. Section 7 | The experiment of section 7 as an acceptance test, written in the plan fix run and locked before build step 10 |
| **F14** | major | plan wrong (PLAN 6) | The stop rules let a build end at up to twice the budget without a stop, and no rule names boxes, which are five times over today. The speedup that is missing is another method for hulls: my engine needs 5 us for a touching pair of 64-corner hulls where the planned method needs 115 us and the stop rule says 20. Section 8 | Stricter stop rules (section 8, point 3); decide D-012 before the build run, not at its step 12 |
| F3 | minor | test and plan fitted to each other | The test's "one of the four as deep as any, to 0.1 mm" (`AS_DEEP`) and the planned engine's reduction (`DEEP_ENOUGH 1e-4`, `0.9005`, the same search over every four) are one idea in two places. The AT text did not have the as-deep rule; `P06-accept.patch` adds it. My engine needed the same 0.1 mm to pass. Sections 2, 4 | Say yes to the sentence knowingly; nothing to mend |
| F6 | minor | plan wrong (PLAN 4.7) | "The first by ID whose area is within 2% of the largest" moves a point of a resting box by up to 39 mm when the box moves by 0.01 mm. Without that clause the planner's own engine passes all 13 tests, gets a few more IDs back, and the points move by 0.02 mm. Section 5.1 | Leave the clause out |
| F7 | minor | plan wrong (PLAN 4.6) | `honest_narrow.rs` line 549 has a fourth kind of ID (`3 << 30`, two sides of the reference face that are not neighbours), which names places in the loop of the reference face. PLAN 4.6 names three kinds and says an ID does not name the reference face. I did not see such an ID in any output of mine | Name it in the plan and in `MATH.md` 6.7, or take it out |
| F8 | minor | spec silent; a test is missing | A cast of zero length that "hits" (108) and a capsule without a cylinder part that touches nothing (123) pass. Section 6 | One sentence each in `MATH.md`, and a few fixed cases in AT-06-05 and AT-06-01 |
| F9 | minor | spec silent; a test is missing | NaN and infinity as input: a panic passes (109), "far apart" without a flag passes (110). The planner's engine answers them with a depth of infinity and one contact point, no flag. Section 6 | Say what the four functions do with input that is not finite (the world never passes any; the functions are public), and test that |
| F11 | minor | plan wrong (`P06-accept.patch`) | Its header names one place where the text asks for less. There are two more: `contact` may be off by 5% + 0.1 mm (AT-06-01), and "the fixed seeds together" (AT-06-03, 05). Both are right in my judgement (section 3). Section 9 | Say yes to three places, not one |
| F12 | minor | plan wrong (`P06-threads.patch`) | The every-order test runs the generic text of the registry, not the eight lines that are the atomic itself: a fault there passes it and is caught only by the real-thread test. The registry module and an `unsafe` trait become public Rust API for one test, with no decision recorded. The header's "80,000 worlds" against "13,200 to 72,823" compares four worlds a round with one. Section 9 | A line in DECISIONS.md; correct the header |
| F13 | minor | plan wrong (CI) | A `checks` job that GitHub reports as skipped, with files of an earlier try in the download, comes out green. Not reachable today. Section 9 | A note in the workflow where `checks` is defined |

**Proposals that are no findings against the tests** (sections 5.1 and 5.4): record now, as a
task of Phase 8, that a contact point whose ID is not found takes the impulse of the nearest
old point of the pair; and two scenes for Phase 8: two equal boxes exactly on top of each
other with a tower of ten, and a box of 5 cm over a rim at 0.9 to 1.1 degree.

**Two equal boxes exactly on top of each other, in one place** (item 5): the new rule for the
face of the other shape does nothing to boxes (5.3). `PARALLEL_EPS` 1e-12 changes nothing: the
face decides on both sides of the threshold (5.6). The rule "within 0.1 mm of the deepest"
does nothing, all four points being equally deep (5.5). The 1 degree rule has no part (5.2).
**The ID rule is the one that matters: within the last 1e-8 m to 1e-3 m around the exact
place only 24 to 56% of the IDs come back in the planner's engine and 24 to 83% in mine,
whatever the rule (5.1)**, because whether a point is a corner of A, a corner of B or a
crossing of two edges goes by the sign of an offset. The points themselves stay where they
were, unless the 2% clause is kept (F6). Beside the exact place by 0.01 mm or more, 100% come
back.

## Not checked

- **Other machines.** Everything ran on this PC (Windows 11, x86_64). The ATs say "all four"
  platforms. Linux, macOS, arm64 and wasm: **NOT RUN.** The workflow on GitHub: **NOT RUN**,
  no network was used.
- **Anything that needs a solver.** What the rules do to stacks is argued from the contact
  function alone. Whether a small box rocks at the 1 degree step: **NOT RUN.**
- The times "with five cheap changes" of PLAN 6: **NOT RUN** (I did not build that version).
- The plan's 42 wrong engines were not run again; five of them I ran as rules of my engine.
- The distance oracle was not derived a third time (my engine's GJK agrees with it on every
  pair); `to_surface` and the oracles for a round shape against a polytope were not derived
  again. My depth derivation left out 33 of 2,160 pairs (hulls with many corners).
- `p06_alloc.rs` and `p06_judge.rs` I did not read in full. `BENCHMARKS.md` section 10 was
  read by the agent of item 7, not by me.
- Items 7 and 9 were done by two agents that I started. What I checked of each myself is
  named at the top of sections 7 and 9; the rest is their report.
- My wrong engines ran in release only. My honest engine also ran in debug (97 passed, 1
  failed, the same line; the hash files of debug and release are the same). The whole
  workspace and the debug profile ran before I added the last switches to its source (66,
  67, 131 to 135, all off in the honest engine); after that only the six Phase 6 test files
  ran again, in release.
- D-057 points 3 and 4 and K23 to K25: read, not tested.
- NOTES.md: its claims were checked where a section of this review meets them (the gate
  check, the 13 tests of the planner's engine, its figures for the IDs and the cover, the two
  timings), not one by one.

## What I am least sure about

1. **F1's way out.** That my engine fails only that line, and why, is measured. Whether an
   absolute stop gap is what you want in `MATH.md` is yours to say; if it is, the test is
   consistent with the spec and my engine is the one that differs, and then the AT text
   should say "each counter".
2. **What the contact of leaning faces should be (F5).** The table of 5.4a is measured. My
   advice ("the corners inside the margin") rests on what both engines do and on what I
   remember of Box2D and Bullet (UNVERIFIED; I opened neither in this run).
3. **That my engine is right.** It passes the tests, agrees with the oracles, and agrees with
   the planner's engine on 21,000 leaning pairs point count for point count. That is two
   engines agreeing, not a proof. Its cast has had the least testing.
4. **The agents' work that I did not run again**, above all the comparison of the two DLLs
   (I read its output, not the files) and the 40 made-up CI cases (copies of the workflow's
   programs by hand).
5. The rank of F5: it is a gap in a range that the AT text does not name. I ranked it major
   and not blocker for that reason only; the fault that passes there is the first rule of
   CLAUDE.md.

## 1. Gate check (item 1)

Unity closed (`tasklist | grep -i unity`: no match). Tree clean, HEAD 578c49f.

```
python tools/gate/gate.py check --phase 6 --type plan      (exit code 0)
VERDICT: PLAN: REVIEW THE TESTS
  [approval] New protected files need your review: acceptance/tests/p06_alloc.rs, p06_casts.rs,
             p06_determinism.rs, p06_limits.rs, p06_manifolds.rs, p06_pairs.rs, support/p06.rs,
             support/p06_distance.rs, p06_engine.rs, p06_hard.rs, p06_judge.rs, p06_overlap.rs,
             p06_region.rs, p06_shapes.rs
  [warn] Command 'acceptance-debug' failed with exit code 101 (can be expected in a plan run)
  [warn] New test p06_manifolds::at_06_02_four_points_cannot_cover_every_polygon PASSES before
         implementation in 'acceptance-debug'
  [warn] New test p06_pairs::at_06_01_the_oracles_know_the_exact_answers PASSES before
         implementation in 'acceptance-debug'
  [warn] Command 'acceptance-release' failed with exit code 101
         (the same two tests pass in 'acceptance-release')
  [warn] 52 code markers to read
Lock code: 2c8d89a605b3
```

No RED. The lock code is the one named in the order. The gate prints no counts, so I ran the
three commands myself in the project (output in `review-1\project-*.txt`):

| Command | passed | failed | exit |
|---|---|---|---|
| `cargo test --workspace --exclude phys_acceptance --locked --no-fail-fast` | 331 | 0 | 0 |
| `cargo test -p phys_acceptance --locked --no-fail-fast` | 87 | 11 | 101 |
| the same with `--release` | 87 | 11 | 101 |

The 11 that fail are the 11 new tests that call the engine; every one of their 107 panics, in
debug and in release, is `not implemented` at `crates\phys_collision\src\narrow.rs` lines 146,
171 or 184 (the stubs). The two new tests that pass call no engine function (they test the
oracles). All earlier tests pass. **Item 1: as the order asks.**

## 2. A second engine, written from the specs (item 2)

**What it is.** `review-1\clone\crates\phys_collision\src\narrow.rs` (2,492 lines at the end,
the switches of the wrong engines among them; `engine-at-the-end.sha256`), `topo.rs`,
`fake.rs`. Its last run in the honest state: `honest-final-release.txt`, 12 pass, 1 fails.
Written from `MATH.md`, BRIEF 5.6 and 9 and the signatures, before I opened anything of
`D:\dev\phase-06-evidence\plan\` but the list of its file names. Its SHA-256 at the moment I
first opened the planner's engine is in `review-1\engine-before-reading-the-plan.sha256`
(`07c681a0...` for `narrow.rs`). Where it could, it works another way than the plan:

| | The plan (PLAN.md 4) | My engine |
|---|---|---|
| Depth and direction of two polytopes | SAT over faces and pruned edge pairs | GJK, then EPA (the polytope search of BRIEF 5.6.3) |
| Round shapes | GJK on the cores | closed forms for point and segment cores |
| Contact points of two faces | the incident face cut by the sides of the reference face | the two faces cut against each other as seen along the normal; no reference face |
| IDs | corner of A, corner of B, edge of A x edge of B | the same three kinds, other bit layout |
| Four points | first by ID within 2% of the largest area | the largest area; ties by the sorted IDs |
| Cast | stops at a gap of 1e-5 m, looks 5e-4 ahead | stops by the part of the motion that is left (1e-5), or at 1e-12 of the size |

**Result: my engine passes 10 of the 11 tests that call the engine** (and the 2 that do not),
in release (`run-11-honest-release-show.txt`); all earlier tests pass with it
(`honest-workspace-tests.txt` 331 / 0; `honest-accept-release.txt` 97 passed, 1 failed).
The one that fails is finding F1 (the table at the top). It took ten runs to get there:

| Run | Tests passed (of 11) | What was wrong, and whose fault |
|---|---|---|
| 01 | 4 | see below: mine |
| 02 to 04 | 7 | mine |
| 05 to 09 | 9, 9, 9, 9, 9 to 10 | mine, and in one place the letter of `MATH.md` |
| 10, 11 | **10** | F1: the test |

**Every other failure was a fault of my engine or of the letter of `MATH.md`, and the tests
were right each time.** I list them, because each is a thing the tests demonstrably catch in
an engine that was not written to pass them:

1. Cast stopped at a gap of 1e-6 m alone: early by more than 1e-3 of a short cast that comes in
   at a flat angle (`at_06_05_casts`, 12 casts). So a stop "at a small gap" must also look at
   the time that is left. The plan's cast does (4.8, "looks 5e-4 ahead").
2. Capsule on a polytope: second point taken a radius below the axis instead of where the
   normal leaves the leaning capsule (AT-06-01, 04, 06 with the margin 0.35).
3. Nearly parallel segments treated as parallel below a sine of 1e-3, the `PARALLEL_EPS` 1e-6 of
   `MATH.md` 1: wrong closest points of long capsules (AT-06-01, case ParallelEdges). **My own
   evidence that 1e-6 is too coarse** (PLAN 4.4 says the same for boxes).
4. GJK's closest-point rules (region tests in a fixed order, as in the textbook) went round in
   circles in sliver triangles, or stopped at a point that was not the closest: caught by
   `at_06_03` ("the points are not on the shapes"; "not the least distance, and no flag") and
   by AT-06-01 ("the contact normal does not part the shapes").
5. A distance that gave up at the limit with overlapping radii said "limit" and distance 0:
   caught by `at_06_03`.
6. EPA trusted for shapes that are apart by 1e-8 m: a depth of 0.1 mm for shapes that are
   apart (AT-06-06, 3 pairs in 10,800). Then: two points 1e-8 m apart trusted for the
   direction (AT-06-06, 1 pair).
7. EPA's corners taken from a face inside `A - B` that needed a move shorter by a rounding
   error: depth right, the two points 9 mm apart (`at_06_02`, edge on edge, 3 of 9,000).
8. Up to four points where two edges cross (`at_06_02`, 6 of 9,000).
9. **The face of the other shape** (three rules of mine, each wrong; `at_06_02`, edge on face):
   (a) the face most against the normal among those at the closest corner, which is `MATH.md`
   6.5 made a little better: a hull that lies on an edge has a face at the end of the edge that
   is more against the normal than the two beside the edge; (b) the face whose two edges at the
   corner rise least together: wrong at a corner with four faces or more; (c) the flattest
   edge, then the face whose other edge rises less: at a sharp edge that is the face that looks
   away. What passes is (d): the flattest edge from the lowest corner, then of its two faces
   the one most against the normal. **That is the new rule of PLAN 4.5. I came to it only by
   failing three times, so I have no second rule to offer, and I count this as evidence that
   the plan's rule is needed and right** (section 5).
10. **Which four points** (four versions; `at_06_02`): the deepest point itself must stay
   (`MATH.md` 6.6): covers 0.79 to 0.899 where 0.90 is possible; then any point within 0.1 mm
   of the deepest: passes face on face, but gives up an end of a lying edge; then both ends
   kept whenever the deep points lie on a line: 0.70 of a face that leans by 0.05 degrees; then
   only if the faces do not lie on each other (one leans more than 1 degree) and the two points
   are on one edge of a shape, the edge that rises least from the deepest point. That passes.
   See F3 and F5: the tests ask for the area on faces that lean less than 0.06 degrees, and
   for both ends of an edge whose faces lean more than 10 degrees, and for nothing between.

What my engine says where the two engines can be compared (the tests' own printout, release):

| | Planner's engine (run by me, `plan-engine-release-show.txt`) | Mine |
|---|---|---|
| The 13 tests | 13 pass | 12 pass |
| IDs that come back, least of 9 groups: face on face | 98.7% (3749 of 3799) | 98.8% (3754 of 3799) |
| edge on face | 97.8% (3230 of 3303) | 98.1% (3239 of 3303) |
| edge on edge | 97.4% (974 of 1000) | 98.1% (981 of 1000) |
| Cover, least of the 7,112 face contacts judged | 0.901 | 0.901 |
| Face contacts where four points cannot reach 90% | 594 of 7,112 | 594 of 7,112 (the oracle counts them) |
| AT-06-03: distance searches at the limit | 24,868 | 25,050 |
| AT-06-03: casts at the limit (random / touching in passing) | 0 / 131,580 | 0 / 0 |

So **the 95% and the 90% hold for a second engine with about the same room** (3 points above
95%; the 90% is met by construction in both, see F3). The plan's own figures (PLAN 4.6: 98.7,
97.8, 97.4) are what I measured for its engine.

**F1 in numbers.** The line that my engine fails is the last of `at_06_03` (`p06_limits.rs:544`):

```
AT-06-03: Seen { pairs: 1002000, apart: 771170, by_the_oracle: 62625, distance_flags: 25050,
                 cast_flags: 0, tangent_flags: 0, most_rounds: 32, most_cast_rounds: 20 }
panicked at acceptance\tests\p06_limits.rs:544:5:
a search never reached its limit: the pairs are too easy, or it does not say so
```

It wants `cast_flags + tangent_flags` above zero. In the random and adversarial pairs no cast
of either engine reaches the limit (`cast_flags: 0` in both). What is left is the test's
`check_tangent`: two equal spheres of radius 2^-6 to 2^36 m, one passing the other so that
they just touch, over a way of 1/8 to 64 radii. I ran exactly those 430 casts against both
engines (`cargo run --release -q -- tangent`; `tangent-plan-engine.txt`,
`tangent-review-engine.txt`):

| | Casts at the limit, of 430 | Of the 10 ways, by radius |
|---|---|---|
| Planner's engine (stops at a gap of 1e-5 m) | 226 | none up to 128 m; 2 at 256 m; 3 to 7 from 512 m to 2^20 m; all 10 from 2^21 m on |
| Mine (stops by the part of the motion that is left) | 0 | none at any radius; never more than 20 rounds |

So the line is passed by a cast whose rounds grow with the size of the shapes, and failed by
one whose rounds do not. Both report every cast that does reach the limit; the test checks
that, and my engine passes that check. With a stricter stop of my own (rule 65) my engine
passes the line too (`cast_flags: 9, tangent_flags: 250500`), and so does a cast that is
plainly wrong (the plan's "stops at 5 mm", which `at_06_05_casts` catches).

## 3. Each test against its AT text (item 3)

Read: `ACCEPTANCE.md` 1254 to 1338, and the six test files. "Easier", "harder" and "different"
are against the words of the AT.

| AT | The AT says | The test does | Verdict |
|---|---|---|---|
| 06-01 | all 10 pairs; sizes 0.02 to 5 m; ratio up to 1e3; the special cases of BRIEF 9 | 10 kind pairs x 12 cases x 30 pairs x 3 seeds = 10,800 pairs (5,501 overlap, 1,285 beyond the margin); margins 0.02 and 0.35 | as the text. The AT names no count |
| 06-01 | depth and normal from the overlap checker, 1e-4 + 2e-5 m, 0.5 degree | that for `penetration`; `contact` may take a face that is deeper by 5% + 0.1 mm | **different**, reading 3; right, see below |
| 06-01 | sizes 0.02 to 5 m | the small shape of the ratio case goes down to 5 mm | **harder**, reading 2; right |
| 06-01 | N-oracle: bounding spheres | a model of balls, refused for every kind pair but two spheres (9,716 of 10,800) | as the text |
| 06-02 | face on face, edge on face, edge on edge, for boxes and hulls; random poses | (box, box), (box, hull), (hull, hull); 1,000 pairs for each of 3 lies, 3 kind pairs, 3 seeds | **easier in two places**: see F4 (only this order of kinds) and F5 (no lean between 0.06 and 10 degrees) |
| 06-02 | 3 or 4 points whose hull covers at least 90% of the true polygon | 90% where four points can cover 90.09%, else 90% of the most that four can; one of the four must be within 0.1 mm of the deepest (`AS_DEEP`) | **different**, reading 1; right. 594 of 7,112 face contacts are judged by "the most that four can" |
| 06-02 | (no words for an edge) | edge on face: the points near the edge span 90% of its part over the face; edge on edge: exactly one point, within 0.1 mm of the crossing | **harder**, the test's own rules (reading 4); right |
| 06-02 | every point within 1e-4 m of both surfaces' contact region; never above 4 | as the text (`POINT`) | as the text |
| 06-02 | the same IDs come back for at least 95% of the points | 95% in each of the 27 groups of 1,000 pairs, not over all; and a second test: an ID that comes back names the same place | **harder**; right |
| 06-02 | N-mutation: only the deepest point | by the wrong engines (planner's and mine), not inside the test | as the text |
| 06-03 | 1e6 pairs; flagged and counted; "the engine's own counter is above zero" | 1,002,000 pairs over the three seeds; **both** counters must be above zero, the cast's by casts of equal spheres of up to 2^36 m | **harder than the text, and in a way that goes by a constant of the engine: F1** |
| 06-03 | a wall-clock guard | 300 s for the whole test | as the text (a guard, not a measure) |
| 06-04 | 1, 100, 1,000, 4,000 m; 4 ulp + the tolerance of 06-01 | as the text; also against the same pair at the origin; the pairs are shifted, not turned | as the text |
| 06-05 | 1e4 casts and closest-point queries per pair; lengths 0.01 to 100 m; first touch within 1e-3 of the length | 10 kind pairs x 10,000 over the three seeds; lengths 0.01 to 100 m; `TOUCH` 1e-3; a miss by less than 2e-5 m is counted and not judged (71 to 105 of about 10,100 for each kind pair) | as the text; **easier in one place: F4** (the moving shape is always the first of the ten pairs) |
| 06-05 | N-oracle: 20 fixed steps | as the text; refused for every kind pair (611 to 782 of 1,020 asked) | as the text |
| 06-06 | swapped: the opposite normal, the same depth and points; a common motion changes nothing | depth and normal for every pair; the points one by one for the 4,249 pairs where the oracle says there is one set of points; **IDs are not compared; casts are not swapped** | **easier**: F4 |

Seeds: every test takes the three fixed seeds of `p03_rng.rs` (`SEEDS`), as section 1 of
`ACCEPTANCE.md` orders. No test reads the clock but for the guard of AT-06-03.

**The ten readings of PLAN 14.**

| # | Reading | My judgement |
|---|---|---|
| 1 | 90% where four points can, else 90% of the most they can | **Right.** My derivation of the best four (section 4, point 3) gives the same numbers as the test's. But see F3: the test adds "one of the four as deep as any to within 0.1 mm", which the AT does not say |
| 2 | Sizes down to 5 mm for the ratio | **Right.** The other reading (ratio up to 250) would drop a BRIEF 9 case |
| 3 | 1e-4 + 2e-5 m for `penetration`, 5% + 0.1 mm for `contact` | **Right.** My engine needed exactly this room: its contact normal is a face's where EPA's direction is only a little better |
| 4 | Edge on face: 90% of the length of the edge | **Right, and needed**: without it an engine that gives one point for a lying edge passes (my rule 59 fails only this check). It should go into the AT text; the planner says "this rule is mine" |
| 5 | "A small target gap": 2e-5 m | **Right as an upper bound.** It is the room a distance has in AT-06-01. Both engines stop far below it (1e-5 m; mine by time). The test counts 71 to 105 casts per kind pair as too near and does not judge them |
| 6 | 1e6 and 1e4 together over the three seeds | **Acceptable, the weaker reading.** A third of each count for each seed. The whole Phase 6 suite runs in 15 s in release here, so the stronger reading would cost little. Not a finding |
| 7 | `MATH.md` 6.5 gives a face that does not touch | **Right**, section 5.3 |
| 8 | `MATH.md` 6.6 leaves less than 90% | **Right**: my rule 51 (6.6 to the letter) fails the cover test and the ID test |
| 9 | `MATH.md` 6.7 changes every ID when the reference changes | **Right**: my rule 53 (6.7 to the letter) fails the ID test |
| 10 | `overlap`, `shape_cast`, `closest_point` named by no phase | Not checked by an experiment; D-057 point 4 is read in section 10 |

## 4. The oracles (item 4)

**No code is shared.** Grep for `use ` and `phys_` in `acceptance/tests/support/p06*.rs`: the
files `p06_distance.rs`, `p06_overlap.rs`, `p06_region.rs`, `p06_judge.rs` and `p06_shapes.rs`
import only each other, `p03::num`, `p03::rng` and `std`. The one file that names the engine
is `p06_engine.rs`, which turns a pair into the engine's types and calls the four functions;
it computes no expected value (read: lines 1 to 116).

**Methods, against the planned engine and against mine:**

| Oracle | Its method (read in the file) | Planned engine | My engine | Shared method? |
|---|---|---|---|---|
| Distance (`gap`) | every corner to every face, every edge to every edge; no axis, no support function | GJK | GJK, closed forms | no |
| Depth (`overlap`) | separating axes: every face normal, every pair of edges with a sine above 1e-9, both ways, nothing pruned | separating axes, edge pairs pruned by the Gauss map | EPA | **with the plan: yes, by order of the spec** (`ACCEPTANCE.md` section 1, "Overlap checker ... brute-force separating-axis test"); with mine: no |
| First touch (`first_touch`) | golden section over the distance oracle, then bisection | conservative advancement | conservative advancement | no |
| Contact polygon (`region`) | every two border lines are crossed; a crossing inside all others is a corner | the incident face clipped side by side | both faces clipped in the plane of the normal | no |
| Best four (`best_four`) | every choice of four corners, one of them within `AS_DEEP` 1e-4 m of the deepest | **the same: every choice of four, `DEEP_ENOUGH` 1e-4, `0.9005 x whole`** (`honest_narrow.rs`) | the largest area with one within 1e-4 | **with the plan: yes**, see F3 |

So the depth oracle and the planned engine are the same mathematics in two codes. What stands
against a common mistake is (a) my engine, which gets its depth from EPA and agrees with the
oracle on every pair of AT-06-01, 04 and 06, and (b) the first derivation below.

**Three oracles derived again by me**, with other methods, and compared with the tests' own
oracles on pairs from the tests' own generator (`p06_shapes.rs`, `pair`). Program:
`review-1\oracle\src\main.rs`; it compiles the support files of the clone unchanged and does
not call the engine. Commands, in `review-1\oracle`: `./target/release/oracle.exe depth`,
`... cast`, `... region`. Outputs: `oracle-depth.txt`, `oracle-cast.txt`, `oracle-region.txt`.

1. **The depth of two polytopes (two hulls, box and hull, two boxes).** My method: the convex
   hull of all differences `b - a` of the corners, by brute force (every three points span a
   plane; it is a face if all points are on one side of it). The shapes overlap if the origin
   is inside; the depth is the least distance from the origin to a face. No face, edge or
   normal of either shape is used. 12 cases x 60 pairs for each of the three kinds:

   | Kinds | Overlapping for both | Depths differ by at most | One direction: differs by at most | Apart for both | Disagree | Left out |
   |---|---|---|---|---|---|---|
   | hull, hull | 357 | 5.0e-8 m | below 0.00005 deg (311 pairs) | 347 | **0** | 16 |
   | box, hull | 360 | 2.3e-8 m | below 0.00005 deg (310) | 343 | **0** | 17 |
   | box, box | 364 | 5.8e-13 m | below 0.00005 deg (313) | 356 | **0** | 0 |

   "Left out": pairs with more than 420 differences (two hulls of more than about 20 corners
   each); my brute force takes too long for them. The hulls that were compared have 4 to 64
   corners on one side. The 5e-8 m for hulls is the oracle's own approximation (it takes the
   face normals of the hull before its corners are rounded to `f32`); the tolerance of the
   tests is 2e-5 m. With a first, looser setting of my own program (a plane tolerance of 1e-9
   of the size) the two differed by up to 1.4e-6 m and four touching pairs were "0.1 um deep"
   for me and "apart" for the oracle; that was my tolerance, and it went with 1e-12.
2. **The first touch of a cast.** My method: the ray from the origin along the motion, cut with
   the faces of the same hull of differences: a closed form, no search, no distance. (It
   shares its hull with 1, so it is independent of the test's oracle but not of my first
   derivation.) 5 cases x 120 pairs for each kind, motions towards the other shape and beside
   it:

   | Kinds | Hits for both | The part of the motion differs by at most | Misses for both | Overlapping at the start for both | Disagree |
   |---|---|---|---|---|---|
   | hull, hull | 292 | 4.3e-6 | 163 | 119 | **0** |
   | box, hull | 325 | 4.4e-6 | 142 | 125 | **0** |
   | box, box | 345 | 4.5e-6 | 132 | 123 | **0** |

   The oracle's bisection ends at 1e-5 of the motion, so 5e-6 is its own step; AT-06-05 allows
   1e-3.
3. **The contact polygon, its area, and the best four corners** (the 90% of AT-06-02). My
   method: the face of B is clipped by the sides of the face of A one after the other, then by
   the line where the gap is the margin; the area by the shoelace sum; the best four by trying
   every four. 1,500 face pairs for each kind, made by me: a random face of B against a random
   face of A, twisted by any angle, leaning by 0 or by 1e-6 to 1e-2 rad, up to 0.8 of the face
   beside, 2 mm deep to 5 mm apart.

   | Kinds | Polygons for both | Areas differ by at most | Best four differs by at most | More than four corners | "Four cannot cover 90%": oracle / mine | None for both | Disagree |
   |---|---|---|---|---|---|---|---|
   | hull, hull | 1,368 | 7.3e-8 of the area | 7.3e-8 | 305 | 145 / 145 | 132 | **0** |
   | box, hull | 1,409 | 2.4e-10 | 2.4e-10 | 316 | 99 / 99 | 91 | **0** |
   | box, box | 1,423 | 4.8e-12 | 4.8e-12 | 311 | 82 / 82 | 77 | **0** |

   The rule "one of the four is as deep as any, to within 1e-4 m" lowered the best four in 2,
   2 and 3 of these polygons. So on faces that lean by up to 0.6 degree it is almost never the
   rule that decides; it decides when the lean is large against the size, see F3.

**Verdict on item 4: the oracles are independent in code, three of them are right to far
below the tolerances, and the one method they share with the planned engine (separating axes
for the depth) is confirmed by two other methods.** Not derived again: the distance oracle (my
engine's GJK agrees with it on every pair of AT-06-01, which is a second method, but I wrote
no third), `to_surface`, and the oracles for a round shape against a polytope.

## 5. The changed rules of PLAN 4.3 to 4.8 (item 5)

Program: `review-1\probe\src\stack.rs`. It calls only the public `contact`, with the margin 0.02,
so the same source runs against my engine (`probe`) and against the planner's (`probe-plan`,
which builds `clone-plan`). Outputs: `stack-plan-engine.txt`, `stack-review-engine.txt`,
`stack-plan-engine-points.txt`. Commands, each in its folder:
`cargo run --release -q -- stack`.

### 5.1 Two equal boxes exactly on top of each other (S1)

Two cubes of 1 m, the upper one 1 mm inside the lower one, 2,000 samples; in each sample the
upper cube is put at its place of rest plus a random shift of at most `jitter` in x, y and z
and a random turn of at most `jitter / 0.87` rad. "IDs back": the share of the points of a
sample whose ID was also in the sample before. The samples are independent, not a path, so
this is the worst case and not a forecast of a simulation.

| Jitter (m) | Planner's engine: IDs back | sets of IDs | nearest old point at most | My engine: IDs back | sets | nearest old point at most |
|---|---|---|---|---|---|---|
| 1e-8 | 56.3% | 2 | 0.28 um | 82.7% | 2 | 0.17 um |
| 1e-7 | 49.7% | 2 | 0.55 um | 34.2% | 13 | 0.38 um |
| 1e-6 | 42.9% | 46 | 2.6 um | 24.7% | 14 | 2.0 um |
| 1e-5 | 24.1% | 99 | **27 mm** | 24.0% | 15 | 0.021 mm |
| 1e-4 | 26.2% | 58 | **34 mm** | 26.5% | 14 | 0.20 mm |
| 1e-3 | 24.9% | 33 | **39 mm** | 25.1% | 14 | 1.9 mm |

(Both cubes turned by a common rotation and away from the origin; the lines with the cubes
along the axes are alike and are in the output files. Always four points; the normal turns by
at most 0.1 degree, with the jitter.)

The same cubes resting **beside** the exact place by 0.01 mm, 0.1 mm, 1 mm or half a cube,
shaken by a tenth of that or less: **100% of the IDs back, one set of IDs, in both engines.**

What this says:

1. **The known weakness of PLAN 4.6 is real, it is not a matter of "the last bit", and no ID
   rule cures it.** Whenever the upper box is nearer to the exact place than it moves in a
   tick, a point is "corner of A", "corner of B" or "edge of A x edge of B" by the signs of
   the offsets, and only about one point in four keeps its ID. My engine has other IDs, no
   reference face and another choice of four points, and loses as many. With IDs alone,
   Phase 8 will throw away about three quarters of the kept impulses of such a pair in each
   tick in which the sign of a small offset changes.
2. **The points themselves hardly move** (my engine: twice the jitter at most). So the cure
   belongs to Phase 8 and not to Phase 6: a point whose ID is not found takes the impulse of
   the nearest old point of the pair within a small distance. (Bullet matches by place and
   Box2D by ID, as far as I remember: UNVERIFIED, I opened neither in this run.) **Proposal:
   record this as a task of Phase 8 now**, with the scene "two equal boxes exactly on top of
   each other, and a tower of ten" in its acceptance tests; the weakness is named in PLAN 4.6,
   but nothing yet makes Phase 8 look.
3. **In the planner's engine the points do move, by up to 39 mm on a face of 1 m** (the table,
   from a jitter of 0.01 mm on). `stack-plan-engine-points.txt` shows such a sample: three
   points at corners, the fourth at `x -0.500000 z +0.488754`, 11 mm from its corner, where
   an edge of A crosses the nearly parallel edge of B. The cause is the rule of PLAN 4.7 "the
   first by ID whose area is within 2% of the largest" (`honest_narrow.rs`, constant
   `CLEARLY_MORE 1.02`). 2% of the area of a square of 1 m is a corner moved by 40 mm along a
   side, and 39 mm is what I measured. **Shown by a run:** in my copy of the planner's engine
   I set that one constant to 1.0 (and put it back afterwards; `cmp` against the file of the
   plan folder: equal). Then:

   | Planner's engine | nearest old point at most, jitter 1e-5 / 1e-4 / 1e-3 m | IDs back in S1 | The 13 tests | AT-06-02, IDs back, least: face / edge on face / edge on edge |
   |---|---|---|---|---|
   | with the 2% rule | 27 / 34 / 39 mm | 24.1 / 26.2 / 24.9% | 13 pass | 98.7 / 97.8 / 97.4% |
   | without it | **0.021 / 0.20 / 1.9 mm** | 24.2 / 26.3 / 25.1% | **13 pass** | **98.9 / 97.9 / 97.4%** |

   (`stack-plan-engine-without-the-2-percent.txt`, `plan-engine-without-the-2-percent-tests.txt`.)
   So the rule that is meant to "keep the same points while a body moves a little" makes a
   point of a resting box jump by up to 4% of its size where two edges nearly coincide, and
   **on the test's own measure it buys nothing: without it a few more IDs come back, not
   fewer.** It costs up to 2% of the support area, which is harmless, and it makes matching by
   place (point 2) harder, which is not. **Finding F6 (minor, plan): leave the 2% clause out
   of PLAN 4.7 and out of the change to `MATH.md` 6.6.** My engine takes the largest area and
   breaks ties by the IDs; it gets 98.8 / 98.1 / 98.1%.

### 5.2 A resting box that tips (S2), flicker between two and four points

A cube of 1 m on a floor, tipped about one lower edge from 0 to 3 degrees in 601 steps, the
edge 1 mm inside the floor. Both engines: four points up to 1.200 degrees, two points from
1.205 degrees on, **two changes of the set of IDs in 601 steps**, no flicker. 1.2 degrees is
where the far corners leave the margin (`asin(0.021 m / 1 m)`), as it must be. The 1 degree
rule has no part in this: the least direction is the floor's normal at every tip.

### 5.3 The new rule for the face of the other shape (S3, and section 2 point 9)

- For a **box** the new rule and `MATH.md` 6.5 always choose the same face: the three faces at
  a corner are square to each other, so the face of the flattest edge that is more against
  the normal is the face most against the normal. **Stacks of boxes in Phases 8 and 9 are not
  touched by this rule.**
- For hulls I came to the same rule independently, after three others failed (section 2,
  point 9). I count the rule as right.
- Tried to break it (S3): a hull whose lowest corner is the end of a keel (an edge) on one
  side and the tip of a nearly flat facet on the other, the two bent by 1 degree, on a floor,
  tipped from "keel flat" to "facet flat" in steps of 0.01 degree. Both engines: the two ends
  of the keel while the keel is the flatter one, then from 0.50 degree on the lowest corner
  and the two far corners of the facet. At the change the points that go and the points that
  come are at the same height (+7.7 mm, inside the margin), so no deep point is lost. With
  the letter of 6.5 the facet would be clipped at every tip, and with the keel flat its far
  end, 1 mm deep, would be missing. **Not broken.** What remains: at any tip one of the two
  (keel end, or facet corners) is inside the margin and not reported. That is a limit of "one
  face is clipped", not of the new rule.

### 5.4 The 1 degree rule (S4)

An edge of a cube lies across the rim of a larger box, 1 mm deep, and slopes down outwards by
0.2 to 2 degrees. The least direction is the common normal of the two edges; it leans from the
top face by the slope.

| Cube | Up to 1.00 degree | From 1.00 degree (planner), 1.02 (mine) |
|---|---|---|
| 1 m | 2 points: the crossing, and a corner 0.5 mm above the face | 1 point; nothing inside is left out |
| 0.1 m | 2 points: the crossing (1 mm deep) and a corner 0.85 mm deep | 1 point; **a corner 0.24 mm deep is left out** |
| 0.05 m | 2 points, the corner 0.92 mm deep | 1 point; **a corner 0.62 mm deep is left out** |

- The rule is right in what it adds: without it (`MATH.md` 6.4 alone) the change to one point
  comes as soon as the edge direction is better than the face by 5% + 0.1 mm, which here is
  below 0.05 degree, and a box leaning by 0.05 degree stands on one point.
- **It is a step, not a blend.** At 1 degree a contact of several points becomes one point.
  For a body larger than about 57 times its depth (`1 / sin 1 deg`) the points that go are
  above the surface. For a small one (5 to 10 cm at a depth of 1 mm) a corner that is inside
  the other body is no longer reported, up to 0.6 mm deep here. Whether a small box on a rim
  then rocks between one and two points at 1 degree I could not test: **NOT RUN, it needs a
  solver.** **Proposal for Phase 8:** a scene with a 5 cm box over a rim at 0.9 to 1.1 degree.
- **No test would notice any other angle.** AT-06-02's cases have their faces leaning by more
  than 10 degrees or by less than 0.06 degree (0.16 after the small move), see F5. In my
  engine the angle of PLAN 4.5 is one constant; with 5 degrees (rule 66) and with 0.1 degree
  (rule 67) in its place every test passes that passes with 1 degree (section 6). So
  "1 degree" is a free choice of the plan, and the tests give no reason for it or against it.

### 5.4a Faces that lean by 0.06 to 10 degrees: where no test looks (R4)

Program: `review-1\oracle\src\main.rs`, `leaning()`; the same source built against my engine
(`oracle`) and against the planner's (`oracle-plan`; `cargo tree` shows `clone-plan` as the
source of `phys_collision`). Command: `./target/release/oracle.exe lean`. Outputs:
`lean-review-engine.txt`, `lean-plan-engine.txt`.

A small box (0.1 to 1 m) lies on a face of a large one and leans by the angle of the row about
a random axis; its lowest corner is 2 mm inside to 2 mm above; both turned and shifted
together. 3,000 pairs a row. The points of `contact(0.02)` are held against **the test's own
polygon and the test's own rule for two faces** (`region` of the two faces with the margin,
`best_four`, thin regions left out as in `p06_manifolds.rs` 428 to 463).

| Lean (degrees) | 4 points | 3 | 2 | 1 | Cover of the best four below 90% | The deepest point missing | A point off a surface | Normal not the large face's |
|---|---|---|---|---|---|---|---|---|
| 0 | 3,000 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 0.06 to 0.2 | 3,000 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 0.2 to 0.5 | 3,000 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 0.5 to 1 | 2,997 | 3 | 0 | 0 | 3 (least 0.51) | 0 | 0 | 0 |
| 1 to 2 | 2,570 | 248 | 182 | 0 | **430** | 0 | 0 | 0 |
| 2 to 5 | 1,133 | 525 | 1,211 | 131 | **1,864** | 0 | 0 | 0 |
| 5 to 10 | 148 | 360 | 1,775 | 717 | **2,849** | 0 | 0 | 0 |

**The two engines give the same numbers in every cell** (the two output files are equal byte
for byte). What this says:

1. **Good news for the build:** in the whole range that no test looks at, two engines that
   were written apart, with other methods, agree on the number of points of every one of
   21,000 pairs; the deepest point is always there, every point is on both surfaces, and the
   normal is always the large face's. The step at 1 degree (5.4) does not show here: these are
   faces, and the least direction stays a face's.
2. **The test's polygon and the engines do not mean the same thing once a face leans.** The
   oracle's `region` cuts the polygon along the line where the gap is the margin, and counts
   the two ends of that cut as corners. Both engines drop every corner that is above the
   margin and add no point on that line. So for a box of 1 m that leans by 1.8 degrees the
   test's polygon is a strip with four corners, the engines give its two low corners, and
   the rule "3 or 4 points that cover 90%" would fail ("2 points on a face"). **If AT-06-02
   made leaning faces today, with the check it has, both engines would fail it in 14%, 62%
   and 95% of the pairs of the last three rows.** No test shows this, because the generator
   leans its faces by less than 0.06 degree, where the cut never comes.
3. So a leaning range cannot simply be added to AT-06-02; first somebody has to say what the
   contact of two leaning faces is. Two honest answers: (a) the corners inside the margin, as
   both engines do it (what I would write into `MATH.md` 6.6: nothing new for the solver, and
   as far as I remember what Box2D and Bullet do, UNVERIFIED); then the check is "every corner
   of the polygon that is a corner of the cut faces and inside the margin by more than 0.1 mm
   is inside the hull of the points, or four points cannot do it". (b) The strip up to the
   margin line, with points on that line: more points for a box that rocks, and a new kind of
   ID. **This is part of F5.**

### 5.5 The other rules

- **4.3, direction below 1e-7 m from the axes.** Right, and needed: my engine first trusted
  the two closest points down to 1e-10 of the size and gave a depth of 0.1 mm for shapes that
  were apart, and normals that changed when A and B were swapped (section 2, point 6). AT-06-06
  caught it.
- **4.4, `PARALLEL_EPS` 1e-12.** See 5.6.
- **4.6, IDs that do not name the reference face.** Right: my engine has no reference face at
  all and passes the ID tests with the same three kinds of ID. But see F7: the planner's
  engine has a fourth kind that the plan does not name.
- **4.7, the deepest point "to within 1e-4 m".** Needed: with the deepest point itself
  (`MATH.md` 6.6) my engine covered 0.79 to 0.899 where 0.90 was possible. The 1e-4 is also
  the test's own constant (`AS_DEEP`), see F3. For two boxes on top of each other all points
  are equally deep and this rule does nothing.
- **4.8, casts.** The look ahead is needed (section 2, point 1). The stop at 1e-5 m is an
  absolute length; that is what makes the planner's engine pass AT-06-03 and mine fail it (F1).

### 5.6 `PARALLEL_EPS` 1e-12 with `f32` input (S6)

Tried to break it: two long boxes (10 x 0.1 x 0.1 m), a long edge of one pressed 1 mm into a
long edge of the other, the two edges apart by an angle of 1e-8 to 1e-2 rad in 13 steps, the
common normal of the edges within 34 degrees of the diagonal between two faces, 400 pairs for
each angle; once along the axes at the origin and once turned and 300 m away, where the poses
are far from exact in `f32`. Expected value: the least overlap over all 15 axes of two boxes
in `f64`, with no pair of edges left out however parallel, computed by my own lines from the
poses as rounded to `f32` (`fifteen` in `stack.rs`).

Planner's engine (`parallel-plan-engine.txt`): **the depth is wrong by at most 5.9e-11 m at
every angle and in both places, and the normal is the same to 0.001 degree.** 5.9e-11 m is one
step of the `f32` result. Not broken.

Why it holds (INFERENCE): the sums are `f64`, so the cross product of two edges that are
1e-6 rad apart still has ten good digits; and a pair that is left out below 1e-6 rad can be
better than a face by at most the angle times the edge length, 1e-6 x 10 m = 0.01 mm, half of
the tolerance of AT-06-01. With the 1e-6 of `MATH.md` (an angle of 1e-3 rad) that bound is
10 mm, which is the 3 mm error of PLAN 4.4. For stacks: two equal boxes on top of each other
have all edges parallel in pairs. Below 1e-6 rad of twist the edge pairs are left out and
the faces decide; above it the edge directions are tried and lose to the face by the rule of
5% + 0.1 mm. The contact normal is the face's on both sides of the threshold, so nothing jumps
there.

## 6. Wrong engines the planner did not try (item 6)

Each is a switch in my engine (`clone\crates\phys_collision\src\narrow.rs`, `on(N)`), chosen by
the environment variable `P06_FAKE` in a build with `FROM_ENV = true` (`fake.rs`). Runner:
`review-1\fakes\run.sh`; one output file for each, `fakes\fake-N.txt`; `fakes\summary.txt`.
Each run is the six Phase 6 test files in release.

Two things to know when reading the table. (1) The honest engine fails `at_06_03` in its last
line (F1), so "caught by AT-06-03" below means another line of that test, and I name it.
(2) In a build that reads the variable, `e6_the_narrow_phase_allocates_nothing` fails in the
first call, because reading the variable allocates. That is the switch and not the fault. The
last row is a build without the variable, where E6 counts.

"New" means: not one of the 42 rows of `plan\wrong_list.txt`.

| # | Wrong engine (new) | Caught by | |
|---|---|---|---|
| 101 | the kinds in the other order are answered as (B, A) and nothing is turned back | AT-06-06 | caught |
| 102 | **IDs are array places when the first shape is the later kind** (hull, box) | nothing | **PASSES: F4** |
| 103 | IDs are array places when the first shape is the earlier kind (box, hull) | `at_06_02_an_id_that_comes_back_is_the_same_point` | caught |
| 130 | an ID does not say whose corner it is (changes meaning when A and B swap) | `at_06_02_ids_come_back_after_a_small_move` | caught |
| 104 | a resting box gets four points or two, by the last bit of the pose | cover test, AT-06-06 | caught |
| 105 | the normal is turned by 2 degrees, only between 44.5 and 45.5 degrees from A's y axis | AT-06-01, 04, 06, cover test | caught |
| 106 | only the first 32 corners of a hull are read | 6 tests: AT-06-01, 04, 06, the cover test, both tests of AT-06-05 | caught |
| 107 | a cast that starts overlapping is a miss | `at_06_05_casts` | caught |
| 108 | **a cast of zero length is a hit** | nothing | **PASSES: F8** |
| 109 | **a NaN in the input: panic** | nothing | **PASSES: F9** |
| 110 | **an infinity in the input: "far apart", no flag, no count** | nothing | **PASSES: F9** |
| 111 | a lying capsule gets one point when the polytope is A | AT-06-06 | caught |
| 112 | a gap above zero is given as 0 | AT-06-01, 04, 06, cover test | caught |
| 113 | the point on B is the point on A | AT-06-01, 04, 06, cover test | caught |
| 114 | every ID is 0 | both ID tests | caught |
| 116 | the counter goes up in every call | `at_06_05_closest_points` | caught |
| 117 | the distance search gives up after 6 rounds, and says so | 8 tests, the hashes among them | caught |
| 118 | the normal of a cast is its motion | `at_06_05_casts` | caught |
| 119 | a cast that passes within 1 mm is a hit | `at_06_05_casts` | caught |
| 120 | a face with more than four corners: only the first four | cover test | caught |
| 121 | every thousandth call is one `f32` step off | the hashes (run against run), AT-06-01, 04, 06 | caught |
| 123 | **a capsule with half height 0 never touches** | nothing | **PASSES: F8** |
| 125 | every answer is flagged and counted | `at_06_05_closest_points` | caught |
| 127 | two shapes smaller than 1e-20 m are "far apart" | `at_06_03`, line 308 (the points are not on the shapes) | caught |
| 131 | a cast whose moving shape is the later kind never hits | only the N-oracle of the hash test (answers that never change) | caught, by luck |
| 132 | **the same casts hit a tenth of the way early, with the normal the wrong way round** | nothing | **PASSES: F4** |
| 57 | only the very deepest point may stay (no 0.1 mm) | cover test (0.80, 0.899) | caught |
| 59 | a lying edge may give one end | cover test (the edge rule) | caught |
| 60, 63, 64 | three other rules for the face of the other shape | cover test | caught |
| 122 | the margin that the caller gives is not read (always 0.02) | AT-06-01, 04, 06 (their second margin, 0.35) | caught |
| 133 | **two faces that lean against each other by 0.1 to 5 degrees give one point** | only AT-06-06, in one pair of 10,800: `(Box, Box), ParallelEdges, pair 18, swapped: the contact points are not the same` | caught, **by luck: F5** |
| 134 | **the same from 1 to 5 degrees** | the same one pair | caught, **by luck: F5** |
| 135 | **two faces that lean against each other by 1 to 5 degrees give one point, the deepest, and the same point whichever shape is A** | nothing | **PASSES: F5.** One point where four are needed (CLAUDE.md rule 1) |
| 66, 67 | **the angle of PLAN 4.5 ("1 degree") is 5 degrees, or 0.1 degree** | nothing | **PASS: F5** (not faults; the angle is free) |
| 61, 62 | the angle below which my engine says that two faces lie on each other (my own rule for the ends of a lying edge, section 2 point 10) is 5 degrees, or 0.1 | nothing | pass (not faults; the same gap of the tests) |
| 65 | not a fault: a stricter stop for the cast | nothing | passes, and **`at_06_03` passes with it: F1** |
| 124 | (withdrawn: no fault. The difference of two near `f32` numbers is exact, so "the origins subtracted in `f32` beyond 2,000 m" changes nothing) | | |

Rows of the plan that I ran again as rules of my engine, with the same result as the plan's:
51 (`MATH.md` 6.6 to the letter), 52 (6.5 to the letter), 53 (6.7 to the letter), 55 (the cast
stops at 5 mm), 58 (no 1 degree rule): all caught.

**Two faults at once, and more:**

| Faults | Result |
|---|---|
| 106 + 114 (32 corners, IDs 0) | caught by 8 tests: the six of 106 and the two of 114 |
| 107 + 108 (casts) | caught by `at_06_05_casts` (107) |
| 104 + 105 (flicker, 45 degrees) | caught by AT-06-01, 02, 04, 06 |
| 109 + 110 | **passes** |
| 65 + 102 + 108 + 110 | **passes** (all but E6, which fails by the switch) |
| 65 + 102 + 108 + 109 + 110 + 123 + 132, built in (no variable) | all 13 tests pass, E6 among them; exit 0 (`fakes\seven-faults-at-once.txt`) |
| 135 alone, built in | passes all that the honest engine passes: 12 of 13, only F1's line fails (`fakes\fake-135-built-in.txt`) |
| **65 + 102 + 108 + 109 + 110 + 123 + 132 + 135, built in** | **all 13 tests pass; exit 0** (`fakes\eight-faults-at-once.txt`) |

No pair of faults hid each other: every fault that is caught alone was caught in company.

**The last row is the sharpest result of this review. One engine that (1) gives IDs by array
place when a hull is A and a box is B, (2) says a cast of zero length hits, (3) panics on a
NaN, (4) calls an infinity "far apart" without a flag, (5) lets a capsule without a cylinder
part touch nothing, (6) reports every cast whose moving shape is the later kind a tenth early
and with the normal the wrong way round, and (7) gives one point where four are needed for
every pair of faces that lean by 1 to 5 degrees, passes all 13 tests of Phase 6.** (The
eighth number, 65, is no fault; it is what makes F1's line pass.)

133 and 134 are caught only because the one point that the wrong engine keeps is not the same
point when A and B change places; no check counts the points of a leaning face. 135 keeps
the same point in both orders, and passes. That the fault of 135 is really on: with it every
one of 6,000 pairs of the rows "1 to 2" and "2 to 5 degrees" of section 5.4a has one point,
where the honest engine gives four points to 3,703 of them (`fakes\lean-with-fake-135.txt`).

**Count: 35 wrong engines of my own that the plan's list does not have** (30 faults: 101 to
114, 116 to 123, 125, 127, 130 to 135; and 5 wrong rules: 57, 59, 60, 63, 64); 124 withdrawn.
Beside them 5 variants that are no faults (61, 62, 65, 66, 67). **Passing: the seven faults
102, 108, 109, 110, 123, 132 and 135, and all five variants.** The order asked for at least
fifteen.

**The eight kinds the order names:** two at once: see above. IDs that change when A and B
swap: 101 and 130 caught, **102 passes**. Flicker between two and four points: caught. A wrong
normal only near 45 degrees: caught. Only hulls with more than 32 corners: caught (the tests'
hulls have up to 64 corners). A cast that starts overlapping: caught. **A cast of zero
length: passes. NaN and infinity: pass.**

**What the planner's own engine does with such input** (`odd-plan-engine.txt`; mine:
`odd-review-engine.txt`; `cargo run --release -q -- odd`). No panic and no long run in either.
For a position with a NaN, a position at infinity, a rotation with a NaN and a rotation of
all zeros, two cubes: `distance` says `Separated`, distance `inf`, both points NaN, no flag;
`penetration` says **a depth of `inf`, no flag**; `contact` gives **one point, no flag**;
`cast` says `IterationLimit` with a fraction of NaN and counts it. A margin of NaN gives one
point for two cubes that are 2 m apart, in both engines (mine has that hole too). A cast of
zero length: a miss if apart, a hit at 0 if overlapping, in both. A cast that starts
overlapping: a hit at 0, also when it moves away, in both.

## 7. D-056: the trees built again by the tick number (item 7)

Done by a second agent that I started, in `review-1\item7\` (its own clone of 578c49f). It
copied the plan's trial builder word for word from `plan\profile-raw\probes.patch` lines 81 to
162 into the clone and put one line into `World::step`, before the pairs are found: if the
tick is divisible by 10, both trees are cut in halves again. Its test is
`item7\clone\crates\phys_world\src\broadphase\tests\d056.rs` (365 lines).
**Checked by me:** the words of D-056 (`DECISIONS.md` 4860 to 4885); `broadphase.rs` 348 to
378 and 446 to 460; `probes.patch` 806 to 861; and I ran its test again
(`cargo test -p phys_world --lib d056 -- --nocapture` in `item7\clone`: 2 passed; output
`item7\d056-rerun-by-the-reviewer.txt`). My run gives the numbers of its report, cell for
cell. Everything else in this section is its report, not run again by me.

**Short answer. With the rule "the tick number alone decides, and the leaves keep their
boxes", pairs, queries, rollback and hashes stay identical. As D-056 is worded today, one
sentence of it says something else, and that reading loses pairs.**

**The experiment.** 12 seeds; 40 bodies (static, kinematic, dynamic, asleep, disabled; four
kinds of shape) and four balls at one place, for ties; three random host commands before
every tick (make and destroy bodies and shapes, move, change type, enable, sleep); 45 ticks.
Saved, as rollback snapshot and as image, at ticks **9, 10, 11, 19, 20, 21**: just before, at
and just after a rebuild, twice. Each save is played again to tick 45 and compared at every
tick, bit for bit, with the world that went on: the step report, the state hash, the whole
pair list, every leaf box, and 50 rays (`ray_cast` and `ray_cast_all`) and 24 `overlap`
volumes asked before and after the step. **Every one of these was equal in every replay**
(asserted by the test). What may differ without being a result was counted:

| Replay | Ticks compared | Tree nodes differ | Tree shape differs | What a too small buffer was left with differs | Snapshot size differs |
|---|---|---|---|---|---|
| the engine of today against D-056 (no restore) | 540 | 540 | 540 | 530 | 0 |
| **rollback into the world that went on** | 2,160 | **0** | **0** | **0** | **0** |
| **rollback into a world with other capacities and another past** | 2,160 | **0** | **0** | **0** | **0** |
| image read into a new world | 2,160 | 2,160 | 1,018 | 867 | 873 |
| rollback; the first step refused for pair room at a rebuild tick; reserve; step again | 720 | 0 | 0 | 23 | 0 |
| the same at another tick | 1,440 | 0 | 0 | 0 | 0 |
| rollback, then the trees halved at once | 2,160 | 2,125 | 866 | 686 | 0 |
| rollback, then `rebuild_broadphase()` | 2,160 | 2,160 | 1,018 | 867 | 873 |

68,996 times two hits of one ray were at one distance, and the answers were equal across
different trees. Its negative control: with `ray_cast` changed so that a tie goes to the hit
found first, the same test fails ("seed 0, tick 9: the queries"); so the comparison sees a
tie that goes by the order of the tree.

**A rollback to a tick just before and just after a rebuild.** The rollback snapshot holds
the trees node for node, and the tick is state.
- Saved at 9: both worlds step tick 9 with the same trees, and both rebuild at the start of
  tick 10 from the same trees.
- Saved at 10: the snapshot holds the aged trees from before the rebuild; both rebuild.
- Saved at 11: the snapshot holds the new trees after one refit; neither rebuilds before 20.

That is why the rule needs no new state, and it is the two rows of zeros above. It holds
only if nothing but `tick % 10` starts a rebuild: no counter of its own, no flag that a
restore clears, no measure of how good the tree is.

**With D-056 on in every world** (the agent's run): 16 acceptance targets of Phases 3 to 5
pass in release, the 165 unit tests of `phys_world` and `phys_collision` pass, the allocation
tests among them, and the hash files of the three determinism tests are the same with and
without it (MD5).

**What speaks against D-056 as it stands:**

1. **F2 (major, plan wrong): the words are not what was tried, and to the letter they are
   wrong.** D-056 says the step "builds both trees again from the stored boxes" and
   "`rebuild_broadphase` uses the same builder". The builder of the trial builds from
   nothing stored: it rearranges the leaves that are in the tree (`probe_build_by_halving`).
   The stored box of a shape and the box of its leaf are not always the same: `refit` leaves
   out every body that is not simulated (`broadphase.rs` 355 to 357), and `build_trees`
   (446 to 460) gives a leaf "the box that is used", `refitted(record.aabb, reach(now))`, not
   the stored box. The second test shows what the letter costs: a static shape loaded from an
   image whose stored box does not hold it has, for 15 ticks, a stored box that is not the box
   of its leaf, and both of its pairs are found in every tick; **"with the stored box in the
   leaf the next step found 0 pairs"** (my rerun, line 7 of the output). Wanted: "in a step
   the rebuild rearranges the leaves and changes no box; `rebuild_broadphase` and the load of
   an image make the leaves as today and are then cut in halves."
2. **F2, second half: the trial did not run the rule.** `probes.patch` 822 to 841 (read by
   me): the harness calls the halving itself, outside `step`, when its own loop counter,
   which starts at 1, is divisible by 10; and it compares one checksum over the pair keys.
   No query, no restore, no image, no refused step. By the agent's reading its scenes have no
   static, kinematic or sleeping body and no shape that is made or destroyed, so the static
   tree was empty and never cut. "In the trial the pair lists of every tick were the same
   with every policy" is true and is less than it sounds.
3. **F10 (major, a test is missing).** No test of the project restores at a tick just before
   a rebuild: the restore ticks of `at_04_02_pair_order_restore_and_rebuild` with the three
   seeds are 1, 300, 225, 67 and 190, none ending in 9. No test compares queries after a
   restore. The queries of AT-04-03 are asked at world ticks 14, 29, 44 and so on (the
   agent's reading of `at_moments`, `p04_queries.rs` 342 to 360), never right after a rebuild.
   So a build step 10 that kept a counter of its own, or cleared one in a restore, could pass
   everything. Wanted before build step 10: the experiment above as an
   acceptance test (saves at 9, 10, 11, 19, 20, 21; the four kinds of replay; reports,
   hashes, pair lists, boxes and queries with exact ties, before and after each step; a
   negative check with a tie that goes by the order of the walk), and the done-rule of step
   10 in PLAN (line 80, "pairs of every tick the same as before") widened to queries and
   restores. `d056.rs` in the clone is a working draft.
4. **Minor: the trees of two peers do not become equal again.** After the load of an image
   the node numbers differed in every tick and the shape in 1,018 of 2,160, also right after
   a step that rebuilt (43 of 228): the refit of the same step puts moved leaves in again,
   and ties there go by node number. The results were equal all the same. D-056 and `MATH.md`
   5.3 should say that nothing may ever read tree order, node numbers or tree size as a
   result. Two things do go by the history of the trees today, with D-056 or without: what a
   too small buffer of `ray_cast_all` and `overlap` is left with (documented as "must not be
   used"), and `RollbackSnapshot::size_bytes()`.
5. **Minor: a refused step.** Today a step that is refused has changed nothing but scratch.
   With the rebuild in front, a step refused at a rebuild tick has already cut the trees. The
   results after reserve and a second try were equal (row 5). It should be said in D-056 and
   in `ARCHITECTURE.md` (lines 189, 199 to 200).
6. **Minor: the cost.** "0.19 to 0.23 ms in every tenth tick" is the mean of a rebuild in
   `p06-2026-12-24-profile-repair.csv`; the worst single one in the same runs is 0.27, 0.32
   and 0.21 ms (at 10,000 bodies: mean 2.2 and 2.5, worst 2.3 and 3.1 ms). One run a policy
   and one seed, where `BENCHMARKS.md` section 1 asks for five runs, 1,000 ticks and the worst
   tick; the rebuild was timed outside `step`. The budget of PLAN 6 takes the median of the
   broad-phase; on a rebuild tick it is 0.2 to 0.3 ms above that (INFERENCE), which is the
   whole reserve (section 8, point 5). No new scratch memory is needed: `broad.motions` has
   the room, and the allocation tests pass with it.
7. Small: the centre of a box from minus to plus infinity is NaN (no world holds one today);
   the builder's loop that collects the leaves writes into an array of 64 without a check.

**Not checked:** another machine, CPU or wasm (that the builder gives the same tree
everywhere is from reading: `f64` add, subtract and compare, `total_cmp`, ties by shape
index); worlds above about 120 shapes and beyond 45 ticks for the replays; a builder that
makes its leaves from the state; timing (nothing was measured in this item).

**Judgement of "yes to D-056, option A": the evidence does not speak against A. It speaks
against a yes to the present words.** Yes to A with three conditions: the sentence of point
1; "the tick number and nothing else" written into the decision; and the test of point 3
written in the plan fix run and locked before build step 10. B stays sound, as D-056 says
itself.

## 8. The time budget (item 8)

Read: PLAN section 6. Measured with the same program against both engines
(`cargo run --release -q -- stack timing`; `timing-plan-engine.txt`, `timing-review-engine.txt`;
this PC, release, one thread, while two other programs of mine were running, so the absolute
numbers are a little high).

| | Planner's engine (throwaway) | My engine | PLAN section 6 says |
|---|---|---|---|
| Block of 1,000 boxes tilted by up to 0.5 degree, 10,476 pairs | 24.7 ms, 2.36 us a pair | 22.2 ms, 2.12 us a pair | 23.4 ms (throwaway) |
| Touching pair of hulls of 16 corners | 12.2 us | 3.3 us | |
| Touching pair of hulls of 32 corners | 37.0 us | 4.8 us | |
| **Touching pair of hulls of 64 corners** | **115 us** (the slowest 289 us) | **5.1 us** (the slowest 13 us) | "about 110 us" |
| Pair of 64-corner hulls with no contact | 11.5 us | 1.8 us | |

(Hulls: 216 hulls on a ball of 0.25 m, 0.49 m apart, 1,440 pairs, of which 29, 164 and 396
have a contact for 16, 32 and 64 corners, the same pairs in both engines.)

1. **Is section 6 honest? Yes.** Its two numbers that I could measure again are right (23.4 ms
   against my 24.7; 110 us against my 115). It says in bold that the 2.0 ms are a goal and that
   nothing shows they can be reached. It names the block of boxes as five times over. The
   numbers "with five cheap changes" I did not measure: **NOT RUN**; I did not build the
   planner's faster version.
2. **What it leaves out.** By its own estimate a pile has 3,000 to 6,000 touching pairs. At the
   1.03 us a pair it measured with the five changes, that is 3.1 to 6.2 ms for a pile of
   boxes: 1.5 to 3 times the budget, in the commonest case of a game. The 2.0 ms need
   0.33 us a pair at 6,000 pairs. The table says "five times" for the block and gives no
   figure for the pile.
3. **The stop rules are not strict enough. F14 (major, plan wrong), with point 4.**
   - "The mixed block takes more than 4 ms": the budget is 2.0 ms, so a result between 2.0 and
     4.0 ms, up to twice the budget, does not stop the run and does not have to be told.
   - **No rule names boxes.** The mixed block has 1,511 touching pairs of 10,628; the block of
     boxes has 10,476. A build could end with boxes five times over the budget and no stop.
   - Proposal: stop and tell if (a) the mixed block is over 2.0 ms, (b) a touching pair of
     boxes is over 0.35 us (2.0 ms for 6,000 pairs) after step 12, (c) the hull rule as it is.
     A stop is not a failure; it is the moment at which you decide about D-012 or the budget.
4. **The speedup that is missing: another method for hulls.** Step 4 of the list ("search the
   edges only near the closest features") keeps the separating axes. My engine finds the depth
   and the direction of two hulls with GJK and EPA and takes the two faces from the features
   EPA ends at. It passes the same tests (all but F1's line) and needs **5 us for a touching
   pair of 64-corner hulls where the separating axes need 115 us**, with nothing tuned. That is
   four times below the stop rule of 20 us, which the plan's own method misses by a factor of
   five. D-012 names exactly this as its exit ("SAT on 64-vertex hulls being too slow in Phase
   6 profiles"); `MATH.md` 6.8 has EPA as "assessed, not used". **The evidence speaks for
   deciding this before the build run and not at its step 12.** What it costs: EPA has its own
   hard cases; I met five of them and the tests caught each (section 2, points 4 to 8). I do
   not claim my engine is the product; I claim the method reaches the time.
   Also missing from the list: for boxes, the 15 axes as closed forms from the two rotation
   matrices (the list has "nine edge directions instead of 144 pairs", which is half of it);
   and no search over choices of four when there are four points or fewer, which is every
   contact of two boxes on top of each other (in `honest_narrow.rs` the search runs twice for
   a face contact; I did not check whether it is skipped for four points, and did not time it).
5. The budget itself: 1.4 + 2.0 + 4.0 + 0.4 = 7.8 of 8 ms. The 1.4 ms of the broad-phase are
   the worst of the measured 0.90 to 1.43, so there is no room in it; the 4.0 ms of the solver
   are a number of `MATH.md`, not a measurement. The reserve is 0.2 ms, 2.5%.

## 9. The four patches (item 9)

Done by a second agent that I started, in `review-1\item9\` (its own clone of 578c49f; raw
outputs in `item9\logs\`, `item9\A_apply_output.txt`, `item9\ci\results.txt`). I read the
`registry.rs` and `lib.rs` part of `P06-threads.patch` myself (lines 979 to 1206) and checked
three of its outputs against its report (`A_apply_output.txt`,
`logs\symbols_01_pe_compare.txt`, `ci\results.txt`). The rest is its report, not checked
again by me.

**Together in a fresh clone.** One after the other, in the order threads, accept, ci,
ci-hashes: `git apply --check` and `git apply` exit 0 for all four. In one `git apply` call
they do not apply, and `P06-ci-hashes.patch` alone fails on a tree without `P06-ci.patch`
(`patch failed: .github/workflows/ci.yml:90`); its header says "AFTER P06-ci.patch". After
all four: 5 files changed, 709 insertions, 115 deletions, one new file
(`acceptance/tests/support/p05_orders.rs`). No file is deleted. Tests in `acceptance/tests`:
98 before, 99 after; none removed, renamed or ignored.

**`P06-threads.patch` and the library: the behaviour is exactly the same.**
- By reading (mine): `Registry`, `Place` and `Held` get a type parameter `W: Word` with the
  default `AtomicU64`. For `AtomicU64` the two calls are the old ones with the old orderings:
  `swap_if` is `compare_exchange(from, to, Acquire, Relaxed)`, `put` is `store(to, Release)`.
  `take`, `hold`, `hold_free`, `open`, `close` and `drop` are otherwise context lines. The rest
  is visibility (`pub(crate)` to `pub`) and six doc lines.
- By a run (the agent's): `cargo build -p phys_ffi --release --locked` before and after. Both
  DLLs have 276,992 bytes. **`.text`, `.data`, `.pdata` and `.reloc` have the same SHA-256**
  (`.text 7b2be6cf9205b7fc` both). 25 bytes differ in the file: four time stamps, one 16-byte
  record in `.rdata` (taken for the debug id, not decoded), and one byte `5a -> 60`, the line
  number of a panic place in `registry.rs` (90 to 96, the six doc lines). The 14 exported
  names and ordinals are the same. Windows x86_64 release only.
- `phys_ffi` unit tests: 31 / 0 before and after, debug and release. The p05 tests: 30 / 0
  before, 31 / 0 after. The p05 hash files are the same before and after.
- The new tests on fewer processors (affinity mask): 1, 2 and 3 processors, 5 of 5 pass each.
  The old test on the right library: fails 1 of 5 with one processor and 3 of 5 with two
  ("too few worlds to show anything"). So finding m-f was seen again and is gone.
- Three faults of the agent's own in `registry.rs`: either half of M1 put back fails the new
  every-order test 3 of 3 and the real-thread test 10 of 10. **A third (the swap of
  `impl Word for AtomicU64` made a load and a store) passes the every-order test 3 of 3**, the
  31 unit tests and `p05_errors`; only the real-thread test sees it (10 of 10, as a crash).
  So "the test runs the library's own registry" is true of the generic text and not of the
  eight lines that are the atomic itself. **Finding F12 (minor, plan).**
- What becomes public Rust API of `phys_ffi` for one test: the module `registry`, the
  `pub unsafe trait Word`, `Registry::with_words`, `hold`, `hold_free`, `Held::index`, `open`,
  `close`, `Refused`; hidden from the documentation, not in the C interface. No `cfg(test)`,
  no feature, no branch on the parameter, so nothing behaves differently under test (rules 8
  and 15 hold). No entry of `DECISIONS.md` is about it. **F12.**
- The header of the patch compares "80,000 worlds" with the old "13,200 to 72,823". The new
  test makes four worlds a round, the old made one: like for like it is 20,000 rounds. On this
  PC, quiet, release, the old test made 10,427 to 25,185 rounds and 8.2 to 10.8 million worlds
  in its first part (new: 6,000,000). So "at least as much as before" holds on small machines
  and only roughly here. **F12.**

**`P06-ci.patch` and `P06-ci-hashes.patch`.**
- **No test is lost.** Every command of the old workflow is in the new one once for each
  system with the same text: format, lint, tests (debug), wasm32 and the gate's self-test in
  the debug half; tests (release), the native library and the call into it in the release
  half. Three jobs become six. A red debug step no longer skips the release tests.
- **Can a missing system look green?** The agent copied the two Python programs of the
  workflow by hand and ran 40 made-up cases against the old version, the version with
  `P06-ci.patch`, and the one with both. After the patches: a job with no machine, a job
  cancelled before a step, a job that failed before it wrote its file, a removed matrix entry,
  a renamed job, a failing `gh api`, an empty file, a file with one other hash: **all red.**
  Two holes of the old version are closed (a removed matrix entry and a renamed job with old
  files in the download were green before). One case is green with something missing in all
  three versions: a `checks` job that GitHub reports as "skipped" while files of an earlier
  try are in the download. The workflow cannot reach it today (`checks` has no `if` and no
  `needs`). **F13 (minor, plan):** it becomes reachable the day `checks` gets either.
- `P06-ci-hashes.patch` applied too early makes the run red, as its header says; never
  applied, the p06 hashes are not compared and nothing says so. The gate review of Phase 6
  should look for `"p06-hashes"` in `FAMILIES`.
- **Only GitHub can show:** that the six job names are exactly `checks (windows-latest, debug)`
  and so on (if not, the first run is red, not green); whether the list of jobs of a later try
  still holds the jobs that were not run again (if not, the new check makes every later try
  red: a false red, never a false green). **NOT RUN: no network was used.**

**`P06-accept.patch`.** Six places of `ACCEPTANCE.md` change. Its header says "No tolerance
gets wider and no range or count gets smaller, with one exception" (the 90% of AT-06-02). Two
more places can be read as easier, and you should say yes to them knowingly:
- AT-06-01: "... for the function that returns the least depth; the points of the contact
  function may lie along a face whose depth is worse by at most what `MATH.md` 6.4 allows."
  For `contact` that is 5% + 0.1 mm in place of 0.01% + 0.02 mm, and no 0.5 degree for its
  normal. It is reading 3 of PLAN 14, which I judge right (section 3); but it is a second
  place where the text asks for less, and the header names one. **F11 (minor, plan).**
- AT-06-03 and AT-06-05: "the fixed seeds together", the smaller of the two readings.
- It carries BC-60, 61 and 62 under one question ("only if you say yes to D-057, point 1").
- If the tests are locked and this patch is not applied, the tests ask for less than
  `ACCEPTANCE.md` says in AT-06-02.
- It does not yet say what F1 and F4 need (which counter in AT-06-03; the order of kinds).

## 10. Your decisions, held against the evidence of this run

| Decision | What my evidence says |
|---|---|
| **D-056, option A: yes** | **Yes to A, not yet to its words** (section 7): F2 and F10. Rollback, pairs, queries and hashes were identical in every replay I have. |
| **D-057 point 1** (90% of the most that four points can cover) | **Yes.** My own derivation of the best four gives the test's numbers (section 4, point 3); my engine reaches the same least cover, 0.901, and the same 594 of 7,112. The words "one of them as deep as any" are an addition of the test, fitted to the planned engine (F3); say yes to them knowingly. |
| **D-057 point 2** (`MATH.md`): `PARALLEL_EPS` 1e-12 | **Yes.** Not broken (5.6), and 1e-6 failed in my own engine (section 2, point 3). |
| the face of the other shape (6.5) | **Yes.** I came to the same rule after three others failed; not broken (5.3). |
| the reduction to four points (6.6) | **Yes to "within 0.1 mm of the deepest". The evidence speaks against the 2% clause** (F6): 39 mm jumps on a resting box, and without it the planner's own engine passes all 13 tests with more IDs back. Also missing from 6.6: what the contact of two faces is that lean by more than a few tenths of a degree (F5). |
| the IDs (6.7) | **Yes**, with F7: the planner's engine has a fourth kind of ID that the text does not name. |
| the stop gap of the cast | **Not as it stands: this is F1.** With an absolute gap of 1e-5 m the number of rounds that a touch in passing needs grows with the size of the shapes; for equal spheres of 256 m and more it is above the 20 of `TOI_MAX_ITER`, and the last line of `at_06_03` needs exactly that failure. With a stop that goes by the part of the motion that is left, the same casts end within 20 rounds at every size (my engine: 0 of 430 at the limit). Decide which stop `MATH.md` gets, and let AT-06-03 ask for what its text says. |
| also: the 1 degree of PLAN 4.5 | It is in the plan and in both engines. Point 2 does not name it (it may be meant under "the face that is clipped"). It should be named, and stand in `MATH.md` as [PROPOSED]: no test gives a reason for the number (rules 66, 67). |
| **D-057 point 3** (`step` does not call the narrow-phase before Phase 8; `World::debug_contacts`) | No evidence against. Not tested by me: every experiment of mine calls the four functions directly, as the tests do. |
| **D-057 point 4** (`overlap` for capsules and hulls by a short plan fix run "together with what the test review finds") | **Yes, and this review gives that run its list:** F1, F4, F5, F10, and from the minor ones F8 and F9. |
| **D-057 point 5** (the tests `p06_determinism` and `p06_alloc`) | **Yes.** The hash test caught three of my wrong engines (117, 121, 131), one of them alone. The allocation test passes for both engines, and it failed at once in every build of mine that read a variable in the first call, so it sees a single allocation. |
| **K23, K24 to Phase 11; K25 a known limit** | Nothing in this run touches them. The one thing near them: the patch check built and ran the C library (31 unit tests, 14 exports unchanged). **No evidence for or against.** |

## Slips of this run

1. The guard refused one read-only PowerShell command of mine that listed file sizes and named
   `docs\BRIEF.md` (a locked file) among them. Nothing ran. Redone once without the locked name
   (rule: "a locked file named in a read-only command").
2. The guard refused one read-only Bash pipeline of mine in the evidence folder: a `sed -E` with
   a pattern that had backslashes in it ("the command names \*, a protected file, and 'sed' is
   not one of the commands the guard knows to be read-only"). Nothing ran. Redone once with the
   Grep tool. My slip: STATUS.md says no pattern with a backslash in a shell command.
3. One read-only Bash command of mine had two `cd` in it (a `cmp` of two files in the evidence
   folder, then `git status --short` and `git rev-parse` in the project). The guard did not
   refuse it and nothing was changed, but STATUS.md allows one `cd` a command. Not repeated.

The two agents that I started (items 7 and 9) report no refusal of the guard. Each worked in
a clone of its own; neither changed anything in the project (`git status --short` at the end:
only this file, HEAD 578c49f).
