# P03 second test review (before the tests are locked)

- Date: 2026-12-10. Reviewer: Claude (Opus 5.5), a session that wrote none of these tests.
- Commit reviewed: `ec3d612` ("P03 plan fix 2"). Scope: `git diff ba0f362..HEAD`, which covers
  24 files (+5,595 / -905 lines), plus what the first review (`P03-test-REVIEW.md`) did not
  check: above all, the world-level half of every test, now run against an engine.
- Platform: Windows 11, rustc 1.100.1 (the pinned toolchain), debug profile unless said.
- No project file was edited except this one. Every engine, fake and experiment lives
  outside the project, in the session scratch folder
  `C:\Users\Andrew\AppData\Local\Temp\claude\s\558872057039\scratchpad\` (called
  `scratch\` below). That folder is temporary and may be cleared.

## Result

**FAIL. The tests should not be locked as they are.** There is one blocker and three
major findings.

| # | Rank | Kind | Finding |
|---|---|---|---|
| B1 | **Blocker** | Test wrong, and a spec gap behind it | AT-03-04's check "the error must shrink when the step is halved" fails an honest engine. An engine stores orientation and angular velocity as `f32` (SNAPSHOT.md 4), and at 240 Hz the rounding of that state is larger than the method error at 120 Hz. Shown three ways: a working baseline engine, and the test's own reference model with its state rounded to `f32` in two ways. |
| M1 | Major | Test easier than the spec | AT-03-10 does not catch a scratch buffer that grows inside `step()`, either one held by the `World` or one hidden behind a lazy static. Both fakes ran: they allocate inside `step()` on a world's first step and again after bodies are added, and they pass. Every scene that AT-03-10 measures has a constant body count. |
| M2 | Major | Test gap, plus a spec gap | No test checks the value of the angular effect of a force or a torque on a stepped body. An engine whose `apply_force` ignores its point (no `r x F`) passes every test, and so does one that turns the body by a torque in the wrong frame. Both fakes ran. (A torque ignored entirely is caught, by two "something must differ" checks.) |
| M3 | Major | Decision built on an incomplete check | AT-03-12 **can** be met now with the body inside 4 km, in the locked words "an image with a huge velocity". Use `linear_velocity.y = -f32::MAX` with `gravity_scale = f32::MAX`. This gives `NonFinite` on the first step at all 16 rates and substep counts, in every order of the operations; it was modelled exactly and run on the baseline. D-035's answer to the user's point 7 was "no", and that answer is wrong. The user's own instruction then says "change the test now". |

The minor findings are m1 to m8 below. Most of the first review's findings are fixed;
section "Item 2" gives each one.

What holds up well:
- The two new AT-03-08 tests catch every fake aimed at them: the pending-forces test and
  the layout test, plus the coverage test.
- The two AT-03-11 push tests catch a sleeping body that swallows a push.
- Three oracles rechecked independently with exact arithmetic are correct far below the
  tolerances.

## Process

- I read every file the order named.
  - The first review; `NOTES.md`; `PLAN.md`; D-033 to D-035.
  - `ACCEPTANCE.md` AT-03-01 to 13 and section 1.
  - `SNAPSHOT.md`, `MATH.md` 3 and 4, `NETCODE.md` 6 and `ARCHITECTURE.md` 6 to 8.
  - All six `p03_*.rs` test files and the support files I needed: `p03_num`, `p03_image`,
    `p03_layout`, `p03_mass`, `p03_rigid`, `p03_scenes`, `p03_det_inputs`, and parts of
    `p03_push`.
  - `DETERMINISM.md` I read only where the tests cite it.
- The guard refused nothing in this run.
- **One thing to record.** In the scratch clone (outside the project) I filled four small
  stub files with a Python heredoc run from the shell: `body.rs`, `config.rs`,
  `error.rs` and `host.rs` of the throwaway copy. Every other file change was made with
  the Write or Edit tool. The rule "Never edit or write files through the shell" names
  project files. These were not project files, but they were files, so I record it here.
- No locked file was named in a shell command. Support files were reached from scratch
  Rust code by `#[path]` (written with the Write tool), or read with Read and Grep.
- One helper agent was used for item 4 (three oracles). Its scripts are in
  `scratch\oracles\`. I re-ran one of its three checks myself and got the same output.

## Item 1: the gate check and the acceptance tests on the stubs

The command was run alone on its own line. Its output follows; the list of 18 file names
is shortened here.

```
> python tools/gate/gate.py check --phase 3 --type plan
VERDICT: PLAN: REVIEW THE TESTS
  [approval] New protected files need your review: 18 files (p03_alloc, p03_determinism,
             p03_mass, p03_math, p03_motion, p03_state, and the 12 support files)
  [warn] workspace-tests, acceptance-debug, acceptance-release exit 101
  [warn] 72 code markers
Lock code: 42a011a2a90b
```

`cargo test -p phys_acceptance --locked --no-fail-fast` in the project (debug) exits 101.
**All 26 tests fail at an engine stub ("not implemented").** Each one first prints the
result of its own oracle and wrong-model checks:

| Stub reached first | Tests |
|---|---|
| `config.rs:18` (`Capacities::default`) | 14 tests: AT-03-10; AT-03-02 sphere/box/capsule; AT-03-02 hull/compound; AT-03-06; the disabled-body test; the unequal `w x r`; AT-03-05; AT-03-04; replay; bad numbers; coverage; poison; pending; AT-03-07 |
| `config.rs:39` (`WorldConfig::default`) | the wake test, AT-03-01, the forces test |
| `det.rs:20` / `det.rs:40` / `det.rs:77` | AT-03-09 and sin/cos/tan; inverse/exp/ln/sqrt; min/max/clamp |
| `mass.rs:43`, `types.rs:65`, `types.rs:87`, `body.rs:72`, `snapshot.rs:105` | winding; body point; quaternion helpers; damping; layout |

Model lines printed before the stubs:
- sqrt: "the rounded root is the f32 nearest ... all 100011 inputs (exact check)". `f32::sqrt`
  gives 0.000 ulp; `x*(1/sqrt x)` gives 2.000 ulp and is rejected.
- `rotate` models: `to_mat3` then `mul_vec3` at 7.272, 7.479 and 7.223 of 8.
- AT-03-09: the det-line N-oracle passes.
- The pending-forces model rejects 48 wrong runs per seed. The layout test rejects its 7
  wrong images.
- AT-03-11: the at-centre impulse model is rejected in 100 of 100 cases; scalar inertia in
  85 to 88.
- AT-03-04: RK4 against the closed form, 6.1e-11 to 6.6e-11 (limit 1e-9).

The tests fail for the right reason.

## Item 3 first: a working baseline engine, and the fakes

The first review could not run any world-level fake, because no `World` existed. This time
I wrote a throwaway engine in a clone of `ec3d612` at `scratch\clone\`. Only the bodies of
`phys_math` and `phys_world` are filled; the tests are unchanged. It is written from the
specs alone:
- `MATH.md` 3.1, 3.3 (five rational turns, or one turn for equal moments) and 3.5, with
  every sum of products in `f64` and the state stored in `f32`.
- `MATH.md` 4: closed forms, signed tetrahedra, the parallel-axis rule, and Jacobi with 8
  sweeps.
- A brute-force hull builder that merges coplanar faces.
- `SNAPSHOT.md`'s image, with a validating loader as `NETCODE.md` 6 describes it.
- The FNV-1a hash, and a rollback snapshot that reuses its buffers.

Each fake is a Cargo feature of that engine (`--features phys_world/fake_*`). **It is not
the build run's engine, and it proves nothing about Phase 3.** It only shows which wrong
engines these tests let through.

**The baseline passes 25 of the 26 tests.** Condensed from `scratch\base-debug-2.txt`:

```
test at_03_01 ... ok     test at_03_02 (3 tests) ... ok   test at_03_03 (6 tests) ... ok
test at_03_04_intermediate_axis_flip ... FAILED           test at_03_05 ... ok
test at_03_06 ... ok     test at_03_07 ... ok             test at_03_08 (4 tests) ... ok
test at_03_09 ... ok     test at_03_10 ... ok             test at_03_11 (3 tests) ... ok
test at_03_12 (2 tests) ... ok                            test at_03_13 ... ok
panicked at p03_motion.rs:313:5: engine: the largest flip-interval error does not shrink
with the step: 0.1792% at 60 Hz, 0.0493% at 120 Hz, 0.0594% at 240 Hz; seed 0x35eed00000001
```

That one failure is finding B1. The first baseline run also failed AT-03-04, on a per-case
limit (0.572% at 240 Hz). That was my own bug: I took the rotation matrix of the
unnormalised product `q q_p`. Once fixed, every case is within its limit, and only the
shrink check fails.

### The fakes that were run (whole suite, debug, each in `scratch\fake-<name>.txt`)

| Fake | What it does wrong | Tests that fail, besides AT-03-04's shrink check (which the baseline fails too) |
|---|---|---|
| `fake_std_f32` | `det::sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp` and `ln` are the `f32` std calls | **none**: AT-03-03 and AT-03-09 pass on this PC. See m3 for where it is caught. |
| `fake_hash_skip` | the hash leaves out `angular_damping` of every body | 4: AT-03-09, replay, coverage, pending ("state_hash() is c2f78677b11f9438; FNV-1a over sections 2 to 10 of the image is 5a07193dea12d7b8") |
| `fake_rollback_drop` | `save_rollback` stores force and torque as zero | 1: the pending test ("after the restore (Rollback) the image of the world is not the saved image"). **The first review's M3 is fixed.** |
| `fake_sleep_ignore` | a push on a sleeping dynamic body is ignored and the body stays asleep | 2: the wake test ("the command did not clear the sleep flag at once") and the disabled test (its control: "the command leaves no trace in the state, so this case cannot show that a disabled body ignores it") |
| `fake_lazy_alloc` | `step()` pushes every body's velocity into a `LazyLock<Mutex<Vec<Vec3>>>` that starts with capacity 16 | **none** (M1) |
| `fake_grow_scratch` | the same into a `Vec` held by the `World` that starts empty | **none** (M1) |
| `fake_alloc_every_step` | control: a fresh `Vec` collected in every `step()` | 1: AT-03-10 (`[allocations, frees, reallocations] ... left: [1000, 1000, 0]`, first at measured tick 1). The counter works. |
| `fake_ignore_point` | `apply_force` adds the force and no `r x F` torque | **none** (M2) |
| `fake_ignore_torque` | the torque sum is stored and saved, and never changes `w` | 2: the wake test ("1 ticks after the command the sleeper is where the body with no command is") and the pending test's control ("without the pending torque the next tick ends in the same state") |
| `fake_torque_wrong_frame` | the torque turns the body by the principal inverse moments applied to the world torque, with no rotation (the wrong frame) | **none** (M2) |
| `fake_destroy_shape_noop` | `destroy_shape` returns `Ok` and changes nothing | **none** (m1) |

The lazy-static and grow-only fakes do allocate inside `step()`. A scratch test with its
own counting allocator (`scratch\clone\acceptance\tests\zz_review_alloc_growth.rs`) counts
allocations and reallocations around single steps:

```
features none (baseline): first step 0, next 10 steps 0, first step after 300 more bodies 0, next 10 steps 0
fake_lazy_alloc:          first step 5, next 10 steps 0, first step after 300 more bodies 1, next 10 steps 0
fake_grow_scratch:        first step 7, next 10 steps 0, first step after 300 more bodies 1, next 10 steps 0
```

The `std` math fake differs between platforms. A scratch crate (`scratch\detwasm\`) makes
the 28 AT-03-09 math lines of seed 1 with the same `f32` std calls:
- built natively, its lines are bit for bit the lines the fake engine printed in AT-03-09;
- built for `wasm32-unknown-unknown` and run under node 24.21.0, **12 of the 28 lines
  differ**.

The lines that differ are sin, cos, sin_cos, tan, asin, acos, atan, atan2, exp, ln, and
atan and atan2 outside the domain. The lines of sqrt, min, max and clamp agree.

### The cheapest wrong implementation for each of the 26 tests

RUN means the fake was run as above. Every other row is reasoned from the test code, and
says so.

| Test | Cheapest wrong engine that passes | How found |
|---|---|---|
| AT-03-01 free fall | none found. Explicit Euler and position-first are rejected in every resolving case; a hard-coded step is caught because `substep_seconds()` is compared to the bit. | reading; the baseline passes |
| AT-03-02 ×3 | none found. A sampling oracle and a closed-form oracle share no formula. The agent's exact check (item 4) shows the oracle is right. | reading |
| AT-03-03 sin/cos/tan, inverse/exp/ln/sqrt | **`f32` std math passes on one machine** | RUN (m3) |
| AT-03-03 min/max/clamp | none: bit-exact with the tie and zero rules | first review |
| AT-03-03 quaternion helpers | none found. The plain `f32` product is rejected. The honest `f64`-sum model is at 7.479 of 8 (first review m3, still tight). | first review; the baseline passes |
| AT-03-03 body point (equal and unequal moments) | none found; right-multiplied turns are rejected | first review; the baseline passes |
| AT-03-04 | none needed: an **honest** engine fails it (B1) | RUN |
| AT-03-05, AT-03-06 | AT-03-06: a first-order update with normalisation, as ACCEPTANCE.md admits | first review |
| AT-03-07 | none found | reading; the baseline passes |
| AT-03-08 replay / coverage / pending / layout | none found: the hash skip and the rollback drop are caught. A loader that drops a flag bit is caught: both the enabled and the asleep bit must be accepted with a new hash. | RUN |
| AT-03-09 | `f32` std math (on one machine) | RUN (m3) |
| AT-03-10 | **a grow-only scratch buffer, or a lazy static, inside `step()`** | RUN (M1) |
| AT-03-11 forces | **a force that makes no torque**; a torque in the wrong frame | RUN (M2) |
| AT-03-11 wake | the same two. The force rule is checked on `v` only; for a torque only "differs from no command" is checked, and the twin gets the same command. | RUN (M2) |
| AT-03-11 disabled | none found: a push stored on a disabled body would show at re-enable | reading; the baseline passes |
| AT-03-12 bad numbers | none found (the first review's m9 cases are now in) | reading; the baseline passes |
| AT-03-12 poison | none found today; after Phase 4 the test itself must change (M3) | RUN |
| AT-03-13 | a tiny hidden damping below the rounding bound (first review; a limit of any rounding test) | first review |
| not owned by any test | `destroy_shape` as a no-op (RUN: passes all); `WakeMode::Auto` treated as `Keep` (reading); the velocity rule of ARCHITECTURE.md 6 for a shape attached to a moving body (reading) | Grep: `destroy_shape` has 0 call sites in `acceptance/tests` |

## Findings

### B1. Blocker, test wrong (with a spec gap behind it): AT-03-04's shrink check fails an honest engine

**Where.**
- `p03_motion.rs` 407-426 runs `assert_shrinks("engine", worst, seed)` (lines 312-321) on
  the largest flip-interval error over a seed's 100 cases at 60, 120 and 240 Hz. It
  requires `worst[1] < worst[0] && worst[2] < worst[1]`.
- The spec behind it is `ACCEPTANCE.md` 161, method bounds: "the error must shrink when
  the step is halved".

**What happens.**
- AT-03-04 runs one substep per tick, so the stored state is rounded to `f32` after every
  step. That stored state is the orientation and the angular velocity, as `f32` (`SNAPSHOT.md`
  4).
- An engine cannot keep a hidden `f64` copy. That would be state outside the snapshot and
  the hash (`CLAUDE.md`, Determinism; `SNAPSHOT.md` 5, "The limit").
- Near the separatrix the flip interval is very sensitive to `E` and `|L|`. At 240 Hz the
  rounding of the stored state moves the worst case by about 0.03% to 0.13%. That is
  **more than the method error at 120 Hz** (0.045% to 0.084%).
- So the worst error stops shrinking from 120 to 240 Hz, although every case is far
  inside its limit (0.5%).

**Evidence (RUN).**
1. The baseline engine (`MATH.md` 3.3 in `f64`, state stored as `f32`):
   `0.1792% at 60 Hz, 0.0493% at 120 Hz, 0.0594% at 240 Hz; seed 0x35eed00000001`.
2. The test's own reference model (`rigid::step`, `Model::Splitting`, with the test's own
   cases and `h`), with its state rounded to the nearest `f32` after every step
   (`scratch\clone\acceptance\tests\zz_review_flip_f32.rs`). Worst error at 60, 120 and
   240 Hz:

   | Rounded after each step | seed 1 | seed 2 | seed 3 |
   |---|---|---|---|
   | nothing (the test's model) | 0.1790 / 0.0447 / 0.0112 | 0.3366 / 0.0838 / 0.0209 | 0.2871 / 0.0715 / 0.0179 |
   | `q` only | 0.1792 / 0.0451 / **0.0520** | 0.3364 / 0.0846 / 0.0341 | 0.2904 / 0.0770 / 0.0229 |
   | `w` only | 0.1789 / 0.0447 / 0.0112 | 0.3375 / 0.0840 / 0.0201 | 0.2889 / 0.0723 / 0.0218 |
   | `q` and `w` | 0.1791 / 0.0790 / 0.0631 | 0.3365 / 0.0856 / **0.1363** | 0.2882 / 0.0714 / 0.0298 |

   The bold cells break the shrink rule: two of the three ways of rounding fail it for at
   least one seed. No cell is anywhere near the per-case limits (2%, 1%, 0.5%).
3. A cruder variant (not a clean model, labelled INFERENCE). The same run with `q` rounded
   and then normalised again in `f32` (the support's `q4_to_f32`) gave 1.19% and 1.75% at
   240 Hz, which is over the 0.5% limit itself. But the model's `qmat` then reads a `q` that
   is not of unit length, so part of that number comes from the model, not from an
   engine. I do not count it as evidence. It only says that a plain-`f32` engine may fare
   worse.

**Why it is a blocker.** Once locked, the build run can pass this test only by luck of
rounding, or by detecting the seeds, which `CLAUDE.md` "Never" 6 forbids. An honest
failure would then need an unlock.

**Options (the user's call; each changes a locked or to-be-locked text):**
- (a) Apply the engine's shrink check only from 60 to 120 Hz. The reference model already
  shows the method's order at all three rates.
- (b) Compare the engine's worst error with the reference model run with `f32`-rounded
  state, plus a stated margin, in place of "shrinks".
- (c) Write the rounding floor into `ACCEPTANCE.md` section 1: "the error must shrink
  when the step is halved, until it reaches the rounding floor of the stored `f32` state".
  Name the floor and measure it with the model.
- (d) Leave the rule and run AT-03-04 with 4 substeps, so the method error dominates. This
  changes "one substep" in AT-03-04 and loses the flip check at the coarse step.

**Spec wrong too?** Yes, as a gap. Section 1's rule has no exception for rounding. It is
right for an `f64` model and not reachable for an engine whose state is `f32` between
steps.

### M1. Major, test easier than the spec: AT-03-10 does not see a buffer that grows inside `step()`

- `ACCEPTANCE.md` AT-03-10 and the test's own comment (`p03_alloc.rs` 96-98) say "Catches:
  a hidden `Vec` growth ... and work that a create or a destroy between ticks leaves for
  the next step to allocate". `PLAN.md` (line 191) sizes every buffer in `World::new`.
- The test drives each of the 7 stepping scenes for 10 unwatched ticks, then watches 1,000
  calls of `step()` (`p03_alloc.rs` 137-165). **No scene changes its body count after the
  warm-up.** `StateScene` destroys a body and creates one in the same slot.
- So a buffer that grows to the largest body count seen, whether held by the `World`,
  thread-local or behind a lazy static, does all its growing in a warm-up and is never
  seen.
- The first review's item 3 said "Yes" for this row. That was reasoned and not run, and it
  was wrong.
- Evidence (RUN): `fake_lazy_alloc` and `fake_grow_scratch` pass AT-03-10 (table above)
  and do allocate inside `step()`: 5 and 7 times on the first step, and once more on the
  first step after 300 bodies were added.
- `CLAUDE.md` "Never" 11 allows allocation in a warm-up. The growth after bodies are added
  is after warm-up, and it is exactly what the spec names.
- Suggested change (test only): in at least one scene, create bodies between measured
  ticks until the world's capacity is reached, and destroy some, so the count rises and
  falls while `step()` is watched. The N-oracle: `fake_grow_scratch` must be counted.

### M2. Major, test gap (and spec gap): the angular effect of a force or a torque is never checked for its value

- `apply_force(body, force, at_point)` is defined as "a force at a world point"
  (`world.rs` doc; `ARCHITECTURE.md` 6). `apply_torque` adds a torque for the next tick.
- The tests check, for the step that follows a push:
  - linear velocity only, with the force at the centre of mass (`p03_motion.rs`
    1048-1077);
  - for the wake test (`p03_motion.rs` 1284-1310): equality with a twin that gets the same
    command, inequality with a body that gets none, and the force rule on `v`;
  - for the pending test: a control whose saved torque is zeroed must end in another
    state;
  - for impulses, both `v` and `w` (`p03_push.rs` 90, 214).
- `p03_push.rs` has no rule for `w` after a force or a torque. So a torque must do
  *something*, but what it does is never compared with a value, and the torque part of
  a force is not seen at all.
- `ACCEPTANCE.md` AT-03-11's Expected lists `dv = P/m`, `dw = I^-1 (r x P)` for an
  impulse, and the force over N steps. It does not list the torque `r x F` of a force or
  the effect of `apply_torque`. That is the spec gap.
- Evidence (RUN, whole suite, table in item 3):
  - `fake_ignore_point` (no `r x F`) passes everything.
  - `fake_torque_wrong_frame` passes everything. It turns the body by `diag(1/I_i)`
    applied to the world torque with no rotation: in effect a wrong inertia, close to
    what `CLAUDE.md` "Never" 3 forbids.
  - `fake_ignore_torque` is caught by the wake test and by the pending test's control.
- **Why major:** "a force at a point" is the most common call a game makes (push a crate
  at its corner). An engine that never turns a body for it passes Phase 3, and nothing
  before the contact phases would notice.
- Suggested change: a case in AT-03-11 with the force off the centre and a torque alone.
  Expected `w_N = w0 + N h I_world^-1 (r x F + tau)` for a sphere or another equal-moment
  body, so there is no gyroscopic term. For an unequal body the reference is the step
  model plus the kick. Its N-oracles are `fake_ignore_point` and `fake_torque_wrong_frame`,
  written as models.

### M3. Major, decision built on an incomplete check: AT-03-12 can be met inside 4 km now

- The user's point 7 (D-035): "check whether AT-03-12 as ACCEPTANCE.md writes it can be met
  WITHOUT a body position outside D-016's 4 km working range ... If yes, change the test
  now so it stays valid after Phase 4".
- The run answered no, because "with a velocity and nothing else" one tick is not enough.
  That premise is narrower than the locked words. The locked words are "a test-only
  snapshot image with a huge velocity", and the present test already changes two fields
  (position and velocity).
- **Candidate image:** the body at the origin, `linear_velocity.y = -f32::MAX`,
  `gravity_scale = f32::MAX`, gravity `(0, -9.81, 0)`.
  - The kick `v + h (g s)` (`MATH.md` 3.1) is about `-3.4e38 - 1.4e37`. That is beyond
    `f32::MAX` by far more than half an ulp (1.0e31), so it is `-inf` before the body
    moves.
  - The huge velocity is needed: with `v = 0` the kick is finite.
- Model (exact rationals with round-to-nearest-even, `scratch\at0312_gravity.py`).
  - Four orders: `v + h*(g*s)`, `v + (h*g)*s`, `v + h*(g*s + 0)`, and `f64` rounded
    once.
  - 20 combinations: 30, 60, 120, 240 and 480 Hz, each with 1, 2, 4 and 8 substeps.
  - Result: `cases where some order stays finite: 0 of 20`. The same table shows plan fix
    2's point: with scale 1 the velocity stays `-3.403e+38` and the position finite.
- Run on the baseline engine (`zz_review_poison_inside.rs`). The image is written, changed
  at those two fields and loaded:
  `60 Hz x4: position [0.0, 0.0, 0.0] (inside 4 km), first step: Err(NonFinite), then Err(WorldPoisoned)`.
  The same holds for all 16 combinations of 30 to 240 Hz with 1 to 8 substeps.
- **What it still depends on:**
  - Phase 4 must not bound the gravity scale. `NETCODE.md` 6 says validation "does not
    judge whether the state is sensible", and no document bounds it.
  - A Phase 4 engine that checks its world bound inside the substep must report the
    non-finite velocity, not "left the bound". Here the velocity is `-inf` before the
    position moves, unlike the velocity-only image.
- **Consequence:** the test can be changed now and the planned Phase 4 unlock (STATUS K19,
  BC-43) is not needed. That is the user's instruction for a "yes". The same tests'
  `BadImage` checks for NaN and infinity stay as they are.
- Spec: nothing wrong. The test is valid until Phase 4 and invalid after it, as STATUS
  already says.

### Minor findings

- **m1. Test gap: `destroy_shape` is never called.**
  - Grep finds 0 call sites in `acceptance/tests`.
  - `SNAPSHOT.md` 6 and D-033 rest on it: density is state "because when a shape is
    destroyed the body's mass is recomputed".
  - A no-op `destroy_shape` passes every test (RUN, `fake_destroy_shape_noop`). An engine
    that destroys the shape but does not recompute the mass would pass too (reading).
  - Suggested: one case in AT-03-02 (mass after destroying one part of a compound equals
    the oracle of the rest) and one in the replay inputs.
- **m2. The [PROPOSED] rule of `ARCHITECTURE.md` 6** (a shape attached to or removed from a
  moving body: the origin stays, `v_new = v + w x (x_com_new - x_com_old)`).
  - It contradicts no spec. It is consistent with "`linear_velocity` is the velocity of the
    centre of mass" (D-033): every point of the body keeps its velocity.
  - It makes no test easier, because no test reaches it. `spawn` sets velocities after
    the shapes (`p03_scenes.rs` 224), and no input attaches a shape to a moving body.
  - Recommended: either a test (attach a part to a spinning body, compare `v` with the
    rule), or keep [PROPOSED] and list it as an untested line in `PLAN.md`. Today it is
    stated only in ARCHITECTURE.md.
- **m3. Residual of the first review's M2: a `std`-math `det` passes everything on one
  machine.**
  - The tests now see `det::` (28 lines per seed). But the only catch is a comparison
    across platforms.
  - That comparison does not run until `P03-ci.patch` is applied (STATUS, B2). wasm32,
    where I measured 12 of 28 lines different, is not in CI at all (D-035 point 6).
  - Whether Linux, macOS and Windows `f32` std math differ is UNVERIFIED.
  - The gate's lint list, which refuses std math in `phys_math`, is the real guard. The
    spec should say so (first review m5; BC-40 to 44 wait for the patch).
- **m4. D-035 e, NaN bits.**
  - The user's words for choice c are "the same bits". The test counts every NaN as one
    value (`p03_det_inputs.rs` 358-368). That is easier than those words.
  - The question is open in NOTES.md. It needs the user's answer before the lock, because
    the lock fixes it.
  - (The fake shows the outside-domain lines do separate platforms: atan and atan2 differ.)
- **m5. D-034 f, type bits.**
  - A changed type bit may be refused. But a static to kinematic flip (types 0 and 1,
    both with inverse mass 0) is a possible combination, so `NETCODE.md` 6 gives no reason
    to refuse it.
  - A loader that refuses every type-bit change passes the test. This is easier than
    "every field is restored" for that flip. Low risk.
- **m6. Not tested and not specified: a force given and then the body disabled or put to
  sleep in the same tick.** NOTES.md lists it. ARCHITECTURE.md's "nothing of the command
  is there when the body is enabled again" covers only commands given while disabled.
- **m7. `PUSH_MAX_STEPS = 8` (first review m6) is load-bearing.**
  - The agent's check (item 4, C): the test's own honest model F2 breaks the 8-ulp
    `push_rule` from N = 16 steps, in 357 of 400 runs. So the cap is what keeps the rule
    true.
  - Until BC-41 is applied, ACCEPTANCE.md's "force for N steps" has no N.
- **m8. `WakeMode::Auto` has no expected value in any test.** Scene inputs choose it at
  random (`p03_scenes.rs` 942), and replay compares the engine only with itself. An
  engine that treats `Auto` as `Keep` passes (reading). Phase 9 owns sleeping, so this is
  low risk now.

## Item 2: the first review's findings

| Finding | Status | Evidence |
|---|---|---|
| B1 `sqrt` against the unrounded root | **FIXED** | Model line "all 100011 inputs (exact check)"; `f32::sqrt` 0.000 ulp, `x*(1/sqrt x)` 2.000 ulp rejected; the baseline's `f32::sqrt` passes |
| M1 AT-03-12 against the world bound | **PARTLY** | Decided: no bound in Phase 3 (D-034), unlock planned (K19). But the Phase 4 unlock is avoidable (M3 above). |
| M2 AT-03-09 never sees `det::` | **FIXED** as written | 28 det lines per seed, N-oracle passes. Residual m3: it is still caught only across platforms, and the CI patch is not applied. |
| M3 rollback never saved with pending forces | **FIXED** | `fake_rollback_drop` fails the new test, and only that test |
| D1 choices a, b, c, f, i | **FIXED** (decided) | D-034: a, b, c, i accepted; f changed by the user (a push wakes a sleeper; D-035: a disabled body ignores it) |
| m1 which value 2 ulp is measured from | FIXED | D-034 d: both ways, the larger counts |
| m2 finite domain only | FIXED | 14 "outside" lines; same result everywhere required; NaN rule open (m4) |
| m3 limits with no reference model (`rotate`) | PARTLY | The `f64` model now runs: 7.479 of 8. Thin margin, decision recorded (D-034 "what would make us change it"). |
| m4 `w x r` with equal moments only | FIXED | New unequal-body test; N-oracles 99.9 to 100%; the baseline passes |
| m5 spec claims std math is caught | NOT FIXED (deferred) | BC-40 to 44 wait for the patch at approval (D-035 point 3); m3 above |
| m6 force followed for 8 substeps | PARTLY | Kept by D-034 j; words in BC-41, not applied; the cap is load-bearing (m7) |
| m7 at-centre model never asserted | FIXED | "rejected in 100 of 100 cases" is asserted |
| m8 flags only bit 2 | FIXED | All four bits flipped; enabled and asleep must be accepted; see m5 for type bits |
| m9 restitution, hull count, capacity cases | FIXED | All in `at_03_12_bad_numbers_are_refused`; the baseline's hull builder passes the 133- and 128-point sets |
| m10 RK4 check 1e-6 | FIXED | 1e-9 with 0.25 ms; measured 6.1e-11 to 6.6e-11 |
| m11 wasm32 not run | NOT FIXED (accepted) | The user accepts it as a known limit (D-035 point 6) |
| m12 layout not pinned | FIXED | Own table, own reader and writer; 7 wrong images rejected; the baseline passes |

## Item 4: three oracles rechecked with other scripts

The first review rechecked the capsule closed form, the flip interval against RK4 and
Simpson's K, free fall in exact rationals, the FNV-1a vectors and `ulp32`. These three are
different. The scripts are in `scratch\oracles\`, written for this review and sharing no
code with the oracles except the generators (to get the same cases). All three are
VERIFIED, meaning run.

**A. `p03_trig.rs` sin/cos/tan, including huge arguments** (`check_trig.py`).
- 138,859 inputs:
  - the test's own seed-1 inputs;
  - special points;
  - `k pi/2` for `k` up to 2000, with neighbours;
  - ±50 ulp around 1e6, 1e10, 1e20, 1e30 and 3.4e38;
  - 20,000 random over every exponent;
  - 1,152 hard cases found by continued fractions, the closest being
    `16367173 * 2^72`, 1.6e-9 from a multiple of `pi/2`.
- Reference: Python `decimal`, `pi` by Machin's formula, reduction at 330 digits.
- Worst oracle error: 2.8 `f64` ulp, which is **5.2e-9 `f32` ulp**.
- The oracle rounded to `f32` equals the correctly rounded value in **all** cases.
- A 2-ulp limit measured against it can be trusted.

**B. `p03_mass.rs` hulls and compounds** (`check_mass.py`).
- The 300 bodies of `at_03_02_hull_and_compound_against_two_oracles` (3 seeds, 50 hulls
  and 50 compounds each), recomputed exactly with `Fraction` from the exact `f32` inputs.
- Hull triangles: every directed edge once and its reverse once; Euler characteristic 2;
  volume positive; no point outside any face (exact integer arithmetic).
- I re-ran it myself:

  ```
  hulls checked: 306 (10605 points); not closed: 0; Euler V-E+F != 2: 0; degenerate faces: 0;
  not outward (volume <= 0): 0; point-face pairs with the point outside: 0; ...
  route 1 (parallel axis) != route 2 (covariance sum): 0 bodies; route 3 (turned vertices integrated) != turned part: 0 bodies
    oracle worst mass   : 8.711e-16 relative
    oracle worst center : 2.118e-16 of center_scale
    oracle worst tensor : 4.589e-15 of the largest entry
    oracle worst moment : 3.482e-13 relative
    oracle worst axis   : 2.134e-14 rad
  ```

- The 1e-4 tolerance is about 3e8 times the oracle's error.

**C. `p03_push.rs` force, gravity and damping** (`check_push.py`).
- AT-03-11's expected `v0 + N h a` and AT-03-13's `v0 / (1 + h c)^N`, recomputed with
  `Fraction` for the test's own 2,400 push runs and 4,800 damping runs (N up to 600).
- Oracle error: at most 2.8e-9 and 1.1e-6 `f32` ulp.
- Honest `f32` orders of the step, each rounded exactly:
  - push: 8 orders, the worst at 0.551 of the bound;
  - damping: 2 orders, the worst at 0.189 of the bound;
  - no failures.
- The bound of `push_rule` does not grow with N: see m7.

The agent also noted two harmless details:
- `p03_trig.rs` 118-134 rounds twice, costing at most 0.5 `f64` ulp, which is included
  above.
- `damping_rule` uses `powi`, whose last bits may vary by platform, at a size of 4e-7 ulp.

Neither changes a result.

## Item 5: AT-03-12 against Phase 4's world bound

- **As written, the test is not valid after Phase 4.** It loads an image with
  `position.x = f32::MAX` (`p03_state.rs`, poison test). From Phase 4 the loader must
  refuse a position outside 4 km (`NETCODE.md` 6, stage 3; STATUS "Reminders", Phase 4).
  The load then fails before the step.
- STATUS and D-035 already say this, and plan an unlock.
- **But the unlock is avoidable** (M3). An image with the body at the origin, a huge
  velocity and a huge gravity scale meets the locked words, stays valid after Phase 4 and
  is non-finite after the first substep's kick in every order of operations.
- The user's point 7 asked for exactly this to be done now if possible.

## Item 6: D-034 a to k, D-035 a to f, and ARCHITECTURE.md 6's [PROPOSED] rule

**D-034** (the choices the user accepted "subject to the second review"):

| Choice | Contradicts a spec? | Makes a test easier? |
|---|---|---|
| a. zero capacities valid | No (`ARCHITECTURE.md` 8) | No; tested with `needed: 1`, the baseline passes |
| b. hull limits (superseded by D-035, corners) | No | No: 133- and 128-point sets plus a mass check |
| c. outside the domain: no value, same everywhere, NaN as one value | No | Slightly, against the user's later words "the same bits" (m4) |
| d. 2 ulp both ways | No | No: stricter |
| e. world-level `w x r` limits (32 ulp + physical terms) | No (ACCEPTANCE gives no number) | Not found: wrong models rejected in 99.9 to 100% |
| f. type bits may be refused | No (`NETCODE.md` 6) | Slightly, for the static to kinematic flip (m5) |
| g. disabled body (replaced by D-035) | n/a | n/a |
| h. layout test leaves static and kinematic mass fields open | No (`SNAPSHOT.md` 5, item 6 says so) | Slightly; reasonable, since those values are unused |
| i. RK4 self-check 1e-9 | No | No: stricter |
| j. `PUSH_MAX_STEPS = 8` | Not against the text, which has no N | It is what keeps the 8-ulp rule true (m7); fine if BC-41 is applied |
| k. fmt rule (replaced by the user's) | n/a | n/a |

**D-035 a to f:**

| Choice | Contradicts a spec? | Makes a test easier? |
|---|---|---|
| a. "ignored" applied to force, torque and impulse | No; it matches D-034's rule for static and kinematic bodies | No |
| b. disabled and asleep stays asleep | No | No; tested |
| c. what "ignored" is tested as (hash and image unchanged, twin equality through re-enable) | No | No. It caught the sleeper fake through its control. |
| d. the 133-point control checks the mass | No | No: stricter than `Ok` |
| e. NaN counted as one value | Not against a spec; against the user's words "the same bits" | Yes, slightly (m4). Needs the user's answer. |
| f. the Phase 4 candidate (a pending force on a light body) | No | n/a. M3 gives a candidate that also fits the locked words. |

**ARCHITECTURE.md 6, the [PROPOSED] velocity rule for a shape attached or removed:** see m2.
It contradicts nothing and is tested by nothing.

## What I did not check (NOT RUN)

- **Release profile** for the baseline and the fakes. Only the gate's own release run
  ran, which fails at stubs, as debug does.
- **Linux and macOS.** Whether their `f32` std math differs from Windows (m3) is unknown.
- The CI patch `P03-ci.patch`: neither applied nor run.
- **`cargo-mutants`**, and any mutation beyond the eleven fakes listed.
- **Oracles not rechecked:**
  - asin, acos, atan, atan2, exp and ln;
  - `sampled_props`;
  - the impulse rule;
  - the N-oracles' models (they ran inside the tests, but I did not check them
    separately).
- **Other seeds** (`PHYS_ACCEPT_SEED`). Every run used the three built-in seeds.
- **The baseline itself is not reviewed as an engine.** Passing tests with it shows only
  that the tests accept it.
- **`DETERMINISM.md`** beyond the sections the tests cite.

## What I am least sure about

- **B1's rank.** The failure depends on rounding details. An engine that rounds
  differently may pass all three seeds by chance, and mine failed seed 1 where the model
  failed seed 2. I am sure that the rule cannot be relied on: two independent roundings
  of the test's own reference model break it. I am less sure that no honest design
  passes. I ranked it blocker because a locked test that an honest engine may fail forces
  an unlock later.
- **M3** rests on Phase 4 not bounding the gravity scale. No document bounds it today.
- **M2's rank.** It is major because "force at a point" is the most common game call. If
  the user prefers to leave angular pushes to the contact phases, it is minor, but then
  AT-03-11's words should say so.

## Verdict

**FAIL.** Do not lock the tests yet. What needs to change before the lock:

- **B1:** change AT-03-04's shrink check, or the spec line behind it. The user chooses
  among options a to d.
- **M1:** make AT-03-10 add and remove bodies between measured ticks.
- **M2:** add the angular half of AT-03-11 (a force off the centre, and a torque).
- **M3:** move AT-03-12's poison image inside 4 km as above, so the Phase 4 unlock is not
  needed.
- **m4:** the user answers the NaN question.

The other minor findings can be fixed in the same run or recorded as known limits.
