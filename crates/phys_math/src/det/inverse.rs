//! `asin`, `acos`, `atan` and `atan2` of an `f32`.
//!
//! A port to Rust of four files of FreeBSD's `msun`, with the order of operations kept:
//! `lib/msun/src/e_asinf.c`, `e_acosf.c`, `s_atanf.c` and `e_atan2f.c`, as they are at the
//! commit `c8341e61540641af9bc591794387e679c0a93513` of `github.com/freebsd/freebsd-src`.
//! Each carries this notice:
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
//! - A NaN in any argument, and `|x| > 1` for `asin` and `acos`, return the fixed NaN of
//!   the module, tested on the bits before anything else; the source returns `x + x`,
//!   `(x - x) / (x - x)` or `nan_mix(x, y)`.
//! - The source adds a tiny number to a constant (`pi + tiny`) or tests `huge + x > one`
//!   to raise a floating-point flag. Neither changes a value, and both are left out.
//! - The constants are written with the bits the source gives in its comments; where it
//!   gives only decimals, as the same decimal `f64` converted to `f32`, which is what a C
//!   compiler does with them. A unit test compares the bits with the decimals.
//!
//! The square roots are the language's (`asin` takes one in `f64`, as the source does),
//! always of a positive number.

use super::OUTSIDE;

// The rational approximation of e_asinf.c and e_acosf.c: "The coefficients ... were
// generated over 0x1p-12f <= x <= 0.5f. The maximum error satisfies log2(e) < -30.084."
const PS0: f32 = f32::from_bits(0x3e2a_aaab);
const PS1: f32 = f32::from_bits(0xbdf4_c1d1);
const PS2: f32 = f32::from_bits(0x3bb3_3de9);
const QS1: f32 = f32::from_bits(0xbf95_6240);
const QS2: f32 = f32::from_bits(0x3e94_89f9);

/// `pio2` of e_asinf.c: the `f64` nearest to `pi/2`.
const PIO2_F64: f64 = f64::from_bits(0x3FF9_21FB_5444_2D18);

// e_acosf.c
const ACOS_PI: f32 = f32::from_bits(0x4049_0fda);
const PIO2_HI: f32 = f32::from_bits(0x3fc9_0fda);
const PIO2_LO: f32 = f32::from_bits(0x33a2_2168);

// s_atanf.c: atan(0.5), atan(1.0), atan(1.5), atan(inf), each as a high and a low part.
const ATANHI: [f32; 4] = [
    f32::from_bits(0x3eed_6338),
    f32::from_bits(0x3f49_0fda),
    f32::from_bits(0x3f7b_985e),
    f32::from_bits(0x3fc9_0fda),
];
const ATANLO: [f32; 4] = [
    f32::from_bits(0x31ac_3769),
    f32::from_bits(0x3322_2168),
    f32::from_bits(0x3314_0fb4),
    f32::from_bits(0x33a2_2168),
];
const AT: [f32; 5] = [
    3.3333328366e-01_f64 as f32,
    -1.9999158382e-01_f64 as f32,
    1.4253635705e-01_f64 as f32,
    -1.0648017377e-01_f64 as f32,
    6.1687607318e-02_f64 as f32,
];

// e_atan2f.c
const PI_O_4: f32 = f32::from_bits(0x3f49_0fdb);
const PI_O_2: f32 = f32::from_bits(0x3fc9_0fdb);
const PI: f32 = f32::from_bits(0x4049_0fdb);
const PI_LO: f32 = f32::from_bits(0xb3bb_bd2e);

/// The quotient `p / q` both `asin` and `acos` use, at `t`.
#[inline]
fn rational(t: f32) -> f32 {
    let p = t * (PS0 + t * (PS1 + t * PS2));
    let q = 1.0 + t * (QS1 + t * QS2);
    p / q
}

/// `asinf`.
pub(super) fn asin(x: f32) -> f32 {
    let hx = x.to_bits() as i32;
    let ix = hx & 0x7fff_ffff;
    if ix >= 0x3f80_0000 {
        // |x| >= 1
        if ix == 0x3f80_0000 {
            // asin(+-1) = +-pi/2
            return (f64::from(x) * PIO2_F64) as f32;
        }
        // asin(|x|>1), an infinity and a NaN included: outside the domain
        return OUTSIDE;
    }
    if ix < 0x3f00_0000 {
        // |x|<0.5
        if ix < 0x3980_0000 {
            // |x| < 2**-12
            return x;
        }
        let t = x * x;
        let w = rational(t);
        return x + x * w;
    }
    // 1> |x|>= 0.5
    let w = 1.0 - x.abs();
    let t = w * 0.5;
    let w = rational(t);
    let s = f64::from(t).sqrt();
    let t = (PIO2_F64 - 2.0 * (s + s * f64::from(w))) as f32;
    if hx > 0 { t } else { -t }
}

/// `acosf`.
pub(super) fn acos(x: f32) -> f32 {
    let hx = x.to_bits() as i32;
    let ix = hx & 0x7fff_ffff;
    if ix >= 0x3f80_0000 {
        // |x| >= 1
        if ix == 0x3f80_0000 {
            // |x| == 1
            if hx > 0 {
                return 0.0; // acos(1) = 0
            }
            return ACOS_PI + 2.0 * PIO2_LO; // acos(-1)= pi
        }
        // acos(|x|>1), an infinity and a NaN included: outside the domain
        return OUTSIDE;
    }
    if ix < 0x3f00_0000 {
        // |x| < 0.5
        if ix <= 0x3280_0000 {
            // if|x|<2**-26
            return PIO2_HI + PIO2_LO;
        }
        let z = x * x;
        let r = rational(z);
        return PIO2_HI - (x - (PIO2_LO - x * r));
    }
    if hx < 0 {
        // x < -0.5
        let z = (1.0 + x) * 0.5;
        let r = rational(z);
        let s = z.sqrt();
        let w = r * s - PIO2_LO;
        return ACOS_PI - 2.0 * (s + w);
    }
    // x > 0.5
    let z = (1.0 - x) * 0.5;
    let s = z.sqrt();
    let df = f32::from_bits(s.to_bits() & 0xffff_f000);
    let c = (z - df * df) / (s + df);
    let r = rational(z);
    let w = r * s + c;
    2.0 * (df + w)
}

/// `atanf`.
pub(super) fn atan(x: f32) -> f32 {
    let hx = x.to_bits() as i32;
    let ix = hx & 0x7fff_ffff;
    if ix >= 0x4c80_0000 {
        // if |x| >= 2**26
        if ix > 0x7f80_0000 {
            return OUTSIDE; // NaN
        }
        return if hx > 0 {
            ATANHI[3] + ATANLO[3]
        } else {
            -ATANHI[3] - ATANLO[3]
        };
    }
    // The reduced argument, and which table entry it is measured from (none: directly).
    let (x, id) = if ix < 0x3ee0_0000 {
        // |x| < 0.4375
        if ix < 0x3980_0000 {
            // |x| < 2**-12
            return x;
        }
        (x, None)
    } else {
        let x = x.abs();
        if ix < 0x3f98_0000 {
            // |x| < 1.1875
            if ix < 0x3f30_0000 {
                // 7/16 <=|x|<11/16
                ((2.0 * x - 1.0) / (2.0 + x), Some(0))
            } else {
                // 11/16<=|x|< 19/16
                ((x - 1.0) / (x + 1.0), Some(1))
            }
        } else if ix < 0x401c_0000 {
            // |x| < 2.4375
            ((x - 1.5) / (1.0 + 1.5 * x), Some(2))
        } else {
            // 2.4375 <= |x| < 2**26
            (-1.0 / x, Some(3))
        }
    };
    // end of argument reduction
    let z = x * x;
    let w = z * z;
    // break sum from i=0 to 10 aT[i]z**(i+1) into odd and even poly
    let s1 = z * (AT[0] + w * (AT[2] + w * AT[4]));
    let s2 = w * (AT[1] + w * AT[3]);
    match id {
        None => x - x * (s1 + s2),
        Some(id) => {
            let z = ATANHI[id] - ((x * (s1 + s2) - ATANLO[id]) - x);
            if hx < 0 { -z } else { z }
        }
    }
}

/// `atan2f`. The results at an infinity are the source's, and they are the ones IEEE 754
/// gives (`docs/DECISIONS.md` D-037): each constant is `pi/4`, `pi/2`, `3 pi/4` or `pi`
/// rounded to the nearest `f32`.
pub(super) fn atan2(y: f32, x: f32) -> f32 {
    let hx = x.to_bits() as i32;
    let ix = hx & 0x7fff_ffff;
    let hy = y.to_bits() as i32;
    let iy = hy & 0x7fff_ffff;
    if ix > 0x7f80_0000 || iy > 0x7f80_0000 {
        // x or y is NaN
        return OUTSIDE;
    }
    if hx == 0x3f80_0000 {
        // x=1.0
        return atan(y);
    }
    let mut m = ((hy >> 31) & 1) | ((hx >> 30) & 2); // 2*sign(x)+sign(y)

    // when y = 0
    if iy == 0 {
        return match m {
            0 | 1 => y, // atan(+-0,+anything)=+-0
            2 => PI,    // atan(+0,-anything) = pi
            _ => -PI,   // atan(-0,-anything) =-pi
        };
    }
    // when x = 0
    if ix == 0 {
        return if hy < 0 { -PI_O_2 } else { PI_O_2 };
    }

    // when x is INF
    if ix == 0x7f80_0000 {
        if iy == 0x7f80_0000 {
            return match m {
                0 => PI_O_4,        // atan(+INF,+INF)
                1 => -PI_O_4,       // atan(-INF,+INF)
                2 => 3.0 * PI_O_4,  // atan(+INF,-INF)
                _ => -3.0 * PI_O_4, // atan(-INF,-INF)
            };
        }
        return match m {
            0 => 0.0,  // atan(+...,+INF)
            1 => -0.0, // atan(-...,+INF)
            2 => PI,   // atan(+...,-INF)
            _ => -PI,  // atan(-...,-INF)
        };
    }
    // when y is INF
    if iy == 0x7f80_0000 {
        return if hy < 0 { -PI_O_2 } else { PI_O_2 };
    }

    // compute y/x
    let k = (iy - ix) >> 23;
    let z = if k > 26 {
        // |y/x| >  2**26
        m &= 1;
        PI_O_2 + 0.5 * PI_LO
    } else if k < -26 && hx < 0 {
        // 0 > |y|/x > -2**-26
        0.0
    } else {
        // safe to do y/x
        atan((y / x).abs())
    };
    match m {
        0 => z,                // atan(+,+)
        1 => -z,               // atan(-,+)
        2 => PI - (z - PI_LO), // atan(+,-)
        _ => (z - PI_LO) - PI, // atan(-,-)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{NANS, Rng, decimal};
    use super::super::trig;
    use super::*;
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, FRAC_PI_6, PI as PI_F64};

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
        assert_eq!(PS0, f("1.66666672e-01"));
        assert_eq!(PS1, f("-1.19510300e-01"));
        assert_eq!(PS2, f("5.47002675e-03"));
        assert_eq!(QS1, f("-1.16706085e+00"));
        assert_eq!(QS2, f("2.90115148e-01"));
        assert_eq!(PIO2_F64, decimal("1.570796326794896558e+00"));
        assert_eq!(ACOS_PI, f("3.1415925026e+00"));
        assert_eq!(PIO2_HI, f("1.5707962513e+00"));
        assert_eq!(PIO2_LO, f("7.5497894159e-08"));
        let hi = [
            "4.6364760399e-01",
            "7.8539812565e-01",
            "9.8279368877e-01",
            "1.5707962513e+00",
        ];
        let lo = [
            "5.0121582440e-09",
            "3.7748947079e-08",
            "3.4473217170e-08",
            "7.5497894159e-08",
        ];
        assert_eq!(ATANHI, hi.map(f));
        assert_eq!(ATANLO, lo.map(f));
        // Each pair is the arc tangent of 0.5, 1, 1.5 and infinity: the two with a known
        // closed form are checked against it.
        // The low part is the next 24 bits of the constant, cut off (it is the second piece
        // of pi/2 in k_rem_pio2.c, halved for pi/4), so the pair is good to an ulp of the
        // low part: 3.6e-15 for pi/4 and 7.1e-15 for pi/2.
        assert!((f64::from(ATANHI[1]) + f64::from(ATANLO[1]) - FRAC_PI_4).abs() < 3.6e-15);
        assert!((f64::from(ATANHI[3]) + f64::from(ATANLO[3]) - FRAC_PI_2).abs() < 7.2e-15);
        assert_eq!(PI_O_4, f("7.8539818525e-01"));
        assert_eq!(PI_O_2, f("1.5707963705e+00"));
        assert_eq!(PI, f("3.1415927410e+00"));
        assert_eq!(PI_LO, f("-8.7422776573e-08"));
        // The four constants atan2 returns at an infinity are the nearest f32 (D-037).
        assert_eq!(PI_O_4, FRAC_PI_4 as f32);
        assert_eq!(PI_O_2, FRAC_PI_2 as f32);
        assert_eq!(PI, PI_F64 as f32);
        assert_eq!(3.0 * PI_O_4, (3.0 * FRAC_PI_4) as f32);
        assert_eq!((3.0 * PI_O_4).to_bits(), 0x4016_CBE4);
        assert_eq!(ATANHI[3] + ATANLO[3], PI_O_2);
        assert_eq!(PIO2_HI + PIO2_LO, PI_O_2);
        assert_eq!(ACOS_PI + 2.0 * PIO2_LO, PI);
    }

    #[test]
    fn asin_and_acos_at_their_special_points() {
        assert_eq!(asin(1.0).to_bits(), 0x3FC9_0FDB);
        assert_eq!(asin(-1.0).to_bits(), 0xBFC9_0FDB);
        assert_eq!(acos(1.0).to_bits(), 0.0f32.to_bits());
        assert_eq!(acos(-1.0).to_bits(), 0x4049_0FDB);
        assert_eq!(acos(0.0).to_bits(), 0x3FC9_0FDB);
        assert_eq!(acos(-0.0).to_bits(), 0x3FC9_0FDB);
        for x in [0.0f32, -0.0, 1.0e-45, -1.0e-45, 1.0e-20, -2.0e-4] {
            assert_eq!(asin(x).to_bits(), x.to_bits());
        }
        assert!(near(asin(0.5), FRAC_PI_6, 1.0));
        assert!(near(asin(-0.5), -FRAC_PI_6, 1.0));
        assert!(near(acos(0.5), FRAC_PI_3, 1.0));
        assert!(near(acos(-0.5), 2.0 * FRAC_PI_3, 1.0));
        // Outside: a NaN, and anything beyond 1, an infinity included.
        let above_one = f32::from_bits(1.0f32.to_bits() + 1);
        let beyond = [
            above_one,
            -above_one,
            2.0,
            -2.0,
            f32::MAX,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ];
        for x in NANS.map(f32::from_bits).into_iter().chain(beyond) {
            assert_eq!(asin(x).to_bits(), OUT, "asin({x:e})");
            assert_eq!(acos(x).to_bits(), OUT, "acos({x:e})");
        }
    }

    #[test]
    fn asin_and_acos_undo_sine_and_cosine() {
        let mut rng = Rng(41);
        for k in 0..40_000u32 {
            let x = match k % 4 {
                0 => rng.range(-1.0, 1.0) as f32,
                1 => rng.range(-0.01, 0.01) as f32,
                // near the ends, where the square root does the work
                2 => (1.0 - rng.range(0.0, 1.0e-3)) as f32,
                _ => (rng.range(0.0, 1.0e-3) - 1.0) as f32,
            };
            let (a, c) = (asin(x), acos(x));
            assert!(f64::from(a.abs()) <= FRAC_PI_2 + 1.0e-7 && c >= 0.0);
            assert!(f64::from(c) <= PI_F64 + 1.0e-7);
            // asin is odd, bit for bit.
            assert_eq!(asin(-x).to_bits(), (-a).to_bits());
            // asin(x) + acos(x) = pi/2 and acos(x) + acos(-x) = pi: each term within an
            // ulp of its own size.
            let slack = ulp(f64::from(a)) + ulp(f64::from(c)) + 1.0e-9;
            assert!(
                (f64::from(a) + f64::from(c) - FRAC_PI_2).abs() <= slack,
                "at {x:e}"
            );
            let other = acos(-x);
            let slack = ulp(f64::from(other)) + ulp(f64::from(c)) + 1.0e-9;
            assert!(
                (f64::from(c) + f64::from(other) - PI_F64).abs() <= slack,
                "at {x:e}"
            );
            // The sine of the arc sine is x again: one ulp of the angle, which can be two
            // of x where the angle is in the next binade, and one ulp of the sine.
            let back = trig::sin(a);
            assert!(
                (f64::from(back) - f64::from(x)).abs() <= 3.2 * ulp(f64::from(x)),
                "at {x:e}"
            );
            // The arc cosine is up to pi, so its ulp is up to 2.4e-7 whatever x is.
            let back = trig::cos(c);
            assert!(
                (f64::from(back) - f64::from(x)).abs() <= 2.0 * ulp(f64::from(x)) + 2.5e-7,
                "cos(acos({x:e}))"
            );
        }
    }

    #[test]
    fn near_zero_the_arc_series_are_met() {
        let mut rng = Rng(42);
        for _ in 0..20_000 {
            let x = rng.range(-0.1, 0.1) as f32;
            let d = f64::from(x);
            let d2 = d * d;
            // asin x = x + x^3/6 + 3x^5/40 + 15x^7/336 + 105x^9/3456 + 945x^11/42240 + ...
            let arc_sine = d
                * (1.0
                    + d2 * (1.0 / 6.0
                        + d2 * (3.0 / 40.0
                            + d2 * (15.0 / 336.0
                                + d2 * (105.0 / 3456.0
                                    + d2 * (945.0 / 42240.0 + d2 * (10395.0 / 599_040.0)))))));
            // atan x = x (1 - x^2 (1/3 - x^2 (1/5 - ...))), to x^17
            let mut series = 0.0;
            for n in (0..9).rev() {
                series = 1.0 / f64::from(2 * n + 1) - d2 * series;
            }
            let arc_tangent = d * series;
            assert!(near(asin(x), arc_sine, 1.0), "asin({x:e})");
            assert!(near(atan(x), arc_tangent, 1.0), "atan({x:e})");
            assert!(near(acos(x), FRAC_PI_2 - arc_sine, 1.0), "acos({x:e})");
        }
    }

    #[test]
    fn atan_at_its_special_points_and_against_the_tangent() {
        assert_eq!(atan(f32::INFINITY).to_bits(), 0x3FC9_0FDB);
        assert_eq!(atan(f32::NEG_INFINITY).to_bits(), 0xBFC9_0FDB);
        assert_eq!(atan(f32::MAX).to_bits(), 0x3FC9_0FDB);
        for x in [0.0f32, -0.0, 1.0e-45, -1.0e-45, 1.0e-20, -2.0e-4] {
            assert_eq!(atan(x).to_bits(), x.to_bits());
        }
        for bits in NANS {
            assert_eq!(atan(f32::from_bits(bits)).to_bits(), OUT);
        }
        assert!(near(atan(1.0), FRAC_PI_4, 1.0));
        // tan(pi/6) = 1/sqrt(3) and tan(pi/3) = sqrt(3).
        let root3 = 3.0f64.sqrt();
        assert!(near(atan((1.0 / root3) as f32), FRAC_PI_6, 1.5));
        assert!(near(atan(root3 as f32), FRAC_PI_3, 1.5));

        let mut rng = Rng(43);
        for k in 0..40_000u32 {
            let x = match k % 4 {
                0 => rng.range(-3.0, 3.0) as f32,
                1 => rng.range(-100.0, 100.0) as f32,
                2 => rng.range(-0.5, 0.5) as f32,
                _ => rng.any_number(),
            };
            if !x.is_finite() {
                continue;
            }
            let a = atan(x);
            assert!(f64::from(a.abs()) <= FRAC_PI_2 + 1.0e-7);
            assert_eq!(atan(-x).to_bits(), (-a).to_bits());
            // atan(x) + atan(1/x) = pi/2 for x > 0, where 1/x is a normal number. The
            // rounding of 1/x moves its arc tangent by less than its own ulp.
            let inverse = 1.0 / x.abs();
            if inverse.is_normal() && x != 0.0 {
                let b = atan(inverse);
                let slack = 2.0 * (ulp(f64::from(a)) + ulp(f64::from(b))) + 1.0e-9;
                assert!(
                    (f64::from(a.abs()) + f64::from(b) - FRAC_PI_2).abs() <= slack,
                    "at {x:e}"
                );
            }
            // The tangent of the arc tangent is x again, for moderate x: an error e of the
            // angle shows as (1 + x^2) e.
            if x.abs() < 20.0 && x.abs() > 1.0e-3 {
                let back = f64::from(trig::tan(a));
                let x = f64::from(x);
                let slack = (1.0 + x * x) * 1.5 * ulp(f64::from(a)) + 1.5 * ulp(x);
                assert!((back - x).abs() <= slack, "tan(atan({x:e})) is {back:e}");
            }
        }
    }

    #[test]
    fn atan2_follows_the_table_at_zeros_and_infinities() {
        let (quarter, half, three_quarter, pi) = (
            0x3F49_0FDBu32,
            0x3FC9_0FDBu32,
            0x4016_CBE4u32,
            0x4049_0FDBu32,
        );
        let minus = |bits: u32| bits | 0x8000_0000;
        let inf = f32::INFINITY;
        let finite = [0.0f32, 1.0e-45, 1.0, 3.5, f32::MAX];
        for &v in &finite {
            // y is a zero: the sign of y, and 0 or pi by the sign of x (a zero's included).
            assert_eq!(atan2(0.0, v).to_bits(), 0.0f32.to_bits());
            assert_eq!(atan2(-0.0, v).to_bits(), (-0.0f32).to_bits());
            assert_eq!(atan2(0.0, -v).to_bits(), pi);
            assert_eq!(atan2(-0.0, -v).to_bits(), minus(pi));
            // y finite, x an infinity
            assert_eq!(atan2(v, inf).to_bits(), 0.0f32.to_bits());
            assert_eq!(atan2(-v, inf).to_bits(), (-0.0f32).to_bits());
            assert_eq!(atan2(v, -inf).to_bits(), pi);
            assert_eq!(atan2(-v, -inf).to_bits(), minus(pi));
            // y an infinity, x finite
            assert_eq!(atan2(inf, v).to_bits(), half);
            assert_eq!(atan2(inf, -v).to_bits(), half);
            assert_eq!(atan2(-inf, v).to_bits(), minus(half));
            assert_eq!(atan2(-inf, -v).to_bits(), minus(half));
            // x is a zero, y is not
            if v != 0.0 {
                assert_eq!(atan2(v, 0.0).to_bits(), half);
                assert_eq!(atan2(v, -0.0).to_bits(), half);
                assert_eq!(atan2(-v, 0.0).to_bits(), minus(half));
                assert_eq!(atan2(-v, -0.0).to_bits(), minus(half));
            }
        }
        assert_eq!(atan2(inf, inf).to_bits(), quarter);
        assert_eq!(atan2(-inf, inf).to_bits(), minus(quarter));
        assert_eq!(atan2(inf, -inf).to_bits(), three_quarter);
        assert_eq!(atan2(-inf, -inf).to_bits(), minus(three_quarter));
        for bits in NANS {
            let nan = f32::from_bits(bits);
            for other in [0.0f32, -1.0, inf, -inf, nan] {
                assert_eq!(atan2(nan, other).to_bits(), OUT);
                assert_eq!(atan2(other, nan).to_bits(), OUT);
            }
        }
    }

    #[test]
    fn atan2_is_the_angle_of_the_point() {
        assert!(near(atan2(1.0, 1.0), FRAC_PI_4, 1.0));
        assert!(near(atan2(1.0, -1.0), 3.0 * FRAC_PI_4, 1.0));
        assert!(near(atan2(-1.0, -1.0), -3.0 * FRAC_PI_4, 1.0));
        assert!(near(atan2(-1.0, 1.0), -FRAC_PI_4, 1.0));
        let mut rng = Rng(44);
        for k in 0..40_000u32 {
            let (y, x) = if k % 2 == 0 {
                (
                    rng.range(-100.0, 100.0) as f32,
                    rng.range(-100.0, 100.0) as f32,
                )
            } else {
                (rng.any_number(), rng.any_number())
            };
            if !y.is_finite() || !x.is_finite() || x == 0.0 || y == 0.0 {
                continue;
            }
            let a = atan2(y, x);
            // The quadrant: the sign of y, and beyond pi/2 when x is negative. The f32
            // nearest to pi/2 is a little above pi/2, so an angle just beyond pi/2 may come
            // back as that number or as the one below it.
            assert_eq!(a.is_sign_negative(), y.is_sign_negative());
            assert!(f64::from(a.abs()) <= PI_F64 + 1.0e-6);
            if x < 0.0 {
                assert!(a.abs() >= PIO2_HI, "atan2({y:e}, {x:e}) is {a:e}");
            } else {
                assert!(a.abs() <= PI_O_2, "atan2({y:e}, {x:e}) is {a:e}");
            }
            // Mirror images, bit for bit.
            assert_eq!(atan2(-y, x).to_bits(), (-a).to_bits());
            // Scaling the point by 2 keeps y/x and the exponent difference, so the bits.
            if y.is_normal() && x.is_normal() && (2.0 * y).is_finite() && (2.0 * x).is_finite() {
                assert_eq!(atan2(2.0 * y, 2.0 * x).to_bits(), a.to_bits());
            }
            // Mirroring in the y axis gives pi minus the angle.
            let mirrored = f64::from(atan2(y, -x).abs());
            let slack = 1.5 * (ulp(f64::from(a)) + ulp(mirrored)) + 1.0e-9;
            assert!(
                (f64::from(a.abs()) + mirrored - PI_F64).abs() <= slack,
                "at ({y:e}, {x:e})"
            );
            // And for x > 0 it is the arc tangent of the quotient, bit for bit: the same
            // routine computes it, and where the quotient is beyond 2^26, or overflows, both
            // give the f32 pi/2.
            if x > 0.0 {
                assert_eq!(a.abs().to_bits(), atan((y / x).abs()).to_bits());
            }
        }
    }
}
