//! `<convertSetToList>`: a set's distinct entries as a list, as the
//! current core's `ConvertSetToList` (`MathOperators.js`).

use super::extract_math::held_math;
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
        ..anchor
    }
    children: Value,
    planner: Plan(plan),
}

/// Its `expr`: `SetToList` of its children held as math.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ctx.component_type());
    let expr = match held_math(ctx, &mut wiring, &attrs.children)? {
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
