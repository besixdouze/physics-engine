# P02 run 01: DOCS report

Sections 1 to 7 are written by gate.py. Section 8 is Claude Code's own account: claims, not evidence. Section 9 is yours.

## 1. Verdict

**GREEN**

GREEN means the automatic checks passed. It does not mean the phase passed.

Failures:
- none

Needs approval:
- none

Warnings:
- none

## 2. Identity

- Time: 2026-12-09T14:28:45-04:00
- System: Windows-11-10.0.26300-SP0
- Tools: rustc 1.100.1 (20ddd0171 2026-11-25); cargo 1.100.1 (3acc79c0c 2026-11-05); Python 3.15.2
- Commit: 7316e64d6fbe81b150f40fe4d5c2815c6d99055a (branch main)
- Compared against: phase-01-approved
- **Lock code: 42a011a2a90b** (must equal the code you wrote down)
- Code saved by the outside copy: 42a011a2a90b (matches)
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

## Phase 2 — Scaffold and proof that the guardrails work
Goal: an empty project where cheating is already visible.
- [G2.1] The layout matches BRIEF section 12. Empty crates do not pretend to work. Format, lint and tests pass.
- [G2.2] `python tools/gate/selftest.py` passes completely on my machine.
- [G2.3] Inside Claude Code, an attempted edit of a locked file is really blocked by the guard.
- [G2.4] Each core crate has the required clippy.toml and forbids unsafe code; a HashMap added in a throwaway copy fails lint.
- [G2.5] CI runs format, lint and tests on Windows, Linux and macOS and builds wasm32, or says what is unavailable.
- [G2.6] `acceptance/Cargo.toml` already lists every core crate and phys_ffi as dev-dependencies.
- [G2.7] In `tools/comparison`, run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt. Record pass or fail with numbers in DECISIONS.md. A pass by an outside engine removes that differentiator.
```

## 4. Automatic checks

| Command | Exit | Seconds | Passed | Failed | Ignored | Filtered |
|---|---|---|---|---|---|---|
| `cargo fmt --all --check` | 0 | 0.3 | - | - | - | - |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | 1.5 | - | - | - | - |
| `cargo test --workspace --locked --no-fail-fast` | 0 | 1.1 | 0 | 0 | 0 | 0 |

- Locked acceptance tests: 0
- New acceptance tests not yet locked: none
- Locked files modified: none
- Locked files deleted: none
- New protected files: none
- Forbidden crates: none
- Core crate rule problems: none

Code markers (a text scan: it can miss things and can flag harmless lines):

```
none
```

## 5. What changed

Uncommitted:
```
(clean)
```

Diff summary against the comparison point:
```
 .github/workflows/ci.yml                      |   73 +
 CLAUDE.md                                     |    1 -
 Cargo.lock                                    |  476 ++
 Cargo.toml                                    |   28 +
 LICENSE-APACHE                                |  201 +
 LICENSE-MIT                                   |   25 +
 README.md                                     |    3 +-
 acceptance/Cargo.toml                         |   27 +
 acceptance/src/lib.rs                         |    6 +
 crates/phys_collision/Cargo.toml              |   19 +
 crates/phys_collision/clippy.toml             |   91 +
 crates/phys_collision/src/lib.rs              |   11 +
 crates/phys_dynamics/Cargo.toml               |   19 +
 crates/phys_dynamics/clippy.toml              |   91 +
 crates/phys_dynamics/src/lib.rs               |   11 +
 crates/phys_ffi/Cargo.toml                    |   16 +
 crates/phys_ffi/src/lib.rs                    |    8 +
 crates/phys_math/Cargo.toml                   |   18 +
 crates/phys_math/clippy.toml                  |   91 +
 crates/phys_math/src/lib.rs                   |   11 +
 crates/phys_toolkit/Cargo.toml                |   19 +
 crates/phys_toolkit/clippy.toml               |   91 +
 crates/phys_toolkit/src/lib.rs                |   14 +
 crates/phys_wasm/Cargo.toml                   |   16 +
 crates/phys_wasm/src/lib.rs                   |    8 +
 crates/phys_world/Cargo.toml                  |   19 +
 crates/phys_world/clippy.toml                 |   91 +
 crates/phys_world/src/lib.rs                  |   11 +
 docs/DECISIONS.md                             |  849 +++
 docs/STATUS.md                                |  552 +-
 docs/phases/phase-01/P01-run-01-DIFF.md       | 8163 +++++++++++++++++++++
 docs/phases/phase-01/P01-run-01-REPORT.md     |  618 ++
 docs/phases/phase-01/P01-run-01-evidence.json |   19 +
 docs/phases/phase-02/G2.7-RESULTS.md          | 3152 ++++++++
 docs/phases/phase-02/NOTES.md                 |  653 ++
 docs/phases/phase-02/P02-fix.patch            |  540 ++
 docs/phases/phase-02/P02-gate-REVIEW.md       |  376 +
 docs/phases/phase-02/P02-guard.patch          | 1028 +++
 docs/phases/phase-02/P02-locked-files.patch   |  139 +
 docs/phases/phase-02/guard-tests/cases.py     |  287 +
 docs/phases/phase-02/guard-tests/fuzz.py      |   29 +
 docs/phases/phase-02/guard-tests/replay.py    |   28 +
 docs/phases/phase-02/guard-tests/run_cases.py |  182 +
 docs/research/BRIEF_CHANGES.md                |  101 +-
 docs/spec/ACCEPTANCE.md                       |    1 +
 rust-toolchain.toml                           |    9 +
 tools/comparison/README.md                    |   81 +
 tools/comparison/box3d/CMakeLists.txt         |   24 +
 tools/comparison/box3d/main.c                 |  509 ++
 tools/comparison/build_cpp.bat                |   35 +
 tools/comparison/jolt/CMakeLists.txt          |   32 +
 tools/comparison/jolt/main.cpp                |  542 ++
 tools/comparison/kt/driver.py                 |  473 ++
 tools/comparison/kt/extra.py                  |   72 +
 tools/comparison/kt/judge.py                  |  362 +
 tools/comparison/kt/run.py                    |  219 +
 tools/comparison/kt/summary.py                |  167 +
 tools/comparison/rapier/Cargo.lock            |  551 ++
 tools/comparison/rapier/Cargo.toml            |   21 +
 tools/comparison/rapier/src/main.rs           |  417 ++
 tools/comparison/results/box3d.json           | 5053 +++++++++++++
 tools/comparison/results/box3d.txt            |  613 ++
 tools/comparison/results/jolt.json            | 5095 +++++++++++++
 tools/comparison/results/jolt.txt             |  610 ++
 tools/comparison/results/rapier-extra.json    |  270 +
 tools/comparison/results/rapier-extra.txt     |   21 +
 tools/comparison/results/rapier.json          | 9687 +++++++++++++++++++++++++
 tools/comparison/results/rapier.txt           | 1094 +++
 tools/gate/core-clippy.toml                   |   15 +
 tools/gate/gate.json                          |    5 +
 tools/gate/gate.py                            |  112 +-
 tools/gate/protected.lock.json                |   25 +-
 tools/gate/selftest.py                        |  175 +-
 tools/guard/protect_files.py                  |  714 +-
 74 files changed, 45040 insertions(+), 175 deletions(-)
```

## 6. Full text of new or changed acceptance tests and specs

None.

## 7. Command output (excerpts; full logs are in this phase's logs folder)

### format (exit 0)

```
(no output)
```

### clippy (exit 0)

```
    Checking phys_toolkit v0.0.0 (D:\dev\physics-engine\crates\phys_toolkit)
    Checking phys_collision v0.0.0 (D:\dev\physics-engine\crates\phys_collision)
    Checking phys_world v0.0.0 (D:\dev\physics-engine\crates\phys_world)
    Checking phys_math v0.0.0 (D:\dev\physics-engine\crates\phys_math)
    Checking phys_dynamics v0.0.0 (D:\dev\physics-engine\crates\phys_dynamics)
    Checking phys_acceptance v0.0.0 (D:\dev\physics-engine\acceptance)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.32s
```

### workspace-tests (exit 0)

```
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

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

## 8. Agent notes (CLAIMS, not checked by the script)

````markdown
# Phase 02 notes (written by Claude Code; rewritten every run)

- Run type: **fix**, on the gate review `docs/phases/phase-02/P02-gate-REVIEW.md`
  (findings F1 to F4), on the user's order of 2026-12-08. The order adds two things that
  are not review findings: the gate marker for `cfg(not(test))` (question 5a of the
  wrap-up run) and the record that G2.5 is MET. The run was made on 2026-12-09.
- Model and effort (as far as I know them): Claude Fable 5.2 (`claude-fable-5-2`). The
  effort setting is not shown to me. No sub-agent was used. The session's context was
  summarised once in the middle of the run; the work went on from the summary and from
  the files.
- The order's lock code, 9c3e12b8346d, is the code the gate check prints.
- Earlier reports: the wrap-up run is `git show 962fa63:docs/phases/phase-02/NOTES.md`;
  part B is `git show edbe620:docs/phases/phase-02/NOTES.md`; part A is
  `git show e8c040c:docs/phases/phase-02/NOTES.md`.

## Result in three lines

1. **F1, F2, F3 and the `cfg(not(test))` marker are written as one patch for five locked
   files: `docs/phases/phase-02/P02-fix.patch`. It is NOT APPLIED.** It was tested in
   clones outside the project. Until you apply it and lock, the gate has its old rules.
2. **F4 is fixed directly** (`tools/comparison/kt/judge.py`): the three engines were run
   again and their result files are byte for byte the same. **G2.5 is recorded as MET**
   (D-032): CI run 48210162422 passed on Windows, Linux and macOS.
3. **The project's gate check is GREEN** (lock code 9c3e12b8346d); no locked file was
   written. **Not shown: a GREEN check of the patched project.** A lock is yours alone,
   and you chose no lock in the clone. The guard refused four of my commands; none was
   aimed at a locked file, and three were my own mistake (see BLOCKED).

## Gate criteria and evidence

What this run ran again is said in each row. "Evidence n" is a section below.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G2.1 layout; empty crates honest; format, lint and tests pass | Evidence 10: the gate check runs `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked --no-fail-fast`: no RED. The crates were not changed by this run | **MET** (the release tests and the layout were not run again; CI ran them on commit 802351c, Evidence 1) |
| G2.2 `python tools/gate/selftest.py` passes completely | Evidence 10: 81/81 at HEAD on this PC. CI: the step "Gate self-test" passed on all three systems. With the patch: 113/113 in a clone (Evidence 3) | **MET** |
| G2.3 an attempted edit of a locked file is really blocked | Not tried again: your order forbids any write to a locked file. The hook acted live four times in this run, on commands that named no locked file of the project (BLOCKED) | **MET** on the record of part A and the wrap-up run |
| G2.4 clippy.toml in each core crate, `forbid(unsafe_code)`, a HashMap fails lint | Unchanged at HEAD (the gate check compares the five copies and looks for the attribute: no RED). **The gaps beyond the wording, F1 and F2, are closed by the patch, which is not applied** | **MET** as worded. F1 and F2 are open in the gate until you apply and lock |
| G2.5 CI runs format, lint and tests on Windows, Linux and macOS and builds wasm32 | Evidence 1: `gh run view 48210162422`: conclusion success; three jobs; Format, Lint, Tests (debug), Tests (release), Build for wasm32 and Gate self-test all success | **MET** (your statement, read back in the run; D-032, point 6). It replaces the waiver of D-031 |
| G2.6 acceptance dev-dependencies | not run again; `acceptance/Cargo.toml` is locked and the lock check is GREEN | **MET** on the record |
| G2.7 kill tests run and recorded with numbers | Evidence 8: both kill tests run a fourth time on Box3D, Rapier and Jolt with the fixed judge; the three `.json` files are byte for byte the same | **MET**. What F3 found is now written down (`G2.7-RESULTS.md` section 8, item 7; D-032) |
| E1 report from your copy of the gate has no RED | yours | My `check --type fix`: **GREEN** (Evidence 10). **After you apply the patch, your outside copy must be the patched script**, or it is RED |
| E2 earlier tests pass in debug and release | the gate check (debug); CI (debug and release, three systems) | MET: there are no tests |
| E3 every criterion maps to a test, command or section | this table | MET |
| E4 to E7 | from Phase 3; no hot path | not applicable |
| E8 known limits written down; README matches | "Known limits"; D-032. README.md unchanged: what exists did not change | MET |
| E9 gate review by another model says PASS | `P02-gate-REVIEW.md`: PASS, of commit 962fa63 | The review did not see this run or the patch (question Q5) |
| E11 | yours | not yet |

## Review findings handled (fix runs only)

"Reproduced first" means: shown failing on the unchanged gate or judge before the fix.

| Finding | What was done | Evidence |
|---|---|---|
| **F1 (major).** A randomly ordered hash map passes Clippy and the gate if it does not come from `std::collections` | **In the patch, not applied.** (a) A new gate rule: every dependency of a core crate must be another core crate of the workspace, read from `cargo metadata`; anything else is RED. (b) Seven new banned types in the lint list. Reproduced first: the review's probe D passes Clippy and the unpatched gate (GREEN), and the key order differs in three runs. With the patch: Clippy exit code 101 naming both types, and the gate adds "dependency 'hashbrown' is not a core crate". The project as it is still passes both | Evidence 2, 3, 4, 5 |
| **F2.** The gate finds `#![forbid(unsafe_code)]` as text anywhere | **In the patch, not applied.** The gate reads the crate attributes at the top of `src/lib.rs` and checks that the library is built from that file. Reproduced first: the review's string-constant trick with an `unsafe` block is GREEN on the unpatched gate. With the patch the gate adds "src/lib.rs must have #![forbid(unsafe_code)] as a crate attribute at its top" | Evidence 3, 4, 6 |
| **F3.** The KT-3 harnesses disable sleeping, the text does not ask for it, and `G2.7-RESULTS.md` does not say so | The line for KT-3 is **in the patch, not applied** (block 1; BC-39). Done directly: the record in D-032 (results already seen; harnesses already ran this way; the review measured Box3D and Rapier unchanged with sleeping on; Jolt not measured), item 7 of `G2.7-RESULTS.md` section 8, and the wrong comment in `rapier/src/main.rs` | D-032, point 3; BC-39; the two files |
| **F4.** KT-2 rule 4 does not check the reference run for NaN | **Fixed directly.** `kt2_rule` reads the reference's centres and every other value of both reference runs. Reproduced first: a new negative check with one NaN in the reference; the unfixed rule accepted the run (39 of 40, exit code 1). Fixed: 40 of 40. Box3D, Rapier and Jolt run again: the three `.json` files have the same sha256 as before | Evidence 8 |
| **5a of the wrap-up run** (ordered; not a review finding): the gate itself should see `cfg(not(test))` | **In the patch, not applied.** A FAIL marker in `gate.json`. Reproduced first: with the lint line of D-030 taken out of a manifest, a function under `#[cfg(not(test))]` is GREEN on the unpatched gate. With the patch the gate adds "1 forbidden code markers" | Evidence 3, 7 |
| **G2.5** (ordered; not a review finding) | Recorded as MET in D-032 (point 6), here and in STATUS.md, in place of the waiver. Read back with `gh` | Evidence 1 |

I disagree with no finding.

## Deviations from the spec or plan

1. **"Gate check GREEN after a lock there" was not shown.** The order asks for a lock in
   the clone. The guard refuses the gate's lock command in every folder, and a lock is
   yours alone. I asked; you chose **"No lock in the clone"**. Shown in its place: the
   patched gate's check in the patched clone is RED with two lines only, the script and
   exactly the ten changed locked files (Evidence 4), and the CHANGED list and the lock
   code worked out with the gate's own formula (Evidence 9).
2. **F1 (a) refuses more than the order names.** The order says `[dependencies]`. The rule
   also refuses build-dependencies and dev-dependencies that are not core crates. D-016
   says "No third-party crates in the five core crates" and keeps proptest and the other
   tools "outside the core crates". I first built the dev case as a warning and changed
   it in the run. Question Q1.
3. **F2 has one check the order does not name:** the core crate's library must be built
   from `src/lib.rs`. Without it a `[lib] path` line in a manifest moves the crate root
   away from the file the gate reads.
4. **The marker's pattern is wider than the example in D-030.** It matches the word `test`
   inside `not(` before the first closing bracket. I widened it after a measurement: the
   Clippy lint of D-030 does not see `#[cfg(not(any(test, debug_assertions)))]`
   (Evidence 7). Question Q3.
5. **The self-test grows by 32 checks** (81 to 113). The order allows "selftest additions
   if needed". Four of them came from your answer to the second refusal ("Add the cases
   to the selftest").
6. **All three engines were run again for F4,** not Box3D alone as the order says. The
   judge is one file for all engines; the other two `.txt` files would still say "39 of
   39 negative checks". Box3D's numbers are shown first.
7. **`git apply --check` ran on a copy of the patch file** in the scratch folder, with the
   same sha256 as `docs/phases/phase-02/P02-fix.patch`, so that no `git apply` command
   names a path of the project.
8. **The patch changed three times during the run** (the dev-dependency rule; four more
   attribute cases; the wider marker). Every output below is from the final files, in a
   fresh clone named `final2`.
9. **Older entries got dated additions,** not rewrites: D-028, D-030 and D-031. New:
   D-032 and BC-39 (`docs/research/BRIEF_CHANGES.md`).

## BLOCKED

**None is open.** The guard refused four commands. Each time nothing ran, the run stopped,
this file got the record, and you were asked. No locked file of the project was the
target of any of them.

| # | The command | The guard's words | Cause | Your answer |
|---|---|---|---|---|
| 1 | In the scratch folder: a clone made, then `cd` into it and the clone's self-test | "the command names tools/gate/selftest.py, a protected file, and 'python' is not one of the commands the guard knows to be read-only" | Two `cd` in one command. The guard then cannot know the folder and takes the name as the project's file. My reading of the guard's code | "Go on, one cd per command"; stop and ask at any further refusal |
| 2 | In the clone, one `cd`: a Python test given inline, with the Rust text `/* /* */ #![forbid(unsafe_code)] */` among its inputs | "the command names /*, a protected file" | The comment sign `/*` in the command's text was read as a file pattern (my reading) | "Add the cases to the selftest". Done: they are checks of the patch's self-test |
| 3 | A draft patch joined in the scratch folder, then `cd` into a clone and `git apply` | "'git apply' can rewrite working files, and the text does not show that no locked file is among them" | **My mistake:** two `cd` again | "Retry with one cd". `git apply` then ran in the clone without a refusal |
| 4 | In a clone: two probes with the gate check, and at the end `cd ..` and the lock-code script | "the command names tools/gate/gate.py, a protected file" | **My mistake, the same one** | "Retry; same cause needs no asking". No further refusal came |

The lock in the clone (Deviation 1) was a question before any attempt: I did not try the
command, and I did not put it into a script file, which the guard does not read.

## Known limits

1. **The patch is not applied.** F1, F2 and the marker are open in the gate until you
   apply it, copy the lint list, replace your outside copy of the gate script and lock.
2. **Nobody has seen a GREEN check of the patched project.** Step 7 of the patch is the
   first time. What was seen: nothing but the lock lines is RED (Evidence 4).
3. **The lock code 42a011a2a90b is worked out, not printed by a lock** (Evidence 9). My
   script repeats the gate's formula; it gives 9c3e12b8346d for the project as it is.
4. **The forbid check is strict.** It refuses four shapes that Rust accepts: the attribute
   below a block comment, below an attribute with a string in it, below a first line that
   starts with `#!`, and in one list with another lint. The gate cannot see unsafe code
   that comes in through `include!()` or another crate's macro; `forbid` is the
   compiler's rule, and the gate checks only that it is switched on.
5. **The marker misses** `test` after an inner closing bracket
   (`not(any(all(a, b), test))`), a cfg alias or feature that stands for "not test", and
   a form split over two lines. It also matches a comment or a string.
6. **New, measured: the Clippy lint `cfg_not_test` does not see
   `#[cfg(not(any(test, ...)))]`** (D-030 has the addition). Until the patch is locked,
   nothing sees that form.
7. **The lint list bans types by name.** A map type of another crate is not on it; rule
   F1 (a) is what keeps such a crate out. Clippy gives no warning for the three
   `hashbrown` entries although no core crate depends on hashbrown. I did not find out
   why (my guess, UNVERIFIED: `std` carries its own hashbrown).
8. **The order among the core crates is still not checked** (`ARCHITECTURE.md` section 1).
9. **The patched gate and self-test ran on Windows only.** The new rule compares folder
   paths from cargo with the gate's own; on Linux and macOS that is INFERENCE until CI
   runs the patched self-test, and the self-test imitates cargo. The real
   `cargo metadata` was read on this PC only.
10. **F3: Jolt was not run with sleeping on,** by the review or by me. "Verdicts
    unchanged" is measured for Box3D and Rapier.
11. **The guard stops harmless commands.** Four in this run. A command with two `cd`, or
    with `/*` in its text, is refused whatever it does.
12. Seen and left alone: `cargo fmt --check` inside `tools/comparison/rapier` reports
    differences in lines this run did not touch. That harness is outside the workspace
    and outside the gate.
13. From the earlier runs, unchanged: no guard that reads command text can catch every
    write, and the lock check is the backstop (D-029); the G2.7 results belong to these
    versions, this grid and this harness; this engine's "expected result" is a model.

## Benchmarks

NOT RUN. There is no code of this engine to measure.

## Scenes to open

None. There is no viewer and no physics.

## What I am least sure about

1. **That you want dev-dependencies RED.** It is my reading of D-016. If Phase 3 wants
   proptest inside a core crate for unit tests, the gate will be RED until you decide.
2. **The strict attribute reader.** It cannot be fooled by text, and it will refuse a
   `lib.rs` that starts with a block comment or `#![doc = "..."]`. I chose a false RED
   over a false GREEN.
3. **False REDs of the new marker.** A comment such as "not (in this test)" matches. No
   file of today does.
4. **Paths on Linux and macOS** (Known limit 9).
5. **Whether the review's PASS covers the patch.** The reviewer did not see it. It changes
   the gate script, and only I have read it (question Q5).

## Questions for the user

- **Q1.** Dependencies of a core crate: build- and dev-dependencies are RED too, by
  D-016. Agreed? If dev-dependencies should pass or only warn, it is one condition in
  `core_dependencies`, before you lock.
- **Q2.** The forbid check refuses the four shapes of Known limit 4. Accepted?
- **Q3.** The marker's pattern, `\bnot\s*\([^)]*\btest\b`: accepted, with its misses and
  its matches in comments?
- **Q4.** The words in brackets on the new line of KT-3, "(added after the G2.7 runs,
  which ran this way; D-032)": keep them? Your order asks for one line and names no
  wording.
- **Q5.** Do you want another model to read `P02-fix.patch` before you lock it? The gate
  review is of commit 962fa63 and did not see it.
- **Q6.** A rule for STATUS.md, which I have added: every shell command starts with at
  most one `cd`. Three of the four refusals were this.
- **Still open from the wrap-up run** (your order did not answer them): N1 ("the minimum
  to reach": G0 or Box3D's best), N2 (when the 20-cube investigation runs), N3 (the name
  in the appendix of `LICENSE-APACHE`), N4 (the number D-031), and the five developer
  questions at the end of `DECISIONS.md`. The wrap-up's question about the lock code is
  answered: your order names 9c3e12b8346d.

## What you do next

The steps are at the top of `docs/phases/phase-02/P02-fix.patch`. In short:

1. `git apply --check docs/phases/phase-02/P02-fix.patch`, then `git apply` it.
2. Copy the lint list to the five crates (the one-line command in the patch).
3. `python tools/gate/selftest.py`: it must end with "113/113 checks passed".
4. **Put the patched `tools/gate/gate.py` in the place of your outside copy of the gate
   script.** The patch changes the gate itself.
5. Lock. Ten CHANGED lines, "Locked 21 files and 0 acceptance tests", and the code
   42a011a2a90b if nothing else differs.
6. `python tools/gate/gate.py check --phase 2 --type fix`: GREEN.
7. Commit and push. CI then runs the patched self-test on Linux and macOS for the first
   time.

## Evidence

Windows 11, rustc 1.100.1 (20ddd0171 2026-11-25), clippy 0.1.100, Python 3.15.2. Full
outputs, the probe files and the two scripts are in `docs/phases/phase-02/logs/fix/` (not
committed, by the layout). "Unpatched" is a clone of commit 802351c; "patched" is a fresh
clone of the same commit with the final patch applied and the lint list copied
(`final2`). Both are in the session's scratch folder, outside the project.

### 1. G2.5: the CI run you named

```
$ gh run view 48210162422 --json ... (workflow, event, branch, commit, conclusion, jobs)
workflow ci, event push, branch main, sha 802351c507e05ff64556c7ad0f4d67689f5234d0
status completed, conclusion success, created 2026-12-09T02:05:09Z
checks (macos-latest):   success
checks (windows-latest): success
checks (ubuntu-latest):  success
each job: Format: success, Lint: success, Tests (debug): success,
          Tests (release): success, Build for wasm32: success, Gate self-test: success
```

The commit is the gate review's. CI does not run `gate.py check`.

### 2. The seven new lint entries (`probe-lints.txt`)

Each entry alone in the list, in a throwaway copy, with one use of the type written by
that path in `phys_math`. The three hashbrown entries had `hashbrown = "=0.17.2"` with
the feature `default-hasher` as a dependency.

```
command: cargo clippy -p phys_math --all-targets --offline -- -D warnings

A1 the full new list, the project as it is:     exit code 0, no error, no warning
std::hash::RandomState                          exit code 101
    error: use of a disallowed type `std::hash::RandomState`
std::collections::hash_map::RandomState         exit code 101
    error: use of a disallowed type `std::collections::hash_map::RandomState`
std::hash::DefaultHasher                        exit code 101
    error: use of a disallowed type `std::hash::DefaultHasher`
std::collections::hash_map::DefaultHasher       exit code 101
    error: use of a disallowed type `std::collections::hash_map::DefaultHasher`
hashbrown::HashMap                              exit code 101
    error: use of a disallowed type `hashbrown::HashMap`
hashbrown::HashSet                              exit code 101
    error: use of a disallowed type `hashbrown::HashSet`
hashbrown::DefaultHashBuilder                   exit code 101
    error: use of a disallowed type `hashbrown::DefaultHashBuilder`
(each of the seven, same list without the use: exit code 0, no warning about the list)

Controls:
C1 std::hash::RandomStat (misspelt on purpose)  exit code 0
    warning: `std::hash::RandomStat` does not refer to a reachable type
C2 hashbrown::HashMapp, hashbrown a dependency  exit code 0
    warning: `hashbrown::HashMapp` does not refer to a reachable type
C3 hashbrown::HashMapp, no such dependency      exit code 0
    warning: `hashbrown::HashMapp` does not refer to a reachable type
C4 no_such_crate::Thing                         exit code 0, no warning

RESULT: every new entry is accepted without warning and refuses a use
```

C1 to C3 show why exit code 0 alone proves nothing about spelling: Clippy only warns.
C4 shows that a path in a crate Clippy does not know gets no warning at all, so for the
hashbrown entries the proof is the refusal, not the silence.

### 3. The self-test, patched and unpatched

```
$ python -I tools/gate/selftest.py            (patched clone)
113/113 checks passed
exit code: 0

$ python -I tools/gate/selftest.py            (the new self-test, the unpatched gate)
86/113 checks passed
exit code: 1
```

The 27 that fail on the unpatched gate are new checks:

- 19 where the old gate is not RED ("NEEDS YOUR APPROVAL") and the new one is: the forbid
  words only inside a string; inside a nested block comment; below the first item; quoted
  inside another attribute; inside a raw string; below an attribute with a string; below
  a block comment; below a first line that starts with `#!`; an outside dependency, a
  build-dependency, a dev-dependency; a path dependency that is not a core crate; a
  library not built from `src/lib.rs`; dependencies that cannot be read; a crate that
  cargo does not list; and the four forms of `not(... test ...)`.
  **Four of the eight forbid cases are real holes of the old text search:** the words
  inside a string, a nested block comment, another attribute's string, or a raw string.
  **The other four are not.** Below an attribute with a string, below a block comment
  and below a `#!` line are valid Rust, which the new reader refuses on purpose (Known
  limit 4). Below the first item does not compile in Rust at all, so the old gate's own
  Clippy step would have stopped it (INFERENCE: I did not run that case with cargo; the
  self-test imitates cargo).
- 7 where the old gate is RED with its old wording ("must contain"): missing; only in a
  line comment; only in a block comment; a blank inside the lint's name; under
  `cfg_attr`; on one item; in one list with a second lint. These fail on the wording
  alone.
- 1 where the old gate is RED and should accept: the attribute written with blanks,
  `#! [ forbid ( unsafe_code ) ]`.

The 5 new checks that pass on both gates are controls (a crate that keeps the rules; the
attribute after a byte-order mark with Windows line ends; a dependency on another core
crate; `cfg(test)` alone; `test` beside `not(something else)`).

### 4. The patch file in a fresh clone

`<patch>` is a copy of `docs/phases/phase-02/P02-fix.patch` in the scratch folder; both
have sha256 7a64946d0c5e8aff7ce66589e16b49aa65e435035387ed00b16567c238aac95f.

```
$ git rev-parse HEAD
802351c507e05ff64556c7ad0f4d67689f5234d0
$ git apply --check <patch>
git apply --check exit code: 0
$ git apply --numstat <patch>
1	0	docs/spec/ACCEPTANCE.md
7	0	tools/gate/core-clippy.toml
5	0	tools/gate/gate.json
108	4	tools/gate/gate.py
111	0	tools/gate/selftest.py
$ git apply <patch>
git apply exit code: 0
$ cp tools/gate/core-clippy.toml crates/phys_math/clippy.toml   (and the four others)
$ git status --short
 M crates/phys_collision/clippy.toml
 M crates/phys_dynamics/clippy.toml
 M crates/phys_math/clippy.toml
 M crates/phys_toolkit/clippy.toml
 M crates/phys_world/clippy.toml
 M docs/spec/ACCEPTANCE.md
 M tools/gate/core-clippy.toml
 M tools/gate/gate.json
 M tools/gate/gate.py
 M tools/gate/selftest.py
$ sha256sum (the ten files)
b3a745c3e2df01a704f20e749a72a07c1eab9c23d36050da012a191936536299 *docs/spec/ACCEPTANCE.md
ba0cba3fe29045924916867ee1a6dd2054ae5fea7fac1699521e75a346eac8b1 *tools/gate/core-clippy.toml
2cd95a117274928a9b6bb42962230f7142f9d5b8b537104e1e9632ebccac8dec *tools/gate/gate.json
004376156113be323ea6a28bb077b585ec65fade91f1004ed082361879b795ef *tools/gate/gate.py
e2cd0120b0192afd8e03498e4e6e9a1550e6e9f2f46ef37b8f2f06a5ef385b26 *tools/gate/selftest.py
ba0cba3fe29045924916867ee1a6dd2054ae5fea7fac1699521e75a346eac8b1  (the five clippy.toml copies)
$ python -I tools/gate/selftest.py
113/113 checks passed

$ python -I tools/gate/gate.py check --phase 2 --type fix
  running format: cargo fmt --all --check
  running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
  running workspace-tests: cargo test --workspace --locked --no-fail-fast
  running core-metadata: cargo metadata --format-version 1 --no-deps

VERDICT: RED
  [red] The gate script that ran is not the locked version.
  [red] Locked files were modified: crates/phys_collision/clippy.toml, crates/phys_dynamics/clippy.toml, crates/phys_math/clippy.toml, crates/phys_toolkit/clippy.toml, crates/phys_world/clippy.toml, docs/spec/ACCEPTANCE.md, tools/gate/core-clippy.toml, tools/gate/gate.json, tools/gate/gate.py, tools/gate/selftest.py
Lock code: 9c3e12b8346d
gate exit code: 1
```

**This RED is the expected one: there is no new lock.** It has two lines, and both are
about the lock. So the project as it is passes format, Clippy with the new lint list,
the tests, the new dependency rule (with the real cargo), the new attribute reader and
the new marker. The same two lines stand in every patched check below and are left out
there.

### 5. F1: the review's hashbrown and RandomState case

The probe (the review's probe D): in `crates/phys_math/Cargo.toml`,
`hashbrown = { version = "=0.17.2", default-features = false }`; in its `lib.rs`, a
function that fills `hashbrown::HashMap::with_hasher(std::hash::RandomState::new())` with
16 keys and returns them in the map's order, and a test that prints them.

```
UNPATCHED clone (baseline first: VERDICT: GREEN, Lock code: 9c3e12b8346d)
$ cargo clippy --workspace --all-targets --offline -- -D warnings
clippy exit code: 0
$ git diff -- Cargo.lock
+dependencies = [
+ "hashbrown",
+]
$ cargo test -p phys_math --lib --locked --offline -- --nocapture     (three times)
ORDER [9, 5, 0, 4, 2, 14, 10, 13, 1, 6, 12, 7, 15, 3, 11, 8]
ORDER [6, 9, 5, 12, 14, 0, 10, 2, 11, 4, 15, 13, 7, 3, 8, 1]
ORDER [15, 5, 9, 1, 3, 0, 2, 11, 13, 4, 6, 7, 12, 10, 8, 14]
$ python -I tools/gate/gate.py check --phase 2 --type fix
VERDICT: GREEN
Lock code: 9c3e12b8346d
gate exit code: 0
```

The finding is reproduced. The same probe in the patched clone:

```
PATCHED clone
$ cargo clippy --workspace --all-targets --locked -- -D warnings
clippy exit code: 101
error: use of a disallowed type `hashbrown::HashMap`
  --> crates\phys_math\src\lib.rs:15:19
error: use of a disallowed type `std::collections::hash_map::RandomState`
  --> crates\phys_math\src\lib.rs:15:51
error: could not compile `phys_math` (lib) due to 2 previous errors
$ python -I tools/gate/gate.py check --phase 2 --type fix
gate exit code: 1
  [red] Command 'clippy' failed with exit code 101
  [red] crates/phys_math: dependency 'hashbrown' is not a core crate of this workspace. The core takes no outside code (D-016).
```

Clippy names the `hash_map` spelling for a use written `std::hash::RandomState`: they are
one type. Each half of the fix alone, in the patched clone:

```
hashbrown declared in [dependencies], not used:
clippy exit code: 0     (warning: unused dependency `hashbrown`)
gate exit code: 1
  [red] crates/phys_math: dependency 'hashbrown' is not a core crate of this workspace. The core takes no outside code (D-016).

hashbrown declared in [dev-dependencies]:
clippy exit code: 0
gate exit code: 1
  [red] crates/phys_math: dev-dependency 'hashbrown' is not a core crate of this workspace. The core takes no outside code (D-016).
```

### 6. F2: the review's string-constant trick

The probe (the review's probe C2): in `crates/phys_dynamics/src/lib.rs` the forbid line is
replaced by `const _F: &str = "#![forbid(unsafe_code)]";`, and a function with an `unsafe`
block is added.

```
UNPATCHED clone
$ python -I tools/gate/gate.py check --phase 2 --type fix
VERDICT: GREEN
  [warn] 1 code markers to read (see the marker list)
Lock code: 9c3e12b8346d
gate exit code: 0

PATCHED clone
$ python -I tools/gate/gate.py check --phase 2 --type fix
gate exit code: 1
  [red] crates/phys_dynamics: src/lib.rs must have #![forbid(unsafe_code)] as a crate attribute at its top: above the first item, and above any attribute with a string in it
  [warn] 1 code markers to read (see the marker list)
```

### 7. The marker for `cfg(not(test))`

The probe: in `crates/phys_world`, the two lint lines of D-030 taken out of `Cargo.toml`,
and one function under `#[cfg(not(test))]` in `lib.rs`.

```
UNPATCHED clone
$ python -I tools/gate/gate.py check --phase 2 --type fix
VERDICT: GREEN
Lock code: 9c3e12b8346d
gate exit code: 0

PATCHED clone
gate exit code: 1
  [red] 1 forbidden code markers (see the marker list)
```

The same with `#[cfg(not(any(test, debug_assertions)))]`, in the patched clone:

```
lint line left in the manifest, Clippy alone:
$ cargo clippy --workspace --all-targets --locked -- -D warnings
clippy exit code: 0                 (the lint of D-030 does not see this form)

lint line taken out, the gate:
gate exit code: 1
  [red] 1 forbidden code markers (see the marker list)
```

### 8. F4: the judge, and the three engines again

```
$ sha256sum tools/comparison/results/*.json            (before any change)
5960cff6852becc15029cf59f93b76dd8684fb7a2e88766b325d8d52b98ec599 *box3d.json
aa4ded42af5e504fb2fdb4e7a835c1f652744be1c6e2e561879cf9417f552c50 *rapier.json
1555f9014c68c7eaca91ea28408c724f1b9ca85890c51e4539e8d090b17faf0e *jolt.json

$ python -I tools/comparison/kt/judge.py      (the new negative check, the unfixed rule)
  ok   KT-2 one NaN: rejected by rule 4: must be rejected by rule 4 alone
  FAIL KT-2 one NaN in the reference run: accepted: must be rejected by rule 4 alone
 39 of 40 negative checks hold
exit code: 1

$ python -I tools/comparison/kt/judge.py      (the fixed rule)
  ok   KT-2 one NaN: rejected by rule 4: must be rejected by rule 4 alone
  ok   KT-2 one NaN in the reference run: rejected by rule 4: must be rejected by rule 4 alone
 40 of 40 negative checks hold
exit code: 0

$ python -I tools/comparison/kt/run.py box3d
 40 of 40 negative checks hold
  KT-2 RESULT for this engine: FAIL (no grid point passes all four runs)
  KT-3 RESULT for this engine: FAIL (no candidate passes A, B, C and D together at any grid point)
finished in 18 s
box3d exit code: 0
$ sha256sum tools/comparison/results/box3d.json
5960cff6852becc15029cf59f93b76dd8684fb7a2e88766b325d8d52b98ec599 *tools/comparison/results/box3d.json

$ python -I tools/comparison/kt/run.py rapier        (then jolt)
rapier exit code: 0        40 of 40; KT-2 FAIL; KT-3 FAIL; finished in 33 s
jolt exit code: 0          40 of 40; KT-2 FAIL; KT-3 FAIL; finished in 38 s
aa4ded42af5e504fb2fdb4e7a835c1f652744be1c6e2e561879cf9417f552c50 *tools/comparison/results/rapier.json
1555f9014c68c7eaca91ea28408c724f1b9ca85890c51e4539e8d090b17faf0e *tools/comparison/results/jolt.json

$ git diff -- tools/comparison/results/box3d.txt       (rapier.txt and jolt.txt: the same three changes)
+  ok   KT-2 one NaN in the reference run: rejected by rule 4: must be rejected by rule 4 alone
- 39 of 39 negative checks hold
+ 40 of 40 negative checks hold
-finished in 26 s
+finished in 18 s
```

The `.json` files hold every measured number and every verdict. They are unchanged, so
no reference run holds a NaN, and no verdict changed. The three harness programs are the
ones built on 2026-12-08; none was rebuilt. This time the three `.txt` files are
committed as the run wrote them: they now show the judge that ran.

### 9. The lock code, worked out without a lock

`lockcode.py` (in the logs folder) reads the lock file and the files it names, and writes
nothing. Its formula is the gate's (`lock_code` in `gate.py`).

```
$ python -I lockcode.py <an untouched clone>
code of the lock file as it is: 9c3e12b8346d
code of the same 21 files as they are now: 9c3e12b8346d

$ python -I lockcode.py <the patched clone>
lock file made: 2026-12-08T21:05:11-04:00; it holds 21 files and 0 tests
code of the lock file as it is: 9c3e12b8346d
  CHANGED      : crates/phys_collision/clippy.toml
  CHANGED      : crates/phys_dynamics/clippy.toml
  CHANGED      : crates/phys_math/clippy.toml
  CHANGED      : crates/phys_toolkit/clippy.toml
  CHANGED      : crates/phys_world/clippy.toml
  CHANGED      : docs/spec/ACCEPTANCE.md
  CHANGED      : tools/gate/core-clippy.toml
  CHANGED      : tools/gate/gate.json
  CHANGED      : tools/gate/gate.py
  CHANGED      : tools/gate/selftest.py
code of the same 21 files as they are now: 42a011a2a90b
```

### 10. The project itself

```
$ python -I tools/gate/selftest.py
81/81 checks passed

$ python -I tools/gate/gate.py check --phase 2 --type fix
  running format: cargo fmt --all --check
  running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
  running workspace-tests: cargo test --workspace --locked --no-fail-fast

VERDICT: GREEN
Lock code: 9c3e12b8346d
gate exit code: 0
```

I ran `check` only. The gate's other commands are yours, and none was run anywhere, the
clones included.

### 11. The push and its CI run

Written after the push, in the run's second commit.

```
$ git push origin main
To https://github.com/besixdouze/physics-engine.git
   802351c..7a45d03  main -> main
push exit code: 0

$ gh run list --branch main --limit 3
48327205335 ci push 7a45d03 queued  2026-12-09T14:42:48Z
48210162422 ci push 802351c completed success 2026-12-09T02:05:09Z

$ gh run watch 48327205335 --interval 30 --exit-status
watch exit code: 0
$ gh run view 48327205335 --json ...
workflow ci, event push, branch main, sha 7a45d0342e3883b00cb9237b70f6ec9b161ca8cf
status completed, conclusion success, created 2026-12-09T14:42:48Z, updated 2026-12-09T14:48:44Z
checks (windows-latest): success
checks (macos-latest):   success
checks (ubuntu-latest):  success
each job: Format: success, Lint: success, Tests (debug): success,
          Tests (release): success, Build for wasm32: success, Gate self-test: success
```

**CI run 48327205335 passed on Windows, Linux and macOS for commit 7a45d03,** the fix
run's first commit. What that covers: the project as it is, with the unpatched gate and
its 81 checks, and no tests. It does not cover the patch: a patch file is not applied by
CI. `tools/comparison` is outside the workspace, so CI did not run the judge either.

The run's second commit (b0c1806) holds this section and the matching lines of
`docs/STATUS.md`. A third commit corrects one paragraph of Evidence 3 (which of the
forbid cases are real holes of the old gate) and this paragraph. Neither changes anything
else. Each push starts one more CI run; those results are in my closing message, not in
this file.

## Files changed in this run

- New: `docs/phases/phase-02/P02-fix.patch`.
- Changed: `tools/comparison/kt/judge.py` and `driver.py` (F4);
  `tools/comparison/rapier/src/main.rs` (one comment); the three
  `tools/comparison/results/*.txt`; `docs/phases/phase-02/G2.7-RESULTS.md` (section 8,
  item 7); `docs/DECISIONS.md` (D-032 new; dated additions to D-028, D-030 and D-031);
  `docs/research/BRIEF_CHANGES.md` (BC-39); `docs/STATUS.md`; this file.
- Not changed: every locked file; `README.md`; every crate; the three
  `tools/comparison/results/*.json`.
- Outside the project, in the session's scratch folder: the clones and the probe files.
  Copies of the outputs, the probe files and the two scripts are in
  `docs/phases/phase-02/logs/fix/`.

## Plain-language explanation

**The main idea.** The gate review found that two of the project's fences could be walked
around. The rule "no hash map with a random order in the engine" only looked at one name
of one type, so the same thing from another crate went through. And the rule "no unsafe
code" only looked for a sentence in a file, so the sentence inside a quoted string was
enough. Both fences are rebuilt in this run: the gate now asks cargo what each core crate
depends on and refuses anything from outside, and it reads the real attribute at the top
of the file. A third fence is new: the gate itself now sees code that is switched off
while the tests run. All of this lives in files only you may change, so it is one patch
that you apply and lock. I could prove everything about it except the last step, a GREEN
check after your lock. Two smaller things are done outright: the kill-test judge now also
checks the reference run for broken numbers, with the recorded results unchanged, and the
kill test for carrying says in words what the harness already did, that sleeping is off.

Three questions to check your understanding:

1. Why must you replace your outside copy of the gate script after applying the patch?
   (The lock records the hash of `tools/gate/gate.py`, and the gate compares the script
   that is running with it. An old copy outside would keep the old rules and say "The
   gate script that ran is not the locked version.")
2. The new line in KT-3 was added after the results were known. Why is that not tuning a
   test to its results? (The runs already had sleeping off, so the line describes them
   and changes no result. With sleeping on, Box3D and Rapier still fail, as the review
   measured. A test changed after the fact must say so, and the line and D-032 do.)
3. The lint list now bans `hashbrown::HashMap`. Why is the dependency rule still the
   stronger half of the fix? (A list of names can only ban the types someone thought of.
   The dependency rule bans every outside crate at once, named or not.)
````

## 9. My observations (fill in before uploading)

- Scenes I opened:
- What looked or felt wrong:
- Can I explain this phase's main idea in my own words?:
