# Phase 03 notes (written by Claude Code; rewritten every run)

- Run type: **build**, on your order of 2026-12-11. **IN PROGRESS: this file is updated
  after every step and rewritten from the template at the end of the run.**
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`).
  Effort setting: not known to me.
- Date: 2026-12-11. Lock code of the order: fd92968bc282. HEAD at the start: 3165ff2
  ("P03 tests locked").
- The report before this one (plan fix run 4):
  `git show ce98b54:docs/phases/phase-03/NOTES.md`.

## Progress, step by step

Each step is one commit. "Green" names the locked acceptance tests that pass after the
step, in debug and in release, on this PC (Windows 11, rustc 1.100.1).

| Step | What | Green after it | Commit |
|---|---|---|---|
| 1 | `Vec3`, `Quat`, `Mat3` (`phys_math::types`) | `at_03_03_quaternion_and_matrix_helpers`, `at_03_03_body_point_moves_at_w_cross_r` | 068723f |
| 2 | `det::min`, `max`, `clamp`, `sqrt` | `at_03_03_min_max_clamp_follow_the_one_rule` | 1b77e56 (**wrong message**, see "My slips") |
| 3 | `det::sin`, `cos`, `sin_cos`, `tan`: port of FreeBSD `msun` | `at_03_03_sin_cos_tan_within_2_ulp` | 16090e2 |
| 4 | `det::asin`, `acos`, `atan`, `atan2`, `exp`, `ln`: port of FreeBSD `msun` | `at_03_03_inverse_exp_ln_sqrt_within_their_ulp` | 947d522 |
| 5 | Mass properties (`phys_math::mass`): closed forms, a closed mesh by signed tetrahedra, the compound sum, the principal frame by 8 Jacobi sweeps | `at_03_02_inward_winding_is_refused` | dccecd7 |
| 6 | `phys_collision`: `Geometry` (shape data), `HullAsset` (hull builder, content hash), exact side tests; `phys_math::fnv` | unit tests only (PLAN: the hull is reached through step 8) | c1aebe9 |
| 7 | `phys_dynamics`: the body records (`BodyHot`, `BodyCold`) and the integrator (`integrate`, `apply_impulse`, `add_force`, `add_torque`, origin and centre-of-mass conversion) | unit tests only (21, debug and release) | 4b39d1f |
| 8 to 11, part 1 | `phys_collision`: `ShapeRecord`. `phys_dynamics`: `state_differs`, the measure of `WakeMode::Auto` | unit tests only (22 and 26) | ca8d88e |
| 8 to 11, part 2 | `phys_world`, all of it: errors, config, handles, the world and its commands (8); `World::step`, forces, impulses, setters (9); schema, image, loader, hash, rollback, poison (10); `FixedStep` (11) | the 25 tests that were left; **31 of 31** | 1c1f279 |
| 12 | `at_03_10_no_heap_allocation_in_step`, `at_03_09_same_hashes_run_against_run` | both passed on the code of 1c1f279 with no change | 1c1f279 |

**Steps 8 to 11 are one commit, not four.** I wrote the world as one piece and compiled
it once at the end, so I cannot show each step's tests turning green on their own. The
commit message lists the 25 tests.

**AT-03-09 first passed on this PC on 2026-12-11, in the first run of the acceptance
tests after `phys_world` compiled.** The run stopped there to tell you, as the order
says, so that you apply `docs/phases/phase-03/P03-ci.patch`. Still to do after that:
step 13 (benchmarks), step 14 (README, STATUS, the spec lines for the port, the four
N-mutation trials), and this file rewritten from the template.

### Steps 8 to 12: evidence

Windows 11, rustc 1.100.1, 2026-12-11. Each command was run as written.

    $ cargo test -p phys_world -p phys_collision -p phys_dynamics --locked    (and with --release)
    test result: ok. 22 passed; 0 failed; 0 ignored      (phys_collision)
    test result: ok. 26 passed; 0 failed; 0 ignored      (phys_dynamics)
    test result: ok. 65 passed; 0 failed; 0 ignored      (phys_world)

    $ cargo test --workspace --locked --no-fail-fast          (debug; the acceptance lines)
    test result: ok. 1 passed; 0 failed; 0 ignored; finished in 3.97s      p03_alloc
    test result: ok. 1 passed; 0 failed; 0 ignored; finished in 27.40s     p03_determinism
    test result: ok. 4 passed; 0 failed; 0 ignored; finished in 25.18s     p03_mass
    test result: ok. 5 passed; 0 failed; 0 ignored; finished in 3.59s      p03_math
    test result: ok. 13 passed; 0 failed; 0 ignored; finished in 6.06s     p03_motion
    test result: ok. 7 passed; 0 failed; 0 ignored; finished in 14.92s     p03_state

    $ cargo test --workspace --locked --no-fail-fast --release
    test result: ok. 1 passed; 0 failed; 0 ignored; finished in 0.54s      p03_alloc
    test result: ok. 1 passed; 0 failed; 0 ignored; finished in 2.46s      p03_determinism
    test result: ok. 4 passed; 0 failed; 0 ignored; finished in 5.96s      p03_mass
    test result: ok. 5 passed; 0 failed; 0 ignored; finished in 0.24s      p03_math
    test result: ok. 13 passed; 0 failed; 0 ignored; finished in 1.57s     p03_motion
    test result: ok. 7 passed; 0 failed; 0 ignored; finished in 1.92s      p03_state

    $ cmp target/tmp/p03-hashes-windows-x86_64-debug.txt target/tmp/p03-hashes-windows-x86_64-release.txt
    (no output: the two files are the same, byte for byte; 661 lines, 52,142 bytes each)

    $ cargo fmt --all --check                                             exit 0
    $ cargo clippy --workspace --all-targets --locked -- -D warnings      exit 0, no warning
    $ python tools/gate/gate.py check --phase 3 --type build
    VERDICT: GREEN
    Lock code: fd92968bc282

(The gate check was run on commit 1c1f279 with this file changed and nothing else. It
runs again at the end of the run.)

**The debug and release hash files agree on this PC.** That is one platform. The other
two systems and the comparison between them are CI's, once the patch is applied. NOT
RUN: any platform but Windows; wasm32.

How `phys_world` is made, in short:

- **One list of fields** (`snapshot.rs`). A macro makes each record's row type, its
  schema table, its writer and its reader from one list. The image, the state hash, the
  rollback snapshot and `image_schema()` all come from it, so a field cannot be in one
  and missing in another.
- **The state hash** is FNV-1a over the same bytes the image has in sections 2 to 10. A
  unit test writes the image and hashes those bytes by hand to show it.
- **The rollback snapshot** is those same bytes in a buffer it owns. It allocates while
  the buffer grows, on the first save, and never after.
- **The loader** (`state.rs`) reads untrusted bytes in the stages of `NETCODE.md` 6:
  frame, counts against the bytes and the caller's limits before any memory is taken,
  records, structure, and only then a new world. It checks canonical form by writing
  each record back and comparing bytes. A unit test flips every byte of a sample image
  three ways: every changed image is either refused or loads and writes back bit for
  bit. (The one exception is the engine version in the header: the loader does not
  judge it, as `NETCODE.md` 5 says, and the writer puts its own.)
- **The step** does no allocation: every array is made in `World::new`. AT-03-10
  measures it.
- **Every command is all or nothing**: it works on a copy and stores it only if the
  result is finite.

**Choices I made where no document gives a rule: `docs/DECISIONS.md` D-038, points a to
q.** You have not seen them. The ones I would look at first:

1. A dynamic body with no shape falls under gravity and takes no force or impulse (b).
2. A velocity given to a static body is checked and not stored (c).
3. A push whose result would not be finite is refused with `InvalidArgument`; it does
   not poison the world (d).
4. At a restore the snapshot's assets must be the world's first assets, slot for slot
   (l).
5. The asset list grows as assets are registered and is not sized in `World::new`. This
   departs from the letter of PLAN C9; a hull asset is about 1.3 kB (n).
6. Default capacities 8,192 bodies, 16,384 shapes, 1,024 assets; default material
   0.6 / 0.6 / 0 (a).

### Steps 5 and 6: evidence

    $ cargo test -p phys_math -p phys_collision --locked        (and the same with --release)
    test result: ok. 21 passed; 0 failed; 0 ignored      (phys_collision)
    test result: ok. 55 passed; 0 failed; 0 ignored      (phys_math)
    $ cargo test -p phys_acceptance --locked --test p03_mass -- inward_winding   (debug, then --release)
    test at_03_02_inward_winding_is_refused ... ok
    $ cargo clippy --workspace --all-targets --locked -- -D warnings      exit 0, no output

How the hull builder is made, in short (the file's head has the rules):

- **Exact side tests.** "Which side of this face is the point on" is answered exactly:
  first in `f64` with an error bound that I derived in the file (`2^-49` of the sum of
  the absolute terms), and inside that bound with whole numbers of up to 896 bits on the
  stack. So a point in the plane of a face is "not outside" on every machine, and the
  hull cannot come out open. No allocation in the test itself.
- **Corners are counted, not points** (D-035): a point is a corner if faces of three or
  more planes meet at it. The asset is then built again from the corners alone.
- **Cost**: each point against every face so far. Fine for a collision mesh, slow for
  100,000 points. Not measured.
- `Cargo.lock` gained the line `phys_collision -> phys_math` (PLAN section 5), edited
  with the Edit tool so that `--locked` stays in every command.

### Steps 2 to 4: evidence

    $ cargo test -p phys_math --locked            (and the same with --release)
    test result: ok. 38 passed; 0 failed; 0 ignored
    $ cargo test -p phys_acceptance --locked --release --test p03_math
    test at_03_03_body_point_moves_at_w_cross_r ... ok
    test at_03_03_min_max_clamp_follow_the_one_rule ... ok
    test at_03_03_inverse_exp_ln_sqrt_within_their_ulp ... ok
    test at_03_03_sin_cos_tan_within_2_ulp ... ok
    test at_03_03_quaternion_and_matrix_helpers ... ok
    test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
    $ cargo clippy --workspace --all-targets --locked -- -D warnings      exit 0

Worst error the locked test measures (the larger of: from the true value, from the true
value rounded to `f32`; three seeds, 100 000 inputs each; debug, `--nocapture`):

| Function | Worst | Limit |
|---|---|---|
| `sin`, `cos`, `tan`, `sin_cos` | 1.000 ulp | 2 |
| `asin`, `acos`, `atan`, `exp`, `ln` | 1.000 ulp | 2 |
| `atan2` | 1.388 ulp | 2 |
| `sqrt` | 0.000 ulp | 0 |

(1.000 means: the result was the `f32` next to the correctly rounded one at least once,
and never further.)

**The port.** Source: `github.com/freebsd/freebsd-src`, `lib/msun/src`, pinned at the
commit `c8341e61540641af9bc591794387e679c0a93513` (the newest commit that touched that
folder on 2026-12-11, dated 2026-11-16; VERIFIED: I downloaded each file at that commit
and ported from the downloaded text). Fourteen files, in four Rust files under
`crates/phys_math/src/det/`, each with Sun's notice and the list of its sources:

| Rust file | From |
|---|---|
| `rem_pio2.rs` | `e_rem_pio2f.c`, `k_rem_pio2.c` |
| `trig.rs` | `k_sinf.c`, `k_cosf.c`, `k_tanf.c`, `s_sinf.c`, `s_cosf.c`, `s_tanf.c` |
| `inverse.rs` | `e_asinf.c`, `e_acosf.c`, `s_atanf.c`, `e_atan2f.c` |
| `exp_ln.rs` | `e_expf.c`, `e_logf.c` |

PLAN.md section 11 lists twelve files; `s_cosf.c` and `s_tanf.c` are the two more (the
plan read `s_sinf.c` as the pattern of all three). `k_tanf.c` carries a notice of 2004
with the same permission; it is kept too.

What differs from the source, in every file: the fixed NaN instead of `x - x`; the value
of an overflow or underflow returned directly where the source computes it to raise a
flag; constants written with the source's bits and compared with its decimals by a unit
test. In `rem_pio2.rs`: the kernel is ported for one input word and `prec = 0` only (the
one way the `f32` routines call it); `scalbn` is a multiplication by an exact power of
two and `floor` is a cast and a comparison, so no library function is called; and the
source's two open-ended loops carry a bound so that no index can leave its array (see
"What I am least sure about").

## My slips

1. **Commit 1b77e56 is step 2 and carries step 1's message.** The message file was not
   rewritten (the tool refused the write because I had not read the file first) and the
   commit ran in the same batch. The content is right: `crates/phys_math/src/det.rs`
   only. I did not amend it: CLAUDE.md says never rewrite history unless asked. The
   message of 16090e2 says so too. Say the word and I reword it before the push.
2. **One guard refusal, my own slip** (rule of 2026-12-08): I named a locked support
   file in a shell command with `sed` to read some lines. Refused; redone once with the
   Grep tool; nothing was written.

### Step 1: evidence

    $ cargo test -p phys_math --locked
    test result: ok. 9 passed; 0 failed
    $ cargo test -p phys_acceptance --locked --test p03_math -- quaternion_and_matrix body_point_moves
    test at_03_03_body_point_moves_at_w_cross_r ... ok
    test at_03_03_quaternion_and_matrix_helpers ... ok
    test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out
    $ (the same with --release)
    test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out
    $ cargo clippy --workspace --all-targets --locked -- -D warnings      exit 0

What the engine measures against the limits (worst of the three seeds, debug; `--nocapture`):

| Helper | Engine | The test's reference model | Limit |
|---|---|---|---|
| `Quat * Quat` | 1.999 ulp | 1.999 | 4 |
| `Quat::normalized` | 0.500 | 0.500 | 4 |
| `Quat::rotate` | 1.000 | 5.239 | 8 |
| `to_mat3` then `mul_vec3` | 1.711 | 7.479 | 8 |
| `Mat3::mul_vec3` | 1.998 | 1.998 | 4 |
| `Mat3 * Mat3` | 2.000 | 2.000 | 4 |
| `Vec3::dot` | 1.988 | 1.988 | 4 |
| `Vec3::cross` | 1.000 | 1.000 | 4 |
| `Vec3::length` | 0.500 | 0.500 | 4 |
| `Quat::turned` | 0.250 | 1.063 | 8 |

Risk R13 of PLAN.md (little room on `rotate`) did not come true. Why the engine is below
the model: `rotate` and `to_mat3` divide by `|q|^2`, which is `q v q^-1` as `MATH.md` 2.2
writes it; the model uses the conjugate alone, so the rounding of a stored unit
quaternion's length scales its result. `turned` divides the product by its own length in
`f64`, which for a unit quaternion is the `sqrt(1 + |t|^2)` of `MATH.md` 3.3 and the
`q <- q / |q|` of `MATH.md` 2.2 in one rounding.

## Deviations from the spec or plan (so far)

- **Your order says "in phys_math and phys_world"; PLAN.md puts step 6 in
  `phys_collision` and step 7 in `phys_dynamics`.** I follow PLAN.md (approved with the
  lock) and `ARCHITECTURE.md` 1. Say so if you meant two crates only.
- `Quat::rotate`, `Quat::to_mat3`: divide by `|q|^2` (above). `Quat::turned`: normalises
  in the same `f64` computation (above). Both are inside the documents' formulas for a
  unit quaternion; neither was needed to pass (the model without them passes too).
- Unit tests inside core crates cannot call `f64::max` or any `std` math: the gate's lint
  list applies to test code of a core crate too. They use identities, integers and
  hand-written helpers.
- **PLAN C9, "every array is sized in `World::new`": the asset list is not** (D-038 n).
- `Cargo.lock`: the entry of `phys_world` gained `phys_collision` and `phys_dynamics`,
  written with the Edit tool, as in step 6. `cargo ... --locked` accepts the file.
- The other choices of this run are D-038.

## BLOCKED

None. **B2 (the CI patch for the locked CI file) is now yours:** AT-03-09 passed on
this PC on 2026-12-11 (commit 1c1f279), in debug and in release. Until the patch is
applied, CI prints each system's hashes and compares nothing between systems.
