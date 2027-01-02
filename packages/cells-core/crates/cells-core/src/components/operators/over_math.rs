//! What the operators over math share (ADR 0043): whether one is numeric
//! or symbolic ([`Kind`]), its operands as math, and the planner of the
//! one-input types.
//!
//! An operator over math has two ports beside its operands: `expr`, a math
//! cell when the element is symbolic (the engine's operator over the
//! operands, `post` applied), and `value`, its number: an `Evaluate` of
//! `expr` when the element is symbolic, else its operator over numbers in a
//! hidden port (`Flow::ValueOf`). Which it is the type pass decides once per
//! element: `expr` is math when one operand can be (`Flow::MathHandle` over
//! an `Expr::Operator` of the operands), or always (`forceSymbolic`,
//! `Flow::SymExpr`), or never (`forceNumeric`, no value).

use crate::compile::api::{
    ChildValue, ElemWiring, ExprId, Flow, GivenId, ListEntry, PlanCtx, Port, Source, ValueChildren,
    ValueKind, Wire,
};
use crate::components::{AttrDecl, AttrKind, ComponentType};
use crate::error::{Error, Result};
use crate::program::Post;

/// What decides whether an operator over math is numeric or symbolic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Its operands, by the type pass: symbolic when one can be math.
    ByOperands,
    /// `forceSymbolic`: symbolic, numbers and all.
    Symbolic,
    /// `forceNumeric`, or a type the current core computes only over
    /// numbers (`<median>`): numeric, a math operand no value.
    Numeric,
}

impl Kind {
    /// From `forceSymbolic` and `forceNumeric`; `forceNumeric` wins, as in
    /// the current core.
    pub(crate) fn forced(symbolic: bool, numeric: bool) -> Kind {
        match (symbolic, numeric) {
            (_, true) => Kind::Numeric,
            (true, false) => Kind::Symbolic,
            (false, false) => Kind::ByOperands,
        }
    }

    /// The `expr` port of an operator that is math `id` when symbolic (an
    /// operator expression, `PlanCtx::operator_expr`), `post` applied: a
    /// math cell when this kind and its operands make it symbolic, else no
    /// value.
    pub(crate) fn expr(self, id: Option<ExprId>, post: Post) -> Wire {
        match (self, id) {
            (Kind::Numeric, _) | (_, None) => Wire::absent(),
            (Kind::ByOperands, Some(id)) => Source::math_handle(id, post).into(),
            (Kind::Symbolic, Some(id)) => Source::sym_expr(id, post).into(),
        }
    }
}

/// Whether setting `decl` of a `ty` is a `simplify` its planner reads as
/// written, which a reference gives all the same: what it says is done to
/// the expression planned without it (`PlanCtx::done_while`).
pub(crate) fn simplifies_after(ty: ComponentType, decl: &AttrDecl) -> bool {
    decl.name == "simplify" && matches!(decl.kind, AttrKind::Text) && ty.expression_prop().is_some()
}

/// How an operator over math simplifies its expression, from its
/// `simplify` (read by [`simplify_of`]) and `expand`, as a `<math>`'s do.
pub(crate) fn simplify_post(simplify: crate::program::Simplify, expand: bool) -> Post {
    Post::normalized(simplify, expand)
}

/// `expr`, an operator's result, with its `simplify`, `expand`,
/// `createVectors` and `createIntervals` done to it after the operator,
/// as the current core's (`<convertSetToList simplify>{x+x, 2x}` is
/// `2 x, 2 x`); `expr` itself when it writes none of them.
pub(crate) fn done_after(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    expr: Wire,
    simplify: Option<&str>,
    expand: bool,
    shapes: (bool, bool),
) -> Wire {
    let post = simplify_post(simplify_of(ctx, simplify), expand).with_shapes(shapes.0, shapes.1);
    if post == Post::None {
        return expr;
    }
    let held = wiring.hidden_wire(expr);
    Wire::computed(
        crate::program::OpSpec::Sym(crate::program::SymKind::Normalize { post }),
        vec![held],
    )
}

/// Whether an operator writes `createVectors` or `createIntervals` on.
fn shapes_written(ctx: &PlanCtx<'_, '_>) -> (bool, bool) {
    let flag = |name: &str| {
        ctx.written_attr_text(name)
            .is_some_and(|s| !s.trim().eq_ignore_ascii_case("false"))
    };
    (flag("createVectors"), flag("createIntervals"))
}

/// An operator over a reference that may hold a number, which writes
/// `createVectors` or `createIntervals`: they are refused, as not taken
/// (a number its cell holds is no math to shape, #2866).
pub(super) fn refuse_shapes(ctx: &mut PlanCtx<'_, '_>) {
    let (vectors, intervals) = shapes_written(ctx);
    for (attr, on) in [("createVectors", vectors), ("createIntervals", intervals)] {
        if on {
            ctx.error_not_boxing(&Error::UnsupportedAttribute {
                tag: ctx.component_type().tag().into(),
                attr: attr.into(),
            });
        }
    }
}

/// An operator's expression as math text, with what is done to it.
pub(crate) type Held = (ExprId, Post);

/// The math an attribute written as `nodes` says (`assumptions`,
/// `valueOnBlank`), read as the element reads its own text: with `splitSymbols="false"`, `xy` is one symbol
/// (ATTRIBUTES-1.1, #4428).
pub(crate) fn attr_math(
    ctx: &mut PlanCtx<'_, '_>,
    nodes: &[crate::dast::NodeId],
) -> Result<ExprId> {
    let opts = operand_reading(ctx).unwrap_or_default();
    ctx.math_read_with(nodes, opts)
}

/// The `assumptions` (ADR 0102) of an element that is a math, no operator
/// (an interval, a matrix), as a `<math>`'s: its expression `expr`
/// simplified under them where it simplifies fully, as the current core
/// normalizes its value (`normalizeMathExpression`), and the
/// prop they read back as, what is written, else the blank, made only
/// where read (ADR 0127). `full` is its expression, with what is done to
/// it, where it simplifies fully: held as math, so it is symbolic then,
/// over numbers too.
pub(crate) fn assuming(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    assumptions: Option<&[crate::dast::NodeId]>,
    full: Option<Held>,
    expand: bool,
    expr: Wire,
) -> Result<(Wire, Wire)> {
    let assumed = match assumptions {
        Some(nodes) => Some(Source::sym_expr(attr_math(ctx, nodes)?, Post::None)),
        None => None,
    };
    let prop = match (&assumed, ctx.reads_prop("assumptions")) {
        (_, false) => Wire::absent(),
        (Some(a), true) => a.clone().into(),
        (None, true) => Wire::missing(),
    };
    let expr = match (assumed, full) {
        (Some(a), Some((id, post))) => {
            let held = wiring.hidden(Source::sym_expr(id, post));
            let a = wiring.hidden(a);
            Wire::computed(
                crate::program::OpSpec::Sym(crate::program::SymKind::SimplifyAssuming { expand }),
                vec![held, a],
            )
        }
        _ => expr,
    };
    Ok((expr, prop))
}

/// Whether `p` names whole a collection whose count only the run knows (a
/// repeat, a collect) or a list of as many live entries (ADR 0129).
pub(crate) fn names_live_items(ctx: &mut PlanCtx<'_, '_>, p: crate::compile::api::RefId) -> bool {
    ctx.items_count(p).is_some() || ctx.capped_items(p, 0).is_some()
}

/// The list of the items of `pieces`, an operator's operands with a
/// collection among them whose count only the run knows: each item of the
/// collection, and each other operand, is one (LISTS-2.5). So is each of a
/// value that is a list of its own (a `<convertSetToList>`'s, #4705). None
/// where no such collection is among them.
pub(crate) fn joined_items(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    pieces: &[ListEntry],
) -> Result<Option<Port>> {
    use crate::program::{OpSpec, SymKind};
    /// The most operands one join takes: a bit of its `lists` each.
    const JOINED: usize = 64;
    let live: Vec<bool> = pieces
        .iter()
        .map(|piece| {
            matches!(*piece, ListEntry::Ref(p) if names_live_items(ctx, p) || ctx.is_a_list_valued_math(p))
        })
        .collect();
    if !live.contains(&true) {
        return Ok(None);
    }
    if pieces.len() > JOINED * JOINED {
        return Err(Error::Unsupported(format!(
            "<{}> of more than {} operands, a collection among them",
            ctx.component_type().tag(),
            JOINED * JOINED
        )));
    }
    let read = operand_reading(ctx);
    let mut parts = Vec::with_capacity(pieces.len());
    for (piece, &live) in pieces.iter().zip(&live) {
        let id = entry_expr(ctx, piece)?;
        if let (Some(opts), false) = (&read, matches!(piece, ListEntry::Ref(_))) {
            ctx.read_as(id, opts.clone());
        }
        parts.push((wiring.hidden(Source::sym_expr(id, Post::None)), live));
    }
    let mut join = |parts: &[(Port, bool)]| {
        let lists = parts
            .iter()
            .enumerate()
            .fold(0, |bits, (k, &(_, live))| bits | u64::from(live) << k);
        wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::ListJoin {
                n: crate::limits::byte(parts.len()),
                lists,
                kinds: 0,
                writes: false,
            }),
            parts.iter().map(|&(p, _)| p).collect(),
        ))
    };
    let joined: Vec<(Port, bool)> = parts.chunks(JOINED).map(|c| (join(c), true)).collect();
    Ok(Some(match joined[..] {
        [(one, _)] => one,
        _ => join(&joined),
    }))
}

/// What an operator writes of its value, done to it after its reduction:
/// its `simplify` and its `expand`.
pub(crate) struct After {
    pub(crate) kind: Kind,
    pub(crate) simplify: crate::program::Simplify,
    pub(crate) expand: bool,
}

/// The `expr` and `value` of the reduction `op` of
/// `pieces`, operands with a collection among them whose count only the
/// run knows (`<sum>$r <number>6</number></sum>`): each of its items is
/// an operand (LISTS-2.5), so the operands are joined into the list of
/// them, which is reduced as one list value is (ADR 0063). None for other
/// operands. `population` is a variance's.
pub(crate) fn reduced_join(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    pieces: &[ListEntry],
    op: crate::program::Reduction,
    population: bool,
    after: &After,
) -> Result<Option<[Wire; 2]>> {
    use crate::program::{OpSpec, SymKind};
    // One repeat or collect alone is its value, reduced as it is; one
    // capped list is joined too, so that with no entries for now, a blank,
    // it holds none.
    match *pieces {
        [] => return Ok(None),
        [ListEntry::Ref(p)] if ctx.capped_items(p, 0).is_none() => return Ok(None),
        _ => {}
    }
    let Some(joined) = joined_items(ctx, wiring, pieces)? else {
        return Ok(None);
    };
    refuse_shapes(ctx);
    let post = reduce_post(op, population, simplify_post(after.simplify, after.expand));
    let reduced = Source::computed(OpSpec::Sym(SymKind::Normalize { post }), vec![joined]);
    let held = wiring.hidden(reduced);
    let expr = match after.kind {
        // Over numbers alone, as a median is: no expression to show.
        Kind::Numeric => Wire::absent(),
        _ => Wire::own(held),
    };
    let value = Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![held]);
    Ok(Some([expr, value]))
}

/// `value`: an `Evaluate` of `expr` when the element is symbolic, else
/// `numeric`, the operator over numbers, made a hidden port of `wiring`.
pub(crate) fn value(wiring: &mut ElemWiring, expr: Port, numeric: Wire) -> Wire {
    let numeric = wiring.hidden_wire(numeric);
    Source::value_of(expr, numeric).into()
}

/// The operands of an operator over its children as a list, as math, one
/// per entry its children contribute ([`PlanCtx::list_entries`], ADR 0041:
/// a list a reference or an element child names spliced into its
/// entries), in order, as `operands` makes a port of each: a text piece as
/// math text (a number's as written), a reference or an element child as
/// its leaf, math text with references as parsed.
pub(crate) fn operand_exprs(
    ctx: &mut PlanCtx<'_, '_>,
    entries: &[ListEntry],
) -> Result<Vec<ExprId>> {
    entries.iter().map(|entry| entry_expr(ctx, entry)).collect()
}

/// Whether an operator over math of type `ty` gives the math text in it
/// its `splitSymbols`, `functionSymbols` and `parseScientificNotation`
/// where that text writes none: its own text, its operands', the
/// `<math>`s and the operators of this kind written in it, as the
/// current core's maths fall back to their parent's
/// (`fallBackToParentStateVariable`). A `<math>` gives them to the maths
/// written in it too, but not its `format` (INHERITANCE-1.8, #3473), and
/// a list of maths and a matrix, its rows and its columns to those they
/// hold (#2986, #5364).
pub(crate) fn gives_math_read(ty: crate::components::ComponentType) -> bool {
    use crate::components::ComponentType as T;
    matches!(
        ty,
        T::Math
            | T::UntypedList
            | T::MathList
            | T::Matrix
            | T::MatrixRow
            | T::MatrixColumn
            | T::CappedMatrixRow
            | T::CappedMatrixColumn
            | T::Abs
            | T::Sign
            | T::Floor
            | T::Ceil
            | T::Round
            | T::SetSmallToZero
            | T::Sum
            | T::Product
            | T::Mean
            | T::Median
            | T::Min
            | T::Max
            | T::Mod
            | T::Gcd
            | T::Lcm
            | T::Count
            | T::Variance
            | T::StandardDeviation
    )
}

/// Whether `ty` is a tag that computes with maths, which has no
/// `functionSymbols` or `assumptions` in 0.8 (`removed-in-0.8.md`, #5898):
/// one written on it is an error there, and read by nothing.
pub(crate) fn computes_with_maths(ty: crate::components::ComponentType) -> bool {
    use crate::components::ComponentType as T;
    matches!(
        ty,
        T::Abs
            | T::Sign
            | T::Floor
            | T::Ceil
            | T::Round
            | T::SetSmallToZero
            | T::ClampNumber
            | T::WrapNumberPeriodic
            | T::ConvertSetToList
            | T::ExtractMath
            | T::Sum
            | T::Product
            | T::Mean
            | T::Median
            | T::Min
            | T::Max
            | T::Mod
            | T::Gcd
            | T::Lcm
            | T::Count
            | T::Variance
            | T::StandardDeviation
    )
}

/// Whether a `<math>` written in an element of type `ty` that writes no
/// `referencesAreFunctionSymbols` reads the element's (#2986), as the
/// current core's maths fall back to their parent's: the operators over
/// math, and the other types the current core makes maths of.
pub(crate) fn gives_function_refs(ty: crate::components::ComponentType) -> bool {
    use crate::components::ComponentType as T;
    gives_math_read(ty)
        || matches!(
            ty,
            T::ClampNumber
                | T::WrapNumberPeriodic
                | T::ConvertSetToList
                | T::ExtractMath
                | T::ArgMin
                | T::ArgMax
                | T::Evaluate
                | T::PeriodicSet
                | T::Matrix
        )
}

/// How an operator over a list of operands reads its text operands:
/// as its `splitSymbols`, `functionSymbols` and `parseScientificNotation`
/// say, which the current core's operand `<math>`s take from it (not its
/// `format`, which they don't). None when it writes none of them.
pub(crate) fn operand_reading(ctx: &PlanCtx<'_, '_>) -> Option<crate::sym::ParseOpts> {
    let text = |name: &str| ctx.operator_attr_text(name);
    let opts = crate::sym::ParseOpts {
        no_split: text("splitSymbols").is_some_and(|s| s.trim().eq_ignore_ascii_case("false")),
        function_symbols: text("functionSymbols").map(|s| {
            s.split(|c: char| c.is_whitespace() || c == ',')
                .filter(|f| !f.is_empty())
                .map(str::to_string)
                .collect()
        }),
        scientific: text("parseScientificNotation")
            .is_some_and(|s| !s.trim().eq_ignore_ascii_case("false")),
        ..Default::default()
    };
    (!opts.is_default()).then_some(opts)
}

/// `pieces`, an operator's operands, with each piece of text that
/// JavaScript's `Number` reads as a finite number written as that number
/// (`1E-15`, `0x1F`): the current core makes such text a `<number>`
/// operand, not math text, where `1E-15` would be `1 E - 15`.
pub(crate) fn number_texts(pieces: Vec<ListEntry>) -> Vec<ListEntry> {
    pieces
        .into_iter()
        .map(|piece| match piece {
            ListEntry::Text(k, text) if text.chars().any(char::is_alphabetic) => {
                match js_number(&text) {
                    Some(v) => ListEntry::Text(k, format!("{v}")),
                    None => ListEntry::Text(k, text),
                }
            }
            piece => piece,
        })
        .collect()
}

/// What JavaScript's `Number(text)` is, when it is finite: decimal text
/// with an exponent, or an unsigned `0x`, `0o` or `0b` integer.
fn js_number(text: &str) -> Option<f64> {
    let t = text.trim();
    let radix = |prefix: [&str; 2], radix| {
        prefix
            .iter()
            .find_map(|p| t.strip_prefix(p))
            .and_then(|digits| u64::from_str_radix(digits, radix).ok())
            .map(|v| v as f64)
    };
    if let Some(v) = radix(["0x", "0X"], 16)
        .or_else(|| radix(["0o", "0O"], 8))
        .or_else(|| radix(["0b", "0B"], 2))
    {
        return Some(v);
    }
    // Rust reads `inf` and `nan` too, which are no finite number.
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// One entry of an operator's operands as math; text that is no math, not
/// even half an expression, is refused.
pub(crate) fn entry_expr(ctx: &mut PlanCtx<'_, '_>, entry: &ListEntry) -> Result<ExprId> {
    // A boolean is no math: a blank in its place, as in a list of maths
    // (LISTS-2.5, #4234). The numbers' operands warn of it.
    let blank = ListEntry::Text(0, String::new());
    if let ListEntry::Ref(p) = *entry {
        ctx.refuse_label_item(p)?;
    }
    let read = match ctx.entry_kind(entry) {
        Some(ValueKind::Boolean) => &blank,
        // Nor is a label (#4976).
        _ if matches!(*entry, ListEntry::Ref(p) if ctx.blank_label(p)) => &blank,
        _ => entry,
    };
    let id = match ctx.entry_math(read) {
        None if ctx.brackets_ignored(None) => ctx.entry_math(&blank),
        // Half an expression keeps its blank, with a warning (LISTS-1.6).
        None if let ListEntry::Text(_, text) = entry => ctx.half_expression(text),
        id => id,
    };
    id.ok_or_else(|| match entry {
        ListEntry::Text(_, text) => Error::BadMath {
            text: text.clone(),
            reason: format!(
                "an operand of <{}> that is no math",
                ctx.component_type().tag()
            ),
        },
        _ => unreachable!("a reference or math text is math"),
    })
}

/// The one reference an operator's operands are, when they are that
/// reference alone and it may name a math value (ADR 0063): its value's
/// entries, read as a list's, are the operands, reduced inside the value
/// (`Post::Reduce`) where the operator is symbolic. With `known`, only a
/// reference the records show is math (a `<count>`'s or a `<median>`'s,
/// read numerically otherwise).
pub(crate) fn one_value(
    ctx: &PlanCtx<'_, '_>,
    entries: &[ListEntry],
    known: bool,
) -> Option<crate::compile::api::RefId> {
    let [entry @ ListEntry::Ref(p)] = entries else {
        return None;
    };
    match ctx.entry_kind(entry) {
        Some(ValueKind::Math) => Some(*p),
        // A point's coordinates as a list (`$r[2].a.xs`), not the point.
        Some(ValueKind::Point) if !known && ctx.ref_list_parts(*p) => Some(*p),
        None if !known => Some(*p),
        _ => None,
    }
}

/// The reduction `op` of the entries of the value reference `p` names
/// (ADR 0063), a math cell: the reference as a leaf, a number made one,
/// reduced inside the value; `population` a variance's.
pub(crate) fn reduced_value(
    ctx: &mut PlanCtx<'_, '_>,
    p: crate::compile::api::RefId,
    op: crate::program::Reduction,
    population: bool,
) -> Source {
    let id = ctx
        .entry_math(&ListEntry::Ref(p))
        .expect("a reference is math");
    Source::sym_expr(id, reduce_post(op, population, Post::None))
}

/// `post`, a simplify and expand of an operator over math, after the
/// reduction `op` of the entries of its one value (ADR 0063).
pub(crate) fn reduce_post(op: crate::program::Reduction, population: bool, post: Post) -> Post {
    let (simplify, expand) = post.simplify_expand();
    Post::Reduce {
        op,
        population,
        simplify,
        expand,
    }
}

/// `post` of an operator over operands `args` of kind `kind`: where the
/// type pass may type it symbolic only by what its references hold
/// (every operand a number as written or a reference's leaf), the number
/// when they hold numbers as it runs, else `post` (ADR 0095: it is the
/// job of a `<sum>` to sum the numbers). `forceSymbolic` keeps `post`.
pub(crate) fn numbers_post(ctx: &PlanCtx<'_, '_>, kind: Kind, args: &[ExprId], post: Post) -> Post {
    if kind != Kind::ByOperands || !args.iter().all(|&id| ctx.may_be_number(id)) {
        return post;
    }
    let (simplify, expand) = post.simplify_expand();
    Post::NumberOverNumbers { simplify, expand }
}

/// What [`one_input`] gives: its operand, its `expr`, the expression and
/// post it is made of, and whether the operand may hold a number and is
/// one as written.
type OneInput = (Wire, Wire, Option<Held>, (bool, bool));

/// A one-input operator over math: its operand, the children read as a
/// value (a literal is given, state a request may write), and its `expr`,
/// the engine's `post` of them when they can be math; with no `post`, the
/// operator is numeric. Blank children are no value; an element among
/// them is refused. Last, whether the operand may hold a number
/// ([`PlanCtx::may_be_number`]), and whether it is one as written.
fn one_input(
    ctx: &mut PlanCtx<'_, '_>,
    children: &ValueChildren,
    post: Option<Post>,
) -> Result<OneInput> {
    if let Some(tag) = &children.element {
        return Err(Error::Unsupported(format!(
            "a <{tag}> inside a <{}>",
            ctx.component_type().tag()
        )));
    }
    // Nothing is the blank, kept in the operator's math (`|＿|`,
    // VALUES-2.3); no value where the operator is over numbers alone.
    if matches!(children.value, ChildValue::Blank) && post.is_none() {
        return Ok((Wire::absent(), Wire::absent(), None, (false, false)));
    }
    let read = match children.value {
        ChildValue::Blank => Some(crate::sym::ParseOpts::default()),
        _ => reading(ctx, &children.nodes),
    };
    // One value, as a `<math>`'s own text: a list outside brackets is the
    // blank, with a warning (LISTS-1.7).
    // A reference to a list, with an operator over math: the list, which
    // the operator applies to each entry of (LISTS-1.9).
    let listed = match children.value {
        ChildValue::Reference(p) if post.is_some() && ctx.is_a_list_given(p) => {
            listed_operand(ctx, p)
        }
        _ => None,
    };
    // A label or a boolean is no number: a type mix, the blank in its place
    // (VALUES-1.4, REFERENCES-2.2, #4976).
    let mixed = match children.value {
        ChildValue::Reference(p) if ctx.ref_kind(p) == Some(ValueKind::Boolean) => {
            let message = ctx.boolean_as_number(p);
            ctx.type_mix(Some(p), &message);
            true
        }
        ChildValue::Reference(p) => ctx.blank_label(p),
        _ => false,
    };
    let source = ctx.reading_one_value(|ctx| -> Result<Source> {
        if let Some(whole) = listed {
            return Ok(Source::Flow(Flow::Math(whole)));
        }
        if mixed {
            let blank = ctx.math_read_with(&[], crate::sym::ParseOpts::default())?;
            return Ok(Source::math(blank));
        }
        Ok(match children.value {
            // Text read as a `<math>`'s own text is, with the element's
            // `format`, `splitSymbols`, `functionSymbols`,
            // `parseScientificNotation` and `referencesAreFunctionSymbols`
            // (the current core's operators are maths). Text that does not
            // parse so is read as it is unwritten, which says why.
            ChildValue::Text { .. } | ChildValue::Math | ChildValue::Blank
                if children.element.is_none() =>
            {
                match read.map(|opts| ctx.math_read_with(&children.nodes, opts)) {
                    Some(Ok(id)) => Source::math(id),
                    _ => ctx.value_of(children)?,
                }
            }
            _ => ctx.value_of(children)?,
        })
    })?;
    let mut number = (false, false);
    let (expr, symbolic) = match post {
        Some(post) => {
            // Spelled as its operand, so read as the operand is.
            let id = ctx.operand_expr(&source).map(|operand| {
                number = (ctx.may_be_number(operand), ctx.math_shape(operand).0);
                // A list stays one, outside brackets (LISTS-1.9).
                let id = ctx.operator_expr(&[operand], |texts| match listed {
                    Some(_) => texts[0]
                        .strip_prefix('(')
                        .and_then(|t| t.strip_suffix(')'))
                        .unwrap_or(&texts[0])
                        .to_string(),
                    None => texts[0].clone(),
                });
                ctx.read_as_operand(id, operand);
                id
            });
            // A blank in an expression is math, whatever is around it.
            let kind = match id {
                // A list is no number.
                Some(_) if listed.is_some() => Kind::Symbolic,
                Some(id) if ctx.around_nothing(id) => Kind::Symbolic,
                _ => Kind::ByOperands,
            };
            (kind.expr(id, post), id.map(|id| (id, post)))
        }
        None => (Wire::absent(), None),
    };
    Ok((
        Wire::scalar(source, GivenId::Children(0)),
        expr,
        symbolic,
        number,
    ))
}

/// The list reference `p` names, of entries fixed at the load, as the math
/// of its entries joined (`a, b, c`), which the engine reads as a list:
/// an operator on one value applies to each (LISTS-1.9). None for a list
/// of a live count, or an entry that holds no math.
fn listed_operand(ctx: &mut PlanCtx<'_, '_>, p: crate::compile::api::RefId) -> Option<ExprId> {
    let entries = ctx.reference_entries(p)?;
    if entries.is_empty() {
        return None;
    }
    let mut ids = Vec::with_capacity(entries.len());
    for entry in &entries {
        let ListEntry::Ref(q) = entry else {
            return None;
        };
        if !matches!(
            ctx.entry_kind(entry),
            Some(ValueKind::Math | ValueKind::Number)
        ) {
            return None;
        }
        ids.push(ctx.operand_expr(&Source::reference(*q))?);
    }
    Some(ctx.operator_expr(&ids, |texts| texts.join(", ")))
}

/// How far an operator over math simplifies its value, from its
/// `simplify` as written, as a `<math>`'s (ADR 0095): not when not
/// written. A keyword it does not take is an error at it, read as not
/// written (DIAGNOSTICS-2.8).
pub(crate) fn simplify_of(
    ctx: &mut PlanCtx<'_, '_>,
    text: Option<&str>,
) -> crate::program::Simplify {
    use crate::program::Simplify;
    let Some(text) = text else {
        return Simplify::None;
    };
    crate::program::simplify_level(text).unwrap_or_else(|| {
        ctx.error_not_boxing(&Error::BadKeyword {
            attr: "simplify".into(),
            text: text.trim().into(),
            allowed: "none, full, numbers, numbersPreserveOrder, normalizeOrder".into(),
        });
        Simplify::None
    })
}

/// How an operator over math reads its text, `nodes`, from the literal
/// attributes a `<math>` reads it by (`Outline::math_read`), and the
/// references its `referencesAreFunctionSymbols` names; none when it
/// writes none of them, read then as any value is.
pub(crate) fn reading(
    ctx: &PlanCtx<'_, '_>,
    nodes: &[crate::dast::NodeId],
) -> Option<crate::sym::ParseOpts> {
    // Its `format` as written; the rest as written, else as an operator
    // it is written in says.
    let text = |name: &str| ctx.operator_attr_text(name);
    let opts = crate::sym::ParseOpts {
        // No attribute of a `<wrapNumberPeriodic>` (#5898).
        latex: ctx.component_type() != crate::components::ComponentType::WrapNumberPeriodic
            && ctx
                .written_attr_text("format")
                .is_some_and(|f| f.trim().eq_ignore_ascii_case("latex")),
        no_split: text("splitSymbols").is_some_and(|s| s.trim().eq_ignore_ascii_case("false")),
        function_symbols: text("functionSymbols").map(|s| {
            s.split(|c: char| c.is_whitespace() || c == ',')
                .filter(|f| !f.is_empty())
                .map(str::to_string)
                .collect()
        }),
        scientific: text("parseScientificNotation")
            .is_some_and(|s| !s.trim().eq_ignore_ascii_case("false")),
        ref_functions: ctx.ref_function_symbols(nodes),
        ..Default::default()
    };
    (!opts.is_default()).then_some(opts)
}

/// The wiring of a one-input operator over math whose public ports
/// include `operand` and `expr`, at `at`, and `value`: `value` is
/// `numeric`, the operator over numbers of the operand's port, or an
/// `Evaluate` of the engine's `post` of the operand (none: numeric only).
/// `public` sets the type's `Props` from the operand, the `expr` and the
/// `value`, in that order.
pub(crate) fn plan_one_input(
    ctx: &mut PlanCtx<'_, '_>,
    children: &ValueChildren,
    at: [Port; 2],
    numeric: impl FnOnce(Port) -> Wire,
    post: Option<Post>,
    public: impl FnOnce(&mut ElemWiring, [Wire; 3]),
) -> Result<ElemWiring> {
    let [operand_at, expr_at] = at;
    let (operand, expr, symbolic, number) = one_input(ctx, children, post)?;
    let mut wiring = ElemWiring::of(ctx.component_type());
    // An abs holds the expression written in it, or the math a reference in
    // it names, and its bars are put around that: a value written to it is
    // its content (abs.write-back, #5994, #5995).
    let held = match children.value {
        ChildValue::Text { .. } | ChildValue::Math
            if number == (false, false) && ctx.literal_text(&children.nodes).is_some() =>
        {
            symbolic.map(|(id, _)| {
                let written = Source::math_handle(id, Post::None);
                Wire::given_as(GivenId::Children(1), written)
            })
        }
        ChildValue::Reference(p) if ctx.ref_kind(p) == Some(ValueKind::Math) => {
            symbolic.map(|(id, _)| Source::sym_expr(id, Post::None).into())
        }
        _ => None,
    };
    let expr = match (symbolic, held) {
        (Some((_, post)), Some(held)) if crate::sym::math_ops::is_abs(post) => {
            let held = wiring.hidden_wire(held);
            Wire::computed(
                crate::program::OpSpec::Sym(crate::program::SymKind::Normalize { post }),
                vec![held],
            )
        }
        _ => expr,
    };
    // Its value's tuples made vectors, its pairs intervals, after the
    // operator, as the current core's (#2866): where it is math, its
    // operand no number (a number holds no tuple, so a literal one takes
    // none), and refused over a reference that may hold one.
    let expr = match (symbolic, number) {
        (Some(_), (false, _)) => {
            let shapes = shapes_written(ctx);
            done_after(ctx, &mut wiring, expr, None, false, shapes)
        }
        (Some(_), (true, false)) => {
            refuse_shapes(ctx);
            expr
        }
        _ => expr,
    };
    let value = value(&mut wiring, expr_at, numeric(operand_at));
    public(&mut wiring, [operand, expr, value]);
    Ok(wiring)
}
