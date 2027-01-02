//! A list input bound to what a conditional shows
//! (`<mathInput list>$cc</mathInput>`): bound to the list of it, `<list
//! name="..">$cc</list>` in a `<setup>` before it, which has the items of
//! the case shown and takes what is written whole (CHOICES-1.8,
//! INTERACTION-1.7). While no case is shown it is bound to nothing, and has
//! its own entry (INTERACTION-1.1, #5970), so the reference written is kept
//! beside the input.

use super::{Dast, DastWriter, NodeId, NodeKind};

impl Dast {
    /// Each such list input, with the reference it is bound by, and whether
    /// a case may hold a list, not one value.
    fn inputs_bound_to_cases(&self) -> Vec<(NodeId, NodeId, bool)> {
        if !self.has_conditional() {
            return Vec::new();
        }
        let named = self.named_elements();
        (self.elements())
            .filter(|&n| {
                self.is_tag(n, "mathInput")
                    && self.attr_peek(n, "list").is_some_and(|a| {
                        self.literal(self.attr_children(a))
                            .is_none_or(|t| !t.trim().eq_ignore_ascii_case("false"))
                    })
            })
            .filter_map(|n| {
                let m = self.binding_of(n)?;
                let x = self.held_by_groups(self.one_named(m, &named)?, &named);
                let value = |held: &[NodeId]| match *held {
                    [] => true,
                    [k] => self.is_value(k, &named),
                    _ => false,
                };
                let lists = !self.cases_hold(x).iter().all(|(_, held)| value(held));
                self.is_tag(x, "conditionalContent")
                    .then_some((n, m, lists))
            })
            .collect()
    }

    /// The one reference input `n` is bound by: its content, a label or a
    /// description aside, else its `bindValueTo` (INTERACTION-1.1).
    fn binding_of(&self, n: NodeId) -> Option<NodeId> {
        let aside = |k| self.is_tag(k, "label") || self.is_tag(k, "shortDescription");
        let mut content =
            (self.children(n).iter().copied()).filter(|&k| !self.is_layout(k) && !aside(k));
        let m = match (content.next(), self.attr_peek(n, "bindValueTo")) {
            (Some(m), _) => content.next().is_none().then_some(m)?,
            (None, a) => match self.attr_children(a?) {
                &[m] => m,
                _ => return None,
            },
        };
        (self.kind(m) == NodeKind::Macro && !self.is_function_macro(m)).then_some(m)
    }

    /// Binds each such input to the list of what it is bound to. The version
    /// hash stays the document's.
    pub(crate) fn bind_to_lists_of_cases(&mut self) {
        let found = self.inputs_bound_to_cases();
        if found.is_empty() {
            return;
        }
        self.keep_hash();
        for (n, m, lists) in found {
            // One of values alone sees a list of the one shown.
            if !lists {
                self.rare_mut().bound_cases.push((n, m));
                continue;
            }
            let Some((p, before)) = self.setup_place(n) else {
                continue;
            };
            let mut b = DastWriter::resume(std::mem::take(self));
            let own = b.intern(&format!("..={}", n.index()));
            let [name, list, setup] = ["name", "list", "setup"].map(|s| b.intern(s));
            let text = b.leaf(NodeKind::Text, own);
            let list = b.element(list, vec![(name, vec![text])], &[m]);
            let setup = b.element(setup, Vec::new(), &[list]);
            let whole = b.macro_(vec![(own, Vec::new())]);
            *self = b.dast;
            let at = |kids: &[NodeId]| kids.iter().position(|&k| k == m);
            if let Some(i) = at(self.children(n)) {
                self.children[self.c_start[n.index()] as usize + i] = whole;
            } else if let Some(a) = self.attr_peek(n, "bindValueTo") {
                self.children[self.attr_c_start[a.index()] as usize] = whole;
            }
            let mut held = self.children(p).to_vec();
            let at = held.iter().position(|&c| c == before).unwrap_or(0);
            held.insert(at, setup);
            self.write_children(p, held);
            self.rare_mut().bound_cases.push((n, m));
        }
    }

    /// The reference to a conditional that list input `n` was written bound
    /// to, whose list it is bound to ([`Self::bind_to_lists_of_cases`]).
    pub(crate) fn bound_to_cases(&self, n: NodeId) -> Option<NodeId> {
        (self.rare.as_ref()?.bound_cases.iter()).find_map(|&(i, m)| (i == n).then_some(m))
    }
}
