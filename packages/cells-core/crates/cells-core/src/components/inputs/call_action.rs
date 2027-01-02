//! `<callAction>`: a button that calls another component's action.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::components::structure::added_children::{Props as AddedProps, log_char};
use crate::dast::list_actions;
use crate::document::ActionView;
use crate::error::{Error, Result};
use crate::tick::Request;

component! {
    /// `<callAction target="$ans" actionName="submitAnswer">`: a button
    /// whose press calls the action `actionName` of the component `target`
    /// names (ADR 0040). Its `<label>` is the button's text; hidden when
    /// something else presses it (ADR 0042). An action
    /// that would change which components exist or draw again
    /// (`addChildren`, `deleteChildren`, `resample`) is not one the core
    /// has (ADR 0037).
    tags: ["callAction"],
    flags: [copyable, worked],
    triggers { when: triggerWhen }
    props {
        // Read by the core when a tick settles (ADR 0042).
        triggerWhen: by_planner { read_by_action },
        hide: by_planner { rendered },
        // The number it passes its target's action (a paginator's page).
        number: by_planner { read_by_action },
        // An adder's count of the children it added to its target, its
        // target's `_addedChildren`'s (ADR 0138): what its `addChildren`
        // writes.
        added: by_planner { private, written_by_action },
        // Its digit, which the log of the additions names it by (#5416).
        addedDigit: by_planner { private, read_by_action },
        // Attributes read back as the current core shows them (ADR 0124).
        actionName: echo(""),
        labelIsName: echo("false"),
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        // Where it sits in a graph, as a text's (#4110).
        ..anchor
    }
    combined_props {
        anchor: [anchorX, anchorY],
    }
    attributes {
        target: Component,
        number: Scalar,
        // Numbers passed to its target's action, as the current core's;
        // no action of a target reads them there either (#2866).
        numbers: Scalars,
        actionName: Text,
        triggerWhen: Content,
        triggerWith: After(Act),
        triggerWhenObjectsClicked: After(Click),
        triggerWhenObjectsFocused: After(Focus),
        hide: Flag(false),
    }
    actions { trigger: call, callAction: call }
    children: None,
    planner: Plan(plan),
}

/// The diagnostic code of an `actionName` its target's tag has but this
/// core does not run: the registry's component-action-unavailable.
const NO_SUCH_ACTION: &str = "doenet-w0102";
/// The diagnostic code of an action that would change which components
/// exist, or draw a sample again.
const UNSUPPORTED_ACTION: &str = "cells-action-unsupported";
/// The current core's actions that add, delete or redraw components: the
/// cells core keeps the components and their draws fixed (ADR 0037).
const CHANGES_COMPONENTS: &[&str] = &["addChildren", "deleteChildren"];

/// Refuses an `actionName` its target's type does not list, when the
/// DoenetML decides the target's type (ACTIONS-1.5).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    // A target whose type a value decides (one of several components of
    // its name, as the cases of a conditional write them), some of which
    // have the action and some not: an info at load at `actionName`, as a
    // click does nothing while the one without it is there (#5179,
    // ACTIONS-1.5).
    if let (Some(target), Some(name)) = (attrs.target, &attrs.actionName)
        && ctx.reference_type(target)?.is_none()
        && ctx.entry_component_type(target).is_none()
    {
        let name = name.trim();
        let has = |ty: ComponentType| {
            (ty.def().actions.iter()).any(|a| a.name.eq_ignore_ascii_case(name))
        };
        let types: Vec<ComponentType> = (ctx.ref_named_tags(target).iter())
            .filter_map(|tag| ComponentType::from_tag(tag))
            .collect();
        if types.len() > 1 && types.iter().any(|&t| has(t)) && types.iter().any(|&t| !has(t)) {
            let reference = ctx.ref_shown(target);
            ctx.info_at_attribute(
                Some("actionName"),
                NO_SUCH_ACTION,
                &format!(
                    "`{reference}` may be a component with no action {name}, as a value that can change decides which it is: a click then does nothing"
                ),
                &[("action", name.to_string()), ("reference", reference.clone())],
            );
        }
    }
    if let Some(target) = attrs.target {
        ctx.called_by_an_action(target);
        // One that adds nothing (ADR 0138): a gap, whatever its target is
        // now.
        if let Some(name) = attrs.actionName.as_deref().map(str::trim)
            && name.eq_ignore_ascii_case("addChildren")
            && ctx.added_count_ref().is_none()
            // A reference that names nothing has its own error.
            && (ctx.reference_type(target)?.is_some() || !ctx.ref_named_tags(target).is_empty())
        {
            let _ = ctx.warn_with(
                UNSUPPORTED_ACTION,
                &format!(
                    "<callAction actionName=\"{name}\">: adding or removing components is not supported here, so the button does nothing"
                ),
                &[("action", name.to_string())],
            );
        }
    }
    if let (Some(target), Some(name)) = (attrs.target, &attrs.actionName)
        // An entry of a list of maths is the `<math>` there (LISTS-2.6,
        // #4695).
        && let Some(ty) =
            ctx.reference_type(target)?.or(ctx.entry_component_type(target).map(|(row, _)| row))
    {
        let name = name.trim();
        // An action its target refuses as the DoenetML writes it can never
        // act (ACTIONS-1.5).
        if let Some(action) = (ty.def().actions.iter()).find(|a| a.name.eq_ignore_ascii_case(name))
            && let Some(prop) = action.only_if
            && let allows = ty.prop_defs()[prop].name
            && ctx.target_writes_false(target, allows)
        {
            let target = ctx.ref_shown(target);
            return Err(Error::ActionCannotAct {
                tag: "callAction",
                why: format!("`{target}` has {allows}=\"false\""),
                reason: "refused",
                args: vec![("target", target), ("attribute", allows.to_string())],
            });
        }
        // One a value that can change decides (`allowReflection="$b"`): an
        // info at load, as a click does nothing while it is false (#5179,
        // DIAGNOSTICS-2.9).
        if let Some(action) = (ty.def().actions.iter()).find(|a| a.name.eq_ignore_ascii_case(name))
            && let Some(prop) = action.only_if
            && let allows = ty.prop_defs()[prop].name
            && ctx.ref_written_tag(target).is_some()
            && ctx.ref_attr_written(target, allows).is_none()
        {
            let shown = ctx.ref_shown(target);
            ctx.info_at_attribute(
                None,
                "doenet-w0223",
                &format!(
                    "this <callAction> may change nothing: a value that can change decides the {allows} of `{shown}`, and while it is false a click does nothing"
                ),
                &[("target", shown.clone()), ("attribute", allows.to_string())],
            );
        }
        if CHANGES_COMPONENTS
            .iter()
            .any(|a| a.eq_ignore_ascii_case(name))
        {
            // Planned below.
        } else if !ty
            .def()
            .actions
            .iter()
            .any(|a| a.name.eq_ignore_ascii_case(name))
            && crate::components::current_actions::has(ty.tag(), name)
        {
            // An action the tag has that this core does not run: a gap of
            // this core, the current core's warning, and the button does
            // nothing. Named as the author wrote the target. A button gives
            // `movePoint` no place to move to, so it moves nothing in the
            // current core either, with no diagnostic (#4572).
            if !name.eq_ignore_ascii_case("movePoint") {
                let reference = ctx.ref_shown(target);
                let _ = ctx.warn_with(
                    NO_SUCH_ACTION,
                    &format!("Cannot call {name} on component `{reference}`"),
                    &[("action", name.to_string()), ("reference", reference)],
                );
            }
        } else if !ty
            .def()
            .actions
            .iter()
            .any(|a| a.name.eq_ignore_ascii_case(name))
        {
            // An action that can never act: an error at `actionName`, an
            // error box in place of the button, and nothing chained to it
            // runs (ACTIONS-1.5). Named as the author wrote the target.
            // A list's own action, not written as the `<updateValue>` it
            // stands for (`Dast::write_list_actions`): with nothing to add,
            // or one this core does not do.
            if ctx.ref_prop_is_none(target)
                && ctx
                    .ref_written_tag(target)
                    .is_some_and(list_actions::is_list)
                && let Some(takes_a_value) = list_actions::action_of_a_list(name)
            {
                return Err(if takes_a_value {
                    Error::ActionCannotAct {
                        tag: "callAction",
                        why: format!("`{name}` adds what its value gives, and it has none"),
                        reason: "noValue",
                        args: vec![("action", name.to_string())],
                    }
                } else if ctx.written_attr_nodes("value").is_some() {
                    Error::ActionCannotAct {
                        tag: "callAction",
                        why: format!("`{name}` takes no value"),
                        reason: "takesNoValue",
                        args: vec![("action", name.to_string())],
                    }
                } else {
                    Error::Unsupported(format!(
                        "the action `{name}` of this list (a list of texts or booleans)"
                    ))
                });
            }
            // An entry as its index writes it, of its list's item type
            // (`$il[2]`, an `<interval>`).
            let (reference, tag) = match ctx.entry_component_type(target) {
                Some((row, list)) => (
                    ctx.ref_written(target),
                    list.list_item_type().unwrap_or(row).tag(),
                ),
                None => (ctx.ref_shown(target), ty.tag()),
            };
            return Err(Error::NoSuchAction {
                action: name.to_string(),
                reference,
                tag: tag.to_string(),
            }
            .at_attr("actionName"));
        }
    }
    let mut wiring = ElemWiring::of(ComponentType::CallAction);
    let pressed_otherwise = super::in_trigger_set(ctx)
        || attrs.triggerWhen.is_some()
        || attrs.triggerWith
        || attrs.triggerWhenObjectsClicked
        || attrs.triggerWhenObjectsFocused;
    let when = super::trigger_when(ctx, attrs.triggerWhen, &mut wiring)?;
    wiring.set_planned(Planned {
        triggerWhen: when,
        hide: if pressed_otherwise {
            Wire::constant(1.0)
        } else {
            Wire::scalar(attrs.hide, GivenId::Attr(attr::hide, 0))
        },
        number: Wire::attr(attr::number, attrs.number).unwrap_or(Wire::absent()),
        added: ctx
            .added_count_ref()
            .and_then(|(p, _)| p)
            .map_or_else(Wire::absent, |p| Wire::from(Source::reference(p))),
        addedDigit: ctx
            .added_count_ref()
            .map_or_else(Wire::absent, |(_, d)| Wire::constant(f64::from(d))),
    });
    Ok(wiring)
}

/// `trigger` (and the current core's `callAction`): the requests of the
/// target's action `actionName`, passed its `number` when it has one;
/// none without a target, or one whose type lists no such action.
fn call(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let number = view.value(Props::AT.number);
    let args: &[f64] = if number.is_nan() { &[] } else { &[number] };
    let name = view.attr_through_of(view.comp(), "actionName");
    let name = name.as_deref().map(str::trim).unwrap_or_default();
    // One more of its children after its target's, its own character put at
    // the end of the log (ADR 0138, #5416).
    if name.eq_ignore_ascii_case("addChildren") {
        let digit = view.value(Props::AT.addedDigit);
        if digit.is_nan() {
            return Vec::new();
        }
        // Of a target in an iteration or a case, as it is now.
        let in_target = || {
            view.children_of(view.target()?)
                .find(|&k| view.type_of(k) == ComponentType::AddedChildren)
        };
        let Some(k) =
            (view.owner_of(Props::AT.added, ComponentType::AddedChildren, 0)).or_else(in_target)
        else {
            return Vec::new();
        };
        let n = finite_or_zero(view.value_of(k, 0));
        if view.value_of(k, AddedProps::AT.logged) == 1.0 {
            let mut log = view.text_of_value(view.value_of(k, AddedProps::AT.addedLog));
            log.push(log_char(digit as u32));
            view.request_text_of(k, AddedProps::AT.addedLog, log);
        }
        return vec![view.request_of(k, 0, n + 1.0)];
    }
    // The last `number` (1 by default) of the children added to its
    // target, the last added first, never one written there (ADR 0138).
    if name.eq_ignore_ascii_case("deleteChildren") {
        let Some(target) = view.target() else {
            return Vec::new();
        };
        let mut left = if number.is_nan() {
            1.0
        } else {
            number.floor().max(0.0)
        };
        // What an extend shows of its source's additions shares the
        // source's cells: those are the source's to delete, never the
        // extend's (#5335).
        let mut sources = Vec::new();
        let mut at = view.referent_of(target);
        while let Some(src) = at {
            if sources.contains(&src) {
                break;
            }
            sources.push(src);
            at = view.referent_of(src);
        }
        let inherited: Vec<crate::CellIdx> = sources
            .iter()
            .flat_map(|&src| view.children_of(src).collect::<Vec<_>>())
            .filter(|&k| view.type_of(k) == ComponentType::AddedChildren)
            .map(|k| view.cell_of(k, 0))
            .collect();
        let added: Vec<crate::CompIdx> = view
            .children_of(target)
            .filter(|&k| view.type_of(k) == ComponentType::AddedChildren)
            .filter(|&k| !inherited.contains(&view.cell_of(k, 0)))
            .collect();
        let mut out = Vec::new();
        for k in added.into_iter().rev() {
            if left <= 0.0 {
                break;
            }
            let n = finite_or_zero(view.value_of(k, 0));
            let take = n.min(left);
            if take > 0.0 {
                out.push(view.request_of(k, 0, n - take));
                // The log keeps the additions left.
                if view.value_of(k, AddedProps::AT.logged) == 1.0 {
                    let log = view.text_of_value(view.value_of(k, AddedProps::AT.addedLog));
                    let kept = log.chars().take((n - take) as usize).collect();
                    view.request_text_of(k, AddedProps::AT.addedLog, kept);
                }
                left -= take;
            }
        }
        return out;
    }
    match (
        view.target(),
        view.attr_through_of(view.comp(), "actionName"),
    ) {
        (Some(target), Some(name)) => view.act_with(target, name.trim(), args),
        _ => Vec::new(),
    }
}

/// `v`, or 0 for a value that is not a finite number.
fn finite_or_zero(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

#[cfg(all(test, feature = "testing"))]
#[path = "call_action.spec.rs"]
mod spec;
