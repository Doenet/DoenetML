//! A value made from an answer (`<math extend="$a"/>`), which is the one
//! response the answer stands for (ANSWERS-1.2, #4016): read as
//! `extend="$a.submittedResponse"`, which names it.

use super::{Dast, DocumentPart, NodeId, NodeKind};
use crate::components::ComponentType;
use crate::fx::HashSet;

impl Dast {
    /// Whether [`Dast::write_answer_values`] writes a reference again.
    pub(crate) fn has_answer_values(&self) -> bool {
        !self.answer_values().is_empty()
    }

    /// Writes each reference to an answer that a value is made from
    /// (`<math extend="$a"/>`) as one to its response, in place. The
    /// version hash stays the document's.
    pub(crate) fn write_answer_values(&mut self) {
        let found = self.answer_values();
        if found.is_empty() {
            return;
        }
        if self.document.is_none() {
            self.document = Some(DocumentPart {
                nodes: self.len(),
                path: self.path.len(),
                hash: self.hash_all(),
            });
        }
        let response = self.intern_late("submittedResponse");
        for m in found {
            let i = m.index();
            let (s, c) = (self.a_start[i] as usize, self.a_count[i] as usize);
            self.a_start[i] = self.path.len() as u32;
            self.a_count[i] += 1;
            self.path.extend_from_within(s..s + c);
            self.path.push(response);
            self.path_i_start.extend_from_within(s..s + c);
            self.path_i_start.push(0);
            self.path_i_count.extend_from_within(s..s + c);
            self.path_i_count.push(0);
        }
    }

    /// Whether [`Dast::write_answer_values`] wrote reference `n` again.
    pub(super) fn is_answer_value(&self, n: NodeId) -> bool {
        self.document.is_some_and(|part| {
            n.index() < part.nodes
                && self.is_macro(n)
                && self.a_start[n.index()] as usize >= part.path
                && (self.macro_path(n).last())
                    .is_some_and(|&name| self.strings.get(name) == "submittedResponse")
        })
    }

    /// The references that name an answer in the `extend` of a value.
    fn answer_values(&self) -> Vec<NodeId> {
        let names = AnswerNames::of(self);
        if names.0.is_empty() {
            return Vec::new();
        }
        self.elements()
            .filter(|&n| {
                matches!(
                    self.str(n),
                    "math" | "text" | "number" | "integer" | "boolean"
                )
            })
            .filter_map(|n| match self.attr_children(self.attr_peek(n, "extend")?) {
                &[m] if self.kind(m) == NodeKind::Macro && !self.macro_ends_in_index(m) => Some(m),
                _ => None,
            })
            .filter(|&m| names.name(self, m))
            .chain(self.choice_answer_reads(&names))
            .collect()
    }

    /// The bare references to a choice answer (`$a`, or by a path, `$s.a`,
    /// `$r[1].a`, #5928) read as a value: in
    /// what an element holds, or in an attribute that takes no reference
    /// to a component. Each is the answer's submitted response, the text
    /// of the choice submitted, as `$a.submittedResponse` names it
    /// (ANSWERS-1.2, #4016, #5182).
    fn choice_answer_reads(&self, names: &AnswerNames) -> Vec<NodeId> {
        let mut choice_answers: HashSet<&str> = self
            .elements()
            .filter(|&n| self.str(n) == "answer" && self.holds_choices(n))
            .filter_map(|n| self.written_name(n))
            .filter(|name| names.0.contains(*name))
            .collect();
        if choice_answers.is_empty() {
            return Vec::new();
        }
        // One that extends or copies one is one too.
        let made: Vec<(&str, &str)> = (self.elements())
            .filter(|&n| self.str(n) == "answer")
            .filter_map(|n| {
                let a = (self.attr_peek(n, "extend")).or_else(|| self.attr_peek(n, "copy"))?;
                let &[m] = self.attr_children(a) else {
                    return None;
                };
                let of = self.strings.get(*self.macro_path(m).last()?).trim();
                let name = self.written_name(n)?;
                names.0.contains(name).then_some((name, of))
            })
            .collect();
        while let Some(&(name, _)) = (made.iter())
            .find(|(name, of)| choice_answers.contains(of) && !choice_answers.contains(name))
        {
            choice_answers.insert(name);
        }
        let bare = |m: NodeId| {
            self.kind(m) == NodeKind::Macro
                && !self.macro_ends_in_index(m)
                && (self.macro_path(m).last())
                    .is_some_and(|&name| choice_answers.contains(self.strings.get(name).trim()))
                && names.name(self, m)
        };
        // What names a component rather than reading its value.
        // A label's `for` names the input the answer makes (#5885).
        const NAMING: [&str; 9] = [
            "for",
            "forobject",
            "extend",
            "copy",
            "copywithstate",
            "target",
            "foranswer",
            "triggerwhenobjectsclicked",
            "triggerwith",
        ];
        let mut found = Vec::new();
        for n in self.elements() {
            if matches!(self.str(n), "considerAsResponses" | "answer") {
                continue;
            }
            found.extend(self.children(n).iter().copied().filter(|&m| bare(m)));
            for a in self.attrs(n) {
                if NAMING.contains(&self.attr_name(a).to_ascii_lowercase().as_str()) {
                    continue;
                }
                found.extend(self.attr_children(a).iter().copied().filter(|&m| bare(m)));
            }
        }
        found
    }

    /// Whether answer `n` holds a `<choiceInput>` or `<choice>`s, outside
    /// any answer inside it.
    fn holds_choices(&self, n: NodeId) -> bool {
        self.children(n).iter().any(|&c| {
            self.kind(c) == NodeKind::Element
                && match self.str(c) {
                    "choiceInput" | "choice" => true,
                    "answer" => false,
                    _ => self.holds_choices(c),
                }
        })
    }

    /// The references that read an answer's responses, by name or as the
    /// answer itself (`$a`), where something might write through one: an
    /// action that writes a value, an input bound to one, or what a reader
    /// drags. None in any other document. Only an entry in its input, or a
    /// submission, changes a response (answer.current-response, #3735).
    pub(crate) fn responses_written_through(&self) -> HashSet<NodeId> {
        let writes = |n: NodeId| {
            matches!(self.str(n), "updateValue" | "graph")
                || self.attr_peek(n, "bindValueTo").is_some()
                || ComponentType::from_tag(self.str(n)).is_some_and(ComponentType::is_input)
                    && (self.children(n).iter()).any(|&k| self.kind(k) == NodeKind::Macro)
        };
        if !self.elements().any(|n| self.str(n) == "answer") || !self.elements().any(writes) {
            return HashSet::default();
        }
        let names = AnswerNames::of(self);
        NodeId::below(self.len())
            .filter(|&n| self.kind(n) == NodeKind::Macro)
            .filter(|&n| crate::compile::names_responses(self, n) || names.name(self, n))
            .collect()
    }
}

/// The names only answers bear.
struct AnswerNames(HashSet<String>);

impl AnswerNames {
    fn of(d: &Dast) -> Self {
        let answers = d.elements().filter(|&n| d.str(n) == "answer");
        let mut names: HashSet<String> = (answers.filter_map(|n| d.written_name(n)))
            .map(str::to_string)
            .collect();
        if !names.is_empty() {
            for n in d.elements().filter(|&n| d.str(n) != "answer") {
                if let Some(name) = d.written_name(n) {
                    names.remove(name);
                }
            }
        }
        Self(names)
    }

    /// Whether reference `m` ends in one, that no component of the name
    /// before it has as a property.
    fn name(&self, d: &Dast, m: NodeId) -> bool {
        let mut path = d.macro_path(m).iter().map(|&s| d.strings.get(s).trim());
        let Some(last) = path.next_back().filter(|&last| self.0.contains(last)) else {
            return false;
        };
        path.next_back().is_none_or(|before| {
            d.elements()
                .filter(|&n| d.written_name(n).is_some_and(|name| name == before))
                .filter_map(|n| ComponentType::from_tag(d.str(n)))
                .all(|ty| ty.resolve_prop(last).is_none())
        })
    }
}
