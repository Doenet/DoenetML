//! The layout of a `<sideBySide>`, an `<sbsGroup>` and a `<tabular>`,
//! resolved from their literal attributes (ADR 0089): presentation, not
//! state, as the current core's state variables resolve it (`SideBySide.js`,
//! `Tabular.js`, `Row.js`, `Cell.js`, `Col.js`). The bridge's `layout.ts`,
//! ported.

use serde_json::{Value, json};

use crate::document::{Child, CompIdx, Document};

use super::kinds::{TRANSPARENT, is};
use super::read::{children_of_type, flag, is_tag, kept_child, prop_cell};

/// A size as written: a number, and whether its unit is absolute.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Size {
    size: f64,
    is_absolute: bool,
}

impl Size {
    fn json(self) -> Value {
        json!({ "size": self.size, "isAbsolute": self.is_absolute })
    }
}

/// Each unit's size in pixels, or in percent for `%` and `em`.
fn unit(u: &str) -> f64 {
    match u {
        "em" => 100.0,
        "in" | "inch" | "inches" => 96.0,
        "pt" => 1.333_333_333_333,
        "mm" | "millimeter" | "millimeters" => 3.779_529_6,
        "cm" | "centimeter" | "centimeters" => 37.795_296,
        _ => 1.0,
    }
}

/// A size as written (`40%`, `2em`, `100px`, `100`), or none. Any unit but
/// `%` and `em` is absolute.
pub(crate) fn parse_size(text: &str) -> Option<Size> {
    let t = text.trim();
    let digits = t
        .strip_prefix('-')
        .map_or(t, |rest| rest)
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .count();
    let start = usize::from(t.starts_with('-'));
    if digits == 0 {
        return None;
    }
    let number = &t[..start + digits];
    let value: f64 = number.parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    let u = t[start + digits..].trim();
    Some(Size {
        size: unit(u) * value,
        is_absolute: !(u == "%" || u == "em"),
    })
}

/// The sizes a list attribute writes, one per word.
fn size_list(text: &str) -> Vec<Option<Size>> {
    text.split_whitespace().map(parse_size).collect()
}

/// A size's number, or none for none or a non-finite one.
fn size_number(size: Option<Size>) -> Option<f64> {
    size.map(|s| s.size).filter(|s| s.is_finite())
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

use crate::components::containers::table_layout::{self, BORDERS, HALIGNS, VALIGNS};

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

/// The panels' widths, margins and gap, from those given: what is left of
/// 100% goes to the widths not given, else to the margins not given, else
/// between the panels; more than 100% is scaled to fit.
fn fit_panels(
    n: usize,
    specified_widths: &[Option<f64>],
    specified_margins: &[Option<f64>],
) -> (Vec<f64>, Vec<f64>, f64) {
    let mut widths: Vec<Option<f64>> = specified_widths.iter().take(n).copied().collect();
    widths.resize(n, None);
    let mut margins = [
        specified_margins.first().copied().flatten(),
        specified_margins.get(1).copied().flatten(),
    ];
    let mut gap = 0.0;
    let total_width: f64 = widths.iter().flatten().sum();
    let widths_undefined = widths.iter().filter(|w| w.is_none()).count();
    let total_margin: f64 = margins.iter().flatten().sum::<f64>() * n as f64;
    let margins_undefined = margins.iter().filter(|m| m.is_none()).count();
    let total = total_width + total_margin;
    if total >= 100.0 {
        let scale = 100.0 / total;
        for w in &mut widths {
            *w = Some(w.map_or(0.0, |w| w * scale));
        }
        for m in &mut margins {
            *m = Some(m.map_or(0.0, |m| m * scale));
        }
    } else if widths_undefined > 0 {
        let each = (100.0 - total) / widths_undefined as f64;
        for w in &mut widths {
            w.get_or_insert(each);
        }
        for m in &mut margins {
            m.get_or_insert(0.0);
        }
    } else if margins_undefined > 0 {
        let each = (100.0 - total) / (margins_undefined * n) as f64;
        for m in &mut margins {
            m.get_or_insert(each);
        }
    } else if n > 1 {
        gap = (100.0 - total) / (n - 1) as f64;
    } else if n == 1 {
        margins[1] = Some(100.0 - (margins[0].unwrap_or(0.0) + widths[0].unwrap_or(0.0)));
    }
    (
        widths.into_iter().map(|w| w.unwrap_or(0.0)).collect(),
        margins.into_iter().map(|m| m.unwrap_or(0.0)).collect(),
        gap,
    )
}

/// The widths an element writes for `n` panels: `widths`, one each, the
/// rest not given (`None` outside, unwritten); else `width`, the same for
/// each; else none.
fn written_widths(doc: &Document, c: CompIdx, n: usize) -> Vec<Option<Option<f64>>> {
    if let Some(widths) = doc.attr_through(c, "widths") {
        let sizes = size_list(&widths);
        return (0..n)
            .map(|i| sizes.get(i).map(|s| size_number(*s)))
            .collect();
    }
    if let Some(width) = doc.attr_through(c, "width") {
        let size = size_number(parse_size(&width));
        return vec![Some(size); n];
    }
    vec![None; n]
}

/// The two margins an element writes: one for both sides, or the first
/// two; none when it writes no `margins`.
fn written_margins(doc: &Document, c: CompIdx) -> Option<Vec<Option<f64>>> {
    let margins = doc.attr_through(c, "margins")?;
    let sizes = size_list(&margins);
    Some(match sizes.as_slice() {
        [] => vec![None, None],
        [one] => vec![size_number(*one); 2],
        [a, b, ..] => vec![size_number(*a), size_number(*b)],
    })
}

/// The alignments an element writes for `n` panels, as `written_widths`;
/// a value that is no alignment is `top`.
fn written_valigns(doc: &Document, c: CompIdx, n: usize) -> Vec<Option<String>> {
    let valid = |v: &str| {
        let l = v.trim().to_lowercase();
        if VALIGNS.contains(&l.as_str()) {
            l
        } else {
            "top".into()
        }
    };
    if let Some(valigns) = doc.attr_through(c, "valigns") {
        let words: Vec<&str> = valigns.split_whitespace().collect();
        return (0..n).map(|i| words.get(i).map(|w| valid(w))).collect();
    }
    if let Some(valign) = doc.attr_through(c, "valign") {
        return vec![Some(valid(&valign)); n];
    }
    vec![None; n]
}

fn num_panels(doc: &Document, c: CompIdx) -> usize {
    child_components(doc, c).len()
}

/// An `<sbsGroup>`'s layout: for as many panels as its widest
/// side-by-side has.
pub(crate) fn sbs_group_layout(doc: &Document, g: CompIdx) -> PanelLayout {
    let n = child_components(doc, g)
        .into_iter()
        .filter(|&k| is_tag(doc, k, "sideBySide"))
        .map(|k| num_panels(doc, k))
        .max()
        .unwrap_or(0);
    let specified_widths: Vec<Option<f64>> = written_widths(doc, g, n)
        .into_iter()
        .map(Option::flatten)
        .collect();
    let specified_margins = written_margins(doc, g).unwrap_or_else(|| vec![None, None]);
    let valigns = written_valigns(doc, g, n)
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
pub(crate) fn side_by_side_layout(doc: &Document, c: CompIdx) -> PanelLayout {
    let n = num_panels(doc, c);
    let group = parent_of_type(doc, c, "sbsGroup").map(|g| sbs_group_layout(doc, g));
    let specified_widths: Vec<Option<f64>> = written_widths(doc, c, n)
        .into_iter()
        .enumerate()
        .map(|(i, w)| match w {
            Some(w) => w,
            None => group
                .as_ref()
                .and_then(|g| g.specified_widths.get(i).copied().flatten()),
        })
        .collect();
    let specified_margins = written_margins(doc, c)
        .or_else(|| group.as_ref().map(|g| g.specified_margins.clone()))
        .unwrap_or_else(|| vec![None, None]);
    let valigns = written_valigns(doc, c, n)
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

/// A tabular's setting, as written and valid, or none.
fn tabular_setting(
    doc: &Document,
    t: Option<CompIdx>,
    name: &str,
    values: &[&str],
) -> Option<String> {
    vocabulary(&doc.attr_through(t?, name)?, values, None)
}

/// A row's or a cell's setting as written and valid, or none: one that is
/// no value of the vocabulary is read as not written (DIAGNOSTICS-2.8).
fn own_setting(
    doc: &Document,
    c: Option<CompIdx>,
    name: &str,
    values: &[&str],
    _default: &str,
) -> Option<String> {
    vocabulary(&doc.attr_through(c?, name)?, values, None)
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
            "width": self.width.map_or(Value::Null, Size::json),
            "halign": self.halign,
            "topBorder": self.top_border,
            "endBorder": self.end_border,
        })
    }
}

fn column_layout(doc: &Document, col: CompIdx) -> ColumnSpec {
    let setting = |name: &str, values: &[&str]| {
        doc.attr_through(col, name)
            .and_then(|t| vocabulary(&t, values, None))
    };
    ColumnSpec {
        width: doc.attr_through(col, "width").and_then(|w| parse_size(&w)),
        halign: setting("halign", HALIGNS),
        top_border: setting("topBorder", BORDERS),
        end_border: setting("endBorder", BORDERS),
    }
}

/// The settings each column of tabular `t` takes from its `<column>`s, by
/// column (from 0): each `<column>` lands at its `colNum`, else one past
/// the one before it, and of two at one column the later wins a setting
/// both write (`tabular.column-placement`).
fn column_attributes(doc: &Document, t: CompIdx) -> Vec<ColumnSpec> {
    let columns: Vec<CompIdx> = child_components(doc, t)
        .into_iter()
        .filter(|&k| is_tag(doc, k, "column"))
        .collect();
    let landed = table_layout::place_columns(
        columns
            .iter()
            .map(|&k| table_layout::col_num(doc.attr_through(k, "colNum").as_deref())),
    );
    let mut out: Vec<ColumnSpec> = Vec::new();
    for (k, at) in columns.into_iter().zip(landed) {
        let Some(at) = at else { continue };
        if out.len() < at {
            out.resize(at, ColumnSpec::default());
        }
        let spec = column_layout(doc, k);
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
fn col_span_of(doc: &Document, cell: CompIdx) -> usize {
    table_layout::col_span(doc.attr_through(cell, "colSpan").as_deref())
}

fn cells_of(doc: &Document, row: CompIdx) -> Vec<CompIdx> {
    child_components(doc, row)
        .into_iter()
        .filter(|&k| is_tag(doc, k, "cell"))
        .collect()
}

/// The column each cell of a row starts in, and how many columns the row
/// reaches.
fn row_columns(doc: &Document, row: CompIdx) -> (Vec<usize>, usize) {
    let mut starts = Vec::new();
    let mut next = 0;
    for cell in cells_of(doc, row) {
        starts.push(next);
        next += col_span_of(doc, cell);
    }
    (starts, next)
}

/// A tabular's columns: the furthest column a `<column>` lands at or a
/// row reaches, whichever is more.
fn num_columns(doc: &Document, t: CompIdx) -> usize {
    let mut n = column_attributes(doc, t).len();
    for k in child_components(doc, t) {
        if is_tag(doc, k, "row") {
            n = n.max(row_columns(doc, k).1);
        }
    }
    n
}

/// A tabular's column settings, one per column; none without a `<column>`.
fn column_specs(doc: &Document, t: CompIdx) -> Vec<ColumnSpec> {
    let has_column = child_components(doc, t)
        .into_iter()
        .any(|k| is_tag(doc, k, "column"));
    if !has_column {
        return Vec::new();
    }
    let cols = column_attributes(doc, t);
    let n = num_columns(doc, t);
    (0..n)
        .map(|i| cols.get(i).cloned().unwrap_or_default())
        .collect()
}

/// What a tabular draws itself: its size, top border and columns, and how
/// it leads a list item.
pub(crate) fn tabular_props(doc: &Document, t: CompIdx) -> Vec<(&'static str, Value)> {
    let width = doc
        .attr_through(t, "width")
        .and_then(|w| parse_size(&w))
        .unwrap_or(Size {
            size: 100.0,
            is_absolute: false,
        });
    let height = doc.attr_through(t, "height").and_then(|h| parse_size(&h));
    vec![
        ("width", width.json()),
        ("height", height.map_or(Value::Null, Size::json)),
        (
            "topBorder",
            tabular_setting(doc, Some(t), "topBorder", BORDERS)
                .unwrap_or_else(|| "none".into())
                .into(),
        ),
        // Its own alignment and borders, each as written or its default,
        // as the current core sends them, so the PreTeXt export writes
        // each on the element that set it (the cells carry them resolved).
        (
            "hAlign",
            tabular_setting(doc, Some(t), "halign", HALIGNS)
                .unwrap_or_else(|| "start".into())
                .into(),
        ),
        (
            "vAlign",
            tabular_setting(doc, Some(t), "valign", VALIGNS)
                .unwrap_or_else(|| "middle".into())
                .into(),
        ),
        (
            "startBorder",
            tabular_setting(doc, Some(t), "startBorder", BORDERS)
                .unwrap_or_else(|| "none".into())
                .into(),
        ),
        (
            "bottomBorder",
            tabular_setting(doc, Some(t), "bottomBorder", BORDERS)
                .unwrap_or_else(|| "none".into())
                .into(),
        ),
        (
            "endBorder",
            tabular_setting(doc, Some(t), "endBorder", BORDERS)
                .unwrap_or_else(|| "none".into())
                .into(),
        ),
        ("numColumns", num_columns(doc, t).into()),
        (
            "columnSpecs",
            column_specs(doc, t).iter().map(ColumnSpec::json).collect(),
        ),
    ]
    .into_iter()
    .chain(list_item_lead(doc, t))
    .collect()
}

/// A row's start border and vertical alignment: its own, else its
/// tabular's, else the default.
pub(crate) fn row_props(
    r: &mut super::read::Reader<'_>,
    row: CompIdx,
) -> Vec<(&'static str, Value)> {
    let doc = r.doc;
    let header = row_header(r, row);
    let t = parent_of_type(doc, row, "tabular");
    let setting = |name: &str, values: &[&str], fallback: &str| {
        own_setting(doc, Some(row), name, values, fallback)
            .or_else(|| tabular_setting(doc, t, name, values))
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
fn row_header(r: &mut super::read::Reader<'_>, row: CompIdx) -> bool {
    match r.doc.attr_through(row, "header") {
        Some(h) => !h.trim().eq_ignore_ascii_case("false"),
        None => r.prop_cell(row, "headerFlag").is_some() && r.bool(row, "headerFlag"),
    }
}

/// A cell's settings, in PreTeXt's order: alignment from the cell, its
/// row, its column and the tabular; its bottom border from the cell, its
/// row and the tabular; its end border from the cell, the last column it
/// covers and the tabular.
pub(crate) fn cell_props(
    r: &mut super::read::Reader<'_>,
    cell: CompIdx,
) -> Vec<(&'static str, Value)> {
    let doc = r.doc;
    let prefilled = prefilled_text(r, cell);
    let row = parent_of_type(doc, cell, "row");
    let header = row.is_some_and(|row| row_header(r, row));
    let t = row.and_then(|r| parent_of_type(doc, r, "tabular"));
    let cols = t.map(|t| column_attributes(doc, t)).unwrap_or_default();
    let col_span = col_span_of(doc, cell);
    let column_index = row.and_then(|r| {
        let position = cells_of(doc, r).iter().position(|&k| k == cell)?;
        row_columns(doc, r).0.get(position).copied()
    });
    let halign = own_setting(doc, Some(cell), "halign", HALIGNS, "start")
        .or_else(|| own_setting(doc, row, "halign", HALIGNS, "start"))
        .or_else(|| column_index.and_then(|i| cols.get(i)?.halign.clone()))
        .or_else(|| tabular_setting(doc, t, "halign", HALIGNS))
        .unwrap_or_else(|| "start".into());
    let bottom_border = own_setting(doc, Some(cell), "bottomBorder", BORDERS, "none")
        .or_else(|| own_setting(doc, row, "bottomBorder", BORDERS, "none"))
        .or_else(|| tabular_setting(doc, t, "bottomBorder", BORDERS))
        .unwrap_or_else(|| "none".into());
    let last = column_index.map(|i| i + col_span - 1);
    let end_border = own_setting(doc, Some(cell), "endBorder", BORDERS, "none")
        .or_else(|| last.and_then(|i| cols.get(i)?.end_border.clone()))
        .or_else(|| tabular_setting(doc, t, "endBorder", BORDERS))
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

/// The text a cell with no children of its own is prefilled with (its
/// `prefill`, the text its references show), as the current core's
/// `text`: an exporter prints it in the cell's place.
fn prefilled_text(r: &mut super::read::Reader<'_>, cell: CompIdx) -> Option<(&'static str, Value)> {
    if r.doc.children(cell).next().is_some() {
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
pub(crate) fn side_by_side_props(doc: &Document, c: CompIdx) -> Vec<(&'static str, Value)> {
    let l = side_by_side_layout(doc, c);
    let mut props = vec![
        ("widths", l.widths.into()),
        ("margins", l.margins.into()),
        ("gapWidth", l.gap_width.into()),
        ("valigns", l.valigns.into()),
    ];
    props.extend(list_item_lead(doc, c));
    props
}

/// Whether a block leads a list item, drawn beside the item's number
/// (`renderInlineForListItem`), and where it asks the number to sit
/// (`listItemInlineAlignment`: `flex-start`, `baseline` or `none`), as
/// `document/list_items.rs` works them out.
pub(crate) fn list_item_lead(doc: &Document, c: CompIdx) -> [(&'static str, Value); 2] {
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
        assert_eq!(
            parse_size("40%"),
            Some(Size {
                size: 40.0,
                is_absolute: false
            })
        );
        assert_eq!(parse_size(" 2 em").map(|s| s.size), Some(200.0));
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

/// What the current core sends a spreadsheet's renderer: its cells' text,
/// row by row, at least `minNumRows` by `minNumColumns` (4 by 4 unless
/// written); which cells are in a header row; its headers, hidden rows
/// and columns, and its `<column>`s' widths, all as written.
pub(crate) fn spreadsheet_props(
    r: &mut super::read::Reader<'_>,
    s: CompIdx,
) -> Vec<(&'static str, Value)> {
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
        if let Some(size) = doc
            .attr_through(*k, "width")
            .and_then(|w| parse_size(&w))
            .filter(|w| w.size > 0.0)
        {
            widths[col] = size.json();
        }
    }
    // Its size and each place's text are the core's (ADR 0134): a place
    // a `<cell>` lands at shows that cell's text, any other what a
    // reader typed there.
    let count = |r: &mut super::read::Reader<'_>, name: &str| {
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
    let all_fixed = flag(doc, s, "fixed");
    let mut fixed = vec![vec![Value::Bool(all_fixed); num_cols]; num_rows];
    // Its own grid, or its referent's for an extend that shares it (ADR
    // 0134).
    let mut at = Some(s);
    let mut own_grid = None;
    for _ in 0..16 {
        let Some(k) = at else { break };
        own_grid = kept_child(doc, k, "_spreadsheetGrid");
        if own_grid.is_some() {
            break;
        }
        at = doc.components.referent(k);
    }
    if let Some(sheet) = own_grid {
        for (i, row) in children_of_type(doc, sheet, "_spreadsheetRow")
            .into_iter()
            .take(num_rows)
            .enumerate()
        {
            for (j, place) in children_of_type(doc, row, "_spreadsheetPlace")
                .into_iter()
                .take(num_cols)
                .enumerate()
            {
                cells[i][j] = r.text(place, "text").trim().into();
            }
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
            || r.bool(cell, "fixed")
            || r.bool(cell, "disabled"))
        .into();
    }
    // How many rows and columns stay in view as it scrolls: a whole
    // number, 0 or more, 0 unless written (the current core's integer,
    // clamped).
    let pinned = |r: &mut super::read::Reader<'_>, name: &str| {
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
        .unwrap_or(Size {
            size: 40.0 + 23.0 * num_rows as f64,
            is_absolute: true,
        });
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
            doc.attr_through(s, "width")
                .and_then(|w| parse_size(&w))
                .unwrap_or(Size {
                    size: 100.0,
                    is_absolute: false,
                })
                .json(),
        ),
        ("height", height.json()),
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
