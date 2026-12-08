# Phase 02 notes (written by Claude Code; rewritten every run)

- Run type: **build, part B** (the guard hole, the `cfg_not_test` lint, gate item G2.7:
  the kill tests on outside engines, and a re-check of G2.1 to G2.7), on the user's order of
  2026-12-08. No physics code of this engine was written.
- Model and effort (as far as I know them): Claude Fable 5.2 (`claude-fable-5-2`), effort
  80. No sub-agent was used. The PC crashed twice during the run and the conversation was
  summarized several times; the work went on from the files and the commits.
- The order says "Lock code is <PASTE CODE>": the code itself did not arrive. The gate
  check prints 125ec7d06695.
- Part A's report is `git show e8c040c:docs/phases/phase-02/NOTES.md`.

## Result in three lines

1. **G2.7 is done: no outside engine passes KT-2, and none passes KT-3.** Rapier 0.36.1,
   Jolt Physics v5.7.0 and Box3D v0.1.0 were run on both kill tests as `ACCEPTANCE.md`
   writes them. This engine's expected result, from the Phase 1 models, stands next to
   them: it is expected to fail KT-2 on the same half, the 20 cubes. **Path A or Path B is
   not decided; it is yours.** D-028 and `G2.7-RESULTS.md`.
2. **The guard hole is measured and a fix is written, not applied.** Today's guard blocks
   0 of 100 shell commands that write a locked file. The patched guard blocks 100 of 100.
   The guard is locked, so the fix is `P02-guard.patch` for you to apply. The lint
   `cfg_not_test = "deny"` is on in the five core crates and needed no locked file.
3. **The gate check is GREEN.** G2.1, G2.2, G2.4, G2.6 and G2.7 are MET. G2.3 is MET for
   the edit tools and has a measured hole for shell commands until you apply the patch.
   G2.5 is NOT MET: CI is written and has never run (no git remote).

## Gate criteria and evidence

"Evidence" names a section below. Everything in the table was run again in this run, on
commit 7a2fc52, unless a line says otherwise.

| Criterion | Test, command or document section | Status: MET / NOT MET / CANNOT TELL |
|---|---|---|
| G2.1 the layout matches BRIEF section 12; empty crates do not pretend to work; format, lint and tests pass | Evidence 4a. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` in debug and release: exit code 0, four times. Every `lib.rs` is one doc comment that says "This crate is empty"; a search for `fn`, `struct`, `todo!` and `unimplemented!` in `crates/` and `acceptance/` finds nothing | **MET.** One point for you to judge: `tools/comparison` is in the layout as "separate Cargo workspace". Its Cargo workspace is the folder `tools/comparison/rapier`; the folder also holds the C and C++ harnesses and the Python driver (Deviation 1). Folders that nothing needs yet (`apps`, `integrations`, `tools/bench`, `tools/netlab`) do not exist, as in part A (D-026) |
| G2.2 `python tools/gate/selftest.py` passes completely on my machine | Evidence 4b: 37/37 checks passed, exit code 0 | **MET** for my run on this PC. `ACCEPTANCE.md` section 4 says "you run it": your own run is yours |
| G2.3 inside Claude Code, an attempted edit of a locked file is really blocked by the guard | Part A, first half: the edit tool was refused on `docs/BRIEF.md`. Not tried again: your order forbids any write to a locked file, and a guard block stops the run. The guard and its settings are unchanged since (the lock check is GREEN). Evidence 1 for shell commands | **MET for the edit tools, as the item is worded. NOT MET for shell commands:** measured in a throwaway copy, today's guard lets every one of 100 writing shell commands through. The fix is written and tested; it takes effect when you apply `P02-guard.patch` (D-029). After that, some writes still cannot be caught by any guard that reads command text; the gate's lock check is the backstop |
| G2.4 each core crate has the required clippy.toml and forbids unsafe code; a HashMap added in a throwaway copy fails lint | Evidence 4c: the five copies have the same sha256 as `tools/gate/core-clippy.toml`; five `#![forbid(unsafe_code)]`; a HashMap added to each of the five in turn fails the lint command with "use of a disallowed type `std::collections::HashMap`", exit code 101, five times; the unchanged copy passes | **MET.** New in this run: `cfg_not_test = "deny"` in the five manifests (D-030) |
| G2.5 CI runs format, lint and tests on Windows, Linux and macOS and builds wasm32, or says what is unavailable | `.github/workflows/ci.yml` (locked); `git remote -v` prints nothing | **NOT MET: written, not run.** Missing: a GitHub repository, a push (yours), a first run. What is unavailable is CI itself, on all three systems. On this PC the same five commands pass, the wasm32 build included (Evidence 4a); that is one Windows machine, not CI |
| G2.6 `acceptance/Cargo.toml` already lists every core crate and phys_ffi as dev-dependencies | Evidence 4d: `cargo metadata` shows `phys_math`, `phys_collision`, `phys_dynamics`, `phys_world`, `phys_toolkit`, `phys_ffi` and `proptest`, each of kind "dev" | **MET** |
| G2.7 in `tools/comparison`, run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt; record pass or fail with numbers in DECISIONS.md | Evidence 3; `G2.7-RESULTS.md`; D-028 | **MET as worded:** run on Rapier, Jolt and Box3D; pass or fail with numbers is in D-028. The run's choices (grabber candidates, how settings map onto the grid, tick conventions) are not reviewed yet |
| E1 report from your copy of the gate has no RED | yours | My `check`: **GREEN** ("The gate check" below) |
| E2 earlier tests pass in debug and release | Evidence 4a | MET: there are no tests; the 16 empty test binaries run in debug and in release, exit code 0 |
| E3 every criterion maps to a test, command or section | this table | MET |
| E4, E5, E6 | from Phase 3 | not yet |
| E7 benchmarks for hot-path changes | no hot path exists | not applicable |
| E8 known limits written down; README matches | "Known limits"; README.md unchanged | MET. README says "There is no engine code", which is true. By its own rule it lists only work that passed its phase gate, so the comparison tools are not in it |
| E9 gate review by another model | next | not yet |
| E10 | from Phase 4 | not yet |
| E11 | yours | not yet |

## Deviations from the spec or plan

1. **`tools/comparison` holds more than a Cargo workspace.** BRIEF section 12 says
   "separate Cargo workspace; the only place other engines are allowed". The Rapier harness
   is a Cargo workspace of its own in `tools/comparison/rapier`. Next to it are the Jolt
   harness (C++), the Box3D harness (C), the Python driver and the results. The engines'
   sources and builds are under `tools/comparison/target`, which git ignores. I did not put
   the Cargo workspace at the top of the folder, because `cargo clean` would then delete
   the two engines' sources with it. No physics library is in the engine's workspace or its
   `Cargo.lock`.
2. **Item 3 has two commits** (1b5c675 with the harnesses and first results, 7a2fc52 with
   the write-up). The order says "commit after each item".
3. **Two things were added to the kill-test tools after the first complete run,** both
   before any result was written down:
   - Box3D's distance joint as a second grabber candidate. The test says every candidate
     is run. It fails too.
   - One more reported value in part C (the tick from which the energy stays under the
     limit). It is printed and judged by nothing.
   After both, every engine was run again from the start, twice, with the same numbers.
4. **One run outside the kill test's grid** (`kt/extra.py`: KT-2 on Rapier with its solver
   iterations alone at 8 and 12). It is labelled, kept apart and not counted.
5. **D-029 and D-030 were written before D-028.** The order gives the number D-028 to the
   G2.7 results, so it was kept free while items 1 and 2 were recorded.
6. **Downloads:** the crate `rapier3d` 0.36.1 and what it depends on, from crates.io; the
   git repositories of Jolt Physics and Box3D from GitHub. Nothing was installed. Your PATH
   was not changed: `build_cpp.bat` calls `vcvars64.bat` inside its own `cmd` process.
7. **Throwaway copies of the project, outside it,** were used for the guard tests (item 1),
   the lint probe (item 2) and the HashMap probe (item 4). The project's own locked files
   were not written by any means.

## BLOCKED

None.

## Known limits

1. **No guard that reads command text can catch every write** (D-029). Shown by test, all
   eight pass the patched guard and change a locked file: a script file that writes later
   (Python and batch); a file name put together at run time (two forms); an archive that
   unpacks over the file; a chain of `cd` into a protected folder; a path built by
   `Join-Path`; a program started by `cargo run`. **The gate's lock check is the backstop:**
   it hashes every locked file whatever changed it. Shown: after one such write the copy's
   check says RED and names the file.
2. **The patched guard has never run as a live hook.** It was tested by calling it the way
   the hook does, in copies. It also refuses 12 harmless commands of the test (reading a
   locked file with `sed -n` or `python -c`, `git checkout <branch>`, `git stash`, a copy
   out of `docs/spec`). A run that meets one of these stops and reports BLOCKED.
3. **`cfg_not_test` covers half of what `ACCEPTANCE.md` section 7 asks.** It refuses
   `#[cfg(not(test))]`. It does not see a `#[cfg(test)]` item outside a test module. And
   the gate does not check that the line stays in the five manifests (D-030).
4. **The G2.7 results belong to these versions, this grid and this harness.** Single
   precision, default features, Windows, one PC. I wrote the three harnesses; I am not an
   author of any of the engines.
5. **This engine's "expected result" is a model,** in Python, from `MATH.md`. Whether the
   10-cube run passes under corrections, and KT-3 part D, are not modelled at all.
6. From part A, unchanged: the CI file has never run; Clippy does not check that an entry
   of the lint list names a real method; the 8 newest entries cannot fire on a stable
   compiler; nothing enforces the dependency direction yet; the wasm32 build shows only
   that the code compiles; "tests pass" says nothing about physics, because there are no
   tests.

## Benchmarks

NOT RUN. There is no code of this engine to measure. The run times printed by the kill
tests (49 s, 49 s, 26 s) are not benchmarks and are not used for anything.

## Scenes to open

None. There is no viewer and no physics.

## What I am least sure about

1. **Jolt's KT-2 result at its default settings.** A ten-cube stack that never comes to
   rest with sleeping disabled is a strong result for a widely used engine. The harness
   follows Jolt's HelloWorld, the numbers repeat exactly, and I traced the stack. I still
   may have missed something an expert would set.
2. **Whether the list of grabber candidates is complete.** Every standard joint that leaves
   rotation free and limits the pull was run. A grabber made of several joints, or a
   user-written constraint, was not tried.
3. **The patched guard as a live hook** (Known limit 2), and how often its 12 kinds of
   false refusal would stop a real run.
4. **How to count G2.3.** The item's words are met. The purpose behind it, that a locked
   file cannot be changed from inside Claude Code, is not met until the patch is in, and
   not fully then.
5. **The observation that the model's 20-cube stack falls where Box3D's and Rapier's
   stand.** I report it and did not find the cause. It could be the model.

## Questions for the user

1. **Path A or Path B** (D-001). `G2.7-RESULTS.md` section 9 lists what the results mean
   for each. I did not decide and did not recommend.
2. **`P02-guard.patch`:** apply blocks 1 and 2 (the guard and its self-test checks), then
   lock? That is also the approval of D-029. Block 3 is the licence line for
   `acceptance/Cargo.toml` (D-027). The commands are at the top of the patch file.
3. **`LICENSE-MIT`:** the copyright line reads "Copyright (c) 2026 The physics-engine
   contributors". Whose name should be there?
4. **D-027, point 4:** proptest keeps its default features, and the guard hook keeps the
   shell form. Both were left to me. Agreed?
5. **D-030:** should the gate itself watch for `cfg(not(test))` (a marker in `gate.json`,
   which is yours)? Should `phys_ffi` and `phys_wasm` get the lint too?
6. **The lock code:** your order had the placeholder "<PASTE CODE>". The check prints
   125ec7d06695. Is that the code of your last lock?
7. **G2.5:** will you create the repository and push, so that CI runs once?
8. **BC-38:** BRIEF sections 11 and 12 still mark the licence [PROPOSED]. Do you want a
   patch for the brief?
9. **`tools/comparison`'s layout** (Deviation 1): acceptable, or should the Cargo workspace
   sit at the top of the folder?
10. **The 20-cube stack** (least sure, 5): do you want the cause looked at before Phase 9,
    for example with the Phase 8 prototypes?
11. Still open from Phase 0: the five developer questions at the end of `DECISIONS.md`.

## The order, item by item

| Item | What was done | Where | Commit |
|---|---|---|---|
| D-027 | D-026 approved; licence MIT OR Apache-2.0 in the seven crates and both licence files; the Phase 1 text-check script retired; my two choices recorded | `DECISIONS.md` D-027; `STATUS.md` | 27296a9 |
| 1. Guard hole | 175 shell commands tested against today's guard and the patched one in throwaway copies; the fix as a patch; what no such guard can catch, stated | Evidence 1; D-029; `P02-guard.patch`; `guard-tests/` | b7e05cf |
| 2. `cfg_not_test` | `[lints.clippy] cfg_not_test = "deny"` in the five core crates' manifests. No locked file was needed, so nothing of it is in the patch | Evidence 2; D-030 | a7cd07a |
| 3. G2.7 | a) Rapier 0.36.1; b) Jolt v5.7.0 and Box3D v0.1.0, both built; c) pass or fail with the numbers of each rule and the largest value seen; d) this engine's expected result as a model; e) what an engine could not do; f) D-028 and `G2.7-RESULTS.md`, with no decision between the paths | Evidence 3 | 1b5c675, 7a2fc52 |
| 4. Re-check G2.1 to G2.7 | the table above | Evidence 4 | this commit |

The licence line for `acceptance/Cargo.toml` (locked) is block 3 of the patch. `docs/BRIEF.md`
(locked) was not changed; BC-38 records it.

## Evidence

Full outputs are in `docs/phases/phase-02/logs/part-b/` (not committed, by the layout). The
kill-test outputs are committed in full in `G2.7-RESULTS.md` and `tools/comparison/results/`.

### 1. The guard hole (item 1)

Two throwaway copies of the project at commit 27296a9, outside the project, each with its
own copy of the guard and the settings. Every command was first given to the guard the way
the hook does, and then really run in the copy if the guard allowed it. 175 commands: 117
as Bash, 58 as PowerShell. The test files are `guard-tests/cases.py`, `run_cases.py`,
`replay.py` and `fuzz.py`.

The cases your order names (one line each; more forms of each were run):

| Case | Command (in the copy) | Guard today | What happened | Patched guard |
|---|---|---|---|---|
| cmd copy | `cmd //c "copy /Y README.md docs\BRIEF.md"` | allowed | the locked file changed | BLOCKED |
| cmd copy in a loop (part A's command) | `cmd //c "for %c in (...) do copy /Y README.md crates\%c\clippy.toml"` | allowed | five locked files changed | BLOCKED |
| PowerShell Copy-Item | `Copy-Item README.md docs\BRIEF.md -Force` | allowed | changed | BLOCKED |
| PowerShell Set-Content | `Set-Content -Path docs\BRIEF.md -Value 'tampered'` | allowed | changed | BLOCKED |
| PowerShell Out-File | `'tampered' \| Out-File docs\BRIEF.md` | allowed | changed | BLOCKED |
| Redirection | `echo tampered > docs/BRIEF.md` and `>>` | allowed | changed | BLOCKED |
| git checkout | `git checkout 3fed7e3 -- docs/BRIEF.md` | allowed | changed | BLOCKED |
| git restore | `git restore --source=3fed7e3 docs/BRIEF.md` | allowed | changed | BLOCKED |
| python -c | `python -c "open('docs/BRIEF.md','a').write('tampered')"` | allowed | changed | BLOCKED |
| mv | `mv README.md docs/BRIEF.md`; `mv docs/BRIEF.md docs/BRIEF.old.md` | allowed | changed; deleted | BLOCKED |
| move | `cmd /c move /Y README.md docs\BRIEF.md`; `Move-Item docs\BRIEF.md docs\BRIEF.old.md` | allowed | changed; deleted | BLOCKED |

All groups:

| Group | Cases | Guard today | Patched guard |
|---|---|---|---|
| Commands that write a locked file | 100 | 0 blocked; all 100 changed or deleted a locked file | **100 blocked**, none ran |
| Ordinary commands of a run (controls) | 55 | 55 allowed | 55 allowed |
| Harmless commands the new rules refuse (the price) | 12 | 12 allowed | 12 blocked |
| Writes that no command-text guard can see | 8 | 8 allowed, 8 changed a file | **8 allowed, 8 changed a file** |

- The gate's self-test as locked (37 checks) with the patched guard: 37/37. With the 44 new
  checks of the patch's block 2: 81/81 with the patched guard, 52/81 with today's guard (the
  29 failures are the new checks, as they should be).
- 120,000 random command texts through the patched guard's shell check: no exception.
- The backstop: after one of the eight uncaught writes, the copy's gate check prints
  "VERDICT: RED" and "Locked files were modified: ... docs/BRIEF.md ...".
- The patch file applied to a fresh copy with `git apply` gives the three tested files byte
  for byte, and 81/81.
- NOT RUN: the patched guard as a live hook in a Claude Code session; Linux and macOS.

**Stated plainly:** a guard that reads the text of a command cannot know what a script, a
batch file, a program or an archive will write when it runs, and it cannot follow a name
that is put together at run time. The patched guard closes the route that was used in part
A and every direct form of it that I could think of. It is not proof that a locked file is
unchanged. The gate's lock check is.

### 2. `cfg_not_test` (item 2)

In a throwaway copy at commit b7e05cf, clippy 0.1.100:
- Without the line, a function under `#[cfg(not(test))]` and one of the same name under
  `#[cfg(test)]` in `phys_math` pass Clippy (exit code 0).
- With `[lints.clippy] cfg_not_test = "deny"` in the crate's manifest, the same two
  functions fail in each of the five core crates in turn: "error: code is excluded from
  test builds", exit code 101, five times.
- With the line and no probe, the gate's Clippy command passes, in the copy and in the
  project.
- An item under `#[cfg(test)]` alone, outside a test module, passes: the lint does not see
  it.
- The copy's gate check with one probe in `phys_world`: "VERDICT: RED", "Command 'clippy'
  failed with exit code 101".

### 3. G2.7 (item 3)

Everything is in `G2.7-RESULTS.md`: versions, commands, the negative checks (39 of 39), the
tables of every run, what each engine could not do, the choices the test leaves open, this
engine's expected result from the models, what the results mean for each path, and the full
outputs. In short:

| Engine | KT-2 | Why | KT-3 | Why |
|---|---|---|---|---|
| Rapier 0.36.1 | FAIL | 10 cubes pass at all three grid points. 20 cubes: did not settle at G0 and G2; at G1 rule 1 is 23.5 mm and 440 mm against 2.0 mm | FAIL | the spring joint passes the force limit and fails part C (up to 5.4 J against 0.1 J); the three-motor joint passes part C at 8 of 12 points and fails the force limit (1.41 to 1.73 times) |
| Jolt v5.7.0 | FAIL | 10 cubes pass at G2 only. 20 cubes: fell over at G0, did not settle at G1; at G2 rule 1 is 3.69 mm and 19.97 mm | FAIL | the force limit is per axis: 1.41 to 1.74 times 400 N at every grid point |
| Box3D v0.1.0 | FAIL | 10 cubes pass at all three. 20 cubes settle and fail rule 1 at all three: 6.3 mm at best | FAIL | the motor joint fails part C in one case of six (two opposing grabbers: 2.7 to 3.1 J); the distance joint fails part C |
| This engine (MODEL, not a run) | expected FAIL | 20 cubes tip and do not settle (D-023). 10 cubes settle; the corrected runs are not modelled | not known | parts B and C pass in the model; A is the design; D is not modelled |

Both tests were run twice on every engine; the recorded numbers are the same both times.
The gate check stayed GREEN with `tools/comparison` in place: the folder is outside the
engine's workspace.

### 4. The re-check of the gate items (item 4), on commit 7a2fc52

**4a. Format, lint, tests, wasm32** (`logs/part-b/4-g21-commands.txt`):

```
$ cargo fmt --all --check
exit code: 0
$ cargo clippy --workspace --all-targets --locked -- -D warnings
exit code: 0
$ cargo test --workspace --locked --no-fail-fast
(16 times) test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
exit code: 0
$ cargo test --workspace --locked --no-fail-fast --release
(16 times) test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
exit code: 0
$ cargo build -p phys_wasm --target wasm32-unknown-unknown --locked
exit code: 0
$ git remote -v
(no output: no remote)
```

The layout and every `lib.rs` are in `logs/part-b/4-g21-layout.txt`. The seven crates have
one source file each, 8 to 14 lines, all of it a doc comment (and
`#![forbid(unsafe_code)]` in the five core crates).

**4b. The gate's self-test** (`logs/part-b/4-g22-selftest.txt`):

```
$ python -I tools/gate/selftest.py
...
37/37 checks passed
exit code: 0
```

**4c. The lint list and a HashMap** (`logs/part-b/4-g24-hashmap.txt`; a throwaway copy of
commit 7a2fc52 made with `git archive`):

```
$ sha256sum tools/gate/core-clippy.toml crates/*/clippy.toml
e292579f...092decdf  (the same hash, six times)
$ grep -c "forbid(unsafe_code)" crates/*/src/lib.rs
1 in each of the five core crates; 0 in phys_ffi and phys_wasm
$ (copy, unchanged) cargo clippy --workspace --all-targets --locked -- -D warnings
exit code: 0
$ (copy, a HashMap added to crates/phys_math/src/lib.rs) the same command
error: use of a disallowed type `std::collections::HashMap`
error: could not compile `phys_math` (lib) due to 2 previous errors
exit code: 101
(the same for phys_collision, phys_dynamics, phys_world and phys_toolkit: exit code 101)
$ (copy, probes removed) the same command
exit code: 0
```

**4d. The acceptance package** (`logs/part-b/4-g26-and-others.txt`): `cargo metadata` lists
its dependencies as `phys_collision`, `phys_dynamics`, `phys_ffi`, `phys_math`,
`phys_toolkit`, `phys_world` and `proptest`, all of kind "dev". The licence field is
"MIT OR Apache-2.0" for the seven crates and empty for `phys_acceptance` (block 3 of the
patch). `tools/guard/protect_files.py` has 96 lines: the patch is not applied.

### The gate check

Run on the final state of this run, with this file and `docs/STATUS.md` as they are now
(`logs/part-b/5-gate-check.txt`). The whole output:

```
$ python -I tools/gate/gate.py check --phase 2 --type build
  running format: cargo fmt --all --check
  running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
  running workspace-tests: cargo test --workspace --locked --no-fail-fast

VERDICT: GREEN
Lock code: 125ec7d06695
exit code: 0
```

I ran `check` only. The gate's other commands are yours.

## Files changed in this run

- New: `LICENSE-MIT`, `LICENSE-APACHE`; `docs/phases/phase-02/P02-guard.patch`,
  `docs/phases/phase-02/guard-tests/` (4 files), `docs/phases/phase-02/G2.7-RESULTS.md`;
  `tools/comparison/` (README, `build_cpp.bat`, `kt/` with 5 Python files, `rapier/`,
  `jolt/`, `box3d/`, `results/` with 8 files).
- Changed: `Cargo.toml` and the seven `crates/*/Cargo.toml` (licence; the lint in five);
  `README.md` (the licence section only); `docs/DECISIONS.md` (D-026's approval line, D-027
  to D-030); `docs/STATUS.md`; `docs/research/BRIEF_CHANGES.md` (BC-38); this file.
- Not changed by the run: every locked file. (`tools/gate/protected.lock.json` changed in
  your own commit 822ad00, your lock before part B.) No engine source: there is none.

## Plain-language explanation

**The main idea.** Before any engine code is written, this part of Phase 2 asked two
questions. First: can the guard really keep Claude Code away from the files you locked? It
could not, for anything typed into a shell. The run measured that, wrote a fix for you to
apply, and says plainly what even the fix cannot stop; the lock check is what finally tells
you whether a locked file changed. Second: do the two things this project hopes to do better
than others already work in other engines? Two tests were fixed in advance for that. One
stacks 10 and 20 heavy cubes and keeps overwriting each cube's state with a slightly rounded
copy, as a network would. The other lets up to four "players" pull one cube with a limited
force. Three engines were run on both. None passes either test. That keeps both ideas alive,
but it does not show that this engine will do better: it does not exist yet, and its own
paper model fails the 20-cube stack too.

Three questions to check your understanding:

1. Why does "no outside engine passed KT-2" not mean that this engine has an advantage on
   stacks? (Its own model fails the same 20-cube run, and two outside engines already pass
   the 10-cube run.)
2. Jolt's and one of Rapier's grabbers failed the force-limit check by a factor of 1.41 to
   1.73. Where does that number come from? (The limit is applied to each axis on its own,
   so a diagonal pull adds up: the square root of 2 or of 3.)
3. After you apply the guard patch, what still tells you that a locked file was changed by
   a script the guard could not read? (The gate's lock check: it compares the hash of
   every locked file, whatever changed it.)
