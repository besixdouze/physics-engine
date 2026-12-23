//! From the host's axes to the engine's and back (`docs/spec/FFI.md` 9;
//! `docs/phases/phase-05/PLAN.md` section 8).
//!
//! The engine is right-handed, Y up. Unity is left-handed, Y up, Z forward. The map mirrors
//! Z. It is its own inverse, so one function serves both ways. It changes signs and the order
//! of indices and nothing else: no rounding, so there and back is the same bits, the sign of
//! a zero and the bits of a NaN included. This is the only place where the conversion is
//! written; the C# package has none.
//!
//! Where the signs come from. Let `M` be the mirror `diag(1, 1, -1)`.
//! - An ordinary vector `v` becomes `M v`.
//! - An axial vector is a cross product, and `(M a) x (M b) = det(M) M (a x b) = -M (a x b)`.
//!   So it becomes `-M w`: X and Y change sign, Z stays.
//! - A rotation `R` becomes `M R M` (mirror, turn, mirror back). Its axis is axial and its
//!   angle stays, so the vector part of the quaternion goes as an axial vector and `w` stays.
//! - A triangle seen from the other side runs the other way round, so two indices change
//!   places.

/// The axes a host uses, chosen once for each world (`PhysWorldDesc::convention`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Convention {
    /// Right-handed, Y up: the engine's own. Nothing is converted.
    Engine,
    /// Left-handed, Y up, Z forward.
    Unity,
}

/// An ordinary vector: a position, a linear velocity, a force, an impulse, gravity.
/// Unity: `(x, y, z) -> (x, y, -z)`.
pub fn vector(convention: Convention, v: [f32; 3]) -> [f32; 3] {
    match convention {
        Convention::Engine => v,
        Convention::Unity => [v[0], v[1], -v[2]],
    }
}

/// An axial vector: an angular velocity, a torque. It is defined through a cross product,
/// which changes its sign under a mirror. Unity: `(x, y, z) -> (-x, -y, z)`.
pub fn axial(convention: Convention, w: [f32; 3]) -> [f32; 3] {
    match convention {
        Convention::Engine => w,
        Convention::Unity => [-w[0], -w[1], w[2]],
    }
}

/// A rotation as a quaternion `x, y, z, w`. Its vector part is axial.
/// Unity: `(x, y, z, w) -> (-x, -y, z, w)`.
pub fn rotation(convention: Convention, q: [f32; 4]) -> [f32; 4] {
    match convention {
        Convention::Engine => q,
        Convention::Unity => [-q[0], -q[1], q[2], q[3]],
    }
}

/// The three indices of a triangle. A mirror turns the winding round, so two are swapped:
/// `(a, b, c) -> (a, c, b)`.
pub fn triangle(convention: Convention, t: [u32; 3]) -> [u32; 3] {
    match convention {
        Convention::Engine => t,
        Convention::Unity => [t[0], t[2], t[1]],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SplitMix64 (Steele, Lea and Flood, 2014).
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
        }

        fn vec(&mut self, size: f64) -> [f32; 3] {
            [0; 3].map(|_| self.range(-size, size) as f32)
        }

        /// A unit quaternion, rounded to `f32`.
        fn quat(&mut self) -> [f32; 4] {
            loop {
                let q = [0; 4].map(|_| self.range(-1.0, 1.0));
                let n = q.iter().map(|x| x * x).sum::<f64>().sqrt();
                if n > 0.1 {
                    return q.map(|x| (x / n) as f32);
                }
            }
        }
    }

    type V = [f64; 3];

    fn wide<const N: usize>(x: [f32; N]) -> [f64; N] {
        x.map(f64::from)
    }

    fn cross(a: V, b: V) -> V {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    fn dot(a: V, b: V) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    /// The mirror itself, written as what it is and not as the function under test: the
    /// matrix `diag(1, 1, -1)` times `v`.
    fn mirror(v: V) -> V {
        let m = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]];
        m.map(|row| dot(row, v))
    }

    /// `v` turned by the quaternion `q = (x, y, z, w)`: `v + 2 u x (u x v + w v)`, with `u`
    /// the vector part (the usual form; for example Shoemake, "Animating rotation with
    /// quaternion curves", 1985, for the product it comes from).
    fn turn(q: [f64; 4], v: V) -> V {
        let u = [q[0], q[1], q[2]];
        let inner = cross(u, v);
        let inner = [
            inner[0] + q[3] * v[0],
            inner[1] + q[3] * v[1],
            inner[2] + q[3] * v[2],
        ];
        let outer = cross(u, inner);
        [
            v[0] + 2.0 * outer[0],
            v[1] + 2.0 * outer[1],
            v[2] + 2.0 * outer[2],
        ]
    }

    fn far(a: V, b: V) -> f64 {
        (0..3).map(|i| (a[i] - b[i]).abs()).fold(0.0, f64::max)
    }

    fn bits<const N: usize>(x: [f32; N]) -> [u32; N] {
        x.map(f32::to_bits)
    }

    const U: Convention = Convention::Unity;
    const E: Convention = Convention::Engine;

    /// An ordinary vector goes as the mirror matrix says, exactly: only a sign changes.
    #[test]
    fn a_vector_is_mirrored_in_z() {
        let mut rng = Rng(1);
        for _ in 0..2000 {
            let v = rng.vec(4000.0);
            assert_eq!(wide(vector(U, v)), mirror(wide(v)));
        }
    }

    /// An axial vector is what a cross product becomes: for any two vectors, the cross
    /// product of the mirrored ones is the converted cross product.
    #[test]
    fn an_axial_vector_goes_as_a_cross_product_does() {
        let mut rng = Rng(2);
        for _ in 0..2000 {
            let (a, b) = (rng.vec(30.0), rng.vec(30.0));
            let c = cross(wide(a), wide(b));
            // The cross product of the two in the host's axes, from exact inputs.
            let host = cross(wide(vector(U, a)), wide(vector(U, b)));
            // `c` as an `f32` would round; the rule is about signs, so it is checked on the
            // wide numbers: (-x, -y, z).
            let want = [-c[0], -c[1], c[2]];
            assert!(far(host, want) <= 1.0e-9, "{host:?} against {want:?}");
            // And the function does exactly that to the bits it is given.
            let w = rng.vec(100.0);
            assert_eq!(bits(axial(U, w)), bits([-w[0], -w[1], w[2]]));
            // The velocity of a point, `w x r`, is an ordinary vector again.
            let r = rng.vec(10.0);
            let there = mirror(cross(wide(w), wide(r)));
            let here = cross(wide(axial(U, w)), wide(vector(U, r)));
            assert!(far(here, there) <= 1.0e-9, "{here:?} against {there:?}");
        }
    }

    /// Turn, then convert, is convert, then turn: the converted rotation is `M R M`.
    #[test]
    fn a_rotation_turns_the_mirrored_vector_to_the_mirrored_result() {
        let mut rng = Rng(3);
        let mut told_apart = 0;
        for _ in 0..2000 {
            let (q, v) = (rng.quat(), rng.vec(50.0));
            let there = mirror(turn(wide(q), wide(v)));
            let here = turn(wide(rotation(U, q)), wide(vector(U, v)));
            assert!(far(here, there) <= 1.0e-9, "{here:?} against {there:?}");
            // The naive rule, Z of the quaternion negated, is the turn the other way round
            // (it is the right quaternion with `w` negated). The two results differ by
            // `4 w (u x v)`, with `u` the vector part: so it shows wherever `w` and `u x v`
            // are not small, which is most cases.
            let naive = [q[0], q[1], -q[2], q[3]];
            let wrong = turn(wide(naive), wide(vector(U, v)));
            let u = wide([q[0], q[1], q[2]]);
            if q[3].abs() > 0.2 && far(cross(u, wide(v)), [0.0; 3]) > 0.1 {
                assert!(
                    far(wrong, there) > 1.0e-3,
                    "the naive rule passed for {q:?}"
                );
                told_apart += 1;
            }
        }
        assert!(
            told_apart > 1000,
            "the naive rule was looked at {told_apart} times only"
        );
    }

    /// A triangle keeps its outward side: its normal, computed from the converted corners
    /// in the converted order, is the converted normal.
    #[test]
    fn a_triangle_keeps_its_outward_side() {
        let mut rng = Rng(4);
        for _ in 0..2000 {
            let p = [rng.vec(10.0), rng.vec(10.0), rng.vec(10.0)];
            let normal = |p: &[V; 3], t: [u32; 3]| {
                let c = t.map(|i| p[i as usize]);
                let edge = |a: V, b: V| [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                cross(edge(c[0], c[1]), edge(c[0], c[2]))
            };
            let here = p.map(wide);
            let host = p.map(|x| wide(vector(U, x)));
            let order = [0, 1, 2];
            let there = mirror(normal(&here, order));
            let size = dot(there, there);
            if size < 1.0e-6 {
                continue;
            }
            assert!(dot(normal(&host, triangle(U, order)), there) > 0.0);
            // Left as it was, the winding points the other way.
            assert!(dot(normal(&host, order), there) < 0.0);
        }
        for t in [[0, 1, 2], [7, 7, 9], [u32::MAX, 0, 5]] {
            assert_eq!(triangle(U, t), [t[0], t[2], t[1]]);
        }
    }

    /// There and back is the same bits, for every kind of number: zeros of both signs,
    /// infinities, NaNs with their bits, the smallest and the largest. The engine's own
    /// axes change nothing at all.
    #[test]
    fn there_and_back_is_the_same_bits() {
        let odd = [
            0.0f32,
            -0.0,
            1.0,
            -1.0,
            f32::MIN_POSITIVE,
            f32::from_bits(1),
            f32::MAX,
            f32::MIN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
            f32::from_bits(0x7FA0_1234),
            f32::from_bits(0xFFC0_0001),
        ];
        let mut rng = Rng(5);
        let pick = |rng: &mut Rng| odd[(rng.next() % odd.len() as u64) as usize];
        for round in 0..4000 {
            let (v, q) = if round % 2 == 0 {
                (
                    [0; 3].map(|_| pick(&mut rng)),
                    [0; 4].map(|_| pick(&mut rng)),
                )
            } else {
                (rng.vec(1.0e6), rng.quat())
            };
            assert_eq!(bits(vector(U, vector(U, v))), bits(v));
            assert_eq!(bits(axial(U, axial(U, v))), bits(v));
            assert_eq!(bits(rotation(U, rotation(U, q))), bits(q));
            assert_eq!(bits(vector(E, v)), bits(v));
            assert_eq!(bits(axial(E, v)), bits(v));
            assert_eq!(bits(rotation(E, q)), bits(q));
            // Only sign bits differ, and exactly the ones the table names.
            let sign = 0x8000_0000u32;
            let flipped = |a: u32, b: u32| a ^ b == sign;
            let (a, b) = (bits(v), bits(vector(U, v)));
            assert!(a[0] == b[0] && a[1] == b[1] && flipped(a[2], b[2]));
            let b = bits(axial(U, v));
            assert!(flipped(a[0], b[0]) && flipped(a[1], b[1]) && a[2] == b[2]);
            let (a, b) = (bits(q), bits(rotation(U, q)));
            assert!(flipped(a[0], b[0]) && flipped(a[1], b[1]) && a[2] == b[2] && a[3] == b[3]);
            let t = [rng.next() as u32, rng.next() as u32, rng.next() as u32];
            assert_eq!(triangle(U, triangle(U, t)), t);
            assert_eq!(triangle(E, t), t);
        }
    }
}
