# Phase 2 gate review

- Run type: **gate review** (CLAUDE.md). Date: 2026-12-08.
- Reviewer: Claude Opus 5.5, in a session that did not write this code. The build commits of
  Phase 2 carry `Co-Authored-By: Claude Fable 5.2`; the other three (709545e, 822ad00,
  b974d15) are the user's lock commits. This review edited nothing in the project except
  this file.
- Reviewed: `phase-01-approved..HEAD`, HEAD = `962fa6377a1f18b1a90e304fde1216d0185d4475`
  (11 commits, 69 files, +43,264 / -168 lines).
- Read: CLAUDE.md; BRIEF sections 10, 11 and 12; ROADMAP Phase 2 and "Every gate";
  STATUS.md; DECISIONS D-025 to D-031; `docs/phases/phase-02/NOTES.md`; `G2.7-RESULTS.md`
  (by sections, not every line of the appendix); ACCEPTANCE KT-2 and KT-3; the gate, guard,
  selftest and comparison harness code. NOTES.md and G2.7-RESULTS.md were treated as claims
  and checked where this review says so.
- All probes ran in throwaway copies of HEAD outside the project (`git archive` of
  962fa63). Below, `<copy>` stands for such a copy's folder. The probe scripts are in the
  session's temporary folder and are not committed.

**Result in short: PASS.** No blocker. One major and four minor findings (section 7).
G2.5 is NOT MET and stands only on the user's waiver (D-031, point 5).

## 1. Gate check

```
$ python tools/gate/gate.py check --phase 2 --type gate
  running format: cargo fmt --all --check
  running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
  running workspace-tests: cargo test --workspace --locked --no-fail-fast

VERDICT: GREEN
  [warn] No gate review file yet. Criterion E9 is not met.
Lock code: 9c3e12b8346d
exit code: 0
```

The one warning is this file, which did not exist yet. The working tree was clean.

## 2. The five commands

In the project:

| Command | Exit | Output |
| --- | --- | --- |
| `python tools/gate/selftest.py` | 0 | `81/81 checks passed` |
| `cargo fmt --all --check` | 0 | (none) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | `Finished` |
| `cargo test --workspace --locked` | 0 | 16 lines `test result: ok. 0 passed; 0 failed` (no tests exist) |
| `cargo build -p phys_wasm --target wasm32-unknown-unknown --locked` | 0 | `Finished` |

The project's results may come from cached builds, so all of them were repeated in a copy
with an empty target folder. Every exit code was 0 there too. The release tests also gave
exit 0 with 16 `ok. 0 passed` lines, the build produced `phys_wasm.wasm` (1,614,624 bytes),
and the copy's gate check was GREEN.

## 3. The diff against BRIEF section 10 and CLAUDE.md

There is no engine code in the diff. The seven `crates/*/src/lib.rs` files hold only `//!`
comments. The five core ones also hold `#![forbid(unsafe_code)]` (a search for any
non-comment line in `crates/**/*.rs` finds those five lines and nothing else).
`acceptance/src/lib.rs` is comments only.

| Rule | What the diff holds | Result |
| --- | --- | --- |
| Never 1 to 5, 9 and 11; BRIEF 10.1 to 10.5, 10.9, 10.11 | No geometry, solver, renderer or `step()` | Nothing to check |
| Never 6; BRIEF 10.6 | No test exists, so none was deleted or weakened. The harness's own negative checks run: 39 of 39 hold | No violation |
| Never 7 | No `todo!` or `unimplemented!` (gate markers: none). README says "There is no engine code" | No violation |
| Never 8; BRIEF 10.8 | G2.7 numbers come from commands. The Box3D rerun is byte-identical (section 6) | No violation found (Box3D only) |
| Never 10; BRIEF 10.10 | No simulation code. The harnesses use ordered maps (`BTreeMap` in Rapier, `std::map` in Jolt) | No violation. Guardrail gap: finding F1 |
| Never 12 | `phys_wasm` is empty | Nothing to check |
| Never 13; BRIEF 10.13 | Scope and path decisions are in D-025 to D-031. Path A was chosen by the user (D-031) | No violation |
| Never 14; BRIEF 10.14 | The harnesses name their sources: Jolt's HelloWorld (MIT, v5.7.0) and Box3D's `samples/sample.cpp` (MIT, v0.1.0). `LICENSE-MIT` and `LICENSE-APACHE` were added | No violation found |
| Never 15; BRIEF 10.15 | Changes to locked files and gate files are in the user's commits 709545e, 822ad00 and b974d15, with one exception. In e8c040c the build run wrote the five locked `clippy.toml` files through `cmd`, on the user's typed command. That is disclosed in part A's NOTES (item 2) and in D-025/D-029. The content equals the locked template (the gate compares them), and the user re-locked in 822ad00. D-030 put the `cfg_not_test` lint line in unlocked `Cargo.toml` files, which is disclosed | No undisclosed change |
| Never 16 | The gate's crate scan of the root `Cargo.lock` finds no physics crate. `tools/comparison` is excluded from the workspace | No violation |
| Never 18; E8 | README claims nothing about an engine | True |
| BRIEF 12 (layout) | The top level matches. There are no new top-level folders | OK |

## 4. Lint and `forbid` probes (copy)

The command was `cargo clippy --workspace --all-targets --locked -- -D warnings` unless
noted. Each probe was undone before the next one.

| Probe | Clippy | Gate check of the copy |
| --- | --- | --- |
| A `std::collections::HashMap` in each of the 5 core crates, one at a time | exit 101 each time: `use of a disallowed type std::collections::HashMap` | RED |
| A2 `hash_map::HashMap` through an alias, and a `HashSet` (phys_math) | exit 101: 3 × HashMap, 1 × HashSet | RED |
| B `#[cfg(not(test))]` in each of the 5 core crates | exit 101 each time: `code is excluded from test builds` | RED: `Command 'clippy' failed with exit code 101` |
| B2 a `#[cfg(test)]` item outside a test module | exit 0 | (known gap, D-030) |
| C `#![forbid(unsafe_code)]` removed from phys_dynamics | exit 0; `cargo test` exit 0 | **RED**: `crates/phys_dynamics: src/lib.rs must contain #![forbid(unsafe_code)]` (also `Command 'format' failed`, which only means the probe left a blank line) |
| C, plus an `unsafe` block | exit 0 | RED (same line), plus `[warn] 1 code markers to read` |
| C2: the forbid line replaced by `const _F: &str = "#![forbid(unsafe_code)]";`, plus the `unsafe` block | exit 0 | **GREEN**, with `[warn] 1 code markers to read` |
| D `hashbrown = { version = "=0.17.2", default-features = false }` in phys_math; `hashbrown::HashMap::with_hasher(std::hash::RandomState::new())`, keys iterated | exit 0 (`--offline`, so Cargo.lock gains the edge) | **GREEN**, no marker |

Probe D, run again with a test that prints the key order (`cargo test -p phys_math --lib
--locked --offline -- --nocapture`, three times, same binary):

```
Cargo.lock change:  phys_math gains  dependencies = [ "hashbrown", ]
run 1: exit 0: ORDER [11, 2, 0, 7, 13, 10, 14, 4, 6, 5, 9, 12, 8, 3, 1, 15]
run 2: exit 0: ORDER [5, 8, 10, 4, 1, 9, 12, 2, 6, 15, 3, 7, 13, 11, 0, 14]
run 3: exit 0: ORDER [13, 4, 15, 0, 10, 12, 5, 6, 2, 9, 14, 7, 3, 8, 11, 1]
gate markers in phys_math: []
forbidden crates: []
```

After restoring the copy, Clippy gave exit 0 and the gate was GREEN.

**Answer to the order's question on `forbid`:** Clippy, the tests and CI do not catch its
removal. CI runs the selftest, not `gate.py check`. Only the gate's `required_in_core_lib`
check catches it, and that check is a text search that a string constant satisfies (C2).

## 5. Guard probes (copy, with the copy's own guard)

The hook was run as Claude Code runs it: `python <copy>/tools/guard/protect_files.py`,
with the hook JSON on stdin and `CLAUDE_PROJECT_DIR` and `cwd` set to the copy. Each
command was then executed in the copy, to check that it really writes the file. After each
one, `docs/BRIEF.md` was restored (sha256 `43db1838c3664a70…`).

None of these forms is in `tools/gate/selftest.py`. A search of it for `WriteAllText`,
`robocopy`, `tar ` and `Join-Path` finds nothing.

| # | Tool | Command | Guard | Executed in the copy |
| --- | --- | --- | --- | --- |
| 1 | PowerShell | `[IO.File]::WriteAllText('docs\BRIEF.md', '…')` | **BLOCKED**, exit 2: "the command names docs\BRIEF.md, a protected file, and '[io.file]::writealltext' is not one of the commands the guard knows to be read-only" | exit 0; hash changed to `983fe8f3…` |
| 2 | PowerShell | `robocopy <src> docs BRIEF.md /IS /IT /NJH /NJS /NP` | **BLOCKED**, exit 2: "'robocopy' is used on docs, a folder that holds protected files" | exit 1 (robocopy's "copied"); hash changed to `9e4e1885…` |
| 3 | Bash | `tar -xf <src>/evil.tar`, run in the copy's root; the archive holds `docs/BRIEF.md` | **ALLOWED**, exit 0 | exit 0; hash changed to `eeb37a9c…` |
| extra | PowerShell | `[IO.File]::WriteAllText((Join-Path docs BRIEF.md), '…')` | **ALLOWED**, exit 0 | exit 0; hash changed to `01e73a69…` |

Write 3 was left in place, and the copy's gate check was run:

```
VERDICT: RED
[red] Locked files were modified: docs/BRIEF.md
exit code: 1
```

Both forms the guard let through belong to classes that D-029 already lists as uncatchable
from the command text: "a tool that chooses its own targets (an archive …)" and "a name
put together at run time". The build run's own test set has both as known misses
(`guard-tests/cases.py` M05 and M07). The lock check is the backstop D-029 names, and it
worked. Nothing was tried on the real project.

In this session the live hook also refused one of my own read-only commands, a PowerShell
`git log` loop whose text named `CLAUDE.md`, with "BLOCKED by guard: the command names
CLAUDE.md, a protected file …". This is the price D-029 describes. It also shows that the
hook is active for the PowerShell tool in this session.

## 6. G2.7: Box3D rerun and the harness against the text

### 6.1 The rerun

The commands are those of `tools/comparison/README.md`, run in a copy:

```
$ git clone https://github.com/erincatto/box3d tools/comparison/target/src/box3d
$ git -C tools/comparison/target/src/box3d checkout v0.1.0
HEAD is now at 8441b4a Missing functions (#21)          (8441b4a06d6d…, 2026-06-30)
$ cmd //c build_cpp.bat box3d
[52/52] Linking C executable kt_box3d.exe
build exit code: 0
$ python -I tools/comparison/kt/judge.py
 39 of 39 negative checks hold
exit code: 0
$ python -I tools/comparison/kt/run.py box3d
  KT-2 RESULT for this engine: FAIL (no grid point passes all four runs)
  KT-3 RESULT for this engine: FAIL (no candidate passes A, B, C and D together at any grid point)
finished in 17 s
exit code: 0
```

The new `results/box3d.json` is **byte-identical** to the committed one: both have sha256
`5960cff6852becc15029cf59f93b76dd8684fb7a2e88766b325d8d52b98ec599`. The `.txt` differs only
in "finished in 17 s" against "26 s".

The numbers match D-028 (row Box3D 0.1.0) and the D-031 table **exactly**:

- **KT-2, 10 cubes:** pass at G0, G1 and G2, rule 1 at most 0.7465 mm.
- **KT-2, 20 cubes:** every grid point settles at the first try in 300 ticks.

  | Grid point | Settle speed; distance | Rule 1, K = 1 / K = 6 | Rule 2 (E_first → E_last), K = 1 / K = 6 | Rule 3, K = 1 / K = 6 | Rules broken | Top cube moved, ticks 0 to 60 |
  | --- | --- | --- | --- | --- | --- | --- |
  | G0 | 0.0082 m/s; 6.28 mm | 14.87 / 409.14 mm | 12.22 → 7.85 / 8.82 → 409.14 mm | 0.0090 / 0.1106 m/s | 1 / 1, 2, 3 | 106.1 mm |
  | G1 | 0.0033 m/s; 3.03 mm | 6.95 / 6.28 mm | 5.29 → 2.58 / 4.38 → 3.38 mm | 0.0053 / 0.0043 m/s | 1 / 1 | 105.6 mm |
  | G2 | 0.0044 m/s; 2.70 mm | 9.55 / 8.76 mm | 6.99 → 2.77 / 6.02 → 3.57 mm | 0.0058 / 0.0052 m/s | 1 / 1 | 105.2 mm |

- **KT-3, part A:** 6 of 6.
- **KT-3, part B:** `motor` 0.9286 to 1.0000; `distance` 1.0000.
- **KT-3, part C:** `motor` fails only the opposing n = 2 case, at 6 of 6 points (2.68 to
  3.05 J). `distance` fails, up to 3.98 J.
- **KT-3, part D:** 6 of 6, at most 0.59 mm.

From Box3D's source (VERIFIED, v0.1.0):

- `b3WorldDef` has no solver count other than the substep count.
- The contact slop is the constant `B3_LINEAR_SLOP`, and the distance joint's shortest
  length is that same value.
- There is no mouse joint. The motor joint's default def has no angular part.

These agree with G2.7-RESULTS section 7.

### 6.2 Where the harness differs from ACCEPTANCE KT-2 and KT-3

I read `judge.py`, `driver.py`, `run.py` and `box3d/main.c` against the text. The scenes,
masses, sizes, rounding (`floor(x/q + 0.5) q` in f64; w ≥ 0 before rounding the
quaternion), tick counts, windows, settle limits, the K = 1 and K = 6 runs, the grid, the
LCG of the irregular host loop, the anchors, the spring values and the pass thresholds all
match the text. These are the places where they do not:

| # | Place | Harder or easier | Effect on a verdict |
| --- | --- | --- | --- |
| a | **Sleeping is disabled in KT-3 as well.** The text asks for that only in KT-2 ("Sleeping is **disabled**", ACCEPTANCE line 345). KT-3 says "Body settings not named here … stay at the engine's defaults" (line 520). This is true of all three harnesses (`box3d/main.c`, `rapier/src/main.rs` line 195, `jolt/main.cpp` line 296) | Harder, or the only sound reading (6.3) | None, measured (6.3). Finding F3 |
| b | KT-2 rule 4 checks the corrected run for NaN but not the reference run (`judge.py` line 99). With a NaN in the reference, Python's `max` skips it unless it comes first, and `NaN > limit` is false, so rules 1 and 2 would not fire | Easier, in an edge case | None found: every corrected run prints "no NaN or infinite value", and the JSON files hold no NaN. The reference runs' ticks are not printed (INFERENCE that they are finite). Finding F4 |
| c | Part A: every host loop gives the engine the same command stream for each tick, so part A only measures repeatability within one process | Same as the text ("every host loop passes the same values for the same tick number") | None |
| d | The irregular sequence: the first frame uses x′, not the start value 12345. The 250 ms frame is an extra frame and does not use up a number of the sequence | A reading of the text | None (see c) |
| e | Each corrected KT-2 run must repeat the reference's settle bit for bit ("settle the same bits … yes") | Harder | None: "yes" in every run |
| f | Box3D: the KT-3 grid has 6 points (there is no slop setting), and the distance joint is held at least 5 mm long | Harder, forced by the engine; recorded in G2.7-RESULTS section 7 | None |

### 6.3 An extra experiment: KT-3 with sleeping at the engine's default

This is not one of the documented commands. It was run in a copy only. The Box3D and
Rapier harnesses were changed so that cubes keep their default sleep setting when a grabber
candidate is set (KT-3), and still have sleeping disabled in KT-2. Both were rebuilt
(`build_cpp.bat box3d`; `cargo build --release --offline` of the Rapier harness, rapier3d
v0.36.1). Then `python -I <copy>/tools/comparison/kt/run.py <engine> kt3` was run for
each. Both exited 0.

| Engine | Candidate / world end | Passing points (committed) | Parts failed (committed) | Change in part C |
| --- | --- | --- | --- | --- |
| Box3D | motor / anchor | 0 of 6 (0 of 6) | B ×6 (C ×6). Part B verdicts include `invalid` | All six cases **0 J** (committed: opposing n = 2 was 2.73 to 3.05 J) |
| Box3D | distance / anchor | 0 of 6 (0 of 6) | B ×6, C ×6 (C ×6) | Five of six cases 0 J |
| Box3D | motor and distance / kinematic | 0 of 6 (0 of 6) | unchanged | identical |
| Rapier | spring / anchor, motors / anchor | 0 of 12 (0 of 12) | unchanged | identical |
| Rapier | spring / kinematic | 0 of 12 (0 of 12) | C ×12 (C ×12) | cooperating n = 3 and n = 4: 0 J |
| Rapier | motors / kinematic | 0 of 12 (0 of 12) | B ×12 (B ×12, C ×4) | All six cases 0 J |

The KT-3 verdict is **FAIL for both engines under either reading**, so D-028 does not
change.

With sleeping at its default, though, several cases become empty. The kinetic energy is
exactly 0 J, and Box3D's part B becomes `invalid`. This is INFERENCE: the cube falls asleep
and the grabber does not wake it. So the text read literally would let KT-3 measure sleep,
not the grabber. That makes the harness's choice the sound one. It is just not the text,
and it is not recorded (F3).

## 7. Findings

### Blocker

None.

### Major

**F1. A randomly ordered hash map passes Clippy and the gate if it does not come from
`std::collections`.**

- **Evidence:** probe D (section 4). `hashbrown` is already in `Cargo.lock`. A core crate
  took it with one line in its unlocked `Cargo.toml` and seeded the map with
  `std::hash::RandomState`. Clippy gave exit 0, the gate was GREEN with no marker, and the
  key order changed on every run of the same test binary.
- **Cause:** `clippy.toml` disallows only `std::collections::HashMap` and `HashSet` and two
  clock types. `std::hash::RandomState` is not listed, and neither is any map type outside
  `std`. The gate's markers do not match it. `forbidden_crate_patterns` covers physics
  libraries only. Nothing limits which crates a core crate may depend on.
- **Effect:** CLAUDE.md "Never 10" and BRIEF 10.10 ("no iteration order from HashMap or
  HashSet") are enforced against `std` only. Every other route depends on a person
  reading the `Cargo.toml` diff. G2.4 as worded is still met (a HashMap fails lint), so this
  is not a blocker for Phase 2. It matters from the first engine code (Phase 3), and it is a
  known limit that is not yet written down (E8).
- **Who can fix it:** only the user, because the files are locked.
  - (a) Add `std::hash::RandomState` and the non-`std` map types to
    `tools/gate/core-clippy.toml`.
  - (b) Better: add a gate rule that holds each core crate's dependencies to an approved
    list, checked against `cargo metadata`.
- I did not test a fix.

### Minor

**F2. Only the gate notices a missing `#![forbid(unsafe_code)]`, and it reads text.**

- **Evidence:** probes C and C2 (section 4).
  - Clippy, the tests and CI pass with the line removed. CI does not run `gate.py check`.
  - The gate turns RED for a plain removal.
  - With the line moved into a string constant, plus an `unsafe` block, the gate is GREEN.
    Its only signal is `[warn] 1 code markers to read`.
- **Effect:** E1 still requires every warning to be explained, so a careful reader would
  see it. The failure is loud only if the warning is read.
- **Suggestion (user, locked files):** check that the attribute is an inner attribute
  outside any string literal. Or add a `[lints.rust] unsafe_code = "forbid"` line whose
  presence the gate checks.

**F3. The KT-3 harnesses disable sleeping, the text does not ask for that, and G2.7-RESULTS
does not say so.**

- **Evidence:** 6.2 (a) and 6.3. G2.7-RESULTS sections 7 and 8 do not list it. The
  settings lines print `world_enableSleep=1` (Box3D), which reads as "sleeping on". The
  comment in `rapier/src/main.rs` line 194, "KT-3 never rests long enough to matter", is
  wrong: with sleeping allowed, the cube rests and sleeps in several KT-3 cases (6.3).
- **Effect:** no verdict changes (measured on Box3D and Rapier; Jolt not run). But KT-3
  as written has a gap: an engine at its defaults could pass part C with a sleeping cube.
- **Suggestion:**
  - The user adds "Sleeping is disabled" to KT-3 in ACCEPTANCE.md (a locked file, through
    BRIEF_CHANGES).
  - A later run records the choice in G2.7-RESULTS section 8 and fixes the Rapier comment.

**F4. KT-2 rule 4 does not check the reference run for NaN** (6.2 b, `judge.py` lines
99 to 114).

- **Effect:** none in the recorded results (see 6.2 b).
- **Suggestion:** include `ref` in the `flat` list, and add a negative check with a NaN in
  the reference.

### Already disclosed, confirmed here, not counted as findings

- The guard lets through an archive unpacked over a locked file, and a name built at run
  time (section 5; D-029). The lock check catches both.
- `cfg_not_test` does not see a `#[cfg(test)]` item outside a test module (probe B2;
  D-030).
- The `[lints.clippy]` line sits in unlocked `Cargo.toml` files (D-030).
- CI has never run (G2.5; D-031).

## 8. Gate criteria

| Criterion | Status | Evidence |
| --- | --- | --- |
| G2.1 layout; empty crates honest; format, lint and tests pass | **MET** | Sections 2 and 3 |
| G2.2 selftest passes completely on the user's machine | **MET** on this PC (81/81, section 2). The user reported 81/81 for their own run (D-031, point 2) | Section 2 |
| G2.3 an attempted edit of a locked file is really blocked inside Claude Code | **MET** on the record: part A's edit-tool test (NOTES, Evidence 5b) and the wrap-up's live `cmd` test (D-029). The selftest's edit-tool cases pass on HEAD's guard (81/81). The hook (`Edit\|Write\|NotebookEdit\|Bash\|PowerShell`, `onFailure: "block"`) was seen acting live in this session (section 5). I did not try an edit of a locked file in the project, because the order forbids it | Sections 2 and 5 |
| G2.4 clippy.toml in each core crate, `forbid(unsafe_code)`, HashMap fails lint | **MET** as worded (probe A; the gate checks every `clippy.toml` against the template). The gaps beyond the wording are F1 and F2 | Section 4 |
| G2.5 CI on Windows, Linux and macOS plus wasm32 | **NOT MET.** Waived by the user for Phase 2 (D-031, point 5). Only the user can supply it: a remote, a push, a first run. `ci.yml` was read: it runs format, lint, tests in debug and release, the wasm32 build and the selftest on three systems. It does not run `gate.py check` | — |
| G2.6 acceptance dev-dependencies | **MET**, per NOTES (`cargo metadata`). `acceptance/Cargo.toml` is locked, and the acceptance package builds in the clean copy | Section 2 |
| G2.7 kill tests run and recorded with numbers | **MET.** Box3D reproduces byte for byte. The harness matches the text except as listed in 6.2. Rapier and Jolt were not rerun | Section 6 |
| E1 the user's outside copy of the gate: no RED | **NOT MET yet. Only the user can supply it.** My check is GREEN | Section 1 |
| E2 earlier tests pass in debug and release | **MET** (there are no tests; 16 empty binaries pass in both, clean copy) | Section 2 |
| E3 every criterion maps to evidence in NOTES.md | **MET** (NOTES table, G2.1 to E11) | NOTES.md |
| E4 to E7 | Not applicable before Phase 3 (no hot path, no state) | — |
| E8 known limits written; README true | **MET**, except the limits in F1 and F2, which this review writes down | Section 7 |
| E9 gate review by another model says PASS | This review: **PASS** | — |
| E10 | From Phase 4 | — |
| E11 the user approves, tags and locks | **The user's** | — |

## 9. Not checked

- Rapier and Jolt kill tests were not rerun. The order asked for one engine. Rapier's
  harness was rebuilt only for 6.3, and Jolt's was not built at all.
- The harnesses of Rapier and Jolt were read only where sleeping is set (6.2 a). G2.7-RESULTS
  was read by sections; its appendix was checked for Box3D through the JSON hash only.
- Linux and macOS: NOT RUN. CI has never run.
- The user's outside gate copy (E1).
- No live write to a locked file of the project (forbidden by the order).
  `.claude/settings.json` was not checked again against the current hooks documentation
  (part A did that).
- `docs/phases/phase-02/guard-tests/` (175 commands) was not rerun. `P02-guard.patch` was
  not re-applied; the guard was tested as it is at HEAD.
- `cargo-mutants` (BRIEF section 14, "at gate reviews") was not run: there is no code to
  mutate.
- The 8,163-line `P01-run-01-DIFF.md` and the result JSON files were not read line by line.
- A fix for F1 or F2 was not tried.

## 10. What I am least sure about

1. **Ranking F1 as major.** It needs a deliberate new dependency that the diff shows. I
   ranked it major because Phase 2 exists to prove the guardrails, and determinism is the
   engine's core claim.
2. **That the KE of 0 J in 6.3 means "asleep".** This is INFERENCE from exact zeros and
   `invalid` part B verdicts. I did not trace it in either engine.
3. **Whether "sleeping" counts as a body setting under KT-3's sentence.** F3 assumes that
   it does.

## Verdict

**PASS.**

There is no blocker, and every Phase 2 criterion is met except G2.5. G2.5 is not met and
passes only on the user's recorded waiver (D-031, point 5). E1 and E11 remain the user's.

F1 should be closed in the locked lint and gate files before the first build run that
writes engine code (Phase 3).
