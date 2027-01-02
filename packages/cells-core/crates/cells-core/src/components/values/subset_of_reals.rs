//! `<subsetOfReals>`: a subset of the real numbers, written as intervals
//! and points or as inequalities.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::OrRef;
use crate::components::define::*;
use crate::components::operators::over_math;
use crate::error::{Error, Result};
use crate::program::{Post, SymKind};
use crate::sym::SubsetPart;

component! {
    /// `<subsetOfReals>`: the subset of the reals its math names (ADR
    /// 0041, decision 8): intervals and points (`(4, 5] union {7}`), set
    /// operations (`union`, `intersect`, `^c`), inequalities and
    /// memberships in its `variable` (`x > 1`, `x in [0, 1)`, `{t | t >
    /// 0}`). Its `expr` is that subset as the JavaScript core writes it,
    /// merged into intervals and points, or as inequalities with
    /// `displayMode="inequalities"`; no subset is the blank. A write to it
    /// writes the subset, as it is written, to what it reads.
    tags: ["subsetOfReals"],
    flags: [copyable],
    text: Math(expr, value),
    settle: FromMathText(settled_type),
    // As one with the value written in it, read in its own `variable` and
    // shown in its own `displayMode`.
    extend_value: Children,
    default_prop: value,
    props {
        expr: by_planner { rendered, expr_of: expr },
        value: by_planner { rendered, expr_of: expr },
        // The math cell holding its variable's symbol.
        variable: by_planner,
        // Its parts, each a math cell holding a list (one entry alone,
        // none empty): the ends of its intervals and its points, whether
        // each is in it, its intervals, its points that end no interval.
        points: by_planner { rendered },
        pointsClosed: by_planner { rendered },
        intervals: by_planner { rendered },
        isolatedPoints: by_planner { rendered },
        // Attributes read back as the current core shows them (ADR 0124).
        format: echo_choice(&["text", "latex"]),
        simplify: echo_choice(crate::components::values::math::SIMPLIFY),
        expand: echo("false"),
        renderMode: echo_choice(&["inline", "display"]),
        createVectors: echo("false"),
        createIntervals: echo("true"),
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        displayBlanks: echo("true"),
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        displayMode: echo_choice(&["intervals", "inequalities"]),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        // Whether its value is compared in any order, as a `<math>`'s: as
        // written, else not given (#2866).
        unordered: display,
        // Its `assumptions` as written, else the blank; made only where
        // read (ADR 0127).
        assumptions: by_planner { derived, expr_of: assumptions },
        ..anchor
    }
    // How it is typeset, inline or display: its view's, as a `<math>`'s
    // (#2866).
    presentation { renderMode }
    attributes {
        variable: Content,
        displayMode: Content,
        unordered: Flag(false),
        // A `<math>`'s, read back: a subset is written merged into
        // intervals and points whatever they say.
        simplify: TextOrRef,
        expand: OnOrRef,
        createVectors: On,
        createIntervals: On,
        assumptions: Math,
    }
    // A subset written with no reference: what a change wrote to it, and
    // whether one did (#5493).
    params { WRITTEN, ENTERED }
    children: Math,
    planner: Plan(plan),
}

/// A subset is one expression whatever its text.
fn settled_type(_: &[Token]) -> ComponentType {
    ComponentType::SubsetOfReals
}

/// How it is shown: as written (inequalities or not), or as a value a
/// reference gives says, `inequalities` (in any case) or else intervals
/// (#5469).
enum DisplayMode {
    Written(bool),
    Following(Source),
}

/// Its wiring over math `id` and the variable `variable`, shown as `mode`
/// says; `held` when it is written with no reference.
fn wiring_of(
    ctx: &mut PlanCtx<'_, '_>,
    id: ExprId,
    variable: Source,
    mode: DisplayMode,
    held: bool,
) -> ElemWiring {
    let mut wiring = ElemWiring::of(ComponentType::SubsetOfReals);
    // The math as written: its pairs are read as intervals by the subset
    // operator, so one reference is an alias a write reaches, and a
    // change solves for the references in it. One with none is as written
    // until a change is written to it, then that, saved (#5493).
    let written = Source::sym_expr(id, Post::None);
    let raw = if held {
        let entered = wiring.hidden_wire(Wire::given(GivenId::Param(param::ENTERED), 0.0));
        let written = wiring.hidden(written);
        let changed = wiring.hidden_wire(Wire::given_math(GivenId::Param(param::WRITTEN), None));
        wiring.hidden(Source::vector(
            crate::program::VecOp::Follow,
            vec![entered, written, changed],
        ))
    } else {
        wiring.hidden(written)
    };
    let at = Props::PORTS;
    let part_as = |part: SubsetPart, inequalities: bool| -> Wire {
        Source::computed(
            OpSpec::Sym(SymKind::Subset { part, inequalities }),
            vec![raw, at.variable],
        )
        .into()
    };
    // Its parts other than its value are the same either way.
    let part = |part: SubsetPart| part_as(part, false);
    let expr = match mode {
        DisplayMode::Written(inequalities) => part_as(SubsetPart::Value, inequalities),
        // Each way, the one the mode names shown, and written through.
        DisplayMode::Following(mode) => {
            let mode = wiring.hidden(mode);
            let key = ctx.intern("inequalities");
            let key = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(key))));
            let equals = OpSpec::Sym(SymKind::TextEquals {
                case_insensitive: true,
                matching: crate::program::TextMatch::Whole,
                blanks: true,
            });
            let is = wiring.hidden(Source::computed(equals, vec![mode, key]));
            let pick = wiring.hidden(Source::computed_k(OpSpec::Add, is, 1.0));
            let intervals = wiring.hidden_wire(part_as(SubsetPart::Value, false));
            let inequalities = wiring.hidden_wire(part_as(SubsetPart::Value, true));
            Wire::computed(
                OpSpec::Vec(crate::program::VecOp::Choose { n: 2 }),
                vec![pick, intervals, inequalities],
            )
        }
    };
    wiring.set_planned(Planned {
        expr,
        value: Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.expr]).into(),
        variable: variable.into(),
        points: part(SubsetPart::Points),
        pointsClosed: part(SubsetPart::PointsClosed),
        intervals: part(SubsetPart::Intervals),
        isolatedPoints: part(SubsetPart::IsolatedPoints),
        assumptions: Wire::absent(),
    });
    wiring
}

/// Content that is no subset of the real numbers has a warning at the
/// element, or an info at load where it reads what a reader enters
/// (DIAGNOSTICS-2.1, DIAGNOSTICS-2.9, #5543).
/// `variable`: its symbol, `None` where a reference's, not known here.
fn tell_no_subset(ctx: &mut PlanCtx<'_, '_>, id: ExprId, variable: Option<&str>) {
    if ctx.subset_may_be_none() {
        ctx.info_at_attribute(
            None,
            "cells-subset-may-be-none",
            "This `<subsetOfReals>` is read from what a reader enters. While that is not a subset of the real numbers, it is a blank, `＿`.",
            &[],
        );
        return;
    }
    if let Some(variable) = variable
        && ctx.holds_no_subset(id, variable)
    {
        ctx.warn_with(
            "cells-not-a-subset",
            "This `<subsetOfReals>` doesn't hold a subset of the real numbers, so it is a blank, `＿`. Write one, such as `(1, 2]`, `{3}` or `x > 1`.",
            &[],
        );
    }
}

/// The variable the attribute `variable` gives, `x` where it gives none,
/// and its symbol where the load knows it: a `<subsetOfRealsInput>`'s too.
pub(crate) fn plan_variable(
    ctx: &mut PlanCtx<'_, '_>,
    variable: Option<&ValueChildren>,
) -> (Source, Option<String>) {
    let written = match variable.map(|v| &v.value) {
        Some(ChildValue::Text { text, .. }) => Some(super::curve::variable_named(ctx, text)),
        _ => None,
    };
    let known = match variable.map(|v| &v.value) {
        Some(ChildValue::Reference(_)) => ctx.attr_fixed_text("variable"),
        _ => Some(written.clone().unwrap_or_else(|| "x".into())),
    };
    ctx.info_if_reader_decides(
        "variable",
        crate::diagnostics::Meanwhile::Unwritten,
        "`variable` is read from what a reader enters. While that is no value it takes, it is read as not written.",
    );
    let source = match variable.map(|v| &v.value) {
        Some(ChildValue::Text { .. }) => ctx.symbol(written.as_deref().unwrap_or("x")),
        // A reference: the expression it stands for (a math input's).
        Some(ChildValue::Reference(p)) => {
            let source = Source::reference(*p);
            match ctx.operand_expr(&source) {
                Some(leaf) => Source::Flow(Flow::MathHandle(leaf, Post::None)),
                None => ctx.symbol("x"),
            }
        }
        _ => ctx.symbol("x"),
    };
    (source, known)
}

fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let ParsedMath::Expr(id) = ctx.parsed_math()? else {
        return Err(Error::Internal("a subset is one expression".into()));
    };
    let attrs = Attrs::of(ctx.record());
    let (variable, known) = plan_variable(ctx, attrs.variable.as_ref());
    tell_no_subset(ctx, id, known.as_deref());
    let mode = match attrs.displayMode.as_ref().map(|v| &v.value) {
        Some(ChildValue::Text { text, .. }) => {
            DisplayMode::Written(match text.trim().to_ascii_lowercase().as_str() {
                "inequalities" => true,
                "intervals" => false,
                other => {
                    ctx.error_not_boxing(&crate::error::Error::BadKeyword {
                        attr: "displayMode".into(),
                        text: other.to_string(),
                        allowed: "intervals, inequalities".into(),
                    });
                    false
                }
            })
        }
        None | Some(ChildValue::Blank) => DisplayMode::Written(false),
        // One reference: the mode it gives, as it changes (#5469).
        Some(ChildValue::Reference(p)) => DisplayMode::Following(Source::reference(*p)),
        Some(_) => {
            ctx.warn_with(
                "cells-unsupported-attribute",
                "a displayMode that follows a value is not supported yet; shown as intervals",
                &crate::diagnostics::given_by_reference("displayMode", "subsetOfReals"),
            );
            DisplayMode::Written(false)
        }
    };
    // Written as text alone, with no reference or element in it.
    let held = attrs
        .children
        .as_deref()
        .is_none_or(|nodes| ctx.literal_text(nodes).is_some());
    let mut wiring = wiring_of(ctx, id, variable, mode, held);
    match &attrs.simplify {
        Some(OrRef::Ref(p)) => super::math::told_word(ctx, "simplify", *p, super::math::SIMPLIFY),
        Some(OrRef::Literal(text)) => super::math::told_simplify(ctx, Some(text)),
        None => {}
    }
    let assumptions = attrs.assumptions.as_deref();
    let (_, prop) =
        over_math::assuming(ctx, &mut wiring, assumptions, None, false, Wire::absent())?;
    wiring.set_planned([(Props::PORTS.assumptions, prop)]);
    Ok(wiring)
}

#[cfg(test)]
#[path = "subset_of_reals.spec.rs"]
mod spec;
