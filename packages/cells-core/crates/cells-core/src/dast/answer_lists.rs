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
//! An input written beside it (`<answer><mathInput/><sort>…`), or what holds
//! one, is no part of the content.
//!
//! Content in a `<group>` alone is the group's content (LISTS-2.4,
//! `<answer><group><math>x</math></group></answer>`): written in its place.
//!
//! The words of a text answer's cases or options
//! (`<answer type="text"><conditionalContent condition="$b">cat…`) are a
//! text: each case's content is written in a `<text>`, as is the whole where
//! more is beside it. In an answer of maths a case's or an option's collection
//! (`<case condition="$b"><sort>3 1</sort></case>`, `$list`) is written in a
//! `<list>`, and the text of an option in a `<math>`. Several conditionals
//! side by side, each a part of one math, are written in a `<math>`.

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
    /// Its content, where that is more than the one that holds them, with
    /// the tag it is written in.
    whole: Option<(Vec<NodeId>, &'static str)>,
    /// What holds each case's words, or its collection, with the tag of what
    /// that is written in.
    bodies: Vec<(NodeId, &'static str)>,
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
            if !matches!(self.str(n), "answer" | "award") {
                continue;
            }
            let content = self.content_compared(n);
            let [of] = content[..] else {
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
            if !matches!(self.str(n), "answer" | "award") {
                continue;
            }
            if !self.is_of_texts(n) {
                let whole = self.maths_of_cases(n);
                let bodies = match whole {
                    None => self.maths_in_cases(n),
                    Some(_) => Vec::new(),
                };
                if whole.is_some() || !bodies.is_empty() {
                    out.push(AnswerWords {
                        holder: n,
                        whole: whole.map(|whole| (whole, "math")),
                        bodies,
                    });
                }
                continue;
            }
            let content: Vec<NodeId> = (self.children(n).iter().copied())
                .filter(|&k| self.kind(k) != NodeKind::Other && !self.is_beside_content(k))
                .collect();
            let bodies: Vec<(NodeId, &str)> = (content.iter())
                .filter_map(|&k| self.words_in_cases(k))
                .flatten()
                .map(|body| (body, "text"))
                .collect();
            let held = content.iter().filter(|&&k| !self.is_space(k));
            let several = held.clone().count() > 1;
            // Cases of texts alone need writing only beside more.
            let texts_in_cases = |k: NodeId| {
                self.case_contents(k).is_some_and(|bodies| {
                    (bodies.iter().flat_map(|&b| self.children(b))).all(|&c| {
                        self.is_space(c)
                            || matches!(self.kind(c), NodeKind::Text | NodeKind::Macro)
                            || self.kind(c) == NodeKind::Element && self.str(c) == "text"
                    })
                })
            };
            let conditional = |k: NodeId| self.is_conditional(k) && texts_in_cases(k);
            let plain = |&k: &NodeId| match self.kind(k) {
                NodeKind::Element => self.str(k) == "text" || conditional(k),
                _ => true,
            };
            let in_cases = held.clone().filter(|&&k| conditional(k)).count();
            if match several {
                true => bodies.is_empty() && in_cases < 2 || !held.clone().all(plain),
                false => bodies.is_empty(),
            } {
                continue;
            }
            out.push(AnswerWords {
                holder: n,
                whole: several.then_some((content, "text")),
                bodies,
            });
        }
        out
    }

    /// Whether child `k` of an answer or an award is no part of what it
    /// compares: its label or setup, or an input or what holds one.
    fn is_beside_content(&self, k: NodeId) -> bool {
        self.kind(k) == NodeKind::Element
            && (matches!(
                self.str(k),
                "setup" | "label" | "shortDescription" | "description"
            ) || self.has_an_input(k))
    }

    fn has_an_input(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Element
            && (ComponentType::from_tag(self.str(n)).is_some_and(|ty| ty.is_input())
                || self.children(n).iter().any(|&k| self.has_an_input(k)))
    }

    /// What answer or award `n` holds as what it compares.
    fn content_compared(&self, n: NodeId) -> Vec<NodeId> {
        (self.children(n).iter().copied())
            .filter(|&k| !self.is_space(k) && !self.is_beside_content(k))
            .collect()
    }

    /// The content of answer or award `n` of maths where that is several
    /// conditionals, each of whose cases is a part of one math, with any text
    /// and maths beside them.
    fn maths_of_cases(&self, n: NodeId) -> Option<Vec<NodeId>> {
        let content = self.content_compared(n);
        let conditional = |k: &&NodeId| self.is_conditional(**k);
        let part = |k: NodeId| match self.kind(k) {
            NodeKind::Text => !self.str(k).contains([',', ';']),
            NodeKind::Macro => true,
            NodeKind::Element => Values::of(self.str(k)) == Some(Values::Maths),
            NodeKind::Other => self.is_space(k),
        };
        let parts = |k: NodeId| match self.is_conditional(k) {
            true => (self.case_contents(k)).is_some_and(|bodies| {
                (bodies.iter()).all(|&b| self.children(b).iter().all(|&c| part(c)))
            }),
            false => part(k),
        };
        if content.iter().filter(conditional).count() < 2
            || !content.iter().all(|&k| parts(k))
            || self.compared_as(n, Values::Maths) != Some(Values::Maths)
        {
            return None;
        }
        let whole: Vec<NodeId> = (self.children(n).iter().copied())
            .filter(|&k| self.kind(k) != NodeKind::Other && !self.is_beside_content(k))
            .collect();
        Some(whole)
    }

    /// What holds the collection of maths of each case or option of the one
    /// conditional or select answer or award `n` of maths holds, and the text
    /// of each option, with the tag each is written in.
    fn maths_in_cases(&self, n: NodeId) -> Vec<(NodeId, &'static str)> {
        let [mut of] = self.content_compared(n)[..] else {
            return Vec::new();
        };
        if let Some(kids) = self.grouped_values(of) {
            let mut held = kids.into_iter().filter(|&k| !self.is_space(k));
            if let (Some(one), None) = (held.next(), held.next()) {
                of = one;
            }
        }
        let Some(bodies) = self.case_contents(of) else {
            return Vec::new();
        };
        if self.compared_as(n, Values::Maths) != Some(Values::Maths) {
            return Vec::new();
        }
        let named = self.named_elements();
        let several = |x: NodeId| match self.str(x) {
            "list" | "sequence" => {
                Values::typed(self.word(x, "type")) == Some(Values::Maths)
                    && (self.attr_peek(x, "type").is_none() || self.word(x, "type").is_some())
            }
            "repeat" | "repeatForSequence" => self.gives_values(x, &named) == Some(Values::Maths),
            _ => self.is_answer_list(x, &mut None) == Some(Values::Maths),
        };
        (bodies.into_iter())
            .filter_map(|body| {
                let held: Vec<NodeId> = (self.children(body).iter().copied())
                    .filter(|&k| !self.is_space(k))
                    .collect();
                let math = |k: &NodeId| match self.kind(*k) {
                    NodeKind::Text => !self.str(*k).contains([',', ';']),
                    NodeKind::Macro => true,
                    NodeKind::Element => Values::of(self.str(*k)) == Some(Values::Maths),
                    NodeKind::Other => false,
                };
                match held[..] {
                    [k] if self.kind(k) == NodeKind::Element && self.str(k) != "list" => {
                        several(k).then_some((body, "list"))
                    }
                    [k] if self.kind(k) == NodeKind::Macro && !self.is_function_macro(k) => {
                        (self.one_named(k, &named).is_some_and(several)).then_some((body, "list"))
                    }
                    _ => (self.str(of) == "select"
                        && held.iter().any(|&k| self.kind(k) == NodeKind::Text)
                        && held.iter().all(math))
                    .then_some((body, "math")),
                }
            })
            .collect()
    }

    /// What holds the words of each case or option of `n`, where each holds
    /// but words, references and texts; None for what has no cases, and where
    /// each holds texts alone.
    fn words_in_cases(&self, n: NodeId) -> Option<Vec<NodeId>> {
        let bodies = self.case_contents(n)?;
        let held = |c: NodeId| (self.children(c).iter().copied()).filter(|&k| !self.is_space(k));
        let words = |k: NodeId| self.kind(k) != NodeKind::Element || self.str(k) == "text";
        if !bodies.iter().all(|&body| held(body).all(words)) {
            return None;
        }
        let found: Vec<NodeId> = (bodies.into_iter())
            .filter(|&body| held(body).any(|k| self.kind(k) != NodeKind::Element))
            .collect();
        (!found.is_empty()).then_some(found)
    }

    /// What holds the content of each case or option of `n`, a conditional
    /// or a select of one with no attribute of its own; None for another.
    fn case_contents(&self, n: NodeId) -> Option<Vec<NodeId>> {
        let case = |k: &NodeId| {
            self.kind(*k) == NodeKind::Element && matches!(self.str(*k), "case" | "else" | "option")
        };
        if self.kind(n) != NodeKind::Element
            || !matches!(self.str(n), "conditionalContent" | "select")
            || self.attrs(n).any(|a| {
                let name = self.attr_name(a);
                !(name.eq_ignore_ascii_case("name")
                    || name.eq_ignore_ascii_case("condition")
                    || name.eq_ignore_ascii_case("numToSelect")
                        && self.word(n, "numToSelect") == Some("1"))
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
            found.push(body);
        }
        Some(found)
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
        let alone = (kids.iter()).filter(|&&k| !self.is_space(k)).count() == 1;
        let values = kids.iter().all(|&k| match self.kind(k) {
            NodeKind::Element => {
                matches!(
                    self.str(k),
                    "math" | "number" | "integer" | "text" | "boolean" | "evaluate"
                ) || alone
                    && (matches!(self.str(k), "list" | "sequence")
                        || self.case_contents(k).is_some() && !self.has_an_input(k))
                    || self.is_answer_list(k, &mut None) == Some(Values::Maths)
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

    /// The values component `n` gives: one, or those of a collection.
    fn given_by(&self, n: NodeId) -> Option<Values> {
        match self.str(n) {
            "evaluate" => Some(Values::Maths),
            "list" | "sequence" => match self.attr_peek(n, "type") {
                None => Some(Values::Maths),
                Some(_) => Values::typed(Some(self.word(n, "type")?)),
            },
            "sort" | "shuffle" => self.is_answer_list(n, &mut None),
            tag => Values::of(tag),
        }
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
                        NodeKind::Element => self.given_by(k)?,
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
                                self.given_by(self.one_named(k, named)?)?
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
        for a in found {
            if let Some((whole, tag)) = &a.whole {
                let first = whole[0];
                let tag = self.b.intern(tag);
                let made = self.b.element(tag, Vec::new(), whole);
                let made = self.wrote(made, first);
                let kids: Vec<NodeId> = (self.d.children(a.holder).iter())
                    .filter(|k| **k == first || !whole.contains(k))
                    .map(|&k| if k == first { made } else { k })
                    .collect();
                self.b.set_children(a.holder, &kids);
                continue;
            }
            for &(body, tag) in &a.bodies {
                let tag = self.b.intern(tag);
                let made = self.b.element(tag, Vec::new(), self.d.children(body));
                let made = self.wrote(made, body);
                self.b.set_children(body, &[made]);
            }
        }
    }
}
