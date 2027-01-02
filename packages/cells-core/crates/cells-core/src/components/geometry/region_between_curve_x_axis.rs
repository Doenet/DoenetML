//! `<regionBetweenCurveXAxis>`: the region between a function's graph and
//! the x-axis over an interval, as the current core's
//! `RegionBetweenCurveXAxis.js`; planned, and held a point constrained to
//! it, as `<regionBetweenCurves>` is (`region_between_curves.rs`).

use super::region_between_curves::{boundary_values, function_props, sample_function};
use crate::compile::api::*;
use crate::components::define::*;
use crate::components::{ComponentType, ConstrainTarget};
use crate::error::{Error, Result};

component! {
    /// `<regionBetweenCurveXAxis function="$f" boundaryValues="a b"/>`: the
    /// points between the graph of `f` and the x-axis over `[a, b]` (`[0,
    /// 1]` by default).
    tags: ["regionBetweenCurveXAxis"],
    // A reference to it, in another graph, is a region there (#4960).
    flags: [copyable],
    renders: InGraph,
    props {
        boundaryValue1: by_planner { rendered },
        boundaryValue2: by_planner { rendered },
        // Whether it has a function of one input with one output.
        haveFunction: by_planner { boolean, rendered },
        function1: by_planner { rendered },
        variable1: by_planner { rendered },
        domainMin1: by_planner { rendered },
        domainMax1: by_planner { rendered },
        domainMinClosed1: by_planner { rendered },
        domainMaxClosed1: by_planner { rendered },
        // Always 1: its function's samples are there.
        curve: by_planner { rendered },
        // Its function's `SAMPLES` values over its interval, evenly spaced
        // from its lower end to its upper: what a renderer shades down to
        // the axis.
        samples1: by_planner { rendered, sampled: curve },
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
    combined_props {
        boundaryValues: [boundaryValue1, boundaryValue2],
    }
    // Its style overrides (ADR 0084), over its style's.
    presentation { fillOpacity, fillPatternOpacity, fillStyle, applyStyleToLabel, maskLabel }
    constrain_target { by_element: constrain_target }
    attributes {
        boundaryValues: Scalars,
        function: Ref,
    }
    children: None,
    planner: Plan(plan),
}

/// What a point constrained to it is held in: the region over the axis.
fn constrain_target(
    _ctx: &mut PlanCtx<'_, '_>,
    _p: RefId,
    _record: &Record,
) -> Result<ConstrainTarget> {
    Ok(ConstrainTarget::Region {
        x_axis: true,
        flipped: false,
    })
}

/// Its interval and the function its `function` names; without one
/// written, an error (#5235), and with one that names no function, no
/// function, as the current core's `haveFunction` false.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ComponentType::RegionBetweenCurveXAxis);
    let [b1, b2] = boundary_values(ctx, &mut wiring, attrs.boundaryValues, attr::boundaryValues)?;
    let has_function = attrs.function.is_some();
    // None written: an attribute it can't work without, an error at it,
    // boxing it (DIAGNOSTICS-2.1, #5235).
    if !has_function && ctx.written_attr_nodes("function").is_none() {
        return Err(Error::MissingAttribute {
            tag: "regionBetweenCurveXAxis".into(),
            attr: "function".into(),
            why: "with no function, there is no region".into(),
        });
    }
    let (f, have) = match attrs.function {
        Some(p) => function_props(ctx, &mut wiring, p)?,
        None => (
            [
                Wire::absent(),
                Wire::absent(),
                Wire::absent(),
                Wire::absent(),
                Wire::absent(),
                Wire::absent(),
            ],
            Wire::constant(0.0),
        ),
    };
    let [g, v, lo, hi, loc, hic] = f;
    let at = Props::PORTS;
    let samples1 = if has_function {
        sample_function(
            &mut wiring,
            [at.boundaryValue1, at.boundaryValue2],
            at.function1,
            at.variable1,
            [
                at.domainMin1,
                at.domainMax1,
                at.domainMinClosed1,
                at.domainMaxClosed1,
            ],
        )
    } else {
        Wire::absent()
    };
    wiring.set_planned(Planned {
        boundaryValue1: b1,
        boundaryValue2: b2,
        haveFunction: have,
        function1: g,
        variable1: v,
        domainMin1: lo,
        domainMax1: hi,
        domainMinClosed1: loc,
        domainMaxClosed1: hic,
        curve: Wire::constant(1.0),
        samples1,
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "region_between_curve_x_axis.spec.rs"]
mod spec;
