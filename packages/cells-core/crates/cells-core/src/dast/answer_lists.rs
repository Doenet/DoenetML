//! An `<answer>` or an `<award>` whose content is one collection of maths
//! that isn't a `<list>` (`<answer><sort>3 1 2</sort></answer>`, a
//! `<repeat>` of values, or a reference to one): a list, which is compared
//! with a list input (ANSWERS-1.8, #3668). It is written as the content of a
//! `<list>`, as an author could, and planned as that. So is a collection of
//! texts or booleans (`<answer type="text"><repeat for="1 2"><text>…`), as
//! the content of a list of their type (answer.text-list).
//!
//! Each iteration of a repeat of maths that holds text
//! (`<answer><repeat for="1 2" valueName="v">$v^2</repeat></answer>`) is one
//! math: written in a `<math>`.
//!
//! Content in a `<group>` alone is the group's content (LISTS-2.4,
//! `<answer><group><math>x</math></group></answer>`): written in its place.
//!
//! The words of a text answer's cases or options
//! (`<answer type="text"><conditionalContent condition="$b">cat…`) are a
//! text: each case's content is written in a `<text>`, as is the whole where
//! more is beside it.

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
    /// The repeat whose iterations are each written in a `<math>`.
    each_a_math: Option<NodeId>,
}

/// An answer of texts, or an award, with words in cases it compares.
pub(super) struct AnswerWords {
    holder: NodeId,
    /// Its content, where that is more than the one that holds them.
    whole: Option<Vec<NodeId>>,
    /// What holds each case's words.
    bodies: Vec<NodeId>,
}

impl Dast {
    pub(crate) fn has_answer_lists(&self) -> bool {
        !self.answer_lists().is_empty() || !self.answers_of_words().is_empty()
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
                NodeKind::Element => self
                    .is_answer_list(k, &mut named)
                    .or_else(|| self.repeats_math_text(k).then_some(Values::Maths)),
                // A reference to a typed list is one already.
                NodeKind::Macro if !self.is_function_macro(k) => {
                    let named = named.get_or_insert_with(|| self.named_elements());
                    self.one_named(k, named).and_then(|x| {
                        // A sort of maths it names is read as it is.
                        let texts = |values: &Values| *values == Values::Texts;
                        self.gives_values(x, named)
                            .or_else(|| self.is_answer_list(x, &mut None).filter(texts))
                            .or_else(|| self.repeats_math_text(x).then_some(Values::Maths))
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
                    // Text with commas is several, no one item of a list.
                    each_a_math: (listed == Some(Values::Maths)
                        && self.repeats_math_text(k)
                        && !(self.children(k).iter()).any(|&c| {
                            self.kind(c) == NodeKind::Text && self.str(c).contains([',', ';'])
                        }))
                    .then_some(k),
                });
            }
        }
        out
    }

    /// Whether `n` is a repeat whose iterations each hold text, one math of
    /// it with the references and the maths beside it.
    fn repeats_math_text(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Element
            && matches!(self.str(n), "repeat" | "repeatForSequence")
            && (self.children(n).iter())
                .any(|&k| self.kind(k) == NodeKind::Text && !self.is_space(k))
            && self.children(n).iter().all(|&k| match self.kind(k) {
                NodeKind::Text | NodeKind::Macro => true,
                NodeKind::Element => {
                    self.str(k) == "_repeatSetup" || Values::of(self.str(k)) == Some(Values::Maths)
                }
                NodeKind::Other => true,
            })
    }

    /// The answers of texts and their awards whose content is a conditional
    /// or a select of words, or holds such a conditional beside more.
    pub(super) fn answers_of_words(&self) -> Vec<AnswerWords> {
        let mut out = Vec::new();
        for n in self.elements() {
            if !matches!(self.str(n), "answer" | "award") || !self.is_of_texts(n) {
                continue;
            }
            let content: Vec<NodeId> = (self.children(n).iter().copied())
                .filter(|&k| {
                    self.kind(k) != NodeKind::Other
                        && !(self.kind(k) == NodeKind::Element
                            && matches!(
                                self.str(k),
                                "setup" | "label" | "shortDescription" | "description"
                            ))
                })
                .collect();
            let bodies: Vec<NodeId> = (content.iter())
                .filter_map(|&k| self.words_in_cases(k))
                .flatten()
                .collect();
            let held = content.iter().filter(|&&k| !self.is_space(k));
            let plain = |&k: &NodeId| match self.kind(k) {
                NodeKind::Element => {
                    self.str(k) == "text"
                        || self.str(k) == "conditionalContent" && self.words_in_cases(k).is_some()
                }
                _ => true,
            };
            if bodies.is_empty() || held.clone().count() > 1 && !held.clone().all(plain) {
                continue;
            }
            out.push(AnswerWords {
                holder: n,
                whole: (held.count() > 1).then_some(content),
                bodies,
            });
        }
        out
    }

    /// What holds the words of each case or option of `n`, a conditional or
    /// a select with no attribute of its own, where each holds but words,
    /// references and texts; None for another, and where none holds words.
    fn words_in_cases(&self, n: NodeId) -> Option<Vec<NodeId>> {
        let case = |k: &NodeId| {
            self.kind(*k) == NodeKind::Element && matches!(self.str(*k), "case" | "else" | "option")
        };
        if self.kind(n) != NodeKind::Element
            || !matches!(self.str(n), "conditionalContent" | "select")
            || self.attrs(n).any(|a| {
                let name = self.attr_name(a);
                !(name.eq_ignore_ascii_case("name") || name.eq_ignore_ascii_case("condition"))
            })
        {
            return None;
        }
        let kids = self.children(n);
        let cases: Vec<NodeId> = match kids.iter().any(case) {
            true => kids.iter().copied().filter(case).collect(),
            // A select's own text is its options.
            false if self.str(n) == "select" => return None,
            false => vec![n],
        };
        let mut found = Vec::new();
        for c in cases {
            let held =
                |c: NodeId| (self.children(c).iter().copied()).filter(|&k| !self.is_space(k));
            // The group the parser makes of a case's content.
            let body = match held(c).collect::<Vec<_>>()[..] {
                [one]
                    if self.kind(one) == NodeKind::Element
                        && self.str(one) == "group"
                        && self.attrs(one).next().is_none() =>
                {
                    one
                }
                _ => c,
            };
            if !held(body).all(|k| self.kind(k) != NodeKind::Element || self.str(k) == "text") {
                return None;
            }
            if held(body).any(|k| self.kind(k) == NodeKind::Text) {
                found.push(body);
            }
        }
        (!found.is_empty()).then_some(found)
    }

    /// Whether `n` is an answer whose `type` is text, or an award of one.
    fn is_of_texts(&self, n: NodeId) -> bool {
        self.compared_as(n, Values::Maths) == Some(Values::Texts)
    }

    /// What group `n`, and groups in it alone, hold, where that is values an
    /// answer compares with, and no collection, whose group is read as it
    /// (`is_when_value_element`).
    fn grouped_values(&self, n: NodeId) -> Option<Vec<NodeId>> {
        if self.kind(n) != NodeKind::Element
            || self.str(n) != "group"
            || !self.attrs(n).all(|a| {
                // How it shows, which an answer's content doesn't.
                let name = self.attr_name(a).to_ascii_lowercase();
                matches!(name.as_str(), "hide" | "fixed" | "disabled")
                    || name == "name"
                        && (self.literal(self.attr_children(a)))
                            .is_some_and(|name| !self.mentions_part(name.trim()))
            })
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
        let [list, ty, math] = ["list", "type", "math"].map(|s| self.b.intern(s));
        for a in found {
            if let Some(repeat) = a.each_a_math {
                let (setup, held): (Vec<NodeId>, Vec<NodeId>) = (self.d.children(repeat).iter())
                    .partition(|&&k| {
                        self.d.kind(k) == NodeKind::Element && self.d.str(k) == "_repeatSetup"
                    });
                let made = self.b.element(math, Vec::new(), &held);
                let mut kids = setup;
                kids.push(self.wrote(made, a.of));
                self.b.set_children(repeat, &kids);
            }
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
    /// Writes the words of cases in an answer of texts as texts.
    pub(super) fn answers_of_words(&mut self, found: &[AnswerWords]) {
        let text = self.b.intern("text");
        for a in found {
            if let Some(whole) = &a.whole {
                let first = whole[0];
                let made = self.b.element(text, Vec::new(), whole);
                let made = self.wrote(made, first);
                let kids: Vec<NodeId> = (self.d.children(a.holder).iter())
                    .filter(|k| **k == first || !whole.contains(k))
                    .map(|&k| if k == first { made } else { k })
                    .collect();
                self.b.set_children(a.holder, &kids);
                continue;
            }
            for &body in &a.bodies {
                let made = self.b.element(text, Vec::new(), self.d.children(body));
                let made = self.wrote(made, body);
                self.b.set_children(body, &[made]);
            }
        }
    }
}
