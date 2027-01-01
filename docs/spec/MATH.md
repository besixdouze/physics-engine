# Math and algorithms

Phase 1, written 2026-12-02 as a proposal, before there was any code. **What is built** (2026-12-29): sections 2
to 4 (Phase 3), 5 (Phases 4 and 6), 6 for two convex shapes, 10.1 without moving kinematic bodies, and of 14
the ray, the overlap and the cast of one shape at another (Phases 4 and 6). These sections were brought up to
the code by the runs that built it. All others are still a plan.

Labels, as in `docs/research/RESEARCH.md`: **VERIFIED** = a source I opened says it (the
source is named; most were opened in Phase 0 and are cited through RESEARCH.md by short
name). **DERIVED** = worked out here; the check script `docs/spec/check_spec_math.py` tests
it and the section letter is given. **INFERENCE** = textbook knowledge or my conclusion, not
re-opened. **UNVERIFIED** = from memory, not opened. **[PROPOSED]** = a choice you have not
approved yet.

Path A (own engine) was decided on 2026-12-08 (D-031). Section 17 says what in this file would have been
unused under Path B.

The check script is not engine code. Its `[model]` lines run small Python versions of the
rules below in double precision. They show what a rule does. They are not results of an
engine.

## 1. Conventions, units and named tolerances

- Right-handed axes, Y up. Metres, kilograms, seconds, radians (BRIEF section 7).
- `f32` everywhere in simulation state [PROPOSED; `ARCHITECTURE.md` 4.2 gives the limits].
- Vectors are columns. `R(q)` is the rotation matrix of quaternion `q`.
- A body's pose is the position `x` of its **centre of mass** and the rotation `q` from body
  axes to world axes: a body point `p_b` is at `x + R(q) p_b`.
- `h_tick` is one tick. `h = h_tick / n_sub` is one substep. `g = 9.81 m/s^2` by default.

All tolerances are named constants in one place in the code. Starting values [PROPOSED]:

| Name | Value | Used for | Where from |
|---|---|---|---|
| `LINEAR_SLOP` | 2 mm | overlap a resting contact keeps | own choice; see 8.3 for why not 5 mm |
| `SPECULATIVE_MARGIN` | 20 mm | contacts are made when closer than this | Jolt's default is 0.02 m (VERIFIED, `PhysicsSettings.h`) |
| `AABB_MARGIN` | 0.1 m | enlarged boxes in the broad-phase | own choice; Box2D's value was not found |
| `PUSH_OUT_SPEED` | 3 m/s | fastest overlap removal | Box2D v3 `contactSpeed` (VERIFIED, `types.c`) |
| `CONTACT_HERTZ` | 30 Hz | contact softness | Box2D v3 (VERIFIED); likely to rise, see 8.3 |
| `CONTACT_DAMPING_RATIO` | 10 | contact softness | Box2D v3 (VERIFIED) |
| `RESTITUTION_SPEED` | 1 m/s | slower impacts do not bounce | Box2D v3 `restitutionThreshold` (VERIFIED) |
| `STATIC_FRICTION_SPEED` | 0.01 m/s | below it a contact uses static friction | own choice |
| `SLEEP_SPEED` | 0.05 m/s | sleep test | Box2D v3 body default (VERIFIED) |
| `SLEEP_TIME` | 0.5 s | time below `SLEEP_SPEED` before sleep | own choice; Box2D's value was not found |
| `GJK_MAX_ITER` | 32 | iteration limit | own choice |
| `GJK_REL_EPS` | 1e-12 | the proof that ends GJK (6.3): the same for its first search, in `f64`, and its second, with twice the digits | own choice; 1e-6 until D-058, when the sums became `f64` |
| `EPA_MAX_ITER` | 96 | rounds of the expanding polytope (6.8) | own choice (D-058) |
| `FACE_LEAN` | 1 degree | a normal that leans less from a face's normal gets the points of that face (6.5) | [PROPOSED] (D-058); to be settled in Phase 8 |
| `TOI_MAX_ITER` | 20 | conservative advancement | own choice; check script J |
| `CAST_LEFT` | 1e-5 of the motion | how near a touch must be to prove a hit of a query cast (14) | own choice (D-058) |
| `TOI_TARGET_GAP` | 5 mm | where a swept body is stopped; not for query casts | own choice |
| `TOI_ALLOWED_OVERLAP` | 15 mm | overlap the sweep leaves to the contact rows of a pair already in contact (10.2) | own choice (fix run): above `LINEAR_SLOP` plus the rest depths of 8.3, so a loaded resting body is not stopped; below the envelope's 20 mm |
| `PARALLEL_EPS` | 1e-12 (sine squared) | "these two edges are parallel" | own choice; with the 1e-6 of before D-057 the depth of two long boxes was wrong by up to 3 mm (6.4) |
| `MESH_FLAT` | 1e-5 of the length, and 2^-22 of the largest coordinate | two triangles of a mesh are one plane (7.1) | D-065, decided in D-066: what rounding does to a corner; it takes the place of `MESH_EDGE_ANGLE`, 5 degrees |
| `MESH_CONE` | 1e-4 (sine) | a normal is permitted at an edge or a vertex of a mesh (7.2) | D-065, decided in D-066 |
| `MESH_SEAM` | 0.1 mm | an open border and what lies there are one surface (7.2) | D-065, decided in D-066; Jolt welds within the same length (`Indexify`, VERIFIED) |
| `MESH_ONE_WAY` | 1 degree | contacts of several triangles become one (7.3) | D-065, decided in D-066; as `FACE_LEAN` |
| `JACOBI_SWEEPS` | 8 | principal axes | DERIVED, check script D |
| `FRICTION_NEWTON_STEPS` | 5 | Newton steps of the friction rule at the limit (9.1) | DERIVED, check script U (fix run 5; unreviewed (fix run 5)); the count is proposed, D-018 |

## 2. Vectors, quaternions and frames

**2.1 Types.** `Vec3`, `Quat` (stored `x, y, z, w`; Hamilton product), `Mat3`, `Aabb`.
Every operation is plain `+ - * /` and `sqrt` on `f32`, written out, in a fixed order.
`DETERMINISM.md` says why.

**2.2 Rotation by a quaternion.** `v' = q v q^-1`. `q` and `-q` are the same rotation.
Quaternions in state are kept at unit length: after every update `q <- q / |q|`.
If `|q|^2` is not finite or is below 1e-12 the world reports `NonFinite` (it never guesses).

**2.3 Angular velocity.** `w` is in **world** axes. A body point at offset `r` from the
centre of mass moves at `v + w x r`. The orientation changes by

    q_dot = 1/2 (w, 0) * q        (the angular velocity quaternion multiplies on the LEFT)

DERIVED, check script B: over 100 random states the left form reproduces `w x r` to 1e-5;
the right form (`q * (w, 0)`, which is correct only for `w` in body axes) is wrong by up to
5.75 times the speed.

**2.4 Inertia.** Each body stores its inertia in its principal frame: three principal
moments `(I1, I2, I3)` as their inverses, and a fixed rotation `q_p` from principal axes to
body axes. (Jolt stores it the same way: INFERENCE.) Then

    I_world^-1 = R D R^T,   R = R(q) R(q_p),   D = diag(1/I1, 1/I2, 1/I3)

It is recomputed from `q` whenever `q` changes. A diagonal tensor is used **only** in the
principal frame (BRIEF 5.6.1). A static or kinematic body has inverse mass 0 and `D = 0`.
So does a dynamic body that has no shape yet (what the Phase 3 code does,
`docs/DECISIONS.md` D-038 b): its mass comes from its shapes, and it has none. Gravity
still moves it, since `v' = v + h g s` needs no mass; a force, a torque or an impulse on
it is refused with `Unsupported` (`ARCHITECTURE.md` 6; D-039). A mass `m` that the host sets
(built in the Phase 5 build run: `World::set_body_mass`; known limit K21, closed; D-048; the
rule is in `docs/phases/phase-05/PLAN.md` section 6): the centre of mass is that of the shapes,
the three moments are theirs times `m / (mass of the shapes)`; with no shape the centre is the
body's origin and the moments are 1 kg m^2. Such a body takes a force, a torque and an impulse.
Tests: AT-05-04 (`acceptance/tests/p05_mass.rs`).

## 3. Integration

**3.1 Linear motion: semi-implicit Euler.** `v' = v + h (g s + F / m)`, then `x' = x + h v'`
(`s` is the body's gravity scale). Source: [Catto 2015] recommends it (VERIFIED).
With constant `g` and `N` steps (DERIVED, check script A, 200 random cases stepped one step
at a time: the formula to 5.0e-13, the gap below to 1.4e-11 m):

    y_N = y0 + v0 N h - g h^2 N (N + 1) / 2

It is lower than the exact parabola by `g h t / 2` at `t = N h`, for any `v0`: 0.08175 m
after 1 s at 60 Hz with one substep, 0.02044 m with four.

**3.2 The step is "kick, then drift".** A substep first changes velocities (gravity, forces,
contact and joint impulses) and then lets every body **move freely** for `h` with the new
velocity. Linear free motion is `x += h v`. Rotational free motion is 3.3.

**3.3 Free rotation [PROPOSED; this changes Phase 0's leading option].**

Euler's equation for a free body, in principal axes, with body angular momentum
`P = (I1 w1, I2 w2, I3 w3)`:

    P_dot = P x w_b,     w_b = (P1 / I1, P2 / I2, P3 / I3)

The energy is `H = P1^2 / (2 I1) + P2^2 / (2 I2) + P3^2 / (2 I3)`: a sum of three terms.
The motion under **one** term alone, say term `i`, is exact and simple: `P_i` does not
change, the body turns about its own axis `i` at the constant rate `P_i / I_i`, and `P`
(seen from the body) turns the other way by the same angle. DERIVED: put `w_b = (P_i / I_i)
e_i` into the equation above.

**The rule.** One free step of length `h` is five such turns, in the order
axis 1 for `h/2`, axis 2 for `h/2`, axis 3 for `h`, axis 2 for `h/2`, axis 1 for `h/2`
(a symmetric splitting). For each turn, with `a = c h P_i / I_i` (`c` is 1/2 or 1) and
`t = a / 2`:

    cos = (1 - t^2) / (1 + t^2),   sin = 2 t / (1 + t^2)     (a turn by 2 atan(a / 2))
    P  <- turn of P about e_i by the angle with (cos, -sin)
    q  <- q * q_p * (t e_i, 1) * q_p^-1 / sqrt(1 + t^2)      (the body turns by +angle about its own PRINCIPAL axis i)

then `q` is normalised and `w = R(q) R(q_p) (P1/I1, P2/I2, P3/I3)`.
Only `+ - * /` and `sqrt` are used: no sine or cosine in the step.
`q_p` is the fixed rotation from the principal frame to the body frame (4.5). The same
thing, cheaper: carry `q_w = q * q_p` through the five turns with
`q_w <- q_w * (t e_i, 1) / sqrt(1 + t^2)`, and set `q = q_w * q_p^-1` at the end.
**Fixed in the fix run (review finding R9; unreviewed).** The first text had
`q <- q * (t e_i, 1)`, which turns the body about its body axis `i`. For a body whose
principal axes are tilted against its body frame (hulls, compounds) that loses the world
angular momentum: by up to 1.88 times its size in 10 s in the model, against 3e-14 with
the line above (check script C, 20 random bodies).

**Three equal moments** (fix run, review finding R14; unreviewed). If the three stored
moments are equal (spheres, cubes), the free step is one rational turn about `w`, in
world axes: with `t = h w / 2`, `q <- (t, 1) * q / sqrt(1 + |t|^2)`, and `w` does not
change. Five turns would keep `w` too, but their error would depend on how `w` lies to
axes that 4.5 picked arbitrarily: 0.23% to 0.91% of the angle at 20 rad/s and 60 Hz in
the model. One turn gives 0.91% about every axis.

**The stored turn is normalised** (what the Phase 3 code does, `Quat::turned`; written
here in the fix run after the gate review, `docs/DECISIONS.md` D-039). The product
`(t, 1) * q` is divided by its own length, which is `sqrt(1 + |t|^2) |q|`. For a `q` of
length 1 that is the line above. A stored `q` has length 1 only to `f32` rounding, and
for it the same division is also the `q <- q / |q|` that 2.2 asks for after every update,
in one rounding. For the same reason `Quat::rotate` and `Quat::to_mat3` keep the division
by `|q|^2` of `q^-1 = conjugate(q) / |q|^2` (2.2): they give the rotation of `q / |q|`,
so a length that is off by rounding does not scale the vector. It is a repair of
rounding inside the formulas for a unit quaternion, not a change of the physics.

Why it is good (DERIVED, check script C):
- `R P`, the angular momentum in world axes, is **exactly** unchanged by every turn, because
  the body and `P` turn by opposite angles. Only rounding remains.
- Each turn is the exact motion of an energy that depends on `P_i` alone (the rational
  angle only changes which one). Such steps cannot gain or lose energy steadily; the energy
  error stays bounded.
- A sphere, or any body with `w = 0`, is unchanged apart from turning at its constant rate.

What the models show, full update with orientation, 10 s, inertias (1, 2, 3), spin 5 rad/s
about the middle axis with a 10% wobble:

| Rule | Step | Energy change | Size of L | Direction of L | Flip interval error |
|---|---|---|---|---|---|
| Implicit Euler, one Newton step ([Catto 2015]) | 60 Hz | 30.3% | -16.1% | 3.13 deg | 0.45% |
| same | 240 Hz | 9.1% | -4.6% | 0.52 deg | 0.11% |
| Explicit, size of L restored (as Jolt does: UNVERIFIED, from memory) | 60 Hz | 0.37% | 0 | 1.50 deg | 5.4% |
| **Splitting, rational turns (proposed)** | 60 Hz | 0.0045% | 0 | 0 | 0.045% |
| same | 240 Hz | 0.0003% | 0 | 0 | 0.003% |

Over 90 random bodies (inertia ratios 1.3 to 2.5, spin 2 to 10 rad/s, wobble 10% to 30%)
the proposed rule's largest energy change is 0.093% at 60 Hz and its largest flip-interval
error 0.46%. The implicit rule in the same ranges loses up to 56% of the energy at 60 Hz
and 24% at 240 Hz.

- **What Phase 0 said.** RESEARCH.md section 1 named Catto's implicit step as the leading
  option and expected it to lose "a little" energy. The model says it loses a lot for a
  tumbling body. Its own formula is there: `f = h w_b x (I w_b)`,
  `J = I + h (skew(w_b) I - skew(I w_b))`, `w_b <- w_b - J^-1 f` (VERIFIED, [Catto 2015]).
  A fully solved implicit step never raises energy or the size of L (DERIVED: `|L2|^2 =
  |L1|^2 - h^2 |w2 x L2|^2`, check script C). The one-Newton-step version can raise them
  slightly in one step (by up to 2.2% in energy and 2.6% in `|L|` over the script's 4,000
  states, spin up to 60 rad/s), though over 20 s it never climbed above its start in 40
  random bodies.
- **Cost.** Five turns per body per substep: about 5 divisions, 5 square roots and 100
  multiplications. Bodies with `w = 0` skip the step. Bodies with three equal moments
  take one turn (above).
- **Accuracy of the angle.** A turn intended as `a` is `2 atan(a / 2)`, so a body with
  three equal moments turns too little by about `(w h)^2 / 12` of its angle, about any
  axis: 0.058% at 20 rad/s with 240 Hz substeps, 0.91% at 60 Hz (DERIVED, check script
  C). The world angular velocity stays exact. For other bodies the five turns have an
  error of the same order, which depends on the axes; the tests bound it through the
  flip interval (AT-03-04). A first-order update with normalisation turns the same
  `2 atan(a / 2)`, so the angle alone does not tell the two apart (fix run, R14).
- **Sources.** Splitting the free rigid body into three axis turns is a known method in
  the numerical literature. **Opened and read in the Phase 3 plan run** (VERIFIED;
  `docs/phases/phase-03/PLAN.md` section 11 has the full references): McLachlan 1993;
  Reich 1994; Touma and Wisdom 1994; Celledoni, Fassò, Säfström and Zanna 2008; Laskar
  and Vaillant 2019. They support the splitting into turns about the principal axes,
  composed half, half, whole, half, half: a second-order method that keeps the world
  angular momentum and has a bounded energy error. **The rational turn of this section
  is in none of them: it is this project's own variant.** That the properties carry over
  is INFERENCE from the derivation above. AT-03-04, AT-03-05 and AT-03-06 test it, and
  the engine of the Phase 3 build run passes them. Not opened: Hairer, Lubich and Wanner,
  "Geometric Numerical Integration" (UNVERIFIED). The derivation above does not depend
  on any of them. (This paragraph said "UNVERIFIED: I did not open these in this run"
  until the Phase 3 build run of 2026-12-11.)
- **Not yet known.** How this behaves inside the contact solver. The solver's prediction of
  where a contact point will be assumes the body turns by `h w`; this rule turns it by an
  angle that differs at second order. I expect no problem (the usual update has an error of
  the same order). It is untested. See section 18.
- **What would change the choice.** If Phase 3 or the Phase 8 prototypes show jitter or
  energy gain at spinning contacts that the implicit rule does not show. The fallback is
  the implicit rule, and then AT-03-05's limits must be set again.

**3.4 The flip interval (the oracle for AT-03-04).** For `I1 < I2 < I3`, with `L^2 = sum
(I_i w_i)^2` and `2E = sum I_i w_i^2` (INFERENCE: Landau and Lifshitz, Mechanics, section
37; DERIVED check against RK4 to 3e-12, check script C). If `L^2 > 2 E I2`:

    k^2 = (I2 - I1)(2E I3 - L^2) / ((I3 - I2)(L^2 - 2E I1))
    T   = 4 K(k^2) sqrt(I1 I2 I3 / ((I3 - I2)(L^2 - 2E I1)))

otherwise swap the roles of `I1` and `I3` in both lines. `K` is the complete elliptic
integral of the first kind, computed by the arithmetic-geometric mean. The middle-axis
angular velocity changes sign every `T / 2`. For inertias (1, 2, 3) at 5 rad/s the period
is 6.859 s with a 0.1 rad/s wobble and 10.052 s with 0.01 rad/s: the same numbers Phase 0
got by integration.

**3.5 Damping.** Default 0. If the user sets linear damping `c`: `v <- v / (1 + h c)` each
substep (an implicit step, stable for any `c`; same form for angular). It is visible in the
configuration and tested at stated values (AT-03-13). Nothing else damps.

## 4. Mass properties

**4.1 Sphere and box.** Sphere `I = 2/5 m r^2`. Box with full sides `a, b, c`:
`Ixx = m (b^2 + c^2) / 12` and so on (INFERENCE, textbook).

**4.2 Capsule** along Y, cylinder height `L`, radius `r`, cylinder mass `mc`, each
hemisphere `mh` (DERIVED; check script D, 20 random capsules against 20,000-slice
integration, worst difference 7e-8):

    Iyy = mc r^2 / 2 + 2 (2/5) mh r^2
    Ixx = Izz = mc (r^2 / 4 + L^2 / 12) + 2 mh [ (83/320) r^2 + (L/2 + 3 r / 8)^2 ]

**4.3 Convex hull or closed mesh.** Sum signed tetrahedra from the origin to each
triangle `(a, b, c)` with outward winding. With `d = a . (b x c)` (DERIVED; check script D,
50 rotated and shifted boxes as 12-triangle meshes, worst difference 9e-13):

    volume     += d / 6
    first moment += d (a + b + c) / 24
    covariance += (d / 120) A M A^T,   A = [a b c],   M = [[2,1,1],[1,2,1],[1,1,2]]

Then mass `= density * volume`, centre `= first moment / volume`, inertia about the origin
`= density (trace(C) E - C)`, shifted to the centre by the parallel-axis rule. Source for
the approach: [Eberly] (VERIFIED in Phase 0). Sums are done in `f64` at shape creation
(not in the step) and stored as `f32`. Negative or zero volume is an error
(`InvalidArgument`): inward winding gives exactly the negative mass (check script D).

**4.4 Compound.** Rotate each child's tensor into the body frame, shift it to the common
centre of mass with `I' = I + m (|d|^2 E - d d^T)`, and add.

**4.5 Principal axes.** Cyclic Jacobi rotations with a **fixed** 8 sweeps, no data-dependent
stop (check script D: 2,000 random tensors, 30% with nearly equal moments; the off-diagonal
part is about 2e-22 relative after 4 sweeps). Then, so the answer is unique: sort the
moments ascending with ties kept in index order; flip axis signs so the largest component
of axes 1 and 2 is positive; set axis 3 = axis 1 x axis 2.

**4.6 Limits.** Moments below 1e-9 of `m r_max^2` are refused at creation (a needle with no
thickness has no usable inertia). Equal moments make the axes arbitrary; the rule in 4.5
still gives one answer, so every machine uses the same axes. The exact motion does not
depend on the choice. The computed motion of a body with two equal moments does, at
second order in `w h` (the five turns of 3.3). A body with three equal moments takes
one turn about `w`, which uses no axes (fix run, review finding R14).

## 5. Broad-phase

**5.1 Choice [PROPOSED]: a dynamic tree of enlarged AABBs**, one tree for moving shapes
and one for static shapes.

| Method | Good at | Weak at | Verdict |
|---|---|---|---|
| Dynamic AABB tree, enlarged boxes | mixed sizes, sparse worlds, rays and queries | shape depends on history | chosen |
| Sweep and prune | mostly still scenes | bodies lined up on one axis; teleports (network corrections) | rejected |
| Grid or spatial hash | many equal sizes | size ratio 1e4 (AT-04-01); needs hashing | rejected |

Honest cost (INFERENCE): a query is about `log N` in a balanced tree; a tick is about
`N log N` in a spread-out scene. If everything overlaps everything, there are `N^2 / 2`
pairs and no structure helps.

**5.2 Enlarged boxes.** Each shape has a **reach box**: its tight box grown by
`SPECULATIVE_MARGIN` on every side, so that two shapes closer than the margin always have
reach boxes that overlap. Its **enlarged box** is a reach box plus `AABB_MARGIN`, and it
changes only when the reach box leaves it. The enlarged boxes are simulation state (they
depend on history) and are in snapshots. **The tree's shape is not state:** see 5.3.

**The box that is used** (the user's option B, D-042, point 1; accepted, D-044). The
enlarged box of 5.3 and 5.4 is the stored box if it holds
the reach box, and else the box a refit gives now: the reach box plus `AABB_MARGIN`. In a
world that was only stepped and commanded the stored box always holds the reach box, so
the rule changes nothing. It matters for an image whose bytes were changed: the loader
does not judge the box (`NETCODE.md` 6). The stored box itself changes only at a refit.
A corner that no finite `f32` can hold (a shape near `f32::MAX`) is stored as the largest
finite `f32`.

**The box of a motion** from pose 0 to pose 1 is the reach box at pose 0, joined with the
same box moved by `x1 - x0`, and grown by `r_max * 2 sin(angle(q0, q1) / 2)`: no point of a
turning body is farther than that from where the straight move alone would put it. (It is
the chord of the turn: a point at distance `r` from the axis is exactly `r` times the chord
from where it started. The text said `r_max * angle` until the Phase 4 build run, which is
never smaller; D-045, point 2. For a moving kinematic shape stage 1 uses `r_max |w| h_tick`,
which is never smaller than the chord either.) Stage 6 uses the box
as the reach box of every awake dynamic shape, so the enlarged boxes cover the whole tick
before the sweep reads them (10.2). Stage 1 uses it for moving kinematic shapes (5.3).
(Changed in the fix run, unreviewed. The first text enlarged the tight box, which does not
guarantee that two shapes 20 mm apart are a pair; I found that while fixing review
finding R3, and it is needed for 10.1 to hold.)

**5.3 The pair set is a pure function of the enlarged boxes and of the kinematic bodies'
poses and velocities.** A pair `(A, B)`, shape indices with `A < B`, is in the set when:
the enlarged boxes overlap, or one of the two is a moving kinematic shape whose motion box
(below) overlaps the other's enlarged box; the filter allows it; the shapes are on
different bodies; at least one body is dynamic and awake (or a
moving kinematic one); and no joint between the bodies disables collision. The set is
produced in ascending order of the key `(A << 32) | B`. However the tree is shaped, the
same boxes give the same sorted list. Rebuilding the tree changes nothing (AT-04-02).

**The rebuild every ten ticks (D-056, D-058).** Trees get worse while bodies move. So at the
start of stage 1, in a tick whose number is divisible by 10, `World::step` arranges the
leaves of both trees again: all leaves are cut in two halves by the centres of their boxes, on
the axis on which the centres spread most, ties by shape index, and each half again, until one
leaf is left.
- **It moves leaves and changes no box.** No enlarged box is computed again. That is what
  `rebuild_broadphase` and the load of an image do; they make the leaves as before, and the
  leaves are then cut in halves by the same code.
- **The tick number and nothing else starts it.** No counter of its own, no flag, no measure of
  how good a tree is. A world that was restored to tick 9 rebuilds in the same ticks as the one
  that went on.
- **Tree order, node numbers and tree size are not results.** Nothing that the engine gives back
  may depend on them, and nobody may read them as if they said something. Two things show them
  today and say nothing: what a too small buffer of `ray_cast_all` or `overlap` holds after
  `BufferTooSmall`, and `RollbackSnapshot::size_bytes`.
- **After a refused step** (`CapacityExceeded` in such a tick) the trees are already cut again and
  stay so. This is not state: no box, pair, answer of a query, hash or image is different. The
  tick number has not moved, so the step after the `reserve` cuts them once more, with the same
  result as if nothing had been refused.

Manifolds for a mesh or compound add the child index: key `(A, B, child)`.
A pair that drops out of the set only because its bodies fell asleep keeps its manifold:
it is carried over (section 12).
This is the lesson of Box3D issue 186 (VERIFIED in Phase 0, RESEARCH.md section 3).

**Moving kinematic shapes (fix run, review finding R3; unreviewed).** A kinematic body's
velocity is set by the host and holds for the whole tick, so stage 1 knows its motion. For
each moving kinematic shape, in ascending shape index, stage 1 builds a **motion box**
(5.2's box of the motion from the pose now to the pose at the end of the tick) and queries
both trees with it. The motion boxes are scratch, not state: stage 1 may not write state
(`ARCHITECTURE.md` 5), and they follow from state (pose and velocity) alone. Stage 6 reads
the same list. This is what gives a slow body a contact row against a fast kinematic one
before they touch (10.1).

**5.4 Queries** (ray, overlap, shape cast, closest point) walk the trees and return hits
sorted by distance, then shape index. Never in tree order.

## 6. Narrow-phase

**6.1 Which method for which pair [PROPOSED].**

| Pair | Method | Points |
|---|---|---|
| sphere, sphere | closed form | 1 |
| sphere, capsule | closest point on the segment | 1 |
| capsule, capsule | closest points of two segments; parallel case handled apart | 1 or 2 |
| sphere, box or hull | GJK distance from the centre; if the centre is inside, the nearest face (exact) | 1 |
| capsule, box or hull | GJK distance from the axis segment when apart; SAT with the segment when it cuts in; face clipping when the axis is parallel to a face | 1 or 2 |
| box, box | SAT in closed form (6.4); when apart, GJK for the closest points; then face clipping, or the edge pair's closest points | 1 to 4 |
| box or hull, hull | GJK; when they overlap, EPA for the depth and the direction (6.8), and SAT where EPA fails; then face clipping, or the edge pair's closest points | 1 to 4 |
| any, mesh | each triangle as a hull with one face, by the rules of 7.2 and 7.3 | 1 to 4 for each direction |

(Changed by D-058, which replaces D-012: the last but one row was SAT.)

Spheres and capsules are a point or a segment plus a radius, so they are never approximated by
polygons, and no shape is replaced by a bounding volume (CLAUDE.md rule 1).

**A capsule with half height 0 is a sphere.** It is taken as one before anything else is
looked at, so every function gives for it, bit for bit, what it gives for the sphere of that
radius at that place, whatever the rotation says (D-058, F8; `p06_pairs`).

**Two capsules side by side** have two points, at the two ends of the stretch that they share. Each of
those ends is an end of one of the two axes. Its point lies on the line along the normal through **that**
end, whichever capsule is the first one. With both points on the axis of the first one, axes that lean
by a thousandth gave points 0.6 mm apart in the two orders, and AT-06-06 allows 0.1 mm (RUN, Phase 6
plan fix run, PLAN.md 15.1). "Side by side" needs axes that lean by less than 0.05 against each other
[PROPOSED]; else the closest pair is the only point. Without a limit on the lean, two axes at 40 degrees
that share almost no stretch gave two points 14 mm apart, one of them 5 mm outside (RUN, the same).
**And one of the two points must be as deep as the pair**, to 0.01 mm. Two axes that cross each other at 2
degrees lean by less than the limit, but the capsules are deepest in the middle and their ends are beside
each other and higher. There the closest pair is the only point (Phase 6 build run). The same holds for a
capsule on the face of a box or hull, with 1e-6 of the size of the pair on top for the rounded planes.
Two ends nearer than 0.1 mm to each other, seen along the normal, are one place.

**6.2 Support function.** `support(d)` = the vertex with the largest `d . v`; ties go to
the lowest vertex index. Box: sign pattern of `d`. Hull: a scan (at most 64 vertices
[PROPOSED]; hill climbing is an optimisation for later).

**6.3 GJK** (distance between the point sets; [Catto 2010], VERIFIED in Phase 0).
Simplex of at most 4 points; closest point by barycentric coordinates with the
sub-simplex choice done by exact sign tests in a fixed order. Stops when the support
point makes no progress (`d . (w - v) <= GJK_REL_EPS |v|^2`), when the simplex contains
the origin (overlap), or after `GJK_MAX_ITER`. It returns closest points, distance and a
status: `Separated`, `Overlapping`, or `IterationLimit`. The last is counted and handled
by 6.9.

**`Separated` needs the proof (D-062).** The proof is the first of the three ways out: no corner of `A - B` is
nearer to the origin along the direction of the nearest point than that point is, to `GJK_REL_EPS`. There is
no other way to `Separated`. Without the proof a round has found a corner that is not in the simplex, and the
simplex with it is nearer to the origin. So in exact arithmetic the search always goes on until one of the
three. In `f64` it does not: where the gap is small against the shapes, or one of them is a needle or a plate,
the corner can be one that the simplex has, or the next simplex can be no nearer. Until D-062 the search ended
there and said `Separated`, with normals up to 66 degrees off and casts that were late (finding M1 of the
Phase 6 gate review).

**The second search.** At either of these two places the same search runs again, from the start, with about 32
digits: each number is the sum of two `f64` (`narrow/again.rs`, and `twofold.rs` for the arithmetic).
- *Sources of the arithmetic,* opened and read (VERIFIED): T. J. Dekker, 1971 (with the product of Veltkamp);
  J. R. Shewchuk, 1997 (with the sum of Knuth, whose own book was not opened); M. Joldes, J.-M. Muller and
  V. Popescu, 2017, with a proven bound for each operation. Only `+ - * /` on `f64`, never a fused
  multiply-add, no heap: the same bits everywhere.
- *Everything in it has all the digits:* the corners of `A - B` (the shift and the rows of 6.1 are taken as
  exact), which corner is the farthest (all are asked, ties as in 6.2), every sign, and the nearest point.
  Chosen in `f64`, the farthest corner stalls the search again.
- *It ends* with the proof, because the cores touch, or at `GJK_MAX_ITER`, flagged and counted as the first
  search is (6.9). It has no fourth way out.
- *The proof is the same,* 1e-12. In a trial outside this project 5 of 229,000 such searches could not reach it,
  by rounding in the case of a triangle, and 1e-10 was offered for them. It is not needed: the nearest point of
  a triangle is made here from its longest side and its height, and the height is made square to that side twice,
  as the point on a side is.
- *A pair whose first search has its proof gives the same bits as before D-062.* Compared with the old search,
  both in one program: 3,528,371 searches in the six test files of Phase 6, and the blocks of the benchmark;
  0 differ (RUN, Phase 6 fix run).
- *How rare it is:* 7,540 of those 3,528,371; 180 of the 42,731 searches of AT-06-01; at most 1 in a block of
  the benchmark. It takes some 7 rounds.
- *How good the first proof is:* the `f64` numbers of the proof are good to some 4e-15 of the size of the pair, and
  so is the proof.
- *What has no second search:* the ending `Touching`. The first search also says it when the signs of a tetrahedron
  say that it holds the origin, and for a nearly flat one those signs can be rounding. So a few pairs that are apart
  by less than a rounding of their positions are said to touch (6.10). This was so before D-062 too, with the same
  numbers.

**The direction `v` of the next support comes from the simplex, not from the weighted sum of its
corners:** for a triangle its normal times the distance of its plane, for a side the sum made square to
it. The sum is off by the rounding of the corners, about 1e-15 m for corners metres away. Where the gap
is 1e-8 m that turns `v` by 1e-7, a corner 2.5 m to the side looks 250 nm nearer than it is, and the search
stops too early. Measured: 7 nm above the true gap, and a slow cast then stopped 2.7e-5 of its motion
early, where section 14 allows 1e-5 (RUN, Phase 6 plan fix run, against the first touch in exact fractions;
PLAN.md 15.1).

**`contact` may stop before the end (D-059).** It needs no gap that is larger than the margin. So it stops as
soon as one direction proves that the gap is larger than the margin by more than 1e-8 of the size of the pair,
which is far above rounding. Such a direction is, in this order: the line between the two origins, with a
ball around each shape (the ball proves this one thing and is never used as the shape); for two boxes a face
normal; each direction of the search. **A contact without points has the normal (0, 0, 0)**, however it was
found: without this the normal would say how far the search went. Nothing is kept for the next tick. No other
contact changes, bit for bit (unit test `leaving_early_changes_no_contact`). `distance`, `penetration` and `cast`
never stop early.

**6.4 SAT** for polytopes. Candidate axes: face normals of A, face normals of B, and
cross products of edge pairs. The axis of least overlap wins. It is used for two boxes; for a
capsule whose axis cuts into a box or hull; where EPA fails (6.8); and in unit tests as the
comparison for EPA. Rules:
- **Two boxes: a closed form.** With `C = R_A^T R_B` and the centre of B in the frame of A there
  are 15 axes, 3 and 3 face normals and 9 cross products. The overlap along each is a sum of
  the half extents times entries of `C`. Nothing is searched and nothing is pruned.
- An edge pair is skipped when `|e_a x e_b|^2 < PARALLEL_EPS |e_a|^2 |e_b|^2`. The arithmetic
  is `f64`, so 1e-12 is far above rounding. With 1e-6, an angle of 1e-3, two long boxes got a
  depth that was wrong by up to 3.05 mm (`docs/phases/phase-06/PLAN.md` 4.4, RUN). **Known limit (D-064, K32):**
  two boxes whose edges cross at a sine below 1e-6 can be said to touch by `penetration` and `contact` while they
  are apart by up to that sine times the edge, so by at most 1e-6 of the edge.
- Face axes are preferred over an edge axis unless the edge axis is better by more than
  5% of the depth plus 0.1 mm [PROPOSED], so a resting box does not flicker between a
  face contact and an edge contact. This holds for `contact`, and for every pair of
  polytopes, whichever method found the direction. `penetration` gives the least depth, without
  the preference. Ties between equal axes go to the lower feature index.
- With a hull, edge pairs that cannot be a contact are pruned with the Gauss-map test of
  [Gregorius 2013] (VERIFIED, opened in Phase 6; [Gregorius 2015] only refers to it).
- **The point of an edge contact** is where the two edges cross that a move by the depth along the normal
  lays on each other. They are not always the two that are nearest to each other: of a very thin side the
  edge at the back is level too, and nearer, and the point was up to metres off the shape (Phase 6 build
  run). If no two edges fit, a corner meets a face that is too thin to have a polygon, and the point is
  that corner.

**6.5 Face clipping** ([Gregorius 2015], VERIFIED in Phase 0 and again in Phase 6).
- **Reference face:** the face whose normal is the contact normal. If the contact normal is not a
  face normal but leans less than `FACE_LEAN` from one, that face is taken all the same, of
  several the one that leans least. Without this a box that leans by 0.05 degree stands on one
  point. **The 1 degree is [PROPOSED], to be settled in Phase 8** (D-058, F5), when there are
  stacks to try it on. If what this face shares with the incident face is not as deep as the pair, the
  shapes meet somewhere else, and the face of the **other** shape that leans less than `FACE_LEAN` is
  asked. A hull can have several faces that lean less than that, and the one that leans least may not
  reach the other shape: such a pair had one point in the one order and four in the other (Phase 6
  build run). If neither face is where they meet, the contact is the one closest or deepest point.
- **Incident face:** from the corner of the other shape that is lowest along the normal take the
  edge that rises least; of the two faces at that edge the one whose normal is most against the
  contact normal. (The text said "the face of the other shape most against it". On a hull that
  can be a face that does not touch; Phase 6 plan run.) How much an edge rises is asked along the edge,
  not as the difference of two heights: on a plate thinner than rounding that difference is nothing.
- Clip the incident polygon by the reference face's side planes. A corner that is outside a side
  by less than 1e-6 m counts as inside. For the cut it is taken in to the nearest place on the edge; the
  point stays where the corner is. **Everything is cut at one line for each side.** An engine that asks at
  a line 1e-6 m farther out and cuts at the side itself makes points metres away, because two lines that
  are nearly parallel cross far from both (Phase 6 build run). So a point can be up to 1e-6 m beside a
  face, and never more. Its gap is taken where it is on both faces: a face can be steep.
- A corner of the reference face that is sharper than 60 degrees has a cutting line of its own, square to
  its middle direction. At the tip of a sliver the two sides alone leave open what is far beyond it.
- A face that is one place, all corners within 1e-6 m, has no polygon. The contact is then the closest or
  deepest point.
- **The contact of two faces that lean against each other is the corners inside the margin**
  (D-058, F5): every corner of the clipped polygon whose gap along the normal is not above the
  pair margin (10.1: `SPECULATIVE_MARGIN`, more for a moving kinematic body). A corner above it
  is left out. No point is made on the line where the gap equals the margin. So the contact of
  a leaning box can have two points, or one, and the far corners join when they come near.

**6.6 Reduction to four points** (changed by D-057 and D-058; the idea of keeping the area is
from [Gregorius 2015]). With more than four points, of all choices of four take the one that
covers the largest area seen along the normal, among those that keep:
1. a point that is as deep as any, to 0.1 mm;
2. **both ends of an edge that lies**: if the points that are level with the deepest are on one
   line, the two of them that are farthest from each other, among those as deep as any to 0.1 mm;
   if there are no two such, the deepest point and the farthest level one. A point is level if it
   is higher by at most 0.02 mm plus 0.1 degree times its distance from the deepest. If only one
   end were kept, the shape could turn about it. **Two ends nearer than 0.1 mm to each other are
   one place and no edge.** **When level points are on one line:** the line goes through
   the deepest and the farthest level one. A level point more than 0.1 mm beside it makes them a face,
   but only if it lies in one plane with the line, to `FACE_LEAN` (6.5). A distance alone does not tell
   the two apart: 98 mm from the deepest point a level one may be 0.19 mm higher, and up the side of the
   shape that can be a millimetre beside the edge. With the 0.1 mm alone such a corner, cut off next to
   the end of an edge, made the edge a face, and its other end was given up (Phase 6 build run).

Areas that are equal to 1e-9 of their size go to the choice with the lowest IDs. (The first text
took the points one after another: the deepest, the farthest from it, the largest triangle, the
most on the other side. That can leave less than 90% of the area where 90% is possible. The
clause that let the choice stay with one up to 2% smaller is gone: D-058, F6. Rule 2 first said "the
deepest point and the farthest of those", at any length. With the deepest point in the middle that gave
up the other end of an edge that lay, and an "edge" of 5 thousandths of a millimetre took two of the
four points while a corner 26 mm away was given up; RUN, Phase 6 plan fix run, PLAN.md 15.1.)

**6.7 Feature IDs.** Each point's ID is built from what made it, packed with the kind into 32
bits. **There are three kinds:**
1. a corner of A (its index);
2. a corner of B (its index);
3. the crossing of an edge of A with an edge of B (the two edges, each by its two corners).

The ID does not say which face was the reference face: when the other shape becomes the
reference, nothing has moved and no ID may change. Sphere and capsule pairs use fixed IDs: one
for each end of the stretch, towards the lower and the upper end of the capsule (of two capsules, of the
first), and one for a single point that is no end. An ID is a function of the two shapes and poses alone:
no counter, nothing kept.
- Where the polygon goes from one side of the reference face to another that is not next to it, the
  sides between them are shorter than rounding. The point is then the corner of that face
  within 1e-6 m of it. It is not a kind of its own (D-058, F7). If no corner is that near, the two sides
  are in one line to rounding, and there is no point: nothing is lost without it. (The text said "the
  corner nearest to it", at any distance. That moved a point by up to 8 cm; Phase 6 build run.)
- Two points with one ID are at one place, to rounding. They are one point.
- **Where a corner of A and a corner of B are at one place, to 1e-6 m, the point is the corner of A**; and
  a crossing that is at a corner is that corner. Two equal boxes flush on each other have four such
  places. Named by the face that was cut, all four IDs would change with the reference face, and in a
  stack at rest that can change from tick to tick while nothing moves (Phase 6 build run).
- With the shapes given in the other order the numbers may differ, but they name the same places:
  what has one ID in the one order has one ID in the other (AT-06-06; D-058, F4). Up to 2% of the
  points may break this.
- **The engine always passes the shape with the lower shape index first** (D-059, point 2):
  `debug_contacts` does so now, and the step from Phase 8 on. The order of a pair therefore never changes
  between ticks, whichever body moved or was found first, and those 2% never reach the warm start.

A point with the same pair key and the same ID next tick inherits its impulses (warm
start). A point whose ID is not found takes the impulse of the nearest old point of that pair (D-058,
point 11); the Phase 8 plan says how near, and what breaks a tie: see the reminder in
`docs/STATUS.md`.

**6.8 EPA** (D-058, which replaces D-012: "SAT on 64-vertex hulls being too slow in Phase 6
profiles" was its own reason to change). For two polytopes that overlap, one of them a hull, the
expanding polytope algorithm gives the depth and the direction. Source: G. van den Bergen,
"Proximity Queries and Penetration Depth Computation on 3D Game Objects", GDC 2001: still
**UNVERIFIED**. The build run tried the one copy that a search finds, and the site sent an empty page.
**The source that was opened** is the documentation of the class `EPAPenetrationDepth` of Jolt Physics
(VERIFIED, 2026-12-27; jrouwe.github.io/JoltPhysics): a new corner removes all faces that face it, and new
triangles fill the hole. It names the text of 2001 as the origin and says that this step departs from it
(there, triangles are split at each side). The method, as `narrow/expand.rs` has it:
1. Start with a tetrahedron of corners of `A - B`: the two ends of the axis on which it is widest, of
   the corners farthest out in four directions square to that line the one farthest from it, and the
   corner farthest from that plane. The origin need not be inside: the offset of a face has a sign.
2. Each round takes the face whose plane is nearest to the origin, ties to the lowest face number,
   and asks 6.2 for the corner of `A - B` farthest along its normal.
3. If that corner is beyond the plane by no more than 1e-11 of the size of the pair, the face
   is a face of `A - B`. Its normal is the direction, its distance the depth.
4. Else the faces that the new corner sees are taken away and the hole is closed with faces to the
   new corner.
5. If the polytope has that corner already, the plane of the face is made of rounding: no corner can be
   beyond a true one. A sliver is then passed over. The faces beside it are as near to the origin as it
   is, to its thickness, so the answer is no worse by more than that. The search ends when the least depth
   that was **measured** in any round is not above the nearest face by more than 1e-11 of the size.

**Limits:** `EPA_MAX_ITER` rounds, and buffers of a fixed size on the stack.
**Its own check:** every depth is measured on the two shapes, by 6.2, and never read off a face. A depth
along any direction is never less than the least one, so a wrong direction cannot pass as a smaller depth.
A face whose plane is off by more than 1e-7 of the size, and that is thicker than that, is no sliver: the
surface is broken, and the check fails. Rounding can do some 5e-8 to both at once (INFERENCE); where a
surface was broken both were at least 2e-4, in 660,000 hard pairs (RUN, Phase 6 build run). The first
text gave up at 1e-9. That fell back for slivers that did no harm, and the separating axes with the merged
faces of a hull are themselves only good to 4e-7.
**The fall back:** if a limit is reached, the check fails, or no tetrahedron can be made (a hull that is
thinner than rounding), the pair goes through 6.4, with every axis. The answer is as good and
slower. `LimitHits::fallback` goes up by one each time. **No state is kept between ticks:** the search
starts anew in every call.

**6.9 When something does not converge.** The result is flagged, a counter goes up, and
the pair falls back in a fixed way. There is no silent "no contact" and no
unbounded loop (AT-06-03).

| What | What the caller gets | Counted in |
|---|---|---|
| GJK at `GJK_MAX_ITER`, in its first search or in its second (6.3) | its last simplex's closest points: points of the two shapes, so the distance is never too small; `IterationLimit`, or `limit_hit` | `distance` |
| EPA at a limit, or its check fails | the result of SAT. No mark, because the answer is not worse | `fallback` |
| a cast at `TOI_MAX_ITER` | `IterationLimit`, and a part of the motion up to which the shapes do not touch | `cast` |
| a number that is no number (6.11) | `BadInput` | `bad_input` |

That a second search was needed is not in the table: its answer has the proof, or it is the first row.

**6.10 Degenerate cases covered by AT-06-01:** just touching (distance 0: `Overlapping`
with depth 0); containment (6.8, and 6.4 for two boxes, find the nearest way out); parallel edges (6.4);
needles and plates (aspect up to 50); size ratio up to 1e3; far from the origin: contact
points are computed in the frame of body A and stored relative to each body's centre
(the fix described by [Solver2D], VERIFIED in Phase 0).

**What holds beyond the sizes of AT-06-01 (D-062).** Boxes, hulls and capsules of 0.3 mm to 100 m against each
other, as thin as 1 to 1,000, with gaps of 1e-11 m to 1 cm and corners, edges and faces that meet, judged with
numbers of 32 digits (unit tests in `narrow/again/tests.rs`; RUN with 1,000,000 pairs and 1,000,000 casts):
- every `Separated` has its proof, and its distance is never above the true one by more than the proof allows; of
  needles it can be less, by 1.1e-9 of the size at the most;
- no search of a pair stopped at its limit, and no pair was said to touch that was apart by more than 1e-10 of its
  size (more pairs show a little more: the first of the limits below);
- no hit is late. When the shapes touch they overlap along the normal of the hit by no more than 1e-3 of the
  smaller one, or by less than 4e-6 of the larger one;
- 124 of the 1,000,000 casts stopped at `TOI_MAX_ITER`, and said so.

**Limits that were measured, and that stay:**
- **A touch that is none, by some nanometres.** "Touch" is meant to be 1e-12 of the size (14). Of 4,000,000 hard pairs
  with gaps of 1e-11 m to 1e-6 m 115 were said to touch and were farther apart than that: 14 by more than 1e-11 of
  their size, 2 by more than 1e-10, the most 1.6e-10 (4.9 nm, shapes of 0.2 mm and 21 m); in metres the most was
  7.3 nm. One hit of a cast was called a touch 11 nm early, 4.2e-10 of the size. An `f32` position is no better than
  6e-8 of its size (RUN, Phase 6 fix run; the search before D-062 has the same worst cases; the reason is in 6.3).
- **A small shape thrown far.** Of casts of a 0.2 mm shape over 100 m, about 3 in 1,000 end at the 20 rounds
  of `TOI_MAX_ITER`: `IterationLimit`, counted, with a part of the motion that is not late (RUN: 205 of 70,000
  in the gate review and again in the fix run with the same seeds, 129 of 40,000 with a new one).
- **Sizes of 10,000 to 1.** An `f32` normal is good to 6e-8, and the direction of a search to about 1e-6 rad. Over
  a face of 100 m that is 0.1 mm, and the small shape may be 1 mm. So the direction is right, and along it the
  small shape can be out by more than 0.1% of its own size, though by less than 4e-6 of the large one: 122 of
  3,000,000 hard contacts, by 0.9% of its size at the most, and 103 of 880,000 hard casts, by 0.5% at the most
  (RUN, Phase 6 fix run, with the oracle of the gate review, its seeds and a new one; the review had 83 of
  2,000,000 and 87 of 560,000).
- **Two long, thin capsules whose axes cross** within some 1e-11 of their size are taken as axes that touch, and
  their direction is off by about 1e-5 rad. One pair of 3,000,000: 15 m and 7 m long, 2 cm thick; along the
  direction given they overlap by 0.23 mm more than along the best one (RUN, Phase 6 fix run).
- **Two boxes whose edges cross at less than 1e-6 rad** (6.4; K32, D-064): `penetration` and `contact` said "touching"
  for 37,378 of 299,828 such pairs that were apart, by 1.29e-6 m and 1.5e-7 of the size of the pair at the most, and
  `distance` was right for every one (RUN, Phase 6 gate review 2).

**6.11 Numbers that are refused (D-058, F9).** `distance`, `penetration`, `contact` and `cast` look at
their numbers before anything else. The answer is the named error `BadInput`, and
`LimitHits::bad_input` goes up by one, if
- a position, a rotation, a size, a motion or a margin is NaN or infinite;
- a rotation has length zero (dividing by it gives NaN);
- a size is not one of a shape (zero or below; a capsule may have half height 0), or a margin is
  below zero (minus zero is zero);
- the two shapes and the motion together reach over more than an `f32` holds:
  `|x_B - x_A|` plus the reach of both shapes plus the length of the motion is above `f32::MAX`.

**Never a panic, never "apart", never a contact.** An answer would have to be one of these, and a caller
could not tell it from a real one. A hull whose asset is not there gives `NoAsset`; if both are
wrong, `BadInput` comes first. No limit is lowered for numbers that are merely large: up to the last
line above there is an answer. `World` never passes such numbers on, because its own calls refuse
them first (AT-03-10); this is the second lock, for whoever calls the functions directly. AT-06-03
asks for all of it.

## 7. Static meshes and compounds

**Written anew in the Phase 7 plan run (2026-12-30; D-065, decided in D-066). Its fix run (2026-12-31; D-067) made it
clearer and repaired it at four places: the closed vertex in 7.2, and rules 4, 5 and 7 of 7.3.** The old edge rule
(`git show 802c732:docs/spec/MATH.md`, 7.2) called edges within `MESH_EDGE_ANGLE` flat, and turned or clamped
normals. Tried on 720 placements a level, it lost needed contacts at ridges, stairs and borders and pushed with
normals that no surface there has (`docs/phases/phase-07/PLAN.md` 4.3). The rules below were tried in a throwaway
engine that passes the tests of Phase 7.

**7.1 Mesh.** An immutable asset, a function of the positions alone:

1. *Vertices.* Vertices at the same position are one, whatever their numbers (-0 is 0). They are numbered in the
   order of their coordinates, and only those that a triangle which stays has: one that no triangle uses, or only one
   that is left out, gets no number, or it would move the names of the others.
2. *Triangles.* Counter-clockwise seen from the front, right-handed. Each starts at its lowest vertex. Left out and
   reported: a triangle whose height is at most 2^-22 of its largest coordinate (two steps of an `f32`: it has no
   normal), and one that is there already with the same winding.
3. *The tree.* Median split on the axis on which the middles spread most, ties by the vertices, leaves of up to 4. The
   triangles are numbered in the order of the leaves; the host's number is kept beside it. So nothing but that number
   depends on the order in which the host lists them.
4. *Neighbours.* The sides are sorted by their two vertices. Two triangles that have an edge in opposite directions
   are neighbours. At an edge of three or more the triangles are taken in their order around it, and two are neighbours
   if they look at each other across the space between them. Of triangles that lie on one another there (to 1e-6 of a
   quarter turn) the one that looks backwards in this order comes first: so the two sides of one sheet are back to back
   and not face to face. No hash map.
5. *Classes.* An edge is **flat** if the far corner of the one triangle lies in the plane of the other, to 1e-5 of its
   distance from the edge plus 2^-22 of the largest coordinate; else **hollow** (concave) or a **ridge** (convex); with
   no neighbour, **open**. Each triangle asks this of its own plane and of the neighbour's far corner; the coordinates
   are those of that corner and of an end of the edge. If the two answers differ, the bend is at the limit and either
   class is right. A pair that is folded back on itself, with both far corners on one side of the edge, is a ridge, and
   not flat. 1e-5 is above what the rounding of a corner to `f32` does to a triangle of a game's size
   and far below any bend that is meant.

A triangle is **one-sided**: it holds a shape only if the shape's centre of mass is in front of its plane, or within
2^-20 of the largest number in that test (so that a shape put with its middle exactly on the ground is held). These
numbers are the height of this triangle's plane over the origin of the frame that the test is made in, the coordinates
of the centre there, and how far the shape reaches from its own origin; no other triangle has a say.

**7.2 The edge rule.** A contact with a surface has a normal `n` that points out of it: near the contact point the whole
surface lies behind the plane with that normal. So `n` is **permitted** at a feature of a triangle if

    n . w <= 1e-4 |w|        for every direction w in which the surface goes on from that feature

- at an *edge*: `w` runs to the two far corners, square to the edge, and `n . (N1 + N2) >= 0`, the side on which the
  surface is seen. (The cone of an edge is Baerentzen and Aanaes, "Signed distance computation using the angle weighted
  pseudonormal", 2005. The test by the directions of the surface is my own: it needs no angle and no arc.)
- at a *vertex*: `w` runs along every edge around it and to every far corner. If the triangles close around it, `n` also
  has to point to the side that is seen: `n . S >= 0`, with `S` the sum of their normals, each times the angle that its
  triangle has at the vertex (the pseudonormal of the same paper). Without this the closed end of a valley permits a
  normal out of its back, because all its edges fall away from there too. If they do not close (a border), there is no
  such condition: at the corner of an open sheet a right normal can point against that sum.
- a *flat* or a *hollow* edge, and a vertex with one plane all around, permit nothing but the normals of the triangles.
- at an *open* border: `w` runs over the triangle's own corners, and over every other triangle that is within 0.1 mm of
  the point. So a T-junction, or two borders that nearly meet, count as the surface they look like. That goes for the side
  that is seen too. If no side there is free, that is if along *every* open side of these triangles that passes within
  0.1 mm of the point (near a corner that can be two of one triangle) another triangle has a side that runs the other way,
  within 0.1 mm of it before the point and behind it, then the triangles close around the point, and `n . S >= 0` is asked
  as at a vertex; a triangle that has the point on a side counts with half a turn, one that has it in its middle with a
  whole one. A floor and a wall that meet without common corners are the usual case: all
  of both falls away from the back of their line, and a way out there would lead through the wall (D-067).

If the nearest point of an apart pair, or the least axis of an overlapping one, is not permitted, the triangle's own
normal is taken. **No contact is turned or clamped, and none is taken away before another one has its place:** a
triangle's face contact has only the points that are over the triangle, and what is over its neighbour is that one's.

**7.3 The contact of a shape with a mesh.**

1. *Which triangles.* Those that the tree finds for the shape's box plus the margin. If the shape is deeper than the
   margin through the plane of a triangle that it is in front of, the box is made larger by that way along the normal and
   the tree is asked once more: the triangle straight over the deep end of a thin shape that stands at a slant is not in
   the shape's own box.
2. *Apart from the triangle:* the direction to the nearest point (6.3), if permitted, else the face. A triangle farther
   away than the margin gives nothing by this rule, but it can still hold a point that is deep below it (rule 4).
3. *In the triangle:* the least depth over the axes of 6.4 that are permitted, where the two features meet along the
   axis (else the shape is free before it has gone the whole way), and where the way does not carry the centre of mass
   from the front of a triangle at that feature to behind it. At that feature are the triangles of the edge or the vertex,
   and at an open border also each other one that is within 0.1 mm of all points of the contact, also one that is wound
   the other way. (A capsule whose axis passes beside the triangle is not
   asked that: it goes the way of rule 2, farther off the triangle, and its axis never goes through the surface.) An axis
   whose place on the mesh is a flat seam, or a corner with one plane all around, is none, whether it comes from the
   triangle or from a face of the shape. As in 6.4 the triangle's face is preferred to all others by 5% and 0.1 mm, and a
   face of the shape to a pair of edges by the same. In this comparison the depth of the triangle's face is that of an
   axis: how far the *whole* shape reaches behind the plane, not only what of it is over the triangle.
4. *Points.*
   - *Of a face:* as 6.5, over the triangle. A point below the face counts if the shape meets the triangle, or if the line
     from the point to the centre of mass goes through that plane at a place that is reached over flat edges. So a
     triangle that the shape does not meet can have a point: a corner that came there through this plane. A T-junction, or
     two borders that nearly meet, are no edge and are passed all the same, as in 7.2: it is enough that a triangle with the
     same normal, to 1 degree, is within 0.1 mm of that place.
   - *The deepest place.* The place of the triangle below which the shape reaches deepest along the normal is always one of
     the points, if none of the others is as deep. 6.5 alone can miss it: a ball beside the triangle has no point under
     its middle there, the round end of a capsule bulges over the border beside its axis, and of a long box at a slant
     the one incident face can be the far end. For a ball the place is the one nearest to its middle; for a capsule it is
     at an end of the axis, at a corner, or on a side; for a box or a hull it is a corner of what one of its faces that look
     down has over the triangle. So a shape that is moved by the depth of a face contact along the normal is clear of
     that triangle.
   - *Left to the neighbour:* a point on a flat seam, or on a corner with one plane all around. The shape's own corners and
     the borders of the plane have it. If the deepest place is such a point, and no contact of this plane is as deep in
     the end (the neighbour pushes another way), the triangle is asked again and keeps it.
   - *Of an edge or a vertex:* one point, or the two ends of what the shape and the edge share if a face of the shape or a
     capsule lies along the edge, to the angles of 6.5.
5. *Left out:* from the shallowest contact to the deepest, one is left out if the shape, moved along a shallower one
   that stays, is clear of its triangle, and that way is shorter by more than the 5% and the 0.1 mm of rule 3. The depth
   of a contact is here, and in rule 6, that of its deepest point. *Clear of its triangle* means that the triangle would
   have no point below it any more by rule 4, its deepest place on a flat seam included; that the shape does not meet it
   is not enough, and that a plane parts the two is not needed. It is asked a micrometre farther than the depth: at the
   depth itself the shape touches, and rounding would decide.
6. *Merged:* the deepest contact takes with it all whose normals are within 1 degree of its own; then the deepest that
   is left; and so on. The points of one group become at most four by 6.6. So a shape on a flat floor of any number of
   triangles has one contact of at most four points.
7. *The net.* If the rules leave a shape that is in a triangle, and in front of it, without any contact, each triangle
   that it is in and in front of answers with **its own normal and never with another one**, with all points of rule 4 and
   none left to a neighbour. That is counted (`LimitHits::fallback`). No other normal is right there: no rule permits one.
   It is a second lock, and **no scene reaches it**: a shape that is in a triangle has a place over it that is not above
   its plane, so by rule 4 the triangle has its deepest place as a point, and if that was left to a neighbour that has
   nothing as deep, it gets it back; rule 3 can only put an edge contact in the place of the face; and rule 5 leaves one
   out only for another that stays. So the count is 0, and a count above 0 says that rule 3, 4 or 5 is built wrong
   (AT-07-06 asks for the 0; D-067).

**Names.** A contact with a mesh is `(A, B, child)`: `child` is the lowest number of a plane, an edge or a vertex of the
mesh that made one of its parts, and no two contacts of a pair have the same. The three kinds have number spaces that do
not overlap, planes below edges below vertices; where two contacts would have the same number, the later one (in the
order of rule 6) takes the next free one above. Which numbers they are is the engine's business: no test reads them, only
that they stay and differ. A point is named by two numbers, `feature` and `part`: the corner of the shape and `part` 0; or
"a vertex of the mesh" and 1 + its number; or the shape's edge and 1 + the number of the mesh's edge. The deepest place of
a round shape beside a triangle has the name of an edge from the lower end of its axis to itself. No number is that of a
triangle under the shape, so names stay when a shape slides over a seam. Between convex shapes `child` and `part` are 0.

**What it does not do.** A shape whose centre of mass is behind a surface is not held by it, and that plane has no end: a
plank that hangs over the open border of a sheet is let go as soon as its centre is below the plane of the sheet (K38). A
shape that is deep in a sheet or a ridge smaller than itself can have least ways out that are opposed, each of them
permitted at its own border: its contacts then push against each other and hold it where it is (K37). Where a hollow edge
ends at an open border, a box that is a millimetre or less in the one side, and touches the line within a millimetre of that
end, can get a contact that is up to a centimetre deep: its short way out rises into the other side, 7.2 does not permit it,
and the next one answers, the face or the way over the rim, where it is deepest (K39). A shape that is deeper in a ridge than
its triangles are large can need several ticks to come out (seen: 110 and 126 answers for two hulls that were 12 and
50 cm deep in stairs of 5 cm triangles). Two meshes, or a mesh and a box, side by side do not know each other's edges (7.6), and
two meshes have no contact with each other at all.

**7.4 The bound** is AT-07-02's: height within 1 mm and speed within 1% of the same motion on one flat box. It is
judged in Phase 8 (D-064); Phase 7 judges the contacts (AT-07-06).

**7.5 Compounds.** A body may carry several shapes, each with its own pose in the body frame. Each shape is its own
broad-phase entry. Mass comes from 4.4; a mesh has none, and a dynamic body cannot carry one. Shapes of one body never
collide with each other. The box of a mesh on a body that is turned may be the box of the mesh's own box: larger than the
triangles need, never smaller.

**7.6 Seams between shapes.** The edge rule sees one mesh. Where two shapes stand side by side, a body that crosses can
get the normal of the side of the second one. That is a known limit of Phase 7; joining the pieces into one mesh before
they are registered removes it.

## 8. The solver

The solver is **not chosen**. 8.7 is the plan that chooses it at gate G8.1. Sections 8.1
to 8.6 describe the leading hypothesis, Soft Step (BRIEF 5.6.4), in enough detail to
build its prototype. They are [PROPOSED] as a whole.

**8.1 A velocity constraint.** One row has a Jacobian `J`; the constraint speed is
`v_c = J v`; the inverse effective mass is `k = J M^-1 J^T`. For a contact normal `n` at
offsets `r_A`, `r_B` from the centres of mass:

    v_c = n . (v_B + w_B x r_B - v_A - w_A x r_A)
    k   = 1/m_A + 1/m_B + (r_A x n) . I_A^-1 (r_A x n) + (r_B x n) . I_B^-1 (r_B x n)

An impulse `j` along the row changes velocities by `M^-1 J^T j`. The **accumulated**
impulse is clamped, not the increment ([Solver2D], VERIFIED in Phase 0).

**8.2 Soft constraints.** A constraint with position error `C` is treated as a spring and
damper with frequency `f` (`w = 2 pi f`) and damping ratio `z`, stepped implicitly:

    a1 = 2 z + h w,  a2 = h w a1,  a3 = 1 / (1 + a2)
    bias_rate = w / a1,   mass_scale = a2 a3,   impulse_scale = a3
    dj = -(mass_scale / k) (v_c + bias_rate C) - impulse_scale j_accumulated

VERIFIED: these are the lines of `b2MakeSoft` in Box2D v3 (`src/solver.h`, opened
2026-12-02). DERIVED: check script G solves the implicit spring-damper step directly for
500 random cases and gets the same impulse to 2e-13, also when reached in three passes.

**8.3 How deep a soft contact rests.** In steady state the formula above gives
(DERIVED; check script G, 40 random cases to 5e-15):

    depth = F k / w^2          (F = the force the row carries, k from 8.1)

For cubes: a cube on the ground with `N` cubes' weight on its four corner points rests
`N g / w^2` deep. A cube on another cube under `N` cubes' weight rests `2 N g / w^2` deep.
(Check script G computes a corner's `k` from 8.1, `4 / m` against the ground and so `8 / m`
between two cubes, and runs four coupled corner rows to `N g / w^2` within 2.4e-15. The
first text cited the script for these cases when it held only a one-row model: review
finding R15.)

Joints are soft rows too (11.1), so they sag by the same formula (review finding R12; the
first text applied it to contacts only). In a hanging chain, joint `i` carries the weight
below it, with `k = 1 / m_a + 1 / m_b`, or `1 / m` for the joint to the world. Check
script G gives the numbers and a one-dimensional chain model that settles at them
(1.8e-15).

| Case | 30 Hz | 60 Hz | 120 Hz |
|---|---|---|---|
| one box on the ground | 0.28 mm | 0.07 mm | 0.02 mm |
| ground contact under a 15-box stack | 4.14 mm | 1.04 mm | 0.26 mm |
| lowest box-on-box contact in that stack | 7.73 mm | 1.93 mm | 0.48 mm |
| 1,600 N grab press on a 20 kg box | 2.25 mm | 0.56 mm | 0.14 mm |
| second joint of a 10-body chain, last body 10 times heavier | 9.94 mm | 2.48 mm | 0.62 mm |
| the same, last body 100 times heavier | 59.64 mm | 14.91 mm | 3.73 mm |
| the same, last body 1,000 times heavier | 556.6 mm | 139.15 mm | 34.79 mm |

The column is the frequency of the row in question: `CONTACT_HERTZ` for the contact rows
(proposed default 30 Hz), the joint frequency of 11.1 for the joint rows (proposed default
60 Hz). `LINEAR_SLOP` adds to the contact rows only. **For joints:** AT-12-02 allows 5 mm
at 10:1 and 20 mm at 100:1, so at 60 Hz the sag alone uses 2.48 mm and 14.91 mm of them
before any motion and before lever arms, which add more; at 1,000:1 it is 139 mm, so that
ratio is expected to be the first that fails. KT-3 part D at the defaults is
2.25 + 2 = 4.25 mm of its 5 mm before anything moves.

**Consequence:** AT-09-01 (10 mm) and KT-3 part D (5 mm) can
be met only if slop plus this depth stays under the limit. With 30 Hz softness and 2 mm
slop the stack is at 9.7 mm: no margin. So either the contact frequency rises toward
60 Hz (which needs substeps of 240 Hz or faster to stay stable: INFERENCE; Box2D limits
the contact frequency to a quarter of the substep rate, UNVERIFIED, from memory), or the
limit is missed and reported. The prototypes decide (8.7, scene 1).
**Depth is not the only thing softness costs a stack: open point O-5 (fix run 5;
unreviewed (fix run 5)).** In a model of the 15-box stack the stack does not stand at
30 Hz. It leans and falls, because every interface is a hinge with the spring stiffness
above. The numbers are in 8.7 under scene 1. No value of this section was changed.

**8.4 The contact row.** Per manifold point: anchors stored in each body's frame; each
substep the separation is recomputed from the current poses,
`s = n . ((x_B + R_B r_B) - (x_A + R_A r_A)) + s_adjust`.
- `s > 0` (not touching yet): `bias = s / h`, rigid. The bodies may close the gap this
  substep and no more. This is the speculative contact (10.1).
- `s <= 0`: `bias = max(bias_rate (s + LINEAR_SLOP), -PUSH_OUT_SPEED)`, soft.
- `j_n >= 0` always.

**Round shapes (fix run, review finding R13; unreviewed).** For a sphere, and for the
round side and ends of a capsule, the anchor stored in the body's frame is the **centre of
the round part** (the sphere's centre; the nearest point of the capsule's axis), and the
radius is added along the normal:

    s = n . (c_B - c_A) - rad_A - rad_B + s_adjust        (rad = 0 for a flat or sharp feature)

The lever arm of the impulse is still the contact point, the centre moved by the radius
along the normal. Reason: the point of a ball's surface that touched at the start of the
tick is not where the ball touches after it has turned. With the anchor fixed on the
surface, a ball of radius 0.1 m rolling at 3 m/s would read a gap of 0.78, 3.1, 6.9 and
12.2 mm over the four substeps (`r (1 - cos(w h k))`; check script G), carry no load, and
fall until the gap closes. AT-08-01 and AT-08-02 reach 143 to 214 rad/s, which is 0.6 to
0.9 rad per substep. With the centre as the anchor the error is zero: a ball's centre does
not move when the ball turns. Boxes and hulls keep anchors fixed in the body, because
their contact features do turn with them. This rule is my own [PROPOSED]; the review says
Box2D stores anchors fixed in the body for every shape (UNVERIFIED by me). **Risk kept:**
the size of the fall was the review's estimate, not a result of mine; AT-08-02 now bounds
the height of a rolling ball, so a wrong anchor fails a test.
(One digit corrected in fix run 6; unreviewed (fix run 6): the third gap read 7.0 mm.
The formula gives 6.949 mm. The check script compared nothing with this sentence until
review 4's finding m5 had its check made real; the check then failed on that digit. The
rule of this section is unchanged.)

**8.5 Order of one tick's solve** (after [Solver2D]'s Soft Step, VERIFIED in Phase 0):
prepare joints and contacts; then for each of `n_sub` substeps: integrate velocities
(3.1, 3.5); warm start (apply last accumulated impulses); solve joints, then contacts,
with bias; integrate positions (3.2, 3.3); relax (solve again with no bias and rigid
rows). After the substeps: restitution (9.6); store impulses in the manifolds.
Constraints are visited in ascending joint index, then ascending manifold key, then point
index: one fixed order.

**8.6 Defaults [PROPOSED until G8.1]:** tick 1/60 s; `n_sub = 4`; one solve pass and one
relax pass per substep; values of section 1. Rapier's default is 4 solver iterations
(VERIFIED, Rapier 0.36 docs); Jolt's is 10 velocity and 2 position steps (VERIFIED,
`PhysicsSettings.h`). They are not comparable one to one.
**What one pass per substep does to a hard push: open point O-4 (fix run 3; unreviewed
(fix run 3); check script T, a model of AT-10-08's scene in three dimensions, no
engine).** A kinematic plate at 1 to 20 m/s hits a resting body square on, with no
restitution. A sphere leaves at the plate's speed, as in one dimension. A box, a capsule
and a hull leave faster than the plate in 306 of 900 modelled cases, by up to 2.15 m/s
(1.156 of the plate's speed), and spinning at up to 18.8 rad/s. Two causes were found
(INFERENCE, from the count beside each). (1) The warm start of 8.5 applies the stored
impulse again in every substep. After a hard push that impulse is large, and one pass
over the points of a manifold does not take all of it back: 107 of 300 with one pass
and no pass of 9.6. (2) The pass of 9.6 is run for a pair with restitution 0. It then
stops a point that has not touched yet, and it goes through the points once: 11 of 300
with 16 passes and that pass. With 64 passes per substep and no pass of 9.6 for such a
pair, 0 of 120 are outside AT-10-08's rule. (Fix run 5, unreviewed (fix run 5): those
are fix run 3's counts, with the friction rule of that run. The model uses 9.1, which
the user had replaced on 2026-12-04. With the rule as it is now: 306 of 900, by up to
2.20 m/s (1.156 of the plate's speed), spin up to 32.3 rad/s; 109 of 300 with one pass
and no pass of 9.6; 11 of 300 with 16 passes and that pass; still 0 of 120 with 64
passes and no pass of 9.6. The friction rule is not the cause of O-4.) **No rule of
8.4, 8.5, 8.6 or 9.6 was changed for this.** A change to the solver is the user's decision (CLAUDE.md rule 13),
the work counts and the passes are fixed in 8.7 for the comparison, and this is a
model. It is in `docs/phases/phase-01/NOTES.md`.

**8.7 The solver comparison plan (gate G1.2). Criteria fixed now, before any prototype.**

**Changed in the fix run (review finding R10; unreviewed (fix run)).** The first text left
each candidate's own settings free, took its cost budget and its tie rule from Soft Step,
ranked one scene on a higher-is-better number and one on two numbers, and did not say what
happens if Soft Step fails a hurdle. Those five points are fixed below. No prototype
exists and no number of any candidate has been seen.

- **Candidates.** (S) Soft Step: substeps, warm start, soft contacts, relax. (P)
  Sequential impulse (PGS) with warm start and split impulse for overlap. (X) Substepped
  XPBD. AVBD gets a prototype only if the three are done and time remains; its result
  would be reported and could not win by default (BRIEF 5.6.7).
- **Same for all:** this document's narrow-phase and manifolds; the friction rule of 9.1
  to 9.3 (two tangents, one limit on the vector; wording changed in fix run 2 with 9.1,
  unreviewed (fix run 2)); the restitution rule of 9.6; `LINEAR_SLOP`, `PUSH_OUT_SPEED` and
  `RESTITUTION_SPEED`; `f32`; one thread; release build; your machine (D-003).
- **Each candidate's own settings, fixed now.** Every setting is either fixed at one
  value, or it is the candidate's one tuned setting, which takes exactly the four values
  listed. Nothing else may be changed once any prototype has produced a number.

| Candidate | Fixed | The tuned setting (four values) | Work count, chosen from |
|---|---|---|---|
| S | damping ratio 10; one solve and one relax pass per substep; warm start | contact frequency: 20, 30, 45, 60 Hz | substeps: 2, 3, 4, 6, 8 |
| P | warm start; overlap removed by split impulse (a correction speed that never enters the real velocity), at most `PUSH_OUT_SPEED`; no substeps | share of the overlap beyond the slop removed per tick: 0.1, 0.2, 0.4, 0.8 | iterations: 4, 6, 8, 12, 16 |
| X | one position pass per substep; velocity from the position change; friction and restitution in a velocity pass as in [XPBD bodies]; no warm start (the method has none) | contact compliance: 0, 1e-8, 1e-7, 1e-6 m/N | substeps: 2, 3, 4, 6, 8 |

  Where the values come from. S: 30 Hz and ratio 10 are Box2D v3's defaults (VERIFIED);
  the others bracket 30 Hz, and 60 Hz is a quarter of the 240 Hz substep rate (the limit
  Box2D is said to apply: UNVERIFIED, from memory). P: 0.2 is the usual Baumgarte factor
  (UNVERIFIED, from memory); the others are factors of two around it. X: 0 is the rigid
  contact of [XPBD bodies] (UNVERIFIED: not re-opened for this); the others are my own
  choice (at 1e-6 m/N a 200 N load sinks 0.2 mm). The lists are short on purpose: four
  values each is the whole tuning budget, and it is the same for all three.
- **Equal cost: an absolute budget.** The budget is **4 ms** for the solve stage
  (`ARCHITECTURE.md` 5, stage 5) at the median on scene 9. [PROPOSED; own choice: half of
  the 8 ms that BRIEF section 8 gives as the goal for a whole tick with 1,000 awake
  bodies.] Each candidate runs with the **largest** work count of its list whose median is
  inside the budget. The count is found once, with the candidate's second listed value,
  and then frozen for every scene and every value. No candidate sets the budget, and
  Soft Step can fail it like the others.
- **One value for all scenes.** Each candidate is run with each of its four values on
  every scene: 12 result sets, all reported. A candidate's **chosen value** is the one with
  the lowest sum of ranks among its own four values on scenes 1 to 8 (ranked as below),
  taken from the values that clear every hurdle; a tie goes to the value listed first.
  There is no value per scene.
- **Scenes and what is measured.** The first measure of scenes 1 to 8 is the ranked one,
  and for every one of them **lower is better**. Anything after it is reported, not
  ranked.

| # | Scene | Ranked measure (lower is better); then what is only reported |
|---|---|---|
| 1 | 15-box stack (AT-09-01) | largest drift over 1,000 ticks; largest overlap |
| 2 | pyramid, 20 boxes at the base (210) | ticks until every speed stays under 0.01 m/s for 60 ticks (cap 1,800) |
| 3 | heavy box on a light one, 10:1 and 100:1 | largest overlap; settles or not |
| 4 | chain of 10 links, last one 100 times heavier | joint separation after 2 s |
| 5 | box on inclines (AT-08-03 ranges, 50 cases) | creep at rest in 5 s; error of sliding acceleration |
| 6 | bounce (AT-08-06 ranges, 50 cases) | share of cases outside the tolerance |
| 7 | ragdoll created inside a wall (AT-12-03, 50 poses) | top speed; time until joint error is under 5 mm |
| 8 | KT-2 (n 10 and 20, K 1 and 6) | largest error with warm starting kept; the same with the cache cleared at each correction is reported, not ranked |
| 9 | 1,000 awake bodies in a pile | not ranked: median and 99th percentile of the solve stage and of the whole step (the budget) |
| 10 | every scene run twice | not ranked: bit-identical or not (a hurdle) |

- **Hurdles.** A value that fails any one is out, and a candidate with no value left is
  out, **Soft Step included**: no NaN and no body above 100 m/s in any scene; scene 1 drift
  under 2 mm and overlap at most 10 mm; scene 5 creep under 1 mm and acceleration error
  under 2%; scene 10 identical; scene 9 inside the budget at the smallest work count of
  the list. (On paper, 8.3 puts Soft Step's scene-1 overlap at 19.4, 9.73, 5.44 and 3.93 mm
  for its four frequencies: check script G. So its 20 Hz value should fail and its 30 Hz
  value has 0.27 mm of room. That is arithmetic, not a result.)
  Scene 5 checked again in fix run 2 (review 2, finding N1; unreviewed (fix run 2); check
  script R, a model of Soft Step at 30 Hz and 4 substeps, 50 cases, no engine). The
  sliding half of the hurdle: 11 of 27 slide cases outside 2% with the friction rule of
  the fix run before, 0 of 27 with 9.1 as it is now. The resting half: 1 of 23 stay
  cases slides away, with the old rule and with 9.1 alike. That is O-1 in
  `docs/phases/phase-01/NOTES.md`, open. As the hurdle and 9.1 to 9.3 stand, the model
  says Soft Step would fail it on that case.
  Scene 5 checked again in fix run 3 (open point O-1; unreviewed (fix run 3); the same
  model and the same 50 cases). Scene 5 is AT-08-03's scene, so it takes what AT-08-03
  now states: each box starts `LINEAR_SLOP` deep, the first 0.5 s are settling, creep is
  the larger of the move in the settling and the move in the 5 s after it, and the
  acceleration is measured from 0.5 s to 2 s. **No hurdle value changed**: 1 mm and 2%.
  With 9.3 as it reads now the same 1 of 23 stay cases still slides away (slope 47.9
  degrees, `tan = 0.90 mu_s`, `mu_k = 0.85 mu_s`), and 0 of 27 slide cases are outside
  2%. With option (b) of D-018, which is not adopted, 0 of 23. So the sentence above
  stands: on this model Soft Step would fail scene 5's hurdle on that one case.
  Scene 5 checked again in fix run 5 (review 3, finding M1; the user's decision D-022;
  unreviewed (fix run 5); check script U, the same model and the same 50 cases). That
  one case is the review's case [44]: with the rule of fix runs 2 to 4 it moves
  15.479 mm in the settling and 4864.203 mm after it. The user had 9.1 rewritten with
  option (b), which the lines above call "not adopted". With 9.1 as it is now: 0 of 23
  stay cases and 0 of 27 slide cases are outside the hurdle, and case [44] moves
  0.306 mm and 0.010 mm. **No hurdle value changed.** On this model Soft Step clears
  scene 5's hurdle with these 50 cases. That is a model of 50 cases and not a result:
  in the dense sweep of 9.1 a few of the tallest boxes near the end of the stay range
  still fail at 60 Hz.
  Scene 1 looked at in fix run 5 (the user's order for a resting stack case; unreviewed
  (fix run 5); check script U, `stack_run`: cubes on four corner points per interface;
  a model that this run wrote, no engine). **New open point O-5.** With Soft Step at
  30 Hz and 4 substeps, 8 and 10 cubes of 0.5 m rest inside the hurdle's numbers (10
  cubes: 0.11 mm of drift, 7.2 mm of overlap). 12 cubes creep 15 mm in the 1,000 ticks.
  13 and 15 cubes fall over, with the friction rule of 9.1 as it is now and with the
  one before it alike, so friction is not the cause. INFERENCE, from a statics estimate
  that is apart from the model (`stack_stable` in the script): the contact points of an
  interface are springs of the stiffness of 8.3, so the interface is a soft hinge, and
  a stack of 0.5 m cubes buckles above 9, 12, 15 and 19 cubes at Soft Step's four
  contact frequencies of 20, 30, 45 and 60 Hz. The sentence above that the 30 Hz value
  "has 0.27 mm of room" is arithmetic for the depth alone. It did not ask whether the
  stack stands. The 15 cubes were also run in the model at 45 and at 60 Hz: they do not
  fall and stay under 10 mm deep, and they still move 5.8 mm and 20.4 mm in the
  1,000 ticks, more than the hurdle's 2 mm. The estimate explains the falls and not
  this movement. 20 Hz was not run. So in this model no value of Soft Step's list that
  was run lets the 15 cubes clear scene 1's hurdle.
  **Nothing was changed for it:** no hurdle, no list of values, no setting. The
  prototypes of scene 1 will show it or not. It is the user's to decide whether
  anything is done before them.
- **Ranking** among the candidates left, each with its chosen value: on each of scenes 1
  to 8 they are ranked on the ranked measure. Values are sorted from best to worst, and a
  value shares the rank of the one before it when it is within 10% of the best value that
  has that rank. The lowest sum of ranks wins.
- **Tie rule.** If the two lowest sums are equal, the candidate with the lower solve-stage
  median on scene 9 wins. If that is equal too: S, then P, then X, the order of
  BRIEF 5.6.4. (The first text gave Soft Step the win whenever it was within 10% of the
  best. That is removed: it let the favourite win while behind.)
- **If Soft Step is out, or does not win:** the winner is recorded in DECISIONS.md and
  sections 8.1 to 8.6 are rewritten for it before Phase 8 builds anything. No candidate is
  the reference.
- **If nothing clears the hurdles:** BLOCKED, with the numbers. No hurdle is moved, no
  value is added to a list, and no budget is changed after a number has been seen.
- **Reported:** every number for every candidate and every value, losers included, in
  DECISIONS.md.
- **What changes the leading choice** is therefore built in: another candidate having the
  lowest sum of ranks, or Soft Step failing a hurdle with all four values.
- Caution kept from BRIEF 5.6.4: [Solver2D]'s results are 2D. Its author says solver
  algorithms are not substantially different in 3D (VERIFIED in Phase 0). These scenes are
  the 3D check.
- **What I could not fix by rule:** how well each prototype is written. A careless
  prototype of P or X would lose for the wrong reason. The guard is that all three share
  everything outside the solve stage and that every number is reported; it is not a
  proof of fairness.

## 9. Friction, restitution, materials

**9.1 Coulomb friction with two tangents.** At each contact point there are two tangents
`t1` and `t2 = n x t1` (9.2). The tangent impulse is one 2D vector `j_t = (j_1, j_2)`. Both
parts are solved together and limited together (the lines from `if |j*| <= L` on were
rewritten in fix run 5; unreviewed (fix run 5)):

    K_t = [ t1.K t1   t1.K t2 ]        K = the 3x3 point matrix of 11.2 for this contact point
          [ t1.K t2   t2.K t2 ]        v_t = (v.t1, v.t2), the relative velocity at the point

    s  = v_t - target             the slip as the row reads it now: after the warm start and
                                  after every impulse applied so far
    j* = j_t - K_t^-1 s           one 2x2 solve: the impulse that would stop the slip
    L  = mu j_n                   the limit (mu from 9.3; j_n as the normal row just left it)

    if |j*| <= L:                 j_t <- j*          inside the limit: the point sticks
    else:                         j_t <- the impulse of size L that opposes the slip it
                                         leaves behind: Coulomb's law for this one point

    The second line, written out. FRICTION_NEWTON_STEPS = 5. No test ends the steps early.

        u = j* / |j*|             ell = L / |j*|          so 0 <= ell < 1
        e = K_t u
        c = (1 - ell) / (u . K_t^-1 u)                    step 1, from the fixed start c = 0
        4 times:                                          steps 2 to 5
            w = (ell K_t + c I)^-1 e
            c = c + (|w| - 1) |w|^2 / (w . (ell K_t + c I)^-1 w)
        w = (ell K_t + c I)^-1 e
        j_t <- L w / |w|

The solve pass and the relax pass of a substep (8.5) both use this rule.

**Rewritten in fix run 5 (review 3, findings M1 and M2; the user's decision of
2026-12-04, D-022; unreviewed (fix run 5)).** What stood here before, in short. The first
fix run scaled the solved vector for every point over the limit, `j_t <- L j* / |j*|`.
Review 2 showed that this is not Coulomb's law (N1): for a cube's bottom corner
`K_t m = [[4, -1.5], [-1.5, 4]]`, the solved vector is 20.56 degrees off the slip, four
corners give `0.936 mu N`, and AT-08-04 failed in 54 of 63 modelled runs. Fix runs 2 to
4 had three branches: inside the limit `j*`; a sliding point `-L s / |s|`, against the
slip; any other point over the limit `L j* / |j*|`. That passed AT-08-04. It also said
that the third branch "is where branch 2 ends, not a second law". Review 3 showed that
this sentence is false (M2) and that the rule fails judged stay cases of AT-08-03 (M1).
Both were reproduced in check script R before anything was changed, on the rule as it
stood (it is kept there under the name `run4`): 6 of 40 stay cases with `tan / mu_s`
from 0.85 to 0.9 slide at 60 Hz and 6 of 40 at 120 Hz, at any `mu_k`; scene 5's case
[44] moves 4.86 m; and for a box point the third branch is up to 11 degrees off the
exact direction at `|j*|` under `2 L` and up to 38 degrees further over. The user then
replaced both branches at the limit by the exact law for one point, solved with a fixed
number of steps. That is option (b) of D-018, which fix runs 2 to 4 had modelled and not
taken.

- **Where the law comes from** (unreviewed (fix run 5))
  (DERIVED). After an impulse `j` the slip that is left is
  `s' = s + K_t (j - j_t) = K_t (j - j*)`. Coulomb's law at the limit asks for an impulse
  of size `L` against that slip: `j = -L s' / |s'|`. Write `a = |s'| / L`. Then
  `s' = -a j`, and so `(K_t + a I) j = K_t j*` with `a >= 0`. `|j|` falls steadily as `a`
  rises, from `|j*|` at `a = 0` toward 0, so when `|j*| > L` exactly one `a` gives
  `|j| = L`. That `a` is not zero, because the slip left is not zero. So `j` is along
  `j*` only where `K_t` is a multiple of the identity (a sphere, or a point under the
  centre of mass). For a box corner it is not. That is M2.
- **How it is solved** (unreviewed (fix run 5))
  (DERIVED; check script U). Divide by `|j*|`: with `u`, `ell` and
  `e` as above and `c = a ell`, `j = L w(c)` where `w(c) = (ell K_t + c I)^-1 e`, and
  the wanted `c` is the root of `|w(c)| = 1`. In `K_t`'s own axes, where it has the
  eigenvalues `k_1, k_2 > 0` and `e` the parts `e_1, e_2`,
  `1 / |w(c)| = (x_1^-2 + x_2^-2)^(-1/2)` with `x_i = (ell k_i + c) / |e_i|`. Each `x_i`
  is a rising straight line in `c`, and `(x_1^-2 + x_2^-2)^(-1/2)` is rising and concave
  in positive `x` (a power mean of order -2, up to a factor). So `1 / |w(c)|` is rising
  and concave. Newton's method on `1 / |w(c)| = 1` therefore never passes the root when
  it starts left of it: every tangent lies above the curve. `1 / |w(0)| = ell < 1`, so
  `c = 0` is left of the root. Each step moves `c` up and toward the root, and never
  past it. No bracket and no safeguard is needed. Step 1 has a closed form, because at
  `c = 0` `w = u / ell` and the slope is `u . K_t^-1 u`; it is written out above so
  that nothing divides by `ell` or by `L`. With 0 steps the result would be
  `L j* / |j*|`, the third branch of fix runs 2 to 4. Where `K_t = k I`, step 1 is
  already exact. Check script U, 44,000 random solves with 8 steps each, `K_t` up to a
  condition number of 10,000: no step made the direction worse, no iterate passed the
  root, `c` never fell. ("Never" is to rounding: the check counts a fall of more than
  1e-9 of `c`. Review 4, finding m3, measured the largest fall on 4,000 box points as
  5e-16 of the size of `ell K_t + c I`, and notes that a test relative to `c` alone
  flags rounding where `c` is tiny: fix run 6; unreviewed (fix run 6).)
  (At a condition number of 1,000,000 the root is reached to
  rounding within the 8 steps and `c` then moves by rounding: in 361 of 4,000 samples it
  falls by more than 1e-9 of itself, in double precision. `|w|` is never below 1 by
  more than rounding.)
- **What five steps leave** (unreviewed (fix run 5))
  [check script U; double precision; the worst of 4,000 random
  solves per row: any direction of `j*`, `|j*| / L` from 1.001 to 1e6]. The error is
  the angle between the rule's impulse and the exact one, in degrees. Its size is `L`
  in every row, to rounding, because the last line scales it. `kappa` is the condition
  number of `K_t`, its larger eigenvalue over its smaller one.
  **Every entry of the table is the largest value in N = 4,000 samples** (corrected in
  fix run 6, review 4 finding m3; unreviewed (fix run 6)). It is a sample maximum. It
  is not a bound, and no bound on the error after five steps is derived here. Up to
  `kappa` 100 another sample gives nearly the same number. From `kappa` 1,000 up the
  largest value moves with the sample; the lines under the table show by how much.

  | `kappa` | 0 steps (branch 3 of fix run 4) | 1 | 2 | 3 | 4 | **5** | 6 | 8 |
  |---|---|---|---|---|---|---|---|---|
  | 1 | rounding | rounding | rounding | rounding | rounding | **rounding** | rounding | rounding |
  | 1.5 | 11.5 | 0.103 | 2.0e-5 | 1.1e-12 | rounding | **rounding** | rounding | rounding |
  | 2.2 | 22 | 0.698 | 1.9e-3 | 1.8e-8 | rounding | **rounding** | rounding | rounding |
  | 4 | 36.9 | 3.17 | 6.9e-2 | 4.0e-5 | 1.5e-11 | **rounding** | rounding | rounding |
  | 7 | 48.6 | 7 | 0.452 | 2.4e-3 | 8.2e-8 | **rounding** | rounding | rounding |
  | 10 | 54.9 | 9.93 | 1.03 | 1.6e-2 | 4.0e-6 | **rounding** | rounding | rounding |
  | 16 | 61.9 | 14 | 2.33 | 9.5e-2 | 1.8e-4 | **6.8e-10** | rounding | rounding |
  | 30 | 69.3 | 19.3 | 4.94 | 0.46 | 5.8e-3 | **9.7e-7** | rounding | rounding |
  | 100 | 78.6 | 27.3 | 11.2 | 2.99 | 0.312 | **4.0e-3** | 6.8e-7 | 1.8e-12 |
  | 1,000 | 86.4 | 37.6 | 20.5 | 10.5 | 4.28 | **0.979** | 7.1e-2 | 3.1e-8 |
  | 10,000 | 88.8 | 42.1 | 25.2 | 14.4 | 8.28 | **4.29** | 1.71 | 2.0e-2 |
  | 1,000,000 | 89.6 | 42.9 | 27.1 | 17.2 | 10.5 | **5.89** | 2.69 | 0.618 |

  "rounding" stands for an angle under 1e-12 degrees.

  The column for five steps again, to show what a sample maximum is worth (fix run 6,
  review 4 finding m3; unreviewed (fix run 6)) [check script U; the last row is copied
  from review 4, which drew its own 4,000 samples with a 60-digit reference]:

  | Five steps, degrees | `kappa` 16 | 30 | 100 | 1,000 | 10,000 | 1,000,000 |
  |---|---|---|---|---|---|---|
  | largest in the table's 4,000 samples | 6.8e-10 | 9.7e-7 | 4.0e-3 | 0.979 | 4.29 | 5.89 |
  | largest in 20,000 samples (the table's and four more sets of 4,000) | 6.8e-10 | 1.1e-6 | 4.0e-3 | 1.09 | 4.29 | 7.22 |
  | largest in review 4's 4,000 samples | 6.84e-10 | 1.08e-6 | 3.84e-3 | 1.04 | 4.04 | **7.50** |

  At `kappa` 1,000,000 the five sets of 4,000 gave 5.89, 5.13, 7.22, 5.78 and 3.31
  degrees. The largest error anyone has found there is review 4's 7.5 degrees.

  The same operations in single precision [check script U, `friction_law_f32`: every
  operation rounded to `f32`, the reference in double]. Every entry is the largest in
  N = 1,500 samples for its row (fix run 6: said so; unreviewed (fix run 6)):

  | `kappa` | 3 steps | 4 | **5** | 6 | 8 |
  |---|---|---|---|---|---|
  | 1 | 6.0e-6 | 7.0e-6 | **7.0e-6** | 6.0e-6 | 7.0e-6 |
  | 2.2 | 1.2e-5 | 1.2e-5 | **1.2e-5** | 1.2e-5 | 1.2e-5 |
  | 7 | 2.3e-3 | 2.9e-5 | **2.2e-5** | 2.9e-5 | 2.9e-5 |
  | 16 | 9.1e-2 | 1.7e-4 | **6.5e-5** | 6.5e-5 | 6.5e-5 |
  | 30 | 4.9e-1 | 5.8e-3 | **1.4e-4** | 1.2e-4 | 1.4e-4 |
  | 100 | 2.8 | 3.0e-1 | **4.0e-3** | 4.7e-4 | 4.3e-4 |
  | 1,000 | 1.0e1 | 4.0 | **1.0** | 9.3e-2 | 1.0e-2 |

- **Why five is enough, and where it is not exact.** (unreviewed (fix run 5))
  - *Every box, for a contact point on or inside the box.* For a uniform box and a
    contact point `r` on its surface or inside it (`|r_i| <= h_i` in the box's axes),
    `e . K e = 1/m + sum_i (r x e)_i^2 / I_i` for a unit vector `e`. With half
    extents `(h_x, h_y, h_z)`: `(r x e)_x^2 <= (h_y^2 + h_z^2)(e_y^2 + e_z^2)` and
    `I_x = m (h_y^2 + h_z^2) / 3`, so the x term is at most `(3/m)(e_y^2 + e_z^2)`, and
    the three terms together at most `6/m`. So `1/m <= e . K e <= 7/m` in every direction,
    and `K_t`, a 2x2 cut of `K`, has `kappa <= 7` (DERIVED). For two boxes `K` is the
    sum of two such matrices and the bound is the same. The sample agrees: the largest
    `kappa` of 20,000 random box corners is 6.994. At `kappa` 7 five steps leave
    1e-13 degrees in double precision. In single precision four steps already reach
    the rounding of `f32` itself, so the fifth is a spare.
    **Corrected in fix run 6 (review 4, finding m2; unreviewed (fix run 6)).** This
    bullet read "Every box" and "a contact point `r` on its surface", with no word on
    points outside. The first step of the derivation needs `|r_i| <= h_i`: the point on
    or inside the box. A contact point's anchor need not be there. 6.5 keeps clipped
    points up to the pair margin above the reference face, so the anchor on the other
    box can lie up to `SPECULATIVE_MARGIN` (20 mm) outside it. **Outside, `kappa` is
    not bounded by 7.** Measured [check script U; 3,000 boxes per entry; the largest
    condition number of the 3x3 `K`, which no `K_t` of it can pass]: with a corner
    moved 20 mm out of a face, about 41 on boxes with sides of 1 to 5 cm (41.09; review
    4's own sample: 41.55), 10.9 on sides of 4 to 20 cm, 7.4 on sides of 20 cm to 1 m;
    with 2 mm out, 8.2 on the smallest boxes. With the face's own normal `K_t` reaches
    9.0 there. **Nothing physical changes:** at `kappa` 41.55 five steps leave at most
    2.0e-5 degrees (the largest in 20,000 samples; review 4: 1.7e-5 in 4,000), so the
    friction direction changes by under 1e-4 degrees there. And a point that is still
    apart usually carries `j_n = 0`, so its limit `L` is 0 and it has no friction
    (INFERENCE, review 4's).
  - *The other single bodies sampled:* 15.97 at a vertex of 8,000 random tetrahedra
    and 5.82 on 20,000 random capsules (uniform density, any normal). Up to `kappa`
    16 five steps leave 7e-10 degrees in double and are at the rounding of `f32`.
  - *Up to `kappa` 30* five steps are at the rounding of `f32` (0.00014 degrees; eight
    steps give 0.00014). A sixth step would cost a fifth more and change nothing that
    `f32` can hold.
  - *Beyond that* the rule is not exact. The largest error found in the table's 4,000
    samples per row: 0.004 degrees at `kappa` 100, 0.98 at 1,000, 4.3 at 10,000, 5.9 at
    1,000,000. (Fix run 6, review 4 finding m3; unreviewed (fix run 6): this read "this
    is the error that is left". These are sample maxima and not bounds. In 20,000
    samples the largest are 0.004, 1.09, 4.3 and 7.2 degrees, and review 4's own sample
    has 7.5 degrees at 1,000,000.) Such a `K_t` needs a compound body or an inertia
    given by hand: a long
    lever on a small inertia. Even there the impulse has size `L` exactly, and its
    direction is closer to the exact one than the third branch of fix run 4 was, in
    every sample (with 0 steps the same rows are off by 78.6, 86.4, 88.8 and 89.6
    degrees). It is a known limit. The two tests that judge the direction of friction
    at the limit, AT-08-03 and AT-08-04, use boxes. Tests with other shapes (AT-08-08
    has bodies of all shapes) were not checked for their `kappa`.
  - *Fewer steps.* Four leave 0.0002 degrees at `kappa` 16 and 0.006 at 30, and
    are enough for boxes. Three leave 0.002 degrees at a box's `kappa` 7. I propose
    five. The user ordered a fixed count and its reason (D-022); the count itself is my
    choice and is in D-018 as proposed.
- **Deterministic, and free of the tangent basis.** (unreviewed (fix run 5))
  There is one comparison
  (`|j*|^2 <= L^2`) and then the same operations for every point: additions,
  multiplications, 12 divisions and 6 square roots, all correctly rounded in IEEE
  arithmetic. No trigonometric function, no loop that ends on the data, no starting
  value taken from an earlier tick. `u`, `e`, `w` are vectors and `ell`, `c`,
  `u . K_t^-1 u`, `|w|`, `w . (ell K_t + c I)^-1 w` are numbers that do not depend on
  which tangent pair is used. Check script E: 3,000 random points with the limit
  active, 870 inside it and 2,130 over it, in the basis of 9.2 and in that basis turned
  by 15 to 75 degrees: the same world vector to 6e-15.
- **No division by a small number.** (unreviewed (fix run 5))
  On this branch `|j*| > L >= 0`, so `1 / |j*|` is
  defined. `u . K_t^-1 u > 0` because `K_t` is positive definite. After step 1 `c > 0`
  (or `c = 0` when `ell` rounds to 1, and then `ell K_t` alone is positive definite),
  so `ell K_t + c I` is positive definite, its determinant is positive and
  `w . (ell K_t + c I)^-1 w > 0`. `|w| >= 1` up to rounding. With `L = 0`: `ell = 0`,
  the steps run on `c I`, and the last line gives the zero vector. Nothing divides by
  `L`. The determinants are of the size of `det K_t`, which the 2x2 inverse of the
  prepare step already needs. Check script U, in double precision: with `L = 0` the
  result is exactly the zero vector for `|j*|` from 1e-150 to 1e150 and `K_t` over 12
  decades (18 combinations); with `L` from 1e-300 to 1e100 below such a `|j*|` the
  result is finite and has the size `L` to 2e-16 (63 combinations). In the
  single-precision model, over the ranges of the table, no result is infinite or NaN
  and the size is `L` to 2e-7.
- **Known limit: the two ends of the number range** (unreviewed (fix run 5))
  [check script U pins both]. The
  comparison is made on squares. (1) Where `|j*|^2` rounds to zero, the first line
  holds whatever `L` is, and the rule returns `j*` itself. That is an impulse below
  2.6e-23 in single precision (1.5e-162 in double). It is over the limit only if `L`
  is smaller still, for example `L = 0`. An exact zero `j*` gives an exact zero. (2)
  Where `|j*|^2` overflows, above 1.8e19 in single precision (1.3e154 in double),
  `1 / |j*|` is zero and the result is not finite. INFERENCE: a tangent impulse of
  1.8e19 is twelve decades above a body of 10,000 kg at 1,000 m/s, and a non-finite
  value ends the step with `NonFinite` (`ARCHITECTURE.md` 5, stage 8). Neither end
  was changed: a guard for either would be a second rule. The model of the rule of
  fix runs 2 to 4 compared squares too and had end (1); at end (2) its third branch
  gave a zero impulse where this rule gives a non-finite one.
- **No new constant but the step count, and no new state.** (unreviewed (fix run 5))
  The rule no longer asks
  whether a point "slides", so 9.1 no longer reads `STATIC_FRICTION_SPEED` or the
  sorting of 9.3. 9.3 still chooses `mu`. `FRICTION_NEWTON_STEPS` is in the table of
  section 1. Nothing is added to the snapshot or the hash: the rule has no memory
  beyond the stored impulse of 9.2. The solver keeps `K_t` beside `K_t^-1` for the
  tick (three more numbers per point of working memory).
- **The two old branches are its two ends** (unreviewed (fix run 5))
  (DERIVED from `(K_t + a I) j = K_t j*`;
  check scripts E and U). Far over the limit `a` is large and `j` goes to
  `-L s' / |s'|` with `s'` close to `s`: against the slip. A cube sliding at 1,000 m/s
  gets `mu N` along its motion to 2e-10 (check script E). Just over the limit `a` is
  small and `j` is close to `j*`. Between the two the old rule had to pick a branch;
  this one does not. The "known limit of branch 2" that stood here (a point a few times
  over the limit with an uneven `K_t` did not close on the exact direction when the
  row was applied again and again) is gone with the branch: the rule returns the exact
  impulse for the point in one application, to the table above.
- **What it costs** (unreviewed (fix run 5))
  [counted by check script U, which runs the rule on numbers that count their
  operations; the count is the same for every input; nothing is timed, there is no
  engine]. Every point, as before: the 2x2 solve and the test, 12 operations. A point
  over the limit, in addition, per pass: 96 multiplications, 52 additions and
  subtractions, 12 divisions and 6 square roots, 166 operations. Fix run 4's rule used
  under a dozen there. With the defaults of 8.6 a point is solved 8 times per tick (one
  solve pass and one relax pass in each of 4 substeps): 1,328 operations per tick for a
  point that stays at the limit, 96 of them divisions and 48 square roots.
  INFERENCE, not measured: on a current desktop core that is 0.1 to 0.2 microseconds
  per pass, about 1 microsecond per tick per point at the limit, 4 for a box sliding
  on four points. 1,000 such boxes would be about 4 ms per tick, which is the whole
  solve budget of 8.7's scene 9. A pile at rest has few points at the limit: in the
  modelled stacks that rest, fewer than 1 solve in 1,000 (check script U). Phase 8
  must measure it (G8.1). If it is too much, the options are fewer steps for bodies
  whose `kappa` is known to be small (four are enough for boxes), and doing the steps
  in `K_t`'s own axes, which removes most of the multiplications. Neither is written
  out or checked here.
- **What the models show** (unreviewed (fix run 5))
  [check script U: one box on four corner points, the rows of
  8.4 in the order of 8.5, 60 Hz and 4 substeps unless a rate is named; double
  precision; no engine]. AT-08-04, the 63 runs of review 2: 0 fail, largest distance
  error 0.44 of the tolerance, largest drift 0.095 of its limit (0.29 with fix run
  4's rule); 456,811 solves ended at the limit, the largest `kappa` among them was
  4.37, and the five steps were within 6e-14 degrees of a bisection. AT-08-03, 80
  random cases: 0 of 43 stay cases move 1 mm or more (at most 0.43 mm in the settling,
  0.014 mm after it), 0 of 37 slide cases outside 2% (largest error 0.0003%). Scene 5
  of 8.7: both halves of the hurdle are cleared; its case [44] moves 0.306 mm in the
  settling and 0.010 mm after it. The review's 40 cases in the band: 0 fail at 60 Hz
  and 0 at 120 Hz. AT-08-01's sphere: unchanged, since `K_t` is a multiple of the
  identity there (check script R).
  (Fix run 6, review 4 finding m1; unreviewed (fix run 6). The numbers of this bullet
  were counted with a box corner's depth read with the rotation of the tick start.
  8.4 says "from the current poses", and check script U now reads it so. Nothing in
  this bullet turns: AT-08-04, 0 of 63 fail, largest distance error 0.43 of the
  tolerance, largest drift 0.125 of its limit; AT-08-03, 0 of 43 stay cases move 1 mm
  or more (at most 0.43 mm in the settling, 0.016 mm after it), 0 of 37 slide cases
  outside 2%; scene 5 cleared, its case [44] at 0.306 mm and 0.010 mm; the review's
  40 cases, 0 fail at 60 Hz and 0 at 120 Hz.)
- **Not solved by this rule: O-1** (rewritten in fix run 5; unreviewed (fix run 5)).
  The user ordered a dense sweep of AT-08-03's stay range and set the condition that
  it show 0 failures. It does not. 950 stay cases, each at 60 Hz and at 120 Hz [check
  script U]: at 120 Hz 0 of 950 fail. At 60 Hz 11 of 950 fail: 0 of 350 random cases
  over the whole range and over the band `tan / mu_s` 0.85 to 0.9; 1 of 100 on the
  face `tan = 0.9 mu_s`; 2 of 40 on the face where the box is as tall as the test
  allows; 0 of 220 on the other face, on the three edges and with the tallest box
  below the band; and 8 of 240 at the corner, where fix run 4's rule failed 33. Six of
  the 11 slide away for good; the other five move 1.0 to 1.2 mm in the settling and
  then hold. All 11 are boxes within 6% of the tallest the test allows, on slopes under
  19 degrees, with `tan / mu_s` above 0.86. The numbers and what is left of the cause are in 9.3. By
  the user's order (D-022, point 3) nothing was taken from the PROVISIONAL table,
  nothing was added to it and no range was changed. O-1 stays open.
  **Counted again in fix run 6 (review 4, finding m1; the user's decision of
  2026-12-04, D-023, point 2; unreviewed (fix run 6)).** The model behind the count
  above read the depth of a box corner with the rotation the box had at the start of
  the tick. 8.4 says: "each substep the separation is recomputed from the current
  poses". The model now does that [check script U, `READ_84`]. The same 950 cases:
  **at 120 Hz 0 of 950 fail; at 60 Hz 5 of 950 fail**: 1 of 100 on the face
  `tan = 0.9 mu_s`, 1 of 40 on the face of the tallest boxes, 3 of 240 at the corner,
  0 of 570 in the other rows. Two of the 5 slide away; three move 1.0 to 1.2 mm in the
  settling and then hold. The count is sensitive to how the first ticks are read: the
  older reading still gives 11, and the two mixed readings (the row inside the slop
  band read the other way) give 5 and 1. The user made the failing group PROVISIONAL
  at 60 Hz ticks, to be settled in Phase 8: height within 6% of the tallest AT-08-03
  allows, slope under 19 degrees, `tan / mu_s` above 0.86 (`ACCEPTANCE.md` section 1
  and AT-08-03). No rule of this section was changed for it.

`K_t` is symmetric and positive definite for any body with mass, so the 2x2 inverse is the
closed formula with `det = K_11 K_22 - K_12^2 > 0`. It is computed once per point in the
prepare step. From fix run 5 on `K_t` itself is kept beside it for the tick, because the
rule at the limit uses both (unreviewed (fix run 5)).

**Changed in the fix run (review finding R19; unreviewed; decision D-018, not approved).**
The first text solved the two tangents one after the other, each with its own `1 / k_t`,
and then said the physics does not depend on the basis. It did: `t1.K t2` is not zero for
a point away from the centre, so the result of two single rows depends on which two
directions they are. Check script E, 1,000 random contact points of a box, the basis of
9.2 against the same basis turned by 15 to 75 degrees, no clamp: after one pass the
impulse changes by 18.7% in the median case and by several times its size in the worst
(thin boxes, long arms); after 16 passes the worst case still differs by 14.8%. The 2x2
solve gives the same vector in every basis, to 7e-15. The option that was not taken is in
D-018: keep the two rows and only withdraw the sentence.

DERIVED (check script E): clamping each tangent on its own gives up to 1.414 times the
force and stops a box 29% short at 45 degrees. BRIEF 5.6.4 and CLAUDE.md rule 4 require
the cone. (Fix run 2, unreviewed (fix run 2): script E now computes the force of each of
the three rules for a cube at 0, 30 and 45 degrees. The fix run before printed the line
"cone clamp (specified): 1.000 / 1.000 / 1.000" as a fixed string. Fix run 5, unreviewed
(fix run 5): it computes five rules now, the rule of this section, the same law by
bisection, the rule of fix runs 2 to 4, the first rule and the per-axis clamp.)

**9.2 Tangent basis.** If `|n.x| >= 0.57735`: `t1 = normalize(n.y, -n.x, 0)`, else
`t1 = normalize(0, n.z, -n.y)`; `t2 = n x t1`. Orthonormal for 100,000 random normals to
4e-16 (check script L).
**What is stored for the warm start** (changed in the fix run, review finding R19;
unreviewed): the world vector `J_t = j_1 t1 + j_2 t2`, three numbers per point, not the
pair `(j_1, j_2)`. At the next tick it is projected on that tick's tangents:
`j_1 = J_t . t1`, `j_2 = J_t . t2`. The first text stored the pair. When a normal moves
across `|n.x| = 0.57735` the basis jumps, and the same two numbers then push in another
direction: in check script E, for two normals 0.00014 degrees apart, by up to 179
degrees. The projected world vector turns no more than the normal did.
**The warm start and the limit** (fix run 2, review 2 finding N1; unreviewed (fix run 2)).
`J_t` is the accumulated tangent impulse as the last relax pass of the tick left it. At
each substep it is applied as stored (projected, not scaled and not limited again). The
first friction row of the substep then applies 9.1 with the slip it reads after that
warm start and with the new `j_n`. The stored impulse enters the rule in one place only,
`j* = j_t - K_t^-1 s`, the whole impulse that would hold the point. A stored impulse
larger than the new limit is brought to the limit by the same rule. There is no separate
rule for it. (Reworded in fix run 5; unreviewed (fix run 5). Until then this paragraph
explained why "against the slip the row reads" agreed with "against the slip that
remains" for a sliding point. The rule of 9.1 now uses the slip that remains itself, for
every point over the limit.)
With the 2x2 solve, the limit rule of 9.1 and the stored world vector, the result does
not depend on which basis is picked (check script E, with the limit active; see 9.1).
What still depends on an order is the order of the points (8.5), as for every row.

**9.3 Static and kinetic.** `mu_k <= mu_s` is enforced at creation. Every point is sorted
once per tick, at the start of the tick, from its tangential slip speed there and from
one stored flag (the rule as fix run 3 wrote it; unreviewed (fix run 3)):

    above   = slip speed at this tick start > STATIC_FRICTION_SPEED
    kinetic = above AND (slipped OR the point is new in this tick)
    slipped <- above                  stored with the point, for the next tick

A kinetic point uses `mu_k` for this tick, every other point `mu_s`. The slip speed is
read once per tick from state, so the choice is deterministic. From fix run 5 on the
sorting does this and nothing else: 9.1 no longer asks whether a point slides
(unreviewed (fix run 5); from fix run 2 to fix run 4 the same sorting was also the first
half of "the point slides" in 9.1).

**Changed in fix run 3 (open point O-1; the user's decision of 2026-12-03, D-020;
unreviewed (fix run 3)).** Until fix run 3 a point was kinetic whenever its slip at this
tick start was above the speed, and this section said "it is computed again each tick and
is not stored". So one tick above the speed made a point kinetic. A box placed at rest on
an incline has nothing stored in its first tick, a corner can end that tick slipping
faster than `STATIC_FRICTION_SPEED` (up to 17.3 mm/s in check script R), the next tick
sorted it as kinetic, and with `mu_k < tan(theta)` nothing could stop the box. Now a point
that was at or below the speed at the last tick start is not kinetic in this tick,
whatever its slip. In words: a point becomes kinetic at the second tick start in a row
that finds it above the speed, and it is static again at the first tick start that finds
it at or below.

- **The flag is state** (fix run 3; unreviewed (fix run 3)). `slipped` is one bit per
  manifold point. It is kept in the manifold with the point's impulses, copied with them
  from last tick's point with the same key and feature ID (`ARCHITECTURE.md` 5, stage
  2), carried over with the manifold of a sleeping pair (12), and it is in both snapshot
  kinds and in the state hash (`NETCODE.md` 3, row 9). Without that, a world restored
  between the two ticks would sort a point differently from the run the snapshot was
  taken from.
- **A new point** (fix run 3; unreviewed (fix run 3); no point with the same key and
  feature ID in last tick's manifold) has no flag to read. It is sorted by its slip
  alone: `kinetic = above`. A body that arrives sliding is kinetic from its first tick,
  as before. The boxes of AT-08-04 and the sphere of AT-08-01 start that way, and the
  model gives them the numbers it gave before the change (AT-08-04: 63 of 63 runs inside
  the limits, largest error 0.44 of the tolerance and largest drift 0.29 of its limit,
  both as before).
- **What it costs a slide that starts from rest** (fix run 3; unreviewed (fix run 3)):
  its points use `mu_s` for one tick more than before, so the body is slower by at most
  `(mu_s - mu_k) g cos(theta) h_tick` from then on (DERIVED: one tick with the larger
  coefficient; 0.07 m/s at 60 Hz for `mu_s - mu_k = 0.45` on flat ground). The slide
  cases of AT-08-03 measure the acceleration after the settling and are not changed by
  it: 0 of 37 outside 2% in the model, largest error 0.0003%, before and after.
  **The other half of the cost, which this bullet left out (review 3, finding m2; fix
  run 5; unreviewed (fix run 5)).** From fix run 3 to fix run 4, in the ticks before a
  point became kinetic it was "over the limit and not sliding", so it ran on the third
  branch of 9.1 as it then was, and its impulse was not against its slip either: up to
  22 degrees off for a cube's corner and up to 48.6 for the most uneven box (M2; the
  0-steps column of the table in 9.1). The text gave the speed and not the direction.
  With 9.1 as it is now there is no such branch. In those ticks the point gets the
  exact impulse of size `mu_s j_n`. So the two-tick rule now costs the larger
  coefficient for one tick, and nothing in the direction. The 0 of 37 holds with the
  new rule too (check script U).
- **Why two tick starts and not more** (fix run 3; unreviewed (fix run 3)). Two needs one
  bit and no new number. Waiting for three, four or ten in a row needs a counter and a
  number, and does not close O-1 either (below).
- **What this change settles, and what it does not** [check script R: one box on four
  corner points, the rows of 8.4 in the order of 8.5; no engine]. At the corner of
  AT-08-03's stay range (`tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s`, base over height
  `1.5 tan(theta)`), 60 boxes at 60 Hz: 16 slid away before fix run 3. With this section
  and AT-08-03 as they read now, 10 fail the test and all 10 slide away for good. On four
  sets of 60 boxes: 33 of 240 at 60 Hz (32 slide away) and 8 of 240 at 120 Hz (6). With
  three, four and ten tick starts in a row: 8 of 60 fail each time (7, 4 and 3 of them
  still moving after the settling). **With no point ever sorted kinetic, 8 of 60 fail and
  3 slide away for good, the farthest 1.94 m in 5 s.** Those boxes slide on `mu_s`: their
  points are over the limit and not sliding, which is branch 3 of 9.1. So no sorting rule
  reaches 0 while 9.1 is as it is, and fix run 2's sentence that the cause is in this
  section alone was wrong. Why branch 3 does not hold them was not found in this run.
  With option (b) of D-018 in place of branches 2 and 3, which is **not adopted**: 1 of
  60 fails (it moves 1.009 mm in the settling and then holds) and none slides away; on
  the four sets 8 of 240 fail at 60 Hz (5 slide away) and 0 of 240 at 120 Hz. In the
  middle of the range nothing changed: 0 of 43 random stay cases fail, before and after.
  O-1 stays open: `docs/phases/phase-01/NOTES.md`.
- **The same after fix run 5** (unreviewed (fix run 5); check script U; the bullet above
  is fix run 3's and describes 9.1 as it was then). Review 3 found why branch 3 did not
  hold those boxes: it is not the exact law for a box corner (M2). And "in the middle of
  the range nothing changed" rested on 43 cases of which one had `tan / mu_s` above
  0.85; in that band 6 of 40 failed (M1). With 9.1 as it is now, on the user's decision
  D-022: the review's 40 all hold; scene 5 is cleared; in a dense sweep of 950 stay
  cases 0 fail at 120 Hz and 11 at 60 Hz. At the corner: 8 of 240 at 60 Hz, 5 of them
  sliding away, where it was 33 and 32. **With no point ever sorted kinetic, 6 of 240
  corner boxes fail and none slides away:** they move 1.0 to 1.6 mm in the settling and
  then hold. With three tick starts in a row in place of two (not in this section): 6
  fail as well, none sliding away. So with the new 9.1 the direction at the limit is no
  longer a cause. Two things are left. (1) The first ticks: a box as tall as AT-08-03
  allows, on a shallow slope with `tan / mu_s` above 0.86, moves its centre of mass by
  a little over 1 mm while its soft contact settles at 60 Hz (at 120 Hz at most
  0.6 mm). (2) This section's sorting: in that settling a corner can be above the speed
  at two tick starts in a row, becomes kinetic, and with `mu_k < tan(theta)` the box
  then slides away (5 of 240 at the corner, 1 of 40 on the face of the tallest boxes).
  Neither was changed. O-1 stays open and is the user's to decide.
- **The same after fix run 6** (review 4, finding m1; the user's decision D-023, point
  2; unreviewed (fix run 6); check script U). The counts of the bullet above came from
  a model that read a corner's depth with the rotation of the tick start. With the
  depth read as 8.4 writes it, from the current poses: 5 of 950 fail at 60 Hz and 0 at
  120 Hz; at the corner 3 of 240 at 60 Hz, 2 of them sliding away. The two things that
  are left are the same two, and both are smaller: three boxes only settle a little
  over 1 mm and hold, and two become kinetic and slide away (both at the corner).
  This section's sorting was not changed. The user made the failing group PROVISIONAL
  at 60 Hz ticks (9.1, the last bullet; `ACCEPTANCE.md` AT-08-03).

**9.4 Combining two materials.** Friction and restitution each have a combine mode per
material: Average, Minimum, Multiply, Maximum. The pair uses the mode with the higher
priority: Maximum over Multiply over Minimum over Average. This is Unity's rule (VERIFIED,
Unity manual "combine", opened 2026-12-02), chosen so Unity users get what they expect.
Default mode: Average for friction, Maximum for restitution [PROPOSED].

**9.5 Rolling and spinning resistance [default off].** Rolling: a torque opposing the
relative angular velocity in the contact plane, limited to `mu_r r j_n` per step (`r` =
the contact's radius of curvature; Box2D has the same idea, VERIFIED in Phase 0). A solid
sphere then slows at `a = 5 mu_r g / 7` and stops after `7 v0^2 / (10 mu_r g)`, and needs
static friction of at least `5 mu_r / 7` (DERIVED, check script E). Spinning: a torque
about the normal limited to `mu_s rho j_n` with `rho` a contact patch radius set per
material. BC-30 notes that neither traces to a problem ID; they are in BRIEF 5.2.

**9.6 Restitution.** After the substeps, for each point whose approach speed at the start
of the tick was above `RESTITUTION_SPEED` and whose impulse was positive: set the target
normal speed to `-e` times that approach speed and solve once more. Using the speed from
before the solve is what makes a bounce independent of solver softness.
The approach speed is read once per tick, so the tolerance of a bounce is written with
the **tick** `h_tick`, not with the substep (fix run, review finding R6; unreviewed).
A 1D model of the rule with 1, 2, 4 and 8 substeps stays within
`e^2 (1.5 g h_tick sqrt(2 g H) + (g h_tick)^2)` of `e^2 g H` in 4,000 runs (check script
F; the largest ratio is 0.989, so the factor 1.5 has almost no slack). The first text
wrote this with the substep, and with 4 substeps the same model was outside it in 732 of
971 runs. The tolerance is up to 16% of the rebound energy for a 0.5 m drop at 60 Hz and
0.9% for 10 m at 240 Hz. For the same reason an impact event's approach speed is up to
`1.5 g h_tick` below `sqrt(2 g H)` (13.2; check script F).

**The approach speed can also be ABOVE `sqrt(2 g H)`** (fix run 2, review 2 finding N2;
unreviewed (fix run 2)). The model of the fix run had a contact row in every tick. The
engine of section 10 does not: a row exists only when the tick starts with the gap inside
`SPECULATIVE_MARGIN`, and a ball that starts a tick farther away is stopped by the sweep,
2.5 to 5 mm above the ground, and **keeps its end-of-tick velocity** (10.4). The next
tick reads that velocity as the approach speed. DERIVED from the step scheme (`h` the
substep, `n_sub` substeps per tick):

    after every substep of a free fall from rest:   (v + g h/2)^2 = 2 g (H - gap) + (g h/2)^2
    a swept tick starts with gap > SPECULATIVE_MARGIN, so its start speed is below
        sqrt(2 g (H - SPECULATIVE_MARGIN) + (g h/2)^2) - g h/2   <   sqrt(2 g H) - g h/2
        (the second step needs SPECULATIVE_MARGIN >= g h^2 / 8: 1.4 mm at 30 Hz with one substep)
    the ball keeps its END speed, which is g h_tick more:
        approach speed  <  sqrt(2 g H) + (1 - 1/(2 n_sub)) g h_tick

That is `0.875 g h_tick` with 4 substeps: 0.14 m/s at 60 Hz. A landing tick that starts
with a row starts below `sqrt(2 g H)`, as before. Check script F, with the margin and the
sweep in the model: above `sqrt(2 g H)` in 2,896 of 4,000 drops at 60 Hz (the review's
count; highest +0.787 `g h_tick`); above the derived bound in 0 of 12,000 (1, 2, 4 and 8
substeps; 60, 120, 240 Hz); highest 0.785 of the 0.875 with 4 substeps; never more than
`1.5 g h_tick` below. AT-13-07 has this bound now. It is derived, not fitted.
- The bounce of such a ball starts from a speed that is too high, not too low. Its energy
  error stays inside the tolerance above: largest ratio 0.969 in 11,498 runs.
- The impulse of the landing tick is off `m (1 + e) sqrt(2 g H)` by up to
  `2.65 m g h_tick` with the sweep. The fix run wrote "within `2 m g h_tick`" here, from
  the model without the sweep (1.94). That sentence is withdrawn. AT-13-07's tolerance is
  2% + `2 m g h_tick`, and the model stays inside it (0.72 of it).
- **The option that was not taken** (the user's preference, D-019): report "the closing
  speed at the moment of the hit". Read inside the landing tick it is worse (above
  `sqrt(2 g H)` in 3,880 of 4,000, by up to `1.04 g h_tick`), because the kept velocity is
  already in the ball. Read on the stepped path at the moment the sweep first holds the
  ball it is right: 0 of 4,000 above, at most `0.30 g h_tick` below. That needs each
  body's velocity after every substep and a value kept from the sweep to the next tick:
  new state in the snapshot and the hash, and a rule for spinning bodies and moving
  kinematic shapes. It is a design change, so it waits for the user (NOTES.md, question
  3).

**9.7 Two bodies head-on** (DERIVED, check script F, 1,000 random cases to 3e-14):

    v1 = (m1 u1 + m2 u2 - m2 e (u1 - u2)) / (m1 + m2)
    v2 = (m1 u1 + m2 u2 + m1 e (u1 - u2)) / (m1 + m2)
    energy lost = 1/2 (m1 m2 / (m1 + m2)) (1 - e^2) (u1 - u2)^2

**9.8 Other oracles used by the tests** (all DERIVED, check script E): sliding sphere
`v = 5 v0 / 7` at `t = 2 v0 / (7 mu g)` after `d = 12 v0^2 / (49 mu g)`; rolling incline
`a = 5 g sin / 7` when `mu_s >= 2 tan / 7`, else `a = g (sin - mu_k cos)` with angular
acceleration `5 mu_k g cos / (2 r)`; a box of base `b` and height `c` stays flat while
`tan(theta) < b / c` at rest and `mu_k < b / c` while sliding (the normal force acts
`c tan(theta) / 2`, or `mu_k c / 2`, from the centre). Past that it turns over its lower
edge, without slipping if friction is high, by the **pivot equation**

    phi'' = (3 g / (2 sqrt(b^2 + c^2))) sin(theta - atan(b / c) + phi)

(Fix run, review finding R15: the script only printed the tipping rule. It now tests the
rule with the box as 1,600 point masses, 0 of 400 cases wrong, and integrates the pivot
equation. A tall box tips slowly: at 5 degrees with a 2 m base it is 28.6 m tall and
reaches 0.025 rad/s in 2 s.)

## 10. Continuous collision

**Changed in the fix run (review findings R3 and R4; unreviewed).** The first text swept a
body only when it moved more than half its smallest half-extent in a tick, had no rule for
a body that starts a tick in contact, read boxes that were a tick old, and had no
mechanism for a moving kinematic body. Check script J reproduces each fault and tests the
rules below against a plane. The rules are [PROPOSED] and recorded as D-017. Where they
are my own design, that is said.

**10.1 Speculative contacts.** A contact row exists for any point closer than the **pair
margin**. While apart it only limits the approach (8.4). Cheap, and it handles rotation,
but it cannot stop a body that gains more speed inside the tick than the margin covers
([PhysX CCD], VERIFIED in Phase 0). So there is a second stage.

The pair margin is `SPECULATIVE_MARGIN`, with one addition. When one body of the pair is a
moving kinematic body, its travel in this tick is added:

    reach_K = h_tick (|v_K| + |w_K| r_max,K)        pair margin = SPECULATIVE_MARGIN + reach_K

Reason: a kinematic body moves as the host says, and nothing can put it back. The only way
to keep it out of a slower body is to let the solver move that body out of the way inside
the tick, and that needs a row before they touch. Its velocity holds for the whole tick,
so `reach_K` is exact. Check script J (one dimension, the row of 8.4 in the order of 8.5,
3,000 cases at 1 to 20 m/s): with the 20 mm margin alone the plate ends a tick up to
301 mm inside the body, and beyond the centre of the small ones; with `reach_K` the overlap
is 0.00 mm and the body leaves at the plate's speed. (Fix run 3, unreviewed (fix run 3):
script J is one-dimensional, which is a sphere. Check script T has the scene in three
dimensions, without the sweep. For a sphere it gives the same. For a box, a capsule and
a hull hit square on it does not: at a tick end the body is up to 5.4, 0.4 and 29.3 mm
inside the plate, in 1 of 1,200 cases deeper than `TOI_ALLOWED_OVERLAP`, and afterwards
up to 2.15 m/s faster than the plate. The cause is in the solve, not in the margin: 8.6,
open point O-4. The rule of this section is unchanged. Fix run 5, unreviewed (fix run 5):
with the friction rule of 9.1 as it is now the same model gives the same depths to
0.1 mm and up to 2.20 m/s.) The margin of every other pair does
**not** grow with speed. A long margin makes ghost contacts (10.5 b), and the sweep covers
those pairs.

**10.2 The sweep.** It runs after the solve.

- **Who is swept.** A dynamic body whose motion in this tick could carry one of its points
  farther than the contact margin reaches:

      travel = |x1 - x0| + angle(q0, q1) r_max  >  min(SPECULATIVE_MARGIN, 0.5 r_min)

  `x0, q0` and `x1, q1` are the **actual** poses at the start and end of the tick, so speed
  gained inside the tick counts (G10.6). (`angle(q0, q1)` is the angle of the shortest
  rotation between the two, so it is at most pi. A spin above pi per tick, 188 rad/s at
  60 Hz, reads as less than it is. That is outside the envelope of 10.4, which ends at
  50 rad/s. INFERENCE; stated in fix run 2 for review 2's finding N5; unreviewed (fix run
  2).) A body that moves less cannot reach a shape it has
  no row with, because every shape within `SPECULATIVE_MARGIN` had one. (`0.5 r_min` is the
  smaller of the two only for bodies thinner than 8 cm.) The first text's threshold was
  `0.5 r_min` alone. That left a band, from 20 mm to `0.5 r_min` per tick, with neither a
  row nor a sweep: a 1 m cube at 14.9 m/s that starts a tick 21 mm from a wall ended it
  227 mm inside (review finding R4; check script J). A body marked as a **bullet** is
  swept in every tick, because the body it must not pass may be the one that moves.
- **Against what.** Static shapes, always. Kinematic shapes, always, by the motion
  relative to the kinematic shape (both of its poses are known). Dynamic shapes only if
  the swept body is a bullet, also by relative motion.
- **Which boxes the sweep queries** (review finding R3 b). Stage 6 first gives every awake
  dynamic shape the box of its motion in this tick as its reach box (5.2), in ascending
  shape index. Static boxes do not move. Moving kinematic shapes are read from stage 1's
  list of motion boxes (5.3). The swept body's own query box is the box of its motion. So
  no candidate is missed because a box is a tick old.
- **A pair that starts the tick apart** (no manifold from this tick's narrow-phase): the
  full shape is advanced by 10.3 and stopped where the gap is `TOI_TARGET_GAP`.
- **A pair already in contact at the start of the tick** (it has a manifold from this
  tick's narrow-phase, so its rows were in the solve). The rows own this pair and the
  sweep must not undo their work: a body that rests, slides or rolls must not be stopped.
  The first text stopped it at `t = 0` in every tick, which puts it back where it started
  (review finding R3 a; check script J: 1,899 of 2,000 sliding boxes never moved). For
  such a pair the sweep is only a backstop, in three steps:
  1. The **centre sphere** (radius `0.25 r_min`, at the centre of mass) is advanced
     against the shape by 10.3. It has no rotation term. A hit stops the body. This keeps
     the centre from crossing, whatever else happens.
  2. The body's end pose is tested against the shape **moved back** by
     `TOI_ALLOWED_OVERLAP` along the manifold's normal. If the two do not touch, the end
     pose is accepted. The overlap is then at most `TOI_ALLOWED_OVERLAP`, because moving
     the shape back by that much separates them.
  3. If they touch, the full shape is advanced by 10.3 against the moved-back shape and
     stopped where that gap is `TOI_TARGET_GAP`. If that gap is already at most
     `TOI_TARGET_GAP` at `t = 0` (the pair started the tick about 10 mm deep or more),
     step 3 does nothing, and only step 1 protects the pair in this tick.

  Sources: the centre sphere is what Box2D v3 does for a shape that starts a sweep
  touching (UNVERIFIED, from memory). Steps 2 and 3 are my own design. Box2D v2's target
  separation inside a shape's skin is an older idea of the same kind (UNVERIFIED, from
  memory). Check script J, 4,000 boxes in contact with any velocity up to 100 m/s and spin
  up to 50 rad/s, and no row acting at all: deepest 14.95 mm with the three steps, and
  1,378 mm with the centre sphere alone.

  **Corrected in fix run 6 (review 4, finding m4; unreviewed (fix run 6)).** The 14.95 mm
  is the largest in that sample of 4,000. It is not a bound for every pair in contact.
  The three steps act only on a body that is swept. A body that moves no more than
  `min(SPECULATIVE_MARGIN, 0.5 r_min)` in the tick is not swept at all ("Which bodies"
  above). With no row acting nothing holds it: it ends the tick as deep as it started
  plus what it moved, so up to 20 mm deeper than it started, and that can be more than
  `TOI_ALLOWED_OVERLAP`. The sample did not show it because not one of its 4,000 boxes
  was that slow (speeds were drawn evenly from 0 to 100 m/s). Review 4's two cases, with
  the project's own functions [check script J]: a cube of half extent 0.05 m at 2.3 m/s
  and 120 Hz that starts touching moves 19.17 mm, is not swept and ends 19.17 mm deep;
  the same cube at 1.1 m/s and 60 Hz with its lowest corner 5 mm below the plane ends
  23.33 mm deep. In a sample of 4,000 boxes drawn inside that slow band, 41 end more
  than 15 mm deep, the deepest 19.23 mm, and none ends deeper than its start depth plus
  `min(SPECULATIVE_MARGIN, 0.5 r_min)`. So the true statement is: **step 2 bounds the
  overlap of a swept body by `TOI_ALLOWED_OVERLAP`; for a body too slow to be swept the
  sweep bounds nothing, and the pair's rows are what hold it.** That is the design (the
  rows own this pair), and a row at rest or in slow approach is the case the solver is
  built for. That the rows do hold such a pair is INFERENCE until Phase 10: check script
  J has no row in it. No rule, constant or limit is changed by this correction.
- **Mesh triangles** follow the same two cases, one triangle at a time (key
  `(A, B, child)`), with two differences. A triangle also counts as "already in contact"
  when the body does not start the tick wholly in front of its plane: a body that slides
  on one triangle is already below the plane of the next flat one and must not be stopped
  at the seam. And the direction it is moved back in is always its face normal. INFERENCE
  until Phase 10 builds it; see section 18.

**10.3 Conservative advancement** ([Catto 2013], VERIFIED in Phase 0). Along the motion
from pose 0 to pose 1 (position linear in `t`, rotation about one axis at a constant
rate), with `d(t)` the distance from GJK and `T` the end of the tick:

    bound = |v_rel . n| + |w_A| r_max,A + |w_B| r_max,B      (largest possible closing speed)
    t = 0;  repeat, at most TOI_MAX_ITER times:
        if d(t) <= TOI_TARGET_GAP:      a hit at t
        step = d(t) - TOI_TARGET_GAP / 2                      (above zero here)
        if step >= bound (T - t):       no hit in this tick   (bound = 0 ends here)
        t <- t + step / bound                                 (bound > 0 here; the new t is before T)

This is the sweep of 10.2. A query cast does not stop at `TOI_TARGET_GAP`: section 14 has its loop.
If the limit is reached the current `t` is used: the body stops **early**, never late.
The same loop serves every case of 10.2: `d(t)` is measured to the shape, to the
moved-back shape, or from the centre sphere. Check script J: 4,000 random spinning boxes
(up to 100 m/s and 100 rad/s) that start apart from a plane never ended below it
(smallest gap 2.51 mm); median 1 step, 99th percentile 11; 4 reached the limit and
stopped short.
**The loop written out (fix run 2, review 2 finding N4; unreviewed (fix run 2)).** The
text was one line, `t <- t + (d(t) - TOI_TARGET_GAP / 2) / bound until d(t) <=
TOI_TARGET_GAP`. It did not say when the loop ends without a hit, and with `bound = 0` it
divides by zero. That is not a rare case. The centre sphere of 10.2 step 1 has no
rotation term, so for a body that slides along the ground `v_rel . n` is exactly 0 in
every tick (AT-10-09). In `f32` the division gives infinity and the next distance call
gets a pose that is not a number. Now the test `step >= bound (T - t)` comes before any
division. With no closing speed the gap cannot shrink, so "no hit" is the right answer,
and it needs no special case. The check script's own loop already returned "no hit"
there; this document did not say so. Check script S: the one-line form divides by zero
for a sliding body; the loop above gives "no hit" for 2,000 of 2,000; and for 3,000
spinning boxes it gives the same outcome, the same time and the same step count as the
loop before.

**10.4 What happens at a hit.** The swept body is put at its pose at the smallest time `t`
found over all its candidates and keeps its velocity; the rest of its motion for this tick
is dropped. Next tick the contact rows handle the contact. ("Its velocity" is the velocity
at the END of the tick. The body has then gained a whole tick of gravity and moved only a
part of it: 9.6 gives the size of that, and 10.5 (a) lists it. Said in fix run 2 for
review 2's finding N2; unreviewed (fix run 2). The rule itself is unchanged.) Against a moving kinematic
shape the pose is taken relative to that shape and applied at the shape's end-of-tick
pose: the body ends the tick where it first met the kinematic shape, carried along with it
(my own rule; putting the body back in world space would leave it where the kinematic
shape then is). Stage 8 checks the box of every body the sweep moved again. Bodies are
processed in ascending index. A bullet is swept against a dynamic body's own motion, and
only the bullet is moved back (Box2D does the same: UNVERIFIED, from memory).

**The envelope [PROPOSED; G10.4]:** bodies at least 5 cm thick in every direction; up to
100 m/s; spin up to 50 rad/s; against static shapes and meshes of any thickness; against
kinematic bodies up to 20 m/s; a bullet against a dynamic body moving up to 5 m/s. Inside
it the claim to test is: no body's centre crosses a surface and no overlap exceeds 20 mm.
**Outside it** nothing is promised; the README says so. Never "penetration-free".

**How the claim is delivered.** Script J models the first four lines against a plane with
no contact row acting. That is the sweep alone, not an engine.

| Case | What bounds it | Evidence so far |
|---|---|---|
| a body that is not swept | it moves at most 20 mm, so it reaches only shapes it has rows with | the rule itself |
| a pair that starts the tick apart, body swept | the body stops with a gap | script J: smallest gap 2.51 mm in 5,125 cases; the first text left 13 of them up to 163 mm inside |
| a pair in contact at the start, convex shape | steps 1 to 3 of 10.2: overlap at most 15 mm, centre never across. Corrected in fix run 6 (review 4, finding m4; unreviewed (fix run 6)): this holds for a body that is swept. A body too slow to be swept is in the first line of this table, and only its rows hold it | script J: deepest 14.95 mm, the largest in 4,000 samples, all of them swept. Not swept and no row acting: start depth plus up to 20 mm (19.17 and 23.33 mm in review 4's two cases) |
| a moving kinematic shape and a slower body | rows from `reach_K` (10.1) | script J, one dimension: 0.00 mm. Script T, three dimensions, square on, no sweep (fix run 3, unreviewed (fix run 3)): sphere 0.00 mm; box up to 5.4 mm, capsule 0.4 mm, hull 29.3 mm (one case of 1,200 deeper than 15 mm). A box turned at random, no sweep: deeper than 15 mm in 11 of 400, at most 175.7 mm. In each of these 12 cases the body moves 40 mm or more in that tick, so it is a swept body there (10.2); what the sweep then does is not modelled. Fix run 5, unreviewed (fix run 5), the same model with the friction rule of 9.1 as it is now: square on the same depths; turned boxes deeper than 15 mm in 12 of 400, at most 175.0 mm; each of the 13 cases moves 39 mm or more in that tick |
| a fast body and a moving kinematic shape | the sweep in the kinematic shape's frame (10.4) | none: not modelled |
| a bullet and a dynamic body | 10.4 | none: not modelled; see section 18 |

**Where only the centre rule holds, inside the envelope (stated limits):** (i) a pair that
starts a tick about 10 mm deep or more. The sweep cannot produce that by itself. Two
things can: being crushed between a kinematic body and a wall; and a force that lasts and
is larger than about 640 N per kg of the body, which presses it more than 20 mm deep by
the rest depth of 8.3 alone (added in the fix run with test AT-13-09, review finding R16;
unreviewed; check script J); (ii) a sharp corner pressed into a
concave seam between two mesh triangles, where the two moved-back triangles leave a slit
(INFERENCE); (iii) two dynamic bodies when neither is a bullet: no promise at all, as
before.

**10.5 Side effects, stated.** (a) Time loss: a swept body can lose up to one tick of
travel at a hit. Its velocity is not set back with it, so a falling body lands up to
`(1 - 1/(2 n_sub)) g h_tick` faster than its fall gives (9.6; fix run 2, unreviewed (fix
run 2)). (b) Ghost contacts: a speculative row can slow a body that would have
missed by less than the margin; AT-10-03 bounds it. Next to a moving kinematic body the
margin includes `reach_K` (0.33 m at 20 m/s and 60 Hz), so a ghost contact can reach that
far there; AT-10-08 measures it. (c) Cost, **not measured**: every body that moves more
than 20 mm in a tick (1.2 m/s at 60 Hz) is swept. That is one tree query, and for each
candidate either a few distance calls (a pair that starts apart: median 1 step in script
J) or one sphere cast and one distance call (a pair in contact). For fast bodies little
changes: in script J's matrix 5,999 of 6,000 are swept, against 5,914 under the first
text. The new cost is the slow bodies. A counter reports sweeps and iteration-limit hits,
and Phase 10 benchmarks it. If it is too high, raising the threshold is a recorded
decision with a narrower claim (D-017), never a silent change. (d) A body can end a tick
up to 15 mm inside a shape it was already touching, if its rows failed to hold it. They
then push it out at up to `PUSH_OUT_SPEED`. (Corrected in fix run 6, review 4 finding m4;
unreviewed (fix run 6): the 15 mm is for a body that is swept. A body that moves no more
than `min(SPECULATIVE_MARGIN, 0.5 r_min)` in the tick is not swept, and if its rows
failed it would end the tick up to 20 mm deeper than it started: 10.2.)

**10.6 Not CCD:** nothing caps a body's speed (CLAUDE.md rule 5).

## 11. Joints

**11.1 General.** A joint is a set of rows (8.1) between two bodies, or a body and the
world, with anchors and axes stored in each body's frame. Rows are soft (8.2) with joint
frequency 60 Hz and damping ratio 2 [PROPOSED; Box2D v3 uses similar values, UNVERIFIED]
followed by the rigid relax pass. This holds for every joint except the grab joint, which
is a spring on purpose (11.5). Joint error is the size of `C`: metres for points,
radians for angles. Whether jointed bodies collide is a per-joint flag (default: no).

**11.2 Ball-socket.** `C = (x_B + r_B) - (x_A + r_A) = 0`, three rows solved together with
the 3x3 matrix `K = (1/m_A + 1/m_B) E - [r_A]x I_A^-1 [r_A]x - [r_B]x I_B^-1 [r_B]x`.

**11.3 Hinge.** Ball-socket plus two angular rows that keep the hinge axes aligned:
`C = (b_A . a_B, c_A . a_B)` with `b_A, c_A` perpendicular to `a_A`.

**11.4 Distance and rope.** `C = |d| - L`. Rigid, or with a lower and upper limit. A rope
is the upper limit only: one row, no chain of bodies (PROBLEMS.md P15).

**11.5 Limits, motors, breaking, grab.**
- Cone limit: the angle between the two twist axes stays under `theta_c`. Twist limit: the
  twist angle from a swing-twist split of the relative rotation stays in a range. Both are
  one-sided rows. Angles come from `atan2` and `acos` of the deterministic module.
- Motor: a row with a target speed and an impulse clamp `|j| <= tau_max h`.
- Break: if the reaction force (`|j| / h`, summed over the tick) exceeds the limit, the
  joint is switched off at the start of the next tick and one event is sent.
- **Grab (target) joint** (rewritten in the fix run for review finding R2; unreviewed).
  It pulls a body point toward a world target like a spring and a damper that act against
  the body's mass, with a limit on the size of the force. Settings: frequency `f` (5 Hz by
  default), damping ratio `z` (1), largest force `F_max`. With `w_s = 2 pi f`,
  `k_s = m w_s^2` and `c_s = 2 m z w_s`, in the joint solve of every substep (8.5):

      r = R(q) anchor        C = x + r - target        v_a = v + w x r
      rhs   = -h (k_s C + (h k_s + c_s) v_a)
      gamma = h (h k_s + c_s)
      solve (E + gamma K) j = rhs,    K = (1/m) E - [r]x I^-1 [r]x     (11.2 with one body)
      if |j| > F_max h:   j = (F_max h) rhs / |rhs|
      apply j at the anchor

  This is one implicit step of the force `F = -k_s C - c_s v_a`: the step of 8.2, for
  three rows at once. **When the force is over the limit, the joint applies exactly
  `F_max` along `rhs`**, the direction of the spring and damper force itself. It does not
  keep the direction of the solved `j`. Reason (DERIVED, check script O): with an
  off-centre anchor the solve turns `j` away from the error. A limited force that does
  not point along the error is not the force of any spring, and two grabbers that pull
  against each other then feed energy into the body. In a model of two opposing grabbers
  on a cube's top corners, a soft row solved with `K`, accumulated and clamped as a
  vector (one reading of this section's first text) reached 459 J. The solved `j` scaled
  down to the limit kept a swing of 8.95 J. The rule above gave 0.017 J, and a continuous
  model of the same scene 0.004 J.
  The grab impulse is computed afresh in each substep. It is not accumulated and not warm
  started, and it takes no part in the relax pass: the row is soft on purpose, and a rigid
  pass would undo the spring. The force the joint reports is the largest `|j| / h` of the
  tick's substeps.
  Known limit: while the force is at its limit, the damper acts only by tilting the
  force, so a body held between opposing grabbers settles more slowly than one that is
  carried (check script O: about 40 ticks against about 10 in KT-3 part C).
  An optional angular part holds an orientation by the same rule, with the rotation error
  in place of `C`, `I` in place of `m`, and a torque limit. The check script does not
  model it.
  The target is joint state inside the world. This is the whole of "grab" at engine level.

**11.6 Pendulum oracle** (DERIVED, check script M, RK4 to 2e-11): period
`4 sqrt(L / g) K(sin^2(theta0 / 2))`; for a rigid body on a pivot `L = I_pivot / (m d)`.
At 150 degrees it is 1.762 times the small-angle period.

## 12. Islands and sleeping

- **Islands.** Union-find over awake dynamic bodies, joined by touching contacts and by
  joints. Static and kinematic bodies join nothing. The root is the lowest body index, so
  an island's ID is its smallest body index: no dependence on memory or timing. Rebuilt
  every tick (incremental islands are an optimisation for Phase 15, with hashes unchanged).
- **Sleep test.** A body is quiet when `|v| + |w| r_max < SLEEP_SPEED`. Its timer counts
  quiet time and resets otherwise. An island sleeps when every body's timer is at least
  `SLEEP_TIME` and no moving kinematic body touches it. Velocities are then set to zero;
  manifolds and their impulses are kept. This is documented behaviour with visible
  settings, and every stability test also runs with sleeping off.
- **Manifolds of sleeping pairs are carried over (fix run, review finding R5;
  unreviewed).** The pair set (5.3) holds only pairs with an awake dynamic body or a
  moving kinematic one, and the narrow-phase writes the next manifold buffer from it. As
  first written, that dropped a pair's manifold in the first tick both its bodies slept.
  The rule now: when stage 2 walks the pair list and last tick's manifolds together
  (both sorted by key), a manifold whose key is **not** in the pair list is copied to the
  next buffer unchanged, anchors and impulses included, if both its shapes still exist,
  the filter still allows the pair, no joint between the two bodies disables their
  collision (the same condition as in 5.3), and neither body is an awake dynamic body or
  a moving kinematic one. Otherwise it is dropped, with an end event if it was touching
  (13.1).
  **The joint condition was missing (fix run 2, review 2 finding N3; unreviewed (fix run
  2)).** Whether jointed bodies collide is a flag of the joint, and the default is no
  (11). A joint made between two sleeping bodies that touch left their manifold in the
  buffer: 5.3 would never make that pair, yet it was carried tick after tick, listed in
  `touching_pairs`, counted in the hash, and solved for one tick at the wake. Check script
  S, 300 random worlds: with the rule as it was, the manifold stays to the end of the run
  in all 300; with the condition it is dropped in the first tick after the joint exists,
  once, with an end event. A manifold dropped this way is a removed contact in the sense
  of the wake rules below, so stage 4 of the same tick wakes both bodies' islands: a body
  that leaned on the other must be free to move.
  Consequences: falling asleep sends no end event; `touching_pairs` still lists the pair;
  carried manifolds count toward the manifold capacity; they are in the manifold section
  of the snapshot and so in the hash (`NETCODE.md` 3), which is what lets islands be
  rebuilt from the snapshot.
- **A wake inside a tick adds no pairs.** A wake caused by a touch is found at stage 4,
  after the narrow-phase. Stage 4 takes every sleeping body touched by an awake dynamic
  body or a moving kinematic one in this tick's manifolds, in ascending body index, and
  wakes everything reachable from it through carried manifolds that touch and through
  joints. Those bodies' own contacts are already in the buffer, carried since they fell
  asleep and still exact because sleeping bodies do not move. So the woken island is
  solved in the same tick with its contacts and their stored impulses. From the next tick
  its pairs are in the pair set, and each new manifold inherits the carried impulses by
  key and feature ID (6.7). A wake caused by a command between ticks uses the same walk
  at once, in the call.
- **Known gap, not fixed here:** a sleeping body moved by more than `LINEAR_SLOP` with
  `Keep` (below) keeps manifolds that no longer fit, until it wakes. `Keep` is meant for
  moves of a rounding step.
- **Wake rules.** A sleeping island wakes when: an awake dynamic body or a moving kinematic
  body touches it; the user applies a force or impulse or sets a velocity; a joint or
  contact on one of its bodies is removed; **a body it touches is removed, moved, resized
  or re-filtered** (BRIEF 8.1; not Jolt's rule); or the user says so.
  A carried manifold that stage 2 drops because a new joint disables the pair's collision
  is "a contact removed" (fix run 2, finding N3; unreviewed (fix run 2)). **Stated, not
  changed:** making a joint is not by itself a wake reason. A joint made between sleeping
  bodies that do not touch, or one that leaves their collision on, acts only once
  something wakes them.
- **Corrections.** `set_body_state` takes a wake mode: `Wake`, `Keep` (never changes sleep
  state), `Auto` (wakes only if the new state differs from the old by more than
  `LINEAR_SLOP` or `SLEEP_SPEED`). `Keep` is what a netcode layer uses for resting bodies
  (PROBLEMS.md P06). Other engines have the same option (RESEARCH.md section 8).

## 13. Events and impact strength

**13.1 Order.** After each tick one list: contact **end** events, then **begin** events,
each in ascending pair key; then joint break events in ascending joint index; then impact
events in ascending pair key. "Stay" is not a list: the game walks the touching pairs in
key order. An end event is sent whenever a touching pair stops existing, for any reason
(separation, removal, disabling, filter change: BC-22). The list is state until the next
tick replaces it (RESEARCH.md section 11).

**13.2 Impact events.** For a pair with a point whose approach speed at the start of the
tick was above an impact threshold (default `RESTITUTION_SPEED`) and whose impulse was
positive: the deepest point, the normal, the **approach speed** `v_n` (m/s), the **normal
impulse** summed over the tick (N s), the two material IDs, and the **impact energy**

    E = 1/2 (1 / k) v_n^2 (1 - e^2)        (joules; k from 8.1 at that point)

which is the kinetic energy lost along the normal in a two-body impact (9.7). Impulse and
energy are different quantities with different units; both are given.
**What the approach speed is** (stated in fix run 2, review 2 finding N2; unreviewed (fix
run 2)): the speed at the start of the tick, as the first sentence says, and so the
velocity the body really has in the engine. It is not the speed of an ideal fall. For a
drop from height `H` it lies between `sqrt(2 g H) - 1.5 g h_tick` and
`sqrt(2 g H) + (1 - 1/(2 n_sub)) g h_tick` (9.6). The upper part comes from the sweep,
which stops a body and lets it keep its end-of-tick velocity. Impulse, bounce and energy
in the event all belong to this same speed. A resting contact
approaches at about `g h` (0.16 m/s at 60 Hz), far below the threshold, so it sends none.
"Broadcast radius" is **not offered**: how far a monster hears is the game's rule.

## 14. Queries

Ray cast (nearest, or all sorted), overlap (shape against world), shape cast (linear
motion; conservative advancement with GJK), closest point (GJK). All take a filter. All
return results in the order of 5.4. They read state and change nothing.

**Overlap (D-057 point 4, D-058).** The volume is any of the four kinds. The set is every shape whose
distance to the volume is 0 (6.3: `Overlapping`), so shapes that only touch are in it. For a sphere
or a box as the volume the rules of Phase 4 stay (closed forms, separating axes). For a capsule or a
hull it is the distance search; no depth is needed. A shape for which that search stops at its limit
is **in** the set: what is not known is not left out in silence (CLAUDE.md, never 17). A capsule with
half height 0 gives the set of the ball. Bad numbers are refused before a missing asset is, and so is a
capsule or a hull so large that no `f32` holds how far it reaches (6.11).

**Where a query cast stops (D-058, F1).** The shape moves by `m` without turning, and `t` from 0 to 1
is the part of the motion that is done. With `d(t)` and the direction `n` from GJK:

    t = 0;  repeat, at most TOI_MAX_ITER times:
        if the shapes touch or overlap at t:            a hit at t
        if m . n <= 0:                                  a miss      (they do not come nearer)
        left = d(t) / (m . n)
        if t + left > 1:                                a miss
        if left <= CAST_LEFT, and the shapes touch or
           overlap at min(t + CAST_LEFT, 1):            it is a hit; the rounds that are left go nearer
        t <- t + left

After that proof nothing can make it a miss or a cast at its limit. The hit is at the last `t` that was
reached: where the shapes touch, or where the rounds end. (D-060. Until then the cast stopped at the proof.)
"Touch" is a distance of at most 1e-12 of the size of the pair, in `f64`: rounding, not a gap. (In rare cases some
nanometres more: 6.10.)
- **A reported hit is never late.** The distance of two convex shapes on a straight path is convex in
  `t`, so its tangent reaches zero at the first touch or before it, and `t` never passes it. The
  part is rounded down to an `f32`. This needs a distance and a direction that have their proof (6.3): without
  it, until D-062, 3 of 560,000 hard casts were late, by up to 25 micrometres.
- **It is early by at most `CAST_LEFT`, 1e-5 of the motion: 1 mm for a cast of 100 m**, 0.01 mm for a
  cast of 1 m. The second look proves that the touch is not farther. (The rounding to `f32` adds at
  most 6e-8 of the motion, 6 micrometres of the 100 m.) The rule is a part of the motion and not a
  gap in metres, because the rounds that a gap needs grow with the size of the shapes.
- **Near a tangent** `left` stays small and the second look finds no touch, so the search goes on. After
  `TOI_MAX_ITER` rounds the answer is `IterationLimit`, counted, with the part up to which the shapes
  do not touch. It is never a miss that nobody proved.
- **A cast that begins where the shapes touch or overlap**, whatever the motion, is a hit at 0. Its
  normal is the direction of `penetration` (6.4, 6.8).
- **The normal of a hit is the direction in which the shapes meet** (D-060): the `n` of the last round
  before the touch. Two planes square to it have the shapes on their two sides when they touch. It is not the
  line between the closest points at the time of the proof: a needle of 0.4 mm had two edges nearest to each
  other 14 micrometres before the touch, and then a corner met a face, 1.4 degrees from there (seed 40 of
  `p06_casts`). And it is not that line at the returned time either: the rounding to an `f32` is up to 6e-8 of
  the motion, 4 micrometres for 77 m, and beside a capsule of 0.2 mm that turns the line by 0.7 degrees.
  Unit test: `the_normal_parts_the_shapes_at_the_touch`.
- **A cast of length zero** is a hit at 0 if the shapes touch or overlap, else a miss (D-058, F8). Nothing
  is divided by the length.
- Each round has at most two distance searches.

## 15. Character move-and-slide (toolkit)

A kinematic capsule. One update order, the same every tick [PROPOSED]:
1. The game sets this tick's velocities of moving platforms (kinematic bodies).
2. `character_move(world, body, wish_velocity, settings)`:
   a. Ground probe: a short downward shape cast. If it hits a body, the capsule first
      takes that body's motion for this tick at the contact point (linear and turning).
   b. Up to 4 times: cast the capsule along the remaining motion; advance to the hit less
      a 1 mm skin; remove the part of the remaining motion that goes into the surface
      (with two surfaces, keep only the part along their crease).
   c. Slopes steeper than the limit count as walls for horizontal motion.
   d. If it was on the ground and now is within the step height above ground, snap down.
   e. Set the kinematic body's velocity to `total displacement / h_tick` and return the
      result: grounded or not, ground body, ground normal.
3. `World::step()` moves platforms and the capsule together and lets the capsule push
   dynamic bodies.
The helper keeps nothing between calls. What the game needs to remember is in the return
value, and everything the next tick needs is recomputed from the world.

## 16. Methods assessed and not used as the default (BRIEF 5.6.7)

| Method | Verdict | Reason |
|---|---|---|
| AVBD | optional prototype in phase 8, cannot be the default without a decision | headline numbers are from a GPU; forces spread only as far as the iteration count; no penetration guarantee found (RESEARCH.md section 6, VERIFIED) |
| Rigid IPC | not used | guarantees no intersection per step, and its authors call it less efficient than the alternatives (BRIEF 5.6.7); far outside an 8 ms budget for 1,000 bodies (INFERENCE) |
| Affine Body Dynamics | not used | fast compared with other intersection-free methods, not with impulse solvers; changes what a body's state is (12 numbers, slightly deformable), which touches every other document (INFERENCE) |
| OGC | inspiration only | stated for cloth and rods, not rigid bodies (BRIEF section 2). The idea kept: a conservative bound on motion from the distance to nearby geometry, which is what 10.3 does |
| XPBD | a candidate in 8.7 | not the default; [Solver2D] reports friction and far-from-origin trouble |
| EPA | **used since D-058** (2026-12-24) for overlapping pairs with a hull; not for two boxes | 6.8 |

## 17. Under Path B (build on Box3D or Rapier)

- **Unused:** sections 3 to 12 as designs to build (integration, mass, broad-phase,
  narrow-phase, meshes, solver, friction, CCD, joints, islands). The chosen engine brings
  its own.
- **Still used:** section 1's units and section 2's conventions, as the toolkit's and the
  ABI's convention, with a conversion to the other engine's; the oracles in 3.1, 3.4, 9.7,
  9.8 and 11.6, to test the chosen engine; 8.3 and 13.2 as explanations of what is
  measured; section 15 (character helper) and the grab joint's definition in 11.5, built
  from the other engine's joints; 8.7 turns into "which engine", decided by KT-2 and KT-3.

## 18. What I am least sure about

1. **3.3 inside a contact solver.** The rule is well supported for free bodies. Its
   interaction with contacts and joints is untested, and I found it in this run, so it has
   had less scrutiny than the rest.
2. **8.3's trade.** Soft contacts rest deeper under load, and joints sag by the same
   formula: at the proposed 60 Hz a 10-body chain with a 100 times heavier end uses
   14.91 mm of AT-12-02's 20 mm before anything moves. The limits in ACCEPTANCE were
   chosen as product requirements; the defaults that meet them are not known yet.
3. **6.4's 5% face preference, and 7.2 and 7.3.** The preference is a standard idea with my own number. The test by
   the directions of the surface, the order in which contacts are left out (7.3, rule 5) and the net (rule 7) are my
   own; a throwaway engine and AT-07-01, 07-06 and 07-07 are all that stands behind them (Phase 7 plan run).
4. **10.2's sweep rules (fix run).** Three parts are my own design and have only a model
   against a plane behind them: the overlap allowed to a pair already in contact; its
   mesh-triangle version (flat seams are the case it was written for; a concave seam
   leaves a slit); and carrying a body along with the kinematic shape it hit. The lower
   sweep threshold makes almost every moving body a swept body, and its cost is not
   measured. **10.4's dynamic-against-dynamic rule:** moving back only the bullet can leave
   a small overlap when the other body moves fast. The 5 m/s limit is a guess to be
   measured.
5. **Sources marked UNVERIFIED** (the splitting literature, two Box2D details, Jolt's
   gyroscopic rule). None of them carries a derivation here; each is context.
6. **The default numbers in section 1** that are "own choice".
7. **8.4's anchor rule for round shapes (fix run).** My own rule, with arithmetic behind
   the fault it removes and nothing yet behind the rule itself. A capsule that rolls and
   yaws at once is the case I have thought about least.
8. **6.8's EPA (D-058).** Its numbers come from one engine that passes the tests, and its source was
   not opened. Flat and nearly flat hulls are where such a search goes wrong. The check and the
   counted fall back are there for that; how often they are needed in a pile is not known.
9. **6.5's 1 degree and 6.6's lying edge.** Both change which points a leaning box stands on. A
   single pair can be judged today, a stack cannot before Phase 8.
