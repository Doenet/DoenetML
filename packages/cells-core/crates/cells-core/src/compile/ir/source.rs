//! Where a port's value comes from, before any iteration exists: a
//! [`Source`] (a leaf, a dataflow expression over [`Arg`]s, or a scope
//! specialization), and what holds an element ([`Hold`]).

use crate::compile::*;
use crate::components::{Aggregate, ArgFrom};

/// A cell an operator reads or a slot aliases, named before any iteration
/// exists: a reference (with a selector into what it names), one of the
/// element's own ports, a port of another element in the same template, or
/// a constant.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Arg {
    Ref(RefId, Sel),
    Own(Port),
    /// A copy with overridden attributes shares the rest of the original's
    /// essential state through this.
    Elem(ElemId, Port),
    /// A literal an operator reads. Only an operator input, never an
    /// alias.
    Const(f64),
}

/// Which cell of a reference's target: the single cell, coordinate `j` of a
/// point-valued prop, coordinate `j` of item `i` of a list prop, or port
/// `k` of the element the path names, whatever prop it is.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Sel {
    Whole,
    Coord(u8),
    Item(u8, u8),
    Port(u16),
    /// How many coordinates: of one math whose tuple is known only as the
    /// document runs, its count (`SymKind::Count`, 1 while it is blank, as
    /// the current core counts it); else as many as the referent has
    /// (#2989).
    Dims,
    /// The text of every cell the reference names, joined with `, `, as a
    /// `<text>` shows a list (LISTS-1.1, `SymKind::Join`): a sequence named
    /// whole whose count only its referent's plan tells (`$f.variables`,
    /// #5184).
    Joined,
}

/// Why a [`Sel::Joined`] whose cells the link can't count is refused.
pub(crate) const JOINED_UNCOUNTED: &str = "a list whose entries are known only as the document runs (the entries of a math from an input) is not shown in a <text> in this core";

/// A value not given (yet): an attribute's default when it has no value
/// of its own, an emptied input, an answer not submitted, an entry past a
/// tuple's end, an operator input left out. A component writes NaN only
/// as this, or as [`Wire::undefined`]/[`Source::undefined`] after a warning.
pub(crate) const NO_VALUE: f64 = f64::NAN;

/// Proof that the element's diagnostic was raised, required to make a
/// value a planner cannot define.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Warned(());

impl Warned {
    pub(in crate::compile) fn raised() -> Self {
        Warned(())
    }
}

/// Where a port's value comes from, before any iteration exists: a leaf, a
/// dataflow expression over ports, or a scope specialization choosing
/// between two by the scope the template is stamped in.
#[derive(Debug, Clone)]
pub(crate) enum Source {
    Leaf(Leaf),
    Flow(Flow),
    /// The first source where `pred` holds of the scope the template is
    /// stamped in, the second elsewhere: chosen per instance, like a
    /// scope constant.
    Specialize(ScopePred, Box<Source>, Box<Source>),
}

/// A value nothing computes: given (essential when a student's action can
/// write it, a constant otherwise), a constant, or a scope constant.
#[derive(Debug, Clone)]
pub(crate) enum Leaf {
    /// A given value: the attribute's, or the type's default
    /// without one. With it, the text of the exact number it was written
    /// as, for a coordinate that is no integer or decimal (`1/2`; ADR 0141),
    /// or [`StrId::NONE`].
    Given(f64, StrId),
    /// A given text value holding this string, or none (blank).
    GivenText(Option<StrId>),
    /// A given math value (an unbound mathInput's `expr`, an answer's
    /// `submitted`) holding this expression, or blank (NaN).
    GivenMath(Option<Box<Tree<RefId>>>),
    /// A constant: never state, whatever can reach it.
    Const(f64),
    /// A constant text: never state, as [`Leaf::Const`].
    ConstText(StrId),
    /// A value that depends on the scope the template is stamped in.
    Scope(ScopeConst),
}

impl Leaf {
    /// A given text holding no value yet: the missing value (ADR 0046),
    /// shown as the blank, as an unsubmitted response is (#4604), not the
    /// empty text a [`Leaf::GivenText`] of none holds.
    pub(crate) fn missing_text() -> Leaf {
        Leaf::GivenText(Some(StrId::NONE))
    }
}

/// The value a given text leaf of `id` holds: its string, NaN (the empty
/// text) for none, the missing value for [`Leaf::missing_text`].
pub(crate) fn given_text_value(id: Option<StrId>) -> f64 {
    match id {
        None => f64::NAN,
        Some(s) if s == StrId::NONE => crate::program::MISSING,
        Some(s) => s.to_value(),
    }
}

impl Flow {
    /// An operator over `args`, boxed: see [`Leaf::given_math`].
    pub(crate) fn op(spec: OpSpec, args: Vec<Arg>) -> Flow {
        Flow::Op(Box::new(spec), args.into_boxed_slice())
    }
}

impl Leaf {
    /// A math leaf with no cell leaves: the written tree, boxed (a
    /// [`Source`] is in every port of every plan table, so its largest
    /// variant sets the size of all of them).
    pub(crate) fn given_math(tree: Option<Tree<RefId>>) -> Leaf {
        Leaf::GivenMath(tree.map(Box::new))
    }
}

/// A scope constant: a value that depends on the scope alone.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ScopeConst {
    /// The 1-based position of the enclosing iteration.
    IterIndex,
    /// A `<selectFromSequence>`'s draw: a number in `[0, 1)` drawn per
    /// instance from the document seed, which its pick (`VecOp::
    /// SequencePick`) indexes the sequence by (ADR 0037).
    Draw,
    /// A box of a matrix input (ADR 0045): a given math value whose initial
    /// expression is entry (row, column) of the matrix the first reference
    /// names, the row and the column the positions of the two iterations
    /// around it, or the second reference's value when the matrix has no
    /// such entry: a seed, taken when the box is first built.
    SeedEntry(RefId, RefId),
    /// A given value whose initial value is the value of the port the
    /// argument names when the cell is first built, of that port's type:
    /// a copy with state's state, where an extend would alias the port
    /// (ADR 0056). A seed, not a binding.
    SeedOf(Arg),
    /// [`Self::SeedOf`] the argument, or the value of the own port where
    /// that names nothing: what is added to a copy with state after it was
    /// made has no counterpart in its source.
    SeedOr(Arg, Port),
}

/// A dataflow expression over ports: an alias, an operator, a lowered math
/// tree whose leaves are ports, or a symbolic template whose leaves are
/// ports.
#[derive(Debug, Clone)]
pub(crate) enum Flow {
    Alias(Arg),
    /// Operator over cells.
    Op(Box<OpSpec>, Box<[Arg]>),
    /// Output `k` of the vector instruction headed at own port `head`
    /// (an `Op(OpSpec::Vec(..))`, which is output 0).
    VecOut(Port, u8),
    /// Math text: lowered to operators if numeric, else NaN.
    Math(ExprId),
    /// A point's coordinate written as math that is no number and reads
    /// nothing (`(2x, 2)`): the symbolic number that shows it, or the
    /// missing value for one written blank; the author's value, state as
    /// a number written there is (#3441, #4070).
    Symbol(ExprId),
    /// A `<math>`'s `expr` prop: NaN when the math is numeric (it lowers),
    /// else as `SymExpr`.
    MathHandle(ExprId, Post),
    /// An entry of a `<math>` written as a tuple (ADR 0064 §1): lowered to
    /// operators where the expression is numeric, else the handle, as the
    /// type pass types it (ADR 0043). One cell either way.
    MathEntry(ExprId),
    /// An entry that is a constant written as more than a number
    /// (`(6/4, 2e)`): a math cell of its own, the math written, which a
    /// request writes.
    WrittenEntry(ExprId),
    /// A `<math>`'s `value` prop: the literal if the expression is a
    /// number, the lowered operators if numeric, else an `Evaluate` of its
    /// `expr`.
    MathValue(ExprId),
    /// A math cell from math text: a constant handle
    /// without cell leaves, an alias of a lone math leaf, else an
    /// `Instantiate` instruction over the leaves.
    SymExpr(ExprId, Post),
    /// A `<math>`'s expression as written (#3471), which it shows: its
    /// `expr`, aliased, where the type pass makes that math; where the
    /// math is lowered to numbers, the text made from its leaves, a
    /// number leaf as the number, which nothing but the display reads.
    MathWritten(ExprId, Post),
    /// The value of an operator whose kind the type pass decides (ADR
    /// 0043): an `Evaluate` of its own port `expr` when that port is math,
    /// else an alias of its own port `numeric`, the operator over numbers.
    ValueOf(Port, Port),
    /// An entry of a list operator whose kind the type pass decides (ADR
    /// 0043, ADR 0075): an alias of its own port `expr` when that port is
    /// math, the expression itself, else of its own port `numeric`.
    HeldOf(Port, Port),
    /// A value whose kind another element's type decides (ADR 0081): an
    /// alias of its own port `math` when its own port `by` is math, else
    /// of its own port `numeric`. An `<evaluate>` is symbolic as the
    /// function it evaluates is, `by` aliasing that function's port.
    HeldBy(Port, Port, Port),
    /// An operator over a collection of components around the element:
    /// credit over the scored items, a section's number among its
    /// siblings, a collect's count of what it gathers.
    Aggregate(Aggregate),
}

/// A structural predicate of the scope a template is stamped in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScopePred {
    /// The first iteration of the enclosing repeat (a function iterate's
    /// initial value).
    FirstIteration,
}

impl Leaf {
    /// Whether the leaf is a document constant when it is a constant: the
    /// same in every instance of its template slot. A scope constant is
    /// not.
    pub(crate) fn is_document_constant(&self) -> bool {
        !matches!(self, Leaf::Scope(_))
    }
}

impl Flow {
    /// Whether a constant this expression gives is a document constant:
    /// math text with nothing to read is; an alias or an operator is what
    /// it reads.
    pub(crate) fn is_document_constant(&self) -> bool {
        matches!(
            self,
            Flow::Math(_)
                | Flow::Symbol(_)
                | Flow::MathHandle(..)
                | Flow::MathValue(_)
                | Flow::SymExpr(..)
                | Flow::MathWritten(..)
                | Flow::MathEntry(_)
                | Flow::WrittenEntry(_)
        )
    }
}

impl Source {
    /// Of a source among the ports from `n` of element `of`, moved to those
    /// from `first` of another of its template: what it reads there.
    pub(crate) fn move_ports(&mut self, n: usize, first: usize, of: ElemId) {
        let own = |p: &mut Port| *p = Port::table(p.index() - n + first);
        let arg = |a: &mut Arg| {
            if let Arg::Own(p) = a {
                match p.index() < n {
                    true => *a = Arg::Elem(of, *p),
                    false => own(p),
                }
            }
        };
        match self {
            Source::Flow(Flow::Alias(a)) => arg(a),
            Source::Flow(Flow::Op(_, args)) => args.iter_mut().for_each(arg),
            Source::Flow(Flow::VecOut(a, _)) => own(a),
            Source::Flow(Flow::ValueOf(a, b) | Flow::HeldOf(a, b)) => {
                [a, b].into_iter().for_each(own);
            }
            Source::Flow(Flow::HeldBy(a, b, c)) => [a, b, c].into_iter().for_each(own),
            _ => {}
        }
    }

    /// Of a source that reads its element's ports from `n`, now those from
    /// `first` of element `at` ([`Self::move_ports`]): what it reads there.
    pub(crate) fn read_ports_of(&mut self, n: usize, first: usize, at: ElemId) {
        let arg = |a: &mut Arg| {
            if let Arg::Own(p) = *a
                && p.index() >= n
            {
                *a = Arg::Elem(at, Port::table(p.index() - n + first));
            }
        };
        match self {
            Source::Flow(Flow::Alias(a)) => arg(a),
            Source::Flow(Flow::Op(_, args)) => args.iter_mut().for_each(arg),
            _ => {}
        }
    }

    /// The number a planned value is as written: a literal's.
    pub(crate) fn literal(&self) -> Option<f64> {
        match self {
            Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) => Some(*v),
            _ => None,
        }
    }

    /// Whether a constant this plan gives is a document constant: one made
    /// from the source alone, the same in every instance of its template
    /// slot.
    pub(crate) fn gives_document_constant(&self) -> bool {
        match self {
            Source::Leaf(leaf) => leaf.is_document_constant(),
            Source::Flow(flow) => flow.is_document_constant(),
            Source::Specialize(..) => false,
        }
    }

    /// Port `k` of the element `p` names, whatever prop it is: a copy's
    /// port aliasing its referent's.
    pub(crate) fn port_of(p: RefId, k: usize) -> Self {
        // An element holds at most `limits::MAX_PORTS` ports, well within a u16.
        Source::Flow(Flow::Alias(Arg::Ref(
            p,
            Sel::Port(u16::try_from(k).unwrap_or(u16::MAX)),
        )))
    }

    /// A given value.
    pub(crate) fn given(v: f64) -> Self {
        Source::Leaf(Leaf::Given(v, StrId::NONE))
    }
    /// A constant.
    pub(crate) fn constant(v: f64) -> Self {
        Source::Leaf(Leaf::Const(v))
    }
    /// The constant text `id`, for an operator to read.
    pub(crate) fn constant_text(id: StrId) -> Self {
        Source::Leaf(Leaf::ConstText(id))
    }
    /// A value the element cannot have, as `warned` explains: NaN.
    pub(crate) fn undefined(_: Warned) -> Self {
        Source::constant(f64::NAN)
    }
    /// A value not given (`NO_VALUE`), as a constant.
    pub(crate) fn absent() -> Self {
        Source::constant(NO_VALUE)
    }
    /// An aggregate over a collection ([`Flow::Aggregate`]).
    pub(crate) fn aggregate(a: Aggregate) -> Self {
        Source::Flow(Flow::Aggregate(a))
    }
    pub(crate) fn reference(p: RefId) -> Self {
        Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole)))
    }
    pub(crate) fn coord(p: RefId, j: usize) -> Self {
        Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Coord(byte(j)))))
    }
    /// How many coordinates `p` gives ([`Sel::Dims`]).
    pub(crate) fn dims(p: RefId) -> Self {
        Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Dims)))
    }
    /// The text of every cell `p` names, joined ([`Sel::Joined`]).
    pub(crate) fn joined(p: RefId) -> Self {
        Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Joined)))
    }
    pub(crate) fn item(p: RefId, i: usize, j: usize) -> Self {
        Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Item(byte(i), byte(j)))))
    }
    /// An alias of the element's own port.
    pub(crate) fn own(port: Port) -> Self {
        Source::Flow(Flow::Alias(Arg::Own(port)))
    }
    /// An alias of `arg`.
    pub(crate) fn alias(arg: Arg) -> Self {
        Source::Flow(Flow::Alias(arg))
    }
    /// Operator `op` over `args`.
    pub(crate) fn op(op: OpSpec, args: Vec<Arg>) -> Self {
        Source::Flow(Flow::op(op, args))
    }
    /// Operator over the element's own ports.
    pub(crate) fn computed(op: OpSpec, args: Vec<Port>) -> Self {
        Source::op(op, args.into_iter().map(Arg::Own).collect())
    }
    /// A type's [`PropFrom::Computed`] prop.
    pub(crate) fn from_def(op: OpSpec, args: &[ArgFrom]) -> Self {
        let arg = |&a: &ArgFrom| match a {
            ArgFrom::Prop(p) => Arg::Own(Port::table(p as usize)),
            ArgFrom::Const(k) => Arg::Const(k.value()),
        };
        Source::op(op, args.iter().map(arg).collect())
    }
    /// Operator over the element's own port `a` and the literal `k`.
    pub(crate) fn computed_k(op: OpSpec, a: Port, k: f64) -> Self {
        Source::op(op, vec![Arg::Own(a), Arg::Const(k)])
    }
    /// Head of a vector instruction over own ports; this port is output 0,
    /// the next `n_out - 1` ports are `VecOut`.
    pub(crate) fn vector(op: VecOp, args: Vec<Port>) -> Self {
        Source::computed(OpSpec::Vec(op), args)
    }
    /// The value of an operator over `expr` or, numerically, `numeric`
    /// ([`Flow::ValueOf`]).
    pub(crate) fn value_of(expr: Port, numeric: Port) -> Self {
        Source::Flow(Flow::ValueOf(expr, numeric))
    }
    /// An entry that is `expr` when the type pass types it math, else
    /// `numeric` ([`Flow::HeldOf`]).
    pub(crate) fn held_of(expr: Port, numeric: Port) -> Self {
        Source::Flow(Flow::HeldOf(expr, numeric))
    }
    /// `math` when the type pass types `by` math, else `numeric`
    /// ([`Flow::HeldBy`]).
    pub(crate) fn held_by(by: Port, math: Port, numeric: Port) -> Self {
        Source::Flow(Flow::HeldBy(by, math, numeric))
    }
    /// Whether it is the blank as a constant: what a list written in place
    /// of coordinates gives.
    pub(crate) fn is_blank_constant(&self) -> bool {
        matches!(self, Source::Leaf(Leaf::Const(v)) if crate::program::is_missing(*v))
    }

    /// A math cell when math text `id` is symbolic, else no value
    /// ([`Flow::MathHandle`]).
    pub(crate) fn math_handle(id: ExprId, post: Post) -> Self {
        Source::Flow(Flow::MathHandle(id, post))
    }
    /// A math cell from math text ([`Flow::SymExpr`]).
    pub(crate) fn sym_expr(id: ExprId, post: Post) -> Self {
        Source::Flow(Flow::SymExpr(id, post))
    }
    /// Math text ([`Flow::Math`]).
    pub(crate) fn math(id: ExprId) -> Self {
        Source::Flow(Flow::Math(id))
    }
}

/// The name a diagnostic gives port `pi` of an element of `component_type`
/// whose plan's ports are `props`: its table prop's; for a hidden port, the
/// first table prop whose source reads it (a `<number>`'s `value` for the
/// reference it evaluates); else `args`.
pub(crate) fn port_name(
    component_type: crate::components::ComponentType,
    props: &[Source],
    pi: usize,
) -> &'static str {
    let defs = component_type.prop_defs();
    if let Some(d) = defs.get(pi) {
        return d.name;
    }
    let reads = |source: &Source| match source {
        Source::Flow(Flow::Alias(Arg::Own(p))) | Source::Flow(Flow::VecOut(p, _)) => {
            p.index() == pi
        }
        Source::Flow(Flow::ValueOf(a, b) | Flow::HeldOf(a, b)) => {
            a.index() == pi || b.index() == pi
        }
        Source::Flow(Flow::HeldBy(a, b, c)) => {
            a.index() == pi || b.index() == pi || c.index() == pi
        }
        Source::Flow(Flow::Op(_, args)) => args
            .iter()
            .any(|a| matches!(a, Arg::Own(p) if p.index() == pi)),
        _ => false,
    };
    defs.iter()
        .zip(props)
        .find(|(_, source)| reads(source))
        .map_or("args", |(d, _)| d.name)
}

/// What holds an element: when each of its cells refuses requests
/// (ADR 0022). Each flag holds every port of the element but those it
/// spares (ADR 0087); none, it is held by nothing.
#[derive(Debug, Clone, Default)]
pub(crate) struct Hold(pub(crate) Vec<HoldBy>);

impl Hold {
    /// Whether nothing holds the element.
    pub(crate) fn is_off(&self) -> bool {
        self.0.is_empty()
    }
}

/// One flag that holds an element, and the table ports it spares.
#[derive(Debug, Clone)]
pub(crate) struct HoldBy {
    pub(crate) flag: HoldFlag,
    /// The element's table ports this flag does not hold: `fixed` its own
    /// flag, `fixLocation` the flags and settings beside the location.
    pub(crate) spares: Vec<u16>,
}

/// In a [`HoldBy`]'s spares: every port past the element's table too (a
/// value drawn at its anchor, whose `fixLocation` holds where it is drawn
/// alone).
pub(crate) const SPARES_PAST_TABLE: u16 = u16::MAX;

/// In a [`HoldBy`]'s spares with [`SPARES_PAST_TABLE`]: this and a port's
/// number, one past the table the flag holds after all (where a value is
/// from its anchor, kept as an echo).
pub(crate) const HOLDS_PAST_TABLE: u16 = 1 << 15;

/// Whether a flag whose spares are `spares` spares port `pi` of an element
/// whose table has `n_table` ports.
pub(crate) fn spared(spares: &[u16], n_table: usize, pi: usize) -> bool {
    spares.contains(&(pi as u16))
        || (pi >= n_table
            && spares.contains(&SPARES_PAST_TABLE)
            && !spares.contains(&(HOLDS_PAST_TABLE | pi as u16)))
}

/// What a hold reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum HoldFlag {
    /// Set always: a literal `fixed`.
    Always,
    /// The value this reference names (a graph's `fixAxes="$b"`).
    Ref(RefId),
    /// The element's own port: its `fixed` or `fixLocation` (ADR 0087).
    Own(Port),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{AggOp, Collection};

    /// Whether a plan gives a document constant is decided by its kind
    /// alone.
    #[test]
    fn document_constants_are_classed_by_kind() {
        let p = RefId::new(0);
        let expr = ExprId::new(0);
        let leaves = [
            (Leaf::Given(1.0, StrId::NONE), true),
            (Leaf::GivenText(None), true),
            (Leaf::GivenMath(None), true),
            (Leaf::Const(1.0), true),
            (Leaf::Scope(ScopeConst::IterIndex), false),
            (Leaf::Scope(ScopeConst::Draw), false),
            (Leaf::Scope(ScopeConst::SeedEntry(p, p)), false),
        ];
        for (leaf, document) in leaves {
            assert_eq!(
                Source::Leaf(leaf.clone()).gives_document_constant(),
                document,
                "{leaf:?}"
            );
        }
        let flows = [
            (Flow::Alias(Arg::Ref(p, Sel::Whole)), false),
            (
                Flow::op(OpSpec::Add, vec![Arg::Const(1.0), Arg::Const(2.0)]),
                false,
            ),
            (Flow::VecOut(Port::table(0), 1), false),
            (Flow::Math(expr), true),
            (Flow::Symbol(expr), true),
            (Flow::MathHandle(expr, Post::None), true),
            (Flow::MathValue(expr), true),
            (Flow::SymExpr(expr, Post::None), true),
            (Flow::MathWritten(expr, Post::None), true),
            (Flow::MathEntry(expr), true),
            (Flow::WrittenEntry(expr), true),
        ];
        for (flow, document) in flows {
            assert_eq!(
                Source::Flow(flow.clone()).gives_document_constant(),
                document,
                "{flow:?}"
            );
        }
        let one = Box::new(Source::constant(1.0));
        assert!(
            !Source::Specialize(ScopePred::FirstIteration, one.clone(), one)
                .gives_document_constant()
        );
        let credit = Aggregate {
            op: AggOp::Credit,
            over: Collection::ScoredItems,
        };
        assert!(!Source::aggregate(credit).gives_document_constant());
    }
}

/// An interval as an attribute writes one (`domain="[-4, $b)"`), read the
/// way the JavaScript core parses it into endpoints and closedness
/// (ADR 0049): no interval value, only its parts. An endpoint written as
/// infinity (`Infinity`, `-inf`, `∞`) is that number.
#[derive(Debug, Clone)]
pub(crate) struct IntervalAttr {
    /// The lower endpoint.
    pub(crate) lo: Source,
    /// The upper endpoint.
    pub(crate) hi: Source,
    /// Whether the lower end is closed (`[`).
    pub(crate) lo_closed: bool,
    /// Whether the upper end is closed (`]`).
    pub(crate) hi_closed: bool,
}
