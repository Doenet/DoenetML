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
    structure: Transparent { choice: choice },
    props {
        // `hide` hides what the choice shows, not copies of its names.
        choice: by_planner,
        hide: by_planner { rendered },
        // Whether it shows nothing (#2982): no case holds, or it is
        // hidden, as the current core's `hidden` of a feedback.
        notChosen: computed(OpSpec::Not, [choice]),
        hideWritten: computed(OpSpec::NanTo, [hide, (0.0)]),
        hidden: computed(OpSpec::Max, [notChosen, hideWritten]) { boolean },
    }
    machinery: Choice,
}

#[cfg(all(test, feature = "testing"))]
#[path = "conditional_content.spec.rs"]
mod spec;
