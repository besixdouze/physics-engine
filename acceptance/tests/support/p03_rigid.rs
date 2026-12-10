//! Oracles and models for the motion tests (AT-03-01, 04, 05, 06). `f64`, written from
//! `docs/spec/MATH.md` 3. Nothing here comes from the engine.
//!
//! Three kinds of thing live here, and the tests keep them apart:
//! - **closed forms** that give the expected value (free fall, the flip interval);
//! - **pass rules**: functions that look at a trajectory and say yes or no. The engine's
//!   trajectory and every model's trajectory go through the same function;
//! - **models**: a reference model of the rule in `MATH.md` (the pass rule must accept it,
//!   or the tolerance cannot be met) and deliberately wrong models (the pass rule must
//!   reject them: the N-oracle checks of `docs/spec/ACCEPTANCE.md` section 1).

use super::num::*;

// ---------------------------------------------------------------- free fall (AT-03-01)

/// One free-fall case. Every number is the exact `f64` of the `f32` the engine is given.
#[derive(Clone, Copy, Debug)]
pub struct FallCase {
    pub g: f64,
    pub v0: f64,
    pub y0: f64,
    /// The substep the engine steps with.
    pub h: f64,
    pub substeps: u32,
    pub ticks: u32,
}

/// What the test knows after one tick.
#[derive(Clone, Copy, Debug)]
pub struct FallRow {
    /// Substeps taken so far.
    pub n: u64,
    /// `y0 + v0 N h - g h^2 N (N + 1) / 2` (`MATH.md` 3.1).
    pub y: f64,
    /// `(N + 1) ulp(Ymax) + h N^2 ulp(Vmax)`, with the largest sizes on the path so far.
    pub bound: f64,
    /// `g h^2 N`: how far explicit Euler is from the formula.
    pub euler_gap: f64,
}

pub fn fall_table(c: &FallCase) -> Vec<FallRow> {
    let total = u64::from(c.ticks) * u64::from(c.substeps);
    let (mut y_max, mut v_max) = (c.y0.abs(), c.v0.abs());
    let mut rows = Vec::with_capacity(c.ticks as usize);
    for n in 1..=total {
        let nf = n as f64;
        let y = c.y0 + c.v0 * nf * c.h - c.g * c.h * c.h * nf * (nf + 1.0) / 2.0;
        let v = c.v0 - c.g * c.h * nf;
        y_max = y_max.max(y.abs());
        v_max = v_max.max(v.abs());
        if n % u64::from(c.substeps) == 0 {
            let bound = (nf + 1.0) * ulp32(y_max) + c.h * nf * nf * ulp32(v_max);
            rows.push(FallRow {
                n,
                y,
                bound,
                euler_gap: c.g * c.h * c.h * nf,
            });
        }
    }
    rows
}

/// A case is resolving if after some tick explicit Euler is more than twice the bound
/// away from the formula (AT-03-01).
pub fn fall_resolving(table: &[FallRow]) -> bool {
    table.iter().any(|row| row.euler_gap > 2.0 * row.bound)
}

/// The pass rule of AT-03-01: after every tick the height is within the bound.
pub fn fall_rule(table: &[FallRow], heights: &[f64]) -> Result<(), String> {
    if heights.len() != table.len() {
        return Err(format!(
            "{} heights for {} ticks",
            heights.len(),
            table.len()
        ));
    }
    for (tick, (row, y)) in table.iter().zip(heights).enumerate() {
        if !within((y - row.y).abs(), row.bound) {
            return Err(format!(
                "tick {}: y = {y}, formula {}, off by {:e} m, bound {:e} m",
                tick + 1,
                row.y,
                (y - row.y).abs(),
                row.bound
            ));
        }
    }
    Ok(())
}

/// Semi-implicit Euler in `f32`, the way `MATH.md` 3.1 writes it: the reference model.
pub fn fall_model_reference(c: &FallCase) -> Vec<f64> {
    let (g, h) = (c.g as f32, c.h as f32);
    let (mut y, mut v) = (c.y0 as f32, c.v0 as f32);
    let mut out = Vec::new();
    for _ in 0..c.ticks {
        for _ in 0..c.substeps {
            v += h * -g;
            y += h * v;
        }
        out.push(f64::from(y));
    }
    out
}

/// Explicit Euler (the position moves with the old velocity): the wrong model.
pub fn fall_model_explicit(c: &FallCase) -> Vec<f64> {
    let (g, h) = (c.g as f32, c.h as f32);
    let (mut y, mut v) = (c.y0 as f32, c.v0 as f32);
    let mut out = Vec::new();
    for _ in 0..c.ticks {
        for _ in 0..c.substeps {
            y += h * v;
            v += h * -g;
        }
        out.push(f64::from(y));
    }
    out
}

// ---------------------------------------------------------------- free rotation

/// A free body: its inertia about the centre of mass in body axes, the principal moments
/// (ascending) and unit principal axes in body axes, and the step.
#[derive(Clone, Copy, Debug)]
pub struct Rotor {
    pub inertia: M3,
    pub moments: V3,
    pub axes: [V3; 3],
    /// The substep, the exact `f64` of the engine's `f32`.
    pub h: f64,
    pub substeps: u32,
}

/// Orientation (body axes to world axes) and world angular velocity.
#[derive(Clone, Copy, Debug)]
pub struct Spin {
    pub q: Q4,
    pub w: V3,
}

impl Rotor {
    pub fn new(inertia: M3, h: f64, substeps: u32) -> Rotor {
        let (moments, mut axes) = sym_eigen(inertia);
        // A right-handed triad.
        if dot(cross(axes[0], axes[1]), axes[2]) < 0.0 {
            axes[2] = scale(axes[2], -1.0);
        }
        Rotor {
            inertia,
            moments,
            axes,
            h,
            substeps,
        }
    }

    /// The angular velocity along the three principal axes.
    pub fn rates(&self, s: &Spin) -> V3 {
        let w_body = mat_vec(mat_t(qmat(s.q)), s.w);
        [
            dot(self.axes[0], w_body),
            dot(self.axes[1], w_body),
            dot(self.axes[2], w_body),
        ]
    }

    /// World angular velocity from the principal components of the angular momentum.
    fn spin_from(&self, q: Q4, p: V3) -> Spin {
        let mut w_body = [0.0; 3];
        for i in 0..3 {
            w_body = add(w_body, scale(self.axes[i], p[i] / self.moments[i]));
        }
        Spin {
            q,
            w: mat_vec(qmat(q), w_body),
        }
    }

    fn momentum_principal(&self, s: &Spin) -> V3 {
        let r = self.rates(s);
        [
            self.moments[0] * r[0],
            self.moments[1] * r[1],
            self.moments[2] * r[2],
        ]
    }

    /// Rotational energy `w . I w / 2`, from the tensor (no principal axes involved).
    pub fn energy(&self, s: &Spin) -> f64 {
        0.5 * dot(s.w, self.momentum_world(s))
    }

    /// World angular momentum `R I R^T w`.
    pub fn momentum_world(&self, s: &Spin) -> V3 {
        let r = qmat(s.q);
        mat_vec(r, mat_vec(self.inertia, mat_vec(mat_t(r), s.w)))
    }

    pub fn equal_moments(&self) -> bool {
        (self.moments[2] - self.moments[0]).abs() <= 1e-9 * self.moments[2]
    }
}

/// Complete elliptic integral of the first kind, parameter `m = k^2`, by the
/// arithmetic-geometric mean: `K(m) = pi / (2 agm(1, sqrt(1 - m)))` (Abramowitz and
/// Stegun, "Handbook of Mathematical Functions", 17.6).
pub fn elliptic_k(m: f64) -> f64 {
    let (mut a, mut b) = (1.0, (1.0 - m).sqrt());
    for _ in 0..60 {
        (a, b) = ((a + b) / 2.0, (a * b).sqrt());
    }
    std::f64::consts::PI / (2.0 * a)
}

/// The time between two sign changes of the middle-axis angular velocity: half a period
/// (`MATH.md` 3.4; Landau and Lifshitz, "Mechanics", section 37). `moments` ascending and
/// distinct, `rates` along the principal axes.
pub fn flip_interval(moments: V3, rates: V3) -> f64 {
    let [i1, i2, i3] = moments;
    let l2: f64 = (0..3).map(|i| (moments[i] * rates[i]).powi(2)).sum();
    let e2: f64 = (0..3).map(|i| moments[i] * rates[i] * rates[i]).sum();
    let period = if l2 > e2 * i2 {
        let m = (i2 - i1) * (e2 * i3 - l2) / ((i3 - i2) * (l2 - e2 * i1));
        4.0 * elliptic_k(m) * (i1 * i2 * i3 / ((i3 - i2) * (l2 - e2 * i1))).sqrt()
    } else {
        let m = (i3 - i2) * (l2 - e2 * i1) / ((i2 - i1) * (e2 * i3 - l2));
        4.0 * elliptic_k(m) * (i1 * i2 * i3 / ((i2 - i1) * (e2 * i3 - l2))).sqrt()
    };
    period / 2.0
}

/// Euler's equations in principal axes, `I w_dot = (I w) x w`, by classical Runge-Kutta
/// with step `dt`. Returns the times at which the middle rate changes sign. The second
/// oracle for the flip interval (`ACCEPTANCE.md` section 1, "Reference integrators").
pub fn rk4_flip_times(moments: V3, rates: V3, t_end: f64, dt: f64) -> Vec<f64> {
    let rhs = |w: V3| {
        let t = cross([moments[0] * w[0], moments[1] * w[1], moments[2] * w[2]], w);
        [t[0] / moments[0], t[1] / moments[1], t[2] / moments[2]]
    };
    let (mut w, mut t, mut flips) = (rates, 0.0, Vec::new());
    while t < t_end {
        let k1 = rhs(w);
        let k2 = rhs(add(w, scale(k1, dt / 2.0)));
        let k3 = rhs(add(w, scale(k2, dt / 2.0)));
        let k4 = rhs(add(w, scale(k3, dt)));
        let next = add(
            w,
            scale(
                add(add(k1, scale(k2, 2.0)), add(scale(k3, 2.0), k4)),
                dt / 6.0,
            ),
        );
        if w[1] * next[1] < 0.0 {
            flips.push(t + dt * w[1] / (w[1] - next[1]));
        }
        (w, t) = (next, t + dt);
    }
    flips
}

/// The update rules a trajectory can be made with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    /// `MATH.md` 3.3: five rational turns about the principal axes; one turn about `w` for
    /// three equal moments. The reference.
    Splitting,
    /// The first text of `MATH.md` 3.3: the turns are about the body's axes, not its
    /// principal axes. Wrong when the two differ (review finding R9).
    SplittingBodyAxes,
    /// Explicit Euler on the gyroscopic term, then the exact turn by the new velocity.
    ExplicitEuler,
    /// Implicit Euler with one Newton step (E. Catto, "Physics for Game Programmers:
    /// Numerical Methods", GDC 2015), then the exact turn. `MATH.md` 3.3 gives the formula.
    ImplicitOneNewton,
    /// The angular velocity never changes: no gyroscopic term at all.
    ConstantVelocity,
    /// `q += h/2 (w, 0) q` and no normalisation.
    FirstOrderNoNormalise,
    /// The body turns by half the angle each step.
    HalfAngle,
    /// `q += h/2 q (w, 0)`, normalised: the body-frame form of the derivative, used with a
    /// world-frame angular velocity (`MATH.md` 2.3 says why that is wrong).
    RightMultiplied,
}

fn solve3(m: M3, b: V3) -> V3 {
    let det = |a: M3| dot(a[0], cross(a[1], a[2]));
    let d = det(m);
    let mut out = [0.0; 3];
    for k in 0..3 {
        let mut mk = m;
        for row in 0..3 {
            mk[row][k] = b[row];
        }
        out[k] = det(mk) / d;
    }
    out
}

fn skew(v: V3) -> M3 {
    [[0.0, -v[2], v[1]], [v[2], 0.0, -v[0]], [-v[1], v[0], 0.0]]
}

/// One substep of free rotation.
pub fn step(rotor: &Rotor, s: Spin, model: Model) -> Spin {
    let h = rotor.h;
    let turn_world = |q: Q4, w: V3, time: f64| qnormalize(qmul(qexp(scale(w, time)), q));
    match model {
        Model::Splitting | Model::SplittingBodyAxes => {
            if model == Model::Splitting && rotor.equal_moments() {
                let t = scale(s.w, h / 2.0);
                let turned = qmul([t[0], t[1], t[2], 1.0], s.q);
                return Spin {
                    q: qnormalize(turned),
                    w: s.w,
                };
            }
            let mut p = rotor.momentum_principal(&s);
            let mut q = s.q;
            for (i, part) in [(0usize, 0.5), (1, 0.5), (2, 1.0), (1, 0.5), (0, 0.5)] {
                let t = part * h * p[i] / rotor.moments[i] / 2.0;
                let (cos, sin) = ((1.0 - t * t) / (1.0 + t * t), 2.0 * t / (1.0 + t * t));
                // P turns about axis i by minus the angle.
                let (j, k) = ((i + 1) % 3, (i + 2) % 3);
                (p[j], p[k]) = (p[j] * cos + p[k] * sin, -p[j] * sin + p[k] * cos);
                // The body turns by plus the angle about its own principal axis i.
                let axis = if model == Model::Splitting {
                    rotor.axes[i]
                } else {
                    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]][i]
                };
                let n = (1.0 + t * t).sqrt();
                q = qmul(
                    q,
                    [t * axis[0] / n, t * axis[1] / n, t * axis[2] / n, 1.0 / n],
                );
            }
            rotor.spin_from(qnormalize(q), p)
        }
        Model::ExplicitEuler => {
            let r = rotor.rates(&s);
            let m = rotor.moments;
            let torque = cross([m[0] * r[0], m[1] * r[1], m[2] * r[2]], r);
            let r2 = [
                r[0] + h * torque[0] / m[0],
                r[1] + h * torque[1] / m[1],
                r[2] + h * torque[2] / m[2],
            ];
            // A turn about `w` leaves `w` where it is, so the world velocity is `next.w`.
            let next = rotor.spin_from(s.q, [m[0] * r2[0], m[1] * r2[1], m[2] * r2[2]]);
            Spin {
                q: turn_world(s.q, next.w, h),
                w: next.w,
            }
        }
        Model::ImplicitOneNewton => {
            // f = h w x (I w); J = I + h (skew(w) I - skew(I w)); w <- w - J^-1 f.
            let r = rotor.rates(&s);
            let m = rotor.moments;
            let lw = [m[0] * r[0], m[1] * r[1], m[2] * r[2]];
            let f = scale(cross(r, lw), h);
            let (sw, sl) = (skew(r), skew(lw));
            let mut jac = [[0.0; 3]; 3];
            for row in 0..3 {
                for col in 0..3 {
                    jac[row][col] = if row == col { m[col] } else { 0.0 }
                        + h * (sw[row][col] * m[col] - sl[row][col]);
                }
            }
            let r2 = sub(r, solve3(jac, f));
            let next = rotor.spin_from(s.q, [m[0] * r2[0], m[1] * r2[1], m[2] * r2[2]]);
            Spin {
                q: turn_world(s.q, next.w, h),
                w: next.w,
            }
        }
        Model::ConstantVelocity => Spin {
            q: turn_world(s.q, s.w, h),
            w: s.w,
        },
        Model::FirstOrderNoNormalise => {
            let d = qmul([s.w[0], s.w[1], s.w[2], 0.0], s.q);
            let q = [
                s.q[0] + 0.5 * h * d[0],
                s.q[1] + 0.5 * h * d[1],
                s.q[2] + 0.5 * h * d[2],
                s.q[3] + 0.5 * h * d[3],
            ];
            Spin { q, w: s.w }
        }
        Model::HalfAngle => Spin {
            q: turn_world(s.q, s.w, h / 2.0),
            w: s.w,
        },
        Model::RightMultiplied => {
            let d = qmul(s.q, [s.w[0], s.w[1], s.w[2], 0.0]);
            let q = qnormalize([
                s.q[0] + 0.5 * h * d[0],
                s.q[1] + 0.5 * h * d[1],
                s.q[2] + 0.5 * h * d[2],
                s.q[3] + 0.5 * h * d[3],
            ]);
            Spin { q, w: s.w }
        }
    }
}

/// The limits of the world-level part of AT-03-03: "a rotation about a non-principal axis
/// moves a body point at `w x r`".
#[derive(Clone, Copy, Debug)]
pub struct PointSpeedLimits {
    /// The share of `|w x r|` allowed for each unit of `|w| h`: the chord of the turn
    /// against its tangent.
    pub share_per_wh: f64,
    /// The multiple of `h |w_dot| |r|` allowed: the angular velocity of a body with unequal
    /// moments changes during the step.
    pub share_per_wdot_h: f64,
    /// The rounding of the stored orientation: this many ulp of `|r|`, over `h`.
    pub rounding_ulp: f64,
}

/// The size of the angular acceleration of a free body: Euler's equations in principal
/// axes, `I w_dot = (I w) x w` (the same right-hand side as `rk4_flip_times`). A rotation
/// does not change the size, so this is also its size in world axes.
pub fn free_angular_acceleration(rotor: &Rotor, s: &Spin) -> f64 {
    let (r, m) = (rotor.rates(s), rotor.moments);
    let t = cross([m[0] * r[0], m[1] * r[1], m[2] * r[2]], r);
    norm([t[0] / m[0], t[1] / m[1], t[2] / m[2]])
}

/// The pass rule of the world-level part of AT-03-03. Over one substep from the
/// orientation `before.q` with the world angular velocity `before.w` to the orientation
/// `after`, the body point `p` (body axes, from the centre of mass) moves at `w x r`:
///
/// `|(r1 - r0) / h - w x r0| <= a |w| h |w x r0| + b h |w_dot| |p| + c ulp(|p|) / h`
///
/// with `a`, `b` and `c` the three limits. The engine's orientations and every model's go
/// through this function.
pub fn body_point_rule(
    rotor: &Rotor,
    before: &Spin,
    after: Q4,
    p: V3,
    limits: &PointSpeedLimits,
) -> Result<(), String> {
    let h = rotor.h;
    let r0 = qrot(qnormalize(before.q), p);
    let r1 = qrot(qnormalize(after), p);
    let speed = scale(sub(r1, r0), 1.0 / h);
    let want = cross(before.w, r0);
    let allowed = limits.share_per_wh * norm(before.w) * h * norm(want)
        + limits.share_per_wdot_h * h * free_angular_acceleration(rotor, before) * norm(p)
        + limits.rounding_ulp * ulp32(norm(p)) / h;
    let error = norm(sub(speed, want));
    if within(error, allowed) {
        Ok(())
    } else {
        Err(format!(
            "the body point {p:?} moves at {speed:?}, w x r = {want:?}, off by {error:e} m/s (allowed {allowed:e})"
        ))
    }
}

/// The state after every tick, `ticks` of them.
pub fn run(rotor: &Rotor, start: Spin, ticks: usize, model: Model) -> Vec<Spin> {
    let mut s = start;
    let mut out = Vec::with_capacity(ticks);
    for _ in 0..ticks {
        for _ in 0..rotor.substeps {
            s = step(rotor, s, model);
        }
        out.push(s);
    }
    out
}

/// A state as an engine keeps it: every component rounded to the nearest `f32`
/// (`docs/spec/SNAPSHOT.md` 4 stores the orientation and the angular velocity as `f32`).
pub fn stored_f32(s: Spin) -> Spin {
    Spin {
        q: s.q.map(|x| f64::from(x as f32)),
        w: s.w.map(|x| f64::from(x as f32)),
    }
}

/// As `run`, with the state rounded to `f32` at the start and after every substep: the
/// arithmetic of a step in `f64`, the state between steps in `f32`. No engine whose state
/// is `f32` can do better than this, so a rule for the engine must accept it (second test
/// review, finding B1: the model of `run` keeps `f64` between steps, and a rule that only
/// that model can meet fails every honest engine).
pub fn run_stored_f32(rotor: &Rotor, start: Spin, ticks: usize, model: Model) -> Vec<Spin> {
    let mut s = stored_f32(start);
    let mut out = Vec::with_capacity(ticks);
    for _ in 0..ticks {
        for _ in 0..rotor.substeps {
            s = stored_f32(step(rotor, s, model));
        }
        out.push(s);
    }
    out
}

/// The times at which the middle-axis rate changes sign, by linear interpolation between
/// ticks. `states[k]` is the state after tick `k + 1`.
pub fn flip_times(rotor: &Rotor, start: &Spin, states: &[Spin]) -> Vec<f64> {
    let tick = rotor.h * f64::from(rotor.substeps);
    let mut before = rotor.rates(start)[1];
    let mut flips = Vec::new();
    for (k, s) in states.iter().enumerate() {
        let after = rotor.rates(s)[1];
        if before * after < 0.0 {
            flips.push((k as f64 + before / (before - after)) * tick);
        }
        before = after;
    }
    flips
}

/// The pass rule of AT-03-04: the middle-axis rate changes sign at least `intervals + 1`
/// times, and each of the first `intervals` times between sign changes is the closed form
/// within `tol`. AT-03-04 asks for four intervals. Returns the largest error.
pub fn flip_rule(
    rotor: &Rotor,
    start: &Spin,
    states: &[Spin],
    tol: f64,
    intervals: usize,
) -> Result<f64, String> {
    let want = flip_interval(rotor.moments, rotor.rates(start));
    let flips = flip_times(rotor, start, states);
    if flips.len() < intervals + 1 {
        return Err(format!(
            "{} sign changes of the middle-axis rate; {} are needed",
            flips.len(),
            intervals + 1
        ));
    }
    let mut worst: f64 = 0.0;
    for k in 0..intervals {
        let error = ((flips[k + 1] - flips[k]) - want).abs() / want;
        worst = worst.max(error);
        if !within(error, tol) {
            return Err(format!(
                "interval {} is {} s, closed form {want} s, off by {:.4}% (allowed {:.2}%)",
                k + 1,
                flips[k + 1] - flips[k],
                100.0 * error,
                100.0 * tol
            ));
        }
    }
    Ok(worst)
}

/// The limits of AT-03-05.
#[derive(Clone, Copy, Debug)]
pub struct ConservationLimits {
    pub energy: f64,
    pub momentum_size: f64,
    pub momentum_angle: f64,
}

/// The pass rule of AT-03-05: at every tick the energy, the size of the world angular
/// momentum and its direction are within the limits of their starting values.
pub fn conservation_rule(
    rotor: &Rotor,
    start: &Spin,
    states: &[Spin],
    limits: &ConservationLimits,
) -> Result<(), String> {
    let e0 = rotor.energy(start);
    let l0 = rotor.momentum_world(start);
    for (k, s) in states.iter().enumerate() {
        let e = rotor.energy(s);
        if !within((e / e0 - 1.0).abs(), limits.energy) {
            return Err(format!(
                "tick {}: energy changed by {:.4}%",
                k + 1,
                100.0 * (e / e0 - 1.0)
            ));
        }
        let l = rotor.momentum_world(s);
        if !within((norm(l) / norm(l0) - 1.0).abs(), limits.momentum_size) {
            return Err(format!(
                "tick {}: size of the angular momentum changed by {:.4}%",
                k + 1,
                100.0 * (norm(l) / norm(l0) - 1.0)
            ));
        }
        let angle = norm(cross(l, l0)).atan2(dot(l, l0));
        if !within(angle, limits.momentum_angle) {
            return Err(format!(
                "tick {}: the angular momentum turned by {:.4} degrees",
                k + 1,
                angle.to_degrees()
            ));
        }
    }
    Ok(())
}

/// The limits of AT-03-06.
#[derive(Clone, Copy, Debug)]
pub struct OrientationLimits {
    pub length: f64,
    pub angle_share: f64,
    pub angle_floor: f64,
}

/// The pass rule of AT-03-06 for a body with three equal moments and angular velocity
/// `w`: every stored quaternion has length 1 within `limits.length`, and the rotation
/// turned so far, summed tick by tick as a rotation vector so that whole turns are
/// counted, differs from `w t` by at most `angle_share (|w| h)^2` of the angle `|w| t`
/// plus `angle_floor`.
pub fn orientation_rule(
    w: V3,
    h: f64,
    substeps: u32,
    start: Q4,
    orientations: &[Q4],
    limits: &OrientationLimits,
) -> Result<(), String> {
    let (length_tol, angle_share, angle_floor) =
        (limits.length, limits.angle_share, limits.angle_floor);
    let mut turned = [0.0; 3];
    let mut before = start;
    for (k, q) in orientations.iter().enumerate() {
        if !within((qlen(*q) - 1.0).abs(), length_tol) {
            return Err(format!("tick {}: quaternion length {}", k + 1, qlen(*q)));
        }
        turned = add(
            turned,
            qlog(qmul(qnormalize(*q), qconj(qnormalize(before)))),
        );
        before = *q;
        let t = (k as f64 + 1.0) * h * f64::from(substeps);
        let angle = norm(w) * t;
        let allowed = angle_share * (norm(w) * h).powi(2) * angle + angle_floor;
        let error = norm(sub(turned, scale(w, t)));
        if !within(error, allowed) {
            return Err(format!(
                "tick {}: turned {:?} rad, expected {:?} rad, off by {error:e} rad (allowed {allowed:e})",
                k + 1,
                turned,
                scale(w, t)
            ));
        }
    }
    Ok(())
}
