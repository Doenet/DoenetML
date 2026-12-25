//! A function with no formula, applied: `$$h(x)` in another function's
//! formula, `$h` interpolated, piecewise or not symbolic, whose value at a
//! symbol is no expression. It is held as a marker the engine recognizes
//! wherever it evaluates an expression, as an ODE system's solution is
//! (`super::ode`, ADR 0118): once its input is a number, the marker is the
//! function's value there. Until then it has no formula to show, so what
//! holds one shows as the blank, as the current core's `formula` of a
//! function made of one does.
//!
//! The marker is `appliedFunction(input, f, (lo, hi, lo closed, hi closed,
//! ..))`: `f` the function's expression, or its pieces (its `evalExpr`),
//! in the marker's own variable [`VARIABLE`], which nothing written names,
//! and the numbers its domain's, then its one piece's.

use math_expressions as me;
use me::Expr;
use me::expr::SeqKind;

use super::engine::number;
use super::{Engine, Handle};
use crate::program::{DOMAIN_CELLS, PIECE_CELLS, eval_function};

/// The head of the marker: a function symbol no parse makes.
const HEAD: &str = "appliedFunction";

/// The variable a marker's function is in, a name no document writes: a
/// variable of the function the marker lands in replaces only its input's.
const VARIABLE: &str = "\u{e000}";

/// A marker's input, function, and domain and piece numbers.
fn parts(e: &Expr) -> Option<[&Expr; 3]> {
    let Expr::Apply(head, args) = e else {
        return None;
    };
    match (&**head, &args[..]) {
        (Expr::Sym(s), [input, f, numbers]) if s.name() == HEAD => Some([input, f, numbers]),
        _ => None,
    }
}

/// Whether `e` holds a marker.
pub(crate) fn has(e: &Expr) -> bool {
    e.any_subexpr(&|e| parts(e).is_some())
}

/// `e` as it shows: the blank where it holds a marker.
pub(crate) fn shown(e: &Expr) -> &Expr {
    if has(e) { &Expr::Blank } else { e }
}

/// The function `f` ([`eval_function`]'s cells, one piece) applied to the
/// math `input`: its value where that is a number, NaN where it is blank,
/// else the marker.
pub(crate) fn apply(engine: &mut Engine, f: &[f64], input: Handle) -> Handle {
    let x = engine.evaluate(input, None);
    if !x.is_nan() {
        let mut y = [f64::NAN];
        eval_function(engine, f, &[x], &mut y);
        return engine.num(y[0]);
    }
    let handle = |v: f64| (!v.is_nan()).then(|| Handle::from_value(v));
    let (domain, piece) = f.split_at(DOMAIN_CELLS);
    let var = piece
        .get(1)
        .and_then(|&v| handle(v))
        .and_then(|v| engine.symbol(v));
    let (Some(h), Some(var)) = (piece.first().and_then(|&v| handle(v)), var) else {
        return engine.num(f64::NAN);
    };
    if engine.is_blank(input) || piece.len() != PIECE_CELLS {
        return engine.num(f64::NAN);
    }
    let own = engine.store(Expr::sym(VARIABLE));
    let h = engine.substitute(h, &var, own);
    let numbers = domain.iter().chain(&piece[2..]).map(|&v| number(v));
    let args = vec![
        engine.expr(input).clone(),
        engine.expr(h).clone(),
        Expr::Seq(SeqKind::Tuple, numbers.collect()),
    ];
    engine.store(Expr::Apply(Box::new(Expr::sym(HEAD)), args))
}

/// `e` with each marker whose input is a number, `names` bound to
/// `values`, replaced by the function's value there; none when it holds no
/// marker. One whose input is no number stays.
pub(crate) fn resolved(
    engine: &mut Engine,
    e: &Expr,
    names: &[String],
    values: &[f64],
) -> Option<Expr> {
    if !has(e) {
        return None;
    }
    let mut e = e.clone();
    resolve(engine, &mut e, names, values);
    Some(e)
}

fn resolve(engine: &mut Engine, e: &mut Expr, names: &[String], values: &[f64]) {
    if let Some([input, f, numbers]) = parts(e) {
        // The input may hold one itself (`$$h($$q(x))`).
        let mut input = input.clone();
        resolve(engine, &mut input, names, values);
        let subs = names
            .iter()
            .cloned()
            .zip(values.iter().map(|&v| number(v)))
            .collect();
        let at = engine.store(me::substitute(&me::subscripts_to_strings(&input), &subs));
        let x = engine.evaluate(at, None);
        if x.is_nan() {
            return;
        }
        let Expr::Seq(SeqKind::Tuple, numbers) = numbers else {
            return;
        };
        let numbers: Vec<f64> = numbers.iter().map(real).collect();
        let (domain, piece) = numbers.split_at(DOMAIN_CELLS);
        let (f, var) = (f.clone(), Expr::sym(VARIABLE));
        let mut cells = domain.to_vec();
        cells.push(engine.store(f).to_value());
        cells.push(engine.store(var).to_value());
        cells.extend(piece);
        let mut y = [f64::NAN];
        eval_function(engine, &cells, &[x], &mut y);
        *e = number(y[0]);
        return;
    }
    match e {
        Expr::Add(xs)
        | Expr::Mul(xs)
        | Expr::And(xs)
        | Expr::Or(xs)
        | Expr::Union(xs)
        | Expr::Intersect(xs)
        | Expr::Seq(_, xs)
        | Expr::OtherOp(_, xs)
        | Expr::Apply(_, xs)
        | Expr::Relation { operands: xs, .. } => {
            for x in xs {
                resolve(engine, x, names, values);
            }
        }
        Expr::Div(a, b) | Expr::Pow(a, b) | Expr::Index(a, b) => {
            resolve(engine, a, names, values);
            resolve(engine, b, names, values);
        }
        Expr::Neg(x) | Expr::Not(x) | Expr::Prime(x) => resolve(engine, x, names, values),
        Expr::Interval { endpoints, .. } => {
            resolve(engine, &mut endpoints.0, names, values);
            resolve(engine, &mut endpoints.1, names, values);
        }
        Expr::Matrix(m) => {
            *m = m.map(|x| {
                let mut x = x.clone();
                resolve(engine, &mut x, names, values);
                x
            });
        }
        Expr::Num(_)
        | Expr::Sym(_)
        | Expr::Const(_)
        | Expr::Bool(_)
        | Expr::RootOf { .. }
        | Expr::Blank
        | Expr::Ldots => {}
    }
}

/// The number `e` is, NaN when none.
fn real(e: &Expr) -> f64 {
    match e {
        Expr::Num(n) => n.to_f64(),
        Expr::Const(me::MathConst::Inf) => f64::INFINITY,
        Expr::Const(me::MathConst::NegInf) => f64::NEG_INFINITY,
        _ => f64::NAN,
    }
}
