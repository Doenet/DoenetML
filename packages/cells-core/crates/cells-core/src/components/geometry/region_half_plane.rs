//! `<regionHalfPlane>`: the half-plane on one side of a vertical or
//! horizontal line, a target a point may be constrained to, as the current
//! core's `RegionHalfPlane.js`. It is drawn nowhere.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<regionHalfPlane boundaryValue="0" horizontal greaterThan/>`: the
    /// points with `x` (when `horizontal`, bounded by the vertical line
    /// `x = boundaryValue`) or `y` (bounded by the horizontal line) at
    /// least `boundaryValue` (`greaterThan`) or at most it. A point
    /// constrained to it is left alone inside it and moved onto its
    /// boundary from outside.
    tags: ["regionHalfPlane"],
    flags: [copyable],
    renders: Never,
    props {
        horizontal: by_planner { boolean },
        boundaryValue: by_planner,
        greaterThan: by_planner { boolean },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
    }
    // How its label would be drawn, which it is nowhere.
    presentation { maskLabel, applyStyleToLabel }
    constrain_target { ports: [horizontal, boundaryValue, greaterThan], shape: HalfPlane }
    attributes {
        horizontal: Flag(true),
        boundaryValue: Scalar,
        greaterThan: Flag(true),
    }
    planner: Plan(plan),
}

/// Its three values from its attributes: flags, and a number 0 when not
/// given.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // A boundary a reader may leave no number holds no point meanwhile
    // (DIAGNOSTICS-2.9, #5180).
    ctx.info_if_reader_decides(
        "boundaryValue",
        crate::diagnostics::Meanwhile::Blank,
        "`boundaryValue` is read from what a reader enters: while it is no number, the region holds no point",
    );
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ComponentType::RegionHalfPlane);
    wiring.set_planned(Planned {
        horizontal: Wire::scalar(attrs.horizontal, GivenId::Attr(attr::horizontal, 0)),
        boundaryValue: Wire::attr(attr::boundaryValue, attrs.boundaryValue)
            .unwrap_or_else(|| Wire::constant(0.0)),
        greaterThan: Wire::scalar(attrs.greaterThan, GivenId::Attr(attr::greaterThan, 0)),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "region_half_plane.spec.rs"]
mod spec;
