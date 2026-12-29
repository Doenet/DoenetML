//! `<conditionalContent>` and `<feedback>`: their definition and their
//! planner.

use crate::components::define::*;

component! {
    /// `<conditionalContent>`, a reactive choice. Its `choice` cell
    /// is the 1-based position of the first case whose condition holds, or 0.
    /// Its children are `Case` components. `<feedback condition>` is the same
    /// thing with one case: content shown while its condition holds.
    tags: ["conditionalContent", "feedback"],
    flags: [not_extendable, passes_disabled],
    roles: [Conditional],
    structure: Transparent { choice: choice },
    // A feedback's `updateWith` presses it when what it names acts; nothing
    // else does (`triggerWhen` is a constant 0).
    triggers { when: triggerWhen }
    props {
        // `hide` hides what the choice shows, not copies of its names.
        // With `updateWith`, a feedback's choice is state its press sets
        // from `liveChoice`, the first case that holds now.
        choice: by_planner { written_by_action },
        hide: by_planner { rendered },
        liveChoice: by_planner { read_by_action },
        // 1 with `updateWith`, else 0.
        updatesWith: by_planner { read_by_action },
        triggerWhen: by_planner { read_by_action },
        // Whether it shows nothing (#2982): no case holds, or it is
        // hidden, as the current core's `hidden` of a feedback.
        notChosen: computed(OpSpec::Not, [choice]),
        hideWritten: computed(OpSpec::NanTo, [hide, (0.0)]),
        hidden: computed(OpSpec::Max, [notChosen, hideWritten]) { boolean },
    }
    // `<feedback updateWith="$ans">` (FEEDBACK update-with): shows or hides
    // by its condition only when what it names is submitted or entered.
    attributes { updateWith: After(Act) }
    actions { trigger: update_hide, updateHide: update_hide }
    machinery: Choice,
}

/// A feedback's press (`updateWith`, or a renderer's `updateHide`): its
/// choice set to the case that holds now. One with no `updateWith`
/// follows its condition live, and is left as it is.
fn update_hide(view: &crate::document::ActionView<'_>, _args: &[f64]) -> Vec<crate::tick::Request> {
    let at = Props::AT;
    if view.value(at.updatesWith) != 1.0 {
        return Vec::new();
    }
    vec![view.request(at.choice, view.value(at.liveChoice))]
}

#[cfg(all(test, feature = "testing"))]
#[path = "conditional_content.spec.rs"]
mod spec;
