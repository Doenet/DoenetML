//! `<codeEditor>`: an editor of DoenetML (or any) text, with an edit in
//! progress its `immediateValue` until it is committed (ADR 0118).

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::{ActionView, NO_EDIT};
use crate::error::Result;
use crate::program::VecOp;
use crate::tick::Request;

component! {
    /// `<codeEditor prefill="..."/>`, or with its content the text it
    /// starts with: `value` is an essential text cell holding `prefill`,
    /// else the DoenetML its children were written as, invalid markup
    /// included, the indentation they share removed (`CodeEditor.js`'s `prefillFromChildren`; its
    /// children are not components), unless `bindValueTo` binds it to
    /// another text. `immediateValue` is the edit in progress: what
    /// `updateImmediateValue` last wrote while `value` is still the value
    /// it was written over, else `value` (a change of `value`, its own
    /// or its bound one's, drops an edit made before it, as the current
    /// core's `immediateValue` follows `value`). `updateValue` commits the
    /// edit. `valueChanged` and `immediateValueChanged` say whether each
    /// action ran (ADR 0094). The editor's layout and its viewer's
    /// (`width`, `height`, `viewerRatio`, `showResults`, `showFormatter`,
    /// `readOnly`, `renderedName`, `staticName`) are presentation a
    /// renderer reads; the core runs no DoenetML it holds.
    tags: ["codeEditor"],
    flags: [copyable, source_content, worked, reads_no_text, read_only_attr],
    reads_as: Text,
    text: Text(value),
    extend_value: Scalar(value),
    default_prop: value,
    props {
        value: by_planner { text, interactive, rendered },
        immediateValue: by_planner { text, rendered },
        // The edit in progress and the value it was written over (a
        // string id), which `updateImmediateValue` writes.
        immediateEdit: by_planner { private, text, written_by_action },
        immediateBase: by_planner { private, written_by_action },
        valueChanged: by_planner { interactive, boolean },
        immediateValueChanged: by_planner { interactive, boolean },
        // Where the results panel sits, and which tab opens first, as the
        // current core reads them (lower-cased, the first when invalid).
        resultsLocation: choice(&["bottom", "start", "end"]) { rendered },
        initialOpenTab: choice(&[
            "first", "none", "errors", "warnings", "info", "accessibility", "responses", "help",
        ]) { rendered },
        // Attributes read back as the current core shows them (ADR 0124).
        showResults: echo("false"),
        showFormatter: echo("false"),
        readOnly: echo("false"),
        // Its sizes, as written (the current core's defaults, a width of
        // 100% and a height of 400px), as a slider's. Presentation its
        // renderer reads, no property (codeEditor.properties, #5238).
        width: echo("100%") { unnamed },
        height: echo("400px") { unnamed },
        // The text it starts with, as written (`prefill`, empty without).
        prefill: by_planner { text },
    }
    // The current core's name for its value (`$ce.text`).
    alternate_names {
        text: value,
    }
    presentation {
        width, height, viewerRatio, showResults, showFormatter, readOnly, renderedName, staticName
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
    children: None,
    planner: Plan(plan),
}

/// `value` aliases what `bindValueTo` names, else an essential cell of
/// its `prefill` or its children's DoenetML; `immediateValue` chooses the
/// edit while `immediateBase` is `value`.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let at = Props::PORTS;
    let prefill_id = ctx.intern(attrs.prefill.as_deref().unwrap_or(""));
    let prefill: Wire = Source::Leaf(Leaf::GivenText(Some(prefill_id))).into();
    let value: Wire = match attrs.bindValueTo.filter(|&p| !ctx.names_error(p)) {
        Some(p) => Source::reference(p).into(),
        None => {
            let text = attrs.prefill.unwrap_or_else(|| ctx.children_source());
            Wire::given_text(GivenId::Children(0), ctx.intern(&text))
        }
    };
    let mut wiring = ElemWiring::of(ComponentType::CodeEditor);
    let empty = ctx.intern("");
    // 2 (the edit) while it was written over the current value, else 1.
    let current = wiring.hidden(Source::computed(
        OpSpec::Eq,
        vec![at.immediateBase, at.value],
    ));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, current, 1.0));
    wiring.set_planned(Planned {
        value,
        immediateValue: Source::vector(
            VecOp::Choose { n: 2 },
            vec![pick, at.value, at.immediateEdit],
        )
        .into(),
        immediateEdit: Wire::given_text(GivenId::Param(param::IMMEDIATE_EDIT), empty),
        // No string id: no edit yet.
        immediateBase: Wire::param(param::IMMEDIATE_BASE, NO_EDIT),
        valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
        immediateValueChanged: Wire::param(param::IMMEDIATE_VALUE_CHANGED, 0.0),
        prefill,
    });
    Ok(wiring)
}

/// `updateImmediateValue(text)`: the edit, a string id the renderer
/// interned (`Document::intern`), written over the current value.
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

/// `updateValue`: the edit committed, `value` set to `immediateValue`.
fn update_value(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    let edit = view.value(at.immediateEdit);
    // Read from the edit and its base, which are state; by content, since
    // a typed text has an id of its own (ADR 0121).
    if view.value(at.immediateBase).to_bits() != view.value(at.value).to_bits() {
        return Vec::new();
    }
    // Equal to the value, it changes and triggers nothing.
    if view.text(at.immediateEdit) == view.text(at.value) {
        return vec![view.request(at.immediateBase, NO_EDIT)];
    }
    // The edit is done with: its base is `NO_EDIT`, which no value is (as at
    // load), so `immediateValue` is `value` again: the edit where the
    // request lands, what was there where it is refused (a value that
    // does not run backward snaps back, as on the current core).
    vec![
        view.request(at.value, edit),
        view.request(at.immediateBase, NO_EDIT),
        view.request(at.valueChanged, 1.0),
        view.request(at.immediateValueChanged, 1.0),
    ]
}

#[cfg(all(test, feature = "testing"))]
#[path = "code_editor.spec.rs"]
mod spec;
