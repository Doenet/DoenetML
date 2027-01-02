//! Outlining, the children an adder adds (ADR 0138): each
//! `<callAction actionName="addChildren">` whose `target` names an element
//! of its own template by a path of names gives that element one
//! `_addedChildren` as its last child, a repeat whose iteration is the
//! adder's children, and the adder a reference to its count. A copy of the
//! adder without its target is one more adder of that target.

use super::Outlining;
use crate::compile::*;

/// An adder of a target: where its children are written, and the element
/// it is, where the names they write are read from.
#[derive(Debug, Clone, Copy)]
pub(super) struct Adder {
    node: NodeId,
    at: (TemplateId, ElemId),
}

/// Each clone of an `_addedChildren` that shows its additions again, and
/// the reference its extend is written with.
pub(super) type Shown = Vec<(TemplateId, ElemId, RefId)>;

impl Outlining<'_> {
    /// Add each adder's `_addedChildren` to its target, and record the
    /// adder's reference to its count (`Settled::added`). An adder whose
    /// target is no element of its template by names alone is left as it
    /// is: its button does nothing, with the warning its planner gives.
    pub(super) fn add_added_children(&mut self) {
        let d = self.dast;
        let mut adders = Vec::new();
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            for (ei, el) in tpl.elems.iter().enumerate() {
                if !el.component_type.adds_children() || el.node == NodeId::NONE {
                    continue;
                }
                let adds = d
                    .attr_peek(el.node, "actionName")
                    .and_then(|a| self.rd().attr_text(a))
                    .is_some_and(|name| name.trim().eq_ignore_ascii_case("addChildren"));
                let target = d
                    .attr_peek(el.node, "target")
                    .and_then(|a| self.rd().single_macro(a));
                if let (true, Some(m)) = (adds, target) {
                    adders.push((
                        TemplateId::from_index(ti),
                        ElemId::from_index(ei),
                        el.node,
                        el.name_scope,
                        m,
                    ));
                }
            }
        }
        let added_ty = crate::components::ComponentType::added_children();
        let count = added_ty
            .prop_index("numAdded")
            .expect("an `_addedChildren` has a count");
        // The adders of each target, in the order they are written: one
        // `_addedChildren` each target, whose additions keep the order of
        // the clicks (#5416).
        type Adders = Vec<(ElemId, NodeId, RefId)>;
        let mut targets: Vec<((TemplateId, ElemId), Adders)> = Vec::new();
        for (t, e, node, scope, m) in adders {
            let rd = Reader::new(self.dast, &self.settled);
            let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, scope, m) else {
                continue;
            };
            let plan = &self.ar.refs[p.index()];
            if plan.hops != 0
                || plan.prop.is_some()
                || !plan.entries.is_empty()
                || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            {
                continue;
            }
            let Some(&Step::Elem(target)) = plan.steps.last() else {
                continue;
            };
            if self.tables[t.index()].is_box(target) {
                continue;
            }
            match targets.iter_mut().find(|(at, _)| *at == (t, target)) {
                Some((_, members)) => members.push((e, node, p)),
                None => targets.push(((t, target), vec![(e, node, p)])),
            }
        }
        let referenced = self.names_referenced();
        for ((t, target), members) in targets {
            let x = self.add_synthetic(t, added_ty, StrId::NONE);
            // Under its target, as a child written there is.
            self.outlined_mut(t).elems[x.index()].name_scope = target;
            self.work.to_plan.push((t, x));
            // An adder in a container that is copied without its target has
            // copies, each an adder of its own (`clone_adder`).
            let gated = members.len() > 1
                || (members.iter()).any(|&(e, ..)| self.copied_apart(t, e, target, &referenced));
            self.settled
                .added_parts
                .insert((t, x), AddedPart::Outer { gated });
            let adders: Vec<Adder> = (members.iter())
                .map(|&(e, node, _)| Adder { node, at: (t, e) })
                .collect();
            self.adders.insert((t, x), adders);
            self.add_added_bodies(t, x);
            self.outlined_mut(t).elems[target.index()]
                .children
                .push(Child::Elem(x));
            for (digit, (e, _, p)) in members.into_iter().enumerate() {
                // The adder's reference to the count: its target's path,
                // then the `_addedChildren`, its `numAdded`.
                let mut counted = self.ar.refs[p.index()].clone();
                counted.steps.push(Step::Elem(x));
                counted.prop = Some(RefProp::of(added_ty, PropSel::At(PropAt::Position(count))));
                let q = self.ar.push_ref(counted);
                self.settled.added.insert((t, e), (q, digit as u32));
            }
        }
    }

    /// Whether adder `e` of template `t` is in a container a reference
    /// names that doesn't hold its target.
    fn copied_apart(
        &self,
        t: TemplateId,
        e: ElemId,
        target: ElemId,
        referenced: &HashSet<StrId>,
    ) -> bool {
        let elems = &self.outlined(t).elems;
        let text = |s: StrId| self.dast.strings.get(s).trim();
        let mut at = elems[e.index()].name_scope;
        while at != ROOT_SCOPE && at != target && !self.is_in(t, target, at) {
            let name = elems[at.index()].name;
            if name != StrId::NONE && referenced.iter().any(|&r| text(r) == text(name)) {
                return true;
            }
            at = elems[at.index()].name_scope;
        }
        false
    }

    /// Whether element `e` of template `t` is in element `holder` of it.
    fn is_in(&self, t: TemplateId, mut e: ElemId, holder: ElemId) -> bool {
        while e != ROOT_SCOPE && e != holder {
            e = self.outlined(t).elems[e.index()].name_scope;
        }
        e == holder
    }

    /// The body of `_addedChildren` `x` of template `t`: its one adder's
    /// children each iteration, or in each iteration a gate for each of its
    /// adders, which holds its children where the log names it (ADR 0138,
    /// as amended for #5416 and #6016).
    fn add_added_bodies(&mut self, t: TemplateId, x: ElemId) {
        let adders = self.adders[&(t, x)].clone();
        if let Some(AddedPart::Outer { gated: false }) = self.settled.added_parts.get(&(t, x)) {
            self.add_added_body(t, x, adders[0]);
            return;
        }
        let sub = self.push_template(Some((t, x)));
        self.outlined_mut(t).elems[x.index()].body = Body::Repeat { template: sub };
        for (digit, adder) in adders.into_iter().enumerate() {
            self.add_gate(sub, x, digit as u32, adder);
        }
    }

    /// The gate of `adder`, the next of the adders of `_addedChildren` `x`,
    /// whose iteration is template `sub`, in place `digit`.
    fn add_gate(&mut self, sub: TemplateId, x: ElemId, digit: u32, adder: Adder) {
        let added_ty = crate::components::ComponentType::added_children();
        let log = added_ty
            .prop_index("addedLog")
            .expect("an `_addedChildren` has a log");
        let y = self.add_synthetic(sub, added_ty, StrId::NONE);
        self.work.to_plan.push((sub, y));
        // The log of the `_addedChildren` whose iteration it is in.
        let log = self.ar.push_ref(RefPlan {
            hops: 1,
            steps: vec![Step::Elem(x)],
            prop: Some(RefProp::of(added_ty, PropSel::At(PropAt::Position(log)))),
            entries: Vec::new(),
            display: RefDisplay::Spelled("(the log of the children added)".into()),
            node: NodeId::NONE,
            then: None,
        });
        (self.settled.added_parts).insert((sub, y), AddedPart::Gate { digit, log });
        self.add_added_body(sub, y, adder);
        self.outlined_mut(sub).children.push(Child::Elem(y));
    }

    /// The body of `_addedChildren` `x`: the children of `adder`.
    fn add_added_body(&mut self, t: TemplateId, x: ElemId, adder: Adder) {
        let d = self.dast;
        let sub = self.push_template(Some((t, x)));
        self.settled.added_by.insert(sub, adder.at);
        self.outlined_mut(t).elems[x.index()].body = Body::Repeat { template: sub };
        let nodes: Vec<NodeId> = d
            .children(adder.node)
            .iter()
            .copied()
            .filter(|&n| !self.rd().is_presentation_child(n))
            .collect();
        let mut kids = self.add_children(sub, None, ROOT_SCOPE, &nodes, false);
        let blank = |k: &Child| matches!(k, Child::Text(s) if d.strings.get(*s).trim().is_empty());
        while kids.last().is_some_and(blank) {
            kids.pop();
        }
        let lead = kids.iter().take_while(|k| blank(k)).count();
        kids.drain(..lead);
        self.outlined_mut(sub).children = kids;
    }

    /// The body of clone `(t, ne)` of `_addedChildren` `(ft, c)`, made by
    /// container copy `root`: its adders' children outlined where the clone
    /// stands. Its count is its table's: a copy's its own, an extend's its
    /// original's, whose children it shows again (REFERENCES-1.9).
    pub(super) fn clone_added_body(
        &mut self,
        (t, ne): (TemplateId, ElemId),
        (ft, c): (TemplateId, ElemId),
        ep: RefId,
        root: ElemId,
    ) {
        // An adder copied with its target is the copy's.
        let mut adders = self.adders[&(ft, c)].clone();
        let clones = &self.work.clones.maps[&(t, root)].elems;
        let mut moved = Vec::new();
        for (k, adder) in adders.iter_mut().enumerate() {
            if adder.at.0 == ft
                && let Some(&a) = clones.get(&adder.at.1)
            {
                moved.push((k as u32, adder.at, (t, a)));
                adder.at = (t, a);
            }
        }
        for (digit, from, to) in moved {
            self.count_of_clone(from, to, ne, digit);
        }
        self.adders.insert((t, ne), adders);
        let part = self.settled.added_parts[&(ft, c)];
        self.settled.added_parts.insert((t, ne), part);
        self.add_added_bodies(t, ne);
        if !self.outlined(t).elems[ne.index()].copy.unlinked() {
            (self.added_shown.entry((ft, c)).or_default()).push((t, ne, ep));
        }
        if let Body::Repeat { template: sub } = self.outlined(t).elems[ne.index()].body {
            self.link_rebuilt_iterations(t, ne, ep, sub, ft, c);
        }
    }

    /// Clone `(t, ne)` of adder `(ft, c)`, made by container copy `root` of
    /// `from`. With its target in the copy too, it adds to the copy's. Else
    /// it is one more adder of the target, and what it adds is as the copy
    /// holds it (COPIES-1.4, #6016); an extend's is its original's.
    pub(super) fn clone_adder(
        &mut self,
        (t, ne): (TemplateId, ElemId),
        (ft, c): (TemplateId, ElemId),
        (from, root): (ElemId, ElemId),
    ) {
        let Some(&(q, _)) = self.settled.added.get(&(ft, c)) else {
            return;
        };
        let Some(&Step::Elem(x)) = self.ar.refs[q.index()].steps.last() else {
            return;
        };
        if from == ROOT_SCOPE || self.is_in(ft, x, from) {
            if let Some(&nx) = self.work.clones.maps[&(t, root)].elems.get(&x)
                && self.adders.contains_key(&(t, nx))
            {
                self.adder_moved((t, nx), (ft, c), (t, ne));
            }
            return;
        }
        if t != ft || !self.outlined(t).elems[root.index()].copy.unlinked() {
            return;
        }
        let node = self.adders[&(ft, x)]
            .iter()
            .find(|a| a.at == (ft, c))
            .map(|a| a.node);
        let gated = self.settled.added_parts.get(&(ft, x));
        if let (Some(node), Some(AddedPart::Outer { gated: true })) = (node, gated) {
            let adder = Adder { node, at: (t, ne) };
            let digit = self.add_adder((ft, x), adder);
            self.settled.added.insert((t, ne), (q, digit));
        }
    }

    /// One more adder of `_addedChildren` `x`, and of each that shows it:
    /// its place.
    fn add_adder(&mut self, (t, x): (TemplateId, ElemId), adder: Adder) -> u32 {
        let adders = self.adders.get_mut(&(t, x)).expect("its adders");
        adders.push(adder);
        let digit = (adders.len() - 1) as u32;
        let Body::Repeat { template: sub } = self.outlined(t).elems[x.index()].body else {
            return digit;
        };
        self.add_gate(sub, x, digit, adder);
        for (et, e, ep) in self.added_shown.get(&(t, x)).cloned().unwrap_or_default() {
            self.add_adder((et, e), adder);
            if let Body::Repeat { template: shown } = self.outlined(et).elems[e.index()].body {
                self.link_rebuilt_iterations(et, e, ep, shown, t, x);
            }
        }
        digit
    }

    /// Adder `to`, a clone of `from`, adds to `_addedChildren` `x` of its
    /// template, in place `digit` among that one's adders.
    fn count_of_clone(
        &mut self,
        from: (TemplateId, ElemId),
        to: (TemplateId, ElemId),
        x: ElemId,
        digit: u32,
    ) {
        if let Some(&(q, _)) = self.settled.added.get(&from) {
            let mut counted = self.ar.refs[q.index()].clone();
            counted.hops = 0;
            counted.steps = vec![Step::Elem(x)];
            let q = self.ar.push_ref(counted);
            self.settled.added.insert(to, (q, digit));
        }
    }

    /// Of the adders of `_addedChildren` `at`, `from` is `to` there: its
    /// clone, in the copy that holds `at`.
    fn adder_moved(
        &mut self,
        at: (TemplateId, ElemId),
        from: (TemplateId, ElemId),
        to: (TemplateId, ElemId),
    ) {
        let adders = self.adders.get_mut(&at).expect("its adders");
        let places: Vec<usize> = (adders.iter().enumerate())
            .filter(|(_, a)| a.at == from)
            .map(|(k, _)| k)
            .collect();
        for &k in &places {
            adders[k].at = to;
        }
        for &k in &places {
            self.count_of_clone(from, to, at.1, k as u32);
        }
        let body = |this: &Self, (t, x): (TemplateId, ElemId)| match this.outlined(t).elems
            [x.index()]
        .body
        {
            Body::Repeat { template } => Some(template),
            _ => None,
        };
        let Some(sub) = body(self, at) else { return };
        if let Some(by) = self.settled.added_by.get_mut(&sub) {
            *by = to;
            return;
        }
        for k in places {
            let gate = body(self, (sub, ElemId::from_index(k)));
            if let Some(held) = gate {
                self.settled.added_by.insert(held, to);
            }
        }
    }
}
