//! `exp` and `ln` of an `f32`.
//!
//! A port to Rust of two files of FreeBSD's `msun`, with the order of operations kept:
//! `lib/msun/src/e_expf.c` and `e_logf.c`, as they are at the commit
//! `c8341e61540641af9bc591794387e679c0a93513` of `github.com/freebsd/freebsd-src`. Each
//! carries this notice:
//!
//! ```text
//! ====================================================
//! Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
//!
//! Developed at SunPro, a Sun Microsystems, Inc. business.
//! Permission to use, copy, modify, and distribute this
//! software is freely granted, provided that this notice
//! is preserved.
//! ====================================================
//! ```
//!
//! and says: "float version of [the double file]. Conversion to float by Ian Lance Taylor,
//! Cygnus Support, ian@cygnus.com."
//!
//! What differs from the source:
//! - A NaN, and a negative argument of `ln`, return the fixed NaN of the module, tested on
//!   the bits before anything else; the source returns `x + x` or `(x - x) / zero`.
//! - Where the source computes an overflow or an underflow to raise a floating-point flag
//!   (`huge * huge`, `twom100 * twom100`, `-two25 / vzero`), the value that computation
//!   gives is returned directly: plus infinity, `+0`, minus infinity.
//! - The constants are written with the bits the source gives in its comments; a unit test
//!   compares them with the source's decimals.

use super::OUTSIDE;

/// The `f32` `2^n` for a normal result, at compile time.
const fn pow2(n: i32) -> f32 {
    f32::from_bits(((127 + n) as u32) << 23)
}

// e_expf.c
const HALF: [f32; 2] = [0.5, -0.5];
const O_THRESHOLD: f32 = f32::from_bits(0x42b1_7180);
const U_THRESHOLD: f32 = f32::from_bits(0xc2cf_f1b5);
const LN2HI: [f32; 2] = [f32::from_bits(0x3f31_7200), f32::from_bits(0xbf31_7200)];
const LN2LO: [f32; 2] = [f32::from_bits(0x35bf_be8e), f32::from_bits(0xb5bf_be8e)];
const INVLN2: f32 = f32::from_bits(0x3fb8_aa3b);
// Domain [-0.34568, 0.34568], range ~[-4.278e-9, 4.447e-9]:
// |x*(exp(x)+1)/(exp(x)-1) - p(x)| < 2**-27.74
const P1: f32 = (0x00aa_aa8f as f32) * pow2(-26);
const P2: f32 = -(0x00b5_5215 as f32) * pow2(-32);
/// `2**-100`.
const TWOM100: f32 = f32::from_bits(0x0d80_0000);

// e_logf.c
const LN2_HI: f32 = f32::from_bits(0x3f31_7180);
const LN2_LO: f32 = f32::from_bits(0x3717_f7d1);
const TWO25: f32 = f32::from_bits(0x4c00_0000);
// |(log(1+s)-log(1-s))/s - Lg(s)| < 2**-34.24 (~[-4.95e-11, 4.97e-11]).
const LG1: f32 = (0x00aa_aaaa as f32) * pow2(-24);
const LG2: f32 = (0x00cc_ce13 as f32) * pow2(-25);
const LG3: f32 = (0x0091_e9ee as f32) * pow2(-25);
const LG4: f32 = (0x00f8_9e26 as f32) * pow2(-26);
/// `(float)0.33333333333333333`.
const THIRD: f32 = f32::from_bits(0x3eaa_aaab);

/// `expf`.
pub(super) fn exp(x: f32) -> f32 {
    let bits = x.to_bits();
    let xsb = (bits >> 31) as usize; // sign bit of x
    let hx = bits & 0x7fff_ffff; // high word of |x|

    // filter out non-finite argument
    if hx >= 0x42b1_7218 {
        // if |x|>=88.721...
        if hx > 0x7f80_0000 {
            return OUTSIDE; // NaN
        }
        if hx == 0x7f80_0000 {
            // exp(+-inf)={inf,0}
            return if xsb == 0 { x } else { 0.0 };
        }
        if x > O_THRESHOLD {
            return f32::INFINITY; // overflow
        }
        if x < U_THRESHOLD {
            return 0.0; // underflow
        }
    }

    // argument reduction
    let (mut x, mut hi, mut lo, mut k) = (x, 0.0f32, 0.0f32, 0i32);
    if hx > 0x3eb1_7218 {
        // if  |x| > 0.5 ln2
        if hx < 0x3F85_1592 {
            // and |x| < 1.5 ln2
            hi = x - LN2HI[xsb];
            lo = LN2LO[xsb];
            k = 1 - (xsb as i32) - (xsb as i32);
        } else {
            k = (INVLN2 * x + HALF[xsb]) as i32;
            let t = k as f32;
            hi = x - t * LN2HI[0]; // t*ln2HI is exact here
            lo = t * LN2LO[0];
        }
        x = hi - lo;
    } else if hx < 0x3900_0000 {
        // when |x|<2**-14
        return 1.0 + x;
    }

    // x is now in primary range
    let t = x * x;
    let c = x - t * (P1 + t * P2);
    if k == 0 {
        return 1.0 - ((x * c) / (c - 2.0) - x);
    }
    let y = 1.0 - ((lo - (x * c) / (2.0 - c)) - hi);
    if k >= -125 {
        if k == 128 {
            return y * 2.0 * pow2(127);
        }
        y * pow2(k)
    } else {
        y * pow2(k + 100) * TWOM100
    }
}

/// `logf`.
pub(super) fn ln(x: f32) -> f32 {
    let mut ix = x.to_bits() as i32;
    if (ix & 0x7fff_ffff) > 0x7f80_0000 {
        return OUTSIDE; // NaN
    }
    let mut x = x;
    let mut k = 0;
    if ix < 0x0080_0000 {
        // x < 2**-126
        if (ix & 0x7fff_ffff) == 0 {
            return f32::NEG_INFINITY; // log(+-0)=-inf
        }
        if ix < 0 {
            return OUTSIDE; // log(-#): outside the domain
        }
        // subnormal number, scale up x
        k -= 25;
        x *= TWO25;
        ix = x.to_bits() as i32;
    }
    if ix >= 0x7f80_0000 {
        return x; // plus infinity
    }
    k += (ix >> 23) - 127;
    ix &= 0x007f_ffff;
    let i = (ix + (0x95f64 << 3)) & 0x80_0000;
    let x = f32::from_bits((ix | (i ^ 0x3f80_0000)) as u32); // normalize x or x/2
    k += i >> 23;
    let f = x - 1.0;
    if (0x007f_ffff & (0x8000 + ix)) < 0xc000 {
        // -2**-9 <= f < 2**-9
        if f == 0.0 {
            if k == 0 {
                return 0.0;
            }
            let dk = k as f32;
            return dk * LN2_HI + dk * LN2_LO;
        }
        let r = f * f * (0.5 - THIRD * f);
        if k == 0 {
            return f - r;
        }
        let dk = k as f32;
        return dk * LN2_HI - ((r - dk * LN2_LO) - f);
    }
    let s = f / (2.0 + f);
    let dk = k as f32;
    let z = s * s;
    let i = ix - (0x6147a << 3);
    let w = z * z;
    let j = (0x6b851 << 3) - ix;
    let t1 = w * (LG2 + w * LG4);
    let t2 = z * (LG1 + w * LG3);
    let r = t2 + t1;
    if (i | j) > 0 {
        let hfsq = 0.5 * f * f;
        if k == 0 {
            f - (hfsq - s * (hfsq + r))
        } else {
            dk * LN2_HI - ((hfsq - (s * (hfsq + r) + dk * LN2_LO)) - f)
        }
    } else if k == 0 {
        f - s * (f - r)
    } else {
        dk * LN2_HI - ((s * (f - r) - dk * LN2_LO) - f)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{NANS, Rng, decimal};
    use super::*;
    use core::f64::consts::{E, LN_2};

    const OUT: u32 = 0x7FC0_0000;

    fn ulp(x: f64) -> f64 {
        let x = (x as f32).abs();
        f64::from(f32::from_bits(x.to_bits() + 1)) - f64::from(x)
    }

    fn near(got: f32, want: f64, ulps: f64) -> bool {
        (f64::from(got) - want).abs() <= ulps * ulp(want)
    }

    #[test]
    fn the_constants_are_the_decimals_of_the_source() {
        let f = |text: &str| decimal(text) as f32;
        assert_eq!(O_THRESHOLD, f("8.8721679688e+01"));
        assert_eq!(U_THRESHOLD, f("-1.0397208405e+02"));
        assert_eq!(LN2HI, [f("6.9314575195e-01"), f("-6.9314575195e-01")]);
        assert_eq!(LN2LO, [f("1.4286067653e-06"), f("-1.4286067653e-06")]);
        assert_eq!(INVLN2, f("1.4426950216e+00"));
        assert_eq!(P1, f("1.6666625440e-1"));
        assert_eq!(P2, f("-2.7667332906e-3"));
        assert_eq!(TWOM100, f("7.8886090522e-31"));
        assert_eq!(TWOM100, pow2(-100));
        assert_eq!(LN2_HI, f("6.9313812256e-01"));
        assert_eq!(LN2_LO, f("9.0580006145e-06"));
        assert_eq!(TWO25, f("3.355443200e+07"));
        assert_eq!(TWO25, pow2(25));
        assert_eq!(LG1, f("0.66666662693"));
        assert_eq!(LG2, f("0.40000972152"));
        assert_eq!(LG3, f("0.28498786688"));
        assert_eq!(LG4, f("0.24279078841"));
        assert_eq!(THIRD, f("0.33333333333333333"));
        // Each pair of parts is ln 2, and 1/ln 2 is its inverse.
        assert!((f64::from(LN2HI[0]) + f64::from(LN2LO[0]) - LN_2).abs() < 1.0e-13);
        assert!((f64::from(LN2_HI) + f64::from(LN2_LO) - LN_2).abs() < 1.0e-10);
        assert!((f64::from(INVLN2) * LN_2 - 1.0).abs() < 1.0e-7);
        assert_eq!(pow2(0), 1.0);
        assert_eq!(pow2(-126), f32::MIN_POSITIVE);
        assert_eq!(pow2(127) * 2.0, f32::INFINITY);
    }

    #[test]
    fn exp_at_its_special_points() {
        assert_eq!(exp(0.0), 1.0);
        assert_eq!(exp(-0.0), 1.0);
        assert_eq!(exp(f32::INFINITY), f32::INFINITY);
        assert_eq!(exp(f32::NEG_INFINITY).to_bits(), 0.0f32.to_bits());
        for bits in NANS {
            assert_eq!(exp(f32::from_bits(bits)).to_bits(), OUT);
        }
        assert!(near(exp(1.0), E, 1.0));
        assert!(near(exp(-1.0), 1.0 / E, 1.0));
        assert!(near(exp(2.0), E * E, 1.0));
        // Overflow starts between 88.72283 and 88.72284 (ln of the largest f32 is
        // 88.722839...), and the result is zero below 2^-150 = e^-103.972.
        assert!(exp(88.72283).is_finite());
        assert_eq!(exp(88.72284), f32::INFINITY);
        assert_eq!(exp(89.0), f32::INFINITY);
        assert_eq!(exp(f32::MAX), f32::INFINITY);
        assert_eq!(exp(-104.0).to_bits(), 0.0f32.to_bits());
        assert_eq!(exp(-f32::MAX).to_bits(), 0.0f32.to_bits());
        // Subnormal results. The smallest subnormal is 2^-149 = e^-103.2789, so e^-103 is
        // e^0.2789 = 1.32 of it and e^-100 is e^3.2789 = 26.5 of it. Within one ulp:
        assert!((1..=2).contains(&exp(-103.0).to_bits()));
        assert!((26..=27).contains(&exp(-100.0).to_bits()));
        // Powers of two: e^(k ln 2), with ln 2 rounded to f32, is 2^k to k ulp of ln 2.
        for k in -20i32..=20 {
            let x = (f64::from(k) * LN_2) as f32;
            let want = f64::from(pow2(k)) * (1.0 + (f64::from(x) - f64::from(k) * LN_2));
            assert!(near(exp(x), want, 1.0), "exp({x:e})");
        }
    }

    #[test]
    fn near_zero_the_series_of_exp_and_ln_are_met() {
        let mut rng = Rng(51);
        for _ in 0..20_000 {
            let x = rng.range(-0.1, 0.1) as f32;
            let d = f64::from(x);
            // e^x = sum x^n / n!, to n = 12
            let mut series = 1.0;
            for n in (1..=12).rev() {
                series = 1.0 + d / f64::from(n) * series;
            }
            assert!(near(exp(x), series, 1.0), "exp({x:e})");
            // ln(1 + f) = f - f^2/2 + f^3/3 - ..., to f^14, at the f32 1 + f
            let one_plus = (1.0 + d) as f32;
            let f = f64::from(one_plus) - 1.0;
            let mut series = 0.0;
            for n in (1..=14).rev() {
                series = 1.0 / f64::from(n) - f * series;
            }
            assert!(near(ln(one_plus), f * series, 1.0), "ln({one_plus:e})");
        }
    }

    #[test]
    fn exp_turns_sums_into_products_and_ln_undoes_it() {
        let mut rng = Rng(52);
        let mut last = (f32::NEG_INFINITY, 0.0f32);
        for k in 0..40_000u32 {
            let x = match k % 3 {
                0 => rng.range(-80.0, 80.0) as f32,
                1 => rng.range(-1.0, 1.0) as f32,
                _ => rng.range(-103.0, 88.0) as f32,
            };
            let e = exp(x);
            assert!(e > 0.0 && e.is_finite());
            // e^x e^-x = 1, where both are normal numbers.
            let inverse = exp(-x);
            if e.is_normal() && inverse.is_normal() && inverse.is_finite() {
                assert!(
                    (f64::from(e) * f64::from(inverse) - 1.0).abs() < 2.6e-7,
                    "at {x:e}"
                );
            }
            // e^(x+1) = e e^x, where x + 1 is exact enough: one ulp of x moves the result
            // by one ulp of x relative.
            if x.abs() < 60.0 {
                let shifted = f64::from(exp(x + 1.0));
                let exact_shift = f64::from(x + 1.0) - f64::from(x);
                let want = f64::from(e) * E * (1.0 + (exact_shift - 1.0));
                assert!((shifted / want - 1.0).abs() < 3.0e-7, "at {x:e}");
            }
            // ln undoes exp: an ulp of e^x is 1.2e-7 of it, which is 1.2e-7 in the logarithm.
            if e.is_normal() {
                let back = f64::from(ln(e));
                assert!(
                    (back - f64::from(x)).abs() <= 1.3e-7 + 1.5 * ulp(f64::from(x)),
                    "ln(exp({x:e}))"
                );
            }
            // Monotonic, as far as an ulp of error allows: a larger x never gives a result
            // more than 2 ulp smaller.
            if k % 3 == 0 {
                if x > last.0 && last.0.is_finite() {
                    assert!(f64::from(e) >= f64::from(last.1) - 2.0 * ulp(f64::from(last.1)));
                }
                last = (x, e);
            }
        }
    }

    #[test]
    fn ln_at_its_special_points() {
        assert_eq!(ln(1.0).to_bits(), 0.0f32.to_bits());
        assert_eq!(ln(0.0), f32::NEG_INFINITY);
        assert_eq!(ln(-0.0), f32::NEG_INFINITY);
        assert_eq!(ln(f32::INFINITY), f32::INFINITY);
        let negative = [-1.0e-45f32, -1.0, -f32::MAX, f32::NEG_INFINITY];
        for x in NANS.map(f32::from_bits).into_iter().chain(negative) {
            assert_eq!(ln(x).to_bits(), OUT, "ln({x:e})");
        }
        assert!(near(ln(E as f32), 1.0 + (f64::from(E as f32) - E) / E, 1.0));
        // Powers of two, the subnormal ones included: k ln 2.
        for k in -149i32..=127 {
            let x = if k >= -126 {
                pow2(k)
            } else {
                f32::from_bits(1 << (k + 149))
            };
            assert!(near(ln(x), f64::from(k) * LN_2, 1.0), "ln(2^{k})");
        }
        assert!(near(ln(f32::MAX), 128.0 * LN_2 - 5.960_464_655e-8, 1.0));
    }

    #[test]
    fn ln_turns_products_into_sums() {
        let mut rng = Rng(53);
        for k in 0..40_000u32 {
            let x = match k % 3 {
                0 => rng.range(0.0, 100.0) as f32,
                1 => rng.range(0.5, 2.0) as f32,
                _ => f32::from_bits(rng.next() as u32 & 0x7fff_ffff),
            };
            if !x.is_finite() || x == 0.0 {
                continue;
            }
            let l = f64::from(ln(x));
            assert_eq!(l < 0.0, x < 1.0, "the sign of ln({x:e})");
            // ln(2 x) = ln x + ln 2: 2 x is exact, each logarithm within an ulp.
            let twice = 2.0 * x;
            if twice.is_finite() {
                let l2 = f64::from(ln(twice));
                assert!(
                    (l2 - l - LN_2).abs() <= 1.1 * (ulp(l) + ulp(l2)),
                    "at {x:e}"
                );
            }
            // ln(1/x) = -ln x, to the rounding of 1/x (6e-8 relative) and an ulp each.
            let inverse = 1.0 / x;
            if inverse.is_normal() && x.is_normal() {
                let li = f64::from(ln(inverse));
                assert!(
                    (li + l).abs() <= 6.0e-8 + 1.1 * (ulp(l) + ulp(li)),
                    "at {x:e}"
                );
            }
            // exp undoes ln, to an ulp of the logarithm (relative in x) and an ulp of x.
            let back = f64::from(exp(l as f32));
            let x = f64::from(x);
            if back.is_finite() && back > 1.0e-37 {
                assert!(
                    (back / x - 1.0).abs() <= 1.1 * ulp(l) + 2.5e-7,
                    "exp(ln({x:e}))"
                );
            }
        }
    }
}
