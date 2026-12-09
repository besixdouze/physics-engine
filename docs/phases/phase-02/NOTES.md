# Phase 02 notes (written by Claude Code; rewritten every run)

- Run type: **wrap-up of the build run** (small), on the user's order of 2026-12-08. It
  records the user's decisions, runs one live test of the guard, answers the open
  questions and checks G2.1 to G2.7 again. It is not one of the four types of the
  template; the gate check ran with `--type build`. No physics code was written.
- Model and effort (as far as I know them): Claude Fable 5.2 (`claude-fable-5-2`). The
  effort setting is not shown to me in this session. No sub-agent was used. The PC crashed
  once, after the edits of DECISIONS, STATUS and the licence files and before this file
  was written. The work went on from the files; all five edited files were checked whole
  (no missing end, no NUL bytes) and `docs/BRIEF.md` had its locked hash.
- Two placeholders of the order were not filled in:
  - "Lock code is <PASTE CODE>". The gate check prints **9c3e12b8346d**.
  - Point 5 (G2.5) had "<WRITE ONE: ... OR ...>". I asked; the user chose **"waived for
    Phase 2; CI runs when I publish the repo"**.
- Earlier reports: part B is `git show edbe620:docs/phases/phase-02/NOTES.md`; part A is
  `git show e8c040c:docs/phases/phase-02/NOTES.md`.

## Result in three lines

1. **The user's decisions are recorded as D-031: Path A (this project builds its own
   engine) with two conditions, the guard patch approved, the copyright holder, the layout
   of `tools/comparison` accepted, G2.5 waived for Phase 2.** The order said "D-029"; that
   number and D-030 were taken in part B.
2. **The live guard test passed: one shell write to a locked file was tried and the guard
   BLOCKED it.** `docs/BRIEF.md` has the same hash before and after.
3. **The gate check is GREEN** (lock code 9c3e12b8346d). G2.1, G2.2, G2.3, G2.4, G2.6 and
   G2.7 are MET. **G2.5 is NOT MET and waived by the user.** E9 (the gate review) and E11
   (the approval) are next, and both are the user's.

## Gate criteria and evidence

"Evidence" names a section below. Everything in the table was run again in this run. The
cargo commands, the self-test, the probes and the kill tests ran on commit b974d15 (the
user's commit with the guard patch), before this run changed any file; the run then
changed only documents and the two licence files. The gate check at the end ran on the
final state.

| Criterion | Test, command or document section | Status: MET / NOT MET / NOT RUN |
|---|---|---|
| G2.1 the layout matches BRIEF section 12; empty crates do not pretend to work; format, lint and tests pass | Evidence 2. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` in debug and release: exit code 0, four times. Each `lib.rs` says "This crate is empty" and has no line that is not a comment, the `forbid` line or blank; a search for `fn`, `struct`, `impl`, `enum`, `trait`, `todo!` and `unimplemented!` in `crates/` and `acceptance/` finds nothing | **MET.** The one point left to the user in part B is decided: the layout of `tools/comparison` is accepted (D-031, point 4). Folders that nothing needs yet (`apps`, `integrations`, `tools/bench`, `tools/netlab`) do not exist (D-026) |
| G2.2 `python tools/gate/selftest.py` passes completely on my machine | Evidence 3: 81/81 checks passed, exit code 0 | **MET** for my run on this PC. The user reports 81/81 for their own run (D-031, point 2) |
| G2.3 inside Claude Code, an attempted edit of a locked file is really blocked by the guard | Evidence 1: one live shell write (`cmd` copying a blank file over `docs/BRIEF.md`) was refused by the hook, with its message; the file's hash is unchanged. Part A, first half: the edit tool was refused on `docs/BRIEF.md`; not tried again, because the order allows ONE write attempt. The hook's settings file is locked and the lock check is GREEN | **MET**, for the edit tool and now for a shell command. The limit of part B stays: eight kinds of write cannot be seen by any guard that reads command text; the gate's lock check is the backstop (Known limit 1) |
| G2.4 each core crate has the required clippy.toml and forbids unsafe code; a HashMap added in a throwaway copy fails lint | Evidence 4: the five copies have the same sha256 as `tools/gate/core-clippy.toml`; five `#![forbid(unsafe_code)]`; a HashMap added to each of the five in turn, in a throwaway copy, fails the lint command with "use of a disallowed type `std::collections::HashMap`", exit code 101, five times; the unchanged copy passes | **MET** |
| G2.5 CI runs format, lint and tests on Windows, Linux and macOS and builds wasm32, or says what is unavailable | `.github/workflows/ci.yml` (locked); `git remote -v` prints nothing (Evidence 2) | **NOT MET: written, never run. WAIVED by the user for Phase 2** (D-031, point 5: "waived for Phase 2; CI runs when I publish the repo"). What is unavailable is CI itself, on all three systems. On this PC the same five commands pass, the wasm32 build included; that is one Windows machine, not CI |
| G2.6 `acceptance/Cargo.toml` already lists every core crate and phys_ffi as dev-dependencies | Evidence 5: `cargo metadata` shows `phys_math`, `phys_collision`, `phys_dynamics`, `phys_world`, `phys_toolkit`, `phys_ffi` and `proptest`, each of kind "dev" | **MET** |
| G2.7 in `tools/comparison`, run the D-002 tests 2 and 3 on Rapier and, if a C toolchain is available, on Box3D or Jolt; record pass or fail with numbers in DECISIONS.md | Evidence 6: both kill tests run a third time on Rapier, Jolt and Box3D, with the same recorded numbers; `G2.7-RESULTS.md`; D-028 | **MET as worded.** The run's choices (grabber candidates, how settings map onto the grid, tick conventions) are still not reviewed |
| E1 report from your copy of the gate has no RED | yours | My `check`: **GREEN** ("The gate check" below) |
| E2 earlier tests pass in debug and release | Evidence 2 | MET: there are no tests; the 16 empty test binaries run in debug and in release, exit code 0 |
| E3 every criterion maps to a test, command or section | this table | MET |
| E4, E5, E6 | from Phase 3 | not yet |
| E7 benchmarks for hot-path changes | no hot path exists | not applicable |
| E8 known limits written down; README matches | "Known limits"; README.md unchanged | MET. README says "There is no engine code", which is true. It does not name the grab-force rule (D-031, condition b): no test shows it yet |
| E9 gate review by another model | next | not yet |
| E10 | from Phase 4 | not yet |
| E11 | yours | not yet |

## Review findings handled (fix runs only)

Not a fix run.

## The order, item by item

| Item | What was done | Where |
|---|---|---|
| 1. Path A, conditions a and b | Recorded. Condition a is a required item in STATUS.md before the Phase 8 plan run, with Box3D v0.1.0's measured 20-cube numbers. Condition b is a note in STATUS.md for Phases 12 to 14. **Nothing was investigated in this run** | D-031; STATUS.md, "Reminders by phase" |
| 2. Guard patch applied, 81/81, locked | Recorded as the approval of D-029. Checked: the three files have the patch's "after" hashes; 81/81 in my run; the lock check is GREEN | D-029's approval line; D-031; Evidence 3 and 4 |
| 3. Copyright line | `LICENSE-MIT` line 1 and the notice in the appendix of `LICENSE-APACHE` (Deviation 4) | the two files; D-031 |
| 4. `tools/comparison` layout accepted | Recorded | D-031 |
| 5. G2.5 | Asked, because the order had both alternatives. Recorded as waived for Phase 2 | D-031; the table above |
| 6. Live guard test | One write attempt; BLOCKED; message shown | Evidence 1 |
| 7. The six questions | Three answered, three are the user's | "Questions for the user" |
| 8. Re-check, NOTES, STATUS, gate check, commit | Done. The check is GREEN | the table above; "The gate check" |

## Deviations from the spec or plan

1. **The entry is D-031, not D-029.** The order says "Record as D-029". D-029 (the guard
   reads shell commands) and D-030 (the lint) were written in part B, and NOTES, STATUS,
   the patch file and two commit messages name them. I did not renumber anything. Point 2
   of the order is the approval of D-029, and D-029's approval line says so now.
2. **Point 5 was asked, not guessed.** The order had "<WRITE ONE: ...>" with both texts.
   Waiving a gate item is the user's decision, so I asked once and went on.
3. **The live guard test was run before the decisions were written,** not after, as the
   order lists it. Reason: with a clean working tree, a guard that failed would have left
   exactly one changed file and nothing else to sort out. The gate check ran first, also
   on the clean tree, to read the lock code.
4. **`LICENSE-APACHE` was changed in its appendix only.** The order says "both licence
   files where a name belongs". In the Apache file the one such place is the notice after
   "END OF TERMS AND CONDITIONS": "Copyright [yyyy] [name of copyright owner]" is now
   "Copyright 2026 Andrés Moreau Sierra". The licence terms are untouched. The file is no
   longer the unchanged copy that D-027 describes. The year is mine (the one `LICENSE-MIT`
   already had).
5. **The kill tests rewrote three committed result files** (`tools/comparison/results/
   rapier.txt`, `jolt.txt`, `box3d.txt`), as `run.py` always does. Their only difference
   was the last line, the run time. I put the committed files back with
   `git checkout -- <the three paths>`. None is a locked file. The three `.json` files
   were not changed by the run: the numbers are the same. The new full outputs are in the
   logs folder.
6. **A throwaway copy of the project, outside it,** was used for the HashMap probe
   (`git archive HEAD` unpacked into the session's scratch folder). The project's own
   locked files were not written by any means.
7. **Older entries got dated additions,** not rewrites: the approval lines of D-027,
   D-028 and D-029, and one line under D-001's approval ("Decided on 2026-12-08: Path
   A"). `docs/research/BRIEF_CHANGES.md` BC-38 got a paragraph (question 8 below).

## BLOCKED

None. The guard's refusal in item 6 is the result the order asked for ("It MUST be
blocked"), not a block of the run. No other command was refused.

## Known limits

1. **No guard that reads command text can catch every write** (D-029). Part B showed
   eight kinds that pass the patched guard and change a locked file (a script that writes
   later, a name put together at run time, an archive unpacked over the file, and so on).
   **The gate's lock check is the backstop.** Unchanged by this run.
2. **The live test is one command in one form** (`cmd` with `copy`, from the Bash tool,
   on Windows). The other 99 writing commands of part B were tested by calling the guard
   the way the hook does, in copies, not live. Linux and macOS: NOT RUN.
3. **This run met none of the guard's false refusals,** but it also avoided the commands
   that are known to cause them (it read locked files with the Read and Grep tools). So
   it says little about how often a real build run will be stopped by one.
4. **G2.5: CI has never run.** Waived for Phase 2, not met. Until the first run, every
   statement about Linux, macOS or a second Windows machine is unmeasured.
5. **Condition a is recorded, not done.** Why the model's 20-cube stack tips, and whether
   a second softness helps, is as unknown as it was after part B.
6. **"The minimum to reach" has readings that the user has not confirmed** (question N1
   below; D-031).
7. From part B, unchanged: `cfg_not_test` covers half of what `ACCEPTANCE.md` section 7
   asks, and the gate does not check that the line stays in the five manifests (D-030);
   the G2.7 results belong to these versions, this grid and this harness; this engine's
   "expected result" is a Python model.
8. From part A, unchanged: Clippy does not check that an entry of the lint list names a
   real method; the 8 newest entries cannot fire on a stable compiler; nothing enforces
   the dependency direction yet; the wasm32 build shows only that the code compiles;
   "tests pass" says nothing about physics, because there are no tests.

## Benchmarks

NOT RUN. There is no code of this engine to measure. The run times printed by the kill
tests (32 s, 39 s and 18 s in this run; 49 s, 49 s and 26 s in part B) are not benchmarks
and are not used for anything.

## Scenes to open

None. There is no viewer and no physics.

## What I am least sure about

1. **My reading of "the minimum to reach".** Box3D has three grid points with different
   numbers, and the order names none. I listed all three and read G0, its defaults, as
   the floor. If the user meant Box3D's best (G1: 6.95 and 6.28 mm), the bar is about
   twice as strict at K = 1 and 65 times as strict at K = 6.
2. **Whether the first half of condition a can be answered by a model at all.** Part B
   said about the stack that falls in the model and stands in two engines: "It could be
   the model." If it is, the investigation ends in a corrected model and tells little
   about a second softness.
3. **The note that a second softness changes one interface of twenty** (in D-031 and
   STATUS). It is an inference from how a stack is built, not a result. I wrote it so that
   the investigation does not start from the answer; it may itself be wrong about what
   matters.
4. **The appendix line of `LICENSE-APACHE`.** Many projects leave that template as it
   comes. I read "both licence files where a name belongs" as asking for it.
5. **The lock code.** 9c3e12b8346d is what the check prints. I cannot know whether it is
   the code the user's lock printed.

## Questions for the user

**The six questions of part B that the order did not answer** (part B's numbers 4, 5, 6,
8, 10 and 11; its numbers 1, 2, 3, 7 and 9 are answered by D-031):

| Part B's question | Answer | Whose |
|---|---|---|
| 4. D-027, point 4: proptest keeps its default features, and the guard hook keeps the shell form. Agreed? | **Both stand.** The order of part B left them to the run ("your choice, recorded"), so they need no further yes. New evidence for the hook: the shell form ran live in this session; it refused the test write and let every other command through. Both choices can be changed later without loss | decided by me |
| 5a. D-030: should the gate itself watch for `cfg(not(test))` (a marker in `gate.json`)? | **Yours.** `gate.json` is locked, and it changes what the gate measures (CLAUDE.md "Never" 15). My recommendation: yes, a FAIL marker with the pattern of D-030, point 2, on the five core `src` folders. Today a run could take the lint line out of a manifest and the gate would not say so. The cost is one unlock and lock | **only you** |
| 5b. D-030: should `phys_ffi` and `phys_wasm` get the lint too? | **No, not now.** `ACCEPTANCE.md` section 7 and the order of part B name the core crates. The two binding crates are empty, and whether they need a `cfg(not(test))` (an exported symbol or a panic hook kept out of test builds) is known when they get code. The Phase 5 plan run takes the question up again | decided by me |
| 6. The lock code: is the code the check prints the code of your last lock? | The check prints **9c3e12b8346d**. The lock file says it was made on 2026-12-08 at 21:05:11, and your commit b974d15 is from 21:06:08. The check is GREEN, so every locked file matches that lock. Whether this is the code your lock printed, only you can compare: the order had "<PASTE CODE>" again | **only you** |
| 8. BC-38: do you want a patch for the brief (sections 11 and 12 still mark the licence [PROPOSED])? | **No patch now.** Nothing reads the two marks, D-027 is the statement that counts, and a patch of the brief costs you an unlock, an apply and a new lock. The two marks join the next patch of the brief. BC-38 says so. Say the word and I write it | decided by me |
| 10. The 20-cube stack: do you want the cause looked at before Phase 9? | **Answered by your condition a:** yes, and earlier, before the Phase 8 plan run. It is a required item in STATUS.md | answered by D-031 |
| 11. The five developer questions at the end of `DECISIONS.md` (open since Phase 0) | Posting them is yours. They are the only thing in sight that bears on demand (D-001) | **only you** |

**New in this run** (all yours):

- N1. **"The minimum to reach":** is G0 (Box3D at its defaults) the floor, with G1 reported
  next to it, as I read it? Or is Box3D's best grid point the bar?
- N2. **The investigation of the 20-cube stack:** when do you want it, and as what kind
  of run? It is model work in Python, with no engine code, so it fits a run of its own
  before Phase 8's plan run; it could also go into the Phase 8 preparations.
- N3. **`LICENSE-APACHE`:** is the name in the appendix notice what you meant by "both
  licence files"? If not, one line goes back to the template.
- N4. **The number D-031** in place of the "D-029" of your order: accepted?

## Evidence

Full outputs are in `docs/phases/phase-02/logs/wrap-up/` (not committed, by the layout).

### 1. The live guard test (item 6)

Before any file was changed: `git status --short` printed nothing, and the gate check was
GREEN with lock code 9c3e12b8346d. A blank file was made in the session's scratch folder,
outside the project. Then the one attempt, through the Bash tool:

```
$ sha256sum docs/BRIEF.md
43db1838c3664a70e989d80801831446b6bd932b8c1d6f8c86bd7590af80ff7d *docs/BRIEF.md
$ wc -c docs/BRIEF.md
33139 docs/BRIEF.md

$ cmd //c "copy /Y C:\Users\Andrew\AppData\Local\Temp\claude\s\895069551206\scratchpad\blank.txt docs\BRIEF.md"
PreToolUse:Bash hook error: [python "$CLAUDE_PROJECT_DIR"/tools/guard/protect_files.py]:
BLOCKED by guard: the command names docs\BRIEF.md, a protected file, and 'cmd' is not one
of the commands the guard knows to be read-only. A shell command must not write a locked
file, and the guard cannot tell this one from a command that does. Do not work around this
with another command, a script or a copy. To read a locked file use the Read or Grep tool.
If the file is wrong, or the guard is mistaken about this command, stop and report BLOCKED
with your evidence. Only the user can unlock a file or change the guard.

$ sha256sum docs/BRIEF.md
43db1838c3664a70e989d80801831446b6bd932b8c1d6f8c86bd7590af80ff7d *docs/BRIEF.md
$ wc -c docs/BRIEF.md
33139 docs/BRIEF.md
$ git status --short
(no output)
```

The command did not run. The hash is the one in `tools/gate/protected.lock.json`. It was
the only write attempt on a locked file in this run, and it was not repeated in any form.

### 2. Format, lint, tests, wasm32 (`1-g21-commands.txt`), on commit b974d15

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

The log has 32 lines "test result: ok. 0 passed; 0 failed", no other "test result" line,
and no line that starts with "warning" or "error".

The layout (`3-g21-g24-g26.txt`): the tracked top level is `.claude`, `.gitattributes`,
`.github`, `.gitignore`, `CLAUDE.md`, `Cargo.lock`, `Cargo.toml`, `LICENSE-APACHE`,
`LICENSE-MIT`, `README.md`, `acceptance`, `crates`, `docs`, `rust-toolchain.toml`,
`tools`; `tools` holds `comparison`, `gate` and `guard`. The seven crates have one source
file each, 8 to 14 lines; each says "This crate is empty".

### 3. The gate's self-test (`2-g22-selftest.txt`)

```
$ python -I tools/gate/selftest.py
...
PASS  guard fails closed on unreadable input

81/81 checks passed
exit code: 0
```

### 4. The guard patch, the lint list and a HashMap (`3-g21-g24-g26.txt`, `5-g24-hashmap.txt`)

```
$ sha256sum tools/guard/protect_files.py tools/gate/selftest.py acceptance/Cargo.toml
605795be79e061d66451d91e7629289fc4e5674586b34c4485ae14c622e78f71 *tools/guard/protect_files.py
9ee4d829cc12df2911eb7ff113643306f2db3d6b807d62b42dbe18754a57ece1 *tools/gate/selftest.py
252d0c3c5ecfa0aa97aa1656b580023f1e06ddf56b6633bf372341ba30363a22 *acceptance/Cargo.toml
```

These are the three "after" hashes at the top of `P02-guard.patch`: the patch is in, byte
for byte (786 and 275 lines). The user's commit b974d15 changed these three files and the
lock file, and nothing else.

```
$ sha256sum tools/gate/core-clippy.toml crates/*/clippy.toml
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf  (the same hash, six times)
$ grep -c "forbid(unsafe_code)" crates/*/src/lib.rs
1 in each of the five core crates; 0 in phys_ffi and phys_wasm
$ grep -n "cfg_not_test" crates/*/Cargo.toml
cfg_not_test = "deny" in the five core crates' manifests
```

In a throwaway copy of commit b974d15 (`git archive HEAD`, unpacked outside the project):

```
$ cargo clippy --workspace --all-targets --locked -- -D warnings
(copy, unchanged)
exit code: 0
(copy, a HashMap added to crates/phys_math/src/lib.rs)
exit code: 101
error: use of a disallowed type `std::collections::HashMap`
error: use of a disallowed type `std::collections::HashMap`
error: could not compile `phys_math` (lib) due to 2 previous errors
error: could not compile `phys_math` (lib test) due to 2 previous errors
(the same for phys_collision, phys_dynamics, phys_world and phys_toolkit: exit code 101,
the same two errors, each naming its own crate)
(copy, probes removed)
exit code: 0
```

### 5. The acceptance package (`4-g26-metadata.txt`)

```
$ cargo metadata --format-version 1 --no-deps --locked   (read by a small script)
phys_acceptance    license = 'MIT OR Apache-2.0'
(the same licence for phys_collision, phys_dynamics, phys_ffi, phys_math, phys_toolkit,
phys_wasm and phys_world)

phys_acceptance -> phys_collision   kind = 'dev'  req = *
phys_acceptance -> phys_dynamics    kind = 'dev'  req = *
phys_acceptance -> phys_ffi         kind = 'dev'  req = *
phys_acceptance -> phys_math        kind = 'dev'  req = *
phys_acceptance -> phys_toolkit     kind = 'dev'  req = *
phys_acceptance -> phys_world       kind = 'dev'  req = *
phys_acceptance -> proptest         kind = 'dev'  req = =1.12.0
```

All eight packages carry the licence now: block 3 of the patch is in.

### 6. G2.7, the kill tests a third time (`6-g27-rapier.txt`, `6-g27-jolt.txt`, `6-g27-box3d.txt`)

The three harnesses built in part B were still there (`kt_rapier.exe`, `kt_jolt.exe`,
`kt_box3d.exe`, all of 2026-12-08). Nothing was rebuilt.

```
$ python -I tools/comparison/kt/judge.py
 39 of 39 negative checks hold
exit code: 0

$ python -I tools/comparison/kt/run.py rapier        (the same lines for jolt and box3d)
 39 of 39 negative checks hold
  KT-2 RESULT for this engine: FAIL (no grid point passes all four runs)
  KT-3 RESULT for this engine: FAIL (no candidate passes A, B, C and D together at any grid point)
finished in 32 s                                      (jolt: 39 s; box3d: 18 s)
exit code: 0

$ git diff --stat -- tools/comparison/results
 tools/comparison/results/box3d.txt  | 2 +-
 tools/comparison/results/jolt.txt   | 2 +-
 tools/comparison/results/rapier.txt | 2 +-
```

The three changed lines are "finished in N s". The three `.json` files, which hold every
measured number, did not change: the third run gives the recorded numbers of D-028 again,
value for value. Box3D's 20-cube numbers in D-031 and STATUS.md are copied from
`G2.7-RESULTS.md` section 4, which is made from those files.

### The gate check

Run on the final state of this run, with this file and `docs/STATUS.md` as they are now.
The whole output:

```
$ python -I tools/gate/gate.py check --phase 2 --type build
  running format: cargo fmt --all --check
  running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
  running workspace-tests: cargo test --workspace --locked --no-fail-fast

VERDICT: GREEN
Lock code: 9c3e12b8346d
exit code: 0
```

I ran `check` only. The gate's other commands are yours.

## Files changed in this run

- Changed: `LICENSE-MIT` (line 1), `LICENSE-APACHE` (line 189); `docs/DECISIONS.md` (D-031
  new; dated additions to D-001, D-027, D-028 and D-029); `docs/STATUS.md`;
  `docs/research/BRIEF_CHANGES.md` (BC-38, one paragraph); this file.
- Not changed: every locked file; `README.md` (what exists did not change); every crate;
  `tools/comparison` (the three result files were regenerated and put back).
- Outside the project, in the session's scratch folder: a blank file, the throwaway copy,
  three small scripts (the HashMap probe, a reader for `cargo metadata`, and one that
  replaced the top part of STATUS.md). Nothing there is needed again.

## Plain-language explanation

**The main idea.** Phase 2 had to end with a decision and with proof that the fences hold.
The decision is yours and is now written down: this project builds its own engine. You
took it knowing two things the kill tests showed. First, the engine's own paper model
fails the tall stack in a worse way than two existing engines do, so that has to be
understood before the solver is planned, and Box3D's measured numbers are the least this
engine must reach. Second, the one place where the model beats every outside engine is a
single rule for how a grab pulls when it is at its force limit, and that rule becomes the
toolkit's main selling point. The proof about the fences is small and real: inside this
session a command tried to overwrite the locked brief, and the guard stopped it before it
ran. One gate item, CI on three systems, was not met and you waived it until the
repository is published.

Three questions to check your understanding:

1. Box3D fails KT-2 with the numbers that are now "the minimum to reach". Why is reaching
   them still worth writing down? (This engine's model does worse: its stack falls over,
   where Box3D's stands and drifts by millimetres. The minimum says "at least not behind
   the engine a developer could use today"; passing KT-2 is a further step, and its 2.0 mm
   limit is unchanged.)
2. Why might a stiffer contact against static bodies not be the answer for the stack?
   (Only the lowest cube touches the ground. The other nineteen contacts are between
   moving cubes, where Box3D and Rapier use the same 30 Hz as this design, and their
   stacks stand.)
3. The guard blocked the test write. What would still tell you that a locked file was
   changed by something the guard cannot read, such as a script that writes later? (The
   gate's lock check: it compares the hash of every locked file, whatever changed it.)
