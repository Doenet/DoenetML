//! `<chart>`: the data of a chart, its values or its `<series>`, as the
//! current core's `Chart.js` reads it. The current core draws a chart with
//! PreFigure (`prefigureXML`), which the cells core has no renderer for,
//! so only what a chart *says* is kept: its `type`, its values and how
//! many there are. Its values are its children, as a `<numberList>`'s
//! (ADR 0041): pieces of text, numbers and math, each read as the number
//! it is.

use super::plan_list;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::containers::media::{MEDIUM, layout_following};
use crate::components::define::*;
use crate::error::Result;
use crate::program::{OpSpec, VecOp};

component! {
    /// `<chart type="bar">4 9 2</chart>`: a chart of the values `4`, `9`
    /// and `2`. Its `type` is one of `bar`, `line`, `scatter`, `pie`,
    /// `box` and `histogram`; without one, or with any other, it has none
    /// and says so (`cells-chart-no-type`), as the current core draws
    /// nothing. Its values are `values` (`value1`, ...), `numValues` how
    /// many, and `numSeries` the one series they make, or how many
    /// `<series>` children it has, each a series of its own.
    tags: ["chart"],
    flags: [copyable],
    // A chart says something only a short description tells a reader
    // who can't see it (DIAGNOSTICS-1.3, #4246).
    needs: Description,
    default_prop: values,
    props {
        numValues: list_len,
        // Read by the viewer, which names the chart by it.
        r#type: by_planner { rendered },
        numSeries: by_planner,
        // The aspect ratio and the bars' width it is drawn with: as
        // written where the drawing can use it, else the current core's
        // default (1.5, 0.8); made only where read (ADR 0127).
        aspectRatio: by_planner { derived },
        barWidth: by_planner { derived },
        // Its last `<title>` child's text, else empty.
        title: by_planner { text, derived },
        // The name of each of its positions, as the current core's: those
        // `categories` writes, the rest their position (`1`, `2`, ...);
        // none on a box plot or a histogram, whose positions are not its
        // values. Made only where read (ADR 0127).
        categories: by_planner { text, derived },
        // Its size preset and its width in pixels, as a graph's (the
        // current core's `componentSize`); made only where read (ADR 0127).
        size: by_planner { derived },
        width: by_planner { derived },
        hide: display,
        // Whether it describes nothing, so needs no short description
        // (DIAGNOSTICS-1.3): drawn so, as a graph's.
        decorative: by_planner { rendered },
        // Attributes read back as the current core shows them (ADR 0124).
        closed: echo_choice(&["left", "right"]),
        layout: echo_choice(&["grouped", "stacked"]),
        legend: echo("true"),
        legendPosition: echo_choice(&["outsideright=outsideRight", "outsidebottom=outsideBottom", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft"]),
        displayValues: echo("false"),
        markers: echo("true"),
        showBorder: echo("true"),
        displayMode: echo_choice(&["block", "inline"]),
        horizontalAlign: echo_choice(&["center", "left", "right"]),
    }
    list {
        names: [values],
        item: value,
        values: value of Number, entries: children,
    }
    // Read by the current core's drawing, which the cells core has no
    // renderer for (#2866).
    presentation { closed, layout, showBorder, displayMode, horizontalAlign }
    attributes {
        r#type: Text,
        decorative: Flag(false),
        size: ChoiceOrRef(MEDIUM),
        width: LengthOrRef,
        aspectRatio: Value,
        barWidth: Value,
        // Read by the current core's drawing alone (its bins and the
        // extent of its axes; #2866).
        categories: Written,
        bins: Written,
        xMin: Written,
        xMax: Written,
        yMin: Written,
        yMax: Written,
    }
    children: List,
    planner: Plan(plan),
}

/// The types a chart may be (the current core's `DRAWABLE_TYPES`).
const TYPES: [&str; 6] = ["bar", "line", "scatter", "pie", "box", "histogram"];

/// The current core's aspect ratio and bar width where none usable is
/// written, and the widest a chart is drawn, in pixels (`widthsBySize.full`).
const DEFAULT_ASPECT_RATIO: f64 = 1.5;
const DEFAULT_BAR_WIDTH: f64 = 0.8;
const FULL_WIDTH: f64 = 850.0;

/// The current core's warning for a bar width that is no fraction of a
/// slot.
const BAR_WIDTH_INVALID: &str = "doenet-w0143";

/// A number attribute as the drawing uses it: the value written where
/// `ok` (a 0/1 port over it) says it can be used, else `default`; the
/// default when none is written.
fn checked(
    wiring: &mut ElemWiring,
    written: Option<Source>,
    default: f64,
    ok: impl FnOnce(&mut ElemWiring, Port) -> Port,
) -> Wire {
    let Some(written) = written else {
        return Wire::constant(default);
    };
    let x = wiring.hidden(written);
    let ok = ok(wiring, x);
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, ok, 1.0));
    let default = wiring.hidden(Source::constant(default));
    Wire::from(Source::vector(
        VecOp::Choose { n: 2 },
        vec![pick, default, x],
    ))
}

/// The current core's warning for values written beside `<series>`.
const VALUES_OUTSIDE_SERIES: &str = "doenet-w0147";

/// The warning for a chart with no type it knows.
const NO_TYPE: &str = "cells-chart-no-type";

/// Its values from its children ([`plan_list`]); its type, lower-cased
/// and trimmed, when it is one of [`TYPES`], else none with a warning.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    // Its values are its pieces of text and its value children; a
    // `<title>`, a description or a label says what it is, and is left out
    // (CORE-REQUESTS row 199). With `<series>` children, its values are
    // theirs, series by series, each series its own (`numSeries`), and
    // values written beside them are not drawn, with a warning, as the
    // current core's `seriesData`.
    let mut values = Vec::with_capacity(attrs.children.len());
    let mut series = Vec::new();
    for piece in attrs.children {
        if let ListPiece::Element(p) = piece {
            match ctx.reference_type(p)? {
                Some(ComponentType::Series) => {
                    series.push(piece);
                    continue;
                }
                Some(
                    ComponentType::Title
                    | ComponentType::ShortDescription
                    | ComponentType::Description
                    | ComponentType::Label,
                ) => continue,
                _ => {}
            }
        }
        values.push(piece);
    }
    let n_series = series.len().max(1);
    let pieces = if series.is_empty() {
        values
    } else {
        if !values.is_empty() {
            ctx.warn(
                VALUES_OUTSIDE_SERIES,
                "A chart with `<series>` children draws only the values inside them, so values written beside a series were not drawn. Move them into a series of their own.",
            );
        }
        series
    };
    let (mut wiring, n) = plan_list(ctx, pieces, f64::INFINITY)?;
    let written = attrs.r#type.as_deref().map(|t| t.trim().to_lowercase());
    let r#type = match written.as_deref() {
        Some(t) if TYPES.contains(&t) => {
            let t = ctx.intern(t);
            Wire::given_text(GivenId::Attr(attr::r#type, 0), t)
        }
        Some(t) => {
            let w = ctx.warn(
                NO_TYPE,
                &format!(
                    "<chart type=\"{t}\"> is no chart type ({}): nothing is drawn",
                    TYPES.join(", ")
                ),
            );
            Wire::undefined(w)
        }
        None => {
            let w = ctx.warn(
                NO_TYPE,
                &format!(
                    "<chart> names no type ({}): nothing is drawn",
                    TYPES.join(", ")
                ),
            );
            Wire::undefined(w)
        }
    };
    let aspect_ratio = match ctx.reads_prop("aspectRatio") {
        // Positive, and a height at the widest it is drawn (850 pixels)
        // that is finite, as the current core checks it.
        true => checked(
            &mut wiring,
            attrs.aspectRatio,
            DEFAULT_ASPECT_RATIO,
            |w, x| {
                let zero = w.hidden(Source::constant(0.0));
                let positive = w.hidden(Source::computed(OpSpec::Lt, vec![zero, x]));
                let full = w.hidden(Source::constant(FULL_WIDTH));
                let height = w.hidden(Source::computed(OpSpec::Div, vec![full, x]));
                let finite = w.hidden(Source::computed(OpSpec::IsFinite, vec![height]));
                let x_finite = w.hidden(Source::computed(OpSpec::IsFinite, vec![x]));
                let both = w.hidden(Source::computed(OpSpec::Mul, vec![positive, finite]));
                w.hidden(Source::computed(OpSpec::Mul, vec![both, x_finite]))
            },
        ),
        false => Wire::absent(),
    };
    // Greater than 0 and at most 1: a fraction of its slot.
    let in_range = |text: &str| {
        text.trim()
            .parse::<f64>()
            .is_ok_and(|x| x > 0.0 && x <= 1.0)
    };
    if let Some(text) = ctx.written_attr_text("barWidth")
        && text.trim().parse::<f64>().is_ok()
        && !in_range(&text)
    {
        ctx.warn(
            BAR_WIDTH_INVALID,
            &format!(
                "<chart barWidth=\"{}\"> is no fraction of a slot (greater than 0 and at most 1): the bars are drawn {DEFAULT_BAR_WIDTH} wide",
                text.trim()
            ),
        );
    }
    let bar_width = match ctx.reads_prop("barWidth") {
        true => checked(&mut wiring, attrs.barWidth, DEFAULT_BAR_WIDTH, |w, x| {
            let zero = w.hidden(Source::constant(0.0));
            let positive = w.hidden(Source::computed(OpSpec::Lt, vec![zero, x]));
            let one = w.hidden(Source::constant(1.0));
            let over = w.hidden(Source::computed(OpSpec::Lt, vec![one, x]));
            let at_most = w.hidden(Source::computed(OpSpec::Not, vec![over]));
            w.hidden(Source::computed(OpSpec::Mul, vec![positive, at_most]))
        }),
        false => Wire::absent(),
    };
    let title = match ctx.reads_prop("title") {
        false => Wire::absent(),
        true => match ctx.kept_child_text(ComponentType::Title) {
            Some(Some(text)) => {
                let id = ctx.intern(&text);
                Source::Leaf(Leaf::GivenText(Some(id))).into()
            }
            _ => match ctx.kept_child(ComponentType::Title) {
                Some(title) => title
                    .port(crate::components::containers::title::VALUE)
                    .into(),
                None => {
                    let id = ctx.intern("");
                    Source::Leaf(Leaf::GivenText(Some(id))).into()
                }
            },
        },
    };
    let categories = match ctx.reads_prop("categories") {
        false => Wire::absent(),
        true => {
            let declared = ctx.written_attr_text("categories").unwrap_or_default();
            let declared: Vec<&str> = declared.split_whitespace().collect();
            let named = !matches!(written.as_deref(), Some("box" | "histogram"));
            let text = (0..if named { n } else { 0 })
                .map(|i| {
                    declared
                        .get(i)
                        .map_or((i + 1).to_string(), |c| c.to_string())
                })
                .collect::<Vec<_>>()
                .join(", ");
            let id = ctx.intern(&text);
            Source::Leaf(Leaf::GivenText(Some(id))).into()
        }
    };
    let (size, width) = if ctx.reads_prop("size") || ctx.reads_prop("width") {
        let l = layout_following(
            ctx,
            &mut wiring,
            attrs.size,
            attrs.width,
            attr::size,
            MEDIUM,
        )?;
        (l.size, l.width)
    } else {
        (Wire::absent(), Wire::absent())
    };
    wiring.set_planned(Planned {
        size,
        width,
        r#type,
        numSeries: Wire::constant(n_series as f64),
        aspectRatio: aspect_ratio,
        barWidth: bar_width,
        title,
        categories,
        decorative: Wire::scalar(attrs.decorative, GivenId::Attr(attr::decorative, 0)),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "chart.spec.rs"]
mod spec;
