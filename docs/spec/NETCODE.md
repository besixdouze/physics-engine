# Netcode readiness

Phase 1, written 2026-12-02. **Status: proposed.** No engine code exists. No size or time
in this file is a measurement.

**The engine does no networking.** This document says what the engine provides so that a
game's netcode, of either kind, can be built on it, and what the engine never does.

Path A or B is not decided (D-001, D-006). Section 10 says what would be unused under
Path B.

## 1. Two networking models, both supported (BRIEF 5.4)

| Model | What the netcode does | What it needs from the engine |
|---|---|---|
| Rollback or lockstep | sends inputs; on a late input, restores an old state and re-simulates | fixed ticks, determinism, fast complete save and restore, a state hash, a cheap step |
| Host-authoritative with prediction or state sync | the host sends states; clients correct toward them | read and set body state in batches, corrections that do not disturb resting bodies, a list of what changed, a way for late joiners to get the whole world |

The engine forces neither. Rollback suits small active scenes; host authority suits big
ones (RESEARCH.md section 11; BC-02).

## 2. Two snapshot formats [PROPOSED; BC-17]

| | In-process rollback snapshot | Portable image |
|---|---|---|
| For | rollback inside one running game | late join, replay files, bug reports, desync dumps |
| Made by | `world.save_rollback(&mut snap)` | `world.write_image(&mut bytes)` |
| Form | copies of the world's arrays into buffers the snapshot owns and reuses | one versioned, little-endian byte stream, the same on every platform |
| Includes derived data | yes (the broad-phase tree is copied to save a rebuild) | no (rebuilt on load) |
| Accepted from outside | **never**. It is a Rust value, not bytes. It can only be restored into the world it came from, or one with the same layout signature (defined below the table) | **yes, and never trusted**: section 6 |
| Allocation | none after its buffers reach size | caller's buffer |
| Cost | proportional to its size. **Not O(1).** Measured in phase 14 | the same, plus validation on load |

- Both hold the same state (section 3). AT-14-07 checks that restoring from either gives
  the same hashes afterwards.
- **Layout signature** (the first text used the words and did not define them; defined in
  the fix run for review finding R21; unreviewed, [PROPOSED]). A `u64` that every world
  and every rollback snapshot carries: a hash of the engine version and the determinism
  version, which fix the record layouts. `restore_rollback` compares it first and returns
  `VersionMismatch` if it differs. Capacities are not part of it, so `reserve` does not
  change it: a snapshot holds slot counts and the entries in use, not capacities, and a
  snapshot saved before a `reserve` restores into the same world after it. A restore
  never changes a capacity. If a snapshot's counts are above the target world's
  capacities, `restore_rollback` returns `CapacityExceeded` with the kind and the count,
  and the world is unchanged. Assets: every asset the snapshot refers to (section 3) must
  be registered in the target world in the same slot with the same ID and hash
  (`AssetMissing` if the ID is not registered, `AssetMismatch` if it is with another hash
  or in another slot), as for an image (section 4). Not yet covered by a test of its
  own: AT-14-01 and AT-14-07 restore into the same world without a `reserve` in between.
  Listed in NOTES.md as an open point.
- **A restore returns the world exactly to the saved state, the asset table included**
  (changed in the Phase 3 fix run after the gate review, finding M2; the user's decision
  of 2026-12-13, `docs/DECISIONS.md` D-039).
  - An asset registered after the save is **removed** by the restore. The host registers
    it again if it still needs it; registered in the same order, it gets the slot and
    the hash it had.
  - So the state hash after a restore equals the hash at the save, and a peer that never
    registered the asset has the same hash. Section 3 puts the asset rows in the hash,
    and AT-03-08 says "restore must give the same bits, or replay diverges": both hold
    only with this rule.
  - No shape of the restored state can name a removed asset, because the shapes are the
    saved ones. Until the asset is registered again, `create_shape` with it returns
    `AssetMissing`.
  - The first text said "assets registered after the save stay registered". Then a peer
    that registered an asset on a mispredicted input and rolled back had the right
    bodies and another hash: a false desync (gate review, probe `assets`).
  - Unit test: `phys_world`,
    `state::tests::a_restore_removes_the_assets_registered_after_the_save`. No locked
    test registers an asset between a save and a restore yet (`docs/STATUS.md`,
    reminders for the Phase 4 plan).
- "Only what changed" snapshots (Photon Quantum 3.1 has such a mode, RESEARCH.md section
  11) are **not in version 1**. They are an optimisation to consider with phase 14's
  numbers.
- The arena-copy design (unified-box3d: 58 microseconds for 1,000 boxes, its own number)
  needs `unsafe`, which core crates forbid (`ARCHITECTURE.md` 10). What the safe design
  costs against that is measured, not assumed.

## 3. Exactly what a snapshot contains

Everything that affects the future (BRIEF section 6). In the portable image the sections
come in this order. The state hash runs over sections 2 to 10 (`DETERMINISM.md` 5).

| # | Section | Contents |
|---|---|---|
| 1 | Header | magic, image format version, determinism version, engine version, total length, section table, flags |
| 2 | World | tick number; every setting that affects results: tick length (whole nanoseconds), substeps, gravity, every constant of `MATH.md` section 1, sleeping on or off, solver settings |
| 3 | Asset references | per asset slot: asset ID (`u64`), content hash (`u64`), kind. **No asset data** |
| 4 | Bodies | slot count; per slot: generation and in-use flag; if in use: position, orientation, linear velocity, angular velocity, force sum, torque sum, inverse mass, inverse principal moments, principal-frame rotation, centre-of-mass offset, gravity scale, linear and angular damping, sleep timer, flags (type, enabled, bullet, asleep), first shape, user tag |
| 5 | Body free list | free slot indices in stack order |
| 6 | Shapes | per slot: generation and in-use flag; kind; size data or asset slot; local pose; material (static and kinetic friction, restitution, rolling and spinning terms, combine modes, material ID); filter; trigger flag; body index; next shape of the body; **enlarged AABB** |
| 7 | Shape free list | as 5 |
| 8 | Joints, then the joint free list | per slot: generation; kind; bodies; local anchors and axes; limits, spring settings, motor target and limit, grab target and force limit, break limit; **accumulated impulses**; flags (enabled, bodies collide, broken) |
| 9 | Manifolds | every manifold in the buffer, those carried over for sleeping pairs included (`MATH.md` 12). Count; in ascending key order: key, normal, pair material values, point count; per point: both local anchors, separation, feature ID, **accumulated normal impulse and tangent impulse as a world vector** (`MATH.md` 9.2; the first text stored two tangent numbers: fix run, review finding R19), approach speed at tick start, **the slip flag of `MATH.md` 9.3** (one bit per point: whether the point's slip was above `STATIC_FRICTION_SPEED` at the last tick start; added in fix run 3 for open point O-1, unreviewed (fix run 3)); rolling and spinning impulses |
| 10 | Events | the last tick's event list, in order (the game can still read it, so it is state) |
| 11 | End marker | length check |

**The changed-body set is not state (changed in the fix run, review finding R7;
unreviewed).** It was section 11 and inside the hash. But `copy_changed_bodies` clears it,
and reads are not part of the input stream (`DETERMINISM.md` 1), so two peers with the same
physics that polled at different times had different hashes. It is now host-side
bookkeeping: one bit per body slot, kept beside the state, set when a body moves, wakes,
sleeps or is set, cleared by the read. It affects no result. It is not in either snapshot
kind and not in the hash. **After a restore** from either kind every body in use is marked
changed, so the game reads everything once. Its buffer is sized with the body capacity, so
it never allocates in `step()`.

What BRIEF section 6 lists, and where it is:

| BRIEF item | Where |
|---|---|
| bodies, forces | 4 |
| joints and impulses | 8 |
| contact cache and warm-start impulses | 9 |
| broad-phase state | the enlarged AABBs in 6. The tree's shape is derived and changes no result (`MATH.md` 5.3) |
| sleep timers | 4 |
| islands | **derived**: rebuilt every tick from sections 4, 8 and 9 (`MATH.md` 12). Sleep flags are in 4 |
| handle generations and free lists | 4 to 8 |
| pending events | 10 |
| settings | 2 |
| per-object properties changed at run time | 4, 6, 8 (properties live in the records, so a change is state) |
| bodies and joints added or removed | 4 to 8 |
| RNG state | none exists. If one is added it gets a section |

**Rule for later phases (CLAUDE.md, "Determinism"):** a run that adds simulation state adds
it to this table, to both snapshot kinds and to the hash in the same run. AT-03-08 reads
the field list from the snapshot schema, so a field that is saved and not hashed fails.

Size, as arithmetic on these field lists only (check script N): 156 bytes per body, 128
per shape, 264 per four-point manifold (248 before the fix run: the tangent impulse grew
from two numbers to three); 1,000 bodies with one shape and three manifolds each is about
1.1 MB. G14.2 measures the real size. (Fix run 3, unreviewed (fix run 3): the slip flags
of row 9 are counted as four bits in the word of the point count, so the 264 is
unchanged. They are state like the impulses beside them: saved in both snapshot kinds
and hashed.)

## 4. Static assets: by reference

- Hulls and meshes are registered with an **asset ID** chosen by the game (`u64`). The
  engine computes a **content hash** over the canonical input data (vertex and index
  bytes, little-endian) and the asset builder's version.
- Snapshots carry only the pair (ID, hash) per asset slot.
- Loading an image: every referenced ID must already be registered in the asset table
  given to the loader. Not there: `AssetMissing`. There with another hash:
  `AssetMismatch`. In both cases no world is produced (AT-07-04).
- So a 100,000-triangle level adds 16 bytes to a snapshot, not megabytes (PROBLEMS.md P12).
- The hash is 64-bit FNV-1a [PROPOSED]. It catches honest mismatches (a different build of
  the level). It is not protection against someone crafting a collision on purpose; it
  does not need to be, because asset data is never loaded from a peer.

## 5. Versioning

- **Image format version**: the byte layout. The loader accepts the versions it lists and
  returns `VersionMismatch` for any other. No guessing.
- **Determinism version** (`DETERMINISM.md` 1): whether a restored state will evolve the
  same way. A loader given another determinism version returns `VersionMismatch` unless
  the caller passes "load for inspection", which is meant for bug reports.
- Each section has its own kind and length. Unknown section kinds are an error [PROPOSED:
  strict, because a reader that skips what it does not understand can restore half a
  world].
- Replay files (phase 16) are: one image, then the input stream, then periodic hashes.

## 6. Bytes the engine did not write

A portable image from a peer, a file or a bug report is **untrusted**. Loading it returns
a valid world or an error. Never a panic, a crash, an out-of-bounds access, an endless
loop or an unbounded allocation (BRIEF section 6; PROBLEMS.md P11).

**Validation, in stages. Nothing is written to any world until every stage has passed.**
1. **Frame.** Magic and versions; the stated total length equals the number of bytes
   given; the section table lies inside the bytes; sections are in order, do not overlap
   and are all present exactly once.
2. **Counts before memory.** Every count is checked against two limits before anything is
   allocated: the caller's limits (maximum bodies, shapes, joints, manifolds, events) and
   the section's own length (`count * record size <= section length`). So a declared size
   can never make the loader allocate more than the input's real size or the caller's
   limit allows.
3. **Records.** Every float is finite. Quaternions have unit length within 1e-3. Enums
   are in range. Every index is in range and points at a slot that is in use. Generations
   are not zero. Flag combinations are possible ones (a static body has inverse mass 0;
   since the Phase 3 fix run, D-039: a static or a kinematic body has no force and no
   torque waiting, as a static body has no velocity).
   **A position must be finite, and nothing else is asked of it.** The world bound
   (`ARCHITECTURE.md` 4.2) is a rule for commands, not for images. **Any image the engine
   writes, its loader must accept** (the user's decision of 2026-12-14,
   `docs/DECISIONS.md` D-042, point 2): a body can leave the bound during a step, is
   counted and not touched, and the image of that world must load. So the loader takes a
   body outside the bound and counts it as the step does; the count is
   `World::out_of_range_bodies` of the world it returns. (The first text said "Positions
   lie within a stated world bound". Phase 3 had no bound, D-034; commands have it since the
   Phase 4 build run.) The image with which AT-03-12 makes a state non-finite keeps its
   body at the origin, with a velocity of `-f32::MAX` and a gravity scale of `f32::MAX`
   (D-036). Both are finite, so this stage takes them, and the step reports `NonFinite`.
   A flag change that makes a static body kinematic is a possible combination (both have
   inverse mass 0) and is taken as well (AT-03-08).
   **An enlarged box** (image format version 2, `SNAPSHOT.md` 4) has finite numbers and no
   minimum above its maximum.
   **A set mass** (image format version 3, `SNAPSHOT.md` 4; Phase 5 build run, D-048) is the
   zero with no bit set, for "from the shapes", or a mass `set_body_mass` takes: positive,
   finite, with an inverse that is a finite `f32`.
4. **Structure.** Each free list contains exactly the free slots, each once (checked with
   a bit set, so a cycle cannot loop). Each body's shape list is acyclic and every shape
   on it names that body. Manifold keys are strictly ascending, name two live shapes on
   different bodies, and have 1 to 4 points with non-negative normal impulses. Joints name
   live bodies. Every asset slot referenced exists and matches (section 4).
5. **Build and swap.** A new world is built in fresh storage, derived data is rebuilt, and
   only then is it returned. `read_image` returns a new `World`. There is no loader that
   overwrites a live world while reading.

- Every loop is bounded by a validated count. Loading time is linear in the input, plus
  the tree build.
- **What validation does not judge:** whether the state is sensible. A hostile peer can
  send a well-formed world where everything moves at 10 km/s. The engine guarantees memory
  safety and termination. Whom to trust is the netcode's decision.
  - **Nor whether a stored enlarged box holds its shape** (D-042, point 1; accepted,
    D-044). Such a box is kept and not used: the broad-phase takes the
    box a refit gives in its place (`MATH.md` 5.2), so a wrong box in an image costs no
    pair. The engine's own images never have one.
  - **Nor whether a body's stored inverse mass is the inverse of its set mass** (Phase 5 build
    run), as the mass is not judged against the shapes. The bits are kept; the next command
    that recomputes the mass (a shape attached or removed, a change of type, `set_body_mass`)
    uses the set mass. The engine's own images have the two in step.
- **Fuzzing (gate G14.3; AT-14-03) [PROPOSED tools]:**
  - `cargo-fuzz` (libFuzzer) on the loader, on Linux CI. It needs a nightly toolchain
    (VERIFIED, its README), so it runs as a separate job outside the pinned build and can
    never be the only evidence.
  - An in-tree seeded mutation fuzzer as an ordinary test on the pinned toolchain: valid
    images with bytes flipped, sections cut, lengthened and reordered, and every count set
    to 0, 1, its limit, its limit + 1 and the maximum integer.
  - Property tests (`proptest`) for "write, read, write gives the same bytes".

## 7. What rollback netcode gets

- One fixed tick per `step()`; no time argument.
- Determinism as defined in `DETERMINISM.md` 1, over the stream of commands and ticks.
- `save_rollback` and `restore_rollback` with no allocation after warm-up.
- `state_hash()` to compare peers and find a desync early.
- Events carry their tick number. During re-simulation the engine produces events again;
  the netcode decides which the game should hear. The engine cannot know.
- **Cost is the limit, and it is stated.** Re-simulating `k` ticks costs at least
  `(k + 1)` steps plus saves and a restore. G14.6 measures 5, 10 and 25 ticks at stated
  body counts. BC-02's second goal (200 awake bodies in 0.5 ms per tick) is a placeholder
  until the phase 8 prototypes give a first number.
- Peers must issue the same commands in the same order, including creates and destroys,
  or handles will not match (`ARCHITECTURE.md` 3).

## 8. What host-authoritative netcode gets

- `copy_body_states` and `copy_changed_bodies`: one call each per frame, into the caller's
  buffers.
- `set_body_state(handle, state, wake_mode)`:
  - `Keep`: a resting or sleeping body given a resting state stays as it is. Its contact
    impulses are kept. This is the call for periodic corrections (PROBLEMS.md P06).
  - `Auto`: wakes only if the new state differs by more than `LINEAR_SLOP` or
    `SLEEP_SPEED`.
  - `Wake`: always wakes.
- **Rounded states are expected.** A network sends rounded numbers. A correction that
  moves a body by a fraction of a millimetre into its neighbour is pushed out at a bounded
  speed (`MATH.md` 8.4), not launched. KT-2 and AT-14-04 test exactly this, with an awake
  stack and the rounding stated there.
- A correction that teleports a body removes its old contacts' impulses only for the
  manifolds whose feature IDs no longer match; the rest keep their warm start.
- Late joiners: the portable image.
- **Smoothing a correction for the eye** is the renderer's job. It never changes
  simulation state (BRIEF 5.4).

## 9. What the engine never does

It does not open a socket, send or receive anything, compress, encrypt or authenticate. It
does not choose who is in charge, predict inputs, keep an input history, decide what each
player needs to know, synchronise clocks, or smooth motion for display. It does not round
states for the wire. It does not call back into the game.

`tools/netlab` does some of these, as a test harness outside the engine: a simulated link
with latency, jitter and loss, a simple rollback loop and a simple host-authoritative
loop. It ships as a tool, never inside a core crate.

## 10. Under Path B (build on Box3D or Rapier)

- **Unused as written:** sections 3, 5 and 6. The snapshot's contents, format and safety
  would be the chosen engine's. Rapier has serialisable state; Box3D has recording; the
  unified-box3d fork has whole-world snapshots and says loading is safe on any bytes
  (COMPARISON.md; that claim was read, not tested).
- **Cannot be promised from here:** validation of hostile bytes, unless that engine does
  it or a validating wrapper is written around its format; "state not copied twice".
- **Kept:** sections 1, 7, 8 and 9 as the contract of the layer, section 4's asset rule at
  the layer, and the netlab. KT-2 is the test of section 8 on that engine.

## 11. What I am least sure about

1. **Section 2's safe array copy against an arena copy.** It could be several times
   slower. Nobody has measured it here.
2. **Events as state** (section 3, row 10). It is the lesson from Box3D issue 134. It also
   makes snapshots larger in busy ticks.
3. **Strict unknown-section handling** (section 5). It trades forward compatibility for
   safety.
4. **Section 8's rule for warm-start impulses after a teleport.** It is my inference. The
   phase 8 prototypes measure corrections with the cache kept and cleared (`MATH.md` 8.7,
   scene 8).
