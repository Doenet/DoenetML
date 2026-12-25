//! A `<case>`'s `conditionSatisfied` (conditionalContent.
//! case-condition-satisfied, #3835): whether its condition is true, whether
//! or not the case is shown. A case is no component, so a boolean of its
//! condition, never shown, is written beside its conditional, and what reads
//! the property reads it.

use super::choice_repeats::{Copier, Iteration};
use super::{Dast, NodeId, NodeKind, StrId, same_attr};
use crate::components::ComponentType;

const PROPERTY: &str = "conditionSatisfied";

/// A named case whose condition something reads.
pub(super) struct CaseCondition {
    /// What holds the conditional, and the conditional.
    parent: NodeId,
    conditional: NodeId,
    case: NodeId,
    name: String,
}

impl CaseCondition {
    /// The name of the boolean of its condition.
    fn boolean(&self) -> String {
        format!("_{}_{PROPERTY}", self.name)
    }
}

impl Dast {
    /// Whether some reference reads a case's condition.
    pub(crate) fn reads_case_conditions(&self) -> bool {
        !self.case_conditions().is_empty()
    }

    /// The cases whose `conditionSatisfied` a reference names, each the one
    /// component of its name, in a conditional that a container holds.
    pub(super) fn case_conditions(&self) -> Vec<CaseCondition> {
        let mut read: Vec<&str> = Vec::new();
        for n in NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Macro) {
            for part in self.macro_path(n).windows(2) {
                if same_attr(self.strings.get(part[1]).trim(), PROPERTY) {
                    read.push(self.strings.get(part[0]).trim());
                }
            }
        }
        if read.is_empty() {
            return Vec::new();
        }
        let elements = || NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Element);
        let mut out = Vec::new();
        for parent in std::iter::once(Dast::ROOT).chain(elements().filter(|&n| n != Dast::ROOT)) {
            let holds = parent == Dast::ROOT
                || self.str(parent) == "document"
                || ComponentType::from_tag(self.str(parent))
                    .is_some_and(|ty| ty.def().flags.container);
            if !holds {
                continue;
            }
            for &conditional in self.children(parent) {
                if self.kind(conditional) != NodeKind::Element
                    || self.str(conditional) != "conditionalContent"
                {
                    continue;
                }
                for &case in self.children(conditional) {
                    let Some(name) = (self.kind(case) == NodeKind::Element
                        && self.str(case) == "case")
                        .then(|| self.written_name(case))
                        .flatten()
                    else {
                        continue;
                    };
                    if read.contains(&name)
                        && self.attr_peek(case, "condition").is_some()
                        && elements()
                            .filter(|&n| self.written_name(n) == Some(name))
                            .count()
                            == 1
                    {
                        out.push(CaseCondition {
                            parent,
                            conditional,
                            case,
                            name: name.to_string(),
                        });
                    }
                }
            }
        }
        out
    }

    /// Writes what reads the conditions of `cases` as reading their
    /// booleans, in place, through a conditional's own name or not.
    pub(super) fn read_case_conditions(&mut self, cases: &[CaseCondition]) {
        for of in cases {
            let boolean = self.intern_late(&of.boolean());
            let conditional = self.written_name(of.conditional).map(str::to_string);
            for i in 0..self.len() {
                let m = NodeId::from_index(i);
                if self.kind(m) != NodeKind::Macro {
                    continue;
                }
                let path = self.macro_path(m);
                let is = |k: usize, name: &str| self.strings.get(path[k]).trim() == name;
                let (start, count) = (self.a_start[i] as usize, path.len());
                let Some(at) = (0..count.saturating_sub(1)).find(|&k| {
                    is(k, &of.name)
                        && same_attr(self.strings.get(path[k + 1]).trim(), PROPERTY)
                        && self.path_i_count[start + k] == 0
                }) else {
                    continue;
                };
                let through = at > 0
                    && conditional.as_deref().is_some_and(|c| is(at - 1, c))
                    && self.path_i_count[start + at - 1] == 0;
                let before = start..start + at - usize::from(through);
                let after = start + at + 2..start + count;
                let first = self.path.len();
                self.path.extend_from_within(before.clone());
                self.path_i_start.extend_from_within(before.clone());
                self.path_i_count.extend_from_within(before);
                self.path.push(boolean);
                self.path_i_start.push(0);
                self.path_i_count.push(0);
                self.path.extend_from_within(after.clone());
                self.path_i_start.extend_from_within(after.clone());
                self.path_i_count.extend_from_within(after);
                self.a_start[i] = first as u32;
                self.a_count[i] = (self.path.len() - first) as u32;
            }
        }
    }
}

impl Copier<'_> {
    /// Writes the booleans of the conditions of `cases`, each before its
    /// conditional.
    pub(super) fn booleans_of_cases(&mut self, cases: &[CaseCondition]) {
        let d = self.d;
        let mut parents: Vec<NodeId> = cases.iter().map(|c| c.parent).collect();
        parents.dedup();
        for parent in parents {
            let mut kids = Vec::new();
            for &k in d.children(parent) {
                let of = |c: &&CaseCondition| c.parent == parent && c.conditional == k;
                let booleans: Vec<NodeId> = (cases.iter().filter(of))
                    .map(|c| self.boolean_of_case(c))
                    .collect();
                if !booleans.is_empty() {
                    let setup = self.b.intern("setup");
                    let written = self.b.element(setup, Vec::new(), &booleans);
                    kids.push(self.wrote(written, k));
                }
                kids.push(k);
            }
            self.b.set_children(parent, &kids);
        }
    }

    fn boolean_of_case(&mut self, of: &CaseCondition) -> NodeId {
        let d = self.d;
        let condition = (d.attr_peek(of.case, "condition")).map_or(&[][..], |a| d.attr_children(a));
        let content: Vec<NodeId> = (condition.iter())
            .map(|&k| self.node(k, &Iteration::NONE, true))
            .collect();
        let name: StrId = self.b.intern(&of.boolean());
        let leaf = self.b.leaf(NodeKind::Text, name);
        let leaf = self.wrote(leaf, of.case);
        let (tag, name) = (self.b.intern("boolean"), self.b.intern("name"));
        let written = self.b.element(tag, vec![(name, vec![leaf])], &content);
        self.wrote(written, of.case)
    }
}
