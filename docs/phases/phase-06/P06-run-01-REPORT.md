# P06 run 01: GATE report

Sections 1 to 7 are written by gate.py. Section 8 is Claude Code's own account: claims, not evidence. Section 9 is yours.

## 1. Verdict

**GREEN**

GREEN means the automatic checks passed. It does not mean the phase passed.

Failures:
- none

Needs approval:
- none

Warnings:
- 48 code markers to read (see the marker list)

## 2. Identity

- Time: 2026-12-29T23:32:24-04:00
- System: Windows-11-10.0.26300-SP0
- Tools: rustc 1.100.1 (20ddd0171 2026-11-25); cargo 1.100.1 (3acc79c0c 2026-11-05); Python 3.15.2
- Commit: 918acfe20fe80b1d294efa00b4364b5a949f49fd (branch main)
- Compared against: phase-05-approved
- **Lock code: 74591cdeb2cd** (must equal the code you wrote down)
- Code saved by the outside copy: 74591cdeb2cd (matches)
- Gate script matches the locked version: yes
- Gate script run from inside the project: no

## 3. Gate criteria (copied from the roadmap)

```markdown
## Every gate
- [E1] The report from my outside copy of the gate has no RED. Warnings are explained.
- [E2] All earlier tests still pass in debug and release.
- [E3] Every criterion of the phase maps to a named test, command or document section in NOTES.md.
- [E4] From phase 3: the save, restore and replay test covers every new piece of state.
- [E5] From phase 3: state hashes match on every CI platform. Missing platforms are listed.
- [E6] From phase 3: no heap allocation in `World::step()`.
- [E7] Hot-path changes have benchmarks with machine, command and raw output.
- [E8] Known limits are written down. README.md matches what exists, and each capability it lists names a passing test or benchmark.
- [E9] A gate review in a new session by another model says PASS (code phases, 2 onward).
- [E10] From phase 4: I opened the listed scenes.
- [E11] I approve: tag and lock, following PROMPTS.md.

## Phase 6 — Narrow-phase for convex shapes
Goal: correct contacts between spheres, boxes, capsules and hulls.
- [G6.1] Every shape pair against an independent oracle: distance, depth and normal, including degenerate cases.
- [G6.2] Face and edge contacts produce correct multi-point manifolds with stable feature IDs.
- [G6.3] Non-convergence is detected and handled as specified; no endless loops.
- [G6.4] Far-from-origin and large size ratio cases, with limits stated.
- [G6.5] Shape casts and closest-point queries against the oracle.
```

## 4. Automatic checks

| Command | Exit | Seconds | Passed | Failed | Ignored | Filtered |
|---|---|---|---|---|---|---|
| `cargo fmt --all --check` | 0 | 3.7 | - | - | - | - |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | 1.2 | - | - | - | - |
| `cargo test --workspace --exclude phys_acceptance --locked --no-fail-fast` | 0 | 81.7 | 410 | 0 | 0 | 0 |
| `cargo test -p phys_acceptance --locked --no-fail-fast` | 0 | 773.4 | 107 | 0 | 0 | 0 |
| `cargo test -p phys_acceptance --release --locked --no-fail-fast` | 0 | 108.3 | 107 | 0 | 0 | 0 |
| `python -P integrations/unity/run_tests.py` | 0 | 122.1 | 12 | 0 | 0 | 0 |

- Locked acceptance tests: 107
- New acceptance tests not yet locked: none
- Locked files modified: none
- Locked files deleted: none
- New protected files: none
- Forbidden crates: none
- Core crate rule problems: none

Code markers (a text scan: it can miss things and can flag harmless lines):

```
WARN behaves differently under test: crates/phys_collision/src/narrow/again/tests.rs:468: let asked = std::env::var("PHYS_WIDE_CASES").ok();
WARN unsafe code: crates/phys_ffi/src/exports.rs:62: unsafe fn check_sized<T>(pointer: *const T) -> Result<(), PhysError> {
WARN unsafe code: crates/phys_ffi/src/exports.rs:68: let size = unsafe { pointer.cast::<u32>().read() };
WARN unsafe code: crates/phys_ffi/src/exports.rs:80: unsafe fn read_sized<T: Copy>(pointer: *const T) -> Result<T, PhysError> {
WARN unsafe code: crates/phys_ffi/src/exports.rs:82: unsafe { check_sized(pointer)? };
WARN unsafe code: crates/phys_ffi/src/exports.rs:84: Ok(unsafe { pointer.read_unaligned() })
WARN unsafe code: crates/phys_ffi/src/exports.rs:91: unsafe fn read_three(pointer: *const f32) -> Result<[f32; 3], PhysError> {
WARN unsafe code: crates/phys_ffi/src/exports.rs:96: Ok(unsafe { pointer.cast::<[f32; 3]>().read() })
WARN unsafe code: crates/phys_ffi/src/exports.rs:183: pub unsafe extern "C" fn phys_world_create(
WARN unsafe code: crates/phys_ffi/src/exports.rs:190: unsafe { create_world(abi_version, desc, out_world) }
WARN unsafe code: crates/phys_ffi/src/exports.rs:203: unsafe fn create_world(abi_version: u32, desc: *const PhysWorldDesc, out_world: *mut u64) -> u32 {
WARN unsafe code: crates/phys_ffi/src/exports.rs:215: let desc = match unsafe { read_sized(desc) } {
WARN unsafe code: crates/phys_ffi/src/exports.rs:248: unsafe { out_world.write_unaligned(handle) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:282: pub unsafe extern "C" fn phys_world_step(world: u64, report: *mut PhysStepReport) -> u32 {
WARN unsafe code: crates/phys_ffi/src/exports.rs:285: unsafe { check_sized(report.cast_const())? };
WARN unsafe code: crates/phys_ffi/src/exports.rs:297: unsafe { report.write_unaligned(out) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:308: pub unsafe extern "C" fn phys_world_state_hash(world: u64, out_hash: *mut u64) -> u32 {
WARN unsafe code: crates/phys_ffi/src/exports.rs:315: unsafe { out_hash.write_unaligned(hash) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:326: pub unsafe extern "C" fn phys_world_last_error(world: u64, detail: *mut PhysErrorDetail) -> u32 {
WARN unsafe code: crates/phys_ffi/src/exports.rs:329: unsafe { check_sized(detail.cast_const())? };
WARN unsafe code: crates/phys_ffi/src/exports.rs:331: unsafe { detail.write_unaligned(scope.error.detail()) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:343: pub unsafe extern "C" fn phys_body_create(
WARN unsafe code: crates/phys_ffi/src/exports.rs:353: let desc = unsafe { read_sized(desc)? };
WARN unsafe code: crates/phys_ffi/src/exports.rs:383: unsafe { out_body.write_unaligned(handle) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:415: pub unsafe extern "C" fn phys_body_apply_impulse(
WARN unsafe code: crates/phys_ffi/src/exports.rs:423: let (impulse, point) = unsafe { (read_three(impulse)?, read_three(point)?) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:445: pub unsafe extern "C" fn phys_shape_create(
WARN unsafe code: crates/phys_ffi/src/exports.rs:456: let desc = unsafe { read_sized(desc)? };
WARN unsafe code: crates/phys_ffi/src/exports.rs:498: unsafe { out_shape.write_unaligned(handle) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:523: pub unsafe extern "C" fn phys_bodies_copy_states(
WARN unsafe code: crates/phys_ffi/src/exports.rs:541: unsafe { out_count.write(count) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:560: unsafe {
WARN unsafe code: crates/phys_ffi/src/exports.rs:569: unsafe { out_count.write(copied) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:640: unsafe { phys_world_create(PHYS_ABI_VERSION, &world_desc(convention), &mut world) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:648: assert_eq!(unsafe { phys_body_create(world, desc, &mut body) }, OK);
WARN unsafe code: crates/phys_ffi/src/exports.rs:655: assert_eq!(unsafe { phys_world_state_hash(world, &mut hash) }, OK);
WARN unsafe code: crates/phys_ffi/src/exports.rs:694: unsafe { phys_shape_create(world, body, &a_box, &mut shape) },
WARN unsafe code: crates/phys_ffi/src/exports.rs:715: let status = unsafe { phys_shape_create(world, body, &desc, &mut out) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:744: let status = unsafe { phys_bodies_copy_states(world, out, 0, 64, &mut count) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:753: unsafe { phys_bodies_copy_states(world, core::ptr::null_mut(), 0, 64, &mut count) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:766: unsafe { phys_bodies_copy_states(world, records.as_mut_ptr(), 3, 64, &mut count) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:798: unsafe { phys_bodies_copy_states(world, records.as_mut_ptr(), 3, 64, &mut count) };
WARN unsafe code: crates/phys_ffi/src/exports.rs:842: assert_eq!(unsafe { phys_world_step(world, &mut report) }, OK);
WARN unsafe code: crates/phys_ffi/src/exports.rs:866: assert_eq!(unsafe { phys_world_state_hash(world, &mut hash) }, 1);
WARN unsafe code: crates/phys_ffi/src/registry.rs:130: unsafe impl Word for AtomicU64 {
WARN unsafe code: crates/phys_ffi/src/registry.rs:198: unsafe impl<W: Word + Sync> Sync for Place<W> {}
WARN unsafe code: crates/phys_ffi/src/registry.rs:323: // entry exists (see `unsafe impl Sync for Place`), and the `&mut self` keeps this
WARN unsafe code: crates/phys_ffi/src/registry.rs:325: unsafe { &mut *self.place.entry.get() }
```

## 5. What changed

Uncommitted:
```
(clean)
```

Diff summary against the comparison point:
```
 .github/workflows/ci.yml                           |   65 +-
 Cargo.lock                                         |    1 +
 README.md                                          |  146 ++-
 acceptance/tests/p04_queries.rs                    |  152 ++-
 acceptance/tests/p05_threads.rs                    |  637 +++++++++-
 acceptance/tests/p06_alloc.rs                      |   71 ++
 acceptance/tests/p06_casts.rs                      |  803 +++++++++++++
 acceptance/tests/p06_determinism.rs                |  275 +++++
 acceptance/tests/p06_limits.rs                     |  785 +++++++++++++
 acceptance/tests/p06_manifolds.rs                  | 1051 +++++++++++++++++
 acceptance/tests/p06_pairs.rs                      |  895 ++++++++++++++
 acceptance/tests/p06_queries.rs                    |  419 +++++++
 acceptance/tests/p06_rebuild.rs                    |  648 +++++++++++
 acceptance/tests/support/p05_orders.rs             |  222 ++++
 acceptance/tests/support/p06.rs                    |   76 ++
 acceptance/tests/support/p06_distance.rs           |  477 ++++++++
 acceptance/tests/support/p06_engine.rs             |  142 +++
 acceptance/tests/support/p06_hard.rs               |  245 ++++
 acceptance/tests/support/p06_judge.rs              |  318 +++++
 acceptance/tests/support/p06_overlap.rs            |  149 +++
 acceptance/tests/support/p06_region.rs             |  344 ++++++
 acceptance/tests/support/p06_shapes.rs             |  788 +++++++++++++
 apps/sandbox_desktop/Cargo.toml                    |    5 +-
 apps/sandbox_desktop/src/main.rs                   |   12 +-
 apps/sandbox_desktop/src/render/lists.rs           |  104 +-
 apps/sandbox_desktop/src/scenes/caster.rs          |  201 ++++
 apps/sandbox_desktop/src/scenes/mod.rs             |  170 ++-
 apps/sandbox_desktop/src/scenes/s10_far.rs         |   97 ++
 apps/sandbox_desktop/src/scenes/s11_hard.rs        |  165 +++
 apps/sandbox_desktop/src/scenes/s12_casts.rs       |  102 ++
 apps/sandbox_desktop/src/scenes/s8_pairs.rs        |  126 ++
 apps/sandbox_desktop/src/scenes/s9_rocking.rs      |  108 ++
 apps/sandbox_desktop/src/scenes/tests.rs           |  262 +++++
 apps/sandbox_desktop/src/ui.rs                     |   49 +-
 apps/sandbox_desktop/src/viewer.rs                 |   55 +-
 apps/sandbox_desktop/src/window.rs                 |   24 +-
 crates/phys_collision/Cargo.toml                   |    2 +-
 crates/phys_collision/src/bounds.rs                |   42 +-
 crates/phys_collision/src/faces.rs                 |  683 +++++++++++
 crates/phys_collision/src/farthest.rs              |  194 ++++
 crates/phys_collision/src/hull.rs                  |   66 +-
 crates/phys_collision/src/lib.rs                   |   17 +-
 crates/phys_collision/src/narrow.rs                |  366 ++++++
 crates/phys_collision/src/narrow/again.rs          |  283 +++++
 crates/phys_collision/src/narrow/again/named.rs    |  729 ++++++++++++
 crates/phys_collision/src/narrow/again/tests.rs    |  522 +++++++++
 crates/phys_collision/src/narrow/axes.rs           |  555 +++++++++
 crates/phys_collision/src/narrow/cast.rs           |  510 ++++++++
 crates/phys_collision/src/narrow/clip.rs           |  758 ++++++++++++
 crates/phys_collision/src/narrow/closest.rs        |  553 +++++++++
 crates/phys_collision/src/narrow/cores.rs          |  115 ++
 crates/phys_collision/src/narrow/expand.rs         |  690 +++++++++++
 crates/phys_collision/src/narrow/features.rs       |  278 +++++
 crates/phys_collision/src/narrow/manifold.rs       |   84 ++
 crates/phys_collision/src/narrow/oracle.rs         |  133 +++
 crates/phys_collision/src/narrow/pair.rs           |  407 +++++++
 crates/phys_collision/src/narrow/reduce.rs         |  535 +++++++++
 crates/phys_collision/src/narrow/round.rs          |  687 +++++++++++
 crates/phys_collision/src/narrow/solid.rs          |  553 +++++++++
 crates/phys_collision/src/narrow/solid/tests.rs    |  609 ++++++++++
 crates/phys_collision/src/narrow/tests.rs          |  306 +++++
 crates/phys_collision/src/query.rs                 |   41 +-
 crates/phys_collision/src/testing.rs               |  181 +++
 crates/phys_collision/src/tree.rs                  |  345 +++++-
 crates/phys_collision/src/twofold.rs               |  421 +++++++
 crates/phys_collision/src/vector.rs                |  112 ++
 crates/phys_ffi/src/lib.rs                         |    4 +-
 crates/phys_ffi/src/registry.rs                    |   94 +-
 crates/phys_world/Cargo.toml                       |    2 +-
 crates/phys_world/src/broadphase.rs                |  128 +-
 crates/phys_world/src/broadphase/tests.rs          |  101 ++
 crates/phys_world/src/config.rs                    |    2 +-
 crates/phys_world/src/contacts.rs                  |  117 ++
 crates/phys_world/src/contacts/tests.rs            |  412 +++++++
 crates/phys_world/src/lib.rs                       |   12 +-
 crates/phys_world/src/query.rs                     |   96 +-
 crates/phys_world/src/query/tests.rs               |  112 +-
 crates/phys_world/src/world.rs                     |    7 +-
 docs/COMMIT-MAP.md                                 |  238 ++++
 docs/DECISIONS.md                                  |  340 +++++-
 docs/STATUS.md                                     |  320 ++++-
 docs/benchmarks/BENCHMARKS.md                      |  419 ++++++-
 docs/benchmarks/README.md                          |    3 +-
 .../benchmarks/raw/p06-2026-12-24-contacts-mix.csv |  468 ++++++++
 docs/benchmarks/raw/p06-2026-12-24-contacts.csv    |  856 ++++++++++++++
 docs/benchmarks/raw/p06-2026-12-24-profile-age.csv |   89 ++
 .../raw/p06-2026-12-24-profile-cache.csv           |   90 ++
 .../raw/p06-2026-12-24-profile-drift.csv           |  380 ++++++
 .../raw/p06-2026-12-24-profile-plain.csv           |   14 +
 .../raw/p06-2026-12-24-profile-probes.patch        | 1130 ++++++++++++++++++
 .../raw/p06-2026-12-24-profile-repair.csv          |   63 +
 .../raw/p06-2026-12-24-profile-split.csv           |   69 ++
 .../p06-2026-12-28-contacts-after-step-12-2.csv    |  197 ++++
 .../p06-2026-12-28-contacts-after-step-12-3.csv    |  197 ++++
 .../raw/p06-2026-12-28-contacts-after-step-12.csv  |  197 ++++
 .../p06-2026-12-28-contacts-before-step-12-2.csv   |  191 +++
 .../p06-2026-12-28-contacts-before-step-12-3.csv   |  191 +++
 .../raw/p06-2026-12-28-contacts-before-step-12.csv |  191 +++
 .../raw/p06-2026-12-28-pairs-after-trees.csv       |   79 ++
 .../raw/p06-2026-12-28-pairs-before-trees.csv      |   79 ++
 .../raw/p06-2026-12-28-queries-after-trees.csv     |  102 ++
 .../raw/p06-2026-12-28-queries-before-trees.csv    |  102 ++
 .../raw/p06-2026-12-28-step-after-trees.csv        |   45 +
 .../raw/p06-2026-12-28-step-before-trees.csv       |   45 +
 .../raw/p06-2026-12-29-contacts-after-m1-2.csv     |  192 +++
 .../raw/p06-2026-12-29-contacts-after-m1-3.csv     |  192 +++
 .../raw/p06-2026-12-29-contacts-after-m1.csv       |  192 +++
 .../raw/p06-2026-12-29-contacts-before-m1-2.csv    |  192 +++
 .../raw/p06-2026-12-29-contacts-before-m1-3.csv    |  192 +++
 .../raw/p06-2026-12-29-contacts-before-m1.csv      |  192 +++
 docs/phases/phase-05/P05-run-01-DIFF.md            |    5 +
 docs/phases/phase-05/P05-run-01-REPORT.md          |  868 ++++++++++++++
 docs/phases/phase-05/P05-run-01-evidence.json      |  449 ++++++++
 docs/phases/phase-06/NOTES.md                      |  238 ++++
 docs/phases/phase-06/P06-accept.patch              |  234 ++++
 docs/phases/phase-06/P06-ci-hashes.patch           |   52 +
 docs/phases/phase-06/P06-ci.patch                  |  225 ++++
 docs/phases/phase-06/P06-gate-REVIEW-2.md          |  556 +++++++++
 docs/phases/phase-06/P06-gate-REVIEW.md            |  793 +++++++++++++
 docs/phases/phase-06/P06-queries.patch             |  217 ++++
 docs/phases/phase-06/P06-test-REVIEW.md            | 1034 +++++++++++++++++
 docs/phases/phase-06/P06-threads.patch             | 1217 ++++++++++++++++++++
 docs/phases/phase-06/P06-wide.patch                | 1117 ++++++++++++++++++
 docs/phases/phase-06/PLAN.md                       |  760 ++++++++++++
 docs/research/BRIEF_CHANGES.md                     |   75 ++
 docs/spec/ACCEPTANCE.md                            |  108 +-
 docs/spec/ARCHITECTURE.md                          |   56 +-
 docs/spec/FFI.md                                   |   20 +-
 docs/spec/MATH.md                                  |  400 ++++++-
 .../unity/com.physics-engine.unity/README.md       |   20 +-
 tools/bench/Cargo.toml                             |    3 +
 tools/bench/src/contacts.rs                        |  302 +++++
 tools/bench/src/main.rs                            |   90 +-
 tools/comparison/README.md                         |   24 +-
 tools/comparison/box3d/CMakeLists.txt              |   14 +-
 tools/comparison/box3d/contacts.c                  |  432 +++++++
 tools/comparison/contacts/blocks.py                |  212 ++++
 tools/comparison/contacts/run.py                   |  108 ++
 tools/comparison/rapier/Cargo.lock                 |  114 ++
 tools/comparison/rapier/Cargo.toml                 |   10 +
 tools/comparison/rapier/src/bin/contacts.rs        |  215 ++++
 tools/gate/protected.lock.json                     |   51 +-
 142 files changed, 38776 insertions(+), 543 deletions(-)
```

## 6. Full text of new or changed acceptance tests and specs

None.

### Gate review by a separate session

````markdown
# Phase 6 gate review

- Reviewer: Claude Fable 5.2 (`claude-fable-5-2`), 2026-12-28. The build is by another model
  (Claude Opus 5.6). I have nothing of its sessions but the repository.
- Reviewed: the lock commit `3dd3062` (lock code `74591cdeb2cd`, 112 files, 107 tests, as the
  order says), with `af00ea1` on top (D-061, documents only).
- Project files changed by this run: this file; `docs/DECISIONS.md` (D-061, as ordered);
  `docs/STATUS.md` (rows K26 and K27 as ordered, and its head). No engine code, no test and no
  locked file. Faults and debug prints were made in a `git clone` outside the project.
- Every number below was measured in this run unless it says otherwise. Outputs are kept in
  `D:\dev\phase-06-evidence\gate-review\` (outside the repository; file names are given).
- **A correction to the two earlier parts of this file** (commits `fad1b7b`, `dfa5246`): they
  counted finding F1 as 189 contacts and 149 casts. Most of that was my own measure, not the
  engine (section 14, slip 3). The right counts are below: 6 contacts, 9 casts, 3 late casts.

## Verdict: FAIL, no blocker, one major finding

Inside the sizes that the acceptance tests draw from, I found nothing wrong: an oracle of my own
agrees with the engine on 2,000,000 hard pairs and 560,000 hard casts in distance, depth,
direction, contact points and time of the first touch. The gate check is GREEN, CI is green on
three systems with equal hashes, 64 new seeds give no failure, both repaired tests are right, the
three speed limits hold, nothing panics and nothing takes memory on 10,000,000 inputs of any bits.

**M1 stands in the way.** The search for the closest points has one way out that has no proof,
and the engine then says `Separated` or `Hit` as if it had one. No flag, no counter. Seen in 6
contacts of 2,000,000 (normals 0.9 to 30 degrees off) and in 9 + 3 casts of 560,000 (normals up to
66 degrees off, three hits late). All of them are outside what the tests cover: sizes of 10,000
to 1 and more, or needles and plates thinner than 1 to 100. Gate item G6.3 asks that what does
not converge is found, `MATH.md` 6.9 promises it without a condition, and `README.md` says "A
search that does not end says so". Phase 7 brings triangles, which are thinner than any plate
here.

- One short fix run is enough: M1 with its tests, and the sentences of m1.
- Everything else is at the level of PASS with known limits. If you decide to carry M1 as a known
  limit into the Phase 7 plan instead, that is yours to decide; I would not, because the answer
  is wrong without saying so.
- Not closed by this review, and yours alone: E1 (your outside gate), E10 (the scenes on your
  screen) and E11 (your approval).

## Gate items

| Item | Result | My evidence |
|---|---|---|
| G6.1 every pair against an independent oracle: distance, depth, normal, degenerate cases | **MET** | Section 2: 2,000,000 pairs, all 16 ordered pairs of kinds. Distance and depth: 0 beyond AT-06-01, largest error 0.12% of what is allowed in the test sizes. Status, closest points, direction of the depth: 0 wrong. Normals: 0 wrong in about 1,500,000 pairs of the test sizes; 6 wrong beyond 10,000 to 1 (M1) |
| G6.2 several points for faces and edges, stable IDs | **MET** | Section 2: 23,484 flush faces judged by the rule of AT-06-02, least share 1.0002 of what it asks; no two points with one ID; every point on both surfaces. Section 5: on a floor no ID changes at rest, with noise, sliding or spinning. K29 is measured there |
| G6.3 what does not converge is found and handled; no endless loops | **NOT MET, in one ending** | M1: the search can stop without its proof and say "apart". Everything else holds: every loop has a limit (section 7), the three limits are counted and flagged, 205 casts at the limit all said so |
| G6.4 far from the origin and large ratios, limits stated | **MET to the stated limits**; beyond them nothing is stated | A quarter of my pairs are up to 4,000 m out: 0 wrong. Ratios up to 1,000 to 1: 0 wrong. Beyond: M1, and m1 for the missing sentence |
| G6.5 casts and closest points against an oracle | **MET in what AT-06-05 draws** | Section 2: 0 early, 0 false hits, 0 false misses, closest points 0 wrong; 200,000 short casts by hand: 0 wrong. Needles thinner than 1 to 100 and shapes under 1 mm: M1 |
| E1 your outside gate | NOT RUN | yours |
| E2 earlier tests, debug and release | **MET** | Gate check GREEN (section 12). My own run: 397 workspace tests pass; 107 acceptance tests pass in release and 107 in debug, 0 fail (by name 43 of AT-03, 15 of AT-04, 29 of AT-05, 18 of AT-06 and 2 of E6; 21 of them in the eight Phase 6 files); CI green on three systems |
| E3 every criterion mapped to a test | **MET** | The table in NOTES.md. Two of its rows are older than D-061 (G6.1 "NOT MET", E5 "NOT MET"); both are met now |
| E4 save, restore and replay cover new state | **MET** | No state was added. `at_06_07_saved_around_a_rebuild`; section 6: three worlds, 60 saves and restores each around rebuilds, contacts and overlaps compared too: no difference |
| E5 hashes on every CI platform, missing ones listed | **MET** | CI on the lock commit: `p06-hashes: 6 files, 193 lines each, identical line by line`; wasm32 is listed as not run |
| E6 no heap in the step | **MET** | `e6_the_narrow_phase_allocates_nothing` passes. My counting allocator: 0 in 40,000,000 calls (section 7). No step calls the four functions yet |
| E7 benchmarks with machine, command, raw output | **MET** | BENCHMARKS.md 13 has them. Measured again: the least times within 2%, the medians 4% to 8% lower (section 9) |
| E8 known limits written, README true | **NOT MET** | M1 is written nowhere. Four sentences of README.md are out of date since D-061 (m1) |
| E9 gate review by another model says PASS | **NOT MET** | this file says FAIL |
| E10 you opened the scenes | NOT RUN | yours. I looked at pictures of S8 to S12 and at the window (section 10) |
| E11 approval | NOT RUN | yours |

## Findings, ranked

### Blocker

None.

### Major

**M1. The search for the closest points can stop without its proof and still say "apart".**
(F1 in the earlier parts of this file.)

- Where: `crates/phys_collision/src/narrow/closest.rs`, `search`. When the next simplex is not
  nearer than the last one (`dot(next.nearest, next.nearest) >= square`), the loop ends with
  `Ended::Apart`. Everywhere else `Apart` means proven: `distance` says `Separated`, `look` in
  `cast.rs` trusts its distance and its direction, `solid_contact` takes its direction as the
  contact normal. This way out is taken without `square - ahead <= GJK_REL_EPS * square`.
- Seen with a debug print in the clone on one contact and one cast (`one 0xd1ce5eed 15 3429`,
  `onecast 0xca570006 15 5482`, both below): the search left this way with
  `(square - ahead) / square` of 285 and of 2.2e9. The proof needs 1e-12. In the cast, round 3
  had the right direction at a gap of 6.6e-9 m; round 4 looked at a gap of 1.6e-11 m, stalled,
  and its direction took the place of the good one.
- Nothing is counted in `LimitHits` and no answer is flagged. `MATH.md` 6.3 names three ways out
  and not this one; 6.9 says "The result is flagged, a counter goes up".
- **Contacts: 6 of 2,000,000** have a normal more than 0.5 degrees from the direction of the
  closest points: 0.92, 1.08, 1.69, 4.89, 27.0 and 30.4 degrees. In each of the six `distance`
  says `Separated`, after 6 to 12 rounds, with 1.003, 1.03, 1.04, 1.05, 1.58 and 22.8 times the
  true gap (a proven end is right to 12 digits). All six are a hull of 0.4 to 2.5 mm at a hull or
  box of 13 to 55 m (10,080 to 1 and more), 3e-7 m to 5e-4 m apart. Worst:
  `gate_oracle one 0xd1ce5eed 15 3429`, a hull of 0.6 mm at a hull of 12.9 m, 3.3e-7 m apart: the
  normal is 30.4 degrees off, and along it the two overlap by 0.147 mm, a quarter of the small
  shape. The others: `one 0xd1ce5eed 13 44279`, `one 0xd1ce5eed 13 52493`,
  `one 0xd1ce5eed 13 39069`, `one 0x6a7e0006 13 49078`, `one 0x6a7e0006 15 32351`.
- **Casts: 9 of 560,000** have a normal that does not part the shapes at the touch.
  - Four break the rule of AT-06-05 itself (overlap along the normal over 2e-5 m + 1e-6 of the
    sizes). All four are needles and plates of ordinary size, 0.06 to 0.9 m against 3 to 9 m,
    thinner than 1 to 100: `gate_oracle onecast 0xca570006 15 5482` (57 degrees off, 3.5 cm),
    `onecast 0x7e57ca57 7 1066` (66 degrees, 0.37 mm), `onecast 0x7e57ca57 13 3970` (0.22 mm),
    `onecast 0xca570006 5 19458` (0.10 mm). None of the four is late or early.
  - Five more are shapes of 0.1 to 1 mm against 2 to 17 m: along the normal they overlap by 9% to
    98% of the small shape, which is 5e-6 to 2e-5 of the large one: `onecast 0xca570006 5 2625`
    (0.136 mm of a shape of 0.139 mm), `onecast 0xca570006 13 10241`, `onecast 0x7e57ca57 5 1905`,
    `onecast 0x7e57ca57 15 4689`, `onecast 0x7e57ca57 7 12871`.
- **Three casts are late**: `onecast 0xca570006 15 4327` (1.5e-6 m deep at the time said),
  `onecast 0xca570006 5 15154` (8.2e-8 m), `onecast 0x7e57ca57 13 10815` (a hull of 1 mm against
  a box of 16 x 42 x 47 m: 2.5e-5 m deep). README.md says "never said to be late".
- **That it is this way out and nothing else:** with it ended as a limit in the clone, the first
  cast run (320,000) had no late hit and no cast that breaks the rule of AT-06-05, and the worst
  overlap along a normal fell from 98% to 0.24% of the smaller shape (`repair-casts-1.txt`). The
  second cast run was not done with it. For the contacts it is the too large distance that
  shows it.
- **Where it does not happen.** None in about 1,500,000 pairs and 210,000 plain, face-on-face
  and grazing casts in the test sizes. None in 2,276,800 poses of a small shape (1 mm to 25 cm)
  that lies on or just above the inside of a face of a large one (5 to 500 m, also a plate and a
  triangle of 1 mm and 0.1 mm thickness), flat and turned any way, with gaps from -1 mm to +1 mm
  and 369,670 of them under 1e-7 m: the normal is right to 3e-6 degrees (`resting.txt`,
  `resting-thin.txt`, `tilted.txt`). The contact cases I looked at have their point at a corner
  of the large shape.
- What a game would see: a thrown plank, pole or sheet that hits another thin shape reports the
  right time and, a few times in 100,000, a normal that is degrees off, so it would bounce or
  slide the wrong way. A crumb under 1 mm at the corner of a body over 10 m gets a wrong normal for
  a tick. Rare, and silent.
- **A one-line repair was tried in the clone and is not enough** (fault `r1`): ending this way
  out as `Ended::AtTheLimit`. The late casts and the wrong cast normals go. But `IterationLimit`
  in casts rises from 102 to 191 of 320,000, 24 of them in plain casts; the contact normals do
  not change (`cores_within` hands the same points on); 8,060 searches are counted at the limit
  where there were none; and the locked tests refuse it (`at_06_05_closest_points`,
  `at_06_05_a_cast_of_no_length`, six unit tests).
- **The smallest repair that is right** (by reading, NOT TRIED): a third ending, "stalled": the
  distance is an upper bound and the direction is not proven. `look` then keeps the direction of
  the last proven round and takes its gap from the two planes, as it already does at the limit.
  `solid_contact` takes the direction from the separating axes (`polytopes(..).least()`) for such
  a pair. `distance` says what it is, or goes on from the planes. Count it. Tests: the pairs
  above as unit tests; the property "along the normal the shapes do not overlap by more than
  1e-3 of the smaller one" for sizes of 1 mm to 100 m; casts of needles and plates of 1 to 100
  up to 1 to 1,000. Then the three speed limits again, and the builder's own comparison bit by
  bit: only pairs that stalled may differ.
- Why major and not minor: it is a wrong answer that does not say so, in the one phase whose gate
  asks for exactly that, and a plank or a thin wall is nothing unusual. Why not a blocker: no
  test of the gate fails, no step uses a contact or a cast yet, and it needs shapes outside what
  `MATH.md` 6.10 names as covered.

### Minor, the weightiest first

- **m1. Documents that are not true, or say too little.**
  - `README.md`, "Built in phase 6": "the three systems of CI were not compared for these
    functions yet" (they are, and are equal); "Two locked tests fail with this code ... the
    decision is not made" (D-061: repaired, all 107 pass); "The tests named here passed on one
    Windows PC" (CI: three systems); the planned times 2.0 ms and 0.35 microseconds (D-061: 2.5 ms,
    1.0 and 7 microseconds, by the least time). These were true when written. Nobody has updated
    the file since D-061 and the lock.
  - `README.md`: "A search that does not end says so" and "never said to be late" are not true
    for M1. After the repair they are.
  - `MATH.md` 6.3 does not name the fourth way out of the search. 6.10 says what the tests
    cover, and no document says what holds beyond it.
  - Limits that are measured here and written nowhere: (a) a shape of 0.2 mm thrown 100 m ends
    at the limit of 20 rounds in 3 casts of 1,000, and says so (section 2); (b) with sizes of
    10,000 to 1 a right direction is not enough: an `f32` normal is good to 6e-8 and the search
    to 1e-6 rad, which is 0.1 mm at 100 m, so in 83 contacts and 87 casts the small shape is out
    by more than 0.1% of its size (the contacts by 2% at most) though the overlap is under 4e-6
    of the large one (section 2); (c) K29, next point.
  - `STATUS.md`, K29: equal boxes "can change the names of their points". Measured (section 5):
    never while the pose moves by 1e-7 m or less from tick to tick; in 2% of the ticks at 3e-7;
    in 88% at 1e-6. And an eight-sided face on its equal puts a point at another corner in half
    of the ticks, which the "nearest old point" of D-058, point 11, does not mend.
  - `ARCHITECTURE.md`, step table, row 2: "a point with no match is new, with no impulses and
    no flag".
    `MATH.md` 6.7 says: it "takes the impulse of the nearest old point of that pair (D-058,
    point 11)". One of the two is out of date.
  - `docs/phases/phase-06/P06-blocked.patch`, which D-061 names, is not in the repository. Its
    content is: `git diff 3dd3062~1 3dd3062 -- acceptance`.
- **m2. A frame whose numbers are set by hand is not checked as a rotation.** `Frame` has
  public `origin` and `rows` in `f64`, and `has_numbers` asks only that they are finite. With
  rows such as 1e300, 84,353 of 2,500,000 such inputs gave `Separated` with the distance `inf`,
  a contact with one point and a normal of `inf`, or a cast with `IterationLimit` and `NaN`,
  where `MATH.md` 6.11 says "never a contact" (`fuzz.txt`). The world makes every frame with
  `Frame::new` and cannot reach this. Smallest repair: refuse rows that are no rotation, or close
  the two fields to the crate (no locked test touches them; `phys_world/src/broadphase.rs` uses
  them in two places and needs a reader then).
- **m3. The world drops the counters.** `World::debug_contacts` and `World::overlap` make a
  `LimitHits` of their own and drop it. A contact still carries `limit_hit`, and an overlap whose
  search hit the limit keeps the shape in the set, so nothing is left out. But the host cannot
  learn how often, and no test holds it: fault o18 (`debug_contacts` leaves out every flagged
  contact) passes all locked tests and all unit tests. Phase 8 puts contacts into the step and
  has to put these counters into the step report (BRIEF 8.1).
- **m4. What no locked test holds** (section 4): the tie rules of `MATH.md` 6.2 and 6.6 (faults
  o01, o15 pass everything); the time of a hit rounded down, the order of the points of a
  contact, and all axes after a fall back of EPA (o06, o22, o09 pass the locked tests and fail
  only unit tests of the build, which are not locked).
- **m5. AT-06-07 compares the state hash, ray casts and overlaps by box and sphere**, not
  `debug_contacts` and not overlaps by capsule and hull. My own check does (section 6): no
  difference. A line for the Phase 8 plan, when contacts become state.
- **m6. Jolt's licence is not named beside the sentence quoted from it** in
  `narrow/expand.rs` (it is MIT, named in `docs/research/COMPARISON.md`). No code is copied
  (section 8).

## 1. The repaired tests (item 1)

`git diff 3dd3062~1 3dd3062` (`lock-commit.diff`): the CI file (Phase 6 hashes uploaded and
compared), `p06_pairs.rs` (one test), `p06_casts.rs` (one function) and the lock record. I
checked the two test changes like any other work. **Both repairs are right, and neither test is
easier for the engine.**

**`at_06_01_a_capsule_with_no_cylinder_is_a_sphere`.**

- What the engine has to do is unchanged: for a sphere and a capsule of half height 0 in the
  same pose, `want == got` for all four answers and the counters, bit for bit, both orders,
  against all four kinds.
- What changed is the check of the test on itself. Before: a capsule with a cylinder of 1% of
  its radius had to give other bits in more than 90% of the 120 pairs of a job. Now: it has to
  give other bits in **every** pair in which the oracle's own gap or depth of the two differs
  by more than 4 steps of an `f32`, and that has to be so in more than three quarters of the 120.
- **Is it right that only those must be refused? Yes.** Where the true gap of the two is the
  same (the other shape beside the middle of the capsule, or two centres at one place), equal
  answers are right answers. Asking for a difference there asks for a wrong engine. Measured
  with 64 new seeds (`capsule-counts.txt`, 2,048 jobs): in the jobs of a sphere against a sphere
  107 of 120 are refused, with every seed. The old floor needed 109. So the old test could not
  pass with any right engine: the build's BLOCKED 1 was right.
- **Is it easier now? No.** Before, 11 pairs of 120 could pass unrefused whatever they were.
  Now none may whose truth differs: in all 2,048 jobs no pair that the oracle tells apart had
  equal bits. It asks a little more than AT-06-01 does (the engine must tell a difference of 5
  `f32` steps, where AT-06-01 allows 2e-5 m), and the engine does.
- **Is three quarters a fair floor? Yes.** The oracle tells 97 to 110 of 120 apart (mean 104);
  the floor is 91. It is a floor under the test's own cases, not under the engine. Four fifths
  would leave no room (97 needed, and 97 is the least I measured).
- Faults: a capsule without cylinder that touches nothing (`i1c`) fails it at `want == got`. An
  engine that takes every capsule shorter than 2% of its radius for a sphere (`i1d`, the wrong
  model of the check built into the engine) fails it at the new line: "a longer capsule passes,
  but the oracle says 0.0013228454589789967 and 0.0012235651532487082", and 8 other tests.

**`one_normal` in `p06_casts.rs`** (used by `at_06_06_a_cast_with_the_shapes_swapped`).

- What changed: for a pair with a round shape, the oracle's normal was the direction of the
  cores at the engine's time `t`, which may be up to 1e-5 of the motion before the touch. Now it
  goes on from `t` in steps of a quarter of `STEP` (3e-8 of the motion) until the oracle's own gap
  is 0, at most to `t + EARLY + STEP`, halves 40 times, and takes the direction just before the
  touch. If it finds no touch, the old rule stands.
- That the old rule was wrong, not the engine: the direction of the closest points can turn
  fast just before a touch. In my own casts, where a hull meets a needle
  (`onecast 0x7e57ca57 13 3970`), it is 21.1 degrees from the direction of the touch at 1e-5 of
  the motion before it, 19.6 degrees at 1e-6 and under 0.02 at 1e-8. For a round pair the test's
  own comment gives the size: next to an axis 0.2 mm away, some micrometres turn the line by a
  degree. The build's BLOCKED 2 was right. With the repair: 0 failures in 64 new seeds.
- **Can the search step over the touch?** INFERENCE, by arithmetic: only a touch that lasts less
  than 3e-8 of the motion, at most 3 micrometres of the way at 100 m. Two round shapes whose
  radii sum to R are in touch over a way of 2 sqrt(2 R d) when the graze is d deep. This part of
  the function is only used where the cores are more than 0.1 mm apart (`core.distance > 1.0e-4`),
  so the graze would have to be shallower than 1.1e-8 m.
  `judge` leaves out every cast that goes in by less than 2e-5 m. So no judged cast can be
  stepped over. If one were, the old rule would be used, which failed right engines and passed
  no wrong one.
- **Can it hide a wrong normal?** Three places, by reading:
  1. The oracle's normal depends on the engine's time only as the start of the search, and
     `judge` has refused a time that is late or too early before the normal is asked. A wrong
     time cannot pull the oracle's normal to the engine's.
  2. A pair is not compared where the oracle's normals from the two orders differ by more than
     0.05 degrees or the direction is not one direction. At least half of the hits must be
     compared; measured in a run with the fixed seeds and seed 7001: 81% to 100% for each two
     kinds (least: box and capsule, 945 of 1,164 hits; sphere and sphere, 1,210 of 1,210).
  3. For two polytopes (unchanged) no normal is asked if the engine's own normal has less than
     a tenth of the motion along it.
  What 2 and 3 leave out is held by `at_06_05_casts`, which asks of **every** hit that a plane
  square to the normal parts the shapes to 2e-5 m. A normal that passes there and is not compared
  here is another right one.
- Faults, each run alone in the clone on the six test files (`faults/i1*.txt`):

| Fault | Locked tests that fail | First message |
|---|---|---|
| the cast stops at its proof (D-060 undone) | `at_06_06_a_cast_with_the_shapes_swapped`; unit test `the_normal_parts_the_shapes_at_the_touch` | "(Sphere, Capsule), JustTouching, pair 26: not opposite normals, or not the oracle's" |
| the same, only where a shape is round | the same test | the same |
| the normal turned by 0.6 degrees | `at_06_05_casts`, `at_06_05_a_cast_of_no_length`, `at_06_06_a_cast_with_the_shapes_swapped`; 2 unit tests | "the normal does not part the shapes: 0.00004019338643024284" |
| the same, only where a shape is round | the same three | the same |
| a capsule without cylinder touches nothing | `at_06_01_a_capsule_with_no_cylinder_is_a_sphere`; 1 unit test | "the round one is first: the sphere ..." |

## 2. The engine against an oracle of my own (item 2)

The oracle is in `D:\dev\phase-06-evidence\gate-review\oracle` (a crate of its own; it calls the
four public functions and nothing else of the engine). It shares no code and no method with
`acceptance/tests/support/` or with `narrow/oracle.rs`:

- A shape is a core of corners (1 for a sphere, 2 for a capsule, 8 for a box, the corners of the
  asset for a hull) and a radius. The faces of a hull are found by trying every three corners.
- Distance of two cores that are apart: the least over every corner against every triangle and
  every edge against every edge, in `f64`. Depth of two cores that overlap: the least overlap
  over every face normal and every cross product of two edges.
- It proves itself (`gate_oracle selftest`): 20 answers known by hand; 420 hulls are closed
  surfaces; for 36,268 pairs that are apart the two closest points and the best two planes agree
  to 3.2e-8 of the size; for 1,236 pairs that overlap none of 3,000 directions each is less deep
  than the least.
- Contacts are judged by what must hold, not by a second clipping: every point on both surfaces,
  its two places opposite along the normal, the deepest point as deep as the pair, no two points
  with one ID, nothing beyond the margin, and for flush faces the rule of AT-06-02 with the
  shared polygon cut in `f64` and every four corners tried.
- A cast is judged by the gap along the motion, which is a convex function of the time: thirds
  find its least value, halves find the first touch.

Pairs are made hard on purpose: needles and plates (1 to 100 up to 1 to 1,000), nearly parallel
faces and edges (turned by 1e-9 to 1e-2 rad, or by nothing), equal shapes on each other and at
one place, sizes from 1 mm to 100 m against each other (hulls from 0.2 mm), corner on corner,
gaps of exactly 0, of +-1e-10 to 1e-6 m, at the margin +-1e-7 to 1e-3 m, and a quarter of them up
to 4,000 m from the origin. One pair in eight is plain.

### 2.1 Distance, depth, direction and contact points: 2,000,000 pairs

`gate_oracle static 0x6a7e0006 62500 10` and `gate_oracle static 0xd1ce5eed 62500 10`
(`static-1c.txt`, `static-2c.txt`; `static-2d.txt` is the second run again with longer lists
of cases, the same counts): 62,500 pairs for each of the 16 ordered pairs of kinds,
twice. Of each million: 125,008 plain, 125,008 needles, 125,008 plates, 125,008 nearly parallel,
124,992 equal shapes on each other, 218,736 of 1 mm against 100 m, 124,992 corner on corner,
31,248 at one place; about 168,000 apart, 532,000 within the margin, 300,000 overlapping; about
750,000 with both shapes in the sizes of the tests.

| What is checked | Run 1 | Run 2 |
|---|---|---|
| Distance or depth off by more than AT-06-01 allows (1e-4 + 2e-5 m + 4 `f32` steps far out) | 0 | 0 |
| Largest error, as a share of what is allowed: test sizes; other sizes | 0.0012; 0.012 | 0.0006; 0.754 |
| `Separated` / `Overlapping` against the truth | 0 | 0 |
| Closest points not on the shapes, or not the distance apart | 0 | 0 |
| No penetration where they overlap; a penetration where they are apart | 0; 0 | 0; 0 |
| The direction of the penetration is not a least one | 0 | 0 |
| Contact: points beyond the margin, or none inside it | 0 | 0 |
| Contact: a point off a surface, or its two places not opposite | 0 | 0 |
| Contact: a point deeper than the shapes are along the normal | 0 | 0 |
| Contact: two points with one ID | 0 | 0 |
| Flush faces judged by the rule of AT-06-02; least share of what it asks | 11,753; 1.0002 | 11,731; 1.0004 |
| No point as deep as the pair (beyond the engine's rule of 5% + 0.1 mm) | 0 | 0 |
| Refused; a search at its limit; `IterationLimit` | 0; 0; 0 | 0; 0; 0 |
| EPA fell back to the axes (counted in `fallback`, K30) | 18 | 22 |
| **Apart: the normal is more than 0.5 degrees from the direction of the closest points** | **2** | **4** |
| The same, more than 0.01 degrees | 2 | 4 |
| Apart: along the normal the two are nearer than their gap by more than 0.1% of the smaller shape | 35 | 54 |

- The 6 of the row in bold are M1. No pair lies between 0.01 and 0.5 degrees: a normal is right
  or it is degrees off. (Left out of these two rows: pairs whose gap is too small for my oracle's
  own direction to be that sure.)
- The last row holds the 6 and 83 others. In those of the 83 that I looked at, the direction is
  right to 8e-5 degrees or better and the engine's distance is the true one to 5 digits or more
  (`one 0xd1ce5eed 13 7589`). The cause is the size: a direction off by a millionth of a radian moves the far end of a face of 100 m by
  0.1 mm, and the small shape is 1 mm. A limit to write down (m1), not a fault. All 89 have sizes
  of 10,000 to 1 or more.

### 2.2 Casts: 560,000

`gate_oracle casts 0xca570006 20000 10` and `gate_oracle casts 0x7e57ca57 15000 10`
(`casts-1c.txt`, `casts-2c.txt`; `casts-1d.txt` and `casts-2d.txt` are the same runs again with
longer lists of cases, the same counts): 70,000 of each of eight sorts: plain; a 0.2 mm shape thrown
100 m; needles and plates; face on face; a graze; a motion that ends just before the touch;
overlapping at the start; 1 mm against 100 m. Most are aimed so that the farthest points of the
two meet. 400,320 hits, 125,767 misses, 33,708 too near a touch to judge.

| What is checked | Both runs |
|---|---|
| EARLY: a hit more than 1e-5 of the motion before the first touch | 0 (at most 6.2e-6 of the motion, 5.96e-6 m) |
| A hit, and they never touch; a miss, and they go deeper than 2e-5 m | 0; 0 |
| Overlapping at the start: not a hit at 0, or the normal is no way out | 0 |
| Refused; a normal not of length 1 or against the motion | 0; 0 |
| A round shape in the pair: normal more than 0.5 degrees from the one direction | 0 of 278,919 (at most 0.086 degrees) |
| `IterationLimit` | 205, **all in "0.2 mm thrown 100 m"** (0.29% of that sort); each counted in `LimitHits::cast`; none after the first touch |
| **LATE: a hit after the first touch** | **3** (8.2e-8 m, 1.5e-6 m and 2.5e-5 m deep at the time said) |
| **The normal does not part the shapes at the touch, by the rule of AT-06-05 (2e-5 m + 1e-6 of the sizes)** | **4**, all in "needles and plates"; **0 of 210,000** plain, face-on-face and grazing casts |
| **Along the normal they overlap by more than 0.1% of the smaller shape and 4e-6 of the larger** | **8**: 3 of the 4 above and 5 shapes of 0.1 to 1 mm |
| The same by more than 0.1% of the smaller shape, but under 4e-6 of the larger | 87: 70 in "0.2 mm thrown 100 m", 17 in "1 mm against 100 m" (the limit of m1, not a fault) |

The rows in bold are M1: 3 late and 9 wrong normals.

**Short ways, which no test and neither run above draws** (`short-casts.txt`, a program of its
own, the truth by hand): a shape of 2 cm to 0.5 m over a box of 5 m moves 0.01 mm to 1 cm down
at a slant. 200,000 casts, 129,090 judged: 0 false misses, 0 false hits, none late (5 by under
1e-15 m, the rounding of the check), none early by more than one `f32` step, 0 at the limit,
no normal more than 0.5 degrees off (the worst prints as 0.0000).

## 3. Seeds (item 3)

64 seeds that are in neither NOTES.md nor PLAN.md: 7001 to 7032; k x 0x9E3779B97F4A7C15 modulo
2^64 for k = 1 to 30; 2^64 - 2; 2^63. For each, release, the six files that draw their cases:

    PHYS_ACCEPT_SEED=<seed> cargo test -p phys_acceptance --release --locked --no-fail-fast
        --test p06_casts --test p06_limits --test p06_manifolds --test p06_pairs
        --test p06_queries --test p06_rebuild

**64 of 64 seeds: 19 tests each, 1,216 test runs, 0 failures** (`seeds-full.txt`; about 17 s a
seed). Each run takes the three fixed seeds and the new one. There is no failure to explain.
The build had 3 failures of `at_06_06_a_cast_with_the_shapes_swapped` in 57 seeds before the
repair; none is left.

## 4. Faults of my own (item 4)

18 faults, none from the lists of PLAN.md or of the build, each put alone into the real engine
in the clone by my script `faults.py` (it checks that the text to change is there exactly once,
runs, and restores the clone). For each: the six Phase 6 test files with the fixed seeds, the
unit tests of `phys_collision`, `phys_world` and `phys_math`, and a short run of my oracle
(100,000 pairs, 20,000 casts). Without a fault: 19 and 287 tests pass (`faults-run.txt`,
`faults/*.txt`).

| Fault | Locked tests | Unit tests of the build |
|---|---|---|
| o03 a face is preferred up to half the depth (5% is the rule) | **4 fail** | 3 fail |
| o04 a point cut by a side is named by one edge alone | **4 fail** | 3 fail |
| o05 every point of a contact is as deep as the deepest | **6 fail** | 5 fail |
| o07 a cast that begins overlapping has the normal (0, 0, 0) | **2 fail** | 1 fails |
| o10 a NaN in the third number of a motion is not seen | **1 fails** (`at_06_03_bad_numbers_are_refused`) | pass |
| o11 the cylinder of a capsule is 0.02% shorter | **8 fail** | 1 fails |
| o16 closing slower than a thousandth of the motion is a miss | **2 fail** | 1 fails |
| o17 a rotation is not divided by its length | **9 fail** | 24 fail |
| o19 an overlap by capsule or hull finds shapes up to 1 mm away | **1 fails** (`at_04_03_overlaps_of_capsules_and_hulls_equal_brute_force`) | 1 fails |
| o20 `rebuild_broadphase` does nothing | **1 fails** (`at_06_07_saved_around_a_rebuild`) | pass |
| o23 a contact whose search hit its limit is counted and not flagged | **1 fails** (`at_06_03_what_does_not_converge_says_so`) | pass |
| o06 the time of a hit is rounded to the nearest `f32`, not down | pass | 2 fail |
| o09 after a fall back of EPA only face normals are tried | pass | 1 fails |
| o22 the points of a contact are not sorted by ID | pass | 2 fail |
| o01 of equal farthest corners of a box or capsule the higher one | pass | pass |
| o08 a motion shorter than 1e-6 m is a miss | pass | pass |
| o15 of two equal axes the later one wins | pass | pass |
| o18 `debug_contacts` leaves out a contact whose search hit its limit | pass | pass |

11 of 18 fail a locked test. The seven that pass the locked tests pass them with four more seeds
too (7001, 7002, 7003, 11400714819323198485; `faults-run-seeds.txt`). **Each one that passes:**

- **o01** and **o15** pass everything. A game would not notice: of equal corners or equal axes
  any one is a right answer, and each rule is as repeatable as the other. But `MATH.md` 6.2
  ("ties go to the lowest vertex index") and 6.6 ("Ties between equal axes go to the lower feature
  index") are held by no test, and a replay recorded under one rule does not fit an engine with
  the other.
- **o08** passes everything. A game would not notice: a body that moves a micrometre in a tick
  is at rest, and AT-06-05 itself does not judge a touch nearer than 2e-5 m. The same fault with
  5 mm is caught (`at_06_03_what_does_not_converge_says_so`: "a touch at half the way, radius
  0.015625, way 0.001953125").
- **o18** passes everything. Today nobody would notice: in 2,000,000 hard pairs no contact was
  flagged. From Phase 8 on a dropped contact is a body that falls through. m3.
- **o06** passes the locked tests; my oracle calls 5,447 of 20,000 casts late. A game would not
  notice: half a step of an `f32`, 3 micrometres in 100 m.
- **o09** passes the locked tests and my oracle. A game would notice rarely: the fall back is
  taken 20 times in a million hard pairs, and then an edge contact would get a face normal.
- **o22** passes the locked tests and my oracle. A game would not notice in Phase 6. From Phase 8
  on the order of the points is the order of the solver's rows (INFERENCE), so it has to be one
  fixed rule by then.

My oracle's short run saw o03, o04, o05, o06, o07, o11 and o17, and not o09, o10, o16, o19, o20,
o22 and o23, which the tests caught: the two are not the same net. It saw the first fault of
item 1 too (D-060 undone: 2,120 of 20,000 casts with a normal more than 0.5 degrees off).

## 5. What Phase 8 will need (item 5)

`gate_oracle stability` (`stability.txt`, `stability-2.txt`): a box (1.0 x 0.6 x 0.8 m), a hull
(a prism of eight sides, 0.9 m wide) and a capsule (lying) on a floor box of 10 m, 1 mm deep in
it, 2,000 small steps of each motion; then the box and the hull on a shape equal to themselves.
`contact` with the margin 0.02 m at each step, compared with the step before. No solver.

On a floor (33 runs):

| Motion | Box | Hull | Capsule |
|---|---|---|---|
| At rest; with noise of 1e-6 and of 1e-4 (m and rad) in the pose; at depth 0 | 4 points, **0** changes | 4 points, **0** changes | 2 points, **0** changes |
| Slides 0.5 mm a step | 0 | 0 | 0 |
| Slides over the edge of the floor | IDs change in 3 steps of 1,999 (4 -> 3 points once) | 7 steps | 2 steps |
| Spins 0.05 degrees a step | 0 | 0 | 0 |
| Rocks +-0.5 degrees | 0 | 40 steps: one point of four moves to another corner each time the lean changes side | 0 |
| Rocks +-0.02 degrees | 0 | 0 | 0 |
| Tilts from 0 to 45 degrees over an edge | 1 step (4 -> 2 points when the far edge leaves the margin) | 4 steps | 1 step |
| Tilts over a corner | 3 steps (4 -> 2 -> 1) | 9 steps | 1 step |

In all 33 runs: **the normal never turned by more than 0.14 degrees between two steps and never
flipped; no point with the same ID jumped (beyond what the body moved); the depth of the deepest
point never jumped (at most 4.3e-5 m); no step had no point.**

On an equal shape (K29), 2,000 steps each. "Noise" is a new random pose in every step, that far
from the exact one (m and rad):

| Pose of the upper one | Box: steps in which IDs change | Hull: steps in which IDs change; a point at a new place |
|---|---|---|
| Exactly on it, no noise | 0 | 0; 0 |
| Exactly on it, noise 1e-8, 3e-8, 1e-7 | 0, 0, 0 | 0, 0, 0; 0 |
| Exactly on it, noise 3e-7 | 42 of 1,999 | 36; 20 |
| Exactly on it, noise 1e-6 | **1,766** (the places stay within 4.5e-6 m) | **1,746**; **929** |
| Exactly on it, noise 1e-4 | **1,697** (places within 0.33 mm) | **1,864**; **1,030** |
| Turned by 45 degrees about the vertical, noise 1e-6 | 0 | **1,745**; **931** (an eight-sided prism turned by 45 degrees lies on itself again) |
| Turned by 0.01, 0.5 or 10 degrees, noise 1e-6 or 1e-4 | 0 | 0; 0 |
| Shifted by 5 cm and 3 cm, noise 1e-4 | 0 | 0; 0 |
| Shifted by 1 mm, noise 1e-4 | 0 | **1,068**; **969** |
| Slides across it, 0.2 mm a step | 2 | 6; 3 |
| Spins on it, 0.05 degrees a step | 3 | 7; 5 |

**Said plainly, what could make a stack shake:**

1. **Equal shapes set exactly on each other, while the stack is still settling.** `MATH.md` 6.7
   makes a corner of A and a corner of B one place if they are within 1e-6 m, and that works: up
   to 1e-7 m of movement a tick no name changes. A stack that is not yet at rest moves more
   (1 mm/s is 1.7e-5 m a tick), and an `f32` position 10 m from the origin has steps of 1e-6 m.
   Then nine ticks of ten have other names though the points are where they were. A warm start
   by name alone would start from zero then. It needs both: the two nearer to exact alignment
   than they move in a tick. A box 1 mm beside the exact place keeps every name with noise of
   0.1 mm. My noise is a new random pose in each step, which is harder than a slow drift. For boxes the places stay (under 5 micrometres at
   noise 1e-6), so the rule that is already decided, "the nearest old point of that pair"
   (D-058, point 11), finds every point again. Phase 8 has to build that rule, not only the
   match by name that ARCHITECTURE.md describes (m1).
2. **A face with more than four corners on an equal face** (the prism). Which four of the eight
   corners stay is decided by the same noise, and in half of the ticks a point is at another
   corner, 0.3 m away. The nearest old point does not help there. Phase 8 needs a rule (keep
   last tick's four while they are still corners of the shared face; that needs the last contact
   as an input, which Phase 6 does not take), or it must show with a stack of prisms that the
   lost impulses do not matter.
3. Not a risk, measured: on a larger floor nothing changes at rest, with noise, while sliding,
   spinning or rocking by 0.02 degrees. Normals do not flip. Depths do not jump.
4. Small: at the edge of a floor, and when a tilt lifts a side out of the margin, the count goes
   4 -> 3 -> 2 once each; the points that stay keep their names.
5. From M1: a body under 1 mm at a corner of a body over 10 m can get a normal that is degrees
   off for a tick.

`FACE_LEAN` on a real stack was not tried by the build (K29) and not by me: it needs a solver.

## 6. Determinism and state (item 6)

- **Debug against release, run against run, the four functions** (`gate_oracle bits 0xb1750001
  20000`, built with `cargo build` and `cargo build --release`): 320,000 hard pairs and casts,
  every bit of every answer into one hash. Release twice and debug once: `3ecb0f9e7def152d`
  (`bits-release-1.txt`, `bits-release-2.txt`, `bits-debug.txt`).
- **Across systems:** CI of the lock commit compares the Phase 6 hash files of three systems in
  debug and release: identical (section 12). wasm32 is built, not run.
- **Save and restore around a rebuild, and tree order** (`worldcheck`, a program of its own on
  the project's `phys_world`; `world-1.txt`, `world-1-debug.txt`): a world of static, kinematic
  and dynamic bodies of all four kinds, 64 ticks. A: as it is. B: `rebuild_broadphase` in every
  tick. C: 60 saves and restores around ticks 9 to 11, 19 to 21, 29 to 31 and 40, restored 1 to
  12 ticks later, some with a rebuild before the restore. Compared in every tick: the state
  hash, every contact of `debug_contacts` (pairs, normals, points, IDs, places) and what 40
  volumes of all four kinds overlap.

| World | Contacts and points at tick 0 | B: ticks that differ | C: restores that differ |
|---|---|---|---|
| seed 1, 400 bodies | 1,356; 1,698 | 0 of 65 | 0 of 60 |
| seed 77, 1,000 bodies | 8,564; 11,324 | 0 of 65 | 0 of 60 |
| seed 123456789, 700 bodies | 4,343; 5,744 | 0 of 65 | 0 of 60 |

  The first world twice in release and once in debug: the same file, byte for byte. **Nothing I
  could measure depends on the order of the trees.** Fault o20 (no rebuild at all) is caught by
  the locked test `at_06_07_saved_around_a_rebuild`.
- A world of 1,500 bodies in the same room answered `CapacityExceeded { kind: Pairs, needed:
  79361 }`: my world was too dense for the room of 65,536 pairs. A named refusal, as it should be.

## 7. Limits (item 7)

- **Any `f32`** (`gate_oracle fuzz 0xf0220001 4000000` and `fuzz 0xddb175 6000000`,
  `fuzz.txt`): 10,000,000 inputs, all four functions on each. A quarter are shapes, poses,
  motions and margins of wholly random bits; a quarter have one number in six replaced by NaN,
  infinities, the largest, the smallest and denormal numbers; a quarter have one number in
  twenty of random bits; a quarter have frames whose public `f64` numbers were set by hand. **No
  panic. No call took memory from the heap** (a counting allocator around every call). No
  distance search went past 32 rounds and no cast past 20. Counted: 24,324,618 refusals in
  `bad_input`, 5,282 searches at the limit, 6,005 casts at the limit, 64,507 fall backs.
- With every pose given as `f32` through `Frame::new` (7,500,000 inputs): **no answer that is
  not a number**, no distance below zero, no normal that is not of length 1, no fraction outside
  0 to 1, never more than four points. With frames set by hand: m2.
- **Every search bounded?** Yes, by reading: the distance search counts to `GJK_MAX_ITER` 32;
  the expanding polytope to `EPA_MAX_ITER` 96 and to the room of its fixed arrays; the cast to
  `TOI_MAX_ITER` 20, and each of its rounds makes at most two searches; clipping and reduction
  walk fixed arrays.
- **Every limit counted?** The three limits and the refusals are. **The way out of M1 is an
  ending that is neither proven nor counted.** The world drops the counters (m3).

## 8. Sources (item 8)

- Each file of `narrow/` names its source: Catto, GDC 2010 (distance search); Gregorius, GDC 2013
  and 2015 (axes, faces); Sutherland and Hodgman 1974 (clipping); Ericson; Gottschalk; Shewchuk
  1997 (`exact.rs`); Catto 2013 for the cast (`MATH.md` 10.3 and 14); Box2D 2.4.1, MIT, for the
  tree, "no code was copied"; the documentation of Jolt's `EPAPenetrationDepth`, one sentence
  quoted, "no code was taken".
- I had four files fetched and compared them with the code here: Jolt's `EPAPenetrationDepth.h`
  and `EPAConvexHullBuilder.h` (branch master, MIT) and Box2D 2.4.1 `b2_distance.cpp` and
  `b2_time_of_impact.cpp` (MIT). **I found nothing copied.**
  - Jolt starts from the simplex of the distance search and pads it with fixed directions; keeps
    its triangles in a heap with a free list; has a loop that brings the origin inside; ends on
    `dist_sq - closest < closest * tolerance` or on "defects". `expand.rs` starts from a
    tetrahedron of its own on the widest axis, gives each face a signed offset so that the origin
    may be outside, finds the nearest face by walking a fixed array, ends on a depth measured on
    the two shapes, and checks it. No name of Jolt's is in `narrow/` (searched: island, horizon,
    heap, queue, defect, lambda, facing). One number is the same, 1e-10, with another meaning.
  - Box2D's distance ends on a repeated support point and keeps a cache; here it ends on a
    proof with a tolerance, with exact sign tests. Box2D's time of impact finds a root on a
    separating axis with secant and halving steps; here it is conservative advancement. The
    limit of 20 rounds is the same number.
- Limits of this check: the files came through a fetch tool that reports through a model, not
  byte for byte; Jolt's master at a commit I do not know. Van den Bergen 2001 was not opened
  (the file says UNVERIFIED itself). m6: Jolt's licence is not named beside the quote.

## 9. Speed (item 9)

`cargo run --release --locked -q -p phys_bench -- contacts --blocks <folder> --out <file>`,
three sittings (`speed-1.csv`, `speed-2.csv`, `speed-3.csv`), on this PC (Ryzen 5 5600X, one
thread), nothing else of mine running. The block files were written anew with
`tools/comparison/contacts/blocks.py` and are the same as the build's copies in
`tools/comparison/target/blocks`, byte for byte (16 of 16). Median of the three sittings, and in brackets the least time of all passes, as in
BENCHMARKS.md 13:

| Limit of D-061 (least time) | Measured now | BENCHMARKS.md 13 |
|---|---|---|
| mixed block, 10,628 pairs: 2.5 ms | **2.23 (2.18) ms** | 2.37 (2.21) |
| a pair of boxes that touch: 1.0 microseconds | **0.85 (0.83)** | 0.92 (0.83) |
| a pair of 64-corner hulls that touch: 7 microseconds | **5.40 (5.31)** | 5.65 (5.38) |

All three limits hold. The least times are within 2% of the build's, the medians 4% to 8% lower
(a quieter PC). The numbers of BENCHMARKS.md 13 are true. Section 12 of BENCHMARKS.md (steps
of 10,000 boxes) was NOT RUN by me.

## 10. Pictures and the window (item 10)

`target/release/sandbox_desktop.exe --picture <scene> <file> <ticks>`, files in `pictures/`:

| Scene | Ticks | What the picture shows |
|---|---|---|
| S8 Every pair | 150, 205, 300 | At 150 the shapes are still 10 cm apart: no dots, "contacts / points now 0 / 0", right. At 205 (1 cm before the touch) and at 300 (deepest): 10 contacts, 22 points = 1+1+1+1+4+2+4+2+2+4 as the text of the scene says; every dot on the surface of the grey shape, every line from the left shape to the right one; the same colours at 205 and 300 |
| S9 A box tilts | 150, 420 | On an edge: two dots, both lines upright. On a corner: one dot, upright, the colour of one of the two |
| S10 Far away | 150 | The two halves (at the origin and 3,990 m away) show the same 14 points at the same places in the same colours |
| S11 Hard shapes | 150 | Pair 1 of 6, two needles 5 mm apart: one dot where they cross, the line from one to the other and not along a needle |
| S12 Casts along an arrow | 150 | The pale copy stands at the thin wall, the normal points back along the arrow, "81 of 81 casts meet something", the white balls before the wall make a straight line without a gap |

**The window:** started once (`sandbox_desktop.exe`, title "Physics sandbox", 1440 x 860). It
opens (`pictures/window-start.png`). F8, F9, F10, F11 and F12 each opened S8, S9, S10, S11 and
S12 (`pictures/window-F8.png` to `window-F12.png`). I sent the keys to that window as key messages
from a script; I did not press them on a keyboard, and I saw still pictures, not motion.

## 11. Are the documents true? (item 11)

- `README.md`: every test it names for Phase 6 exists and passes. Not true any more, or not
  yet: m1.
- `MATH.md` 5, 6, 10, 14: the constants in the text are those in the code (`GJK_MAX_ITER` 32,
  `TOI_MAX_ITER` 20, `CAST_LEFT` 1e-5, margin 0.02, `GJK_REL_EPS` 1e-12, `EPA_MAX_ITER` 96,
  `FACE_SHARE` 0.05). 6.3 and 6.10: m1. The rule of 6.7 for equal boxes works as written, up to
  its 1e-6 m (section 5).
- `ARCHITECTURE.md`: a hull asset is 8,152 bytes (measured: `size_of::<HullAsset>()` is 8152).
  "No step calls" the four functions: true. Step table, row 2: m1.
- `FFI.md`: has no word on Phase 6 and needs none. Nothing of it crosses the C layer; a hull is
  still `Unsupported` there (`phys_ffi/src/exports.rs`).
- `STATUS.md`: K26 and K27 say what D-061 decided. K28 and K30: true (22 fall backs in a million
  hard pairs, all counted). K29: true and too mild (m1). Its head still described the build run;
  this run rewrote it.
- `BENCHMARKS.md` 13: true (section 9).
- **The slips in NOTES.md were harmless.** `round.rs.none` is in no commit and not in the work
  tree. The `sed -i` in `farthest.rs` and `hull.rs` left the line ends as those of the other
  files and nothing else changed; both files compile, are formatted, and their tests pass in the
  gate check. The ten refused commands wrote nothing: the work tree of the lock commit is clean
  and the lock code is the one of the order.
- Of the numbers of NOTES.md I measured: 107 tests pass; 397 workspace tests; no failure with
  other seeds after the repair; the three times; the size of the asset. The 12 Unity tests ran
  inside the gate check, which is GREEN; I did not count them.

## 12. Gate check, self-test, wasm32, CI (item 12)

`python tools/gate/gate.py check --phase 6 --type build`, alone, Unity closed, on the clean lock
commit:

```
  running format: cargo fmt --all --check
  running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
  running workspace-tests: cargo test --workspace --exclude phys_acceptance --locked --no-fail-fast
  running acceptance-debug: cargo test -p phys_acceptance --locked --no-fail-fast
  running acceptance-release: cargo test -p phys_acceptance --release --locked --no-fail-fast
  running unity-tests: python -P integrations/unity/run_tests.py
  running core-metadata: cargo metadata --format-version 1 --no-deps

VERDICT: GREEN
  [warn] 47 code markers to read (see the marker list)
Lock code: 74591cdeb2cd
```

- **The gate's self-test:** `python tools/gate/selftest.py`: `142/142 checks passed`.
- **wasm32:** `cargo build -p phys_wasm --target wasm32-unknown-unknown --locked` (the command
  of CI) finishes. But `phys_wasm` depends on no engine crate (STATUS.md says so already), so I
  also ran `cargo build -p phys_collision -p phys_world -p phys_math --target
  wasm32-unknown-unknown --locked`, debug and release: both compile. Nothing was run on wasm32.
- **CI on the lock commit `3dd3062`** (run 52377940427): all eight jobs succeeded.

| Job | Result |
|---|---|
| `checks` on ubuntu-latest, debug and release (each debug job also builds for wasm32 and uploads the hash files) | success, success |
| `checks` on windows-latest, debug and release | success, success |
| `checks` on macos-latest, debug and release | success, success. The debug job got no machine at first and was started again by the workflow's own rerun (run 52382107246) |
| every system got a machine | success |
| state hashes equal on every platform that ran | success: `OK, p06-hashes: 6 files, 193 lines each, identical line by line` (linux-x86_64, macos-aarch64, windows-x86_64, each debug and release); also p03: 661 lines, p04: 391, p05: 169; `NOT RUN wasm32, debug and release: built by the checks job, never run (no test runner in CI)` |

- The gate check at the end of this run and the CI of its last commit: section 16.

## 13. What I did not check

- Jolt and Box2D byte for byte (section 8). Van den Bergen 2001.
- wasm32 was built, never run. Linux and macOS only through CI.
- F8 to F12 on a real keyboard; the scenes in motion.
- The Unity tests by themselves; they ran inside the gate check.
- The oracles in `acceptance/tests/support/` beyond the two repairs. (Mine agrees with the engine,
  and the engine with them.)
- BENCHMARKS.md 12 and the cost of the rebuild in every tenth tick (D-056).
- `p06_alloc` and `p06_determinism` under my faults: my script runs the six files that draw
  cases. Both ran in the gate check.
- The right repair of M1: described by reading, not built. Its cost in time is not known.
- Anything with a solver. Section 5 is about names, places and normals only.
- Triangles: there are none yet. The thinnest shapes I had are hulls of 0.1 mm.
- The four functions from several threads at once. They are pure functions of their inputs, by
  reading.
- Whether every one of the 83 contacts and 87 casts of the limit in m1 has a right direction. I
  looked at the worst contacts of the lists. The casts are put there by the size of the overlap
  alone (under 4e-6 of the large shape), which a direction off by a few millionths of a radian
  explains; I did not look at each.

## 14. Slips of this run

1. One shell command named locked files (`wc -l` on files of `acceptance/tests`). It was not
   refused and wrote nothing, but the rule is that no shell command names a locked file. Since
   then they are read with the Read and Grep tools only.
2. One shell command had two `cd`: into the scratch clone for `git checkout -- crates` there,
   then into the project for a test. The guard refused it. Nothing was written; the checkout was
   aimed at the clone. Redone once the right way (one `cd`, `git -C` for the clone), and the run
   went on, as the rule for a refusal by one's own slip says.
3. **A wrong measure of my own, pushed in the second part of this file.** My oracle took the
   engine's `f32` normal as it is. Its length is 1 give or take 6e-8, and my check measured the
   centres with that length and the radii without. With a ball of 48 m that is over a micrometre,
   more than the 0.1% of a 1 mm shape that the check allowed. It also counted a right direction on a
   100 m shape as wrong. So "189 contacts and 149 casts" was too many. The measure now uses the
   unit normal, an angle to the true direction (with `atan2`, not `acos`), and a second limit
   by the size of the large shape. Both runs were done again; the numbers above are the new
   ones. The three late casts, the four casts of AT-06-05's own rule and the cases I had named
   by command were right before and are unchanged.
4. A first version of my own resting test called the engine wrong where a shape sunk 1 mm into
   a plate of 1 mm has its short way out through the other side. The engine was right; the test
   was repaired before any number of it was written here.
5. The fault runs of sections 1 and 4 were made before slip 3 was found. What they say of the
   tests is not touched by it. What they say of my oracle is used only as "saw it" or "did not
   see it", against the run without a fault under the same measure.
6. NOTES.md belongs to the build run and is not rewritten by a review. This file is the report
   of this run, and its slips are here.

My scratch files outside the project (the oracle, the scripts, the clone) were written and
edited with shell and Python. Project files only with the Edit and Write tools.

## 15. What I am least sure about

- **The rank of M1.** It is rare and outside what the tests cover. I rank it major because it is
  silent and because of what Phase 7 brings. You may rank it otherwise.
- That all six contacts of M1 are this way out. One was shown by a debug print; the other five
  have a distance that no proven end can have (0.3% to 2,180% too large), which is a sign and
  not a print.
- Whether the right repair of M1 costs time. I did not build it.
- How much a real stack moves from tick to tick while it settles: that decides how much of
  section 5, point 1, a game will see.

## 16. End of this run

`python tools/gate/gate.py check --phase 6 --type gate`, alone, Unity closed, on commit `729c2f0`
(engine code and tests as in the lock commit; this file was still being corrected in the work
tree while it ran, and nothing else):

```
  running format: cargo fmt --all --check
  running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
  running workspace-tests: cargo test --workspace --exclude phys_acceptance --locked --no-fail-fast
  running acceptance-debug: cargo test -p phys_acceptance --locked --no-fail-fast
  running acceptance-release: cargo test -p phys_acceptance --release --locked --no-fail-fast
  running unity-tests: python -P integrations/unity/run_tests.py
  running core-metadata: cargo metadata --format-version 1 --no-deps

VERDICT: GREEN
  [warn] 47 code markers to read (see the marker list)
Lock code: 74591cdeb2cd
```

- The check was not run again on the last commit, which differs from `729c2f0` in this file and
  in the head of `docs/STATUS.md` alone.
- CI of the last commit: reported to you in the closing message; it cannot be in the commit
  that it runs on.

## 17. Judgement of the build

For choosing who builds Phase 7.

- **Serious faults: one** (M1), in about 6,500 lines of `narrow/` (its unit tests included), and
  it needs shapes outside the tests to show. I found no fake geometry, no clamp, no hidden fall
  back and no touched test. Both tests that the build called wrong were wrong, and it stopped and said
  so instead of bending the engine or the test. It reported OVER BUDGET itself. Every number of
  its notes that I measured again is true.
- **The code is clear.** Each file says in its head what it does, where it comes from and how
  it ends. Names are plain, constants have a reason next to them, and the unit tests (287) hold
  things the locked tests do not (three of my faults were caught only by them). The cause of M1
  was quick to find because the endings of the search have names.
- **Where it was weaker.** The search got an ending without a proof under the name of the
  proven one: that is the one slip in the design, and every caller trusts the name. Its hard
  pairs stop where AT-06-01 stops, at 1,000 to 1 and at needles of 1 to 50, also in the unit test
  it wrote for D-060, so it never saw the stall. D-060 itself was right for its case (I measured
  the same turn of the direction just before a touch); it also takes the normal from the rounds
  with the smallest gaps, which is where the stall is (INFERENCE: all my cases have gaps under
  1 mm). And ten refused commands and two shell writes in one run are many, though all harmless.
- **What I would have done differently:** given the search three endings from the start (proven,
  limit, stalled), so that no caller can take an unproven direction for a proven one; run the
  build's own hard pairs to 100,000 to 1 and 1 to 1,000 before calling the limits known; carried
  the counters through the world; and written the tie rules of `MATH.md` 6.2 and 6.6 as two
  unit tests.
- **In short:** careful, honest work with one real hole. I would let the same builder go on, with
  the order to fix M1 first and to draw its hard cases wider than the tests do.
````

## 7. Command output (excerpts; full logs are in this phase's logs folder)

### format (exit 0)

```
(no output)
```

### clippy (exit 0)

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.00s
```

### workspace-tests (exit 0)

```

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

all doctests ran in 0.79s; merged doctests compilation took 0.65s
   Doc-tests phys_dynamics

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_ffi

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_math

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_toolkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_wasm

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests phys_world

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### acceptance-debug (exit 0)

```
test at_06_02_four_points_cannot_cover_every_polygon ... ok
test at_06_02_ids_come_back_after_a_small_move ... ok
test at_06_02_leaning_faces_keep_their_corners ... ok
test at_06_02_the_points_cover_the_contact ... ok
test at_06_02_an_id_that_comes_back_is_the_same_point ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 47.72s

     Running tests\p06_pairs.rs (target\debug\build\phys_acceptance/efc689236135fbdb\out\p06_pairs-efc689236135fbdb.exe)

running 6 tests
test at_06_01_a_capsule_with_no_cylinder_is_a_sphere ... ok
test at_06_01_the_oracles_know_the_exact_answers ... ok
test at_06_06_ids_name_the_same_places_in_both_orders ... ok
test at_06_01_every_pair_against_the_oracle ... ok
test at_06_06_swapped_and_moved_together ... ok
test at_06_04_far_from_the_origin ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.01s

     Running tests\p06_queries.rs (target\debug\build\phys_acceptance/27e270bf0c7f41f7\out\p06_queries-27e270bf0c7f41f7.exe)

running 1 test
test at_04_03_overlaps_of_capsules_and_hulls_equal_brute_force ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.59s

     Running tests\p06_rebuild.rs (target\debug\build\phys_acceptance/1e465fd573116be2\out\p06_rebuild-1e465fd573116be2.exe)

running 1 test
test at_06_07_saved_around_a_rebuild ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.28s

   Doc-tests phys_acceptance

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### acceptance-release (exit 0)

```
test at_06_02_four_points_cannot_cover_every_polygon ... ok
test at_06_02_leaning_faces_keep_their_corners ... ok
test at_06_02_ids_come_back_after_a_small_move ... ok
test at_06_02_the_points_cover_the_contact ... ok
test at_06_02_an_id_that_comes_back_is_the_same_point ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.58s

     Running tests\p06_pairs.rs (target\release\build\phys_acceptance/2823dc6cd902978a\out\p06_pairs-2823dc6cd902978a.exe)

running 6 tests
test at_06_01_the_oracles_know_the_exact_answers ... ok
test at_06_01_a_capsule_with_no_cylinder_is_a_sphere ... ok
test at_06_01_every_pair_against_the_oracle ... ok
test at_06_06_ids_name_the_same_places_in_both_orders ... ok
test at_06_06_swapped_and_moved_together ... ok
test at_06_04_far_from_the_origin ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.34s

     Running tests\p06_queries.rs (target\release\build\phys_acceptance/3b1c451d17bfb215\out\p06_queries-3b1c451d17bfb215.exe)

running 1 test
test at_04_03_overlaps_of_capsules_and_hulls_equal_brute_force ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.61s

     Running tests\p06_rebuild.rs (target\release\build\phys_acceptance/aadff4a4b9657a30\out\p06_rebuild-aadff4a4b9657a30.exe)

running 1 test
test at_06_07_saved_around_a_rebuild ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s

   Doc-tests phys_acceptance

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### unity-tests (exit 0)

```
editor: C:\Program Files\Unity\Hub\Editor\6000.3.9f1\Editor\Unity.exe
$ cargo build --release --locked -p phys_ffi
    Finished `release` profile [optimized] target(s) in 0.12s
$ C:\Program Files\Unity\Hub\Editor\6000.3.9f1\Editor\Unity.exe -batchmode -nographics -projectPath D:\dev\physics-engine\integrations\unity\TestProject -runTests -testPlatform EditMode -testResults D:\dev\physics-engine\target\unity\EditMode.xml -logFile D:\dev\physics-engine\target\unity\EditMode.log
EditMode: Unity's exit code is 0; the log is D:\dev\physics-engine\target\unity\EditMode.log
test EditMode::FloatEnvironmentTests::AT_05_03_TenThousandStepsOnEachKindOfUnityThread ... ok
test EditMode::LayoutTests::AT_05_02_TheVersionAndTheLayoutOfEveryStruct ... ok
test EditMode::PanicAndHandleTests::AT_05_02_AForcedPanicIsAnErrorAndTheEditorGoesOn ... ok
test EditMode::PanicAndHandleTests::AT_05_02_BadHandlesAreRefused ... ok
test EditMode::PanicAndHandleTests::AT_05_02_HandlesOfADestroyedWorldAreRefusedInItsPlace ... ok
test EditMode::ScriptReloadTests::AT_05_02_AScriptReloadFreesEveryWorldAndTheSceneGoesOn ... ok
test EditMode::ScriptReloadTests::AT_05_02_AScriptReloadFreesTheWorldsOfComponentsThatAreOff ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
$ C:\Program Files\Unity\Hub\Editor\6000.3.9f1\Editor\Unity.exe -batchmode -nographics -projectPath D:\dev\physics-engine\integrations\unity\TestProject -runTests -testPlatform PlayMode -testResults D:\dev\physics-engine\target\unity\PlayMode.xml -logFile D:\dev\physics-engine\target\unity\PlayMode.log
PlayMode: Unity's exit code is 0; the log is D:\dev\physics-engine\target\unity\PlayMode.log
test PlayMode::NeverActiveTests::AT_05_02_AWorldComponentThatWasNeverActiveGivesNoWorld ... ok
test PlayMode::PushedSceneTests::AT_05_01_ATickThatIsNotUnitysIsRefused ... ok
test PlayMode::PushedSceneTests::AT_05_01_ThePushedSceneMovesAsTheLibrarySays ... ok
test PlayMode::TiltedSpinTests::AT_05_01_ASceneOfTiltedSpinsFollowsUnitysOwnMaths ... ok
test PlayMode::TiltedSpinTests::AT_05_04_TheMassOfTheComponentIsTheMassOfTheBody ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
UNITY TESTS: PASSED
```

## 8. Agent notes (CLAIMS, not checked by the script)

```markdown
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
```

## 9. My observations (fill in before uploading)

- Scenes I opened:
- What looked or felt wrong:
- Can I explain this phase's main idea in my own words?:
