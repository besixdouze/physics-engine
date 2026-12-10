//! Pass rules and models for AT-03-11 (forces and impulses) and AT-03-13 (damping).
//! Written from Newton's second law for a rigid body and from `docs/spec/MATH.md` 3.5.
//! Nothing here comes from the engine.
//!
//! As in `p03_rigid.rs`: a **pass rule** looks at a result and says yes or no; the
//! **reference model** does the arithmetic in `f32`, the way an honest engine would, and
//! the rule must accept it (or the tolerance cannot be met); a **wrong model** must be
//! rejected. The models added in the plan fix run 3 (`turn_model`, `recentre_model`) do
//! the arithmetic in `f64` and round every stored number to `f32`, which is what
//! `docs/DECISIONS.md` D-033 fixes for the engine ("sums of products are computed in
//! `f64` and rounded once").

use super::mass::Principal;
use super::num::*;
use super::rigid::{self, Model, Rotor, Spin};

/// The mass properties a body is said to have: by the engine (what it reports) or by a
/// model (what it stores). Every number is the exact `f64` of an `f32`.
#[derive(Clone, Copy, Debug)]
pub struct Stored {
    pub mass: f64,
    /// Centre of mass in body axes.
    pub center: V3,
    /// Principal moments about the centre of mass.
    pub moments: V3,
    /// The rotation from principal axes to body axes, as a matrix.
    pub axes: M3,
}

/// Origin, orientation, velocity of the centre of mass and angular velocity, world axes.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub origin: V3,
    pub q: Q4,
    pub v: V3,
    pub w: V3,
}

pub fn world_center(stored: &Stored, origin: V3, q: Q4) -> V3 {
    add(origin, mat_vec(qmat(qnormalize(q)), stored.center))
}

/// `R Q D^-1 Q^T R^T`: the inverse inertia in world axes.
pub fn inverse_inertia_world(stored: &Stored, q: Q4) -> M3 {
    let a = mat_mul(qmat(qnormalize(q)), stored.axes);
    let d = mat_diag([
        1.0 / stored.moments[0],
        1.0 / stored.moments[1],
        1.0 / stored.moments[2],
    ]);
    mat_mul(a, mat_mul(d, mat_t(a)))
}

fn close(name: &str, i: usize, got: f64, want: f64, term: f64, ulps: f64) -> Result<(), String> {
    let error = (got - want).abs() / ulp32(term);
    if error <= ulps {
        Ok(())
    } else {
        Err(format!(
            "{name}[{i}] is {got:e}, expected {want:e}: off by {error:.2} ulp of the largest term {term:e} (allowed {ulps})"
        ))
    }
}

/// The pass rule of AT-03-11 for one impulse `P` at the world point `point`:
/// `v' = v + P / m` and `w' = w + I_world^-1 (r x P)`, `r` from the centre of mass.
///
/// "The largest term" is, for a component of `v'`, the largest of `|v|`, `|P / m|` and
/// `|v'|` in that component. For `w'` it is the largest of that component of `w` and
/// `|P| L / I_min`, where `L` is the largest of `|point|`, `|centre of mass|` and `|r|`:
/// `r` is a difference of two world positions, so it carries their rounding.
pub fn impulse_rule(
    stored: &Stored,
    before: &Pose,
    impulse: V3,
    point: V3,
    after: (V3, V3),
    ulps: f64,
) -> Result<(), String> {
    let dv = scale(impulse, 1.0 / stored.mass);
    for i in 0..3 {
        let want = before.v[i] + dv[i];
        let term = before.v[i].abs().max(dv[i].abs()).max(want.abs());
        close("linear velocity", i, after.0[i], want, term, ulps)?;
    }
    let x = world_center(stored, before.origin, before.q);
    let r = sub(point, x);
    let dw = mat_vec(inverse_inertia_world(stored, before.q), cross(r, impulse));
    let reach = norm(point).max(norm(x)).max(norm(r));
    let least = stored.moments[0]
        .min(stored.moments[1])
        .min(stored.moments[2]);
    let size = norm(impulse) * reach / least;
    for i in 0..3 {
        let want = before.w[i] + dw[i];
        close(
            "angular velocity",
            i,
            after.1[i],
            want,
            before.w[i].abs().max(size),
            ulps,
        )?;
    }
    Ok(())
}

type F3 = [f32; 3];
type FM = [F3; 3];

fn f3(v: V3) -> F3 {
    [v[0] as f32, v[1] as f32, v[2] as f32]
}

fn d3(v: F3) -> V3 {
    [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])]
}

fn fm(m: M3) -> FM {
    [f3(m[0]), f3(m[1]), f3(m[2])]
}

fn cross32(a: F3, b: F3) -> F3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn mat_vec32(m: &FM, v: F3) -> F3 {
    let row = |r: &F3| r[0] * v[0] + r[1] * v[1] + r[2] * v[2];
    [row(&m[0]), row(&m[1]), row(&m[2])]
}

fn mat_t32(m: &FM) -> FM {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}

fn mat_mul32(a: &FM, b: &FM) -> FM {
    let bt = mat_t32(b);
    [
        mat_vec32(&bt, a[0]),
        mat_vec32(&bt, a[1]),
        mat_vec32(&bt, a[2]),
    ]
}

/// The rotation matrix of a unit quaternion, in `f32` arithmetic.
fn qmat32(q: Q4) -> FM {
    let (x, y, z, w) = (q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32);
    [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - w * z),
            2.0 * (x * z + w * y),
        ],
        [
            2.0 * (x * y + w * z),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - w * x),
        ],
        [
            2.0 * (x * z - w * y),
            2.0 * (y * z + w * x),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ]
}

/// The reference model of an impulse: every operation in `f32`. Returns the new linear
/// and angular velocity.
pub fn impulse_model_reference(stored: &Stored, before: &Pose, impulse: V3, point: V3) -> (V3, V3) {
    let (p, at) = (f3(impulse), f3(point));
    let rot = qmat32(before.q);
    let c = mat_vec32(&rot, f3(stored.center));
    let o = f3(before.origin);
    let x = [o[0] + c[0], o[1] + c[1], o[2] + c[2]];
    let r = [at[0] - x[0], at[1] - x[1], at[2] - x[2]];
    let torque = cross32(r, p);
    let a = mat_mul32(&rot, &fm(stored.axes));
    let in_axes = mat_vec32(&mat_t32(&a), torque);
    let m = f3(stored.moments);
    let dw = mat_vec32(
        &a,
        [
            in_axes[0] * (1.0 / m[0]),
            in_axes[1] * (1.0 / m[1]),
            in_axes[2] * (1.0 / m[2]),
        ],
    );
    let inverse_mass = 1.0 / stored.mass as f32;
    let (v, w) = (f3(before.v), f3(before.w));
    let v = [
        v[0] + p[0] * inverse_mass,
        v[1] + p[1] * inverse_mass,
        v[2] + p[2] * inverse_mass,
    ];
    (d3(v), d3([w[0] + dw[0], w[1] + dw[1], w[2] + dw[2]]))
}

/// The wrong model of AT-03-11's negative check: `dw = (r x P) / I_scalar`, with the mean
/// of the three moments as the scalar. Exact arithmetic otherwise.
pub fn impulse_model_scalar_inertia(
    stored: &Stored,
    before: &Pose,
    impulse: V3,
    point: V3,
) -> (V3, V3) {
    let r = sub(point, world_center(stored, before.origin, before.q));
    let mean = (stored.moments[0] + stored.moments[1] + stored.moments[2]) / 3.0;
    let dw = scale(cross(r, impulse), 1.0 / mean);
    (
        add(before.v, scale(impulse, 1.0 / stored.mass)),
        add(before.w, dw),
    )
}

/// The wrong model named under "Catches" in AT-03-11: the impulse acts at the centre of
/// mass, wherever it was applied.
pub fn impulse_model_at_centre(stored: &Stored, before: &Pose, impulse: V3) -> (V3, V3) {
    (add(before.v, scale(impulse, 1.0 / stored.mass)), before.w)
}

/// The pass rule of AT-03-11 for a constant acceleration `a` (a force over the mass, or
/// gravity times the gravity scale): after `N` substeps, `v = v0 + N h a`. `speeds[k]` is
/// the velocity after tick `k + 1`. The largest term of a component is the largest of
/// `|v0|`, `|N h a|` and `|v|` in that component.
pub fn push_rule(
    v0: V3,
    accel: V3,
    h: f64,
    substeps: u32,
    speeds: &[V3],
    ulps: f64,
) -> Result<(), String> {
    for (k, v) in speeds.iter().enumerate() {
        let n = ((k + 1) * substeps as usize) as f64;
        for i in 0..3 {
            let dv = n * h * accel[i];
            let want = v0[i] + dv;
            let term = v0[i].abs().max(dv.abs()).max(want.abs());
            close("velocity", i, v[i], want, term, ulps)
                .map_err(|why| format!("tick {}: {why}", k + 1))?;
        }
    }
    Ok(())
}

/// The reference model of a force: `v += h (F / m)` every substep, in `f32`.
pub fn force_model_reference(
    v0: V3,
    force: V3,
    mass: f64,
    h: f64,
    substeps: u32,
    ticks: u32,
) -> Vec<V3> {
    let inverse_mass = 1.0 / mass as f32;
    let (h, f, mut v) = (h as f32, f3(force), f3(v0));
    let mut out = Vec::new();
    for _ in 0..ticks {
        for _ in 0..substeps {
            for i in 0..3 {
                v[i] += h * (f[i] * inverse_mass);
            }
        }
        out.push(d3(v));
    }
    out
}

/// The reference model of gravity with a gravity scale: `v += h (g s)`, in `f32`.
pub fn gravity_model_reference(
    v0: V3,
    g: V3,
    s: f64,
    h: f64,
    substeps: u32,
    ticks: u32,
) -> Vec<V3> {
    let (h, g, s, mut v) = (h as f32, f3(g), s as f32, f3(v0));
    let mut out = Vec::new();
    for _ in 0..ticks {
        for _ in 0..substeps {
            for i in 0..3 {
                v[i] += h * (g[i] * s);
            }
        }
        out.push(d3(v));
    }
    out
}

/// The wrong model for the gravity scale: the scale is ignored.
pub fn gravity_model_unscaled(v0: V3, g: V3, h: f64, substeps: u32, ticks: u32) -> Vec<V3> {
    (1..=ticks)
        .map(|k| add(v0, scale(g, f64::from(k * substeps) * h)))
        .collect()
}

// ---------------------------------------------------------------- the turning effect

/// `R Q D Q^T R^T`: the inertia about the centre of mass in world axes.
pub fn inertia_world(stored: &Stored, q: Q4) -> M3 {
    let a = mat_mul(qmat(qnormalize(q)), stored.axes);
    mat_mul(a, mat_mul(mat_diag(stored.moments), mat_t(a)))
}

/// The angular momentum about the centre of mass, in world axes: `I_world w`.
pub fn angular_momentum(stored: &Stored, q: Q4, w: V3) -> V3 {
    mat_vec(inertia_world(stored, q), w)
}

/// What a body is given for one tick: a force at a world point and a torque, both in
/// world axes. Either may be zero.
#[derive(Clone, Copy, Debug)]
pub struct Turn {
    pub force: V3,
    pub point: V3,
    pub torque: V3,
}

/// The limits of `turn_rule`, in ulp of the largest term: `command`, and `per_substep`
/// more for every substep of the tick.
#[derive(Clone, Copy, Debug)]
pub struct TurnLimits {
    pub command: f64,
    pub per_substep: f64,
}

/// The pass rule for the turning effect of a force at a point and of a torque (second
/// test review, finding M2; the user's decision of 2026-12-10, `docs/DECISIONS.md`
/// D-036): over one tick of `N` substeps, with no angular damping,
///
/// `L' = L + N h (r x F + T)`
///
/// `L = I_world w` is the angular momentum about the centre of mass in world axes, `F`
/// the force and `T` the torque in world axes, and `r` goes from the centre of mass to the
/// point of the force at the time of the call. This is Euler's law for a rigid body, and
/// it holds to rounding for the step of `docs/spec/MATH.md` 3.2 and 3.3 whatever the body
/// does meanwhile: the kick adds `h I_world^-1 (r x F + T)` to `w`, which is `h (r x F +
/// T)` to `L`, and the free rotation leaves `L` "exactly unchanged" (`MATH.md` 3.3). The
/// force and torque sums are kept as one vector each for the tick (`SNAPSHOT.md` 4), so
/// `r x F` is fixed at the call.
///
/// "The largest term" is the largest of `I_max |w|` before and after, `N h |F| L` and
/// `N h |T|`, where `L` is the largest of `|point|`, `|centre of mass|` and `|r|` (as in
/// `impulse_rule`: `r` is a difference of two world positions). Returns the largest error
/// of a component, in ulp of that term.
pub fn turn_rule(
    stored: &Stored,
    before: &Pose,
    turn: &Turn,
    h: f64,
    substeps: u32,
    after: (Q4, V3),
    limits: &TurnLimits,
) -> Result<f64, String> {
    let x = world_center(stored, before.origin, before.q);
    let r = sub(turn.point, x);
    let n = f64::from(substeps);
    let change = scale(add(cross(r, turn.force), turn.torque), n * h);
    let l0 = angular_momentum(stored, before.q, before.w);
    let l1 = angular_momentum(stored, after.0, after.1);
    let most = stored.moments[0]
        .max(stored.moments[1])
        .max(stored.moments[2]);
    let reach = norm(turn.point).max(norm(x)).max(norm(r));
    let term = (most * norm(before.w))
        .max(most * norm(after.1))
        .max(n * h * norm(turn.force) * reach)
        .max(n * h * norm(turn.torque));
    let allowed = limits.command + limits.per_substep * n;
    let mut worst = 0.0f64;
    for i in 0..3 {
        let want = l0[i] + change[i];
        let error = (l1[i] - want).abs() / ulp32(term);
        if !within(error, allowed) {
            return Err(format!(
                "angular momentum[{i}] is {:e} after the tick, expected {want:e} = {:e} + {substeps} h (r x F + T)[{i}]: \
                 off by {error:.2} ulp of the largest term {term:e} (allowed {allowed})",
                l1[i], l0[i]
            ));
        }
        worst = worst.max(error);
    }
    Ok(worst)
}

/// How a model turns a body that is given a force at a point and a torque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnModel {
    /// The reference: `MATH.md` 2.4, 3.2 and 3.3 with the state of `SNAPSHOT.md` 4.
    Reference,
    /// Wrong: the force acts at the centre of mass wherever it was applied, so there is
    /// no `r x F` (the review's `fake_ignore_point`).
    ForceAtCentre,
    /// Wrong: `r` is taken from the body's origin, not from its centre of mass.
    ArmFromOrigin,
    /// Wrong: the inverse principal moments multiply the world torque as it stands, with
    /// no rotation into the principal axes and back (the review's
    /// `fake_torque_wrong_frame`).
    TorqueUnrotated,
    /// Wrong: the torque given to `apply_torque` is read as a vector in the body's axes.
    TorqueInBodyAxes,
}

/// The state after one tick of a body that was given `turn`, by `model`.
///
/// The arithmetic of a step is done in `f64` and every stored number is an `f32`, as
/// `docs/DECISIONS.md` D-033 has it for the engine: the centre of mass, the torque sum,
/// the inverse principal moments (`SNAPSHOT.md` 4), and the orientation and the angular
/// velocity after every substep. `stored` holds the body's mass properties as `f32`
/// values. The free rotation is `rigid::step` with the splitting of `MATH.md` 3.3.
pub fn turn_model(
    stored: &Stored,
    before: &Pose,
    turn: &Turn,
    h: f64,
    substeps: u32,
    model: TurnModel,
) -> (Q4, V3) {
    let r32 = |v: V3| d3(f3(v));
    let q0 = qnormalize(before.q);
    let center = r32(world_center(stored, before.origin, before.q));
    let arm = match model {
        TurnModel::ForceAtCentre => [0.0; 3],
        TurnModel::ArmFromOrigin => sub(turn.point, before.origin),
        _ => sub(turn.point, center),
    };
    let given = match model {
        TurnModel::TorqueInBodyAxes => mat_vec(qmat(q0), turn.torque),
        _ => turn.torque,
    };
    let torque = r32(add(cross(arm, turn.force), given));
    let inverse = r32([
        1.0 / stored.moments[0],
        1.0 / stored.moments[1],
        1.0 / stored.moments[2],
    ]);
    // The inertia in body axes, from what is stored: Q D Q^T.
    let body_inertia = mat_mul(
        stored.axes,
        mat_mul(
            mat_diag([1.0 / inverse[0], 1.0 / inverse[1], 1.0 / inverse[2]]),
            mat_t(stored.axes),
        ),
    );
    let rotor = Rotor::new(body_inertia, h, substeps);
    let mut s = rigid::stored_f32(Spin { q: q0, w: before.w });
    for _ in 0..substeps {
        let kick = if model == TurnModel::TorqueUnrotated {
            [
                torque[0] * inverse[0],
                torque[1] * inverse[1],
                torque[2] * inverse[2],
            ]
        } else {
            let a = mat_mul(qmat(qnormalize(s.q)), stored.axes);
            let in_axes = mat_vec(mat_t(a), torque);
            mat_vec(
                a,
                [
                    in_axes[0] * inverse[0],
                    in_axes[1] * inverse[1],
                    in_axes[2] * inverse[2],
                ],
            )
        };
        s.w = add(s.w, scale(kick, h));
        s = rigid::stored_f32(rigid::step(&rotor, s, Model::Splitting));
    }
    (s.q, s.w)
}

// ---------------------------------------------------------------- a part attached or removed

/// The pass rule for a moving body whose centre of mass changes place in the body because
/// a shape is attached or removed (`docs/spec/ARCHITECTURE.md` 6; second test review,
/// findings m1 and m2): "The origin stays where it is, and the body keeps moving as it
/// did: the velocity of the new centre of mass is `v + w x (x_com_new - x_com_old)`", with
/// `x_com_new - x_com_old = R(q) (c_new - c_old)` for the centres `c` in the body's frame.
/// Every point of the body keeps its velocity, so the rotation and the angular velocity
/// are the same bits before and after.
///
/// - Velocity: within `ulps` of the largest term, which is the largest of `|v|` and
///   `|w| L`; `L` is the largest of `|x_com_old|`, `|x_com_new|` and their distance. An
///   engine that stores the centre of mass in world axes (`SNAPSHOT.md` 4) takes the
///   shift as a difference of two world positions, so it carries their rounding, as `r`
///   does in `impulse_rule`.
/// - Origin: every component within `origin_ulps` of the largest of `|origin|`,
///   `|x_com_old|` and `|x_com_new|`. The origin is not stored; it is `x_com - R(q) c`
///   (`ARCHITECTURE.md` 6), so what is reported before and after comes from two stored
///   centres of mass, each rounded once, and is rounded once more each time.
///
/// Returns the largest errors: of the velocity and of the origin, each in its own ulp.
pub fn recentre_rule(
    before: &Pose,
    c_old: V3,
    c_new: V3,
    after: &Pose,
    ulps: f64,
    origin_ulps: f64,
) -> Result<(f64, f64), String> {
    if after.q != before.q || after.w != before.w {
        return Err(format!(
            "the rotation or the angular velocity changed: {:?}, {:?} before and {:?}, {:?} after",
            before.q, before.w, after.q, after.w
        ));
    }
    let r = qmat(qnormalize(before.q));
    let (x_old, x_new) = (
        add(before.origin, mat_vec(r, c_old)),
        add(before.origin, mat_vec(r, c_new)),
    );
    let shift = sub(x_new, x_old);
    let want = add(before.v, cross(before.w, shift));
    let reach = norm(x_old).max(norm(x_new)).max(norm(shift));
    let term = norm(before.v).max(norm(before.w) * reach);
    let size = norm(before.origin).max(norm(x_old)).max(norm(x_new));
    let (mut worst_v, mut worst_o) = (0.0f64, 0.0f64);
    for i in 0..3 {
        close("linear velocity", i, after.v[i], want[i], term, ulps)?;
        close(
            "origin",
            i,
            after.origin[i],
            before.origin[i],
            size,
            origin_ulps,
        )?;
        worst_v = worst_v.max((after.v[i] - want[i]).abs() / ulp32(term));
        worst_o = worst_o.max((after.origin[i] - before.origin[i]).abs() / ulp32(size));
    }
    Ok((worst_v, worst_o))
}

/// What a model does with the velocity when the centre of mass changes place in the body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecentreModel {
    /// The reference: `v + w x (x_com_new - x_com_old)`.
    Reference,
    /// Wrong: the number stored as the velocity is kept, so it becomes the velocity of
    /// another point of the body and the body's motion changes.
    VelocityKept,
    /// Wrong: the shift is taken from the new centre to the old.
    ShiftReversed,
    /// Wrong: the centre of mass stays where it was in the world, so the origin moves.
    CentreKept,
}

/// The body before and after its centre of mass moves from `c_old` to `c_new` in the body's
/// frame, by `model`, as an engine reports them that stores the centre of mass in world
/// axes as `f32` (`SNAPSHOT.md` 4) and computes in `f64` (D-033). `start` holds the origin
/// the body was created at.
pub fn recentre_model(start: &Pose, c_old: V3, c_new: V3, model: RecentreModel) -> (Pose, Pose) {
    let r32 = |v: V3| d3(f3(v));
    let r = qmat(qnormalize(start.q));
    let x_old = r32(add(start.origin, mat_vec(r, c_old)));
    let before = Pose {
        origin: r32(sub(x_old, mat_vec(r, c_old))),
        ..*start
    };
    let origin = sub(x_old, mat_vec(r, c_old));
    let x_new = if model == RecentreModel::CentreKept {
        x_old
    } else {
        r32(add(origin, mat_vec(r, c_new)))
    };
    let shift = sub(add(origin, mat_vec(r, c_new)), x_old);
    let v = match model {
        RecentreModel::VelocityKept => start.v,
        RecentreModel::ShiftReversed => r32(sub(start.v, cross(start.w, shift))),
        _ => r32(add(start.v, cross(start.w, shift))),
    };
    let after = Pose {
        origin: r32(sub(x_new, mat_vec(r, c_new))),
        v,
        ..*start
    };
    (before, after)
}

/// Mass properties as the rules of this file take them: the principal axes as a matrix.
pub fn stored_of(p: &Principal) -> Stored {
    let a = p.axes;
    Stored {
        mass: p.mass,
        center: p.center,
        moments: p.moments,
        axes: [
            [a[0][0], a[1][0], a[2][0]],
            [a[0][1], a[1][1], a[2][1]],
            [a[0][2], a[1][2], a[2][2]],
        ],
    }
}

/// The pass rule of AT-03-13: after `N` substeps `v = v0 / (1 + h c)^N`, within
/// `ulps_per_step` ulp of the speed `|v0|` for every step taken.
pub fn damping_rule(
    v0: V3,
    c: f64,
    h: f64,
    substeps: u32,
    speeds: &[V3],
    ulps_per_step: f64,
) -> Result<(), String> {
    let unit = ulp32(norm(v0));
    for (k, v) in speeds.iter().enumerate() {
        let n = (k + 1) * substeps as usize;
        let want = scale(v0, (1.0 + h * c).powi(-(n as i32)));
        let allowed = ulps_per_step * n as f64 * unit;
        let error = max_abs(sub(*v, want));
        if !within(error, allowed) {
            return Err(format!(
                "tick {} ({n} steps): velocity {v:?}, expected {want:?}, off by {:.2} ulp of |v0| per step (allowed {ulps_per_step})",
                k + 1,
                error / (n as f64 * unit)
            ));
        }
    }
    Ok(())
}

/// The reference model of `MATH.md` 3.5: `v <- v / (1 + h c)` every substep, in `f32`.
pub fn damping_model_reference(v0: V3, c: f64, h: f64, substeps: u32, ticks: u32) -> Vec<V3> {
    let (h, c, mut v) = (h as f32, c as f32, f3(v0));
    let mut out = Vec::new();
    for _ in 0..ticks {
        for _ in 0..substeps {
            let divisor = 1.0 + h * c;
            v = [v[0] / divisor, v[1] / divisor, v[2] / divisor];
        }
        out.push(d3(v));
    }
    out
}

/// The wrong model of AT-03-13's negative check: `v0 (1 - h c)^N`.
pub fn damping_model_explicit(v0: V3, c: f64, h: f64, substeps: u32, ticks: u32) -> Vec<V3> {
    (1..=ticks)
        .map(|k| scale(v0, (1.0 - h * c).powi((k * substeps) as i32)))
        .collect()
}
