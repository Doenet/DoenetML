//! The symbolic engine: math-expressions-rs, linked natively. Each handle is
//! one boxed [`Expr`] tree. An expression equal to one the engine holds gets
//! that one's handle, so an expression made again neither reads as a change
//! nor grows the engine. Handles stay valid for the life of the engine. Cell
//! leaves are symbols named `cellN<i>` (numeric) or `cellM<i>` (math).

use crate::order::InOrder as _;
use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};

use math_expressions as me;
use me::{EqOptions, Expr, LatexOpts, Number, TextOpts, TextToAst, TextToAstOptions};

use super::compare::CompareOpts;
use super::{Connective, Handle, Leaf, Relations, Shape, Tree};

use crate::program::{MatrixBy, Reduction};

/// The symbolic engine: every math expression a document holds, by handle, and
/// the operations on them.
pub struct Engine {
    exprs: Vec<Expr>,
    /// Cell leaves of each expression used as a template, (cell, is math),
    /// found on first use.
    leaves: crate::fx::HashMap<Handle, Vec<(u32, bool)>>,
    /// The handle of each stored expression by its hash, the first stored
    /// when two collide.
    index: crate::fx::HashMap<u64, Handle>,
    hasher: RandomState,
    parser: TextToAst,
    eq: EqOptions,
    /// The ODE systems integrated so far (`<odeSystem>`, ADR 0118).
    odes: super::ode::Cache,
    /// What the inputs of each operator of more than a kinds mask holds
    /// hold, each once ([`Engine::keep_kinds`]).
    wide_kinds: Vec<crate::program::texts::Kinds>,
    /// What reclaims the handles nothing holds (ADR 0142).
    reclaim: Reclaim,
    /// The words a piecewise expression's cases are written with, `if`,
    /// `or` and `otherwise`, in the document's language, where that isn't
    /// English (#5573).
    piecewise_words: Option<std::sync::Arc<[String; 3]>>,
    /// The document's words, where its language isn't English: the
    /// chemistry tags' names read them (#5573).
    words: Option<std::sync::Arc<crate::Words>>,
}

/// The state of reclaiming handles (ADR 0142): every handle below
/// `permanent`, made by a build, is kept; one above it that no root holds
/// is freed at a quiet point and its slot reused.
#[derive(Clone, Default)]
struct Reclaim {
    /// The handles below are kept for good: the engine's length when the
    /// last build ended.
    permanent: usize,
    /// Freed slots, reused by `push`.
    free: Vec<u32>,
    /// Handles made outside a tick (a parse the host requests later),
    /// held through the next reclaim.
    pinned: Vec<u32>,
    /// Whether a tick is running: what it makes needs no pin.
    in_tick: bool,
    /// Whether a build has ended: before, during a load, everything made
    /// becomes permanent, and nothing is pinned.
    armed: bool,
    /// How many handles above `permanent` were live after the last
    /// reclaim, which sets when the next runs.
    live: usize,
    /// For tests: reclaim at every quiet point, and leave a freed slot
    /// poisoned rather than reuse it, so a handle a root misses shows.
    stress: bool,
}

/// The expression a freed slot holds under stress: what a handle no root
/// held reads as.
pub(crate) const RECLAIMED: &str = "reclaimed_handle";

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for Engine {
    /// The parser is rebuilt rather than copied.
    fn clone(&self) -> Self {
        Engine {
            exprs: self.exprs.clone(),
            leaves: self.leaves.clone(),
            index: self.index.clone(),
            hasher: self.hasher.clone(),
            parser: parser(),
            eq: self.eq.clone(),
            odes: self.odes.clone(),
            wide_kinds: self.wide_kinds.clone(),
            reclaim: self.reclaim.clone(),
            piecewise_words: self.piecewise_words.clone(),
            words: self.words.clone(),
        }
    }
}

impl std::fmt::Debug for Engine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Engine({} expressions)", self.exprs.len())
    }
}

/// The math engine's resource limits for a document's math: the crate's
/// defaults, tightened where an author's text could otherwise take seconds
/// or gigabytes to fold exactly what no cell can hold (fuzz crashes,
/// #3282). A cell is an `f64`: `170!` is the largest factorial it holds, and
/// an integer power past `2^1024` is not a number either; 4096 bits leaves
/// a margin for exact display. `7777!` and `1^41^5^7` stay unfolded
/// expressions, as the crate leaves any past its bounds. The digits of a
/// constant are certified in 2048 bits at most, which reach past the largest
/// and the smallest `f64` by as much again: `5^57755.5` took seven seconds in
/// the crate's 17000. An exact value takes 2000 steps at most: the crate
/// multiplies out the power in `csc(-3^(2^26))` a factor at a time, for half
/// a minute in its 10000.
pub(crate) fn limits() -> math_expressions::resource_limits::ResourceLimits {
    math_expressions::resource_limits::ResourceLimits {
        max_factorial: 170,
        max_pow_bits: 4096,
        max_eval_precision_bits: 2048,
        max_exact_eval_ops: 2000,
        ..Default::default()
    }
}

/// Below this, an `exp`'s argument takes the certified pipeline of the math
/// crate past any bound (`1+exp(-150)` grinds for minutes and gigabytes,
/// #4213); `e^(-560)` and `exp(-100)` are fine.
const EXP_ARG_FLOOR: f64 = -100.0;

/// Whether `a^b` is evaluated as the `exp` of less than [`EXP_ARG_FLOOR`]:
/// one of an exponent that is no integer (`0.815^1000.5`).
fn power_below_floor(a: &Expr, b: &Expr) -> bool {
    let value = |e: &Expr| me::evaluate_fast_f64(e, &HashMap::new());
    value(b)
        .filter(|b| b.im == 0.0 && b.re.fract() != 0.0)
        .and_then(|b| Some(b.re * crate::fmath::ln(value(a)?.norm())))
        .is_some_and(|arg| arg < EXP_ARG_FLOOR)
}

/// Whether `e` holds an `exp(x)` whose argument, read as an `f64`, is below
/// [`EXP_ARG_FLOOR`], or a power evaluated as one.
fn exp_below_floor(e: &Expr) -> bool {
    if let Expr::Apply(f, xs) = e
        && **f == Expr::sym("exp")
        && let [x] = xs.as_slice()
        && me::evaluate_fast_f64(x, &HashMap::new()).is_some_and(|v| v.re < EXP_ARG_FLOOR)
    {
        return true;
    }
    // By hand for the common shapes, which allocate nothing: every
    // constant the core folds is walked.
    match e {
        Expr::Num(_)
        | Expr::Sym(_)
        | Expr::Const(_)
        | Expr::Bool(_)
        | Expr::RootOf { .. }
        | Expr::Blank
        | Expr::Ldots => false,
        Expr::Add(xs) | Expr::Mul(xs) | Expr::Seq(_, xs) | Expr::Apply(_, xs) => {
            xs.iter().any(exp_below_floor)
        }
        Expr::Div(a, b) => exp_below_floor(a) || exp_below_floor(b),
        Expr::Pow(a, b) => exp_below_floor(a) || exp_below_floor(b) || power_below_floor(a, b),
        Expr::Neg(x) => exp_below_floor(x),
        _ => e.children().into_iter().any(exp_below_floor),
    }
}

/// Whether `e` holds a unit (`50%`, `180 deg`, `$5`). By hand for the
/// common shapes, which allocate nothing: every constant the core folds is
/// walked, and few hold a unit.
fn has_unit(e: &Expr) -> bool {
    match e {
        Expr::OtherOp(name, _) if name.name() == "unit" => true,
        Expr::Num(_)
        | Expr::Sym(_)
        | Expr::Const(_)
        | Expr::Bool(_)
        | Expr::RootOf { .. }
        | Expr::Blank
        | Expr::Ldots => false,
        Expr::Add(xs) | Expr::Mul(xs) | Expr::Seq(_, xs) | Expr::OtherOp(_, xs) => {
            xs.iter().any(has_unit)
        }
        Expr::Apply(f, xs) => has_unit(f) || xs.iter().any(has_unit),
        Expr::Div(a, b) | Expr::Pow(a, b) => has_unit(a) || has_unit(b),
        Expr::Neg(x) => has_unit(x),
        _ => e.children().into_iter().any(has_unit),
    }
}

/// Whether `text`, read as math, is a constant whose value is a complex
/// number, not a real one (`1+i`, `sqrt(-4)`).
pub(crate) fn is_complex_constant(text: &str) -> bool {
    // A plain decimal, the common case, without the parser.
    let plain = |b: u8| b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'+' | b' ');
    // Nor is long text read, which may be too deep to (`tests/math_depth.rs`).
    if text.len() > 256 || text.bytes().all(plain) {
        return false;
    }
    let mut engine = Engine::new();
    let Ok(h) = engine.parse(text) else {
        return false;
    };
    evaluate_to_constant(&engine.exprs[h.index()])
        .is_some_and(|z| z.re.is_finite() && z.im.is_finite() && real(Some(z)).is_nan())
}

/// The real number expression `e` is; NaN for any other, one with a blank
/// included.
pub(crate) fn real_number(e: &Expr) -> f64 {
    if has_blank(e) {
        return f64::NAN;
    }
    real(evaluate_to_constant(e))
}

/// The math crate's value of closed expression `e`, but for one holding an
/// `exp` it can't certify in bounded time ([`exp_below_floor`], #4213):
/// that one's value is the `f64` walk's, which reads it as 0 against
/// anything else. Every constant the core folds goes through here.
pub(crate) fn evaluate_to_constant(e: &Expr) -> Option<num_complex::Complex64> {
    // A unit is its value, as the current core evaluates one (math.notation):
    // `50%` is 0.5, `180 deg` is π and `$5` is 5 (the dollar, which
    // desugaring leaves a factor, only marks its value). A unit with no
    // value (`circ`) stays.
    if has_unit(e) {
        let plain = me::desugar_units(e);
        if plain != *e {
            let dollar = HashMap::from([("$".to_string(), number(1.0))]);
            return evaluate_to_constant(&me::substitute(&plain, &dollar));
        }
    }
    if let Some(snapped) = snapped(e, &HashMap::new(), false) {
        return evaluate_to_constant(&snapped);
    }
    if names_capital_e(e) {
        return None;
    }
    if exp_below_floor(e) {
        me::evaluate_fast_f64(e, &HashMap::new())
    } else {
        me::evaluate_to_constant(e)
    }
}

/// Whether `e` names the letter `E`, which has no numerical value
/// (math.scientific-notation, #4833), though the engine reads it as `e`.
fn names_capital_e(e: &Expr) -> bool {
    match e {
        Expr::Sym(s) => *s == me::Sym::new("E"),
        Expr::Num(_)
        | Expr::Const(_)
        | Expr::Bool(_)
        | Expr::RootOf { .. }
        | Expr::Blank
        | Expr::Ldots => false,
        Expr::Apply(_, xs) | Expr::Add(xs) | Expr::Mul(xs) | Expr::Seq(_, xs) => {
            xs.iter().any(names_capital_e)
        }
        Expr::Div(a, b) | Expr::Pow(a, b) => names_capital_e(a) || names_capital_e(b),
        Expr::Neg(x) => names_capital_e(x),
        _ => e.children().into_iter().any(names_capital_e),
    }
}

/// Whether `e` applies a function [`snapped`] may work out, by its `exact`.
/// By hand for the common shapes, which allocate nothing: every constant
/// the core folds is walked.
fn works_out(e: &Expr, exact: bool) -> bool {
    let go = |e: &Expr| works_out(e, exact);
    match e {
        Expr::Num(_)
        | Expr::Sym(_)
        | Expr::Const(_)
        | Expr::Bool(_)
        | Expr::RootOf { .. }
        | Expr::Blank
        | Expr::Ldots => false,
        Expr::Apply(f, xs) => {
            let here = match Snapped::named(f) {
                Some(Snapped::Floor | Snapped::Ceil) => true,
                Some(Snapped::Round) => exact || xs.len() == 2,
                Some(Snapped::Count) => xs.iter().any(is_one_argument),
                Some(_) => exact,
                None => false,
            };
            here || xs.iter().any(go)
        }
        Expr::Add(xs) | Expr::Mul(xs) | Expr::Seq(_, xs) => xs.iter().any(go),
        Expr::Div(a, b) | Expr::Pow(a, b) => go(a) || go(b),
        Expr::Neg(x) => go(x),
        _ => e.children().into_iter().any(go),
    }
}

thread_local! {
    /// The names of the functions of [`Snapped`]: the engine numbers names
    /// thread by thread.
    static SNAPPED: [(me::Sym, Snapped); 8] = [
        ("floor", Snapped::Floor),
        ("ceil", Snapped::Ceil),
        ("round", Snapped::Round),
        ("count", Snapped::Count),
        ("min", Snapped::Min),
        ("max", Snapped::Max),
        ("abs", Snapped::Abs),
        ("sign", Snapped::Sign),
    ]
    .map(|(name, f)| (me::Sym::new(name), f));
}

/// A function [`snapped`] works out.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Snapped {
    Floor,
    Ceil,
    Round,
    Count,
    Min,
    Max,
    Abs,
    Sign,
}

impl Snapped {
    /// The one `f` is the name of.
    fn named(f: &Expr) -> Option<Snapped> {
        let Expr::Sym(s) = f else { return None };
        SNAPPED.with(|names| names.iter().find(|(name, _)| name == s).map(|&(_, f)| f))
    }

    /// This function of `xs`, whose values are `v`: of exact numbers, where
    /// it is exact (`floor(pi)` is 3, `max(pi, 3)` is π), else None. One so
    /// near a whole number, or near another, that roundoff would decide is
    /// left as written.
    fn of_exact(self, xs: &[Expr], v: &[f64]) -> Option<Expr> {
        const NEAR: f64 = 1e-12;
        let apart = |a: f64, b: f64| (a - b).abs() > NEAR * a.abs().max(b.abs()).max(1.0);
        // The engine works out one of numbers itself.
        if v.iter().any(|v| !v.is_finite()) || xs.iter().all(|x| matches!(x, Expr::Num(_))) {
            return None;
        }
        let whole =
            |v: f64, to: f64| (apart(v, v.round()) && v.abs() < 1.0 / NEAR).then(|| number(to));
        match (self, xs, v) {
            (Snapped::Floor, _, &[v]) => whole(v, v.floor()),
            (Snapped::Ceil, _, &[v]) => whole(v, v.ceil()),
            (Snapped::Round, _, &[v]) => {
                apart((v - v.floor()).abs(), 0.5).then(|| number(v.round() + 0.0))
            }
            (Snapped::Abs, [x], &[v]) if apart(v, 0.0) => Some(match x {
                _ if v > 0.0 => x.clone(),
                Expr::Neg(x) => (**x).clone(),
                x => Expr::Neg(Box::new(x.clone())),
            }),
            (Snapped::Sign, _, &[v]) if apart(v, 0.0) => Some(number(v.signum())),
            (Snapped::Min | Snapped::Max, [_, _, ..], v) => {
                let before = |a: f64, b: f64| if self == Snapped::Min { a < b } else { a > b };
                let at = (0..v.len()).reduce(|a, b| if before(v[b], v[a]) { b } else { a })?;
                let alone = (0..v.len()).all(|i| i == at || xs[i] == xs[at] || apart(v[i], v[at]));
                alone.then(|| xs[at].clone())
            }
            _ => None,
        }
    }
}

/// Whether `e` has entries but is one argument of a function: a tuple or an
/// array (LISTS-1.7).
fn is_one_argument(e: &Expr) -> bool {
    use me::expr::SeqKind as K;
    matches!(e, Expr::Seq(k, _) if !matches!(k, K::List | K::Set))
}

/// `e` with what a full simplify works out and the engine leaves
/// ([`snapped`], [`super::matrices::multiplied`]); None where it has none.
fn to_simplify(e: &Expr) -> Option<Expr> {
    let snapped = snapped(e, &HashMap::new(), true);
    super::matrices::multiplied(snapped.as_ref().unwrap_or(e)).or(snapped)
}

/// `e` with what the engine leaves of a value worked out ([`snapped`]).
pub(super) fn worked_out(e: &Expr) -> Option<Expr> {
    snapped(e, &HashMap::new(), false)
}

/// `e` with what the engine leaves, or works out otherwise, worked out, the
/// symbols of `at` at their values (math.functions); None where there is
/// nothing such:
///
/// - each `floor` and `ceil` of a value within roundoff of a whole number
///   as that number (`floor(0.29*100)` is 29), as
///   [`crate::program::snap_to_integer`] takes one (#4736);
/// - each `round` to a number of decimal places (#4832);
/// - each `count` with a tuple among its arguments, one each (#4837);
/// - where `exact`, as for a full simplify, each function of exact numbers
///   whose value is exact ([`Snapped::of_exact`], #4835).
fn snapped(e: &Expr, at: &HashMap<String, f64>, exact: bool) -> Option<Expr> {
    fn of(f: &Expr, xs: &[Expr], at: &HashMap<String, f64>, exact: bool) -> Option<Expr> {
        let f = Snapped::named(f)?;
        let value = |x: &Expr| match names_capital_e(x) && !at.contains_key("E") {
            true => f64::NAN,
            false => real(me::evaluate_fast_f64(x, at)),
        };
        match (f, xs) {
            (Snapped::Count, xs) if xs.iter().any(is_one_argument) => {
                return Some(number(xs.len() as f64));
            }
            (Snapped::Round, [x, n]) => {
                let (v, n) = (value(x), value(n));
                let n = Some(n).filter(|n| n.is_finite() && n.fract() == 0.0)?;
                // An exact number that is no fraction is not replaced.
                return v
                    .is_finite()
                    .then(|| number(crate::program::round_to_decimals(v, n)));
            }
            (Snapped::Floor | Snapped::Ceil, [x]) => {
                let v = value(x);
                let whole = crate::program::snap_to_integer(v, |_| f64::NAN);
                if !whole.is_nan() && whole != v {
                    return Some(number(whole));
                }
            }
            _ => {}
        }
        if !exact {
            return None;
        }
        f.of_exact(xs, &xs.iter().map(value).collect::<Vec<_>>())
    }
    fn snap(e: &mut Expr, at: &HashMap<String, f64>, exact: bool) -> bool {
        // Every one is walked, the inner ones first.
        let go = |x: &mut Expr| snap(x, at, exact);
        let all = |xs: &mut Vec<Expr>| xs.iter_mut().fold(false, |any, x| go(x) | any);
        match e {
            Expr::Apply(f, xs) => {
                let any = all(xs);
                match of(f, xs, at, exact) {
                    Some(worked) => {
                        *e = worked;
                        true
                    }
                    None => any,
                }
            }
            Expr::Add(xs) | Expr::Mul(xs) | Expr::Seq(_, xs) | Expr::And(xs) | Expr::Or(xs) => {
                all(xs)
            }
            Expr::Relation { operands, .. } => all(operands),
            Expr::Div(a, b) | Expr::Pow(a, b) | Expr::Index(a, b) => go(a) | go(b),
            Expr::Neg(x) | Expr::Not(x) => go(x),
            _ => false,
        }
    }
    if !works_out(e, exact) {
        return None;
    }
    let mut out = e.clone();
    snap(&mut out, at, exact).then_some(out)
}

/// Makes each product and quotient in `e` that a factor 0 makes 0 that 0,
/// and drops a 0 from each sum. One holding a blank or an infinity isn't
/// known to be 0, so it stays.
fn drop_zeros(e: &mut Expr) {
    fn unknown(e: &Expr) -> bool {
        let here = match e {
            Expr::Blank
            | Expr::Const(me::MathConst::Inf | me::MathConst::NegInf | me::MathConst::NaN) => true,
            Expr::Num(n) => !n.to_f64().is_finite(),
            _ => false,
        };
        here || e.children().into_iter().any(unknown)
    }
    let zero = |e: &Expr| matches!(e, Expr::Num(n) if n.to_f64() == 0.0);
    let is_zero = match e {
        Expr::Add(xs) => {
            xs.iter_mut().for_each(drop_zeros);
            xs.retain(|x| !zero(x));
            if let [_] = xs.as_slice() {
                let only = xs.swap_remove(0);
                *e = only;
                return;
            }
            xs.is_empty()
        }
        Expr::Mul(xs) => {
            xs.iter_mut().for_each(drop_zeros);
            xs.iter().any(zero) && !xs.iter().any(unknown)
        }
        Expr::Div(a, b) => {
            drop_zeros(a);
            drop_zeros(b);
            zero(a) && !zero(b) && !unknown(b)
        }
        Expr::Neg(x) => {
            drop_zeros(x);
            zero(x)
        }
        Expr::Seq(_, xs) | Expr::Apply(_, xs) | Expr::And(xs) | Expr::Or(xs) => {
            xs.iter_mut().for_each(drop_zeros);
            false
        }
        Expr::Relation { operands, .. } => {
            operands.iter_mut().for_each(drop_zeros);
            false
        }
        Expr::Pow(a, b) | Expr::Index(a, b) => {
            drop_zeros(a);
            drop_zeros(b);
            false
        }
        Expr::Not(x) => {
            drop_zeros(x);
            false
        }
        _ => false,
    };
    if is_zero {
        *e = number(0.0);
    }
}

/// What [`Engine::instantiate`] puts for [`crate::program::WHOLE`], until
/// [`join_whole`] takes it out: no name an author can write.
const NO_COORDINATE: &str = "\u{0}no coordinate";

/// Makes each tuple in `e` whose second entry is [`NO_COORDINATE`], a
/// point written as one math that is no point (#4070), its first entry;
/// that entry read anywhere else is the blank.
fn join_whole(e: &mut Expr) {
    let none = |e: &Expr| *e == Expr::sym(NO_COORDINATE);
    if none(e) {
        *e = Expr::Blank;
        return;
    }
    match e {
        Expr::Seq(_, xs) if xs.get(1).is_some_and(none) => {
            let mut first = xs.swap_remove(0);
            join_whole(&mut first);
            *e = first;
        }
        Expr::Add(xs)
        | Expr::Mul(xs)
        | Expr::Seq(_, xs)
        | Expr::And(xs)
        | Expr::Or(xs)
        | Expr::Union(xs)
        | Expr::Intersect(xs) => xs.iter_mut().for_each(join_whole),
        Expr::Apply(f, xs) => {
            join_whole(f);
            xs.iter_mut().for_each(join_whole);
        }
        Expr::Div(a, b) | Expr::Pow(a, b) | Expr::Index(a, b) => {
            join_whole(a);
            join_whole(b);
        }
        Expr::Neg(x) | Expr::Not(x) | Expr::Prime(x) => join_whole(x),
        // Rarer nodes: the entry, wherever it is in them, is the blank.
        _ if e.children().into_iter().any(holds_none) => {
            let blank = HashMap::from([(NO_COORDINATE.to_string(), Expr::Blank)]);
            *e = me::substitute(e, &blank);
        }
        _ => {}
    }
}

/// The blank an iterate of a function is once it is too long an expression
/// ([`crate::limits::MAX_INPUT_NODES`]), as is every iterate after it and
/// each of its entries: a handle of its own, since a function of any other
/// blank is an expression of the blank, which would grow again.
pub(crate) fn too_long() -> Handle {
    Handle::from_index(0)
}

/// Whether `e` has fewer nodes than `left` and fewer levels than `depth`.
fn nodes_under(e: &Expr, depth: usize, left: &mut usize) -> bool {
    *left = left.saturating_sub(1);
    *left > 0
        && depth > 0
        && e.children()
            .into_iter()
            .all(|k| nodes_under(k, depth - 1, left))
}

/// The operator a list in brackets among other entries is while the math
/// around it is made, over its entries ([`Engine::list_among`]): never in
/// a math a reader gets.
const ENTRIES: &str = "\u{0}entries";

/// The entries `e` stands for, when it is a list in brackets among others.
fn entries_there(e: &Expr) -> Option<&[Expr]> {
    match e {
        Expr::OtherOp(op, xs) if *op == me::Sym::new(ENTRIES) => Some(xs),
        _ => None,
    }
}

/// Makes each list in brackets among others in `e` ([`ENTRIES`]) its
/// entries in the shape or among the arguments around it (LISTS-2.9).
/// Brackets left with one entry are that entry, with none the blank; a set
/// is a set of any count.
fn splice_entries(e: &mut Expr) {
    use me::expr::SeqKind;
    fn flatten(xs: &mut Vec<Expr>) -> bool {
        if !xs.iter().any(|x| entries_there(x).is_some()) {
            xs.iter_mut().for_each(splice_entries);
            return false;
        }
        for mut x in std::mem::take(xs) {
            match entries_there(&x) {
                Some(items) => xs.extend_from_slice(items),
                None => {
                    splice_entries(&mut x);
                    xs.push(x);
                }
            }
        }
        true
    }
    match e {
        // Where no shape takes them (none should be left).
        Expr::OtherOp(..) if entries_there(e).is_some() => {
            let items = entries_there(e).expect("checked").to_vec();
            *e = match <[Expr; 1]>::try_from(items) {
                Ok([one]) => one,
                Err(items) if items.is_empty() => Expr::Blank,
                Err(items) => Expr::Seq(SeqKind::List, items),
            };
        }
        Expr::Seq(kind, xs) => {
            if flatten(xs) && *kind != SeqKind::Set && xs.len() < 2 {
                *e = xs.pop().unwrap_or(Expr::Blank);
            }
        }
        Expr::Apply(f, xs) => {
            splice_entries(f);
            flatten(xs);
            if xs.is_empty() {
                xs.push(Expr::Blank);
            }
        }
        Expr::Add(xs)
        | Expr::Mul(xs)
        | Expr::And(xs)
        | Expr::Or(xs)
        | Expr::Union(xs)
        | Expr::Intersect(xs)
        | Expr::OtherOp(_, xs)
        | Expr::Relation { operands: xs, .. } => xs.iter_mut().for_each(splice_entries),
        Expr::Div(a, b) | Expr::Pow(a, b) | Expr::Index(a, b) => {
            splice_entries(a);
            splice_entries(b);
        }
        // An interval has two endpoints: with a list of several for one, it
        // is the blank; of none, that endpoint is.
        Expr::Interval { endpoints, .. } => {
            let several = |x: &Expr| entries_there(x).is_some_and(|items| items.len() > 1);
            if several(&endpoints.0) || several(&endpoints.1) {
                *e = Expr::Blank;
                return;
            }
            splice_entries(&mut endpoints.0);
            splice_entries(&mut endpoints.1);
        }
        Expr::Neg(x) | Expr::Not(x) | Expr::Prime(x) => splice_entries(x),
        _ => {}
    }
}

/// Whether `e` holds [`NO_COORDINATE`].
fn holds_none(e: &Expr) -> bool {
    *e == Expr::sym(NO_COORDINATE) || e.children().into_iter().any(holds_none)
}

/// What a line through two points has, but its equation
/// ([`Engine::line_math`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineMath {
    /// Its slope, Infinity for a vertical one.
    Slope,
    /// Where it crosses the horizontal axis.
    XIntercept,
    /// Where it crosses the vertical axis.
    YIntercept,
    /// The coefficient of its first variable in `0 = a x + b y + c`.
    A,
    /// The coefficient of its second.
    B,
    /// The constant.
    C,
    /// A coordinate of one of the two points it is drawn through where its
    /// coefficients give it.
    Point {
        /// Of the second point, not the first.
        second: bool,
        /// Its vertical coordinate, not its horizontal one.
        y: bool,
    },
}

/// Whether `e` is the number 0.
fn is_zero(e: &Expr) -> bool {
    matches!(e, Expr::Num(_)) && evaluate_to_constant(e).is_some_and(|z| z.re == 0.0)
}

/// What a [`SymKind::MatrixFit`](crate::program::SymKind::MatrixFit) reads:
/// the entries there, and how large a matrix they make.
pub struct MatrixFit {
    by: MatrixBy,
    /// Which input each line there is of, from 0, by row, or by column.
    lines: Vec<usize>,
    /// How many entries a line has inputs for, the first of the first
    /// line's input `from`.
    width: usize,
    from: usize,
    /// The math read as a matrix, and its entries by row.
    whole: Option<(Handle, Vec<Expr>)>,
    /// How many rows and columns that has.
    held: (u32, u32),
    /// How many the places filled in on their own make.
    own: (u32, u32),
    /// How many the matrix has.
    size: (u32, u32),
}

/// Where an entry of a [`MatrixFit`] is from.
enum Place {
    /// The operator's input there.
    Input(usize),
    /// Entry `.0` of the math read as a matrix.
    Whole(usize),
    /// What fills the others.
    Fill,
}

/// Input `x` of an operator as math: a missing one the blank.
fn input_math(engine: &mut Engine, x: f64) -> Handle {
    if x.is_nan() {
        engine.blank()
    } else {
        Handle::from_value(x)
    }
}

impl MatrixFit {
    /// Of the operator whose inputs `value` gives, by position, for a
    /// matrix of `written` rows and columns, each 0 where not written, or of
    /// as many as the values `asked` say: one that is no size a matrix has
    /// is as if not written.
    pub fn of(
        engine: &mut Engine,
        by: MatrixBy,
        written: (u32, u32),
        asked: Option<(f64, f64)>,
        (lines, width): (u32, u32),
        value: &dyn Fn(usize) -> f64,
    ) -> MatrixFit {
        let own = (written.0.max(1), written.1.max(1));
        let asked = asked.map_or(written, |(rows, cols)| {
            let size = |v: f64| {
                let n = crate::program::js_round(v);
                let takes = (1.0..=crate::limits::MAX_MATRIX_ENTRIES as f64).contains(&n);
                if takes { n as u32 } else { 0 }
            };
            (size(rows), size(cols))
        });
        let mut fit = MatrixFit {
            by,
            lines: Vec::new(),
            width: width as usize,
            from: 1 + lines as usize,
            whole: None,
            held: (0, 0),
            own,
            size: (0, 0),
        };
        if by == MatrixBy::Whole {
            let h = input_math(engine, value(1));
            let m = engine.as_matrix(h);
            if let Expr::Matrix(m) = &engine.exprs[m.index()] {
                fit.held = (m.rows(), m.cols());
                fit.whole = Some((h, m.entries().to_vec()));
            }
            fit.from = 2;
        } else {
            let mut longest = 0;
            for k in 0..lines as usize {
                // How many it has and one more; 0 where it isn't there.
                let n = value(1 + k);
                if n >= 1.0 {
                    longest = longest.max(n as u32 - 1);
                    fit.lines.push(k);
                }
            }
            let there = fit.lines.len() as u32;
            fit.held = match by {
                MatrixBy::Columns => (longest, there),
                _ => (there, longest),
            };
        }
        let or = |asked: u32, held: u32| if asked == 0 { held } else { asked };
        let held = fit.held;
        fit.size = match (or(asked.0, held.0), or(asked.1, held.1)) {
            // One size written, and nothing for the other: one.
            (rows, cols) if asked != (0, 0) => (rows.max(1), cols.max(1)),
            (0, _) | (_, 0) => (0, 0),
            size => size,
        };
        fit
    }

    /// Where the entry at row `r` and column `c`, from 0, is from.
    fn place(&self, r: u32, c: u32) -> Place {
        let (line, i) = match self.by {
            MatrixBy::Whole => {
                return if r < self.held.0 && c < self.held.1 {
                    Place::Whole((r * self.held.1 + c) as usize)
                } else if r < self.own.0 && c < self.own.1 {
                    Place::Input(self.from + (r * self.own.1 + c) as usize)
                } else {
                    Place::Fill
                };
            }
            MatrixBy::Rows => (r as usize, c as usize),
            MatrixBy::Columns => (c as usize, r as usize),
        };
        match self.lines.get(line) {
            Some(k) if i < self.width => Place::Input(self.from + k * self.width + i),
            _ => Place::Fill,
        }
    }
}

impl Engine {
    /// Take the words of a document whose language isn't English, or of one
    /// that holds a document whose language is its own.
    pub fn set_words(&mut self, words: &crate::Words) {
        let word = |id| words.get(id).map(str::to_string);
        self.words = (!words.is_empty()).then(|| std::sync::Arc::new(words.clone()));
        // A piecewise function's cases (`piecewise-condition-*`, #5573).
        let cases = [
            "piecewise-condition-if",
            "piecewise-condition-or",
            "piecewise-condition-otherwise",
        ]
        .map(word);
        self.piecewise_words = cases.iter().any(Option::is_some).then(|| {
            let [a, b, c] = cases;
            std::sync::Arc::new([
                a.unwrap_or_else(|| "if".to_string()),
                b.unwrap_or_else(|| "or".to_string()),
                c.unwrap_or_else(|| "otherwise".to_string()),
            ])
        });
    }

    /// The word for `value`: DoenetML's, `true` or `false`, or with `local`
    /// the one of that document's language (`boolean-true`,
    /// `boolean-false`), English where the host gives none.
    pub fn boolean_word(&self, value: bool, local: Option<u16>) -> &str {
        let (id, english) = match value {
            true => ("boolean-true", "true"),
            false => ("boolean-false", "false"),
        };
        (local.zip(self.words.as_deref()))
            .and_then(|(language, words)| words.at(language).get(id))
            .unwrap_or(english)
    }

    /// What `text` says, by either word of [`Self::boolean_word`], in any
    /// case and with the spaces around it ignored; None for any other.
    pub fn boolean_of_word(&self, text: &str) -> Option<bool> {
        let text = text.trim().to_lowercase();
        [true, false].into_iter().find(|&value| {
            [None, Some(0)]
                .iter()
                .any(|&local| self.boolean_word(value, local).to_lowercase() == text)
        })
    }

    /// An engine holding no expression. Sets the math crate's limits for
    /// this thread to the core's ([`limits`]): the crate reads them from a
    /// thread-local that an embedder sets once (`set_current`), and every
    /// document's math goes through an engine.
    pub fn new() -> Self {
        math_expressions::resource_limits::set_current(limits());
        Engine {
            // [`too_long`], in no index: `push` never finds it.
            exprs: vec![Expr::Blank],
            leaves: Default::default(),
            index: Default::default(),
            hasher: RandomState::new(),
            parser: parser(),
            eq: EqOptions::default(),
            odes: super::ode::Cache::default(),
            wide_kinds: Vec::new(),
            piecewise_words: None,
            words: None,
            reclaim: Reclaim {
                stress: option_env!("CELLS_RECLAIM_STRESS").is_some(),
                ..Reclaim::default()
            },
        }
    }

    /// Keep what the inputs of an operator hold, `types`, of more of them
    /// than a kinds mask holds: what [`Engine::kinds`] finds them by.
    pub(crate) fn keep_kinds(
        &mut self,
        types: impl Iterator<Item = crate::program::ValueType>,
    ) -> u128 {
        let kinds = crate::program::texts::Kinds::of(types);
        let at = self.wide_kinds.iter().position(|k| *k == kinds);
        at.unwrap_or_else(|| {
            self.wide_kinds.push(kinds);
            self.wide_kinds.len() - 1
        }) as u128
    }

    /// What each of the `n` inputs of an operator told `kinds` holds.
    pub(crate) fn kinds(&self, kinds: u128, n: usize) -> crate::program::texts::Kinds {
        use crate::program::texts::{KINDS_IN_MASK, Kinds};
        if n > KINDS_IN_MASK {
            self.wide_kinds[kinds as usize].clone()
        } else {
            Kinds::Mask(kinds)
        }
    }

    /// Store `e`, or find it: the handle of an equal expression already
    /// stored.
    ///
    /// Equal as written: `0.5` and the simplified `1/2` are one number, and
    /// equal to the engine, but each is shown as it is, so what holds such a
    /// number is kept under a key of its spelling too.
    pub(super) fn push(&mut self, e: Expr) -> Handle {
        let mut key = self.hasher.hash_one(&e);
        if !self.index.contains_key(&key) {
            key = key.wrapping_add(spelling(&e));
        }
        if let Some(&h) = self.index.get(&key) {
            if self.exprs[h.index()] == e {
                self.pin(h);
                return h;
            }
            return self.store_new(e);
        }
        let h = self.store_new(e);
        self.index.insert(key, h);
        h
    }

    /// `e` in a slot of its own: a freed one, else a new one.
    fn store_new(&mut self, e: Expr) -> Handle {
        let h = match self.reclaim.free.pop() {
            Some(i) => {
                self.exprs[i as usize] = e;
                Handle::from_index(i as usize)
            }
            None => {
                self.exprs.push(e);
                Handle::from_index(self.exprs.len() - 1)
            }
        };
        self.pin(h);
        h
    }

    /// Hold `h` through the next reclaim when it is made or found outside
    /// a tick: the host holds it until it requests it.
    fn pin(&mut self, h: Handle) {
        if self.reclaim.armed && !self.reclaim.in_tick && h.index() >= self.reclaim.permanent {
            self.reclaim.pinned.push(h.get());
        }
    }

    /// A build has ended: every handle so far is kept for good, and no
    /// freed slot is reused below them (ADR 0142).
    pub fn mark_permanent(&mut self) {
        self.reclaim.permanent = self.exprs.len();
        self.reclaim.armed = true;
        self.reclaim.free = Vec::new();
        self.reclaim.pinned = Vec::new();
        self.reclaim.live = 0;
    }

    /// Whether `h` names a slot a reclaim freed: for the check that no
    /// live value holds one (ADR 0142).
    pub fn is_freed(&self, h: Handle) -> bool {
        let i = h.index();
        // A handle past the end names nothing a reclaim freed (a host's
        // request of a number no handle is yet).
        i >= self.reclaim.permanent
            && i < self.exprs.len()
            && (self.reclaim.free.contains(&h.get()) || self.exprs[i] == Expr::sym(RECLAIMED))
    }

    /// Whether a tick is running ([`Reclaim::in_tick`]).
    pub fn set_in_tick(&mut self, in_tick: bool) {
        self.reclaim.in_tick = in_tick;
    }

    /// Whether enough handles may be garbage that a reclaim is worth its
    /// scan: twice those live after the last, and at least 4096; at every
    /// quiet point under stress.
    pub fn wants_reclaim(&self) -> bool {
        let made = self.exprs.len() - self.reclaim.permanent - self.reclaim.free.len();
        self.reclaim.stress || made > (2 * self.reclaim.live).max(4096)
    }

    /// Free every handle made since the last build that no root holds
    /// (ADR 0142). `roots` calls its argument with every value a root
    /// holds: a cell's, a memo's, a saved value's. It is read
    /// conservatively: a symbolic number holds its payload, and any whole
    /// number in range holds the handle of that index, whatever its type.
    /// Returns how many it freed.
    pub fn reclaim(&mut self, roots: impl FnOnce(&mut dyn FnMut(f64))) -> usize {
        let base = self.reclaim.permanent;
        let len = self.exprs.len();
        if len <= base {
            return 0;
        }
        let mut live = vec![false; len - base];
        let mut mark = |i: usize| {
            if (base..len).contains(&i) {
                live[i - base] = true;
            }
        };
        roots(&mut |v: f64| match crate::program::symbolic_handle(v) {
            Some(h) => mark(h as usize),
            None if v >= 0.0 && v.fract() == 0.0 && v < len as f64 => mark(v as usize),
            None => {}
        });
        for &h in &std::mem::take(&mut self.reclaim.pinned) {
            mark(h as usize);
        }
        let mut free = std::mem::take(&mut self.reclaim.free);
        let mut already = vec![false; len - base];
        for &i in &free {
            already[i as usize - base] = true;
        }
        let mut freed = 0;
        for k in 0..len - base {
            if live[k] || already[k] {
                continue;
            }
            let i = base + k;
            let h = Handle::from_index(i);
            let e = &self.exprs[i];
            let key = self.hasher.hash_one(e).wrapping_add(spelling(e));
            if self.index.get(&key) == Some(&h) {
                self.index.remove(&key);
            }
            self.leaves.remove(&h);
            self.exprs[i] = if self.reclaim.stress {
                Expr::sym(RECLAIMED)
            } else {
                Expr::Blank
            };
            if !self.reclaim.stress {
                free.push(i as u32);
            }
            freed += 1;
        }
        self.reclaim.free = free;
        self.reclaim.live = live.iter().filter(|&&l| l).count();
        freed
    }

    /// The expression `h` names, for an operation of the engine kept in a
    /// module of its own (`sym::extrema`).
    pub(crate) fn expr(&self, h: Handle) -> &Expr {
        &self.exprs[h.index()]
    }

    /// Store `e` (`push`), for such an operation.
    pub(crate) fn store(&mut self, e: Expr) -> Handle {
        self.push(e)
    }

    /// A coordinate as math, for arithmetic on coordinates one of which
    /// is a symbolic number (ADR 0139): its math, or a finite number; none
    /// for any other NaN or infinity.
    pub(crate) fn coordinate_expr(&self, x: f64) -> Option<Expr> {
        match crate::program::symbolic_handle(x) {
            Some(h) => Some(self.exprs[h as usize].clone()),
            None if x.is_finite() => Some(number(x)),
            None => None,
        }
    }

    /// `e` simplified as the current core simplifies arithmetic on
    /// coordinates (`Vector.js`: `tailX.add(x).simplify()`), as a symbolic
    /// number.
    pub(crate) fn coordinate_value(&mut self, e: &Expr) -> f64 {
        let h = self.push(me::simplify(e));
        self.symbolic_number(h)
    }

    /// Bring a builder tree in. Cell leaves are kept as leaves, by number:
    /// only a tree whose leaves are cells makes a template `instantiate`
    /// can fill.
    pub fn import<L: Leaf>(&mut self, tree: &Tree<L>) -> Handle {
        let mut leaves = Vec::new();
        let e = convert(tree, &mut leaves, &mut self.parser);
        let h = self.push(e);
        if !leaves.is_empty() {
            self.leaves.insert(h, leaves);
        }
        h
    }

    /// Parse math text (a `mathInput`'s value). No cell references. Empty
    /// text is the blank expression, as `<math/>` is in DoenetML.
    pub fn parse(&mut self, text: &str) -> Result<Handle, String> {
        if let Some(word) = reserved_leaf(text) {
            return Err(reserved_leaf_reason(word));
        }
        let e = self.convert_text(text)?;
        Ok(self.push(e))
    }

    /// Those of the variables `names` a `<matchesPattern>`'s pattern
    /// written `text` doesn't have; none where it is no math.
    pub(crate) fn absent_from_pattern(&mut self, text: &str, names: &[&str]) -> Vec<String> {
        let Ok(pattern) = self.convert_text(text) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for name in names {
            if let Ok(p) = self.convert_text(name)
                && super::pattern::is_absent(&pattern, &p)
            {
                out.push(name.to_string());
            }
        }
        out
    }

    /// The number LaTeX `latex` writes, for a number made from a `<latex>`;
    /// the missing value where it is none.
    pub fn number_of_latex(&mut self, latex: &str) -> f64 {
        let h = self.math_of_latex(latex);
        let x = real(evaluate_to_constant(&self.exprs[h.index()]));
        if x.is_nan() {
            crate::program::MISSING
        } else {
            x
        }
    }

    /// The number `text` is, read as math reads text (VALUES-2.8:
    /// `1/2` is 0.5, `pi` is π; `1e3` is the product `1·e·3`, no literal),
    /// stored nowhere, so a tick may read a text this way as often as it
    /// changes. The missing value for text that is no real number (an
    /// infinity is one), blank text included (REFERENCES-2.2: a number from a text that is no number is
    /// missing).
    pub fn number_of_text(&mut self, text: &str) -> f64 {
        let text = text.trim();
        // Plain decimals, the common case, without the parser.
        if !text.is_empty()
            && text
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'+'))
            && let Ok(v) = text.parse::<f64>()
        {
            return v;
        }
        let x = match self.convert_text(text) {
            _ if reserved_leaf(text).is_some() => f64::NAN,
            Err(_) => f64::NAN,
            Ok(e) => real_number(&e),
        };
        if x.is_nan() {
            crate::program::MISSING
        } else {
            x
        }
    }

    /// The expression `text` is, read as math reads text, stored once
    /// (the engine keeps one handle per expression): a text inside math
    /// (REFERENCES-2.2, ADR 0064 §3). Text that is no math is the blank expression,
    /// shown as `＿`, as an unparsable `<mathInput>` is, and so is text of
    /// several values separated by commas: a math is one value (LISTS-1.7).
    pub fn math_of_text(&mut self, text: &str) -> Handle {
        let e = if crate::components::one_value::comma_outside_brackets(text)
            || reserved_leaf(text).is_some()
        {
            Expr::Blank
        } else {
            self.convert_text(text).unwrap_or(Expr::Blank)
        };
        self.push(e)
    }

    /// `text` with each run of LaTeX between `\(` and `\)` written as
    /// [`Self::notation_text`] writes it: a label's text, as a `<text>`
    /// reads it (INHERITANCE-1.9, #5790). An unclosed `\(` is kept.
    pub fn delimited_text(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find("\\(") {
            let Some(len) = rest[start + 2..].find("\\)") else {
                break;
            };
            out.push_str(&rest[..start]);
            out.push_str(&self.notation_text(&rest[start + 2..start + 2 + len], false));
            rest = &rest[start + 2 + len + 2..];
        }
        out.push_str(rest);
        out
    }

    /// The text of math notation's LaTeX (an `<m>`'s, or with `rows` an
    /// `<md>`'s), as the current core writes it (#4266): a blank to write
    /// on (`\underline{\hspace{2em}}`) read as the blank; with `rows`,
    /// each row (`\\` apart) read alone, its `\notag` and alignment marks
    /// dropped and its `\tag{n}` written after it as ` (n)`, the rows'
    /// texts joined by `\\` and a line break; each read as math and
    /// written as a math's text is, numbers' subscripts and superscripts in
    /// Unicode. A word holding a digit (`x2y`) is one symbol, as the
    /// current core's `latexToMathFactory` reads it. LaTeX that is no math
    /// is itself, as the current core hands it back.
    pub fn notation_text(&self, latex: &str, rows: bool) -> String {
        let display = super::Display::default();
        let text_of = |latex: &str| -> Option<String> {
            let wrapped = super::latex_input::wrap_words(latex, true, false);
            let e = convert_latex(latex_options(), &wrapped)
                .ok()
                .map(|e| super::parse_opts::with_empty_sets_written(e, latex))
                .map(me::expr::flatten)?;
            Some(display.text(&e))
        };
        let blanked = latex.replace(super::MATH_BLANK_LATEX, "\u{ff3f}");
        let text = if rows {
            let stripped = strip_alignment_markers(&blanked.replace("\\notag", ""));
            let texts: Option<Vec<String>> = stripped
                .split("\\\\")
                .map(|row| {
                    let (tag, row) = row_tag(row);
                    let mut text = text_of(row)?;
                    if let Some(tag) = tag {
                        text.push_str(&format!(" ({tag})"));
                    }
                    Some(text)
                })
                .collect();
            match texts {
                Some(texts) => texts.join("\\\\\n"),
                None => return latex.to_string(),
            }
        } else {
            match text_of(&blanked) {
                Some(text) => text,
                None => return blanked,
            }
        };
        super::display::super_subscripts_to_unicode(&text)
    }

    /// An equation read aloud, `latex` with the blank where each input in
    /// it sits: its text, without the alignment marks of a row (#4410).
    pub(crate) fn spoken_equation(&self, latex: &str) -> String {
        self.notation_text(&strip_alignment_markers(latex), false)
    }

    /// Whether `latex` is read as math, no blank ([`Self::math_of_latex`]).
    pub fn latex_is_math(&mut self, latex: &str) -> bool {
        let h = self.math_of_latex(latex);
        !matches!(self.exprs[h.index()], Expr::Blank)
    }

    /// The expression `latex` is, read as LaTeX, stored once: a `<text
    /// isLatex>`'s `math` (#2988), a word holding a digit (`x2y`) one
    /// symbol, as the current core's `latexToMathFactory` reads it. LaTeX
    /// that is no math is the blank expression, as
    /// [`Engine::math_of_text`]'s text is.
    pub fn math_of_latex(&mut self, latex: &str) -> Handle {
        let e = if latex.trim().is_empty() {
            Expr::Blank
        } else {
            let wrapped = super::latex_input::wrap_words(latex, true, false);
            convert_latex(latex_options(), &wrapped)
                .map(|e| super::workarounds::signs_apart(e, latex))
                .map(|e| super::parse_opts::with_empty_sets_written(e, latex))
                .map(me::expr::flatten)
                .unwrap_or(Expr::Blank)
        };
        self.push(e)
    }

    pub(super) fn convert_text(&mut self, text: &str) -> Result<Expr, String> {
        if text.trim().is_empty() {
            return Ok(Expr::Blank);
        }
        let text = &super::parse_opts::as_read(text);
        self.parser
            .convert(&super::workarounds::regroup_powers(text))
            .map(|e| super::workarounds::signs_apart(e, text))
            .map(|e| super::parse_opts::with_empty_sets_written(e, text))
            .map_err(|e| e.to_string())
    }

    /// Parse math text into a builder tree without storing it; `cellN<i>`
    /// symbols become leaves. Fails on what a tree cannot say (a relation,
    /// a function of several arguments).
    pub fn parse_tree<L: Leaf>(&mut self, text: &str) -> Result<Tree<L>, String> {
        let e = self.convert_text(text)?;
        self.tree_of(e, text)
    }

    /// The builder tree of parsed text `e` (spelled `text`, for an error).
    pub(crate) fn tree_of<L: Leaf>(&mut self, e: Expr, text: &str) -> Result<Tree<L>, String> {
        // Sums and products flat: a math of many terms parses as a deep
        // chain, which every walk of the tree would recurse through.
        let e = me::expr::flatten(e);
        to_tree(&e).ok_or_else(|| {
            format!(
                "'{text}' is not supported in a math cell (a relation or multi-argument function)"
            )
        })
    }

    /// Parse constant math text into a builder tree, as
    /// [`Engine::parse_tree`] does, or, for constant text a tree cannot say
    /// (a relation, `x > 1`), the text as written ([`Tree::Written`]).
    pub fn parse_given<L: Leaf>(&mut self, text: &str) -> Result<Tree<L>, String> {
        let tree = self.parse_tree(text);
        if tree.is_err() && self.is_written(text) {
            return Ok(Tree::Written(text.to_string()));
        }
        tree
    }

    /// Whether `text` is constant math only the engine reads, as written:
    /// it parses whole (no blank filled in for a missing operand), with no
    /// cell leaf, to what no builder tree says (a relation, `x > 1`).
    pub fn is_written(&mut self, text: &str) -> bool {
        match self.convert_text(text) {
            Ok(e) => !has_blank(&e) && cell_leaves(&e).is_empty() && to_tree::<u32>(&e).is_none(),
            Err(_) => false,
        }
    }

    /// A line's equation from its two points `[x1, y1, x2, y2]`, in the
    /// variables `vx` and `vy` (REFERENCES-2.2): `0 = a vx + b vy + c`, `a = y1 - y2`,
    /// `b = x2 - x1`, `c = x1 y2 - y1 x2`, a term of coefficient 0 left
    /// out, as the current core writes it; the blank expression where the
    /// points are not two finite and distinct ones.
    pub fn line_equation(&mut self, p: [f64; 4], vx: &str, vy: &str) -> Handle {
        let [x1, y1, x2, y2] = p;
        if let Some([a, b, c]) = self.line_math_coeffs(p) {
            let term = |k: Expr, v: &str| Expr::Mul(vec![k, Expr::sym(v)]);
            let e = Expr::Relation {
                ops: vec![me::expr::RelOp::Eq],
                operands: vec![Expr::Add(vec![term(a, vx), term(b, vy), c]), number(0.0)],
            };
            return self.push(me::simplify(&e));
        }
        if !p.iter().all(|v| v.is_finite()) || (x1 == x2 && y1 == y2) {
            return self.blank();
        }
        self.line_equation_of([y1 - y2, x2 - x1, x1 * y2 - y1 * x2], vx, vy)
    }

    /// The coefficients `[a, b, c]` of a line through the points `[x1, y1,
    /// x2, y2]` as math, each simplified, as the current core's `Line.js`
    /// makes them: `[b - d, c - a, a d - b c]` of `(a,b)` and `(c,d)`. None
    /// where every coordinate is a number, one is none, or the points are
    /// one.
    fn line_math_coeffs(&mut self, p: [f64; 4]) -> Option<[Expr; 3]> {
        if p.iter()
            .all(|&v| crate::program::symbolic_handle(v).is_none())
        {
            return None;
        }
        let xs = p
            .iter()
            .map(|&v| self.coordinate_expr(v).filter(|e| !has_blank(e)))
            .collect::<Option<Vec<Expr>>>()?;
        let [x1, y1, x2, y2] = <[Expr; 4]>::try_from(xs).ok()?;
        let minus = |a: Expr, b: Expr| Expr::Add(vec![a, Expr::Neg(Box::new(b))]);
        let a = me::simplify(&minus(y1.clone(), y2.clone()));
        let b = me::simplify(&minus(x2.clone(), x1.clone()));
        if is_zero(&a) && is_zero(&b) {
            return None;
        }
        let c = me::simplify(&minus(Expr::Mul(vec![x1, y2]), Expr::Mul(vec![y1, x2])));
        Some([a, b, c])
    }

    /// What a line through the points `[x1, y1, x2, y2]` has, as a
    /// symbolic number, or the number its math is ([`LineMath`]).
    pub(crate) fn line_math(&mut self, p: [f64; 4], of: LineMath) -> f64 {
        let symbolic = |v: f64| crate::program::symbolic_handle(v).is_some();
        // A point the line's slope or direction can't place is a blank.
        if p.iter()
            .any(|&v| crate::program::is_blank_number(v) || (v.is_nan() && !symbolic(v)))
        {
            return crate::program::MISSING;
        }
        let Some(coeffs) = self.line_math_coeffs(p) else {
            // One point twice is no line: the blank, and coefficients of 0
            // where it is symbolic.
            let zero = matches!(of, LineMath::A | LineMath::B | LineMath::C);
            return if zero && p.iter().any(|&v| symbolic(v)) {
                0.0
            } else {
                crate::program::MISSING
            };
        };
        self.line_math_of(coeffs, of)
    }

    /// What the line `0 = a x + b y + c` of the coefficients `[a, b, c]` has,
    /// as [`Engine::line_math`] gives it. A line whose coefficients are all
    /// numbers has what the arithmetic says, and no line has the blank.
    pub(crate) fn line_math_of_coeffs(&mut self, coeffs: [f64; 3], of: LineMath) -> f64 {
        if coeffs.iter().any(|&v| crate::program::is_missing(v)) {
            return crate::program::MISSING;
        }
        if !(coeffs.iter()).any(|&v| crate::program::symbolic_handle(v).is_some()) {
            return f64::NAN;
        }
        match coeffs.map(|v| self.coordinate_expr(v)) {
            [Some(a), Some(b), Some(c)] => self.line_math_of([a, b, c], of),
            _ => crate::program::MISSING,
        }
    }

    fn line_math_of(&mut self, [a, b, c]: [Expr; 3], of: LineMath) -> f64 {
        // `-(p/q)`: as the current core has each, but where `q` is 0 it is
        // the infinity a vertical line's slope is, or no value.
        let ratio = |p: Expr, q: Expr| Expr::Neg(Box::new(Expr::Div(Box::new(p), Box::new(q))));
        let e = match of {
            LineMath::Slope if is_zero(&b) => return f64::INFINITY,
            LineMath::XIntercept if is_zero(&a) => return f64::NAN,
            LineMath::YIntercept if is_zero(&b) => return f64::NAN,
            LineMath::Slope => ratio(a, b),
            LineMath::XIntercept => ratio(c, a),
            LineMath::YIntercept => ratio(c, b),
            LineMath::A => a,
            LineMath::B => b,
            LineMath::C => c,
            LineMath::Point { second, y } => {
                if is_zero(&a) && is_zero(&b) {
                    return crate::program::MISSING;
                }
                let square = |e: &Expr| Expr::Mul(vec![e.clone(), e.clone()]);
                let below = Expr::Add(vec![square(&a), square(&b)]);
                // The point nearest the origin, and one or two along from it.
                let along = Expr::Num(Number::Int(if second { 1 } else { 2 }));
                let (along, near) = match y {
                    false => (Expr::Mul(vec![along, b]), Expr::Mul(vec![a, c])),
                    true => (
                        Expr::Neg(Box::new(Expr::Mul(vec![along, a]))),
                        Expr::Mul(vec![b, c]),
                    ),
                };
                let above = Expr::Add(vec![along, Expr::Neg(Box::new(near))]);
                Expr::Div(Box::new(above), Box::new(below))
            }
        };
        self.number_or_symbolic(me::simplify(&e))
    }

    /// The number `e` is, or the symbolic number of its math.
    pub(crate) fn number_or_symbolic(&mut self, e: Expr) -> f64 {
        if let Expr::Num(_) = e
            && let Some(z) = evaluate_to_constant(&e)
        {
            return z.re;
        }
        let h = self.push(e);
        self.symbolic_number(h)
    }

    /// The equation `0 = a vx + b vy + c` of coefficients `[a, b, c]`, its
    /// zero terms left out; the blank where they are not finite or `a` and
    /// `b` are both 0.
    pub fn line_equation_of(&mut self, coeffs: [f64; 3], vx: &str, vy: &str) -> Handle {
        let [a, b, c] = coeffs;
        if !coeffs.iter().all(|v| v.is_finite()) || (a == 0.0 && b == 0.0) {
            return self.blank();
        }
        let terms = [(a, vx), (b, vy), (c, "")];
        let mut rhs = String::new();
        for (k, v) in terms {
            if k == 0.0 {
                continue;
            }
            let sign = if k < 0.0 {
                "-"
            } else if rhs.is_empty() {
                ""
            } else {
                "+"
            };
            let size = k.abs();
            let term = match (v.is_empty(), size == 1.0) {
                (false, true) => v.to_string(),
                (false, false) => format!("{size} {v}"),
                (true, _) => format!("{size}"),
            };
            if rhs.is_empty() {
                rhs = format!("{sign}{term}");
            } else {
                rhs = format!("{rhs} {sign} {term}");
            }
        }
        if rhs.is_empty() {
            rhs = "0".into();
        }
        self.parse(&format!("0 = {rhs}"))
            .unwrap_or_else(|_| self.blank())
    }

    /// The equation `vy = m vx + k`, its zero terms left out, as the
    /// current core's best-fit line simplifies it; the blank where `m` or
    /// `k` is not finite.
    pub fn slope_intercept(&mut self, m: f64, k: f64, vx: &str, vy: &str) -> Handle {
        if !(m.is_finite() && k.is_finite()) {
            return self.blank();
        }
        let mut rhs = String::new();
        for (c, v) in [(m, vx), (k, "")] {
            if c == 0.0 {
                continue;
            }
            let sign = match (c < 0.0, rhs.is_empty()) {
                (true, _) => "-",
                (false, true) => "",
                (false, false) => "+",
            };
            let size = c.abs();
            let term = match (v.is_empty(), size == 1.0) {
                (false, true) => v.to_string(),
                (false, false) => format!("{size} {v}"),
                (true, _) => format!("{size}"),
            };
            rhs = if rhs.is_empty() {
                format!("{sign}{term}")
            } else {
                format!("{rhs} {sign} {term}")
            };
        }
        if rhs.is_empty() {
            rhs = "0".into();
        }
        self.parse(&format!("{vy} = {rhs}"))
            .unwrap_or_else(|_| self.blank())
    }

    /// Store the number `v`.
    pub fn num(&mut self, v: f64) -> Handle {
        self.push(number(v))
    }

    /// Replace every cell leaf with the cell's current value: a number, or
    /// the expression a math cell holds. A template without cell leaves
    /// returns itself. Any expression can be a template.
    pub fn instantiate(&mut self, template: Handle, cells: &[f64]) -> Handle {
        let leaves = self
            .leaves
            .entry(template)
            .or_insert_with(|| cell_leaves(&self.exprs[template.index()]));
        if leaves.is_empty() {
            return template;
        }
        let is_leaf = matches!(self.exprs[template.index()], Expr::Sym(_));
        let mut subs = HashMap::with_capacity(leaves.len());
        let mut whole = false;
        // Whether a leaf is a list's entries for the shape around it.
        let mut entries = false;
        for &(cell, math) in leaves.iter() {
            let v = cells[cell as usize];
            // A point that is one math (#4070) goes in as that math.
            if !math && v.to_bits() == crate::program::WHOLE.to_bits() {
                whole = true;
                subs.insert(leaf_name(cell, math), Expr::sym(NO_COORDINATE));
                continue;
            }
            // A missing value, and a math leaf with no expression (a blank
            // input), take part as the blank (VALUES-2.3, ADR 0046).
            let e = if crate::program::is_missing(v) || (math && v.is_nan()) {
                Expr::Blank
            } else if math {
                let e = self.exprs[Handle::from_value(v).index()].clone();
                entries |= entries_there(&e).is_some();
                // In a math around it, a list of one blank is the blank.
                match is_one_blank(&e) && !is_leaf {
                    true => Expr::Blank,
                    false => e,
                }
            } else if let Some(h) = crate::program::symbolic_handle(v) {
                // A coordinate that is no number is its math (ADR 0139).
                self.exprs[h as usize].clone()
            } else {
                number(v)
            };
            subs.insert(leaf_name(cell, math), e);
        }
        let mut e = me::substitute(&self.exprs[template.index()], &subs);
        if whole {
            join_whole(&mut e);
        }
        if entries {
            splice_entries(&mut e);
        }
        self.push(e)
    }

    /// The value of a list in brackets (LISTS-2.9), `h` the math it is,
    /// none for a list of none: what brackets of a kind around it alone
    /// make of its entries, or, one entry among others, its entries for
    /// [`Self::instantiate`] to splice into the shape around it.
    pub(crate) fn list_among(&mut self, h: Option<Handle>, bracket: super::Bracketed) -> f64 {
        use super::Bracketed;
        let items = match h.map(|h| &self.exprs[h.index()]) {
            None => Vec::new(),
            Some(Expr::Seq(me::expr::SeqKind::List, xs)) => xs.clone(),
            Some(e) => vec![e.clone()],
        };
        let e = match (bracket, items.len()) {
            (Bracketed::Entry, _) => Expr::OtherOp(me::Sym::new(ENTRIES), items),
            (_, 0) => return crate::program::MISSING,
            (Bracketed::Alone(kind), 2..) => shape_expr(kind, items),
            // Its flag says which: `Program::eval` gives the kind.
            (Bracketed::Angled, 2..) => shape_expr(super::Shape::Tuple, items),
            (Bracketed::None, 2..) => Expr::Seq(me::expr::SeqKind::List, items),
            (_, _) => items.into_iter().next().expect("one entry"),
        };
        self.push(e).to_value()
    }

    /// `h` simplified to `level` (ADR 0095): numbers folded, with or
    /// without reordering, or operands put in the default order.
    pub fn simplify_level(&mut self, h: Handle, level: crate::program::SimplifyLevel) -> Handle {
        use crate::program::SimplifyLevel as L;
        let e = &self.exprs[h.index()];
        let e = match level {
            L::Numbers => super::matrices::left_whole(e, me::evaluate_numbers),
            L::NumbersPreserveOrder => me::evaluate_numbers_preserve_order(e),
            L::NormalizeOrder => me::default_order(e),
        };
        self.push(e)
    }

    /// `h`, `template` instantiated over `cells`, as the number it
    /// evaluates to when every cell leaf of `template` holds a number (a
    /// math leaf an expression that is one: `5`, `-2`, not `6/2`), and it
    /// evaluates to one; `None` otherwise (ADR 0095).
    pub fn number_of_numbers(
        &mut self,
        template: Handle,
        h: Handle,
        cells: &[f64],
    ) -> Option<Handle> {
        let leaves = self
            .leaves
            .entry(template)
            .or_insert_with(|| cell_leaves(&self.exprs[template.index()]));
        let numbers = leaves.iter().all(|&(cell, math)| {
            let v = cells[cell as usize];
            if crate::program::is_missing(v) || v.is_nan() {
                false
            } else if math {
                match &self.exprs[Handle::from_value(v).index()] {
                    Expr::Num(_) => true,
                    Expr::Neg(x) => matches!(**x, Expr::Num(_)),
                    _ => false,
                }
            } else {
                true
            }
        });
        if !numbers {
            return None;
        }
        let v = self.evaluate(h, None);
        (!v.is_nan()).then(|| self.num(v))
    }

    /// Parse math text with no cell leaves to a stored expression.
    pub fn parse_constant(&mut self, text: &str) -> Result<Handle, String> {
        let e = self.convert_text(text)?;
        self.constant_of(e, text)
    }

    /// Parsed constant text `e` (spelled `text`, for an error) stored.
    pub(crate) fn constant_of(&mut self, e: Expr, text: &str) -> Result<Handle, String> {
        if !cell_leaves(&e).is_empty() {
            return Err(format!(
                "'{text}' is not supported in a math cell with references (a relation, tuple or multi-argument function)"
            ));
        }
        Ok(self.push(e))
    }

    /// `h` with its tuples made vectors (`createVectors`), then its tuples
    /// and arrays of two made intervals (`createIntervals`), as asked
    /// (ADR 0041, decision 8).
    pub fn normalize_shapes(&mut self, mut h: Handle, vectors: bool, intervals: bool) -> Handle {
        if vectors {
            let e = me::tuples_to_vectors(&self.exprs[h.index()]);
            h = self.push(e);
        }
        if intervals {
            let e = me::to_intervals(&self.exprs[h.index()]);
            h = self.push(e);
        }
        h
    }

    /// Part `part` of the subset of the reals `h` names, in variable `var`
    /// (`x` for none), its pairs read as intervals; written as intervals
    /// and points, or as inequalities (`<subsetOfReals>`, `sym::subset`).
    pub fn subset(
        &mut self,
        h: Handle,
        var: Option<Handle>,
        part: super::SubsetPart,
        inequalities: bool,
    ) -> Handle {
        let var = match var {
            // One that is no symbol is read as not written (#5478).
            Some(v) if self.variable_name(v).is_some() => self.exprs[v.index()].clone(),
            _ => Expr::sym("x"),
        };
        let e = me::to_intervals(&self.exprs[h.index()]);
        if part == super::SubsetPart::Compared {
            return match super::subset::Subset::compared(&e, &var) {
                Some(set) => self.push(set),
                None => h,
            };
        }
        let s = super::subset::Subset::read(&e, &var);
        let out = s.part(part, &var, inequalities);
        self.push(out)
    }

    /// Whether `h` names a subset of the reals in variable `var` (an
    /// interval, an inequality, `R`, a union of them): what a
    /// `<subsetOfRealsInput>`'s prefill must be (#5234).
    pub fn names_subset(&mut self, h: Handle, var: &str) -> bool {
        let e = me::to_intervals(&self.exprs[h.index()]);
        // One with a subscript, as its math is read (`x_1`).
        let var = match self.convert_text(var) {
            Ok(read) if var.contains('_') => read,
            _ => Expr::sym(var),
        };
        !matches!(
            super::subset::Subset::read(&e, &var),
            super::subset::Subset::Invalid
        )
    }

    /// A subset `h` as a `<subsetOfReals>` writes it: an open interval a
    /// pair and a closed one brackets, as its math is read
    /// ([`me::to_intervals`]), so a change solves for what it is written
    /// from (`($m, 5)`, #5493); else `h`.
    pub fn subset_as_written(&mut self, h: Handle) -> Handle {
        let Expr::Interval { endpoints, closed } = &self.exprs[h.index()] else {
            return h;
        };
        let kind = match closed {
            (false, false) => me::expr::SeqKind::Tuple,
            (true, true) => me::expr::SeqKind::Array,
            _ => return h,
        };
        let (a, b) = (**endpoints).clone();
        self.push(Expr::Seq(kind, vec![a, b]))
    }

    /// The matrix of `rows` by `cols` whose entries, by row, are `h`'s:
    /// the entries of a list, or `h` alone for one entry; none for no
    /// entry. The blank expression when they do not fill it.
    pub fn matrix(&mut self, h: Handle, rows: u32, cols: u32) -> Handle {
        let entries = match &self.exprs[h.index()] {
            _ if rows == 0 || cols == 0 => Vec::new(),
            Expr::Seq(me::expr::SeqKind::List, xs) if xs.len() > 1 => xs.clone(),
            e => vec![e.clone()],
        };
        let (rows, cols) = if entries.is_empty() {
            (0, 0)
        } else {
            (rows, cols)
        };
        let e = me::Mat::new(rows, cols, entries)
            .map(Expr::Matrix)
            .unwrap_or(Expr::Blank);
        self.push(e)
    }

    /// Parse LaTeX (`format="latex"`) into a builder tree without storing
    /// it, as [`Engine::parse_tree`] parses text. Empty LaTeX is the blank
    /// expression.
    pub fn parse_latex_tree<L: Leaf>(&mut self, latex: &str) -> Result<Tree<L>, String> {
        let e = if latex.trim().is_empty() {
            Expr::Blank
        } else {
            me::expr::flatten(convert_latex(latex_options(), latex).map_err(|e| e.to_string())?)
        };
        to_tree(&e).ok_or_else(|| format!("'{latex}' is not supported in a math cell"))
    }

    /// The subset of the reals `latex` names in variable `var` where no
    /// builder tree says it as written (an inequality, `x \ge 1`), as its
    /// intervals and points (`[1, \infty)`).
    pub fn latex_subset<L: Leaf>(&mut self, latex: &str, var: &str) -> Result<Tree<L>, String> {
        let e = convert_latex(latex_options(), latex).map_err(|e| e.to_string())?;
        let e = me::expr::flatten(e);
        let none = || format!("'{latex}' names no subset of the reals");
        let var = self.convert_text(var).unwrap_or_else(|_| Expr::sym(var));
        match super::subset::Subset::read(&me::to_intervals(&e), &var) {
            super::subset::Subset::Invalid => Err(none()),
            subset => to_tree(&subset.expr(&var, false)).ok_or_else(none),
        }
    }

    /// The size `h` has read as a matrix input reads a value (ADR 0041,
    /// decision 8): a matrix's own, a tuple's or vector's `n` by 1, the
    /// transpose of one (`(a, b)^T`, `(a, b)'`) 1 by `n`, anything else 1
    /// by 1.
    pub fn matrix_size(&self, h: Handle) -> (u32, u32) {
        match grid_of(&self.exprs[h.index()]) {
            Grid::Matrix(m) => (m.rows(), m.cols()),
            Grid::Column(xs) => (xs.len() as u32, 1),
            Grid::Row(xs) => (1, xs.len() as u32),
            Grid::One(_) => (1, 1),
        }
    }

    /// The size of `h` as a matrix ([`Engine::as_matrix`]): as
    /// [`Engine::matrix_size`] reads it, but a list, which a matrix input
    /// holds as one entry, `n` by 1.
    pub fn columned_size(&self, h: Handle) -> (u32, u32) {
        match &self.exprs[h.index()] {
            Expr::Seq(me::expr::SeqKind::List, xs) => (xs.len() as u32, 1),
            _ => self.matrix_size(h),
        }
    }

    /// `h` read as [`Engine::columned_size`] reads it, made a matrix: a
    /// matrix itself, a tuple, a vector or a list `n` by 1, a transposed
    /// one 1 by `n`, anything else 1 by 1 (#2996).
    pub fn as_matrix(&mut self, h: Handle) -> Handle {
        if let Expr::Seq(me::expr::SeqKind::List, xs) = &self.exprs[h.index()] {
            let m = me::Mat::new(xs.len() as u32, 1, xs.clone());
            return self.push(m.map(Expr::Matrix).unwrap_or(Expr::Blank));
        }
        let m = match grid_of(&self.exprs[h.index()]) {
            Grid::Matrix(_) => return h,
            Grid::Column(xs) => me::Mat::new(xs.len() as u32, 1, xs.to_vec()),
            Grid::Row(xs) => me::Mat::new(1, xs.len() as u32, xs.to_vec()),
            Grid::One(e) => me::Mat::new(1, 1, vec![e.clone()]),
        };
        let e = m.map(Expr::Matrix).unwrap_or(Expr::Blank);
        self.push(e)
    }

    /// `h` with its entries as a matrix ([`Engine::as_matrix`]) those of
    /// `d`, its shape kept; none for a `d` of another size.
    pub fn with_matrix(&mut self, h: Handle, d: Handle) -> Option<Handle> {
        if self.matrix_size(h) != self.matrix_size(d) {
            return None;
        }
        let d = self.as_matrix(d);
        let Expr::Matrix(m) = &self.exprs[d.index()] else {
            return None;
        };
        let e = match &self.exprs[h.index()] {
            Expr::Matrix(_) => return Some(d),
            e => with_vector_entries(e, m.entries().to_vec())?,
        };
        Some(self.push(e))
    }

    /// `h` with its rows, or with `cols` its columns
    /// ([`Engine::matrix_lines`]), those listed in `d`, each a matrix of
    /// one row or column or a vector of as many entries; its shape kept,
    /// none for another size.
    pub fn with_matrix_lines(&mut self, h: Handle, d: Handle, cols: bool) -> Option<Handle> {
        let (r, c) = self.matrix_size(h);
        let (n, len) = if cols { (c, r) } else { (r, c) };
        let lines = Self::list_items(&self.exprs[d.index()])?;
        let lines: Vec<Vec<Expr>> = lines.iter().map(vector_entries).collect();
        if lines.len() != n as usize || lines.iter().any(|l| l.len() != len as usize) {
            return None;
        }
        let at = |i: u32, j: u32| {
            let (line, k) = if cols { (j, i) } else { (i, j) };
            lines.get(line as usize)?.get(k as usize).cloned()
        };
        let entries: Option<Vec<Expr>> = (0..r)
            .flat_map(|i| (0..c).map(move |j| (i, j)))
            .map(|(i, j)| at(i, j))
            .collect();
        let m = self.push(Expr::Matrix(me::Mat::new(r, c, entries?)?));
        self.with_matrix(h, m)
    }

    /// The matrix `fit` makes of the operator's inputs `value`.
    pub fn fitted_matrix(&mut self, fit: &MatrixFit, value: &dyn Fn(usize) -> f64) -> Handle {
        let (rows, cols) = fit.size;
        if rows as usize * cols as usize > crate::limits::MAX_MATRIX_ENTRIES {
            return self.blank();
        }
        let m = me::Mat::generate(rows, cols, |r, c| self.fitted_entry(fit, value, r, c));
        self.push(Expr::Matrix(m))
    }

    /// The entry at row `r` and column `c`, from 0, of the matrix `fit`
    /// makes.
    fn fitted_entry(
        &mut self,
        fit: &MatrixFit,
        value: &dyn Fn(usize) -> f64,
        r: u32,
        c: u32,
    ) -> Expr {
        let k = match (fit.place(r, c), &fit.whole) {
            (Place::Whole(i), Some((_, entries))) => return entries[i].clone(),
            (Place::Input(k), _) => k,
            (Place::Whole(_) | Place::Fill, _) => 0,
        };
        let h = input_math(self, value(k));
        self.exprs[h.index()].clone()
    }

    /// What makes `fit` the matrix `d`: each of the operator's inputs that
    /// changes, by position, and its new value. None for a `d` of another
    /// size, or one that changes an entry nothing holds.
    pub fn unfitted(
        &mut self,
        fit: &MatrixFit,
        value: &dyn Fn(usize) -> f64,
        d: Handle,
    ) -> Option<Vec<(usize, Handle)>> {
        let (rows, cols) = fit.size;
        let Expr::Matrix(d) = self.exprs[d.index()].clone() else {
            return None;
        };
        if (d.rows(), d.cols()) != (rows, cols) {
            return None;
        }
        let mut whole: Option<Vec<Expr>> = None;
        let mut out = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                let want = d.get(r, c)?;
                if self.fitted_entry(fit, value, r, c) == *want {
                    continue;
                }
                match (fit.place(r, c), &fit.whole) {
                    (Place::Whole(i), Some((_, entries))) => {
                        whole.get_or_insert_with(|| entries.clone())[i] = want.clone();
                    }
                    (Place::Input(k), _) => {
                        let h = self.push(want.clone());
                        out.push((k, h));
                    }
                    (Place::Whole(_) | Place::Fill, _) => return None,
                }
            }
        }
        if let (Some(entries), Some((h, _))) = (whole, &fit.whole) {
            let m = me::Mat::new(fit.held.0, fit.held.1, entries)?;
            let m = self.push(Expr::Matrix(m));
            out.push((1, self.with_matrix(*h, m)?));
        }
        Some(out)
    }

    /// The list of `h`'s rows, read as [`Engine::as_matrix`] reads it,
    /// each a vector of its entries; with `cols`, of its columns, each one
    /// too: a matrix's `rows` and `columns` (math.entries, #3495). With
    /// `matrices`, each is a matrix of that one row or column.
    pub fn matrix_lines(&mut self, h: Handle, cols: bool, matrices: bool) -> Handle {
        let m = self.as_matrix(h);
        let lines = match &self.exprs[m.index()] {
            Expr::Matrix(m) => {
                let (r, c) = (m.rows(), m.cols());
                let at = |i: u32, j: u32| m.entries()[(i * c + j) as usize].clone();
                let lines: Vec<Vec<Expr>> = if cols {
                    (0..c).map(|j| (0..r).map(|i| at(i, j)).collect()).collect()
                } else {
                    (0..r).map(|i| (0..c).map(|j| at(i, j)).collect()).collect()
                };
                lines
            }
            _ => Vec::new(),
        };
        let line = |line: Vec<Expr>| {
            let n = line.len() as u32;
            let (rows, columns) = if cols { (n, 1) } else { (1, n) };
            match me::Mat::new(rows, columns, line.clone()) {
                Some(m) if matrices => Expr::Matrix(m),
                _ => Expr::Seq(me::expr::SeqKind::Vector, line),
            }
        };
        let e = Expr::Seq(
            me::expr::SeqKind::List,
            lines.into_iter().map(line).collect(),
        );
        self.push(e)
    }

    /// The list of `rows` and `cols`: a math input's `matrixSize` (#2996).
    pub fn matrix_size_list(&mut self, rows: u32, cols: u32) -> Handle {
        let e = Expr::Seq(
            me::expr::SeqKind::List,
            vec![number(f64::from(rows)), number(f64::from(cols))],
        );
        self.push(e)
    }

    /// Entry (`row`, `col`), from 1, of `h` read as [`Engine::matrix_size`]
    /// reads it; none past its size.
    pub fn matrix_entry(&mut self, h: Handle, row: u32, col: u32) -> Option<Handle> {
        let e = match grid_of(&self.exprs[h.index()]) {
            Grid::Matrix(m) => m.get(row.wrapping_sub(1), col.wrapping_sub(1)).cloned(),
            Grid::Column(xs) if col == 1 => xs.get(row.wrapping_sub(1) as usize).cloned(),
            Grid::Row(xs) if row == 1 => xs.get(col.wrapping_sub(1) as usize).cloned(),
            Grid::One(e) if row == 1 && col == 1 => Some(e.clone()),
            _ => None,
        }?;
        Some(self.push(e))
    }

    /// `h` made `rows` by `cols`: its entries kept where both fit, the
    /// rest blank. A tuple or vector stays one while one column is asked
    /// for, a transposed one while one row is; anything else becomes a
    /// matrix, as the current core's matrix input resizes a bound value.
    pub fn resize_matrix(&mut self, h: Handle, rows: u32, cols: u32) -> Handle {
        self.resize_matrix_from(h, rows, cols, None, None)
    }

    /// `h` made `rows` by `cols` as [`Engine::resize_matrix`] makes it, an
    /// entry the resize adds taken from `memory` at its row and column
    /// where it has one that isn't blank (a bound matrix input's largest
    /// grid, ADR 0094), else `default` (its `defaultEntry`, #5249), else
    /// blank.
    pub fn resize_matrix_from(
        &mut self,
        h: Handle,
        rows: u32,
        cols: u32,
        memory: Option<Handle>,
        default: Option<Handle>,
    ) -> Handle {
        let e = self.exprs[h.index()].clone();
        let memory = memory.map(|m| self.exprs[m.index()].clone());
        let default = default.map_or(Expr::Blank, |d| self.exprs[d.index()].clone());
        let fill = |r: u32, c: u32| {
            memory
                .as_ref()
                .and_then(|m| grid_entry(m, r, c))
                .filter(|e| !matches!(e, Expr::Blank))
                .unwrap_or_else(|| default.clone())
        };
        let resized = |xs: Vec<Expr>, n: u32, at: &dyn Fn(u32) -> Expr| -> Vec<Expr> {
            let mut xs = xs;
            let have = xs.len() as u32;
            xs.truncate(n as usize);
            xs.extend((have..n).map(at));
            xs
        };
        let out = match e {
            Expr::Seq(kind, xs) if is_vector(kind) && cols == 1 => {
                Expr::Seq(kind, resized(xs, rows, &|r| fill(r, 0)))
            }
            Expr::Pow(base, t) if is_transpose(&base, &t) && rows == 1 => match *base {
                Expr::Seq(kind, xs) => Expr::Pow(
                    Box::new(Expr::Seq(kind, resized(xs, cols, &|c| fill(0, c)))),
                    t,
                ),
                _ => unreachable!("a transpose of a vector"),
            },
            Expr::Prime(base)
                if rows == 1 && matches!(&*base, Expr::Seq(k, _) if is_vector(*k)) =>
            {
                match *base {
                    Expr::Seq(kind, xs) => Expr::Prime(Box::new(Expr::Seq(
                        kind,
                        resized(xs, cols, &|c| fill(0, c)),
                    ))),
                    _ => unreachable!("a transpose of a vector"),
                }
            }
            e => {
                let old = e.clone();
                let m = me::Mat::generate(rows, cols, |r, c| {
                    grid_entry(&old, r, c).unwrap_or_else(|| fill(r, c))
                });
                Expr::Matrix(m)
            }
        };
        self.push(out)
    }

    /// The largest grid a bound matrix input has had (ADR 0094): `h`
    /// read as a grid ([`Engine::matrix_size`]) over `memory`, the grid
    /// before, as large as both, each entry `h`'s where it has one, else
    /// `memory`'s, else blank.
    pub fn remember_grid(&mut self, memory: Option<Handle>, h: Handle) -> Handle {
        let (r1, c1) = self.matrix_size(h);
        let (r0, c0) = memory.map_or((0, 0), |m| self.matrix_size(m));
        let now = self.exprs[h.index()].clone();
        let before = memory.map(|m| self.exprs[m.index()].clone());
        let m = me::Mat::generate(r0.max(r1), c0.max(c1), |r, c| {
            grid_entry(&now, r, c)
                .or_else(|| before.as_ref().and_then(|b| grid_entry(b, r, c)))
                .unwrap_or(Expr::Blank)
        });
        self.push(Expr::Matrix(m))
    }

    /// The cell each entry of a matrix's template is, by row, when the
    /// entry is one cell leaf alone, as (cell, is math): the entries a
    /// `<matrix>` instantiates ([`Post::Matrix`](crate::program::Post::Matrix)).
    pub fn template_entry_cells(&self, template: Handle) -> Vec<Option<(u32, bool)>> {
        let one = |e: &Expr| match e {
            Expr::Sym(s) => leaf_of(&s.name()),
            _ => None,
        };
        match &self.exprs[template.index()] {
            Expr::Seq(me::expr::SeqKind::List, xs) if xs.len() > 1 => xs.iter().map(one).collect(),
            e => vec![one(e)],
        }
    }

    /// The cell leaves of `template`, as (cell, is math), one for each place
    /// a leaf stands.
    pub fn template_leaves(&self, template: Handle) -> Vec<(u32, bool)> {
        fn walk(e: &Expr, out: &mut Vec<(u32, bool)>) {
            if let Expr::Sym(s) = e {
                out.extend(leaf_of(&s.name()));
            }
            for c in e.children() {
                walk(c, out);
            }
        }
        let mut out = Vec::new();
        walk(&self.exprs[template.index()], &mut out);
        out
    }

    /// `template` solved for its one changeable leaf (one of `changeable`),
    /// as (cell, is math, value): what the leaf is for the template to be
    /// `desired`, the other leaves at their current values (`value_of` a
    /// cell's, as a math or a number). It runs back through sums, products,
    /// negations and division by a constant, however nested, and a constant
    /// or an entry may be an expression (INTERACTION-1.3): `2$a+1` set to 11
    /// gives `a` 5, and set to `y`, `y/2 - 1/2`. A tuple (or list) set to one
    /// of as many entries is solved entry by entry (INTERACTION-2.4), a tuple
    /// in it too; an entry that is already what is asked keeps its leaf (its
    /// value `None`), and a leaf two entries give takes the first. Empty when nothing is
    /// solved: no changeable leaf or more than one, a power, a factor of
    /// zero or with a vector (INTERACTION-2.2), or a tuple of another count
    /// anywhere in it. A decimal typed is that decimal unless `exact` (ADR
    /// 0141). [`Self::template_reach`] says which leaves that can be.
    pub fn solve_template(
        &mut self,
        template: Handle,
        desired: Handle,
        exact: bool,
        changeable: &dyn Fn(u32) -> bool,
        value_of: &dyn Fn(u32) -> Option<f64>,
    ) -> Vec<(u32, bool, Option<Handle>)> {
        let t = self.exprs[template.index()].clone();
        let Some(d) = self.exprs.get(desired.index()).cloned() else {
            return Vec::new();
        };
        // One math alone takes what is asked, as it is.
        if let Expr::Sym(s) = &t
            && let Some((cell, true)) = leaf_of(&s.name())
        {
            return if changeable(cell) {
                vec![(cell, true, Some(desired))]
            } else {
                Vec::new()
            };
        }
        if entries_of(&t).is_none() {
            return self
                .solve_scalar(&t, &d, exact, changeable, value_of)
                .map(|(cell, math, w)| (cell, math, Some(w)))
                .into_iter()
                .collect();
        }
        let mut out = Vec::new();
        if self.template_fits(template, desired) {
            self.solve_entries(&t, &d, exact, changeable, value_of, &mut out);
        }
        out
    }

    /// [`Self::solve_template`] of a tuple `t`, what it writes added to
    /// `out`, for a `d` it fits.
    fn solve_entries(
        &mut self,
        t: &Expr,
        d: &Expr,
        exact: bool,
        changeable: &dyn Fn(u32) -> bool,
        value_of: &dyn Fn(u32) -> Option<f64>,
        out: &mut Vec<(u32, bool, Option<Handle>)>,
    ) {
        let (Some((_, ts)), Some((_, ds))) = (entries_of(t), entries_of(d)) else {
            return;
        };
        for (te, de) in ts.iter().zip(ds) {
            if entries_of(te).is_some() {
                self.solve_entries(te, de, exact, changeable, value_of, out);
                continue;
            }
            let dh = self.push(de.clone());
            let leaf = match te {
                Expr::Sym(s) => leaf_of(&s.name()),
                _ => None,
            };
            let bind = match leaf {
                Some((cell, math)) if math || self.evaluate(dh, None).is_finite() => {
                    Some((cell, math, Some(dh)))
                }
                _ => {
                    let solved = self.solve_scalar(te, de, exact, changeable, value_of);
                    // An entry a write only carries is what it was.
                    let kept = solved.is_some() && self.is_value_of(te, dh, value_of);
                    solved.map(|(cell, math, w)| (cell, math, (!kept).then_some(w)))
                }
            };
            if let Some(b) = bind
                && out.iter().all(|&(cell, _, _)| cell != b.0)
            {
                out.push(b);
            }
        }
    }

    /// Whether `template` is one math it reads, and nothing else (`$m`).
    pub fn template_is_one_math(&self, template: Handle) -> bool {
        matches!(&self.exprs[template.index()], Expr::Sym(s)
            if leaf_of(&s.name()).is_some_and(|(_, math)| math))
    }

    /// Whether `desired` has the entries `template` has, in each tuple in it
    /// too, and the same constant where an entry is one (`(($a, 1), $b)`,
    /// whose `1` takes no other): what [`Self::solve_template`] solves entry
    /// by entry.
    pub fn template_fits(&mut self, template: Handle, desired: Handle) -> bool {
        fn has_leaf(e: &Expr) -> bool {
            matches!(e, Expr::Sym(s) if leaf_of(&s.name()).is_some())
                || e.children().into_iter().any(has_leaf)
        }
        fn fits<'e>(t: &'e Expr, d: &'e Expr, constants: &mut Vec<(&'e Expr, &'e Expr)>) -> bool {
            let list = |k| k == me::expr::SeqKind::List;
            match (entries_of(t), entries_of(d)) {
                (None, _) => {
                    if !has_leaf(t) {
                        constants.push((t, d));
                    }
                    true
                }
                (Some((tk, ts)), Some((dk, ds))) => {
                    list(tk) == list(dk)
                        && ts.len() == ds.len()
                        && ts.iter().zip(ds).all(|(t, d)| fits(t, d, constants))
                }
                _ => false,
            }
        }
        let t = &self.exprs[template.index()];
        // A formula that is no tuple is solved whole.
        if entries_of(t).is_none() {
            return desired.index() < self.exprs.len();
        }
        let mut constants = Vec::new();
        if !self
            .exprs
            .get(desired.index())
            .is_some_and(|d| fits(t, d, &mut constants))
        {
            return false;
        }
        let constants: Vec<(Expr, Expr)> = constants
            .into_iter()
            .filter(|(t, d)| t != d)
            .map(|(t, d)| (t.clone(), d.clone()))
            .collect();
        constants.into_iter().all(|(t, d)| {
            let (t, d) = (self.push(t), self.push(d));
            self.equals(t, d)
        })
    }

    /// The places of the leaves of `template` that
    /// [`Self::solve_template`] can write, of the leaves `changeable` (by
    /// cell): the one of a formula, or each entry's of a tuple.
    pub fn template_reach(&self, template: Handle, changeable: &dyn Fn(u32) -> bool) -> Vec<u32> {
        let mut todo = vec![&self.exprs[template.index()]];
        let mut out = Vec::new();
        while let Some(e) = todo.pop() {
            match entries_of(e) {
                Some((_, xs)) => todo.extend(xs),
                None => out.extend(reach_scalar(e, changeable)),
            }
        }
        out
    }

    /// Whether a change to `template` goes entry by entry: a tuple, a
    /// vector or a list.
    pub fn template_has_entries(&self, template: Handle) -> bool {
        entries_of(&self.exprs[template.index()]).is_some()
    }

    /// Whether the template `t`, its leaves at their values, is the number
    /// `h` is.
    fn is_value_of(&mut self, t: &Expr, h: Handle, value_of: &dyn Fn(u32) -> Option<f64>) -> bool {
        let Some(now) = self.filled(t, value_of) else {
            return false;
        };
        let now = self.push(now);
        let v = self.evaluate(h, None);
        v.is_finite() && self.evaluate(now, None) == v
    }

    /// The template `t` with each leaf at its current value; None when one
    /// has none.
    fn filled(&self, t: &Expr, value_of: &dyn Fn(u32) -> Option<f64>) -> Option<Expr> {
        fn leaves(e: &Expr, out: &mut Vec<String>) {
            if let Expr::Sym(s) = e {
                out.push(s.name().to_string());
            }
            for c in e.children() {
                leaves(c, out);
            }
        }
        let mut names = Vec::new();
        leaves(t, &mut names);
        let mut subs: HashMap<String, Expr> = HashMap::new();
        for name in names {
            let Some((cell, math)) = leaf_of(&name) else {
                continue;
            };
            let v = value_of(cell)?;
            let e = if math {
                self.exprs.get(Handle::from_value(v).index())?.clone()
            } else {
                number(v)
            };
            subs.insert(name, e);
        }
        Some(me::substitute(t, &subs))
    }

    /// [`Self::solve_template`] of a template that is no tuple.
    fn solve_scalar(
        &mut self,
        t: &Expr,
        d: &Expr,
        exact: bool,
        changeable: &dyn Fn(u32) -> bool,
        value_of: &dyn Fn(u32) -> Option<f64>,
    ) -> Option<(u32, bool, Handle)> {
        fn any(e: &Expr, is: &dyn Fn(&Expr) -> bool) -> bool {
            is(e) || e.children().into_iter().any(|c| any(c, is))
        }
        let blank = |e: &Expr| any(e, &|e| matches!(e, Expr::Blank));
        if changeable_in(t, changeable) != 1 || blank(d) {
            return None;
        }
        let mut t = t;
        let mut d = if exact { d.clone() } else { with_decimals(d) };
        loop {
            t = match t {
                Expr::Sym(s) => {
                    let (cell, math) = leaf_of(&s.name())?;
                    let w = me::simplify(&me::expand(&d));
                    return Some((cell, math, self.push(w)));
                }
                Expr::Neg(x) => {
                    d = Expr::Neg(Box::new(d));
                    x
                }
                Expr::Add(xs) | Expr::Mul(xs) => {
                    let at = xs.iter().position(|x| changeable_in(x, changeable) == 1)?;
                    let mut others = Vec::with_capacity(xs.len());
                    for (_, x) in xs.iter().enumerate().filter(|&(j, _)| j != at) {
                        others.push(self.filled(x, value_of)?);
                    }
                    if others.iter().any(blank) {
                        return None;
                    }
                    if matches!(t, Expr::Add(_)) {
                        if !others.is_empty() {
                            d = Expr::Add(vec![d, Expr::Neg(Box::new(Expr::Add(others)))]);
                        }
                    } else {
                        let k = Expr::Mul(others);
                        if !self.divides(&k) {
                            return None;
                        }
                        d = Expr::Div(Box::new(d), Box::new(k));
                    }
                    &xs[at]
                }
                Expr::Div(a, b) if changeable_in(b, changeable) == 0 => {
                    let k = self.filled(b, value_of)?;
                    if blank(&k) || !self.divides(&k) {
                        return None;
                    }
                    d = Expr::Mul(vec![d, k]);
                    a
                }
                _ => return None,
            };
        }
    }

    /// `h` with its decimals as decimals ([`with_decimals`]).
    pub fn decimals(&mut self, h: Handle) -> Handle {
        let e = with_decimals(&self.exprs[h.index()]);
        self.push(e)
    }

    /// Whether the constant `k` can be divided by: it is no zero, no
    /// infinity, and has no vector or matrix in it.
    fn divides(&mut self, k: &Expr) -> bool {
        fn grid(e: &Expr) -> bool {
            matches!(e, Expr::Seq(..) | Expr::Matrix(_)) || e.children().into_iter().any(grid)
        }
        let simple = me::simplify(k);
        let h = self.push(simple);
        let v = self.evaluate(h, None);
        !grid(k) && v != 0.0 && !v.is_infinite()
    }

    /// The entries of `h`, by row, when it is a `rows` by `cols` matrix.
    pub fn matrix_entries(&mut self, h: Handle, rows: u32, cols: u32) -> Option<Vec<Handle>> {
        let Expr::Matrix(m) = &self.exprs[h.index()] else {
            return None;
        };
        if (m.rows(), m.cols()) != (rows, cols) {
            return None;
        }
        let xs = m.entries().to_vec();
        Some(xs.into_iter().map(|e| self.push(e)).collect())
    }

    /// The entries of `h`, by row, when it is a `rows` by `cols` matrix, or
    /// a tuple or vector read as a column, or one transposed as a row, as a
    /// matrix input reads a value written whole to it (#5249).
    pub fn grid_entries(&mut self, h: Handle, rows: u32, cols: u32) -> Option<Vec<Handle>> {
        let e = &self.exprs[h.index()];
        if matches!(grid_of(e), Grid::One(_)) || self.matrix_size(h) != (rows, cols) {
            return None;
        }
        let e = e.clone();
        let xs: Option<Vec<Expr>> = (0..rows)
            .flat_map(|r| (0..cols).map(move |c| (r, c)))
            .map(|(r, c)| grid_entry(&e, r, c))
            .collect();
        Some(xs?.into_iter().map(|e| self.push(e)).collect())
    }

    /// The `rows` by `cols` matrix whose entries, by row, are the
    /// expressions `entries` hold (a math cell's handle each; NaN the
    /// blank): a matrix input's value (ADR 0045). The blank expression when
    /// they do not fill it.
    pub fn grid(&mut self, rows: u32, cols: u32, entries: &[f64]) -> Handle {
        let xs: Vec<Expr> = entries
            .iter()
            .map(|&v| {
                if v.is_nan() {
                    Expr::Blank
                } else {
                    self.exprs[Handle::from_value(v).index()].clone()
                }
            })
            .collect();
        let e = me::Mat::new(rows, cols, xs)
            .map(Expr::Matrix)
            .unwrap_or(Expr::Blank);
        self.push(e)
    }

    /// The entries of the value `e` (ADR 0041, decision 8): a list's,
    /// tuple's, vector's or array's; a scalar is its one entry, the blank
    /// expression none.
    fn entries_of(e: &Expr) -> Option<&[Expr]> {
        use me::expr::SeqKind;
        match e {
            Expr::Seq(
                SeqKind::List
                | SeqKind::Tuple
                | SeqKind::Vector
                | SeqKind::AltVector
                | SeqKind::Array,
                xs,
            ) => Some(xs),
            _ => None,
        }
    }

    /// How many entries `h` holds: a list's, tuple's, vector's or
    /// array's, or those of a vector transposed (#5155) or of a matrix of
    /// one row or column; 1 for a scalar, any other matrix or the blank
    /// expression, as the current core counts a math's dimensions.
    pub fn count(&self, h: Handle) -> usize {
        let e = &self.exprs[h.index()];
        match (Self::entries_of(e), grid_of(e)) {
            (Some(xs), _) | (None, Grid::Row(xs)) => xs.len(),
            (None, Grid::Matrix(m)) if m.rows() == 1 || m.cols() == 1 => m.entries().len(),
            _ => 1,
        }
    }

    /// Whether the value `h` holds has entries an author's index names
    /// (NAMES-1.3): a list's, tuple's, vector's or array's, or a matrix's
    /// rows. A scalar's and the blank's do not.
    pub fn has_entries(&self, h: Handle) -> bool {
        let e = &self.exprs[h.index()];
        rows_of(e).is_some() || Self::entries_of(e).is_some()
    }

    /// Coordinate `k` (1-based) of the value `h` holds (`.x`): the
    /// tuple's or vector's entry, one written transposed (`(1, 2)'`)
    /// included; no other value has coordinates (LISTS-1.3, #5155).
    pub fn coordinate(&mut self, h: Handle, k: f64) -> Option<Handle> {
        let (Grid::Column(xs) | Grid::Row(xs)) = grid_of(&self.exprs[h.index()]) else {
            return None;
        };
        let x = xs[Self::entry_at(k, xs.len())?].clone();
        Some(self.push(x))
    }

    /// `h` with coordinate `k` (1-based) replaced by `d`, still transposed
    /// where it is. None where it has no such coordinate; the blank takes
    /// `d` as its first entry ([`Engine::with_entry`]).
    pub fn with_coordinate(&mut self, h: Handle, k: f64, d: Handle) -> Option<Handle> {
        let e = &self.exprs[h.index()];
        if matches!(e, Expr::Blank) {
            return self.with_entry(h, k, d);
        }
        let (Grid::Column(xs) | Grid::Row(xs)) = grid_of(e) else {
            return None;
        };
        let mut xs = xs.to_vec();
        let at = Self::entry_at(k, xs.len())?;
        xs[at] = self.exprs[d.index()].clone();
        let e = with_vector_entries(e, xs)?;
        Some(self.push(e))
    }

    /// Whether `h` holds a matrix, read by its rows.
    pub fn is_a_matrix(&self, h: Handle) -> bool {
        rows_of(&self.exprs[h.index()]).is_some()
    }

    /// Whether `h` may be a point's coordinates: not an array, a set or an
    /// interval, which only `( )` and `⟨ ⟩` make (LISTS-2.9).
    pub fn is_coordinates(&self, h: Handle) -> bool {
        use me::expr::SeqKind;
        !matches!(
            self.exprs[h.index()],
            Expr::Seq(SeqKind::Array | SeqKind::Set, _) | Expr::Interval { .. }
        )
    }

    /// Whether `h` holds a scalar that is not the blank: a value an
    /// author's index names nothing of, so none is written through it. The
    /// blank takes what is typed as its first entry.
    pub fn is_scalar_value(&self, h: Handle) -> bool {
        !self.has_entries(h) && !matches!(self.exprs[h.index()], Expr::Blank)
    }

    /// Arithmetic on tuples written as the tuple it gives (`2(3,4)`,
    /// `(1,1)+(2,2)`, `x(1,2)`): the sums and scalar multiples moved
    /// inside, each entry's numbers evaluated, a tuple of `n` entries.
    /// None for anything else, a tuple written as one among it, and for
    /// tuples of different counts, which have no sum (INTERACTION-1.6,
    /// #4857).
    pub fn tuple_arithmetic(&mut self, h: Handle, n: usize) -> Option<Handle> {
        let e = tuple_arithmetic(&self.exprs[h.index()], n)?;
        Some(self.push(e))
    }

    /// `h`, or the tuple it gives where it is arithmetic on tuples
    /// (`(1,2)+(3,4)` is `(4,6)`), of any count: what a coordinate of it
    /// reads (#5745).
    pub fn as_tuple(&mut self, h: Handle) -> Handle {
        match tuple_arithmetic_of_any(&self.exprs[h.index()]) {
            Some(e) => self.push(e),
            None => h,
        }
    }

    /// Whether `h` is a tuple, or arithmetic on tuples that gives one: no
    /// one coordinate (INTERACTION-1.6, #4857).
    pub fn gives_entries(&self, h: Handle) -> bool {
        use me::expr::SeqKind;
        let e = &self.exprs[h.index()];
        matches!(
            e,
            Expr::Seq(SeqKind::Tuple | SeqKind::Vector | SeqKind::AltVector, _)
        ) || tuple_arithmetic_of_any(e).is_some()
    }

    /// `d` as [`Self::tuple_arithmetic`] gives it where `like` is a tuple
    /// or a vector, of as many entries as `like`; else `d` (#4857).
    pub fn tuple_arithmetic_like(&mut self, d: Handle, like: Handle) -> Handle {
        use me::expr::SeqKind;
        match &self.exprs[like.index()] {
            Expr::Seq(SeqKind::Tuple | SeqKind::Vector | SeqKind::AltVector, xs) => {
                let n = xs.len();
                self.tuple_arithmetic(d, n).unwrap_or(d)
            }
            _ => d,
        }
    }

    /// The position (0-based) entry `k` (1-based) of `n` names: none for
    /// an index that is no integer from 1 to `n` (ADR 0041, decision 3).
    fn entry_at(k: f64, n: usize) -> Option<usize> {
        // An index is rounded to an integer (NAMES-1.3).
        let k = k.round();
        (k >= 1.0 && k <= n as f64).then(|| k as usize - 1)
    }

    /// Entry `k` (1-based) of the value `h` holds, a projection inside
    /// the handle (ADR 0041, decision 2): a scalar's first entry is
    /// itself; none past the count. The index is rounded (NAMES-1.3). A
    /// matrix is read by rows, row `k` a vector of its entries (NAMES-1.3), and a
    /// vector transposed (`(a, b)^T`, `(a, b)'`) as its one row, so `[i][j]`
    /// is entry (i, j) of a matrix, as a matrix input reads a value (ADR
    /// 0060).
    pub fn entry(&mut self, h: Handle, k: f64) -> Option<Handle> {
        let e = &self.exprs[h.index()];
        if matches!(e, Expr::Blank) {
            return (h == too_long()).then_some(h);
        }
        if let Some(rows) = rows_of(e) {
            let x = rows.get(Self::entry_at(k, rows.len())?)?.clone();
            return Some(self.push(x));
        }
        match Self::entries_of(e) {
            Some(xs) => {
                let x = xs[Self::entry_at(k, xs.len())?].clone();
                Some(self.push(x))
            }
            None => Self::entry_at(k, 1).map(|_| h),
        }
    }

    /// `h` with entry `k` (1-based) replaced by `d`, its head kept; a
    /// scalar's first entry is `d` itself. None for an index that names
    /// no entry. A matrix's row `k` takes `d`'s entries, as many as its
    /// columns (one alone for one column); a transposed vector's one row
    /// takes them all, still transposed (ADR 0060). The blank expression
    /// is a scalar: a blank entry of a vector a bound matrix input grew
    /// takes what is typed into its box.
    pub fn with_entry(&mut self, h: Handle, k: f64, d: Handle) -> Option<Handle> {
        let e = &self.exprs[h.index()];
        let dx = &self.exprs[d.index()];
        let d_entries = || match Self::entries_of(dx) {
            Some(xs) => xs.to_vec(),
            None => vec![dx.clone()],
        };
        let out = match e {
            Expr::Matrix(m) => {
                let i = Self::entry_at(k, m.rows() as usize)?;
                let row = d_entries();
                if row.len() != m.cols() as usize {
                    return None;
                }
                let cols = m.cols() as usize;
                let mut xs = m.entries().to_vec();
                xs[i * cols..(i + 1) * cols].clone_from_slice(&row);
                Expr::Matrix(me::Mat::new(m.rows(), m.cols(), xs)?)
            }
            Expr::Pow(base, t) if is_transpose(base, t) => {
                Self::entry_at(k, 1)?;
                let Expr::Seq(kind, _) = &**base else {
                    return None;
                };
                Expr::Pow(Box::new(Expr::Seq(*kind, d_entries())), t.clone())
            }
            Expr::Prime(base) if matches!(&**base, Expr::Seq(kind, _) if is_vector(*kind)) => {
                Self::entry_at(k, 1)?;
                let Expr::Seq(kind, _) = &**base else {
                    return None;
                };
                Expr::Prime(Box::new(Expr::Seq(*kind, d_entries())))
            }
            Expr::Seq(kind, xs) => {
                Self::entries_of(e)?;
                let i = Self::entry_at(k, xs.len())?;
                let mut xs = xs.clone();
                xs[i] = dx.clone();
                Expr::Seq(*kind, xs)
            }
            _ => return Self::entry_at(k, 1).map(|_| d),
        };
        Some(self.push(out))
    }

    /// The items of `e` read as a list's entries (ADR 0063, ADR 0041
    /// decision 5's `mergeMathLists`): a list's items; none for anything
    /// else, which is one entry, itself.
    fn list_items(e: &Expr) -> Option<&[Expr]> {
        match e {
            Expr::Seq(me::expr::SeqKind::List, xs) => Some(xs),
            _ => None,
        }
    }

    /// How many entries `h` holds read as a list's (ADR 0063): a list's
    /// items, else 1 (a tuple, a point, a scalar, the blank expression).
    /// `h` read as a list's, its first `max` items where it has more (a
    /// list with `maxNumber`, ACTIONS-1.4); else `h` itself.
    pub fn list_at_most(&mut self, h: Handle, max: usize) -> Handle {
        match Self::list_items(&self.exprs[h.index()]) {
            Some(xs) if xs.len() > max => {
                let e = Expr::Seq(me::expr::SeqKind::List, xs[..max].to_vec());
                self.push(e)
            }
            _ => h,
        }
    }

    /// `h` read as a list's, each item the number it evaluates to (a list
    /// of numbers', VALUES-2.3); `h` itself where each is written as one.
    pub fn list_numbers(&mut self, h: Handle) -> Handle {
        let items = Self::list_items(&self.exprs[h.index()]).map(<[_]>::to_vec);
        let one = items.is_none();
        let items = items.unwrap_or_else(|| vec![self.exprs[h.index()].clone()]);
        let is_number = |x: &Expr| match x {
            Expr::Num(_) => true,
            Expr::Neg(x) => matches!(**x, Expr::Num(_)),
            _ => false,
        };
        if items.iter().all(is_number) {
            return h;
        }
        let numbers: Vec<Expr> = items
            .iter()
            .map(|x| {
                let at = self.push(x.clone());
                number(self.evaluate(at, None))
            })
            .collect();
        self.push(match one {
            true => numbers.into_iter().next().expect("one item"),
            false => Expr::Seq(me::expr::SeqKind::List, numbers),
        })
    }

    /// Whether `v` is the handle of a list (`1, 2`): not a tuple, a
    /// scalar, the blank or no handle.
    pub fn is_list(&self, v: f64) -> bool {
        !v.is_nan()
            && v >= 0.0
            && v.fract() == 0.0
            && (v as usize) < self.exprs.len()
            && Self::list_items(&self.exprs[v as usize]).is_some()
    }

    /// Whether every item of `h`, read as a list's, is a number; the blank
    /// alone holds none.
    pub fn holds_numbers(&mut self, h: Handle) -> bool {
        self.is_the_blank(h)
            || (1..=self.list_count(h)).all(|k| {
                self.list_item(h, k as f64)
                    .is_none_or(|item| !self.evaluate(item, None).is_nan())
            })
    }

    /// The empty list: no entry, read as a list's (ACTIONS-1.4).
    pub fn empty_list(&mut self) -> Handle {
        self.push(Expr::Seq(me::expr::SeqKind::List, Vec::new()))
    }

    /// How many entries `h` holds, read as a list's (ADR 0063): a list's
    /// items, else 1.
    pub fn list_count(&self, h: Handle) -> usize {
        Self::list_items(&self.exprs[h.index()]).map_or(1, <[_]>::len)
    }

    /// Entry `k` (1-based) of `h` read as a list's (ADR 0063): a list's
    /// item, else `h` itself as entry 1; none past the count or for an
    /// index that is no integer.
    pub fn list_item(&mut self, h: Handle, k: f64) -> Option<Handle> {
        match Self::list_items(&self.exprs[h.index()]) {
            Some(xs) => {
                let x = xs[Self::entry_at(k, xs.len())?].clone();
                Some(self.push(x))
            }
            None => Self::entry_at(k, 1).map(|_| h),
        }
    }

    /// Row `k`'s anchor (1-based) in `anchors`, the list of `(x, y)`
    /// tuples a sort or a shuffle keeps for the rows it makes (#4378):
    /// `(0, 0)` where it holds none, or none there.
    pub fn row_anchor(&mut self, anchors: Option<Handle>, k: usize) -> (f64, f64) {
        let item = anchors
            .and_then(|h| Self::list_items(&self.exprs[h.index()]).map(<[Expr]>::to_vec))
            .and_then(|xs| xs.get(k.checked_sub(1)?).cloned());
        match item {
            Some(Expr::Seq(_, xy)) if xy.len() == 2 => {
                let v = self.values_of(&xy);
                let or_zero = |v: f64| if v.is_nan() { 0.0 } else { v };
                (or_zero(v[0]), or_zero(v[1]))
            }
            _ => (0.0, 0.0),
        }
    }

    /// `anchors` with row `k`'s anchor `(x, y)`, as [`Engine::row_anchor`]
    /// reads it: the list grown with `(0, 0)`s to hold it.
    pub fn with_row_anchor(&mut self, anchors: Option<Handle>, k: usize, x: f64, y: f64) -> Handle {
        let mut xs = anchors
            .and_then(|h| Self::list_items(&self.exprs[h.index()]).map(<[Expr]>::to_vec))
            .unwrap_or_default();
        let tuple =
            |x: f64, y: f64| Expr::Seq(me::expr::SeqKind::Tuple, vec![number(x), number(y)]);
        while xs.len() < k {
            xs.push(tuple(0.0, 0.0));
        }
        if k >= 1 {
            xs[k - 1] = tuple(x, y);
        }
        self.push(Expr::Seq(me::expr::SeqKind::List, xs))
    }

    /// `h` with entry `k` (1-based), read as a list's, replaced by `d`:
    /// the list with that item replaced, or `d` itself for entry 1 of
    /// what is no list. None for an index that names no entry.
    pub fn with_list_item(&mut self, h: Handle, k: f64, d: Handle) -> Option<Handle> {
        let dx = self.exprs[d.index()].clone();
        match &self.exprs[h.index()] {
            Expr::Seq(me::expr::SeqKind::List, xs) => {
                let i = Self::entry_at(k, xs.len())?;
                let mut xs = xs.clone();
                xs[i] = dx;
                Some(self.push(Expr::Seq(me::expr::SeqKind::List, xs)))
            }
            _ => Self::entry_at(k, 1).map(|_| d),
        }
    }

    /// The number each of `xs` evaluates to, NaN for one with none.
    fn values_of(&mut self, xs: &[Expr]) -> Vec<f64> {
        xs.iter()
            .map(|x| {
                let h = self.push(x.clone());
                self.evaluate(h, None)
            })
            .collect()
    }

    /// The reduction `op` of the entries of `h`, read as a list's (ADR
    /// 0063), as an operator over those entries spells it (ADR 0043): a
    /// sum, a product, the mean as the sum over the count, a call of the
    /// function (`min`, `max`, `gcd`, `lcm`, `median`), `mod` of exactly
    /// two, and the variance (a `population`'s, else a sample's) or its
    /// square root. The blank expression for none, or for `mod` of any
    /// other number. A sum, a product or a mean of entries that are all
    /// numbers is that number (ADR 0095), and so are the other reductions
    /// of numbers; a sum of none is 0.
    pub fn reduce_entries(&mut self, h: Handle, op: Reduction, population: bool) -> Handle {
        let xs: Vec<Expr> = match Self::list_items(&self.exprs[h.index()]) {
            Some(xs) => xs.to_vec(),
            None => vec![self.exprs[h.index()].clone()],
        };
        let n = xs.len();
        // A statistic passes over an item with no finite value, and a
        // position is one of any item.
        if matches!(
            op,
            Reduction::Statistic(_)
                | Reduction::ArgMin
                | Reduction::ArgMax
                | Reduction::IndexOf
                | Reduction::SearchSorted { .. }
        ) {
            let vs = self.values_of(&xs);
            let v = op.eval(&vs);
            return if v.is_nan() {
                self.push(Expr::Blank)
            } else {
                self.num(v)
            };
        }
        // A sum of none is 0 and a product 1 (sum.md, product.md); another
        // reduction of none the blank.
        if n == 0 {
            return match op {
                Reduction::Sum => self.num(0.0),
                Reduction::Product => self.num(1.0),
                _ => self.push(Expr::Blank),
            };
        }
        // One item has no sample variance (variance.md).
        if n == 1 && !population && matches!(op, Reduction::Variance | Reduction::StandardDeviation)
        {
            return self.push(Expr::Blank);
        }
        // An item of a list of numbers that is no number leaves no value,
        // where `max` would pass over it.
        if xs
            .iter()
            .any(|x| matches!(x, Expr::Num(v) if v.to_f64().is_nan()))
        {
            return self.num(f64::NAN);
        }
        // A sum, a product or a mean of numbers is a number (ADR 0095),
        // as the current core computes one over numbers.
        let is_number = |x: &Expr| match x {
            Expr::Num(_) => true,
            Expr::Neg(x) => matches!(**x, Expr::Num(_)),
            _ => false,
        };
        // So is a min, a max, a median, a variance or a standard deviation
        // of numbers: the expression is `max(…)` only where an item has no
        // numerical value (#4176).
        if xs.iter().all(is_number)
            && matches!(
                op,
                Reduction::Min
                    | Reduction::Max
                    | Reduction::Median
                    | Reduction::Variance
                    | Reduction::StandardDeviation
            )
        {
            let mut vs: Vec<f64> = xs
                .iter()
                .map(|x| {
                    let h = self.push(x.clone());
                    self.evaluate(h, None)
                })
                .collect();
            let m = n as f64;
            let v = match op {
                Reduction::Min => vs.iter().copied().fold(f64::INFINITY, f64::min),
                Reduction::Max => vs.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                Reduction::Median => {
                    vs.order_by(f64::total_cmp);
                    if n % 2 == 1 {
                        vs[n / 2]
                    } else {
                        (vs[n / 2 - 1] + vs[n / 2]) / 2.0
                    }
                }
                _ => {
                    let mean = vs.iter().sum::<f64>() / m;
                    let ss: f64 = vs.iter().map(|v| (v - mean) * (v - mean)).sum();
                    let var = ss / if population { m } else { m - 1.0 };
                    if op == Reduction::StandardDeviation {
                        var.sqrt()
                    } else {
                        var
                    }
                }
            };
            if !v.is_nan() {
                return self.num(v);
            }
        }
        // So is a gcd, an lcm or a mod of numbers it takes.
        if matches!(op, Reduction::Gcd | Reduction::Lcm) || op == Reduction::Mod && n == 2 {
            let vs = self.values_of(&xs);
            let v = op.eval(&vs);
            // Of a number that isn't whole a gcd is no number.
            if xs.iter().all(is_number) && (!v.is_nan() || op != Reduction::Mod) {
                return self.num(v);
            }
        }
        let numeric = matches!(op, Reduction::Sum | Reduction::Product | Reduction::Mean)
            && xs.iter().all(is_number);
        // A min or a max of entries that each have a numerical value is
        // the least or the greatest of them, as written (`2/3`): a max
        // compares its items by value (max.md, min.md).
        if matches!(op, Reduction::Min | Reduction::Max) {
            let values: Vec<f64> = xs
                .iter()
                .map(|x| {
                    let h = self.push(x.clone());
                    self.evaluate(h, None)
                })
                .collect();
            if values.iter().all(|v| !v.is_nan()) {
                let mut best = 0;
                for (i, &v) in values.iter().enumerate() {
                    let better = match op {
                        Reduction::Min => v < values[best],
                        _ => v > values[best],
                    };
                    if better {
                        best = i;
                    }
                }
                return self.push(xs[best].clone());
            }
        }
        let call = |f: &str, xs: Vec<Expr>| Expr::Apply(Box::new(Expr::sym(f)), xs);
        let sum = |xs: Vec<Expr>| match <[Expr; 1]>::try_from(xs) {
            Ok([x]) => x,
            Err(xs) => Expr::Add(xs),
        };
        let e = match op {
            Reduction::Sum => sum(xs),
            Reduction::Product if n == 1 => xs.into_iter().next().expect("one entry"),
            Reduction::Product => Expr::Mul(xs),
            Reduction::Mean => Expr::Div(Box::new(sum(xs)), Box::new(number(n as f64))),
            Reduction::Min => call("min", xs),
            Reduction::Max => call("max", xs),
            Reduction::Gcd => call("gcd", xs),
            Reduction::Lcm => call("lcm", xs),
            Reduction::Median => call("median", xs),
            Reduction::Mod if n == 2 => call("mod", xs),
            Reduction::Variance | Reduction::StandardDeviation => {
                let squares = sum(xs
                    .iter()
                    .map(|x| Expr::Pow(Box::new(x.clone()), Box::new(number(2.0))))
                    .collect());
                let total = Expr::Pow(Box::new(sum(xs)), Box::new(number(2.0)));
                let spread = Expr::Div(
                    Box::new(minus(
                        squares,
                        Expr::Div(Box::new(total), Box::new(number(n as f64))),
                    )),
                    Box::new(number(if population { n } else { n - 1 } as f64)),
                );
                if op == Reduction::StandardDeviation {
                    apply("sqrt", spread)
                } else {
                    spread
                }
            }
            _ => Expr::Blank,
        };
        let h = self.push(e);
        if numeric {
            let v = self.evaluate(h, None);
            if !v.is_nan() {
                return self.num(v);
            }
        }
        h
    }

    /// Whether `h` is within what a text as written may be
    /// ([`MAX_WRITTEN_DEPTH`](crate::limits::MAX_WRITTEN_DEPTH),
    /// [`MAX_WRITTEN_NODES`](crate::limits::MAX_WRITTEN_NODES)), read no further.
    pub(crate) fn is_short(&self, h: Handle) -> bool {
        fn within(e: &Expr, depth: usize, nodes: &mut usize) -> bool {
            let Some(left) = nodes.checked_sub(1).filter(|_| depth > 0) else {
                return false;
            };
            *nodes = left;
            e.children()
                .into_iter()
                .all(|x| within(x, depth - 1, nodes))
        }
        let mut nodes = crate::limits::MAX_WRITTEN_NODES;
        self.exprs
            .get(h.index())
            .is_some_and(|e| within(e, crate::limits::MAX_WRITTEN_DEPTH, &mut nodes))
    }

    /// Whether `h` is an exact number: an integer or a fraction, not a
    /// decimal (which an entry writes as a decimal) or a float a numerical
    /// evaluation made (ADR 0141).
    pub fn is_exact_number(&self, h: Handle) -> bool {
        fn exact(e: &Expr) -> bool {
            match e {
                // A decimal typed is written as a decimal: no exact form.
                Expr::Num(n) => !matches!(
                    n,
                    Number::Float(_) | Number::Rat(_, _, me::num::Spelling::Decimal)
                ),
                Expr::Neg(x) => exact(x),
                _ => false,
            }
        }
        self.exprs.get(h.index()).is_some_and(exact)
    }

    /// The exact number `text` writes, simplified as the current core
    /// simplifies a coordinate (`2/4` is 1/2, `sqrt(2)/2` stays): none for
    /// text that comes to a decimal, or that is no finite number (ADR
    /// 0141).
    pub fn exact_of_text(&mut self, text: &str) -> Option<Handle> {
        let tree = self.parse_tree::<crate::CellIdx>(text).ok()?;
        let h = self.import(&tree);
        self.exact_of(h)
    }

    /// The finite number `h`, simplified, where that is more than a decimal
    /// or an integer: `2e`, `1/3`, `sqrt(2)`, `1.5e`, not `1.5` or `4`.
    pub fn exact_of(&mut self, h: Handle) -> Option<Handle> {
        fn plain(e: &Expr) -> bool {
            match e {
                Expr::Num(Number::Rat(_, _, me::num::Spelling::Decimal) | Number::Float(_)) => true,
                Expr::Num(Number::Rat(..)) => false,
                Expr::Num(_) | Expr::Blank => true,
                Expr::Neg(x) => plain(x),
                _ => false,
            }
        }
        let e = self.exprs.get(h.index())?;
        if plain(e) {
            return None;
        }
        let e = me::simplify(e);
        if plain(&e) {
            return None;
        }
        let h = self.push(e);
        self.evaluate(h, None).is_finite().then_some(h)
    }

    /// Whether `h`, as parsed, is a decimal literal (`2.5`): a rational
    /// number as written, which the parser keeps exact but a reader typed as
    /// a decimal (ADR 0141). A fraction typed (`5/2`) is a quotient until
    /// simplified.
    pub fn is_decimal_literal(&self, h: Handle) -> bool {
        fn decimal(e: &Expr) -> bool {
            match e {
                Expr::Num(n) => matches!(n, Number::Rat(..) | Number::Float(_)),
                Expr::Neg(x) => decimal(x),
                _ => false,
            }
        }
        self.exprs.get(h.index()).is_some_and(decimal)
    }

    /// `a op b` simplified, each a math (`Some(handle)`) or a number, when
    /// it is an exact number ([`Self::is_exact_number`]): a lowered math's
    /// arithmetic on the exact number a reader typed (ADR 0141). `op` is
    /// `+`, `-`, `*`, `/`, or `n` for the negation of `a`. None for another
    /// result, or a number that is no finite one.
    pub fn exact_arith(
        &mut self,
        op: char,
        a: (Option<Handle>, f64),
        b: (Option<Handle>, f64),
    ) -> Option<Handle> {
        let h = self.arith(op, a, b)?;
        self.is_exact_number(h).then_some(h)
    }

    /// `a op b` as [`Self::exact_arith`] takes them, when it is an exact
    /// number of any form ([`Self::exact_of`]): `0 + π` is `π`. A vector's
    /// head is its tail plus its displacement as math (#5322).
    pub fn exact_math_arith(
        &mut self,
        op: char,
        a: (Option<Handle>, f64),
        b: (Option<Handle>, f64),
    ) -> Option<Handle> {
        let h = self.arith(op, a, b)?;
        self.exact_of(h)
    }

    /// `a op b` simplified, each a math or a number.
    fn arith(
        &mut self,
        op: char,
        a: (Option<Handle>, f64),
        b: (Option<Handle>, f64),
    ) -> Option<Handle> {
        let operand = |this: &Self, (h, v): (Option<Handle>, f64)| -> Option<Expr> {
            match h {
                Some(h) => this.exprs.get(h.index()).cloned(),
                None if v.is_finite() && v.fract() == 0.0 && v.abs() < 9.0e15 => {
                    Some(Expr::Num(Number::Int(v as i64)))
                }
                None if v.is_finite() => Some(number(v)),
                None => None,
            }
        };
        let x = operand(self, a)?;
        let e = match op {
            'n' => Expr::Neg(Box::new(x)),
            _ => {
                let y = operand(self, b)?;
                match op {
                    '+' => Expr::Add(vec![x, y]),
                    '-' => Expr::Add(vec![x, Expr::Neg(Box::new(y))]),
                    '*' => Expr::Mul(vec![x, y]),
                    '/' => Expr::Mul(vec![
                        x,
                        Expr::Pow(Box::new(y), Box::new(Expr::Num(Number::Int(-1)))),
                    ]),
                    _ => return None,
                }
            }
        };
        Some(self.push(me::simplify(&e)))
    }

    /// `h` simplified.
    pub fn simplify(&mut self, h: Handle) -> Handle {
        let e = &self.exprs[h.index()];
        let e = me::simplify(to_simplify(e).as_ref().unwrap_or(e));
        self.push(e)
    }

    /// `h` simplified under the assumptions `assumptions` holds (a
    /// relation, an `and` of them, or a list of either, each added as the
    /// current core's `normalizeMathExpression` adds them), expanded first
    /// when `expand` says (ADR 0104).
    pub fn simplify_assuming(
        &mut self,
        h: Handle,
        assumptions: Option<Handle>,
        expand: bool,
    ) -> Handle {
        let mut set = me::assumptions::Assumptions::new();
        if let Some(a) = assumptions {
            match &self.exprs[a.index()] {
                Expr::Seq(me::expr::SeqKind::List, xs) => xs.iter().for_each(|x| set.add(x)),
                Expr::Blank => {}
                a => set.add(a),
            }
        }
        let e = &self.exprs[h.index()];
        let e = to_simplify(e).unwrap_or_else(|| e.clone());
        let e = if expand { me::expand(&e) } else { e };
        let e = me::simplify_with(&e, &set);
        self.push(e)
    }

    /// `h` expanded; it does not simplify first.
    pub fn expand(&mut self, h: Handle) -> Handle {
        let e = &self.exprs[h.index()];
        let e = me::expand(super::matrices::multiplied(e).as_ref().unwrap_or(e));
        self.push(e)
    }

    /// `h` with the symbol `var` replaced by `with`'s expression: a
    /// function evaluated symbolically (ADR 0081).
    pub fn substitute(&mut self, h: Handle, var: &str, with: Handle) -> Handle {
        let mut subs = HashMap::with_capacity(1);
        subs.insert(var.to_string(), self.exprs[with.index()].clone());
        let e = me::substitute(&self.exprs[h.index()], &subs);
        self.push(e)
    }

    /// The names of the symbols `h` is, a function's variables (ADR
    /// 0081): one symbol, or a tuple or vector of them; none for anything
    /// else.
    pub fn symbols(&self, h: Handle) -> Option<Vec<String>> {
        // A subscripted one (`x_1`) by its flat name, as the current core
        // reads a variable.
        let name = |x: &Expr| match me::subscripts_to_strings(x) {
            Expr::Sym(s) => Some(s.name()),
            _ => None,
        };
        let e = &self.exprs[h.index()];
        match Self::entries_of(e) {
            Some(xs) => xs.iter().map(name).collect(),
            None => name(e).map(|n| vec![n]),
        }
    }

    /// The entries of the value `h` holds, each stored: a list's, tuple's
    /// or vector's; none for a scalar.
    pub fn entries(&mut self, h: Handle) -> Option<Vec<Handle>> {
        let xs = Self::entries_of(&self.exprs[h.index()])?.to_vec();
        Some(xs.into_iter().map(|x| self.push(x)).collect())
    }

    /// `h` with each symbol of `names` replaced by the expression of the
    /// handle at its place in `with`, all at once (ADR 0081), a tuple it
    /// gives made a vector, as the current core gives a function's
    /// several outputs.
    pub fn substitute_all(&mut self, h: Handle, names: &[String], with: &[Handle]) -> Handle {
        // An ODE system's solution has no formula: at a number, its value,
        // and at a blank the blank (VALUES-2.3).
        if super::ode::of(&self.exprs[h.index()]).is_some() {
            let x = match with {
                [x] => self.evaluate(*x, None),
                _ => f64::NAN,
            };
            if crate::program::is_missing(x) {
                return self.blank();
            }
            let y = self.ode_value(h, x);
            // Blank while what it is computed from is (#5590).
            if crate::program::is_missing(y) {
                return self.blank();
            }
            return self.num(y);
        }
        let subs: HashMap<String, Expr> = names
            .iter()
            .zip(with)
            .map(|(n, w)| (n.clone(), self.exprs[w.index()].clone()))
            .collect();
        // Its subscripted symbols by their flat names, as the variables
        // are (`symbols`), and back.
        let flat = me::subscripts_to_strings(&self.exprs[h.index()]);
        let e = me::strings_to_subscripts(&me::substitute(&flat, &subs));
        // A function with no formula applied in it, where its input is now
        // a number, is its value there.
        let e = super::applied::resolved(self, &e, &[], &[]).unwrap_or(e);
        self.push(as_vector(e))
    }

    /// `h` as a function applied again and again takes it (a
    /// `<functionIterates>`): an exact number of over
    /// [`MAX_EXACT_BITS`] bits its decimal, as the current core's is once
    /// it is that large, since `x(1-x)` doubles its digits each time. An
    /// expression of over [`crate::limits::MAX_INPUT_NODES`] nodes, which `x(1-x)` doubles
    /// too, is its number, and none where a symbol leaves it without one.
    pub(crate) fn bounded_input(&mut self, h: Handle) -> Option<Handle> {
        use me::num::BigNumber;
        let e = &self.exprs[h.index()];
        if let Expr::Num(Number::Big(n)) = e {
            let bits = match &**n {
                BigNumber::Int(i) => i.bits(),
                BigNumber::Rat(r, _) => r.numer().bits().max(r.denom().bits()),
            };
            if bits > MAX_EXACT_BITS {
                let v = Number::Big(n.clone()).to_f64();
                return Some(self.num(v));
            }
            return Some(h);
        }
        if self.is_bounded(h) {
            return Some(h);
        }
        let v = self.evaluate(h, None);
        v.is_finite().then(|| self.num(v))
    }

    /// Whether `h` has at most [`crate::limits::MAX_INPUT_NODES`] nodes
    /// and is at most [`crate::limits::MAX_INPUT_DEPTH`] deep.
    pub(crate) fn is_bounded(&self, h: Handle) -> bool {
        nodes_under(
            &self.exprs[h.index()],
            crate::limits::MAX_INPUT_DEPTH,
            &mut { crate::limits::MAX_INPUT_NODES },
        )
    }

    /// `h` evaluated with each symbol of `names` bound to the number at
    /// its place in `values` (ADR 0081): a number, or a vector of numbers
    /// when `h` is a tuple or vector, each entry evaluated; NaN where it
    /// has no real value.
    pub fn evaluate_all(&mut self, h: Handle, names: &[String], values: &[f64]) -> Handle {
        if super::ode::of(&self.exprs[h.index()]).is_some() {
            let y = match values {
                [x] if crate::program::is_missing(*x) => return self.blank(),
                [x] => self.ode_value(h, *x),
                _ => f64::NAN,
            };
            if crate::program::is_missing(y) {
                return self.blank();
            }
            return self.num(y);
        }
        let b: HashMap<String, f64> = names.iter().cloned().zip(values.iter().copied()).collect();
        let e = self.exprs[h.index()].clone();
        let h = match super::applied::resolved(self, &e, names, values) {
            Some(e) => self.push(e),
            None => h,
        };
        // Arithmetic on tuples is the tuple it gives (#5834).
        let h = self.as_tuple(h);
        let at = |e: &Expr| {
            if has_blank(e) {
                // Computed from a blank, a blank (VALUES-2.3).
                Expr::Blank
            } else {
                number(real(me::evaluate_fast_f64(
                    snapped(e, &b, false).as_ref().unwrap_or(e),
                    &b,
                )))
            }
        };
        let flat = me::subscripts_to_strings(&self.exprs[h.index()]);
        let e = match Self::entries_of(&flat) {
            Some(xs) => Expr::Seq(me::expr::SeqKind::Vector, xs.iter().map(at).collect()),
            None => at(&flat),
        };
        self.push(e)
    }

    /// The tuple of the numbers `vs` (ADR 0081: a function's domains).
    pub fn pack(&mut self, vs: &[f64]) -> Handle {
        let e = Expr::Seq(
            me::expr::SeqKind::Tuple,
            vs.iter().map(|&v| number(v)).collect(),
        );
        self.push(e)
    }

    /// A function's domains, four numbers per variable (`lo`, `hi`, and
    /// whether each end is closed, 1): the list of their intervals, one
    /// per variable. An endpoint that is no number is the blank.
    pub fn domains(&mut self, vs: &[f64]) -> Handle {
        let end = |v: f64| if v.is_nan() { Expr::Blank } else { number(v) };
        let items: Vec<Expr> = vs
            .chunks_exact(4)
            .map(|d| Expr::Interval {
                endpoints: Box::new((end(d[0]), end(d[1]))),
                closed: (d[2] == 1.0, d[3] == 1.0),
            })
            .collect();
        self.push(Expr::Seq(me::expr::SeqKind::List, items))
    }

    /// The intervals `maths` are, one each or a list of them, as
    /// [`Self::domains`] reads them, four numbers each, into `out` while it
    /// has room: every one the whole line where they are too few or one is
    /// no interval.
    pub(crate) fn interval_ends(&mut self, maths: &[Option<Handle>], out: &mut [f64]) {
        let mut items = Vec::new();
        for h in maths {
            match h.map(|h| &self.exprs[h.index()]) {
                Some(Expr::Seq(me::expr::SeqKind::List, xs)) => items.extend(xs.iter().cloned()),
                Some(e) => items.push(e.clone()),
                None => items.push(Expr::Blank),
            }
        }
        items.truncate(out.len() / 4);
        let fits = items.len() == out.len() / 4
            && items.iter().all(|e| matches!(e, Expr::Interval { .. }));
        if !fits {
            for d in out.chunks_exact_mut(4) {
                d.copy_from_slice(&[f64::NEG_INFINITY, f64::INFINITY, 0.0, 0.0]);
            }
            return;
        }
        for (d, e) in out.chunks_exact_mut(4).zip(items) {
            let Expr::Interval { endpoints, closed } = e else {
                continue;
            };
            let mut end = |e: Expr| {
                let h = self.store(e);
                self.evaluate(h, None)
            };
            let (lo, hi) = (end(endpoints.0), end(endpoints.1));
            d.copy_from_slice(&[lo, hi, f64::from(closed.0), f64::from(closed.1)]);
        }
    }

    /// The coordinates of the points in the list `h`, two each: of a tuple
    /// or a vector of two its entries as numbers, NaN for one that is
    /// none; of any other item two NaN. One point alone is a list of it.
    pub(crate) fn point_list(&mut self, h: Handle) -> Vec<f64> {
        use me::expr::SeqKind;
        let items = match &self.exprs[h.index()] {
            Expr::Seq(SeqKind::List, xs) => xs.clone(),
            e => vec![e.clone()],
        };
        let mut out = Vec::with_capacity(2 * items.len());
        for e in items {
            match e {
                Expr::Seq(kind, xs) if is_vector(kind) && xs.len() == 2 => {
                    for x in xs {
                        out.push(match x {
                            Expr::Num(n) => n.to_f64(),
                            x => {
                                let h = self.store(x);
                                self.evaluate(h, None)
                            }
                        });
                    }
                }
                _ => out.extend([f64::NAN; 2]),
            }
        }
        out
    }

    /// The list of the expressions `hs`, in order, each of those `lists`
    /// marks (bit `i` for `hs[i]`) a list value whose items join (ADR 0041
    /// decision 5's `mergeMathLists`), none for a blank one, an empty
    /// list's: `$l 4` read as a list's new value is `$l`'s items and then
    /// 4 (ACTIONS-1.4). Each other is one item.
    pub fn joined_list(&mut self, hs: &[Handle], lists: u64) -> Handle {
        let mut items = Vec::with_capacity(hs.len());
        for (k, &h) in hs.iter().enumerate() {
            let e = &self.exprs[h.index()];
            if k < 64 && lists >> k & 1 == 1 {
                match Self::list_items(e) {
                    Some(xs) => items.extend_from_slice(xs),
                    None if self.is_wholly_blank(h) => {}
                    None => items.push(e.clone()),
                }
            } else {
                items.push(e.clone());
            }
        }
        self.push(Expr::Seq(me::expr::SeqKind::List, items))
    }

    /// What brackets of `shape` make of the items of `hs`, those `lists`
    /// marks lists whose items join ([`Engine::joined_list`]): one item
    /// itself and none the blank, but in braces a set of any count
    /// (LISTS-2.9).
    pub(crate) fn bracketed(&mut self, hs: &[Handle], lists: u64, shape: Shape) -> Handle {
        let mut items = Vec::with_capacity(hs.len());
        for (k, &h) in hs.iter().enumerate() {
            items.extend(self.bracket_items(h, k < 64 && lists >> k & 1 == 1));
        }
        let e = match items.len() {
            0 if shape != Shape::Set => Expr::Blank,
            1 if shape != Shape::Set => items.pop().expect("one item"),
            _ => shape_expr(shape, items),
        };
        self.push(e)
    }

    /// The items `h` gives between brackets: a list's, none for the blank,
    /// an empty list's, when it is one of `list`s; else itself.
    fn bracket_items(&self, h: Handle, list: bool) -> Vec<Expr> {
        let e = &self.exprs[h.index()];
        match Self::list_items(e) {
            Some(xs) if list => xs.to_vec(),
            None if list && self.is_wholly_blank(h) => Vec::new(),
            _ => vec![e.clone()],
        }
    }

    /// The value asked of each of `hs` when [`Engine::bracketed`] of them
    /// is asked to be `desired`: its items where they stand, `None` for an
    /// input whose items stay. None for a value in other brackets, or of
    /// another count of items.
    pub(crate) fn unbracketed(
        &mut self,
        hs: &[Handle],
        lists: u64,
        shape: Shape,
        desired: Handle,
    ) -> Option<Vec<Option<Handle>>> {
        let held: Vec<Vec<Expr>> = hs
            .iter()
            .enumerate()
            .map(|(k, &h)| self.bracket_items(h, k < 64 && lists >> k & 1 == 1))
            .collect();
        let total: usize = held.iter().map(Vec::len).sum();
        let want = self.exprs[desired.index()].clone();
        let mut items = if total == 1 && shape != Shape::Set {
            vec![want]
        } else {
            // The same brackets, read off what they make of nothing.
            match (shape_expr(shape, Vec::new()), want) {
                (Expr::Seq(kind, _), Expr::Seq(k, xs)) if k == kind && xs.len() == total => xs,
                _ => return None,
            }
        }
        .into_iter();
        let mut out = Vec::with_capacity(hs.len());
        for (&h, held) in hs.iter().zip(&held) {
            let mine: Vec<Expr> = items.by_ref().take(held.len()).collect();
            let same = mine.len() == held.len() && {
                let pairs: Vec<_> = mine.iter().cloned().zip(held.iter().cloned()).collect();
                pairs.into_iter().all(|(a, b)| {
                    let (a, b) = (self.push(a), self.push(b));
                    self.equals_syntax(a, b)
                })
            };
            out.push(if same {
                None
            } else if Self::list_items(&self.exprs[h.index()]).is_some() {
                Some(self.push(Expr::Seq(me::expr::SeqKind::List, mine)))
            } else {
                let one = mine.into_iter().next()?;
                Some(self.push(one))
            });
        }
        Some(out)
    }

    /// The tuple of the expressions `hs`, in order: a `<math>` written as
    /// a tuple, of its entries (ADR 0064 §1).
    pub fn list(&mut self, hs: &[Handle]) -> Handle {
        let e = Expr::Seq(
            me::expr::SeqKind::List,
            hs.iter().map(|h| self.exprs[h.index()].clone()).collect(),
        );
        self.push(e)
    }

    /// A `<periodicSet>`'s value (the current core's `PeriodicSet.js`):
    /// the union over `offsets` (a list's entries, else the one value) of
    /// `{offset + k period : min ≤ k ≤ max}`, the engine's
    /// `discrete_infinite_set` of `(offset, period, min, max)` tuples; the
    /// blank with no offset, one blank offset or a blank period. Second,
    /// whether two offsets differ by a multiple of the period, as numbers
    /// (1 or 0; 0 when the period is no number).
    pub fn periodic_set(
        &mut self,
        offsets: Handle,
        period: Handle,
        min: f64,
        max: f64,
    ) -> (Handle, f64) {
        let offsets: Vec<Expr> = match &self.exprs[offsets.index()] {
            Expr::Seq(me::expr::SeqKind::List, xs) => xs.clone(),
            e => vec![e.clone()],
        };
        let period_e = self.exprs[period.index()].clone();
        // Redundant: two offsets whose difference is a multiple of the
        // period, as numbers.
        let p = self.evaluate(period, None);
        let mut redundant = false;
        if p.is_finite() {
            let values: Vec<f64> = offsets
                .iter()
                .map(|o| {
                    let h = self.push(o.clone());
                    self.evaluate(h, None)
                })
                .collect();
            for (i, a) in values.iter().enumerate() {
                for b in &values[..i] {
                    let d = a - b;
                    if d.is_finite() && (d % p).abs() < 1e-10 * p {
                        redundant = true;
                    }
                }
            }
        }
        let blank = offsets.is_empty()
            || (offsets.len() == 1 && matches!(offsets[0], Expr::Blank))
            || matches!(period_e, Expr::Blank);
        if blank {
            return (self.blank(), f64::from(redundant));
        }
        let pieces = offsets
            .into_iter()
            .map(|o| {
                Expr::Seq(
                    me::expr::SeqKind::Tuple,
                    vec![o, period_e.clone(), number(min), number(max)],
                )
            })
            .collect();
        let set = Expr::OtherOp(me::Sym::new("discrete_infinite_set"), pieces);
        (self.push(set), f64::from(redundant))
    }

    /// A `<periodicSet>`'s `asList` (the current core's `PeriodicSet.js`):
    /// each distinct offset shifted into `[0, period)`, in order, then
    /// shifted by `k period` for each index `k` from `min` to `max` (-1 and
    /// 1 when not finite), between two `…`. The empty list when the period
    /// or an offset is no number.
    pub fn periodic_list(&mut self, offsets: Handle, period: Handle, min: f64, max: f64) -> Handle {
        let empty = Expr::Seq(me::expr::SeqKind::List, Vec::new());
        let offsets: Vec<Expr> = match &self.exprs[offsets.index()] {
            Expr::Seq(me::expr::SeqKind::List, xs) => xs.clone(),
            e => vec![e.clone()],
        };
        let p = self.evaluate(period, None);
        if !p.is_finite() || p == 0.0 {
            return self.push(empty);
        }
        let period_e = me::simplify(&self.exprs[period.index()]);
        let mut shifted: Vec<(f64, Expr)> = Vec::new();
        for o in offsets {
            let h = self.push(o.clone());
            let v = self.evaluate(h, None);
            if !v.is_finite() {
                return self.push(empty);
            }
            let k = (v / p).floor();
            let at = v - k * p;
            // An offset a multiple of the period from another is the same.
            if shifted
                .iter()
                .any(|(w, _)| (w - at).abs() < 1e-10 * p.abs().max(1.0))
            {
                continue;
            }
            let s = me::simplify(&minus(o, Expr::Mul(vec![number(k), period_e.clone()])));
            shifted.push((at, s));
        }
        shifted.order_by(|a, b| a.0.total_cmp(&b.0));
        let lo = if min.is_finite() { min.ceil() } else { -1.0 };
        let hi = if max.is_finite() { max.floor() } else { 1.0 };
        let mut items = vec![Expr::Ldots];
        let mut i = lo;
        while i <= hi && items.len() <= crate::limits::MAX_PERIODIC_LIST {
            for (_, s) in &shifted {
                let shift = Expr::Mul(vec![number(i), period_e.clone()]);
                items.push(me::simplify(&Expr::Add(vec![s.clone(), shift])));
            }
            i += 1.0;
        }
        items.push(Expr::Ldots);
        self.push(Expr::Seq(me::expr::SeqKind::List, items))
    }

    /// The tuple of `hs`.
    pub fn tuple(&mut self, hs: &[Handle]) -> Handle {
        let e = Expr::Seq(
            me::expr::SeqKind::Tuple,
            hs.iter().map(|h| self.exprs[h.index()].clone()).collect(),
        );
        self.push(e)
    }

    /// The numbers the tuple `h` holds ([`Engine::pack`]): an entry that
    /// is no number NaN; none for no tuple.
    pub fn numbers(&self, h: Handle) -> Option<Vec<f64>> {
        let Expr::Seq(me::expr::SeqKind::Tuple, xs) = &self.exprs[h.index()] else {
            return None;
        };
        Some(
            xs.iter()
                .map(|x| match x {
                    Expr::Num(n) => n.to_f64(),
                    Expr::Const(me::MathConst::Inf) => f64::INFINITY,
                    Expr::Const(me::MathConst::NegInf) => f64::NEG_INFINITY,
                    _ => f64::NAN,
                })
                .collect(),
        )
    }

    /// The blank expression, `＿`.
    pub fn blank(&mut self) -> Handle {
        self.push(Expr::Blank)
    }

    /// The numerator and the denominator of `h` as a fraction input's
    /// boxes show them, as the current core splits a value: a quotient's
    /// two operands, a negated quotient's with the sign in the numerator,
    /// the blank in both for the blank, anything else over 1.
    fn fraction_parts(&self, h: Handle) -> (Expr, Expr) {
        match &self.exprs[h.index()] {
            Expr::Div(a, b) => ((**a).clone(), (**b).clone()),
            Expr::Neg(x) if matches!(&**x, Expr::Div(..)) => {
                let Expr::Div(a, b) = &**x else {
                    unreachable!("matched above")
                };
                (Expr::Neg(a.clone()), (**b).clone())
            }
            Expr::Blank => (Expr::Blank, Expr::Blank),
            e => (e.clone(), number(1.0)),
        }
    }

    /// The fraction of a numerator and a denominator: their quotient, the
    /// blank when both are blank.
    fn fraction_of(&mut self, num: Expr, den: Expr) -> Handle {
        if matches!((&num, &den), (Expr::Blank, Expr::Blank)) {
            return self.blank();
        }
        self.push(Expr::Div(Box::new(num), Box::new(den)))
    }

    /// The numerator (or, with `den`, the denominator) of `h`, as a
    /// fraction input's box shows it ([`Self::fraction_parts`]).
    pub fn fraction_part(&mut self, h: Handle, den: bool) -> Handle {
        let (n, d) = self.fraction_parts(h);
        self.push(if den { d } else { n })
    }

    /// The fraction `num` over `den`, a fraction input's value from its
    /// boxes: a missing one is the blank, and the blank while both are.
    pub fn fraction_of_parts(&mut self, num: Option<Handle>, den: Option<Handle>) -> Handle {
        let part = |h: Option<Handle>| h.map_or(Expr::Blank, |h| self.exprs[h.index()].clone());
        let (n, d) = (part(num), part(den));
        let h = self.fraction_of(n, d);
        self.as_fraction(h)
    }

    /// `h` with its numerator (or, with `den`, its denominator) replaced
    /// by `d`: the fraction a fraction input bound to `h` writes when a
    /// student types into that box.
    pub fn with_fraction_part(&mut self, h: Handle, den: bool, d: Handle) -> Handle {
        let (n, m) = self.fraction_parts(h);
        let d = self.exprs[d.index()].clone();
        if den {
            self.fraction_of(n, d)
        } else {
            self.fraction_of(d, m)
        }
    }

    /// `h` as a fraction input's fraction: its numerator over its
    /// denominator ([`Self::fraction_parts`]), the blank when both are
    /// blank (`＿/＿` too), as the current core's.
    pub fn as_fraction(&mut self, h: Handle) -> Handle {
        if matches!(&self.exprs[h.index()], Expr::Div(..)) {
            let (n, d) = self.fraction_parts(h);
            if !matches!((&n, &d), (Expr::Blank, Expr::Blank)) {
                return h;
            }
        }
        let (n, d) = self.fraction_parts(h);
        self.fraction_of(n, d)
    }

    /// `h`, or the blank where it is a value of entries or an interval,
    /// which measures no angle.
    pub fn as_measure(&mut self, h: Handle) -> Handle {
        match &self.exprs[h.index()] {
            Expr::Seq(..) | Expr::Interval { .. } | Expr::Matrix(..) => self.push(Expr::Blank),
            _ => h,
        }
    }

    /// Whether `h` may be nothing at all: the blank, or one cell's number,
    /// which may be.
    pub(crate) fn may_be_nothing(&self, h: Handle) -> bool {
        let one_cell = || matches!(self.exprs[h.index()], Expr::Sym(_));
        self.is_the_blank(h) || (self.leaves.contains_key(&h) && one_cell())
    }

    /// Whether `h` is the blank expression, and nothing else.
    pub fn is_the_blank(&self, h: Handle) -> bool {
        matches!(self.exprs[h.index()], Expr::Blank)
    }

    /// The symbolic number that stands for `h` (ADR 0139), marked when it
    /// holds a blank.
    pub(crate) fn symbolic_number(&self, h: Handle) -> f64 {
        if self.is_blank(h) {
            crate::program::symbolic_with_blank(h.get())
        } else {
            crate::program::symbolic(h.get())
        }
    }

    /// Whether `h` is the number NaN: a number with no value read as a
    /// math, which equals nothing (#4342).
    pub fn is_nan_number(&self, h: Handle) -> bool {
        matches!(&self.exprs[h.index()], Expr::Num(n) if n.to_f64().is_nan())
    }

    /// Whether `h` is or holds the blank expression.
    pub fn is_blank(&self, h: Handle) -> bool {
        has_blank(&self.exprs[h.index()])
    }

    /// The derivative of `h` with respect to `var`.
    pub fn derivative(&mut self, h: Handle, var: &str) -> Handle {
        let e = derivative_of(&self.exprs[h.index()], var);
        self.push(e)
    }

    /// `f` of the expression `h`, or, when `h` is an interpolated or a
    /// piecewise function's pieces (`evalExpr`, a list of a tuple per
    /// piece), the pieces with `f` of the expression of each: an operator
    /// on a function that has no formula is one on each of its pieces.
    pub(crate) fn over_pieces(
        &mut self,
        h: Handle,
        f: &mut dyn FnMut(&mut Self, Handle) -> Handle,
    ) -> Handle {
        use me::expr::SeqKind;
        let Some(pieces) = super::piecewise::rows_of_pieces(&self.exprs[h.index()]) else {
            return f(self, h);
        };
        let pieces = pieces
            .into_iter()
            .map(|mut piece| {
                let of = self.push(piece[0].clone());
                let of = self.over_pieces(of, f);
                piece[0] = self.exprs[of.index()].clone();
                Expr::Seq(SeqKind::Tuple, piece)
            })
            .collect();
        self.push(Expr::Seq(SeqKind::List, pieces))
    }

    /// `h` with its values held between `lo` and `hi`, as `max(lo, min(hi,
    /// h))`, spelled with `abs` so it stays a tree (a template, a curve's
    /// tape): `(|h - lo| - |h - hi| + lo + hi) / 2`. Bounds out of order
    /// hold every value at `lo`, as the max of the min does.
    pub fn clamp(&mut self, h: Handle, lo: f64, hi: f64) -> Handle {
        if lo > hi {
            return self.num(lo);
        }
        let e = &self.exprs[h.index()];
        let abs_minus = |b: f64| apply("abs", minus(e.clone(), number(b)));
        let sum = Expr::Add(vec![
            abs_minus(lo),
            Expr::Neg(Box::new(abs_minus(hi))),
            number(lo),
            number(hi),
        ]);
        self.push(Expr::Div(Box::new(sum), Box::new(number(2.0))))
    }

    /// `h` with its values wrapped into the range from `lo` to `hi`, as
    /// `lo + mod(h - lo, hi - lo)`: `h - p floor((h - lo) / p)` with period
    /// `p`. Bounds in either order are the same range; equal bounds hold
    /// every value there.
    pub fn wrap_periodic(&mut self, h: Handle, lo: f64, hi: f64) -> Handle {
        if lo == hi {
            return self.num(lo);
        }
        let (lo, hi) = if lo > hi { (hi, lo) } else { (lo, hi) };
        let p = hi - lo;
        let e = &self.exprs[h.index()];
        let turns = apply(
            "floor",
            Expr::Div(Box::new(minus(e.clone(), number(lo))), Box::new(number(p))),
        );
        let wrapped = minus(e.clone(), Expr::Mul(vec![number(p), turns]));
        self.push(wrapped)
    }

    /// `f` of `h`'s value when it evaluates to a real number, else the
    /// function `name` applied to `h`: a one-input operator over math
    /// (`<abs>`, `<sign>`, `<floor>`, `<ceil>`), as the current core's
    /// computes one.
    pub fn apply_numeric(&mut self, h: Handle, name: &str, f: fn(f64) -> f64) -> Handle {
        // A list, each item (LISTS-1.9).
        if let Some(xs) = Self::list_items(&self.exprs[h.index()]) {
            let xs = xs.to_vec();
            let items: Vec<Expr> = xs
                .into_iter()
                .map(|x| {
                    let x = self.push(x);
                    let y = self.apply_numeric(x, name, f);
                    self.exprs[y.index()].clone()
                })
                .collect();
            return self.push(Expr::Seq(me::expr::SeqKind::List, items));
        }
        match real(evaluate_to_constant(&self.exprs[h.index()])) {
            v if v.is_finite() => self.num(f(v)),
            _ => {
                let e = apply(name, self.exprs[h.index()].clone());
                self.push(e)
            }
        }
    }

    /// `h` with every number in it rounded to `decimals` decimal places,
    /// after its numbers, constants and functions of numbers are made
    /// floats (`<round>`): `1/3` rounds, and `sin(2.1 x)` keeps its `x`.
    pub fn round_decimals(&mut self, h: Handle, decimals: i32) -> Handle {
        let e = self.floated(h);
        self.push(me::round_numbers_to_decimals(&e, decimals))
    }

    /// The value of `h` as a number, as math (`$m.number`, #3646): a real
    /// number, `a + b i` for a complex one, and the number NaN where it
    /// has none.
    pub fn number_math(&mut self, h: Handle) -> Handle {
        let e = &self.exprs[h.index()];
        let z = if has_blank(e) {
            None
        } else {
            evaluate_to_constant(e)
        };
        match z {
            Some(z) if z.im.abs() <= 1e-12 * z.re.abs().max(1.0) => self.num(z.re),
            Some(z) => {
                let re = if z.re.abs() <= 1e-12 * z.im.abs() {
                    String::new()
                } else {
                    format!("{} + ", z.re)
                };
                self.parse(&format!("{re}{} i", z.im))
                    .unwrap_or_else(|_| self.num(f64::NAN))
            }
            None => self.num(f64::NAN),
        }
    }

    /// Whether `h` is a number as it stands, not evaluated (`$m.isNumber`):
    /// `5` and `-5`, not `3+4`.
    pub fn is_number(&self, h: Handle) -> bool {
        // A finite one, as the current core's `Number.isFinite(tree)`: NaN
        // (a number operator's value that is none) is no number. A fraction
        // of integers is a quotient there, `152/3`, not a number (#2987);
        // a decimal is one.
        let number = |n: &Number| {
            n.to_f64().is_finite() && !matches!(n, Number::Rat(_, _, me::num::Spelling::Fraction))
        };
        match &self.exprs[h.index()] {
            Expr::Num(n) => number(n),
            Expr::Neg(x) => matches!(&**x, Expr::Num(n) if number(n)),
            _ => false,
        }
    }

    /// Whether `h` is a number written as one, `5` or `-5`, not `-(-5)`.
    pub(crate) fn is_signed_number(&self, h: Handle) -> bool {
        self.is_number(h)
            && match &self.exprs[h.index()] {
                Expr::Neg(x) => matches!(&**x, Expr::Num(n) if n.to_f64() >= 0.0),
                _ => true,
            }
    }

    /// `h` with every number in it rounded to `digits` significant digits,
    /// after floating them as [`Engine::round_decimals`] does.
    pub fn round_digits(&mut self, h: Handle, digits: i32) -> Handle {
        let e = self.floated(h);
        self.push(me::round_numbers_to_precision(&e, digits))
    }

    /// `h`'s numbers, constants and functions of numbers as floats.
    fn floated(&self, h: Handle) -> Expr {
        me::evaluate_numbers_evaluate_functions_with_digits(
            &self.exprs[h.index()],
            me::MaxDigits::Unlimited,
        )
    }

    /// `h` with its numbers folded, in the order written, and each one of
    /// magnitude below `threshold` made 0 (`<setSmallToZero>`), a term that
    /// is then 0 dropped from its sum (`setSmallToZero.threshold`, #5248).
    pub fn small_to_zero(&mut self, h: Handle, threshold: f64) -> Handle {
        let e = me::evaluate_numbers_preserve_order(&self.exprs[h.index()]);
        let mut e = me::set_small_zero(&e, threshold);
        drop_zeros(&mut e);
        self.push(e)
    }

    /// The value at `t` of the ODE system's solution `h` is a marker of
    /// (ADR 0118); NaN when `h` is none.
    fn ode_value(&mut self, h: Handle, t: f64) -> f64 {
        match super::ode::of(&self.exprs[h.index()]) {
            Some((k, system)) => {
                let system = system.clone();
                self.odes.value(k, &system, t)
            }
            None => f64::NAN,
        }
    }

    /// The marker of component `k` of an ODE system (ADR 0118), from its
    /// parts as [`super::ode::marker`] takes them, the right-hand sides
    /// each a handle (a math cell's) or a number.
    #[allow(clippy::too_many_arguments)]
    pub fn ode_marker(
        &mut self,
        k: usize,
        [t0, chunk, tol, max_iter]: [f64; 4],
        ind: Option<String>,
        vars: &[Option<String>],
        rhs: &[Result<Handle, f64>],
        x0: &[f64],
    ) -> Handle {
        let rhs = rhs
            .iter()
            .map(|r| match r {
                Ok(h) => me::subscripts_to_strings(&self.exprs[h.index()]),
                Err(v) => number(*v),
            })
            .collect();
        let e = super::ode::marker(k, t0, chunk, tol, max_iter, ind, vars, rhs, x0);
        self.push(e)
    }

    /// `h` with each function with no formula applied in it
    /// ([`super::applied`]) at a number, `var` bound, its value there, one
    /// at no number NaN; none when it holds none.
    fn resolved(&mut self, h: Handle, var: Option<(&str, f64)>) -> Option<Handle> {
        if !super::applied::has(&self.exprs[h.index()]) {
            return None;
        }
        let (names, values): (Vec<String>, Vec<f64>) =
            var.iter().map(|&(name, x)| (name.to_string(), x)).unzip();
        let e = self.exprs[h.index()].clone();
        let e = super::applied::resolved(self, &e, &names, &values)?;
        // One left is at no number.
        Some(if super::applied::has(&e) {
            if has_blank(&e) {
                self.blank()
            } else {
                self.num(f64::NAN)
            }
        } else {
            self.push(e)
        })
    }

    /// `e`, which applies a function (`super::applied`), at `var` = `x`.
    pub(crate) fn value_at(&mut self, e: &Expr, var: &str, x: f64) -> f64 {
        if let Some(y) = super::applied::value(e, var, x) {
            return y;
        }
        let e = super::applied::resolved(self, e, &[var.to_string()], &[x]);
        let Some(e) = e.filter(|e| !super::applied::has(e) && !has_blank(e)) else {
            return f64::NAN;
        };
        super::extrema::real_at(&e, &mut HashMap::new(), var, x)
    }

    /// The value `v` of a function as math: the blank where it has none
    /// ([`crate::program::MISSING`]), else the number.
    pub(crate) fn value(&mut self, v: f64) -> Handle {
        match crate::program::is_missing(v) {
            true => self.blank(),
            false => self.num(v),
        }
    }

    /// Evaluate to a real number with `var` bound; any other free symbol
    /// gives NaN. An ODE system's solution (ADR 0118) is its value at
    /// `var`'s.
    pub fn evaluate(&mut self, h: Handle, var: Option<(&str, f64)>) -> f64 {
        if var.is_some_and(|(_, x)| crate::program::is_missing(x)) {
            return crate::program::MISSING;
        }
        if super::ode::of(&self.exprs[h.index()]).is_some() {
            return var.map_or(f64::NAN, |(_, x)| self.ode_value(h, x));
        }
        // A list of one item, whose length the tick counts, is that item, as
        // one of a written length is (#5720).
        if let Expr::Seq(me::expr::SeqKind::List, items) = &self.exprs[h.index()]
            && let [item] = &items[..]
        {
            let item = item.clone();
            let h = self.push(item);
            return self.evaluate(h, var);
        }
        // A function with no formula applied in it, at its value.
        if let Some(h) = self.resolved(h, var) {
            return self.evaluate(h, var);
        }
        // A number cannot hold a blank: one computed from it is missing
        // (VALUES-2.3, ADR 0046).
        if var.is_some_and(|(_, x)| crate::program::is_missing(x)) {
            return crate::program::MISSING;
        }
        // A piecewise function's cases (ADR 0104): the formula of the row
        // whose condition holds at `var`, a blank where none does, as a
        // function outside its domain is.
        if let Ok(row) = super::piecewise::chosen(&self.exprs[h.index()], var) {
            return match row {
                Some(formula) => {
                    let formula = self.push(formula.clone());
                    self.evaluate(formula, var)
                }
                // No row holds at a number: the blank (#5268).
                None if var.is_some_and(|(_, x)| !x.is_nan()) => crate::program::MISSING,
                None => f64::NAN,
            };
        }
        let e = &self.exprs[h.index()];
        // A number cannot hold a blank: one computed from it is missing
        // (VALUES-2.3, ADR 0046).
        if has_blank(e) {
            return crate::program::MISSING;
        }
        match var {
            // The engine cancels `x/x` before it reads `x`.
            Some(at) if has_zero_over_zero(e, at) => f64::NAN,
            Some((name, x)) => {
                let mut b = HashMap::with_capacity(1);
                b.insert(name.to_string(), x);
                if names_capital_e(e) && name != "E" {
                    return f64::NAN;
                }
                let snapped = snapped(e, &b, false);
                let e = snapped.as_ref().unwrap_or(e);
                let mut v = [real(me::evaluate_fast_f64(e, &b))];
                self.real_where_nan(h, name, &[x], &mut v);
                or_f64(v[0], &self.exprs[h.index()], var)
            }
            None => or_f64(real(evaluate_to_constant(e)), e, None),
        }
    }

    /// Evaluate at many values of one variable (a curve's samples).
    pub fn evaluate_many(&mut self, h: Handle, var: &str, xs: &[f64], out: &mut [f64]) {
        if super::ode::of(&self.exprs[h.index()]).is_some() {
            for (o, &x) in out.iter_mut().zip(xs) {
                *o = self.ode_value(h, x);
            }
            return;
        }
        // A piecewise function's cases (ADR 0104): each value as
        // [`Self::evaluate`] gives it, the formula of the row whose
        // condition holds (a curve given a `<piecewiseFunction>` samples
        // it, CORE-REQUESTS row 197).
        if super::piecewise::rows(&self.exprs[h.index()]).is_some()
            || super::applied::has(&self.exprs[h.index()])
        {
            for (o, &x) in out.iter_mut().zip(xs) {
                *o = self.evaluate(h, Some((var, x)));
            }
            return;
        }
        match super::formula::compile(&self.exprs[h.index()], &[var]) {
            Ok(f) => f.eval_many(&[f64::NAN], 0, xs, out, &mut Default::default()),
            Err(_) => out.fill(f64::NAN),
        }
    }

    /// `h` as a curve in `var`, compiled; none where its value is not that
    /// of one formula of the cells it reads ([`super::formula::Curve`]).
    pub(crate) fn curve(&self, h: Handle, var: &str) -> Option<super::formula::Curve> {
        super::formula::Curve::compile(&self.exprs[h.index()], var)
    }

    /// Where `out` is NaN, `h` at `xs` in real arithmetic, as the current
    /// core evaluates a function numerically: `1/x` at 0 is ∞ and `1/(-x)`
    /// -∞, where the engine's complex arithmetic has no value (ADR 0095).
    /// Only an expression of one formula.
    fn real_where_nan(&self, h: Handle, var: &str, xs: &[f64], out: &mut [f64]) {
        if !out.iter().any(|v| v.is_nan()) {
            return;
        }
        let Ok(f) = super::formula::compile(&self.exprs[h.index()], &[var]) else {
            return;
        };
        let mut ys = vec![f64::NAN; xs.len()];
        f.eval_many(&[f64::NAN], 0, xs, &mut ys, &mut Default::default());
        for (o, y) in out.iter_mut().zip(ys) {
            if o.is_nan() && y.is_infinite() {
                *o = y;
            }
        }
    }

    /// Mathematical equality, by numeric sampling, over the lattice of
    /// values with entries (`sym::compare`).
    pub fn equals(&mut self, a: Handle, b: Handle) -> bool {
        self.compare(a, b, CompareOpts::default()) == 1.0
    }

    /// Structural equality after reordering (`symbolicEquality`), over the
    /// same lattice.
    pub fn equals_syntax(&mut self, a: Handle, b: Handle) -> bool {
        let opts = CompareOpts {
            syntactic: true,
            ..CompareOpts::default()
        };
        self.compare(a, b, opts) == 1.0
    }

    /// How equal `a` and `b` are, from 0 to 1, as `opts` compares them
    /// (ADR 0041, decision 8).
    pub fn compare(&mut self, a: Handle, b: Handle, opts: CompareOpts) -> f64 {
        // Each side simplified and expanded first, when `opts` asks
        // (`simplifyOnCompare`, ADR 0095), as `compare_pair` does.
        let (a, b) = (self.before_compare(a, opts), self.before_compare(b, opts));
        super::compare::check_equality(
            &self.exprs[a.index()],
            &self.exprs[b.index()],
            opts,
            &self.eq,
        )
    }

    /// `h` as a comparison under `opts` reads it: simplified and expanded
    /// first, when `opts` asks (`simplifyOnCompare`, `expandOnCompare`,
    /// ADR 0095). As written (`symbolicEquality`), a simplification that
    /// folds numbers first turns every number into its float, `π` and `1/3`
    /// included (`max_digits: Infinity`), as the current core's
    /// `checkEquality` normalizes, so a response written `6.28318` can be
    /// matched within an allowed error to a `2π` (#3712).
    pub(crate) fn before_compare(&mut self, h: Handle, opts: CompareOpts) -> Handle {
        use crate::program::{Post, Simplify, SimplifyLevel as L};
        let post = Post::of_level(opts.simplify, opts.expand);
        if post == Post::None {
            return h;
        }
        let h = match opts.simplify {
            _ if !opts.syntactic => h,
            Simplify::Level(L::Numbers) => {
                let e = me::evaluate_numbers_with_digits(
                    &self.exprs[h.index()],
                    me::MaxDigits::Unlimited,
                );
                self.push(e)
            }
            Simplify::Level(L::NumbersPreserveOrder) => {
                let e = me::evaluate_numbers_preserve_order_with_digits(
                    &self.exprs[h.index()],
                    me::MaxDigits::Unlimited,
                );
                self.push(e)
            }
            Simplify::Full => {
                let e = me::evaluate_numbers_evaluate_functions_with_digits(
                    &self.exprs[h.index()],
                    me::MaxDigits::Unlimited,
                );
                self.push(e)
            }
            Simplify::Level(L::NormalizeOrder) | Simplify::None => h,
        };
        post.apply(self, h)
    }

    /// Whether `h` is the blank expression itself, or the list of that one
    /// entry, not one holding a blank part (VALUES-2.5).
    pub fn is_wholly_blank(&self, h: Handle) -> bool {
        let e = &self.exprs[h.index()];
        matches!(e, Expr::Blank) || is_one_blank(e)
    }

    /// Whether `h` is a matrix each of whose entries is the blank.
    pub fn is_blank_matrix(&self, h: Handle) -> bool {
        matches!(&self.exprs[h.index()], Expr::Matrix(m)
            if m.entries().iter().all(|e| matches!(e, Expr::Blank)))
    }

    /// Whether `a` stands in relation `rel` to `b` (ANSWERS-1.6), each
    /// side whose bit of `lists` is set a list's entries, as a set; elements
    /// compare as `opts` says.
    pub fn set_relation(
        &self,
        a: Handle,
        b: Handle,
        rel: super::SetRel,
        lists: u8,
        opts: CompareOpts,
    ) -> bool {
        use me::expr::SeqKind;
        let as_set = |e: &Expr, list: bool| match e {
            _ if !list => e.clone(),
            Expr::Seq(SeqKind::List | SeqKind::Tuple, xs) => Expr::Seq(SeqKind::Set, xs.clone()),
            Expr::Seq(SeqKind::Set, _) => e.clone(),
            one => Expr::Seq(SeqKind::Set, vec![one.clone()]),
        };
        // Only a side that must be a set is read as one: the element of a
        // membership is a list's one entry, or the list itself.
        let lists = lists
            & match rel {
                super::SetRel::ElementOf => 2,
                super::SetRel::Contains => 1,
                super::SetRel::Subset | super::SetRel::Superset => 3,
            };
        super::compare::set_relation(
            &as_set(&self.exprs[a.index()], lists & 1 != 0),
            &as_set(&self.exprs[b.index()], lists & 2 != 0),
            rel,
            opts,
            &self.eq,
        )
    }

    /// How equal the two entries of the pair `h` is are (`Post::ComparePair`),
    /// as a stored number from 0 to 1; 0 for anything but a pair.
    pub fn compare_pair(&mut self, h: Handle, opts: CompareOpts) -> Handle {
        let v = match &self.exprs[h.index()] {
            Expr::Seq(me::expr::SeqKind::Tuple, xs) if xs.len() == 2 => {
                if crate::program::Post::of_level(opts.simplify, opts.expand)
                    == crate::program::Post::None
                {
                    super::compare::check_equality(&xs[0], &xs[1], opts, &self.eq)
                } else {
                    let (a, b) = (xs[0].clone(), xs[1].clone());
                    let (a, b) = (self.push(a), self.push(b));
                    let (a, b) = (self.before_compare(a, opts), self.before_compare(b, opts));
                    let (a, b) = (&self.exprs[a.index()], &self.exprs[b.index()]);
                    super::compare::check_equality(a, b, opts, &self.eq)
                }
            }
            _ => 0.0,
        };
        self.num(v)
    }

    /// The expression as a builder tree, cell leaves included as the `L`
    /// the caller knows them to be. `None` when it uses something a tree
    /// cannot say (sets, relations, a function of several arguments).
    pub fn export<L: Leaf>(&self, h: Handle) -> Option<Tree<L>> {
        to_tree(&self.exprs[h.index()])
    }

    /// The name of the symbol `h` is, a subscripted one (`x_1`) by its
    /// flat name, as the current core reads a variable.
    pub fn variable_name(&self, h: Handle) -> Option<String> {
        match me::subscripts_to_strings(&self.exprs[h.index()]) {
            Expr::Sym(s) => Some(s.name()),
            _ => None,
        }
    }

    /// The name of the symbol `h` is, if it is one (a function's
    /// variable).
    pub fn symbol(&self, h: Handle) -> Option<String> {
        match &self.exprs[h.index()] {
            Expr::Sym(s) => Some(s.name()),
            _ => None,
        }
    }

    /// `h` as math text.
    pub fn text(&self, h: Handle) -> String {
        me::to_text(&self.exprs[h.index()], &TextOpts::default())
    }

    /// `h` as a saved state keeps it: its text, where reading the text
    /// gives `h` again; else `{"tree": …}`, its JavaScript math tree, where
    /// text can't tell it apart (a matrix from a list of lists, CORE-REQUESTS
    /// row 1; an open interval from a tuple).
    /// `scratch` reads the text back.
    pub fn saved_form(&self, h: Handle, scratch: &mut Engine) -> serde_json::Value {
        let e = self.exprs[h.index()].clone();
        let text = self.text(h);
        // A quotient of two numbers (`5/2`) is saved as its tree, as the
        // rational number it reads back as from that tree is (a decimal
        // typed, `2.5`): so a reload saves either the same way (ADR 0141).
        let quotient = matches!(&e, Expr::Div(a, b)
            if matches!(**a, Expr::Num(_)) && matches!(**b, Expr::Num(_)));
        let same = !quotient
            && scratch
                .convert_text(&text)
                .is_ok_and(|p| me::expr::flatten(p) == me::expr::flatten(e.clone()));
        if same {
            serde_json::Value::String(text)
        } else {
            serde_json::json!({ "tree": me::expr::serde::to_js(&e) })
        }
    }

    /// The expression a saved `{"tree": …}` ([`Self::saved_form`]) holds.
    pub fn from_saved_tree(&mut self, tree: &serde_json::Value) -> Result<Handle, String> {
        let e = me::expr::serde::try_from_js(tree)?;
        Ok(self.push(e))
    }

    /// `h` as the JavaScript math tree, in JSON.
    pub fn ast_json(&self, h: Handle) -> String {
        me::expr::serde::to_js(&self.exprs[h.index()]).to_string()
    }

    /// The text of each item of the list `h` is; none for anything else.
    pub(crate) fn item_texts(&self, h: Handle) -> Option<Vec<String>> {
        let items = Self::list_items(&self.exprs[h.index()])?;
        let text = |x| me::to_text(x, &TextOpts::default());
        Some(items.iter().map(text).collect())
    }

    /// `h` as LaTeX.
    pub fn latex(&self, h: Handle) -> String {
        let e = &self.exprs[h.index()];
        if let Some(latex) = self.local_cases(e, &|x| me::to_latex(x, &LatexOpts::default())) {
            return latex;
        }
        super::piecewise::to_latex(e, &LatexOpts::default())
    }

    /// The document's words, where its language isn't English.
    pub(crate) fn words(&self) -> Option<std::sync::Arc<crate::Words>> {
        self.words.clone()
    }

    /// A piecewise expression `e` as LaTeX, each part written by `latex`,
    /// its cases in the document's words where it isn't English (#5573).
    fn local_cases(&self, e: &Expr, latex: &dyn Fn(&Expr) -> String) -> Option<String> {
        let words = self.piecewise_words.as_deref()?;
        let rows = super::piecewise::rows(e)?;
        Some(super::piecewise::cases_latex_in(rows, latex, words))
    }

    /// `h` as LaTeX, rounded and written as `display` asks.
    pub fn display_latex(&self, h: Handle, display: &super::Display) -> String {
        let e = &self.exprs[h.index()];
        if let Some(latex) = self.local_cases(e, &|x| display.latex(x)) {
            return latex;
        }
        display.latex(e)
    }

    /// `h` as text, rounded and written as `display` asks, numbers as
    /// subscripts and superscripts in their Unicode forms (`x₁`, `x²`), as
    /// the current core writes a math's `text` (ADR 0095).
    pub fn display_text(&self, h: Handle, display: &super::Display) -> String {
        super::display::super_subscripts_to_unicode(&display.text(&self.exprs[h.index()]))
    }

    /// `h` as text, rounded and written as `display` asks, its scripts
    /// written with `_` and `^`: what a math input's box shows of a value
    /// (#3630).
    pub fn display_plain_text(&self, h: Handle, display: &super::Display) -> String {
        display.text(&self.exprs[h.index()])
    }

    /// `h` rounded as `display` asks, as the JavaScript math tree in JSON.
    pub fn display_ast_json(&self, h: Handle, display: &super::Display) -> String {
        me::expr::serde::to_js(&display.round(&self.exprs[h.index()])).to_string()
    }

    /// Whether `h` is a value a math cell may hold: an expression in the
    /// store with no cell leaf. A template (`cellN3 + 1`) is not: saved, its
    /// leaf would read as text no restore accepts.
    pub fn is_value(&self, h: Handle) -> bool {
        match self.leaves.get(&h) {
            Some(leaves) => leaves.is_empty(),
            None => self
                .exprs
                .get(h.index())
                .is_some_and(|e| cell_leaves(e).is_empty()),
        }
    }

    /// Number of stored expressions, [`too_long`]'s own not among them.
    pub fn len(&self) -> usize {
        self.exprs.len() - 1
    }

    /// Whether it stores no expression.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The place past the last handle given: any below it is one.
    pub(crate) fn end(&self) -> usize {
        self.exprs.len()
    }

    /// Approximate: every node counted at the size of one [`Expr`].
    pub fn heap_bytes(&self) -> usize {
        self.exprs.iter().map(count_nodes).sum::<usize>() * std::mem::size_of::<Expr>()
            + self.index.capacity() * 16
    }
}

/// Functions DoenetML applies in math text beyond the engine's own
/// (`appliedFunctionSymbolsDefault` in the current core's `utils/math.ts`),
/// and `gcd` and `lcm`, which an operator over math spells (ADR 0043):
/// `min(x, 3)` is the function, not `m i n (x, 3)`.
const DOENET_APPLIED: &[&str] = &[
    "min", "max", "mean", "median", "sum", "prod", "variance", "std", "count", "gcd", "lcm",
];

/// The math text parser: the engine's, with DoenetML's applied functions.
fn parser() -> TextToAst {
    TextToAst::new(text_options())
}

/// The math text parser's options: the engine's, with DoenetML's applied
/// functions, and no scientific notation, as DoenetML's
/// `parseScientificNotation` is off by default (`2E+3` is `2·E + 3`).
pub(crate) fn text_options() -> TextToAstOptions {
    let mut opts = TextToAstOptions {
        parse_scientific_notation: false,
        ..Default::default()
    };
    for f in DOENET_APPLIED {
        if !opts.applied_function_symbols.iter().any(|g| g == f) {
            opts.applied_function_symbols.push(f.to_string());
        }
    }
    opts
}

/// The options the compile parses math text with (ADR 0115): the
/// engine's ([`text_options`]), and `clamp`, which only the compile's
/// numeric lowering computes (`Func::Clamp`), read as the call it is.
pub(crate) fn compile_text_options() -> TextToAstOptions {
    let mut opts = text_options();
    opts.applied_function_symbols.push("clamp".to_string());
    opts
}

/// The LaTeX parser's options: the engine's, with no scientific notation,
/// as [`text_options`].
pub(crate) fn latex_options() -> me::LatexToAstOptions {
    me::LatexToAstOptions {
        parse_scientific_notation: false,
        ..Default::default()
    }
}

/// The functions LaTeX applies beyond the engine's own: DoenetML's
/// ([`DOENET_APPLIED`]), and those the engine's text parser alone applies
/// (math.functions, #5950).
const LATEX_APPLIED: &[&str] = &["mod", "re", "im", "cbrt", "nthroot"];

/// Those with a LaTeX command of their own, which the editor writes.
const LATEX_COMMANDS: &[&str] = &["max", "min", "gcd"];

/// `latex` read with `opts`, where `\operatorname{max}(x, 3)` is the
/// function, as `max(x, 3)` is in text, and so is `\max(x, 3)`. With no
/// argument after it a name is a symbol (`v_{\operatorname{max}}`), and a command
/// is refused, as are those of another meaning (`\sum_{i=1}^n i`).
pub(crate) fn convert_latex(
    mut opts: me::LatexToAstOptions,
    latex: &str,
) -> Result<Expr, me::ParseError> {
    let names = || DOENET_APPLIED.iter().chain(LATEX_APPLIED);
    let mut rest = latex;
    let mut refused = false;
    while let Some(at) = rest.find('\\') {
        let after = &rest[at + 1..];
        let end = after.find(|c: char| !c.is_ascii_alphabetic());
        let (name, next) = after.split_at(end.unwrap_or(after.len()));
        if names().any(|n| *n == name) {
            let next = next.trim_start();
            let next = (next.strip_prefix("\\left")).map_or(next, str::trim_start);
            refused |= !LATEX_COMMANDS.contains(&name) || !next.starts_with(['(', '{', '^']);
        }
        // A command of one character (`\\`) is that character.
        let one = after.chars().next().map_or(0, char::len_utf8);
        rest = &after[name.len().max(one)..];
    }
    if !refused {
        (opts.function_symbols).extend(names().map(|n| n.to_string()));
    }
    me::LatexToAst::new(opts).convert(latex)
}

/// A number as math text the engine parses back to it: `-3`, `0.5`,
/// `0.00000000000001`; the infinities as `infinity`, and NaN as the blank.
pub(crate) fn number_text(v: f64) -> String {
    if v.is_nan() {
        BLANK.to_string()
    } else if v.is_infinite() {
        if v > 0.0 { "infinity" } else { "-infinity" }.to_string()
    } else {
        format!("{v}")
    }
}

/// The most bits an exact number a function is evaluated at has.
const MAX_EXACT_BITS: u64 = 128;

/// The symbol a cell leaf becomes: `cellN<i>` for a numeric cell, `cellM<i>`
/// for a math cell.
pub(crate) fn leaf_name(cell: u32, math: bool) -> String {
    format!("cell{}{cell}", if math { 'M' } else { 'N' })
}

/// A builder tree as an expression, its cell leaves (cell, is math)
/// appended to `leaves` in first-seen order.
fn convert<L: Leaf>(t: &Tree<L>, leaves: &mut Vec<(u32, bool)>, parser: &mut TextToAst) -> Expr {
    match t {
        Tree::Num(v) => number(*v),
        Tree::Sym(s) if s == BLANK => Expr::Blank,
        Tree::Sym(s) => Expr::sym(s),
        // Checked to parse when it was written (`parse_tree`).
        Tree::Written(text) => parser
            .convert(&super::workarounds::regroup_powers(
                &super::parse_opts::as_read(text),
            ))
            .map(|e| super::workarounds::signs_apart(e, text))
            .unwrap_or(Expr::Blank),
        Tree::Cell { cell, math } => {
            let cell = cell.raw();
            if !leaves.contains(&(cell, *math)) {
                leaves.push((cell, *math));
            }
            Expr::sym(&leaf_name(cell, *math))
        }
        Tree::Add(ts) => Expr::Add(ts.iter().map(|t| convert(t, leaves, parser)).collect()),
        Tree::Mul(ts) => {
            let scientific = ts.iter().any(is_power_of_ten);
            let factor = |t: &Tree<L>| match t {
                Tree::Num(v) if scientific => exact_decimal(*v),
                t => convert(t, leaves, parser),
            };
            Expr::Mul(ts.iter().map(factor).collect())
        }
        Tree::Sub(a, b) => Expr::Add(vec![
            convert(a, leaves, parser),
            Expr::Neg(Box::new(convert(b, leaves, parser))),
        ]),
        Tree::Div(a, b) => Expr::Div(
            Box::new(convert(a, leaves, parser)),
            Box::new(convert(b, leaves, parser)),
        ),
        Tree::Neg(x) => Expr::Neg(Box::new(convert(x, leaves, parser))),
        Tree::Pow(a, b) => Expr::Pow(
            Box::new(convert(a, leaves, parser)),
            Box::new(convert(b, leaves, parser)),
        ),
        Tree::Apply(f, x) => Expr::Apply(Box::new(Expr::sym(f)), vec![convert(x, leaves, parser)]),
        Tree::ApplyCell { cell, math, args } => {
            let cell = cell.raw();
            if !leaves.contains(&(cell, *math)) {
                leaves.push((cell, *math));
            }
            Expr::Apply(
                Box::new(Expr::sym(&leaf_name(cell, *math))),
                args.iter().map(|x| convert(x, leaves, parser)).collect(),
            )
        }
        Tree::Call(f, xs) => Expr::Apply(
            Box::new(Expr::sym(f)),
            xs.iter().map(|x| convert(x, leaves, parser)).collect(),
        ),
        Tree::Shape(head, ts) => shape_expr(
            *head,
            ts.iter().map(|t| convert(t, leaves, parser)).collect(),
        ),
    }
}

/// The expression a shape's head makes of its entries (ADR 0041, decision
/// 8). An interval of other than two entries, or a matrix whose entries do
/// not fill it, is the blank expression: no tree the core makes is one.
pub(crate) fn shape_expr(head: Shape, xs: Vec<Expr>) -> Expr {
    use me::expr::SeqKind;
    match head {
        Shape::List => Expr::Seq(SeqKind::List, xs),
        Shape::Tuple => Expr::Seq(SeqKind::Tuple, xs),
        Shape::Vector => Expr::Seq(SeqKind::Vector, xs),
        Shape::AltVector => Expr::Seq(SeqKind::AltVector, xs),
        Shape::Array => Expr::Seq(SeqKind::Array, xs),
        Shape::Set => Expr::Seq(SeqKind::Set, xs),
        Shape::Union => Expr::Union(xs),
        Shape::Intersect => Expr::Intersect(xs),
        Shape::Interval(closed) => match <[Expr; 2]>::try_from(xs) {
            Ok([lo, hi]) => Expr::Interval {
                endpoints: Box::new((lo, hi)),
                closed: (closed[0], closed[1]),
            },
            Err(_) => Expr::Blank,
        },
        Shape::Matrix { rows, cols } => me::Mat::new(rows, cols, xs)
            .map(Expr::Matrix)
            .unwrap_or(Expr::Blank),
        Shape::Equation if xs.len() >= 2 => Expr::Relation {
            ops: vec![me::expr::RelOp::Eq; xs.len() - 1],
            operands: xs,
        },
        Shape::Equation => Expr::Blank,
        Shape::Relation(relations) if xs.len() == relations.ops().len() + 1 => Expr::Relation {
            operands: xs,
            ops: relations.ops().to_vec(),
        },
        Shape::Relation(_) => Expr::Blank,
        Shape::And => Expr::And(xs),
        Shape::Or => Expr::Or(xs),
        Shape::Not => match <[Expr; 1]>::try_from(xs) {
            Ok([x]) => Expr::Not(Box::new(x)),
            Err(_) => Expr::Blank,
        },
        Shape::Connective(c) => Expr::OtherOp(me::Sym::new(c.name()), xs),
        Shape::Percent => match <[Expr; 1]>::try_from(xs) {
            Ok([x]) => Expr::OtherOp(me::Sym::new("unit"), vec![x, Expr::sym("%")]),
            Err(_) => Expr::Blank,
        },
        Shape::Degree => match <[Expr; 1]>::try_from(xs) {
            Ok([x]) => Expr::OtherOp(me::Sym::new("unit"), vec![x, Expr::sym("deg")]),
            Err(_) => Expr::Blank,
        },
        Shape::Dollar => match <[Expr; 1]>::try_from(xs) {
            Ok([x]) => Expr::OtherOp(me::Sym::new("unit"), vec![Expr::sym("$"), x]),
            Err(_) => Expr::Blank,
        },
        Shape::Prime => match <[Expr; 1]>::try_from(xs) {
            Ok([x]) => Expr::Prime(Box::new(x)),
            Err(_) => Expr::Blank,
        },
        Shape::Subscript => match <[Expr; 2]>::try_from(xs) {
            Ok([x, sub]) => Expr::Index(Box::new(x), Box::new(sub)),
            Err(_) => Expr::Blank,
        },
        Shape::Applied => {
            let mut xs = xs.into_iter();
            match xs.next() {
                Some(head) => Expr::Apply(Box::new(head), xs.collect()),
                None => Expr::Blank,
            }
        }
    }
}

/// A builder tree as text, as [`Engine::text`] prints it once imported: a
/// function of the tree alone, held by no engine. A cell leaf prints by
/// its number (`cellN3`).
pub(crate) fn template_text<L: Leaf>(tree: &Tree<L>) -> String {
    me::to_text(
        &convert(tree, &mut Vec::new(), &mut parser()),
        &TextOpts::default(),
    )
}

/// The one changeable leaf of the formula `t` a value asked of it is
/// solved for: reached through sums, products, negations and division
/// by what is constant, no factor written that can't be divided by.
fn reach_scalar(mut t: &Expr, changeable: &dyn Fn(u32) -> bool) -> Option<u32> {
    if changeable_in(t, changeable) != 1 {
        return None;
    }
    loop {
        t = match t {
            Expr::Sym(s) => return leaf_of(&s.name()).map(|(cell, _)| cell),
            Expr::Neg(x) => x,
            Expr::Add(xs) => xs.iter().find(|x| changeable_in(x, changeable) == 1)?,
            Expr::Mul(xs) => {
                let at = xs.iter().position(|x| changeable_in(x, changeable) == 1)?;
                for (_, x) in xs.iter().enumerate().filter(|&(j, _)| j != at) {
                    if changeable_in(x, &|_| true) == 0 && never_divides(x) {
                        return None;
                    }
                }
                &xs[at]
            }
            Expr::Div(a, b) if changeable_in(b, changeable) == 0 => {
                if changeable_in(b, &|_| true) == 0 && never_divides(b) {
                    return None;
                }
                a
            }
            _ => return None,
        };
    }
}

/// Whether the constant `k`, as written, can't be divided by: a zero, or
/// one with a vector or a matrix in it ([`Engine::divides`]).
fn never_divides(k: &Expr) -> bool {
    fn grid(e: &Expr) -> bool {
        matches!(e, Expr::Seq(..) | Expr::Matrix(_)) || e.children().into_iter().any(grid)
    }
    grid(k) || me::simplify(k) == number(0.0)
}

/// The leaves of `e` whose cell is `changeable`, one for each place.
fn changeable_in(e: &Expr, changeable: &dyn Fn(u32) -> bool) -> usize {
    let own = match e {
        Expr::Sym(s) => leaf_of(&s.name()).is_some_and(|(c, _)| changeable(c)),
        _ => false,
    };
    usize::from(own)
        + e.children()
            .iter()
            .map(|c| changeable_in(c, changeable))
            .sum::<usize>()
}

/// The entries of a tuple, a vector or a list, which take a change each on
/// its own (INTERACTION-1.3), with its kind: not a set's or an array's.
fn entries_of(e: &Expr) -> Option<(me::expr::SeqKind, &[Expr])> {
    use me::expr::SeqKind;
    match e {
        Expr::Seq(
            k @ (SeqKind::Tuple | SeqKind::List | SeqKind::Vector | SeqKind::AltVector),
            xs,
        ) => Some((*k, xs)),
        _ => None,
    }
}

/// Whether `e` is the list of one entry, the blank: what a list of a live
/// length is whose one entry has no value, told from the blank that one of
/// no entries is.
fn is_one_blank(e: &Expr) -> bool {
    matches!(e, Expr::Seq(me::expr::SeqKind::List, xs) if matches!(xs[..], [Expr::Blank]))
}

/// The cell leaf a symbol names, if it is one.
pub(crate) fn leaf_of(name: &str) -> Option<(u32, bool)> {
    match (name.strip_prefix("cellN"), name.strip_prefix("cellM")) {
        (Some(c), _) => Some((c.parse().ok()?, false)),
        (_, Some(c)) => Some((c.parse().ok()?, true)),
        _ => None,
    }
}

/// The first spelling in `text` of a cell leaf (`cellN3`, `cellM0`), as the
/// engine would read it: `cellN` or `cellM` and a digit, wherever it is.
/// The core spells each reference inside math so, and reads such a symbol
/// back as a reference, so an author's or a student's own word of that
/// spelling is refused rather than read as a reference the math does not
/// have. What comes before it does not save it: the parser splits a word
/// where it will (`lωcellN1` is `l ω cellN1`), so `xcellN0` is refused too.
pub(crate) fn reserved_leaf(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let mut from = 0;
    while let Some(at) = text[from..].find("cell").map(|i| i + from) {
        let rest = &bytes[at + 4..];
        if matches!(rest, [b'N' | b'M', d, ..] if d.is_ascii_digit()) {
            let end = at
                + 5
                + rest[1..]
                    .iter()
                    .take_while(|d| d.is_ascii_alphanumeric())
                    .count();
            return Some(&text[at..end]);
        }
        from = at + 4;
    }
    None
}

/// Why text holding [`reserved_leaf`] `word` is refused.
pub(crate) fn reserved_leaf_reason(word: &str) -> String {
    format!(
        "`{word}`: a word spelled `cellN` or `cellM` and a number is how the core \
         spells a reference inside math; rename it"
    )
}

/// The cell leaves of an expression, in first-seen order.
pub(super) fn cell_leaves(e: &Expr) -> Vec<(u32, bool)> {
    let mut out = Vec::new();
    for v in me::variables(e) {
        if let Some(leaf) = leaf_of(&v)
            && !out.contains(&leaf)
        {
            out.push(leaf);
        }
    }
    out
}

/// `f(x)` for a named function of one argument.
pub(crate) fn apply(f: &str, x: Expr) -> Expr {
    Expr::Apply(Box::new(Expr::sym(f)), vec![x])
}

/// `a - b`, as the engine spells a difference.
fn minus(a: Expr, b: Expr) -> Expr {
    Expr::Add(vec![a, Expr::Neg(Box::new(b))])
}

/// A number as the engine spells it: the infinities are constants, since a
/// float infinity does not evaluate.
/// The rows of a value read by rows ([`Engine::entry`]): a matrix's,
/// each a tuple, or a transposed vector's one, the vector; none for any
/// other value.
fn rows_of(e: &Expr) -> Option<Vec<Expr>> {
    use me::expr::SeqKind;
    match grid_of(e) {
        Grid::Matrix(m) => Some(
            (0..m.rows())
                .map(|r| {
                    let c = m.cols() as usize;
                    let row = m.entries()[r as usize * c..(r as usize + 1) * c].to_vec();
                    // A row is a vector (NAMES-1.3), so it equals `⟨1, 2⟩`
                    // and not the interval `(1, 2)` (#3241).
                    Expr::Seq(SeqKind::Vector, row)
                })
                .collect(),
        ),
        Grid::Row(_) => match e {
            Expr::Pow(base, _) | Expr::Prime(base) => Some(vec![(**base).clone()]),
            _ => None,
        },
        Grid::Column(_) | Grid::One(_) => None,
    }
}

/// The entries of `e` read as a vector, as the current core's `vector`
/// reads a math (`mathVectorMatrixStateVariables`): a list's, tuple's or
/// vector's, a one-row or one-column matrix's, a vector transposed's
/// (`(a, b)^T`, `(a, b)'`); anything else its one entry.
pub(crate) fn vector_entries(e: &Expr) -> Vec<Expr> {
    match grid_of(e) {
        Grid::Matrix(m) if m.rows() == 1 || m.cols() == 1 => m.entries().to_vec(),
        Grid::Column(xs) | Grid::Row(xs) => xs.to_vec(),
        _ => match e {
            Expr::Seq(me::expr::SeqKind::List, xs) => xs.clone(),
            _ => vec![e.clone()],
        },
    }
}

/// `e` with its entries as a vector ([`vector_entries`]) `items`, its
/// shape kept: a one-row or one-column matrix, a vector (or one
/// transposed) or a list of as many, else `e` itself for one item. None
/// for another count of entries.
pub(crate) fn with_vector_entries(e: &Expr, items: Vec<Expr>) -> Option<Expr> {
    use me::expr::SeqKind;
    let n = items.len();
    let same = |xs: &[Expr]| xs.len() == n;
    Some(match grid_of(e) {
        Grid::Matrix(m) if (m.rows() == 1 || m.cols() == 1) && m.entries().len() == n => {
            Expr::Matrix(me::Mat::new(m.rows(), m.cols(), items)?)
        }
        Grid::Column(xs) if same(xs) => {
            let Expr::Seq(kind, _) = e else { return None };
            Expr::Seq(*kind, items)
        }
        Grid::Row(xs) if same(xs) => match e {
            Expr::Pow(base, t) => match &**base {
                Expr::Seq(kind, _) => Expr::Pow(Box::new(Expr::Seq(*kind, items)), t.clone()),
                _ => return None,
            },
            Expr::Prime(base) => match &**base {
                Expr::Seq(kind, _) => Expr::Prime(Box::new(Expr::Seq(*kind, items))),
                _ => return None,
            },
            _ => return None,
        },
        Grid::One(_) => match e {
            Expr::Seq(SeqKind::List, xs) if same(xs) => Expr::Seq(SeqKind::List, items),
            Expr::Seq(SeqKind::List, _) => return None,
            _ => <[Expr; 1]>::try_from(items).ok().map(|[x]| x)?,
        },
        _ => return None,
    })
}

/// A value as a matrix input reads it ([`Engine::matrix_size`]).
enum Grid<'e> {
    Matrix(&'e me::Mat),
    Column(&'e [Expr]),
    Row(&'e [Expr]),
    One(&'e Expr),
}

fn grid_of(e: &Expr) -> Grid<'_> {
    match e {
        Expr::Matrix(m) => Grid::Matrix(m),
        Expr::Seq(kind, xs) if is_vector(*kind) => Grid::Column(xs),
        Expr::Pow(base, t) if is_transpose(base, t) => match &**base {
            Expr::Seq(_, xs) => Grid::Row(xs),
            _ => Grid::One(e),
        },
        Expr::Prime(base) => match &**base {
            Expr::Seq(kind, xs) if is_vector(*kind) => Grid::Row(xs),
            _ => Grid::One(e),
        },
        _ => Grid::One(e),
    }
}

/// Entry (`r`, `c`), from 0, of `e` read as a grid ([`grid_of`]); none
/// past its size.
fn grid_entry(e: &Expr, r: u32, c: u32) -> Option<Expr> {
    match grid_of(e) {
        Grid::Matrix(m) => m.get(r, c).cloned(),
        Grid::Column(xs) if c == 0 => xs.get(r as usize).cloned(),
        Grid::Row(xs) if r == 0 => xs.get(c as usize).cloned(),
        Grid::One(x) if r == 0 && c == 0 => Some(x.clone()),
        _ => None,
    }
}

/// A tuple, vector or angle-bracket vector: what a matrix input reads as a
/// column (the current core's `vectorOperators`).
fn is_vector(kind: me::expr::SeqKind) -> bool {
    use me::expr::SeqKind;
    matches!(kind, SeqKind::Tuple | SeqKind::Vector | SeqKind::AltVector)
}

/// Whether `base^t` is a vector transposed (`(a, b)^T`).
fn is_transpose(base: &Expr, t: &Expr) -> bool {
    matches!(base, Expr::Seq(kind, _) if is_vector(*kind))
        && matches!(t, Expr::Sym(s) if s.name() == "T")
}

/// Whether `t` is `10^n`, the power of a number in scientific notation.
fn is_power_of_ten<L>(t: &Tree<L>) -> bool {
    matches!(t, Tree::Pow(base, _) if matches!(**base, Tree::Num(10.0)))
}

/// The number `v` before a power of ten, a decimal exactly, so the product
/// keeps the digits written (`6.02*10^23`). Any other decimal is its `f64`:
/// an exact one shows as a fraction (`3*0.5` as `3/2`).
fn exact_decimal(v: f64) -> Expr {
    if v.is_finite() && v.fract() != 0.0 {
        let exact = Number::from_decimal_str(&v.abs().to_string());
        Expr::Num(if v < 0.0 { exact.neg() } else { exact })
    } else {
        number(v)
    }
}

/// Arithmetic on tuples as the tuple it gives (`2(3,4)`, `(1,1)+(2,2)`,
/// `x(1,2)`): the sums and scalar multiples moved inside, each entry's
/// numbers evaluated, a tuple of `n` entries. None for anything else, a
/// tuple written as one among it, and for tuples of different counts,
/// which have no sum (INTERACTION-1.6, #4857).
pub(crate) fn tuple_arithmetic(e: &Expr, n: usize) -> Option<Expr> {
    tuple_arithmetic_of_any(e).filter(|t| matches!(t, Expr::Seq(_, xs) if xs.len() == n))
}

/// [`tuple_arithmetic`], of any count.
fn tuple_arithmetic_of_any(e: &Expr) -> Option<Expr> {
    use me::expr::SeqKind;
    if !matches!(e, Expr::Add(..) | Expr::Mul(..) | Expr::Neg(_)) {
        return None;
    }
    // A negation, `-(1,0)`, as the multiple it is.
    fn negations(e: &Expr) -> Expr {
        match e {
            Expr::Neg(x) => Expr::Mul(vec![Expr::Num(Number::Int(-1)), negations(x)]),
            Expr::Add(xs) => Expr::Add(xs.iter().map(negations).collect()),
            Expr::Mul(xs) => Expr::Mul(xs.iter().map(negations).collect()),
            other => other.clone(),
        }
    }
    let out = me::perform_vector_matrix_additions_scalar_multiplications(&negations(e));
    let Expr::Seq(kind @ (SeqKind::Tuple | SeqKind::Vector | SeqKind::AltVector), xs) = out else {
        return None;
    };
    Some(Expr::Seq(
        kind,
        xs.iter().map(me::evaluate_numbers).collect(),
    ))
}

/// The entries of list `new` each as [`tuple_arithmetic`] gives it where
/// the entry of `like`, a list, in its place is a tuple or a vector, of
/// as many entries: a list of points written whole (#4857). None where
/// neither is a list, or no entry changes.
pub(crate) fn list_tuple_arithmetic(new: &Expr, like: &Expr) -> Option<Expr> {
    use me::expr::SeqKind;
    let (Expr::Seq(SeqKind::List, xs), Expr::Seq(SeqKind::List, ys)) = (new, like) else {
        return None;
    };
    let mut changed = false;
    let out = xs
        .iter()
        .enumerate()
        .map(|(k, x)| match ys.get(k) {
            Some(Expr::Seq(SeqKind::Tuple | SeqKind::Vector | SeqKind::AltVector, w)) => {
                match tuple_arithmetic(x, w.len()) {
                    Some(t) => {
                        changed = true;
                        t
                    }
                    None => x.clone(),
                }
            }
            _ => x.clone(),
        })
        .collect();
    changed.then_some(Expr::Seq(SeqKind::List, out))
}

/// The blank expression, `＿`, as a value written (#3988).
pub(crate) fn blank_expr() -> Expr {
    Expr::Blank
}

pub(crate) fn number(v: f64) -> Expr {
    if v == f64::INFINITY {
        Expr::Const(me::MathConst::Inf)
    } else if v == f64::NEG_INFINITY {
        Expr::Const(me::MathConst::NegInf)
    } else {
        Expr::Num(Number::from_f64(v))
    }
}

/// The engine's value `v` of `e`, or, where it has none, `e` as `f64`
/// arithmetic (`workarounds::evaluate_f64`): the engine has no value at an
/// infinity or a pole.
fn or_f64(v: f64, e: &Expr, var: Option<(&str, f64)>) -> f64 {
    if v.is_nan() {
        super::workarounds::evaluate_f64(e, var)
    } else {
        v
    }
}

/// Whether a quotient in `e` is `0/0` at the value `at` gives its variable,
/// which has no value (VALUES-2.3, #5288).
fn has_zero_over_zero(e: &Expr, at: (&str, f64)) -> bool {
    let zero = |e: &Expr| super::workarounds::evaluate_f64(e, Some(at)) == 0.0;
    matches!(e, Expr::Div(a, b) if zero(b) && zero(a))
        || e.children().into_iter().any(|e| has_zero_over_zero(e, at))
}

fn real(c: Option<num_complex::Complex64>) -> f64 {
    match c {
        Some(z) if z.im.abs() <= 1e-12 * z.re.abs().max(1.0) => z.re,
        _ => f64::NAN,
    }
}

/// `e`, a tuple made a vector.
fn as_vector(e: Expr) -> Expr {
    match e {
        Expr::Seq(me::expr::SeqKind::Tuple, xs) => Expr::Seq(me::expr::SeqKind::Vector, xs),
        e => e,
    }
}

/// Whether `e` holds the blank expression anywhere.
pub(crate) fn has_blank(e: &Expr) -> bool {
    matches!(e, Expr::Blank) || e.children().into_iter().any(has_blank)
}

fn count_nodes(e: &Expr) -> usize {
    1 + e.children().into_iter().map(count_nodes).sum::<usize>()
}

/// The blank expression's spelling as a tree symbol (`＿`, as DoenetML
/// prints a missing operand).
const BLANK: &str = "\u{ff3f}";

/// An engine expression as a builder tree; cell leaves come back from their
/// `cellN<i>`/`cellM<i>` symbol names.
fn to_tree<L: Leaf>(e: &Expr) -> Option<Tree<L>> {
    let all = |es: &[Expr]| es.iter().map(to_tree).collect::<Option<Vec<_>>>();
    let one = |e: &Expr| to_tree(e).map(Box::new);
    Some(match e {
        // A quotient worked out (`7/3`) stays one.
        Expr::Num(Number::Rat(a, b, me::num::Spelling::Fraction)) if *b != 1 => {
            let whole = |n: f64| Box::new(Tree::Num(n));
            let quotient = Tree::Div(whole(a.unsigned_abs() as f64), whole(*b as f64));
            match *a < 0 {
                true => Tree::Neg(Box::new(quotient)),
                false => quotient,
            }
        }
        Expr::Num(n) => Tree::Num(n.to_f64()),
        Expr::Sym(s) => {
            let name = s.name();
            match leaf_of(&name) {
                Some((cell, math)) => Tree::Cell {
                    cell: L::from_raw(cell),
                    math,
                },
                None => Tree::Sym(name),
            }
        }
        Expr::Blank => Tree::Sym(BLANK.into()),
        Expr::Ldots => Tree::Written("...".into()),
        Expr::Const(me::MathConst::Pi) => Tree::Sym("pi".into()),
        Expr::Const(me::MathConst::E) => Tree::Sym("e".into()),
        Expr::Const(me::MathConst::Inf) => Tree::Num(f64::INFINITY),
        Expr::Const(me::MathConst::NegInf) => Tree::Num(f64::NEG_INFINITY),
        Expr::Add(es) => Tree::Add(all(es)?),
        Expr::Mul(es) => Tree::Mul(all(es)?),
        Expr::Div(a, b) => Tree::Div(one(a)?, one(b)?),
        Expr::Pow(a, b) => Tree::Pow(one(a)?, one(b)?),
        Expr::Neg(a) => Tree::Neg(one(a)?),
        Expr::Apply(head, args) if !matches!(**head, Expr::Sym(_)) => {
            let mut entries = vec![to_tree(head)?];
            entries.extend(all(args)?);
            Tree::Shape(Shape::Applied, entries)
        }
        Expr::Apply(head, args) if args.len() == 1 => match &**head {
            Expr::Sym(f) => match leaf_of(&f.name()) {
                Some((cell, math)) => Tree::ApplyCell {
                    cell: L::from_raw(cell),
                    math,
                    args: vec![to_tree(&args[0])?],
                },
                None => Tree::Apply(f.name(), one(&args[0])?),
            },
            _ => return None,
        },
        Expr::Seq(kind, xs) => Tree::Shape(
            match kind {
                me::expr::SeqKind::List => Shape::List,
                me::expr::SeqKind::Tuple => Shape::Tuple,
                me::expr::SeqKind::Vector => Shape::Vector,
                me::expr::SeqKind::AltVector => Shape::AltVector,
                me::expr::SeqKind::Array => Shape::Array,
                me::expr::SeqKind::Set => Shape::Set,
            },
            all(xs)?,
        ),
        Expr::Union(xs) => Tree::Shape(Shape::Union, all(xs)?),
        // A relation or a connective over cells (ADR 0100); a constant one
        // only the engine reads, as written.
        Expr::Relation { .. } | Expr::And(_) | Expr::Or(_) | Expr::Not(_)
            if cell_leaves(e).is_empty() =>
        {
            return None;
        }
        Expr::Relation { operands, ops } => {
            let head = if ops.iter().all(|op| *op == me::expr::RelOp::Eq) {
                Shape::Equation
            } else {
                Shape::Relation(Relations::new(ops)?)
            };
            Tree::Shape(head, all(operands)?)
        }
        Expr::And(xs) => Tree::Shape(Shape::And, all(xs)?),
        Expr::Or(xs) => Tree::Shape(Shape::Or, all(xs)?),
        Expr::Not(x) => Tree::Shape(Shape::Not, vec![to_tree(x)?]),
        // An operator's notation (`dy/dx`, `\pm x`) is held whole, a part
        // of a math with references beside it (#5215, #5216).
        Expr::OtherOp(name, args)
            if Connective::named(&name.name())
                .is_some_and(|c| c.held_whole() || !cell_leaves(e).is_empty()) =>
        {
            Tree::Shape(
                Shape::Connective(Connective::named(&name.name())?),
                all(args)?,
            )
        }
        Expr::Intersect(xs) => Tree::Shape(Shape::Intersect, all(xs)?),
        // A unit, which a math shows as written (math.notation): a
        // percent or a degree of what it follows (`$n%`, `$n deg`), a
        // dollar before its amount (`$5`).
        Expr::OtherOp(name, args)
            if name.name() == "unit"
                && matches!(&args[..], [_, Expr::Sym(u)] if u.name() == "%") =>
        {
            Tree::Shape(Shape::Percent, vec![to_tree(&args[0])?])
        }
        Expr::OtherOp(name, args)
            if name.name() == "unit"
                && matches!(&args[..], [_, Expr::Sym(u)] if u.name() == "deg") =>
        {
            Tree::Shape(Shape::Degree, vec![to_tree(&args[0])?])
        }
        Expr::OtherOp(name, args)
            if name.name() == "unit"
                && matches!(&args[..], [Expr::Sym(u), _] if u.name() == "$") =>
        {
            Tree::Shape(Shape::Dollar, vec![to_tree(&args[1])?])
        }
        // A prime of what it follows, which a math shows as written
        // (`$f'`, #4790).
        Expr::Prime(x) => Tree::Shape(Shape::Prime, vec![to_tree(x)?]),
        Expr::Index(x, sub) => Tree::Shape(Shape::Subscript, vec![to_tree(x)?, to_tree(sub)?]),
        Expr::Interval { endpoints, closed } => Tree::Shape(
            Shape::Interval([closed.0, closed.1]),
            vec![to_tree(&endpoints.0)?, to_tree(&endpoints.1)?],
        ),
        Expr::Matrix(m) => Tree::Shape(
            Shape::Matrix {
                rows: m.rows(),
                cols: m.cols(),
            },
            all(m.entries())?,
        ),
        Expr::Apply(head, args) => match &**head {
            Expr::Sym(f) => match leaf_of(&f.name()) {
                Some((cell, math)) => Tree::ApplyCell {
                    cell: L::from_raw(cell),
                    math,
                    args: all(args)?,
                },
                None => Tree::Call(f.name(), all(args)?),
            },
            _ => return None,
        },
        _ => return None,
    })
}

/// `latex` with its alignment marks (`&`, `\amp`) dropped, a row break
/// (`\\`) and an escaped ampersand (`\&`) kept, as the current core's
/// `stripAlignmentMarkers`.
fn strip_alignment_markers(latex: &str) -> String {
    let mut out = String::with_capacity(latex.len());
    let mut rest = latex;
    while let Some(c) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix("\\\\") {
            out.push_str("\\\\");
            rest = after;
        } else if let Some(after) = rest.strip_prefix("\\&") {
            out.push_str("\\&");
            rest = after;
        } else if let Some(after) = rest
            .strip_prefix("\\amp")
            .filter(|a| !a.starts_with(|c: char| c.is_ascii_alphabetic()))
        {
            rest = after;
        } else if let Some(after) = rest.strip_prefix('&') {
            rest = after;
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// A row's `\tag{n}`, as the current core finds it (`\tag\{(\w+)\}(.*)`:
/// the first, its number of word characters), and the row after it; the
/// row whole with none.
fn row_tag(row: &str) -> (Option<&str>, &str) {
    let mut from = 0;
    while let Some(at) = row[from..].find("\\tag{") {
        let start = from + at + "\\tag{".len();
        let len = row[start..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(row.len() - start);
        if len > 0 && row[start + len..].starts_with('}') {
            let rest = &row[start + len + 1..];
            // `.` stops at a line break.
            let rest = rest.split('\n').next().unwrap_or("");
            return (Some(&row[start..start + len]), rest);
        }
        from = start;
    }
    (None, row)
}

/// `e` with its decimals as decimals: the parser keeps `2.5` exact, which a
/// reader typed as a decimal (ADR 0141). A fraction typed is a quotient.
fn with_decimals(e: &Expr) -> Expr {
    let all = |xs: &[Expr]| xs.iter().map(with_decimals).collect();
    let one = |x: &Expr| Box::new(with_decimals(x));
    match e {
        Expr::Num(n @ Number::Rat(..)) => number(n.to_f64()),
        Expr::Neg(x) => Expr::Neg(one(x)),
        Expr::Add(xs) => Expr::Add(all(xs)),
        Expr::Mul(xs) => Expr::Mul(all(xs)),
        Expr::Div(a, b) => Expr::Div(one(a), one(b)),
        Expr::Seq(k, xs) => Expr::Seq(*k, all(xs)),
        e => e.clone(),
    }
}

/// How the numbers of `e` that are no integers are written, decimals or
/// fractions, in order: 0 where it has none.
fn spelling(e: &Expr) -> u64 {
    let next = |all: u64, k: &Expr| all.wrapping_mul(0x0100_0000_01b3).wrapping_add(spelling(k));
    match e {
        Expr::Num(Number::Rat(_, _, me::num::Spelling::Decimal)) => 0x9e37_79b9_7f4a_7c15,
        Expr::Num(Number::Rat(..)) => 0xc2b2_ae3d_27d4_eb4f,
        Expr::Num(_) | Expr::Sym(_) => 0,
        // Asked of every expression stored: the usual ones are walked in
        // place, with no list of their children made.
        Expr::Add(xs) | Expr::Mul(xs) | Expr::Seq(_, xs) => xs.iter().fold(0, next),
        Expr::Div(a, b) | Expr::Pow(a, b) => next(next(0, a), b),
        Expr::Neg(x) => next(0, x),
        Expr::Apply(f, xs) => xs.iter().fold(next(0, f), next),
        _ => e.children().into_iter().fold(0, next),
    }
}

/// The derivative of `e` by `var`; of a tuple or a vector, the tuple or the
/// vector of its entries' derivatives (derivative.tuple).
fn derivative_of(e: &Expr, var: &str) -> Expr {
    use me::expr::SeqKind;
    match e {
        // A blank function's derivative is a blank, not 0 (a function
        // through two points at one x, #5193).
        Expr::Blank => Expr::Blank,
        // As is that of a number with no value, an empty `<number/>`
        // (#4825).
        Expr::Num(n) if n.to_f64().is_nan() => Expr::Blank,
        Expr::Seq(kind @ (SeqKind::Tuple | SeqKind::Vector | SeqKind::AltVector), entries) => {
            Expr::Seq(
                *kind,
                entries.iter().map(|x| derivative_of(x, var)).collect(),
            )
        }
        // By a subscripted variable (`x_2`): by its flat name, as the
        // current core reads a variable.
        // A flat one stays flat (an interpolated function's pieces).
        _ if var.contains('_') => {
            let flat = me::subscripts_to_strings(e);
            let d = me::derivative(&flat, var);
            match flat == *e {
                true => d,
                false => me::strings_to_subscripts(&d),
            }
        }
        _ => me::derivative(e, var),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_cell_leaves() {
        let t = Engine::new()
            .parse_tree::<u32>("cellN3 x + sin(cellN12)")
            .unwrap();
        let Tree::Add(terms) = t else { panic!("{t:?}") };
        assert_eq!(
            terms[0],
            Tree::Mul(vec![
                Tree::Cell {
                    cell: 3,
                    math: false
                },
                Tree::Sym("x".into())
            ])
        );
        assert_eq!(
            terms[1],
            Tree::Apply(
                "sin".into(),
                Box::new(Tree::Cell {
                    cell: 12,
                    math: false
                })
            )
        );
    }

    #[test]
    fn empty_text_is_the_blank_expression() {
        let mut e = Engine::new();
        let h = e.parse("  ").unwrap();
        assert_eq!(e.text(h), "\u{ff3f}");
        assert_eq!(e.parse_tree::<u32>("").unwrap(), Tree::Sym(BLANK.into()));
        let back = e.import(&Tree::<u32>::Sym(BLANK.into()));
        assert_eq!(e.text(back), "\u{ff3f}");
    }

    #[test]
    fn infinity_is_a_value() {
        let mut e = Engine::new();
        let h = e.num(f64::INFINITY);
        assert_eq!(e.evaluate(h, None), f64::INFINITY);
        let h = e.num(f64::NEG_INFINITY);
        assert_eq!(e.evaluate(h, None), f64::NEG_INFINITY);
    }

    #[test]
    fn an_empty_math_leaf_is_the_blank_expression() {
        let mut e = Engine::new();
        let t = e.import(&Tree::Div(
            Box::new(Tree::Num(2.0)),
            Box::new(Tree::Cell {
                cell: 0u32,
                math: true,
            }),
        ));
        let h = e.instantiate(t, &[f64::NAN]);
        assert_eq!(e.text(h), "2/\u{ff3f}");
        // A numeric leaf's NaN stays a number.
        let t = e.import(&Tree::Cell {
            cell: 0u32,
            math: false,
        });
        let h = e.instantiate(t, &[f64::NAN]);
        assert!(e.evaluate(h, None).is_nan());
    }

    #[test]
    fn a_derivative_is_a_template_too() {
        let mut e = Engine::new();
        let t = e.import(&Tree::Mul(vec![
            Tree::Cell {
                cell: 0,
                math: false,
            },
            Tree::Pow(Box::new(Tree::Sym("x".into())), Box::new(Tree::Num(2.0))),
        ]));
        let d = e.derivative(t, "x");
        let h = e.instantiate(d, &[3.0]);
        assert_ne!(h, d);
        assert_eq!(e.evaluate(h, Some(("x", 1.0))), 6.0);
    }

    #[test]
    fn clamp_and_wrap_hold_the_values() {
        let mut e = Engine::new();
        let cube = e.parse("x^3").unwrap();
        let c = e.clamp(cube, -3.0, 5.0);
        for (x, want) in [(-2.0, -3.0), (1.0, 1.0), (1.5, 3.375), (2.0, 5.0)] {
            assert!(
                (e.evaluate(c, Some(("x", x))) - want).abs() < 1e-12,
                "clamp at {x}"
            );
        }
        assert!(e.export::<u32>(c).is_some(), "a clamp is a tree");
        let w = e.wrap_periodic(cube, 3.0, -2.0);
        for x in [-2.0, -1.2, 0.4, 1.6, 2.0] {
            let want = -2.0 + (x * x * x + 2.0f64).rem_euclid(5.0);
            assert!(
                (e.evaluate(w, Some(("x", x))) - want).abs() < 1e-9,
                "wrap at {x}"
            );
        }
        assert!(e.export::<u32>(w).is_some(), "a wrap is a tree");
        let flat = e.clamp(cube, 2.0, 1.0);
        assert_eq!(e.evaluate(flat, Some(("x", 7.0))), 2.0);
    }

    #[test]
    fn unsupported_shapes_are_errors() {
        let mut e = Engine::new();
        assert!(e.parse_tree::<u32>("x = 2").is_err());
    }
}
