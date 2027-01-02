//! `<binCounts>`: how many of its operands fall in each bin between the
//! cut points `bins` names (ADR 0078), as the current core's
//! `CountOperators.js` counts them (`countValuesInBins`): a list of
//! numbers, one per bin, its children read as a list (ADR 0041), bare
//! text as numbers or math, the way `<sum>` reads its operands.
//!
//! Its count is the number of bins, `n - 1` for `n` cut points. Written ones
//! that describe no bins (none, fewer than two, or ones that do not ascend or
//! are no number) give no entries and the current core's warning. Where one
//! follows a value its count is a live length (ADR 0041): as many as the
//! value gives cut points for (#5705), and none while they do not ascend
//! ([`VecOp::BinCounts`], #5180). A text is the number it writes; an
//! operand that is no number is in no bin, with a warning at it (#5704).

use super::sort::{live_count, live_operands, none_past_cap, real_number};
use super::tally::counted_in_parts;
use super::{MAX_REDUCED, PieceKind, operands, operands_up_to};
use crate::compile::api::*;
use crate::components::define::*;
use crate::dast::NodeId;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{OpSpec, VecOp};

component! {
    /// `<binCounts bins="0 1 2">0 0.5 1 1.5 2</binCounts>`: how many of
    /// its operands fall in each bin between consecutive cut points
    /// (`2, 3`), as a list of numbers (`numbers`, `number1`, ...): a bin
    /// `[a, b)`, the last also holding its upper cut point, or with
    /// `closed="right"` `(a, b]`, the first also holding its lower one.
    /// A request cannot change a count.
    tags: ["binCounts"],
    flags: [copyable, joins_references],
    default_prop: numbers,
    props {
        // How many bins: the live length, where a value gives how many cut
        // points there are (#5705).
        numComponents: by_planner { rendered },
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        // The numbers `bins` lists, in order, as one math, a list: as the
        // current core's, whether or not they describe bins (#2960).
        binEdges: by_planner { expr_when: binEdges },
    }
    list {
        names: [numbers, values],
        item: number,
        values: number of Number,
        rendered: true,
        live: numComponents,
    }
    alternate_names {
        // Its count, as a collection's is named (LISTS-2.3).
        numItems: numComponents,
    }
    // Whether a renderer shows the entries separated by commas.
    presentation { asList }
    attributes {
        bins: Entries,
        closed: Text,
    }
    counted_entries { pieces: bins, count: one_less }
    children: List,
    planner: Plan(plan),
}

/// Its cut points, which it counts one bin between each two of (ADR
/// 0078).
fn bins(record: &Record) -> Vec<ListPiece> {
    Attrs::of(record).bins
}

/// One bin between each two cut points; none where written cut points
/// do not ascend ([`written_ascend`]), and only the run knows where one
/// follows a value.
fn one_less(record: &Record, n: usize) -> Option<usize> {
    match written_ascend(&Attrs::of(record).bins) {
        Some(false) => Some(0),
        None if n > 1 => None,
        _ => Some(n.saturating_sub(1)),
    }
}

/// Whether cut points all written as text ascend, each a number; None
/// when one follows a value.
fn written_ascend(pieces: &[ListPiece]) -> Option<bool> {
    let written: Option<Vec<Option<f64>>> = pieces
        .iter()
        .map(|p| match p {
            ListPiece::Text(text) => Some(real_number(text)),
            _ => None,
        })
        .collect();
    let written = written?;
    Some(written.iter().all(Option::is_some) && written.windows(2).all(|w| w[1] >= w[0]))
}

/// `bins` has fewer than two cut points (`doenet-w0139`).
const TOO_FEW: &str = "doenet-w0139";
/// An operand is no number (`doenet-w0140`).
const NOT_NUMERIC: &str = "doenet-w0140";
/// The cut points do not ascend (`doenet-w0141`).
const DECREASING: &str = "doenet-w0141";

/// One count per bin, the outputs of [`VecOp::BinCounts`] over the cut
/// points and the operands; none, with a warning, where `bins` describes
/// no bins.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let attrs = Attrs::of(ctx.record());
    let written_bins = attrs.bins.clone();
    let right = match attrs
        .closed
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
    {
        None => false,
        Some(s) if s == "left" => false,
        Some(s) if s == "right" => true,
        Some(s) => {
            ctx.error_not_boxing(&crate::error::Error::BadKeyword {
                attr: "closed".into(),
                text: s,
                allowed: "left, right".into(),
            });
            false
        }
    };
    // Bins written that describe none are an error at `bins`, with no
    // counts; none written, a warning (DIAGNOSTICS-2.8, #5234).
    let none = |ctx: &mut PlanCtx<'_, '_>, code: &'static str, message: &str| {
        if ctx.written_attr_nodes("bins").is_some() {
            ctx.error_at_attribute("bins", code, message, &[]);
        } else {
            ctx.warn(code, message);
        }
        let mut wiring = ElemWiring::with_list(ty, 0);
        let bin_edges = edges_listed(ctx, &mut wiring, written_bins.clone())?;
        wiring.set_planned(Planned {
            binEdges: bin_edges,
            numComponents: Wire::constant(0.0),
        });
        Ok(wiring)
    };
    // None written: an attribute it can't work without, an error at the
    // tag, boxing it (DIAGNOSTICS-2.1, #5235).
    if attrs.bins.is_empty()
        && ctx.written_attr_nodes("bins").is_none()
        && !ctx.attr_emptied("bins")
    {
        return Err(Error::MissingAttribute {
            tag: ty.tag().into(),
            attr: "bins".into(),
            why: "there are no intervals to count its items into".into(),
        });
    }
    // Cut points written as literals are known now: ones that do not
    // ascend, or are no number, describe no bins.
    let ascend = written_ascend(&attrs.bins);
    let edges = ctx.list_entries(attrs.bins, f64::INFINITY)?;
    // Cut points whose count a value gives: as many as the load finds.
    let (edges, cuts, trailing) = live_operands(ctx, edges);
    if !cuts.is_empty() && !trailing {
        return Err(Error::Unsupported(format!(
            "a <{}> of cut points whose count a value gives, beside others after them: write them last",
            ty.tag()
        )));
    }
    if edges.len() < 2 {
        return none(
            ctx,
            TOO_FEW,
            &format!(
                "`bins` needs at least 2 cut points to define an interval, but received {}.",
                edges.len()
            ),
        );
    }
    if ascend == Some(false) {
        return none(
            ctx,
            DECREASING,
            "Each `bins` cut point must be a number at least as large as the one before it, but one is not a number or is smaller than its predecessor, so no counts were produced.",
        );
    }
    // Cut points a reader may put out of order (DIAGNOSTICS-2.9, #5180).
    if ctx.attr_reads_an_input("bins") {
        crate::components::values::structural_sequence::may_empty(ctx, "bins", ty.tag());
    }
    let n = edges.len() - 1;
    // An item that isn't a number is in no bin, with a warning at it, or at
    // the tag for plain text; a text is the number it writes (#5704).
    warn_not_numbers(ctx, &attrs.children);
    if ascend == Some(true) {
        note_outside(ctx, &written_bins, &attrs.children);
    }
    let values = ctx.list_entries(attrs.children, f64::INFINITY)?;
    // Of a collection whose count a value gives, as many items as the load
    // finds, each past its count missing and so in no bin; past what is
    // read of it, no counts (#5705).
    let (values, live, _) = live_operands(ctx, values);
    let mut wiring = ElemWiring::with_list(ty, n);
    if edges.len() >= crate::limits::MAX_VEC_IN {
        return Err(Error::Unsupported(format!(
            "<{}> of more than {} cut points",
            ty.tag(),
            crate::limits::MAX_VEC_IN - 1
        )));
    }
    if edges
        .iter()
        .chain(&values)
        .any(|e| matches!(*e, ListEntry::Ref(p) if super::over_math::names_live_items(ctx, p)))
    {
        return Err(Error::Unsupported(format!(
            "<{}> of a repeat, a collect or a list whose count a value gives",
            ty.tag()
        )));
    }
    let edges = operands(ctx, &mut wiring, edges, PieceKind::Math, false)?;
    let values = operands_up_to(
        ctx,
        &mut wiring,
        values,
        PieceKind::Math,
        false,
        MAX_REDUCED,
    )?;
    // How many cut points there are, and the operator's other inputs beside
    // the values.
    let cuts = (!cuts.is_empty()).then(|| {
        let cap = ctx.live_cap();
        live_count(&mut wiring, cap, edges.len() - cap, &cuts)
    });
    let keys: Vec<Port> = edges.iter().copied().chain(cuts).collect();
    let counts = counted_in_parts(&mut wiring, &values, &keys, &|wiring, part| {
        let op = VecOp::BinCounts {
            edges: byte(edges.len()),
            values: byte(part.len()),
            right,
            counted: cuts.is_some(),
        };
        let args = (edges.iter().chain(part).copied()).chain(cuts).collect();
        wiring.hidden_vector(op, args)
    });
    // Cut points that follow a value have no bins while they don't ascend:
    // no count is a number then.
    let bins = ascend.is_none().then(|| {
        let bins = match cuts {
            Some(cuts) => super::scan::one_fewer(&mut wiring, cuts),
            None => wiring.hidden(Source::constant(n as f64)),
        };
        let made = wiring.hidden(Source::computed(OpSpec::IsFinite, vec![counts[0]]));
        wiring.hidden(Source::computed(OpSpec::Mul, vec![made, bins]))
    });
    let mut counts: Vec<Wire> = counts.into_iter().map(Wire::own).collect();
    if !live.is_empty() {
        let cap = ctx.live_cap();
        let live = live_count(&mut wiring, cap, 0, &live);
        counts = none_past_cap(&mut wiring, live, counts);
    }
    wiring.set_entries(counts);
    if let Some(bins) = bins {
        wiring.set_live(bins);
    }
    let bin_edges = edges_listed(ctx, &mut wiring, written_bins)?;
    wiring.set_planned(Planned {
        numComponents: bins.map_or_else(|| Wire::constant(n as f64), Wire::own),
        binEdges: bin_edges,
    });
    Ok(wiring)
}

/// A warning at each item `pieces` write that is no number, and an info at
/// a reference to what a reader enters, which may come to be none
/// (binCounts.not-a-number, DIAGNOSTICS-2.1, #5704, #5180).
fn warn_not_numbers(ctx: &mut PlanCtx<'_, '_>, pieces: &[ListPiece]) {
    const MESSAGE: &str = "`binCounts` can only count numeric values into bins, so a value that is not a number is in no bin.";
    for node in written_items(ctx, pieces, |x| x.is_none()) {
        warn_at(ctx, node, NOT_NUMERIC, MESSAGE);
    }
    for (node, _) in ctx.content_refs_reading_an_input() {
        ctx.info_at_attribute_of(node, None, NOT_NUMERIC, MESSAGE, &[]);
    }
}

/// An info at each item `pieces` write that is outside the cut points
/// `bins`, where those are written as numbers (binCounts.counts, #5981).
fn note_outside(ctx: &mut PlanCtx<'_, '_>, bins: &[ListPiece], pieces: &[ListPiece]) {
    let cuts: Vec<f64> = (bins.iter())
        .filter_map(|p| match p {
            ListPiece::Text(text) => real_number(text),
            _ => None,
        })
        .collect();
    let (&[first, .., last], true) = (&cuts[..], cuts.len() == bins.len()) else {
        return;
    };
    for node in written_items(ctx, pieces, |x| x.is_some_and(|x| x < first || x > last)) {
        const MESSAGE: &str =
            "An item outside the `bins` cut points is in no bin, so it is not counted.";
        let code = "cells-outside-cut-points";
        match node {
            Some(node) => ctx.info_at_attribute_of(node, None, code, MESSAGE, &[]),
            None => ctx.info_at_attribute(None, code, MESSAGE, &[]),
        }
    }
}

/// A warning at item `node`, or at the element.
pub(super) fn warn_at(
    ctx: &mut PlanCtx<'_, '_>,
    node: Option<NodeId>,
    code: &'static str,
    message: &str,
) {
    match node {
        Some(node) => ctx.warn_at_attribute_of(node, None, code, message, &[]),
        None => {
            ctx.warn(code, message);
        }
    }
}

/// Where the items `pieces` write are `found` by their number, None for one
/// that is no finite number (`x`, `1/0`, nothing): a `<number>`, a `<math>`
/// or a `<text>` of text, and once None, the element itself, for its plain text.
pub(super) fn written_items(
    ctx: &mut PlanCtx<'_, '_>,
    pieces: &[ListPiece],
    found: impl Fn(Option<f64>) -> bool,
) -> Vec<Option<NodeId>> {
    use crate::components::ComponentType;
    let mut engine = crate::sym::Engine::new();
    let mut is_found = |t: &str| {
        let t = t.trim();
        let number = (t.parse::<f64>().ok())
            .or_else(|| engine.parse(t).ok().map(|h| engine.evaluate(h, None)));
        found(number.filter(|x| x.is_finite()))
    };
    let (mut at, mut in_text) = (Vec::new(), false);
    for piece in pieces {
        match piece {
            ListPiece::Text(text) => {
                in_text |= (text.split(|c: char| c.is_whitespace() || c == ','))
                    .filter(|w| !w.is_empty())
                    .any(&mut is_found);
            }
            ListPiece::Element(p)
                if matches!(
                    ctx.reference_type(*p),
                    Ok(Some(
                        ComponentType::Math | ComponentType::Number | ComponentType::Text
                    ))
                ) =>
            {
                if let Some((node, Some(text))) = ctx.piece_written(*p)
                    && is_found(&text)
                {
                    at.push(Some(node));
                }
            }
            _ => {}
        }
    }
    if in_text {
        at.push(None);
    }
    at
}

/// The numbers `bins` lists, as one math, a list; an empty list for none.
fn edges_listed(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    bins: Vec<ListPiece>,
) -> Result<Wire> {
    use crate::program::{ChartDatum, SymKind};
    if bins.is_empty() {
        // An empty list: the outliers of no values.
        let none = wiring.hidden_wire(Wire::missing());
        return Ok(Wire::computed(
            OpSpec::Sym(SymKind::ChartData {
                datum: ChartDatum::Outliers,
            }),
            vec![none],
        ));
    }
    crate::components::values::numbers_of_attribute(ctx, wiring, bins)
}

#[cfg(test)]
#[path = "bin_counts.spec.rs"]
mod spec;
