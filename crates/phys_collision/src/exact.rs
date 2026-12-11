//! Exact answers to two questions about points with `f32` coordinates: on which side of
//! the plane through three points does a fourth lie, and do three points lie on one line.
//!
//! The hull builder needs them exact. With rounded arithmetic a point that lies in the
//! plane of a face is seen above it on one machine's order of operations and below it on
//! another's, and an incremental hull built on such answers can end up not closed. With
//! exact answers the hull is the same on every machine by construction
//! (`docs/spec/DETERMINISM.md` row 27).
//!
//! How: an `f32` is an integer times a power of two, so the determinant of differences is
//! an integer times a power of two as well, and its sign is the sign of that integer. The
//! integer is computed in fixed-width two's complement arithmetic that is wide enough for
//! every finite `f32` ([`Wide`]; the width is derived at [`Frame`]). Nothing is allocated.
//!
//! Before that, [`orient3d`] tries the same determinant in `f64` with a bound on its
//! rounding error, and only goes to the integers if the value is inside the bound. The
//! idea of such a filter in front of an exact evaluation is Shewchuk's ("Adaptive Precision
//! Floating-Point Arithmetic and Fast Robust Geometric Predicates", 1997). His code is not
//! used and his constants are not taken: the bound here is derived at [`FILTER`], and it is
//! looser than his.

use phys_math::Vec3;

/// The number of 64-bit limbs of a [`Wide`]: enough for the widest case of [`Frame`].
const LIMBS: usize = 14;

/// The error bound of the `f64` determinant in [`orient3d`], as a share of its
/// "permanent" (the same sum with every term made positive): `2^-49`, which is `16 u` with
/// `u = 2^-53`, the largest relative error of one rounded `f64` operation.
///
/// Derivation. An `f32` is exact in `f64`. Each of the nine differences is rounded once.
/// Each product of two of them is rounded once more, so it carries at most `(1 + u)^3`.
/// The difference of two products is rounded, then multiplied by a third difference
/// (rounded itself) and rounded: at most `(1 + u)^6` on each of the six terms. The two
/// additions round twice more: `(1 + u)^8`. So the computed determinant is within
/// `((1 + u)^8 - 1) P` of the true one, `P` being the true permanent. The computed
/// permanent is rounded the same eight times, all terms positive, so it is at least
/// `(1 - u)^8 P`. Together: the error is below `9 u` times the computed permanent. `16 u`
/// leaves room, and being a power of two it multiplies without rounding.
///
/// No operation can underflow or overflow: a difference of two `f32` is zero or between
/// `2^-149` and `2^129` in size, and a product of three is far inside the range of `f64`.
const FILTER: f64 = 1.0 / 562_949_953_421_312.0;

/// The sign of `(b - a) x (c - a) . (d - a)`: `1` if `d` lies on the side of the plane
/// through `a, b, c` from which the three are seen counter-clockwise, `-1` if on the other
/// side, `0` if the four points lie in one plane. Exact for finite coordinates.
pub fn orient3d(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> i32 {
    let origin = wide3(a);
    let (u, v, w) = (
        minus(wide3(b), origin),
        minus(wide3(c), origin),
        minus(wide3(d), origin),
    );
    let (p0, q0) = (u[1] * v[2], u[2] * v[1]);
    let (p1, q1) = (u[2] * v[0], u[0] * v[2]);
    let (p2, q2) = (u[0] * v[1], u[1] * v[0]);
    let determinant = w[0] * (p0 - q0) + w[1] * (p1 - q1) + w[2] * (p2 - q2);
    let permanent = w[0].abs() * (p0.abs() + q0.abs())
        + w[1].abs() * (p1.abs() + q1.abs())
        + w[2].abs() * (p2.abs() + q2.abs());
    let bound = FILTER * permanent;
    if determinant > bound {
        return 1;
    }
    if -determinant > bound {
        return -1;
    }
    orient3d_exact(a, b, c, d)
}

/// [`orient3d`] with no filter in front: always by integers.
pub fn orient3d_exact(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> i32 {
    let frame = Frame::of(&[a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z, d.x, d.y, d.z]);
    let len = frame.len;
    let origin = frame.point(a);
    let u = frame.from(origin, b);
    let v = frame.from(origin, c);
    let w = frame.from(origin, d);
    let normal = cross(&u, &v, len);
    let sum = w[0]
        .mul(&normal[0], len)
        .add(&w[1].mul(&normal[1], len), len)
        .add(&w[2].mul(&normal[2], len), len);
    sum.sign(len)
}

/// Whether `a`, `b` and `c` lie on one line (or two of them are the same point). Exact for
/// finite coordinates: `(b - a) x (c - a)` is zero in every component.
pub fn collinear(a: Vec3, b: Vec3, c: Vec3) -> bool {
    let frame = Frame::of(&[a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z]);
    let len = frame.len;
    let origin = frame.point(a);
    let u = frame.from(origin, b);
    let v = frame.from(origin, c);
    cross(&u, &v, len).iter().all(|part| part.sign(len) == 0)
}

fn wide3(p: Vec3) -> [f64; 3] {
    [f64::from(p.x), f64::from(p.y), f64::from(p.z)]
}

fn minus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(u: &[Wide; 3], v: &[Wide; 3], len: usize) -> [Wide; 3] {
    [
        u[1].mul(&v[2], len).sub(&u[2].mul(&v[1], len), len),
        u[2].mul(&v[0], len).sub(&u[0].mul(&v[2], len), len),
        u[0].mul(&v[1], len).sub(&u[1].mul(&v[0], len), len),
    ]
}

/// An `f32` as sign, integer and power of two: the value is
/// `(-1)^negative * mantissa * 2^(shift - 149)`. The mantissa is below `2^24`. Meant for
/// finite numbers; an infinity or a NaN comes out as some large number, and nothing panics.
fn parts(x: f32) -> (bool, u64, u32) {
    let bits = x.to_bits();
    let negative = bits >> 31 == 1;
    let field = (bits >> 23) & 0xff;
    let fraction = u64::from(bits & 0x007f_ffff);
    if field == 0 {
        // Zero and the subnormal numbers: no hidden bit, the smallest power.
        (negative, fraction, 0)
    } else {
        (negative, fraction | 0x0080_0000, field - 1)
    }
}

/// The common scale of the coordinates of one question and the width its integers need.
///
/// Every coordinate is `mantissa * 2^shift` times one power of two that all of them share
/// and that cannot change a sign. Taking the smallest shift out leaves integers below
/// `2^(24 + span)`, `span` being the largest shift minus the smallest. Then a difference is
/// below `2^(25 + span)`, a product of two below `2^(50 + 2 span)`, the difference of two
/// such below `2^(51 + 2 span)`, that times a third difference below `2^(76 + 3 span)`,
/// and the sum of three below `2^(78 + 3 span)`. With the sign that is `79 + 3 span` bits.
/// `len` limbs hold `64 len` bits, and `len = (80 + 3 span) / 64 + 1`, rounded down, is
/// enough. The span is at most 254 (the field of an `f32` is 8 bits), so `len` is at most
/// 14: [`LIMBS`].
///
/// Two's complement arithmetic that drops what does not fit is exact as long as the true
/// result fits, whatever the steps in between did, because it is arithmetic modulo
/// `2^(64 len)`.
#[derive(Clone, Copy)]
struct Frame {
    low: u32,
    len: usize,
}

impl Frame {
    fn of(values: &[f32]) -> Frame {
        let (mut low, mut high) = (u32::MAX, 0u32);
        for &x in values {
            let (_, mantissa, shift) = parts(x);
            if mantissa != 0 {
                if shift < low {
                    low = shift;
                }
                if shift > high {
                    high = shift;
                }
            }
        }
        if low > high {
            // Every value is zero.
            low = 0;
            high = 0;
        }
        let span = (high - low) as usize;
        Frame {
            low,
            len: (80 + 3 * span) / 64 + 1,
        }
    }

    fn number(&self, x: f32) -> Wide {
        let (negative, mantissa, shift) = parts(x);
        if mantissa == 0 {
            return Wide::ZERO;
        }
        let at = shift - self.low;
        let (limb, bit) = ((at / 64) as usize, at % 64);
        let mut out = Wide::ZERO;
        out.0[limb] = mantissa << bit;
        if bit > 40 {
            // The 24 bits run over into the next limb.
            out.0[limb + 1] = mantissa >> (64 - bit);
        }
        if negative {
            out = Wide::ZERO.sub(&out, self.len);
        }
        out
    }

    fn point(&self, p: Vec3) -> [Wide; 3] {
        [self.number(p.x), self.number(p.y), self.number(p.z)]
    }

    /// `p - origin`.
    fn from(&self, origin: [Wide; 3], p: Vec3) -> [Wide; 3] {
        let p = self.point(p);
        [
            p[0].sub(&origin[0], self.len),
            p[1].sub(&origin[1], self.len),
            p[2].sub(&origin[2], self.len),
        ]
    }
}

/// A whole number in two's complement, least significant limb first. Only the first `len`
/// limbs take part in an operation, `len` being the [`Frame`]'s; the rest stay zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Wide([u64; LIMBS]);

impl Wide {
    const ZERO: Wide = Wide([0; LIMBS]);

    fn add(&self, other: &Wide, len: usize) -> Wide {
        let mut out = Wide::ZERO;
        let mut carry = 0u128;
        for ((sum, &a), &b) in out.0.iter_mut().zip(&self.0).zip(&other.0).take(len) {
            let total = u128::from(a) + u128::from(b) + carry;
            *sum = total as u64;
            carry = total >> 64;
        }
        out
    }

    /// `self - other`, as `self + !other + 1`.
    fn sub(&self, other: &Wide, len: usize) -> Wide {
        let mut out = Wide::ZERO;
        let mut carry = 1u128;
        for ((sum, &a), &b) in out.0.iter_mut().zip(&self.0).zip(&other.0).take(len) {
            let total = u128::from(a) + u128::from(!b) + carry;
            *sum = total as u64;
            carry = total >> 64;
        }
        out
    }

    /// The product modulo `2^(64 len)`: schoolbook, with the columns beyond `len` left out.
    fn mul(&self, other: &Wide, len: usize) -> Wide {
        let mut out = Wide::ZERO;
        for (i, &a) in self.0.iter().enumerate().take(len) {
            if a == 0 {
                continue;
            }
            let mut carry = 0u128;
            for (j, &b) in other.0.iter().enumerate().take(len - i) {
                // At most (2^64 - 1)^2 + 2 (2^64 - 1) = 2^128 - 1: no overflow.
                let total = u128::from(a) * u128::from(b) + u128::from(out.0[i + j]) + carry;
                out.0[i + j] = total as u64;
                carry = total >> 64;
            }
        }
        out
    }

    fn sign(&self, len: usize) -> i32 {
        if self.0.iter().take(len).all(|&limb| limb == 0) {
            0
        } else if self.0[len - 1] >> 63 == 1 {
            -1
        } else {
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

        /// A whole number from `-limit` to `limit`.
        fn whole(&mut self, limit: i64) -> i64 {
            (self.next() % (2 * limit as u64 + 1)) as i64 - limit
        }

        fn lattice(&mut self, limit: i64) -> [i64; 3] {
            [self.whole(limit), self.whole(limit), self.whole(limit)]
        }

        /// Any finite `f32`: every sign, every exponent, every fraction.
        fn any_finite(&mut self) -> f32 {
            loop {
                let x = f32::from_bits(self.next() as u32);
                if x.is_finite() {
                    return x;
                }
            }
        }

        fn any_point(&mut self) -> Vec3 {
            Vec3::new(self.any_finite(), self.any_finite(), self.any_finite())
        }

        /// A point with coordinates of ordinary size, which the filter decides.
        fn near_point(&mut self) -> Vec3 {
            let mut one = || (self.whole(1 << 23) as f32) / 4096.0;
            Vec3::new(one(), one(), one())
        }
    }

    fn point(p: [i64; 3]) -> Vec3 {
        Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32)
    }

    /// The determinant in 128-bit integers: exact for the lattice points of these tests.
    fn determinant(a: [i64; 3], b: [i64; 3], c: [i64; 3], d: [i64; 3]) -> i128 {
        let from = |p: [i64; 3]| -> [i128; 3] {
            [
                i128::from(p[0] - a[0]),
                i128::from(p[1] - a[1]),
                i128::from(p[2] - a[2]),
            ]
        };
        let (u, v, w) = (from(b), from(c), from(d));
        w[0] * (u[1] * v[2] - u[2] * v[1])
            + w[1] * (u[2] * v[0] - u[0] * v[2])
            + w[2] * (u[0] * v[1] - u[1] * v[0])
    }

    fn wide_of(x: i128, len: usize) -> Wide {
        let mut out = Wide::ZERO;
        let bits = x as u128;
        out.0[0] = bits as u64;
        out.0[1] = (bits >> 64) as u64;
        // Sign extension up to the width in use.
        if x < 0 {
            for limb in out.0.iter_mut().take(len).skip(2) {
                *limb = u64::MAX;
            }
        }
        out
    }

    #[test]
    fn wide_arithmetic_is_integer_arithmetic() {
        let mut rng = Rng(11);
        for len in 2..=LIMBS {
            for _ in 0..300 {
                let (a, b) = (
                    i128::from(rng.next() as i64 >> (rng.next() % 40)),
                    i128::from(rng.next() as i64 >> (rng.next() % 40)),
                );
                let (wa, wb) = (wide_of(a, len), wide_of(b, len));
                assert_eq!(wa.add(&wb, len), wide_of(a + b, len));
                assert_eq!(wa.sub(&wb, len), wide_of(a - b, len));
                assert_eq!(wa.mul(&wb, len), wide_of(a * b, len));
                assert_eq!(wa.sign(len), a.signum() as i32);
                assert_eq!(wa.sub(&wb, len).sign(len), (a - b).signum() as i32);
                assert_eq!(Wide::ZERO.sub(&wa, len), wide_of(-a, len));
            }
        }
        // A carry that runs through every limb: -1 + 1 = 0, and (-1) * (-1) = 1.
        for len in 2..=LIMBS {
            let minus_one = wide_of(-1, len);
            assert_eq!(minus_one.add(&wide_of(1, len), len), Wide::ZERO);
            assert_eq!(minus_one.mul(&minus_one, len), wide_of(1, len));
            assert_eq!(minus_one.sign(len), -1);
        }
        // A product that needs more than two limbs: (2^100)^2 * 2^100 = 2^300.
        let len = 6;
        let mut big = Wide::ZERO;
        big.0[1] = 1 << 36;
        let cube = big.mul(&big, len).mul(&big, len);
        let mut want = Wide::ZERO;
        want.0[4] = 1 << 44;
        assert_eq!(cube, want);
        assert_eq!(Wide::ZERO.sub(&cube, len).sign(len), -1);
    }

    #[test]
    fn an_f32_is_its_parts() {
        let mut rng = Rng(12);
        for _ in 0..20_000 {
            let x = rng.any_finite();
            let (negative, mantissa, shift) = parts(x);
            assert!(mantissa < 1 << 24 && shift <= 253);
            // mantissa * 2^(shift - 149), in two exact steps so that nothing underflows.
            let mut value = mantissa as f64;
            for _ in 0..shift {
                value *= 2.0;
            }
            for _ in 0..149 {
                value /= 2.0;
            }
            assert_eq!(if negative { -value } else { value }, f64::from(x));
        }
        assert_eq!(parts(0.0), (false, 0, 0));
        assert_eq!(parts(-0.0), (true, 0, 0));
        assert_eq!(parts(f32::from_bits(1)), (false, 1, 0));
        assert_eq!(parts(1.0), (false, 1 << 23, 126));
        assert_eq!(parts(f32::MAX), (false, (1 << 24) - 1, 253));
    }

    #[test]
    fn the_frame_is_wide_enough_and_no_wider_than_the_limbs() {
        assert_eq!(Frame::of(&[0.0, -0.0]).len, 2);
        assert_eq!(Frame::of(&[1.0, 3.5, -2.0]).len, 2);
        let widest = Frame::of(&[f32::from_bits(1), f32::MAX]);
        assert_eq!(widest.low, 0);
        assert_eq!(widest.len, LIMBS);
        // The number comes back from its limbs: 3 * 2^-149 and the largest f32.
        assert_eq!(widest.number(f32::from_bits(3)).0[0], 3);
        let top = widest.number(f32::MAX);
        assert_eq!(top.0[3], ((1u64 << 24) - 1) << 61);
        assert_eq!(top.0[4], ((1u64 << 24) - 1) >> 3);
        assert_eq!(widest.number(-f32::MAX).sign(widest.len), -1);
        assert_eq!(widest.number(-0.0), Wide::ZERO);
    }

    #[test]
    fn the_side_of_a_plane_for_lattice_points() {
        let mut rng = Rng(13);
        let mut seen = [0usize; 3];
        for case in 0..20_000 {
            let limit = [3, 50, 4000][case % 3];
            let (a, b, c) = (rng.lattice(limit), rng.lattice(limit), rng.lattice(limit));
            // Every third case: a fourth point in the plane of the three, by whole steps.
            let d = if case % 3 == 0 {
                let (s, t) = (rng.whole(3), rng.whole(3));
                [0, 1, 2].map(|k| a[k] + s * (b[k] - a[k]) + t * (c[k] - a[k]))
            } else {
                rng.lattice(limit)
            };
            let want = determinant(a, b, c, d).signum() as i32;
            let (pa, pb, pc, pd) = (point(a), point(b), point(c), point(d));
            assert_eq!(orient3d(pa, pb, pc, pd), want, "case {case}");
            assert_eq!(orient3d_exact(pa, pb, pc, pd), want, "case {case}");
            seen[(want + 1) as usize] += 1;
            // Swapping two points turns the answer round; a cyclic shift of three keeps it.
            assert_eq!(orient3d(pb, pa, pc, pd), -want);
            assert_eq!(orient3d(pa, pb, pd, pc), -want);
            assert_eq!(orient3d(pb, pc, pa, pd), want);
            // The same points a power of two larger or smaller, to both ends of f32.
            for power in [-140i32, -60, 60, 100] {
                let mut scale = 1.0f32;
                for _ in 0..power.unsigned_abs() {
                    scale *= if power < 0 { 0.5 } else { 2.0 };
                }
                let scaled = |p: Vec3| p.scale(scale);
                assert_eq!(
                    orient3d(scaled(pa), scaled(pb), scaled(pc), scaled(pd)),
                    want,
                    "case {case} times 2^{power}"
                );
            }
        }
        assert!(seen.iter().all(|&count| count > 2_000), "{seen:?}");
    }

    #[test]
    fn the_filter_and_the_integers_agree() {
        let mut rng = Rng(14);
        let mut decided = 0;
        for _ in 0..20_000 {
            // Points of ordinary size: the filter answers nearly all of them.
            let (a, b, c, d) = (
                rng.near_point(),
                rng.near_point(),
                rng.near_point(),
                rng.near_point(),
            );
            let exact = orient3d_exact(a, b, c, d);
            assert_eq!(orient3d(a, b, c, d), exact);
            decided += usize::from(exact != 0);
            // Any finite numbers at all, 250 binary orders apart.
            let (a, b, c, d) = (
                rng.any_point(),
                rng.any_point(),
                rng.any_point(),
                rng.any_point(),
            );
            let exact = orient3d_exact(a, b, c, d);
            assert_eq!(orient3d(a, b, c, d), exact);
            assert_eq!(orient3d(b, a, c, d), -exact);
            assert_eq!(orient3d_exact(a, b, d, c), -exact);
        }
        assert!(decided > 19_000);
    }

    #[test]
    fn one_step_of_the_smallest_number_off_a_plane_is_seen() {
        let tiny = f32::from_bits(1);
        let mut rng = Rng(15);
        for _ in 0..2_000 {
            // The plane z = 0 through three lattice points, counter-clockwise from above.
            let (a, b, c) = (rng.lattice(1000), rng.lattice(1000), rng.lattice(1000));
            let flat = |p: [i64; 3]| Vec3::new(p[0] as f32, p[1] as f32, 0.0);
            let turn = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if turn == 0 {
                continue;
            }
            let (pa, pb, pc) = if turn > 0 {
                (flat(a), flat(b), flat(c))
            } else {
                (flat(a), flat(c), flat(b))
            };
            let d = rng.lattice(1000);
            let at = |z: f32| Vec3::new(d[0] as f32, d[1] as f32, z);
            assert_eq!(orient3d(pa, pb, pc, at(0.0)), 0);
            assert_eq!(orient3d(pa, pb, pc, at(-0.0)), 0);
            assert_eq!(orient3d(pa, pb, pc, at(tiny)), 1);
            assert_eq!(orient3d(pa, pb, pc, at(-tiny)), -1);
            assert_eq!(orient3d(pa, pb, pc, at(f32::MAX)), 1);
            assert_eq!(orient3d(pa, pb, pc, at(-f32::MAX)), -1);
        }
        // The largest and the smallest numbers together.
        let (o, x, y, z) = (
            Vec3::ZERO,
            Vec3::new(f32::MAX, 0.0, 0.0),
            Vec3::new(0.0, tiny, 0.0),
            Vec3::new(0.0, 0.0, tiny),
        );
        assert_eq!(orient3d(o, x, y, z), 1);
        assert_eq!(orient3d(o, y, x, z), -1);
        assert_eq!(orient3d(o, x, y, Vec3::new(f32::MAX, tiny, 0.0)), 0);
        // Four corners of the cube of the largest numbers.
        let m = f32::MAX;
        assert_eq!(
            orient3d(
                Vec3::new(-m, -m, -m),
                Vec3::new(m, -m, -m),
                Vec3::new(-m, m, -m),
                Vec3::new(-m, -m, m)
            ),
            1
        );
    }

    #[test]
    fn three_points_on_a_line() {
        let mut rng = Rng(16);
        for case in 0..5_000 {
            let limit = [3, 50, 2000][case % 3];
            let (a, b) = (rng.lattice(limit), rng.lattice(limit));
            let t = rng.whole(4);
            let on_line = [0, 1, 2].map(|k| a[k] + t * (b[k] - a[k]));
            assert!(collinear(point(a), point(b), point(on_line)));
            assert!(collinear(point(a), point(a), point(b)));
            assert!(collinear(point(a), point(b), point(b)));
            // Any third point: on the line exactly if the cross product is zero.
            let c = rng.lattice(limit);
            let (u, v) = (
                [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
            );
            let zero = u[1] * v[2] == u[2] * v[1]
                && u[2] * v[0] == u[0] * v[2]
                && u[0] * v[1] == u[1] * v[0];
            assert_eq!(collinear(point(a), point(b), point(c)), zero);
            // One smallest step off the line, at any scale.
            if a != b {
                let mut off = point(on_line);
                let k = case % 3;
                // A direction the line does not run in.
                if u[(k + 1) % 3] != 0 || u[(k + 2) % 3] != 0 {
                    let moved = |x: f32| f32::from_bits(x.to_bits() + 1);
                    match k {
                        0 => off.x = moved(off.x),
                        1 => off.y = moved(off.y),
                        _ => off.z = moved(off.z),
                    }
                    assert!(!collinear(point(a), point(b), off), "case {case}");
                }
            }
        }
    }
}
