//! What the host's flags withhold from the viewer (#2937, #3307): withheld
//! content is never sent, not sent marked hidden. Only what the view sends
//! is filtered; the host's own reads are trusted.

use crate::api::SolutionDisplayMode;
use crate::document::{CompIdx, Document};

use super::View;
use super::elements::Props;
use super::read::{Reader, is_tag, prop_cell};

impl View {
    /// Whether the flags withhold component `c`, with all it holds. A
    /// `<feedback>` is a `<conditionalContent>` written as one.
    pub(super) fn withholds(&self, doc: &Document, c: CompIdx) -> bool {
        if reveals_on_request(doc, c) {
            return self.flags.solution_display_mode == SolutionDisplayMode::None;
        }
        match doc.component_type(c).tag() {
            "conditionalContent" => {
                !self.flags.show_feedback && doc.written_tag(c) == Some("feedback")
            }
            "hint" => !self.flags.show_hints,
            _ => false,
        }
    }

    /// Whether `owner`, which postpones sending what it holds, is open: a
    /// solution's or a given answer's `open` (always, under `Displayed`), a
    /// division's when it is not collapsible or its `openState`. Any other
    /// is open.
    pub(super) fn revealed(&self, r: &mut Reader<'_>, owner: CompIdx) -> bool {
        if reveals_on_request(r.doc, owner) {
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
    /// good under `Displayed`, as is a given answer drawn as one.
    pub(super) fn display_props(&self, doc: &Document, c: CompIdx, props: &mut Props) {
        if !self.flags.show_correctness && props.remove("creditAchieved").is_some() {
            if props.contains_key("justSubmitted") {
                props.insert("justSubmitted".into(), false.into());
            }
            props.insert("showCorrectness".into(), false.into());
        }
        if reveals_on_request(doc, c)
            && self.flags.solution_display_mode == SolutionDisplayMode::Displayed
        {
            props.insert("open".into(), true.into());
            props.insert("canBeClosed".into(), false.into());
        }
    }
}

/// Whether `c` reveals what it holds on request, as a solution does: a
/// `<solution>`, or a `<givenAnswer>` outside a pretzel (#3307). The flags
/// withhold it (`SolutionDisplayMode::None`), and what it holds is sent
/// only once it is open (PLACEMENT-1.5).
pub(super) fn reveals_on_request(doc: &Document, c: CompIdx) -> bool {
    match doc.component_type(c).tag() {
        "solution" => true,
        "givenAnswer" => !doc
            .parent(c)
            .is_some_and(|p| is_tag(doc, p, "pretzelProblem")),
        _ => false,
    }
}
