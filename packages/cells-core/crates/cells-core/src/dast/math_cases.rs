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
//! shown, a blank math is in its place, so a comparison is false. The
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
}

/// The attributes that say how a math's text is read.
const READS: [&str; 5] = [
    "format",
    "splitSymbols",
    "functionSymbols",
    "referencesAreFunctionSymbols",
    "parseScientificNotation",
];

impl Dast {
    /// Whether [`Dast::write_choice_repeats`] writes a math with cases again.
    pub(crate) fn has_math_cases(&self) -> bool {
        !self.math_cases().is_empty()
    }

    /// The maths with conditionals among what they hold, each with how it
    /// is written; not one that is a conditional alone whose cases are each
    /// one math as they are.
    pub(super) fn math_cases(&self) -> Vec<(NodeId, MathCases)> {
        NodeId::below(self.len())
            .filter(|&n| {
                self.kind(n) == NodeKind::Element
                    && self.children(n).iter().any(|&k| self.is_conditional(k))
                    && ComponentType::from_tag(self.str(n)).is_some_and(|ty| {
                        matches!(ty.def().settle, Some(Settle::FromMathText(_)))
                            || PropType::Is(ty).is_number()
                            || matches!(self.str(n), "boolean" | "function")
                    })
            })
            .filter_map(|n| Some((n, self.cases_of_math(n)?)))
            .chain(self.text_cases())
            .collect()
    }

    /// The texts holding a conditional with a value in a case, each with
    /// its conditionals' cases.
    fn text_cases(&self) -> impl Iterator<Item = (NodeId, MathCases)> {
        NodeId::below(self.len())
            .filter(|&n| self.kind(n) == NodeKind::Element && self.str(n) == "text")
            .filter_map(|n| {
                let bodies: Vec<NodeId> = (self.children(n).iter())
                    .filter(|&&k| self.is_conditional(k))
                    .map(|&k| self.case_bodies(k))
                    .filter(|bodies| self.are_texts_of_values(bodies))
                    .flatten()
                    .collect();
                (!bodies.is_empty()).then_some((n, MathCases::Texts(bodies)))
            })
    }

    /// Whether a case of `bodies` holds a value, and all of them hold but
    /// values, text and references. One that holds a `<text>` alone is a
    /// text as it is.
    fn are_texts_of_values(&self, bodies: &[NodeId]) -> bool {
        let words = |k: NodeId| {
            self.str(k) == "text"
                && self.attrs(k).next().is_none()
                && (self.children(k).iter()).all(|&c| self.kind(c) == NodeKind::Text)
        };
        let value = |k: NodeId| {
            ComponentType::from_tag(self.str(k)).is_some_and(|ty| {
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
        if self.str(n) == "boolean" {
            // A conditional alone gives its value as it is.
            let beside = (self.children(n).iter())
                .any(|&k| !self.shows_nothing(k) && !self.is_conditional(k));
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
                let several: Vec<NodeId> = (bodies.into_iter())
                    .filter(|&b| self.several_with_an_element(self.children(b)))
                    .collect();
                return (!several.is_empty()).then_some(MathCases::Wrapped(several));
            }
        }
        self.cases_among(kids, Of::Math).map(MathCases::Written)
    }

    /// What holds the content of each case of conditional `n`: the case, or
    /// the group the parser makes of its content.
    fn case_bodies(&self, n: NodeId) -> Vec<NodeId> {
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

    fn case_body(&self, n: NodeId) -> NodeId {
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
    /// input.
    fn is_math_element(&self, n: NodeId) -> bool {
        self.str(n) == "evaluate"
            || ComponentType::from_tag(self.str(n)).is_some_and(|ty| {
                !ty.is_input()
                    && matches!(
                        ty.text_kind(),
                        Some(TextKind::Math(..) | TextKind::Number(_))
                    )
            })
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
        for &k in kids {
            match self.kind(k) {
                NodeKind::Text | NodeKind::Macro => {
                    cases
                        .iter_mut()
                        .for_each(|c| c.content.push(Piece::Written(k)));
                }
                NodeKind::Element if self.is_conditional(k) => {
                    let shown = self.shown_cases(k, of)?;
                    if cases.len() * shown.len() > MAX_WRITTEN {
                        return None;
                    }
                    // In order: the first whose conditions all hold has the
                    // first case that holds of each conditional.
                    cases = (cases.iter())
                        .flat_map(|c| {
                            shown.iter().map(|s| {
                                let mut c = c.clone();
                                c.conditions.extend(s.conditions.iter().cloned());
                                c.content.extend(&s.content);
                                c
                            })
                        })
                        .collect();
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
                    matches!(self.str(k).trim(), "true" | "false")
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
            MathCases::Texts(bodies) => {
                let tag = self.b.intern("text");
                for &body in bodies {
                    let kids = self.d.children(body).to_vec();
                    let text = self.b.element(tag, Vec::new(), &kids);
                    let text = self.wrote(text, body);
                    self.b.set_children(body, &[text]);
                }
            }
        }
    }

    /// A `<math>` of `kids`, read as math `n` reads its text, written for
    /// `of`; a `<boolean>` that compares as `n` does where `n` is one.
    fn math_reading_as(&mut self, n: NodeId, kids: &[NodeId], of: NodeId) -> NodeId {
        let d = self.d;
        let (tag, read) = match d.str(n) {
            "boolean" => ("boolean", COMPARE_ATTRS),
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
                let whole = self.d.str(n) == "boolean" || self.d.several_with_an_element(&written);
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
