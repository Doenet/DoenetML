//! Numeric math agrees with the symbolic engine (ADR 0083, ADR 0011).
//!
//! Math text that lowers to numbers is read by the compile's own parser
//! and computed by the core's operators, not by the engine; the engine
//! reads the same text everywhere else. Each case here is computed both
//! ways and compared: the text as a `<number>` (the lowering), and the text
//! parsed and evaluated by the engine (`evaluate_to_constant`). A function
//! is checked twice, over a literal (folded when parsed, `Func::eval`) and
//! over a number cell (the scalar operator in the tick), since those are
//! two computations of it.
//!
//! The engine is the reference: where the two differ, the lowering is the
//! one to change.

use super::*;
use crate::sym::Engine;
use crate::testing::test_utils::load;

/// Every spelling of each function the lowering reads. The match has no
/// wildcard, so a new [`Func`] does not compile until it is listed here.
fn spellings(f: Func) -> &'static [&'static str] {
    match f {
        Func::Round => &["round"],
        Func::Floor => &["floor"],
        Func::Min => &["min"],
        Func::Max => &["max"],
        Func::Clamp => &["clamp"],
        Func::Sqrt => &["sqrt"],
        Func::Cbrt => &["cbrt"],
        Func::Abs => &["abs"],
        Func::Sign => &["sign"],
        Func::Ceil => &["ceil"],
        Func::Exp => &["exp"],
        Func::Ln => &["log", "ln"],
        Func::Log10 => &["log10"],
        Func::Sin => &["sin"],
        Func::Cos => &["cos"],
        Func::Tan => &["tan"],
        Func::Sec => &["sec"],
        Func::Csc => &["csc"],
        Func::Cot => &["cot"],
        Func::Asin => &["asin", "arcsin"],
        Func::Acos => &["acos", "arccos"],
        Func::Atan => &["atan", "arctan"],
        Func::Asec => &["asec", "arcsec"],
        Func::Acsc => &["acsc", "arccsc"],
        Func::Acot => &["acot", "arccot"],
        Func::Sinh => &["sinh"],
        Func::Cosh => &["cosh"],
        Func::Tanh => &["tanh"],
        Func::Sech => &["sech"],
        Func::Csch => &["csch"],
        Func::Coth => &["coth"],
        Func::Asinh => &["asinh", "arcsinh"],
        Func::Acosh => &["acosh", "arccosh"],
        Func::Atanh => &["atanh", "arctanh"],
    }
}

/// Every function, in declaration order.
const FUNCS: &[Func] = &[
    Func::Round,
    Func::Floor,
    Func::Min,
    Func::Max,
    Func::Clamp,
    Func::Sqrt,
    Func::Cbrt,
    Func::Abs,
    Func::Sign,
    Func::Ceil,
    Func::Exp,
    Func::Ln,
    Func::Log10,
    Func::Sin,
    Func::Cos,
    Func::Tan,
    Func::Sec,
    Func::Csc,
    Func::Cot,
    Func::Asin,
    Func::Acos,
    Func::Atan,
    Func::Asec,
    Func::Acsc,
    Func::Acot,
    Func::Sinh,
    Func::Cosh,
    Func::Tanh,
    Func::Sech,
    Func::Csch,
    Func::Coth,
    Func::Asinh,
    Func::Acosh,
    Func::Atanh,
];

/// Arguments for a one-argument function: ordinary values, both signs,
/// zero, the edges of the inverse functions' domains, values outside
/// them, and the infinities.
const ARGS: &[&str] = &[
    "0.7",
    "-0.7",
    "0",
    "1",
    "-1",
    "2.5",
    "-2.5",
    "0.5",
    "-0.5",
    "2",
    "-2",
    "infinity",
    "-infinity",
];

/// Constants, number spellings and arithmetic the lowering reads itself.
const TEXTS: &[&str] = &[
    "e",
    "pi",
    "π",
    "infinity",
    "Infinity",
    "∞",
    "-infinity",
    "-Infinity",
    "+e",
    "2e",
    "e^2",
    "2pi",
    "1/2pi",
    "1e-3",
    "1E-3",
    "3.2E-2",
    "2.5e3",
    "1E-3 + 2",
    "2E+3 + 3E+2",
    "(1E-3)",
    "+5",
    ".5",
    "5.",
    "-0.25",
    "inf",
    "E",
    "2E",
    "PI",
    "LN2",
    "LN10",
    "LOG2E",
    "LOG10E",
    "SQRT2",
    "NaN",
    "0^0",
    "infinity^0",
    "1^infinity",
    "2^-1",
    "-2^2",
    "2^3^2",
    "(-8)^(1/3)",
    "6/2(3)",
    "6/2*3",
    "2(3)(4)",
    "1/0",
    "-1/0",
    "0/0",
];

/// Where the lowering is known to differ from the engine, and why: each is
/// an open decision (follow the engine, or change the engine), not a
/// tolerance. A case is named by its function's spelling and arguments as
/// written, or by its text.
fn known(name: Option<&str>, args: &str, text: &str) -> Option<Known> {
    // The engine evaluates no function of an infinity, nor one at a pole,
    // and has no value where `f64` gives a limit: `exp(-infinity)` is 0
    // and `log(0)` is -infinity lowered, nothing in the engine.
    const POLES: &[(&str, &str)] = &[
        ("log", "0"),
        ("ln", "0"),
        ("log10", "0"),
        ("csc", "0"),
        ("cot", "0"),
        ("acot", "0"),
        ("arccot", "0"),
        ("csch", "0"),
        ("coth", "0"),
        ("atanh", "1"),
        ("atanh", "-1"),
        ("arctanh", "1"),
        ("arctanh", "-1"),
    ];
    if let Some(name) = name {
        if args.contains("infinity") {
            return Some(Known::Rule(
                "the engine evaluates no function of an infinity",
            ));
        }
        if POLES.contains(&(name, args)) {
            return Some(Known::Rule("the engine has no value at a pole"));
        }
        // The tick's `Round` rounds a half up, as JavaScript's
        // `Math.round`; the engine, and the fold of a literal
        // (`Func::eval`), round it away from zero.
        if name == "round" && matches!(args, "-0.5" | "-2.5") && text.contains('$') {
            return Some(Known::Exact("the Round operator rounds a negative half up"));
        }
        return None;
    }
    Some(Known::Exact(match text {
        // The engine reads `2^-1` as `2^(-) · 1`; legacy math-expressions
        // reads it as `2^(-1)`.
        "2^-1" => "the engine misreads a signed exponent",
        // The engine reads `^` left to right, `(2^3)^2`.
        "2^3^2" => "the engine's ^ is left-associative",
        // The engine takes the real odd root of a negative number; `powf`
        // gives NaN.
        "(-8)^(1/3)" => "the lowering has no real odd root",
        _ => return None,
    }))
}

/// Why a case may disagree: an exact case must still disagree, so the
/// list is shortened when one is settled; a rule covers many cases, some
/// of which agree. The reason is for the reader, and for a settled case's
/// report.
#[derive(Debug, Clone, Copy)]
enum Known {
    Exact(&'static str),
    Rule(#[allow(dead_code)] &'static str),
}

/// The engine's value of `text`, as a `<math>` reads it.
fn engine_value(text: &str) -> f64 {
    let mut engine = Engine::new();
    match engine.parse(text) {
        Ok(h) => engine.evaluate(h, None),
        Err(_) => f64::NAN,
    }
}

/// The lowering's value of `source`'s `<number name="n">`, or why it has
/// none.
fn lowered_value(source: &str) -> Result<f64, String> {
    let doc = load(source).map_err(|e| e.to_string())?;
    doc.value("n", "value")
        .ok_or_else(|| "no n.value".to_string())
}

/// Whether two values agree: equal, both NaN (any NaN, the missing value
/// included), or within a relative 1e-12.
fn agree(a: f64, b: f64) -> bool {
    if a.is_nan() || b.is_nan() {
        return a.is_nan() && b.is_nan();
    }
    a == b || (a - b).abs() <= 1e-12 * a.abs().max(b.abs())
}

/// The cases checked, their failures collected.
#[derive(Default)]
struct Parity {
    /// Disagreements not listed in [`known`].
    unexpected: Vec<String>,
    /// Cases [`known`] lists exactly that now agree.
    settled: Vec<String>,
}

impl Parity {
    /// Check one case: `source`'s `n` against the engine's `engine_text`.
    /// `name` and `args` are the function's spelling and arguments, if
    /// the case is a call.
    fn check(
        &mut self,
        label: &str,
        source: &str,
        engine_text: &str,
        name: Option<&str>,
        args: &str,
    ) {
        let want = engine_value(engine_text);
        let got = lowered_value(source);
        let agrees = matches!(got, Ok(g) if agree(g, want));
        match (known(name, args, label), agrees) {
            (Some(Known::Exact(why)), true) => {
                self.settled.push(format!("{label}: now agrees ({why})"))
            }
            (Some(_), false) | (None, true) | (Some(Known::Rule(_)), true) => {}
            (None, false) => self.unexpected.push(match got {
                Ok(g) => format!("{label}: lowered {g}, engine {want}"),
                Err(e) => format!("{label}: lowered refused ({e}), engine {want}"),
            }),
        }
    }

    fn report(self) {
        assert!(
            self.unexpected.is_empty() && self.settled.is_empty(),
            "numeric math and the engine: {} new disagreements, {} listed cases settled \
             (remove them from `known`):\n  {}",
            self.unexpected.len(),
            self.settled.len(),
            [self.unexpected, self.settled].concat().join("\n  ")
        );
    }
}

#[test]
fn every_spelling_names_its_function() {
    for &f in FUNCS {
        for name in spellings(f) {
            assert_eq!(Func::named(name), Some(f), "{name}");
        }
    }
}

#[test]
fn a_function_of_one_argument_is_the_engines_value() {
    let mut parity = Parity::default();
    for &f in FUNCS {
        if !f.engine_reads() || !f.takes(1) {
            continue;
        }
        for name in spellings(f) {
            for arg in ARGS {
                let text = format!("{name}({arg})");
                // Over a literal: folded when parsed.
                parity.check(
                    &text,
                    &format!(r#"<number name="n">{text}</number>"#),
                    &text,
                    Some(name),
                    arg,
                );
                // Over a number cell: the operator, in the tick.
                parity.check(
                    &format!("{name}($a), a = {arg}"),
                    &format!(
                        r#"<number name="a">{arg}</number><number name="n">{name}($a)</number>"#
                    ),
                    &text,
                    Some(name),
                    arg,
                );
            }
        }
    }
    parity.report();
}

#[test]
fn a_function_of_several_arguments_is_the_engines_value() {
    let mut parity = Parity::default();
    let lists = [
        "0.7, -2",
        "-2, 0.7",
        "1, 2, 3",
        "3, -1, 2",
        "2, 2",
        "-infinity, 5",
    ];
    for &f in FUNCS {
        if !f.engine_reads() || f.takes(1) {
            continue;
        }
        for name in spellings(f) {
            for list in lists {
                if !f.takes(list.split(',').count()) {
                    continue;
                }
                let text = format!("{name}({list})");
                parity.check(
                    &text,
                    &format!(r#"<number name="n">{text}</number>"#),
                    &text,
                    Some(name),
                    list,
                );
                let first = list.split(',').next().unwrap();
                let rest = &list[first.len()..];
                parity.check(
                    &format!("{name}($a{rest}), a = {first}"),
                    &format!(
                        r#"<number name="a">{first}</number><number name="n">{name}($a{rest})</number>"#
                    ),
                    &text,
                    Some(name),
                    list,
                );
            }
        }
    }
    parity.report();
}

#[test]
fn constants_numbers_and_arithmetic_are_the_engines_values() {
    let mut parity = Parity::default();
    for text in TEXTS {
        parity.check(
            text,
            &format!(r#"<number name="n">{text}</number>"#),
            text,
            None,
            "",
        );
    }
    parity.report();
}
