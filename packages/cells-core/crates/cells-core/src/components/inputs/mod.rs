//! Number input, boolean input, choice input (and its choices), math
//! input, text input and slider: types whose value a user sets. Each value is an essential cell unless bound to another.

use super::define::*;

/// How a fraction or a matrix input reads literal math it is written with
/// (a prefill, a default entry), as its boxes read what is typed
/// (`Document::parse_math_latex_for`): LaTeX with `format="latex"`, and
/// its `splitSymbols`, `functionSymbols` and `parseScientificNotation`.
pub(crate) fn boxes_reading(
    format: Option<&str>,
    split_symbols: bool,
    function_symbols: Option<&str>,
    scientific: bool,
) -> crate::sym::ParseOpts {
    crate::sym::ParseOpts {
        latex: format.is_some_and(|f| f.trim().eq_ignore_ascii_case("latex")),
        no_split: !split_symbols,
        scientific,
        function_symbols: function_symbols
            .map(|t| t.split_whitespace().map(str::to_string).collect()),
        ..Default::default()
    }
}

/// The least width of each box of a fraction or a matrix input
/// (`minComponentWidth`, #5192): `20px` where none is written, or none is
/// read ([`least_width`]).
pub(crate) fn min_component_width(
    ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
    wiring: &mut crate::compile::api::ElemWiring,
    written: Option<&crate::compile::api::ValueChildren>,
) -> crate::error::Result<crate::compile::api::Wire> {
    least_width(ctx, wiring, "minComponentWidth", written, "20px")
}

/// The least width attribute `name` gives an input's box, a size in its
/// normal form (`120px`; mathInput.min-width). Written as text, one
/// that can't be read, is negative or is a percentage is an error at the
/// attribute; written with a reference, it is what that reads where the
/// document runs, as a text input's `width` (textInput.size). `default`
/// where none is written, or none is read.
pub(crate) fn least_width(
    ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
    wiring: &mut crate::compile::api::ElemWiring,
    name: &str,
    written: Option<&crate::compile::api::ValueChildren>,
    default: &str,
) -> crate::error::Result<crate::compile::api::Wire> {
    use crate::compile::api::{ChildValue, Leaf, Source};
    use crate::program::OpSpec;
    let literal = match written.map(|w| &w.value) {
        None => Some(None),
        Some(ChildValue::Text { text, .. }) => Some(Some(text.clone())),
        Some(ChildValue::Blank) => Some(Some(String::new())),
        Some(_) => None,
    };
    if let Some(text) = literal {
        let size = text_input::length(ctx, name, text.as_deref(), default);
        return Ok(Source::Leaf(Leaf::GivenText(Some(ctx.intern(&size)))).into());
    }
    let written = written.expect("a reference is written");
    let text = crate::components::values::text::size_written(ctx, wiring, written)?;
    let text = wiring.hidden_wire(text);
    let default = ctx.intern(default);
    let default = wiring.hidden(Source::constant(default.to_value()));
    Ok(Source::computed(
        OpSpec::Sym(crate::program::SymKind::SizeText { percent: false }),
        vec![text, default],
    )
    .into())
}

/// Literal math `text`, read as `opts` say, at build time.
pub(crate) fn literal_math(
    text: &str,
    opts: &crate::sym::ParseOpts,
) -> std::result::Result<crate::sym::Tree<crate::compile::api::RefId>, String> {
    // Build-time only, so a throwaway engine parses it.
    let mut engine = crate::sym::Engine::new();
    let latex_only = crate::sym::ParseOpts {
        latex: true,
        ..Default::default()
    };
    if opts.is_default() {
        engine.parse_given(text)
    } else if *opts == latex_only {
        engine.parse_latex_tree(text)
    } else if opts.latex {
        // With its other options, as what is typed into a box is read
        // (`Document::parse_math_latex_for`).
        let latex = crate::sym::latex_input::normalize(text, false);
        let latex = crate::sym::latex_input::wrap_words(&latex, !opts.no_split, opts.scientific);
        engine.parse_tree_as(&latex, Some(opts))
    } else {
        engine.parse_tree_as(text, Some(opts))
    }
}

/// What the literal math of attribute `attr` read as `opts` say gave: math
/// that doesn't parse is a warning at the attribute, and `blank`, so that
/// the input is there to enter in (VALUES-1.2, DIAGNOSTICS-2.2). What the
/// build reads only with no other options (a matrix's LaTeX) stays
/// refused.
pub(crate) fn blank_on_bad_math<T>(
    ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
    attr: &str,
    opts: &crate::sym::ParseOpts,
    read: crate::error::Result<T>,
    blank: T,
) -> crate::error::Result<T> {
    match read {
        Err(error @ crate::error::Error::BadMath { .. })
            if !opts.latex
                || matches!(&error, crate::error::Error::BadMath { text, .. }
                    if crate::sym::Engine::new().parse_latex_tree::<crate::compile::api::RefId>(text).is_err()) =>
        {
            ctx.warn_at_attribute(attr, error.code(), &error.to_string(), &error.args());
            Ok(blank)
        }
        read => read,
    }
}

/// `focusChanged`: the reader's focus entering (`1`) or leaving (`0`) an
/// input, written to its `focused` as the current core writes it, and
/// never saved. Nothing waits on it: it is no act (ACTIONS-2.1).
pub(crate) fn focus_changed(
    view: &crate::document::ActionView<'_>,
    args: &[f64],
) -> Vec<crate::tick::Request> {
    let Some(pi) = view.type_of(view.comp()).prop_index("focused") else {
        return Vec::new();
    };
    let focused = args.first().is_some_and(|&v| v != 0.0 && !v.is_nan());
    vec![view.request(pi, if focused { 1.0 } else { 0.0 })]
}

/// Whether a reader changed an input of boxes, port `changed`, or typed in
/// one of them, port `typed` (INTERACTION-1.8, #5820).
fn changed_or_typed(
    wiring: &mut crate::compile::api::ElemWiring,
    changed: crate::compile::api::Port,
    typed: crate::compile::api::Port,
) -> crate::compile::api::Wire {
    use crate::compile::api::*;
    use crate::components::define::*;
    let both = wiring.hidden(Source::computed(OpSpec::Add, vec![changed, typed]));
    Source::op(OpSpec::Lt, vec![Arg::Const(0.0), Arg::Own(both)]).into()
}

/// The requests that set to 1 flag `name` of the input whose box acts.
fn mark_owner(view: &crate::document::ActionView<'_>, name: &str) -> Option<crate::tick::Request> {
    let mut at = view.parent_of(view.comp());
    while let Some(c) = at {
        if let Some(pi) = view.type_of(c).prop_index(name) {
            return Some(view.request_of(c, pi, 1.0));
        }
        at = view.parent_of(c);
    }
    None
}

/// The props of a box that hold what is typed in it: its expression, the
/// edit, what it was typed over, and its LaTeX.
fn box_edit_props(view: &crate::document::ActionView<'_>) -> Option<[usize; 4]> {
    let ty = view.type_of(view.comp());
    Some([
        ty.prop_index("expr")?,
        ty.prop_index("immediateEdit")?,
        ty.prop_index("immediateBase")?,
        ty.prop_index("typedLatex")?,
    ])
}

/// `updateImmediateValue(expr, latex?)` of a box of a matrix or a fraction
/// input: what is being typed in it, as a math input's (#5820).
pub(crate) fn update_box_edit(
    view: &crate::document::ActionView<'_>,
    args: &[f64],
) -> Vec<crate::tick::Request> {
    let (Some([expr, edit, base, typed]), Some(&new)) = (box_edit_props(view), args.first()) else {
        return Vec::new();
    };
    let latex = args.get(1).copied().unwrap_or(crate::compile::ir::NO_VALUE);
    let mut out = vec![
        view.request(edit, new),
        view.request(base, view.value(expr)),
        view.request(typed, latex),
    ];
    out.extend(mark_owner(view, "boxTyped"));
    out
}

/// `updateValue` of a box: what is being typed in it entered, where it was
/// typed over the expression the box holds. An entry equal to it changes
/// nothing, but ends the following of a prefill (INTERACTION-1.8).
pub(crate) fn enter_box_edit(
    view: &crate::document::ActionView<'_>,
    _args: &[f64],
) -> Vec<crate::tick::Request> {
    let Some([expr, edit, base, _]) = box_edit_props(view) else {
        return Vec::new();
    };
    let (over, now, new) = (view.value(base), view.value(expr), view.value(edit));
    let same = |a: f64, b: f64| a == b || (a.is_nan() && b.is_nan());
    if over == crate::document::NO_EDIT || !same(over, now) {
        return Vec::new();
    }
    let mut out = vec![
        view.request(expr, new),
        view.request(base, crate::document::NO_EDIT),
    ];
    if !same(new, now) {
        out.extend(mark_owner(view, "valueChanged"));
    }
    out
}

pub(crate) mod call_action;
pub mod choice_input;
pub(crate) mod fraction_input;
pub(crate) mod item_slider;
pub mod math_input;
pub(crate) mod matrix_input;
pub mod text_input;
pub(crate) mod trigger_set;
pub mod update_value;
// parsons group
pub(crate) mod card_sort;
pub(crate) mod matching;
pub(crate) mod parsons;
pub(crate) mod pretzel;
// structure-pages group
pub(crate) mod animate_from_sequence;
// inputs-ode group
pub(crate) mod code_editor;
pub(crate) mod subset_of_reals_input;

/// What presses a button besides a student (ADR 0042): its `triggerWhen`,
/// read as a `<boolean>`'s content is (a literal, one reference, or a
/// condition), in a port of `wiring`; 0 when not given.
pub(crate) fn trigger_when(
    ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
    when: Option<crate::compile::api::ValueChildren>,
    wiring: &mut crate::compile::api::ElemWiring,
) -> crate::error::Result<crate::compile::api::Wire> {
    use crate::compile::api::{ChildValue, Wire};
    let Some(when) = when else {
        return Ok(Wire::constant(0.0));
    };
    if let Some(tag) = &when.element {
        return Err(crate::error::Error::Unsupported(format!(
            "a <{tag}> in triggerWhen"
        )));
    }
    let literal = match &when.value {
        ChildValue::Blank => Some(0.0),
        ChildValue::Text { text, .. } => match text.trim().to_ascii_lowercase().as_str() {
            "true" => Some(1.0),
            "false" => Some(0.0),
            s => s.parse::<f64>().ok().map(|v| f64::from(v == 1.0)),
        },
        _ => None,
    };
    Ok(match (literal, when.value) {
        (Some(v), _) => Wire::constant(v),
        // Read as a `<boolean>` of it is: a text is not true or false.
        (None, ChildValue::Reference(p)) => {
            crate::components::values::boolean::referenced(ctx, p, &when.nodes, wiring)?
        }
        (None, _) => Wire::own(ctx.condition(&when.nodes, wiring)?),
    })
}

/// Whether a button sits inside a `<triggerSet>`, which presses it, so it
/// is hidden, as the current core hides it (a dependency in the tree, ADR
/// 0050).
pub(crate) fn in_trigger_set(ctx: &mut crate::compile::api::PlanCtx<'_, '_>) -> bool {
    use crate::components::ComponentType;
    ctx.ancestor_prop(|ty| ty == ComponentType::TriggerSet, "hide")
        .is_some()
}

/// The slider's spec: `slider` is an inline module below, so its spec file
/// sits beside this one.
#[cfg(all(test, feature = "testing"))]
#[path = "slider.spec.rs"]
mod slider_spec;
// The specs of `numberInput`, `booleanInput` and `choice`, inline modules
// below.
#[cfg(all(test, feature = "testing"))]
#[path = "boolean_input.spec.rs"]
mod boolean_input_spec;
#[cfg(all(test, feature = "testing"))]
#[path = "choice.spec.rs"]
mod choice_spec;
#[cfg(all(test, feature = "testing"))]
#[path = "number_input.spec.rs"]
mod number_input_spec;

pub(crate) mod number_input {
    use super::*;

    component! {
        /// `<numberInput>`.
        tags: ["numberInput"],
        flags: [copyable, worked],
        reads_as: Number,
        text: Number(value),
        needs: Label,
        extend_value: Scalar(value),
        default_prop: value,
        props {
            // Shown or not, a display setting (ADR 0071).
            hide: display,
            value: attr(NO_VALUE) { interactive, rendered },
        }
        planner: Props,
    }
}

/// `<booleanInput>`: a checkbox.
pub mod boolean_input {
    use super::*;

    component! {
        /// A checkbox: its value cell holds 0 or 1 like any other `f64` cell,
        /// essential unless a `$ref` child or `bindValueTo` names another
        /// (a `<boolean>`'s; a child wins), and checked at first when
        /// `prefill` is true.
        tags: ["booleanInput"],
        flags: [copyable, worked, prefill_condition],
        reads_as: Boolean,
        roles: [ImplicitBooleanInput],
        response: Boolean(value),
        // In text, its value (`true` or `false`), not its label.
        text: Boolean(value),
        needs: Label,
        extend_value: Scalar(value),
        default_prop: value,
        props {
            // Shown or not, a display setting (ADR 0071).
            hide: display,
            value: children { attribute: prefill, bind: bindValueTo, interactive, rendered },
            // Whether a student changed it: the bridge writes 1 with a
            // student's write (ADR 0094).
            valueChanged: by_planner { interactive, boolean },
            // Where its label sits (ADR 0089).
            labelPosition: choice(crate::components::BOOLEAN_INPUT_LABEL_POSITIONS) { rendered },
            // Its label as text (INHERITANCE-1.9): planned after its planner
            // (`plan_label`), a reference reading a `<label>` child first.
            label: display { text },
            // Attributes read back as the current core shows them (ADR 0124).
            labelIsName: echo("false"),
            // Whether the reader's focus is in it: written by its
            // `focusChanged`, never saved (`Document::save_state`).
            focused: by_planner { written_by_action, boolean },
            asToggleButton: echo("false"),
            positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
            // Where it sits in a graph, as a text's (#4153).
            ..anchor
        }
        combined_props {
            anchor: [anchorX, anchorY],
        }
        // Drawn as a button that stays pressed (booleanInput.toggle-button).
        presentation { asToggleButton }
        attributes {
            prefill: Value,
            bindValueTo: Ref,
        }
        actions { focusChanged: crate::components::inputs::focus_changed [Edit] }
        params { VALUE_CHANGED, ENTERED, FOCUSED }
        children: Value,
        planner: Plan(plan),
    }

    /// The value bound by reference `p`: an alias of it. A number, a math,
    /// a text or a point is not true or false: a type mix, an error, and
    /// None, bound to nothing (VALUES-1.4, INTERACTION-1.1, #3311).
    fn bound(
        ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
        p: crate::compile::api::RefId,
    ) -> Option<crate::compile::api::Wire> {
        use crate::compile::api::{Source, ValueKind};
        match ctx.ref_kind(p) {
            Some(
                kind @ (ValueKind::Number
                | ValueKind::Math
                | ValueKind::Text
                | ValueKind::Point
                | ValueKind::List),
            ) if !ctx.reads_response(p) => {
                let message = ctx.not_a_boolean(p, kind);
                ctx.type_mix(Some(p), &message);
                None
            }
            _ => Some(Source::reference(p).into()),
        }
    }

    /// `value` aliases what a lone `$ref` child names, else what
    /// `bindValueTo` names, as the current core reads them; otherwise it
    /// is a given value, the `prefill`'s (unchecked when none).
    fn plan(
        ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
    ) -> crate::error::Result<crate::compile::api::ElemWiring> {
        use crate::compile::api::*;
        let mut attrs = Attrs::of(ctx.record());
        let at_times = bound_at_times(ctx, &mut attrs.children, &mut attrs.bindValueTo);
        let at_times = at_times.and_then(|p| Some((p, bound(ctx, p)?)));
        // An element child (a `<description>`) binds nothing, as before.
        let element = attrs.children.element.is_some();
        let mut follows = None;
        let mut wiring = ElemWiring::of(crate::components::ComponentType::BooleanInput);
        // A text is not true or false, and it starts as false.
        let of_text = match &attrs.prefill {
            Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) => Some(*p),
            Some(Source::Flow(Flow::Op(_, args))) => match args[..] {
                [Arg::Ref(p, _)] => Some(p),
                _ => None,
            },
            _ => None,
        }
        .filter(|&p| ctx.ref_kind(p) == Some(ValueKind::Text) && !ctx.reads_response(p));
        if let Some(p) = of_text
            && matches!(attrs.children.value, ChildValue::Blank)
            && attrs.bindValueTo.is_none()
        {
            let message = ctx.not_a_boolean(p, ValueKind::Text);
            ctx.type_mix(Some(p), &message);
        }
        // A prefill written as a condition (`not $b`), read as the boolean
        // it is and followed the same way (#3649).
        let condition = match (&attrs.children.value, &attrs.bindValueTo, &attrs.prefill) {
            (ChildValue::Blank, None, None) => ctx.condition_attr_nodes("prefill"),
            _ => None,
        };
        let binding = match (&attrs.children.value, attrs.bindValueTo.as_ref()) {
            (ChildValue::Reference(p), _) if !element => bound(ctx, *p),
            (_, Some(p)) if element => bound(ctx, *p),
            (ChildValue::Blank, Some(p)) => bound(ctx, *p),
            _ => None,
        };
        let own = !element && matches!(attrs.children.value, ChildValue::Reference(_));
        let value: Wire = match (&attrs.children.value, binding) {
            (_, Some(bound)) => bound,
            // A value written in it that is no boolean is false, which a
            // check changes nothing of (#3614).
            _ if own => Source::constant(0.0).into(),
            // A prefill naming a value is followed until a value is
            // written to the input (ADR 0012, amended; #3649), not bound:
            // the prefill until then, else what was written, held as its
            // own (`VecOp::Follow`).
            (ChildValue::Blank, None)
                if matches!(attrs.prefill, Some(Source::Flow(Flow::Alias(Arg::Ref(..))))) =>
            {
                follows = attrs.prefill.clone();
                Wire::absent()
            }
            (ChildValue::Blank, None) => Wire::attr(attr::prefill, attrs.prefill)
                .unwrap_or_else(|| Wire::given_by(attr::prefill, 0.0)),
            _ if element => Wire::attr(attr::prefill, attrs.prefill)
                .unwrap_or_else(|| Wire::given_by(attr::prefill, 0.0)),
            // A value written in place, as a `<boolean>` holding it reads it
            // (INTERACTION-1.1, #3634).
            _ => crate::components::values::boolean::content(
                ctx,
                attrs.children.clone(),
                &mut wiring,
            )?,
        };
        // A conditional written in it is false while it shows nothing: a
        // boolean is never blank (VALUES-1.3, CHOICES-1.8, #5217). A check
        // reaches the case shown (INTERACTION-1.1).
        let value = match ctx.lone_element(&attrs.children.nodes).as_deref() {
            Some("conditionalContent") => {
                let port = wiring.hidden(value.source);
                Source::computed_k(crate::program::OpSpec::BlankTo, port, 0.0).into()
            }
            _ => value,
        };
        // A toggle button draws its label in the button: where it sits is
        // ignored, a warning (booleanInput.label-position, #4212).
        // Written here, or on what it extends or copies, which it is
        // again (REFERENCES-1.9, COPIES-1.9, #5048).
        let toggle = ctx
            .written_attr_text("asToggleButton")
            .or_else(|| ctx.extend_chain_attr_text("asToggleButton"))
            .is_some_and(|t| !t.trim().eq_ignore_ascii_case("false"));
        if toggle && ctx.written_attr_text("labelPosition").is_some() {
            // a toggle button's label is in it (#4212): the attribute does
            // nothing, as the current core says
            ctx.warn_at_attribute(
                "labelPosition",
                "doenet-w0217",
                "The `labelPosition` attribute is ignored: a `<booleanInput>` reads it only when `asToggleButton` is `false`, and here `asToggleButton` is `true`.",
                &[
                    ("attribute", "labelPosition".into()),
                    ("componentType", "booleanInput".into()),
                    ("mode", "asToggleButton".into()),
                    ("values", "`false`".into()),
                    ("value", "true".into()),
                    ("written", "true".into()),
                ],
            );
        }
        wiring.set_planned(Planned {
            value,
            valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
            focused: Wire::param(param::FOCUSED, 0.0),
        });
        if let Some(nodes) = condition {
            follows = Some(Source::own(ctx.condition(&nodes, &mut wiring)?));
        }
        if let Some(prefill) = follows {
            let entered = wiring.param(param::ENTERED, 0.0);
            let prefill = wiring.hidden(prefill);
            let held = wiring.hidden_wire(Wire::given(GivenId::Children(0), 0.0));
            wiring.replace(
                Props::PORTS.value,
                Source::vector(crate::program::VecOp::Follow, vec![entered, prefill, held]),
            );
        }
        if let Some((p, bound)) = at_times {
            bind_at_times(ctx, &mut wiring, Props::PORTS.value, p, bound);
        }
        Ok(wiring)
    }
}

pub(crate) use binding::{bind_at_times, bound_at_times};

mod binding {
    use crate::compile::api::*;

    /// What an input is bound to at times: the conditional with no else that its
    /// content `children`, or `bind`, its `bindValueTo`, names. Both are then
    /// read as not written, for what the input holds while no case is shown
    /// (INTERACTION-1.1, #5970); [`bind_at_times`] binds it.
    pub(crate) fn bound_at_times(
        ctx: &PlanCtx<'_, '_>,
        children: &mut ValueChildren,
        bind: &mut Option<RefId>,
    ) -> Option<RefId> {
        let p = match children.value {
            ChildValue::Reference(p) => p,
            ChildValue::Blank => (*bind)?,
            _ => return None,
        };
        if ctx.case_may_be_none(p) != Some(true) {
            return None;
        }
        (children.value, children.references) = (ChildValue::Blank, 0);
        *bind = None;
        Some(p)
    }

    /// `port` of an input planned as bound to nothing: `bound` while the
    /// conditional `p` names shows a case, and its own while it shows none.
    pub(crate) fn bind_at_times(
        ctx: &mut PlanCtx<'_, '_>,
        wiring: &mut ElemWiring,
        port: Port,
        p: RefId,
        bound: Wire,
    ) {
        let own = wiring.hide(port);
        let value = ctx.or_with_no_case(p, bound, Some(own), wiring);
        wiring.replace(port, value.source);
    }
}

pub(crate) use defaults::Defaults;

mod defaults {
    use crate::compile::api::*;

    /// Which display settings of an input that holds math take its own
    /// defaults, not written (#3630), as the current core's math, matrix and
    /// fraction inputs.
    #[derive(Clone, Copy)]
    pub(crate) struct Defaults {
        /// 10 significant digits: neither `displayDigits` nor
        /// `displayDecimals` written.
        digits: bool,
        /// No small number as zero: `displaySmallAsZero` not written.
        small_as_zero: bool,
    }

    impl Defaults {
        /// Every one.
        pub(crate) const ALL: Self = Defaults {
            digits: true,
            small_as_zero: true,
        };
        /// Those of the input `ctx` plans.
        pub(crate) fn of(ctx: &mut PlanCtx<'_, '_>) -> Self {
            let unwritten = |name| ctx.written_attr_nodes(name).is_none();
            Defaults {
                digits: unwritten("displayDigits") && unwritten("displayDecimals"),
                small_as_zero: unwritten("displaySmallAsZero"),
            }
        }

        /// Plans them at its `displayDigits` and `displaySmallAsZero`.
        pub(crate) fn plan(self, wiring: &mut ElemWiring, digits: Port, small: Port) {
            if self.digits {
                wiring.set_planned([(digits, Wire::constant(10.0))]);
            }
            if self.small_as_zero {
                wiring.set_planned([(small, Wire::constant(0.0))]);
            }
        }
    }
}

/// `<choice>`: one option of a `<choiceInput>`.
pub mod choice {
    use super::*;
    use crate::compile::api::*;
    use crate::components::{ComponentType, ResponseKind, Role};
    use crate::error::Result;

    component! {
        /// `<choice credit="1">text</choice>` inside a `<choiceInput>`: a
        /// rendered container whose `credit` is what choosing it earns
        /// (held from 0 to 1), `text` its children's text joined in the
        /// tick (ADR 0053), and
        /// `selected` whether its input has it chosen (ADR 0077).
        tags: ["choice"],
        flags: [container],
        // A bare reference is whether it was submitted (#3979).
        reads_as: Boolean,
        roles: [Choice],
        default_prop: submitted,
        props {
            // Shown or not, a display setting (ADR 0071): a hidden choice
            // is not drawn among its input's (CORE-REQUESTS row 15).
            hide: display,
            credit: attr(0.0) { read_by_action },
            // Its credit as given or written, before it is held from 0 to
            // 1: named, so a write saves and reloads (#3758).
            writtenCredit: by_planner { private },
            text: by_planner { text, rendered },
            // Its one child's value as math, where that is a math or a
            // number (`<choice><math>x</math></choice>`), else a blank math, as
            // the current core reads it. Planned only where the document
            // names it (ADR 0127).
            math: by_planner { derived },
            // The same, for the record a host keeps of a submission, where
            // it is a math: absent where it is none.
            recordedMath: by_planner { private, rendered },
            // Whether it is chosen: of a `selectMultiple` input, whether
            // its `selectedRank` is set; else whether its input's one
            // choice is it.
            selected: by_planner { boolean, read_by_action },
            // Whether its answer's last submission chose it (#3755): of
            // an input that selects one, whether the input's
            // `submittedChoice` is it; false outside an answer.
            submitted: by_planner { boolean },
            // Of a choice of a `selectMultiple` input, where it was chosen
            // among those chosen, from 1 (the order the student's
            // selection gave), 0 for not chosen: essential state its
            // input's `updateSelectedIndices` writes (ADR 0077, amended);
            // else 0.
            selectedRank: by_planner { written_by_action },
            // Its feedback (`feedback.choice-feedback`, #2993): its
            // `feedbackText` as written; the texts its `feedbackCodes`
            // name (`feedback.codes`), then its `feedbackText`, joined by
            // spaces while it is submitted, else empty; and how many.
            feedbackText: by_planner { text },
            feedbacks: by_planner { text },
            // The same, as an index takes one (`$x.feedbacks[2]`):
            // joined by U+001E, planned where the document reads them.
            feedbackEntries: by_planner { text, private },
            numFeedbacks: by_planner,
            // Whether it can't be chosen: written `disabled`
            // (choiceInput.choice-disabled, #3693), or submitted for less
            // than full credit in an answer with `disableWrongChoices`
            // (answer.disable-wrong-choices, #3760): essential state its
            // `disableIfWrong` sets, from that submission on. Its own, not
            // the flag every table ends with.
            disabled: by_planner { written_by_action, read_by_action, boolean },
            // Of a choice whose `disabled` is written as a reference or an
            // expression (#4874), what `disableIfWrong` sets, which
            // `disabled` is true with too; absent for any other.
            wrongDisabled: by_planner { private, written_by_action, boolean },
            // Of a choice of a `selectMultiple` input in an answer, its
            // `selectedRank` as the answer last submitted it, which the
            // answer's submit copies (`submitChoice`, #3755); else 0.
            submittedRank: by_planner { written_by_action, read_by_action },
            // Of a choice of a `selectMultiple` input whose choices come
            // and go (#4447), where `selectedRank` is the rank of the
            // choice shown at its place: its own rank there, 0 while not
            // chosen and -1 while not shown. Absent for any other.
            liveRank: by_planner { private, read_by_action },
            // Attributes read back as the current core shows them (ADR 0124).
        }
        attributes {
            credit: Value,
            // Whether its choice input starts with it chosen (#2995), read
            // by the input.
            preSelect: Bool(false),
            // Whether it is disabled: it can't be chosen
            // (choiceInput.choice-disabled, #3693), as a reference or an
            // expression says while it does (ATTRIBUTES-1.2, #4874).
            disabled: Flag(false),
            feedbackText: Text,
            feedbackCodes: Text,
        }
        actions { disableIfWrong: disable_if_wrong, submitChoice: submit_choice }
        params { SELECTED_RANK, DISABLED, SUBMITTED_RANK, CHOSEN, WRONG_DISABLED }
        planner: Plan(plan),
    }

    /// `submitChoice`, which its answer's submit calls: records where it is
    /// chosen now as where it was submitted (#3755).
    fn submit_choice(
        view: &crate::document::ActionView<'_>,
        _args: &[f64],
    ) -> Vec<crate::tick::Request> {
        let at = Props::AT;
        let live = view.value(at.liveRank);
        let rank = if live.is_nan() {
            view.value(at.selectedRank)
        } else {
            live
        };
        // One that selects one holds no rank, and writes none.
        if rank == view.value(at.submittedRank) {
            return Vec::new();
        }
        vec![view.request(at.submittedRank, rank)]
    }

    /// `disableIfWrong`, which its answer's submit calls with
    /// `disableWrongChoices`: disables it while it is chosen for less than
    /// full credit (#3760). One of an input that selects several never is, as
    /// in the current core: its `credit` says whether it belongs among those
    /// chosen, not what a submission of it earned.
    fn disable_if_wrong(
        view: &crate::document::ActionView<'_>,
        _args: &[f64],
    ) -> Vec<crate::tick::Request> {
        let at = Props::AT;
        let several = view.is_state(at.submittedRank);
        if !several && view.value(at.selected) == 1.0 && view.value(at.credit) < 1.0 {
            // Its `disabled` its own state, or what it is true with too.
            let prop = if view.is_state(at.disabled) {
                at.disabled
            } else {
                at.wrongDisabled
            };
            vec![view.request(prop, 1.0)]
        } else {
            Vec::new()
        }
    }

    /// Its credit as given; its text, its children's joined
    /// ([`PlanCtx::children_joined`]); selected while the input it is a
    /// choice of has its place among the input's choices chosen
    /// (`selectedChoice`), or, of an input that selects several, while
    /// its own rank is set; never outside one.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ComponentType::Choice);
        let text = match ctx.children_joined(&mut wiring)? {
            Some(source) => Wire::from(source),
            // Holding a block, a group or a list: as it shows in text.
            None => match ctx.rendered_text(&mut wiring)? {
                Some(source) => Wire::from(source),
                None => {
                    ctx.warn(
                        "cells-unsupported",
                        "this <choice>'s text is not known, so its choice input's value is blank when it is chosen: its content holds what only the document's build shows (an input, a repeat of several components, or a hide that is a reference)",
                    );
                    Wire::absent()
                }
            },
        };
        // A choice of an input that selects several holds its own flag.
        let input = ctx.choice_input_record();
        let input = input.as_ref();
        let multiple = input.is_some_and(super::choice_input::selects_multiple);
        let chosen = ctx.ancestor_prop(
            |ty| matches!(ty.response(), Some(ResponseKind::Index(_))),
            "selectedChoice",
        );
        let mut rank = Wire::constant(0.0);
        let mut live_rank = Wire::absent();
        let selected = match (chosen, ctx.place_among(Role::Choice)) {
            (Some(Some(_)), Some(k)) if multiple => {
                let bound = input
                    .is_some_and(super::choice_input::binds_multiple)
                    .then(|| {
                        ctx.ancestor_prop(
                            |ty| {
                                matches!(
                                    ty,
                                    ComponentType::ChoiceInput | ComponentType::MathChoiceInput
                                )
                            },
                            "boundChosen",
                        )
                    })
                    .flatten()
                    .flatten();
                let bound_to_none = bound.is_none();
                rank = match bound {
                    // Of an input bound to a text, its bit of the choices
                    // the text names (choiceInput.bind): chosen, all at
                    // rank 1, in the order shown.
                    Some(chosen) => {
                        let chosen = wiring.hidden(chosen);
                        let shifted = wiring.hidden(Source::computed_k(
                            OpSpec::Div,
                            chosen,
                            2f64.powi(k as i32 - 1),
                        ));
                        let whole = wiring.hidden(Source::computed(OpSpec::Floor, vec![shifted]));
                        Source::computed_k(OpSpec::Mod, whole, 2.0).into()
                    }
                    // A `preSelect` choice starts chosen
                    // (choiceInput.preselect, #3693), ranked by its place
                    // among those written so.
                    // The one its input's `preselectChoice` names starts
                    // chosen, until the reader chooses (INTERACTION-1.1).
                    None if input.is_some_and(super::choice_input::preselects_multiple) => {
                        let named = ctx
                            .ancestor_prop(
                                |ty| matches!(ty.response(), Some(ResponseKind::Index(_))),
                                "preselected",
                            )
                            .flatten()
                            .unwrap_or(Source::constant(0.0));
                        let named = wiring.hidden(named);
                        let place = wiring.hidden(Source::constant(k as f64));
                        let is_named =
                            wiring.hidden(Source::computed(OpSpec::Eq, vec![named, place]));
                        let chosen = wiring.param(param::CHOSEN, 0.0);
                        let held = wiring.hidden_wire(Wire::param(param::SELECTED_RANK, 0.0));
                        Source::vector(crate::program::VecOp::Follow, vec![chosen, is_named, held])
                            .into()
                    }
                    None => {
                        let start =
                            input.map_or(0.0, |r| super::choice_input::preselect_rank(r, k));
                        Wire::param(param::SELECTED_RANK, start)
                    }
                };
                let own = if bound_to_none && ctx.among_live_choices() {
                    // Its digit of the input's `liveRanks`, less 1.
                    let all = ctx
                        .ancestor_prop(
                            |ty| matches!(ty.response(), Some(ResponseKind::Index(_))),
                            "liveRanks",
                        )
                        .flatten()
                        .unwrap_or(Source::constant(0.0));
                    let all = wiring.hidden(all);
                    let base = super::choice_input::LIVE_RANK_BASE;
                    let shifted = wiring.hidden(Source::computed_k(
                        OpSpec::Div,
                        all,
                        base.powi(k as i32 - 1),
                    ));
                    let whole = wiring.hidden(Source::computed(OpSpec::Floor, vec![shifted]));
                    let digit = wiring.hidden(Source::computed_k(OpSpec::Mod, whole, base));
                    live_rank = Source::computed_k(OpSpec::Sub, digit, 1.0).into();
                    Props::PORTS.liveRank
                } else {
                    Props::PORTS.selectedRank
                };
                Wire::from(Source::op(OpSpec::Lt, vec![Arg::Const(0.0), Arg::Own(own)]))
            }
            (Some(Some(chosen)), Some(k)) => {
                let chosen = wiring.hidden(chosen);
                let place = wiring.hidden(Source::constant(k as f64));
                Wire::from(Source::computed(OpSpec::Eq, vec![chosen, place]))
            }
            _ => Wire::from(Source::constant(0.0)),
        };
        let submitted_choice = ctx.ancestor_prop(
            |ty| matches!(ty.response(), Some(ResponseKind::Index(_))),
            "submittedChoice",
        );
        // Of an input that selects several, inside an answer: chosen at
        // the answer's last submission, its `submittedRank` set (#3755).
        let in_answer = submitted_choice.as_ref().is_some_and(Option::is_some);
        let submitted = match (submitted_choice, ctx.place_among(Role::Choice)) {
            (Some(Some(sub)), Some(k)) if !multiple => {
                let sub = wiring.hidden(sub);
                let place = wiring.hidden(Source::constant(k as f64));
                Wire::from(Source::computed(OpSpec::Eq, vec![sub, place]))
            }
            _ if multiple && in_answer => Wire::from(Source::op(
                OpSpec::Lt,
                vec![Arg::Const(0.0), Arg::Own(Props::PORTS.submittedRank)],
            )),
            _ => Wire::from(Source::constant(0.0)),
        };
        // Held from 0 to 1, as the current core caps a choice's credit. One
        // written as a condition (`$animal=cat`) is 1 or 0 as it holds
        // (#3759).
        let written = match ctx.condition_attr_nodes("credit") {
            Some(nodes) => Source::own(ctx.condition(&nodes, &mut wiring)?),
            None => attrs.credit.unwrap_or(Source::given(0.0)),
        };
        let credit = wiring.held_credit(&written, Props::PORTS.writtenCredit);
        // Its feedback's codes, read when compiled: what the DoenetML fixes
        // (another reference gives none, with a warning).
        let codes = match attrs.feedbackCodes {
            None => ctx.attr_fixed_text("feedbackCodes"),
            codes => codes,
        };
        if codes.is_none() && ctx.written_attr_nodes("feedbackCodes").is_some() {
            ctx.warn_with(
                "cells-unsupported-attribute",
                "attribute 'feedbackCodes' given by a reference is not supported on <choice> in this core: feedback is read when the document is compiled, so the choice shows none",
                &crate::diagnostics::given_by_reference("feedbackCodes", "choice"),
            );
        }
        // Its text where a reference gives it: what it is now.
        let live = match ctx.written_attr_nodes("feedbackText") {
            Some(nodes) if attrs.feedbackText.is_none() => {
                Some(ctx.text_of_nodes(&mut wiring, &nodes)?)
            }
            _ => None,
        };
        let reads_entries = crate::compile::reads_name("feedbacks");
        let sep = match reads_entries {
            true => crate::program::texts::Sep::Entries,
            false => crate::program::texts::Sep::Words,
        };
        let written_text = attrs.feedbackText.as_deref();
        let shown = ctx.feedback_texts(codes.as_deref(), written_text, live, sep, &mut wiring);
        // Not written, a blank (VALUES-2.3, #4555).
        let feedback_text = match &attrs.feedbackText {
            _ if let Some(live) = live => Source::own(live),
            Some(text) => Source::Leaf(Leaf::GivenText(Some(ctx.intern(text)))),
            None => Source::constant(crate::program::MISSING),
        };
        let (feedbacks, entries, num_feedbacks) = if let Some((n, given)) = shown {
            let at = Props::PORTS;
            let pick = wiring.hidden(Source::computed_k(OpSpec::Add, at.submitted, 1.0));
            let none = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(ctx.intern("")))));
            let given = Wire::from(Source::computed(
                OpSpec::Vec(crate::program::VecOp::Choose { n: 2 }),
                vec![pick, none, given],
            ));
            // Told apart where the document reads them, and joined from
            // those.
            let (all, entries) = match reads_entries {
                true => (
                    Wire::from(Source::computed(
                        crate::program::texts::words_joined(1),
                        vec![at.feedbackEntries],
                    )),
                    given,
                ),
                false => (given, Wire::absent()),
            };
            (
                all,
                entries,
                Wire::from(Source::computed_k(OpSpec::Mul, at.submitted, n as f64)),
            )
        } else {
            (
                Wire::from(Source::Leaf(Leaf::GivenText(Some(ctx.intern(""))))),
                Wire::absent(),
                Wire::constant(0.0),
            )
        };
        let math = match ctx.reads_prop("math") {
            // Else a blank math, not a missing number: a reference to it
            // shows `＿`, as the current core's does.
            true => ctx
                .only_child_math()?
                .map_or_else(|| Source::Leaf(Leaf::given_math(None)).into(), Wire::from),
            false => Wire::absent(),
        };
        let recorded_math = ctx.only_child_math()?.map_or_else(Wire::absent, Wire::from);
        // Written as text, its own state from there; as a reference or an
        // expression, true while that is or while `disableIfWrong` set it
        // (#4874).
        let (disabled, wrong_disabled) = match attrs.disabled {
            Source::Leaf(Leaf::Given(v, _)) => (Wire::param(param::DISABLED, v), Wire::absent()),
            written => {
                let written = wiring.hidden(written);
                (
                    Wire::computed(OpSpec::Max, vec![written, Props::PORTS.wrongDisabled]),
                    Wire::param(param::WRONG_DISABLED, 0.0),
                )
            }
        };
        wiring.set_planned(Planned {
            credit: credit.into(),
            writtenCredit: written.into(),
            text,
            math,
            recordedMath: recorded_math,
            selected,
            submitted,
            selectedRank: rank,
            liveRank: live_rank,
            disabled,
            wrongDisabled: wrong_disabled,
            submittedRank: if multiple {
                Wire::param(param::SUBMITTED_RANK, 0.0)
            } else {
                Wire::constant(0.0)
            },
            feedbackText: feedback_text.into(),
            feedbacks,
            feedbackEntries: entries,
            numFeedbacks: num_feedbacks,
        });
        Ok(wiring)
    }
}

pub(crate) mod slider {
    use super::*;
    use crate::components::ComponentType;

    /// The most values a slider's `items` lists.
    const MAX_ITEMS: f64 = 1000.0;

    /// The values an input of type `ty` can take, by what its attributes
    /// are `written` as: a slider's range ([`range_items`]) where it has
    /// one and nothing else decides its value; None for any other.
    pub(crate) fn values_taken(
        ty: ComponentType,
        written: impl Fn(&str) -> Option<String>,
    ) -> Option<Vec<f64>> {
        if ty != ComponentType::Slider
            || ["bindValueTo", "items", "type"]
                .iter()
                .any(|a| written(a).is_some())
        {
            return None;
        }
        range_items(written)
    }

    /// The text an input of type `ty` starts at, where it is a slider: its
    /// `initialValue` as `written`, else its `from`, else 0.
    pub(crate) fn start_text(
        ty: ComponentType,
        written: impl Fn(&str) -> Option<String>,
    ) -> Option<String> {
        (ty == ComponentType::Slider).then(|| {
            written("initialValue")
                .or_else(|| written("from"))
                .unwrap_or_else(|| "0".into())
        })
    }

    /// The values a slider steps through, by what its `from`, `to` and
    /// `step` are `written` as; none where one written is no number (a
    /// reference, whose value can change), where there is no such range,
    /// and past [`MAX_ITEMS`].
    pub(crate) fn range_items(written: impl Fn(&str) -> Option<String>) -> Option<Vec<f64>> {
        let number = |name: &str, default: f64| match written(name) {
            None => Some(default),
            Some(t) => t.trim().parse::<f64>().ok().filter(|v| v.is_finite()),
        };
        let (from, to) = (number("from", 0.0)?, number("to", 10.0)?);
        let step = Some(number("step", 1.0)?)
            .filter(|&s| s > 0.0)
            .unwrap_or(1.0);
        let last = ((to - from) / step + 1e-10).floor();
        (0.0..MAX_ITEMS).contains(&last).then(|| {
            (0..=last as usize)
                .map(|k| k as f64 * step + from)
                .collect()
        })
    }

    /// A slider's own state, given by attribute `id`, `written`: read once,
    /// where the slider starts, and never written back (COPIES-1.7,
    /// #4232); nothing until a move where it isn't written.
    pub(super) fn starts_at(
        wiring: &mut crate::compile::api::ElemWiring,
        id: crate::compile::api::Attr,
        written: Option<crate::compile::api::Source>,
    ) -> crate::compile::api::Wire {
        use crate::compile::api::*;
        match written {
            Some(start @ (Source::Flow(_) | Source::Specialize(..))) => {
                let start = wiring.hidden(start);
                Wire::seeded(GivenId::Attr(id, 0), Arg::Own(start))
            }
            start => Wire::attr(id, start).unwrap_or_else(|| Wire::given_by(id, NO_VALUE)),
        }
    }

    component! {
        /// `<slider>` in numeric mode. Its whole value chain is computed
        /// props:
        ///
        /// ```text
        /// maxIndex = floor((to - from) / step + 1e-10)
        /// index    = min(max(round((pre - from) / step), 0), maxIndex), or 0 if NaN
        /// value    = from + index * step
        /// ```
        ///
        /// `preliminaryValue` is the slider's own essential cell unless
        /// `bindValueTo` names another component, in which case it aliases that
        /// component's value.
        tags: ["slider"],
        flags: [copyable, worked, reads_no_text],
        reads_as: Number,
        text: Number(value),
        needs: Label,
        default_prop: value,
        sequence: [items] quiet [items],
        props {
            // Shown or not, a display setting (ADR 0071).
            hide: display,
            // As written; one that is blank or not a number (a `$ref` to
            // an empty input) is read as not written (docs/tags/slider.md,
            // CORE-REQUESTS row 113).
            writtenFrom: by_planner { private },
            writtenTo: by_planner { private },
            writtenStep: by_planner { private },
            from: computed(OpSpec::NanTo, [writtenFrom, (0.0)]) { rendered },
            to: computed(OpSpec::NanTo, [writtenTo, (10.0)]) { rendered },
            // A literal step of 0 or less is an error at it, read as not
            // written (DIAGNOSTICS-2.8, #4261): 0 then, else 1.
            literalStepOk: by_planner { private },
            stepPick: computed(OpSpec::Add, [literalStepOk, (1.0)]) { private },
            stepAsRead: computed(OpSpec::Vec(crate::program::VecOp::Choose { n: 2 }), [stepPick, (1.0), writtenStep]) { private },
            step: computed(OpSpec::NanTo, [stepAsRead, (1.0)]) { rendered },
            // Without an initialValue nothing is stored, and the slider shows
            // `from` (index 0), as in the current core.
            preliminaryValue: by_planner { bind: bindValueTo },
            span: computed(OpSpec::Sub, [to, from]),
            spanSteps: computed(OpSpec::Div, [span, step]),
            spanStepsEps: computed(OpSpec::Add, [spanSteps, (1e-10)]),
            maxIndex: computed(OpSpec::Floor, [spanStepsEps]),
            // How many values it takes (slider.items).
            numItems: computed(OpSpec::Add, [maxIndex, (1.0)]),
            offset: computed(OpSpec::Sub, [preliminaryValue, from]),
            rawIndex: computed(OpSpec::Div, [offset, step]),
            roundedIndex: computed(OpSpec::Round, [rawIndex]),
            nonNegIndex: computed(OpSpec::Max, [roundedIndex, (0.0)]),
            clampedIndex: computed(OpSpec::Min, [nonNegIndex, maxIndex]),
            // A non-finite stored value is index 0, so the slider shows `from`,
            // as in the current core.
            indexOnRange: computed(OpSpec::NanTo, [clampedIndex, (0.0)]) { private },
            // A range or a step that a value read from elsewhere makes
            // impossible, `to` below `from` or a step of 0 or less, holds
            // the slider at `from`, and a move then is refused, as a
            // constant's (#4261): `possible` picks the index or 0.
            rangeOk: computed(OpSpec::Le, [from, to]) { private },
            stepOk: computed(OpSpec::Lt, [(0.0), step]) { private },
            possible: computed(OpSpec::Mul, [rangeOk, stepOk]) { private },
            possiblePick: computed(OpSpec::Add, [possible, (1.0)]) { private },
            // Its planner's: the index on the range, or, where a value read
            // from elsewhere can make the range impossible, a Choose of 0
            // and it.
            index: by_planner,
            scaled: computed(OpSpec::Mul, [index, step]),
            // A request on the value inverts onto `preliminaryValue`.
            value: computed(OpSpec::Add, [scaled, from]) { interactive, rendered },
            // How the value beside it shows (ADR 0058), as a number's
            // (slider.drawn).
            displayDigits: display,
            displayDecimals: display,
            displaySmallAsZero: display,
            padZeros: display,
            avoidScientificNotation: display,
            displayBlanks: display,
            // Attributes read back as the current core shows them (ADR 0124).
            showControls: echo("false"),
            showTicks: echo("true"),
            rotateTickLabels: echo("false"),
            showValue: echo("true"),
            // Its label as text (INHERITANCE-1.9; `plan_label`).
            label: display { text },
            labelIsName: echo("false"),
            // Its display sizes, as written (slider.drawn): the view sends
            // the width as its renderer draws it.
            width: echo("300px"),
            height: echo("100px"),
        }
        // How the renderer draws it (#3348): its ticks, its previous and
        // next buttons, and its value beside it.
        presentation { showTicks, showControls, showValue, rotateTickLabels, width, height }
        attributes {
            // `number`, the current core's default: `text` makes a
            // `TextSlider` (`with_items`).
            r#type: Choice(&["number"]),
            from: Value,
            to: Value,
            step: Value,
            initialValue: Value,
            bindValueTo: Ref,
        }
        planner: Plan(plan),
    }

    /// What a reader can make of its `from`, `to` and `step`, each an info
    /// at load (DIAGNOSTICS-2.9, #4270, #4261): at an attribute a reader
    /// can leave blank or no number, read as not written meanwhile (a step
    /// of 0 or less holds the slider at `from`), and at the slider where a
    /// reader can put `from` above `to`, which holds it at `from`.
    fn reader_infos(
        ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
        attrs: &Attrs,
        from: Option<f64>,
        to: Option<f64>,
    ) {
        use crate::diagnostics::{Meanwhile, meanwhile_args};
        let may = |ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
                   source: Option<&crate::compile::api::Source>,
                   valid: &dyn Fn(f64) -> bool| {
            source.is_some_and(|s| ctx.input_may_leave_invalid(s, valid).is_some())
        };
        for (name, source, positive) in [
            ("from", attrs.from.as_ref(), false),
            ("to", attrs.to.as_ref(), false),
            ("step", attrs.step.as_ref(), true),
        ] {
            let valid = |v: f64| v.is_finite() && (!positive || v > 0.0);
            if may(ctx, source, &valid) {
                ctx.info_at_attribute(
                    Some(name),
                    "cells-setting-default",
                    &format!(
                        "`{name}` is read from what a reader enters. While that is no value it takes, it is read as not written"
                    ),
                    &meanwhile_args(name, Meanwhile::Unwritten),
                );
            }
        }
        // `from` above `to`: either read from what a reader enters, the
        // other written as a number (or not written) that it can pass.
        let (low, high) = (from.unwrap_or(0.0), to.unwrap_or(10.0));
        let reads_from = attrs.from.is_some() && from.is_none();
        let reads_to = attrs.to.is_some() && to.is_none();
        let empties = match (reads_from, reads_to) {
            (true, true) => {
                may(ctx, attrs.from.as_ref(), &|_| false) || may(ctx, attrs.to.as_ref(), &|_| false)
            }
            (true, false) => may(ctx, attrs.from.as_ref(), &|v| v.is_nan() || v <= high),
            (false, true) => may(ctx, attrs.to.as_ref(), &|v| v.is_nan() || v >= low),
            (false, false) => false,
        };
        if empties {
            ctx.info_at_attribute(
                None,
                "cells-slider-reader-can-empty",
                "A reader can make this `<slider>`'s `from` greater than its `to`: while it is, the slider takes no other value and stays at its `from`.",
                &[],
            );
        }
    }

    /// Its literal attributes checked (#4261): a step of 0 or less is an
    /// error at it, the slider's step then 1 (DIAGNOSTICS-2.8); a `from`
    /// above `to` is an error boxing it (DIAGNOSTICS-1.2). Values read from
    /// elsewhere are its props' to decide.
    fn plan(
        ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
    ) -> crate::error::Result<crate::compile::api::ElemWiring> {
        use crate::compile::api::*;
        let literal = |ctx: &PlanCtx<'_, '_>, name: &str| {
            ctx.written_attr_text(name)
                .and_then(|t| t.trim().parse::<f64>().ok())
                .filter(|v| v.is_finite())
        };
        if (ctx.content_written()?.iter()).any(|w| matches!(w, Written::Text)) {
            super::item_slider::warn_text(ctx);
        }
        let step = ctx.written_attr_text("step").map(|t| t.trim().to_string());
        let step_ok = !literal(ctx, "step").is_some_and(|v| v <= 0.0);
        if !step_ok {
            ctx.error_not_boxing(&crate::error::Error::BadNumber {
                attr: "step".into(),
                text: step.unwrap_or_default(),
            });
        }
        if let (Some(from), Some(to)) = (literal(ctx, "from"), literal(ctx, "to"))
            && from > to
        {
            return Err(crate::error::Error::SliderEmptyRange {
                from: crate::program::texts::js_number_text(from),
                to: crate::program::texts::js_number_text(to),
            });
        }
        let attrs = Attrs::of(ctx.record());
        reader_infos(ctx, &attrs, literal(ctx, "from"), literal(ctx, "to"));
        let given = |a: Attr, s: Option<Source>, default: f64| {
            Wire::attr(a, s).unwrap_or_else(|| Wire::given_by(a, default))
        };
        // Bound, it follows what `bindValueTo` names; else what is stored,
        // nothing until a move without an initialValue.
        // A range and a step written as numbers, or not written, that are
        // possible: always so, its index the index on the range, no
        // Choose (no cell more, the live census). Read from elsewhere, or
        // an extend's, a value can make them impossible.
        let read =
            |ctx: &PlanCtx<'_, '_>, name: &str, default: f64| match ctx.written_attr_text(name) {
                None if ctx.written_attr_nodes(name).is_none() => Some(default),
                None => None,
                Some(_) => literal(ctx, name),
            };
        let extends = ["extend", "copy"]
            .iter()
            .any(|a| ctx.written_attr_nodes(a).is_some());
        let always = !extends
            && match (
                read(ctx, "from", 0.0),
                read(ctx, "to", 10.0),
                read(ctx, "step", 1.0),
            ) {
                (Some(from), Some(to), Some(step)) => from <= to && (step > 0.0 || !step_ok),
                _ => false,
            };
        // The values it steps through (slider.items), of a range written
        // as numbers: constants, dropped where nothing reads them.
        let items = if extends {
            None
        } else {
            range_items(|name| match ctx.written_attr_text(name) {
                None if ctx.written_attr_nodes(name).is_some() => Some(String::new()),
                text => text,
            })
        }
        .unwrap_or_default();
        let mut wiring = ElemWiring::with_list(ctx.component_type(), items.len());
        wiring.set_sequence("items", items.into_iter().map(Wire::constant).collect());
        let index = if always {
            Wire::own(Props::PORTS.indexOnRange)
        } else {
            let zero = wiring.hidden(Source::constant(0.0));
            Source::computed(
                OpSpec::Vec(crate::program::VecOp::Choose { n: 2 }),
                vec![Props::PORTS.possiblePick, zero, Props::PORTS.indexOnRange],
            )
            .into()
        };
        // An entry of a list of maths is read as the number it is (#4230).
        // Bound to an expression (`bindValueTo="$n+1"`), that math, which
        // takes a write as a `<math>` does (ATTRIBUTES-1.3,
        // INTERACTION-1.3); the record leaves it to this planner.
        let expression = match attrs.bindValueTo {
            Some(_) => None,
            None => ctx
                .written_attr_nodes("bindValueTo")
                .and_then(|nodes| ctx.nodes_math(&nodes)),
        };
        let preliminary = match (attrs.bindValueTo, expression) {
            (Some(p), _) => super::item_slider::bound(ctx, &mut wiring, p).into(),
            (None, Some(id)) => Source::math(id).into(),
            (None, None) => {
                // One that reads the slider itself is a cycle, and the
                // slider starts as with none (NAMES-1.7, #5175).
                let initial = attrs.initialValue.filter(|s| !ctx.reads_itself(s, true));
                starts_at(&mut wiring, attr::initialValue, initial)
            }
        };
        wiring.set_planned(Planned {
            writtenFrom: given(attr::from, attrs.from, 0.0),
            writtenTo: given(attr::to, attrs.to, 10.0),
            writtenStep: given(attr::step, attrs.step, 1.0),
            preliminaryValue: preliminary,
            literalStepOk: Wire::constant(if step_ok { 1.0 } else { 0.0 }),
            index,
        });
        Ok(wiring)
    }
}
