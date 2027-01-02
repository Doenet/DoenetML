//! `<isBetween>`: its definition and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::program::{Reduction, VecOp};

component! {
    /// `<isBetween limits="1 5" strict>x</isBetween>`: true when its
    /// children lie between the two limits (either order), strictly when
    /// `strict` holds; false without both limits.
    tags: ["isBetween"],
    flags: [copyable, compares_nothing],
    value: Boolean,
    props {
        operand: by_planner,
        strict: by_planner,
        value: by_planner { rendered },
        // Its limits as written, read back as the list's text, as the
        // current core's `limits` (#2866); made only where read (ADR 0127).
        limits: by_planner { text, derived },
        // Attributes read back as the current core shows them (ADR 0124).
        symbolicEquality: echo("false"),
        expandOnCompare: echo("false"),
        simplifyOnCompare: echo_choice(crate::components::values::math::SIMPLIFY),
        unorderedCompare: echo("false"),
        matchByExactPositions: echo("false"),
        allowedErrorInNumbers: echo("0"),
        includeErrorInNumberExponents: echo("false"),
        allowedErrorIsAbsolute: echo("false"),
        numSignErrorsMatched: echo("0"),
        numPeriodicSetMatchesRequired: echo("3"),
        caseInsensitiveMatch: echo("false"),
        matchBlanks: echo("false"),
    }
    attributes {
        limits: Scalars,
        strict: Flag(false),
    }
    children: Value,
    planner: Plan(plan),
}

/// Its `value`: an instruction over its children, the first two limits in
/// hidden ports (a missing one absent), and `strict`.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let operand = super::value_operand(ctx, &attrs.children)?;
    let at = Props::PORTS;
    let mut wiring = ElemWiring::of(ComponentType::IsBetween);
    let limits =
        crate::components::structure::select_random_numbers::spliced_numbers(ctx, attrs.limits)?;
    let all = limits.clone();
    let mut limits = limits.into_iter().map(Some).chain(std::iter::repeat(None));
    let mut limit = |k: u32| {
        let wire = match limits.next().flatten() {
            // A list's entry is math, read as its number.
            Some(s @ Source::Flow(Flow::Alias(_))) => {
                let held = wiring.hidden(s);
                Source::value_of(held, held).into()
            }
            Some(s) => Wire::scalar(s, GivenId::Attr(attr::limits, k)),
            None => Wire::absent(),
        };
        wiring.hidden_wire(wire)
    };
    let (lim1, lim2) = (limit(0), limit(1));
    let read_back = match ctx.reads_prop("limits") {
        false => Wire::absent(),
        true if all.is_empty() => Wire::from(Source::Leaf(Leaf::GivenText(Some(ctx.intern(""))))),
        true => {
            let ports = all
                .into_iter()
                .enumerate()
                .map(|(k, s)| {
                    wiring.hidden_wire(Wire::scalar(s, GivenId::Attr(attr::limits, k as u32)))
                })
                .collect();
            crate::components::values::join(ports, false).into()
        }
    };
    let op = VecOp::Reduce {
        op: Reduction::Between,
        n: 4,
    };
    wiring.set_planned(Planned {
        operand,
        strict: Wire::scalar(attrs.strict, GivenId::Attr(attr::strict, 0)),
        value: Source::vector(op, vec![at.operand, lim1, lim2, at.strict]).into(),
        limits: read_back,
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "is_between.spec.rs"]
mod spec;
