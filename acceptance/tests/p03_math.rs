//! AT-03-03: the deterministic math module against an oracle (gate item G3.1).
//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 3. The oracle is `support/p03_trig.rs` and
//! `support/p03_num.rs`: `f64`, nothing from the engine.
//!
//! Every test below computes all of its expected values and runs its own checks of the
//! oracle **before** it calls the engine for the first time.

#[path = "support/p03.rs"]
mod p03;

use p03::num::{self, Q4, V3};
use p03::rng::{Rng, seeds};
use p03::trig;
use phys_math::{Mat3, Quat, Vec3, det};

// ---- Tolerances (ACCEPTANCE.md AT-03-03), each with its reason -------------------------

/// `sin, cos, sin_cos, tan, asin, acos, atan, atan2, exp, ln`: at most 2 ulp from the true
/// value. Reason (ACCEPTANCE.md): "2 ulp is what a short polynomial in f32 can keep
/// without extended precision".
const DET_ULP: f64 = 2.0;
/// `sqrt`: 0 ulp. Reason: IEEE 754 requires the square root to be correctly rounded.
const SQRT_ULP: f64 = 0.0;
/// Products (quaternion times quaternion, matrix times matrix, matrix times vector, dot,
/// cross): 4 ulp of the largest term of the sum. Reason (ACCEPTANCE.md): "Quaternion
/// products: 4 ulp of the largest term".
const PRODUCT_ULP: f64 = 4.0;
/// A result that is two products in a row (`q v q^-1`; `R(q)` then `R v`; the turn of
/// MATH.md 3.3, a product and a division by a length): 8 ulp of the largest term.
/// [PROPOSED in the Phase 3 plan: ACCEPTANCE.md gives no number for these helpers; this
/// is twice the number it gives for one product.]
const TWO_PRODUCTS_ULP: f64 = 8.0;
/// `Quat::normalized` and `Vec3::length`: 4 ulp of the result. [PROPOSED in the Phase 3
/// plan.] Reason: a sum of squares, one square root and one division, each rounded once,
/// come to at most 4 units of relative rounding, which is 2 to 4 ulp of the result.
const LENGTH_ULP: f64 = 4.0;
/// A body point moves at `w x r`: the speed found from one small turn may differ from
/// `w x r` by `|w| h` of its size. Reason: the turn follows a circle, and over the time
/// `h` the chord differs from the tangent by `|w| h / 2` of the speed; the limit is twice
/// that. A convention error (the body-frame form) is wrong by the whole speed (MATH.md
/// 2.3: "by up to 5.75 times the speed").
const POINT_SPEED_SHARE_PER_WH: f64 = 1.0;
/// And the rounding of two `f32` positions, divided by `h`: 16 ulp of `|r|` over `h`.
const POINT_SPEED_ROUNDING_ULP: f64 = 16.0;
/// The time of the small turn. `|w| h` is at most 0.02.
const POINT_TURN_SECONDS: f32 = 1.0e-3;
/// The share of cases in which the wrong (body-frame) derivative must be rejected. In the
/// other cases the two forms nearly agree: the rotation is small or `w` lies along its
/// axis. Measured by this test on the oracle's own two models, never on the engine.
const WRONG_DERIVATIVE_REJECTED_SHARE: f64 = 0.90;

/// AT-03-03: "1e5 seeded inputs per function over its whole domain".
const INPUTS_PER_FUNCTION: usize = 100_000;
const POINT_CASES: usize = 1_000;

// ---- Inputs ---------------------------------------------------------------------------

/// Any finite `f32`, every exponent as likely as any other (random bits).
fn any_finite(rng: &mut Rng) -> f32 {
    loop {
        let x = f32::from_bits(rng.next_u64() as u32);
        if x.is_finite() {
            return x;
        }
    }
}

const TINY: f32 = f32::MIN_POSITIVE; // the smallest normal number
const SUB_MIN: f32 = 1.0e-45; // the smallest subnormal, 2^-149
const SUB_MAX: f32 = 1.175_494_2e-38; // the largest subnormal

/// Zero with both signs, subnormals, the smallest normal number.
fn tiny_points() -> Vec<f32> {
    vec![0.0, -0.0, SUB_MIN, -SUB_MIN, SUB_MAX, -SUB_MAX, TINY, -TINY]
}

/// Half of the inputs over the whole domain by random bits, half uniform in a range
/// where the function does its ordinary work, plus the special points.
fn inputs(
    rng: &mut Rng,
    special: &[f32],
    lo: f64,
    hi: f64,
    in_domain: impl Fn(f32) -> bool,
) -> Vec<f32> {
    let mut xs: Vec<f32> = special.iter().copied().filter(|x| in_domain(*x)).collect();
    assert_eq!(
        xs.len(),
        special.len(),
        "a special point is outside the domain"
    );
    while xs.len() < special.len() + INPUTS_PER_FUNCTION {
        let x = if xs.len().is_multiple_of(2) {
            any_finite(rng)
        } else {
            rng.range(lo, hi) as f32
        };
        if in_domain(x) {
            xs.push(x);
        }
    }
    xs
}

/// Collects the worst error of one function and fails with the input that caused it.
struct Worst {
    name: &'static str,
    limit: f64,
    worst: f64,
    at: String,
}

impl Worst {
    fn new(name: &'static str, limit: f64) -> Worst {
        Worst {
            name,
            limit,
            worst: 0.0,
            at: String::new(),
        }
    }

    /// `got` against the true value `want`, in ulp; a true zero must come back as a zero
    /// of the same sign.
    fn value(&mut self, input: &dyn std::fmt::Debug, got: f32, want: f64) {
        let mut error = num::ulp_error(got, want);
        if want == 0.0 && (got != 0.0 || got.is_sign_negative() != want.is_sign_negative()) {
            error = f64::INFINITY;
        }
        self.note(input, error, got, want);
    }

    /// `got` against `want` with the error measured in ulp of `scale`.
    fn scaled(&mut self, input: &dyn std::fmt::Debug, got: f32, want: f64, scale: f64) {
        let error = if got.is_finite() {
            (f64::from(got) - want).abs() / num::ulp32(scale)
        } else {
            f64::INFINITY
        };
        self.note(input, error, got, want);
    }

    fn note(&mut self, input: &dyn std::fmt::Debug, error: f64, got: f32, want: f64) {
        if error > self.worst || error.is_nan() {
            self.worst = if error.is_nan() { f64::INFINITY } else { error };
            self.at = format!("input {input:?}: got {got:e}, true value {want:e}");
        }
    }

    fn finish(&self, seed: u64) {
        println!(
            "  {:<24} worst error {:.3} ulp (limit {})",
            self.name, self.worst, self.limit
        );
        assert!(
            self.worst <= self.limit,
            "{}: {:.3} ulp, limit {} ulp, seed {seed:#x}; {}",
            self.name,
            self.worst,
            self.limit,
            self.at
        );
    }
}

/// Checks of the oracle's own argument reduction, before the engine is called.
fn check_trig_oracle(rng: &mut Rng) {
    let mut worst_moderate: f64 = 0.0;
    let mut worst_identity: f64 = 0.0;
    for _ in 0..20_000 {
        // Where every platform library is accurate, the oracle must agree with it. A
        // mistake in the reduction would show as an error of order one.
        let x = rng.log_range(0.5, 1.0e6) as f32 * rng.sign() as f32;
        worst_moderate = worst_moderate
            .max((trig::sin(x) - f64::from(x).sin()).abs())
            .max((trig::cos(x) - f64::from(x).cos()).abs());
        // Where the platform library is not trusted, identities that hold exactly for the
        // true functions: sin^2 + cos^2 = 1, and the double angle (2 y is exact in f32).
        let y = rng.log_range(1.0e6, 1.0e38) as f32;
        let (s, c) = (trig::sin(y), trig::cos(y));
        worst_identity = worst_identity
            .max((s * s + c * c - 1.0).abs())
            .max((trig::sin(2.0 * y) - 2.0 * s * c).abs())
            .max((trig::cos(2.0 * y) - (c * c - s * s)).abs());
        if c.abs() > 1e-3 {
            worst_identity = worst_identity.max((trig::tan(y) - s / c).abs() * c.abs());
        }
    }
    println!(
        "  oracle: differs from the platform's f64 sin and cos by at most {worst_moderate:.1e} for |x| below 1e6"
    );
    println!("  oracle: identities for |x| from 1e6 to 1e38 hold to {worst_identity:.1e}");
    assert!(
        worst_moderate < 1e-9,
        "the oracle's reduction disagrees with the platform for moderate x"
    );
    assert!(
        worst_identity < 1e-13,
        "the oracle's reduction breaks an identity for large x"
    );
}

// Catches: `std` math called directly (its results differ between platforms and are not
// within 2 ulp everywhere), a table or polynomial that is only good near zero, an argument
// reduction that uses a short pi (wrong for large x), and a sin_cos that is not sin and cos.
#[test]
fn at_03_03_sin_cos_tan_within_2_ulp() {
    // The part of every seed that calls the engine runs after every seed's oracle checks.
    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
    for seed in seeds() {
        println!("AT-03-03 sin, cos, sin_cos, tan: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0303_0001);
        check_trig_oracle(&mut rng);
        let half_pi = std::f32::consts::FRAC_PI_2;
        let mut special = tiny_points();
        special.extend([f32::MAX, -f32::MAX, 1.0, -1.0]);
        for k in 1..=64 {
            // Multiples of pi/2: the product rounded to f32, and its two neighbours.
            let x = k as f32 * half_pi;
            special.extend([
                x,
                -x,
                f32::from_bits(x.to_bits() + 1),
                f32::from_bits(x.to_bits() - 1),
            ]);
        }
        for k in [100.0f64, 1.0e3, 1.0e4, 1.0e5, 1.0e6, 1.0e7] {
            special.push((k * std::f64::consts::FRAC_PI_2) as f32);
        }
        let xs = inputs(&mut rng, &special, -30.0, 30.0, |_| true);
        let want: Vec<(f64, f64, f64)> = xs
            .iter()
            .map(|&x| (trig::sin(x), trig::cos(x), trig::tan(x)))
            .collect();

        engine.push(Box::new(move || {
            let (mut sin, mut cos, mut tan) = (
                Worst::new("sin", DET_ULP),
                Worst::new("cos", DET_ULP),
                Worst::new("tan", DET_ULP),
            );
            let (mut pair_sin, mut pair_cos) = (
                Worst::new("sin_cos (sin)", DET_ULP),
                Worst::new("sin_cos (cos)", DET_ULP),
            );
            for (&x, &(s, c, t)) in xs.iter().zip(&want) {
                sin.value(&x, det::sin(x), s);
                cos.value(&x, det::cos(x), c);
                tan.value(&x, det::tan(x), t);
                let (ps, pc) = det::sin_cos(x);
                pair_sin.value(&x, ps, s);
                pair_cos.value(&x, pc, c);
            }
            for w in [sin, cos, tan, pair_sin, pair_cos] {
                w.finish(seed);
            }
        }));
    }
    for part in engine {
        part();
    }
}

// Catches: `std` math called directly, a polynomial that loses accuracy at the ends of
// the domain (asin and acos at 1, exp at its overflow and underflow, ln of subnormals),
// an atan2 with the wrong quadrant or the wrong sign of zero, and a sqrt that is not IEEE.
#[test]
fn at_03_03_inverse_exp_ln_sqrt_within_their_ulp() {
    // The part of every seed that calls the engine runs after every seed's oracle checks.
    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
    for seed in seeds() {
        println!("AT-03-03 asin, acos, atan, atan2, exp, ln, sqrt: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0303_0002);
        let below_one = f32::from_bits(1.0f32.to_bits() - 1);

        let mut unit_special = tiny_points();
        unit_special.extend([1.0, -1.0, 0.5, -0.5, below_one, -below_one]);
        let unit_xs = inputs(&mut rng, &unit_special, -1.0, 1.0, |x| x.abs() <= 1.0);

        let mut atan_special = tiny_points();
        atan_special.extend([1.0, -1.0, f32::MAX, -f32::MAX]);
        let atan_xs = inputs(&mut rng, &atan_special, -100.0, 100.0, |_| true);

        // exp: the last argument that does not overflow is ln(f32::MAX) = 88.7228...; the
        // result is subnormal below -87.3365 and zero below about -103.97.
        let mut exp_special = tiny_points();
        exp_special.extend([
            1.0, -1.0, 88.72283, 88.72284, 88.7229, 89.0, -87.33654, -87.5, -103.0,
        ]);
        exp_special.extend([-103.97, -104.0, -150.0, f32::MAX, -f32::MAX]);
        let exp_xs = inputs(&mut rng, &exp_special, -104.0, 89.0, |_| true);

        let positive_special = [
            SUB_MIN,
            SUB_MAX,
            TINY,
            1.0,
            below_one,
            2.0,
            4.0,
            std::f32::consts::E,
            f32::MAX,
        ];
        let ln_xs = inputs(&mut rng, &positive_special, 0.0, 100.0, |x| x > 0.0);
        let mut sqrt_special = positive_special.to_vec();
        sqrt_special.extend([0.0, -0.0]);
        let sqrt_xs = inputs(&mut rng, &sqrt_special, 0.0, 100.0, |x| x >= 0.0);

        // atan2: both zeros in every combination, the axes, the diagonals, the extremes.
        let mut pairs: Vec<(f32, f32)> = Vec::new();
        let marks = [
            0.0f32,
            -0.0,
            1.0,
            -1.0,
            SUB_MIN,
            -SUB_MIN,
            TINY,
            -TINY,
            f32::MAX,
            -f32::MAX,
        ];
        for y in marks {
            for x in marks {
                pairs.push((y, x));
            }
        }
        while pairs.len() < marks.len() * marks.len() + INPUTS_PER_FUNCTION {
            pairs.push(if pairs.len().is_multiple_of(2) {
                (any_finite(&mut rng), any_finite(&mut rng))
            } else {
                (
                    rng.range(-100.0, 100.0) as f32,
                    rng.range(-100.0, 100.0) as f32,
                )
            });
        }

        let want_asin: Vec<f64> = unit_xs.iter().map(|&x| trig::asin(x)).collect();
        let want_acos: Vec<f64> = unit_xs.iter().map(|&x| trig::acos(x)).collect();
        let want_atan: Vec<f64> = atan_xs.iter().map(|&x| trig::atan(x)).collect();
        let want_exp: Vec<f64> = exp_xs.iter().map(|&x| trig::exp(x)).collect();
        let want_ln: Vec<f64> = ln_xs.iter().map(|&x| trig::ln(x)).collect();
        let want_sqrt: Vec<f64> = sqrt_xs.iter().map(|&x| trig::sqrt(x)).collect();
        let want_atan2: Vec<f64> = pairs.iter().map(|&(y, x)| trig::atan2(y, x)).collect();
        // The oracle's quadrant rules, before the engine is asked (DETERMINISM.md 3).
        assert_eq!(trig::atan2(0.0, -1.0), std::f64::consts::PI);
        assert_eq!(trig::atan2(-0.0, -1.0), -std::f64::consts::PI);

        engine.push(Box::new(move || {
            let mut worst = Worst::new("asin", DET_ULP);
            for (&x, &w) in unit_xs.iter().zip(&want_asin) {
                worst.value(&x, det::asin(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("acos", DET_ULP);
            for (&x, &w) in unit_xs.iter().zip(&want_acos) {
                worst.value(&x, det::acos(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("atan", DET_ULP);
            for (&x, &w) in atan_xs.iter().zip(&want_atan) {
                worst.value(&x, det::atan(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("atan2", DET_ULP);
            for (&(y, x), &w) in pairs.iter().zip(&want_atan2) {
                worst.value(&(y, x), det::atan2(y, x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("exp", DET_ULP);
            for (&x, &w) in exp_xs.iter().zip(&want_exp) {
                worst.value(&x, det::exp(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("ln", DET_ULP);
            for (&x, &w) in ln_xs.iter().zip(&want_ln) {
                worst.value(&x, det::ln(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("sqrt", SQRT_ULP);
            for (&x, &w) in sqrt_xs.iter().zip(&want_sqrt) {
                worst.value(&x, det::sqrt(x), w);
            }
            worst.finish(seed);
        }));
    }
    for part in engine {
        part();
    }
}

// Catches: `f32::min`, `f32::max` or `f32::clamp` used inside (Rust lets them return either
// zero), a rule that prefers the second argument on a tie, and a clamp that is not built
// from the two rules.
#[test]
fn at_03_03_min_max_clamp_follow_the_one_rule() {
    // The part of every seed that calls the engine runs after every seed's oracle checks.
    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
    for seed in seeds() {
        println!("AT-03-03 min, max, clamp: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0303_0003);
        let marks = [
            0.0f32,
            -0.0,
            1.0,
            -1.0,
            SUB_MIN,
            -SUB_MIN,
            TINY,
            -TINY,
            f32::MAX,
            -f32::MAX,
            2.5,
            -2.5,
        ];
        let pick = |rng: &mut Rng, k: usize| {
            if k.is_multiple_of(2) {
                marks[rng.int(0, marks.len() as i64 - 1) as usize]
            } else {
                any_finite(rng)
            }
        };
        let mut triples = Vec::new();
        for a in marks {
            for b in marks {
                triples.push((a, b, a));
            }
        }
        for k in 0..INPUTS_PER_FUNCTION {
            triples.push((
                pick(&mut rng, k),
                pick(&mut rng, k / 2),
                pick(&mut rng, k / 4),
            ));
        }
        // The rule itself (DETERMINISM.md row 9), on the points that make it matter.
        assert!(trig::min(0.0, -0.0).is_sign_positive() && trig::min(-0.0, 0.0).is_sign_negative());
        assert!(trig::max(0.0, -0.0).is_sign_positive() && trig::max(-0.0, 0.0).is_sign_negative());

        engine.push(Box::new(move || {
        for &(a, b, x) in &triples {
            let (got, want) = (det::min(a, b), trig::min(a, b));
            assert_eq!(got.to_bits(), want.to_bits(), "min({a:e}, {b:e}) is {got:e}, the rule gives {want:e}; seed {seed:#x}");
            let (got, want) = (det::max(a, b), trig::max(a, b));
            assert_eq!(got.to_bits(), want.to_bits(), "max({a:e}, {b:e}) is {got:e}, the rule gives {want:e}; seed {seed:#x}");
            // clamp with its bounds in order, and equal bounds of both zero signs.
            let (lo, hi) = (trig::min(a, b), trig::max(b, a));
            let (got, want) = (det::clamp(x, lo, hi), trig::clamp(x, lo, hi));
            assert_eq!(
                got.to_bits(),
                want.to_bits(),
                "clamp({x:e}, {lo:e}, {hi:e}) is {got:e}, the rule gives {want:e}; seed {seed:#x}"
            );
        }
        }));
    }
    for part in engine {
        part();
    }
}

// ---- Quaternion and matrix helpers ------------------------------------------------------

fn quat_of(q: [f32; 4]) -> Quat {
    Quat {
        x: q[0],
        y: q[1],
        z: q[2],
        w: q[3],
    }
}

fn vec_of(v: [f32; 3]) -> Vec3 {
    Vec3 {
        x: v[0],
        y: v[1],
        z: v[2],
    }
}

fn q_parts(q: Quat) -> [f32; 4] {
    [q.x, q.y, q.z, q.w]
}

fn v_parts(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}

/// The largest absolute product among the terms of each component of `a * b`.
fn quat_product_terms(a: Q4, b: Q4) -> [f64; 4] {
    let big = |pairs: [(usize, usize); 4]| {
        pairs
            .iter()
            .map(|&(i, j)| (a[i] * b[j]).abs())
            .fold(0.0, f64::max)
    };
    [
        big([(3, 0), (0, 3), (1, 2), (2, 1)]),
        big([(3, 1), (0, 2), (1, 3), (2, 0)]),
        big([(3, 2), (0, 1), (1, 0), (2, 3)]),
        big([(3, 3), (0, 0), (1, 1), (2, 2)]),
    ]
}

/// The plain `f32` Hamilton product: the reference model. If it could not meet the limit,
/// no honest engine could, and the limit would be wrong.
fn quat_product_f32(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

/// A component with a random sign and a size from 1e-3 to 1e3.
fn wide(rng: &mut Rng) -> f32 {
    (rng.sign() * rng.log_range(1.0e-3, 1.0e3)) as f32
}

fn wide_vec(rng: &mut Rng) -> [f32; 3] {
    [wide(rng), wide(rng), wide(rng)]
}

fn unit_quat(rng: &mut Rng) -> [f32; 4] {
    num::q4_to_f32(rng.quat())
}

/// A rotation matrix of the engine's type from a quaternion, entries rounded to `f32`.
fn mat_of(rows: num::M3) -> Mat3 {
    let col = |j: usize| Vec3 {
        x: rows[0][j] as f32,
        y: rows[1][j] as f32,
        z: rows[2][j] as f32,
    };
    Mat3 {
        cols: [col(0), col(1), col(2)],
    }
}

fn rows_of(m: Mat3) -> num::M3 {
    let c = [v_parts(m.cols[0]), v_parts(m.cols[1]), v_parts(m.cols[2])];
    let row = |i: usize| [f64::from(c[0][i]), f64::from(c[1][i]), f64::from(c[2][i])];
    [row(0), row(1), row(2)]
}

// Catches: a product with a sign or an index wrong (a non-Hamilton product, a transposed
// matrix), `q v q^-1` written as `q^-1 v q`, a rotation that depends on the sign of q, a
// matrix R(q) that is not the rotation of q, and a normalisation that is not one.
#[test]
fn at_03_03_quaternion_and_matrix_helpers() {
    // The part of every seed that calls the engine runs after every seed's oracle checks.
    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
    for seed in seeds() {
        println!("AT-03-03 quaternion and matrix helpers: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0303_0004);

        struct Case {
            a: [f32; 4],
            b: [f32; 4],
            unit: [f32; 4],
            v: [f32; 3],
            u: [f32; 3],
            w: [f32; 3],
            h: f32,
        }
        let mut cases = Vec::with_capacity(INPUTS_PER_FUNCTION);
        for k in 0..INPUTS_PER_FUNCTION {
            let general = |rng: &mut Rng| [wide(rng), wide(rng), wide(rng), wide(rng)];
            let (a, b) = if k.is_multiple_of(2) {
                (unit_quat(&mut rng), unit_quat(&mut rng))
            } else {
                (general(&mut rng), general(&mut rng))
            };
            let spin = rng.log_range(0.1, 50.0);
            cases.push(Case {
                a,
                b,
                unit: unit_quat(&mut rng),
                v: wide_vec(&mut rng),
                u: wide_vec(&mut rng),
                w: num::v3_to_f32(num::scale(rng.unit_vec(), spin)),
                h: rng.range(1.0 / 480.0, 1.0 / 30.0) as f32,
            });
        }

        // The reference models first. A product summed in f64 and rounded once is within
        // half an ulp of the result, so within 2 ulp of the largest term: it must meet the
        // limit. The plain f32 product (one rounding for each operation) is measured for
        // unit quaternions and for the others, and printed.
        let (mut once, mut plain) = (0.0f64, [0.0f64; 2]);
        for (k, c) in cases.iter().enumerate() {
            let want = num::qmul(num::q4_of(c.a), num::q4_of(c.b));
            let terms = quat_product_terms(num::q4_of(c.a), num::q4_of(c.b));
            let got = quat_product_f32(c.a, c.b);
            for i in 0..4 {
                let unit = num::ulp32(terms[i]);
                plain[k % 2] = plain[k % 2].max((f64::from(got[i]) - want[i]).abs() / unit);
                once = once.max((f64::from(want[i] as f32) - want[i]).abs() / unit);
            }
            // The oracle's two forms of a rotation agree with each other.
            let (q, v) = (num::q4_of(c.unit), num::v3_of(c.v));
            let by_product = num::qrot(num::qnormalize(q), v);
            let by_matrix = num::mat_vec(num::qmat(num::qnormalize(q)), v);
            assert!(
                num::norm(num::sub(by_product, by_matrix)) <= 1e-12 * num::norm(v),
                "oracle: q v q^-1 is not R(q) v"
            );
        }
        println!(
            "  quaternion product, worst error in ulp of the largest term (limit {PRODUCT_ULP}): \
             summed in f64 and rounded once {once:.3}; plain f32 {:.3} for unit quaternions, \
             {:.3} for others",
            plain[0], plain[1]
        );
        assert!(
            once <= PRODUCT_ULP,
            "a product rounded once does not meet the limit"
        );

        engine.push(Box::new(move || {
            let mut product = Worst::new("Quat * Quat", PRODUCT_ULP);
            let mut conjugate_exact = true;
            let mut normalized = Worst::new("Quat::normalized", LENGTH_ULP);
            let mut rotate = Worst::new("Quat::rotate", TWO_PRODUCTS_ULP);
            let mut rotate_minus = Worst::new("rotate by -q", TWO_PRODUCTS_ULP);
            let mut by_matrix = Worst::new("to_mat3 then mul_vec3", TWO_PRODUCTS_ULP);
            let mut mat_vec = Worst::new("Mat3::mul_vec3", PRODUCT_ULP);
            let mut mat_mat = Worst::new("Mat3 * Mat3", PRODUCT_ULP);
            let mut transpose_exact = true;
            let mut dot = Worst::new("Vec3::dot", PRODUCT_ULP);
            let mut cross = Worst::new("Vec3::cross", PRODUCT_ULP);
            let mut length = Worst::new("Vec3::length", LENGTH_ULP);
            let mut turned = Worst::new("Quat::turned", TWO_PRODUCTS_ULP);
            for c in &cases {
                let (a, b) = (num::q4_of(c.a), num::q4_of(c.b));
                let got = q_parts(quat_of(c.a) * quat_of(c.b));
                let (want, terms) = (num::qmul(a, b), quat_product_terms(a, b));
                for i in 0..4 {
                    product.scaled(&(c.a, c.b), got[i], want[i], terms[i]);
                }
                let conj = q_parts(quat_of(c.a).conjugate());
                conjugate_exact &= conj == [-c.a[0], -c.a[1], -c.a[2], c.a[3]];
                let got = q_parts(quat_of(c.b).normalized());
                let want = num::qnormalize(b);
                for i in 0..4 {
                    normalized.scaled(&c.b, got[i], want[i], want[i]);
                }

                // Rotations: unit quaternion, R(q) v by the oracle's matrix.
                let (q, v, u) = (
                    num::qnormalize(num::q4_of(c.unit)),
                    num::v3_of(c.v),
                    num::v3_of(c.u),
                );
                let want = num::mat_vec(num::qmat(q), v);
                let scale = num::max_abs(v);
                let got = v_parts(quat_of(c.unit).rotate(vec_of(c.v)));
                let minus = [-c.unit[0], -c.unit[1], -c.unit[2], -c.unit[3]];
                let got_minus = v_parts(quat_of(minus).rotate(vec_of(c.v)));
                let got_matrix = v_parts(quat_of(c.unit).to_mat3().mul_vec3(vec_of(c.v)));
                for i in 0..3 {
                    rotate.scaled(&(c.unit, c.v), got[i], want[i], scale);
                    rotate_minus.scaled(&(minus, c.v), got_minus[i], want[i], scale);
                    by_matrix.scaled(&(c.unit, c.v), got_matrix[i], want[i], scale);
                }

                // Matrices: a rotation matrix rounded to f32, times a vector and times another.
                let (ma, mb) = (mat_of(num::qmat(q)), mat_of(num::qmat(num::qnormalize(a))));
                let (ra, rb) = (rows_of(ma), rows_of(mb));
                let got = v_parts(ma.mul_vec3(vec_of(c.v)));
                for i in 0..3 {
                    let term = (0..3).map(|j| (ra[i][j] * v[j]).abs()).fold(0.0, f64::max);
                    mat_vec.scaled(&(c.unit, c.v), got[i], num::dot(ra[i], v), term);
                }
                let got = rows_of(ma * mb);
                let want = num::mat_mul(ra, rb);
                for i in 0..3 {
                    for j in 0..3 {
                        let term = (0..3)
                            .map(|k| (ra[i][k] * rb[k][j]).abs())
                            .fold(0.0, f64::max);
                        mat_mat.scaled(&(c.unit, c.a), got[i][j] as f32, want[i][j], term);
                    }
                }
                transpose_exact &= rows_of(ma.transpose()) == num::mat_t(ra);

                // Vectors.
                let term = (0..3).map(|i| (v[i] * u[i]).abs()).fold(0.0, f64::max);
                dot.scaled(
                    &(c.v, c.u),
                    vec_of(c.v).dot(vec_of(c.u)),
                    num::dot(v, u),
                    term,
                );
                let got = v_parts(vec_of(c.v).cross(vec_of(c.u)));
                let want = num::cross(v, u);
                for i in 0..3 {
                    let (j, k) = ((i + 1) % 3, (i + 2) % 3);
                    cross.scaled(
                        &(c.v, c.u),
                        got[i],
                        want[i],
                        (v[j] * u[k]).abs().max((v[k] * u[j]).abs()),
                    );
                }
                length.scaled(&c.v, vec_of(c.v).length(), num::norm(v), num::norm(v));

                // The turn of MATH.md 3.3 for three equal moments: (t, 1) * q / sqrt(1 + |t|^2).
                let (w, h) = (num::v3_of(c.w), f64::from(c.h));
                let t = num::scale(w, h / 2.0);
                let want = num::qnormalize(num::qmul([t[0], t[1], t[2], 1.0], num::q4_of(c.unit)));
                let got = q_parts(quat_of(c.unit).turned(vec_of(c.w), c.h));
                for i in 0..4 {
                    turned.scaled(&(c.unit, c.w, c.h), got[i], want[i], 1.0);
                }
            }
            assert!(
                conjugate_exact,
                "Quat::conjugate is not (-x, -y, -z, w) exactly; seed {seed:#x}"
            );
            assert!(
                transpose_exact,
                "Mat3::transpose is not the transpose exactly; seed {seed:#x}"
            );
            for w in [
                product,
                normalized,
                rotate,
                rotate_minus,
                by_matrix,
                mat_vec,
                mat_mat,
                dot,
                cross,
                length,
                turned,
            ] {
                w.finish(seed);
            }
        }));
    }
    for part in engine {
        part();
    }
}

/// The pass rule: the speed of a body point found from one small turn is `w x r`.
fn point_speed_rule(before: V3, after: V3, w: V3, h: f64) -> Result<(), String> {
    let speed = num::scale(num::sub(after, before), 1.0 / h);
    let want = num::cross(w, before);
    let allowed = POINT_SPEED_SHARE_PER_WH * num::norm(w) * h * num::norm(want)
        + POINT_SPEED_ROUNDING_ULP * num::ulp32(num::norm(before)) / h;
    let error = num::norm(num::sub(speed, want));
    if error <= allowed {
        Ok(())
    } else {
        Err(format!(
            "speed {speed:?}, w x r = {want:?}, off by {error:e} (allowed {allowed:e})"
        ))
    }
}

// Catches: body-frame and world-frame conventions mixed up (the angular velocity
// multiplied on the right, MATH.md 2.3), and a turn by half or twice the angle.
// Negative check (N-oracle): the right-multiplied derivative must be rejected.
#[test]
fn at_03_03_body_point_moves_at_w_cross_r() {
    // The part of every seed that calls the engine runs after every seed's oracle checks.
    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
    for seed in seeds() {
        println!("AT-03-03 a body point moves at w x r: seed {seed:#x}");
        let mut rng = Rng::new(seed, 0x0303_0005);
        let h = f64::from(POINT_TURN_SECONDS);
        let mut cases = Vec::new();
        let mut wrong_rejected = 0usize;
        for _ in 0..POINT_CASES {
            let q = unit_quat(&mut rng);
            let w = num::v3_to_f32(num::scale(rng.unit_vec(), rng.range(0.5, 20.0)));
            let p = num::v3_to_f32(num::scale(rng.unit_vec(), rng.range(0.1, 2.0)));
            let (qd, wd, pd) = (num::qnormalize(num::q4_of(q)), num::v3_of(w), num::v3_of(p));
            let before = num::qrot(qd, pd);
            // The reference model: the left-multiplied turn of MATH.md, in f64. Must pass.
            let t = num::scale(wd, h / 2.0);
            let left = num::qnormalize(num::qmul([t[0], t[1], t[2], 1.0], qd));
            if let Err(why) = point_speed_rule(before, num::qrot(left, pd), wd, h) {
                panic!("the reference model fails its own rule, seed {seed:#x}: {why}");
            }
            // The wrong model: q_dot = 1/2 q (w, 0), the body-frame form.
            let d = num::qmul(qd, [wd[0], wd[1], wd[2], 0.0]);
            let right = num::qnormalize([
                qd[0] + 0.5 * h * d[0],
                qd[1] + 0.5 * h * d[1],
                qd[2] + 0.5 * h * d[2],
                qd[3] + 0.5 * h * d[3],
            ]);
            if point_speed_rule(before, num::qrot(right, pd), wd, h).is_err() {
                wrong_rejected += 1;
            }
            cases.push((q, w, p));
        }
        let share = wrong_rejected as f64 / POINT_CASES as f64;
        println!(
            "  N-oracle: the right-multiplied derivative is rejected in {:.1}% of {POINT_CASES} cases",
            100.0 * share
        );
        assert!(
            share >= WRONG_DERIVATIVE_REJECTED_SHARE,
            "the rule does not reject the body-frame derivative"
        );

        engine.push(Box::new(move || {
            for (q, w, p) in cases {
                let before = v_parts(quat_of(q).rotate(vec_of(p)));
                let after = v_parts(
                    quat_of(q)
                        .turned(vec_of(w), POINT_TURN_SECONDS)
                        .rotate(vec_of(p)),
                );
                if let Err(why) =
                    point_speed_rule(num::v3_of(before), num::v3_of(after), num::v3_of(w), h)
                {
                    panic!("q {q:?}, w {w:?}, body point {p:?}, seed {seed:#x}: {why}");
                }
            }
        }));
    }
    for part in engine {
        part();
    }
}
