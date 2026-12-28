# Commit map: old hashes and new ones

On 2026-12-26 the user removed the co-author lines from all old commit messages. Only messages changed, but
every commit from the first changed one on has a new hash. **The other documents still name the old hashes**
(as they were when they were written); this table says which commit each of them is today.

- Old: the 220 commits of `refs/original/refs/heads/main`. New: the first 220 of `main`. Both in the order
  of `git log --reverse`. The first three commits kept their hash.
- **Checked on 2026-12-27 for all 220 pairs:** the two commits have the same tree, so the same files bit for
  bit, and the same subject.
- Hashes are cut to 12 digits, which is unique here. To find a short hash from a document, search this page
  for its first digits.
- A clone from GitHub has only the new commits. The old ones are in this PC's repository for as long as
  `refs/original` is there.
- The six tags `phase-00-approved` to `phase-05-approved` point at the new commits.

| No. | Old hash | New hash | Subject |
|---|---|---|---|
| 1 | d9d6a5c4ebce | d9d6a5c4ebce | starter kit |
| 2 | 6b167f09aba1 | 6b167f09aba1 | guard hook: use python on Windows |
| 3 | a97cc4d1e69f | a97cc4d1e69f | locked starter kit |
| 4 | 00bce6fb8d14 | af5fa2aa54d4 | P00 docs: research, comparison, brief challenges and a CHANGE recommendation |
| 5 | 5ca752f1737c | f0b571136559 | P00 fix: correct the lab's neighbours, D-001 wording, forum dates and tunneling speed |
| 6 | 0f30684b61f1 | 40a068f1eb67 | P00 docs: record the user's decisions and priorities; write the patch for two locked files |
| 7 | 58721f77c3c7 | 68f41ccc50b8 | P00 docs: lint list to 66 entries, four unstable-only names deferred to Phase 2; record the user's answers |
| 8 | ae58d3d5fd90 | 9b6898d5d9fd | P00 locked-file changes: G2.7 and BC-35 |
| 9 | 527368df3faa | af98c07cd090 | P00 approved |
| 10 | 72022f84d2d6 | 70ffc7bf6bd5 | E10: drop explain requirement |
| 11 | b0e220a2cac6 | ec554bf6e837 | P01 docs: specs, kill tests, brief patch and review; review findings NOT yet fixed |
| 12 | 2ebaf6269b17 | fb2732adefe8 | P01 fix: R1, KT-3 parts B and C can now be passed by correct physics |
| 13 | 674400a5c211 | 54f3f3b23ab9 | P01 fix: R8, every test in the full format; kill tests get negative checks |
| 14 | be11a1da635d | 95492300c029 | P01 fix: R2 and R11, grab force rule and complete kill-test text |
| 15 | 0ac788dde04a | 396f066fe866 | P01 fix: R6, R9, R14, bounce tolerance in ticks; rotation update fixed |
| 16 | ab514f5fb772 | e84d634a90ae | P01 fix: R3, R4, sweep rules for contact, kinematic bodies and the 20 mm band |
| 17 | 88ed84c7686e | c28f4f5631f7 | P01 fix: repair the text-check script broken in ab514f5; saved outputs regenerated |
| 18 | fcd1a5e10462 | 03ee597396dd | P01 fix: R5, R7, sleeping manifolds carried over; changed-body set out of the hash |
| 19 | 2d2f8dc29368 | 76b584e95206 | P01 fix: R10, solver comparison: settings, budget, ranking and tie rule fixed now |
| 20 | 5a243d7736f0 | d7cb813040cc | P01 fix: R12, R13, R15, joint sag, round-shape anchors, real checks in the script |
| 21 | 084fb26f6e75 | a0343f267025 | P01 fix: NOTES rows for R12, R13, R15 (missing from 5a243d7) |
| 22 | ce6e9565297c | 90fb0201719e | P01 fix: R16, R17, R18, R20: distance oracle, bullet and grab tests, capacity tests |
| 23 | 57ccc0c9441a | 4199ae4b1a26 | P01 fix: R19, R21: friction solved as one 2x2 block, cross-document repairs |
| 24 | 8b6557d6552b | 616a2f802291 | P01 fix: R22 and the end of the run: notes, status, decision notes |
| 25 | fe78bcd30ed6 | 86c34025bd39 | P01 review: fresh-context review 2 of the fix run (FAIL) |
| 26 | b47a2586c594 | f9b0fdf3d7ef | P01 fix: N1: friction at the limit opposes the slip (D-019); checks run with the limit on |
| 27 | 33c1da57142a | 1d630ad409ba | P01 fix: N2: AT-13-07 upper bound derived from the step scheme; the drop model has the sweep |
| 28 | 997eaad55c93 | 2db0408704a3 | P01 fix: N3 to N6: joint condition in the copy rule, the advancement loop written out, rolling spin, mean absolute error |
| 29 | fc5048cac5a7 | 15928a5e69e3 | P01 fix: N7 to N9: the scenes of AT-13-09, AT-10-08 and AT-07-05 written out |
| 30 | b1257c880c6d | c561aa035ed3 | P01 fix: N10, N11: the list of differences from D-002 completed (19); KT-3's spring as a stiffness |
| 31 | 136140d8ca58 | db092e0e4a69 | P01 fix: end of fix run 2: notes, status, saved outputs |
| 32 | 94c7688ba6b2 | fa34a4fcccbe | P01 fix: O-1: AT-08-03 states its start and a settling time; MATH 9.3 needs two tick starts above the speed; 10 of 60, not 0 |
| 33 | 3334331fcb8a | 2bd357798d58 | P01 fix: O-2: AT-08-01's rolling distance gets one derived tick term, on the far side |
| 34 | 84b5bf912ba8 | d7aa65a38d95 | P01 fix: O-3: AT-10-08 says the pushed body is square on; its speed rule checked in a 3D model; new open point O-4 |
| 35 | 8453f1b899df | 2dc97a0ab0df | P01 fix: end of fix run 3: notes, status, a marks check, saved outputs |
| 36 | 5cdd15492e2e | 88b2b717527e | P01 fix: D-021: the user's decisions of 2026-12-04 on O-4, O-1, AT-08-01 and AT-08-03 recorded |
| 37 | d9fc9c238a4a | c57774b3ef69 | P01 fix: O-4: AT-10-08's upper speed bound stays for the sphere; PROVISIONAL for box, capsule and hull until Phase 8 |
| 38 | 7fb83b8f439b | 66bbf0ca9419 | P01 fix: O-1: the corner cases of AT-08-03's stay range are PROVISIONAL (a known limit, revisited in Phase 8); the two 1 mm limits stay |
| 39 | e14497cfb949 | 3eb4c1e37345 | P01 fix: AT-08-01: the near side of the rolling distance gets the second term, v0 h / 7, with its derivation |
| 40 | 846f8a01946a | 1d20dab5ec30 | P01 fix: the table of PROVISIONAL items in ACCEPTANCE.md, named in the file's first lines and in its Phase 8 part |
| 41 | f4121b6b3abe | f795bd759c46 | P01 fix: DECISIONS-FOR-ANDREW.md: D-009 to D-021 in plain language |
| 42 | 34a57de83bf9 | 145972439281 | P01 fix: end of fix run 4: marks checked, NOTES.md and STATUS.md rewritten, saved outputs |
| 43 | 2a58e02c99e5 | a7170a13846b | P01 review: fresh-context review 3 of fix runs 2 to 4 (FAIL) |
| 44 | 735fdd55ddb9 | 35489398b9bd | P01 fix: D-022: the user's decisions of 2026-12-04 on review 3's findings M1, M2 and m1 to m5 recorded |
| 45 | 22e247d1f666 | 7b608f767cc2 | P01 fix: M1 and M2 reproduced in check script R on the rule as fix run 4 left it, before any change |
| 46 | a3fc0346cb51 | bf203136f224 | P01 fix: check script: the rule at the limit is the exact one-point law by five Newton steps (D-022); section U |
| 47 | d31a3a8473a2 | c0f3596eff72 | P01 fix: MATH 9.1: at the limit the exact one-point Coulomb law by five Newton steps (D-022, M1 and M2); D-018 rewritten |
| 48 | 4e1731596d0e | bd92e624b416 | P01 fix: the tests that rest on 9.1 (AT-08-03, AT-08-04, AT-08-10, scene 5); the dense sweep is not clean, so the PROVISIONAL mark and row stay (D-022, points 2 and 3) |
| 49 | 80ba0aa39e9f | 8de665b93a2d | P01 fix: O-5, a new open point: the 15-box stack of AT-09-01 does not rest in a model (found by the resting stack case of D-022, point 2) |
| 50 | dec06051b76a | 8d3aa35e45f2 | P01 fix: m1: AT-08-03's stay range reads tan(theta) <= 0.9 mu_s, so the corner value at which the PROVISIONAL cases are defined is inside it |
| 51 | 385ba2221282 | d38a72752f39 | P01 fix: m2: MATH 9.3's cost note includes the ticks a point spent on the old third branch |
| 52 | a45beedaa8c8 | 0a28b5ebc839 | P01 fix: m5: the addition to D-002 that no item named is Diff-20 and item 20 of D-015; the count is twenty |
| 53 | 418d7a607263 | 4b650fb4a78c | P01 fix: m4: check script: checks that could not fail are real checks now or are lines of output; "slides while it sinks" corrected |
| 54 | 3d032074aa9e | 19b028cc681e | P01 fix: D-022 point 4 written out; the cost of the rule counted by the check script; the plain-language page and STATUS.md brought up to date |
| 55 | 29a52dbcf661 | 7235adf4bab6 | P01 fix: m3: text checks: every check that read no file as it is today is taken out; the script now checks itself; groups for fix run 5 |
| 56 | c9349ca1229c | a5487cca3278 | P01 fix: fix run 5: the report (NOTES.md rewritten from the template) and the saved output of the text checks |
| 57 | d6301cc32b81 | a7f0b617ccbb | P01 review: fresh-context review 4 of fix runs 2 to 5 (FAIL) |
| 58 | 92a1fabe1a3c | b1495711d802 | P01 fix: D-023: the user's decisions of 2026-12-04 on review 4's findings M1 and m1 to m5, on O-1 and O-5, and on gate items G1.8, E8 and E11 recorded |
| 59 | 17968bc0946d | d70fb00e4fc7 | P01 fix: item 3 (D-023, point 3): O-5 is a known limit for Phase 9 |
| 60 | 07c13e2f9ec7 | eb672426c7e1 | P01 fix: item 1 (D-023, point 1; review 4, M1): KT-2's settle check measures from the settled pose |
| 61 | d3c9d7ddd4b8 | e5ea8789e07f | P01 fix: item 2 (D-023, point 2; review 4, m1): O-1 counted as MATH 8.4 writes the depth; the failing group is PROVISIONAL at 60 Hz |
| 62 | 702d8765e638 | acab04b772e5 | P01 fix: m2 and m3 (D-023, point 4; review 4): the bound 7 is for a point on or inside the box; the error table gives sample maxima |
| 63 | 92c55ac4e92c | e6f79f94ad4e | P01 fix: m4 (D-023, point 4; review 4): "at most 15 mm with no row acting" holds for a swept body only |
| 64 | de50cbed0feb | 78a60663d497 | P01 fix: --full (D-023, point 4): the secondary stack runs of section U go behind the flag; without it the script runs in under 5 minutes |
| 65 | 0d8a6933fe9f | 741d1355e92a | P01 fix: item 5 (D-023, point 5): what G1.8, E8 and E11 require is written out; the benchmark plan names two more things to report |
| 66 | 2cb11b0e5ca6 | b5949d9c3292 | P01 fix: m5 (D-023, point 4; review 4): the checks that could not fail now read the documents' numbers; 48 mutations show the changed checks failing; one digit of MATH 8.4 corrected |
| 67 | 9d989b1f807d | fcf78f72d334 | P01 fix: fix run 6 ends: NOTES and STATUS rewritten; the text checks of this run and their saved outputs; AT-08-04's notes give the model's two margins as MATH 8.4 reads the contact |
| 68 | c17642a51c61 | ec39a5e56c82 | P01 review: fresh-context review 5 of fix run 6 (PASS with known limits) |
| 69 | 3fed7e339b1a | 38e013ea1627 | P01 approval: the user's approvals of 2026-12-05 recorded (D-009 to D-023, BC-36); D-024; wording for review 5's n1 to n4; STATUS says ready for lock |
| 70 | fd8a4fb9f804 | d6c9de5e03a3 | P01 approved: brief patch, ACCEPTANCE.md locked |
| 71 | 709545e19c26 | 1ecc7df1aa6b | P02 locked-file changes: BC-37 and 8 lint entries |
| 72 | e8c040c31da5 | 1828d9823923 | P02 build: part A finished (scaffold and guardrails); gate check RED until the next lock |
| 73 | 822ad005a1f0 | 240ee2b63e1b | P02: lock new lint list in core crates |
| 74 | 27296a91da48 | 976eb8c82433 | P02 build B: D-027 (D-026 approved, licence MIT OR Apache-2.0, text-check script retired, two choices recorded) |
| 75 | b7e05cf56b0a | ca32184feb8c | P02 build B: item 1, guard patch for shell writes (P02-guard.patch, D-029 proposed) |
| 76 | a7cd07a93720 | 0f2d3f3b5d07 | P02 build B: item 2, Clippy lint cfg_not_test = "deny" in the five core crates (D-030) |
| 77 | 1b5c67576918 | 8efe67e12145 | P02 build B: item 3 in progress, kill-test harnesses and first results (G2.7) |
| 78 | 7a2fc529cdde | d23866c3cac9 | P02 build B: item 3, G2.7 results recorded (D-028, G2.7-RESULTS.md) |
| 79 | edbe620e007f | 862818d354ed | P02 build B: item 4 and end of run: G2.1 to G2.7 re-checked; NOTES and STATUS rewritten |
| 80 | b974d15ffd16 | 700e803042af | P02: guard reads shell commands, licence line |
| 81 | 962fa6377a1f | a84a87fb4210 | P02 wrap-up: D-031 (Path A with two conditions, guard patch approved, copyright holder, G2.5 waived); live guard test blocked |
| 82 | 802351c507e0 | 8f48385c813e | P02 gate review: PASS (G2.5 waived); 1 major, 4 minor findings |
| 83 | 7a45d0342e38 | 0db593584aac | P02 fix: gate review findings F1 to F4; one patch for the locked files; G2.5 MET (D-032) |
| 84 | b0c180641a9e | 32762feff6ba | P02 fix: CI result of the pushed fix commit recorded (run 48327205335, success on three systems) |
| 85 | b8d3eb851231 | 414d5ae57167 | P02 fix: NOTES.md, one paragraph of Evidence 3 corrected |
| 86 | 7316e64d6fbe | 9a1c262e2135 | P02 fix: gate review F1 F2 F3, cfg marker |
| 87 | eb5cbc317a4e | 8b580486810d | P03 plan: PLAN.md, 21 acceptance tests for AT-03-01 to AT-03-13, signatures only (D-033) |
| 88 | e9f3b8738016 | 3288cdd0cd2d | P03 plan: CI result of the pushed plan commit recorded (run 48403507497) |
| 89 | ba0f362c495f | 34124b3afae6 | P03 test review: FAIL, one blocker (sqrt compared to the unrounded root), three majors (AT-03-12 world bound, AT-03-09 never sees det::, rollback never saved with pending forces), choices a b c f i to accept before lock |
| 90 | 194e6b3721a5 | 6bd23622493d | P03 plan fix: test review findings B1, M1 to M3, D1, m1 to m12 (D-034); 25 tests, all fail at stubs |
| 91 | 9fc8b546219f | 5d2421068453 | P03 plan fix: CI result of the pushed commit recorded (run 48465405170); B5 recorded |
| 92 | ec3d612e98c2 | 7667a080a75f | P03 plan fix 2: the user's answers recorded (D-035); a disabled body ignores a push; a hull's 64 counted on corners; AT-03-12 unchanged, Phase 4 unlock planned; 26 tests, all fail at stubs |
| 93 | 3d7b39f2d088 | ac86d4610087 | P03 test review 2: FAIL, one blocker (AT-03-04's shrink check fails an honest engine with f32 state), three majors (AT-03-10 misses a grow-only buffer in step, no value check of the angular effect of a force or torque, AT-03-12 can be met inside 4 km now); 11 fakes run on a throwaway baseline engine |
| 94 | 65894e6d4374 | a0d1764c4acc | P03 plan fix 3: the second test review's findings (D-036); 31 tests, all fail at stubs; one part of the proof not given (B6: a std math module fails no test on one computer) |
| 95 | ce98b542fb0e | 76047626b355 | P03 plan fix 4: an infinity is not outside a det:: function's domain (D-037); B6 accepted as known limit K20; the shape rule decided; 31 tests, all fail at stubs |
| 96 | 3165ff21816d | ad9f6dc37cef | P03 tests locked |
| 97 | 068723fa1087 | 0c14ac4b46ac | P03 build step 1: Vec3, Quat, Mat3 with products summed in f64 and rounded once |
| 98 | 1b77e56aa8ea | fd467a3b6458 | P03 build step 1: Vec3, Quat, Mat3 with products summed in f64 and rounded once |
| 99 | 16090e2a2a0b | 9b2c3f27e42c | P03 build step 3: det sin, cos, sin_cos, tan, ported from FreeBSD msun |
| 100 | 947d522b7ad0 | 9823660db35f | P03 build step 4: det asin, acos, atan, atan2, exp, ln, ported from FreeBSD msun |
| 101 | dccecd7a768c | b38c22f3e4e2 | P03 build step 5: mass properties in phys_math::mass |
| 102 | c1aebe91da7e | 6976769ffd1c | P03 build step 6: shape data and convex hull assets in phys_collision |
| 103 | 4b39d1f1cb5e | 87f26df40341 | P03 build step 7: body records and the integrator in phys_dynamics |
| 104 | ca8d88e17ce7 | b54279bd6078 | P03 build steps 8 to 11, part 1: shape records in phys_collision, the wake measure in phys_dynamics |
| 105 | 1c1f2790a80b | 5c4bafee8db0 | P03 build steps 8 to 12: the world, the step, the state hash, the image, rollback, FixedStep |
| 106 | da4f398cb2a0 | 26f58f97400e | P03 build: notes for steps 8 to 12; AT-03-09 passes, the run stops for the CI patch |
| 107 | 2105d8390cb9 | ec57b816f51d | P03: CI compares hashes across platforms |
| 108 | c4ef6c233ad4 | 1da569157591 | P03 build step 13, part 1: tools/bench, the plain benchmark runner |
| 109 | 6a2cc0ba3825 | dd236ed20032 | P03 build step 13, part 2: the first benchmark results (rows B5 and B6, step, det, products) |
| 110 | 34447c1b9529 | 1cf6c4a04990 | P03 build step 14: README, STATUS, the spec lines for the port, NOTES from the template |
| 111 | f81ee1381f87 | 3d0b67bed43e | P03 build: the CI result of the push, in NOTES, STATUS and README |
| 112 | 6fcbb628ec25 | ae4264afd826 | P03 gate review: PASS, no blocker, three majors (README ulp claim, D-038 l assets at a restore, D-038 b shapeless body) |
| 113 | f4cbe34e9bc4 | 9115203a06d5 | P03 fix: the gate review's findings, by D-039 (M1 README, M2 assets at a restore, M3 push on a body with no mass, D-038 f and j, m4 to m9) |
| 114 | 16b77747caa0 | 2c96037b965e | P03 fix: the CI result of the push, in NOTES, STATUS and README |
| 115 | ec4e945d71de | e74fbff8ac8d | P03 approved |
| 116 | e323747e3988 | 4257a84a016a | P04 plan run: work in progress |
| 117 | 67c751cfda4a | 21059265be97 | P04 plan: the tests owed from Phase 3 (kinematic motion, sums in f64, free lists as stacks, the four D-039 rules) and the Phase 4 support module file |
| 118 | 4aa5e80a3794 | ad12c0918402 | P04 plan: AT-04-01 and AT-04-02 (pairs against brute force, order, restore through both snapshot kinds, rebuild); support files compile, format and lint |
| 119 | b14a9a14fbec | 059a1cae6222 | P04 plan: AT-04-03 (rays and overlap volumes against brute force) and the proposed AT-04-06 (query arguments) |
| 120 | 18b8d215332f | f597d20f3144 | P04 plan: AT-04-04 (body, shape and pair capacity; reserve; the scene of the pair test checked by the brute-force finder first) |
| 121 | dc6cdee86a44 | be68e507de37 | P04 plan: the proposed AT-04-05 (the world bound: commands and the loader refuse, a body that leaves is counted and not touched, pairs with bodies far outside) |
| 122 | 2d6188a862b4 | e70600f25c73 | P04 plan: E6 on the scenes of Phase 4 (no allocation in step, with its own counting allocator) and the part of AT-04-04 that counts allocations (a request above 2^24) |
| 123 | 14b4c971d21e | f6b2d5662719 | P04 plan: E5 on the scenes of Phase 4 (state, pair, box and query hashes, two runs compared, the file p04-hashes for the CI comparison) |
| 124 | 08f2a5f0ca1b | 2d598baef8fa | P04 plan: PLAN.md (steps, design choices, the world bound, the viewer package with its dependencies and licences, the scenes for E10, the table of G4.1 to G4.5 and E1 to E11, unclear spec items); a wrong file name in a comment of p04_capacity.rs |
| 125 | b21d3c174767 | 1ad5799951df | P04 plan: D-041 (the proposals that wait for the user) and BC-49 to BC-51 (proposed lines of the acceptance spec for AT-03-14 to AT-03-17, AT-04-05 and AT-04-06) |
| 126 | 1c2c5be1b53c | 08eb74695425 | P04 plan: NOTES.md and STATUS.md (the plan run's result: 22 tests written, 15 fail at stubs or at the missing bound, 7 owed tests pass, the 31 tests of Phase 3 pass; the gate check says PLAN: REVIEW THE TESTS) |
| 127 | 41778ac7f90c | bb5ce612a050 | P04 plan: the CI result of the plan run in NOTES.md and STATUS.md (run 49455491766: red on the 15 new tests only, the same on three systems); three corrections in PLAN.md, D-041, BC-49 and BC-51 |
| 128 | 18ea484a1138 | 0184fa63b3db | P04 plan fix: tests for the user's answers (the loader takes and counts bodies outside the bound; the limit of 2^24 pairs; the enlarged boxes in the image, format version 2), the stub World::out_of_range_bodies, and P04-locked.patch for the two locked helpers |
| 129 | b27ca7632b88 | 06fd414d0a5a | P04 plan fix: the counting allocator of Phase 4 keeps the test harness's own thread apart (it allocates when it prints that a test is slow, and a step that allocates nothing then failed) |
| 130 | e8dc0ad66edd | a40ae83e0bd5 | P04 plan fix: the user's answers as D-042; NETCODE.md 6 (the loader takes and counts bodies outside the bound), SNAPSHOT.md (image format version 2), MATH.md 5.2, ARCHITECTURE.md 4.2, 6, 7 and 8; PLAN.md with the licences of the viewer's crates; P04-accept.patch (BC-49 to BC-51) and P04-accept-more.patch (BC-52); shift_origin goes to the Phase 13 plan; NOTES.md and STATUS.md |
| 131 | 394719243553 | d482d44c0e2f | P04 plan fix: the CI result of this run in NOTES.md and STATUS.md (run 49548051989: red on the 17 new tests only, the same on three systems) |
| 132 | 91babc54c142 | 2fef8d4fd67b | P04 test review: FAIL, two major findings (pair capacity never tests a needed count beyond capacity + 1; the ray normal is not checked against the surface); 18 of 20 wrong engines caught; an honest throwaway engine passes all 55 tests; the patches apply and keep Phase 3 green |
| 133 | a6f682ed5e44 | 99782e0a8570 | P04 plan fix 2: the tests after the test review: pair cases where the last body adds many pairs at once (M1); the normal of a ray hit is the shape's surface normal (M2); 100 cases for each seed where they cost little (m1); the bound on the centre of mass (m3); an upper bound for grazing hits (m2); a floor for pairs of very different sizes (m8); rays that start inside a shape (m7) |
| 134 | 82edba2d64bd | 33aeee3ba298 | P04 plan fix 2: the user's order as D-043; P04-locked.patch (min <= max), P04-accept.patch (BC-49 to BC-51 and BC-53 to BC-55: the normal of a ray hit, many pairs at once, the real case counts); PLAN.md, ARCHITECTURE.md 6, STATUS.md (the Unity note for Phase 5) and NOTES.md; the honest engine passes all 55 tests, all 20 wrong engines of the review fail |
| 135 | 8cd5dbf65561 | 04847b5766c9 | P04 tests locked |
| 136 | 1ebd516d7e98 | 58199ea6f85f | P04: acceptance text for the locked tests |
| 137 | 7db7f3041d36 | d4c95153b7de | P04 build: D-044, the open choices of D-042 and D-043 accepted, BC-52 applied (the user's order) |
| 138 | 5c33a57901ef | e9eb88a33c40 | P04 build: D-044, the open choices of D-042 and D-043 accepted, BC-52 applied (the user's order) |
| 139 | 3192969f649e | 53be53aecb4b | P04 build: step 2, the dynamic trees of boxes in phys_collision: one pool of nodes, balanced by rotations, with a proved height and a walk on a fixed stack (unit tests only); NOTES.md of the build run started |
| 140 | b1acf1938e81 | 790ed94b3a59 | P04 build: step 3, the broad-phase in phys_world: a stored box for every shape, pairs found in stage 1 and sorted, refit in stages 6 and 8, a refused step when the pair buffer is full |
| 141 | ff6b3fe3fa45 | d0a3d7b20193 | P04 build: step 4, the stored boxes in the image: the loader's rules tested field by field, SNAPSHOT.md says version 2 is what the engine writes |
| 142 | e7216658dccb | ca6c7f85952a | P04 build: step 5, World::reserve for bodies, shapes, assets and pairs: all memory is taken in the call, at most 2^24 of each, nothing that is state changes |
| 143 | bab7249dd16f | 334234646e88 | P04 build: step 6, the world bound: create_body and set_body_state refuse a centre of mass beyond 4,000 m on an axis, a body that leaves is counted in StepReport and by World::out_of_range_bodies and is not touched |
| 144 | 5873ffd3170d | 95e3099c2730 | P04 build: step 7, ray casts and overlap tests against the real shapes: the trees choose the shapes, the order is by distance and shape index, a buffer that is too small is told the count |
| 145 | bc03961b4fcc | ec00d3010920 | P04 build: step 8, the hashes of the Phase 4 scenes are the same run against run, debug against release; P04-ci.patch for the locked CI file (not applied): CI compares them too, a job may take 60 minutes |
| 146 | 3ebc9346290a | 7bbd6e3ea24b | P04: CI compares Phase 4 hashes, 60 min limit |
| 147 | ad3b1a89824e | eba40ce6759c | P04 build: step 9, the benchmark runner times the broad-phase and the queries (modes pairs, refit, queries), through the public API only |
| 148 | b06b31a0cbea | 6198c756ebba | P04 build: step 9, the results of the broad-phase and query benchmarks (BENCHMARKS.md section 8, six raw files measured on ad3b1a8): the step of 1,000 bodies takes 4.6 times as long as in Phase 3, a restore 15 times, and 10,000 overlapping boxes take 110 ms |
| 149 | f26aaa62d4c7 | 96979ae5feb4 | P04 build: step 10, the debug viewer apps/sandbox_desktop with the seven scenes of PLAN.md section 7: camera, spawn, pause, single step, boxes and pairs, probes, save and restore, stats; one instanced draw call for each mesh; every motion and every query comes from phys_world |
| 150 | 8b0428bd7ada | c4a5e95470de | P04 build: the rollback snapshot copies the broad-phase trees, as NETCODE.md 2 says ("copied to save a rebuild"); until now a restore built them anew. The image loader still builds them. RollbackSnapshot::size_bytes counts the trees too |
| 151 | 76d6cb17602f | c40480f30d3d | P04 build: step 11, the documents: NOTES (criteria and evidence, the seven scenes, limits), STATUS, README (Phase 3 under "What exists today", Phase 4 with a test for each item), D-045 (twelve choices of the run, not approved), BENCHMARKS 8.4 measured again with the copied trees, the API block of ARCHITECTURE 6 as built, the chord in MATH 5.2 |
| 152 | 0af9e31c3a90 | 2dc195d57d59 | P04 gate review: PASS. No blocker; one major finding in a document (PLAN.md C1 still says the trees are in no snapshot); six minor. 15 of 16 mutations of the real engine fail a locked test; the stage-6 motion box has no test |
| 153 | 7702e0b2c74f | 9657efdec960 | P04 fix: gate review findings. D-046 approves D-045; PLAN.md C1 says that a rollback snapshot copies the trees (M1); a unit test holds the box of the whole movement in a tick (m1) |
| 154 | 6f2b3487b69f | 8b4d810391af | P05 plan: step 1, D-047, the signatures (C ABI 1.0, explicit mass, OutOfMemory, handle bits) with unimplemented bodies, and the native acceptance tests AT-05-01 to 05, E5 and E6. All of them fail at stubs, AT-05-05 at today's real abort |
| 155 | e859c11e9887 | 5f214df4ddd5 | P05 plan: step 2, PLAN.md, the Unity package with stubs and its six tests, the script that runs them, five patches for locked files |
| 156 | 3d4a0d7c234c | b7747906d703 | P05: CI retries macOS when GitHub has no machine |
| 157 | ab2abcee41a7 | 51e815bf5b9a | P05 test review: FAIL, no blocker. Four major findings: a C# layer that does the physics itself passes every Unity test (M1); out-of-memory through the C interface is tested only above 64 MiB (M2); a body of a destroyed world is accepted by the world in its place, at once when 63 worlds live (M3); the p05 tests are already in the lock record without the three patches, and the gate never runs Unity (M4). 21 fakes, handedness checked with my own script and against a real Rigidbody |
| 158 | 27685d7227a3 | be28151fdfd4 | P05 plan fix: step 1, D-049, the tests for M1 to M4 and the patches |
| 159 | 9a0091ff0e4c | 799961a91074 | P05 plan fix run: work in progress |
| 160 | f285e6549e47 | 5999d4683fa7 | P05 plan fix: the proof, run again in one go on the tests as they are now |
| 161 | a1dc76f6073c | 961f550a5a5d | P05 plan fix: D-049 e, and the wrong libraries in release |
| 162 | c6dd2a069c09 | 2718b732dc19 | P05 plan fix: the notes and the status of the finished run |
| 163 | a58ef31df2c3 | e666c552bcaf | P05 tests locked |
| 164 | ffb8ecff9119 | 1edfa1c15b5b | P05 build: D-050 (yes to D-049 a to e; the spike's second editor is 6000.7.1f1; Unity 7 after its release; CI billing), and the start checks |
| 165 | c00e4189770c | 84135afd93f2 | P05 build: step 1, handles as bits (to_bits, from_bits) and the walk over the body slots (body_slots, body_at), with two unit tests |
| 166 | b37ddc14ef0a | 86d954cc072d | P05 build: step 2, the mass the host sets (set_body_mass, BodyMass::Total, image field set_mass, format version 3); the run stands at BLOCKED |
| 167 | ee7f8bb9ccf7 | 1ea1eebc5f51 | P05 build: D-051 (the loader takes the set masses the call takes; a refused command that changes no content does not stop a run), with its unit test [skip ci] |
| 168 | 5daff0410307 | a0c111811d45 | P05 build: step 3, OutOfMemory from every call that takes memory (World::new, reserve, read_image, register_hull, save_rollback), with unit tests [skip ci] |
| 169 | f71ed1b9090a | 34df99376792 | P05 build: step 4, the conversion between Unity's axes and the engine's (convert::vector, axial, rotation, triangle), with five unit tests [skip ci] |
| 170 | e01027ff6c56 | 73b79ec61375 | P05 build: step 5, the C interface (the registry of 64 places, the panic guard, the 14 extern "C" functions, the handles), with 22 unit tests [skip ci] |
| 171 | 386746660310 | cb48c5c8a78b | P05 build: step 6, the probe of the calling thread's float settings (FpEnvironment for every call that steps or changes a world), with two unit tests [skip ci] |
| 172 | 0e301ddbdd0d | e5e804240a11 | P05 build: step 7, E5 on the scenes of Phase 5 (debug and release give the same 169 lines; P05-ci-hashes.patch still applies) [skip ci] |
| 173 | 08405e67c840 | 9fa27a843d55 | P05 build: step 8 unfinished, the Unity package's C# is written and compiles; the Unity tests are not run yet [skip ci] |
| 174 | dc3c111c0486 | e9fe0bbd76fd | P05 build: step 8, the Unity package: 9 of 9 Unity tests pass and the gate check is GREEN (77 of 77 locked Rust tests in debug and in release) [skip ci] |
| 175 | e3b4f98f8da5 | e0f195b27b1b | P05 build: step 9, the N-mutations: the float test fails with each of four changed probes; without the guard three locked Rust tests fail and the Unity editor ends with 0xC0000409 (the clone's gate check is RED) [skip ci] |
| 176 | 2113a776d616 | 91f79e7dae3d | P05 build: step 10, the spike on Unity's physics backend API: no-go on 6000.3.9f1; 6000.7.1f1 selects a plugin's backend in the editor and in the built player, and it is no go yet (SPIKE.md, D-052 waits) [skip ci] |
| 177 | 10505d0e85b0 | ab5f0ef4db8e | P05 build: step 11, the scenes U1 (tilted spins) and U2 (a forced panic) of the test project, played in the editor without a window; the package's README with the steps for a newcomer [skip ci] |
| 178 | 763192bee029 | 4f6dd437306c | P05 build: step 11, the benchmark runner's mode ffi (a step and a reading of every body through the C interface against the Rust calls), not yet run; D-053, the run's choices; the specs say what is built [skip ci] |
| 179 | 90cb0e82122e | 6c8435ddfb9a | P05 build: step 11, the results of the benchmark of the C interface (BENCHMARKS.md section 9, one raw file measured on 763192b) [skip ci] |
| 180 | 2b2b7dd6744d | cc7d291088dc | P05 build: step 12, the documents: README (built in phase 5, not yet through its gate), STATUS, the notes in the form of the build-run report; the final checks are not in yet [skip ci] |
| 181 | c8711d8d81e9 | c3451e43d881 | P05 build: E7, the step, the snapshots and the hash of the earlier phases measured again (BENCHMARKS.md 9.4, three raw files measured on 2b2b7dd) [skip ci] |
| 182 | 6bf0daae042a | 1760944bee16 | P05 build: the end of the build run: the gate check is GREEN (lock code 3059ba8ac36b), 77 of 77 locked Rust tests in debug and release, 9 of 9 Unity tests |
| 183 | a43fa6b5ec3e | 40423c713e93 | P05: CI compares Phase 5 hashes |
| 184 | b4b19aecf925 | f091883d857a | P05 gate review: FAIL, no blocker, two major findings (a Busy nobody caused; worlds lost at a script reload); gate check GREEN, CI green on three systems |
| 185 | 93a2947102e6 | 231bc64916b5 | P05 fix: M1, Busy means this same world and no other: the busy flag and the start of a place are one atomic number; new test p05_threads; D-054 [skip ci] |
| 186 | e4dda38a87cd | c191e93fcaca | P05 fix: M2, a script reload in Play mode frees every native world of the package (an editor-only assembly) and the scene goes on; Status is never Ok without a world; 72 reloads tested, 62 free places before and after. With it the code and the test of m2: World refuses on a component that was never active [skip ci] |
| 187 | 1579c238d362 | d46b968d38d7 | P05 fix: m3, candidates for locked tests: p05_reports and p05_give_back; a unit test for what no host can bring about (a sleeping body, a retired slot) [skip ci] |
| 188 | 4dc024429ec4 | a2e36ce55f2e | P05 fix: p05_threads, the part with the dead handle can now meet the fault it is for [skip ci] |
| 189 | c9bf0d2c3fd7 | 1003b35da93e | P05 fix: m1, the false sentences corrected (README, STATUS, FFI, SPIKE, DECISIONS); the review's surprises on the Phase 11 list; p05_threads says how often it catches the rarer half of M1 [skip ci] |
| 190 | 44fd44f8b4c6 | 883edc1cd6c6 | P05 fix: P05-fix.patch for the locked files: the gate runs the locked tests once in debug, python -P for the Unity tests, the guard allows that one command, two false headers [skip ci] |
| 191 | 838b8b1d6151 | 47364f1c4167 | P05 fix: the notes and STATUS of the fix run; the last gate check is not in yet [skip ci] |
| 192 | 20e5943e8e5a | e8da02df0bf4 | P05 fix: the end of the fix run: the gate check needs your approval of seven new test files and has no RED; 85 of 85 acceptance tests in debug and release, 12 of 12 Unity tests |
| 193 | 1dc09f4c704e | c708642c4a83 | P05: gate review fixes locked |
| 194 | 735e41dae0a6 | 55de3d7af3e4 | P05 gate review 2: PASS with known limits; M1 and M2 are fixed, the gate check is GREEN and CI is green on three systems; six minor findings, the first being that the new thread test depends on the clock and the processor count |
| 195 | f7a58a119fb3 | 82371518fea7 | P06 plan: item 1, housekeeping: D-055; README, STATUS, FFI.md and the package README are up to date with the second Phase 5 gate review (m-a, m-c, m-d, m-e and its section 7); the known limits K22 to K25 [skip ci] |
| 196 | cd3335d6ffe2 | 0162c30026db | P06 plan: item 2, the broad-phase profile: where the time goes, whether the trees get worse (they do, within 200 ticks, and then no more) and what the caches do; raw files, BENCHMARKS.md section 10, and a repair proposed as D-056 for the user to decide [skip ci] |
| 197 | f5b593987a2a | 53164340063f | P06 plan: item 6, the signatures of the narrow-phase; every body is unimplemented!() [skip ci] |
| 198 | 51eece421ab7 | c06d668dc01b | P06 plan: item 4, the acceptance tests AT-06-01 to AT-06-06: 11 tests in 4 files, oracles in f64 [skip ci] |
| 199 | 7918a3e1644a | bfc99d3981f0 | P06 plan: item 4, second part: two tests for the gate items E5 and E6, beyond AT-06-01 to 06 [skip ci] |
| 200 | ee3c29203eb6 | f2b407d82f89 | P06 plan: item 5, P06-threads.patch: the thread test no longer goes by the clock or the number of processors (m-f) [skip ci] |
| 201 | ea8b1567e36f | 2854204620f0 | P06 plan: item 3, PLAN.md, the CI patches, the spec patch and D-057 [skip ci] |
| 202 | 113f05e810ac | 68b0b7737f0d | P06 plan: NOTES.md and STATUS.md; the gate check says PLAN: REVIEW THE TESTS, no RED |
| 203 | 6d3a97324aad | 7610b0a71104 | P06 plan: what CI said, and a correction: a failing debug step also skips the release tests |
| 204 | 578c49f970eb | 17acb2d8124b | P05 outside gate report [skip ci] |
| 205 | 33c1d771d7b5 | bb0a71306a22 | P06 test review: FAIL, two blockers (F1, F4), fourteen findings [skip ci] |
| 206 | 7d9b8a5a73bc | fce47649dc3b | P06 plan fix: D-058, the decisions on the test review; deleted evidence folders marked [skip ci] |
| 207 | f9230f329813 | 169b2dabb92d | P06 plan fix: F9, F1 and D-012 in the signatures: a named refusal for bad numbers, counters for refusals and fall-backs, the stop of a cast [skip ci] |
| 208 | 784ea3738886 | fadc7ec6d342 | P06 plan fix: F1, F4, F5, F8 and F9 in the tests: turned casts, IDs in both orders, leaning faces, casts of no length, refused numbers [skip ci] |
| 209 | 2db5285dd358 | c6ff8765d970 | P06 plan fix: MATH.md and ARCHITECTURE.md follow D-058: where a cast stops, leaning faces, four points, three kinds of ID, EPA with a counted fall back, refused numbers, the rebuild [skip ci] |
| 210 | d360dc77d78d | d71591b71f09 | P06 plan fix: F10: saves around a rebuild tick, as a test (AT-06-07): passes on today's engine, catches a rebuild with its own counter [skip ci] |
| 211 | 72085d6a7c7b | 8bb1df9f881d | P06 plan fix: overlap with capsules and hulls (D-057, point 4): the test against an independent oracle, 10,000 volumes a scene, and P06-queries.patch for the locked argument test [skip ci] |
| 212 | 163ec9e1e387 | 6bccd0485f59 | P06 plan fix: F12, F13, F11 and the Phase 8 notes: D-058 points 10 and 11, corrected headers, the note where `checks` is defined, the texts of AT-04-03 to AT-06-07 [skip ci] |
| 213 | 18629631c621 | a0b9543865d4 | P06 plan fix: the contact stage of Rapier and Box3D on the plan's blocks: raw file, programs, BENCHMARKS.md section 11: 2.0 ms is not realistic with nothing kept between ticks [skip ci] |
| 214 | b4f26bcacdfc | 77efb3a62a60 | P06 plan fix: PLAN.md follows D-058: steps, method, refused numbers, overlap, trees, the budget with your three limits and the times of two other engines, criterion table, tests, lock counts; D-058 lists what the run chose [skip ci] |
| 215 | 403d7656d383 | ea5af848b901 | P06 plan fix: the proof: three right engines pass all 21 tests in debug and release, the seven faults of the review fail alone and together, both old lists run again, what passes and why; test times in the CI patch corrected [skip ci] |
| 216 | 0aac3ce8c808 | edbfad84f7e8 | P06 plan fix: other seeds: a count in p06_queries that hung on the seed no longer does; two faults of the reviewer's engine found, repaired and added to the list; MATH.md 6.1 and 6.3 say how it is done right; both fault lists run again [skip ci] |
| 217 | da0c3689d4d9 | 564d2bd14ed4 | P06 plan fix: more seeds: the negative check of p06_rebuild no longer hangs on the seed; when two capsules are side by side (MATH.md 6.1); D-058 list, point k [skip ci] |
| 218 | 465586235a3e | 00c008ccab47 | P06 plan fix: MATH.md 6.6, rule 2: which two points are the ends of an edge that lies, and that 0.1 mm is no edge; found by another seed [skip ci] |
| 219 | c2a268308df2 | 6138eb355433 | P06 plan fix: PLAN.md 15: seven finds of forty other seeds, all repaired; the right engines, both fault lists and the seven faults ran again after the last repair [skip ci] |
| 220 | 731f0c8ef7d0 | a7bd9de2c51d | P06 plan fix: NOTES.md and STATUS.md: gate check PLAN: REVIEW THE TESTS, no RED, lock code 2c8d89a605b3; 331 workspace and 85 earlier acceptance tests pass, 18 of the 21 new ones wait for the build run |
