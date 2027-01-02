//! `<round>`: its definition and its planner.

use super::over_math;
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::program::Post;

component! {
    /// `<round numDecimals="2">x</round>`: its children rounded to
    /// `numDecimals` decimal places (0), or to `numDigits` significant
    /// digits when the author gives that, halves away from zero, as the
    /// current core's math engine rounds. Over math, every number in them
    /// so rounded, when the places or digits are a number as written (ADR
    /// 0043). A request on a number writes the asked value rounded to the
    /// children (the current core writes it unrounded).
    tags: ["round"],
    flags: [copyable, shows_rounded_digits, keeps_entries],
    value: Math(expr),
    props {
        operand: by_planner,
        expr: by_planner { rendered, expr_of: expr },
        numDecimals: by_planner,
        numDigits: by_planner,
        value: by_planner { rendered, expr_of: expr },
        // Attributes read back as the current core shows them (ADR 0124).
        format: echo_choice(&["text", "latex"]),
        simplify: echo_choice(crate::components::values::math::SIMPLIFY),
        expand: echo("false"),
        renderMode: echo_choice(&["inline", "display"]),
        createVectors: echo("false"),
        createIntervals: echo("false"),
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        // How its value shows (ADR 0058), as a `<math>`'s.
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: echo("true"),
        // Whether its value is compared in any order, as a `<math>`'s: as
        // written, else a sole reference child's (ADR 0104).
        unordered: display,
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        ..anchor
    }
    attributes {
        // How its value is typeset, as a `<math>`'s.
        renderMode: ChoiceOrRef(&["inline", "display"]),
        unordered: Flag(false),
        // How its text is read, as a `<math>`'s (ADR 0083, 0104).
        format: Text,
        splitSymbols: Bool(true),
        parseScientificNotation: Bool(false),
            // Done to its value after the operator, as a `<math>`'s: a
            // simplify one of its levels (ADR 0095).
            simplify: Text,
            expand: OnOrRef,
        numDecimals: Scalar,
        numDigits: Scalar,
        // Its value's tuples made vectors, its pairs intervals, after
        // the operator, as the current core's (#2866).
        createVectors: On,
        createIntervals: On,
    }
    children: Value,
    planner: Plan(plan),
}

/// Rounded by significant digits when `numDigits` is written, else by
/// decimal places.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut attrs = Attrs::of(ctx.record());
    let at = Props::PORTS;
    // Text that is no number is an error at the attribute, read as not
    // written (DIAGNOSTICS-2.8, #3072).
    for (name, value) in [
        ("numDecimals", &mut attrs.numDecimals),
        ("numDigits", &mut attrs.numDigits),
    ] {
        if ctx.literal_not_a_number(name) {
            *value = None;
        }
    }
    // Read from what a reader enters: an info at load (#5180).
    ctx.info_if_reader_decides(
        "numDecimals",
        crate::diagnostics::Meanwhile::Default("0"),
        "`numDecimals` is read from what a reader enters: while that is no number, it rounds to 0 decimal places",
    );
    // Over math, the places or digits as written, to a whole number.
    let whole = |s: &Source| s.literal().map(|v| crate::program::js_round(v) as i32);
    let (op, by, post) = match &attrs.numDigits {
        Some(s) => (
            OpSpec::RoundDigits,
            at.numDigits,
            whole(s).map(Post::RoundDigits),
        ),
        None => (
            OpSpec::RoundDecimals,
            at.numDecimals,
            match &attrs.numDecimals {
                Some(s) => whole(s).map(Post::RoundDecimals),
                None => Some(Post::RoundDecimals(0)),
            },
        ),
    };
    // While the conditional `numDigits` names shows nothing, it is as if not
    // written: the decimal places decide (VALUES-1.7, #5822).
    let digits_at_times = match &attrs.numDigits {
        Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) => ctx.shows_nothing_at_times(*p),
        _ => false,
    };
    let num_decimals =
        Wire::attr(attr::numDecimals, attrs.numDecimals).unwrap_or(Wire::constant(0.0));
    let num_digits = Wire::attr(attr::numDigits, attrs.numDigits).unwrap_or(Wire::missing());
    let simplify = over_math::simplify_of(ctx, attrs.simplify.as_deref());
    over_math::plan_one_input(
        ctx,
        &attrs.children,
        [at.operand, at.expr],
        |x| Wire::computed(op, vec![x, by]),
        post.map(|p| p.then(simplify, attrs.expand)),
        |w, [operand, expr, value]| {
            let value = if digits_at_times {
                let by_digits = w.hidden_wire(value);
                let places = vec![at.operand, at.numDecimals];
                let by_places = w.hidden(Source::computed(OpSpec::RoundDecimals, places));
                Wire::computed(OpSpec::NanTo, vec![by_digits, by_places])
            } else {
                value
            };
            w.set_planned(Planned {
                operand,
                expr,
                numDecimals: num_decimals,
                numDigits: num_digits,
                value,
            })
        },
    )
}

#[cfg(test)]
#[path = "round.spec.rs"]
mod spec;
