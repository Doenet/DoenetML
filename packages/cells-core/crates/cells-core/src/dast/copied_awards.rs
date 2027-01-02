//! `<award copy="$r[1].aw"/>` in an answer, of an award an iteration of a
//! repeat or a case holds, or copied into one: a `copy` writes the award
//! again where it is (ANSWERS-2.2, #5078), so it is written so, before
//! anything is planned. A name the repeat gives the award is read by its
//! iteration (`$v` is `$r[1].v`). A copy beside its award, in the same
//! scope, stays one, which planning reads.

use super::choice_repeats::{Copier, Iteration, Within};
use super::{AttrId, Dast, NodeId, NodeKind};

/// The tags whose content is a scope of its own, planned apart.
const SCOPES: [&str; 5] = [
    "repeat",
    "repeatForSequence",
    "conditionalContent",
    "select",
    "shuffle",
];

/// An award's copy to write out.
pub(super) struct CopiedAward {
    /// The answer, or what in it, that holds the copy.
    parent: NodeId,
    copy: NodeId,
    award: NodeId,
    /// The names of each repeat on the way to the award.
    within: Vec<Within>,
}

impl Dast {
    pub(super) fn copied_awards(&self) -> Vec<CopiedAward> {
        let copies: Vec<(NodeId, AttrId)> = (self.elements())
            .filter(|&n| self.str(n) == "award")
            .filter_map(|n| Some((n, self.attr_peek(n, "copy")?)))
            .collect();
        if copies.is_empty() {
            return Vec::new();
        }
        let mut parents = vec![NodeId::NONE; self.len()];
        for n in self.elements() {
            for &k in self.children(n) {
                parents[k.index()] = n;
            }
        }
        let scope = |mut n: NodeId| {
            while n != NodeId::NONE && !SCOPES.contains(&self.str(n)) {
                n = parents[n.index()];
            }
            n
        };
        let named = self.named_elements();
        (copies.into_iter())
            .filter_map(|(copy, a)| {
                let &[m] = self.attr_children(a) else {
                    return None;
                };
                if self.kind(m) != NodeKind::Macro {
                    return None;
                }
                let (award, within) = self.award_at(m, &named)?;
                let parent = parents[copy.index()];
                (parent != NodeId::NONE && scope(award) != scope(copy)).then_some(CopiedAward {
                    parent,
                    copy,
                    award,
                    within,
                })
            })
            .collect()
    }

    /// The award reference `m` names, by its name or through iterations of
    /// repeats, an index each, with the names those repeats hold. None for
    /// anything else, and where a name has two elements.
    fn award_at(&self, m: NodeId, named: &[(&str, NodeId)]) -> Option<(NodeId, Vec<Within>)> {
        let parts: Vec<_> = self.macro_parts(m).collect();
        let mut within: Vec<Within> = Vec::new();
        let mut inside: Option<NodeId> = None;
        for (i, (&name, &part)) in self.macro_path(m).iter().zip(&parts).enumerate() {
            let name = self.strings.get(name).trim();
            let mut found = (named.iter())
                .filter(|&&(x, n)| x == name && inside.is_none_or(|r| self.holds(r, n)));
            let (Some(&(_, n)), None) = (found.next(), found.next()) else {
                return None;
            };
            let indices = self.part_indices(part).count();
            if i + 1 == parts.len() {
                return (indices == 0 && self.str(n) == "award").then_some((n, within));
            }
            if indices != 1 || !matches!(self.str(n), "repeat" | "repeatForSequence") {
                return None;
            }
            let mut names: Vec<String> = (named.iter())
                .filter(|&&(_, x)| x != n && self.holds(n, x))
                .map(|&(x, _)| x.to_string())
                .collect();
            names.extend(
                ["valueName", "indexName"]
                    .iter()
                    .filter_map(|a| Some(self.word(n, a)?.to_string())),
            );
            within.push(Within {
                names,
                path: m,
                parts: i + 1,
            });
            inside = Some(n);
        }
        None
    }
}

impl Copier<'_> {
    /// Writes each copied award in place of its copy.
    pub(super) fn copied_awards(&mut self, copies: &[CopiedAward]) {
        for (i, c) in copies.iter().enumerate() {
            // Each parent once, with all its copies.
            if copies[..i].iter().any(|b| b.parent == c.parent) {
                continue;
            }
            let kids: Vec<NodeId> = (self.d.children(c.parent).to_vec().into_iter())
                .map(|k| match copies.iter().find(|b| b.copy == k) {
                    Some(b) => self.copied_award(b),
                    None => k,
                })
                .collect();
            self.b.set_children(c.parent, &kids);
        }
    }

    fn copied_award(&mut self, c: &CopiedAward) -> NodeId {
        self.copy_of(c.copy, c.award, &c.within)
    }

    /// Element `source` again, read in the iterations `within`, with the
    /// attributes its `copy` writes over its own.
    pub(super) fn copy_of(&mut self, copy: NodeId, source: NodeId, within: &[Within]) -> NodeId {
        let d = self.d;
        let mut there = Iteration::NONE;
        there.within = within.to_vec();
        let mut attrs = Vec::new();
        for a in d.attrs(copy) {
            if !super::is_extend_attr(d.attr_name(a)) {
                let kids = (d.attr_children(a).iter())
                    .map(|&k| self.node(k, &Iteration::NONE, true))
                    .collect();
                attrs.push((d.attr_name_id(a), kids));
            }
        }
        for a in d.attrs(source) {
            let name = d.attr_name(a);
            if !name.eq_ignore_ascii_case("name")
                && !(d.attrs(copy)).any(|b| d.attr_name(b).eq_ignore_ascii_case(name))
            {
                let kids = (d.attr_children(a).iter())
                    .map(|&k| self.node(k, &there, true))
                    .collect();
                attrs.push((d.attr_name_id(a), kids));
            }
        }
        let held = |n: NodeId| {
            let kids = d.children(n).iter().copied();
            kids.filter(|&k| !d.is_space(k)).collect::<Vec<_>>()
        };
        // Content of its own is beside its source's, but that a condition
        // alone there is not compared beside it (COPIES-1.1, #3705).
        let condition = matches!(held(source)[..], [k] if d.str(k) == "when");
        let own = !held(copy).is_empty();
        let mut kids: Vec<NodeId> = Vec::new();
        if !(own && condition) {
            kids.extend((d.children(source).iter()).map(|&k| self.node(k, &there, false)));
        }
        if own {
            kids.extend((d.children(copy).iter()).map(|&k| self.node(k, &Iteration::NONE, true)));
        }
        let written = self.b.element(d.str_id(copy), attrs, &kids);
        self.wrote(written, copy)
    }
}
