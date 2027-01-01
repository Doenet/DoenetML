//! A name read through a `<conditionalContent>` or a `<select>` inside one
//! of its branches (`$cc.y` in a case of `cc`) reads that branch's name, as
//! `$y` there does: never another branch's (NAMES-1.7, #5131). So it is
//! read as `$y`; one the branch doesn't have stays as it is written.

use super::{Dast, NodeId, NodeKind};

impl Dast {
    /// Reads each such reference as its branch's own name. Run once, at
    /// load.
    pub(super) fn read_own_branch(&mut self) {
        let names = crate::compile::Names::default();
        let mut found = Vec::new();
        for of in NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Element) {
            if !matches!(self.str(of), "conditionalContent" | "select") {
                continue;
            }
            let Some(name) = self.only_name(of, &names) else {
                continue;
            };
            // A name after a select of several reaches into none of them.
            if self.attr_peek(of, "numToSelect").is_some() {
                continue;
            }
            let branches: Vec<NodeId> = (self.children(of).iter().copied())
                .filter(|&b| {
                    self.kind(b) == NodeKind::Element
                        && matches!(self.str(b), "case" | "else" | "option")
                })
                .collect();
            let names_of: Vec<Vec<(&str, &str)>> = (branches.iter())
                .map(|&b| {
                    let mut own = Vec::new();
                    self.branch_names(b, &mut own);
                    own
                })
                .collect();
            for &branch in &branches {
                self.own_reads(branch, name, &names_of, &mut found);
            }
        }
        for m in found {
            self.a_start[m.index()] += 1;
            self.a_count[m.index()] -= 1;
        }
    }

    /// The name of `n`, where no other element has it.
    fn only_name(&self, n: NodeId, names: &crate::compile::Names) -> Option<&str> {
        let &[text] = self.attr_children(self.attr_peek(n, "name")?) else {
            return None;
        };
        let name = self.str(text).trim();
        (names.only(self, name) == Some(n)).then_some(name)
    }

    /// The references in `branch` that name one of its own elements through
    /// `of`, what it is a branch of: a name every branch has once, of one
    /// tag, by `names` (another is an error wherever it is read).
    fn own_reads(
        &self,
        branch: NodeId,
        of: &str,
        names: &[Vec<(&str, &str)>],
        found: &mut Vec<NodeId>,
    ) {
        let in_all = |name: &str| {
            let mut tag = None;
            names.iter().all(|own| {
                let mut so = own.iter().filter(|(n, _)| *n == name).map(|(_, tag)| *tag);
                matches!((so.next(), so.next()), (Some(t), None) if *tag.get_or_insert(t) == t)
            })
        };
        let mut inside = self.children(branch).to_vec();
        while let Some(n) = inside.pop() {
            if self.kind(n) == NodeKind::Macro {
                for part in self.macro_parts(n) {
                    inside.extend(self.part_indices(part).flatten());
                }
                if let &[first, name, ..] = self.macro_path(n)
                    && self.strings.get(first) == of
                    && (self.macro_parts(n).next())
                        .is_some_and(|part| self.part_indices(part).next().is_none())
                    && in_all(self.strings.get(name))
                {
                    found.push(n);
                }
                continue;
            }
            inside.extend(self.children(n));
            inside.extend(self.attrs(n).flat_map(|a| self.attr_children(a)));
        }
    }

    /// The names of the elements in `n` that a reference in it reaches by
    /// name alone, each with its tag: not those of a branch or an iteration in it.
    fn branch_names<'d>(&'d self, n: NodeId, own: &mut Vec<(&'d str, &'d str)>) {
        for &k in self.children(n) {
            if self.kind(k) != NodeKind::Element {
                continue;
            }
            if let Some(a) = self.attr_peek(k, "name")
                && let &[text] = self.attr_children(a)
            {
                own.push((self.str(text).trim(), self.str(k)));
            }
            let apart = [
                "conditionalContent",
                "select",
                "repeat",
                "repeatForSequence",
                "module",
            ];
            if !apart.contains(&self.str(k)) {
                self.branch_names(k, own);
            }
        }
    }
}
