//! A function with no formula, applied: `$$h(x)` in another function's
//! formula, `$h` interpolated, piecewise or not symbolic, whose value at a
//! symbol is no expression. It is held as a marker the engine recognizes
//! wherever it evaluates an expression, as an ODE system's solution is
//! (`super::ode`, ADR 0118): once its input is a number, the marker is the
//! function's value there. Until then it has no formula, so what holds one
//! shows as the blank, as the current core's `formula` of a function made
//! of one does. A function with a formula on a domain with an end is held
//! so too: its formula shows, and it is the blank outside its domain.
//!
//! Only a function's `evalExpr` holds a marker: its `expr`, which is
//! shown, compared and differentiated, is that as it [`shown`].
//!
//! The marker is `appliedFunction(input, f, (lo, hi, lo closed, hi closed,
//! .., symbolic))`: `f` the function's expression, or its pieces (its `evalExpr`),
//! in the marker's own variable [`VARIABLE`], which nothing written names,
//! and the numbers its domain's, then its one piece's, then 1 where it has
//! a formula.

use std::collections::HashMap;

use math_expressions as me;
use me::Expr;
use me::expr::SeqKind;

use super::engine::number;
use super::extrema::real_at;
use super::{Engine, Handle};
use crate::program::{DOMAIN_CELLS, PIECE_CELLS, eval_function, in_domain};

/// The head of the marker: a function symbol no parse makes.
const HEAD: &str = "appliedFunction";

/// The head of the marker of a formula that holds only where an input is in
/// its domain: `appliedWithin(input, e, (lo, hi, lo closed, hi closed))` is
/// `e` there, and the blank elsewhere. One of a function of several
/// variables, its formula at its inputs, is in one for each input that is
/// no number yet and whose domain has an end (#4843).
const WITHIN: &str = "appliedWithin";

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

/// The input, formula and domain of a marker of a formula in its domain.
fn within_parts(e: &Expr) -> Option<[&Expr; 3]> {
    let Expr::Apply(head, args) = e else {
        return None;
    };
    match (&**head, &args[..]) {
        (Expr::Sym(s), [input, e, domain]) if s.name() == WITHIN => Some([input, e, domain]),
        _ => None,
    }
}

/// Whether `e` holds a marker.
pub(crate) fn has(e: &Expr) -> bool {
    e.any_subexpr(&|e| parts(e).is_some() || within_parts(e).is_some())
}

/// The function `f` of a marker, `input` in the place of its variable. A
/// marker in it has a function in a variable of its own of that name, which
/// stays.
fn at_input(f: &Expr, input: &Expr) -> Expr {
    fn put(e: &mut Expr, input: &Expr) {
        match e {
            Expr::Sym(s) if s.name() == VARIABLE => *e = input.clone(),
            _ if parts(e).is_some() => {
                if let Expr::Apply(_, args) = e {
                    put(&mut args[0], input);
                }
            }
            _ => each_child(e, &mut |x| put(x, input)),
        }
    }
    if !has(f) {
        let subs = std::iter::once((VARIABLE.to_string(), input.clone())).collect();
        return me::substitute(f, &subs);
    }
    let mut f = f.clone();
    put(&mut f, input);
    f
}

/// The formula `h` of a function of several variables at `inputs`, math
/// each, as another formula reads it: the blank where one that is a number
/// is outside its domain, of those `domains` packs ([`DOMAIN_CELLS`] each),
/// and in a marker of each that is no number yet.
pub(crate) fn within(engine: &mut Engine, h: Handle, domains: f64, inputs: &[f64]) -> Handle {
    let handle = |v: f64| (!v.is_nan()).then(|| Handle::from_value(v));
    let domains = handle(domains)
        .and_then(|d| engine.numbers(d))
        .filter(|d| d.len() == DOMAIN_CELLS * inputs.len());
    let Some(domains) = domains else {
        return h;
    };
    if engine.is_blank(h) {
        return h;
    }
    let mut e = h;
    for (domain, &input) in domains.as_chunks::<DOMAIN_CELLS>().0.iter().zip(inputs) {
        let Some(input) = handle(input).filter(|&i| !engine.is_blank(i)) else {
            return h;
        };
        if domain[0] == f64::NEG_INFINITY && domain[1] == f64::INFINITY {
            continue;
        }
        let x = engine.evaluate(input, None);
        if !x.is_nan() {
            if in_domain(x, domain, false) {
                continue;
            }
            return engine.blank();
        }
        let args = vec![
            engine.expr(input).clone(),
            engine.expr(e).clone(),
            Expr::Seq(SeqKind::Tuple, domain.iter().map(|&v| number(v)).collect()),
        ];
        e = engine.store(Expr::Apply(Box::new(Expr::sym(WITHIN)), args));
    }
    e
}

/// `e` as it shows: a function with a formula applied is its formula at the
/// input, and one with none makes the whole the blank. An ODE system's
/// solution alone is 0, as the current core's numerical function shows.
pub(crate) fn shown(engine: &mut Engine, h: Handle) -> Handle {
    let e = engine.expr(h);
    if super::ode::of(e).is_some() {
        return engine.store(Expr::Num(me::Number::Int(0)));
    }
    if !has(e) {
        return h;
    }
    match formula(&e.clone()) {
        Some(e) => engine.store(e),
        None => engine.blank(),
    }
}

/// `h` with each marker its function's expression at its input, whether or
/// not the function shows one: what tells how many outputs a formula that
/// applies functions has, each as many as its own (function.outputs,
/// #5834).
pub(crate) fn written_out(engine: &mut Engine, h: Handle) -> Handle {
    let e = engine.expr(h);
    if !has(e) {
        return h;
    }
    match at_inputs(&e.clone(), &|_| true) {
        Some(e) => engine.store(e),
        None => h,
    }
}

/// `e` with each marker its function's formula at its input; none when a
/// function has no formula.
pub(crate) fn formula(e: &Expr) -> Option<Expr> {
    at_inputs(e, &is_symbolic)
}

/// `e` with each marker its function's expression at its input; none when
/// `takes` holds of a marker's numbers no.
fn at_inputs(e: &Expr, takes: &dyn Fn(&Expr) -> bool) -> Option<Expr> {
    if super::ode::of(e).is_some() {
        return None;
    }
    if let Some([input, f, numbers]) = parts(e) {
        if !takes(numbers) {
            return None;
        }
        let (input, f) = (at_inputs(input, takes)?, at_inputs(f, takes)?);
        return Some(at_input(&f, &input));
    }
    if let Some([_, f, _]) = within_parts(e) {
        return at_inputs(f, takes);
    }
    let mut e = e.clone();
    let mut has_formula = true;
    each_child(&mut e, &mut |x| match at_inputs(x, takes) {
        Some(f) => *x = f,
        None => has_formula = false,
    });
    has_formula.then_some(e)
}

/// Whether a marker's numbers say its function has a formula.
fn is_symbolic(numbers: &Expr) -> bool {
    matches!(numbers, Expr::Seq(SeqKind::Tuple, xs) if xs.last().map(real) == Some(1.0))
}

/// The function `f` ([`eval_function`]'s cells, one piece) applied to the
/// math `input`: its value where that is a number, a blank where it is
/// blank, else the marker. When `symbolic`, a function with a formula, `at` is
/// that formula at the input, which is what this is unless its domain, or
/// that of a function in it, has an end.
pub(crate) fn apply(
    engine: &mut Engine,
    f: &[f64],
    input: Handle,
    symbolic: Option<Handle>,
) -> Handle {
    let handle = |v: f64| (!v.is_nan()).then(|| Handle::from_value(v));
    let (domain, piece) = f.split_at(DOMAIN_CELLS);
    let h = piece.first().and_then(|&v| handle(v));
    let x = engine.evaluate(input, None);
    // An ODE system's solution has no formula.
    let symbolic = symbolic.filter(|_| h.is_none_or(|h| super::ode::of(engine.expr(h)).is_none()));
    if let Some(at) = symbolic {
        let whole = domain[0] == f64::NEG_INFINITY && domain[1] == f64::INFINITY;
        if !x.is_nan() || h.is_none_or(|h| whole && !has(engine.expr(h))) {
            return at;
        }
    } else if engine.is_blank(input) {
        // Computed from a blank, a blank (VALUES-2.3).
        return engine.blank();
    } else if !x.is_nan() {
        return value_at(engine, f, x);
    }
    let var = piece
        .get(1)
        .and_then(|&v| handle(v))
        .and_then(|v| engine.symbol(v));
    let (Some(h), Some(var)) = (h, var) else {
        return engine.num(f64::NAN);
    };
    if engine.is_blank(input) || piece.len() != PIECE_CELLS {
        return symbolic.unwrap_or_else(|| engine.num(f64::NAN));
    }
    let own = engine.store(Expr::sym(VARIABLE));
    let h = engine.substitute(h, &var, own);
    let mut numbers: Vec<Expr> = (domain.iter().chain(&piece[2..]))
        .map(|&v| number(v))
        .collect();
    numbers.push(number(if symbolic.is_some() { 1.0 } else { 0.0 }));
    let args = vec![
        engine.expr(input).clone(),
        engine.expr(h).clone(),
        Expr::Seq(SeqKind::Tuple, numbers),
    ];
    engine.store(Expr::Apply(Box::new(Expr::sym(HEAD)), args))
}

/// An ODE system's solution `h` as another formula holds it, applied to the
/// variable `var` of the function that is made of it, or as it shows with
/// none; any other expression as it is. The solution's own marker is the
/// whole of a function's value, and has none within a formula.
pub(crate) fn solution(engine: &mut Engine, h: Handle, var: Option<Handle>) -> Handle {
    if super::ode::of(engine.expr(h)).is_none() {
        return h;
    }
    let Some(var) = var else {
        return shown(engine, h);
    };
    let whole = [f64::NEG_INFINITY, f64::INFINITY, 0.0, 0.0];
    let mut f = whole.to_vec();
    f.extend([h.to_value(), var.to_value()]);
    f.extend(whole);
    apply(engine, &f, var, None)
}

/// The value at the number `x` of the function `f` ([`eval_function`]'s
/// cells, one piece), which has no formula to show: a number, the blank
/// outside its domain (#5268), and a tuple of numbers where its expression
/// is one (#5834).
fn value_at(engine: &mut Engine, f: &[f64], x: f64) -> Handle {
    let (domain, piece) = f.split_at(DOMAIN_CELLS);
    let handle = |v: f64| (!v.is_nan()).then(|| Handle::from_value(v));
    if let [h, var, ..] = piece
        && let (Some(h), Some(var)) = (handle(*h), handle(*var))
        && engine.gives_entries(h)
        && let Some(var) = engine.symbol(var)
    {
        return match in_domain(x, domain, false) {
            true => engine.evaluate_all(h, &[var], &[x]),
            false => engine.blank(),
        };
    }
    let mut y = [f64::NAN];
    eval_function(engine, f, &[x], &mut y);
    engine.value(y[0])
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
    // An input, which may hold a marker itself (`$$h($$q(x))`).
    let input_at = |engine: &mut Engine, input: &Expr| {
        let mut input = input.clone();
        resolve(engine, &mut input, names, values);
        let subs = names
            .iter()
            .cloned()
            .zip(values.iter().map(|&v| number(v)))
            .collect();
        let at = engine.store(me::substitute(&me::subscripts_to_strings(&input), &subs));
        (at, engine.evaluate(at, None))
    };
    if let Some([input, f, domain]) = within_parts(e) {
        let (_, x) = input_at(engine, input);
        if x.is_nan() {
            return;
        }
        *e = match in_domain(x, &numbers_of(domain), false) {
            true => f.clone(),
            false => Expr::Blank,
        };
        resolve(engine, e, names, values);
        return;
    }
    if let Some([input, f, marker]) = parts(e) {
        let (at, x) = input_at(engine, input);
        if x.is_nan() {
            return;
        }
        let numbers = numbers_of(marker);
        if numbers.len() < DOMAIN_CELLS + PIECE_CELLS - 2 {
            return;
        }
        let (domain, piece) = numbers.split_at(DOMAIN_CELLS);
        let piece = &piece[..PIECE_CELLS - 2];
        // One with a formula is it at the number, as an evaluation of it
        // in math is, and the blank outside its domain.
        if is_symbolic(marker) {
            *e = if in_domain(x, domain, false) {
                let mut f = at_input(f, engine.expr(at));
                resolve(engine, &mut f, &[], &[]);
                f
            } else {
                Expr::Blank
            };
            return;
        }
        let (f, var) = (f.clone(), Expr::sym(VARIABLE));
        let mut cells = domain.to_vec();
        cells.push(engine.store(f).to_value());
        cells.push(engine.store(var).to_value());
        cells.extend(piece);
        let y = value_at(engine, &cells, x);
        *e = engine.expr(y).clone();
        return;
    }
    each_child(e, &mut |x| resolve(engine, x, names, values));
}

/// Each expression right under `e`, given to `f`.
fn each_child(e: &mut Expr, f: &mut dyn FnMut(&mut Expr)) {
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
        | Expr::Relation { operands: xs, .. } => xs.iter_mut().for_each(f),
        Expr::Div(a, b) | Expr::Pow(a, b) | Expr::Index(a, b) => {
            f(a);
            f(b);
        }
        Expr::Neg(x) | Expr::Not(x) | Expr::Prime(x) => f(x),
        Expr::Interval { endpoints, .. } => {
            f(&mut endpoints.0);
            f(&mut endpoints.1);
        }
        Expr::Matrix(m) => {
            *m = m.map(|x| {
                let mut x = x.clone();
                f(&mut x);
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

/// The value of `e`, which holds a marker, at `var` = `x`, read without the
/// engine, for a search that asks for thousands; none for an expression
/// this does not read, which the engine evaluates.
pub(crate) fn value(e: &Expr, var: &str, x: f64) -> Option<f64> {
    let at = |e: &Expr| value(e, var, x);
    let one = |e: &Expr| real_at(e, &mut HashMap::new(), var, x);
    if let Some([input, f, domain]) = within_parts(e) {
        return match in_domain(at(input)?, &numbers_of(domain), false) {
            true => at(f),
            false => Some(f64::NAN),
        };
    }
    if let Some([input, f, numbers]) = parts(e) {
        let x = at(input)?;
        let numbers = numbers_of(numbers);
        if numbers.len() < DOMAIN_CELLS + PIECE_CELLS - 2 {
            return None;
        }
        let (domain, piece) = numbers.split_at(DOMAIN_CELLS);
        return if in_domain(x, domain, false) && in_domain(x, piece, true) {
            pieces_value(f, x)
        } else {
            Some(f64::NAN)
        };
    }
    if !has(e) {
        return Some(one(e));
    }
    let operand = |e: &Expr| at(e).map(number);
    Some(match e {
        Expr::Add(xs) => xs.iter().map(at).sum::<Option<f64>>()?,
        Expr::Mul(xs) => xs.iter().map(at).product::<Option<f64>>()?,
        Expr::Div(a, b) => at(a)? / at(b)?,
        Expr::Neg(a) => -at(a)?,
        Expr::Pow(a, b) => one(&Expr::Pow(Box::new(operand(a)?), Box::new(operand(b)?))),
        Expr::Apply(head, args) if args.len() == 1 => {
            one(&Expr::Apply(head.clone(), vec![operand(&args[0])?]))
        }
        _ => return None,
    })
}

/// The value at `x` of a marker's function `f`: its expression's, or that
/// of the first of its pieces (`program::spline_pieces`) that holds `x`.
fn pieces_value(f: &Expr, x: f64) -> Option<f64> {
    let Expr::Seq(SeqKind::List, pieces) = f else {
        return value(f, VARIABLE, x);
    };
    for piece in pieces {
        let Expr::Seq(SeqKind::Tuple, piece) = piece else {
            return None;
        };
        let [f, domain @ ..] = &piece[..] else {
            return None;
        };
        // After the domain, maybe the `xScale` its extrema are sought to.
        let domain: Vec<f64> = domain.iter().take(DOMAIN_CELLS).map(real).collect();
        if domain.len() != DOMAIN_CELLS {
            return None;
        }
        if in_domain(x, &domain, true) {
            return pieces_value(f, x);
        }
    }
    Some(f64::NAN)
}

/// The numbers a marker holds: its domain's, and its piece's.
fn numbers_of(e: &Expr) -> Vec<f64> {
    match e {
        Expr::Seq(SeqKind::Tuple, xs) => xs.iter().map(real).collect(),
        _ => Vec::new(),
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
