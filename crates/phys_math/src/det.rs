//! The deterministic math module (`docs/spec/DETERMINISM.md` 4, rule 1 and rule 9).
//!
//! **Phase 3 plan run: signatures only.** Every function body is `unimplemented!()`.
//!
//! What the build run has to deliver: each function within 2 ulp of the true value, and
//! within 2 ulp of the true value rounded to `f32`, over its whole domain (AT-03-03;
//! `DETERMINISM.md` 4 says which inputs are the domain), written with `+ - * /` only, in
//! one fixed order of operations, so that the bits are the same on every platform
//! (AT-03-09 hashes the results of every function here and CI compares the hashes).
//! `sqrt` is the language's, which is correctly rounded. `min`, `max` and `clamp` follow
//! the one rule of `DETERMINISM.md` row 9. No function here may call a `std` math method:
//! the gate's lint list refuses them in this crate.
//!
//! Outside its domain (a NaN, an infinity, `asin(2)`, `ln(0)`, `sqrt(-1)`, `clamp` with
//! `lo > hi`) every function returns one fixed NaN, the `f32` with the bits `0x7FC0_0000`,
//! and does not panic (the user's decision of 2026-12-10, `docs/DECISIONS.md` D-036;
//! AT-03-09 compares the bits). That holds for every function here, `min`, `max`, `clamp`
//! and `sqrt` included, and for an infinity where the mathematical limit exists: `exp` of
//! minus infinity and `min(1.0, f32::INFINITY)` are that NaN. `DETERMINISM.md` 4 says
//! which inputs are the domain.

/// The sine of `x` (radians).
pub fn sin(_x: f32) -> f32 {
    unimplemented!()
}

/// The cosine of `x` (radians).
pub fn cos(_x: f32) -> f32 {
    unimplemented!()
}

/// `(sin(x), cos(x))`, the same bits as the two functions give.
pub fn sin_cos(_x: f32) -> (f32, f32) {
    unimplemented!()
}

/// The tangent of `x` (radians).
pub fn tan(_x: f32) -> f32 {
    unimplemented!()
}

/// The arc sine of `x` in `[-1, 1]`, in `[-pi/2, pi/2]`.
pub fn asin(_x: f32) -> f32 {
    unimplemented!()
}

/// The arc cosine of `x` in `[-1, 1]`, in `[0, pi]`.
pub fn acos(_x: f32) -> f32 {
    unimplemented!()
}

/// The arc tangent of `x`, in `[-pi/2, pi/2]`.
pub fn atan(_x: f32) -> f32 {
    unimplemented!()
}

/// The angle of the point `(x, y)`, in `[-pi, pi]`, with the IEEE rules for zeros:
/// `atan2(+0, -1)` is `+pi` and `atan2(-0, -1)` is `-pi` (`DETERMINISM.md` 3).
pub fn atan2(_y: f32, _x: f32) -> f32 {
    unimplemented!()
}

/// `e^x` for a finite `x`. Overflows to infinity and underflows to zero as the rounded
/// true value does.
pub fn exp(_x: f32) -> f32 {
    unimplemented!()
}

/// The natural logarithm of `x > 0`.
pub fn ln(_x: f32) -> f32 {
    unimplemented!()
}

/// The square root of `x >= 0`, correctly rounded (IEEE).
pub fn sqrt(_x: f32) -> f32 {
    unimplemented!()
}

/// `b` if `b < a`, else `a` (`DETERMINISM.md` row 9). So `min(+0, -0)` is `+0` and
/// `min(-0, +0)` is `-0`: the first argument wins a tie. Both arguments finite; else the
/// fixed NaN of this module (D-036).
pub fn min(_a: f32, _b: f32) -> f32 {
    unimplemented!()
}

/// `b` if `b > a`, else `a` (`DETERMINISM.md` row 9). The first argument wins a tie. Both
/// arguments finite; else the fixed NaN of this module (D-036).
pub fn max(_a: f32, _b: f32) -> f32 {
    unimplemented!()
}

/// `min(max(x, lo), hi)` with the two functions above (`DETERMINISM.md` row 9), for finite
/// arguments with `lo <= hi`; else the fixed NaN of this module (D-036).
pub fn clamp(_x: f32, _lo: f32, _hi: f32) -> f32 {
    unimplemented!()
}
