//! `<chart>`: the data of a chart, its values or its `<series>`, as the
//! current core's `Chart.js` reads it. The current core draws a chart with
//! PreFigure (`prefigureXML`); the view sends what that drawing is made
//! from (`packages/utils/src/prefigure/cells/charts.ts`). Its values are its children, as a `<numberList>`'s
//! (ADR 0041): pieces of text, numbers and math, each read as the number
//! it is.

use super::{numbers_of_attribute, plan_list, texts_of_attribute};
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::OrRef;
use crate::components::containers::media::{MEDIUM, layout_following};
use crate::components::define::*;
use crate::dast::NodeId;
use crate::error::{Error, Result};
use crate::program::{OpSpec, SymKind, VecOp};

component! {
    /// `<chart type="bar">4 9 2</chart>`: a chart of the values `4`, `9`
    /// and `2`. Its `type` is one of `bar`, `line`, `scatter`, `pie`,
    /// `box` and `histogram`; with any other it has none, an error at
    /// `type` (one written empty, a warning there), and draws nothing. Its values are `values` (`value1`, ...), and `numSeries`
    /// the one series they make, or how many
    /// `<series>` children it has, each a series of its own.
    tags: ["chart"],
    flags: [copyable],
    // A chart says something only a short description tells a reader
    // who can't see it (DIAGNOSTICS-1.3, #4246).
    needs: Description,
    default_prop: values,
    props {
        // The live length (ADR 0129): fewer than its entries where a
        // collection among its values has fewer.
        numValues: list_len { rendered },
        // How many positions its values have, the longest series'; none on
        // a box plot or a histogram, whose positions are not its values.
        numPositions: by_planner { rendered, private },
        // Read by the viewer, which names the chart by it: one of
        // [`TYPES`], else a blank.
        r#type: by_planner { text, rendered },
        // Whether it draws a legend: it has a type, `legend` isn't false,
        // and a series holding values has a `<label>`.
        showLegend: by_planner { boolean },
        // Its axis labels' text, as a graph's: its last `<xLabel>` and
        // `<yLabel>`, empty with none.
        xLabel: by_planner { text },
        yLabel: by_planner { text },
        numSeries: by_planner,
        // The aspect ratio and the bars' width it is drawn with: as
        // written where the drawing can use it, else the current core's
        // default (1.5, 0.8).
        aspectRatio: by_planner { rendered },
        barWidth: by_planner { rendered },
        // Its last `<title>` child's text, else empty.
        title: by_planner { text, rendered },
        // Its size preset and its width in pixels, as a graph's (the
        // current core's `componentSize`); the preset made only where read
        // (ADR 0127).
        size: by_planner { text, derived },
        width: by_planner { rendered },
        // The extents its axes are asked for, NaN where none is written.
        xMinWritten: by_planner { rendered, private },
        xMaxWritten: by_planner { rendered, private },
        yMinWritten: by_planner { rendered, private },
        yMaxWritten: by_planner { rendered, private },
        // What `bins` lists: a count, or cut points, as one math.
        binsWritten: by_planner { rendered, private },
        // A histogram's cut points and the count in each bin, as its
        // drawing chooses them (#2960): empty on any other type.
        // The extents its axes are drawn with, as its drawing chooses
        // them (#2960): `xMin` and `xMax` only on a numeric horizontal
        // axis (a histogram's, or a line's or scatter's whose series give
        // `x`), none on a pie or a chart with no type.
        xMin: by_planner,
        yMin: by_planner,
        xMax: by_planner,
        yMax: by_planner,
        binEdges: by_planner { expr_when: binEdges },
        binCounts: by_planner { expr_when: binCounts },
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
        rendered: true,
        live: numValues,
        // The name of each of its positions, as the current core's: those
        // `categories` lists, read as texts, the rest their position (`1`,
        // `2`, ...).
        sequences: [categories],
        sequence_live: [categories: numPositions],
        // A prop of a chart, as the current core's.
        named: [values],
    }
    // Read by its drawing alone, which the view sends them to (#2925).
    presentation { closed, layout, showBorder, displayMode, horizontalAlign, legend, legendPosition, displayValues, markers }
    attributes {
        r#type: ChoiceOrRef(&TYPES),
        decorative: Flag(false),
        size: ChoiceOrRef(MEDIUM),
        width: LengthOrRef,
        aspectRatio: Value,
        barWidth: Value,
        categories: Entries,
        // Its drawing's bins and the extent of its axes (#2866).
        bins: Entries,
        xMin: Value,
        xMax: Value,
        yMin: Value,
        yMax: Value,
    }
    children: List,
    planner: Plan(plan),
}

/// The children that say what a chart is: none of its values.
pub(crate) const CHART_TEXTS: &[ComponentType] = &[
    ComponentType::Title,
    ComponentType::ShortDescription,
    ComponentType::Description,
    ComponentType::Label,
    ComponentType::AxisLabel,
];

/// Which of the children of a component of type `ty` are its values, their
/// types and whether each is hidden as written `types`, where some may not
/// be: a chart's `<series>` that aren't hidden alone when it has one, else
/// all but what says what it is ([`CHART_TEXTS`]).
pub(crate) fn which_are_values(
    ty: ComponentType,
    types: impl FnOnce() -> Vec<(Option<ComponentType>, bool)>,
) -> Option<Vec<bool>> {
    if ty != ComponentType::Chart {
        return None;
    }
    let types = types();
    let is_series = |&(ty, hidden): &(Option<ComponentType>, bool)| {
        ty == Some(ComponentType::Series) && !hidden
    };
    let series = types.iter().any(is_series);
    let is_value = |piece: &(Option<ComponentType>, bool)| match series {
        true => is_series(piece),
        false => !piece
            .0
            .is_some_and(|ty| CHART_TEXTS.contains(&ty) || ty == ComponentType::Series),
    };
    Some(types.iter().map(is_value).collect())
}

/// Whether a component of type `ty` may hold items that are lists: a
/// chart's series, which a repeat may make (DIAGNOSTICS-2.1).
pub(crate) fn items_may_be_lists(ty: ComponentType) -> bool {
    ty == ComponentType::Chart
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

/// The most series a repeat in a chart makes that are drawn.
const MAX_REPEATED_SERIES: usize = 64;

/// The current core's warning for values written beside `<series>`.
const VALUES_OUTSIDE_SERIES: &str = "doenet-w0147";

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
    // A repeat whose iterations each hold one `<series>` makes that many
    // series, as the current core's series children are those its
    // composites make; one whose count follows a value is refused, as its
    // series are not counted.
    // A hidden series is no series of the chart, nor is one in a hidden
    // group (chart.series), decided by what is written: a `hide` the run
    // decides is refused, as the series it leaves are not counted.
    let mut values = Vec::with_capacity(attrs.children.len());
    let mut series = Vec::new();
    let mut hidden_groups = Vec::new();
    // Axis labels a reference puts among its values: no values, and on a
    // pie a warning at the reference (#5325).
    let mut axis_refs = Vec::new();
    for piece in attrs.children {
        // What says what it is, a reference puts in: no value (#5325).
        if let ListPiece::Reference(p) = piece
            && let Ok(Some(ty)) = ctx.reference_type(p)
            && CHART_TEXTS.contains(&ty)
        {
            if ty == ComponentType::AxisLabel {
                axis_refs.push(p);
            }
            continue;
        }
        if let ListPiece::Element(p) = piece {
            let ty = ctx.reference_type(p)?;
            let hidden = || match ctx.child_hidden_as_written(p) {
                Some(hidden) => Ok(hidden),
                None => Err(Error::Unsupported(
                    "a <series> in a <chart> whose hide is written as other than true or false"
                        .into(),
                )),
            };
            match ty {
                Some(ComponentType::Series) => {
                    if !hidden()? {
                        series.push(piece);
                    }
                    continue;
                }
                Some(ty)
                    if ty.plays(crate::components::Role::Group)
                        && ctx.child_hidden_as_written(p) == Some(true) =>
                {
                    hidden_groups.push(values.len());
                    values.push(piece);
                    continue;
                }
                Some(ty) if CHART_TEXTS.contains(&ty) => continue,
                Some(ty)
                    if ty.structure_kind().is_some()
                        && matches!(ctx.repeat_objects(p, 0), Some((ComponentType::Series, _))) =>
                {
                    let Some((_, made)) = ctx
                        .written_items(p)
                        .filter(|&n| n <= MAX_REPEATED_SERIES)
                        .and_then(|n| ctx.live_repeat_objects(p, n))
                    else {
                        return Err(Error::Unsupported(format!(
                            "a <chart> of the <series> a repeat makes, unless the DoenetML fixes how many, at most {MAX_REPEATED_SERIES}"
                        )));
                    };
                    series.extend(made.into_iter().map(ListPiece::Element));
                    continue;
                }
                _ => {}
            }
        }
        values.push(piece);
    }
    // A hidden group is a value where the chart has no series, else
    // nothing.
    if !series.is_empty() {
        for &i in hidden_groups.iter().rev() {
            values.remove(i);
        }
    }
    let series_count = series.len();
    // What a legend names: each series, unless they are its values.
    let label_holders: Vec<RefId> = series
        .iter()
        .filter_map(|piece| match piece {
            ListPiece::Element(p) => Some(*p),
            _ => None,
        })
        .collect();
    let n_series = series_count.max(1);
    let pieces = if series.is_empty() {
        values
    } else {
        if !values.is_empty() {
            const MESSAGE: &str = "A chart with `<series>` children draws only the values inside them, so values written beside a series were not drawn. Move them into a series of their own.";
            // At the first one written as a tag or a reference (chart.md,
            // #5250), else at the chart.
            let first = values.iter().find_map(|piece| match piece {
                ListPiece::Element(p) | ListPiece::Reference(p) => {
                    ctx.piece_written(*p).map(|w| w.0)
                }
                _ => None,
            });
            match first {
                Some(node) => {
                    ctx.warn_at_attribute_of(node, None, VALUES_OUTSIDE_SERIES, MESSAGE, &[])
                }
                None => {
                    ctx.warn(VALUES_OUTSIDE_SERIES, MESSAGE);
                }
            }
        }
        series
    };
    // The type written as a keyword; one that names no chart is an error at
    // the attribute, and none (DIAGNOSTICS-2.8); so is one written with a
    // reference (TYPES-2.5).
    let (written, type_ref) = match attrs.r#type {
        Some(OrRef::Literal(t)) => (Some(t.to_string()), None),
        Some(OrRef::Ref(p)) => (None, Some(p)),
        None => (None, None),
    };
    // A value a reader decides may be no number, which has no place on
    // the chart meanwhile: an info at its reference (DIAGNOSTICS-2.9,
    // #5180).
    for (node, written) in ctx.content_refs_reading_an_input() {
        ctx.info_at_attribute_of(
            node,
            None,
            "cells-chart-value-from-input",
            &format!(
                "`{written}` is read from what a reader enters: while that isn't a number, it has no place on this chart"
            ),
            &[("reference", written.clone())],
        );
    }
    prefigure_value_warnings(ctx, written.as_deref(), &pieces);
    // A pie and a histogram draw their first series alone (CORE-REQUESTS
    // row 187).
    if n_series > 1 {
        match written.as_deref() {
            Some("pie") => {
                ctx.warn(
                    "doenet-w0152",
                    "A pie chart draws one series, so only the first was drawn. Chart the others separately, or use a type that draws several series at once.",
                );
            }
            Some("histogram") => {
                ctx.warn(
                    "doenet-w0157",
                    "A histogram draws one series, so only the first was drawn. Chart the others separately, or compare them with `type=\"box\"`.",
                );
            }
            _ => {}
        }
    }
    // How many values each series has, whose most are its positions.
    let mut lengths = Vec::with_capacity(series_count);
    if series_count > 0 {
        for piece in &pieces {
            if let ListPiece::Element(p) = piece
                && let Some(q) = ctx.ref_prop(*p, "numComponents")
            {
                lengths.push(q);
            }
        }
    }
    // Each series drawn, for the extents of its axes and a histogram's
    // bins; with none, its own values are its one series.
    let each_series: Vec<ListPiece> = if series_count > 0 {
        pieces.clone()
    } else {
        Vec::new()
    };
    let bins_written = attrs.bins.clone();
    let (mut wiring, n) = plan_list(ctx, pieces, f64::INFINITY)?;
    let (r#type, has_type) = match (written.as_deref(), type_ref) {
        (Some(t), _) => {
            let t = ctx.intern(t);
            (
                Wire::given_text(GivenId::Attr(attr::r#type, 0), t),
                wiring.hidden(Source::constant(1.0)),
            )
        }
        // Written with a reference: an error at the attribute, read as not
        // written, the one diagnostic, and the chart draws nothing (TYPES-2.5,
        // chart.type). Its data are what they would be with a type.
        (None, Some(_)) => {
            ctx.error_not_boxing(&Error::AttributeWrittenAsReference {
                attr: "type".into(),
            });
            (
                Wire::from(Source::Leaf(Leaf::missing_text())),
                wiring.hidden(Source::constant(0.0)),
            )
        }
        // None written: an attribute it can't work without, an error at it,
        // boxing it (DIAGNOSTICS-2.1, #5235).
        (None, None) if ctx.written_attr_text("type").is_none() && !ctx.attr_emptied("type") => {
            return Err(Error::MissingAttribute {
                tag: "chart".into(),
                attr: "type".into(),
                why: format!("nothing says how to draw its values ({})", TYPES.join(", ")),
            });
        }
        // One written that names no chart is the error at the attribute,
        // and one written empty the warning there, the one diagnostic
        // (DIAGNOSTICS-2.8, chart.md, #5250).
        (None, None) => (
            Wire::from(Source::Leaf(Leaf::missing_text())),
            wiring.hidden(Source::constant(0.0)),
        ),
    };
    let show_legend = show_legend(ctx, &mut wiring, &label_holders, has_type)?;
    prefigure_warnings(ctx, written.as_deref());
    if written.as_deref() == Some("pie") {
        for p in axis_refs {
            if let Some((node, _)) = ctx.piece_written(p) {
                ctx.warn_at_attribute_of(
                    node,
                    None,
                    "doenet-w0153",
                    "A pie chart has no axes, so an `<xLabel>` or `<yLabel>` was not drawn. Put the text in a `<title>` instead, or in prose beside the chart.",
                    &[],
                );
            }
        }
    }
    // Positive, and a height at the widest it is drawn (850 pixels) that
    // is finite, as the current core checks it.
    let aspect_ratio = checked(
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
    );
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
        // An error at it, read as not written (DIAGNOSTICS-2.8, #5234).
        ctx.error_at_attribute(
            "barWidth",
            BAR_WIDTH_INVALID,
            &format!(
                "<chart barWidth=\"{}\"> is no fraction of a slot (greater than 0 and at most 1): the bars are drawn {DEFAULT_BAR_WIDTH} wide",
                text.trim()
            ),
            &[("barWidth", text.trim().to_string())],
        );
    }
    // One a reader may make no fraction of a slot (DIAGNOSTICS-2.9, #5180).
    if let Some(width) = attrs.barWidth.as_ref()
        && ctx
            .input_may_leave_invalid(width, |x| x > 0.0 && x <= 1.0)
            .is_some()
    {
        ctx.info_at_attribute(
            Some("barWidth"),
            "cells-setting-default",
            &format!(
                "`barWidth` is read from what a reader enters: while that is no fraction of a slot (greater than 0 and at most 1), the bars are drawn {DEFAULT_BAR_WIDTH} wide"
            ),
            &crate::diagnostics::meanwhile_args(
                "barWidth",
                crate::diagnostics::Meanwhile::Default(&DEFAULT_BAR_WIDTH.to_string()),
            ),
        );
    }
    let bar_width = checked(&mut wiring, attrs.barWidth, DEFAULT_BAR_WIDTH, |w, x| {
        let zero = w.hidden(Source::constant(0.0));
        let positive = w.hidden(Source::computed(OpSpec::Lt, vec![zero, x]));
        let one = w.hidden(Source::constant(1.0));
        let over = w.hidden(Source::computed(OpSpec::Lt, vec![one, x]));
        let at_most = w.hidden(Source::computed(OpSpec::Not, vec![over]));
        w.hidden(Source::computed(OpSpec::Mul, vec![positive, at_most]))
    });
    // A hidden title is no title (chart.title): decided at compile where
    // its `hide` is written as a literal, else as the run decides.
    let title_hidden = ctx.kept_child_hidden_as_written(ComponentType::Title);
    let title: Wire = match ctx.kept_child_text(ComponentType::Title) {
        _ if title_hidden == Some(Some(true)) => {
            let id = ctx.intern("");
            Source::Leaf(Leaf::GivenText(Some(id))).into()
        }
        Some(Some(text)) if title_hidden != Some(None) => {
            let id = ctx.intern(&text);
            Source::Leaf(Leaf::GivenText(Some(id))).into()
        }
        _ => match ctx.kept_child(ComponentType::Title) {
            Some(title) => {
                let text = title.port(crate::components::containers::title::VALUE);
                match title_hidden {
                    Some(None) => {
                        let text = wiring.hidden(text);
                        let hide =
                            wiring.hidden(title.port(crate::components::containers::title::HIDE));
                        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, hide, 1.0));
                        let empty = ctx.intern("");
                        let empty = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(empty))));
                        Wire::from(Source::vector(
                            VecOp::Choose { n: 2 },
                            vec![pick, text, empty],
                        ))
                    }
                    _ => text.into(),
                }
            }
            None => {
                let id = ctx.intern("");
                Source::Leaf(Leaf::GivenText(Some(id))).into()
            }
        },
    };
    let named = !matches!(written.as_deref(), Some("box" | "histogram"));
    let positions = plan_categories(ctx, &mut wiring, attrs.categories, n, named, &lengths)?;
    let layout = layout_following(ctx, &mut wiring, attrs.size, attrs.width, MEDIUM, false)?;
    let bins = numbers_of_attribute(ctx, &mut wiring, attrs.bins)?;
    // What a histogram bins: its first series, else its own values.
    let binned = match each_series.first() {
        Some(first) => numbers_of_attribute(ctx, &mut wiring, vec![first.clone()])?,
        None => own_values(&mut wiring, n),
    };
    let binned = wiring.hidden_wire(binned);
    let bounds = axis_bounds(
        ctx,
        &mut wiring,
        written.as_deref(),
        each_series,
        binned,
        bins_written.clone(),
        [
            attrs.xMin.clone(),
            attrs.yMin.clone(),
            attrs.xMax.clone(),
            attrs.yMax.clone(),
        ],
    )?;
    let (bin_edges, bin_counts) =
        histogram_bins(ctx, &mut wiring, written.as_deref(), binned, bins_written)?;
    let extent = |source: Option<Source>| source.map_or(Wire::absent(), Wire::from);
    wiring.set_planned(Planned {
        size: layout.size,
        width: layout.width,
        xMinWritten: extent(attrs.xMin),
        xMaxWritten: extent(attrs.xMax),
        yMinWritten: extent(attrs.yMin),
        yMaxWritten: extent(attrs.yMax),
        binsWritten: bins,
        xMin: bounds[0].clone(),
        yMin: bounds[1].clone(),
        xMax: bounds[2].clone(),
        yMax: bounds[3].clone(),
        binEdges: bin_edges,
        binCounts: bin_counts,
        r#type,
        numSeries: Wire::constant(n_series as f64),
        aspectRatio: aspect_ratio,
        barWidth: bar_width,
        title,
        numPositions: positions,
        decorative: Wire::scalar(attrs.decorative, GivenId::Attr(attr::decorative, 0)),
        showLegend: show_legend,
        xLabel: crate::components::containers::graph::axis_label(ctx, "xLabel"),
        yLabel: crate::components::containers::graph::axis_label(ctx, "yLabel"),
    });
    Ok(wiring)
}

/// Its own `n` values as one math, a list of those live
/// ([`SymKind::LiveList`]).
fn own_values(wiring: &mut ElemWiring, n: usize) -> Wire {
    let mut args = vec![Props::PORTS.numValues];
    args.extend((0..n).map(|k| wiring.entry(k)));
    Wire::computed(
        OpSpec::Sym(SymKind::LiveList {
            n: crate::limits::two_bytes(n),
            width: 1,
            bracket: crate::sym::Bracketed::None,
            kinds: 0,
        }),
        args,
    )
}

/// The extents its axes are drawn with (#2960), `[xMin, yMin, xMax,
/// yMax]`, on a chart of `type` of the `<series>` `series` or, with none,
/// its own values `values` (a list), `bins` written and `written` the extents asked
/// for ([`SymKind::ChartBound`]); none on a pie or with no type, nor on a
/// line or scatter with a series a repeat makes, whose `x` isn't read.
fn axis_bounds(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    r#type: Option<&str>,
    series: Vec<ListPiece>,
    values: Port,
    bins: Vec<ListPiece>,
    written: [Option<Source>; 4],
) -> Result<[Wire; 4]> {
    use crate::program::chart_scale::ChartKind;
    let written_lower = |ctx: &PlanCtx<'_, '_>, name: &str| {
        ctx.written_attr_text(name)
            .map(|t| t.trim().to_ascii_lowercase())
    };
    let kind = match r#type {
        Some("bar") => ChartKind::Bar {
            stacked: written_lower(ctx, "layout").as_deref() == Some("stacked"),
        },
        Some("box") => ChartKind::Box,
        Some("histogram") => ChartKind::Histogram {
            right: written_lower(ctx, "closed").as_deref() == Some("right"),
        },
        Some("line" | "scatter") => ChartKind::Point,
        _ => {
            return Ok([
                Wire::missing(),
                Wire::missing(),
                Wire::missing(),
                Wire::missing(),
            ]);
        }
    };
    let mut args = Vec::new();
    for w in written {
        let w = w.map_or(Wire::missing(), Wire::from);
        args.push(wiring.hidden_wire(w));
    }
    let bins = numbers_of_attribute(ctx, wiring, bins)?;
    args.push(wiring.hidden_wire(bins));
    if series.is_empty() {
        args.push(values);
        args.push(wiring.hidden_wire(Wire::missing()));
    } else {
        for piece in series {
            let ListPiece::Element(p) = piece.clone() else {
                return Err(Error::Unsupported(
                    "a <chart>'s series that is no <series>".into(),
                ));
            };
            let prop = |ctx: &mut PlanCtx<'_, '_>, name: &str| {
                ctx.ref_prop(p, name)
                    .ok_or_else(|| Error::Unsupported(format!("a <chart>'s series with no {name}")))
            };
            let values = numbers_of_attribute(ctx, wiring, vec![piece])?;
            args.push(wiring.hidden_wire(values));
            // Its `x`, where it is written: as text, or by a reference on
            // a series written as one. A series a repeat makes isn't looked
            // at, so a line's or scatter's extents are blank with one.
            let x = match ctx.ref_attr_written(p, "x") {
                Some(None) => Wire::missing(),
                Some(Some(_)) => {
                    let x = prop(ctx, "x")?;
                    numbers_of_attribute(ctx, wiring, vec![ListPiece::Reference(x)])?
                }
                None if ctx.ref_written_alone(p) => {
                    let x = prop(ctx, "x")?;
                    numbers_of_attribute(ctx, wiring, vec![ListPiece::Reference(x)])?
                }
                None if kind == ChartKind::Point => {
                    return Ok([
                        Wire::missing(),
                        Wire::missing(),
                        Wire::missing(),
                        Wire::missing(),
                    ]);
                }
                None => Wire::missing(),
            };
            args.push(wiring.hidden_wire(x));
        }
    }
    Ok([0u8, 1, 2, 3].map(|which| {
        Wire::computed(
            OpSpec::Sym(SymKind::ChartBound { kind, which }),
            args.clone(),
        )
    }))
}

/// A histogram's cut points and counts (#2960), of the values `binned`,
/// a list, with `bins` written, as the current core's drawing chooses them
/// ([`crate::program::chart_scale::histogram`]); empty lists on a chart of
/// another type.
fn histogram_bins(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    r#type: Option<&str>,
    binned: Port,
    bins: Vec<ListPiece>,
) -> Result<(Wire, Wire)> {
    use crate::program::ChartDatum;
    let (values, bins) = if r#type == Some("histogram") {
        (binned, numbers_of_attribute(ctx, wiring, bins)?)
    } else {
        (wiring.hidden_wire(Wire::missing()), Wire::missing())
    };
    let right = ctx
        .written_attr_text("closed")
        .is_some_and(|t| t.trim().eq_ignore_ascii_case("right"));
    let bins = wiring.hidden_wire(bins);
    let datum = |datum| {
        Wire::computed(
            OpSpec::Sym(SymKind::ChartData { datum }),
            vec![values, bins],
        )
    };
    Ok((
        datum(ChartDatum::BinEdges { right }),
        datum(ChartDatum::BinCounts { right }),
    ))
}

/// Whether it draws a legend (chart.legend): it has a type (`has_type`),
/// `legend` isn't written false, and one of its series (`series`)
/// holding values has a `<label>`, a label that isn't empty.
fn show_legend(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    series: &[RefId],
    has_type: Port,
) -> Result<Wire> {
    let off = ctx
        .written_attr_text("legend")
        .is_some_and(|t| t.trim().eq_ignore_ascii_case("false"));
    if off || series.is_empty() {
        return Ok(Wire::constant(0.0));
    }
    let empty = ctx.intern("");
    let empty = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(empty))));
    let zero = wiring.hidden(Source::constant(0.0));
    let equals = OpSpec::Sym(SymKind::TextEquals {
        case_insensitive: false,
        matching: crate::program::TextMatch::Whole,
        blanks: true,
    });
    let mut any = zero;
    for &p in series {
        let (Some(label), Some(n)) = (ctx.ref_prop(p, "label"), ctx.ref_prop(p, "numComponents"))
        else {
            continue;
        };
        let label = wiring.hidden(Source::reference(label));
        let unlabeled = wiring.hidden(Source::computed(equals, vec![label, empty]));
        let labeled = wiring.hidden(Source::computed(OpSpec::Not, vec![unlabeled]));
        let n = wiring.hidden(Source::reference(n));
        let holds = wiring.hidden(Source::computed(OpSpec::Lt, vec![zero, n]));
        let both = wiring.hidden(Source::computed(OpSpec::Mul, vec![labeled, holds]));
        any = wiring.hidden(Source::computed(OpSpec::Max, vec![any, both]));
    }
    Ok(Wire::computed(OpSpec::Mul, vec![any, has_type]))
}

/// The names of its positions, one per entry of its `n` values: those
/// `pieces` lists, each other its position; and how many positions there
/// are, none unless `named`, else as many as its values or the most of
/// `lengths`, its series'.
fn plan_categories(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    pieces: Vec<ListPiece>,
    n: usize,
    named: bool,
    lengths: &[RefId],
) -> Result<Wire> {
    let positions = match (named, lengths) {
        (false, _) => Source::constant(0.0),
        (true, []) => Source::own(Props::PORTS.numValues),
        (true, _) => {
            let mut most = wiring.hidden(Source::constant(0.0));
            for &q in lengths {
                let q = wiring.hidden(Source::reference(q));
                most = wiring.hidden(Source::computed(OpSpec::Max, vec![most, q]));
            }
            Source::own(most)
        }
    };
    let positions = wiring.hidden(positions);
    let (declared, live) = if named {
        texts_of_attribute(ctx, wiring, attr::categories, pieces)?
    } else {
        Default::default()
    };
    // Each its own name where the DoenetML fixes how many of each there are.
    if live.is_none() && lengths.is_empty() && !wiring.varies() {
        let names = (0..n).map(|j| match declared.get(j) {
            Some(&name) => Wire::own(name),
            None => {
                let own = ctx.intern(&(j + 1).to_string());
                Source::Leaf(Leaf::GivenText(Some(own))).into()
            }
        });
        let names = names.collect();
        wiring.set_sequence("categories", names);
        return Ok(Wire::own(positions));
    }
    let one = wiring.hidden(Source::constant(1.0));
    let two = wiring.hidden(Source::constant(2.0));
    let mut names = Vec::with_capacity(n);
    for j in 1..=n {
        let own = ctx.intern(&j.to_string());
        let own = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(own))));
        // 1 for the one written, 2 for the position, past both where
        // there is no such position.
        let at = wiring.hidden(Source::constant(j as f64));
        let past = wiring.hidden(Source::computed(OpSpec::Lt, vec![positions, at]));
        let past = wiring.hidden(Source::computed(OpSpec::Mul, vec![past, two]));
        let (name, unnamed) = match declared.get(j - 1) {
            None => (own, one),
            Some(&name) => (
                name,
                match live {
                    Some(live) => wiring.hidden(Source::computed(OpSpec::Lt, vec![live, at])),
                    None => wiring.hidden(Source::constant(0.0)),
                },
            ),
        };
        let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![one, unnamed]));
        let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![pick, past]));
        names.push(Wire::from(Source::vector(
            VecOp::Choose { n: 2 },
            vec![pick, name, own],
        )));
    }
    wiring.set_sequence("categories", names);
    Ok(Wire::own(positions))
}

/// The most bins a histogram's `bins` may ask for (`MAX_REQUESTED_BINS`).
const MAX_BINS: f64 = 1000.0;

/// What PreFigure, which draws every chart, would warn of, decided from
/// what is written (CORE-REQUESTS row 187): an axis name on a pie
/// (`doenet-w0153`); `categories` on a box plot or a histogram
/// (`doenet-w0155`, `doenet-w0160`); and on a histogram, a `barWidth`
/// (`doenet-w0161`) and `bins` that are neither a whole count from 1 to
/// 1000 nor cut points that climb (`doenet-w0158`, `doenet-w0159`), each
/// at its attribute. What its values written as text say:
/// [`prefigure_value_warnings`].
fn prefigure_warnings(ctx: &mut PlanCtx<'_, '_>, r#type: Option<&str>) {
    let categories = ctx
        .written_attr_text("categories")
        .is_some_and(|t| !t.trim().is_empty());
    match r#type {
        Some("pie") => {
            // At the label that isn't drawn (chart.md, #5250).
            for tag in ["xLabel", "yLabel"] {
                if let Some(label) = ctx.last_child_written(tag) {
                    ctx.warn_at_child(
                        &label,
                        "doenet-w0153",
                        |_| "A pie chart has no axes, so an `<xLabel>` or `<yLabel>` was not drawn. Put the text in a `<title>` instead, or in prose beside the chart.".into(),
                        &[],
                    );
                }
            }
        }
        Some("box") if categories => {
            ctx.warn_at_attribute(
                "categories",
                "doenet-w0155",
                "A box plot names each of its boxes after the series it was drawn from, so `categories` was not used. Give each `<series>` a `<label>` instead.",
                &[],
            );
        }
        Some("histogram") => {
            if categories {
                ctx.warn_at_attribute(
                    "categories",
                    "doenet-w0160",
                    "A histogram names its bars by the cut points they run between, so `categories` was not used. Give `bins` the cut points you want instead.",
                    &[],
                );
            }
            if ctx.written_attr_nodes("barWidth").is_some() {
                ctx.warn_at_attribute(
                    "barWidth",
                    "doenet-w0161",
                    "A histogram's bars are adjacent, with no gap between them, so `barWidth` was not used. Give `bins` fewer cut points to draw wider bars.",
                    &[],
                );
            }
            let Some(text) = ctx.written_attr_text("bins") else {
                return;
            };
            // Each a finite number, or none for one that isn't.
            let bins: Vec<Option<f64>> = text
                .split(|c: char| c.is_whitespace() || c == ',')
                .filter(|t| !t.is_empty())
                .map(|t| t.parse::<f64>().ok().filter(|v| v.is_finite()))
                .collect();
            match bins[..] {
                [n] if !n.is_some_and(|n| n.fract() == 0.0 && (1.0..=MAX_BINS).contains(&n)) => {
                    let given = text.trim().to_string();
                    ctx.warn_at_attribute(
                        "bins",
                        "doenet-w0158",
                        &format!(
                            "`bins` must be a whole number of bins from 1 to {MAX_BINS}, or two or more cut points, but {given} was given. Choosing bins from the data instead."
                        ),
                        &[("bins", given.clone()), ("maximum", MAX_BINS.to_string())],
                    );
                }
                [_, _, ..]
                    if bins.iter().any(Option::is_none) || bins.windows(2).any(|w| w[1] < w[0]) =>
                {
                    ctx.warn_at_attribute(
                        "bins",
                        "doenet-w0159",
                        "Each `bins` cut point must be a finite number at least as large as the one before it. Choosing bins from the data instead.",
                        &[],
                    );
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// What PreFigure would warn of a chart's values, where they are all
/// written as text, so the DoenetML decides them (CORE-REQUESTS row 187):
/// a value that is no finite number gets no bar, slice, point or place in
/// a box or a bin (`doenet-w0144`, `w0149`, `w0148`, `w0154`, `w0156`); on
/// a pie, a negative value no slice (`doenet-w0150`) and values with no
/// positive total none at all (`doenet-w0151`). Each at the chart. Values
/// a reference gives are the run's (ADR 0013).
fn prefigure_value_warnings(ctx: &mut PlanCtx<'_, '_>, r#type: Option<&str>, pieces: &[ListPiece]) {
    let Some(r#type) = r#type else { return };
    // Each value's text, and the tag it is written as, if any: a `<math>`
    // or a `<number>` of text alone (chart.md, #5250). A title or a label
    // a reference puts among them is no value.
    let mut texts: Vec<(String, Option<NodeId>)> = Vec::new();
    for piece in pieces {
        match piece {
            ListPiece::Text(text) => texts.extend(
                (text.split(',').map(str::trim))
                    .filter(|t| !t.is_empty())
                    .map(|t| (t.to_string(), None)),
            ),
            ListPiece::Element(p) | ListPiece::Reference(p) => {
                let ty = ctx.reference_type(*p).ok().flatten();
                if ty.is_some_and(|ty| CHART_TEXTS.contains(&ty)) {
                    continue;
                }
                let tag = matches!(piece, ListPiece::Element(_))
                    && matches!(ty, Some(ComponentType::Math | ComponentType::Number));
                match ctx.piece_written(*p) {
                    Some((node, Some(text))) if tag => {
                        texts.push((text.trim().to_string(), Some(node)))
                    }
                    _ => return,
                }
            }
            ListPiece::Math(_) => return,
        }
    }
    let mut engine = crate::sym::Engine::new();
    // Each value as a number, none for one that is no finite number.
    let values: Vec<Option<f64>> = texts
        .iter()
        .map(|(t, _)| {
            t.parse::<f64>()
                .ok()
                .or_else(|| engine.parse(t).ok().map(|h| engine.evaluate(h, None)))
                .filter(|v| v.is_finite())
        })
        .collect();
    let undrawn = values.iter().any(Option::is_none);
    // At the first tag that isn't a number, else at the chart.
    let undrawn_at = (values.iter().zip(&texts))
        .find_map(|(v, (_, node))| v.is_none().then_some(*node).flatten());
    let not_drawn: Option<(&'static str, &str)> = match r#type {
        "bar" => Some((
            "doenet-w0144",
            "A bar chart draws no bar for a value that is not a finite number, so those places on the chart are empty rather than zero.",
        )),
        "pie" => Some((
            "doenet-w0149",
            "A pie chart draws no slice for a value that is not a finite number, and leaves it out of the total.",
        )),
        "line" | "scatter" => Some((
            "doenet-w0148",
            "A point needs a finite number for both coordinates, so values with no coordinate beside them, and coordinates with no value, were not drawn.",
        )),
        "box" => Some((
            "doenet-w0154",
            "A box plot summarizes finite numbers, so an observation that is not one was left out of its summary.",
        )),
        "histogram" => Some((
            "doenet-w0156",
            "A histogram counts finite numbers, so an observation that is not one fell in no bin.",
        )),
        _ => None,
    };
    if undrawn && let Some((code, message)) = not_drawn {
        match undrawn_at {
            Some(node) => ctx.warn_at_attribute_of(node, None, code, message, &[]),
            None => {
                ctx.warn(code, message);
            }
        }
    }
    if r#type == "pie" {
        let finite: Vec<f64> = values.iter().flatten().copied().collect();
        if finite.iter().any(|&v| v < 0.0) {
            ctx.warn(
                "doenet-w0150",
                "A slice is a share of a total, so a pie chart draws no slice for a negative value and leaves it out of the total.",
            );
        }
        let counted: Vec<f64> = finite.into_iter().filter(|&v| v >= 0.0).collect();
        // Finite and at least 0, so the sum is a number.
        if !counted.is_empty() && counted.iter().sum::<f64>() <= 0.0 {
            ctx.warn(
                "doenet-w0151",
                "The values of this pie chart total zero, so there are no shares to draw. A pie needs at least one value above zero.",
            );
        }
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "chart.spec.rs"]
mod spec;
