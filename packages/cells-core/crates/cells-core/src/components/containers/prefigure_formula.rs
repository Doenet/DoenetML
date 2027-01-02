//! Whether PreFigure can evaluate a formula (`doenet-w0170`, CORE-REQUESTS
//! row 187): the check `astToPythonExpression` makes in
//! `utils/src/prefigure/formulaUtils.ts` as it translates a formula to the
//! Python PreFigure evaluates, over the same tree (the engine's, as the JS
//! AST), decided at load from a formula written as text alone.

use serde_json::Value;

/// One-argument functions PreFigure's namespace has under the same name.
const PASS_THROUGH: &[&str] = &[
    "asin", "acos", "atan", "asinh", "acosh", "atanh", "erf", "sin", "cos", "tan", "sec", "csc",
    "cot", "sinh", "cosh", "tanh", "exp", "log", "ln", "log10", "sqrt", "cbrt", "abs", "floor",
    "ceil",
];

/// One-argument functions written as others PreFigure has.
const MAPPED: &[&str] = &[
    "arcsin",
    "arccos",
    "arctan",
    "arcsec",
    "arccsc",
    "arccot",
    "arcsinh",
    "arccosh",
    "arctanh",
    "sech",
    "csch",
    "coth",
    "arcsech",
    "arccsch",
    "arccoth",
    "factorial",
    "round",
];

/// Short spellings of mapped functions.
const ALIASES: &[(&str, &str)] = &[
    ("asec", "arcsec"),
    ("acsc", "arccsc"),
    ("acot", "arccot"),
    ("asech", "arcsech"),
    ("acsch", "arccsch"),
    ("acoth", "arccoth"),
];

/// Functions of several arguments, with how many each takes.
const MULTI: &[(&str, usize, usize)] = &[
    ("atan2", 2, 2),
    ("log", 2, 2),
    ("max", 2, usize::MAX),
    ("min", 2, usize::MAX),
];

/// Functions whose `f^(-1)` is their inverse.
const INVERSES: &[(&str, &str)] = &[
    ("sin", "arcsin"),
    ("cos", "arccos"),
    ("tan", "arctan"),
    ("sec", "arcsec"),
    ("csc", "arccsc"),
    ("cot", "arccot"),
    ("sinh", "arcsinh"),
    ("cosh", "arccosh"),
    ("tanh", "arctanh"),
    ("sech", "arcsech"),
    ("csch", "arccsch"),
    ("coth", "arccoth"),
];

/// What in `text`, a formula written as text, PreFigure can't evaluate,
/// named as the JavaScript converter names it; None when it can, or when
/// the text doesn't parse (an error of its own). `allowed`, when given,
/// are the only free symbols, beside `pi` and `e`, it may use.
/// When `outputs` (a field's function), a tuple is its outputs, each
/// checked alone.
pub(crate) fn unsupported_feature(
    text: &str,
    allowed: Option<&[String]>,
    outputs: bool,
) -> Option<String> {
    let e = crate::compile::ir::lower::engine_parse(text).ok()?;
    let ast = math_expressions::expr::serde::to_js(&e);
    match &ast {
        Value::Array(t) if outputs && t.first().is_some_and(|h| h == "tuple") => {
            t[1..].iter().try_for_each(|x| check(x, allowed)).err()
        }
        _ => check(&ast, allowed).err(),
    }
}

/// Whether the formula `text` has no value for a symbol in it that is none
/// of `allowed` and no constant (#5700): no graph draws it, so there is
/// nothing PreFigure can't do to warn of. The name of an applied function
/// is not such a symbol, nor is `i`, as `hasUnknownSymbol` has it in the
/// JavaScript converter.
pub(crate) fn has_no_value(text: &str, allowed: &[String]) -> bool {
    crate::compile::ir::lower::engine_parse(text)
        .is_ok_and(|e| unknown_symbol(&math_expressions::expr::serde::to_js(&e), allowed))
}

fn unknown_symbol(ast: &Value, allowed: &[String]) -> bool {
    if let Some(name) = symbol_name(ast) {
        return !matches!(name.as_str(), "pi" | "e" | "i") && !allowed.contains(&name);
    }
    let Value::Array(a) = ast else {
        return false;
    };
    let any = |of: &[Value]| of.iter().any(|x| unknown_symbol(x, allowed));
    match &a[..] {
        // `sin^2(x)` and `log_b(x)` have an operand beside the name.
        [head, f, args @ ..] if head == "apply" => {
            any(args) || matches!(f, Value::Array(f) if f.len() > 2 && any(&f[2..]))
        }
        [_, operands @ ..] => any(operands),
        [] => false,
    }
}

type Check = std::result::Result<(), String>;

fn symbol_name(ast: &Value) -> Option<String> {
    match ast {
        Value::String(s) => {
            let mut cs = s.chars();
            (cs.next().is_some_and(|c| c.is_ascii_alphabetic())
                && cs.all(|c| c.is_ascii_alphanumeric()))
            .then(|| s.clone())
        }
        Value::Array(a) if a.len() == 3 && a[0] == "_" => {
            let base = symbol_name(&a[1])?;
            match &a[2] {
                Value::Number(n) if n.as_u64().is_some() => Some(format!("{base}_{n}")),
                Value::String(s)
                    if !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric()) =>
                {
                    Some(format!("{base}_{s}"))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn describe(ast: &Value) -> String {
    match ast {
        Value::Array(a) => a.first().map_or_else(String::new, |h| match h {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        }),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn check(ast: &Value, allowed: Option<&[String]>) -> Check {
    if let Value::Number(n) = ast {
        return match n.as_f64() {
            Some(v) if v.is_nan() => Err("NaN".into()),
            _ => Ok(()),
        };
    }
    if let Some(name) = symbol_name(ast) {
        if name == "pi" || name == "e" {
            return Ok(());
        }
        if allowed.is_some_and(|a| !a.contains(&name)) {
            return Err(name);
        }
        return Ok(());
    }
    let Value::Array(a) = ast else {
        return Err(describe(ast));
    };
    if a.len() < 2 {
        return Err(describe(ast));
    }
    let operands = &a[1..];
    match a[0].as_str() {
        Some("+" | "*") => operands.iter().try_for_each(|x| check(x, allowed)),
        Some("-") if operands.len() == 1 => check(&operands[0], allowed),
        Some("/" | "^") if operands.len() == 2 => {
            operands.iter().try_for_each(|x| check(x, allowed))
        }
        Some(op @ ("-" | "/" | "^")) => Err(op.into()),
        Some("apply") if operands.len() == 2 => apply(&operands[0], &operands[1], allowed),
        Some("apply") => Err("apply".into()),
        _ => Err(describe(ast)),
    }
}

fn apply(f: &Value, arg: &Value, allowed: Option<&[String]>) -> Check {
    // `sin^2(x)` and `sin^(-1)(x)`.
    if let Value::Array(p) = f
        && p.len() == 3
        && p[0] == "^"
        && let Value::String(name) = &p[1]
    {
        if p[2].as_f64() == Some(-1.0)
            && let Some((_, inverse)) = INVERSES.iter().find(|(n, _)| n == name)
        {
            return apply(&Value::String((*inverse).into()), arg, allowed);
        }
        apply(&p[1], arg, allowed)?;
        return check(&p[2], allowed);
    }
    // `log_b(x)`.
    if let Value::Array(p) = f
        && p.len() == 3
        && p[0] == "_"
        && p[1] == "log"
    {
        check(&p[2], allowed)?;
        return check(arg, allowed);
    }
    let Value::String(name) = f else {
        return Err(describe(f));
    };
    if let Value::Array(t) = arg
        && t.first().is_some_and(|h| h == "tuple")
    {
        let args = &t[1..];
        if name == "round" && args.len() == 2 {
            let places = args[1].as_f64();
            if !places.is_some_and(|p| p.fract() == 0.0 && (0.0..=15.0).contains(&p)) {
                return Err("round".into());
            }
            return check(&args[0], allowed);
        }
        let fits = MULTI
            .iter()
            .any(|&(m, lo, hi)| m == name && (lo..=hi).contains(&args.len()));
        if !fits {
            return Err(name.clone());
        }
        return args.iter().try_for_each(|x| check(x, allowed));
    }
    let resolved = ALIASES
        .iter()
        .find(|(a, _)| a == name)
        .map_or(name.as_str(), |(_, m)| m);
    check(arg, allowed)?;
    if MAPPED.contains(&resolved) || PASS_THROUGH.contains(&resolved) {
        Ok(())
    } else {
        Err(name.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::{has_no_value, unsupported_feature};

    #[test]
    fn a_formula_with_another_symbol_has_no_value() {
        let x = ["x".to_string()];
        for text in ["k x", "sin(k)", "sin^k(x)", "sign(x) + k_1"] {
            assert!(has_no_value(text, &x), "{text}");
        }
        for text in ["sign(x)", "pi x + e", "log_2(x)", "sin^2(x)"] {
            assert!(!has_no_value(text, &x), "{text}");
        }
        assert!(!has_no_value("lambda^2", &["lambda".to_string()]));
    }

    #[test]
    fn what_prefigure_cant_evaluate() {
        let x = ["x".to_string()];
        for (text, feature) in [
            ("x^2 + sin(x)", None),
            ("arcsec(x) + sqrt(x)/3", None),
            ("e^x - pi", None),
            ("log(x, 2) + max(x, 1, 2)", None),
            ("round(x, 2)", None),
            ("x + a", Some("a")),
            ("gcd(x, 2)", Some("gcd")),
            ("round(x, 20)", Some("round")),
            ("sin^2(x)", None),
        ] {
            assert_eq!(
                unsupported_feature(text, Some(&x), false).as_deref(),
                feature,
                "{text}"
            );
        }
    }
}
