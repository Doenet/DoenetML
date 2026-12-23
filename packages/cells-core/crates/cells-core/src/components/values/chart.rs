//! `<chart>`: the data of a chart of one series of values, as the current
//! core's `Chart.js` reads it. The current core draws a chart with
//! PreFigure (`prefigureXML`), which the cells core has no renderer for,
//! so only what a chart *says* is kept: its `type`, its values and how
//! many there are. Its values are its children, as a `<numberList>`'s
//! (ADR 0041): pieces of text, numbers and math, each read as the number
//! it is.

use super::plan_list;
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<chart type="bar">4 9 2</chart>`: a chart of the values `4`, `9`
    /// and `2`. Its `type` is one of `bar`, `line`, `scatter`, `pie`,
    /// `box` and `histogram`; without one, or with any other, it has none
    /// and says so (`cells-chart-no-type`), as the current core draws
    /// nothing. Its values are `values` (`value1`, ...), `numValues` how
    /// many, and `numSeries` the one series they make.
    tags: ["chart"],
    flags: [copyable],
    // A chart says something only a short description tells a reader
    // who can't see it (DIAGNOSTICS-1.3, #4246).
    needs: Description,
    default_prop: values,
    props {
        numValues: list_len,
        // Read by the viewer, which names the chart by it.
        r#type: by_planner { rendered },
        numSeries: by_planner,
        hide: display,
        // Attributes read back as the current core shows them (ADR 0124).
        closed: echo_choice(&["left", "right"]),
        layout: echo_choice(&["grouped", "stacked"]),
        legend: echo("true"),
        legendPosition: echo_choice(&["outsideright=outsideRight", "outsidebottom=outsideBottom", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft"]),
        displayValues: echo("false"),
        markers: echo("true"),
        showBorder: echo("true"),
        displayMode: echo_choice(&["block", "inline"]),
        horizontalAlign: echo_choice(&["center", "left", "right"]),
        decorative: echo("false"),
    }
    list {
        names: [values],
        item: value,
        values: value of Number, entries: children,
    }
    attributes {
        r#type: Text,
        // Read by the current core's drawing alone.
        categories: Written,
    }
    children: List,
    planner: Plan(plan),
}

/// The types a chart may be (the current core's `DRAWABLE_TYPES`).
const TYPES: [&str; 6] = ["bar", "line", "scatter", "pie", "box", "histogram"];

/// The warning for a chart with no type it knows.
const NO_TYPE: &str = "cells-chart-no-type";

/// Its values from its children ([`plan_list`]); its type, lower-cased
/// and trimmed, when it is one of [`TYPES`], else none with a warning.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let (mut wiring, _) = plan_list(ctx, attrs.children, f64::INFINITY)?;
    let written = attrs.r#type.as_deref().map(|t| t.trim().to_lowercase());
    let r#type = match written.as_deref() {
        Some(t) if TYPES.contains(&t) => {
            let t = ctx.intern(t);
            Wire::given_text(GivenId::Attr(attr::r#type, 0), t)
        }
        Some(t) => {
            let w = ctx.warn(
                NO_TYPE,
                &format!(
                    "<chart type=\"{t}\"> is no chart type ({}): nothing is drawn",
                    TYPES.join(", ")
                ),
            );
            Wire::undefined(w)
        }
        None => {
            let w = ctx.warn(
                NO_TYPE,
                &format!(
                    "<chart> names no type ({}): nothing is drawn",
                    TYPES.join(", ")
                ),
            );
            Wire::undefined(w)
        }
    };
    wiring.set_planned(Planned {
        r#type,
        numSeries: Wire::constant(1.0),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "chart.spec.rs"]
mod spec;
