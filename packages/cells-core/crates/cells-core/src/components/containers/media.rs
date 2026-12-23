//! What `<image>`, `<video>` and `<graph>` share: how they are sized in the
//! flow of the document, as the current core's `Image.js` and `Video.js`
//! size them (ADR 0078). `size` is a preset, `tiny` to `full`, else the
//! nearest to `width`; `width` is the preset's width in pixels. Both are
//! literal attributes, settled when the document is compiled into a
//! constant, and typed by their declarations: `size` a
//! [`Choice`](crate::components::AttrKind::Choice) among the presets,
//! `width` a [`Length`](crate::components::AttrKind::Length), so a value
//! neither takes is warned about where every attribute's is.
//! `horizontalAlign` and `displayMode` are settings each type declares as
//! a `choice` (ADR 0089).
//!
//! An image in a graph has an anchor a drag moves, and is drawn as wide
//! as [`percent_width`] says of the graph's width (CORE-REQUESTS row 72).
//! Not here: a video's playback actions and the state they keep; an
//! image's license attribution.

use crate::compile::api::*;
use crate::components::Length;

/// The size presets, smallest first, as the current core's
/// `sizePossibilities`.
const SIZES: [&str; 5] = ["tiny", "small", "medium", "large", "full"];
/// The fraction of the full width each preset takes (`widthFractions`).
const FRACTIONS: [f64; 5] = [1.0 / 12.0, 0.3, 0.5, 0.7, 1.0];
/// The full width, in pixels (`maxWidth`).
const MAX_WIDTH: f64 = 850.0;

/// The presets as a `size` attribute takes them, `medium` its default.
pub(crate) const MEDIUM: &[&str] = &["medium", "tiny", "small", "large", "full"];
/// The presets as a `size` attribute takes them, `full` its default.
pub(crate) const FULL: &[&str] = &["full", "tiny", "small", "medium", "large"];

/// The preset nearest to `width` (the first whose midpoint to the next
/// is at least it, in pixels or percent), as the current core's `size`
/// outside a graph.
fn nearest(width: Length) -> &'static str {
    let scale = if width.absolute { MAX_WIDTH } else { 100.0 };
    (0..SIZES.len())
        .find(|&i| {
            let next = FRACTIONS.get(i + 1).copied().unwrap_or(f64::INFINITY);
            width.size <= (FRACTIONS[i] + next) / 2.0 * scale
        })
        .map_or(SIZES[SIZES.len() - 1], |i| SIZES[i])
}

/// The width in pixels of preset `size` (`widthsBySize`).
fn width_of(size: &str) -> f64 {
    let i = SIZES.iter().position(|&s| s == size).unwrap_or(2);
    (FRACTIONS[i] * MAX_WIDTH).floor()
}

/// The width of preset `size` in a graph, a percent of the graph's
/// width (`percentWidthsBySize`).
pub(crate) fn percent_width(size: &str) -> f64 {
    let i = SIZES
        .iter()
        .position(|&s| s.eq_ignore_ascii_case(size))
        .unwrap_or(2);
    FRACTIONS[i] * 100.0
}

/// How an element is sized: its preset, a text cell, and its width.
pub(crate) struct Layout {
    pub(crate) size: Wire,
    pub(crate) width: Wire,
}

/// The layout of an element given its `size` (attribute `id`, among
/// `presets`, the first its default) and `width`: the size written, else
/// the nearest to the width, else the default.
pub(crate) fn layout(
    ctx: &mut PlanCtx<'_, '_>,
    size: Option<&'static str>,
    width: Option<Length>,
    id: Attr,
    presets: &[&'static str],
) -> Layout {
    let size = size.unwrap_or_else(|| width.map_or(presets[0], nearest));
    Layout {
        size: Wire::given_text(GivenId::Attr(id, 0), ctx.intern(size)),
        width: Wire::constant(width_of(size)),
    }
}
