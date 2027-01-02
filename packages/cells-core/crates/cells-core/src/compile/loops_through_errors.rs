//! What an element in error causes at the references on a loop through it,
//! read off the DoenetML: a box stands for the element, so the loop is none
//! and its error is the only one (DIAGNOSTICS-2.4, #5512).

use crate::dast::{Dast, NodeId, NodeKind};
use crate::diagnostics::{Diagnostic, Kind};
use crate::fx::{HashMap, HashSet};

const CYCLE: &str = "doenet-e0005";
/// What a collect of containers, or an item of one, is refused with where
/// a value is read.
const REFUSED: [&str; 2] = ["doenet-w0203", "cells-uncopyable-type"];

struct Written<'d> {
    dast: &'d Dast,
    /// The elements by name, None where several have it.
    named: HashMap<&'d str, Option<NodeId>>,
}

/// Takes out of `list` what an element in error causes: the cycles through
/// it, and that what is gathered from it isn't a value.
pub(super) fn settle(dast: &Dast, list: &mut Vec<Diagnostic>) {
    let at_a_reference = |d: &Diagnostic| {
        d.node
            .filter(|&n| n != NodeId::NONE && dast.kind(n) == NodeKind::Macro)
            .filter(|_| d.code == CYCLE || REFUSED.contains(&d.code))
    };
    let found: Vec<(NodeId, bool)> = (list.iter())
        .filter_map(|d| Some((at_a_reference(d)?, d.code == CYCLE)))
        .collect();
    if found.is_empty() {
        return;
    }
    let mut named = HashMap::default();
    for n in dast.elements() {
        if let Some(name) = dast.written_name(n) {
            (named.entry(name))
                .and_modify(|x| *x = None)
                .or_insert(Some(n));
        }
    }
    let w = Written { dast, named };
    let in_error: HashSet<NodeId> = (list.iter())
        .filter(|d| d.kind == Kind::Error && d.code != CYCLE && d.attribute.is_none())
        .filter_map(|d| d.node)
        .filter(|&n| n != NodeId::NONE && dast.kind(n) == NodeKind::Element)
        .collect();
    if in_error.is_empty() {
        return;
    }
    let mut dropped: HashSet<NodeId> = HashSet::default();
    for (m, cycle) in found {
        let Some(first) = w.target(m) else { continue };
        if !cycle && !(dast.str(first) == "collect" && w.gathers_containers(first)) {
            continue;
        }
        match w.loop_of(m, first) {
            Some((marks, through)) => {
                if through.iter().any(|n| in_error.contains(n)) {
                    dropped.insert(m);
                    dropped.extend(marks);
                }
            }
            // No loop: a collect from an element in error shows nothing
            // for that error.
            None => {
                if !cycle && (w.sources(first).iter()).any(|&s| in_error.contains(&s)) {
                    dropped.insert(m);
                }
            }
        }
    }
    list.retain(|d| at_a_reference(d).is_none_or(|n| !dropped.contains(&n)));
}

impl<'d> Written<'d> {
    /// The element reference `m` names, by as many of its names as name
    /// one; None for a name no element, or several, write.
    fn target(&self, m: NodeId) -> Option<NodeId> {
        let mut at: Option<NodeId> = None;
        for &name in self.dast.macro_path(m) {
            let found = (self.named)
                .get(self.dast.strings.get(name).trim())
                .copied()
                .flatten()
                .filter(|&n| at.is_none_or(|a| self.dast.holds(a, n)));
            match found {
                Some(n) => at = Some(n),
                None => break,
            }
        }
        at
    }

    /// Whether collect `n`, or the one it is made from, gathers containers,
    /// which a value can't read.
    fn gathers_containers(&self, mut n: NodeId) -> bool {
        for _ in 0..64 {
            if let Some(tag) = self.dast.word(n, "componentType") {
                return crate::components::ComponentType::from_tag(tag)
                    .is_some_and(|ty| ty.container());
            }
            let made_from = (["extend", "copy"].into_iter())
                .flat_map(|a| self.given(n, a))
                .find_map(|m| self.target(m));
            match made_from {
                Some(of) => n = of,
                None => return false,
            }
        }
        false
    }

    /// The references attribute `name` of element `n` writes.
    fn given(&self, n: NodeId, name: &str) -> impl Iterator<Item = NodeId> + '_ {
        (self.dast.attr_peek(n, name).into_iter())
            .flat_map(|a| self.dast.attr_children(a).iter().copied())
            .filter(|&k| self.dast.kind(k) == NodeKind::Macro)
    }

    /// The elements collect `n` gathers from.
    fn sources(&self, n: NodeId) -> Vec<NodeId> {
        self.given(n, "from")
            .filter_map(|m| self.target(m))
            .collect()
    }

    /// The references element `n` shows, each with the elements in `n`
    /// around it: those written in it, its labels aside, and those of what
    /// it, or an element in it, is made from or gathers.
    fn shown(&self, n: NodeId) -> Vec<(NodeId, Vec<NodeId>)> {
        let d = self.dast;
        let mut out = Vec::new();
        let mut stack = vec![(n, vec![n])];
        while let Some((e, around)) = stack.pop() {
            for name in ["from", "extend", "copy"] {
                out.extend(self.given(e, name).map(|m| (m, around.clone())));
            }
            for &k in d.children(e) {
                match d.kind(k) {
                    NodeKind::Macro => out.push((k, around.clone())),
                    NodeKind::Element if d.str(k) != "label" => {
                        let mut around = around.clone();
                        around.push(k);
                        stack.push((k, around));
                    }
                    _ => {}
                }
            }
        }
        out
    }

    /// The shortest loop from reference `m`, to element `first`, to one that
    /// holds `m`: the references on it, and the elements it goes through.
    fn loop_of(&self, m: NodeId, first: NodeId) -> Option<(Vec<NodeId>, Vec<NodeId>)> {
        // Each element reached: the reference to it, and the place of the
        // one that shows it, with what is around it there.
        let mut reached = vec![(first, m, None::<(usize, Vec<NodeId>)>)];
        let mut seen: HashSet<NodeId> = [first].into_iter().collect();
        let mut at = 0;
        while let Some(&(n, ..)) = reached.get(at) {
            if self.dast.holds(n, m) {
                let (mut marks, mut through) = (Vec::new(), vec![n]);
                let mut k = Some(at);
                while let Some(i) = k {
                    marks.push(reached[i].1);
                    k = reached[i].2.as_ref().map(|(from, around)| {
                        through.extend(around);
                        *from
                    });
                }
                return Some((marks, through));
            }
            for (r, around) in self.shown(n) {
                if let Some(t) = self.target(r)
                    && seen.insert(t)
                {
                    reached.push((t, r, Some((at, around))));
                }
            }
            at += 1;
        }
        None
    }
}
