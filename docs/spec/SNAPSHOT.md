# SNAPSHOT.md: the portable image and its schema

**Status: [PROPOSED], written in the Phase 3 plan run of 2026-12-09 on the user's order
(answer 4). Unreviewed. It is the thing the review of the Phase 3 plan must check hardest**
(`docs/phases/phase-03/PLAN.md`, top), because `acceptance/tests/p03_state.rs` reads it and
gets locked.

`NETCODE.md` 2 to 6 say what a snapshot contains and how a loader treats bytes it did not
write. `ACCEPTANCE.md` AT-03-08 says "The list of fields is read from the snapshot schema".
No document defined that schema or the byte layout. This one does. It changes nothing in
`NETCODE.md`; where it adds something, section 6 says so.

**Two format versions.** Version 1 holds the state Phase 3 has. **Version 2 adds the
enlarged box of every shape** (`MATH.md` 5.2; the user's decision of 2026-12-14,
`docs/DECISIONS.md` D-042, point 1) and is what this document describes. The two differ in
the version word (section 2) and in the shape record (section 4, section 6 of the image),
and in nothing else. The engine wrote version 2 from the Phase 4 build run (2026-12-15) to
the Phase 5 build run, and its loader took version 2 only (`NETCODE.md` 5). The
determinism version and the engine version went from 1 to 2 in the Phase 4 build run: the
state hash of the same commands changed, and with it the layout signature of a rollback
snapshot (`NETCODE.md` 2).

**Version 3 (Phase 5; D-048, point 1) adds the mass the host set**
(`docs/phases/phase-05/PLAN.md` section 6): the body record of section 4 has one more field at
its end, `set_mass`, F32, at offset 156, and is 160 bytes long. It is the mass that the host set,
in kg, or 0 if the mass comes from the shapes. Versions 2 and 3 differ in the version word
(section 2) and in the body record, and in nothing else. **The engine writes version 3 since the
Phase 5 build run** (2026-12-22). Its loader takes version 3 only and answers `VersionMismatch`
to versions 1 and 2: no image of either exists outside this repository's tests. The determinism
version and the engine version went from 2 to 3 in the same run, for the reason they went from 1
to 2: the state hash of the same commands changed (every body record is four bytes longer), and
with it the layout signature of a rollback snapshot.

## 1. Rules of the byte stream

- Little-endian everywhere. A float is its raw IEEE bits. A `Vec3` is `x, y, z`; a `Quat`
  is `x, y, z, w` (`MATH.md` 2.1).
- No padding and no alignment. Every byte of the image belongs to a named field.
- **Canonical.** One state has exactly one image. A slot that is not in use has every field
  after `in_use` equal to zero. A size component that a shape kind does not use is zero.
  The loader refuses an image that is not canonical (`BadImage`). So "write, read, write"
  gives the same bytes, and the hash of a state does not depend on its history.
- The loader keeps the bits it reads. It validates a quaternion (unit length within 1e-3,
  `NETCODE.md` 6) and does not normalise it: a restore must give the same bits.

## 2. The frame

| Offset | Size | Field |
|---|---|---|
| 0 | 8 | magic: the bytes `50 48 59 53 49 4D 47 00` ("PHYSIMG" and a zero) |
| 8 | 4 | image format version, `u32`. This document: 3 |
| 12 | 4 | determinism version, `u32` (`DETERMINISM.md` 1). 2 since Phase 4, 3 since Phase 5 |
| 16 | 4 | engine version, `u32`. 2 since Phase 4, 3 since Phase 5; the loader does not judge it |
| 20 | 4 | flags, `u32`. 0 in versions 1 to 3 |
| 24 | 8 | total length of the image in bytes, `u64` |
| 32 | 4 | number of sections, `u32`. Always 11 |
| 36 | 4 | reserved, `u32`, 0 |
| 40 | 11 x 24 | section table, one entry per section in order 1 to 11: section number `u32`, reserved `u32` (0), offset `u64`, length `u64` |
| 304 | | end of the header, start of section 2 |

- Section 1 is the header itself: offset 0, length 304.
- Sections follow each other with no gap: the offset of section `n + 1` is the offset of
  section `n` plus its length. All eleven are present, also when they hold nothing.
- Section 11, the end marker, is 16 bytes: the bytes `50 48 59 53 45 4E 44 00` ("PHYSEND"
  and a zero), then the total length again as `u64`. The total length is the offset of
  section 11 plus 16, and equals the number of bytes given to the loader.
- **The state hash** (`DETERMINISM.md` 5) is FNV-1a, 64 bits, over the bytes from the start
  of section 2 to the end of section 10. The header and the end marker are not hashed: the
  versions say how to read the state and are not state.

## 3. The schema

`phys_world::image_schema()` returns the layout of sections 2 to 10 as data: for each
section its number and name and a list of **parts**; for each part a name, whether it is
**counted**, the record length, and the fields (name, kind, offset in the record).

- A part that is not counted is one record.
- A counted part is a `u32` count, then that many records.
- The parts of a section follow each other. The section's length is exactly the sum.
- The fields of a part cover its record exactly: sorted by offset they start at 0, each
  begins where the one before ends, and the last ends at the record length.
- Field kinds: `U32` (4 bytes), `U64` (8), `F32` (4), `Vec3` (12), `Quat` (16).
- A part that a later phase will fill has no fields and record length 0 in this version,
  and its count must be 0.

**One list, four users.** The build run generates `write_image`, `read_image`, both
snapshot kinds and the state hash from this one list. That is the design reason a field
cannot be saved and not hashed. The test does not trust that reason: section 5.

## 4. The fields of format version 3 (Phases 3 to 5)

Everything here is also in version 1, except the two fields marked "version 2" in the
shape record and the field marked "version 3" in the body record.

Offsets are in bytes from the start of the record.

**Section 2, `world`.** One part `world`, not counted, 32 bytes.

| Offset | Field | Kind | Meaning |
|---|---|---|---|
| 0 | `tick` | U64 | ticks stepped |
| 8 | `tick_nanos` | U64 | one tick in nanoseconds |
| 16 | `substeps` | U32 | substeps per tick |
| 20 | `gravity` | Vec3 | m/s^2 |

The constants of `MATH.md` 1, "sleeping on or off" and the solver settings of `NETCODE.md`
3, row 2, are added by the phases that first use them, with a new format version.

**Section 3, `assets`.** One counted part `assets`, 20 bytes per asset slot.

| Offset | Field | Kind | Meaning |
|---|---|---|---|
| 0 | `id` | U64 | the game's asset ID |
| 8 | `content_hash` | U64 | `NETCODE.md` 4 |
| 16 | `kind` | U32 | 0 = convex hull |

**Section 4, `bodies`.** One counted part `bodies`, 160 bytes per body slot (156 in
versions 1 and 2, which end after `angular_damping`). The count is the number of slots ever
used.

| Offset | Field | Kind | Meaning |
|---|---|---|---|
| 0 | `generation` | U32 | never 0 |
| 4 | `in_use` | U32 | 0 or 1 |
| 8 | `flags` | U32 | bits 0 and 1: type (0 static, 1 kinematic, 2 dynamic); bit 2: enabled; bit 3: asleep. Other bits 0 |
| 12 | `first_shape` | U32 | shape slot, or `0xFFFFFFFF` for none |
| 16 | `user_tag` | U64 | |
| 24 | `position` | Vec3 | the **centre of mass**, world axes (`MATH.md` 1) |
| 36 | `orientation` | Quat | body axes to world axes |
| 52 | `linear_velocity` | Vec3 | of the centre of mass |
| 64 | `angular_velocity` | Vec3 | world axes |
| 76 | `force` | Vec3 | force sum for the next tick. 0 on a static or kinematic body |
| 88 | `torque` | Vec3 | torque sum for the next tick. 0 on a static or kinematic body |
| 100 | `inverse_mass` | F32 | 0 for a static or kinematic body, and for a dynamic body with neither a shape nor a set mass |
| 104 | `inverse_inertia` | Vec3 | inverse principal moments (`MATH.md` 2.4) |
| 116 | `principal_rotation` | Quat | `q_p`, principal axes to body axes |
| 132 | `center_of_mass` | Vec3 | offset of the centre of mass from the body's origin, body axes |
| 144 | `gravity_scale` | F32 | |
| 148 | `linear_damping` | F32 | per second |
| 152 | `angular_damping` | F32 | per second |
| 156 | `set_mass` | F32 | version 3: the mass **the host set**, in kg, or 0 for "from the shapes" |

**The set mass** (version 3; D-048; `World::set_body_mass`):
- It is the host's choice, and it is not the mass the body moves with: that is
  `inverse_mass`. A static or a kinematic body has `inverse_mass` 0 and keeps its `set_mass`
  for the day it is made dynamic. That is why it is state: without it, a world loaded from an
  image, restored from a snapshot, or compared by hash would weigh the next shape by its
  density, and the world that was saved would not.
- So two worlds with the same `inverse_mass`, one from the shapes and one set, have different
  images and different hashes. They are different states: they part at the next shape.
- The loader refuses it (`BadImage` at the field) unless it is the zero with no bit set, or a
  mass `set_body_mass` takes: positive, finite, with an inverse that is a finite `f32`. So a
  negative number, a negative zero, a NaN, an infinity and 1e-39 are refused. In a slot not in
  use it is zero like every other field (section 1).
- **The loader does not check that `inverse_mass` is the inverse of `set_mass`**, as it does
  not check the mass against the shapes (`NETCODE.md` 6, "What validation does not judge"). It
  keeps the bits. Every image the engine writes has the two in step for a dynamic body.

The sleep timer and the bullet flag of `NETCODE.md` 3, row 4, come with Phases 9 and 10.

A static or a kinematic body takes no force and no torque, so the engine never stores one
there, and the loader refuses an image that holds one (`BadImage` at the field), as it
refuses a velocity on a static body (added in the Phase 3 fix run after the gate review,
finding m7; `docs/DECISIONS.md` D-039). A dynamic body may hold both sums, asleep or
disabled too: they wait for the end of the tick.

**Section 5, `body_free`.** One counted part `body_free`, 4 bytes: `slot` (U32), the free
body slots in stack order.

**Section 6, `shapes`.** One counted part `shapes`, 104 bytes per shape slot (80 in
version 1, which ends after `next_shape`).

| Offset | Field | Kind | Meaning |
|---|---|---|---|
| 0 | `generation` | U32 | never 0 |
| 4 | `in_use` | U32 | 0 or 1 |
| 8 | `kind` | U32 | 0 sphere, 1 box, 2 capsule, 3 hull |
| 12 | `asset_slot` | U32 | for a hull; else `0xFFFFFFFF` |
| 16 | `size` | Vec3 | sphere `(radius, 0, 0)`; box: half extents; capsule `(half_height, radius, 0)`; hull: zeros |
| 28 | `local_position` | Vec3 | shape origin in the body's frame |
| 40 | `local_rotation` | Quat | shape axes to body axes |
| 56 | `density` | F32 | kg/m^3 (section 6 of this document) |
| 60 | `static_friction` | F32 | |
| 64 | `kinetic_friction` | F32 | |
| 68 | `restitution` | F32 | |
| 72 | `body` | U32 | body slot |
| 76 | `next_shape` | U32 | next shape of the same body, or `0xFFFFFFFF` |
| 80 | `aabb_min` | Vec3 | version 2: the lower corner of the **stored enlarged box** (`MATH.md` 5.2), world axes |
| 92 | `aabb_max` | Vec3 | version 2: the upper corner |

**The stored box** (version 2; D-042, point 1):
- It is the box as the last refit left it, with its history: not the box a fresh world
  would compute. That is why it is state.
- The loader refuses it (`BadImage` at the field) if a number is not finite or if a
  minimum is above its maximum. In a slot not in use the box is zero like every other
  field (section 1).
- **The loader does not check that the box holds the shape.** It keeps the bits, and the
  broad-phase uses a box only if it does hold the shape (`MATH.md` 5.2). Every image the
  engine writes has boxes that hold their shapes.

The rolling and spinning terms, combine modes, material ID, filter and trigger flag of
`NETCODE.md` 3, row 6, come with Phase 8.

**Section 7, `shape_free`.** One counted part `shape_free`, 4 bytes: `slot` (U32).

**Section 8, `joints`.** Two counted parts, `joints` (no fields yet) and `joint_free`
(`slot`, U32). Both counts are 0 in versions 1 to 3.

**Section 9, `manifolds`.** One counted part `manifolds`, no fields yet, count 0.

**Section 10, `events`.** One counted part `events`, no fields yet, count 0.

## 5. What AT-03-08 checks, and what it cannot

1. **The hash is the hash of the image.** For every test world, `state_hash()` equals an
   FNV-1a that the test computes itself over sections 2 to 10 of the bytes `write_image`
   gave, found through the frame of section 2 above and not through the engine.
2. **The schema describes the image.** The test walks every section with the schema and
   must end exactly at the section's end; the fields must tile every record.
3. **The schema is not short.** The names in section 4 of this document are written in the
   test as a list. A schema that lacks one fails.
4. **Every field is restored.** For each field, the test changes that field alone in the
   image and gives the bytes to `read_image`. The result must be an error, or a world
   whose hash differs from the original's. A world with the same hash means the loader
   dropped the field. For every field that can hold another valid value on its own (the
   test lists them; they are all the fields except links, counts and asset references) at
   least one change must be accepted.
   - **A refusal counts for links, counts and asset references** (review finding m8 of
     `docs/phases/phase-03/P03-test-REVIEW.md`; `docs/DECISIONS.md` D-034). A changed
     link usually names a slot that is free or belongs to another body, and the loader
     must refuse that. `ACCEPTANCE.md` says "changing only that field changes the hash";
     for these fields the rule is "is refused, or changes the hash".
   - **Every bit of a body's `flags` is changed in turn**, not the enabled bit alone. A
     change of the enabled bit and of the asleep bit must each be accepted at least once
     and change the hash. A change of a type bit may be refused: a dynamic body's inverse
     mass on a static body is an impossible combination (`NETCODE.md` 6, stage 3).
     **One type change may not be refused** (second review, finding m5; D-036): a static
     body made kinematic. Both types have inverse mass 0, so the image is a possible
     one; the loader must take it, and the hash must change. Each seed of the test must
     hold at least one such case. Without this a loader that refuses every changed type
     bit would pass.
5. **Replay.** Save, run, hash; restore, replay, hash; equal. Through both snapshot kinds.
   - **Also with commands pending** (review finding M3; D-034). A second test saves
     right after `apply_force` and `apply_torque`, before the tick that uses them,
     through `save_rollback` and through `write_image`; after the restore the run must
     equal the uninterrupted one bit for bit. Its control sets the saved force or torque
     sum to zero in the image and requires another hash one tick later, so a case whose
     pushes do not matter cannot pass for a snapshot that drops them.
6. **The layout is this document's** (review finding m12; D-034). The test holds its
   own table of section 4 (part, counted or not, record length, each field's kind and
   offset) and compares `image_schema()` with it. It then builds a small world through
   the public API and reads the image **with its own table, not with the engine's
   schema**: each value must stand at its offset, little-endian, with the meaning this
   document gives it. That includes the centre of mass in `position`, the pending force
   and torque sums, the flag bits, the links of the shape list, a free slot as zeros,
   and a 60 Hz tick as the bytes `2B 50 FE 00 00 00 00 00`. The stored mass properties
   are compared with the test's oracle within AT-03-02's 1e-4, and the stored principal
   rotation must have length 1 within 1e-3; everything else is compared to the bit. Not
   pinned: the direction of the stored principal rotation (only its length is checked
   here), and what `position`, `center_of_mass` and `inverse_inertia` hold for a
   static or a kinematic body (only `inverse_mass == 0` is required there).

7. **Version 2** (`acceptance/tests/p04_image.rs`,
   `at_03_08_the_image_holds_the_enlarged_boxes`; D-042). The helpers of checks 2, 3 and
   6 know both versions, so they do not say which one the engine must write. This test
   does: version 2 or a later one, with the box of every shape in use at offset 80, equal to what
   `debug_aabbs` lists. It edits stored boxes too: a larger box stays in use after a load,
   a box that does not hold its shape is kept and not used, and a number that is not
   finite, a minimum above a maximum and a box in a free slot are refused.

8. **Version 3** (`acceptance/tests/p05_mass.rs`, `at_05_04_the_set_mass_is_state`; D-048).
   The helpers of checks 2, 3 and 6 know the three versions. This test says which one the
   engine writes: version 3, with the kilograms the host set at offset 156 of the body's
   record. A world loaded from that image and one restored from a snapshot have the saved
   hash and the saved bytes, and weigh the next shape by the set mass. The same kilograms
   from the shapes and set by the host give two hashes. A set mass of -1, NaN and both
   infinities is refused at the field's offset.

**The limit, stated:** a value that lives in the world and is in neither the schema, the
image nor the hash is found only by check 5, and only if the test's inputs make it matter
within the run. No test can list state that the engine does not declare. Each later
phase's own restore test (E4) extends check 5 with that phase's scenes.

## 6. What this adds to NETCODE.md 3

- `density` per shape. `NETCODE.md` 3, row 6, does not list it. It is state: when a shape
  is destroyed the body's mass is recomputed from the shapes that remain
  (`docs/DECISIONS.md` D-033).
- The image stores a body's `position` as its centre of mass, as `MATH.md` 1 defines the
  pose. The public API gives the body's origin (D-033; `ARCHITECTURE.md` 6).
- Sections 8 to 10 exist and are empty until their phases.
- The stored box is not judged against its shape (section 4, "The stored box").
- `set_mass` per body (version 3). `NETCODE.md` 3, row 4, does not list it. It is state for
  the reason `density` is: the body's mass is recomputed when a shape comes or goes, and the
  result depends on it (section 4, "The set mass").

## 7. What I am least sure about

- Whether fixed-size records with zeroed free slots are what Phase 14 wants for size. They
  make the schema simple and the image canonical. A 5,000-body world with 4,000 free slots
  would carry 624 kB of zeros.
- The header is not hashed. Two peers with different determinism versions and the same
  state have the same hash. `DETERMINISM.md` 1 says such peers must not be mixed, and that
  is checked at load, not by the hash.
- Check 4 goes through `read_image`. A field that the loader restores and the rollback
  snapshot forgets is found by check 5 only. Since the plan fix run, check 5 covers the
  pending force and torque sums in this way. For any other field it still depends on the
  test's inputs changing that field between the save and the restore.
