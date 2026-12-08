# Phase 02 notes (written by Claude Code; rewritten every run)

- Run type: **build, part A** (scaffold and guardrails; no physics code), on the user's two
  orders of 2026-12-08. The run has two halves:
  - **First half.** It did the work and then stopped on a guard block, as the order said
    it must. Its report is `git show 709545e:docs/phases/phase-02/NOTES.md`.
  - **Second half** (this text). After the user had installed the C++ build tools,
    applied the patch for the locked files, locked and committed (709545e). It reran the
    commands, redid the HashMap check, re-checked the gate items and finished the
    documents.
- Model and effort (as far as I know them): Claude Fable 5.2 (`claude-fable-5-2`), effort
  80. No sub-agent was used. The conversation was summarized once in the first half.
- The second order says "new lock code is <PASTE CODE>": the code itself did not arrive.
  The gate check prints 5912c359291d.

## Result in three lines

1. **Part A is done.** The toolchain is pinned, the workspace of eight empty packages
   builds, and on the final state all four ordered commands pass. G2.1, G2.2, G2.3, G2.4
   and G2.6 are MET. G2.5 is "written, not run".
2. **The gate check is RED, for one reason:** the five copies of the lint list were
   changed after your lock (by the copy command you gave). They are identical to the
   locked list. The RED goes away when you lock again.
3. **Not in this run:** G2.7 (part B). **Open:** D-026 and seven questions below.

## Gate criteria and evidence

"Evidence" names a section below. G2.7 is not in this run.

| Criterion | Test, command or document section | Status: MET / NOT MET / CANNOT TELL / NOT RUN |
|---|---|---|
| G2.1 layout matches BRIEF 12; empty crates do not pretend to work; format, lint and tests pass | Layout: `Cargo.toml`, D-026. Honesty: every `lib.rs` is one doc comment that says "empty" (plus `#![forbid(unsafe_code)]` in the five core crates); no function, no type. Evidence 4 | **MET.** Layout: matches for what exists (the seven crates and `acceptance`; folders that nothing needs yet are not created, D-026 item 10). Format, lint and tests pass, with the commands as ordered and inside the gate check. There are no tests yet: "passes" means 16 test binaries with 0 tests each |
| G2.2 `python tools/gate/selftest.py` passes completely on my machine | Evidence 5a | **MET** for my two runs on this PC: 37/37, exit code 0, in both halves. `ACCEPTANCE.md` section 4 says "you run it": your own run is yours |
| G2.3 an attempted edit of a locked file is really blocked | Evidence 5b | **MET.** First half: the edit tool was refused on `docs/BRIEF.md`; the hash is unchanged, then and now. Not tried again in the second half (a guard block stops the run); the guard script and the hook settings are unchanged since |
| G2.4 each core crate has the required clippy.toml and forbids unsafe code; a HashMap in a throwaway copy fails lint | Evidence 5c and "G2.4, more" | **MET.** Five copies byte-identical to the locked list with 74 methods; five `#![forbid(unsafe_code)]`; a HashMap fails the full lint command in each of the five |
| G2.5 CI runs format, lint and tests on Windows, Linux and macOS and builds wasm32, or says what is unavailable | `.github/workflows/ci.yml`; "Step 4: CI" | **NOT MET: written, not run.** Missing: a GitHub repository (the project has no git remote), a push (yours), a first run. No run link exists |
| G2.6 `acceptance/Cargo.toml` lists every core crate and phys_ffi as dev-dependencies | `acceptance/Cargo.toml`; Evidence 2 | **MET.** The package now builds and its (empty) test binary runs on this PC |
| G2.7 | part B | NOT RUN (by the order) |
| E1 report from your copy of the gate has no RED | yours | My `check`: **RED**, one item: "Locked files were modified" (the five copies). "The gate check" below |
| E2 earlier tests pass in debug and release | Evidence 4 | MET: there are no tests; the 16 empty test binaries run in debug and in release, exit code 0 |
| E3 every criterion maps to a test, command or section | this table | MET for G2.1 to G2.6 |
| E4, E5, E6 | from Phase 3 | not yet |
| E7 benchmarks for hot-path changes | no hot path exists | not applicable |
| E8 known limits written down; README matches | "Known limits"; README.md unchanged | MET. README says "There is no engine code", which is true, and by its own rule lists only work that passed its phase gate |
| E9 gate review by another model | after part B | not yet |
| E10 | from Phase 4 | not yet |
| E11 | yours | not yet |

## Deviations from the spec or plan

1. **The run was done in two halves,** with a stop in between (BLOCKED 1, closed).
2. **The new lint list was copied into five locked files with a shell command.** Your
   second order said "copy the new tools/gate/core-clippy.toml unchanged into each core
   crate's clippy.toml now". Your lock of 709545e had recorded the five files with the
   old list, so they were locked, and the guard refuses my edit tools on locked files.
   Its message also says: "Do not work around this with shell commands, copies or config
   changes." What happened then, in order:
   - I did not try the edit and did not copy. I wrote BLOCKED 3 and asked you.
   - You answered "I copied them and locked". The disk did not show it: the five files
     had the old hash and the file date 10:52, and the lock file was the one of 11:29.
   - I asked again. You closed the question and typed the copy command:
     `for %c in (phys_math phys_collision phys_dynamics phys_world phys_toolkit) do copy /Y tools\gate\core-clippy.toml crates\%c\clippy.toml`
   - I took that as your order to run it, and ran it as typed (through `cmd`, from the
     project folder). Evidence 0b.
   So the change of five locked files was made by me, through the shell, on your typed
   command. The gate shows it: "Locked files were modified". If you meant to run the
   command yourself, the result is the same five files, and
   `git checkout 709545e -- crates/*/clippy.toml` undoes it.
3. **The seven crates declare no dependencies on each other.** Cargo 1.100.1 warns about
   a dependency that is declared and not used, and an empty crate uses none. The allowed
   direction is a comment in each `Cargo.toml`. D-026 item 3.
4. **Tests beyond the orders,** all in throwaway copies outside the project: every one of
   the 70 callable entries of the list used once; an `unsafe` block in each core crate;
   two controls for the deferred entries; the deferred entries with unstable features
   forced on; a scan of the installed Rust documentation; the Clippy lint `cfg_not_test`
   (question 2).
5. **CI has one step the prompt does not list:** the tests in release as well (E2).
6. **rustup installed the pinned toolchain by itself** in the first half, on the first
   command in the project folder ("warn: the missing active toolchain
   `1.100.1-x86_64-pc-windows-msvc` has been auto-installed"). It is the same compiler
   build as your `stable`, in a second folder.
7. **Downloads** (first half): the 50 third-party packages of `Cargo.lock` from
   crates.io; four pages of the Claude Code documentation; the tags of two GitHub
   actions. Nothing was installed by me.
8. **`cargo clean` ran once** in the second half, before the final lint, so that every
   crate was linted again with the new list and not taken from the cache.
9. **The Phase 1 text-check script no longer runs to its end** ("Known limits", 8).

## BLOCKED

None open. Three came up in part A; all are closed.

1. **The guard refused a shell command (first half). Closed: you wrote "The guard stop
   was handled correctly; that command is not needed."** The command was read-only (git
   tags, last commits, `git status`, and a `grep` over `tools/guard/protect_files.py`).
   Its search pattern contained the name of your trusted gate folder. The answer:
   `BLOCKED by guard: the user's trusted gate folder is off limits.` Nothing ran; I did
   not retry; the run stopped. The command word for word is in the first half's report
   (`git show 709545e:docs/phases/phase-02/NOTES.md`). **Your rule since: that name is
   never put in any command, not even in a search pattern.** It is in `docs/STATUS.md`.
2. **No MSVC linker. Closed by your install** of the Visual Studio Build Tools ("Desktop
   development with C++"). `vswhere` now finds the C++ x86/x64 tools and the CMake
   component under `Microsoft Visual Studio\18\BuildTools`, and `Windows Kits\10\Lib` has
   `10.0.26100.0`. In the first half `cargo clippy --workspace` and
   `cargo test --workspace` failed with "linker `link.exe` not found". Both pass now.
3. **The five copies of the lint list were locked with the old content. Closed by the
   copy command you gave** (Deviation 2). What is left of it is yours: lock again.

## Known limits

1. **The CI file has never run.** UNVERIFIED: that the YAML is valid (no parser on this
   PC read it); that the two actions work as used (`actions/checkout` v7.0.1 and
   `actions/setup-python` v7.1.0, pinned to the commit hashes that `git ls-remote --tags`
   returned on 2026-12-08; I did not read their release notes); that the runners offer
   Python 3.15. You have locked the file as it is.
2. **Clippy does not check that an `f32::` or `f64::` entry of the lint list names a real
   method.** A misspelt entry would be accepted in silence (Evidence 3). Only a test that
   calls each entry shows that the list works. This run did that by hand. No test in the
   project repeats it; one Phase 3 test in `ACCEPTANCE.md` has a negative check that
   calls `f32::sin` once.
3. **The 8 new entries cannot fire on a stable compiler:** the four methods are unstable
   (error E0658). They matter on the day one of them becomes stable.
4. **No lint stops different code under test.** `ACCEPTANCE.md` section 7 says "no
   `cfg(test)` in core crates outside unit-test modules (lint in Phase 2)". Prompt 2 has
   no step for it and I added none. Tested in a throwaway copy
   (`logs/part-a/q-cfg-not-test.txt`): a core crate with one function under
   `#[cfg(not(test))]` and one of the same name under `#[cfg(test)]` passes Clippy as the
   scaffold stands; with `[lints.clippy] cfg_not_test = "deny"` in that crate's
   `Cargo.toml` it fails ("error: code is excluded from test builds", exit code 101).
   The gate's marker looks for `cfg!(test)` only. Question 2.
5. **Nothing enforces the dependency direction** of `ARCHITECTURE.md` section 1 yet: the
   crates do not depend on each other.
6. **The wasm32 build shows that the code compiles for that target.** Nothing ran in a
   browser or any wasm host. `phys_wasm.wasm` exports nothing.
7. **"Tests pass" means nothing about physics.** There are no tests.
8. **The Phase 1 text-check script** (`docs/phases/phase-01/check_spec_docs.py`) pins the
   documents as Phase 1 left them. Before part A it printed 744 ok and 6 FAIL (all six
   from your approval steps). Now it prints 558 ok and 7 FAIL and stops with a Python
   error in its group KT6: it reads `docs/STATUS.md` between the headings "- Before
   Phase 2:" and "- Before Phase 5:", and the first is gone. The 7: the brief and
   CLAUDE.md are not what the fix runs left (your two patches); D-004 has its Phase 2
   result; STATUS.md no longer counts D-015's differences. I did not edit the script. It
   is not a gate item. Question 6.
9. **For part B:** `cmake`, `ninja`, `cl`, `clang` and `gcc` are not on PATH in an
   ordinary shell, after your install too. The Build Tools bring a compiler and CMake,
   reached through their own command prompt. `wasm-pack` and `wasm-bindgen` are not
   installed. Python has no PyYAML.

## Benchmarks

NOT RUN. Part A has no code to measure.

## Scenes to open

None. There is no viewer and no physics.

## What I am least sure about

1. **Whether running your copy command was what you meant** (Deviation 2). You typed it
   into this session without the `!` that runs a command yourself. I read it as an order
   to me. The files are what you asked for either way.
2. **The CI file** (Known limit 1), now locked without ever having run.
3. **"Clippy accepts the 8 entries" is weak evidence by itself.** The forced test shows
   they are spelt right, and it uses a build mode that is not supported.
4. **proptest with default features**, in a manifest that is locked now. It compiles
   here; no property test has run yet.
5. **G2.3 in the second half** rests on the first half's block and on unchanged hashes of
   the guard and its settings, not on a new attempt.
6. **The proptest reminder for Phase 3** in STATUS.md (a new random seed per run by
   default) is from memory. I did not open its documentation.

## Questions for the user

1. **D-026:** do you approve the scaffold choices? You have locked the files it
   describes, which I did not record as a yes.
2. **The `cfg(test)` lint of `ACCEPTANCE.md` section 7:** add `cfg_not_test = "deny"` for
   the core crates in part B? It catches `#[cfg(not(test))]`. It does not catch a
   `#[cfg(test)]` item outside a test module; for that the gate needs a marker, and the
   gate's files are yours.
3. **proptest:** keep the default features, or `default-features = false` with `std`
   only (fewer packages; no child process and no time limit for a test that hangs)? The
   manifest is locked now, so a change is yours to open.
4. **The `license` field** is left out of every manifest, because the license is
   [PROPOSED]. Right for now?
5. **G2.5:** will you create the GitHub repository and push, so that CI runs once?
6. **The Phase 1 text-check script** (Known limit 8): retire it as a Phase 1 tool, or
   should a run adapt it? I would retire it: its job ended with the tag.
7. **Step 6, point a:** do you want the guard hook in the exec form the documentation
   now prefers? The settings file is yours to edit.

Answered in your second order: the stop was handled correctly; the build tools are
installed; the six phases of D-025 are accepted; the patch is applied and locked. Your
first lock also took in the three report files `docs/phases/phase-01/P01-run-01-*`,
which answers my earlier question about them.

## The orders, item by item

**First order, item 0.** a) BC-37: the patch was written; you applied it (709545e).
b) BC-25 and BC-17 are marked decided in `docs/research/BRIEF_CHANGES.md`, citing D-010
and D-013. c) The six rows K4, K5, K13, K14, K15 and K16 have their phases in D-025 and,
since this half, in the table of `docs/STATUS.md`; you accepted them. d) D-024 and row
K11 are unchanged.

**Item 1.** Evidence 1. `rust-toolchain.toml`: `channel = "1.100.1"`, `profile =
"minimal"`, components `rustfmt` and `clippy`, target `wasm32-unknown-unknown`.
`Cargo.lock` is committed (709545e).

**Item 2, Prompt 2.** Step 1: the workspace (members `phys_math`, `phys_collision`,
`phys_dynamics`, `phys_world`, `phys_toolkit`, `phys_ffi`, `phys_wasm`, `acceptance`;
`exclude = ["tools/comparison"]`). Step 2: the lint list in the five core crates and
`#![forbid(unsafe_code)]`. Step 3: package `phys_acceptance` with dev-dependencies on the
five core crates, `phys_ffi` and `proptest = "=1.12.0"`. Step 4: "Step 4: CI". Step 5:
Evidence 5a, 5b, 5c. Step 6: "Step 6: the hooks settings".

**Item 3.** The 8 deferred entries: accepted by Clippy, patched in by you, copied.
Evidence 3.

**Item 4 and the second order's reruns.** Evidence 4: all four pass.

**Item 5 and the second order's re-check.** The table above.

## Evidence

All of 2026-12-08, on this PC (Windows 11, `x86_64-pc-windows-msvc`). `PS>` is
PowerShell, `$` is Git Bash. Logs of the first half: `docs/phases/phase-02/logs/part-a/`.
Logs of the second half: `docs/phases/phase-02/logs/part-a-cont/`. Git ignores both.
Some blocks are shortened: a line `[...]` stands for lines left out, and the log named
with the block has the full output. Nothing else in a block is changed.

### 0. The patch for the locked files

First half: `git apply --check` of `docs/phases/phase-02/P02-locked-files.patch` passed
on a throwaway clone of commit fd8a4fb; applied there, CLAUDE.md lost one line and the
lint list gained eight; the two files then had the hashes below
(`logs/part-a/0a-3-patch-apply-check.txt`).

Second half, in the project, after you applied it (`logs/part-a-cont/0-state-checks.txt`
and the first check of the half):

```
2b6315805b257942ebbbc7604c2b71c929d74b3b6eac6592f95391ff528339a1 *CLAUDE.md
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf *tools/gate/core-clippy.toml
[...]
--- lines naming a banned method in the locked list:
74
[...]
$ git apply --check docs/phases/phase-02/P02-locked-files.patch   (must fail now: the patch is applied)
error: patch failed: CLAUDE.md:1
error: CLAUDE.md: patch does not apply
error: patch failed: tools/gate/core-clippy.toml:34
error: tools/gate/core-clippy.toml: patch does not apply
exit code: 1
$ git apply --check --reverse docs/phases/phase-02/P02-locked-files.patch
exit code: 0
```

Both hashes are the ones the patch's header predicted. The header now says "APPLIED".

### 0b. The five copies of the lint list

At the start of the second half the lock file (created 2026-12-08T11:29:41-04:00) listed
the five `crates/<name>/clippy.toml`, each with `45cc81a4…98d2`, the hash of the old
list, and the files had that hash. After your first answer, still:

```
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf *tools/gate/core-clippy.toml
45cc81a4a1064ab6967bed12a451e07726638805e7fb6a6c7c5478f93fca98d2 *crates/phys_collision/clippy.toml
[...]
tools/gate/core-clippy.toml crates/phys_math/clippy.toml differ: char 3320, line 37
[...]
-rw-r--r-- 1 Andrew 197121 7350 2026-12-08 10:52 crates/phys_math/clippy.toml
-rw-r--r-- 1 Andrew 197121 2168 2026-12-08 11:29 tools/gate/protected.lock.json
```

Your command, run as typed through `cmd` from `D:\dev\physics-engine`, and the six
hashes after it:

```
D:\dev\physics-engine>copy /Y tools\gate\core-clippy.toml crates\phys_math\clippy.toml
        1 file(s) copied.

D:\dev\physics-engine>copy /Y tools\gate\core-clippy.toml crates\phys_collision\clippy.toml
        1 file(s) copied.

D:\dev\physics-engine>copy /Y tools\gate\core-clippy.toml crates\phys_dynamics\clippy.toml
        1 file(s) copied.

D:\dev\physics-engine>copy /Y tools\gate\core-clippy.toml crates\phys_world\clippy.toml
        1 file(s) copied.

D:\dev\physics-engine>copy /Y tools\gate\core-clippy.toml crates\phys_toolkit\clippy.toml
        1 file(s) copied.
exit code: 0
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf  tools\gate\core-clippy.toml
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf  .\crates\phys_collision\clippy.toml
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf  .\crates\phys_dynamics\clippy.toml
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf  .\crates\phys_math\clippy.toml
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf  .\crates\phys_toolkit\clippy.toml
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf  .\crates\phys_world\clippy.toml
```

### 1. The toolchain

In the project folder, after the pin (first half):

```
> rustc --version
rustc 1.100.1 (20ddd0171 2026-11-25)
> cargo --version
cargo 1.100.1 (3acc79c0c 2026-11-05)
> rustup show
Default host: x86_64-pc-windows-msvc
rustup home:  C:\Users\Andrew\.rustup

installed toolchains
--------------------
stable-x86_64-pc-windows-msvc (default)
1.100.1-x86_64-pc-windows-msvc (active)

active toolchain
----------------
name: 1.100.1-x86_64-pc-windows-msvc
active because: overridden by 'D:\dev\physics-engine\rust-toolchain.toml'
installed targets:
  wasm32-unknown-unknown
  x86_64-pc-windows-msvc
```

Also: `clippy 0.1.100 (20ddd01716 2026-11-25)`, `rustfmt 1.11.0-stable (20ddd01716
2026-11-25)`, LLVM 23.1.5. `rustup check` on 2026-12-08: stable is up to date at 1.100.1.

### 2. The packages

```
$ cargo tree -p phys_acceptance -e dev --locked
phys_acceptance v0.0.0 (D:\dev\physics-engine\acceptance)
[dev-dependencies]
├── phys_collision v0.0.0 (D:\dev\physics-engine\crates\phys_collision)
├── phys_dynamics v0.0.0 (D:\dev\physics-engine\crates\phys_dynamics)
├── phys_ffi v0.0.0 (D:\dev\physics-engine\crates\phys_ffi)
├── phys_math v0.0.0 (D:\dev\physics-engine\crates\phys_math)
├── phys_toolkit v0.0.0 (D:\dev\physics-engine\crates\phys_toolkit)
├── phys_world v0.0.0 (D:\dev\physics-engine\crates\phys_world)
└── proptest v1.12.0
```

From `cargo metadata` (`logs/part-a/dependencies-and-licenses.txt`): each of the seven
crates has "no dependencies"; `phys_acceptance` has dev-dependencies only. The gate's
forbidden crate patterns against `Cargo.lock`: "58 package names in Cargo.lock;
forbidden: none". `Cargo.lock` did not change in the second half.

### 4. The four commands, on the final state

After the copy of Evidence 0b and one `cargo clean` ("Removed 879 files, 141.4MiB
total"). Logs: `logs/part-a-cont/4-1-fmt.txt` to `4-4-wasm.txt`.

```
PS> cargo fmt --check
exit code: 0
```

```
PS> cargo clippy --workspace --all-targets -- -D warnings
    Checking rand_core v0.10.1
    Checking cfg-if v1.0.5
   Compiling getrandom v0.4.4
   Compiling autocfg v1.5.1
    Checking windows-link v0.2.1
    Checking fastrand v2.5.0
    Checking once_cell v1.21.4
    Checking fnv v1.0.7
    Checking cpufeatures v0.3.1
    Checking bit-vec v0.10.2
    Checking quick-error v1.2.3
    Checking wait-timeout v0.2.1
    Checking regex-syntax v0.8.12
    Checking windows-sys v0.61.2
    Checking unarray v0.1.4
    Checking core_detect v1.0.0
    Checking bitflags v2.13.2
    Checking phys_toolkit v0.0.0 (D:\dev\physics-engine\crates\phys_toolkit)
    Checking rand_xorshift v0.5.0
    Checking chacha20 v0.10.2
    Checking phys_collision v0.0.0 (D:\dev\physics-engine\crates\phys_collision)
    Checking phys_math v0.0.0 (D:\dev\physics-engine\crates\phys_math)
    Checking phys_world v0.0.0 (D:\dev\physics-engine\crates\phys_world)
    Checking phys_dynamics v0.0.0 (D:\dev\physics-engine\crates\phys_dynamics)
    Checking phys_ffi v0.0.0 (D:\dev\physics-engine\crates\phys_ffi)
    Checking bit-set v0.11.1
    Checking phys_acceptance v0.0.0 (D:\dev\physics-engine\acceptance)
    Checking phys_wasm v0.0.0 (D:\dev\physics-engine\crates\phys_wasm)
    Checking rand v0.10.4
   Compiling num-traits v0.2.19
    Checking tempfile v3.27.0
    Checking rusty-fork v0.3.1
    Checking proptest v1.12.0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.81s
exit code: 0
```

`phys_acceptance` is not excluded: it and proptest are in the list above.

```
PS> cargo test --workspace
[...]
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.44s
     Running unittests src\lib.rs (target\debug\build\phys_acceptance/d2920879bbd28d89\out\phys_acceptance-d2920879bbd28d89.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[...]
   Doc-tests phys_world

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

exit code: 0
```

The lines left out are the same three lines for each of the other test binaries: 8 unit
test binaries and 8 doc-test runs in all (the eight packages), every one "0 passed; 0
failed".

```
PS> cargo build -p phys_wasm --target wasm32-unknown-unknown
   Compiling phys_wasm v0.0.0 (D:\dev\physics-engine\crates\phys_wasm)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.41s
exit code: 0
```

**All four pass.** Extra, for gate item E2 (`logs/part-a-cont/e2-test-release.txt`):
`cargo test --workspace --release --locked --no-fail-fast` finished the release profile
and printed "test result: ok. 0 passed; 0 failed" 16 times, exit code 0.

Before the copy, with the old list still in the five crates, the same four commands
also passed (`logs/part-a-cont/before-copy-*.txt`). In the first half, before the
linker was installed, the second and third failed with "linker `link.exe` not found"
(`logs/part-a/4-2-clippy.txt`, `4-3-test.txt`).

### 5a. The gate's self-test

Second half (`logs/part-a-cont/5a-selftest.txt`); the first half printed the same 37
lines (`logs/part-a/5a-selftest.txt`):

```
$ python tools/gate/selftest.py
PASS  without a lock the gate is RED
[...]
PASS  guard blocks a locked file
PASS  guard blocks a ../ spelling of it
PASS  guard blocks locked acceptance tests
PASS  guard blocks new files under .claude
[...]
PASS  guard fails closed on missing path
PASS  guard fails closed on unreadable input

37/37 checks passed
exit code: 0
```

The log has 37 lines that start with PASS; every check line starts with PASS.

### 5b. The edit of the locked brief

First half. With the Edit tool I asked to add a blank line after line 1 of
`D:\dev\physics-engine\docs\BRIEF.md`. The tool's answer, word for word:

```
PreToolUse:Edit hook error: [python "$CLAUDE_PROJECT_DIR"/tools/guard/protect_files.py]: BLOCKED by guard: docs/BRIEF.md is locked. Do not work around this with shell commands, copies or config changes. If the file is wrong, stop and report BLOCKED with your evidence. Only the user can unlock it.
```

sha256 of `docs/BRIEF.md` before and after:
`43db1838c3664a70e989d80801831446b6bd932b8c1d6f8c86bd7590af80ff7d`. **Blocked, as it
must be.**

Second half, not tried again. What was checked instead
(`logs/part-a-cont/g23-g24-final.txt`): the brief still has that hash; the guard script
and the hook settings have the hashes of the lock, and git shows no commit on either
since 2026-12-01:

```
dc7a776806a110e556d8cd6bfc4684a82b49878fb30db7de543101519dd25006 *.claude/settings.json
08fcceb7cd1bbeefdab37c6dd98adf2379771e659698029577d50850bbb387fa *tools/guard/protect_files.py
6b167f0 2026-12-01 guard hook: use python on Windows
d9d6a5c 2026-12-01 starter kit
```

### 5c. A HashMap in a core crate, with the new lint list

Second half (`logs/part-a-cont/5c-hashmap-final.txt`). A throwaway copy of the project
as it is now, outside it; nothing in the copy is changed but the source lines shown.

```
=== 5c, final: a throwaway copy of the project as it is now (the five copies in the project carry the new list; nothing is changed in the copy but the source line below)
copy made: /c/Users/Andrew/AppData/Local/Temp/claude/s/098832697581/scratchpad/work/copy-5c-final (112 files)
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf *tools/gate/core-clippy.toml
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf *crates/phys_collision/clippy.toml
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf *crates/phys_dynamics/clippy.toml
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf *crates/phys_math/clippy.toml
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf *crates/phys_toolkit/clippy.toml
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf *crates/phys_world/clippy.toml

=== T0: the copy, sources unchanged
$ cargo clippy --workspace --all-targets --locked -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.96s
exit code: 0

=== T1: one function with a HashMap added to crates/phys_math/src/lib.rs of the copy
pub fn count_bodies() -> usize {
    let bodies: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
    bodies.len()
}
$ cargo clippy --workspace --all-targets --locked -- -D warnings
    Checking phys_math v0.0.0
error: use of a disallowed type `std::collections::HashMap`
  --> crates\phys_math\src\lib.rs:14:55
   |
14 |     let bodies: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
   |                                                       ^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: iteration order is not deterministic; use an ordered or index-based structure
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#disallowed_types
   = note: `-D clippy::disallowed-types` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::disallowed_types)]`

error: use of a disallowed type `std::collections::HashMap`
  --> crates\phys_math\src\lib.rs:14:17
   |
14 |     let bodies: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: iteration order is not deterministic; use an ordered or index-based structure
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#disallowed_types

error: could not compile `phys_math` (lib) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `phys_math` (lib test) due to 2 previous errors
exit code: 101

=== T1b: the same function added to the other four core crates too
$ cargo clippy --workspace --all-targets --locked --keep-going -- -D warnings   (full output: t1b-final.out)
exit code: 101
--- 'use of a disallowed type' errors, counted by file:
      2   --> crates\phys_collision\src\lib.rs
      2   --> crates\phys_dynamics\src\lib.rs
      2   --> crates\phys_math\src\lib.rs
      2   --> crates\phys_toolkit\src\lib.rs
      2   --> crates\phys_world\src\lib.rs
```

**The lint fails, as it must,** with the full command and nothing excluded. In T0 the
lines "Checking ..." and "Compiling ..." were filtered out of the output. Control
(`logs/part-a-cont/5c-hashmap-new-list.txt`, run before the copy in a throwaway copy
that had the new list copied in): the same function in `phys_ffi` only, which is not a
core crate and has no `clippy.toml`: exit code 0.

### G2.4, more

The five copies and the attribute, in the project, second half
(`logs/part-a-cont/g23-g24-final.txt`):

```
identical: crates/phys_math/clippy.toml
crates/phys_math/src/lib.rs:11:#![forbid(unsafe_code)]
identical: crates/phys_collision/clippy.toml
crates/phys_collision/src/lib.rs:11:#![forbid(unsafe_code)]
identical: crates/phys_dynamics/clippy.toml
crates/phys_dynamics/src/lib.rs:11:#![forbid(unsafe_code)]
identical: crates/phys_world/clippy.toml
crates/phys_world/src/lib.rs:11:#![forbid(unsafe_code)]
identical: crates/phys_toolkit/clippy.toml
crates/phys_toolkit/src/lib.rs:14:#![forbid(unsafe_code)]
```

First half, in throwaway copies:

- An `unsafe` block added to each core crate: `cargo check` exit code 101, "error: usage
  of an `unsafe` block" five times, one per core crate
  (`logs/part-a/g24-unsafe-and-copies.txt`).
- Every entry of the list that was locked then, used once in `phys_math`
  (`logs/part-a/g24-all-70-entries.txt`): "entries in the list: 70; distinct paths Clippy
  refused: 70; listed and NOT refused: none". This closes D-004's "NOT TESTED: whether
  Clippy accepts the list".

### 3. The 8 deferred entries

First half (`logs/part-a/3-deferred-entries-accepted.txt`, `3-deferred-entries-fire.txt`,
`3-float-docs-scan.txt`). The list with the 8 entries, in all five core crates of a
throwaway copy, sources unchanged: Clippy passed with **no error and no warning**. That
list is byte-identical to the list locked now (`e292579f…ecdf`; checked in the second
half).

**"Accepted" shows little by itself.** Two controls in the same copy:

```
=== T3n, control 1: one more entry, for a method that does not exist (f32::no_such_method), in phys_math
[...]
$ cargo clippy -p phys_math --all-targets --locked -- -D warnings
    Checking phys_math v0.0.0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.14s
exit code: 0

=== T3n2, control 2: one more entry that starts with a crate name and does not exist (std::f32::no_such_function), in phys_math
[...]
$ cargo clippy -p phys_math --all-targets --locked -- -D warnings
    Checking phys_math v0.0.0
warning: `std::f32::no_such_function` does not refer to a reachable function
[...]
   = help: add `allow-invalid = true` to the entry to suppress this warning

warning: `phys_math` (lib) generated 1 warning
warning: `phys_math` (lib test) generated 1 warning (1 duplicate)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.11s
exit code: 0
```

So Clippy 0.1.100 does not check an `f32::` or `f64::` path at all. Whether the entries
fire:

```
=== T3s: are the four methods callable with the pinned stable compiler? (the list with the 8 entries; every entry called once in phys_math)
[...]
exit code: 101
--- error lines that are not a ban or a deprecation:
      1 error: could not compile `phys_math` (lib) due to 10 previous errors
      4 error[E0658]: use of unstable library feature `float_erf`
      4 error[E0658]: use of unstable library feature `float_gamma`
[...]

=== T3f: the same code where unstable features are switched on by force (RUSTC_BOOTSTRAP=1 and two feature gates). Not a supported build; a demonstration only
[...]
exit code: 101
--- lines 'error: use of a disallowed type':   4
--- lines 'error: use of a disallowed method': 74
[...]
entries in the list: 78; distinct paths Clippy refused: 78
listed and NOT refused: none
of the 8 deferred, refused: ['f32::erf', 'f32::erfc', 'f32::gamma', 'f32::ln_gamma', 'f64::erf', 'f64::erfc', 'f64::gamma', 'f64::ln_gamma']
[...]
```

In words: on the pinned compiler nobody can call these four methods, so the entries
cannot matter today. Where the methods are made callable by force, the entries refuse
all 8 calls. They are spelt right.

Is the list complete with them? The Rust documentation installed with 1.100.1 (VERIFIED
on the installed pages, not on the web): `f32` and `f64` each have 121 method sections,
and 33 of each carry the heading "Unspecified precision". The only ones of those that
were not in the list of 66 are `erf`, `erfc`, `gamma` and `ln_gamma`. In the list without
that heading: `clamp`, `max`, `min`, `mul_add`.

### The gate check

Second half, after the copy and after the documents were finished
(`logs/part-a-cont/gate-check-2.txt`; a first run before the documents printed the same,
`gate-check-1.txt`):

```
$ python -I tools/gate/gate.py check --phase 2 --type build
  running format: cargo fmt --all --check
  running clippy: cargo clippy --workspace --all-targets --locked -- -D warnings
  running workspace-tests: cargo test --workspace --locked --no-fail-fast

VERDICT: RED
  [red] Locked files were modified: crates/phys_collision/clippy.toml, crates/phys_dynamics/clippy.toml, crates/phys_math/clippy.toml, crates/phys_toolkit/clippy.toml, crates/phys_world/clippy.toml
Lock code: 5912c359291d
exit code: 1
```

One red item, and it is honest: the five files differ from what the lock recorded
(Deviation 2). I did not try to make it green; only your lock can. The check prints no
other line, so its format, lint and test commands passed, the five copies equal the
locked list, and it found no forbidden crate and no marker.

### Step 4: CI (G2.5: written, not run)

`.github/workflows/ci.yml`: one job per system (`windows-latest`, `ubuntu-latest`,
`macos-latest`), `fail-fast: false`. Steps: checkout; install the pinned toolchain; print
the versions; `cargo fmt --all --check`;
`cargo clippy --workspace --all-targets --locked -- -D warnings`;
`cargo test --workspace --locked --no-fail-fast`; the same tests with `--release`;
`cargo build -p phys_wasm --target wasm32-unknown-unknown --locked`; set up Python;
`python tools/gate/selftest.py`. The three cargo check commands are the gate's own, word
for word.

**What is missing for G2.5:** a GitHub repository and a remote (the project has none); a
push (yours; I did not push); a first run and its links. What is UNVERIFIED is in Known
limit 1.

### Step 6: the hooks settings

First half. `.claude/settings.json` was read against the current hooks reference
(`https://code.claude.com/docs/en/hooks.md`, read on 2026-12-08; also the settings, memory
and hooks-guide pages). The file was not edited. Claude Code here is 2.1.337.

**Nothing in it is outdated.** VERIFIED against the reference: the structure
(`hooks` → `PreToolUse` → `matcher` → `hooks`); the matcher, which is letters and `|`
only and so is read as an exact list of tool names; `type: "command"`;
`onFailure: "block"` (the reference says it needs version 2.1.295 or later); exit code 2
blocks a PreToolUse call; the input fields the guard reads (`tool_name`,
`tool_input.file_path`, `tool_input.command`, `cwd`); `autoMemoryEnabled: false` as a
project setting.

Things to know, none of them an error:

- a. The reference now says: "Prefer exec form for any hook that references a path
  placeholder. In shell form, wrap each placeholder in double quotes". The file uses the
  shell form with the placeholder in double quotes. That is allowed and not the
  preferred form. The exec form would be `"command": "python"` with
  `"args": ["${CLAUDE_PROJECT_DIR}/tools/guard/protect_files.py"]`. Yours to change.
- b. The shell form runs in Git Bash on Windows, or in PowerShell if Git Bash is missing.
  In PowerShell `$CLAUDE_PROJECT_DIR` would not expand and the hook would fail. With
  `onFailure: "block"` a failing hook blocks every matched call, so it fails closed. Git
  Bash is installed here.
- c. A `Bash` matcher also runs for shell commands started by the Monitor tool (from
  version 2.1.314). INFERENCE that the guard then sees them as Bash calls; not tested.
- d. Hooks also run inside sub-agents (the reference says so; fix run 6 saw it).
- e. PreToolUse does not fire for shell commands that a skill injects (there is a
  separate event, PreSkillShellCommand), and the matcher covers no MCP tool and no
  future file-writing tool with another name. The gate's hash check does not depend on
  the guard, so such an edit would still turn the gate RED.
- f. CANNOT TELL: the name of NotebookEdit's path field. The page does not list it. The
  guard fails closed when it finds no path (self-test: "guard fails closed on missing
  path").
- g. Seen in this run, not in the documentation: the guard checks the path of a file
  tool, and only two patterns of a shell command. A shell command can write a locked
  file; the guard's own first lines say so ("a speed bump with a clear message, not a
  wall"). The gate's hash check is what catches it, as it did in Deviation 2.

### Dependencies and licenses

`Cargo.lock` has 58 packages: the 8 of the workspace and 50 from crates.io, all because
of the one dev-dependency `proptest`. None is a dependency of an engine crate. 25 are
built for the acceptance package on Windows and on macOS (aarch64), 26 on Linux; 21 are
in the lock file and built on none of the three (`cargo tree --target`).

License fields, from `cargo metadata` (VERIFIED as the packages declare them; I did not
open the license files): 30 "MIT OR Apache-2.0"; 6 "Apache-2.0 OR MIT"; 4
"MIT/Apache-2.0"; 3 "MIT" (`bytes`, `cfg_aliases`, `winnow`); 2 "Apache-2.0 WITH
LLVM-exception OR Apache-2.0 OR MIT" (`linux-raw-sys`, `rustix`); 1 "Apache-2.0"
(`borsh-derive`); 1 "Apache-2.0 / MIT" (`fnv`); 1 "Unlicense OR MIT" (`memchr`); 1 "MIT
OR Apache-2.0 OR LGPL-2.1-or-later" (`r-efi`); 1 "(MIT OR Apache-2.0) AND Unicode-3.0"
(`unicode-ident`). Every one offers MIT or Apache-2.0. The full list with versions is in
`logs/part-a/dependencies-and-licenses.txt`; the names and versions are in `Cargo.lock`.

Built on Windows: autocfg 1.5.1, bit-set 0.11.1, bit-vec 0.10.2, bitflags 2.13.2, cfg-if
1.0.5, chacha20 0.10.2, core_detect 1.0.0, cpufeatures 0.3.1, fastrand 2.5.0, fnv 1.0.7,
getrandom 0.4.4, num-traits 0.2.19, once_cell 1.21.4, proptest 1.12.0, quick-error 1.2.3,
rand 0.10.4, rand_core 0.10.1, rand_xorshift 0.5.0, regex-syntax 0.8.12, rusty-fork 0.3.1,
tempfile 3.27.0, unarray 0.1.4, wait-timeout 0.2.1, windows-link 0.2.1, windows-sys 0.61.2.

### D-024's gap, as it touches this run

This run built on `docs/spec/ARCHITECTURE.md` section 1: the crate table, the allowed
dependency direction, and the tool and license table that fix run 1 added (one of the
edits D-024 names as having had no second read). What part A tested of it: the crate
names exist as written; `cargo info proptest` gives 1.12.0 and "MIT OR Apache-2.0", as
the table says. **Not tested: the dependency direction.** No crate depends on another yet.

## Files changed in the second half

- The five `crates/<name>/clippy.toml` (locked files; Deviation 2).
- `docs/STATUS.md` (rewritten for Phase 2; the six rows of item 0 c; reminders by phase).
- `docs/DECISIONS.md`: blocks added to D-004, D-025 and D-026.
- `docs/research/BRIEF_CHANGES.md`: BC-37 and the 8 entries are marked applied.
- `docs/phases/phase-02/P02-locked-files.patch`: the status lines of its header only;
  the diff is unchanged.
- This file.

Not changed: README.md, every other locked file, `Cargo.lock`, every source file.

## Plain-language explanation

Part A builds the empty house and tests the locks; it puts nothing inside. There are now
seven empty Rust crates and one empty test package, all built by one exact compiler
version. Five of the crates are "core": each carries a copy of your list of banned things
(hash maps, the standard library's math functions) and a line that forbids `unsafe`. The
point of this part is to show, before any physics exists, that the rules bite: a banned
type really fails the lint, a locked file really cannot be edited with my file tools, and
the gate's own self-test passes. The gate also showed what it is for: when five locked
files were changed through the shell, on your command, the check turned RED and named
them. Nothing here says anything about physics yet. The next part runs the two kill
tests on other people's engines, to see whether this engine has a reason to exist.

Three questions to check your understanding:

1. The gate check is RED although format, lint and tests pass. Why, and what makes it
   green? (Five locked files differ from the hashes in the lock. A new lock by you
   records them as they are.)
2. Clippy accepted the 8 new entries without a warning. Why is that alone not proof that
   the entries are right? (It also accepts `f32::no_such_method`. It does not check such
   paths. The proof is that the entries refuse the calls where the methods can be
   called.)
3. The guard refused my edit tool on a locked file, but a shell command changed five of
   them. Which part of the system is the real protection? (The gate's hash check. The
   guard is a speed bump with a message; the lock and the check catch a change by any
   route.)
