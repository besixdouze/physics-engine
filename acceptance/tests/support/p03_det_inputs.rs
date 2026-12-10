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
//! This is a helper, not an oracle: it computes no expected value and uses nothing from the
//! engine.
//!
//! **What "its whole domain" means here** (`ACCEPTANCE.md` AT-03-03; review finding m2):
//! every finite `f32` at which the function has a real value.
//! - `sin, cos, sin_cos, tan, atan, exp`: every finite `f32`. `atan2`: every pair of finite
//!   `f32`, both zeros in every combination included.
//! - `asin, acos`: `|x| <= 1`. `ln`: `x > 0`. `sqrt`: `x >= 0` (`-0.0` included).
//! - `min, max, clamp`: every finite `f32`; `clamp` with `lo <= hi`.
//!
//! AT-03-03 measures accuracy on that domain. Outside it (a NaN, an infinity, `asin(2)`,
//! `ln(0)`, `ln(-1)`, `sqrt(-1)`, `clamp` with `lo > hi`) **every function returns the one
//! NaN with the bits `OUTSIDE_NAN_BITS`** (the user's decision of 2026-12-10,
//! `docs/DECISIONS.md` D-036: "every det:: function outside its domain returns one fixed
//! NaN bit pattern; the test checks the bits"). `outside` below makes such inputs,
//! `check_outside` compares the bits of every result with that pattern, and the
//! "-outside" hash lines of AT-03-09 hash the raw bits, so a NaN with another sign or
//! payload is another line.

use super::num::fnv1a;
use super::rng::Rng;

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
/// through a return unchanged. [The pattern is PROPOSED in the plan fix run 3; the user
/// decided that there is one.]
pub const OUTSIDE_NAN_BITS: u32 = 0x7FC0_0000;

/// That NaN. `f32::NAN` is not promised to have any particular bits.
pub fn quiet_nan() -> f32 {
    f32::from_bits(OUTSIDE_NAN_BITS)
}

/// Whether the arguments are outside the domain of the function (`DETERMINISM.md` 4; the
/// top of this file). `clamp` takes `(x, lo, hi)`.
pub fn outside_domain(name: &str, args: &[f32]) -> bool {
    let finite = args.iter().all(|x| x.is_finite());
    match name {
        "asin" | "acos" => !(finite && args[0].abs() <= 1.0),
        "ln" => !(finite && args[0] > 0.0),
        "sqrt" => !(finite && args[0] >= 0.0),
        "clamp" => !(finite && args[1] <= args[2]),
        _ => !finite,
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

/// Inputs outside the domain (see the top of this file): AT-03-03 claims no accuracy for
/// them, and AT-03-09 requires the one fixed NaN for every one of them.
pub struct Outside {
    /// For every function of one argument: a NaN and both infinities.
    pub non_finite: Vec<f32>,
    /// `asin` and `acos`: finite `|x| > 1`.
    pub beyond_unit: Vec<f32>,
    /// `ln`: both zeros and negative numbers.
    pub not_positive: Vec<f32>,
    /// `sqrt`: negative numbers (`-0.0` is inside the domain).
    pub negative: Vec<f32>,
    /// `atan2`, as `(y, x)`, and `min` and `max`: at least one argument is not finite.
    pub pairs: Vec<(f32, f32)>,
    /// `clamp(third, first, second)` as given: at least one number is not finite, or the
    /// bounds are in the wrong order.
    pub triples: Vec<(f32, f32, f32)>,
}

pub fn outside(seed: u64) -> Outside {
    let mut rng = Rng::new(seed, 0x0303_0007);
    let non_finite = vec![quiet_nan(), f32::INFINITY, f32::NEG_INFINITY];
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
    Outside {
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

/// Fourteen functions, inside and outside their domains.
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

/// One result of a function for an input outside its domain. `clamp` has `(x, lo, hi)`.
pub struct OutsideResult {
    pub name: &'static str,
    pub args: Vec<f32>,
    pub got: f32,
}

/// Every function on every input of `outside(seed)`, function by function in the order of
/// `DET_NAMES`; `sin_cos` gives two results for each input, the sine first.
pub fn outside_results(seed: u64, f: &DetFns) -> Vec<OutsideResult> {
    let out = outside(seed);
    let with = |more: &[f32]| -> Vec<f32> { out.non_finite.iter().chain(more).copied().collect() };
    let (beyond_unit, not_positive, negative) = (
        with(&out.beyond_unit),
        with(&out.not_positive),
        with(&out.negative),
    );
    let mut all = Vec::new();
    let mut put = |name: &'static str, args: &[f32], got: f32| {
        assert!(
            outside_domain(name, args),
            "an input of the outside set is inside the domain of {name}: {args:?}"
        );
        all.push(OutsideResult {
            name,
            args: args.to_vec(),
            got,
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

/// The rule of D-036 on the inputs of `outside(seed)`: every result has the bits
/// `OUTSIDE_NAN_BITS`. Returns how many results were looked at, or the first that is
/// another value.
pub fn check_outside(seed: u64, f: &DetFns) -> Result<usize, String> {
    let results = outside_results(seed, f);
    for r in &results {
        if r.got.to_bits() != OUTSIDE_NAN_BITS {
            let bits: Vec<String> = r
                .args
                .iter()
                .map(|x| format!("{:#010x}", x.to_bits()))
                .collect();
            return Err(format!(
                "{}{:?} (argument bits {}) returned {:?} with the bits {:#010x}; outside its domain a function \
                 returns the NaN with the bits {OUTSIDE_NAN_BITS:#010x}",
                r.name,
                r.args,
                bits.join(", "),
                r.got,
                r.got.to_bits()
            ));
        }
    }
    Ok(results.len())
}

/// One line for each function over the inputs of AT-03-03 (its whole domain), and one for
/// each function over inputs outside the domain. The hash is the FNV-1a of the result bits,
/// little-endian, in input order. Every line has " hash=" in it: that is the form the CI
/// job `p03-hashes` reads (`docs/phases/phase-03/P03-ci.patch`).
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

    // Outside the domain: the raw bits of every result, a NaN's included. `check_outside`
    // says what they must be; these lines let the CI job compare them between platforms.
    let results = outside_results(seed, f);
    for name in DET_NAMES {
        let bytes: Vec<u8> = results
            .iter()
            .filter(|r| r.name == name)
            .flat_map(|r| result_bits(r.got))
            .collect();
        let per_input = if name == "sin_cos" { 8 } else { 4 };
        push("-outside", name, bytes.len() / per_input, bytes);
    }
    lines
}
