//! `<equilibriumLine>`: a line of a dynamical system that is stable or
//! not, planned as a line (`line.rs`). A renderer draws it solid when
//! stable and dashed when not; with `switchable`, a click switches it.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::program::SymKind;

component! {
    /// `<equilibriumLine stable="false" through="(1,2) (3,4)"/>`: a line
    /// with a 0/1 `stable` (1 by default), which the renderer's switch
    /// requests.
    tags: ["equilibriumLine"],
    flags: [copyable, located, value_in_text],
    props {
        // A line's props (`line.rs`), then `stable`.
        x1: by_planner { rendered },
        y1: by_planner { rendered },
        x2: by_planner { rendered },
        y2: by_planner { rendered },
        slope: by_planner,
        xIntercept: by_planner,
        yIntercept: by_planner,
        coeffvar1: by_planner,
        coeffvar2: by_planner,
        coeff0: by_planner,
        basedOnDirection: by_planner { rendered },
        equation: by_planner { expr_of: equation },
        // A boolean in the current core; here a 0/1 cell.
        stable: by_planner { interactive, rendered },
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        // Before `hide`, away from a line's `label`, which the line's
        // planner fills where the index is the same.
        label: display { text },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        labelPosition: choice(crate::components::LINE_LABEL_POSITIONS) { rendered },
        // Whether a click switches it, which the renderer reads (#5536).
        switchable: by_planner { rendered, boolean },
        // Its points' coordinates: two, as its points' are here (#2989).
        numDimensions: computed(OpSpec::Copy, [(2.0)]),
        // Whether a reader may drag it (ADR 0070): true unless written
        // false, or false on a container around it. Last, set by name
        // after the table's start is planned by position.
        draggable: by_planner { rendered, boolean },
        // A line's (`line.rs`): how its equation's numbers show (ADR 0058),
        // its equation as text and as LaTeX, derived (ADR 0127), and its
        // equation's variables.
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: display,
        text: computed(
            OpSpec::Sym(SymKind::MathText { latex: false, number: false, rounded: false, plain: false }),
            [equation, equation, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks]
        ) { text, derived },
        latex: computed(
            OpSpec::Sym(SymKind::MathText { latex: true, number: false, rounded: false, plain: false }),
            [equation, equation, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks]
        ) { text, derived },
    }
    list {
        names: [points, endpoints],
        item: point,
        points: [[x1, y1], [x2, y2]],
        // A whole-line drag requests both points.
        interactive: true,
        sequences: [variables],
    }
    alternate_names {
        // As the current core spells them.
        coeffVar1: coeffvar1,
        coeffVar2: coeffvar2,
    }
    presentation { lineWidth, applyStyleToLabel, maskLabel }
    // A point constrained to it is projected onto it.
    constrain_target { ports: [x1, y1, x2, y2], shape: Line }
    attributes {
        through: PlanarPoints,
        slope: Scalar,
        parallelTo: Point,
        perpendicularTo: Point,
        equation: Math,
        variables: Text,
        stable: Flag(true),
        draggable: Flag(true),
        switchable: Flag(false),
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042), as on a line's.
    actions { lineClicked: super::point::nothing [Click], lineFocused: super::point::nothing [Focus] }
    params {
        DIST,
        ESS1X, ESS1Y, ESS2X, ESS2Y,
    }
    children: Math,
    planner: Plan(plan),
}

// Planned as a line, whose table, attributes and parameters it starts
// with.
const _: () = {
    use super::line;
    assert!(
        Props::AT.x1 == line::Props::AT.x1
            && Props::AT.equation == line::Props::AT.equation
            && Props::AT.stable == line::Props::AT.equation + 1,
        "an equilibrium line's props must start as a line's"
    );
    assert!(
        attr::through.index() == line::attr::through.index()
            && attr::slope.index() == line::attr::slope.index()
            && attr::parallelTo.index() == line::attr::parallelTo.index()
            && attr::perpendicularTo.index() == line::attr::perpendicularTo.index()
            && attr::equation.index() == line::attr::equation.index()
            && attr::variables.index() == line::attr::variables.index(),
        "an equilibrium line's attributes must start as a line's"
    );
};

/// Plans it as a line, with `stable` a 0/1 cell: a bare or literal flag,
/// or a bound cell, which a copy inherits.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let stable = Attrs::of(ctx.record()).stable;
    let stable = Wire::scalar(stable, GivenId::Attr(attr::stable, 0));
    let switchable = Attrs::of(ctx.record()).switchable;
    let switchable = Wire::scalar(switchable, GivenId::Attr(attr::switchable, 0));
    let draggable = Attrs::of(ctx.record()).draggable;
    let draggable = Wire::scalar(ctx.draggable(draggable)?, GivenId::Attr(attr::draggable, 0));
    let (mut wiring, _) = super::line::plan_as(ctx, ComponentType::EquilibriumLine, vec![stable])?;
    wiring.set_prop(Props::PORTS.draggable, draggable);
    wiring.set_prop(Props::PORTS.switchable, switchable);
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "equilibrium_line.spec.rs"]
mod spec;
