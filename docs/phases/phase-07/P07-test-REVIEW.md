# Phase 7 test review (before the tests are locked)

- Run type: **review of the tests** (2026-12-30). Reviewer: Claude Fable 5.2 (`claude-fable-5-2`). I did not write
  the plan, the tests or the planner's engine: Claude Opus 5.6 did. In the project I edited this file, `docs/STATUS.md`
  and `docs/DECISIONS.md` (D-066, the user's decisions, recorded first). No patch is applied in the project; no engine
  code, no test, no patch and no locked file is changed.
- HEAD at the start: 6b6b900. Lock code named in the order: 74591cdeb2cd (112 files, 107 tests).
- Evidence folder: `D:\dev\phase-07-evidence\review-1\` (my engine, my wrong engines, raw output).
- **This file is saved as the work goes on. IT IS NOT FINISHED: it has no verdict yet.** A section that says
  "open" has not been done.

## Verdict

**None yet.** The review is running.

## Findings, ranked

None ranked yet. What the reading alone showed, before anything was run (each still has to be measured):

- R1 (judge, `p07_judge.rs`). `judge` ends with `Ok` and `seen.stuck = true` where its own search finds no way out
  of the contacts that were found ("the contacts push against each other"), and `led_out` ends with `Ok(round)` in
  the same case. Rule 5 is then not judged. `stuck`, `again` and the number of rounds are printed by
  `p07_mesh.rs` and `p07_seams.rs`, and no line asserts a limit on any of them.
- R2 (`p07_compound.rs`). `at_07_03_a_compound_at_a_mesh` calls `judge` directly, without `led_out`: for a deep
  shape rules 5 and 6 are not asked at all there.
- R3 (judge). Rule 6 is asked only when the shape is in by 5 mm or less and is not deep.
- R4 (`p07_bad_mesh.rs`, `own_report`). A side with two triangles that run the same way counts in `turned_edges`,
  in `open_edges` and in `loose_edges` at once; the triangles of a crowded side that find no partner likewise. One
  fault is told three times. `inside_out` is a property of the whole mesh: a closed part that is inside out beside
  an open sheet, or beside a larger right part, is not told.
- R5 (`mesh.rs`, the comments of `MeshReport`). "Counted once for each triangle that has one" against the test,
  which counts each (triangle, side).
- R6 (`p07_alloc.rs`). `debug_contacts` is not watched, and the step computes no contacts before Phase 8.

## What each engine passed

Open.

## Not checked

Open.

## What I am least sure about

Open.

## 0. The start of the run

- `git status --short`: clean. HEAD 6b6b900, branch main.
- The lock file `tools/gate/protected.lock.json`, read with the Read tool: 112 lines of files (lines 4 to 115) and
  107 lines of tests (lines 118 to 224). `git diff --name-only 3dd3062 HEAD` names no file of the lock.
- **The lock code is the one of the order: 74591cdeb2cd.** Command:
  `python tools/gate/gate.py check --phase 7 --type plan`, run on the project as it was at the start (nothing
  applied). Its last lines:

  ```
  VERDICT: RED
    [red] The plan run added no acceptance tests named p07_*.
    [warn] 63 code markers to read (see the marker list)
  Lock code: 74591cdeb2cd
  ```

  RED for the one reason that the plan run names: no test of Phase 7 is in the tree before this review. Format,
  clippy, the workspace tests, the 107 locked tests in debug and release and the Unity tests ran inside it and
  raised no other line.

## 1. A second right engine (item 1)

Open.

## 2. The judge (item 2)

Open.

## 3. The edge rule (item 3)

Open.

## 4. Bad meshes and the report (item 4)

Open.

## 5. The oracle (item 5)

Open.

## 6. Wrong engines (item 6)

Open.

## 7. The tests against their texts (item 7)

Open.

## 8. The patches in a fresh clone, and the gate check (item 8)

Open.

## 9. CI (item 9)

**CI run 52827031131 on commit 6b6b900 ran and is green: every job succeeded.** It did start; it waited 3 hours 45
minutes for its first machine (created 19:48:39 UTC, first job started 23:33:54 UTC).

Command: `gh run view 52827031131 --json status,conclusion,headSha,event,createdAt,updatedAt,name,jobs`. Output, in
short: `"status":"completed","conclusion":"success","headSha":"6b6b900c9790c50dc7e519b9ca0762267c6c07cf","event":"push"`.

| Job | Result | Started (UTC) | Took |
|---|---|---|---|
| checks (ubuntu-latest, debug) | success | 2026-12-30 23:33:58 | 20 min 17 s |
| checks (ubuntu-latest, release) | success | 23:33:59 | 5 min 07 s |
| checks (windows-latest, debug) | success | 23:33:54 | 28 min 39 s |
| checks (windows-latest, release) | success | 23:33:54 | 7 min 20 s |
| checks (macos-latest, debug) | success | 23:43:56 | 26 min 15 s |
| checks (macos-latest, release) | success | 2026-12-31 00:21:08 | 6 min 39 s |
| every system got a machine | success | 00:27:54 | 3 s |
| state hashes equal on every platform that ran | success | 00:28:10 | 5 s |

This run holds the 107 locked tests only: no test of Phase 7 is in the tree. The longest job today is 28 min 39 s
(Windows, debug) of the 60 minutes; what the 29 new tests add to it is in section 8.

## 10. The decisions of D-066, held against the evidence of this run

Open.

## Questions for you

Open.

## Slips of this run

1. **A read-only command named a locked file and was refused.** I wanted to count the files and tests of the lock
   with a `python -c` line that opened `tools/gate/protected.lock.json`. The guard refused it ("the command names
   tools/gate/protected.lock.json, a protected file, and 'python' is not one of the commands the guard knows to be
   read-only"). Nothing ran and no file changed. Redone the allowed way, once: the file was read with the Read tool
   and the lines were counted there. No script was written to get past the guard.
