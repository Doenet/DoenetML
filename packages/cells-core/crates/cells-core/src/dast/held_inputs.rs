//! An answer whose one input is in a case of a `<conditionalContent>` or an
//! option of a `<select>` (ANSWERS-1.2): the content of its awards is
//! compared with the input shown (ANSWERS-1.3), written as the `<when>` that
//! says so.

use super::choice_repeats::Copier;
use super::{Dast, NodeId, NodeKind, StrId};

/// Such an answer.
pub(crate) struct HeldInput {
    answer: NodeId,
    /// The input as each case writes it, with what it is a child of.
    inputs: Vec<(NodeId, NodeId)>,
    /// Its name; None where it has none.
    name: Option<String>,
    /// The type of value the content is, by its tag.
    of: &'static str,
    /// The awards with content to compare with it, with that content.
    awards: Vec<(NodeId, Vec<NodeId>)>,
}

impl Dast {
    /// The answers whose awards' content is compared with an input a case
    /// or an option holds.
    pub(crate) fn held_inputs(&self) -> Vec<HeldInput> {
        let mut answers = NodeId::below(self.len())
            .filter(|&n| self.kind(n) == NodeKind::Element && self.str(n) == "answer")
            .peekable();
        // An input elsewhere may be the answer's too.
        if answers.peek().is_none()
            || NodeId::below(self.len()).any(|n| {
                self.kind(n) == NodeKind::Element && self.attr_peek(n, "forAnswer").is_some()
            })
        {
            return Vec::new();
        }
        answers.filter_map(|n| self.held_input_of(n)).collect()
    }

    fn held_input_of(&self, answer: NodeId) -> Option<HeldInput> {
        let mut held = self.input_in_cases(answer)?;
        for &a in self.children(answer) {
            if self.kind(a) != NodeKind::Element || self.str(a) != "award" {
                continue;
            }
            let content: Vec<NodeId> = (self.children(a).iter().copied())
                .filter(|&k| self.kind(k) != NodeKind::Other)
                .collect();
            let blank =
                |&k: &NodeId| self.kind(k) == NodeKind::Text && self.str(k).trim().is_empty();
            let when = |&k: &NodeId| self.kind(k) == NodeKind::Element && self.str(k) == "when";
            if content.iter().all(blank) || content.iter().any(when) {
                continue;
            }
            if self.attr_peek(a, "referencesAreResponses").is_some()
                || !self.is_one_value(&content, held.of)
            {
                return None;
            }
            held.awards.push((a, content));
        }
        (!held.awards.is_empty()).then_some(held)
    }

    /// Whether content `nodes` is one value of type `of`: text with no comma
    /// but in brackets, and components and references to some of that type.
    fn is_one_value(&self, nodes: &[NodeId], of: &str) -> bool {
        let of_type = |n: NodeId| match of {
            "math" => matches!(self.str(n), "math" | "number" | "function"),
            _ => self.str(n) == of,
        };
        let mut depth = 0;
        nodes.iter().all(|&k| match self.kind(k) {
            NodeKind::Text => self.str(k).chars().all(|c| {
                depth += match c {
                    '(' | '[' | '{' => 1,
                    ')' | ']' | '}' => -1,
                    _ => 0,
                };
                of != "math" || c != ',' || depth > 0
            }),
            NodeKind::Element => of_type(k),
            NodeKind::Macro => {
                let &[name] = self.macro_path(k) else {
                    return false;
                };
                let name = self.strings.get(name).trim();
                let mut named = NodeId::below(self.len()).filter(|&n| {
                    self.kind(n) == NodeKind::Element && self.written_name(n) == Some(name)
                });
                let one = named.next().filter(|_| named.next().is_none());
                !self.macro_has_index(k) && one.is_some_and(of_type)
            }
            NodeKind::Other => true,
        })
    }

    /// The one input of `answer`, which cases or options hold, each at most
    /// once and by one name or none; None for any other answer.
    pub(super) fn input_in_cases(&self, answer: NodeId) -> Option<HeldInput> {
        let mut holder = None;
        for &k in self.children(answer) {
            if self.kind(k) != NodeKind::Element || self.str(k) == "award" {
                continue;
            }
            if self.str(k).ends_with("Input") || self.str(k) == "considerAsResponses" {
                return None;
            }
            if self.holds_input(k) && holder.replace(k).is_some() {
                return None;
            }
        }
        // In what holds it, as a paragraph.
        let mut holder = holder?;
        while !matches!(self.str(holder), "conditionalContent" | "select") {
            let mut within = (self.children(holder).iter().copied()).filter(|&k| {
                self.kind(k) == NodeKind::Element
                    && (self.str(k).ends_with("Input") || self.holds_input(k))
            });
            holder = within.next().filter(|_| within.next().is_none())?;
        }
        let case = |&k: &NodeId| {
            self.kind(k) == NodeKind::Element && matches!(self.str(k), "case" | "else" | "option")
        };
        let cases: Vec<NodeId> = match self.str(holder) {
            "select" if self.attr_peek(holder, "numToSelect").is_none() => {
                self.children(holder).iter().copied().filter(case).collect()
            }
            "conditionalContent" if self.children(holder).iter().any(case) => {
                self.children(holder).iter().copied().filter(case).collect()
            }
            "conditionalContent" => vec![holder],
            _ => return None,
        };
        let mut inputs = Vec::new();
        for c in cases {
            let first = inputs.len();
            self.inputs_shown(c, &mut inputs)?;
            if inputs.len() > first + 1 {
                return None;
            }
        }
        let &(_, one) = inputs.first()?;
        let of = match self.str(one) {
            "mathInput" => "math",
            "textInput" => "text",
            _ => return None,
        };
        let name = self.written_name(one);
        let alike = inputs.iter().all(|&(_, i)| {
            self.str(i) == self.str(one)
                && self.written_name(i) == name
                && (name.is_some() || self.attr_peek(i, "name").is_none())
        });
        // No other component has that name, which then names the input.
        let alone = name.is_none_or(|name| {
            NodeId::below(self.len()).all(|n| {
                self.kind(n) != NodeKind::Element
                    || self.written_name(n) != Some(name)
                    || inputs.iter().any(|&(_, i)| i == n)
            })
        });
        (alike && alone).then(|| HeldInput {
            answer,
            name: name.map(str::to_string),
            inputs,
            of,
            awards: Vec::new(),
        })
    }

    /// Adds the inputs `n` shows with what each is a child of; None where a
    /// composite in it shows one, which there may be several of.
    fn inputs_shown(&self, n: NodeId, out: &mut Vec<(NodeId, NodeId)>) -> Option<()> {
        for &k in self.children(n) {
            if self.kind(k) != NodeKind::Element {
                continue;
            }
            match self.str(k) {
                "answer" => {}
                "repeat" | "repeatForSequence" | "conditionalContent" | "select" => {
                    if self.holds_input(k) {
                        return None;
                    }
                }
                tag if tag.ends_with("Input") => out.push((n, k)),
                _ => self.inputs_shown(k, out)?,
            }
        }
        Some(())
    }

    /// Whether reference `n` is one written for an award's content here, and
    /// not by the author.
    pub(crate) fn names_a_held_input(&self, n: NodeId) -> bool {
        self.kind(self.original(n)) != NodeKind::Macro
    }
}

impl Copier<'_> {
    /// Writes the content of each award as a `<when>` comparing the input
    /// with it, and names the `k`-th such input where it has no name.
    pub(super) fn compare_with_held(&mut self, held: &HeldInput, k: usize) {
        let d = self.d;
        let name = (held.name.clone()).unwrap_or_else(|| format!("_heldInput{}", k + 1));
        let name = self.b.intern(&name);
        if held.name.is_none() {
            for &(parent, input) in &held.inputs {
                let value = self.b.leaf(NodeKind::Text, name);
                let value = self.wrote(value, input);
                let key = self.b.intern("name");
                let attrs = self.attrs_and(input, (key, vec![value]));
                let named = self.b.element(d.str_id(input), attrs, d.children(input));
                let named = self.wrote(named, input);
                self.replace_child(parent, input, named);
            }
        }
        for &(award, ref content) in &held.awards {
            let blank = |k: NodeId| d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty();
            let mut pieces = content.iter().copied().filter(|&k| !blank(k));
            // One component, or a reference, is compared with itself.
            let alone =
                (pieces.next()).filter(|&k| pieces.next().is_none() && d.kind(k) != NodeKind::Text);
            let with = alone.unwrap_or_else(|| {
                let tag = self.b.intern(held.of);
                let value = self.b.element(tag, Vec::new(), content);
                self.wrote(value, award)
            });
            let mut input = || {
                let input = self.b.macro_(vec![(name, Vec::new())]);
                self.wrote(input, award)
            };
            // The input alone is the response, not what it is compared with.
            let (input, response) = (input(), input());
            let is = self.text(" = ", award);
            let tag = self.b.intern("when");
            let when = self.b.element(tag, Vec::new(), &[input, is, with]);
            let when = self.wrote(when, award);
            let key = self.b.intern("referencesAreResponses");
            let attrs = self.attrs_and(award, (key, vec![response]));
            let written = self.b.element(d.str_id(award), attrs, &[when]);
            let written = self.wrote(written, award);
            self.replace_child(held.answer, award, written);
        }
    }

    /// Puts `with` where child `k` of element `n` is.
    fn replace_child(&mut self, n: NodeId, k: NodeId, with: NodeId) {
        let kids: Vec<NodeId> = (self.b.dast.children(n).iter())
            .map(|&x| if x == k { with } else { x })
            .collect();
        self.b.set_children(n, &kids);
    }

    /// The attributes of element `n`, and one more.
    fn attrs_and(&self, n: NodeId, more: (StrId, Vec<NodeId>)) -> Vec<(StrId, Vec<NodeId>)> {
        (self.d.attrs(n))
            .map(|a| (self.d.attr_name_id(a), self.d.attr_children(a).to_vec()))
            .chain([more])
            .collect()
    }
}
