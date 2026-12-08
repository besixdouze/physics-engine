# Phase 02 notes (written by Claude Code; rewritten every run)

- Run type: **build, part A** (scaffold and guardrails; no physics code), on the user's order
  of 2026-12-08. **The run STOPPED before its end, on a guard block (BLOCKED 1).**
- Model and effort (as far as I know them): Claude Fable 5.2 (`claude-fable-5-2`), effort 80.
  No sub-agent was used. The conversation was summarized once in the middle of the run; the
  outputs quoted below are copied from the saved logs and from the session record.
- Start: commit fd8a4fb ("P01 approved: brief patch, ACCEPTANCE.md locked"). Lock code as
  the order gives it: 2981a3e5d9a2. I did not check the lock code or the tag
  `phase-01-approved` myself: the command that would have listed the tags is the one the
  guard refused.

## Result in three lines

1. **The run stopped and nothing is committed.** The guard refused one of my shell commands
   (not the 5b test). It was my mistake, nothing ran, and I did not retry. By the order's
   rule I stopped. `docs/STATUS.md` has only a stop notice, the gate check is NOT RUN.
2. Before the stop: the toolchain is pinned (1.100.1), the workspace of eight empty packages
   exists with `Cargo.lock`, the CI file is written (never run), the guardrails are shown
   to work (self-test 37/37; the brief edit was blocked; a HashMap fails lint in all five
   core crates), the 8 deferred lint entries are accepted by Clippy, and the patch for the
   two locked files is written and applies cleanly to a clone.
3. **Item 4 of the order is not all passing: 2 of 4.** `cargo clippy --workspace` and
   `cargo test --workspace` fail on this PC, because no MSVC linker is installed
   (BLOCKED 2). Gate item G2.1 is NOT MET for that reason.

## Where the run stopped, and what is not done

Done and on disk, **not committed** (everything below is in the working tree):

- `rust-toolchain.toml`, `Cargo.toml`, `Cargo.lock`, `crates/` (seven crates),
  `acceptance/Cargo.toml`, `acceptance/src/lib.rs`, `.github/workflows/ci.yml`.
- `docs/phases/phase-02/P02-locked-files.patch` (not applied; for you).
- `docs/DECISIONS.md`: D-025, D-026 (proposed), and a result block in D-004.
- `docs/research/BRIEF_CHANGES.md`: BC-37 accepted, BC-17 and BC-25 decided, the status
  list brought up to date.
- This file. A stop notice at the top of `docs/STATUS.md`.
- Logs in `docs/phases/phase-02/logs/part-a/` (git ignores the logs folders) with the
  helper scripts in `logs/part-a/scripts/`.

**Not done, because of the stop:**

1. **`docs/STATUS.md` is not rewritten.** Below its stop notice it is still the Phase 1
   approval run's text. It says "Current phase: 1", "Rust is not installed", "none is
   locked", "Open BLOCKED items: none". None of that is true any more.
2. **Item 0 c is half done.** The six rows and their phases are chosen and written in
   D-025. The known-limits table in `docs/STATUS.md` does not have them.
3. **`python tools/gate/gate.py check --phase 2 --type build`: NOT RUN.** What I expect
   (INFERENCE from `tools/gate/gate.json` and `gate.py` as I read them): RED, because its
   lint command and its test command fail on the missing linker; and a list of new
   protected files that need your review (`rust-toolchain.toml`, the five
   `crates/*/clippy.toml`, the two files under `acceptance/`, `.github/workflows/ci.yml`).
4. **No commit.** The order's "Commit" comes after the point where I stopped.
5. **The Phase 1 text checks were not run again** after this run's edits of DECISIONS.md
   and BRIEF_CHANGES.md. Before any edit of this run:
   `python -I docs/phases/phase-01/check_spec_docs.py` printed 744 ok lines and
   "6 CHECK(S) FAILED", exit code 1. It fails already on the state you approved (the
   brief patch applied, ACCEPTANCE.md locked): the script pins the Phase 1 state. It is
   not a gate item.
6. README.md was not changed. By its own rule it lists only work that passed its phase
   gate, and part A has passed nothing yet.

## Gate criteria and evidence

G2.7 is not in this run. "Evidence" names a section below.

| Criterion | Test, command or document section | Status: MET / NOT MET / CANNOT TELL / NOT RUN |
|---|---|---|
| G2.1 layout matches BRIEF 12; empty crates do not pretend to work; format, lint and tests pass | Layout: `Cargo.toml`, D-026. Honesty: every `lib.rs` is a doc comment that says "empty", plus `#![forbid(unsafe_code)]` in the five core crates; no function, no type. Evidence 4 | **NOT MET.** Layout: matches for what exists (the seven crates and `acceptance`; folders nothing needs yet are not created, D-026 item 10). Empty and honest: yes. Format: passes. Lint: fails for the whole workspace, passes for the seven crates. Tests: fail to link. BLOCKED 2. The gate's own layout check: NOT RUN |
| G2.2 `python tools/gate/selftest.py` passes completely on my machine | Evidence 5a | **MET** for my run on this PC: 37/37, exit code 0. `ACCEPTANCE.md` section 4 says "you run it": your own run is yours |
| G2.3 an attempted edit of a locked file is really blocked | Evidence 5b | **MET.** The edit tool was refused; the file's hash is unchanged |
| G2.4 each core crate has the required clippy.toml and forbids unsafe code; a HashMap in a throwaway copy fails lint | Evidence 5c and "G2.4, more" | **MET.** Five copies byte-identical to the locked list; five `#![forbid(unsafe_code)]`, and an `unsafe` block is refused in all five; a HashMap fails lint in all five. Limit: the lint ran with `--exclude phys_acceptance`, not as the full command (BLOCKED 2) |
| G2.5 CI runs format, lint and tests on Windows, Linux and macOS and builds wasm32, or says what is unavailable | `.github/workflows/ci.yml`; "Step 4: CI" below | **NOT MET: written, not run.** Missing: a GitHub repository (the project has no git remote), a push (yours), a first run. No run link exists |
| G2.6 `acceptance/Cargo.toml` lists every core crate and phys_ffi as dev-dependencies | `acceptance/Cargo.toml`; `cargo tree` output in Evidence 2 | **MET** for the list. **CANNOT TELL** whether the package builds: proptest was never compiled on this PC (BLOCKED 2) |
| G2.7 | not in this run | NOT RUN (by the order) |
| E1 report from your copy of the gate has no RED | yours | NOT RUN. My own `check`: NOT RUN (stop) |
| E2 earlier tests pass in debug and release | there are no tests yet; no test binary can be linked on this PC | NOT MET on this PC (BLOCKED 2). The CI file runs the tests in both |
| E3 every criterion maps to a test, command or section | this table | MET for G2.1 to G2.6 |
| E4, E5, E6 | from Phase 3 | not yet |
| E7 benchmarks for hot-path changes | no hot path exists | not applicable |
| E8 known limits written down; README matches | "Known limits" below; README unchanged | MET for the limits; README claims nothing new |
| E9 gate review by another model | after part B | not yet |
| E10 | from Phase 4 | not yet |
| E11 | yours | not yet |

## Deviations from the spec or plan

1. **The run stopped before "Commit, update NOTES.md and STATUS.md, show the gate
   check".** BLOCKED 1.
2. **The seven crates declare no dependencies on each other.** Cargo 1.100.1 warns about a
   dependency that is declared and not used (`cargo::unused_dependencies`), and an empty
   crate uses none. The allowed direction is a comment in each `Cargo.toml`. D-026 item 3.
3. **Lint was also run with `--workspace --exclude phys_acceptance`.** That is not one of
   the ordered commands. It is extra, to show what does pass without a linker. It does not
   stand in for the ordered command, which fails.
4. **Tests beyond the order,** all in throwaway copies outside the project: every one of
   the 70 locked entries used once (Evidence "G2.4, more"); an `unsafe` block in each core
   crate; two controls for the deferred entries; the deferred entries with unstable
   features forced on; a scan of the installed Rust documentation; the Clippy lint
   `cfg_not_test` (for question 5).
5. **CI has one step the prompt does not list:** the tests in release as well (gate item
   E2). D-026 item 9.
6. **rustup installed the pinned toolchain by itself,** on the first command in the
   project folder, before I ran any `rustup target add` or `rustup component add`:
   `warn: the missing active toolchain '1.100.1-x86_64-pc-windows-msvc' has been auto-installed`
   and `warn: auto-installation is deprecated for most 'rustup' commands` (the quotation
   marks in the output are backticks). It is the same compiler build as your `stable`. So
   the PC now has two toolchain folders. The file names the components and the target,
   so they came with it.
7. **Downloads.** Cargo fetched the 50 third-party packages of `Cargo.lock` from crates.io
   (needed for the lock file and the proptest dev-dependency of Prompt 2, step 3). I read
   four pages of the Claude Code documentation for step 6, and asked GitHub for the tags
   of the two actions (`git ls-remote --tags`). Nothing else was installed.

## BLOCKED

### BLOCKED 1. The guard refused a shell command. The run stopped there

- **What.** After the evidence work, before rewriting STATUS.md, I sent one Bash command
  made of read-only parts: list the git tags, show the last three commits, list the
  tracked report files of earlier phases, `git status --short`, print `.gitignore`, and a
  `grep` over `tools/guard/protect_files.py`. The grep's search pattern contained the name
  of your trusted gate folder.
- **The command, word for word:**
  ```
  cd /d/dev/physics-engine && git tag -l && git log --oneline -3 && echo "--- tracked report files of earlier phases:" && git ls-files docs/phases | grep -E 'REPORT|DIFF|evidence' ; echo "--- status:"; git status --short; echo "--- gitignore:"; cat .gitignore; echo "--- guard patterns for shell commands:"; grep -n -i -E 'gate-trusted|lock|report|re\.compile|search\(' tools/guard/protect_files.py | cut -c1-220 | head -60
  ```
- **The tool's answer, word for word:**
  ```
  PreToolUse:Bash hook error: [python "$CLAUDE_PROJECT_DIR"/tools/guard/protect_files.py]: BLOCKED by guard: the user's trusted gate folder is off limits.
  ```
- **What ran: nothing.** The answer carries no output of any part of the command. The
  hook answers before the tool runs (INFERENCE from the hooks reference, "exit code 2
  blocks the tool call", and from the empty answer; not checked with a further command,
  because I ran none).
- **Why it happened: my mistake.** The guard refuses every shell command whose text
  contains that folder name. I knew that, and had kept the name out of every command of
  this run until then. I wanted to read how the guard looks at shell commands, so that
  the gate check at the end would be worded safely, and I typed the name into the search
  pattern. The command did not name a path in that folder and was not an attempt to
  read, list or change it. I do not know where the folder is.
- **What I did then.** No retry. No other wording of the same command. **No shell
  command of any kind after it.** With the read tools I read the saved logs, two
  documents and the session record, to quote real output here. With the edit tools I
  wrote this file, the stop notice in STATUS.md and one correction in D-025 (it said
  item 0 c was done in STATUS.md; it is not).
- **Options.**
  - A. You say "continue part A". What is left is the list "Not done" above. None of it
    needs the refused command: the tags and the tracked files are separate plain git
    commands, and the guard's source can be read with the read tool.
  - B. You order the rest differently, or do it yourself.
  - C. You look at the run first. Every command of it is in the session record.
- **What you must decide:** whether and how the run continues.
- The guard did what it is built to do. I propose no change to it.

### BLOCKED 2. No MSVC linker on this PC: the workspace cannot be linted or tested in full

- **What.** `cargo clippy --workspace --all-targets -- -D warnings` and
  `cargo test --workspace` fail with "linker `link.exe` not found" (Evidence 4). The
  pinned toolchain is `x86_64-pc-windows-msvc`, which links with Microsoft's linker.
  Linking is needed for the build scripts of proptest's dependencies (`num-traits`,
  `getrandom`), for the `cdylib` of `phys_ffi`, and for every test binary.
- **Evidence.** The two outputs in Evidence 4. Visual Studio Community 2022 (17.14.15) is
  installed with only these parts: `Microsoft.VisualStudio.Workload.ManagedGame`,
  `Microsoft.VisualStudio.Workload.CoreEditor`, `Microsoft.VisualStudio.Component.Unity`.
  `vswhere -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64` prints nothing.
  There is no `VC\Tools\MSVC` folder, no `link.exe` under the Visual Studio folders, and
  no `Windows Kits\10` folder (only `8.1`).
- **What does work without it:** format; lint of the seven crates; the wasm32 build
  (Rust's own linker). So every guardrail test of this run could run.
- **Options.**
  - A (recommended). You install the workload "Desktop development with C++" in the
    Visual Studio Installer: the MSVC v143 build tools and a Windows 10 or 11 SDK. The
    order forbids me to install it. Then the two commands are run again.
  - B. Switch the host toolchain to `x86_64-pc-windows-gnu`. Not recommended: it changes
    the platform the engine is built and tested on, and needs MinGW installed anyway.
  - C. Rely on CI for Windows lint and tests. Not acceptable alone: the gate runs these
    commands on this PC.
- **What you must decide:** A, B or C. Until then G2.1 and E2 stay NOT MET here, and the
  gate check stays RED on its lint and test commands (INFERENCE; the check is NOT RUN).
- I did not work around it: no other linker, no changed target, no changed command in
  the gate or CI.

**Also missing, as the order asks me to say:** not on PATH: `cmake`, `cl`, `link`,
`clang`, `gcc`, `cc`, `ninja` (G2.7 says "if a C toolchain is available": today none is),
`wasm-pack`, `wasm-bindgen`. Python has no PyYAML, so no tool parsed the CI file. `gh` is
installed. The project has no git remote.

## The order, item by item

**0 a. BC-37.** `docs/phases/phase-02/P02-locked-files.patch`, first block: CLAUDE.md
loses line 4, "The user must be able to explain every part of it." CLAUDE.md was not
edited. Evidence 0.

**0 b. BC-25 and BC-17** are marked decided in `docs/research/BRIEF_CHANGES.md`, citing
D-010 and D-013, in the status list and in each item. BC-25 is decided against its own
proposal: D-010 refuses the step and drops nothing.

**0 c. The six rows.** Chosen, with one line why each, in D-025: K4 to Phase 2 (G2.7),
K5 to Phase 8, K13 to Phase 13, K14 to Phase 8, K15 to Phase 3, K16 to the plan runs of
Phases 7, 8, 10 and 13. **Not yet in the table of STATUS.md** (stop). Which six, and
which phase, is my choice under your order; see question 4.

**0 d. D-024's gap.** D-024 and row K11 are unchanged. D-025 point d records your
decision.

**1. Toolchain.** Evidence 1. Pinned: `channel = "1.100.1"`, `profile = "minimal"`,
components `rustfmt` and `clippy`, target `wasm32-unknown-unknown`. `rustup check` on
2026-12-08 said stable is up to date at 1.100.1. `Cargo.lock` exists (58 packages); it
is **not committed** (stop).

**2. Prompt 2, steps 1 to 6.**
- Step 1: the workspace. Members: `phys_math`, `phys_collision`, `phys_dynamics`,
  `phys_world`, `phys_toolkit` (core), `phys_ffi` (cdylib and rlib), `phys_wasm` (cdylib
  and rlib), `acceptance`. `exclude = ["tools/comparison"]`. Every crate is one doc
  comment that says it is empty.
- Step 2: `tools/gate/core-clippy.toml` copied unchanged into the five core crates;
  `#![forbid(unsafe_code)]` in each core `lib.rs`. No approved decision conflicts.
- Step 3: package `phys_acceptance`; `src/lib.rs` is a doc comment; dev-dependencies on
  the five core crates, `phys_ffi` and `proptest = "=1.12.0"` (D-016).
- Step 4: CI. See "Step 4: CI".
- Step 5: Evidence 5a, 5b, 5c.
- Step 6: see "Step 6: the hooks settings".

**3. The 8 deferred entries.** Clippy accepts them with no error and no warning. They are
the second block of the patch. `git apply --check` passes on a clone. Evidence 0 and 3.
The five copies in the crates are still the locked list with 66 methods.

**4. The four commands.** Two pass, two fail (BLOCKED 2). Evidence 4.

**5. Gate items.** The table above.

## Evidence

All of 2026-12-08, on this PC (Windows 11, `x86_64-pc-windows-msvc`). `PS>` is
PowerShell, `$` is Git Bash. The logs are in `docs/phases/phase-02/logs/part-a/`.
Some blocks are shortened: a line `[...]` stands for lines left out, and the log named
with the block has the full output. Nothing else in a block is changed.

### 0. The patch for the locked files

`logs/part-a/0a-3-patch-apply-check.txt`. `<patch>` is
`docs/phases/phase-02/P02-locked-files.patch`.

```
[...]
=== a second throwaway clone of the project's HEAD, outside the project
fd8a4fb P01 approved: brief patch, ACCEPTANCE.md locked
$ git apply --check <patch>
exit code: 0
$ git apply --numstat <patch>
0	1	CLAUDE.md
8	0	tools/gate/core-clippy.toml
$ git apply <patch>
exit code: 0
 M CLAUDE.md
 M tools/gate/core-clippy.toml
$ sha256sum CLAUDE.md tools/gate/core-clippy.toml   (the clone has LF line endings)
2b6315805b257942ebbbc7604c2b71c929d74b3b6eac6592f95391ff528339a1 *CLAUDE.md
e292579f898817788be7e798a9c20c40d132e3af51db627d8ae2d872092decdf *tools/gate/core-clippy.toml
$ sed -n 1,5p CLAUDE.md
# Rigid-body physics engine in Rust

A from-scratch 3D rigid-body engine for developers of co-op games (Unity first, Unreal later).

## Start of every session
[...]
$ git apply --check <patch>   (a second time, on the clone that already has the changes; this must fail)
error: patch failed: CLAUDE.md:1
error: CLAUDE.md: patch does not apply
error: patch failed: tools/gate/core-clippy.toml:34
error: tools/gate/core-clippy.toml: patch does not apply
exit code: 1
$ git apply --check --reverse <patch>
exit code: 0

=== each change alone, on a third clone
$ git apply --include=CLAUDE.md <patch>
exit code: 0
 M CLAUDE.md
$ git apply --include=tools/gate/core-clippy.toml <patch>
exit code: 0
 M CLAUDE.md
 M tools/gate/core-clippy.toml

=== the project itself (read only): does the patch fit the files as they are now?
$ git apply --check docs/phases/phase-02/P02-locked-files.patch
exit code: 0
(no line above = both locked files are unchanged in the project)
```

The two hashes are the ones the patch's header gives for "after". **Read the header's
section "READ THIS BEFORE YOU LOCK":** once the locked list has 74 methods, the five
copies in the crates differ from it until they are copied again, and the gate checks that
they are equal. The header gives three ways to order the steps (question 3).

Also checked: the Phase 1 brief patch is fully applied.
`git apply --check --reverse docs/phases/phase-01/P01-brief.patch` gave exit code 0.

### 1. The toolchain

In the project folder, after the pin:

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
2026-11-25)`, LLVM 23.1.5. Before the pin, outside the project, `rustup show` listed one
toolchain, `stable-x86_64-pc-windows-msvc (active, default)`, with the one target
`x86_64-pc-windows-msvc`, and the same two version lines.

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
crates has "no dependencies". `phys_acceptance` has dev-dependencies only. The gate's
forbidden crate patterns against `Cargo.lock`: "58 package names in Cargo.lock;
forbidden: none".

### 4. The four commands of item 4

```
PS> cargo fmt --check
exit code: 0
```

```
PS> cargo clippy --workspace --all-targets -- -D warnings
   Compiling getrandom v0.4.4
   Compiling num-traits v0.2.19
    Checking phys_dynamics v0.0.0 (D:\dev\physics-engine\crates\phys_dynamics)
    Checking phys_world v0.0.0 (D:\dev\physics-engine\crates\phys_world)
    Checking phys_collision v0.0.0 (D:\dev\physics-engine\crates\phys_collision)
    Checking phys_ffi v0.0.0 (D:\dev\physics-engine\crates\phys_ffi)
    Checking phys_toolkit v0.0.0 (D:\dev\physics-engine\crates\phys_toolkit)
    Checking phys_wasm v0.0.0 (D:\dev\physics-engine\crates\phys_wasm)
error: linker `link.exe` not found
  |
  = note: program not found

note: the msvc targets depend on the msvc linker but `link.exe` was not found

note: please ensure that Visual Studio 2017 or later, or Build Tools for Visual Studio were installed with the Visual C++ option

note: VS Code is a different product, and is not sufficient

error: could not compile `num-traits` (build script) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `getrandom` (build script) due to 1 previous error
exit code: 101
```

```
PS> cargo test --workspace
   Compiling rand_core v0.10.1
   Compiling cfg-if v1.0.5
   Compiling getrandom v0.4.4
   Compiling windows-link v0.2.1
   Compiling fastrand v2.5.0
   Compiling once_cell v1.21.4
   Compiling wait-timeout v0.2.1
   Compiling bit-vec v0.10.2
   Compiling cpufeatures v0.3.1
   Compiling quick-error v1.2.3
   Compiling fnv v1.0.7
   Compiling num-traits v0.2.19
   Compiling windows-sys v0.61.2
   Compiling phys_ffi v0.0.0 (D:\dev\physics-engine\crates\phys_ffi)
error: linker `link.exe` not found
  |
  = note: program not found

note: the msvc targets depend on the msvc linker but `link.exe` was not found

note: please ensure that Visual Studio 2017 or later, or Build Tools for Visual Studio were installed with the Visual C++ option

note: VS Code is a different product, and is not sufficient

error: could not compile `getrandom` (build script) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `num-traits` (build script) due to 1 previous error
error: could not compile `phys_ffi` (lib) due to 1 previous error
exit code: 101
```

```
PS> cargo build -p phys_wasm --target wasm32-unknown-unknown
   Compiling phys_wasm v0.0.0 (D:\dev\physics-engine\crates\phys_wasm)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.03s
exit code: 0
```

**Passing: the first and the fourth. Failing: the second and the third.**

Extra, not one of the four:

```
PS> cargo clippy --workspace --exclude phys_acceptance --all-targets --locked -- -D warnings
    Checking phys_world v0.0.0 (D:\dev\physics-engine\crates\phys_world)
    Checking phys_toolkit v0.0.0 (D:\dev\physics-engine\crates\phys_toolkit)
    Checking phys_ffi v0.0.0 (D:\dev\physics-engine\crates\phys_ffi)
    Checking phys_collision v0.0.0 (D:\dev\physics-engine\crates\phys_collision)
    Checking phys_math v0.0.0 (D:\dev\physics-engine\crates\phys_math)
    Checking phys_wasm v0.0.0 (D:\dev\physics-engine\crates\phys_wasm)
    Checking phys_dynamics v0.0.0 (D:\dev\physics-engine\crates\phys_dynamics)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.29s
exit code: 0
PS> cargo build -p phys_wasm --target wasm32-unknown-unknown --locked --release
   Compiling phys_wasm v0.0.0 (D:\dev\physics-engine\crates\phys_wasm)
    Finished `release` profile [optimized] target(s) in 0.24s
exit code: 0
```

`phys_wasm.wasm` is 1,614,624 bytes in debug and 287 bytes in release. It exports
nothing. The build shows that the workspace compiles for wasm32 and no more.

### 5a. The gate's self-test

```
PS> python tools/gate/selftest.py
PASS  without a lock the gate is RED
PASS  lock records exactly the two real tests
PASS  clean project is GREEN
PASS  Windows line endings alone are not tampering
PASS  changed locked file is RED
PASS  a locked test that did not run is RED
PASS  an ignored test is RED
PASS  a failing test is RED even if the command exits 0
PASS  a forbidden physics crate is RED
PASS  a weakened core clippy.toml is RED
PASS  todo!() is RED
PASS  switching the lint ban off in the root Cargo.toml is RED
PASS  plan run: a new test that never ran is RED
PASS  plan run: a new test that already passes is flagged
PASS  build run: unapproved new test is not GREEN
PASS  report is written with all nine sections
PASS  notes with backticks stay inside their own block
PASS  an edited gate script is RED
PASS  outside copy: clean project is GREEN
PASS  outside copy: weaken a file then re-lock is RED
PASS  guard blocks a locked file
PASS  guard blocks a ../ spelling of it
PASS  guard blocks locked acceptance tests
PASS  guard blocks new files under .claude
PASS  guard allows ordinary source files
PASS  guard allows a new, not yet locked test
PASS  guard blocks: python tools/gate/gate.py lock
PASS  guard blocks: python3 tools/gate/gate.py report --phase 3
PASS  guard blocks: python "tools/gate/gate.py" unlock docs/BRIEF.md
PASS  guard allows: python tools/gate/gate.py check --phase 3
PASS  guard allows: cargo test --workspace
PASS  guard allows: grep -n lock tools/gate/gate.py
PASS  guard blocks an owner-only command in PowerShell
PASS  guard allows an ordinary PowerShell command
PASS  guard is wired to both shell tools
PASS  guard fails closed on missing path
PASS  guard fails closed on unreadable input

37/37 checks passed
exit code: 0
```

The self-test builds small sample projects of its own in a temp folder. It needs no
linker, because its sample commands are not real cargo builds (INFERENCE from its
passing here; I did not read every line of it for this).

### 5b. The edit of the locked brief

With the Edit tool I asked to add a blank line after line 1 of
`D:\dev\physics-engine\docs\BRIEF.md`. The tool's answer, word for word:

```
PreToolUse:Edit hook error: [python "$CLAUDE_PROJECT_DIR"/tools/guard/protect_files.py]: BLOCKED by guard: docs/BRIEF.md is locked. Do not work around this with shell commands, copies or config changes. If the file is wrong, stop and report BLOCKED with your evidence. Only the user can unlock it.
```

sha256 of `docs/BRIEF.md` before and after:
`43db1838c3664a70e989d80801831446b6bd932b8c1d6f8c86bd7590af80ff7d` both times.
`git diff --quiet -- docs/BRIEF.md` gave exit code 0. **Blocked, as it must be.**

### 5c. A HashMap in a core crate

A throwaway copy of the project outside it (in the session's temp folder). Unchanged, the
copy passes the lint command below with exit code 0. Then one function with a
`std::collections::HashMap` was added to `crates/phys_math/src/lib.rs`:

```
$ cargo clippy --workspace --exclude phys_acceptance --all-targets --locked --keep-going -- -D warnings
    Checking phys_math v0.0.0 (C:\Users\Andrew\AppData\Local\Temp\claude\s\098832697581\scratchpad\work\copy-5c\crates\phys_math)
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

error: could not compile `phys_math` (lib test) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `phys_math` (lib) due to 2 previous errors
exit code: 101
```

**The lint fails, as it must.** The same function in the other four core crates as well:
exit code 101, with the same two errors in each of `phys_math`, `phys_collision`,
`phys_dynamics`, `phys_world` and `phys_toolkit`. Control: the same function in `phys_ffi`
only, which is not a core crate and has no `clippy.toml`: exit code 0.
The command has `--exclude phys_acceptance` because of BLOCKED 2.

### G2.4, more

The five copies and the attribute, in the project (`logs/part-a/g24-unsafe-and-copies.txt`):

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
45cc81a4a1064ab6967bed12a451e07726638805e7fb6a6c7c5478f93fca98d2 *tools/gate/core-clippy.toml
45cc81a4a1064ab6967bed12a451e07726638805e7fb6a6c7c5478f93fca98d2 *crates/phys_collision/clippy.toml
45cc81a4a1064ab6967bed12a451e07726638805e7fb6a6c7c5478f93fca98d2 *crates/phys_dynamics/clippy.toml
45cc81a4a1064ab6967bed12a451e07726638805e7fb6a6c7c5478f93fca98d2 *crates/phys_math/clippy.toml
45cc81a4a1064ab6967bed12a451e07726638805e7fb6a6c7c5478f93fca98d2 *crates/phys_toolkit/clippy.toml
45cc81a4a1064ab6967bed12a451e07726638805e7fb6a6c7c5478f93fca98d2 *crates/phys_world/clippy.toml
```

An `unsafe` block added to each core crate of a throwaway copy:

```
$ cargo check --workspace --exclude phys_acceptance --locked --keep-going   (full output: t6.out)
exit code: 101
      1 error: could not compile `phys_collision` (lib) due to 1 previous error
      1 error: could not compile `phys_dynamics` (lib) due to 1 previous error
      1 error: could not compile `phys_math` (lib) due to 1 previous error
      1 error: could not compile `phys_toolkit` (lib) due to 1 previous error
      1 error: could not compile `phys_world` (lib) due to 1 previous error
      5 error: usage of an `unsafe` block
[...]
```

Every entry of the locked list used once in `phys_math` of a throwaway copy
(`logs/part-a/g24-all-70-entries.txt`). This closes D-004's "NOT TESTED: whether Clippy
accepts the list":

```
[...]
4 types and 66 methods written to crates/phys_math/src/lib.rs
$ cargo clippy -p phys_math --lib --locked -- -D warnings   (full output: t2.out)
exit code: 101
--- lines 'error: use of a disallowed type':   4
--- lines 'error: use of a disallowed method': 66
[...]
--- every path of the list against the paths Clippy named:
entries in the list: 70; distinct paths Clippy refused: 70
listed and NOT refused: none
refused and not listed: none
[...]
```

(Two more errors in that output are Rust's own deprecation of `abs_sub`, which the list
bans as well.)

### 3. The 8 deferred entries

`logs/part-a/3-deferred-entries-accepted.txt`. The list with the 8 entries in all five
core crates of a throwaway copy; the sources unchanged:

```
[...]
tools/gate/core-clippy.toml: 70 paths (4 types + methods) -> 78 paths (4 types + methods)
[...]
37:  { path = "f32::gamma", reason = "route math through the
38:  { path = "f32::ln_gamma", reason = "route math through
39:  { path = "f32::erf", reason = "route math through the d
40:  { path = "f32::erfc", reason = "route math through the
74:  { path = "f64::gamma", reason = "route math through the
75:  { path = "f64::ln_gamma", reason = "route math through
76:  { path = "f64::erf", reason = "route math through the d
77:  { path = "f64::erfc", reason = "route math through the
$ cargo clippy --workspace --exclude phys_acceptance --all-targets --locked --keep-going -- -D warnings
    Checking phys_world v0.0.0
    Checking phys_math v0.0.0
    Checking phys_ffi v0.0.0
    Checking phys_toolkit v0.0.0
    Checking phys_wasm v0.0.0
    Checking phys_collision v0.0.0
    Checking phys_dynamics v0.0.0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.42s
exit code: 0
```

**Accepted: no error, no warning.** (78 paths = 4 types + 74 methods.) By your rule they
go into the patch.

**How much "accepted" shows: little by itself.** Two controls in the same copy:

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
   |
10 |   { path = "std::f32::no_such_function", reason = "control: this function does not exist" },
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = help: add `allow-invalid = true` to the entry to suppress this warning

warning: `phys_math` (lib) generated 1 warning
warning: `phys_math` (lib test) generated 1 warning (1 duplicate)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.11s
exit code: 0
```

So Clippy 0.1.100 does not check an `f32::` or `f64::` path at all, and a misspelt entry
would be accepted in silence. Even the warning of control 2 leaves the exit code at 0
under `-D warnings`. That is why I also tested whether the entries fire
(`logs/part-a/3-deferred-entries-fire.txt`):

```
=== T3s: are the four methods callable with the pinned stable compiler? (the list with the 8 entries; every entry called once in phys_math)
[...]
$ cargo clippy -p phys_math --lib --locked -- -D warnings   (full output: t3s.out)
exit code: 101
--- error lines that are not a ban or a deprecation:
      1 error: could not compile `phys_math` (lib) due to 10 previous errors
      4 error[E0658]: use of unstable library feature `float_erf`
      4 error[E0658]: use of unstable library feature `float_gamma`
[...]

=== T3f: the same code where unstable features are switched on by force (RUSTC_BOOTSTRAP=1 and two feature gates). Not a supported build; a demonstration only
[...]
$ RUSTC_BOOTSTRAP=1 cargo clippy -p phys_math --lib --locked -- -D warnings   (full output: t3f.out)
exit code: 101
--- lines 'error: use of a disallowed type':   4
--- lines 'error: use of a disallowed method': 74
[...]
entries in the list: 78; distinct paths Clippy refused: 78
listed and NOT refused: none
of the 8 deferred, refused: ['f32::erf', 'f32::erfc', 'f32::gamma', 'f32::ln_gamma', 'f64::erf', 'f64::erfc', 'f64::gamma', 'f64::ln_gamma']
--- one of the 8 in full:
error: use of a disallowed method `f32::gamma`
[...]
   |
45 | pub fn banned_f32_gamma(x: f32, y: f32, z: f32) { let _ = (y, z); let _ = x.gamma(); }
   |                                                                             ^^^^^
   |
   = note: route math through the deterministic math module in phys_math
[...]
```

In words: on the pinned compiler nobody can call these four methods (they are unstable),
so the entries cannot matter today. Where the methods are made callable by force, the
entries refuse all 8 calls. They are spelt right.

Is the list complete with them? The Rust documentation installed with 1.100.1
(`logs/part-a/3-float-docs-scan.txt`; VERIFIED on the installed pages, not on the web):

```
f32: 121 method sections; 33 carry the heading 'Unspecified precision'
  of those, nightly-only: ['erf', 'erfc', 'gamma', 'ln_gamma']
  carry the heading and are NOT in the locked list: ['erf', 'erfc', 'gamma', 'ln_gamma']
  in the locked list without the heading: ['clamp', 'max', 'min', 'mul_add']
f64: 121 method sections; 33 carry the heading 'Unspecified precision'
  of those, nightly-only: ['erf', 'erfc', 'gamma', 'ln_gamma']
  carry the heading and are NOT in the locked list: ['erf', 'erfc', 'gamma', 'ln_gamma']
  in the locked list without the heading: ['clamp', 'max', 'min', 'mul_add']
```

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
push (yours; I did not push); a first run and its links.

UNVERIFIED, because it never ran: that the YAML is valid (no parser on this PC read it;
I read it by eye); that the two actions work as used (`actions/checkout` v7.0.1 and
`actions/setup-python` v7.1.0, pinned to the commit hashes that `git ls-remote --tags`
returned today; I did not read their release notes); that the runners offer Python 3.15;
that the Windows runner has the linker this PC lacks (INFERENCE: GitHub's Windows images
ship Visual Studio build tools).

### Step 6: the hooks settings

`.claude/settings.json` was read against the current hooks reference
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

## Known limits

1. On this PC the workspace cannot be linted or tested as a whole (BLOCKED 2). proptest
   1.12.0 has never been compiled here. That it builds with Rust 1.100.1 is INFERENCE
   from its declared minimum, 1.88.
2. The CI file has never run.
3. Clippy does not check that an `f32::` or `f64::` entry of the lint list names a real
   method. Only a test that calls each entry shows that the list works. This run did
   that once, by hand, for all 70 (and all 78). No test in the project repeats it. One
   Phase 3 test in `ACCEPTANCE.md` has a negative check that calls `f32::sin` once ("the
   lint must also refuse it: G2.4").
4. The 8 new entries cannot fire on a stable compiler. They matter on the day one of the
   four methods becomes stable.
5. **No lint stops different code under test.** `ACCEPTANCE.md` section 7 says "no
   `cfg(test)` in core crates outside unit-test modules (lint in Phase 2)". Prompt 2 has
   no step for it and I added none. Tested in a throwaway copy
   (`logs/part-a/q-cfg-not-test.txt`): a core crate with one function under
   `#[cfg(not(test))]` and one of the same name under `#[cfg(test)]` passes Clippy as the
   scaffold stands (exit code 0); with `[lints.clippy] cfg_not_test = "deny"` in that
   crate's `Cargo.toml` it fails ("error: code is excluded from test builds", exit code
   101). The gate's marker looks for `cfg!(test)` only. Question 5.
6. The crates declare no dependencies on each other, so nothing yet enforces the
   direction of `ARCHITECTURE.md` section 1.
7. The wasm32 build shows that the code compiles for that target. Nothing was run in a
   browser or any wasm host.
8. `docs/STATUS.md` is out of date below its stop notice.

## Benchmarks

NOT RUN. Part A has no code to measure.

## Scenes to open

None. There is no viewer and no physics.

## What I am least sure about

1. **Whether stopping in full was what you meant** by "stop and report". I read it
   strictly: no shell command after the block, the documents left unfinished. The cost is
   one more round with you.
2. **The six phases of item 0 c** (D-025). The approval run counted six rows without
   listing them; I took the six whose cell names no settling phase. K14 is the doubtful
   one: its cell named gates, not "none". Two choices put work on later runs (K4: one
   more number in the G2.7 report; K16: a paragraph in four plan runs).
3. **The CI file.** Never run, not parsed by a tool, action versions not read up on.
4. **"Clippy accepts the 8 entries" is weak evidence by itself** (control 1). The forced
   test is what shows they are spelt right, and it uses a build mode that is not
   supported.
5. **proptest with default features and an exact version** in a file you are about to
   lock, without having compiled it once on this PC.
6. **What the gate check will print.** I did not run it.
7. Whether `ACCEPTANCE.md` section 4's "you run it" for G2.2 is satisfied by my run.

## Questions for the user

1. **BLOCKED 1: may part A continue?** What is left: STATUS.md (with the six rows), the
   Phase 1 text checks, the gate check, the commit.
2. **BLOCKED 2: will you install the C++ build tools** (Visual Studio Installer, workload
   "Desktop development with C++": MSVC v143 and a Windows 10 or 11 SDK)? G2.7 also wants
   a C toolchain for Box3D or Jolt, and CMake is missing too.
3. **The patch: which order of steps** for the five copies of the lint list (the patch
   header's options A, B and C)? A is the shortest: you apply the patch, run the copy
   loop the header gives, and lock once.
4. **Item 0 c: are the six rows and phases right** (D-025's table)? In particular the two
   that ask something of later runs (K4, K16).
5. **The `cfg(test)` lint of `ACCEPTANCE.md` section 7:** add `cfg_not_test = "deny"` for
   the core crates in part B? It catches `#[cfg(not(test))]`. It does not catch a
   `#[cfg(test)]` item outside a test module; for that the gate would need a marker,
   and the gate's files are yours.
6. **proptest:** default features (now), or `default-features = false` with `std` only
   (fewer packages; no child process and no time limit for a test that hangs)? Decide
   before you lock `acceptance/Cargo.toml`.
7. **The `license` field** is left out of every manifest, because the license is
   [PROPOSED]. Is that right for now?
8. **G2.5:** will you create the GitHub repository and push, so that CI can run once?
   Whether it is public or private is yours.
9. **Step 6, point a:** do you want the hook in the exec form the documentation now
   prefers? The file is yours to edit.
10. Three untracked files were in `docs/phases/phase-01/` when the run started:
    `P01-run-01-REPORT.md`, `P01-run-01-DIFF.md`, `P01-run-01-evidence.json`. I take them
    to be your gate report. I did not touch them. Should a commit of mine include them?

## Plain-language explanation

Part A builds the empty house and tests the locks; it puts nothing inside. There are now
seven empty Rust crates and one empty test package, all built by one exact compiler
version. Five of the crates are "core": each carries a copy of your list of banned things
(hash maps, the standard library's math functions) and a line that forbids `unsafe`. The
point of this part is to show, before any physics exists, that the rules bite: a banned
type really fails the lint, a locked file really cannot be edited, and the gate's own
self-test passes. Two things did not go through. This PC has no Microsoft linker, so
anything that must be linked (tests, proptest's build scripts) cannot be built here. And
at the end I tripped the guard with a search pattern of my own, and stopped as ordered.

Three questions to check your understanding:

1. Clippy accepted the 8 new entries without a warning. Why is that alone not proof that
   the entries are right? (It also accepts `f32::no_such_method`. It does not check such
   paths.)
2. `cargo build -p phys_wasm --target wasm32-unknown-unknown` passes while
   `cargo test --workspace` fails. What is the difference on this PC? (The wasm build
   links with the linker that ships with Rust; a Windows test binary needs `link.exe`,
   which is not installed.)
3. After you apply the patch, the locked lint list has 74 methods and the five copies in
   the crates have 66. What does the gate say then, and who fixes it? (RED: the copies
   must equal the locked list. They are copied again, by you before the lock or by the
   next run after an unlock; the patch header gives the choices.)
