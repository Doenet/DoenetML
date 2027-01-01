//! `<not>`: the negation of what a `<boolean>` with its content would be.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};

component! {
    /// `<not>`: `operand` is its content as a `<boolean>` reads it (a
    /// literal, one reference, or a condition), and `value` its negation.
    /// A request cannot change it, as in the current core.
    tags: ["not"],
    flags: [copyable, compares_nothing],
    value: Boolean,
    props {
        operand: by_planner,
        value: by_planner { rendered },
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
    children: Value,
    planner: Plan(plan),
}

/// Its content as a `<boolean>`'s (`values::boolean::plan`), negated.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let children = Attrs::of(ctx.record()).children;
    // An evaluation, `$$f(2)`, is read in the condition.
    if let Some(tag) = children.element.as_ref().filter(|t| *t != "evaluate") {
        return Err(Error::Unsupported(format!("a <{tag}> inside a <not>")));
    }
    let mut wiring = ElemWiring::of(ComponentType::Not);
    let literal = match &children.value {
        ChildValue::Blank => Some(0.0),
        ChildValue::Text { text, .. } => match text.trim().to_ascii_lowercase().as_str() {
            "true" => Some(1.0),
            "false" => Some(0.0),
            // A number is not true or false, unlike in a `<boolean>`
            // (VALUES-1.4, #5596): an error at the tag, and not true.
            s if s.parse::<f64>().is_ok() => {
                let message = format!(
                    "`{}` is a number, not true or false: write `true` or `false`, or compare it",
                    text.trim()
                );
                ctx.type_mix(None, &message);
                Some(0.0)
            }
            _ => None,
        },
        _ => None,
    };
    let operand = match (literal, children.value) {
        (Some(v), _) => Wire::constant(v),
        (None, ChildValue::Reference(p)) => {
            crate::components::values::boolean::referenced(ctx, p, &children.nodes, &mut wiring)?
        }
        (None, _) => Wire::own(ctx.condition(&children.nodes, &mut wiring)?),
    };
    wiring.set_planned(Planned {
        operand,
        value: Wire::computed(OpSpec::Not, vec![Props::PORTS.operand]),
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "not.spec.rs"]
mod spec;
