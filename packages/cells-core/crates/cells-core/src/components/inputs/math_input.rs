//! `<mathInput>`: its definition and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::program::{Post, SymKind};

component! {
    /// `<mathInput>`: bound to another cell by a child reference or
    /// `bindValueTo`, it is a numeric input (`expr` NaN). Unbound, its `expr`
    /// is an essential math cell (typing writes a parsed handle) and `value`
    /// evaluates it; a request on `value` writes a constant expression.
    tags: ["mathInput"],
    flags: [copyable],
    reads_as: Math,
    roles: [ImplicitInput],
    response: Math(expr),
    text: Math(expr, value),
    needs: Label,
    extend_value: Scalar(value),
    default_prop: value,
    props {
        // Shown or not, a display setting (ADR 0071).
        hide: display,
        // A mathInput's value is bound by a child reference or `bindValueTo`,
        // else it is the `prefill` (the builder reads it). `plan` sets `expr`
        // from what `value` turned out to be.
        // Typing requests `expr`, or `value` when the input is bound to a
        // number.
        value: children {
            attribute: prefill, bind: bindValueTo, interactive, rendered, infinite, expr_of: expr
        },
        expr: by_planner { interactive, rendered, expr_of: expr },
        // How many entries its value holds (ADR 0041, inside the handle).
        numDimensions: computed(OpSpec::Sym(SymKind::Count), [expr]),
        // Whether a student changed it: the bridge writes 1 with a
        // student's write (ADR 0094).
        valueChanged: by_planner { interactive },
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
        // Attributes read back as the current core shows them (ADR 0122).
        labelIsName: echo("false"),
        format: echo_choice(&["text", "latex"]),
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        unionFromU: echo("false"),
        hideNaN: echo("true"),
        minWidth: echo("50"),
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
    }
    alternate_names {
        immediateValueChanged: valueChanged,
    }
    attributes {
        prefill: Content,
        bindValueTo: Ref,
        // Its value a list of maths, decided at load (LISTS-1.7).
        list: LiteralFlag,
        // `false` keeps the multi-letter symbols a student types whole: a
        // literal, read when what is typed is parsed (ADR 0098).
        splitSymbols: LiteralFlag,
    }
    params { VALUE_CHANGED }
    children: Value,
    planner: Plan(plan),
}

/// The position of `value`: the input's numeric value.
pub const VALUE: usize = Props::AT.value;
/// The position of `expr`: the entered expression, a math cell; NaN when bound.
pub const EXPR: usize = Props::AT.expr;

/// A mathInput bound to a cell (a reference child or `bindValueTo`)
/// stays a numeric input. Unbound, its `expr` is an essential math cell
/// holding the prefill (or its children's text) and `value` evaluates it.
/// A `prefill="$n"` is not a binding: the expression starts as `$n`'s
/// value when the input is first built.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let blank = matches!(attrs.children.value, ChildValue::Blank);
    // Parsing what is typed reads a literal only (ADR 0098).
    if matches!(attrs.splitSymbols, Some(None)) {
        return Err(Error::Unsupported(
            "<mathInput splitSymbols> written with a reference: only a literal is modelled".into(),
        ));
    }
    let mut wiring = ElemWiring::of(ComponentType::MathInput);
    // `value` as a table prop of `children { attribute: prefill, bind:
    // bindValueTo }` is planned.
    let value = match (attrs.bindValueTo, &attrs.prefill) {
        (Some(p), _) => Source::reference(p),
        (None, _) if !blank => ctx.value_of(&attrs.children)?,
        (None, Some(prefill)) => ctx.value_of(prefill)?,
        (None, None) => Source::given(ComponentType::MathInput.prop_defs()[VALUE].default),
    };
    let evaluated = || Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.expr]);
    // A list input bound to a list: the list of its entries, which typing
    // writes as a whole (INTERACTION-1.7), entry by entry where the counts
    // agree, and not at all where they don't.
    // Bound to one value, it sees a list of one entry (INTERACTION-1.7).
    // Bound to a list over a value (its own pieces, another list input):
    // that value, a list, which typing writes whole, any count (ACTIONS-1.4).
    if matches!(attrs.list, Some(Some(true)))
        && let Some(p) = attrs.bindValueTo
        && ctx
            .reference_type(p)
            .ok()
            .flatten()
            .is_some_and(crate::components::values::over_value::is_over_value)
    {
        let bound = Source::reference(p);
        let expr = ctx.operand_expr(&bound).map_or_else(Wire::absent, |id| {
            Source::Flow(Flow::MathHandle(id, Post::None)).into()
        });
        wiring.set_planned(Planned {
            valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
            value: evaluated().into(),
            expr,
        });
        return Ok(wiring);
    }
    if matches!(attrs.list, Some(Some(true)))
        && let Some(p) = attrs.bindValueTo
    {
        let entries = ctx
            .reference_entries(p)
            .unwrap_or_else(|| vec![ListEntry::Ref(p)]);
        let expr = crate::components::values::list::entries_op(ctx, &mut wiring, &entries, true)?;
        wiring.set_planned(Planned {
            valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
            value: evaluated().into(),
            expr,
        });
        return Ok(wiring);
    }
    if attrs.bindValueTo.is_none()
        && blank
        && let Some(ChildValue::Reference(p)) = attrs.prefill.as_ref().map(|v| &v.value)
    {
        wiring.set_planned(Planned {
            valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
            value: evaluated().into(),
            expr: Source::Leaf(Leaf::Scope(ScopeConst::Seed(*p))).into(),
        });
        return Ok(wiring);
    }
    // Bound to a point (or a vector's tail, head or displacement), a
    // value of two cells: the tuple of them, inside math (ADR 0089), its
    // expression; typing a tuple writes each coordinate.
    if let Source::Flow(Flow::Alias(Arg::Ref(p, _))) = value
        && ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Point)
        && let Some(id) = ctx.operand_expr(&value)
    {
        wiring.set_planned(Planned {
            valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
            value: evaluated().into(),
            expr: Source::Flow(Flow::MathHandle(id, Post::None)).into(),
        });
        return Ok(wiring);
    }
    let text_of = attrs.prefill.unwrap_or(attrs.children);
    let bound = matches!(value, Source::Flow(Flow::Alias(_))) || text_of.references > 0;
    if bound {
        // Bound to one reference, its expression is what the reference
        // stands for when that is an expression (a symbolic math's, an
        // input's, an entry of a math list's; ADR 0041): one math leaf,
        // the referent's math cell itself, so typing writes an expression
        // there. Bound to a number, it has none and stays numeric.
        let expr = match &value {
            Source::Flow(Flow::Alias(_)) => {
                ctx.operand_expr(&value).map_or_else(Wire::absent, |id| {
                    Source::Flow(Flow::MathHandle(id, Post::None)).into()
                })
            }
            _ => Wire::absent(),
        };
        wiring.set_planned(Planned {
            valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
            value: value.into(),
            expr,
        });
        return Ok(wiring);
    }
    let text = match &text_of.value {
        ChildValue::Text { text, .. } => text.trim(),
        _ => "",
    };
    let tree = if text.is_empty() {
        None
    } else {
        Some(
            // Build-time only, so a throwaway engine parses it.
            crate::sym::Engine::new()
                .parse_given(text)
                .map_err(|reason| Error::BadMath {
                    text: text.into(),
                    reason,
                })?,
        )
    };
    wiring.set_planned(Planned {
        valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
        value: evaluated().into(),
        expr: Source::Leaf(Leaf::given_math(tree)).into(),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "math_input.spec.rs"]
mod spec;
