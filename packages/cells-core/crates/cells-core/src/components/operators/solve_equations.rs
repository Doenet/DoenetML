//! `<solveEquations>`: the numerical solutions of the equation its
//! children are, in its first variable, as the current core's
//! `SolveEquations.js` searches them ([`crate::sym::solve`]).

use super::math_operand::held;
use crate::compile::api::*;
use crate::components::define::*;
use crate::components::values::curve::variables_of;
use crate::error::Result;
use crate::program::SymKind;

component! {
    /// `<solveEquations variables="y" minVar="-5" maxVar="5">y^3 = y</solveEquations>`:
    /// the solutions of its equation in its variable (`x` when none is
    /// given) from `minVar` to `maxVar` (−10 to 10 when not given), found
    /// on a grid of `numDiscretizationPoints` steps (100), as one math
    /// value, a list (`solutions`), and how many there are
    /// (`numSolutions`). It is one thing (D41 decision 6): a solution is
    /// `$s.solutions[i]`. Nothing renders.
    tags: ["solveEquations"],
    flags: [copyable],
    renders: Never,
    props {
        solutions: by_planner { expr_when: solutions },
        numSolutions: computed(OpSpec::Sym(SymKind::ListCount), [solutions]),
        variable: by_planner { expr_when: variable },
        minVar: by_planner,
        maxVar: by_planner,
        numDiscretizationPoints: by_planner,
    }
    attributes {
        variables: Entries,
        minVar: Scalar,
        maxVar: Scalar,
        numDiscretizationPoints: Scalar,
    }
    children: Value,
    planner: Plan(plan),
}

/// Its `solutions`: `SolveEquations` over its children held as math, its
/// first variable and its range.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ctx.component_type());
    let variable = variables_of(ctx, "variables", attrs.variables)?
        .into_iter()
        .next()
        .flatten()
        .map_or_else(|| ctx.symbol("x").into(), |v| v.wire);
    // A bound not given is the default's (−10 or 10), in the tick.
    let min = Wire::attr(attr::minVar, attrs.minVar).unwrap_or_else(Wire::absent);
    let max = Wire::attr(attr::maxVar, attrs.maxVar).unwrap_or_else(Wire::absent);
    let steps = Wire::attr(attr::numDiscretizationPoints, attrs.numDiscretizationPoints)
        .unwrap_or_else(|| Wire::constant(100.0));
    warn_unsolvable(ctx, &attrs.children);
    if ctx
        .literal_text(&attrs.children.nodes)
        .is_some_and(|text| text.trim().is_empty())
    {
        ctx.warn_content_needed(
            "equation",
            "`<solveEquations>` has no equation, so it has no solutions. Write one in it.",
        );
    }
    let held = held(ctx, &mut wiring, &attrs.children)?;
    // No children: no equation, no solutions.
    let held = match held {
        Some(held) => held,
        None => wiring.hidden(Source::absent()),
    };
    let solutions = Wire::computed(
        OpSpec::Sym(SymKind::SolveEquations),
        vec![
            held,
            at.variable,
            at.minVar,
            at.maxVar,
            at.numDiscretizationPoints,
        ],
    );
    wiring.set_planned(Planned {
        solutions,
        variable,
        minVar: min,
        maxVar: max,
        numDiscretizationPoints: steps,
    });
    Ok(wiring)
}

/// A warning where its equation, written with no reference in it, can't be
/// evaluated whatever its letters are (solveEquations.not-solvable,
/// DIAGNOSTICS-2.2, #5510): it has no solutions.
fn warn_unsolvable(ctx: &mut PlanCtx<'_, '_>, children: &ValueChildren) {
    let Some(text) = ctx.literal_text(&children.nodes) else {
        // One a reader enters may be one: an info, there for good
        // (DIAGNOSTICS-2.9, #5180).
        if let Some((_, equation)) = ctx.content_refs_reading_an_input().into_iter().next() {
            ctx.info_at_attribute(
                None,
                "doenet-w0057",
                &format!("Cannot solve equation as could not evaluate equation: {equation}"),
                &[("equation", equation)],
            );
        }
        return;
    };
    let mut engine = crate::sym::Engine::new();
    let Ok(h) = engine.parse(text.trim()) else {
        return;
    };
    if crate::sym::solve::cannot_be_evaluated(engine.expr(h)) {
        let equation = text.trim();
        ctx.warn_with(
            "doenet-w0057",
            &format!("Cannot solve equation as could not evaluate equation: {equation}"),
            &[("equation", equation.to_string())],
        );
    }
}

#[cfg(test)]
#[path = "solve_equations.spec.rs"]
mod spec;

/// The prop whose entries an index after a `<solveEquations>` means
/// (`$s.solutions[1]`): an index after it names nothing, a warning
/// (LISTS-1.3, `doenet-w0182`), as the current core gives.
pub(crate) fn entries_through(ty: crate::components::ComponentType) -> Option<&'static str> {
    (ty == crate::components::ComponentType::SolveEquations).then_some("solutions")
}
