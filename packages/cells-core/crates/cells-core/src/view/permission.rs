//! What the host's flags withhold from the viewer (#2937, #3307): withheld
//! content is never sent, not sent marked hidden. Only what the view sends
//! is filtered; the host's own reads are trusted.

use crate::api::SolutionDisplayMode;
use crate::document::{CompIdx, Document};

use super::View;
use super::elements::Props;
use super::read::{Reader, is_tag, prop_cell};

impl View {
    /// Whether the flags withhold component `c`, with all it holds: one
    /// they withhold itself, or a reference into what they withhold, as
    /// `$h.title` is into a hint while hints are off (#3307). A reference
    /// drawn outside withheld content would otherwise send it.
    pub(super) fn withholds(&self, doc: &Document, c: CompIdx) -> bool {
        self.withholds_itself(doc, c) || self.refers_into_withheld(doc, c)
    }

    /// Whether `c` reaches, through its chain of referents, a component
    /// the flags withhold or one inside such a component.
    fn refers_into_withheld(&self, doc: &Document, c: CompIdx) -> bool {
        let mut seen = 0;
        let mut r = doc.components.referent(c);
        while let Some(x) = r {
            let mut at = Some(x);
            while let Some(a) = at {
                if self.withholds_itself(doc, a) {
                    return true;
                }
                at = doc.parent(a);
            }
            // A chain of references is acyclic; the bound only guards it.
            seen += 1;
            if seen > doc.n_components() {
                return false;
            }
            r = doc.components.referent(x);
        }
        false
    }

    /// Whether the flags withhold component `c` itself. A `<feedback>` is
    /// a `<conditionalContent>` written as one.
    fn withholds_itself(&self, doc: &Document, c: CompIdx) -> bool {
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
    /// no credit, while `justSubmitted` stays, so a submission still shows
    /// as saved, as on the current core (nothing is colored: the credit is
    /// withheld); a solution open for good under `Displayed`, as is a given
    /// answer drawn as one.
    pub(super) fn display_props(&self, doc: &Document, c: CompIdx, props: &mut Props) {
        if !self.flags.show_correctness && props.remove("creditAchieved").is_some() {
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
