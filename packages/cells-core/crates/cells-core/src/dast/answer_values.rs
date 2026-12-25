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
            .collect()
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

    fn elements(&self) -> impl Iterator<Item = NodeId> + '_ {
        NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Element)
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
