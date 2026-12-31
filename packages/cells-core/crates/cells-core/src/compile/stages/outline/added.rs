//! Outlining, the children an adder adds (ADR 0138): each
//! `<callAction actionName="addChildren">` whose `target` names an element
//! of its own template by a path of names gives that element one
//! `_addedChildren` as its last child, a repeat whose iteration is the
//! adder's children, and the adder a reference to its count.

use super::Outlining;
use crate::compile::*;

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
        for ((t, target), members) in targets {
            let x = self.add_synthetic(t, added_ty, StrId::NONE);
            // Under its target, as a child written there is.
            self.outlined_mut(t).elems[x.index()].name_scope = target;
            self.work.to_plan.push((t, x));
            let nodes: Vec<NodeId> = members.iter().map(|m| m.1).collect();
            self.adder_nodes.insert((t, x), nodes.clone());
            self.add_added_bodies(t, x, &nodes);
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

    /// The body of `_addedChildren` `x` of template `t`, of its target's
    /// adders written at `nodes`: one adder's children each iteration, or,
    /// for several, in each iteration a gate for each adder, which holds
    /// its children where the log's digit at the iteration's place is its
    /// (ADR 0138, as amended for #5416).
    fn add_added_bodies(&mut self, t: TemplateId, x: ElemId, nodes: &[NodeId]) {
        let base = nodes.len() as u32;
        self.settled
            .added_parts
            .insert((t, x), AddedPart::Outer { base });
        if let [node] = nodes {
            self.add_added_body(t, x, *node);
            return;
        }
        let added_ty = crate::components::ComponentType::added_children();
        let log = added_ty
            .prop_index("addedLog")
            .expect("an `_addedChildren` has a log");
        let sub = self.push_template(Some((t, x)));
        let mut kids = Vec::with_capacity(nodes.len());
        for (digit, &node) in nodes.iter().enumerate() {
            let y = self.add_synthetic(sub, added_ty, StrId::NONE);
            self.work.to_plan.push((sub, y));
            self.add_added_body(sub, y, node);
            // The log of the `_addedChildren` whose iteration it is in.
            let q = self.ar.push_ref(RefPlan {
                hops: 1,
                steps: vec![Step::Elem(x)],
                prop: Some(RefProp::of(added_ty, PropSel::At(PropAt::Position(log)))),
                entries: Vec::new(),
                display: RefDisplay::Spelled("(the log of the children added)".into()),
                node: NodeId::NONE,
                then: None,
            });
            self.settled.added_parts.insert(
                (sub, y),
                AddedPart::Gate {
                    digit: digit as u32,
                    base,
                    log: q,
                },
            );
            kids.push(Child::Elem(y));
        }
        self.outlined_mut(sub).children = kids;
        self.outlined_mut(t).elems[x.index()].body = Body::Repeat { template: sub };
    }

    /// The body of `_addedChildren` `x`: the children of its adder, written
    /// at `node`.
    fn add_added_body(&mut self, t: TemplateId, x: ElemId, node: NodeId) {
        let d = self.dast;
        let sub = self.push_template(Some((t, x)));
        let nodes: Vec<NodeId> = d
            .children(node)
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
        self.outlined_mut(t).elems[x.index()].body = Body::Repeat { template: sub };
    }

    /// The body of clone `ne` of `_addedChildren` `c` of template `ft`, in
    /// a copied container: its adder's children outlined where the clone
    /// stands. Its count is its table's: a copy's its own, an extend's its
    /// original's, whose children it shows again (REFERENCES-1.9).
    pub(super) fn clone_added_body(
        &mut self,
        t: TemplateId,
        ne: ElemId,
        (ft, c): (TemplateId, ElemId),
        ep: RefId,
    ) {
        let nodes = self.adder_nodes[&(ft, c)].clone();
        self.adder_nodes.insert((t, ne), nodes.clone());
        self.add_added_bodies(t, ne, &nodes);
        if let Body::Repeat { template: sub } = self.outlined(t).elems[ne.index()].body {
            self.link_rebuilt_iterations(t, ne, ep, sub, ft, c);
        }
    }
}
