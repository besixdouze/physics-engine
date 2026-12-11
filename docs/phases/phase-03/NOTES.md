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
| 1 | `Vec3`, `Quat`, `Mat3` (`phys_math::types`) | `at_03_03_quaternion_and_matrix_helpers`, `at_03_03_body_point_moves_at_w_cross_r` | this one |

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

## BLOCKED

None so far. B2 (the CI patch for the locked CI file) is open by design: yours to apply
when AT-03-09 first passes on this PC; this run tells you the moment.
