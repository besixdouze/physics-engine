# Acceptance tests (locked after the user approves them)

Written in the plan run, before the code, from `docs/spec/ACCEPTANCE.md`.

- File names: `tests/pNN_name.rs`, NN = two-digit phase number. `#[test]` functions live only in
  these top-level files.
- Helpers and oracles: new files in `tests/support/`, included from the test file with
  `#[path = "support/pNN_oracle.rs"] mod oracle;`. An oracle never calls the code it checks.
- Every analytic test covers a range of parameters, including generated cases with a printed seed.
- Tolerances are named constants at the top of the file, each with its reason.
- Expected values come from a formula, an independent oracle or a cited source. Never from the
  engine's own output.
- No `#[ignore]`, no platform `cfg` on tests, no test that cannot fail.
- Above each test: which wrong or faked implementation it catches.
