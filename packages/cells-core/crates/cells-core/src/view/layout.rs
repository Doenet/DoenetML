//! The layout of a `<sideBySide>`, an `<sbsGroup>` and a `<tabular>`,
//! resolved from their literal attributes (ADR 0089): presentation, not
//! state, as the current core's state variables resolve it (`SideBySide.js`,
//! `Tabular.js`, `Row.js`, `Cell.js`, `Col.js`). The bridge's `layout.ts`,
//! ported.

use serde_json::{Value, json};

use crate::document::{Child, CompIdx, Document};

use super::kinds::{TRANSPARENT, is};
use super::read::is_tag;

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
fn child_components(doc: &Document, c: CompIdx) -> Vec<CompIdx> {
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

const VALIGNS: &[&str] = &["top", "middle", "bottom"];
const HALIGNS: &[&str] = &["start", "center", "end", "justify"];
const BORDERS: &[&str] = &["none", "minor", "medium", "major"];

/// The largest `colSpan` a cell has, as HTML clamps `colspan`.
const MAX_COLSPAN: usize = 1000;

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

/// A row's or a cell's setting as written: its value, or `fallback` when
/// it is no value of the vocabulary; none when not written.
fn own_setting(
    doc: &Document,
    c: Option<CompIdx>,
    name: &str,
    values: &[&str],
    fallback: &str,
) -> Option<String> {
    vocabulary(&doc.attr_through(c?, name)?, values, Some(fallback))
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

/// The settings of each `<column>` of tabular `t`, in order.
fn column_attributes(doc: &Document, t: CompIdx) -> Vec<ColumnSpec> {
    child_components(doc, t)
        .into_iter()
        .filter(|&k| is_tag(doc, k, "column"))
        .map(|k| column_layout(doc, k))
        .collect()
}

/// How many columns a cell covers: a whole number from 1 to `MAX_COLSPAN`.
fn col_span_of(doc: &Document, cell: CompIdx) -> usize {
    let Some(text) = doc.attr_through(cell, "colSpan") else {
        return 1;
    };
    match text.trim().parse::<f64>() {
        Ok(n) if n.fract() == 0.0 && n > 0.0 => (n as usize).min(MAX_COLSPAN),
        _ => 1,
    }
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

/// A tabular's columns: its `<column>`s, or the furthest a row reaches,
/// whichever is more.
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
    let cols = column_attributes(doc, t);
    if cols.is_empty() {
        return Vec::new();
    }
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
pub(crate) fn row_props(doc: &Document, row: CompIdx) -> Vec<(&'static str, Value)> {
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
        ("header", row_header(doc, row).into()),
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

/// Whether a row is a header row.
fn row_header(doc: &Document, row: CompIdx) -> bool {
    doc.attr_through(row, "header")
        .is_some_and(|h| !h.trim().eq_ignore_ascii_case("false"))
}

/// A cell's settings, in PreTeXt's order: alignment from the cell, its
/// row, its column and the tabular; its bottom border from the cell, its
/// row and the tabular; its end border from the cell, the last column it
/// covers and the tabular.
pub(crate) fn cell_props(doc: &Document, cell: CompIdx) -> Vec<(&'static str, Value)> {
    let row = parent_of_type(doc, cell, "row");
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
        ("header", row.is_some_and(|r| row_header(doc, r)).into()),
    ]
    .into_iter()
    .chain(prefilled_text(doc, cell))
    .collect()
}

/// The text a cell with no children of its own is prefilled with (its
/// `prefill`, as written), as the current core's `text`: an exporter
/// prints it in the cell's place.
fn prefilled_text(doc: &Document, cell: CompIdx) -> Option<(&'static str, Value)> {
    if doc.children(cell).next().is_some() {
        return None;
    }
    doc.attr_text(cell, "prefill")
        .map(|text| ("text", text.into()))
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
