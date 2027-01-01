# Phase 7 plan: static triangle meshes and compounds

- Run type: plan (2026-12-30, your order, D-064), **repaired by its fix run (2026-12-31, your order, D-067)** after the
  review of the tests (`P07-test-REVIEW.md`). Model of both: Claude Opus 5.6. Lock code 74591cdeb2cd (112 files, 107 tests).
- **Status: nothing in it is built.** The functions exist as signatures with the body `unimplemented!()`. The tests are
  patches; none is applied. **What the fix run changed, with every number: section 15.5.**
- Labels: RUN means this run ran it and saw the output. NOT RUN means it did not. VERIFIED (source opened), INFERENCE and
  UNVERIFIED are for claims about sources (section 17).
- "The trial engine" is a throwaway outside the project (`D:\dev\phase-07-evidence\plan\engine\`) with which the tests
  were tried. "Fault N" is a row of the table in section 15.

## 0. What was decided, what a second look must check, and your steps

### 0.1 Decided (D-064 to D-067)

| | Question | State |
|---|---|---|
| D-064, 1 | Phase 6 is approved, K32 stays a known limit | done in `MATH.md` 6.4 and 6.10 |
| D-064, 2 | AT-06-08 goes in with the tests of this phase, harder | `P07-1-wide.patch`; `P06-wide.patch` is out of date and must not be applied |
| D-064, 3 | n1, n2 and two triangles in one plane | unit tests in step 1 of the build run |
| D-064, 4 | AT-07-02 is judged in Phase 8 | the new test AT-07-06 judges the contacts at the seams now |
| D-064, 5 | Claude Fable 5.2 reviews the tests before the lock | done: FAIL as they were, PASS after a fix run that closes F1 and F4 |
| D-065 | the edge rule, AT-07-01's text, merging within 1 degree, the report, seams between shapes, limits of speed, two refusals, a small fault of Phase 6 | decided: **D-066**, all eight as recommended, with four additions |
| **D-067** | the seven questions of the review | decided, and built into the patches by the fix run |
| | What the fix run found itself (15.5): another rule in the place of "a quarter of its depth", one rule more in the judge, a fault that no scene can show, three gaps in the tests at rare seeds, walls that have no corners in common with the floor | **yours to decide:** the questions at the end of NOTES.md |

### 0.2 What a second look must check hardest

The review did this for the first version. What it did not see is the fix run's part: 15.5, and here the lines marked *new*.

1. **The pass rules for a contact with a mesh** (`p07_judge.rs`, in `P07-2-judge.patch`), because AT-07-01's own text
   could not be kept (section 14, point 1). Where they are loose, and why:
   - a normal may be off by 0.5 degrees, and by one degree more where the contact is one of several triangles with
     different normals (4.6);
   - *new:* a shape that is not deep has to be free after it was moved out of all its contacts, or one contact alone leads
     out of the triangle that it is still in; then it is asked again, at most 10 times. A deep one is asked up to 100
     times. (Before: a quarter of the depth could be left.) "Deep" is more than a tenth of its thickness;
   - a contact may ask for up to 3 times the way out that the test knows, and 5 mm are always free. The known way is the
     way the shape came in, and that leans by up to 45 degrees. A deep shape is not asked this;
   - a hair of 0.1 mm at an edge or a border belongs to both sides;
   - *new:* a contact is only asked for where 7.2 surely permits its normal, also at a corner or another border within
     0.1 mm (`is_permitted`). One that an engine gives there is still judged by rule 4;
   - *new:* a normal out of the back of the surface is refused only where the triangles close around the point
     (`from_behind`). At a border nothing is asked but that the surface falls away from it, and that the way out does not
     carry the centre of mass behind a triangle there;
   - contacts of a deep shape that push against each other are counted and not refused (K37);
   - nothing is drawn that comes from behind a triangle or exactly along its plane. AT-07-07 has those.
2. **The definitions of a bad mesh** (4.2). The test counts by them, so a mistake in them is a mistake in both.
3. **The first engine and the judge have one author.** The oracle shares no code with the engine and uses other methods.
   Since the review there is a second right engine by another author, from the same text. Where the text is wrong, both are:
   the repairs of 7.2 and 7.3 went into both in one run, by one hand.
4. **The time on terrain** (section 6). It is the weakest point of this plan.

### 0.3 Your steps, after the review

In your own terminal, in the project folder, with a clean `git status`. Six patches, **in this order**; the sixth changes
the text of ACCEPTANCE.md below the place where the first one adds to it. Each says in its first lines what is in it.

1. First with `--check` after `git apply`, then without it:

   ```
   git apply docs/phases/phase-07/P07-1-wide.patch
   git apply docs/phases/phase-07/P07-2-judge.patch
   git apply docs/phases/phase-07/P07-3-worlds.patch
   git apply docs/phases/phase-07/P07-4-contacts.patch
   git apply docs/phases/phase-07/P07-5-assets.patch
   git apply docs/phases/phase-07/P07-6-compound.patch
   ```

2. Lock. By my count it must take **131 files** (112 today) and **138 tests** (107 today; the review's version had 136).
   **The code it prints is a new one:** 9c4f88d4c3a3, which this place named before, was that of the first version.
   - CHANGED, one: `docs/spec/ACCEPTANCE.md`.
   - NEW, nineteen: in `acceptance/tests/`: `p06_wide.rs`, `p07_alloc.rs`, `p07_assets.rs`, `p07_bad_mesh.rs`,
     `p07_compound.rs`, `p07_determinism.rs`, `p07_mesh.rs`, `p07_queries.rs`, `p07_seams.rs`, `p07_state.rs`; in
     `acceptance/tests/support/`: `p06_exact.rs`, `p07.rs`, `p07_engine.rs`, `p07_ground.rs`, `p07_judge.rs`,
     `p07_place.rs`, `p07_scene.rs`, `p07_soup.rs`, `p07_world.rs`.
   - **No line may say REMOVED or TEST REMOVED.**
3. **Not yet:** `P07-ci-hashes.patch`. It is for after step 9 of the build run. Until then no file `p07-hashes-*.txt` is
   written and the job `hashes` would be red. Applied then, the lock must print one line, CHANGED:
   `.github/workflows/ci.yml`.
4. **Never:** `docs/phases/phase-06/P06-wide.patch`. `P07-1-wide.patch` takes its place.

Until step 1 the gate check of a plan run is RED for one reason: "The plan run added no acceptance tests named p07_*."
They are patches because you apply nothing before the review.

## 1. Goal, and what Phase 7 builds and does not

`docs/ROADMAP.md`: bodies rest on and slide over static triangle meshes; several shapes form one body.

**Built:** a mesh asset with its tree, neighbours, content hash and report. Contacts of every convex shape with it, with
an edge rule. `ray_cast`, `ray_cast_all` and `overlap` against meshes. Meshes in the image, the state hash and rollback.
`World::debug_contacts` with meshes and with every shape of a compound. Five scenes, and a benchmark.

**Not built:** no solver, so **bodies still pass through the floor after this phase** (Phase 8). No sweep (Phase 10). No
mesh on a body that forces move, no height field, no splitting of a concave mesh (`docs/BRIEF.md`, out of scope).
Nothing new in the C interface: `phys_asset_register_mesh` comes with Phase 11. No seam between two shapes is closed
(4.4).

## 2. Steps

One commit each. After each step the workspace builds, all earlier tests pass, and the named p07 tests pass.

| Step | What | It is done when |
|---|---|---|
| 1 | What Phase 6 left: n1 (the pair below), n2 (the sums of `twofold` against exact fractions), two triangles in one plane (apart, touching, overlapping); **the distance that is too small** (4.13). The core of a triangle for both searches | own unit tests; `p06_wide`, one test of which fails today |
| 2 | `MeshAsset::build`: refusals, one position one vertex, no-area, twice, tree, neighbours, classes, content hash (4.1) | own unit tests: the same bits for any order of the lists; every triangle is found by the tree in random boxes; no request for memory grows with the square of anything |
| 3 | `MeshAsset::report` (4.2): each fault once, closed pieces by a walk over the neighbours | own unit tests by hand-made meshes, one for each line of 4.2; `at_07_07_the_report_tells_each_piece_and_each_fault_once` |
| 4 | The asset table and the world: `register_mesh`, `mesh_report`, `create_mesh`, their refusals; image, state hash, rollback (4.8, 4.10) | `p07_assets`; `p07_state`, second test; `at_07_07_what_no_mesh_can_be_is_refused`; `at_07_07_the_report_says_what_is_wrong_with_a_mesh`; the hashes of every earlier phase unchanged |
| 5 | Rays and overlaps (4.9) | `p07_queries` |
| 6 | `mesh_contacts` for one triangle: apart, inside, points, one-sidedness; `MeshRoom` (4.5, 4.6) | own unit tests against `contact` with a thin hull |
| 7 | The edge rule, then what is left out, then the merging and the names, then the net (4.3, 4.6, 4.7) | `p07_mesh`, `p07_seams`, the rest of `p07_bad_mesh`. **From here on the new tests run with 20 seeds in release before each commit, and NOTES.md names them** (D-067). Three own unit tests: a way out that carries the centre through another triangle at the end of a valley; a needle that goes through a T-junction at a slant; a thin board that is sunk into a floor close before a wall, where the two have no corners in common and where the wall goes on below the floor. **The net has no scene that reaches it** (`MATH.md` 7.3, rule 7; 15.3): what is held is that its count is 0, by AT-07-06 |
| 8 | `World::debug_contacts` with meshes and children (4.8) | `p07_compound`; `p07_state`, first test |
| 9 | All tests of steps 2 to 8 in debug and release; the hash files are written | `p07_determinism`, `p07_alloc`. **Then the run tells you that `P07-ci-hashes.patch` can go in** |
| 10 | The scenes S13 to S17 and how they are opened (section 7) | own tests in the viewer; its output shown |
| 11 | Speed (section 6). The timing programs of this run come into `tools/comparison` first: `mesh.c`, `settle.rs`, `mesh.rs` and a text on the blocks | all tests of Phase 7 again, with 20 seeds; the table of section 6 filled in |
| 12 | What the code taught about `MATH.md` 7, `ARCHITECTURE.md` 7 and 8, `NETCODE.md` 4 and `SNAPSHOT.md` (section 14); README.md; the faults of section 15 in the finished engine; close | gate check, NOTES.md, STATUS.md |

- **The pair of n1:** two boxes with the half sides `0x3b324559 0x3f94fd67 0x3b324559` (bits of `f32`), A at the origin
  and not turned, B at (`0x3f7648ab20a7b48c`, 0, `0xbf7648ab20a7b48c`) (bits of `f64`), turned by x y z w
  `0x3eaa53f5 0x00000000 0xbeaa53f5 0xbf61e60d`. The distance must say `IterationLimit` after 32 rounds and count it,
  and the contact must carry the flag.
- **One test of the core changes:** in `crates/phys_world/src/state.rs`, `a_record_that_cannot_be_is_refused_at_its_field`
  takes shape kind 4 as one that cannot be. Kind 4 is a mesh then, so it becomes 5.
- **A mistake of the trial that the build must not copy:** its list of numbers in use for `child` holds 64. With more
  contacts than that on one pair, two could get the same number. Sort the contacts by `child` and raise the second of
  two equal ones.
- A step that turns out wrong is reported, not worked around. A test that seems wrong is BLOCKED.

## 3. Signatures

In the tree since commit 8735b25. Every body is `unimplemented!()`.

| Where | Function | Gives |
|---|---|---|
| `phys_collision/src/mesh.rs` | `MeshAsset::build(vertices, triangles)` | the asset, or a `MeshError`: `TooManyTriangles`, `NoTriangles`, `NonFinite`, `BadIndex`, `NoArea`, `NoMemory`, checked in this order |
| | `content_hash()`, `report()` | the hash of 4.1; the `MeshReport` of 4.2 |
| `phys_collision/src/narrow/on_mesh.rs` | `MeshRoom::new(triangles)` | room for the work, taken once |
| | `mesh_contacts(mesh, at, shape, margin, hulls, room, hits, out)` | how many `MeshContact`s, each with `child`, the host's number of a triangle, and a `Contact`. `PairError::NoRoom { needed }` if the room is too small |
| `phys_world` | `World::register_mesh(id, vertices, triangles)`, the same on `AssetTable` | the content hash |
| | `World::mesh_report(id)`, the same on `AssetTable` | the report |
| | `World::create_mesh(body, &MeshDesc)` | a `ShapeHandle`. `MeshDesc`: asset, local position and rotation, material |
| | `DebugContact` has `child` and `triangle` | between two convex shapes `child` is 0 and `triangle` is `NO_TRIANGLE` |

- `ContactPoint` has a second number, `part` (4.7). It is 0 between convex shapes.
- **`create_mesh` refuses, in this order:** a world that is not usable; a handle that is none; a number that is not finite
  or a rotation without length (`InvalidArgument`); an ID that names no mesh (`AssetMissing`); a dynamic body
  (`Unsupported`); no room for one more shape (`CapacityExceeded`).
- **Not added:** a new `ShapeKind`. A locked test matches on all of them, and a mesh is made by its own call.

## 4. Design choices

### 4.1 The mesh asset

**What is stored:** the positions, once each; for each triangle its three vertices, its plane, its three neighbours, the
classes of its edges and the host's number; the edges around each vertex; the tree. The asset is a copy: the host may
free its lists.

**Fixed order.** Everything but the host's numbers is a function of the positions alone (`MATH.md` 7.1). So two players
whose files list the triangles in another order get the same contacts, bit for bit. They do not get the same content
hash, which is over the host's lists, and so a save of the one does not load with the file of the other. That is on
purpose: "the same file" is what a host can check.

**Content hash:** FNV-1a with 64 bits over the builder's version (`u32`), the number of vertices (`u64`), the bits of
every coordinate, the number of triangles (`u64`) and every index (`u32`), little-endian.

**The tree:** median split on the axis on which the middles spread most, leaves of up to 4. Options: the surface-area
rule, which Box3D uses unless the median is asked for (`useMedianSplit`, VERIFIED), and Morton order. The median has the
least depth, needs no recursion limit and no tie that depends on an `f32` sum (INFERENCE); how much faster another one
would be was **not measured**.

**Measured** (RUN, `out/build-times.txt`, `out/build-largest.txt`; the trial, this PC, release):

| Triangles | Time | The asset keeps | It needs while it builds, on top of the host's lists |
|---|---|---|---|
| 20,000 | 12 to 14 ms | 1.6 MB, 78 bytes a triangle | 3 MB |
| 1,000,000 | 0.8 to 1.0 s | 74 MB, 74 bytes a triangle | 140 to 150 MB |
| 16,777,216 (the most) | 20 to 23 s | 1,342 MB, 80 bytes a triangle | 2,450 to 2,620 MB |

**Refused** (`InvalidArgument`): more than 2^24 triangles, said before anything is read; none; a number that is not
finite, also in a vertex that nobody uses; an index that is no vertex; no triangle with an area. `OutOfMemory` if the
system gives none. Nothing is registered then.

### 4.2 Real game meshes: what is taken, what is told

**How neighbours are found:** by position, equal to the last bit. Options:
- *by index* (Bepu and Box3D as they come; fault 16): a game's mesh has a vertex more than once at every hard edge and
  every seam of a texture, so those edges would be borders. Unity's own advice for graphics is to have as few "UV mapping
  seams and hard edges (doubled-up vertices)" as possible, and its collision has an option for this case, "the vertices
  that have the same position will be combined" (both VERIFIED);
- *equal positions* (Parry's `MERGE_DUPLICATE_VERTICES`): no tolerance, no question which of two is moved;
- *a tolerance* (Jolt: 0.1 mm; Box3D: the caller's): it closes small gaps, and it moves vertices. A chain of near
  vertices has no order that is not arbitrary.
Recommended: equal positions. A program that splits a vertex at a seam copies its three numbers, so they stay equal
(INFERENCE; not tried on an exported file). Where two borders only nearly meet, the edge rule treats them as one surface
within 0.1 mm (`MATH.md` 7.2) without moving anything, and the report tells it.

**The definitions** (the last four lines changed in the fix run, D-067). `mesh_report` gives for each a count and the
first triangle of the host's list. Edges are counted by the sides of triangles: a triangle alone has three open ones.

| What | Exactly | What happens | Told as |
|---|---|---|---|
| No area | the height over the longest side is at most 2^-22 of the largest coordinate of the triangle | left out: it has no normal | `no_area` |
| The same triangle twice | the same three positions with the same winding, wherever it starts. The first one stays | left out | `twice` |
| Both sides | the same three positions with the opposite winding | both stay: a sheet that is seen from both sides | nothing, if all is paired |
| More than two on an edge | three or more triangles have the two positions of an edge | all stay. Around the edge, two are neighbours if they look at each other across the space between them; who is left has an open edge | `crowded_edges`, one for each side there |
| Opposite winding | two triangles on an edge that run through it the same way | both stay, and the edge is open for both. One of them is seen from the wrong side | `turned_edges`, one for each of the two sides |
| Open border | a side without a neighbour, for whatever reason | stays. It holds a shape like the edge of a table **only while the shape's centre of mass is above the plane of the sheet**; a shape that tips over it and whose centre comes below that plane is let go (K38) | `open_edges`, one for each side |
| T-junction, or borders that nearly meet | an open side whose middle is within 0.1 mm of another triangle **that does not have both ends of the side**. One that has both is its turned partner, or one of a crowded edge, and there is no gap | stays: the edge rule looks at what lies there | `loose_edges`, one for each side. Also told of a sheet that stands on a floor: its border does lie at another triangle |
| Inside out | a closed piece, that is triangles that hang together over neighbours and have no open side, whose own volume is below zero by more than 1e-9 of the sum of the sizes of its terms (two sheets back to back are closed and have none) | stays. Right for a room, wrong for a crate | `inside_out`, one for each piece, with the lowest triangle of any of them |

**Nothing is repaired in silence, and nothing of this is an error:** a game may want an open floor. `register_mesh`
succeeds, and the text of the function says to ask `mesh_report`. Options: refuse such a mesh (then no real level
loads), or a log (this engine has none, and a core library must not print). Scene S17 shows how a tool words it.

### 4.3 The edge rule

**The question.** A shape on a flat floor overlaps many triangles, and for most of them the shortest way out leads over a
seam into the next one. Which directions may a contact have at an edge?

**What the engines do** (VERIFIED in their code, section 17):

| Engine | Rule | Where it is weak |
|---|---|---|
| Jolt | an edge is "active" if it is convex by more than 5 degrees, open, or has three triangles; at an inactive one the triangle's normal is taken, the depth stays. A second, optional rule takes edges away that a face contact covers | at an active edge every direction passes |
| Box3D, and Jolt's second rule | faces first; then edges and corners that no face has covered | what a face covers depends on where the shape lies |
| Parry, Rapier | the normal is pressed into the cone of the pseudo-normals of the edge | a normal at the rim of the cone that no surface has; valleys |
| Bepu | an edge contact is taken away or corrected if a neighbour blocks it | a threshold on the size of the triangle |
| Box2D | at a corner between two segments the Gauss map says: skip, keep, or take the segment's | in two dimensions; the nearest to what is chosen here |

**The candidates, on the same places** (RUN, `out/edges-g.txt`; `edges.rs`; 66,264 places, shapes of 0.1 to 1 m, pushed in
by up to a few centimetres or just above). **These are my own versions of the rules, on this engine's contacts, and not
the engines themselves.** The numbers are the share of places with a normal that is more than 1 degree away from
anything the surface has there. "Lost": a triangle within the margin that no contact tells. "Far": pushed out more than
three times as far as needed.

| Level | No rule | `MATH.md` as it was | Jolt's 5 degrees | Faces first | Parry | **New** |
|---|---|---|---|---|---|---|
| flat, 5 cm | 100% | 0 | 0 | 85% | 0 | **0** |
| flat, 40 cm | 75% | 0 | 0 | 18% | 0 | **0** |
| flat, T-junctions | 77% | 30% | 30% | 33% | 0 | **0** |
| ridge, 2 degrees | 95% | 16%, 30 lost | 1% | 51% | under 1% | **0** |
| ridge, 30 | 81% | 22%, **262 lost** | 28% | 28% | 6% | **0** |
| ridge, 70 | 68% | 33%, **222 lost** | 33% | 14% | 14% | **0** |
| valley, 2 degrees | 95% | 6% | 0 | 50% | 43%, by up to 2 degrees | **0** |
| valley, 30 and 60 | 90% | 0 | 0 | 33% | up to 1% | **0** |
| stairs | 57% | 32%, **394 lost** | 35% | 11% | 14% | **0** |
| inner corner of a room | 88% | 0 | 0 | 37% | under 1% | **0** |
| outer corner | 52% | 24%, **267 lost** | 28% | 16% | 10% | **0** |
| open border, from the side | 71% | 61%, **328 lost** | 61% | 7% | 0, but **24 stay inside, 409 far** | **0** |
| terrain, 5 cm | 100% | 98%, 98 lost | 2% | 99% | 0 | **0** |
| terrain, 40 cm | 79% | 22%, 28 lost | 14% | 20% | 22%, by up to 4 degrees | **0** |
| rough ground, 10 cm | 99% | 85%, 103 lost | 89% | 83% | 92%, by up to 11 degrees | **0** |

On "flat, 5 cm" and "terrain, 5 cm" a shape reaches over up to several hundred triangles.

**Recommended: the new rule** (`MATH.md` 7.2): a normal is permitted if the whole surface around the point lies behind the
plane with that normal. On a flat seam only the floor's normal passes, with no angle to choose. At a ridge exactly the
directions between the two faces pass.

**Where it can be wrong, plainly:**
- *A normal that is not the best.* It is one that the surface has, but the shape may be asked to go farther than
  necessary: up to 3 times in all tests. In the table no place was "far".
- *A shape deep in a ridge of small triangles* needs several ticks to come out (seen: 46 rounds on stairs).
- *Bodies whose centre is behind the surface* are not held: 4.5.
- *Two meshes, or a mesh and a box:* 4.4.

**Can it take away a contact that is needed, so that a body falls through?** It must not, and four things see to that. The
face of a triangle always stays as an answer. Contacts are left out only when the shape, moved along one that stays, is
clear of the triangle. A way out that carries the centre through another triangle is no way. And if a shape is in the
mesh and no contact is left, all is asked again without the rule, and that is counted. In the 66,264 places: none lost,
none inside. (In 8 of them the least gap told is up to 0.1 mm larger than the true one: that is the choice of four
points, `MATH.md` 6.6, and not the edge rule.) **The tests found this kind of fault in the trial three times, and each time
only a few of about a hundred seeds showed it** (15.1). So the gate review should set many seeds.

### 4.4 Seams between separate shapes

A level of modular pieces has seams that no mesh knows of. **Measured** (RUN, `out/parts.txt`: bodies of about 0.5 m moved
over the seam 1 mm at a time; "wrong" is a normal that is not the floor's, "pushing" one with a depth):

| Floor of two parts | Body | Sunk in 0.1 mm: wrong, pushing | Sunk in 5 mm: wrong, pushing |
|---|---|---|---|
| two meshes | crate | 40 of 539 places, 0 | 48, **8** (4 mm) |
| | ball | 196 of 205, **6** (0.05 mm) | 218 of 227, **90** (5 mm) |
| | lying capsule | 156 of 161, **6** (0.07 mm) | 172 of 177, **72** (5 mm) |
| | hull | 105 of 106, 0 | 129 of 129, **24** (4.5 mm) |
| the two joined to one mesh | all four | **0** | **0** |

Two boxes side by side give the same picture. So: a wrong normal is there as long as the body is over the seam, and it
pushes only if the body is sunk in. A body that rests sinks by the slop of the solver, which is a few tenths of a
millimetre to millimetres. **Plainly: a crate or a ball that slides over the seam of two floor pieces can catch on it.**

**It is a known limit of Phase 7 (K33).** What there is about it:
- *Now:* the game joins its floor pieces into one mesh before it registers them. Pieces of different size are fine: the
  T-junctions are held. This is what Box2D's author advises for smooth ground as well: "smooth collision can only be
  efficiently and robustly achieved with one-sided edge chains" (VERIFIED), which is one shape and not many.
- *Phase 8* can solve it for static bodies: the same question, "does the whole surface around the point lie behind the
  plane with this normal", asked over all static contacts of one body. Bepu, Jolt and Box3D do not do it either: each
  works inside one pair (VERIFIED in the code). It is an INFERENCE that it works here; the plan run of Phase 8 gets it as
  a question.
- *Not an answer:* rounding the corners of a box, which is fake geometry, and moving the pieces.

### 4.5 One-sided triangles

A triangle holds a shape only from its front, and only while the shape's centre of mass is in front of its plane or on
it. Jolt decides by the same test and by default ignores the back too; Box3D does so for spheres (VERIFIED). Options:
- *two-sided:* a shape that is pushed half through a floor is then pushed out at the bottom. For a closed room that is a
  body lost in the wall;
- *one-sided:* what comes from behind is not held.

**What a shape gets** (RUN, `out/thin.txt`): it is held with the depth of the plane until half of it is through; past the
half it gets nothing and falls. So there is a speed above which a tick can miss it. At 60 ticks a second:

| | half of it | fastest fall that is always seen |
|---|---|---|
| plate 1 cm thick | 0.5 cm | 0.3 m/s |
| plate 5 cm thick | 2.5 cm | 1.5 m/s |
| ball of 10 cm radius | 10 cm | 6 m/s |
| crate of 50 cm | 25 cm | 15 m/s |

**A thin plate that is dropped falls through a mesh until Phase 10**, which sweeps (K34). A floor made of a box holds
such a plate deeper, because a box pushes out on the shortest way.

**What a developer sees if the winding is wrong:** one triangle: things fall through there, and `turned_edges` names it.
A closed crate that looks inwards: things fall into it and are held inside, and `inside_out` says so, also if the crate is
one piece of a level with open floors. **An open sheet that
is turned over as a whole: everything falls through, and the report has nothing to say,** because nothing in the data is
wrong. The scene draws backs in another colour for that. Unity's triangles are clockwise seen from outside
(VERIFIED), so its package has to turn them when it changes the handedness (Phase 11).

### 4.6 How many contacts

A crate of 1 m on triangles of 5 cm touches about 800 of them. Options:
- *one contact for each triangle:* the solver of Phase 8 would get 78 manifolds and 255 points a body on a flat floor
  (Rapier's count before it clusters, RUN). Bepu, Rapier and Box3D all reduce after that; Box3D stops at 256 triangles
  for a contact and drops the rest with a log line (VERIFIED);
- *merged by normal:* what is written in `MATH.md` 7.3: the deepest contact takes all whose normals are within 1 degree,
  their points become at most four. The order comes from depth, and between equal depths from the numbers of 4.1, so it
  does not depend on the host's order. Rapier and Box3D merge within about 5 degrees (`cos 0.996`), and the first one
  found is the seed, so that their result depends on the order.

**What the solver gets, by the angle** (RUN, `out/merge.txt`; contacts on hills, average and most):

| Hills with triangles of | Body | 1 degree | 2.5 | 5 | 10 |
|---|---|---|---|---|---|
| 10 cm | crate of 1 m | 49, 133 | 13, 34 | 5, 13 | 2, 5 |
| 50 cm | crate of 1 m | 10, 17 | 7, 16 | 5, 12 | 2, 6 |
| any, flat floor | any | **1** | 1 | 1 | 1 |

Bodies that lie on a terrain with triangles of 5 cm, as Rapier left them, have 6.7 contacts at 1 degree and 1.2 at 5; at
50 cm 4.2 and 1.4. **Recommended: 1 degree now.** The normals stay within a degree of what the surface has, so the tests
stay sharp. Whether the solver can afford it is measured in Phase 8, which decides again.

**At the limit nothing is dropped:** the room for the triangles of one pair is taken once (`MeshRoom`). If a shape touches
more, the call writes nothing and says `NoRoom { needed }`. `needed` is a number for `MeshRoom::new`: with a room for it
the same question has its answer, **and with a room for one less it has not**: it is the least number, however much room
there was when it was asked for. Whether it counts all triangles that the tree finds or only those that give something is
the build run's choice. `at_07_07_a_full_room_is_reported_and_nothing_is_left_out` asks for both halves. (A trap, met in the
repaired trial, 15.4: a rule that looks at the list of contacts decides wrongly when the room cut that list short, and then
asks for one too many.) `debug_contacts` then takes more and asks again.
Phase 8's step will refuse the tick with `CapacityExceeded`, as for pairs, and the capacity becomes one of
`Capacities` there.

### 4.7 The key and the names

- **Key: (A, B, child).** `child` is the lowest number of a plane, an edge or a vertex of the mesh that made a part of the
  contact. A plane has one number however many triangles it has. So a crate that slides over a flat floor keeps its key.
  Options: the triangle's number (Box3D, Rapier: the key changes at every seam; fault 32), or none (two contacts of one
  pair could not be told apart).
- **A point has two numbers,** `feature` and `part`: a corner of the shape and 0; a vertex of the mesh; an edge of the
  shape and an edge of the mesh. A seam in a flat floor names nothing, because no point is made there.
- **While a shape slides** at most 1 mm a tick on a flat floor, 99.9% of the points have the name and the `child` they
  had (RUN; the test asks for 95%). Where the floor is one plane the `child` never changes, and no point is named by a
  seam; the test asks for both. On a terrain `child` changes when another plane becomes the lowest one. **For Phase
  8:** find an old impulse by the name of the point over all contacts of the pair, not only in the one with the same
  `child`.

### 4.8 Compounds

They exist since Phase 3: a body may have several shapes, each with its place, and mass comes from all (`AT-03-02`). What
is missing: contacts of each child in one answer (`debug_contacts`), with meshes and between compounds, and tests for it.
**No body meets itself:** the broad-phase skips a candidate with the same body before the pair is made
(`crates/phys_world/src/broadphase.rs`, `Asker::shape`); `at_07_03_no_shape_touches_another_of_its_body` holds it
(fault 47).

A mesh has no mass. **`create_mesh` refuses a dynamic body**, and `set_body_type` refuses to make a body with a mesh
dynamic: such a body would fall as a surface. Kinematic is allowed: a lift.

### 4.9 Which functions meet a mesh in this phase

| Function | Phase | Test |
|---|---|---|
| `ray_cast`, `ray_cast_all` | **7** | `at_07_08_rays_against_meshes`. The nearest front hit of each shape; a back is not hit, as in Unity ("By default, all physics queries … won't detect hits with back-face triangles", VERIFIED); no ray slips through a seam |
| `overlap` | **7** | `at_07_08_overlaps_with_meshes`. From either side: a surface has no inside |
| `debug_contacts` | **7** | `at_07_03_*`, `at_07_09_a_world_with_meshes_goes_on_after_a_restore` |
| `distance`, `cast` of `phys_collision` | 10 | none yet: the sweep needs them, and nothing else does |
| `World::shape_cast`, `World::closest_point` | 10 | as decided in D-058 |
| the number of the triangle that a ray hit | 10 | `RayHit` would grow; a locked test names its fields |

### 4.10 Snapshots, image and hash

By ID and content hash only, as `NETCODE.md` 4 has it for hulls: asset kind 1 is a mesh, shape kind 4 is one, with its
asset's slot and density +0.0. A missing asset gives `AssetMissing`, one with another hash or another kind gives
`AssetMismatch`; the world is unchanged. What contradicts itself inside the image is `BadImage` at that field, before
the table is asked.

**The version stays 3.** An image without a mesh has the same bytes as today, so old images load, and no hash of an
earlier phase may change. An old build that gets an image with a mesh refuses it at the unknown kind. Option: version
4; then every image that a player has would be refused for nothing.

A rollback takes away a mesh that was registered after the save, as it does for hulls.

### 4.11 Heap, threads and determinism

- `mesh_contacts` takes no memory: the walk through the tree has a stack of fixed size (its depth is at most 23 for 2^24
  triangles), the rest is `MeshRoom`. `e6_nothing_is_allocated_with_meshes` counts.
- It is a pure function. Nothing is kept from the last call. So threads can share a mesh, each with a room of its own.
- Nothing depends on the tree: the triangles that it finds are put in the order of their numbers before anything is
  decided, and those numbers come from the positions.
- All arithmetic in `f64` with `+ - * /` and `sqrt`, as in Phase 6, in the frame of the mesh. `p07_determinism` writes 73
  lines with the bits of assets, contacts and worlds, and CI compares them over the systems (`P07-ci-hashes.patch`).

### 4.12 The largest mesh of AT-07-05 (row K16)

`at_07_05_a_mesh_of_2_24_and_one_triangles_is_refused` gives a list of 16,777,217 triangles. **The engine takes no memory
for it and reads nothing**: the number is looked at first (4.1). The test itself takes 201 MB for the list.

| System | Memory of the machine | What is known |
|---|---|---|
| this PC | 32 GB | RUN: accepted at 2^24 with small lists of one repeated triangle, refused at one more; the whole file takes 2 s in release and 63 s in debug |
| `windows-latest`, `ubuntu-latest` | 16 GB and 4 processors for a public repository, which this is (VERIFIED: GitHub's table) | that 201 MB fit is an INFERENCE. Memory and time there: NOT RUN before the tests are in the tree |
| `macos-latest` (arm64) | 7 GB and 3 processors (VERIFIED) | the same |
| wasm32 | no test runner in CI | NOT RUN; the test prints it |

The test does not register a mesh of 2^24 different triangles in CI: it would take 20 s and 3 GB in release and minutes in
debug. That a mesh of this size is built and right was RUN once, on this PC (4.1). **So the gap of K16 is closed for the
refusal, and the largest accepted mesh stays a measurement on one PC.** I propose to leave it so.

**Where there is no room for the list, or on wasm32, the test passes and prints a line with NOT RUN** (finding F12; AT-07-05
says so now). Cargo counts it as `ok`, so nobody sees it who does not read the output. So the build run reads it: NOTES.md
names every machine on which the case ran, and every one where the line was printed.

### 4.13 A distance that is too small: a fault of Phase 6 that this run found

Of 20 more seeds for the proof one failed: AT-06-08 with seed 723, one pair of 560,000. A plate of 0.3 mm lies 2.586
micrometres from a box of 22 m, and today's engine says 2.215. With the two shapes in the other order it says 2.586.

**Why** (RUN, `out/p06_wide_look.rs`): the search ends when no corner is nearer along its direction than its nearest point
is long. That proves that the shapes are *no nearer*. That they are *no farther* also needs that point to be one of the
simplex. In a triangle with next to no width the foot of the origin is off by rounding, and then it is not.

**How often** (RUN, 8,400,000 new pairs of the kinds of AT-06-08):

| Too small by more than, as a part of the size | 1e-12 | 1e-11 | 1e-10 | 1e-9 | 1e-8 |
|---|---|---|---|---|---|
| today | 1,914 | 952 | 264 | 19 | 0 (seed 723 has one) |
| with the repair | **0** | 0 | 0 | 0 | 0 |

None was too large. For a game it is harmless: the most that was seen is 0.37 micrometres, and points and normal were
right in the pair that was looked at. But the engine says a number that its own two points do not have, and AT-06-08 let
it pass up to 1e-8 of the size.

**The repair, tried in the trial:** at the end the search adds up its corners with their shares. If that point is not the
nearest point within a touch (1e-12 of the size), the second search runs, which has 32 digits. Today's engine with this
one change passes its own 115 unit tests of `phys_collision`. Speed, today's engine before and after it, eight rounds in
turns, least time: mixed block 2.22 and 2.25 ms (limit 2.5), a touching pair of boxes 0.83 and 0.83 microseconds (1.0),
of 64-corner hulls 5.40 and 5.35 (7). The PC was not empty (RUN, `out/repair-times.csv`).

**Recommended (D-065, point 8):** the repair in step 1 of the build run, and 1e-11 of the size in AT-06-08. Then today's
engine fails that test, with 35 of 420,000 pairs, and passes after step 1. Option: leave both, as a known limit; then
the test fails by chance about once in 10,000,000 pairs.

### 4.14 Speed

The measurements and the limits are in section 6.

## 5. Hard cases

| Case | What is done | Test |
|---|---|---|
| A crate over 800 triangles of a floor | one contact, four points | AT-07-06 (a) |
| A ball that rolls over a seam | the floor's normal, always | AT-07-06 (a) |
| A crate on the edge of a ridge | the ridge's own normals are permitted; the faces' too | AT-07-06 (b) |
| A corner of a crate in a valley | two contacts, one for each side | AT-07-06 (b) |
| A ball, a capsule or a stick at the end of a valley, open or closed by a wall | each side answers with its deepest place; no normal comes out of the back of the surface | AT-07-06 (c); K39 |
| A shape that comes from the side onto an open border | the border pushes it sideways, like the edge of a table, while its centre is above the plane | AT-07-06 (b), the small floor; K38 |
| A shape deep in a sheet smaller than itself | its contacts can push against each other and hold it | counted in AT-07-01 and AT-07-06; K37 |
| A crate inside out in a level with an open floor | `inside_out` names it, by its lowest triangle | AT-07-07 |
| Two halves of a floor with squares of different size | the open edges at the seam count as one plane | AT-07-06 (a) |
| A needle that goes through such a seam at a slant: it is under the one half and comes out through the other | its deep end is a point of the half that it is under, although no edge joins the two (7.3, rule 4) | AT-07-06 (a), at few seeds only (871): **step 7 has a unit test for it** |
| A floor and a wall that meet without common corners, as in most levels: a board that stands before the wall and is sunk into the floor | no edge knows of both, so the shortest way out of the floor seems to be back over its border, through the wall. It is none: the two close around their line, or the way carries the centre behind the wall (7.2, the open border; 7.3, rule 3). The floor lifts the board | AT-07-06 (c), the walls with corners of their own and the walls that go on below |
| A centre of mass exactly on the ground | in front | AT-07-07 |
| A shape in a corner of a room, in three planes at once | three contacts; moved out of all, it is clear | AT-07-01 |
| A shape deeper in a ridge than its triangles are large | comes out in several rounds (seen: 46 on stairs) | AT-07-01, at most 100 rounds |
| A mesh and a hull with one ID | `AssetMismatch` | AT-07-04 |
| A mesh 4 km away | the frames are subtracted in `f64` first | AT-07-06 (a), the turned floor; AT-07-09 |

## 6. Time

The goal, `docs/BRIEF.md` 8: "1,000 awake bodies within 8 ms per 60 Hz tick".

**Measured** (RUN 2026-12-30, this PC, a Ryzen 5 5600X, release, one thread, three rounds, median and in brackets the
least; `out/times.csv`; the bodies are the mixed ones of Phase 6 and lie as Rapier left them; the programs are in
`tools/comparison/` of the trial's clone and not yet in the project). Milliseconds a tick for 1,000 bodies at rest,
contacts with the mesh:

| | Triangles | The trial | Rapier, nothing kept | Box3D stage, nothing kept | Rapier stage | Box3D stage |
|---|---|---|---|---|---|---|
| flat | 5 m | 1.77 (1.71) | 1.96 | 0.67 | 0.09 | 0.10 |
| | 50 cm | 2.47 (2.41) | 6.55 | 2.38 | 0.12 | 0.10 |
| | 5 cm | 52.0 (48.4) | 162 | 59.2 | 6.4 | 0.11 |
| room | 5 m | 1.22 (1.19) | 1.83 | 0.67 | 0.09 | 0.10 |
| | 50 cm | 2.60 (2.56) | 6.63 | 2.42 | 0.12 | 0.10 |
| | 5 cm | 51.1 (49.7) | 172 | 54.0 | 5.9 | 0.11 |
| **terrain** | 5 m | 3.89 (3.82) | 1.76 | 0.87 | 0.32 | 0.19 |
| | **50 cm** | **16.7 (16.3)** | 6.61 | 2.69 | 1.06 | 0.22 |
| | **5 cm** | **467 (457)** | 168 | 47.0 | 38.8 | 1.00 |
| pile on a turned mesh | 5 m | 0.71 (0.69) | 1.35 | 2.66 | 0.67 | 0.66 |
| | 50 cm | 1.21 (1.18) | 2.45 | 3.20 | 0.62 | 0.66 |
| | 5 cm | 14.4 (13.8) | 46.8 | 13.8 | 1.72 | 0.70 |

200 bodies take a fifth, and bodies that slide at 1 m/s about the same (all 42 rows in the file). A terrain with
triangles of 5 cm is far finer than a game needs.

**What is fair and what is not:**
- "Rapier, nothing kept" is Parry's own function for a shape and a mesh, called from nothing: the same question as ours.
  It gives one manifold for each triangle and no merging. Its flag against ghost collisions is on.
- **Box3D's functions for a shape and a mesh are not public.** Only its whole collision stage could be timed, which also
  has the contacts of the bodies with each other. That is why its pile is slower than ours. With them our pile takes 3.8,
  4.4 and 17.5 ms.
- "Stage" is what a game with these engines pays: both keep the contacts of a body that moved little and do not ask
  again. This engine keeps nothing (D-058, point 6), and so its row must be compared with "nothing kept".
- Both work in `f32`, this engine in `f64`.
- Jolt was not timed: it was not asked for.

**So, plainly:**
- On flat floors and in rooms with triangles of 50 cm or 5 cm the trial is as fast as Box3D and about three times as fast
  as Rapier. With large triangles of 5 m it is about as fast as Rapier and two to three times slower than Box3D.
- **On terrain it is 2 to 3 times slower than Rapier and 4 to 10 times slower than Box3D.** Nearly every triangle is a
  plane of its own there, so nothing can be left out early, and the edge rule asks every edge. Of the 35 microseconds of
  a box on 50 cm triangles about half goes into the search and the clipping, and six boxes of ten do all of it twice
  (RUN, on a copy that counts, on a PC that did other work too; the output was not kept).
- **1,000 bodies on a terrain with 50 cm triangles take 16.7 ms: twice the whole budget.** 200 take 3.2 ms.
- **The second search** (32 digits, Phase 6) is asked for 6 to 18 times a tick by 1,000 bodies on the 50 cm terrain, 50
  times on a terrain of 5 m triangles while they slide, and at most 1.7 times in the pile, only between bodies. At 4 to
  20 microseconds each that is at most 1 ms (RUN, `out/times.log`). No limit was hit anywhere.

**Proposed limits (D-065, point 6),** for the build run, by the median of 5 runs, 1,000 bodies at rest, contacts with the
mesh, nothing kept: 15 to 20% above the trial.

| | 5 m | 50 cm | 5 cm |
|---|---|---|---|
| flat, room | 2.2 ms | 3.0 ms | 60 ms |
| terrain | 4.5 ms | 20 ms; goal 10 | no limit; it is told |
| second searches a tick, terrain | 100 | 100 | 200 |

**OVER BUDGET** as in Phase 6: if one is over after step 11, the run finishes its documents, writes OVER BUDGET at the top
of its report and leaves the decision to you.

**What the build run does in step 11,** in this order; every version has to pass all tests of Phase 7 with 20 seeds:
1. In the middle of a plane only the shape's corners are asked, without clipping. The trial has it.
2. The second pass for the places left out runs only over the triangles that it is about, not over all. I expect this to
   bring the 50 cm terrain to 10 to 12 ms (INFERENCE).
3. The planes, the axes and the search in the frame of the mesh once a tick and not once a triangle.
4. A cheap test before the search: a triangle whose plane is farther than the margin is gone.
What it must never do for speed: fewer triangles than the box touches, a bounding volume as a shape, or anything kept
from the last tick.

## 7. Scenes for you to open (E10)

**How to open them:** F1 to F12 are used up, so **SHIFT+F1 to SHIFT+F5 open S13 to S17**. SHIFT alone still makes the
camera fast. Every scene also has its button in the window and its word on the command line (`sandbox_desktop s13`). That
leaves room up to S24.

The viewer draws a mesh with its edges, and **the back of a triangle in another colour**. A contact is a dot with a line
for its normal, as in S8 to S12. **Bodies pass through each other and through the floor in all of them. That is right in
this phase.** They have no gravity or are moved by the scene.

| Scene | What to do | Correct | Wrong |
|---|---|---|---|
| **S13 A room with a ramp and stairs** | Watch. A ball, a crate, a capsule and a hull are carried along the floor, up the ramp, down the stairs and into a corner, a little sunk in. | Every line on the floor points straight up, on the ramp square to it. On the edge of a stair a line may lean. In the corner there are lines from the floor and from both walls. | A line that points along the floor; a shape in a wall without a dot; a dot in the air. |
| **S14 Gliding over seams** | Four shapes glide over a floor of small triangles, over one of large ones, and over two halves that do not fit together. The button takes the seams away: one large box in their place. | The lines stand still and upright, whatever is below. With and without seams the picture is the same. A dot keeps its colour while the shape glides. | A line that flickers or leans at a seam; more than four dots for one shape; a change of colour at every seam. |
| **S15 Terrain** | Shapes glide over hills. The arrows move the crate. | Lines square to the hill below each dot. A crate on a hump has dots where it touches. | A shape in the hill without a dot; lines to the side. |
| **S16 Compounds** | A table, an L and a dumb-bell turn over a mesh and over each other. | Every leg of the table has its own dots. The empty corner of the L has none, also when a ball is in it. No dots between the parts of one body. | A leg without dots; dots in the empty corner; dots inside a body. |
| **S17 A bad mesh and its message** | The button goes through eight meshes: a good one, one with a triangle turned over, a hole, a thin triangle, a triangle twice, three at an edge, a T-junction, a crate inside out. | The text names what is wrong, how often and the first triangle, and that triangle is marked. The ball over the turned triangle has no dot there. The crate inside out has dots only for the ball inside it. | "Fine" for a bad mesh; a wrong triangle marked; a crash. |

Each scene has its texts "todo", "right" and "wrong" in the viewer, like S1 to S12.

## 8. CI

- `P07-ci-hashes.patch` changes `ci.yml` in three places: a comment, the upload of `target/tmp/p07-hashes-*.txt`, and
  `"p07-hashes"` in the list of families. It was tried on nine cases of good and bad files (RUN: all equal; a file
  missing; one character other; empty; CRLF; another format; lines missing; no file of Phase 7; a system without a
  machine). The workflow itself: NOT RUN.
- Without it CI needs no change: the new test files are found by `cargo test --workspace`.
- **From your lock to step 9 CI is red**, because the new tests fail at stubs. That is as in Phase 6.
- Time: the new tests take 40 s in release and 7 minutes in debug with the planner's engine, and 70 s and 14 minutes with the
  reviewer's, on this PC with 12 threads, one file after another (RUN; other programs were busy beside them). A CI machine
  has 3 or 4 processors. I expect 2 to 4 minutes more in release and 20 to 40 in debug (INFERENCE). Each job has a limit of 60
  minutes; with debug and release in one job the last Windows run of Phase 6 took 25. **Watch the debug job from step 7 of the
  build run on.**

## 9. README.md and FFI.md

Step 12. README.md may name what exists only with its test. `FFI.md` names `phys_asset_register_mesh` for Phase 11
already; nothing changes.

## 10. Gate items

| Item | How it is met | Seen by |
|---|---|---|
| G7.1 mesh collision against an oracle | AT-07-01 | `p07_mesh` |
| G7.2 no bumps on seams | **in Phase 7 for the contacts only** (D-064, 4): AT-07-06. As a whole in Phase 8: AT-07-02 | `p07_seams` |
| G7.3 compounds, contacts and mass | AT-07-03, AT-03-02 | `p07_compound` |
| G7.4 static data by ID and hash; a mismatch is an error | AT-07-04, AT-07-09 | `p07_assets`, `p07_state` |
| E1 to E3 gate, build, lint | gate check | the outside gate |
| E4 rollback and restore | AT-07-09 | `p07_state` |
| E5 the same on all systems | hash files | `p07_determinism`, CI |
| E6 no heap in the step | | `p07_alloc` |
| E7 benchmark | the table of section 6, in BENCHMARKS.md | step 11 |
| E8 README true | step 12 | the gate review |
| E9 review by another model | Claude Fable 5.2 | after the build |
| E10 scenes | S13 to S17 | you |
| E11 decisions recorded | D-064 to D-067 | you |

## 11. The tests

31 tests in 10 files. Above each stands which fake it catches.

| File | Tests | Cases for each run (three seeds) | N-oracle in the test |
|---|---|---|---|
| `p06_wide.rs` (AT-06-08) | 3 | 420,000 pairs, 420,000 casts; equal shapes and nearly parallel edges among them | the true distance times 1.003; a hit said too late; a normal that is a degree off |
| `p07_mesh.rs` (AT-07-01) | 1 | five kinds of mesh, 2 to 20,000 triangles, 4,800 pairs | only the triangle nearest the centre |
| `p07_seams.rs` (AT-07-06) | 3 | 41,000 places on four kinds of flat floor; 1,536 places (four seeds, with 504) at each of 15 bends, stairs, rooms, blocks, hills, borders; 86,400 places at the end of a valley, open and closed by three kinds of wall | no edge rule; only the normals of faces |
| `p07_compound.rs` (AT-07-03) | 6 | 1,152 compounds of 2 to 6 shapes against every kind; 288 at meshes; tables; falls of 300 ticks | the hull of the children; one child left out; the same shapes on bodies of their own |
| `p07_assets.rs` (AT-07-04, 05) | 6 | meshes up to 100,000 triangles, one `f32` step off; capacities 1 to 64; hulls of 4 to 256 points; 2^24 + 1 triangles | the test's own hash of the changed copy differs; the shorter list is taken |
| `p07_bad_mesh.rs` (AT-07-07) | 6 | 180 meshes, each with 7 kinds of damage alone and all together; 180 times a crate in a crate and a crate over an open floor, right and inside out, and one triangle turned; lists in any order; what no mesh can be | every damage changes the report; the same crate the right way round is not told; the mesh without a triangle gives another answer |
| `p07_queries.rs` (AT-07-08) | 2 | 24,000 rays, a tenth of them on a seam; 5,900 volumes | both sides; a triangle less; the box of the mesh |
| `p07_state.rs` (AT-07-09, E4) | 2 | 24 scenes, 60 ticks after a rollback and after an image; 216 changed images | a mesh 1 mm higher; the image without the change loads |
| `p07_alloc.rs` (E6) | 1 | steps, queries and contacts with meshes | the counter counts; the building of a mesh is counted |
| `p07_determinism.rs` (E5) | 1 | assets, contacts, worlds: 73 lines | a mesh a thousandth of a millimetre higher changes every line |

- **On the project as it is 24 fail and 7 pass** (RUN in a fresh clone with the six patches of the project). 23 fail with
  "not implemented" and nothing else. `at_06_08_apart_only_with_a_proof` fails on the fault of 4.13. The 7 that pass: the
  other two of `p06_wide`; `at_07_05_a_hull_of_more_than_64_corners_is_refused`; and four of `p07_compound` that need no
  mesh. Those five are true today, and AT-07-03 and 07-05 ask for them, so they stay.
- `PHYS_ACCEPT_SEED` adds a seed to the three fixed ones.
- **The oracle** (`p07_ground.rs`, `p06_exact.rs`) shares no code with the engine: distances by features, depths over all
  directions of faces and edge pairs, both without a tree. The report is counted by its definitions over all triangles.

## 12. Dependencies

None. No crate is added to the engine or to the tests.

## 13. Risks

1. **Time on terrain** (section 6), the largest.
2. **The build run has to write again what the trial does in 2,700 lines** (the asset 890, the contacts 1,816), and a rule
   that is nearly right shows only with some seeds (15.1).
3. **Contacts that are right one by one can still make a stack shake.** Nothing in this phase shows that. AT-07-02 in
   Phase 8 is the first real test of the edge rule, with friction and speed.
4. **Levels made of pieces** (4.4). It is the first thing a small team will meet.
5. **One author** for the trial, the oracle and the text. The reviewer's engine is a second one, but the repairs of the fix run
   went into both by one hand, and the judge was changed by the same hand (0.2, point 3). Nobody else has looked at them yet.
6. **Step 1 changes the search of Phase 6.** Where it runs again a distance changes. In the trial, with meshes and with
   the repair, all 1,414 lines of the hash files of Phases 3 to 6 are those of the project (RUN). The build run compares
   again and says so.

## 14. What is unclear or wrong in the specs

1. **AT-07-01, "per-triangle results equal the convex oracle on that triangle", cannot be kept.** A shape on a flat floor
   overlaps many triangles, and for most of them the least way out is sideways, over an edge to the next one. An engine
   that reports that has the bump of AT-07-02. In its place: the six rules, in `P07-6-compound.patch` (D-065, point 2,
   decided in D-066; rules 4 to 6 with their numbers: D-067).
2. AT-07-05, "a merge tolerance of the hull builder": the builder of Phase 3 has none; which points are corners is decided
   exactly. The text says so; the test does not change (decided in D-066).
3. AT-07-02 has a new line, "When: Phase 8" (D-064). Nothing else in it is touched.
4. `MATH.md` 7 was an INFERENCE. It is written anew (D-065, point 1, decided in D-066) and repaired at four places (D-067):
   15.5. The 23 places where the reviewer had to guess are answered: 15.6.
5. **For the build run,** the first in step 1, the others in step 12:
   - `MATH.md` 6.3 says when the search ends and not that its nearest point must be one of the simplex; 6.10 says "of
     needles it can be less, by 1.1e-9 of the size at the most", and it can be 2.3e-8: 4.13.
   - `NETCODE.md` 4 says "canonical input data" for the content hash and does not say what that is for a mesh: 4.1.
   - `SNAPSHOT.md` lists the kinds of assets (0) and shapes (0 to 3): asset 1 and shape 4 are a mesh.
   - `ARCHITECTURE.md` has `register_mesh` as "later (Phase 7)", and nothing on a room that is too small for the
     triangles of one pair: 4.6.
   - `ARCHITECTURE.md` 7 says for no query whether it sees the back of a triangle: 4.9.
6. `ROADMAP.md` G7.2 and D-064 together: the item is reported twice, for the contacts now and as a whole in Phase 8.

## 15. The proof

**15.1 to 15.3 are the proof of the first version** (the plan run, 2026-12-30, 29 new tests). They stay as they were written,
because the numbers of the faults are defined there. **The proof of the patches as they are now is 15.4.**

Of the first version everything is in `D:\dev\phase-07-evidence\plan\`: `engine\` is the right trial, `wrong\` the one with
faults to switch on, `out\` has the raw output. Of the fix run: `D:\dev\phase-07-evidence\fix-1\`, the same way.

### 15.1 The right engine (first version)

All ten test programs with the three fixed seeds and one more each, 20 more seeds, 721 to 740 (RUN, `out/final/`; the
tests as they are in the patches, and the trial with the repair of 4.13):

| Build | Runs | Passed |
|---|---|---|
| release | 200 | **200** |
| release's optimisation with all debug checks (overflow, debug assertions) | 200 | **200** |
| the plain debug build, seed 741 | 10 | **10** |

**The old tests on the same trial:** all 107 acceptance tests pass too, so 136 of 136, in release and in plain debug (seed
741; `out/all-release.txt`, `out/all-debug.txt`). Of its 410 unit tests one fails, as it must: the one of section 2 that
takes shape kind 4 as one that cannot be. The hash files of Phases 3 to 6 hold every line of the project's.

**The first try of this table failed once,** with seed 723 in AT-06-08, and that was the fault of 4.13 and not of the
trial. Before that, a version of the tests that was a little less sharp (15.2, last lines) passed 298 runs with other
seeds in release. AT-06-08 looks at 560,000 pairs in each of its runs; none was without a proof.

**What the tests found in the trial itself while it was written.** The build run may meet the same twelve:
- at the end of a valley the shortest way out carried the centre through the other wall (seen only with seed 504);
- many short edges were a hair out of line, and contacts stayed that another one covers (seeds 504 and 605);
- at a T-junction a point on the side of a shape was left to nobody (seed 633);
- a spare point with the name of a real one took its place;
- the numbers of vertices moved when a triangle without area was left out;
- a centre exactly on the plane counted as behind;
- of two points at one place the order decided which one stayed;
- a face that lies deeper than the nearest edge was not looked at;
- the net brought back triangles that were only near, and gave nothing at the corner of a mesh;
- a neighbour across an open border was seen only at the end of the edge;
- points on a flat seam were left to a neighbour that did not touch.

Eight faults were in the tests, not in the engine, and are repaired: among them a wrong expectation for an image that
contradicts itself, a tolerance for rays without the angle at which they hit, a rule for rays at the rim of a mesh, and
a hull so thin that its middle began under the floor.

### 15.2 The wrong engines (first version)

62 faults, each alone, each with the tests that can see it, on the three fixed seeds (RUN, `out/faults/`,
`out/faults2/`; with no fault everything passes; `p06_wide` still with the milder 1e-8 of 4.13). **59 fail.** The number
after a test is how many of its tests fail.

| Fault | Fails in |
|---|---|
| **1 only the nearest triangle** | mesh, seams 2, compound 2, bad mesh 2, determinism |
| **2 a missed tree node** | mesh, seams 2, compound, bad mesh 2, queries, determinism |
| **3 the box in place of the mesh** | mesh, seams 2, compound, bad mesh 3, determinism |
| **4 the edge rule off: normals of edges at flat seams** | mesh, seams 2, compound 2, bad mesh |
| **5 wrong winding taken without a word** | bad mesh |
| **6 the host's order decides** | bad mesh |
| **7 only the ID is compared** | assets, state |
| **8 a child left out** | compound 3 |
| 9 a hull takes its first 64 points | assets |
| **10 the edge rule takes contacts away at a real ridge** | mesh, seams, compound, determinism |
| 11 the old rule of `MATH.md`; 12 Jolt's; 13 faces first; 14 Parry's | each: mesh, seams 2, compound, bad mesh |
| 15 an open border taken for flat | mesh, seams, compound, bad mesh, determinism |
| 16 neighbours by the number of the vertex | seams, bad mesh 2 |
| 17 at an open border nobody else is looked at | seams |
| 18 held from behind too | seams, bad mesh, determinism |
| 19 a centre on the plane is behind | bad mesh |
| 20 no merging | seams, bad mesh |
| 21 the first four points; 22 merged within 5 degrees | mesh, seams, compound |
| 23 points on flat seams stay | seams |
| 24 no room: what is over is left out without a word | bad mesh |
| 25 contacts that another one covers are not left out; 27 no spare points; 28 the box is not widened | seams, each |
| **26 a way out through another triangle counts** | **passes on the three seeds**: 15.3 |
| **29 no net** | **passes**: 15.3 |
| **30 a hollow edge is taken for a ridge** | **passes**: 15.3 |
| 31 a contact on a plane covers another one also where the plane ends in between | mesh, seams |
| 32 `child` is the triangle's number | seams |
| 33 `child` is always the same | mesh, seams, compound, bad mesh 2, determinism, state |
| 34 depth wrong by 0.5 mm; 35 the normal turned round | each: mesh, seams 2, compound 2, bad mesh |
| 36 a point's name depends on the triangle | bad mesh |
| 37 triangles without area stay | bad mesh 3 |
| 38 a triangle twice stays; 39 it goes without a word | assets, bad mesh |
| 40 at an edge of three the first two are neighbours | bad mesh 2 |
| 41 the content hash of rounded numbers | assets, determinism |
| 44 a mesh on a dynamic body | assets |
| 45 a ray hits backs; 46 a ray beside a triangle still hits it; 48 the first hit and not the nearest | queries |
| 47 the shapes of one body meet | compound 3 |
| 49 `overlap` from the front only; 50 the place of the mesh on its body is forgotten | queries |
| 51 2^24 + 1 triangles are taken; 53 one ID with other content; 55 one asset too many | assets |
| 52 open edges near others are not told; 63 the first triangle told is the last one found | bad mesh |
| 54 a rollback leaves a later mesh; 56 a shape with an asset of the other kind | state |
| 57 memory is taken in a step | alloc |
| 58 the normal is not turned when the mesh is second | compound |
| 59, 60 the search of Phase 6 ends without its proof, in two ways | `p06_wide` 2 |
| (not counted among the 62) today's search as it is, without the repair of 4.13 | `p06_wide` |
| 61 a hash map's order decides | seams, bad mesh 2, determinism, state |
| 65 no contact before they touch | mesh, seams 2, compound 2, bad mesh 2 |
| 67 the first shape has no mass | compound |

Faults 23, 32 and 33 passed at first. The tests were made sharper for them: on a floor of one plane the `child` may not
change, no point may be named by a seam, and no two contacts of a pair may have the same `child`.

### 15.3 What passes, and why (first version; 26 fails now, and the unit test for 29 cannot be written: 15.4)

- **26: a way out that carries the centre through another triangle.** It passes on the three fixed seeds. Of twelve more
  seeds one catches it (504, AT-07-06). It needs a shape at the very end of a valley. So the gate alone would let it
  through, and step 7 has a unit test for it.
- **29: no net.** The net asks again without the edge rule if a shape is in the mesh and no contact is left. It passed
  with twelve more seeds in both tests: no case in them needed it. It stays, because it stands between a mistake in the
  rule and a body that falls through. It is counted, and step 7 has a unit test for it and its count.
- **30: a hollow edge taken for a ridge.** It passed with twelve more seeds too. It is the same engine: at a hollow edge no
  direction lies behind both faces, so the rule permits none, whatever the edge is called.

### 15.4 The proof of the patches as they are now (fix run, 2027-01-01)

All RUN with the final patches and the final state of both repaired engines, on this PC. Raw output:
`D:\dev\phase-07-evidence\fix-1\out\`.

| What | Planner's engine | Reviewer's engine |
|---|---|---|
| All 138 acceptance tests, release, the three fixed seeds | **138 of 138** | **138 of 138** |
| The same, plain debug | **138 of 138** | **138 of 138** |
| The 31 new tests, release, 20 seeds that no run had used (3021 to 3040) | **20 of 20 runs** | **20 of 20 runs** |
| The review's `search`: six meshes, 20,000 places each | nothing refused | nothing refused |
| The review's `needle`: 81,219 needles at the end of a valley | nothing refused | nothing refused |

**What unused seeds found on the way there.** About 1,100 seeds of the seams and 440 of the compounds were tried, most of them
before the last repairs. Each line is a trap for the build run, which has to write all this again:

| Seed | Whose fault | What | Now |
|---|---|---|---|
| 844, 853, 854, 857 | planner's engine | `needed` was one too many where the room cut the lists short | repaired; 4.6 names the trap |
| 871 | reviewer's engine, and the text | the deep end of a needle was lost at a T-junction | repaired; `MATH.md` 7.3, rule 4 |
| 892, 899 | the judge | it asked for a contact that 7.2 refuses, within 0.1 mm of a corner | repaired (rule 2) |
| 2014, 2066 | planner's engine | a contact of an edge took points of the whole face, beside that edge | repaired |
| 2066 | the judge | the known limit K39 went by the deepest point and not by the nearest | repaired |
| the last mesh of `search` | both engines, and the text | a way out of a floor through a wall that has no corners in common with it | repaired; 7.2 and 7.3, rule 3 |
| 2121 | planner's engine | a board that is 2 micrometres over an open border had no contact: the deepest place counted only from 10 micrometres on | repaired |
| 2277, 2288 | reviewer's engine | a contact at a corner of the mesh that is not under the face of the board; the side next to it is, and leans by 1e-5 rad | repaired |
| 2363, 2529 | both engines | the new rule for walls looked at one open side only, where two pass within 0.1 mm of the point | repaired; 7.2 says "every" |
| 2809, 2831 | planner's engine | on flat floors: a capsule got points with the name of a seam; the four points of a hull over a T-junction covered 82% and not 90% | **not repaired.** The reviewer's engine passes both |
| 803, 810, 829, 2005, 2006, 2133, 2188, 3146 | the tests | a right engine is refused for rounding, or needs more than 100 rounds | the seventh patch, 15.5 |
| 877, 1112 | the engine of Phase 6 | AT-06-08: two shapes that are 0.1 and 30 nanometres apart are said to touch (5.5e-9 and 3.6e-9 of their size) | **not repaired:** K31, a question in NOTES.md |

**The wrong engines,** all of both lists again, on the three fixed seeds. Each ran until the first test program that
refuses it; one that passes has passed all ten.
- *Planner's:* 64, the 62 of 15.2 and two for the new rules (68, a line that no edge knows of is a border; 69, only the
  neighbours over an edge are asked whether the centre is carried behind them). **61 fail, 26 among them. 28, 29 and 30 pass.**
- *Reviewer's:* 40, its 38 and the same two (39, 40). **36 fail, 1, 3, 16, 32 and 37 among them. 31, 33, 34 and 35 pass.**

| Passes | What is wrong in it | Why no test sees it | Would a player notice? |
|---|---|---|---|
| 28 | the box of the search is not made larger for a deep shape | the triangles that it misses are beside the shape, and since the repair of rule 4 those that the shape is in have their deepest place as a point anyway. 60 more seeds: it fails at one, and there both right engines fail too | no |
| 29, and 35 of the review | no net | rules 3 to 5 leave it nothing to do (`MATH.md` 7.3, rule 7); its count is 0 in every run | no. But it is the second lock: without it a mistake in those rules would show as a body that falls through |
| 30 | a hollow edge is called a ridge | it is the same engine: no direction lies behind both faces of a hollow edge | no |
| 31 | the face is preferred to other ways out up to twice their depth, not up to 5% | the rules ask for a way out, not for the shortest: up to three times the known way is allowed | no (the review, 6.2): beside a ridge a shape is lifted out along the floor's normal, up to twice as far as the least way |
| 33 | beside a bend, a deep shape gets its deepest contact only | rule 5 allows it, by your decision (D-067, point 5) | **yes,** if it stays so with a solver: a plank in a gutter would rock. On the Phase 8 list |
| 34 | beside a bend, a contact that is less than a quarter as deep as the deepest is left out | the next answer leads the shape out of it, and rule 5 allows a second one | hardly: a body that leans on two faces sinks into the less loaded one by a part of the depth it has in the other |

**Times** of the 31 new tests with the three fixed seeds, one file after another, while other programs were busy on the PC:
planner's engine 39 s in release and 7 min 8 s in debug; reviewer's engine 72 s and 14 min 20 s.

### 15.5 What the fix run changed (2026-12-31, D-067), with every number

**In the rules of `MATH.md` 7, seven repairs,** in the text and in copies of both engines:

| Where | Before | Now | What showed it |
|---|---|---|---|
| 7.2, a vertex with triangles all around it | the directions of the surface alone | and `n` points to the side that is seen | a closed end of a valley gave a normal out of its back |
| 7.2, an open border | the side that is seen is asked of no border | it is asked where other triangles close around the point, although no edge joins them | the review's `search`, in its last mesh, and then a probe of this run: a floor and a wall without common corners. Both engines pushed a shape out of the floor into the wall at up to 2,146 of 8,152 places (boards, a valley of 30 degrees), and at none where the corners are common. Also before the fix run |
| 7.3, rule 3, the way that carries the centre behind a triangle "at that feature" | both engines asked the neighbours over an edge | every triangle within 0.1 mm of all points of the contact is at the feature | the same; where the wall goes on below the floor only this helps |
| 7.3, rule 4 | the points of 6.5 | and always the deepest place of the triangle | F2: a ball or the end of a capsule beside the triangle had no point, or too shallow a one; a long box too |
| 7.3, rule 4, which points below the face count | "reached over flat edges" | and over a T-junction or two borders that nearly meet, as 7.2 has them | the reviewer's engine lost the deepest point of a needle at a T-junction (seed 871; also before the fix run), the planner's did not |
| 7.3, rule 5 | "clear of its triangle", undefined | the triangle would have no point below it any more, asked a micrometre farther | the two engines had read it in two ways |
| 7.3, rule 7, the net | "every normal" | the triangle's own, and the count is 0 | the judge refused the others, rightly |

Both engines were then made to follow the text; before that the reviewer's had 636 and the planner's 773 wrong contacts in the
new test of the end of a valley, on the three fixed seeds, at its first five ends; and with all other repairs, but without
the two for walls that have no common corners with the floor, 176 and 178 at the two ends with corners of their own.

**In the tests, every number that is another one.** S: stricter. W: wider. N: new, in a place where nothing was asked.

| Rule or test | Before | Now | |
|---|---|---|---|
| Rule 2, the distance that must be told | asked where the way is permitted to 0.5 degrees | to the 1e-4 of 7.2, at the nearest point **and at every corner within 0.1 mm of it, and against every triangle within 0.1 mm** (F9) | **W**, by your order: fewer triangles must answer. Both right engines were refused at four places for the 0.5 degrees. The 0.1 mm is the one of 7.2; without it the judge asked for a contact that 7.2 refuses, at 2 of 40 new seeds (15.4) |
| Rule 4, no triangle within 0.01 mm of the point | any normal passed | none passes (F4) | S |
| Rule 4, a normal out of the back of the surface | passed inside a flat triangle and at a closed vertex | refused (F5) | S |
| Rule 4, the extra degree | for every contact | only where the points lie on triangles with different normals, and only by the angle between them (F5) | S |
| Rule 4, the way out carries the centre of mass behind the surface | nothing asked | refused: more than 0.01 mm in front before, more than that and the tolerance of a length behind after | **N, not in your order:** nothing else sees the faults 26 and 32 |
| Rule 5, contacts that push against each other, not a deep shape | passed | refused (F1) | S |
| Rule 5, the same, a deep shape | passed in silence | counted and printed (F11) | S |
| Rule 5, what may be left after one answer, not a deep shape | less than a quarter of its depth | any, if one contact alone leads out of that triangle; else nothing | **S and W, not in your order:** see below |
| Rule 6, no number changed | 5 mm, a tenth, three times | the same, now in the text (F5) | |
| AT-07-03, the known way out of a compound at a mesh | tolerance 1e-5 m | 1e-6 m, as in AT-07-01 | S |
| AT-07-03, at a mesh | a deep shape: rules 1 to 4; only the shape that was thrown | all six rules, every shape (F16) | S |
| AT-07-06, needed contacts | three seeds | and 504: 1,536 places a bend, not 1,152 | S |
| AT-07-06, the end of a valley | no test | 86,400 places at nine ends: open, and walls with common corners, with corners of their own, and that go on below; no wrong one; the net 0 times; at most 1 in 1,000 at the known limit, with a contact point within 1 mm of the open end (the first draft asked that of the *deepest* point: too narrow, seed 2066); the model without an edge rule is refused at 1 in 20 at least; 1 in 20 at least touch | N |
| AT-07-07, the report | `inside_out` of the whole mesh; loose at any other triangle | by closed piece; not at a triangle with both ends of the side (F6, F7) | S |
| AT-07-07, pieces | no test | 180 times four levels of two pieces and one turned triangle | N |
| AT-07-07, no area | no triangle near the limit | heights of 0.3 to 0.85 and 1.2 to 3 times the limit (F15) | S |
| The maker of places | gives up after 1,000 tries | after 10,000 | neither: it stopped the test at 2 of 80,000 places |

**The one rule that is another one: "a quarter of its depth".** The review left it as it was, and your order does not name it.
The new scene showed that it is wrong: a stick that lies in both sides of a valley near its end can have up to 88% of its
depth left after one answer in which every contact is right, because the way out of the one side carries the tip along the
other. And it was loose: at any other place it let an engine leave out a contact that is up to a quarter short. The new rule
asks for a reason: one of the contacts alone leads out of the triangle that the shape is still in. *Options:* A, this rule
(in the patches); B, the quarter stays and the end of a valley gets a limit of its own. *Recommended: A.*

**Three gaps in the tests, found at 8 new seeds, and not repaired in the six patches,** because the repair makes a number
wider and you excluded that. (Five of some 440 seeds of the compounds, three of some 1,100 of the seams.) In each of them a
right engine is refused:
- seed 810, `at_07_06_flat_seams_are_one_floor`: a capsule whose axis is 0.2 micrometres long;
- seeds 803, 829, 2005, 2006 and 2188, `at_07_03_the_contacts_of_a_compound_are_those_of_its_shapes`: round shapes whose axis
  or middle lies on a surface to the last bits, so that the direction of their contact is made of rounding;
- seeds 2133 and 3146, `at_07_06_a_needed_contact_is_there`: a hull that is 11.6 cm (and one that is 50 cm) deep in stairs of
  5 cm triangles. Each of its contacts is right, and it comes out in a zigzag, by about 2% of the rest each time. They need
  110 and 126 rounds, and the test allows 100 (on both engines).

`P07-7-rounding.patch` closes the three with 13 lines (tried: all eight seeds pass with it, on both engines). It is a seventh
patch, for after the six, if you want it. *Recommended: yes.* Without it the build run meets such a seed about once in 75, so with 20
seeds before each commit at about every fourth one, and may report it with this section as the reason.

### 15.6 Where the 23 places of the review (1.2 and 1.4) are answered

| Place | Question, in short | Answered in |
|---|---|---|
| 1 | can a triangle beyond the margin hold a point? | `MATH.md` 7.3, rules 2 and 4 |
| 2 | why the larger box? | 7.3, rule 1 |
| 3 | the number spaces of `child`, and that it is unique | 7.3, Names |
| 4 | a side condition for a vertex | 7.2, the vertex |
| 5, 6 | "the largest coordinate": of what? one check or both? folded back? | 7.1, rule 5 and the paragraph on one side |
| 7 | triangles on one another at a crowded edge | 7.1, rule 4 |
| 8 | the points of a face in a deep shape; which depth counts | 7.3, rules 4 and 5 |
| 9 | which face is preferred | 7.3, rule 3 |
| 10 | `part`, and `needed` in `NoRoom` | 7.3, Names; 4.6 here and the text of `mesh_contacts` |
| 11 | two points along an edge | 7.3, rule 4, last line |
| 12 | "clear of its triangle" | 7.3, rule 5 |
| 13 | a point on a flat seam for an axis of the shape's own face | 7.3, rule 3 |
| 14 | the face points of a long shape at a slant | 7.3, rule 4, the deepest place and "left to the neighbour" |
| 15 | the depth of the face in the comparison | 7.3, rule 3 |
| 16 | vertices that nobody uses | 7.1, rule 1 |
| 17 | what the net may answer | 7.3, rule 7 |
| 18 | two meshes | 7.3, "What it does not do": no contact |
| 19 | the order of refusals in `create_mesh` | section 3 here, and the text of `create_mesh` |
| 20 | the box of a turned mesh | 7.5 |
| 21 | the point of a ball beside the triangle | 7.3, rule 4, the deepest place |
| 22 | opposed ways out | 7.3, "What it does not do" (K37) |
| 23 | a stick under the rim | 7.3, "What it does not do" (K39) |

## 16. What the plan run and its fix run did not do

- No implementation. The trial engine is not a proposal for the code, and the build run must not copy it.
- No scene was tried. The workflow of CI was not run with the new tests.
- No mesh exported from Unity or Blender was read. The tests make meshes that have what such files have: vertices split
  at every hard edge, triangles without area, holes.
- The plan run had no second right engine by another author; the review wrote one. The fix run changed copies of both and
  wrote no third.
- No scene for the net, fault 29: none exists (15.4).
- Nothing with the solver: what a body does that is held from two sides (K37), at the rim of a valley (K39) or in a gutter
  (rule 5) can only be seen in Phase 8.
- Jolt was not timed.
- Another way to build the tree was not measured (4.1).
- Whether 1 degree is right for the solver can only be known in Phase 8.

## 17. Sources

| Source | Used for | Label |
|---|---|---|
| Jolt Physics v5.7.0 (cf16769): `ActiveEdges.h`, `InternalEdgeRemovingCollector.h`, `CollideConvexVsTriangles.cpp`, `MeshShape.cpp`, `Indexify` | active edges and the 5 degrees; which contacts are taken away; the back of a triangle; what is cleaned; 0.1 mm | VERIFIED: read in this run. Nothing copied |
| Box3D v0.1.0 (8441b4a): `mesh_contact.c`, `b3MeshDef` | order of faces, edges and vertices; 256 triangles; merging by `cos 0.996` | VERIFIED: the same |
| Parry 0.31.1 and Rapier 0.36.1: `TriMeshFlags`, `contact_clustering.rs` | pseudo-normals, `FIX_INTERNAL_EDGES`, clusters for the solver | VERIFIED: the same |
| bepuphysics2 (29ed466): `MeshReduction.cs` | contacts blocked by a neighbour | VERIFIED: the same |
| Box2D (3fb7f9d): `manifold.c`, chain segments; E. Catto, "Ghost Collisions", 2020 (`box2d.org/posts/2020/06/ghost-collisions/`) | the Gauss map at a corner; one-sided chains | VERIFIED: both opened |
| J. A. Baerentzen and H. Aanaes, "Signed distance computation using the angle weighted pseudonormal", 2005 | which directions belong to an edge or a vertex | UNVERIFIED: known, not opened in this run |
| Unity manual and script reference: graphics performance; `MeshColliderCookingOptions`; `Physics.queriesHitBackfaces`; the page on creating meshes | split vertices, welding, backs, winding | VERIFIED: opened |
| GitHub Docs, "GitHub-hosted runners reference" (`docs.github.com/en/actions/reference/runners/github-hosted-runners`) | memory and processors of the CI machines (4.12) | VERIFIED: opened on 2026-12-30 (by a sub-agent that only read the page) |
