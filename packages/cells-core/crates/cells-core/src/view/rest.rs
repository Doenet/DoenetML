//! The rest of the types (ADR 0120, step 5, PR 5): media, chemistry,
//! regions, fields and cobwebs drawn in a graph, the matrix, fraction,
//! number-line and orbital-diagram inputs, Parsons problems and pretzels,
//! paginators, a code editor, a chart, a ref, a cascade and an animation's
//! clock. The bridge's contracts for them (`contracts.ts`), ported.

use crate::order::{Gather as _, InOrder as _};
use serde_json::{Value, json};

use crate::document::{Child, CompIdx, Document};
use crate::program::SAMPLES;

use super::elements::{Contract, Props, props};
use super::graph::{curve_props, run};
use super::inputs::{
    input_credit, least_width, math_input_props, parsons_blocks, presentation, shown_items,
    takes_nothing,
};
use super::read::{Reader, children_of_type, described_by, flag, is_tag, list_cells, prop_cell};
use super::values::num;

/// The components of type `tag` whose parent is `c`, in order: those a
/// list's element children are, which its child list doesn't hold (a
/// chart's `<series>`, CORE-REQUESTS row 199).
fn held_of_type(doc: &Document, c: CompIdx, tag: &str) -> Vec<CompIdx> {
    (0..doc.n_components())
        .map(CompIdx::from_index)
        .filter(|&k| doc.parent(k) == Some(c) && doc.component_type(k).tag() == tag)
        .collect()
}

/// A chart's series: its `<series>` children, and those of what stands as
/// its children (a repeat's iterations, the case shown of a conditional),
/// in order, as the current core's series children are those its
/// composites make.
fn chart_series(r: &mut Reader<'_>, c: CompIdx) -> Vec<CompIdx> {
    fn under(r: &mut Reader<'_>, c: CompIdx, out: &mut Vec<CompIdx>) {
        let doc = r.doc;
        for k in (0..doc.n_components()).map(CompIdx::from_index) {
            if doc.parent(k) != Some(c) {
                continue;
            }
            if doc.component_type(k).tag() == "series" {
                out.push(k);
            } else if super::values::stands_as_shown(r, k) {
                under(r, k, out);
            }
        }
    }
    let mut out = Vec::new();
    under(r, c, &mut out);
    out
}

/// The first `live` cells of the capped list `c`'s entries, or of its
/// named sequence `sequence`: none where the length is no number.
fn live_cells(
    r: &Reader<'_>,
    c: CompIdx,
    sequence: Option<&str>,
    live: f64,
) -> Vec<crate::CellIdx> {
    let cells = r.doc.comp_cells(c);
    let shape = r.doc.component_type(c).shape();
    let slots = match sequence.and_then(|name| shape.sequence_position(name)) {
        Some(i) => shape.sequence_slots(cells.len(), i),
        None => {
            let table = r.doc.component_type(c).prop_defs().len();
            table..table + shape.list_len(cells.len())
        }
    };
    let slots = cells.get(slots).unwrap_or(&[]);
    slots[..slots.len().min(live.max(0.0) as usize)].to_vec()
}

/// The style `c` is drawn in as style number `n`, its cells recorded.
fn style_numbered(r: &mut Reader<'_>, c: CompIdx, n: f64) -> Value {
    let mut reads = Vec::new();
    let style = r.doc.selected_style_numbered(c, n, &mut reads);
    for cell in reads {
        r.follow(cell);
    }
    Value::Object(style)
}

/// The styles a chart draws in beside its `series`' own: a pie's, one a
/// slice (`sliceStyles`), from its first series' style number on, a slice
/// each value that is a share of the total; and, with no series, the
/// chart's (`selectedStyle`). None for a chart of no type.
fn chart_styles(r: &mut Reader<'_>, c: CompIdx, n: f64, series: &[Value], out: &mut Props) {
    let first = series.first();
    if out["chartType"] == "pie" {
        let start = first.and_then(|s| s["styleNumber"].as_f64()).unwrap_or(n);
        let slices = first
            .map_or(&out["values"], |s| &s["values"])
            .as_array()
            .map_or(0, |values| {
                let shares = values.iter().filter_map(Value::as_f64);
                shares.filter(|&v| v >= 0.0).count()
            });
        let styles: Vec<Value> = (0..slices)
            .map(|i| style_numbered(r, c, start + i as f64))
            .collect();
        out.insert("sliceStyles".into(), styles.into());
    } else if first.is_none() && !out["chartType"].is_null() {
        let style = style_numbered(r, c, n);
        out.insert("selectedStyle".into(), style);
    }
}

/// What a chart's drawing reads beside its data: how it is framed, as a
/// graph's, and, only where written, the rest. The drawing has the current
/// core's defaults; its frame has none of a chart's.
fn chart_drawing(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    if out["chartType"].is_null() {
        return;
    }
    out.insert(
        "width".into(),
        json!({ "size": r.num(c, "width"), "isAbsolute": true }),
    );
    out.insert("aspectRatio".into(), r.num(c, "aspectRatio").into());
    let show = super::graph::flag_or(r.doc, c, "showBorder", true);
    out.insert("showBorder".into(), show.into());
    let modes: [(&str, &[&str]); 2] = [
        ("displayMode", &["block", "inline"]),
        ("horizontalAlign", &["center", "left", "right"]),
    ];
    for (name, valid) in modes {
        let written = r.doc.attr_through(c, name).unwrap_or_default();
        let mode = valid
            .iter()
            .find(|v| written.trim().eq_ignore_ascii_case(v))
            .unwrap_or(&valid[0]);
        out.insert(name.into(), (*mode).into());
    }
    let bar_width = r.num(c, "barWidth");
    if bar_width.is_finite() && bar_width != 0.8 {
        out.insert("barWidth".into(), bar_width.into());
    }
    for (name, cell) in [
        ("xMin", "xMinWritten"),
        ("xMax", "xMaxWritten"),
        ("yMin", "yMinWritten"),
        ("yMax", "yMaxWritten"),
    ] {
        let v = r.num(c, cell);
        if v.is_finite() {
            out.insert(name.into(), v.into());
        }
    }
    if let Some(cell) = prop_cell(r.doc, c, "binsWritten").filter(|&cell| !r.cell(cell).is_nan()) {
        let one = |v: Value| if v.is_number() { v } else { Value::Null };
        let bins = match serde_json::from_str(&r.doc.math_ast(cell)) {
            Ok(Value::Array(items)) if items.first().is_some_and(|head| head == "list") => {
                items.into_iter().skip(1).map(one).collect()
            }
            Ok(v) => vec![one(v)],
            Err(_) => vec![Value::Null],
        };
        out.insert("bins".into(), bins.into());
    }
    // Its last `<xLabel>` and `<yLabel>`, a hidden one drawn as none, as a
    // graph's.
    let labels = held_of_type(r.doc, c, "xLabel");
    for tag in ["xLabel", "yLabel"] {
        let last = labels
            .iter()
            .rev()
            .find(|&&k| r.doc.written_tag(k) == Some(tag));
        if let Some(&k) = last
            && !super::read::hidden_by_hide(r, k)
        {
            let text = super::inputs::label_value(r, k);
            let latex = super::inputs::label_has_latex(&text);
            out.insert(format!("{tag}HasLatex"), latex.into());
            out.insert(tag.into(), text.into());
        }
    }
    // Its title, none where its last `<title>` is hidden on its own
    // account, as the current core's (`hiddenIgnoreParent`).
    let hidden_title = held_of_type(r.doc, c, "title")
        .last()
        .is_some_and(|&k| super::read::hidden_by_hide(r, k));
    let title = r.text(c, "title");
    if !title.is_empty() && !hidden_title {
        out.insert("title".into(), title.into());
    }
}

/// An input's presentation (its label, short description, …) and `more`.
fn input_with<const N: usize>(r: &mut Reader<'_>, c: CompIdx, more: [(&str, Value); N]) -> Props {
    let mut out = props(more);
    presentation(r, c, &mut out);
    out
}

/// The least width of the boxes of matrix or fraction input `c`, in
/// pixels, as its renderer takes it: its `minComponentWidth` in pixels,
/// else 0.
fn box_width(r: &mut Reader<'_>, c: CompIdx) -> f64 {
    match crate::components::inputs::text_input::read_size(&r.text(c, "minComponentWidth")) {
        Some((w, "px")) => w,
        _ => 0.0,
    }
}

/// The least width of box `c` of a matrix or a fraction input:
/// its input's `minComponentWidth` (#2996), as the current core's box, whose
/// renderer reads its own `minWidth`.
fn least_box_width(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    let doc = r.doc;
    let input = doc.parent(c).and_then(|p| {
        if is_tag(doc, p, "_matrixInputRow") {
            doc.parent(p)
        } else {
            Some(p)
        }
    });
    if let Some(p) = input.filter(|&p| prop_cell(doc, p, "minComponentWidth").is_some())
        && let Some(width) = least_width(&r.text(p, "minComponentWidth"))
    {
        out.insert("minWidth".into(), width);
    }
}

/// A matrix input's box's row and column, from 1: its row's place among
/// the matrix's rows and its place among that row's boxes.
fn matrix_box_place(doc: &Document, c: CompIdx) -> Option<(usize, usize)> {
    let row = doc
        .parent(c)
        .filter(|&p| is_tag(doc, p, "_matrixInputRow"))?;
    let matrix = doc.parent(row)?;
    let place = |of: CompIdx, tag: &str, k: CompIdx| {
        doc.children(of)
            .filter_map(|ch| match ch {
                Child::Component(m) if is_tag(doc, m, tag) => Some(m),
                _ => None,
            })
            .position(|m| m == k)
            .map(|i| i + 1)
    };
    Some((
        place(matrix, "_matrixInputRow", row)?,
        place(row, "_matrixComponentInput", c)?,
    ))
}

/// A short description: the text of the last `<shortDescription>` child,
/// trimmed, as the current core's
/// graph, chart and image trim it, so one written across lines doesn't
/// start with a newline (CORE-REQUESTS 46).
pub(crate) fn short_description(r: &mut Reader<'_>, c: CompIdx) -> String {
    let doc = r.doc;
    // A copy with none of its own is described as what it is a copy of,
    // and a chart, whose children are its values, holds its apart.
    let mut at = c;
    let child = loop {
        let mut own = described_by(r, at, "shortDescription");
        if own.is_none() && is_tag(doc, at, "chart") {
            own = held_of_type(doc, at, "shortDescription").pop();
        }
        if own.is_some() {
            break own;
        }
        match doc.referent(at) {
            Some(referent) => at = referent,
            None => break None,
        }
    };
    child
        .map(|k| described_text(r, k).trim().to_string())
        .unwrap_or_default()
}

/// The text of the `<shortDescription>` `k`.
pub(crate) fn described_text(r: &mut Reader<'_>, k: CompIdx) -> String {
    let doc = r.doc;
    let shown = shown_text(r, k);
    // Its value, where it holds more than text or extends another: its
    // children as text, as the current core writes them (`x²`,
    // CORE-REQUESTS row 181).
    let composed = doc.referent(k).is_some()
        || doc
            .children(k)
            .any(|ch| matches!(ch, crate::document::Child::Component(_)));
    match composed && doc.prop_cells(k, "value").is_some_and(|c| !c.is_empty()) {
        true => r.text(k, "value"),
        false => shown,
    }
}

/// The text component `k` shows, its children's composed (a
/// `<shortDescription>` naming `$p`), with every cell it can show read,
/// so the view diff sends it again when one changes (CORE-REQUESTS row
/// 69): the cells of `k`, of what is inside it, and of what each
/// reference there names.
pub(crate) fn shown_text(r: &mut Reader<'_>, k: CompIdx) -> String {
    let doc = r.doc;
    let mut stack = vec![k];
    let mut seen = crate::fx::HashSet::default();
    while let Some(c) = stack.pop() {
        if !seen.insert(c) {
            continue;
        }
        for &cell in doc.comp_cells(c) {
            r.follow(cell);
        }
        if let Some(referent) = doc.referent(c) {
            stack.push(referent);
        }
        for child in doc.children(c) {
            if let crate::document::Child::Component(x) = child {
                stack.push(x);
            }
        }
    }
    doc.rendered_text(k)
}

/// An image's and a video's place in the flow (ADR 0078): their width in
/// pixels, from the size the core settled, and their settings.
fn media_layout(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    // Its preset's, whatever its `width` reads as in a graph.
    let pixels = crate::components::containers::media::width_of(&r.text(c, "size"));
    out.insert(
        "width".into(),
        json!({ "size": pixels, "isAbsolute": true }),
    );
    out.insert(
        "horizontalAlign".into(),
        r.text(c, "horizontalAlign").into(),
    );
    out.insert("displayMode".into(), r.text(c, "displayMode").into());
    out.insert("shortDescription".into(), short_description(r, c).into());
    out.insert("hidden".into(), false.into());
}

/// A size attribute as CSS, a bare number in pixels; none when absent, or
/// no size that can be read (DIAGNOSTICS-2.8).
fn size_attr(doc: &Document, c: CompIdx, name: &str) -> Option<String> {
    let text = doc.attr_through(c, name)?;
    crate::components::containers::table_layout::size_text(&text)
}

/// An orbital diagram's rows, from the JSON the core holds them as; one
/// empty row for none.
pub(crate) fn diagram_rows(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|_| json!([{ "orbitalText": "", "boxes": [] }]))
}

/// The entries of the math a cell holds, as JavaScript math trees: a
/// list's items, else the one expression; none for the blank.
fn math_entries(r: &mut Reader<'_>, c: CompIdx, name: &str) -> Vec<Value> {
    let Some(cell) = prop_cell(r.doc, c, name) else {
        return Vec::new();
    };
    if r.cell(cell).is_nan() {
        return Vec::new();
    }
    let text = r.doc.math_ast(cell);
    let Ok(tree) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    if let Value::Array(items) = &tree
        && items.first().and_then(Value::as_str) == Some("list")
    {
        return items[1..].to_vec();
    }
    if tree
        .as_str()
        .is_some_and(|s| s == super::read::BLANK || s.is_empty())
    {
        return Vec::new();
    }
    vec![tree]
}

/// The number a math tree stands for: a number, ±∞, or a numeral; NaN
/// for anything else.
fn ast_number(tree: &Value) -> f64 {
    match tree {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Object(o) => match o.get("$").and_then(Value::as_str) {
            Some("Inf") => f64::INFINITY,
            Some("-Inf") => f64::NEG_INFINITY,
            _ => f64::NAN,
        },
        Value::String(s) => {
            let t = s.trim().to_lowercase();
            if t == "∞" || t == "infinity" {
                f64::INFINITY
            } else if t.is_empty() {
                f64::NAN
            } else {
                js_number_of(&t)
            }
        }
        _ => f64::NAN,
    }
}

/// `Number(t)` for a trimmed, lower-cased string: a decimal numeral, with
/// an exponent, or `-infinity`; NaN otherwise.
fn js_number_of(t: &str) -> f64 {
    match t {
        "-infinity" => f64::NEG_INFINITY,
        "+infinity" => f64::INFINITY,
        _ if t.contains(|ch: char| ch.is_ascii_alphabetic() && ch != 'e') => f64::NAN,
        _ => t.parse().unwrap_or(f64::NAN),
    }
}

/// A number line's points and the intervals between them, as the
/// current core's `pointsDisplayed` and `intervalsDisplayed`.
fn number_line(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    let values: Vec<f64> = math_entries(r, c, "points")
        .iter()
        .map(ast_number)
        .collect();
    let closed = math_entries(r, c, "pointsClosed");
    let subset_points: Vec<(f64, bool)> = values
        .iter()
        .enumerate()
        .map(|(i, &v)| (v, closed.get(i) == Some(&Value::Bool(true))))
        .filter(|(v, _)| v.is_finite())
        .collect();
    let intervals: Vec<(f64, f64)> = math_entries(r, c, "intervals")
        .iter()
        .filter_map(|iv| {
            let iv = iv.as_array()?;
            if iv.first()?.as_str()? != "interval" {
                return None;
            }
            let ends = iv.get(1)?.as_array()?;
            if ends.len() < 3 {
                return None;
            }
            Some((ast_number(&ends[1]), ast_number(&ends[2])))
        })
        .collect();
    let mut additional: Vec<f64> = math_entries(r, c, "additionalPoints")
        .iter()
        .map(ast_number)
        .filter(|x| x.is_finite())
        .collect();
    additional.order_by(f64::total_cmp);

    // The line as the core holds it, for a viewer's edits
    // (`numberLineEdit` in `@doenet/doenetml-core`), as the bridge sends it.
    // An interval's infinite end is sent tagged (`num`), as JSON has none.
    let line = json!({
        "points": subset_points
            .iter()
            .map(|&(value, in_subset)| json!({ "value": value, "inSubset": in_subset }))
            .collect::<Vec<_>>(),
        "intervals": intervals.iter().map(|&(lo, hi)| json!([num(lo), num(hi)])).collect::<Vec<_>>(),
        "additionalPoints": additional,
        "dx": num(r.num(c, "dx")),
        "xMin": num(r.num(c, "xMin")),
        "xMax": num(r.num(c, "xMax")),
    });

    let mut points = Vec::new();
    let mut shown_intervals = Vec::new();
    let mut interval_ind = 0;
    let mut add_ind = 0;
    let next_add = |i: usize| additional.get(i).copied().unwrap_or(f64::INFINITY);
    let mut last_end = f64::NEG_INFINITY;
    for (value, in_point) in subset_points
        .into_iter()
        .chain(std::iter::once((f64::INFINITY, false)))
    {
        let in_subset = interval_ind < intervals.len() && intervals[interval_ind].0 < value;
        while next_add(add_ind) < value {
            let a = next_add(add_ind);
            if a != last_end {
                points.push(json!({ "value": a, "inSubset": in_subset }));
                shown_intervals
                    .push(json!({ "left": num(last_end), "right": num(a), "inSubset": in_subset }));
                last_end = a;
            }
            add_ind += 1;
        }
        points.push(json!({ "value": value, "inSubset": in_point }));
        shown_intervals
            .push(json!({ "left": num(last_end), "right": num(value), "inSubset": in_subset }));
        last_end = value;
        if in_subset {
            interval_ind += 1;
        }
    }
    points.pop();
    out.insert("pointsDisplayed".into(), points.into());
    out.insert("intervalsDisplayed".into(), shown_intervals.into());
    out.insert("line".into(), line);
}

/// The outline of the region between a function's samples and another's
/// (or the axis) over `[b1, b2]`, closed; a sample with no value left
/// out; `flipped` draws `x = f(y)`. Empty when it has no functions or its
/// interval is no interval.
fn region_outline(
    r: &mut Reader<'_>,
    c: CompIdx,
    have: bool,
    two_functions: bool,
    flipped: bool,
) -> Vec<[f64; 2]> {
    let b1 = r.num(c, "boundaryValue1");
    let b2 = r.num(c, "boundaryValue2");
    if !have || !b1.is_finite() || !b2.is_finite() {
        return Vec::new();
    }
    let n = SAMPLES;
    let lo = b1.min(b2);
    let hi = b1.max(b2);
    let step = (hi - lo) / (n as f64 - 1.0);
    let along = |i: usize| if i == n - 1 { hi } else { lo + step * i as f64 };
    let first = run(r, c, "samples1", n);
    let second = if two_functions {
        run(r, c, "samples2", n)
    } else {
        vec![0.0; n]
    };
    let side = |values: &[f64]| -> Vec<[f64; 2]> {
        values
            .iter()
            .enumerate()
            .filter(|(_, v)| v.is_finite())
            .map(|(i, &v)| [along(i), v])
            .collect()
    };
    let mut outline = side(&first);
    outline.extend(side(&second).into_iter().rev());
    if outline.is_empty() {
        return outline;
    }
    outline.push(outline[0]);
    if flipped {
        outline.iter().map(|&[a, b]| [b, a]).collect()
    } else {
        outline
    }
}

/// A region's two functions as the current core's `fDefinitions` hand
/// them to its PreFigure drawing (#2925): each its formula and its
/// variable, as math trees; none while it has no functions, or while
/// either has no formula.
fn region_definitions(r: &mut Reader<'_>, c: CompIdx, have: bool) -> Value {
    if !have {
        return json!([]);
    }
    let kinds = [r.num(c, "functionKind1"), r.num(c, "functionKind2")];
    let mut tree = |name: &str| -> Option<Value> {
        let cell = prop_cell(r.doc, c, name)?;
        if r.cell(cell).is_nan() {
            return None;
        }
        serde_json::from_str(&r.doc.math_ast(cell)).ok()
    };
    let mut out = Vec::new();
    for (k, kind) in ["1", "2"].into_iter().zip(kinds) {
        // A function no renderer evaluates as a formula: its kind alone,
        // as the current core's `definitionType` (`function_kind`).
        if let Some(kind) = function_type(kind) {
            out.push(json!({ "functionType": kind }));
            continue;
        }
        let (Some(formula), Some(variable)) =
            (tree(&format!("function{k}")), tree(&format!("variable{k}")))
        else {
            return json!([]);
        };
        out.push(json!({
            "functionType": "formula",
            "formula": formula,
            "variables": [variable],
        }));
    }
    Value::Array(out)
}

/// The name a cobweb's vertex `i` is labeled with, after the current
/// core's renderer.
fn cobweb_vertex_label(i: usize, variable: &str) -> String {
    if i == 0 {
        return format!("({variable}_0,0)");
    }
    if i % 2 == 1 {
        return format!(
            "({variable}_{{{}}}, {variable}_{{{}}})",
            (i - 1) / 2,
            i.div_ceil(2)
        );
    }
    format!("({variable}_{{{}}}, {variable}_{{{}}})", i / 2, i / 2)
}

fn cobweb_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    if !r.in_graph {
        return Props::new();
    }
    let n = r.num(c, "numPoints");
    let n = if n.is_nan() { 0.0 } else { n.max(0.0) };
    let cells = r.doc.prop_cells(c, "vertices").unwrap_or_default();
    let vertices: Vec<[f64; 2]> = cells
        .chunks_exact(2)
        .take(n as usize)
        .map(|p| [r.cell(p[0]), r.cell(p[1])])
        .collect();
    let variable = match prop_cell(r.doc, c, "variable") {
        Some(cell) if !r.cell(cell).is_nan() => r.doc.math_text(cell),
        _ => "x".into(),
    };
    let curve = curve_props(r, c)
        .remove("numericalVertices")
        .unwrap_or(Value::Null);
    let labels: Vec<Value> = (0..vertices.len())
        .map(|i| cobweb_vertex_label(i, &variable).into())
        .collect();
    props([
        ("numericalVertices", json!(vertices)),
        // All a drag of it moves is its last vertex, which
        // `verticesDraggable` holds too: no handle then (#5559).
        (
            "draggable",
            (r.bool(c, "draggable") && r.bool(c, "verticesDraggable")).into(),
        ),
        ("numericalCurve", curve),
        ("vertexLabels", labels.into()),
        // Its style (#2922): its polyline's color, width and dash.
        ("selectedStyle", Value::Object(super::graph::style_of(r, c))),
    ])
}

/// The current core's `definitionType` of a function no renderer
/// evaluates as a formula, by its `functionKind` code; None for a
/// formula.
fn function_type(kind: f64) -> Option<&'static str> {
    match kind {
        1.0 => Some("interpolated"),
        2.0 => Some("piecewise"),
        _ => None,
    }
}

/// A field's function (ADR 0092), as the current core's `fDefinitions`
/// hand it to the renderer; none while it has no function.
fn field_definitions(r: &mut Reader<'_>, c: CompIdx) -> Value {
    if !r.bool(c, "haveFunction") {
        return json!([]);
    }
    let Some(kind) = function_type(r.num(c, "functionKind")) else {
        return formula_definitions(r, c, None);
    };
    if let Some(definition) = super::graph::evaluated_definition(r, c) {
        return json!([definition]);
    }
    // One whose pieces or points can't be told: its kind alone, as the
    // current core's `definitionType`, which the renderer draws no mark for.
    let outputs = r.num(c, "numOutputs");
    let outputs = if outputs.is_finite() && outputs >= 1.0 {
        outputs
    } else {
        1.0
    };
    (0..outputs as usize)
        .map(|component| {
            json!({
                "functionType": kind,
                "numInputs": r.num(c, "numInputs"),
                "numOutputs": outputs,
                "component": component,
            })
        })
        .collect()
}

/// The formula of `c`, a field or a function (its `expr` in its
/// `variablesExpr`), as the current core's `fDefinitions` of a formula:
/// one per output; none when it has no formula. `arity`: the inputs and
/// outputs of one whose type holds none (a function of one variable).
pub(crate) fn formula_definitions(
    r: &mut Reader<'_>,
    c: CompIdx,
    arity: Option<(f64, f64)>,
) -> Value {
    let mut tree = |name: &str| -> Option<Value> {
        let cell = prop_cell(r.doc, c, name)?;
        r.kept(cell).filter(|v| !v.is_nan())?;
        serde_json::from_str(&r.doc.math_ast(cell)).ok()
    };
    let vars = tree("variablesExpr").or_else(|| {
        // A function with no `variables` written: its one variable
        // (`variable`, `x` unless named).
        arity?;
        Some(tree("variable").unwrap_or_else(|| "x".into()))
    });
    let (Some(formula), Some(vars)) = (tree("expr"), vars) else {
        return json!([]);
    };
    let all_domains = tree("domain");
    let variables = match &vars {
        Value::Array(items)
            if matches!(
                items.first().and_then(Value::as_str),
                Some("tuple" | "vector")
            ) =>
        {
            Value::Array(items[1..].to_vec())
        }
        _ => json!([vars]),
    };
    let mut num_inputs = r.kept_prop(c, "numInputs").unwrap_or(f64::NAN);
    let mut num_outputs = r.kept_prop(c, "numOutputs").unwrap_or(f64::NAN);
    if let Some((inputs, outputs)) = arity {
        if !num_inputs.is_finite() {
            num_inputs = inputs;
        }
        if !num_outputs.is_finite() {
            num_outputs = outputs;
        }
    }
    let domain = if num_inputs == 1.0 {
        super::graph::interval_domain(r, c, "")
    } else if num_inputs >= 2.0 {
        // An interval per input, as its `domain` holds them, where the
        // type has one (a field's, a function's of several variables).
        match all_domains {
            Some(Value::Array(items)) if items.first().and_then(Value::as_str) == Some("list") => {
                Value::Array(items[1..].to_vec())
            }
            _ => Value::Null,
        }
    } else {
        Value::Null
    };
    let count = if num_outputs.is_finite() && num_outputs > 0.0 {
        num_outputs as usize
    } else {
        0
    };
    (0..count)
        .map(|component| {
            json!({
                "functionType": "formula",
                "formula": formula,
                "variables": variables,
                "numInputs": num_inputs,
                "numOutputs": num_outputs,
                "domain": domain,
                "component": component,
            })
        })
        .collect()
}

fn field_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    if !r.in_graph {
        return Props::new();
    }
    props([
        ("haveFunction", r.bool(c, "haveFunction").into()),
        ("fDefinitions", field_definitions(r, c)),
        ("dx", r.num(c, "dx").into()),
        ("dy", r.num(c, "dy").into()),
        ("xoffset", r.num(c, "xoffset").into()),
        ("yoffset", r.num(c, "yoffset").into()),
        ("markLength", r.num(c, "markLength").into()),
        ("maxMarks", r.num(c, "maxMarks").into()),
        ("normalize", r.bool(c, "normalize").into()),
        // Its style (#2922): its marks' color, width and dash.
        ("selectedStyle", Value::Object(super::graph::style_of(r, c))),
    ])
}

fn parsons_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let blocks = parsons_blocks(r.doc, c);
    let n = blocks.len();
    let shown = shown_items(r.doc, c, |cell| r.cell(cell)).unwrap_or_else(|| blocks.clone());
    let place = |b: CompIdx| shown.iter().position(|&s| s == b).map_or(0, |i| i + 1);
    let rows: Vec<f64> = blocks.iter().map(|&b| r.num(b, "solutionRow")).collect();
    let num_rows = rows
        .iter()
        .filter(|row| row.fract() == 0.0 && row.is_finite())
        .fold(0.0_f64, |m, &row| m.max(row)) as usize;
    let mut order = vec![0usize; num_rows];
    let mut indents = vec![Value::from(0); num_rows];
    for (k, &b) in blocks.iter().enumerate() {
        let row = rows[k];
        if row.fract() != 0.0 || !row.is_finite() || row < 1.0 {
            continue;
        }
        let at = row as usize - 1;
        order[at] = place(b);
        let indent = r.num(b, "solutionIndent");
        indents[at] = if indent.is_finite() {
            indent.into()
        } else {
            0.into()
        };
    }
    let max_indent = r.num(c, "maxIndent");
    let ids: Vec<Value> = shown.iter().map(|&b| r.id_of(b).into()).collect();
    // What a move is announced by, as the current core's `blocks[].text`.
    let texts: Vec<String> = (shown.iter())
        .map(|&b| super::matching::item_text(r.doc, b))
        .collect();
    let layout = if r.text(c, "layout") == "horizontal" {
        "horizontal"
    } else {
        "vertical"
    };
    let align = r.text(c, "horizontalAlign");
    let align = if align.is_empty() {
        "left".into()
    } else {
        align
    };
    let graded = r.bool(c, "indentationGraded");
    input_with(
        r,
        c,
        [
            ("blocks", ids.into()),
            ("blockTexts", texts.into()),
            ("initialOrder", (1..=n).collect::<Vec<_>>().into()),
            ("allSolutionOrder", order.into()),
            ("allSolutionIndents", indents.into()),
            ("indentationGraded", graded.into()),
            (
                "maxIndent",
                (if max_indent.is_finite() {
                    max_indent
                } else {
                    1.0
                })
                .into(),
            ),
            ("layout", layout.into()),
            ("horizontalAlign", align.into()),
        ],
    )
}

/// A pretzel's places: per problem shown, its statement and box, and the
/// given answer of the problem paired with it, each by element id.
fn pretzel_places(r: &mut Reader<'_>, c: CompIdx) -> Value {
    let doc = r.doc;
    let problems: Vec<CompIdx> = doc
        .children(c)
        .filter_map(|child| match child {
            Child::Component(k) if is_tag(doc, k, "_pretzelArranger") => {
                Some(children_of_type(doc, k, "pretzelProblem"))
            }
            _ => None,
        })
        .flatten()
        .collect();
    let cells = list_cells(doc, c);
    let n = problems.len();
    if cells.len() != 4 * n {
        return json!([]);
    }
    let mut out = Vec::new();
    for i in 0..n {
        let pick = |v: f64| -> Option<CompIdx> {
            (v.fract() == 0.0 && v >= 1.0)
                .then(|| problems.get(v as usize - 1).copied())
                .flatten()
        };
        let shown = pick(r.cell(cells[i]));
        let paired = pick(r.cell(cells[n + i]));
        // A hidden statement isn't drawn; its problem's answer and box
        // are (#5044).
        let statement_hidden = shown
            .and_then(|k| children_of_type(doc, k, "statement").last().copied())
            .is_some_and(|st| super::read::hidden_by_hide(r, st));
        let mut last = |k: Option<CompIdx>, ty: &str| -> Value {
            k.and_then(|k| children_of_type(doc, k, ty).last().copied())
                .and_then(|f| r.id_of(f))
                .map_or(Value::Null, Value::from)
        };
        let statement = if statement_hidden {
            Value::Null
        } else {
            last(shown, "statement")
        };
        let answer = last(paired, "givenAnswer");
        let response = last(shown, "_pretzelResponse");
        out.push(json!({ "statement": statement, "answer": answer, "response": response }));
    }
    out.into()
}

/// Whether `c`, a `<givenAnswer>`, is a pretzel problem's.
fn in_pretzel(doc: &Document, c: CompIdx) -> bool {
    doc.parent(c)
        .is_some_and(|p| is_tag(doc, p, "pretzelProblem"))
}

/// Whether a container above `c` has a section-wide check work whose
/// button submits it (ADR 0097), so it shows none of its own.
pub(crate) fn under_check_work(r: &mut Reader<'_>, c: CompIdx) -> bool {
    let mut p = r.doc.parent(c);
    while let Some(at) = p {
        if prop_cell(r.doc, at, "suppressAnswerSubmitButtons").is_some()
            && r.bool(at, "suppressAnswerSubmitButtons")
        {
            return true;
        }
        p = r.doc.parent(at);
    }
    false
}

/// Whether `to` is an address a link may go to: not empty, not a reference
/// to what isn't there (`$x`), and not one a browser runs as a script or
/// makes a page of (it skips spaces and control characters in the scheme).
fn is_address(to: &str) -> bool {
    let plain: String = to
        .chars()
        .filter(|ch| !ch.is_whitespace() && !ch.is_control())
        .collect::<String>()
        .to_ascii_lowercase();
    !plain.is_empty()
        && !plain.starts_with('$')
        && !["javascript:", "vbscript:", "data:"]
            .iter()
            .any(|scheme| plain.starts_with(scheme))
}

/// Whether `c` is shown now: neither it nor what it is in is hidden or in a
/// case not shown.
fn shown_now(r: &mut Reader<'_>, c: CompIdx) -> bool {
    let doc = r.doc;
    let gates: Vec<_> = doc.gates_around(c).collect();
    gates.into_iter().all(|gate| r.cell(gate) == 1.0)
        && std::iter::successors(Some(c), |&p| doc.parent(p))
            .all(|p| !super::read::hidden_by_hide(r, p))
}

/// The element a ref's `to` names: the component the core resolved where
/// the ref is written (#2947); none for a web address, or a reference
/// that names nothing or what isn't shown, which it leads to again once it
/// is (ref.link, #5973).
fn ref_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let to = r.doc.attr_text(c, "to");
    // A link to another activity, `doenet:<id>` and what follows it (a
    // query or a fragment), as the current core sends it: the host turns
    // it into an address (its `doenetViewerUrl`), so no `url` is sent.
    let activity = to
        .as_deref()
        .and_then(|t| t.strip_prefix("doenet:"))
        .map(|rest| rest.split_at(rest.find(['?', '#']).unwrap_or(rest.len())))
        .map(|(id, postfix)| (id.to_string(), postfix.to_string()));
    let target = r.doc.components.link_target(c);
    let shown = (r.doc.components.link_targets(c)).find(|&t| shown_now(r, t));
    // Any other address as written, as the current core sends it: a web
    // address, a mail or telephone one, one relative to the page, or a
    // fragment of it (`#n`).
    let url = to
        .filter(|t| target.is_none() && activity.is_none() && is_address(t))
        .map_or(Value::Null, Value::from);
    // The iteration a name is alone in leads to it too, by its own address,
    // and one that several cases hold has one address.
    let several = r.doc.components.link_targets(c).nth(1).is_some();
    let address = shown.and_then(|t| {
        let url = r.text(c, "url");
        let own = r.html_id(t)?;
        let after = own.strip_prefix(url.strip_prefix('#')?);
        let alone = after.and_then(|s| s.strip_prefix('.')) == r.doc.name(t);
        (several || alone && r.doc.name(t).is_some()).then(|| url[1..].to_string())
    });
    let target = shown
        .and_then(|t| r.id_of(t))
        .map_or(Value::Null, Value::from);
    let mut out = props([
        ("url", url),
        ("targetId", target),
        // What it shows when it has no content (ref.text, #4150): what
        // the reader sees on its target, as its `linkText` holds it.
        ("linkText", r.text(c, "linkText").into()),
        // Drawn as a button (#3350).
        (
            "createButton",
            super::graph::flag_or(r.doc, c, "createButton", false).into(),
        ),
        // A button that is disabled can't be pressed; a link stays one.
        ("disabled", (r.kept_prop(c, "disabled") == Some(1.0)).into()),
    ]);
    if let Some(address) = address {
        out.insert("targetRendererId".into(), address.into());
    }
    if let Some((id, postfix)) = activity {
        out.insert("activityId".into(), id.into());
        out.insert("activityUrlPostfix".into(), postfix.into());
    }
    out
}

/// The contracts of the rest of the types, by tag.
pub(crate) fn contracts() -> &'static [(&'static str, Contract)] {
    const fn with(props: fn(&mut Reader<'_>, CompIdx) -> Props) -> Contract {
        Contract {
            props: Some(props),
            ..Contract::PLAIN
        }
    }
    const fn bare_with(props: fn(&mut Reader<'_>, CompIdx) -> Props) -> Contract {
        Contract {
            props: Some(props),
            no_children: true,
            ..Contract::PLAIN
        }
    }
    // A chemistry component drawn as math: the LaTeX its `latex` prop
    // holds, which the core makes.
    const fn chemistry() -> Contract {
        Contract {
            name: Some("math"),
            props: Some(|r, c| {
                props([
                    ("latex", r.text(c, "latex").into()),
                    // As written where it takes one (an electron
                    // configuration's, #2866), else inline.
                    ("renderMode", super::math::render_mode(r, c).into()),
                ])
            }),
            no_children: true,
            ..Contract::PLAIN
        }
    }
    static ALL: &[(&str, Contract)] = &[
        (
            "image",
            with(|r, c| {
                let mut out = Props::new();
                media_layout(r, c, &mut out);
                out.insert("decorative".into(), r.bool(c, "decorative").into());
                out.insert("rotate".into(), r.num(c, "rotate").into());
                let source = r.text(c, "source");
                out.insert(
                    "imageId".into(),
                    doenet_image_id(&source).map_or(Value::Null, Value::from),
                );
                out.insert("source".into(), source.into());
                let ratio = r.num(c, "aspectRatio");
                out.insert(
                    "aspectRatio".into(),
                    if ratio.is_nan() {
                        Value::Null
                    } else {
                        ratio.into()
                    },
                );
                out.insert("clickTarget".into(), r.click_target(c).into());
                image_attribution(r.doc, c, &mut out);
                // In a graph: as wide, in the graph's units, as its width
                // written in pixels, else that percent of the graph's
                // width, else its size's (`widthForGraph`, CORE-REQUESTS
                // row 72).
                let doc = r.doc;
                if let Some(graph) = std::iter::successors(doc.parent(c), |&p| doc.parent(p))
                    .find(|&p| doc.component_type(p).tag() == "graph")
                {
                    let width = r.text(c, "graphWidth");
                    let size = match crate::components::Length::parse(&width) {
                        Some(w) if w.absolute => w.size,
                        w => {
                            w.map_or(50.0, |w| w.size) / 100.0
                                * (r.num(graph, "xmax") - r.num(graph, "xmin"))
                        }
                    };
                    out.insert(
                        "widthForGraph".into(),
                        json!({ "size": size, "isAbsolute": true }),
                    );
                }
                out
            }),
        ),
        (
            "video",
            with(|r, c| {
                let mut out = Props::new();
                media_layout(r, c, &mut out);
                let or_null = |s: String| if s.is_empty() { Value::Null } else { s.into() };
                out.insert("youtube".into(), or_null(r.text(c, "youtube")));
                out.insert("source".into(), or_null(r.text(c, "source")));
                out.insert("aspectRatio".into(), (16.0 / 9.0).into());
                // What its player reported (#3002), which a renderer
                // plays, pauses and seeks by.
                out.insert("state".into(), r.text(c, "state").into());
                out.insert("time".into(), r.num(c, "time").into());
                out
            }),
        ),
        // Drawn as nothing: its renderer is the clock that calls
        // `advanceAnimation` (ADR 0116).
        (
            "animateFromSequence",
            bare_with(|r, c| {
                props([
                    ("animationOn", r.bool(c, "animationOn").into()),
                    ("animationInterval", r.num(c, "animationInterval").into()),
                ])
            }),
        ),
        // The display math of its `latex`, the system and its initial
        // conditions as aligned rows.
        (
            "odeSystem",
            Contract {
                name: Some("math"),
                props: Some(|r, c| {
                    props([
                        ("latex", r.text(c, "latex").into()),
                        ("renderMode", "align".into()),
                    ])
                }),
                no_children: true,
                ..Contract::PLAIN
            },
        ),
        ("atom", chemistry()),
        ("ion", chemistry()),
        ("ionicCompound", chemistry()),
        ("electronConfiguration", chemistry()),
        // A table of its values, named by its type and headed by its
        // `categories`.
        (
            "chart",
            with(|r, c| {
                let chart_type = if r.missing(c, "type") {
                    Value::Null
                } else {
                    let t = r.text(c, "type");
                    if t.is_empty() { Value::Null } else { t.into() }
                };
                // The name of each of its positions, as many as it has; none
                // for a chart of no type, which draws nothing.
                let positions = match chart_type {
                    Value::Null => 0.0,
                    _ => r.num(c, "numPositions"),
                };
                let categories: Vec<Value> = live_cells(r, c, Some("categories"), positions)
                    .into_iter()
                    .map(|cell| super::read::string(r.doc, r.cell(cell)).into())
                    .collect();
                // Its values, and the attributes its PreFigure drawing
                // reads as written (#2925), each as the current core holds
                // it; one not written is left out, for its default.
                let live = r.num(c, "numValues");
                let values: Vec<Value> = live_cells(r, c, None, live)
                    .into_iter()
                    .map(|cell| num(r.cell(cell)))
                    .collect();
                let mut out = props([
                    ("chartType", chart_type),
                    ("categories", categories.into()),
                    ("shortDescription", short_description(r, c).into()),
                    ("values", values.into()),
                    // Whether it describes nothing (DIAGNOSTICS-1.3), as an
                    // image's and a graph's.
                    ("decorative", r.bool(c, "decorative").into()),
                ]);
                // Its `<series>` children, each a series of its own, as the
                // current core's `seriesData` (CORE-REQUESTS row 199): sent
                // only where it has one. Its list holds no element child, so
                // each is found as a component whose parent it is.
                // Each in its own style number, else the chart's and one more
                // for each series before it, as the current core's
                // `seriesStyleNumbers`.
                // A chart draws in a style's colors, so style 0, which draws
                // none, is read as 1, as the current core's default.
                let (chart_style, reads) = r.doc.style_number(c);
                for cell in reads {
                    r.follow(cell);
                }
                let chart_style = if chart_style == 0.0 { 1.0 } else { chart_style };
                // A hidden one keeps its place among the style numbers and
                // is not drawn, as the current core's.
                let children = chart_series(r, c);
                let mut shown = Vec::with_capacity(children.len());
                for (i, &k) in children.iter().enumerate() {
                    if !super::read::hidden_by_hide(r, k) {
                        shown.push((i, k));
                    }
                }
                let series: Vec<Value> = shown
                    .into_iter()
                    .map(|(i, k)| {
                        let (own, reads) = r.doc.written_style_number(k);
                        for cell in reads {
                            r.follow(cell);
                        }
                        let n = own.unwrap_or(chart_style + i as f64);
                        let style = style_numbered(r, k, n);
                        let live = r.num(k, "numComponents");
                        let values: Vec<Value> = live_cells(r, k, None, live)
                            .into_iter()
                            .map(|cell| num(r.cell(cell)))
                            .collect();
                        // Its last `<label>`, which its list holds as no child.
                        // One of only spaces is none (chart.legend).
                        let label = match held_of_type(r.doc, k, "label").last() {
                            Some(&l) => super::inputs::label_value(r, l),
                            None => String::new(),
                        };
                        let label = if label.trim().is_empty() {
                            String::new()
                        } else {
                            label
                        };
                        let mut one = props([
                            (
                                "labelHasLatex",
                                super::inputs::label_has_latex(&label).into(),
                            ),
                            ("label", label.into()),
                            ("values", values.into()),
                            ("styleNumber", n.into()),
                            ("selectedStyle", style),
                        ]);
                        // Where its points are, for a series that says.
                        let live = r.num(k, "numX");
                        if !live.is_nan() {
                            let x: Vec<Value> = live_cells(r, k, Some("x"), live)
                                .into_iter()
                                .map(|cell| num(r.cell(cell)))
                                .collect();
                            one.insert("x".into(), x.into());
                        }
                        Value::Object(one.into_iter().gathered())
                    })
                    .collect();
                chart_styles(r, c, chart_style, &series, &mut out);
                // Sent though empty where every one is hidden.
                if !children.is_empty() {
                    out.insert("series".into(), series.into());
                }
                chart_drawing(r, c, &mut out);
                for name in ["legend", "displayValues", "markers"] {
                    if r.doc.attr_through(c, name).is_some() {
                        out.insert(
                            name.into(),
                            super::graph::flag_or(r.doc, c, name, true).into(),
                        );
                    }
                }
                for name in ["legendPosition", "layout", "closed"] {
                    if let Some(text) = r.doc.attr_through(c, name) {
                        out.insert(name.into(), text.trim().to_lowercase().into());
                    }
                }
                out
            }),
        ),
        // A matrix input (ADR 0045): its label and size, and as its
        // children its rows, each a span of its boxes.
        (
            "matrixInput",
            Contract {
                props: Some(|r, c| {
                    let (rows, columns) = (r.num(c, "numRows"), r.num(c, "numColumns"));
                    // Shown unless written false: the core's default (`echo("true")`).
                    // Bound to a vector or a matrix, whose size can't
                    // change, they aren't drawn (#5249).
                    let show = super::graph::flag_or(r.doc, c, "showSizeControls", true)
                        && !(prop_cell(r.doc, c, "sizeFixed").is_some() && r.bool(c, "sizeFixed"));
                    let width = box_width(r, c);
                    let mut out = input_with(
                        r,
                        c,
                        [
                            ("numRows", rows.into()),
                            ("numColumns", columns.into()),
                            ("showSizeControls", show.into()),
                            ("minComponentWidth", width.into()),
                        ],
                    );
                    input_credit(r, c, false, &mut out);
                    out
                }),
                exclude_child: Some(|doc, k| !is_tag(doc, k, "_matrixInputRow")),
                ..Contract::PLAIN
            },
        ),
        (
            "_matrixInputRow",
            Contract {
                name: Some("span"),
                ..Contract::PLAIN
            },
        ),
        (
            "_matrixComponentInput",
            Contract {
                name: Some("mathInput"),
                props: Some(|r, c| {
                    let mut out = math_input_props(r, c);
                    // Named by its place, as DoenetViewer's MatrixInput.js
                    // names each box: "row 2, column 3".
                    if let Some((row, column)) = matrix_box_place(r.doc, c) {
                        out.insert(
                            "shortDescription".into(),
                            format!("row {row}, column {column}").into(),
                        );
                    }
                    least_box_width(r, c, &mut out);
                    out
                }),
                ..Contract::PLAIN
            },
        ),
        // A fraction input (ADR 0045): its label, and as its children its
        // numerator's and its denominator's math inputs.
        (
            "fractionInput",
            Contract {
                props: Some(|r, c| {
                    let width = box_width(r, c);
                    let mut out = input_with(r, c, [("minComponentWidth", width.into())]);
                    input_credit(r, c, false, &mut out);
                    out
                }),
                exclude_child: Some(|doc, k| !is_tag(doc, k, "_fractionInputComponent")),
                ..Contract::PLAIN
            },
        ),
        // A box of a fraction input: a math input showing its fraction
        // input's credit, as the current core's box mirrors its parent's.
        (
            "_fractionInputComponent",
            Contract {
                name: Some("mathInput"),
                props: Some(|r, c| {
                    let mut out = math_input_props(r, c);
                    if let Some(parent) = r.doc.parent(c) {
                        // Its second box is its denominator.
                        let mut boxes = r.doc.children(parent).filter(|k| {
                            matches!(*k, Child::Component(k) if is_tag(r.doc, k, "_fractionInputComponent"))
                        });
                        let denominator =
                            matches!(boxes.nth(1), Some(Child::Component(k)) if k == c);
                        input_credit(r, parent, denominator, &mut out);
                    }
                    least_box_width(r, c, &mut out);
                    // Its fraction input says the credit; the box's own
                    // description stays its part.
                    out.insert(
                        "includeValidationStateInShortDescription".into(),
                        false.into(),
                    );
                    out
                }),
                ..Contract::PLAIN
            },
        ),
        // A cascade (ADR 0062): a block around the steps it shows, its
        // `<title>` not drawn; a message, when shown, a paragraph, as the
        // current core's `cascadeMessage` is a `<p>` (`Aliases.js`).
        (
            "cascade",
            Contract {
                name: Some("div"),
                exclude_child: Some(|doc, k| is_tag(doc, k, "title")),
                ..Contract::PLAIN
            },
        ),
        (
            "cascadeMessage",
            Contract {
                name: Some("p"),
                ..Contract::PLAIN
            },
        ),
        ("parsons", bare_with(parsons_props)),
        ("block", Contract::PLAIN),
        ("anyOrder", Contract::PLAIN),
        ("slopeField", bare_with(field_props)),
        ("vectorField", bare_with(field_props)),
        // A code editor (ADR 0118): the edit in progress, the committed
        // value, and its layout as written.
        (
            "codeEditor",
            bare_with(|r, c| {
                let doc = r.doc;
                props([
                    ("immediateValue", r.text(c, "immediateValue").into()),
                    ("value", r.text(c, "value").into()),
                    (
                        "width",
                        size_attr(doc, c, "width")
                            .unwrap_or_else(|| "100%".into())
                            .into(),
                    ),
                    (
                        "height",
                        size_attr(doc, c, "height")
                            .unwrap_or_else(|| "400px".into())
                            .into(),
                    ),
                    // One that takes nothing can't be typed in
                    // (INHERITANCE-1.4).
                    (
                        "readOnly",
                        (flag(doc, c, "readOnly") || takes_nothing(r, c)).into(),
                    ),
                    ("showResults", flag(doc, c, "showResults").into()),
                    ("showFormatter", flag(doc, c, "showFormatter").into()),
                    ("resultsLocation", r.text(c, "resultsLocation").into()),
                    ("initialOpenTab", r.text(c, "initialOpenTab").into()),
                ])
            }),
        ),
        // A solution named "Answer", revealed by the reader.
        (
            "givenAnswer",
            Contract {
                // Inside a pretzel, a problem's given answer is its content
                // alone, drawn beside another problem's statement.
                name_of: Some(|doc, c, _| {
                    Some(if in_pretzel(doc, c) {
                        "span"
                    } else {
                        "solution"
                    })
                }),
                props: Some(|r, c| {
                    if in_pretzel(r.doc, c) {
                        return Props::new();
                    }
                    props([
                        ("open", r.bool(c, "open").into()),
                        ("canBeClosed", true.into()),
                        (
                            "sectionName",
                            super::elements::disclosed_as(
                                r,
                                c,
                                "section-name.given-answer",
                                "Answer",
                            )
                            .into(),
                        ),
                        ("hide", false.into()),
                    ])
                }),
                // A pretzel answer's label and short description describe
                // an input it has none of: they aren't shown (#5496).
                exclude_child: Some(|doc, k| {
                    // Its children are held in the container that
                    // postpones their rendering.
                    let mut up = doc.parent(k);
                    while let Some(g) = up.filter(|&g| is_tag(doc, g, "_postponeRenderContainer")) {
                        up = doc.parent(g);
                    }
                    let in_pretzel = up.is_some_and(|g| in_pretzel(doc, g));
                    if is_tag(doc, k, "title") {
                        // Its heading, where it has one.
                        return !in_pretzel;
                    }
                    in_pretzel && (is_tag(doc, k, "label") || is_tag(doc, k, "shortDescription"))
                }),
                ..Contract::PLAIN
            },
        ),
        // A paginator shows its `currentPage`-th child component alone.
        (
            "paginator",
            Contract {
                props: Some(|r, c| {
                    props([
                        ("currentPage", r.num(c, "currentPage").into()),
                        ("numPages", r.num(c, "numPages").into()),
                    ])
                }),
                exclude_child_read: Some(|r, c, child| {
                    let doc = r.doc;
                    let index = doc
                        .children(c)
                        .filter_map(|k| match k {
                            // A `<setup>` is no page (#5555).
                            Child::Component(k)
                                if !super::kinds::is(
                                    doc.component_type(k),
                                    super::kinds::OMITTED,
                                ) =>
                            {
                                Some(k)
                            }
                            _ => None,
                        })
                        .position(|k| k == child);
                    let current = r.num(c, "currentPage");
                    index.map_or(-1.0, |i| i as f64) != current - 1.0
                }),
                ..Contract::PLAIN
            },
        ),
        (
            "paginatorControls",
            bare_with(|r, c| {
                let doc = r.doc;
                let attr = |name| doc.attr_through(c, name).map_or(Value::Null, Value::from);
                props([
                    ("currentPage", r.num(c, "currentPage").into()),
                    ("numPages", r.num(c, "numPages").into()),
                    ("disabled", r.bool(c, "disabled").into()),
                    ("previousLabel", attr("previousLabel")),
                    ("nextLabel", attr("nextLabel")),
                    ("pageLabel", attr("pageLabel")),
                ])
            }),
        ),
        ("ref", with(ref_props)),
        ("cobwebPolyline", bare_with(cobweb_props)),
        // Its lattice: the renderer places the pegs over what the graph
        // shows.
        (
            "pegboard",
            with(|r, c| {
                if !r.in_graph {
                    return Props::new();
                }
                props([
                    ("dx", r.num(c, "dx").into()),
                    ("dy", r.num(c, "dy").into()),
                    ("xOffset", r.num(c, "xOffset").into()),
                    ("yOffset", r.num(c, "yOffset").into()),
                ])
            }),
        ),
        // A pretzel: its problems named place by place in `places`; its
        // button submits the responses, as an answer's does.
        (
            "pretzel",
            bare_with(|r, c| {
                props([
                    ("places", pretzel_places(r, c)),
                    ("mode", r.text(c, "mode").into()),
                    ("maxNumColumns", r.num(c, "maxNumColumns").into()),
                    ("creditAchieved", r.num(c, "credit").into()),
                    ("numSubmissions", r.num(c, "numSubmissions").into()),
                    ("justSubmitted", r.bool(c, "justSubmitted").into()),
                    ("numAttemptsLeft", r.num(c, "numAttemptsLeft").into()),
                    ("disabled", takes_nothing(r, c).into()),
                    // Whether it shows correctness and colors its boxes
                    // (answer.show-correctness, answer.color-correctness).
                    ("showCorrectness", r.bool(c, "showCorrectness").into()),
                    (
                        "colorCorrectness",
                        (r.bool(c, "showCorrectness") && r.bool(c, "colorCorrectness")).into(),
                    ),
                    ("delegateCheckWork", under_check_work(r, c).into()),
                ])
            }),
        ),
        (
            "_pretzelResponse",
            bare_with(|r, c| {
                props([
                    ("value", r.text(c, "value").into()),
                    ("disabled", takes_nothing(r, c).into()),
                ])
            }),
        ),
        (
            "regionBetweenCurveXAxis",
            bare_with(|r, c| {
                if !r.in_graph {
                    return Props::new();
                }
                let have = r.bool(c, "haveFunction");
                props([(
                    "numericalOutline",
                    json!(region_outline(r, c, have, false, false)),
                )])
            }),
        ),
        (
            "regionBetweenCurves",
            bare_with(|r, c| {
                if !r.in_graph {
                    return Props::new();
                }
                let have = r.bool(c, "haveFunctions");
                let flipped = r.bool(c, "flipFunctions");
                let (b1, b2) = (r.num(c, "boundaryValue1"), r.num(c, "boundaryValue2"));
                props([
                    (
                        "numericalOutline",
                        json!(region_outline(r, c, have, true, flipped)),
                    ),
                    // What its PreFigure drawing reads, as the current
                    // core's `RegionBetweenCurves.js` hands it over (#2925).
                    ("haveFunctions", have.into()),
                    ("flipFunctions", flipped.into()),
                    ("boundaryValues", json!([num(b1), num(b2)])),
                    ("fDefinitions", region_definitions(r, c, have)),
                ])
            }),
        ),
        // A diagram is held as the JSON of its rows.
        (
            "orbitalDiagram",
            bare_with(|r, c| props([("value", diagram_rows(&r.text(c, "value")))])),
        ),
        (
            "orbitalDiagramInput",
            with(|r, c| {
                let rows = diagram_rows(&r.text(c, "rows"));
                let row = r.num(c, "selectedRowIndex");
                let b = r.num(c, "selectedBoxIndex");
                let fixed = takes_nothing(r, c);
                input_with(
                    r,
                    c,
                    [
                        ("rows", rows),
                        ("selectedRowIndex", row.into()),
                        ("selectedBoxIndex", b.into()),
                        // It has no buttons where it takes nothing.
                        ("fixed", fixed.into()),
                    ],
                )
            }),
        ),
        // A number line: the points and intervals it shows, its bounds,
        // and whether its controls show.
        (
            "subsetOfRealsInput",
            bare_with(|r, c| {
                let mut out = Props::new();
                presentation(r, c, &mut out);
                number_line(r, c, &mut out);
                out.insert("xMin".into(), r.num(c, "xMin").into());
                out.insert("xMax".into(), r.num(c, "xMax").into());
                // Its controls show unless it takes nothing.
                out.insert("fixed".into(), takes_nothing(r, c).into());
                out
            }),
        ),
        // Its children's DoenetML, drawn as a text (ADR 0119).
        (
            "displayDoenetML",
            Contract {
                name: Some("text"),
                props: Some(|r, c| props([("value", r.text(c, "value").into())])),
                no_children: true,
                ..Contract::PLAIN
            },
        ),
    ];
    ALL
}

/// The id of an image in Doenet's media library that a source names: the
/// whole source, trimmed, is `doenet:` and an alphanumeric id, in any case,
/// as the current core's `imageId`. Any other source (a URL, a legacy
/// `doenet:cid=…`) names none.
pub(crate) fn doenet_image_id(source: &str) -> Option<String> {
    let s = source.trim();
    let (scheme, id) = s.split_at_checked(7)?;
    (scheme.eq_ignore_ascii_case("doenet:")
        && !id.is_empty()
        && id.chars().all(|ch| ch.is_ascii_alphanumeric()))
    .then(|| id.to_string())
}

/// What an image says of where it came from (#2920), its attributes as
/// written, as the current core sends them to its renderer: `authorName`,
/// `authorUrl`, `imageName` and `originalUrl` as text, null when not
/// written; `licenseCodes` the codes it names, lower-cased, those it can't
/// read left out, null when none is written; `licenseVersion` lower-cased,
/// `4.0` when not written or not a version; and `licenseNames` and
/// `licenseUrls`, side by side, as `Image.js` derives them: of the codes,
/// else of `licenseName` (with `licenseUrl`, or `""`), else empty.
fn image_attribution(doc: &Document, c: CompIdx, out: &mut Props) {
    for name in ["authorName", "authorUrl", "imageName", "originalUrl"] {
        let value = doc
            .attr_through(c, name)
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty());
        out.insert(name.into(), value.map_or(Value::Null, Value::from));
    }
    let codes = doc.attr_through(c, "licenseCodes");
    out.insert(
        "licenseCodes".into(),
        codes.as_deref().map_or(Value::Null, |t| {
            crate::components::containers::image::license_codes(t)
                .into_iter()
                .map(|l| Value::from(l.0))
                .collect::<Vec<_>>()
                .into()
        }),
    );
    let version = crate::components::containers::image::license_version(
        doc.attr_through(c, "licenseVersion").as_deref(),
    );
    let (names, urls) = crate::components::containers::image::licenses(
        codes.as_deref(),
        &version,
        doc.attr_through(c, "licenseName").as_deref(),
        doc.attr_through(c, "licenseUrl").as_deref(),
    );
    let (names, urls): (Vec<Value>, Vec<Value>) = (
        names.into_iter().map(Value::from).collect(),
        urls.into_iter().map(Value::from).collect(),
    );
    out.insert("licenseVersion".into(), version.into());
    out.insert("licenseNames".into(), names.into());
    out.insert("licenseUrls".into(), urls.into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cobweb_vertex_is_labeled_by_its_iterate() {
        assert_eq!(cobweb_vertex_label(0, "x"), "(x_0,0)");
        assert_eq!(cobweb_vertex_label(1, "x"), "(x_{0}, x_{1})");
        assert_eq!(cobweb_vertex_label(2, "u"), "(u_{1}, u_{1})");
    }

    #[test]
    fn a_math_tree_stands_for_a_number() {
        assert_eq!(ast_number(&json!(2.5)), 2.5);
        assert_eq!(ast_number(&json!({ "$": "-Inf" })), f64::NEG_INFINITY);
        assert_eq!(ast_number(&json!(" Infinity ")), f64::INFINITY);
        assert_eq!(ast_number(&json!("1e3")), 1000.0);
        assert!(ast_number(&json!("x")).is_nan());
        assert!(ast_number(&json!(["+", 1, 2])).is_nan());
    }
}
