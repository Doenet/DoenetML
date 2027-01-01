//! `<extractMath>` (ADR 0104): a part of the math its children are, as the
//! current core's `ExtractMath` reads the math's tree
//! ([`crate::sym::extract`]).

use super::over_math;
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::program::{Post, SymKind};
use crate::sym::Extract;

component! {
    /// `<extractMath type="operand" operandNumber="2">$e</extractMath>`:
    /// the part of its children's math `type` names: an `operand` of the
    /// top operation by its `operandNumber`, the `function` a call applies,
    /// a call's `functionArgument`s or the one of `argumentNumber`, the
    /// `numOperands`, or the `recursiveOperands`, a list of every operand
    /// through nested operations; the blank when there is none. An
    /// `operand` with no `operandNumber` warns, as the current core's.
    tags: ["extractMath"],
    flags: [copyable],
    value: Math(expr),
    props {
        expr: by_planner { rendered, expr_of: expr },
        value: by_planner { rendered, expr_of: expr },
        operandNumber: by_planner,
        argumentNumber: by_planner,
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
        // What a full simplify of its value assumes, as written, else the
        // blank, as a `<math>`'s (ADR 0102); made only where read.
        assumptions: by_planner { derived, expr_of: assumptions },
        // Whether its value is compared in any order, as a `<math>`'s: as
        // written, else a sole reference child's (ADR 0104).
        unordered: display,
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),        ..anchor
    }
    attributes {
        // How its value is typeset, as a `<math>`'s.
        renderMode: Choice(&["inline", "display"]),
        unordered: Flag(false),
        // How its text is read, as a `<math>`'s (ADR 0083), as the current
        // core's.
        format: Text,
        splitSymbols: Bool(true),
        functionSymbols: Text,
        // Done to its value after the operator, as the current core's
        // (#2866).
        simplify: Text,
        expand: OnOrRef,
        createVectors: On,
        createIntervals: On,
        // What a full simplify of its value assumes (ADR 0102).
        assumptions: Math,
        r#type: Text,
        operandNumber: Scalar,
        argumentNumber: Scalar,
    }
    children: Value,
    planner: Plan(plan),
}

/// Its `expr`: an `ExtractMath` of its children held as math and the
/// number `type` reads; `value` evaluates it.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let what = Extract::of(attrs.r#type.as_deref());
    let mut wiring = ElemWiring::of(ctx.component_type());
    // Read from what a reader enters: an info at load (#5180). No operand
    // is a blank; no argument number is all of them, as not written.
    use crate::diagnostics::Meanwhile;
    if what == Extract::Operand {
        ctx.info_if_reader_decides(
            "operandNumber",
            Meanwhile::Blank,
            "`operandNumber` is read from what a reader enters: while that is no number, the operand is a blank",
        );
    }
    if what == Extract::FunctionArgument {
        ctx.info_if_reader_decides(
            "argumentNumber",
            Meanwhile::Unwritten,
            "`argumentNumber` is read from what a reader enters: while that is no number, it is read as not written, all the arguments",
        );
    }
    let operand_number =
        Wire::attr(attr::operandNumber, attrs.operandNumber.clone()).unwrap_or_else(Wire::absent);
    let argument_number =
        Wire::attr(attr::argumentNumber, attrs.argumentNumber.clone()).unwrap_or_else(Wire::absent);
    // An attribute it can't work without: an error at it, boxing it
    // (DIAGNOSTICS-2.1, #5235).
    if what == Extract::Operand && attrs.operandNumber.is_none() {
        return Err(Error::MissingAttribute {
            tag: "extractMath".into(),
            attr: "operandNumber".into(),
            why: "it extracts an operand, and nothing says which".into(),
        });
    }
    // Its text read as a `<math>`'s, by its `format`, `splitSymbols` and
    // `functionSymbols`; scientific notation not, as the current core's.
    let children = &attrs.children;
    let read = match children.value {
        ChildValue::Text { .. } | ChildValue::Math if children.element.is_none() => {
            over_math::reading(ctx, &children.nodes).map(|mut opts| {
                opts.scientific = false;
                opts
            })
        }
        _ => None,
    };
    let held = match read.filter(|opts| !opts.is_default()) {
        Some(opts) => {
            let id = ctx.math_read_with(&children.nodes, opts)?;
            Some(wiring.hidden(Source::sym_expr(id, Post::None)))
        }
        None => held_math(ctx, &mut wiring, children)?,
    };
    let expr = match held {
        Some(held) => {
            let number = match what {
                Extract::FunctionArgument => at.argumentNumber,
                _ => at.operandNumber,
            };
            let part = Wire::computed(
                OpSpec::Sym(SymKind::ExtractMath { what }),
                vec![held, number],
            );
            over_math::done_after_assuming(
                ctx,
                &mut wiring,
                part,
                attrs.simplify.as_deref(),
                attrs.expand,
                (attrs.createVectors, attrs.createIntervals),
                attrs.assumptions.as_deref(),
            )?
        }
        None => (Wire::absent(), Wire::absent()),
    };
    let (expr, assumptions) = expr;
    let value = over_math::value(&mut wiring, at.expr, Wire::absent());
    wiring.set_planned(Planned {
        expr,
        value,
        operandNumber: operand_number,
        argumentNumber: argument_number,
        assumptions,
    });
    Ok(wiring)
}

/// Its children's value held as one math cell (a number too), or none
/// when blank. An element among them is refused.
pub(super) fn held_math(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    children: &ValueChildren,
) -> Result<Option<Port>> {
    if let Some(tag) = &children.element {
        return Err(Error::Unsupported(format!(
            "a <{tag}> inside a <{}>",
            ctx.component_type().tag()
        )));
    }
    if matches!(children.value, ChildValue::Blank) {
        return Ok(None);
    }
    let source = ctx.value_of(children)?;
    let Some(id) = ctx.operand_expr(&source) else {
        return Ok(None);
    };
    let id = ctx.operator_expr(&[id], |texts| texts[0].clone());
    Ok(Some(wiring.hidden(Source::sym_expr(id, Post::None))))
}

#[cfg(test)]
#[path = "extract_math.spec.rs"]
mod spec;
