//! The parse arena: math text parsed at compile time, cell leaves holding
//! plan ids (slots, once a build stamps it). It decides whether a math is
//! numeric and lowers it to operators, and gives geometry its linear
//! coefficients. It is not used at tick time.
//!
//! The text is parsed by the symbolic engine and lowered into the arena
//! ([`super::lower`], ADR 0115). The tokenizer here only splits text where
//! the compile needs its structure before a parse (a point list's items,
//! an equation's sides, a condition's operands) and finds where its
//! references sit; each piece is [`spelled`] and parsed by the engine.

use super::RefId;
use crate::program::{nan_max, nan_min};
pub(crate) use crate::sym::Bracketed;
use crate::sym::{Brackets, Shape, Tree};

crate::index::index_type! {
    /// An expression: a position in an [`Arena`].
    pub(crate) struct ExprId;
}

/// Expressions of one arena, a bit for each up to the last: for a mark many
/// may bear, which a hash set would keep whole.
#[derive(Debug, Clone, Default)]
pub(crate) struct ExprSet(Vec<u64>);

impl ExprSet {
    pub(crate) fn insert(&mut self, id: ExprId) {
        let word = id.index() / 64;
        if word >= self.0.len() {
            self.0.resize(word + 1, 0);
        }
        self.0[word] |= 1 << (id.index() % 64);
    }

    pub(crate) fn contains(&self, id: &ExprId) -> bool {
        self.0
            .get(id.index() / 64)
            .is_some_and(|w| w >> (id.index() % 64) & 1 == 1)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// A math expression, a node of an [`Arena`]: over reference plans in the
/// compile, over slots in a build.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Expr<L> {
    Num(f64),
    /// A free symbol such as `x`.
    Sym(String),
    /// A numeric leaf, `$a` inside a math: a reference plan id in the
    /// compile's arena, a slot (`SlotId`) in a build's.
    Cell(L),
    Add(ExprId, ExprId),
    Sub(ExprId, ExprId),
    Mul(ExprId, ExprId),
    Div(ExprId, ExprId),
    Pow(ExprId, ExprId),
    Neg(ExprId),
    /// `round(x)`, `min(a, b)`: a function the lowering knows. A clamp's
    /// bounds are always numbers.
    Call(Func, Vec<ExprId>),
    /// An operator over math that only the symbolic engine computes (ADR
    /// 0043), over these operands: a `<sum>`'s or an `<abs>`'s. Its text
    /// (`SymText`) says what it does with them; here it stands for their
    /// symbols and leaves, which decide whether it is symbolic, and is
    /// never numeric.
    Operator(Vec<ExprId>),
    /// A value with entries (ADR 0041, decision 8): `a, b`, `(a, b)`,
    /// `[a, b)`, `{a, b}`, `⟨a, b⟩`, its entries in order. Always
    /// symbolic: the symbolic engine reads its head from the text. With no
    /// entries, constant math text only the engine reads (a relation, `4 <
    /// x <= 5`; `Reader::parse_math_text`).
    Shape(Vec<ExprId>),
    /// Math text only the symbolic engine reads (ADR 0083, ADR 0115): what
    /// the arena has no node for (a relation `4 < x <= 5`, logic, a call
    /// to a function the lowering does not know) or the compile does not
    /// lower (`\frac{x}{z}` read as LaTeX, `x^()`), over these reference
    /// leaves and free symbols. Always symbolic; the engine reads the text.
    Written(Vec<ExprId>),
}

/// How the cells a reference inside math names sit in the expression,
/// when it names a value of several (ADR 0089): a point's or a vector's
/// coordinates are a tuple, a list's entries a list (`a, b, c`), each
/// entry `width` cells (a point list's, a tuple of two). The type pass
/// settles it from what the reference names; the build and the template
/// graph read it ([`Plans::leaf_shapes`](super::Plans)) where they bind
/// the leaf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LeafShape {
    /// A tuple of the first `len` cells: `(x, y)`. A tuple's cells past
    /// its entries are none of its value.
    Tuple {
        /// How many entries it has.
        len: u8,
    },
    /// A capped list read whole (ADR 0041 decision 2): its live entries,
    /// `width` cells each, one value an operator makes of its live length
    /// and its entries (`SymKind::LiveList`), bound as one math leaf.
    Live {
        /// Cells per entry.
        width: u8,
        /// Where the reference sits among brackets (LISTS-2.9); a point's
        /// coordinates, wherever they are, are alone in parentheses.
        bracket: Bracketed,
    },
    /// One math cell holding a list (a repeat's or a collect's values) in
    /// brackets: what they make of its entries (`SymKind::ListAmong`),
    /// bound as one math leaf.
    ListCell {
        /// Where the reference sits among them (LISTS-2.9).
        bracket: Bracketed,
    },
    /// A list of entries, `width` cells each.
    List {
        /// Cells per entry: a tuple of them when more than one.
        width: u8,
        /// Where the reference sits among brackets (LISTS-2.9).
        bracket: Bracketed,
    },
}

/// `tree` with each list a [`Bracketed::Entry`] reference made
/// (`Tree::Shape(Shape::List, ..)` inside another shape) spliced into the
/// shape around it (LISTS-2.9): `($l, 7)` with `l` holding 1 and 2 is
/// `(1, 2, 7)`. A shape that took a splice is read as the text written
/// out with the items ([`Bracketed::around`]); where that is the missing
/// value, `missing`. A leaf `among` says is a list's entries, counted in
/// the tick, keeps the shape it is alone in, which the engine reads with
/// them (`($s, $l)` with `l` empty and `s` a live sequence).
pub(crate) fn splice_lists<L: Clone>(
    tree: Tree<L>,
    missing: &impl Fn() -> Tree<L>,
    among: &impl Fn(&L) -> bool,
) -> Tree<L> {
    let go = |t: Tree<L>| splice_lists(t, missing, among);
    let boxed = |t: Box<Tree<L>>| Box::new(splice_lists(*t, missing, among));
    match tree {
        Tree::Shape(kind, entries) if kind != Shape::List => {
            let mut spliced = false;
            let mut out = Vec::with_capacity(entries.len());
            for e in entries {
                match go(e) {
                    Tree::Shape(Shape::List, items) => {
                        spliced = true;
                        out.extend(items);
                    }
                    e => out.push(e),
                }
            }
            let live = matches!(&out[..], [Tree::Cell { cell, .. }] if among(cell));
            if !spliced || live {
                return Tree::Shape(kind, out);
            }
            Bracketed::around(kind, out).unwrap_or_else(missing)
        }
        // A list a reference made that no shape took (none should be
        // left): with no entries, the missing value.
        Tree::Shape(Shape::List, entries) if entries.is_empty() => missing(),
        Tree::Shape(kind, entries) => Tree::Shape(kind, entries.into_iter().map(go).collect()),
        Tree::Add(xs) => Tree::Add(xs.into_iter().map(go).collect()),
        Tree::Mul(xs) => Tree::Mul(xs.into_iter().map(go).collect()),
        // A function's arguments take a list's items as a shape's entries
        // do (`sum(1, $l, 10)`, LISTS-2.9, #4315).
        Tree::Call(f, xs) => {
            let mut out = Vec::with_capacity(xs.len());
            for x in xs {
                match x {
                    // One of no items is no argument.
                    Tree::Shape(Shape::List, items) => out.extend(items.into_iter().map(go)),
                    x => out.push(go(x)),
                }
            }
            if out.is_empty() {
                out.push(missing());
            }
            Tree::Call(f, out)
        }
        Tree::ApplyCell { cell, math, args } => Tree::ApplyCell {
            cell,
            math,
            args: args.into_iter().map(go).collect(),
        },
        Tree::Sub(a, b) => Tree::Sub(boxed(a), boxed(b)),
        Tree::Div(a, b) => Tree::Div(boxed(a), boxed(b)),
        Tree::Pow(a, b) => Tree::Pow(boxed(a), boxed(b)),
        Tree::Neg(a) => Tree::Neg(boxed(a)),
        // A function given a list alone takes its items as arguments
        // (`max($l)`, #4315).
        Tree::Apply(f, a) => match go(*a) {
            Tree::Shape(Shape::List, items) if items.len() > 1 => Tree::Call(f, items),
            Tree::Shape(Shape::List, mut items) if items.len() == 1 => {
                Tree::Apply(f, Box::new(items.remove(0)))
            }
            a => Tree::Apply(f, Box::new(a)),
        },
        leaf @ (Tree::Num(_) | Tree::Sym(_) | Tree::Cell { .. } | Tree::Written(_)) => leaf,
    }
}

impl LeafShape {
    /// The expression the cells `cells` make, in order. A list of one
    /// entry is that entry, as the current core reads a list of one as
    /// its value; a list of none is `None`, which the caller reads as the
    /// missing value (the blank), as the current core shows it, and so is
    /// a tuple of none.
    pub(crate) fn tree<L>(self, mut cells: Vec<Tree<L>>) -> Option<Tree<L>> {
        if cells.is_empty() {
            return self.empty();
        }
        let (width, bracket) = match self {
            LeafShape::Tuple { len } => {
                cells.truncate(usize::from(len));
                // A tuple of one is its entry: a point of one dimension
                // (#2989).
                if cells.len() == 1 {
                    return cells.pop();
                }
                return Some(Tree::Shape(Shape::Tuple, cells));
            }
            LeafShape::List { width, bracket } => (usize::from(width.max(1)), bracket),
            LeafShape::Live { width, .. } => (usize::from(width.max(1)), Bracketed::None),
            LeafShape::ListCell { .. } => return cells.pop(),
        };
        let entry = |cells: Vec<Tree<L>>| match <[Tree<L>; 1]>::try_from(cells) {
            Ok([one]) => one,
            Err(cells) => Tree::Shape(Shape::Tuple, cells),
        };
        let n = cells.len() / width;
        cells.truncate(n * width);
        let mut entries = Vec::with_capacity(n);
        let mut rest = cells.into_iter();
        for _ in 0..n {
            entries.push(entry(rest.by_ref().take(width).collect()));
        }
        match bracket {
            Bracketed::Alone(kind) => return Bracketed::around(kind, entries),
            // Kept a list whatever its count, for the shape around to
            // splice.
            Bracketed::Entry => return Some(Tree::Shape(Shape::List, entries)),
            Bracketed::None | Bracketed::Angled => {}
        }
        match <[Tree<L>; 1]>::try_from(entries) {
            Ok([one]) => Some(one),
            Err(entries) if entries.is_empty() => None,
            Err(entries) => Some(Tree::Shape(Shape::List, entries)),
        }
    }

    /// The expression a reference of this shape naming no cells makes:
    /// an empty list for the shape around to splice in `($l, 7)` and
    /// `{$l}`, else none, the missing value.
    pub(crate) fn empty<L>(self) -> Option<Tree<L>> {
        match self {
            LeafShape::List {
                bracket: Bracketed::Entry,
                ..
            } => Some(Tree::Shape(Shape::List, Vec::new())),
            _ => None,
        }
    }

    /// How many of the cells a reference names the expression reads: a
    /// tuple's entries, every cell of a list.
    pub(crate) fn cells_read(self, named: usize) -> usize {
        match self {
            LeafShape::Tuple { len } => named.min(usize::from(len)),
            LeafShape::List { .. } | LeafShape::Live { .. } => named,
            LeafShape::ListCell { .. } => named.min(1),
        }
    }
}

/// The functions numeric math text can call, each lowered to its operator
/// (ADR 0083): DoenetML's `round`, `floor`, `min`, `max` and `clamp`, and
/// the functions the current core evaluates numerically
/// (`evaluate_to_constant`), by the names the symbolic engine reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Func {
    Round,
    Floor,
    Min,
    Max,
    /// `clamp(x, lo, hi)`, with number bounds.
    Clamp,
    /// `mod(a, b)`, as `<mod>` computes it (CORE-REQUESTS row 190).
    Mod,
    Sqrt,
    Cbrt,
    Abs,
    Sign,
    Ceil,
    Exp,
    /// `log` and `ln`: the natural logarithm, as in the current core.
    Ln,
    Log10,
    Sin,
    Cos,
    Tan,
    Sec,
    Csc,
    Cot,
    Asin,
    Acos,
    Atan,
    Asec,
    Acsc,
    Acot,
    Sinh,
    Cosh,
    Tanh,
    Sech,
    Csch,
    Coth,
    Asinh,
    Acosh,
    Atanh,
    Acoth,
    Acsch,
    Asech,
    /// The engine's own functions of numbers, evaluated by its numerics so
    /// a `<number>` gives what the engine gives (CORE-REQUESTS row 195).
    Erf,
    /// `n!`, and `factorial(n)`: `Γ(n + 1)`.
    Factorial,
    Arg,
    Re,
    Im,
    Atan2,
    NPr,
    NCr,
    NthRoot,
}

/// How a [`Func`] lowers: to one operator over its argument, the
/// reciprocal of one (`sec` is `1 / cos`), or one over the argument's
/// reciprocal (`asec(x)` is `acos(1 / x)`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Lowered {
    Op(crate::program::OpSpec),
    Recip(crate::program::OpSpec),
    OfRecip(crate::program::OpSpec),
}

impl Func {
    /// The names math text calls each by, the first the one it is spelled
    /// by ([`Func::name`]).
    const NAMES: &[(&str, Func)] = &[
        ("round", Func::Round),
        ("floor", Func::Floor),
        ("min", Func::Min),
        ("max", Func::Max),
        ("clamp", Func::Clamp),
        ("mod", Func::Mod),
        ("sqrt", Func::Sqrt),
        ("cbrt", Func::Cbrt),
        ("abs", Func::Abs),
        ("sign", Func::Sign),
        ("ceil", Func::Ceil),
        ("exp", Func::Exp),
        ("log", Func::Ln),
        ("ln", Func::Ln),
        ("log10", Func::Log10),
        ("sin", Func::Sin),
        ("cos", Func::Cos),
        ("tan", Func::Tan),
        ("sec", Func::Sec),
        ("csc", Func::Csc),
        ("cot", Func::Cot),
        ("asin", Func::Asin),
        ("arcsin", Func::Asin),
        ("acos", Func::Acos),
        ("arccos", Func::Acos),
        ("atan", Func::Atan),
        ("arctan", Func::Atan),
        ("asec", Func::Asec),
        ("arcsec", Func::Asec),
        ("acsc", Func::Acsc),
        ("arccsc", Func::Acsc),
        ("acot", Func::Acot),
        ("arccot", Func::Acot),
        ("sinh", Func::Sinh),
        ("cosh", Func::Cosh),
        ("tanh", Func::Tanh),
        ("sech", Func::Sech),
        ("csch", Func::Csch),
        ("coth", Func::Coth),
        ("asinh", Func::Asinh),
        ("arcsinh", Func::Asinh),
        ("acosh", Func::Acosh),
        ("arccosh", Func::Acosh),
        ("atanh", Func::Atanh),
        ("arctanh", Func::Atanh),
        ("acoth", Func::Acoth),
        ("arccoth", Func::Acoth),
        ("acsch", Func::Acsch),
        ("arccsch", Func::Acsch),
        ("asech", Func::Asech),
        ("arcsech", Func::Asech),
        ("erf", Func::Erf),
        ("factorial", Func::Factorial),
        ("arg", Func::Arg),
        ("re", Func::Re),
        ("im", Func::Im),
        ("atan2", Func::Atan2),
        ("nPr", Func::NPr),
        ("nCr", Func::NCr),
        ("nthroot", Func::NthRoot),
    ];

    pub(crate) fn named(name: &str) -> Option<Func> {
        Self::NAMES
            .iter()
            .find(|(n, _)| *n == name)
            .map(|&(_, f)| f)
    }

    /// A name [`Func::named`] reads it by.
    pub(crate) fn name(self) -> &'static str {
        Self::NAMES
            .iter()
            .find(|(_, f)| *f == self)
            .map_or("", |&(n, _)| n)
    }

    /// Whether the symbolic engine reads and prints a call to it, so a
    /// lowered math calling it can show its expression (ADR 0046):
    /// `round(＿) + 1`, `min(＿, 1)`. The engine has no `clamp`.
    pub(crate) fn engine_reads(self) -> bool {
        !matches!(self, Func::Clamp)
    }

    /// Whether only numeric math may call it: DoenetML's own `round`,
    /// `floor`, `min`, `max` and `clamp`, which a symbolic math refuses.
    /// The others are the engine's functions too (ADR 0083), which a
    /// symbolic `<math>` keeps as written (`sin(x)`, and the constant
    /// `sin(1)`, ADR 0043); over numbers they lower, as `$n + 1` does
    /// (`sin($n)`, ADR 0089).
    pub(crate) fn numeric_only(self) -> bool {
        matches!(
            self,
            Func::Round | Func::Floor | Func::Min | Func::Max | Func::Clamp
        )
    }

    /// Whether `n` arguments are allowed: `min` and `max` take any but none.
    /// (`log(x, b)` and `round(x, n)` are the engine's, kept as written,
    /// as the current core keeps them: `Lowering::expr`.)
    pub(crate) fn takes(self, n: usize) -> bool {
        match self {
            Func::Min | Func::Max => n >= 1,
            Func::Clamp => n == 3,
            Func::Mod | Func::Atan2 | Func::NPr | Func::NCr | Func::NthRoot => n == 2,
            _ => n == 1,
        }
    }

    /// How a one-argument function lowers; `None` for `round`, `floor`,
    /// `min`, `max`, `clamp` and the functions of two arguments, which the
    /// lowering spells out itself.
    pub(crate) fn lowered(self) -> Option<Lowered> {
        use crate::program::OpSpec as S;
        Some(match self {
            Func::Round
            | Func::Floor
            | Func::Min
            | Func::Max
            | Func::Clamp
            | Func::Mod
            | Func::Atan2
            | Func::NPr
            | Func::NCr
            | Func::NthRoot => {
                return None;
            }
            Func::Acoth => Lowered::OfRecip(S::Atanh),
            Func::Acsch => Lowered::OfRecip(S::Asinh),
            Func::Asech => Lowered::OfRecip(S::Acosh),
            Func::Erf => Lowered::Op(S::Erf),
            Func::Factorial => Lowered::Op(S::Factorial),
            Func::Arg => Lowered::Op(S::Arg),
            Func::Re => Lowered::Op(S::Re),
            Func::Im => Lowered::Op(S::Im),
            Func::Sqrt => Lowered::Op(S::Sqrt),
            Func::Cbrt => Lowered::Op(S::Cbrt),
            Func::Abs => Lowered::Op(S::Abs),
            Func::Sign => Lowered::Op(S::Sign),
            Func::Ceil => Lowered::Op(S::Ceil),
            Func::Exp => Lowered::Op(S::Exp),
            Func::Ln => Lowered::Op(S::Ln),
            Func::Log10 => Lowered::Op(S::Log10),
            Func::Sin => Lowered::Op(S::Sin),
            Func::Cos => Lowered::Op(S::Cos),
            Func::Tan => Lowered::Op(S::Tan),
            Func::Sec => Lowered::Recip(S::Cos),
            Func::Csc => Lowered::Recip(S::Sin),
            Func::Cot => Lowered::Recip(S::Tan),
            Func::Asin => Lowered::Op(S::Asin),
            Func::Acos => Lowered::Op(S::Acos),
            Func::Atan => Lowered::Op(S::Atan),
            Func::Asec => Lowered::OfRecip(S::Acos),
            Func::Acsc => Lowered::OfRecip(S::Asin),
            Func::Acot => Lowered::OfRecip(S::Atan),
            Func::Sinh => Lowered::Op(S::Sinh),
            Func::Cosh => Lowered::Op(S::Cosh),
            Func::Tanh => Lowered::Op(S::Tanh),
            Func::Sech => Lowered::Recip(S::Cosh),
            Func::Csch => Lowered::Recip(S::Sinh),
            Func::Coth => Lowered::Recip(S::Tanh),
            Func::Asinh => Lowered::Op(S::Asinh),
            Func::Acosh => Lowered::Op(S::Acosh),
            Func::Atanh => Lowered::Op(S::Atanh),
        })
    }

    /// The value over number arguments, as the operators compute it.
    pub(crate) fn eval(self, args: &[f64]) -> f64 {
        let x = args[0];
        match self {
            Func::Round => crate::program::round_to_decimals(x, 0.0),
            Func::Floor => crate::program::snap_to_integer(x, f64::floor),
            // Not `f64::max`, which leaves a NaN out: `max(x, 6)` is no number.
            Func::Min => args.iter().copied().reduce(nan_min).unwrap(),
            Func::Max => args.iter().copied().reduce(nan_max).unwrap(),
            Func::Clamp => args[0].clamp(args[1], args[2]),
            Func::Mod => crate::program::modulo(args[0], args[1]),
            Func::Sqrt => x.sqrt(),
            Func::Cbrt => crate::fmath::cbrt(x),
            Func::Abs => x.abs(),
            Func::Sign => {
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    x
                }
            }
            Func::Ceil => crate::program::snap_to_integer(x, f64::ceil),
            Func::Exp => crate::fmath::exp(x),
            Func::Ln => crate::program::ln(x),
            Func::Log10 => crate::program::log10(x),
            Func::Sin => crate::fmath::sin(x),
            Func::Cos => crate::fmath::cos(x),
            Func::Tan => crate::fmath::tan(x),
            Func::Sec => 1.0 / crate::fmath::cos(x),
            Func::Csc => 1.0 / crate::fmath::sin(x),
            Func::Cot => 1.0 / crate::fmath::tan(x),
            Func::Asin => crate::fmath::asin(x),
            Func::Acos => crate::fmath::acos(x),
            Func::Atan => crate::fmath::atan(x),
            Func::Asec => crate::fmath::acos(1.0 / x),
            Func::Acsc => crate::fmath::asin(1.0 / x),
            Func::Acot => crate::fmath::atan(1.0 / x),
            Func::Sinh => crate::fmath::sinh(x),
            Func::Cosh => crate::fmath::cosh(x),
            Func::Tanh => crate::fmath::tanh(x),
            Func::Sech => 1.0 / crate::fmath::cosh(x),
            Func::Csch => 1.0 / crate::fmath::sinh(x),
            Func::Coth => 1.0 / crate::fmath::tanh(x),
            Func::Asinh => crate::fmath::asinh(x),
            Func::Acosh => crate::fmath::acosh(x),
            Func::Atanh => crate::fmath::atanh(x),
            Func::Acoth => crate::fmath::atanh(1.0 / x),
            Func::Acsch => crate::fmath::asinh(1.0 / x),
            Func::Asech => crate::fmath::acosh(1.0 / x),
            Func::Erf => crate::program::special::erf(x),
            Func::Factorial => crate::program::special::factorial(x),
            Func::Arg => crate::program::special::arg(x),
            Func::Re => crate::program::special::re(x),
            Func::Im => crate::program::special::im(x),
            Func::Atan2 => crate::program::special::atan2(x, args[1]),
            Func::NPr => crate::program::special::npr(x, args[1]),
            Func::NCr => crate::program::special::ncr(x, args[1]),
            Func::NthRoot => crate::program::special::nthroot(x, args[1]),
        }
    }
}

impl<L: Copy + PartialEq + std::fmt::Debug> Expr<L> {
    /// The same binary operator over new operands, in an arena of any
    /// leaves.
    pub(crate) fn with_operands<M>(&self, a: ExprId, b: ExprId) -> Expr<M> {
        match self {
            Expr::Add(..) => Expr::Add(a, b),
            Expr::Sub(..) => Expr::Sub(a, b),
            Expr::Mul(..) => Expr::Mul(a, b),
            Expr::Div(..) => Expr::Div(a, b),
            Expr::Pow(..) => Expr::Pow(a, b),
            _ => unreachable!("not a binary operator: {self:?}"),
        }
    }
}

/// Parsed expressions whose leaves are `L`s.
#[derive(Debug, Clone)]
pub(crate) struct Arena<L> {
    pub nodes: Vec<Expr<L>>,
}

impl<L> Default for Arena<L> {
    fn default() -> Self {
        Arena { nodes: Vec::new() }
    }
}

impl<L: Copy + PartialEq + std::fmt::Debug> Arena<L> {
    pub(crate) fn push(&mut self, e: Expr<L>) -> ExprId {
        // Fold constants as they are built.
        let folded = match &e {
            Expr::Add(a, b) => self.fold2(*a, *b, |x, y| x + y),
            Expr::Sub(a, b) => self.fold2(*a, *b, |x, y| x - y),
            Expr::Mul(a, b) => self.fold2(*a, *b, |x, y| x * y),
            Expr::Div(a, b) => self.fold2(*a, *b, |x, y| x / y),
            Expr::Pow(a, b) => self.fold2(*a, *b, crate::program::math_pow),
            Expr::Neg(a) => match self.nodes[a.index()] {
                Expr::Num(x) => Some(Expr::Num(-x)),
                _ => None,
            },
            Expr::Call(f, args) => args
                .iter()
                .map(|&a| match self.nodes[a.index()] {
                    Expr::Num(x) => Some(x),
                    _ => None,
                })
                .collect::<Option<Vec<f64>>>()
                .map(|xs| Expr::Num(f.eval(&xs))),
            _ => None,
        };
        self.nodes.push(folded.unwrap_or(e));
        ExprId::from_index(self.nodes.len() - 1)
    }

    fn fold2(&self, a: ExprId, b: ExprId, f: impl Fn(f64, f64) -> f64) -> Option<Expr<L>> {
        match (&self.nodes[a.index()], &self.nodes[b.index()]) {
            (Expr::Num(x), Expr::Num(y)) => Some(Expr::Num(f(*x, *y))),
            _ => None,
        }
    }

    pub(crate) fn get(&self, id: ExprId) -> &Expr<L> {
        &self.nodes[id.index()]
    }

    /// Whether the expression has no free symbols, so it can be lowered to
    /// numeric operators at build time.
    pub(crate) fn is_numeric(&self, id: ExprId) -> bool {
        match self.get(id) {
            Expr::Num(_) | Expr::Cell(_) => true,
            // `e` is Euler's number where math is numeric, as the current
            // core's `evaluate_to_constant` reads it (ADR 0083).
            Expr::Sym(s) => named_constant(s).is_some(),
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => self.is_numeric(*a) && self.is_numeric(*b),
            Expr::Neg(a) => self.is_numeric(*a),
            Expr::Call(_, args) => args.iter().all(|&a| self.is_numeric(a)),
            Expr::Operator(_) | Expr::Shape(_) | Expr::Written(_) => false,
        }
    }

    /// Whether the expression is a number once `i` is read as the
    /// imaginary unit: it names `i`, and no other free symbol.
    pub(crate) fn is_complex(&self, id: ExprId) -> bool {
        let mut names = Vec::new();
        self.symbols(id, &mut names);
        names.retain(|s| named_constant(s).is_none());
        names == ["i"]
    }

    /// The free symbols, in first-appearance order.
    pub(crate) fn symbols(&self, id: ExprId, out: &mut Vec<String>) {
        match self.get(id) {
            Expr::Sym(s) => {
                if !out.contains(s) {
                    out.push(s.clone());
                }
            }
            Expr::Num(_) | Expr::Cell(_) => {}
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => {
                self.symbols(*a, out);
                self.symbols(*b, out);
            }
            Expr::Neg(a) => self.symbols(*a, out),
            Expr::Call(_, args)
            | Expr::Operator(args)
            | Expr::Shape(args)
            | Expr::Written(args) => args.iter().for_each(|&a| self.symbols(a, out)),
        }
    }

    /// How many nodes expression `id` has, and in `uses` how many of them
    /// are each of the symbols `of`.
    pub(crate) fn size(&self, id: ExprId, of: &[String], uses: &mut [usize]) -> usize {
        1 + match self.get(id) {
            Expr::Sym(s) => {
                if let Some(j) = of.iter().position(|v| v == s) {
                    uses[j] += 1;
                }
                0
            }
            Expr::Num(_) | Expr::Cell(_) => 0,
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => self.size(*a, of, uses) + self.size(*b, of, uses),
            Expr::Neg(a) => self.size(*a, of, uses),
            Expr::Call(_, args)
            | Expr::Operator(args)
            | Expr::Shape(args)
            | Expr::Written(args) => args.iter().map(|&a| self.size(a, of, uses)).sum(),
        }
    }

    /// How deep expression `id` is, each symbol of `of` standing for an
    /// expression as deep as the number at its place in `put`.
    pub(crate) fn depth_with(&self, id: ExprId, of: &[String], put: &[usize]) -> usize {
        let deepest = |ids: &mut dyn Iterator<Item = ExprId>| {
            ids.map(|a| self.depth_with(a, of, put)).max().unwrap_or(0)
        };
        match self.get(id) {
            Expr::Sym(s) => match of.iter().position(|v| v == s) {
                Some(j) => put[j],
                None => 1,
            },
            Expr::Num(_) | Expr::Cell(_) => 1,
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => 1 + deepest(&mut [*a, *b].into_iter()),
            Expr::Neg(a) => 1 + self.depth_with(*a, of, put),
            Expr::Call(_, args)
            | Expr::Operator(args)
            | Expr::Shape(args)
            | Expr::Written(args) => 1 + deepest(&mut args.iter().copied()),
        }
    }

    /// Whether expression `id` is linear in the symbols `of`, its
    /// coefficients numbers, so that it put in for them is linear too.
    pub(crate) fn is_linear(&self, id: ExprId, of: &[String]) -> bool {
        let number = |id: ExprId| {
            let mut syms = Vec::new();
            self.symbols(id, &mut syms);
            syms.is_empty()
        };
        match self.get(id) {
            Expr::Num(_) | Expr::Cell(_) | Expr::Sym(_) => true,
            Expr::Add(a, b) | Expr::Sub(a, b) => self.is_linear(*a, of) && self.is_linear(*b, of),
            Expr::Mul(a, b) => {
                number(*a) && self.is_linear(*b, of) || number(*b) && self.is_linear(*a, of)
            }
            Expr::Div(a, b) => number(*b) && self.is_linear(*a, of),
            Expr::Neg(a) => self.is_linear(*a, of),
            _ => {
                let mut uses = vec![0; of.len()];
                self.size(id, of, &mut uses);
                uses.iter().all(|&n| n == 0)
            }
        }
    }

    /// Whether expression `id` reads no cell: math text with no reference.
    pub(crate) fn no_cells(&self, id: ExprId) -> bool {
        !self.any_cell(id, &|_| true)
    }

    /// Whether a cell leaf of expression `id` is one `which` holds of.
    pub(crate) fn any_cell(&self, id: ExprId, which: &dyn Fn(ExprId) -> bool) -> bool {
        match self.get(id) {
            Expr::Cell(_) => which(id),
            Expr::Num(_) | Expr::Sym(_) => false,
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => self.any_cell(*a, which) || self.any_cell(*b, which),
            Expr::Neg(a) => self.any_cell(*a, which),
            Expr::Call(_, args)
            | Expr::Operator(args)
            | Expr::Shape(args)
            | Expr::Written(args) => args.iter().any(|&a| self.any_cell(a, which)),
        }
    }

    /// Whether `id` names a variable (`x + 1`), nothing missing (`x + ＿`)
    /// and nothing only the engine reads: it is then no number.
    pub(crate) fn names_a_variable(&self, id: ExprId) -> bool {
        let (mut stack, mut named) = (vec![id], false);
        while let Some(id) = stack.pop() {
            match self.get(id) {
                // Of `i`, whose powers may come to a number.
                Expr::Sym(name) if matches!(name.as_str(), "＿" | "i") => return false,
                Expr::Sym(name) => named |= named_constant(name).is_none(),
                Expr::Num(_) => {}
                Expr::Add(a, b)
                | Expr::Sub(a, b)
                | Expr::Mul(a, b)
                | Expr::Div(a, b)
                | Expr::Pow(a, b) => stack.extend([*a, *b]),
                Expr::Neg(a) => stack.push(*a),
                Expr::Call(_, args) => stack.extend(args),
                _ => return false,
            }
        }
        named
    }

    /// Distinct cell leaves, in first-appearance order.
    pub(crate) fn cell_leaves(&self, id: ExprId, out: &mut Vec<L>) {
        match self.get(id) {
            Expr::Cell(c) => {
                if !out.contains(c) {
                    out.push(*c);
                }
            }
            Expr::Num(_) | Expr::Sym(_) => {}
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => {
                self.cell_leaves(*a, out);
                self.cell_leaves(*b, out);
            }
            Expr::Neg(a) => self.cell_leaves(*a, out),
            Expr::Call(_, args)
            | Expr::Operator(args)
            | Expr::Shape(args)
            | Expr::Written(args) => args.iter().for_each(|&a| self.cell_leaves(a, out)),
        }
    }

    /// Whether the expression holds a value with entries anywhere (ADR
    /// 0041, decision 8), which makes it symbolic.
    pub(crate) fn has_shape(&self, id: ExprId) -> bool {
        // A loop, not a recursion: a math of many terms is a deep tree.
        let mut todo = vec![id];
        while let Some(id) = todo.pop() {
            match self.get(id) {
                Expr::Num(_) | Expr::Sym(_) | Expr::Cell(_) => {}
                Expr::Add(a, b)
                | Expr::Sub(a, b)
                | Expr::Mul(a, b)
                | Expr::Div(a, b)
                | Expr::Pow(a, b) => todo.extend([*a, *b]),
                Expr::Neg(a) => todo.push(*a),
                Expr::Shape(_) | Expr::Written(_) => return true,
                Expr::Call(_, args) | Expr::Operator(args) => todo.extend(args),
            }
        }
        false
    }

    /// Whether the expression calls a function only numeric math may call
    /// ([`Func::numeric_only`]) and the engine does not read: `clamp`. A
    /// symbolic math keeps `round`, `floor`, `min` and `max` as written, for
    /// the engine to read, as the current core does (`<function>round(x,
    /// 2)</function>`, CORE-REQUESTS row 195).
    pub(crate) fn has_call(&self, id: ExprId) -> bool {
        self.calls(id, &|f| f.numeric_only() && !f.engine_reads())
    }

    /// Whether the expression calls a function the symbolic engine does
    /// not read ([`Func::engine_reads`]) anywhere.
    pub(crate) fn calls_outside_engine(&self, id: ExprId) -> bool {
        self.calls(id, &|f| !f.engine_reads())
    }

    /// Whether the expression calls a function `which` holds of anywhere.
    fn calls(&self, id: ExprId, which: &dyn Fn(Func) -> bool) -> bool {
        match self.get(id) {
            Expr::Num(_) | Expr::Sym(_) | Expr::Cell(_) => false,
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => self.calls(*a, which) || self.calls(*b, which),
            Expr::Neg(a) => self.calls(*a, which),
            Expr::Call(f, args) => which(*f) || args.iter().any(|&a| self.calls(a, which)),
            Expr::Operator(args) | Expr::Shape(args) | Expr::Written(args) => {
                args.iter().any(|&a| self.calls(a, which))
            }
        }
    }
}

/// The value of a symbol numeric math reads as a constant (ADR 0083), as
/// the current core's `evaluate_to_constant` does: `e`, and infinity. A
/// symbolic math keeps it as the symbol it is (`pi` is a number token
/// already).
///
/// It also reads the names the engine evaluates a closed expression with
/// (math-expressions' `mathjs_constant`, the scope the JavaScript library
/// evaluated in): `LN2`, `SQRT2` and the like, but `E`.
pub(crate) fn named_constant(name: &str) -> Option<f64> {
    match name {
        "e" => Some(std::f64::consts::E),
        "\u{3c0}" => Some(std::f64::consts::PI),
        "infinity" | "Infinity" => Some(f64::INFINITY),
        // The engine's parser splits `PI` into `P·I`, so text never names
        // that one. `E` is a letter (math.scientific-notation, #4833).
        "PI" | "E" => None,
        _ => math_expressions::expr::sym::mathjs_constant(name).filter(|v| !v.is_nan()),
    }
}

/// Whether `name`, written where a number is taken (a point or a slope of a
/// function, function.points-not-numbers), is a letter that stands for none:
/// a capital such as `E`, which the engine evaluates as a constant, is one.
pub(crate) fn is_a_letter(name: &str) -> bool {
    let mut letters = name.chars();
    let capital =
        matches!((letters.next(), letters.next()), (Some(c), None) if c.is_ascii_uppercase());
    capital || named_constant(name).is_none()
}

/// Whether math text names one of the engine's functions (`sin(`, not
/// [`Func::numeric_only`]) or a named constant (`e`): numeric only since
/// ADR 0083. A condition reads such text as the engine does, as it did
/// before, so that `log10(10^3) = 3` compares as written, whatever the
/// compile folded it to.
pub(crate) fn names_engine_math(toks: &[Token]) -> bool {
    toks.iter().enumerate().any(|(i, t)| match t {
        Token::Ident(name) => {
            named_constant(name).is_some()
                || (Func::named(name).is_some_and(|f| !f.numeric_only())
                    && toks.get(i + 1) == Some(&Token::LParen))
        }
        _ => false,
    })
}

/// A token of math text. References (`$a`) arrive already resolved to a
/// reference plan id.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Token {
    Num(f64),
    Ident(String),
    Cell(RefId),
    Op(char),
    /// The `!` after a value (`5!`, `$n! = 2`), the engine's to read. The
    /// one before a condition, or of a `!=`, is an `Op`.
    Factorial,
    LParen,
    RParen,
    Comma,
    Eq,
    /// `[`, `{` or `⟨`: opens a value with entries.
    Open(char),
    /// `]`, `}` or `⟩`: closes one.
    Close(char),
    /// Text the tokenizer does not read (`\frac`, `x_(1)`), with why: a
    /// `<math>`'s text may still be the engine's to read (ADR 0083);
    /// anywhere else it is an error.
    Opaque(String),
    /// A piece of LaTeX the engine reads, as written, in an entry of a
    /// `<math>`'s tuple ([`latex_tuple`]).
    Latex(String),
}

impl Token {
    /// Whether it opens a bracket pair: `(`, `[`, `{`, `⟨`.
    pub(crate) fn opens(&self) -> bool {
        matches!(self, Token::LParen | Token::Open(_))
    }

    /// Whether it closes one: `)`, `]`, `}`, `⟩`. An interval's brackets
    /// need not match (`[1, 2)`).
    pub(crate) fn closes(&self) -> bool {
        matches!(self, Token::RParen | Token::Close(_))
    }

    /// Whether a value ends with it, so that a `!` next is a factorial.
    fn ends_value(&self) -> bool {
        match self {
            Token::Num(_) | Token::Cell(_) | Token::Factorial => true,
            Token::Ident(w) => !["and", "or", "xor", "not"]
                .iter()
                .any(|k| w.eq_ignore_ascii_case(k)),
            t => t.closes(),
        }
    }
}

/// The value of math text that is one number as the engine reads it: an
/// optional sign and a decimal literal, and nothing else. Not Rust's `f64`
/// parsing, which also reads `1e-3`, `1E-3`, `inf` and `NaN`: math text
/// that is not a number here is read as math. DoenetML reads no scientific
/// notation (`parseScientificNotation` is off by default), so `1e-3` is
/// `1·e − 3` and `1E-3` is `1·E − 3`, `E` being Euler's number too
/// ([`named_constant`]).
///
/// Infinity alone, with an optional sign, is infinite (`Infinity`,
/// `-infinity`, `∞`), as the engine reads it. No other named constant is
/// a literal: a literal is read before what the text is for is known, and
/// `e` may be a letter (a letter sequence's `to="e"`).
pub(crate) fn number_as_math(text: &str) -> Option<f64> {
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    if matches!(unsigned, "infinity" | "Infinity" | "\u{221e}") {
        let inf = f64::INFINITY;
        return Some(if text.starts_with('-') { -inf } else { inf });
    }
    let chars: Vec<char> = text.chars().collect();
    let mut i = usize::from(matches!(chars.first(), Some('+' | '-')));
    let mantissa = i;
    while chars.get(i).is_some_and(char::is_ascii_digit) {
        i += 1;
    }
    let whole = i > mantissa;
    if chars.get(i) == Some(&'.') {
        i += 1;
        let fraction = i;
        while chars.get(i).is_some_and(char::is_ascii_digit) {
            i += 1;
        }
        if !whole && i == fraction {
            return None;
        }
    } else if !whole {
        return None;
    }
    (i == chars.len()).then(|| text.parse().ok()).flatten()
}

/// Tokenize one run of text. Identifiers are maximal letter runs (`pi` is a
/// constant, `x`, `ab` are symbols); numbers are decimal literals.
pub(crate) fn tokenize(text: &str, out: &mut Vec<Token>) -> Result<(), String> {
    tokenize_with(text, out, false)
}

/// [`tokenize`], with `scientific` reading a number in scientific
/// notation (`1E3`, `2.5e-4`) as one literal, as
/// `parseScientificNotation` asks (ADR 0104).
pub(crate) fn tokenize_with(
    text: &str,
    out: &mut Vec<Token>,
    scientific: bool,
) -> Result<(), String> {
    if let Some(word) = crate::sym::engine::reserved_leaf(text) {
        return Err(crate::sym::engine::reserved_leaf_reason(word));
    }
    // The minus sign `−` (U+2212), as a word processor writes it, is `-`,
    // as the current core's parser reads it.
    let chars: Vec<char> = text
        .chars()
        .map(|c| if c == '\u{2212}' { '-' } else { c })
        .collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit()
            || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
        {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            if scientific && matches!(chars.get(i), Some('e' | 'E')) {
                let sign = usize::from(matches!(chars.get(i + 1), Some('+' | '-')));
                let mut end = i + 1 + sign;
                let digits = end;
                while chars.get(end).is_some_and(char::is_ascii_digit) {
                    end += 1;
                }
                // Not where a letter follows, as the engine reads it:
                // `2E3x` is `2 E3x`.
                if end > digits && !chars.get(end).is_some_and(|c| c.is_alphabetic()) {
                    i = end;
                }
            }
            let s: String = chars[start..i].iter().collect();
            out.push(Token::Num(
                s.parse().map_err(|_| format!("bad number '{s}'"))?,
            ));
        } else if c.is_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_alphanumeric() {
                i += 1;
            }
            // A subscript of letters and digits is part of the name
            // (`x_1`, a function's default variable, ADR 0081), which the
            // engine reads as the subscripted symbol.
            if chars.get(i) == Some(&'_') && chars.get(i + 1).is_some_and(|c| c.is_alphanumeric()) {
                i += 1;
                while i < chars.len() && chars[i].is_alphanumeric() {
                    i += 1;
                }
            }
            let s: String = chars[start..i].iter().collect();
            out.push(match s.as_str() {
                "pi" => Token::Num(std::f64::consts::PI),
                _ => Token::Ident(s),
            });
        } else if chars[i..].starts_with(&['.'; 3]) {
            // The entries left out (`1, ..., $n`): a symbol of no value
            // here, the engine's to read by its spelling.
            out.push(Token::Ident("...".into()));
            i += 3;
        } else if let Some(op) = match c {
            '≤' => Some('<'),
            '≥' => Some('>'),
            '≠' => Some('!'),
            _ => None,
        } {
            // As `<=`, `>=` and `!=`, which only conditions use.
            out.extend([Token::Op(op), Token::Eq]);
            i += 1;
        } else {
            out.push(match c {
                '!' if chars.get(i + 1) != Some(&'=')
                    && out.last().is_some_and(Token::ends_value) =>
                {
                    Token::Factorial
                }
                '+' | '-' | '*' | '/' | '^' => Token::Op(c),
                '·' | '×' => Token::Op('*'),
                '∧' => Token::Op('&'),
                '∨' => Token::Op('|'),
                '¬' => Token::Op('!'),
                // The percent unit after what it follows (`40%`, `$n%`,
                // `<number>50</number>%`) and the dollar before (`$5`: a
                // reference is read before the text is), the engine's to
                // read, as text notation's units are (math.notation).
                '%' | '$' => Token::Op(c),
                // A prime after what it follows (`$f'`, `$(q)'`), the
                // engine's to read, as it reads one in text with no
                // reference (#4790).
                '\'' => Token::Op(c),
                // A subscript of what is before it (`x_$k`), the engine's
                // to read too.
                '_' => Token::Op(c),
                // Only conditions use these; the math parser rejects them.
                '<' | '>' | '!' | '&' | '|' => Token::Op(c),
                '(' => Token::LParen,
                ')' => Token::RParen,
                ',' => Token::Comma,
                '=' => Token::Eq,
                '[' | '{' | '⟨' => Token::Open(c),
                '\u{221e}' => Token::Ident("infinity".into()),
                // Set relations, read only by conditions (ANSWERS-1.6).
                '∈' => Token::Ident("elementof".into()),
                '∉' => Token::Ident("notelementof".into()),
                '∋' => Token::Ident("containselement".into()),
                '∌' => Token::Ident("notcontainselement".into()),
                '⊂' | '⊆' => Token::Ident("subset".into()),
                '⊄' | '⊈' => Token::Ident("notsubset".into()),
                '⊃' | '⊇' => Token::Ident("superset".into()),
                '⊅' | '⊉' => Token::Ident("notsuperset".into()),
                ']' | '}' | '⟩' => Token::Close(c),
                other => return Err(format!("unexpected '{other}'")),
            });
            i += 1;
        }
    }
    Ok(())
}

/// Rewrites the bars around a value in a condition as its absolute value
/// (`|$n - 5| > 1` as `abs($n - 5) > 1`). A bar where a value may start
/// opens one; one after a value closes the last opened, or, with none
/// open, is an `or`, as `||` is. Bars that don't pair are left.
pub(crate) fn absolute_bars(toks: &mut Vec<Token>) {
    let bar = Token::Op('|');
    if !toks.contains(&bar) {
        return;
    }
    let mut out: Vec<Token> = Vec::with_capacity(toks.len() + 4);
    // The bars open within each bracket around here.
    let mut open = vec![0usize];
    let mut after_or = false;
    for tok in toks.iter() {
        let level = open.last_mut().expect("the text itself is one");
        if *tok == bar {
            if out.last().is_some_and(Token::ends_value) {
                if *level > 0 {
                    *level -= 1;
                    out.push(Token::RParen);
                } else {
                    after_or = true;
                    out.push(bar.clone());
                }
            } else if std::mem::take(&mut after_or) {
                out.push(bar.clone());
            } else {
                *level += 1;
                out.extend([Token::Ident("abs".into()), Token::LParen]);
            }
            continue;
        }
        after_or = false;
        if tok.opens() {
            open.push(0);
        } else if tok.closes() && open.pop() != Some(0) || open.is_empty() {
            return;
        }
        out.push(tok.clone());
    }
    if open == [0] {
        *toks = out;
    }
}

/// Math tokens spelled as text the engine parses: a cell leaf by its leaf
/// name, `pi` by name, a call's parenthesis glued to its name and an
/// operator's characters to each other.
pub(crate) fn spelled(toks: &[Token]) -> String {
    let mut text = String::new();
    spell_into(toks, &mut text, |t| match t {
        Token::Cell(r) => Some(r.get()),
        _ => None,
    });
    text
}

/// [`spelled`] into `text`, but a token `leaf` numbers (a reference, or
/// whatever else the caller stands in for) spelled as the leaf of that
/// number, `cellN<k>`.
pub(crate) fn spell_into(
    toks: &[Token],
    text: &mut String,
    mut leaf: impl FnMut(&Token) -> Option<u32>,
) {
    use std::fmt::Write;
    for (k, tok) in toks.iter().enumerate() {
        let before = k.checked_sub(1).map(|j| &toks[j]);
        // A call's parenthesis, an operator of two characters (`**`,
        // `<=`) and a prime after what it follows (`f'`) stay glued.
        let glued = matches!(
            (before, tok),
            (Some(Token::Ident(_)), Token::LParen)
                | (Some(Token::Op(_)), Token::Op(_))
                | (Some(_), Token::Op('\'') | Token::Factorial)
        );
        if k > 0 && !glued {
            text.push(' ');
        }
        if let Some(n) = leaf(tok) {
            let _ = write!(text, "cellN{n}");
            continue;
        }
        match tok {
            Token::Num(v) if *v == std::f64::consts::PI => text.push_str("pi"),
            Token::Num(v) if *v == std::f64::consts::E => text.push('e'),
            Token::Num(v) => {
                let _ = write!(text, "{v}");
            }
            Token::Ident(name) => text.push_str(name),
            Token::Cell(r) => text.push_str(&crate::sym::engine::leaf_name(r.get(), false)),
            Token::Op(c) => text.push(*c),
            Token::Factorial => text.push('!'),
            Token::LParen => text.push('('),
            Token::RParen => text.push(')'),
            Token::Comma => text.push(','),
            Token::Eq => text.push('='),
            Token::Open(c) | Token::Close(c) => text.push(*c),
            // Only a `<math>`'s own text holds one (ADR 0083), which is
            // never spelled from its tokens.
            Token::Opaque(_) => text.push('\u{ff3f}'),
            Token::Latex(piece) => text.push_str(piece),
        }
    }
}

/// Why math text longer than the core walks is refused: a sum, a product
/// or a juxtaposition of more than `limit` terms at one level (ADR 0115).
/// An author's error no other reading of the text recovers from.
pub(crate) fn too_deep(limit: usize) -> String {
    format!(
        "it chains more than {limit} terms (of one sum or product) or nests them \
         deeper than math is read; split it into smaller maths"
    )
}

/// Whether `reason` refuses text for its depth: [`too_deep`]'s, or the
/// engine's for nesting past its limit (ADR 0115).
pub(crate) fn is_too_deep(reason: &str) -> bool {
    reason == too_deep(crate::limits::MAX_MATH_DEPTH) || reason.contains("too deeply nested")
}

/// Whether math text has an operator written with nothing on one side
/// (`8/`, `2+`, `/2`, `2+ = 3`, `x^`): likely a typo, which the author is
/// warned of (#3509, DIAGNOSTICS-2.2). An empty pair of brackets (`2+()`,
/// `(,]`) is a blank written on purpose and is not one; nor is a sign
/// (`-x`, `2*-3`), a factorial (`5!`), an ion's charge (`Na^+`,
/// `Ca^(2+)`) or a leading superscript (`^14C`). Text the tokenizer does
/// not read is the engine's, and is not looked at.
pub(crate) fn dangling_operator(toks: &[Token]) -> bool {
    if toks.iter().any(|t| matches!(t, Token::Opaque(_))) {
        return false;
    }
    // An operator of one or more characters: a run of `Op`s and `=`s
    // (`**`, `<=`, `!=`, `==`).
    let is_op = |t: &Token| {
        matches!(
            t,
            Token::Op('+' | '-' | '*' | '/' | '^' | '<' | '>' | '!') | Token::Eq
        )
    };
    let mut i = 0;
    while i < toks.len() {
        if !is_op(&toks[i]) {
            i += 1;
            continue;
        }
        if i > 0
            && let Some(n) = charge_tokens(&toks[i..])
        {
            i += n;
            continue;
        }
        let start = i;
        while i < toks.len() && is_op(&toks[i]) {
            i += 1;
        }
        let run = &toks[start..i];
        let before = start.checked_sub(1).map(|j| &toks[j]);
        let after = toks.get(i);
        // Nothing to its left: the start, an opening bracket or a comma.
        let nothing_before = before.is_none_or(|t| t.opens() || *t == Token::Comma);
        // Nothing to its right: the end, a closing bracket or a comma.
        let nothing_after = after.is_none_or(|t| t.closes() || *t == Token::Comma);
        let [first, ..] = run else {
            continue;
        };
        let last = &run[run.len() - 1];
        // A sign may start a term; a lone `!` (a not) is
        // not looked at.
        let prefix = matches!(first, Token::Op('+' | '-'));
        if run == [Token::Op('!')] {
            continue;
        }
        if nothing_after {
            return true;
        }
        // A leading superscript (`^14C`, `2 + ^14C`) starts a term.
        let run = match run {
            [Token::Op('^')] if nothing_before => continue,
            [rest @ .., Token::Op('+' | '-'), Token::Op('^')] => &run[..rest.len() + 1],
            _ => run,
        };
        if nothing_before && !(prefix && run.len() == 1) {
            return true;
        }
        // Inside a run, a sign may follow an operator (`2*-3`, `x=-1`);
        // anything else after an operator has nothing on its left.
        if run.len() > 1 {
            let joined: String = run
                .iter()
                .map(|t| match t {
                    Token::Op(c) => *c,
                    _ => '=',
                })
                .collect();
            let operator = |s: &str| {
                matches!(
                    s,
                    "+" | "-"
                        | "*"
                        | "/"
                        | "^"
                        | "**"
                        | "<"
                        | ">"
                        | "="
                        | "<="
                        | ">="
                        | "=="
                        | "!="
                )
            };
            // The run is an operator, then at most one sign.
            let ok = operator(&joined)
                || (matches!(last, Token::Op('+' | '-')) && operator(&joined[..joined.len() - 1]));
            if !ok {
                return true;
            }
        }
    }
    false
}

/// How many of the first of `toks` are an ion's charge written as a
/// superscript, when they start with one: one sign with nothing after it
/// (`^+`), or, in parentheses, signs or a number and a sign (`^(++)`,
/// `^(2-)`).
fn charge_tokens(toks: &[Token]) -> Option<usize> {
    let sign = |t: &Token| matches!(t, Token::Op('+' | '-'));
    match toks {
        [Token::Op('^'), s, rest @ ..] if sign(s) => rest
            .first()
            .is_none_or(|t| t.closes() || *t == Token::Comma)
            .then_some(2),
        [Token::Op('^'), Token::LParen, rest @ ..] => {
            // Only as far as a charge could reach: a chain of `^(` would
            // read the rest of the text from each.
            let end = rest
                .iter()
                .position(|t| !sign(t) && !matches!(t, Token::Num(_)))?;
            if rest[end] != Token::RParen {
                return None;
            }
            let charge = match &rest[..end] {
                [Token::Num(_), s] => sign(s),
                signs => !signs.is_empty() && signs.iter().all(sign),
            };
            charge.then_some(end + 3)
        }
        _ => None,
    }
}

/// The code of the warning at math text with a [`dangling_operator`].
pub(crate) const MISSING_OPERAND: &str = "cells-missing-operand";

/// The code of the warning at a `<number>` whose content is a `<math>`
/// holding a blank ([`holds_blank`]).
pub(crate) const NUMBER_OF_BLANK: &str = "cells-number-of-blank";

/// The warning at math text `text` with a [`dangling_operator`], quoting
/// it as written (DIAGNOSTICS-2.3).
pub(crate) fn missing_operand(text: &str) -> String {
    format!(
        "'{}' has an operator with nothing on one side, so it holds a blank there; write what is missing, or `()` for a blank on purpose",
        text.trim()
    )
}

/// Whether math text holds a blank: a dangling operator
/// ([`dangling_operator`]) or an empty pair of brackets (`()`, the empty
/// entry of `(,]`). A `<number>` can't hold one (#3509).
pub(crate) fn holds_blank(toks: &[Token]) -> bool {
    dangling_operator(toks)
        || toks.windows(2).any(|w| {
            (w[0].opens() || w[0] == Token::Comma) && (w[1].closes() || w[1] == Token::Comma)
        })
}

/// Split tokens at every `sep` that sits outside brackets.
pub(crate) fn split_top(toks: &[Token], sep: &Token) -> Vec<Vec<Token>> {
    let mut out = vec![Vec::new()];
    let mut depth = 0i32;
    for t in toks {
        if t.opens() {
            depth += 1;
        } else if t.closes() {
            depth -= 1;
        }
        if depth == 0 && t == sep {
            out.push(Vec::new());
        } else {
            out.last_mut().unwrap().push(t.clone());
        }
    }
    out
}

/// The tokens of LaTeX `pieces` (text, or None for a reference) that are
/// one tuple, `(a, \frac{1}{2})`, its parentheses and the commas between
/// its entries tokens, and an entry the tokenizer does not read its text
/// ([`Token::Latex`]): so each entry is read, and takes a change, on its
/// own (INTERACTION-1.3). None for anything else.
pub(crate) fn latex_tuple(pieces: &[Option<&str>]) -> Option<Vec<Token>> {
    /// The tokens of an entry: its text's, where the tokenizer reads all
    /// of it and no LaTeX group is in it, else the text as written.
    fn read(entry: Vec<Option<String>>, out: &mut Vec<Token>) {
        let mut toks = Vec::new();
        let plain = entry.iter().all(|piece| match piece {
            None => {
                toks.push(Token::Cell(RefId::NONE));
                true
            }
            Some(text) => {
                !text.contains(['{', '}', '\\', '_']) && tokenize(text, &mut toks).is_ok()
            }
        });
        if plain {
            out.extend(toks);
            return;
        }
        out.extend(entry.into_iter().filter_map(|piece| match piece {
            None => Some(Token::Cell(RefId::NONE)),
            Some(text) => {
                let text = text.trim();
                (!text.is_empty()).then(|| Token::Latex(text.to_string()))
            }
        }));
    }
    let mut out = Vec::new();
    let mut entry: Vec<Option<String>> = Vec::new();
    // How many brackets, and how many groups, are open.
    let (mut brackets, mut groups) = (0u32, 0u32);
    let mut closed = false;
    for piece in pieces {
        let Some(text) = piece else {
            if brackets == 0 {
                return None;
            }
            entry.push(None);
            continue;
        };
        let mut own = String::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if closed && !c.is_whitespace() {
                return None;
            }
            let top = groups == 0 && brackets == 1;
            match c {
                // A command, or a bracket or a brace it writes.
                '\\' => {
                    let rest = chars.as_str();
                    let side = (rest.strip_prefix("left"))
                        .filter(|r| brackets == 0 && r.trim_start().starts_with('('))
                        .or_else(|| {
                            (rest.strip_prefix("right"))
                                .filter(|r| top && r.trim_start().starts_with(')'))
                        });
                    match side {
                        Some(after) => chars = after.chars(),
                        None if brackets == 0 => return None,
                        None => {
                            own.push(c);
                            own.extend(chars.next());
                        }
                    }
                }
                '(' if brackets == 0 => {
                    brackets = 1;
                    out.push(Token::LParen);
                }
                ')' if top => {
                    brackets = 0;
                    closed = true;
                    entry.push(Some(std::mem::take(&mut own)));
                    read(std::mem::take(&mut entry), &mut out);
                    out.push(Token::RParen);
                }
                ',' if top => {
                    entry.push(Some(std::mem::take(&mut own)));
                    read(std::mem::take(&mut entry), &mut out);
                    out.push(Token::Comma);
                }
                _ if brackets == 0 && !c.is_whitespace() => return None,
                _ => {
                    match c {
                        '(' | '[' => brackets += 1,
                        ')' | ']' => brackets = brackets.checked_sub(1).filter(|&b| b > 0)?,
                        '{' => groups += 1,
                        '}' => groups = groups.checked_sub(1)?,
                        _ => {}
                    }
                    own.push(c);
                }
            }
        }
        if !own.trim().is_empty() {
            entry.push(Some(own));
        }
    }
    (closed && out.contains(&Token::Comma)).then_some(out)
}

/// Whether `toks` name anything.
pub(crate) fn names_anything(toks: &[Token]) -> bool {
    toks.iter().any(|t| matches!(t, Token::Cell(_)))
}

/// The entries of a parenthesized tuple, `(a, b, ...)`, when the whole
/// token run is one: the one reading of math text as a tuple.
pub(crate) fn tuple_entries(toks: &[Token]) -> Option<Vec<Vec<Token>>> {
    unwrap_parens(toks).map(|inner| split_top(inner, &Token::Comma))
}

/// The brackets a whole token run is written in and its parts between
/// their commas, `($l, x)`, `⟨$l, x⟩`, `{$l, x}` or `[$l, x]`: None for
/// anything else, an interval's mixed brackets among it.
pub(crate) fn bracket_parts(toks: &[Token]) -> Option<(Brackets, Vec<Vec<Token>>)> {
    let brackets = match (toks.first()?, toks.last()?) {
        (Token::LParen, Token::RParen) => Brackets::Round,
        (Token::Open('['), Token::Close(']')) => Brackets::Square,
        (Token::Open('{'), Token::Close('}')) => Brackets::Braces,
        (Token::Open('⟨'), Token::Close('⟩')) => Brackets::Angle,
        _ => return None,
    };
    let mut depth = 0i32;
    for (i, t) in toks.iter().enumerate() {
        if t.opens() {
            depth += 1;
        } else if t.closes() {
            depth -= 1;
        }
        if depth == 0 && i + 1 != toks.len() {
            return None;
        }
    }
    let inner = toks.get(1..toks.len() - 1)?;
    Some((brackets, split_top(inner, &Token::Comma)))
}

/// The entries of a tuple or of a vector in angle brackets, `(a, b)` or
/// `⟨a, b⟩`, when the whole token run is one.
pub(crate) fn vector_entries(toks: &[Token]) -> Option<Vec<Vec<Token>>> {
    bracket_parts(toks)
        .filter(|(brackets, _)| matches!(brackets, Brackets::Round | Brackets::Angle))
        .map(|(_, parts)| parts)
}

/// Whether math text `toks` is a polynomial in `vars` with decimal
/// coefficients as it is written, whose value at a decimal is that
/// decimal's: no fraction, root, function or constant (`1/3`, `pi`), which
/// math keeps as it is.
pub(crate) fn is_decimal_polynomial(toks: &[Token], vars: &[String]) -> bool {
    let after_power = |i: usize| i > 0 && toks[i - 1] == Token::Op('^');
    toks.iter().enumerate().all(|(i, tok)| match tok {
        // Read as a number already.
        Token::Num(n) if *n == std::f64::consts::PI => false,
        Token::Num(n) => !after_power(i) || n.fract() == 0.0,
        _ if after_power(i) => false,
        Token::Ident(name) => vars.contains(name),
        Token::Op(op) => matches!(op, '+' | '-' | '*' | '^'),
        Token::Cell(_) | Token::LParen | Token::RParen | Token::Comma => true,
        Token::Eq
        | Token::Factorial
        | Token::Open(_)
        | Token::Close(_)
        | Token::Opaque(_)
        | Token::Latex(_) => false,
    })
}

/// Strip one pair of enclosing parentheses, if the whole token run is
/// wrapped in them.
pub(crate) fn unwrap_parens(toks: &[Token]) -> Option<&[Token]> {
    if toks.len() < 2 || toks[0] != Token::LParen || *toks.last().unwrap() != Token::RParen {
        return None;
    }
    let mut depth = 0i32;
    for (i, t) in toks.iter().enumerate() {
        if t.opens() {
            depth += 1;
        } else if t.closes() {
            depth -= 1;
        }
        if depth == 0 && i + 1 != toks.len() {
            return None;
        }
    }
    Some(&toks[1..toks.len() - 1])
}

/// Coefficients (of `vx`, of `vy`, constant) of an expression that is
/// linear in the two symbols, each as an expression over the remaining
/// leaves; `None` when it is not linear (a product of two variable terms,
/// a variable in a denominator or exponent, another free symbol unless
/// `symbols`, which reads one as a constant, #4066).
pub(crate) fn linear_coeffs<L: Copy + PartialEq + std::fmt::Debug>(
    arena: &mut Arena<L>,
    id: ExprId,
    vx: &str,
    vy: &str,
    symbols: bool,
) -> Option<[ExprId; 3]> {
    fn is_zero<L: Copy + PartialEq + std::fmt::Debug>(a: &Arena<L>, e: ExprId) -> bool {
        matches!(a.get(e), Expr::Num(v) if *v == 0.0)
    }
    fn is_one<L: Copy + PartialEq + std::fmt::Debug>(a: &Arena<L>, e: ExprId) -> bool {
        matches!(a.get(e), Expr::Num(v) if *v == 1.0)
    }
    fn add<L: Copy + PartialEq + std::fmt::Debug>(
        a: &mut Arena<L>,
        x: ExprId,
        y: ExprId,
    ) -> ExprId {
        if is_zero(a, x) {
            y
        } else if is_zero(a, y) {
            x
        } else {
            a.push(Expr::Add(x, y))
        }
    }
    fn sub<L: Copy + PartialEq + std::fmt::Debug>(
        a: &mut Arena<L>,
        x: ExprId,
        y: ExprId,
    ) -> ExprId {
        if is_zero(a, y) {
            x
        } else if is_zero(a, x) {
            a.push(Expr::Neg(y))
        } else {
            a.push(Expr::Sub(x, y))
        }
    }
    fn mul<L: Copy + PartialEq + std::fmt::Debug>(
        a: &mut Arena<L>,
        x: ExprId,
        y: ExprId,
    ) -> ExprId {
        if is_zero(a, x) || is_zero(a, y) {
            a.push(Expr::Num(0.0))
        } else if is_one(a, x) {
            y
        } else if is_one(a, y) {
            x
        } else {
            a.push(Expr::Mul(x, y))
        }
    }
    fn go<L: Copy + PartialEq + std::fmt::Debug>(
        a: &mut Arena<L>,
        id: ExprId,
        vx: &str,
        vy: &str,
        symbols: bool,
    ) -> Option<[ExprId; 3]> {
        let zero = a.push(Expr::Num(0.0));
        let e = a.get(id).clone();
        Some(match e {
            Expr::Num(_) | Expr::Cell(_) => [zero, zero, id],
            Expr::Sym(s) if s == vx => [a.push(Expr::Num(1.0)), zero, zero],
            Expr::Sym(s) if s == vy => [zero, a.push(Expr::Num(1.0)), zero],
            // Euler's number, a constant (ADR 0083).
            Expr::Sym(s) if named_constant(&s).is_some() => [zero, zero, id],
            Expr::Sym(_) if symbols => [zero, zero, id],
            Expr::Sym(_) => return None,
            Expr::Neg(x) => {
                let [p, q, r] = go(a, x, vx, vy, symbols)?;
                [sub(a, zero, p), sub(a, zero, q), sub(a, zero, r)]
            }
            Expr::Add(x, y) => {
                let [p1, q1, r1] = go(a, x, vx, vy, symbols)?;
                let [p2, q2, r2] = go(a, y, vx, vy, symbols)?;
                [add(a, p1, p2), add(a, q1, q2), add(a, r1, r2)]
            }
            Expr::Sub(x, y) => {
                let [p1, q1, r1] = go(a, x, vx, vy, symbols)?;
                let [p2, q2, r2] = go(a, y, vx, vy, symbols)?;
                [sub(a, p1, p2), sub(a, q1, q2), sub(a, r1, r2)]
            }
            Expr::Mul(x, y) => {
                let l = go(a, x, vx, vy, symbols)?;
                let r = go(a, y, vx, vy, symbols)?;
                let l_const = is_zero(a, l[0]) && is_zero(a, l[1]);
                let r_const = is_zero(a, r[0]) && is_zero(a, r[1]);
                if l_const {
                    [mul(a, l[2], r[0]), mul(a, l[2], r[1]), mul(a, l[2], r[2])]
                } else if r_const {
                    [mul(a, r[2], l[0]), mul(a, r[2], l[1]), mul(a, r[2], l[2])]
                } else {
                    return None;
                }
            }
            Expr::Div(x, y) => {
                let l = go(a, x, vx, vy, symbols)?;
                let r = go(a, y, vx, vy, symbols)?;
                if !(is_zero(a, r[0]) && is_zero(a, r[1])) {
                    return None;
                }
                let d = r[2];
                let div = |a: &mut Arena<L>, n: ExprId| {
                    if is_zero(a, n) {
                        n
                    } else {
                        a.push(Expr::Div(n, d))
                    }
                };
                [div(a, l[0]), div(a, l[1]), div(a, l[2])]
            }
            // A call is linear only when it is constant in both symbols.
            Expr::Call(_, args) => {
                for arg in args {
                    let [p, q, _] = go(a, arg, vx, vy, symbols)?;
                    if !(is_zero(a, p) && is_zero(a, q)) {
                        return None;
                    }
                }
                [zero, zero, id]
            }
            // Never numeric, so no coefficient.
            Expr::Operator(_) | Expr::Shape(_) | Expr::Written(_) => return None,
            Expr::Pow(x, y) => {
                let l = go(a, x, vx, vy, symbols)?;
                let r = go(a, y, vx, vy, symbols)?;
                if is_zero(a, l[0]) && is_zero(a, l[1]) && is_zero(a, r[0]) && is_zero(a, r[1]) {
                    [zero, zero, id]
                } else {
                    return None;
                }
            }
        })
    }
    go(arena, id, vx, vy, symbols)
}

/// A `<function>`'s `variables`, split at spaces and commas; `x` when
/// absent.
pub(crate) fn function_variables(text: Option<String>) -> Vec<String> {
    let vars: Vec<String> = text
        .map(|s| {
            s.split(|c: char| c.is_whitespace() || c == ',')
                .filter(|v| !v.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if vars.is_empty() {
        vec!["x".to_string()]
    } else {
        vars
    }
}

#[cfg(test)]
#[path = "expr.spec.rs"]
mod spec;
