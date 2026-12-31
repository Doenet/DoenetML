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
    sequence: [widths, vAligns],
    props {
        // Each margin, left and right, and the gap between panels, in
        // percent of the row.
        margin1: by_planner { rendered },
        margin2: by_planner { rendered },
        gapWidth: by_planner { rendered },
        // Sizes are percents here, as the current core's always are.
        absoluteMeasurements: echo("false"),
    }
    combined_props {
        margins: [margin1, margin2],
    }
    presentation { width, widths, margins, valign, valigns }
    planner: Plan(plan),
}

/// Its layout from its attributes as written, else its `<sbsGroup>`'s, as
/// the view resolves it (`view/layout.rs`): one width and alignment per
/// panel, the margins and the gap. Panels it can't count here (a group
/// or a repeat among its children) leave each absent.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // One read from what a reader enters may be no value it takes, read
    // as not written, whole: an info at it, at load (DIAGNOSTICS-2.9,
    // #5180).
    for name in ["width", "widths", "margins", "vAlign", "vAligns"] {
        ctx.info_if_reader_decides(
            name,
            crate::diagnostics::Meanwhile::Unwritten,
            &format!("`{name}` is read from what a reader enters. While that is no value it takes, it is read as not written."),
        );
    }
    // A value written that can't be read is an error at it, read as not
    // written, whole (`sideBySide.widths`, DIAGNOSTICS-2.8).
    for (name, readable) in [
        ("width", table_layout::sizes_readable as fn(&str) -> bool),
        ("widths", table_layout::sizes_readable),
        ("margins", table_layout::margins_readable),
        ("vAlign", table_layout::valigns_readable),
        ("vAligns", table_layout::valigns_readable),
    ] {
        if let Some(text) = ctx.written_attr_text(name)
            && !readable(&text)
        {
            let (attr, text) = (name.to_string(), text.trim().to_string());
            ctx.error_not_boxing(&if name.starts_with("vAlign") {
                crate::error::Error::BadKeyword {
                    attr,
                    text,
                    allowed: "top, middle, bottom".into(),
                }
            } else {
                crate::error::Error::BadSize { attr, text }
            });
        }
    }
    let Some(n) = ctx.panel_count() else {
        let mut wiring = ElemWiring::with_list(ComponentType::SideBySide, 0);
        wiring.set_planned(Planned {
            margin1: Wire::absent(),
            margin2: Wire::absent(),
            gapWidth: Wire::absent(),
        });
        return Ok(wiring);
    };
    // Written with a reference (`widths="$(w1)% $(w2)%"`, ATTRIBUTES-1.3,
    // #3010): the layout follows it as the document runs.
    if LAYOUT.iter().any(|&name| {
        ctx.written_attr_text(name).is_none() && ctx.written_attr_nodes(name).is_some()
    }) {
        return plan_live(ctx, n);
    }
    // What it doesn't write, what it extends writes (REFERENCES-1.5), as
    // the view reads it.
    let own = |name: &str| {
        ctx.written_attr_text(name).or_else(|| {
            ctx.written_attr_nodes(name)
                .is_none()
                .then(|| ctx.extend_attr_text(name))
                .flatten()
        })
    };
    let group = |name: &str| {
        ctx.enclosing_attr(|ty| ty == ComponentType::SbsGroup, name)
            .flatten()
    };
    let (widths, width) = (own("widths"), own("width"));
    let (g_widths, g_width) = (group("widths"), group("width"));
    let group_widths = widths_written(g_widths.as_deref(), g_width.as_deref(), n);
    let specified_widths: Vec<Option<f64>> = widths_written(widths.as_deref(), width.as_deref(), n)
        .into_iter()
        .enumerate()
        .map(|(i, w)| match w {
            Some(w) => w,
            None => group_widths.get(i).copied().flatten().flatten(),
        })
        .collect();
    let specified_margins = margins_written(own("margins").as_deref())
        .or_else(|| margins_written(group("margins").as_deref()))
        .unwrap_or_else(|| vec![None, None]);
    let group_valigns = valigns_written(group("valigns").as_deref(), group("valign").as_deref(), n);
    let valigns: Vec<String> =
        valigns_written(own("valigns").as_deref(), own("valign").as_deref(), n)
            .into_iter()
            .enumerate()
            .map(|(i, v)| {
                v.or_else(|| group_valigns.get(i).cloned().flatten())
                    .unwrap_or_else(|| "top".into())
            })
            .collect();
    let (widths, margins, gap) = fit_panels(n, &specified_widths, &specified_margins);
    let mut wiring = ElemWiring::with_list(ComponentType::SideBySide, n);
    wiring.set_sequence("widths", widths.into_iter().map(Wire::constant).collect());
    let valigns = valigns
        .iter()
        .map(|v| fixed_text(ctx, &mut wiring, v))
        .collect();
    wiring.set_sequence("vAligns", valigns);
    wiring.set_planned(Planned {
        margin1: Wire::constant(margins[0]),
        margin2: Wire::constant(margins[1]),
        gapWidth: Wire::constant(gap),
    });
    Ok(wiring)
}

/// The layout attributes, in the order `SymKind::PanelLayout` reads them.
const LAYOUT: [&str; 5] = ["widths", "width", "margins", "vAligns", "vAlign"];

/// Its layout from attributes one of which is written with a reference:
/// each attribute's text, its references' values joined into it as a
/// `<text>`'s are, and its `<sbsGroup>`'s as written, read as the document
/// runs (`SymKind::PanelLayout`), as the view reads a layout written as
/// literal text (`view/layout.rs`, which reads these props for it).
fn plan_live(ctx: &mut PlanCtx<'_, '_>, n: usize) -> Result<ElemWiring> {
    // Its outputs, two a panel and three, are counted in a byte.
    let Some(n8) = u8::try_from(n).ok().filter(|&n| n <= 126) else {
        return Err(crate::error::Error::Unsupported(format!(
            "a <sideBySide> of {n} panels whose layout is written with a reference"
        )));
    };
    let mut wiring = ElemWiring::with_list(ComponentType::SideBySide, n);
    let mut args = Vec::with_capacity(2 * LAYOUT.len());
    for name in LAYOUT {
        let source = match (ctx.written_attr_text(name), ctx.written_attr_nodes(name)) {
            (Some(text), _) => given_text(ctx, &text),
            (None, None) if let Some(text) = ctx.extend_attr_text(name) => given_text(ctx, &text),
            (None, Some(nodes)) => {
                let children = crate::compile::ir::record::ValueChildren {
                    nodes: nodes.into(),
                    value: crate::compile::ir::record::ChildValue::Math,
                    element: None,
                    references: 1,
                };
                ctx.content_joined(
                    &children,
                    &mut wiring,
                    crate::components::values::text::text_of,
                )?
                .unwrap_or_else(Source::absent)
            }
            (None, None) => Source::absent(),
        };
        args.push(wiring.hidden(source));
    }
    for name in LAYOUT {
        let source = match ctx
            .enclosing_attr(|ty| ty == ComponentType::SbsGroup, name)
            .flatten()
        {
            Some(text) => given_text(ctx, &text),
            None => Source::absent(),
        };
        args.push(wiring.hidden(source));
    }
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
    wiring.set_planned(Planned {
        margin1: out(n),
        margin2: out(n + 1),
        gapWidth: out(n + 2),
    });
    Ok(wiring)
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
