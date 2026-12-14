//! `Vec3`, `Quat` and `Mat3` (`docs/spec/MATH.md` 2.1).
//!
//! Everything here is `+ - * /` and `sqrt`, written out in one fixed order
//! (`docs/spec/DETERMINISM.md` 4). A result that is a sum of products is computed in `f64`
//! from the `f32` inputs and rounded to `f32` once (`docs/phases/phase-03/PLAN.md`, C3;
//! `docs/DECISIONS.md` D-033, point 10): a plain `f32` Hamilton product is up to 5.5 ulp of
//! its largest term off, and AT-03-03 allows 4. The product of two `f32` is exact in `f64`
//! (24 + 24 bits fit in 53), so only the sums and the last conversion round, and both are
//! IEEE operations that give the same bits on every platform.

/// The exact `f64` of an `f32`.
#[inline]
fn d(x: f32) -> f64 {
    f64::from(x)
}

/// A column vector of three `f32`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    /// The vector with three zeros.
    pub const ZERO: Vec3 = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    /// The vector `(x, y, z)`.
    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3 { x, y, z }
    }

    /// `self . other`: three exact products summed in `f64`, rounded once.
    #[inline]
    pub fn dot(self, other: Vec3) -> f32 {
        (d(self.x) * d(other.x) + d(self.y) * d(other.y) + d(self.z) * d(other.z)) as f32
    }

    /// `self x other`, right-handed. Each component is a difference of two exact products,
    /// rounded once.
    #[inline]
    pub fn cross(self, other: Vec3) -> Vec3 {
        Vec3 {
            x: (d(self.y) * d(other.z) - d(self.z) * d(other.y)) as f32,
            y: (d(self.z) * d(other.x) - d(self.x) * d(other.z)) as f32,
            z: (d(self.x) * d(other.y) - d(self.y) * d(other.x)) as f32,
        }
    }

    /// The Euclidean length. The squares are summed in `f64`, where they cannot overflow
    /// for any finite `f32`, and the root is rounded once.
    #[inline]
    pub fn length(self) -> f32 {
        (d(self.x) * d(self.x) + d(self.y) * d(self.y) + d(self.z) * d(self.z)).sqrt() as f32
    }

    /// `self * s`, each component one `f32` product.
    #[inline]
    pub fn scale(self, s: f32) -> Vec3 {
        Vec3 {
            x: self.x * s,
            y: self.y * s,
            z: self.z * s,
        }
    }

    /// True if no component is a NaN or an infinity.
    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

/// Component by component, one `f32` sum each.
impl core::ops::Add for Vec3 {
    type Output = Vec3;

    #[inline]
    fn add(self, rhs: Vec3) -> Vec3 {
        Vec3 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

/// Component by component, one `f32` difference each.
impl core::ops::Sub for Vec3 {
    type Output = Vec3;

    #[inline]
    fn sub(self, rhs: Vec3) -> Vec3 {
        Vec3 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

/// The sign of every component changed. Exact.
impl core::ops::Neg for Vec3 {
    type Output = Vec3;

    #[inline]
    fn neg(self) -> Vec3 {
        Vec3 {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

/// A quaternion stored `x, y, z, w` with the Hamilton product (`MATH.md` 2.1). A rotation
/// is a quaternion of length 1; `q` and `-q` are the same rotation (`MATH.md` 2.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

/// The Hamilton product of two quaternions given as `f64` parts `x, y, z, w`.
#[inline]
fn hamilton(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

impl Quat {
    /// The rotation that turns nothing.
    pub const IDENTITY: Quat = Quat {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// The parts as exact `f64`, in the order `x, y, z, w`.
    #[inline]
    fn parts(self) -> [f64; 4] {
        [d(self.x), d(self.y), d(self.z), d(self.w)]
    }

    /// The squared length, summed in `f64`.
    #[inline]
    pub fn length_squared_f64(self) -> f64 {
        let [x, y, z, w] = self.parts();
        x * x + y * y + z * z + w * w
    }

    /// `(-x, -y, -z, w)`: the inverse of a rotation.
    #[inline]
    pub fn conjugate(self) -> Quat {
        Quat {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }

    /// `self / |self|`. The length is taken in `f64` and each part is rounded once. A
    /// quaternion of length zero has no direction: the parts come out as NaN, and the
    /// callers that hold state check for that (`MATH.md` 2.2).
    #[inline]
    pub fn normalized(self) -> Quat {
        let [x, y, z, w] = self.parts();
        let n = (x * x + y * y + z * z + w * w).sqrt();
        Quat {
            x: (x / n) as f32,
            y: (y / n) as f32,
            z: (z / n) as f32,
            w: (w / n) as f32,
        }
    }

    /// `v' = q v q^-1` (`MATH.md` 2.2), with `q^-1 = conjugate / |q|^2`.
    ///
    /// The division by `|q|^2` is the formula as written, and it matters: a stored rotation
    /// has length 1 only to `f32` rounding, and without the division that small error in
    /// the length would scale the vector (measured in the plan fix run on the test's own
    /// model: 5.2 ulp of the 8 that AT-03-03 allows). With it the result is the rotation
    /// of `q / |q|`, computed in `f64` and rounded once.
    #[inline]
    pub fn rotate(self, v: Vec3) -> Vec3 {
        let q = self.parts();
        let n2 = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
        let p = hamilton(
            hamilton(q, [d(v.x), d(v.y), d(v.z), 0.0]),
            [-q[0], -q[1], -q[2], q[3]],
        );
        Vec3 {
            x: (p[0] / n2) as f32,
            y: (p[1] / n2) as f32,
            z: (p[2] / n2) as f32,
        }
    }

    /// The rotation matrix `R(q)` (`MATH.md` 1): the matrix of `v -> q v q^-1`, so it is
    /// the rotation of `q / |q|` for any `q` that is not zero (see [`Quat::rotate`]). The
    /// nine entries are computed in `f64` and rounded once each.
    #[inline]
    pub fn to_mat3(self) -> Mat3 {
        let m = self.to_rows_f64();
        Mat3 {
            cols: [
                Vec3::new(m[0][0] as f32, m[1][0] as f32, m[2][0] as f32),
                Vec3::new(m[0][1] as f32, m[1][1] as f32, m[2][1] as f32),
                Vec3::new(m[0][2] as f32, m[1][2] as f32, m[2][2] as f32),
            ],
        }
    }

    /// `R(q)` as three rows of `f64`, not yet rounded: for callers that go on computing in
    /// `f64` and round at the end (the integrator, the mass sums).
    #[inline]
    pub fn to_rows_f64(self) -> [[f64; 3]; 3] {
        let [x, y, z, w] = self.parts();
        // s = 2 / |q|^2: for a unit quaternion this is the 2 of the textbook matrix.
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

    /// One free step of a body with three equal moments (`MATH.md` 3.3): a turn about the
    /// **world** angular velocity `w` for the time `h`, by the rational angle
    /// `2 atan(|w| h / 2)`: with `t = h w / 2`, `(t, 1) * self / sqrt(1 + |t|^2)`. The
    /// angular velocity multiplies on the left (`MATH.md` 2.3).
    ///
    /// The product is taken in `f64` and divided by its own length, which is
    /// `sqrt(1 + |t|^2) |self|`: for a rotation that is the division the document writes,
    /// and it is also the `q <- q / |q|` that `MATH.md` 2.2 asks for after every update, in
    /// the same rounding. Nothing overflows for finite `f32` inputs: `|t|^2` is below
    /// `1e77` in `f64`.
    #[inline]
    pub fn turned(self, w: Vec3, h: f32) -> Quat {
        let half = d(h) / 2.0;
        let t = [d(w.x) * half, d(w.y) * half, d(w.z) * half, 1.0];
        let p = hamilton(t, self.parts());
        let n = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2] + p[3] * p[3]).sqrt();
        Quat {
            x: (p[0] / n) as f32,
            y: (p[1] / n) as f32,
            z: (p[2] / n) as f32,
            w: (p[3] / n) as f32,
        }
    }

    /// True if no part is a NaN or an infinity.
    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }
}

/// The Hamilton product `self * rhs`: the rotation `rhs` first, then `self`. Each part is
/// four exact products summed in `f64` and rounded once.
impl core::ops::Mul for Quat {
    type Output = Quat;

    #[inline]
    fn mul(self, rhs: Quat) -> Quat {
        let p = hamilton(self.parts(), rhs.parts());
        Quat {
            x: p[0] as f32,
            y: p[1] as f32,
            z: p[2] as f32,
            w: p[3] as f32,
        }
    }
}

/// A 3 x 3 matrix stored by columns (vectors are columns, `MATH.md` 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub cols: [Vec3; 3],
}

impl Mat3 {
    /// The matrix that changes nothing.
    pub const IDENTITY: Mat3 = Mat3 {
        cols: [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ],
    };

    /// `self v`: each component is three exact products summed in `f64`, rounded once.
    #[inline]
    pub fn mul_vec3(self, v: Vec3) -> Vec3 {
        let [a, b, c] = self.cols;
        let (x, y, z) = (d(v.x), d(v.y), d(v.z));
        Vec3 {
            x: (d(a.x) * x + d(b.x) * y + d(c.x) * z) as f32,
            y: (d(a.y) * x + d(b.y) * y + d(c.y) * z) as f32,
            z: (d(a.z) * x + d(b.z) * y + d(c.z) * z) as f32,
        }
    }

    /// The transpose. Exact: entries only change place.
    #[inline]
    pub fn transpose(self) -> Mat3 {
        let [a, b, c] = self.cols;
        Mat3 {
            cols: [
                Vec3::new(a.x, b.x, c.x),
                Vec3::new(a.y, b.y, c.y),
                Vec3::new(a.z, b.z, c.z),
            ],
        }
    }
}

/// The matrix product `self rhs`: column `j` of the result is `self` times column `j` of
/// `rhs`, so every entry is three exact products summed in `f64` and rounded once.
impl core::ops::Mul for Mat3 {
    type Output = Mat3;

    #[inline]
    fn mul(self, rhs: Mat3) -> Mat3 {
        Mat3 {
            cols: [
                self.mul_vec3(rhs.cols[0]),
                self.mul_vec3(rhs.cols[1]),
                self.mul_vec3(rhs.cols[2]),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small generator for the tests of this file (SplitMix64; Steele, Lea and Flood,
    /// "Fast splittable pseudorandom number generators", 2014). Seeded with a constant, so
    /// every run sees the same inputs.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }

        /// Uniform in `[lo, hi)`.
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

        fn unit_quat(&mut self) -> Quat {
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
    }

    fn close(a: f32, b: f64, tolerance: f64) -> bool {
        (f64::from(a) - b).abs() <= tolerance
    }

    /// The larger of `x` and 1. The lint list refuses `f64::max` in this crate, tests
    /// included.
    fn at_least_one(x: f64) -> f64 {
        if x > 1.0 { x } else { 1.0 }
    }

    const CASES: usize = 2_000;

    #[test]
    fn dot_cross_and_length_agree_with_exact_small_integers() {
        // Small integers are exact in f32 and their products and sums are exact too, so the
        // expected values are computed with integer arithmetic.
        let mut rng = Rng(1);
        for _ in 0..CASES {
            let mut int3 = || {
                [
                    (rng.next() % 2001) as i64 - 1000,
                    (rng.next() % 2001) as i64 - 1000,
                    (rng.next() % 2001) as i64 - 1000,
                ]
            };
            let (a, b) = (int3(), int3());
            let va = Vec3::new(a[0] as f32, a[1] as f32, a[2] as f32);
            let vb = Vec3::new(b[0] as f32, b[1] as f32, b[2] as f32);
            assert_eq!(va.dot(vb), (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) as f32);
            let c = va.cross(vb);
            assert_eq!(c.x, (a[1] * b[2] - a[2] * b[1]) as f32);
            assert_eq!(c.y, (a[2] * b[0] - a[0] * b[2]) as f32);
            assert_eq!(c.z, (a[0] * b[1] - a[1] * b[0]) as f32);
            // A cross product is at right angles to both factors: exact for these integers.
            assert_eq!(c.dot(va), 0.0);
            assert_eq!(c.dot(vb), 0.0);
            // |a|^2 as an integer; the length squared again must come back to it.
            let n2 = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]) as f64;
            let len = f64::from(va.length());
            assert!((len * len - n2).abs() <= 3.0e-7 * at_least_one(n2));
        }
        // A Pythagorean quadruple: 2, 3, 6, 7.
        assert_eq!(Vec3::new(2.0, 3.0, 6.0).length(), 7.0);
        // No overflow where the plain f32 sum of squares would overflow.
        let big = Vec3::new(2.0e38, 2.0e38, 1.0e38);
        assert_eq!(big.length(), 3.0e38);
    }

    /// `2^n` as an `f32`, for an exponent of a normal number. Exact: only the exponent
    /// field is set.
    fn pow2_f32(n: i32) -> f32 {
        f32::from_bits(((n + 127) as u32) << 23)
    }

    /// `2^n` as an `f64`, for an exponent of a normal number.
    fn pow2_f64(n: i32) -> f64 {
        f64::from_bits(((n + 1023) as u64) << 52)
    }

    #[test]
    fn a_dot_product_that_cancels_is_the_f64_sum_rounded_once() {
        // The gate review's finding M1 (`docs/DECISIONS.md` D-039): the 4 units in the
        // last place of AT-03-03 are units of the largest term of the sum, not of the
        // exact value. A family where the two differ, worked out by hand:
        //   a = (2^e + 2^(e-23), 2^k, 2^e)
        //   b = (2^e + 2^(e-23), 2^k, -(2^e + 2^(e-22)))
        //   a.x b.x =   2^(2e) + 2^(2e-22) + 2^(2e-46)      (46 bits: exact in f64)
        //   a.y b.y =   2^(2k)
        //   a.z b.z = -(2^(2e) + 2^(2e-22))
        // so a . b = 2^(2e-46) + 2^(2k) exactly. In f64 the first product has its last
        // place at 2^(2e-52), so for 2k < 2e - 53 adding the second product changes
        // nothing, and the sum in the order written is 2^(2e-46): a power of two, which
        // is an f32 without rounding. The term that is lost is 2^(2k - 2e + 69) units in
        // the last place of the exact value (2^(2e-69) each): 8 for k = e - 33 and
        // 32,768 for k = e - 27. Of the largest term (units of 2^(2e-23)) it is
        // 2^(2k - 2e + 23) units, never more than 2^-31.
        for e in -40..=63i32 {
            for k in (e - 33)..=(e - 27) {
                let above = f32::from_bits(pow2_f32(e).to_bits() + 1);
                let two_above = f32::from_bits(pow2_f32(e).to_bits() + 2);
                let a = Vec3::new(above, pow2_f32(k), pow2_f32(e));
                let b = Vec3::new(above, pow2_f32(k), -two_above);
                let got = a.dot(b);
                assert_eq!(got, pow2_f32(2 * e - 46), "e = {e}, k = {k}");
                let exact = pow2_f64(2 * e - 46) + pow2_f64(2 * k);
                let off = exact - f64::from(got);
                let of_the_exact_value = off / pow2_f64(2 * e - 69);
                let of_the_largest_term = off / pow2_f64(2 * e - 23);
                assert_eq!(of_the_exact_value, pow2_f64(2 * k - 2 * e + 69));
                assert!(of_the_exact_value >= 8.0, "e = {e}, k = {k}");
                assert!(of_the_largest_term <= pow2_f64(-31), "e = {e}, k = {k}");
            }
        }
        // The review's own case is e = 15, k = -18: the engine's result and the f32
        // nearest to the exact value are 8 units apart.
        let above = f32::from_bits(pow2_f32(15).to_bits() + 1);
        let two_above = f32::from_bits(pow2_f32(15).to_bits() + 2);
        assert_eq!((above, two_above), (32768.004, 32768.008));
        let a = Vec3::new(above, pow2_f32(-18), 32768.0);
        let b = Vec3::new(above, pow2_f32(-18), -two_above);
        assert_eq!(a.dot(b).to_bits(), 0x3780_0000);
        let exact = pow2_f64(-16) + pow2_f64(-36);
        assert_eq!((exact as f32).to_bits(), 0x3780_0008);
    }

    #[test]
    fn vector_sums_are_component_by_component() {
        let mut rng = Rng(2);
        for _ in 0..CASES {
            let (a, b) = (rng.vec(100.0), rng.vec(100.0));
            let s = rng.range(-10.0, 10.0) as f32;
            assert_eq!(a + b, Vec3::new(a.x + b.x, a.y + b.y, a.z + b.z));
            assert_eq!(a - b, Vec3::new(a.x - b.x, a.y - b.y, a.z - b.z));
            assert_eq!(-a, Vec3::new(-a.x, -a.y, -a.z));
            assert_eq!(a.scale(s), Vec3::new(a.x * s, a.y * s, a.z * s));
            assert!(a.is_finite());
        }
        assert!(!Vec3::new(0.0, f32::NAN, 0.0).is_finite());
        assert!(!Vec3::new(f32::INFINITY, 0.0, 0.0).is_finite());
        assert_eq!(Vec3::ZERO, Vec3::default());
    }

    #[test]
    fn quaternion_units_multiply_by_hamilton_s_table() {
        let i = Quat {
            x: 1.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        };
        let j = Quat {
            x: 0.0,
            y: 1.0,
            z: 0.0,
            w: 0.0,
        };
        let k = Quat {
            x: 0.0,
            y: 0.0,
            z: 1.0,
            w: 0.0,
        };
        let minus = |q: Quat| Quat {
            x: -q.x,
            y: -q.y,
            z: -q.z,
            w: -q.w,
        };
        let minus_one = minus(Quat::IDENTITY);
        // i j = k, j k = i, k i = j, and the reverse order changes the sign.
        assert_eq!(i * j, k);
        assert_eq!(j * k, i);
        assert_eq!(k * i, j);
        assert_eq!(j * i, minus(k));
        assert_eq!(k * j, minus(i));
        assert_eq!(i * k, minus(j));
        assert_eq!(i * i, minus_one);
        assert_eq!(j * j, minus_one);
        assert_eq!(k * k, minus_one);
    }

    #[test]
    fn quaternion_product_keeps_length_and_is_associative() {
        let mut rng = Rng(3);
        for _ in 0..CASES {
            let (a, b, c) = (rng.unit_quat(), rng.unit_quat(), rng.unit_quat());
            let ab = a * b;
            assert!((ab.length_squared_f64() - 1.0).abs() < 1.0e-6);
            let left = (a * b) * c;
            let right = a * (b * c);
            for (l, r) in [
                (left.x, right.x),
                (left.y, right.y),
                (left.z, right.z),
                (left.w, right.w),
            ] {
                assert!(close(l, f64::from(r), 1.0e-6));
            }
            // q * conjugate(q) is |q|^2 with no vector part.
            let one = a * a.conjugate();
            assert!(close(one.w, 1.0, 1.0e-6));
            assert!(close(one.x, 0.0, 1.0e-7) && close(one.y, 0.0, 1.0e-7));
            assert!(close(one.z, 0.0, 1.0e-7));
            assert_eq!(a * Quat::IDENTITY, a);
            assert_eq!(Quat::IDENTITY * a, a);
            assert_eq!(a.conjugate().conjugate(), a);
        }
    }

    #[test]
    fn normalized_has_length_one_and_keeps_direction() {
        let mut rng = Rng(4);
        for _ in 0..CASES {
            let size = rng.range(1.0e-3, 1.0e3);
            let q = Quat {
                x: rng.range(-size, size) as f32,
                y: rng.range(-size, size) as f32,
                z: rng.range(-size, size) as f32,
                w: rng.range(-size, size) as f32,
            };
            let n = q.normalized();
            assert!((n.length_squared_f64() - 1.0).abs() < 3.0e-7);
            // Same direction: the parts keep their ratios.
            let len = q.length_squared_f64().sqrt();
            assert!(close(n.x, f64::from(q.x) / len, 6.0e-8));
            assert!(close(n.w, f64::from(q.w) / len, 6.0e-8));
            assert!(n.is_finite());
        }
    }

    #[test]
    fn rotate_is_a_rotation_and_does_not_depend_on_sign_or_length() {
        // A quarter turn about z takes x to y: q = (0, 0, s, s) with s = sqrt(1/2).
        let s = 0.5f32.sqrt();
        let quarter = Quat {
            x: 0.0,
            y: 0.0,
            z: s,
            w: s,
        };
        let v = quarter.rotate(Vec3::new(1.0, 0.0, 0.0));
        assert!(close(v.x, 0.0, 1.0e-7) && close(v.y, 1.0, 1.0e-7) && close(v.z, 0.0, 1.0e-7));

        let mut rng = Rng(5);
        for _ in 0..CASES {
            let q = rng.unit_quat();
            let (a, b) = (rng.vec(10.0), rng.vec(10.0));
            let (ra, rb) = (q.rotate(a), q.rotate(b));
            // Lengths and angles are kept, and so is handedness.
            let scale = f64::from(a.length()) * f64::from(b.length());
            assert!(close(ra.length(), f64::from(a.length()), 1.0e-5));
            assert!(close(
                ra.dot(rb),
                f64::from(a.dot(b)),
                2.0e-6 * at_least_one(scale)
            ));
            let (c, rc) = (a.cross(b), ra.cross(rb));
            let turned_c = q.rotate(c);
            assert!(close(rc.x, f64::from(turned_c.x), 1.0e-4));
            assert!(close(rc.y, f64::from(turned_c.y), 1.0e-4));
            assert!(close(rc.z, f64::from(turned_c.z), 1.0e-4));
            // -q is the same rotation, bit for bit: every product has two sign changes.
            let minus = Quat {
                x: -q.x,
                y: -q.y,
                z: -q.z,
                w: -q.w,
            };
            assert_eq!(minus.rotate(a), ra);
            // A quaternion of another length is the same rotation.
            let twice = Quat {
                x: 2.0 * q.x,
                y: 2.0 * q.y,
                z: 2.0 * q.z,
                w: 2.0 * q.w,
            };
            assert_eq!(twice.rotate(a), ra);
            // The conjugate turns back.
            let back = q.conjugate().rotate(ra);
            assert!(close(back.x, f64::from(a.x), 1.0e-5));
            assert!(close(back.y, f64::from(a.y), 1.0e-5));
            assert!(close(back.z, f64::from(a.z), 1.0e-5));
            // The product of two rotations is one rotation after the other.
            let p = rng.unit_quat();
            let both = (p * q).rotate(a);
            let one_by_one = p.rotate(ra);
            assert!(close(both.x, f64::from(one_by_one.x), 1.0e-5));
            assert!(close(both.y, f64::from(one_by_one.y), 1.0e-5));
            assert!(close(both.z, f64::from(one_by_one.z), 1.0e-5));
        }
    }

    #[test]
    fn to_mat3_is_the_matrix_of_rotate() {
        let mut rng = Rng(6);
        for _ in 0..CASES {
            let q = rng.unit_quat();
            let m = q.to_mat3();
            let v = rng.vec(10.0);
            let (by_matrix, by_product) = (m.mul_vec3(v), q.rotate(v));
            assert!(close(by_matrix.x, f64::from(by_product.x), 4.0e-6));
            assert!(close(by_matrix.y, f64::from(by_product.y), 4.0e-6));
            assert!(close(by_matrix.z, f64::from(by_product.z), 4.0e-6));
            // The columns are the images of the axes.
            let ex = q.rotate(Vec3::new(1.0, 0.0, 0.0));
            assert!(close(m.cols[0].x, f64::from(ex.x), 1.2e-7));
            assert!(close(m.cols[0].y, f64::from(ex.y), 1.2e-7));
            assert!(close(m.cols[0].z, f64::from(ex.z), 1.2e-7));
            // R^T R = 1.
            let unit = m.transpose() * m;
            for (j, col) in unit.cols.iter().enumerate() {
                for (i, entry) in [col.x, col.y, col.z].into_iter().enumerate() {
                    let want = if i == j { 1.0 } else { 0.0 };
                    assert!(close(entry, want, 4.0e-7));
                }
            }
            // The rows the integrator reads are the same matrix before rounding.
            let rows = q.to_rows_f64();
            assert_eq!(rows[1][0] as f32, m.cols[0].y);
            assert_eq!(rows[0][2] as f32, m.cols[2].x);
        }
        assert_eq!(Quat::IDENTITY.to_mat3(), Mat3::IDENTITY);
    }

    #[test]
    fn matrix_products_agree_with_exact_small_integers() {
        let mut rng = Rng(7);
        for _ in 0..CASES {
            let mut int9 = || {
                let mut m = [[0i64; 3]; 3];
                for row in &mut m {
                    for entry in row.iter_mut() {
                        *entry = (rng.next() % 201) as i64 - 100;
                    }
                }
                m
            };
            let (a, b) = (int9(), int9());
            let to_mat = |m: [[i64; 3]; 3]| Mat3 {
                cols: [
                    Vec3::new(m[0][0] as f32, m[1][0] as f32, m[2][0] as f32),
                    Vec3::new(m[0][1] as f32, m[1][1] as f32, m[2][1] as f32),
                    Vec3::new(m[0][2] as f32, m[1][2] as f32, m[2][2] as f32),
                ],
            };
            let (ma, mb) = (to_mat(a), to_mat(b));
            let product = ma * mb;
            for i in 0..3 {
                for j in 0..3 {
                    let want: i64 = (0..3).map(|k| a[i][k] * b[k][j]).sum();
                    let col = product.cols[j];
                    assert_eq!([col.x, col.y, col.z][i], want as f32);
                }
            }
            let v = [a[0][0], a[1][1], a[2][2]];
            let got = mb.mul_vec3(Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32));
            for i in 0..3 {
                let want: i64 = (0..3).map(|k| b[i][k] * v[k]).sum();
                assert_eq!([got.x, got.y, got.z][i], want as f32);
            }
            let t = ma.transpose();
            assert_eq!(
                t.cols[0],
                Vec3::new(a[0][0] as f32, a[0][1] as f32, a[0][2] as f32)
            );
            assert_eq!(t.transpose(), ma);
            assert_eq!(ma * Mat3::IDENTITY, ma);
        }
    }

    #[test]
    fn turned_turns_about_the_world_axis_by_the_rational_angle() {
        let mut rng = Rng(8);
        for _ in 0..CASES {
            let q = rng.unit_quat();
            let w = rng.vec(20.0);
            let h = rng.range(1.0 / 480.0, 1.0 / 30.0) as f32;
            let r = q.turned(w, h);
            assert!((r.length_squared_f64() - 1.0).abs() < 3.0e-7);
            // The step itself is r * conjugate(q) = (t, 1) / sqrt(1 + |t|^2) with
            // t = h w / 2: its vector part is along w, in WORLD axes, whatever q is.
            let step = r * q.conjugate();
            let half = f64::from(h) / 2.0;
            let t = [
                f64::from(w.x) * half,
                f64::from(w.y) * half,
                f64::from(w.z) * half,
            ];
            let n = (1.0 + t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt();
            assert!(close(step.x, t[0] / n, 3.0e-7));
            assert!(close(step.y, t[1] / n, 3.0e-7));
            assert!(close(step.z, t[2] / n, 3.0e-7));
            assert!(close(step.w, 1.0 / n, 3.0e-7));
            // The axis of the turn does not move.
            let axis_before = w;
            let axis_after = step.rotate(w);
            assert!(close(axis_after.x, f64::from(axis_before.x), 1.0e-4));
            assert!(close(axis_after.y, f64::from(axis_before.y), 1.0e-4));
            assert!(close(axis_after.z, f64::from(axis_before.z), 1.0e-4));
        }
        // No angular velocity: nothing turns.
        let q = Rng(9).unit_quat();
        let same = q.turned(Vec3::ZERO, 1.0 / 60.0);
        assert!(close(same.x, f64::from(q.x), 6.0e-8) && close(same.w, f64::from(q.w), 6.0e-8));
        // The largest angular velocity an f32 holds still gives a finite unit quaternion.
        let fast = Quat::IDENTITY.turned(Vec3::new(f32::MAX, 0.0, 0.0), 1.0 / 240.0);
        assert!(fast.is_finite());
        assert!((fast.length_squared_f64() - 1.0).abs() < 3.0e-7);
    }
}
