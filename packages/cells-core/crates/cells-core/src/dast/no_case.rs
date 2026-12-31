//! What an input over a conditional that shows no case keeps. A value whose
//! content is one `<conditionalContent>` with no `<else>` (`<math><conditionalContent
//! condition="$b">$n</conditionalContent></math>`), and an input that holds
//! one, take what a reader enters while no case is shown, and give it again
//! when none is, whatever a case showed between, as on the JavaScript core. So
//! the conditional is written again with an `<else>` that holds an empty
//! value of its type, which an entry changes. Only where an input or an
//! `<updateValue>` reaches the value: any other is as it is written.

use std::collections::HashSet;

use super::choice_repeats::Copier;
use super::{Dast, NodeId, NodeKind};
use crate::components::ComponentType;

/// A conditional that keeps an entry while it shows no case.
pub(super) struct NoCase {
    /// The value or the input that holds it, and it.
    holder: NodeId,
    conditional: NodeId,
    /// The tag of the value its `<else>` holds.
    value: &'static str,
}

/// The tag of the empty value that keeps an entry in an element of tag `tag`.
fn empty_value(tag: &str) -> Option<&'static str> {
    Some(match tag {
        "math" | "mathInput" => "math",
        "number" => "number",
        "integer" => "integer",
        "text" | "textInput" => "text",
        "boolean" | "booleanInput" => "boolean",
        _ => return None,
    })
}

impl Dast {
    /// Whether [`Dast::write_choice_repeats`] writes a conditional with an
    /// `<else>` that keeps an entry.
    pub(crate) fn has_no_cases(&self) -> bool {
        !self.no_cases().is_empty()
    }

    /// The conditionals that keep an entry while they show no case.
    pub(super) fn no_cases(&self) -> Vec<NoCase> {
        let found: Vec<NoCase> = NodeId::below(self.len())
            .filter(|&n| self.kind(n) == NodeKind::Element)
            .filter_map(|n| self.no_case_of(n))
            .collect();
        if found.is_empty() {
            return found;
        }
        let written = self.elements_written();
        (found.into_iter())
            .filter(|c| written.contains(&c.holder))
            .collect()
    }

    /// The one conditional, with no name and no `<else>`, that is all value
    /// or input `n` holds.
    fn no_case_of(&self, n: NodeId) -> Option<NoCase> {
        let value = empty_value(self.str(n))?;
        let input = self.is_input(n);
        if input && self.attr_peek(n, "bindValueTo").is_some() {
            return None;
        }
        let mut held = (self.children(n).iter().copied()).filter(|&k| {
            !(self.shows_nothing(k)
                || input
                    && self.kind(k) == NodeKind::Element
                    && matches!(self.str(k), "label" | "shortDescription" | "description"))
        });
        let (Some(conditional), None) = (held.next(), held.next()) else {
            return None;
        };
        (self.is_conditional(conditional) && self.may_show_no_case(conditional)).then_some(NoCase {
            holder: n,
            conditional,
            value,
        })
    }

    fn is_input(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Element
            && ComponentType::from_tag(self.str(n)).is_some_and(|ty| ty.is_input())
    }

    /// Whether conditional `n`, with no name, has a `condition` of its own
    /// or `<case>`s alone.
    fn may_show_no_case(&self, n: NodeId) -> bool {
        let attrs: Vec<&str> = (self.attrs(n).map(|a| self.attr_name(a)))
            .filter(|&name| name != "_madeBySugar")
            .collect();
        match attrs[..] {
            [name] if name.eq_ignore_ascii_case("condition") => true,
            [] => {
                let kids = || (self.children(n).iter()).filter(|&&k| !self.shows_nothing(k));
                kids().next().is_some()
                    && kids().all(|&k| {
                        self.kind(k) == NodeKind::Element
                            && self.str(k) == "case"
                            && self.attr_peek(k, "condition").is_some()
                    })
            }
            _ => false,
        }
    }

    /// The elements a reader's entry or an action may change: each input,
    /// what it or an `<updateValue>` names, and what those hold names.
    fn elements_written(&self) -> HashSet<NodeId> {
        let mut named: std::collections::HashMap<&str, Vec<NodeId>> = Default::default();
        let mut stack = Vec::new();
        for n in NodeId::below(self.len()) {
            if self.kind(n) != NodeKind::Element {
                continue;
            }
            if let Some(name) = self.attr_peek(n, "name") {
                for &c in self.attr_children(name) {
                    named.entry(self.str(c)).or_default().push(n);
                }
            }
            if self.is_input(n) || self.str(n) == "updateValue" {
                stack.push(n);
            }
        }
        let mut written: HashSet<NodeId> = stack.iter().copied().collect();
        while let Some(n) = stack.pop() {
            let mut inside: Vec<NodeId> = self.children(n).to_vec();
            for a in ["bindValueTo", "target", "extend"] {
                if let Some(a) = self.attr_peek(n, a) {
                    inside.extend(self.attr_children(a));
                }
            }
            while let Some(k) = inside.pop() {
                match self.kind(k) {
                    NodeKind::Element => inside.extend(self.children(k)),
                    NodeKind::Macro => {
                        for &part in self.macro_path(k) {
                            let part = self.strings.get(part);
                            for &e in named.get(part).into_iter().flatten() {
                                if written.insert(e) {
                                    stack.push(e);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        written
    }
}

impl Copier<'_> {
    /// Writes the conditional of `c` with an `<else>` holding an empty value.
    pub(super) fn keeps_entry(&mut self, c: &NoCase) {
        let d = self.d;
        let of = c.conditional;
        let value = self.b.intern(c.value);
        let value = self.b.element(value, Vec::new(), &[]);
        let value = self.wrote(value, of);
        let other = self.b.intern("else");
        let other = self.b.element(other, Vec::new(), &[value]);
        let other = self.wrote(other, of);
        let kids = d.children(of).to_vec();
        let Some(condition) =
            (d.attrs(of)).find(|&a| d.attr_name(a).eq_ignore_ascii_case("condition"))
        else {
            self.b.set_children(of, &[&kids[..], &[other]].concat());
            return;
        };
        // `<conditionalContent condition="…">…</conditionalContent>`: its
        // content is a case's.
        let held = d.attr_children(condition).to_vec();
        let case = self.b.intern("case");
        let case = self
            .b
            .element(case, vec![(d.attr_name_id(condition), held)], &kids);
        let case = self.wrote(case, of);
        let whole = self.b.intern("conditionalContent");
        let whole = self.b.element(whole, Vec::new(), &[case, other]);
        let whole = self.wrote(whole, of);
        let kids: Vec<NodeId> = (d.children(c.holder).iter())
            .map(|&k| if k == of { whole } else { k })
            .collect();
        self.b.set_children(c.holder, &kids);
    }
}
