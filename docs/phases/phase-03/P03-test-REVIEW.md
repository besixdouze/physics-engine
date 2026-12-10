# P03 test review (before the tests are locked)

- **Run type:** test review of the Phase 3 plan (the user's order of 2026-12-09). I did not
  write these tests. I edited no file in the project except this one.
- **Reviewed at:** commit `e9f3b87` ("P03 plan: CI result of the pushed plan commit
  recorded"), on Windows 11, `x86_64-pc-windows-msvc`.
- **Read:**
  - `docs/spec/ACCEPTANCE.md`: section 1 and AT-03-01 to AT-03-13 (lines 644 to 845);
  - `docs/spec/MATH.md`: the parts the order names;
  - `docs/spec/DETERMINISM.md`, `docs/spec/ARCHITECTURE.md`, `docs/spec/SNAPSHOT.md`;
  - `docs/spec/NETCODE.md` sections 3 and 6;
  - `docs/phases/phase-03/PLAN.md`, `NOTES.md` and `P03-ci.patch`;
  - `docs/DECISIONS.md` D-033;
  - `.github/workflows/ci.yml`;
  - every file in `acceptance/tests/p03_*.rs` and `acceptance/tests/support/p03*.rs`.
- **Throwaway copies:** two `git clone`s of the local repository in the session's scratch
  folder, outside the project. Every fake engine below was written there. Nothing from them
  is in the project, and the copies are not committed anywhere.

## Result

**FAIL.** The tests must not be locked as they are. Four things stand in the way:

- **One blocker (B1, test wrong).** AT-03-03 refuses a correct IEEE `sqrt`. No engine that
  follows `DETERMINISM.md` 4 can pass it. The fix is one line, shown and run below.
- **Two major findings for the user to decide (M1, M2: spec wrong or spec gap).**
  - AT-03-12 makes the loader accept a position of `f32::MAX`. NETCODE.md section 6 says
    positions must lie within a stated world bound.
  - AT-03-09 cannot see the math module at all in Phase 3.
- **One major finding where the test is easier than the spec (M3).** The rollback snapshot
  is never saved while forces are pending, so dropping them goes unseen.
- **A decision first (D1).** Locking the tests also decides five of the plan's choices
  that D-033 says the user has not seen.

Everything else is minor. Two things hold up well:

- Every oracle I rederived is right.
- Most of the cheap fakes I could think of are caught.

## Process: two stops by the guard

1. **First stop.** My first shell command put the gate check together with `git`, `rustc`,
   `mkdir` and `cargo` on one line. The guard refused it, because the line named
   `tools/gate/gate.py` next to a command it does not know to be read-only. Nothing ran:
   HEAD, `git status` and the scratch folder were unchanged. I asked the user, and the
   answer was "Go on": run the gate check alone on its line, name no locked file in any
   other shell command, record this stop here.
2. **Second stop.** Later a `grep` over `docs/DECISIONS.md` was refused, because the guard
   read the regex text `\.` as a protected path pattern. Nothing ran. I used the Grep tool
   for that file instead.

I did not work around the guard either time.

## Item 1: the gate check and the acceptance tests

`python tools/gate/gate.py check --phase 3 --type plan`, run alone at the start of the
review and again at the end. The two outputs were the same. The second one:

```
  running format: cargo fmt --all --check
  running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
  running workspace-tests: cargo test --workspace --locked --no-fail-fast
  running acceptance-debug: cargo test -p phys_acceptance --locked --no-fail-fast
  running acceptance-release: cargo test -p phys_acceptance --release --locked --no-fail-fast
  running core-metadata: cargo metadata --format-version 1 --no-deps

VERDICT: PLAN: REVIEW THE TESTS
  [approval] New protected files need your review: acceptance/tests/p03_alloc.rs, acceptance/tests/p03_determinism.rs, acceptance/tests/p03_mass.rs, acceptance/tests/p03_math.rs, acceptance/tests/p03_motion.rs, acceptance/tests/p03_state.rs, acceptance/tests/support/p03.rs, acceptance/tests/support/p03_host.rs, acceptance/tests/support/p03_image.rs, acceptance/tests/support/p03_mass.rs, acceptance/tests/support/p03_num.rs, acceptance/tests/support/p03_push.rs, acceptance/tests/support/p03_rigid.rs, acceptance/tests/support/p03_rng.rs, acceptance/tests/support/p03_scenes.rs, acceptance/tests/support/p03_trig.rs
  [warn] Command 'workspace-tests' failed with exit code 101 (can be expected in a plan run; read the output)
  [warn] Command 'acceptance-debug' failed with exit code 101 (can be expected in a plan run; read the output)
  [warn] Command 'acceptance-release' failed with exit code 101 (can be expected in a plan run; read the output)
  [warn] 72 code markers to read (see the marker list)
  [warn] NOTES.md has not changed since the last report. It may be stale.
Lock code: 42a011a2a90b
```

`cargo test -p phys_acceptance` (debug): the 21 Phase 3 tests all FAILED, and every
failure was a `not implemented` panic in an engine stub. The crate has no acceptance tests
from earlier phases. Its two other test targets ran 0 tests and reported `ok`. The panics,
test by test:

| Test | Stub it stopped at |
|---|---|
| at_03_01_free_fall_matches_the_integrator | config.rs:39 |
| at_03_02_sphere_box_capsule_closed_forms | config.rs:18 |
| at_03_02_hull_and_compound_against_two_oracles | config.rs:18 |
| at_03_02_inward_winding_is_refused | mass.rs:43 |
| at_03_03_sin_cos_tan_within_2_ulp | det.rs:14 |
| at_03_03_inverse_exp_ln_sqrt_within_their_ulp | det.rs:34 |
| at_03_03_min_max_clamp_follow_the_one_rule | det.rs:71 |
| at_03_03_quaternion_and_matrix_helpers | types.rs:87 |
| at_03_03_body_point_moves_at_w_cross_r | types.rs:65 |
| at_03_04 to at_03_07 | config.rs:18 |
| at_03_08 (both tests) | config.rs:18 |
| at_03_09_same_hashes_run_against_run | config.rs:39 |
| at_03_10_no_heap_allocation_in_step | config.rs:18 |
| at_03_11_forces_and_impulses | config.rs:39 |
| at_03_12 (both tests) | config.rs:18 |
| at_03_13_damping_is_what_the_document_says | body.rs:72 |

**Did the oracle and negative checks run before the stub?** Yes, where a test has a check
that needs no engine. The printed lines show it:

- AT-03-01: the resolving shares.
- AT-03-03: the trig oracle self-checks, the product models, and the N-oracle at 100.0%.
- AT-03-04 and AT-03-05: RK4 against the closed form, and the three wrong models rejected
  in every flip case.
- AT-03-06: the reference model passes; no normalisation and half the angle are rejected.
- AT-03-07: "fixed ticks agree on 4 host loops; variable dt is rejected on 3".
- AT-03-10: the N-oracle line.
- AT-03-11 and AT-03-13: the N-oracle counts.

Five tests have no such check. Their negative checks are N-mutations, which need an
engine. These five stop at their first engine call:

- AT-03-08 replay: only the FNV-1a vectors at `p03_state.rs:145-147` run first.
- AT-03-08 coverage.
- AT-03-09.
- Both AT-03-12 tests.

This matches NOTES.md Evidence 2.

## Findings, most severe first

Each finding is labelled **test wrong** (the test does not do what the spec says),
**spec wrong** (the spec is contradictory or cannot be met as written) or **spec gap**
(the spec claims something that nothing measures).

### B1. Blocker, test wrong: a correctly rounded `sqrt` fails AT-03-03

- **Where.**
  - `acceptance/tests/p03_math.rs:23` sets `SQRT_ULP = 0.0`.
  - `p03_math.rs:381-385` compares `det::sqrt(x)` with `trig::sqrt(x)` through
    `Worst::value`.
  - `support/p03_trig.rs:322-324`: the oracle is `f64::from(x).sqrt()`, **not** rounded
    to `f32`.
  - `support/p03_num.rs:254-263`: `ulp_error` measures from that unrounded value.
  - So any `f32` result whose root is not an exact `f32` is more than 0 ulp off: the
    special point `2.0` (`p03_math.rs:299`) and nearly every random input.
- **Spec.**
  - ACCEPTANCE.md line 696: "Expected: the correctly rounded value, computed in the
    support folder with `f64` and rounded to `f32`."
  - Line 700: "`sqrt`: 0 ulp (IEEE)."
  - DETERMINISM.md 4: "`sqrt` is the language's (correctly rounded)."
- **Evidence (RUN).** In the throwaway copy, `det::sqrt(x) = x.sqrt()`:

  ```
  sqrt                     worst error 0.500 ulp (limit 0)
  thread 'at_03_03_inverse_exp_ln_sqrt_within_their_ulp' panicked at acceptance\tests\p03_math.rs:155:9:
  sqrt: 0.500 ulp, limit 0 ulp, seed 0x35eed00000001; input 0.99999994: got 9.9999994e-1, true value 9.999999701976772e-1
  ```

  `9.9999994e-1` is the correctly rounded `f32` of the true root. The test refuses
  exactly the implementation that the spec prescribes.
- **Proposed fix (tried in the copy only).** Compare with the rounded value: in
  `p03_math.rs:383`, `worst.value(&x, det::sqrt(x), f64::from(w as f32))`. Rounding an
  `f64` square root to `f32` is correctly rounded, because `f64` has more than
  `2 * 24 + 2` bits. That is the known result on double rounding of square roots; it is
  INFERENCE here, since I did not open a source for it in this run. Results in the copy:
  - IEEE `sqrt`: `sqrt worst error 0.000 ulp (limit 0)`, three seeds, test `ok`.
  - A wrong `sqrt`, `x * (1 / x.sqrt())`: `sqrt: 2.000 ulp, limit 0 ulp`, test FAILED.

  So the fixed test still catches a non-IEEE `sqrt`.

### M1. Major, spec wrong: AT-03-12's poison image contradicts NETCODE.md 6

- **Where.** `p03_state.rs:891-898` writes `position = f32::MAX` and
  `linear_velocity = f32::MAX` into an image. It then requires `read_image` to accept it:
  `panic!("an image with a huge and finite velocity was refused ...")`.
- **Spec.**
  - NETCODE.md line 156-159, stage 3 of the loader: "Every float is finite. ... **Positions
    lie within a stated world bound.**"
  - ACCEPTANCE.md lines 828-831: "a test-only snapshot image with a **huge velocity**,
    loaded through the normal loader, reports `NonFinite` on the next step".
  - PLAN.md R7 cites NETCODE.md line 171 ("whether the state is sensible") but not line
    159.
- **Why the test made this choice** (INFERENCE from the arithmetic; no engine exists to
  run it). A finite velocity alone does not give a non-finite state on the next step.
  `x += h v` with `v = f32::MAX` adds `h * 3.4e38`, which is `7e35` to `1.4e36` for `h`
  from 1/480 to 1/240. That is finite. `x` reaches infinity only after about `1/h`
  substeps, which is 60 or more ticks at 60 Hz. The test therefore puts the body at
  `f32::MAX` as well, which a loader that enforces any world bound must refuse.
- **What follows.** As written, AT-03-12 forbids the world bound that NETCODE.md requires.
  And a "huge velocity" alone, as the spec has it, cannot meet the spec's "on the next
  step" with Phase 3 physics, unless the step squares the velocity somewhere.
- **Options, for the user.**
  - (a) State in NETCODE.md (and D-033) that Phase 3 has no world bound beyond `f32`'s own
    range, and give the phase that adds one. The test stays as it is. ACCEPTANCE.md's "a
    huge velocity" then needs "and position" (a locked file: BRIEF_CHANGES.md).
  - (b) Choose the world bound now. Then change the test: the image puts a body inside the
    bound with a huge velocity, and the next step must report an error. Which error, an
    existing `NonFinite` or a new "left the world bound", is a design decision.
  - (c) Poison the world through another field whose next step must overflow, such as an
    angular velocity whose `|h w / 2|^2` overflows in the rational turn of MATH.md 3.3.
    This depends on how the turn is coded, so I do not recommend it.

  My recommendation is (a) for Phase 3, with the bound named as a later phase's item.
  It changes the least and is honest about what exists.

### M2. Major, spec gap: AT-03-09 does not compare the math module across platforms

- **Where.**
  - `p03_determinism.rs`: falls, flips, spins and state worlds. None of them calls a
    `det::` function. DETERMINISM.md 4 says so itself: "the free-rotation rule needs no
    trigonometry. The hot loop uses `sqrt` and division only."
  - AT-03-03 measures accuracy, within 2 ulp. It does not measure equality between
    platforms.
- **Spec.**
  - ACCEPTANCE.md line 788, AT-03-09: "One deterministic math module; same hashes
    everywhere".
  - Line 797, "Catches: std math".
  - Line 798, "N-mutation: call `f32::sin` once".
- **Evidence (RUN).** A `det` module made only of std `f32` calls (`x.sin()`, `x.asin()`,
  and so on) passes AT-03-03 on this PC. The worst errors:
  - sin 0.527, cos 0.527, tan 0.501;
  - asin 0.758, acos 0.634, atan 0.500, atan2 0.512, exp 0.500, ln 0.506;
  - min, max and clamp pass.

  Only `sqrt` fails, and that is B1. The N-mutation "call `f32::sin` once" cannot change
  any Phase 3 hash, because no scene reaches `det::sin`. So in Phase 3 the only guard
  against std math is the lint list (G2.4).
- **Proposed fix (a test change before lock).** Add to the hash file of `at_03_09` one
  line per `det::` function: the FNV-1a of the output bits over that function's seeded
  AT-03-03 inputs, special points included. The CI job then compares the math module run
  against run, in debug and in release, on every system, with no stored values.

### M3. Major, test easier than the spec: a rollback snapshot that drops pending forces passes

- **Where.** No rollback is ever saved while forces are pending:
  - `support/p03_scenes.rs:955-983` (`replay_check`) saves right after a step.
  - The AT-03-12 tests save after `inputs()` then `plain_step` (`p03_state.rs:856-860`,
    `897-903`).
  - Under choice f a force lasts one tick, so `force` and `torque` are zero at every save.
    After a restore the hash compare at `p03_scenes.rs:991` sees zero on both sides.
  - The coverage test checks `force` and `torque` only through `read_image`
    (`p03_state.rs:199-249`), never through `save_rollback`/`restore_rollback`.
    SNAPSHOT.md 7 says that check 5 alone covers the rollback snapshot.
- **The fake that passes** (INFERENCE from the code path; NOT RUN, since it needs a
  working World). A `save_rollback` that copies everything but the force and torque sums.
  A host that applies its forces and then saves (common in a Unity `FixedUpdate`) would
  lose them on rollback, and every Phase 3 test would stay green.
- **Proposed fix.** In `replay_check`, call `self.inputs()` once more after the save
  tick's step and before `save_rollback`. Do the same before `image_of`, as the coverage
  test does at `p03_state.rs:199`. Also replay from that point, so the pending commands
  are part of the saved state.
- The same blind spot covers any field the inputs never change between save and restore.
  SNAPSHOT.md 5 ("The limit, stated") already says this in general; M3 is the instance
  that matters most for netcode.

### D1. Decision before lock: locking the tests decides choices a, b, c, f and i

D-033 (`docs/DECISIONS.md` lines 3078-3083): "**Not yet** seen or decided by the user: the
choices a, b, c, f and i". The tests make each of them binding:

- **a**, `h = (tick_nanos as f64 / (1e9 * substeps)) as f32`: `new_world` asserts it to the
  bit (`support/p03_scenes.rs:124-137`).
- **b**, `state_hash()` returns a `Result`: `p03_state.rs:915-919` and `935-938`.
- **c**, `substep_seconds`, `body_mass_properties`, `image_schema` and `Capacities`: used
  throughout.
- **f**, forces and setters on static, kinematic, disabled or sleeping bodies return `Ok`:
  `StateScene::inputs` calls them with `.expect(...)` on any body
  (`support/p03_scenes.rs:888-944`).
- **i**, a canonical image: "an image read and written again is not the same bytes"
  (`support/p03_scenes.rs:1008-1010`).

None of them looks wrong to me. But a lock turns them from proposals into requirements.
The user should accept them explicitly, in D-033, before locking.

### Minor findings

- **m1. Spec wrong (two specs disagree): which value "2 ulp" is measured from.**
  - ACCEPTANCE.md line 696 measures from the value rounded to `f32`. DETERMINISM.md 4
    measures from "the true value".
  - The test follows DETERMINISM.md: `ulp_error` uses the unrounded `want`
    (`support/p03_num.rs:254-263`). For sin, cos, tan, asin, acos, atan, atan2, exp and
    ln, the test is therefore up to 0.5 ulp harder than ACCEPTANCE.md's letter.
  - This is harmless for an engine aiming at 2 ulp, but one rule should be written in both
    files.
- **m2. Test easier: AT-03-03's domain stops at finite inputs.**
  - The functions never get NaN or ±infinity, and `ln(0)` is excluded by the `x > 0`
    filter (`p03_math.rs:304`).
  - "Over its whole domain" in ACCEPTANCE.md line 694 can be read either way. Say which.
- **m3. Test different: limits with no spec line and no reference model.**
  - `PRODUCT_ULP` (4) is applied to `Mat3::mul_vec3`, `Mat3 * Mat3`, `dot` and `cross`
    (`p03_math.rs:629-634`). ACCEPTANCE.md line 701 sets it for quaternion products only.
  - `TWO_PRODUCTS_ULP = 8` and `LENGTH_ULP = 4` are marked [PROPOSED]. Unlike the
    quaternion product (`p03_math.rs:588-620`), no reference model checks them before the
    engine is called.
  - **Measured (RUN).** An honest implementation in the copy (`f64` sums rounded once, no
    normalisation inside `rotate`):
    - `Quat::rotate` 7.239 ulp, and `to_mat3 then mul_vec3` 7.479 ulp, against 8;
    - `Quat * Quat` 1.999, `Mat3 * Mat3` 2.000, `dot` 1.988, `cross` 1.000 (limit 4);
    - `normalized` and `length` 0.500, `turned` 1.063.

    The engine passes, but the margin on `rotate` is 7%. Add a reference model for the two
    `rotate` limits, as the product has, or have the user confirm 8.
- **m4. Test different: the `w x r` check uses only equal moments.**
  - ACCEPTANCE.md lines 697-699: "a rotation about a non-principal axis moves a body point
    at `w x r`".
  - `at_03_03_body_point_moves_at_w_cross_r` (`p03_math.rs:768-831`) turns only through
    `Quat::turned`, the three-equal-moments path.
  - The unequal path is covered indirectly by AT-03-04 and AT-03-05 (energy, momentum,
    flip timing).
- **m5. Spec over-claims: AT-03-03 does not catch std math.** "Catches: ... std math
  called directly" (ACCEPTANCE.md line 703) is not true on a platform with a good libm;
  see the evidence in M2. Either fix the line, or let M2's fix carry the claim.
- **m6. Spec incomplete, test easier: a force is followed for at most 8 substeps.**
  - `PUSH_MAX_STEPS = 8` is marked [PROPOSED in the plan] (`p03_motion.rs:112-115`,
    `679-681`).
  - ACCEPTANCE.md lines 816-819 say "for `N` steps" with "8 ulp of the largest term". That
    cannot hold for large `N`, since every substep rounds once more. The test's limit is
    reasonable.
  - The spec should give the range of `N`, or a tolerance per step.
- **m7. Test weaker: one wrong model is counted but never asserted.** "An impulse applied
  at the centre only" is counted and printed but not asserted (`p03_motion.rs:776-784`,
  `798-801`). The engine check still rejects such an engine whenever `r x P` is large
  enough, so the effect is small. Assert that the count is above zero.
- **m8. Test easier than the spec's letter: AT-03-08 coverage.**
  - A changed link field may be refused (`p03_state.rs:233-235`).
  - `flags` mutations flip only bit 2, the enabled bit (`support/p03_image.rs:296-307`).
    The type bits and the asleep bit are checked only by the replay round trip.
  - ACCEPTANCE.md lines 780-782 say "changing only that field changes the hash". This is
    acceptable, but the spec should say that a refusal counts for links.
- **m9. Test gap: AT-03-12 misses some out-of-range values.** None of these is tried:
  - `restitution` outside `[0, 1]`: `bad_materials` (`p03_state.rs:471-486`) has
    negative friction and `mu_k > mu_s` only.
  - `register_hull` with fewer than 4 or more than 64 points, or with coplanar or
    duplicate points (`p03_state.rs:754-782` tries non-finite coordinates only).
  - Zero capacities in `World::new` (`p03_state.rs:784-827`: gravity, tick and substeps
    only).

  ACCEPTANCE.md line 826 says "every public setter and create call ... its out-of-range
  values".
- **m10. Note: the oracle's own RK4 check is looser than the check script's.**
  - AT-03-04 checks its closed form against RK4 to `RK4_REL = 1e-6`, with a 1 ms step
    (`p03_motion.rs:49-53`). ACCEPTANCE.md line 716-717 reports 3e-12 for the check
    script.
  - This is the oracle's self-check, not the engine's tolerance (0.5% to 2%), so it does
    not weaken the engine check. My own rederivation (item 4) gets 1.0e-11.
- **m11. Spec gap, known: wasm32 never runs AT-03-09.**
  - The CI patch lists wasm32 as NOT RUN (`P03-ci.patch` lines 110-111). That meets
    ACCEPTANCE.md line 794 ("Missing platforms are listed by name").
  - But "identical on all four platforms" (line 793) can never be shown, and E5 and G3.7
    stay partly open until a wasm runner exists.
- **m12. Test gap: SNAPSHOT.md's layout is not pinned by any test.**
  - AT-03-08 checks that the engine's own `image_schema()` names every field of SNAPSHOT.md
    section 4 (`p03_state.rs:208-221`) and covers the image exactly (`walk`,
    `support/p03_image.rs:148-235`).
  - It never compares offsets, kinds or record lengths with SNAPSHOT.md's tables. An engine
    with another layout under format version 1 passes, for example the body record in
    another order, or 160 bytes with a named filler field.
  - So does one that stores the body's origin where SNAPSHOT.md line 104 says "the centre
    of mass": the bytes are self-consistent, and no Phase 3 test reads that field's
    meaning.
  - Proposed fix: a table of `(part, field, kind, offset)` and the record lengths, written
    in the test from SNAPSHOT.md, compared with `image_schema()`. Minor while SNAPSHOT.md
    is [PROPOSED]; it matters once peers or the C ABI read images.

## Item 2: each test against ACCEPTANCE.md

Where a row says "matches", the scenes, ranges, tolerances, seeds and negative checks are
the spec's. Differences are listed with their location.

| Test | Differences from ACCEPTANCE.md |
|---|---|
| AT-03-01 (`p03_motion.rs:152-241`) | Matches: 4 rates, default substeps, at least 100 resolving cases per seed and rate, the bound checked after every tick, the explicit-Euler N-oracle in every resolving case. The spec's N-mutation "swap the two updates" is the same model as the N-oracle (NOT RUN as a mutation). Different: `FALL_DRAW_LIMIT = 20,000` (line 33) is a test-made stop; the spec only says "draws more cases until it does". It is reasonable. |
| AT-03-02 (`p03_mass.rs`) | Matches: shapes, ranges, both oracles, 1e-4 and 1%, the bounding-box N-oracle, inward winding refused. Different: `AXIS_TOL = 1e-2` is [PROPOSED]; the spec gives no axis tolerance. Compound children are kept apart by bounding spheres, which is stricter than "overlap nowhere" and fine. |
| AT-03-03 (`p03_math.rs`) | B1 (sqrt). m1 (measured from the true value). m2 (finite domain). m3 (limits with no spec line). m4 (equal moments only). m5 (std math not caught). |
| AT-03-04 (`p03_motion.rs:243-369`) | Different: `I3/I2` is drawn from 1.3 to the buildable limit, not to 2.5. That is the user's decision (D-033 point 11) and correct (item 7). The RK4 self-check is looser (m10). Otherwise matches: rates, one substep, tolerances, 4 intervals, error shrinking with `h`, a constant-velocity N-oracle. |
| AT-03-05 (`p03_motion.rs:371-456`) | Matches: 4.2 intervals or 10 s, tops and spheres, all three wrong models rejected in every flip case and every rate, [PROPOSED] limits as written. |
| AT-03-06 (`p03_motion.rs:458-547`) | Matches: `h` from 1/60 to 1/480 (10 combinations), `\|w\|` 0.1 to 50 rad/s with both corner pairings added, 1 s, the length and angle rules, both N-oracles with the rule that must reject each. |
| AT-03-07 (`p03_state.rs`, `support/p03_host.rs`) | Matches KT-3 part A: frame sequences, 4 ticks per frame, 600 ticks, 50 bodies, 3 seeds. Variable dt is rejected on 3 of 4 loops; the 60 Hz loop is the fixed loop by construction. |
| AT-03-08 (`p03_state.rs`, `support/p03_scenes.rs`) | Matches: ranges 1 to 200 bodies, T up to 300, K 1 to 300, both snapshot kinds, the hash equal to the test's own FNV-1a. M3 (pending forces never saved). m8 (refusal allowed for links). m12 (layout not pinned). The N-mutation "drop one field from the writer" is NOT RUN (needs an engine). |
| AT-03-09 (`p03_determinism.rs`) | Matches: the scenes of 01, 04, 05 and 08, 600 ticks, 60 Hz, 3 seeds, a file per platform and profile. M2 (math module not compared). m11 (wasm32). The CI patch is not applied (item 6). |
| AT-03-10 (`p03_alloc.rs`) | Matches: a counting global allocator, 10 plus 1,000 ticks, all three counters zero, an N-oracle for each counter. The scenes are those of `stepping_scenes` (7 scenes). wasm32 is not run; the spec allows that. |
| AT-03-11 (`p03_motion.rs:549-929`) | m6 (at most 8 substeps), m7 (centre-only model not asserted). Otherwise matches: mass 0.01 to 1e4 kg (both ends forced in cases 0 and 1), inertia from AT-03-02's generators, a random point, gravity scale -2 to 2, 8 ulp, the scalar-inertia N-oracle. |
| AT-03-12 (`p03_state.rs:266-948`) | M1 (position of `f32::MAX`). m9 (missing out-of-range values). Otherwise matches: NaN, +inf and -inf in every float of every call, error code with state and hash unchanged, NonFinite then WorldPoisoned, then a restore. |
| AT-03-13 (`p03_motion.rs:931-1103`) | Matches: `c` 0 to 10, speed 0.1 to 10, up to 600 steps, default 0, the formula, 8 ulp of `v0` per step, the explicit form rejected for `c h >= 0.01`. Harder than the spec in a good way: angular damping is tested as well. |

## Item 3: the cheapest wrong engines

RUN means I wrote the fake in the throwaway copy and ran the test. Every other row is
reasoned from the test code, with the lines named. A world-level fake needs a working
`World` (the body store, shapes, mass, step, image writer and loader), and that is most of
the Phase 3 build. I did not write one, so every world-level row is NOT RUN.

| Test | Fake | Caught? |
|---|---|---|
| 03 | `det::sin` and the others as std `f32` calls | **No** (RUN, worst 0.758 ulp; M2 and m5). Only the lint stops it. |
| 03 | IEEE `sqrt` (not a fake) | **Refused** (RUN, B1) |
| 03 | `sqrt` as `x * (1 / sqrt(x))`, after B1's fix | Yes (RUN, 2.000 ulp) |
| 03 | `Quat::turned` multiplying on the right (body frame) | Yes (RUN: `Quat::turned` 9,937,930 ulp, and `body_point` failed) |
| 03 | A plain `f32` Hamilton product | Yes. The printed model: 5.035 to 5.522 ulp against a limit of 4. |
| 03 | `min`/`max` from `f32::min`/`f32::max` | Yes: bit-exact compare with the tie rule (`p03_math.rs:442-455`) |
| 01 | Explicit Euler, or position before velocity | Yes, in every resolving case (N-oracle) |
| 01 | A hard-coded 1/60 step | Yes: `new_world` compares `substep_seconds()` to the bit, and 30, 120 and 240 Hz are run |
| 01 | The closed form `y(t)` in place of integration | No, and it does no harm: it is the formula. Contacts in later phases expose it. |
| 01, 13 | A tiny hidden damping (for example 1e-6 per second added to every `c`) | No. Its effect, about `4e-9` relative per step at 240 Hz, is below the rounding bounds. That is a limit of any rounding-based test, not a defect of these. |
| 02 | Scalar inertia; a box tensor for a hull | Yes (axis and moment comparison; N-oracle) |
| 02 | `closed_mesh` always `Err`; mass taken as `\|volume\|` | Yes: the outward mesh must succeed and the inward must give `Err(NotPositiveVolume)` (`p03_mass.rs:324-332`) |
| 04, 05 | No gyroscopic term; explicit, implicit or body-axis updates | Yes (N-oracles, all rejected in every flip case) |
| 06 | First-order update with normalisation | No, as ACCEPTANCE.md says (line 754-756) |
| 06 | No normalisation; half the angle | Yes |
| 07 | `dt` from the frame time; no backlog drop | Yes: the hashes per tick number, and `FixedStep` compared with the test's own accumulator |
| 08 | A `state_hash()` that skips a field | Yes: it must equal FNV-1a over the image bytes (`p03_state.rs:202-206`, `p03_scenes.rs:972-979`) |
| 08 | A writer that leaves a field out; padding | Yes: the name list and the tiling walk |
| 08 | A loader that ignores a value field, or refuses every change | Yes: an accepted change must change the hash and keep the bytes, and every value field must be accepted once (`p03_state.rs:233-262`) |
| 08 | A rollback that drops force and torque | **No** (M3) |
| 09 | std math inside `det::` | **No** in Phase 3 (M2) |
| 09 | `mul_add` in the step | The lint stops it. CI would see it only after the patch is applied, and only if arm64 and x86_64 then differ (NOT RUN). |
| 10 | A `Vec` grown, or a scratch buffer made, inside `step` | Yes, on any of the 1,000 ticks, in any thread (a global counter) |
| 10 | An allocation once every 1,001 ticks or more | No: only 1,000 ticks are measured. It would only be done by detecting the test, which CLAUDE.md rule 6 forbids. Noted as a limit. |
| 10 | Raw `System.alloc` past the global allocator | Impossible: it needs `unsafe`, and core crates have `#![forbid(unsafe_code)]` |
| 11 | Scalar inertia; local and world inertia mixed; gravity scale ignored | Yes (N-oracle on more than half the cases; random frames; the unscaled model is rejected where `\|s - 1\| > 1e-3`) |
| 11 | A force that is not cleared after its tick | Yes, when the case runs 2 ticks (about half the cases at 4 substeps) |
| 12 | A setter that writes, then validates | Yes: the state, hash and image must be unchanged after each refusal |
| 12 | Restitution of 5, or a 3-point hull, accepted | **No** (m9) |
| 13 | Explicit `(1 - h c)^N` | Yes, for `c h >= 0.01` |
| 13 | Exponential, or damping per tick instead of per substep | Yes for large `c h`. For `c h` below about 1e-3 the gap, `(hc)^2/2` per step, is under 8 ulp (INFERENCE by arithmetic). The many large-`c` cases catch it. |

## Item 4: the oracles

**Independence.**

- No support file calls the engine to get an expected value.
- `support/p03_image.rs:9` imports only the schema types `FieldKind` and `SectionSchema`,
  to walk bytes the engine wrote. It computes no physical value.
- `support/p03_scenes.rs:13` imports `phys_world` to build and drive worlds.

Two places feed engine numbers into a rule, and both are justified:

- **AT-03-11** (`p03_motion.rs:828-838`) first checks the engine's reported mass
  properties against the oracle to 1e-4. It then uses the reported values in the 8-ulp
  impulse and force rules. It has to: 8 ulp is far tighter than 1e-4. Those values are
  inputs that were checked against the oracle, not copied expected results.
- **AT-03-11 and AT-03-13** take `v0` from the engine after creation (`p03_motion.rs:870`,
  `913`, `1066`). A wrong velocity at creation is caught by AT-03-01, whose formula uses
  the case's own `v0`.

**Rederived with my own script.** `oracles.py` in the scratch folder, standard library
only, run as `python -I oracles.py`. The real output:

```
1. capsule: closed form of support/p03_mass.rs against exact integration, 2000 capsules (half height and radius 0.005 to 2.5 m): worst relative difference 7.23e-16
2. flip interval: Landau-Lifshitz with K by Simpson against my RK4 (dt 1e-4), 24 bodies in AT-03-04's buildable range (19 with L^2 > 2E I2, 5 with L^2 < 2E I2): worst relative difference over 4 intervals each 1.01e-11
   support formula (AGM) against mine (Simpson), 2000 bodies: worst relative difference 1.14e-14
3. free fall, exact rationals, 300 cases x 400 substeps: |semi-implicit - formula| max 0, |(explicit - semi-implicit) - g h^2 N| max 0
FNV-1a 64: {b'': '0xcbf29ce484222325', b'a': '0xaf63dc4c8601ec8c', b'foobar': '0x85944171f73967e8'}
ulp32: equals the gap to the next f32 for 100000 positive f32 values: 0 disagreements
```

1. **Capsule.** The solid of revolution is integrated exactly in rationals, disc by disc,
   with no hemisphere formulas. It agrees with `capsule_props` (`support/p03_mass.rs:107-119`,
   the `83/320` term included) to 7e-16. VERIFIED.
2. **Flip interval.** Here `K(m)` comes from Simpson quadrature, not the AGM, and the
   intervals from my own RK4. Both branches of `flip_interval`
   (`support/p03_rigid.rs:221-233`) are exercised. Agreement is 1e-11 against RK4 and
   1e-14 against the support formula. VERIFIED.
3. **Free fall.** The formula `y0 + v0 N h - g h^2 N(N+1)/2` and the explicit-Euler gap
   `g h^2 N` (`support/p03_rigid.rs:41-62`) hold exactly over 300 cases of 400 substeps.
   VERIFIED.

The FNV-1a values match the vectors the test asserts (`p03_state.rs:145-147`). Those are
the published FNV-1a test values as I remember them (INFERENCE; I did not open the FNV
draft in this run). `ulp32` (`support/p03_num.rs:242-250`) equals the real gap to the
next `f32` for 100,000 values. VERIFIED.

The asin, acos, atan, exp and ln oracles are the platform's `f64` functions
(`support/p03_trig.rs:298-320`). Their own error, about one `f64` ulp, is about 2^-29 of an
`f32` ulp (INFERENCE; not measured per platform). That is negligible against 2 ulp. The
sin, cos and tan oracle has its own self-checks, which passed: 1.1e-16 below 1e6, and the
identities to 3.3e-16 above.

## Item 5: SNAPSHOT.md

**Coverage of NETCODE.md 3.** Every field that NETCODE.md section 3 lists for the state
that exists in Phase 3 is in the image:

- the world: tick, tick length, substeps, gravity;
- the asset table;
- bodies (row 4) and shapes (row 6), with their free lists;
- empty sections for joints, manifolds and events.

What is missing is named, with the phase that adds it:

- the sleep timer and the bullet flag, Phases 9 and 10 (SNAPSHOT.md line 118);
- rolling and spinning terms, combine modes, material ID, filter, trigger flag and
  enlarged AABB, Phases 4 and 8 (lines 141-142).

`density` is added and the reason given (section 6). NETCODE.md line 67 lists the mass
properties as state, not derived data, so the test is right to make the loader accept a
changed `inverse_mass` (VALUE_FIELDS).

**Can a field be left out without a test noticing?**

- **Not by name.** `p03_state.rs:177-221` requires every name of SNAPSHOT.md section 4 in
  the schema. `walk` requires the schema to cover every byte. Every value field must
  survive a load with its change.
- **Yes by layout or meaning** (m12).
- **Yes for the rollback path**, for anything the inputs never change between save and
  restore (M3).
- **Yes for state that is in none of the schema, the image and the hash.** SNAPSHOT.md 5
  says so honestly.

**Is the format deterministic?**

- **Little-endian:** stated in SNAPSHOT.md; the test reads it that way
  (`support/p03_image.rs:16-38`).
- **No padding:** the fields must tile each record, and the tests require the hash to be
  FNV-1a over exactly those bytes.
- **Versioned:** a format version (checked to be 1 at `support/p03_image.rs:57-62`), a
  determinism version and an engine version in the header.
- **Canonical:** zeroed free slots, and a read then a write give the same bytes
  (`support/p03_scenes.rs:1008-1010`). This is choice i, D1.

One open point, which SNAPSHOT.md section 7 names itself: the header is not hashed, so the
versions are checked at load and not by the hash.

## Item 6: P03-ci.patch

Read in full: `docs/phases/phase-03/P03-ci.patch`, against `.github/workflows/ci.yml`.

- **Every platform, run against run.**
  - The job expects six files, three systems by debug and release (patch lines 107-109).
  - It compares every usable file line by line with the first (lines 154-168).
  - No stored reference exists anywhere.
  - Files it does not expect are compared too (lines 130-132).
- **Fails on a missing platform.**
  - Each missing file of the six is named and failing (lines 124-129).
  - Fewer than two usable files fail (lines 154-156).
  - A malformed or empty file fails (lines 137-152).
  - The job runs `if: always()` after `checks` (line 81), and so does each later step.
  - The upload step runs `if: always()` with `if-no-files-found: error` (lines 60-66).
  - So a system that crashed or was cancelled is named and fails the job. This is the
    user's decision (D-033 point 13).
- **No stale files.** `ci.yml` has no cache step, and every run starts from a fresh
  checkout. So a hash file from an earlier run cannot reach the comparison. VERIFIED by
  reading `ci.yml`.
- **File names.** The test writes `p03-hashes-{OS}-{ARCH}-{debug|release}.txt` with
  `std::env::consts` (`p03_determinism.rs:285-296`). That gives `windows-x86_64`,
  `linux-x86_64` and `macos-aarch64`, the job's `SYSTEMS`. INFERENCE: those are the
  documented values of `consts::OS` and `consts::ARCH`, which I did not open in this run.
- **Gaps.**
  - wasm32 is printed as NOT RUN and does not fail the job (m11).
  - The patch is **not applied** (D-033 point 14), so today nothing compares the systems.
  - What `download-artifact` does when no artifact matches is UNVERIFIED. The later
    steps have `if: always()`, so the comparison still runs and names every file as
    missing.
- **NOT RUN:** the patched workflow itself. It is a locked file, and only the user
  applies it.

## Item 7: AT-03-04's buildable range and the `f64` product rule

**The buildable range is correct.**

- The triangle inequality for principal moments: for any mass distribution,
  `I1 + I2 - I3 = 2 * sum(m z^2) >= 0`. So `I3/I2 <= 1 + I1/I2`.
- For the box of `gen_flip`, let `A > B > C` be the squares of the full sides. Then
  `I1 ~ B + C`, `I2 ~ A + C`, `I3 ~ A + B`, and the sides are
  `sqrt(I2 + I3 - I1)`, `sqrt(I1 + I3 - I2)` and `sqrt(I1 + I2 - I3)`, as
  `support/p03_scenes.rs:461-465` has them.
- Requiring the thinnest side to be at least 1/50 of the longest gives
  `C >= k A` with `k = (1/50)^2`. That solves to
  `I3/I2 <= ((1 + k) + (1 - k) r21) / ((1 + k) r21)`, which is exactly
  `flip_ratio_limit` (`support/p03_scenes.rs:445-448`).
- My numbers:
  - the limit is 1.76843, 1.4992 and 1.3992 at `I2/I1` = 1.3, 2.0 and 2.5;
  - the solid-body bounds there are 1.76923, 1.5 and 1.4;
  - the box at the limit with `I2/I1 = 2.5` has thinnest/longest exactly 0.02.
- The limit stays above 1.3 for every `I2/I1` up to 2.5, so the draw is never empty. The
  corner (2.5, 2.5) asks for `I3 = 6.25 I1` where `3.5 I1` is the most possible.
  ACCEPTANCE.md's square is unreachable there, as D-033 point 11 says.

**The `f64` product rule is correct, and plain `f32` cannot meet the limit.**

- MATH.md does not require `f32` arithmetic inside a product.
- DETERMINISM.md 3 says `+ - * /` on `f64` are correctly rounded on every target,
  wasm32 included. Row 2 says Rust does not fuse. So a fixed-order `f64` sum is the same
  on every platform.
- **The bound.** The product of two `f32` is exact in `f64` (24 + 24 bits is at most 53).
  The sum of at most four of them is rounded at about 2^-53 per addition, then once to
  `f32`. So the error is `0.5 ulp(result)` plus a negligible amount. Since
  `|result| <= 4 * the largest term`, `ulp(result) <= 4 ulp(term)`, and the error is at
  most about 2 ulp of the largest term.
- **Measured (RUN):** 1.998 to 1.999 for `Quat * Quat`, 2.000 for `Mat3 * Mat3` and 1.988
  for `dot`, all against 4.
- **Plain `f32`:** 5.035 to 5.522 for unit quaternions (printed by the test's own model).
  So choice d (D-033 point 10) is needed to meet ACCEPTANCE.md's 4 ulp, and the user
  decided it.

## What I did not check (NOT RUN)

- **Any world-level fake engine:** the rows of item 3 marked as reasoned. They need a
  working `World`, which is most of the Phase 3 build.
- **The N-mutations of AT-03-01, 08, 09 and 12**, for the same reason.
- **The release build** of my throwaway fakes. Only the gate's own release run of the
  stubs was done.
- **Platforms other than this PC** (Windows x86_64). In particular, whether the std-math
  fake also passes AT-03-03 on Linux and macOS. That is likely (INFERENCE) but not run.
- **The patched CI workflow** (a locked file; not applied).
- **The concrete values** of `support/p03_rng.rs` and the `inputs`/`Draw` corner cases,
  beyond the parts the tests above use.
- **Every line of `p03_state.rs`'s AT-03-07 test.** I read its models and its pass rule
  (`support/p03_host.rs`) and the printed result, not each assertion.
- **The 72 code markers** that the gate lists.

## What I am least sure about

- **M1's options.** It is the user's call. I am confident about the conflict, less about
  which option the user will want.
- **The double-rounding argument in B1's fix.** Rounding an `f64` square root to `f32` is
  correct by the known `p' >= 2p + 2` result, which I did not open here. The run in the
  copy agrees: 0.000 ulp over three seeds of 100,000 inputs with special points.
- **M3's rank.** Rollback is the product's netcode path, so I ranked it major. If the user
  defines "save" as always following a step, it is minor.
- **m12's rank.** It is minor today only because SNAPSHOT.md is still [PROPOSED].

## Verdict

**FAIL.** The tests may not be locked yet.

Needed before a lock:

1. **B1:** fix the `sqrt` comparison (one line).
2. **M1:** the user decides the world-bound question, and the test or the spec follows.
3. **M2:** add the `det::` lines to AT-03-09's hash file, or the user accepts in writing
   that Phase 3 does not compare the math module.
4. **M3:** save once with pending commands in `replay_check`.
5. **D1:** the user accepts choices a, b, c, f and i in D-033.

The minor findings can be fixed in the same pass, or recorded and accepted.
