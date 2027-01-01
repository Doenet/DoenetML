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
    flags: [copyable, value_is_list, compares_unordered],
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
        // What a full simplify of its value assumes, as written, else the
        // blank, as a `<math>`'s (ADR 0102); made only where read.
        assumptions: by_planner { derived, expr_of: assumptions },
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),        ..anchor
    }
    attributes {
        // How its value is typeset, as a `<math>`'s.
        renderMode: Choice(&["inline", "display"]),
        // How its text is read, as a `<math>`'s (ADR 0083, 0104), as the current
        // core's.
        format: Text,
        splitSymbols: Bool(true),
        functionSymbols: Text,
        parseScientificNotation: Bool(false),
        // Done to its value after the operator, as the current core's
        // (#2866).
        simplify: Text,
        expand: OnOrRef,
        createVectors: On,
        createIntervals: On,
        // What a full simplify of its value assumes (ADR 0102).
        assumptions: Math,
    }
    children: Value,
    planner: Plan(plan),
}

/// Its `expr`: `SetToList` of its children held as math.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ctx.component_type());
    // Its text read as a `<math>`'s, by its `format`, `splitSymbols`,
    // `functionSymbols` and `parseScientificNotation`, with the references
    // its `referencesAreFunctionSymbols` names function symbols (#2986).
    let children = &attrs.children;
    let read = match children.value {
        ChildValue::Text { .. } | ChildValue::Math if children.element.is_none() => {
            over_math::reading(ctx, &children.nodes)
        }
        _ => None,
    };
    let held = match read {
        Some(opts) => {
            let id = ctx.math_read_with(&children.nodes, opts)?;
            Some(wiring.hidden(Source::sym_expr(id, crate::program::Post::None)))
        }
        None => held(ctx, &mut wiring, children)?,
    };
    let expr = match held {
        Some(held) => {
            let list = Wire::computed(OpSpec::Sym(SymKind::SetToList), vec![held]);
            over_math::done_after_assuming(
                ctx,
                &mut wiring,
                list,
                attrs.simplify.as_deref(),
                attrs.expand,
                (attrs.createVectors, attrs.createIntervals),
                attrs.assumptions.as_deref(),
            )?
        }
        None => (Wire::absent(), Wire::absent()),
    };
    let (expr, assumptions) = expr;
    let value = over_math::value(&mut wiring, at.expr, Wire::absent());
    wiring.set_planned(Planned {
        expr,
        value,
        unordered: Wire::constant(1.0),
        assumptions,
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "convert_set_to_list.spec.rs"]
mod spec;
