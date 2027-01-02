//! Equality over values with entries (ADR 0041, decision 8): the
//! JavaScript core's lattice (`checkEquality`), over the engine's own
//! equality of what is not a value with entries.
//!
//! A list compares entry by entry, and one value is a list of one; a
//! vector equals a tuple or another vector of the same entries, and no
//! array, interval, set or matrix; an interval compares by exact
//! positions and closedness, and equals the tuple (open) or array (closed)
//! of its ends; a set is its distinct entries, unordered; a matrix compares
//! row by row; a tuple equals no array. One value is a tuple, an array, a
//! vector or a set of one. Anything else is the engine's equality.

use math_expressions as me;
use me::expr::SeqKind;
use me::{EqOptions, Expr};

use crate::program::EQ_TOL;

/// A relation between a value and a set, or two sets (ANSWERS-1.6): `∈`, `∋`,
/// `⊂` (and `⊆`), `⊃` (and `⊇`). A negated one is the negation of its
/// relation, so it holds with a blank operand (VALUES-1.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SetRel {
    /// `a ∈ b`.
    ElementOf,
    /// `a ∋ b`.
    Contains,
    /// `a ⊂ b`, `a ⊆ b`: every element of `a` is in `b`.
    Subset,
    /// `a ⊃ b`, `a ⊇ b`.
    Superset,
}

/// Whether `a` stands in relation `rel` to `b`. A side that must be a set
/// and is a lone value makes it false (`x ∈ x`, `x ⊂ x`), and elements
/// compare as [`check_equality`] does with `opts`, so `1 ∈ {{1}, 2}` is false
/// (ANSWERS-1.6, amended). A blank operand makes it false (VALUES-1.3).
pub(crate) fn set_relation(
    a: &Expr,
    b: &Expr,
    rel: SetRel,
    opts: CompareOpts,
    eq: &EqOptions,
) -> bool {
    if super::engine::has_blank(a) || super::engine::has_blank(b) {
        return false;
    }
    // A side that is an interval, a union or an intersection of them is
    // the set of the reals in it (#3542): `1.5 ∈ (1, 2)` holds, and so does
    // `{1.5} ⊂ (1, 2)`; a pair beside it is an interval.
    // The set side decides: the element of a membership may be any value
    // (`R ∈ {a, R}` is a membership in a finite set).
    let (ai, bi) = (me::to_intervals(a), me::to_intervals(b));
    let reals = super::subset::Subset::names_reals;
    let real_sets = match rel {
        SetRel::ElementOf => reals(&bi),
        SetRel::Contains => reals(&ai),
        SetRel::Subset | SetRel::Superset => reals(&ai) || reals(&bi),
    };
    if real_sets {
        use super::subset::Subset;
        let var = Expr::sym("x");
        let set = |e: &Expr| match Subset::read(e, &var) {
            s @ Subset::Pieces(_) => Some(s),
            Subset::Invalid => None,
        };
        let point = |e: &Expr| match e {
            Expr::Seq(..) | Expr::Interval { .. } | Expr::Union(_) | Expr::Intersect(_) => None,
            _ => set(e),
        };
        let within = |x: Option<Subset>, y: Option<Subset>| match (x, y) {
            (Some(x), Some(y)) => x.within(&y),
            _ => false,
        };
        return match rel {
            SetRel::ElementOf => within(point(&ai), set(&bi)),
            SetRel::Contains => within(point(&bi), set(&ai)),
            SetRel::Subset => within(set(&ai), set(&bi)),
            SetRel::Superset => within(set(&bi), set(&ai)),
        };
    }
    let elements = |e: &Expr| match e {
        Expr::Seq(SeqKind::Set, xs) => Some(xs.clone()),
        _ => None,
    };
    let member = |x: &Expr, set: &[Expr]| set.iter().any(|y| check_equality(x, y, opts, eq) == 1.0);
    let subset = |a: &Expr, b: &Expr| match (elements(a), elements(b)) {
        (Some(xs), Some(ys)) => xs.iter().all(|x| member(x, &ys)),
        _ => false,
    };
    match rel {
        SetRel::ElementOf => elements(b).is_some_and(|ys| member(a, &ys)),
        SetRel::Contains => elements(a).is_some_and(|xs| member(b, &xs)),
        SetRel::Subset => subset(a, b),
        SetRel::Superset => subset(b, a),
    }
}

/// How two values compare, past the lattice.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct CompareOpts {
    /// Entries match in any order (`unorderedCompare`).
    pub unordered: bool,
    /// Some entries matching gives a fraction (`matchPartial`).
    pub partial: bool,
    /// Entries match only where they stand (`matchByExactPositions`).
    pub exact_positions: bool,
    /// As written (`symbolicEquality`), not by value.
    pub syntactic: bool,
    /// How far two numbers may differ and still match
    /// (`allowedErrorInNumbers`, ADR 0077), as [`error_bits`] holds it: 0
    /// for exact,
    /// None where it isn't written, for roundoff alone, a relative `1e-12`
    /// (`boolean.allowed-error`).
    pub allowed_error_bits: Option<std::num::NonZeroU64>,
    /// The allowed error is absolute, not relative (`allowedErrorIsAbsolute`).
    pub error_is_absolute: bool,
    /// The allowed error applies in exponents too
    /// (`includeErrorInNumberExponents`).
    pub error_in_exponents: bool,
    /// How each side of a pair is simplified first, as
    /// [`simplify_level`](crate::program::simplify_level) reads
    /// `simplifyOnCompare` (ADR 0095), where nothing before simplified
    /// them: a comparison of two references in the engine
    /// ([`Post::ComparePair`](crate::program::Post::ComparePair)).
    pub simplify: crate::program::Simplify,
    /// Each side of a pair expanded first (`expandOnCompare`), likewise.
    pub expand: bool,
    /// A blank matches a blank (`matchBlanks`, ANSWERS-1.9, VALUES-2.5), so
    /// `x + ＿` equals `x + ＿`; otherwise a blank equals nothing (VALUES-1.2).
    pub match_blanks: bool,
    /// Symbols match without regard to case (`caseInsensitiveMatch`): each
    /// side's lower-cased first, as the current core's `checkEquality`
    /// lower-cases the strings of both trees (`X^2` matches `x^2`).
    pub case_insensitive: bool,
    /// How many sign errors a match forgives (`numSignErrorsMatched`):
    /// with `n`, the second side with up to `n` of its subtrees negated
    /// equals the first (boolean.sign-errors; the current core's
    /// `equalSpecifiedSignErrors` asks for exactly `n`, so that a right
    /// answer isn't one); 0 for none. Not with `syntactic`.
    pub sign_errors: u8,
    /// How many items a list must show to match a periodic set
    /// (`numPeriodicSetMatchesRequired`): 0 for the default, 3.
    pub periodic_matches: u8,
    /// The allowed error is not `allowed_error_bits` but a third operand
    /// of the comparison (`allowedErrorInNumbers="$tol"`, #5580): a value
    /// a reader can change.
    pub error_from_arg: bool,
}

/// The allowed error `e`, no less than 0, as
/// [`CompareOpts::allowed_error_bits`] holds it: its bits flipped, which
/// are never 0, so that none takes no room of its own.
pub fn error_bits(e: f64) -> Option<std::num::NonZeroU64> {
    std::num::NonZeroU64::new(!e.to_bits())
}

impl CompareOpts {
    /// The allowed error written, where it isn't the default.
    fn written_error(&self) -> Option<f64> {
        self.allowed_error_bits
            .map(|bits| f64::from_bits(!bits.get()))
            .filter(|&e| e != EQ_TOL || self.error_is_absolute)
    }

    /// The allowed error the engine is asked to accept numbers within, 0
    /// for none: one written that is more than roundoff. Given one, the
    /// engine no longer tells `e^(10x)` from `e^(10x)+5`, so what is no
    /// more than roundoff is [`within_roundoff`]'s.
    pub fn allowed_error(&self) -> f64 {
        self.written_error()
            .filter(|&e| e > EQ_TOL || self.error_is_absolute)
            .unwrap_or(0.0)
    }
}

/// What a value is, for the lattice.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    List,
    /// A vector or an alt-vector.
    Vector,
    Tuple,
    Array,
    Set,
    /// An interval, its ends' closedness.
    Interval(bool, bool),
    Matrix,
    Other,
}

fn kind(e: &Expr) -> Kind {
    match e {
        Expr::Seq(SeqKind::List, _) => Kind::List,
        Expr::Seq(SeqKind::Vector | SeqKind::AltVector, _) => Kind::Vector,
        Expr::Seq(SeqKind::Tuple, _) => Kind::Tuple,
        Expr::Seq(SeqKind::Array, _) => Kind::Array,
        Expr::Seq(SeqKind::Set, _) => Kind::Set,
        Expr::Interval { closed, .. } => Kind::Interval(closed.0, closed.1),
        Expr::Matrix(_) => Kind::Matrix,
        _ => Kind::Other,
    }
}

/// The entries of a value with entries: a sequence's, an interval's two
/// ends, a matrix's rows as tuples; none for any other value.
fn entries(e: &Expr) -> Vec<Expr> {
    match e {
        Expr::Seq(_, xs) => xs.clone(),
        Expr::Interval { endpoints, .. } => vec![endpoints.0.clone(), endpoints.1.clone()],
        Expr::Matrix(m) if m.cols() > 0 => m
            .entries()
            .chunks(m.cols() as usize)
            .map(|row| Expr::Seq(SeqKind::Tuple, row.to_vec()))
            .collect(),
        _ => Vec::new(),
    }
}

/// `e` with each symbol that has a capital letter lower-cased.
fn lower_case_symbols(e: &Expr) -> Expr {
    let subs: std::collections::HashMap<String, Expr> = me::variables(e)
        .into_iter()
        .filter(|n| n.chars().any(char::is_uppercase))
        .map(|n| {
            let lower = Expr::sym(&n.to_lowercase());
            (n, lower)
        })
        .collect();
    if subs.is_empty() {
        e.clone()
    } else {
        me::substitute(e, &subs)
    }
}

/// How well a periodic set matches a list that shows it (`..., 1, 3, 5,
/// ...`), or with `opts.partial` another set, as the current core's
/// `periodicSetEquality`. None where neither is a set, or two are compared
/// whole.
fn periodic_match(a: &Expr, b: &Expr, opts: CompareOpts, eq: &EqOptions) -> Option<f64> {
    let is_set =
        |e: &Expr| matches!(e, Expr::OtherOp(name, _) if name.name() == "discrete_infinite_set");
    match (is_set(a), is_set(b)) {
        (true, true) => opts.partial.then(|| {
            let (a, b) = (me::canonicalize(a), me::canonicalize(b));
            me::match_discrete_infinite(&a, &b, eq, true, &eq.assumptions)
        }),
        (true, false) => Some(list_shows_set(a, b, opts)),
        (false, true) => Some(list_shows_set(b, a, opts)),
        (false, false) => None,
    }
}

/// How well `list` shows `set`, a set of one offset without a first or a
/// last item: dots at both ends, and between them enough items a period
/// apart, in order, the first of them in the set. With `opts.partial`, the
/// share of the items asked for that go on from the first, up to a tenth
/// less without the dots.
fn list_shows_set(set: &Expr, list: &Expr, opts: CompareOpts) -> f64 {
    let (Expr::OtherOp(_, pieces), Expr::Seq(SeqKind::List, items)) = (set, list) else {
        return 0.0;
    };
    let [Expr::Seq(SeqKind::Tuple, piece)] = pieces.as_slice() else {
        return 0.0;
    };
    let [offset, period, min_index, max_index] = piece.as_slice() else {
        return 0.0;
    };
    let value = |e: &Expr| match super::engine::evaluate_to_constant(e) {
        Some(v) if v.im == 0.0 => v.re,
        _ => f64::NAN,
    };
    if value(min_index) != f64::NEG_INFINITY || value(max_index) != f64::INFINITY {
        return 0.0;
    }
    let (offset, period) = (value(offset), value(period).abs());
    if !offset.is_finite() || !period.is_finite() {
        return 0.0;
    }
    let mut shown = items.as_slice();
    let mut dots = 0u8;
    if let [Expr::Ldots, rest @ ..] = shown {
        shown = rest;
        dots += 1;
    }
    if let [rest @ .., Expr::Ldots] = shown {
        shown = rest;
        dots += 1;
    }
    let required = match opts.periodic_matches {
        0 => 3,
        n => usize::from(n),
    };
    let whole = dots == 2 && shown.len() >= required;
    if shown.is_empty() || !(opts.partial || whole) {
        return 0.0;
    }
    let shown: Vec<f64> = shown.iter().map(value).collect();
    let within = 1e-10 * period;
    let from_set = (shown[0] - offset).rem_euclid(period);
    let from_set = from_set.min(period - from_set);
    if from_set.is_nan() || from_set >= within {
        return 0.0;
    }
    let matched = 1 + shown
        .windows(2)
        .take_while(|w| (w[1] - w[0] - period).abs() < within)
        .count();
    if whole && matched == shown.len() {
        return 1.0;
    }
    if !opts.partial {
        return 0.0;
    }
    let share = matched as f64 / shown.len().max(required) as f64;
    share * (9.0 + f64::from(dots) / 2.0) / 10.0
}

/// How equal `a` and `b` are, from 0 to 1: 1 when equal, a fraction only
/// when `opts.partial`.
pub(crate) fn check_equality(a: &Expr, b: &Expr, opts: CompareOpts, eq: &EqOptions) -> f64 {
    // The engine's options with the allowed error in numbers, when one is
    // asked; the engine accepts numbers within it, as the current core's
    // `checkEquality` asks math-expressions to.
    let with_error;
    let eq = if (opts.allowed_error() > 0.0 && eq.allowed_error_in_numbers != opts.allowed_error())
        || (opts.match_blanks && !eq.allow_blanks)
    {
        let mut with = EqOptions {
            allow_blanks: opts.match_blanks || eq.allow_blanks,
            ..eq.clone()
        };
        if opts.allowed_error() > 0.0 {
            with.allowed_error_in_numbers = opts.allowed_error();
            with.allowed_error_is_absolute = opts.error_is_absolute;
            with.include_error_in_number_exponents = opts.error_in_exponents;
        }
        with_error = with;
        &with_error
    } else {
        eq
    };
    let base = |x: &Expr, y: &Expr| -> f64 {
        let equal = if opts.sign_errors > 0 && !opts.syntactic {
            me::equal_with_sign_errors(y, x, eq, u32::from(opts.sign_errors)).is_some()
        } else if opts.syntactic {
            me::equals_syntactic(x, y, &of_larger(eq))
        } else if past_exact_powers(x) || past_exact_powers(y) {
            // A power no cell can hold exactly is compared by its value:
            // the engine's exact equality multiplies it out, which takes
            // as long as an author's exponent makes it.
            constants_within(x, y, eq).unwrap_or_else(|| me::equals_via_real(x, y, eq))
        } else if eq.allowed_error_in_numbers > 0.0 {
            // An expression with no variable is one number, whatever it is
            // made of (`boolean.allowed-error`). The engine takes the error
            // as a part of the first one's numbers: either order will do.
            constants_within(x, y, eq)
                .or_else(|| by_counterparts(x, y, eq))
                .unwrap_or_else(|| me::equals(x, y, eq) || me::equals(y, x, eq))
        } else {
            within_roundoff(x, y, opts.written_error(), eq)
        };
        // The engine takes `3/-0` for `3/0`.
        let signs_matter = opts.syntactic || opts.sign_errors == 0;
        if equal && !(signs_matter && opposite_infinities(x, y)) {
            1.0
        } else {
            0.0
        }
    };
    let (a, b) = if opts.syntactic && opts.allowed_error() > 0.0 {
        // As written, numbers within the error: a constant is its float
        // (`pi` is 3.14159...), as the current core's `checkEquality`
        // normalizes before it compares by syntax.
        (me::constants_to_floats(a), me::constants_to_floats(b))
    } else if opts.syntactic {
        (a.clone(), b.clone())
    } else {
        // What the engine leaves as written (`round(2.718, 2)`) at its
        // value, and sums of vectors and multiples of them as their entries.
        let of = |e: &Expr| {
            let worked = super::engine::worked_out(e);
            me::perform_vector_matrix_additions_scalar_multiplications(worked.as_ref().unwrap_or(e))
        };
        (of(a), of(b))
    };
    let (a, b) = if opts.case_insensitive {
        (lower_case_symbols(&a), lower_case_symbols(&b))
    } else {
        (a, b)
    };
    if let Some(matched) = periodic_match(&a, &b, opts, eq) {
        return matched;
    }
    let (ka, kb) = (kind(&a), kind(&b));
    let mut unordered = opts.unordered;
    let mut exact = opts.exact_positions;
    let mut on_recursion = CompareOpts {
        unordered: false,
        partial: false,
        exact_positions: false,
        syntactic: opts.syntactic,
        ..opts
    };
    let one = |e: &Expr| vec![e.clone()];
    let distinct = |xs: Vec<Expr>| {
        let mut out: Vec<Expr> = Vec::with_capacity(xs.len());
        for x in xs {
            if !out.iter().any(|y| base(y, &x) == 1.0) {
                out.push(x);
            }
        }
        out
    };
    use Kind::*;
    let (xs, ys) = match (ka, kb) {
        (List, List) => (entries(&a), entries(&b)),
        (List, _) => (entries(&a), one(&b)),
        (_, List) => (one(&a), entries(&b)),
        (Vector, Interval(..) | Matrix | Array | Set)
        | (Interval(..) | Matrix | Array | Set, Vector) => {
            return 0.0;
        }
        (Vector, Vector | Tuple) | (Tuple, Vector) => (entries(&a), entries(&b)),
        (Vector, _) => (entries(&a), one(&b)),
        (_, Vector) => (one(&a), entries(&b)),
        (Interval(l, r), _) | (_, Interval(l, r)) => {
            exact = true;
            let (interval, other, ko) = if matches!(ka, Interval(..)) {
                (&a, &b, kb)
            } else {
                (&b, &a, ka)
            };
            let ends = entries(interval);
            let others = match ko {
                Tuple if !l && !r => entries(other),
                Array if l && r => entries(other),
                Interval(l2, r2) if (l2, r2) == (l, r) => entries(other),
                _ => return 0.0,
            };
            if others.len() != 2 {
                return 0.0;
            }
            if matches!(ka, Interval(..)) {
                (ends, others)
            } else {
                (others, ends)
            }
        }
        (Matrix, Matrix) => {
            exact = true;
            on_recursion.exact_positions = true;
            on_recursion.partial = true;
            (entries(&a), entries(&b))
        }
        (Matrix, _) | (_, Matrix) => return 0.0,
        (Set, Tuple | Array) | (Tuple | Array, Set) => return 0.0,
        // Sets compare as sets: order never matters, and repeats don't
        // by value; as written (`symbolicEquality`) each element counts as
        // often as it is written (ANSWERS-1.6).
        // A set's elements have no positions: `matchByExactPositions`
        // changes nothing (`answer.compare-settings`).
        (Set, Set) if opts.syntactic => {
            exact = false;
            unordered = true;
            (entries(&a), entries(&b))
        }
        (Set, Set) => {
            exact = false;
            unordered = true;
            (distinct(entries(&a)), distinct(entries(&b)))
        }
        // A lone value never matches a set, `x` against `{x}` included
        // (ANSWERS-1.6).
        (Set, _) | (_, Set) => return 0.0,
        (Tuple, Array) | (Array, Tuple) => return 0.0,
        (Tuple, Tuple) | (Array, Array) => (entries(&a), entries(&b)),
        (Tuple | Array, _) => (entries(&a), one(&b)),
        (_, Tuple | Array) => (one(&a), entries(&b)),
        (Other, Other) => return base(&a, &b),
    };
    if exact {
        unordered = false;
    }
    let sub = |x: &Expr, y: &Expr| check_equality(x, y, on_recursion, eq);
    let (n1, n2) = (xs.len(), ys.len());
    let longest = n1.max(n2) as f64;
    if !unordered {
        let matched: f64 = xs.iter().zip(&ys).map(|(x, y)| sub(x, y)).sum();
        if n1 == n2 && matched == n1 as f64 {
            return 1.0;
        }
        if !opts.partial {
            return 0.0;
        }
        if exact {
            return matched / longest;
        }
        // The best common subsequence.
        let mut c = vec![vec![0.0f64; n2 + 1]; n1 + 1];
        for i in 0..n1 {
            for j in 0..n2 {
                c[i + 1][j + 1] = (c[i][j] + sub(&xs[i], &ys[j]))
                    .max(c[i + 1][j])
                    .max(c[i][j + 1]);
            }
        }
        return c[n1][n2] / longest;
    }
    // Any order: each entry of the first takes the best unused match.
    let mut used = vec![false; n2];
    let mut matched = 0.0;
    for x in &xs {
        let mut best = (0.0, None);
        for (j, y) in ys.iter().enumerate() {
            if used[j] {
                continue;
            }
            let s = sub(x, y);
            if s > best.0 {
                best = (s, Some(j));
            }
        }
        if let (s, Some(j)) = best {
            matched += s;
            used[j] = true;
        }
    }
    if n1 == n2 && matched == n1 as f64 {
        return 1.0;
    }
    if !opts.partial {
        return 0.0;
    }
    matched / longest
}

/// Whether `e` holds an integer power whose exact value is past the bits
/// the core lets the engine fold (`limits().max_pow_bits`): `b^k` with
/// `|k|` times `b`'s bits past it, a base that is no number taken as 64
/// bits, a base with a variable never. The engine's certified equality would multiply it out
/// regardless, one multiplication of an ever larger rational per power,
/// and an author's exponent (`(2+3)^71930003`) would hang the tick.
fn past_exact_powers(e: &Expr) -> bool {
    let limit = crate::sym::engine::limits().max_pow_bits as f64;
    e.any_subexpr(&|x| {
        let Expr::Pow(b, k) = x else {
            return false;
        };
        let Expr::Num(k) = k.as_ref() else {
            return false;
        };
        // A base with a variable is never multiplied out exactly.
        if b.any_subexpr(&|y| matches!(y, Expr::Sym(_))) {
            return false;
        }
        let k = k.to_f64().abs();
        if !k.is_finite() {
            return false;
        }
        let bits = match b.as_ref() {
            Expr::Num(n) => {
                let v = n.to_f64().abs();
                if v == 0.0 || v == 1.0 || !v.is_finite() {
                    0.0
                } else {
                    crate::fmath::log2(v).abs().max(1.0)
                }
            }
            _ => 64.0,
        };
        k * bits > limit
    })
}

/// `eq` with its relative allowed error as the engine's comparison of two
/// numbers needs it. An allowed error is a part of the larger number
/// (`boolean.allowed-error`), the engine's one of the smaller: for numbers
/// of one sign, differing by at most `t` of the larger is differing by at
/// most `t / (1 - t)` of the smaller. The last factor keeps a difference of
/// exactly the allowed error (`99 = 100` within `0.01`) through rounding.
fn of_larger(eq: &EqOptions) -> std::borrow::Cow<'_, EqOptions> {
    let t = eq.allowed_error_in_numbers;
    if eq.allowed_error_is_absolute || t <= 0.0 || t >= 1.0 {
        return std::borrow::Cow::Borrowed(eq);
    }
    std::borrow::Cow::Owned(EqOptions {
        allowed_error_in_numbers: t / (1.0 - t) * (1.0 + 1e-14),
        ..eq.clone()
    })
}

/// With an allowed error in numbers, `x` and `y` whose canonical forms
/// differ only in their numbers: each number compared with its
/// counterpart, an exponent's exactly unless
/// `includeErrorInNumberExponents` (`boolean.allowed-error`). Sampling
/// would let a number's error spread into the others (`10.002x^2` against
/// `10x^2` within `0.0001`, #3744). None where there is no allowed error
/// or the forms differ in more than their numbers.
fn by_counterparts(x: &Expr, y: &Expr, eq: &EqOptions) -> Option<bool> {
    let (cx, cy) = (me::canonicalize(x), me::canonicalize(y));
    if shape(&cx) != shape(&cy) {
        return None;
    }
    // Counterparts of opposite sign are no number and its approximation:
    // the forms line up by accident (`(1-x)(x+2)` against `(x-1)(-x-2)`,
    // their factors sorted), so they are compared by value.
    let (mut nx, mut ny) = (Vec::new(), Vec::new());
    if !numbers(&cx, &mut nx) || !numbers(&cy, &mut ny) || nx.len() != ny.len() {
        return None;
    }
    if nx
        .iter()
        .zip(&ny)
        .any(|(a, b)| a.is_negative() != b.is_negative())
    {
        return None;
    }
    Some(me::equals_syntactic(&cx, &cy, &of_larger(eq)))
}

/// `e`'s numbers in order, where it is built of sums, products,
/// quotients, powers and negations of numbers, variables and constants;
/// false for anything else.
fn numbers<'a>(e: &'a Expr, out: &mut Vec<&'a me::Number>) -> bool {
    match e {
        Expr::Num(n) => {
            out.push(n);
            true
        }
        Expr::Sym(_) | Expr::Const(_) => true,
        Expr::Add(xs) | Expr::Mul(xs) => xs.iter().all(|x| numbers(x, out)),
        Expr::Div(a, b) | Expr::Pow(a, b) => numbers(a, out) && numbers(b, out),
        Expr::Neg(a) => numbers(a, out),
        _ => false,
    }
}

/// `e`'s tree with each number left out: its shape.
fn shape(e: &Expr) -> String {
    let full = format!("{e:?}");
    let mut out = String::with_capacity(full.len());
    let mut rest = full.as_str();
    while let Some(i) = rest.find("Num(") {
        out.push_str(&rest[..i]);
        out.push('#');
        let mut depth = 0usize;
        let mut end = rest.len();
        for (k, c) in rest[i + 3..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = i + 3 + k + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// Whether one of `x` and `y` is ∞ and the other -∞ (`boolean.compare`).
fn opposite_infinities(x: &Expr, y: &Expr) -> bool {
    let infinite = |e| super::engine::evaluate_to_constant(e).filter(|z| z.re.is_infinite());
    infinite(x).is_some_and(|a| infinite(y).is_some_and(|b| a.re == -b.re))
}

/// Whether two constants agree by value, to the allowed error in numbers
/// or to a relative `1e-12`, and None where either has no value. Of one that
/// is infinite, or past what a float holds, no difference can be taken: the
/// two agree only where they are equal exactly (`infinity = infinity`).
fn constants_within(x: &Expr, y: &Expr, eq: &EqOptions) -> Option<bool> {
    let a = super::engine::evaluate_to_constant(x)?;
    let b = super::engine::evaluate_to_constant(y)?;
    let size = |re: f64, im: f64| crate::fmath::hypot(re, im);
    let larger = size(a.re, a.im).max(size(b.re, b.im));
    if !larger.is_finite() {
        let exactly = EqOptions {
            allowed_error_in_numbers: 0.0,
            ..eq.clone()
        };
        return Some(me::equals(x, y, &exactly));
    }
    let absolute = eq.allowed_error_is_absolute && eq.allowed_error_in_numbers > 0.0;
    let scale = if absolute { 1.0 } else { larger };
    let error = match eq.allowed_error_in_numbers {
        e if e > 0.0 => e,
        _ => EQ_TOL,
    };
    // The difference has the roundoff of the two it is of.
    let allowed = error * scale + f64::EPSILON * larger;
    Some(size(a.re - b.re, a.im - b.im) <= allowed)
}

/// Whether `x` and `y` are equal but for roundoff (`boolean.allowed-error`):
/// of a relative `1e-12`, where `written` is None, or of the smaller error
/// written, 0 for none at all. Two whole numbers have no roundoff by
/// default, and a number a computation left as a float has its own.
fn within_roundoff(x: &Expr, y: &Expr, written: Option<f64>, eq: &EqOptions) -> bool {
    let error = written.unwrap_or(EQ_TOL);
    let whole = |n: &me::Number| n.rational_parts().is_none();
    let near = |a: &me::Number, b: &me::Number| {
        let (v, w) = (a.to_f64(), b.to_f64());
        let size = v.abs().max(w.abs());
        if a == b {
            true
        } else if a.is_inexact() || b.is_inexact() {
            (v - w).abs() <= (error + 2.0 * f64::EPSILON) * size
        } else {
            error > 0.0
                && (v - w).abs() <= (error + f64::EPSILON) * size
                && !(written.is_none() && whole(a) && whole(b))
        }
    };
    let equal = me::equals(x, y, eq);
    if equal && written.is_none() {
        return true;
    }
    if constants_within(x, y, eq).is_none() {
        // Written alike but for their numbers, and each number beside its
        // counterpart.
        let (cx, cy) = (me::canonicalize(x), me::canonicalize(y));
        let (mut nx, mut ny) = (Vec::new(), Vec::new());
        let alike = shape(&cx) == shape(&cy)
            && numbers(&cx, &mut nx)
            && numbers(&cy, &mut ny)
            && nx.len() == ny.len();
        let all =
            |f: &dyn Fn(&me::Number, &me::Number) -> bool| nx.iter().zip(&ny).all(|(a, b)| f(a, b));
        // Numbers further apart than roundoff may be another way to write
        // the same (`4^(2x)`, `2^(4x)`).
        let by_roundoff = |a: &me::Number, b: &me::Number| {
            (a.to_f64() - b.to_f64()).abs() <= EQ_TOL * a.to_f64().abs().max(b.to_f64().abs())
        };
        return match equal {
            true => !alike || !all(&by_roundoff) || all(&near),
            false => alike && all(&near),
        };
    }
    let (sx, sy) = (me::simplify(x), me::simplify(y));
    match (&sx, &sy) {
        (Expr::Num(a), Expr::Num(b)) => near(a, b),
        _ if !equal || sx == sy => equal,
        // A root or a constant beside a number: proved equal, or apart by
        // no more than the error. Neither a number, each has its roundoff.
        (Expr::Num(n), _) | (_, Expr::Num(n)) => {
            let proved = EqOptions {
                relative_tolerance: 0.0,
                ..eq.clone()
            };
            let with = EqOptions {
                allowed_error_in_numbers: error,
                ..eq.clone()
            };
            (error == 0.0 && n.is_inexact())
                || me::equals(&sx, &sy, &proved)
                || (error > 0.0 && constants_within(&sx, &sy, &with) == Some(true))
        }
        _ => true,
    }
}
