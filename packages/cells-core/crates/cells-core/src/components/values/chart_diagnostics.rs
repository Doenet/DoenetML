//! What a `<chart>` says of what it doesn't draw, decided from what the
//! DoenetML writes (DIAGNOSTICS-2.2): a value that has no bar, slice,
//! point, box or bin, at the value, or at the tag it is in for text; a
//! setting its type doesn't draw with, at the setting; and a bound that
//! leaves a value out (chart.points, chart.axes, chart.bins,
//! chart.settings, #5581, #5582, #5583, #5585).

use super::list::split_pieces;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::dast::NodeId;
use crate::diagnostics::{IGNORED, ignored};
use crate::program::chart_scale;

/// A value of a chart as the DoenetML writes it.
#[derive(Debug, Clone)]
pub(crate) struct ChartValue {
    /// The tag or the reference it is written as; none for text.
    pub node: Option<NodeId>,
    pub given: Given,
}

/// What the DoenetML shows of a value.
#[derive(Debug, Clone)]
pub(crate) enum Given {
    /// This text.
    Text(String),
    /// One of these numbers, as a reader chooses.
    Reader(Vec<f64>),
    /// Any value, or several: the run's.
    Unknown,
}

/// A chart's series, or its own values.
struct Column {
    /// Where a diagnostic about what it holds as text goes.
    at: NodeId,
    /// The series, none for the chart's own values.
    series: Option<RefId>,
    values: Vec<Datum>,
}

struct Datum {
    node: Option<NodeId>,
    number: Number,
}

enum Number {
    Fixed(f64),
    /// No finite number, which no chart draws.
    Undrawn,
    Reader(Vec<f64>),
    Unknown,
}

impl Column {
    /// Whether the DoenetML shows how many values it has.
    fn counted(&self) -> bool {
        !(self.values.iter()).any(|v| matches!(v.number, Number::Unknown))
    }

    /// Its values, none where a reader or the run decides one.
    fn fixed(&self) -> Option<Vec<f64>> {
        (self.values.iter())
            .map(|v| match v.number {
                Number::Fixed(x) => Some(x),
                Number::Undrawn => Some(super::NO_VALUE),
                Number::Reader(_) | Number::Unknown => None,
            })
            .collect()
    }

    fn place(&self, v: &Datum) -> NodeId {
        v.node.unwrap_or(self.at)
    }
}

/// `text` as the number a chart reads it as, which may be infinite; none
/// for one that is no number.
fn number(engine: &mut crate::sym::Engine, text: &str) -> Option<f64> {
    let text = text.trim();
    text.parse::<f64>()
        .ok()
        .or_else(|| engine.parse(text).ok().map(|h| engine.evaluate(h, None)))
        .filter(|x| !x.is_nan())
}

/// The warning of a value a chart of `type` doesn't draw because it is no
/// finite number.
fn not_drawn(r#type: &str) -> Option<(&'static str, &'static str)> {
    Some(match r#type {
        "bar" => (
            "doenet-w0144",
            "A bar chart draws no bar for a value that is not a finite number, so those places on the chart are empty rather than zero.",
        ),
        "pie" => (
            "doenet-w0149",
            "A pie chart draws no slice for a value that is not a finite number, and leaves it out of the total.",
        ),
        "line" | "scatter" => (
            "doenet-w0148",
            "A point needs a finite number for both coordinates, so values with no coordinate beside them, and coordinates with no value, were not drawn.",
        ),
        "box" => (
            "doenet-w0154",
            "A box plot summarizes finite numbers, so an observation that is not one was left out of its summary.",
        ),
        "histogram" => (
            "doenet-w0156",
            "A histogram counts finite numbers, so an observation that is not one fell in no bin.",
        ),
        _ => return None,
    })
}

/// Everything a chart of type `type` holding `pieces`, its series where
/// it has `in_series`, says of what it doesn't draw. `bounds` are those
/// its axes are given: `xMin`, `yMin`, `xMax`, `yMax`.
pub(super) fn report(
    ctx: &mut PlanCtx<'_, '_>,
    r#type: Option<&str>,
    pieces: &[ListPiece],
    in_series: bool,
    bounds: &[Option<Source>; 4],
) {
    let Some(r#type) = r#type else { return };
    let Some(chart) = ctx.place_written() else {
        return;
    };
    let mut engine = crate::sym::Engine::new();
    let mut columns = columns(ctx, &mut engine, pieces, in_series, chart);
    // A pie and a histogram draw their first series alone: each other is a
    // warning at it (chart.slices, chart.bins).
    let alone = match r#type {
        "pie" => Some((
            "doenet-w0152",
            "A pie chart draws one series, so only the first was drawn. Chart the others separately, or use a type that draws several series at once.",
        )),
        "histogram" => Some((
            "doenet-w0157",
            "A histogram draws one series, so only the first was drawn. Chart the others separately, or compare them with `type=\"box\"`.",
        )),
        _ => None,
    };
    if let Some((code, message)) = alone {
        for column in columns.iter().skip(1) {
            ctx.warn_at_attribute_of(column.at, None, code, message, &[]);
        }
        columns.truncate(1);
    }
    let numbered = matches!(r#type, "line" | "scatter")
        && columns.iter().any(|c| {
            c.series
                .is_some_and(|p| ctx.ref_attr_written(p, "x") != Some(None))
        });
    unread_settings(ctx, r#type, numbered);
    if numbered {
        points(ctx, &mut engine, r#type, &columns);
    } else {
        x_ignored(ctx, &columns);
        undrawn_values(ctx, r#type, &columns);
    }
    if r#type == "pie" {
        shares(ctx, &columns);
    }
    if !numbered && matches!(r#type, "bar" | "pie" | "line" | "scatter") {
        extra_categories(ctx, &columns);
    }
    if r#type == "histogram" {
        outside_bins(ctx, &mut engine, &columns);
    }
    past_bounds(ctx, &mut engine, r#type, numbered, &columns, bounds, chart);
}

/// The series of a chart with what each holds, or its own values.
fn columns(
    ctx: &mut PlanCtx<'_, '_>,
    engine: &mut crate::sym::Engine,
    pieces: &[ListPiece],
    in_series: bool,
    chart: NodeId,
) -> Vec<Column> {
    let mut read = |v: ChartValue| Datum {
        node: v.node,
        number: match v.given {
            Given::Text(t) => match number(engine, &t) {
                Some(x) if x.is_finite() => Number::Fixed(x),
                _ => Number::Undrawn,
            },
            Given::Reader(values) => Number::Reader(values),
            Given::Unknown => Number::Unknown,
        },
    };
    if !in_series {
        let mut values = Vec::new();
        for piece in pieces {
            own_value(ctx, piece, &mut values);
        }
        return vec![Column {
            at: chart,
            series: None,
            values: values.into_iter().map(read).collect(),
        }];
    }
    pieces
        .iter()
        .filter_map(|piece| {
            let ListPiece::Element(p) = piece else {
                return None;
            };
            let (at, _) = ctx.piece_written(*p)?;
            let values = ctx.values_written_in(*p).unwrap_or_else(|| {
                vec![ChartValue {
                    node: None,
                    given: Given::Unknown,
                }]
            });
            Some(Column {
                at,
                series: Some(*p),
                values: values.into_iter().map(&mut read).collect(),
            })
        })
        .collect()
}

/// The values `piece` of a chart's own content gives.
fn own_value(ctx: &mut PlanCtx<'_, '_>, piece: &ListPiece, out: &mut Vec<ChartValue>) {
    let p = match piece {
        ListPiece::Text(text) => {
            out.extend(split_pieces(text).into_iter().map(|t| ChartValue {
                node: None,
                given: Given::Text(t),
            }));
            return;
        }
        ListPiece::Element(p) | ListPiece::Reference(p) => *p,
        ListPiece::Math(_) => {
            out.push(ChartValue {
                node: None,
                given: Given::Unknown,
            });
            return;
        }
    };
    let ty = ctx.reference_type(p).ok().flatten();
    if ty.is_some_and(|ty| super::chart::CHART_TEXTS.contains(&ty)) {
        return;
    }
    let written = ctx.piece_written(p);
    let node = written.as_ref().map(|w| w.0);
    let given = match (piece, written) {
        (ListPiece::Element(_), Some((_, Some(text))))
            if matches!(ty, Some(ComponentType::Math | ComponentType::Number)) =>
        {
            Given::Text(text.trim().to_string())
        }
        (ListPiece::Reference(_), _) => match numbers_a_reader_gives(ctx, p) {
            Some(values) => Given::Reader(values),
            None => Given::Unknown,
        },
        _ => Given::Unknown,
    };
    out.push(ChartValue { node, given });
}

/// A value that is no finite number, at it.
fn undrawn_values(ctx: &mut PlanCtx<'_, '_>, r#type: &str, columns: &[Column]) {
    let Some((code, message)) = not_drawn(r#type) else {
        return;
    };
    for column in columns {
        for v in &column.values {
            if matches!(v.number, Number::Undrawn) {
                ctx.warn_at_attribute_of(column.place(v), None, code, message, &[]);
            }
        }
    }
}

/// An `x` on a series of a chart that draws nothing at one.
fn x_ignored(ctx: &mut PlanCtx<'_, '_>, columns: &[Column]) {
    for column in columns {
        if column
            .series
            .is_some_and(|p| ctx.ref_attr_written(p, "x") != Some(None))
        {
            ctx.warn_at_attribute_of(
                column.at,
                Some("x"),
                IGNORED,
                "the `x` attribute is ignored: only a line or a scatter chart draws a value at an `x`",
                &ignored("x", "seriesX"),
            );
        }
    }
}

/// On a numbered horizontal axis, a point needs both numbers: what lacks
/// the other isn't drawn (chart.points).
fn points(
    ctx: &mut PlanCtx<'_, '_>,
    engine: &mut crate::sym::Engine,
    r#type: &str,
    columns: &[Column],
) {
    let Some((code, message)) = not_drawn(r#type) else {
        return;
    };
    for column in columns {
        let Some(p) = column.series else { continue };
        let xs = match ctx.ref_attr_written(p, "x") {
            // None written, beside a series that has one.
            Some(None) => {
                ctx.warn_at_attribute_of(column.at, None, code, message, &[]);
                continue;
            }
            Some(Some(text)) => split_pieces(&text),
            None => {
                undrawn_values(ctx, r#type, std::slice::from_ref(column));
                continue;
            }
        };
        let bad: Vec<bool> = (xs.iter())
            .map(|x| !number(engine, x).is_some_and(f64::is_finite))
            .collect();
        if bad.contains(&true) {
            let value = xs.join(" ");
            ctx.error_at_attribute_of(
                column.at,
                Some("x"),
                "cells-bad-attribute-value",
                &format!(
                    "`x` is `{value}`, and an entry that isn't a number has no place on the axis: the value beside it isn't drawn"
                ),
                &[
                    ("attribute", "x".to_string()),
                    ("value", value.clone()),
                    ("wanted", "numbers".to_string()),
                ],
            );
        }
        let counted = column.counted();
        for (k, v) in column.values.iter().enumerate() {
            let beside = bad.get(k);
            if matches!(v.number, Number::Undrawn) && beside != Some(&true)
                || counted && beside.is_none()
            {
                ctx.warn_at_attribute_of(column.place(v), None, code, message, &[]);
            }
        }
        if counted && xs.len() > column.values.len() {
            ctx.warn_at_attribute_of(column.at, Some("x"), code, message, &[]);
        }
    }
}

/// On a pie, a negative value is no share, and values that add up to 0
/// are none at all (chart.slices).
fn shares(ctx: &mut PlanCtx<'_, '_>, columns: &[Column]) {
    let Some(column) = columns.first() else {
        return;
    };
    let mut counted = Vec::new();
    for v in &column.values {
        match v.number {
            Number::Fixed(x) if x < 0.0 => ctx.warn_at_attribute_of(
                column.place(v),
                None,
                "doenet-w0150",
                "A slice is a share of a total, so a pie chart draws no slice for a negative value and leaves it out of the total.",
                &[],
            ),
            Number::Fixed(x) => counted.push(x),
            Number::Undrawn => {}
            Number::Reader(_) | Number::Unknown => return,
        }
    }
    if !counted.is_empty() && counted.iter().sum::<f64>() <= 0.0 {
        ctx.warn(
            "doenet-w0151",
            "The values of this pie chart total zero, so there are no shares to draw. A pie needs at least one value above zero.",
        );
    }
}

/// More names than positions: the last name nothing (chart.categories).
fn extra_categories(ctx: &mut PlanCtx<'_, '_>, columns: &[Column]) {
    let Some(text) = ctx.written_attr_text("categories") else {
        return;
    };
    if columns.is_empty() || !columns.iter().all(Column::counted) {
        return;
    }
    let positions = columns.iter().map(|c| c.values.len()).max().unwrap_or(0);
    // A chart of no values has nothing to name yet.
    if positions == 0 || split_pieces(&text).len() <= positions {
        return;
    }
    let mut args = ignored("categories", "names");
    args.push(("used", positions.to_string()));
    ctx.warn_at_attribute(
        "categories",
        IGNORED,
        &format!(
            "only the first {positions} names in `categories` are used, one for each position of the chart"
        ),
        &args,
    );
}

/// Each setting written that the chart's type doesn't draw with, at it
/// (chart.settings), where no code of its own says so.
fn unread_settings(ctx: &mut PlanCtx<'_, '_>, r#type: &str, numbered: bool) {
    const AXES: &[&str] = &["bar", "line", "scatter", "box", "histogram"];
    const READ_BY: &[(&str, &[&str])] = &[
        ("barWidth", &["bar"]),
        ("layout", &["bar"]),
        ("markers", &["line"]),
        ("bins", &["histogram"]),
        ("closed", &["histogram"]),
        ("yMin", AXES),
        ("yMax", AXES),
        ("legend", &["bar", "line", "scatter", "pie", "histogram"]),
        (
            "legendPosition",
            &["bar", "line", "scatter", "pie", "histogram"],
        ),
        (
            "displayValues",
            &["bar", "line", "scatter", "pie", "histogram"],
        ),
        ("xMin", &["line", "scatter", "histogram"]),
        ("xMax", &["line", "scatter", "histogram"]),
    ];
    for &(attr, types) in READ_BY {
        if types.contains(&r#type)
            || ctx.written_attr_nodes(attr).is_none()
            // Said by a code of its own ([`super::chart`]).
            || (r#type, attr) == ("histogram", "barWidth")
        {
            continue;
        }
        let values = types
            .iter()
            .map(|t| format!("`{t}`"))
            .collect::<Vec<_>>()
            .join(" or ");
        ctx.warn_at_attribute(
            attr,
            "doenet-w0217",
            &format!(
                "The `{attr}` attribute is ignored: a `<chart>` reads it only when `type` is {values}, and here `type` is `{type}`."
            ),
            &[
                ("attribute", attr.to_string()),
                ("componentType", "chart".to_string()),
                ("mode", "type".to_string()),
                ("values", values.clone()),
                ("value", r#type.to_string()),
                ("written", "true".to_string()),
            ],
        );
    }
    if !matches!(r#type, "line" | "scatter") {
        return;
    }
    let (unread, reason, message): (&[&str], _, _) = if numbered {
        (
            &["categories"],
            "numberedAxis",
            "this chart's horizontal axis is numbered, by its series' `x`",
        )
    } else {
        (
            &["xMin", "xMax"],
            "namedAxis",
            "this chart's horizontal axis has names, not numbers: no `<series>` has an `x`",
        )
    };
    for &attr in unread {
        if ctx.written_attr_nodes(attr).is_some() {
            ctx.warn_at_attribute(
                attr,
                IGNORED,
                &format!("the `{attr}` attribute is ignored, because {message}"),
                &ignored(attr, reason),
            );
        }
    }
}

/// A histogram's values outside the cut points written: in no bin, an
/// info at each, as an author may mean to show the main part of the data
/// (chart.bins).
fn outside_bins(ctx: &mut PlanCtx<'_, '_>, engine: &mut crate::sym::Engine, columns: &[Column]) {
    let Some(cuts) = cut_points(ctx, engine) else {
        return;
    };
    let ([first, .., last], Some(column)) = (&cuts[..], columns.first()) else {
        return;
    };
    for v in &column.values {
        let outside = |x: &f64| x < first || x > last;
        if match &v.number {
            Number::Fixed(x) => outside(x),
            Number::Reader(xs) => xs.iter().any(outside),
            _ => false,
        } {
            ctx.info_at_attribute_of(
                column.place(v),
                None,
                "doenet-i0052",
                "Some observations fell outside the `bins` cut points, so they were not counted in any bar.",
                &[],
            );
        }
    }
}

/// What `bins` writes, empty for none or for what a histogram can't use:
/// None where the DoenetML doesn't show it.
fn cut_points(ctx: &PlanCtx<'_, '_>, engine: &mut crate::sym::Engine) -> Option<Vec<f64>> {
    if ctx.written_attr_nodes("bins").is_none() {
        return Some(Vec::new());
    }
    let text = ctx.written_attr_text("bins")?;
    let cuts: Option<Vec<f64>> = split_pieces(&text)
        .iter()
        .map(|t| number(engine, t).filter(|c| c.is_finite()))
        .collect();
    Some(
        cuts.filter(|cuts| cuts.windows(2).all(|w| w[0] <= w[1]))
            .unwrap_or_default(),
    )
}

/// Something drawn for a value: where a diagnostic about it goes, and the
/// extent it has along each axis, `x` where that is numbered.
struct Mark {
    at: NodeId,
    x: Option<(f64, f64)>,
    y: (f64, f64),
}

/// How one end of an axis is given.
enum Bound {
    /// By no attribute the axis can use.
    Free,
    At(f64),
    /// By one of these, as a reader chooses.
    Reader(Vec<f64>),
    /// By what a reader enters.
    Entered,
    /// By the run.
    Unknown,
}

const ENDS: [&str; 4] = ["xMin", "yMin", "xMax", "yMax"];

/// Whether what spans `extent` lies wholly past end `k` of its axis, at
/// `at`.
fn past(k: usize, at: f64, extent: (f64, f64)) -> bool {
    match k {
        0 | 1 => extent.1 < at,
        _ => extent.0 > at,
    }
}

/// The bounds written that can't be used, and what is drawn wholly past
/// one that can: an info at each value a bound the DoenetML fixes leaves
/// out, or at the bound where a reader could set it to leave one out
/// (chart.axes, DIAGNOSTICS-2.9).
fn past_bounds(
    ctx: &mut PlanCtx<'_, '_>,
    engine: &mut crate::sym::Engine,
    r#type: &str,
    numbered: bool,
    columns: &[Column],
    written: &[Option<Source>; 4],
    chart: NodeId,
) {
    if r#type == "pie" {
        return;
    }
    let x_axis = numbered || r#type == "histogram";
    let mut bounds = [Bound::Free, Bound::Free, Bound::Free, Bound::Free];
    for (k, bound) in bounds.iter_mut().enumerate() {
        let Some(source) = &written[k] else { continue };
        if k % 2 == 0 && !x_axis {
            continue;
        }
        *bound = if let Some(text) = ctx.source_text(source) {
            match number(engine, &text) {
                Some(x) if x.is_finite() => Bound::At(x),
                x => {
                    // One that is no number is an error where it is read.
                    if x.is_some() && ctx.written_attr_nodes(ENDS[k]).is_some() {
                        let shown = ctx.written_attr_text(ENDS[k]).unwrap_or(text);
                        ctx.error_at_attribute(
                            ENDS[k],
                            "cells-bad-attribute-value",
                            &format!(
                                "attribute '{}' cannot be '{}': an axis ends at a finite number",
                                ENDS[k],
                                shown.trim()
                            ),
                            &[
                                ("attribute", ENDS[k].to_string()),
                                ("value", shown.trim().to_string()),
                                ("wanted", "finite".to_string()),
                            ],
                        );
                    }
                    Bound::Free
                }
            }
        } else if let Some(values) = reader_choices(ctx, source) {
            Bound::Reader(values)
        } else if ctx.input_read_by(source).is_some() {
            Bound::Entered
        } else {
            Bound::Unknown
        };
    }
    // Reversed or equal, an axis has neither (an error at the chart).
    for (lo, hi) in [(0, 2), (1, 3)] {
        if let (Bound::At(a), Bound::At(b)) = (&bounds[lo], &bounds[hi])
            && a >= b
        {
            if [lo, hi]
                .iter()
                .any(|&k| ctx.written_attr_nodes(ENDS[k]).is_some())
            {
                ctx.error_at_attribute_of(
                    chart,
                    None,
                    "cells-chart-bounds-crossed",
                    &format!(
                        "`{}` must be less than `{}`: both are ignored",
                        ENDS[lo], ENDS[hi]
                    ),
                    &[
                        ("minimum", ENDS[lo].to_string()),
                        ("maximum", ENDS[hi].to_string()),
                    ],
                );
            }
            bounds[lo] = Bound::Free;
            bounds[hi] = Bound::Free;
        }
    }
    if bounds.iter().all(|b| matches!(b, Bound::Free)) {
        return;
    }
    let marks = marks(ctx, engine, r#type, numbered, columns);
    for (k, bound) in bounds.iter().enumerate() {
        let extents = marks.iter().filter_map(|m| {
            let extent = if k % 2 == 0 { m.x? } else { m.y };
            Some((m.at, extent))
        });
        match bound {
            Bound::Free | Bound::Unknown => {}
            Bound::At(at) => {
                for (node, _) in extents.filter(|(_, e)| past(k, *at, *e)) {
                    ctx.info_at_attribute_of(
                        node,
                        None,
                        "cells-chart-value-past-bound",
                        "A value here lies past a bound of this chart's axes, or could, and isn't drawn while it does.",
                        &[],
                    );
                }
            }
            Bound::Reader(_) | Bound::Entered => {
                let hides = |e: (f64, f64)| match bound {
                    Bound::Reader(ends) => ends.iter().any(|&at| past(k, at, e)),
                    _ => true,
                };
                let mut extents = extents;
                if extents.any(|(_, e)| hides(e)) {
                    ctx.info_at_attribute(
                        Some(ENDS[k]),
                        "cells-chart-bound-may-hide",
                        &format!(
                            "a reader can set `{}` so that a value lies past it: it isn't drawn then",
                            ENDS[k]
                        ),
                        &[("attribute", ENDS[k].to_string())],
                    );
                }
            }
        }
    }
}

/// The numbers a reader can give what `p` names, a slider or a choice.
fn numbers_a_reader_gives(ctx: &PlanCtx<'_, '_>, p: RefId) -> Option<Vec<f64>> {
    (ctx.texts_a_reader_gives(p)?.iter())
        .map(|t| t.trim().parse().ok())
        .collect()
}

/// The numbers a reader can give `source`, one reference to a slider.
fn reader_choices(ctx: &PlanCtx<'_, '_>, source: &Source) -> Option<Vec<f64>> {
    match source {
        Source::Flow(Flow::Alias(Arg::Ref(p, crate::compile::ir::Sel::Whole))) => {
            numbers_a_reader_gives(ctx, *p)
        }
        _ => None,
    }
}

/// What a chart draws for the values the DoenetML shows.
fn marks(
    ctx: &PlanCtx<'_, '_>,
    engine: &mut crate::sym::Engine,
    r#type: &str,
    numbered: bool,
    columns: &[Column],
) -> Vec<Mark> {
    let mut out = Vec::new();
    let stacked = r#type == "bar"
        && ctx
            .written_attr_text("layout")
            .is_some_and(|t| t.trim().eq_ignore_ascii_case("stacked"));
    // How far the bars of each position reach, up and down.
    let mut reach: Vec<(f64, f64)> = Vec::new();
    for column in columns {
        match r#type {
            "bar" if stacked => {
                let Some(values) = column.fixed() else { break };
                for (k, &v) in values.iter().enumerate() {
                    if reach.len() <= k {
                        reach.push((0.0, 0.0));
                    }
                    if !v.is_finite() {
                        continue;
                    }
                    let (up, down) = &mut reach[k];
                    let from = if v < 0.0 { down } else { up };
                    let to = *from + v;
                    out.push(Mark {
                        at: column.place(&column.values[k]),
                        x: None,
                        y: (from.min(to), from.max(to)),
                    });
                    *from = to;
                }
            }
            "bar" => {
                for (v, x) in each_number(column) {
                    out.push(Mark {
                        at: column.place(v),
                        x: None,
                        y: (x.min(0.0), x.max(0.0)),
                    });
                }
            }
            "line" | "scatter" => {
                let xs = numbered
                    .then(|| {
                        let text = ctx.ref_attr_written(column.series?, "x")??;
                        Some(split_pieces(&text))
                    })
                    .flatten();
                if numbered && (xs.is_none() || !column.counted()) {
                    continue;
                }
                for (k, v) in column.values.iter().enumerate() {
                    let x = match &xs {
                        None => None,
                        Some(xs) => {
                            let Some(x) = xs.get(k).and_then(|x| number(engine, x)) else {
                                continue;
                            };
                            if !x.is_finite() {
                                continue;
                            }
                            Some((x, x))
                        }
                    };
                    out.extend(numbers(v).map(|y| Mark {
                        at: column.place(v),
                        x,
                        y: (y, y),
                    }));
                }
            }
            "box" => {
                let Some(values) = column.fixed() else {
                    continue;
                };
                let outliers = chart_scale::outliers(&values);
                let near: Vec<f64> = (values.iter().copied())
                    .filter(|v| v.is_finite() && !outliers.contains(v))
                    .collect();
                let low = near.iter().copied().fold(f64::INFINITY, f64::min);
                let high = near.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                if low <= high {
                    out.push(Mark {
                        at: column.at,
                        x: None,
                        y: (low, high),
                    });
                }
                for (v, x) in column.values.iter().zip(&values) {
                    if outliers.contains(x) {
                        out.push(Mark {
                            at: column.place(v),
                            x: None,
                            y: (*x, *x),
                        });
                    }
                }
            }
            "histogram" => {
                let (Some(values), Some(bins)) = (column.fixed(), cut_points(ctx, engine)) else {
                    continue;
                };
                let right = ctx
                    .written_attr_text("closed")
                    .is_some_and(|t| t.trim().eq_ignore_ascii_case("right"));
                let (edges, counts) = chart_scale::histogram(&values, &bins, right);
                for (edge, &count) in edges.windows(2).zip(&counts) {
                    if count > 0.0 {
                        out.push(Mark {
                            at: column.at,
                            x: Some((edge[0], edge[1])),
                            y: (0.0, count),
                        });
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Each number a value of `column` is or can be, with it.
fn each_number(column: &Column) -> impl Iterator<Item = (&Datum, f64)> {
    (column.values.iter()).flat_map(|v| numbers(v).map(move |x| (v, x)))
}

fn numbers(v: &Datum) -> impl Iterator<Item = f64> + '_ {
    let (one, many) = match &v.number {
        Number::Fixed(x) => (Some(*x), &[][..]),
        Number::Reader(xs) => (None, &xs[..]),
        Number::Undrawn | Number::Unknown => (None, &[][..]),
    };
    one.into_iter().chain(many.iter().copied())
}
