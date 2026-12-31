//! `<pegboard>`: a lattice of pegs drawn over the whole of its graph,
//! `dx` by `dy` from (`xOffset`, `yOffset`), as the current core's
//! `Pegboard.js`. Its values are its attributes, read by the renderer and
//! by a reference (`$pb.xOffset`).

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::geometry::{Takes, setting};
use crate::error::Result;

component! {
    /// `<pegboard dx="1" dy="1" xOffset="0" yOffset="0"/>`: pegs at every
    /// `(xOffset + i dx, yOffset + j dy)` the graph shows.
    tags: ["pegboard"],
    flags: [copyable],
    renders: InGraph,
    props {
        // Its spacings: 1 where none is written, or one that is 0 or no
        // number (#5234).
        dx: by_planner { rendered },
        dy: by_planner { rendered },
        xOffset: by_planner { rendered },
        yOffset: by_planner { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
    }
    attributes {
        dx: Scalar,
        dy: Scalar,
        xOffset: Scalar,
        yOffset: Scalar,
    }
    planner: Plan(plan),
}

/// Its spacings, each as the pegs use it: the value written while it is
/// a number other than 0, else 1 (DIAGNOSTICS-2.8, #5234). One a reader
/// decides has an info at it, at load (DIAGNOSTICS-2.9).
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    for name in ["dx", "dy"] {
        ctx.info_if_reader_decides(
            name,
            crate::diagnostics::Meanwhile::Default("1"),
            &format!("`{name}` is read from what a reader enters: while that is 0 or no number, 1 is used"),
        );
    }
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ctx.component_type());
    let dx = setting(ctx, &mut wiring, "dx", attrs.dx, 1.0, Takes::NonZero);
    let dy = setting(ctx, &mut wiring, "dy", attrs.dy, 1.0, Takes::NonZero);
    let offset = |given: Option<Source>, a: Attr| {
        Wire::attr(a, given).unwrap_or_else(|| Wire::constant(0.0))
    };
    wiring.set_planned(Planned {
        dx,
        dy,
        xOffset: offset(attrs.xOffset, attr::xOffset),
        yOffset: offset(attrs.yOffset, attr::yOffset),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "pegboard.spec.rs"]
mod spec;
