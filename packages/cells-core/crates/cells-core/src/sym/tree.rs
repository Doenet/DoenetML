//! An expression as the builder produces it, before it enters the engine.

use math_expressions::expr::RelOp;

/// What a tree's `Cell` leaves name, by stage: a reference plan id in the
/// compile's trees, a slot in a build's templates, a cell once rebound
/// (`CellIdx`).
pub trait Leaf: Copy + PartialEq + std::fmt::Debug {
    /// The leaf as the number a cell leaf's symbol carries (`cellN<i>`).
    fn raw(self) -> u32;
    /// The leaf a symbol's number names.
    fn from_raw(raw: u32) -> Self;
}

/// A leaf of no particular kind: the engine's own tests.
impl Leaf for u32 {
    fn raw(self) -> u32 {
        self
    }
    fn from_raw(raw: u32) -> u32 {
        raw
    }
}

impl Leaf for crate::index::CellIdx {
    fn raw(self) -> u32 {
        self.get()
    }
    fn from_raw(raw: u32) -> Self {
        Self::new(raw)
    }
}

/// An expression as the builder or the engine's `export` produces it. `Cell`
/// leaves name an `L`: a numeric leaf (`math: false`) is replaced by the
/// cell's number on [`super::Engine::instantiate`], a math leaf by the
/// expression whose handle the cell holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Tree<L> {
    /// A number.
    Num(f64),
    /// A free symbol: `x`.
    Sym(String),
    /// A cell's value.
    Cell {
        /// The cell it names.
        cell: L,
        /// Whether the cell holds an expression handle rather than a number.
        math: bool,
    },
    /// The sum of its terms.
    Add(Vec<Tree<L>>),
    /// The product of its factors.
    Mul(Vec<Tree<L>>),
    /// The first minus the second.
    Sub(Box<Tree<L>>, Box<Tree<L>>),
    /// The first over the second.
    Div(Box<Tree<L>>, Box<Tree<L>>),
    /// The negation of its argument.
    Neg(Box<Tree<L>>),
    /// The first to the power of the second.
    Pow(Box<Tree<L>>, Box<Tree<L>>),
    /// A named function applied to one argument: `sin(x)`.
    Apply(String, Box<Tree<L>>),
    /// A named function applied to several arguments: `min(x, y)`.
    Call(String, Vec<Tree<L>>),
    /// A cell's value applied as a function (`$f(x)` with
    /// `referencesAreFunctionSymbols="$f"`, #2986): `h(x)` where the cell
    /// holds `h`.
    ApplyCell {
        /// The cell whose value is the function.
        cell: L,
        /// Whether the cell holds an expression handle rather than a number.
        math: bool,
        /// Its arguments.
        args: Vec<Tree<L>>,
    },
    /// A value with entries (ADR 0041, decision 8): a list, tuple, vector,
    /// interval, set or matrix, its entries in order (a matrix's by row).
    Shape(Shape, Vec<Tree<L>>),
    /// Constant math text only the engine reads, as written: a relation
    /// (`x > 1`) or anything else a tree cannot say. No leaves.
    Written(String),
}

/// The brackets a value of several items is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brackets {
    /// `(a, b)`.
    Round,
    /// `⟨a, b⟩`.
    Angle,
    /// `[a, b]`.
    Square,
    /// `{a, b}`.
    Braces,
}

impl Brackets {
    /// What the brackets make of their items.
    pub fn shape(self) -> Shape {
        match self {
            Brackets::Round => Shape::Tuple,
            Brackets::Angle => Shape::AltVector,
            Brackets::Square => Shape::Array,
            Brackets::Braces => Shape::Set,
        }
    }
}

/// The head of a [`Tree::Shape`]: what kind of value its entries make.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shape {
    /// `a, b, c`: entries written one after another.
    List,
    /// `(a, b)`.
    Tuple,
    /// A vector (`createVectors`, or a `<vector>`'s value).
    Vector,
    /// `⟨a, b⟩`.
    AltVector,
    /// `[a, b]`.
    Array,
    /// `{a, b}`: unordered.
    Set,
    /// An interval of two entries, its ends' closedness (left, right).
    Interval([bool; 2]),
    /// A matrix of `rows` by `cols` entries, by row.
    Matrix {
        /// How many rows.
        rows: u32,
        /// How many columns.
        cols: u32,
    },
    /// A union of sets.
    Union,
    /// An intersection of sets.
    Intersect,
    /// An equation, its sides in order: `y = a x + b` (ADR 0100).
    Equation,
    /// Any other relation, a chain included, its sides in order:
    /// `0 < $a <= 5`.
    Relation(Relations),
    /// `$p and $q`.
    And,
    /// `$p or $q`.
    Or,
    /// Its one entry negated, `not ($a = 1)`.
    Not,
    /// Its entries joined by a connective the engine holds by name:
    /// `$p iff $q`.
    Connective(Connective),
    /// Its one entry as a percent, `$n%` (math.notation's `25%`).
    Percent,
    /// Its one entry in degrees, `$n deg` (math.notation's `60 deg`).
    Degree,
    /// Its one entry as an amount of dollars, `$5` (math.notation's).
    Dollar,
    /// Its one entry with a prime, `$f'` (#4790).
    Prime,
    /// Its first entry with its second as a subscript: `x_1 + $k`, `x_$k`.
    Subscript,
    /// Its first entry, which is no plain name, applied to the others:
    /// `log_2($a)`, `f'($a)`, `sin^2($a)`.
    Applied,
}

/// A connective, or another operator of its operands, the engine holds by
/// name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Connective {
    /// `p iff q`.
    Iff,
    /// `p implies q`.
    Implies,
    /// `p impliedby q`.
    ImpliedBy,
    /// `binom(n, k)`, which shows as written and is `nCr(n, k)`.
    Binom,
    /// A derivative in Leibniz notation, `dy/dx` (#5215).
    Leibniz,
    /// `\pm x` (#5216).
    PlusMinus,
    /// `\overline{x}`, a line segment (#5216).
    LineSegment,
    /// `\vec{x}` (#5216).
    Vector,
}

impl Connective {
    /// The connective the engine calls `name`, if it is one.
    pub(crate) fn named(name: &str) -> Option<Self> {
        [
            Self::Iff,
            Self::Implies,
            Self::ImpliedBy,
            Self::Binom,
            Self::Leibniz,
            Self::PlusMinus,
            Self::LineSegment,
            Self::Vector,
        ]
        .into_iter()
        .find(|c| c.name() == name)
    }

    /// Whether a math holds it whole as written, references beside it or
    /// not (#5215, #5216): the notation of an operator, not a connective a
    /// constant math reads as the engine does.
    pub(crate) fn held_whole(self) -> bool {
        !matches!(
            self,
            Self::Iff | Self::Implies | Self::ImpliedBy | Self::Binom
        )
    }

    /// Its name in the engine.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Iff => "iff",
            Self::Implies => "implies",
            Self::ImpliedBy => "impliedby",
            Self::Binom => "binom",
            Self::Leibniz => "derivative_leibniz",
            Self::PlusMinus => "pm",
            Self::LineSegment => "linesegment",
            Self::Vector => "vec",
        }
    }
}

/// The relation between each two sides of a chain, first to last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Relations {
    ops: [RelOp; Relations::MOST],
    len: u8,
}

impl Relations {
    /// The longest chain a tree says; a longer one is refused.
    const MOST: usize = 6;

    /// The relations `ops`, unless there are none or too many.
    pub(crate) fn new(ops: &[RelOp]) -> Option<Self> {
        if ops.is_empty() || ops.len() > Self::MOST {
            return None;
        }
        let mut held = [RelOp::Eq; Self::MOST];
        held[..ops.len()].copy_from_slice(ops);
        Some(Self {
            ops: held,
            len: ops.len() as u8,
        })
    }

    /// The relations, first to last.
    pub(crate) fn ops(&self) -> &[RelOp] {
        &self.ops[..self.len as usize]
    }
}

/// Where a reference to a list sits among brackets in math text (LISTS-2.9):
/// a list in brackets is its items written there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bracketed {
    /// Not directly inside brackets: the list of its entries.
    None,
    /// Alone between a pair of brackets of this kind, `($l)`, `{$l}`: the
    /// value they make of its items.
    Alone(Shape),
    /// A vector's coordinates, a tuple in round brackets or in angle ones
    /// as a flag, the last input of what makes it, says
    /// (`displayWithAngleBrackets`, #3428).
    Angled,
    /// One entry among others between brackets, `($l, 7)`: its items are
    /// entries there, spliced in by the shape around it.
    Entry,
}

impl Bracketed {
    /// Not inside brackets, and a list whatever its count: of one entry, a
    /// list of one, of none, an empty list (a list input's binding).
    pub(crate) const LIST: Bracketed = Bracketed::Alone(Shape::List);

    /// The value brackets of kind `kind` make of `entries` written in them,
    /// as the text written out reads: a set is a set of any count; a tuple,
    /// an array or a vector of one entry is that entry, of none the
    /// missing value (`None`, the blank).
    pub(crate) fn around<L>(kind: Shape, mut entries: Vec<Tree<L>>) -> Option<Tree<L>> {
        if kind == Shape::Set || entries.len() > 1 {
            // A set of any count; and a set alone in braces is spliced as
            // an entry, so `Alone` is never a set.
            return Some(Tree::Shape(kind, entries));
        }
        entries.pop()
    }
}

impl<L: Copy> Tree<L> {
    /// The same tree with each leaf replaced by the tree `f` makes of it,
    /// given whether it is a math leaf: a reference that names several
    /// cells is a tuple or a list of them (ADR 0089). `among` says which
    /// new leaves are a list's entries for the shape around them.
    pub fn try_expand_leaves<M, E>(
        &self,
        f: &mut impl FnMut(L, bool) -> Result<Tree<M>, E>,
        among: &impl Fn(&M) -> bool,
    ) -> Result<Tree<M>, E> {
        let one = |t: &Tree<L>, f: &mut _| t.try_expand_leaves(f, among).map(Box::new);
        let all = |ts: &[Tree<L>], f: &mut _| {
            ts.iter()
                .map(|t| t.try_expand_leaves(f, among))
                .collect::<Result<Vec<_>, _>>()
        };
        Ok(match self {
            Tree::Num(v) => Tree::Num(*v),
            Tree::Sym(s) => Tree::Sym(s.clone()),
            Tree::Written(s) => Tree::Written(s.clone()),
            Tree::Cell { cell, math } => f(*cell, *math)?,
            Tree::Add(ts) => Tree::Add(all(ts, f)?),
            Tree::Mul(ts) => Tree::Mul(all(ts, f)?),
            Tree::Sub(a, b) => Tree::Sub(one(a, f)?, one(b, f)?),
            Tree::Div(a, b) => Tree::Div(one(a, f)?, one(b, f)?),
            Tree::Pow(a, b) => Tree::Pow(one(a, f)?, one(b, f)?),
            Tree::Neg(a) => Tree::Neg(one(a, f)?),
            Tree::Apply(name, a) => Tree::Apply(name.clone(), one(a, f)?),
            Tree::Call(name, ts) => Tree::Call(name.clone(), all(ts, f)?),
            // The head stays a leaf where it is one; a symbol it expands to
            // is that function; anything else multiplies, as text reads it.
            Tree::ApplyCell { cell, math, args } => {
                let args = all(args, f)?;
                match f(*cell, *math)? {
                    Tree::Cell { cell, math } => Tree::ApplyCell { cell, math, args },
                    Tree::Sym(name) => Tree::Call(name, args),
                    head => Tree::Mul(std::iter::once(head).chain(args).collect()),
                }
            }
            // A leaf that is a list, inside a value with entries, is its
            // entries there (LISTS-1.7): `($l, 7)` is `(1, 2, 7)`.
            Tree::Shape(head, ts) => {
                let mut entries = Vec::with_capacity(ts.len());
                let mut spliced = false;
                for t in ts {
                    match (t, t.try_expand_leaves(f, among)?) {
                        (Tree::Cell { .. }, Tree::Shape(Shape::List, items))
                            if *head != Shape::List =>
                        {
                            spliced = true;
                            entries.extend(items)
                        }
                        (_, entry) => entries.push(entry),
                    }
                }
                // Brackets that took a list's items are what the text
                // written out with them reads: a tuple, an array or a vector
                // of one entry that entry, of none an empty list, which the
                // build reads as the blank (#4315).
                // One `among` says is a list's entries, counted in the tick,
                // keeps the brackets, which the engine reads with them.
                let live = matches!(&entries[..], [Tree::Cell { cell, .. }] if among(cell));
                if spliced
                    && !live
                    && !matches!(*head, Shape::Set | Shape::List)
                    && entries.len() <= 1
                {
                    return Ok(entries
                        .pop()
                        .unwrap_or(Tree::Shape(Shape::List, Vec::new())));
                }
                Tree::Shape(*head, entries)
            }
        })
    }

    /// The tree with each tuple and array of two made an interval, open
    /// or closed (`createIntervals`), as the engine's `to_intervals` makes
    /// them; a list's entries likewise.
    pub fn intervals(self) -> Tree<L> {
        match self {
            Tree::Shape(Shape::Tuple, ts) if ts.len() == 2 => {
                Tree::Shape(Shape::Interval([false, false]), ts)
            }
            Tree::Shape(Shape::Array, ts) if ts.len() == 2 => {
                Tree::Shape(Shape::Interval([true, true]), ts)
            }
            Tree::Shape(Shape::List, ts) => {
                Tree::Shape(Shape::List, ts.into_iter().map(Tree::intervals).collect())
            }
            other => other,
        }
    }

    /// The same tree with each leaf mapped by `f`, keeping its kind.
    pub fn map_leaves<M>(&self, mut f: impl FnMut(L) -> M) -> Tree<M> {
        let r: Result<_, std::convert::Infallible> = self
            .try_expand_leaves(&mut |l, math| Ok(Tree::Cell { cell: f(l), math }), &|_| {
                false
            });
        match r {
            Ok(t) => t,
        }
    }

    /// Each leaf with whether it is a math leaf, left to right.
    pub fn for_each_leaf(&self, f: &mut impl FnMut(L, bool)) {
        match self {
            Tree::Num(_) | Tree::Sym(_) | Tree::Written(_) => {}
            Tree::Cell { cell, math } => f(*cell, *math),
            Tree::ApplyCell { cell, math, args } => {
                f(*cell, *math);
                args.iter().for_each(|t| t.for_each_leaf(f))
            }
            Tree::Add(ts) | Tree::Mul(ts) | Tree::Call(_, ts) | Tree::Shape(_, ts) => {
                ts.iter().for_each(|t| t.for_each_leaf(f))
            }
            Tree::Sub(a, b) | Tree::Div(a, b) | Tree::Pow(a, b) => {
                a.for_each_leaf(f);
                b.for_each_leaf(f);
            }
            Tree::Neg(a) | Tree::Apply(_, a) => a.for_each_leaf(f),
        }
    }
}
