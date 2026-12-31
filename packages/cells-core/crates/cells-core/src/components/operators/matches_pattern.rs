//! `<matchesPattern>`: whether a math matches a pattern, and what its
//! placeholders matched, as the current core's `MatchesPattern.js` matches
//! with math-expressions' `match` ([`crate::sym::pattern`]).

use super::math_operand::held;
use crate::compile::api::*;
use crate::components::define::*;
use crate::components::values::curve::{Variable, variables_of};
use crate::error::{Error, Result};
use crate::limits::{MAX_VEC_IN, byte};
use crate::program::{Post, SymKind};

component! {
    /// `<matchesPattern pattern="()^2">$mi</matchesPattern>`: true when the
    /// math its children are matches `pattern`, each placeholder of it
    /// matching some math: without `parameters` each blank of the pattern,
    /// with them each parameter named (`parameters="a b"`), wherever it
    /// stands. `patternMatches` is what each placeholder matched, in
    /// order, as one math value, a list (`$m.patternMatches[1]`), and
    /// `numMatches` how many. `allowPermutations` (on) matches sums and
    /// products in any order; `allowImplicitIdentities` lets a
    /// placeholder be an identity that is not written (`x` matching `a x +
    /// b`); `requireNumericMatches` and `requireVariableMatches` restrict
    /// what a placeholder matches; a match that holds a variable of
    /// `excludeMatches` is none; a math holding a blank matches only with
    /// `matchExpressionWithBlanks`.
    tags: ["matchesPattern"],
    // A boolean whose value is the match, so the compare attributes it
    // takes as a `<boolean>` compare nothing, as in the current core.
    flags: [copyable, compares_nothing],
    value: Boolean,
    props {
        value: by_planner { boolean, rendered },
        patternMatches: by_planner { expr_when: patternMatches },
        // The matches it excludes, as written, one math value, a list.
        excludeMatches: by_planner { expr_when: excludeMatches },
        numMatches: computed(OpSpec::Sym(SymKind::ListCount), [patternMatches]),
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
        // What says how it matches, each a value it follows (a reference
        // in it too, ATTRIBUTES-1.2, #4903).
        allowImplicitIdentities: by_planner { boolean },
        allowPermutations: by_planner { boolean },
        requireNumericMatches: by_planner { boolean },
        requireVariableMatches: by_planner { boolean },
        matchExpressionWithBlanks: by_planner { boolean },
    }
    attributes {
        pattern: Content,
        parameters: Entries,
        excludeMatches: Entries,
        allowImplicitIdentities: Flag(false),
        allowPermutations: Flag(true),
        requireNumericMatches: Flag(false),
        requireVariableMatches: Flag(false),
        matchExpressionWithBlanks: Flag(false),
    }
    children: Value,
    planner: Plan(plan),
}

/// Its `MatchPattern` over its children held as math, its pattern, its
/// parameters and the excluded matches, each a math cell (the last two
/// lists, absent when none is written), then the five settings of how it
/// matches: the matches its first output, whether it matched its second.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    // Parameters, or a pattern, read from what a reader enters: an entry
    // may be no variable, so no parameter, or the pattern may lack one,
    // which then matches a blank (DIAGNOSTICS-2.9, #5180).
    if !attrs.parameters.is_empty() {
        let from = if ctx.attr_reads_an_input("parameters") {
            Some("parameters")
        } else if ctx.attr_reads_an_input("pattern") {
            Some("pattern")
        } else {
            None
        };
        if let Some(from) = from {
            let message = if from == "parameters" {
                "`parameters` is read from what a reader enters: while an entry is no variable, it is no parameter, and a parameter the pattern lacks matches a blank"
            } else {
                "The pattern is read from what a reader enters: while it lacks a parameter, that parameter matches a blank"
            };
            ctx.info_at_attribute(
                Some("parameters"),
                "cells-pattern-parameter-may-be-lacking",
                message,
                &[("from", from.to_string())],
            );
        }
    }
    let mut wiring = ElemWiring::of(ctx.component_type());
    let at = Props::PORTS;
    let absent = |wiring: &mut ElemWiring| wiring.hidden(Source::absent());
    let math = match held(ctx, &mut wiring, &attrs.children)? {
        Some(p) => p,
        None => absent(&mut wiring),
    };
    let pattern = match &attrs.pattern {
        Some(children) => held(ctx, &mut wiring, children)?,
        None => None,
    };
    let pattern = pattern.unwrap_or_else(|| absent(&mut wiring));
    // The parameters, each a variable's math cell, as one list.
    let variables: Vec<_> = variables_of(ctx, "parameters", attrs.parameters)?
        .into_iter()
        .flatten()
        .collect();
    if let Some(children) = &attrs.pattern
        && let ChildValue::Text { text, .. } = &children.value
        && children.element.is_none()
    {
        warn_of_absent(ctx, text, &variables);
    }
    let parameters: Vec<Wire> = variables.into_iter().map(|v| v.wire).collect();
    // Written empty (`parameters=""`), an empty list: no placeholders, and
    // each blank matched as written, unlike none written (#5246).
    let parameters = if parameters.is_empty() && ctx.written_attr_text("parameters").is_some() {
        wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::ListOf { n: 0, kinds: 0 }),
            vec![],
        ))
    } else {
        list_of(&mut wiring, parameters, "parameters")?
    };
    let excluded: Vec<Wire> = ctx
        .list_entries(attrs.excludeMatches, f64::INFINITY)?
        .into_iter()
        .filter_map(|entry| ctx.entry_math(&entry))
        .map(|id| Source::sym_expr(id, Post::None).into())
        .collect();
    let none_excluded = excluded.is_empty();
    let excluded = list_of(&mut wiring, excluded, "excluded matches")?;
    let head = wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::MatchPattern),
        vec![
            math,
            pattern,
            parameters,
            excluded,
            at.allowImplicitIdentities,
            at.allowPermutations,
            at.requireNumericMatches,
            at.requireVariableMatches,
            at.matchExpressionWithBlanks,
        ],
    ));
    wiring.set_planned(Planned {
        value: Source::Flow(Flow::VecOut(head, byte(1))).into(),
        patternMatches: Wire::own(head),
        // None written is an empty list, not no value.
        excludeMatches: if none_excluded {
            Wire::computed(OpSpec::Sym(SymKind::ListOf { n: 0, kinds: 0 }), vec![])
        } else {
            Wire::own(excluded)
        },
        allowImplicitIdentities: Wire::scalar(
            attrs.allowImplicitIdentities,
            GivenId::Attr(attr::allowImplicitIdentities, 0),
        ),
        allowPermutations: Wire::scalar(
            attrs.allowPermutations,
            GivenId::Attr(attr::allowPermutations, 0),
        ),
        requireNumericMatches: Wire::scalar(
            attrs.requireNumericMatches,
            GivenId::Attr(attr::requireNumericMatches, 0),
        ),
        requireVariableMatches: Wire::scalar(
            attrs.requireVariableMatches,
            GivenId::Attr(attr::requireVariableMatches, 0),
        ),
        matchExpressionWithBlanks: Wire::scalar(
            attrs.matchExpressionWithBlanks,
            GivenId::Attr(attr::matchExpressionWithBlanks, 0),
        ),
    });
    Ok(wiring)
}

/// A parameter written in `variables` that the pattern written as `text`
/// doesn't have matches a blank: a warning at `parameters`, naming each
/// (matchesPattern.parameter-warnings, #4904).
fn warn_of_absent(ctx: &mut PlanCtx<'_, '_>, text: &str, variables: &[Variable]) {
    let mut names: Vec<&str> = variables.iter().filter_map(|v| v.name.as_deref()).collect();
    if names.is_empty() {
        return;
    }
    let mut seen = Vec::new();
    names.retain(|n| {
        !seen.contains(n) && {
            seen.push(*n);
            true
        }
    });
    let absent = crate::sym::Engine::new().absent_from_pattern(text, &names);
    if absent.is_empty() {
        return;
    }
    let message = format!(
        "The pattern doesn't have `{}`, so a blank is what it matches",
        absent.join("`, `")
    );
    ctx.warn_listing_at_attribute(
        "parameters",
        "doenet-w0117",
        &message,
        &[],
        Vec::from([("parameters", absent)]),
    );
}

/// The list of `wires` (math cells) as one math cell, through hidden
/// ports; absent for none. A list reads at most `MAX_VEC_IN` (its inputs
/// are typed two bits each in a 128-bit mask, `kinds_of`), so more of
/// `what` are refused.
fn list_of(wiring: &mut ElemWiring, wires: Vec<Wire>, what: &str) -> Result<Port> {
    if wires.is_empty() {
        return Ok(wiring.hidden(Source::absent()));
    }
    if wires.len() > MAX_VEC_IN {
        return Err(Error::Unsupported(format!(
            "<matchesPattern> of more than {MAX_VEC_IN} {what}"
        )));
    }
    let ports: Vec<Port> = wires.into_iter().map(|w| wiring.hidden_wire(w)).collect();
    Ok(wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::ListOf {
            n: byte(ports.len()),
            kinds: 0,
        }),
        ports,
    )))
}

#[cfg(test)]
#[path = "matches_pattern.spec.rs"]
mod spec;
