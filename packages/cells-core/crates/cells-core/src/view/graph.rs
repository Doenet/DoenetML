//! Graphs and what is drawn in them (ADR 0120, step 5, PR 5): a graph's
//! bounds, a value's anchor, points, lines, shapes and curves. Most send
//! their in-graph props only in a graph (`Reader::in_graph`), and in text
//! their value as math, or nothing. The bridge's contracts for them
//! (`contracts.ts`), ported.

use crate::order::Gather;
use serde_json::{Map, Value, json};

use crate::document::{CellIdx, Child, CompIdx, Document};
use crate::program::SAMPLES;

use super::elements::{Contract, Props, props};
use super::inputs::{description_element, label, label_has_latex, label_value};
use super::kinds::{TRANSPARENT, is};
use super::read::{BLANK, Reader, flag, hidden_by_hide, is_tag, kept_child, prop_cell};
use super::refine::{Node, Seen, refined};
use super::rest::short_description;
use super::sampler::Sampler;
use super::values::js_number;

/// A literal on/off attribute, through what `c` references, `fallback`
/// when it is absent.
pub(crate) fn flag_or(doc: &Document, c: CompIdx, name: &str, fallback: bool) -> bool {
    match doc.attr_through(c, name) {
        None => fallback,
        Some(text) => !text.trim().eq_ignore_ascii_case("false"),
    }
}

/// A number as a `Math` prop: the serialized AST the renderers parse.
fn math_object(v: f64) -> Value {
    json!({ "math_object": js_number(v) })
}

/// Where a value is drawn in a graph: its anchor, where it sits against
/// it (`positionFromAnchor`), and whether a drag moves it. Only a type
/// with an anchor has these.
pub(crate) fn anchor_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    if prop_cell(r.doc, c, "anchorX").is_none() {
        return Props::new();
    }
    // One that is no position is centered (`positionFromAnchor.js`).
    const POSITIONS: [&str; 9] = [
        "center",
        "upperright",
        "upperleft",
        "lowerright",
        "lowerleft",
        "top",
        "bottom",
        "left",
        "right",
    ];
    let position = r
        .doc
        .attr_through(c, "positionFromAnchor")
        .map(|p| p.trim().to_lowercase())
        .filter(|p| POSITIONS.contains(&p.as_str()))
        .unwrap_or_else(|| "center".into());
    let draggable = flag_or(r.doc, c, "draggable", true);
    let mut out = props([
        (
            "numericalAnchor",
            json!([r.num(c, "anchorX"), r.num(c, "anchorY")]),
        ),
        ("positionFromAnchor", position.into()),
        ("draggable", draggable.into()),
    ]);
    // What holds it where it is, which its renderer reads as not movable
    // (INHERITANCE-1.1, ADR 0087): `fixed` and `fixLocation` when set.
    for name in ["fixed", "fixLocation"] {
        if holds(r, c, name) {
            out.insert(name.into(), true.into());
        }
    }
    out
}

/// LaTeX of a point's coordinates, rounded and written by its
/// number-display settings; a missing coordinate is the blank.
pub(crate) fn point_latex(r: &mut Reader<'_>, c: CompIdx) -> String {
    // A point of no coordinates (an extend of a math holding no pair) is
    // the blank, as the current core shows it (CORE-REQUESTS row 93).
    if let Some(n) = prop_cell(r.doc, c, "numDimensions")
        && r.cell(n).is_nan()
    {
        return BLANK.into();
    }
    // Its coordinates, as many as it has (#2989): a point's `coords`, else
    // its `x` and `y`.
    let cells = match r.doc.prop_cells(c, "coords") {
        Some(cells)
            if !cells.is_empty()
                && r.doc
                    .component_type(c)
                    .prop_index("numDimensions")
                    .is_some() =>
        {
            cells
        }
        _ => match (prop_cell(r.doc, c, "x"), prop_cell(r.doc, c, "y")) {
            (Some(x), Some(y)) => vec![x, y],
            _ => return BLANK.into(),
        },
    };
    // One written as a math that is no point is that math (#4070).
    let cells = match cells[..] {
        [x, y, ..] if crate::program::is_whole(r.cell(x), r.cell(y)) => vec![x],
        _ => cells,
    };
    let missing: Vec<bool> = cells.iter().map(|&cell| r.missing_cell(cell)).collect();
    // A missing entry of a list of points, every coordinate missing (one
    // that names nothing), is the blank, as a missing vector is
    // (LISTS-1.2, #4592). A point of blank coordinates elsewhere (a
    // circle's center) shows them.
    if missing.iter().all(|&m| m)
        && r.doc.parent(c).is_some_and(|l| {
            let ty = r.doc.component_type(l);
            // One of a spreadsheet's places too, as many as an index's row
            // has (#2970); not any whose count a value gives, whose points
            // may have blank coordinates (a cobweb's vertices).
            crate::components::values::list::is_settled_list(ty)
                || ty.plays(crate::components::Role::CappedPointValues)
                    && prop_cell(r.doc, l, "ofPlaces").is_some_and(|cell| r.cell(cell) == 1.0)
        })
    {
        return BLANK.into();
    }
    if missing.iter().any(|&m| m) {
        let entries: Vec<String> = cells
            .iter()
            .zip(&missing)
            .map(|(&cell, &m)| {
                if m {
                    BLANK.to_string()
                } else {
                    r.held_latex(cell)
                }
            })
            .collect();
        return match &entries[..] {
            [one] => one.clone(),
            _ => format!("\\left( {} \\right)", entries.join(", ")),
        };
    }
    let values: Vec<f64> = cells.iter().map(|&cell| r.shown_value(cell)).collect();
    // A coordinate that is no number shows its math (#3441).
    let engine = &r.doc.math.engine;
    r.display(c).coords_latex_with(&values, |v| {
        crate::program::symbolic_handle(v).map(|h| engine.expr(crate::sym::Handle::new(h)).clone())
    })
}

/// Where a point's label sits: its `labelPosition` prop, `upperright` for
/// a point with none.
fn point_label_position(r: &mut Reader<'_>, c: CompIdx) -> String {
    if prop_cell(r.doc, c, "labelPosition").is_none() || r.missing(c, "labelPosition") {
        return "upperright".into();
    }
    r.text(c, "labelPosition")
}

/// The style of `c` (`selectedStyle`, ADR 0084), every key, as the core
/// resolves it, with the cells its style number reads recorded.
pub(crate) fn style_of(r: &mut Reader<'_>, c: CompIdx) -> Map<String, Value> {
    let (style, reads) = r.doc.selected_style_map(c);
    for cell in reads {
        r.follow(cell);
    }
    style
}

/// The keys of a style that color text: what a value drawn in text reads
/// of its `selectedStyle` (the renderers' `textRendererStyle`).
const TEXT_STYLE_KEYS: [&str; 4] = [
    "textColor",
    "textColorDarkMode",
    "backgroundColor",
    "backgroundColorDarkMode",
];

/// Add `c`'s text colors to `out` as `selectedStyle` (those keys alone),
/// as a value drawn in text colors its text, when a `styleNumber` is
/// written on it, on what it refers to or around it. With none written its
/// style is the page's text, which it inherits, so none is sent: inside a
/// list the core resolves that default as style 1, the list's `marker`
/// counting as graphical (#4042, comment 7939327234).
pub(crate) fn insert_text_style(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    // A graphical object drawn as text (a function in a paragraph) is in
    // the text color of where it sits: its own style is its drawing's in a
    // graph (INHERITANCE-1.5).
    let c = match r.doc.parent(c) {
        Some(p) if r.doc.component_type(c).is_graphical() => p,
        _ => c,
    };
    if !r.doc.writes_style_number(c) {
        return;
    }
    let style = style_of(r, c);
    let colors: Map<String, Value> = TEXT_STYLE_KEYS
        .into_iter()
        .filter_map(|key| Some((key.to_string(), style.get(key)?.clone())))
        .gathered();
    out.insert("selectedStyle".into(), Value::Object(colors));
}

/// The text colors of `c`'s label, as a renderer colors the label's text:
/// its `<label>`'s style; where it shows the label of what it extends or
/// copies, the one that label writes, else its own (INHERITANCE-1.9).
fn label_text_style(r: &mut Reader<'_>, c: CompIdx) -> Map<String, Value> {
    // The label it uses (REFERENCES-1.7): of several, the one not superseded.
    let styled = kept_child(r.doc, c, "label")
        .or_else(|| {
            let (label, reads) = shown_label(r.doc, c)?;
            for cell in reads {
                r.follow(cell);
            }
            Some(label)
        })
        .unwrap_or(c);
    let style = style_of(r, styled);
    ["textColor", "textColorDarkMode"]
        .into_iter()
        .filter_map(|key| Some((key.to_string(), style.get(key)?.clone())))
        .gathered()
}

/// The `<label>` that `c`, which holds none, shows of what it extends or
/// copies, where that label is given a style of its own; and the cells read.
fn shown_label(doc: &Document, c: CompIdx) -> Option<(CompIdx, Vec<CellIdx>)> {
    let mut reads = Vec::new();
    let mut at = c;
    for _ in 0..64 {
        if doc
            .setting_written(at, "labelIsName")
            .is_some_and(|v| !v.trim().eq_ignore_ascii_case("false"))
        {
            return None;
        }
        at = doc.style_source(at, &mut reads)?;
        if let Some(label) = kept_child(doc, at, "label") {
            return doc
                .is_given_style(label, &mut reads)
                .then_some((label, reads));
        }
    }
    None
}

/// Whether the hold flag `name` (`fixed`, `fixLocation`) holds `c`,
/// recorded. A copy's flag is its own, planned from its referent's where
/// it writes none (`compile/stages/plan/fix.rs`).
fn holds(r: &mut Reader<'_>, c: CompIdx, name: &str) -> bool {
    prop_cell(r.doc, c, name)
        .and_then(|cell| r.kept(cell))
        .is_some_and(|v| v != 0.0 && !v.is_nan())
}

/// Whether the renderer leaves out the mark at the graph's edge that
/// points to `c` while it is off the graph: its `hideOffGraphIndicator`,
/// as written, else its graph's `hideOffGraphIndicators`.
fn off_graph_indicator(doc: &Document, c: CompIdx, out: &mut Props) {
    let hides = if doc.attr_through(c, "hideOffGraphIndicator").is_some() {
        flag_or(doc, c, "hideOffGraphIndicator", false)
    } else {
        std::iter::successors(doc.parent(c), |&p| doc.parent(p))
            .find(|&p| is_tag(doc, p, "graph"))
            .is_some_and(|g| flag_or(doc, g, "hideOffGraphIndicators", false))
    };
    if hides {
        out.insert("hideOffGraphIndicator".into(), true.into());
    }
}

/// Whether a reader may drag `c` (ADR 0070), which a line's, a ray's and
/// a circle's renderers read, where its type has the flag. A curve's is
/// not sent: it is drawn as a polyline through its samples, which a
/// reader does not drag (`curve_name`).
fn draggable_prop(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    if prop_cell(r.doc, c, "draggable").is_some() {
        out.insert("draggable".into(), r.bool(c, "draggable").into());
    }
}

/// What keeps a reader from dragging `c` (INHERITANCE-1.1, 1.2, 1.3, ADR
/// 0087): `fixed` and `fixLocation` when they hold it, and `movable`,
/// whether a drag may move it at all, as the core decides it.
fn hold_props(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    for name in ["fixed", "fixLocation"] {
        if holds(r, c, name) {
            out.insert(name.into(), true.into());
        }
    }
    if prop_cell(r.doc, c, "draggable").is_some() {
        r.num(c, "draggable");
    }
    let held = out.contains_key("fixed") || out.contains_key("fixLocation");
    out.insert(
        "movable".into(),
        (!held && r.doc.movable(c) && source_movable(r, c)).into(),
    );
}

/// Whether what a list's entry `c` came from, if it is one, may be moved,
/// as the entry then may not (INHERITANCE-1.1, #5800): a copy's row's
/// flags are not its source's.
fn source_movable(r: &mut Reader<'_>, c: CompIdx) -> bool {
    let mut at = c;
    for _ in 0..16 {
        let Some(of) = r.doc.entry_stands_for(at) else {
            return true;
        };
        if ["fixed", "fixLocation"]
            .iter()
            .any(|name| holds(r, of, name))
            || !r.doc.movable(of)
        {
            return false;
        }
        at = of;
    }
    true
}

pub(crate) fn point_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let x = r.num(c, "x");
    let y = r.num(c, "y");
    // A missing coordinate is NaN in a graph, which the renderer does not
    // draw, and the blank in text (VALUES-1.2, ADR 0046).
    if !r.in_graph {
        return props([("coordsLatex", point_latex(r, c).into())]);
    }
    let doc = r.doc;
    let mut out = props([("x", math_object(x)), ("y", math_object(y))]);
    // Written, or given by a reference: what a tick may change (#3010), or
    // what isn't the renderer's own.
    let may_change =
        prop_cell(doc, c, "labelPosition").is_some_and(|cell| cell.index() >= doc.n_const);
    let position = point_label_position(r, c);
    if doc.attr_through(c, "labelPosition").is_some() || may_change || position != "upperright" {
        out.insert("labelPosition".into(), position.into());
    }
    // Sent when a drag may not move it (ADR 0070).
    if prop_cell(doc, c, "draggable").is_some() && r.num(c, "draggable") == 0.0 {
        out.insert("draggable".into(), false.into());
    }
    // Drawn open, as an endpoint a list of points holds is (#5308): sent
    // only then, so a style's unfilled marker still draws any other.
    if prop_cell(doc, c, "open").is_some() && r.num(c, "open") == 1.0 {
        out.insert("open".into(), true.into());
    }
    let mut held = Props::new();
    hold_props(r, c, &mut held);
    if held.get("movable") == Some(&Value::Bool(false)) {
        out.insert("movable".into(), false.into());
    }
    let style = style_of(r, c);
    out.insert("selectedStyle".into(), Value::Object(style));
    if flag(doc, c, "applyStyleToLabel") {
        out.insert("applyStyleToLabel".into(), true.into());
    }
    // An opaque background behind its label (CORE-REQUESTS row 22).
    if flag(doc, c, "maskLabel") {
        out.insert("maskLabel".into(), true.into());
    }
    // Whether its coordinates show while it is dragged, true unless
    // written false.
    if !flag_or(doc, c, "showCoordsWhenDragging", true) {
        out.insert("showCoordsWhenDragging".into(), false.into());
    }
    off_graph_indicator(doc, c, &mut out);
    let text = label(r, c);
    if !text.is_empty() {
        let text_style = label_text_style(r, c);
        out.insert("labelHasLatex".into(), label_has_latex(&text).into());
        out.insert("labelForGraph".into(), text.into());
        out.insert("labelTextStyle".into(), Value::Object(text_style));
    }
    out
}

/// A legend's labels: its own, and those of what stands as its children
/// (a repeat's), in order.
fn labels_under(doc: &Document, c: CompIdx, out: &mut Vec<CompIdx>) {
    for child in doc.children(c) {
        let Child::Component(k) = child else {
            continue;
        };
        let ty = doc.component_type(k);
        if ty.tag() == "label" {
            out.push(k);
        } else if is(ty, TRANSPARENT) {
            labels_under(doc, k, out);
        }
    }
}

/// The components of tag `tag` under `c`, through components that stand
/// as their children.
fn under(doc: &Document, c: CompIdx, tag: &str, out: &mut Vec<CompIdx>) {
    for child in doc.children(c) {
        let Child::Component(k) = child else {
            continue;
        };
        let ty = doc.component_type(k);
        if ty.tag() == tag {
            out.push(k);
        } else if is(ty, TRANSPARENT) {
            under(doc, k, tag, out);
        }
    }
}

/// A graph's annotations for screen readers, which the renderer walks
/// (ADR 0119, CORE-REQUESTS rows 188 and 238): the annotations of its last
/// `<annotations>`, in order, each with its texts, its two settings,
/// whether it writes a `ref` it can use, the element its `ref`
/// names (none when it names nothing, or nothing
/// shown), and its own annotations. None for a
/// graph with no `<annotations>`; an empty list for one with an empty one.
fn annotations(r: &mut Reader<'_>, graph: CompIdx) -> Option<Value> {
    let mut holders = Vec::new();
    under(r.doc, graph, "annotations", &mut holders);
    let last = *holders.last()?;
    Some(Value::Array(annotation_nodes(r, graph, last)))
}

/// Whether PreFigure draws an object for component `c` in graph `graph`,
/// while it is shown, or it is that graph.
fn an_annotation_may_name(doc: &Document, graph: CompIdx, c: CompIdx) -> bool {
    use crate::components::containers::graph::{prefigure_draws, stands_as_its_children};
    c == graph
        || prefigure_draws(doc.component_type(c))
            && std::iter::successors(doc.parent(c), |&p| doc.parent(p))
                .find(|&p| p == graph || !stands_as_its_children(doc.component_type(p)))
                == Some(graph)
}

/// The annotations under `c`, in graph `graph`, each as [`annotations`] sends
/// it.
fn annotation_nodes(r: &mut Reader<'_>, graph: CompIdx, c: CompIdx) -> Vec<Value> {
    let mut found = Vec::new();
    under(r.doc, c, "annotation", &mut found);
    found
        .into_iter()
        .map(|k| {
            let targets: Vec<CompIdx> = r
                .doc
                .components
                .linked(k, crate::components::containers::annotation::REF)
                .collect();
            // One that names what it can't is read as one with no `ref`
            // (annotations.ref).
            let usable = match targets[..] {
                [] => r.doc.writes_ref(k),
                [t] => an_annotation_may_name(r.doc, graph, t),
                _ => false,
            };
            let resolutions: Vec<Value> = targets
                .iter()
                .filter(|_| usable)
                .filter_map(|&t| r.id_of(t))
                .map(|id| json!({ "componentIdx": id, "unresolvedPath": null }))
                .collect();
            json!({
                "text": r.text(k, "text"),
                "speech": r.text(k, "speech"),
                "sonify": r.bool(k, "sonify"),
                "circular": r.bool(k, "circular"),
                "hasRefAttribute": usable,
                "refResolutions": resolutions,
                "children": annotation_nodes(r, graph, k),
            })
        })
        .collect()
}

/// The points under `c`, through components that stand as their children
/// (a shape's vertices over a repeat's points, ADR 0075).
fn points_under(doc: &Document, c: CompIdx, out: &mut Vec<CompIdx>) {
    for child in doc.children(c) {
        let Child::Component(k) = child else {
            continue;
        };
        let ty = doc.component_type(k);
        if ty.tag() == "point" {
            out.push(k);
        } else if is(ty, TRANSPARENT) {
            points_under(doc, k, out);
        }
    }
}

/// The cells of a shape's vertices: its list's (ADR 0016), or, for one
/// over a repeat's points (ADR 0075), the points of its iterations.
pub(crate) fn vertex_cells(doc: &Document, c: CompIdx) -> Vec<(CellIdx, CellIdx)> {
    let cells = super::read::list_cells(doc, c);
    if !cells.is_empty() {
        return cells.chunks_exact(2).map(|p| (p[0], p[1])).collect();
    }
    let mut points = Vec::new();
    points_under(doc, c, &mut points);
    points
        .into_iter()
        .filter_map(|p| Some((prop_cell(doc, p, "x")?, prop_cell(doc, p, "y")?)))
        .collect()
}

/// Which of a shape's `n` vertices a reader may drag, from 0, as the
/// current core's `vertexIndicesDraggable`: every one, or none where its
/// vertices can't be dragged; of a rigid or similar shape, whose vertices
/// turn or scale it, those `rotationHandleVertices` lists (the first where
/// it isn't written), or every one where it lists none. A shape that turns
/// about a vertex has no handle there.
fn draggable_vertices(r: &mut Reader<'_>, c: CompIdx, n: usize) -> Vec<usize> {
    if !r.bool(c, "verticesDraggable") {
        return Vec::new();
    }
    let doc = r.doc;
    let coupled = is_tag(doc, c, "regularPolygon")
        || flag_or(doc, c, "rigid", false)
        || flag_or(doc, c, "preserveSimilarity", false);
    if !coupled {
        return (0..n).collect();
    }
    let about_vertex = (doc.attr_through(c, "rotateAround")).is_some_and(|t| t.trim() == "vertex");
    let pivot = about_vertex.then(|| {
        (doc.attr_through(c, "rotationVertex"))
            .and_then(|t| t.trim().parse::<usize>().ok())
            .map_or(0, |k| k.max(1) - 1)
    });
    let listed = (doc.attr_through(c, "rotationHandleVertices")).unwrap_or_else(|| "1".into());
    let handles: Vec<usize> = listed
        .split(|ch: char| ch == ',' || ch.is_whitespace())
        .filter_map(|t| t.parse::<f64>().ok())
        .filter(|k| k.fract() == 0.0 && (1.0..=n as f64).contains(k))
        .map(|k| k as usize - 1)
        .filter(|&k| Some(k) != pivot)
        .collect();
    match handles.is_empty() {
        true => (0..n).filter(|&k| Some(k) != pivot).collect(),
        false => handles,
    }
}

/// A polygon's, a polyline's, a triangle's, a rectangle's and a regular
/// polygon's props, drawn only in a graph.
fn polygon_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    if !r.in_graph {
        return Props::new();
    }
    let vertices: Vec<Value> = vertex_cells(r.doc, c)
        .into_iter()
        .map(|(x, y)| json!([r.cell(x), r.cell(y)]))
        .collect();
    let handles = draggable_vertices(r, c, vertices.len());
    let mut out = props([
        ("numericalVertices", vertices.into()),
        ("draggable", r.bool(c, "draggable").into()),
        ("verticesDraggable", r.bool(c, "verticesDraggable").into()),
        ("vertexIndicesDraggable", handles.into()),
    ]);
    if flag_or(r.doc, c, "filled", false) {
        out.insert("filled".into(), true.into());
    }
    out
}

/// A line's two points.
fn line_points(r: &mut Reader<'_>, c: CompIdx) -> [[f64; 2]; 2] {
    [
        [r.num(c, "x1"), r.num(c, "y1")],
        [r.num(c, "x2"), r.num(c, "y2")],
    ]
}

/// A line, a best-fit line or an equilibrium line: in a graph its two
/// points; in text its equation.
fn line_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    if r.in_graph {
        let [p1, p2] = line_points(r, c);
        let mut out = props([("numericalPoints", json!([p1, p2]))]);
        draggable_prop(r, c, &mut out);
        // Its own type, since a best-fit line is named `line`: the
        // PreFigure conversion names what it draws by it (#2925). View
        // only.
        out.insert("componentType".into(), r.doc.component_type(c).tag().into());
        return out;
    }
    // Its equation, as written where it is (`x + 5y/2 = 3`): a value of its
    // own (`Flags::value_in_text`).
    let equation = prop_cell(r.doc, c, "equation");
    let latex = match equation {
        Some(cell) if !r.cell(cell).is_nan() => {
            let display = r.display(c);
            r.doc.display_latex(cell, &display)
        }
        _ => BLANK.into(),
    };
    props([("latex", latex.into()), ("renderMode", "inline".into())])
}

/// `n` consecutive cells from the prop `name` of `c` on (a curve's
/// samples), recorded.
pub(crate) fn run(r: &mut Reader<'_>, c: CompIdx, name: &str, n: usize) -> Vec<f64> {
    let Some(first) = prop_cell(r.doc, c, name) else {
        return Vec::new();
    };
    (0..n)
        .map(|i| r.cell(CellIdx::new((first.index() + i) as u32)))
        .collect()
}

/// What the graph that `c` is in shows of the plane.
fn seen(r: &mut Reader<'_>, c: CompIdx) -> Seen {
    let doc = r.doc;
    let graph = std::iter::successors(doc.parent(c), |&p| doc.parent(p))
        .find(|&p| doc.component_type(p).tag() == "graph");
    match graph {
        Some(g) => [["xmin", "xmax"], ["ymin", "ymax"]].map(|ends| ends.map(|end| r.num(g, end))),
        None => [[-10.0, 10.0]; 2],
    }
}

/// The points of a curve from its sample at `from` toward `to`, where it
/// runs off to infinity: each half as far from there, up to the first past
/// what its graph shows, `low` to `high`.
fn runs_off(sampler: &mut Sampler<'_>, from: f64, to: f64, [low, high]: [f64; 2]) -> Vec<[f64; 2]> {
    let places: Vec<f64> = (1..50).map(|k| to - (to - from) * 0.5f64.powi(k)).collect();
    let ys = sampler.at(&places);
    let margin = high - low;
    let past = |y: f64| !(low - margin..=high + margin).contains(&y);
    let shown = ys.iter().position(|&y| past(y)).map_or(ys.len(), |k| k + 1);
    let points = places.into_iter().zip(ys).take(shown);
    points
        .map(|(x, y)| [x, y])
        .filter(|p| p[1].is_finite())
        .collect()
}

/// The points of a curve whose `x` and `y` are each sampled: its samples,
/// and more where it bends between two.
fn plane_vertices(r: &mut Reader<'_>, c: CompIdx) -> Vec<Value> {
    let ys = run(r, c, "samples", SAMPLES);
    let points = run(r, c, "samplesX", SAMPLES).into_iter().zip(ys);
    let points: Vec<[f64; 2]> = points.map(|(x, y)| [x, y]).collect();
    let doc = r.doc;
    let sampler = |name: &str| prop_cell(doc, c, name).and_then(|cell| Sampler::of(doc, cell));
    if let (Some(mut x), Some(mut y)) = (sampler("samplesX"), sampler("samples")) {
        let seen = seen(r, c);
        let nodes = x
            .places()
            .into_iter()
            .zip(&points)
            .map(|(t, &at)| Node { t, at, done: false });
        let more = refined(nodes.collect(), seen, |at| {
            let ys = y.at(at);
            x.at(at).into_iter().zip(ys).map(|(x, y)| [x, y]).collect()
        });
        if let Some(more) = more {
            for &cell in x.inputs.iter().chain(y.inputs) {
                r.follow(cell);
            }
            return more.iter().map(|n| json!(n.at)).collect();
        }
    }
    points.iter().map(|p| json!(p)).collect()
}

/// A function's or a derivative's curve: in a graph, a polyline through
/// its samples; none when it has no curve. In text a function or a
/// derivative is drawn as its formula (function.text, CORE-REQUESTS rows
/// 123, 143); the other curves have no view there yet.
pub(crate) fn curve_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    if !r.in_graph {
        if matches!(
            r.doc.component_type(c).tag(),
            "function" | "piecewiseFunction" | "derivative"
        ) {
            return props([
                ("latex", r.value_latex(c).into()),
                ("renderMode", "inline".into()),
            ]);
        }
        return Props::new();
    }
    if !r.bool(c, "curve") {
        // A function of one variable returning a pair: the parametric
        // curve of its entries (#5257).
        if prop_cell(r.doc, c, "parametric").is_some() && r.bool(c, "parametric") {
            let vertices = plane_vertices(r, c);
            let mut out = props([
                ("numericalVertices", vertices.into()),
                ("curveType", "parameterization".into()),
            ]);
            out.insert("componentType".into(), r.doc.component_type(c).tag().into());
            return out;
        }
        return props([("numericalVertices", json!([]))]);
    }
    let n = SAMPLES;
    let (xmin, xmax) = (r.num(c, "xmin"), r.num(c, "xmax"));
    let ys = run(r, c, "samples", n);
    let seen = seen(r, c);
    let height = seen[1][1] - seen[1][0];
    let poles = pole_breaks(&ys, height);
    let doc = r.doc;
    let mut sampler = prop_cell(doc, c, "samples").and_then(|samples| Sampler::of(doc, samples));
    let xs: Vec<f64> = (0..n)
        .map(|i| crate::program::sample_at(xmin, xmax, i))
        .collect();
    // Where it jumps, or a piece of it ends (function.jumps, #5921).
    let jumps = match &mut sampler {
        Some(sampler) => super::jumps::of_curve(sampler, &xs, &ys, height),
        None => Vec::new(),
    };
    // Between a sample and one that is no number it is broken already.
    let drawn = |k: usize| ys.get(k).is_some_and(|y| y.is_finite());
    let node = |at: [f64; 2]| Node {
        t: at[0],
        at,
        done: false,
    };
    let mut nodes: Vec<Node> = Vec::with_capacity(n + poles.len());
    for i in 0..ys.len() {
        nodes.push(node([xs[i], ys[i]]));
        let jump = jumps.iter().find(|b| b.after == i);
        let [end, start] = jump.map_or([None, None], |b| b.ends);
        let [before, after] = jump.map_or([None, None], |b| b.runs);
        let mut runs = |run: Option<f64>, k: usize| match (run, &mut sampler) {
            (Some(to), Some(sampler)) => runs_off(sampler, xs[k], to, seen[1]),
            _ => Vec::new(),
        };
        nodes.extend(runs(before, i).into_iter().map(node));
        nodes.extend(end.map(node));
        if (jump.is_some() || poles.contains(&i)) && drawn(i) && drawn(i + 1) {
            nodes.push(node([f64::NAN, f64::NAN]));
        }
        nodes.extend(start.map(node));
        nodes.extend(runs(after, i + 1).into_iter().rev().map(node));
    }
    // Where it bends between two samples, more of it.
    let more = sampler.as_mut().and_then(|sampler| {
        refined(nodes.clone(), seen, |at| {
            let ys = sampler.at(at);
            at.iter().copied().zip(ys).map(|(x, y)| [x, y]).collect()
        })
    });
    // The cells they are found from are followed, since a jump may move
    // between two samples and change neither.
    if let Some(sampler) = sampler.filter(|_| more.is_some() || !jumps.is_empty()) {
        for &cell in sampler.inputs {
            r.follow(cell);
        }
    }
    let nodes = more.unwrap_or(nodes);
    let vertices: Vec<Value> = nodes.iter().map(|n| json!(n.at)).collect();
    let mut out = props([("numericalVertices", vertices.into())]);
    function_definition_props(r, c, &mut out);
    out
}

/// What the PreFigure conversion draws a `<curve>` by (#2925), view only,
/// as the current core's curve gives it: its type (`function`,
/// `parameterization`, `bezier`), its parameter's range, whether a
/// function's graph is flipped, and its one or two formulas as
/// `fDefinitions` (none for a spline).
fn curve_definition_props(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    // Its type, a word the core holds as written.
    let ty = r.text(c, "curveType");
    let curve_type =
        matches!(ty.as_str(), "function" | "parameterization" | "bezier").then_some(ty.as_str());
    out.insert("componentType".into(), r.doc.component_type(c).tag().into());
    out.insert(
        "curveType".into(),
        curve_type.map_or(Value::Null, Value::from),
    );
    // JSON has no infinity: a bound with none is sent as text.
    let bound = |v: f64| -> Value {
        if v.is_finite() {
            v.into()
        } else if v.is_nan() {
            Value::Null
        } else if v > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        }
    };
    out.insert("parMin".into(), bound(r.num(c, "parMin")));
    out.insert("parMax".into(), bound(r.num(c, "parMax")));
    out.insert("flipFunction".into(), r.bool(c, "flipFunction").into());
    let definitions: Vec<Value> = match curve_type {
        Some("function") => [""].as_slice(),
        Some("parameterization") => ["", "2"].as_slice(),
        _ => [].as_slice(),
    }
    .iter()
    .filter_map(|suffix| curve_formula(r, c, suffix))
    .collect();
    out.insert("fDefinitions".into(), definitions.into());
}

/// One of a curve's formulas (`functionExpr`, its variable and domain, with
/// `suffix` on each name), as the current core's `fDefinition` of a formula.
fn curve_formula(r: &mut Reader<'_>, c: CompIdx, suffix: &str) -> Option<Value> {
    let mut tree = |name: &str| -> Option<Value> {
        let cell = prop_cell(r.doc, c, &format!("{name}{suffix}"))?;
        r.kept(cell).filter(|v| !v.is_nan())?;
        serde_json::from_str(&r.doc.math_ast(cell)).ok()
    };
    let spline = ["splineKnots", "splineCoefficients"].map(&mut tree);
    let formula = tree("functionExpr");
    let variable = tree("variable").unwrap_or_else(|| "x".into());
    let domain = interval_domain(r, c, suffix);
    if let [Some(knots), Some(coefficients)] = spline {
        return Some(interpolated_definition(&knots, &coefficients, domain));
    }
    // A piecewise function with a piece through points has no formula, a
    // blank in its place: its pieces, as the function alone sends (#5668).
    let formula = formula?;
    if suffix.is_empty()
        && formula == BLANK
        && let Some(definition) = piecewise_function_definition(r, c)
    {
        return Some(definition);
    }
    Some(json!({
        "functionType": "formula",
        "formula": formula,
        "variables": [variable],
        "numInputs": 1,
        "numOutputs": 1,
        "domain": domain,
    }))
}

/// A function of one variable's domain (`domainMin` and the rest, with
/// `suffix` on each name) as the current core's `fDefinitions` hold it;
/// null for the whole line.
pub(super) fn interval_domain(r: &mut Reader<'_>, c: CompIdx, suffix: &str) -> Value {
    let mut end_of = |name: &str| {
        r.kept_prop(c, &format!("{name}{suffix}"))
            .unwrap_or(f64::NAN)
    };
    let (lo, hi) = (end_of("domainMin"), end_of("domainMax"));
    if !lo.is_finite() && !hi.is_finite() {
        return Value::Null;
    }
    // An infinite end as the math tree writes it (`{"$": "Inf"}`), which
    // the converter's math reads as ±∞; `null` it can't read.
    let end = |v: f64| -> Value {
        if v.is_infinite() {
            json!({ "$": if v > 0.0 { "Inf" } else { "-Inf" } })
        } else {
            json!(v)
        }
    };
    json!([[
        "interval",
        ["tuple", end(lo), end(hi)],
        [
            "tuple",
            r.bool(c, &format!("domainMinClosed{suffix}")),
            r.bool(c, &format!("domainMaxClosed{suffix}"))
        ]
    ]])
}

/// An interpolated function as the current core's `fDefinition` of one
/// (CORE-REQUESTS row 191): its spline's `knots` and each segment's
/// `coefficients` in `x - x_i`, a tuple and a tuple of tuples, as arrays.
fn interpolated_definition(knots: &Value, coefficients: &Value, domain: Value) -> Value {
    let entries = |v: &Value| -> Vec<Value> {
        v.as_array()
            .map_or_else(Vec::new, |a| a.iter().skip(1).cloned().collect())
    };
    let coeffs: Vec<Value> = entries(coefficients)
        .iter()
        .map(|c| entries(c).into())
        .collect();
    json!({
        "functionType": "interpolated",
        "xs": entries(knots),
        "coeffs": coeffs,
        "domain": domain,
    })
}

/// What the PreFigure conversion draws a function by (#2925), view only:
/// its type, since in a graph it is named `polyline`, and its formula as
/// the current core's `fDefinitions` (`formula_definitions`), with its
/// domain.
fn function_definition_props(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    out.insert("componentType".into(), r.doc.component_type(c).tag().into());
    if let Some(definition) = spline_definition(r, c) {
        out.insert("fDefinitions".into(), json!([definition]));
    } else if r.doc.component_type(c).def().flags.evaluated_numerically
        && let Some(definition) = piecewise_function_definition(r, c)
    {
        out.insert("fDefinitions".into(), json!([definition]));
    } else if prop_cell(r.doc, c, "expr").is_some() {
        out.insert(
            "fDefinitions".into(),
            super::rest::formula_definitions(r, c, Some((1.0, 1.0))),
        );
    }
}

/// The function of a field that is no formula, by what evaluates it: its
/// spline, or its pieces. None where it has neither.
///
/// Its renderer compares a number with the ends of a piece as they are, where
/// JSON has no infinity: an infinite end is sent as the largest number, which
/// no point of a lattice is past.
pub(super) fn evaluated_definition(r: &mut Reader<'_>, c: CompIdx) -> Option<Value> {
    fn finite_ends(definition: &mut Value) {
        if let Some(domains) =
            (definition.get_mut("numericalDomainsOfChildren")).and_then(Value::as_array_mut)
        {
            for end in domains
                .iter_mut()
                .filter_map(|domain| domain[0].as_array_mut())
                .flatten()
            {
                match end.get("$").and_then(Value::as_str) {
                    Some("Inf") => *end = f64::MAX.into(),
                    Some("-Inf") => *end = f64::MIN.into(),
                    _ => {}
                }
            }
        }
        if let Some(children) =
            (definition.get_mut("fDefinitionsOfChildren")).and_then(Value::as_array_mut)
        {
            children.iter_mut().for_each(finite_ends);
        }
    }
    spline_definition(r, c).or_else(|| {
        let mut definition = piecewise_function_definition(r, c)?;
        finite_ends(&mut definition);
        Some(definition)
    })
}

/// An interpolated function by its spline; None for one that has none.
fn spline_definition(r: &mut Reader<'_>, c: CompIdx) -> Option<Value> {
    let spline = ["splineKnots", "splineCoefficients"].map(|name| {
        let cell = prop_cell(r.doc, c, name)?;
        r.kept(cell).filter(|v| !v.is_nan())?;
        serde_json::from_str(&r.doc.math_ast(cell)).ok()
    });
    let [Some(knots), Some(coefficients)] = spline else {
        return None;
    };
    let domain = interval_domain(r, c, "");
    Some(interpolated_definition(&knots, &coefficients, domain))
}

/// A `<piecewiseFunction>` as the current core's `fDefinition` of one: its
/// pieces, an interpolated one's cubics among them, each on its domain cut
/// to the function's own.
fn piecewise_function_definition(r: &mut Reader<'_>, c: CompIdx) -> Option<Value> {
    let mut tree = |name: &str| -> Option<Value> {
        let cell = prop_cell(r.doc, c, name)?;
        r.kept(cell).filter(|v| !v.is_nan())?;
        serde_json::from_str(&r.doc.math_ast(cell)).ok()
    };
    let (pieces, variable) = (tree("evalExpr")?, tree("variable")?);
    let own = Interval {
        ends: ["domainMin", "domainMax"].map(|name| r.num(c, name)),
        closed: ["domainMinClosed", "domainMaxClosed"].map(|name| r.bool(c, name)),
    };
    piecewise_definition(&pieces, &variable, Some(own))
}

/// An interval of the line, an infinite end open.
#[derive(Clone, Copy)]
struct Interval {
    ends: [f64; 2],
    closed: [bool; 2],
}

/// Interval `on` cut to `within`: the nearer end of the two, held where
/// both hold it.
fn cut(mut on: Interval, within: Option<Interval>) -> Interval {
    if let Some(within) = within {
        for (k, nearer) in [(0, f64::gt as fn(&f64, &f64) -> bool), (1, f64::lt)] {
            if nearer(&within.ends[k], &on.ends[k]) {
                (on.ends[k], on.closed[k]) = (within.ends[k], within.closed[k]);
            } else if within.ends[k] == on.ends[k] {
                on.closed[k] &= within.closed[k];
            }
        }
    }
    on
}

/// The pieces of a function evaluated by them (a list, a tuple per piece:
/// its formula in `variable`, or its own pieces; its domain's ends; and
/// whether it holds each) as the current core's `fDefinition` of a
/// piecewise function. Each domain is cut to `within`, for which the
/// definition says no domain of its own. A piece whose domain has an end
/// that is no number, or none of `within`, is left out, as an evaluation
/// leaves it out.
fn piecewise_definition(
    pieces: &Value,
    variable: &Value,
    within: Option<Interval>,
) -> Option<Value> {
    let entries = |v: &Value, head: &str| -> Option<Vec<Value>> {
        let items = v.as_array()?;
        (items.first()?.as_str()? == head).then(|| items[1..].to_vec())
    };
    let number = |v: &Value| match v.get("$").and_then(Value::as_str) {
        Some("Inf") => f64::INFINITY,
        Some("-Inf") => f64::NEG_INFINITY,
        _ => v.as_f64().unwrap_or(f64::NAN),
    };
    let end = |v: f64| match v {
        f64::INFINITY => json!({ "$": "Inf" }),
        f64::NEG_INFINITY => json!({ "$": "-Inf" }),
        v => json!(v),
    };
    let (mut definitions, mut domains) = (Vec::new(), Vec::new());
    for piece in entries(pieces, "list")? {
        let parts = entries(&piece, "tuple")?;
        // After its domain, maybe the `xScale` its extrema are sought to.
        let [formula, lo, hi, lo_closed, hi_closed, ..] = &parts[..] else {
            return None;
        };
        let on = cut(
            Interval {
                ends: [number(lo), number(hi)],
                closed: [number(lo_closed) == 1.0, number(hi_closed) == 1.0],
            },
            within,
        );
        let [lo, hi] = on.ends;
        // An end that is NaN compares as neither.
        if !(lo < hi || lo == hi && on.closed == [true, true]) {
            continue;
        }
        definitions.push(match entries(formula, "list") {
            Some(_) => piecewise_definition(formula, variable, None)?,
            None => json!({
                "functionType": "formula",
                "formula": formula,
                "variables": [variable],
                "numInputs": 1,
                "numOutputs": 1,
            }),
        });
        domains.push(json!([[end(lo), end(hi)], on.closed]));
    }
    // One piece that is itself piecewise (what a reference to a piecewise
    // function makes of it, one piece over its own domain) is its pieces,
    // each cut to that piece's domain, as the current core sends a copy's.
    if let [one] = &entries(pieces, "list")?[..]
        && let Some(parts) = entries(one, "tuple")
        && let [formula, lo, hi, lo_closed, hi_closed] = &parts[..]
        && entries(formula, "list").is_some()
        && definitions.len() == 1
    {
        let own = cut(
            Interval {
                ends: [number(lo), number(hi)],
                closed: [number(lo_closed) == 1.0, number(hi_closed) == 1.0],
            },
            within,
        );
        return piecewise_definition(formula, variable, Some(own));
    }
    Some(json!({
        "functionType": "piecewise",
        "fDefinitionsOfChildren": definitions,
        "numericalDomainsOfChildren": domains,
    }))
}

/// Where a curve's samples `ys` jump across a pole (CORE-REQUESTS row
/// 29): after sample `i` when the step to the next is taller than the
/// graph (`height`) and goes against the steps on both sides, as `1/x`
/// does at 0. The curve is broken there, as JSXGraph's adaptive plot
/// breaks it, not drawn as a line across the graph. A steep curve that
/// keeps its direction is never broken.
fn pole_breaks(ys: &[f64], height: f64) -> Vec<usize> {
    if !(height.is_finite() && height > 0.0) {
        return Vec::new();
    }
    let d: Vec<f64> = ys.windows(2).map(|w| w[1] - w[0]).collect();
    let against = |a: f64, b: f64| !b.is_finite() || a.signum() != b.signum();
    (0..d.len())
        .filter(|&i| {
            d[i].is_finite()
                && d[i].abs() > height
                && (i == 0 || against(d[i], d[i - 1]))
                && (i + 1 == d.len() || against(d[i], d[i + 1]))
        })
        .collect()
}

/// Pairs of a list of cells (`x1, y1, x2, y2, ...`) as points.
fn pairs(r: &mut Reader<'_>, cells: &[CellIdx]) -> Vec<Value> {
    cells
        .chunks_exact(2)
        .map(|p| json!([r.cell(p[0]), r.cell(p[1])]))
        .collect()
}

/// A `<curve>` (ADR 0049): a polyline through its samples; a parametric
/// curve or a spline with its through points and Bézier controls.
fn plane_curve_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    if !r.in_graph {
        return Props::new();
    }
    if !r.bool(c, "parametric") {
        let mut out = curve_props(r, c);
        curve_definition_props(r, c, &mut out);
        return out;
    }
    let vertices = plane_vertices(r, c);
    let doc = r.doc;
    let seq = |name: &str| doc.prop_cells(c, name).unwrap_or_default();
    // Those it has now, of as many as it has room for, where a value counts
    // them: a handle is made for each sent, and the last is the curve's end.
    let count = (doc.component_type(c).def().list.as_ref())
        .and_then(|list| prop_cell(doc, c, list.live?))
        .map(|n| r.cell(n));
    let first = |mut cells: Vec<CellIdx>, each: usize| {
        if let Some(n) = count.filter(|n| !n.is_nan()) {
            cells.truncate(each * n as usize);
        }
        cells
    };
    let through = first(seq("throughPoints"), 2);
    let previous = pairs(r, &first(seq("previousControlPoints"), 2));
    let next = pairs(r, &first(seq("nextControlPoints"), 2));
    let controls: Vec<Value> = previous
        .into_iter()
        .enumerate()
        .map(|(k, p)| json!([p, next.get(k).cloned().unwrap_or(Value::Null)]))
        .collect();
    let directions: Vec<Value> = first(seq("vectorControlDirections"), 1)
        .into_iter()
        .map(|cell| {
            // By the code the core holds it as (ADR 0091).
            crate::program::bezier_controls::word(r.cell(cell)).into()
        })
        .collect();
    let mut out = props([
        ("numericalVertices", vertices.into()),
        ("numericalThroughPoints", pairs(r, &through).into()),
        ("numericalControlPoints", controls.into()),
        ("vectorControlDirections", directions.into()),
    ]);
    curve_definition_props(r, c, &mut out);
    // Its controls drawn whether or not it is selected, where its
    // `<bezierControls>` writes `alwaysVisible` (CORE-REQUESTS row 22).
    if prop_cell(doc, c, "bezierControlsAlwaysVisible").is_some()
        && r.bool(c, "bezierControlsAlwaysVisible")
    {
        out.insert("bezierControlsAlwaysVisible".into(), true.into());
    }
    // Whether each point's controls are never drawn (`hide` on its
    // `<controlVectors>`), and whether the curve goes on past each end, which
    // draws that end's outer control (#3346).
    let hidden: Vec<bool> = first(seq("hiddenControls"), 1)
        .into_iter()
        .map(|cell| r.cell(cell) == 1.0)
        .collect();
    if hidden.contains(&true) {
        out.insert("hiddenControls".into(), hidden.into());
    }
    for name in ["extrapolateBackward", "extrapolateForward"] {
        if prop_cell(doc, c, name).is_some() && r.bool(c, name) {
            out.insert(name.into(), true.into());
        }
    }
    out
}

fn curve_name(doc: &Document, c: CompIdx, in_graph: bool) -> Option<&'static str> {
    Some(if in_graph {
        "polyline"
    } else {
        doc.component_type(c).tag()
    })
}

/// A point drawn with a 0/1 flag (an equilibrium point's `stable`, an
/// endpoint's `open`) as `open`, and whether a click switches it.
fn flagged_point(r: &mut Reader<'_>, c: CompIdx, open: bool) -> Props {
    let mut out = point_props(r, c);
    if r.in_graph {
        // Its own type, since it is named `point`: the PreFigure
        // conversion names what it draws by it (#2925). View only.
        out.insert("componentType".into(), r.doc.component_type(c).tag().into());
        out.insert("open".into(), open.into());
        out.insert("switchable".into(), r.bool(c, "switchable").into());
    }
    out
}

/// Whether the angle at `vertex` that measures `radians` is the turn
/// counterclockwise from the side of `third` to that of `first`, and not
/// the other way around.
fn measured_from_the_third(
    first: [f64; 2],
    vertex: [f64; 2],
    third: [f64; 2],
    radians: f64,
) -> bool {
    use std::f64::consts::TAU;
    let toward = |p: [f64; 2]| crate::fmath::atan2(p[1] - vertex[1], p[0] - vertex[0]);
    let turn = (toward(third) - toward(first)).rem_euclid(TAU);
    let measured = radians.rem_euclid(TAU);
    // How far apart two turns are, a full one no turn at all. NaN, of a
    // side or a measure there isn't, is neither.
    let apart = |a: f64, b: f64| {
        let d = (a - b).rem_euclid(TAU);
        d.min(TAU - d)
    };
    apart(turn, measured) > 1e-6 && apart(TAU - turn, measured) < 1e-6
}

fn angle_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    if r.in_graph {
        // Its arc's radius and whether a right angle shows as a square, as
        // the core holds them (ADR 0107).
        // Its radius as it is, null for a blank or a math that is no
        // number (#5429).
        let radius = Some(r.num(c, "radius")).filter(|v| v.is_finite());
        let mut first = [r.num(c, "x1"), r.num(c, "y1")];
        let vertex = [r.num(c, "x2"), r.num(c, "y2")];
        let mut third = [r.num(c, "x3"), r.num(c, "y3")];
        let radians = r.num(c, "radians");
        // The arc goes counterclockwise from the first point sent by the
        // measure: from the side written second, where the angle measured
        // goes that way (#5427).
        if measured_from_the_third(first, vertex, third, radians) {
            std::mem::swap(&mut first, &mut third);
        }
        return props([
            ("numericalFirstPoint", json!(first)),
            ("numericalVertex", json!(vertex)),
            // Its second ray's point, which the PreFigure conversion draws
            // the angle through (#2925): view only.
            ("numericalThirdPoint", json!(third)),
            ("radians", radians.into()),
            ("radius", json!(radius)),
            (
                "emphasizeRightAngle",
                r.bool(c, "emphasizeRightAngle").into(),
            ),
        ]);
    }
    // Rounded by its display settings, as a number is, and the current
    // core's `latexForRenderer`.
    let display = r.display(c);
    // Read through a reference, so `$a` shows as its angle does.
    let in_degrees = r
        .doc
        .attr_through(c, "inDegrees")
        .is_some_and(|t| !t.trim().eq_ignore_ascii_case("false"));
    let expr_prop = if in_degrees {
        "degreesExpr"
    } else {
        "radiansExpr"
    };
    let measure = match prop_cell(r.doc, c, expr_prop) {
        Some(cell) if !r.cell(cell).is_nan() => r.doc.display_latex(cell, &display),
        _ => {
            let name = if in_degrees { "degrees" } else { "radians" };
            match prop_cell(r.doc, c, name) {
                Some(cell) if r.missing_cell(cell) => BLANK.into(),
                cell => {
                    let value = cell.map_or(f64::NAN, |cell| r.cell(cell));
                    r.number_shown_latex(value, &display)
                }
            }
        }
    };
    props([(
        "latex",
        if in_degrees {
            format!("{measure}^\\circ")
        } else {
            measure
        }
        .into(),
    )])
}

fn vector_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    if !r.in_graph {
        // Its displacement, as many coordinates as it has; the blank when
        // its pieces disagree (#2989).
        let cells = r.doc.prop_cells(c, "displacement").unwrap_or_default();
        // Or a list of vectors' entry that is no coordinates (row 70).
        let missing = prop_cell(r.doc, c, "numDimensions").is_some_and(|n| r.missing_cell(n))
            || (!cells.is_empty() && cells.iter().all(|&cell| r.missing_cell(cell)));
        // A coordinate that is no number shows its math (#3441).
        // Its numbers are written as its display settings say (#3435).
        let display = r.display(c);
        let entries: Vec<String> = cells
            .into_iter()
            .map(|cell| match r.shown_value(cell) {
                // One missing among others is the blank (VALUES-2.3).
                _ if r.missing_cell(cell) => BLANK.to_string(),
                v if crate::program::symbolic_handle(v).is_some() => {
                    r.number_shown_latex(v, &display)
                }
                // A coordinate held as math (a sequence's entry read
                // into it): its LaTeX, not the handle as a number.
                v if !v.is_nan()
                    && r.doc.value_types.get(cell.index())
                        == Some(&crate::program::ValueType::Math) =>
                {
                    r.doc.math_latex(cell)
                }
                v => r.number_shown_latex(v, &display),
            })
            .collect();
        let latex = match &entries[..] {
            _ if missing => BLANK.to_string(),
            [one] => one.clone(),
            // In angle brackets where it says so (#3428).
            _ if r.bool(c, "displayWithAngleBrackets") => {
                format!("\\left\\langle {} \\right\\rangle", entries.join(", "))
            }
            _ => format!("\\left( {} \\right)", entries.join(", ")),
        };
        return props([("latex", latex.into()), ("renderMode", "inline".into())]);
    }
    // Each end's coordinates, as many as it has (#2989), which it may gain
    // or lose: it is described again when it does.
    if let Some(n) = prop_cell(r.doc, c, "numDimensions") {
        r.cell(n);
    }
    let end = |r: &mut Reader<'_>, prop: &str, x: &str, y: &str| -> Value {
        match r.doc.prop_cells(c, prop) {
            Some(cells) if !cells.is_empty() => cells
                .into_iter()
                .map(|cell| r.cell(cell))
                .collect::<Vec<f64>>()
                .into(),
            _ => json!([r.num(c, x), r.num(c, y)]),
        }
    };
    let tail = end(r, "tail", "tailX", "tailY");
    let head = end(r, "head", "headX", "headY");
    props([
        ("numericalEndpoints", json!([tail, head])),
        ("draggable", r.bool(c, "draggable").into()),
        ("headDraggable", r.bool(c, "headDraggable").into()),
        ("tailDraggable", r.bool(c, "tailDraggable").into()),
    ])
}

/// The contracts of the graph types, by tag.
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
    const fn curve() -> Contract {
        Contract {
            name_of: Some(curve_name),
            props: Some(curve_props),
            no_children: true,
            ..Contract::PLAIN
        }
    }
    const fn line(props: fn(&mut Reader<'_>, CompIdx) -> Props) -> Contract {
        Contract {
            name: Some("line"),
            props: Some(props),
            ..Contract::PLAIN
        }
    }
    const fn point_named(props: fn(&mut Reader<'_>, CompIdx) -> Props) -> Contract {
        Contract {
            name: Some("point"),
            props: Some(props),
            ..Contract::PLAIN
        }
    }
    static ALL: &[(&str, Contract)] = &[
        (
            "graph",
            Contract {
                graph: true,
                props: Some(|r, c| {
                    let mut out = props([
                        ("xMin", r.num(c, "xmin").into()),
                        ("xMax", r.num(c, "xmax").into()),
                        ("yMin", r.num(c, "ymin").into()),
                        ("yMax", r.num(c, "ymax").into()),
                    ]);
                    graph_display(r, c, &mut out);
                    graph_controls(r, c, &mut out);
                    // Its accessible name, as DoenetViewer's graph has, and
                    // whether it is hidden from screen readers instead
                    // (`decorative`, false unless written), which the
                    // current core always sends (CORE-REQUESTS 45).
                    out.insert("shortDescription".into(), short_description(r, c).into());
                    out.insert(
                        "decorative".into(),
                        r.doc
                            .attr_through(c, "decorative")
                            .is_some_and(|t| !t.trim().eq_ignore_ascii_case("false"))
                            .into(),
                    );
                    // Leading a list item, beside its number, it has no top
                    // margin, as DoenetViewer's (`renderInlineForListItem`).
                    out.extend(
                        super::layout::list_item_lead(r, c).map(|(k, v)| (k.to_string(), v)),
                    );
                    description_element(r, c, &mut out);
                    if let Some(annotations) = annotations(r, c) {
                        out.insert("annotations".into(), annotations);
                    }
                    out
                }),
                ..Contract::PLAIN
            },
        ),
        ("point", with(point_props)),
        ("line", line(line_props)),
        ("bestFitLine", line(line_props)),
        (
            "equilibriumLine",
            // Named for its own type in a graph, as DoenetViewer's renderer
            // is: drawn there as a line; elsewhere a line's equation.
            Contract {
                name_of: Some(|_, _, in_graph| in_graph.then_some("equilibriumLine")),
                ..line(|r, c| {
                    let mut out = line_props(r, c);
                    if r.in_graph {
                        out.insert("dashed".into(), (!r.bool(c, "stable")).into());
                        out.insert("switchable".into(), r.bool(c, "switchable").into());
                    }
                    out
                })
            },
        ),
        (
            "lineSegment",
            with(|r, c| {
                if !r.in_graph {
                    return Props::new();
                }
                let [p1, p2] = line_points(r, c);
                props([
                    ("numericalEndpoints", json!([p1, p2])),
                    ("draggable", r.bool(c, "draggable").into()),
                    ("endpointsDraggable", r.bool(c, "endpointsDraggable").into()),
                ])
            }),
        ),
        (
            "circle",
            with(|r, c| {
                if !r.in_graph {
                    return Props::new();
                }
                let mut out = props([
                    ("numericalCenter", json!([r.num(c, "cx"), r.num(c, "cy")])),
                    ("numericalRadius", r.num(c, "radius").into()),
                ]);
                if flag_or(r.doc, c, "filled", false) {
                    out.insert("filled".into(), true.into());
                }
                draggable_prop(r, c, &mut out);
                off_graph_indicator(r.doc, c, &mut out);
                out
            }),
        ),
        ("polygon", bare_with(polygon_props)),
        // A polygon that is not closed (ADR 0075).
        ("polyline", bare_with(polygon_props)),
        ("triangle", bare_with(polygon_props)),
        ("rectangle", bare_with(polygon_props)),
        ("regularPolygon", bare_with(polygon_props)),
        // Its labels, in order, beside the graph's curves in order.
        (
            "legend",
            bare_with(|r, c| {
                // Its corner, lower-cased as the current core sends it, and
                // whether it is boxed (CORE-REQUESTS row 21). One outside a
                // graph isn't drawn, and the load keeps no corner of it.
                let kept = r
                    .kept_prop(c, "position")
                    .is_some_and(|v| !crate::program::is_missing(v));
                let position = if kept {
                    r.text(c, "position")
                } else {
                    "upperright".to_string()
                };
                let mut out = props([
                    ("legendElements", legend_elements(r, c).into()),
                    ("position", position.into()),
                    ("boxed", flag_or(r.doc, c, "boxed", false).into()),
                ]);
                // Its layer, 1 unless written (docs/tags/legend.md): above
                // the curves it describes at layer 0, its box covering them.
                layer_prop(r.doc, c, &mut out);
                out.entry("layer".to_string()).or_insert_with(|| 1.0.into());
                // Its style, which a boxed one fills its box and colors its
                // labels from, as other graphicals' (CORE-REQUESTS row 254).
                // One outside a graph isn't drawn, and the load keeps no
                // style of it.
                if r.in_graph {
                    out.insert("selectedStyle".into(), Value::Object(style_of(r, c)));
                }
                out
            }),
        ),
        ("function", curve()),
        ("derivative", curve()),
        ("clampFunction", curve()),
        ("wrapFunctionPeriodic", curve()),
        (
            "parabola",
            // Drawn in a graph as a curve through points; elsewhere its
            // equation, as a line's is (REFERENCES-1.3, #5247).
            Contract {
                name_of: Some(|_, _, in_graph| Some(if in_graph { "polyline" } else { "line" })),
                props: Some(|r, c| {
                    if r.in_graph {
                        curve_props(r, c)
                    } else {
                        line_props(r, c)
                    }
                }),
                no_children: true,
                ..Contract::PLAIN
            },
        ),
        ("piecewiseFunction", curve()),
        (
            "curve",
            Contract {
                name_of: Some(curve_name),
                props: Some(plane_curve_props),
                no_children: true,
                ..Contract::PLAIN
            },
        ),
        (
            // Named for its own type, in a graph and out, as DoenetViewer's
            // renderer is: drawn there as a curve through points.
            "equilibriumCurve",
            Contract {
                props: Some(|r, c| {
                    if !r.in_graph {
                        return Props::new();
                    }
                    let mut out = plane_curve_props(r, c);
                    out.insert("dashed".into(), (!r.bool(c, "stable")).into());
                    out.insert("switchable".into(), r.bool(c, "switchable").into());
                    out
                }),
                no_children: true,
                ..Contract::PLAIN
            },
        ),
        (
            "ray",
            with(|r, c| {
                if !r.in_graph {
                    return Props::new();
                }
                // One whose parts disagree on how many coordinates they
                // have has no value, and isn't drawn (`ray.dimensions`).
                let none = prop_cell(r.doc, c, "numDimensions").is_some_and(|n| r.missing_cell(n));
                // A part that is a symbol is its one coordinate, no number
                // (ray.not-numbers, #5440).
                let mut end = |x, y| {
                    let (x, y) = (r.num(c, x), r.num(c, y));
                    match none {
                        true => json!([]),
                        false if crate::program::is_whole(x, y) => json!([x]),
                        false => json!([x, y]),
                    }
                };
                let mut out = props([
                    ("numericalEndpoint", end("endpointX", "endpointY")),
                    ("numericalThroughpoint", end("throughX", "throughY")),
                ]);
                draggable_prop(r, c, &mut out);
                out
            }),
        ),
        ("vector", with(vector_props)),
        ("angle", bare_with(angle_props)),
        (
            "equilibriumPoint",
            point_named(|r, c| {
                let open = r.in_graph && !r.bool(c, "stable");
                flagged_point(r, c, open)
            }),
        ),
        (
            "endpoint",
            point_named(|r, c| {
                let open = r.in_graph && r.bool(c, "open");
                flagged_point(r, c, open)
            }),
        ),
    ];
    ALL
}

/// How a graph is laid out and drawn (#3345), as the bridge's
/// `graphDisplay`: its width in pixels and its ratio, as an image's (ADR
/// 0078); which axes, ticks and tick labels it draws; whether it has a
/// border and navigation buttons; whether a pan or a zoom is refused
/// (`fixAxes`); which renderer draws it (`renderer`); and its grid: `none`, `medium`, `dense`, or its two
/// spacings.
fn graph_display(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    let x_spacing = r.num(c, "xGridSpacing");
    let y_spacing = r.num(c, "yGridSpacing");
    let grid = if x_spacing.is_finite() && y_spacing.is_finite() {
        json!([x_spacing, y_spacing])
    } else {
        r.text(c, "grid").into()
    };
    // Its width's normal form, `425px`, as the size it is.
    let width = r.text(c, "width");
    let pixels: Option<f64> = width.strip_suffix("px").and_then(|w| w.parse().ok());
    out.insert(
        "width".into(),
        json!({ "size": pixels, "isAbsolute": true }),
    );
    out.insert("aspectRatio".into(), r.num(c, "aspectRatio").into());
    for name in ["horizontalAlign", "displayMode"] {
        out.insert(name.into(), r.text(c, name).into());
    }
    // Which renderer draws it: `prefigure`, which the viewer draws through
    // PreFigure as `DoenetViewer` does, or `doenet`, the current core's
    // default, for anything else or nothing written. Read as written (the
    // prop is made only where a reference reads it, ADR 0127), through
    // what it extends.
    let prefigure = r
        .doc
        .attr_through(c, "renderer")
        .is_some_and(|t| t.trim().eq_ignore_ascii_case("prefigure"));
    out.insert(
        "renderer".into(),
        (if prefigure { "prefigure" } else { "doenet" }).into(),
    );
    for name in [
        "showBorder",
        "showNavigation",
        "fixAxes",
        "displayXAxis",
        "displayYAxis",
        "displayXAxisTicks",
        "displayYAxisTicks",
        "displayXAxisTickLabels",
        "displayYAxisTickLabels",
        // Whether it describes nothing (#3000).
        "decorative",
    ] {
        out.insert(name.into(), r.bool(c, name).into());
    }
    // How much of each axis is drawn (graph.half-axis, #5630), as the
    // current core's portion: all of it unless half is asked.
    for (name, prop) in [
        ("xAxisPortion", "xAxisPortion"),
        ("yAxisPortion", "yAxisPortion"),
    ] {
        if prop_cell(r.doc, c, prop).is_none() {
            continue;
        }
        let portion = match r.num(c, prop) as i64 {
            2 => "positiveOnly",
            3 => "negativeOnly",
            _ => "full",
        };
        out.insert(name.into(), portion.into());
    }
    out.insert("grid".into(), grid);
    axis_labels(r, c, out);
}

/// Attribute `name` of `c` as written, through what it extends, as the
/// current core reads a keyword: lowercased; true (or bare) is `on`, false
/// `none`, one of `valid` itself, anything else or nothing `default`.
fn written_mode(
    doc: &Document,
    c: CompIdx,
    name: &str,
    on: &'static str,
    default: &'static str,
    valid: &[&'static str],
) -> &'static str {
    let Some(text) = doc.attr_through(c, name) else {
        return default;
    };
    match text.trim().to_ascii_lowercase().as_str() {
        "" | "true" => on,
        "false" => "none",
        t => valid.iter().copied().find(|&v| v == t).unwrap_or(default),
    }
}

/// The kinds of a graph's controls, by the tag of what they move, in the
/// current core's order (`GRAPH_CONTROL_DESCENDANT_CONFIGS`): the kind,
/// what a written `addControls` true means, its default, and the modes it
/// takes.
type ControlKind = (
    &'static str,
    &'static [&'static str],
    &'static str,
    &'static str,
    &'static [&'static str],
);
const CONTROL_KINDS: &[ControlKind] = &[
    (
        "point",
        &["point", "endpoint", "equilibriumPoint"],
        "both",
        "both",
        &["both", "xonly", "yonly", "none"],
    ),
    (
        "circle",
        &["circle"],
        "centerandradius",
        "centerandradius",
        &["center", "radius", "centerandradius", "none"],
    ),
    (
        "triangle",
        &["triangle"],
        "center",
        "center",
        &["center", "none"],
    ),
    (
        "rectangle",
        &["rectangle"],
        "centerwidthandheight",
        "centerwidthandheight",
        &["center", "widthandheight", "centerwidthandheight", "none"],
    ),
    (
        "regularPolygon",
        &["regularPolygon"],
        "centerandradius",
        "centerandradius",
        &["center", "radius", "centerandradius", "none"],
    ),
    (
        "polygon",
        &["polygon"],
        "center",
        "center",
        &["center", "none"],
    ),
    (
        "lineSegment",
        &["lineSegment"],
        "endpoints",
        "endpoints",
        &["endpoints", "none"],
    ),
    (
        "vector",
        &["vector"],
        "displacement",
        "displacement",
        &[
            "displacement",
            "headandtail",
            "headonly",
            "tailonly",
            "none",
        ],
    ),
];

/// A graph's panel of controls for what a reader may move in it, as the
/// current core's (`Graph.js`, `utils/graphControls.js`, CORE-REQUESTS
/// row 198): `addControls` (`all`, `slidersonly`, `inputsonly`, `none`),
/// `controlsPosition`, and, with controls, a payload for each point,
/// circle, polygon, segment and vector under it that a reader may move,
/// in document order, numbered within its kind.
fn graph_controls(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    let mode = written_mode(
        r.doc,
        c,
        "addControls",
        "all",
        "none",
        &["all", "slidersonly", "inputsonly", "none"],
    );
    let position = written_mode(
        r.doc,
        c,
        "controlsPosition",
        "left",
        "left",
        &["left", "bottom", "right", "top"],
    );
    out.insert("addControls".into(), mode.into());
    out.insert("controlsPosition".into(), position.into());
    let mut payloads = Vec::new();
    if mode != "none" {
        let mut found = Vec::new();
        controllable_under(r, c, false, &mut found);
        let mut counts = [0usize; CONTROL_KINDS.len()];
        for (k, kind, hidden) in found {
            counts[kind] += 1;
            if hidden {
                continue;
            }
            if let Some(payload) = control_payload(r, k, kind, counts[kind]) {
                payloads.push(payload);
            }
        }
    }
    out.insert("graphicalDescendantsForControls".into(), payloads.into());
}

/// The components under `c` a graph's controls may move, each with its
/// kind ([`CONTROL_KINDS`]) and whether it, or what it is in, is hidden
/// (graph.controls), in document order: not what is under one of them (a regular polygon's vertices, which the current core does not
/// make as components).
fn controllable_under(
    r: &mut Reader<'_>,
    c: CompIdx,
    hidden: bool,
    out: &mut Vec<(CompIdx, usize, bool)>,
) {
    let doc = r.doc;
    for child in doc.children(c) {
        if let Child::Component(k) = child {
            let hidden = hidden || hidden_by_hide(r, k);
            let tag = doc.component_type(k).tag();
            match CONTROL_KINDS
                .iter()
                .position(|(_, tags, ..)| tags.contains(&tag))
            {
                Some(kind) => out.push((k, kind, hidden)),
                None => controllable_under(r, k, hidden, out),
            }
        }
    }
}

/// The control payload of `k`, the `number`th of control kind `kind`
/// ([`CONTROL_KINDS`]), as the current core's `buildPayload`: none where a
/// reader may not move it (fixed, its location fixed, not draggable, its
/// `addControls` none) or its coordinates are not numbers.
fn control_payload(r: &mut Reader<'_>, k: CompIdx, kind: usize, number: usize) -> Option<Value> {
    let (control, _, on, default, valid) = CONTROL_KINDS[kind];
    let doc = r.doc;
    let flag = |r: &mut Reader<'_>, name: &str| match prop_cell(doc, k, name) {
        Some(_) => r.bool(k, name),
        None => true,
    };
    let held = holds(r, k, "fixed") || holds(r, k, "fixLocation");
    let mut mode = written_mode(doc, k, "addControls", on, default, valid);
    if held || mode == "none" {
        return None;
    }
    let draggable = flag(r, "draggable");
    let finite = |v: &[f64]| v.iter().all(|x| x.is_finite());
    let center_of = |vertices: &[[f64; 2]]| -> Option<Value> {
        let n = vertices.len() as f64;
        let x = vertices.iter().map(|v| v[0]).sum::<f64>() / n;
        let y = vertices.iter().map(|v| v[1]).sum::<f64>() / n;
        finite(&[x, y]).then(|| json!({ "x": x, "y": y }))
    };
    // A shape whose center and size move apart: the modes its draggable
    // flags leave (`resolveCompositeControlsMode`).
    let composite = |mode: &'static str,
                     vertices_draggable: bool,
                     center: &'static str,
                     size: &'static str|
     -> Option<&'static str> {
        if mode == center {
            return draggable.then_some(center);
        }
        if mode == size {
            return vertices_draggable.then_some(size);
        }
        match (draggable, vertices_draggable) {
            (true, false) => Some(center),
            (false, true) => Some(size),
            (false, false) => None,
            (true, true) => Some(mode),
        }
    };
    let vertices = |r: &mut Reader<'_>| -> Vec<[f64; 2]> {
        vertex_cells(doc, k)
            .into_iter()
            .map(|(x, y)| [r.cell(x), r.cell(y)])
            .collect()
    };
    let mut payload = Map::new();
    payload.insert("controlType".into(), control.into());
    payload.insert("componentIdx".into(), r.id_of(k)?.into());
    payload.insert(format!("{control}Number"), number.into());
    match control {
        "point" => {
            let (x, y) = (r.num(k, "x"), r.num(k, "y"));
            if !finite(&[x, y]) || !draggable {
                return None;
            }
            payload.insert("x".into(), x.into());
            payload.insert("y".into(), y.into());
        }
        "circle" => {
            let (x, y, radius) = (r.num(k, "cx"), r.num(k, "cy"), r.num(k, "radius"));
            if !finite(&[x, y, radius]) || radius < 0.0 || !draggable {
                return None;
            }
            payload.insert("center".into(), json!({ "x": x, "y": y }));
            payload.insert("radius".into(), radius.into());
        }
        "triangle" | "polygon" => {
            let vs = vertices(r);
            if vs.len() < 3 || !vs.iter().all(|v| finite(v)) || !draggable {
                return None;
            }
            payload.insert("center".into(), center_of(&vs)?);
        }
        "rectangle" => {
            let vs = vertices(r);
            // Its width and height from its first and third vertices, as
            // the current core's.
            let (width, height) = match vs.get(2) {
                Some(v) => ((vs[0][0] - v[0]).abs(), (vs[0][1] - v[1]).abs()),
                None => (f64::NAN, f64::NAN),
            };
            if vs.len() < 4
                || !vs.iter().all(|v| finite(v))
                || !finite(&[width, height])
                || width < 0.0
                || height < 0.0
            {
                return None;
            }
            let vertices_draggable = flag(r, "verticesDraggable");
            mode = composite(mode, vertices_draggable, "center", "widthandheight")?;
            payload.insert("center".into(), center_of(&vs)?);
            payload.insert("width".into(), width.into());
            payload.insert("height".into(), height.into());
        }
        "regularPolygon" => {
            let vs = vertices(r);
            if vs.len() < 3 || !vs.iter().all(|v| finite(v)) {
                return None;
            }
            let vertices_draggable = flag(r, "verticesDraggable");
            mode = composite(mode, vertices_draggable, "center", "radius")?;
            let center = center_of(&vs)?;
            let (cx, cy) = (center["x"].as_f64()?, center["y"].as_f64()?);
            let radius = ((vs[0][0] - cx).powi(2) + (vs[0][1] - cy).powi(2)).sqrt();
            if !radius.is_finite() {
                return None;
            }
            payload.insert("center".into(), center);
            payload.insert("radius".into(), radius.into());
        }
        "lineSegment" => {
            let [p1, p2] = line_points(r, k);
            if !finite(&[p1[0], p1[1], p2[0], p2[1]]) || !flag(r, "endpointsDraggable") {
                return None;
            }
            payload.insert("endpoint1".into(), json!({ "x": p1[0], "y": p1[1] }));
            payload.insert("endpoint2".into(), json!({ "x": p2[0], "y": p2[1] }));
        }
        _ => {
            let (tx, ty) = (r.num(k, "tailX"), r.num(k, "tailY"));
            let (hx, hy) = (r.num(k, "headX"), r.num(k, "headY"));
            if !finite(&[tx, ty, hx, hy]) {
                return None;
            }
            let (head, tail) = (flag(r, "headDraggable"), flag(r, "tailDraggable"));
            mode = match mode {
                "displacement" | "headonly" if !head => return None,
                "tailonly" if !tail => return None,
                "headandtail" => match (head, tail) {
                    (true, false) => "headonly",
                    (false, true) => "tailonly",
                    (false, false) => return None,
                    (true, true) => mode,
                },
                m => m,
            };
            payload.insert("head".into(), json!({ "x": hx, "y": hy }));
            payload.insert("tail".into(), json!({ "x": tx, "y": ty }));
            payload.insert("displacement".into(), json!({ "x": hx - tx, "y": hy - ty }));
        }
    }
    payload.insert("addControls".into(), mode.into());
    // Its place among the graph's controls, a whole number not below 0,
    // and how its label and numbers show (`buildControlMetadata`).
    let order = doc
        .attr_through(k, "controlOrder")
        .and_then(|t| t.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .map_or(0.0, |v| v.round().max(0.0));
    payload.insert("controlOrder".into(), order.into());
    let text = label(r, k);
    payload.insert("labelHasLatex".into(), label_has_latex(&text).into());
    payload.insert("label".into(), text.into());
    let d = r.display(k);
    let number_or_null = |v: f64| if v.is_finite() { json!(v) } else { Value::Null };
    payload.insert("displayDigits".into(), number_or_null(d.digits));
    payload.insert("displayDecimals".into(), number_or_null(d.decimals));
    payload.insert("displaySmallAsZero".into(), number_or_null(d.small_as_zero));
    payload.insert("padZeros".into(), d.pad_zeros.into());
    payload.insert(
        "avoidScientificNotation".into(),
        d.avoid_scientific_notation.into(),
    );
    Some(Value::Object(payload))
}

/// A graph's axis labels (#3294, #3344): the last `<xLabel>` and
/// `<yLabel>` child's text, math in it as `\(…\)`, whether it holds
/// math, and where each sits (`xLabelPosition`, `yLabelPosition`,
/// `yLabelAlignment`). The two tags are one type, told apart by the tag
/// each, or what it is a copy of, is written with.
fn axis_labels(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    let doc = r.doc;
    for (tag, axis) in [("xLabel", "x"), ("yLabel", "y")] {
        let Some(k) = doc
            .children(c)
            .filter_map(|ch| match ch {
                Child::Component(k) => Some(k),
                Child::Text(_) => None,
            })
            .filter(|&k| doc.source_tag(k) == Some(tag))
            .last()
        else {
            // With no label child, the graph's own `xLabel` (`yLabel`),
            // which an `<updateValue>` may write (#3000).
            let name = format!("{axis}Label");
            if r.kept_prop(c, &name)
                .is_some_and(|v| !crate::program::is_missing(v))
            {
                let text = r.text(c, &name);
                if !text.is_empty() {
                    out.insert(
                        format!("{axis}LabelHasLatex"),
                        label_has_latex(&text).into(),
                    );
                    out.insert(name, text.into());
                }
            }
            continue;
        };
        // A hidden label is drawn as none (#2982).
        let text = if super::read::hidden_by_hide(r, k) {
            String::new()
        } else {
            super::inputs::label_value(r, k)
        };
        out.insert(
            format!("{axis}LabelHasLatex"),
            label_has_latex(&text).into(),
        );
        out.insert(format!("{axis}Label"), text.into());
    }
    for name in ["xLabelPosition", "yLabelPosition", "yLabelAlignment"] {
        if prop_cell(r.doc, c, name).is_some() && !r.missing(c, name) {
            out.insert(name.into(), r.text(c, name).into());
        }
    }
    // A tick scale factor, as the math tree the renderer reads
    // (`me.fromAst`); null with none, as the current core's.
    for name in ["xTickScaleFactor", "yTickScaleFactor"] {
        let tree = prop_cell(r.doc, c, name)
            .filter(|&cell| !r.cell(cell).is_nan())
            .and_then(|cell| serde_json::from_str::<Value>(&r.doc.math_ast(cell)).ok())
            .unwrap_or(Value::Null);
        out.insert(name.into(), tree);
    }
}

/// A legend's entries (`legendElements`), as DoenetViewer's core pairs
/// them (`Legend.js`): each `<label>` in order takes the next object drawn
/// shown in its graph, in document order, whose style number no entry of its
/// kind has taken yet: a point a marker swatch, anything else a line
/// swatch, each with the colors and widths of the object's style.
/// A label naming its object (`forObject`) is for that object, before the
/// others are paired. With `displayClosedSwatches`, a closed shape (a
/// circle, a polygon, an angle) has a rectangle swatch, its style numbers
/// taken apart from the lines' (CORE-REQUESTS row 21).
fn legend_elements(r: &mut Reader<'_>, c: CompIdx) -> Vec<Value> {
    let doc = r.doc;
    let Some(graph) = std::iter::successors(doc.parent(c), |&p| doc.parent(p))
        .find(|&p| doc.component_type(p).tag() == "graph")
    else {
        return Vec::new();
    };
    // The objects drawn in the graph, in document order: a container's
    // are its own, an object's parts are not.
    let mut objects = Vec::new();
    let mut todo: Vec<CompIdx> = doc
        .children(graph)
        .filter_map(|ch| match ch {
            Child::Component(k) => Some(k),
            Child::Text(_) => None,
        })
        .collect();
    todo.reverse();
    while let Some(k) = todo.pop() {
        let ty = doc.component_type(k);
        if ty.tag() == "legend" || ty.tag() == "setup" {
            continue;
        }
        let hidden = hidden_by_hide(r, k);
        // A hidden object keeps its label, whose entry isn't drawn
        // (legend.hidden-objects); what a hidden container holds (a
        // hidden repeat's) is not drawn in the graph at all.
        if ty.is_graphical() {
            objects.push((k, hidden));
            continue;
        }
        if hidden {
            continue;
        }
        let mut kids: Vec<CompIdx> = doc
            .children(k)
            .filter_map(|ch| match ch {
                Child::Component(k) => Some(k),
                Child::Text(_) => None,
            })
            .collect();
        kids.reverse();
        todo.extend(kids);
    }
    let is_point = |k: CompIdx| {
        matches!(
            doc.component_type(k).tag(),
            "point" | "equilibriumPoint" | "endpoint"
        )
    };
    let closed_swatches = flag_or(r.doc, c, "displayClosedSwatches", false);
    // Its kind of swatch: 0 a line, 1 a marker, 2 a rectangle.
    let kind = |k: CompIdx| -> usize {
        if is_point(k) {
            1
        } else if closed_swatches
            && matches!(
                doc.component_type(k).tag(),
                "circle" | "polygon" | "triangle" | "rectangle" | "regularPolygon" | "angle"
            )
        {
            2
        } else {
            0
        }
    };
    let mut taken: [Vec<f64>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let mut elements = Vec::new();
    let mut labels = Vec::new();
    labels_under(doc, c, &mut labels);
    // A label naming its object (`forObject`) is for that object as the
    // graph draws it, itself or a copy of it shown there (#3292): those
    // are paired first, and their styles taken.
    let for_object = crate::components::containers::label::FOR_OBJECT;
    let mut paired: Vec<Option<(CompIdx, bool)>> = vec![None; labels.len()];
    for (j, &l) in labels.iter().enumerate() {
        let Some(target) = doc.components.linked(l, for_object).next() else {
            continue;
        };
        let names =
            |k: CompIdx| std::iter::successors(Some(k), |&x| doc.referent(x)).any(|x| x == target);
        let Some(i) = objects.iter().position(|&(k, _)| names(k)) else {
            continue;
        };
        let (k, hidden) = objects.remove(i);
        let (n, reads) = doc.style_number(k);
        for cell in reads {
            r.follow(cell);
        }
        taken[kind(k)].push(n);
        paired[j] = Some((k, hidden));
    }
    for (j, l) in labels.into_iter().enumerate() {
        let value = label_value(r, l);
        let (k, hidden) = match paired[j] {
            Some(pair) => pair,
            // One naming an object not drawn here is for none.
            None if doc.components.linked(l, for_object).next().is_some() => continue,
            None => {
                let found = objects.iter().position(|&(k, _)| {
                    let (n, reads) = doc.style_number(k);
                    for cell in reads {
                        r.follow(cell);
                    }
                    !taken[kind(k)].contains(&n)
                });
                let Some(i) = found else { continue };
                let (k, hidden) = objects.remove(i);
                let (n, _) = doc.style_number(k);
                taken[kind(k)].push(n);
                (k, hidden)
            }
        };
        let swatch = kind(k);
        if hidden {
            continue;
        }
        // What the object's settings written as references read (its
        // `filled`, CORE-REQUESTS row 255): the entry follows them.
        for cell in doc.setting_reads(k) {
            r.follow(cell);
        }
        let style = style_of(r, k);
        let pick = |keys: &[&str]| -> Map<String, Value> {
            keys.iter()
                .filter_map(|&key| Some((key.to_string(), style.get(key)?.clone())))
                .gathered()
        };
        let mut element = if swatch == 1 {
            let mut e = pick(&[
                "markerStyle",
                "markerColor",
                "markerColorDarkMode",
                "markerSize",
                "lineOpacity",
            ]);
            e.insert("swatchType".into(), "marker".into());
            e
        } else if swatch == 2 {
            let mut e = pick(&[
                "lineStyle",
                "lineColor",
                "lineColorDarkMode",
                "lineWidth",
                "lineOpacity",
                "fillColor",
                "fillColorDarkMode",
                "fillOpacity",
            ]);
            e.insert("swatchType".into(), "rectangle".into());
            // An angle is always drawn filled, with no attribute for it.
            let filled = doc.component_type(k).tag() == "angle" || flag_or(doc, k, "filled", false);
            e.insert("filled".into(), filled.into());
            e
        } else {
            let mut e = pick(&[
                "lineStyle",
                "lineColor",
                "lineColorDarkMode",
                "lineWidth",
                "lineOpacity",
            ]);
            e.insert("swatchType".into(), "line".into());
            e
        };
        element.insert(
            "label".into(),
            json!({ "hasLatex": label_has_latex(&value), "value": value }),
        );
        elements.push(Value::Object(element));
    }
    elements
}

/// The graphical types whose label is drawn in a graph (#3344), as the
/// bridge sends it beside each one's own props; a point sends its own.
pub(crate) const GRAPH_LABELED: &[&str] = &[
    "line",
    "lineSegment",
    "ray",
    "vector",
    "circle",
    "polygon",
    "polyline",
    "triangle",
    "rectangle",
    "regularPolygon",
    "angle",
    "curve",
    "function",
    "regionBetweenCurves",
    "regionBetweenCurveXAxis",
    "bestFitLine",
    "equilibriumLine",
    "equilibriumCurve",
    "derivative",
    "clampFunction",
    "wrapFunctionPeriodic",
    "parabola",
    "piecewiseFunction",
    "cobwebPolyline",
];

/// What a graphical object sends of its label and its look in a graph, as
/// the bridge's `graphLabelProps`: its label's text, whether it holds
/// LaTeX, where it sits (its rendered `labelPosition`, where it has one),
/// whether it takes the object's color, and its text's colors; the
/// object's style (`selectedStyle`, #3292); and what keeps a reader from
/// dragging it (`hold_props`).
pub(crate) fn graph_label_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let text = label(r, c);
    let mut out = props([
        ("labelHasLatex", label_has_latex(&text).into()),
        ("labelForGraph", text.clone().into()),
    ]);
    if prop_cell(r.doc, c, "labelPosition").is_some() && !r.missing(c, "labelPosition") {
        out.insert("labelPosition".into(), r.text(c, "labelPosition").into());
    }
    if flag(r.doc, c, "applyStyleToLabel") {
        out.insert("applyStyleToLabel".into(), true.into());
    }
    if flag(r.doc, c, "maskLabel") {
        out.insert("maskLabel".into(), true.into());
    }
    // Whether its points' coordinates show while it is dragged, true
    // unless written false, as a point's (a polygon's, a curve's).
    if !flag_or(r.doc, c, "showCoordsWhenDragging", true) {
        out.insert("showCoordsWhenDragging".into(), false.into());
    }
    if !text.is_empty() {
        out.insert(
            "labelTextStyle".into(),
            Value::Object(label_text_style(r, c)),
        );
    }
    out.insert("selectedStyle".into(), Value::Object(style_of(r, c)));
    hold_props(r, c, &mut out);
    out
}

/// The layer an object is drawn on (`layer`), as written: a presentation
/// attribute the core keeps for the renderer (`PRESENTATION_ATTRS`). None
/// when it writes none, or one that is not a number.
pub(crate) fn layer_prop(doc: &Document, c: CompIdx, out: &mut Props) {
    if let Some(layer) = doc
        .attr_through(c, "layer")
        .and_then(|t| t.trim().parse::<f64>().ok())
        .filter(|l| l.is_finite())
    {
        out.insert("layer".into(), layer.into());
    }
}
