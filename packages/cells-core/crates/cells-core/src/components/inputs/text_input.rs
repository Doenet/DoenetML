//! `<textInput>`: its definition and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::ActionView;
use crate::error::{Error, Result};
use crate::program::VecOp;
use crate::program::text_ops::SplitBy;
use crate::tick::Request;

component! {
    /// `<textInput>`: `value` is an essential cell holding a string id (the
    /// `prefill`'s, or ""'s), unless `bindValueTo` or a `$ref` child binds it
    /// to another text cell. `immediateValue` is the edit being typed
    /// (`updateImmediateValue`, a typed text, ADR 0121) while `value` is
    /// still the value it was typed over, else `value`; `updateValue`
    /// enters it (Enter, or leaving the input), as the code editor's is
    /// (ADR 0118). An edit not entered is entered at a reload and at a
    /// rebuild (SAVING-2.4, `Document::enter_edits`).
    tags: ["textInput"],
    flags: [copyable, worked],
    reads_as: Text,
    roles: [ImplicitTextInput],
    response: Text(value),
    text: Text(value),
    needs: Label,
    extend_value: Scalar(value),
    default_prop: value,
    props {
        // Shown or not, a display setting (ADR 0071).
        hide: display,
        value: children { attribute: prefill, bind: bindValueTo, text, interactive, rendered },
        immediateValue: by_planner { text, rendered },
        // The edit being typed and the value it was typed over (a string
        // id), which `updateImmediateValue` writes.
        immediateEdit: by_planner { private, text, written_by_action },
        immediateBase: by_planner { private, written_by_action },
        // Whether a student entered a value, and whether they typed
        // (ADR 0094).
        valueChanged: by_planner { interactive, boolean },
        immediateValueChanged: by_planner { interactive, boolean },
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
        // How many characters a reader sees, words and list items its
        // value has, as a text's (#2988).
        numCharacters: by_planner,
        numWords: by_planner,
        numListItems: by_planner,
    }
    attributes {
        prefill: Text,
        bindValueTo: Ref,
    }
    actions {
        updateImmediateValue: update_immediate_value [Edit],
        updateValue: update_value,
    }
    params { VALUE_CHANGED, IMMEDIATE_VALUE_CHANGED, IMMEDIATE_EDIT, IMMEDIATE_BASE }
    children: Value,
    planner: Plan(plan),
}

/// `value` aliases what a lone `$ref` child names, else what
/// `bindValueTo` names (a child wins); otherwise it is an
/// essential cell holding the id of its `prefill` text (or of "").
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let element = attrs.children.element.is_some();
    let value: Wire = match (attrs.children.value, attrs.bindValueTo) {
        _ if element => {
            return Err(Error::Unsupported(
                "<textInput> with content other than one reference".into(),
            ));
        }
        (ChildValue::Reference(p), _) | (ChildValue::Blank, Some(p)) => {
            Source::reference(bound(ctx, p)?).into()
        }
        (ChildValue::Blank, None) => {
            let id = ctx.intern(&attrs.prefill.unwrap_or_default());
            Wire::given_text(GivenId::Children(0), id)
        }
        _ => {
            return Err(Error::Unsupported(
                "<textInput> with content other than one reference".into(),
            ));
        }
    };
    let empty = ctx.intern("");
    Ok(wiring_of(value, empty))
}

/// What reference `p` binds the input to: the component it names, or,
/// for one with no value of its own, what it stands in as (a group of
/// one's component, a conditional's chosen one; ADR 0076 §5). A group that
/// stands in as no component is refused with `cells-no-default-prop`: the
/// input would alias a value its type doesn't have. Any other is bound as
/// it is, which linking refuses as a value that doesn't fit.
fn bound(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<RefId> {
    let Some(ty) = ctx.reference_type(p).ok().flatten() else {
        return Ok(p);
    };
    if ty.default_prop().is_some() {
        return Ok(p);
    }
    match ctx.stand_in(p) {
        Some(q) => Ok(q),
        None if ty.plays(crate::components::Role::Group) => {
            Err(Error::NoDefaultProp(ctx.ref_shown(p)))
        }
        None => Ok(p),
    }
}

/// A text input's wiring from its `value`: the edit, the value it was
/// typed over, and `immediateValue` choosing between them. `empty` is the
/// string id of "", the edit before any is typed. The implicit input of a
/// text answer is planned with it too (ADR 0067).
pub(crate) fn wiring_of(value: Wire, empty: crate::dast::StrId) -> ElemWiring {
    let mut wiring = ElemWiring::of(ComponentType::TextInput);
    let at = Props::PORTS;
    // 2 (the edit) while it was typed over the current value, else 1.
    let current = wiring.hidden(Source::computed(
        OpSpec::Eq,
        vec![at.immediateBase, at.value],
    ));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, current, 1.0));
    let count = |by: SplitBy| {
        Wire::computed(
            OpSpec::Sym(crate::program::SymKind::SplitCount { by }),
            vec![at.value],
        )
    };
    wiring.set_planned(Planned {
        value,
        immediateValue: Source::vector(
            VecOp::Choose { n: 2 },
            vec![pick, at.value, at.immediateEdit],
        )
        .into(),
        immediateEdit: Wire::given_text(GivenId::Param(param::IMMEDIATE_EDIT), empty),
        // No string id: no edit yet.
        immediateBase: Wire::param(param::IMMEDIATE_BASE, -1.0),
        valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
        immediateValueChanged: Wire::param(param::IMMEDIATE_VALUE_CHANGED, 0.0),
        numCharacters: count(SplitBy::Character),
        numWords: count(SplitBy::TextWord),
        numListItems: count(SplitBy::ListItem),
    });
    wiring
}

/// `updateImmediateValue(text)`: the edit, a typed text
/// (`Document::typed_text`), typed over the current value.
fn update_immediate_value(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    let Some(&text) = args.first() else {
        return Vec::new();
    };
    vec![
        view.request(at.immediateEdit, text),
        view.request(at.immediateBase, view.value(at.value)),
        view.request(at.immediateValueChanged, 1.0),
    ]
}

/// `updateValue`: the edit entered, `value` set to it, when it was typed
/// over the current value and differs from it, by content (a typed text
/// has an id of its own, ADR 0121). Read from the edit and its base,
/// which are state: `immediateValue` may not be computed (a pruned load).
fn update_value(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    let edit = view.value(at.immediateEdit);
    if view.value(at.immediateBase).to_bits() != view.value(at.value).to_bits()
        || view.text(at.immediateEdit) == view.text(at.value)
    {
        return Vec::new();
    }
    // The edit is done with: its base is -1, which no value is (as at
    // load), so `immediateValue` is `value` again: the edit where the
    // request lands, what was there where it is refused (a value that
    // does not run backward snaps back, as on the current core).
    vec![
        view.request(at.value, edit),
        view.request(at.immediateBase, -1.0),
        view.request(at.valueChanged, 1.0),
        view.request(at.immediateValueChanged, 1.0),
    ]
}

#[cfg(all(test, feature = "testing"))]
#[path = "text_input.spec.rs"]
mod spec;
