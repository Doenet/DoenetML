//! What the host's flags withhold from the viewer (#2937, #3307): withheld
//! content is never sent, not sent marked hidden. Only what the view sends
//! is filtered; the host's own reads are trusted.

use crate::api::SolutionDisplayMode;
use crate::document::{CompIdx, Document};

use super::View;
use super::elements::Props;
use super::read::{Reader, prop_cell};

impl View {
    /// Whether the flags withhold component `c`, with all it holds. A
    /// `<feedback>` is a `<conditionalContent>` written as one.
    pub(super) fn withholds(&self, doc: &Document, c: CompIdx) -> bool {
        match doc.component_type(c).tag() {
            "conditionalContent" => {
                !self.flags.show_feedback && doc.written_tag(c) == Some("feedback")
            }
            "hint" => !self.flags.show_hints,
            "solution" => self.flags.solution_display_mode == SolutionDisplayMode::None,
            _ => false,
        }
    }

    /// Whether `owner`, which postpones sending what it holds, is open: a
    /// solution's `open` (always, under `Displayed`), a division's when it
    /// is not collapsible or its `openState`. Any other is open.
    pub(super) fn revealed(&self, r: &mut Reader<'_>, owner: CompIdx) -> bool {
        if r.doc.component_type(owner).tag() == "solution" {
            return self.flags.solution_display_mode == SolutionDisplayMode::Displayed
                || r.bool(owner, "open");
        }
        if prop_cell(r.doc, owner, "openState").is_some() {
            return !r.bool(owner, "collapsible") || r.bool(owner, "openState");
        }
        true
    }

    /// An element's props under the flags: with `show_correctness` false,
    /// no credit, and nothing just submitted to color; a solution open for
    /// good under `Displayed`.
    pub(super) fn display_props(&self, tag: &str, props: &mut Props) {
        if !self.flags.show_correctness && props.remove("creditAchieved").is_some() {
            if props.contains_key("justSubmitted") {
                props.insert("justSubmitted".into(), false.into());
            }
            props.insert("showCorrectness".into(), false.into());
        }
        if tag == "solution" && self.flags.solution_display_mode == SolutionDisplayMode::Displayed {
            props.insert("open".into(), true.into());
            props.insert("canBeClosed".into(), false.into());
        }
    }
}
