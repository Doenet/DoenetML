//! `<electronConfiguration>`: a math written as an electron configuration,
//! as the current core's `ElectronConfiguration.js`.

use super::chem;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::components::operators::over_math;
use crate::components::values::math::wiring_of_type;
use crate::error::{Error, Result};
use crate::program::Post;
use crate::sym::Chem;

component! {
    /// `<electronConfiguration>1s^2 2s^2</electronConfiguration>`: a math,
    /// unsimplified, drawn with its orbitals spaced apart
    /// (`1s^{2}~2s^{2}`), and its `text` with the counts as superscripts
    /// (`1s² 2s²`). An atom's `electronConfiguration` is one
    /// (`<electronConfiguration extend="$atom.electronConfiguration"/>`).
    tags: ["electronConfiguration"],
    flags: [copyable],
    text: Math(expr, value),
    settle: FromMathText(settled_type),
    extend_value: Expr(extended),
    default_prop: value,
    props {
        expr: children { rendered, expr_of: expr },
        value: children { rendered, expr_of: expr },
        latex: computed(chem(Chem::ConfigLatex), [expr]) { text, rendered },
        text: computed(chem(Chem::ConfigText), [expr]) { text },
        // Attributes read back as the current core shows them (ADR 0124).
        format: echo_choice(&["text", "latex"]),
        simplify: echo_choice(crate::components::values::math::SIMPLIFY),
        expand: echo("false"),
        renderMode: echo_choice(&["inline", "display"]),
        createVectors: echo("false"),
        createIntervals: echo("false"),
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        displayBlanks: echo("true"),
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        // Whether its value is compared in any order, as a `<math>`'s: as
        // written, else not given (#2866).
        unordered: display,
        // Its `assumptions` as written, else the blank; made only where
        // read (ADR 0127).
        assumptions: by_planner { derived, expr_of: assumptions },
        // Where it is drawn in a graph, as a `<math>` is (#2866).
        ..anchor
    }
    combined_props {
        anchor: [anchorX, anchorY],
    }
    // How it is typeset, inline or display: its view's, as a `<math>`'s
    // (#2866).
    presentation { renderMode }
    // A `<math>`'s that change nothing of a configuration. Its `simplify`
    // and `expand` are refused: they would multiply its orbitals.
    attributes {
        unordered: Flag(false),
        createVectors: On,
        createIntervals: On,
        assumptions: Math,
    }
    children: Math,
    planner: Plan(plan),
}

/// A configuration is one expression whatever its text.
fn settled_type(_: &[Token]) -> ComponentType {
    ComponentType::ElectronConfiguration
}

/// A configuration that `extend="$x.prop"` makes of the value: expression
/// `id`, as a math's.
fn extended(id: ExprId, _: crate::program::Post) -> Vec<Source> {
    wiring_of(id).finish().0
}

/// Its wiring over expression `id`, with no `assumptions`.
fn wiring_of(id: ExprId) -> ElemWiring {
    let mut wiring = wiring_of_type(ComponentType::ElectronConfiguration, id, Post::None);
    wiring.set_planned([(Props::PORTS.assumptions, Wire::absent())]);
    wiring
}

/// A math cell of its children, as written.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let ParsedMath::Expr(id) = ctx.parsed_math()? else {
        return Err(Error::Unsupported(
            "<electronConfiguration> written as a tuple".into(),
        ));
    };
    let attrs = Attrs::of(ctx.record());
    let mut wiring = wiring_of(id);
    let assumptions = attrs.assumptions.as_deref();
    let (_, prop) =
        over_math::assuming(ctx, &mut wiring, assumptions, None, false, Wire::absent())?;
    wiring.set_planned([(Props::PORTS.assumptions, prop)]);
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "electron_configuration.spec.rs"]
mod spec;
