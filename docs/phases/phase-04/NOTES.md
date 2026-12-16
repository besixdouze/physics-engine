# Phase 04 notes (written by Claude Code; rewritten every run)

- Run type: **build**. Your order: "Phase 4, BUILD run."
- Model and effort (as far as you know them): Claude Fable 5.2 (`claude-fable-5-2`).
  Effort setting: not known to me.
- Date: started 2026-12-15. HEAD at the start: 1ebd516. Lock code of the order: the
  placeholder `<PASTE CODE>` was still in the text. Lock code the gate check printed at the
  start: **d1ea4735797f** (the gate's output, not your word).
- Your order is **D-044** in `docs/DECISIONS.md`; the plan is `PLAN.md` next to this file.
  The notes of plan fix run 2 are `git show 1ebd516:docs/phases/phase-04/NOTES.md`.

**This file is written as the run goes. While this line is here, the run is not finished.**

## Progress

| Step of PLAN.md | Commit | State |
|---|---|---|
| D-044 recorded | 7db7f30 | done |
| 1 boxes | 5c33a57 (with a wrong message, see "My slips") | done. Unit tests only; it turns no acceptance test green |
| 2 the tree | "P04 build: step 2" | done. Unit tests only. Box2D 2.4.1's tree was opened (MIT); the code was written from the description, not ported. An insertion always goes down to a leaf, so the height has a proof (at most 34 for 2^24 shapes) and the fixed stack of 64 cannot run out |
| 3 pairs | | |
| 4 boxes in the image | | |
| 5 `reserve` | | |
| 6 world bound | | |
| 7 queries | | |
| 8 E5, E6, CI patch | | |
| 9 benchmarks | | |
| 10 viewer | | |
| 11 documents | | |

## Choices of mine inside the plan (for D-045)

1. **The turn of a motion between two known poses is the chord, `2 sin(angle / 2)`, and not
   the angle** (`phys_collision::chord`; `MATH.md` 5.2 says `r_max * angle`). A point at
   distance `r` from the axis moves exactly `r` times the chord in a straight line, so the box
   still holds the shape all the way, it is never larger than the spec's, and it needs no
   trigonometric function. For a moving kinematic shape it is `|w| T`, as PLAN.md C2 says.

## My slips

1. **The guard refused three read-only commands that named a locked file:** `sed -n` on the
   gate script, on `acceptance/tests/support/p04_bp.rs` and on `docs/ROADMAP.md`. Nothing
   was written. Each was redone once with the Read tool, as your rule says. The second and
   the third should not have happened after the first.
2. **Commit 5c33a57 has the wrong message.** It says "D-044 …" and holds the code of step 1.
   I sent the commit together with the writing of its message file, and that write had been
   refused. The history is not rewritten (your decision for the same slip in Phase 3).
