//! `<textInput>`: its definition and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};

component! {
    /// `<textInput>`: `value` is an essential cell holding a string id (the
    /// `prefill`'s, or ""'s), unless `bindValueTo` or a `$ref` child binds it
    /// to another text cell. Typing interns the text and requests the id.
    /// `immediateValue` is the same cell.
    tags: ["textInput"],
    flags: [copyable],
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
        // Whether a student changed it: the bridge writes 1 with a
        // student's write (ADR 0094).
        valueChanged: by_planner { interactive },
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        expanded: echo("false"),
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
    }
    alternate_names {
        immediateValueChanged: valueChanged,
    }
    attributes {
        prefill: Text,
        bindValueTo: Ref,
    }
    params { VALUE_CHANGED }
    children: Value,
    planner: Plan(plan),
}

/// The position of `value`: the string id of the entered text.
pub const VALUE: usize = Props::AT.value;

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
        (ChildValue::Reference(p), _) | (ChildValue::Blank, Some(p)) => Source::reference(p).into(),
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
    let mut wiring = ElemWiring::of(ComponentType::TextInput);
    wiring.set_planned(Planned {
        value,
        valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "text_input.spec.rs"]
mod spec;
