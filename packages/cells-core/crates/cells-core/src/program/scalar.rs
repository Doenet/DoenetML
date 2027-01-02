//! Operators: the numeric functions that compute derived cells. Every scalar
//! operator is one `scalar_ops!` entry: to add one, add an entry.
//!
//! Inverse rules for the scalar operators: a binary operator writes its first
//! argument; an idempotent operator (Round, Floor, Clamp, Min, Max) inverts by
//! projection, applying itself to the requested value; an inverse that is
//! undefined for the current values, or whose requested value is outside the
//! operator's domain (a non-finite ask on Round), returns `None` and the
//! request is dropped.

use super::ops::scalar_ops;
use crate::fmath;
use crate::index::CellIdx;
use crate::program::{OperandIdx, Range, SymIdx, SymKind, VecIdx, VecOp};

impl Op {
    /// Whether the operator gives an input back as it is, so a symbolic
    /// number it passes on stays one (#3441).
    #[inline(always)]
    pub fn keeps_symbolic(&self) -> bool {
        matches!(
            self,
            Op::Copy(..)
                | Op::Shown(..)
                | Op::BlankTo(..)
                | Op::ZeroTo(..)
                | Op::NumberOrMath(..)
                | Op::NonNegTo(..)
                | Op::Length(..)
        )
    }
}

/// `Math.round`: halves round toward positive infinity, unlike Rust's
/// `round`, which rounds them away from zero.
#[inline(always)]
pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// Relative tolerance of `Eq`, so `0.1 + 0.2 = 0.3` holds in a condition.
pub const EQ_TOL: f64 = 1e-12;

/// Whether `a` and `b` are one number but for roundoff, a relative
/// `EQ_TOL` (`boolean.allowed-error`). Two whole numbers have none, and are
/// one only where they are the same, as far as a float tells whole numbers
/// apart. An infinity is only itself: the error scaled by it would take in
/// every number.
#[inline(always)]
pub fn same_number(a: f64, b: f64) -> bool {
    const TOLD_APART: f64 = (1_u64 << 53) as f64;
    a == b || {
        let size = a.abs().max(b.abs());
        size.is_finite()
            && (a - b).abs() <= (EQ_TOL + f64::EPSILON) * size
            && !(size < TOLD_APART && a.fract() == 0.0 && b.fract() == 0.0)
    }
}

/// The missing value (ADR 0046): what a reference that names nothing
/// holds, and what a value computed from one is. A NaN with a payload of
/// its own, so it is not a number, never equals anything, and is told
/// apart from the NaN of a computation that has no value by its bits
/// ([`is_missing`]). Moving a cell keeps the bits; arithmetic need not, so
/// every operator says what a missing input gives.
pub const MISSING: f64 = f64::from_bits(0x7ff8_0000_0000_0d37);

/// The bit that tells [`WHOLE`] from [`MISSING`].
const WHOLE_BIT: u64 = 1 << 32;

/// The second coordinate of a point written as one math that is no point,
/// `vertices="(1,2) A"` (#4070): there is none, and the first holds the
/// whole math `A`, a symbolic number. A missing value to everything that
/// computes with it ([`is_missing`]); what shows the point shows its
/// first coordinate alone ([`is_whole`]).
pub const WHOLE: f64 = f64::from_bits(0x7ff8_0001_0000_0d37);

/// Whether `x` is the missing value ([`WHOLE`] among them), by its bits.
#[inline(always)]
pub fn is_missing(x: f64) -> bool {
    x.to_bits() & !WHOLE_BIT == MISSING.to_bits()
}

/// Whether a point of coordinates `x` and `y` is one math that is no
/// point, held in `x` ([`WHOLE`]), or no point at all: one an index names
/// nothing for (`$pg.vertices[$k]`), the blank.
#[inline(always)]
pub fn is_whole(x: f64, y: f64) -> bool {
    y.to_bits() == WHOLE.to_bits() && (symbolic_handle(x).is_some() || is_missing(x))
}

/// The tag of a symbolic number's bits: a NaN whose low 32 bits are the
/// handle of a math that is no number (#3441).
const SYMBOLIC_TAG: u64 = 0x7ffa_0000_0000_0000;
const SYMBOLIC_MASK: u64 = 0xffff_fffe_0000_0000;

/// The bit of a symbolic number whose math holds a blank, `＿ + 2`.
const HOLDS_BLANK: u64 = 1 << 32;

/// A symbolic number (#3441): what a number cell holds for a math that
/// is no number, a coordinate `a` of a point `(a, 2)`. It is a NaN to
/// everything that computes with it, and a moved cell keeps its bits, so
/// a copy shows the math. An operator's value is never one: the program
/// clears it to the plain NaN (`Op::eval`), so `a + 1` is no `a`.
#[inline(always)]
pub fn symbolic(h: u32) -> f64 {
    f64::from_bits(SYMBOLIC_TAG | h as u64)
}

/// A symbolic number whose math holds a blank: the coordinate `$mi + 2` of
/// an empty input, shown `＿ + 2`. What computes with it computes from a
/// blank, so gives one ([`is_blank_number`]; VALUES-2.3, #4478).
#[inline(always)]
pub fn symbolic_with_blank(h: u32) -> f64 {
    f64::from_bits(SYMBOLIC_TAG | HOLDS_BLANK | h as u64)
}

/// Whether `x` is a blank to what computes with it: the missing value, or
/// a symbolic number whose math holds a blank.
#[inline(always)]
pub fn is_blank_number(x: f64) -> bool {
    is_missing(x) || x.to_bits() & !0xffff_ffff == SYMBOLIC_TAG | HOLDS_BLANK
}

/// The handle of the math a symbolic number stands for, none for any
/// other value.
#[inline(always)]
pub fn symbolic_handle(x: f64) -> Option<u32> {
    (x.to_bits() & SYMBOLIC_MASK == SYMBOLIC_TAG).then_some(x.to_bits() as u32)
}

/// `x`, the plain NaN when it is a symbolic number, or the missing value
/// when that holds a blank: an operator's value.
#[inline(always)]
pub fn unsymbolic(x: f64) -> f64 {
    if symbolic_handle(x).is_some() {
        if is_blank_number(x) {
            MISSING
        } else {
            f64::NAN
        }
    } else {
        x
    }
}

/// A slope as a line or a segment has it: `-Infinity`, a vertical going
/// down, is `Infinity` (#3250).
#[inline(always)]
pub(crate) fn upright(m: f64) -> f64 {
    if m == f64::NEG_INFINITY {
        f64::INFINITY
    } else {
        m
    }
}

/// A line's slope: [`upright`], and none, of a line that is none (one
/// point twice, an equation of no line), blank (VALUES-1.2, #4168).
#[inline(always)]
fn line_slope(m: f64) -> f64 {
    if m.is_nan() { MISSING } else { upright(m) }
}

#[inline(always)]
fn holds(x: f64) -> bool {
    x != 0.0 && !x.is_nan()
}

#[inline(always)]
fn bit(b: bool) -> f64 {
    if b { 1.0 } else { 0.0 }
}

#[inline(always)]
pub(crate) fn nan_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

#[inline(always)]
pub(crate) fn nan_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

#[inline(always)]
fn choice_index(a: f64, n: f64) -> f64 {
    if a.fract() == 0.0 && a >= 1.0 && a <= n {
        a
    } else {
        MISSING
    }
}

/// `a` rounded by `f` (`floor` or `ceil`), except that a value within a
/// relative 1e-15 of an integer is that integer, as the current core's
/// `<floor>` and `<ceil>` take it, so roundoff does not drop a whole unit.
#[inline]
pub(crate) fn snap_to_integer(a: f64, f: fn(f64) -> f64) -> f64 {
    let rounded = js_round(a);
    if ((rounded - a) / a).abs() < 1e-15 {
        rounded
    } else {
        f(a)
    }
}

/// `a` with every magnitude below `|t|` taken as 0, as `set_small_zero`.
#[inline]
fn small_to_zero(a: f64, t: f64) -> f64 {
    if a.abs() < t.abs() { 0.0 } else { a }
}

/// `a` rounded to `d` decimal places (a negative `d` to tens, hundreds,
/// ...), halves away from zero, through the number's shortest decimal
/// spelling, as the math engine's `round_numbers_to_decimals`: `0.5555` to
/// three places is `0.556`. `d` is rounded to a whole number (ATTRIBUTES-1.1,
/// #4231).
pub(crate) fn round_to_decimals(a: f64, d: f64) -> f64 {
    if !a.is_finite() {
        return a;
    }
    math_expressions::Number::from_f64(a)
        .round_to_decimals(js_round(d) as i32)
        .to_f64()
}

/// The natural logarithm of `a`, NaN at 0, where the current core's
/// `<number>log(0)</number>` has no value (CORE-REQUESTS row 195).
pub(crate) fn ln(a: f64) -> f64 {
    if a == 0.0 { f64::NAN } else { fmath::ln(a) }
}

/// The base-10 logarithm of `a`, NaN at 0, as [`ln`].
pub(crate) fn log10(a: f64) -> f64 {
    if a == 0.0 { f64::NAN } else { fmath::log10(a) }
}

/// `a` rounded to `digits` significant digits, as the math engine's
/// `round_numbers_to_precision`: unchanged when `digits` is below 1 or `a`
/// is 0. `digits` is rounded to a whole number.
pub(super) fn round_to_digits(a: f64, digits: f64) -> f64 {
    let digits = js_round(digits) as i32;
    if !a.is_finite() || a == 0.0 || digits < 1 {
        return a;
    }
    let k = fmath::log10(a.abs()).floor() as i64;
    let d = (i64::from(digits) - 1 - k).clamp(i64::from(i32::MIN), i64::from(i32::MAX));
    round_to_decimals(a, d as f64)
}

/// `a mod b`, as the math library's `mod`: `a - b * floor(a / b)`, the
/// remainder taking the sign of `b`, and `a` when `b` is 0. The quotient
/// is taken as the integer it is within a relative 1e-15 of, as `<floor>`
/// takes a value (#4720), and a remainder roundoff leaves of the other
/// sign is 0: by 1, `3 - 10^(-12)` is `0.999999999999`, never negative
/// (math.md, #4889).
pub(crate) fn modulo(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        return a;
    }
    let q = a / b;
    let r = a - b * snap_to_integer(q, f64::floor);
    if r.is_nan() {
        // An infinity leaves no remainder, not 0.
        r
    } else if r != 0.0 && r.is_sign_negative() != b.is_sign_negative() {
        0.0
    } else {
        r
    }
}

/// `a` to the power `b`, as the current core evaluates math text
/// (`evaluate_to_constant`): an indeterminate form (`0^0`, `∞^0`, `1^∞`)
/// is NaN where `f64::powf` gives 1 (ADR 0083), and a negative base to a
/// power `p/q` with `q` odd and small is the real root (`(-8)^(1/3)` is
/// -2, `(-27)^(-2/3)` is 1/9). What has no
/// value has none to any power, and 1 to the power of it has none
/// (VALUES-2.3, #5840), where `f64::powf` gives 1.
pub(crate) fn math_pow(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        return a;
    }
    if b.is_nan() {
        return b;
    }
    let indeterminate =
        (b == 0.0 && (a == 0.0 || a.is_infinite())) || (a.abs() == 1.0 && b.is_infinite());
    if indeterminate {
        return f64::NAN;
    }
    if a < 0.0 && b.is_finite() && b.fract() != 0.0 {
        // The least odd denominator, and the numerator over it.
        let numerator = (3..=15).step_by(2).find_map(|q: i32| {
            let p = b * q as f64;
            ((p - p.round()).abs() < 1e-12).then(|| p.round() as i64)
        });
        if let Some(p) = numerator {
            let root = fmath::powf(-a, b);
            return if p % 2 != 0 { -root } else { root };
        }
    }
    fmath::powf(a, b)
}

/// The sign of `a`: -1, 0 or 1, and NaN for NaN (unlike `f64::signum`,
/// which is 1 at 0).
#[inline]
fn sign(a: f64) -> f64 {
    if a > 0.0 {
        1.0
    } else if a < 0.0 {
        -1.0
    } else {
        a
    }
}

/// The range of `|a|` over `a`.
fn abs_range(a: Range) -> Range {
    match a {
        Range::Span(lo, hi) => {
            let least = if lo >= 0.0 {
                lo
            } else if hi <= 0.0 {
                -hi
            } else {
                0.0
            };
            Range::span(least, lo.abs().max(hi.abs()))
        }
        Range::Top => Range::Top,
    }
}

/// The input an inverse writes: every scalar operator writes its first.
const A: usize = 0;

/// Draw `a` drawn again `b` times: `a` for `b` 0 (or no whole number), else
/// a value of `a`'s stream (`draw_stream`) at a place no sample reaches.
/// A draw `a` drawn again for the value `b` ([`Op::Remix`]): `a` itself
/// for a draw that is no number, else a value in [0, 1) the stream of `a`
/// gives at a place `b`'s bits pick, past every place a sample or a
/// resample (`reseed`) reads.
fn remix(a: f64, b: f64) -> f64 {
    if !a.is_finite() {
        return a;
    }
    // Every NaN one place, and 0 and -0 one.
    let bits = if b.is_nan() {
        f64::NAN.to_bits()
    } else {
        (b + 0.0).to_bits()
    };
    let mut h = bits.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h ^= h >> 29;
    super::vector::draw_stream(a, (1usize << 31) | (h as usize & 0x3fff_ffff))
}

fn reseed(a: f64, b: f64) -> f64 {
    if !(b.is_finite() && b >= 1.0) || !a.is_finite() {
        return a;
    }
    super::vector::draw_stream(a, (1usize << 30).wrapping_add(b as usize))
}

scalar_ops! {
    // A request through an operator whose other input is not a finite
    // number (an emptied input) is dropped: no value of `a` gives it, and
    // writing what the arithmetic says would make `a` NaN.
    /// `a + b`.
    Add(a, b) {
        eval: a + b,
        exact |d| b.is_finite().then_some((A, d - b)),
        range: a.corners(b, |x, y| x + y),
    }
    /// `a - b`.
    Sub(a, b) {
        eval: a - b,
        exact |d| b.is_finite().then_some((A, d + b)),
        range: a.corners(b, |x, y| x - y),
    }
    /// `a - b` of two coordinates: as [`Op::Sub`], and where either is a
    /// symbolic number, the math the current core computes, `a - 1` for
    /// `a` and `1` (ADR 0139), made where the program steps it.
    SubCoord(a, b) {
        eval: a - b,
        exact |d| b.is_finite().then_some((A, d + b)),
        range: a.corners(b, |x, y| x - y),
    }
    /// `a + b` where both inputs lead to state: a sum of two changeable
    /// values doesn't run backward (INTERACTION-1.1, #4120), so a request
    /// through it, a drag's or an action's, is dropped. Planned so when
    /// the author's sum is oriented (`define::orient`).
    AddBoth(a, b) {
        eval: a + b,
        drops,
        range: a.corners(b, |x, y| x + y),
    }
    /// `a - b` where both inputs lead to state: as [`Op::AddBoth`].
    SubBoth(a, b) {
        eval: a - b,
        drops,
        range: a.corners(b, |x, y| x - y),
    }
    /// `a * b`.
    Mul(a, b) {
        eval: a * b,
        exact |d| (b != 0.0 && b.is_finite()).then_some((A, d / b)),
        range: a.times(b),
    }
    /// `a * b` of a length and a number: as [`Op::Mul`], and where a factor
    /// is a symbolic number, their product as math (ADR 0139), made where
    /// the program steps it.
    MulCoord(a, b) {
        eval: a * b,
        exact |d| (b != 0.0 && b.is_finite()).then_some((A, d / b)),
        range: a.times(b),
    }
    /// `a * b` where both inputs lead to state: as [`Op::AddBoth`]
    /// (INTERACTION-2.2, #3608).
    MulBoth(a, b) {
        eval: a * b,
        drops,
        range: a.times(b),
    }
    /// `a / b` where both inputs lead to state: as [`Op::AddBoth`].
    DivBoth(a, b) {
        eval: a / b,
        drops,
        range: a.over(b),
    }
    /// `a / b`.
    Div(a, b) {
        eval: a / b,
        exact |d| (b != 0.0 && b.is_finite()).then_some((A, d * b)),
        range: a.over(b),
    }
    /// A line's slope, the rise `a` over the run `b`: `Div`, but a vertical
    /// line's is Infinity whichever way it is written (#3250, #4424).
    Slope(a, b) {
        eval: line_slope(a / b),
        exact |d| (b != 0.0 && b.is_finite()).then_some((A, d * b)),
        range: a.over(b).upright(),
    }
    /// A line's slope from `a`, its negation (`-a / b` of `a x + b y = c`):
    /// `Negate`, but a vertical line's is Infinity, as [`Op::Slope`].
    NegSlope(a) {
        eval: line_slope(-a),
        exact |d| Some((A, -d)),
        range: a.negated().upright(),
    }
    /// `b - a`: `Sub` with its inputs reversed, so that a request writes
    /// what is subtracted.
    RSub(a, b) {
        eval: b - a,
        exact |d| b.is_finite().then_some((A, b - d)),
        range: b.corners(a, |x, y| x - y),
    }
    /// `b / a`: `Div` with its inputs reversed, so that a request writes the
    /// divisor.
    RDiv(a, b) {
        eval: b / a,
        exact |d| (d != 0.0 && d.is_finite() && b != 0.0 && b.is_finite())
            .then_some((A, b / d)),
        range: b.over(a),
    }
    /// What is left of `a` after `b`: `a - b`, no less than 0, as a count
    /// of attempts left. Nothing writes to it.
    Left(a, b) {
        eval: nan_max(a - b, 0.0),
        drops,
        range: a.corners(b, |x, y| nan_max(x - y, 0.0)),
    }
    /// Whether credit `b` is all that `a`, the factor it was earned at,
    /// allows, and not 0: whether an answer with it is correct.
    Correct(a, b) {
        missing: reads,
        eval: bit(b > 0.0 && a <= b),
        drops,
        range: Range::UNIT,
    }
    /// NaN if either argument is NaN (unlike `f64::min`).
    Min(a, b) {
        eval: nan_min(a, b),
        projection |d| Some((A, nan_min(d, b))),
        range: a.corners(b, f64::min),
    }
    /// NaN if either argument is NaN (unlike `f64::max`).
    Max(a, b) {
        eval: nan_max(a, b),
        projection |d| Some((A, nan_max(d, b))),
        range: a.corners(b, f64::max),
    }
    /// `-a`.
    Negate(a) {
        eval: -a,
        exact |d| Some((A, -d)),
        range: a.negated(),
    }
    /// Round half toward positive infinity, as `Math.round` (`js_round`).
    Round(a) {
        eval: js_round(a),
        projection |d| d.is_finite().then(|| (A, js_round(d))),
        range: a.monotone(js_round),
    }
    /// `a` rounded to a whole number as math rounds it (`round(x)` in math
    /// text): halves away from zero, as the math engine rounds
    /// (`round_to_decimals` to no places), where [`Op::Round`] rounds them
    /// up as `Math.round` does.
    RoundMath(a) {
        eval: round_to_decimals(a, 0.0),
        projection |d| d.is_finite().then(|| (A, round_to_decimals(d, 0.0))),
        range: a.monotone(|x| round_to_decimals(x, 0.0)),
    }
    /// `a` rounded down.
    Floor(a) {
        eval: a.floor(),
        projection |d| d.is_finite().then(|| (A, d.floor())),
        range: a.monotone(f64::floor),
    }
    /// `a` when it is a whole number from 1 to `n`, else the missing
    /// value: a choice index, missing while none is chosen (ADR 0046, ADR
    /// 0088). A request outside that set (0, NaN, a fraction, out of
    /// range) names no choice and is refused (choiceInput.write, #3721).
    ChoiceIndex(a, n) {
        missing: reads,
        eval: choice_index(a, n),
        exact |d| (!choice_index(d, n).is_nan()).then_some((A, d)),
    }
    /// `a` unless it is NaN, then `b`: `valueOnNaN`. A NaN ask has no
    /// inverse: it would be asking for the fallback.
    NanTo(a, b) {
        missing: reads,
        eval: if a.is_nan() { b } else { a },
        exact |d| (!d.is_nan()).then_some((A, d)),
        range: a.hull(b),
    }
    /// `a` unless it is negative, then `b`: a circle's radius, read as not
    /// written while it is negative (circle.definition, #5486); a blank or
    /// a NaN stays. A negative ask has no inverse: it is refused.
    NonNegTo(a, b) {
        eval: if a < 0.0 { b } else { a },
        exact |d| (d.is_nan() || d >= 0.0).then_some((A, d)),
        range: a.hull(b),
    }
    /// `a` while it is a finite number, else `b`: a weight (#4813). An ask
    /// that isn't finite has no inverse.
    FiniteTo(a, b) {
        missing: reads,
        eval: if a.is_finite() { a } else { b },
        exact |d| d.is_finite().then_some((A, d)),
        range: a.hull(b),
    }
    /// A coordinate's number `a`, or its math `b` where a math it reads
    /// gives none (`(2$m, 2)` of a symbolic `$m`, #4070, or of an empty
    /// input, #4478). An ask goes to the number, whose inverse writes what it
    /// reads; a symbol asked has none.
    NumberOrMath(a, b) {
        missing: reads,
        eval: if a.is_nan() { b } else { a },
        exact |d| (!d.is_nan() || is_missing(d)).then_some((A, d)),
        range: a.hull(b),
    }
    /// `a` unless it is 0, then `b`: a style number of 0 on what draws in
    /// a style's colors gives way to what is around it (INHERITANCE-1.5,
    /// ADR 0126). A 0 ask has no inverse.
    ZeroTo(a, b) {
        missing: reads,
        eval: if a == 0.0 { b } else { a },
        exact |d| (d != 0.0).then_some((A, d)),
        range: a.hull(b),
    }
    /// `a` unless it is `＿`, then `b`: `valueOnBlank` (VALUES-2.5). A
    /// NaN from a computation stays. A blank ask has no inverse.
    BlankTo(a, b) {
        missing: reads,
        eval: if is_missing(a) { b } else { a },
        exact |d| (!is_missing(d)).then_some((A, d)),
        range: a.hull(b),
    }
    /// `b` where there is an `a`, and `＿` while `a` is `＿`: how many
    /// coordinates a point has that is made from what may be none.
    BlankWith(a, b) {
        missing: reads,
        eval: if is_missing(a) { a } else { b },
        drops,
    }
    /// `a` to the power `b`.
    Pow(a, b) {
        eval: math_pow(a, b),
        drops,
    }
    /// The square root of `a`, NaN below 0: a regular polygon's
    /// circumradius from its area. A request writes its square; a
    /// negative one is dropped.
    Sqrt(a) {
        eval: a.sqrt(),
        exact |d| (d >= 0.0).then_some((A, d * d)),
    }
    /// `a`, a length: a request for a negative one is dropped (a vector's
    /// magnitude, #3427), where `VecOp::CircleCenterPoint` alone would
    /// reverse what it measures.
    Length(a) {
        eval: a,
        exact |d| (d >= 0.0).then_some((A, d)),
        range: a,
    }
    /// `a`, a boolean counted as 1 or 0 (`convertBoolean`): a request for
    /// any other number is dropped (#3506).
    CountedBoolean(a) {
        missing: reads,
        eval: a,
        exact |d| (d == 0.0 || d == 1.0).then_some((A, d)),
        range: a,
    }
    /// `a`: a held element's own cell for a value it reads from another
    /// element's, so the hold is on its cell and not on the other's.
    Copy(a) {
        missing: reads,
        eval: a,
        exact |d| Some((A, d)),
        range: a,
    }
    /// `a`, shown where a request cannot reach back to it: an operand as a
    /// `<sort>`'s entry shows it, whose place a write would move, so a
    /// request on the entry is dropped (ADR 0053).
    Shown(a) {
        missing: reads,
        eval: a,
        drops,
    }
    /// `a`, read where a change is refused, though what it reads takes
    /// one elsewhere: a flag of a list's entry, or of a tag made from it,
    /// reads the entry's source (LISTS-1.4, #4998). Unlike [`Op::Shown`]
    /// it is no formula with no way back, so a binding to it is no
    /// warning (INTERACTION-2.2): a request on it is dropped as it runs.
    ReadOnly(a) {
        missing: reads,
        eval: a,
        exact |_d| None,
        range: a,
    }
    /// `a < b`, for conditions: 1 or 0, and 0 when either side is NaN. A
    /// request cannot change a condition.
    Lt(a, b) {
        missing: reads,
        eval: bit(a < b),
        drops,
        range: Range::UNIT,
    }
    /// `a <= b`, as [`Op::Lt`].
    Le(a, b) {
        missing: reads,
        eval: bit(a <= b),
        drops,
        range: Range::UNIT,
    }
    /// The same number but for roundoff ([`same_number`]).
    Eq(a, b) {
        missing: reads,
        eval: bit(same_number(a, b)),
        drops,
        range: Range::UNIT,
    }
    /// [`Op::Eq`], and also 1 when both are NaN: whether a math input's
    /// edit was typed over its expression, a blank one NaN (CORE-REQUESTS
    /// row 39).
    Same(a, b) {
        missing: reads,
        eval: bit((a.is_nan() && b.is_nan()) || same_number(a, b)),
        drops,
        range: Range::UNIT,
    }
    /// 1 when `a` holds (nonzero, not NaN), else 0.
    Truthy(a) {
        // Logic is two-valued (VALUES-1.3): a blank does not hold.
        missing: reads,
        eval: bit(holds(a)),
        drops,
        range: Range::UNIT,
    }
    /// 1 when `a` and `b` are both true or both false, 0 when either is
    /// blank, which equals nothing: a boolean compared with another
    /// (`$b = false`). With `b` fixed it is `a` or `not a`, so a request
    /// writes `a` (INTERACTION-2.2, #3208).
    SameTruth(a, b) {
        missing: reads,
        eval: bit(!a.is_nan() && !b.is_nan() && holds(a) == holds(b)),
        exact |d| (!d.is_nan() && !b.is_nan()).then(|| (A, bit(holds(d) == holds(b)))),
        range: Range::UNIT,
    }
    /// 1 when both hold: `a`, where `b` is fixed and true, so a request
    /// writes `a` then (INTERACTION-2.2, #3208).
    And(a, b) {
        missing: reads,
        eval: bit(holds(a) && holds(b)),
        exact |d| (holds(b) && !d.is_nan()).then(|| (A, bit(holds(d)))),
        range: Range::UNIT,
    }
    /// `a and b` with no way back: both change, or one is a written
    /// `false`. As [`Op::AddBoth`].
    AndBoth(a, b) {
        missing: reads,
        eval: bit(holds(a) && holds(b)),
        drops,
        range: Range::UNIT,
    }
    /// 1 when either holds: `a`, where `b` is fixed and false, as
    /// [`Op::And`].
    Or(a, b) {
        missing: reads,
        eval: bit(holds(a) || holds(b)),
        exact |d| (!holds(b) && !d.is_nan()).then(|| (A, bit(holds(d)))),
        range: Range::UNIT,
    }
    /// `a or b` with no way back, as [`Op::AndBoth`].
    OrBoth(a, b) {
        missing: reads,
        eval: bit(holds(a) || holds(b)),
        drops,
        range: Range::UNIT,
    }
    /// 1 while `a`, how much of an axis is drawn (0 none, 1 all, 2 or 3 a
    /// half), draws some (graph.half-axis, #5630); a missing `a`, read from
    /// a text that is none (a conditional showing nothing), is as if not
    /// written: all of it. Asked to draw, it keeps what is drawn, all of it
    /// where none is; asked not to, none.
    Drawn(a) {
        missing: reads,
        eval: bit(a > 0.0 || a.is_nan()),
        exact |d| (!d.is_nan()).then(|| (A, match holds(d) {
            true if a > 0.0 => a,
            true => 1.0,
            false => 0.0,
        })),
        range: Range::UNIT,
    }
    /// 1 when `a` does not hold.
    Not(a) {
        // `not ＿` is true (VALUES-1.3).
        missing: reads,
        eval: bit(!holds(a)),
        // Its operand is the negation of what is asked (#3208): `not $b`
        // runs backward.
        exact |d| (!d.is_nan()).then(|| (A, bit(!holds(d)))),
        range: Range::UNIT,
    }
    /// `|a|`. An ask below zero, which no input gives, writes 0, the
    /// nearest value it gives, as the current core's `<abs>` does.
    Abs(a) {
        eval: a.abs(),
        exact |d| (!d.is_nan()).then_some((A, d.max(0.0))),
        range: abs_range(a),
    }
    /// -1, 0 or 1 by the sign of `a`. A request cannot change it, as in
    /// the current core.
    Sign(a) {
        eval: sign(a),
        drops,
        range: Range::span(-1.0, 1.0),
    }
    /// `a` rounded down, a value within roundoff of an integer being that
    /// integer (`snap_to_integer`), as the current core's `<floor>`.
    SnapFloor(a) {
        eval: snap_to_integer(a, f64::floor),
        projection |d| d.is_finite().then(|| (A, snap_to_integer(d, f64::floor))),
        range: a.monotone(|x| snap_to_integer(x, f64::floor)),
    }
    /// `a` rounded up, as [`Op::SnapFloor`] rounds down.
    SnapCeil(a) {
        eval: snap_to_integer(a, f64::ceil),
        projection |d| d.is_finite().then(|| (A, snap_to_integer(d, f64::ceil))),
        range: a.monotone(|x| snap_to_integer(x, f64::ceil)),
    }
    /// `a` rounded to `b` decimal places (`round_to_decimals`).
    RoundDecimals(a, b) {
        eval: round_to_decimals(a, b),
        projection |d| d.is_finite().then(|| (A, round_to_decimals(d, b))),
    }
    /// `a` rounded to `b` significant digits (`round_to_digits`).
    RoundDigits(a, b) {
        eval: round_to_digits(a, b),
        projection |d| d.is_finite().then(|| (A, round_to_digits(d, b))),
    }
    /// `a`, or 0 when its magnitude is below `|b|` (`small_to_zero`).
    SmallToZero(a, b) {
        eval: small_to_zero(a, b),
        projection |d| (!d.is_nan()).then(|| (A, small_to_zero(d, b))),
    }
    /// A sampler's draw `a` drawn again `b` times (`resample`, #3011): `a`
    /// itself for no redraw, else a value in [0, 1) the stream of `a`
    /// gives far past any sample it draws. A request cannot change it.
    Reseed(a, b) {
        eval: reseed(a, b),
        drops,
    }
    /// A sampler's draw `a` drawn again for what it reads, `b` (#3011): a
    /// value in [0, 1) the stream of `a` gives at a place `b` picks
    /// (`remix`), so a sampler whose parameter changes draws again, and
    /// draws what it drew when the parameter is back. A request cannot
    /// change it.
    Remix(a, b) {
        // A missing value read (an exclude past a live list's end) is
        // one place among the rest, so the draw still draws (#3011).
        missing: reads,
        eval: remix(a, b),
        drops,
    }
    /// `a mod b` (`modulo`). A request cannot change it.
    Mod(a, b) {
        eval: modulo(a, b),
        drops,
    }
    /// 1 when `a` is a finite integer, within a relative 1e-15 (the current
    /// core's `<isInteger>`), else 0.
    IsInteger(a) {
        missing: reads,
        eval: bit(a.is_finite() && (js_round(a) - a).abs() <= 1e-15 * a.abs()),
        drops,
        range: Range::UNIT,
    }
    /// 1 when `a` is a finite number, else 0.
    IsFinite(a) {
        missing: reads,
        eval: bit(a.is_finite()),
        drops,
        range: Range::UNIT,
    }
    // The functions numeric math text calls (ADR 0083), as `f64`
    // computes them. A request through one is dropped, as through `Pow`.
    /// The cube root of `a`, negative below 0.
    Cbrt(a) {
        eval: fmath::cbrt(a),
        drops,
        range: a.monotone(fmath::cbrt),
    }
    /// `a` rounded up as [`Op::SnapCeil`], in math text.
    Ceil(a) {
        eval: snap_to_integer(a, f64::ceil),
        drops,
        range: a.monotone(|x| snap_to_integer(x, f64::ceil)),
    }
    /// `e` to the power `a`.
    Exp(a) {
        eval: fmath::exp(a),
        drops,
    }
    /// The natural logarithm of `a` (`log`, `ln`), NaN at 0 and below,
    /// as the current core evaluates it (CORE-REQUESTS row 195).
    Ln(a) {
        eval: ln(a),
        drops,
    }
    /// The base-10 logarithm of `a`, NaN at 0 and below, as [`Op::Ln`].
    Log10(a) {
        eval: log10(a),
        drops,
    }
    /// The sine of `a`, in radians.
    Sin(a) {
        eval: fmath::sin(a),
        drops,
    }
    /// The cosine of `a`, in radians.
    Cos(a) {
        eval: fmath::cos(a),
        drops,
    }
    /// The tangent of `a`, in radians.
    Tan(a) {
        eval: fmath::tan(a),
        drops,
    }
    /// The arcsine of `a`, NaN outside `[-1, 1]`.
    Asin(a) {
        eval: fmath::asin(a),
        drops,
    }
    /// The arccosine of `a`, NaN outside `[-1, 1]`.
    Acos(a) {
        eval: fmath::acos(a),
        drops,
    }
    /// The arctangent of `a`.
    Atan(a) {
        eval: fmath::atan(a),
        drops,
    }
    /// The hyperbolic sine of `a`.
    Sinh(a) {
        eval: fmath::sinh(a),
        drops,
    }
    /// The hyperbolic cosine of `a`.
    Cosh(a) {
        eval: fmath::cosh(a),
        drops,
    }
    /// The hyperbolic tangent of `a`.
    Tanh(a) {
        eval: fmath::tanh(a),
        drops,
    }
    /// The inverse hyperbolic sine of `a`.
    Asinh(a) {
        eval: fmath::asinh(a),
        drops,
    }
    /// The inverse hyperbolic cosine of `a`, NaN below 1.
    Acosh(a) {
        eval: fmath::acosh(a),
        drops,
    }
    /// The inverse hyperbolic tangent of `a`, NaN outside `[-1, 1]`.
    Atanh(a) {
        eval: fmath::atanh(a),
        drops,
    }
    // The engine's functions of numbers, by its numerics (CORE-REQUESTS
    // row 195). A request through one is dropped.
    /// The error function of `a`.
    Erf(a) {
        eval: super::special::erf(a),
        drops,
    }
    /// `a!`, `Γ(a + 1)`.
    Factorial(a) {
        eval: super::special::factorial(a),
        drops,
    }
    /// The argument of `a`: 0, or π below 0.
    Arg(a) {
        eval: super::special::arg(a),
        drops,
    }
    /// The real part of `a`: `a`.
    Re(a) {
        eval: super::special::re(a),
        drops,
    }
    /// The imaginary part of `a`: 0.
    Im(a) {
        eval: super::special::im(a),
        drops,
    }
    /// The angle of the point `(b, a)`.
    Atan2(a, b) {
        eval: super::special::atan2(a, b),
        drops,
    }
    /// The permutations of `b` of `a` things.
    NPr(a, b) {
        eval: super::special::npr(a, b),
        drops,
    }
    /// The combinations of `b` of `a` things.
    NCr(a, b) {
        eval: super::special::ncr(a, b),
        drops,
    }
    /// The `b`-th root of `a`.
    NthRoot(a, b) {
        eval: super::special::nthroot(a, b),
        drops,
    }
}

/// The values of cells `operands` into the start of `inp`.
#[inline(always)]
fn gather(cells: &[f64], operands: &[CellIdx], inp: &mut [f64]) {
    for (slot, &c) in inp.iter_mut().zip(operands) {
        *slot = cells[c.index()];
    }
}

impl Op {
    /// Number of output cells (1 for every scalar operator).
    #[inline(always)]
    pub fn n_out(&self) -> usize {
        match *self {
            Op::Vec(_, n_out, ..) | Op::Sym(_, n_out, ..) => n_out as usize,
            _ => 1,
        }
    }

    /// Evaluate a vector operator into `out` (`n_out` values); `vecs` is
    /// the program's ([`Program::vecs`](crate::program::Program::vecs)).
    #[inline]
    pub fn eval_vec(&self, cells: &[f64], operands: &[CellIdx], vecs: &[VecOp], out: &mut [f64]) {
        let Op::Vec(n_in, _, v, start) = *self else {
            unreachable!()
        };
        let v = vecs[v.index()];
        let n_in = n_in as usize;
        let operands = &operands[start.index()..start.index() + n_in];
        // Most read at most `MAX_VEC_IN`; a point's constraints to many
        // points read more, gathered into a wider buffer.
        if n_in <= crate::limits::MAX_VEC_IN {
            let mut inp = [0.0f64; crate::limits::MAX_VEC_IN];
            gather(cells, operands, &mut inp);
            v.eval(&inp[..n_in], out);
        } else if n_in <= crate::limits::MAX_WIDE_VEC_IN {
            let mut inp = [0.0f64; crate::limits::MAX_WIDE_VEC_IN];
            gather(cells, operands, &mut inp);
            v.eval(&inp[..n_in], out);
        } else {
            // A polygon's center and measures, over up to `MAX_VERTICES`.
            let inp: Vec<f64> = operands.iter().map(|c| cells[c.index()]).collect();
            v.eval(&inp, out);
        }
        // An operator's value is no symbolic number but an input it
        // passes on as it is (ADR 0139).
        for (k, x) in out.iter_mut().enumerate() {
            *x = match v.passes(k) {
                Some(i) => cells[operands[i].index()],
                None if v.picks() => *x,
                // A coordinate no constraint holds, as it is.
                None if x.is_nan() && k < 2 && v.keeps_unheld() => cells[operands[k].index()],
                None => unsymbolic(*x),
            };
        }
    }

    /// Range into [`Program::operands`](crate::program::Program::operands) of inputs kept there (vector and
    /// symbolic operators).
    #[inline(always)]
    pub fn operand_range(&self) -> std::ops::Range<usize> {
        match *self {
            Op::Vec(n, _, _, start) => start.index()..start.index() + n as usize,
            Op::Sym(n, _, _, start) => start.index()..start.index() + n as usize,
            _ => 0..0,
        }
    }

    /// All input cells, direct and in `operands`.
    pub fn inputs<'a>(&self, operands: &'a [CellIdx]) -> impl Iterator<Item = CellIdx> + 'a {
        let (scalar, n) = match self {
            Op::Vec(..) | Op::Sym(..) => ([CellIdx::new(0); 2], 0),
            _ => self.scalar_inputs(),
        };
        scalar
            .into_iter()
            .take(n)
            .chain(operands[self.operand_range()].iter().copied())
    }
}

/// Every scalar operator's inverse, checked against what its entry
/// declares, over a fixed table of values for each input.
#[cfg(test)]
mod inverses {
    use super::*;
    use crate::program::{Inverse, OpSpec};

    /// Zero, ones, a negative, tiny and large magnitudes, and the
    /// non-finite values.
    const VALUES: [f64; 10] = [
        0.0,
        1.0,
        -1.0,
        -2.5,
        1e-9,
        1e9,
        -1e9,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];

    /// Every assignment of `VALUES` to `n` inputs.
    fn assignments(n: usize) -> Vec<Vec<f64>> {
        (0..n).fold(vec![vec![]], |acc, _| {
            acc.iter()
                .flat_map(|a| VALUES.iter().map(move |&v| [a.clone(), vec![v]].concat()))
                .collect()
        })
    }

    /// Equal up to rounding at the magnitude of the values involved.
    fn close(got: f64, want: f64, around: &[f64]) -> bool {
        let scale = around
            .iter()
            .copied()
            .filter(|v| v.is_finite())
            .fold(1.0f64, |m, v| m.max(v.abs()));
        (got.is_nan() && want.is_nan()) || got == want || (got - want).abs() <= 1e-9 * scale
    }

    /// Every input an inverse writes is one its entry declares
    /// ([`OpSpec::writes`]).
    #[test]
    fn every_inverse_writes_a_declared_input() {
        for spec in OpSpec::scalars() {
            let n = spec.scalar_arity().unwrap();
            let op = spec.bind_scalar(&CellIdx::below(n).collect::<Vec<_>>());
            for cur in &assignments(n) {
                for &d in &VALUES {
                    if let Some((c, _)) = op.invert(cur, d) {
                        assert!(
                            spec.writes() & (1 << c.index()) != 0,
                            "{spec:?} at {cur:?}, asked {d}, wrote input {c}, which it does not declare"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_inverse_does_what_its_entry_declares() {
        let mut failures = Vec::new();
        for spec in OpSpec::scalars() {
            let n = spec.scalar_arity().unwrap();
            let op = spec.bind_scalar(&CellIdx::below(n).collect::<Vec<_>>());
            let all = assignments(n);
            let mut fail = |what: String| failures.push(format!("{spec:?}: {what}"));
            match spec.inverse().unwrap() {
                // Where it writes, evaluating again gives what was asked,
                // for every value the operator can give.
                Inverse::Exact => {
                    for cur in &all {
                        for target in &all {
                            let d = op.eval(target);
                            if !d.is_finite() {
                                continue;
                            }
                            if let Some((c, x)) = op.invert(cur, d) {
                                let mut after = cur.clone();
                                after[c.index()] = x;
                                let got = op.eval(&after);
                                if !close(got, d, &[cur.as_slice(), target, &[x, d]].concat()) {
                                    fail(format!(
                                        "at {cur:?}, asked {d}, wrote {x} to input {c}, gives {got}"
                                    ));
                                }
                            }
                        }
                    }
                }
                // Evaluating again gives the operator applied with the
                // request in the written input, and what was written is
                // that value: the stored state is what the operator shows.
                Inverse::Projection => {
                    for cur in &all {
                        for &d in VALUES.iter().filter(|v| v.is_finite()) {
                            if let Some((c, x)) = op.invert(cur, d) {
                                let (mut after, mut asked) = (cur.clone(), cur.clone());
                                after[c.index()] = x;
                                asked[c.index()] = d;
                                let (got, want) = (op.eval(&after), op.eval(&asked));
                                let around = [cur.as_slice(), &[d, x]].concat();
                                if !close(got, want, &around) || !close(x, got, &around) {
                                    fail(format!(
                                        "at {cur:?}, asked {d}, wrote {x} to input {c}, gives {got}, not {want}"
                                    ));
                                }
                            }
                        }
                    }
                }
                Inverse::Drops => {
                    for cur in &all {
                        for &d in &VALUES {
                            if let Some((c, x)) = op.invert(cur, d) {
                                fail(format!("at {cur:?}, asked {d}, wrote {x} to input {c}"));
                            }
                        }
                    }
                }
            }
        }
        // One line per operator: how many, and the first.
        let mut by_op: Vec<(String, usize, String)> = Vec::new();
        for f in &failures {
            let op = f.split(':').next().unwrap().to_string();
            match by_op.iter_mut().find(|(o, ..)| *o == op) {
                Some(e) => e.1 += 1,
                None => by_op.push((op, 1, f.clone())),
            }
        }
        let report: Vec<String> = by_op
            .iter()
            .map(|(_, n, first)| format!("{n:>5}  {first}"))
            .collect();
        assert!(
            failures.is_empty(),
            "{} failures:\n{}",
            failures.len(),
            report.join("\n")
        );
    }
}

/// Every scalar operator's range rule (ADR 0037) holds every value it gives
/// from inputs sampled across the declared ranges: a rule that lies fails
/// here, not in a student's variant.
#[cfg(test)]
mod ranges {
    use super::*;
    use crate::program::OpSpec;

    /// Spans with zero inside, at an end, outside, of one value, wide and
    /// unbounded.
    const SPANS: [Range; 9] = [
        Range::Span(-3.0, -1.0),
        Range::Span(-1.0, 2.0),
        Range::Span(0.0, 0.0),
        Range::Span(0.0, 5.0),
        Range::Span(0.5, 4.0),
        Range::Span(2.0, 2.0),
        Range::Span(-1e3, 1e3),
        Range::Span(1.0, f64::INFINITY),
        Range::Span(f64::NEG_INFINITY, -2.0),
    ];

    /// Samples of a span: its ends, and points between them.
    fn samples(r: Range) -> Vec<f64> {
        let Range::Span(lo, hi) = r else {
            return vec![0.0];
        };
        let (a, b) = (lo.max(-1e6), hi.min(1e6));
        let mut v: Vec<f64> = (0..=10).map(|k| a + (b - a) * k as f64 / 10.0).collect();
        v.extend([lo, hi, (a + b).floor(), 0.5 * (a + b)]);
        v.retain(|x| r.holds(*x));
        v
    }

    #[test]
    fn every_range_rule_holds_what_its_operator_gives() {
        let mut failures = Vec::new();
        for spec in OpSpec::scalars() {
            let n = spec.scalar_arity().unwrap();
            let op = spec.bind_scalar(&CellIdx::below(n).collect::<Vec<_>>());
            let combos: Vec<Vec<Range>> = (0..n).fold(vec![vec![]], |acc, _| {
                acc.iter()
                    .flat_map(|a| SPANS.iter().map(move |&r| [a.clone(), vec![r]].concat()))
                    .collect()
            });
            for ranges in combos {
                let rule = spec.range(&ranges);
                let Range::Span(lo, hi) = rule else { continue };
                let points: Vec<Vec<f64>> = ranges.iter().fold(vec![vec![]], |acc, &r| {
                    acc.iter()
                        .flat_map(|a| {
                            samples(r)
                                .into_iter()
                                .map(move |x| [a.clone(), vec![x]].concat())
                        })
                        .collect()
                });
                for inp in points {
                    let v = op.eval(&inp);
                    if v.is_nan() || v < lo || v > hi {
                        failures.push(format!(
                            "{spec:?} over {ranges:?} at {inp:?} gave {v}, outside [{lo}, {hi}]"
                        ));
                    }
                }
            }
        }
        assert!(
            failures.is_empty(),
            "{} failures, first: {}",
            failures.len(),
            failures[0]
        );
    }
}
