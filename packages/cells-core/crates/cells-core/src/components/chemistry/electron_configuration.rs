//! `<electronConfiguration>`: a math written as an electron configuration,
//! as the current core's `ElectronConfiguration.js`.

use super::chem;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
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
        // Where it is drawn in a graph, as a `<math>` is (#2866).
        ..anchor
    }
    combined_props {
        anchor: [anchorX, anchorY],
    }
    // How it is typeset, inline or display: its view's, as a `<math>`'s
    // (#2866).
    presentation { renderMode }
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
    wiring_of_type(ComponentType::ElectronConfiguration, id, Post::None)
        .finish()
        .0
}

/// A math cell of its children, as written.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let ParsedMath::Expr(id) = ctx.parsed_math()? else {
        return Err(Error::Unsupported(
            "<electronConfiguration> written as a tuple".into(),
        ));
    };
    Ok(wiring_of_type(
        ComponentType::ElectronConfiguration,
        id,
        Post::None,
    ))
}

#[cfg(all(test, feature = "testing"))]
#[path = "electron_configuration.spec.rs"]
mod spec;
