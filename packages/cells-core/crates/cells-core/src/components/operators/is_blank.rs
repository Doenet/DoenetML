//! `<isBlank>` (VALUES-2.5, VALUES-2.4): whether its children are wholly
//! `＿`, never blank itself. A text is also blank when it is empty.

use super::extract_math::held_math;
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::program::SymKind;

component! {
    /// `<isBlank>$mi</isBlank>`: true when its children are wholly `＿`
    /// (a math holding a blank part is not), or a text that is `＿` or
    /// empty; else false.
    tags: ["isBlank"],
    flags: [copyable, compares_nothing],
    value: Boolean,
    props {
        value: by_planner { boolean, rendered },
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

/// Its `value`: a text reference compared with the empty text (a `＿`
/// text reads as empty); false for a boolean; else `IsBlank` of the children held as math;
/// nothing at all is blank.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ctx.component_type());
    let value = match attrs.children.value {
        ChildValue::Reference(p) if ctx.ref_kind(p) == Some(ValueKind::Text) => {
            let text = wiring.hidden(Source::reference(p));
            let empty = ctx.intern("");
            let empty = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(empty))));
            // One that shows `＿`, made from a blank math, is blank too
            // (#4486).
            let text = wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::TextOnBlank),
                vec![text, empty],
            ));
            Wire::computed(
                OpSpec::Sym(SymKind::TextEquals {
                    case_insensitive: false,
                    matching: crate::program::TextMatch::Answer,
                    blanks: true,
                }),
                vec![text, empty],
            )
        }
        // True or false is never blank, a boolean input's or an empty
        // `<boolean>`'s included, and is no number to hold as math.
        ChildValue::Reference(p) if ctx.ref_kind(p) == Some(ValueKind::Boolean) => {
            Wire::constant(0.0)
        }
        // A blank written on purpose, `＿` or brackets holding nothing, is no
        // math that doesn't parse (#4490).
        _ if ctx
            .literal_text(&attrs.children.nodes)
            .is_some_and(|t| is_written_blank(&t)) =>
        {
            Wire::constant(1.0)
        }
        _ => match held_math(ctx, &mut wiring, &attrs.children)? {
            Some(held) => {
                Wire::computed(OpSpec::Sym(SymKind::IsBlank { matrix: false }), vec![held])
            }
            None => Wire::constant(1.0),
        },
    };
    wiring.set_planned(Planned { value });
    Ok(wiring)
}

/// Whether `text` is `＿`, or round brackets with nothing in them.
fn is_written_blank(text: &str) -> bool {
    let mut left = text.chars().filter(|c| !c.is_whitespace());
    match (left.next(), left.next()) {
        (Some('＿'), None) => true,
        (Some('('), Some(')')) => left.next().is_none(),
        _ => false,
    }
}

#[cfg(test)]
#[path = "is_blank.spec.rs"]
mod spec;
