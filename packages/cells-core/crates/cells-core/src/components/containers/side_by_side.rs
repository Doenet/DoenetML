//! `<sideBySide>`: its children in columns, `widths` wide, between
//! `margins`, aligned by `vAligns`: presentation the renderer resolves
//! from the attributes as written (ADR 0089), with an `<sbsGroup>`'s, and
//! the layout that resolves to read back as the current core's
//! (`SideBySide.js`, #3001): a reader's change to it is refused
//! (ATTRIBUTES-2.1).

use super::table_layout::{self, fit_panels, margins_written, valigns_written, widths_written};
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<sideBySide>`: its children in columns, `widths` wide, between
    /// `margins`, aligned by `valigns`.
    tags: ["sideBySide"],
    flags: [container, gathered_whole],
    list_item: Panels,
    sequence: [widths, vAligns] live [widths: panelsNow, vAligns: panelsNow],
    props {
        // Each margin, left and right, and the gap between panels, in
        // percent of the row.
        margin1: by_planner { rendered },
        margin2: by_planner { rendered },
        gapWidth: by_planner { rendered },
        // How many panels it has now, where the cases shown or a repeat in it
        // decide (#5554): the length of its `widths` and its `vAligns`.
        panelsNow: by_planner { private },
        // Sizes are percents here, as the current core's always are.
        absoluteMeasurements: echo("false"),
        // The text each reads where it is written with a reference (#4032),
        // which an extend of it reads, and which the view lays the panels
        // out by where only a build counts them; else not made.
        widthsRead: by_planner { text, rendered, private },
        widthRead: by_planner { text, rendered, private },
        marginsRead: by_planner { text, rendered, private },
        vAlignsRead: by_planner { text, rendered, private },
        vAlignRead: by_planner { text, rendered, private },
    }
    combined_props {
        margins: [margin1, margin2],
    }
    presentation { width, widths, margins, valign, valigns }
    planner: Plan(plan),
}

/// A value written that can't be read is an error at it, read as not
/// written, whole (`sideBySide.widths`, DIAGNOSTICS-2.8), on a side by
/// side or a group of them.
pub(crate) fn refuse_unreadable(ctx: &mut PlanCtx<'_, '_>) {
    for name in LAYOUT {
        if let Some(text) = ctx.written_attr_text(name)
            && !table_layout::takes(name, &text)
        {
            let (attr, text) = (name.to_string(), text.trim().to_string());
            ctx.error_not_boxing(&if name.starts_with("vAlign") {
                crate::error::Error::BadKeyword {
                    attr,
                    text,
                    allowed: "top, middle, bottom".into(),
                }
            } else {
                crate::error::Error::BadPercentage { attr, text }
            });
        }
    }
    // The one per panel is used (DIAGNOSTICS-2.8, #5984).
    for (name, because) in [("width", "widths"), ("vAlign", "vAligns")] {
        // One that can't be read is read as not written.
        let used = ctx.written_attr_nodes(because).is_some()
            && (ctx.written_attr_text(because))
                .is_none_or(|text| table_layout::takes(because, &text));
        if used && ctx.written_attr_nodes(name).is_some() {
            ctx.warn_at_attribute(
                name,
                crate::diagnostics::IGNORED,
                &format!("The `{name}` attribute is ignored, because `{because}` takes its place."),
                &crate::diagnostics::ignored_beside(name, because),
            );
        }
    }
}

/// Its layout from its attributes as written, else its `<sbsGroup>`'s, as
/// the view resolves it (`view/layout.rs`): one width and alignment per
/// panel, the margins and the gap. Panels only a value counts, and not the
/// way [`PlanCtx::live_panels`] does, leave each absent.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // As many as it has, or may have where the cases shown and the repeats in
    // it decide (#5554).
    let count = ctx.panel_count();
    let live = match count {
        None => ctx.live_panels(),
        Some(_) => None,
    };
    let count = count.or(live.as_ref().map(|live| live.most));
    refuse_unreadable(ctx);
    let mut wiring = ElemWiring::with_list(ComponentType::SideBySide, count.unwrap_or(0));
    // What it doesn't write, what it is made from writes (REFERENCES-1.5),
    // as the view reads it; then its `<sbsGroup>`'s. One written with a
    // reference (`widths="$(w1)% $(w2)%"`, ATTRIBUTES-1.3, #3010) is an info
    // at it where a reader can enter no value it takes, read as not written,
    // whole (DIAGNOSTICS-2.9, #5180).
    let own = own_layout(ctx, &mut wiring)?;
    let reads = read_props(&own);
    let Some(n) = count else {
        wiring.set_planned(planned(
            reads,
            Wire::absent(),
            [(); 3].map(|()| Wire::absent()),
        ));
        return Ok(wiring);
    };
    let group = LAYOUT.map(|name| ctx.group_layout(name));
    // The layout follows a reference as the document runs.
    if live.is_some()
        || (own.iter().chain(&group)).any(|given| matches!(given, Some(LayoutGiven::Read(_))))
    {
        let own = own_texts(ctx, own);
        let group = group.map(|given| given_source(ctx, given));
        let now = live.map(|live| ctx.panels_now(live, &mut wiring));
        let panels = now.map_or_else(|| Wire::constant(n as f64), Wire::own);
        let edges = live_layout(ctx, &mut wiring, n, now, own, group)?;
        wiring.set_planned(planned(reads, panels, edges));
        return Ok(wiring);
    }
    let [widths, width, margins, valigns, valign] = own.map(|g| g.and_then(LayoutGiven::text));
    let [g_widths, g_width, g_margins, g_valigns, g_valign] =
        group.map(|g| g.and_then(LayoutGiven::text));
    let group_widths = widths_written(g_widths.as_deref(), g_width.as_deref(), n);
    let specified_widths: Vec<Option<f64>> = widths_written(widths.as_deref(), width.as_deref(), n)
        .into_iter()
        .enumerate()
        .map(|(i, w)| match w {
            Some(w) => w,
            None => group_widths.get(i).copied().flatten().flatten(),
        })
        .collect();
    let specified_margins = margins_written(margins.as_deref())
        .or_else(|| margins_written(g_margins.as_deref()))
        .unwrap_or_else(|| vec![None, None]);
    let group_valigns = valigns_written(g_valigns.as_deref(), g_valign.as_deref(), n);
    let valigns: Vec<String> = valigns_written(valigns.as_deref(), valign.as_deref(), n)
        .into_iter()
        .enumerate()
        .map(|(i, v)| {
            v.or_else(|| group_valigns.get(i).cloned().flatten())
                .unwrap_or_else(|| "top".into())
        })
        .collect();
    let (widths, margins, gap) = fit_panels(n, &specified_widths, &specified_margins);
    wiring.set_sequence("widths", widths.into_iter().map(Wire::constant).collect());
    let valigns = valigns
        .iter()
        .map(|v| fixed_text(ctx, &mut wiring, v))
        .collect();
    wiring.set_sequence("vAligns", valigns);
    let edges = [margins[0], margins[1], gap].map(Wire::constant);
    wiring.set_planned(planned(reads, Wire::constant(n as f64), edges));
    Ok(wiring)
}

/// Its planned props: the texts of its attributes written with a reference
/// ([`LAYOUT`]'s order), how many `panels` it has now, its two margins and
/// its gap.
fn planned(reads: [Wire; 5], panels: Wire, edges: [Wire; 3]) -> Planned {
    let [widths, width, margins, valigns, valign] = reads;
    let [margin1, margin2, gap] = edges;
    Planned {
        widthsRead: widths,
        widthRead: width,
        marginsRead: margins,
        vAlignsRead: valigns,
        vAlignRead: valign,
        panelsNow: panels,
        margin1,
        margin2,
        gapWidth: gap,
    }
}

/// The layout attributes, in the order `SymKind::PanelLayout` reads them.
pub(super) const LAYOUT: [&str; 5] = ["widths", "width", "margins", "vAligns", "vAlign"];

/// Each of [`LAYOUT`] as the element, a side-by-side or an sbsGroup, or what
/// it is made from writes it.
pub(super) fn own_layout(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
) -> Result<[Option<LayoutGiven>; 5]> {
    let mut own = [const { None }; 5];
    for (given, name) in own.iter_mut().zip(LAYOUT) {
        *given = ctx.own_layout(name, wiring)?;
    }
    Ok(own)
}

/// The element's private props that hold what the references in its layout
/// attributes read (#4032), which its `<sbsGroup>`'s side-by-sides, what is
/// made from it and the view read; each absent where it holds none.
pub(super) fn read_props(own: &[Option<LayoutGiven>; 5]) -> [Wire; 5] {
    own.each_ref().map(|given| match given {
        Some(LayoutGiven::Read(read)) => read.clone().into(),
        _ => Wire::absent(),
    })
}

/// The texts the layout is worked out from: a literal, or the prop of the
/// element that holds what a reference reads ([`read_props`]).
pub(super) fn own_texts(ctx: &mut PlanCtx<'_, '_>, own: [Option<LayoutGiven>; 5]) -> [Source; 5] {
    let mut at = LAYOUT.into_iter();
    own.map(|given| {
        let name = at.next().expect("one of each");
        match given {
            Some(LayoutGiven::Read(_)) => (ctx.layout_read_at(name))
                .map_or_else(Source::absent, |at| Source::own(Port::saturating(at))),
            given => given_source(ctx, given),
        }
    })
}

fn given_source(ctx: &mut PlanCtx<'_, '_>, given: Option<LayoutGiven>) -> Source {
    match given {
        Some(LayoutGiven::Text(text)) => given_text(ctx, &text),
        Some(LayoutGiven::Read(read)) => read,
        None => Source::absent(),
    }
}

/// The layout of `n` panels, or of as many of them as `live` counts, read as
/// the document runs from the texts `own` and `group` give for [`LAYOUT`]
/// (`SymKind::PanelLayout`): the `widths` and the `vAligns` of `wiring`, and
/// the two margins and the gap.
pub(super) fn live_layout(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    n: usize,
    live: Option<Port>,
    own: impl IntoIterator<Item = Source>,
    group: impl IntoIterator<Item = Source>,
) -> Result<[Wire; 3]> {
    // Its outputs, two a panel and three, are counted in a byte.
    let Some(n8) = u8::try_from(n).ok().filter(|_| n <= MOST_PANELS) else {
        return Err(crate::error::Error::Unsupported(format!(
            "a <{}> of {n} panels whose layout is written with a reference",
            ctx.component_type().tag()
        )));
    };
    let mut args: Vec<Port> = (own.into_iter().chain(group))
        .map(|text| wiring.hidden(text))
        .collect();
    args.push(live.unwrap_or_else(|| wiring.hidden(Source::constant(n as f64))));
    let head = wiring.hidden(Source::computed(
        OpSpec::Sym(crate::program::SymKind::PanelLayout { n: n8 }),
        args,
    ));
    let out = |k: usize| -> Wire {
        match k {
            0 => Source::own(head),
            k => Source::Flow(Flow::VecOut(head, k as u8)),
        }
        .into()
    };
    wiring.set_sequence("widths", (0..n).map(out).collect());
    // Each alignment from its place among `middle`, `top` and `bottom`.
    let words: Vec<Port> = ["top", "middle", "top", "bottom"]
        .into_iter()
        .map(|w| {
            let source = given_text(ctx, w);
            wiring.hidden(source)
        })
        .collect();
    let valigns = (0..n)
        .map(|i| {
            let place = wiring.hidden(out(n + 3 + i).source);
            let mut inputs = vec![place];
            inputs.extend(words.iter().copied());
            Wire::computed(
                OpSpec::Sym(crate::program::SymKind::PlaceText { n: 3 }),
                inputs,
            )
        })
        .collect();
    wiring.set_sequence("vAligns", valigns);
    Ok([out(n), out(n + 1), out(n + 2)])
}

/// A text written as a literal, as a source.
fn given_text(ctx: &mut PlanCtx<'_, '_>, text: &str) -> Source {
    Source::Leaf(Leaf::GivenText(Some(ctx.intern(text))))
}

#[cfg(all(test, feature = "testing"))]
#[path = "side_by_side.spec.rs"]
mod spec;

/// A text no reader's change reaches (ATTRIBUTES-2.1): the given text
/// joined, which has no way back.
pub(super) fn fixed_text(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, text: &str) -> Wire {
    let id = ctx.intern(text);
    let given = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id))));
    crate::components::values::join(vec![given], false).into()
}
