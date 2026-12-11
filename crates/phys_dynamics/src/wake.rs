//! The two constants of `docs/spec/MATH.md` 1 that Phase 3 uses, and the test behind
//! `WakeMode::Auto` (`MATH.md` 12, "Corrections").
//!
//! The rules by which a body falls asleep on its own, islands and the sleep timer are
//! Phase 9 (`docs/DECISIONS.md` D-033). Phase 3 only stores the flag and answers one
//! question: did a state set from outside move the body by more than the slop, or change
//! its speed by more than the sleep speed?

use crate::body::BodyHot;

/// `LINEAR_SLOP` of `MATH.md` 1: 2 mm.
pub const LINEAR_SLOP: f32 = 2.0e-3;
/// `SLEEP_SPEED` of `MATH.md` 1: 0.05 m/s.
pub const SLEEP_SPEED: f32 = 0.05;

fn difference(a: phys_math::Vec3, b: phys_math::Vec3) -> f64 {
    let (x, y, z) = (
        f64::from(a.x) - f64::from(b.x),
        f64::from(a.y) - f64::from(b.y),
        f64::from(a.z) - f64::from(b.z),
    );
    (x * x + y * y + z * z).sqrt()
}

/// Whether `new` "differs from the old by more than `LINEAR_SLOP` or `SLEEP_SPEED`"
/// (`MATH.md` 12). The document gives the two limits and no formula. The reading here
/// measures both the way the sleep test of the same section measures a speed,
/// `|v| + |w| r_max`, with `reach` for `r_max`, the largest distance from the centre of
/// mass to a point of the body:
///
/// - moved: the distance between the two centres of mass, plus the chord that the turn
///   between the two orientations moves a point at `reach` through,
///   `2 sin(angle / 2) reach`. No point of the body moved farther than that. The sine of
///   half the angle is the length of the vector part of `q_old^-1 q_new`, so no
///   trigonometric function is called;
/// - faster: `|dv| + |dw| reach`.
///
/// `reach` may be an upper bound of `r_max`; the body then wakes a little sooner, never
/// later. Only `+ - * /` and `sqrt` in `f64`: the answer is the same on every platform.
pub fn state_differs(old: &BodyHot, new: &BodyHot, reach: f64) -> bool {
    let (a, b) = (old.orientation, new.orientation);
    let (ax, ay, az, aw) = (
        f64::from(a.x),
        f64::from(a.y),
        f64::from(a.z),
        f64::from(a.w),
    );
    let (bx, by, bz, bw) = (
        f64::from(b.x),
        f64::from(b.y),
        f64::from(b.z),
        f64::from(b.w),
    );
    // The vector part of conj(a) * b.
    let (x, y, z) = (
        aw * bx - ax * bw - ay * bz + az * by,
        aw * by + ax * bz - ay * bw - az * bx,
        aw * bz - ax * by + ay * bx - az * bw,
    );
    let lengths = (a.length_squared_f64() * b.length_squared_f64()).sqrt();
    let half_angle_sine = (x * x + y * y + z * z).sqrt() / lengths;
    let moved = difference(new.position, old.position) + 2.0 * half_angle_sine * reach;
    let faster = difference(new.linear_velocity, old.linear_velocity)
        + difference(new.angular_velocity, old.angular_velocity) * reach;
    moved > f64::from(LINEAR_SLOP) || faster > f64::from(SLEEP_SPEED)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::FLAG_ENABLED;
    use phys_math::{Quat, Vec3};

    fn body() -> BodyHot {
        BodyHot {
            position: Vec3::new(3.0, -4.0, 5.0),
            orientation: Quat {
                x: 0.5,
                y: -0.5,
                z: 0.5,
                w: 0.5,
            },
            linear_velocity: Vec3::new(1.0, 2.0, 3.0),
            angular_velocity: Vec3::new(0.5, 0.25, -1.0),
            flags: FLAG_ENABLED | 2,
            ..BodyHot::EMPTY
        }
    }

    /// A turn by `angle` about Z, as an `f32` quaternion built from a rational half-angle
    /// tangent `t`: `(0, 0, 2t, 1 - t^2) / (1 + t^2)` is the turn by `4 atan(t)`.
    fn about_z(t: f64) -> Quat {
        let n = 1.0 + t * t;
        Quat {
            x: 0.0,
            y: 0.0,
            z: (2.0 * t / n) as f32,
            w: ((1.0 - t * t) / n) as f32,
        }
    }

    #[test]
    fn the_constants_are_the_document_s() {
        assert_eq!(LINEAR_SLOP, 0.002);
        assert_eq!(SLEEP_SPEED, 0.05);
    }

    #[test]
    fn the_same_state_does_not_differ() {
        let old = body();
        for reach in [0.0, 0.5, 100.0] {
            assert!(!state_differs(&old, &old, reach));
            // q and -q are one rotation.
            let mut flipped = old;
            flipped.orientation = Quat {
                x: -0.5,
                y: 0.5,
                z: -0.5,
                w: -0.5,
            };
            assert!(!state_differs(&old, &flipped, reach));
        }
    }

    #[test]
    fn a_shift_or_a_speed_counts_from_its_limit_on() {
        // Along several directions, a tenth below the limit and a tenth above it.
        let directions = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.6, 0.0, 0.8),
            Vec3::new(-0.48, 0.6, 0.64),
        ];
        let old = body();
        for d in directions {
            for (share, differs) in [(0.1f32, false), (0.9, false), (1.1, true), (10.0, true)] {
                let mut moved = old;
                moved.position = old.position + d.scale(share * LINEAR_SLOP);
                assert_eq!(state_differs(&old, &moved, 0.0), differs, "moved {share}");
                let mut pushed = old;
                pushed.linear_velocity = old.linear_velocity + d.scale(share * SLEEP_SPEED);
                assert_eq!(state_differs(&old, &pushed, 0.0), differs, "pushed {share}");
            }
        }
    }

    #[test]
    fn a_turn_counts_by_how_far_it_moves_the_farthest_point() {
        // A turn by 4 atan(t) about Z moves a point at distance r by the chord
        // 2 r sin(2 atan(t)) = 4 r t / (1 + t^2).
        let mut old = body();
        old.orientation = Quat::IDENTITY;
        for reach in [0.05f64, 0.5, 5.0] {
            for (share, differs) in [(0.5f64, false), (0.9, false), (1.1, true), (3.0, true)] {
                // Choose t so that the chord is `share` times the slop: for small t the
                // chord is 4 r t to within t^2.
                let t = share * f64::from(LINEAR_SLOP) / (4.0 * reach);
                let mut turned = old;
                turned.orientation = about_z(t);
                assert_eq!(
                    state_differs(&old, &turned, reach),
                    differs,
                    "reach {reach}, share {share}"
                );
                // A body with no size is not moved by a turn about its centre.
                assert!(!state_differs(&old, &turned, 0.0));
                // The same for a change of spin: |dw| r against the sleep speed.
                let mut spun = old;
                spun.angular_velocity = old.angular_velocity
                    + Vec3::new(0.0, (share * f64::from(SLEEP_SPEED) / reach) as f32, 0.0);
                assert_eq!(state_differs(&old, &spun, reach), differs);
                assert!(!state_differs(&old, &spun, 0.0));
            }
        }
        // A half turn of a 1 m body is far.
        let mut half = old;
        half.orientation = Quat {
            x: 1.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        };
        assert!(state_differs(&old, &half, 1.0));
    }

    #[test]
    fn shift_and_turn_add_up() {
        // 0.6 of the slop by moving and 0.6 by turning: each alone is inside, together
        // they are outside.
        let mut old = body();
        old.orientation = Quat::IDENTITY;
        let reach = 1.0;
        let t = 0.6 * f64::from(LINEAR_SLOP) / (4.0 * reach);
        let mut both = old;
        both.position = old.position + Vec3::new(0.6 * LINEAR_SLOP, 0.0, 0.0);
        assert!(!state_differs(&old, &both, reach));
        both.orientation = about_z(t);
        assert!(state_differs(&old, &both, reach));
    }
}
