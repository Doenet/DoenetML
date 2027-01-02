//! An option of a select, or a case of a conditional, that holds text beside
//! a value (`<option>2x+<math>y</math></option>`), where a value reads the
//! whole by a reference (`<math>$s</math>`, `<award>$s</award>`, `x="$s"`).
//! All of it is the value (CHOICES-1.8), so what the option holds is written
//! as one component of the type read, as an option of text alone is.

use super::math_cases::{Kept, MathCases};
use super::{AttrId, Dast, NodeId, NodeKind};
use crate::components::{AttrKind, ComponentType, PropType, Settle};

/// What a reader of such a reference takes it as, the first wins where
/// readers differ.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ReadAs {
    Condition,
    Math,
    Text,
}

/// A choice with a name that holds such an option, or a select whose options
/// are all text alone; or a group a choice may be named in.
struct Mixed<'a> {
    name: &'a str,
    at: NodeId,
    /// What its options or cases hold; of a group, none.
    bodies: Vec<NodeId>,
    /// What reads it, if anything does, and as what.
    read: Option<(ReadAs, NodeId)>,
    /// The references that read it as a text.
    texts: Vec<NodeId>,
    /// Whether its options are all text alone: a math makes each a math of
    /// its own, which another reader is then not to show.
    text_alone: bool,
    /// Whether anything shows it.
    shown: bool,
}

impl Dast {
    /// The options and cases written so, each choice's with an element that
    /// reads it.
    pub(super) fn mixed_cases(&self) -> Vec<(NodeId, MathCases)> {
        let mut found: Vec<Mixed> = (self.elements())
            .filter_map(|n| {
                let bodies = match self.str(n) {
                    "select" => self.option_bodies(n)?,
                    "conditionalContent" => self.case_bodies(n),
                    _ => return None,
                };
                let bodies: Vec<NodeId> =
                    (bodies.into_iter().map(|b| self.named_group_body(b))).collect();
                let text_alone = self.str(n) == "select"
                    && !self.picks_several(n)
                    && self.are_text_alone(&bodies);
                (text_alone || bodies.iter().any(|&b| self.is_mixed(b))).then_some(())?;
                let name = self.written_name(n)?;
                Some(Mixed {
                    name,
                    at: n,
                    bodies,
                    read: None,
                    texts: Vec::new(),
                    text_alone,
                    shown: false,
                })
            })
            .collect();
        if found.is_empty() {
            return Vec::new();
        }
        let groups = self.elements().filter(|&n| self.str(n) == "group");
        found.extend(groups.filter_map(|n| {
            Some(Mixed {
                name: self.written_name(n)?,
                at: n,
                bodies: Vec::new(),
                read: None,
                texts: Vec::new(),
                text_alone: false,
                shown: false,
            })
        }));
        // Each reference in a place that reads a value, and as what.
        let mut reads = Vec::new();
        for n in self.elements() {
            let attrs = (self.attrs(n)).map(|a| (Some(a), self.attr_children(a)));
            for (a, kids) in attrs.chain([(None, self.children(n))]) {
                if kids.iter().any(|&m| self.kind(m) == NodeKind::Macro)
                    && let Some(as_) = self.reads_as_value(n, a, kids)
                {
                    reads.extend(kids.iter().map(|&m| (m, (as_, n))));
                }
                for &m in kids {
                    let &[name] = self.macro_path(m) else {
                        continue;
                    };
                    let name = self.strings.get(name).trim();
                    for f in found.iter_mut().filter(|f| f.name == name) {
                        let Some(as_) = self.reads_as_value(n, a, kids) else {
                            f.shown = true;
                            continue;
                        };
                        if as_ == ReadAs::Text {
                            f.texts.push(m);
                        }
                        // What makes options of text alone maths
                        // (`compile/stages/outline/choice.rs`).
                        if f.text_alone && !(a.is_none() && self.reads_math_text(n)) {
                            continue;
                        }
                        if f.read.is_none_or(|(first, _)| as_ < first) {
                            f.read = Some((as_, n));
                        }
                    }
                }
            }
        }
        // One named after the iteration it is in, in an option or a case of
        // another, or in a group, is read as that is.
        let held = |f: &Mixed<'_>| -> Vec<NodeId> {
            let at = match f.bodies.is_empty() {
                true => std::slice::from_ref(&f.at),
                false => &f.bodies[..],
            };
            at.iter().flat_map(|&b| self.children(b)).copied().collect()
        };
        for f in found.iter().filter(|f| !f.text_alone) {
            let Some(read) = f.read else { continue };
            reads.extend(held(f).into_iter().map(|m| (m, read)));
        }
        let parents = self.parents();
        while !reads.is_empty() {
            let mut inner = Vec::new();
            for (m, (as_, n)) in reads {
                for f in found.iter_mut().filter(|f| !f.text_alone) {
                    if f.read.is_none_or(|(first, _)| as_ < first) && self.names(m, f, &parents) {
                        f.read = Some((as_, n));
                        inner.extend(held(f).into_iter().map(|m| (m, (as_, n))));
                    }
                }
            }
            reads = inner;
        }
        (found.into_iter())
            .filter(|f| !f.bodies.is_empty())
            .filter_map(|f| {
                let (as_, reader) = f.read?;
                if f.text_alone {
                    let as_it_is = f.texts.is_empty() && !f.shown
                        || (f.bodies.iter()).any(|&b| self.holds_words(b) || self.holds_several(b));
                    (!as_it_is).then_some(())?;
                }
                let text = |&b: &NodeId| {
                    (self.children(b).iter())
                        .any(|&k| self.kind(k) == NodeKind::Text && !self.shows_nothing(k))
                };
                let (all, bodies) = (f.bodies.clone(), f.bodies.into_iter().filter(text));
                let bodies: Vec<NodeId> = bodies.collect();
                let tags: &[&str] = match as_ {
                    ReadAs::Math => &["math", "number", "integer"],
                    _ => &["math", "number", "integer", "text", "boolean"],
                };
                let values = (bodies.iter().flat_map(|&b| self.children(b)))
                    .all(|&k| self.kind(k) != NodeKind::Element || tags.contains(&self.str(k)));
                values.then_some(())?;
                // Values beside a comma are a list of them, and words no math.
                let tag = match as_ {
                    ReadAs::Condition => Some("boolean"),
                    ReadAs::Text => Some("text"),
                    ReadAs::Math if bodies.iter().any(|&b| self.holds_words(b)) => Some("text"),
                    ReadAs::Math if bodies.iter().any(|&b| self.holds_several(b)) => Some("list"),
                    // Read as that math reads its text.
                    ReadAs::Math if f.text_alone || self.str(reader) == "math" => None,
                    ReadAs::Math => Some("math"),
                };
                // One in a value is that value's, and shows nothing itself.
                let up = |&n: &NodeId| Some(parents[n.index()]).filter(|&p| p != NodeId::NONE);
                let in_a_value = std::iter::successors(bodies.first().copied(), up)
                    .any(|n| (self.reads_as_value(n, None, self.children(n))).is_some());
                // A text reads the text of each, unless its value is that.
                // Of several picks, one by its index (`$c[1]`).
                let several = self.picks_several(f.at);
                let mut texts = f.texts;
                texts.retain(|&m| tag != Some("text") && (!several || self.macro_has_index(m)));
                (!(in_a_value && f.text_alone)).then_some(())?;
                let cases = match (in_a_value, tag) {
                    (false, tag) => MathCases::Kept(Kept {
                        choice: f.at,
                        bodies: if texts.is_empty() { bodies } else { all },
                        tag,
                        texts,
                    }),
                    (true, None) => MathCases::Wrapped(bodies),
                    (true, Some(tag)) => MathCases::Options(bodies, tag),
                };
                Some((reader, cases))
            })
            .collect()
    }

    /// Whether reference `m` names `f`: by its name alone, or after those of
    /// what it is in (`$r[2].c`).
    fn names(&self, m: NodeId, f: &Mixed<'_>, parents: &[NodeId]) -> bool {
        let [before @ .., last] = self.macro_path(m) else {
            return false;
        };
        if self.strings.get(*last).trim() != f.name {
            return false;
        }
        let mut at = f.at;
        before.is_empty()
            || !self.macro_ends_in_index(m)
                && before.iter().rev().all(|&name| {
                    let name = self.strings.get(name).trim();
                    loop {
                        at = parents[at.index()];
                        if at == NodeId::NONE {
                            return false;
                        }
                        if self.written_name(at) == Some(name) {
                            return true;
                        }
                    }
                })
    }

    /// What holds the content of each option of select `n`; None where it
    /// holds anything else.
    fn option_bodies(&self, n: NodeId) -> Option<Vec<NodeId>> {
        (self.children(n).iter().copied())
            .filter(|&k| !self.shows_nothing(k))
            .map(|k| self.is_tag(k, "option").then(|| self.case_body(k)))
            .collect()
    }

    /// Whether select `n` may pick more than one option.
    fn picks_several(&self, n: NodeId) -> bool {
        (self.attrs(n))
            .filter(|&a| self.attr_name(a).eq_ignore_ascii_case("numToSelect"))
            .any(|a| {
                !matches!(self.attr_children(a), &[k]
                    if self.kind(k) == NodeKind::Text && self.str(k).trim() == "1")
            })
    }

    /// Whether each of `bodies` holds text and nothing else.
    fn are_text_alone(&self, bodies: &[NodeId]) -> bool {
        !bodies.is_empty()
            && bodies.iter().all(|&b| {
                let kids = self.children(b);
                kids.iter().all(|&k| self.kind(k) == NodeKind::Text)
                    && kids.iter().any(|&k| !self.shows_nothing(k))
            })
    }

    /// Whether element `n` reads its content as math text.
    fn reads_math_text(&self, n: NodeId) -> bool {
        matches!(self.str(n), "answer" | "award")
            || ComponentType::from_tag(self.str(n))
                .is_some_and(|ty| matches!(ty.def().settle, Some(Settle::FromMathText(_))))
    }

    /// What holds the text beside a value in `b`, what an option or a case
    /// holds: the one `<group>` in it that writes nothing but its name, or
    /// `b`.
    fn named_group_body(&self, b: NodeId) -> NodeId {
        let mut held = (self.children(b).iter()).filter(|&&k| !self.shows_nothing(k));
        let (Some(&g), None) = (held.next(), held.next()) else {
            return b;
        };
        let bare = self.is_tag(g, "group")
            && (self.attrs(g)).all(|a| matches!(self.attr_name(a), "name" | "_madeBySugar"));
        let inner = if bare { self.named_group_body(g) } else { b };
        if self.is_mixed(inner) { inner } else { b }
    }

    /// Whether `n` holds text beside a component or a reference.
    pub(super) fn is_mixed(&self, n: NodeId) -> bool {
        let kids = self.children(n);
        kids.iter().any(|&k| self.kind(k) != NodeKind::Text)
            && (kids.iter()).any(|&k| self.kind(k) == NodeKind::Text && !self.shows_nothing(k))
    }

    /// Whether the text in `n` has a comma outside any brackets.
    fn holds_several(&self, n: NodeId) -> bool {
        let mut depth = 0;
        (self.children(n).iter())
            .filter(|&&k| self.kind(k) == NodeKind::Text)
            .flat_map(|&k| self.str(k).chars())
            .any(|c| {
                match c {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    _ => {}
                }
                c == ',' && depth == 0
            })
    }

    /// Whether the text in `n` has two words in a row (`the answer is`).
    fn holds_words(&self, n: NodeId) -> bool {
        (self.children(n).iter())
            .filter(|&&k| self.kind(k) == NodeKind::Text)
            .any(|&k| {
                let word = |w: &str| w.len() > 1 && w.chars().all(char::is_alphabetic);
                let words: Vec<bool> = self.str(k).split_whitespace().map(word).collect();
                words.windows(2).any(|w| w[0] && w[1])
            })
    }

    /// What element `n` takes a reference as that is among `kids`, its
    /// content or what its attribute `a` writes; None where it shows what
    /// is named, piece by piece, or is made from it.
    fn reads_as_value(&self, n: NodeId, a: Option<AttrId>, kids: &[NodeId]) -> Option<ReadAs> {
        let tag = self.str(n);
        let alone = kids.iter().filter(|&&k| !self.shows_nothing(k)).count() == 1;
        let ty = ComponentType::from_tag(tag);
        if let Some(a) = a {
            let name = self.attr_name(a);
            if name.eq_ignore_ascii_case("condition") {
                return Some(if alone {
                    ReadAs::Condition
                } else {
                    ReadAs::Math
                });
            }
            if name.eq_ignore_ascii_case("prefill") {
                return Some(match tag {
                    "textInput" => ReadAs::Text,
                    _ => ReadAs::Math,
                });
            }
            let decl = (ty?.def().attributes.iter()).find(|d| d.name.eq_ignore_ascii_case(name))?;
            return match decl.kind {
                AttrKind::Scalar | AttrKind::Value | AttrKind::Point | AttrKind::Points { .. } => {
                    Some(ReadAs::Math)
                }
                _ => None,
            };
        }
        match tag {
            "boolean" | "when" if alone => Some(ReadAs::Condition),
            "text" | "textInput" => Some(ReadAs::Text),
            "boolean" | "when" | "award" | "answer" | "function" | "mathInput" | "point"
            | "vector" | "sum" | "product" | "mean" | "min" | "max" | "abs" | "round"
            | "evaluate" => Some(ReadAs::Math),
            _ => ty
                .filter(|&ty| {
                    matches!(ty.def().settle, Some(Settle::FromMathText(_)))
                        || PropType::Is(ty).is_number()
                })
                .map(|_| ReadAs::Math),
        }
    }
}
