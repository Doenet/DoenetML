//! `<convertSetToList>`: a set's distinct entries as a list, as the
//! current core's `ConvertSetToList` (`MathOperators.js`).

use super::math_operand::held;
use super::over_math;
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::program::SymKind;

component! {
    /// `<convertSetToList>{1, 2, 3, 2, 1}</convertSetToList>`: the
    /// distinct entries of the set its children are, in order, as a list
    /// (`1, 2, 3`); anything else as it is. It compares in any order
    /// (`unordered`), as the current core's.
    tags: ["convertSetToList"],
    flags: [copyable],
    value: Math(expr),
    props {
        expr: by_planner { rendered, expr_of: expr },
        value: by_planner { rendered, expr_of: expr },
        unordered: by_planner { boolean },
        // Attributes read back as the current core shows them (ADR 0124).
        format: echo_choice(&["text", "latex"]),
        simplify: echo_choice(crate::components::values::math::SIMPLIFY),
        expand: echo("false"),
        renderMode: echo_choice(&["inline", "display"]),
        createVectors: echo("false"),
        createIntervals: echo("false"),
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        // How its value shows (ADR 0058), as a `<math>`'s.
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: echo("true"),
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),        ..anchor
    }
    attributes {
        // How its value is typeset, as a `<math>`'s.
        renderMode: Choice(&["inline", "display"]),
    }
    children: Value,
    planner: Plan(plan),
}

/// Its `expr`: `SetToList` of its children held as math.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ctx.component_type());
    let expr = match held(ctx, &mut wiring, &attrs.children)? {
        Some(held) => Wire::computed(OpSpec::Sym(SymKind::SetToList), vec![held]),
        None => Wire::absent(),
    };
    let value = over_math::value(&mut wiring, at.expr, Wire::absent());
    wiring.set_planned(Planned {
        expr,
        value,
        unordered: Wire::constant(1.0),
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "convert_set_to_list.spec.rs"]
mod spec;
