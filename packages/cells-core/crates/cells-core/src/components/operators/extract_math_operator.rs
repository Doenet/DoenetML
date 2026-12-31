//! `<extractMathOperator>` (ADR 0104): the top operator of the math its
//! children are, as text, as the current core's `ExtractMathOperator`
//! reads the math's tree ([`crate::sym::extract`]).

use super::extract_math::held_math;
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::program::SymKind;

component! {
    /// `<extractMathOperator>$e</extractMathOperator>`: the top operator
    /// of its children's math as text, as the current core's tree names
    /// it (`+`, `apply`, `tuple`); empty for a value with no operation.
    tags: ["extractMathOperator"],
    flags: [copyable],
    value: Text,
    props {
        value: by_planner { text, rendered },
        // Its text read as math, and that math's number, as a `<text>`'s
        // (#2866); made only where read (ADR 0127).
        math: by_planner { derived, expr_of: math },
        number: by_planner { derived },
        // Attributes read back as the current core shows them (ADR 0124).
        isLatex: echo("false"),
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        ..anchor
    }
    alternate_names {
        // `$t.text` is its value, as a `<text>`'s.
        text: value,
    }
    attributes {
        // Whether its text is LaTeX, as its `math` reads it, as a
        // `<text>`'s.
        isLatex: Bool(false),
    }
    children: Value,
    planner: Plan(plan),
}

/// Its `value`: a `MathOperator` of its children held as math, every
/// operator it may name interned now, so a tick makes no string.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ctx.component_type());
    for name in crate::sym::extract::OPERATORS {
        ctx.intern(name);
    }
    let value = match held_math(ctx, &mut wiring, &attrs.children)? {
        Some(held) => Wire::computed(OpSpec::Sym(SymKind::MathOperator), vec![held]),
        None => Wire::absent(),
    };
    let (math, number) = crate::components::values::text::math_of_text(
        ctx,
        &mut wiring,
        Props::PORTS.value,
        attrs.isLatex,
    );
    wiring.set_planned(Planned {
        value,
        math,
        number,
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "extract_math_operator.spec.rs"]
mod spec;
