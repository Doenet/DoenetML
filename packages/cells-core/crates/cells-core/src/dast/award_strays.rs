//! What is written in an `<award>` beside what it compares and is no part
//! of it, a `<feedback>`, a paragraph or a figure: left out of it, with a
//! warning at it (DIAGNOSTICS-2.1), as what is no part of an `<answer>` is
//! ([`super::answer_runs`]).

use super::choice_repeats::Copier;
use super::{Dast, NodeId, NodeKind};

/// An award, and what in it is left out.
pub(crate) struct AwardStrays {
    award: NodeId,
    pub(crate) strays: Vec<NodeId>,
}

impl Dast {
    /// The awards that hold something to leave out beside their content. One
    /// holding nothing else has an error of its own.
    pub(crate) fn award_strays(&self) -> Vec<AwardStrays> {
        (self.elements())
            .filter(|&n| self.str(n) == "award")
            .filter_map(|award| {
                let (strays, rest): (Vec<NodeId>, Vec<NodeId>) = (self.children(award).iter())
                    .filter(|&&k| self.kind(k) != NodeKind::Other && !self.is_space(k))
                    .partition(|&&k| self.is_stray_in_award(k));
                (!strays.is_empty() && !rest.is_empty()).then_some(AwardStrays { award, strays })
            })
            .collect()
    }

    /// Whether child `k` of an award is no part of it. An award has no
    /// label, as an answer has.
    fn is_stray_in_award(&self, k: NodeId) -> bool {
        self.kind(k) == NodeKind::Element
            && (matches!(self.str(k), "label" | "shortDescription" | "description")
                || self.is_stray_in_answer(k))
    }
}

impl Copier<'_> {
    /// Writes each award with what is left out of it in a `<setup>`, where
    /// it is named from elsewhere all the same.
    pub(super) fn award_strays(&mut self, found: &[AwardStrays]) {
        let setup = self.b.intern("setup");
        for a in found {
            let kids: Vec<NodeId> = (self.d.children(a.award).iter())
                .map(|&k| {
                    if !a.strays.contains(&k) {
                        return k;
                    }
                    let written = self.b.element(setup, Vec::new(), &[k]);
                    self.wrote(written, k)
                })
                .collect();
            self.b.set_children(a.award, &kids);
        }
    }
}
