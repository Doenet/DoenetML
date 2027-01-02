//! `<hasSameFactoring>`: whether two maths are equal and factored alike,
//! as the current core's `HasSameFactoring.js` decides it, on its math
//! tree (the JavaScript AST): equal as an answer compares them; then,
//! each without a leading minus (and, by default, without a division by a
//! constant), their positive integer powers written out as products, both
//! products or neither; then as many linear and as many quadratic factors
//! in the variable among the factors that are not constants, or, by the
//! flags, the same monomial factor in front, or factors equal up to sign.

use math_expressions as me;
use me::Expr;
use me::expr::serde::{to_js, try_from_js};
use serde_json::Value;

use super::compare::{CompareOpts, check_equality};

/// How strictly a `<hasSameFactoring>` compares, by its attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct FactoringOpts {
    /// `restrictDivision`: a division by a constant is a factor.
    pub restrict_division: bool,
    /// `monomialFactorMustMatch`: the constant factor in front must match.
    pub monomial_must_match: bool,
    /// `allowOnlySignDifferences`: the factors equal up to sign.
    pub only_sign_differences: bool,
    /// `allowedErrorInNumbers`, its bits (0 for exact): how far numbers
    /// may differ where the two are first compared, and where their
    /// signs are (as the current core's).
    pub allowed_error_bits: u64,
    /// `allowedErrorIsAbsolute`.
    pub error_is_absolute: bool,
    /// `includeErrorInNumberExponents`.
    pub error_in_exponents: bool,
    /// `numSignErrorsMatched`: how many sign errors the first comparison
    /// forgives, as the current core's.
    pub sign_errors: u8,
    /// Whether the three strictness flags are read from the operator's
    /// inputs, as one is written as a reference (#5710).
    pub flags_from_args: bool,
}

/// Whether `a` and `b` have the same factoring in the variable `var`.
pub(crate) fn same_factoring(a: &Expr, b: &Expr, var: &str, opts: FactoringOpts) -> bool {
    let eq = me::EqOptions::default();
    let within_error = CompareOpts {
        allowed_error_bits: Some(f64::from_bits(opts.allowed_error_bits))
            .filter(|&e| e > 0.0)
            .and_then(super::compare::error_bits),
        error_is_absolute: opts.error_is_absolute,
        error_in_exponents: opts.error_in_exponents,
        sign_errors: opts.sign_errors,
        ..CompareOpts::default()
    };
    if check_equality(a, b, within_error, &eq) != 1.0 {
        return false;
    }
    let (mut t1, mut t2) = (unminus(to_js(a)), unminus(to_js(b)));
    if !opts.restrict_division && !opts.monomial_must_match && !opts.only_sign_differences {
        t1 = undivide(t1, var);
        t2 = undivide(t2, var);
    }
    let (t1, t2) = (expand_powers(t1), expand_powers(t2));
    let (f1, f2) = match (product(&t1), product(&t2)) {
        (Some(f1), Some(f2)) => (f1, f2),
        // With an attribute, a math over a number is not a product, but is
        // still looked into: no attribute allows what is refused without
        // one (hasSameFactoring.strictness, #5732).
        (None, None) => {
            let (u1, u2) = (undivide(t1, var), undivide(t2, var));
            let (u1, u2) = (expand_powers(u1), expand_powers(u2));
            return match (product(&u1), product(&u2)) {
                (Some(f1), Some(f2)) => {
                    same_degrees(f1, f2, var)
                        && (!opts.only_sign_differences || same_but_for_signs(&u1, &u2, opts))
                }
                (None, None) => true,
                _ => false,
            };
        }
        _ => return false,
    };
    if opts.monomial_must_match || opts.only_sign_differences {
        let (m1, m2) = (monomial(f1, var), monomial(f2, var));
        let negated = Expr::Neg(Box::new(m2.clone()));
        let equal = |x: &Expr, y: &Expr| check_equality(x, y, CompareOpts::default(), &eq) == 1.0;
        if !equal(&m1, &m2) && !equal(&m1, &negated) {
            return false;
        }
    }
    if opts.only_sign_differences {
        return same_but_for_signs(&t1, &t2, opts);
    }
    same_degrees(f1, f2, var)
}

/// Whether two products have equal factors, but for their signs.
fn same_but_for_signs(t1: &Value, t2: &Value, opts: FactoringOpts) -> bool {
    match (normalize_signs(t1), normalize_signs(t2)) {
        (Some(n1), Some(n2)) => me::equals_syntactic(
            &n1,
            &n2,
            &me::EqOptions {
                allowed_error_in_numbers: f64::from_bits(opts.allowed_error_bits),
                allowed_error_is_absolute: opts.error_is_absolute,
                include_error_in_number_exponents: opts.error_in_exponents,
                ..me::EqOptions::default()
            },
        ),
        _ => false,
    }
}

/// Whether two products have as many linear and as many quadratic factors
/// in `var`, and no other, among those that are not constants.
fn same_degrees(f1: &[Value], f2: &[Value], var: &str) -> bool {
    let degrees = |factors: &[Value]| -> Option<(usize, usize)> {
        let (mut linear, mut quadratic) = (0, 0);
        for f in factors.iter().filter(|f| num_variables(f, var) > 0) {
            let e = me::subscripts_to_strings(&try_from_js(f).ok()?);
            let d2 = me::simplify(&me::derivative(&me::derivative(&e, var), var));
            if to_js(&d2) == 0 {
                linear += 1;
            } else if variables(&d2, var) == 0 {
                quadratic += 1;
            } else {
                return None;
            }
        }
        Some((linear, quadratic))
    };
    let count = |fs: &[Value]| fs.iter().filter(|f| num_variables(f, var) > 0).count();
    if count(f1) != count(f2) {
        return false;
    }
    match (degrees(f1), degrees(f2)) {
        (Some(d1), Some(d2)) => d1 == d2,
        _ => false,
    }
}

/// The operator a tree applies.
fn head(t: &Value) -> Option<&str> {
    t.as_array()?.first()?.as_str()
}

/// `t` without a leading unary minus.
fn unminus(t: Value) -> Value {
    match t.as_array() {
        Some(a) if a.len() == 2 && head(&t) == Some("-") => a[1].clone(),
        _ => t,
    }
}

/// `t` without a division by a constant, and then without a leading
/// minus.
fn undivide(t: Value, var: &str) -> Value {
    match t.as_array() {
        Some(a) if a.len() == 3 && head(&t) == Some("/") && num_variables(&a[2], var) == 0 => {
            unminus(a[1].clone())
        }
        _ => t,
    }
}

/// How many variables the tree holds: `pi`, `e` and `i` are numbers, as
/// `sqrt(2)` is (hasSameFactoring.value, #5984), but where one is `var`.
fn num_variables(t: &Value, var: &str) -> usize {
    try_from_js(t).map_or(0, |e| variables(&e, var))
}

/// How many variables `e` holds, as [`num_variables`] counts them.
fn variables(e: &Expr, var: &str) -> usize {
    (me::variables(e).iter())
        .filter(|v| {
            let name: &str = v.as_ref();
            name == var || !matches!(name, "pi" | "e" | "i")
        })
        .count()
}

/// The factors of a product.
fn product(t: &Value) -> Option<&[Value]> {
    match t.as_array() {
        Some(a) if head(t) == Some("*") => Some(&a[1..]),
        _ => None,
    }
}

/// A positive integer power of `t`, or of a factor of `t`, written out as
/// a product of its base (`expandPositiveIntegerPowers`), or of its base's
/// factors where that is a product (#5733).
fn expand_powers(t: Value) -> Value {
    let repeated = |f: &Value| -> Option<Vec<Value>> {
        let a = f.as_array()?;
        if head(f) != Some("^") || a.len() != 3 {
            return None;
        }
        let n = a[2].as_f64()?;
        (n.fract() == 0.0 && n > 0.0 && n <= 64.0).then(|| match product(&a[1]) {
            Some(fs) => vec![fs; n as usize].concat(),
            None => vec![a[1].clone(); n as usize],
        })
    };
    let t = match repeated(&t) {
        Some(fs) => star(fs),
        None => t,
    };
    match product(&t) {
        Some(fs) => star(
            fs.iter()
                .flat_map(|f| repeated(f).unwrap_or_else(|| vec![f.clone()]))
                .collect(),
        ),
        None => t,
    }
}

/// The product of `factors`.
fn star(factors: Vec<Value>) -> Value {
    let mut a = vec![Value::from("*")];
    a.extend(factors);
    Value::Array(a)
}

/// The constant factors in front of a product, before its first factor
/// with a variable (a variable alone, or with a minus sign, counts as
/// constant here, as in the current core's `findMonomialFromFactors`); the blank when constant
/// factors stand apart.
fn monomial(factors: &[Value], var: &str) -> Expr {
    let mut found: Vec<Value> = Vec::new();
    let mut inside = false;
    for f in factors {
        let alone = unminus(f.clone()).is_string();
        if alone || num_variables(f, var) == 0 {
            if !inside {
                if !found.is_empty() {
                    return Expr::Blank;
                }
                inside = true;
            }
            found.push(f.clone());
        } else {
            inside = false;
        }
    }
    let tree = match found.len() {
        0 => Value::from(1),
        1 => found.remove(0),
        _ => star(found),
    };
    try_from_js(&tree).unwrap_or(Expr::Blank)
}

/// The product `t`, each factor simplified and its sign made positive: a
/// negative number's, a negated factor's, and that of a product or a sum
/// whose first term is negative (`normalizeFactorSigns`). The factors are
/// looked at before the product is simplified, which would write equal
/// ones as a power (#5732).
fn normalize_signs(t: &Value) -> Option<Expr> {
    let simplified = |t: &Value| Some(me::simplify(&try_from_js(t).ok()?));
    let mut out = Vec::new();
    for f in product(t)? {
        let f = to_js(&simplified(f)?);
        out.push(if let Some(x) = f.as_f64() {
            Value::from(x.abs())
        } else if head(&f) == Some("-") {
            unminus(f)
        } else if first_term_negative(&f) || head(&f) == Some("+") && first_term_negative(&f[1]) {
            to_js(&simplified(&Value::Array(vec![Value::from("-"), f]))?)
        } else {
            f
        });
    }
    simplified(&star(out))
}

/// Whether a sum's first term is written negative: a negative number, a
/// negation, or a product whose first factor is one.
fn first_term_negative(term: &Value) -> bool {
    if let Some(x) = term.as_f64() {
        return x < 0.0;
    }
    match head(term) {
        Some("-") => true,
        Some("*") => {
            let first = &term[1];
            first.as_f64().is_some_and(|x| x < 0.0) || head(first) == Some("-")
        }
        _ => false,
    }
}
