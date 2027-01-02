//! The layout of a `<sideBySide>`, an `<sbsGroup>` and a `<tabular>`,
//! resolved from their literal attributes (ADR 0089): presentation, not
//! state, as the current core's state variables resolve it (`SideBySide.js`,
//! `Tabular.js`, `Row.js`, `Cell.js`, `Col.js`). The bridge's `layout.ts`,
//! ported.

use serde_json::{Value, json};

use crate::document::{Child, CompIdx, Document};

use super::kinds::{OMITTED, TRANSPARENT, is};
use super::read::{Reader, children_of_type, is_tag, kept_child, prop_cell};

/// A size as the renderer reads it.
/// A size as its renderer draws it (`sizeToCSS`): a number of pixels, a
/// percentage, or a multiple of the font size, sent with its unit (`em`),
/// which is no share of the space available.
pub(super) fn size_json(s: Size) -> Value {
    match s.em {
        Some(em) => json!({ "size": em, "isAbsolute": true, "unit": "em" }),
        None => json!({ "size": s.size, "isAbsolute": s.is_absolute }),
    }
}

/// The component children of `c`, looked through those that stand as
/// their children.
pub(super) fn child_components(doc: &Document, c: CompIdx) -> Vec<CompIdx> {
    let mut out = Vec::new();
    for child in doc.children(c) {
        if let Child::Component(k) = child {
            if is(doc.component_type(k), TRANSPARENT) {
                out.extend(child_components(doc, k));
            } else {
                out.push(k);
            }
        }
    }
    out
}

/// The nearest component above `c` that is not looked through, if it is
/// of type `tag`.
fn parent_of_type(doc: &Document, c: CompIdx, tag: &str) -> Option<CompIdx> {
    let mut p = doc.parent(c);
    while let Some(at) = p {
        if is_tag(doc, at, tag) {
            return Some(at);
        }
        if !is(doc.component_type(at), TRANSPARENT) {
            return None;
        }
        p = doc.parent(at);
    }
    None
}

use crate::components::containers::table_layout::{
    self, BORDERS, HALIGNS, Size, VALIGNS, fit_panels, parse_size,
};

/// What a side-by-side or an sbsGroup resolves to. Widths and margins are
/// percents of the row.
#[derive(Debug, Clone)]
pub(crate) struct PanelLayout {
    specified_widths: Vec<Option<f64>>,
    specified_margins: Vec<Option<f64>>,
    pub(crate) widths: Vec<f64>,
    pub(crate) margins: Vec<f64>,
    pub(crate) gap_width: f64,
    pub(crate) valigns: Vec<String>,
}

/// The widths an element writes for `n` panels: `widths`, one each, the
/// rest not given (`None` outside, unwritten); else `width`, the same for
/// each; else none.
fn written_widths(r: &mut Reader<'_>, c: CompIdx, n: usize) -> Vec<Option<Option<f64>>> {
    table_layout::widths_written(
        layout_text(r, c, "widths").as_deref(),
        layout_text(r, c, "width").as_deref(),
        n,
    )
}

/// The two margins an element writes: one for both sides, or the first
/// two; none when it writes no `margins`.
fn written_margins(r: &mut Reader<'_>, c: CompIdx) -> Option<Vec<Option<f64>>> {
    table_layout::margins_written(layout_text(r, c, "margins").as_deref())
}

/// The alignments an element writes for `n` panels, as `written_widths`;
/// a value that is no alignment is `top`.
fn written_valigns(r: &mut Reader<'_>, c: CompIdx, n: usize) -> Vec<Option<String>> {
    table_layout::valigns_written(
        layout_text(r, c, "valigns").as_deref(),
        layout_text(r, c, "valign").as_deref(),
        n,
    )
}

/// How many panels `c` has: its children, looked through those that stand
/// as theirs, but for blank text. A case not shown holds none, as what a
/// conditional shows is in its place (PLACEMENT-1.1, #5554); a `<feedback>`
/// is one box, shown or not.
fn num_panels(r: &mut Reader<'_>, c: CompIdx) -> usize {
    let doc = r.doc;
    (doc.children(c))
        .map(|child| match child {
            Child::Component(k) if doc.written_tag(k) == Some("feedback") => 1,
            Child::Component(k) if is_tag(doc, k, "case") && r.num(k, "active") != 1.0 => 0,
            Child::Component(k) if is(doc.component_type(k), TRANSPARENT) => num_panels(r, k),
            // A `<setup>` or a `<moduleAttributes>` has no view: no panel
            // (#5540).
            Child::Component(k) if is(doc.component_type(k), OMITTED) => 0,
            Child::Component(_) => 1,
            Child::Text(text) => usize::from(!text.trim().is_empty()),
        })
        .sum()
}

/// An `<sbsGroup>`'s layout: for as many panels as its widest
/// side-by-side has.
pub(crate) fn sbs_group_layout(r: &mut Reader<'_>, g: CompIdx) -> PanelLayout {
    let doc = r.doc;
    let n = child_components(doc, g)
        .into_iter()
        .filter(|&k| is_tag(doc, k, "sideBySide"))
        .map(|k| num_panels(r, k))
        .max()
        .unwrap_or(0);
    let specified_widths: Vec<Option<f64>> = written_widths(r, g, n)
        .into_iter()
        .map(Option::flatten)
        .collect();
    let specified_margins = written_margins(r, g).unwrap_or_else(|| vec![None, None]);
    let valigns = written_valigns(r, g, n)
        .into_iter()
        .map(|v| v.unwrap_or_else(|| "top".into()))
        .collect();
    let (widths, margins, gap_width) = fit_panels(n, &specified_widths, &specified_margins);
    PanelLayout {
        specified_widths,
        specified_margins,
        widths,
        margins,
        gap_width,
        valigns,
    }
}

/// A `<sideBySide>`'s layout: what it writes, else what the `<sbsGroup>`
/// it sits in gives.
pub(crate) fn side_by_side_layout(r: &mut Reader<'_>, c: CompIdx) -> PanelLayout {
    let doc = r.doc;
    let n = num_panels(r, c);
    let group = parent_of_type(doc, c, "sbsGroup").map(|g| sbs_group_layout(r, g));
    let specified_widths: Vec<Option<f64>> = written_widths(r, c, n)
        .into_iter()
        .enumerate()
        .map(|(i, w)| match w {
            Some(w) => w,
            None => group
                .as_ref()
                .and_then(|g| g.specified_widths.get(i).copied().flatten()),
        })
        .collect();
    let specified_margins = written_margins(r, c)
        .or_else(|| group.as_ref().map(|g| g.specified_margins.clone()))
        .unwrap_or_else(|| vec![None, None]);
    let valigns = written_valigns(r, c, n)
        .into_iter()
        .enumerate()
        .map(|(i, v)| {
            v.or_else(|| group.as_ref().and_then(|g| g.valigns.get(i).cloned()))
                .unwrap_or_else(|| "top".into())
        })
        .collect();
    let (widths, margins, gap_width) = fit_panels(n, &specified_widths, &specified_margins);
    PanelLayout {
        specified_widths,
        specified_margins,
        widths,
        margins,
        gap_width,
        valigns,
    }
}

/// An attribute read against a vocabulary, any case: the value, or
/// `fallback` when it is not one of the vocabulary's.
fn vocabulary(text: &str, values: &[&str], fallback: Option<&str>) -> Option<String> {
    let l = text.trim().to_lowercase();
    if values.contains(&l.as_str()) {
        Some(l)
    } else {
        fallback.map(str::to_string)
    }
}

/// The setting `name` of `c`, a tabular, a row, a column or a cell: as
/// written, or as the reference its attribute holds reads (#4032). None
/// where it is not written, or is no value of the vocabulary, which is
/// read as not written (DIAGNOSTICS-2.8).
fn own_setting(
    r: &mut Reader<'_>,
    c: Option<CompIdx>,
    name: &str,
    values: &[&str],
) -> Option<String> {
    vocabulary(&layout_text(r, c?, name)?, values, None)
}

/// The text layout attribute `name` of `c`, a tabular or a part of one, a
/// side-by-side or a group of them, holds: as written, or as the reference in it reads (#4032).
fn layout_text(r: &mut Reader<'_>, c: CompIdx, name: &str) -> Option<String> {
    let read = table_layout::read_prop(name)?;
    if r.kept_prop(c, read).is_some_and(|text| !text.is_nan()) {
        return Some(r.text(c, read));
    }
    r.doc.attr_through(c, name)
}

/// One `<column>`'s settings: each none when not written (or no value).
#[derive(Debug, Clone, Default)]
struct ColumnSpec {
    width: Option<Size>,
    halign: Option<String>,
    top_border: Option<String>,
    end_border: Option<String>,
}

impl ColumnSpec {
    fn json(&self) -> Value {
        json!({
            "width": self.width.map_or(Value::Null, size_json),
            "halign": self.halign,
            "topBorder": self.top_border,
            "endBorder": self.end_border,
        })
    }
}

fn column_layout(r: &mut Reader<'_>, col: CompIdx) -> ColumnSpec {
    let width = layout_text(r, col, "width").and_then(|w| parse_size(&w));
    let mut setting = |name: &str, values: &[&str]| own_setting(r, Some(col), name, values);
    ColumnSpec {
        width,
        halign: setting("halign", HALIGNS),
        top_border: setting("topBorder", BORDERS),
        end_border: setting("endBorder", BORDERS),
    }
}

/// The settings each column of tabular `t` takes from its `<column>`s, by
/// column (from 0): each `<column>` lands at its `colNum`, else one past
/// the one before it, and of two at one column the later wins a setting
/// both write (`tabular.column-placement`).
fn column_attributes(r: &mut Reader<'_>, t: CompIdx) -> Vec<ColumnSpec> {
    let doc = r.doc;
    let columns: Vec<CompIdx> = child_components(doc, t)
        .into_iter()
        .filter(|&k| is_tag(doc, k, "column"))
        .collect();
    let landed = table_layout::place_columns(
        columns
            .iter()
            .map(|&k| table_layout::col_num(layout_text(r, k, "colNum").as_deref())),
    );
    let mut out: Vec<ColumnSpec> = Vec::new();
    for (k, at) in columns.into_iter().zip(landed) {
        let Some(at) = at else { continue };
        if out.len() < at {
            out.resize(at, ColumnSpec::default());
        }
        let spec = column_layout(r, k);
        let to = &mut out[at - 1];
        to.width = spec.width.or(to.width);
        to.halign = spec.halign.or(to.halign.take());
        to.top_border = spec.top_border.or(to.top_border.take());
        to.end_border = spec.end_border.or(to.end_border.take());
    }
    out
}

/// How many columns a cell covers: its `colSpan` rounded, from 1 to 1000
/// (`tabular.num-columns`).
fn col_span_of(r: &mut Reader<'_>, cell: CompIdx) -> usize {
    table_layout::col_span(layout_text(r, cell, "colSpan").as_deref())
}

fn cells_of(doc: &Document, row: CompIdx) -> Vec<CompIdx> {
    child_components(doc, row)
        .into_iter()
        .filter(|&k| is_tag(doc, k, "cell"))
        .collect()
}

/// The column each cell of a row starts in, and how many columns the row
/// reaches.
fn row_columns(r: &mut Reader<'_>, row: CompIdx) -> (Vec<usize>, usize) {
    let mut starts = Vec::new();
    let mut next = 0;
    for cell in cells_of(r.doc, row) {
        starts.push(next);
        next += col_span_of(r, cell);
    }
    (starts, next)
}

/// A tabular's columns: the furthest column a `<column>` lands at or a
/// row reaches, whichever is more.
fn num_columns(r: &mut Reader<'_>, t: CompIdx) -> usize {
    let mut n = column_attributes(r, t).len();
    let doc = r.doc;
    for k in child_components(doc, t) {
        if is_tag(doc, k, "row") {
            n = n.max(row_columns(r, k).1);
        }
    }
    n
}

/// A tabular's column settings, one per column; none without a `<column>`.
fn column_specs(r: &mut Reader<'_>, t: CompIdx) -> Vec<ColumnSpec> {
    let doc = r.doc;
    let has_column = child_components(doc, t)
        .into_iter()
        .any(|k| is_tag(doc, k, "column"));
    if !has_column {
        return Vec::new();
    }
    let cols = column_attributes(r, t);
    let n = num_columns(r, t);
    (0..n)
        .map(|i| cols.get(i).cloned().unwrap_or_default())
        .collect()
}

/// What a tabular draws itself: its size, top border and columns, and how
/// it leads a list item.
pub(crate) fn tabular_props(r: &mut Reader<'_>, t: CompIdx) -> Vec<(&'static str, Value)> {
    let width = layout_text(r, t, "width")
        .and_then(|w| parse_size(&w))
        .unwrap_or(Size::percent(100.0));
    let height = layout_text(r, t, "height").and_then(|h| parse_size(&h));
    vec![
        ("width", size_json(width)),
        ("height", height.map_or(Value::Null, size_json)),
        (
            "topBorder",
            own_setting(r, Some(t), "topBorder", BORDERS)
                .unwrap_or_else(|| "none".into())
                .into(),
        ),
        // Its own alignment and borders, each as written or its default,
        // as the current core sends them, so the PreTeXt export writes
        // each on the element that set it (the cells carry them resolved).
        (
            "hAlign",
            own_setting(r, Some(t), "halign", HALIGNS)
                .unwrap_or_else(|| "start".into())
                .into(),
        ),
        (
            "vAlign",
            own_setting(r, Some(t), "valign", VALIGNS)
                .unwrap_or_else(|| "middle".into())
                .into(),
        ),
        (
            "startBorder",
            own_setting(r, Some(t), "startBorder", BORDERS)
                .unwrap_or_else(|| "none".into())
                .into(),
        ),
        (
            "bottomBorder",
            own_setting(r, Some(t), "bottomBorder", BORDERS)
                .unwrap_or_else(|| "none".into())
                .into(),
        ),
        (
            "endBorder",
            own_setting(r, Some(t), "endBorder", BORDERS)
                .unwrap_or_else(|| "none".into())
                .into(),
        ),
        ("numColumns", num_columns(r, t).into()),
        (
            "columnSpecs",
            column_specs(r, t).iter().map(ColumnSpec::json).collect(),
        ),
    ]
    .into_iter()
    .chain(list_item_lead(r, t))
    .collect()
}

/// A row's start border and vertical alignment: its own, else its
/// tabular's, else the default.
pub(crate) fn row_props(r: &mut Reader<'_>, row: CompIdx) -> Vec<(&'static str, Value)> {
    let doc = r.doc;
    let header = row_header(r, row);
    let t = parent_of_type(doc, row, "tabular");
    let mut setting = |name: &str, values: &[&str], fallback: &str| {
        own_setting(r, Some(row), name, values)
            .or_else(|| own_setting(r, t, name, values))
            .unwrap_or_else(|| fallback.into())
    };
    let valign = setting("valign", VALIGNS, "middle");
    vec![
        (
            "startBorder",
            setting("startBorder", BORDERS, "none").into(),
        ),
        // Its alignment and bottom border, its own else its tabular's, and
        // whether it is a header row, as the current core sends them.
        ("hAlign", setting("halign", HALIGNS, "start").into()),
        (
            "bottomBorder",
            setting("bottomBorder", BORDERS, "none").into(),
        ),
        ("header", header.into()),
        // The renderer's names: `vAlign`, and `center` for the middle.
        (
            "vAlign",
            (if valign == "middle" {
                "center".to_string()
            } else {
                valign
            })
            .into(),
        ),
    ]
}

/// Whether a row is a header row: as written, else its live flag, which a
/// `header` written as a reference makes (CORE-REQUESTS row 135).
fn row_header(r: &mut Reader<'_>, row: CompIdx) -> bool {
    match r.doc.attr_through(row, "header") {
        Some(h) => !h.trim().eq_ignore_ascii_case("false"),
        None => r.kept_prop(row, "headerFlag") == Some(1.0),
    }
}

/// A cell's settings, in PreTeXt's order: alignment from the cell, its
/// row, its column and the tabular; its bottom border from the cell, its
/// row and the tabular; its end border from the cell, the last column it
/// covers and the tabular.
pub(crate) fn cell_props(r: &mut Reader<'_>, cell: CompIdx) -> Vec<(&'static str, Value)> {
    let doc = r.doc;
    let prefilled = prefilled_text(r, cell);
    let row = parent_of_type(doc, cell, "row");
    let header = row.is_some_and(|row| row_header(r, row));
    let t = row.and_then(|r| parent_of_type(doc, r, "tabular"));
    let cols = t.map(|t| column_attributes(r, t)).unwrap_or_default();
    let col_span = col_span_of(r, cell);
    let column_index = row.and_then(|row| {
        let position = cells_of(doc, row).iter().position(|&k| k == cell)?;
        row_columns(r, row).0.get(position).copied()
    });
    let halign = own_setting(r, Some(cell), "halign", HALIGNS)
        .or_else(|| own_setting(r, row, "halign", HALIGNS))
        .or_else(|| column_index.and_then(|i| cols.get(i)?.halign.clone()))
        .or_else(|| own_setting(r, t, "halign", HALIGNS))
        .unwrap_or_else(|| "start".into());
    let bottom_border = own_setting(r, Some(cell), "bottomBorder", BORDERS)
        .or_else(|| own_setting(r, row, "bottomBorder", BORDERS))
        .or_else(|| own_setting(r, t, "bottomBorder", BORDERS))
        .unwrap_or_else(|| "none".into());
    let last = column_index.map(|i| i + col_span - 1);
    let end_border = own_setting(r, Some(cell), "endBorder", BORDERS)
        .or_else(|| last.and_then(|i| cols.get(i)?.end_border.clone()))
        .or_else(|| own_setting(r, t, "endBorder", BORDERS))
        .unwrap_or_else(|| "none".into());
    vec![
        ("bottomBorder", bottom_border.into()),
        ("endBorder", end_border.into()),
        ("colspan", col_span.into()),
        // The column it starts in, for the side padding its renderer
        // shrinks with its columns' width; none outside a row.
        ("columnIndex", column_index.map_or(Value::Null, Value::from)),
        ("hAlign", halign.into()),
        ("header", header.into()),
    ]
    .into_iter()
    .chain(prefilled)
    .collect()
}

/// The text a cell holding nothing, or white space alone, is prefilled with
/// (tabular.cell-prefill): its `prefill`, the text its references show, as
/// the current core's `text`: an exporter prints it in the cell's place.
fn prefilled_text(r: &mut Reader<'_>, cell: CompIdx) -> Option<(&'static str, Value)> {
    let blank =
        |child| matches!(child, Child::Text(text) if text.chars().all(|c| c.is_ascii_whitespace()));
    if !r.doc.children(cell).all(blank) {
        return None;
    }
    if let Some(text) = r.doc.attr_text(cell, "prefill") {
        return Some(("text", text.into()));
    }
    prop_cell(r.doc, cell, "prefillText")?;
    let text = r.text(cell, "prefillText");
    (!text.is_empty()).then(|| ("text", text.into()))
}

/// A side-by-side's widths, margins, gap and alignments, and how it leads
/// a list item.
pub(crate) fn side_by_side_props(r: &mut Reader<'_>, c: CompIdx) -> Vec<(&'static str, Value)> {
    let l = planned_layout(r, c).unwrap_or_else(|| side_by_side_layout(r, c));
    let mut props = vec![
        ("widths", l.widths.into()),
        ("margins", l.margins.into()),
        ("gapWidth", l.gap_width.into()),
        ("valigns", l.valigns.into()),
    ];
    props.extend(list_item_lead(r, c));
    props
}

/// A side-by-side's layout as its planner made it, one width a panel: the
/// layout written with a reference follows it there (ATTRIBUTES-1.3,
/// #3010), and one written as literal text is the same as
/// [`side_by_side_layout`] resolves. None where it planned none (its panels
/// not counted at compile).
fn planned_layout(r: &mut Reader<'_>, c: CompIdx) -> Option<PanelLayout> {
    let doc = r.doc;
    let n = num_panels(r, c);
    let width_cells = doc.prop_cells(c, "widths")?;
    if n == 0 || width_cells.len() != n {
        return None;
    }
    let widths: Vec<f64> = width_cells.into_iter().map(|cell| r.cell(cell)).collect();
    if widths.iter().any(|w| w.is_nan()) {
        return None;
    }
    let margins: Vec<f64> = doc
        .prop_cells(c, "margins")?
        .into_iter()
        .map(|cell| r.cell(cell))
        .collect();
    let gap_width = r.cell(prop_cell(doc, c, "gapWidth")?);
    let valigns = doc
        .prop_cells(c, "vAligns")?
        .into_iter()
        .map(|cell| {
            r.cell(cell);
            doc.text_value(cell)
        })
        .collect();
    Some(PanelLayout {
        specified_widths: Vec::new(),
        specified_margins: Vec::new(),
        widths,
        margins,
        gap_width,
        valigns,
    })
}

/// Whether a block leads a list item, drawn beside the item's number
/// (`renderInlineForListItem`), and where it asks the number to sit
/// (`listItemInlineAlignment`: `flex-start`, `baseline` or `none`), as
/// `document/list_items.rs` works them out.
pub(crate) fn list_item_lead(r: &mut Reader<'_>, c: CompIdx) -> [(&'static str, Value); 2] {
    use crate::components::ListItemRole as Role;
    let doc = r.doc;
    // What is hidden before it in the item decides whether it leads it.
    let mut up = doc.parent(c);
    while let Some(p) = up {
        let role = doc.component_type(p).def().list_item;
        if role == Some(Role::Item) || role == Some(Role::Section) && doc.is_list_item(p) {
            super::elements::follow_lead(r, p);
            break;
        }
        up = doc.parent(p);
    }
    [
        (
            "renderInlineForListItem",
            doc.renders_inline_for_list_item(c).into(),
        ),
        (
            "listItemInlineAlignment",
            doc.list_item_inline_alignment(c).into(),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_read_as_written() {
        assert_eq!(parse_size("40%"), Some(Size::percent(40.0)));
        let em = parse_size(" 2 em").map(|s| (s.size, s.em));
        assert_eq!(em, Some((32.0, Some(2.0))));
        assert_eq!(
            parse_size("1in").map(|s| (s.size, s.is_absolute)),
            Some((96.0, true))
        );
        assert_eq!(parse_size("wide"), None);
        assert_eq!(parse_size("1.2.3"), None);
    }

    #[test]
    fn panels_share_what_is_left() {
        let (w, m, g) = fit_panels(2, &[Some(30.0), None], &[None, None]);
        assert_eq!((w, m, g), (vec![30.0, 70.0], vec![0.0, 0.0], 0.0));
        let (w, m, g) = fit_panels(2, &[Some(30.0), Some(30.0)], &[Some(5.0), Some(5.0)]);
        assert_eq!((w, m, g), (vec![30.0, 30.0], vec![5.0, 5.0], 20.0));
    }
}

/// A 1-based place as an author writes it, a number or a column's
/// letters (`B`, `AA`), as a 0-based index; none when not written or no
/// place (the current core's `normalizeIndex`).
fn place_index(text: Option<String>) -> Option<i64> {
    let text = text?;
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    if let Ok(n) = text.parse::<f64>() {
        return (n.is_finite() && n.fract() == 0.0).then(|| n as i64 - 1);
    }
    if !text.chars().all(|ch| ch.is_ascii_alphabetic()) {
        return None;
    }
    let n = text.to_ascii_uppercase().bytes().fold(0i64, |n, b| {
        n.saturating_mul(26).saturating_add((b - b'A' + 1) as i64)
    });
    Some(n - 1)
}

/// The component children of `c`, looked through those that stand as
/// their children, but not through a `<cellBlock>`, which places what it
/// holds from its own place.
fn grid_children(doc: &Document, c: CompIdx) -> Vec<CompIdx> {
    let mut out = Vec::new();
    for child in doc.children(c) {
        if let Child::Component(k) = child {
            if is(doc.component_type(k), TRANSPARENT) && !is_tag(doc, k, "cellBlock") {
                out.extend(grid_children(doc, k));
            } else {
                out.push(k);
            }
        }
    }
    out
}

/// Where a spreadsheet's cells land: each cell with its 0-based row and
/// column, by the current core's rule (`determineCellMapping`): a cell
/// after the one before it, a row below the one before it, a column
/// right of the one before it, a cell block at its own place, each moved
/// by its `rowNum` and `colNum`. A later cell in a place takes it.
#[derive(Default)]
struct Grid {
    at: std::collections::BTreeMap<(i64, i64), CompIdx>,
    max_row: i64,
    max_col: i64,
}

impl Grid {
    fn put(&mut self, cell: CompIdx, row: i64, col: i64) {
        if !(0..MAX_GRID).contains(&row) || !(0..MAX_GRID).contains(&col) {
            return;
        }
        self.at.insert((row, col), cell);
        self.max_row = self.max_row.max(row);
        self.max_col = self.max_col.max(col);
    }

    /// Place `children`, offset to `(row0, col0)`; the furthest column
    /// placed.
    fn place(&mut self, doc: &Document, children: &[CompIdx], row0: i64, col0: i64) -> i64 {
        let (mut next_row, mut next_col, mut next_col_bare) = (row0, col0, col0);
        let (mut next_row_comp, mut next_col_comp) = (row0, col0);
        let mut max_col = col0;
        let place = |k: CompIdx, name: &str| place_index(doc.attr_through(k, name));
        for &k in children {
            if is_tag(doc, k, "cell") {
                let (row, col) = match (place(k, "rowNum"), place(k, "colNum")) {
                    (None, None) => (next_row, next_col_bare),
                    (None, Some(c)) => (next_row, c + col0),
                    (Some(r), None) => (r + row0, next_col),
                    (Some(r), Some(c)) => (r + row0, c + col0),
                };
                self.put(k, row, col);
                max_col = max_col.max(col);
                next_row = row;
                next_col = col;
                next_col_bare = col + 1;
            } else if is_tag(doc, k, "row") {
                let row = place(k, "rowNum").map_or(next_row_comp, |r| r + row0);
                let mut col_next = col0;
                for cell in grid_children(doc, k) {
                    if !is_tag(doc, cell, "cell") {
                        continue;
                    }
                    let col = place(cell, "colNum").map_or(col_next, |c| c + col0);
                    self.put(cell, row, col);
                    max_col = max_col.max(col);
                    col_next = col + 1;
                }
                next_row_comp = row + 1;
                next_row = row + 1;
                next_col = col0;
                next_col_bare = col0;
            } else if is_tag(doc, k, "column") {
                let col = place(k, "colNum").map_or(next_col_comp, |c| c + col0);
                let mut row_next = row0;
                for cell in grid_children(doc, k) {
                    if !is_tag(doc, cell, "cell") {
                        continue;
                    }
                    let row = place(cell, "rowNum").map_or(row_next, |r| r + row0);
                    self.put(cell, row, col);
                    max_col = max_col.max(col);
                    row_next = row + 1;
                }
                next_col_comp = col + 1;
                next_row = row0;
                next_col = col + 1;
                next_col_bare = next_col;
            } else if is_tag(doc, k, "cellBlock") {
                let (row, col) = match (place(k, "rowNum"), place(k, "colNum")) {
                    (None, None) => (next_row, next_col_bare),
                    (None, Some(c)) => (next_row, c + col0),
                    (Some(r), None) => (r + row0, next_col),
                    (Some(r), Some(c)) => (r + row0, c + col0),
                };
                let inner = grid_children(doc, k);
                let furthest = self.place(doc, &inner, row, col);
                max_col = max_col.max(furthest);
                next_row = row;
                next_col = col;
                next_col_bare = furthest + 1;
            }
        }
        max_col
    }
}

/// Whether a reader can't type into `cell` of spreadsheet `sheet` for what
/// is written on it or around it inside the spreadsheet: `fixed` or
/// `disabled` on the cell, or on the `<row>`, `<column>` or `<cellBlock>`
/// it is written in (spreadsheet.reader-edits).
fn held_in_sheet(doc: &Document, cell: CompIdx, sheet: CompIdx) -> bool {
    let mut k = Some(cell);
    while let Some(c) = k {
        if c == sheet {
            return false;
        }
        // A clone in an extend is fixed as its original is; a disabled
        // one is drawn so too, as the current core's `readOnly` is.
        if ["fixed", "disabled"].iter().any(|a| {
            doc.attr_through(c, a)
                .is_some_and(|t| !t.trim().eq_ignore_ascii_case("false"))
        }) {
            return true;
        }
        k = doc.parent(c);
    }
    false
}

/// The furthest row or column a spreadsheet places a cell at, as the
/// current core bounds a tabular's columns (`table_layout::MAX_COLUMNS`).
const MAX_GRID: i64 = 1000;

/// A list of 1-based numbers as written (`hiddenRows="1 2"`).
fn number_list(text: Option<String>) -> Vec<Value> {
    text.unwrap_or_default()
        .split(|ch: char| ch.is_whitespace() || ch == ',')
        .filter_map(|t| t.trim().parse::<f64>().ok())
        .filter(|n| n.is_finite())
        .map(Value::from)
        .collect()
}

/// The texts of the places of spreadsheet `s`, by row: those of its own
/// grid, or its referent's for an extend that shares it (ADR 0134). In an
/// extend that writes rows of its own, a cell it shares shows its formula's
/// value in the source (spreadsheet.extend, #4026).
fn sheet_texts(r: &mut Reader<'_>, s: CompIdx, depth: u32) -> Vec<Vec<String>> {
    let doc = r.doc;
    let (mut at, mut own) = (s, None);
    for _ in 0..16 {
        own = kept_child(doc, at, "_spreadsheetGrid");
        match doc.referent(at) {
            Some(of) if own.is_none() => at = of,
            _ => break,
        }
    }
    let Some(sheet) = own else { return Vec::new() };
    let mut texts: Vec<Vec<String>> = Vec::new();
    let mut shared = Vec::new();
    for (i, row) in (children_of_type(doc, sheet, "_spreadsheetRow").into_iter()).enumerate() {
        let places = children_of_type(doc, row, "_spreadsheetPlace").into_iter();
        let row = places.enumerate().map(|(j, p)| {
            let text: String = r.text(p, "text").trim().into();
            if doc.components.shared_places.contains(&p) && text.starts_with('=') {
                shared.push((i, j));
            }
            text
        });
        texts.push(row.collect());
    }
    if let (false, Some(source), true) = (shared.is_empty(), doc.referent(at), depth < 16) {
        let rows: Vec<String> = (sheet_texts(r, source, depth + 1).iter())
            .map(|t| t.join("\u{1f}"))
            .collect();
        let packed = rows.join("\u{1e}");
        for (i, j) in shared {
            texts[i][j] = crate::program::formula::evaluated(&packed, i, j);
        }
    }
    texts
}

/// What the current core sends a spreadsheet's renderer: its cells' text,
/// row by row, at least `minNumRows` by `minNumColumns` (4 by 4 unless
/// written); which cells are in a header row; its headers, hidden rows
/// and columns, and its `<column>`s' widths, all as written.
pub(crate) fn spreadsheet_props(r: &mut Reader<'_>, s: CompIdx) -> Vec<(&'static str, Value)> {
    let doc = r.doc;
    let mut grid = Grid::default();
    let children = grid_children(doc, s);
    grid.place(doc, &children, 0, 0);
    // Its `<column>`s' widths, at the columns their cells land at.
    let mut widths: Vec<Value> = Vec::new();
    let mut next = 0;
    for k in &children {
        if !is_tag(doc, *k, "column") {
            continue;
        }
        let col = place_index(doc.attr_through(*k, "colNum")).unwrap_or(next);
        next = col + 1;
        if !(0..MAX_GRID).contains(&col) {
            continue;
        }
        let col = col as usize;
        if widths.len() <= col {
            widths.resize(col + 1, Value::Null);
        }
        if let Some(size) = layout_text(r, *k, "width")
            .and_then(|w| parse_size(&w))
            .filter(|w| w.size > 0.0)
        {
            // Its grid takes a number of pixels, an em's at the font size a
            // page starts with.
            widths[col] = size_json(Size { em: None, ..size });
        }
    }
    // Its size and each place's text are the core's (ADR 0134): a place
    // a `<cell>` lands at shows that cell's text, any other what a
    // reader typed there.
    let count = |r: &mut Reader<'_>, name: &str| {
        let n = r.num(s, name);
        if n.is_finite() && n > 0.0 {
            (n as usize).min(MAX_GRID as usize)
        } else {
            0
        }
    };
    let num_rows = count(r, "numRows");
    let num_cols = count(r, "numColumns");
    let mut cells = vec![vec![Value::from(""); num_cols]; num_rows];
    let mut in_header = vec![vec![Value::Bool(false); num_cols]; num_rows];
    // A fixed spreadsheet fixes every cell, a written one or not.
    let all_fixed = r.bool(s, "fixed");
    let mut fixed = vec![vec![Value::Bool(all_fixed); num_cols]; num_rows];
    for (to, from) in cells.iter_mut().zip(sheet_texts(r, s, 0)) {
        for (to, from) in to.iter_mut().zip(from) {
            *to = from.into();
        }
    }
    for (&(row, col), &cell) in &grid.at {
        let (row, col) = (row as usize, col as usize);
        if row >= num_rows || col >= num_cols {
            continue;
        }
        // Its row's header and its own `fixed` or `disabled`, as written
        // or as a reference makes them now (CORE-REQUESTS row 135).
        in_header[row][col] = parent_of_type(doc, cell, "row")
            .is_some_and(|row| row_header(r, row))
            .into();
        fixed[row][col] = (held_in_sheet(doc, cell, s)
            || all_fixed
            || r.kept_prop(cell, "fixed") == Some(1.0)
            || r.kept_prop(cell, "disabled") == Some(1.0))
        .into();
    }
    // How many rows and columns stay in view as it scrolls: a whole
    // number, 0 or more, 0 unless written (the current core's integer,
    // clamped).
    let pinned = |r: &mut Reader<'_>, name: &str| {
        let n = r.num(s, name);
        if n.is_finite() {
            n.max(0.0) as usize
        } else {
            0
        }
    };
    // As tall as written, else 40px and 23px a row, as the current core's
    // `Spreadsheet.js` sizes it.
    let height = doc
        .attr_through(s, "height")
        .and_then(|h| parse_size(&h))
        .unwrap_or(Size::pixels(40.0 + 23.0 * num_rows as f64));
    vec![
        (
            "cells",
            cells
                .into_iter()
                .map(Value::from)
                .collect::<Vec<_>>()
                .into(),
        ),
        (
            "cellsInHeader",
            in_header
                .into_iter()
                .map(Value::from)
                .collect::<Vec<_>>()
                .into(),
        ),
        (
            "cellsFixed",
            fixed
                .into_iter()
                .map(Value::from)
                .collect::<Vec<_>>()
                .into(),
        ),
        (
            "width",
            size_json(
                doc.attr_through(s, "width")
                    .and_then(|w| parse_size(&w))
                    .unwrap_or(Size::percent(100.0)),
            ),
        ),
        ("height", size_json(height)),
        ("fixedRowsTop", pinned(r, "fixedRowsTop").into()),
        ("fixedColumnsLeft", pinned(r, "fixedColumnsLeft").into()),
        ("columnHeaders", r.bool(s, "columnHeaders").into()),
        ("disabled", r.bool(s, "disabled").into()),
        ("fixed", r.bool(s, "fixed").into()),
        ("rowHeaders", r.bool(s, "rowHeaders").into()),
        (
            "hiddenRows",
            number_list(doc.attr_through(s, "hiddenRows")).into(),
        ),
        (
            "hiddenColumns",
            number_list(doc.attr_through(s, "hiddenColumns")).into(),
        ),
        ("columnWidths", widths.into()),
    ]
}
