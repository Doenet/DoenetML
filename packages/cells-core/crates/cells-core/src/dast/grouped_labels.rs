//! The labels a `<group>` holds are its parent's (PLACEMENT-1.2, #5853): a
//! group is its children, in its place. One with no attributes, which
//! nothing names, that holds labels and nothing else is written as them in
//! what takes a label, before anything is planned. So is a plain group in
//! an `<award>` that holds single values: they are the award's content.

use super::{Dast, NodeId, NodeKind};
use crate::components::ComponentType;

impl Dast {
    /// Each element that takes a label and holds such a group, and each
    /// award holding a plain one, with the children it then has.
    pub(crate) fn grouped_labels(&self) -> Vec<(NodeId, Vec<NodeId>)> {
        let mut out = Vec::new();
        for n in NodeId::below(self.len()) {
            if self.kind(n) != NodeKind::Element {
                continue;
            }
            if matches!(self.str(n), "slopeField" | "vectorField")
                && let Some(kids) = self.unwrapped_field(n)
            {
                out.push((n, kids));
                continue;
            }
            if self.is_tag(n, "award") {
                let mut kids = Vec::new();
                if self.ungrouped(n, &mut kids) {
                    out.push((n, kids));
                }
                continue;
            }
            if !self.children(n).iter().any(|&k| self.is_tag(k, "group"))
                || !ComponentType::from_tag(self.str(n))
                    .is_some_and(|ty| ty.is_graphical() || ty.prop_index("label").is_some())
            {
                continue;
            }
            if let Some(kids) = self.with_labels(n) {
                out.push((n, kids));
            }
        }
        out
    }

    /// Adds the children of `n` to `out`, with those of each group among
    /// them in its place: one with no attribute but a name nothing reads,
    /// of values. Whether there is one.
    fn ungrouped(&self, n: NodeId, out: &mut Vec<NodeId>) -> bool {
        let mut found = false;
        for &k in self.children(n) {
            let plain = self.is_tag(k, "group")
                && self.attrs(k).all(|a| {
                    self.attr_name(a).eq_ignore_ascii_case("name")
                        && self
                            .literal(self.attr_children(a))
                            .is_some_and(|name| !self.mentions_part(name.trim()))
                })
                && self.holds_single_values(k);
            if plain {
                found = true;
                self.ungrouped(k, out);
            } else {
                out.push(k);
            }
        }
        found
    }

    /// Whether `n` holds text, references, single values and conditions, in
    /// groups or not, and nothing else: a collection or a paragraph in a
    /// group is told of as one there (ANSWERS-1.8, answer.when-condition).
    fn holds_single_values(&self, n: NodeId) -> bool {
        self.children(n).iter().all(|&k| {
            self.kind(k) != NodeKind::Element
                || matches!(self.str(k), "math" | "number" | "text" | "boolean" | "when")
                || self.is_tag(k, "group") && self.holds_single_values(k)
        })
    }

    /// The children of `n` with those of each such group in its place, when
    /// it holds one.
    fn with_labels(&self, n: NodeId) -> Option<Vec<NodeId>> {
        let mut kids = Vec::new();
        let mut found = false;
        for &k in self.children(n) {
            let mut labels = Vec::new();
            if self.labels_in(k, &mut labels) {
                found = true;
                kids.extend(labels);
            } else {
                kids.push(k);
            }
        }
        found.then_some(kids)
    }

    /// A field's children where the parser wrapped such a group and the
    /// function beside it in a `<function>`, as it does a field's formula:
    /// the labels and the function, as written. Its wrapper gives
    /// `variables` and nothing else.
    fn unwrapped_field(&self, n: NodeId) -> Option<Vec<NodeId>> {
        let shown = |kids: &[NodeId]| -> Vec<NodeId> {
            (kids.iter().copied())
                .filter(|&k| !self.is_layout(k))
                .collect()
        };
        let [f] = shown(self.children(n))[..] else {
            return None;
        };
        if !self.is_tag(f, "function") || self.attrs(f).any(|a| self.attr_name(a) != "variables") {
            return None;
        }
        let kids = shown(&self.with_labels(f)?);
        let mut rest = kids.iter().filter(|&&k| !self.is_tag(k, "label"));
        let function = rest.next().is_some_and(|&k| self.is_tag(k, "function"));
        (function && rest.next().is_none()).then_some(kids)
    }

    /// Whether `k` is such a group, its labels added to `out`.
    fn labels_in(&self, k: NodeId, out: &mut Vec<NodeId>) -> bool {
        let from = out.len();
        self.is_tag(k, "group")
            && self.attrs(k).next().is_none()
            && self.children(k).iter().all(|&c| {
                if self.is_tag(c, "label") {
                    out.push(c);
                    return true;
                }
                self.is_layout(c) || self.labels_in(c, out)
            })
            && out.len() > from
    }

    /// Writes the labels those groups hold as their parents' own. The
    /// version hash stays the document's.
    pub(crate) fn write_grouped_labels(&mut self) {
        let found = self.grouped_labels();
        if found.is_empty() {
            return;
        }
        self.keep_hash();
        for (n, kids) in found {
            self.write_children(n, kids);
        }
    }
}
