//! `sin`, `cos` and `tan` of an `f32`.
//!
//! A port to Rust of six files of FreeBSD's `msun`, with the order of operations kept:
//! `lib/msun/src/k_sinf.c`, `k_cosf.c`, `k_tanf.c`, `s_sinf.c`, `s_cosf.c` and `s_tanf.c`,
//! as they are at the commit `c8341e61540641af9bc591794387e679c0a93513` of
//! `github.com/freebsd/freebsd-src`. Five of them carry this notice:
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
//! and `k_tanf.c` carries this one:
//!
//! ```text
//! ====================================================
//! Copyright 2004 Sun Microsystems, Inc.  All Rights Reserved.
//!
//! Permission to use, copy, modify, and distribute this
//! software is freely granted, provided that this notice
//! is preserved.
//! ====================================================
//! ```
//!
//! Each says: "float version of [the double file]. Conversion to float by Ian Lance Taylor,
//! Cygnus Support, ian@cygnus.com. Optimized by Bruce D. Evans." (`k_cosf.c`: "Debugged and
//! optimized".)
//!
//! The kernels take the reduced argument as an `f64`, evaluate a short polynomial in `f64`
//! and round to `f32` once: that is the source's design, and it is why these functions are
//! within one ulp. What differs from the source:
//! - A NaN or an infinity returns the fixed NaN of the module, tested on the bits before
//!   anything else; the source returns `x - x`.
//! - The source's `if(((int)x)==0)` in front of `return x` only raises a floating-point
//!   flag; it is always true there and is left out.
//! - The constants the source writes as hexadecimal floating-point numbers are written as
//!   their integer mantissa times a power of two, which Rust evaluates exactly at compile
//!   time; a unit test compares each with the decimal in the source's comment.

use super::OUTSIDE;
use super::rem_pio2::rem_pio2f;

/// The `f64` `2^n` for small `n`, at compile time.
const fn pow2(n: i32) -> f64 {
    f64::from_bits(((1023 + n) as u64) << 52)
}

// k_sinf.c: |sin(x)/x - s(x)| < 2**-37.5 (~[-4.89e-12, 4.824e-12]).
const S1: f64 = -(0x15_5555_54cb_ac77_u64 as f64) * pow2(-55);
const S2: f64 = (0x11_1110_896e_fbb2_u64 as f64) * pow2(-59);
const S3: f64 = -(0x1a_00f9_e2ca_e774_u64 as f64) * pow2(-65);
const S4: f64 = (0x16_cd87_8c3b_46a7_u64 as f64) * pow2(-71);

// k_cosf.c: |cos(x) - c(x)| < 2**-34.1 (~[-5.37e-11, 5.295e-11]).
const C0: f64 = -(0x1f_ffff_fd0c_5e81_u64 as f64) * pow2(-54);
const C1: f64 = (0x15_5553_e105_3a42_u64 as f64) * pow2(-57);
const C2: f64 = -(0x16_c087_e80f_1e27_u64 as f64) * pow2(-62);
const C3: f64 = (0x19_9342_e0ee_5069_u64 as f64) * pow2(-68);

// k_tanf.c: |tan(x)/x - t(x)| < 2**-25.5 (~[-2e-08, 2e-08]).
const T: [f64; 6] = [
    (0x15_554d_3418_c99f_u64 as f64) * pow2(-54),
    (0x11_12fd_3899_9f72_u64 as f64) * pow2(-55),
    (0x1b_54c9_1d86_5afe_u64 as f64) * pow2(-57),
    (0x19_1df3_908c_33ce_u64 as f64) * pow2(-58),
    (0x18_5dad_fcec_f44e_u64 as f64) * pow2(-61),
    (0x13_62b9_bf97_1bcd_u64 as f64) * pow2(-59),
];

// Small multiples of pi/2 rounded to double precision.
const PIO2_1: f64 = f64::from_bits(0x3FF9_21FB_5444_2D18);
const PIO2_2: f64 = f64::from_bits(0x4009_21FB_5444_2D18);
const PIO2_3: f64 = f64::from_bits(0x4012_D97C_7F33_21D2);
const PIO2_4: f64 = f64::from_bits(0x4019_21FB_5444_2D18);

/// `__kernel_sindf`: the sine of `x` for `|x| <= pi/4`.
#[inline]
fn kernel_sin(x: f64) -> f32 {
    let z = x * x;
    let w = z * z;
    let r = S3 + z * S4;
    let s = z * x;
    ((x + s * (S1 + z * S2)) + s * w * r) as f32
}

/// `__kernel_cosdf`: the cosine of `x` for `|x| <= pi/4`.
#[inline]
fn kernel_cos(x: f64) -> f32 {
    let z = x * x;
    let w = z * z;
    let r = C2 + z * C3;
    (((1.0 + z * C0) + w * C1) + (w * z) * r) as f32
}

/// `__kernel_tandf`: for `|x| <= pi/4`, the tangent of `x`, or `-1 / tan(x)` if
/// `reciprocal` (the source's `iy == -1`: the argument was an odd multiple of `pi/2` away).
#[inline]
fn kernel_tan(x: f64, reciprocal: bool) -> f32 {
    let z = x * x;
    // The source splits the polynomial into small independent terms; the order is kept.
    let r = T[4] + z * T[5];
    let t = T[2] + z * T[3];
    let w = z * z;
    let s = z * x;
    let u = T[0] + z * T[1];
    let r = (x + s * u) + (s * w) * (t + w * r);
    if reciprocal {
        (-1.0 / r) as f32
    } else {
        r as f32
    }
}

/// The sine from the remainder `y` and the quadrant `n` of the general reduction.
#[inline]
fn sin_reduced(n: i32, y: f64) -> f32 {
    match n & 3 {
        0 => kernel_sin(y),
        1 => kernel_cos(y),
        2 => kernel_sin(-y),
        _ => -kernel_cos(y),
    }
}

/// The cosine from the remainder `y` and the quadrant `n` of the general reduction.
#[inline]
fn cos_reduced(n: i32, y: f64) -> f32 {
    match n & 3 {
        0 => kernel_cos(y),
        1 => kernel_sin(-y),
        2 => -kernel_cos(y),
        _ => kernel_sin(y),
    }
}

/// `sinf`.
pub(super) fn sin(x: f32) -> f32 {
    let hx = x.to_bits() as i32;
    let ix = hx & 0x7fff_ffff;
    if ix >= 0x7f80_0000 {
        // sin(Inf or NaN): outside the domain
        return OUTSIDE;
    }
    let xd = f64::from(x);

    if ix <= 0x3f49_0fda {
        // |x| ~<= pi/4
        if ix < 0x3980_0000 {
            // |x| < 2**-12
            return x;
        }
        return kernel_sin(xd);
    }
    if ix <= 0x407b_53d1 {
        // |x| ~<= 5*pi/4
        if ix <= 0x4016_cbe3 {
            // |x| ~<= 3pi/4
            return if hx > 0 {
                kernel_cos(xd - PIO2_1)
            } else {
                -kernel_cos(xd + PIO2_1)
            };
        }
        return kernel_sin((if hx > 0 { PIO2_2 } else { -PIO2_2 }) - xd);
    }
    if ix <= 0x40e2_31d5 {
        // |x| ~<= 9*pi/4
        if ix <= 0x40af_eddf {
            // |x| ~<= 7*pi/4
            return if hx > 0 {
                -kernel_cos(xd - PIO2_3)
            } else {
                kernel_cos(xd + PIO2_3)
            };
        }
        return kernel_sin(xd + (if hx > 0 { -PIO2_4 } else { PIO2_4 }));
    }

    // general argument reduction needed
    let (n, y) = rem_pio2f(x);
    sin_reduced(n, y)
}

/// `cosf`.
pub(super) fn cos(x: f32) -> f32 {
    let hx = x.to_bits() as i32;
    let ix = hx & 0x7fff_ffff;
    if ix >= 0x7f80_0000 {
        // cos(Inf or NaN): outside the domain
        return OUTSIDE;
    }
    let xd = f64::from(x);

    if ix <= 0x3f49_0fda {
        // |x| ~<= pi/4
        if ix < 0x3980_0000 {
            // |x| < 2**-12
            return 1.0;
        }
        return kernel_cos(xd);
    }
    if ix <= 0x407b_53d1 {
        // |x| ~<= 5*pi/4
        if ix > 0x4016_cbe3 {
            // |x|  ~> 3*pi/4
            return -kernel_cos(xd + (if hx > 0 { -PIO2_2 } else { PIO2_2 }));
        }
        return if hx > 0 {
            kernel_sin(PIO2_1 - xd)
        } else {
            kernel_sin(xd + PIO2_1)
        };
    }
    if ix <= 0x40e2_31d5 {
        // |x| ~<= 9*pi/4
        if ix > 0x40af_eddf {
            // |x|  ~> 7*pi/4
            return kernel_cos(xd + (if hx > 0 { -PIO2_4 } else { PIO2_4 }));
        }
        return if hx > 0 {
            kernel_sin(xd - PIO2_3)
        } else {
            kernel_sin(-PIO2_3 - xd)
        };
    }

    // general argument reduction needed
    let (n, y) = rem_pio2f(x);
    cos_reduced(n, y)
}

/// The pair `(sin(x), cos(x))`, with the bits [`sin`] and [`cos`] give. Up to `9 pi/4` the
/// two routines have nothing in common to share, so they are called; beyond, the general
/// reduction is done once and both results come from the same remainder, by the same two
/// functions that `sin` and `cos` end in.
pub(super) fn sin_cos(x: f32) -> (f32, f32) {
    let ix = x.to_bits() & 0x7fff_ffff;
    if ix >= 0x7f80_0000 {
        return (OUTSIDE, OUTSIDE);
    }
    if ix <= 0x40e2_31d5 {
        return (sin(x), cos(x));
    }
    let (n, y) = rem_pio2f(x);
    (sin_reduced(n, y), cos_reduced(n, y))
}

/// `tanf`.
pub(super) fn tan(x: f32) -> f32 {
    let hx = x.to_bits() as i32;
    let ix = hx & 0x7fff_ffff;
    if ix >= 0x7f80_0000 {
        // tan(Inf or NaN): outside the domain
        return OUTSIDE;
    }
    let xd = f64::from(x);

    if ix <= 0x3f49_0fda {
        // |x| ~<= pi/4
        if ix < 0x3980_0000 {
            // |x| < 2**-12
            return x;
        }
        return kernel_tan(xd, false);
    }
    if ix <= 0x407b_53d1 {
        // |x| ~<= 5*pi/4
        if ix <= 0x4016_cbe3 {
            // |x| ~<= 3pi/4
            return kernel_tan(xd + (if hx > 0 { -PIO2_1 } else { PIO2_1 }), true);
        }
        return kernel_tan(xd + (if hx > 0 { -PIO2_2 } else { PIO2_2 }), false);
    }
    if ix <= 0x40e2_31d5 {
        // |x| ~<= 9*pi/4
        if ix <= 0x40af_eddf {
            // |x| ~<= 7*pi/4
            return kernel_tan(xd + (if hx > 0 { -PIO2_3 } else { PIO2_3 }), true);
        }
        return kernel_tan(xd + (if hx > 0 { -PIO2_4 } else { PIO2_4 }), false);
    }

    // general argument reduction needed
    let (n, y) = rem_pio2f(x);
    // n even: the tangent; n odd: minus its reciprocal
    kernel_tan(y, (n & 1) != 0)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{NANS, Rng, decimal};
    use super::*;

    /// The arguments of the tests: every range the routines tell apart.
    fn arguments(seed: u64, count: usize) -> Vec<f32> {
        let mut rng = Rng(seed);
        let mut xs = vec![0.0, -0.0, 1.0e-45, -1.0e-45, 1.0, -1.0, f32::MAX, -f32::MAX];
        // the ends of every range of the source, and their neighbours
        for edge in [
            0x3980_0000u32,
            0x3f49_0fda,
            0x4016_cbe3,
            0x407b_53d1,
            0x40af_eddf,
            0x40e2_31d5,
            0x4dc9_0fdb,
        ] {
            for bits in [edge - 1, edge, edge + 1] {
                xs.extend([f32::from_bits(bits), -f32::from_bits(bits)]);
            }
        }
        while xs.len() < count {
            let x = match xs.len() % 4 {
                0 => rng.range(-8.0, 8.0) as f32,
                1 => rng.range(-1.0e4, 1.0e4) as f32,
                2 => rng.range(-0.01, 0.01) as f32,
                _ => rng.any_number(),
            };
            if x.is_finite() {
                xs.push(x);
            }
        }
        xs
    }

    fn ulp(x: f32) -> f64 {
        let x = x.abs();
        f64::from(f32::from_bits(x.to_bits() + 1)) - f64::from(x)
    }

    #[test]
    fn the_constants_are_the_decimals_of_the_source() {
        // The decimals are the ones in the source's comments, digit for digit.
        assert_eq!(S1, decimal("-0.166666666416265235595"));
        assert_eq!(S2, decimal("0.0083333293858894631756"));
        assert_eq!(S3, decimal("-0.000198393348360966317347"));
        assert_eq!(S4, decimal("0.0000027183114939898219064"));
        assert_eq!(C0, decimal("-0.499999997251031003120"));
        assert_eq!(C1, decimal("0.0416666233237390631894"));
        assert_eq!(C2, decimal("-0.00138867637746099294692"));
        assert_eq!(C3, decimal("0.0000243904487962774090654"));
        let t = [
            "0.333331395030791399758",
            "0.133392002712976742718",
            "0.0533812378445670393523",
            "0.0245283181166547278873",
            "0.00297435743359967304927",
            "0.00946564784943673166728",
        ];
        assert_eq!(T, t.map(decimal));
        // M_PI_2 of math.h and its multiples, as a C compiler computes them in double.
        let half_pi = decimal("1.57079632679489661923");
        assert_eq!(PIO2_1, half_pi);
        assert_eq!(PIO2_2, 2.0 * half_pi);
        assert_eq!(PIO2_3, 3.0 * half_pi);
        assert_eq!(PIO2_4, 4.0 * half_pi);
    }

    #[test]
    fn zeros_tiny_arguments_and_the_outside() {
        for x in [0.0f32, -0.0, 1.0e-45, -1.0e-45, 1.0e-30, -2.0e-4] {
            assert_eq!(sin(x).to_bits(), x.to_bits());
            assert_eq!(tan(x).to_bits(), x.to_bits());
            assert_eq!(cos(x), 1.0);
        }
        let outside = OUTSIDE.to_bits();
        let infinities = [f32::INFINITY.to_bits(), f32::NEG_INFINITY.to_bits()];
        for bits in NANS.into_iter().chain(infinities) {
            let x = f32::from_bits(bits);
            assert_eq!(sin(x).to_bits(), outside);
            assert_eq!(cos(x).to_bits(), outside);
            assert_eq!(tan(x).to_bits(), outside);
            let (s, c) = sin_cos(x);
            assert_eq!((s.to_bits(), c.to_bits()), (outside, outside));
        }
    }

    #[test]
    fn textbook_values() {
        // The argument is the f32 nearest to the angle, so the result can be off by the
        // slope times half an ulp of the argument, and by one ulp of its own.
        let pi = f32::from_bits(0x4049_0fdb);
        let near = |got: f32, want: f64, slack: f64| (f64::from(got) - want).abs() <= slack;
        assert!(near(sin(pi / 6.0), 0.5, 1.2e-7));
        assert!(near(cos(pi / 3.0), 0.5, 1.5e-7));
        assert!(near(sin(pi / 2.0), 1.0, 6.0e-8));
        // The f32 pi is 8.742278e-8 above pi, so cos(pi/2) and sin(pi) are minus half of
        // that and minus that: a short pi in the reduction gives zero here.
        assert!(near(cos(pi / 2.0), -4.371_139e-8, 1.0e-14));
        assert!(near(sin(pi), -8.742_278e-8, 1.0e-14));
        assert!(near(cos(pi), -1.0, 6.0e-8));
        assert!(near(tan(pi / 4.0), 1.0, 1.2e-7));
        assert!(near(sin(1.0), 0.841_470_984_807_897, 6.0e-8));
        assert!(near(cos(1.0), 0.540_302_305_868_140, 6.0e-8));
        assert!(near(tan(1.0), 1.557_407_724_654_90, 1.2e-7));
    }

    #[test]
    fn sine_is_odd_cosine_is_even_bit_for_bit() {
        for x in arguments(31, 40_000) {
            assert_eq!(sin(-x).to_bits(), (-sin(x)).to_bits(), "sin at {x:e}");
            assert_eq!(tan(-x).to_bits(), (-tan(x)).to_bits(), "tan at {x:e}");
            assert_eq!(cos(-x).to_bits(), cos(x).to_bits(), "cos at {x:e}");
        }
    }

    #[test]
    fn sin_cos_is_sin_and_cos_bit_for_bit() {
        for x in arguments(32, 40_000) {
            let (s, c) = sin_cos(x);
            assert_eq!(s.to_bits(), sin(x).to_bits(), "sin at {x:e}");
            assert_eq!(c.to_bits(), cos(x).to_bits(), "cos at {x:e}");
        }
    }

    #[test]
    fn the_identities_hold_over_every_range() {
        for x in arguments(33, 40_000) {
            let (s, c, t) = (sin(x), cos(x), tan(x));
            let (sd, cd) = (f64::from(s), f64::from(c));
            assert!(s.abs() <= 1.0 && c.abs() <= 1.0);
            // sin^2 + cos^2 = 1: each is within an ulp, so the sum is within 2.5e-7.
            assert!((sd * sd + cd * cd - 1.0).abs() < 2.5e-7, "at {x:e}");
            // tan = sin / cos, where neither is so small that its own ulp matters.
            if c.abs() > 1.0e-3 && s.abs() > 1.0e-3 {
                let want = sd / cd;
                assert!(
                    (f64::from(t) - want).abs()
                        <= 3.0 * ulp(want as f32) + 2.0 * want.abs() * 1.3e-7,
                    "tan at {x:e}: {t:e} against {want:e}"
                );
            }
            // The double angle. 2 x is exact in f32 unless it overflows.
            let twice = 2.0 * x;
            if twice.is_finite() {
                let (s2, c2) = (f64::from(sin(twice)), f64::from(cos(twice)));
                assert!((s2 - 2.0 * sd * cd).abs() < 3.0e-7, "sin(2x) at {x:e}");
                assert!(
                    (c2 - (cd * cd - sd * sd)).abs() < 3.0e-7,
                    "cos(2x) at {x:e}"
                );
            }
        }
    }

    #[test]
    fn near_zero_the_series_is_met() {
        // For |x| < 0.05 the first terms of the series, in f64, are exact to 1e-16.
        let mut rng = Rng(34);
        for _ in 0..20_000 {
            let x = rng.range(-0.05, 0.05) as f32;
            let d = f64::from(x);
            let d2 = d * d;
            let sine = d * (1.0 - d2 / 6.0 * (1.0 - d2 / 20.0 * (1.0 - d2 / 42.0)));
            let cosine = 1.0 - d2 / 2.0 * (1.0 - d2 / 12.0 * (1.0 - d2 / 30.0));
            let tangent = sine / cosine;
            assert!((f64::from(sin(x)) - sine).abs() <= 0.51 * ulp(sine as f32));
            assert!((f64::from(cos(x)) - cosine).abs() <= 0.51 * ulp(cosine as f32));
            // The tangent's polynomial is a coarser fit (2^-25.5 over the whole range).
            assert!((f64::from(tan(x)) - tangent).abs() <= 0.75 * ulp(tangent as f32));
        }
    }
}
