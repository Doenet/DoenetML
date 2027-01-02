//! A list over a math value (ADR 0063): a `<mathList>`, `<numberList>` or
//! `<pointList>` whose content is one reference to a math value
//! (`<mathList>$mi</mathList>`, `<pointList extend="$f.minima"/>`), its
//! count following the value. Outlining settles it once names resolve
//! (`settle_over_values`), and it is a repeat-like type (ADR 0041, step
//! 4): its count, `numComponents`, a structural cell, and its entries one
//! item per iteration, entry `k` of the value read as a list's
//! (`SymKind::ListItem`): a list's item, else the value itself.

use crate::compile::api::*;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::program::{Post, SymKind};

use super::list::{Joined, joined_op};
use super::math_value;
use crate::components::ComponentType;

/// The table the three share: the value as a math cell and how many
/// entries it holds.
macro_rules! over_value {
    (
        $(#[$doc:meta])*
        $module:ident: $tag:literal, item: $itty:ident ($itfn:path) $(, flags: [$($flag:ident),*])?
    ) => {
        pub(crate) mod $module {
            use super::*;

            component! {
                $(#[$doc])*
                tags: [$tag],
                flags: [internal, copyable $($(, $flag)*)?],
                // A bare reference reads as the value the list is over,
                // the entries' aggregate (ADR 0041, decision 5).
                reads_as: Math,
                structure: Repeat { count: numComponents },
                item: $itty($itfn),
                // Made where a reference stands (`$f.maxima` in a graph),
                // it extends the reference, its one child.
                extend_value: Children,
                default_prop: expr,
                props {
                    // The value the list is over, a math cell.
                    expr: by_planner,
                    // Its number, where it is one.
                    value: computed(OpSpec::Sym(SymKind::Evaluate), [expr]),
                    // How many entries it holds, read as a list's.
                    numComponents: by_planner { rendered },
                    // A vector list's: each entry's tail where that entry
                    // is a vector's, the blank for one of its own (#4850).
                    tails: by_planner { unnamed },
                    // Shown or not, a display setting (ADR 0071).
                    hide: display,
                    // How its entries are shown (ADR 0071); no reference names
                    // one of them.
                    displayDigits: display { unnamed },
                    displayDecimals: display { unnamed },
                    displaySmallAsZero: display { unnamed },
                    padZeros: display { unnamed },
                    avoidScientificNotation: display { unnamed },
                    displayBlanks: display { unnamed },
                }
                alternate_names {
                    numPoints: numComponents,
                    numItems: numComponents,
                    numVectors: numComponents,
                }
                // Whether a renderer shows the entries separated by commas.
                presentation { asList }
                attributes {
                    extend: Ref,
                    // At most this many items: more are not shown, and a
                    // write of more snaps back (ACTIONS-1.4).
                    maxNumber: Literal(f64::INFINITY),
                }
                children: List,
                planner: Plan(plan),
            }

            /// Its value and its count ([`plan_over`]).
            fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
                let attrs = Attrs::of(ctx.record());
                let at = Props::PORTS;
                let mut wiring = ElemWiring::of(ctx.component_type());
                let max = attrs.maxNumber?;
                // A copy of a list of its own pieces: a list of its own, of
                // those pieces (#4106), not the source's value.
                let (extend, children) = match ctx.copied_list_pieces() {
                    Some(pieces) => (None, pieces?),
                    None => match ctx.linked_list() {
                        Some(p) => (Some(p), Vec::new()),
                        None => (attrs.extend, attrs.children.to_vec()),
                    },
                };
                let (expr, count, tails) =
                    plan_over(ctx, &mut wiring, extend, &children, at.expr, max)?;
                wiring.set_planned(Planned {
                    expr,
                    numComponents: count,
                    tails,
                });
                Ok(wiring)
            }

            /// The position of its value, for its item.
            pub(super) const VALUE: Port = Props::PORTS.expr;
            /// The position of its entries' tails, for its item: a vector
            /// list's alone reads it.
            #[allow(dead_code)]
            pub(super) const TAILS: Port = Props::PORTS.tails;
        }
    };
}

over_value! {
    /// `<mathList>` over a math value: one math value per entry.
    math_list: "mathList", item: MathValue(math_item)
}

over_value! {
    /// `<numberList>` over a math value: one number per entry, the
    /// entry's expression evaluated.
    number_list: "numberList", item: Number(number_item)
}

over_value! {
    /// `<pointList>` over a math value: one point per entry, its
    /// coordinates the entry's first two entries, evaluated (a function's
    /// extrema, each `(x, f(x))`).
    point_list: "pointList", item: Point(point_item), flags: [located]
}

/// The value a list over a math value reads, by the one reference its
/// content is (`extend`, else its one child reference), as a math cell (a
/// number made one), and its count, the value's entries read as a list's
/// (`SymKind::ListCount`). `value` is the port the value goes in.
fn plan_over(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    extend: Option<RefId>,
    children: &[ListPiece],
    value: Port,
    max: f64,
) -> Result<(Wire, Wire, Wire)> {
    // A copy's `maxNumber` is its source's, unless it writes its own.
    let max = match ctx.held_copy() {
        Some(p) if max == f64::INFINITY => ctx.copied_max_number(p).unwrap_or(max),
        _ => max,
    };
    // The value read through `maxNumber` (ACTIONS-1.4): at most that many
    // items shown, and a write of more dropped.
    let max = if max.is_finite() && max >= 0.0 {
        max.min(f64::from(u32::MAX - 1)) as u32
    } else {
        u32::MAX
    };
    // A list of numbers holds what its items evaluate to: a `<sum>` of one
    // written `1+1 2+1` is 5.
    let numbers = ctx.component_type() == crate::components::ComponentType::OverValueNumberList;
    let capped = |wiring: &mut ElemWiring, wire: Wire| -> Wire {
        if max == u32::MAX && !numbers {
            return wire.source.into();
        }
        // A given list in a hidden port keeps its given id, so a write to
        // it is saved and comes back (#4112).
        let base = wiring.hidden_wire(wire);
        Wire::computed(
            OpSpec::Sym(SymKind::ListAtMost { max, numbers }),
            vec![base],
        )
    };
    // Each point of a shape whose dimension is a value's a piece (ADR 0137).
    let mut pieces = Vec::new();
    let mut spliced = false;
    for piece in (extend.map(ListPiece::Reference).as_ref().into_iter()).chain(children) {
        match piece {
            ListPiece::Reference(p) if let Some(points) = ctx.live_shape_points(*p) => {
                spliced = true;
                pieces.extend(points.into_iter().map(ListPiece::Reference));
            }
            // A list of points whole among points of another dimension, each
            // of its entries one (#4971), and so of a sequence written there
            // (#5126).
            ListPiece::Reference(p) | ListPiece::Element(p)
                if matches!(
                    ctx.component_type(),
                    ComponentType::OverValuePointList | ComponentType::OverValueVectorList
                ) && ctx.is_a_list_given(*p)
                    && let Some(entries) = ctx.reference_entries(*p)
                    && let Some(refs) = (entries.iter())
                        .map(|e| match e {
                            ListEntry::Ref(q) => Some(*q),
                            _ => None,
                        })
                        .collect::<Option<Vec<_>>>() =>
            {
                spliced = true;
                pieces.extend(refs.into_iter().map(ListPiece::Reference));
            }
            // One cut out of brackets that don't match is a blank
            // (LISTS-1.6, #4389).
            piece if piece.cut_out_of_brackets() => {
                spliced = true;
                pieces.push(ListPiece::Text("\u{ff3f}".into()));
            }
            piece => pieces.push(piece.clone()),
        }
    }
    let (extend, children) = match spliced {
        true => (None, &pieces[..]),
        false => (extend, children),
    };
    // A copy of a list with components written in it holds its clones of
    // them (#4438), so it is a list of its pieces.
    let extend = extend.filter(|_| children.is_empty());
    // A copy of a list of its own text is that text written again
    // (COPIES-1.1), however it was written to since: its pieces, below.
    let written = match ctx.held_copy() {
        Some(p) if children.is_empty() => ctx.written_list_text(p),
        _ => None,
    };
    let (extend, children) = match &written {
        Some(pieces) => (None, &pieces[..]),
        None => (extend, children),
    };
    if let Some(p) = ctx.held_copy().filter(|_| written.is_none()) {
        let list = match whole_list(ctx, wiring, p) {
            Some(list) => list,
            None => Source::sym_expr(
                ctx.entry_math(&ListEntry::Ref(p)).expect("a list is math"),
                Post::None,
            ),
        };
        let held = held(wiring, list);
        // Pieces written in a copy of a list of points, one of them of
        // another dimension: entries after the source's, held as they are
        // (LISTS-2.10, #4971).
        if !children.is_empty()
            && matches!(
                ctx.component_type(),
                ComponentType::OverValuePointList | ComponentType::OverValueVectorList
            )
        {
            let held = wiring.hidden_wire(held);
            let mut parts = vec![Joined::Value(Source::Flow(Flow::Alias(
                crate::compile::ir::Arg::Own(held),
            )))];
            for piece in children {
                parts.extend(
                    ctx.list_entries(vec![piece.clone()], f64::INFINITY)?
                        .into_iter()
                        .map(Joined::Entry),
                );
            }
            let list = joined_op(ctx, wiring, parts, false)?;
            ctx.piece_rows(children);
            return Ok((
                capped(wiring, list),
                Wire::computed(OpSpec::Sym(SymKind::ListCount), vec![value]),
                Wire::missing(),
            ));
        }
        return Ok((
            capped(wiring, held),
            Wire::computed(OpSpec::Sym(SymKind::ListCount), vec![value]),
            Wire::missing(),
        ));
    }
    let p = match (extend, children) {
        (Some(p), []) => p,
        // A point alone is one entry, below.
        (None, [ListPiece::Reference(p) | ListPiece::Element(p)])
            if !spliced && ctx.ref_kind(*p) != Some(ValueKind::Point) =>
        {
            // Its items are that one's, each hidden with it (LISTS-1.5).
            ctx.piece_rows(children);
            *p
        }
        // A list of its own pieces, written as a whole (ACTIONS-1.4): the
        // list of them, an essential math cell a write changes, any count.
        (None, pieces) if pieces.iter().all(|x| matches!(x, ListPiece::Text(_))) => {
            let text: Vec<String> = pieces
                .iter()
                .map(|x| match x {
                    ListPiece::Text(t) => pair_given(ctx, t).unwrap_or_else(|| t.clone()),
                    _ => unreachable!("checked above"),
                })
                .collect();
            let tree = if text.is_empty() {
                None
            } else {
                Some(
                    crate::sym::Engine::new()
                        .parse_given(&text.join(", "))
                        .map_err(|reason| Error::BadMath {
                            text: text.join(", "),
                            reason,
                        })?,
                )
            };
            // No pieces: the empty list, no entry (ACTIONS-1.4), where a
            // blank math would be one blank entry.
            let tree = tree.unwrap_or(crate::sym::Tree::Shape(crate::sym::Shape::List, vec![]));
            return Ok((
                capped(wiring, Wire::given_math(GivenId::Children(0), Some(tree))),
                Wire::computed(OpSpec::Sym(SymKind::ListCount), vec![value]),
                Wire::missing(),
            ));
        }
        // Items among which is a list written whole (`$e 5`): the list they
        // join to, that list its items, a write of as many as it holds
        // written to each (LISTS-2.4, ACTIONS-1.4).
        (None, pieces)
            if !matches!(
                ctx.component_type(),
                ComponentType::OverValuePointList | ComponentType::OverValueVectorList
            ) =>
        {
            let mut parts = Vec::with_capacity(pieces.len());
            for (k, piece) in pieces.iter().enumerate() {
                let p = match piece {
                    ListPiece::Reference(p) | ListPiece::Element(p) => Some(*p),
                    _ => None,
                };
                match p {
                    Some(p) if let Some(list) = whole_list(ctx, wiring, p) => {
                        parts.push(Joined::Value(list));
                    }
                    // A cell of its own, which a write of its entry sets.
                    None if let ListPiece::Text(text) = piece
                        && let Ok(tree) = crate::sym::Engine::new().parse_given(text) =>
                    {
                        parts.push(Joined::Given(Wire::given_math(
                            GivenId::Children(k as u32),
                            Some(tree),
                        )));
                    }
                    _ => parts.extend(
                        ctx.list_entries(vec![piece.clone()], f64::INFINITY)?
                            .into_iter()
                            .map(Joined::Entry),
                    ),
                }
            }
            let list = joined_op(ctx, wiring, parts, true)?;
            ctx.piece_rows(pieces);
            return Ok((
                capped(wiring, list),
                Wire::computed(OpSpec::Sym(SymKind::ListCount), vec![value]),
                Wire::missing(),
            ));
        }
        // One of them a list as long as a value makes it, a sequence of a
        // live `length` (#5126) or a list input's points: the list they
        // join to.
        (_, pieces)
            if pieces.iter().any(|piece| {
                matches!(piece, ListPiece::Reference(p) | ListPiece::Element(p)
                    if live_sequence(ctx, *p))
            }) =>
        {
            let mut parts = Vec::with_capacity(pieces.len());
            for piece in pieces {
                match piece {
                    ListPiece::Reference(p) | ListPiece::Element(p) if live_sequence(ctx, *p) => {
                        let list = match whole_list(ctx, wiring, *p) {
                            Some(list) => list,
                            None => Source::sym_expr(
                                ctx.entry_math(&ListEntry::Ref(*p))
                                    .expect("a reference is math"),
                                Post::None,
                            ),
                        };
                        parts.push(Joined::Value(list));
                    }
                    _ => parts.extend(
                        ctx.list_entries(vec![piece.clone()], f64::INFINITY)?
                            .into_iter()
                            .map(Joined::Entry),
                    ),
                }
            }
            let list = joined_op(ctx, wiring, parts, false)?;
            ctx.piece_rows(pieces);
            return Ok((
                capped(wiring, list),
                Wire::computed(OpSpec::Sym(SymKind::ListCount), vec![value]),
                Wire::missing(),
            ));
        }
        // Pieces and references to points, one of them of another dimension
        // than two (#2989): the list of them, each written where it is read.
        (_, pieces) => {
            // Each a cell of its own, which a write of its entry sets: a
            // piece of text a given math, a reference what it names.
            let mut inputs = vec![wiring.hidden(Source::constant(pieces.len() as f64))];
            for (k, piece) in pieces.iter().enumerate() {
                let entry = match piece {
                    // A sum of pairs (`(1,2)+(1,1)`) is the pair it gives.
                    ListPiece::Text(text)
                        if crate::compile::tuple_dims(text).is_none()
                            && let Ok(points) = ctx.point_entries(vec![piece.clone()], 1.0)
                            && let [GivenPoint::Tuple(xy)] = &points[..] =>
                    {
                        let one = wiring.hidden(Source::constant(1.0));
                        let [x, y] = xy.clone().map(|c| wiring.hidden(c));
                        let pair = SymKind::LiveList {
                            n: 1,
                            width: 2,
                            bracket: crate::sym::Bracketed::None,
                            kinds: 0,
                        };
                        Wire::computed(OpSpec::Sym(pair), vec![one, x, y])
                    }
                    ListPiece::Text(text) => {
                        let tree =
                            crate::sym::Engine::new()
                                .parse_given(text)
                                .map_err(|reason| Error::BadMath {
                                    text: text.clone(),
                                    reason,
                                })?;
                        Wire::given_math(GivenId::Children(k as u32), Some(tree))
                    }
                    ListPiece::Reference(p) | ListPiece::Element(p) => {
                        // What has no value a point reads (a boolean) is the
                        // blank, with its warning, as the list reads it.
                        let p = match ctx.point_entries(vec![piece.clone()], 1.0).as_deref() {
                            Ok([GivenPoint::Ref(q)]) => *q,
                            _ => *p,
                        };
                        let p = ctx.point_math(p).unwrap_or(p);
                        let id = ctx
                            .entry_math(&ListEntry::Ref(p))
                            .expect("a reference is math");
                        Source::sym_expr(id, Post::None).into()
                    }
                    // Arithmetic over references, one coordinate (`$a+1`).
                    ListPiece::Math(_) => {
                        let entries = ctx.list_entries(vec![piece.clone()], f64::INFINITY)?;
                        let id = entries.first().and_then(|e| ctx.entry_math(e));
                        let id = id.expect("arithmetic is math");
                        let math = wiring.hidden(Source::sym_expr(id, Post::None));
                        Wire::computed(OpSpec::Sym(SymKind::Coordinate), vec![math])
                    }
                };
                inputs.push(wiring.hidden_wire(entry));
            }
            if inputs.len() > crate::limits::MAX_VEC_IN {
                return Err(Error::Unsupported(format!(
                    "a list of more than {} points, one of them of other than two coordinates",
                    crate::limits::MAX_VEC_IN - 1
                )));
            }
            let list = SymKind::LiveList {
                n: crate::limits::two_bytes(pieces.len()),
                width: 1,
                bracket: crate::sym::Bracketed::None,
                kinds: 0,
            };
            let tails = vector_tails(ctx, wiring, pieces)?;
            return Ok((
                capped(wiring, Wire::computed(OpSpec::Sym(list), inputs)),
                // Each piece is one point, so the count is theirs.
                Wire::constant(f64::from(max).min(pieces.len() as f64)),
                tails,
            ));
        }
    };
    let list = match whole_list(ctx, wiring, p) {
        // A sequence by an index (`$r[$n].s`), which may name nothing: one
        // blank entry then, as beside other items (LISTS-2.5). What a write
        // gives another count to (a list input) is read as it is: a join
        // takes none.
        Some(list)
            if ctx.may_be_missing(p)
                && !ctx.shows_nothing_at_times(p)
                && ctx.ref_elem_type(p).is_some_and(|ty| ty.is_sequence()) =>
        {
            joined_op(ctx, wiring, vec![Joined::Value(list)], true)?
        }
        // By a name in cases, one blank while none is shown, and written
        // whole.
        Some(list) if ctx.case_list_is_nothing(p) == Some(false) => {
            // Not of the list, which a write would then reach twice.
            let nothing = Joined::Value(Source::constant(crate::program::MISSING));
            let blank = joined_op(ctx, wiring, vec![nothing], true)?;
            let list = wiring.hidden(list);
            let blank = wiring.hidden_wire(blank);
            let no = wiring.hidden(Source::constant(0.0));
            Wire::computed(OpSpec::Sym(SymKind::MathOnBlank), vec![list, blank, no])
        }
        Some(list) => list.into(),
        // A sequence, whose items take no write (INTERACTION-1.7).
        None if ctx.ref_elem_type(p) == Some(ComponentType::Sequence)
            && let Some(items) = ctx.reference_entries(p) =>
        {
            let items = items.into_iter().map(Joined::Entry).collect();
            joined_op(ctx, wiring, items, false)?
        }
        None => Source::sym_expr(
            ctx.entry_math(&ListEntry::Ref(p))
                .expect("a reference is math"),
            Post::None,
        )
        .into(),
    };
    Ok((
        capped(wiring, list),
        Wire::computed(OpSpec::Sym(SymKind::ListCount), vec![value]),
        Wire::missing(),
    ))
}

/// Whether `p` names whole a list as long as a value makes it: a
/// `<sequence>`, or one of points held as one math (a list input's).
fn live_sequence(ctx: &PlanCtx<'_, '_>, p: RefId) -> bool {
    if ctx.names_points_as_math(p) {
        return true;
    }
    ctx.ref_prop_name(p).is_none()
        && (ctx.ref_elem_type(p))
            .is_some_and(|ty| ty.tag() == "sequence" && ty.def().static_count.is_none())
}

/// A vector list's pieces' tails (#4850): a vector's own, which a write of
/// the entry's tail sets, for a reference to a `<vector>`; the blank, an
/// entry's own tail, for any other. None but a vector list has them.
fn vector_tails(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    pieces: &[ListPiece],
) -> Result<Wire> {
    if ctx.component_type() != ComponentType::OverValueVectorList {
        return Ok(Wire::missing());
    }
    let vector = |ctx: &mut PlanCtx<'_, '_>, p: RefId| {
        ctx.ref_elem_type(p) == Some(ComponentType::Vector) && ctx.ref_prop_name(p).is_none()
    };
    if !pieces.iter().any(
        |piece| matches!(piece, ListPiece::Reference(p) | ListPiece::Element(p) if vector(ctx, *p)),
    ) {
        return Ok(Wire::missing());
    }
    let mut inputs = vec![wiring.hidden(Source::constant(pieces.len() as f64))];
    for piece in pieces {
        let tail = match piece {
            ListPiece::Reference(p) | ListPiece::Element(p) if vector(ctx, *p) => {
                let q = ctx.with_prop(*p, "tail")?;
                let id = ctx
                    .entry_math(&ListEntry::Ref(q))
                    .expect("a reference is math");
                Source::sym_expr(id, Post::None).into()
            }
            _ => Wire::missing(),
        };
        inputs.push(wiring.hidden_wire(tail));
    }
    let list = SymKind::LiveList {
        n: crate::limits::two_bytes(pieces.len()),
        width: 1,
        bracket: crate::sym::Bracketed::None,
        kinds: 0,
    };
    Ok(Wire::computed(OpSpec::Sym(list), inputs))
}

/// The pair that `text`, a piece of a list of points, is a sum of others to
/// (`(1,2)+(1,1)`, `(2, 3)`, #4389), where its numbers are decimals.
fn pair_given(ctx: &mut PlanCtx<'_, '_>, text: &str) -> Option<String> {
    if ctx.component_type() != ComponentType::OverValuePointList
        || crate::compile::tuple_dims(text).is_some()
        || text.contains('/')
    {
        return None;
    }
    let piece = ListPiece::Text(text.to_string());
    let points = ctx.point_entries(vec![piece], 1.0).ok()?;
    let [GivenPoint::Tuple([x, y])] = &points[..] else {
        return None;
    };
    Some(format!("({}, {})", x.literal()?, y.literal()?))
}

/// What `list` is when the document loads, held: a copy's own value
/// (COPIES-1.1).
pub(super) fn held(wiring: &mut ElemWiring, list: Source) -> Wire {
    let from = wiring.hidden(list);
    Wire::seeded(GivenId::Children(0), crate::compile::ir::Arg::Own(from))
}

/// The value of the list written whole that `p` names, as a list of maths;
/// None where it names none, or one of booleans.
fn whole_list(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, p: RefId) -> Option<Source> {
    // A select of one is the list it picks (CHOICES-1.8, #4531).
    let picked = ctx.one_pick_whole(p);
    let p = picked.unwrap_or(p);
    let ty = ctx.ref_elem_type(p);
    // A list of texts: the expressions its items write, an entry its items
    // as texts (REFERENCES-2.2).
    if ty.is_some_and(|ty| ty.plays(crate::components::Role::WrittenTexts)) {
        let text = wiring.hidden(Source::reference(p));
        return Some(Source::computed(
            OpSpec::Sym(SymKind::TextListAsMath),
            vec![text],
        ));
    }
    if picked.is_none() && !ty.is_some_and(is_over_value) && !ctx.reads_as_list(p) {
        return None;
    }
    let id = ctx.entry_math(&ListEntry::Ref(p))?;
    let list = Source::sym_expr(id, Post::None);
    if picked.is_some() && ctx.case_list_is_nothing(p) == Some(true) {
        let list = wiring.hidden(list);
        let empty = OpSpec::Sym(SymKind::EmptyIfMissing { text: false });
        return Some(Source::computed(empty, vec![list]));
    }
    Some(list)
}

/// Whether `ty` is a list over a math value, whose count follows it: one
/// written as a whole reads its value as a list (ACTIONS-1.4).
pub(crate) fn is_over_value(ty: crate::components::ComponentType) -> bool {
    use crate::components::ComponentType as C;
    matches!(
        ty,
        C::OverValueMathList
            | C::OverValueNumberList
            | C::OverValuePointList
            | C::OverValueVectorList
    )
}

/// Whether `ty` is a list over a math value of maths or numbers, not of
/// points or vectors: one holding a list input is that input's list
/// (`<list type="math">$i</list>`, #5779).
pub(crate) fn is_over_value_of_values(ty: crate::components::ComponentType) -> bool {
    use crate::components::ComponentType as C;
    matches!(ty, C::OverValueMathList | C::OverValueNumberList)
}

/// What prop `name` of a `ty`, a math holding points or a vector, is drawn
/// as in a graph (CORE-REQUESTS row 221), and how many indices may follow
/// it there: a function's or a curve's lists of points, one of which an
/// index names; a function's global extrema, a point each; and a math's
/// or a math input's `vector`. None for any other prop.
pub(crate) fn drawn_as(
    ty: crate::components::ComponentType,
    name: &str,
) -> Option<(crate::components::ComponentType, usize)> {
    use crate::components::ComponentType as C;
    match name {
        name if crate::components::types::POINTS_AS_MATH.contains(&name) => {
            Some((C::OverValuePointList, 1))
        }
        "globalMinimum" | "globalMaximum" | "globalInfimum" | "globalSupremum" => {
            Some((C::OverValuePointList, 0))
        }
        "vector" if ty != C::Vector => Some((C::OverValueVectorList, 0)),
        _ => None,
    }
}

/// Entry `k` of the owner's value, read as a list's.
fn entry(ctx: &mut ItemCtx<'_>, value: Port) -> Port {
    let args = vec![ctx.owner(value), ctx.index()];
    ctx.computed(OpSpec::Sym(SymKind::ListItem), args)
}

/// A math list's entry: entry `k` of the value, a math value.
fn math_item(ctx: &mut ItemCtx<'_>) -> math_value::Planned {
    let args = vec![ctx.owner(math_list::VALUE), ctx.index()];
    math_value::Planned {
        value: Wire::computed(OpSpec::Sym(SymKind::ListItem), args),
    }
}

over_value! {
    /// `<vectorList>` over a math value: one vector per entry, from the
    /// origin, its displacement the entry, each of its own dimension
    /// (#2989, ADR 0137 amended).
    vector_list: "vectorList", item: Vector(vector_item), flags: [located]
}

/// A number list's entry: entry `k` of the value, evaluated.
fn number_item(ctx: &mut ItemCtx<'_>) -> crate::components::prop::number::Planned {
    let e = entry(ctx, number_list::VALUE);
    crate::components::prop::number::Planned {
        value: Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![e]),
    }
}

/// Which hidden port of a point list's entry holds that entry of the
/// value, a math cell ([`entry`]): after the value and the index.
const ENTRY_HIDDEN: usize = 2;

/// The math an entry of a list of type `ty` is of the value the list is
/// over, a hidden port of the entry's: a point list's. None for another
/// type.
pub(crate) fn point_entry(ty: crate::components::ComponentType) -> Option<RefProp> {
    use crate::components::{ComponentType as C, PropAt, PropSel};
    let at = C::Point.prop_defs().len() + ENTRY_HIDDEN;
    (ty == C::OverValuePointList).then(|| RefProp::of(C::Point, PropSel::At(PropAt::Position(at))))
}

/// A point list's entry: entry `k` of the value, its first two entries its
/// coordinates, a symbol kept as its math (#3441).
fn point_item(ctx: &mut ItemCtx<'_>) -> crate::components::prop::point::Planned {
    let e = entry(ctx, point_list::VALUE);
    debug_assert_eq!(
        e.index(),
        crate::components::ComponentType::Point.prop_defs().len() + ENTRY_HIDDEN
    );
    let mut coord = |j: f64| {
        let k = ctx.constant(j);
        let x = ctx.computed(OpSpec::Sym(SymKind::Entry), vec![e, k]);
        Wire::computed(OpSpec::Sym(SymKind::Coordinate), vec![x])
    };
    let (x, y, z) = (coord(1.0), coord(2.0), coord(3.0));
    crate::components::prop::point::Planned {
        x,
        y,
        hide: Wire::constant(0.0),
        // Unconstrained and draggable (ADR 0080, ADR 0070).
        constraintUsed: Wire::constant(0.0),
        draggable: Wire::constant(1.0),
        // As many coordinates as the entry holds, each its own (#2989,
        // ADR 0137 amended): a third the blank for a point of two.
        z,
        numDimensions: Wire::computed(OpSpec::Sym(SymKind::Count), vec![e]),
        x4: coord(4.0),
        open: Wire::constant(0.0),
    }
}

/// A vector list's entry: entry `k` of the value, drawn from the origin,
/// its coordinates the entry's, as many as it holds.
fn vector_item(ctx: &mut ItemCtx<'_>) -> crate::components::geometry::vector::Planned {
    use crate::program::{PairBy, VecOp};
    let e = entry(ctx, vector_list::VALUE);
    let mut coord = |j: f64| {
        let k = ctx.constant(j);
        let x = ctx.computed(OpSpec::Sym(SymKind::Entry), vec![e, k]);
        ctx.computed(OpSpec::Sym(SymKind::Coordinate), vec![x])
    };
    let (x, y, z) = (coord(1.0), coord(2.0), coord(3.0));
    let dims = ctx.computed(OpSpec::Sym(SymKind::Count), vec![e]);
    // Its tail its own, from the origin, which a write sets and a reload
    // keeps; its head the entry, its displacement, from the tail, so a drag
    // of the head writes the entry and one of the tail moves it alone
    // (#4850, #4856).
    // An entry that is a vector's: that vector's tail, which a write of
    // its tail sets (#4850); else its own.
    let tail = entry(ctx, vector_list::TAILS);
    let count = ctx.computed(OpSpec::Sym(SymKind::Count), vec![tail]);
    let one = ctx.constant(1.0);
    let own = ctx.computed(OpSpec::Eq, vec![count, one]);
    let choice = ctx.computed(OpSpec::Add, vec![own, one]);
    let mut pair = |j: u32, offset: Port| {
        let own = ctx.given(GivenId::Children(j), 0.0);
        let k = ctx.constant(f64::from(j + 1));
        let of = ctx.computed(OpSpec::Sym(SymKind::Entry), vec![tail, k]);
        let of = ctx.computed(OpSpec::Sym(SymKind::Coordinate), vec![of]);
        let start = ctx.vector(VecOp::Choose { n: 2 }, vec![choice, of, own])[0];
        let by = PairBy::Offset;
        let ends = ctx.vector(VecOp::Pair { by, dim: 1 }, vec![start, offset]);
        [ends[0], ends[1]]
    };
    let ([tx, hx], [ty, hy], [tz, hz]) = (pair(0, x), pair(1, y), pair(2, z));
    // The tail's third coordinate: its own for a vector of three, else the
    // blank.
    let three = ctx.constant(3.0);
    let spatial = ctx.computed(OpSpec::Eq, vec![dims, three]);
    let tail_z = ctx.computed(OpSpec::Vec(VecOp::Choose { n: 1 }), vec![spatial, tz]);
    // Its magnitude, as a vector's own: a request on it moves the head along
    // the vector (LISTS-1.4, #5313).
    let none = ctx.constant(crate::program::MISSING);
    let magnitude = Wire::computed(OpSpec::Vec(VecOp::Magnitude), vec![dims, x, y, z, none]);
    crate::components::geometry::vector::Planned {
        tailX: Wire::own(tx),
        tailY: Wire::own(ty),
        headX: Wire::own(hx),
        headY: Wire::own(hy),
        x: Wire::own(x),
        y: Wire::own(y),
        magnitude,
        draggable: Wire::constant(1.0),
        headDraggable: Wire::constant(1.0),
        tailDraggable: Wire::constant(1.0),
        tailZ: Wire::own(tail_z),
        headZ: Wire::own(hz),
        z: Wire::own(z),
        numDimensions: Wire::own(dims),
        displayWithAngleBrackets: Wire::constant(0.0),
        // An entry of four isn't read here (#4315).
        tailX4: Wire::missing(),
        headX4: Wire::missing(),
        x4: Wire::missing(),
    }
}

#[cfg(test)]
#[path = "over_value.spec.rs"]
mod spec;
