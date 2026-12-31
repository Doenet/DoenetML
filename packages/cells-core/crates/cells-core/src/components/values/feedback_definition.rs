//! `<feedbackDefinition>`: what a feedback code means in its section.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};

component! {
    /// `<feedbackDefinition code="lostPi" text="You lost pi"/>`: the
    /// feedback an `<award feedbackCodes="lostPi">` shows, in the section
    /// (or document) it is written in, or whose `<setup>` it is in, and
    /// every section inside it that does not define the code again.
    /// Codes match without regard to case. It has no value and is not
    /// drawn: an award reads the definitions around it when the document
    /// is compiled, so `code` and `text` are literal.
    tags: ["feedbackDefinition"],
    renders: Never,
    roles: [FeedbackDefinition],
    attributes {
        code: Content,
        text: Content,
    }
    children: None,
    planner: Plan(plan),
}

/// Refuses a `code` or a `text` that is no literal: definitions are read
/// when the document is compiled.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    for (name, given) in [("code", &attrs.code), ("text", &attrs.text)] {
        if let Some(v) = given
            && !matches!(v.value, ChildValue::Text { .. } | ChildValue::Blank)
        {
            return Err(Error::Unsupported(format!(
                "a <feedbackDefinition>'s `{name}` given by a reference: feedback is read when \
                 the document is compiled"
            )));
        }
    }
    Ok(ElemWiring::of(ComponentType::FeedbackDefinition))
}

#[cfg(all(test, feature = "testing"))]
#[path = "feedback_definition.spec.rs"]
mod spec;
