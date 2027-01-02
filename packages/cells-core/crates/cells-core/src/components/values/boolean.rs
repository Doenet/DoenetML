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
        // The word it is shown with, `true` or `false`, in the document's
        // language (boolean.text, #3535, #3537).
        text: computed(OpSpec::Sym(crate::program::SymKind::BooleanWord { local: Some(0) }), [value]) { text },
        // Attributes read back as the current core shows them (ADR 0124).
        symbolicEquality: echo("false"),
        expandOnCompare: echo("false"),
        simplifyOnCompare: echo_choice(crate::components::values::math::SIMPLIFY),
        unorderedCompare: echo("false"),
        matchByExactPositions: echo("false"),
        allowedErrorInNumbers: echo("1e-12"),
        includeErrorInNumberExponents: echo("false"),
        allowedErrorIsAbsolute: echo("false"),
        numSignErrorsMatched: echo("0"),
        numPeriodicSetMatchesRequired: echo("3"),
        caseInsensitiveMatch: echo("false"),
        matchBlanks: echo("false"),
    }
    attributes {
        // Its first value, read once when it is made and then its own
        // (COPIES-1.7, #3244): parsed as its content would be.
        initialValue: Written,
    }
    children: Value,
    planner: Plan(plan),
}

/// Its content: a literal, one reference, or a condition.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let children = Attrs::of(ctx.record()).children;
    let mut wiring = ElemWiring::of(ComponentType::Boolean);
    // A group written in it, or an extend of one, is its content, a
    // condition (PLACEMENT-1.1); an evaluation, `$$f(2)`, is read in one.
    if let Some(tag) = children
        .element
        .as_ref()
        .filter(|t| *t != "group" && *t != "evaluate")
    {
        // An input has no value: an error at it (REFERENCES-1.11).
        if let Some(error) = ctx.input_as_content() {
            return Err(error);
        }
        // A value alone that is not true or false is a type mix (VALUES-1.4), reported, and false (VALUES-1.3).
        let lone = ctx.lone_element(&children.nodes);
        let kind = match lone.as_deref() {
            Some("text") => Some("a text".to_string()),
            Some("math") => Some("a math".to_string()),
            Some("number" | "integer") => Some("a number".to_string()),
            // An object or notation (a `<line>`, an `<m>`) is no value at
            // all, so not true or false either (VALUES-1.4).
            Some(t) if valueless(t) => Some(format!("a <{t}>")),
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
    let value = content(ctx, children, &mut wiring)?;
    wiring.set_planned(Planned { value });
    Ok(wiring)
}

/// The value of content with no element in it: a literal, which can be set,
/// one reference, or a condition. A `<booleanInput>`'s too (INTERACTION-1.1).
pub(crate) fn content(
    ctx: &mut PlanCtx<'_, '_>,
    children: ValueChildren,
    wiring: &mut ElemWiring,
) -> Result<Wire> {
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
                return Ok(Source::constant(0.0).into());
            }
            _ => None,
        },
        _ => None,
    };
    Ok(match (literal, children.value) {
        (Some(v), _) => {
            ctx.compares_nothing();
            Wire::given(GivenId::Children(0), v)
        }
        (None, ChildValue::Reference(p)) => referenced(ctx, p, &children.nodes, wiring)?,
        // A condition: comparisons and connectives.
        (None, _) if let Some(items) = ctx.commas_on_a_side(&children.nodes) => {
            return Err(Error::MathCommas(
                crate::components::one_value::comma_message(
                    "boolean",
                    None,
                    crate::components::one_value::CommaFix::List,
                    &items,
                ),
            ));
        }
        (None, _) => match ctx.condition(&children.nodes, wiring) {
            // Content that doesn't parse (`x = `) is false, with a warning,
            // as math that doesn't parse is a blank (boolean.content).
            Err(error @ Error::BadMath { .. }) => {
                ctx.warn_with(error.code(), &error.to_string(), &error.args());
                Source::constant(0.0).into()
            }
            port => Wire::own(port?),
        },
    })
}

/// What a `<boolean>` holding one reference, `p`, its content `nodes`, is:
/// what a `<not>` negates. A reference to a number, a math or a text is not
/// true or false (VALUES-1.4): a type mix, suggesting the comparison, and
/// false (VALUES-1.3).
pub(crate) fn referenced(
    ctx: &mut PlanCtx<'_, '_>,
    p: RefId,
    nodes: &[crate::dast::NodeId],
    wiring: &mut ElemWiring,
) -> Result<Wire> {
    // A group of several is its content, a condition (PLACEMENT-1.1).
    if ctx.group_of_several(p) {
        return Ok(Wire::own(ctx.condition(nodes, wiring)?));
    }
    // So is one of text alone, as a boolean's own text is read (#5646).
    if let Some(text) = ctx.text_of_group(p) {
        let children = ValueChildren {
            nodes: nodes.into(),
            value: ChildValue::Text { text, id: None },
            element: None,
            references: 1,
        };
        return content(ctx, children, wiring);
    }
    // A list is not one value, whatever its count: a type mismatch, and
    // false (LISTS-1.7, LISTS-2.8, #4458).
    if let Some(message) = ctx.list_as_one_value(p) {
        ctx.type_mix(Some(p), &message);
        return Ok(Source::constant(0.0).into());
    }
    Ok(match ctx.ref_kind(p) {
        // An object or notation with no value (a `<line>`), or notation
        // shown as its math (an `<m>`), is not true or false either.
        None | Some(ValueKind::Math)
            if let Ok(Some(ty)) = ctx.reference_type(p)
                && valueless(ty.tag()) =>
        {
            let message = format!(
                "{} is a <{}>, not true or false",
                ctx.ref_shown(p),
                ty.tag()
            );
            ctx.type_mix(Some(p), &message);
            Source::constant(0.0).into()
        }
        Some(kind @ (ValueKind::Number | ValueKind::Math | ValueKind::Text | ValueKind::Point)) => {
            let message = ctx.not_a_boolean(p, kind);
            ctx.type_mix(Some(p), &message);
            Source::constant(0.0).into()
        }
        // An answer's response, missing before the first submission, is
        // false until then: a boolean is never blank (VALUES-1.3,
        // ANSWERS-1.2).
        _ if ctx.reads_response(p) => {
            ctx.compares_nothing();
            let read = wiring.hidden(Source::reference(p));
            Source::computed(crate::program::OpSpec::Truthy, vec![read]).into()
        }
        // So is one that may name nothing (`$b[$v]` past the end, a
        // conditional's while no case is shown); a write reaches what it
        // names (#4455).
        _ if ctx.may_be_missing(p) => {
            ctx.compares_nothing();
            let read = wiring.hidden(Source::reference(p));
            Source::computed_k(crate::program::OpSpec::BlankTo, read, 0.0).into()
        }
        _ => {
            ctx.compares_nothing();
            Source::reference(p).into()
        }
    })
}

#[cfg(all(test, feature = "testing"))]
#[path = "boolean.spec.rs"]
mod spec;

/// Whether a component of type `ty`, read whole where a value other than
/// a math is (a number, a point), has no value there: one with no default
/// prop that [`valueless`] says has none. A `<line>` among them is its
/// equation only where a math reads it (#4166).
pub(crate) fn valueless_but_in_math(ty: ComponentType) -> bool {
    valueless(ty.tag()) && ty.def().default_prop.is_none()
}

/// Whether a component of type `ty`, read whole in math, has no value
/// there: one with no default prop that [`valueless`] says has none, and
/// nothing it stands in as: a `<line>` is its equation there
/// (REFERENCES-2.2), an atom or an ion its symbol (#4654).
pub(crate) fn valueless_in_math(ty: ComponentType) -> bool {
    ty.def().default_prop.is_none()
        && valueless(ty.tag())
        && ty.typing().and_then(|t| t.stands_in).is_none()
}

/// Whether a component of type `ty` is content that shows its text (a
/// `<label>`, a `<title>`): no value a math or a number reads, though it
/// stands in as a text (VALUES-1.3, #4513).
pub(crate) fn shows_its_text(ty: ComponentType) -> bool {
    ty.typing().is_some_and(|t| {
        t.kind == crate::components::types::TypeKind::Content
            && matches!(
                t.stands_in,
                Some(crate::components::types::StandsIn::Shows {
                    prop: "value",
                    ty: ComponentType::Text,
                })
            )
    })
}

/// Whether `tag` reads one value where a reference stands in it or in an
/// attribute of it, so that one naming a component with none is a blank
/// with a warning (VALUES-1.4, #3163): a value's tag or an object's. A
/// list, an operator that combines several values and an action have an
/// error of their own.
pub(crate) fn reads_one_value(tag: &str) -> bool {
    use crate::components::types::TypeKind;
    const VALUES: [&str; 6] = ["math", "number", "integer", "text", "boolean", "evaluate"];
    VALUES.contains(&tag)
        || ComponentType::from_tag(tag)
            .filter(|ty| !ty.is_button())
            .and_then(|ty| ty.typing())
            .is_some_and(|ty| ty.kind == TypeKind::Object)
}

/// Whether a component of type `ty` with no value this core reads has one
/// by the spec where `tag` reads it: what stands in as another in a math
/// (an atom, its symbol, #4654), an `<m>` given to a function (LISTS-1.7,
/// #4581) and a `<cell>` (#4034). Its refusal stays an error: a warning
/// that it has no value would be false.
pub(crate) fn has_a_value_unread(tag: &str, ty: ComponentType) -> bool {
    use crate::components::types::StandsIn;
    let stands_in = ty.typing().and_then(|t| t.stands_in);
    ty.tag() == "cell"
        || tag == "math" && stands_in.is_some()
        || tag == "evaluate" && matches!(stands_in, Some(StandsIn::Shows { prop: "math", .. }))
}

/// Whether `tag` names an object or notation with no value of its own (a
/// `<line>`, an `<m>`): what a `<boolean>` reads as a type mix, false.
pub(crate) fn valueless(tag: &str) -> bool {
    use crate::components::types::TypeKind;
    ComponentType::from_tag(tag).is_some_and(|ty| {
        // Notation shown as its math (an `<m>`, #4267) is still no boolean.
        let notation = matches!(
            ty.typing().and_then(|t| t.stands_in),
            Some(crate::components::types::StandsIn::Shows { prop: "math", .. })
        );
        (ty.def().default_prop.is_none() || notation)
            && ty.response().is_none()
            && ty
                .typing()
                .is_some_and(|t| matches!(t.kind, TypeKind::Object | TypeKind::Content))
    })
}
