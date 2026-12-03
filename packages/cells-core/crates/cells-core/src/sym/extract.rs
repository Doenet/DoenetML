//! What `<extractMath>` and `<extractMathOperator>` take out of a math
//! (ADR 0102): read on the current core's math tree (the JavaScript AST,
//! `["+", "a", ["/", "b", "c"]]`), as its `ExtractMath` and
//! `ExtractMathOperator` read it, and the part made a math again.

use math_expressions as me;
use me::Expr;
use me::expr::serde::{to_js, try_from_js};
use serde_json::Value;

/// What an `<extractMath>` takes out, by its `type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Extract {
    /// The top operation's operand of the given number (from 1); a value
    /// with no operation, or a function call, is its own first operand.
    Operand,
    /// The function a call applies.
    Function,
    /// A call's arguments, as written, or the one of the given number.
    FunctionArgument,
    /// How many operands the top operation has: 1 for a value with no
    /// operation or a call.
    NumOperands,
    /// Every operand, through nested operations, a call taken whole: a
    /// list of them, or the one.
    RecursiveOperands,
    /// No `type`, or one it does not know: the blank.
    Nothing,
}

impl Extract {
    /// The kind a `type` names, as the current core reads it, lower case.
    pub fn of(name: Option<&str>) -> Extract {
        match name.map(|t| t.trim().to_ascii_lowercase()).as_deref() {
            Some("operand") => Extract::Operand,
            Some("function") => Extract::Function,
            Some("functionargument") => Extract::FunctionArgument,
            Some("numoperands") => Extract::NumOperands,
            Some("recursiveoperands") => Extract::RecursiveOperands,
            _ => Extract::Nothing,
        }
    }
}

const BLANK: &str = "\u{ff3f}";

/// What `what` takes out of `e`; `n` is the operand's or the argument's
/// number, NaN when not given. The blank when there is none.
pub(crate) fn extract(e: &Expr, what: Extract, n: f64) -> Expr {
    let tree = to_js(e);
    let blank = || Value::String(BLANK.into());
    let number = (n.is_finite() && n.fract() == 0.0 && n >= 1.0).then_some(n as usize);
    let ops = tree.as_array();
    let head = ops.and_then(|a| a.first()).and_then(Value::as_str);
    let part = match what {
        Extract::Nothing => blank(),
        Extract::Operand => match (ops, number) {
            (_, None) if n.is_nan() => blank(),
            (None, Some(1)) => tree.clone(),
            (Some(_), Some(1)) if head == Some("apply") => tree.clone(),
            (Some(a), Some(k)) if head != Some("apply") => a.get(k).cloned().unwrap_or_else(blank),
            _ => blank(),
        },
        Extract::Function => match ops {
            Some(a) if head == Some("apply") => a.get(1).cloned().unwrap_or_else(blank),
            _ => blank(),
        },
        Extract::FunctionArgument => match ops {
            Some(a) if head == Some("apply") => {
                let args = a.get(2).cloned().unwrap_or_else(blank);
                let tuple = args
                    .as_array()
                    .filter(|t| t.first().and_then(Value::as_str) == Some("tuple"));
                match (n.is_nan(), number, tuple) {
                    (true, _, _) => args,
                    (_, Some(1), None) => args,
                    (_, Some(k), Some(t)) => t.get(k).cloned().unwrap_or_else(blank),
                    _ => blank(),
                }
            }
            _ => blank(),
        },
        Extract::NumOperands => match ops {
            Some(a) if head != Some("apply") => Value::from(a.len() as i64 - 1),
            _ => Value::from(1),
        },
        Extract::RecursiveOperands => {
            let mut all = Vec::new();
            operands(&tree, &mut all);
            if all.len() == 1 {
                all.remove(0)
            } else {
                let mut list = vec![Value::String("list".into())];
                list.extend(all);
                Value::Array(list)
            }
        }
    };
    try_from_js(&part).unwrap_or(Expr::Blank)
}

/// Every operand of `tree`, through nested operations, a call whole.
fn operands(tree: &Value, out: &mut Vec<Value>) {
    match tree.as_array() {
        Some(a) if a.first().and_then(Value::as_str) != Some("apply") => {
            for x in &a[1..] {
                operands(x, out);
            }
        }
        _ => out.push(tree.clone()),
    }
}

/// The top operator of `e` as the current core's tree names it (`+`,
/// `apply`, `tuple`); empty for a value with no operation.
pub(crate) fn operator(e: &Expr) -> String {
    match to_js(e) {
        Value::Array(a) => a
            .first()
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        _ => String::new(),
    }
}

/// Every operator [`operator`] may name but one an author names
/// (`f(x)` is `apply`, an unknown operation its own name): the strings a
/// compile interns for an `<extractMathOperator>`, which a tick looks up
/// and never makes (ADR 0053, ADR 0102).
pub(crate) const OPERATORS: &[&str] = &[
    "",
    "+",
    "*",
    "/",
    "^",
    "-",
    "and",
    "or",
    "not",
    "union",
    "intersect",
    "apply",
    "prime",
    "_",
    "tuple",
    "array",
    "list",
    "set",
    "vector",
    "altvector",
    "interval",
    "matrix",
    "ldots",
    "=",
    "ne",
    "<",
    "le",
    ">",
    "ge",
    "lts",
    "gts",
    "in",
    "notin",
    "ni",
    "notni",
    "subset",
    "notsubset",
    "subseteq",
    "notsubseteq",
    "superset",
    "notsuperset",
    "superseteq",
    "notsuperseteq",
    "angle",
    "abs",
    "units",
    "derivative_leibniz",
    "integral",
    "binom",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(t: &str) -> Expr {
        let mut engine = crate::sym::Engine::new();
        let h = engine.parse(t).unwrap();
        engine.expr(h).clone()
    }

    fn js(e: &Expr) -> String {
        to_js(e).to_string()
    }

    #[test]
    fn operands_and_operators_as_the_current_core_reads_them() {
        let e = parse("a+b/c");
        assert_eq!(
            js(&extract(&e, Extract::RecursiveOperands, f64::NAN)),
            r#"["list","a","b","c"]"#
        );
        assert_eq!(js(&extract(&e, Extract::NumOperands, f64::NAN)), "2");
        assert_eq!(js(&extract(&e, Extract::Operand, 2.0)), r#"["/","b","c"]"#);
        assert_eq!(js(&extract(&e, Extract::Operand, 3.0)), r#""＿""#);
        assert_eq!(js(&extract(&e, Extract::Operand, f64::NAN)), r#""＿""#);
        assert_eq!(operator(&e), "+");
        let f = parse("f(x)");
        assert_eq!(
            js(&extract(&f, Extract::RecursiveOperands, f64::NAN)),
            r#"["apply","f","x"]"#
        );
        assert_eq!(js(&extract(&f, Extract::Function, f64::NAN)), r#""f""#);
        assert_eq!(js(&extract(&f, Extract::FunctionArgument, 1.0)), r#""x""#);
        assert_eq!(js(&extract(&f, Extract::FunctionArgument, 2.0)), r#""＿""#);
        assert_eq!(operator(&parse("x")), "");
    }
}
