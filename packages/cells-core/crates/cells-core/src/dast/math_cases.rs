//! The conditionals written among a math's text
//! (`<math>2<conditionalContent>…</conditionalContent></math>`,
//! conditionalContent.in-math). The case shown is math text, read where the
//! conditional is written, so the math's whole text is parsed once per
//! case: the math is written again as one conditional, each case the whole
//! text with that case in its place (#3707, #4504).

use super::choice_repeats::{Copier, Iteration};
use super::{Dast, NodeId, NodeKind};
use crate::components::{ComponentType, PropType, Settle};

/// The most cases a math is written as: past it, it stays as it is.
const MAX_WRITTEN: usize = 32;

/// One case of the conditional a math is written as.
#[derive(Clone, Default)]
pub(super) struct MathCase {
    /// The conditions it shows under, all of them; none for the last.
    conditions: Vec<Vec<NodeId>>,
    /// The math's text in it.
    content: Vec<NodeId>,
}

impl Dast {
    /// Whether [`Dast::write_choice_repeats`] writes a math with cases again.
    pub(crate) fn has_math_cases(&self) -> bool {
        !self.math_cases().is_empty()
    }

    /// The maths of text and references with conditionals among them, each
    /// with the cases it is written as; not one that is a conditional
    /// alone, whose cases are maths as they are.
    pub(super) fn math_cases(&self) -> Vec<(NodeId, Vec<MathCase>)> {
        NodeId::below(self.len())
            .filter(|&n| {
                self.kind(n) == NodeKind::Element
                    && self.children(n).iter().any(|&k| self.is_conditional(k))
                    && ComponentType::from_tag(self.str(n)).is_some_and(|ty| {
                        matches!(ty.def().settle, Some(Settle::FromMathText(_)))
                            || PropType::Is(ty).is_number()
                    })
            })
            .filter_map(|n| Some((n, self.cases_of_math(n)?)))
            .collect()
    }

    fn is_conditional(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Element && self.str(n) == "conditionalContent"
    }

    fn shows_nothing(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Text && self.str(n).trim().is_empty()
    }

    /// The cases math `n` is written as; None where one of its conditionals
    /// can't be read here, or there is but one and nothing else.
    fn cases_of_math(&self, n: NodeId) -> Option<Vec<MathCase>> {
        let kids = self.children(n);
        if kids.iter().filter(|&&k| !self.shows_nothing(k)).count() < 2 {
            return None;
        }
        let mut cases = vec![MathCase::default()];
        for &k in kids {
            match self.kind(k) {
                NodeKind::Text | NodeKind::Macro => {
                    cases.iter_mut().for_each(|c| c.content.push(k));
                }
                NodeKind::Element if self.is_conditional(k) => {
                    let shown = self.text_cases(k)?;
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
                _ => return None,
            }
        }
        Some(cases)
    }

    /// What conditional `n` shows, case by case and the last with no
    /// condition, when each case is text and references and it has no name
    /// or other attribute; None for any other.
    fn text_cases(&self, n: NodeId) -> Option<Vec<MathCase>> {
        let mut cases = Vec::new();
        if let Some(condition) = self.sole_condition(n)? {
            // `<conditionalContent condition="…">…</conditionalContent>`.
            cases.push(MathCase {
                conditions: vec![condition],
                content: self.text_content(n)?,
            });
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
                cases.push(MathCase {
                    conditions: condition.into_iter().collect(),
                    content: self.text_content(k)?,
                });
            }
        }
        if !cases.last()?.conditions.is_empty() {
            cases.push(MathCase::default());
        }
        Some(cases)
    }

    /// The condition element `n` writes, none where it writes no attribute;
    /// None where it writes another.
    fn sole_condition(&self, n: NodeId) -> Option<Option<Vec<NodeId>>> {
        let mut condition = None;
        for a in self.attrs(n) {
            match self.attr_name(a) {
                "_madeBySugar" => {}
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

    /// The text and references element `n` holds, in a `<group>` the parser
    /// makes of a case's content or not; None where it holds more.
    fn text_content(&self, n: NodeId) -> Option<Vec<NodeId>> {
        let kids = self.children(n);
        if let &[group] = kids
            && self.kind(group) == NodeKind::Element
            && self.str(group) == "group"
            && self
                .attrs(group)
                .all(|a| self.attr_name(a) == "_madeBySugar")
        {
            return self.text_content(group);
        }
        kids.iter()
            .all(|&k| matches!(self.kind(k), NodeKind::Text | NodeKind::Macro))
            .then(|| kids.to_vec())
    }
}

impl Copier<'_> {
    /// Writes math `n` as one conditional of `cases`.
    pub(super) fn math_of_cases(&mut self, n: NodeId, cases: &[MathCase]) {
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
                let content: Vec<NodeId> = (c.content.iter())
                    .map(|&k| self.node(k, &again, false))
                    .collect();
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
