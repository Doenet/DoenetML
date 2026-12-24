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
    flags: [container],
    list_item: Panels,
    sequence: [widths, vAligns] quiet [widths, vAligns],
    props {
        // Each margin, left and right, and the gap between panels, in
        // percent of the row.
        margin1: by_planner,
        margin2: by_planner,
        gapWidth: by_planner,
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
    let Some(n) = ctx.child_count() else {
        let mut wiring = ElemWiring::with_list(ComponentType::SideBySide, 0);
        wiring.set_planned(Planned {
            margin1: Wire::absent(),
            margin2: Wire::absent(),
            gapWidth: Wire::absent(),
        });
        return Ok(wiring);
    };
    let own = |name: &str| ctx.written_attr_text(name);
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

#[cfg(all(test, feature = "testing"))]
#[path = "side_by_side.spec.rs"]
mod spec;

/// A text no reader's change reaches (ATTRIBUTES-2.1): the given text
/// joined, which has no way back.
fn fixed_text(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, text: &str) -> Wire {
    let id = ctx.intern(text);
    let given = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id))));
    crate::components::values::join(vec![given], false).into()
}
