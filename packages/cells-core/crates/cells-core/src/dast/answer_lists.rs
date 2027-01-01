//! An `<answer>` or an `<award>` whose content is one collection of maths
//! that isn't a `<list>` (`<answer><sort>3 1 2</sort></answer>`, a
//! `<repeat>` of values, or a reference to one): a list, which is compared
//! with a list input (ANSWERS-1.8, #3668). It is written as the content of a
//! `<list>`, as an author could, and planned as that.
//!
//! Content in a `<group>` alone is the group's content (LISTS-2.4,
//! `<answer><group><math>x</math></group></answer>`): written in its place.

use super::choice_repeats::Copier;
use super::{Dast, NodeId, NodeKind};
use crate::components::{ComponentType, values::list::split_pieces};

/// An answer or award to write again.
pub(super) struct AnswerList {
    holder: NodeId,
    /// Its content, one node.
    of: NodeId,
    /// What is written in its place.
    content: Vec<NodeId>,
    /// Whether that is a collection, written in a `<list>`.
    listed: bool,
}

impl Dast {
    pub(crate) fn has_answer_lists(&self) -> bool {
        !self.answer_lists().is_empty()
    }

    /// Each answer or award whose content is such a collection or group.
    pub(super) fn answer_lists(&self) -> Vec<AnswerList> {
        let mut out = Vec::new();
        let mut named = None;
        for n in self.elements() {
            let tag = self.str(n);
            if !matches!(tag, "answer" | "award") {
                continue;
            }
            let mut content = (self.children(n).iter().copied()).filter(|&k| {
                !self.is_space(k)
                    && !(tag == "answer"
                        && self.kind(k) == NodeKind::Element
                        && matches!(self.str(k), "label" | "shortDescription" | "description"))
            });
            let (Some(of), None) = (content.next(), content.next()) else {
                continue;
            };
            let grouped = self.grouped_values(of);
            let held = |k: &&NodeId| !self.is_space(**k);
            let k = match &grouped {
                Some(kids) if kids.iter().filter(held).count() == 1 => {
                    *kids.iter().find(held).expect("one")
                }
                _ => of,
            };
            let found = match self.kind(k) {
                NodeKind::Element => self.is_answer_list(k, &mut named),
                // A reference to a typed list is one already.
                NodeKind::Macro if !self.is_function_macro(k) => {
                    let named = named.get_or_insert_with(|| self.named_elements());
                    self.one_named(k, named)
                        .is_some_and(|x| self.gives_values(x, named))
                }
                _ => false,
            };
            let listed = found && self.compares_maths(n);
            if listed || grouped.is_some() {
                out.push(AnswerList {
                    holder: n,
                    of,
                    content: match listed {
                        true => vec![k],
                        false => grouped.unwrap_or_default(),
                    },
                    listed,
                });
            }
        }
        out
    }

    /// What group `n`, and groups in it alone, hold, where that is values an
    /// answer compares with, and no collection, whose group is read as it
    /// (`is_when_value_element`).
    fn grouped_values(&self, n: NodeId) -> Option<Vec<NodeId>> {
        if self.kind(n) != NodeKind::Element
            || self.str(n) != "group"
            || !self.is_only_its_children(n)
        {
            return None;
        }
        let kids = self.children(n);
        let mut held = kids.iter().copied().filter(|&k| !self.is_space(k));
        if let (Some(one), None) = (held.next(), held.next())
            && self.str(one) == "group"
        {
            return self.grouped_values(one);
        }
        let values = kids.iter().all(|&k| match self.kind(k) {
            NodeKind::Element => {
                matches!(
                    self.str(k),
                    "math" | "number" | "integer" | "text" | "boolean"
                ) || self.is_answer_list(k, &mut None)
            }
            NodeKind::Text | NodeKind::Macro => true,
            NodeKind::Other => false,
        });
        (values && kids.iter().any(|&k| !self.is_space(k))).then(|| kids.to_vec())
    }

    /// Whether what `n`, an answer or an award, is compared with is a math,
    /// as where the answer doesn't write another `type`.
    fn compares_maths(&self, n: NodeId) -> bool {
        self.elements()
            .filter(|&a| self.str(a) == "answer" && (a == n || self.holds(a, n)))
            .all(|a| {
                self.attr_peek(a, "type").is_none()
                    || (self.word(a, "type")).is_some_and(|ty| ty.eq_ignore_ascii_case("math"))
            })
    }

    /// Whether element `n`, written as an answer's content, is a collection
    /// of maths planning reads as none.
    fn is_answer_list<'a>(&'a self, n: NodeId, named: &mut Option<Vec<(&'a str, NodeId)>>) -> bool {
        let several = |name: &str| {
            self.attr_peek(n, name)
                .is_some_and(|_| (self.word(n, name)).is_none_or(|k| k != "1"))
        };
        match self.str(n) {
            // Planned as what they are (`written_math_list`).
            "list" | "sequence" | "select" | "collect" | "selectFromSequence" => false,
            "sort" | "shuffle" => {
                (self.word(n, "type"))
                    .is_none_or(|ty| matches!(ty.to_ascii_lowercase().as_str(), "math" | "number"))
                    && !(self.children(n).iter()).any(|&k| {
                        self.kind(k) == NodeKind::Element
                            && matches!(self.str(k), "text" | "boolean")
                    })
            }
            // One position for each of its targets.
            "indexOf" | "searchSorted" => {
                let Some(target) = self.attr_peek(n, "target") else {
                    return false;
                };
                match self.attr_children(target) {
                    &[m] if self.kind(m) == NodeKind::Macro => {
                        let named = named.get_or_insert_with(|| self.named_elements());
                        self.one_named(m, named).is_some_and(|x| {
                            matches!(self.str(x), "list" | "sequence")
                                || ComponentType::from_tag(self.str(x))
                                    .is_some_and(|ty| ty.list_item_type().is_some())
                        })
                    }
                    _ => self
                        .word(n, "target")
                        .is_some_and(|t| split_pieces(t).len() > 1),
                }
            }
            // One that draws is a list where it draws several.
            "sampleRandomNumbers" | "samplePrimeNumbers" => several("numSamples"),
            "selectRandomNumbers" | "selectPrimeNumbers" => several("numToSelect"),
            tag => {
                let named = named.get_or_insert_with(|| self.named_elements());
                self.gives_values(n, named)
                    || ComponentType::from_tag(tag)
                        .is_some_and(|ty| ty.numeric_list_item().is_some())
            }
        }
    }

    /// Whether `n` is a `<functionIterates>`, or a repeat of maths, numbers
    /// or references to values, each iteration giving one or more.
    fn gives_values(&self, n: NodeId, named: &[(&str, NodeId)]) -> bool {
        match self.str(n) {
            "functionIterates" => true,
            "repeat" | "repeatForSequence" => {
                let mut values = (self.children(n).iter().copied())
                    .filter(|&k| !self.is_space(k))
                    .filter(|&k| {
                        !(self.kind(k) == NodeKind::Element && self.str(k) == "_repeatSetup")
                    })
                    .peekable();
                let text = |name| {
                    self.word(n, name)
                        .is_some_and(|ty| !matches!(ty, "math" | "number" | "integer"))
                };
                values.peek().is_some()
                    && !text("type")
                    && values.all(|k| {
                        let value = |k| matches!(self.str(k), "math" | "number" | "integer");
                        match self.kind(k) {
                            NodeKind::Element => value(k),
                            // A name of the repeat's own, or of a value.
                            NodeKind::Macro => {
                                let &[name] = self.macro_path(k) else {
                                    return false;
                                };
                                let name = self.strings.get(name).trim();
                                let own = ["valueName", "indexName"]
                                    .iter()
                                    .any(|a| self.word(n, a) == Some(name));
                                !self.macro_has_index(k)
                                    && (own || self.one_named(k, named).is_some_and(value))
                            }
                            NodeKind::Text | NodeKind::Other => false,
                        }
                    })
            }
            _ => false,
        }
    }
}

impl Copier<'_> {
    /// Writes each one's content in its place, in a `<list>` if it is one.
    pub(super) fn answer_lists(&mut self, found: &[AnswerList]) {
        let [list, ty, math] = ["list", "type", "math"].map(|s| self.b.intern(s));
        for a in found {
            let content = match a.listed {
                false => a.content.clone(),
                true => {
                    let word = self.b.leaf(NodeKind::Text, math);
                    let word = self.wrote(word, a.of);
                    let made = self.b.element(list, vec![(ty, vec![word])], &a.content);
                    vec![self.wrote(made, a.of)]
                }
            };
            let kids: Vec<NodeId> = (self.d.children(a.holder).iter())
                .flat_map(|&c| if c == a.of { content.clone() } else { vec![c] })
                .collect();
            self.b.set_children(a.holder, &kids);
        }
    }
}
