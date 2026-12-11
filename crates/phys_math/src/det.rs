//! The deterministic math module (`docs/spec/DETERMINISM.md` 4, rule 1 and rule 9).
//!
//! Each function is within 2 ulp of the true value, and within 2 ulp of the true value
//! rounded to `f32`, over its whole domain (AT-03-03; `DETERMINISM.md` 4 says which inputs
//! are the domain). Each is written with `+ - * /`, casts and bit operations only, in one
//! fixed order of operations, so that the bits are the same on every platform (AT-03-09
//! hashes the results of every function here and CI compares the hashes). `sqrt` is the
//! language's, which is correctly rounded. `min`, `max` and `clamp` follow the one rule of
//! `DETERMINISM.md` row 9. No function here calls a `std` math method: the gate's lint
//! list refuses them in this crate.
//!
//! **Where the algorithms come from.** `sin`, `cos`, `sin_cos`, `tan`, `asin`, `acos`,
//! `atan`, `atan2`, `exp` and `ln` are ports to Rust of the single-precision routines of
//! FreeBSD's `msun` (`lib/msun/src` at the commit
//! `c8341e61540641af9bc591794387e679c0a93513`), in the four files of the folder `det/`.
//! Each of those files names the source files it was made from and carries their notice
//! (Sun Microsystems, 1993: free to use, copy, modify and distribute, provided the notice
//! is preserved).
//!
//! **A NaN and an infinity** (the user's decisions of 2026-12-10, `docs/DECISIONS.md`
//! D-036 and D-037; `DETERMINISM.md` 4 has the table; AT-03-09 compares all 32 bits of
//! every such result). No function here panics.
//! - **Outside its domain a function returns one fixed NaN, the `f32` with the bits
//!   `0x7FC0_0000`.** Outside is: a NaN in any argument, whatever its sign or payload, and
//!   an input with no defined result (`sin`, `cos` and `tan` of an infinity; `asin(2)`;
//!   `ln(-1)`; `sqrt(-1)`; `clamp` with `lo > hi`). The function tests its input first and
//!   returns the constant; it never hands a NaN argument back and never lets a NaN come out
//!   of arithmetic.
//! - **An infinity is not outside the domain.** Where IEEE 754 or the mathematical limit
//!   gives an exact result, the function returns it, bit for bit: `exp(-inf)` is `+0`,
//!   `exp(+inf)`, `ln(+inf)` and `sqrt(+inf)` are plus infinity, `ln(0)` is minus infinity
//!   for both zeros, `atan(±inf)` is `±pi/2` rounded to the nearest `f32`, `atan2` follows
//!   IEEE 754, and `min`, `max` and `clamp` order an infinity like any other number.
//!
//! **Every test of an argument for a NaN is written on its bits** (`to_bits` and integer
//! comparisons), never as `x.is_nan()` or `x != x`. The optimizer may drop a float test in
//! front of an operation that makes a NaN anyway, and then the processor's NaN comes out
//! instead of the fixed one (measured for `sqrt` in the plan fix run 4; see [`sqrt`]).

mod exp_ln;
mod inverse;
mod rem_pio2;
mod trig;

/// The one NaN a function of this module returns outside its domain (`DETERMINISM.md` 4;
/// D-036). `f32::NAN` is not promised to have any particular bits, so it is not used.
const OUTSIDE: f32 = f32::from_bits(0x7FC0_0000);
/// The bits of plus infinity: the largest magnitude that is not a NaN.
const INFINITY_BITS: u32 = 0x7F80_0000;
/// The sign bit: the bits of `-0`.
const SIGN_BIT: u32 = 0x8000_0000;

/// True for every NaN, whatever its sign and payload. An integer test (see the top of this
/// file).
#[inline]
fn is_nan(x: f32) -> bool {
    (x.to_bits() & !SIGN_BIT) > INFINITY_BITS
}

/// The sine of `x` (radians). A NaN or an infinity: the fixed NaN of this module.
pub fn sin(x: f32) -> f32 {
    trig::sin(x)
}

/// The cosine of `x` (radians). A NaN or an infinity: the fixed NaN of this module.
pub fn cos(x: f32) -> f32 {
    trig::cos(x)
}

/// `(sin(x), cos(x))`, the same bits as the two functions give. A NaN or an infinity: the
/// fixed NaN of this module in both places.
pub fn sin_cos(x: f32) -> (f32, f32) {
    trig::sin_cos(x)
}

/// The tangent of `x` (radians). A NaN or an infinity: the fixed NaN of this module.
pub fn tan(x: f32) -> f32 {
    trig::tan(x)
}

/// The arc sine of `x` in `[-1, 1]`, in `[-pi/2, pi/2]`. A NaN or `|x| > 1`, an infinity
/// included: the fixed NaN of this module.
pub fn asin(x: f32) -> f32 {
    inverse::asin(x)
}

/// The arc cosine of `x` in `[-1, 1]`, in `[0, pi]`. A NaN or `|x| > 1`, an infinity
/// included: the fixed NaN of this module.
pub fn acos(x: f32) -> f32 {
    inverse::acos(x)
}

/// The arc tangent of `x`, in `[-pi/2, pi/2]`. `atan(+inf)` and `atan(-inf)` are `pi/2`
/// and `-pi/2` rounded to the nearest `f32` (the bits `0x3FC9_0FDB` and `0xBFC9_0FDB`;
/// D-037). A NaN: the fixed NaN of this module.
pub fn atan(x: f32) -> f32 {
    inverse::atan(x)
}

/// The angle of the point `(x, y)`, in `[-pi, pi]`, with the IEEE rules for zeros:
/// `atan2(+0, -1)` is `+pi` and `atan2(-0, -1)` is `-pi` (`DETERMINISM.md` 3).
///
/// With an infinity, as IEEE 754 gives it (D-037), each constant rounded to the nearest
/// `f32` and each result with the sign of `y`, a zero's sign included: `y` infinite and
/// `x` finite: `±pi/2`; both infinite: `±pi/4` for `x = +inf` and `±3 pi/4` for
/// `x = -inf`; `y` finite and `x = +inf`: `±0`; `y` finite and `x = -inf`: `±pi`. A NaN
/// in either place: the fixed NaN of this module.
pub fn atan2(y: f32, x: f32) -> f32 {
    inverse::atan2(y, x)
}

/// `e^x`. Overflows to infinity and underflows to zero as the rounded true value does.
/// `exp(+inf)` is plus infinity and `exp(-inf)` is `+0` (D-037). A NaN: the fixed NaN of
/// this module.
pub fn exp(x: f32) -> f32 {
    exp_ln::exp(x)
}

/// The natural logarithm of `x > 0`. `ln(+inf)` is plus infinity; `ln(+0)` and `ln(-0)`
/// are minus infinity (D-037). A NaN or a negative number, minus infinity included: the
/// fixed NaN of this module.
pub fn ln(x: f32) -> f32 {
    exp_ln::ln(x)
}

/// The square root of `x >= 0`, correctly rounded (IEEE). `sqrt(-0)` is `-0` and
/// `sqrt(+inf)` is plus infinity (D-037). A NaN or a negative number, minus infinity
/// included: the fixed NaN of this module.
///
/// For the build run, measured in the plan fix run 4 (rustc 1.100.1, x86_64, `-O`;
/// `docs/phases/phase-03/NOTES.md` has the output): in
/// `if x.is_nan() || x < 0.0 { return THE_NAN; } x.sqrt()` the optimizer removes the test,
/// because it is true exactly when the root is a NaN, and the processor's NaN comes out
/// (the argument's own bits for a NaN, `0xFFC0_0000` for a negative number). A debug build
/// keeps the test. So the input is tested on its bits (`to_bits` and integer comparisons),
/// or the result's bits are. AT-03-09 fails the float form in a release build.
pub fn sqrt(x: f32) -> f32 {
    let bits = x.to_bits();
    // Outside the domain: every NaN (magnitude bits above the infinity's, either sign) and
    // every negative number but `-0` (sign bit set and something else too), minus infinity
    // included. As integers that is everything above `+inf` except `-0` itself.
    if bits > INFINITY_BITS && bits != SIGN_BIT {
        return OUTSIDE;
    }
    x.sqrt()
}

/// `b` if `b < a`, else `a` (`DETERMINISM.md` row 9). So `min(+0, -0)` is `+0` and
/// `min(-0, +0)` is `-0`: the first argument wins a tie. An infinity is ordered like any
/// other number: `min(1.0, f32::INFINITY)` is 1 (D-037). A NaN in either place: the fixed
/// NaN of this module (D-036).
pub fn min(a: f32, b: f32) -> f32 {
    if is_nan(a) || is_nan(b) {
        return OUTSIDE;
    }
    if b < a { b } else { a }
}

/// `b` if `b > a`, else `a` (`DETERMINISM.md` row 9). The first argument wins a tie. An
/// infinity is ordered like any other number (D-037). A NaN in either place: the fixed NaN
/// of this module (D-036).
pub fn max(a: f32, b: f32) -> f32 {
    if is_nan(a) || is_nan(b) {
        return OUTSIDE;
    }
    if b > a { b } else { a }
}

/// `min(max(x, lo), hi)` with the two functions above (`DETERMINISM.md` row 9), for
/// `lo <= hi`. Any of the three may be an infinity: `clamp(x, 0.0, f32::INFINITY)` has no
/// upper bound, and `clamp(f32::INFINITY, lo, hi)` is `hi` (D-037). A NaN in any place, or
/// `lo > hi`: the fixed NaN of this module (D-036).
pub fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
    if is_nan(x) || is_nan(lo) || is_nan(hi) || lo > hi {
        return OUTSIDE;
    }
    min(max(x, lo), hi)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The five NaNs AT-03-09 uses as arguments, and two more: the fixed one, the sign set,
    /// a payload, signalling ones, every bit set.
    pub(crate) const NANS: [u32; 7] = [
        0x7FC0_0000,
        0xFFC0_0000,
        0x7FC0_0001,
        0x7F80_0001,
        0xFFFF_FFFF,
        0xFF80_0001,
        0x7FFF_FFFF,
    ];

    /// A decimal from a source's text as the nearest `f64`. Parsed at run time, so that a
    /// test can quote all the digits the source prints.
    pub(crate) fn decimal(text: &str) -> f64 {
        text.parse().expect("a decimal number")
    }

    /// SplitMix64 (Steele, Lea and Flood, 2014), seeded with a constant.
    pub(crate) struct Rng(pub u64);

    impl Rng {
        pub(crate) fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }

        /// Any `f32` that is not a NaN: random bits, so every exponent is as likely as any
        /// other, and the infinities and both zeros turn up.
        pub(crate) fn any_number(&mut self) -> f32 {
            loop {
                let x = f32::from_bits(self.next() as u32);
                if !x.is_nan() {
                    return x;
                }
            }
        }

        /// Uniform in `[lo, hi)`.
        pub(crate) fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
        }
    }

    const MARKS: [f32; 10] = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        1.0e-45,
        -1.0e-45,
        f32::MAX,
        -f32::MAX,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ];

    #[test]
    fn the_fixed_nan_has_the_prescribed_bits() {
        assert_eq!(OUTSIDE.to_bits(), 0x7FC0_0000);
        for bits in NANS {
            assert!(is_nan(f32::from_bits(bits)));
        }
        for x in MARKS {
            assert!(!is_nan(x));
        }
    }

    #[test]
    fn min_and_max_follow_the_one_rule() {
        // The first argument wins a tie, the sign of a zero included.
        assert_eq!(min(0.0, -0.0).to_bits(), 0.0f32.to_bits());
        assert_eq!(min(-0.0, 0.0).to_bits(), (-0.0f32).to_bits());
        assert_eq!(max(0.0, -0.0).to_bits(), 0.0f32.to_bits());
        assert_eq!(max(-0.0, 0.0).to_bits(), (-0.0f32).to_bits());
        assert_eq!(min(1.0, f32::INFINITY), 1.0);
        assert_eq!(max(1.0, f32::INFINITY), f32::INFINITY);
        assert_eq!(min(f32::NEG_INFINITY, 1.0), f32::NEG_INFINITY);

        let mut rng = Rng(11);
        let check = |a: f32, b: f32| {
            let (lo, hi) = (min(a, b), max(a, b));
            // The result is one of the two arguments, bit for bit, and it is on the right
            // side of both.
            assert!(lo.to_bits() == a.to_bits() || lo.to_bits() == b.to_bits());
            assert!(hi.to_bits() == a.to_bits() || hi.to_bits() == b.to_bits());
            assert!(lo <= a && lo <= b && hi >= a && hi >= b);
            // Equal numbers: the first argument, whatever the other one's bits are.
            if a == b {
                assert_eq!(lo.to_bits(), a.to_bits());
                assert_eq!(hi.to_bits(), a.to_bits());
            }
        };
        for a in MARKS {
            for b in MARKS {
                check(a, b);
            }
        }
        for _ in 0..20_000 {
            check(rng.any_number(), rng.any_number());
        }
    }

    #[test]
    fn clamp_is_min_of_max_and_refuses_bounds_out_of_order() {
        assert_eq!(clamp(5.0, 0.0, f32::INFINITY), 5.0);
        assert_eq!(clamp(f32::INFINITY, -1.0, 2.0), 2.0);
        assert_eq!(clamp(f32::NEG_INFINITY, -1.0, 2.0), -1.0);
        assert_eq!(clamp(0.5, 1.0, 0.0).to_bits(), OUTSIDE.to_bits());
        assert_eq!(
            clamp(0.5, f32::INFINITY, f32::NEG_INFINITY).to_bits(),
            OUTSIDE.to_bits()
        );
        // Equal bounds are in order, whatever the signs of two zeros.
        assert_eq!(clamp(3.0, 0.0, -0.0).to_bits(), (-0.0f32).to_bits());
        assert_eq!(clamp(-3.0, -0.0, 0.0).to_bits(), (-0.0f32).to_bits());

        let mut rng = Rng(12);
        for _ in 0..20_000 {
            let (a, b, x) = (rng.any_number(), rng.any_number(), rng.any_number());
            let (lo, hi) = (min(a, b), max(b, a));
            let got = clamp(x, lo, hi);
            assert_eq!(got.to_bits(), min(max(x, lo), hi).to_bits());
            assert!(got >= lo && got <= hi);
            if x >= lo && x <= hi && lo < hi {
                assert_eq!(got.to_bits(), x.to_bits());
            }
            if lo < hi {
                assert_eq!(clamp(x, hi, lo).to_bits(), OUTSIDE.to_bits());
            }
        }
    }

    #[test]
    fn a_nan_in_any_place_gives_the_fixed_nan() {
        for bits in NANS {
            let nan = f32::from_bits(bits);
            assert_eq!(sqrt(nan).to_bits(), OUTSIDE.to_bits());
            for other in MARKS {
                assert_eq!(min(nan, other).to_bits(), OUTSIDE.to_bits());
                assert_eq!(min(other, nan).to_bits(), OUTSIDE.to_bits());
                assert_eq!(max(nan, other).to_bits(), OUTSIDE.to_bits());
                assert_eq!(max(other, nan).to_bits(), OUTSIDE.to_bits());
                assert_eq!(clamp(nan, other, other).to_bits(), OUTSIDE.to_bits());
                assert_eq!(clamp(other, nan, other).to_bits(), OUTSIDE.to_bits());
                assert_eq!(clamp(other, other, nan).to_bits(), OUTSIDE.to_bits());
            }
        }
    }

    #[test]
    fn sqrt_is_the_rounded_root_and_refuses_negative_numbers() {
        assert_eq!(sqrt(-0.0).to_bits(), (-0.0f32).to_bits());
        assert_eq!(sqrt(0.0).to_bits(), 0.0f32.to_bits());
        assert_eq!(sqrt(f32::INFINITY), f32::INFINITY);
        assert_eq!(sqrt(f32::NEG_INFINITY).to_bits(), OUTSIDE.to_bits());
        assert_eq!(sqrt(-1.0).to_bits(), OUTSIDE.to_bits());
        assert_eq!(sqrt(-1.0e-45).to_bits(), OUTSIDE.to_bits());
        assert_eq!(sqrt(-f32::MAX).to_bits(), OUTSIDE.to_bits());

        let mut rng = Rng(13);
        for k in 0..20_000u32 {
            // Exact squares of integers below 2^12 come back exactly.
            let n = (rng.next() % 4096) as f32;
            assert_eq!(sqrt(n * n), n);
            // Any other positive number: the result r is the f32 nearest to the root, so
            // the true root lies between the midpoints to r's two neighbours. In f64 the
            // midpoints and their squares are exact enough to decide (24-bit r, 25-bit
            // midpoint, 50-bit square).
            let x = if k % 2 == 0 {
                f32::from_bits(rng.next() as u32 & 0x7fff_ffff)
            } else {
                rng.range(0.0, 100.0) as f32
            };
            if !x.is_finite() || x == 0.0 {
                continue;
            }
            let r = sqrt(x);
            let below = f64::from(f32::from_bits(r.to_bits() - 1));
            let above = f64::from(f32::from_bits(r.to_bits() + 1));
            let (r, x) = (f64::from(r), f64::from(x));
            let (low, high) = ((r + below) / 2.0, (r + above) / 2.0);
            assert!(low * low <= x && x <= high * high, "sqrt({x:e})");
            // And any negative number is refused.
            assert_eq!(sqrt(-(x as f32)).to_bits(), OUTSIDE.to_bits());
        }
    }
}
