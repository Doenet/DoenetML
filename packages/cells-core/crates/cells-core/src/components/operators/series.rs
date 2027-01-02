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
use crate::components::values::AttributeNumbers;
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
    /// its series (`view`), at the horizontal coordinates `x` lists.
    tags: ["series"],
    flags: [read_by_view, copyable],
    renders: Never,
    roles: [ChartSeries],
    default_prop: values,
    props {
        numComponents: list_len { rendered },
        // How many coordinates its `x` gives; NaN for a series with none,
        // drawn at 1, 2, 3 and so on.
        numX: by_planner { rendered, private },
        // Its `x` as one math, a list, for the chart around it to read
        // (#2960); the missing value where it writes none.
        xValues: by_planner { private },
        styleNumber: by_planner,
        minimum: by_planner,
        quartile1: by_planner,
        median: by_planner,
        quartile3: by_planner,
        maximum: by_planner,
        // Its finite values more than one and a half interquartile ranges
        // past the nearer quartile, in order: those a box plot draws
        // beyond its whiskers (#2960).
        outliers: by_planner { expr_when: outliers },
        // Attributes read back as the current core shows them (ADR 0124).
        // Its label as text (INHERITANCE-1.9; `plan_label`).
        label: display { text },
        labelIsName: echo("false"),
    }
    list {
        names: [values, numbers],
        item: number,
        values: number of Math, entries: children,
        rendered: true,
        // As many as a collection among them has (ADR 0129).
        live: numComponents,
        // The horizontal coordinate of each value.
        sequences: [x],
        sequence_live: [x: numX],
        // A prop of a series, as the current core's.
        named: [values],
    }
    attributes {
        x: Entries,
        styleNumber: Scalar,
    }
    children: List,
    planner: Plan(plan),
}

/// The style it is drawn in where it writes none (chart.series-style): in
/// a chart, the chart's style number and one more for each series before
/// it among the chart's children, hidden or not; 1 elsewhere.
fn style_in_chart(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring) -> Wire {
    let in_chart = ctx
        .parent_record()
        .is_some_and(|r| r.tag().eq_ignore_ascii_case("chart"));
    let Some(k) = ctx
        .place_among(crate::components::Role::ChartSeries)
        .filter(|_| in_chart)
    else {
        return Wire::constant(1.0);
    };
    let before = (k - 1) as f64;
    match ctx.ancestor_prop(|ty| ty == ComponentType::Chart, "styleNumber") {
        Some(Some(chart)) => {
            let chart = wiring.hidden(chart);
            Source::computed_k(crate::program::OpSpec::Add, chart, before).into()
        }
        _ => Wire::constant(1.0 + before),
    }
}

/// The outliers among `args`, its values ([`ChartDatum::Outliers`](crate::program::ChartDatum::Outliers)).
fn outliers_of(wiring: &mut ElemWiring, args: &[Port]) -> Wire {
    use crate::program::{ChartDatum, OpSpec, SymKind};
    let n = crate::limits::two_bytes(args.len());
    let mut list = vec![wiring.hidden(Source::constant(args.len() as f64))];
    list.extend_from_slice(args);
    let values = wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::LiveList {
            n,
            width: 1,
            bracket: crate::sym::Bracketed::None,
            kinds: 0,
        }),
        list,
    ));
    Wire::computed(
        OpSpec::Sym(SymKind::ChartData {
            datum: ChartDatum::Outliers,
        }),
        vec![values],
    )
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
    // A collection among them whose count only the run knows: its live
    // items, what follows them after the last (ADR 0129, amended).
    let pieces = ctx.list_entries(attrs.children, f64::INFINITY)?;
    let cap = ctx.live_cap();
    let (pieces, counts, trailing, at) = super::sort::live_operands_of(ctx, pieces, true);
    let xs = AttributeNumbers::of(ctx, attrs.x)?;
    // As many entries as the more of the two, those past a list's own
    // count the missing value.
    let n = pieces
        .len()
        .max(xs.as_ref().map_or(0, AttributeNumbers::most));
    let mut wiring = ElemWiring::with_list(ty, n);
    // A text is data when it reads as a number (LISTS-2.5).
    let args = operands(ctx, &mut wiring, pieces, PieceKind::Math, false)?;
    let (mut coordinates, num_x, x_values) = match xs {
        Some(xs) => {
            let (wires, live) = xs.wire(ctx, &mut wiring)?;
            let ports: Vec<Port> = wires.into_iter().map(|w| wiring.hidden_wire(w)).collect();
            let mut args = vec![live];
            args.extend_from_slice(&ports);
            let listed = Wire::computed(
                crate::program::OpSpec::Sym(crate::program::SymKind::LiveList {
                    n: crate::limits::two_bytes(ports.len()),
                    width: 1,
                    bracket: crate::sym::Bracketed::None,
                    kinds: 0,
                }),
                args,
            );
            (
                ports.into_iter().map(Wire::own).collect(),
                Wire::own(live),
                listed,
            )
        }
        None => (Vec::new(), Wire::absent(), Wire::missing()),
    };
    coordinates.resize_with(n, Wire::absent);
    wiring.set_sequence("x", coordinates);
    let stat = |s: Statistic| -> Wire {
        if args.is_empty() {
            return Wire::missing();
        }
        let op = VecOp::Reduce {
            op: Reduction::Statistic(s),
            n: byte(args.len()),
        };
        Source::vector(op, args.clone()).into()
    };
    let planned = Planned {
        styleNumber: match Wire::attr(attr::styleNumber, attrs.styleNumber) {
            Some(written) => written,
            None => style_in_chart(ctx, &mut wiring),
        },
        minimum: stat(Statistic::Minimum),
        quartile1: stat(Statistic::Quartile1),
        median: stat(Statistic::Median),
        quartile3: stat(Statistic::Quartile3),
        maximum: stat(Statistic::Maximum),
        outliers: outliers_of(&mut wiring, &args),
        numX: num_x,
        xValues: x_values,
    };
    let mut entries: Vec<Wire> = args.iter().map(|&p| Wire::own(p)).collect();
    if !trailing {
        entries =
            crate::components::values::packed_numbers(&mut wiring, cap, entries, &at, &counts)?;
    }
    let others = entries.len() - counts.len() * cap;
    entries.resize_with(n, Wire::absent);
    wiring.set_entries(entries);
    let live = super::sort::live_count(&mut wiring, cap, others, &counts);
    wiring.set_live(live);
    wiring.set_planned(planned);
    Ok(wiring)
}

#[cfg(test)]
#[path = "series.spec.rs"]
mod spec;
