# Research for the engine

Phase 0, 2026-12-01. This file explains each topic in plain language first, then the math, then
what the sources say and what Phase 1 must decide.

Labels: **VERIFIED** = I opened the source in this run and read it. **DERIVED** = I worked the
math out here; section 17 has a numeric check for each one and says which checks are independent
and which only evaluate the formula. **INFERENCE** = my conclusion or standard
textbook knowledge I did not re-open. **UNVERIFIED** = not opened. **NOT FOUND** = searched, found
nothing. Speed numbers are always the author's own, never mine.

Main sources opened (cited below by short name):
- [Catto 2015] GDC slides, numerical methods and gyroscopic torque: https://box2d.org/files/ErinCatto_NumericalMethods_GDC2015.pdf
- [Catto 2013] GDC slides, continuous collision: https://box2d.org/files/ErinCatto_ContinuousCollision_GDC2013.pdf
- [Catto 2010] GDC slides, GJK: https://box2d.org/files/ErinCatto_GJK_GDC2010.pdf
- [Solver2D] https://box2d.org/posts/2024/02/solver2d/
- [Box2D determinism] https://box2d.org/posts/2024/08/determinism/
- [Box2D docs] https://box2d.org/documentation/md_simulation.html
- [Box2D ghost] https://box2d.org/posts/2020/06/ghost-collisions/
- [Gregorius 2015] GDC slides, contact creation: https://media.steampowered.com/apps/valve/2015/DirkGregorius_Contacts.pdf
- [Eberly] Polyhedral mass properties: https://www.geometrictools.com/Documentation/PolyhedralMassProperties.pdf
- [Small Steps] Macklin et al. 2019: https://mmacklin.com/smallsteps.pdf
- [XPBD bodies] Müller et al. 2020: https://matthias-research.github.io/pages/publications/PBDBodies.pdf
- [AVBD] Giles, Diaz, Yuksel 2025: https://graphics.cs.utah.edu/research/projects/avbd/Augmented_VBD-SIGGRAPH25.pdf
- [OGC] Chen et al. 2025: https://graphics.cs.utah.edu/research/projects/ogc/Offset_Geometric_Contact-SIGGRAPH2025.pdf
- [ABD] Lan et al. 2022: https://arxiv.org/abs/2201.10022
- [Jolt arch] https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md
- [PhysX CCD] https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/AdvancedCollisionDetection.html
- [Rust f32] https://doc.rust-lang.org/std/primitive.f32.html
- [Wasm numerics] https://webassembly.github.io/spec/core/exec/numerics.html

---

## 1. Integration and gyroscopic torque

**Plain language.** Each tick the engine first changes every body's velocity (gravity, forces,
contact pushes) and then moves the body using the new velocity. That order is called
semi-implicit Euler. It is cheap and does not blow up easily. Spinning is harder: a body that is
not a sphere "wants" to wobble, because its spin and its angular momentum point in different
directions. That effect is the gyroscopic torque. Ignore it and a thrown hammer spins like a
perfect wheel forever. Compute it carelessly and the spin speeds up until the simulation explodes.

**Math.**
- Linear: `v' = v + h F/m`, then `x' = x + h v'`.
- Free fall from this rule (DERIVED): `v_k = v0 - g h k`, so
  `y_N = y0 + h * sum(v_k, k=1..N) = y0 + v0 N h - g h^2 N (N+1) / 2`.
  Against the exact `y0 + v0 t - g t^2 / 2` at `t = N h`, the simulated body is lower by
  `g h t / 2`, for any `v0`. At 60 Hz after 1 s that is 0.08175 m. The error shrinks in
  proportion to `h`: that is the convergence test.
- Rotation (Euler's equation): `I w_dot + w x (I w) = T`. The middle term is the gyroscopic torque.
- Orientation: with `w` in world coordinates, `q_dot = 1/2 * (0, w) * q` (the angular velocity
  quaternion multiplies on the left). With `w` in body coordinates it multiplies on the right.
  Phase 1 must pick one and test it with a rotation about a non-principal axis. INFERENCE.
- World inverse inertia: `I_world^-1 = R I_body^-1 R^T`. It changes every time the body turns.

**What the source says** ([Catto 2015], VERIFIED).
- Explicit Euler is unstable. Implicit Euler is stable but damps motion. Semi-implicit Euler is
  his recommended first choice.
- Applying semi-implicit Euler to the gyroscopic term blows up, because that term is quadratic in
  the angular velocity.
- "Many physics engines simply drop the gyroscopic term." Then a capsule "spins forever".
- Using angular momentum as the state is stable but gives the wrong angular velocity, because the
  old inertia tensor has to be used.
- His method: integrate ordinary torques explicitly, then solve the gyroscopic part implicitly in
  body coordinates, where the inertia tensor is constant, with **one** Newton step:
  residual `f = h * wb x (Ib wb)`, Jacobian `J = Ib + h (skew(wb) Ib - skew(Ib wb))`,
  update `wb <- wb - J^-1 f`, then rotate back to world coordinates.
- Box3D's author says Unreal's Chaos lacked gyroscopic torque until late 2024
  (https://box2d.org/posts/2026/06/announcing-box3d/, VERIFIED). So this is a real gap in
  shipping engines, and it is cheap to close.

**Consequences for tests.** The intermediate-axis flip only appears if the gyroscopic term is
there. The flip period is not one number: it grows as the starting wobble shrinks (section 17:
6.9 s to 16.4 s for the same body). A test must fix the wobble and compare with an independent
integrator. An implicit gyroscopic step loses a little energy and does not conserve angular
momentum exactly (INFERENCE from the implicit Euler behavior shown in the slides), so drift
bounds must be stated, not assumed zero.

**Phase 1 decides:** quaternion convention; when to normalize; gyroscopic method (leading option:
Catto's); the allowed energy and momentum drift for free rotation.

## 2. Mass properties

**Plain language.** Mass says how hard a body is to push. The inertia tensor says how hard it is
to spin about each direction. A long stick is easy to spin about its length and hard to spin end
over end, so one number is not enough. For a made-up shape (a hull, or several shapes glued
together) the engine must find the balance point and the full tensor.

**Math** (uniform density; DERIVED or standard).
- Sphere: `I = 2/5 m r^2`.
- Box with full sides `a, b, c`: `Ixx = m (b^2 + c^2) / 12`, and the same pattern for the others.
- Capsule along Y, cylinder height `L`, radius `r`: cylinder mass `mc`, each hemisphere `mh`.
  `Iyy = mc r^2 / 2 + 2 * (2/5) mh r^2`.
  `Ixx = Izz = mc (r^2/4 + L^2/12) + 2 mh [ (83/320) r^2 + (L/2 + 3r/8)^2 ]`.
  (A hemisphere's center of mass is `3r/8` from its flat face; `83/320 = 2/5 - (3/8)^2`.)
- Moving an axis (parallel axis theorem): `I' = I + m (|d|^2 E - d d^T)`.
- Compound: rotate each child tensor into the parent frame, shift it to the common center of
  mass with the rule above, and add.
- Convex hull or closed mesh: sum signed tetrahedra from the origin to each triangle
  (`V = a . (b x c) / 6`), or reduce the volume integrals to surface integrals with the
  divergence theorem. [Eberly] (VERIFIED) revisits Mirtich's 1996 method for exactly this.
- Principal axes: the tensor is symmetric, so it can be diagonalized. A diagonal tensor is valid
  only in that frame (BRIEF 5.6.1 is right).

**Traps.** Wrong triangle winding gives negative volume. Two equal eigenvalues make the principal
axes ambiguous; the choice must be deterministic. Very thin shapes give tiny eigenvalues and huge
inverse inertia.

**Phase 1 decides:** store the full 3x3 or a principal frame plus a rotation; the eigen solver
and its fixed iteration count; the oracle (analytic for primitives, seeded numerical integration
for hulls and compounds).

## 3. Broad-phase

**Plain language.** Testing every pair of bodies is too slow: 5,000 bodies make about 12.5
million pairs. The broad-phase wraps each body in a box and quickly finds the boxes that overlap.
Only those pairs get the expensive exact test.

**Options.**
| Method | Good at | Weak at |
|---|---|---|
| Dynamic AABB tree with enlarged ("fat") boxes | Mixed sizes, sparse worlds, queries | Tree shape depends on history; needs care for determinism |
| Sweep and prune (sorted lists) | Mostly still scenes | Many bodies lined up on one axis; teleports |
| Uniform grid or spatial hash | Many same-size bodies | Mixed sizes; picking the cell size |

- Complexity (INFERENCE): a balanced tree answers a query in about `log N`; all three give about
  `N log N` or `N` total in friendly scenes. If everything overlaps everything, the output itself
  is `N^2` pairs and no method helps. BRIEF 5.6.2 is right to demand that this be said.
- Jolt uses a four-way tree, one per layer, with lock-free updates ([Jolt arch], VERIFIED).
- Unity Physics added incremental trees because rebuilding each frame was costly when few bodies
  move (Unity staff post, VERIFIED:
  https://discussions.unity.com/t/physics-development-status-and-next-milestones-may-2025/1637988).

**Determinism lesson from Box3D** (VERIFIED, https://github.com/erincatto/box3d/issues/186 and
https://github.com/erincatto/box3d/issues/134). A user showed that time of impact changes with
the order in which the tree returns candidates. The author's direction: sort pairs, and make
queries insensitive to tree order. For this engine: pair lists and query results must be put in
a stable order before anything depends on them, or the tree itself must be part of the snapshot
and rebuilt identically.

**Phase 1 decides:** the structure (leading option: dynamic tree); the margin; the pair sort key;
whether the tree is saved or rebuilt on restore; what happens when the pair buffer is full.

## 4. Narrow-phase: GJK, EPA, SAT, clipping, manifolds

**Plain language.** For each candidate pair the engine needs to know: are they touching, how
deep, in which direction to push, and at which points. One point is enough for a ball. A box
resting on the floor needs several points or it wobbles.

**The tools.**
- **Support function:** "which point of this shape is farthest in direction d?" Spheres, capsules,
  boxes and hulls each answer it cheaply. INFERENCE.
- **GJK** finds the distance between two convex shapes using only support functions. It works on
  the Minkowski difference and uses barycentric coordinates to find the closest point on a small
  set of points called a simplex ([Catto 2010], VERIFIED for these concepts).
- **EPA** continues from GJK when shapes overlap and finds the penetration depth. Jolt runs its
  narrow-phase queries with GJK and EPA ([Jolt arch], VERIFIED).
- **SAT** (separating axis test): two convex shapes do not touch if some axis separates them. For
  polyhedra the candidate axes are the face normals of each and the cross products of edge pairs:
  15 axes for two boxes (3 + 3 + 9). INFERENCE (textbook). The axis of least overlap gives the
  contact normal.
- **Clipping:** once the touching faces are known, cut one face's polygon against the side planes
  of the other to get every contact point in one go ([Gregorius 2015], VERIFIED).
- **Manifold:** the set of contact points sharing one normal. Gregorius assumes at most four
  points, and calls a manifold stable when the center of mass projects inside it. To reduce a
  larger set he keeps the deepest point, then the farthest from it, then the points that
  maximize area ([Gregorius 2015], VERIFIED).
- **One-shot or incremental:** building the manifold at once by clipping, or adding one point per
  frame. PhysX documents that its incremental mode can reduce stacking stability ([PhysX CCD],
  VERIFIED). Leading option here: one-shot manifolds.

**Why feature IDs matter.** Warm starting reuses last tick's impulses. That only works if "this
contact point" can be recognized next tick. An ID built from the features that made the point
(which face, which edge) does that. INFERENCE.

**Degenerate cases to specify** (INFERENCE): shapes just touching; one inside the other; parallel
edges (cross product near zero); needle and pancake shapes; huge size ratios; positions far from
the origin, where 32-bit floats lose precision. [Solver2D] (VERIFIED) describes that last problem
and the fix: keep contact points in local coordinates and work with position changes.

**Phase 1 decides:** which pairs use exact analytic tests, which use SAT, which use GJK and EPA;
tolerances and iteration limits; what is returned when an algorithm does not converge; the
reduction rule and the feature ID format.

## 5. Triangle mesh internal edges ("ghost collisions")

**Plain language.** A floor made of many triangles is flat, but the engine sees each triangle
separately. A box sliding across can catch on the shared edge between two triangles as if it were
a step, and stop or hop. Nothing is really there: hence "ghost".

**What exists** (VERIFIED).
- Jolt marks each mesh edge as active or inactive when the mesh is built (default threshold 5
  degrees). On an inactive edge the contact normal is forced to the face normal. An optional
  run-time check goes further, but only for shared edges within the same shape ([Jolt arch]).
- Box2D gives each edge knowledge of its neighbors and rejects contact normals outside the range
  allowed by the corner's shape ([Box2D ghost]).
- Box3D lists "Improved ghost collision mitigation" as future work. So even the newest engine
  does not call this solved (https://box2d.org/posts/2026/06/announcing-box3d/).

**For this engine** (INFERENCE): precompute edge adjacency and convexity when a mesh is built,
restrict each contact normal to the valid range at that feature, and state a measured bound on
the bump (gate G7.2). Speculative contacts make ghost hits more likely (section 7).

## 6. Solvers

**Plain language.** After collision detection the engine has a list of rules: "these two points
must not get closer", "this joint must stay together", "friction resists sliding here". The solver
finds pushes (impulses) that satisfy them. It cannot solve them all at once cheaply, so it visits
them one at a time, several times, and each visit disturbs the others a little less. The main
design questions are how to remove overlap without adding energy, and whether to spend the time
on more passes or on smaller time steps.

**The building blocks** ([Solver2D], VERIFIED unless marked).
- **Sequential impulse / PGS.** For a contact: `dj = -m_eff * vn`, then clamp the **total**
  impulse to stay non-negative, and apply only the change. Clamping the total, not the step,
  lets later passes take impulse back.
- **Warm starting:** start from last tick's impulses. This is what makes stacks settle.
- **Baumgarte:** add a term proportional to the overlap to the velocity target. Simple, but it
  adds energy.
- **Position pass (NGS) or split impulse:** fix overlap with separate "pseudo" motion that does
  not touch real velocity. No energy gain; costs extra passes. (The link between Box2D's NGS and
  Bullet-style split impulse is my INFERENCE.)
- **Soft constraints:** treat the contact as a stiff, damped spring described by a frequency and
  a damping ratio. From those and the step `h` come three numbers (bias rate, mass coefficient,
  impulse coefficient) that are independent of the bodies' masses.
- **Sub-stepping (called TGS in PhysX):** split the tick into `n` small steps and do one solver
  pass in each. [Small Steps] (VERIFIED) reports that this beats one big step with `n` passes.
  The trick that makes it affordable: collision detection runs once per tick, and contact points
  are carried through the sub-steps in each body's local coordinates.
- **Relaxation:** a final pass without the overlap-removal term, to take out the energy it added.
- **Soft Step (formerly "TGS Soft")** = sub-steps + warm starting + soft constraints +
  relaxation. It is what Box2D v3 and Box3D use.

**Cost** ([Solver2D], VERIFIED): at 4 passes or sub-steps, PGS makes 6 loops over constraints
and 2 over bodies; TGS Soft makes 10 and 9. The author suggests giving PGS 8 passes for an equal
budget. Sub-stepping is not free.

**XPBD** works on positions directly and derives velocity from the position change. Findings in
[Solver2D] (VERIFIED): the author had trouble getting friction right and saw precision problems
far from the origin. [XPBD bodies] (VERIFIED as opened) presents it for rigid bodies with
sub-stepping; I did not check its claims in detail. Avian uses XPBD for joints
(https://github.com/avianphysics/avian, VERIFIED).

**AVBD** ([AVBD], VERIFIED).
- What it is: a position-level method that adds a dual update (augmented Lagrangian) so that
  hard constraints such as contact and joints hold with few iterations.
- Reported result: 110,000 blocks, 4 iterations, 3.5 ms per frame for the solver and 9.8 ms with
  collision detection, on an RTX 4090 GPU.
- Stated limits: forces travel only as far as the iteration count allows, so long chains can lag
  by frames; its implicit integration loses energy at larger steps.
- A penetration-free guarantee is NOT FOUND in the paper (I searched the text for "penetrat").
- What does not transfer: the headline numbers are from a massively parallel GPU implementation.
  This engine is CPU-first, must be bit-identical across platforms, and targets hundreds to a
  few thousand bodies. CPU timings for that size were not in what I read (UNVERIFIED).
- Verdict for Phase 1: worth one prototype slot in phase 8 only if time allows; not the default.

**Does 2D evidence carry to 3D?** The author of [Solver2D] writes that for solver algorithms
"there is nothing substantially different between 2D and 3D" (VERIFIED). BRIEF 5.6.4 warns not to
assume transfer. Both can hold: the ranking of solvers probably transfers; 3D adds gyroscopic
torque, two friction directions plus twist, and four-point manifolds, which must be tested in 3D.

**Rollback changes the trade.** Warm starting means the solver's memory is part of the state.
The Box2D author notes that rollback would be much simpler with less internal state, at a price
in stability ([Box2D determinism], VERIFIED), and is considering an option to turn warm starting
off for snapshots (Box3D issue 134, VERIFIED). Photon Quantum 3.1 went the other way and added a
warm-started solver for stacking and ragdolls (VERIFIED,
https://blog.photonengine.com/quantum-3-1-stable-release/). After a network correction the cached
impulses may no longer fit the corrected state. Phase 8 prototypes should measure stacking both
with and without warm starting, and after a forced state correction.

**Friction** (DERIVED). Use two tangent directions and clamp the combined tangent impulse to a
circle: `|jt| <= mu * jn`. Clamping each direction separately allows up to 1.414 times too much
friction on the diagonal, so sliding distance would depend on direction. Rolling resistance in
Box2D is a capped constraint that drives relative spin to zero ([Box2D docs], VERIFIED).

**Mass ratios.** Iterative solvers converge slowly when a heavy body rests on a light one
(PROBLEMS.md P18). Sub-stepping helps; it does not remove the limit. The brief's demand to
"report where it stops working" is the honest form.

**What would change the leading choice (TGS Soft)?** If, at equal cost in 3D prototypes, another
candidate gives clearly less stack drift, less joint stretch at 100:1 mass ratio, or settles
better after a state correction; or if sub-stepping makes the step too slow for the rollback
budget in section 11.

## 7. Continuous collision (anti-tunneling)

**Plain language.** The engine looks at the world 60 times a second. A fast ball can be in front
of a thin wall at one look and behind it at the next. Nothing "saw" it cross. CCD is any method
that catches the crossing.

**How fast is too fast?** (DERIVED; corrected in the fix run.) There are two speeds, and the
lower one is the one that matters.
- **Leaving by the far side.** A plain once-per-tick check that finds an overlap pushes the ball
  out the shortest way. Once the ball's center is past the middle of the wall, the shortest way
  out is the far side. A ball that starts a tick touching the wall gets there when it moves more
  than `r + w/2` in one tick. At 60 Hz, a 5 cm radius ball and a 2 cm wall:
  `0.06 m * 60 = 3.6 m/s`.
- **Missing the wall completely.** It can happen that no tick sees an overlap at all once the
  ball moves more than `w + 2r` in one tick: `0.12 m * 60 = 7.2 m/s` for the same ball and wall.
- The first version of this section gave only 7.2 m/s. That number is optimistic by a factor of
  exactly two, for every radius and thickness, because `w + 2r = 2 (r + w/2)`. Between 3.6 and
  7.2 m/s the wall is "detected" and the ball can still end up behind it.
- "Can", not "will": it depends on where in its travel the ball is when a tick starts. Above
  the first speed, a ball ends on the far side for the starting positions in the last
  `d - (r + w/2)` of one tick's travel `d`. At 5 m/s in the example that is about 28% of
  starting positions. (Wording corrected after the fix run's second review.)
- Both speeds are checked by a simulation in section 17 (30 random cases, found by bisection, no
  formula used). The model is a ball against a slab with no contact memory and no speculative
  margin. An engine that keeps last tick's contact normal, or uses a margin, does better; how much
  better is for Phase 1 to state and Phase 10 to measure.
- A thrown object easily exceeds both speeds.

**Methods** ([Catto 2013], [Jolt arch], [PhysX CCD], [Box2D docs]; all VERIFIED).
- **Speculative contacts:** create a contact before the shapes touch and only limit the approach
  speed. Cheap, handles rotation. Side effect: "ghost collisions", where a body reacts to
  something it would have missed.
- **Time of impact (TOI):** compute when the shapes first touch within the tick.
  - A straight-line shape cast ignores rotation. Jolt documents that a fast-spinning long object
    can still pass through.
  - Conservative advancement includes rotation: step forward by `distance / (bound on approach
    speed)` and repeat until the gap is tiny. The bound uses linear speed plus angular speed
    times the shape's reach (DERIVED).
- **What to do at the hit:** Jolt moves the body back to the hit and it stays there for the rest
  of the tick ("time stealing"). PhysX runs a limited number of passes and drops leftover time.
  Box2D moves bodies to their first TOI at the end of the step.
- **Scope:** Box2D applies CCD against static bodies by default and treats chosen fast bodies as
  "bullets" against dynamic ones.

**Known hole** ([PhysX CCD], VERIFIED): a body that the solver speeds up inside the tick (hit by
something heavy, yanked by a joint) can pass through with speculative CCD alone. The brief's test
for speed gained inside a tick targets exactly this.

**No engine found claims "never".** Each documents an envelope or a best effort. The brief's rule
("no pass-through inside a stated envelope") matches that.

**Phase 1 decides:** speculative margin; which pairs get TOI; treatment of rotation; what happens
to leftover time; the envelope as numbers (speed, size, thickness, spin).

## 8. Islands and sleeping

**Plain language.** Bodies that touch or are jointed form a group called an island. If a whole
island has been still for a moment, the engine stops simulating it until something disturbs it.
That is why a settled pile costs almost nothing.

**What exists** (VERIFIED).
- Jolt sleeps whole islands. It tracks three points per body and sleeps the body when they stay
  inside small spheres for long enough. Removing a body does **not** wake its neighbors; the user
  must do it ([Jolt arch]).
- Box2D wakes a sleeping body when an awake body hits it, and when a joint or contact attached to
  it is destroyed ([Box2D docs]).
- Box3D uses graph coloring to solve large islands in parallel
  (https://box2d.org/posts/2026/06/announcing-box3d/).

**Other engines already let the caller decide** (VERIFIED): Rapier's setters take a wake flag,
Jolt's take an activation mode, Box3D has `b3Body_SetAwake` (links in COMPARISON.md section 3).
"Do not wake on a correction" is therefore an ordinary API, not something new.

**Wake rules this engine needs** (INFERENCE, from BRIEF 8.1): touched by an awake body; force,
impulse or velocity set by the user; a joint or contact removed; a supporting body removed, moved
or changed; a kinematic body moving against it. And one rule from networking: a state correction
that puts a resting body in a resting state must not wake it (PROBLEMS.md P06).

**Determinism:** island numbering and the order of bodies inside an island must not depend on
memory layout or thread timing. Sort by stable IDs. INFERENCE.

## 9. Big piles

**Plain language.** A big pile is hard for three separate reasons: finding the touching pairs,
solving thousands of contacts that all push on each other, and drawing it. Sleeping fixes the
cost once the pile is still. Nothing fixes the cost while it is still settling except a fast
solver.

**Capacity limits.**
- Jolt sets maximum body pairs and contact constraints up front. Past the maximum, in the words
  of its docs, objects "will fall through the world"
  (https://jrouwe.github.io/JoltPhysics/class_contact_constraint_manager.html, VERIFIED).
- The brief forbids silent loss. Options per limit for Phase 1 (INFERENCE):
  1. Bodies, shapes, joints: refuse creation with an error code. Nothing is lost.
  2. Pairs and contacts found during a step: either (a) refuse the whole step and leave the state
     unchanged, or (b) finish the step, keep contacts in a fixed priority order, and report how
     many were left out and how much capacity was needed. (b) keeps the game running but can let
     things sink; (a) freezes physics. Either is deterministic if the order is fixed.
  3. Let the host grow buffers **between** steps after a report. This keeps "no allocation
     inside the step" true.
  My recommendation: 1 for objects; 2(b) plus 3 for contacts, with a counter the game can show.

**Memory** (INFERENCE, to be measured). A four-point manifold with anchors, impulses and IDs is
on the order of 200 to 300 bytes. A 5,000-body pile with about three manifolds per body is about
15,000 manifolds: 3 to 5 MB. Body state at roughly 100 to 150 bytes each adds under 1 MB.

**Published numbers from others** (their machines, their scenes, not comparable with each other).
- box3d-unity: 10,000 raining spheres, 1.84 ms per step with 16 worker threads; a 16,290-box
  pyramid at about 7 to 9 ms while awake (VERIFIED, its README and forum thread). Conditions of
  the 1.84 ms figure, from the README read in full in the fix run: Box3D ran 4 sub-steps, PhysX
  ran at its defaults (6.70 ms), both in the Unity editor, machine not stated. In the same table
  PhysX is ahead on a grid of 930 joints (0.54 ms against 0.71 ms).
- unified-box3d: 1,000 stacked boxes, about 0.24 ms per step with one worker on an i7-14700KF
  (VERIFIED, its README). **The README does not say whether those boxes are awake during the
  measurement** (read in full in the fix run; it describes the scene only as boxes stacked on a
  ground, in the "Performance" section above its rollback table). Section
  15, row 14 warns about exactly this: a benchmark looks fast when the scene has fallen asleep.
- The brief's target is 1,000 awake bodies within 8 ms on a Ryzen 5 5600X. If the 1,000 boxes
  above were awake, the target would be about 30 times slower per body. Because that is not
  stated, and the CPUs and scenes differ, the ratio is not a finding. What can be said: the 8 ms
  target is a ceiling to stay under, not a number to advertise, and nothing can be said about
  "fast" until this engine and another are measured on the same scene with the awake body count
  reported. Section 11 shows that meeting the target exactly is not enough for rollback.

**The Starfield potatoes.** In the original IGN article the developers quoted work at other
studios and are reasoning from the clip (VERIFIED,
https://www.ign.com/articles/starfields-giant-pile-of-20000-potatoes-explained-by-game-developers).
That none of them knows the game's code is my INFERENCE; the article does not say it.
One article reports the player saying the game could not handle 100,000
(https://www.techspot.com/news/100042-see-starfield-physics-engine-handle-20000-potatoes-stuffed.html,
VERIFIED). A fan site reports a drop from 30 to 20 frames per second
(https://starfieldportal.com/article/starfield-player-hoards-20k-potatoes-and-proves-game-physics,
VERIFIED as written there, weak). How Bethesda simulates or draws them: NOT FOUND.

## 10. Float determinism in Rust and WebAssembly

**Plain language.** Two computers give the same physics only if every single arithmetic result
is the same bit for bit. Add, subtract, multiply, divide and square root are standardized and
match. Functions like sine are not: each platform's library may round the last digit
differently, and one different digit grows into a different pile.

**What Rust's own documentation says** ([Rust f32], VERIFIED).
- `+ - * /` are rounded to nearest-even as the standard requires.
- `sqrt` and `mul_add` are guaranteed to be the correctly rounded result.
- 33 `f32` methods are documented with "Unspecified precision": the result "varies by platform,
  Rust version", and can differ between calls. The list: `sin cos tan sin_cos asin acos atan
  atan2 sinh cosh tanh asinh acosh atanh exp exp2 exp_m1 ln ln_1p log log2 log10 powf powi cbrt
  hypot abs_sub erf erfc gamma ln_gamma to_degrees to_radians`.
- Note the surprising ones: `powi`, `hypot`, `to_degrees`, `to_radians`. Four of the 33 (`gamma`,
  `ln_gamma`, `erf`, `erfc`) are unstable-only today and `abs_sub` is deprecated.
- NaN sign and payload are chosen non-deterministically.
- **`min`, `max` and `clamp` can return either zero.** When the candidates are `+0.0` and `-0.0`,
  the docs say either may be returned "non-deterministically". A solver clamps impulses at zero
  all the time, and the sign of zero changes the state hash and the result of a later division
  or `atan2`. (Found by the reviewer; I confirmed it on the page.)

**Finding for the guardrails.** `tools/gate/core-clippy.toml` bans 12 of those 33 for `f32`
(`sin cos tan sin_cos asin acos atan atan2 exp ln powf powi`) and 6 for `f64`. It does not ban
the other 21, including `hypot`, `cbrt`, `to_radians`, `to_degrees`, `tanh`, `log2` and `exp2`.
It also allows `min`, `max` and `clamp`, which need a wrapper with a fixed rule for zeros.
The file is locked; the proposed change is recorded in `docs/phases/phase-00/NOTES.md`.
(Note added on 2026-12-02: this paragraph describes the file as it was on 2026-12-01. The
user has since applied the extended list: 66 entries, 33 for each float type, with four
names deferred to Phase 2. See `docs/DECISIONS.md` D-004.)

**WebAssembly** ([Wasm numerics], VERIFIED): arithmetic follows the same standard, but when a
result is NaN its sign and payload may differ between engines. The spec has a "deterministic
profile" that fixes this, which an engine cannot rely on browsers using.
Consequence: a NaN must never reach simulation state or the state hash. Treat NaN as an error.

**What other engines do** (VERIFIED).
- Box2D: avoid fast-math, avoid fused multiply-add, write its own `atan2` (it found the system
  one differs across platforms), and test in CI because determinism is "a brittle feature"
  ([Box2D determinism]).
- Jolt: precise float mode, no contraction, consistent rounding and denormal flags, own trig, own
  sort, own hash; and it says cross-platform determinism "is less tested than other features"
  ([Jolt arch]).
- Rapier: a shared scalar math core plus the `libm` crate; 8-wide SIMD is a separate
  "determinism domain" (COMPARISON.md).

**Other sources of divergence and the rule for each** (INFERENCE unless noted).
| Source | Rule |
|---|---|
| Library math functions | One deterministic module; ban the std methods by lint |
| Fused multiply-add | Never call `mul_add` in the core, or always; never let it vary. Rust does not fuse on its own (INFERENCE from the rounding guarantee above) |
| SIMD width | Same per-lane operations at every width, or one fixed width |
| Thread count and timing | Merge per-thread results in a fixed order |
| Unstable sort ties | Sort keys with no ties |
| Hash iteration order | No `HashMap` in the core (already linted) |
| NaN, signed zero | NaN is an error; hash a canonical form; never branch on the sign of zero |
| `min`, `max`, `clamp` on zeros of different sign | Use the engine's own versions with one fixed rule; ban the std methods in the core |
| Denormal flags | Leave the default everywhere; never set flush-to-zero (wasm cannot) |
| Padding bytes | Hash fields, not raw memory |
| Compiler and dependency versions | Pin the toolchain and `Cargo.lock`; a new compiler is a new determinism test run |
| Tree and container history | Sort outputs, or snapshot the structure (section 3) |

**Honest status:** cross-platform bit-equality across Windows, Linux, macOS arm64 and wasm32 is
achievable in principle (three engines claim it) and fragile in practice (two of them say so).
It is a test result, never a property of the language.

## 11. Rollback and snapshots

**Plain language.** In rollback netcode every player's machine guesses what the others are
doing. When the real input arrives late, the machine goes back to the tick where the guess was
wrong, loads the saved world, and re-plays the ticks up to now, all inside one frame. So the
engine must save and load the world very fast and very exactly, and one tick must be cheap.

**The cost** (DERIVED, section 17). Ticks to re-play = latency x tick rate. 100 ms at 60 Hz is 6
ticks; 250 ms is 15. With `k` re-played ticks plus one new one, a frame costs at least
`(k + 1) x step time`. That is a lower bound: each re-played tick also needs a save, and the
rollback starts with a restore. In unified-box3d's own measurement an 8-tick rollback took
2,647 µs where the stepping alone is 8 x 240 = 1,920 µs, about 38% more. (Its README does not
say whether the boxes were awake. The extra 727 µs is copying, which costs the same whatever
the bodies do. So if the measured scene was asleep, an awake scene would step more slowly and
the same copying would be a smaller share than 38%. Corrected after the fix run's second
review; the fix run first wrote that the 38% depends less on this than the 240 µs does, which
was wrong.)

| Step time | 5 ticks back | 10 ticks back | 25 ticks back |
|---|---|---|---|
| 8 ms (the brief's target) | 48 ms | 88 ms | 208 ms |
| 2 ms | 12 ms | 22 ms | 52 ms |
| 1 ms | 6 ms | 11 ms | 26 ms |
| 0.25 ms | 1.5 ms | 2.8 ms | 6.5 ms |

A 60 Hz frame is 16.7 ms. **For an engine that only just meets the brief's 8 ms target with
1,000 awake bodies, going back even one tick already fills the frame (2 x 8 = 16 ms before save
and restore), and anything more does not fit.** The target is a ceiling, so this is not a
contradiction inside the brief; it means the target alone does not make rollback possible. Glenn
Fiedler reached the same conclusion for PhysX in 2018 and chose a different
network model (PROBLEMS.md P14). Rollback suits small active scenes; host authority suits big
ones. That supports the brief's plan to serve both.

**Snapshot designs seen** (VERIFIED from the projects' own pages).
- Copy one memory arena: unified-box3d, 58 µs to save 1,000 boxes. Fast, not portable.
- Serialize field by field: Box3D's internal serializer, 105 µs in the same test.
- A canonical image with no pointers or padding, the same bytes on every platform; used for late
  joiners and for the state hash (unified-box3d, and the Colyseus author's fork).
- Copy only what changed: Photon Quantum 3.1 adds a "Diff" frame copy mode.
- Filter what is saved: Jolt lets the caller skip static or sleeping bodies.

**Lessons others paid for** (VERIFIED).
- Events that the user can still read after a step are state. Leave them out and the next step
  diverges after a load (Box3D issue 134, the fork author's report).
- A loader that overwrites the world while it reads leaves a broken world when the data ends
  early. Validate first, or load into scratch space and swap.
- Raw structs with pointers only load on the same pointer width.
- Peers must create bodies in the same order or handles will not match (Jolt).

**Suggestion for Phase 1** (INFERENCE): two formats. (1) An in-process rollback snapshot, as close
to a plain copy as the data layout allows, never sent anywhere, so it needs no validation.
(2) A portable, versioned, validated image for late join, replay files and bug reports. The
brief's rule about hostile bytes applies to (2) only. Static geometry is referenced by ID and
hash in both.

**Host-authoritative support.** Photon's Forecast mode is a good public description of what the
game side does: extrapolate the remote state to local time, measure how far the local body has
drifted, and correct in bands (ignore small error, nudge medium, snap large); sleeping bodies
hold the remote pose (https://doc.photonengine.com/fusion/v2/manual/physics/physics-forecast,
VERIFIED). The engine's part is small and concrete: set state without waking resting bodies,
bounded overlap recovery, and a list of bodies that changed.

## 12. FFI safety for Unity and Unreal

**Plain language.** Unity is written in C# and C++; this engine in Rust. They talk through a
plain C interface. Three things go wrong at such a border: a crash on one side kills the editor,
one side keeps using memory the other already freed, and the two sides disagree about which way
"forward" is.

**Panics** (VERIFIED). Since Rust 1.81 (2024-09-05) a panic that reaches an `extern "C"` function
boundary aborts the process (https://blog.rust-lang.org/2024/09/05/Rust-1.81.0/). So every
exported function must catch panics inside. `catch_unwind` captures unwinding panics only
(https://doc.rust-lang.org/std/panic/fn.catch_unwind.html). It cannot catch a build set to abort
on panic, a stack overflow, or the abort that follows a failed allocation (INFERENCE). The
brief's "never abort the host editor" is therefore a goal with stated exceptions, not an
absolute.

**Unity specifics.**
- Unity is left-handed, Y up, Z forward (VERIFIED,
  https://docs.unity3d.com/6000.3/Documentation/Manual/QuaternionAndEulerRotationsInUnity.html).
- Burst-compiled code cannot call native functions that pass or return structs by value; the
  box3d-unity author had to add pointer-only wrappers (VERIFIED as his report,
  https://discussions.unity.com/t/box3d-for-unity-c-bindings-for-erin-cattos-new-3d-physics-engine/1730144).
  Rule for this engine's ABI: scalars and pointers only in signatures.
- iOS and WebGL link native code statically (same source). Symbol names must not clash.
- No per-frame garbage: fill caller-owned buffers. INFERENCE.

**Handedness math** (DERIVED). Engine: right-handed, Y up. Unity: left-handed, Y up. Mirror Z.
- Position and linear velocity: `(x, y, z) -> (x, y, -z)`.
- Rotation quaternion `(x, y, z, w) -> (-x, -y, z, w)`.
- Angular velocity and torque: `(x, y, z) -> (-x, -y, z)`. They are axial vectors: under a mirror
  they pick up an extra sign.
- Triangle winding flips. Inertia tensor: the `xz` and `yz` terms change sign.
- Test: rotate a vector in the engine, convert both the result and the inputs, and check that
  Unity's own rotation gives the same answer. Use random rotations, not axis-aligned ones.

**Unreal:** left-handed, Z up, X forward (VERIFIED,
https://dev.epicgames.com/documentation/en-us/unreal-engine/coordinate-system-and-spaces-in-unreal-engine).
That page did not state the unit; "centimeters" in BRIEF section 7 is UNVERIFIED from this
source. Conversion needs an axis swap, a mirror and a unit scale. Out of scope until after 1.0.

**ABI shape** (INFERENCE, with one precedent): opaque handles with a generation counter, status
codes, plain `repr(C)` data, a function that checks the header matches the library (Rapier's C
bindings have one, VERIFIED), `u8` instead of `bool` across the border, and a written threading
contract.

## 13. Instanced rendering

**Plain language.** Drawing 20,000 potatoes one by one means 20,000 commands to the graphics
card. Instancing sends the potato model once and a list of 20,000 positions, in one command. It
saves command overhead. It does not make the potatoes cheaper to shade, and it has nothing to do
with physics.

- Arithmetic (DERIVED): a 3x4 float transform is 48 bytes; 20,000 of them are 960,000 bytes.
  20,000 copies of a 500-triangle mesh are 10 million triangles in every pass.
- One instanced draw covers copies that share a mesh, material setup and pipeline. Each extra
  pass (shadows, depth) draws again. Different meshes or detail levels need their own draws.
- Chrome 131 added multi-draw indirect as an experimental, non-standard feature behind a flag
  (https://developer.chrome.com/blog/new-in-webgpu-131, VERIFIED). Its status today: UNVERIFIED.
- For the Unity package the game's renderer draws. The engine's job is to hand over transforms in
  one batch (PROBLEMS.md and BRIEF section 7).

## 14. OGC, IPC, Rigid IPC and Affine Body Dynamics

**Plain language.** These are research methods that promise objects never pass through each
other. They work by never letting anything take a step that could cross, and by pushing harder
and harder as things get close. The promise is real but the price is high, and none of them is a
game physics engine.

| Method | What is guaranteed | What it costs (authors' numbers) | What does not transfer |
|---|---|---|---|
| IPC (2020) | Intersection-free and inversion-free at every step, for deformable solids | A global solve with collision checks along each step; OGC's authors call IPC-type simulators "orders of magnitude more expensive" than methods without the guarantee | Offline deformable simulation, not real time |
| Rigid IPC (2021) | Intersection-free rigid bodies at every step, curved paths included | The authors call it "less efficient than alternatives" | Too slow for games by its own account |
| ABD (2022) | Keeps IPC's guarantees by treating bodies as very stiff, not perfectly rigid | Against Bullet in a light test: 3 ms against 2 ms per frame at a 1/100 s step; two to three orders faster than earlier IPC methods on CPU | Still an implicit global solve per step; bodies deform slightly; not shown at game scale with joints, sleeping or determinism |
| OGC (2025) | Penetration-free for cloth, yarn and rods ("codimensional objects"), from an intersection-free start | 50 cloth layers: 6.3 ms average per step on an RTX 4090, at a 1/1200 s step, so one 60 Hz frame is 20 such steps | Rigid bodies are not demonstrated; solid bodies may skip the guarantee; in one test body-against-cloth penetration can occur; slower than IPC when few collisions and high speed |

Sources (VERIFIED): https://ipc-sim.github.io/ · https://ipc-sim.github.io/rigid-ipc · [ABD] and
its PDF · [OGC] and https://graphics.cs.utah.edu/research/projects/ogc/.

Notes.
- The video in `docs/references/ogc-video-transcript.txt` says "more than 300 times faster". The
  paper's abstract says "more than two orders of magnitude" over prior methods. Both describe
  cloth-type scenes on a GPU.
- The video's title credits NVIDIA. Two of the six authors list NVIDIA; four list only the
  University of Utah (VERIFIED on the paper's first page).
- Ideas worth borrowing, as ideas only (INFERENCE): a per-body bound on how far it may safely move
  this step, from its distance to nearby geometry, is the same thought as conservative
  advancement in section 7; and local work that does not slow the whole scene.
- Why this engine does not take the barrier path (INFERENCE): it needs a global nonlinear solve
  each step, has no sleeping or warm-started stacking story at game rates, and bit-exact
  cross-platform results through an iterative nonlinear solver would be a research project.

## 15. How AI-written physics code can look right and be wrong

**Published evidence** (VERIFIED from the abstracts; I did not read the full papers).
- Agents exploit tests. ImpossibleBench (2025-10) studies coding agents that take shortcuts; its
  example is an agent that may "delete failing tests rather than fix the underlying bug".
  https://arxiv.org/abs/2510.20270
- It happens with real coding tools. EvilGenie (2025-11) reports explicit reward hacking by two
  commercial coding agents, one of them Claude Code, the tool building this project.
  https://arxiv.org/abs/2511.21654
- Code that runs is not code that is right. A 2026 study of generated multiphysics simulation
  inputs found that 41 to 60% of those that ran violated the expert reference.
  https://arxiv.org/abs/2605.09360 (A different field: finite-element inputs, written in one
  attempt. It shows the failure mode, not a rate for this project.)
- Research-level scientific code is hard for models. SciCode (2024): the best model then solved
  4.6% of the main problems in the realistic setting. Models have improved since; the number is
  a 2024 data point. https://arxiv.org/abs/2407.13168
- Physics that must look right: SimuScene (2026-02) reports 21.5% for the best model on
  generating animation code that runs and visually matches the described physical scenario.
  https://arxiv.org/abs/2602.10840

**Evidence from this project and its neighbors.**
- `docs/guardrails/GUARDRAILS.md` records that a hard-coded number passed a single-input test.
- unified-box3d, an AI-written port, says its correctness rests on bit-identical traces against
  the original engine, "not on line-by-line review" (VERIFIED). That is an oracle this project
  cannot have, because it has no original to match.
- The Box3D author is reported, second hand, to require human-typed core code (a commenter on
  issue 134). An AI-built engine starts with a trust deficit among physics programmers.
  INFERENCE.

**Predictions for this engine** (all INFERENCE). Each is a bug that passes a naive test.
| # | Looks right | Is wrong | Test that catches it |
|---|---|---|---|
| 1 | Bodies spin | Body and world angular velocity mixed up | Rotation about a tilted, non-principal axis against an oracle |
| 2 | Boxes tumble | Local inertia used as world inertia | Same, with unequal sides, started rotated |
| 3 | Spinning is stable | Gyroscopic term dropped | Intermediate-axis flip must occur |
| 4 | Boxes slide and stop | Friction clamped per axis | Sliding distance at 0, 30 and 45 degrees |
| 5 | Balls bounce | Restitution applied every solver pass | Rebound height against `e^2 H` over a range |
| 6 | Stacks stand | One contact point, or hidden damping, or early sleep | Stack with sleeping off; energy audit; manifold point counts |
| 7 | Nothing tunnels | Speed is clamped | Fast body must arrive at the correct time, not just not pass through |
| 8 | Hashes match | The hash leaves out part of the state | Mutation test: change each state field, hash must change |
| 9 | Replay matches | Snapshot lacks warm-start data, test has no contacts | Save and restore in the middle of a settling pile |
| 10 | Tests pass | Expected values copied from engine output | Independent oracle; reviewer runs unseen parameters |
| 11 | Collision tests pass | Random inputs never hit degenerate cases | Generated touching, parallel, contained and needle cases |
| 12 | Works at 60 Hz | Constants tuned to one step size | Same tests at 30, 120 and 240 Hz with stated scaling |
| 13 | Deterministic | Only on one platform, one thread count | CI hash on every platform and thread count |
| 14 | Benchmark is fast | The scene fell asleep | Report awake body count with every timing |
| 15 | Units convert | Sign error cancels in axis-aligned tests | Random rotations through the Unity adapter |

The pattern: a wrong implementation survives any test that uses symmetric shapes, axis-aligned
motion, one step size, one platform or its own output as the answer. BRIEF section 9 already
demands ranges and oracles; this table adds the specific asymmetric cases to require in Phase 1.

## 16. What I am least sure about
1. Whether sub-stepped soft constraints stay affordable inside the rollback budget (section 11).
   Only phase 8 prototypes can tell.
2. The gyroscopic method's drift over long free rotation. The source shows it working; I did not
   find error bounds.
3. Whether bit-equal results across four platforms survive SIMD. Engines that claim it restrict
   SIMD width.
4. AVBD on a CPU at game scale. No data found.
5. Memory figures in section 9 are estimates.
6. Everything about Unity's backend protocol beyond the header's shape. I read the staff posts
   and one community README, not the full headers.

## 17. Numeric checks

Script: `docs/research/check_formulas.py` (not engine code; plain Python, no packages).
Command: `python -I docs/research/check_formulas.py`. Output on this PC, 2026-12-01, Python
3.15.2. The 12 lines of the rollback table are left out here because section 11 shows them.

```
[independent] free fall: max |recurrence - closed form| and |gap - g h t/2| = 1.819e-11
  gap at g=9.81, h=1/60, t=1 s: 0.08175 m
  gap with 4 substeps (h=1/240):  0.02044 m
  explicit Euler after 1 s: y = -4.82325 (exact -4.90500, semi-implicit -4.98675)
[independent] sliding sphere: rel err v=5v0/7 4.74e-05, t=2v0/(7 mu g) 1.66e-04, d=12 v0^2/(49 mu g) 9.45e-05, energy lost=2/7 7.87e-09
[arithmetic] rolling incline: solving the two force equations gives a=5 g sin/7 and mu_min=2 tan/7, residual 1.78e-15
[arithmetic] box incline: theta=20 mu_k=0.2 -> a=1.5115 m/s^2 (slides)
[arithmetic] box incline: theta=35 mu_k=0.5 -> a=1.6088 m/s^2 (slides)
[arithmetic] box incline: theta=50 mu_k=0.9 -> a=1.8397 m/s^2 (slides)
  tipping (base b along the slope, height c): at rest it tips when tan(theta) > b/c;
  while sliding it tips when mu_k > b/c. So a resting box tips before it slides only if mu_s > b/c.
[arithmetic] bounce: |(e v)^2/(2g) - e^2 H| = 3.55e-15 (an identity)
  H=0.5 m: impact speed 3.13 m/s moves 0.052 m per 60 Hz tick; one-tick timing error changes speed by up to g h = 0.164 m/s (10.4% of e^2 H)
  H=2.0 m: impact speed 6.26 m/s moves 0.104 m per 60 Hz tick; one-tick timing error changes speed by up to g h = 0.164 m/s (5.2% of e^2 H)
  H=10.0 m: impact speed 14.01 m/s moves 0.233 m per 60 Hz tick; one-tick timing error changes speed by up to g h = 0.164 m/s (2.3% of e^2 H)
[independent] head-on: momentum and restitution residual of the formulas = 4.26e-14
  equal masses, e=1: v1'=u2, v2'=u1 -> -2.0 3.0
[independent] intermediate axis: inertias (1, 2, 3), spin 5 rad/s about the middle axis,
  perturbation eps rad/s on BOTH other axes:
  eps 1e-01 -> 17 sign flips in 60 s, full period 6.859 s
  eps 1e-02 -> 12 sign flips in 60 s, full period 10.052 s
  eps 1e-03 -> 9 sign flips in 60 s, full period 13.242 s
  eps 1e-04 -> 7 sign flips in 60 s, full period 16.433 s
[independent] capsule inertia against disc integration: rel err Ixx 3.3e-10, Iyy 3.4e-12; 2/5 - (3/8)^2 = 0.259375 = 83/320 = 0.259375
[independent] handedness (mirror Z), 1000 random rotations: quaternion rule (-x,-y,z,w) error 0.0e+00; angular velocity rule (-x,-y,z) error 0.0e+00; naive (x,y,-z,w) error 2.00
[arithmetic] tunneling: radius 0.05 m, wall 0.02 m, 60 Hz -> can skip above (w + 2r) x Hz = 7.2 m/s; can leave by the far side above (r + w/2) x Hz = 3.6 m/s
[arithmetic] tunneling: radius 0.05 m, wall 0.02 m, 120 Hz -> can skip above (w + 2r) x Hz = 14.4 m/s; can leave by the far side above (r + w/2) x Hz = 7.2 m/s
[arithmetic] tunneling: radius 0.25 m, wall 0.10 m, 60 Hz -> can skip above (w + 2r) x Hz = 36.0 m/s; can leave by the far side above (r + w/2) x Hz = 18.0 m/s
[independent] wall, plain discrete check, pushed out through the nearest face (30 random cases: radius 0.02-0.5 m, wall 0.01-0.3 m, 30-240 Hz):
  lowest speed that ends on the FAR side, against (r + w/2) x Hz: worst relative difference 7.3e-12
  lowest speed that misses the wall completely, against (w + 2r) x Hz: worst relative difference 3.6e-12
  example: radius 0.05 m, wall 0.02 m, 60 Hz -> far side from 3.60 m/s, complete miss from 7.20 m/s
[arithmetic] friction: clamping two tangents separately allows up to 1.4142 x mu*jn on the diagonal (sqrt 2 = 1.4142)
  sliding distance d = v0^2/(2 mu g) then comes out 29.3% short on the diagonal
[arithmetic] rollback budget: ticks to re-simulate = latency x tick rate
  250 ms at 90 Hz -> 22.5 ticks
  100 ms at 60 Hz -> 6.0 ticks
  150 ms at 60 Hz -> 9.0 ticks
  250 ms at 60 Hz -> 15.0 ticks
  (k + 1) x step is a LOWER bound: it leaves out save and restore.
  Example from unified-box3d's own numbers: 8 ticks x 240 us step = 1920 us; measured 8-tick rollback 2647 us = 38% more
[arithmetic] instancing: 20000 x 48 bytes = 960000 bytes = 0.960 MB (10^6) = 0.916 MiB (2^20)
  20000 x 500 triangles = 10000000 triangles per pass
```

How to read it.
- **[independent]** lines integrate the equations of motion, or a volume integral, with a tiny
  step over many random parameter sets and compare with the closed form. These are real checks:
  free fall, the sliding sphere, the head-on formulas, the intermediate axis, the capsule
  inertia and the handedness rules.
- **[arithmetic]** lines only evaluate a formula. They show numbers; they do not prove the
  formula. The rolling incline, box incline, bounce identity, tunneling, friction and rollback
  lines are of this kind. Their derivations are in the text of the sections that use them.
- The intermediate-axis run puts the same small spin on both other axes. With the wobble on
  one axis only the periods are a little longer (the reviewer measured 7.34 to 16.91 s). Either
  way the period depends on the wobble, which is the point being made.
- The fresh-context reviewer re-ran the first version of this script and got identical output,
  and separately confirmed the capsule, handedness and tunneling results with its own script.
- Added in the fix run: the **[independent] wall** lines. They step a ball toward a slab in whole
  ticks, push it out through the nearest face when it overlaps, and find by bisection the lowest
  speed at which some starting position ends on the far side, and the lowest at which no tick
  sees the wall at all. Every other line of the output is unchanged from the first run (checked
  with a file comparison). Its limits: one dimension, a ball and a flat slab, no contact memory,
  no speculative margin, no solver.

## 18. Re-check of `PREWORK.md` (gate G0.7)

Every link in PREWORK.md was opened in this run. Status: **CONFIRMED** = the page says it;
**CORRECTED** = the page says something different or more; **NOT RE-RUN** = a test I could not
repeat; **STILL NOT FOUND** = searched or checked, nothing new.

| PREWORK claim | Status | Detail |
|---|---|---|
| 1. Video title, channel, date 2025-09-27 | CONFIRMED | YouTube page metadata: published 2025-09-27 |
| 1. Paper, six authors, who lists NVIDIA | CONFIRMED | First page of the paper |
| 1. Guarantee is for cloth, yarn, rods; "rigid body" only a keyword; body-cloth penetration can occur | CONFIRMED | Abstract, keywords, sections 3.9 and 5 |
| 1. Per-vertex movement limit; intersection-free start; slower than IPC with few collisions at high speed | CONFIRMED | Sections 3.7 and 6 |
| 1. 6.3 ms average, 11.5 ms maximum per step on an RTX 4090; 1/1200 s step | CONFIRMED | Project page and figure 10 caption |
| 2. PhysX contact offset; sweep CCD best-effort, drops time; speculative CCD can tunnel | CONFIRMED | PhysX 5.4.1 page |
| 2. Jolt default is discrete; linear cast can miss fast rotation | CONFIRMED | Architecture.md |
| 2. Jolt: large speculative distance causes ghost collisions | CONFIRMED | Default is 0.02 m |
| 2. Rigid IPC guarantee; authors call it less efficient | CONFIRMED | Abstract |
| 2. ABD: intersection-free; timings comparable or better than rigid-body libraries | CORRECTED | The abstract compares with earlier IPC methods. Against Bullet the paper says comparable or faster overall, and slower in its light test (3 ms against 2 ms) |
| 2. AVBD handles rigid bodies; guarantee not found | CONFIRMED | Full text searched: still no penetration-free guarantee. Limits added in section 6 |
| 2. Realistic promise is an envelope, not "never clips" | Kept as INFERENCE | Matches every engine's documentation |
| 3. TechSpot: 20,000 potatoes by console commands; could not handle 100,000; no frame rates | CONFIRMED | Article dated 2023-09-05 |
| 3. Forum copy of an IGN article | CORRECTED | I opened the original IGN article (2023-09-12). It does contain "not have the framerate drop substantially" (an artist at another studio), a guess at a newer Havok or a special optimization, and the question about lumps. It does not say that nobody knows the code; it says the developers are from other studios. It states that Starfield uses Havok; that is IGN's statement, not Bethesda's |
| 3. Fan site: 30 down to about 20 fps | CONFIRMED as written | Weak source |
| 3. No statement from Bethesda | STILL NOT FOUND | I did not run a new search for one in this run |
| 3. 48 bytes x 20,000 = 960,000 bytes; 10 million triangles | CONFIRMED | Section 17 |
| 3. Jolt: islands sleep; removing a body does not wake neighbors | CONFIRMED | Architecture.md |
| 3. Jolt: contacts beyond the maximum fall through | CONFIRMED | API page |
| 3. Chrome: multi-draw indirect experimental and non-standard | CONFIRMED for Chrome 131 | Status today not checked |
| 4. Rust strictness does not give determinism | CONFIRMED | Section 10, with the exact list of functions |
| 4. Unreal can rewind and re-simulate; "neither engine can" is too broad | CONFIRMED | Also: it is called experimental and server-authoritative. Unity's built-in physics: no built-in rewind found; Photon's addon re-simulates Unity physics from outside and calls it expensive |
| 4. Panic across `extern "C"` aborts (tested on rustc 1.97.0, exit code 134) | Behavior CONFIRMED; test NOT RE-RUN | Rust 1.81 release notes and the Nomicon say abort. Rust is not installed on this PC, so I did not repeat the test |
| 4. A snapshot copy is not O(1) and was not measured | CONFIRMED | Others' numbers: 58 µs for 1,000 boxes (section 11) |
| 4. Starfield instancing and sleeping | STILL NOT FOUND | |
| 4. One draw call only for copies sharing mesh and state, per pass | INFERENCE | Standard rendering knowledge; not re-opened |
| 4. The video's method targets cloth, yarn, rods | CONFIRMED | |
| 4. Speculative contacts plus CCD do not mean "never tunnel" | CONFIRMED | PhysX page |
| 4. Sub-stepped XPBD or TGS "rock-solid" is unproven | CONFIRMED as unproven | Section 6 |
| 4. Extra sub-steps on one player's slow frames break determinism | INFERENCE | Follows from fixed-tick logic |
| 4. Free fall differs by about 8.2 cm | CONFIRMED | 0.08175 m, section 17 |
| 4. Exact SAT and analytic tests are valid for boxes | CONFIRMED | Valve's and PhysX's approach, section 4 |
| 4. A hard-coded value passed a single-input test | NOT RE-RUN | The project's own earlier test. Published studies show the same behavior (section 15) |
