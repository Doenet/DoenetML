//! The lists that read a collection every case of a conditional names
//! (`<list extend="$cc.x"/>` of a `<repeat>` or a `<select>` in each case,
//! LISTS-1.8, #3840): `<list extend="$x"/>` written after the document's
//! nodes, which outlining makes in each case to read the case's collection
//! as a list of its own.

use super::{Dast, DastWriter, DocumentPart, NodeId, NodeKind, PathPart, StrId};
use crate::components::{ComponentType, PropType};

/// What the tree has for lists of collections named in cases.
#[derive(Debug, Clone, Default)]
pub(crate) struct CaseLists {
    /// The references a list reads that may name one, by node.
    pub(crate) reads: Vec<NodeId>,
    /// The lists written, by the path each extends.
    pub(crate) lists: Vec<(Vec<StrId>, NodeId)>,
}

impl Dast {
    /// The lists written for collections named in cases, if any.
    pub(crate) fn case_lists(&self) -> Option<&CaseLists> {
        self.rare.as_ref()?.case_lists.as_deref()
    }

    /// Whether `n` is a node of a list written for a collection named in
    /// cases: of no source.
    pub(crate) fn is_case_list_node(&self, n: NodeId) -> bool {
        self.case_lists().is_some_and(|c| {
            // Each is its reference, then the list.
            c.lists
                .iter()
                .any(|&(_, l)| n == l || n.index() + 1 == l.index())
        })
    }

    /// The reference written in the document that list node `n`
    /// ([`Dast::is_case_list_node`]) was written for: where what is wrong
    /// with it is told.
    pub(crate) fn case_list_read(&self, n: NodeId) -> Option<NodeId> {
        let made = self.case_lists()?;
        let (path, _) = made
            .lists
            .iter()
            .find(|&&(_, l)| n == l || n.index() + 1 == l.index())?;
        made.reads
            .iter()
            .copied()
            .find(|&m| self.macro_path(m).ends_with(path))
    }

    /// The references a list reads whose last name is a collection's that
    /// a case or an option may hold, and the paths they may name one by
    /// there. None for a document with none, or with its lists written.
    pub(crate) fn case_list_reads(&self) -> Option<(Vec<NodeId>, Vec<Vec<StrId>>)> {
        if self.case_lists().is_some() {
            return None;
        }
        let nodes = || NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Element);
        if !nodes().any(|n| matches!(self.str(n), "conditionalContent" | "select")) {
            return None;
        }
        let collections: Vec<&str> = nodes()
            .filter(|&n| match self.str(n) {
                "repeat" | "repeatForSequence" | "select" | "collect" => true,
                // One whose count a value may give.
                "sequence" => ["length", "from", "to", "step"].iter().any(|name| {
                    self.attr_peek(n, name).is_some_and(|a| {
                        (self.attr_children(a).iter()).any(|&k| self.kind(k) != NodeKind::Text)
                    })
                }),
                _ => false,
            })
            .filter_map(|n| self.attr_peek(n, "name"))
            .filter_map(|a| match self.attr_children(a) {
                &[k] if self.kind(k) == NodeKind::Text => Some(self.str(k).trim()),
                _ => None,
            })
            .collect();
        if collections.is_empty() {
            return None;
        }
        let mut reads = Vec::new();
        let mut paths: Vec<Vec<StrId>> = Vec::new();
        for n in nodes() {
            // What reads a list: a list, an operator, or a value, which
            // tells that a list is not one.
            if self.str(n) != "list"
                && !ComponentType::from_tag(self.str(n)).is_some_and(|ty| {
                    crate::components::values::list::holds_sources(ty)
                        || ty.list_entry().is_some()
                        || PropType::Is(ty).value_kind().is_some()
                })
            {
                continue;
            }
            // A `copy` holds the case shown when it is made, which these
            // lists don't (COPIES-1.1).
            let extended = self
                .attr_peek(n, "extend")
                .filter(|_| self.copy_kind(n).is_some_and(|k| !k.unlinked()))
                .map_or(&[][..], |a| self.attr_children(a));
            for &m in self.children(n).iter().chain(extended) {
                if self.kind(m) != NodeKind::Macro {
                    continue;
                }
                let names = self.macro_path(m);
                let parts: Vec<PathPart> = self.macro_parts(m).collect();
                let whole = |i: usize| self.part_indices(parts[i]).next().is_none();
                let last = names.len() - 1;
                if !whole(last) || !collections.contains(&self.strings.get(names[last]).trim()) {
                    continue;
                }
                reads.push(m);
                for i in (0..names.len()).rev().take_while(|&i| whole(i)) {
                    let path = names[i..].to_vec();
                    if !paths.contains(&path) {
                        paths.push(path);
                    }
                }
            }
        }
        (!reads.is_empty()).then_some((reads, paths))
    }

    /// Write, after the document's nodes, a `<list extend="$x"/>` for each
    /// path of [`Dast::case_list_reads`]. The version hash stays the
    /// document's.
    pub(crate) fn append_case_lists(&mut self) {
        let Some((reads, paths)) = self.case_list_reads() else {
            return;
        };
        if self.document.is_none() {
            self.document = Some(DocumentPart {
                nodes: self.len(),
                path: self.path.len(),
                hash: self.hash_all(),
            });
        }
        let mut b = DastWriter::resume(std::mem::take(self));
        let (list, extend) = (b.intern("list"), b.intern("extend"));
        let lists = paths
            .into_iter()
            .map(|path| {
                let m = b.macro_(path.iter().map(|&s| (s, Vec::new())).collect());
                let l = b.element(list, vec![(extend, vec![m])], &[]);
                (path, l)
            })
            .collect();
        *self = b.dast;
        self.rare_mut().case_lists = Some(Box::new(CaseLists { reads, lists }));
    }
}
