//! The remainder of an `f32` by `pi/2`, in `f64`.
//!
//! A port to Rust of two files of FreeBSD's `msun`, with the order of operations kept:
//! `lib/msun/src/e_rem_pio2f.c` and `lib/msun/src/k_rem_pio2.c`, as they are at the commit
//! `c8341e61540641af9bc591794387e679c0a93513` of `github.com/freebsd/freebsd-src`. Both
//! carry this notice:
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
//! (`k_rem_pio2.c` says "Developed at SunSoft"; the rest is the same.) `e_rem_pio2f.c`
//! adds: "float version of e_rem_pio2.c. Conversion to float by Ian Lance Taylor, Cygnus
//! Support, ian@cygnus.com. Debugged and optimized by Bruce D. Evans."
//!
//! What differs from the source, and why:
//! - `__kernel_rem_pio2` is ported for the one way the `f32` routines call it: one input
//!   word (`nx = 1`) and the shortest precision (`prec = 0`, so `jk = 3`). With one input
//!   word the source's array `f` only holds table entries, so the table is read directly.
//! - `scalbn(z, n)` is a multiplication by the `f64` `2^n`, which is exact here (nothing
//!   overflows or goes subnormal), and `floor` is a cast and a comparison, so the file needs
//!   no library function (`docs/spec/DETERMINISM.md` 4).
//! - The source's branch for an infinity or a NaN is in the callers, which return the fixed
//!   NaN of the module before they come here.
//! - The loops that the source leaves open-ended (`for(k=1;iq[jk-k]==0;k++);`,
//!   `while(iq[jz]==0)`) carry a bound, so that no index can leave its array whatever the
//!   input. See [`TERMS`].

/// `0x1.8p52`: adding and subtracting it rounds an `f64` below `2^51` to the nearest
/// integer, ties to even (`rnint` of `math_private.h`).
const ROUND: f64 = 6_755_399_441_055_744.0;

/// 53 bits of `2/pi`.
const INVPIO2: f64 = f64::from_bits(0x3FE4_5F30_6DC9_C883);
/// The first 25 bits of `pi/2`.
const PIO2_1: f64 = f64::from_bits(0x3FF9_21FB_5000_0000);
/// `pi/2 - PIO2_1`.
const PIO2_1T: f64 = f64::from_bits(0x3E51_10B4_611A_6263);

/// `2^24` and `2^-24`.
const TWO24: f64 = 16_777_216.0;
const TWON24: f64 = 1.0 / 16_777_216.0;

/// The length of the working arrays: 20 in the source.
///
/// `jz`, the index of the last term in use, starts at 3 and grows only when every bit of
/// the fraction computed so far is zero. For that, `x * 2/pi` would have to carry a run of
/// more than 24 zero bits for each step; an `f32` has 24 significant bits and the table
/// has no zero entry, so one or two steps is what happens. The bound below (`jz` stays
/// under `TERMS - 1`) is therefore not reached by any `f32`; it is there so that the
/// function cannot index outside an array, since no function of the module may panic. If
/// it were reached, the terms in hand would be used as they are.
const TERMS: usize = 20;

/// `jk` for `prec = 0` (`init_jk[0]`), and `jp = jk`.
const JK: usize = 3;

/// `2/pi` in pieces of 24 bits: entry `i` holds the bits `24 i` to `24 i + 23` after the
/// binary point. The first 66 entries of the source's `ipio2`, which is the whole table
/// for `double`. An `f32` needs `jv + jz < 4 + 20` of them.
const IPIO2: [i32; 66] = [
    0xA2F983, 0x6E4E44, 0x1529FC, 0x2757D1, 0xF534DD, 0xC0DB62, 0x95993C, 0x439041, 0xFE5163,
    0xABDEBB, 0xC561B7, 0x246E3A, 0x424DD2, 0xE00649, 0x2EEA09, 0xD1921C, 0xFE1DEB, 0x1CB129,
    0xA73EE8, 0x8235F5, 0x2EBB44, 0x84E99C, 0x7026B4, 0x5F7E41, 0x3991D6, 0x398353, 0x39F49C,
    0x845F8B, 0xBDF928, 0x3B1FF8, 0x97FFDE, 0x05980F, 0xEF2F11, 0x8B5A0A, 0x6D1F6D, 0x367ECF,
    0x27CB09, 0xB74F46, 0x3F669E, 0x5FEA2D, 0x7527BA, 0xC7EBE5, 0xF17B3D, 0x0739F7, 0x8A5292,
    0xEA6BFB, 0x5FB11F, 0x8D5D08, 0x560330, 0x46FC7B, 0x6BABF0, 0xCFBC20, 0x9AF436, 0x1DA9E3,
    0x91615E, 0xE61B08, 0x659985, 0x5F14A0, 0x68408D, 0xFFD880, 0x4D7327, 0x310606, 0x1556CA,
    0x73A8C9, 0x60E27B, 0xC08C6B,
];

/// `pi/2` in pieces of 24 bits, each exact in an `f64` (`PIo2` of the source).
const PIO2: [f64; 8] = [
    f64::from_bits(0x3FF9_21FB_4000_0000),
    f64::from_bits(0x3E74_442D_0000_0000),
    f64::from_bits(0x3CF8_4698_8000_0000),
    f64::from_bits(0x3B78_CC51_6000_0000),
    f64::from_bits(0x39F0_1B83_8000_0000),
    f64::from_bits(0x387A_2520_4000_0000),
    f64::from_bits(0x36E3_8222_8000_0000),
    f64::from_bits(0x3569_F31D_0000_0000),
];

/// The `f64` `2^n`, for `-1022 <= n <= 1023`. Here `|n|` stays below 600.
#[inline]
const fn pow2(n: i32) -> f64 {
    f64::from_bits(((1023 + n) as u64) << 52)
}

/// The largest integer not above `v`, for `|v|` below `2^63`: truncate through an integer,
/// then step down if that went up.
#[inline]
fn floor(v: f64) -> f64 {
    let t = (v as i64) as f64;
    if t > v { t - 1.0 } else { t }
}

/// `__ieee754_rem_pio2f`: `(n, y)` with `x = n pi/2 + y` and `|y| <= pi/4` (a little more
/// at the ends), where only the last two bits of `n` matter to the callers. `x` is finite.
pub(super) fn rem_pio2f(x: f32) -> (i32, f64) {
    let hx = x.to_bits() as i32;
    let ix = hx & 0x7fff_ffff;
    // 33+53 bit pi is good enough for medium size
    if ix < 0x4dc9_0fdb {
        // |x| ~< 2^28*(pi/2), medium size
        let f = (f64::from(x) * INVPIO2 + ROUND) - ROUND;
        let n = f as i32;
        let r = f64::from(x) - f * PIO2_1;
        let w = f * PIO2_1T;
        return (n, r - w);
    }
    // all other (large) arguments
    // set z = scalbn(|x|,ilogb(|x|)-23)
    let e0 = (ix >> 23) - 150; // e0 = ilogb(|x|)-23;
    let z = f32::from_bits((ix - (e0 << 23)) as u32);
    let (n, y) = kernel_rem_pio2(f64::from(z), e0);
    if hx < 0 { (-n, -y) } else { (n, y) }
}

/// `__kernel_rem_pio2(x, y, e0, 1, 0)`: for the integer-valued `x` in `[2^23, 2^24)` and
/// the exponent `e0`, the last three bits of `N` and `y = x 2^e0 - N pi/2` with
/// `|y| < pi/2`... in fact `|y| <= pi/4`, since `N` is the nearest integer.
///
/// The method (the source's long comment has it in full): the product of `x` with the bits
/// of `2/pi` that matter is formed in pieces of 24 bits, the integer part gives `N`, and
/// the fraction is multiplied by `pi/2`.
fn kernel_rem_pio2(x: f64, e0: i32) -> (i32, f64) {
    let mut iq = [0i32; TERMS];
    let mut fq = [0.0f64; TERMS];
    let mut q = [0.0f64; TERMS];

    // determine jx,jv,q0, note that 3>q0   (jx = nx-1 = 0)
    let mut jv = (e0 - 3) / 24;
    if jv < 0 {
        jv = 0;
    }
    let mut q0 = e0 - 24 * (jv + 1);
    let jv = jv as usize;

    // compute q[0],q[1],...q[jk]   (f[i] = ipio2[jv+i]; one input word)
    for (qi, &bits) in q.iter_mut().zip(&IPIO2[jv..]).take(JK + 1) {
        *qi = x * f64::from(bits);
    }

    let mut jz = JK;
    let (mut n, mut z, ih) = loop {
        // distill q[] into iq[] reversingly
        let mut z = q[jz];
        for (i, j) in (1..=jz).rev().enumerate() {
            let fw = f64::from((TWON24 * z) as i32);
            iq[i] = (z - TWO24 * fw) as i32;
            z = q[j - 1] + fw;
        }

        // compute n
        z *= pow2(q0); // actual value of z
        z -= 8.0 * floor(z * 0.125); // trim off integer >= 8
        let mut n = z as i32;
        z -= f64::from(n);
        let mut ih = 0;
        if q0 > 0 {
            // need iq[jz-1] to determine n
            let i = iq[jz - 1] >> (24 - q0);
            n += i;
            iq[jz - 1] -= i << (24 - q0);
            ih = iq[jz - 1] >> (23 - q0);
        } else if q0 == 0 {
            ih = iq[jz - 1] >> 23;
        } else if z >= 0.5 {
            ih = 2;
        }

        if ih > 0 {
            // q > 0.5
            n += 1;
            let mut carry = 0;
            for item in iq.iter_mut().take(jz) {
                // compute 1-q
                let j = *item;
                if carry == 0 {
                    if j != 0 {
                        carry = 1;
                        *item = 0x100_0000 - j;
                    }
                } else {
                    *item = 0xff_ffff - j;
                }
            }
            // rare case: chance is 1 in 12
            if q0 == 1 {
                iq[jz - 1] &= 0x7f_ffff;
            } else if q0 == 2 {
                iq[jz - 1] &= 0x3f_ffff;
            }
            if ih == 2 {
                z = 1.0 - z;
                if carry != 0 {
                    z -= pow2(q0);
                }
            }
        }

        // check if recomputation is needed
        if z == 0.0 {
            let mut j = 0;
            for &item in &iq[JK..jz] {
                j |= item;
            }
            if j == 0 {
                // need recomputation: k = no. of terms needed
                let mut k = 1;
                while k < JK && iq[JK - k] == 0 {
                    k += 1;
                }
                if jz + k < TERMS - 1 {
                    // add q[jz+1] to q[jz+k]
                    for i in jz + 1..=jz + k {
                        q[i] = x * f64::from(IPIO2[jv + i]);
                    }
                    jz += k;
                    continue;
                }
            }
        }
        break (n, z, ih);
    };

    // chop off zero terms
    if z == 0.0 {
        jz -= 1;
        q0 -= 24;
        while jz > 0 && iq[jz] == 0 {
            jz -= 1;
            q0 -= 24;
        }
    } else {
        // break z into 24-bit if necessary
        z *= pow2(-q0);
        if z >= TWO24 {
            let fw = f64::from((TWON24 * z) as i32);
            iq[jz] = (z - TWO24 * fw) as i32;
            jz += 1;
            q0 += 24;
            iq[jz] = fw as i32;
        } else {
            iq[jz] = z as i32;
        }
    }

    // convert integer "bit" chunk to floating-point value
    let mut fw = pow2(q0);
    for i in (0..=jz).rev() {
        q[i] = fw * f64::from(iq[i]);
        fw *= TWON24;
    }

    // compute PIo2[0,...,jp]*q[jz,...,0]
    for i in (0..=jz).rev() {
        let mut fw = 0.0;
        for (&pi_piece, &qk) in PIO2.iter().zip(&q[i..=jz]).take(JK + 1) {
            fw += pi_piece * qk;
        }
        fq[jz - i] = fw;
    }

    // compress fq[] into y[]   (prec 0)
    let mut fw = 0.0;
    for &term in fq[..=jz].iter().rev() {
        fw += term;
    }
    n &= 7;
    (n, if ih == 0 { fw } else { -fw })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Rng, decimal};
    use super::*;

    /// The `f64` nearest to `pi/2`.
    const HALF_PI: f64 = f64::from_bits(0x3FF9_21FB_5444_2D18);

    #[test]
    fn the_constants_are_the_decimals_of_the_source() {
        // The decimals are the ones the source gives, digit for digit; the bits are the
        // ones in its comments.
        assert_eq!(INVPIO2, decimal("6.36619772367581382433e-01"));
        assert_eq!(PIO2_1, decimal("1.57079631090164184570e+00"));
        assert_eq!(PIO2_1T, decimal("1.58932547735281966916e-08"));
        assert_eq!(ROUND, 1.5 * pow2(52));
        assert_eq!(TWON24, pow2(-24));
        let decimals = [
            "1.57079625129699707031e+00",
            "7.54978941586159635335e-08",
            "5.39030252995776476554e-15",
            "3.28200341580791294123e-22",
            "1.27065575308067607349e-29",
            "1.22933308981111328932e-36",
            "2.73370053816464559624e-44",
            "2.16741683877804819444e-51",
        ];
        assert_eq!(PIO2, decimals.map(decimal));
        // The pieces of pi/2 add up to the f64 pi/2, and the first two table entries are
        // the first 48 bits of 2/pi = 0.636619772367581...
        let sum: f64 = PIO2.iter().rev().sum();
        assert_eq!(sum, HALF_PI);
        let two_over_pi = f64::from(IPIO2[0]) * pow2(-24) + f64::from(IPIO2[1]) * pow2(-48);
        assert!((two_over_pi - core::f64::consts::FRAC_2_PI).abs() < 1.0e-14);
        assert!(IPIO2.iter().all(|&piece| piece > 0 && piece < 0x100_0000));
    }

    #[test]
    fn pow2_and_floor_are_exact() {
        assert_eq!(pow2(0), 1.0);
        assert_eq!(pow2(10), 1024.0);
        assert_eq!(pow2(-3), 0.125);
        assert_eq!(pow2(-600) * pow2(600), 1.0);
        let mut rng = Rng(21);
        for _ in 0..20_000 {
            let v = rng.range(-1.0e6, 1.0e6);
            let f = floor(v);
            assert!(f <= v && v < f + 1.0);
            assert_eq!(f, (f as i64) as f64);
        }
        assert_eq!(floor(-0.5), -1.0);
        assert_eq!(floor(-2.0), -2.0);
        assert_eq!(floor(7.999), 7.0);
    }

    /// `x` split the way `rem_pio2f` splits a large argument.
    fn split(x: f32) -> (f64, i32) {
        let ix = (x.to_bits() & 0x7fff_ffff) as i32;
        let e0 = (ix >> 23) - 150;
        (f64::from(f32::from_bits((ix - (e0 << 23)) as u32)), e0)
    }

    #[test]
    fn the_two_reductions_agree_where_both_apply() {
        // The medium path subtracts a multiple of a two-piece pi/2; the kernel multiplies
        // by the bits of 2/pi. They share no code and no constant, and both are valid for
        // normal numbers below 2^28 pi/2. So over that range each checks the other.
        let mut rng = Rng(22);
        for k in 0..40_000u32 {
            let x = if k % 2 == 0 {
                rng.range(0.8, 2.0e3) as f32
            } else {
                // every exponent from 2^-3 to 2^28
                let exponent = 124 + (rng.next() % 31) as u32;
                f32::from_bits((exponent << 23) | (rng.next() as u32 & 0x7f_ffff))
            };
            let (n, y) = rem_pio2f(x);
            assert!(x.to_bits() < 0x4dc9_0fdb, "the test left the medium range");
            let (z, e0) = split(x);
            let (kn, ky) = kernel_rem_pio2(z, e0);
            assert_eq!(n & 3, kn & 3, "quadrant of {x:e}");
            assert!(
                (y - ky).abs() < 1.0e-13,
                "remainder of {x:e}: {y:e} and {ky:e}"
            );
            // The remainder is the nearest one.
            assert!(y.abs() <= HALF_PI / 2.0 + 1.0e-7);
            // And it is a remainder: n pi/2 + y is x, as far as f64 can say for small n.
            if x < 1.0e3 {
                let back = f64::from(n) * HALF_PI + y;
                assert!((back - f64::from(x)).abs() < 1.0e-12 * f64::from(x) + 1.0e-13);
            }
        }
    }

    #[test]
    fn large_arguments_reduce_to_a_remainder_and_change_sign_with_x() {
        let mut rng = Rng(23);
        for _ in 0..40_000 {
            // every exponent from 2^29 up to the largest: all of them take the kernel
            let exponent = 156 + (rng.next() % 99) as u32;
            let x = f32::from_bits((exponent << 23) | (rng.next() as u32 & 0x7f_ffff));
            assert!(x.is_finite() && x.to_bits() >= 0x4dc9_0fdb);
            let (n, y) = rem_pio2f(x);
            assert!((0..8).contains(&n) && y.abs() <= HALF_PI / 2.0 + 1.0e-12);
            let (minus_n, minus_y) = rem_pio2f(-x);
            assert_eq!((minus_n, minus_y), (-n, -y));
            // Doubling x doubles the angle: 2 x = 2 n pi/2 + 2 y, so the remainder of 2 x
            // is 2 y, less pi/2 if that is beyond pi/4. (2 x is exact in f32.)
            if exponent < 254 {
                let (n2, y2) = rem_pio2f(2.0 * x);
                let half_pi = HALF_PI;
                let (want_n, want_y) = if 2.0 * y > half_pi / 2.0 {
                    (2 * n + 1, 2.0 * y - half_pi)
                } else if 2.0 * y < -half_pi / 2.0 {
                    (2 * n - 1, 2.0 * y + half_pi)
                } else {
                    (2 * n, 2.0 * y)
                };
                // At the very edge either choice is a valid remainder; skip those.
                if (2.0 * y).abs() < half_pi / 2.0 - 1.0e-9
                    || (2.0 * y).abs() > half_pi / 2.0 + 1.0e-9
                {
                    assert_eq!(n2 & 3, want_n & 3, "quadrant of {:e}", 2.0 * x);
                    assert!((y2 - want_y).abs() < 1.0e-13, "remainder of {:e}", 2.0 * x);
                }
            }
        }
        // The largest f32 and the first large argument.
        for x in [f32::MAX, f32::from_bits(0x4dc9_0fdb)] {
            let (n, y) = rem_pio2f(x);
            assert!((0..8).contains(&n) && y.is_finite() && y.abs() < 0.8);
        }
    }
}
