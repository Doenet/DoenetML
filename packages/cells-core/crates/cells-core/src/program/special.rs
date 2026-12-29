//! The engine's functions of numbers that numeric math text calls (`erf`,
//! `nCr`, `n!`, CORE-REQUESTS row 195), evaluated by the engine's own
//! numerics, so a `<number>` gives what a `<math>`'s number gives. A value
//! off the real line is NaN, as a `<number>` has no complex value.

use math_expressions::special_functions::{FnDef, misc, powers, trig_inverse};
use num_complex::Complex64;

/// `def`'s one-argument value at real `a`.
fn one(def: &FnDef, a: f64) -> f64 {
    def.eval1
        .and_then(|f| f(Complex64::new(a, 0.0)))
        .map_or(f64::NAN, real)
}

/// `def`'s two-argument value at real `a` and `b`.
fn two(def: &FnDef, a: f64, b: f64) -> f64 {
    def.eval2
        .and_then(|f| f(Complex64::new(a, 0.0), Complex64::new(b, 0.0)))
        .map_or(f64::NAN, real)
}

/// The real number `z` is, or NaN, within the engine's tolerance.
fn real(z: Complex64) -> f64 {
    if z.im.abs() <= 1e-12 * z.re.abs().max(1.0) {
        z.re
    } else {
        f64::NAN
    }
}

/// The error function.
pub(crate) fn erf(a: f64) -> f64 {
    one(&misc::ERF, a)
}

/// `a!`, `Γ(a + 1)`: of a whole number whose factorial a number holds, the
/// product itself, which the engine's `Γ` gives to 13 digits or not at all.
pub(crate) fn factorial(a: f64) -> f64 {
    if (0.0..=170.0).contains(&a) && a.fract() == 0.0 {
        return (2..=a as u32).fold(1.0, |f, k| f * f64::from(k));
    }
    one(&misc::FACTORIAL, a)
}

/// The argument of real `a`: 0, or π below 0.
pub(crate) fn arg(a: f64) -> f64 {
    one(&misc::ARG, a)
}

/// The real part of real `a`: itself.
pub(crate) fn re(a: f64) -> f64 {
    one(&misc::RE, a)
}

/// The imaginary part of real `a`: 0.
pub(crate) fn im(a: f64) -> f64 {
    one(&misc::IM, a)
}

/// The angle of the point `(b, a)`.
pub(crate) fn atan2(a: f64, b: f64) -> f64 {
    two(&trig_inverse::ATAN2, a, b)
}

/// The permutations of `b` of `a` things.
pub(crate) fn npr(a: f64, b: f64) -> f64 {
    two(&misc::NPR, a, b)
}

/// The combinations of `b` of `a` things.
pub(crate) fn ncr(a: f64, b: f64) -> f64 {
    two(&misc::NCR, a, b)
}

/// The `b`-th root of `a`, real for an odd `b` below 0.
pub(crate) fn nthroot(a: f64, b: f64) -> f64 {
    two(&powers::NTHROOT, a, b)
}
