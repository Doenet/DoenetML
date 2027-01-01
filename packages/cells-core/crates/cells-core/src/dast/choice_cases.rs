//! The choices a `<conditionalContent>` among a `<choiceInput>`'s choices
//! gives (choiceInput.order, CHOICES-1.8, #4447): the input's own, each
//! there while its case is shown.

use super::{AttrId, Dast, NodeId, NodeKind};

/// One case: its condition, none for an `<else>`, and its choices, or
/// its awards.
#[derive(Debug, Clone)]
pub(crate) struct ChoiceCase {
    pub(crate) condition: Option<Vec<NodeId>>,
    pub(crate) choices: Vec<NodeId>,
}

impl Dast {
    /// The cases of `<conditionalContent>` `n`, when it holds choices and
    /// nothing else, none with a name that is read, by which one not shown
    /// could be; None for any other, which a choice input refuses. The parser
    /// writes each case, an `<else>` one with no condition, as a `<case>`
    /// of one `<group>`.
    pub(crate) fn choice_cases(&self, n: NodeId) -> Option<Vec<ChoiceCase>> {
        self.cases_of(n, "choice")
    }

    /// The cases of `<conditionalContent>` `n`, when it holds `<tag>`s and
    /// nothing else ([`Dast::choice_cases`]).
    pub(super) fn cases_of(&self, n: NodeId, tag: &str) -> Option<Vec<ChoiceCase>> {
        if !self.is_tag(n, "conditionalContent") || !self.only_named(n) {
            return None;
        }
        let mut out: Vec<ChoiceCase> = Vec::new();
        for &k in self.children(n) {
            if self.is_layout(k) {
                continue;
            }
            // Nothing after an `<else>`.
            if !self.is_tag(k, "case") || out.last().is_some_and(|c| c.condition.is_none()) {
                return None;
            }
            let mut condition = None;
            for a in self.attrs(k) {
                match self.attr_name(a) {
                    "_madeBySugar" => {}
                    name if name.eq_ignore_ascii_case("condition") => {
                        self.attr(k, name);
                        condition = Some(self.attr_children(a).to_vec());
                    }
                    _ if self.is_unread_name(a) => {}
                    _ => return None,
                }
            }
            let mut held = Vec::new();
            self.only_held(k, tag, &mut held)?;
            out.push(ChoiceCase {
                condition,
                choices: held,
            });
        }
        (!out.is_empty()).then_some(out)
    }

    pub(super) fn is_tag(&self, n: NodeId, tag: &str) -> bool {
        self.kind(n) == NodeKind::Element && self.str(n) == tag
    }

    pub(super) fn is_layout(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Text && self.str(n).trim().is_empty()
    }

    /// Whether attribute `a` is a name nothing reads.
    pub(super) fn is_unread_name(&self, a: AttrId) -> bool {
        self.attr_name(a).eq_ignore_ascii_case("name")
            && (self.literal(self.attr_children(a)))
                .is_some_and(|name| !self.mentions_part(name.trim()))
    }

    /// Whether `n` has no attribute but a name nothing reads.
    fn only_named(&self, n: NodeId) -> bool {
        self.attrs(n).all(|a| self.is_unread_name(a))
    }

    /// Adds `n`'s children to `out`, `<tag>`s with no name that is read,
    /// those in a `<group>` with no other attribute too; None where it holds
    /// more.
    pub(super) fn only_held(&self, n: NodeId, tag: &str, out: &mut Vec<NodeId>) -> Option<()> {
        for &k in self.children(n) {
            if self.is_layout(k) {
                continue;
            }
            if self.is_tag(k, "group") && self.only_named(k) {
                self.only_held(k, tag, out)?;
            } else if self.is_tag(k, tag)
                && (self.attr_peek(k, "name")).is_none_or(|a| self.is_unread_name(a))
            {
                out.push(k);
            } else {
                return None;
            }
        }
        Some(())
    }
}
