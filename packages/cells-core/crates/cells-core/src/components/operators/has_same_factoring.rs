//! `<hasSameFactoring>`: whether two maths are factored the same way, as
//! the current core's `HasSameFactoring.js` compares them
//! ([`crate::sym::factoring`]).

use crate::compile::api::*;
use crate::components::OrRef;
use crate::components::define::*;
use crate::components::values::curve::variables_of;
use crate::components::values::math::{SIMPLIFY, told_word};
use crate::error::{Error, Result};
use crate::program::{Post, SymKind};
use crate::sym::FactoringOpts;

component! {
    /// `<hasSameFactoring>$resp $poly</hasSameFactoring>`: true when its
    /// two maths are equal and factored the same way in `variable` (`x`):
    /// the same factors, up to a constant factor, a sign and the order
    /// of the factors; `restrictDivision` counts a constant divided out,
    /// `monomialFactorMustMatch` a monomial factor too, and
    /// `allowOnlySignDifferences` lets factors differ only by sign. Text
    /// between references is one math, as the current core reads its
    /// children; anything but two maths is false.
    tags: ["hasSameFactoring"],
    flags: [copyable, reads_no_text],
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
    attributes {
        variable: Entries,
        restrictDivision: Flag(false),
        monomialFactorMustMatch: Flag(false),
        allowOnlySignDifferences: Flag(false),
        // How far numbers may differ where the two are compared, as the
        // current core's: a literal number, as an answer's.
        allowedErrorInNumbers: Text,
        allowedErrorIsAbsolute: Bool(false),
        includeErrorInNumberExponents: Bool(false),
        // How many sign errors the two may differ by where they are
        // compared, as the current core's: a literal count.
        numSignErrorsMatched: Text,
        // Compare attributes the current core's takes (a `<boolean>`'s)
        // and compares nothing by: taken, changing nothing.
        symbolicEquality: Text,
        expandOnCompare: Text,
        simplifyOnCompare: TextOrRef,
        unorderedCompare: Text,
        matchByExactPositions: Text,
        numPeriodicSetMatchesRequired: Text,
        caseInsensitiveMatch: Text,
        matchBlanks: Text,
    }
    children: List,
    planner: Plan(plan),
}

/// Its `value`: `SameFactoring` of its two maths and its variable.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ctx.component_type());
    let allowed_error = match attrs.allowedErrorInNumbers.as_deref() {
        None => 0.0,
        Some(text) => match text.trim().parse::<f64>() {
            Ok(v) if v.is_finite() && v >= 0.0 => v,
            _ => {
                return Err(Error::Unsupported(format!(
                    "allowedErrorInNumbers=\"{}\": only a literal number is modelled",
                    text.trim()
                )));
            }
        },
    };
    let sign_errors = match attrs.numSignErrorsMatched.as_deref() {
        None => 0,
        Some(text) => text.trim().parse::<u8>().map_err(|_| {
            Error::Unsupported(format!(
                "numSignErrorsMatched=\"{}\": only a literal count is modelled",
                text.trim()
            ))
        })?,
    };
    if let Some(OrRef::Ref(p)) = attrs.simplifyOnCompare {
        told_word(ctx, "simplifyOnCompare", p, SIMPLIFY);
    }
    // Written, or read as the document runs where one is a reference
    // (hasSameFactoring.strictness, ATTRIBUTES-1.2).
    let flags = [
        attrs.restrictDivision,
        attrs.monomialFactorMustMatch,
        attrs.allowOnlySignDifferences,
    ];
    let known = flags.each_ref().map(|flag| match flag {
        Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) => Some(*v != 0.0),
        _ => None,
    });
    let flags_from_args = known.contains(&None);
    let [restrict, monomial, signs] = known.map(|flag| flag.unwrap_or_default());
    let opts = FactoringOpts {
        restrict_division: restrict,
        monomial_must_match: monomial,
        only_sign_differences: signs,
        flags_from_args,
        allowed_error_bits: allowed_error.to_bits(),
        error_is_absolute: attrs.allowedErrorIsAbsolute,
        error_in_exponents: attrs.includeErrorInNumberExponents,
        sign_errors,
    };
    let variable = variables_of(ctx, "variable", attrs.variable)?
        .into_iter()
        .next()
        .flatten()
        .map_or_else(|| ctx.symbol("x").into(), |v| v.wire);
    let maths = maths_of(ctx, attrs.children)?;
    let value = match maths[..] {
        [a, b] => {
            let a = wiring.hidden(Source::sym_expr(a, Post::None));
            let b = wiring.hidden(Source::sym_expr(b, Post::None));
            let mut inputs = vec![a, b, wiring.hidden_wire(variable)];
            if flags_from_args {
                inputs.extend(flags.map(|flag| wiring.hidden(flag)));
            }
            Wire::computed(OpSpec::Sym(SymKind::SameFactoring { opts }), inputs)
        }
        _ => {
            ctx.warn_content_needed(
                "twoMaths",
                "`<hasSameFactoring>` compares two maths, and this one has another number of them, so it is false. Write two in it.",
            );
            Wire::constant(0.0)
        }
    };
    wiring.set_planned(Planned { value });
    Ok(wiring)
}

/// The maths its children are, as the current core's sugar makes them:
/// each run of text one math, each reference and element child its own.
fn maths_of(ctx: &mut PlanCtx<'_, '_>, pieces: Vec<ListPiece>) -> Result<Vec<ExprId>> {
    let mut out = Vec::new();
    let mut text = String::new();
    let flush = |ctx: &mut PlanCtx<'_, '_>, text: &mut String, out: &mut Vec<ExprId>| {
        if !text.trim().is_empty() {
            let id = ctx
                .entry_math(&ListEntry::Text(0, std::mem::take(text)))
                .ok_or_else(|| {
                    Error::Unsupported("text that is no math in a <hasSameFactoring>".into())
                })?;
            out.push(id);
        }
        text.clear();
        Ok::<(), Error>(())
    };
    for piece in pieces {
        match piece {
            ListPiece::Text(t) => {
                text.push(' ');
                text.push_str(&t);
            }
            piece => {
                flush(ctx, &mut text, &mut out)?;
                for entry in ctx.list_entries(vec![piece], f64::INFINITY)? {
                    if let Some(id) = ctx.entry_math(&entry) {
                        out.push(id);
                    }
                }
            }
        }
    }
    flush(ctx, &mut text, &mut out)?;
    Ok(out)
}

#[cfg(test)]
#[path = "has_same_factoring.spec.rs"]
mod spec;
