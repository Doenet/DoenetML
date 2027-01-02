//! The conditionals written among a math's text
//! (`<math>2<conditionalContent>…</conditionalContent></math>`,
//! conditionalContent.in-math). The case shown is math text, read where the
//! conditional is written, so the math's whole text is parsed once per
//! case: the math is written again as one conditional, each case the whole
//! text with that case in its place (#3707, #4504). What a case holds may be
//! math itself (`<case condition="…"><number>1</number></case>`), and a
//! conditional of its own (#5626). In a `<text>`, whose pieces are joined as
//! they stand, a case that holds a value (`<number>1</number>`) is a
//! `<text>` of its own. What a `<boolean>` holds beside a conditional
//! (`<boolean><conditionalContent>…</conditionalContent> = 1</boolean>`) is
//! written so too, each case a `<boolean>` of the whole; where no case is
//! shown, a blank math is in its place, so a comparison is false. So is what
//! a `<when>` holds, whose conditional may be all of it
//! (`<when><conditionalContent condition="$b">$x = 1</conditionalContent></when>`),
//! and a `<group>` in either is what it holds (LISTS-2.4). The text of a
//! `<select>`'s options there is a condition where the select is all of it,
//! else a value of the type of what is beside it. The
//! formula of a `<function>` is math text too (`<function><conditionalContent
//! condition="$b">2x</conditionalContent>+3</function>`, #5205).

use super::choice_repeats::{Copier, Iteration};
use super::{Dast, NodeId, NodeKind};
use crate::components::{COMPARE_ATTRS, ComponentType, PropType, Settle, TextKind};

/// The most cases a math is written as: past it, it stays as it is.
const MAX_WRITTEN: usize = 32;

/// One case of the conditional a math is written as.
#[derive(Clone, Default)]
pub(super) struct MathCase {
    /// The conditions it shows under, all of them; none for the last.
    conditions: Vec<Vec<NodeId>>,
    /// The math's text in it.
    content: Vec<Piece>,
}

/// A piece of the text a case is.
#[derive(Clone, Copy)]
enum Piece {
    /// One written there.
    Written(NodeId),
    /// An empty value of this tag, where a conditional shows no case.
    Empty(&'static str),
}

/// What the text with conditionals in it is.
#[derive(Clone, Copy, PartialEq)]
enum Of {
    Math,
    /// A condition, which may hold texts and booleans too.
    Boolean,
}

/// How a math with conditionals in it is written again.
pub(super) enum MathCases {
    /// As one conditional of these cases.
    Written(Vec<MathCase>),
    /// Its one conditional stays, and what each of these holds, a case or
    /// the group in it, is a `<math>` of its own.
    Wrapped(Vec<NodeId>),
    /// A `<text>`: what each of these holds is a `<text>` of its own.
    Texts(Vec<NodeId>),
    /// A `<when>`: what each of these, an option of its select, holds is a
    /// component of this tag.
    Options(Vec<NodeId>, &'static str),
    /// A choice shown by itself, and read elsewhere.
    Kept(Kept),
}

/// A choice shown by itself, and read elsewhere: what its options or cases
/// hold stays as written, beside the one value of each that is read.
pub(super) struct Kept {
    pub(super) choice: NodeId,
    /// The options or cases with a value written.
    pub(super) bodies: Vec<NodeId>,
    /// The value's tag; of none, a `<math>` read as the math that reads it.
    pub(super) tag: Option<&'static str>,
    /// The references that read it as a text, which every option or case
    /// then holds too.
    pub(super) texts: Vec<NodeId>,
}

/// What an option or a case holds as a text is named, where a text reads it
/// and its value is another's.
const AS_TEXT: &str = "_asText";

/// The attributes that say how a math's text is read.
pub(crate) const READS: [&str; 5] = [
    "format",
    "splitSymbols",
    "functionSymbols",
    "referencesAreFunctionSymbols",
    "parseScientificNotation",
];

impl Dast {
    /// The maths with conditionals among what they hold, each with how it
    /// is written; not one that is a conditional alone whose cases are each
    /// one math as they are.
    pub(super) fn math_cases(&self) -> Vec<(NodeId, MathCases)> {
        NodeId::below(self.len())
            .filter(|&n| {
                self.kind(n) == NodeKind::Element
                    && self.children(n).iter().any(|&k| {
                        self.is_conditional(k)
                            || self.holds_a_condition(n)
                                && self.kind(k) == NodeKind::Element
                                && matches!(
                                    self.str(k),
                                    "group" | "select" | "repeat" | "repeatForSequence"
                                )
                    })
                    && ComponentType::from_tag(self.str(n)).is_some_and(|ty| {
                        matches!(ty.def().settle, Some(Settle::FromMathText(_)))
                            || PropType::Is(ty).is_number()
                            || matches!(self.str(n), "boolean" | "function" | "when")
                    })
            })
            .filter_map(|n| Some((n, self.cases_of_math(n)?)))
            .chain(self.text_cases())
            .chain(self.mixed_cases())
            .collect()
    }

    /// The texts holding a conditional with a value in a case, each with
    /// its conditionals' cases.
    fn text_cases(&self) -> impl Iterator<Item = (NodeId, MathCases)> {
        NodeId::below(self.len())
            .filter(|&n| self.kind(n) == NodeKind::Element && self.str(n) == "text")
            .filter_map(|n| {
                let mut bodies = Vec::new();
                self.text_bodies_in(n, &mut bodies);
                (!bodies.is_empty()).then_some((n, MathCases::Texts(bodies)))
            })
    }

    /// What each case of the conditionals in `n` holds that is to be a
    /// `<text>`, and of those in such a case in turn (#5626).
    fn text_bodies_in(&self, n: NodeId, out: &mut Vec<NodeId>) {
        for &k in self.children(n) {
            if !self.is_conditional(k) {
                continue;
            }
            let bodies = self.case_bodies(k);
            if self.are_texts_of_values(&bodies) {
                for &b in &bodies {
                    self.text_bodies_in(b, out);
                }
                out.extend(bodies);
            }
        }
    }

    /// Whether a case of `bodies` holds a value or another conditional, and
    /// all of them hold but those, text and references. One that holds a
    /// `<text>` alone is a text as it is.
    fn are_texts_of_values(&self, bodies: &[NodeId]) -> bool {
        let words = |k: NodeId| {
            self.str(k) == "text"
                && self.attrs(k).next().is_none()
                && (self.children(k).iter()).all(|&c| self.kind(c) == NodeKind::Text)
        };
        let value = |k: NodeId| {
            self.is_conditional(k)
                || ComponentType::from_tag(self.str(k)).is_some_and(|ty| {
                    !ty.is_input()
                        && matches!(
                            ty.text_kind(),
                            Some(TextKind::Math(..) | TextKind::Number(_) | TextKind::Text(_))
                        )
                })
        };
        let elements = |b: NodeId| {
            (self.children(b).iter().copied()).filter(|&k| self.kind(k) == NodeKind::Element)
        };
        let one_text = |b: NodeId| {
            let mut kids = (self.children(b).iter()).filter(|&&k| !self.shows_nothing(k));
            matches!((kids.next(), kids.next()), (Some(&k), None)
                if self.kind(k) == NodeKind::Element && self.str(k) == "text")
        };
        bodies.iter().any(|&b| elements(b).any(|k| !words(k)))
            && !bodies.iter().all(|&b| one_text(b))
            && bodies.iter().all(|&b| elements(b).all(value))
    }

    pub(super) fn is_conditional(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Element && self.str(n) == "conditionalContent"
    }

    pub(super) fn shows_nothing(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Text && self.str(n).trim().is_empty()
    }

    /// How math `n` is written; None where one of its conditionals can't be
    /// read here, or there is but one, nothing else, and each of its cases
    /// is one math.
    fn cases_of_math(&self, n: NodeId) -> Option<MathCases> {
        if self.holds_a_condition(n) {
            if let Some(options) = self.options_of_condition(n) {
                return Some(options);
            }
            // A `<boolean>`'s conditional alone gives its value as it is, and
            // a `<when>`'s does where no case holds text.
            let holds_text = |k: NodeId| {
                (self.case_bodies(k).iter().flat_map(|&b| self.children(b))).any(|&c| {
                    self.kind(c) == NodeKind::Text && !self.shows_nothing(c)
                        || self.is_conditional(c)
                })
            };
            let beside = (self.children(n).iter()).any(|&k| {
                !self.shows_nothing(k)
                    && (!self.is_conditional(k) || self.str(n) == "when" && holds_text(k))
            });
            // What is marked a response is one, in one place.
            if self.str(n) == "when" && self.holds_a_marked_response(n) {
                return None;
            }
            return (beside.then(|| self.cases_among(self.children(n), Of::Boolean))?)
                .map(MathCases::Written);
        }
        let kids = self.children(n);
        // A function's conditional alone gives its functions whole (#5205);
        // beside other text it is the formula's.
        if self.str(n) == "function" && kids.iter().filter(|&&k| !self.shows_nothing(k)).count() < 2
        {
            return None;
        }
        let mut shown = kids.iter().filter(|&&k| !self.shows_nothing(k));
        if let (Some(&only), None) = (shown.next(), shown.next()) {
            let bodies = self.case_bodies(only);
            if !bodies.iter().any(|&b| self.holds_conditional(b)) {
                // A list in one case and a math in another: each is read as
                // it would be alone in the math (#3796).
                let all_lists = bodies.iter().all(|&b| self.holds_a_list_alone(b));
                let several: Vec<NodeId> = (bodies.into_iter())
                    .filter(|&b| {
                        self.several_with_an_element(self.children(b))
                            || !all_lists && self.holds_a_list_alone(b)
                    })
                    .collect();
                return (!several.is_empty()).then_some(MathCases::Wrapped(several));
            }
        }
        self.cases_among(kids, Of::Math).map(MathCases::Written)
    }

    /// Whether element `n` holds a condition.
    fn holds_a_condition(&self, n: NodeId) -> bool {
        matches!(self.str(n), "boolean" | "when")
    }

    /// Whether node `k` is what the parser writes of a repeat's settings.
    fn is_repeat_setup(&self, k: NodeId) -> bool {
        self.kind(k) == NodeKind::Element && self.str(k) == "_repeatSetup"
    }

    fn holds_a_marked_response(&self, n: NodeId) -> bool {
        (self.children(n).iter()).any(|&k| {
            self.kind(k) == NodeKind::Element
                && (self.attr_peek(k, "isResponse").is_some() || self.holds_a_marked_response(k))
        })
    }

    /// What holds the text of each option of the one select in `<when>` `n`,
    /// and what each is written in; None where there is none, or the type
    /// of value it is isn't said by what is beside it.
    fn options_of_condition(&self, n: NodeId) -> Option<MathCases> {
        let kids = self.children(n).iter().copied();
        let held: Vec<NodeId> = kids.filter(|&k| !self.shows_nothing(k)).collect();
        // A repeat alone, each iteration a condition.
        if let [repeat] = held[..]
            && self.str(n) == "when"
            && matches!(self.str(repeat), "repeat" | "repeatForSequence")
        {
            let of = self.children(repeat).iter().copied();
            let of: Vec<NodeId> = of.filter(|&k| !self.is_repeat_setup(k)).collect();
            return ((of.iter())
                .any(|&k| self.kind(k) == NodeKind::Text && !self.shows_nothing(k))
                && of.iter().all(|&k| {
                    self.kind(k) != NodeKind::Element
                        || matches!(
                            self.str(k),
                            "math" | "number" | "integer" | "text" | "boolean"
                        )
                })
                && !self.holds_a_marked_response(n))
            .then(|| MathCases::Options(vec![repeat], "boolean"));
        }
        let is_select = |k: NodeId| self.kind(k) == NodeKind::Element && self.str(k) == "select";
        let mut selects = held.iter().copied().filter(|&k| is_select(k));
        let (Some(select), None) = (selects.next(), selects.next()) else {
            return None;
        };
        if self.str(n) != "when"
            || self.holds_a_marked_response(n)
            || self
                .attrs(select)
                .any(|a| !self.attr_name(a).eq_ignore_ascii_case("name"))
        {
            return None;
        }
        let tag = match held.len() {
            1 => "boolean",
            _ => {
                let mut texts = None;
                for &k in &held {
                    let text = match self.kind(k) {
                        NodeKind::Macro => {
                            let &[name] = self.macro_path(k) else {
                                return None;
                            };
                            let name = self.strings.get(name).trim();
                            let named = NodeId::below(self.len()).find(|&x| {
                                self.kind(x) == NodeKind::Element
                                    && self.written_name(x) == Some(name)
                            })?;
                            match self.str(named) {
                                "math" | "number" | "integer" | "mathInput" => false,
                                "text" | "textInput" => true,
                                _ => return None,
                            }
                        }
                        NodeKind::Element if k != select => match self.str(k) {
                            "math" | "number" | "integer" => false,
                            "text" => true,
                            _ => return None,
                        },
                        _ => continue,
                    };
                    if texts.is_some_and(|t| t != text) {
                        return None;
                    }
                    texts = Some(text);
                }
                match texts? {
                    true => "text",
                    false => "math",
                }
            }
        };
        let options: Vec<NodeId> = (self.children(select).iter().copied())
            .filter(|&k| !self.shows_nothing(k))
            .collect();
        if !(options.iter()).all(|&o| self.kind(o) == NodeKind::Element && self.str(o) == "option")
        {
            return None;
        }
        let bodies: Vec<NodeId> = (options.iter())
            .map(|&o| self.case_body(o))
            .filter(|&b| {
                (self.children(b).iter())
                    .any(|&k| self.kind(k) == NodeKind::Text && !self.shows_nothing(k))
            })
            .collect();
        let written = (bodies.iter().flat_map(|&b| self.children(b))).all(|&k| {
            self.kind(k) != NodeKind::Element
                || matches!(
                    self.str(k),
                    "math" | "number" | "integer" | "text" | "boolean"
                )
        });
        (!bodies.is_empty() && written).then_some(MathCases::Options(bodies, tag))
    }

    /// What holds the content of each case of conditional `n`: the case, or
    /// the group the parser makes of its content.
    pub(super) fn case_bodies(&self, n: NodeId) -> Vec<NodeId> {
        let is_case = |&k: &NodeId| {
            self.kind(k) == NodeKind::Element && matches!(self.str(k), "case" | "else")
        };
        let kids = self.children(n);
        match kids.iter().any(is_case) {
            true => (kids.iter().copied().filter(|k| is_case(k)))
                .map(|k| self.case_body(k))
                .collect(),
            false => vec![self.case_body(n)],
        }
    }

    /// Whether a case of conditional `n` is shown whatever its conditions.
    fn has_an_else(&self, n: NodeId) -> bool {
        self.attr_peek(n, "condition").is_none()
            && (self.children(n).iter()).any(|&k| {
                self.kind(k) == NodeKind::Element
                    && (self.str(k) == "else"
                        || self.str(k) == "case" && self.attr_peek(k, "condition").is_none())
            })
    }

    pub(super) fn case_body(&self, n: NodeId) -> NodeId {
        match self.children(n) {
            &[group]
                if self.kind(group) == NodeKind::Element
                    && self.str(group) == "group"
                    && self
                        .attrs(group)
                        .all(|a| self.attr_name(a) == "_madeBySugar") =>
            {
                self.case_body(group)
            }
            _ => n,
        }
    }

    fn holds_conditional(&self, n: NodeId) -> bool {
        self.children(n).iter().any(|&k| self.is_conditional(k))
    }

    /// Whether `nodes` are math of more than one piece, an element of math
    /// among them.
    fn several_with_an_element(&self, nodes: &[NodeId]) -> bool {
        nodes.iter().filter(|&&k| !self.shows_nothing(k)).count() > 1
            && nodes.iter().any(|&k| self.kind(k) == NodeKind::Element)
            && nodes.iter().all(|&k| match self.kind(k) {
                NodeKind::Text | NodeKind::Macro => true,
                NodeKind::Element => self.is_math_element(k),
                NodeKind::Other => false,
            })
    }

    /// Whether element `n` is a value a math reads where it is written, no
    /// input: in brackets a list is its items (LISTS-2.9).
    fn is_math_element(&self, n: NodeId) -> bool {
        self.str(n) == "evaluate"
            || self.is_list_of_math(n)
            || ComponentType::from_tag(self.str(n)).is_some_and(|ty| {
                !ty.is_input()
                    && matches!(
                        ty.text_kind(),
                        Some(TextKind::Math(..) | TextKind::Number(_))
                    )
            })
    }

    /// Whether `n` is a list written out, whose items are math.
    fn is_list_of_math(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Element
            && match self.str(n) {
                "mathList" | "numberList" => true,
                "list" => self.attrs(n).next().is_none(),
                _ => false,
            }
    }

    /// Whether what `body` holds is one such list alone.
    fn holds_a_list_alone(&self, body: NodeId) -> bool {
        let mut shown = (self.children(body).iter()).filter(|&&k| !self.shows_nothing(k));
        matches!((shown.next(), shown.next()), (Some(&k), None) if self.is_list_of_math(k))
    }

    /// Whether element `n` can be written in several cases, each the same:
    /// a value with no name in it that anything uses, and no choice, whose
    /// draws would differ.
    fn can_be_copied(&self, n: NodeId, of: Of) -> bool {
        !self.is_named_somewhere(n)
            && (self.is_math_element(n)
                || of == Of::Boolean && matches!(self.str(n), "text" | "boolean"))
            && !(self.str(n).starts_with("select") || self.str(n).starts_with("sample"))
            && (self.children(n).iter())
                .all(|&k| self.kind(k) != NodeKind::Element || self.can_be_copied(k, of))
    }

    /// Whether element `n` has a name that a reference in the document may
    /// use, at any place of its path: written in several cases, it would be
    /// of none of them. A name nothing uses says nothing.
    fn is_named_somewhere(&self, n: NodeId) -> bool {
        let Some(a) = self.attr_peek(n, "name") else {
            return false;
        };
        let &[text] = self.attr_children(a) else {
            return true;
        };
        if self.kind(text) != NodeKind::Text {
            return true;
        }
        let name = self.str(text).trim();
        NodeId::below(self.len()).any(|m| {
            self.kind(m) == NodeKind::Macro
                && (self.macro_path(m).iter()).any(|&part| self.strings.get(part).trim() == name)
        })
    }

    /// The cases `kids`, a math's content, are written as.
    fn cases_among(&self, kids: &[NodeId], of: Of) -> Option<Vec<MathCase>> {
        let mut cases = vec![MathCase::default()];
        // Whether the last piece is a conditional's.
        let mut after_one = false;
        for (i, &k) in kids.iter().enumerate() {
            let beside_one = after_one;
            after_one = self.is_conditional(k) || after_one && self.shows_nothing(k);
            match self.kind(k) {
                NodeKind::Text | NodeKind::Macro => {
                    cases
                        .iter_mut()
                        .for_each(|c| c.content.push(Piece::Written(k)));
                }
                NodeKind::Element if self.is_conditional(k) => {
                    let mut shown = self.shown_cases(k, of)?;
                    if of == Of::Boolean
                        && self.is_an_operand_of_logic(kids, i)
                        && let Some([Piece::Empty(tag)]) =
                            shown.last_mut().map(|c| &mut c.content[..])
                    {
                        *tag = "boolean";
                    }
                    if cases.len() * shown.len() > MAX_WRITTEN {
                        return None;
                    }
                    cases = match beside_one {
                        true => self.with_each_beside(&cases, &shown),
                        false => with_each(&cases, &shown),
                    };
                }
                NodeKind::Element
                    if of == Of::Boolean
                        && self.str(k) == "group"
                        && self.attrs(k).all(|a| {
                            let name = self.attr_name(a);
                            name.eq_ignore_ascii_case("hide")
                                || name.eq_ignore_ascii_case("name") && !self.is_named_somewhere(k)
                        }) =>
                {
                    let held = self.cases_among(self.children(k), of)?;
                    if cases.len() * held.len() > MAX_WRITTEN {
                        return None;
                    }
                    cases = with_each(&cases, &held);
                }
                NodeKind::Element if self.can_be_copied(k, of) => {
                    cases
                        .iter_mut()
                        .for_each(|c| c.content.push(Piece::Written(k)));
                }
                _ => return None,
            }
        }
        Some(cases)
    }

    /// Whether `kids[i]` is a whole operand of `and`, `or`, `xor` or `not`:
    /// a condition itself, whatever a reference in it names.
    fn is_an_operand_of_logic(&self, kids: &[NodeId], i: usize) -> bool {
        let word = |k: Option<&NodeId>, last: bool| {
            let Some(&k) = k else { return Some("") };
            let mut words = (self.kind(k) == NodeKind::Text)
                .then(|| self.str(k))?
                .split_whitespace();
            Some(
                (if last {
                    words.next_back()
                } else {
                    words.next()
                })
                .unwrap_or(""),
            )
        };
        let joins = |w: &str| {
            ["and", "or", "xor", "&", "|", "&&", "||"]
                .iter()
                .any(|j| w.eq_ignore_ascii_case(j))
        };
        let (Some(before), Some(after)) = (
            word(i.checked_sub(1).map(|i| &kids[i]), true),
            word(kids.get(i + 1), false),
        ) else {
            return false;
        };
        let (left, right) = (
            joins(before) || before.eq_ignore_ascii_case("not"),
            joins(after),
        );
        (left || right)
            && (left || before.is_empty() || before.ends_with('('))
            && (right || after.is_empty() || after.starts_with(')'))
    }

    /// Each of `cases`, which end in what a conditional shows, with each of
    /// `then`, what one beside it does: a blank, which one that shows nothing
    /// is, only where neither shows more.
    fn with_each_beside(&self, cases: &[MathCase], then: &[MathCase]) -> Vec<MathCase> {
        let mut out = Vec::new();
        for c in cases {
            let last = (c.content.iter())
                .rposition(|p| !matches!(*p, Piece::Written(k) if self.shows_nothing(k)));
            let blank = last.filter(|&i| matches!(c.content[i], Piece::Empty(_)));
            for t in then {
                let (mut c, mut t) = (c.clone(), t.clone());
                if matches!(t.content[..], [Piece::Empty(_)]) {
                    t.content.clear();
                } else if let Some(blank) = blank {
                    c.content.remove(blank);
                }
                out.extend(with_each(&[c], &[t]));
            }
        }
        out
    }

    /// What conditional `n` shows, case by case and the last with no
    /// condition, when each case is math that can be copied and it has no
    /// name that anything uses, nor another attribute; None for any other.
    fn shown_cases(&self, n: NodeId, of: Of) -> Option<Vec<MathCase>> {
        let mut cases = Vec::new();
        if let Some(condition) = self.sole_condition(n)? {
            // `<conditionalContent condition="…">…</conditionalContent>`.
            cases.extend(self.cases_under(Some(condition), n, of)?);
        } else {
            for &k in self.children(n) {
                if self.shows_nothing(k) {
                    continue;
                }
                // Nothing after an `<else>`.
                let after = (cases.last()).is_some_and(|c: &MathCase| c.conditions.is_empty());
                if after || self.kind(k) != NodeKind::Element {
                    return None;
                }
                let condition = self.sole_condition(k)?;
                if !matches!((self.str(k), &condition), ("case", _) | ("else", None)) {
                    return None;
                }
                cases.extend(self.cases_under(condition, k, of)?);
            }
        }
        if !cases.last()?.conditions.is_empty() {
            let empty = (of == Of::Boolean).then(|| Piece::Empty(self.empty_like(&cases)));
            cases.push(MathCase {
                content: empty.into_iter().collect(),
                ..MathCase::default()
            });
        }
        Some(cases)
    }

    /// The tag of the empty value that stands in a condition for a
    /// conditional of `cases` that shows none: of their type, so what
    /// compares or joins them is false as it is, not a type mix.
    fn empty_like(&self, cases: &[MathCase]) -> &'static str {
        let holds = |tag: &str| {
            cases.iter().flat_map(|c| &c.content).any(|p| match *p {
                Piece::Written(k) if self.kind(k) == NodeKind::Element => self.str(k) == tag,
                Piece::Written(k) if self.kind(k) == NodeKind::Text && tag == "boolean" => {
                    let text = self.str(k).trim();
                    matches!(text, "true" | "false")
                        || text.contains(['=', '<', '>'])
                        || (text.split_whitespace()).any(|w| matches!(w, "and" | "or" | "not"))
                }
                _ => false,
            })
        };
        match () {
            () if holds("boolean") => "boolean",
            () if holds("text") => "text",
            () => "math",
        }
    }

    /// The condition element `n` writes, none where it writes no attribute;
    /// None where it writes another.
    fn sole_condition(&self, n: NodeId) -> Option<Option<Vec<NodeId>>> {
        let mut condition = None;
        for a in self.attrs(n) {
            match self.attr_name(a) {
                "_madeBySugar" => {}
                name if name.eq_ignore_ascii_case("name") && !self.is_named_somewhere(n) => {}
                name if name.eq_ignore_ascii_case("condition") => {
                    let written = self.attr_children(a);
                    if written.iter().all(|&k| self.shows_nothing(k)) {
                        return None;
                    }
                    self.attr(n, name);
                    condition = Some(written.to_vec());
                }
                _ => return None,
            }
        }
        Some(condition)
    }

    /// The cases what element `n` holds is written as, each under
    /// `condition` too.
    fn cases_under(
        &self,
        condition: Option<Vec<NodeId>>,
        n: NodeId,
        of: Of,
    ) -> Option<Vec<MathCase>> {
        let mut cases = self.cases_among(self.children(self.case_body(n)), of)?;
        if let Some(condition) = condition {
            for c in &mut cases {
                c.conditions.insert(0, condition.clone());
            }
        }
        Some(cases)
    }
}

/// Each of `cases` with each of `then` after it, in order: the first whose
/// conditions all hold has the first case that holds of each conditional.
fn with_each(cases: &[MathCase], then: &[MathCase]) -> Vec<MathCase> {
    (cases.iter())
        .flat_map(|c| {
            then.iter().map(|s| {
                let mut c = c.clone();
                c.conditions.extend(s.conditions.iter().cloned());
                c.content.extend(&s.content);
                c
            })
        })
        .collect()
}

impl Copier<'_> {
    /// Writes math `n` as `cases` say.
    pub(super) fn math_with_cases(&mut self, n: NodeId, cases: &MathCases) {
        match cases {
            MathCases::Written(cases) => self.math_of_cases(n, cases),
            MathCases::Wrapped(bodies) => {
                for &body in bodies {
                    let kids = self.d.children(body).to_vec();
                    let math = self.math_reading_as(n, &kids, body);
                    self.b.set_children(body, &[math]);
                }
            }
            MathCases::Kept(kept) => self.kept_beside(n, kept),
            MathCases::Texts(bodies) => self.each_in(bodies, "text"),
            MathCases::Options(bodies, tag) => self.each_in(bodies, tag),
        }
    }

    /// Writes the values of `kept`, which element `n` reads.
    fn kept_beside(&mut self, n: NodeId, kept: &Kept) {
        let d = self.d;
        for &body in &kept.bodies {
            let kids = self.value_beside(n, kept, d.children(body), body);
            self.b.set_children(body, &kids);
        }
        if kept.texts.is_empty() {
            return;
        }
        let as_text = self.b.intern(AS_TEXT);
        for &m in &kept.texts {
            self.b.lengthen_path(m, &[as_text]);
        }
        // While no case is shown, its text is empty, as what it shows is.
        let of = kept.choice;
        if !d.is_conditional(of) || d.has_an_else(of) {
            return;
        }
        let held = self.value_beside(n, kept, &[], of);
        let other = self.b.intern("else");
        let other = self.b.element(other, Vec::new(), &held);
        let other = self.wrote(other, of);
        let condition = (d.attrs(of)).find(|&a| d.attr_name(a).eq_ignore_ascii_case("condition"));
        let kids = self.b.dast.children(of).to_vec();
        let Some(condition) = condition else {
            self.b.set_children(of, &[&kids[..], &[other]].concat());
            return;
        };
        // What the conditional itself holds is its one case's.
        let attr = |a| (d.attr_name_id(a), d.attr_children(a).to_vec());
        let case = self.b.intern("case");
        let case = self.b.element(case, vec![attr(condition)], &kids);
        let case = self.wrote(case, of);
        let attrs = (d.attrs(of))
            .filter(|&a| a != condition)
            .map(attr)
            .collect();
        self.b.set_attrs(of, attrs);
        self.b.set_children(of, &[case, other]);
    }

    /// `kids`, what option or case `of` holds, beside the value of them that
    /// `n` reads.
    fn value_beside(&mut self, n: NodeId, kept: &Kept, kids: &[NodeId], of: NodeId) -> Vec<NodeId> {
        let (kids, setup) = self.parts_beside(kids, of, !kept.texts.is_empty());
        let value = match kept.tag {
            None => self.math_reading_as(n, &kids, of),
            Some(tag) => {
                let tag = self.b.intern(tag);
                let made = self.b.element(tag, Vec::new(), &kids);
                self.wrote(made, of)
            }
        };
        setup.into_iter().chain([value]).collect()
    }

    /// Writes what each of `bodies` holds in a component of tag `tag`.
    fn each_in(&mut self, bodies: &[NodeId], tag: &str) {
        let tag = self.b.intern(tag);
        for &body in bodies {
            let (mut kept, held): (Vec<NodeId>, Vec<NodeId>) =
                (self.d.children(body).iter()).partition(|&&k| self.d.is_repeat_setup(k));
            let made = self.b.element(tag, Vec::new(), &held);
            kept.push(self.wrote(made, body));
            self.b.set_children(body, &kept);
        }
    }

    /// `kids`, what option or case `of` holds, as the one value written of
    /// them reads them, and a setup of them as written, in a `<_parts>`: what
    /// is shown, and what a collect gathers, whatever reads the value. Each
    /// component there is referred to in the value. No setup where it
    /// holds no text, unless it is read `as_text` too: the setup then
    /// holds that text, named [`AS_TEXT`].
    fn parts_beside(
        &mut self,
        kids: &[NodeId],
        of: NodeId,
        as_text: bool,
    ) -> (Vec<NodeId>, Option<NodeId>) {
        let d = self.d;
        let words = |&k: &NodeId| d.kind(k) == NodeKind::Text && !d.shows_nothing(k);
        if !as_text && !kids.iter().any(words) {
            return (kids.to_vec(), None);
        }
        let mut parts = Vec::with_capacity(kids.len());
        let mut read = Vec::with_capacity(kids.len());
        let mut text = Vec::new();
        for &k in kids {
            if d.kind(k) != NodeKind::Element {
                parts.push(self.node(k, &Iteration::NONE, true));
                if as_text {
                    text.push(self.node(k, &Iteration::NONE, true));
                }
                read.push(k);
                continue;
            }
            let (name, part) = match d.written_name(k) {
                Some(name) => (self.b.intern(name), k),
                None => {
                    let name = self.b.intern(&format!("_part{}", k.get()));
                    let value = self.b.leaf(NodeKind::Text, name);
                    let value = self.wrote(value, k);
                    let key = self.b.intern("name");
                    let attrs = self.attrs_and(k, (key, vec![value]));
                    let named = self.b.element(d.str_id(k), attrs, d.children(k));
                    (name, self.wrote(named, k))
                }
            };
            parts.push(part);
            for to in std::iter::once(&mut read).chain(as_text.then_some(&mut text)) {
                let reference = self.b.macro_(vec![(name, Vec::new())]);
                to.push(self.wrote(reference, k));
            }
        }
        let tag = self.b.intern("_parts");
        let parts = self.b.element(tag, Vec::new(), &parts);
        let mut held = vec![self.wrote(parts, of)];
        if as_text {
            let (tag, name) = (self.b.intern("text"), self.b.intern("name"));
            let named = self.text(AS_TEXT, of);
            let text = self.b.element(tag, vec![(name, vec![named])], &text);
            held.push(self.wrote(text, of));
        }
        let tag = self.b.intern("setup");
        let setup = self.b.element(tag, Vec::new(), &held);
        (read, Some(self.wrote(setup, of)))
    }

    /// A `<math>` of `kids`, read as math `n` reads its text, written for
    /// `of`; a `<boolean>` that compares as `n` does where `n` is one.
    fn math_reading_as(&mut self, n: NodeId, kids: &[NodeId], of: NodeId) -> NodeId {
        let d = self.d;
        let (tag, read) = match d.str(n) {
            "boolean" | "when" => ("boolean", COMPARE_ATTRS),
            _ => ("math", &READS[..]),
        };
        let attrs = (d.attrs(n))
            .filter(|&a| (read.iter()).any(|name| d.attr_name(a).eq_ignore_ascii_case(name)))
            .map(|a| {
                let written = (d.attr_children(a).iter())
                    .map(|&k| self.node(k, &Iteration::NONE, true))
                    .collect();
                (d.attr_name_id(a), written)
            })
            .collect();
        let tag = self.b.intern(tag);
        let math = self.b.element(tag, attrs, kids);
        self.wrote(math, of)
    }

    /// Writes math `n` as one conditional of `cases`.
    fn math_of_cases(&mut self, n: NodeId, cases: &[MathCase]) {
        let again = Iteration::NONE;
        // Groups alone, each what it holds.
        if let [only] = cases
            && only.conditions.is_empty()
        {
            let kids: Vec<NodeId> = (only.content.iter())
                .filter_map(|p| match *p {
                    Piece::Written(k) => Some(k),
                    Piece::Empty(_) => None,
                })
                .collect();
            self.b.set_children(n, &kids);
            return;
        }
        let of = (self.d.children(n).iter().copied())
            .find(|&k| self.d.is_conditional(k))
            .unwrap_or(n);
        let (case, condition) = (self.b.intern("case"), self.b.intern("condition"));
        let kids: Vec<NodeId> = (cases.iter())
            .map(|c| {
                let several = c.conditions.len() > 1;
                let mut held = Vec::new();
                for (i, written) in c.conditions.iter().enumerate() {
                    if several {
                        held.push(self.text(if i == 0 { "(" } else { ") and (" }, of));
                    }
                    held.extend(written.iter().map(|&k| self.node(k, &again, true)));
                }
                if several {
                    held.push(self.text(")", of));
                }
                let written: Vec<NodeId> = (c.content.iter())
                    .filter_map(|p| match *p {
                        Piece::Written(k) => Some(k),
                        Piece::Empty(_) => None,
                    })
                    .collect();
                let whole = self.d.holds_a_condition(n) || self.d.several_with_an_element(&written);
                let mut content: Vec<NodeId> = (c.content.iter())
                    .map(|p| match *p {
                        Piece::Written(k) => self.node(k, &again, false),
                        Piece::Empty(tag) => {
                            let tag = self.b.intern(tag);
                            let empty = self.b.element(tag, Vec::new(), &[]);
                            self.wrote(empty, of)
                        }
                    })
                    .collect();
                if whole {
                    content = vec![self.math_reading_as(n, &content, of)];
                }
                let attrs = match held.is_empty() {
                    true => Vec::new(),
                    false => vec![(condition, held)],
                };
                let written = self.b.element(case, attrs, &content);
                self.wrote(written, of)
            })
            .collect();
        let tag = self.b.intern("conditionalContent");
        let written = self.b.element(tag, Vec::new(), &kids);
        let written = self.wrote(written, of);
        self.b.set_children(n, &[written]);
    }

    /// The text `s`, written for `of`.
    pub(super) fn text(&mut self, s: &str, of: NodeId) -> NodeId {
        let s = self.b.intern(s);
        let leaf = self.b.leaf(NodeKind::Text, s);
        self.wrote(leaf, of)
    }
}
