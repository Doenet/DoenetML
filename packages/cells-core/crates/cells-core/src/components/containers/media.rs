//! What `<image>`, `<video>` and `<graph>` share: how they are sized in the
//! flow of the document, as the current core's `Image.js` and `Video.js`
//! size them (ADR 0078). `size` is a preset, `tiny` to `full`, else the
//! nearest to `width`; `width` is the preset's width in pixels. Written
//! as literals, they are settled when the document is compiled into a
//! constant; written with a reference, they are followed as the
//! document runs ([`layout_following`], CORE-REQUESTS row 142). They are
//! typed by their declarations: `size` a
//! [`ChoiceOrRef`](crate::components::AttrKind::ChoiceOrRef) among the
//! presets, `width` a
//! [`LengthOrRef`](crate::components::AttrKind::LengthOrRef), so a value
//! neither takes is warned about where every attribute's is.
//! `horizontalAlign` and `displayMode` are settings each type declares as
//! a `choice` (ADR 0089).
//!
//! An image in a graph has an anchor a drag moves, and is drawn as wide
//! as [`percent_width`] says of the graph's width (CORE-REQUESTS row 72).
//! Not here: a video's playback actions and the state they keep; an
//! image's license attribution.

use crate::Error;
use crate::compile::api::*;
use crate::components::{Length, OrRef};
use crate::program::{OpSpec, SymKind, VecOp};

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
pub(crate) fn width_of(size: &str) -> f64 {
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

/// The width of preset `size` in its normal form, `255px`.
fn pixels(size: &str) -> String {
    format!("{}px", width_of(size))
}

/// The preset an element is drawn at: the `size` written, else the nearest
/// to its `width`, else the default, the first of `presets`.
fn chosen(
    size: Option<&'static str>,
    width: Option<Length>,
    presets: &[&'static str],
) -> &'static str {
    size.unwrap_or_else(|| width.map_or(presets[0], nearest))
}

/// How an element is sized: its preset, a text cell, and its width.
pub(crate) struct Layout {
    pub(crate) size: Wire,
    pub(crate) width: Wire,
    /// An image's width in a graph, a text: the size written (`40%`, `5px`,
    /// a pixel a unit of the graph), else its preset's share of the graph's
    /// width, as the current core's (CORE-REQUESTS row 72). Absent for
    /// anything else.
    pub(crate) in_graph: Wire,
}

/// An image's or a video's `size` or `width` read from what a reader
/// enters can be none it reads: an info at it, at load, of what it is drawn
/// at meanwhile (DIAGNOSTICS-2.9, #5180); and a `size` that can't change
/// and is no preset is a warning (#5713).
pub(crate) fn sizing_infos(ctx: &mut PlanCtx<'_, '_>, default: &str) {
    use crate::diagnostics::Meanwhile;
    ctx.info_if_reader_decides(
        "size",
        Meanwhile::Default(default),
        &format!(
            "`size` is read from what a reader enters: while that is no size, it is drawn {default}"
        ),
    );
    ctx.info_if_reader_can_unset("width");
}

/// How a type's `width` prop holds the width it is drawn at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shown {
    /// A number of pixels, a chart's.
    Pixels,
    /// The text of them (`255px`), its normal form (graph.size, #4078).
    Text,
    /// As [`Text`](Shown::Text), and [`Layout::in_graph`] beside it.
    Image,
}

/// The width of preset `size` in a graph, in its normal form, `30%`.
fn percent(size: &str) -> String {
    format!("{}%", percent_width(size))
}

/// The literal width of an element, less one that is a share of more than
/// all the space, which can't be used: an error at `width`, read as not
/// written (DIAGNOSTICS-2.8, #5234).
fn usable(ctx: &mut PlanCtx<'_, '_>, width: Option<Length>) -> Option<Length> {
    let width = width?;
    if width.absolute || width.size <= 100.0 {
        return Some(width);
    }
    let text = ctx.written_attr_text("width").unwrap_or_default();
    ctx.error_at_attribute(
        "width",
        "doenet-e0109",
        &format!(
            "The `width` attribute is `{}`, more than all the space available, which can't be used: it is read as not written.",
            text.trim()
        ),
        &[("attribute", "width".into()), ("value", text.trim().into())],
    );
    None
}

/// The layout of an element drawn at preset `size`, its width in pixels. A
/// constant: a reader's change to a layout is refused (ATTRIBUTES-2.1's
/// exception, #4076).
fn settled(ctx: &mut PlanCtx<'_, '_>, size: &str) -> Layout {
    Layout {
        size: Wire::constant(ctx.intern(size).to_value()),
        width: Wire::constant(width_of(size)),
        in_graph: Wire::absent(),
    }
}

/// The text an attribute of `nodes`, text and references, writes.
pub(crate) fn text_written(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: &[crate::dast::NodeId],
) -> crate::error::Result<Source> {
    if let Some(number) = crate::components::values::text::number_computed(ctx, wiring, nodes)? {
        return Ok(number);
    }
    let children = ValueChildren {
        references: 1,
        nodes: nodes.into(),
        value: ChildValue::Math,
        element: None,
    };
    let text_of = crate::components::values::text::text_of;
    let joined = ctx.content_joined(&children, wiring, text_of)?;
    Ok(joined.unwrap_or_else(Source::absent))
}

/// The layout of an element whose `size` or `width` may be written with a
/// reference, read as the document runs (ATTRIBUTES-1.2, 1.3,
/// CORE-REQUESTS row 142): a size from a text, among `presets` (the first
/// its default); a width from a number, in pixels, or from a text
/// (`width="$w%"`), drawn at the nearest preset. A size written wins over a
/// width, and with neither it is the default. Its width as `shown` says.
pub(crate) fn layout_following(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    size: Option<OrRef<&'static str>>,
    width: Option<OrRef<Length>>,
    presets: &[&'static str],
    shown: Shown,
) -> crate::error::Result<Layout> {
    let text = |ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, s: &str| {
        let id = ctx.intern(s);
        wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id))))
    };
    let constant = |wiring: &mut ElemWiring, v: f64| wiring.hidden(Source::constant(v));
    let drawn = |ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, size: &str| match shown {
        Shown::Pixels => constant(wiring, width_of(size)),
        Shown::Text | Shown::Image => text(ctx, wiring, &pixels(size)),
    };
    // A width written with text beside its reference (`width="$w%"`).
    let joined = match (&size, &width, ctx.written_attr_text("width")) {
        (None, None, None) => ctx.written_attr_nodes("width"),
        _ => None,
    };
    match (size, width) {
        (Some(OrRef::Ref(p)), _) => {
            let p = ctx.word_shown(p);
            // Another type is none of its words: a type mix at the
            // reference, and the size read as not written (ATTRIBUTES-1.4,
            // VALUES-1.4, #5713).
            if ctx.ref_kind(p) != Some(ValueKind::Text) {
                let message = format!(
                    "`{}` isn't a text, so it is none of the words `size` takes, and `size` is read as not written. Write one of the words, or name a text that holds one.",
                    ctx.ref_shown(p)
                );
                ctx.type_mix(Some(p), &message);
                return layout_following(ctx, wiring, None, width, presets, shown);
            }
            // The text trimmed and lower-cased, a preset, else the default
            // (`SymKind::TextChoice`); its width the preset's, picked by
            // which preset it is (`TextEquals`, then `Choose`), as a
            // text op's output is text.
            let written = wiring.hidden(Source::reference(p));
            let default = presets[0];
            let mut names = vec![written, text(ctx, wiring, default)];
            let keys: Vec<Port> = SIZES.iter().map(|s| text(ctx, wiring, s)).collect();
            for &key in &keys {
                names.extend([key, key]);
            }
            let choice = OpSpec::Sym(SymKind::TextChoice {
                n: SIZES.len() as u8,
            });
            let size = wiring.hidden(Source::computed(choice, names));
            let equals = OpSpec::Sym(SymKind::TextEquals {
                case_insensitive: false,
                matching: crate::program::TextMatch::Whole,
                blanks: true,
            });
            let mut pick = constant(wiring, 0.0);
            for (k, &key) in keys.iter().enumerate() {
                let is = wiring.hidden(Source::computed(equals, vec![size, key]));
                let at = wiring.hidden(Source::computed_k(OpSpec::Mul, is, (k + 1) as f64));
                pick = wiring.hidden(Source::computed(OpSpec::Add, vec![pick, at]));
            }
            let mut widths = vec![pick];
            for s in SIZES {
                widths.push(drawn(ctx, wiring, s));
            }
            let mut shares = vec![pick];
            if shown == Shown::Image {
                for s in SIZES {
                    shares.push(text(ctx, wiring, &percent(s)));
                }
            }
            let choose = OpSpec::Vec(VecOp::Choose {
                n: SIZES.len() as u8,
            });
            Ok(Layout {
                size: Wire::own(size),
                width: Wire::computed(choose, widths),
                in_graph: match shown {
                    Shown::Image => Wire::computed(choose, shares),
                    _ => Wire::absent(),
                },
            })
        }
        (None, width) if joined.is_some() || matches!(width, Some(OrRef::Ref(_))) => {
            let p = match width {
                Some(OrRef::Ref(p)) => Some(p),
                _ => None,
            };
            let kind = p.map_or(Some(ValueKind::Text), |p| ctx.ref_kind(p));
            if !matches!(
                kind,
                Some(ValueKind::Math | ValueKind::Number | ValueKind::Text)
            ) {
                return Err(Error::Unsupported(
                    "width written with a reference to other than a number or a text".into(),
                ));
            }
            // The preset nearest the width in pixels, as [`nearest`]: the
            // first whose midpoint to the next is at least it, its index
            // from 1 the number of midpoints below it, plus 1.
            let written = match p {
                Some(p) => Source::reference(p),
                None => text_written(ctx, wiring, &joined.unwrap_or_default())?,
            };
            let mut w = wiring.hidden(written);
            // As written, for an image in a graph.
            let given = w;
            // A size that says whether it is absolute: a text read as a
            // length is (`300px`, `50%`), or a `<componentSize>`
            // (CORE-REQUESTS row 212). In pixels where it is absolute, else
            // a percent of the full width.
            let absolute = if kind == Some(ValueKind::Text) {
                let head =
                    wiring.hidden(Source::computed(OpSpec::Sym(SymKind::ParseLength), vec![w]));
                w = head;
                Some(wiring.hidden(Source::Flow(Flow::VecOut(head, 1))))
            } else if let Some(p) = p
                && ctx.ref_prop_name(p).is_none()
                && let Some(q) = ctx.ref_prop(p, "isAbsolute")
            {
                Some(wiring.hidden(Source::reference(q)))
            } else {
                None
            };
            // An image in a graph is as wide as is written, in the units of the
            // graph or in percent of it, not a preset's width.
            let in_graph = (shown == Shown::Image).then(|| {
                let size = match (kind, absolute) {
                    (Some(ValueKind::Text), _) => given,
                    (_, absolute) => {
                        let px = text(ctx, wiring, "px");
                        let unit = match absolute {
                            Some(absolute) => {
                                let pick =
                                    wiring.hidden(Source::computed_k(OpSpec::Add, absolute, 1.0));
                                let per = text(ctx, wiring, "%");
                                let choose = OpSpec::Vec(VecOp::Choose { n: 2 });
                                wiring.hidden(Source::computed(choose, vec![pick, per, px]))
                            }
                            None => px,
                        };
                        let join = OpSpec::Sym(SymKind::JoinWith {
                            n: 2,
                            kinds: 0,
                            sep: crate::program::texts::Sep::Empty,
                        });
                        wiring.hidden(Source::computed(join, vec![given, unit]))
                    }
                };
                let default = text(ctx, wiring, &percent(presets[0]));
                Wire::computed(
                    OpSpec::Sym(SymKind::SizeText { percent: true }),
                    vec![size, default],
                )
            });
            if let Some(absolute) = absolute {
                let relative = wiring.hidden(Source::computed_k(OpSpec::RSub, absolute, 1.0));
                let per = wiring.hidden(Source::computed_k(
                    OpSpec::Mul,
                    relative,
                    MAX_WIDTH / 100.0 - 1.0,
                ));
                let scale = wiring.hidden(Source::computed_k(OpSpec::Add, per, 1.0));
                let px = wiring.hidden(Source::computed(OpSpec::Mul, vec![w, scale]));
                w = px;
            }
            // One that is no positive number is no size: the default's.
            let finite = wiring.hidden(Source::computed_k(OpSpec::FiniteTo, w, 0.0));
            let held = wiring.hidden(Source::computed_k(OpSpec::Max, finite, 0.0));
            w = wiring.hidden(Source::computed_k(
                OpSpec::ZeroTo,
                held,
                width_of(presets[0]),
            ));
            let below: Vec<Port> = (0..SIZES.len() - 1)
                .map(|i| {
                    let mid = (FRACTIONS[i] + FRACTIONS[i + 1]) / 2.0 * MAX_WIDTH;
                    let at_most = wiring.hidden(Source::computed_k(OpSpec::Le, w, mid));
                    wiring.hidden(Source::computed_k(OpSpec::RSub, at_most, 1.0))
                })
                .collect();
            let mut pick = constant(wiring, 1.0);
            for b in below {
                pick = wiring.hidden(Source::computed(OpSpec::Add, vec![pick, b]));
            }
            let mut names = vec![pick];
            let mut widths = vec![pick];
            for s in SIZES {
                names.push(text(ctx, wiring, s));
                widths.push(drawn(ctx, wiring, s));
            }
            let choose = OpSpec::Vec(VecOp::Choose {
                n: SIZES.len() as u8,
            });
            Ok(Layout {
                size: Wire::computed(choose, names),
                width: Wire::computed(choose, widths),
                in_graph: in_graph.unwrap_or_else(Wire::absent),
            })
        }
        (size, width) => {
            let (size, width) = (literal(size), literal(width));
            let width = usable(ctx, width);
            let preset = chosen(size, width, presets);
            let mut settled = settled(ctx, preset);
            if shown != Shown::Pixels {
                settled.width = Wire::constant(ctx.intern(&pixels(preset)).to_value());
            }
            if shown == Shown::Image {
                let share = match width.filter(|_| size.is_none()) {
                    Some(w) if w.absolute => format!("{}px", w.size),
                    Some(w) => format!("{}%", w.size),
                    None => percent(preset),
                };
                settled.in_graph = Wire::constant(ctx.intern(&share).to_value());
            }
            Ok(settled)
        }
    }
}

/// The literal of an attribute that may be one reference, none when it is
/// one or absent.
fn literal<T>(v: Option<OrRef<T>>) -> Option<T> {
    match v {
        Some(OrRef::Literal(v)) => Some(v),
        _ => None,
    }
}
