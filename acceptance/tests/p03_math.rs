//! AT-03-03: the deterministic math module against an oracle (gate item G3.1).
//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 3. The oracle is `support/p03_trig.rs` and
//! `support/p03_num.rs`: `f64`, nothing from the engine.
//!
//! Every test below computes all of its expected values and runs its own checks of the
//! oracle **before** it calls the engine for the first time.
//!
//! **Which value an error is measured from** (review finding m1; `docs/DECISIONS.md`
//! D-034). `ACCEPTANCE.md` says "the correctly rounded value, computed in the support
//! folder with `f64` and rounded to `f32`"; `DETERMINISM.md` 4 says "within 2 ulp of the
//! true value". This file measures both and the larger one counts: the distance from the
//! `f64` value, and the distance from that value rounded to `f32`, each in gaps of `f32` at
//! the rounded value. An engine that passes here meets both documents. For `sqrt` the two
//! are one: the expected value is the rounded root and the limit is 0.
//!
//! **Which inputs** (review finding m2): `support/p03_det_inputs.rs` says what "its whole
//! domain" is for each function. The 2 ulp are measured here at the finite inputs of the
//! domain. A NaN, the infinities, `ln(0)` and the inputs outside the domain (`asin(2)`)
//! are not measured here: their results are prescribed bit for bit (the fixed NaN, or the
//! exact value at an infinity; the user's decisions of 2026-12-10, D-036 and D-037), and
//! AT-03-09 gives them to the engine and compares the bits (`p03_determinism.rs`).
//!
//! The world-level part of AT-03-03's last line ("a rotation about a non-principal axis
//! moves a body point at `w x r`", for a body with unequal moments stepped by the engine)
//! is `at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r` in `p03_motion.rs`.

#[path = "support/p03.rs"]
mod p03;

use p03::det_inputs;
use p03::num::{self, Q4, V3};
use p03::rng::{Rng, seeds};
use p03::trig;
use phys_math::{Mat3, Quat, Vec3, det};

// ---- Tolerances (ACCEPTANCE.md AT-03-03), each with its reason -------------------------

/// `sin, cos, sin_cos, tan, asin, acos, atan, atan2, exp, ln`: at most 2 ulp from the true
/// value and from the true value rounded to `f32` (see the top of this file). Reason
/// (ACCEPTANCE.md): "2 ulp is what a short polynomial in f32 can keep without extended
/// precision".
const DET_ULP: f64 = 2.0;
/// `sqrt`: 0 ulp from the root rounded to `f32`. Reason: IEEE 754 requires the square root
/// to be correctly rounded.
const SQRT_ULP: f64 = 0.0;
/// Products: 4 ulp of the largest term of the sum. Reason (ACCEPTANCE.md): "Quaternion
/// products: 4 ulp of the largest term". ACCEPTANCE.md gives this number for the quaternion
/// product only. [PROPOSED in the Phase 3 plan; review finding m3; D-034:] the same number
/// is used for matrix times matrix, matrix times vector, `dot` and `cross`, which are sums
/// of products of the same kind. The reference model (each sum in `f64`, rounded once) is
/// measured against every one of these limits before the engine is called.
const PRODUCT_ULP: f64 = 4.0;
/// A result that is two products in a row (`q v q^-1`; `R(q)` then `R v`; the turn of
/// MATH.md 3.3, a product and a division by a length): 8 ulp of the largest term.
/// [PROPOSED in the Phase 3 plan: ACCEPTANCE.md gives no number for these helpers; this
/// is twice the number it gives for one product. Kept at 8 by the user's decision of
/// 2026-12-09, D-034.] The reference model is measured against it before the engine is
/// called. Most of the 8 is used up by the unit quaternion itself: its length is 1 only to
/// the last bit of an `f32`, and the model does not normalise it again.
const TWO_PRODUCTS_ULP: f64 = 8.0;
/// `Quat::normalized` and `Vec3::length`: 4 ulp of the result. [PROPOSED in the Phase 3
/// plan.] Reason: a sum of squares, one square root and one division, each rounded once,
/// come to at most 4 units of relative rounding, which is 2 to 4 ulp of the result. The
/// reference model is measured against it before the engine is called.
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
const INPUTS_PER_FUNCTION: usize = det_inputs::INPUTS_PER_FUNCTION;
const POINT_CASES: usize = 1_000;

// ---- The pass rule ---------------------------------------------------------------------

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

    /// `got` against the value `want`, in ulp. The error is the larger of two: from `want`
    /// itself, and from `want` rounded to `f32` (the top of this file says why). A true
    /// zero must come back as a zero of the same sign.
    fn value(&mut self, input: &dyn std::fmt::Debug, got: f32, want: f64) {
        let rounded = f64::from(want as f32);
        let mut error = num::ulp_error(got, want).max(num::ulp_error(got, rounded));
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

    fn passes(&self) -> bool {
        self.worst <= self.limit
    }

    fn finish(&self, seed: u64) {
        println!(
            "  {:<24} worst error {:.3} ulp (limit {})",
            self.name, self.worst, self.limit
        );
        assert!(
            self.passes(),
            "{}: {:.3} ulp, limit {} ulp, seed {seed:#x}; {}",
            self.name,
            self.worst,
            self.limit,
            self.at
        );
    }

    /// The same rule for a reference model. If an honest way to compute the result could
    /// not meet the limit, no engine could, and the limit would be wrong.
    fn finish_model(&self, seed: u64) {
        println!(
            "  model {:<24} worst error {:.3} ulp (limit {})",
            self.name, self.worst, self.limit
        );
        assert!(
            self.passes(),
            "the reference model of {} does not meet the limit: {:.3} ulp, limit {} ulp, seed {seed:#x}; {}",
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

// Catches: a table or polynomial that is only good near zero, an argument reduction that
// uses a short pi (wrong for large x), and a sin_cos that is not sin and cos.
// It does NOT catch `std` math called directly on a platform whose library is good: the
// review ran that fake on Windows and it passed (worst 0.53 ulp). Results that differ
// between platforms are caught by AT-03-09, which hashes the output bits of every function
// over these same inputs for the CI job to compare (`p03_determinism.rs`); the lint list
// (G2.4) stops the call itself.
#[test]
fn at_03_03_sin_cos_tan_within_2_ulp() {
    // The part of every seed that calls the engine runs after every seed's oracle checks.
    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
    for seed in seeds() {
        println!("AT-03-03 sin, cos, sin_cos, tan: seed {seed:#x}");
        check_trig_oracle(&mut Rng::new(seed, 0x0303_0006));
        let xs = det_inputs::trig(seed);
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

// Catches: a polynomial that loses accuracy at the ends of the domain (asin and acos at 1,
// exp at its overflow and underflow, ln of subnormals), an atan2 with the wrong quadrant or
// the wrong sign of zero, and a sqrt that is not IEEE. For `std` math see the note above
// `at_03_03_sin_cos_tan_within_2_ulp`.
// Negative check (N-oracle): the root computed as `x * (1 / sqrt(x))` must be rejected.
#[test]
fn at_03_03_inverse_exp_ln_sqrt_within_their_ulp() {
    // The part of every seed that calls the engine runs after every seed's oracle checks.
    let mut engine: Vec<Box<dyn FnOnce()>> = Vec::new();
    for seed in seeds() {
        println!("AT-03-03 asin, acos, atan, atan2, exp, ln, sqrt: seed {seed:#x}");
        let sets = det_inputs::inverse(seed);

        let want_asin: Vec<f64> = sets.unit.iter().map(|&x| trig::asin(x)).collect();
        let want_acos: Vec<f64> = sets.unit.iter().map(|&x| trig::acos(x)).collect();
        let want_atan: Vec<f64> = sets.atan.iter().map(|&x| trig::atan(x)).collect();
        let want_exp: Vec<f64> = sets.exp.iter().map(|&x| trig::exp(x)).collect();
        let want_ln: Vec<f64> = sets.ln.iter().map(|&x| trig::ln(x)).collect();
        let want_atan2: Vec<f64> = sets.pairs.iter().map(|&(y, x)| trig::atan2(y, x)).collect();
        // The oracle's quadrant rules, before the engine is asked (DETERMINISM.md 3).
        assert_eq!(trig::atan2(0.0, -1.0), std::f64::consts::PI);
        assert_eq!(trig::atan2(-0.0, -1.0), -std::f64::consts::PI);

        // sqrt. The expected value is the root **rounded to f32** (ACCEPTANCE.md: "the
        // correctly rounded value, computed in the support folder with f64 and rounded to
        // f32"), and the limit is 0 ulp. Three things are shown before the engine is asked:
        // the expected values are right (an exact check, no library trusted); the square
        // root the language has, which DETERMINISM.md 4 prescribes, passes the rule; a root
        // that is not correctly rounded fails it.
        let want_sqrt: Vec<f32> = sets.sqrt.iter().map(|&x| trig::sqrt_rounded(x)).collect();
        let mut model = Worst::new("sqrt", SQRT_ULP);
        let mut wrong = Worst::new("sqrt", SQRT_ULP);
        let (mut wrong_inputs, mut wrong_worst) = (0usize, 0.0f64);
        for (&x, &w) in sets.sqrt.iter().zip(&want_sqrt) {
            assert!(
                trig::sqrt_is_nearest(x, w),
                "oracle: {w:e} is not the f32 nearest to the square root of {x:e}"
            );
            model.value(&x, x.sqrt(), f64::from(w));
            let not_rounded = x * (1.0 / x.sqrt());
            wrong.value(&x, not_rounded, f64::from(w));
            if not_rounded.to_bits() != w.to_bits() {
                wrong_inputs += 1;
                if not_rounded.is_finite() {
                    wrong_worst = wrong_worst.max(num::ulp_error(not_rounded, f64::from(w)));
                }
            }
        }
        println!(
            "  oracle: the rounded root is the f32 nearest to the true root for all {} inputs (exact check)",
            want_sqrt.len()
        );
        println!(
            "  model f32::sqrt (the language's): worst error {:.3} ulp (limit {SQRT_ULP})",
            model.worst
        );
        println!(
            "  N-oracle: x * (1 / sqrt(x)) is not the rounded root for {wrong_inputs} of {} inputs, by up to \
             {wrong_worst:.3} ulp; the rule rejects it",
            want_sqrt.len()
        );
        assert!(
            model.passes(),
            "the language's square root fails the sqrt rule, seed {seed:#x}; {}",
            model.at
        );
        assert!(
            !wrong.passes() && wrong_inputs > 0,
            "N-oracle: a root that is not correctly rounded passes the sqrt rule; seed {seed:#x}"
        );

        engine.push(Box::new(move || {
            let mut worst = Worst::new("asin", DET_ULP);
            for (&x, &w) in sets.unit.iter().zip(&want_asin) {
                worst.value(&x, det::asin(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("acos", DET_ULP);
            for (&x, &w) in sets.unit.iter().zip(&want_acos) {
                worst.value(&x, det::acos(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("atan", DET_ULP);
            for (&x, &w) in sets.atan.iter().zip(&want_atan) {
                worst.value(&x, det::atan(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("atan2", DET_ULP);
            for (&(y, x), &w) in sets.pairs.iter().zip(&want_atan2) {
                worst.value(&(y, x), det::atan2(y, x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("exp", DET_ULP);
            for (&x, &w) in sets.exp.iter().zip(&want_exp) {
                worst.value(&x, det::exp(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("ln", DET_ULP);
            for (&x, &w) in sets.ln.iter().zip(&want_ln) {
                worst.value(&x, det::ln(x), w);
            }
            worst.finish(seed);
            let mut worst = Worst::new("sqrt", SQRT_ULP);
            for (&x, &w) in sets.sqrt.iter().zip(&want_sqrt) {
                worst.value(&x, det::sqrt(x), f64::from(w));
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
        let triples = det_inputs::triples(seed);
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

/// The plain `f32` Hamilton product: measured and printed, to show why the products are
/// summed in `f64` (`docs/DECISIONS.md` D-033, point 10).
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

/// A matrix of the engine's type from rows whose entries are `f32` values.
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

/// Every entry rounded to `f32`, as the exact `f64` of that `f32`.
fn round_rows(m: num::M3) -> num::M3 {
    m.map(|row| row.map(|x| f64::from(x as f32)))
}

fn round4(q: Q4) -> [f32; 4] {
    [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32]
}

/// The inputs of one case of the helpers test.
struct HelperCase {
    a: [f32; 4],
    b: [f32; 4],
    unit: [f32; 4],
    v: [f32; 3],
    u: [f32; 3],
    w: [f32; 3],
    h: f32,
}

/// The helpers under test, as the engine has them or as a model has them. `judge` measures
/// through this, so the engine and the reference model meet one and the same rule. Matrices
/// are rows whose entries are `f32` values.
trait Helpers {
    fn product(&self, a: [f32; 4], b: [f32; 4]) -> [f32; 4];
    fn normalized(&self, q: [f32; 4]) -> [f32; 4];
    fn rotate(&self, q: [f32; 4], v: [f32; 3]) -> [f32; 3];
    /// `to_mat3` and then `mul_vec3`.
    fn rotate_by_matrix(&self, q: [f32; 4], v: [f32; 3]) -> [f32; 3];
    fn mat_vec(&self, m: num::M3, v: [f32; 3]) -> [f32; 3];
    fn mat_mat(&self, m: num::M3, n: num::M3) -> num::M3;
    fn dot(&self, a: [f32; 3], b: [f32; 3]) -> f32;
    fn cross(&self, a: [f32; 3], b: [f32; 3]) -> [f32; 3];
    fn length(&self, v: [f32; 3]) -> f32;
    fn turned(&self, q: [f32; 4], w: [f32; 3], h: f32) -> [f32; 4];
}

struct Engine;

impl Helpers for Engine {
    fn product(&self, a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
        q_parts(quat_of(a) * quat_of(b))
    }
    fn normalized(&self, q: [f32; 4]) -> [f32; 4] {
        q_parts(quat_of(q).normalized())
    }
    fn rotate(&self, q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
        v_parts(quat_of(q).rotate(vec_of(v)))
    }
    fn rotate_by_matrix(&self, q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
        v_parts(quat_of(q).to_mat3().mul_vec3(vec_of(v)))
    }
    fn mat_vec(&self, m: num::M3, v: [f32; 3]) -> [f32; 3] {
        v_parts(mat_of(m).mul_vec3(vec_of(v)))
    }
    fn mat_mat(&self, m: num::M3, n: num::M3) -> num::M3 {
        rows_of(mat_of(m) * mat_of(n))
    }
    fn dot(&self, a: [f32; 3], b: [f32; 3]) -> f32 {
        vec_of(a).dot(vec_of(b))
    }
    fn cross(&self, a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        v_parts(vec_of(a).cross(vec_of(b)))
    }
    fn length(&self, v: [f32; 3]) -> f32 {
        vec_of(v).length()
    }
    fn turned(&self, q: [f32; 4], w: [f32; 3], h: f32) -> [f32; 4] {
        q_parts(quat_of(q).turned(vec_of(w), h))
    }
}

/// The reference model (review finding m3): every result is computed in `f64` from the
/// `f32` inputs as they are and rounded to `f32` once (`docs/DECISIONS.md` D-033, point
/// 10). Nothing is normalised that the formula does not normalise: `rotate` is `q v q*`
/// with the quaternion as given, `to_mat3` is the matrix of `MATH.md` 2.2 with its nine
/// entries rounded, and the turn divides by `sqrt(1 + |t|^2)` as `MATH.md` 3.3 writes it.
struct RoundedOnce;

impl Helpers for RoundedOnce {
    fn product(&self, a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
        round4(num::qmul(num::q4_of(a), num::q4_of(b)))
    }
    fn normalized(&self, q: [f32; 4]) -> [f32; 4] {
        round4(num::qnormalize(num::q4_of(q)))
    }
    fn rotate(&self, q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
        num::v3_to_f32(num::qrot(num::q4_of(q), num::v3_of(v)))
    }
    fn rotate_by_matrix(&self, q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
        let m = round_rows(num::qmat(num::q4_of(q)));
        num::v3_to_f32(num::mat_vec(m, num::v3_of(v)))
    }
    fn mat_vec(&self, m: num::M3, v: [f32; 3]) -> [f32; 3] {
        num::v3_to_f32(num::mat_vec(m, num::v3_of(v)))
    }
    fn mat_mat(&self, m: num::M3, n: num::M3) -> num::M3 {
        round_rows(num::mat_mul(m, n))
    }
    fn dot(&self, a: [f32; 3], b: [f32; 3]) -> f32 {
        num::dot(num::v3_of(a), num::v3_of(b)) as f32
    }
    fn cross(&self, a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        num::v3_to_f32(num::cross(num::v3_of(a), num::v3_of(b)))
    }
    fn length(&self, v: [f32; 3]) -> f32 {
        num::norm(num::v3_of(v)) as f32
    }
    fn turned(&self, q: [f32; 4], w: [f32; 3], h: f32) -> [f32; 4] {
        let t = num::scale(num::v3_of(w), f64::from(h) / 2.0);
        let p = num::qmul([t[0], t[1], t[2], 1.0], num::q4_of(q));
        let n = (1.0 + num::dot(t, t)).sqrt();
        round4([p[0] / n, p[1] / n, p[2] / n, p[3] / n])
    }
}

/// The worst error of every helper over the cases, each with its limit. The expected
/// values are the oracle's; nothing here comes from `imp` but the results being judged.
fn judge(cases: &[HelperCase], imp: &dyn Helpers) -> Vec<Worst> {
    let mut product = Worst::new("Quat * Quat", PRODUCT_ULP);
    let mut normalized = Worst::new("Quat::normalized", LENGTH_ULP);
    let mut rotate = Worst::new("Quat::rotate", TWO_PRODUCTS_ULP);
    let mut rotate_minus = Worst::new("rotate by -q", TWO_PRODUCTS_ULP);
    let mut by_matrix = Worst::new("to_mat3 then mul_vec3", TWO_PRODUCTS_ULP);
    let mut mat_vec = Worst::new("Mat3::mul_vec3", PRODUCT_ULP);
    let mut mat_mat = Worst::new("Mat3 * Mat3", PRODUCT_ULP);
    let mut dot = Worst::new("Vec3::dot", PRODUCT_ULP);
    let mut cross = Worst::new("Vec3::cross", PRODUCT_ULP);
    let mut length = Worst::new("Vec3::length", LENGTH_ULP);
    let mut turned = Worst::new("Quat::turned", TWO_PRODUCTS_ULP);
    for c in cases {
        let (a, b) = (num::q4_of(c.a), num::q4_of(c.b));
        let got = imp.product(c.a, c.b);
        let (want, terms) = (num::qmul(a, b), quat_product_terms(a, b));
        for i in 0..4 {
            product.scaled(&(c.a, c.b), got[i], want[i], terms[i]);
        }
        let got = imp.normalized(c.b);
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
        let got = imp.rotate(c.unit, c.v);
        let minus = [-c.unit[0], -c.unit[1], -c.unit[2], -c.unit[3]];
        let got_minus = imp.rotate(minus, c.v);
        let got_matrix = imp.rotate_by_matrix(c.unit, c.v);
        for i in 0..3 {
            rotate.scaled(&(c.unit, c.v), got[i], want[i], scale);
            rotate_minus.scaled(&(minus, c.v), got_minus[i], want[i], scale);
            by_matrix.scaled(&(c.unit, c.v), got_matrix[i], want[i], scale);
        }

        // Matrices: a rotation matrix rounded to f32, times a vector and times another.
        let (ra, rb) = (
            round_rows(num::qmat(q)),
            round_rows(num::qmat(num::qnormalize(a))),
        );
        let got = imp.mat_vec(ra, c.v);
        for i in 0..3 {
            let term = (0..3).map(|j| (ra[i][j] * v[j]).abs()).fold(0.0, f64::max);
            mat_vec.scaled(&(c.unit, c.v), got[i], num::dot(ra[i], v), term);
        }
        let got = imp.mat_mat(ra, rb);
        let want = num::mat_mul(ra, rb);
        for i in 0..3 {
            for j in 0..3 {
                let term = (0..3)
                    .map(|k| (ra[i][k] * rb[k][j]).abs())
                    .fold(0.0, f64::max);
                mat_mat.scaled(&(c.unit, c.a), got[i][j] as f32, want[i][j], term);
            }
        }

        // Vectors.
        let term = (0..3).map(|i| (v[i] * u[i]).abs()).fold(0.0, f64::max);
        dot.scaled(&(c.v, c.u), imp.dot(c.v, c.u), num::dot(v, u), term);
        let got = imp.cross(c.v, c.u);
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
        length.scaled(&c.v, imp.length(c.v), num::norm(v), num::norm(v));

        // The turn of MATH.md 3.3 for three equal moments: (t, 1) * q / sqrt(1 + |t|^2).
        let (w, h) = (num::v3_of(c.w), f64::from(c.h));
        let t = num::scale(w, h / 2.0);
        let want = num::qnormalize(num::qmul([t[0], t[1], t[2], 1.0], num::q4_of(c.unit)));
        let got = imp.turned(c.unit, c.w, c.h);
        for i in 0..4 {
            turned.scaled(&(c.unit, c.w, c.h), got[i], want[i], 1.0);
        }
    }
    vec![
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
    ]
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

        let mut cases = Vec::with_capacity(INPUTS_PER_FUNCTION);
        for k in 0..INPUTS_PER_FUNCTION {
            let general = |rng: &mut Rng| [wide(rng), wide(rng), wide(rng), wide(rng)];
            let (a, b) = if k.is_multiple_of(2) {
                (unit_quat(&mut rng), unit_quat(&mut rng))
            } else {
                (general(&mut rng), general(&mut rng))
            };
            let spin = rng.log_range(0.1, 50.0);
            cases.push(HelperCase {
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
        // Every helper of the reference model against the limit the engine gets (review
        // finding m3): the rule, the cases and the expected values are the engine's.
        for w in judge(&cases, &RoundedOnce) {
            w.finish_model(seed);
        }

        engine.push(Box::new(move || {
            let worsts = judge(&cases, &Engine);
            let (mut conjugate_exact, mut transpose_exact) = (true, true);
            for c in &cases {
                let conj = q_parts(quat_of(c.a).conjugate());
                conjugate_exact &= conj == [-c.a[0], -c.a[1], -c.a[2], c.a[3]];
                let ra = round_rows(num::qmat(num::qnormalize(num::q4_of(c.unit))));
                transpose_exact &= rows_of(mat_of(ra).transpose()) == num::mat_t(ra);
            }
            assert!(
                conjugate_exact,
                "Quat::conjugate is not (-x, -y, -z, w) exactly; seed {seed:#x}"
            );
            assert!(
                transpose_exact,
                "Mat3::transpose is not the transpose exactly; seed {seed:#x}"
            );
            for w in worsts {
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
// This test turns through `Quat::turned`, the path of a body with three equal moments. A
// body with unequal moments, stepped by the engine, is checked by
// `at_03_03_body_point_of_an_unequal_body_moves_at_w_cross_r` in `p03_motion.rs` (review
// finding m4).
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
