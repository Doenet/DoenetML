//! An `<answer>` or an `<award>` whose content is one collection of maths
//! that isn't a `<list>` (`<answer><sort>3 1 2</sort></answer>`, a
//! `<repeat>` of values, or a reference to one): a list, which is compared
//! with a list input (ANSWERS-1.8, #3668). It is written as the content of a
//! `<list>`, as an author could, and planned as that. So is a collection of
//! texts or booleans (`<answer type="text"><repeat for="1 2"><text>…`), as
//! the content of a list of their type (answer.text-list).
//!
//! Content in a `<group>` alone is the group's content (LISTS-2.4,
//! `<answer><group><math>x</math></group></answer>`): written in its place.

use super::choice_repeats::Copier;
use super::{Dast, NodeId, NodeKind};
use crate::components::{ComponentType, values::list::split_pieces};

/// What the values of a collection are, as a list's `type` says it.
#[derive(Clone, Copy, PartialEq)]
enum Values {
    Maths,
    Texts,
    Booleans,
}

impl Values {
    /// Those of a component of tag `tag`, where it is a value alone.
    fn of(tag: &str) -> Option<Self> {
        match tag {
            "math" | "number" | "integer" => Some(Self::Maths),
            "text" => Some(Self::Texts),
            "boolean" => Some(Self::Booleans),
            _ => None,
        }
    }

    /// Those of a collection whose `type` is `written`; maths with none.
    fn typed(written: Option<&str>) -> Option<Self> {
        match written.map(str::to_ascii_lowercase).as_deref() {
            None | Some("math" | "number" | "integer") => Some(Self::Maths),
            Some("text" | "letters") => Some(Self::Texts),
            Some("boolean") => Some(Self::Booleans),
            Some(_) => None,
        }
    }

    fn list_type(self) -> &'static str {
        match self {
            Self::Maths => "math",
            Self::Texts => "text",
            Self::Booleans => "boolean",
        }
    }
}

/// An answer or award to write again.
pub(super) struct AnswerList {
    holder: NodeId,
    /// Its content, one node.
    of: NodeId,
    /// What is written in its place.
    content: Vec<NodeId>,
    /// The type of the `<list>` it is written in, if it is a collection.
    listed: Option<Values>,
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
                    && !(self.kind(k) == NodeKind::Element
                        && match self.str(k) {
                            "setup" => true,
                            "label" | "shortDescription" | "description" => tag == "answer",
                            _ => false,
                        })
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
                    self.one_named(k, named).and_then(|x| {
                        // A sort of maths it names is read as it is.
                        let texts = |values: &Values| *values == Values::Texts;
                        self.gives_values(x, named)
                            .or_else(|| self.is_answer_list(x, &mut None).filter(texts))
                    })
                }
                _ => None,
            };
            let listed = found.and_then(|values| self.compared_as(n, values));
            if listed.is_some() || grouped.is_some() {
                out.push(AnswerList {
                    holder: n,
                    of,
                    content: match listed {
                        Some(_) => vec![k],
                        None => grouped.unwrap_or_default(),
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
                ) || self.is_answer_list(k, &mut None) == Some(Values::Maths)
            }
            NodeKind::Text | NodeKind::Macro => true,
            NodeKind::Other => false,
        });
        (values && kids.iter().any(|&k| !self.is_space(k))).then(|| kids.to_vec())
    }

    /// What `n`, an answer or an award, compares a collection of `values`
    /// as: a list of them, or of texts in an answer whose `type` is text.
    /// None where a `type` it or its answer writes takes no list of them.
    fn compared_as(&self, n: NodeId, values: Values) -> Option<Values> {
        let mut compared = Some(values);
        for a in self.elements() {
            if self.str(a) != "answer"
                || !(a == n || self.holds(a, n))
                || self.attr_peek(a, "type").is_none()
            {
                continue;
            }
            let ty = self.word(a, "type").map(str::to_ascii_lowercase);
            compared = match ty.as_deref() {
                Some("text") => Some(Values::Texts),
                Some(ty) if ty == values.list_type() => compared,
                _ => None,
            };
        }
        compared
    }

    /// The values of element `n`, written as an answer's content, where it is
    /// a collection planning reads as none.
    fn is_answer_list<'a>(
        &'a self,
        n: NodeId,
        named: &mut Option<Vec<(&'a str, NodeId)>>,
    ) -> Option<Values> {
        let several = |name: &str| {
            self.attr_peek(n, name)
                .is_some_and(|_| (self.word(n, name)).is_none_or(|k| k != "1"))
        };
        // Those of maths are planned as what they are (`written_math_list`).
        let not_maths = |values: Option<Values>| values.filter(|&v| v != Values::Maths);
        let maths = match self.str(n) {
            "list" => false,
            "sequence" => {
                // Letters, which an answer with no `type` compares as maths.
                return self
                    .word(n, "type")
                    .filter(|_| self.in_an_answer_of_texts(n))
                    .and_then(|ty| not_maths(Values::typed(Some(ty))));
            }
            "select" | "selectFromSequence" => {
                return not_maths(Values::typed(self.word(n, "type")))
                    .filter(|_| several("numToSelect"));
            }
            "collect" => {
                return not_maths(self.word(n, "componentType").and_then(Values::of));
            }
            "sort" | "shuffle" => {
                let written = self.word(n, "type");
                let holds_others = (self.children(n).iter()).any(|&k| {
                    self.kind(k) == NodeKind::Element && matches!(self.str(k), "text" | "boolean")
                });
                return Values::typed(written).filter(|&v| v != Values::Maths || !holds_others);
            }
            // One position for each of its targets.
            "indexOf" | "searchSorted" => {
                let target = self.attr_peek(n, "target")?;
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
                if let Some(values) = self.gives_values(n, named) {
                    return Some(values);
                }
                ComponentType::from_tag(tag).is_some_and(|ty| ty.numeric_list_item().is_some())
            }
        };
        maths.then_some(Values::Maths)
    }

    /// Whether `n` is in an answer whose `type` is text.
    fn in_an_answer_of_texts(&self, n: NodeId) -> bool {
        self.elements().any(|a| {
            self.str(a) == "answer"
                && (self.word(a, "type")).is_some_and(|ty| ty.eq_ignore_ascii_case("text"))
                && self.holds(a, n)
        })
    }

    /// The values of `n`, a `<functionIterates>`, or a repeat of components
    /// of one kind of value or references to them, each iteration giving one
    /// or more.
    fn gives_values(&self, n: NodeId, named: &[(&str, NodeId)]) -> Option<Values> {
        match self.str(n) {
            "functionIterates" => Some(Values::Maths),
            "repeat" | "repeatForSequence" => {
                let mut kind = None;
                for &k in self.children(n) {
                    if self.is_space(k)
                        || self.kind(k) == NodeKind::Element && self.str(k) == "_repeatSetup"
                    {
                        continue;
                    }
                    let given = match self.kind(k) {
                        NodeKind::Element => Values::of(self.str(k))?,
                        // A name of the repeat's own, or of a value.
                        NodeKind::Macro => {
                            let &[name] = self.macro_path(k) else {
                                return None;
                            };
                            if self.macro_has_index(k) {
                                return None;
                            }
                            let name = self.strings.get(name).trim();
                            if self.word(n, "indexName") == Some(name) {
                                Values::Maths
                            } else if self.word(n, "valueName") == Some(name) {
                                Values::typed(self.word(n, "type"))?
                            } else {
                                Values::of(self.str(self.one_named(k, named)?))?
                            }
                        }
                        NodeKind::Text | NodeKind::Other => return None,
                    };
                    if kind.is_some_and(|kind| kind != given) {
                        return None;
                    }
                    kind = Some(given);
                }
                kind
            }
            _ => None,
        }
    }
}

impl Copier<'_> {
    /// Writes each one's content in its place, in a `<list>` if it is one.
    pub(super) fn answer_lists(&mut self, found: &[AnswerList]) {
        let [list, ty] = ["list", "type"].map(|s| self.b.intern(s));
        for a in found {
            let content = match a.listed {
                None => a.content.clone(),
                Some(values) => {
                    let word = self.b.intern(values.list_type());
                    let word = self.b.leaf(NodeKind::Text, word);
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
