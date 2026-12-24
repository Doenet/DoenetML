//! `<series>`: one group of data, as the current core's `Series.js` holds
//! it for the `<chart>` around it: its values, its style, and the
//! five-number summary a box plot draws, the statistics
//! `<summaryStatistics>` computes of the same column. It renders nothing
//! itself: the `<chart>` around it sends it as one of its series
//! (CORE-REQUESTS row 199).

use super::{PieceKind, operands};
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{Reduction, Statistic, VecOp};

component! {
    /// `<series styleNumber="2">41 63 18</series>`: its values, each a
    /// number, math text or a reference (`values`, `value1`, ...), its
    /// `styleNumber` (1 when none is written: outside a chart it has no
    /// position to take), and
    /// the `minimum`, `quartile1`, `median`, `quartile3` and `maximum` of
    /// its finite values, as `<summaryStatistics>` computes them (none
    /// with no finite value). It renders nothing itself: a `<chart>`
    /// around it sends its values, its `<label>` and its style as one of
    /// its series (`view`), with its `x`, the horizontal coordinate of
    /// each value, as numbers written (a reference in it is refused: a
    /// list of its own length has no prop yet, so `$s.x` is no prop).
    tags: ["series"],
    flags: [copyable],
    renders: Never,
    default_prop: values,
    props {
        numComponents: list_len,
        styleNumber: by_planner,
        minimum: by_planner,
        quartile1: by_planner,
        median: by_planner,
        quartile3: by_planner,
        maximum: by_planner,
        // Attributes read back as the current core shows them (ADR 0124).
        // Its label as text (INHERITANCE-1.9; `plan_label`).
        label: display { text },
        labelIsName: echo("false"),
    }
    list {
        names: [values, numbers],
        item: number,
        values: number of Math, entries: children,
        rendered: false,
    }
    attributes {
        styleNumber: Scalar,
        // Read by the chart's view, as written (#2925).
        x: Written,
    }
    children: List,
    planner: Plan(plan),
}

/// Its values, one hidden port per operand ([`operands`]), each entry
/// the operand's number; each statistic a `VecOp::Reduce` of them.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let attrs = Attrs::of(ctx.record());
    for piece in &attrs.children {
        if let ListPiece::Element(p) = piece
            && ctx.reference_type(*p)? == Some(ComponentType::Label)
        {
            return Err(Error::Unsupported(
                "a <label> in a <series>: no <chart> draws it".into(),
            ));
        }
    }
    // Its `x` is sent as the numbers written; a reference in it has no
    // list to read from yet, so it is refused rather than drawn wrong.
    if attrs.x && ctx.written_attr_text("x").is_none() {
        return Err(Error::Unsupported(
            "a reference in <series x>: write its coordinates as numbers".into(),
        ));
    }
    let mut pieces = ctx.list_entries(attrs.children, f64::INFINITY)?;
    // Its values are its entries, as many as the DoenetML tells: with a
    // collection among them it holds none, an error at it.
    if super::over_math::refuse_live_items(ctx, &pieces) {
        pieces.clear();
    }
    let mut wiring = ElemWiring::with_list(ty, pieces.len());
    // A text is data when it reads as a number (LISTS-2.5).
    let args = operands(ctx, &mut wiring, pieces, PieceKind::Math, false)?;
    let stat = |s: Statistic| -> Wire {
        if args.is_empty() {
            return Wire::absent();
        }
        let op = VecOp::Reduce {
            op: Reduction::Statistic(s),
            n: byte(args.len()),
        };
        Source::vector(op, args.clone()).into()
    };
    let planned = Planned {
        styleNumber: Wire::attr(attr::styleNumber, attrs.styleNumber)
            .unwrap_or_else(|| Wire::constant(1.0)),
        minimum: stat(Statistic::Minimum),
        quartile1: stat(Statistic::Quartile1),
        median: stat(Statistic::Median),
        quartile3: stat(Statistic::Quartile3),
        maximum: stat(Statistic::Maximum),
    };
    let entries = args.iter().map(|&p| Wire::own(p)).collect();
    wiring.set_entries(entries);
    wiring.set_planned(planned);
    Ok(wiring)
}

#[cfg(test)]
#[path = "series.spec.rs"]
mod spec;
