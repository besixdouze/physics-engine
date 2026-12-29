//! Numbers of about 32 digits: the sum of two `f64`, of which the second is what the rounding of the
//! first left over. The second search for the closest points works with them
//! (`docs/spec/MATH.md` 6.3), and nothing else does.
//!
//! **Sources,** all opened and read (VERIFIED), and written here from their formulas:
//! - T. J. Dekker, "A Floating-Point Technique for Extending the Available Precision", 1971: sections 4
//!   to 6 and the procedures `mul2` and `div2` of its appendix. The product is that of G. W. Veltkamp,
//!   which section 5 gives;
//! - J. R. Shewchuk, "Adaptive Precision Floating-Point Arithmetic and Fast Robust Geometric
//!   Predicates", 1997: theorems 6 (the sum with the larger number first, Dekker), 7 (the sum in any
//!   order, D. E. Knuth), 17 (a number in two halves, Dekker) and 18 (the product, Veltkamp);
//! - M. Joldes, J.-M. Muller and V. Popescu, "Tight and Rigorous Error Bounds for Basic Building Blocks of
//!   Double-Word Arithmetic", 2017: the operations on two such numbers, each with its proven bound.
//!
//! Knuth's own book (volume 2, 1969) was not opened. His sum is taken from the last two.
//!
//! **The same bits everywhere.** Only `+ - * /` on `f64`, rounded to nearest, in the order that is
//! written, and never a fused multiply-add (`docs/spec/DETERMINISM.md` 4).
//!
//! **How far the numbers may go.** The product is exact if it is not below some 1e-290 and no factor is
//! above 1e300. The sizes of a pair are those of `f32`, and no term here has more than three of them.

use crate::vector::V3;
use core::ops::{Add, Div, Mul, Neg, Sub};

/// `2^27 + 1`: it cuts the 53 digits of an `f64` in two.
const SPLITTER: f64 = 134_217_729.0;

/// `high + low`, and `high` is the `f64` nearest to that sum. So two of them compare as their first
/// numbers do, and by their second only if these are equal.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub(crate) struct Twofold {
    high: f64,
    low: f64,
}

/// `a + b`, exact.
#[inline]
pub(crate) fn sum(a: f64, b: f64) -> Twofold {
    let high = a + b;
    let of_b = high - a;
    let of_a = high - of_b;
    Twofold {
        high,
        low: (a - of_a) + (b - of_b),
    }
}

/// `a + b`, exact if `a` is not the smaller one.
#[inline]
fn sum_in_order(a: f64, b: f64) -> Twofold {
    let high = a + b;
    Twofold {
        high,
        low: b - (high - a),
    }
}

/// `a` as the sum of two numbers of at most 26 digits.
#[inline]
fn halves(a: f64) -> [f64; 2] {
    let c = SPLITTER * a;
    let upper = c - (c - a);
    [upper, a - upper]
}

/// `a * b`, exact.
#[inline]
pub(crate) fn product(a: f64, b: f64) -> Twofold {
    let high = a * b;
    let ([a1, a2], [b1, b2]) = (halves(a), halves(b));
    let rest = ((high - a1 * b1) - a2 * b1) - a1 * b2;
    Twofold {
        high,
        low: a2 * b2 - rest,
    }
}

impl Twofold {
    pub(crate) const ZERO: Twofold = Twofold {
        high: 0.0,
        low: 0.0,
    };

    pub(crate) const ONE: Twofold = Twofold {
        high: 1.0,
        low: 0.0,
    };

    /// The nearest `f64`.
    #[inline]
    pub(crate) fn rounded(self) -> f64 {
        self.high
    }

    #[inline]
    pub(crate) fn is_above_zero(self) -> bool {
        self.high > 0.0
    }

    /// Times an `f64`: Algorithm 7 of 2017, off by no more than 1.5 times `2^-106` of the result.
    #[inline]
    pub(crate) fn times(self, y: f64) -> Twofold {
        let c = product(self.high, y);
        let t = sum_in_order(c.high, self.low * y);
        sum_in_order(t.high, t.low + c.low)
    }
}

impl From<f64> for Twofold {
    #[inline]
    fn from(x: f64) -> Twofold {
        Twofold { high: x, low: 0.0 }
    }
}

impl Neg for Twofold {
    type Output = Twofold;

    #[inline]
    fn neg(self) -> Twofold {
        Twofold {
            high: -self.high,
            low: -self.low,
        }
    }
}

/// Algorithm 6 of 2017: off by no more than 3 times `2^-106` of the result, also where the two nearly
/// cancel.
impl Add for Twofold {
    type Output = Twofold;

    #[inline]
    fn add(self, other: Twofold) -> Twofold {
        let s = sum(self.high, other.high);
        let t = sum(self.low, other.low);
        let v = sum_in_order(s.high, s.low + t.high);
        sum_in_order(v.high, t.low + v.low)
    }
}

impl Sub for Twofold {
    type Output = Twofold;

    #[inline]
    fn sub(self, other: Twofold) -> Twofold {
        self + -other
    }
}

/// Algorithm 10 of 2017, which is Dekker's `mul2`: off by less than 7 times `2^-106` of the result.
impl Mul for Twofold {
    type Output = Twofold;

    #[inline]
    fn mul(self, other: Twofold) -> Twofold {
        let c = product(self.high, other.high);
        let beside = self.high * other.low + self.low * other.high;
        sum_in_order(c.high, c.low + beside)
    }
}

/// Algorithm 17 of 2017: off by no more than 16 times `2^-106` of the result. Through zero it is no
/// number.
impl Div for Twofold {
    type Output = Twofold;

    #[inline]
    fn div(self, other: Twofold) -> Twofold {
        let first = self.high / other.high;
        let back = other.times(first);
        let left = (self.high - back.high) + (self.low - back.low);
        sum_in_order(first, left / other.high)
    }
}

/// Three of them.
pub(crate) type W3 = [Twofold; 3];

#[inline]
pub(crate) fn dot(a: &W3, b: &W3) -> Twofold {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `a . b` for a `b` that `f64` holds.
#[inline]
pub(crate) fn dot_plain(a: &W3, b: V3) -> Twofold {
    a[0].times(b[0]) + a[1].times(b[1]) + a[2].times(b[2])
}

#[inline]
pub(crate) fn sub(a: &W3, b: &W3) -> W3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// `a + t b`.
#[inline]
pub(crate) fn along(a: &W3, b: &W3, t: Twofold) -> W3 {
    [a[0] + t * b[0], a[1] + t * b[1], a[2] + t * b[2]]
}

#[inline]
pub(crate) fn cross(a: &W3, b: &W3) -> W3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Against whole numbers, which are exact: every `f64` here is one, so every result is one too.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Rng;

    /// A whole number below `2^256`, without a sign.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    struct Whole {
        upper: u128,
        lower: u128,
    }

    impl Whole {
        fn product(a: u128, b: u128) -> Whole {
            const HALF: u128 = u64::MAX as u128;
            let ([a1, a0], [b1, b0]) = ([a >> 64, a & HALF], [b >> 64, b & HALF]);
            let (low, one, two, high) = (a0 * b0, a1 * b0, a0 * b1, a1 * b1);
            let middle = (low >> 64) + (one & HALF) + (two & HALF);
            Whole {
                upper: high + (one >> 64) + (two >> 64) + (middle >> 64),
                lower: middle << 64 | low & HALF,
            }
        }

        fn plus(self, other: Whole) -> Whole {
            let (lower, carry) = self.lower.overflowing_add(other.lower);
            Whole {
                upper: self.upper + other.upper + u128::from(carry),
                lower,
            }
        }

        /// The larger one less the smaller one.
        fn apart(self, other: Whole) -> Whole {
            let (more, less) = if self > other {
                (self, other)
            } else {
                (other, self)
            };
            let (lower, borrow) = more.lower.overflowing_sub(less.lower);
            Whole {
                upper: more.upper - less.upper - u128::from(borrow),
                lower,
            }
        }

        /// `2^bits` times a number of up to 53 digits.
        fn shifted(digits: u64, bits: u32) -> Whole {
            let digits = u128::from(digits);
            match bits {
                0 => Whole {
                    upper: 0,
                    lower: digits,
                },
                1..128 => Whole {
                    upper: digits >> (128 - bits),
                    lower: digits << bits,
                },
                _ => Whole {
                    upper: digits << (bits - 128),
                    lower: 0,
                },
            }
        }

        /// `x` without its sign, from its bits.
        fn of(x: f64) -> Whole {
            let digits = x.to_bits() & ((1 << 52) - 1) | 1 << 52;
            let power = (x.to_bits() >> 52 & 0x7ff) as i32 - 1_075;
            if x == 0.0 {
                Whole::shifted(0, 0)
            } else if power >= 0 {
                Whole::shifted(digits, power as u32)
            } else {
                assert!(digits.trailing_zeros() as i32 >= -power, "{x} is not whole");
                Whole::shifted(digits >> -power, 0)
            }
        }
    }

    /// Whether a number is the exact one, but for `bound` times `2^-106` of it.
    fn near(found: Twofold, exact: Whole, bound: u128) -> bool {
        let (high, low) = (Whole::of(found.high), Whole::of(found.low));
        let same_side = (found.high < 0.0) == (found.low < 0.0);
        let found = if same_side {
            high.plus(low)
        } else {
            high.apart(low)
        };
        let off = found.apart(exact);
        // The exact number is below 2^212, so its share fits.
        let share = exact.lower >> 106 | exact.upper << 22;
        off.upper == 0 && off.lower <= bound * (share + 1)
    }

    fn whole(x: f64) -> i128 {
        assert!(x.abs() < 1e38 && x as i128 as f64 == x, "{x} is not whole");
        x as i128
    }

    /// The sum of the two, which have to be in order.
    fn both(x: Twofold) -> i128 {
        assert_eq!(x.high + x.low, x.high, "{x:?} is not in order");
        whole(x.high) + whole(x.low)
    }

    /// Up to 53 digits at random times `2^shift`; one time in eight 0, 1 or all digits set.
    fn number(rng: &mut Rng, shift: u32) -> f64 {
        let digits = match rng.below(24) {
            0 => 0,
            1 => 1,
            2 => (1 << 53) - 1,
            _ => rng.next() >> (11 + rng.below(12)),
        };
        let x = digits as f64 * (1u64 << shift) as f64;
        if rng.below(2) == 0 { x } else { -x }
    }

    /// One of up to `2^106`. One time in four it nearly cancels with `other`.
    fn twofold(rng: &mut Rng, other: Option<Twofold>) -> Twofold {
        if let Some(other) = other.filter(|_| rng.below(4) == 0) {
            return sum(-other.high, (-0.5 * other.low).trunc());
        }
        let high = number(rng, 53);
        let mut low = number(rng, 0);
        while high + low != high {
            low = (0.5 * low).trunc();
        }
        Twofold { high, low }
    }

    #[test]
    fn a_sum_and_a_product_lose_nothing() {
        let mut rng = Rng(621);
        for _ in 0..200_000 {
            let shifts = [rng.below(61) as u32, rng.below(61) as u32];
            let [a, b] = shifts.map(|shift| number(&mut rng, shift));
            assert_eq!(both(sum(a, b)), whole(a) + whole(b), "{a} + {b}");
            let (more, less) = if a.abs() < b.abs() { (b, a) } else { (a, b) };
            assert_eq!(both(sum_in_order(more, less)), whole(a) + whole(b));
            let [upper, lower] = halves(a);
            assert_eq!(whole(upper) + whole(lower), whole(a));
            for half in [upper, lower] {
                let digits = whole(half).unsigned_abs();
                assert!(digits == 0 || digits.ilog2() - digits.trailing_zeros() < 26);
            }
            let [a, b] = shifts.map(|shift| number(&mut rng, shift % 11));
            assert_eq!(both(product(a, b)), whole(a) * whole(b), "{a} * {b}");
        }
    }

    /// Each by the bound that its source proves.
    #[test]
    fn the_operations_keep_their_bounds() {
        let mut rng = Rng(622);
        let mut cancelled = 0;
        for _ in 0..200_000 {
            let a = twofold(&mut rng, None);
            let b = twofold(&mut rng, Some(a));
            let (x, y) = (both(a), both(b));
            for (found, exact) in [(a + b, x + y), (a - b, x - y)] {
                let (off, exact) = ((both(found) - exact).unsigned_abs(), exact.unsigned_abs());
                assert!(off <= 3 * ((exact >> 106) + 1), "{a:?} and {b:?}");
                cancelled += usize::from(exact < x.unsigned_abs() >> 20);
            }
            assert_eq!((a < b, a == b, both(-a)), (x < y, x == y, -x));

            let found = a * b;
            let exact = Whole::product(x.unsigned_abs(), y.unsigned_abs());
            assert!(near(found, exact, 7), "{a:?} * {b:?} = {found:?}");
            assert!(x == 0 || y == 0 || (found.high < 0.0) == ((x < 0) != (y < 0)));
            let found = a.times(b.high);
            let exact = Whole::product(x.unsigned_abs(), whole(b.high).unsigned_abs());
            assert!(near(found, exact, 2), "{a:?} * {} = {found:?}", b.high);

            // `a / b` is no whole number, but times `b` it is `a`, with the bounds of both.
            if y != 0 {
                let off = ((a / b) * b - a).high.abs();
                let most = 24.0 * a.high.abs() / (1u128 << 106) as f64;
                assert!(off <= most, "{a:?} / {b:?} is off by {off}");
            }
        }
        assert!(cancelled > 20_000, "{cancelled}");
    }

    /// Numbers small enough for every step to be exact.
    #[test]
    fn vectors_of_small_whole_numbers_are_exact() {
        let mut rng = Rng(623);
        for _ in 0..20_000 {
            let mut small =
                || [0; 3].map(|_: i32| (rng.next() % ((1 << 51) + 1)) as i128 - (1 << 50));
            let (a, b, t) = (small(), small(), small()[0]);
            let plain = |v: [i128; 3]| v.map(|x| x as f64);
            let (p, q) = (plain(a).map(Twofold::from), plain(b).map(Twofold::from));
            let products = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            assert_eq!(both(dot(&p, &q)), products);
            assert_eq!(both(dot_plain(&p, plain(b))), products);
            let (across, less) = (cross(&p, &q), sub(&p, &q));
            let far = along(&p, &q, Twofold::from(t as f64));
            for k in 0..3 {
                let (i, j) = ((k + 1) % 3, (k + 2) % 3);
                assert_eq!(both(across[k]), a[i] * b[j] - a[j] * b[i]);
                assert_eq!(both(less[k]), a[k] - b[k]);
                assert_eq!(both(far[k]), a[k] + t * b[k]);
            }
        }
    }
}
