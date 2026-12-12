//! The transcendental functions the core computes values with, from the
//! `libm` crate, so a native build and the wasm32 build give the same bits:
//! one answer everywhere. The standard library's `f64::sin`
//! and the like call the platform's math library, whose last bit differs
//! between targets; `clippy.toml` disallows them in the workspace, and
//! `cells-wasm/tests/determinism.rs` checks the two builds agree.
//!
//! `sqrt`, `floor`, `round`, `abs` and the like are left to `f64`: IEEE 754
//! rounds them exactly, so every target agrees. So is `powi`, which is
//! repeated multiplication on every target (`compiler-builtins`).

/// `x.sin()`, from `libm`.
pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}
/// `x.cos()`, from `libm`.
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}
/// `x.tan()`, from `libm`.
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}
/// `(sin x, cos x)`.
pub fn sin_cos(x: f64) -> (f64, f64) {
    libm::sincos(x)
}
/// `x.asin()`, from `libm`.
pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}
/// `x.acos()`, from `libm`.
pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}
/// `x.atan()`, from `libm`.
pub fn atan(x: f64) -> f64 {
    libm::atan(x)
}
/// `y.atan2(x)`: the angle of `(x, y)`.
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}
/// `x.sinh()`, from `libm`.
pub fn sinh(x: f64) -> f64 {
    libm::sinh(x)
}
/// `x.cosh()`, from `libm`.
pub fn cosh(x: f64) -> f64 {
    libm::cosh(x)
}
/// `x.tanh()`, from `libm`.
pub fn tanh(x: f64) -> f64 {
    libm::tanh(x)
}
/// `x.asinh()`, from `libm`.
pub fn asinh(x: f64) -> f64 {
    libm::asinh(x)
}
/// `x.acosh()`, from `libm`.
pub fn acosh(x: f64) -> f64 {
    libm::acosh(x)
}
/// `x.atanh()`, from `libm`.
pub fn atanh(x: f64) -> f64 {
    libm::atanh(x)
}
/// `x.exp()`, from `libm`.
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}
/// `x.exp2()`, from `libm`.
pub fn exp2(x: f64) -> f64 {
    libm::exp2(x)
}
/// `x.exp_m1()`, from `libm`.
pub fn exp_m1(x: f64) -> f64 {
    libm::expm1(x)
}
/// `x.ln()`, from `libm`.
pub fn ln(x: f64) -> f64 {
    libm::log(x)
}
/// `x.ln_1p()`, from `libm`.
pub fn ln_1p(x: f64) -> f64 {
    libm::log1p(x)
}
/// `x.log2()`, from `libm`.
pub fn log2(x: f64) -> f64 {
    libm::log2(x)
}
/// `x.log10()`, from `libm`.
pub fn log10(x: f64) -> f64 {
    libm::log10(x)
}
/// `x.log(base)`, as the standard library computes it: `ln x / ln base`.
pub fn log(x: f64, base: f64) -> f64 {
    ln(x) / ln(base)
}
/// `x.powf(y)`, from `libm`.
pub fn powf(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}
/// `x.cbrt()`, from `libm`.
pub fn cbrt(x: f64) -> f64 {
    libm::cbrt(x)
}
/// `x.hypot(y)`, from `libm`.
pub fn hypot(x: f64, y: f64) -> f64 {
    libm::hypot(x, y)
}
