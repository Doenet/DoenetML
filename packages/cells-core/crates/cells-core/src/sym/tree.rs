//! An expression as the builder produces it, before it enters the engine.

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
    /// A value with entries (ADR 0041, decision 8): a list, tuple, vector,
    /// interval, set or matrix, its entries in order (a matrix's by row).
    Shape(Shape, Vec<Tree<L>>),
    /// Constant math text only the engine reads, as written: a relation
    /// (`x > 1`) or anything else a tree cannot say. No leaves.
    Written(String),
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
    /// An equation, its sides in order: `y = a x + b` (ADR 0100), the
    /// one relation a tree with cell leaves says.
    Equation,
}

impl<L: Copy> Tree<L> {
    /// The same tree over other leaves: `f` maps each leaf, given whether
    /// it is a math leaf, to its new leaf and kind.
    pub fn try_map_leaves<M, E>(
        &self,
        f: &mut impl FnMut(L, bool) -> Result<(M, bool), E>,
    ) -> Result<Tree<M>, E> {
        let one = |t: &Tree<L>, f: &mut _| t.try_map_leaves(f).map(Box::new);
        Ok(match self {
            Tree::Num(v) => Tree::Num(*v),
            Tree::Sym(s) => Tree::Sym(s.clone()),
            Tree::Written(s) => Tree::Written(s.clone()),
            Tree::Cell { cell, math } => {
                let (cell, math) = f(*cell, *math)?;
                Tree::Cell { cell, math }
            }
            Tree::Add(ts) => Tree::Add(
                ts.iter()
                    .map(|t| t.try_map_leaves(f))
                    .collect::<Result<_, _>>()?,
            ),
            Tree::Mul(ts) => Tree::Mul(
                ts.iter()
                    .map(|t| t.try_map_leaves(f))
                    .collect::<Result<_, _>>()?,
            ),
            Tree::Sub(a, b) => Tree::Sub(one(a, f)?, one(b, f)?),
            Tree::Div(a, b) => Tree::Div(one(a, f)?, one(b, f)?),
            Tree::Pow(a, b) => Tree::Pow(one(a, f)?, one(b, f)?),
            Tree::Neg(a) => Tree::Neg(one(a, f)?),
            Tree::Apply(name, a) => Tree::Apply(name.clone(), one(a, f)?),
            Tree::Call(name, ts) => Tree::Call(
                name.clone(),
                ts.iter()
                    .map(|t| t.try_map_leaves(f))
                    .collect::<Result<_, _>>()?,
            ),
            Tree::Shape(head, ts) => Tree::Shape(
                *head,
                ts.iter()
                    .map(|t| t.try_map_leaves(f))
                    .collect::<Result<_, _>>()?,
            ),
        })
    }

    /// The same tree with each leaf replaced by the tree `f` makes of it,
    /// given whether it is a math leaf: a reference that names several
    /// cells is a tuple or a list of them (ADR 0089).
    pub fn try_expand_leaves<M, E>(
        &self,
        f: &mut impl FnMut(L, bool) -> Result<Tree<M>, E>,
    ) -> Result<Tree<M>, E> {
        let one = |t: &Tree<L>, f: &mut _| t.try_expand_leaves(f).map(Box::new);
        let all = |ts: &[Tree<L>], f: &mut _| {
            ts.iter()
                .map(|t| t.try_expand_leaves(f))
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
            // A leaf that is a list, inside a value with entries, is its
            // entries there (LISTS-1.7): `($l, 7)` is `(1, 2, 7)`.
            Tree::Shape(head, ts) => {
                let mut entries = Vec::with_capacity(ts.len());
                for t in ts {
                    match (t, t.try_expand_leaves(f)?) {
                        (Tree::Cell { .. }, Tree::Shape(Shape::List, items))
                            if *head != Shape::List =>
                        {
                            entries.extend(items)
                        }
                        (_, entry) => entries.push(entry),
                    }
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
        let r: Result<_, std::convert::Infallible> =
            self.try_map_leaves(&mut |l, math| Ok((f(l), math)));
        match r {
            Ok(t) => t,
        }
    }

    /// Each leaf with whether it is a math leaf, left to right.
    pub fn for_each_leaf(&self, f: &mut impl FnMut(L, bool)) {
        match self {
            Tree::Num(_) | Tree::Sym(_) | Tree::Written(_) => {}
            Tree::Cell { cell, math } => f(*cell, *math),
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
