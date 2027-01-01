//! Operators: types whose value is a function of their operands, as the
//! current core's math and boolean operators (`MathOperators.js`,
//! `BooleanOperators.js`, `BooleanOperatorsOfMath.js`).
//!
//! An operator over math (`<abs>`, `<sum>`, ...) is numeric or symbolic, as
//! the compile's type pass decides once per element from its operands (ADR
//! 0043, [`over_math`]): numeric, the operators over numbers below, when
//! every operand is a number; else a math cell in `expr`, the symbolic
//! engine's operator over the operands (`<abs>x</abs>` is `|x|`), which
//! `value` evaluates. The types over several operands take
//! `forceSymbolic` and `forceNumeric`; `<median>`, `<count>`,
//! `<wrapNumberPeriodic>`, `<isInteger>` and `<isNumber>` are numeric
//! only, as in the current core.
//!
//! The one-input types read their children as a value (`children: Value`).
//! A request on a numeric one inverts through its operator's inverse
//! (`program/scalar.rs`) where the current core's does, except that a
//! rounding one (`<round>`, `<floor>`, `<ceil>`, `<setSmallToZero>`)
//! writes the value it shows, a projection, where the current core writes
//! the asked value unrounded. A request on a symbolic one is dropped.
//! The types over several operands read their children as a list
//! (`children: List`, ADR 0041): [`fold`], [`variance`] and [`logic`].

use super::define::*;
use crate::limits::byte;
use crate::program::{Post, Reduction, VecOp};

pub(crate) mod extract_math;
pub(crate) mod extract_math_operator;
pub(crate) mod fold;
pub(crate) mod is_between;
pub(crate) mod is_blank;
pub(crate) mod logic;
pub(crate) mod not;
pub(crate) mod over_math;
pub(crate) mod round;
pub(crate) mod variance;

pub(crate) mod summary_statistics;

pub(crate) mod bin_counts;
pub(crate) mod index_of;
pub(crate) mod scan;
pub(crate) mod sort;
pub(crate) mod sort_indices;
pub(crate) mod tally;

// math-operators group
pub(crate) mod convert_set_to_list;
pub(crate) mod eigen_decomposition;
pub(crate) mod has_same_factoring;
pub(crate) mod matches_pattern;
mod math_operand;
pub(crate) mod series;
pub(crate) mod solve_equations;
pub(crate) mod split;
pub(crate) mod substitute;

use crate::compile::api::{
    Arg, ChildValue, ElemWiring, GivenId, ListEntry, ListPiece, PieceFrag, PlanCtx, Port, Source,
    Token, ValueChildren, ValueKind, Wire,
};
use crate::error::{Error, Result};
use crate::limits::MAX_VEC_IN;

// The specs of the types in inline modules below sit beside this file.
#[cfg(test)]
#[path = "abs.spec.rs"]
mod abs_spec;
#[cfg(test)]
#[path = "ceil.spec.rs"]
mod ceil_spec;
#[cfg(test)]
#[path = "floor.spec.rs"]
mod floor_spec;
#[cfg(test)]
#[path = "is_integer.spec.rs"]
mod is_integer_spec;
#[cfg(test)]
#[path = "is_number.spec.rs"]
mod is_number_spec;
#[cfg(test)]
#[path = "set_small_to_zero.spec.rs"]
mod set_small_to_zero_spec;
#[cfg(test)]
#[path = "sign.spec.rs"]
mod sign_spec;
#[cfg(test)]
#[path = "wrap_number_periodic.spec.rs"]
mod wrap_number_periodic_spec;

/// How an operand of an operator over a list is read from its text piece.
pub(crate) enum PieceKind {
    /// A number: `2.5`, `-3`.
    Number,
    /// A number, or math text (`6/2`, `x`) for an operator over math (ADR
    /// 0043).
    Math,
    /// A boolean, as a `<boolean>` reads its literal: `true`, `false`, or a
    /// number, true only when it is 1.
    Boolean,
}

/// The operands of an operator over its children as a list (ADR 0041): a
/// hidden port per entry they contribute ([`PlanCtx::list_entries`]: one
/// per entry of a list a reference or an element child names, decision
/// 5), a text piece a number (or a boolean) and a reference an alias of
/// what it names (a math cell's number, [`PlanCtx::entry_number`], unless
/// booleans are read), in order. A literal is `given` (state a request may
/// write) when `given`, else a constant. Text that is no literal, and math
/// with a reference inside its brackets, is, for an operator over math
/// ([`PieceKind::Math`]), math (`6/2`, `x`): lowered when it is numeric,
/// else no value, as the element is then symbolic (ADR 0043) and reads it
/// as math ([`over_math::operand_exprs`]). Otherwise it is refused, as is
/// more than an instruction reads.
pub(crate) fn operands(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    pieces: Vec<ListEntry>,
    kind: PieceKind,
    given: bool,
) -> Result<Vec<Port>> {
    operands_up_to(
        ctx,
        wiring,
        pieces,
        kind,
        given,
        crate::limits::MAX_WIDE_VEC_IN - 1,
    )
}

/// [`operands`], at most `max` of them: more than one instruction reads
/// for an operator that reduces them in chunks ([`reduce`]).
pub(crate) fn operands_up_to(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    pieces: Vec<ListEntry>,
    kind: PieceKind,
    given: bool,
    max: usize,
) -> Result<Vec<Port>> {
    if pieces.len() > max {
        return Err(Error::Unsupported(format!(
            "<{}> of more than {} operands",
            ctx.component_type().tag(),
            max
        )));
    }
    pieces
        .into_iter()
        .map(|piece| {
            let wire = match piece {
                ListEntry::Ref(p) if !matches!(kind, PieceKind::Boolean) && ctx.blank_label(p) => {
                    Source::constant(crate::program::MISSING).into()
                }
                // A boolean is no number (VALUES-1.4, ADR 0076 §4): a type mix,
                // the missing value in its place.
                ListEntry::Ref(p)
                    if !matches!(kind, PieceKind::Boolean)
                        && ctx.ref_kind(p) == Some(crate::compile::api::ValueKind::Boolean) =>
                {
                    let message = ctx.boolean_as_number(p);
                    ctx.type_mix(Some(p), &message).into()
                }
                // A math cell is read as the number it holds.
                ListEntry::Ref(p) if !matches!(kind, PieceKind::Boolean) => {
                    // A text is the number it writes (LISTS-2.5), not
                    // its handle.
                    ctx.as_number(wiring, Source::reference(p)).into()
                }
                // A number, a math or a text is not true or false
                // (VALUES-1.4, #4542): a type mix, and not true.
                ListEntry::Ref(p)
                    if let Some(
                        kind @ (ValueKind::Number
                        | ValueKind::Math
                        | ValueKind::Text
                        | ValueKind::Point),
                    ) = ctx.ref_kind(p) =>
                {
                    let message = ctx.not_a_boolean(p, kind);
                    ctx.type_mix(Some(p), &message).into()
                }
                ListEntry::Ref(p) => Source::reference(p).into(),
                ListEntry::Math(id) if matches!(kind, PieceKind::Math) => Source::math(id).into(),
                ListEntry::Math(_) => {
                    return Err(Error::Unsupported(format!(
                        "a reference inside brackets among the operands of <{}>",
                        ctx.component_type().tag()
                    )));
                }
                ListEntry::Text(k, text) => {
                    let v = match kind {
                        PieceKind::Number | PieceKind::Math => {
                            text.parse::<f64>().ok().filter(|v| !v.is_nan())
                        }
                        PieceKind::Boolean => match text.to_ascii_lowercase().as_str() {
                            "true" => Some(1.0),
                            "false" => Some(0.0),
                            // A number is not true or false (VALUES-1.4,
                            // #5596): an error at the tag, and not true.
                            s if s.parse::<f64>().is_ok() => {
                                let message = format!(
                                    "`{text}` is a number, not true or false: write `true` or `false`, or compare it"
                                );
                                ctx.type_mix(None, &message);
                                return Ok(wiring.hidden_wire(Wire::constant(0.0)));
                            }
                            _ => None,
                        },
                    };
                    let Some(v) = v else {
                        if let PieceKind::Math = kind {
                            let id = over_math::entry_expr(ctx, &ListEntry::Text(k, text))?;
                            return Ok(wiring.hidden_wire(Source::math(id).into()));
                        }
                        if ctx.brackets_ignored(None) {
                            return Ok(wiring.hidden_wire(Wire::absent()));
                        }
                        // A word is not true or false (VALUES-1.4): an
                        // error at the tag, and not true (#5734).
                        if let PieceKind::Boolean = kind
                            && text.chars().all(char::is_alphanumeric)
                        {
                            let message = format!(
                                "`{text}` is not true or false: write `true` or `false`, or compare it"
                            );
                            ctx.type_mix(None, &message);
                            return Ok(wiring.hidden_wire(Wire::constant(0.0)));
                        }
                        return Err(Error::Unsupported(format!(
                            "`{text}` among the operands of <{}>: an operand is a literal or a reference",
                            ctx.component_type().tag()
                        )));
                    };
                    if given {
                        Wire::given(GivenId::Children(k), v)
                    } else {
                        Wire::constant(v)
                    }
                }
            };
            Ok(wiring.hidden_wire(wire))
        })
        .collect()
}

/// A piece of booleans, one of text that compares or negates (`1 < 2`,
/// `!true`) as the math text it is, read as a condition ([`conditions`]).
pub(crate) fn condition_piece(piece: ListPiece) -> ListPiece {
    match piece {
        ListPiece::Text(text)
            if text.contains(char::is_alphanumeric)
                && text.contains(['<', '>', '=', '≠', '≤', '≥', '!']) =>
        {
            ListPiece::Math(vec![PieceFrag::Text(text)])
        }
        other => other,
    }
}

/// The condition each piece of `pieces` written as math text is (`$x = 3`,
/// LISTS-1.6, #4726), as in a `<boolean>`, in a hidden port of `wiring`.
pub(crate) fn conditions(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    pieces: &[ListPiece],
) -> Result<Vec<Port>> {
    let mut out = Vec::new();
    for piece in pieces {
        let ListPiece::Math(frags) = piece else {
            continue;
        };
        let mut toks = Vec::new();
        for frag in frags {
            match frag {
                PieceFrag::Text(text) => crate::compile::ir::expr::tokenize(text, &mut toks)
                    .map_err(|reason| Error::BadMath {
                        text: text.clone(),
                        reason,
                    })?,
                PieceFrag::Ref(p) => toks.push(Token::Cell(*p)),
            }
        }
        out.push(ctx.condition_of_tokens(&toks, wiring)?);
    }
    Ok(out)
}

/// The most operands [`reduce`] reduces: a chunk of them per input of
/// one instruction.
pub(crate) const MAX_REDUCED: usize = (MAX_VEC_IN - 1) * (MAX_VEC_IN - 1);

/// Warns that an operator over its items has none written (#4235,
/// DIAGNOSTICS-2.2): a `<sum/>` is 0, a `<mean/>` the blank.
pub(crate) fn no_items_written(ctx: &mut PlanCtx<'_, '_>) {
    let tag = ctx.component_type().tag().to_string();
    no_items_written_as(ctx, tag);
}

/// [`no_items_written`] of an element written `tag` (a `<searchSorted>`,
/// whose type is a list's).
pub(crate) fn no_items_written_as(ctx: &mut PlanCtx<'_, '_>, tag: String) {
    ctx.warn_with(
        "doenet-w0268",
        &format!("`<{tag}>` has no items to compute from."),
        &[("component", tag.clone())],
    );
}

/// Whether a reader decides what some of an operator's `items` are, not
/// just how many there are: one read from what they enter, or a slider's
/// value (DIAGNOSTICS-2.9).
fn reader_decides_items(ctx: &PlanCtx<'_, '_>, items: &[crate::compile::api::ListEntry]) -> bool {
    use crate::compile::api::ListEntry;
    ctx.content_values_read_an_input()
        || items.iter().any(|item| {
            matches!(*item, ListEntry::Ref(p)
                if ctx.texts_a_reader_gives(p).is_some_and(|t| t.len() > 1))
        })
}

/// An info at load at an operator over its items whose items are all
/// collections a reader can leave empty (#4235, DIAGNOSTICS-2.2): with
/// none it is the blank (a `<mean>`, a `<max>`), said at load and there
/// for good. A `<sum>` or a `<product>`, 0 or 1 with none, says nothing.
pub(crate) fn info_if_items_may_be_none(
    ctx: &mut PlanCtx<'_, '_>,
    pieces: &[crate::compile::api::ListEntry],
) {
    let tag = ctx.component_type().tag().to_string();
    info_if_items_may_be_none_then(ctx, pieces, "blank", &format!("`<{tag}>` is a blank"));
}

/// [`info_if_items_may_be_none`], saying what the operator is while it
/// holds none as `meanwhile` (a `<summaryStatistics>`'s count 0 and its
/// other statistics blank), and as `gives` for the catalog. Whether there
/// is one.
pub(crate) fn info_if_items_may_be_none_then(
    ctx: &mut PlanCtx<'_, '_>,
    pieces: &[crate::compile::api::ListEntry],
    gives: &'static str,
    meanwhile: &str,
) -> bool {
    use crate::compile::api::ListEntry;
    let all_live = !pieces.is_empty()
        && pieces.iter().all(
            |piece| matches!(*piece, ListEntry::Ref(p) if over_math::names_live_items(ctx, p)),
        );
    let may = all_live && ctx.content_reads_an_input();
    if may {
        let tag = ctx.component_type().tag().to_string();
        ctx.info_at_attribute(
            None,
            "cells-items-may-be-none",
            &format!(
                "what `<{tag}>` computes from is read from what a reader enters: while it holds no items, {meanwhile}"
            ),
            &[("component", tag.clone()), ("gives", gives.to_string())],
        );
    }
    may
}

/// The reduction `op` of `args`, after `head` (a variance's population):
/// one instruction when they fit in one, else, for a sum, a product, a
/// least, a greatest, a mean, a variance or a standard deviation, in chunks
/// of what one instruction reads (the current core has no bound): each
/// chunk's sum (and sum of squares) or its own reduction, then those
/// reduced, a mean their sum over the count and a spread from both sums
/// ([`Reduction::VarianceOfSums`]). At most [`MAX_REDUCED`] operands.
pub(crate) fn reduce(
    ctx: &PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    op: Reduction,
    head: Option<Port>,
    args: Vec<Port>,
) -> Result<Source> {
    let all: Vec<Port> = head.into_iter().chain(args.iter().copied()).collect();
    if all.len() <= MAX_VEC_IN {
        return Ok(Source::vector(
            VecOp::Reduce {
                op,
                n: byte(all.len()),
            },
            all,
        ));
    }
    let n = args.len();
    let refused = || {
        Error::Unsupported(format!(
            "<{}> of more than {} operands",
            ctx.component_type().tag(),
            MAX_VEC_IN - 1
        ))
    };
    let chunked = |wiring: &mut ElemWiring, op: Reduction, xs: &[Port]| -> Vec<Port> {
        xs.chunks(MAX_VEC_IN - 1)
            .map(|c| {
                wiring.hidden(Source::vector(
                    VecOp::Reduce {
                        op,
                        n: byte(c.len()),
                    },
                    c.to_vec(),
                ))
            })
            .collect()
    };
    // Each chunk's `partial`, then those by `whole`.
    let total = |wiring: &mut ElemWiring, partial: Reduction, whole: Reduction| {
        let parts = chunked(wiring, partial, &args);
        wiring.hidden(Source::vector(
            VecOp::Reduce {
                op: whole,
                n: byte(parts.len()),
            },
            parts,
        ))
    };
    if n > MAX_REDUCED {
        return Err(refused());
    }
    Ok(match op {
        Reduction::Sum | Reduction::Product | Reduction::Min | Reduction::Max => {
            Source::own(total(wiring, op, op))
        }
        Reduction::Mean => {
            let sum = total(wiring, Reduction::Sum, Reduction::Sum);
            Source::computed_k(OpSpec::Div, sum, n as f64)
        }
        Reduction::Variance | Reduction::StandardDeviation => {
            let sum = total(wiring, Reduction::Sum, Reduction::Sum);
            let squares = total(wiring, Reduction::SumOfSquares, Reduction::Sum);
            let population = head.expect("a variance reads its population");
            Source::op(
                OpSpec::Vec(VecOp::Reduce {
                    op: Reduction::VarianceOfSums {
                        root: op == Reduction::StandardDeviation,
                    },
                    n: 4,
                }),
                vec![
                    Arg::Own(population),
                    Arg::Const(n as f64),
                    Arg::Own(sum),
                    Arg::Own(squares),
                ],
            )
        }
        _ => return Err(refused()),
    })
}

/// The operand of a one-input operator with a planner of its own: its
/// children read as a value, as a table prop of `children` is, a literal
/// given (state a request may write); none when blank. An element among
/// them is refused.
pub(crate) fn value_operand(ctx: &mut PlanCtx<'_, '_>, children: &ValueChildren) -> Result<Wire> {
    if let Some(tag) = &children.element {
        return Err(Error::Unsupported(format!(
            "a <{tag}> inside a <{}>",
            ctx.component_type().tag()
        )));
    }
    Ok(match children.value {
        ChildValue::Blank => Wire::absent(),
        _ => Wire::scalar(ctx.value_of(children)?, GivenId::Children(0)),
    })
}

/// `<abs>`, `<sign>`, `<floor>` and `<ceil>`: one definition, an operator
/// of one input over numbers and the engine's over math
/// ([`over_math::plan_one_input`]), each tag with its own operator.
pub(crate) mod abs {
    use super::*;

    component! {
        /// An operator of one input: a number over numbers, and over math
        /// its operator of its children unless that evaluates to a number
        /// (ADR 0043). A request on a number inverts through the operator.
        tags {
            /// `<abs>x</abs>`: the absolute value of its children,
            /// `abs(..)` over math. A request writes the asked value, or 0
            /// for a negative one, to them.
            "abs" => OneInput(OpSpec::Abs, Post::Abs),
            /// `<sign>x</sign>`: -1, 0 or 1 by the sign of its children,
            /// `sign(..)` over math. A request cannot change it, as in the
            /// current core.
            "sign" => OneInput(OpSpec::Sign, Post::Sign),
            /// `<floor>x</floor>`: its children rounded down, `floor(..)`
            /// over math. A request writes the asked value rounded down
            /// to them.
            "floor" => OneInput(OpSpec::SnapFloor, Post::Floor),
            /// `<ceil>x</ceil>`: its children rounded up, `ceil(..)` over
            /// math. A request writes the asked value rounded up to them.
            "ceil" => OneInput(OpSpec::SnapCeil, Post::Ceil),
        }
        flags: [copyable],
        value: Math(expr),
        props {
            operand: by_planner,
            expr: by_planner { rendered, expr_of: expr },
            value: by_planner { rendered, expr_of: expr },
            // How its value shows (ADR 0058), as a `<math>`'s.
            displayDigits: display,
            displayDecimals: display,
            displaySmallAsZero: display,
            padZeros: display,
            avoidScientificNotation: display,
            displayBlanks: display,
            // Whether its value is compared in any order, as a `<math>`'s: as
            // written, else a sole reference child's (ADR 0104).
            unordered: display,
            // What a full simplify of its value assumes, as written, else
            // the blank, as a `<math>`'s (ADR 0102); made only where read.
            assumptions: by_planner { derived, expr_of: assumptions },
            ..anchor
        }
        attributes {
            // How its value is typeset, as a `<math>`'s.
            renderMode: Choice(&["inline", "display"]),
            unordered: Flag(false),
            // How its text is read, as a `<math>`'s (ADR 0083, 0104).
            format: Text,
            splitSymbols: Bool(true),
            functionSymbols: Text,
            parseScientificNotation: Bool(false),
            // Done to its value after the operator, as a `<math>`'s: a
            // simplify one of its levels (ADR 0095).
            simplify: Text,
            expand: OnOrRef,
            // What a full simplify of its value assumes (ADR 0102).
            assumptions: Math,
            // Its value's tuples made vectors, its pairs intervals, after
            // the operator, as the current core's (#2866).
            createVectors: On,
            createIntervals: On,
        }
        children: Value,
        planner: Plan(plan),
    }

    /// What a tag applies to its input: the operator over a number, and
    /// the engine's over math.
    pub(crate) struct OneInput(OpSpec, Post);

    fn plan(ctx: &mut PlanCtx<'_, '_>, &OneInput(op, post): &OneInput) -> Result<ElemWiring> {
        let at = Props::PORTS;
        let attrs = Attrs::of(ctx.record());
        let simplify = over_math::simplify_of(ctx, attrs.simplify.as_deref());
        // With nothing in it, the blank and no brackets (`abs.value`,
        // `floor.value`, `ceil.value`, #5197, #5273); of a blank there, the
        // operator of it (`|＿|`).
        let post = match (&attrs.children.value, &attrs.children.element) {
            (ChildValue::Blank, None) if post != Post::Sign => Post::None,
            _ => post,
        };
        over_math::plan_one_input(
            ctx,
            &attrs.children,
            [at.operand, at.expr],
            |x| Wire::computed(op, vec![x]),
            Some(post.then(simplify, attrs.expand)),
            over_math::Assume {
                assumptions: attrs.assumptions.as_deref(),
                full: simplify == crate::program::Simplify::Full,
                expand: attrs.expand,
            },
            |w, [operand, expr, value, assumptions]| {
                w.set_planned(Planned {
                    operand,
                    expr,
                    value,
                    assumptions,
                })
            },
        )
    }
}

pub(crate) mod set_small_to_zero {
    use super::*;

    component! {
        /// `<setSmallToZero threshold="1e-10">x</setSmallToZero>`: its
        /// children, or 0 when their magnitude is below `threshold`
        /// (`1e-14`); over math, each number in them so treated, when the
        /// threshold is a number as written. A request on a number writes
        /// the asked value so treated to them.
        tags: ["setSmallToZero"],
        flags: [copyable],
        value: Math(expr),
        props {
            operand: by_planner,
            expr: by_planner { rendered, expr_of: expr },
            threshold: by_planner,
            value: by_planner { rendered, expr_of: expr },
            // Attributes read back as the current core shows them (ADR 0124).
            format: echo_choice(&["text", "latex"]),
            simplify: echo_choice(crate::components::values::math::SIMPLIFY),
            expand: echo("false"),
            renderMode: echo_choice(&["inline", "display"]),
            createVectors: echo("false"),
            createIntervals: echo("false"),
            splitSymbols: echo("true"),
            parseScientificNotation: echo("false"),
            // How its value shows (ADR 0058), as a `<math>`'s.
            displayDigits: display,
            displayDecimals: display,
            displaySmallAsZero: display,
            padZeros: display,
            avoidScientificNotation: display,
            displayBlanks: echo("true"),
            // Whether its value is compared in any order, as a `<math>`'s: as
            // written, else a sole reference child's (ADR 0104).
            unordered: display,
            positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
            // What a full simplify of its value assumes, as written, else
            // the blank, as a `<math>`'s (ADR 0102); made only where read.
            assumptions: by_planner { derived, expr_of: assumptions },
            ..anchor
        }
        attributes {
            // How its value is typeset, as a `<math>`'s.
            renderMode: Choice(&["inline", "display"]),
            unordered: Flag(false),
            // How its text is read, as a `<math>`'s (ADR 0083, 0104).
            format: Text,
            splitSymbols: Bool(true),
            functionSymbols: Text,
            parseScientificNotation: Bool(false),
            // Done to its value after the operator, as a `<math>`'s: a
            // simplify one of its levels (ADR 0095).
            simplify: Text,
            expand: OnOrRef,
            threshold: Scalar,
            // What a full simplify of its value assumes (ADR 0102).
            assumptions: Math,
            // Its value's tuples made vectors, its pairs intervals, after
            // the operator, as the current core's (#2866).
            createVectors: On,
            createIntervals: On,
        }
        children: Value,
        planner: Plan(plan),
    }

    /// The threshold given, else 1e-14; over math, only a literal one.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        const DEFAULT: f64 = 1e-14;
        let at = Props::PORTS;
        let attrs = Attrs::of(ctx.record());
        let (threshold, post) = match attrs.threshold {
            Some(s) => {
                let post = s.literal().map(|v| Post::SmallToZero(v.to_bits()));
                (Wire::scalar(s, GivenId::Attr(attr::threshold, 0)), post)
            }
            None => (
                Wire::given_by(attr::threshold, DEFAULT),
                Some(Post::SmallToZero(DEFAULT.to_bits())),
            ),
        };
        let simplify = over_math::simplify_of(ctx, attrs.simplify.as_deref());
        over_math::plan_one_input(
            ctx,
            &attrs.children,
            [at.operand, at.expr],
            |x| Wire::computed(OpSpec::SmallToZero, vec![x, at.threshold]),
            post.map(|p| p.then(simplify, attrs.expand)),
            over_math::Assume {
                assumptions: attrs.assumptions.as_deref(),
                full: simplify == crate::program::Simplify::Full,
                expand: attrs.expand,
            },
            |w, [operand, expr, value, assumptions]| {
                w.set_planned(Planned {
                    operand,
                    expr,
                    threshold,
                    value,
                    assumptions,
                })
            },
        )
    }
}

pub(crate) mod wrap_number_periodic {
    use super::*;

    component! {
        /// `<wrapNumberPeriodic lowerValue="0" upperValue="1">x</wrapNumberPeriodic>`:
        /// its children wrapped periodically into the interval between the
        /// bounds. A request writes the asked value wrapped to them.
        tags: ["wrapNumberPeriodic"],
        flags: [copyable],
        value: Number,
        props {
            operand: children,
            lowerValue: attr(0.0),
            upperValue: attr(1.0),
            value: computed(OpSpec::Vec(VecOp::Wrap), [operand, lowerValue, upperValue]) { rendered },
            // Its value as a math, read by its math shape's props, as the
            // current core's (a math there, #2866).
            asMath: computed(OpSpec::Sym(crate::program::SymKind::NumberAsMath { writes: false, symbolic: false }), [value]) { private },
            // Attributes read back as the current core shows them (ADR 0124).
            format: echo_choice(&["text", "latex"]),
            simplify: echo_choice(crate::components::values::math::SIMPLIFY),
            expand: echo("false"),
            renderMode: echo_choice(&["inline", "display"]),
            createVectors: echo("false"),
            createIntervals: echo("false"),
            splitSymbols: echo("true"),
            parseScientificNotation: echo("false"),
            // How its value shows (ADR 0058), as a `<math>`'s.
            displayDigits: display,
            displayDecimals: display,
            displaySmallAsZero: display,
            padZeros: display,
            avoidScientificNotation: display,
            displayBlanks: echo("true"),
            // Whether its value is compared in any order, as a `<math>`'s: as
            // written, else a sole reference child's (ADR 0104).
            unordered: display,
            positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
            ..anchor
        }
        attributes {
            // How its value is typeset, as a `<math>`'s.
            renderMode: Choice(&["inline", "display"]),
            unordered: Flag(false),
            // How its text is read, as a `<math>`'s (ADR 0104):
            // `parseScientificNotation` reads `1E3` as one number. The
            // others change no number (a symbol in it is NaN however it
            // is read): accepted and read back, as the current core's
            // (#2866). `format="latex"` reads its text as LaTeX.
            format: Text,
            parseScientificNotation: Bool(false),
            splitSymbols: Bool(true),
            functionSymbols: Text,
            simplify: Text,
            expand: OnOrRef,
            createVectors: On,
            createIntervals: On,
        }
        refuses: impossible,
        children: Value,
        planner: Props,
    }

    /// The error of a `<wrapNumberPeriodic>` whose bounds, as the DoenetML
    /// shows them, leave no period (wrapNumberPeriodic.impossible).
    fn impossible(d: &crate::dast::Dast, node: crate::dast::NodeId) -> Option<crate::error::Error> {
        crate::components::values::clamp_number::no_period(d, node, "wrapNumberPeriodic")
    }
}

pub(crate) mod is_integer {
    use super::*;

    component! {
        /// `<isInteger>x</isInteger>`: true when its children are an
        /// integer, within roundoff.
        tags: ["isInteger"],
        flags: [copyable, compares_nothing],
        value: Boolean,
        props {
            operand: children,
            value: computed(OpSpec::IsInteger, [operand]) { rendered, boolean },
            // Attributes read back as the current core shows them (ADR 0124).
            symbolicEquality: echo("false"),
            expandOnCompare: echo("false"),
            simplifyOnCompare: echo_choice(crate::components::values::math::SIMPLIFY),
            unorderedCompare: echo("false"),
            matchByExactPositions: echo("false"),
            allowedErrorInNumbers: echo("0"),
            includeErrorInNumberExponents: echo("false"),
            allowedErrorIsAbsolute: echo("false"),
            numSignErrorsMatched: echo("0"),
            numPeriodicSetMatchesRequired: echo("3"),
            caseInsensitiveMatch: echo("false"),
            matchBlanks: echo("false"),
        }
        children: Value,
        planner: Props,
    }
}

pub(crate) mod is_number {
    use super::*;

    component! {
        /// `<isNumber>x</isNumber>`: true when its children are a finite
        /// number.
        tags: ["isNumber"],
        flags: [copyable, compares_nothing],
        value: Boolean,
        props {
            operand: children,
            value: computed(OpSpec::IsFinite, [operand]) { rendered, boolean },
            // Attributes read back as the current core shows them (ADR 0124).
            symbolicEquality: echo("false"),
            expandOnCompare: echo("false"),
            simplifyOnCompare: echo_choice(crate::components::values::math::SIMPLIFY),
            unorderedCompare: echo("false"),
            matchByExactPositions: echo("false"),
            allowedErrorInNumbers: echo("0"),
            includeErrorInNumberExponents: echo("false"),
            allowedErrorIsAbsolute: echo("false"),
            numSignErrorsMatched: echo("0"),
            numPeriodicSetMatchesRequired: echo("3"),
            caseInsensitiveMatch: echo("false"),
            matchBlanks: echo("false"),
        }
        children: Value,
        planner: Props,
    }
}
