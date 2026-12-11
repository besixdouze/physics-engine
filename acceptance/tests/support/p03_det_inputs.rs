//! The seeded input sets of AT-03-03, one for each function of the engine's deterministic
//! math module. Two tests use them: AT-03-03 (`p03_math.rs`) measures accuracy on them, and
//! AT-03-09 (`p03_determinism.rs`) hashes the engine's output bits over them, so that the
//! CI job compares the module between platforms (`docs/DECISIONS.md` D-034; review finding
//! M2 of `docs/phases/phase-03/P03-test-REVIEW.md`).
//!
//! **Every input made here has the same bits on every platform.** That is what makes the
//! output hashes comparable. So this file uses only the generator's integers, `+ - * /` on
//! `f64` (correctly rounded on every target, `docs/spec/DETERMINISM.md` 3), casts and
//! literal constants. It must never use `Rng::log_range` or any library function (`ln`,
//! `exp`, `sin`, `powf`): their last bits differ between platforms.
//!
//! It uses nothing from the engine. For the finite inputs it is a helper and computes no
//! expected value (the oracle of AT-03-03 is `p03_trig.rs`). For the edge inputs (kinds 2
//! and 3 below) it is the oracle: `prescribed` is the rule of D-037, written out.
//!
//! **The domain of a function, and what it returns** (`ACCEPTANCE.md` AT-03-03; review
//! finding m2; the user's decisions of 2026-12-10, `docs/DECISIONS.md` D-036 and D-037).
//! There are three kinds of input:
//! 1. **A finite input at which the function has a real value.** AT-03-03 measures its
//!    2 ulp on these, and on nothing else.
//!    - `sin, cos, sin_cos, tan, atan, exp`: every finite `f32`. `atan2`: every pair of
//!      finite `f32`, both zeros in every combination included.
//!    - `asin, acos`: `|x| <= 1`. `ln`: `x > 0`. `sqrt`: `x >= 0` (`-0.0` included).
//!    - `min, max, clamp`: every finite `f32`; `clamp` with `lo <= hi`.
//! 2. **An infinity, and a zero for `ln`, where IEEE 754 or the mathematical limit gives an
//!    exact result.** These are inside the domain (D-037: "Infinity: NOT outside the
//!    domain. Where IEEE 754 or the mathematical limit gives an exact result, det:: returns
//!    it"). The result is prescribed bit for bit; `limit_value` has the list.
//! 3. **Outside the domain: a NaN in any argument, and an input with no defined result**
//!    (`sin`, `cos` and `tan` of an infinity; `asin(2)`; `ln(-1)`; `sqrt(-1)`; `clamp` with
//!    `lo > hi`). There **every function returns the one NaN with the bits
//!    `OUTSIDE_NAN_BITS`** (D-036: "every det:: function outside its domain returns one
//!    fixed NaN bit pattern; the test checks the bits"; D-037: "Only a NaN input, or an
//!    input with no defined result ..., returns the fixed NaN 0x7FC00000").
//!
//! `edge` below makes inputs of the kinds 2 and 3, `check_edge` compares all 32 bits of
//! every result with the prescribed ones, and the "-edge" hash lines of AT-03-09 hash the
//! raw bits, so a NaN with another sign or payload, or a zero with the other sign, is
//! another line.

use super::num::fnv1a;
use super::rng::Rng;
use super::trig;

/// AT-03-03: "1e5 seeded inputs per function over its whole domain".
pub const INPUTS_PER_FUNCTION: usize = 100_000;
/// Seeded inputs outside the domain, for each function that has an outside.
pub const OUTSIDE_PER_FUNCTION: usize = 1_000;

pub const TINY: f32 = f32::MIN_POSITIVE; // the smallest normal number
pub const SUB_MIN: f32 = 1.0e-45; // the smallest subnormal, 2^-149
pub const SUB_MAX: f32 = 1.175_494_2e-38; // the largest subnormal

/// The bits of the one NaN a function of the module returns outside its domain
/// (`DETERMINISM.md` 4; D-036): sign 0, exponent all ones, the quiet bit, payload 0. It is
/// the NaN that WebAssembly calls canonical, and a quiet NaN is what every target passes
/// through a return unchanged. (The pattern was the plan fix run 3's proposal; the user's
/// order of D-037 names it: "the fixed NaN 0x7FC00000".)
pub const OUTSIDE_NAN_BITS: u32 = 0x7FC0_0000;

/// That NaN. `f32::NAN` is not promised to have any particular bits.
pub fn quiet_nan() -> f32 {
    f32::from_bits(OUTSIDE_NAN_BITS)
}

/// NaNs as arguments: the one the module returns, and four with other bits (the sign set,
/// a payload, a signalling one, every bit set). Whatever NaN goes in, the fixed one comes
/// out: a function that hands its argument back fails on the last four.
pub const NAN_INPUT_BITS: [u32; 5] = [
    OUTSIDE_NAN_BITS,
    0xFFC0_0000,
    0x7FC0_0001,
    0x7F80_0001,
    0xFFFF_FFFF,
];

/// `pi/4`, `pi/2`, `3 pi/4` and `pi`, each rounded to the nearest `f32`: what `atan` and
/// `atan2` return at an infinity (D-037: "correctly rounded"). AT-03-09 proves each of the
/// four from the `f64` constant before it uses them (`check_edge_table` in
/// `p03_determinism.rs`).
pub const QUARTER_PI_BITS: u32 = 0x3F49_0FDB;
pub const HALF_PI_BITS: u32 = 0x3FC9_0FDB;
pub const THREE_QUARTER_PI_BITS: u32 = 0x4016_CBE4;
pub const PI_BITS: u32 = 0x4049_0FDB;

/// Whether the arguments are outside the domain of the function (kind 3 at the top of this
/// file; `DETERMINISM.md` 4; D-037): a NaN in any place, or an input with no defined
/// result. An infinity is outside only where the function has no result for it. `clamp`
/// takes `(x, lo, hi)`.
pub fn outside_domain(name: &str, args: &[f32]) -> bool {
    if args.iter().any(|x| x.is_nan()) {
        return true;
    }
    match name {
        // No limit exists: IEEE 754 calls these invalid operations.
        "sin" | "cos" | "sin_cos" | "tan" => args[0].is_infinite(),
        "asin" | "acos" => args[0].abs() > 1.0,
        // `-0.0 < 0.0` is false: `sqrt(-0.0)` is `-0.0` (kind 1) and `ln(-0.0)` is minus
        // infinity (kind 2). Minus infinity is a negative number and is outside.
        "ln" | "sqrt" => args[0] < 0.0,
        "clamp" => args[1] > args[2],
        // A NaN is all that is outside.
        "atan" | "atan2" | "exp" | "min" | "max" => false,
        other => panic!("not a function of the math module: {other}"),
    }
}

/// `magnitude` with the sign bit of `sign`.
fn with_sign_of(magnitude: f32, sign: f32) -> f32 {
    if sign.is_sign_negative() {
        -magnitude
    } else {
        magnitude
    }
}

/// `atan2(y, x)` with an infinity among its arguments and no NaN, as IEEE 754 gives it
/// (D-037: "atan2 per IEEE"). The list is the one ISO C states for implementations of
/// IEC 60559, which is IEEE 754 (read on cppreference's page of `atan2` in the plan fix
/// run 4; the text of IEEE 754 itself was not opened). Each result has the sign of `y`, a
/// zero's sign included:
/// - `y` infinite, `x` finite: `±pi/2`; `x` plus infinity: `±pi/4`; `x` minus infinity:
///   `±3 pi/4`;
/// - `y` finite, `x` plus infinity: `±0`; `x` minus infinity: `±pi`.
fn atan2_at_infinity(y: f32, x: f32) -> f32 {
    let magnitude = if y.is_infinite() {
        if x == f32::INFINITY {
            f32::from_bits(QUARTER_PI_BITS)
        } else if x == f32::NEG_INFINITY {
            f32::from_bits(THREE_QUARTER_PI_BITS)
        } else {
            f32::from_bits(HALF_PI_BITS)
        }
    } else if x == f32::INFINITY {
        0.0
    } else {
        f32::from_bits(PI_BITS)
    };
    with_sign_of(magnitude, y)
}

/// The exact result for an input of kind 2 (the top of this file; D-037), and `None` for
/// every other input:
/// - `atan(±inf)` is `±pi/2` rounded to `f32`;
/// - `exp(+inf)` is plus infinity and `exp(-inf)` is `+0`;
/// - `ln(+inf)` is plus infinity, and `ln(+0)` and `ln(-0)` are minus infinity;
/// - `sqrt(+inf)` is plus infinity;
/// - `atan2` with an infinity: `atan2_at_infinity`;
/// - `min`, `max` and `clamp` with an infinity: the one rule of `DETERMINISM.md` row 9, as
///   for finite numbers. IEEE 754 orders an infinity like any other number, so the rule's
///   comparison gives what IEEE 754 gives (D-037: "min/max/clamp with infinity per IEEE").
pub fn limit_value(name: &str, args: &[f32]) -> Option<f32> {
    if outside_domain(name, args) {
        return None;
    }
    let infinite = args.iter().any(|x| x.is_infinite());
    let x = args[0];
    match name {
        "atan" if infinite => Some(with_sign_of(f32::from_bits(HALF_PI_BITS), x)),
        "exp" if infinite => Some(if x > 0.0 { f32::INFINITY } else { 0.0 }),
        // Minus infinity is outside the domain of `ln` and of `sqrt`, so `x` is plus infinity.
        "ln" | "sqrt" if infinite => Some(f32::INFINITY),
        "ln" if x == 0.0 => Some(f32::NEG_INFINITY),
        "atan2" if infinite => Some(atan2_at_infinity(args[0], args[1])),
        "min" if infinite => Some(trig::min(args[0], args[1])),
        "max" if infinite => Some(trig::max(args[0], args[1])),
        "clamp" if infinite => Some(trig::clamp(args[0], args[1], args[2])),
        _ => None,
    }
}

/// The bits a function must return for an input of kind 2 or 3: the limit value's, or the
/// fixed NaN's. `None` for an input of kind 1, where AT-03-03's 2 ulp are the rule.
pub fn prescribed(name: &str, args: &[f32]) -> Option<u32> {
    if outside_domain(name, args) {
        Some(OUTSIDE_NAN_BITS)
    } else {
        limit_value(name, args).map(f32::to_bits)
    }
}

/// Any finite `f32`, every exponent as likely as any other (random bits).
pub fn any_finite(rng: &mut Rng) -> f32 {
    loop {
        let x = f32::from_bits(rng.next_u64() as u32);
        if x.is_finite() {
            return x;
        }
    }
}

/// Zero with both signs, subnormals, the smallest normal number.
pub fn tiny_points() -> Vec<f32> {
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

/// The inputs of `sin`, `cos`, `sin_cos` and `tan`.
pub fn trig(seed: u64) -> Vec<f32> {
    let mut rng = Rng::new(seed, 0x0303_0001);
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
    inputs(&mut rng, &special, -30.0, 30.0, |_| true)
}

/// The inputs of the inverse functions, `exp`, `ln` and `sqrt`.
pub struct Inverse {
    /// `asin` and `acos`: `|x| <= 1`.
    pub unit: Vec<f32>,
    pub atan: Vec<f32>,
    pub exp: Vec<f32>,
    /// `x > 0`.
    pub ln: Vec<f32>,
    /// `x >= 0`.
    pub sqrt: Vec<f32>,
    /// `atan2`, as `(y, x)`.
    pub pairs: Vec<(f32, f32)>,
}

pub fn inverse(seed: u64) -> Inverse {
    let mut rng = Rng::new(seed, 0x0303_0002);
    let below_one = f32::from_bits(1.0f32.to_bits() - 1);

    let mut unit_special = tiny_points();
    unit_special.extend([1.0, -1.0, 0.5, -0.5, below_one, -below_one]);
    let unit = inputs(&mut rng, &unit_special, -1.0, 1.0, |x| x.abs() <= 1.0);

    let mut atan_special = tiny_points();
    atan_special.extend([1.0, -1.0, f32::MAX, -f32::MAX]);
    let atan = inputs(&mut rng, &atan_special, -100.0, 100.0, |_| true);

    // exp: the last argument that does not overflow is ln(f32::MAX) = 88.7228...; the
    // result is subnormal below -87.3365 and zero below about -103.97.
    let mut exp_special = tiny_points();
    exp_special.extend([
        1.0, -1.0, 88.72283, 88.72284, 88.7229, 89.0, -87.33654, -87.5, -103.0,
    ]);
    exp_special.extend([-103.97, -104.0, -150.0, f32::MAX, -f32::MAX]);
    let exp = inputs(&mut rng, &exp_special, -104.0, 89.0, |_| true);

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
    let ln = inputs(&mut rng, &positive_special, 0.0, 100.0, |x| x > 0.0);
    let mut sqrt_special = positive_special.to_vec();
    sqrt_special.extend([0.0, -0.0]);
    let sqrt = inputs(&mut rng, &sqrt_special, 0.0, 100.0, |x| x >= 0.0);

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
    Inverse {
        unit,
        atan,
        exp,
        ln,
        sqrt,
        pairs,
    }
}

/// The marks of `min`, `max` and `clamp`: the points where the one rule matters.
const ORDER_MARKS: [f32; 12] = [
    0.0,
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

/// The inputs of `min` and `max` (the first two numbers) and of `clamp` (the third is
/// clamped between the first two, put in order by the caller).
pub fn triples(seed: u64) -> Vec<(f32, f32, f32)> {
    let mut rng = Rng::new(seed, 0x0303_0003);
    let marks = ORDER_MARKS;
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
    triples
}

/// The edge inputs: those of the kinds 2 and 3 at the top of this file. AT-03-03 does not
/// measure them; AT-03-09 requires the prescribed bits for every one of them: an exact
/// limit value, or the one fixed NaN.
pub struct Edge {
    /// For every function of one argument: the NaNs of `NAN_INPUT_BITS` and both infinities.
    pub non_finite: Vec<f32>,
    /// `asin` and `acos`: finite `|x| > 1`.
    pub beyond_unit: Vec<f32>,
    /// `ln`: both zeros (minus infinity) and negative numbers (the NaN).
    pub not_positive: Vec<f32>,
    /// `sqrt`: negative numbers (`-0.0` is an input of kind 1).
    pub negative: Vec<f32>,
    /// `atan2`, as `(y, x)`, and `min` and `max`: at least one argument is not finite.
    pub pairs: Vec<(f32, f32)>,
    /// `clamp(third, first, second)` as given: at least one number is not finite, or the
    /// bounds are in the wrong order.
    pub triples: Vec<(f32, f32, f32)>,
}

pub fn edge(seed: u64) -> Edge {
    let mut rng = Rng::new(seed, 0x0303_0007);
    let mut non_finite: Vec<f32> = NAN_INPUT_BITS.into_iter().map(f32::from_bits).collect();
    non_finite.extend([f32::INFINITY, f32::NEG_INFINITY]);
    let above_one = f32::from_bits(1.0f32.to_bits() + 1);

    let mut beyond_unit = vec![above_one, -above_one, 2.0, -2.0, f32::MAX, -f32::MAX];
    let mut negative = vec![-SUB_MIN, -SUB_MAX, -TINY, -1.0, -2.0, -f32::MAX];
    while beyond_unit.len() < 6 + OUTSIDE_PER_FUNCTION {
        let x = any_finite(&mut rng);
        if x.abs() > 1.0 {
            beyond_unit.push(x);
        }
    }
    while negative.len() < 6 + OUTSIDE_PER_FUNCTION {
        let x = any_finite(&mut rng);
        if x < 0.0 {
            negative.push(x);
        }
    }
    let mut not_positive = vec![0.0, -0.0];
    not_positive.extend(&negative);

    // atan2 and the order functions: every mark against every non-finite value, both ways
    // round, and the non-finite values against each other.
    let marks = [0.0f32, -0.0, 1.0, -1.0, SUB_MIN, -TINY, f32::MAX, -f32::MAX];
    let mut pairs = Vec::new();
    for &bad in &non_finite {
        for mark in marks {
            pairs.push((bad, mark));
            pairs.push((mark, bad));
        }
        for &other in &non_finite {
            pairs.push((bad, other));
        }
    }
    // clamp: each of those pairs as the two bounds, in the order given, so that a bound is
    // a NaN, an infinity on the right side (no bound), or an infinity on the wrong side.
    let mut triples = Vec::new();
    for &(a, b) in &pairs {
        for x in [
            0.0f32,
            -0.0,
            1.0,
            quiet_nan(),
            f32::INFINITY,
            f32::NEG_INFINITY,
        ] {
            triples.push((a, b, x));
        }
    }
    // clamp with finite bounds in the right order and a value that is not finite.
    for (lo, hi) in [
        (-1.0f32, 1.0f32),
        (0.0, 0.0),
        (-0.0, 0.0),
        (-f32::MAX, f32::MAX),
    ] {
        for &x in &non_finite {
            triples.push((lo, hi, x));
        }
    }
    // Seeded, for the limit values (D-037): one infinity and one finite number of any size,
    // the infinity in each place and with each sign.
    for k in 0..OUTSIDE_PER_FUNCTION {
        let infinity = if k.is_multiple_of(2) {
            f32::INFINITY
        } else {
            f32::NEG_INFINITY
        };
        let x = any_finite(&mut rng);
        pairs.push(if (k / 2).is_multiple_of(2) {
            (infinity, x)
        } else {
            (x, infinity)
        });
    }
    // Seeded: clamp with its bounds in the right order and an infinity among the three
    // numbers: no lower bound, no upper bound, neither, or an infinite value.
    for k in 0..OUTSIDE_PER_FUNCTION {
        let (a, b) = (any_finite(&mut rng), any_finite(&mut rng));
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        let x = any_finite(&mut rng);
        triples.push(match k % 5 {
            0 => (f32::NEG_INFINITY, hi, x),
            1 => (lo, f32::INFINITY, x),
            2 => (f32::NEG_INFINITY, f32::INFINITY, x),
            3 => (lo, hi, f32::INFINITY),
            _ => (lo, hi, f32::NEG_INFINITY),
        });
    }
    // clamp with its bounds in the wrong order, finite numbers only.
    for k in 0..OUTSIDE_PER_FUNCTION {
        let (a, b) = (any_finite(&mut rng), any_finite(&mut rng));
        if a == b {
            continue;
        }
        let (hi, lo) = if a > b { (a, b) } else { (b, a) };
        let x = if k.is_multiple_of(2) {
            any_finite(&mut rng)
        } else {
            ORDER_MARKS[rng.int(0, ORDER_MARKS.len() as i64 - 1) as usize]
        };
        triples.push((hi, lo, x));
    }
    Edge {
        non_finite,
        beyond_unit,
        not_positive,
        negative,
        pairs,
        triples,
    }
}

// ---------------------------------------------------------------- the hash lines of AT-03-09

/// The fourteen functions of a deterministic math module: the engine's, or a model's.
#[derive(Clone, Copy)]
pub struct DetFns {
    pub sin: fn(f32) -> f32,
    pub cos: fn(f32) -> f32,
    pub sin_cos: fn(f32) -> (f32, f32),
    pub tan: fn(f32) -> f32,
    pub asin: fn(f32) -> f32,
    pub acos: fn(f32) -> f32,
    pub atan: fn(f32) -> f32,
    pub atan2: fn(f32, f32) -> f32,
    pub exp: fn(f32) -> f32,
    pub ln: fn(f32) -> f32,
    pub sqrt: fn(f32) -> f32,
    pub min: fn(f32, f32) -> f32,
    pub max: fn(f32, f32) -> f32,
    pub clamp: fn(f32, f32, f32) -> f32,
}

/// Fourteen functions, each on the inputs of AT-03-03 and on the edge inputs.
pub const DET_LINES_PER_SEED: usize = 28;

/// The fourteen names, in the order of the hash lines.
pub const DET_NAMES: [&str; 14] = [
    "sin", "cos", "sin_cos", "tan", "asin", "acos", "atan", "atan2", "exp", "ln", "sqrt", "min",
    "max", "clamp",
];

/// The bits of a result as they are hashed: all 32 of them, a NaN's sign and payload
/// included. Until the plan fix run 3 every NaN was hashed as one value; since the user's
/// decision of 2026-12-10 (D-036) a function has one NaN to return, and another one is
/// another result.
fn result_bits(x: f32) -> [u8; 4] {
    x.to_bits().to_le_bytes()
}

type OneFn = fn(f32) -> f32;
type TwoFn = fn(f32, f32) -> f32;

/// One result of a function for an edge input. `clamp` has `(x, lo, hi)`.
pub struct EdgeResult {
    pub name: &'static str,
    pub args: Vec<f32>,
    pub got: f32,
    /// The bits the result must have (`prescribed`).
    pub want: u32,
}

/// Every function on every input of `edge(seed)`, function by function in the order of
/// `DET_NAMES`; `sin_cos` gives two results for each input, the sine first.
pub fn edge_results(seed: u64, f: &DetFns) -> Vec<EdgeResult> {
    let out = edge(seed);
    let with = |more: &[f32]| -> Vec<f32> { out.non_finite.iter().chain(more).copied().collect() };
    let (beyond_unit, not_positive, negative) = (
        with(&out.beyond_unit),
        with(&out.not_positive),
        with(&out.negative),
    );
    let mut all = Vec::new();
    let mut put = |name: &'static str, args: &[f32], got: f32| {
        let Some(want) = prescribed(name, args) else {
            panic!("an input of the edge set is a finite input of the domain of {name}: {args:?}");
        };
        all.push(EdgeResult {
            name,
            args: args.to_vec(),
            got,
            want,
        });
    };
    let ones: [(&'static str, &[f32], OneFn); 9] = [
        ("sin", &out.non_finite, f.sin),
        ("cos", &out.non_finite, f.cos),
        ("tan", &out.non_finite, f.tan),
        ("asin", &beyond_unit, f.asin),
        ("acos", &beyond_unit, f.acos),
        ("atan", &out.non_finite, f.atan),
        ("exp", &out.non_finite, f.exp),
        ("ln", &not_positive, f.ln),
        ("sqrt", &negative, f.sqrt),
    ];
    let twos: [(&'static str, TwoFn); 3] = [("atan2", f.atan2), ("min", f.min), ("max", f.max)];
    for name in DET_NAMES {
        if let Some((_, xs, g)) = ones.iter().find(|(n, _, _)| *n == name) {
            for &x in xs.iter() {
                put(name, &[x], g(x));
            }
        } else if let Some((_, g)) = twos.iter().find(|(n, _)| *n == name) {
            for &(a, b) in &out.pairs {
                put(name, &[a, b], g(a, b));
            }
        } else if name == "sin_cos" {
            for &x in &out.non_finite {
                let (s, c) = (f.sin_cos)(x);
                put(name, &[x], s);
                put(name, &[x], c);
            }
        } else {
            for &(lo, hi, x) in &out.triples {
                put(name, &[x, lo, hi], (f.clamp)(x, lo, hi));
            }
        }
    }
    all
}

/// How many results `check_edge` compared, by what was prescribed for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgeCount {
    /// Results outside a domain: the fixed NaN.
    pub nan: usize,
    /// Results at an infinity, or of `ln` at a zero: an exact limit value.
    pub exact: usize,
}

/// The rules of D-036 and D-037 on the inputs of `edge(seed)`: every result has the bits
/// that `prescribed` gives, all 32 of them. Returns how many results were compared, or
/// the first that has other bits. The message begins with the function's name and its
/// arguments, as in `atan2[inf, 1.0]`.
pub fn check_edge(seed: u64, f: &DetFns) -> Result<EdgeCount, String> {
    let results = edge_results(seed, f);
    let mut count = EdgeCount { nan: 0, exact: 0 };
    for r in &results {
        if r.got.to_bits() != r.want {
            let bits: Vec<String> = r
                .args
                .iter()
                .map(|x| format!("{:#010x}", x.to_bits()))
                .collect();
            let rule = if r.want == OUTSIDE_NAN_BITS {
                format!(
                    "outside its domain a function returns the NaN with the bits {OUTSIDE_NAN_BITS:#010x}"
                )
            } else {
                format!(
                    "here IEEE 754 or the limit gives an exact result, {:?} with the bits {:#010x}, and the \
                     function returns it",
                    f32::from_bits(r.want),
                    r.want
                )
            };
            return Err(format!(
                "{}{:?} (argument bits {}) returned {:?} with the bits {:#010x}; {rule}",
                r.name,
                r.args,
                bits.join(", "),
                r.got,
                r.got.to_bits()
            ));
        }
        if r.want == OUTSIDE_NAN_BITS {
            count.nan += 1;
        } else {
            count.exact += 1;
        }
    }
    Ok(count)
}

/// One line for each function over the inputs of AT-03-03 (the finite inputs of its
/// domain), and one for each function over the edge inputs. The hash is the FNV-1a of the
/// result bits, little-endian, in input order. Every line has " hash=" in it: that is the
/// form the CI job `p03-hashes` reads (`docs/phases/phase-03/P03-ci.patch`).
///
/// The bounds of `clamp` inside the domain are put in order by the test's own `min` and
/// `max`, which are comparisons and nothing else, so the inputs stay the same everywhere.
pub fn det_lines(seed: u64, f: &DetFns) -> Vec<String> {
    let one = |xs: &[f32], g: fn(f32) -> f32| -> Vec<u8> {
        xs.iter().flat_map(|&x| result_bits(g(x))).collect()
    };
    let both = |xs: &[f32]| -> Vec<u8> {
        xs.iter()
            .flat_map(|&x| {
                let (s, c) = (f.sin_cos)(x);
                [result_bits(s), result_bits(c)].concat()
            })
            .collect()
    };
    let two = |pairs: &[(f32, f32)], g: fn(f32, f32) -> f32| -> Vec<u8> {
        pairs
            .iter()
            .flat_map(|&(a, b)| result_bits(g(a, b)))
            .collect()
    };
    let mut lines = Vec::new();
    let mut push = |kind: &str, name: &str, inputs: usize, bytes: Vec<u8>| {
        lines.push(format!(
            "at-03-03-det{kind} seed={seed:#018x} fn={name} inputs={inputs} hash={:016x}",
            fnv1a(&bytes)
        ));
    };

    // Inside the domain: exactly the inputs AT-03-03 measures.
    let xs = trig(seed);
    push("", "sin", xs.len(), one(&xs, f.sin));
    push("", "cos", xs.len(), one(&xs, f.cos));
    push("", "sin_cos", xs.len(), both(&xs));
    push("", "tan", xs.len(), one(&xs, f.tan));
    let sets = inverse(seed);
    push("", "asin", sets.unit.len(), one(&sets.unit, f.asin));
    push("", "acos", sets.unit.len(), one(&sets.unit, f.acos));
    push("", "atan", sets.atan.len(), one(&sets.atan, f.atan));
    push("", "atan2", sets.pairs.len(), two(&sets.pairs, f.atan2));
    push("", "exp", sets.exp.len(), one(&sets.exp, f.exp));
    push("", "ln", sets.ln.len(), one(&sets.ln, f.ln));
    push("", "sqrt", sets.sqrt.len(), one(&sets.sqrt, f.sqrt));
    let ordered = triples(seed);
    let firsts: Vec<(f32, f32)> = ordered.iter().map(|&(a, b, _)| (a, b)).collect();
    push("", "min", firsts.len(), two(&firsts, f.min));
    push("", "max", firsts.len(), two(&firsts, f.max));
    let clamped: Vec<u8> = ordered
        .iter()
        .flat_map(|&(a, b, x)| {
            result_bits((f.clamp)(x, super::trig::min(a, b), super::trig::max(b, a)))
        })
        .collect();
    push("", "clamp", ordered.len(), clamped);

    // The edge inputs: the raw bits of every result, a NaN's and a zero's sign included.
    // `check_edge` says what they must be; these lines let the CI job compare them between
    // platforms.
    let results = edge_results(seed, f);
    for name in DET_NAMES {
        let bytes: Vec<u8> = results
            .iter()
            .filter(|r| r.name == name)
            .flat_map(|r| result_bits(r.got))
            .collect();
        let per_input = if name == "sin_cos" { 8 } else { 4 };
        push("-edge", name, bytes.len() / per_input, bytes);
    }
    lines
}
