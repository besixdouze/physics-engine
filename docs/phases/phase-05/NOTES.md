# Phase 5 notes (written by Claude Code; rewritten every run)

- Run type: **build**. Your order of 2026-12-22: "Phase 5, BUILD run."
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`). Effort
  setting: not known to me. No sub-agents so far.
- Date: started 2026-12-22. HEAD at the start: a58ef31 ("P05 tests locked"). Lock code in force:
  **3059ba8ac36b** (your word; the gate check printed the same at the start).
- The notes of the plan fix run are `git show a58ef31:docs/phases/phase-05/NOTES.md`.

**THIS RUN IS IN PROGRESS. These notes are the crash log of the run: after every step they say
what is done and what is next. The report from the template replaces them when the run ends.**

## Where the run stands

| Step of PLAN.md section 2 | State | Commit |
|---|---|---|
| D-050; the start checks | done | ffb8ecf |
| 1 handles as bits; `body_slots`, `body_at` | done: two new unit tests of `phys_world` (102 pass); `to_bits`, `from_bits`, `body_slots`, `body_at` are no longer stubs | this commit |
| 2 the set mass | **next** | |
| 3 `OutOfMemory` | | |
| 4 `phys_ffi`: the conversion | | |
| 5 `phys_ffi`: the registry, the guard, the 14 functions | | |
| 6 the float probe | | |
| 7 E5: the hash file of Phase 5 | | |
| 8 the Unity package | | |
| 9 N-mutations | | |
| 10 the spike | | |
| 11 two scenes; benchmarks | | |
| 12 documents | | |

## The start checks, RUN on 2026-12-22

- **The lock code.** `python tools/gate/gate.py check --phase 1 --type docs` printed
  `Lock code: 3059ba8ac36b`, and no line "Locked files were modified". Its verdict is RED on "31
  forbidden code markers", which are the stubs this run replaces. **Why phase 1:** the lock code
  does not depend on the phase, and at phase 1 the check starts no cargo command, so it takes
  seconds. The full check (`--phase 5 --type build`) was started first and died with the PC (next
  item). It is run in full at the end of the run.
- **The PC went down at 21:34:36** (Windows' log: "The previous system shutdown at 9:34:36 PM on
  12/22/2026 was unexpected"), while the first gate check was in `workspace-tests`. After the
  restart: `git status` showed one modified file, `docs/DECISIONS.md`, which held D-050 as I had
  written it before the crash, whole; `git fsck` printed six dangling blobs and nothing else, exit
  code 0.
- **CI on your push** (run 51224490998, commit a58ef31): Windows and Linux ran. On each, exactly
  22 tests fail, the 22 of Phase 5 (`e6_the_calls_of_every_frame_allocate_nothing`, the two
  `at_05_01_*`, the hash test of Phase 5, the eight `at_05_02_*`, `at_05_03_float_environment`,
  the five `at_05_04_*`, the four `at_05_05_*`); every other test result line says `ok`. **macOS
  got no machine:** its job is `cancelled` with no step, and the job "every system got a machine"
  says "NOT RUN in try 1 of 6: macos-aarch64. This is not a test result." The hash comparison
  failed for lack of files, as it must while the tests fail.
- **The editors** (`C:\Program Files\Unity\Hub\Editor`): `6000.3.9f1` and `6000.7.1f1`, each with
  `PlaybackEngines/windowsstandalonesupport`.

## BLOCKED

None so far. The guard has refused nothing so far.
