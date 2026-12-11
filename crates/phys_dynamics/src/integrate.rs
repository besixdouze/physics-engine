//! One substep of one body (`docs/spec/MATH.md` 3.1 to 3.5), and the pushes that act
//! between ticks: forces, torques and impulses.
//!
//! A substep is "kick, then drift" (`MATH.md` 3.2), in this order
//! (`docs/phases/phase-03/PLAN.md`, C2):
//!
//! 1. `v <- v + h (g s + F / m)` (3.1, semi-implicit Euler: the position below moves with
//!    the new velocity). Source: E. Catto, "Physics for Game Programmers: Numerical
//!    Methods", GDC 2015, as `MATH.md` 3.1 cites it.
//! 2. `w <- w + h I_world^-1 T`, with `I_world^-1 = R D R^T`, `R = R(q) R(q_p)` (2.4).
//! 3. Damping: `v <- v / (1 + h c)`, the same form for `w` (3.5).
//! 4. `x <- x + h v`.
//! 5. The free rotation of 3.3: five rational turns about the principal axes, or one turn
//!    about `w` for a body whose three stored moments are equal.
//!
//! **Arithmetic.** Every formula is evaluated in `f64` from the stored `f32` values and
//! each stored number is rounded to `f32` once (`docs/DECISIONS.md` D-033: "sums of
//! products are computed in `f64` and rounded once"). Only `+ - * /` and `sqrt` are used,
//! in one fixed order, so the bits are the same on every platform
//! (`docs/spec/DETERMINISM.md` 4). Nothing here allocates.

use crate::body::{BodyCold, BodyHot, BodyType};
use core::array::from_fn;
use phys_math::{Quat, Vec3};

type V = [f64; 3];
type Q = [f64; 4];
type M = [[f64; 3]; 3];

fn wide(v: Vec3) -> V {
    [f64::from(v.x), f64::from(v.y), f64::from(v.z)]
}

/// The one rounding of a stored vector.
fn narrow(v: V) -> Vec3 {
    Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

fn quat(q: Quat) -> Q {
    [
        f64::from(q.x),
        f64::from(q.y),
        f64::from(q.z),
        f64::from(q.w),
    ]
}

/// The Hamilton product `a * b`, parts in the order `x, y, z, w`.
fn hamilton(a: Q, b: Q) -> Q {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

/// The rotation matrix of `q / |q|`, by rows (the matrix of `Quat::to_rows_f64`, for a
/// quaternion that is already `f64`).
fn rows(q: Q) -> M {
    let [x, y, z, w] = q;
    let s = 2.0 / (x * x + y * y + z * z + w * w);
    [
        [
            1.0 - s * (y * y + z * z),
            s * (x * y - w * z),
            s * (x * z + w * y),
        ],
        [
            s * (x * y + w * z),
            1.0 - s * (x * x + z * z),
            s * (y * z - w * x),
        ],
        [
            s * (x * z - w * y),
            s * (y * z + w * x),
            1.0 - s * (x * x + y * y),
        ],
    ]
}

/// `m v`.
fn apply(m: &M, v: V) -> V {
    from_fn(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2])
}

/// `m^T v`.
fn apply_transposed(m: &M, v: V) -> V {
    from_fn(|j| m[0][j] * v[0] + m[1][j] * v[1] + m[2][j] * v[2])
}

fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn is_zero(v: Vec3) -> bool {
    v.x == 0.0 && v.y == 0.0 && v.z == 0.0
}

/// `R = R(q) R(q_p)`: principal axes to world axes (`MATH.md` 2.4).
fn principal_to_world(orientation: Quat, principal: Quat) -> M {
    rows(hamilton(quat(orientation), quat(principal)))
}

/// `I_world^-1 v = R D R^T v` (`MATH.md` 2.4). A body with `D = 0` (static, kinematic, or
/// with no shape) gives zero, whatever its rotations hold.
fn inverse_inertia_world(hot: &BodyHot, cold: &BodyCold, v: V) -> V {
    if is_zero(hot.inverse_inertia) {
        return [0.0; 3];
    }
    let frame = principal_to_world(hot.orientation, cold.principal_rotation);
    let in_axes = apply_transposed(&frame, v);
    let d = wide(hot.inverse_inertia);
    apply(
        &frame,
        [in_axes[0] * d[0], in_axes[1] * d[1], in_axes[2] * d[2]],
    )
}

/// One substep of length `h` for one body. Does nothing to a body that is not simulated
/// (static, disabled or asleep). A kinematic body moves at the velocity it has: no
/// gravity, no force, no damping.
///
/// The result may hold a number that is not finite (a velocity beyond the range of `f32`
/// becomes an infinity when it is stored). The caller checks every body at the end of the
/// tick with [`BodyHot::state_is_finite`] (`docs/spec/ARCHITECTURE.md` 5, stage 8).
pub fn integrate(hot: &mut BodyHot, cold: &BodyCold, gravity: Vec3, h: f32) {
    if !hot.is_simulated() {
        return;
    }
    let dt = f64::from(h);
    if hot.body_type() == BodyType::Dynamic {
        // 1 and 3 for the linear part, in one rounding: the kick, then the damping.
        let (g, f, v) = (wide(gravity), wide(cold.force), wide(hot.linear_velocity));
        let (scale, inverse_mass) = (f64::from(cold.gravity_scale), f64::from(hot.inverse_mass));
        let divisor = 1.0 + dt * f64::from(cold.linear_damping);
        hot.linear_velocity = narrow(from_fn(|i| {
            (v[i] + dt * (g[i] * scale + f[i] * inverse_mass)) / divisor
        }));

        // 2 and 3 for the angular part. With no torque and no damping the angular
        // velocity is not touched at all (3.3: "`w` does not change").
        let mut w = wide(hot.angular_velocity);
        let no_torque = is_zero(cold.torque);
        if !no_torque {
            let kick = inverse_inertia_world(hot, cold, wide(cold.torque));
            w = from_fn(|i| w[i] + dt * kick[i]);
        }
        let divisor = 1.0 + dt * f64::from(cold.angular_damping);
        if !no_torque || divisor != 1.0 {
            hot.angular_velocity = narrow(from_fn(|i| w[i] / divisor));
        }
    }
    // 4: the drift, with the new velocity.
    let (x, v) = (wide(hot.position), wide(hot.linear_velocity));
    hot.position = narrow(from_fn(|i| x[i] + dt * v[i]));
    // 5.
    rotate_freely(hot, cold, h);
}

/// The free rotation of `MATH.md` 3.3 for one substep.
///
/// The idea of splitting the free rigid body into turns about its principal axes is in
/// the numerical literature (`MATH.md` 3.3 names McLachlan 1993, Reich 1994, and Hairer,
/// Lubich and Wanner, "Geometric Numerical Integration"; **not opened in this run
/// either**). What is coded here is the rule as `MATH.md` 3.3 derives and writes it, line
/// by line.
fn rotate_freely(hot: &mut BodyHot, cold: &BodyCold, h: f32) {
    let w = hot.angular_velocity;
    if is_zero(w) {
        // "Bodies with w = 0 skip the step."
        return;
    }
    let stored = hot.inverse_inertia;
    if stored.x.to_bits() == stored.y.to_bits() && stored.y.to_bits() == stored.z.to_bits() {
        // Three equal stored moments (spheres, cubes; also a kinematic body, whose three
        // are zero): one rational turn about `w` in world axes, and `w` does not change.
        hot.orientation = hot.orientation.turned(w, h);
        return;
    }

    let dt = f64::from(h);
    let inverse = wide(stored);
    let q_p = quat(cold.principal_rotation);
    // q_w = q * q_p: principal axes to world axes.
    let mut q_w = hamilton(quat(hot.orientation), q_p);
    // The angular momentum along the principal axes: P_i = I_i (R^T w)_i.
    let rates = apply_transposed(&rows(q_w), wide(w));
    let mut p: V = from_fn(|i| rates[i] / inverse[i]);
    // Axis 1 for h/2, axis 2 for h/2, axis 3 for h, axis 2 for h/2, axis 1 for h/2.
    for (i, part) in [(0usize, 0.5f64), (1, 0.5), (2, 1.0), (1, 0.5), (0, 0.5)] {
        // a = c h P_i / I_i, t = a / 2: a turn by 2 atan(a / 2).
        let t = part * dt * p[i] * inverse[i] / 2.0;
        let square = 1.0 + t * t;
        let (cos, sin) = ((1.0 - t * t) / square, 2.0 * t / square);
        // P turns about e_i with (cos, -sin).
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        (p[j], p[k]) = (p[j] * cos + p[k] * sin, p[k] * cos - p[j] * sin);
        // The body turns the other way about its own principal axis i:
        // q_w <- q_w * (t e_i, 1) / sqrt(1 + t^2).
        let length = square.sqrt();
        let mut turn = [0.0, 0.0, 0.0, 1.0 / length];
        turn[i] = t / length;
        q_w = hamilton(q_w, turn);
    }
    // q = q_w * q_p^-1, normalised (2.2), rounded once.
    let q = hamilton(q_w, [-q_p[0], -q_p[1], -q_p[2], q_p[3]]);
    let length = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    hot.orientation = Quat {
        x: (q[0] / length) as f32,
        y: (q[1] / length) as f32,
        z: (q[2] / length) as f32,
        w: (q[3] / length) as f32,
    };
    // w = R(q) R(q_p) (P_1 / I_1, P_2 / I_2, P_3 / I_3), with the orientation as it is now
    // stored, so that the stored pair (q, w) carries the momentum P.
    let frame = principal_to_world(hot.orientation, cold.principal_rotation);
    hot.angular_velocity = narrow(apply(&frame, from_fn(|i| p[i] * inverse[i])));
}

/// An impulse `P` at a world point, at once: `dv = P / m`, `dw = I_world^-1 (r x P)` with
/// `r` from the centre of mass to the point. Whether the body takes pushes at all is the
/// caller's question ([`BodyHot::takes_pushes`]).
pub fn apply_impulse(hot: &mut BodyHot, cold: &BodyCold, impulse: Vec3, at_point: Vec3) {
    let (p, v, w) = (
        wide(impulse),
        wide(hot.linear_velocity),
        wide(hot.angular_velocity),
    );
    let inverse_mass = f64::from(hot.inverse_mass);
    let (at, x) = (wide(at_point), wide(hot.position));
    let arm: V = from_fn(|i| at[i] - x[i]);
    let turn = inverse_inertia_world(hot, cold, cross(arm, p));
    hot.linear_velocity = narrow(from_fn(|i| v[i] + p[i] * inverse_mass));
    hot.angular_velocity = narrow(from_fn(|i| w[i] + turn[i]));
}

/// Adds a force at a world point to the sums for the next tick: the force itself, and the
/// torque `r x F` about the centre of mass, `r` taken now (D-036).
pub fn add_force(hot: &BodyHot, cold: &mut BodyCold, force: Vec3, at_point: Vec3) {
    let (f, at, x) = (wide(force), wide(at_point), wide(hot.position));
    let arm: V = from_fn(|i| at[i] - x[i]);
    let (sum, turn, torque) = (wide(cold.force), cross(arm, f), wide(cold.torque));
    cold.force = narrow(from_fn(|i| sum[i] + f[i]));
    cold.torque = narrow(from_fn(|i| torque[i] + turn[i]));
}

/// Adds a torque, world axes, to the sum for the next tick.
pub fn add_torque(cold: &mut BodyCold, torque: Vec3) {
    let (sum, t) = (wide(cold.torque), wide(torque));
    cold.torque = narrow(from_fn(|i| sum[i] + t[i]));
}

/// The world position of the centre of mass of a body whose origin is at `origin`:
/// `x = origin + R(q) c` (`PLAN.md`, C7).
pub fn center_from_origin(origin: Vec3, orientation: Quat, center_of_mass: Vec3) -> Vec3 {
    let (o, offset) = (
        wide(origin),
        apply(&orientation.to_rows_f64(), wide(center_of_mass)),
    );
    narrow(from_fn(|i| o[i] + offset[i]))
}

/// The world position of the body's origin: `x - R(q) c`.
pub fn origin(hot: &BodyHot, cold: &BodyCold) -> Vec3 {
    let (x, offset) = (
        wide(hot.position),
        apply(&hot.orientation.to_rows_f64(), wide(cold.center_of_mass)),
    );
    narrow(from_fn(|i| x[i] - offset[i]))
}

/// Moves the centre of mass to a new place in the body, for a body whose shapes changed
/// (`ARCHITECTURE.md` 6): the origin, the rotation and the angular velocity stay, and the
/// new centre of mass gets the velocity of that point of the body,
/// `v + w x (x_new - x_old)`. Sets `cold.center_of_mass`, `hot.position` and
/// `hot.linear_velocity`.
pub fn move_center_of_mass(hot: &mut BodyHot, cold: &mut BodyCold, new_center: Vec3) {
    let frame = hot.orientation.to_rows_f64();
    let (x_old, v, w) = (
        wide(hot.position),
        wide(hot.linear_velocity),
        wide(hot.angular_velocity),
    );
    let (old_offset, new_offset) = (
        apply(&frame, wide(cold.center_of_mass)),
        apply(&frame, wide(new_center)),
    );
    // The origin is not stored: it is x_old - R c_old, and the new centre is that plus
    // R c_new. Each stored number is rounded once.
    let x_new: V = from_fn(|i| (x_old[i] - old_offset[i]) + new_offset[i]);
    let shift: V = from_fn(|i| x_new[i] - x_old[i]);
    let carried = cross(w, shift);
    hot.position = narrow(x_new);
    hot.linear_velocity = narrow(from_fn(|i| v[i] + carried[i]));
    cold.center_of_mass = new_center;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{FLAG_ENABLED, NO_SHAPE};

    /// SplitMix64 (Steele, Lea and Flood, 2014), seeded with a constant.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }

        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
        }

        fn vec(&mut self, size: f64) -> Vec3 {
            Vec3::new(
                self.range(-size, size) as f32,
                self.range(-size, size) as f32,
                self.range(-size, size) as f32,
            )
        }

        fn rotation(&mut self) -> Quat {
            loop {
                let q = Quat {
                    x: self.range(-1.0, 1.0) as f32,
                    y: self.range(-1.0, 1.0) as f32,
                    z: self.range(-1.0, 1.0) as f32,
                    w: self.range(-1.0, 1.0) as f32,
                };
                let n2 = q.length_squared_f64();
                if n2 > 0.01 && n2 <= 1.0 {
                    return q.normalized();
                }
            }
        }

        fn step(&mut self) -> f32 {
            // From 1/30 s with one substep down to 1/240 s with eight.
            (1.0 / (30.0 * self.range(1.0, 64.0))) as f32
        }
    }

    const CASES: usize = 200;

    /// The gap between neighbouring `f32` values at the size of `x`.
    fn ulp(x: f64) -> f64 {
        let x = x.abs() as f32;
        if x == 0.0 {
            return f64::from(f32::from_bits(1));
        }
        f64::from(f32::from_bits(x.to_bits() + 1)) - f64::from(x)
    }

    fn larger(a: f64, b: f64) -> f64 {
        if b > a { b } else { a }
    }

    fn length(v: V) -> f64 {
        (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
    }

    fn dynamic(rng: &mut Rng, moments: [f32; 3]) -> (BodyHot, BodyCold) {
        let mut hot = BodyHot {
            position: rng.vec(50.0),
            orientation: rng.rotation(),
            linear_velocity: rng.vec(20.0),
            angular_velocity: rng.vec(8.0),
            inverse_mass: 1.0 / rng.range(0.1, 500.0) as f32,
            inverse_inertia: Vec3::new(1.0 / moments[0], 1.0 / moments[1], 1.0 / moments[2]),
            flags: FLAG_ENABLED,
        };
        hot.set_body_type(BodyType::Dynamic);
        let cold = BodyCold {
            principal_rotation: rng.rotation(),
            center_of_mass: rng.vec(1.0),
            gravity_scale: 1.0,
            first_shape: NO_SHAPE,
            generation: 1,
            in_use: true,
            ..BodyCold::EMPTY
        };
        (hot, cold)
    }

    fn unequal_moments(rng: &mut Rng) -> [f32; 3] {
        let a = rng.range(0.5, 2.0);
        [
            a as f32,
            (a * rng.range(1.3, 2.5)) as f32,
            (a * rng.range(2.6, 4.0)) as f32,
        ]
    }

    /// The inertia about the centre of mass in world axes, from what a body stores:
    /// `R D^-1 R^T` with `R = R(q) R(q_p)`, built here from the two matrices of
    /// `Quat::to_rows_f64` and not from the integrator's own helpers.
    fn inertia_world(hot: &BodyHot, cold: &BodyCold) -> M {
        let (a, b) = (
            hot.orientation.to_rows_f64(),
            cold.principal_rotation.to_rows_f64(),
        );
        let r: M =
            from_fn(|i| from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j]));
        let moments = [
            1.0 / f64::from(hot.inverse_inertia.x),
            1.0 / f64::from(hot.inverse_inertia.y),
            1.0 / f64::from(hot.inverse_inertia.z),
        ];
        from_fn(|i| from_fn(|j| (0..3).map(|k| r[i][k] * moments[k] * r[j][k]).sum()))
    }

    fn momentum(hot: &BodyHot, cold: &BodyCold) -> V {
        apply(&inertia_world(hot, cold), wide(hot.angular_velocity))
    }

    fn energy(hot: &BodyHot, cold: &BodyCold) -> f64 {
        let (w, l) = (wide(hot.angular_velocity), momentum(hot, cold));
        0.5 * (w[0] * l[0] + w[1] * l[1] + w[2] * l[2])
    }

    #[test]
    fn free_fall_follows_the_closed_form_of_semi_implicit_euler() {
        // MATH.md 3.1: y_N = y0 + v0 N h - g h^2 N (N + 1) / 2, within one rounding of the
        // height and of the velocity per step.
        let mut rng = Rng(31);
        for _ in 0..CASES {
            let (mut hot, cold) = dynamic(&mut rng, [1.0, 1.0, 1.0]);
            hot.angular_velocity = Vec3::ZERO;
            let (h, g) = (rng.step(), rng.range(0.5, 30.0) as f32);
            let (y0, v0) = (f64::from(hot.position.y), f64::from(hot.linear_velocity.y));
            let (x0, vx) = (f64::from(hot.position.x), f64::from(hot.linear_velocity.x));
            let (dt, gd) = (f64::from(h), f64::from(g));
            let (mut y_max, mut v_max, mut x_max) = (y0.abs(), v0.abs(), x0.abs());
            for n in 1..=400u32 {
                integrate(&mut hot, &cold, Vec3::new(0.0, -g, 0.0), h);
                let nf = f64::from(n);
                let y = y0 + v0 * nf * dt - gd * dt * dt * nf * (nf + 1.0) / 2.0;
                let v = v0 - gd * dt * nf;
                y_max = larger(y_max, y.abs());
                v_max = larger(v_max, v.abs());
                let bound = (nf + 1.0) * ulp(y_max) + dt * nf * nf * ulp(v_max);
                assert!((f64::from(hot.position.y) - y).abs() <= bound, "step {n}");
                assert!((f64::from(hot.linear_velocity.y) - v).abs() <= nf * ulp(v_max));
                // Across the fall nothing pushes: a straight line at the first speed.
                assert_eq!(f64::from(hot.linear_velocity.x), vx);
                x_max = larger(x_max, (x0 + vx * nf * dt).abs());
                assert!((f64::from(hot.position.x) - (x0 + vx * nf * dt)).abs() <= nf * ulp(x_max));
            }
        }
    }

    #[test]
    fn the_position_moves_with_the_new_velocity() {
        // One step from rest: explicit Euler would leave the body where it is.
        let mut rng = Rng(32);
        for _ in 0..CASES {
            let (mut hot, cold) = dynamic(&mut rng, [1.0, 1.0, 1.0]);
            hot.linear_velocity = Vec3::ZERO;
            hot.angular_velocity = Vec3::ZERO;
            let (h, g) = (rng.step(), rng.vec(20.0));
            let before = hot.position;
            integrate(&mut hot, &cold, g, h);
            let (dt, gd, x0) = (f64::from(h), wide(g), wide(before));
            for i in 0..3 {
                let v = (dt * gd[i]) as f32;
                assert_eq!(wide(hot.linear_velocity)[i], f64::from(v));
                assert_eq!(
                    wide(hot.position)[i],
                    f64::from((x0[i] + dt * f64::from(v)) as f32)
                );
            }
        }
    }

    #[test]
    fn gravity_scale_and_force_give_n_h_times_the_acceleration() {
        let mut rng = Rng(33);
        for _ in 0..CASES {
            let (mut hot, mut cold) = dynamic(&mut rng, [1.0, 1.0, 1.0]);
            hot.angular_velocity = Vec3::ZERO;
            cold.gravity_scale = rng.range(-3.0, 3.0) as f32;
            cold.force = rng.vec(1000.0);
            let (h, g) = (rng.step(), rng.vec(20.0));
            let v0 = wide(hot.linear_velocity);
            let (dt, s, m) = (
                f64::from(h),
                f64::from(cold.gravity_scale),
                f64::from(hot.inverse_mass),
            );
            let a: V = from_fn(|i| wide(g)[i] * s + wide(cold.force)[i] * m);
            let steps = 64;
            for _ in 0..steps {
                integrate(&mut hot, &cold, g, h);
            }
            for i in 0..3 {
                let want = v0[i] + f64::from(steps) * dt * a[i];
                let term = larger(
                    larger(v0[i].abs(), want.abs()),
                    (f64::from(steps) * dt * a[i]).abs(),
                );
                // Half a rounding of the velocity per step.
                let got = wide(hot.linear_velocity)[i];
                assert!(
                    (got - want).abs() <= 0.5 * f64::from(steps) * ulp(term),
                    "{got} {want}"
                );
            }
            // The force sum is not used up by the substep: the tick's end clears it.
            assert!(!is_zero(cold.force));
        }
    }

    #[test]
    fn damping_divides_by_one_plus_h_c_every_substep() {
        let mut rng = Rng(34);
        for _ in 0..CASES {
            let (mut hot, mut cold) = dynamic(&mut rng, [2.0, 2.0, 2.0]);
            cold.gravity_scale = 0.0;
            cold.linear_damping = rng.range(0.0, 20.0) as f32;
            cold.angular_damping = rng.range(0.0, 20.0) as f32;
            let h = rng.step();
            let (v0, w0) = (wide(hot.linear_velocity), wide(hot.angular_velocity));
            let (dv, dw) = (
                1.0 + f64::from(h) * f64::from(cold.linear_damping),
                1.0 + f64::from(h) * f64::from(cold.angular_damping),
            );
            let (mut v, mut w) = (v0, w0);
            for n in 1..=100u32 {
                integrate(&mut hot, &cold, Vec3::new(0.0, -9.81, 0.0), h);
                v = v.map(|x| x / dv);
                w = w.map(|x| x / dw);
                for i in 0..3 {
                    let allowed = 0.5 * f64::from(n);
                    assert!(
                        (wide(hot.linear_velocity)[i] - v[i]).abs() <= allowed * ulp(length(v0))
                    );
                    assert!(
                        (wide(hot.angular_velocity)[i] - w[i]).abs() <= allowed * ulp(length(w0))
                    );
                }
            }
            // Slower, never faster, never turned round.
            for (now, start) in wide(hot.linear_velocity).iter().zip(v0) {
                assert!(now.abs() <= start.abs());
                assert!(now * start >= 0.0);
            }
        }
        // No damping: the velocity keeps its bits, also a zero with a minus sign.
        let (mut hot, mut cold) = dynamic(&mut rng, [2.0, 2.0, 2.0]);
        cold.gravity_scale = 0.0;
        hot.angular_velocity = Vec3::new(-0.0, 0.5, -0.0);
        let before = hot;
        integrate(&mut hot, &cold, Vec3::new(0.0, -9.81, 0.0), 0.004);
        assert_eq!(
            hot.angular_velocity.x.to_bits(),
            before.angular_velocity.x.to_bits()
        );
        assert_eq!(
            hot.angular_velocity.z.to_bits(),
            before.angular_velocity.z.to_bits()
        );
        assert_eq!(hot.angular_velocity, before.angular_velocity);
        assert_eq!(hot.linear_velocity, before.linear_velocity);
    }

    #[test]
    fn a_torque_adds_h_times_itself_to_the_angular_momentum() {
        let mut rng = Rng(35);
        let mut worst = 0.0f64;
        for case in 0..CASES {
            let moments = if case % 4 == 0 {
                [1.5, 1.5, 1.5]
            } else {
                unequal_moments(&mut rng)
            };
            let (mut hot, mut cold) = dynamic(&mut rng, moments);
            cold.torque = rng.vec(50.0);
            let h = rng.step();
            let before = momentum(&hot, &cold);
            integrate(&mut hot, &cold, Vec3::new(0.0, -9.81, 0.0), h);
            let after = momentum(&hot, &cold);
            // The largest moment times the speed: the size the rounding is measured in.
            let most = 1.0 / f64::from(hot.inverse_inertia.x);
            let size = larger(
                most * larger(length(wide(hot.angular_velocity)), 8.0),
                f64::from(h) * length(wide(cold.torque)),
            );
            for i in 0..3 {
                let want = before[i] + f64::from(h) * wide(cold.torque)[i];
                worst = larger(worst, (after[i] - want).abs() / ulp(size));
            }
        }
        // PLAN.md, risk R16, allows a tick 8 ulp and 5 more per substep. One substep here.
        assert!(worst <= 6.0, "worst error {worst} ulp of the largest term");
    }

    #[test]
    fn free_rotation_keeps_the_angular_momentum_and_the_energy() {
        let mut rng = Rng(36);
        for _ in 0..40 {
            let moments = unequal_moments(&mut rng);
            let (mut hot, mut cold) = dynamic(&mut rng, moments);
            cold.gravity_scale = 0.0;
            let h = (1.0 / 240.0) as f32;
            let (l0, e0) = (momentum(&hot, &cold), energy(&hot, &cold));
            let (mut worst_l, mut worst_e) = (0.0f64, 0.0f64);
            for _ in 0..2400 {
                integrate(&mut hot, &cold, Vec3::ZERO, h);
                let (l, e) = (momentum(&hot, &cold), energy(&hot, &cold));
                let off: V = from_fn(|i| l[i] - l0[i]);
                worst_l = larger(worst_l, length(off) / length(l0));
                worst_e = larger(worst_e, (e / e0 - 1.0).abs());
                assert!((hot.orientation.length_squared_f64() - 1.0).abs() < 4.0e-7);
            }
            // MATH.md 3.3: the momentum is unchanged but for rounding (2,400 substeps of
            // f32 state), and the energy error stays bounded: 0.093% at 60 Hz over the
            // document's 90 bodies, so far less at 240 Hz.
            assert!(worst_l < 2.0e-4, "angular momentum off by {worst_l}");
            assert!(worst_e < 1.0e-3, "energy off by {worst_e}");
        }
    }

    #[test]
    fn halving_the_step_quarters_the_error_of_the_free_rotation() {
        // A symmetric splitting is second order: against a run with a 64 times finer
        // step, the error at 1/60 s is about four times the error at 1/120 s.
        let mut rng = Rng(37);
        let mut ratios = Vec::new();
        for _ in 0..12 {
            let moments = unequal_moments(&mut rng);
            let (hot0, mut cold) = dynamic(&mut rng, moments);
            cold.gravity_scale = 0.0;
            let run = |substeps: u32| {
                let mut hot = hot0;
                let h = (0.25 / f64::from(substeps)) as f32;
                for _ in 0..substeps {
                    integrate(&mut hot, &cold, Vec3::ZERO, h);
                }
                wide(hot.angular_velocity)
            };
            let fine = run(1024);
            let off = |w: V| length(from_fn(|i| w[i] - fine[i]));
            let (coarse, half) = (off(run(16)), off(run(32)));
            ratios.push(coarse / half);
        }
        ratios.sort_by(f64::total_cmp);
        let median = ratios[ratios.len() / 2];
        assert!(median > 3.0 && median < 5.0, "ratios {ratios:?}");
    }

    #[test]
    fn three_equal_moments_take_one_turn_about_w_and_keep_it() {
        let mut rng = Rng(38);
        for _ in 0..CASES {
            let moment = rng.range(0.1, 10.0) as f32;
            let (mut hot, mut cold) = dynamic(&mut rng, [moment, moment, moment]);
            cold.gravity_scale = 0.0;
            let h = rng.step();
            let before = hot;
            integrate(&mut hot, &cold, Vec3::ZERO, h);
            assert_eq!(hot.angular_velocity, before.angular_velocity);
            assert_eq!(
                hot.orientation,
                before.orientation.turned(before.angular_velocity, h)
            );
        }
    }

    #[test]
    fn a_body_that_does_not_turn_keeps_its_orientation() {
        let mut rng = Rng(39);
        for case in 0..CASES {
            let moments = if case % 2 == 0 {
                [1.0, 1.0, 1.0]
            } else {
                unequal_moments(&mut rng)
            };
            let (mut hot, cold) = dynamic(&mut rng, moments);
            hot.angular_velocity = Vec3::new(0.0, -0.0, 0.0);
            let before = hot.orientation;
            integrate(&mut hot, &cold, Vec3::new(0.0, -9.81, 0.0), rng.step());
            assert_eq!(hot.orientation, before);
            assert_eq!(hot.angular_velocity.y.to_bits(), (-0.0f32).to_bits());
        }
    }

    #[test]
    fn a_turn_about_one_principal_axis_is_steady() {
        // Spin about a principal axis alone: the momentum is along it, the other two
        // components are zero and stay zero, so the axis and the rate do not change.
        let mut rng = Rng(40);
        for case in 0..CASES {
            let moments = unequal_moments(&mut rng);
            let (mut hot, mut cold) = dynamic(&mut rng, moments);
            cold.gravity_scale = 0.0;
            let axis = case % 3;
            let rate = rng.range(0.5, 10.0);
            let frame = principal_to_world(hot.orientation, cold.principal_rotation);
            let mut along = [0.0; 3];
            along[axis] = rate;
            hot.angular_velocity = narrow(apply(&frame, along));
            let w0 = wide(hot.angular_velocity);
            for _ in 0..200 {
                integrate(&mut hot, &cold, Vec3::ZERO, 0.004);
            }
            let off: V = from_fn(|i| wide(hot.angular_velocity)[i] - w0[i]);
            // The start is rounded to f32, so the spin is a hair off the axis; an unstable
            // axis (the middle one) lets that grow, slowly.
            let allowed = if axis == 1 { 1.0e-3 } else { 1.0e-5 };
            assert!(
                length(off) <= allowed * rate,
                "axis {axis}: off by {}",
                length(off)
            );
        }
    }

    #[test]
    fn a_kinematic_body_moves_at_the_velocity_it_has() {
        let mut rng = Rng(41);
        for _ in 0..CASES {
            let (mut hot, mut cold) = dynamic(&mut rng, [1.0, 2.0, 3.0]);
            hot.set_body_type(BodyType::Kinematic);
            hot.inverse_mass = 0.0;
            hot.inverse_inertia = Vec3::ZERO;
            cold.force = rng.vec(100.0);
            cold.torque = rng.vec(100.0);
            cold.linear_damping = 5.0;
            cold.angular_damping = 5.0;
            let h = rng.step();
            let before = hot;
            integrate(&mut hot, &cold, Vec3::new(0.0, -9.81, 0.0), h);
            assert_eq!(hot.linear_velocity, before.linear_velocity);
            assert_eq!(hot.angular_velocity, before.angular_velocity);
            let (x, v) = (wide(before.position), wide(before.linear_velocity));
            assert_eq!(
                hot.position,
                narrow(from_fn(|i| x[i] + f64::from(h) * v[i]))
            );
            assert_eq!(
                hot.orientation,
                before.orientation.turned(before.angular_velocity, h)
            );
        }
    }

    #[test]
    fn a_body_that_is_static_disabled_or_asleep_is_left_alone() {
        let mut rng = Rng(42);
        for case in 0..CASES {
            let moments = unequal_moments(&mut rng);
            let (mut hot, mut cold) = dynamic(&mut rng, moments);
            cold.force = rng.vec(100.0);
            cold.torque = rng.vec(100.0);
            match case % 3 {
                0 => hot.set_body_type(BodyType::Static),
                1 => hot.set_enabled(false),
                _ => hot.set_asleep(true),
            }
            let before = hot;
            integrate(&mut hot, &cold, Vec3::new(0.0, -9.81, 0.0), rng.step());
            assert_eq!(hot, before);
        }
    }

    #[test]
    fn an_impulse_changes_the_velocities_by_newton_s_law() {
        let mut rng = Rng(43);
        let mut worst = 0.0f64;
        for case in 0..CASES {
            let moments = if case % 4 == 0 {
                [0.7, 0.7, 0.7]
            } else {
                unequal_moments(&mut rng)
            };
            let (mut hot, cold) = dynamic(&mut rng, moments);
            let (impulse, point) = (rng.vec(30.0), hot.position + rng.vec(2.0));
            let (l0, v0) = (momentum(&hot, &cold), wide(hot.linear_velocity));
            apply_impulse(&mut hot, &cold, impulse, point);
            // dv = P / m
            let (p, v1) = (wide(impulse), wide(hot.linear_velocity));
            for i in 0..3 {
                let want = v0[i] + p[i] * f64::from(hot.inverse_mass);
                assert_eq!(v1[i], f64::from(want as f32));
            }
            // dL = r x P
            let arm: V = from_fn(|i| wide(point)[i] - wide(hot.position)[i]);
            let turn = cross(arm, wide(impulse));
            let l1 = momentum(&hot, &cold);
            let most = 1.0 / f64::from(hot.inverse_inertia.x);
            let size = larger(most * length(wide(hot.angular_velocity)), length(turn));
            for i in 0..3 {
                worst = larger(worst, (l1[i] - (l0[i] + turn[i])).abs() / ulp(size));
            }
        }
        assert!(worst <= 6.0, "worst error {worst} ulp");
        // At the centre of mass: no turn at all.
        let (mut hot, cold) = dynamic(&mut rng, [1.0, 2.0, 3.0]);
        let before = hot.angular_velocity;
        let center = hot.position;
        apply_impulse(&mut hot, &cold, Vec3::new(1.0, 2.0, 3.0), center);
        assert_eq!(hot.angular_velocity, before);
        // A body with no inertia stored (no shape yet): nothing turns, nothing is NaN.
        hot.inverse_mass = 0.0;
        hot.inverse_inertia = Vec3::ZERO;
        let before = hot;
        apply_impulse(
            &mut hot,
            &BodyCold::EMPTY,
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(5.0, 5.0, 5.0),
        );
        assert_eq!(hot, before);
    }

    #[test]
    fn forces_and_torques_add_up_until_the_tick_clears_them() {
        let mut rng = Rng(44);
        for _ in 0..CASES {
            let (hot, mut cold) = dynamic(&mut rng, [1.0, 2.0, 3.0]);
            let (f1, f2, t) = (rng.vec(100.0), rng.vec(100.0), rng.vec(100.0));
            let (at1, at2) = (hot.position + rng.vec(3.0), hot.position + rng.vec(3.0));
            add_force(&hot, &mut cold, f1, at1);
            add_force(&hot, &mut cold, f2, at2);
            add_torque(&mut cold, t);
            let arm = |at: Vec3| -> V { from_fn(|i| wide(at)[i] - wide(hot.position)[i]) };
            let (t1, t2) = (cross(arm(at1), wide(f1)), cross(arm(at2), wide(f2)));
            for i in 0..3 {
                let force = f64::from((wide(f1)[i]) as f32) + wide(f2)[i];
                assert_eq!(wide(cold.force)[i], f64::from(force as f32));
                // Three additions, each rounded once.
                let first = f64::from(t1[i] as f32);
                let second = f64::from((first + t2[i]) as f32);
                assert_eq!(
                    wide(cold.torque)[i],
                    f64::from((second + wide(t)[i]) as f32)
                );
            }
            // A force through the centre of mass turns nothing.
            let mut alone = BodyCold::EMPTY;
            add_force(&hot, &mut alone, f1, hot.position);
            assert_eq!(alone.force, f1);
            assert!(is_zero(alone.torque));
        }
    }

    #[test]
    fn origin_and_centre_of_mass_are_one_rotation_apart() {
        let mut rng = Rng(45);
        for _ in 0..CASES {
            let (mut hot, cold) = dynamic(&mut rng, [1.0, 2.0, 3.0]);
            let place = rng.vec(100.0);
            hot.position = center_from_origin(place, hot.orientation, cold.center_of_mass);
            // x = origin + R c, with R from the vector type's own rotation.
            let offset = hot.orientation.rotate(cold.center_of_mass);
            for i in 0..3 {
                let want = wide(place)[i] + wide(offset)[i];
                assert!((wide(hot.position)[i] - want).abs() <= ulp(want) + ulp(wide(offset)[i]));
                // And back: within one rounding of the position and one of the origin.
                let back = wide(origin(&hot, &cold))[i];
                assert!(
                    (back - wide(place)[i]).abs()
                        <= ulp(wide(hot.position)[i]) + ulp(wide(place)[i])
                );
            }
        }
        // No offset: the two are the same point, to the bit.
        let (mut hot, mut cold) = dynamic(&mut rng, [1.0, 2.0, 3.0]);
        cold.center_of_mass = Vec3::ZERO;
        hot.position = center_from_origin(Vec3::new(1.5, -2.5, 3.25), hot.orientation, Vec3::ZERO);
        assert_eq!(hot.position, Vec3::new(1.5, -2.5, 3.25));
        assert_eq!(origin(&hot, &cold), Vec3::new(1.5, -2.5, 3.25));
    }

    #[test]
    fn moving_the_centre_of_mass_keeps_the_motion_of_every_point() {
        let mut rng = Rng(46);
        for _ in 0..CASES {
            let (mut hot, mut cold) = dynamic(&mut rng, [1.0, 2.0, 3.0]);
            let before = (hot, cold);
            let origin_before = origin(&hot, &cold);
            let new_center = rng.vec(2.0);
            move_center_of_mass(&mut hot, &mut cold, new_center);
            assert_eq!(cold.center_of_mass, new_center);
            assert_eq!(hot.orientation, before.0.orientation);
            assert_eq!(hot.angular_velocity, before.0.angular_velocity);
            // The origin stays: PLAN.md's limit is 3 ulp of the largest position.
            let origin_after = origin(&hot, &cold);
            let size = larger(
                length(wide(origin_before)),
                larger(length(wide(hot.position)), length(wide(before.0.position))),
            );
            for i in 0..3 {
                assert!((wide(origin_after)[i] - wide(origin_before)[i]).abs() <= 3.0 * ulp(size));
            }
            // v_new = v + w x (x_new - x_old)
            let shift: V = from_fn(|i| wide(hot.position)[i] - wide(before.0.position)[i]);
            let carried = cross(wide(hot.angular_velocity), shift);
            let reach = larger(size, length(shift));
            let term = larger(
                length(wide(before.0.linear_velocity)),
                length(wide(hot.angular_velocity)) * reach,
            );
            let (v_old, v_new) = (wide(before.0.linear_velocity), wide(hot.linear_velocity));
            for i in 0..3 {
                let want = v_old[i] + carried[i];
                assert!((v_new[i] - want).abs() <= ulp(term));
            }
        }
    }

    #[test]
    fn a_velocity_beyond_f32_becomes_an_infinity_and_is_seen() {
        let mut rng = Rng(47);
        let (mut hot, mut cold) = dynamic(&mut rng, [1.0, 1.0, 1.0]);
        hot.linear_velocity = Vec3::new(0.0, -f32::MAX, 0.0);
        cold.gravity_scale = f32::MAX;
        integrate(&mut hot, &cold, Vec3::new(0.0, -9.81, 0.0), 0.004);
        assert!(!hot.state_is_finite());
        // The fastest spin an f32 can hold: MATH.md 3.3's exact result is finite.
        let (mut hot, mut cold) = dynamic(&mut rng, [1.0, 2.0, 3.0]);
        cold.gravity_scale = 0.0;
        hot.angular_velocity = Vec3::new(f32::MAX, 0.0, 0.0);
        integrate(&mut hot, &cold, Vec3::ZERO, 0.004);
        assert!(hot.orientation.is_finite());
        assert!((hot.orientation.length_squared_f64() - 1.0).abs() < 4.0e-7);
    }
}
