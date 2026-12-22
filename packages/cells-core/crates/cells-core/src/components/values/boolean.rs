//! `<boolean>`: its definition and its planner. Literal content is an
//! essential 0/1 cell, a lone `$ref` aliases the referent, and anything
//! else is a condition.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};

component! {
    /// `<boolean>`: `value` is a 0/1 cell. Literal content (`true`, `false`,
    /// nothing) makes it essential; a lone `$ref` aliases the referent; a
    /// condition or a comparison of expressions makes it derived. The
    /// compare attributes `symbolicEquality`, `simplifyOnCompare` and
    /// `expandOnCompare` are read at plan time.
    tags: ["boolean"],
    flags: [copyable],
    roles: [BooleanValue],
    value: Boolean,
    props {
        value: children { rendered },
        // Shown neither drawn nor in its parent's text, as a `<text>`'s.
        hide: display,
        // The word it is shown with, `true` or `false` (boolean.text,
        // #3535).
        text: computed(OpSpec::Sym(crate::program::SymKind::Join { n: 1, kinds: 0, booleans: true }), [value]) { text },
        // Attributes read back as the current core shows them (ADR 0124).
        symbolicEquality: echo("false"),
        expandOnCompare: echo("false"),
        simplifyOnCompare: echo_choice(&["none", "full", "numbers", "numberspreserveorder=numbersPreserveOrder", "normalizeorder=normalizeOrder", "true=full", "false=none", "=full"]),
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

/// Its content: a literal, one reference, or a condition.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let children = Attrs::of(ctx.record()).children;
    let mut wiring = ElemWiring::of(ComponentType::Boolean);
    if let Some(tag) = &children.element {
        // A value alone that is not true or false is a type mix (VALUES-1.4), reported, and false (VALUES-1.3).
        let kind = match ctx.lone_element(&children.nodes).as_deref() {
            Some("text") => Some("a text"),
            Some("math") => Some("a math"),
            Some("number" | "integer") => Some("a number"),
            _ => None,
        };
        let Some(kind) = kind else {
            return Err(Error::Unsupported(format!("a <{tag}> inside a <boolean>")));
        };
        let message = format!(
            "<{tag}> is {kind}, not true or false: compare it, as `<{tag}>...</{tag}> = ...`"
        );
        ctx.type_mix(None, &message);
        wiring.set_planned(Planned {
            value: Source::constant(0.0).into(),
        });
        return Ok(wiring);
    }
    // Literal content is state: `<boolean>false</boolean>` can be set.
    let literal = match &children.value {
        ChildValue::Blank => Some(0.0),
        ChildValue::Text { text, .. } => match text.trim().to_ascii_lowercase().as_str() {
            "true" => Some(1.0),
            "false" => Some(0.0),
            // A number is not true or false (VALUES-1.4): a type mix.
            s if s.parse::<f64>().is_ok() => {
                let message =
                    format!("`{s}` is a number, not true or false: write `true` or `false`");
                // Reported, and false: a boolean is never blank (VALUES-1.3).
                ctx.type_mix(None, &message);
                let value = Source::constant(0.0).into();
                wiring.set_planned(Planned { value });
                return Ok(wiring);
            }
            _ => None,
        },
        _ => None,
    };
    let value = match (literal, children.value) {
        (Some(v), _) => Wire::given(GivenId::Children(0), v),
        // A reference to a number, a math or a text is not true or false
        // (VALUES-1.4): a type mix, suggesting the comparison, and
        // false (VALUES-1.3).
        (None, ChildValue::Reference(p)) => match ctx.ref_kind(p) {
            Some(
                kind @ (ValueKind::Number | ValueKind::Math | ValueKind::Text | ValueKind::Point),
            ) => {
                let message = ctx.not_a_boolean(p, kind);
                ctx.type_mix(Some(p), &message);
                Source::constant(0.0).into()
            }
            _ => Source::reference(p).into(),
        },
        // A condition: comparisons and connectives.
        (None, _) => Wire::own(ctx.condition(&children.nodes, &mut wiring)?),
    };
    wiring.set_planned(Planned { value });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "boolean.spec.rs"]
mod spec;
