//! `<graph>`: the container shapes are drawn in, its visible ranges, and
//! their scales (ADR 0084).

use super::media::{MEDIUM, Shown, layout_following};
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::Renders;
use crate::components::define::*;
use crate::error::Result;
use crate::program::{Post, VecOp};

component! {
    /// `<graph>`: its x and y range, and their scales. With
    /// `identicalAxisScales` and an `aspectRatio`, the ranges the author
    /// left out follow from those given and the ratio, as the current
    /// core's `Graph.js` computes them; without an `aspectRatio`, the ratio
    /// follows from the scales.
    tags: ["graph"],
    flags: [container, gathered_whole],
    encloses: Graph(xmin, xmax, ymin, ymax),
    needs: Description,
    list_item: Top,
    props {
        // Pan and zoom request all four.
        xmin: by_planner { interactive, rendered },
        xmax: by_planner { interactive, rendered },
        ymin: by_planner { interactive, rendered },
        ymax: by_planner { interactive, rendered },
        // `xmax - xmin`; a request keeps the midpoint and moves both ends,
        // and is refused for a scale that is not finite and positive.
        xScale: computed(OpSpec::Vec(VecOp::Span), [xmin, xmax]),
        yScale: computed(OpSpec::Vec(VecOp::Span), [ymin, ymax]),
        // What a function's curve is sampled over: past each side by a
        // tenth of the width, as the current core's curve (its `curve.tsx`,
        // CORE-REQUESTS row 29); a flipped one's, of the height.
        xPast: computed(OpSpec::Mul, [xScale, (0.1)]) { private },
        yPast: computed(OpSpec::Mul, [yScale, (0.1)]) { private },
        curveXmin: computed(OpSpec::Sub, [xmin, xPast]) { private },
        curveXmax: computed(OpSpec::Add, [xmax, xPast]) { private },
        curveYmin: computed(OpSpec::Sub, [ymin, yPast]) { private },
        curveYmax: computed(OpSpec::Add, [ymax, yPast]) { private },
        // Width over height.
        aspectRatio: by_planner { rendered },
        // Its layout, as an image's (ADR 0078, ADR 0100): a size preset,
        // its width in pixels, and how it aligns and displays. The
        // renderer draws all but the preset (#3345).
        size: by_planner { text },
        width: by_planner { text, rendered },
        horizontalAlign: choice(&["center", "left", "right"]) { rendered },
        displayMode: choice(&["block", "inline"]) { rendered },
        // What it shows, each a 0/1 value a reference may give (ADR 0100):
        // a tick label shows as its axis's ticks do unless given.
        displayXAxis: by_planner { rendered },
        displayYAxis: by_planner { rendered },
        displayXAxisTicks: by_planner { rendered },
        displayYAxisTicks: by_planner { rendered },
        displayXAxisTickLabels: by_planner { rendered },
        displayYAxisTickLabels: by_planner { rendered },
        showNavigation: by_planner { rendered },
        showBorder: by_planner { rendered },
        // Whether a pan or a zoom is refused: `fixAxes`, or `fixed`,
        // planned with what holds it (`plan/fix.rs`).
        fixAxes: by_planner { rendered },
        // Where its axes' labels sit, and its grid, settings written as a
        // text (ADR 0089, ADR 0100). A grid may instead be two spacings,
        // held by `xGridSpacing` and `yGridSpacing` (missing otherwise).
        xLabelPosition: choice(&["right", "left"]) { rendered },
        yLabelPosition: choice(&["top", "bottom"]) { rendered },
        yLabelAlignment: choice(&["left", "right"]) { rendered },
        // Whether it describes nothing, so needs no short description
        // (#3000), as an image's.
        decorative: by_planner { rendered },
        // Its axis labels' text: its last `<xLabel>` and `<yLabel>`
        // child's value, blank with none (#3000). The view draws the
        // child, with its math typeset.
        xLabel: by_planner { text },
        yLabel: by_planner { text },
        // A factor its ticks are counted in (`xTickScaleFactor="pi"`):
        // the math written, which the renderer reads; blank with none.
        xTickScaleFactor: by_planner { expr_of: xTickScaleFactor, rendered },
        yTickScaleFactor: by_planner { expr_of: yTickScaleFactor, rendered },
        // How much of each axis is drawn, when it is (graph.half-axis,
        // #5630): 1 all of it, 2 its positive half, 3 its negative half; 0
        // none. Its `displayXAxis` is whether it is drawn. The view's alone,
        // as the current core's portion, which the renderer reads.
        xAxisPortion: by_planner { rendered, private },
        yAxisPortion: by_planner { rendered, private },
        // Where the values a reference's property makes in it (`$m.value`)
        // are drawn, each at its place among its references (`RowAnchor`):
        // state where it has one, moved by a drag (graph.anchor, #2934).
        valueAnchors: by_planner { private, written_by_action, expr_of: valueAnchors },
        // Read by the view, no property (a reference to it is unknown, as
        // on the current core).
        grid: choice(&["none", "medium", "dense", "true=medium", "false=none", "=medium", "#numbers=xGridSpacing,yGridSpacing"]) { rendered, private },
        // A grid's spacings, when given as two positive numbers (ADR 0100).
        xGridSpacing: by_planner { rendered },
        yGridSpacing: by_planner { rendered },
        // Attributes read back as the current core shows them (ADR 0124).
        identicalAxisScales: echo("false"),
        addControls: echo_choice(&["none", "all", "slidersonly=slidersOnly", "inputsonly=inputsOnly", "true=all", "false=none"]),
        controlsPosition: echo_choice(&["left", "bottom", "right", "top"]),
        hideOffGraphIndicators: echo("false"),
        renderer: echo_choice(&["doenet", "prefigure"]),
    }
    // The current core's names of the ranges (`$g.yMax`).
    alternate_names {
        xMin: xmin,
        xMax: xmax,
        yMin: ymin,
        yMax: ymax,
    }
    // Which renderer draws it (`doenet`, `prefigure`), and its panel of
    // controls for what a reader may move in it (`addControls`, where it
    // sits, `controlsPosition`, CORE-REQUESTS row 198): presentation, as
    // written (ADR 0089).
    presentation { renderer, addControls, controlsPosition, hideOffGraphIndicators }
    // How it is laid out and what it shows, which the renderer reads.
    attributes {
        xmin: Value,
        xmax: Value,
        ymin: Value,
        ymax: Value,
        aspectRatio: Scalar,
        identicalAxisScales: LiteralFlag,
        size: ChoiceOrRef(MEDIUM),
        width: LengthOrRef,
        displayXAxis: FlagOrWords(AXIS_WORDS),
        displayYAxis: FlagOrWords(AXIS_WORDS),
        displayXAxisTicks: OptFlag,
        displayYAxisTicks: OptFlag,
        displayXAxisTickLabels: OptFlag,
        displayYAxisTickLabels: OptFlag,
        showNavigation: OptFlag,
        showBorder: OptFlag,
        decorative: Flag(false),
        xTickScaleFactor: Math,
        yTickScaleFactor: Math,
    }
    // Where its values are drawn (`valueAnchors`), saved with the page.
    params { VALUE_ANCHORS }
    planner: Plan(plan),
}

/// An `aspectRatio` written as a number that isn't above 0.
const ASPECT_RATIO_NOT_POSITIVE: &str = "doenet-e0112";

/// Whether the `aspectRatio` written is literal text that is no number
/// above 0: an error at it, read as not written (DIAGNOSTICS-2.8, #3072,
/// #5234, #5854).
pub(super) fn ratio_refused(ctx: &mut PlanCtx<'_, '_>) -> bool {
    if ctx.literal_not_a_number("aspectRatio") {
        return true;
    }
    let Some(text) = ctx.written_attr_text("aspectRatio") else {
        return false;
    };
    let text = text.trim();
    if crate::compile::constant_math(text).is_none_or(|r| r.is_finite() && r > 0.0) {
        return false;
    }
    ctx.error_at_attribute(
        "aspectRatio",
        ASPECT_RATIO_NOT_POSITIVE,
        &format!("`aspectRatio` is {text}, which isn't above 0, so it is read as not written."),
        &[("value", text.to_string())],
    );
    true
}

/// Whether what a reader enters may leave `aspectRatio`, written `ratio`,
/// no number above 0: an info at it, `shown` drawn meanwhile as if it
/// weren't written (DIAGNOSTICS-2.9, #5180).
pub(super) fn ratio_from_a_reader(ctx: &mut PlanCtx<'_, '_>, ratio: &Source, shown: &str) -> bool {
    use crate::diagnostics::Meanwhile;
    let decides = ctx
        .input_may_leave_invalid(ratio, |r| r.is_finite() && r > 0.0)
        .is_some();
    if decides {
        ctx.info_at_attribute(
            Some("aspectRatio"),
            "cells-setting-default",
            &format!(
                "`aspectRatio` is read from what a reader enters: while that is no positive number, the {shown} is drawn as if it weren't written"
            ),
            &crate::diagnostics::meanwhile_args("aspectRatio", Meanwhile::Unwritten),
        );
    }
    decides
}

/// `ratio` while it is a number above 0, else `unwritten`.
pub(super) fn positive_or(wiring: &mut ElemWiring, ratio: Source, unwritten: f64) -> Source {
    let x = wiring.hidden(ratio);
    let zero = wiring.hidden(Source::constant(0.0));
    let positive = wiring.hidden(Source::computed(OpSpec::Lt, vec![zero, x]));
    let finite = wiring.hidden(Source::computed(OpSpec::IsFinite, vec![x]));
    let ok = wiring.hidden(Source::computed(OpSpec::Mul, vec![positive, finite]));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, ok, 1.0));
    let unwritten = wiring.hidden(Source::constant(unwritten));
    let args = vec![pick, unwritten, x];
    Source::own(wiring.hidden(Source::vector(VecOp::Choose { n: 2 }, args)))
}

/// The ranges as given, each its default (±10) when not, and the aspect
/// ratio: given, else 1; from the scales with `identicalAxisScales` and
/// no `aspectRatio`. With both, a range not given follows from the
/// others, `Graph.js`' `xMin` to `yMax`, until a request writes a value
/// of its own.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let mut a = Attrs::of(ctx.record());
    if ratio_refused(ctx) {
        a.aspectRatio = None;
    }
    prefigure_warnings(ctx);
    // A size, a width or a ratio read from what a reader enters can be
    // none it reads: an info at it, at load, the graph drawn as if it
    // weren't written meanwhile (graph.size, DIAGNOSTICS-2.9, #5180).
    use crate::diagnostics::Meanwhile;
    // One that can't change and is no size is a warning (#5713).
    if let Some(crate::components::OrRef::Ref(p)) = a.size
        && ctx.ref_kind(p) == Some(ValueKind::Text)
        && let Some(text) = ctx.attr_fixed_text("size")
        && !MEDIUM.contains(&text.trim().to_ascii_lowercase().as_str())
    {
        let (message, args) = text_not_a_word("size", &text, MEDIUM);
        ctx.warn_at_attribute("size", "doenet-w0279", &message, &args);
    }
    ctx.info_if_reader_decides(
        "size",
        Meanwhile::Default("medium"),
        "`size` is read from what a reader enters: while that is no size, the graph is drawn medium",
    );
    ctx.info_if_reader_decides(
        "width",
        Meanwhile::Unwritten,
        "`width` is read from what a reader enters: while that is no width, the graph is drawn as if it weren't written",
    );
    let reader_decides =
        (a.aspectRatio.as_ref()).is_some_and(|ratio| ratio_from_a_reader(ctx, ratio, "graph"));
    let mut wiring = ElemWiring::of(ComponentType::Graph);
    // One a reader's value decides is read as not written while it isn't a
    // positive number (DIAGNOSTICS-2.9).
    if reader_decides && let Some(ratio) = a.aspectRatio.take() {
        a.aspectRatio = Some(positive_or(&mut wiring, ratio, 1.0));
    }
    let l = layout_following(ctx, &mut wiring, a.size, a.width, MEDIUM, Shown::Text)?;
    // A setting given, else shown: a value of its own where the document
    // reads a property of its name, which an input bound to it writes
    // (ATTRIBUTES-2.1, #4076).
    // Read as not written while a conditional it names shows nothing (#5716).
    let given = |ctx: &mut PlanCtx<'_, '_>, source: &Option<Source>, id: Attr, default: Arg| {
        ctx.or_default(source.clone(), default)
            .map(|s| Wire::scalar(s, GivenId::Attr(id, 0)))
    };
    let flag = |ctx: &mut PlanCtx<'_, '_>, source: &Option<Source>, id: Attr| {
        given(ctx, source, id, Arg::Const(1.0)).unwrap_or_else(|| match ctx.names_part(id.name()) {
            true => Wire::given_by(id, 1.0),
            false => Wire::constant(1.0),
        })
    };
    // A tick label given, else as the axis's ticks, until a change sets it.
    let labels = |ctx: &mut PlanCtx<'_, '_>,
                  wiring: &mut ElemWiring,
                  source: &Option<Source>,
                  id: Attr,
                  ticks: Port| {
        given(ctx, source, id, Arg::Own(ticks)).unwrap_or_else(|| match ctx.names_part(id.name()) {
            true => {
                let own = wiring.hidden_wire(Wire::given_by(id, NO_VALUE));
                Wire::computed(OpSpec::NanTo, vec![own, ticks])
            }
            false => Wire::own(ticks),
        })
    };
    let shows = Shows {
        value_anchors: match ctx.keeps_a_value_s_place() {
            true => Wire::given_math(GivenId::Param(param::VALUE_ANCHORS), None),
            false => Wire::absent(),
        },
        size: l.size,
        width: l.width,
        x_axis: Wire::absent(),
        y_axis: Wire::absent(),
        x_portion: Wire::absent(),
        y_portion: Wire::absent(),
        x_ticks: flag(ctx, &a.displayXAxisTicks, attr::displayXAxisTicks),
        y_ticks: flag(ctx, &a.displayYAxisTicks, attr::displayYAxisTicks),
        x_labels: labels(
            ctx,
            &mut wiring,
            &a.displayXAxisTickLabels,
            attr::displayXAxisTickLabels,
            at.displayXAxisTicks,
        ),
        y_labels: labels(
            ctx,
            &mut wiring,
            &a.displayYAxisTickLabels,
            attr::displayYAxisTickLabels,
            at.displayYAxisTicks,
        ),
        navigation: flag(ctx, &a.showNavigation, attr::showNavigation),
        border: flag(ctx, &a.showBorder, attr::showBorder),
        decorative: Wire::scalar(a.decorative, GivenId::Attr(attr::decorative, 0)),
        x_label: axis_label(ctx, "xLabel"),
        y_label: axis_label(ctx, "yLabel"),
        x_tick_scale: tick_scale(ctx, &mut wiring, a.xTickScaleFactor.as_deref())?,
        y_tick_scale: tick_scale(ctx, &mut wiring, a.yTickScaleFactor.as_deref())?,
    };
    let mut shows = shows;
    for (value, id, own, x) in [
        (&a.displayXAxis, attr::displayXAxis, at.displayXAxis, true),
        (&a.displayYAxis, attr::displayYAxis, at.displayYAxis, false),
    ] {
        let (shown, portion) = match value {
            None => {
                let shown = match ctx.names_part(id.name()) {
                    true => Wire::given_by(id, 1.0),
                    false => Wire::constant(1.0),
                };
                (shown, Wire::own(own))
            }
            Some(value) => axis(ctx, &mut wiring, value, id, own)?,
        };
        if x {
            (shows.x_axis, shows.x_portion) = (shown, portion);
        } else {
            (shows.y_axis, shows.y_portion) = (shown, portion);
        }
    }
    // Bounds a reader sets can come to be reversed or equal: an info at
    // the graph, at load (graph.crossed-bounds, DIAGNOSTICS-2.9, #5180).
    let reads = |ctx: &mut PlanCtx<'_, '_>, b: &Option<Source>| {
        b.as_ref().is_some_and(|s| ctx.input_read_by(s).is_some())
    };
    let x_read = reads(ctx, &a.xmin) || reads(ctx, &a.xmax);
    let y_read = reads(ctx, &a.ymin) || reads(ctx, &a.ymax);
    if x_read || y_read {
        let axes = match (x_read, y_read) {
            (true, true) => "both",
            (true, false) => "x",
            _ => "y",
        };
        ctx.info_at_attribute(
            None,
            "cells-graph-bounds-may-cross",
            "A reader can set this `<graph>`'s bounds: while a minimum is greater than its maximum, that axis is drawn reversed, and while they are equal, the graph can't be drawn.",
            &[("axes", axes.to_string())],
        );
    }
    let given = [
        a.xmin.is_some(),
        a.xmax.is_some(),
        a.ymin.is_some(),
        a.ymax.is_some(),
    ];
    // A bound read from what a reader enters keeps its default while
    // that isn't a number, with an info at the attribute decided at
    // compile, there for good (DIAGNOSTICS-2.2, #3072, #3949).
    for (bound, name, default) in [
        (&mut a.xmin, "xMin", -10.0),
        (&mut a.xmax, "xMax", 10.0),
        (&mut a.ymin, "yMin", -10.0),
        (&mut a.ymax, "yMax", 10.0),
    ] {
        let Some(source) = bound.as_ref() else {
            continue;
        };
        let Some(input) = ctx.input_read_by(source) else {
            continue;
        };
        ctx.info_at_attribute(
            Some(name),
            "cells-setting-default",
            &format!(
                "`{name}` is read from `{input}`, which a reader enters: while it isn't a number, the graph uses the default, {default}"
            ),
            &crate::diagnostics::setting_default(name, Some(default.to_string())),
        );
        let read = wiring.hidden(source.clone());
        *bound = Some(Source::computed_k(OpSpec::NanTo, read, default));
    }
    let prelim = [
        Wire::attr(attr::xmin, a.xmin.clone()).unwrap_or_else(|| Wire::given_by(attr::xmin, -10.0)),
        Wire::attr(attr::xmax, a.xmax.clone()).unwrap_or_else(|| Wire::given_by(attr::xmax, 10.0)),
        Wire::attr(attr::ymin, a.ymin.clone()).unwrap_or_else(|| Wire::given_by(attr::ymin, -10.0)),
        Wire::attr(attr::ymax, a.ymax.clone()).unwrap_or_else(|| Wire::given_by(attr::ymax, 10.0)),
    ];
    let identical = matches!(a.identicalAxisScales, Some(Some(true)));
    let ratio = Wire::attr(attr::aspectRatio, a.aspectRatio.clone());
    // Bounds written equal, or one equal to the other's default, leave no
    // range to draw: an error at the graph, a box in its place
    // (graph.crossed-bounds, DIAGNOSTICS-2.1, #4079). A graph in a graph
    // draws its parent's ranges, so it is checked below.
    let equal = |lo: &Option<Source>, hi: &Option<Source>, (d0, d1): (f64, f64)| {
        let of = |b: &Option<Source>, d| match b {
            None => Some(d),
            Some(s) => s.literal(),
        };
        of(lo, d0).zip(of(hi, d1)).is_some_and(|(lo, hi)| lo == hi)
    };
    let equal_bounds = match (
        equal(&a.xmin, &a.xmax, (-10.0, 10.0)),
        equal(&a.ymin, &a.ymax, (-10.0, 10.0)),
    ) {
        (true, true) => Some("both"),
        (true, false) => Some("x"),
        (false, true) => Some("y"),
        (false, false) => None,
    };
    // A graph inside a graph is drawn in it: its ranges are its parent's,
    // and a request on one is a request on the parent's (`graphParentXmin`).
    let mut parent = |name| {
        ctx.ancestor_prop(|ty| ty == ComponentType::Graph, name)
            .flatten()
    };
    if let (Some(xmin), Some(xmax), Some(ymin), Some(ymax)) = (
        parent("xmin"),
        parent("xmax"),
        parent("ymin"),
        parent("ymax"),
    ) {
        wiring.set_planned(Planned {
            xmin: xmin.into(),
            xmax: xmax.into(),
            ymin: ymin.into(),
            ymax: ymax.into(),
            aspectRatio: Wire::attr(attr::aspectRatio, a.aspectRatio.clone())
                .unwrap_or_else(|| Wire::constant(1.0)),
            size: shows.size,
            width: shows.width,
            displayXAxis: shows.x_axis,
            displayYAxis: shows.y_axis,
            xAxisPortion: shows.x_portion,
            yAxisPortion: shows.y_portion,
            displayXAxisTicks: shows.x_ticks,
            displayYAxisTicks: shows.y_ticks,
            displayXAxisTickLabels: shows.x_labels,
            displayYAxisTickLabels: shows.y_labels,
            showNavigation: shows.navigation,
            showBorder: shows.border,
            decorative: shows.decorative.clone(),
            xLabel: shows.x_label.clone(),
            xTickScaleFactor: shows.x_tick_scale.clone(),
            yTickScaleFactor: shows.y_tick_scale.clone(),
            yLabel: shows.y_label.clone(),
            // Planned with what holds it (`plan/fix.rs`).
            fixAxes: Wire::absent(),
            valueAnchors: shows.value_anchors.clone(),
            xGridSpacing: Wire::absent(),
            yGridSpacing: Wire::absent(),
        });
        return Ok(wiring);
    }
    if let Some(axes) = equal_bounds {
        return Err(crate::Error::GraphBoundsEqual(axes));
    }
    let Some(ratio) = ratio.filter(|_| identical) else {
        let [xmin, xmax, ymin, ymax] = prelim;
        let ratio = if identical {
            Wire::computed(OpSpec::Div, vec![at.xScale, at.yScale])
        } else {
            Wire::attr(attr::aspectRatio, a.aspectRatio.clone())
                .unwrap_or_else(|| Wire::constant(1.0))
        };
        wiring.set_planned(Planned {
            xmin,
            xmax,
            ymin,
            ymax,
            aspectRatio: ratio,
            size: shows.size,
            width: shows.width,
            displayXAxis: shows.x_axis,
            displayYAxis: shows.y_axis,
            xAxisPortion: shows.x_portion,
            yAxisPortion: shows.y_portion,
            displayXAxisTicks: shows.x_ticks,
            displayYAxisTicks: shows.y_ticks,
            displayXAxisTickLabels: shows.x_labels,
            displayYAxisTickLabels: shows.y_labels,
            showNavigation: shows.navigation,
            showBorder: shows.border,
            decorative: shows.decorative.clone(),
            xLabel: shows.x_label.clone(),
            xTickScaleFactor: shows.x_tick_scale.clone(),
            yTickScaleFactor: shows.y_tick_scale.clone(),
            yLabel: shows.y_label.clone(),
            // Planned with what holds it (`plan/fix.rs`).
            fixAxes: Wire::absent(),
            valueAnchors: shows.value_anchors.clone(),
            xGridSpacing: Wire::absent(),
            yGridSpacing: Wire::absent(),
        });
        return Ok(wiring);
    };
    let [x0, x1, y0, y1] = given;
    // Which ranges are their own value: given, or (an x range neither of
    // whose ends is given, with no y range to follow) the default. Each
    // other range follows from the others and the ratio, over a value of
    // its own that starts with none (NaN): `NanTo(own, formula)`, so that a request
    // (a pan) writes the range's own value, which holds from then on.
    let follows = [!x0 && (y0 && y1 || x1), !x1 && (y0 && y1 || x0), !y0, !y1];
    let attrs = [attr::xmin, attr::xmax, attr::ymin, attr::ymax];
    let [p0, p1, p2, p3] = std::array::from_fn(|i| {
        let w = if follows[i] {
            Wire::given_by(attrs[i], NO_VALUE)
        } else {
            prelim[i].clone()
        };
        wiring.hidden_wire(w)
    });
    let r = wiring.hidden_wire(ratio);
    let w = &mut wiring;
    let k = |w: &mut ElemWiring, v: f64| w.hidden(Source::constant(v));
    let op = |w: &mut ElemWiring, op: OpSpec, a: Port, b: Port| {
        w.hidden(Source::computed(op, vec![a, b]))
    };
    let y_scale = (y0 && y1).then(|| {
        let s = op(w, OpSpec::Sub, p3, p2);
        op(w, OpSpec::Mul, s, r)
    });
    let x_scale = (x0 && x1).then(|| {
        let s = op(w, OpSpec::Sub, p1, p0);
        op(w, OpSpec::Div, s, r)
    });
    let half = k(w, 2.0);
    // `20 / r` and `10 / r`: the default scale, as tall as the ratio makes it.
    let twenty = k(w, 20.0);
    let ten = k(w, 10.0);
    let xmin = match (x0, y_scale) {
        (true, _) => p0,
        (false, Some(adj)) if x1 => op(w, OpSpec::Sub, p1, adj),
        (false, Some(adj)) => {
            let h = op(w, OpSpec::Div, adj, half);
            w.hidden(Source::computed(OpSpec::Negate, vec![h]))
        }
        (false, None) if x1 => op(w, OpSpec::Sub, p1, twenty),
        (false, None) => p0,
    };
    // Every range given: the larger scale wins, `xmin + max(xmax - xmin,
    // adj)` as `Graph.js` has it, written `max(xmax, xmin + adj)` so that a
    // request on `xmax` lands on the `xmax` given, as the current core's
    // does, and not on `xmin` too (which would refuse it, and make a pan
    // zoom).
    let xmax = match y_scale {
        Some(adj) if x0 && x1 => {
            let m = op(w, OpSpec::Add, p0, adj);
            op(w, OpSpec::Max, p1, m)
        }
        Some(adj) if x0 => op(w, OpSpec::Add, p0, adj),
        Some(_) if x1 => p1,
        Some(adj) => op(w, OpSpec::Div, adj, half),
        None if x1 => p1,
        None if x0 => op(w, OpSpec::Add, p0, twenty),
        None => p1,
    };
    let twenty_r = op(w, OpSpec::Div, twenty, r);
    let ten_r = op(w, OpSpec::Div, ten, r);
    let ymin = match (y0, x_scale) {
        (true, _) => p2,
        (false, Some(adj)) if y1 => op(w, OpSpec::Sub, p3, adj),
        (false, Some(adj)) => {
            let h = op(w, OpSpec::Div, adj, half);
            w.hidden(Source::computed(OpSpec::Negate, vec![h]))
        }
        (false, None) if y1 => op(w, OpSpec::Sub, p3, twenty_r),
        (false, None) => w.hidden(Source::computed(OpSpec::Negate, vec![ten_r])),
    };
    let ymax = match x_scale {
        Some(adj) if y0 && y1 => {
            let m = op(w, OpSpec::Add, p2, adj);
            op(w, OpSpec::Max, p3, m)
        }
        Some(adj) if y0 => op(w, OpSpec::Add, p2, adj),
        Some(_) if y1 => p3,
        Some(adj) => op(w, OpSpec::Div, adj, half),
        None if y1 => p3,
        None if y0 => op(w, OpSpec::Add, p2, twenty_r),
        None => ten_r,
    };
    let ranges = [(xmin, p0), (xmax, p1), (ymin, p2), (ymax, p3)];
    let [xmin, xmax, ymin, ymax] = std::array::from_fn(|i| {
        let (range, own) = ranges[i];
        if follows[i] {
            Wire::computed(OpSpec::NanTo, vec![own, range])
        } else {
            Wire::own(range)
        }
    });
    wiring.set_planned(Planned {
        xmin,
        xmax,
        ymin,
        ymax,
        aspectRatio: Wire::own(r),
        size: shows.size,
        width: shows.width,
        displayXAxis: shows.x_axis,
        displayYAxis: shows.y_axis,
        xAxisPortion: shows.x_portion,
        yAxisPortion: shows.y_portion,
        displayXAxisTicks: shows.x_ticks,
        displayYAxisTicks: shows.y_ticks,
        displayXAxisTickLabels: shows.x_labels,
        displayYAxisTickLabels: shows.y_labels,
        showNavigation: shows.navigation,
        showBorder: shows.border,
        decorative: shows.decorative.clone(),
        xLabel: shows.x_label.clone(),
        xTickScaleFactor: shows.x_tick_scale.clone(),
        yTickScaleFactor: shows.y_tick_scale.clone(),
        yLabel: shows.y_label.clone(),
        // Planned with what holds it (`plan/fix.rs`).
        fixAxes: Wire::absent(),
        // Planned with its grid setting (`plan/display.rs`).
        valueAnchors: shows.value_anchors.clone(),
        xGridSpacing: Wire::absent(),
        yGridSpacing: Wire::absent(),
    });
    Ok(wiring)
}

/// What a graph shows and how it is laid out (ADR 0100).
struct Shows {
    value_anchors: Wire,
    size: Wire,
    width: Wire,
    x_axis: Wire,
    y_axis: Wire,
    x_portion: Wire,
    y_portion: Wire,
    x_ticks: Wire,
    y_ticks: Wire,
    x_labels: Wire,
    y_labels: Wire,
    navigation: Wire,
    border: Wire,
    decorative: Wire,
    x_label: Wire,
    y_label: Wire,
    x_tick_scale: Wire,
    y_tick_scale: Wire,
}

/// The words `displayXAxis` and `displayYAxis` take, beside `true` and
/// `false`, the first two (graph.half-axis, #5630).
const AXIS_WORDS: &[&str] = &[
    "true",
    "false",
    "full",
    "none",
    "positiveOnly",
    "negativeOnly",
];

/// The prop that holds how much of an axis attribute `name` draws
/// ([`portion_of`]), where it is one of an axis.
pub(crate) fn portion_prop(name: &str) -> Option<&'static str> {
    match name {
        "displayXAxis" => Some("xAxisPortion"),
        "displayYAxis" => Some("yAxisPortion"),
        _ => None,
    }
}

/// The portion of an axis word `word` draws: 0 none, 1 all, 2 the
/// positive half, 3 the negative half.
fn portion_of(word: &str) -> f64 {
    match word.to_ascii_lowercase().as_str() {
        "none" | "false" => 0.0,
        "positiveonly" => 2.0,
        "negativeonly" => 3.0,
        _ => 1.0,
    }
}

/// An axis given by `value`, attribute `id` written: whether it is drawn,
/// and how much of it ([`portion_of`]), from the element's port `own`
/// (graph.half-axis, #5630). A word is held as its portion, which a
/// change to whether the axis is drawn writes: turned off, none; turned
/// on, all of it, unless some already is. A text a reference gives is read
/// as the words, in any case, trimmed; one that is none of them is the
/// whole axis, with a warning at the attribute, or an info at load where
/// the text can change (`doenet-w0279`).
fn axis(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    value: &crate::components::WordFlag,
    id: Attr,
    own: Port,
) -> Result<(Wire, Wire)> {
    use crate::components::WordFlag;
    let one = || Wire::constant(1.0);
    Ok(match value {
        WordFlag::Flag(source) => {
            let source = ctx.or_default(Some(source.clone()), Arg::Const(1.0));
            (
                Wire::attr(id, source).expect("a flag given"),
                Wire::own(own),
            )
        }
        WordFlag::Word(word) => {
            let held = wiring.hidden_wire(Wire::scalar(
                Source::given(portion_of(word)),
                GivenId::Attr(id, 0),
            ));
            (Wire::computed(OpSpec::Drawn, vec![held]), Wire::own(held))
        }
        WordFlag::Held(source) => {
            let held = wiring.hidden(source.clone());
            (Wire::computed(OpSpec::Drawn, vec![held]), Wire::own(held))
        }
        WordFlag::Text(p) => {
            say_text_not_a_word(ctx, *p, id.name());
            // A conditional is the text its case shows, none while it
            // shows none (CHOICES-1.8): the whole axis.
            let shown = ctx.value_shown(*p).unwrap_or(*p);
            let text = wiring.hidden(Source::reference(shown));
            let equals = OpSpec::Sym(crate::program::SymKind::TextEquals {
                case_insensitive: true,
                matching: crate::program::TextMatch::Whole,
                blanks: false,
            });
            // 1, and for each word that draws other than all of it, the
            // difference while the text is that word.
            let mut portion = wiring.hidden_wire(one());
            for word in &AXIS_WORDS[2..] {
                let by = portion_of(word) - 1.0;
                if by == 0.0 {
                    continue;
                }
                let key = ctx.intern(word);
                let key = wiring.hidden(Source::Leaf(crate::compile::api::Leaf::GivenText(Some(
                    key,
                ))));
                let is = wiring.hidden(Source::computed(equals, vec![text, key]));
                let at = wiring.hidden(Source::computed_k(OpSpec::Mul, is, by));
                portion = wiring.hidden(Source::computed(OpSpec::Add, vec![portion, at]));
            }
            (
                Wire::computed(OpSpec::Drawn, vec![portion]),
                Wire::own(portion),
            )
        }
    })
}

/// `doenet-w0279` at attribute `attr`, read from the text reference `p`
/// gives, where that is written on the element: a warning where the text is
/// fixed and none of [`AXIS_WORDS`]' words (`true` and `false` among them,
/// as a text is no boolean); an info at load where it can change, unless
/// it is a choice input that always holds one of them.
fn say_text_not_a_word(ctx: &mut PlanCtx<'_, '_>, p: RefId, attr: &str) {
    if ctx.written_attr_nodes(attr).is_none() {
        return;
    }
    let is_word = |text: &str| {
        AXIS_WORDS[2..]
            .iter()
            .any(|w| w.eq_ignore_ascii_case(text.trim()))
    };
    let words = AXIS_WORDS[2..]
        .iter()
        .map(|w| format!("`{w}`"))
        .collect::<Vec<_>>();
    let words = match words.split_last() {
        Some((last, rest)) => format!("{} or {last}", rest.join(", ")),
        None => String::new(),
    };
    let fixed = ctx.attr_fixed_text(attr);
    let can_change = fixed.is_none();
    if can_change && ctx.choice_input_always_holds(p, is_word) {
        return;
    }
    let value = fixed.unwrap_or_default();
    if !can_change && is_word(&value) {
        return;
    }
    let is_empty = value.trim().is_empty();
    let message = match can_change {
        true => format!(
            "`{attr}` is read from a text that can change. While that text is not {words}, `{attr}` is read as if it weren't written. To test a text for true or false, write a comparison such as `$t = true`."
        ),
        false => format!(
            "`{attr}` is read from {}, which is not {words}, so `{attr}` is read as if it weren't written. To test a text for true or false, write a comparison such as `$t = true`.",
            match is_empty {
                true => "an empty text".to_string(),
                false => format!("the text `{value}`"),
            }
        ),
    };
    let args = [
        ("attribute", attr.to_string()),
        ("canChange", can_change.to_string()),
        ("isEmpty", is_empty.to_string()),
        ("value", value),
        ("words", words),
    ];
    if can_change {
        ctx.info_at_attribute(Some(attr), "doenet-w0279", &message, &args);
    } else {
        ctx.warn_at_attribute(attr, "doenet-w0279", &message, &args);
    }
}

/// A tick scale factor's math, as written (`pi`); the blank with none,
/// or with none written in it (ADR 0046).
fn tick_scale(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: Option<&[crate::dast::NodeId]>,
) -> Result<Wire> {
    Ok(match nodes {
        Some(nodes) if !nodes.is_empty() => {
            let id = ctx.lenient_math(nodes)?;
            Wire::own(wiring.hidden(Source::sym_expr(id, Post::None)))
        }
        _ => Wire::from(Source::constant(crate::program::MISSING)),
    })
}

/// The value of its last child written `<tag>` (`xLabel`, `yLabel`):
/// blank text with none (#3000).
pub(crate) fn axis_label(ctx: &PlanCtx<'_, '_>, tag: &str) -> Wire {
    match ctx.last_child_written(tag) {
        Some(label) => Wire::from(label.port(super::layout::axis_label::VALUE)),
        None => Wire::from(Source::Leaf(Leaf::GivenText(None))),
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "graph.spec.rs"]
mod spec;

/// The graphical types PreFigure doesn't draw: the current core's
/// `_graphical` types its converter has none for (`jsTypes.ts`,
/// `utils/src/prefigure/graph.ts`).
const PREFIGURE_UNDRAWN: &[&str] = &[
    "bestFitLine",
    "cobwebPolyline",
    "discreteSimulationResultPolyline",
    "equilibriumCurve",
    "equilibriumLine",
    "legend",
    "parabola",
    "pegboard",
    "regionBetweenCurveXAxis",
    "regionHalfPlane",
    "regularPolygon",
    "stickyGroup",
];

/// What PreFigure would warn of in a graph written `renderer="prefigure"`,
/// decided at compile from what is written (CORE-REQUESTS row 187, ADR
/// 0013): an axis label placed where PreFigure can't (`doenet-w0060`,
/// `doenet-w0061`), a width or ratio that is no positive number
/// (`doenet-w0063`, `doenet-w0064`), each at its attribute; each
/// descendant it doesn't draw (`doenet-w0084`), a curve's label it omits
/// (`doenet-w0086`), and a region it can't draw, flipped (`doenet-w0088`)
/// or between functions given by points (`doenet-w0089`), at it (a
/// field's own planner warns of what it can't draw of it). A
/// labelPosition PreFigure can't place (`doenet-w0090`) is none a
/// segment or point takes; a curve's function of a type it can't draw
/// (`doenet-w0087`) is decided by its value. A graph in a graph
/// is drawn as its enclosing one's part, so warns of nothing; a renderer
/// given by reference is the run's, so neither.
fn prefigure_warnings(ctx: &mut PlanCtx<'_, '_>) {
    let written = |ctx: &PlanCtx<'_, '_>, name: &str| {
        ctx.written_attr_text(name)
            .map(|t| t.trim().to_ascii_lowercase())
    };
    if written(ctx, "renderer").as_deref() != Some("prefigure") {
        // Only PreFigure reads annotations (annotations.renderer).
        // `children_through` copies every child's record: only with some.
        if ctx.kept_child(ComponentType::Annotations).is_none() {
            return;
        }
        for r in ctx.children_through(|_| false) {
            if r.ty.tag() == "annotations" {
                warn_unread(
                    ctx,
                    &r.inner,
                    (
                        "renderer",
                        "only a graph with `renderer=\"prefigure\"` reads its annotations",
                    ),
                );
            }
        }
        return;
    }
    if ctx.within(|ty| ty.tag() == "graph") {
        return;
    }
    if written(ctx, "xLabelPosition").as_deref() == Some("left") {
        ctx.warn_at_attribute(
            "xLabelPosition",
            "doenet-w0060",
            "`<graph>`: xLabelPosition=\"left\" is not supported in prefigure renderer; using right-position behavior.",
            &[],
        );
    }
    if written(ctx, "yLabelPosition").as_deref() == Some("bottom") {
        ctx.warn_at_attribute(
            "yLabelPosition",
            "doenet-w0061",
            "`<graph>`: yLabelPosition=\"bottom\" is not supported in prefigure renderer; using top-position behavior.",
            &[],
        );
    }
    // A leading number, as a size is read (`300px`, `50%`).
    let leading = |t: &str| -> Option<f64> {
        let end = t
            .char_indices()
            .find(|&(i, c)| !(c.is_ascii_digit() || c == '.' || (i == 0 && (c == '-' || c == '+'))))
            .map_or(t.len(), |(i, _)| i);
        t[..end].parse::<f64>().ok().filter(|v| v.is_finite())
    };
    if let Some(w) = written(ctx, "width")
        && !w.is_empty()
        && leading(&w).is_none_or(|v| v <= 0.0)
    {
        ctx.warn_at_attribute(
            "width",
            "doenet-w0063",
            "`<graph>`: invalid width for prefigure conversion; using default diagram width 425.",
            &[],
        );
    }
    if let Some(r) = written(ctx, "aspectRatio")
        && let Ok(v) = r.parse::<f64>()
        && v <= 0.0
    {
        ctx.warn_at_attribute(
            "aspectRatio",
            "doenet-w0064",
            "`<graph>`: invalid aspectRatio for prefigure conversion; using default aspect ratio 1.",
            &[],
        );
    }
    // A grid with more lines on an axis than PreFigure is asked to draw
    // (`utils/src/prefigure/grid.ts`), by spacings and bounds written as
    // numbers: one a reader's value gives is an info of its own (#5409).
    const MOST_LINES: f64 = 1000.0;
    let bound = |ctx: &PlanCtx<'_, '_>, name: &str, default: f64| match written(ctx, name) {
        Some(t) => t.parse::<f64>().ok(),
        None => ctx.written_attr_nodes(name).is_none().then_some(default),
    };
    let axis = |ctx: &PlanCtx<'_, '_>, [min, max]: [&str; 2]| {
        Some([bound(ctx, min, -10.0)?, bound(ctx, max, 10.0)?])
    };
    if ctx.written_attr_nodes("identicalAxisScales").is_none()
        && let Some(grid) = written(ctx, "grid")
        && let [Ok(dx), Ok(dy)] = grid
            .split_whitespace()
            .map(str::parse::<f64>)
            .collect::<Vec<_>>()[..]
        && let Some(x) = axis(ctx, ["xmin", "xmax"])
        && let Some(y) = axis(ctx, ["ymin", "ymax"])
        && [(dx, x), (dy, y)].into_iter().any(|(spacing, [a, b])| {
            let lines = (a.max(b) / spacing).floor() - (a.min(b) / spacing).ceil() + 1.0;
            spacing > 0.0 && lines > MOST_LINES
        })
    {
        ctx.warn_at_attribute(
            "grid",
            "doenet-w0118",
            "`<graph>`: the grid spacing is too fine for the axis limits; the grid is omitted in the prefigure renderer.",
            &[],
        );
    }
    // Every descendant is looked through, so the one at place `i` holds
    // those whose `within` is `i + 1`.
    let reached = ctx.children_through(|_| true);
    let held = |i: usize| reached.iter().filter(move |r| r.within == Some(i + 1));
    let flag = |ctx: &PlanCtx<'_, '_>, child: &Inner, name: &str| -> bool {
        ctx.child_written_attr_text(child, name)
            .is_some_and(|t| matches!(t.trim().to_ascii_lowercase().as_str(), "" | "true"))
    };
    for (i, r) in reached.iter().enumerate() {
        let tag = r.ty.tag();
        if PREFIGURE_UNDRAWN.contains(&tag) {
            ctx.warn_at_child(
                &r.inner,
                "doenet-w0084",
                |subject| {
                    format!(
                        "{subject}: unsupported in graph prefigure renderer; descendant skipped."
                    )
                },
                &[],
            );
            continue;
        }
        // One hidden isn't drawn, so is warned of nothing.
        if flag(ctx, &r.inner, "hide") {
            continue;
        }
        // A curve's label, a function's drawn as one among them, isn't
        // drawn: a warning at the `<label>`, else at the attribute that
        // makes its name one (#5666).
        let curve = match tag {
            "curve" => true,
            "function" | "piecewiseFunction" | "derivative" => r
                .within
                .is_none_or(|w| !HOLDS_FUNCTIONS.contains(&reached[w - 1].ty.tag())),
            _ => false,
        };
        if curve {
            let omitted = |subject: &str| {
                format!(
                    "{subject}: labels are not supported on converted curve elements; label omitted."
                )
            };
            if let Some(label) = held(i).rfind(|c| c.ty.tag() == "label") {
                if !flag(ctx, &label.inner, "hide") {
                    let subject = ctx.child_subject(&r.inner);
                    ctx.warn_at_child_about(
                        &label.inner,
                        "doenet-w0086",
                        &omitted(&subject),
                        &[("subject", subject.clone())],
                    );
                }
            } else {
                let named = flag(ctx, &r.inner, "labelIsName")
                    && ctx.child_written_attr_text(&r.inner, "name").is_some();
                let written = ctx
                    .child_written_attr_text(&r.inner, "label")
                    .is_some_and(|t| !t.trim().is_empty());
                if let Some(attr) = match (written, named) {
                    (true, _) => Some("label"),
                    (_, true) => Some("labelIsName"),
                    _ => None,
                } {
                    let subject = ctx.child_subject(&r.inner);
                    ctx.warn_at_child_attribute(
                        &r.inner,
                        attr,
                        "doenet-w0086",
                        &omitted(&subject),
                        &[("subject", subject.clone())],
                    );
                }
            }
        }
        match tag {
            // A region drawn with its functions flipped, or between
            // functions given by points, isn't drawn.
            "regionBetweenCurves" if flag(ctx, &r.inner, "flipFunctions") => {
                ctx.warn_at_child(&r.inner, "doenet-w0088", |subject| {
                    format!(
                        "{subject}: unsupported flipFunctions attribute on regionBetweenCurves; descendant skipped."
                    )
                }, &[]);
            }
            "regionBetweenCurves"
                if held(i)
                    .filter(|c| c.ty.tag() == "function")
                    .take(2)
                    .any(|c| {
                        ["through", "minima", "maxima", "extrema"]
                            .iter()
                            .any(|a| ctx.child_written_attr_text(&c.inner, a).is_some())
                    }) =>
            {
                ctx.warn_at_child(&r.inner, "doenet-w0089", |subject| {
                    format!(
                        "{subject}: only formula-typed child functions are supported on regionBetweenCurves; descendant skipped."
                    )
                }, &[]);
            }
            _ => {}
        }
        // A formula PreFigure can't evaluate isn't drawn (`doenet-w0170`):
        // a curve's, a region's or a field's functions, or a function
        // drawn on its own.
        let drawers = ["curve", "regionBetweenCurves", "slopeField", "vectorField"];
        let functions = match tag {
            "curve" | "regionBetweenCurves" | "slopeField" | "vectorField" => {
                ctx.inner_functions(&r.inner, false, FORMULA_ATTRS)
            }
            "function"
                if r.within
                    .is_none_or(|w| !drawers.contains(&reached[w - 1].ty.tag())) =>
            {
                ctx.inner_functions(&r.inner, true, FORMULA_ATTRS)
            }
            _ => Vec::new(),
        };
        let field = matches!(tag, "slopeField" | "vectorField");
        let functions = &functions[..functions.len().min(if field { 1 } else { 2 })];
        let several = field || (tag == "curve" && functions.len() == 2);
        // One with no value is drawn by no graph (#5700).
        if functions
            .iter()
            .any(|(text, attrs)| formula_has_no_value(text.as_deref(), attrs, several))
        {
            continue;
        }
        for (text, attrs) in functions {
            let Some(feature) = formula_feature(text.as_deref(), attrs, several, field) else {
                continue;
            };
            ctx.warn_at_child(
                &r.inner,
                "doenet-w0170",
                |subject| {
                    format!(
                        "{subject}: the PreFigure renderer cannot evaluate '{feature}' in this formula; formula not drawn."
                    )
                },
                &[("feature", feature.clone())],
            );
        }
    }
    annotation_warnings(ctx, &reached, &flag);
}

/// What draws the functions in it itself, so that none is a curve of its
/// own.
const HOLDS_FUNCTIONS: &[&str] = &[
    "curve",
    "regionBetweenCurves",
    "slopeField",
    "vectorField",
    "function",
    "piecewiseFunction",
    "derivative",
];

/// The attributes of a `<function>` [`formula_feature`] reads: its
/// variables, then those that make it no formula.
const FORMULA_ATTRS: &[&str] = &[
    "variables",
    "variable",
    "through",
    "minima",
    "maxima",
    "extrema",
    "formula",
    "hide",
];

/// What in the formula of a `<function>`, `text` when written as text
/// alone, with its [`FORMULA_ATTRS`] `attrs`, PreFigure can't evaluate
/// (`prefigure_formula`): a free symbol but its variables among it, those
/// written, else `x`; when `several` (a parametric curve's or a field's,
/// whose variables PreFigure renames) and none are written, any symbol. A
/// `field`'s outputs are each a formula.
fn formula_feature(
    text: Option<&str>,
    attrs: &[Option<String>],
    several: bool,
    field: bool,
) -> Option<String> {
    let text = formula_text(text, attrs)?;
    let allowed = formula_symbols(attrs, several);
    super::prefigure_formula::unsupported_feature(text, allowed.as_deref(), field)
}

/// The formula of a `<function>` that is given by one written as text.
fn formula_text<'a>(text: Option<&'a str>, attrs: &[Option<String>]) -> Option<&'a str> {
    text.filter(|t| !t.trim().is_empty() && attrs[2..].iter().all(Option::is_none))
}

/// The symbols a function's formula may use: its variables, those written,
/// else `x`; any, when `several` and none are written.
fn formula_symbols(attrs: &[Option<String>], several: bool) -> Option<Vec<String>> {
    let written = attrs[0].as_ref().or(attrs[1].as_ref()).map(|v| {
        v.split(|c: char| c.is_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect::<Vec<_>>()
    });
    written.or_else(|| (!several).then(|| vec!["x".to_string()]))
}

/// Whether a function's formula has no value for a symbol that is none of
/// its variables ([`super::prefigure_formula::has_no_value`]).
fn formula_has_no_value(text: Option<&str>, attrs: &[Option<String>], several: bool) -> bool {
    formula_text(text, attrs)
        .zip(formula_symbols(attrs, several))
        .is_some_and(|(text, allowed)| super::prefigure_formula::has_no_value(text, &allowed))
}

/// What is reported of the annotations PreFigure walks, those of the
/// graph's last `<annotations>`, with an info where it has others
/// (`doenet-i0020`) (docs/tags/annotations.md, #5643). A `ref` that names
/// several components, one outside the graph or one PreFigure doesn't draw is
/// an error at it, and the annotation is read as one with none; one of what
/// the DoenetML hides for good isn't read, and nor is any after the first that
/// isn't inside it: a warning at it. A `ref` that names nothing is an error of
/// its own; one PreFigure finds by the run (in a repeat) is the run's, so
/// nothing is said of it (ADR 0013).
fn annotation_warnings(
    ctx: &mut PlanCtx<'_, '_>,
    reached: &[Reached],
    flag: &dyn Fn(&PlanCtx<'_, '_>, &Inner, &str) -> bool,
) {
    let Some(j) = reached
        .iter()
        .rposition(|r| r.within.is_none() && r.ty.tag() == "annotations")
    else {
        return;
    };
    // What each sits in, outward, within the graph.
    let around = |i: usize| {
        std::iter::successors(reached[i].within, |&w| reached[w - 1].within).map(|w| w - 1)
    };
    if let Some(ignored) = reached[..j]
        .iter()
        .rfind(|r| r.within.is_none() && r.ty.tag() == "annotations")
    {
        ctx.warn_at_child(
            &ignored.inner,
            "doenet-i0020",
            |_| "Multiple `<annotations>` children found in `<graph>`; all but the last one are ignored.".to_string(),
            &[],
        );
    }
    let graph = ctx.own_elem();
    let mut first_read = false;
    for (i, r) in reached.iter().enumerate() {
        if r.ty.tag() != "annotation" || !around(i).any(|w| w == j) {
            continue;
        }
        let Some(record) = &r.record else { continue };
        let a = crate::components::containers::annotation::Attrs::of(record);
        let mut unusable = None;
        let mut hidden = false;
        if ctx.child_attr_references(&r.inner, "ref") > 1 {
            unusable = Some(("several", "it names more than one thing"));
        } else if let Some(LinkAttr::Component(p)) = &a.r#ref
            // The graph itself is the figure.
            && let Some(e) = ctx.target_elem(*p).filter(|&e| e != graph)
        {
            match reached.iter().position(|x| x.inner.elem() == e) {
                None => unusable = Some(("outside", "it names nothing in this graph")),
                Some(x)
                    if !prefigure_draws(reached[x].ty)
                        || around(x).any(|w| !stands_as_its_children(reached[w].ty)) =>
                {
                    unusable = Some(("undrawn", "PreFigure draws no object for what it names"));
                }
                Some(x) => {
                    hidden = std::iter::once(x)
                        .chain(around(x))
                        .any(|w| flag(ctx, &reached[w].inner, "hide"));
                }
            }
        }
        if let Some((reason, why)) = unusable {
            ctx.error_at_child_attribute(
                &r.inner,
                "ref",
                "cells-annotation-ref",
                &format!(
                    "`ref` can't be used: {why}. The annotation is read as one with no `ref`."
                ),
                &[("reason", reason.to_string())],
            );
        }
        // PreFigure's reader starts from the first alone.
        let second = !hidden && r.within == Some(j + 1) && std::mem::replace(&mut first_read, true);
        let unread = match (hidden, second) {
            (true, _) => ("hidden", "what its `ref` names is hidden"),
            (_, true) => (
                "second",
                "a reader starts from the first annotation and can't leave it",
            ),
            _ => continue,
        };
        warn_unread(ctx, &r.inner, unread);
    }
}

/// A warning at annotation (or `<annotations>`) `child`, which is never
/// read: `unread` its reason, as the entry names it and as the message says
/// it.
fn warn_unread(ctx: &mut PlanCtx<'_, '_>, child: &Inner, (reason, why): (&str, &str)) {
    ctx.warn_at_child(
        child,
        "cells-annotation-unread",
        |subject| format!("this `{subject}` is never read: {why}"),
        &[("reason", reason.to_string())],
    );
}

/// The types PreFigure draws in a graph that show outside one too: a point,
/// a line, an angle and a vector, and what is a text or math at an anchor
/// (`utils/src/prefigure/cells/geometry.ts`).
const PREFIGURE_DRAWS_TOO: &[&str] = &[
    "abs",
    "and",
    "angle",
    "argMax",
    "argMin",
    "boolean",
    "ceil",
    "clampNumber",
    "convertSetToList",
    "coords",
    "count",
    "electronConfiguration",
    "endpoint",
    "equilibriumPoint",
    "evaluate",
    "extractMath",
    "extractMathOperator",
    "floor",
    "gcd",
    "h",
    "iff",
    "implies",
    "indexOf",
    "intComma",
    "integer",
    "interval",
    "isBetween",
    "isBlank",
    "isInteger",
    "isNumber",
    "label",
    "latex",
    "lcm",
    "line",
    "m",
    "math",
    "matrix",
    "max",
    "md",
    "mdn",
    "me",
    "mean",
    "median",
    "men",
    "min",
    "mod",
    "mrow",
    "not",
    "number",
    "or",
    "pluralize",
    "point",
    "product",
    "rightHandSide",
    "round",
    "searchSorted",
    "setSmallToZero",
    "sign",
    "standardDeviation",
    "subsetOfReals",
    "substitute",
    "sum",
    "text",
    "topic",
    "variance",
    "vector",
    "wrapNumberPeriodic",
    "xor",
];

/// Whether PreFigure draws an object for a component of type `ty` in a graph.
pub(crate) fn prefigure_draws(ty: ComponentType) -> bool {
    let tag = ty.tag();
    if matches!(ty.renders(), Renders::InGraph | Renders::InGraphAlone) {
        !PREFIGURE_UNDRAWN.contains(&tag) && !matches!(tag, "annotations" | "annotation")
    } else {
        PREFIGURE_DRAWS_TOO.contains(&tag)
    }
}

/// Whether what a component of type `ty` holds is drawn in its place: a
/// `<group>` or a `<repeat>`, not a point, whose children are its own.
pub(crate) fn stands_as_its_children(ty: ComponentType) -> bool {
    !prefigure_draws(ty)
        && !PREFIGURE_UNDRAWN.contains(&ty.tag())
        && !matches!(ty.renders(), Renders::Never)
}
