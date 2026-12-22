//! `<mathInput>`: its definition and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::ActionView;
use crate::error::{Error, Result};
use crate::program::{Post, SymKind, VecOp};
use crate::tick::Request;

component! {
    /// `<mathInput>`: bound to another cell by a child reference or
    /// `bindValueTo`, it is a numeric input (`expr` NaN). Unbound, its `expr`
    /// is an essential math cell (typing writes a parsed handle) and `value`
    /// evaluates it; a request on `value` writes a constant expression.
    /// `immediateValue` is the expression being typed
    /// (`updateImmediateValue`, which the bridge sends for the renderer's
    /// `updateRawValue`) while `expr` is still the one it was typed over,
    /// else `expr`; `updateValue` enters it, as a text input's does
    /// (SAVING-2.4).
    tags: ["mathInput"],
    flags: [copyable, worked],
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
        // The expression being typed, the expression it was typed over,
        // and what it shows while typed (#3277).
        immediateValue: by_planner { expr_of: immediateValue, rendered },
        immediateEdit: by_planner { private, written_by_action, expr_of: immediateEdit },
        immediateBase: by_planner { private, written_by_action },
        // Whether a student entered a value, and whether they typed
        // (ADR 0094).
        valueChanged: by_planner { interactive },
        immediateValueChanged: by_planner { interactive },
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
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
    actions {
        updateImmediateValue: update_immediate_value [Edit],
        updateValue: update_value,
    }
    params { VALUE_CHANGED, IMMEDIATE_VALUE_CHANGED, IMMEDIATE_EDIT, IMMEDIATE_BASE }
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
        planned(&mut wiring, evaluated().into(), expr);
        return Ok(wiring);
    }
    // Bound by its content, one reference (`<mathInput list>$m</mathInput>`),
    // as by `bindValueTo` (INTERACTION-1.7).
    let bound_by = attrs
        .bindValueTo
        .or(match (&attrs.children.value, &attrs.prefill) {
            (ChildValue::Reference(p), None) => Some(*p),
            _ => None,
        });
    if matches!(attrs.list, Some(Some(true)))
        && let Some(p) = bound_by
    {
        let entries = ctx
            .reference_entries(p)
            .unwrap_or_else(|| vec![ListEntry::Ref(p)]);
        let expr = crate::components::values::list::entries_op(ctx, &mut wiring, &entries, true)?;
        planned(&mut wiring, evaluated().into(), expr);
        return Ok(wiring);
    }
    if attrs.bindValueTo.is_none()
        && blank
        && let Some(ChildValue::Reference(p)) = attrs.prefill.as_ref().map(|v| &v.value)
    {
        planned(
            &mut wiring,
            evaluated().into(),
            Source::Leaf(Leaf::Scope(ScopeConst::Seed(*p))).into(),
        );
        return Ok(wiring);
    }
    // Bound to a point (or a vector's tail, head or displacement), a
    // value of two cells: the tuple of them, inside math (ADR 0089), its
    // expression; typing a tuple writes each coordinate.
    if let Source::Flow(Flow::Alias(Arg::Ref(p, _))) = value
        && ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Point)
        && let Some(id) = ctx.operand_expr(&value)
    {
        planned(
            &mut wiring,
            evaluated().into(),
            Source::Flow(Flow::MathHandle(id, Post::None)).into(),
        );
        return Ok(wiring);
    }
    // What gives the expression, which a copy then shares, and a copy
    // with state seeds (ADR 0056).
    let given = if attrs.prefill.is_some() {
        GivenId::Attr(attr::prefill, 0)
    } else {
        GivenId::Children(0)
    };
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
        planned(&mut wiring, value.into(), expr);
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
    planned(
        &mut wiring,
        evaluated().into(),
        Wire::given_math(given, tree),
    );
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "math_input.spec.rs"]
mod spec;

/// A math input's wiring from its `value` and `expr`, with the edit
/// being typed beside them ([`planned`]): the implicit input of an
/// answer is planned with it (ADR 0067).
pub(crate) fn wiring_of(value: Wire, expr: Wire) -> ElemWiring {
    let mut wiring = ElemWiring::of(ComponentType::MathInput);
    planned(&mut wiring, value, expr);
    wiring
}

/// Sets the props a planner chose, `value` and `expr`, with the edit
/// being typed beside them: `immediateValue` chooses the edit while
/// `immediateBase` is `expr` (#3277).
fn planned(wiring: &mut ElemWiring, value: Wire, expr: Wire) {
    let at = Props::PORTS;
    // 2 (the edit) while it was typed over the current expression, else 1.
    let current = wiring.hidden(Source::computed(
        OpSpec::Eq,
        vec![at.immediateBase, at.expr],
    ));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, current, 1.0));
    wiring.set_planned(Planned {
        valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
        value,
        expr,
        immediateValue: Source::vector(
            VecOp::Choose { n: 2 },
            vec![pick, at.expr, at.immediateEdit],
        )
        .into(),
        immediateEdit: Wire::given_math(GivenId::Param(param::IMMEDIATE_EDIT), None),
        // No expression: no edit yet.
        immediateBase: Wire::param(param::IMMEDIATE_BASE, -1.0),
        immediateValueChanged: Wire::param(param::IMMEDIATE_VALUE_CHANGED, 0.0),
    });
}

/// `updateImmediateValue(expr)`: the expression being typed, a handle the
/// bridge parsed (`parse_math_for`), typed over the current expression.
fn update_immediate_value(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    let Some(&expr) = args.first() else {
        return Vec::new();
    };
    vec![
        view.request(at.immediateEdit, expr),
        view.request(at.immediateBase, view.value(at.expr)),
        view.request(at.immediateValueChanged, 1.0),
    ]
}

/// `updateValue`: the expression being typed entered, `expr` set to it,
/// when it was typed over the current expression and differs from it.
/// Read from the edit and its base, which are state: `immediateValue` may
/// not be computed (a pruned load).
fn update_value(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    let (edit, expr) = (view.value(at.immediateEdit), view.value(at.expr));
    if view.value(at.immediateBase).to_bits() != expr.to_bits() || edit.to_bits() == expr.to_bits()
    {
        return Vec::new();
    }
    // The edit is done with: its base is -1, which no value is (as at
    // load), so `immediateValue` is `expr` again: the edit where the
    // request lands, what was there where it is refused (a value that
    // does not run backward snaps back, as on the current core).
    vec![
        view.request(at.expr, edit),
        view.request(at.immediateBase, -1.0),
        view.request(at.valueChanged, 1.0),
        view.request(at.immediateValueChanged, 1.0),
    ]
}
