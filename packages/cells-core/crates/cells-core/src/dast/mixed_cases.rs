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
/// are all text alone.
struct Mixed<'a> {
    name: &'a str,
    choice: NodeId,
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
                let several =
                    (self.attrs(n)).any(|a| self.attr_name(a).eq_ignore_ascii_case("numToSelect"));
                let text_alone =
                    self.str(n) == "select" && !several && self.are_text_alone(&bodies);
                (text_alone || bodies.iter().any(|&b| self.is_mixed(b))).then_some(())?;
                let name = self.written_name(n)?;
                Some(Mixed {
                    name,
                    choice: n,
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
        for n in self.elements() {
            let attrs = (self.attrs(n)).map(|a| (Some(a), self.attr_children(a)));
            for (a, kids) in attrs.chain([(None, self.children(n))]) {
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
        // One named in an option or a case of another is read as that is.
        loop {
            let mut inner = Vec::new();
            for f in found.iter().filter(|f| !f.text_alone) {
                let Some(read) = f.read else { continue };
                for &m in f.bodies.iter().flat_map(|&b| self.children(b)) {
                    if let &[name] = self.macro_path(m) {
                        inner.push((self.strings.get(name).trim(), read));
                    }
                }
            }
            let mut changed = false;
            for (name, (as_, n)) in inner {
                for f in (found.iter_mut()).filter(|f| f.name == name && !f.text_alone) {
                    if f.read.is_none_or(|(first, _)| as_ < first) {
                        f.read = Some((as_, n));
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let parents = self.parents();
        (found.into_iter())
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
                // Of several picks, all at once.
                let several = (self.attrs(f.choice))
                    .any(|a| self.attr_name(a).eq_ignore_ascii_case("numToSelect"));
                let texts = match tag {
                    Some("text") => Vec::new(),
                    _ if several => Vec::new(),
                    _ => f.texts,
                };
                (!(in_a_value && f.text_alone)).then_some(())?;
                let cases = match (in_a_value, tag) {
                    (false, tag) => MathCases::Kept(Kept {
                        choice: f.choice,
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

    /// What holds the content of each option of select `n`; None where it
    /// holds anything else.
    fn option_bodies(&self, n: NodeId) -> Option<Vec<NodeId>> {
        (self.children(n).iter().copied())
            .filter(|&k| !self.shows_nothing(k))
            .map(|k| self.is_tag(k, "option").then(|| self.case_body(k)))
            .collect()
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
