//! The rules a `<tabular>`'s layout settings are read by, which the
//! planners of a tabular, a row, a cell and a column (their properties,
//! #4023) and the view (what is drawn, `view/layout.rs`) both follow
//! (`docs/tags/tabular.md`): the words each setting takes, how many columns
//! a cell covers, and the column a `<column>` lands at.

use crate::compile::api::LayoutSetting;

/// The vertical alignments a row or a tabular takes, the default first.
pub(crate) const VALIGNS: &[&str] = &["middle", "top", "bottom"];
/// The horizontal alignments, the default first.
pub(crate) const HALIGNS: &[&str] = &["start", "center", "end", "justify"];
/// The border weights, the default first.
pub(crate) const BORDERS: &[&str] = &["none", "minor", "medium", "major"];

/// A size as written: a number, and whether its unit is absolute.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Size {
    pub(crate) size: f64,
    pub(crate) is_absolute: bool,
    /// The multiple of the font size it is written as, `size` then the
    /// pixels that is at the font size a page starts with.
    pub(crate) em: Option<f64>,
}

impl Size {
    /// A size in pixels.
    pub(crate) fn pixels(size: f64) -> Self {
        Size {
            size,
            is_absolute: true,
            em: None,
        }
    }

    /// A share of the space, in percent.
    pub(crate) fn percent(size: f64) -> Self {
        Size {
            size,
            is_absolute: false,
            em: None,
        }
    }
}

/// A size as written (`40%`, `2em`, `100px`, `100`), or none, as every
/// size is read ([`crate::components::Length::parse`]). Any unit but `%`
/// is absolute.
pub(crate) fn parse_size(text: &str) -> Option<Size> {
    let length = crate::components::Length::parse(text)?;
    let written = crate::program::text_ops::read_size(text)?;
    Some(Size {
        size: length.size,
        is_absolute: length.absolute,
        em: (written.1 == "em").then_some(written.0),
    })
}

/// The entries a side by side's list attribute writes, which spaces or
/// commas separate (LISTS-1.6).
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|word| !word.is_empty())
}

/// The sizes a side by side's list attribute writes, one per entry: none
/// for a length, as its sizes are percentages (`sideBySide.widths`, #5284).
pub(crate) fn size_list(text: &str) -> Vec<Option<Size>> {
    words(text)
        .map(|size| parse_size(size).filter(|s| !s.is_absolute))
        .collect()
}

/// A size's number, or none for none or a non-finite one.
pub(crate) fn size_number(size: Option<Size>) -> Option<f64> {
    size.map(|s| s.size).filter(|s| s.is_finite())
}

/// The panels' widths, margins and gap, from those given: what is left of
/// 100% goes to the widths not given, else to the margins not given, else
/// between the panels; more than 100% is scaled to fit.
pub(crate) fn fit_panels(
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

/// The widths an element writes for `n` panels, from its `widths` and
/// `width` as written: `widths`, one each, the rest not given (`None`
/// outside, unwritten); else `width`, the same for each; else none.
pub(crate) fn widths_written(
    widths: Option<&str>,
    width: Option<&str>,
    n: usize,
) -> Vec<Option<Option<f64>>> {
    // One that can't be read is read as not written, whole
    // (`sideBySide.widths`, DIAGNOSTICS-2.8).
    if let Some(widths) = widths.filter(|w| sizes_readable(w)) {
        let sizes = size_list(widths);
        return (0..n)
            .map(|i| sizes.get(i).map(|s| size_number(*s)))
            .collect();
    }
    if let Some(width) = width.filter(|w| sizes_readable(w)) {
        let size = size_number(parse_size(width));
        return vec![Some(size); n];
    }
    vec![None; n]
}

/// Whether every size `text` writes can be read: one that can't is an
/// error at its attribute, read as not written (DIAGNOSTICS-2.8).
pub(crate) fn sizes_readable(text: &str) -> bool {
    size_list(text).iter().all(Option::is_some)
}

/// Whether `margins` text is read: `auto` and one that can't be read are
/// as if not written, the second an error (`sideBySide.widths`).
pub(crate) fn margins_readable(text: &str) -> bool {
    text.trim().eq_ignore_ascii_case("auto") || sizes_readable(text)
}

/// Whether every alignment `text` writes is one.
pub(crate) fn valigns_readable(text: &str) -> bool {
    words(text).all(|w| VALIGNS.contains(&w.to_lowercase().as_str()))
}

/// The two margins `margins` writes: one for both sides, or the first
/// two; none when it is not written, or has no entry (sideBySide.widths).
pub(crate) fn margins_written(margins: Option<&str>) -> Option<Vec<Option<f64>>> {
    let margins = margins.filter(|m| sizes_readable(m))?;
    let sizes = size_list(margins);
    Some(match sizes.as_slice() {
        [] => return None,
        [one] => vec![size_number(*one); 2],
        [a, b, ..] => vec![size_number(*a), size_number(*b)],
    })
}

/// A side-by-side's layout for `n` panels from the texts it writes and its
/// `<sbsGroup>`'s, each `[widths, width, margins, valigns, valign]` (none
/// where not written): each panel's width, the two margins, the gap
/// between panels and each panel's alignment, as the view resolves them
/// (`view/layout.rs`). A text that can't be read is read as not written,
/// whole (DIAGNOSTICS-2.8).
pub(crate) fn panel_layout(
    n: usize,
    own: [Option<&str>; 5],
    group: [Option<&str>; 5],
) -> (Vec<f64>, Vec<f64>, f64, Vec<&'static str>) {
    let group_widths = widths_written(group[0], group[1], n);
    let specified_widths: Vec<Option<f64>> = widths_written(own[0], own[1], n)
        .into_iter()
        .enumerate()
        .map(|(i, w)| match w {
            Some(w) => w,
            None => group_widths.get(i).copied().flatten().flatten(),
        })
        .collect();
    let specified_margins = margins_written(own[2])
        .or_else(|| margins_written(group[2]))
        .unwrap_or_else(|| vec![None, None]);
    let group_valigns = valigns_written(group[3], group[4], n);
    let valigns = valigns_written(own[3], own[4], n)
        .into_iter()
        .enumerate()
        .map(|(i, v)| {
            let v = v.or_else(|| group_valigns.get(i).cloned().flatten());
            VALIGNS
                .iter()
                .copied()
                .find(|&a| v.as_deref() == Some(a))
                .unwrap_or("top")
        })
        .collect();
    let (widths, margins, gap) = fit_panels(n, &specified_widths, &specified_margins);
    (widths, margins, gap, valigns)
}

/// The alignments an element writes for `n` panels from its `valigns` and
/// `valign`, as [`widths_written`]; one that is no alignment is read as
/// not written, whole.
pub(crate) fn valigns_written(
    valigns: Option<&str>,
    valign: Option<&str>,
    n: usize,
) -> Vec<Option<String>> {
    let valid = |v: &str| {
        let l = v.trim().to_lowercase();
        if VALIGNS.contains(&l.as_str()) {
            l
        } else {
            "top".into()
        }
    };
    if let Some(valigns) = valigns.filter(|v| valigns_readable(v)) {
        let words: Vec<&str> = words(valigns).collect();
        return (0..n).map(|i| words.get(i).map(|w| valid(w))).collect();
    }
    if let Some(valign) = valign.filter(|v| valigns_readable(v)) {
        return vec![Some(valid(valign)); n];
    }
    vec![None; n]
}

/// The most columns a cell covers, and the last column a `<column>` lands
/// at, as HTML clamps `colspan`.
pub(crate) const MAX_COLUMNS: usize = 1000;

/// A setting as written, in any case: the word it is, or none when it is
/// no word of `values` (an error at the attribute, read as not written,
/// DIAGNOSTICS-2.8).
pub(crate) fn vocabulary(text: &str, values: &'static [&'static str]) -> Option<&'static str> {
    let l = text.trim().to_lowercase();
    values.iter().find(|v| **v == l).copied()
}

/// The vocabulary a setting of name `name` takes (any case), and its
/// default; none for a name that is no setting.
pub(crate) fn setting_words(name: &str) -> Option<&'static [&'static str]> {
    let n = name.to_ascii_lowercase();
    match n.as_str() {
        "halign" => Some(HALIGNS),
        "valign" => Some(VALIGNS),
        "topborder" | "startborder" | "bottomborder" | "endborder" => Some(BORDERS),
        _ => None,
    }
}

/// Whether `text` is a value layout setting `name` takes, not read as not
/// written.
pub(crate) fn takes(name: &str, text: &str) -> bool {
    if let Some(words) = setting_words(name) {
        return vocabulary(text, words).is_some();
    }
    match name.to_ascii_lowercase().as_str() {
        "widths" | "width" => sizes_readable(text),
        "margins" => margins_readable(text),
        "valigns" | "valign" => valigns_readable(text),
        "height" => parse_size(text).is_some(),
        "colspan" => !col_span_value(Some(text)).is_nan(),
        "colnum" => matches!(col_num(Some(text)), ColNum::At(_)),
        _ => false,
    }
}

/// The private prop that holds the text a setting written with a reference
/// reads (`hAlign="$a"`, #4032), of a tabular, a row, a column, a cell or
/// an `<sbsGroup>`; none for a name that is no such setting.
pub(crate) fn read_prop(name: &str) -> Option<&'static str> {
    Some(match name.to_ascii_lowercase().as_str() {
        "halign" => "hAlignRead",
        "valign" => "vAlignRead",
        "topborder" => "topBorderRead",
        "startborder" => "startBorderRead",
        "bottomborder" => "bottomBorderRead",
        "endborder" => "endBorderRead",
        "colspan" => "colSpanRead",
        "colnum" => "colNumRead",
        "width" => "widthRead",
        "height" => "heightRead",
        "widths" => "widthsRead",
        "margins" => "marginsRead",
        "valigns" => "vAlignsRead",
        _ => return None,
    })
}

/// The words a setting a `<column>` gives its cells takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Words {
    /// An alignment's ([`HALIGNS`]).
    HAlign,
    /// A border's ([`BORDERS`]).
    Border,
}

impl Words {
    /// The words, the default first.
    fn values(self) -> &'static [&'static str] {
        match self {
            Words::HAlign => HALIGNS,
            Words::Border => BORDERS,
        }
    }
}

/// What `SymKind::TableSetting` reads of a tabular's texts, where one is
/// written with a reference (ATTRIBUTES-1.2, #4032), by the rules one
/// written as literal text is read by. A text not written is the missing
/// value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableRead {
    /// The word a cell takes from its tabular's `<column>`s, blank for
    /// none (`tabular.column-placement`): from the `colSpan`s of the
    /// `before` cells before it in its row, its own, and each `<column>`'s
    /// `colNum` and setting.
    Column {
        /// The words it takes.
        words: Words,
        /// How many cells are before it in its row.
        before: u8,
        /// How many `<column>`s the tabular has.
        columns: u8,
        /// Whether the column is the last the cell covers, not the first.
        last: bool,
    },
    /// A `colSpan` as its property reads it ([`col_span_value`]).
    ColSpan,
    /// How many columns a `colSpan` covers ([`col_span`]).
    Covers,
    /// The furthest column that `<column>`s of these `n` `colNum`s land
    /// at ([`place_columns`]).
    Reach {
        /// How many `<column>`s.
        n: u8,
    },
    /// A size as its property reads it ([`size_text`]).
    Size,
}

impl TableRead {
    /// How many texts it reads.
    pub(crate) const fn n_in(self) -> usize {
        match self {
            TableRead::Column {
                before, columns, ..
            } => 1 + before as usize + 2 * columns as usize,
            TableRead::Reach { n } => n as usize,
            TableRead::ColSpan | TableRead::Covers | TableRead::Size => 1,
        }
    }

    /// Whether what it reads is a text.
    pub(crate) fn makes_text(self) -> bool {
        matches!(self, TableRead::Column { .. } | TableRead::Size)
    }

    /// The number it reads from its `text`s, by input; NaN where it makes
    /// a text.
    pub(crate) fn number<'a>(self, text: impl Fn(usize) -> Option<&'a str>) -> f64 {
        match self {
            TableRead::ColSpan => col_span_value(text(0)),
            TableRead::Covers => col_span(text(0)) as f64,
            TableRead::Reach { n } => place_columns((0..usize::from(n)).map(|k| col_num(text(k))))
                .into_iter()
                .flatten()
                .max()
                .unwrap_or(0) as f64,
            TableRead::Column { .. } | TableRead::Size => crate::compile::api::NO_VALUE,
        }
    }

    /// The text it reads from its `text`s, by input; none where it makes a
    /// number, or where there is none.
    pub(crate) fn text<'a>(self, text: impl Fn(usize) -> Option<&'a str>) -> Option<String> {
        match self {
            TableRead::Size => text(0).and_then(size_text),
            TableRead::Column {
                words,
                before,
                columns,
                last,
            } => {
                let (before, columns) = (usize::from(before), usize::from(columns));
                let span = |k: usize| col_span(text(k));
                let start = 1 + (0..before).map(span).sum::<usize>();
                let at = match last {
                    true => start + span(before) - 1,
                    false => start,
                };
                let of = |k: usize| 1 + before + 2 * k;
                place_columns((0..columns).map(|k| col_num(text(of(k)))))
                    .into_iter()
                    .enumerate()
                    .filter(|&(_, landed)| landed == Some(at))
                    .filter_map(|(k, _)| vocabulary(text(of(k) + 1)?, words.values()))
                    .next_back()
                    .map(str::to_string)
            }
            _ => None,
        }
    }
}

/// The element's own setting `name`: the wire of its [`read_prop`], planned
/// at `read`, not made where its attribute holds no reference; and what it
/// gives, first of what [`settled`] looks through.
pub(crate) fn own_setting(
    ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
    wiring: &mut crate::compile::api::ElemWiring,
    name: &str,
    read: crate::compile::api::Port,
) -> crate::error::Result<(crate::compile::api::Wire, Vec<LayoutSetting>)> {
    use crate::compile::api::{Source, Wire};
    if let Some(text) = ctx.layout_setting_read(name, wiring)? {
        return Ok((
            Wire::from(text),
            vec![LayoutSetting::Text(Source::own(read))],
        ));
    }
    let word = ctx.own_layout_setting(name).map(LayoutSetting::Word);
    Ok((Wire::absent(), word.into_iter().collect()))
}

/// The word setting `name` is by `given`, what gives it in the order it is
/// looked for: the first word, one a reference reads when it is a word
/// `name` takes (`tabular.cell-halign`), else `default`.
pub(crate) fn settled(
    ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
    wiring: &mut crate::compile::api::ElemWiring,
    name: &str,
    given: Vec<LayoutSetting>,
    default: &'static str,
) -> crate::compile::api::Wire {
    use crate::compile::api::{Leaf, Port, Source, Wire};
    use crate::program::{OpSpec, SymKind};
    let mut texts = Vec::new();
    let mut word = default;
    for setting in given {
        match setting {
            LayoutSetting::Text(text) => texts.push(text),
            LayoutSetting::Word(w) => {
                word = w;
                break;
            }
        }
    }
    let written = |ctx: &mut crate::compile::api::PlanCtx<'_, '_>, w: &str| {
        Source::Leaf(Leaf::GivenText(Some(ctx.intern(w))))
    };
    let mut source = written(ctx, word);
    // Not read: not made (ADR 0127).
    if texts.is_empty() || !ctx.reads_prop(name) {
        return Wire::from(source);
    }
    let values = setting_words(name).unwrap_or(&[]);
    let words: Vec<Port> = values
        .iter()
        .map(|w| {
            let word = written(ctx, w);
            wiring.hidden(word)
        })
        .collect();
    let n = values.len() as u8;
    for text in texts.into_iter().rev() {
        let mut asked = vec![wiring.hidden(text)];
        asked.extend(&words);
        let place = Source::computed(OpSpec::Sym(SymKind::TextPlace { n }), asked);
        let mut chosen = vec![wiring.hidden(place), wiring.hidden(source)];
        chosen.extend(&words);
        source = Source::computed(OpSpec::Sym(SymKind::PlaceText { n }), chosen);
    }
    Wire::from(source)
}

/// `x` rounded to the nearest whole number, a half up (NAMES-1.3).
pub(crate) fn round_half_up(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// A cell's `colSpan` as its property reads it: the number written,
/// rounded to the nearest whole number, a half up; NaN for one that is no
/// number; 1 when not written.
pub(crate) fn col_span_value(written: Option<&str>) -> f64 {
    match written {
        None => 1.0,
        Some(text) => match text.trim().parse::<f64>() {
            Ok(n) if n.is_finite() => round_half_up(n),
            _ => crate::compile::api::NO_VALUE,
        },
    }
}

/// How many columns a cell covers (`tabular.num-columns`): its `colSpan`
/// rounded, at least 1 and at most [`MAX_COLUMNS`]; 1 for a word.
pub(crate) fn col_span(written: Option<&str>) -> usize {
    let v = col_span_value(written);
    if v.is_nan() || v < 1.0 {
        1
    } else if v > MAX_COLUMNS as f64 {
        MAX_COLUMNS
    } else {
        v as usize
    }
}

/// A `<column>`'s `colNum` as written (`tabular.column-placement`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ColNum {
    /// Not written: one past the column before it.
    Next,
    /// The column it names, from 1, rounded, a half up.
    At(f64),
    /// One that names no column (it rounds below 1, or is no number or
    /// letters): an error at the attribute, read as not written.
    Bad,
}

/// A `colNum` as written: a number, rounded to the nearest whole one, a
/// half up, or letters (`B` is 2, `AA` 27), in any case.
pub(crate) fn col_num(written: Option<&str>) -> ColNum {
    let Some(text) = written else {
        return ColNum::Next;
    };
    let t = text.trim();
    if let Ok(n) = t.parse::<f64>() {
        let n = if n.is_finite() { round_half_up(n) } else { n };
        return if n.is_finite() && n >= 1.0 {
            ColNum::At(n)
        } else {
            ColNum::Bad
        };
    }
    if t.is_empty() || !t.chars().all(|c| c.is_ascii_alphabetic()) {
        return ColNum::Bad;
    }
    let n = t.chars().fold(0.0, |n: f64, c| {
        n * 26.0 + f64::from(c.to_ascii_uppercase() as u8 - b'A' + 1)
    });
    ColNum::At(n)
}

/// The column each `<column>` lands at, in order: its `colNum`, else one
/// past the one before it (the first at column 1); none for one past
/// [`MAX_COLUMNS`], which places it nowhere, the next still landing one
/// past it.
pub(crate) fn place_columns(col_nums: impl IntoIterator<Item = ColNum>) -> Vec<Option<usize>> {
    let mut prev = 0.0;
    col_nums
        .into_iter()
        .map(|c| {
            let at = match c {
                ColNum::At(n) => n,
                ColNum::Next | ColNum::Bad => prev + 1.0,
            };
            prev = at;
            (at <= MAX_COLUMNS as f64).then_some(at as usize)
        })
        .collect()
}

/// A written size in its normal form, as the current core writes it back:
/// its number and its unit, a length in pixels (`35%`, `2em`, `40px` of
/// `40`, `288px` of `3in`); none for one that can't be read.
pub(crate) fn size_text(written: &str) -> Option<String> {
    use crate::program::text_ops::{read_size, size_number_text};
    let (v, unit) = read_size(written)?;
    Some(format!("{}{unit}", size_number_text(v)))
}

/// Whether size attribute `name` of the element a planner plans is written
/// as a size that can't be read: an error at it, read as not written
/// (DIAGNOSTICS-2.8, #4020, #5092).
pub(crate) fn refuse_unreadable_size(ctx: &mut crate::compile::api::PlanCtx<'_, '_>, name: &str) {
    if let Some(text) = ctx.written_attr_text(name)
        && !text.trim().is_empty()
        && parse_size(&text).is_none()
    {
        ctx.error_not_boxing(&crate::error::Error::BadSize {
            attr: name.into(),
            text: text.trim().into(),
        });
    }
}

/// The size written on attribute `name` of the element a planner plans,
/// as [`size_text`] writes it, a given text; none when not written, or
/// not one that can be read ([`refuse_unreadable_size`]).
pub(crate) fn written_size(
    ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
    name: &str,
) -> Option<crate::compile::api::Wire> {
    use crate::compile::api::{Leaf, Source, Wire};
    let text = size_text(&ctx.written_attr_text(name)?)?;
    Some(Wire::from(Source::Leaf(Leaf::GivenText(Some(
        ctx.intern(&text),
    )))))
}

/// Whether a component of type `ty` lays its children out in panels, by a
/// layout it may take from the group it is in: a `<sideBySide>`.
pub(crate) fn lays_out_panels(ty: crate::components::ComponentType) -> bool {
    ty == crate::components::ComponentType::SideBySide
}

/// Whether a component of type `ty` gives its layout to the side-by-sides in
/// it: an `<sbsGroup>`.
pub(crate) fn shares_a_layout(ty: crate::components::ComponentType) -> bool {
    ty == crate::components::ComponentType::SbsGroup
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_col_span_is_rounded_and_clamped() {
        assert_eq!(col_span(None), 1);
        assert_eq!(col_span(Some("2.2")), 2);
        assert_eq!(col_span(Some("2.5")), 3);
        assert_eq!(col_span(Some("0")), 1);
        assert_eq!(col_span(Some("-2")), 1);
        assert_eq!(col_span(Some("x")), 1);
        assert_eq!(col_span(Some("2000000")), MAX_COLUMNS);
        assert_eq!(col_span_value(Some("2.5")), 3.0);
        assert!(col_span_value(Some("x")).is_nan());
    }

    #[test]
    fn columns_land_at_their_col_num_or_one_past_the_one_before() {
        let place = |nums: &[Option<&str>]| place_columns(nums.iter().map(|n| col_num(*n)));
        assert_eq!(place(&[Some("3")]), vec![Some(3)]);
        assert_eq!(place(&[Some("B"), None]), vec![Some(2), Some(3)]);
        assert_eq!(place(&[Some("2.4"), None]), vec![Some(2), Some(3)]);
        assert_eq!(place(&[Some("2.5")]), vec![Some(3)]);
        assert_eq!(
            place(&[None, Some("0"), Some("-2"), Some("2000000")]),
            vec![Some(1), Some(2), Some(3), None]
        );
        assert_eq!(place(&[Some("1000"), None]), vec![Some(1000), None]);
        assert_eq!(
            place(&[None, None, Some("0.6"), None]),
            vec![Some(1), Some(2), Some(1), Some(2)]
        );
        assert_eq!(col_num(Some("0.4")), ColNum::Bad);
        assert_eq!(col_num(Some("aa")), ColNum::At(27.0));
    }

    #[test]
    fn a_cell_reads_its_column_by_the_cells_before_it() {
        // Two cells before it, the second covering two columns: it starts
        // in column 4 and covers 4 and 5.
        let texts = [
            None,
            Some("2"),
            Some("2"),
            Some("D"),
            Some("minor"),
            None,
            Some("Medium"),
        ];
        let read = |last| TableRead::Column {
            words: Words::Border,
            before: 2,
            columns: 2,
            last,
        };
        assert_eq!(read(false).n_in(), texts.len());
        let text = |k: usize| texts[k];
        assert_eq!(read(false).text(text).as_deref(), Some("minor"));
        assert_eq!(read(true).text(text).as_deref(), Some("medium"));
        assert_eq!(TableRead::Reach { n: 2 }.number(|k| texts[3 + 2 * k]), 5.0);
    }

    #[test]
    fn a_setting_is_read_in_any_case_and_one_it_does_not_take_is_none() {
        assert_eq!(vocabulary(" End ", HALIGNS), Some("end"));
        assert_eq!(vocabulary("middle", HALIGNS), None);
        assert_eq!(vocabulary("Top", VALIGNS), Some("top"));
    }
}
