//! Pass rules and models for AT-03-11 (forces and impulses) and AT-03-13 (damping).
//! Written from Newton's second law for a rigid body and from `docs/spec/MATH.md` 3.5.
//! Nothing here comes from the engine.
//!
//! As in `p03_rigid.rs`: a **pass rule** looks at a result and says yes or no; the
//! **reference model** does the arithmetic in `f32`, the way an honest engine would, and
//! the rule must accept it (or the tolerance cannot be met); a **wrong model** must be
//! rejected.

use super::num::*;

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
