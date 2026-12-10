//! The oracle for the deterministic math module (AT-03-03): the true value of each
//! function as an `f64`, for an `f32` argument. Nothing here comes from the engine.
//!
//! `asin, acos, atan, atan2, exp, ln, sqrt` are the platform's `f64` functions. Their
//! error is far below one `f32` gap (29 more bits), whatever the platform.
//!
//! `sin, cos, tan` of a large argument need the argument reduced by a multiple of pi/2
//! with far more digits of pi than an `f64` has (at `x = 3e38` the multiple has 128 bits).
//! A platform library may or may not do that well, so the oracle does it itself:
//! pi is computed here to about 300 bits with Machin's formula
//! `pi = 16 atan(1/5) - 4 atan(1/239)` (J. Machin, 1706; the series is Gregory's,
//! `atan(1/n) = sum (-1)^k / ((2k+1) n^(2k+1))`) in 384-bit fixed-point integers, and the
//! reduction is exact integer arithmetic. The platform's `f64` `sin` and `cos` are then
//! used only on `[-pi/4, pi/4]`.

use std::cmp::Ordering;
use std::sync::OnceLock;

const LIMBS: usize = 6;
/// Fractional bits: five limbs. The sixth limb is the integer part.
const FRAC: i32 = 320;
/// Unsigned fixed point, least significant limb first.
type Fix = [u64; LIMBS];

const ZERO: Fix = [0; LIMBS];
const ONE: Fix = [0, 0, 0, 0, 0, 1];

fn fix_add(a: &Fix, b: &Fix) -> Fix {
    let mut out = ZERO;
    let mut carry = 0u128;
    for i in 0..LIMBS {
        let sum = u128::from(a[i]) + u128::from(b[i]) + carry;
        out[i] = sum as u64;
        carry = sum >> 64;
    }
    assert_eq!(carry, 0, "fixed-point overflow in the oracle");
    out
}

/// `a - b` for `a >= b`.
fn fix_sub(a: &Fix, b: &Fix) -> Fix {
    let mut out = ZERO;
    let mut borrow = false;
    for i in 0..LIMBS {
        let (d1, b1) = a[i].overflowing_sub(b[i]);
        let (d2, b2) = d1.overflowing_sub(u64::from(borrow));
        out[i] = d2;
        borrow = b1 || b2;
    }
    assert!(
        !borrow,
        "fixed-point subtraction went negative in the oracle"
    );
    out
}

fn fix_cmp(a: &Fix, b: &Fix) -> Ordering {
    for i in (0..LIMBS).rev() {
        match a[i].cmp(&b[i]) {
            Ordering::Equal => {}
            other => return other,
        }
    }
    Ordering::Equal
}

fn fix_mul_small(a: &Fix, m: u64) -> Fix {
    let mut out = ZERO;
    let mut carry = 0u128;
    for i in 0..LIMBS {
        let product = u128::from(a[i]) * u128::from(m) + carry;
        out[i] = product as u64;
        carry = product >> 64;
    }
    assert_eq!(carry, 0, "fixed-point overflow in the oracle");
    out
}

fn fix_div_small(a: &Fix, d: u64) -> Fix {
    let mut out = ZERO;
    let mut rem = 0u128;
    for i in (0..LIMBS).rev() {
        let cur = (rem << 64) | u128::from(a[i]);
        out[i] = (cur / u128::from(d)) as u64;
        rem = cur % u128::from(d);
    }
    out
}

fn fix_shl(a: &Fix, bits: u32) -> Fix {
    let (limbs, rest) = ((bits / 64) as usize, bits % 64);
    let mut out = ZERO;
    for i in (0..LIMBS).rev() {
        if i < limbs {
            continue;
        }
        let mut v = a[i - limbs] << rest;
        if rest > 0 && i > limbs {
            v |= a[i - limbs - 1] >> (64 - rest);
        }
        out[i] = v;
    }
    out
}

fn fix_shr1(a: &Fix) -> Fix {
    let mut out = ZERO;
    for i in 0..LIMBS {
        out[i] = a[i] >> 1;
        if i + 1 < LIMBS {
            out[i] |= a[i + 1] << 63;
        }
    }
    out
}

/// The value as an `f64`: the top 64 bits, then the conversion's rounding.
fn fix_to_f64(a: &Fix) -> f64 {
    let mut top = LIMBS;
    while top > 0 && a[top - 1] == 0 {
        top -= 1;
    }
    if top == 0 {
        return 0.0;
    }
    let hi = a[top - 1];
    let lz = hi.leading_zeros();
    let mut mantissa = hi << lz;
    if lz > 0 && top >= 2 {
        mantissa |= a[top - 2] >> (64 - lz);
    }
    let exponent = 64 * (top as i32 - 1) - lz as i32 - FRAC;
    (mantissa as f64) * super::num::pow2(exponent)
}

/// `atan(1/n)` by Gregory's series. Every term is cut off below `2^-320`.
fn atan_inverse(n: u64) -> Fix {
    let mut power = fix_div_small(&ONE, n);
    let (mut plus, mut minus) = (ZERO, ZERO);
    let mut k = 0u64;
    loop {
        let term = fix_div_small(&power, 2 * k + 1);
        if term == ZERO {
            break;
        }
        if k.is_multiple_of(2) {
            plus = fix_add(&plus, &term);
        } else {
            minus = fix_add(&minus, &term);
        }
        power = fix_div_small(&power, n * n);
        k += 1;
    }
    fix_sub(&plus, &minus)
}

struct Reducer {
    two_pi: Fix,
    half_pi: Fix,
    quarter_pi: Fix,
    /// `2^k mod 2 pi` for `k` from 0 to 127.
    powers: Vec<Fix>,
}

fn reducer() -> &'static Reducer {
    static REDUCER: OnceLock<Reducer> = OnceLock::new();
    REDUCER.get_or_init(|| {
        let pi = fix_sub(
            &fix_mul_small(&atan_inverse(5), 16),
            &fix_mul_small(&atan_inverse(239), 4),
        );
        // A second derivation must agree: the first 256 fractional bits of pi in
        // hexadecimal, 3.243F6A88 85A308D3 13198A2E 03707344 A4093822 299F31D0 082EFA98
        // EC4E6C89 (the digits every table of pi in base 16 begins with; they are also the
        // first eight words of the Blowfish cipher's P-array, B. Schneier, 1993).
        assert_eq!(pi[5], 3, "pi oracle: integer part");
        assert_eq!(
            pi[4], 0x243F_6A88_85A3_08D3,
            "pi oracle: fractional bits 1 to 64"
        );
        assert_eq!(
            pi[3], 0x1319_8A2E_0370_7344,
            "pi oracle: fractional bits 65 to 128"
        );
        assert_eq!(
            pi[2], 0xA409_3822_299F_31D0,
            "pi oracle: fractional bits 129 to 192"
        );
        assert_eq!(
            pi[1], 0x082E_FA98_EC4E_6C89,
            "pi oracle: fractional bits 193 to 256"
        );
        let two_pi = fix_mul_small(&pi, 2);
        let half_pi = fix_shr1(&pi);
        let quarter_pi = fix_shr1(&half_pi);
        let mut powers = Vec::with_capacity(128);
        let mut p = ONE;
        for _ in 0..128 {
            powers.push(p);
            p = fix_mul_small(&p, 2);
            if fix_cmp(&p, &two_pi) != Ordering::Less {
                p = fix_sub(&p, &two_pi);
            }
        }
        Reducer {
            two_pi,
            half_pi,
            quarter_pi,
            powers,
        }
    })
}

/// For a finite `x > 0`: `(n, y)` with `x = n pi/2 + y` modulo `2 pi`, `n` in 0 to 4 and
/// `|y| <= pi/4`. The error of `y` is below `2^-150` before it is rounded to `f64`.
fn reduce(x: f32) -> (u32, f64) {
    let red = reducer();
    let bits = x.to_bits();
    let raw_exponent = ((bits >> 23) & 0xff) as i32;
    let fraction = u64::from(bits & 0x007f_ffff);
    // x = mantissa * 2^exponent, exactly.
    let (mantissa, exponent) = if raw_exponent == 0 {
        (fraction, -149)
    } else {
        (fraction | 0x0080_0000, raw_exponent - 150)
    };
    let mut value = if exponent >= 0 {
        fix_mul_small(&red.powers[exponent as usize], mantissa)
    } else {
        let mut m = ZERO;
        m[0] = mantissa;
        fix_shl(&m, (FRAC + exponent) as u32)
    };
    // value < 2^24 * 2 pi: take off 2 pi * 2^j from the top down.
    for j in (0..=24).rev() {
        let step = fix_shl(&red.two_pi, j);
        if fix_cmp(&value, &step) != Ordering::Less {
            value = fix_sub(&value, &step);
        }
    }
    assert_eq!(fix_cmp(&value, &red.two_pi), Ordering::Less);
    let mut n = 0u32;
    while fix_cmp(&value, &red.half_pi) != Ordering::Less {
        value = fix_sub(&value, &red.half_pi);
        n += 1;
    }
    if fix_cmp(&value, &red.quarter_pi) == Ordering::Greater {
        (n + 1, -fix_to_f64(&fix_sub(&red.half_pi, &value)))
    } else {
        (n, fix_to_f64(&value))
    }
}

/// Below this size no multiple of pi/2 is taken off and the platform function is used
/// on the argument itself.
const DIRECT_BELOW: f32 = 0.5;

pub fn sin(x: f32) -> f64 {
    if x.abs() < DIRECT_BELOW {
        return f64::from(x).sin();
    }
    let (n, y) = reduce(x.abs());
    let value = match n & 3 {
        0 => y.sin(),
        1 => y.cos(),
        2 => -y.sin(),
        _ => -y.cos(),
    };
    if x < 0.0 { -value } else { value }
}

pub fn cos(x: f32) -> f64 {
    if x.abs() < DIRECT_BELOW {
        return f64::from(x).cos();
    }
    let (n, y) = reduce(x.abs());
    match n & 3 {
        0 => y.cos(),
        1 => -y.sin(),
        2 => -y.cos(),
        _ => y.sin(),
    }
}

pub fn tan(x: f32) -> f64 {
    if x.abs() < DIRECT_BELOW {
        return f64::from(x).tan();
    }
    let (n, y) = reduce(x.abs());
    let value = if n & 1 == 0 {
        y.sin() / y.cos()
    } else {
        -y.cos() / y.sin()
    };
    if x < 0.0 { -value } else { value }
}

pub fn asin(x: f32) -> f64 {
    f64::from(x).asin()
}

pub fn acos(x: f32) -> f64 {
    f64::from(x).acos()
}

pub fn atan(x: f32) -> f64 {
    f64::from(x).atan()
}

pub fn atan2(y: f32, x: f32) -> f64 {
    f64::from(y).atan2(f64::from(x))
}

pub fn exp(x: f32) -> f64 {
    f64::from(x).exp()
}

pub fn ln(x: f32) -> f64 {
    f64::from(x).ln()
}

pub fn sqrt(x: f32) -> f64 {
    f64::from(x).sqrt()
}

/// The square root **rounded to `f32`**: what AT-03-03 compares `det::sqrt` with
/// (`ACCEPTANCE.md`: "the correctly rounded value, computed in the support folder with
/// `f64` and rounded to `f32`"; "`sqrt`: 0 ulp (IEEE)").
///
/// The `f64` root is rounded a second time here. That this gives the correctly rounded
/// `f32` root is a known result for formats of 53 and 24 bits (53 >= 2 * 24 + 2); it is
/// INFERENCE in this project, since no source for it was opened. The test does not rely on
/// it: `sqrt_is_nearest` checks every value this function gives with exact arithmetic.
pub fn sqrt_rounded(x: f32) -> f32 {
    f64::from(x).sqrt() as f32
}

/// True if `root` is the `f32` nearest to the true square root of `x` (`x >= 0`, finite).
/// Exact, with no trust in any library: the true root lies between the two midpoints from
/// `root` to its neighbours exactly when `x` lies between their squares. A midpoint of two
/// neighbouring `f32` has at most 25 significant bits, so its square has at most 50 and is
/// exact in `f64`; so are both comparisons.
pub fn sqrt_is_nearest(x: f32, root: f32) -> bool {
    if x == 0.0 {
        // IEEE 754: the root of a zero is that zero, with its sign.
        return root.to_bits() == x.to_bits();
    }
    if !(root > 0.0 && root.is_finite()) {
        return false;
    }
    let up = f64::from(f32::from_bits(root.to_bits() + 1));
    let down = f64::from(f32::from_bits(root.to_bits() - 1));
    let (r, x) = (f64::from(root), f64::from(x));
    let (low, high) = ((r + down) / 2.0, (r + up) / 2.0);
    low * low <= x && x <= high * high
}

/// The rule of `docs/spec/DETERMINISM.md` row 9, written out: `b` if `b < a`, else `a`.
pub fn min(a: f32, b: f32) -> f32 {
    if b < a { b } else { a }
}

/// `b` if `b > a`, else `a`.
pub fn max(a: f32, b: f32) -> f32 {
    if b > a { b } else { a }
}

/// `min(max(x, lo), hi)` with the two rules above.
pub fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
    min(max(x, lo), hi)
}
