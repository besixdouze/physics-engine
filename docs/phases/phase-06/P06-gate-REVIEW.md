# Phase 6 gate review

**State of this file: IN PROGRESS.** It is saved and pushed often because the PC can crash. A part
that says NOT YET is not done; the verdict comes last.

- Reviewer: a session that did not build Phase 6. The build is by another session.
- Date: 2026-12-28. Reviewed commit: `3dd3062` (the lock commit) with `af00ea1` on top (D-061,
  documents only).
- Lock code at the start: `74591cdeb2cd`, 112 files, 107 tests. It is what the order says.
- No engine code, no test and no locked file was changed. Faults and debug prints were made in a
  `git clone` outside the project (`D:\dev\phase-06-evidence\gate-review\clone`), which is restored
  after each.

## 0. Before the review

| What | Command | Result |
| --- | --- | --- |
| Lock code | `python tools/gate/gate.py check --phase 1 --type docs` | `VERDICT: GREEN`, `Lock code: 74591cdeb2cd` |
| Files and tests in the lock record | counted with the search tool | 112 files, 107 tests |
| Work tree | `git status` | clean, HEAD `3dd3062` |
| D-061 | `docs/DECISIONS.md`, rows K26 and K27 of `docs/STATUS.md` | written, commit `af00ea1`, pushed |

## 1. The oracle of this review (item 2 of the order)

It is in `D:\dev\phase-06-evidence\gate-review\oracle` (a crate of its own, outside the project;
it calls the four public functions of `phys_collision` and nothing else of the engine). It shares
no code and no method with `acceptance/tests/support/` or with `narrow/oracle.rs`:

- A shape is a core of corners (1 for a sphere, 2 for a capsule, 8 for a box, the corners of the
  asset for a hull) and a radius. The faces of a hull are found by trying every three corners.
- Distance of two cores that are apart: the least over every corner against every triangle and
  every edge against every edge, in `f64`. Depth of two cores that overlap: the least overlap over
  every face normal and every cross product of two edges.
- The oracle proves itself (`gate_oracle selftest`): 20 answers known by hand; 420 hulls are
  closed surfaces (Euler); for 36,268 pairs that are apart the two closest points and the best
  two planes agree to 3.2e-8 of the size (so the distance is neither more nor less); for 1,236
  pairs that overlap none of 3,000 directions each is less deep than the least.
- Contacts are judged by what must hold, not by a second clipping: every point on both surfaces,
  its two places opposite along the normal, the deepest point as deep as the pair, no two points
  with one ID, nothing beyond the margin, and for flush faces the rule of AT-06-02 (90% of the
  shared area, or of the most that four of its corners can cover) with the shared polygon cut in
  `f64` and every four corners tried.
- A cast is judged by the gap along the motion, which is a convex function of the time: thirds
  find its least value, halves find the first touch.

Pairs are made hard on purpose: needles and plates (aspect 100 to 1,000), nearly parallel faces
and edges (turned by 1e-9 to 1e-2 rad, or by nothing), equal shapes on each other and at one
place, sizes from 1 mm to 100 m against each other, corner on corner, gaps of exactly 0, of
+-1e-10 to 1e-6 m, at the margin +-1e-7 to 1e-3 m, and a quarter of them up to 4,000 m from the
origin. One pair in eight is plain.

### 1.1 Distance, depth, direction and contact points: 2,000,000 pairs

`gate_oracle static 0x6a7e0006 62500 10` and `gate_oracle static 0xd1ce5eed 62500 10`: 62,500
pairs for each of the 16 ordered pairs of kinds, twice. Outputs: `static-1.txt`, `static-2.txt`
in the evidence folder.

RESULTS: see section 3 (NOT YET written out in full).

### 1.2 Casts: 560,000

`gate_oracle casts 0xca570006 20000 10` and `gate_oracle casts 0x7e57ca57 15000 10`.

RESULTS: NOT YET written out.

## 2. Gate check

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

## 3. Findings so far (to be ranked at the end)

**F1. The search for the closest points can stop without its proof and still say "apart".**
`narrow/closest.rs`, `search`: when the next simplex is not nearer than the last one
(`dot(next.nearest, next.nearest) >= square`), the loop ends with `Ended::Apart`. `Apart` means
proven everywhere else (`look` in `cast.rs` trusts its distance and its direction; `solid_contact`
takes its direction as the contact normal). But this exit is taken without
`square - ahead <= GJK_REL_EPS * square`. Measured with a debug print in the clone: on the two
pairs below the search left by this exit with `(square - ahead) / square` of 285 and of 2.2e9,
where the proof needs 1e-12. Nothing is counted in `LimitHits`.

- A cast inside the sizes of the acceptance tests, two needle hulls (half lengths 0.34 m and
  3.3 m): `gate_oracle onecast 0xca570006 15 5482`. The time is right (4e-10 of the motion
  early). The normal is 57 degrees from the direction in which the shapes meet, and along it the
  shapes overlap by 3.5 cm at the touch. Round 3 had the right direction at a gap of 6.6e-9 m;
  round 4 looked at a gap of 1.6e-11 m, the search stalled there, and its direction replaced the
  good one.
- A contact, 0.6 mm hull at a 12.9 m hull, 3.3e-7 m apart:
  `gate_oracle one 0xd1ce5eed 15 3429`. `distance` says 5.18e-7 m (true: 3.28e-7 m),
  `Separated`, 7 rounds; the contact normal is 30 degrees off and the shapes overlap by
  0.147 mm along it, a quarter of the small shape. 187 such contacts in 2,000,000 pairs, every
  one with sizes more than 10,000 to 1 and less than 1e-6 m apart; none within the sizes of the
  acceptance tests.

How often, and the smallest repair: NOT YET.

## 4. Slips of this run

1. One shell command named locked files (`wc -l` on files of `acceptance/tests`). It was not
   refused and wrote nothing, but the rule is that no shell command names a locked file. Since
   then they are read with the Read and Grep tools only.

## 5. Everything else

NOT YET: items 1 and 3 to 12 of the order, the gate items, the judgement of the build.
