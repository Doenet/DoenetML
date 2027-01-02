//! Outlining, the children an adder adds (ADR 0138): each
//! `<callAction actionName="addChildren">` whose `target` names an element,
//! in an iteration or a case too, gives that element one `_addedChildren` as
//! its last child, a repeat whose iteration is the adder's children, and the
//! adder a reference to its count where a path of names reaches it. A copy
//! of the adder without its target is one more adder of that target.

use super::Outlining;
use crate::compile::*;

/// An adder of a target: where its children are written, and the element
/// it is, where the names they write are read from.
#[derive(Debug, Clone, Copy)]
pub(super) struct Adder {
    node: NodeId,
    at: (TemplateId, ElemId),
    /// Its place among the document's adders, which the log says.
    digit: u32,
    /// Whether it names its target by names, in the target's own template.
    beside: bool,
}

/// Each clone of an `_addedChildren` that shows its additions again, and
/// the reference its extend is written with.
pub(super) type Shown = Vec<(TemplateId, ElemId, RefId)>;

impl Outlining<'_> {
    /// Add each adder's `_addedChildren` to its target, and record the
    /// adder's reference to its count (`Settled::added`). An adder whose
    /// target is not known, or whose children name what can't be read from
    /// its target (a component of the button's own iteration), is left as
    /// it is: its button does nothing, with the warning its planner gives.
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
        let mut targets: Vec<((TemplateId, ElemId), Vec<Adder>)> = Vec::new();
        for (t, e, node, scope, m) in adders {
            let rd = Reader::new(self.dast, &self.settled);
            // A section named in each case of a conditional is the one shown.
            let links = std::mem::replace(&mut self.ar.waited_on, true);
            let p = rd.plan_ref_naming(&mut self.ar, t, scope, m);
            self.ar.waited_on = links;
            let Ok(p) = p else { continue };
            let mut of_adder = self.targets_added_to(t, p);
            of_adder.retain(|&(tt, target)| !self.tables[tt.index()].is_box(target));
            if of_adder.is_empty()
                || !(of_adder.iter()).all(|&(tt, _)| self.reads_from((t, e), node, tt))
            {
                continue;
            }
            let plan = &self.ar.refs[p.index()];
            let by_names = plan.steps.iter().all(|s| matches!(s, Step::Elem(_)));
            let beside = by_names && plan.hops == 0;
            let adder = Adder {
                node,
                at: (t, e),
                digit: self.next_digit(),
                beside,
            };
            // The adder's reference to the count, which its planner needs
            // where a path of names reaches it: its target's path, then the
            // `_addedChildren`, its `numAdded`. Any other is found by the
            // target as the button is pressed.
            let plan = &self.ar.refs[p.index()];
            let counted = by_names.then(|| plan.clone());
            self.settled.added.insert((t, e), Some((None, adder.digit)));
            for at in of_adder {
                let x = match targets.iter_mut().find(|(x, _)| self.target_of(*x) == at) {
                    Some((x, members)) => {
                        members.push(adder);
                        *x
                    }
                    None => {
                        let x = (at.0, self.add_synthetic(at.0, added_ty, StrId::NONE));
                        // Under its target, as a child written there is.
                        self.outlined_mut(at.0).elems[x.1.index()].name_scope = at.1;
                        targets.push((x, vec![adder]));
                        x
                    }
                };
                if let Some(mut counted) = counted.clone() {
                    counted.steps.push(Step::Elem(x.1));
                    counted.prop =
                        Some(RefProp::of(added_ty, PropSel::At(PropAt::Position(count))));
                    let q = self.ar.push_ref(counted);
                    self.settled
                        .added
                        .insert((t, e), Some((Some(q), adder.digit)));
                }
            }
        }
        let referenced = self.names_referenced();
        for ((t, x), mut members) in targets {
            // The gates an earlier alpha made keep their places, by which
            // saved state names them (ADR 0148).
            members.order_by_key(|a| !a.beside);
            let beside = members.iter().filter(|a| a.beside).count() as u32;
            self.work.to_plan.push((t, x));
            // An adder in a container that is copied without its target has
            // copies, each an adder of its own (`clone_adder`).
            let gated = members.len() > 1 || self.copied_apart(members[0].at, (t, x), &referenced);
            self.settled
                .added_parts
                .insert((t, x), AddedPart::Outer { gated, beside });
            self.adders.insert((t, x), members);
            self.add_added_bodies(t, x);
            let target = self.target_of((t, x)).1;
            self.outlined_mut(t).elems[target.index()]
                .children
                .push(Child::Elem(x));
        }
    }

    /// The elements target `p` of an adder of template `t` names: one, in an
    /// iteration too, or the one of its name in each case of a conditional.
    /// None where that is not known.
    fn targets_added_to(&self, t: TemplateId, p: RefId) -> Vec<(TemplateId, ElemId)> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return Vec::new();
        }
        if let Some(Step::Iface(cid, path)) = plan.steps.last() {
            return (self.rd().choice(*cid).branches.iter())
                .filter_map(|&b| match self.rd().iface_hit(b, path) {
                    NameHit::One(x) => Some((b, x)),
                    _ => None,
                })
                .collect();
        }
        (self.rd().target_in_iterations(&self.ar, t, p))
            .into_iter()
            .collect()
    }

    /// The element `_addedChildren` `(t, x)` is under, with its template.
    fn target_of(&self, (t, x): (TemplateId, ElemId)) -> (TemplateId, ElemId) {
        (t, self.outlined(t).elems[x.index()].name_scope)
    }

    fn next_digit(&mut self) -> u32 {
        self.adders_made += 1;
        self.adders_made - 1
    }

    /// Whether everything the children of adder `at`, written in `node`,
    /// name outside them can be read from template `from`.
    fn reads_from(&self, at: (TemplateId, ElemId), node: NodeId, from: TemplateId) -> bool {
        self.rd().hops_to(from, at.0).is_some()
            || (self.names_read_by(at, node).iter())
                .all(|&(t, _)| self.rd().hops_to(from, t).is_some())
    }

    /// The elements the children of adder `(t, e)`, written in `node`, name
    /// where the adder stands.
    fn names_read_by(
        &self,
        (t, e): (TemplateId, ElemId),
        node: NodeId,
    ) -> Vec<(TemplateId, ElemId)> {
        let d = self.dast;
        let scope = self.outlined(t).elems[e.index()].name_scope;
        let mut under = HashSet::default();
        for &n in d.children(node) {
            crate::compile::stages::plan::nodes_under(d, n, &mut under);
        }
        (under.into_iter())
            .filter(|&n| d.kind(n) == NodeKind::Macro)
            .filter_map(|n| d.macro_path(n).first().copied())
            .filter_map(|name| self.rd().lookup(t, scope, name).ok().flatten())
            .map(|(hops, x)| (self.rd().template_up(t, hops), x))
            .collect()
    }

    /// The element of template `up` that is `e` of template `t`, or holds
    /// it.
    fn holder_in(&self, up: TemplateId, (mut t, mut e): (TemplateId, ElemId)) -> Option<ElemId> {
        while t != up {
            (t, e) = self.outlined(t).parent?;
        }
        Some(e)
    }

    /// Whether adder `e` of template `t` is in a container a reference
    /// names that doesn't hold `_addedChildren` `x`.
    fn copied_apart(
        &self,
        (t, e): (TemplateId, ElemId),
        x: (TemplateId, ElemId),
        referenced: &HashSet<StrId>,
    ) -> bool {
        let Some(target) = self.holder_in(t, x) else {
            return false;
        };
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
        if let Some(AddedPart::Outer { gated: false, .. }) = self.settled.added_parts.get(&(t, x)) {
            self.add_added_body(t, x, adders[0]);
            return;
        }
        let sub = self.push_template(Some((t, x)));
        self.outlined_mut(t).elems[x.index()].body = Body::Repeat { template: sub };
        for adder in adders {
            self.add_gate(sub, x, adder);
        }
    }

    /// The gate of `adder`, the next of the adders of `_addedChildren` `x`,
    /// whose iteration is template `sub`.
    fn add_gate(&mut self, sub: TemplateId, x: ElemId, adder: Adder) {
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
        (self.settled.added_parts).insert(
            (sub, y),
            AddedPart::Gate {
                digit: adder.digit,
                log,
            },
        );
        self.add_added_body(sub, y, adder);
        self.outlined_mut(sub).children.push(Child::Elem(y));
    }

    /// Iteration `sub` holds the children of adder `by`.
    fn holds_children_of(&mut self, sub: TemplateId, by: (TemplateId, ElemId)) {
        (self.settled.added_parts).insert((sub, ROOT_SCOPE), AddedPart::Children { by });
    }

    /// The body of `_addedChildren` `x`: the children of `adder`.
    fn add_added_body(&mut self, t: TemplateId, x: ElemId, adder: Adder) {
        let d = self.dast;
        let sub = self.push_template(Some((t, x)));
        self.holds_children_of(sub, adder.at);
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
        let mut moved = Vec::new();
        for adder in &mut adders {
            if let Some(to) = self.clone_around((t, root), adder.at) {
                moved.push((adder.at, to));
                adder.at = to;
            }
        }
        for (from, to) in moved {
            self.count_of_clone(from, to, (t, ne));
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

    /// The clone of element `of` in container copy `root` of template `t`,
    /// or in one that holds it.
    fn clone_around(
        &self,
        (mut t, mut root): (TemplateId, ElemId),
        of: (TemplateId, ElemId),
    ) -> Option<(TemplateId, ElemId)> {
        loop {
            while root != ROOT_SCOPE {
                if let Some(map) = self.work.clones.maps.get(&(t, root))
                    && map.from == of.0
                    && let Some(&clone) = map.elems.get(&of.1)
                {
                    return Some((t, clone));
                }
                root = self.outlined(t).elems[root.index()].name_scope;
            }
            (t, root) = self.outlined(t).parent?;
        }
    }

    /// Clone `(t, ne)` of adder `(ft, c)`, made by container copy `root` of
    /// `from`. With its target in the copy too, it adds to the copy's. Else
    /// it is one more adder of the target, and what it adds is as the copy
    /// holds it (COPIES-1.4, #6016), or nothing where that can't be read
    /// from the target; an extend's is its original's.
    pub(super) fn clone_adder(
        &mut self,
        (t, ne): (TemplateId, ElemId),
        (ft, c): (TemplateId, ElemId),
        (from, root): (ElemId, ElemId),
    ) {
        let Some(&added) = self.settled.added.get(&(ft, c)) else {
            return;
        };
        let Some((q, _)) = added else {
            self.settled.added.insert((t, ne), None);
            return;
        };
        let mut all: Vec<_> = (self.adders.iter())
            .filter(|(_, adders)| adders.iter().any(|a| a.at == (ft, c)))
            .map(|(&x, _)| x)
            .collect();
        all.order_by_key(|&(t, x)| (t.index(), x.index()));
        let is_in = |this: &Self, x, t, holder| {
            holder == ROOT_SCOPE
                || this
                    .holder_in(t, x)
                    .is_some_and(|e| this.is_in(t, e, holder))
        };
        let (held, others): (Vec<_>, Vec<_>) =
            (all.into_iter()).partition(|&x| is_in(self, x, t, root));
        let moved = !held.is_empty();
        for x in held {
            self.adder_moved(x, (ft, c), (t, ne));
        }
        let (held, mut others): (Vec<_>, Vec<_>) =
            (others.into_iter()).partition(|&x| is_in(self, x, ft, from));
        if moved || !held.is_empty() || !self.outlined(t).elems[root.index()].copy.unlinked() {
            return;
        }
        // What shows another's additions has its adders (`add_adder`).
        let shown: HashSet<_> = (self.added_shown.values().flatten())
            .map(|&(t, x, _)| (t, x))
            .collect();
        others.retain(|x| !shown.contains(x));
        let Some(node) = (others.first())
            .and_then(|x| self.adders[x].iter().find(|a| a.at == (ft, c)))
            .map(|a| a.node)
        else {
            return;
        };
        let gated = |x| {
            matches!(
                self.settled.added_parts.get(x),
                Some(AddedPart::Outer { gated: true, .. })
            )
        };
        if others
            .iter()
            .all(|x| gated(x) && self.rd().hops_to(x.0, t).is_some())
        {
            let adder = Adder {
                node,
                at: (t, ne),
                digit: self.next_digit(),
                beside: false,
            };
            for x in others {
                self.add_adder(x, adder);
            }
            let q = q.filter(|_| t == ft);
            self.settled.added.insert((t, ne), Some((q, adder.digit)));
        } else if (self.names_read_by((ft, c), node).iter()).any(|&x| is_in(self, x, ft, from)) {
            self.settled.added.insert((t, ne), None);
        }
    }

    /// One more adder of `_addedChildren` `x`, and of each that shows it.
    fn add_adder(&mut self, (t, x): (TemplateId, ElemId), adder: Adder) {
        let adders = self.adders.get_mut(&(t, x)).expect("its adders");
        adders.push(adder);
        let Body::Repeat { template: sub } = self.outlined(t).elems[x.index()].body else {
            return;
        };
        self.add_gate(sub, x, adder);
        for (et, e, ep) in self.added_shown.get(&(t, x)).cloned().unwrap_or_default() {
            self.add_adder((et, e), adder);
            if let Body::Repeat { template: shown } = self.outlined(et).elems[e.index()].body {
                self.link_rebuilt_iterations(et, e, ep, shown, t, x);
            }
        }
    }

    /// Adder `to`, a clone of `from`, adds to `_addedChildren` `x`.
    fn count_of_clone(
        &mut self,
        from: (TemplateId, ElemId),
        to: (TemplateId, ElemId),
        x: (TemplateId, ElemId),
    ) {
        if let Some(&Some((q, digit))) = self.settled.added.get(&from) {
            let q = q.filter(|_| x.0 == to.0).map(|q| {
                let mut counted = self.ar.refs[q.index()].clone();
                counted.hops = 0;
                counted.steps = vec![Step::Elem(x.1)];
                self.ar.push_ref(counted)
            });
            self.settled.added.insert(to, Some((q, digit)));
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
        self.count_of_clone(from, to, at);
        let adders = self.adders.get_mut(&at).expect("its adders");
        let Some(k) = adders.iter().position(|a| a.at == from) else {
            return;
        };
        adders[k].at = to;
        let body = |this: &Self, (t, x): (TemplateId, ElemId)| match this.outlined(t).elems
            [x.index()]
        .body
        {
            Body::Repeat { template } => Some(template),
            _ => None,
        };
        let Some(sub) = body(self, at) else { return };
        let held = match self.rd().added_by(sub) {
            Some(_) => Some(sub),
            None => body(self, (sub, ElemId::from_index(k))),
        };
        if let Some(held) = held {
            self.holds_children_of(held, to);
        }
    }

    /// What adders add to what repeat or choice `e` of template `t` holds,
    /// outlined again from `(rt, re)`, and the adders in it, as they are
    /// there: each `_addedChildren` again under its target's counterpart.
    pub(super) fn add_additions_again(
        &mut self,
        (t, e): (TemplateId, ElemId),
        (rt, re): (TemplateId, ElemId),
    ) {
        if self.adders.is_empty() {
            return;
        }
        let bodies = |this: &Self, t: TemplateId, e: ElemId| -> Vec<TemplateId> {
            match this.outlined(t).elems[e.index()].body {
                Body::Repeat { template } => vec![template],
                Body::Choice(c) => this.rd().choice(c).branches.clone(),
                _ => Vec::new(),
            }
        };
        let mut pairs = vec![((t, e), (rt, re))];
        let mut adders_again = Vec::new();
        let added_ty = crate::components::ComponentType::added_children();
        while let Some(((t, e), (rt, re))) = pairs.pop() {
            let (mine, theirs) = (bodies(self, t, e), bodies(self, rt, re));
            if mine.len() != theirs.len() {
                continue;
            }
            for (ys, xs) in mine.into_iter().zip(theirs) {
                let by_node: HashMap<NodeId, ElemId> = ElemId::below(self.outlined(ys).elems.len())
                    .map(|y| (self.outlined(ys).elems[y.index()].node, y))
                    .filter(|&(node, _)| node != NodeId::NONE)
                    .collect();
                for x in ElemId::below(self.outlined(xs).elems.len()) {
                    let row = &self.outlined(xs).elems[x.index()];
                    if let Some(&y) = by_node.get(&row.node) {
                        pairs.push(((ys, y), (xs, x)));
                        if self.settled.added.contains_key(&(xs, x)) {
                            adders_again.push(((xs, x), (ys, y)));
                        }
                    }
                    let part = self.settled.added_parts.get(&(xs, x)).copied();
                    let target = self.outlined(xs).elems.get(row.name_scope.index());
                    if let (Some(part @ AddedPart::Outer { .. }), Some(target)) = (part, target)
                        && let Some(&target) = by_node.get(&target.node)
                    {
                        let y = self.add_synthetic(ys, added_ty, StrId::NONE);
                        self.outlined_mut(ys).elems[y.index()].name_scope = target;
                        self.work.to_plan.push((ys, y));
                        self.settled.added_parts.insert((ys, y), part);
                        let adders = self.adders[&(xs, x)].clone();
                        self.adders.insert((ys, y), adders);
                        self.add_added_bodies(ys, y);
                        (self.outlined_mut(ys).elems[target.index()].children).push(Child::Elem(y));
                        self.added_again.insert((ys, y), (xs, x));
                        // A button copied with it, out of the repeat.
                        for adder in self.adders[&(xs, x)].clone() {
                            if let Some(to) = self.clone_around((t, e), adder.at) {
                                self.adder_moved((ys, y), adder.at, to);
                            }
                        }
                    }
                }
            }
        }
        for (from, to) in adders_again {
            self.adder_again(from, to, (t, e));
        }
    }

    /// Adder `to`, outlined again from `from` in element `(t, e)`: it adds
    /// to its target's counterpart there or around, else to its target as
    /// its original does, or nothing where what it adds names what is
    /// copied around it.
    fn adder_again(
        &mut self,
        from: (TemplateId, ElemId),
        to: (TemplateId, ElemId),
        (t, e): (TemplateId, ElemId),
    ) {
        let mut all: Vec<_> = (self.adders.iter())
            .filter(|(_, adders)| adders.iter().any(|a| a.at == from))
            .map(|(&x, _)| x)
            .collect();
        all.order_by_key(|&(t, x)| (t.index(), x.index()));
        let node = (all.first())
            .and_then(|x| self.adders[x].iter().find(|a| a.at == from))
            .map(|a| a.node);
        let mut moved = false;
        for x in all {
            let x = match self.holder_in(t, x) == Some(e) {
                true => Some(x),
                false => self.clone_around((t, e), x),
            };
            if let Some(x) = x.filter(|x| self.adders.contains_key(x)) {
                self.adder_moved(x, from, to);
                moved = true;
            }
        }
        if moved {
            return;
        }
        let names = node.map_or_else(Vec::new, |node| self.names_read_by(from, node));
        if (names.iter()).any(|&x| self.clone_around((t, e), x).is_some()) {
            self.settled.added.insert(to, None);
        } else if let Some(&added) = self.settled.added.get(&from) {
            let added = added.map(|(_, digit)| (None, digit));
            self.settled.added.insert(to, added);
        }
    }
}
