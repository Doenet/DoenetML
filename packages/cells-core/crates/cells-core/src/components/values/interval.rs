//! `<interval>`: a math whose tuples and arrays of two are intervals.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::OrRef;
use crate::components::define::*;
use crate::error::{Error, Result};

component! {
    /// `<interval>`: a `<math>` with `createIntervals` always on (ADR 0041,
    /// decision 8): `(a, b)` is the open interval, `[a, b]` the closed one,
    /// `(a, b]` and `[a, b)` as written. Its text is one expression,
    /// never a point.
    tags: ["interval"],
    flags: [copyable, gives_domain, shows_evaluations],
    text: Math(expr, value),
    settle: FromMathText(settled_type),
    extend_value: Expr(super::math::extended),
    default_prop: value,
    props {
        // Set by the builder from its children, as a math's are.
        expr: children { rendered, expr_of: expr },
        value: children { rendered, expr_of: expr },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Attributes read back as the current core shows them (ADR 0124).
        format: echo_choice(&["text", "latex"]),
        simplify: echo_choice(crate::components::values::math::SIMPLIFY),
        expand: echo("false"),
        renderMode: echo_choice(&["inline", "display"]),
        createVectors: echo("false"),
        // Always on: its pairs are intervals.
        createIntervals: echo("true"),
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        displayBlanks: echo("true"),
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        // Whether its value is compared in any order, as a `<math>`'s: as
        // written, else not given (#2866).
        unordered: display,
        // What a full simplify assumes, as written, else the blank, as a
        // `<math>`'s (ADR 0102); made only where read.
        assumptions: by_planner { derived, expr_of: assumptions },
        ..anchor
    }
    // How it is typeset, inline or display: its view's, as a `<math>`'s
    // (#2866).
    presentation { renderMode }
    attributes {
        expand: OnOrRef,
        simplify: TextOrRef,
        createVectors: On,
        // What a full simplify assumes (ADR 0102).
        assumptions: Math,
        unordered: Flag(false),
    }
    // A click or a focus: what waits on it acts (ADR 0092, LISTS-2.6).
    actions {
        mathClicked: crate::components::geometry::point::nothing [Click],
        mathFocused: crate::components::geometry::point::nothing [Focus],
    }
    children: Math,
    planner: Plan(plan),
}

/// An interval is one expression whatever its text.
fn settled_type(_: &[Token]) -> ComponentType {
    ComponentType::Interval
}

fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let ParsedMath::Expr(id) = ctx.parsed_math()? else {
        return Err(Error::Internal("an interval is one expression".into()));
    };
    let attrs = Attrs::of(ctx.record());
    // Any level simplifies fully.
    let (simplify, level) = match &attrs.simplify {
        Some(OrRef::Literal(text)) => (
            !matches!(&*text.trim().to_ascii_lowercase(), "false" | "none"),
            None,
        ),
        Some(OrRef::Ref(p)) => (false, Some(*p)),
        None => (false, None),
    };
    // Where a reference says how far, expanded only as that says.
    let expand = attrs.expand && level.is_none();
    let post = super::math::post_of(expand, simplify).with_shapes(attrs.createVectors, true);
    let mut wiring = super::math::wiring_of_type(ComponentType::Interval, id, post);
    // A full simplify assumes its assumptions, as a `<math>`'s (ADR 0104).
    let full = simplify
        && ctx
            .written_attr_text("simplify")
            .and_then(|t| crate::program::simplify_level(&t))
            == Some(crate::program::Simplify::Full);
    let shapes = crate::program::Post::None.with_shapes(attrs.createVectors, true);
    let (expr, assumptions) = crate::components::operators::over_math::assuming(
        ctx,
        &mut wiring,
        attrs.assumptions.as_deref(),
        full.then_some((id, shapes)),
        attrs.expand,
        Wire::absent(),
    )?;
    if full && attrs.assumptions.is_some() {
        wiring.replace(Props::PORTS.expr, expr.source);
    }
    if let Some(p) = level {
        let at = Props::PORTS.expr;
        let expr = wiring.take(at).into();
        let assumptions = attrs.assumptions.as_deref();
        let expr =
            super::math::simplified_by(ctx, &mut wiring, expr, p, attrs.expand, assumptions)?;
        wiring.replace(at, expr.source);
    }
    wiring.set_planned([(Props::PORTS.assumptions, assumptions)]);
    Ok(wiring)
}

#[cfg(test)]
#[path = "interval.spec.rs"]
mod spec;
