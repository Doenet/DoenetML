//! `<equilibriumCurve stable="false" through="(1,2) (3,4)"/>`: a curve of
//! a dynamical system that is stable or not, planned as a `<curve>`
//! (ADR 0049). A renderer draws it solid when stable and dashed when not;
//! with `switchable`, a click switches it.

use super::curve::{self as plain, constrain_target as curve_target, plan_curve};
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// A curve with a 0/1 `stable` (1 by default), which the renderer's
    /// switch requests.
    tags: ["equilibriumCurve"],
    flags: [copyable, located],
    renders: InGraph,
    props {
        // A curve's props, then `stable`.
        curveType: by_planner { rendered, text },
        parMin: by_planner { rendered },
        parMax: by_planner { rendered },
        xmin: by_planner { rendered },
        xmax: by_planner { rendered },
        curve: by_planner { rendered },
        parametric: by_planner { rendered },
        samples: by_planner { rendered, sampled: curve },
        samplesX: by_planner { rendered, sampled: parametric },
        functionExpr: by_planner { rendered },
        variable: by_planner,
        domainMin: by_planner { rendered },
        domainMax: by_planner { rendered },
        domainMinClosed: by_planner { rendered },
        domainMaxClosed: by_planner { rendered },
        flipFunction: by_planner { rendered },
        variableForChild: by_planner,
        splineForm: by_planner,
        splineTension: by_planner,
        functionExpr2: by_planner { rendered },
        variable2: by_planner,
        domainMin2: by_planner { rendered },
        domainMax2: by_planner { rendered },
        domainMinClosed2: by_planner { rendered },
        domainMaxClosed2: by_planner { rendered },
        evalExpr: by_planner { rendered },
        // The spline of an interpolated function it is the graph of, as the
        // function's own (`splineKnots`), what the PreFigure drawing reads
        // (CORE-REQUESTS row 191); then a parametric curve's second's.
        splineKnots: by_planner { rendered, private },
        splineCoefficients: by_planner { rendered, private },
        splineKnots2: by_planner { rendered, private },
        splineCoefficients2: by_planner { rendered, private },
        // A boolean in the current core; here a 0/1 cell.
        stable: by_planner { interactive, rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        labelPosition: choice(crate::components::POINT_LABEL_POSITIONS) { rendered },
        numDiscretizationPoints: echo("1000"),
        periodic: by_planner { boolean },
        extrapolateBackward: by_planner { rendered, boolean },
        extrapolateForward: by_planner { rendered, boolean },
        showCoordsWhenDragging: echo("true"),
        // Whether a click switches it, which the renderer reads (#5536).
        switchable: by_planner { rendered, boolean },
        // Its points' coordinates: two, as its points' are here (#2989).
        numDimensions: computed(OpSpec::Copy, [(2.0)]),
        // Whether a reader may drag it (ADR 0070): true unless written
        // false, or false on a container around it. Last, set by name
        // after the table's start is planned by position.
        draggable: by_planner { rendered, boolean },
        // A curve's analysis and extrapolate modes (`plan_spline_extras`).
        xCriticalPoints: by_planner { derived, expr_when: xCriticalPoints },
        numXCriticalPoints: by_planner { derived },
        yCriticalPoints: by_planner { derived, expr_when: yCriticalPoints },
        numYCriticalPoints: by_planner { derived },
        curvatureChangePoints: by_planner { derived, expr_when: curvatureChangePoints },
        numCurvatureChangePoints: by_planner { derived },
        // Every control vector, and every control point: each through
        // point's two sides in turn (ADR 0091, amended).
        controlVectors: by_planner { derived, expr_when: controlVectors },
        controlPoints: by_planner { derived, expr_when: controlPoints },
        // The same, each through point's two sides a pair, for a second
        // index that a value gives (`$c.controlVectors[2][$n]`, #5265).
        controlVectorSides: by_planner { derived, private, expr_when: controlVectors },
        controlPointSides: by_planner { derived, private, expr_when: controlPoints },
        extrapolateBackwardMode: by_planner { text, derived },
        extrapolateForwardMode: by_planner { text, derived },
    }
    list {
        names: [throughPoints, through],
        item: throughPoint,
        coords: [throughX, throughY],
        alternate_name: throughPointX,
        attribute: through,
        interactive: true,
        rendered: true,
        // A curve's (ADR 0091).
        sequences: [vectorControlDirections, hiddenControls, controlDirectionWords],
        // The current core names only the groups.
        unnamed: [
            controlDirectionWords,
            previousControls,
            nextControls,
            previousControlPoints,
            nextControlPoints,
        ],
        point_sequences: [
            previousControls,
            nextControls,
            previousControlPoints,
            nextControlPoints,
        ],
        groups: [
            controlVectors: [previousControls, nextControls],
            controlPoints: [previousControlPoints, nextControlPoints],
        ],
    }
    // As a curve's.
    alternate_names { vectorControlDirections: controlDirectionWords }
    presentation { lineWidth, fillOpacity, fillPatternOpacity, fillStyle, applyStyleToLabel, maskLabel, showCoordsWhenDragging }
    // As a curve's (ADR 0087).
    constrain_target { by_element: curve_target }
    attributes {
        through: PlanarPoints,
        parMin: Scalar,
        parMax: Scalar,
        variable: Math,
        splineTension: Scalar,
        splineForm: ChoiceOrRef(&super::curve::FORMS),
        flipFunction: Flag(false),
        extrapolateBackward: OptFlag,
        extrapolateForward: OptFlag,
        periodic: Flag(false),
        nearestPointAsCurve: LiteralFlag,
        stable: Flag(true),
        draggable: Flag(true),
        // Read back as written (its echo), as a curve's.
        numDiscretizationPoints: Text,
        switchable: Flag(false),
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042), as on a curve's.
    actions { curveClicked: super::point::nothing [Click], curveFocused: super::point::nothing [Focus] }
    children: Math { functions: [Function], controls: [BezierControls] },
    planner: Plan(plan),
}

// Planned as a curve, whose table and attributes it starts with.
const _: () = {
    assert!(
        Props::AT.evalExpr == plain::Props::AT.evalExpr
            && Props::AT.stable == plain::Props::AT.evalExpr + 5,
        "an equilibrium curve's props must start as a curve's"
    );
    assert!(
        attr::through.index() == plain::attr::through.index()
            && attr::nearestPointAsCurve.index() == plain::attr::nearestPointAsCurve.index(),
        "an equilibrium curve's attributes must start as a curve's"
    );
};

/// Plans it as a curve, with `stable` a 0/1 cell.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let stable = Attrs::of(ctx.record()).stable;
    let stable = Wire::scalar(stable, GivenId::Attr(attr::stable, 0));
    let switchable = Attrs::of(ctx.record()).switchable;
    let switchable = Wire::scalar(switchable, GivenId::Attr(attr::switchable, 0));
    let draggable = Attrs::of(ctx.record()).draggable;
    let draggable = Wire::scalar(ctx.draggable(draggable)?, GivenId::Attr(attr::draggable, 0));
    let (mut wiring, mut wires) = plan_curve(ctx, ComponentType::EquilibriumCurve)?;
    let at = Props::PORTS;
    plain::plan_controls(
        ctx,
        &mut wiring,
        &mut wires.controls,
        [
            at.controlVectors,
            at.controlPoints,
            at.controlVectorSides,
            at.controlPointSides,
        ],
        None,
    );
    let ends = wires.ends.take();
    plain::plan_spline_extras(
        ctx,
        &mut wiring,
        wires.spline.take(),
        ends.clone(),
        [
            at.xCriticalPoints,
            at.numXCriticalPoints,
            at.yCriticalPoints,
            at.numYCriticalPoints,
            at.curvatureChangePoints,
            at.numCurvatureChangePoints,
            at.extrapolateBackwardMode,
            at.extrapolateForwardMode,
        ],
    );
    wires.finish(&mut wiring, [stable]);
    wiring.set_prop(Props::PORTS.draggable, draggable);
    plain::plan_flags(
        ctx,
        &mut wiring,
        &ends,
        [at.extrapolateBackward, at.extrapolateForward, at.periodic],
    );
    wiring.set_prop(Props::PORTS.switchable, switchable);
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "equilibrium_curve.spec.rs"]
mod spec;
