//! Number input, boolean input, choice input (and its choices), math
//! input, text input and slider: types whose value a user sets. Each value is an essential cell unless bound to another.

use super::define::*;

pub(crate) mod call_action;
pub mod choice_input;
pub(crate) mod fraction_input;
pub mod math_input;
pub(crate) mod matrix_input;
pub mod text_input;
pub(crate) mod trigger_set;
pub mod update_value;

/// What presses a button besides a student (ADR 0042): its `triggerWhen`,
/// read as a `<boolean>`'s content is (a literal, one reference, or a
/// condition), in a port of `wiring`; 0 when not given.
pub(crate) fn trigger_when(
    ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
    when: Option<crate::compile::api::ValueChildren>,
    wiring: &mut crate::compile::api::ElemWiring,
) -> crate::error::Result<crate::compile::api::Wire> {
    use crate::compile::api::{ChildValue, Source, Wire};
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
        (None, ChildValue::Reference(p)) => Source::reference(p).into(),
        (None, _) => Wire::own(ctx.condition(&when.nodes, wiring)?),
    })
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
        flags: [copyable],
        reads_as: Number,
        text: Number(value),
        needs: Label,
        extend_value: Scalar(value),
        default_prop: value,
        props {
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
        /// essential unless `bindValueTo` names another (a `<boolean>`'s),
        /// and checked at first when `prefill` is true.
        tags: ["booleanInput"],
        flags: [copyable],
        reads_as: Boolean,
        roles: [ImplicitBooleanInput],
        response: Boolean(value),
        // In text, its value (`true` or `false`), not its label.
        text: Boolean(value),
        needs: Label,
        extend_value: Scalar(value),
        default_prop: value,
        props {
            value: attr(0.0) { attribute: prefill, bind: bindValueTo, interactive, rendered },
        }
        planner: Props,
    }

    /// The position of `value`: 1 when checked, else 0.
    pub const VALUE: usize = Props::AT.value;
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
        roles: [Choice],
        props {
            credit: attr(0.0),
            text: by_planner { text },
            selected: by_planner { boolean },
        }
        attributes {
            credit: Value,
        }
        planner: Plan(plan),
    }

    /// The position of `credit`: what choosing it earns.
    pub const CREDIT: usize = Props::AT.credit;
    /// The position of `text`: its children's text.
    pub const TEXT: usize = Props::AT.text;

    /// Its credit as given; its text, its children's joined
    /// ([`PlanCtx::children_joined`]); selected while the input it is a
    /// choice of has its place among the input's choices chosen
    /// (`selectedChoice`), never outside one.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ComponentType::Choice);
        let text = match ctx.children_joined(&mut wiring)? {
            Some(source) => Wire::from(source),
            None => Wire::absent(),
        };
        let chosen = ctx.ancestor_prop(
            |ty| matches!(ty.response(), Some(ResponseKind::Index(_))),
            "selectedChoice",
        );
        let selected = match (chosen, ctx.place_among(Role::Choice)) {
            (Some(Some(chosen)), Some(k)) => {
                let chosen = wiring.hidden(chosen);
                let place = wiring.hidden(Source::constant(k as f64));
                Wire::from(Source::computed(OpSpec::Eq, vec![chosen, place]))
            }
            _ => Wire::from(Source::constant(0.0)),
        };
        // Held from 0 to 1, as the current core caps a choice's credit.
        let given = wiring.hidden(attrs.credit.unwrap_or(Source::given(0.0)));
        let lo = wiring.hidden(Source::constant(0.0));
        let hi = wiring.hidden(Source::constant(1.0));
        let credit = Source::computed(
            OpSpec::Vec(crate::program::VecOp::Clamp),
            vec![given, lo, hi],
        );
        wiring.set_planned(Planned {
            credit: credit.into(),
            text,
            selected,
        });
        Ok(wiring)
    }
}

pub(crate) mod slider {
    use super::*;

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
        flags: [copyable],
        reads_as: Number,
        text: Number(value),
        needs: Label,
        default_prop: value,
        props {
            from: attr(0.0) { rendered },
            to: attr(10.0) { rendered },
            step: attr(1.0) { rendered },
            // Without an initialValue nothing is stored, and the slider shows
            // `from` (index 0), as in the current core.
            preliminaryValue: attr(NO_VALUE) { attribute: initialValue, bind: bindValueTo },
            span: computed(OpSpec::Sub, [to, from]),
            spanSteps: computed(OpSpec::Div, [span, step]),
            spanStepsEps: computed(OpSpec::Add, [spanSteps, (1e-10)]),
            maxIndex: computed(OpSpec::Floor, [spanStepsEps]),
            offset: computed(OpSpec::Sub, [preliminaryValue, from]),
            rawIndex: computed(OpSpec::Div, [offset, step]),
            roundedIndex: computed(OpSpec::Round, [rawIndex]),
            nonNegIndex: computed(OpSpec::Max, [roundedIndex, (0.0)]),
            clampedIndex: computed(OpSpec::Min, [nonNegIndex, maxIndex]),
            // A non-finite stored value is index 0, so the slider shows `from`,
            // as in the current core.
            index: computed(OpSpec::NanTo, [clampedIndex, (0.0)]),
            scaled: computed(OpSpec::Mul, [index, step]),
            // A request on the value inverts onto `preliminaryValue`.
            value: computed(OpSpec::Add, [scaled, from]) { interactive, rendered },
        }
        planner: Props,
    }
}
