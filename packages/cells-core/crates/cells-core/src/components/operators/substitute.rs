//! `<substitute>`: what it holds with a match replaced, as the current
//! core's `Substitute.js`: in a math, the symbol `match` replaced by the
//! math `replacement`; with `type="text"`, every occurrence of the text
//! `match` replaced by the text `replacement`. The type is chosen when the
//! document is outlined, from its literal `type` (ADR 0032: `type="$t"`
//! is refused), so `<substitute type="text">` is its own internal type
//! ([`text`]).

use super::math_operand::held;
use super::over_math;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::OrRef;
use crate::components::define::*;
use crate::components::values::curve::post_code;
use crate::components::values::math::simplified_by;
use crate::components::values::text::text_of_children;
use crate::error::{Error, Result, Wanted};
use crate::program::{SymKind, substitute_post};

/// The types a `<substitute>` takes, the first its default.
const TYPES: &[&str] = &["math", "text"];

component! {
    /// `<substitute match="x" replacement="b">alpha + x^2</substitute>`:
    /// the math its children are with the symbol `match` replaced by
    /// `replacement` everywhere (`alpha + b^2`), then simplified as
    /// `simplify` says (not by default); a `match` that is no symbol
    /// is an error at it, or replaces nothing while a value gives it.
    /// Without a `match` or a `replacement` it is an error. A request writes its math the value
    /// with the replacement made the match again, where both are symbols,
    /// the replacement is not in the math and the match not in the value
    /// asked for; else it is dropped.
    tags: ["substitute"],
    flags: [copyable],
    value: Math(expr),
    props {
        expr: by_planner { rendered, expr_of: expr },
        value: by_planner { rendered, expr_of: expr },
        // Attributes read back as the current core shows them (ADR 0124).
        r#type: echo_choice(&["math", "text"]),
        simplify: echo_choice(crate::components::values::math::SIMPLIFY),
        matchWholeWord: echo("false"),
        matchCase: echo("false"),
        preserveCase: echo("false"),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        ..anchor
    }
    attributes {
        r#type: Choice(TYPES),
        r#match: Content,
        replacement: Content,
        simplify: TextOrRef,
        // How a text substitute matches: a math one replaces a symbol as
        // it is, so they change nothing here, as in the current core.
        matchCase: Flag(false),
        matchWholeWord: Flag(false),
        preserveCase: Flag(false),
    }
    children: Value,
    planner: Plan(plan),
}

/// A `match` or a `replacement` read from what a reader enters, which may
/// be blank: an info at it, at load, of what is made then (DIAGNOSTICS-2.9,
/// #5180). `text`: a text substitute.
fn info_inputs(ctx: &mut PlanCtx<'_, '_>, text: bool) {
    use crate::diagnostics::Meanwhile::Substitute;
    let (matched, replaced) = if text {
        (
            (
                Substitute("betweenLetters"),
                "`match` is read from what a reader enters. While that is blank, the replacement is put before, between and after the letters.",
            ),
            (
                Substitute("deleted"),
                "`replacement` is read from what a reader enters. While that is blank, each match is deleted.",
            ),
        )
    } else {
        (
            (
                Substitute("kept"),
                "`match` is read from what a reader enters. While that is blank, nothing is replaced.",
            ),
            (
                Substitute("blankEach"),
                "`replacement` is read from what a reader enters. While that is blank, each match is replaced with a blank, `＿`.",
            ),
        )
    };
    ctx.info_if_reader_decides("match", matched.0, matched.1);
    ctx.info_if_reader_decides("replacement", replaced.0, replaced.1);
}

/// An error at a substitute written without a `match` or a `replacement`,
/// which it can't work without (substitute.missing, DIAGNOSTICS-2.1,
/// #5361): the first that is `missing`.
fn needs(missing: [(&str, bool); 2]) -> Result<()> {
    let Some((attr, _)) = missing.into_iter().find(|(_, missing)| *missing) else {
        return Ok(());
    };
    let why = match attr {
        "match" => "with nothing to look for, it replaces nothing",
        _ => "it has nothing to put in a match's place",
    };
    Err(Error::MissingAttribute {
        tag: "substitute".into(),
        attr: attr.into(),
        why: why.into(),
    })
}

/// Its `expr`: `Substitute` of its children held as math, its match and
/// its replacement, each a math cell.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    info_inputs(ctx, false);
    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    needs([
        ("match", attrs.r#match.is_none()),
        ("replacement", attrs.replacement.is_none()),
    ])?;
    // What is replaced is one symbol: a match that can never be one is an
    // error at it (substitute.math, #5420).
    if let Some(text) = ctx.attr_fixed_text("match")
        && !text.trim().is_empty()
        && !crate::sym::math_ops::is_one_symbol(text.trim())
    {
        return Err(Error::BadParameter {
            attr: "match".into(),
            text: text.trim().into(),
            wanted: Wanted::Symbol,
        });
    }
    let mut wiring = ElemWiring::of(ctx.component_type());
    let (written, level) = match &attrs.simplify {
        Some(OrRef::Literal(text)) => (Some(text.as_str()), None),
        Some(OrRef::Ref(p)) => (None, Some(*p)),
        None => (None, None),
    };
    let post = substitute_post(post_code(written, false, false));
    let mut operand = |ctx: &mut PlanCtx<'_, '_>, children: Option<&ValueChildren>| {
        let held = match children {
            Some(children) => held(ctx, &mut wiring, children)?,
            None => None,
        };
        Ok::<Port, Error>(match held {
            Some(p) => p,
            None => wiring.hidden(Source::absent()),
        })
    };
    let original = operand(ctx, Some(&attrs.children))?;
    let matched = operand(ctx, attrs.r#match.as_ref())?;
    let replacement = operand(ctx, attrs.replacement.as_ref())?;
    let expr = Wire::computed(
        OpSpec::Sym(SymKind::Substitute { post }),
        vec![original, matched, replacement],
    );
    let expr = match level {
        Some(p) => simplified_by(ctx, &mut wiring, expr, p, false, None)?,
        None => expr,
    };
    let value = over_math::value(&mut wiring, at.expr, Wire::absent());
    wiring.set_planned(Planned { expr, value });
    Ok(wiring)
}

impl ComponentType {
    /// The types of a `<substitute>` of math and of one of text.
    pub(crate) fn substitutes() -> (ComponentType, ComponentType) {
        (ComponentType::Substitute, ComponentType::SubstituteText)
    }

    /// The type an element laid out as this type is when its `type`
    /// attribute is `written` (absent: none; a reference: `Some(None)`):
    /// a `<substitute type="text">` is a text substitute ([`text`]).
    /// A `<substitute>` whose type follows a value is refused (ADR 0032).
    pub(crate) fn substituted(self, written: Option<Option<String>>) -> Result<ComponentType> {
        if self != ComponentType::Substitute {
            return Ok(self);
        }
        match written {
            None => Ok(self),
            Some(None) => Err(Error::Unsupported(
                "<substitute> whose type follows a value: write `math` or `text`".into(),
            )),
            Some(Some(t)) if t.trim().eq_ignore_ascii_case("text") => {
                Ok(ComponentType::SubstituteText)
            }
            Some(Some(_)) => Ok(self),
        }
    }
}

/// `<substitute type="text">`, as the outline types it.
pub(crate) mod text {
    use super::*;

    component! {
        /// `<substitute type="text" match="Be" replacement="cHe">..</substitute>`:
        /// the text its children are with every occurrence of the text
        /// `match` replaced by `replacement`, regardless of case unless
        /// `matchCase`, only as a whole word with `matchWholeWord`, and in
        /// the case of what it replaces with `preserveCase`. Without a
        /// `match` or a `replacement` it is an error.
        tags: ["substitute"],
        flags: [internal, copyable],
        value: Text,
        props {
            value: by_planner { text, rendered },
            // Attributes read back as the current core shows them (ADR 0124).
            r#type: echo_choice(&["math", "text"]),
            simplify: echo_choice(crate::components::values::math::SIMPLIFY),
            matchWholeWord: echo("false"),
            matchCase: echo("false"),
            preserveCase: echo("false"),
            ..anchor
        }
        attributes {
            r#type: Choice(TYPES),
            r#match: Content,
            replacement: Content,
            matchCase: Flag(false),
            matchWholeWord: Flag(false),
            preserveCase: Flag(false),
        }
        children: Value,
        planner: Plan(plan),
    }

    /// Its `value`: `SubstituteText` of its children's text, its match's
    /// and its replacement's, and how it finds a match, each setting a value or what a reference names.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        super::info_inputs(ctx, true);
        let attrs = Attrs::of(ctx.record());
        super::needs([
            ("match", attrs.r#match.is_none()),
            ("replacement", attrs.replacement.is_none()),
        ])?;
        let mut wiring = ElemWiring::of(ctx.component_type());
        let mut operand = |ctx: &mut PlanCtx<'_, '_>, children: Option<&ValueChildren>| {
            let wire = match children {
                Some(children) => text_of_children(ctx, &mut wiring, children, None)?,
                None => Wire::absent(),
            };
            Ok::<Port, Error>(wiring.hidden_wire(wire))
        };
        let original = operand(ctx, Some(&attrs.children))?;
        let matched = operand(ctx, attrs.r#match.as_ref())?;
        let replacement = operand(ctx, attrs.replacement.as_ref())?;
        let [case, word, preserve] =
            [attrs.matchCase, attrs.matchWholeWord, attrs.preserveCase].map(|s| wiring.hidden(s));
        let value = Wire::computed(
            OpSpec::Sym(SymKind::SubstituteText),
            vec![original, matched, replacement, case, word, preserve],
        );
        wiring.set_planned(Planned { value });
        Ok(wiring)
    }
}

#[cfg(test)]
#[path = "substitute.spec.rs"]
mod spec;
